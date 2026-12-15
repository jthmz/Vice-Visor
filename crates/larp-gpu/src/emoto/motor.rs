//! Quiet synthesized winding, belt and coast tones for the private ride trial.
//! Inspired by the original E-Moto-Sounds motor.cjs voices. The donor engine
//! remains audible. Nothing touches the game's mixer or Windows volume.

use super::{Bike, FRESH};
use std::f32::consts::TAU;
use std::sync::{OnceLock, atomic::{AtomicU64, Ordering}};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};
use windows::Win32::Media::Audio::{
    AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM, IAudioClient,
    IAudioRenderClient, IMMDeviceEnumerator, MMDeviceEnumerator, WAVEFORMATEX,
    eMultimedia, eRender,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};

type Input = (Bike, f32, bool);
const RATE: u32 = 48_000;
const RELEASE: u32 = RATE / 200; // 5 ms
const QUEUE: u32 = RATE / 40; // at most 25 ms ahead
static WORKER: OnceLock<Option<(Instant, Thread)>> = OnceLock::new();
static LATEST: AtomicU64 = AtomicU64::new(0);

// No queue to back up. One atomic slot holds elapsed milliseconds, two
// flags and the speed in cm/s. Zero is a stop, even during device setup.
pub(super) fn drive(input: Option<Input>) {
    let Some((bike, speed, burnout)) = input.filter(|&(_, speed, spin)| {
        speed.is_finite() && (0.0..=220.0).contains(&speed) && (spin || speed > 0.15)
    }) else {
        LATEST.store(0, Ordering::Relaxed);
        return;
    };
    if cfg!(test) { return; } // keep the module's unit tests off the device
    let Some((epoch, worker)) = WORKER.get_or_init(|| {
        let epoch = Instant::now();
        match thread::Builder::new().name("E-Moto audio".into()).spawn(move || run(epoch)) {
            Ok(handle) => Some((epoch, handle.thread().clone())),
            Err(e) => {
                tracing::warn!(error = %e, "E-Moto audio worker unavailable");
                None
            }
        }
    }) else { return };
    let flags = (u64::from(bike == Bike::Ultra) << 17) | (u64::from(burnout) << 16);
    let stamp = (epoch.elapsed().as_millis() as u64 + 1) << 18;
    let value = stamp | flags | (speed * 100.).round() as u64;
    if LATEST.swap(value, Ordering::Relaxed) == 0 {
        worker.unpark();
    }
}

// Return the input and remaining audible frames. Account for queued audio
// and finish the release before the telemetry expires, even if it freezes.
fn current(epoch: Instant) -> Option<(Input, u32)> {
    let value = LATEST.load(Ordering::Relaxed);
    if value == 0 { return None; }
    let age = (epoch.elapsed().as_millis() as u64 + 1).saturating_sub(value >> 18);
    let remaining = FRESH.as_millis().saturating_sub(age as u128) as u32 * (RATE / 1000);
    if remaining == 0 {
        // A concurrent fresh command must never be cleared by this timeout.
        let _ = LATEST.compare_exchange(value, 0, Ordering::Relaxed, Ordering::Relaxed);
        return None;
    }
    let bike = if value & (1 << 17) != 0 { Bike::Ultra } else { Bike::Light };
    Some(((bike, (value & 0xffff) as f32 * 0.01, value & (1 << 16) != 0), remaining))
}

fn run(epoch: Instant) {
    loop {
        while LATEST.load(Ordering::Relaxed) == 0 { thread::park(); }
        if current(epoch).is_none() { continue; }
        // SAFETY: all COM operations and drops stay on this private worker.
        let result = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok().and_then(|_| {
            let result = play(epoch);
            // SAFETY: play has released every COM interface, including on error.
            unsafe { CoUninitialize() };
            result
        });
        if let Err(error) = result {
            tracing::warn!(%error, "E-Moto sound unavailable on default playback device");
            thread::sleep(Duration::from_secs(3));
        }
    }
}

