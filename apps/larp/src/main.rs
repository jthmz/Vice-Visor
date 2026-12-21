//! `larp`: the command-line front end.
//!
//! Every command reads the user's own files and writes only to stdout or to
//! the user's cache directory (outside the repository).

mod agility;
mod batch_contexts;
mod census;
mod copyback;
mod evidence;
mod first_person_fov;
mod heap_events;
mod hooks;
mod inspect;
mod mips;
mod mods;
mod pieces;
mod rain;
mod record_room;
mod run;
mod shader;
mod subrender;
mod shader_manifest;
mod translate;
mod weather;

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};

/// The optional story plugin receives one confirmed action per request.
#[unsafe(no_mangle)]
pub extern "C" fn ViceVisorPollV1(state: u32, finished: u32, result: i32) -> larp_hle::settings::visor::Request {
    larp_hle::settings::visor::poll(state, finished, result)
}

/// Accept a driver-seat snapshot only for the outstanding Garage request.
#[unsafe(no_mangle)]
pub extern "C" fn ViceVisorRideV1(id: u32, key: u64, style: u32) -> u32 {
    larp_hle::settings::visor::snapshot(id, key, style) as u32
}

/// A zero slot and part start the requested vehicle inspection. Each subsequent
/// observation carries the same request ID, model key and acceleration tune.
#[unsafe(no_mangle)]
pub extern "C" fn ViceVisorInspectV1(id: u32, key: u64, tune: u32, slot: u32, part: u32) -> u32 {
    larp_hle::settings::visor::inspect(id, key, tune, slot, part) as u32
}

/// Live story state, independent of the request queue. Zero power hides F9's driving row.
#[unsafe(no_mangle)]
pub extern "C" fn ViceVisorDriveV1(speed_mps: f32, power: u32, god: u32) {
    larp_gpu::overlay::perf::publish_drive(speed_mps, power);
    larp_hle::settings::visor::publish_protection(god);
}

/// The story plugin owns entity references. Only occupancy and counts reach F10.
#[unsafe(no_mangle)]
pub extern "C" fn ViceVisorSceneV1(bays: u32, live: u32, remaining: u32) {
    larp_hle::settings::visor::publish_scene(bays, live, remaining);
}

/// Report weather ownership and optionally request a short Rain Fix lease.
/// 0 unavailable, 1 free roam, 2 mission/cutscene, 3 free roam with Rain Fix off.
#[unsafe(no_mangle)]
pub extern "C" fn ViceVisorWeatherV1(choice: u32) -> u32 {
    rain::story_weather(choice)
}

/// Read-only coordinates and travel mode for the local Vice Life menu.
#[unsafe(no_mangle)]
pub extern "C" fn ViceVisorLifeV1(x: f32, y: f32, z: f32, mode: u32) {
    larp_hle::settings::visor::publish_life(x, y, z, mode);
}

/// One atomic position and travel sample. Site is 0 unknown, 1 outside, 2 inside.
#[unsafe(no_mangle)]
pub extern "C" fn ViceVisorLifeV2(x: f32, y: f32, z: f32, mode: u32, site: u32) {
    larp_hle::settings::visor::publish_life_site(x, y, z, mode, site);
}

/// Optional, advisory only. Zero queries interest. No coordinates or handles.
#[unsafe(no_mangle)]
pub extern "C" fn ViceVisorRoomHintV1(value: u32) -> u32 {
    larp_hle::settings::visor::room_hint(value)
}

/// No location data. The story plugin keeps its own pins and checks the
/// game map visit before it can act on a deliberately changed marker.
#[unsafe(no_mangle)]
pub extern "C" fn ViceVisorTravelV1(mode: u32, stops: u32, outcome: i32) -> u64 {
    larp_hle::settings::visor::travel_event(mode, stops, outcome)
}

