//! Optional Joe Dash helper for streamed textures left on the CPU after
//! Vice Visor's render-GPU pass. No render calls, storage locks or pointers
//! cross into the calibration thread. Off is a single atomic check per part.

use crate::arc_compute;
use crate::arc_layout::Plan;
use crate::texture::Part;
use larp_formats::texture::Layout;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock, mpsc};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::LUID;

#[cfg(test)]
mod tests;

const OFF: u8 = 0;
const TEST: u8 = 1;
const AUTO: u8 = 2;
const PAIRS: usize = 7;
const MAX_CLASSES: usize = 64;
const MAX_BYTES: usize = 4 * 1024 * 1024;
const INTERVAL: Duration = Duration::from_millis(150);

#[derive(Default, Clone, Debug)]
pub struct Snapshot {
    pub mode: u8,
    pub phase: &'static str,
    pub primary: String,
    pub secondary: String,
    pub samples: u64,
    pub cpu_us: u64,
    pub gpu_us: u64,
    pub completed: u64,
    pub bytes: u64,
    pub fallbacks: u64,
    pub active: bool,
}

// Compare identical shader address maps, dimensions, format and pitch.
// A quick result for a small mip cannot approve a different job.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct Shape {
    constants: [u32; 8],
    pitch: usize,
    // Padded source rows can double upload size for the same visible pixels.
    source_bytes: usize,
    element: u32,
    block: u32,
    swizzle: u32,
}

#[derive(Default)]
struct Trial {
    shape: Shape,
    warmed: bool,
    cpu: [u64; PAIRS],
    gpu: [u64; PAIRS],
    count: usize,
    approved: bool,
    slow: u8,
}

fn median(mut times: [u64; PAIRS], count: usize) -> u64 {
    times[..count].sort_unstable();
    times[count / 2]
}

impl Trial {
    fn observe(&mut self, cpu_ns: u64, gpu_ns: u64) -> (u64, u64) {
        self.cpu[self.count] = cpu_ns;
        self.gpu[self.count] = gpu_ns;
        self.count += 1;
        let cpu = median(self.cpu, self.count);
        let gpu = median(self.gpu, self.count);
        if self.count == PAIRS {
            let wins = self
                .gpu
                .iter()
                .zip(&self.cpu)
                .filter(|(g, c)| g < c)
                .count();
            // Require a useful margin, a consistent win, and a bounded tail.
            self.approved = wins >= 6
                && gpu * 100 <= cpu * 85
                && self.gpu.iter().max() <= self.cpu.iter().max()
                && self.gpu.iter().all(|&t| t < 4_000_000);
        }
        (cpu, gpu)
    }

    fn track(&mut self, ns: u64) {
        if ns >= median(self.cpu, PAIRS) {
            self.slow = self.slow.saturating_add(1);
        } else {
            self.slow = 0;
        }
        if ns >= 4_000_000 || self.slow >= 2 {
            self.approved = false;
        }
    }
}

#[derive(Default)]
struct Session {
    generation: u64,
    view: Snapshot,
    trials: Vec<Trial>,
    pending: bool,
    next: Option<Instant>,
    stopped: bool,
}

#[derive(PartialEq, Debug)]
enum Route {
    Normal,
    Compare,
    Secondary,
}

impl Session {
    fn restart(&mut self, mode: u8) {
        let generation = self.generation.wrapping_add(1);
        let secondary = std::mem::take(&mut self.view.secondary);
        *self = Self::default();
        self.generation = generation;
        self.view.mode = mode;
        self.view.secondary = secondary;
        self.view.phase = if mode == OFF { "Off" } else { "Waiting" };
    }

