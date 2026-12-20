//! Rider weight for the four calibrated electric rigs.
//! The donor supplies bumps, pitch and collision. There's no rider-weight
//! channel, so animate only the extra extension of the empty suspension.
use std::time::{Duration, Instant};

const FREE_M: f32 = 0.062;
// The unoccupied donor leans about 15 degrees on its stand. Straightening
// it lifts a metre-high saddle ~34 mm, opposing the rider's compression.
// Recover only that measured range, never add extra lift for steep banks.
const STAND_M: f32 = 0.034;
const BRIDGE: Duration = Duration::from_secs(2);

#[derive(Default)]
pub(super) struct RiderLoad {
    // Retained across the visibility handoff but never across bikes.
    motion: Option<Motion>,
    applied: Option<f32>,
    loading_request: f32,
    reported: Option<(bool, f32)>,
}

struct Motion {
    start: Instant,
    last: Instant,
    loaded: bool,
    from: f32,
    free: f32,
    load_rate: f32,
}

impl Motion {
    fn position(&self, now: Instant) -> f32 {
        let (target, rate) = if self.loaded {
            (0., self.load_rate)
        } else {
            (self.free, 12.)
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
        up_z: f32,
        now: Instant,
    ) -> f32 {
        self.loading_request = 0.;
        if !supported || !(mounted || resting) {
            // No extrapolated reach in air. A seat change can occur before
            // the first pair of hits. Start its clock now, never on landing.
            if mounted && let Some(m) = &mut self.motion && !m.loaded {
                m.from = self.applied.unwrap_or(m.position(now)).min(FREE_M);
                m.loaded = true;
                m.start = now;
            }
            return 0.;
        }
        let free = FREE_M + (1. - up_z).clamp(0., STAND_M);
        if self
            .motion
            .as_ref()
            .is_none_or(|m| now.saturating_duration_since(m.last) > BRIDGE)
        {
            self.motion = Some(Motion {
                start: now,
                last: now,
                loaded: mounted,
                from: if mounted { 0. } else { free },
                free,
                load_rate: 18.,
            });
            self.applied = None;
        }
        let Some(m) = self.motion.as_mut() else {
            return 0.;
        };
        let mut current = m.position(now).clamp(0., FREE_M + STAND_M);
        if m.loaded != mounted || (!mounted && (free - m.free).abs() >= 0.002) {
            // Use the lift the fork and arm actually reached, not a
            // theoretical length they could not reach against a hard stop.
            if mounted {
                current = current.min(self.applied.unwrap_or(current)).min(free);
                // A leaning bike straightens during boarding, before the
                // rider takes full weight. The first ~100 ms may still be
                // occlusion probes. Blend toward a slower weight transfer
                // from the stand, without a pause or a delayed seat snap.
                let stand = ((m.free - FREE_M) / STAND_M).clamp(0., 1.);
                m.load_rate = 18. - 5.5 * stand;
            }
            m.from = current;
            m.start = now;
            m.loaded = mounted;
            m.free = free;
        }
        m.last = now;
        if mounted {
            self.loading_request = current;
        }
        current
    }

    pub(super) fn applied(&mut self, lift: f32) {
        // A fork or swingarm stop can limit even the first mounted sample.
        // The loaded curve is proportional to its starting extension. Scale
        // that amplitude to the fitted pose, keeping the same clock and rate
        // so opening up travel cannot spring the rider back up or delay sag.
        let requested = std::mem::take(&mut self.loading_request);
        if lift >= 0. && lift < requested && let Some(m) = &mut self.motion {
            m.from *= lift / requested;
        }
        self.applied = Some(lift);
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
    fn volta_first_mount_settles_from_the_actual_fork_limit() {
        let t = Instant::now();
        let mut s = RiderLoad::default();
        assert_eq!(s.sample(false, true, true, 1., t), FREE_M);
        s.applied(FREE_M);
        assert_eq!(s.sample(true, true, false, 1., t), FREE_M);
        // First mount in docs/art/volta-suspension.csv. The next sample
        // previously rose to 47.35 mm when the fork regained travel.
        s.applied(0.04224506);
        let at = |us| t + Duration::from_micros(us);
        let next = s.sample(true, true, false, 1., at(51_192));
        assert!((next - 0.03230).abs() < 0.00001);
        s.applied(next);
        let mut prev = next;
        for us in [83_301, 125_302, 218_788, 350_083, 667_924] {
            let lift = s.sample(true, true, false, 1., at(us));
            assert!(lift < prev);
            s.applied(lift);
            prev = lift;
        }
        assert_eq!(prev, 0.);
        assert_eq!(s.sample(false, true, true, 1., at(667_924)), 0.);
        let parked = s.sample(false, true, true, 1., at(1_800_000));
        assert_eq!(parked, FREE_M);
        s.applied(parked);
        assert_eq!(s.sample(true, true, false, 1., at(1_800_000)), FREE_M);
    }

    #[test]
    fn later_limit_keeps_the_original_clock_through_missing_contact() {
        let t = Instant::now();
        let at = |ms| t + Duration::from_millis(ms);
        let mut s = RiderLoad::default();
        s.sample(false, true, true, 1., t);
        s.sample(true, true, false, 1., t);
        let before = s.sample(true, true, false, 1., at(100));
        s.applied(before * 0.5);
        assert_eq!(s.sample(true, false, false, 1., at(125)), 0.);
        let after = s.sample(true, true, false, 1., at(200));
        // Half the normal 200 ms lift, independent of the missing probe.
        assert!((after - 0.003896).abs() < 0.00001);
        s.applied(0.);
        assert_eq!(s.sample(true, true, false, 1., at(210)), 0.);
    }

    #[test]
    fn seat_handoff_preserves_travel_after_the_first_visible_probe() {
        let t = Instant::now();
        let mut s = RiderLoad::default();
        let full = s.sample(false, true, true, 0.96565, t);
        s.applied(full);
        assert_eq!(s.sample(true, true, false, 1., t), FREE_M);
        let at = |ms| t + Duration::from_millis(ms);
        assert!(s.sample(true, true, false, 1., at(100)) > 0.039);
        assert_eq!(s.sample(true, false, false, 1., at(150)), 0.);
        assert!(s.sample(true, true, false, 1., at(600)) < 0.0004);
    }

    #[test]
    fn timing_is_independent_of_frame_rate_and_reverses_without_a_pop() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        for hz in [20, 30, 60, 120] {
            let mut spring = RiderLoad::default();
            assert_eq!(spring.sample(false, true, true, 1., start), FREE_M);
            for i in 0..hz / 5 {
                spring.sample(true, true, false, 1., at(i * 1000 / hz));
            }
            let lifted = spring.sample(true, true, false, 1., at(200));
            assert!((lifted - 0.00779).abs() < 0.0001);
            assert_eq!(spring.sample(false, true, true, 1., at(200)), lifted);
            assert!(spring.sample(false, true, true, 1., at(340)) > lifted);
            assert_eq!(spring.sample(false, true, true, 1., at(1400)), FREE_M);
        }
    }

    #[test]
    fn stale_or_unverified_poses_do_not_fake_a_new_rider() {
        let t = Instant::now();
        let mut s = RiderLoad::default();
        assert_eq!(s.sample(false, false, true, 1., t), 0.);
        assert_eq!(s.sample(true, true, false, 1., t), 0.);
        assert_eq!(s.sample(false, true, true, 1., t + BRIDGE * 2), FREE_M);
        assert_eq!(s.sample(true, false, false, 1., t + BRIDGE * 2), 0.);
        assert_eq!(s.sample(true, true, false, 1., t + BRIDGE * 4), 0.);
    }
}
