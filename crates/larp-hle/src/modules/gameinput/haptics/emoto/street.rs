//! Only for a measured Light Bee X / Ultra Bee while its synth is producing
//! buffers. On the supported game build a stereo source in a four-channel
//! group feeds two sends, including an eight-channel field. Its index varies.
//! Never write the field, the controller or a final playback channel.
use super::FRAME;
use std::{
    cell::Cell,
    sync::atomic::{AtomicU32, Ordering},
    time::{Duration, Instant},
};

// At the first throttle input the field can start on channels 4+5 only.
// In seven captures that preceded the regular 0–3 witness by up to a
// second. Use a short partial reduction so the normal witness can still
// arrive downstream. This path can never establish a permanent lock.
const START_GAIN: f32 = 0.06309573; // -24 dB
const START_MS: u64 = 1100;
const MAX_BLOCKS: u32 = (START_MS * 48 / FRAME as u64) as u32;
static START_BLOCKS: AtomicU32 = AtomicU32::new(0);

pub(super) fn take_start_blocks() -> u32 { START_BLOCKS.swap(0, Ordering::Relaxed) }

#[derive(Clone, Copy)]
struct Starter {
    began: Instant,
    last_pair: Option<Instant>,
    paired: bool,
    dominant: bool,
    blocks: u32,
    active: bool,
}

#[derive(Default, Clone, Copy)]
struct Route {
    ride: u32,
    field: Option<Instant>,
    last: Option<(usize, Instant)>,
    conflict: Option<Instant>,
    locked: bool,
    starter: Option<Starter>,
}

thread_local! {
    // No audio data or pointers cross mixer calls. Another worker must
    // observe its own complete pair before it can write a frame.
    static ROUTE: Cell<Route> = Cell::new(Route::default());
}

