//! Twin turbine pods for the seated Boomazoom. The mesh is additive and
//! uses the same depth, occlusion and street lighting as the FAN-E deck.
use super::{Camera, Color, Frame, Part, Point, face, pose::dot, slab};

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

fn difference(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] - b[i])
}

fn chassis_step(before: &Frame, after: &Frame) -> Point {
    std::array::from_fn(|i| after.transforms[0][12 + i] - before.transforms[0][12 + i])
}

// Refuse to reach across a cut, teleport or long stall, even in the
// same ride. A bump can rotate the chassis independently of the lens.
pub(super) fn continuous(before: &Frame, after: &Frame) -> bool {
    let dt = after.taken.saturating_duration_since(before.taken).as_secs_f32();
    let distance = 0.35 + 1.75 * before.speed_mps.max(after.speed_mps) * dt.max(0.008);
    let travel = chassis_step(before, after);
    let drift = difference(difference(after.camera, before.camera), travel);
    dt <= 0.080 && dot(travel, travel) <= distance * distance
        && dot(drift, drift) <= 1.0 && dot(before.camera_forward, after.camera_forward) >= 0.94
        && dot(before.camera_up, after.camera_up) >= 0.94
        && (before.fov_deg - after.fov_deg).abs() <= 5.
}

// A viewport can arrive between ticks or just ahead of the script.
// Only bridge one measured step when the camera and scooter are moving
// together. Never advance by wall time or estimate speed from the HUD.
pub(super) fn chase_pose(before: &Frame, last: &Frame, viewport: &Camera) -> Option<Frame> {
    let aligned_lens = |f: &Frame| {
        let mut at_sample = *viewport;
        at_sample.matrix[3][..3].copy_from_slice(&f.camera);
        f.matches_viewport(&at_sample)
    };
    if before.speed_mps.min(last.speed_mps) < 2.
        || (before.speed_mps - last.speed_mps).abs() > 3.
        || !aligned_lens(before) || !aligned_lens(last)
    { return None; }
    // No reuse during a bank, tumble or hard turn. In those cases only
    // a genuine, matching full pose can describe the mounts and exhaust.
    for axis in [0, 4, 8] {
        let delta = std::array::from_fn(|i| last.transforms[0][axis+i] - before.transforms[0][axis+i]);
        if dot(delta, delta) > 0.02 * 0.02 { return None; }
    }
    let step = difference(last.camera, before.camera);
    let drift = difference(chassis_step(before, last), step);
    let delta = std::array::from_fn(|i| viewport.matrix[3][i] - last.camera[i]);
    let step2 = dot(step, step);
    if step2 < 0.08 * 0.08 || dot(drift, drift) > 0.05 * 0.05 { return None; }
    let ticks = dot(delta, step) / step2;
    let off_path = difference(delta, step.map(|v| ticks * v));
    if !(-1.0..=1.1).contains(&ticks) || dot(off_path, off_path) > 0.02 * 0.02 { return None; }
    let mut paired = last.clone();
    // Translate all four pieces equally. Leave the title's viewport,
    // depth, generation, timestamp and throttle phase alone.
    for m in &mut paired.transforms {
        for i in 0..3 { m[12 + i] += delta[i]; }
    }
    Some(paired)
}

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
    // The case, straps and skid hinges are fixed to the same chassis.
    // Two independent rigid transforms now carry the port/starboard panels.
    let [shell, right, left, flame] = &mut parts;
    // Recessed bridge and two outriggers hug the back of the seat. The slab
    // helper uses millimetres. Both ends of each arm enter solid material.
    slab(shell, [0., 185., -435.], [640., 70., 110.], [15., 6., 0.], GRAPHITE);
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
            lathe(shell, x, &[
                (z - 0.020, 0.086, GRAPHITE), (z - 0.015, 0.094, TITANIUM),
                (z + 0.015, 0.094, GRAPHITE), (z + 0.020, 0.086, TITANIUM),
            ]);
        }
        slab(shell, [434. * side, 181., -369.], [10., 22., 142.], [4., 1., 0.], super::STRIP);
        slab(shell, [x * 1000., 262., -376.], [42., 18., 228.], [8., 3., 0.], CERAMIC);
        super::wings::mount(shell, side);
        exhaust(flame, x);
    }
    super::wings::panel(right, -1.);
    super::wings::panel(left, 1.);
    parts
}

/// Animate only the exhaust axis. The nonzero minimum keeps the normal
/// matrix invertible even when the flame is fully tucked behind the cap.
pub(super) fn plume(mut m: [f32; 16], thrust: f32, boost: f32) -> [f32; 16] {
    // Extend the hot core aft without increasing downwash into the road.
    let base = 0.02 + 1.34 * thrust;
    let length = base + 0.82 * thrust * boost;
    for i in 0..3 {
        m[12 + i] += ROOT * m[8 + i];
        m[8 + i] = m[8 + i] * length + 0.10 * m[4 + i] * base;
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paired_pods_have_valid_faces_and_recessed_exhaust() {
        let parts = geometry();
        assert!(parts.iter().map(|p| p.indices.len()).sum::<usize>() < 14_000);
        for (part, p) in parts.iter().enumerate() {
            assert!(!p.indices.is_empty() && p.indices.len().is_multiple_of(3));
            let mut sides = [false; 2];
            for &i in &p.indices {
                let v = p.vertices[i as usize];
                assert!((super::super::pose::dot(v.normal, v.normal) - 1.).abs() < 0.0001);
                let [x, y, z] = v.position;
                assert!(x.abs() < 0.56 && (0.04..=0.44).contains(&y) && (-0.72..=0.30).contains(&z));
                sides[usize::from(x > 0.)] = true;
            }
            assert_eq!(sides, [part != 2, part != 1]);
        }
        let identity = [1.,0.,0.,0., 0.,1.,0.,0., 0.,0.,1.,0., 0.,0.,0.,1.];
        let tip = |power| {
            let m = plume(identity, power, 0.);
            parts[3].vertices.iter().map(|v| m[14] + v.position[2] * m[10])
                .fold(f32::INFINITY, f32::min)
        };
        assert!(tip(0.) > -0.710 && tip(0.5) < -0.9 && tip(1.) < -1.2);
        assert!(tip(1.) < -1.60);
        let burst = plume(identity, 1., 1.);
        assert!(burst[14] - LENGTH * burst[10] < tip(1.) - 0.55);
        assert_eq!(burst[9], plume(identity, 1., 0.)[9]);
        assert_eq!(plume(identity, 0., 1.), plume(identity, 0., 0.));
        let plume = &parts[3];
        for power in [0., 0.1, 0.5, 1.] {
            let m = super::plume(identity, power, 0.);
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
