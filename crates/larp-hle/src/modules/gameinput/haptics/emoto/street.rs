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
// from the rear starter. It leaves 30 dB more margin for quiet sends
// to remain detectable as the field fills in.
const COLD_DB: i32 = -24;
const COLD_GAIN: f32 = 0.06309573;
const COLD_LIMIT: u32 = (QUARANTINE_MS * SAMPLES_PER_MS as u64 / FRAME as u64) as u32;
static COLD_BLOCKS: AtomicU32 = AtomicU32::new(0);

// The two Sanchez and two Manchez starts on 0.8.1 all had the same
// mono lead and early source imbalance. The 0+1 send came up before
// 2+3, which took up to 700 ms. The weakest peak in the first 0+1
// bins was -51.6 dB. At -42 dB trim that still clears the -100 dB
// gate. Full silence still needs the 0–3 field.
const FRONT_DB: i32 = -42;
const FRONT_GAIN: f32 = 0.007943282;
const FRONT_MIN_POWER: f32 = 6.3e-6; // -52 dB before trim, 6 dB above the gate after
static FRONT_BLOCKS: AtomicU32 = AtomicU32::new(0);
static BEE_BLOCKS: AtomicU32 = AtomicU32::new(0);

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
const BEE_STAGGER: u32 = 1 << 13;
const BEE_REAR_HOLD: u32 = 1 << 14;

pub(super) fn take_start_blocks() -> u32 {
    let deeper = BEE_BLOCKS.swap(0, Ordering::Relaxed);
    if deeper > 0 {
        tracing::info!(blocks=deeper, target_db=START_DB, "E-Moto Street Bee start attenuation");
    }
    let front = FRONT_BLOCKS.swap(0, Ordering::Relaxed);
    if front > 0 {
        tracing::info!(blocks=front, witness="12/8 channels 0+1", target_db=FRONT_DB,
            "E-Moto Street front start attenuation");
    }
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
            expired=has(EXPIRED), early_pair=has(EARLY_PAIR),
            bee_stagger=has(BEE_STAGGER), bee_rear_hold=has(BEE_REAR_HOLD),
            "E-Moto Street onset observations"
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
    dominant_hits: u8,
    fresh_bee: bool,
    last_field: Option<Instant>,
    last_complete: Option<Instant>,
    paired: bool,
    blocks: u32,
    trim: BeeTrim,
}

#[derive(Clone, Copy)]
struct FrontStart {
    began: Instant,
    dominant_hits: u8,
    left_first: bool,
    last_pair: Option<Instant>,
    pairs: u8,
    blocks: u32,
    trim: BeeTrim,
}

// Only deepen an existing front or cold reduction. The first Bee sends
// ranged from -51.6 dB to above -30 dB. At -54 dB the quiet ones could
// disappear below the -100 dB witness gate and bring the engine back.
// Require three fresh, interleaved sends with at least 12 dB of margin
// at the deeper gain. A fading send gets one return to its normal trim.
#[derive(Default, Clone, Copy)]
struct BeeTrim {
    strong: u8,
    deep: bool,
    retired: bool,
}

impl BeeTrim {
    fn observe(&mut self, weakest: f32, normal: f32) {
        if self.deep {
            if weakest < 4e-10 { self.retired = true; } // 6 dB above the gate
        } else if weakest >= 4e-4 * normal * normal {
            self.strong = self.strong.saturating_add(1);
        } else {
            self.strong = 0;
        }
    }

    fn current(self, normal: f32) -> f32 {
        if self.deep { START_GAIN } else { normal }
    }

    fn step(&mut self, normal: f32, blocks: u32) -> Gain {
        let from = if blocks == 0 { 1. } else { self.current(normal) };
        self.deep = !self.retired && self.strong >= 3;
        Gain::Ramp(from, self.current(normal))
    }
}

