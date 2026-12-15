//! Private motor A/B only. Estimate whether the two active channels of
//! the observed 4ch/2-send group predict a witness or output, and in
//! which callback order. This is evidence of coherence, not ownership,
//! a verified mixer route, permission to mute, or a subtraction filter.
//!
//! No samples, addresses or fingerprints are persisted. The lab worker
//! emits aggregate signed fits only. Nothing here adjusts the sound.
use super::FRAME;
use std::sync::atomic::{AtomicU64, Ordering::{Acquire, Relaxed, Release}};

const WIDTH: usize = 16;
const CAP: usize = 256;
const SOURCE: usize = 516;
const WITNESS: usize = 8;
const OUTPUT: usize = 1 << 16;

// Two signed, balanced contrasts of the entire 5.33 ms frame. One is
// sensitive to a broad low band and the other to faster oscillation.
// Exact DC cancels. Neither descriptor is a sample or an audio clip.
fn fingerprint(frame: &[f32; FRAME]) -> u64 {
    let (mut slow,mut fast) = (0.0_f32,0.0_f32);
    for (j,chunk) in frame.chunks_exact(FRAME / 8).enumerate() {
        let v = chunk.iter().sum::<f32>();
        slow += if j < 4 { v } else { -v };
        fast += if j & 1 == 0 { v } else { -v };
    }
    if !(slow.is_finite() && fast.is_finite()) { return 0; }
    pack(slow / FRAME as f32, fast / FRAME as f32)
}

fn pack(a: f32,b: f32) -> u64 {
    u64::from(a.to_bits()) | (u64::from(b.to_bits()) << 32)
}

fn unpack(v: u64) -> [f64; 2] {
    [v as u32, (v>>32) as u32].map(|word| f64::from(f32::from_bits(word)))
}

// Per-slot ownership. The mixer never spins, allocates, locks, queries
// a device or waits for the observer. If it laps the reader, discard the
// entire ambiguous window. No shared references to live game memory.
struct Slot {
    state: AtomicU64, // 0 vacant, 1 writing, 2+sequence ready
    key: AtomicU64,
    bands: [AtomicU64; WIDTH],
}

static NEXT: AtomicU64 = AtomicU64::new(0);
static LOST: AtomicU64 = AtomicU64::new(0);
static SLOTS: [Slot; CAP] = [const { Slot {
    state: AtomicU64::new(0),
    key: AtomicU64::new(0),
    bands: [const { AtomicU64::new(0) }; WIDTH],
} }; CAP];

#[derive(Default)]
pub(super) struct Block {
    seq: u64,
    key: usize,
    bands: [u64; WIDTH],
}

fn key(i: usize, channels: usize, sends: u32, output: bool) -> Option<usize> {
    if i >= super::LIMIT { return None; }
    let shape = match (channels, sends, output) {
        (4,2,false) => SOURCE,
        (8,0,false) => WITNESS,
        (2..=WIDTH,_,true) => OUTPUT | ((sends.min(255) as usize) << 8) | channels,
        _ => return None,
    };
    Some(i << 17 | shape)
}

impl Block {
    pub(super) fn begin(i: usize, channels: usize, sends: u32, output: bool) -> Option<Self> {
        let key = key(i,channels,sends,output)?;
        Some(Self { seq: NEXT.fetch_add(1,Relaxed), key, ..Self::default() })
    }

    pub(super) fn add(&mut self, c: usize, frame: &[f32; FRAME]) {
        if let Some(value) = self.bands.get_mut(c) { *value = fingerprint(frame); }
    }

    pub(super) fn publish(self) {
        let slot = &SLOTS[self.seq as usize % CAP];
        if slot.state.compare_exchange(0,1,Acquire,Relaxed).is_err() {
            LOST.fetch_add(1,Relaxed);
            return;
        }
        slot.key.store(self.key as u64,Relaxed);
        for (word,value) in slot.bands.iter().zip(self.bands) { word.store(value,Relaxed); }
        slot.state.store(self.seq+2,Release);
    }

    fn shape(&self) -> usize { self.key & 0x1ffff }
    fn active(&self) -> bool { self.bands.iter().any(|v| *v & 0x7fffffff7fffffff != 0) }
}

