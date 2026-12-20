//! Opt-in local mix diagnostics. The mixer never allocates, logs, waits
//! or transfers samples. One worker reduces scalar energy into 100 ms bins.
use super::{FRAME, LIMIT};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::time::Duration;

static ENABLED: AtomicBool = AtomicBool::new(false);
static LEVEL: [AtomicU32; LIMIT] = [const { AtomicU32::new(0) }; LIMIT];
static INFO: [AtomicU32; LIMIT] = [const { AtomicU32::new(0) }; LIMIT];

// A group index can be reused for a completely different sound. Keep
// these diagnostic shapes separate, even across a 100 ms bin boundary.
static PAIR: [[AtomicU64; 4]; LIMIT] = [const { [const { AtomicU64::new(0) }; 4] }; LIMIT];
static FIELD: [AtomicU64; 8] = [const { AtomicU64::new(0) }; 8];

pub(super) fn enabled() -> bool { ENABLED.load(Relaxed) }

fn energy(frame: &[f32; FRAME]) -> f32 {
    // Coarse mean square, sufficient to distinguish idle from a rev.
    let sum = frame.iter().step_by(8).map(|x| x * x).sum::<f32>();
    if !sum.is_finite() { return 0.; }
    sum / (FRAME / 8) as f32
}

// Called only in the triple-gated meter path. Never inspect a final
// output for tone or infer mixer routing from a coincident level.
fn slots(i: usize, channels: usize, sends: u32, output: bool) -> &'static [AtomicU64] {
    match (i, channels, sends, output) {
        (_, 4, 2, false) if i < LIMIT => &PAIR[i],
        (12, 8, 0, false) => &FIELD,
        _ => &[],
    }
}

pub(super) fn channel(i: usize, channels: usize, sends: u32, output: bool,
    c: usize, frame: &[f32; FRAME]) -> f32 {
    if let Some(slot) = slots(i, channels, sends, output).get(c) {
        observe(slot, frame);
    }
    energy(frame)
}

// Power remaining after averaging adjacent samples. Differences at
// successive scales form four broad, non-negative Haar energy bands.
fn power(samples: &[f32; FRAME / 4], scale: usize) -> f32 {
    samples.chunks_exact(scale).map(|chunk| {
        let sum = chunk.iter().sum::<f32>();
        sum * sum
    }).sum::<f32>() / (samples.len() * scale) as f32
}

// Search for a repeated pattern inside this 5.33 ms block, without
// keeping any PCM across calls. A decimated sample is 4/48000 s. Lags
// 3..32 cover 4000..375 Hz. Reject a descending low-frequency shoulder
// and prefer earlier peaks over near-identical harmonic repeats.
fn period(samples: &[f32; FRAME / 4]) -> (u32, f32) {
    let correlation = |lag: usize| {
        let (mut product, mut norm) = (0.0_f32, 0.0_f32);
        for (&x, &y) in samples.iter().zip(&samples[lag..]) {
            product += x*y;
            norm += x*x + y*y;
        }
        2.*product / norm.max(1e-12)
    };
    let mut best = (0, 0.0);
    let (mut left, mut middle) = (correlation(2), correlation(3));
    if left > 0.90 && left > middle && left > correlation(1) { return best; }
    for lag in 3..=32 {
        let right = correlation(lag + 1);
        if middle > left && middle >= right && middle > 0.25 && middle > best.1 + 0.02 {
            best = (lag as u32, middle.min(1.));
        }
        (left, middle) = (middle, right);
    }
    best
}

fn observe(slot: &AtomicU64, frame: &[f32; FRAME]) {
    let dc = frame.iter().sum::<f32>() / FRAME as f32;
    let mut samples = [0.; FRAME / 4];
    let mut total = 0.;
    for (mean, chunk) in samples.iter_mut().zip(frame.chunks_exact(4)) {
        for x in chunk {
            let value = x - dc;
            total += value*value;
            *mean += value*0.25;
        }
    }
    total /= FRAME as f32;
    if !total.is_finite() || total <= 1e-10 { return; }
    let previous = slot.load(Relaxed);
    if total.to_bits() <= (previous >> 32) as u32 { return; }
    // Quantize cumulative fractions in percent. Differences on the
    // worker yield four bands summing to 100%, avoiding rounding drift.
    let fraction = |scale| (100. * (power(&samples, scale) / total).clamp(0.,1.) + 0.5) as u32;
    let (a,b,c) = (fraction(16),fraction(4),fraction(1));
    let (lag, quality) = if c >= 5 { period(&samples) } else { (0,0.) };
    let confidence = (quality * 31. + 0.5) as u32;
    let summary = a | b << 7 | c << 14 | lag << 21 | confidence << 27;
    let word = u64::from(total.to_bits()) << 32 | u64::from(summary);
    // Publish one complete scalar or drop it on a concurrent drain.
    // No retry, lock, allocation or sample transfer on the mixer.
    let _ = slot.compare_exchange(previous, word, Relaxed, Relaxed);
}