#[derive(Default, Clone, Copy)]
struct Route {
    ride: u32,
    bee: bool,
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
    prior_front: Option<Instant>,
    front: Option<FrontStart>,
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
        self.front = None;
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
                // A quiet send can dip below the meter floor at -54 dB.
                // Only coast on an already verified Bee pair. A single
                // side cannot start a fade or extend the 28 ms deadline.
                if self.bee && s.active && s.paired && recent(now, source, 28)
                    && s.last_pair.is_some_and(|t| recent(now, t, 28))
                    && rear[0].max(rear[1]) > 1e-10
                {
                    self.note(BEE_REAR_HOLD);
                    return;
                }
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
        // A full bed cannot prime an early front-pair attempt. An
        // existing reduction can continue into the normal handoff.
        if self.front.is_some_and(|f| f.blocks == 0) { self.front = None; }
        // An ordinary witness takes priority. A brief 0–3 response
        // during pre-roll quarantine must not be mistaken for the 4+5
        // start once it goes quiet. Normal lock rules remain unchanged.
        if self.conflict.is_some_and(|t| recent(now, t, QUARANTINE_MS)) {
            self.lead = None;
            self.starter = None;
        }
    }

    fn front_field(&mut self, now: Instant, front: [f32; 4], rear: [f32; 4]) {
        let (Some(f), Some((_, source))) = (&mut self.front, self.last) else { return };
        if !recent(now, source, 28) || !front.iter().chain(&rear).all(|v| v.is_finite())
            || rear[2] > 1e-10 || rear[3] > 1e-10
            || f.last_pair.is_some_and(|t| !recent(now, t, 28))
        {
            self.front = None;
            return;
        }
        if front[0] <= 1e-10 || front[1] <= 1e-10 {
            let rear_only = front.iter().all(|&v| v <= 1e-10)
                && rear[0] > 1e-10 && rear[1] > 1e-10;
            if f.last_pair.is_some() || rear_only {
                // No fallback from a rear-only start or a broken pair.
                self.front = None;
            } else if front[0] > 1e-10 && front[3] <= 1e-10 && rear[1] <= 1e-10 {
                // The Ultra can light 0, 2 and 4 before the right side.
                f.left_first = true;
            }
            return;
        }
        if f.last_pair.is_some_and(|t| source <= t) { return; }
        if f.blocks == 0 && front[0].min(front[1]) < FRONT_MIN_POWER {
            // A pair still fading in may not survive the trim. Wait for
            // consecutive strong sends instead of pulsing the gain.
            f.pairs = 0;
            f.last_pair = None;
            return;
        }
        // Without a leading left send, accept only a clean 0+1 pair
        // over three consecutive mixer cycles. Reject unrelated beds.
        if f.blocks == 0 && !f.left_first
            && front[2..].iter().chain(&rear).any(|&v| v > 1e-10)
        {
            self.front = None;
            return;
        }
        f.last_pair = Some(now);
        f.pairs = f.pairs.saturating_add(1);
        if self.bee && f.blocks >= 2 {
            // Skip the first ramp. Its louder leading samples can make
            // a weak send look strong enough for a second reduction.
            f.trim.observe(front[0].min(front[1]), FRONT_GAIN);
        }
    }

    fn front_gain(&mut self, tick: Instant, now: Instant, dominant: bool) -> Option<Gain> {
        let f = self.front.as_mut()?;
        // Both the initial imbalance and the pair must appear promptly.
        // After engagement, renew only on a new intervening field block.
        if !recent(now, tick, 28) || !recent(now, f.began, START_MS)
            || (f.blocks == 0 && !recent(now, f.began, 200)) || f.blocks >= MAX_BLOCKS
            || f.last_pair.is_some_and(|t| t <= tick || !recent(now, t, 28))
        {
            self.front = None;
            return None;
        }
        f.dominant_hits = f.dominant_hits.saturating_add(u8::from(dominant));
        let required = if f.left_first { 2 } else { 3 };
        if f.dominant_hits < 2 || f.pairs < required { return None; }
        let gain = f.trim.step(FRONT_GAIN, f.blocks);
        f.blocks += 1;
        self.cold = None;
        self.starter = None;
        Some(gain)
    }

    // A 100 ms bin cannot prove simultaneous activity. Require a full
    // six-channel block and an interleaved second response on the mixer.
    // On a fresh Bee start one rear side can arrive or fade separately.
    // Both observations still need all four fronts and a live rear send.
    fn cold_field(&mut self, now: Instant, front: [f32; 4], rear: [f32; 4]) {
        let (Some(cold), Some((_, source))) = (&mut self.cold, self.last) else { return };
        let active = front.iter().filter(|&&v| v > 1e-10).count();
        let complete = active == 4 && rear[0] > 1e-10 && rear[1] > 1e-10;
        if !recent(now, source, 28) || !front.iter().chain(&rear).all(|v| v.is_finite())
            || rear[2] > 1e-10 || rear[3] > 1e-10
            || cold.last_field.is_some_and(|t| !recent(now, t, 28))
        {
            self.cold = None;
        } else if complete || (cold.fresh_bee && active == 4 && rear[0].max(rear[1]) > 1e-10) {
            if cold.last_field.is_some_and(|t| source <= t) { return; }
            if complete { cold.last_complete = Some(now); }
            cold.paired = cold.last_field.is_some()
                && cold.last_complete.is_some_and(|t| recent(now, t, 28));
            if cold.blocks > 0 && !cold.paired {
                self.cold = None;
                return;
            }
            cold.last_field = Some(now);
            if self.bee && cold.blocks >= 2 {
                let weakest = front.into_iter().chain([rear[0], rear[1]]).fold(f32::INFINITY, f32::min);
                cold.trim.observe(weakest, COLD_GAIN);
            }
        } else if cold.last_field.is_some() || (active == 4 && !cold.fresh_bee)
            || (active == 0 && rear[0] > 1e-10 && rear[1] > 1e-10)
        {
            // The fronts may arrive first, but cannot arm the fade.
            // A rear-only route or loss of a proven field ends this try.
            self.cold = None;
        }
    }

    fn field_block(&mut self, now: Instant, front: [f32; 4], rear: [f32; 4]) {
        self.front_field(now, front, rear);
        self.cold_field(now, front, rear);
        if front.iter().all(|x| x.is_finite() && *x > 1e-10) {
            self.ordinary_field(now);
        } else {
            self.witness(now, front, rear);
        }
    }

    fn invalidate_cold_slot(&mut self, i: usize) -> bool {
        if self.front.is_none() && self.cold.is_none() && self.lead.is_none() { return false; }
        if i != 12 && !self.last.or(self.lead).is_some_and(|(id, _)| id == i) { return false; }
        self.cold = None;
        self.front = None;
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
                if let Some((_, began)) = lead && i != 12 && !self.cold_blocked {
                    let fresh = !self.prior_front.is_some_and(|t| recent(began, t, QUARANTINE_MS));
                    self.cold = Some(ColdStart {
                        dominant_hits: u8::from(dominant), fresh_bee: self.bee && fresh,
                        ..ColdStart::default()
                    });
                    if fresh {
                        self.front = Some(FrontStart {
                            began, dominant_hits: u8::from(dominant), left_first: false,
                            last_pair: None, pairs: 0, blocks: 0,
                            trim: BeeTrim::default(),
                        });
                    }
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
            self.front = None;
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
            if !recent(now, tick, 28) || cold.last_field.is_some_and(|f| f <= tick || !recent(now, f, 28))
                || (cold.blocks > 0 && !cold.last_complete.is_some_and(|f| recent(now, f, 28)))
            {
                self.cold = None;
            } else if quarantined {
                // The imbalance can precede the field on the Ultra. Keep
                // two distinct hits on this same uninterrupted source.
                let previous = cold.dominant_hits;
                cold.dominant_hits = previous.saturating_add(u8::from(dominant));
                let qualified = if cold.fresh_bee { cold.dominant_hits >= 2 }
                    else { previous > 0 && dominant };
                if cold.blocks >= COLD_LIMIT {
                    self.cold = None;
                } else if cold.paired && (cold.blocks > 0 || qualified)
                    && cold.last_complete.is_some_and(|f| recent(now, f, 28))
                {
                    let gain = cold.trim.step(COLD_GAIN, cold.blocks);
                    cold.blocks += 1;
                    if cold.fresh_bee && (cold.last_complete != cold.last_field
                        || (cold.blocks == 1 && !dominant))
                    {
                        self.note(BEE_STAGGER);
                    }
                    return gain;
                }
            }
        }
        if !quarantined {
            let cold = self.cold.take().filter(|c| c.blocks != 0);
            // After silencing the source its downstream signal naturally goes
            // quiet. Require a new witness after a gap, conflict or new ride.
            if self.locked {
                return Gain::Silent;
            }
            if self.field.is_some_and(|t| recent(now, t, 28)) {
                self.locked = true;
                self.note(NORMAL);
                if let Some(f) = self.front.take().filter(|f| f.blocks > 0) {
                    return Gain::Ramp(f.trim.current(FRONT_GAIN), 0.);
                }
                if let Some(c) = cold { return Gain::Ramp(c.trim.current(COLD_GAIN), 0.); }
                if self.starter.take().is_some_and(|s| s.active) {
                    return Gain::Ramp(START_GAIN, 0.);
                }
                return Gain::Down;
            }
        }
        if let Some(gain) = self.front_gain(tick, now, dominant) { return gain; }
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
    if !field && (i == 12 || n != 4 || sends != 2) {
        let mut state = ROUTE.get();
        // A different layout in the same slot is positive evidence of
        // reuse. Do not carry a lock through it, even within one tick.
        if state.ride == ride && state.last.or(state.lead).is_some_and(|(id, _)| id == i || i == 12) {
            state.reject(Instant::now());
            state.note(INVALID_LAYOUT);
            ROUTE.set(state);
        }
        return;
    }
    let now = Instant::now();
    let mut state = ROUTE.get();
    if state.ride != ride {
        state.begin(ride);
        state.bee = larp_gpu::emoto::street_bee(ride);
    }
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
        if state.last.is_none() && state.lead.is_none()
            && levels.iter().any(|v| !v.is_finite() || *v > 1e-10)
        {
            state.prior_front = Some(now);
        }
        if state.cold.is_none() && state.front.is_none()
            && levels.iter().all(|x| x.is_finite() && *x > 1e-10)
        {
            state.ordinary_field(now);
        } else if state.starter.is_some() || state.cold.is_some() || state.front.is_some() {
            // SAFETY: only for the eight-channel field. Read the second
            // half only after checking alignment, aliasing and overlap.
            let rear = std::array::from_fn(|c| unsafe { (*buffers.add(c + 4)).cast_mut() });
            if separate_halves(&pcm, &rear) {
                state.field_block(now, levels, rear.map(|p| power(unsafe { &*p })));
            } else {
                state.starter = None;
                state.lead = None;
                state.cold = None;
                state.front = None;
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
    let front = matches!(gain, Gain::Ramp(_, to) if to == FRONT_GAIN);
    let starter = cold || front || matches!(gain, Gain::Ramp(_, to) if to == START_GAIN);
    if starter && super::meters::enabled() {
        let deeper = state.front.is_some_and(|f| f.trim.deep) || state.cold.is_some_and(|c| c.trim.deep);
        let counter = if deeper { &BEE_BLOCKS } else if cold { &COLD_BLOCKS }
            else if front { &FRONT_BLOCKS } else { &START_BLOCKS };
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
    const FRONT: [f32; 4] = [0.001, 0.001, 0., 0.];

    #[test]
    fn bee_imbalance_can_precede_the_full_field_without_waiting_for_normal_lock() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        // Synthetic mixer ordering consistent with the pier's 100 ms bins.
        // A front-only block, a single rear side, then both in either order.
        for (id, full_at) in [(71, 25), (77, 30)] {
            let mut r = Route::default();
            r.begin(1);
            r.bee = true;
            r.partial(id, zero, MONO_0);
            for ms in (5..180).step_by(5) {
                let gain = r.source(id, t(ms), ms <= 10);
                let expected = if ms < 35 { Gain::Pass }
                    else if ms == 35 { Gain::Ramp(1., COLD_GAIN) }
                    else { Gain::Ramp(COLD_GAIN, COLD_GAIN) };
                assert_eq!(gain, expected, "group {id} at {ms} ms");
                assert!(!r.locked);
                let mut block = [1.; FRAME];
                attenuate(&mut block, gain);
                let v = power(&block) * 1e-4;
                let front = if ms < 15 { [0.; 4] } else if ms == 15 { MONO_0 } else { [v; 4] };
                let rear = if ms < 25 { [0.; 4] }
                    else if ms <= 30 && ms != full_at { [v, 0., 0., 0.] }
                    else { [v, v, 0., 0.] };
                r.field_block(t(ms + 1), front, rear);
            }
            assert_ne!(r.reported & BEE_STAGGER, 0);
            assert_eq!(r.source(id, t(180), false), Gain::Ramp(COLD_GAIN, 0.));
            assert_eq!(r.source(id, t(185), false), Gain::Silent);
        }
    }

    #[test]
    fn bee_start_rejects_traffic_missing_or_reused_fields_and_expired_rear_pairs() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        for case in 0..10 {
            let mut r = Route::default();
            r.begin(1);
            r.bee = case != 0;
            if case == 1 { r.prior_front = Some(zero); }
            r.partial(if case == 2 { 72 } else { 71 }, t(1), MONO_0);
            for ms in (5..60).step_by(5) {
                let mut other = [0.4; FRAME];
                let id = if case == 3 && ms >= 15 { 74 } else { 71 };
                let gain = r.source(id, t(ms), ms == 5 || (case != 4 && ms == 10));
                attenuate(&mut other, gain);
                let held = case == 9 && (25..45).contains(&ms);
                assert_eq!(other[FRAME - 1], if held { 0.4 * COLD_GAIN } else { 0.4 },
                    "case {case} at {ms} ms");
                if ms < 15 { continue; }
                let rear = match case {
                    5 => [0.; 4],
                    6 if ms % 10 == 0 => [0., 0.001, 0., 0.],
                    6 => MONO_0, // no simultaneous rear pair
                    7 => [0.001, 0.001, 0.1, 0.],
                    8 if ms == 20 => continue,
                    9 if ms > 15 => MONO_0, // the complete field at t=16 expires at t=44
                    _ => REAR,
                };
                r.field_block(t(ms + 1), [0.001; 4], rear);
                if case == 8 { r.field_block(t(ms + 2), [0.001; 4], rear); }
            }
        }
    }

    #[test]
    fn a_single_rear_side_can_only_bridge_a_recent_verified_bee_pair() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        let mut r = Route::default();
        r.begin(1);
        r.bee = true;
        r.partial(74, zero, MONO_0);
        for ms in (5..75).step_by(5) {
            let gain = r.source(74, t(ms), true);
            let expected = match ms {
                25 => Gain::Ramp(1., START_GAIN),
                30 | 35 | 40 | 45 => Gain::Ramp(START_GAIN, START_GAIN),
                _ => Gain::Pass,
            };
            assert_eq!(gain, expected, "at {ms} ms");
            let rear = if ms == 15 || ms == 20 || ms >= 55 { REAR } else { MONO_0 };
            r.field_block(t(ms + 1), [0.; 4], rear);
        }
        assert_ne!(r.reported & BEE_REAR_HOLD, 0);
    }

    #[test]
    fn only_proven_bee_starts_with_sustained_headroom_get_the_deeper_gain() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        for (id, first, normal) in [(71, 20, FRONT_GAIN), (72, 15, COLD_GAIN)] {
            for (bee, quiet) in [(false, false), (true, true), (true, false)] {
                let mut r = Route::default();
                r.begin(7);
                r.bee = bee;
                r.partial(id, zero, MONO_0);
                let mut before = 1.;
                for ms in (5..180).step_by(5) {
                    let gain = r.source(id, t(ms), true);
                    let target = if ms < first { 1. }
                        else if bee && !quiet && ms >= first + 20 { START_GAIN }
                        else { normal };
                    let expected = if ms < first { Gain::Pass } else { Gain::Ramp(before, target) };
                    assert_eq!(gain, expected, "group {id} at {ms} ms");
                    before = target;
                    // Feed back only the steady tail of the source. One dim
                    // channel must veto the extra trim even on a loud bed.
                    let loud = 0.002 * target * target;
                    let low = if quiet { 1e-5 * target * target } else { loud };
                    let (front, rear) = if id == 71 && ms < 175 {
                        ([loud, low, 0., 0.], [0.; 4])
                    } else {
                        ([loud; 4], [loud, low, 0., 0.])
                    };
                    assert!(low > 1e-10);
                    r.field_block(t(ms + 1), front, rear);
                }
                assert_eq!(r.source(id, t(180), true), Gain::Ramp(before, 0.));
                assert_eq!(r.source(id, t(185), true), Gain::Silent);
                assert_eq!(r.source(id + 1, t(190), true), Gain::Pass);
                r.begin(8);
                assert!(!r.bee && !r.locked && r.front.is_none() && r.cold.is_none());
            }
        }
    }

    #[test]
    fn a_fading_bee_send_returns_to_normal_trim_once_without_pumping() {
        for normal in [COLD_GAIN, FRONT_GAIN] {
            let mut trim = BeeTrim::default();
            for block in 2..=4 {
                trim.observe(0.002 * normal * normal, normal);
                assert_eq!(trim.step(normal, block),
                    Gain::Ramp(normal, if block == 4 { START_GAIN } else { normal }));
            }
            trim.observe(2e-10, normal);
            assert_eq!(trim.step(normal, 5), Gain::Ramp(START_GAIN, normal));
            for block in 6..25 {
                trim.observe(0.01 * normal * normal, normal);
                assert_eq!(trim.step(normal, block), Gain::Ramp(normal, normal));
            }
        }
    }

    #[test]
    fn staggered_bee_sends_reduce_the_source_before_full_lock_without_a_gain_bump() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        assert!((20. * FRONT_GAIN.log10() - FRONT_DB as f32).abs() < 0.001);
        // Synthetic 5 ms callbacks following the channel ordering in the
        // four 100 ms traces, not a claim about exact per-block timing.
        for (id, lock) in [(71, 700), (62, 600), (72, 200), (75, 400)] {
            let mut r = Route::default();
            r.begin(1);
            r.partial(id, t(0), MONO_0);
            let trim = if id == 62 { 115 } else { 110 };
            for ms in (5..=lock + 5).step_by(5) {
                let gain = r.source(id, t(ms), ms == 5 || ms == 15);
                let expected = if ms < trim { Gain::Pass }
                    else if ms == trim { Gain::Ramp(1., FRONT_GAIN) }
                    else if ms < lock { Gain::Ramp(FRONT_GAIN, FRONT_GAIN) }
                    else if ms == lock { Gain::Ramp(FRONT_GAIN, 0.) }
                    else { Gain::Silent };
                assert_eq!(gain, expected, "source {id} at {ms} ms");
                assert_eq!(r.locked, ms >= lock);
                let mut block = [1.; FRAME];
                attenuate(&mut block, gain);
                if ms >= lock {
                    assert!(block[47..].iter().all(|&v| v == 0.));
                    assert!(block[0] <= FRONT_GAIN);
                    continue;
                }
                // Feed back a quiet send. The provisional reduction must
                // not erase the proof required on the very next block.
                let v = power(&block) * 10_f32.powf(-5.16);
                assert!(v > 1e-10);
                let (front, rear) = if ms >= lock - 5 {
                    ([v; 4], [v, v, 0., 0.])
                } else if ms < 100 {
                    ([if id == 62 { 0. } else { v }, 0., if id == 75 { v } else { 0. }, 0.],
                     [if id >= 72 { v } else { 0. }, 0., 0., 0.])
                } else if id == 72 || (id == 75 && ms < 200) {
                    ([v, v, v, 0.], [v, v, 0., 0.])
                } else if id == 75 || (id == 62 && ms > 400) {
                    ([v, v, 0., v], [0., v, 0., 0.])
                } else {
                    ([v, v, 0., 0.], [0.; 4])
                };
                r.field_block(t(ms + 1), front, rear);
                // Observing the send twice cannot replace another source.
                if ms == 100 { r.field_block(t(ms + 2), front, rear); }
            }
        }
    }

    #[test]
    fn front_pair_alone_or_a_single_imbalance_never_trims_traffic() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        for case in 0..11 {
            let mut r = Route::default();
            r.begin(1);
            if case == 0 { r.prior_front = Some(t(0)); }
            if case != 1 { r.partial(if case == 2 { 65 } else { 74 }, t(1), MONO_0); }
            for ms in (5..300).step_by(5) {
                let mut traffic = [0.37; FRAME];
                let dominant = case != 3 || ms == 5;
                attenuate(&mut traffic, r.source(74, t(ms), dominant));
                assert_eq!(traffic, [0.37; FRAME], "case {case} at {ms} ms");
                let mut front = FRONT;
                let mut rear = [0.; 4];
                match case {
                    4 => front[2] = 0.1, // three-channel bed without the lead
                    5 => rear[3] = 0.1,
                    6 => rear[2] = f32::NAN,
                    7 => front[0] = f32::INFINITY,
                    8 => front[(ms / 5 % 2) as usize] = 0., // never simultaneous
                    9 if ms < 205 => front = [0.; 4], // late pair
                    10 if ms % 10 == 0 => front[1] = 1e-6, // no two strong sends
                    _ => {}
                }
                r.field_block(t(ms + 1), front, rear);
            }
            assert!(!r.locked);
        }
    }

    #[test]
    fn front_trim_ends_on_a_broken_send_conflict_or_expiry_without_retrying() {
        let zero = Instant::now();
        let t = |ms| zero + Duration::from_millis(ms);
        for case in 0..11 {
            let mut r = Route::default();
            r.begin(1);
            r.partial(71, t(0), MONO_0);
            for ms in [5, 10, 15] {
                assert_eq!(r.source(71, t(ms), true), Gain::Pass);
                r.field_block(t(ms + 1), FRONT, [0.; 4]);
            }
            assert_eq!(r.source(71, t(20), true), Gain::Ramp(1., FRONT_GAIN));
            if case != 0 { r.field_block(t(21), FRONT, [0.; 4]); }
            let mut id = 71;
            match case {
                1 => r.field_block(t(22), MONO_0, [0.; 4]),
                2 => r.field_block(t(22), FRONT, [0., 0., 0., 0.1]),
                3 => r.field_block(t(22), FRONT, [f32::NAN; 4]),
                4 => r.partial(id, t(22), MONO_0),
                5 => assert!(r.invalidate_cold_slot(id)),
                6 => id = 78,
                7 => r.begin(2),
                8 => r.front.as_mut().unwrap().blocks = MAX_BLOCKS,
                9 => r.front.as_mut().unwrap().began = t(25) - Duration::from_millis(START_MS),
                _ => {}
            }
            let start = if case == 10 { 48 } else { 25 };
            for ms in (start..280).step_by(5) {
                assert_eq!(r.source(id, t(ms), true), Gain::Pass, "case {case} at {ms} ms");
                assert!(r.front.is_none() && !r.locked);
                r.field_block(t(ms + 1), FRONT, [0.; 4]);
            }
        }
    }

    #[test]
    fn a_repurposed_mixer_slot_cannot_inherit_a_lock() {
        let mut samples = [[1.0_f32; FRAME]; 4];
        let buffers = samples.each_mut().map(|v| v as *const [f32; FRAME]);
        for i in [12, 71, 78] {
            let mut r = Route::default();
            r.begin(4);
            let now = Instant::now();
            assert_eq!(r.source(71, now, false), Gain::Pass);
            r.ordinary_field(now);
            assert_eq!(r.source(71, now, false), Gain::Down);
            ROUTE.set(r);
            // SAFETY: four distinct frames remain alive for the whole
            // callback. The new layout has no sends and owns no route.
            unsafe { visit(4, i, 4, 0, buffers.as_ptr()); }
            let mut r = ROUTE.take();
            assert_eq!(samples, [[1.; FRAME]; 4]);
            assert_eq!(r.locked, i == 78);
            assert_eq!(r.source(71, r.conflict.unwrap_or(now), false),
                if i == 78 { Gain::Silent } else { Gain::Pass });
        }
    }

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
