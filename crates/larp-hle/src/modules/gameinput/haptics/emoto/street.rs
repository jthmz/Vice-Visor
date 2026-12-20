//! Only for a confirmed E-Moto ride while its synth is producing buffers.
//! On the supported game build a stereo source in a four-channel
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
// second. A hard mute here would erase the downstream evidence this
// provisional route must refresh every 28 ms. Five later start traces
// showed rear-channel peaks down to -59.4 dB at the old -24 dB setting.
// Another 30 dB leaves those peaks above the unchanged -100 dB gate.
// Only the ordinary 0–3 witness allows sustained digital silence.
pub(super) const START_DB: i32 = -54;
const START_GAIN: f32 = 0.0019952623;
const START_MS: u64 = 1100;
const QUARANTINE_MS: u64 = 180;
const SAMPLES_PER_MS: usize = super::super::RATE as usize / 1000;
const MAX_BLOCKS: u32 = (START_MS * SAMPLES_PER_MS as u64 / FRAME as u64) as u32;
static START_BLOCKS: AtomicU32 = AtomicU32::new(0);

// Both 0.8.1 Bee starts had a mono lead and a field filling channels
// 0–5 instead of the rear pair alone. Keep this short trim distinct
// from the rear starter. It needs the complete field on every block
// and leaves 30 dB more margin for quiet sends to remain detectable.
const COLD_DB: i32 = -24;
const COLD_GAIN: f32 = 0.06309573;
const COLD_LIMIT: u32 = (QUARANTINE_MS * SAMPLES_PER_MS as u64 / FRAME as u64) as u32;
static COLD_BLOCKS: AtomicU32 = AtomicU32::new(0);

// Only the opt-in lab meter thread drains these first-seen events. A
// 100 ms bin of independent channel peaks can hide an initial mono block.
static EVENTS: AtomicU32 = AtomicU32::new(0);
const MONO: u32 = 1;
const RESUMED: u32 = 1 << 1;
const STEREO: u32 = 1 << 2;
const DOMINANT: u32 = 1 << 3;
const PAIRED: u32 = 1 << 4;
const NORMAL: u32 = 1 << 5;
const INVALID_LAYOUT: u32 = 1 << 6;
const INVALID_REAR: u32 = 1 << 7;
const CONFLICT: u32 = 1 << 8;
const GAP: u32 = 1 << 9;
const OTHER_FIELD: u32 = 1 << 10;
const EXPIRED: u32 = 1 << 11;
const EARLY_PAIR: u32 = 1 << 12;

pub(super) fn take_start_blocks() -> u32 {
    let cold = COLD_BLOCKS.swap(0, Ordering::Relaxed);
    if cold > 0 {
        tracing::info!(blocks=cold, witness="12/8 channels 0-5", target_db=COLD_DB,
            "E-Moto Street cold start attenuation");
    }
    let seen = EVENTS.swap(0, Ordering::Relaxed);
    if seen != 0 {
        let has = |flag: u32| seen & flag != 0;
        tracing::info!(
            mono=has(MONO), resumed=has(RESUMED), stereo=has(STEREO),
            dominant=has(DOMINANT), paired=has(PAIRED), normal=has(NORMAL),
            invalid_layout=has(INVALID_LAYOUT), invalid_rear=has(INVALID_REAR),
            conflict=has(CONFLICT), gap=has(GAP), other_field=has(OTHER_FIELD),
            expired=has(EXPIRED), early_pair=has(EARLY_PAIR), "E-Moto Street onset observations"
        );
    }
    START_BLOCKS.swap(0, Ordering::Relaxed)
}

#[derive(Clone, Copy)]
struct Starter {
    began: Instant,
    last_pair: Option<Instant>,
    paired: bool,
    dominant: bool,
    // Only a valid, same-group mono lead can earn one early reduction.
    allow_early: bool,
    blocks: u32,
    active: bool,
}

#[derive(Clone, Copy, Default)]
struct ColdStart {
    dominant: bool,
    last_field: Option<Instant>,
    paired: bool,
    blocks: u32,
}

