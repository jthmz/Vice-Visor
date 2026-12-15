//! Opt-in, single-use lab comparison. The meter worker recognizes an
//! activation pattern, not an audio source identity or a routing graph.
//! A short gain test on one candidate can falsify that hypothesis. A
//! missing signal must never select a substitute or affect final outputs.
use super::FRAME;
use std::sync::{OnceLock, atomic::{AtomicU64, AtomicU32, Ordering::*}};
use std::time::Instant;

const BASELINE: u64 = 1_500;
const LENGTH: u64 = 3_000;
const FRESH: u64 = 145;
const CANCEL: u64 = u64::MAX;
static START: OnceLock<Instant> = OnceLock::new();
static LEASE: AtomicU64 = AtomicU64::new(0);
static BLOCKS: AtomicU32 = AtomicU32::new(0);

pub(super) fn configure() {
    // Suppress the normal final-output Solo path even if the meter
    // flags are incomplete or its worker cannot start.
    if std::env::var("VICE_VISOR_BIKE_MOTOR_TRIAL").as_deref() == Ok("1") {
        let _ = START.set(Instant::now());
    }
}

pub(super) fn requested() -> bool { START.get().is_some() }

#[derive(Default, Clone, Copy)]
pub(super) struct Bin {
    source: Option<(usize,f32)>,
    witness: Option<(usize,f32)>,
    ambiguous: bool,
}

impl Bin {
    pub(super) fn see(&mut self, i: usize, shape: u32, level: f32) {
        let slot = match shape {
            516 => &mut self.source,
            8 => &mut self.witness,
            _ => return,
        };
        self.ambiguous |= slot.replace((i,level)).is_some();
    }
}

#[derive(Default)]
pub(super) struct Experiment {
    quiet: u8,
    onset: Option<(usize,u64)>,
    pair: Option<(usize,usize,u64)>,
    last: u64,
    pulse: Option<u64>,
    done: bool,
}

impl Experiment {
    fn plan(&mut self, now: u64, solo: bool, bin: Bin) -> u64 {
        if self.done { return 0; }
        let gap = now.saturating_sub(self.last);
        self.last = now;
        if !solo || bin.ambiguous || gap > FRESH || now >= u64::from(u32::MAX) {
            self.done = self.pair.is_some() || self.onset.is_some();
            self.quiet = 0;
            return 0;
        }
        let Some((a,level)) = bin.source else {
            self.done = self.onset.is_some();
            self.quiet = if bin.witness.is_none() { self.quiet.saturating_add(1) } else { 0 };
            return 0;
        };
        if self.quiet < 3 { self.quiet = 0; return 0; }
        let (first, at) = *self.onset.get_or_insert((a,now));
        if first != a || (self.pair.is_none() && now-at > 210) {
            self.done = true;
            return 0;
        }
        let Some((b,echo)) = bin.witness else {
            self.done = self.pair.is_some();
            return 0;
        };
        // Both groups must appear together after mounting. Reject
        // unrelated low-level activity, including after initial pairing.
        if a == b || !(level > 1e-5 && echo > 1e-6 && level > echo && level < 1000.*echo) {
            self.done = true;
            return 0;
        }
        let (source,witness,paired) = *self.pair.get_or_insert((a,b,now));
        if (a,b) != (source,witness) { self.done = true; return 0; }
        if now-paired < BASELINE { return 0; }
        let elapsed = now - *self.pulse.get_or_insert(now);
        if elapsed >= LENGTH { self.done = true; return 0; }
        // Two 10-bit indices, 12-bit pulse age and 32-bit issue time.
        (now << 32) | (elapsed << 20) | ((b as u64) << 10) | a as u64
    }

    pub(super) fn update(&mut self, bin: Bin) {
        let Some(epoch) = START.get() else { return; };
        if self.done { return; }
        let before = LEASE.load(Acquire);
        let paired = self.pair.is_some();
        let now = epoch.elapsed().as_millis() as u64;
        if before == CANCEL { self.done = true; }
        let next = self.plan(now, larp_gpu::emoto::solo_active(), bin);
        if LEASE.compare_exchange(before,next,AcqRel,Acquire).is_err() {
            self.done = true;
        }
        if self.done {
            LEASE.store(0, Release);
            tracing::info!(blocks=BLOCKS.load(Relaxed), "E-Moto motor A/B ended; original mix");
        } else if !paired && self.pair.is_some() {
            tracing::info!(pair=?self.pair, "E-Moto motor A/B baseline");
        } else if before == 0 && next != 0 {
            tracing::info!(pair=?self.pair, "E-Moto motor A/B -9 dB for 3 s");
        }
    }
}

fn age(lease: u64, now: u64, solo: bool) -> Option<u64> {
    let delay = now.checked_sub(lease >> 32)?;
    let elapsed = ((lease >> 20) & 4095) + delay;
    (solo && delay < FRESH && elapsed < LENGTH).then_some(elapsed)
}

fn separate(channels: &[*mut [f32;FRAME];4]) -> bool {
    channels.iter().enumerate().all(|(i, &p)| {
        !p.is_null() && p.is_aligned() &&
            channels[..i].iter().all(|&q| p.addr().abs_diff(q.addr()) >= size_of::<[f32;FRAME]>())
    })
}

