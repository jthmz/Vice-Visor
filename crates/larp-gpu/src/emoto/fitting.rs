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
    // The Light's floor datum sits 14 cm higher than the Ultra's. At a
    // measured -50 cm with a 10% local grade the downhill axle needs about
    // 25 cm of travel. Leave room for steering, but cap the extension even
    // on a scaled-up rig. No extra reach from a parked fallback or in air.
    let droop = match (measured, s.bike) {
        (true, Bike::Light) => -0.28 / base.scale.max(1.),
        (true, Bike::Ultra) => -0.20,
        (false, _) => -0.15,
    };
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

#[cfg(test)]
mod tests {
    use crate::emoto::{Bike, Mode, Sample, SampleV2, Session, pack};
    use std::{sync::Arc, time::{Duration, Instant}};

    const RADIUS: f32 = 0.3113;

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