#[derive(PartialEq, Debug, Clone, Copy)]
enum Gain {
    Pass,
    Down,
    Silent,
    Ramp(f32, f32),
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
        self.starter = None;
    }

    fn witness(&mut self, now: Instant, front: [f32; 4], rear: [f32; 4]) {
        let (Some(s), Some((_, source))) = (&mut self.starter, self.last) else { return };
        if !recent(now, s.began, START_MS) || !front.iter().all(|&v| v.is_finite() && v <= 1e-10)
            || !rear.iter().all(|v| v.is_finite()) || rear[2] > 1e-10 || rear[3] > 1e-10
        {
            self.starter = None;
            return;
        }
        if rear[0] <= 1e-10 || rear[1] <= 1e-10 || !recent(now, source, 28) { return; }
        // Require source / field / same source / field / same source.
        // Multiple field observations alone cannot count towards a pair.
        if let Some(prev) = s.last_pair {
            if source <= prev { return; }
            s.paired = recent(now, prev, 28);
        }
        s.last_pair = Some(now);
    }

    fn source(&mut self, i: usize, now: Instant, dominant: bool) -> Gain {
        let prior = self.last.replace((i, now));
        let Some((old, tick)) = prior else {
            // One opportunity per ride and mixer worker, never after a
            // conflict, gap, or reassignment of a group index.
            if self.conflict.is_none() {
                self.starter = Some(Starter {
                    began: now, last_pair: None, paired: false, dominant, blocks: 0, active: false,
                });
            }
            return Gain::Pass;
        };
        if !recent(now, tick, 55) {
            self.locked = false;
            self.starter = None;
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
            if self.starter.take().is_some_and(|s| s.active) {
                return Gain::Ramp(START_GAIN, 0.);
            }
            return Gain::Down;
        }
        let Some(s) = &mut self.starter else { return Gain::Pass };
        if !recent(now, s.began, START_MS) || s.blocks >= MAX_BLOCKS {
            self.starter = None;
            return Gain::Pass;
        }
        // The first paired 100 ms bin in all seven starts had at least
        // 6.7 dB more energy on source channel 1. No guess from speed.
        s.dominant |= dominant && recent(now, s.began, 200);
        if !s.dominant || !s.paired || !s.last_pair.is_some_and(|t| recent(now, t, 28)) {
            s.active = false;
            return Gain::Pass;
        }
        let from = if s.active { START_GAIN } else { 1. };
        s.active = true;
        s.blocks += 1;
        Gain::Ramp(from, START_GAIN)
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

fn ramp(samples: &mut [f32; FRAME], from: f32, to: f32) {
    let step = (to - from) / (FRAME - 1) as f32;
    for (i, sample) in samples.iter_mut().enumerate() {
        *sample *= from + step * i as f32;
    }
}

fn separate_halves(a: &[*mut [f32; FRAME]; 4], b: &[*mut [f32; FRAME]; 4]) -> bool {
    // The first four have already passed the ordinary field check.
    super::trial::separate(b) && a.iter().all(|p|
        b.iter().all(|q| p.addr().abs_diff(q.addr()) >= size_of::<[f32; FRAME]>()))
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
        } else if state.starter.is_some() {
            // SAFETY: only for the eight-channel field. Read the second
            // half only after checking alignment, aliasing and overlap.
            let rear = std::array::from_fn(|c| unsafe { (*buffers.add(c + 4)).cast_mut() });
            if separate_halves(&pcm, &rear) {
                state.witness(now, levels, rear.map(|p| power(unsafe { &*p })));
            } else {
                state.starter = None;
            }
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
    let gain = state.source(i, now, levels[1] >= levels[0] * 4.);
    ROUTE.set(state);
    if gain == Gain::Pass || larp_gpu::emoto::street_ride() != Some(ride) {
        return;
    }
    for ptr in &pcm[..2] {
        let samples = unsafe { &mut **ptr };
        match gain {
            Gain::Ramp(from, to) => ramp(samples, from, to),
            _ => super::fade(samples, gain == Gain::Silent, true),
        }
    }
    if matches!(gain, Gain::Ramp(_, to) if to == START_GAIN) && super::meters::enabled() {
        START_BLOCKS.fetch_add(1, Ordering::Relaxed);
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

    const REAR: [f32; 4] = [0.004, 0.001, 0., 0.];

    #[test]
    fn starter_needs_two_interleaved_witnesses_and_yields_to_normal_lock() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        let mut r = Route::default();
        r.begin(1);
        assert_eq!(r.source(75, t(0), true), Gain::Pass);
        r.witness(t(2), [0.; 4], REAR);
        r.witness(t(3), [0.; 4], REAR); // no source between
        assert_eq!(r.source(75, t(5), false), Gain::Pass);
        r.witness(t(6), [0.; 4], REAR);
        assert_eq!(r.source(75, t(10), false), Gain::Ramp(1., START_GAIN));
        assert_eq!(r.source(75, t(15), false), Gain::Ramp(START_GAIN, START_GAIN));
        assert!(!r.locked);
        r.field = Some(t(17));
        assert_eq!(r.source(75, t(20), false), Gain::Ramp(START_GAIN, 0.));
        assert_eq!(r.source(75, t(25), false), Gain::Silent);
        assert!(r.locked && r.starter.is_none());
    }

    #[test]
    fn starter_never_mutes_or_survives_stale_ambiguous_or_changed_evidence() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        for case in 0..11 {
            let mut r = Route::default();
            r.begin(1);
            r.source(68, t(0), case != 0);
            r.witness(t(1), [0.; 4], REAR);
            r.source(68, t(5), false);
            r.witness(t(6), [0.; 4], REAR);
            match case {
                0 => {} // never showed the starter's early channel imbalance
                1 => r.witness(t(7), [0.3; 4], REAR),
                2 => r.witness(t(7), [0.; 4], [0.2, 0.1, 0., 0.01]),
                3 => r.witness(t(7), [0.; 4], [f32::NAN, 0.1, 0., 0.]),
                4 => r.begin(2),
                5 => r.reject(t(7)),
                6 => { assert_eq!(r.source(71, t(7), true), Gain::Pass); }
                7 => r.starter.as_mut().unwrap().blocks = MAX_BLOCKS,
                8 => r.starter.as_mut().unwrap().began = t(12),
                _ => {}
            }
            let now = match case { 9 => 34, 10 => 60, _ => 10 };
            assert_eq!(r.source(68, t(now), false), Gain::Pass, "case {case}");
            assert!(!r.locked);
        }
        // Repeated witnesses cannot reset the independent wall-clock cap.
        let mut r = Route::default();
        r.begin(1);
        r.source(83, zero, true);
        for tick in (10..START_MS).step_by(10) {
            r.witness(t(tick-1), [0.; 4], REAR);
            let gain = r.source(83, t(tick), false);
            if tick > 10 { assert!(matches!(gain, Gain::Ramp(..))); }
        }
        assert_eq!(r.source(83, t(START_MS), true), Gain::Pass);
        assert!(r.starter.is_none() && !r.locked);
    }

    #[test]
    fn starter_verifies_all_field_buffers_and_ramps_only_to_partial_gain() {
        let mut data = [[1.; FRAME]; 8];
        let raw: [_; 8] = data.each_mut().map(|v| v as *mut [f32; FRAME]);
        let a = [raw[0], raw[1], raw[2], raw[3]];
        let b = [raw[4], raw[5], raw[6], raw[7]];
        assert!(separate_halves(&a, &b));
        for bad in [a[3], b[1], std::ptr::null_mut(), a[0].cast::<f32>().wrapping_add(1).cast()] {
            let mut other = b;
            other[0] = bad;
            assert!(!separate_halves(&a, &other));
        }
        ramp(&mut data[0], 1., START_GAIN);
        assert_eq!(data[0][0], 1.);
        assert!((data[0][FRAME - 1] - START_GAIN).abs() < 1e-6);
        assert!(data[0].iter().all(|x| *x > 0.) && data[1..].iter().all(|x| x == &[1.; FRAME]));
    }
    #[test]
    fn a_fresh_pair_can_follow_either_bike_and_expires_on_change() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        let mut r = Route::default();
        r.begin(1);
        assert_eq!(r.source(74, t(0), false), Gain::Pass);
        assert_eq!(r.source(74, t(5), false), Gain::Pass);
        r.field = Some(t(6));
        assert_eq!(r.source(74, t(10), false), Gain::Down);
        assert_eq!(r.source(74, t(15), false), Gain::Silent);
        assert_eq!(r.source(74, t(55), false), Gain::Silent);
        assert_eq!(r.source(74, t(180), false), Gain::Pass);
        assert_eq!(r.source(74, t(185), false), Gain::Pass);
        r.field = Some(t(186));
        assert_eq!(r.source(74, t(190), false), Gain::Down);
        assert_eq!(r.source(68, t(191), false), Gain::Pass);
        r.field = Some(t(192));
        assert_eq!(r.source(68, t(195), false), Gain::Pass);
        r.begin(2);
        assert_eq!(r.source(63, t(200), false), Gain::Pass);
        assert_eq!(r.source(63, t(205), false), Gain::Pass);
        r.field = Some(t(206));
        assert_eq!(r.source(63, t(210), false), Gain::Down);
    }
}
