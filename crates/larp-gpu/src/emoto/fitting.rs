//! Manual ride geometry for the measured rigs. The donor still owns
//! collision, rider animations and suspension. Fit the rendered bike to it.
use super::{Asset, Bike, Mode, Part, Session, Status, Vertex, pose::{ImportOrigin, Placement, Roll, dot}};

// Initial ride calibration stretched the entire Light frame by 22% and
// flattened the Ultra by 14.6% to reach the pegs. Fit the chassis around
// the fixed saddle/crown line instead. Only the hangers span the difference.
pub(super) fn chassis_ratio(bike: Bike) -> f32 {
    match bike { Bike::Light => 1.075, Bike::Ultra => 0.980, Bike::Volta | Bike::Ember | Bike::Arctic => 1.0 }
}

// Return the calibrated platform to its measured rider height after the
// chassis change. This is the inverse of the shader's *rigid* frame map,
// composed with the old one. Keep the entire contact plane, not just a
// point on the pedal. The peg carrier's inboard root follows the new case.
fn shoe_datum(bike: Bike, position: &mut [f32; 3], normal: Option<&mut [f32; 3]>) {
    let (original, intercept, slope) = match bike {
        Bike::Light => (1.220, 0.8395207, 0.1025908),
        Bike::Ultra => (0.854, 0.9216862, 0.0725577),
        Bike::Volta | Bike::Ember | Bike::Arctic => return,
    };
    let ratio = original / chassis_ratio(bike);
    let hinge = intercept + slope*position[2];
    position[1] = hinge + ratio*(position[1] - hinge);
    let Some(normal) = normal else { return };
    let [nx,ny,nz] = *normal;
    let ny = ny/ratio;
    let nz = nz - slope*(1. - ratio)*ny;
    let length = nx.hypot(ny).hypot(nz);
    *normal = [nx,ny,nz].map(|n| n/length);
}

// Only the two checked manual steering assemblies. Include both gold
// stripes on the Ultra blade. Exclude the Light's lamp side plates above
// the attachment and the fork seals below it. Positions are crown-local.
pub(super) fn front_blade(bike: Bike, v: &Vertex) -> bool {
    let [x,y,z] = v.position;
    // The XE front fender has its own material, separate from the board and guards.
    if bike == Bike::Arctic { return matches!(v.rgba, [23,26,33,_]); }
    // Ember's long nose reaches the crown's height. The shield ends
    // 133 mm forward of the pivot and the slider guards lie below -310.
    if bike == Bike::Ember {
        return z > 0.080 && y > -0.20 && (z > 0.135 || y < -0.06) && x.abs() < 0.111
            && matches!(v.rgba, [235,22,36,_] | [255,55,48,_]);
    }
    if z <= 0.025 || !(-0.225..-0.050).contains(&y) { return false; }
    match bike {
        Bike::Light => matches!(v.rgba, [38,39,49,_]) && x.abs() < 0.063
            && !(x.abs() < 0.020 && z < 0.160 && y > -0.064),
        Bike::Ultra => matches!(v.rgba, [246,246,248,_] | [255,232,27,_]) && x.abs() < 0.089,
        Bike::Volta | Bike::Ember | Bike::Arctic => false,
    }
}

// Extend the leading edge beyond the hub instead of enlarging the crown,
// forks and controls along with it. The high Sanchez guard gets a dropped
// nose. Lift the other blade a little at its long downward rake. The
// decals and bevels share the same affine map and inverse-transpose normal.
fn shape_blade(bike: Bike, v: &mut Vertex, full_ultra: bool) {
    let reach = v.position[2] - 0.160;
    if reach <= 0. || !front_blade(bike, v) { return; }
    let (extra, lift) = match bike {
        Bike::Light => (0.230, -0.045),
        Bike::Ultra => (0.135, 0.082),
        Bike::Volta | Bike::Ember | Bike::Arctic => return,
    };
    // The full-size blade already reaches 128 mm beyond its hub.
    let extra = if full_ultra { 0.035 } else { extra };
    v.position[1] += lift * reach;
    v.position[2] += extra * reach;
    let [nx,ny,nz] = v.normal;
    let nz = (nz - lift*ny) / (1. + extra);
    let length = nx.hypot(ny).hypot(nz);
    v.normal = [nx,ny,nz].map(|n| n/length);
}

// Mirror the same bend on either side of the bike. The inner end is
// fixed, the transition is affine, and the outer assembly moves rigidly.
// A linear offset keeps the long, thin faces on cables and teeth planar.
fn bend(v: &mut Vertex, inner: f32, outer: f32, [dx, dy, dz]: [f32; 3]) {
    let x = v.position[0];
    let span = outer - inner;
    let t = (x.abs() - inner) / span;
    if t <= 0. { return; }
    let weight = t.min(1.);
    v.position[0] += x.signum() * dx * weight;
    v.position[1] += dy * weight;
    v.position[2] += dz * weight;
    if t < 1. {
        // Inverse transpose of the lateral stretch and the Y/Z shear.
        let [nx, ny, nz] = v.normal;
        let nx = (nx * span - x.signum() * (ny * dy + nz * dz)) / (span + dx);
        let length = nx.hypot(ny).hypot(nz);
        v.normal = [nx, ny, nz].map(|a| a / length);
    }
}

// The relaxed hand closes around the grip but can pass through the hooked
// end of the lever. Open the reach ahead of the fingers, starting beyond
// the perch. The rubber ends at Z=-64 mm on the Light and -66 on the Ultra.
// Move the Ultra's guard, bolts and blade together, not the grip or cap.
fn finger_room(v: &mut Vertex, bike: Bike) {
    let [x, y, z] = v.position;
    if x.abs() >= 0.45 || !(0.13..0.27).contains(&y) || !(-0.060..0.070).contains(&z) {
        return;
    }
    let perch = match bike {
        Bike::Light => 0.241,
        Bike::Ultra => 0.276,
        Bike::Volta | Bike::Ember | Bike::Arctic => return,
    };
    bend(v, perch, perch + 0.045, [0., 0., 0.007]);
}

// Closed, chamfered alloy carrier. Use distinct vertices on each flat so
// the narrow bevel catches light independently of the adjacent faces.
// Two rings, eight sides and two caps = 48 vertices, 84 indices.
fn carrier(frame: &mut Part, start: [f32; 3], end: [f32; 3], thin: f32, wide: f32) {
    let cross = |[x,y,z]: [f32; 3], [a,b,c]: [f32; 3]| [y*c-z*b, z*a-x*c, x*b-y*a];
    let delta = |a: [f32; 3], b: [f32; 3]| std::array::from_fn(|i| a[i] - b[i]);
    let unit = |v: [f32; 3]| {
        let length = dot(v, v).sqrt();
        v.map(|x| x / length)
    };
    // Both the inclined stay and the horizontal rail run across the bike.
    let axis = unit(delta(end, start));
    let u = unit(cross(axis, [0., 0., 1.]));
    let v = cross(axis, u);
    let ring = |center: [f32; 3]| -> [[f32; 3]; 8] {
        [(1.,0.78), (0.65,1.), (-0.65,1.), (-1.,0.78),
         (-1.,-0.78), (-0.65,-1.), (0.65,-1.), (1.,-0.78)]
            .map(|(a,b)| std::array::from_fn(|i| center[i] + u[i]*thin*a + v[i]*wide*b))
    };
    let mut face = |points: &[[f32; 3]]| {
        let base = frame.vertices.len() as u16;
        let normal = unit(cross(delta(points[1], points[0]), delta(points[2], points[0])));
        frame.vertices.extend(points.iter().map(|&position| Vertex {
            position, normal, rgba: [102,103,116,255],
        }));
        for i in 2..points.len() as u16 {
            frame.indices.extend([base, base+i-1, base+i]);
        }
    };
    let (mut a, b) = (ring(start), ring(end));
    for i in 0..8 {
        let j = (i+1) % 8;
        face(&[a[i], a[j], b[j], b[i]]);
    }
    a.reverse();
    face(&a);
    face(&b);
}

