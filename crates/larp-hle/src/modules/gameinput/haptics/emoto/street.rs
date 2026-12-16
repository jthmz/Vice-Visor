//! Only for a measured Light Bee X / Ultra Bee while its synth is producing
//! buffers. On the supported game build a stereo source in a four-channel
//! group feeds two sends, including an eight-channel field. Its index varies.
//! Never write the field, the controller or a final playback channel.
use super::FRAME;
use std::{
    cell::Cell,
    time::{Duration, Instant},
};

#[derive(Default, Clone, Copy)]
struct Route {
    ride: u32,
    field: Option<Instant>,
    last: Option<(usize, Instant)>,
    conflict: Option<Instant>,
    locked: bool,
}

thread_local! {
    // No audio data or pointers cross mixer calls. Another worker must
    // observe its own complete pair before it can write a frame.
    static ROUTE: Cell<Route> = Cell::new(Route::default());
}

#[derive(PartialEq, Debug)]
enum Gain {
    Pass,
    Down,
    Silent,
}

fn recent(now: Instant, then: Instant, ms: u64) -> bool {
    now.checked_duration_since(then)
        .is_some_and(|age| age < Duration::from_millis(ms))
}

impl Route {
    fn begin(&mut self, ride: u32) {
        if self.ride != ride {
            *self = Self {
                ride,
                ..Self::default()
            };
        }
    }

    fn reject(&mut self, now: Instant) {
        self.field = None;
        self.locked = false;
        self.conflict = Some(now);
    }

    fn source(&mut self, i: usize, now: Instant) -> Gain {
        let prior = self.last.replace((i, now));
        let Some((old, tick)) = prior else {
            return Gain::Pass;
        };
        if !recent(now, tick, 55) {
            self.locked = false;
            return Gain::Pass;
        }
        if old != i {
            self.reject(now);
            return Gain::Pass;
        }
        if self.conflict.is_some_and(|t| recent(now, t, 180)) {
            return Gain::Pass;
        }
        // After silencing the source its downstream signal naturally goes
        // quiet. Require a new witness after a gap, conflict or new ride.
        if self.locked {
            return Gain::Silent;
        }
        if self.field.is_some_and(|t| recent(now, t, 28)) {
            self.locked = true;
            return Gain::Down;
        }
        Gain::Pass
    }
}

fn power(pcm: &[f32; FRAME]) -> f32 {
    pcm.iter().map(|v| v * v).sum::<f32>() / FRAME as f32
}

fn stereo(levels: [f32; 4]) -> bool {
    levels.iter().all(|v| v.is_finite())
        && levels[0] > 1e-10
        && levels[1] > 1e-10
        && levels[2] <= 1e-10
        && levels[3] <= 1e-10
}

// SAFETY: caller supplies only distinct, non-overlapping frames of a live
// group owned by the current mixer call. Output/pad groups are excluded
// by the caller. We touch only the two active source buffers.
pub(super) unsafe fn visit(
    ride: u32,
    i: usize,
    n: usize,
    sends: u32,
    buffers: *const *const [f32; FRAME],
) {
    let field = i == 12 && n == 8 && sends == 0;
    if !field && (n != 4 || sends != 2) {
        return;
    }
    let now = Instant::now();
    let mut state = ROUTE.get();
    state.begin(ride);
    let pcm: [*mut [f32; FRAME]; 4] =
        std::array::from_fn(|c| unsafe { (*buffers.add(c)).cast_mut() });
    if !super::trial::separate(&pcm) {
        state.reject(now);
        ROUTE.set(state);
        return;
    }
    let levels = pcm.map(|p| power(unsafe { &*p }));
    if field {
        if levels.iter().all(|x| x.is_finite() && *x > 1e-10) {
            state.field = Some(now);
        }
        ROUTE.set(state);
        return;
    }
    if !stereo(levels) {
        if levels.iter().any(|v| !v.is_finite() || *v > 1e-10) {
            state.reject(now);
        }
        ROUTE.set(state);
        return;
    }
    let gain = state.source(i, now);
    ROUTE.set(state);
    if gain == Gain::Pass || larp_gpu::emoto::street_ride() != Some(ride) {
        return;
    }
    for ptr in &pcm[..2] {
        super::fade(unsafe { &mut **ptr }, gain == Gain::Silent, true);
    }
    larp_gpu::emoto::record_street_block();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stereo_pair_needs_two_live_and_two_unused_channels() {
        assert!(stereo([0.4, 0.1, 0., 0.]));
        for bad in [
            [0., 0., 0., 0.],
            [0., 1., 0., 0.],
            [0.3, 0.2, 0., 0.04],
            [0.2, 0.2, f32::NAN, 0.],
        ] {
            assert!(!stereo(bad));
        }
    }
    #[test]
    fn a_fresh_pair_can_follow_either_bike_and_expires_on_change() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        let mut r = Route::default();
        r.begin(1);
        assert_eq!(r.source(74, t(0)), Gain::Pass);
        assert_eq!(r.source(74, t(5)), Gain::Pass);
        r.field = Some(t(6));
        assert_eq!(r.source(74, t(10)), Gain::Down);
        assert_eq!(r.source(74, t(15)), Gain::Silent);
        assert_eq!(r.source(74, t(55)), Gain::Silent);
        assert_eq!(r.source(74, t(180)), Gain::Pass);
        assert_eq!(r.source(74, t(185)), Gain::Pass);
        r.field = Some(t(186));
        assert_eq!(r.source(74, t(190)), Gain::Down);
        assert_eq!(r.source(68, t(191)), Gain::Pass);
        r.field = Some(t(192));
        assert_eq!(r.source(68, t(195)), Gain::Pass);
        r.begin(2);
        assert_eq!(r.source(63, t(200)), Gain::Pass);
        assert_eq!(r.source(63, t(205)), Gain::Pass);
        r.field = Some(t(206));
        assert_eq!(r.source(63, t(210)), Gain::Down);
    }
}
