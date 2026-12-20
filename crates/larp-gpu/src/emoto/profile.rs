//! A bike's visual settings, independent of seat approval and motor audio.
//! Capture and apply recheck the parked spawn. No file I/O under LIVE.
use super::{Bike, LIVE, Session};
use std::time::Instant;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Fit {
    pub bike: Bike,
    pub percent: i32,
    pub forward_cm: i32,
    pub height_cm: i32,
    pub front_in: u8,
    pub rear_in: u8,
    pub ground_cm: i32,
    pub grip_mm: i32,
    pub reach_mm: i32,
    pub style: u8,
}

impl Fit {
    pub fn valid(self) -> bool {
        (80..=120).contains(&self.percent)
            && (-60..=60).contains(&self.forward_cm)
            && (-100..=50).contains(&self.height_cm)
            && (-8..=8).contains(&self.ground_cm)
            && super::fitting::valid_grip(self.grip_mm)
            && super::fitting::valid_grip(self.reach_mm)
            && self.style <= 1
            && match (self.front_in, self.rear_in) {
                (19 | 21, 16 | 17) => true,
                (19 | 21, 19) => self.bike == Bike::Ember,
                (0, 0) => self.ground_cm == 0 && self.grip_mm == 0 && self.reach_mm == 0 && self.style == 0,
                _ => false,
            }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Parked {
    pub fit: Fit,
    generation: u32,
}

const MISSING: &str = "Spawn this bike first.";
const CHANGED: &str = "Bike changed. Check the fit and try again.";

fn snapshot(s: &Session, now: Instant) -> Result<Parked, &'static str> {
    if s.asset.mode != super::Mode::Manual {
        return Err("This bike has a fixed fit.");
    }
    if s.fit.trial {
        return Err("Get off and end the ride trial before fitting.");
    }
    if !s.mount_candidate(now) || !s.frame.as_ref().is_some_and(|f| !f.mounted && s.accepts(f, now)) {
        return Err("Stand beside the parked custom bike and keep it in view.");
    }
    let fit = Fit {
        bike: s.bike,
        percent: s.fit.percent,
        forward_cm: s.fit.forward_cm,
        height_cm: s.fit.height_cm,
        front_in: s.fit.front_in,
        rear_in: s.fit.rear_in,
        ground_cm: s.fit.ground_cm,
        grip_mm: s.fit.grip_mm,
        reach_mm: s.fit.reach_mm,
        style: s.fit.style,
    };
    if !fit.valid() {
        return Err("Unsupported fit. Check your model.");
    }
    Ok(Parked { fit, generation: s.generation })
}

pub fn capture(bike: Bike) -> Result<Parked, &'static str> {
    let live = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    let s = live.as_ref().filter(|s| s.bike == bike).ok_or(MISSING)?;
    snapshot(s, Instant::now())
}

fn replace(s: &mut Session, expected: Parked, fit: Fit, now: Instant) -> Result<Parked, &'static str> {
    if snapshot(s, now)? != expected {
        return Err(CHANGED);
    }
    if !fit.valid() || fit.bike != s.bike || (fit.front_in == 0) != (s.fit.front_in == 0) {
        return Err("Saved fit does not match this bike and rim setup.");
    }
    if fit == expected.fit {
        return Err("This fit is already on the bike.");
    }
    // One all-or-nothing update. Never replay a series of adjustments
    // against a changing scene or carry over an old visibility result.
    s.fit.percent = fit.percent;
    s.fit.forward_cm = fit.forward_cm;
    s.fit.height_cm = fit.height_cm;
    s.fit.front_in = fit.front_in;
    s.fit.rear_in = fit.rear_in;
    s.fit.ground_cm = fit.ground_cm;
    s.fit.grip_mm = fit.grip_mm;
    s.fit.reach_mm = fit.reach_mm;
    s.fit.style = fit.style;
    s.refit(now);
    Ok(Parked { fit, generation: s.generation })
}