#[derive(Default, Clone, Copy)]
struct Route {
    ride: u32,
    field: Option<Instant>,
    last: Option<(usize, Instant)>,
    conflict: Option<Instant>,
    // A single contiguous run of channel 0 before any stereo. Never
    // sufficient to change a sample, even if the field also responds.
    lead: Option<(usize, Instant)>,
    reported: u32,
    locked: bool,
    starter: Option<Starter>,
    cold: Option<ColdStart>,
    cold_blocked: bool,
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
    fn note(&mut self, flag: u32) {
        if self.reported & flag == 0 {
            self.reported |= flag;
            if super::meters::enabled() {
                EVENTS.fetch_or(flag, Ordering::Relaxed);
            }
        }
    }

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
        self.lead = None;
        self.starter = None;
        self.cold = None;
    }

    fn partial(&mut self, i: usize, now: Instant, levels: [f32; 4]) {
        // An already active front field may belong to passing traffic.
        // Remember this before reject clears the old normal witness.
        if self.last.is_none() && self.field.is_some_and(|f| recent(now, f, QUARANTINE_MS)) {
            self.cold_blocked = true;
        }
        // The first non-silent block can have channel 0 alone. Preserve
        // the full 180 ms mute quarantine after the LAST such block.
        // Any unrelated, non-finite, late or interrupted signal closes
        // the one-shot opportunity. No retries after stereo or a reject.
        let lead = if self.last.is_none() && levels[0].is_finite() && levels[0] > 1e-10
            && levels[1..].iter().all(|x| x.is_finite() && *x <= 1e-10)
        {
            match (self.lead, self.conflict) {
                (None, None) => Some((i, now)),
                (Some((old, first)), Some(tick))
                    if i == old && recent(now, tick, 55) && recent(now, first, 100) =>
                    Some((i, first)),
                _ => None,
            }
        } else { None };
        self.reject(now);
        self.lead = lead;
        self.note(if lead.is_some() { MONO } else { CONFLICT });
    }

    fn witness(&mut self, now: Instant, front: [f32; 4], rear: [f32; 4]) {
        let (Some(s), Some((_, source))) = (&mut self.starter, self.last) else { return };
        let expired = !recent(now, s.began, START_MS);
        if expired || !front.iter().all(|&v| v.is_finite() && v <= 1e-10)
            || !rear.iter().all(|v| v.is_finite()) || rear[2] > 1e-10 || rear[3] > 1e-10
        {
            self.starter = None;
            self.note(if expired { EXPIRED } else { OTHER_FIELD });
            return;
        }
        if rear[0] <= 1e-10 || rear[1] <= 1e-10 || !recent(now, source, 28) {
            if s.allow_early && self.conflict.is_some_and(|t| recent(now, t, QUARANTINE_MS)) {
                // One rear channel can precede both. Never count a pair
                // across that gap or retry an interrupted early fade.
                s.paired = false;
                s.last_pair = None;
                if s.active {
                    s.allow_early = false;
                    s.active = false;
                }
            }
            return;
        }
        // Require source / field / same source / field / same source.
        // Multiple field observations alone cannot count towards a pair.
        if let Some(prev) = s.last_pair {
            if source <= prev { return; }
            s.paired = recent(now, prev, 28);
        }
        s.last_pair = Some(now);
        if s.paired { self.note(PAIRED); }
    }

    fn ordinary_field(&mut self, now: Instant) {
        self.field = Some(now);
        // An ordinary witness takes priority. A brief 0–3 response
        // during pre-roll quarantine must not be mistaken for the 4+5
        // start once it goes quiet. Normal lock rules remain unchanged.
        if self.conflict.is_some_and(|t| recent(now, t, QUARANTINE_MS)) {
            self.lead = None;
            self.starter = None;
        }
    }

    // Independent per-channel meter peaks in a 100 ms bin cannot prove
    // simultaneous activity. Require it twice on the live mixer thread,
    // with a fresh block from the same stereo source between observations.
    fn cold_field(&mut self, now: Instant, front: [f32; 4], rear: [f32; 4]) {
        let (Some(cold), Some((_, source))) = (&mut self.cold, self.last) else { return };
        let active = front.iter().filter(|&&v| v > 1e-10).count();
        let complete = active == 4 && rear[0] > 1e-10 && rear[1] > 1e-10;
        if !recent(now, source, 28) || !front.iter().chain(&rear).all(|v| v.is_finite())
            || rear[2] > 1e-10 || rear[3] > 1e-10
            || cold.last_field.is_some_and(|t| !recent(now, t, 28))
        {
            self.cold = None;
        } else if complete {
            if cold.last_field.is_some_and(|t| source <= t) { return; }
            cold.paired = cold.last_field.is_some();
            cold.last_field = Some(now);
        } else if cold.last_field.is_some() || active == 4 || (active == 0 && rear[0] > 1e-10 && rear[1] > 1e-10) {
            // A few front channels may arrive first. A front-only bed,
            // rear-pair route or loss of a proven channel ends this try.
            self.cold = None;
        }
    }

    fn field_block(&mut self, now: Instant, front: [f32; 4], rear: [f32; 4]) {
        self.cold_field(now, front, rear);
        if front.iter().all(|x| x.is_finite() && *x > 1e-10) {
            self.ordinary_field(now);
        } else {
            self.witness(now, front, rear);
        }
    }

    fn invalidate_cold_slot(&mut self, i: usize) -> bool {
        if self.cold.is_none() && self.lead.is_none() { return false; }
        if i != 12 && !self.last.or(self.lead).is_some_and(|(id, _)| id == i) { return false; }
        self.cold = None;
        self.cold_blocked = true;
        true
    }

    fn source(&mut self, i: usize, now: Instant, dominant: bool) -> Gain {
        let prior = self.last.replace((i, now));
        let Some((old, tick)) = prior else {
            // Timing starts at the first signal, not the mount. The only
            // allowed lead is ch0 on this very source within 100 ms.
            self.note(STEREO);
            let lead = self.lead.take().filter(|&(old, first)| {
                i == old && recent(now, first, 100)
                    && self.conflict.is_some_and(|tick| recent(now, tick, 55))
            });
            if self.conflict.is_none() || lead.is_some() {
                if lead.is_some() { self.note(RESUMED); }
                if dominant { self.note(DOMINANT); }
                if lead.is_some() && i != 12 && !self.cold_blocked {
                    self.cold = Some(ColdStart { dominant, ..ColdStart::default() });
                }
                self.starter = Some(Starter {
                    began: lead.map_or(now, |(_, first)| first), last_pair: None,
                    paired: false, dominant, allow_early: lead.is_some(), blocks: 0, active: false,
                });
            } else {
                self.note(CONFLICT);
            }
            return Gain::Pass;
        };
        if !recent(now, tick, 55) {
            self.field = None;
            self.locked = false;
            self.starter = None;
            self.cold = None;
            self.note(GAP);
            return Gain::Pass;
        }
        if old != i {
            self.reject(now);
            self.note(CONFLICT);
            return Gain::Pass;
        }
        // Observe the early imbalance during quarantine too. Keep both
        // deadlines anchored to the original signal, never to a retry.
        if dominant && let Some(s) = &mut self.starter
            && !s.dominant && recent(now, s.began, 200)
        {
            s.dominant = true;
            self.note(DOMINANT);
        }
        let quarantined = self.conflict.is_some_and(|t| recent(now, t, QUARANTINE_MS));
        if let Some(cold) = &mut self.cold {
            // Each source must have its own intervening field. No reuse
            // across missing callbacks, changes of slot or long pauses.
            if !recent(now, tick, 28) || cold.last_field.is_some_and(|f| f <= tick || !recent(now, f, 28)) {
                self.cold = None;
            } else if quarantined {
                if cold.blocks >= COLD_LIMIT {
                    self.cold = None;
                } else if cold.paired && (cold.blocks > 0 || (cold.dominant && dominant)) {
                    let from = if cold.blocks == 0 { 1. } else { COLD_GAIN };
                    cold.blocks += 1;
                    return Gain::Ramp(from, COLD_GAIN);
                } else {
                    cold.dominant |= dominant;
                }
            }
        }
        if !quarantined {
            let was_cold = self.cold.take().is_some_and(|c| c.blocks != 0);
            // After silencing the source its downstream signal naturally goes
            // quiet. Require a new witness after a gap, conflict or new ride.
            if self.locked {
                return Gain::Silent;
            }
            if self.field.is_some_and(|t| recent(now, t, 28)) {
                self.locked = true;
                self.note(NORMAL);
                if was_cold { return Gain::Ramp(COLD_GAIN, 0.); }
                if self.starter.take().is_some_and(|s| s.active) {
                    return Gain::Ramp(START_GAIN, 0.);
                }
                return Gain::Down;
            }
        }
        // Two mono-led captures showed strong stereo and a 4+5 pair in
        // the first reduced 100 ms bin, with only 2 and 8 blocks reduced.
        // Allow partial gain as soon as this sequence is verified. A real
        // conflict removes the starter. Mono or front fields never opt in.
        let Some(s) = &mut self.starter else { return Gain::Pass };
        if quarantined && !s.allow_early { return Gain::Pass; }
        if !recent(now, s.began, START_MS) || s.blocks >= MAX_BLOCKS {
            self.starter = None;
            self.note(EXPIRED);
            return Gain::Pass;
        }
        // The first paired 100 ms bin in all seven starts had at least
        // 6.7 dB more energy on source channel 1. No guess from speed.
        if !s.dominant || !s.paired || !s.last_pair.is_some_and(|t| recent(now, t, 28)) {
            if quarantined && s.active { s.allow_early = false; }
            s.active = false;
            return Gain::Pass;
        }
        let from = if s.active { START_GAIN } else { 1. };
        s.active = true;
        s.blocks += 1;
        if quarantined { self.note(EARLY_PAIR); }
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

// Fade just the confirmed source for one millisecond, with flat slopes at
// both ends. The remainder of the first block already has the target gain.
// Keep the longer fades for the separate whole-output Solo mode.
fn attenuate(samples: &mut [f32; FRAME], gain: Gain) {
    let (from, to) = match gain {
        Gain::Pass => return,
        Gain::Silent => return samples.fill(0.),
        Gain::Down => (1., 0.),
        Gain::Ramp(from, to) => (from, to),
    };
    let edge = if from == to { 0 } else { SAMPLES_PER_MS };
    let (start, steady) = samples.split_at_mut(edge);
    for (i, sample) in start.iter_mut().enumerate() {
        let t = i as f32 / (SAMPLES_PER_MS - 1) as f32;
        let blend = t * t * (3. - 2. * t);
        *sample *= (1. - blend) * from + blend * to;
    }
    if to == 0. {
        steady.fill(0.);
    } else {
        for sample in steady { *sample *= to; }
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
        let mut state = ROUTE.get();
        if state.invalidate_cold_slot(i) {
            ROUTE.set(state);
        }
        return;
    }
    let now = Instant::now();
    let mut state = ROUTE.get();
    state.begin(ride);
    let pcm: [*mut [f32; FRAME]; 4] =
        std::array::from_fn(|c| unsafe { (*buffers.add(c)).cast_mut() });
    if !super::trial::separate(&pcm) {
        state.reject(now);
        state.note(INVALID_LAYOUT);
        ROUTE.set(state);
        return;
    }
    let levels = pcm.map(|p| power(unsafe { &*p }));
    if field {
        if state.cold.is_none() && levels.iter().all(|x| x.is_finite() && *x > 1e-10) {
            state.ordinary_field(now);
        } else if state.starter.is_some() || state.cold.is_some() {
            // SAFETY: only for the eight-channel field. Read the second
            // half only after checking alignment, aliasing and overlap.
            let rear = std::array::from_fn(|c| unsafe { (*buffers.add(c + 4)).cast_mut() });
            if separate_halves(&pcm, &rear) {
                state.field_block(now, levels, rear.map(|p| power(unsafe { &*p })));
            } else {
                state.starter = None;
                state.lead = None;
                state.cold = None;
                state.note(INVALID_REAR);
            }
        }
        ROUTE.set(state);
        return;
    }
    if !stereo(levels) {
        if levels.iter().any(|v| !v.is_finite() || *v > 1e-10) {
            state.partial(i, now, levels);
        } else {
            state.invalidate_cold_slot(i);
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
        // SAFETY: the four source buffers passed the overlap check above.
        attenuate(unsafe { &mut **ptr }, gain);
    }
    let cold = matches!(gain, Gain::Ramp(_, to) if to == COLD_GAIN);
    let starter = cold || matches!(gain, Gain::Ramp(_, to) if to == START_GAIN);
    if starter && super::meters::enabled() {
        let counter = if cold { &COLD_BLOCKS } else { &START_BLOCKS };
        counter.fetch_add(1, Ordering::Relaxed);
    }
    larp_gpu::emoto::record_street_block(ride, starter);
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
    const MONO_0: [f32; 4] = [0.004, 0., 0., 0.];

    #[test]
    fn delayed_first_throttle_can_have_a_short_channel_zero_lead_in() {
        let mounted = Instant::now();
        let t = |ms: u64| mounted + Duration::from_millis(8464 + ms);
        for field_first in [false, true] {
            let mut r = Route::default();
            r.begin(1);
            r.partial(76, t(0), MONO_0);
            r.partial(76, t(5), MONO_0);
            // Even with a qualifying 30 ms imbalance, wait for two
            // interleaved 4+5 observations and then the same source.
            let first = if field_first { 105 } else { 110 };
            for ms in (10..=START_MS).step_by(5) {
                // A lone rear channel initially, then repeated 4+5 only.
                let rear = if ms < 100 { [0., 0.001, 0., 0.] } else { REAR };
                if field_first { r.witness(t(ms - 1), [0.; 4], rear); }
                let gain = r.source(76, t(ms), ms == 30);
                if !field_first { r.witness(t(ms + 1), [0.; 4], rear); }
                let expected = if ms < first || ms == START_MS { Gain::Pass }
                    else if ms == first { Gain::Ramp(1., START_GAIN) }
                    else { Gain::Ramp(START_GAIN, START_GAIN) };
                assert_eq!(gain, expected, "at {ms} ms, field first {field_first}");
                assert!(!r.locked);
            }
            assert_eq!(r.reported, MONO | STEREO | RESUMED | DOMINANT | PAIRED | EARLY_PAIR | EXPIRED);
            assert!(r.starter.is_none() && !r.locked);
        }
    }

    #[test]
    fn resumed_mono_requires_consecutive_rear_pairs_and_never_retries_a_broken_lead() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        let lone = [0., REAR[1], 0., 0.];
        let mut r = Route::default();
        r.begin(1);
        r.partial(77, t(0), MONO_0);
        assert_eq!(r.source(77, t(5), true), Gain::Pass);
        r.witness(t(6), [0.; 4], REAR);
        r.witness(t(7), [0.; 4], REAR); // same source block
        assert_eq!(r.source(77, t(10), true), Gain::Pass);
        r.witness(t(11), [0.; 4], lone);
        for ms in [15, 20] {
            assert_eq!(r.source(77, t(ms), true), Gain::Pass);
            r.witness(t(ms + 1), [0.; 4], REAR);
        }
        let mut samples = [1.; FRAME];
        attenuate(&mut samples, r.source(77, t(25), true));
        assert_eq!(samples[0], 1.);
        assert!(samples[SAMPLES_PER_MS..].iter().all(|&v| v == START_GAIN && v > 0.));
        r.witness(t(26), [0.; 4], lone);
        // Even renewed evidence cannot re-arm this early opportunity.
        for ms in (30..180).step_by(5) {
            assert_eq!(r.source(77, t(ms), true), Gain::Pass);
            r.witness(t(ms + 1), [0.; 4], REAR);
        }
        assert_eq!(r.source(77, t(180), true), Gain::Ramp(1., START_GAIN));
        assert!(!r.locked);
    }

    #[test]
    fn resumed_mono_does_not_bypass_ambiguity_age_or_normal_mute_quarantine() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        for case in 0..10 {
            let mut r = Route::default();
            r.begin(1);
            r.partial(65, t(0), MONO_0);
            assert_eq!(r.source(65, t(5), case != 0), Gain::Pass);
            r.witness(t(6), [0.; 4], REAR);
            assert_eq!(r.source(65, t(10), false), Gain::Pass);
            r.witness(t(11), [0.; 4], REAR);
            match case {
                0 => {} // no early channel dominance
                1 => r.witness(t(12), [0.1, 0., 0., 0.], REAR),
                2 => r.witness(t(12), [0.; 4], [0.2, 0.1, 0.2, 0.]),
                3 => r.witness(t(12), [0.; 4], [f32::NAN, 0.1, 0., 0.]),
                4 => r.begin(2),
                5 => r.partial(65, t(12), MONO_0),
                6 => r.ordinary_field(t(12)),
                7 => { assert_eq!(r.source(66, t(12), true), Gain::Pass); }
                _ => {}
            }
            let now = match case { 8 => 39, 9 => 65, _ => 15 }; // 28 ms field / 55 ms source
            assert_eq!(r.source(65, t(now), false), Gain::Pass, "case {case}");
            assert_eq!(r.reported & EARLY_PAIR, 0);
            assert!(!r.locked);
        }
    }

    #[test]
    fn early_reduction_stops_before_touching_a_competing_stereo_group() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        let mut r = Route::default();
        r.begin(1);
        r.partial(77, t(0), MONO_0);
        for ms in [5, 10] {
            assert_eq!(r.source(77, t(ms), true), Gain::Pass);
            r.witness(t(ms + 1), [0.; 4], REAR);
        }
        assert_eq!(r.source(77, t(15), true), Gain::Ramp(1., START_GAIN));
        // A different source now owns the stereo route. Even a normal
        // witness cannot shorten its own 180 ms hold after that conflict.
        for ms in (20..200).step_by(5) {
            let mut traffic = [-0.42; FRAME];
            attenuate(&mut traffic, r.source(65, t(ms), true));
            assert_eq!(traffic, [-0.42; FRAME]);
            assert!(!r.locked && r.starter.is_none());
            r.ordinary_field(t(ms + 1));
        }
        assert_eq!(r.source(65, t(200), true), Gain::Down);
    }

    #[test]
    fn mono_cannot_prime_another_group_another_shape_or_a_late_attempt() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        for which in 0..12 {
            let mut r = Route::default();
            r.begin(1);
            r.partial(68, t(0), MONO_0);
            let mut at = 10;
            match which {
                0 => r.partial(69, t(5), MONO_0),
                1 => r.partial(68, t(5), [0., 1., 0., 0.]),
                2 => r.partial(68, t(5), [1., 0., 0.1, 0.]),
                3 => r.partial(68, t(5), [1., 0., 0., f32::NAN]),
                4 => r.partial(68, t(5), [f32::INFINITY, 0., 0., 0.]),
                5 => r.reject(t(5)),
                6 => at = 55,
                7 => { r.partial(68, t(50), MONO_0); at = 100; }
                8 => { r.source(68, t(3), true); r.partial(68, t(5), MONO_0); }
                9 => r.ordinary_field(t(5)),
                10 => { r.source(68, t(3), true); r.ordinary_field(t(5)); }
                _ => {} // stereo starts on a different group
            }
            let source = if which == 11 { 69 } else { 68 };
            // Even a valid-looking mono retry cannot undo an earlier rejection.
            if which < 6 { r.partial(68, t(8), MONO_0); }
            for ms in (at..=350).step_by(5) {
                assert_eq!(r.source(source, t(ms), true), Gain::Pass, "case {which}");
                r.witness(t(ms + 1), [0.; 4], REAR);
            }
            assert!(r.starter.is_none() && !r.locked, "case {which}");
        }
    }

    #[test]
    fn early_front_witness_keeps_the_original_late_normal_lock() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        let mut r = Route::default();
        r.begin(1);
        r.partial(68, t(0), MONO_0);
        for ms in (5..180).step_by(5) {
            assert_eq!(r.source(68, t(ms), true), Gain::Pass);
            r.ordinary_field(t(ms + 1));
        }
        assert!(r.starter.is_none());
        assert_eq!(r.source(68, t(180), true), Gain::Down);
        assert_eq!(r.source(68, t(185), true), Gain::Silent);
    }

    #[test]
    fn cold_start_requires_two_interleaved_full_fields_before_a_partial_fade() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        assert!((20. * COLD_GAIN.log10() - COLD_DB as f32).abs() < 0.001);
        for id in [64, 71] {
            let mut r = Route::default();
            r.begin(1);
            r.partial(id, t(0), MONO_0);
            assert_eq!(r.source(id, t(5), true), Gain::Pass);
            // The field can fill in over several callbacks. No combination
            // of partial observations qualifies as a simultaneous response.
            r.field_block(t(6), [0.01, 0., 0., 0.], [0.; 4]);
            assert_eq!(r.source(id, t(10), true), Gain::Pass);
            r.field_block(t(11), [0., 0.01, 0.01, 0.01], REAR);
            assert_eq!(r.source(id, t(15), true), Gain::Pass);
            r.field_block(t(16), [0.01; 4], REAR);
            r.field_block(t(17), [0.01; 4], REAR);
            assert_eq!(r.source(id, t(20), true), Gain::Pass);
            r.field_block(t(21), [0.01; 4], REAR);
            for ms in (25..QUARANTINE_MS).step_by(5) {
                let gain = r.source(id, t(ms), ms == 25);
                assert_eq!(gain, Gain::Ramp(if ms == 25 { 1. } else { COLD_GAIN }, COLD_GAIN));
                assert!(!r.locked && r.starter.is_none());
                let mut samples = [1.; FRAME];
                attenuate(&mut samples, gain);
                assert!(samples.iter().all(|&v| v > 0.));
                assert!(samples[SAMPLES_PER_MS..].iter().all(|&v| v == COLD_GAIN));
                // Keep a quiet send verifiable even under the trim.
                let send = power(&samples) * 1e-6;
                r.field_block(t(ms + 1), [send; 4], [send, send, 0., 0.]);
            }
            assert_eq!(r.source(id, t(QUARANTINE_MS), false), Gain::Ramp(COLD_GAIN, 0.));
            assert!(r.locked && r.cold.is_none());
            assert_eq!(r.source(id, t(185), false), Gain::Silent);
        }
    }

    #[test]
    fn ordinary_beds_and_ambiguous_sources_cannot_earn_the_cold_fade() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        for case in 0..9 {
            let mut r = Route::default();
            r.begin(1);
            r.partial(71, t(0), MONO_0);
            for ms in (5..150).step_by(5) {
                // A lone dominant channel pair is insufficient.
                let dominant = case != 0 && (case != 1 || ms == 5);
                assert_eq!(r.source(71, t(ms), dominant), Gain::Pass, "case {case}");
                let mut front = [0.01; 4];
                let mut rear = REAR;
                match case {
                    2 => rear = [0.; 4],
                    3 => rear[1] = 0.,
                    4 => rear[3] = 0.001,
                    5 => rear[2] = f32::NAN,
                    6 => front[1] = f32::INFINITY,
                    7 => front[2] = 0.,
                    8 if ms == 10 => continue, // missed interleaved field
                    _ => {}
                }
                r.field_block(t(ms + 1), front, rear);
                assert!(!r.locked);
            }
        }
        let mut r = Route::default();
        r.begin(1);
        r.source(64, t(0), true);
        assert!(r.cold.is_none()); // no mono lead
        r.begin(2);
        r.ordinary_field(t(0));
        r.partial(64, t(1), MONO_0);
        r.source(64, t(5), true);
        assert!(r.cold.is_none()); // pre-existing field
        r.begin(3);
        r.partial(64, t(0), MONO_0);
        assert!(!r.invalidate_cold_slot(77));
        assert!(r.invalidate_cold_slot(64));
        r.source(64, t(5), true);
        assert!(r.cold.is_none()); // lead interrupted by a slot change
    }

    #[test]
    fn cold_start_cannot_survive_a_change_or_restart_after_loss() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        for case in 0..10 {
            let mut r = Route::default();
            r.begin(1);
            r.partial(64, t(0), MONO_0);
            for ms in [5, 10] {
                assert_eq!(r.source(64, t(ms), true), Gain::Pass);
                r.field_block(t(ms + 1), [0.01; 4], REAR);
            }
            assert_eq!(r.source(64, t(15), true), Gain::Ramp(1., COLD_GAIN));
            r.field_block(t(16), [0.01; 4], REAR);
            let mut id = 64;
            match case {
                0 => r.field_block(t(17), [0.01; 4], [0.; 4]),
                1 => r.field_block(t(17), [0.; 4], REAR),
                2 => assert!(r.invalidate_cold_slot(12)),
                3 => assert!(r.invalidate_cold_slot(64)),
                4 => id = 71, // different stereo group
                5 => r.reject(t(17)),
                6 => r.partial(64, t(17), MONO_0),
                7 => r.begin(2),
                8 => r.cold.as_mut().unwrap().blocks = COLD_LIMIT,
                _ => {}
            }
            let now = if case == 9 { 44 } else { 20 };
            let mut traffic = [-0.42; FRAME];
            attenuate(&mut traffic, r.source(id, t(now), true));
            assert_eq!(traffic, [-0.42; FRAME], "case {case}");
            assert!(r.cold.is_none() && !r.locked);
            if case == 7 { continue; } // fresh ride has its own normal lock
            for ms in ((now + 5)..150).step_by(5) {
                r.field_block(t(ms - 1), [0.01; 4], REAR);
                assert_eq!(r.source(id, t(ms), true), Gain::Pass, "case {case}");
            }
        }
    }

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
        attenuate(&mut data[0], Gain::Ramp(1., START_GAIN));
        assert_eq!(data[0][0], 1.);
        assert!(data[0][SAMPLES_PER_MS - 1..].iter().all(|&x| x == START_GAIN));
        assert!(data[0].iter().all(|x| *x > 0.) && data[1..].iter().all(|x| x == &[1.; FRAME]));
    }

    #[test]
    fn quiet_starter_keeps_its_own_witness_until_the_normal_source_goes_silent() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        let mut r = Route::default();
        r.begin(4);
        // Simulate the weak rear send measured with the former -24 dB trim.
        // Feed back the actual block power so muting or over-attenuating
        // the initial signal would lose the pair and let the gas motor back.
        let send = 10_f32.powf((-59.4 + 24.) / 10.);
        assert_eq!(START_DB, -54);
        assert!((20. * START_GAIN.log10() - START_DB as f32).abs() < 0.001);
        for ms in (0..1000).step_by(5) {
            let gain = r.source(65, t(ms), ms == 0);
            let mut block = [1.; FRAME];
            attenuate(&mut block, gain);
            match ms {
                0 | 5 => assert_eq!(block, [1.; FRAME]),
                10 => assert_eq!(gain, Gain::Ramp(1., START_GAIN)),
                _ => assert_eq!(block, [START_GAIN; FRAME]),
            }
            let rear = power(&block) * send;
            r.witness(t(ms + 1), [0.; 4], [rear, rear, 0., 0.]);
        }
        r.ordinary_field(t(999));
        let mut handoff = [1.; FRAME];
        attenuate(&mut handoff, r.source(65, t(1000), false));
        assert_eq!(handoff[0], START_GAIN);
        assert!(handoff[SAMPLES_PER_MS - 1..].iter().all(|&x| x == 0.));
        for ms in (1005..1500).step_by(5) {
            let mut block = [0.7; FRAME];
            attenuate(&mut block, r.source(65, t(ms), false));
            assert_eq!(block, [0.; FRAME]);
        }
    }

    #[test]
    fn normal_lock_reaches_zero_within_one_ms_and_conflicts_pass_unmodified() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        let mut r = Route::default();
        r.begin(3);
        assert_eq!(r.source(74, zero, false), Gain::Pass);
        r.ordinary_field(t(2));
        let mut edge = [1.; FRAME];
        attenuate(&mut edge, r.source(74, t(5), false));
        assert_eq!(edge[0], 1.);
        assert!(edge.windows(2).all(|s| s[0] >= s[1]));
        assert!(edge[47..].iter().all(|&x| x == 0.));
        for (id, ms) in [(61, 10), (61, 15), (74, 20)] {
            let mut other = [-0.4; FRAME];
            attenuate(&mut other, r.source(id, t(ms), true));
            assert_eq!(other, [-0.4; FRAME]);
        }
    }

    #[test]
    fn a_fresh_pair_can_follow_any_bike_and_expires_on_change() {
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
        // An unrelated field just before the source returns is insufficient.
        r.ordinary_field(t(179));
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
