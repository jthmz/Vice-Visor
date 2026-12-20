//! Optional terrain probe for a parked camera lineup. Never used to fit the rider.
use super::{Bike, Frame, LIVE, Session, lineup};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// Three bays, front then rear, XYZ world metres. No pointers or padding.
pub type Points = [[[f32; 3]; 2]; 3];
const _: () = assert!(size_of::<Points>() == 72);

pub(super) fn enabled() -> bool {
    static LINEUP: OnceLock<bool> = OnceLock::new();
    *LINEUP.get_or_init(|| std::env::var("VICE_VISOR_LINEUP").as_deref() == Ok("1"))
}

#[derive(Clone, Copy)]
pub(super) struct Heights {
    hits: Points,
    at: Instant,
}

impl Heights {
    fn check(&self, predicted: Points, now: Instant, frozen: bool) -> Option<[[f32; 2]; 3]> {
        if !frozen && now.saturating_duration_since(self.at) > Duration::from_secs(1) {
            return None;
        }
        for (pair, expected) in self.hits.iter().zip(predicted) {
            for (&[x, y, z], [px, py, pz]) in pair.iter().zip(expected) {
                if !((x - px).hypot(y - py) <= 0.05 && (z - pz).abs() <= 0.46) {
                    return None;
                }
            }
            let [[x, y, _], [a, b, _]] = expected;
            if (pair[0][2] - pair[1][2]).abs() > 0.26 * (x - a).hypot(y - b) {
                return None;
            }
        }
        Some(self.hits.map(|pair| pair.map(|p| p[2])))
    }
}

fn expected(s: &Session, generation: u32) -> Option<Points> {
    if generation == 0 || s.generation != generation || s.bike != Bike::Ultra {
        return None;
    }
    let f = s.frame.as_ref()?;
    if f.studio || f.taken.elapsed() > super::FRESH {
        return None;
    }
    lineup::contact_points(f)
}

pub fn request(generation: u32) -> Option<Points> {
    if !enabled() {
        return None;
    }
    let guard = LIVE.try_lock().ok()?;
    expected(guard.as_ref()?, generation)
}

pub fn accept(generation: u32, hits: Points) -> bool {
    if !enabled() {
        return false;
    }
    let Ok(mut guard) = LIVE.try_lock() else {
        return false;
    };
    let Some(s) = guard.as_mut() else {
        return false;
    };
    let Some(points) = expected(s, generation) else {
        return false;
    };
    let sample = Heights {
        hits,
        at: Instant::now(),
    };
    if sample.check(points, sample.at, false).is_none() {
        return false;
    }
    if s.ground_samples.is_none() {
        let lift_m: [[f32; 2]; 3] =
            std::array::from_fn(|i| std::array::from_fn(|j| hits[i][j][2] - points[i][j][2]));
        tracing::info!(generation, ?lift_m, "E-Moto lineup ground correction");
    }
    s.ground_samples = Some(sample);
    true
}

pub(super) fn for_frame(frame: &Frame) -> Option<[[f32; 2]; 3]> {
    if frame.mounted || frame.bike != Some(Bike::Ultra) {
        return None;
    }
    let sample = {
        let live = LIVE.lock().unwrap_or_else(|e| e.into_inner());
        let s = live.as_ref()?;
        if s.generation != frame.generation || s.bike != Bike::Ultra {
            return None;
        }
        s.ground_samples?
    };
    sample.check(lineup::contact_points(frame)?, Instant::now(), frame.studio)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_follow_the_parked_spot_and_expire_outside_studio() {
        let points = [[[1., 0.7, 5.], [1., -0.7, 5.]]; 3];
        let at = Instant::now();
        let mut sample = Heights { hits: points, at };
        sample.hits[2][1][2] += 0.12;
        assert_eq!(sample.check(points, at, false).unwrap()[2][1], 5.12);
        let later = at + Duration::from_secs(2);
        assert!(sample.check(points, later, false).is_none());
        assert!(sample.check(points, later, true).is_some());
        for (axis, value) in [(0, 1.1), (1, f32::NAN), (2, 5.5), (2, 4.6)] {
            let mut bad = sample;
            bad.hits[2][0][axis] = value;
            assert!(bad.check(points, at, true).is_none());
        }
    }
}
