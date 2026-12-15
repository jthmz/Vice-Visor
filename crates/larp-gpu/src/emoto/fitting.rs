//! Manual ride geometry for the two measured rigs. The donor still owns
//! collision, rider animations and suspension. Fit the rendered bike to it.
use super::{Bike, Session, pose::{ImportOrigin, Placement, Roll, dot}};

pub(super) fn cycle(current: u8, choices: &[u8], step: i32) -> u8 {
    let index = choices.iter().position(|&v| v == current).unwrap_or(0);
    choices[(index as i32 + step.signum()).rem_euclid(choices.len() as i32) as usize]
}

type Matrix = [f32; 16];

pub(super) fn place(s: &Session, base: Placement, roll: Roll, steer: f32, contact: bool) -> Option<[Matrix; 4]> {
    let mut rig = s.asset.rig;
    if s.fit.front_in == 0 {
        return Some(rig.pose(base, steer, roll, ImportOrigin::Pivot)?.map(Placement::column_major));
    }

    // The floor sample is a local distance learned at rest, never a world
    // height. The tires follow the chassis over ramps, jumps and wheelies.
    let (fallback, seat_y, seat_z) = match s.bike {
        Bike::Light => (-0.36, 0.830031, -0.0925),
        Bike::Ultra => (-0.44, 0.910077, -0.16),
    };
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
    let droop = if measured { -0.20 } else { -0.15 };
    let correction = |pivot: [f32; 3], radius: f32| {
        // Each axle sits over a different point on the measured plane.
        // Tread compresses slightly under load. The rider datum, handling
        // and the rolling diameter stay independent of the chosen rim.
        let axle_z = s.fit.forward_cm as f32 * 0.01 + base.scale * pivot[2];
        let support = radius * (1. + slope * slope).sqrt();
        let compression = if contact { 0.008 } else { 0. };
        let axle_y = floor + slope * axle_z + support - compression;
        ((axle_y - h) / base.scale - pivot[1]).clamp(droop, 0.15)
    };
    let radius = parts.front.radius?;
    let mut df = correction(front, radius);
    if measured && steer.abs() > 1e-5 && base.up[2] > 0.8 {
        // Steering around the raked head tube moves the hub and tilts
        // the rolling circle. Solve travel along the *turned* fork. The
        // probes supply longitudinal grade, with level crossfall assumed.
        let turn = rig.steer(steer);
        let normal = [-base.right[2] / base.up[2], 1., -slope];
        let travel = dot(normal, turn([0., 1., 0.]));
        if travel > 0.6 {
            let offset = turn(std::array::from_fn(|i| front[i] - fork[i]));
            let hub = std::array::from_fn(|i| fork[i] + offset[i]);
            let axial = dot(normal, turn([1., 0., 0.]));
            let support = radius * (dot(normal, normal) - axial * axial).max(0.).sqrt();
            let target = floor + slope * s.fit.forward_cm as f32 * 0.01 - h + support - 0.008;
            df = ((target / base.scale - dot(normal, hub)) / travel).clamp(droop, 0.15);
        }
    }
    let dr = correction(rear, parts.rear.radius?);
    rig.parts.front.pivot[1] += df;
    rig.parts.rear.pivot[1] += dr;
    let mut mounts = rig.pose(base, steer, roll, ImportOrigin::Pivot)?;
    mounts[2].scale = 1.;
    mounts[3].scale = 1.;
    let mut m = mounts.map(Placement::column_major);

    // Extend the fork about the crown in steering space. This keeps the
    // axle inside the fork at full lock and under chassis lean.
    let fork_scale = 1. + df / (front[1] - fork[1]);
    for y in &mut m[1][4..7] { *y *= fork_scale; }

    // The swingarm is baked into the body. Apply an affine correction whose
    // displacement is zero along the seat-to-crown line, and dr at the hub.
    let slope = (fork[1] - seat_y) / (fork[2] - seat_z);
    let intercept = seat_y - slope * seat_z;
    let k = dr / (rear[1] - slope * rear[2] - intercept);
    for i in 0..3 {
        let dy = m[0][4+i] * k;
        m[0][4+i] += dy;
        m[0][8+i] -= dy * slope;
        m[0][12+i] -= dy * intercept;
    }
    m.iter().flatten().all(|v| v.is_finite()).then_some(m)
}