    fn choose(&mut self, shape: Shape, now: Instant) -> Route {
        if self.stopped || self.view.mode == OFF {
            return Route::Normal;
        }
        let index = self.trials.iter().position(|t| t.shape == shape);
        if let Some(i) = index {
            let t = &self.trials[i];
            if t.count == PAIRS {
                if t.approved && self.view.mode == AUTO && !self.pending {
                    return Route::Secondary;
                }
                return Route::Normal;
            }
        }
        if self.pending || self.next.is_some_and(|at| at > now) {
            return Route::Normal;
        }
        if index.is_none() {
            if self.trials.len() >= MAX_CLASSES {
                return Route::Normal;
            }
            self.trials.push(Trial {
                shape,
                ..Trial::default()
            });
        }
        self.pending = true;
        self.next = Some(now + INTERVAL);
        if !self.view.active {
            self.view.phase = "Sampling";
        }
        Route::Compare
    }

    fn stop(&mut self, reason: &'static str) {
        self.stopped = true;
        self.pending = false;
        self.view.active = false;
        self.view.phase = reason;
        self.view.fallbacks += 1;
    }

    fn record(&mut self, generation: u64, shape: Shape, cpu: u64, gpu: u64, equal: bool) {
        if self.generation != generation || self.stopped {
            return;
        }
        self.pending = false;
        if !equal {
            self.stop("Mismatch");
            return;
        }
        let Some(t) = self.trials.iter_mut().find(|t| t.shape == shape) else {
            return;
        };
        // The first dispatch can compile a shader, run the adapter self-test
        // and grow buffers. Verify its output, but time only steady-state jobs.
        if !t.warmed {
            t.warmed = true;
            return;
        }
        let (cpu, gpu) = t.observe(cpu, gpu);
        let done = t.count == PAIRS;
        let faster = t.approved;
        self.view.samples += 1;
        // Display medians from one matched class, never a mix of unequal jobs.
        if !self.view.active || faster {
            self.view.cpu_us = cpu.div_ceil(1000);
            self.view.gpu_us = gpu.div_ceil(1000);
        }
        self.view.active |= self.view.mode == AUTO && faster;
        self.view.phase = if self.view.active {
            "GPU active"
        } else if !done {
            "Sampling"
        } else if faster {
            "GPU faster"
        } else {
            "CPU retained"
        };
        if done {
            tracing::info!(
                ?shape,
                cpu_ns = cpu,
                helper_ns = gpu,
                faster,
                mode = self.view.mode,
                "Vice Visor dual GPU: seven matching texture pairs"
            );
        }
    }
}

static RENDERER: OnceLock<(LUID, String)> = OnceLock::new();
static SESSION: LazyLock<Mutex<Session>> = LazyLock::new(|| Mutex::new(Session::default()));
static READY: AtomicBool = AtomicBool::new(false);
static FAILED: AtomicBool = AtomicBool::new(false);

fn session() -> std::sync::MutexGuard<'static, Session> {
    SESSION.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn snapshot() -> Snapshot {
    let mut state = session().view.clone();
    if let Some((_, name)) = RENDERER.get() {
        state.primary.clone_from(name);
    }
    if state.mode == OFF {
        state.phase = "Off";
    }
    state
}

pub fn status() -> String {
    let v = snapshot();
    match v.phase {
        "Off" => "Off. Uses normal texture streaming.".into(),
        "One GPU" => "One GPU detected. Using normal texture streaming.".into(),
        "GPU detile off" => "GPU texture work disabled by LARP_GPU_DETILE.".into(),
        "No helper" => "No verified helper. Using normal texture streaming.".into(),
        "Mismatch" => "Results differed. Helper disabled for this session.".into(),
        "Waiting" => "Waiting for eligible streamed textures.".into(),
        _ if v.samples > 0 => format!(
            "{} | CPU {} us / GPU {} us | {} jobs",
            v.phase,
            v.cpu_us.min(999999),
            v.gpu_us.min(999999),
            v.completed.min(999999999)
        ),
        _ => format!("{} | Normal streaming continues.", v.phase),
    }
}

pub(crate) fn set_renderer(id: LUID, name: &str) {
    if RENDERER.set((id, name.to_owned())).is_ok() {
        probe();
    }
}

pub(crate) fn set_worker(name: &str) {
    session().view.secondary = name.to_owned();
}

