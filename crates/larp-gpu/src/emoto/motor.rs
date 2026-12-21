//! Optional winding, belt and coast tones for the private ride trial.
//! Inspired by the original E-Moto-Sounds motor.cjs voices. Only Solo
//! requests a pause of the native game mix. Windows volume is untouched.

use super::{Bike, FRESH, MotorMix, StreetFilter};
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
// A confirmed mount request lets the worker open the endpoint while
// the rider climbs on. This deadline never counts as a sound command.
static PREPARE_UNTIL: AtomicU64 = AtomicU64::new(0);
const MOUNT_MS: u64 = 3500;
const ULTRA: u64 = 1 << 17;
const SOLO: u64 = 1 << 19;
const VOLTA: u64 = 1 << 20;
const STREET: u64 = 1 << 21;
const EMBER: u64 = 1 << 22;
const ARCTIC: u64 = 1 << 23;
const STAMP: u32 = 24;
static RIDE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
static FILTERED: AtomicU64 = AtomicU64::new(0);
static BLOCKS: AtomicU64 = AtomicU64::new(0);
// A fresh rider sample alone is insufficient. The independent electric
// output must also be successfully accepting buffers, even at a standstill.
static SUBMITTED: AtomicU64 = AtomicU64::new(0);

fn stream_alive(command: u64, submitted: u64, now: u64) -> bool {
    let stamp = command >> STAMP;
    stamp != 0 && submitted != 0
        && now.saturating_sub(stamp) < FRESH.as_millis() as u64
        && now.saturating_sub(submitted) < 80
}

fn live_solo(command: u64, submitted: u64, now: u64) -> bool {
    command & (STREET | SOLO) == SOLO && stream_alive(command, submitted, now)
}

fn live_street(command: u64, submitted: u64, now: u64) -> bool {
    // Light Bee uses the zero ID. Each other bike sets exactly one identity bit.
    command & (STREET | SOLO) == STREET
        && (command & (ULTRA | VOLTA | EMBER | ARCTIC)).count_ones() <= 1
        && stream_alive(command, submitted, now)
}

pub(super) fn street_ride() -> Option<u32> {
    let command = LATEST.load(Ordering::Acquire);
    if command & STREET == 0 { return None; }
    let (epoch, _) = WORKER.get()?.as_ref()?;
    let now = epoch.elapsed().as_millis() as u64 + 1;
    live_street(command, SUBMITTED.load(Ordering::Acquire), now)
        .then(|| RIDE.load(Ordering::Acquire))
}

// Check identity without taking LIVE on the mixer thread. Light has no
// model bit and Ultra has its own. A shared donor is never a match.
fn bee_note(command: u64) -> bool {
    command & (STREET | SOLO | VOLTA | EMBER | ARCTIC) == STREET
}

// Solo auditions exactly the Bee voice heard in Street. Only the Street
// command above can request filtering of the game's audio.
fn bee_voice(command: u64) -> bool {
    let mode = command & (STREET | SOLO | VOLTA | EMBER | ARCTIC);
    mode == STREET || mode == SOLO
}

pub(super) fn street_bee(ride: u32) -> bool {
    bee_note(LATEST.load(Ordering::Acquire)) && street_ride() == Some(ride)
}

// Keep ride, phase and time together. An old audio callback finishing
// after a dismount must never light up the next bike's filter badge.
const TIME_MASK: u64 = (1 << 31) - 1;
fn filtered_mark(ride: u32, starter: bool, now: u64) -> u64 {
    (u64::from(ride) << 32) | ((now & TIME_MASK) << 1) | u64::from(starter)
}

fn filter_phase(ride: u32, mark: u64, now: u64) -> StreetFilter {
    let age = now.wrapping_sub((mark >> 1) & TIME_MASK) & TIME_MASK;
    if mark == 0 || (mark >> 32) as u32 != ride || age >= 80 {
        StreetFilter::Listening
    } else if mark & 1 == 1 {
        StreetFilter::Starter
    } else {
        StreetFilter::Running
    }
}

pub(super) fn record_street_block(ride: u32, starter: bool) {
    if let Some(Some((epoch, _))) = WORKER.get() {
        let now = epoch.elapsed().as_millis() as u64 + 1;
        FILTERED.store(filtered_mark(ride, starter, now), Ordering::Release);
        BLOCKS.fetch_add(1, Ordering::Relaxed);
    }
}

pub(super) fn street_blocks() -> u64 { BLOCKS.load(Ordering::Relaxed) }

pub(super) fn street_filter() -> StreetFilter {
    let Some(ride) = street_ride() else { return StreetFilter::Listening };
    let last = FILTERED.load(Ordering::Acquire);
    let Some(Some((epoch, _))) = WORKER.get() else { return StreetFilter::Listening };
    filter_phase(ride, last, epoch.elapsed().as_millis() as u64 + 1)
}

pub(super) fn solo_active() -> bool {
    let command = LATEST.load(Ordering::Acquire);
    if command & SOLO == 0 { return false; }
    let Some(Some((epoch, _))) = WORKER.get() else { return false };
    live_solo(command, SUBMITTED.load(Ordering::Acquire), epoch.elapsed().as_millis() as u64 + 1)
}

fn retire(command: u64) {
    if command & STREET != 0 {
        RIDE.fetch_add(1, Ordering::Release);
        FILTERED.store(0, Ordering::Release);
    }
}

pub(super) fn stop() {
    retire(LATEST.swap(0, Ordering::AcqRel));
}

// Publish the mix with the note. A new ride cannot inherit a louder
// setting from a second, independently updated control channel.
fn note_bits((bike, speed, spin): Input, mix: MotorMix) -> Option<u64> {
    if mix == MotorMix::Off || !(0.0..=220.0).contains(&speed)
        || (!matches!(mix, MotorMix::Street | MotorMix::Solo) && !spin && speed <= 0.15) {
        return None;
    }
    Some((if mix == MotorMix::Solo { SOLO } else { 0 })
        | (if mix == MotorMix::Street { STREET } else { 0 })
        | (u64::from(matches!(mix, MotorMix::Strong | MotorMix::Street | MotorMix::Solo)) << 18)
        | (u64::from(bike == Bike::Volta) * VOLTA)
        | (u64::from(bike == Bike::Ember) * EMBER)
        | (u64::from(bike == Bike::Arctic) * ARCTIC)
        | (u64::from(bike == Bike::Ultra) * ULTRA) | (u64::from(spin) << 16)
        | (speed * 100.).round() as u64)
}