pub fn apply(expected: Parked, fit: Fit) -> Result<Parked, &'static str> {
    let mut live = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    replace(live.as_mut().ok_or(MISSING)?, expected, fit, Instant::now())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emoto::{FRESH, Mode, MotorMix, Sample, pack};
    use std::sync::Arc;
    use std::time::Duration;

    fn observed(s: &mut Session, now: Instant, mounted: bool) {
        let sample = Sample {
            bike: [5., 10., 1.],
            right: [1., 0., 0.], forward: [0., 1., 0.], up: [0., 0., 1.],
            camera: [5., 5., 2.],
            camera_right: [1., 0., 0.], camera_forward: [0., 1., 0.], camera_up: [0., 0., 1.],
            fov_deg: 65., steer_rad: 0., travel_m: 0., speed_mps: 0.,
        };
        let frame = s.update(sample, mounted, now).unwrap();
        s.frame = Some(frame.clone());
        s.acknowledge(&frame, now);
    }

    #[test]
    fn measured_rig_replaces_both_rims_paint_and_contact_as_one_fit() {
        let now = Instant::now();
        let bike = Bike::Ultra;
        let mut s = Session::new(bike, 1, Arc::new(pack::tests::fixture(bike, Mode::Manual)));
        observed(&mut s, now, false);
        let plain = snapshot(&s, now).unwrap();
        let custom = Fit {
            front_in: 19, rear_in: 16, ground_cm: -3, grip_mm: -12, reach_mm: 8, style: 1, ..plain.fit
        };
        assert_eq!((plain.fit.grip_mm, plain.fit.reach_mm), (0, 0));
        assert!(!(Fit { grip_mm: 2, ..plain.fit }).valid());
        assert!(!(Fit { reach_mm: 2, ..plain.fit }).valid());
        assert!(replace(&mut s, plain, custom, now).is_err());
        s.fit.front_in = 21;
        s.fit.rear_in = 17;
        let measured = snapshot(&s, now).unwrap();
        for mm in [-22,-19,-1,1,19,22,i32::MIN,i32::MAX] {
            assert!(replace(&mut s, measured, Fit { grip_mm: mm, ..custom }, now).is_err());
            assert!(replace(&mut s, measured, Fit { reach_mm: mm, ..custom }, now).is_err());
            assert_eq!(snapshot(&s, now), Ok(measured));
        }
        for grip_mm in (-20..=20).step_by(2) {
            for reach_mm in (-20..=20).step_by(2) {
                assert!((Fit { grip_mm, reach_mm, ..custom }).valid());
            }
        }
        assert!(replace(&mut s, measured, plain.fit, now).is_err());
        assert!(replace(&mut s, measured, measured.fit, now).is_err());
        assert_eq!(replace(&mut s, measured, custom, now).unwrap().fit, custom);
        assert_eq!((s.fit.front_in, s.fit.rear_in, s.fit.ground_cm, s.fit.style), (19, 16, -3, 1));
        assert_eq!((s.fit.grip_mm, s.fit.reach_mm), (-12, 8));
        assert!(!s.fit.trial && s.frame.is_none());
        observed(&mut s, now, false);
        assert_eq!(snapshot(&s, now).unwrap().fit, custom);
        let after = snapshot(&s, now).unwrap();
        assert_eq!(replace(&mut s, after, measured.fit, now), Ok(measured));
        assert_eq!((s.fit.grip_mm, s.fit.reach_mm), (0, 0));
    }

    #[test]
    fn fresh_parked_manual_only_and_reversible_without_sound_or_trial_edits() {
        let now = Instant::now();
        for bike in [Bike::Light, Bike::Ultra] {
            let new = |mode| Session::new(bike, 7, Arc::new(pack::tests::fixture(bike, mode)));
            for mode in [Mode::Aligned, Mode::Parked] {
                let mut s = new(mode);
                observed(&mut s, now, false);
                assert!(snapshot(&s, now).is_err());
            }
            let mut s = new(Mode::Manual);
            s.fit.motor_sound = MotorMix::Strong;
            assert!(snapshot(&s, now).is_err());
            observed(&mut s, now, false);
            let a = snapshot(&s, now).unwrap();
            let next = Fit { percent: 105, forward_cm: 3, height_cm: -40, ..a.fit };
            assert!(replace(&mut s, a, next, now + FRESH + Duration::from_millis(1)).is_err());
            assert!(replace(&mut s, Parked { generation: 8, ..a }, next, now).is_err());
            assert!(replace(&mut s, a, Fit { percent: 121, ..next }, now).is_err());
            let other = if bike == Bike::Light { Bike::Ultra } else { Bike::Light };
            assert!(replace(&mut s, a, Fit { bike: other, ..next }, now).is_err());
            s.fit.stock = true;
            assert!(replace(&mut s, a, next, now).is_err());
            s.fit.stock = false;
            assert_eq!(snapshot(&s, now), Ok(a));
            let b = replace(&mut s, a, next, now).unwrap();
            assert!(s.frame.is_none() && s.acknowledged.is_none());
            assert!(!s.fit.trial && s.fit.motor_sound == MotorMix::Strong);
            observed(&mut s, now, false);
            assert_eq!(snapshot(&s, now), Ok(b));
            assert_eq!(replace(&mut s, b, a.fit, now), Ok(a));
            s.fit.trial = true;
            observed(&mut s, now, false);
            assert!(snapshot(&s, now).is_err());
            observed(&mut s, now, true);
            assert!(replace(&mut s, a, next, now).is_err());
            assert!(s.fit.trial && s.fit.motor_sound == MotorMix::Strong);
        }
    }
}