// The Light's platforms sit behind the arch, the Ultra's above the sole.
// Move both *whole* platforms in frame space, independently
// of the rider. The fixed pivots stay on the case. Close the gap with a
// diagonal hanger and a rail under the teeth, before AO and shadow drawing.
fn fit_platforms(asset: &mut Asset, bike: Bike, [inner, y0, z0]: [f32; 3], [dx, dy, dz]: [f32; 3]) -> bool {
    if asset.parts.iter().map(|p| p.vertices.len()).sum::<usize>() + 4*48 > 65_535
        || asset.parts.iter().map(|p| p.indices.len()).sum::<usize>() + 4*84 > 144_000
    {
        return false;
    }
    let frame = &mut asset.parts[0];
    let platform = |v: &Vertex| {
        let [x,y,z] = v.position;
        let x = x.abs();
        let z = (z - z0).abs();
        if (y - y0).abs() > 0.012 || z > 0.023 { return false; }
        match v.rgba {
            [175,180,186,_] => (z - 0.022).abs() < 0.0001
                && ((x - inner).abs() < 0.0001 || (x - inner - 0.082).abs() < 0.0001),
            [102,103,116,_] => (0.001..0.083).contains(&(x - inner)),
            _ => false,
        }
    };
    // Require the original heel, edge and teeth on both sides. Never tear
    // a plate away from a shared triangle on a different revision.
    let mut marks = [0u8; 2];
    for v in frame.vertices.iter().filter(|v| platform(v)) {
        let x = v.position[0];
        marks[usize::from(x > 0.)] |= if v.rgba[0] == 102 { 4 } else if x.abs() < inner + 0.001 { 1 } else { 2 };
    }
    if marks != [7, 7] { return false; }
    let selected = |&i: &u16| platform(&frame.vertices[i as usize]);
    if frame.indices.chunks_exact(3).any(|tri| tri.iter().any(selected) && !tri.iter().all(selected)) {
        return false;
    }
    for v in frame.vertices.iter_mut().filter(|v| platform(v)) {
        v.position[0] += v.position[0].signum()*dx;
        v.position[1] += dy;
        v.position[2] += dz;
        shoe_datum(bike, &mut v.position, Some(&mut v.normal));
    }
    let [x, y, z] = [inner + dx, y0 + dy - 0.006, z0 + dz];
    for side in [-1., 1.] {
        let root = [side*(inner - 0.004), y0 + 0.003, z0];
        let first = frame.vertices.len();
        carrier(frame, [side*(x - 0.006), y, z], [side*(x + 0.080), y, z], 0.007, 0.020);
        for v in &mut frame.vertices[first..] {
            shoe_datum(bike, &mut v.position, Some(&mut v.normal));
        }
        let mut knee = [side*(x + 0.004), y, z];
        shoe_datum(bike, &mut knee, None);
        carrier(frame, root, knee, 0.010, 0.014);
    }
    true
}

// The Light's upswept cushion and the top of the guard protruded through
// the seated rider. Shorten the cushion about the seat datum, lower its
// rear and stretch the guard back to its original tip above the tire.
// Use a single affine transform per piece to keep the long panels planar.
fn tuck_light_tail(v: &mut Vertex) {
    let [_, y, z] = v.position;
    let (scale_y, shear, scale_z) = match v.rgba {
        [38,39,49,_] if y > 0.8 && z < -0.45 => {
            // At z = -.46 the overlap follows the shortened seat. The
            // free end at -.6275 is fixed in Z even at full compression.
            (0.55, -0.42, 1. + 0.22*(0.46 - 0.0925)/(0.6275 - 0.46))
        }
        [39,37,43,_] => (1., 0.176, 0.78),
        [38,39,49,_] if y > 0.723 && z < -0.10 => (1., 0.155, 0.78),
        [29,31,35,_] | [255,48,48,_] if (0.74..0.765).contains(&y) && (-0.322..-0.275).contains(&z)
            => (1., 0.155, 0.78),
        _ => return,
    };
    if shear < 0. {
        v.position[1] = 0.785 + scale_y*(y-0.822) + shear*(z+0.46);
        v.position[2] = -0.6275 + scale_z*(z+0.6275);
    } else {
        v.position[1] += shear*(z+0.0925);
        v.position[2] = -0.0925 + scale_z*(z+0.0925);
    }
    let [nx,ny,nz] = v.normal;
    let ny = ny / scale_y;
    let nz = (nz - shear*ny) / scale_z;
    let length = nx.hypot(ny).hypot(nz);
    v.normal = [nx,ny,nz].map(|a| a / length);
}

// Prior palm datum: -.46 + .92 * (.94878 + .206 + .078). Use the
// new origin and full-size steering assembly to recover that height.
pub(super) const ULTRA_GRIP_LIFT: f32 = 0.039_378;

// Measured centre of each Ember rubber grip in steering space (metres).
// With the Manchez saddle at 378 mm, the full Ultra's corresponding palm
// centres lie 328.44 mm either side, 673.94 mm up and 275.33 mm forward.
// Apply the correction to the entire outer control assembly, not the rider.
const EMBER_GRIP: [f32; 3] = [0.336_334, 0.209_330, -0.104_033];
const EMBER_RIDER: f32 = 0.86;
const EMBER_CROWN: [f32; 2] = [0.994_809_4, 0.390_233_5];
const EMBER_REACH: [f32; 3] = [
    0.328_44 / EMBER_RIDER - EMBER_GRIP[0],
    (0.673_94 + 0.47) / EMBER_RIDER - EMBER_CROWN[0] - EMBER_GRIP[1],
    0.275_33 / EMBER_RIDER - EMBER_CROWN[1] - EMBER_GRIP[2],
];

// Length changes about the saddle. Use the post-bend reach here too,
// otherwise each bar revision changes where the hand lands at full length.
pub(super) fn ember_grip_shift(width: f32, length: f32) -> f32 {
    let span = EMBER_CROWN[1] + EMBER_GRIP[2] + EMBER_REACH[2] - EMBER_SEAT_Z;
    span * (width / length - 1.).clamp(EMBER_RIDER - 1., 0.)
}

pub(super) fn valid_grip(mm: i32) -> bool {
    (-20..=20).contains(&mm) && mm % 2 == 0
}

// stabilizeControls cancels fork travel above the crown, leaving the
// steering X scale on both grips. Convert the trim to model space using
// that axis, never the loaded fork Y or Ember's adjustable frame length.
pub(super) fn grip_trim(mm: i32, fork: &[f32;16]) -> f32 {
    if mm == 0 || !valid_grip(mm) { return 0.; }
    let scale = fork[0].hypot(fork[1]).hypot(fork[2]);
    if !(0.799..=1.201).contains(&scale) { return 0.; }
    mm as f32 * 0.001 / scale
}

// Reach follows the turned bar. Ember can lengthen independently of
// the transverse and vertical axes, so use its actual fore/aft axis.
pub(super) fn grip_reach(mm: i32, fork: &[f32;16]) -> f32 {
    if mm == 0 || !valid_grip(mm) { return 0.; }
    let length = fork[8].hypot(fork[9]).hypot(fork[10]);
    if !(0.799..=1.201).contains(&length) { return 0.; }
    mm as f32 * 0.001 / length
}