fn worker() -> Option<&'static (Instant, Thread)> {
    if cfg!(test) { return None; } // keep the module's unit tests off the device
    WORKER.get_or_init(|| {
        let epoch = Instant::now();
        match thread::Builder::new().name("E-Moto audio".into()).spawn(move || run(epoch)) {
            Ok(handle) => Some((epoch, handle.thread().clone())),
            Err(e) => {
                tracing::warn!(error = %e, "E-Moto audio worker unavailable");
                None
            }
        }
    }).as_ref()
}

pub(super) fn prepare_street() {
    let Some((epoch, worker)) = worker() else { return };
    PREPARE_UNTIL.store(epoch.elapsed().as_millis() as u64 + MOUNT_MS, Ordering::Release);
    worker.unpark();
}

fn preparing(epoch: Instant) -> bool {
    let deadline = PREPARE_UNTIL.load(Ordering::Acquire);
    deadline != 0 && (epoch.elapsed().as_millis() as u64) < deadline
}

pub(super) fn drive(input: Input, mix: MotorMix) {
    let Some(bits) = note_bits(input, mix) else { return stop() };
    let Some((epoch, worker)) = worker() else { return };
    let value = ((epoch.elapsed().as_millis() as u64 + 1) << STAMP) | bits;
    if LATEST.swap(value, Ordering::Release) == 0 {
        PREPARE_UNTIL.store(0, Ordering::Release);
        worker.unpark();
    }
}

// Return the input and remaining audible frames. Account for queued audio
// and finish the release before the telemetry expires, even if it freezes.
fn unpack(value: u64, ms: u64) -> Option<(Input, bool, u32)> {
    if value == 0 { return None; }
    let age = (ms + 1).saturating_sub(value >> STAMP);
    let remaining = FRESH.as_millis().saturating_sub(age as u128) as u32 * (RATE / 1000);
    let bike = if value & ARCTIC != 0 { Bike::Arctic }
        else if value & EMBER != 0 { Bike::Ember }
        else if value & VOLTA != 0 { Bike::Volta }
        else if value & ULTRA != 0 { Bike::Ultra } else { Bike::Light };
    let input = (bike, (value & 0xffff) as f32 * 0.01, value & (1 << 16) != 0);
    (remaining > 0).then_some((input, value & (1 << 18) != 0, remaining))
}

#[derive(Clone, Copy)]
struct Note {
    input: Input,
    strong: bool,
    remaining: u32,
    bee_voice: bool,
}

fn current(epoch: Instant) -> Option<Note> {
    let value = LATEST.load(Ordering::Relaxed);
    let note = unpack(value, epoch.elapsed().as_millis() as u64);
    if value != 0 && note.is_none() {
        // A concurrent fresh command must never be cleared by this timeout.
        if LATEST.compare_exchange(value, 0, Ordering::AcqRel, Ordering::Relaxed).is_ok() {
            retire(value);
        }
    }
    note.map(|(input, strong, remaining)| Note { input, strong, remaining, bee_voice: bee_voice(value) })
}

fn run(epoch: Instant) {
    loop {
        while LATEST.load(Ordering::Acquire) == 0 && !preparing(epoch) { thread::park(); }
        if current(epoch).is_none() && !preparing(epoch) { continue; }
        // SAFETY: all COM operations and drops stay on this private worker.
        let result = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok().and_then(|_| {
            let result = play(epoch);
            // SAFETY: play has released every COM interface, including on error.
            unsafe { CoUninitialize() };
            result
        });
        SUBMITTED.store(0, Ordering::Release);
        if let Err(error) = result {
            tracing::warn!(%error, "E-Moto sound unavailable on default playback device");
            thread::sleep(Duration::from_secs(3));
        }
    }
}

// A frame of missing render confirmation or a slow roll can briefly silence
// the motor. Keep the shared endpoint open, never the last audible note.
#[derive(Debug, Default)]
struct StreamIdle(Option<Instant>);

impl StreamIdle {
    fn expired(&mut self, now: Instant, silent: bool) -> bool {
        if !silent {
            self.0 = None;
            return false;
        }
        now.saturating_duration_since(*self.0.get_or_insert(now)) >= Duration::from_millis(320)
    }
}

// Summarize only the synthesized samples successfully submitted to WASAPI.
// These numbers do not describe the endpoint volume or other game sounds.
#[derive(Debug, Default)]
struct StreamMeter {
    frames: u64,
    strong_frames: u64,
    peak: f32,
    energy: f64,
}

impl StreamMeter {
    fn record(&mut self, frames: &[[f32; 2]], strong: bool) {
        self.frames += frames.len() as u64;
        if strong { self.strong_frames += frames.len() as u64; }
        for [l, r] in frames.iter().copied() {
            self.peak = self.peak.max(l.abs()).max(r.abs());
            self.energy += f64::from(l * l + r * r);
        }
    }

