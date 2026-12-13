//! Optional session cache for read-only DirectStorage files. The first 3 GiB
//! remain available to the normal zlib cache and streaming page pool. Only
//! completed reads are retained. Never keep a title address or a file handle.
use super::{BCPACK, File, Instance, MEMORY_SOURCE, Request, ZLIB};
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

const MIB: usize = 1 << 20;
const GIB: usize = 1024 * MIB;
const LANES: usize = 64;
const MAX_RECORD: usize = 16 * MIB;
const ENTRY_LIMIT: usize = 65536;
const BATCH: usize = 64;

static REQUESTED: AtomicUsize = AtomicUsize::new(0);
static ALLOWED: AtomicUsize = AtomicUsize::new(0);
static USED: AtomicUsize = AtomicUsize::new(0);
static REUSED: AtomicU64 = AtomicU64::new(0);
static HITS: AtomicU64 = AtomicU64::new(0);
static READS: AtomicU64 = AtomicU64::new(0);
static BANK: OnceLock<[Mutex<Lane>; LANES]> = OnceLock::new();

// Track recent capacity evictions by identity only. Seeing one again
// provides stronger evidence for more space than occupancy alone.
static RETURNED: AtomicU64 = AtomicU64::new(0);
static GENERATION: AtomicU64 = AtomicU64::new(0);
static BASELINE: Mutex<Option<(std::time::Instant, u64, u64, u64)>> = Mutex::new(None);

fn recommendation(
    preset: usize,
    used: usize,
    cap: usize,
    free: usize,
    reads: u64,
    hits: u64,
    returned: u64,
    seconds: u64,
) -> String {
    if cap < preset {
        return "Host RAM limited".into();
    }
    if seconds < 30 || reads < 256 {
        return "Sampling...".into();
    }
    let current = preset / GIB + 3;
    let next = current * 2;
    let lower = current / 2;
    // Do not extrapolate a capacity gain from first-time reads.
    if used >= preset * 9 / 10 && returned >= 16 && returned >= reads / 50 && next <= 128 {
        if free >= (16 + current) * GIB {
            return format!("Try {next} GiB");
        }
        return "Keep RAM free".into();
    }
    if seconds >= 120
        && lower >= 16
        && returned == 0
        && hits >= 32
        && used < (lower - 3) * GIB * 3 / 4
    {
        return format!("Try {lower} GiB");
    }
    if hits == 0 && returned == 0 {
        return "No reuse yet".into();
    }
    format!("Keep {current} GiB")
}

fn hint() -> Option<String> {
    let requested = REQUESTED.load(Relaxed);
    if requested == 0 {
        return None;
    }
    if !larp_gpu::cardmem::ram_cache_active() {
        return Some("Paused".into());
    }
    let (at, reads, hits, returned) = (*BASELINE.lock().unwrap_or_else(|e| e.into_inner()))?;
    Some(recommendation(
        requested,
        USED.load(Relaxed),
        limit(),
        available().unwrap_or(0),
        READS.load(Relaxed).saturating_sub(reads),
        HITS.load(Relaxed).saturating_sub(hits),
        RETURNED.load(Relaxed).saturating_sub(returned),
        at.elapsed().as_secs(),
    ))
}

fn preset(value: u8) -> (u8, usize) {
    match value {
        1 | 2 => (value, 0),
        16 | 17 | 32 | 33 | 64 | 65 | 128 | 129 => {
            (1 + (value & 1), (usize::from(value & !1) - 3) * GIB)
        }
        _ => (0, 0),
    }
}