/// Copy one ephemeral, fixed-size pose. No entity handle, path or mesh data
/// crosses the plugin boundary.
///
/// # Safety
/// For operations 2 and 3 the caller must provide a readable Sample for the
/// duration of this call. Other operations must pass null and zero.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ViceVisorBikeV1(
    command: u32, id: u32, generation: u32,
    data: *const larp_gpu::emoto::Sample, bytes: u32,
) -> u32 {
    use larp_gpu::emoto::{self, Bike, Sample};
    let Some(bike) = Bike::from_id(id) else { return 0 };
    if !emoto::enabled() || command > 5 || generation == 0
        || (command <= 1 && !larp_hle::settings::visor::bike_requested(generation, bike))
    {
        return 0;
    }
    let sample = if matches!(command, 2 | 3) {
        if data.is_null() || bytes as usize != size_of::<Sample>() {
            return 0;
        }
        // SAFETY: matching Vice Visor plugin keeps the 112-byte sample on its
        // stack until return. All fields are plain f32, copied exactly once.
        Some(unsafe { data.read_unaligned() })
    } else if data.is_null() && bytes == 0 {
        None
    } else {
        return 0;
    };
    emoto::publish(command, bike, generation, sample.map(Into::into))
}

/// Optional wheel travel and road calibration for the private bike lab.
///
/// # Safety
/// Commands 2 and 3 require a readable 124-byte V2 pose, including the
/// original 112-byte prefix. All other commands require null and zero.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ViceVisorBikeV2(
    command: u32, id: u32, generation: u32,
    data: *const larp_gpu::emoto::SampleV2, bytes: u32,
) -> u32 {
    use larp_gpu::emoto::{self, Bike, SampleV2};
    if !matches!(command, 2 | 3) {
        if !data.is_null() || bytes != 0 { return 0; }
        // SAFETY: V1 has identical control operations, with no payload.
        return unsafe { ViceVisorBikeV1(command, id, generation, std::ptr::null(), 0) };
    }
    let Some(bike) = Bike::from_id(id) else { return 0 };
    if !emoto::enabled() || generation == 0 || data.is_null() || bytes as usize != size_of::<SampleV2>() {
        return 0;
    }
    // SAFETY: the V2 caller supplies a plain f32 record valid through return.
    let sample = unsafe { data.read_unaligned() };
    emoto::publish(command, bike, generation, Some(sample))
}

/// Optional contact and road slope for the private bike lab.
///
/// # Safety
/// Operations 2 and 3 need a readable 132-byte V3 sample for this call.
/// All other operations require null and zero.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ViceVisorBikeV3(
    command: u32, id: u32, generation: u32,
    data: *const larp_gpu::emoto::SampleV3, bytes: u32,
) -> u32 {
    use larp_gpu::emoto::{self, Bike, SampleV3};
    if !matches!(command, 2 | 3) {
        if !data.is_null() || bytes != 0 { return 0; }
        // SAFETY: V1 has identical control operations and no payload.
        return unsafe { ViceVisorBikeV1(command, id, generation, std::ptr::null(), 0) };
    }
    let Some(bike) = Bike::from_id(id) else { return 0 };
    if !emoto::enabled() || generation == 0 || data.is_null() || bytes as usize != size_of::<SampleV3>() {
        return 0;
    }
    // SAFETY: only plain floats. The plugin keeps its stack record alive through return.
    let sample = unsafe { data.read_unaligned() };
    emoto::publish_road(command, bike, generation, sample)
}

/// V4 accepts paired road samples while riding. The structure is unchanged.
/// The distinct entry point stops a new plugin from sending fast samples
/// to an older V3 runner that would reject the whole pose above 4 m/s.
///
/// # Safety
/// Same payload and lifetime requirements as ViceVisorBikeV3.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ViceVisorBikeV4(
    command: u32, id: u32, generation: u32,
    data: *const larp_gpu::emoto::SampleV3, bytes: u32,
) -> u32 {
    // SAFETY: V4 uses the V3 layout without retaining any pointers.
    unsafe { ViceVisorBikeV3(command, id, generation, data, bytes) }
}