/// Apply the fixed part of the fit once, before occlusion and GPU upload.
/// The donor owns the rider's skeleton. Aim for the normal riding pose,
/// never chase the moving hand or planted foot of an idle animation.
pub(super) fn rider_contacts(asset: &mut Asset, bike: Bike) {
    if asset.mode != Mode::Manual || Status::new(bike, asset).front_in == 0 { return; }
    // Right and left grips are 126 mm long. Move their centres forward
    // from the wrist toward the palm. The grip, cap and controls stay
    // together through steering. The shader still handles fork travel.
    // The Light's bar ends sat under the palms in the front view. Shift
    // the outer controls to the same grip span as the larger rig while
    // keeping the original 126 mm grip length and crown location.
    let (inner, outer, reach) = match bike {
        Bike::Light => (0.122, 0.255, [0.035, -0.014, 0.042]),
        Bike::Ultra => (0.146, 0.262, [0., 0.006, 0.012]),
        // The Ember pad ends at 123 mm, its fasteners at 128 mm. Leave
        // those fixed and complete the bend before the switch at 228 mm.
        Bike::Ember => (0.130, 0.225, EMBER_REACH),
        // On the compact Volta lower the bars 12 mm and open the grips
        // toward the Light's 357 mm half-span.
        Bike::Volta => (0.120, 0.195, [0.063, -0.012, 0.031]),
        // Controls and footrests are authored in the Manchez rider basis.
        Bike::Arctic => return,
    };
    let full = bike == Bike::Ultra && asset.ultra_1380;
    // Carry the entire outer control assembly inboard and back. Keep
    // the riser and the steering pivot fixed. Lift is crown compensated.
    let reach = if full { [-0.02856, 0.006, -0.021953] } else { reach };
    for v in &mut asset.parts[1].vertices {
        shape_blade(bike, v, full);
        finger_room(v, bike);
        let [x, y, z] = v.position;
        // Include the low cable arc on the integrated controls. Start
        // outboard of the fixed number board, display, pad and clamps.
        let base = if matches!(bike, Bike::Ember | Bike::Volta) { 0.060 } else { 0.074 };
        if x.abs() < 0.45 && (base..0.30).contains(&y) && z.abs() < 0.13 {
            bend(v, inner, outer, reach);
        }
    }
    // In the side orbits the rails intersected the heel. Move the full
    // plates toward the arch, inboard and down. Keeping the outer end
    // tucked in retains clearance on a bank with both shocks compressed.
    let (waist, base, shift, extension) = match bike {
        Bike::Light => (0.946, [0.082, 0.348, -0.1625], [0.032,-0.030,0.1085], [0.020,-0.016,0.038]),
        Bike::Ultra => (0.920, [0.097, 0.418, -0.1900], [0.037,-0.1255,0.1020], [0.023,-0.010,0.032]),
        Bike::Volta | Bike::Ember | Bike::Arctic => return,
    };
    // Centre the 82 mm platforms under the boots at full size. The Y
    // offset includes the inverse 0.854 shoe datum around the frame hinge.
    let shift = if full { [0.023, -0.0915, 0.09904] } else { shift };
    let rigid_pegs = fit_platforms(asset, bike, base, shift);
    let [mount, heel_y, heel_z] = base;
    for v in &mut asset.parts[0].vertices {
        let [x, y, z] = v.position;
        if matches!(v.rgba, [39,37,43,_]) {
            // Narrow the cushion by 4â€“7 mm per side for the inner thighs.
            // Keep its centreline and seated reference point.
            v.position[0] *= waist;
            if full {
                // Lowering the entire frame instead would bottom the
                // fork on the shallowest observed road plane.
                v.position[1] -= 0.0131;
                v.position[2] += 0.00184;
            }
            let [nx, ny, nz] = v.normal;
            let nx = nx / waist;
            let length = nx.hypot(ny).hypot(nz);
            v.normal = [nx, ny, nz].map(|a| a / length);
        } else if !rigid_pegs && matches!(v.rgba, [175,180,186,_] | [102,103,116,_])
            && (y - heel_y).abs() < 0.012 && (z - heel_z).abs() < 0.023
            && x.abs() > mount + 0.001 && x.abs() < mount + 0.084
        {
            // Bring the outer edge under the sole. Both alloys must follow
            // the same plane so the steel teeth stay on the platform.
            bend(v, mount, mount + 0.082, extension);
        }
        if bike == Bike::Light { tuck_light_tail(v); }
    }
}

pub(super) fn cycle(current: u8, choices: &[u8], step: i32) -> u8 {
    let index = choices.iter().position(|&v| v == current).unwrap_or(0);
    choices[(index as i32 + step.signum()).rem_euclid(choices.len() as i32) as usize]
}

type Matrix = [f32; 16];

const EMBER_SEAT_Z: f32 = -0.196;

// Local Y (height) and Z (longitudinal) of the rider contact line.
pub(super) fn saddle(bike: Bike) -> (f32, f32) {
    match bike {
        Bike::Light => (0.830031, -0.0925),
        Bike::Ultra => (0.910077, -0.16),
        Bike::Volta => (0.821, -0.113),
        Bike::Ember => (0.986, EMBER_SEAT_Z),
        Bike::Arctic => (0.870, -0.169),
    }
}

fn ember_dimensions(length: f32) -> (f32, f32) {
    let rider = length.min(EMBER_RIDER * length.max(1.));
    (rider, (rider - length) * EMBER_SEAT_Z)
}

pub(super) fn axle_offsets(s: &Session) -> u32 {
    if s.fit.stock || s.fit.front_in == 0 || s.asset.mode != super::Mode::Manual { return 0; }
    let scale = s.fit.percent as f32 * 0.01;
    let shift = match s.bike {
        Bike::Ember => ember_dimensions(scale).1,
        Bike::Ultra if s.asset.ultra_1380 => 0.,
        Bike::Arctic => 0.,
        _ => return 0,
    };
    let parts = s.asset.rig.parts;
    let mm = |z: f32| ((scale*z + shift)*1000.).round() as i32 + 10*s.fit.forward_cm;
    let front = mm(parts.front.pivot[2]);
    let rear = -mm(parts.rear.pivot[2]);
    if !(200..=1100).contains(&front) || !(200..=1100).contains(&rear)
        || !(1050..=1800).contains(&(front + rear)) { return u32::MAX; }
    front as u32 | ((rear as u32) << 16)
}