fn play(epoch: Instant) -> windows::core::Result<()> {
    let format = WAVEFORMATEX {
        wFormatTag: 3, // WAVE_FORMAT_IEEE_FLOAT
        nChannels: 2, nSamplesPerSec: RATE, nAvgBytesPerSec: RATE * 8,
        nBlockAlign: 8, wBitsPerSample: 32, cbSize: 0,
    };
    let mut voice = Voice::default();
    let mut frames = [[0f32; 2]; QUEUE as usize];
    // SAFETY: COM is initialized on this thread. WASAPI converts our exact
    // 8-byte frame format in shared mode, or Initialize fails before writing.
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = devices.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
        let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
        client.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
                          300_000, 0, &format, None)?;
        let capacity = client.GetBufferSize()?.min(QUEUE);
        let render: IAudioRenderClient = client.GetService()?;
        let mut playing = false;
        loop {
            let queued = client.GetCurrentPadding()?;
            let input = current(epoch);
            if input.is_none() && voice.gain == 0. {
                if playing {
                    // Let the tail drain before releasing this stream.
                    thread::sleep(Duration::from_secs_f32(queued.min(QUEUE) as f32 / RATE as f32));
                    client.Stop()?;
                }
                return Ok(());
            }
            let count = capacity.saturating_sub(queued);
            if count > 0 {
                // Read the current drive mode once per audio buffer. The
                // sampler works with the overlay closed and expires on its
                // own, so changing the tune never needs an audio restart.
                voice.cvt_ratio = crate::overlay::perf::bike_cvt_ratio();
                voice.cvt = voice.cvt_ratio.is_some() || crate::overlay::perf::bike_cvt_enabled();
                for (i, out) in frames[..count as usize].iter_mut().enumerate() {
                    let note = input.filter(|&(_, left)| queued + i as u32 + RELEASE < left);
                    *out = voice.tick(note.map(|(note, _)| note));
                }
                // GetBuffer grants exactly count writable stereo frames.
                // Copy as bytes with no assumption about endpoint alignment.
                let dst = render.GetBuffer(count)?;
                if dst.is_null() {
                    return Err(windows::core::Error::from_hresult(windows::Win32::Foundation::E_POINTER));
                }
                std::ptr::copy_nonoverlapping(frames.as_ptr().cast::<u8>(), dst, count as usize * 8);
                render.ReleaseBuffer(count, 0)?;
                if !playing {
                    client.Start()?;
                    playing = true;
                }
            }
            thread::sleep(Duration::from_millis(4));
        }
    }
}

#[derive(Default)]
struct Voice {
    shaft: f32, electric: f32, belt: f32,
    cvt: bool, cvt_ratio: Option<f32>, wheel_hz: f32,
    hz: f32, cruise: f32, load: f32, deep: f32, gain: f32,
    noise: u32, fast: f32, slow: f32,
}

