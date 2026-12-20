//! Twin turbine pods for the seated Boomazoom. The mesh is additive and
//! uses the same depth, occlusion and street lighting as the FAN-E deck.
use super::{Color, Part, Point, face, slab};

const GRAPHITE: Color = [42, 42, 57, 255];
const TITANIUM: Color = [161, 169, 182, 255];
const VIOLET: Color = [98, 56, 170, 255];
const CORAL: Color = [253, 64, 105, 255];
const CERAMIC: Color = [25, 24, 34, 255];
const SECTORS: usize = 16;
// Local +X left, +Y up, +Z forward. All hardware is in chassis metres.
// The moving flame starts just inside the fixed ceramic throat.
const SPAN: f32 = 0.347;
const AXIS: f32 = 0.170;
const ROOT: f32 = -0.686;
const LENGTH: f32 = 0.70;
const RADIUS: f32 = 0.047;

// Revolve a stepped radial profile around the local forward axis.
// Every entry after the first supplies the finish of the preceding band.
fn lathe(part: &mut Part, x: f32, profile: &[(f32, f32, Color)]) {
    let ring = |(z, radius, _): (f32, f32, Color)| -> [Point; SECTORS] {
        std::array::from_fn(|i| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / SECTORS as f32).sin_cos();
            [x + c * radius, AXIS + s * radius, z]
        })
    };
    let mut previous = ring(profile[0]);
    let mut back = previous;
    back.reverse();
    face(part, &back, profile[0].2);
    for &station in &profile[1..] {
        let next = ring(station);
        for i in 0..SECTORS {
            let j = (i + 1) % SECTORS;
            face(part, &[previous[i], previous[j], next[j], next[i]], station.2);
        }
        previous = next;
    }
    face(part, &previous, profile.last().unwrap().2);
}

// One smooth, tapered surface per nozzle. The fragment shader shades its
// near wall once; nested translucent cones would double the brightness in
// chase view. The red byte carries normalized distance down the jet.
fn exhaust(part: &mut Part, x: f32) {
    const SIDES: u16 = 12;
    const STEPS: u16 = 10;
    let base = part.vertices.len() as u16;
    for j in 0..=STEPS {
        let t = j as f32 / STEPS as f32;
        let radius = RADIUS * (1. - t * t).max(0.01);
        let slope = 2. * RADIUS * t / LENGTH;
        let length = (1. + slope * slope).sqrt();
        for i in 0..SIDES {
            let (s, c) = (std::f32::consts::TAU * i as f32 / SIDES as f32).sin_cos();
            part.vertices.push(super::Vertex {
                position: [x + c * radius, AXIS + s * radius, -LENGTH * t],
                normal: [c / length, s / length, -slope / length],
                rgba: [(t * 255.).round() as u8, 0, 0, 255],
            });
            if j < STEPS {
                let a = base + j * SIDES + i;
                let b = base + j * SIDES + (i + 1) % SIDES;
                part.indices.extend([a, a + SIDES, b, b, a + SIDES, b + SIDES]);
            }
        }
    }
}

pub(super) fn geometry() -> [Part; 4] {
    let mut parts = std::array::from_fn(|_| Part { vertices: Vec::new(), indices: Vec::new() });
    let [shell, cradle, trim, flame] = &mut parts;
    // Recessed bridge and two outriggers hug the back of the seat. The slab
    // helper uses millimetres. Both ends of each arm enter solid material.
    slab(cradle, [0., 185., -435.], [640., 70., 110.], [15., 6., 0.], GRAPHITE);
    for side in [-1., 1.] {
        let x = SPAN * side;
        lathe(shell, x, &[
            (-0.710, 0.051, CERAMIC), (-0.710, 0.066, TITANIUM),
            (-0.685, 0.070, GRAPHITE), (-0.632, 0.053, TITANIUM),
            (-0.615, 0.081, GRAPHITE), (-0.589, 0.088, TITANIUM),
            (-0.570, 0.088, VIOLET), (-0.549, 0.088, CORAL),
            (-0.505, 0.088, VIOLET), (-0.474, 0.088, GRAPHITE),
            (-0.229, 0.088, VIOLET), (-0.213, 0.088, CORAL),
            (-0.190, 0.088, GRAPHITE), (-0.153, 0.078, TITANIUM),
            (-0.124, 0.055, GRAPHITE), (-0.115, 0.028, CERAMIC),
        ]);
        // Machined cooling rings, side flash and top strap.
        for z in [-0.48, -0.27] {
            lathe(trim, x, &[
                (z - 0.020, 0.086, GRAPHITE), (z - 0.015, 0.094, TITANIUM),
                (z + 0.015, 0.094, GRAPHITE), (z + 0.020, 0.086, TITANIUM),
            ]);
        }
        slab(trim, [434. * side, 181., -369.], [10., 22., 142.], [4., 1., 0.], super::STRIP);
        slab(cradle, [x * 1000., 262., -376.], [42., 18., 228.], [8., 3., 0.], CERAMIC);
        exhaust(flame, x);
    }
    parts
}

/// Animate only the exhaust axis. The nonzero minimum keeps the normal
/// matrix invertible even when the flame is fully tucked behind the cap.
pub(super) fn plume(mut m: [f32; 16], thrust: f32) -> [f32; 16] {
    // Shallow downwash keeps the tip clear of the road at full throttle.
    let length = 0.02 + 1.34 * thrust;
    for i in 0..3 {
        m[12 + i] += ROOT * m[8 + i];
        m[8 + i] = (m[8 + i] + 0.10 * m[4 + i]) * length;
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paired_pods_have_valid_faces_and_recessed_exhaust() {
        let parts = geometry();
        assert!(parts.iter().map(|p| p.indices.len()).sum::<usize>() < 7000);
        for p in &parts {
            assert!(!p.indices.is_empty() && p.indices.len().is_multiple_of(3));
            let mut sides = [false; 2];
            for &i in &p.indices {
                let v = p.vertices[i as usize];
                assert!((super::super::pose::dot(v.normal, v.normal) - 1.).abs() < 0.0001);
                let [x, y, z] = v.position;
                assert!(x.abs() < 0.45 && (0.07..=0.27).contains(&y) && (-0.72..=0.).contains(&z));
                sides[usize::from(x > 0.)] = true;
            }
            assert!(sides[0] && sides[1]);
        }
        let identity = [1.,0.,0.,0., 0.,1.,0.,0., 0.,0.,1.,0., 0.,0.,0.,1.];
        let tip = |power| {
            let m = plume(identity, power);
            parts[3].vertices.iter().map(|v| m[14] + v.position[2] * m[10])
                .fold(f32::INFINITY, f32::min)
        };
        assert!(tip(0.) > -0.710 && tip(0.5) < -0.9 && tip(1.) < -1.2);
        assert!(tip(1.) < -1.60);
        let plume = &parts[3];
        for power in [0., 0.1, 0.5, 1.] {
            let m = super::plume(identity, power);
            for v in &plume.vertices {
                let [x, y, z] = v.position;
                let t = -z / LENGTH;
                assert!((f32::from(v.rgba[0]) / 255. - t).abs() < 0.002);
                assert!((x.abs() - SPAN).hypot(y - AXIS) <= RADIUS + 1e-6);
                // Even with maximum vertex curl, stay above the chassis datum.
                assert!(y + z * m[9] - 0.014 * t * t > 0.045);
                if z == 0. { assert_eq!(m[14] + z * m[10], ROOT); }
            }
        }
    }
}
