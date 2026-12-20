//! V2 mounts travel with the chassis sampled for the dispatch. The eye
//! sampled by the script still belongs to the preceding picture.
use super::{Camera, Frame, Point, jets, pose::dot};
use std::time::{Duration, Instant};

struct Seen {
    sequence: u64,
    generation: u32,
    taken: Instant,
    shown: Instant,
    body: [f32; 16],
    eye: Point,
    up: Point,
    back: Point,
    subject: Point,
    fov: f32,
    repeats: u8,
}

pub(super) struct Tracker(Option<Seen>);

fn diff(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] - b[i])
}

impl Tracker {
    pub(super) const fn new() -> Self {
        Self(None)
    }

    pub(super) fn align(&mut self, frame: &mut Frame, view: &Camera, now: Instant) -> &'static str {
        let prior = self.0.take();
        let Some(power) = frame.jet_power else {
            return "off";
        };
        let axis = |i: usize| -> Point { std::array::from_fn(|j| view.matrix[i][j]) };
        let (right, up, back, eye) = (axis(0), axis(1), axis(2), axis(3));
        let body = frame.transforms[0];
        let raw = std::array::from_fn(|i| body[12 + i]);
        let mut mode = "current";
        let mut repeats = 0;
        if let Some(last) = prior.filter(|p| {
            p.generation == frame.generation
                && frame.speed_mps > 2.
                && now.saturating_duration_since(p.shown) <= Duration::from_millis(70)
                && now.saturating_duration_since(frame.taken) <= Duration::from_millis(84)
                && dot(p.up, up) >= 0.97
                && dot(p.back, back) >= 0.95
                && (view.fov_degrees - p.fov).abs() < 3.
        }) {
            let delta = diff(eye, last.eye);
            let dt = now.saturating_duration_since(last.shown).as_secs_f32();
            let max_step = (0.45 + frame.speed_mps * (dt + 0.012) * 1.4).min(12.);
            if frame.sequence == last.sequence
                && frame.taken == last.taken
                && last.repeats < 2
                && (1.6..=20.).contains(&-last.subject[2])
                && dot(delta, delta) <= max_step * max_step
            {
                // The camera advanced without a new physics sample. Carry
                // the measured subject through this short camera interval.
                // Rotate the reference axes, never the individual panels.
                let [x, y, z] = last.subject;
                let shift = std::array::from_fn(|i| {
                    eye[i] + right[i] * x + up[i] * y + back[i] * z - raw[i]
                });
                repeats = last.repeats + 1;
                let limit = max_step * repeats as f32;
                if dot(shift, shift) <= limit * limit {
                    super::super::chase::translate(frame, shift);
                    mode = "repeat";
                }
            } else if frame.sequence == last.sequence + 1
                && frame.taken > last.taken
                && last.repeats == 0
                && frame.matches_viewport(view)
                && dot(delta, delta) < 0.0001
            {
                // Only reuse a body when both the script lens and the
                // last actual dispatch agree this is the old picture.
                let travel = diff(raw, std::array::from_fn(|i| last.body[12 + i]));
                if dot(travel, travel) <= max_step * max_step {
                    frame.transforms =
                        jets::assembly(last.body, frame.jet_wings, power, frame.jet_boost);
                    mode = "held";
                }
            }
        }
        let relative = std::array::from_fn(|i| frame.transforms[0][12 + i] - eye[i]);
        self.0 = Some(Seen {
            sequence: frame.sequence,
            generation: frame.generation,
            taken: frame.taken,
            shown: now,
            body,
            eye,
            up,
            back,
            fov: view.fov_degrees,
            repeats,
            subject: [dot(relative, right), dot(relative, up), dot(relative, back)],
        });
        mode
    }
}