pub(super) fn place(s: &Session, mut base: Placement, roll: Roll, steer: f32, contact: bool,
    extension: f32) -> Option<([Matrix; 4], f32)> {
    let mut rig = s.asset.rig;
    if s.fit.front_in == 0 {
        return Some((rig.pose(base, steer, roll, ImportOrigin::Pivot)?.map(Placement::column_major), 0.));
    }

    // The floor sample is a local distance learned at rest, never a world
    // height. The tires follow the chassis over ramps, jumps and wheelies.
    let (seat_y, seat_z) = saddle(s.bike);
    let fallback = match s.bike {
        Bike::Light | Bike::Volta => -0.36,
        Bike::Ultra | Bike::Ember | Bike::Arctic => -0.44,
    };
    // Ember shares Manchez's seated animation. Extend the 86% fit about
    // the saddle, maintaining rider width and height up to full length.
    // Carry the SAME stretch into both pivots, the steering axis and the
    // two body matrices. Never stretch wheel meshes or rolling radii.
    let mut along = 1.;
    let mut forward = s.fit.forward_cm as f32 * 0.01;
    let mut seat_z = seat_z;
    if s.bike == Bike::Ember && base.scale > EMBER_RIDER {
        let length = base.scale;
        let (rider, shift) = ember_dimensions(length);
        along = length / rider;
        for (p, z) in base.origin.iter_mut().zip(base.forward) { *p += z * shift; }
        forward += shift;
        base.scale = rider;
        seat_z *= along;
        rig.parts.steering.pivot[2] *= along;
        rig.parts.front.pivot[2] *= along;
        rig.parts.rear.pivot[2] *= along;
        rig.steering_axis[2] *= along;
        let norm = dot(rig.steering_axis, rig.steering_axis).sqrt();
        rig.steering_axis = rig.steering_axis.map(|x| x / norm);
    }
    let (datum, slope) = s.road.map_or((s.floor_m.unwrap_or(fallback), 0.), |p| (p.height, p.slope));
    let floor = datum + s.fit.ground_cm as f32 * 0.01;
    let h = s.fit.height_cm as f32 * 0.01;
    let parts = rig.parts;
    let fork = parts.steering.pivot;
    let rear = parts.rear.pivot;
    let front = parts.front.pivot;
    // Keep full-sized rolling circles even if the rider needs a shorter
    // frame. Fit within suspension travel and keep the axle positions in Z.
    let measured = contact && s.road.is_some();
    // The Light's floor datum sits 14 cm higher than the Ultra's. At a
    // measured -50 cm with a 10% local grade the downhill axle needs about
    // 25 cm of travel. Leave room for steering, but cap the extension even
    // on a scaled-up rig. No extra reach from a parked fallback or in air.
    let droop = match (measured, s.bike) {
        (true, Bike::Light | Bike::Volta) => -0.28 / base.scale.max(1.),
        (true, Bike::Ultra | Bike::Ember | Bike::Arctic) => -0.20,
        (false, _) => -0.15,
    };
    // Ember has full-size wheels but a short rider basis. A 150 mm
    // local stop leaves only 129 mm of usable fork travel. The shallow
    // measured Manchez road (-370 mm) needs 148 mm at the front. Allow
    // the normal 150 mm only on a fresh pair. At the rear stop before
    // the rigid footrest correction reaches its 0.39 shader limit
    // (637.795 * (1 - 1.047 / 1.39) = 157.38 mm in model space).
    let bump = if measured && s.bike == Bike::Ember {
        0.15 / base.scale.clamp(EMBER_RIDER, 1.)
    } else { 0.15 };
    let correction = |pivot: [f32; 3], radius: f32, stop: f32| {
        // Each axle sits over a different point on the measured plane.
        // Tread compresses slightly under load. The rider datum, handling
        // and the rolling diameter stay independent of the chosen rim.
        let axle_z = forward + base.scale * pivot[2];
        let support = radius * (1. + slope * slope).sqrt();
        let compression = if contact { 0.008 } else { 0. };
        let axle_y = floor + slope * axle_z + support - compression;
        ((axle_y - h) / base.scale - pivot[1]).clamp(droop, stop)
    };
    let radius = parts.front.radius?;
    let mut df = correction(front, radius, bump);
    let mut projection = 1.;
    if measured && steer.abs() > 1e-5 && base.up[2] > 0.8 {
        // Steering around the raked head tube moves the hub and tilts
        // the rolling circle. Solve travel along the *turned* fork. The
        // probes supply longitudinal grade, with level crossfall assumed.
        let turn = rig.steer(steer);
        let normal = [-base.right[2] / base.up[2], 1., -slope];
        let travel = dot(normal, turn([0., 1., 0.]));
        if travel > 0.6 {
            projection = travel;
            let offset = turn(std::array::from_fn(|i| front[i] - fork[i]));
            let hub = std::array::from_fn(|i| fork[i] + offset[i]);
            let axial = dot(normal, turn([1., 0., 0.]));
            let support = radius * (dot(normal, normal) - axial * axial).max(0.).sqrt();
            let target = floor + slope * forward - h + support - 0.008;
            df = ((target / base.scale - dot(normal, hub)) / travel).clamp(droop, bump);
        }
    }
    let dr = correction(rear, parts.rear.radius?, bump.min(0.157));
    // The fitted saddle, fingers and pegs are the *laden* reference. Raise
    // the empty sprung mass only as far as BOTH ends have droop remaining.
    // Resolve the wheels first, before moving any sprung part. Compensating
    // only along the turned fork holds height but slides the contact patch.
    let local = if measured && extension > 0. {
        (extension / base.scale)
            .min(dr - droop)
            .min((df - droop) * projection.min(1.))
            .max(0.)
    } else { 0. };
    let applied = local * base.scale;
    rig.parts.front.pivot[1] += df;
    rig.parts.rear.pivot[1] += dr;
    let mut mounts = rig.pose(base, steer, roll, ImportOrigin::Pivot)?;
    mounts[2].scale = 1.;
    mounts[3].scale = 1.;
    let mut m = mounts.map(Placement::column_major);

    // Extend the fork about the crown in steering space. This keeps the
    // axle inside the fork at full lock and under chassis lean.
    let drop = front[1] - fork[1];
    let fork_scale = 1. + df / drop;
    for i in 0..3 {
        let offset = base.up[i] * applied;
        m[0][12+i] += offset;
        m[1][12+i] += offset;
        // At the hub, deltaY * drop cancels the entire crown offset.
        // The steering shader removes this shear above the clamps.
        m[1][4+i] = m[1][4+i] * fork_scale - offset / drop;
    }

    // The swingarm is baked into the body. Apply an affine correction whose
    // displacement is zero along the seat-to-crown line, and dr at the hub.
    let slope = (fork[1] - seat_y) / (fork[2] - seat_z);
    let intercept = seat_y - slope * seat_z;
    let k = (dr - local) / (rear[1] - slope * rear[2] - intercept);
    for i in 0..3 {
        let dy = m[0][4+i] * k;
        m[0][4+i] += dy;
        m[0][8+i] -= dy * slope;
        m[0][12+i] -= dy * intercept;
    }
    if along != 1. {
        for matrix in &mut m[..2] {
            for v in &mut matrix[8..11] { *v *= along; }
        }
    }
    m.iter().flatten().all(|v| v.is_finite()).then_some((m, applied))
}

#[cfg(test)]
mod tests {
    use crate::emoto::{Bike, Mode, Sample, SampleV2, Session, Vertex, pack};
    use std::{sync::Arc, time::{Duration, Instant}};

    const RADIUS: f32 = 0.3113;

    fn point(position: [f32; 3], rgba: [u8; 4]) -> Vertex {
        Vertex { position, normal: [0., 0.6, 0.8], rgba }
    }

    fn near(p: [f32; 3], q: [f32; 3]) {
        assert!((0..3).all(|i| (p[i]-q[i]).abs() < 1e-6), "{p:?} vs {q:?}");
    }

    // Compare rendered contact positions against the previous ride
    // calibration rather than comparing the intermediate mesh coordinates.
    fn contact(bike: Bike, v: Vertex, target: [f32; 3]) {
        let (previous, base, slope) = match bike {
            Bike::Light => (1.220, 0.8395207, 0.1025908),
            Bike::Ultra => (0.854, 0.9216862, 0.0725577),
            Bike::Volta | Bike::Ember | Bike::Arctic => unreachable!("integrated peg mounts"),
        };
        let height = |[x, y, z]: [f32; 3], ratio: f32| {
            let mid = base + slope*z;
            [x, mid + (y-mid)*ratio, z]
        };
        near(height(v.position, super::chassis_ratio(bike)), height(target, previous));
        assert!((super::dot(v.normal, v.normal) - 1.).abs() < 1e-5);
    }

    fn ultra_platforms() -> super::Asset {
        let mut asset = pack::tests::fixture(Bike::Ultra, Mode::Manual);
        let mounts = &mut asset.rig.parts;
        mounts.front.pivot = [0., 0.3213, 0.69];
        mounts.rear.pivot = [0., 0.3273, -0.69];
        mounts.steering.pivot = [0., 0.94878, 0.3734105];
        let frame = &mut asset.parts[0];
        for side in [-1., 1.] {
            let silver = [175,180,186,255];
            let idx = frame.vertices.len() as u16;
            frame.vertices.extend([
                point([side*0.097, 0.4075, -0.212], silver),
                point([side*0.179, 0.4225, -0.212], silver),
                point([side*0.097, 0.4225, -0.168], silver),
                point([side*0.166, 0.4285, -0.1755], [102,103,116,255]),
                point([side*0.0975, 0.408, -0.191], silver),
            ]);
            frame.indices.extend([idx,idx+1,idx+2]);
        }
        asset
    }