/// V5 adds optional local time and direct light strength to a V4 road pose.
///
/// # Safety
/// Operations 2, 3 and 7 require a readable 140-byte V5 sample through return.
/// Control operations take null and zero as in V1.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ViceVisorBikeV5(
    command: u32, id: u32, generation: u32,
    data: *const larp_gpu::emoto::SampleV5, bytes: u32,
) -> u32 {
    use larp_gpu::emoto::{self, Bike, SampleV5};
    // 9 is a one-pose brake signal. 10 negotiates explicit command 8
    // receipts at bind time. 11 marks only the next Ember pose as damaged.
    // Older V5 runners reject unknown controls through V1.
    // 12 consumes a one-shot diagnostic request in a private replay session.
    if matches!(command, 6 | 8 | 9 | 10 | 11 | 12) {
        let Some(bike) = Bike::from_id(id) else { return 0 };
        if !emoto::enabled() || generation == 0 || !data.is_null() || bytes != 0 { return 0; }
        if command == 12 { return emoto::take_chain_test(bike, generation); }
        if command == 11 { return emoto::chain_signal(bike, generation); }
        if command == 10 { return emoto::require_mask_receipts(bike, generation); }
        if command == 9 { return emoto::brake_signal(bike, generation); }
        if command == 8 { return emoto::suppressed(bike, generation); }
        return emoto::axle_offsets(bike, generation);
    }
    if !matches!(command, 2 | 3 | 7) {
        if !data.is_null() || bytes != 0 { return 0; }
        // SAFETY: no payload on the shared control path.
        return unsafe { ViceVisorBikeV1(command, id, generation, std::ptr::null(), 0) };
    }
    let Some(bike) = Bike::from_id(id) else { return 0 };
    if !emoto::enabled() || generation == 0 || data.is_null() || bytes as usize != size_of::<SampleV5>() {
        return 0;
    }
    // SAFETY: scalar fields only, copied before the caller releases its sample.
    let sample = unsafe { data.read_unaligned() };
    if command == 7 { return emoto::photo_camera(bike, generation, sample.road.v2.pose); }
    emoto::publish_daylight(command, bike, generation, sample)
}

/// The offline lineup's three pairs of world-space tread positions.
/// No native handles cross the boundary and this never changes a vehicle.
///
/// # Safety
/// For op 1, data must be writable for 72 bytes until return. For op 2
/// it must contain six readable XYZ triples with sampled ground heights.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ViceVisorLineupV1(
    op: u32, generation: u32, data: *mut f32, bytes: u32,
) -> u32 {
    use larp_gpu::emoto::{self, terrain};
    if !emoto::enabled() || generation == 0 || data.is_null()
        || bytes as usize != size_of::<terrain::Points>() { return 0; }
    let buf = data.cast::<terrain::Points>();
    match op {
        1 => {
            let Some(points) = terrain::request(generation) else { return 0; };
            // SAFETY: fixed-size copy into the caller-provided output buffer.
            unsafe { buf.write_unaligned(points); }
            1
        }
        // SAFETY: fixed-size copy of the caller's returned float array.
        2 => u32::from(terrain::accept(generation, unsafe { buf.read_unaligned() })),
        _ => 0,
    }
}

/// Optional additive footboard for the verified FAN-E rider. A nonzero
/// response only acknowledges a sample. The stock scooter stays visible.
///
/// # Safety
/// Provide a readable 124-byte SampleV2 for this call, including a measured
/// local road height, or pass null and zero on release.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ViceVisorFanDeckV1(
    data: *const larp_gpu::emoto::SampleV2, bytes: u32,
) -> u32 {
    use larp_gpu::emoto::{SampleV2, deck};
    if data.is_null() || bytes as usize != size_of::<SampleV2>() {
        deck::publish(None);
        return 0;
    }
    // SAFETY: the plugin keeps its plain f32 stack record alive until return.
    deck::publish(Some(unsafe { data.read_unaligned() })) as u32
}

/// Pilot demand for the Boomazoom. Pull back to climb (+1), push to dive
/// (-1). A stale or captured input reports 2, distinct from level flight.
#[unsafe(no_mangle)]
pub extern "C" fn ViceVisorJetPitchV1() -> f32 {
    larp_hle::modules::gameinput::jet_pitch().unwrap_or(2.0)
}

/// Rider-only Boomazoom pods. Separate from the FAN-E ground calibration.
///
/// # Safety
/// Supply a readable 112-byte pose until return, or null and zero on release.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ViceVisorScooterJetsV1(
    data: *const larp_gpu::emoto::Sample, bytes: u32, thrust: f32,
) -> u32 {
    use larp_gpu::emoto::{Sample, deck};
    let pose = if !data.is_null() && bytes as usize == size_of::<Sample>() {
        // SAFETY: the plugin owns the plain f32 record through this call.
        Some(unsafe { data.read_unaligned() })
    } else {
        None
    };
    deck::publish_jets(pose, thrust) as u32
}