pub(crate) fn worker_failed() {
    FAILED.store(true, Ordering::Release);
    READY.store(false, Ordering::Release);
    let mut s = session();
    if s.view.mode != OFF && !s.stopped {
        s.stop("No helper");
    }
}

/// The menu owns persistence. Reapplying a profile must not discard ongoing
/// calibration. Turning off invalidates queued work before returning.
pub fn configure(mode: u8) {
    let mode = match mode {
        TEST | AUTO => mode,
        _ => OFF,
    };
    {
        let mut s = session();
        if s.view.mode == mode {
            return;
        }
        READY.store(false, Ordering::Release);
        s.restart(mode);
    }
    if mode != OFF {
        probe();
    }
}

// Enumerate on a background thread so changing a menu option never waits for DXGI.
fn probe() {
    let Some(&(primary, _)) = RENDERER.get() else {
        return;
    };
    let gen_id = {
        let mut s = session();
        if s.view.mode == OFF || s.view.phase != "Waiting" {
            return;
        }
        if !crate::detile_gpu::enabled() {
            s.stopped = true;
            s.view.phase = "GPU detile off";
            return;
        }
        if FAILED.load(Ordering::Acquire) {
            s.stop("No helper");
            return;
        }
        s.view.phase = "Verifying";
        s.generation
    };
    let started = std::thread::Builder::new()
        .name("visor-gpu-probe".into())
        .spawn(move || {
            let found = arc_compute::has_secondary(primary);
            let mut s = session();
            if s.generation != gen_id || s.stopped {
                return;
            }
            match found {
                Ok(true) => {
                    s.view.phase = "Waiting";
                    READY.store(true, Ordering::Release);
                }
                Ok(false) => {
                    s.stopped = true;
                    s.view.phase = "One GPU";
                    s.view.secondary.clear();
                }
                Err(error) => {
                    tracing::warn!(%error, "Vice Visor dual GPU: adapter query failed");
                    s.stop("No helper");
                }
            }
            tracing::info!(
                mode = s.view.mode,
                phase = s.view.phase,
                "Vice Visor dual GPU"
            );
        });
    if started.is_err() {
        let mut s = session();
        if s.generation == gen_id {
            s.stop("No helper");
        }
    }
}

struct Job {
    generation: u64,
    shape: Shape,
    plan: Plan,
    cpu_ns: u64,
    primary: LUID,
    source: Vec<u8>,
    reference: Vec<u8>,
}

fn nanos(elapsed: Duration) -> u64 {
    elapsed.as_nanos().clamp(1, 60_000_000_000) as u64
}

fn same_rows(a: &[u8], b: &[u8], pitch: usize, width: usize) -> bool {
    !a.is_empty()
        && a.len() == b.len()
        && pitch >= width
        && width != 0
        && a.len().is_multiple_of(pitch)
        && a.chunks_exact(pitch)
            .zip(b.chunks_exact(pitch))
            .all(|(x, y)| x[..width] == y[..width])
}

fn measure(job: Job) {
    {
        let s = session();
        if s.generation != job.generation || s.stopped {
            return;
        }
    }
    let mut output = vec![0; job.reference.len()];
    let start = Instant::now();
    let ok = arc_compute::try_detile(
        &job.plan,
        &job.source,
        &mut output,
        job.shape.pitch,
        job.primary,
    );
    let elapsed = nanos(start.elapsed());
    let equal = ok && same_rows(&output, &job.reference, job.shape.pitch, job.plan.row_bytes);
    let mut s = session();
    if s.generation != job.generation || s.stopped {
        return;
    }
    if !ok {
        s.pending = false;
        s.view.fallbacks += 1;
        return;
    }
    if !equal {
        tracing::warn!("Vice Visor dual GPU: byte comparison failed, retaining original path");
        FAILED.store(true, Ordering::Release);
        READY.store(false, Ordering::Release);
    }
    s.record(job.generation, job.shape, job.cpu_ns, elapsed, equal);
}