    fn rms(&self) -> f64 {
        (self.energy / (2. * self.frames.max(1) as f64)).sqrt()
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
        let mut meter = StreamMeter::default();
        let mut idle = StreamIdle::default();
        loop {
            let input = current(epoch);
            let silent = input.is_none() && voice.gain == 0.;
            if silent && !playing {
                // No buffer, Start, SUBMITTED heartbeat or filtering until
                // the renderer has confirmed the exact mounted replacement.
                if !preparing(epoch) { return Ok(()); }
                thread::park_timeout(Duration::from_millis(50));
                continue;
            }
            let queued = client.GetCurrentPadding()?;
            if idle.expired(Instant::now(), silent) {
                if playing {
                    // Let the tail drain before releasing this stream.
                    thread::sleep(Duration::from_secs_f32(queued.min(QUEUE) as f32 / RATE as f32));
                    client.Stop()?;
                    tracing::info!(frames=meter.frames, strong_frames=meter.strong_frames,
                        peak=meter.peak, rms=meter.rms(), "E-Moto motor stream submitted");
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
                if let Some(note) = input {
                    voice.strong = note.strong;
                    voice.bee.enabled = note.bee_voice;
                }
                let strong = voice.strong;
                if silent {
                    frames[..count as usize].fill([0.; 2]);
                } else {
                    for (i, out) in frames[..count as usize].iter_mut().enumerate() {
                        let note = input.filter(|n| queued + i as u32 + RELEASE < n.remaining);
                        // Solo at a stop means silence, not a static oscillator
                        // or a return to petrol idle. Burnouts still spin.
                        *out = voice.tick(note.map(|n| n.input)
                            .filter(|&(_, speed, spin)| spin || speed > 0.15));
                    }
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
                    tracing::info!(strong, "E-Moto motor stream started");
                }
                SUBMITTED.store(epoch.elapsed().as_millis() as u64 + 1, Ordering::Release);
                if !silent { meter.record(&frames[..count as usize], strong); }
            }
            thread::sleep(Duration::from_millis(4));
        }
    }
}

// A slow pull on the Bees swept the original 6.36x and 12x gear tones
// through the engine register even in Solo. Give both mixes a dedicated
// inverter with one quiet reduction tone and no shaft modulation.
#[derive(Default)]
struct BeeVoice {
    enabled: bool,
    mix: f32,
    carrier: f32,
    gear: f32,
    torque: f32,
}

impl BeeVoice {
    fn sample(&mut self, rotor_hz: f32, deep: f32, load: f32, gain: f32) -> [f32; 2] {
        // Crossfade over 10 ms on menu changes without resetting phase.
        let target = if self.enabled { 1. } else { 0. };
        let step = 100. / RATE as f32;
        self.mix += (target - self.mix).clamp(-step, step);

        // The smoothed fixed drive sets pitch. Keep even the Ultra's
        // lowest reduction tone above 730 Hz as the wheel starts turning.
        let hz = 1380. - 220. * deep + 1650. * rotor_hz / (rotor_hz + 52.);
        let advance = TAU * hz / RATE as f32;
        self.carrier = (self.carrier + advance) % TAU;
        self.gear = (self.gear + 0.63 * advance) % TAU;
        // Load affects level only. Ease in over ~83 ms so telemetry
        // updates cannot gate the carrier on and off under acceleration.
        self.torque += 0.00025 * (load - self.torque);
        let amp = gain * (rotor_hz / 16.).min(1.) * (0.015 + 0.020 * self.torque);
        let mid = self.carrier.sin() + 0.07 * (2. * self.carrier).sin() + 0.15 * self.gear.sin();
        let side = 0.028 * self.gear.cos();
        [amp * (mid + side), amp * (mid - side)]
    }
}

#[derive(Default)]
struct Voice {
    bee: BeeVoice,
    shaft: f32, electric: f32, belt: f32,
    cvt: bool, cvt_ratio: Option<f32>, wheel_hz: f32,
    strong: bool, mix: f32, pull: f32,
    road_hz: f32, fixed_hz: f32, armature: f32, chain: f32, mesh: f32, held: f32,
    crest_mps: f32, coast_frames: u32, crest_load: f32,
    coil_phase: f32, coil_load: f32, inverter: f32,
    hz: f32, speed_mps: f32, coast_mps: f32, load: f32, current: f32, deep: f32, gain: f32,
    countershaft: f32, switching: f32, ripple: f32, wander: f32,
    belt_low: f32, belt_band: f32, case_low: f32, case_band: f32,
    contact: f32, terrain: f32,
    noise: u32, fast: f32, slow: f32,
}

impl Voice {
    // An original fixed-drive layer for Strong. The VARG MX's 14/47
    // sprockets and 14,200 rpm give us reference points. The primary
    // reduction, tire rollouts and audible motor orders are estimates.
    const PRIMARY: f32 = 3.29;
    const FRONT: f32 = 14.;
    const REAR: f32 = 47.;

    fn fixed_drive_hz(bike: Bike, speed: f32, burnout: bool) -> f32 {
        let rollout = match bike {
            Bike::Light => 1.92,
            Bike::Ultra | Bike::Ember => 2.14,
            Bike::Volta => 1.85,
            Bike::Arctic => 2.004, // 319 mm rolling radius
        };
        // Match the plugin's visual rear-wheel speed during a burnout.
        let rear_mps = if burnout { speed.max(14.) } else { speed };
        let hz = rear_mps / rollout * Self::REAR / Self::FRONT * Self::PRIMARY;
        // Compress only the top end. Even the fastest tune can continue
        // to climb in pitch without crossing the reference motor speed.
        let headroom = 14_200. / 60. - 190.;
        let extra = (hz - 190.).max(0.);
        hz.min(190.) + headroom * extra / (headroom + extra)
    }

    // The ride packet has speed and burnout, not a throttle channel.
    // After a measured pull the donor can lose ~0.4 m/s in 200 ms
    // during a shift. Bridge that notch in sound only. Never refresh
    // from the held load itself or hide a continuing drop in road speed.
    fn bridge(&mut self, input: Option<Input>) -> f32 {
        const FADE: u32 = RATE / 20;
        if let Some((_, speed, burnout)) = input {
            if self.gain == 0. || self.cvt || burnout || speed < 3. {
                self.coast_frames = 0;
            } else if speed > self.crest_mps && self.load > 0.22 {
                self.coast_frames = RATE / 5 + FADE;
                self.crest_load = self.load;
            }
            if self.coast_frames == 0 || speed >= self.crest_mps {
                self.crest_mps = speed;
            } else if self.crest_mps - speed > 0.45 {
                // Braking. Follow the falling pitch immediately and let the
                // return winding in over 50 ms, even early in the hold.
                self.coast_frames = self.coast_frames.min(FADE);
            }
        }
        let blend = self.coast_frames.min(FADE) as f32 / FADE as f32;
        self.coast_frames = self.coast_frames.saturating_sub(1);
        blend
    }