/// The same 112 bytes as V1, but the body is the current physics sample.
/// The lens still describes the last completed picture.
///
/// # Safety
/// Supply a readable 112-byte pose until return, or null and zero on release.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ViceVisorScooterJetsV2(
    data: *const larp_gpu::emoto::Sample, bytes: u32, thrust: f32,
) -> u32 {
    use larp_gpu::emoto::{Sample, deck};
    let pose = if !data.is_null() && bytes as usize == size_of::<Sample>() {
        // SAFETY: the plugin owns the plain f32 record through this call.
        Some(unsafe { data.read_unaligned() })
    } else {
        None
    };
    deck::publish_current_jets(pose, thrust) as u32
}

/// Version 1 of the optional renderer refresh contract used by Modmee.
/// The editor owns the edit. Only the renderer can refresh its cached copies.
#[unsafe(no_mangle)]
pub extern "system" fn larp_refresh_version() -> u32 {
    1
}

/// A zero result asks the caller to retry once the streamed buffer is ready.
/// Never retain an address from a previous character or read an arbitrary pointer.
#[unsafe(no_mangle)]
pub extern "system" fn larp_refresh(memory: usize, bytes: usize) -> u32 {
    larp_gpu::streamed::refresh(memory, bytes) as u32
}

/// The process's allocator: mimalloc v3 (3.3.2), whose per-thread heaps
/// keep the translation workers and the recording threads from queueing on
/// the system heap's locks. Only Rust's global allocator goes through
/// mimalloc; the title's CRT `malloc`, `XMemVirtualAlloc`, D3D12 and the
/// driver keep the system's heaps and `VirtualAlloc`.
#[cfg(not(feature = "diagnostics"))]
#[global_allocator]
static HEAP: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[cfg(feature = "diagnostics")]
#[global_allocator]
static HEAP: larp_gpu::Counting<mimalloc::MiMalloc> = larp_gpu::Counting(mimalloc::MiMalloc);

/// mimalloc commit tuning, from DarlingLucia `03ad2d8` (on the MiniXS
/// v2.1 base): purge freed pages after 200 ms instead of v3's 1000 ms and
/// commit page memory on demand, part of the lower commit charge of
/// DarlingLucia's v2.1.1 low-spec preset. Enum ids of `mi_option_e` in the mimalloc v3 the
/// `mimalloc` 0.1.52 / `libmimalloc-sys` 0.1.49 crates build (their default;
/// no `v2` feature here), checked against `c_src/mimalloc/v3/include/mimalloc.h`:
/// `mi_option_purge_delay` = 15, `mi_option_page_commit_on_demand` = 40.
/// Recheck both when bumping `libmimalloc-sys` (v2 has no
/// `page_commit_on_demand`; its option list ends at 38).
#[cfg(windows)]
const MI_OPTION_PURGE_DELAY: i32 = 15;
#[cfg(windows)]
const MI_OPTION_PAGE_COMMIT_ON_DEMAND: i32 = 40;

#[cfg(windows)]
unsafe extern "C" {
    // Exported by the mimalloc library the `mimalloc` crate links (without
    // its `extended` feature the binding is not re-exported).
    fn mi_option_set_default(option: i32, value: std::ffi::c_long);
}

/// Sets mimalloc's defaults (DarlingLucia / MiniXS tuning above). Defaults
/// only: a `MIMALLOC_PURGE_DELAY` / `MIMALLOC_PAGE_COMMIT_ON_DEMAND`
/// environment variable marks its option initialised and still wins.
#[cfg(windows)]
fn tune_allocator() {
    // SAFETY: writes mimalloc's option table for valid v3 option ids only.
    unsafe {
        mi_option_set_default(MI_OPTION_PURGE_DELAY, 200);
        mi_option_set_default(MI_OPTION_PAGE_COMMIT_ON_DEMAND, 1);
    }
}

/// The build's identity (`build.rs` `build_id`), kept in the executable as
/// `VODKA-BUILD-ID:<id>;` for the release script to check and logged at start.
#[used]
static BUILD_ID: &str = concat!("VODKA-BUILD-ID:", env!("VODKA_BUILD_ID"), ";VODKA-ENGINE:", env!("CARGO_PKG_VERSION"), ";");

