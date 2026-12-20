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

// In a hard orbit the camera can move more than a metre around the
// scooter in a single frame. Check its actual subject in lens space
// before discarding an otherwise exact viewport and chassis pair.
fn subject(f: &Frame) -> Point {
    let to_chassis = std::array::from_fn(|i| f.transforms[0][12 + i] - f.camera[i]);
    [dot(to_chassis, f.camera_right), dot(to_chassis, f.camera_up), dot(to_chassis, f.camera_forward)]
}

// Refuse to reach across a cut, teleport or long stall, even in the
// same ride. A bump can rotate the chassis independently of the lens.
pub(super) fn continuous(before: &Frame, after: &Frame) -> bool {
    let dt = after.taken.saturating_duration_since(before.taken).as_secs_f32();
    let distance = 0.35 + 1.75 * before.speed_mps.max(after.speed_mps) * dt.max(0.008);
    let travel = chassis_step(before, after);
    if !(dt <= 0.080 && dot(travel, travel) <= distance * distance
        && dot(before.camera_forward, after.camera_forward) >= 0.94
        && dot(before.camera_up, after.camera_up) >= 0.94
        && (before.fov_deg - after.fov_deg).abs() <= 5.)
    { return false; }
    let drift = difference(difference(after.camera, before.camera), travel);
    if dot(drift, drift) <= 1.0 { return true; }

    // Only keep measured poses here. chase_pose still rejects any pair
    // with more than 65 cm of relative travel for interpolation or lead.
    let (a, b) = (subject(before), subject(after));
    let shift = difference(a, b);
    a[2] > 1. && b[2] > 1. && dot(shift, shift) <= 1.0
}

pub(super) fn assembly(m: [f32; 16], extension: f32, thrust: f32, boost: f32) -> [[f32; 16]; 4] {
    [m, super::wings::sweep(m, -1., extension), super::wings::sweep(m, 1., extension),
        plume(m, thrust, boost)]
}

fn unit(v: Point) -> Point {
    let length = dot(v, v).sqrt();
    v.map(|x| x / length)
}

fn cross([x, y, z]: Point, [a, b, c]: Point) -> Point {
    [y * c - z * b, z * a - x * c, x * b - y * a]
}