fn reduce(samples: &mut [f32;FRAME], elapsed: u64) {
    // 20 ms edges, no gain on subsequent buffers if a guard fails.
    for (n,sample) in samples.iter_mut().enumerate() {
        let ms = elapsed as f32 + n as f32/48.;
        let blend = (ms.min(LENGTH as f32 - ms) / 20.).clamp(0.,1.);
        *sample *= 1. - (1. - 0.3548134)*blend;
    }
}

// SAFETY: called only with the current live group's buffer array on the
// mixer thread. No pointers or sample values survive this callback.
pub(super) unsafe fn compare(i: usize, channels: usize, sends: u32, output: bool,
    peak: f32, solo: bool, buffers: *const *const [f32; FRAME]) {
    let lease = LEASE.load(Acquire);
    if lease == 0 || lease == CANCEL { return; }
    let source = (lease & 1023) as usize;
    let witness = ((lease >> 10) & 1023) as usize;
    let is_source = !output && channels == 4 && sends == 2;
    let is_witness = !output && channels == 8 && sends == 0;
    let reject = || { let _ = LEASE.compare_exchange(lease,CANCEL,AcqRel,Acquire); };
    if !solo || (i == source && !is_source) || (i == witness && !is_witness)
        || (peak > 1e-10 && ((is_source && i != source) || (is_witness && i != witness))) {
        return reject();
    }
    if i != source { return; }
    let Some(clock) = START.get() else { return; };
    let Some(ms) = age(lease,clock.elapsed().as_millis() as u64,solo) else { return reject(); };
    // SAFETY: the verified live group has exactly four channels. Check
    // the entire set before writing to any of them, including overlaps.
    let pcm = std::array::from_fn(|j| unsafe { (*buffers.add(j)).cast_mut() });
    if !separate(&pcm) || !peak.is_finite() || peak <= 1e-10 { return reject(); }
    if LEASE.load(Acquire) != lease || !larp_gpu::emoto::solo_active() { return; }
    for channel in pcm {
        // SAFETY: same mixer-owned current PCM frames as the level
        // observer. All immutable observations have finished.
        reduce(unsafe { &mut *channel }, ms);
    }
    BLOCKS.fetch_add(1, Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair() -> Bin {
        let mut bin = Bin::default();
        bin.see(55,516,0.1);
        bin.see(77,8,0.001);
        bin
    }

    fn baseline() -> Experiment {
        let mut exp = Experiment::default();
        for t in [100,200,300] { assert_eq!(exp.plan(t,true,Bin::default()),0); }
        let mut onset = Bin::default();
        onset.see(55,516,0.1);
        assert_eq!(exp.plan(400,true,onset),0);
        for t in (500..2000).step_by(100) { assert_eq!(exp.plan(t,true,pair()),0); }
        exp
    }

    #[test]
    fn one_pulse_after_quiet_mount_and_paired_baseline() {
        let mut exp = baseline();
        for t in (2000..5000).step_by(100) {
            let lease = exp.plan(t,true,pair());
            assert_eq!(lease & 1023,55);
            assert_eq!((lease>>10) & 1023,77);
            assert_eq!(age(lease,t,true),Some(t-2000));
            assert_eq!(age(lease,t,false),None);
            assert_eq!(age(lease,t+FRESH,true),None);
            assert_eq!(age(lease,5000,true),None);
        }
        for t in [5000,5100,5200] { assert_eq!(exp.plan(t,true,pair()),0); }
        assert!(exp.done);
    }

    #[test]
    fn stale_dismounted_changed_or_ambiguous_stops_the_trial() {
        let mut duplicate = pair();
        duplicate.see(90,516,0.2);
        let mut changed = pair();
        changed.source = Some((56,0.1));
        let mut missing = pair();
        missing.witness = None;
        for (t,solo,bin) in [(2100,false,pair()),(2200,true,pair()),(2100,true,duplicate),
            (2100,true,changed),(2100,true,missing),(2100,true,Bin::default())] {
            let mut exp = baseline();
            assert_ne!(exp.plan(2000,true,pair()),0);
            assert_eq!(exp.plan(t,solo,bin),0);
            assert_eq!(exp.plan(t+100,true,pair()),0);
        }
        let mut truck = Experiment::default();
        for t in (100..5000).step_by(100) { assert_eq!(truck.plan(t,true,pair()),0); }
    }

    #[test]
    fn refuse_null_duplicate_and_overlapping_channels_before_gain() {
        let mut frames = [[1.; FRAME];4];
        let mut pointers = frames.each_mut().map(std::ptr::from_mut);
        assert!(separate(&pointers));
        pointers[3] = pointers[0];
        assert!(!separate(&pointers));
        pointers[3] = pointers[0].cast::<f32>().wrapping_add(1).cast();
        assert!(!separate(&pointers));
        pointers[3] = std::ptr::null_mut();
        assert!(!separate(&pointers));
        reduce(&mut frames[0],0);
        reduce(&mut frames[1],100);
        reduce(&mut frames[2],2999);
        assert_eq!(frames[0][0],1.);
        assert!(frames[1].iter().all(|x| (x-0.3548134).abs()<1e-6));
        assert_eq!(frames[2][FRAME-1],1.);
        assert_eq!(frames[3],[1.;FRAME]);
    }
}