#[derive(Parser)]
#[command(
    name = "vodka",
    version,
    about = "VODKA - Run an Xbox Series title natively on Windows"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Replay a private descriptor table trace on the CPU with the title closed.
    #[cfg(feature = "replay")]
    ReplayTables {
        /// Complete .vkt captured with LARP_TABLE_REPLAY_CAPTURE.
        capture: PathBuf,
        /// New directory for the verification report and timing samples.
        #[arg(long)]
        out: PathBuf,
        /// Even number of four-slot control blocks, from 2 through 64.
        #[arg(long, default_value_t = 12)]
        iterations: u32,
        /// Number of worker threads across independent recorded lanes.
        #[arg(long, default_value_t = 1)]
        workers: usize,
    },
    /// Replay one private HDR sharpening capture without starting the title.
    #[cfg(feature = "replay")]
    Replay {
        /// A complete .vkr captured with LARP_REPLAY_CAPTURE.
        capture: PathBuf,
        /// New directory for raw samples, metadata and HLSL.
        #[arg(long)]
        out: PathBuf,
        /// Trusted local compute DXIL. Defaults to the tiled version of the same shader.
        #[arg(long)]
        candidate: Option<PathBuf>,
        /// Even number of ABBA/BAAB blocks in each of A/A and A/B.
        #[arg(long, default_value_t = 24)]
        blocks: u32,
    },
    /// Summarise one PE image: headers, sections, imports, TLS, build id.
    Inspect {
        file: PathBuf,
        /// List every imported function.
        #[arg(long)]
        imports: bool,
        /// List every exported function.
        #[arg(long)]
        exports: bool,
    },
    /// Aggregate the imports of every PE image under the given paths and
    /// show which ones our runtime covers. Defaults to the game directory
    /// (`LARP_GAME_DIR`).
    Census {
        paths: Vec<PathBuf>,
        /// Do not count host pass-through as covered.
        #[arg(long)]
        strict: bool,
        /// List every missing `dll!function`, most used first.
        #[arg(long)]
        missing: bool,
    },
    /// List the `dll!export` pairs an import library describes.
    LibExports {
        lib: PathBuf,
        /// List every export, not just per-DLL counts.
        #[arg(long)]
        list: bool,
    },
    /// Find shader containers in files or directories (also inside engine
    /// archives, if uncompressed) and report their layout.
    ShaderInfo {
        paths: Vec<PathBuf>,
        /// Print one line per container found.
        #[arg(long)]
        verbose: bool,
        /// Also list the decoded native instructions (implies --verbose).
        #[arg(long)]
        disasm: bool,
    },
    /// Run every shader found (containers, SGD5 files) through the
    /// translator and report what it cannot handle yet.
    Translate {
        paths: Vec<PathBuf>,
        /// Measure original translations without loading replacements or a device.
        #[arg(long, requires = "profile", conflicts_with_all = ["pipelines", "list"])]
        digests: Option<PathBuf>,
        #[arg(long, requires = "digests", conflicts_with_all = ["pipelines", "list"])]
        profile: Option<String>,
        #[arg(long, hide = true, requires = "digests")]
        promoted_only: bool,
        #[arg(long, hide = true, requires = "digests")]
        reverse: bool,
        /// Check emitted DXIL with dxil.dll's validator (`LARP_DXIL`,
        /// else the newest Windows SDK's).
        #[arg(long)]
        validate: bool,
        /// Also create a host D3D12 pipeline for each emitted shader.
        #[arg(long)]
        pipelines: bool,
        /// Print one line per program and outcome.
        #[arg(long)]
        list: bool,
        /// Worker threads (default: every logical core; with --pipelines
        /// 3/4 of them, 2 to 24, fewer on low commit headroom).
        #[arg(long)]
        jobs: Option<usize>,
    },
    /// Generate and check all release translation profiles in isolated workers.
    ShaderManifest {
        paths: Vec<PathBuf>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        check: bool,
        #[arg(long)]
        jobs: Option<usize>,
        /// Reuse successful DXIL checks across runs in a trusted local file
        /// (defaults to LARP_DXIL_VALIDATE_CACHE, otherwise this run only).
        #[arg(long, value_name = "PATH", conflicts_with = "worker")]
        validation_cache: Option<PathBuf>,
        #[arg(long, hide = true)]
        worker: Option<String>,
        #[arg(long, hide = true, requires = "worker")]
        validated_cache: Option<PathBuf>,
    },
    /// Verify the embedded translation manifest and optionally compare a prior set.
    ShaderKey {
        #[arg(long)]
        diff: Option<PathBuf>,
        #[arg(long, requires = "diff")]
        require_equal: bool,
    },
    /// Pre-warm the gameplay disk shader cache (`LARP_CACHE_DIR/shaders`)
    /// using the exact same host device limits and cache key as `vodka run`.
    PrepareShaders {
        paths: Vec<PathBuf>,
        /// Match the console selected for gameplay.
        #[arg(long, value_enum, default_value_t = Console::SeriesX)]
        console: Console,
        /// Also warm host D3D12 pipelines for each translated shader (alias for full).
        #[arg(long, conflicts_with = "prepare_mode")]
        pipelines: bool,
        /// Choose offline preparation. Without either flag, only translate shaders.
        #[arg(long, value_enum)]
        prepare_mode: Option<translate::PrepareMode>,
        /// Worker threads. Pipeline checks default to 3/4 of logical CPUs,
        /// capped at 24 (8 on AMD). Low memory can reduce concurrency.
        #[arg(long)]
        jobs: Option<usize>,
    },
    /// Prepare, map and bind a title executable; with --execute, run it.
    Run {
        exe: PathBuf,
        /// What unimplemented imports do when called.
        #[arg(long, value_enum, default_value_t = Unimplemented::Trap)]
        unimplemented: Unimplemented,
        /// Disable host pass-through (everything must be implemented by us).
        #[arg(long)]
        strict: bool,
        /// Actually start the title. Without it, stop after binding.
        #[arg(long)]
        execute: bool,
        /// The console model the title sees (device type, memory).
        #[arg(long, value_enum, default_value_t = Console::SeriesX)]
        console: Console,
        /// Target in MB for lowering texture and geometry category budgets,
        /// relative to the console's streaming pool. The native total pool
        /// stays available for required loads. The title drops levels to fit
        /// the category targets.
        #[arg(long, value_name = "MB")]
        stream_budget: Option<u64>,
        /// The budget of the card's memory the layer goes by, in MB, in
        /// place of the system's where it is lower: for a card other
        /// programs share, or to run as a smaller card.
        #[arg(long, value_name = "MB")]
        card_budget: Option<u64>,
        /// Arguments for the title, after `--` (it reads the whole command
        /// line; a title that relaunches itself passes some).
        #[arg(last = true)]
        title_args: Vec<String>,
    },
    /// Show the paths the environment gives (`LARP_GAME_DIR`,
    /// `LARP_CACHE_DIR`, `LARP_DATA_DIR`) and check them.
    Config,
    /// Configure the NVIDIA shader heap for VODKA.
    /// Returns 0 on success, 1 on failure, 2 if administrator rights are
    /// required, or 3 if no NVIDIA driver settings are available.
    // VILauncher reports the hyphenated spelling (#668).
    #[command(visible_alias = "nv-profile")]
    Nvprofile,
}