// Centered two-input regression on the worker. A high apparent gain
// from two indistinguishable predictors is not a usable channel fit.
#[derive(Clone,Copy,Default)]
struct Moments {
    n: usize,
    sums: [f64; 3],
    products: [f64; 6],
}

#[derive(Clone,Copy,Default)]
struct Fit {
    score: f64,
    corr: [f64; 2],
    gain: [f64; 2],
}

impl Moments {
    fn add(&mut self, x: f64, y: f64, z: f64) {
        self.n += 1;
        for (v,k) in self.sums.iter_mut().zip([x,y,z]) { *v += k; }
        for (v,k) in self.products.iter_mut().zip([x*x,y*y,z*z,x*y,x*z,y*z]) { *v += k; }
    }

    fn fit(self) -> Option<Fit> {
        if self.n < 20 { return None; }
        let [a,b,c] = self.sums;
        let mut p = self.products;
        for (v,t) in p.iter_mut().zip([a*a,b*b,c*c,a*b,a*c,b*c]) { *v -= t/self.n as f64; }
        let [xx,yy,zz,xy,xz,yz] = p;
        let det = xx*yy-xy*xy;
        if xx.min(yy).min(zz) < 1e-10 || det <= 0.04*xx*yy { return None; }
        let gain = [(xz*yy-yz*xy)/det, (yz*xx-xz*xy)/det];
        let corr = [xz/(xx*zz).sqrt(), yz/(yy*zz).sqrt()];
        let score = ((xz*gain[0]+yz*gain[1])/zz).clamp(0.,1.);
        (score.is_finite() && gain.iter().chain(&corr).all(|v| v.is_finite()))
            .then_some(Fit {score,corr,gain})
    }
}

// Four adjacent reference blocks R[-1], R[0], R[+1], R[+2].
// Exactly one visit to the selected output must fall between R[0]
// and R[+1]. Positive offsets denote a reference observed LATER.
// Callback order is not a sample clock. Reject skipped/duplicate visits.
fn compare(rows: &[Block], refs: &[usize], target: usize, line: &mut String) -> usize {
    use std::fmt::Write;
    let count = target & 255;
    let mut channels = [[Moments::default();4]; WIDTH];
    let mut n = 0;
    for span in refs.windows(4) {
        let mut hits = rows[span[1]+1..span[2]].iter().filter(|v| v.key == target);
        let Some(out) = hits.next() else { continue; };
        if hits.next().is_some() { return 0; }
        n += 1;
        for (c,tests) in channels[..count].iter_mut().enumerate() {
            let z = unpack(out.bands[c]);
            for (test,&idx) in tests.iter_mut().zip(span) {
                let x = unpack(rows[idx].bands[0]);
                let y = unpack(rows[idx].bands[1]);
                for j in 0..2 { test.add(x[j],y[j],z[j]); }
            }
        }
    }
    if n < 10 || n+3 != refs.len() { return 0; }
    for (c,tests) in channels[..count].iter().enumerate() {
        let mut fits = tests.iter().enumerate().filter_map(|(j,m)| Some((j as i32-1,m.fit()?)))
            .collect::<Vec<_>>();
        if fits.len() != 4 { continue; }
        fits.sort_unstable_by(|a,b| b.1.score.total_cmp(&a.1.score));
        let (lag,best) = fits[0];
        // channel / offset / R2 / runner-up R2 / r0 / r1 / gain0 / gain1
        let _ = write!(line, "{c}/{lag}/{:.3}/{:.3}/{:.3}/{:.3}/{:.5}/{:.5},",
            best.score, fits[1].1.score, best.corr[0],best.corr[1],best.gain[0],best.gain[1]);
    }
    n
}

#[derive(Default)]
pub(super) struct Observer {
    rows: Vec<Block>,
    line: String,
}