fn submit(job: Job) -> bool {
    static CHANNEL: OnceLock<Option<mpsc::SyncSender<Job>>> = OnceLock::new();
    let channel = CHANNEL.get_or_init(|| {
        let (tx, rx) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("visor-gpu-compare".into())
            .spawn(move || {
                for job in rx {
                    measure(job);
                }
            })
            .ok()
            .map(|_| tx)
    });
    match channel.as_ref().map(|tx| tx.try_send(job)) {
        Some(Ok(())) => true,
        Some(Err(mpsc::TrySendError::Full(_))) => false,
        _ => {
            worker_failed();
            false
        }
    }
}

/// Called only from DirectStorage for otherwise CPU-bound parts. In Test and
/// calibration, use CPU output immediately. Never read back from mapped upload
/// memory, and give the worker only an owned copy of one bounded mip.
pub(crate) fn detile(layout: &Layout, tiled: &[u8], part: &Part, linear: &mut [u8]) -> bool {
    if !READY.load(Ordering::Acquire) || !(65536..=MAX_BYTES).contains(&linear.len()) {
        return false;
    }
    let Some(&(primary, _)) = RENDERER.get() else {
        return false;
    };
    let Some(mut plan) = Plan::with_narrow(layout, part.mip, part.slice, tiled.len(), true) else {
        return false;
    };
    let pitch = part.footprint.Footprint.RowPitch as usize;
    let bytes = plan.row_bytes.saturating_mul(plan.rows);
    if !(65536..=MAX_BYTES).contains(&bytes)
        || plan.source.len() > MAX_BYTES
        || plan.rows != part.rows as usize
        || plan.row_bytes > pitch
        || pitch.checked_mul(plan.rows) != Some(linear.len())
    {
        return false;
    }
    let desc = &layout.desc;
    let shape = Shape {
        constants: plan.constants,
        pitch,
        source_bytes: plan.source.len(),
        element: desc.element_bytes,
        block: desc.block,
        swizzle: desc.swizzle.0,
    };
    let (generation, route) = {
        let Ok(mut s) = SESSION.try_lock() else {
            return false;
        };
        (s.generation, s.choose(shape, Instant::now()))
    };
    match route {
        Route::Normal => false,
        Route::Compare => {
            let mut reference = vec![0; linear.len()];
            let start = Instant::now();
            if layout
                .detile(
                    tiled,
                    part.mip,
                    part.slice,
                    &mut reference,
                    pitch,
                    linear.len(),
                )
                .is_err()
            {
                let mut s = session();
                if s.generation == generation {
                    s.pending = false;
                }
                return false;
            }
            let cpu_ns = nanos(start.elapsed());
            for (dst, src) in linear
                .chunks_exact_mut(pitch)
                .zip(reference.chunks_exact(pitch))
            {
                dst[..plan.row_bytes].copy_from_slice(&src[..plan.row_bytes]);
            }
            let source = tiled[plan.source.clone()].to_owned();
            plan.source = 0..source.len();
            if !submit(Job {
                generation,
                shape,
                plan,
                cpu_ns,
                primary,
                source,
                reference,
            }) {
                let mut s = session();
                if s.generation == generation && !s.stopped {
                    s.pending = false;
                    s.view.fallbacks += 1;
                }
            }
            true
        }
        Route::Secondary => {
            let start = Instant::now();
            let done = arc_compute::try_detile(&plan, tiled, linear, pitch, primary);
            let elapsed = nanos(start.elapsed());
            let mut s = session();
            if s.generation == generation && !s.stopped {
                if done {
                    s.view.completed += 1;
                    s.view.bytes += bytes as u64;
                    if let Some(t) = s.trials.iter_mut().find(|t| t.shape == shape) {
                        t.track(elapsed);
                        if !t.approved {
                            s.view.active = s.trials.iter().any(|other| other.approved);
                            if !s.view.active {
                                s.view.phase = "CPU retained";
                            }
                            s.view.fallbacks += 1;
                        }
                    }
                } else {
                    s.view.fallbacks += 1;
                }
            }
            done
        }
    }
}