#[derive(Clone, Copy, ValueEnum)]
enum Unimplemented {
    Trap,
    Zero,
}

#[derive(Clone, Copy, ValueEnum)]
enum Console {
    SeriesX,
    SeriesS,
}

fn main() -> Result<()> {
    #[cfg(windows)]
    tune_allocator();
    larp_core::logging::init();
    struct LogFlushGuard;
    impl Drop for LogFlushGuard {
        fn drop(&mut self) {
            larp_core::logging::flush();
        }
    }
    let _log_flush = LogFlushGuard;
    // The baseline launcher inspects this marker before starting a v3 binary
    // on older CPUs. Leave custom builds targeting a lower baseline alone.
    #[cfg(all(
        target_arch = "x86_64",
        target_feature = "avx2",
        target_feature = "bmi1",
        target_feature = "bmi2",
        target_feature = "f16c",
        target_feature = "fma",
        target_feature = "lzcnt",
        target_feature = "movbe",
        target_feature = "popcnt",
        target_feature = "sse4.2",
        target_feature = "cmpxchg16b",
    ))]
    std::hint::black_box("VODKA-CPU:x86-64-v3;");
    // Logs the whole marker so link-time optimisation cannot drop its text.
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        build = std::hint::black_box(BUILD_ID),
        "vodka build"
    );
    larp_tracy::thread_name("larp-main");
    larp_tracy::wait_for_profiler();
    let cli = Cli::try_parse().unwrap_or_else(|error| {
        larp_core::logging::flush();
        error.exit()
    });
    match cli.command {
        #[cfg(feature = "replay")]
        Command::ReplayTables { capture, out, iterations, workers } => {
            larp_gpu::tablefill::replay::run(&capture, &out, iterations, workers)
                .map_err(anyhow::Error::msg)
        }
        #[cfg(feature = "replay")]
        Command::Replay { capture, out, candidate, blocks } => {
            larp_gpu::sharpen::replay::run(&capture, &out, candidate.as_deref(), blocks)
                .map_err(anyhow::Error::msg)
        }
        Command::Inspect {
            file,
            imports,
            exports,
        } => inspect::run(&file, imports, exports),
        Command::Census {
            paths,
            strict,
            missing,
        } => census::run(paths, strict, missing),
        Command::LibExports { lib, list } => inspect::lib_exports(&lib, list),
        Command::ShaderInfo {
            paths,
            verbose,
            disasm,
        } => shader::run(paths, verbose || disasm, disasm),
        Command::Translate {
            paths,
            digests,
            profile,
            promoted_only,
            reverse,
            validate,
            pipelines,
            list,
            jobs,
        } => {
            if let (Some(out), Some(profile)) = (digests, profile) {
                let options = translate::digests::CollectOptions {
                    validated_cache: None,
                    validate,
                    jobs: jobs.unwrap_or_else(|| {
                        std::thread::available_parallelism().map_or(4, usize::from)
                    }),
                    promoted_only,
                    reverse,
                };
                return translate::digests::run(paths, &out, &profile, options);
            }
            // `LARP_VIEW_LIMIT=<null slot>`: translate as on a host whose view heap is capped
            // there, with the end of the title's slots that follows from it.
            if let Some(n) = std::env::var("LARP_VIEW_LIMIT").ok().and_then(|v| v.parse().ok()) {
                larp_hle::translate_as_host(n);
            }
            if pipelines {
                larp_loader::report_unhandled_crashes();
            }
            translate::run(paths, validate, pipelines, list, jobs)
        }
        Command::ShaderManifest { paths, out, check, jobs, validation_cache, worker, validated_cache } => {
            if let Some(profile) = worker {
                anyhow::ensure!(check, "worker requires --check");
                return shader_manifest::check_profile(
                    &paths,
                    &profile,
                    jobs.unwrap_or(2),
                    &out,
                    validated_cache.as_deref(),
                )
                .map(|_| ());
            }
            let validation_cache = validation_cache.or_else(|| {
                std::env::var_os("LARP_DXIL_VALIDATE_CACHE")
                    .filter(|path| !path.is_empty())
                    .map(PathBuf::from)
            });
            shader_manifest::run(paths, out, check, jobs, validation_cache)
        }
        Command::ShaderKey { diff, require_equal } => shader_manifest::key(diff, require_equal),
        Command::PrepareShaders {
            paths,
            console,
            pipelines,
            prepare_mode,
            jobs,
        } => {
            use translate::PrepareMode;
            // Include the faulting module in the launcher's current-run diagnostics.
            larp_loader::report_unhandled_crashes();
            let mode = prepare_mode.unwrap_or(if pipelines { PrepareMode::Full } else { PrepareMode::Fast });
            if matches!(console, Console::SeriesS) {
                larp_gpu::console::set(larp_gpu::console::Console::SeriesS);
            }
            translate::prepare_shaders(paths, mode, jobs)
        }
        Command::Run {
            exe,
            unimplemented,
            strict,
            execute,
            console,
            stream_budget,
            card_budget,
            title_args,
        } => {
            // Mods load before the title is mapped and started, as LarpCity's do.
            if execute {
                larp_gpu::emoto::set_pause_source(larp_hle::mouselook::story_menu_paused);
                larp_gpu::emoto::set_story_clock(larp_hle::mouselook::story_clock_ms);
                larp_gpu::emoto::load_lab();
                mods::start_ultrawide(exe.parent());
                mods::load_mods();
            }
            run::run(&exe, unimplemented, strict, execute, console, stream_budget, card_budget, &title_args)
        }
        Command::Config => show_config(),
        Command::Nvprofile => {
            let status = larp_hle::nvprofile::command();
            larp_core::logging::flush();
            std::process::exit(status)
        }
    }
}