fn drain(line: &mut String, i: usize, shape: usize, channels: &[AtomicU64]) {
    use std::fmt::Write;
    for (c, slot) in channels.iter().enumerate() {
        if slot.load(Relaxed) == 0 { continue; }
        let word = slot.swap(0, Relaxed);
        let db = 10. * f32::from_bits((word >> 32) as u32).log10();
        let s = word as u32;
        let low = s & 127;
        let mid = (s >> 7 & 127).max(low);
        let high = (s >> 14 & 127).max(mid);
        let lag = s >> 21 & 63;
        let quality = ((s >> 27)*100 + 15)/31;
        // i/shape/channel/AC-dB/four band percentages/lag/quality%.
        // The strongest AC block is selected independently per channel.
        let _ = write!(line, "{i}/{shape}/{c}/{db:.1}/{low}/{}/{}/{}/{lag}/{quality},",
            mid-low, high-mid, 100-high);
    }
}

pub(super) fn record(i: usize, energy: f32, channels: usize, sends: u32, output: bool) {
    if energy <= 1e-10 { return; }
    let shape = channels as u32 | (sends.min(255) << 8) | ((output as u32) << 16);
    INFO[i].store(shape, Relaxed);
    LEVEL[i].fetch_max(energy.to_bits(), Relaxed);
}

pub(crate) fn start_test_meters() {
    super::trial::configure();
    if !["VICE_VISOR_BIKE_LAB", "VICE_VISOR_RIDE_REPLAY", "VICE_VISOR_BIKE_METERS"]
        .iter().all(|key| std::env::var(key).as_deref() == Ok("1"))
        || ENABLED.swap(true, Relaxed)
    { return; }
    if std::thread::Builder::new().name("Bike lab levels".into()).spawn(|| {
        use std::fmt::Write;
        let mut line = String::with_capacity(2048);
        let mut tones = String::with_capacity(768);
        let mut experiment = super::trial::Experiment::default();
        let mut observer = super::trial::requested().then(super::correlation::Observer::default);
        while ENABLED.load(Relaxed) {
            std::thread::sleep(Duration::from_millis(100));
            line.clear();
            tones.clear();
            let mut observed = super::trial::Bin::default();
            drain(&mut tones, 12, 8, &FIELD);
            for (i, level) in LEVEL.iter().enumerate() {
                drain(&mut tones, i, 516, &PAIR[i]);
                let x = f32::from_bits(level.swap(0, Relaxed));
                if x <= 1e-10 { continue; }
                let shape = INFO[i].load(Relaxed);
                observed.see(i, shape, x);
                let _ = write!(line, "{i}/{shape}/{:.1},", 10. * x.log10());
            }
            experiment.update(observed);
            if !line.is_empty() {
                tracing::info!(levels=%line, "E-Moto lab meter");
            }
            if !tones.is_empty() {
                tracing::info!(tones=%tones, "E-Moto lab tone");
            }
            let starter = super::street::take_start_blocks();
            if starter > 0 {
                tracing::info!(blocks=starter, witness="12/8 channels 4+5", target_db=super::street::START_DB,
                    "E-Moto Street starter attenuation");
            }
            if let Some(probe) = &mut observer { probe.report(); }
        }
    }).is_err() { ENABLED.store(false, Relaxed); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_levels_ignore_invalid_pcm_and_keep_silence_zero() {
        assert_eq!(energy(&[0.; FRAME]), 0.);
        assert_eq!(energy(&[f32::NAN; FRAME]), 0.);
        assert_eq!(energy(&[0.5; FRAME]), 0.25);
    }

    #[test]
    fn tone_probe_is_limited_to_two_non_output_shapes() {
        for i in [0,12,72,73,LIMIT-1] {
            assert_eq!(slots(i,4,2,false).len(), 4);
            assert!(slots(i,4,0,false).is_empty());
            assert!(slots(i,4,2,true).is_empty());
        }
        assert_eq!(slots(12,8,0,false).len(), 8);
        assert!(slots(13,8,0,false).is_empty());
        assert!(slots(12,8,1,false).is_empty());
        assert!(slots(12,8,0,true).is_empty());
        assert!(slots(LIMIT,4,2,false).is_empty());
    }

    #[test]
    fn strongest_ac_block_preserves_its_bands_and_period_as_one_scalar() {
        let slot = AtomicU64::new(0);
        observe(&slot, &[0.; FRAME]);
        observe(&slot, &[0.5; FRAME]);
        observe(&slot, &[f32::NAN; FRAME]);
        assert_eq!(slot.load(Relaxed), 0);
        for (period, expected) in [
            (128,"100/0/0/0/32/100"), (32,"0/100/0/0/8/100"),
            (8,"0/0/100/0/0/0"), (2,"0/0/0/100/0/0"),
        ] {
            let block = std::array::from_fn(|i| if i % period < period/2 { 0.75 } else { -0.25 });
            observe(&slot, &block);
            observe(&slot, &std::array::from_fn(|i| if i%2 == 0 { 0.125 } else { -0.125 }));
            let mut line = String::new();
            drain(&mut line, 73, 516, std::slice::from_ref(&slot));
            assert_eq!(line, format!("73/516/0/-6.0/{expected},"));
            assert_eq!(slot.load(Relaxed), 0);
        }
    }
}