// Measure phase on the camera track, but move on the *chassis* track.
// The chase arm changes length and pitch during boost. Applying its raw
// displacement to the mount lets the wings slide along the scooter.
pub(super) fn chase_pose(before: &Frame, after: &Frame, viewport: &Camera, newest: bool) -> Option<Frame> {
    let speed = before.speed_mps.min(after.speed_mps);
    let step = difference(after.camera, before.camera);
    let travel = chassis_step(before, after);
    let step2 = dot(step, step);
    let drift = difference(travel, step);
    if speed < 2. || step2 < 0.08 * 0.08
        || dot(drift, drift) > (0.04 + 0.15 * dot(travel, travel).sqrt()).min(0.65).powi(2)
    { return None; }
    let delta = std::array::from_fn(|i| viewport.matrix[3][i] - after.camera[i]);
    // Zero at the newer sample. Only the latest interval can bridge a
    // missing tick ahead, and only during steady motion. No wall clock lead.
    let ticks = dot(delta, step) / step2;
    let leading = ticks > 0.;
    if !(-1.0..=1.1).contains(&ticks) || (leading && (!newest || before.taken >= after.taken
        || (before.speed_mps - after.speed_mps).abs() > 3.0_f32.max(speed * 0.05)))
    { return None; }
    let off_path = difference(delta, step.map(|v| ticks * v));
    let tolerance = (0.02 + 0.015 * step2.sqrt()).min(0.09);
    if dot(off_path, off_path) > tolerance * tolerance { return None; }

    // Compare against the lens at that phase. Requiring one viewport to
    // equal both endpoints rejects even gentle turns or a changing FOV.
    let blend = |a: Point, b: Point| std::array::from_fn(|i| b[i] + ticks * (b[i] - a[i]));
    let fov = after.fov_deg + ticks * (after.fov_deg - before.fov_deg);
    if !(0.0..=0.12).contains(&(fov - viewport.fov_degrees).abs()) { return None; }
    for (axis, a, b) in [
        (0, before.camera_right, after.camera_right),
        (1, before.camera_up, after.camera_up),
        (2, before.camera_forward, after.camera_forward),
    ] {
        let sign = if axis == 2 { -1. } else { 1. };
        let actual = std::array::from_fn(|i| sign * viewport.matrix[axis][i]);
        let error = difference(unit(blend(a, b)), actual);
        if !(0.0..=0.006 * 0.006).contains(&dot(error, error)) { return None; }
    }

    let a = before.transforms[0];
    let b = after.transforms[0];
    let mut paired = after.clone();
    if a[..12] == b[..12] {
        super::super::chase::translate(&mut paired, travel.map(|v| ticks * v));
        return Some(paired);
    }
    // Reject tumbles. Rebuild a rigid basis once, then use the very same
    // hinge and nozzle pivots as a real sample. Blending the four matrices
    // independently would shear the panels and displace their hinge pins.
    let axis = |offset: usize| -> Option<Point> {
        let first = std::array::from_fn(|i| a[offset + i]);
        let last = std::array::from_fn(|i| b[offset + i]);
        let change = difference(first, last);
        let limit = if leading { 0.10 } else { 0.25 };
        (dot(change, change) <= limit * limit).then(|| blend(first, last))
    };
    let forward = unit(axis(8)?);
    let right = unit(cross(forward, axis(4)?));
    let chassis = super::pose::Placement {
        origin: std::array::from_fn(|i| b[12 + i] + ticks * travel[i]),
        right, forward, up: cross(right, forward), scale: 1.,
    };
    if !chassis.valid() { return None; }
    paired.transforms = assembly(chassis.column_major(), after.jet_wings, after.jet_power?, after.jet_boost);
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
    for (pair, &station) in profile.windows(2).zip(&profile[1..]) {
        let next = ring(station);
        // Smooth around the cylinder, never across the radial steps.
        // This keeps a moving highlight on the cowl without rounding
        // the machined shoulders or interpolating the paint breaks.
        let dz = station.0 - pair[0].0;
        let dr = station.1 - pair[0].1;
        let length = dz.hypot(dr);
        for i in 0..SECTORS {
            let j = (i + 1) % SECTORS;
            let start = part.vertices.len();
            face(part, &[previous[i], previous[j], next[j], next[i]], station.2);
            for v in &mut part.vertices[start..] {
                let dx = v.position[0] - x;
                let dy = v.position[1] - AXIS;
                let scale = dz / (length * dx.hypot(dy));
                v.normal = [dx * scale, dy * scale, -dr / length];
            }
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
    // Rear saddle ties the crossbar into the seat post. Keep the lip
    // behind the cushion, above the stock wheel travel.
    slab(shell, [0., 202., -450.], [255., 92., 110.], [25., 8., 0.], CERAMIC);
    slab(shell, [0., 185., -506.], [194., 40., 14.], [4., 2., 0.], TITANIUM);
    slab(shell, [0., 179., -513.], [163., 28., 10.], [3., 1., 0.], GRAPHITE);
    for side in [-1., 1.] {
        let x = SPAN * side;
        // Diagonal bolsters close the daylight between the seat tray,
        // outriggers and pylons. Copper retaining bands face the chase cam.
        slab(shell, [230. * side, 203., -394.], [126., 91., 191.], [19., 9., 0.13], GRAPHITE);
        slab(shell, [208. * side, 204., -412.], [28., 104., 166.], [8., 5., 0.13], TITANIUM);
        slab(shell, [184. * side, 170., -491.], [48., 25., 9.], [3., 1., 0.], CORAL);
        lathe(shell, x, &[
            (-0.710, 0.051, CERAMIC), (-0.710, 0.066, TITANIUM),
            (-0.685, 0.070, GRAPHITE), (-0.632, 0.053, TITANIUM),
            (-0.615, 0.081, GRAPHITE), (-0.589, 0.088, TITANIUM),
            (-0.570, 0.088, VIOLET), (-0.549, 0.088, CORAL),
            (-0.505, 0.088, VIOLET), (-0.474, 0.088, GRAPHITE),
            (-0.229, 0.088, VIOLET), (-0.213, 0.088, CORAL),
            (-0.190, 0.088, GRAPHITE), (-0.153, 0.078, TITANIUM),
            (-0.124, 0.055, GRAPHITE), (-0.118, 0.045, TITANIUM),
            (-0.118, 0.037, TITANIUM), (-0.129, 0.034, CERAMIC),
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
        let count = parts.iter().map(|p| p.indices.len()).sum::<usize>();
        assert!(count < 14_000, "{count} accessory indices");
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
