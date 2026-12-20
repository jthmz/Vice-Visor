//! The final lens sampled on the script tick can trail its chassis by one
//! tick, even when the render viewport and that chassis are in sync. Keep
//! a single dispatch reference per ride, never a visibility receipt.
use super::{Frame, Session, dot};
use crate::dlssfg::Camera;
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
struct Observation {
    sequence: u64,
    taken: Instant,
    first: Instant,
    eye: [f32; 3],
    repeats: u8,
}

#[derive(Default)]
pub(super) struct Chase(Option<Observation>);

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| a[i] - b[i])
}

fn along(axis: [f32; 3], shift: [f32; 3]) -> Option<f32> {
    let distance = dot(axis, shift);
    let side = sub(shift, axis.map(|v| v * distance));
    (distance > 0. && dot(side, side) <= (0.065 + 0.06 * distance).powi(2)).then_some(distance)
}

impl Session {
    // Some([0;3]) means keep the submitted world pose. Only a repeat
    // can move, by the measured difference between two actual viewports.
    pub(super) fn chase_delta(
        &mut self,
        f: &Frame,
        camera: &Camera,
        now: Instant,
    ) -> Option<[f32; 3]> {
        let old = self.chase.0.take();
        if !self.mask_receipts
            || !self.fit.trial
            || self.fit.occluded
            || !self.owns_image(now)
            || !self.belongs(f)
            || !f.moving_ride()
            || now.checked_duration_since(f.taken)? > Duration::from_millis(88)
            || ![self.frame.as_ref(), self.previous_ride.as_ref()]
                .into_iter()
                .flatten()
                .any(|p| p.sequence == f.sequence && p.taken == f.taken)
            || !(0.09..=2.75).contains(&f.travel_m)
            || !(0.0..=0.5).contains(&(camera.fov_degrees - f.fov_deg).abs())
        {
            return None;
        }
        let forward = std::array::from_fn(|i| -camera.matrix[2][i]);
        let up = std::array::from_fn(|i| camera.matrix[1][i]);
        if !(0.9985..=1.001).contains(&dot(f.camera_forward, forward))
            || !(0.9985..=1.001).contains(&dot(f.camera_up, up))
        {
            return None;
        }
        let axis = std::array::from_fn(|i| f.transforms[0][8 + i]);
        let length = dot(axis, axis).sqrt();
        if !(0.25..=2.).contains(&length) {
            return None;
        }
        let axis = axis.map(|x| x / length);
        let eye = std::array::from_fn(|i| camera.matrix[3][i]);
        let lead = along(axis, sub(eye, f.camera))?;
        if let Some(mut last) = old.filter(|v| v.sequence == f.sequence && v.taken == f.taken) {
            let shift = sub(eye, last.eye);
            let elapsed = now.checked_duration_since(last.first)?;
            if dot(shift, shift) < 0.0001 {
                self.chase.0 = Some(last);
                return Some([0.; 3]);
            }
            let advance = along(axis, shift)?;
            let maximum = (0.18 + f.speed_mps * elapsed.as_secs_f32() * 1.6).min(3.6);
            if last.repeats >= 2
                || elapsed > Duration::from_millis(68)
                || advance > maximum
                || advance < 0.4 * f.travel_m
                || advance > 2.60 * f.travel_m
            {
                return None;
            }
            last.repeats += 1;
            self.chase.0 = Some(last);
            return Some(shift);
        }

        // First frame after a missed tick includes the missed travel too.
        // Don't mistake its larger odometer step for missing displacement.
        if (lead - f.travel_m).abs() > 0.035 + 0.10 * f.travel_m {
            return None;
        }
        let continuous = old.is_some_and(|o| {
            o.sequence.checked_add(1) == Some(f.sequence)
                && o.taken < f.taken
                && now
                    .checked_duration_since(o.first)
                    .is_some_and(|gap| gap <= Duration::from_millis(85))
        });
        self.chase.0 = Some(Observation {
            sequence: f.sequence,
            taken: f.taken,
            first: now,
            eye,
            repeats: 0,
        });
        continuous.then_some([0.; 3])
    }
}

// Only the copy queued for this render. Keep wheel rotation, lighting,
// suppression, confirmation and the underlying physics sample untouched.
pub(super) fn translate(f: &mut Frame, shift: [f32; 3]) {
    for m in &mut f.transforms {
        for i in 0..3 {
            m[12 + i] += shift[i];
        }
    }
}