    #[test]
    fn rider_fit_uses_the_foot_hangers_instead_of_scaling_the_whole_chassis() {
        for (bike, y, z, sign) in [
            (Bike::Light, 0.318, -0.054, -1.),
            (Bike::Ultra, 0.2925, -0.088, 1.),
        ] {
            assert!((1. - super::chassis_ratio(bike)).abs() < 0.08);
            let mut v = point([0.18,y,z], [175,180,186,255]);
            let before = v.position;
            super::shoe_datum(bike, &mut v.position, Some(&mut v.normal));
            assert!(sign*(v.position[1]-y) > 0.060);
            contact(bike, v, before);
            // The transformed normal stays perpendicular to the heel plane.
            let mut sole = [before[0],y+0.008,z-0.006];
            super::shoe_datum(bike, &mut sole, None);
            let tangent = std::array::from_fn(|i| sole[i]-v.position[i]);
            assert!(super::dot(v.normal, tangent).abs() < 1e-6);
        }
    }

    #[test]
    fn front_guards_and_stripes_follow_the_fork_and_clear_the_unscaled_tire() {
        // Representative lower edges in steering space. Testing here avoids
        // any camera assumption: the fork, guard and wheel turn together.
        for (bike, rgb, tip, hub, radius, drop) in [
            (Bike::Light, [38,39,49,255], [0.018,-0.093,0.412], 0.3151, 0.3113, 0.5602695),
            (Bike::Ultra, [246,246,248,255], [0.028,-0.145,0.444], 0.3166, 0.3213, 0.62748),
        ] {
            let mut v = point(tip, rgb);
            super::shape_blade(bike, &mut v, false);
            assert!(super::front_blade(bike, &v));
            assert!(v.position[2] - tip[2] > 0.035);
            assert!((super::dot(v.normal, v.normal)-1.).abs() < 1e-6);
            if bike == Bike::Ultra {
                let mut stripe = point(tip, [255,232,27,255]);
                super::shape_blade(bike, &mut stripe, false);
                near(stripe.position, v.position);
                near(stripe.normal, v.normal);
            }
            let mut root = point([0.033,-0.082,0.140], rgb);
            let before = root.position;
            super::shape_blade(bike, &mut root, false);
            near(root.position, before);
            let underside = if bike == Bike::Light { 0.118 } else { 0.139 };
            for scale in [0.8_f32,0.92,1.,1.2] {
                for travel in [-0.20,0.,0.08,0.15] {
                    let vertical = scale * (1. - travel / drop);
                    let lift = ((radius + 0.013) / vertical - (drop - underside)).max(0.);
                    for p in [v.position, [0.047,-0.107,0.305]] {
                        let y = p[1] + lift*((p[2]-0.025)/0.205).clamp(0.,1.);
                        let gap = ((y+drop)*vertical).hypot((p[2]-hub)*scale)-radius;
                        assert!(gap > 0.010, "{bike:?} scale {scale} travel {travel}: {gap}");
                    }
                }
            }
        }
        for p in [[0.018,-0.063,0.151], [0.061,-0.241,0.165], [0.32,0.174,-0.04]] {
            assert!(!super::front_blade(Bike::Light, &point(p, [38,39,49,255])));
        }
    }

    #[test]
    fn ultra_platforms_move_rigidly_and_clear_the_banked_road() {
        let mut asset = ultra_platforms();
        let before = asset.parts[0].vertices.len();
        let old_indices = asset.parts[0].indices.len();
        super::rider_contacts(&mut asset, Bike::Ultra);
        let frame = &asset.parts[0];
        assert_eq!(frame.vertices.len(), before + 4*48);
        assert_eq!(frame.indices.len(), old_indices + 4*84);
        for (side, idx) in [(-1.,3), (1.,8)] {
            contact(Bike::Ultra, frame.vertices[idx], [side*0.134, 0.282, -0.110]);
            contact(Bike::Ultra, frame.vertices[idx+1], [side*0.216, 0.297, -0.110]);
            contact(Bike::Ultra, frame.vertices[idx+2], [side*0.134, 0.297, -0.066]);
            contact(Bike::Ultra, frame.vertices[idx+3], [side*0.203, 0.303, -0.0735]);
            near(frame.vertices[idx+4].position, [side*0.0975, 0.408, -0.191]);
        }
        for t in frame.indices[old_indices..].chunks_exact(3) {
            let [a,b,c] = [t[0],t[1],t[2]].map(|i| frame.vertices[i as usize]);
            let [x,y,z] = std::array::from_fn(|i| b.position[i] - a.position[i]);
            let [u,v,w] = std::array::from_fn(|i| c.position[i] - a.position[i]);
            let normal = [y*w-z*v, z*u-x*w, x*v-y*u];
            assert!(super::dot(normal, a.normal) > 1e-8);
            assert!((super::dot(a.normal, a.normal) - 1.).abs() < 1e-5);
            assert_eq!(a.normal, b.normal);
            assert_eq!(a.normal, c.normal);
        }
        // Conservative simultaneous limits for the default Ultra fit:
        // highest measured floor, up >= .85, either bank and either grade.
        // The pegs are on the frame, so steering angle does not enter.
        for v in &frame.vertices[3..] {
            let [x,y,z] = v.position;
            let hinge = 0.9216862 + 0.0725577*z;
            let fitted = hinge + super::chassis_ratio(Bike::Ultra)*(y-hinge);
            let gap = -0.46 + 0.28 + 0.92*(fitted - 0.62*x.abs() - 0.12*z.abs());
            assert!(gap / 1.184 > 0.020, "low platform at {:?}", v.position);
        }
    }

    #[test]
    fn light_platforms_reach_forward_while_clearing_the_banked_road() {
        let mut asset = pack::tests::fixture(Bike::Light, Mode::Manual);
        let mounts = &mut asset.rig.parts;
        mounts.front.pivot = [0., RADIUS, 0.6275];
        mounts.rear.pivot = [0., RADIUS, -0.6275];
        mounts.steering.pivot = [0., 0.8715695, 0.3124035];
        let frame = &mut asset.parts[0];
        for side in [-1., 1.] {
            let silver = [175,180,186,255];
            let idx = frame.vertices.len() as u16;
            frame.vertices.extend([
                point([side*0.082, 0.3375, -0.1845], silver),
                point([side*0.164, 0.3375, -0.1845], silver),
                point([side*0.164, 0.3525, -0.1405], silver),
                point([side*0.15, 0.3585, -0.1625], [102,103,116,255]),
            ]);
            frame.indices.extend([idx,idx+1,idx+2]);
        }
        super::rider_contacts(&mut asset, Bike::Light);
        let verts = &asset.parts[0].vertices[3..];
        assert_eq!(verts.len(), 8 + 4*48);
        for (side, idx) in [(-1.,0), (1.,4)] {
            contact(Bike::Light, verts[idx], [side*0.114, 0.3075, -0.076]);
            contact(Bike::Light, verts[idx+1], [side*0.196, 0.3075, -0.076]);
            contact(Bike::Light, verts[idx+2], [side*0.196, 0.3225, -0.032]);
            contact(Bike::Light, verts[idx+3], [side*0.182, 0.3285, -0.054]);
        }
        for v in verts {
            let [x,y,z] = v.position;
            let hinge = 0.8395207 + 0.1025908*z;
            let fitted = hinge + super::chassis_ratio(Bike::Light)*(y-hinge);
            let gap = -0.32 + 0.28 + fitted - 0.62*x.abs() - 0.12*z.abs();
            assert!(gap / 1.184 > 0.015, "low platform at {:?}", v.position);
        }
    }