    fn tick(&mut self, input: Option<Input>) -> [f32; 2] {
        let bridge = self.bridge(input);
        if let Some((bike, speed, burnout)) = input {
            // Estimated rotor turns per metre. Use a soft knee above normal
            // road speeds so a fast tune doesn't hit an audible pitch wall.
            let (ratio, depth) = match bike {
                Bike::Light => (3.84, 0.),
                Bike::Ultra => (3.96, 1.),
                Bike::Volta => (4.12, 0.45),
                Bike::Ember => (3.78, 0.80),
                Bike::Arctic => (4.04, 0.60),
            };
            let turns = (speed * ratio).max(if burnout { 72. } else { 0. });
            let rolling = speed + bridge * (self.crest_mps - speed).min(0.45);
            let fixed = Self::fixed_drive_hz(bike, rolling, burnout);
            let excess = (turns - 95.).max(0.);
            let wheel = turns.min(95.) + 60. * excess / (60. + excess);
            // The quieter Soft preview follows the virtual reduction.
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
            // Start on pitch if sound is enabled mid-ride.
            let mix = if self.strong { 1. } else { 0. };
            if self.gain == 0. {
                self.mix = mix;
                self.bee.mix = if self.bee.enabled { 1. } else { 0. };
                self.hz = if burnout { 0. } else { target };
                self.wheel_hz = if burnout { 0. } else { wheel };
                self.fixed_hz = if burnout { 0. } else { fixed };
                self.road_hz = self.fixed_hz;
                self.speed_mps = speed;
                self.coast_mps = speed;
                self.deep = depth;
            }
            // Crossfade without restarting the rotor. A reported reduction
            // means active pull even when the speed has stopped climbing.
            let pulling = if self.cvt && self.cvt_ratio.is_some() && !burnout { 1. } else { 0. };
            self.mix += 0.001 * (mix - self.mix);
            self.pull += 0.00045 * (pulling - self.pull);
            self.hz += 0.00055 * (target - self.hz);
            self.wheel_hz += 0.00055 * (wheel - self.wheel_hz);
            // Two cascaded ~22 ms poles. A new road-speed sample changes
            // the slope gradually instead of stepping the winding pitch.
            self.road_hz += 0.00095 * (fixed - self.road_hz);
            self.fixed_hz += 0.00095 * (self.road_hz - self.fixed_hz);
            // Estimate load before pitch compression. Equal acceleration
            // should sing as clearly at 40 m/s as at 10 m/s. The two
            // traces differ by ~89 ms, with a floor for quantization.
            self.speed_mps += 0.00055 * (speed - self.speed_mps);
            self.coast_mps += 0.000235 * (self.speed_mps - self.coast_mps);
            let delta = self.speed_mps - self.coast_mps;
            let change = (delta.abs() - (speed * 0.00026).max(0.01)).max(0.);
            let load = if burnout { 1. } else { delta.signum() * change / (0.285 + change) };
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
        if self.bee.enabled || self.bee.mix > 0. {
            let load = self.load.max(self.pull).max(bridge * self.crest_load);
            let ev = self.bee.sample(self.fixed_hz, self.deep, load, self.gain);
            let mix = self.bee.mix;
            if mix == 1. { return ev; }
            let other = self.original(bridge);
            return [(1. - mix) * other[0] + mix * ev[0], (1. - mix) * other[1] + mix * ev[1]];
        }
        self.original(bridge)
    }

    fn original(&mut self, bridge: f32) -> [f32; 2] {
        let step = TAU * self.hz / RATE as f32;
        self.shaft = (self.shaft + step) % TAU;
        self.electric = (self.electric + (4. - self.deep) * step) % TAU;
        let belt_step = TAU * self.wheel_hz / RATE as f32;
        self.belt = (self.belt + (21. + 2. * self.deep) * belt_step) % TAU;
        let rotor = self.shaft.sin();
        let drive = self.load.max(0.);
        let coast = (-self.load).max(0.) * (1. - bridge);
        // Slow, very shallow phase wander shared by the gear orders. A
        // single continuous rotor keeps their ratios intact at every speed.
        let fixed_step = TAU * self.fixed_hz / RATE as f32;
        self.ripple = (self.ripple + TAU * (6.8 + 0.014 * self.fixed_hz) / RATE as f32) % TAU;
        let shimmer = (0.65 * self.ripple.sin() + 21. * self.wander).clamp(-1., 1.);
        let shaft_step = fixed_step * (1. + 0.0024 * shimmer);
        self.armature = (self.armature + shaft_step) % TAU;
        self.chain = (self.chain + shaft_step * (Self::FRONT / Self::PRIMARY)) % TAU;
        self.mesh = 12. * self.armature;
        // A second crest arriving on the heels of a bridged notch can
        // lower the inferred current for one tick. Smooth that hand-off
        // while allowing genuine deceleration to release it quickly.
        let demand = drive.max(bridge * self.crest_load);
        let slew = if demand > self.current || coast > 0.12 {
            0.0012
        } else if drive > 0.22 {
            0.00012 // bridge the recovery while the wheel is still accelerating
        } else {
            0.00032
        };
        self.current += slew * (demand - self.current);
        if self.current < 1e-7 { self.current = 0.; }
        let thrust = self.current.max(self.pull);
        self.held = thrust.max(self.held * 0.999866); // ~155 ms torque memory
        // A little filtered tooth chatter breaks up the pure sine tones.
        // Both one-poles follow the same noise, so their difference rejects
        // DC. The seed and filter state are local to this voice.
        self.noise = self.noise.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = self.noise as i32 as f32 / 2_147_483_648.;
        self.wander += 0.0008 * (noise - self.wander);
        self.fast += 0.29 * (noise - self.fast);
        self.slow += 0.045 * (noise - self.slow);
        let grit = self.fast - self.slow;
        let e = self.electric + (0.055 + 0.055 * drive) * rotor;
        // Use shaft rotation for modulation only. A direct low shaft note
        // under the electric orders sounded like a second idling engine.
        let winding = (0.20 + 0.10 * drive) * (2. * e).sin()
            + (0.03 + 0.14 * coast) * (3. * e - 0.5 * rotor).sin();
        // The smaller motor sings higher under load. Ease the treble at
        // high rpm and let the lower winding orders carry a long cruise.
        let treble = (1. - 0.004 * self.hz) * (1. - 0.23 * self.deep);
        let whine = (0.032 + 0.15 * drive) * (6. * e + 0.47 * rotor).sin();
        let teeth = (self.belt + 0.65 * rotor + 0.21 * grit).sin();
        let belt = (0.042 + 0.045 * drive) * teeth + (0.025 + 0.028 * drive) * grit;
        let mut dry = (0.43 + 0.41 * self.load.abs()) * winding + treble * (whine + belt);
        let mut side = 0.018 * treble * ((self.belt - self.shaft).sin() + grit);
        if self.mix > 0.0001 {
            // Strong and the other bikes' Street and Solo voices share
            // one continuous reduction. CVT assistance only adds load.
            let spin = self.armature.sin();
            let chain = (self.chain + 0.15 * spin + 0.18 * grit).sin();
            let winding = 4. * self.armature + 0.14 * spin + 0.09 * chain;
            let top = self.fixed_hz / (14_200. / 60.);
            let shelf = 1. - 0.38 * top * top;
            let body = (self.fixed_hz / 60.).min(1.);
            let field = (0.061 + 0.004 * self.deep) * body * winding.sin()
                + (0.025 + 0.021 * thrust) * shelf * (2. * winding).sin();
            // On lift, crossfade to the lower sideband before speed falls,
            // then sustain it only during deceleration.
            let drag = coast.max((2. * (self.held - thrust)).min(1.));
            let mesh = self.mesh + (0.11 + 0.18 * thrust) * spin + (0.08 + 0.14 * thrust) * grit;
            // A brighter winding on pickup distinguishes the bikes. The
            // orders are artistic: Light 18, Ultra 14, Volta 16.2, Ember
            // 14.8, Arctic 15.6. Integrate separately to preserve fractional orders.
            self.coil_phase += fixed_step * (18. - 4. * self.deep);
            if self.coil_phase >= TAU { self.coil_phase -= TAU; }
            // Compare the smoothed pull with ~139 ms of memory. Unload in
            // ~47 ms so the next twist has an edge, even at steady CVT pitch.
            let rise = (thrust - self.coil_load).max(0.);
            let slew = if rise > 0. { 0.00015 } else { 0.00044 };
            self.coil_load += slew * (thrust - self.coil_load);
            if self.coil_load < 1e-7 { self.coil_load = 0.; }
            let coil = (self.coil_phase + 0.12 * spin + 0.08 * chain).sin();
            // In a long highway pull the rising noise resonances can bury
            // the motor. Use the existing load memory to keep the initial
            // bite, then soften the chatter as mesh crosses 2.0–2.6 kHz.
            let sustained = self.coil_load * ((self.fixed_hz - 165.) / 50.).clamp(0., 1.);
            let chatter = 1. - 0.60 * sustained;
            let links = (0.027 + 0.019 * thrust) * body * chain
                + (0.013 + 0.099 * thrust + 0.032 * coast) * (1. + 0.45 * chain) * grit * chatter;
            // Keep the 0.53 and 1.06 orders in phase. Lower the 1.06
            // harmonic more than the main gear tone during a long pull
            // to reduce the audible beating between them.
            self.countershaft = (self.countershaft + 6.36 * shaft_step) % TAU;
            let mate = self.countershaft + 0.10 * spin + 0.11 * grit;
            let harmonics = (0.030 + 0.075 * thrust + 0.011 * coast) * (2. * mate).sin()
                + (0.014 + 0.084 * thrust + 0.017 * coast) * shelf * (2. * mesh).sin();
            let gear = (0.068 + 0.140 * thrust + 0.051 * coast) * (1. - 0.35 * drag) * shelf
                * (1. - 0.16 * rise) * (1. - 0.10 * sustained) * mesh.sin()
                + (0.039 + 0.035 * thrust + 0.017 * coast) * mate.sin()
                + (1. - 0.45 * sustained) * harmonics
                + (0.046 * thrust + 0.104 * rise) * shelf * coil;
            let overrun = 0.090 * drag * (1. - 0.58 * coast)
                * (mesh - 3. * self.armature + 0.28 * spin).sin();

            // Stylized inverter carrier and rotor-spaced sidebands. The
            // Light Bee is bright and quick, the Ultra has a lower, fuller
            // sweep. Even at the top of the tuning range it stays <4.3 kHz.
            let carrier = 2190. - 580. * self.deep + (8.75 - 1.75 * self.deep) * self.fixed_hz;
            self.inverter += TAU * carrier / RATE as f32;
            if self.inverter >= TAU { self.inverter -= TAU; }
            let phase = self.inverter + (0.14 + 0.19 * thrust) * spin + 0.06 * chain;
            // Let the carrier recede on cruise. Lift rings out at the
            // ninth order, braking brings up the lower return sideband.
            self.switching = (self.switching + TAU * (4800. + 5. * shimmer) / RATE as f32) % TAU;
            let whine = (0.004 + 0.046 * thrust + 0.030 * rise) * phase.sin()
                + (0.034 * coast + 0.014 * drag) * (phase - 3. * self.armature).sin()
                + (0.001 + 0.008 * thrust) * (self.switching + 0.24 * grit).sin();
            // Two moving noise resonances. Keep contact irregular under
            // load without bending the tightly coupled motor orders.
            self.contact += 0.009 * (noise - self.contact);
            self.terrain += 0.00045 * (noise - self.terrain);
            let pressure = (1. + 4.8 * self.contact + 17. * self.terrain).clamp(0.35, 1.70);
            let belt_k = 0.030 + 0.30 * top;
            let case_k = 0.036 + 0.092 * top;
            self.belt_low += belt_k * self.belt_band;
            self.belt_band += belt_k * (noise - self.belt_low - 0.47 * self.belt_band);
            self.case_low += case_k * self.case_band;
            self.case_band += case_k * (noise - self.case_low - 0.71 * self.case_band);
            let rasp = (self.belt_band * (0.58 + 0.24 * spin)
                + self.case_band * (1.08 + 0.40 * chain)
                + grit * (0.27 + 0.16 * chain))
                * pressure * (0.13 + 0.40 * thrust + 0.20 * coast + 0.16 * rise)
                * (0.32 + 0.68 * body) * chatter;
            let fixed = field + links + gear + overrun + shelf * whine + rasp;
            let width = 0.012 * shelf * ((self.chain - self.armature).sin() + 0.4 * grit);
            dry = (1. - self.mix) * dry + self.mix * fixed;
            side = (1. - self.mix) * side + self.mix * width;
        } else {
            // Enabling Strong during a steady Soft ride is not a new pull.
            self.coil_load = thrust;
        }
        let rotor_hz = (1. - self.mix) * self.hz + self.mix * self.fixed_hz;
        let amp = 0.095 * self.gain * (rotor_hz / 16.).min(1.) * (1. + 1.5 * self.mix);
        let (l, r) = (amp * (dry + side), amp * (dry - side));
        // Stereo-linked soft knee, asymptotic peak below 0.12 full scale.
        let peak = l.abs().max(r.abs());
        if self.mix > 0.0001 && peak > 0.085 {
            let over = peak - 0.085;
            let trim = (0.085 + 0.033 * over / (0.033 + over)) / peak;
            return [l * trim, r * trim];
        }
        [l, r]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_render_gaps_keep_only_the_endpoint_alive() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut idle = StreamIdle::default();
        let mut voice = Voice { strong: true, ..Voice::default() };
        for _ in 0..1200 { voice.tick(Some((Bike::Ultra, 22., false))); }
        for _ in 0..=RELEASE { voice.tick(None); }
        assert_eq!(voice.tick(None), [0.; 2]);
        assert_eq!(voice.gain, 0.);
        assert!(!idle.expired(at(0), true));
        assert!(!idle.expired(at(300), true));
        assert!(!idle.expired(at(308), false));
        assert!(!idle.expired(at(310), true));
        assert!(!idle.expired(at(629), true));
        assert!(idle.expired(at(630), true));
        assert!(!idle.expired(at(631), false));
    }

    #[test]
    fn motor_notes_keep_their_mix_and_expire_together() {
        let ms = 8192;
        for bike in Bike::ALL {
            assert!(note_bits((bike, 29., false), MotorMix::Off).is_none());
            for speed in [f32::NAN, -1., 0., 0.15, 221.] {
                assert!(note_bits((bike, speed, false), MotorMix::Strong).is_none());
            }
            for mix in [MotorMix::Soft, MotorMix::Strong, MotorMix::Street, MotorMix::Solo] {
                for input in [(bike, 0., true), (bike, 220., false)] {
                    let value = ((ms + 1) << STAMP) | note_bits(input, mix).unwrap();
                    let (note, strong, _) = unpack(value, ms).unwrap();
                    assert_eq!(note, input);
                    assert_eq!(strong, mix != MotorMix::Soft);
                    assert!(unpack(value, ms + FRESH.as_millis() as u64).is_none());
                }
            }
        }
    }

    #[test]
    fn only_real_filtered_blocks_on_this_ride_light_the_badge() {
        use StreetFilter::*;
        assert_eq!(filter_phase(1, 0, 1), Listening);
        for time in [42, TIME_MASK - 3, TIME_MASK + 2] {
            let start = filtered_mark(21, true, time);
            let run = filtered_mark(21, false, time);
            assert_eq!(filter_phase(21, start, time), Starter);
            assert_eq!(filter_phase(21, run, time + 79), Running);
            assert_eq!(filter_phase(21, run, time + 80), Listening);
            assert_eq!(filter_phase(22, run, time), Listening);
        }
    }

    #[test]
    fn bee_pull_is_a_rising_inverter_with_a_quiet_reduction() {
        for bike in [Bike::Light, Bike::Ultra] {
            let mut voice = Voice { strong: true, ..Default::default() };
            voice.bee.enabled = true;
            let mut energy = 0.;
            let mut carrier = 0.;
            let mut gear = 0.;
            let mut first = 0.;
            let mut last = 0.;
            // One second of acceleration in 60 Hz telemetry steps. During
            // the second half the old Ultra gear swept through 300–500 Hz.
            for i in 0..60 {
                let input = Some((bike, 2. + i as f32 * 0.1, false));
                for _ in 0..RATE / 60 {
                    let phase = voice.bee.carrier;
                    let [l, r] = voice.tick(input);
                    assert_eq!(voice.bee.mix, 1.);
                    assert!(l.abs() < 0.05 && r.abs() < 0.05);
                    last = (voice.bee.carrier - phase).rem_euclid(TAU) * RATE as f32 / TAU;
                    if i == 0 { first = last; }
                    if i >= 30 {
                        let mid = 0.5 * (l + r);
                        energy += mid * mid;
                        carrier += mid * voice.bee.carrier.sin();
                        gear += mid * voice.bee.gear.sin();
                    }
                }
            }
            let frames = (RATE / 2) as f32;
            assert!(first > 1100. && last > first + 350.);
            assert!(carrier > 0.010 * frames);
            assert!(2. * carrier * carrier > 0.93 * frames * energy);
            assert!((0.10..0.20).contains(&(gear / carrier)));
        }
    }

    #[test]
    fn bee_cruise_has_no_beating_and_releases_on_mix_change_or_stop() {
        for bike in [Bike::Light, Bike::Ultra] {
            let mut voice = Voice { strong: true, ..Default::default() };
            voice.bee.enabled = true;
            let input = Some((bike, 8., false));
            for _ in 0..RATE / 20 { voice.tick(input); }
            let mut low = f32::INFINITY;
            let mut high = 0_f32;
            for _ in 0..50 {
                let mut power = 0.;
                for _ in 0..RATE / 100 {
                    let [l, r] = voice.tick(input);
                    power += l * l + r * r;
                }
                low = low.min(power);
                high = high.max(power);
            }
            assert!(high < 1.10 * low);
            voice.bee.enabled = false;
            voice.tick(input);
            assert!((0.9..1.).contains(&voice.bee.mix));
            for _ in 0..RATE / 80 { voice.tick(input); }
            assert_eq!(voice.bee.mix, 0.);
            voice.bee.enabled = true;
            for _ in 0..RATE / 80 { voice.tick(input); }
            assert_eq!(voice.bee.mix, 1.);
            for _ in 0..=RELEASE { voice.tick(None); }
            assert_eq!(voice.tick(None), [0.; 2]);
            assert_eq!(voice.bee.mix, 0.);
        }
    }

    #[test]
    fn only_the_two_bee_street_notes_can_request_a_deeper_start() {
        for bike in Bike::ALL {
            for mix in [MotorMix::Soft, MotorMix::Strong, MotorMix::Street, MotorMix::Solo] {
                let note = note_bits((bike, 2., false), mix).unwrap();
                assert_eq!(bee_note(note), mix == MotorMix::Street && matches!(bike, Bike::Light | Bike::Ultra));
                assert_eq!(bee_voice(note), matches!(mix, MotorMix::Street | MotorMix::Solo)
                    && matches!(bike, Bike::Light | Bike::Ultra));
            }
        }
        assert!(!bee_note(0) && !bee_note(STREET | SOLO) && !bee_note(STREET | ULTRA | EMBER));
        assert!(!bee_voice(0) && !bee_voice(STREET | SOLO) && !bee_voice(SOLO | ULTRA | EMBER));
    }

    #[test]
    fn street_never_enables_output_mute_even_at_idle_or_when_lost() {
        let now = 200;
        for bike in Bike::ALL {
            for speed in [0., 30., 120.] {
                let command = (now << STAMP) | note_bits((bike,speed,false), MotorMix::Street).unwrap();
                assert!(live_street(command, now, now));
                assert!(!live_solo(command, now, now));
                assert!(!live_solo(command | SOLO, now, now));
                assert!(!live_street(command | SOLO, now, now));
                assert!(!live_street(command, 0, now));
                assert!(!live_street(command, now - 80, now));
                assert!(!live_street(command, now + 200, now + 200));
                let (input, strong, _) = unpack(command, now).unwrap();
                assert!(strong);
                assert_eq!(input, (bike,speed,false));
            }
            let spin = (now << STAMP) | note_bits((bike, 3., true), MotorMix::Street).unwrap();
            assert!(live_street(spin, now, now));
            assert!(!live_solo(spin, now, now));
            let bits = note_bits((bike, 3., false), MotorMix::Strong).unwrap();
            let overlay = (now << STAMP) | bits;
            assert!(!live_solo(overlay, now, now));
            assert!(!live_street(overlay, now, now));
            assert_eq!(unpack(overlay, now).unwrap().0, (bike, 3., false));
            assert!(!live_street(overlay | STREET | VOLTA | EMBER, now, now));
            assert!(!live_street(overlay | STREET | ARCTIC | ULTRA, now, now));
        }
    }

    #[test]
    fn only_a_fresh_solo_ride_with_a_working_stream_can_quiet_the_game() {
        let now = 5000;
        for bike in Bike::ALL {
            for speed in [0., 0.15, 25., 100.] {
                for mix in [MotorMix::Off, MotorMix::Soft, MotorMix::Strong, MotorMix::Street, MotorMix::Solo] {
                    let bits = note_bits((bike, speed, false), mix).unwrap_or(0);
                    let command = (now << STAMP) | bits;
                    assert_eq!(live_solo(command, now, now), mix == MotorMix::Solo);
                    assert!(!live_solo(command, 0, now));
                    assert!(!live_solo(command, now - 80, now));
                    assert!(!live_solo(command, now + 120, now + 120));
                    assert!(!live_solo(0, now, now));
                }
            }
            for speed in [f32::NAN, -1., 221.] {
                assert!(note_bits((bike, speed, false), MotorMix::Solo).is_none());
            }
        }
    }

    #[test]
    fn strong_winding_and_chain_climb_while_the_cvt_holds_its_band() {
        for bike in [Bike::Light, Bike::Ultra] {
            let mut voice = Voice { strong: true, cvt: true, ..Default::default() };
            let mut listen = |speed: f32, ratio: f32| {
                voice.cvt_ratio = Some(ratio);
                let input = Some((bike, speed, false));
                for _ in 0..24000 { voice.tick(input); }
                let mut field = 0.;
                let mut links = 0.;
                for _ in 0..8192 {
                    let [l, r] = voice.tick(input);
                    field += (l + r) * (4. * voice.armature).sin();
                    links += (l + r) * voice.chain.sin();
                }
                // Both layers must actually reach the output.
                assert!(field / 8192. > 0.012 && links / 8192. > 0.003);
                assert!((voice.hz - 108.).abs() < 0.1);
                voice.fixed_hz
            };
            let low = listen(24., 9.);
            let high = listen(36., 6.);
            assert!(high > 1.4 * low);
            let fast = Voice::fixed_drive_hz(bike, 60., false);
            let fastest = Voice::fixed_drive_hz(bike, 220., false);
            assert!(high < fast && fast < fastest && fastest < 14_200. / 60.);
            assert_eq!(Voice::fixed_drive_hz(bike, 0., true),
                       Voice::fixed_drive_hz(bike, 14., false));
        }
    }

    #[test]
    fn highway_pull_keeps_motor_orders_clear_above_the_rasp() {
        for bike in Bike::ALL {
            let mut voice = Voice { strong: true, cvt: true, cvt_ratio: Some(4.5), ..Default::default() };
            let input = Some((bike, 60., false));
            for _ in 0..RATE { voice.tick(input); }
            // Project the rendered mid channel onto five lower motor
            // orders and the nearby 1.06 harmonic over a third of a second.
            let mut levels = [0.; 6];
            let mut energy = 0.;
            let frames = RATE / 3;
            for _ in 0..frames {
                let [l, r] = voice.tick(input);
                assert!(l.abs() < 0.12 && r.abs() < 0.12);
                let mid = 0.5 * (l + r);
                energy += mid * mid;
                let phases = [4. * voice.armature, 8. * voice.armature, voice.chain,
                              voice.countershaft, voice.mesh, 2. * voice.countershaft];
                for (level, phase) in levels.iter_mut().zip(phases) {
                    *level += mid * phase.sin();
                }
            }
            let tones = 2. * levels[..5].iter().map(|v| v * v).sum::<f32>() / frames as f32;
            assert!(tones > 0.40 * energy, "{bike:?} motor share {}", tones / energy);
            assert!(levels[4] > 0.010 * frames as f32);
            assert!(levels[5].abs() < 0.60 * levels[4]);
        }
    }

    #[test]
    fn load_survives_high_speed_pitch_compression_then_releases() {
        for bike in Bike::ALL {
            let pull = |start: f32| {
                let mut v = Voice { strong: true, ..Voice::default() };
                // Sample a 6 m/s² pull at 60 Hz, then hold speed for one second.
                for i in 0..=60 {
                    let speed = start + i as f32 * 0.1;
                    for _ in 0..RATE / 60 { v.tick(Some((bike, speed, false))); }
                }
                let load = v.load;
                for _ in 0..RATE { v.tick(Some((bike, start + 6., false))); }
                assert!(v.load.abs() < 0.03 && v.current < 0.04 && v.coast_frames == 0);
                load
            };
            let slow = pull(4.);
            let fast = pull(34.);
            assert!(fast > 0.55 && (slow - fast).abs() < 0.025);
        }
    }

    #[test]
    fn winding_bites_on_pickup_then_settles_at_the_same_road_speed() {
        for (bike, order) in [(Bike::Light, 18.), (Bike::Ultra, 14.), (Bike::Volta, 16.2), (Bike::Ember, 14.8), (Bike::Arctic, 15.6)] {
            let mut voice = Voice { strong: true, cvt: true, ..Default::default() };
            let rolling = Some((bike, 24., false));
            // Measure this winding in the actual stereo output. The CVT
            // holds nearly the same pitch with and without a pull at 24 m/s.
            let listen = |voice: &mut Voice| {
                let mut level = 0.;
                for _ in 0..4096 {
                    let before = voice.coil_phase;
                    let [l, r] = voice.tick(rolling);
                    let advance = (voice.coil_phase - before).rem_euclid(TAU);
                    let expected = order * TAU * voice.fixed_hz / RATE as f32;
                    assert!((advance - expected).abs() < 1e-5);
                    level += (l + r) * voice.coil_phase.sin();
                }
                level / 4096.
            };
            for _ in 0..16000 { voice.tick(rolling); }
            let coast = listen(&mut voice);
            voice.cvt_ratio = Some(9.);
            for _ in 0..2400 { voice.tick(rolling); }
            let pickup = listen(&mut voice);
            for _ in 0..48000 { voice.tick(rolling); }
            let held = listen(&mut voice);
            assert!(pickup > held + 0.004 && held > coast + 0.002);
            for input in [(bike, 0., true), (bike, 220., false), (bike, 1., false)] {
                for _ in 0..9600 {
                    let frame = voice.tick(Some(input));
                    assert!(frame.iter().all(|x| x.is_finite() && x.abs() < 0.12));
                    assert!((0.0..TAU).contains(&voice.coil_phase));
                }
            }
            for _ in 0..=RELEASE { voice.tick(None); }
            assert_eq!(voice.tick(None), [0.; 2]);
            assert_eq!((voice.coil_phase, voice.coil_load), (0., 0.));
        }
    }

    #[test]
    fn race_gear_sings_under_pull_then_drops_to_a_lower_order_on_lift() {
        for bike in [Bike::Light, Bike::Ultra] {
            let mut voice = Voice { strong: true, cvt: true, cvt_ratio: Some(9.), ..Default::default() };
            let input = Some((bike, 24., false));
            // Project the rendered signal onto both gear orders. Keep the
            // wheel at the same speed to isolate the change in load.
            let levels = |voice: &mut Voice| {
                let mut driven = 0.;
                let mut drag = 0.;
                for _ in 0..4096 {
                    let [l, r] = voice.tick(input);
                    driven += (l + r) * voice.mesh.sin();
                    drag += (l + r) * (voice.mesh - 3. * voice.armature).sin();
                }
                (driven / 4096., drag / 4096.)
            };
            for _ in 0..24000 { voice.tick(input); }
            let (drive, before) = levels(&mut voice);
            voice.cvt_ratio = None;
            for _ in 0..2400 { voice.tick(input); }
            let (lifted, drag) = levels(&mut voice);
            for _ in 0..48000 { voice.tick(input); }
            let (_, settled) = levels(&mut voice);
            assert!(drive > 0.015 && drive > lifted + 0.01);
            assert!(drag > 0.01 && drag > before + 0.005 && drag > settled + 0.005);
        }
    }

    #[test]
    fn untuned_shift_notch_glides_but_braking_and_cruise_end_the_hold() {
        for bike in [Bike::Light, Bike::Ultra] {
            for braking in [false, true] {
                let mut voice = Voice { strong: true, ..Default::default() };
                let note = |speed| Some((bike, speed, false));
                for i in 0..=24000 {
                    voice.tick(note(14. + 6. * i as f32 / 24000.));
                }
                let peak = voice.fixed_hz;
                assert!(voice.held > 0.5);
                if braking {
                    // Even at the start of a hold, a larger speed loss
                    // should hand the pitch and timbre back to braking.
                    for _ in 0..4800 { voice.tick(note(17.)); }
                    assert_eq!(voice.coast_frames, 0);
                    assert!(voice.fixed_hz < peak - 3. && voice.load < -0.25);
                } else {
                    for i in 1..=9600 {
                        voice.tick(note(20. - 0.4 * i as f32 / 9600.));
                        assert!(voice.fixed_hz >= peak && voice.held > 0.5);
                    }
                    for _ in 0..24000 { voice.tick(note(19.6)); }
                    assert_eq!(voice.coast_frames, 0);
                    assert!((voice.fixed_hz - Voice::fixed_drive_hz(bike, 19.6, false)).abs() < 0.03);
                    assert!(voice.held < 0.1);
                }
            }
        }
    }

    #[test]
    fn single_speed_output_ignores_ratio_steps_at_equal_load() {
        for bike in [Bike::Light, Bike::Ultra] {
            let mut fixed = Voice { strong: true, cvt: true, cvt_ratio: Some(7.2), ..Default::default() };
            let mut varying = Voice { strong: true, cvt: true, ..Default::default() };
            for i in 0..24000 {
                // Coarse game updates, including a full change in virtual
                // reduction. The rendered sound must stay on one rotor.
                let input = Some((bike, 15. + (i / 1200) as f32 * 0.55, false));
                varying.cvt_ratio = Some(if (i / 1200) % 2 == 0 { 10. } else { 4.5 });
                let prior = varying.fixed_hz;
                assert_eq!(fixed.tick(input), varying.tick(input));
                if i > 0 {
                    let step = varying.fixed_hz - prior;
                    assert!((0.0..0.006).contains(&step));
                }
            }
            assert!((fixed.hz - varying.hz).abs() > 1.);
        }
    }

    #[test]
    fn rendered_inverter_rises_on_pull_and_returns_lower_during_regen() {
        for (bike, base, order) in [(Bike::Light, 2190., 8.75), (Bike::Ultra, 1610., 7.)] {
            let mut voice = Voice { strong: true, ..Default::default() };
            // Follow the *rendered* carrier and its lower sideband as
            // speed changes, without an active tune or a throttle flag.
            let mut listen = |from: f32, to: f32| {
                let mut carrier = 0.;
                let mut regen = 0.;
                let mut shaft = 0.;
                for i in 0..24000 {
                    let speed = from + (to - from) * i as f32 / 24000.;
                    let before = voice.inverter;
                    let [l, r] = voice.tick(Some((bike, speed, false)));
                    let step = (voice.inverter - before).rem_euclid(TAU);
                    let expected = TAU * (base + order * voice.fixed_hz) / RATE as f32;
                    assert!((step - expected).abs() < 1e-5);
                    if i >= 12000 {
                        carrier += (l + r) * voice.inverter.sin();
                        regen += (l + r) * (voice.inverter - 3. * voice.armature).sin();
                        shaft += (l + r) * voice.armature.sin();
                    }
                }
                assert!((shaft / 12000.).abs() < 0.002);
                (carrier / 12000., regen / 12000.)
            };
            let (cruise, quiet) = listen(14., 14.);
            let (pull, _) = listen(14., 22.);
            let (coast, braking) = listen(22., 14.);
            assert!(pull > cruise + 0.006 && pull > coast + 0.006);
            assert!(braking > 0.004 && braking > quiet + 0.003);
        }
    }

    #[test]
    fn strong_sustains_the_cvt_pull_and_crossfades_without_changing_pitch() {
        for bike in [Bike::Light, Bike::Ultra] {
            let mut soft = Voice { cvt: true, cvt_ratio: Some(7.2), ..Default::default() };
            let mut strong = Voice { strong: true, cvt: true, cvt_ratio: Some(7.2), ..Default::default() };
            let mut a = StreamMeter::default();
            let mut b = StreamMeter::default();
            let cruise = Some((bike, 30., false));
            for _ in 0..24000 {
                a.record(&[soft.tick(cruise)], false);
                b.record(&[strong.tick(cruise)], true);
            }
            assert_eq!((a.strong_frames, b.strong_frames, b.frames), (0, 24000, 24000));
            assert!(a.rms() > 0. && b.rms() > 2. * a.rms() && b.peak < 0.12);
            assert!(strong.pull > 0.95 && strong.load == 0.);
            strong.strong = false;
            strong.cvt_ratio = None;
            soft.cvt_ratio = None;
            strong.tick(cruise);
            soft.tick(cruise);
            assert!(strong.mix > 0.99);
            for _ in 0..24000 {
                strong.tick(cruise);
                soft.tick(cruise);
            }
            assert!(strong.pull < 0.001 && strong.mix < 0.001);
            assert_eq!(strong.shaft, soft.shaft);
            assert_eq!(strong.tick(cruise), soft.tick(cruise));
            strong.strong = true;
            for input in [(bike, 0., true), (bike, 220., false), (bike, 1., false)] {
                for _ in 0..9600 {
                    assert!(strong.tick(Some(input)).iter().all(|v| v.abs() < 0.12));
                }
            }
            for _ in 0..=RELEASE { strong.tick(None); }
            assert_eq!(strong.tick(None), [0.; 2]);
        }
    }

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