impl Observer {
    pub(super) fn report(&mut self) {
        use std::collections::BTreeSet;
        self.rows.clear();
        for slot in &SLOTS {
            let state = slot.state.load(Acquire);
            if state < 2 { continue; }
            self.rows.push(Block {
                seq: state-2, key: slot.key.load(Relaxed) as usize,
                bands: std::array::from_fn(|c| slot.bands[c].swap(0,Relaxed)),
            });
            slot.state.store(0,Release);
        }
        let rows = &mut self.rows;
        rows.sort_unstable_by_key(|v| v.seq);
        let dropped = LOST.swap(0,Relaxed);
        if dropped != 0 || rows.windows(2).any(|w| w[1].seq != w[0].seq+1) {
            tracing::info!(dropped, "E-Moto coherence window skipped");
            return;
        }
        let refs: Vec<_> = rows.iter().enumerate().filter_map(|(j,v)|
            (v.shape() == SOURCE && v.active()).then_some(j)).collect();
        if refs.len() < 13 { return; }
        let source = rows[refs[0]].key;
        if refs.iter().any(|&j| rows[j].key != source ||
            rows[j].bands[2..4].iter().any(|&v| v & 0x7fffffff7fffffff != 0)) { return; }
        let targets: BTreeSet<_> = rows.iter().filter(|r| r.shape() != SOURCE && r.active())
            .map(|r| r.key).collect();
        let mut reported = false;
        for target in targets {
            self.line.clear();
            let intervals = compare(rows,&refs,target,&mut self.line);
            if intervals != 0 && !self.line.is_empty() {
                reported = true;
                tracing::info!(source=(source >> 17), target=(target >> 17), shape=(target & 0x1ffff),
                    intervals, fits=%self.line, "E-Moto lab coherence");
            }
        }

        if !reported {
            tracing::info!(source=(source >> 17), references=refs.len(),
                "E-Moto coherence unavailable: sparse visits or degenerate fit");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_expected_shapes_have_valid_bounds_and_dc_is_rejected() {
        assert!(key(90,4,2,false).is_some());
        assert!(key(17,8,0,false).is_some());
        assert!(key(3,16,1,true).is_some());
        for k in [key(12,8,1,false),key(99,4,0,false),key(1,17,0,true),
            key(1,1,0,true),key(super::super::LIMIT,4,2,false)] {
            assert!(k.is_none());
        }
        assert_eq!(fingerprint(&[0.25; FRAME]),0);
        assert_eq!(fingerprint(&[f32::NAN;FRAME]),0);
        let ramp = std::array::from_fn(|i| if i < FRAME/2 { 0.25 } else { -0.25 });
        assert_eq!(unpack(fingerprint(&ramp)),[0.25,0.]);
    }

    #[test]
    fn refuses_short_silent_or_collinear_signals() {
        let mut test = Moments::default();
        for j in 0..30 {
            let x = (j as f64*0.7).sin();
            test.add(x,x*0.9,x);
            assert!(test.fit().is_none());
        }
        let mut blank = Moments::default();
        for j in 0..30 { blank.add(j as f64,(j%3) as f64,0.); }
        assert!(blank.fit().is_none());
    }

    #[test]
    fn recovers_signed_gains_and_direction_even_on_channel_fifteen() {
        let source = key(91,4,2,false).unwrap();
        let target = key(6,16,1,true).unwrap();
        for lag in [-1_i32,0,1,2] {
            let mut rows = Vec::new();
            let mut refs = Vec::new();
            let pair = |j: i32| {
                let z = j as f32;
                [(z*1.71).sin(),(z*0.83).cos(),(z*1.41).cos(),(z*2.4).sin()]
            };
            for i in 0..19 {
                let [a,b,c,d] = pair(i);
                refs.push(rows.len());
                let mut src = Block { key:source, ..Default::default() };
                src.bands[0] = pack(a,b);
                src.bands[1] = pack(c,d);
                rows.push(src);
                let [a,b,c,d] = pair(i+lag);
                let mut out = Block { key:target, ..Default::default() };
                out.bands[15] = pack(0.5*a-0.25*c,0.5*b-0.25*d);
                rows.push(out);
            }
            let mut line = String::new();
            assert_eq!(compare(&rows,&refs,target,&mut line),16);
            assert!(line.starts_with(&format!("15/{lag}/1.000/")));
            assert!(line.ends_with("/0.50000/-0.25000,"));
            rows[5].key = source;
            assert_eq!(compare(&rows,&refs,target,&mut String::new()),0);
        }
    }
}