pub(crate) fn configure(value: u8) {
    let (mode, bytes) = preset(value);
    static PRESET: AtomicUsize = AtomicUsize::new(0);
    larp_gpu::cardmem::ask_ram_assist(mode);
    if PRESET.swap(value as usize, Relaxed) == value as usize {
        return;
    }
    REQUESTED.store(bytes, Relaxed);
    GENERATION.fetch_add(1, Relaxed);
    *BASELINE.lock().unwrap_or_else(|e| e.into_inner()) = Some((
        std::time::Instant::now(),
        READS.load(Relaxed),
        HITS.load(Relaxed),
        RETURNED.load(Relaxed),
    ));
    larp_gpu::overlay::perf::archive_preset_changed(hint);
    tracing::info!(archive_gib = bytes / GIB, "RAM assist archive cache");
    if bytes != 0 {
        static STARTED: OnceLock<bool> = OnceLock::new();
        STARTED.get_or_init(|| {
            let result = std::thread::Builder::new()
                .name("RAM cache trim".into())
                .spawn(maintain);
            if let Err(error) = result {
                tracing::warn!(%error, "RAM assist archive cache unavailable");
                return false;
            }
            true
        });
    }
}

pub(crate) fn status() -> String {
    let normal = larp_gpu::cardmem::ram_assist_status(super::inflate_cache::reused_mb());
    if REQUESTED.load(Relaxed) == 0 || !larp_gpu::cardmem::ram_cache_active() {
        return normal;
    }
    let cap = limit() / MIB;
    if cap == 0 {
        return "Archive cache waiting for memory. Base cache active.".into();
    }
    let used = USED.load(Relaxed) / MIB;
    let reused = REUSED.load(Relaxed) >> 20;
    let rate = HITS.load(Relaxed).saturating_mul(100) / READS.load(Relaxed).max(1);
    format!("Files {used}/{cap} MiB | {rate}% hits | {reused} MiB reused this run")
}

// Recheck host headroom independently of the render loop during long loads.
// Allow at most half the spare bytes above the floor between checks.
fn available() -> Option<usize> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut m = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: a sized, writable memory status structure.
    (unsafe { GlobalMemoryStatusEx(&mut m) } != 0)
        .then_some(m.ullAvailPhys.min(m.ullAvailPageFile) as usize)
}

fn ceiling(wanted: usize, used: usize, free: Option<usize>) -> usize {
    let Some(free) = free.filter(|v| *v >= 12 * GIB) else {
        return 0;
    };
    wanted.min(used.saturating_add((free - 12 * GIB) / 2))
}

fn limit() -> usize {
    if larp_gpu::cardmem::ram_cache_active() {
        REQUESTED.load(Relaxed).min(ALLOWED.load(Relaxed))
    } else {
        0
    }
}

