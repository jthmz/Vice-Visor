//! The two measured battery cases have different shoulders and different
//! clearance under the rider's knees. Build in frame space, before ambient
//! shading. No image, texture lookup, new draw, or change to donor collision.
use super::super::Status;
use super::{Asset, Bike, INDICES, Part, VERTICES, Vertex};

type Point = [f32; 3];
const GRAPHITE: [u8; 4] = [38, 39, 49, 255];
const EDGE: [u8; 4] = [68, 69, 81, 255];
const INTAKE: [u8; 4] = [20, 19, 26, 255];
const VOLT: [u8; 4] = [255, 232, 26, 255];
const PEARL: [u8; 4] = [230, 232, 236, 255];

// Above the knees the hard side covers used to flare past the fitted
// cushion by as much as 35 mm. Shear each side gently inward with height.
// The printed covers use the same shear, including their recessed lips.
fn tuck(bike: Bike, y: f32) -> (f32, f32) {
    let (root, rate, limit) = match bike {
        Bike::Light => (0.492, 0.021, 0.008),
        Bike::Ultra => (0.546, 0.036, 0.015),
        Bike::Volta | Bike::Ember | Bike::Arctic => return (0., 0.),
    };
    let inset = (y - root) * rate;
    (inset.clamp(0., limit), if inset > 0. && inset < limit { rate } else { 0. })
}

fn tuck_frame(bike: Bike, v: &mut Vertex) {
    let [x, y, z] = v.position;
    // Preserve the already fitted saddle, central spine and axle-mounted
    // hardware. Blend into the spine without folding the inside faces.
    if x.abs() <= 0.046 || matches!(v.rgba, [39, 37, 43, _])
        || (y < 0.660 && z < -0.230)
    {
        return;
    }
    let (inset, slope) = tuck(bike, y);
    if inset == 0. { return; }
    let weight = ((x.abs() - 0.046) / 0.031).min(1.);
    v.position[0] -= x.signum() * inset * weight;
    let [nx, ny, nz] = v.normal;
    let nx = if weight < 1. { nx / (1. - inset / 0.031) } else { nx };
    let ny = ny + x.signum() * weight * slope * nx;
    let length = nx.hypot(ny).hypot(nz);
    v.normal = [nx, ny, nz].map(|a| a / length);
}

// Flat faces keep the lip and vent edges crisp in raking sunlight.
fn face<const N: usize>(p: &mut Part, xyz: [Point; N], side: f32, rgba: [u8; 4]) {
    let delta = |a: Point, b: Point| -> Point { std::array::from_fn(|i| a[i] - b[i]) };
    let [a, b, c] = delta(xyz[1], xyz[0]);
    let [d, e, f] = delta(xyz[2], xyz[0]);
    let n = [b * f - c * e, c * d - a * f, a * e - b * d];
    let length = super::super::dot(n, n).sqrt();
    let normal = n.map(|v| -side * v / length);
    let start = p.vertices.len() as u16;
    p.vertices.extend(xyz.map(|position| Vertex {
        position,
        normal,
        rgba,
    }));
    for offset in 2..N as u16 {
        let j = start + offset;
        p.indices.extend(if side > 0. {
            [start, j, j - 1]
        } else {
            [start, j - 1, j]
        });
    }
}

fn pair(bike: Bike) -> Part {
    let mut p = Part {
        vertices: Vec::with_capacity(106),
        indices: Vec::with_capacity(162),
    };
    // Millimetres in the side elevation, from the rear foot of the shroud.
    // The Ultra case steps inward at the back and below the steering head.
    // Seat its lip deeper, above the bottom cutout and behind the fork.
    let (rear, base, width, rise, rake, [pull, lift, inset]) = match bike {
        Bike::Light => (40., 526., 86., 1.10, 0.094, [8., -6., 38.]),
        Bike::Ultra => (72., 579., 110., 1., 0.119, [18., 6., 52.]),
        Bike::Volta | Bike::Ember | Bike::Arctic => return p, // The numbered panels are integral to this model.
    };
    let shell = [[0., 25.], [58., 0.], [140., 22.], [203., 229.], [12., 174.]];
    for side in [-1., 1.] {
        let at = |[z, y]: [f32; 2], relief: f32| {
            let height = (base + y * rise) * 0.001;
            let outer = (width - rake * z + relief) * 0.001 - tuck(bike, height).0;
            [side * outer, height, (rear + z) * 0.001]
        };
        let raised = shell.map(|q| at(q, 0.));
        // Uniform expansion keeps the four corners of each lip face planar.
        let root = shell.map(|[z, y]| at([z * 1.06 - pull, y * 1.06 + lift], -inset));
        face(&mut p, raised, side, GRAPHITE);
        for i in 0..5 {
            let j = (i + 1) % 5;
            face(
                &mut p,
                [root[i], root[j], raised[j], raised[i]],
                side,
                if i == 3 { EDGE } else { INTAKE },
            );
        }
        let mut trim =
            |points: [[f32; 2]; 4], h, ink| face(&mut p, points.map(|q| at(q, h)), side, ink);
        // Thin printed film. Leave a depth step between the two strokes of
        // the X, and a dark border at the nose even at a grazing angle.
        const FILM: f32 = 0.30;
        trim(
            [[16., 149.], [190., 200.], [197., 224.], [16., 172.]],
            FILM,
            VOLT,
        );
        trim(
            [[21., 139.], [185., 187.], [187., 193.], [18., 143.]],
            FILM,
            PEARL,
        );
        match bike {
            Bike::Light => {
                trim(
                    [[48., 39.], [73., 44.], [168., 171.], [128., 159.]],
                    FILM,
                    VOLT,
                );
                trim(
                    [[115., 54.], [143., 60.], [82., 148.], [43., 137.]],
                    2. * FILM,
                    PEARL,
                );
            }
            Bike::Volta | Bike::Ember | Bike::Arctic => return p,
            Bike::Ultra => {
                trim(
                    [[57., 37.], [92., 45.], [139., 157.], [94., 144.]],
                    FILM,
                    PEARL,
                );
                trim(
                    [[104., 49.], [136., 56.], [176., 168.], [153., 161.]],
                    FILM,
                    VOLT,
                );
            }
        }
        for k in [0., 17., 34.] {
            trim(
                [
                    [15., 57. + k],
                    [43., 65. + k],
                    [49., 76. + k],
                    [16., 67. + k],
                ],
                FILM,
                INTAKE,
            );
        }
    }
    p
}

