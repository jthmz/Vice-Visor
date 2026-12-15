//! Opt-in local mix diagnostics. The mixer never allocates, logs, waits
//! or transfers samples. One worker reduces scalar energy into 100 ms bins.
use super::{FRAME, LIMIT};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::time::Duration;

static ENABLED: AtomicBool = AtomicBool::new(false);
static LEVEL: [AtomicU32; LIMIT] = [const { AtomicU32::new(0) }; LIMIT];
static INFO: [AtomicU32; LIMIT] = [const { AtomicU32::new(0) }; LIMIT];

pub(super) fn enabled() -> bool { ENABLED.load(Relaxed) }

pub(super) fn energy(frame: &[f32; FRAME]) -> f32 {
    // Coarse mean square, sufficient to distinguish idle from a rev.
    let sum = frame.iter().step_by(8).map(|x| x * x).sum::<f32>();
    if !sum.is_finite() { return 0.; }
    sum / (FRAME / 8) as f32
}

pub(super) fn record(i: usize, energy: f32, channels: usize, sends: u32, output: bool) {
    if energy <= 1e-10 { return; }
    let shape = channels as u32 | (sends.min(255) << 8) | ((output as u32) << 16);
    INFO[i].store(shape, Relaxed);
    LEVEL[i].fetch_max(energy.to_bits(), Relaxed);
}

pub(crate) fn start_test_meters() {
    if !["VICE_VISOR_BIKE_LAB", "VICE_VISOR_RIDE_REPLAY", "VICE_VISOR_BIKE_METERS"]
        .iter().all(|key| std::env::var(key).as_deref() == Ok("1"))
        || ENABLED.swap(true, Relaxed)
    { return; }
    if std::thread::Builder::new().name("Bike lab levels".into()).spawn(|| {
        use std::fmt::Write;
        let mut line = String::with_capacity(2048);
        while ENABLED.load(Relaxed) {
            std::thread::sleep(Duration::from_millis(100));
            line.clear();
            for (i, level) in LEVEL.iter().enumerate() {
                let x = f32::from_bits(level.swap(0, Relaxed));
                if x <= 1e-10 { continue; }
                let shape = INFO[i].load(Relaxed);
                let _ = write!(line, "{i}/{shape}/{:.1},", 10. * x.log10());
            }
            if !line.is_empty() {
                tracing::info!(levels=%line, "E-Moto lab meter");
            }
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
}