    #[test]
    fn light_tail_tucks_below_seat_and_clears_compressed_tire() {
        let guard = [38,39,49,255];
        let mut seat = point([0.,0.883,-0.46], [39,37,43,255]);
        let mut root = point([0.,0.822,-0.46], guard);
        let mut tip = point([0.,0.895,-0.6275], guard);
        let mut bracket = point([0.,0.719,-0.117], guard);
        for v in [&mut seat, &mut root, &mut tip, &mut bracket] {
            super::tuck_light_tail(v);
            assert!((super::dot(v.normal, v.normal) - 1.).abs() < 1e-5);
        }
        near(seat.position, [0.,0.81832,-0.37915]);
        near(root.position, [0.,0.785,-0.37915]);
        near(tip.position, [0.,0.8955,-0.6275]);
        near(bracket.position, [0.,0.719,-0.117]);
        // The guard stays attached at the seat and clears the full-size
        // tire even at the smallest frame setting and +15 cm of travel.
        for i in 0..=32 {
            let t = i as f32 / 32.;
            let [_,y,z] = std::array::from_fn(|i| root.position[i]*(1.-t) + tip.position[i]*t);
            let hinge = 0.8395207 + 0.1025908*z;
            let fitted = hinge + super::chassis_ratio(Bike::Light)*(y-hinge);
            assert!(0.8*(fitted - RADIUS - 0.15).hypot(z + 0.6275) > RADIUS);
        }
    }

    #[test]
    fn incomplete_shared_or_full_frames_do_not_get_carriers() {
        let mut missing = ultra_platforms();
        missing.parts[0].vertices[6].rgba = [12,34,56,255];
        let fit = |asset: &mut super::Asset| super::fit_platforms(
            asset, Bike::Ultra, [0.097, 0.418, -0.19], [0.037, -0.1255, 0.102]);
        assert!(!fit(&mut missing));
        let mut shared = ultra_platforms();
        shared.parts[0].indices.extend([3,4,7]);
        assert!(!fit(&mut shared));
        let mut full = ultra_platforms();
        full.parts[0].indices.resize(143_850, 0);
        assert!(!fit(&mut full));
        for asset in [missing, shared, full] {
            near(asset.parts[0].vertices[4].position, [-0.179,0.4225,-0.212]);
        }
    }

