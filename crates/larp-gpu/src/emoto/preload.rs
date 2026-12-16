//! Rider weight for the calibrated Volta and Solstice rigs.
//! The donor supplies bumps, pitch and collision. There's no rider-weight
//! channel, so animate only the extra extension of the empty suspension.
use std::time::{Duration, Instant};

const FREE_M: f32 = 0.062;
const BRIDGE: Duration = Duration::from_secs(2);

#[derive(Default)]
pub(super) struct RiderLoad {
    // Retained across the visibility handoff but never across bikes.
    motion: Option<Motion>,
    reported: Option<(bool, f32)>,
}

struct Motion {
    start: Instant,
    last: Instant,
    loaded: bool,
    from: f32,
}

impl Motion {
    fn position(&self, now: Instant) -> f32 {
        let (target, rate) = if self.loaded {
            (0., 18.)
        } else {
            (FREE_M, 12.)
        };
        if target == self.from {
            return target;
        }
        let x = now.saturating_duration_since(self.start).as_secs_f32() * rate;
        if x >= 12. {
            return target;
        }
        // Closed-form critically damped step. Do not integrate in render
        // frames, which vary between the game and the generated display.
        target + (self.from - target) * (1. + x) * (-x).exp()
    }
}

impl RiderLoad {
    pub(super) fn sample(
        &mut self,
        mounted: bool,
        supported: bool,
        resting: bool,
        now: Instant,
    ) -> f32 {
        if !supported || !(mounted || resting) {
            // No extrapolated wheel reach in air or during a failed probe.
            // Preserve the short transition clock until the next valid pair.
            return 0.;
        }
        if self
            .motion
            .as_ref()
            .is_none_or(|m| now.saturating_duration_since(m.last) > BRIDGE)
        {
            self.motion = Some(Motion {
                start: now,
                last: now,
                loaded: mounted,
                from: if mounted { 0. } else { FREE_M },
            });
        }
        let Some(m) = self.motion.as_mut() else {
            return 0.;
        };
        let current = m.position(now).clamp(0., FREE_M);
        if m.loaded != mounted {
            m.from = current;
            m.start = now;
            m.loaded = mounted;
        }
        m.last = now;
        current
    }

    pub(super) fn should_report(&mut self, lift: f32, mounted: bool) -> bool {
        if self.reported.is_some_and(|(last, prev)| {
            last == mounted && (prev - lift).abs() < 0.001 && (lift != 0. || prev == 0.)
        }) {
            return false;
        }
        self.reported = Some((mounted, lift));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timing_is_independent_of_frame_rate_and_reverses_without_a_pop() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        for hz in [20, 30, 60, 120] {
            let mut spring = RiderLoad::default();
            assert_eq!(spring.sample(false, true, true, start), FREE_M);
            for i in 0..hz / 5 {
                spring.sample(true, true, false, at(i * 1000 / hz));
            }
            let lifted = spring.sample(true, true, false, at(200));
            assert!((lifted - 0.00779).abs() < 0.0001);
            assert_eq!(spring.sample(false, true, true, at(200)), lifted);
            assert!(spring.sample(false, true, true, at(340)) > lifted);
            assert_eq!(spring.sample(false, true, true, at(1400)), FREE_M);
        }
    }

    #[test]
    fn stale_or_unverified_poses_do_not_fake_a_new_rider() {
        let t = Instant::now();
        let mut s = RiderLoad::default();
        assert_eq!(s.sample(false, false, true, t), 0.);
        assert_eq!(s.sample(true, true, false, t), 0.);
        assert_eq!(s.sample(false, true, true, t + BRIDGE * 2), FREE_M);
        assert_eq!(s.sample(true, false, false, t + BRIDGE * 2), 0.);
        assert_eq!(s.sample(true, true, false, t + BRIDGE * 4), 0.);
    }
}