fn maintain() {
    let mut tick = 0u32;
    loop {
        let wanted = REQUESTED.load(Relaxed);
        let used = USED.load(Relaxed);
        if wanted == 0 && used == 0 {
            ALLOWED.store(0, Relaxed);
            std::thread::sleep(Duration::from_millis(250));
            continue;
        }
        ALLOWED.store(ceiling(wanted, used, available()), Relaxed);
        let cap = limit();
        if tick.is_multiple_of(120) {
            tracing::info!(
                file_cap_mib = cap / MIB,
                file_used_mib = used / MIB,
                file_reused_mib = REUSED.load(Relaxed) >> 20,
                hits = HITS.load(Relaxed),
                requests = READS.load(Relaxed),
                "RAM assist archive stats"
            );
        }
        tick = tick.wrapping_add(1);
        if let Some(bank) = BANK.get() {
            for lane in bank {
                loop {
                    let target = limit() / LANES;
                    let mut retired = Vec::new();
                    {
                        let mut lane = lane.lock().unwrap_or_else(|e| e.into_inner());
                        if lane.used <= target {
                            break;
                        }
                        let before = lane.used;
                        lane.trim(target, false, &mut retired);
                        USED.fetch_sub(before - lane.used, Relaxed);
                    }
                    // Destructors and large frees never run under the lane lock.
                    drop(retired);
                    std::thread::yield_now();
                }
            }
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) struct Key {
    generation: u64,
    offset: u64,
    input: u32,
    output: u32,
    intermediate: u32,
    options: u64,
}

pub(super) fn key(r: &Request) -> Option<Key> {
    if REQUESTED.load(Relaxed) == 0
        || limit() == 0
        || r.options & MEMORY_SOURCE != 0
        || r.source.is_null()
        || r.source_size == 0
        || super::store::check()
    {
        return None;
    }
    // Manual zlib limits continue to control all ordinary zlib requests.
    if r.options == ZLIB {
        static MANUAL: OnceLock<bool> = OnceLock::new();
        if *MANUAL.get_or_init(|| {
            std::env::var("LARP_INFLATE_CACHE_MB").is_ok_and(|v| v.parse::<usize>().is_ok())
        }) {
            return None;
        }
    }
    let len = if r.options == 0 {
        r.source_size
    } else {
        r.destination_size
    } as usize;
    if !(4096..=MAX_RECORD).contains(&len)
        || len > limit() / LANES
        || len > r.destination_size as usize
    {
        return None;
    }
    // SAFETY: execute validated a file request. The queue holds this read-only
    // handle through completion. Each new open gets a unique generation.
    let file = unsafe { &*r.source.cast::<Instance<File>>() };
    Some(Key {
        generation: file.state.generation,
        offset: r.offset,
        input: r.source_size,
        output: r.destination_size,
        intermediate: if r.options & BCPACK != 0 && r.options & ZLIB != 0 {
            r.intermediate_size
        } else {
            0
        },
        options: r.options,
    })
}

type Bytes = Arc<Vec<u8>>;

#[derive(Default)]
struct Lane {
    used: usize,
    queue: VecDeque<Key>,
    items: HashMap<Key, (Bytes, bool)>,
    recent: std::collections::HashSet<Key>,
    epoch: u64,
}

impl Lane {
    fn get(&mut self, key: Key) -> Option<Bytes> {
        let epoch = GENERATION.load(Relaxed);
        if self.epoch != epoch {
            self.recent.clear();
            self.epoch = epoch;
        }
        let Some((data, hot)) = self.items.get_mut(&key) else {
            if self.recent.remove(&key) {
                RETURNED.fetch_add(1, Relaxed);
            }
            return None;
        };
        *hot = true;
        Some(data.clone())
    }

    // Bounded work even when many recently used small records precede a
    // large request. Skip the insertion if making room would stall a worker.
    fn trim(&mut self, target: usize, adding: bool, retired: &mut Vec<Bytes>) {
        for _ in 0..BATCH {
            if self.used <= target && (!adding || self.items.len() < ENTRY_LIMIT) {
                break;
            }
            let Some(key) = self.queue.pop_front() else {
                break;
            };
            if adding
                && let Some((_, hot)) = self.items.get_mut(&key)
                && std::mem::take(hot)
            {
                self.queue.push_back(key);
                continue;
            }
            if let Some((bytes, _)) = self.items.remove(&key) {
                if adding && self.used > target {
                    if self.recent.len() >= 1024 {
                        self.recent.clear();
                    }
                    self.recent.insert(key);
                }
                self.used -= bytes.capacity();
                retired.push(bytes);
            }
        }
    }

    fn insert(&mut self, key: Key, value: &Bytes, cap: usize, retired: &mut Vec<Bytes>) {
        let cost = value.capacity();
        if cost == 0 || cost > cap || self.used > cap || self.items.contains_key(&key) {
            return;
        }
        self.trim(cap - cost, true, retired);
        if self.used > cap - cost
            || self.items.len() >= ENTRY_LIMIT
            || self.items.try_reserve(1).is_err()
            || self.queue.try_reserve(1).is_err()
        {
            return;
        }
        self.recent.remove(&key);
        self.items.insert(key, (value.clone(), false));
        self.queue.push_back(key);
        self.used += cost;
    }
}

fn lane(key: Key) -> &'static Mutex<Lane> {
    let n = (key.offset ^ key.generation).wrapping_mul(0x9e3779b97f4a7c15);
    &BANK.get_or_init(|| std::array::from_fn(|_| Mutex::default()))
        [(n >> (64 - LANES.ilog2())) as usize]
}

pub(super) fn lookup(key: Key) -> Option<Bytes> {
    READS.fetch_add(1, Relaxed);
    let result = lane(key).lock().unwrap_or_else(|e| e.into_inner()).get(key);
    if result.is_none() {
        larp_gpu::overlay::perf::archive_miss();
    }
    result
}

pub(super) fn reused(bytes: usize) {
    HITS.fetch_add(1, Relaxed);
    REUSED.fetch_add(bytes as u64, Relaxed);
}

pub(super) fn put(key: Key, bytes: Bytes) {
    let mut retired = Vec::new();
    let mut slot = lane(key).lock().unwrap_or_else(|e| e.into_inner());
    let before = slot.used;
    slot.insert(key, &bytes, limit() / LANES, &mut retired);
    if slot.used >= before {
        USED.fetch_add(slot.used - before, Relaxed);
    } else {
        USED.fetch_sub(before - slot.used, Relaxed);
    }
    drop(slot);
}

pub(super) fn copy(bytes: &[u8]) -> Option<Bytes> {
    let mut data = Vec::new();
    data.try_reserve_exact(bytes.len()).ok()?;
    data.extend_from_slice(bytes);
    Some(Arc::new(data))
}

#[cfg(test)]
mod tests {
    use super::super::{Destination, FILE_VTABLE, Object, execute, inflate_cache};
    use super::*;
    use std::time::Instant;

    fn record(n: u64) -> Key {
        Key {
            generation: 1,
            offset: n,
            input: 4096,
            output: 4096,
            intermediate: 0,
            options: 0,
        }
    }

    #[test]
    fn advice_uses_repeat_misses_and_spare_memory() {
        let check = |size: usize, fill: usize, free: usize, hits, returned, sec| {
            recommendation(
                (size - 3) * GIB,
                fill * GIB,
                (size - 3) * GIB,
                free * GIB,
                1000,
                hits,
                returned,
                sec,
            )
        };
        assert_eq!(check(16, 13, 400, 0, 0, 15), "Sampling...");
        assert_eq!(check(16, 13, 400, 0, 0, 90), "No reuse yet");
        assert_eq!(check(16, 13, 400, 65, 0, 90), "Keep 16 GiB");
        assert_eq!(check(16, 13, 400, 65, 40, 90), "Try 32 GiB");
        assert_eq!(check(64, 60, 60, 65, 40, 90), "Keep RAM free");
        assert_eq!(check(64, 60, 400, 65, 40, 90), "Try 128 GiB");
        assert_eq!(check(128, 125, 400, 65, 40, 90), "Keep 128 GiB");
        assert_eq!(check(128, 4, 400, 65, 0, 180), "Try 64 GiB");
        assert_eq!(check(64, 4, 400, 65, 0, 90), "Keep 64 GiB");
        assert_eq!(
            recommendation(29 * GIB, GIB, 3 * GIB, 15 * GIB, 1000, 100, 100, 150),
            "Host RAM limited"
        );
    }

    #[test]
    fn presets_share_the_same_reserve_and_honor_host_limits() {
        for gib in [16u8, 32, 64, 128] {
            let extra = (gib as usize - 3) * GIB;
            assert_eq!(preset(gib), (1, extra));
            assert_eq!(preset(gib + 1), (2, extra));
            assert_eq!(ceiling(extra, 0, Some(480 * GIB)), extra);
            assert_eq!(ceiling(extra, GIB, Some(24 * GIB)), 7 * GIB);
            assert_eq!(ceiling(extra, GIB, Some(11 * GIB)), 0);
            assert_eq!(ceiling(extra, GIB, None), 0);
        }
        assert_eq!(preset(1), (1, 0));
        assert_eq!(preset(2), (2, 0));
        for n in [0, 3, 15, 127, 130, 255] {
            assert_eq!(preset(n), (0, 0));
        }
    }

    #[test]
    fn archive_pressure_evicts_cold_first_and_live_copies_survive() {
        let mut bank = Lane::default();
        let mut retired = vec![];
        for n in [1, 1, 2] {
            bank.insert(
                record(n),
                &Arc::new(vec![n as u8; 4096]),
                8192,
                &mut retired,
            );
        }
        assert_eq!(bank.used, 8192);
        let held = bank.get(record(1)).unwrap();
        bank.insert(record(3), &Arc::new(vec![3; 4096]), 8192, &mut retired);
        assert!(bank.recent.contains(&record(2)));
        assert!(bank.get(record(2)).is_none());
        assert!(!bank.recent.contains(&record(2)));
        assert_eq!(bank.used, 8192);
        bank.trim(0, false, &mut retired);
        drop(retired);
        assert_eq!(bank.used, 0);
        assert!(bank.items.is_empty() && bank.queue.is_empty());
        assert_eq!(held.as_slice(), &[1; 4096]);
    }

    fn wait_for(ok: impl Fn() -> bool) {
        let start = Instant::now();
        while !ok() {
            assert!(
                start.elapsed() < Duration::from_secs(15),
                "cache did not settle"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    // A toy route with equal blocks. Use the real lane, with each block scaled
    // down to 4 KiB. Changing admission here never changes production behavior.
    #[test]
    fn route_order_and_admission_tradeoffs() {
        fn drive(capacity: usize, stride: usize, reverse: bool) -> [usize; 4] {
            let mut slot = Lane::default();
            let mut misses_at_capacity = 0;
            let data = Arc::new(vec![0; 4096]);
            let mut hits = [0; 4];
            for (lap, result) in hits.iter_mut().enumerate() {
                for step in 0..20 {
                    let position = if reverse && lap == 1 { 19 - step } else { step };
                    let key = record((lap / 2 * 20 + position) as u64);
                    if slot.get(key).is_some() {
                        *result += 1;
                        continue;
                    }
                    let cap = 4096 * capacity;
                    if slot.used == cap {
                        misses_at_capacity += 1;
                        if misses_at_capacity % stride != 0 {
                            continue;
                        }
                    }
                    slot.insert(key, &data, cap, &mut Vec::new());
                    assert!(slot.used <= cap);
                }
            }
            hits
        }
        assert_eq!(drive(13, 1, false), [0, 0, 0, 0]);
        assert_eq!(drive(13, 1, true)[1], 13);
        assert_eq!(drive(13, 4, false), [0, 11, 0, 5]);
        assert_eq!(drive(29, 1, false), [0, 20, 0, 11]);
        assert_eq!(drive(29, 4, false), [0, 20, 0, 8]);
        assert_eq!(drive(61, 1, false), [0, 20, 0, 20]);
    }

    /// Independent of gameplay. Run alone with --ignored --exact and the explicit
    /// opt-in variable. Each 16 MiB record costs exactly one GiB across 64 lanes.
    #[test]
    #[ignore = "requires 320 GiB free RAM and commit headroom plus LARP_TEST_FULL_CACHE=125"]
    fn full_archive_capacity_and_live_shrink() {
        assert_eq!(std::env::var("LARP_TEST_FULL_CACHE").as_deref(), Ok("125"));
        assert!(
            available().is_some_and(|free| free >= 320 * GIB),
            "need at least 320 GiB available physical memory and commit headroom"
        );
        let started = Instant::now();
        configure(128);
        wait_for(|| limit() == 125 * GIB);
        assert_eq!(USED.load(Relaxed), 0);
        let mut keys: [Vec<Key>; LANES] = std::array::from_fn(|_| Vec::new());
        for n in 0..100_000u64 {
            let k = Key {
                generation: 987,
                offset: n * MAX_RECORD as u64,
                input: MAX_RECORD as u32,
                output: MAX_RECORD as u32,
                ..record(0)
            };
            let slot = lane(k);
            let index = BANK
                .get()
                .unwrap()
                .iter()
                .position(|p| std::ptr::eq(p, slot))
                .unwrap();
            if keys[index].len() < 126 {
                keys[index].push(k);
            }
            if keys.iter().all(|group| group.len() == 126) {
                break;
            }
        }
        assert!(keys.iter().all(|group| group.len() == 126));
        let pattern = |k: Key| ((k.offset >> 24) % 251 + 1) as u8;
        let fill = |k: Key| {
            let mut bytes = vec![pattern(k); MAX_RECORD];
            bytes[..8].copy_from_slice(&k.offset.to_le_bytes());
            put(k, Arc::new(bytes));
        };
        for round in 0..125 {
            assert!(available().is_some_and(|free| free >= 128 * GIB));
            assert_eq!(limit(), 125 * GIB);
            for group in &keys {
                fill(group[round]);
            }
            assert_eq!(USED.load(Relaxed), (round + 1) * GIB);
        }
        println!("125 GiB file payload retained in {:?}", started.elapsed());
        let mut pages = 0usize;
        for group in &keys {
            assert!(available().is_some_and(|free| free >= 128 * GIB));
            for &key in &group[..125] {
                let bytes = lookup(key).unwrap();
                assert_eq!(bytes.len(), MAX_RECORD);
                assert_eq!(&bytes[..8], &key.offset.to_le_bytes());
                assert!(
                    bytes[4095..]
                        .iter()
                        .step_by(4096)
                        .all(|v| *v == pattern(key))
                );
                pages += bytes.len() / 4096;
                reused(bytes.len());
            }
        }
        assert_eq!(pages, 125 * GIB / 4096);
        println!(
            "8000 records verified across {pages} pages in {:?}",
            started.elapsed()
        );

        // All keys have their second chance set. Bound each probe, then ensure
        // another eligible insertion can eventually replace a cold entry.
        for group in &keys {
            for _ in 0..3 {
                fill(group[125]);
                if lookup(group[125]).is_some() {
                    break;
                }
            }
            assert!(lookup(group[125]).is_some());
            assert!(lookup(group[0]).is_none());
            assert_eq!(USED.load(Relaxed), 125 * GIB);
        }
        for preset in [64u8, 32, 16, 0] {
            configure(preset);
            let target = (preset as usize).saturating_sub(3) * GIB;
            wait_for(|| USED.load(Relaxed) == target);
            for slot in BANK.get().unwrap() {
                let guard = slot.lock().unwrap();
                assert_eq!(guard.used, target / LANES);
                assert_eq!(guard.items.len(), target / LANES / MAX_RECORD);
            }
            println!("Preset {preset}: {} GiB retained", target / GIB);
        }
        println!("Full cache test complete in {:?}", started.elapsed());
    }

    #[test]
    fn archive_reads_match_outputs_and_preserve_failed_requests() {
        const CHILD: &str = "LARP_TEST_ARCHIVE_CACHE";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    std::thread::current().name().unwrap(),
                    "--nocapture",
                ])
                .env(CHILD, "1")
                .env_remove("LARP_INFLATE_CACHE_MB")
                .env_remove("LARP_DSTORAGE_CACHE_CHECK")
                .output()
                .unwrap();
            let log = String::from_utf8_lossy(&output.stdout);
            assert!(
                output.status.success() && log.contains("1 passed;"),
                "{log}{}",
                String::from_utf8_lossy(&output.stderr)
            );
            println!("{log}");
            return;
        }
        if !available().is_some_and(|b| b >= 16 * GIB) {
            return;
        }
        configure(128);
        wait_for(|| limit() >= GIB);
        let path = std::env::temp_dir().join(format!("vodka-ram-{}.bin", std::process::id()));
        let mut encoded = vec![0; zlib_rs::compress_bound(8192)];
        let (stream, result) =
            zlib_rs::compress_slice(&mut encoded, &[0x5a; 8192], Default::default());
        assert_eq!(result, zlib_rs::ReturnCode::Ok);
        let mut source = vec![7u8; 4096];
        source.extend_from_slice(stream);
        std::fs::write(&path, &source).unwrap();
        let open = || Instance {
            base: Object::new("dstorage file", &FILE_VTABLE),
            refs: std::sync::atomic::AtomicU32::new(1),
            state: File::new(std::fs::File::open(&path).unwrap(), None),
        };
        let file = open();
        let mut out = vec![0xa5u8; 16384];
        let raw = Request {
            options: 0,
            source: std::ptr::from_ref(&file).cast(),
            offset: 0,
            source_size: 4096,
            destination_size: 16384,
            intermediate_size: 0,
            destination: out.as_mut_ptr().cast(),
            _page_offset: 0,
            tag: 0,
            name: std::ptr::null(),
        };
        let zlib = Request {
            options: ZLIB,
            offset: 4096,
            source_size: stream.len() as u32,
            ..raw
        };
        let packed = Request { options: 2, ..raw };
        let combined = Request {
            options: 3,
            intermediate_size: 1234,
            ..packed
        };
        let second = open();
        assert_ne!(
            key(&raw),
            key(&Request {
                source: std::ptr::from_ref(&second).cast(),
                ..raw
            })
        );
        assert_ne!(key(&raw), key(&packed));
        assert_ne!(
            key(&combined),
            key(&Request {
                intermediate_size: 1235,
                ..combined
            })
        );
        assert_ne!(key(&combined), key(&packed));
        assert!(
            key(&Request {
                options: MEMORY_SOURCE,
                ..raw
            })
            .is_none()
        );
        assert!(
            key(&Request {
                destination_size: 10,
                ..raw
            })
            .is_none()
        );
        for (req, n, byte, notify) in [(raw, 4096, 7, 4096), (zlib, 8192, 0x5a, 16384)] {
            for _ in 0..2 {
                out.fill(0xa5);
                inflate_cache::tests::NOTIFIED.set(None);
                execute(&req, Some(&Destination::Title)).unwrap();
                assert!(out[..n].iter().all(|b| *b == byte));
                assert!(out[n..].iter().all(|b| *b == 0xa5));
                assert_eq!(
                    inflate_cache::tests::NOTIFIED.take(),
                    Some((req.destination as usize, notify))
                );
            }
        }
        assert_eq!(HITS.load(Relaxed), 2);
        assert_eq!(REUSED.load(Relaxed), 4096 + 8192);
        let invalid = Request {
            offset: 1 << 32,
            ..raw
        };
        assert!(execute(&invalid, Some(&Destination::Title)).is_err());
        assert!(lookup(key(&invalid).unwrap()).is_none());
        let bad = Request {
            options: ZLIB,
            ..raw
        };
        assert!(execute(&bad, Some(&Destination::Title)).is_err());
        assert!(lookup(key(&bad).unwrap()).is_none());
        // Exercise the exact GPU notification and copy path of a packed hit.
        put(key(&packed).unwrap(), Arc::new(vec![0x61; 16384]));
        execute(&packed, Some(&Destination::Title)).unwrap();
        assert_eq!(out, vec![0x61; 16384]);
        drop(file);
        drop(second);
        std::fs::remove_file(path).unwrap();
        println!("Archive read checks passed. {}", status());
        configure(0);
        wait_for(|| USED.load(Relaxed) == 0);

        // Opt-in large memory exercise. Normal CI never allocates gigabytes.
        if std::env::var_os("LARP_TEST_4GIB").is_some()
            && available().is_some_and(|b| b >= 64 * GIB)
        {
            configure(16);
            wait_for(|| limit() == 13 * GIB);
            let start = Instant::now();
            for n in 0..1024u64 {
                let key = Key {
                    generation: 101,
                    offset: n << 22,
                    input: 4 << 20,
                    output: 4 << 20,
                    ..record(0)
                };
                put(key, Arc::new(vec![(n % 251 + 1) as u8; 4 * MIB]));
            }
            assert_eq!(USED.load(Relaxed), 4 * GIB);
            for n in 0..1024u64 {
                let key = Key {
                    generation: 101,
                    offset: n << 22,
                    input: 4 << 20,
                    output: 4 << 20,
                    ..record(0)
                };
                let read = lookup(key).unwrap();
                assert_eq!(read.len(), 4 * MIB);
                assert!(
                    read.iter()
                        .step_by(4096)
                        .all(|byte| *byte == (n % 251 + 1) as u8)
                );
                reused(read.len());
            }
            println!(
                "4 GiB retained. All 1024 blocks verified. {} ({:?})",
                status(),
                start.elapsed()
            );
            configure(0);
            wait_for(|| USED.load(Relaxed) == 0);
            println!("Background release complete. Retained payload 0 bytes.");
        }
    }
}