fn show_config() -> Result<()> {
    let cfg = larp_core::Config::load()?;
    let game = match &cfg.game_dir {
        Some(p) if p.exists() => format!("{}", p.display()),
        Some(p) => format!("{}  (does not exist)", p.display()),
        None => "(not set)".to_owned(),
    };
    println!("game_dir    : {game}");
    println!("cache_dir   : {}", cfg.cache_dir.display());
    println!("data_dir    : {}", cfg.data_dir.display());
    for p in cfg.game_dir.iter().chain([&cfg.cache_dir, &cfg.data_dir]) {
        if let Err(e) = larp_core::ensure_outside_repo(p) {
            println!("POLICY VIOLATION: {e}");
        }
    }
    Ok(())
}

/// Paths given on the command line, or the game directory (`LARP_GAME_DIR`).
pub(crate) fn default_paths(paths: Vec<PathBuf>) -> Result<Vec<PathBuf>> {
    if !paths.is_empty() {
        return Ok(paths);
    }
    let game = larp_core::Config::load()?.game_dir;
    anyhow::ensure!(game.is_some(), "no paths given and LARP_GAME_DIR is not set");
    Ok(game.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::error::ErrorKind;

    #[test]
    fn digest_flags_are_paired() {
        for args in [
            vec!["vodka", "translate", "--profile", "amd"],
            vec!["vodka", "translate", "--promoted-only"],
            vec!["vodka", "translate", "--reverse"],
            vec!["vodka", "translate", "--digests", "out"],
            vec!["vodka", "translate", "--digests", "out", "--profile", "amd", "--list"],
            vec!["vodka", "translate", "--digests", "out", "--profile", "amd", "--pipelines"],
            vec!["vodka", "shader-key", "--require-equal"],
        ] {
            assert!(Cli::try_parse_from(args).is_err());
        }
        let args = ["vodka", "translate", "--digests", "out", "--profile", "amd"];
        assert!(matches!(Cli::try_parse_from(args).unwrap().command, Command::Translate {
            promoted_only: false, reverse: false, ..
        }));
        let child = Cli::try_parse_from(args.into_iter().chain(["--promoted-only", "--reverse"])).unwrap();
        assert!(matches!(child.command, Command::Translate {
            promoted_only: true, reverse: true, validate: false, ..
        }));
    }

    #[test]
    fn legacy_translate_dispatch_is_unchanged() {
        let cli = Cli::try_parse_from(["vodka", "translate", "--list", "--pipelines"]).unwrap();
        assert!(matches!(cli.command, Command::Translate {
            digests: None, profile: None, list: true, pipelines: true, ..
        }));
    }

    #[test]
    fn nvprofile_answers_to_nv_profile_too() {
        for name in ["nvprofile", "nv-profile"] {
            let cli = Cli::try_parse_from(["vodka", name]).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(matches!(cli.command, Command::Nvprofile), "{name}");
            let help = Cli::try_parse_from(["vodka", name, "--help"]).err().expect("subcommand help");
            assert_eq!(help.kind(), ErrorKind::DisplayHelp, "{name}");
            assert!(help.to_string().contains("VODKA"), "{help}");
        }
        assert!(Cli::try_parse_from(["vodka", "nv_profile"]).is_err());
    }

    #[test]
    fn nvprofile_alias_is_visible_in_help() {
        let help = Cli::try_parse_from(["vodka", "--help"]).err().expect("top-level help");
        assert_eq!(help.kind(), ErrorKind::DisplayHelp);
        let text = help.to_string();
        assert!(text.split_whitespace().any(|word| word == "nvprofile"), "{text}");
        assert!(text.contains("nv-profile"), "{text}");
    }
}