pub(super) fn fit(asset: &mut Asset, bike: Bike) {
    if Status::new(bike, asset).front_in == 0 {
        return;
    }
    // A different case can share an axle measurement. Restrict these
    // mounting points to the actual frame topology we measured, allowing
    // the optional four 28-triangle peg carriers from the rider fit.
    let stock = match bike {
        Bike::Light => 71190,
        Bike::Ultra => 70512,
        Bike::Volta | Bike::Ember | Bike::Arctic => return,
    };
    let n = asset.parts[0].indices.len();
    if n != stock && n != stock + 4 * 84 {
        return;
    }
    let panels = pair(bike);
    let count = |f: fn(&Part) -> usize| asset.parts.iter().map(f).sum::<usize>() + f(&panels);
    if count(|p| p.vertices.len()) > VERTICES || count(|p| p.indices.len()) > INDICES {
        return;
    }
    let frame = &mut asset.parts[0];
    for v in &mut frame.vertices {
        tuck_frame(bike, v);
    }
    let base = frame.vertices.len() as u16;
    frame.vertices.extend(panels.vertices);
    frame
        .indices
        .extend(panels.indices.into_iter().map(|i| base + i));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knee_clearance_is_symmetric_and_preserves_mounts_and_seat() {
        for (bike, height, width, target) in [
            (Bike::Light, 0.816, 0.0852, 0.078396),
            (Bike::Ultra, 0.912, 0.1142, 0.101024),
        ] {
            for side in [-1., 1.] {
                let mut cover = Vertex {
                    position: [side * width, height, 0.05],
                    normal: [side, 0., 0.],
                    rgba: GRAPHITE,
                };
                let mut next = cover;
                next.position[1] += 0.010;
                tuck_frame(bike, &mut cover);
                tuck_frame(bike, &mut next);
                assert!((cover.position[0] - side * target).abs() < 1e-6);
                assert_eq!(&cover.position[1..], &[height, 0.05]);
                let delta = std::array::from_fn(|i| next.position[i] - cover.position[i]);
                assert!(super::super::super::dot(cover.normal, delta).abs() < 1e-6);
                for (position, rgba) in [
                    ([side * 0.072, height, -0.14], [39, 37, 43, 255]),
                    ([side * 0.025, height, 0.24], GRAPHITE),
                    ([side * 0.090, 0.62, -0.36], GRAPHITE),
                    ([side * 0.180, 0.35, -0.10], EDGE),
                ] {
                    let mut v = Vertex { position, rgba, ..cover };
                    tuck_frame(bike, &mut v);
                    assert_eq!(v.position, position);
                    assert_eq!(v.normal, cover.normal);
                }
            }
        }
    }

    #[test]
    fn panels_have_opposed_exteriors_and_clear_the_seat_and_fork() {
        for bike in [Bike::Light, Bike::Ultra] {
            let p = pair(bike);
            assert_eq!(p.indices.len(), 162);
            assert_eq!(p.vertices.len(), 106);
            let (left, right) = p.vertices.split_at(53);
            assert!(left[0].normal[0] < -0.97 && right[0].normal[0] > 0.97);
            for (l, r) in left.iter().zip(right) {
                assert_eq!(l.position[0], -r.position[0]);
                assert_eq!(l.position[1..], r.position[1..]);
                assert_eq!(l.normal[0], -r.normal[0]);
                assert_eq!(l.normal[1..], r.normal[1..]);
                let [x, y, z] = r.position;
                assert!(
                    (0.02..0.115).contains(&x)
                        && (0.51..0.83).contains(&y)
                        && (0.025..0.28).contains(&z)
                );
                assert!((super::super::super::dot(r.normal, r.normal) - 1.).abs() < 0.001);
            }
        }
    }

    #[test]
    fn case_lips_are_planar_and_print_stays_inside_the_shroud() {
        for bike in [Bike::Light, Bike::Ultra] {
            let p = pair(bike);
            let side = &p.vertices[53..];
            let distance = |face: &Vertex, v: &Vertex| {
                let delta = std::array::from_fn(|i| v.position[i] - face.position[i]);
                super::super::super::dot(face.normal, delta)
            };
            for lip in side[5..25].chunks_exact(4) {
                assert!(distance(&lip[0], &lip[3]).abs() < 1e-6);
            }
            for ink in &side[25..] {
                // The X has one second layer. Keep all layers off the depth
                // plane and leave a border along every edge of the convex face.
                assert!((0.00025..0.00061).contains(&distance(&side[0], ink)));
                let [_, y, z] = ink.position;
                for i in 0..5 {
                    let [_, ay, az] = side[i].position;
                    let [_, by, bz] = side[(i + 1) % 5].position;
                    let area = (bz - az) * (y - ay) - (by - ay) * (z - az);
                    assert!(area > 0.0029 * (bz - az).hypot(by - ay));
                }
            }
        }
    }
}
