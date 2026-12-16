//! Confirmed, mounted samples only. The clock follows gameplay callbacks,
//! independent of F9's refresh interval and generated presentation frames.
use std::time::Instant;
#[cfg(test)]
use std::time::Duration;

const MPH: f32 = 0.44704;
const SIXTY: f32 = 60.0 * MPH;
const STOP: f32 = 0.20;

#[derive(Default)]
pub(super) struct Sprint {
    last: Option<(Instant, f32)>,
    start: Option<Instant>,
    best: Option<f32>,
    peak: f32,
}

impl Sprint {
    // Don't bridge a camera cut or a pause with a stopwatch. Retain
    // previously completed results until a dismount or a new generation.
    pub(super) fn interrupt(&mut self) {
        self.last = None;
        self.start = None;
    }

    pub(super) fn result(&self) -> Option<(f32, Option<f32>)> {
        self.last.map(|_| (self.peak / MPH, self.best))
    }

    pub(super) fn record(&mut self, now: Instant, speed: f32, travel: f32, burnout: bool) {
        if !speed.is_finite() || speed < 0.0 || !travel.is_finite() {
            self.start = None;
            return;
        }
        let previous = self.last.replace((now, speed));
        if burnout || travel < -0.005 {
            self.start = None;
            return;
        }
        // Ignore wheel spin, reverse motion and stationary pose jumps.
        if speed <= STOP {
            self.start = Some(now);
            return;
        }
        let Some((time, prior)) = previous else { return };
        let dt = now.saturating_duration_since(time);
        if dt.is_zero() || dt > super::FRESH || speed > prior + 2.0 + 48.0 * dt.as_secs_f32() {
            self.start = None;
            return;
        }
        if travel <= 0.0 {
            if speed > 1.0 { self.start = None; }
            return;
        }
        self.peak = self.peak.max(speed);
        if speed >= SIXTY && let Some(start) = self.start.take() && prior < SIXTY {
            // Estimate the threshold crossing between the two actual samples.
            let crossed = dt.as_secs_f32() * ((SIXTY - prior) / (speed - prior));
            let elapsed = time.saturating_duration_since(start).as_secs_f32() + crossed;
            if elapsed > 0.0 {
                self.best = Some(self.best.map_or(elapsed, |best| best.min(elapsed)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pull(s: &mut Sprint, t: Instant, interval: u64) {
        for i in 0..=10 {
            s.record(t + Duration::from_millis(interval * i), i as f32 * 3.0, i as f32 * 0.2, false);
        }
    }

    #[test]
    fn interpolates_crossing_keeps_fastest_and_resets_on_new_mount() {
        let t = Instant::now();
        let mut s = Sprint::default();
        assert!(s.result().is_none());
        pull(&mut s, t, 100);
        let (peak, best) = s.result().unwrap();
        assert!((peak - 67.108).abs() < 0.01);
        assert!((best.unwrap() - 0.89408).abs() < 0.0001);
        pull(&mut s, t + Duration::from_secs(2), 110);
        assert_eq!(s.result().unwrap().1, best);
        pull(&mut s, t + Duration::from_secs(4), 80);
        assert!(s.result().unwrap().1.unwrap() < best.unwrap());
        let mut next = Sprint::default();
        next.record(t, 0.0, 0.0, false);
        assert_eq!(next.result(), Some((0.0, None)));
    }

    #[test]
    fn a_short_camera_cut_breaks_the_pull_but_keeps_the_previous_peak() {
        let t = Instant::now();
        let mut s = Sprint::default();
        pull(&mut s, t, 100);
        let first = s.result().unwrap();
        let n = t + Duration::from_secs(2);
        s.record(n, 0.0, 0.0, false);
        s.interrupt();
        assert!(s.result().is_none());
        for i in 1..=10 {
            s.record(n + Duration::from_millis(i * 70), i as f32 * 3.0, 0.5, false);
        }
        assert_eq!(s.result(), Some(first));
    }

    #[test]
    fn rolling_starts_teleports_burnouts_reverse_and_gaps_cannot_win_a_time() {
        for (ms, speed, travel, burnout) in [
            (100, 2.0, 0.1, false),
            (100, 30.0, 0.1, false),
            (100, 3.0, 0.0, true),
            (100, 3.0, -0.5, false),
            (121, 3.0, 0.2, false),
        ] {
            let t = Instant::now();
            let mut s = Sprint::default();
            if speed != 2.0 { s.record(t, 0.0, 0.0, false); }
            s.record(t + Duration::from_millis(ms), speed, travel, burnout);
            assert_eq!(s.result().unwrap().0, 0.0);
            for i in 2..=10 {
                s.record(t + Duration::from_millis(ms + i * 100), i as f32 * 3.0, 0.5, false);
            }
            assert_eq!(s.result().unwrap().1, None);
        }
    }
}