impl Voice {
    fn tick(&mut self, input: Option<Input>) -> [f32; 2] {
        if let Some((bike, speed, burnout)) = input {
            // Estimated rotor turns per metre. Use a soft knee above normal
            // road speeds so a fast tune doesn't hit an audible pitch wall.
            let (ratio, depth) = match bike {
                Bike::Light => (3.84, 0.),
                Bike::Ultra => (3.96, 1.),
            };
            let turns = (speed * ratio).max(if burnout { 72. } else { 0. });
            let excess = (turns - 95.).max(0.);
            let wheel = turns.min(95.) + 60. * excess / (60. + excess);
            // Follow the plugin's actual virtual reduction during pull.
            // While coasting, follow its nominal curve so releasing the
            // throttle won't suddenly pitch the rotor up. The belt still
            // follows road speed while the winding settles near 6,500 rpm.
            let target = if self.cvt && !burnout {
                let rotor = match self.cvt_ratio {
                    Some(ratio) => speed * 0.5 * ratio,
                    None => (speed * 5.).min(6500. / 60.).max(speed * 2.25),
                };
                let over = (rotor - 125.).max(0.);
                rotor.min(125.) + 30. * over / (30. + over)
            } else {
                wheel
            };
            // Start on pitch if sound is enabled mid-ride. A rolling
            // average of the smoothed rotor speed estimates torque without
            // taking a noisy derivative of the game's uneven speed samples.
            if self.gain == 0. {
                self.hz = if burnout { 0. } else { target };
                self.wheel_hz = if burnout { 0. } else { wheel };
                self.cruise = self.wheel_hz;
                self.deep = depth;
            }
            self.hz += 0.00055 * (target - self.hz);
            self.wheel_hz += 0.00055 * (wheel - self.wheel_hz);
            // About 89 ms of lag at 48 kHz. Retain short changes in load,
            // but settle promptly after braking into a steady cruise.
            self.cruise += 0.000235 * (self.wheel_hz - self.cruise);
            let delta = self.wheel_hz - self.cruise;
            let load = if burnout { 1. } else { delta / (1.15 + delta.abs()) };
            self.load += 0.00045 * (load - self.load);
            self.deep += 0.002 * (depth - self.deep);
            self.gain = (self.gain + 1. / 480.).min(1.);
        } else {
            self.gain = (self.gain - 1. / RELEASE as f32).max(0.);
            if self.gain == 0. {
                *self = Self::default();
                return [0.; 2];
            }
        }
        let step = TAU * self.hz / RATE as f32;
        self.shaft = (self.shaft + step) % TAU;
        self.electric = (self.electric + (4. - self.deep) * step) % TAU;
        let belt_step = TAU * self.wheel_hz / RATE as f32;
        self.belt = (self.belt + (21. + 2. * self.deep) * belt_step) % TAU;
        let rotor = self.shaft.sin();
        let drive = self.load.max(0.);
        let coast = (-self.load).max(0.);
        // A little filtered tooth chatter breaks up the pure sine tones.
        // Both one-poles follow the same noise, so their difference rejects
        // DC. The seed and filter state are local to this voice.
        self.noise = self.noise.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = self.noise as i32 as f32 / 2_147_483_648.;
        self.fast += 0.29 * (noise - self.fast);
        self.slow += 0.045 * (noise - self.slow);
        let grit = self.fast - self.slow;
        let e = self.electric + (0.055 + 0.055 * drive) * rotor;
        let low = (0.08 + 0.15 * self.deep) * rotor + 0.30 * e.sin();
        let winding = low + (0.13 + 0.08 * drive) * (2. * e).sin()
            + (0.03 + 0.14 * coast) * (3. * e - 0.5 * rotor).sin();
        // The smaller motor sings higher under load. Ease the treble at
        // high rpm and let the lower winding orders carry a long cruise.
        let treble = (1. - 0.004 * self.hz) * (1. - 0.23 * self.deep);
        let whine = (0.032 + 0.15 * drive) * (6. * e + 0.47 * rotor).sin();
        let teeth = (self.belt + 0.65 * rotor + 0.21 * grit).sin();
        let belt = (0.042 + 0.045 * drive) * teeth + (0.055 + 0.045 * drive) * grit;
        let dry = (0.43 + 0.41 * self.load.abs()) * winding + treble * (whine + belt);
        let side = 0.018 * treble * ((self.belt - self.shaft).sin() + grit);
        let amp = 0.095 * self.gain * (self.hz / 16.).min(1.);
        [amp * (dry + side), amp * (dry - side)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reported_reduction_drives_winding_without_changing_the_belt() {
        let mut voice = Voice { cvt: true, cvt_ratio: Some(6.0), ..Default::default() };
        voice.tick(Some((Bike::Light, 30., false)));
        assert_eq!(voice.hz, 90.);
        let belt = voice.wheel_hz;
        voice.cvt_ratio = Some(7.2);
        for _ in 0..24000 { voice.tick(Some((Bike::Light, 30., false))); }
        assert!((voice.hz - 108.).abs() < 0.1);
        assert_eq!(voice.wheel_hz, belt);
        assert_eq!(voice.load, 0.);
    }

    #[test]
    fn cvt_winding_holds_the_band_while_belt_and_load_still_follow_speed() {
        for bike in [Bike::Light, Bike::Ultra] {
            let mut voice = Voice { cvt: true, ..Default::default() };
            let mut last = [0.; 2];
            let mut ride = |from: f32, to: f32, cvt: bool| {
                voice.cvt = cvt;
                for i in 0..24000 {
                    let speed = from + (to - from) * (i / 1600) as f32 / 14.;
                    let frame = voice.tick(Some((bike, speed, false)));
                    for c in 0..2 {
                        assert!(frame[c].abs() < 0.12 && (frame[c] - last[c]).abs() < 0.03);
                    }
                    last = frame;
                }
                (voice.hz, voice.wheel_hz, voice.load)
            };
            let (band, slow, _) = ride(24., 24., true);
            let (steady, fast, drive) = ride(24., 46., true);
            assert!((band * 60. - 6500.).abs() < 2. && (band - steady).abs() < 0.1);
            assert!(fast > slow + 20. && drive > 0.4);
            let (tall, _, _) = ride(46., 54., true);
            assert!(tall > steady + 10.);
            assert!(ride(54., 24., true).2 < -0.4);
            let (stock, wheel, load) = ride(24., 24., false);
            assert!((stock - wheel).abs() < 0.1 && load.abs() < 0.2,
                "stock {stock}, wheel {wheel}, residual load {load}");
            for _ in 0..=RELEASE { voice.tick(None); }
            assert_eq!(voice.tick(None), [0.; 2]);
        }
    }

    #[test]
    fn torque_follows_acceleration_cruise_and_regen_without_a_startup_sweep() {
        for bike in [Bike::Light, Bike::Ultra] {
            let mut voice = Voice::default();
            voice.tick(Some((bike, 16., false)));
            assert!(voice.hz > 60. && voice.load == 0.);
            let mut ride = |from: f32, to: f32| {
                for i in 0..24000 {
                    let speed = from + (to - from) * (i as f32 / 24000.);
                    let out = voice.tick(Some((bike, speed, false)));
                    assert!(out.iter().all(|v| v.is_finite() && v.abs() < 0.12));
                }
                (voice.load, voice.hz)
            };
            assert!(ride(16., 24.).0 > 0.5);
            assert!(ride(24., 24.).0.abs() < 0.16);
            assert!(ride(24., 12.).0 < -0.5);
            let (_, fast) = ride(12., 40.);
            let (_, faster) = ride(40., 60.);
            assert!(faster > fast && faster < 155.);
        }
    }

    #[test]
    fn both_voices_are_quiet_stereo_and_release_to_exact_silence() {
        let mut previous = None;
        for bike in [Bike::Light, Bike::Ultra] {
            let mut voice = Voice::default();
            assert_eq!(voice.tick(None), [0.; 2]);
            let mut signal = Vec::new();
            for (speed, spin) in [(0., true), (18., false), (220., false), (1., false)] {
                for _ in 0..4800 {
                    let frame = voice.tick(Some((bike, speed, spin)));
                    assert!(frame.iter().all(|x| x.is_finite() && x.abs() < 0.12));
                    signal.push(frame);
                }
            }
            assert!(signal[..4800].iter().any(|f| f[0].abs() > 0.01 && f[0] != f[1]));
            if let Some(light) = previous { assert!(signal != light); }
            previous = Some(signal);
            for _ in 0..=RELEASE { voice.tick(None); }
            assert_eq!(voice.tick(None), [0.; 2]);
            assert_eq!(voice.gain, 0.);
        }
    }

    #[test]
    fn stopping_fades_both_channels_without_resetting_the_wave_early() {
        let mut voice = Voice::default();
        for _ in 0..2400 {
            assert_eq!(voice.tick(Some((Bike::Light, 0., false))), [0.; 2]);
        }
        for _ in 0..2400 {
            let _ = voice.tick(Some((Bike::Light, 28., false)));
        }
        let phase = voice.shaft;
        let _ = voice.tick(None);
        assert!(voice.gain > 0.99 && voice.gain < 1. && voice.shaft != phase);
        for _ in 0..RELEASE { let _ = voice.tick(None); }
        assert_eq!(voice.tick(None), [0.; 2]);
    }
}