    #[test]
    fn both_brake_blades_clear_curled_fingers_without_moving_the_grip() {
        for (bike, perch, y, z, span, scale) in [
            (Bike::Light, 0.241, 0.188, -0.084, 0.322, 1.),
            (Bike::Ultra, 0.276, 0.200, -0.086, 0.357, 0.92),
        ] {
            for side in [-1., 1.] {
                let silver = [175, 180, 186, 255];
                let tip = [side*(span + 0.057), y, z + 0.039];
                let mut blade = point(tip, silver);
                let grip = [tip[0], y, z + 0.016];
                let mut rubber = point(grip, [17,17,17,255]);
                let mut shank = point([side*(perch + 0.0225), y, z + 0.042], silver);
                let mut pivot = point([side*perch, y, z + 0.035], silver);
                let anchor = pivot.position;
                for v in [&mut blade, &mut rubber, &mut shank, &mut pivot] {
                    super::finger_room(v, bike);
                }
                near(pivot.position, anchor);
                near(rubber.position, grip);
                near(blade.position, [tip[0], y, tip[2] + 0.007]);
                assert!(scale*(blade.position[2] - rubber.position[2]) > 0.027);
                assert!(super::dot(shank.normal, [side*0.045, 0., 0.007]).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn two_rider_fits_move_controls_as_a_unit_and_keep_the_seat_datum() {
        for bike in [Bike::Light, Bike::Ultra] {
            let mut asset = pack::tests::fixture(bike, Mode::Manual);
            let mounts = &mut asset.rig.parts;
            let (grip, cap, saddle, peg, heel, reach, width, edge) = match bike {
                Bike::Volta | Bike::Ember | Bike::Arctic => unreachable!("integrated controls"),
                Bike::Light => {
                    mounts.front.pivot = [0., 0.3113, 0.6275];
                    mounts.rear.pivot = [0., 0.3113, -0.6275];
                    mounts.steering.pivot = [0., 0.8715695, 0.3124035];
                    ([0.322,0.188,-0.084], 0.39, [0.076,0.830031,-0.0925],
                     [0.164,0.3525,-0.1625], 0.082, [0.357,0.174,-0.042],
                     0.071896, [0.184,0.3365,-0.1245])
                }
                Bike::Ultra => {
                    mounts.front.pivot = [0., 0.3213, 0.69];
                    mounts.rear.pivot = [0., 0.3273, -0.69];
                    mounts.steering.pivot = [0., 0.94878, 0.3734105];
                    ([0.357,0.2,-0.086], 0.425, [0.086,0.910077,-0.16],
                     [0.179,0.4225,-0.19], 0.097, [0.357,0.206,-0.074],
                     0.07912, [0.202,0.4125,-0.158])
                }
            };
            let pivot = [heel, peg[1], peg[2]];
            let seat = [0., saddle[1], saddle[2]];
            let clamp = [0.04,0.12,-0.04];
            let steel = [102,103,116,255];
            let vinyl = [39,37,43,255];
            let tip = [cap,grip[1],grip[2]];
            asset.parts[0].vertices = vec![point(seat,vinyl), point(saddle,vinyl),
                point(pivot,steel), point(peg,[175,180,186,255]), point(peg,steel), point(peg,[29,31,35,255])];
            asset.parts[1].vertices = vec![point(grip,steel), point(tip,steel), point(clamp,steel),
                point([-grip[0],grip[1],grip[2]],steel)];
            let wheel = asset.parts[2].vertices[0].position;
            super::rider_contacts(&mut asset, bike);
            let frame = &asset.parts[0].vertices;
            let bars = &asset.parts[1].vertices;
            near(bars[0].position, reach);
            // The grip and end cap translate together, keeping the original span.
            near(bars[1].position, [cap + (reach[0] - grip[0]),reach[1],reach[2]]);
            near(bars[2].position, clamp);
            near(bars[3].position, [-reach[0],reach[1],reach[2]]);
            near(frame[0].position, seat);
            near(frame[1].position, [width,seat[1],seat[2]]);
            near(frame[2].position, pivot);
            near(frame[3].position, edge);
            near(frame[4].position, edge);
            near(frame[5].position, peg);
            near(asset.parts[2].vertices[0].position, wheel);
        }
    }


    #[test]
    fn ultra_1380_preserves_straight_grips_saddle_and_both_platforms() {
        let fixture = |full| {
            let mut a = ultra_platforms();
            a.ultra_1380 = full;
            a.parts[0].vertices.push(point([0.,0.910077,-0.160], [39,37,43,255]));
            for side in [-1., 1.] {
                a.parts[1].vertices.push(point([side*0.357,0.200,-0.086], [17,17,17,255]));
            }
            super::rider_contacts(&mut a, Bike::Ultra);
            a
        };
        let compact = fixture(false);
        let full = fixture(true);
        let controls = |asset: &super::Asset, size: f32, height: f32, fwd: f32, lift: f32| {
            let grip = |idx: usize| {
                let [x,y,z] = asset.parts[1].vertices[idx].position;
                [size*x, height + size*(0.94878+y+lift), fwd + size*(0.3734105+z)]
            };
            let end = asset.parts[1].vertices.len();
            [grip(end-2), grip(end-1)]
        };
        let a = controls(&compact, 0.92, -0.46, 0., 0.078);
        let b = controls(&full, 1., -0.52, 0.01, super::ULTRA_GRIP_LIFT);
        for side in 0..2 { near(a[side], b[side]); }
        let body = |a: &super::Asset, idx: usize, size: f32, height: f32, fwd: f32| {
            let v = a.parts[0].vertices[idx];
            let [x,y,mut z] = v.position;
            if v.rgba[0] == 39 { z += 0.012; }
            let hinge = 0.9216862 + 0.0725577*z;
            [size*x, height + size*(hinge + 0.980*(y-hinge)), fwd + size*z]
        };
        for idx in [3,4,5,6,8,9,10,11,13] {
            let old = body(&compact, idx, 0.92, -0.46, 0.);
            let new = body(&full, idx, 1., -0.52, 0.01);
            for axis in 0..3 {
                let limit = if idx == 13 { 0.0001 } else { 0.004 };
                assert!((old[axis]-new[axis]).abs() < limit, "{idx} {old:?} {new:?}");
            }
        }
        let mut tip = point([0.028,-0.145,0.4446], [246,246,248,255]);
        super::shape_blade(Bike::Ultra, &mut tip, true);
        assert!((tip.position[2] + 0.3734105 - 0.690 - 0.138).abs() < 0.001);
        assert!((super::dot(tip.normal, tip.normal)-1.).abs() < 1e-6);
    }

    #[test]
    fn ultra_1380_recovers_the_wheelbase_and_holds_measured_pavement() {
        let mut a = ultra_platforms();
        a.ultra_1380 = true;
        a.rig.parts.front.radius = Some(0.3213);
        a.rig.parts.rear.radius = Some(0.3273);
        a.rig.steering_axis = [0.,0.91354626,-0.4067348];
        let mut s = Session::new(Bike::Ultra, 1, Arc::new(a));
        assert_eq!((s.fit.percent,s.fit.height_cm,s.fit.forward_cm), (100,-52,1));
        assert_eq!((s.fit.front_in,s.fit.rear_in), (19,17));
        s.fit.trial = true;
        let now = Instant::now();
        for (floor_m,grade,lock) in [
            (-0.37013322,0.009902712,0.), (-0.488088,0.,0.),
            (-0.488088,0.,-0.60), (-0.488088,0.,0.60),
            (-0.459812,-0.073666,-0.30), (-0.459812,0.073666,0.30),
            (-0.607616,0.,0.),
        ] {
            let pose = riding(grade,lock);
            let sample = SampleV2 { floor_m, ..pose.into() };
            let frame = s.update_road(sample,Some((1.,grade)),true,now).unwrap();
            assert!(frame.contact);
            let road = pose.bike[2] + floor_m * pose.up[2];
            for (i, radius) in [(2,0.3213), (3,0.3273)] {
                let m = frame.transforms[i];
                let gap = m[14] - radius*(1. - m[2]*m[2]).sqrt() - road;
                assert!((-0.009..=-0.007).contains(&gap), "{i} {grade} {lock} {gap}");
            }
            if lock == 0. && grade == 0. {
                let z = |part: usize| frame.transforms[part][13];
                assert!((z(2)-z(3)-1.380).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn inboard_bend_preserves_normals_and_skips_other_rigs() {
        let mut v = point([0.164,0.176,-0.056], [17,17,17,255]);
        super::bend(&mut v, 0.122, 0.255, [0.035,-0.014,0.042]);
        assert!((super::dot(v.normal, v.normal) - 1.).abs() < 1e-6);
        assert!(super::dot(v.normal, [0.168,-0.014,0.042]).abs() < 1e-6);
        for mode in [Mode::Manual, Mode::Parked, Mode::Aligned] {
            let mut other = pack::tests::fixture(Bike::Light, mode);
            let grip = [0.322,0.188,-0.084];
            other.parts[1].vertices[0] = point(grip,[17,17,17,255]);
            super::rider_contacts(&mut other, Bike::Light);
            near(other.parts[1].vertices[0].position, grip);
        }
    }

    fn light() -> Session {
        let mut asset = pack::tests::fixture(Bike::Light, Mode::Manual);
        let parts = &mut asset.rig.parts;
        parts.front.pivot = [0., RADIUS, 0.6275];
        parts.rear.pivot = [0., RADIUS, -0.6275];
        parts.front.radius = Some(RADIUS);
        parts.rear.radius = Some(RADIUS);
        parts.steering.pivot = [0., 0.8715695, 0.3124035];
        asset.rig.steering_axis = [0., 0.8949353, -0.446196];
        let mut session = Session::new(Bike::Light, 1, Arc::new(asset));
        session.fit.trial = true;
        session
    }

    fn riding(slope: f32, steer_rad: f32) -> Sample {
        // Pitch the chassis over flat pavement to give the specified local grade.
        let (sin, cos) = (-slope).atan().sin_cos();
        Sample {
            bike: [0., 0., 1.], right: [1., 0., 0.], forward: [0., cos, sin], up: [0., -sin, cos],
            camera: [0., -5., 2.], camera_right: [1., 0., 0.],
            camera_forward: [0., 1., 0.], camera_up: [0., 0., 1.],
            fov_deg: 65., steer_rad, travel_m: 0.22, speed_mps: 7.,
        }
    }

    #[test]
    fn shipped_grip_centres_match_their_donor_at_every_ember_length() {
        // Measure the shipped rubber on both sides, including the end
        // flanges. Outboard cuts exclude the brake cables and switchgear.
        for bike in Bike::ALL {
            let asset = pack::bundled(bike).unwrap();
            let rgb: [u8; 3] = match bike {
                Bike::Light | Bike::Ultra | Bike::Arctic => [17,17,17],
                Bike::Volta => [37,39,44],
                Bike::Ember => [28,30,34],
            };
            let inner = if matches!(bike, Bike::Ultra | Bike::Arctic) { 0.25 } else { 0.29 };
            let grips = [-1.,1.].map(|side| {
                let mut lo = [f32::INFINITY;3];
                let mut hi = [f32::NEG_INFINITY;3];
                for v in &asset.parts[1].vertices {
                    let [x,y,z] = v.position;
                    if side*x <= inner || y <= 0.13 || z >= -0.01 || v.rgba[..3] != rgb { continue; }
                    for i in 0..3 {
                        lo[i] = lo[i].min(v.position[i]);
                        hi[i] = hi[i].max(v.position[i]);
                    }
                }
                assert!((0.12..0.13).contains(&(hi[0]-lo[0])));
                [0,1,2].map(|i| 0.5*(lo[i]+hi[i]))
            });
            let mut session = Session::new(bike, 1, asset);
            session.fit.trial = true;
            let pose = riding(0.,0.);
            let sample = SampleV2 { floor_m: -0.48814, ..pose.into() };
            let start = if bike == Bike::Ember { 86 } else { 100 };
            for length in start..=100 {
                session.fit.percent = length;
                let f = session.update_road(sample, Some((1.,0.)), true, Instant::now()).unwrap();
                let fork = f.transforms[1];
                let width = fork[0].abs();
                // Above the crown the vertex shader cancels fork travel.
                // In the straight pose its effective Y scale equals X.
                let lift = match bike {
                    Bike::Light => -0.028,
                    Bike::Ultra => super::ULTRA_GRIP_LIFT,
                    _ => 0.,
                };
                let reach = if bike == Bike::Ember { super::ember_grip_shift(width, fork[9]) } else { 0. };
                let (target, tolerance) = match bike {
                    Bike::Ultra | Bike::Ember | Bike::Arctic => ([0.32844,0.67394,0.27533], 0.0001),
                    Bike::Light | Bike::Volta => ([0.357,0.6975,0.2707], 0.002),
                };
                for [x,y,z] in grips {
                    let pos = [x.abs()*width, fork[14]-pose.bike[2]+width*(y+lift),
                               fork[13]-pose.bike[1]+fork[9]*(z+reach)];
                    assert!((0..3).all(|i| (pos[i]-target[i]).abs() < tolerance),
                        "{bike:?} {length}% grip {pos:?}");
                }
            }
        }
    }

    #[test]
    fn grip_reach_tracks_the_turned_controls_at_each_length() {
        let mut fork = [0.;16];
        fork[0] = 0.86;
        fork[5] = 0.74;
        assert_eq!(super::grip_reach(20, &fork), 0.);
        for length in [0.8_f32,0.86,0.92,1.,1.2] {
            for turn in [-0.6_f32,0.,0.6] {
                fork[8] = length * turn.sin();
                fork[10] = length * turn.cos();
                for mm in (-20..=20).step_by(2) {
                    let dz = super::grip_reach(mm, &fork);
                    assert!((length * dz - mm as f32 * 0.001).abs() < 1e-7);
                }
                for mm in [-22,-1,1,22] { assert_eq!(super::grip_reach(mm, &fork), 0.); }
            }
        }
        fork[9] = f32::NAN;
        assert_eq!(super::grip_reach(20, &fork), 0.);
    }

    #[test]
    fn grip_trim_is_constant_in_millimetres_through_bank_scale_and_fork_travel() {
        let mut fork = [0.;16];
        assert_eq!(super::grip_trim(20, &fork), 0.);
        for size in [0.8_f32,0.86,0.92,1.,1.2] {
            // All models use the same transverse scale for their
            // controls. Tilt the steering axis and vary travel separately.
            fork[0] = 0.8*size;
            fork[2] = 0.6*size;
            for travel in [0.73,1.,1.5] {
                fork[5] = size*travel;
                fork[9] = 1.;
                for mm in (-20..=20).step_by(2) {
                    let dy = super::grip_trim(mm, &fork);
                    assert!((size * dy - mm as f32 * 0.001).abs() < 1e-7);
                    // Vertical derivative at the steepest point of trimGrips.
                    assert!(1. + 1.5*dy/0.075 >= 0.49999);
                }
                for mm in [-22,-1,1,22] { assert_eq!(super::grip_trim(mm, &fork), 0.); }
            }
        }
        fork[0] = f32::NAN;
        assert_eq!(super::grip_trim(20, &fork), 0.);
    }

    #[test]
    fn shipped_tire_support_on_recorded_mandy_poses_and_shallow_manchez_road() {
        // Replay the same measured support on every model using its donor.
        // Check the actual rolling circle in the measured plane, including
        // its changing bank and turn, not the model's neutral pivot height.
        let now = Instant::now();
        for bike in Bike::ALL {
            let manchez = matches!(bike, Bike::Ultra | Bike::Ember | Bike::Arctic);
            let poses = if manchez {
                [(-0.48876,0.02164,15.,0.00170),(-0.48814,0.02399,2.9,-0.00136)]
            } else {
                [(-0.47925,-0.02234,15.,-0.00328),(-0.48645,-0.02263,2.9,-0.00309)]
            };
            let asset = pack::bundled(bike).unwrap();
            let mut cases = Vec::new();
            for (floor,pitch,bank,grade) in poses {
                let (s,c) = f32::to_radians(bank).sin_cos();
                let q = f32::sqrt(1.-pitch*pitch);
                let pose = Sample { right: [c,-s*pitch,s*q], forward: [0.,q,pitch],
                    up: [-s,-c*pitch,c*q], speed_mps: 0., travel_m: 0., ..riding(0.,0.) };
                cases.push((pose, floor, grade, bank < 10.));
            }
            if manchez {
                for lock in [-0.6,0.,0.6] {
                    cases.push((riding(0.009902712,lock), -0.37013322, 0.009902712, true));
                }
            }
            for (pose,floor,grade,mounted) in cases {
                let mut session = Session::new(bike, 1, Arc::clone(&asset));
                session.fit.trial = true;
                let sample = SampleV2 { floor_m: floor, ..pose.into() };
                let f = session.update_road(sample, Some((1.,grade)), mounted, now).unwrap();
                assert!(f.contact);
                if matches!(bike, Bike::Ember | Bike::Arctic) && floor > -0.4 {
                    // At maximum measured compression the raised front
                    // guard must still clear the unscaled tire at lock.
                    let fork = f.transforms[1];
                    let vertical = fork[4].hypot(fork[5]).hypot(fork[6]);
                    let parts = asset.rig.parts;
                    let drop = parts.steering.pivot[1] - parts.front.pivot[1];
                    let hub = parts.front.pivot[2] - parts.steering.pivot[2];
                    let radius = parts.front.radius.unwrap();
                    let (underside, root, run) = if bike == Bike::Arctic {
                        (0.115, 0.025, 0.165)
                    } else { (0.11, 0.095, 0.105) };
                    let lift = ((radius+0.013)/vertical - (drop-underside)).max(0.);
                    let mut gap = f32::INFINITY;
                    for v in &asset.parts[1].vertices {
                        if !super::front_blade(bike, v) { continue; }
                        let [_,y,z] = v.position;
                        let rise = lift*((z-root)/run).clamp(0.,1.);
                        gap = gap.min(((y+rise+drop)*vertical).hypot(z-hub)-radius);
                    }
                    assert!(gap.is_finite() && gap > 0.013);
                }
                let n = [0,1,2].map(|i| pose.up[i] + pose.right[i]*pose.right[2]/pose.up[2]
                    - grade*pose.forward[i]);
                for (i,part) in [(2,asset.rig.parts.front),(3,asset.rig.parts.rear)] {
                    let m = f.transforms[i];
                    let v = [0,1,2].map(|k| m[12+k]-pose.bike[k]-floor*pose.up[k]);
                    let axle = super::dot(n,[m[0],m[1],m[2]]);
                    let support = part.radius.unwrap()*(super::dot(n,n)-axle*axle).sqrt();
                    let gap = super::dot(n,v)-support;
                    assert!((gap+0.008).abs() < 0.0001, "{bike:?} {floor} wheel {i}: {gap}");
                }
            }
        }
    }

    #[test]
    fn light_reaches_both_grades_even_while_steering() {
        let mut s = light();
        let now = Instant::now();
        for (floor_m, slope) in [(-0.46725, -0.01718), (-0.50, -0.10), (-0.50, 0.10),
                                 (-0.52, -0.12), (-0.52, 0.12)] {
            for steer in [-0.30, 0., 0.30] {
                let pose = riding(slope, steer);
                let sample = SampleV2 { floor_m, ..pose.into() };
                let frame = s.update_road(sample, Some((1., slope)), true, now).unwrap();
                assert!(frame.contact);
                let road = pose.bike[2] + floor_m * pose.up[2];
                for m in &frame.transforms[2..] {
                    let gap = m[14] - RADIUS * (1. - m[2] * m[2]).sqrt() - road;
                    assert!((-0.009..=0.002).contains(&gap),
                        "grade {slope}, steer {steer}, clearance {gap}");
                }
            }
        }
    }

    #[test]
    fn light_extension_is_capped_and_requires_a_fresh_pair() {
        let mut s = light();
        let now = Instant::now();
        let pose = riding(0., 0.);
        let grounded = Some((1., 0.));
        let sample = SampleV2 { floor_m: -0.62, ..pose.into() };
        for percent in [120, 100] {
            s.fit.percent = percent;
            let capped = s.update_road(sample, grounded, true, now).unwrap();
            let scale = percent as f32 * 0.01;
            let hub = pose.bike[2] - 0.32 + RADIUS * scale;
            for m in &capped.transforms[2..] {
                assert!((m[14] - (hub - 0.28)).abs() < 1e-5);
            }
            // Extra swingarm reach may not move the rider's seat.
            let body = capped.transforms[0];
            let seat = body[14] + 0.830031 * body[6] - 0.0925 * body[10];
            assert!((seat - (pose.bike[2] - 0.32 + 0.830031 * scale)).abs() < 1e-5);
        }
        let hub = pose.bike[2] - 0.32 + RADIUS;
        s.floor_m = Some(-0.62);
        let later = now + Duration::from_millis(100);
        let stale = s.update_road(pose.into(), grounded, true, later).unwrap();
        assert!(s.road.is_none());
        let air = s.update_road(pose.into(), Some((0., 0.)), true, later).unwrap();
        assert!(!air.contact);
        for frame in [stale, air] {
            for m in &frame.transforms[2..] {
                assert!((m[14] - (hub - 0.15)).abs() < 1e-5);
            }
        }
    }
}
