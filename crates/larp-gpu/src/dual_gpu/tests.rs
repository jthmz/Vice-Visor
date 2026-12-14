use super::*;

fn calibrated(mode: u8, timings: [u64; PAIRS]) -> Session {
    let mut s = Session::default();
    s.restart(mode);
    let shape = Shape::default();
    let mut now = Instant::now();
    assert_eq!(s.choose(shape, now), Route::Compare);
    s.record(s.generation, shape, 1_000_000, 400_000_000, true);
    assert_eq!(s.view.samples, 0, "device startup is not a timing sample");
    for gpu in timings {
        now += INTERVAL;
        assert_eq!(s.choose(shape, now), Route::Compare);
        s.record(s.generation, shape, 1_000_000, gpu, true);
    }
    assert_eq!(s.view.samples, PAIRS as u64);
    assert_eq!(s.view.completed, 0);
    s
}

#[test]
fn only_auto_uses_a_verified_exact_match() {
    let shape = Shape::default();
    for mode in [TEST, AUTO] {
        let mut s = calibrated(mode, [850_000; PAIRS]);
        let now = Instant::now() + Duration::from_secs(10);
        assert_eq!(s.view.active, mode == AUTO);
        assert_eq!(
            s.choose(shape, now),
            if mode == TEST {
                Route::Normal
            } else {
                Route::Secondary
            }
        );
        assert_eq!((s.view.cpu_us, s.view.gpu_us), (1000, 850));
        let different = Shape {
            pitch: 256,
            ..shape
        };
        assert_eq!(s.choose(different, now), Route::Compare);
        assert_eq!(s.choose(shape, now), Route::Normal);
        s.record(s.generation, different, 1, 1, true);
        let padded = Shape {
            source_bytes: 262144,
            ..shape
        };
        assert_eq!(s.choose(padded, now + INTERVAL), Route::Compare);
        s.restart(OFF);
        assert_eq!(s.choose(shape, now), Route::Normal);
        assert!(s.trials.is_empty());
    }
}

#[test]
fn ties_weak_gains_inconsistent_wins_and_long_tails_stay_on_cpu() {
    for times in [
        [1_000_000; PAIRS],
        [850_001; PAIRS],
        [1, 2, 3, 4, 5, 1_000_000, 1_000_000],
        [1, 2, 3, 4, 5, 6, 1_000_001],
    ] {
        let mut s = calibrated(AUTO, times);
        assert!(!s.view.active);
        assert_eq!(s.choose(Shape::default(), Instant::now()), Route::Normal);
    }
    let mut t = Trial::default();
    for _ in 0..PAIRS {
        t.observe(8_000_000, 4_000_000);
    }
    assert!(!t.approved);
}

#[test]
fn autoselection_backs_out_on_spikes_or_consecutive_slow_jobs() {
    for times in [
        &[4_000_000u64][..],
        &[1_100_000, 800_000, 1_000_000, 1_200_000][..],
    ] {
        let mut s = calibrated(AUTO, [500_000; PAIRS]);
        for &ns in times {
            assert!(s.trials[0].approved);
            s.trials[0].track(ns);
        }
        assert_eq!(s.choose(Shape::default(), Instant::now()), Route::Normal);
    }
}

#[test]
fn old_comparisons_are_discarded_and_warmup_mismatch_stops_all_work() {
    let mut s = Session::default();
    let shape = Shape::default();
    let now = Instant::now();
    s.restart(TEST);
    assert_eq!(s.choose(shape, now), Route::Compare);
    let prior = s.generation;
    s.restart(AUTO);
    assert_eq!(s.choose(shape, now), Route::Compare);
    s.record(prior, shape, 1000, 1, false);
    assert!(s.pending && !s.stopped);
    s.record(s.generation, shape, 1000, 1, false);
    assert_eq!(s.view.phase, "Mismatch");
    assert_eq!(s.view.fallbacks, 1);
    assert_eq!(s.choose(shape, now + INTERVAL), Route::Normal);
}

#[test]
fn queue_rate_and_shape_count_are_bounded() {
    let mut s = Session::default();
    let mut now = Instant::now();
    s.restart(TEST);
    for pitch in 1..=MAX_CLASSES {
        let shape = Shape {
            pitch,
            ..Default::default()
        };
        assert_eq!(s.choose(shape, now), Route::Compare);
        assert_eq!(s.choose(shape, now + INTERVAL), Route::Normal);
        s.record(s.generation, shape, 1000, 1, true);
        assert_eq!(s.choose(shape, now), Route::Normal);
        now += INTERVAL;
    }
    assert_eq!(s.choose(Shape::default(), now), Route::Normal);
    assert_eq!(s.trials.len(), MAX_CLASSES);
}

#[test]
fn comparisons_cover_every_pixel_but_ignore_row_padding() {
    let src = [1, 2, 0, 0, 3, 4, 0, 0];
    assert!(same_rows(&src, &[1, 2, 7, 8, 3, 4, 7, 8], 4, 2));
    assert!(!same_rows(&src, &[1, 2, 7, 8, 3, 5, 7, 8], 4, 2));
    assert!(!same_rows(&src, &src, 3, 2));
    assert!(!same_rows(&src, &src, 0, 0));
    assert!(!same_rows(&src, &src[..4], 4, 2));
    assert!(!same_rows(&[], &[], 4, 2));
}

#[test]
#[ignore = "run on Windows in a separate test process with a physical DXGI adapter"]
fn live_adapter_probe() {
    use windows::Win32::Graphics::Dxgi::*;
    // SAFETY: enumerate read-only hardware descriptors without opening a device.
    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }.unwrap();
    let mut adapters = Vec::new();
    for index in 0..32 {
        let adapter = match unsafe { factory.EnumAdapters1(index) } {
            Ok(a) => a,
            Err(e) if e.code() == DXGI_ERROR_NOT_FOUND => break,
            Err(e) => panic!("DXGI failed: {e}"),
        };
        let desc = unsafe { adapter.GetDesc1() }.unwrap();
        if desc.Flags & (DXGI_ADAPTER_FLAG_SOFTWARE.0 | DXGI_ADAPTER_FLAG_REMOTE.0) as u32 == 0
            && !adapters.iter().any(|(id, _)| *id == desc.AdapterLuid)
        {
            let name = String::from_utf16_lossy(&desc.Description);
            adapters.push((desc.AdapterLuid, name.trim_end_matches('\0').to_string()));
        }
    }
    let (id, name) = adapters.first().expect("No physical hardware");
    set_renderer(*id, name);
    for mode in [TEST, AUTO] {
        configure(mode);
        let start = Instant::now();
        while snapshot().phase == "Verifying" && start.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(10));
        }
        let state = snapshot();
        eprintln!(
            "DXGI: {} hardware adapter(s), {name}, mode {mode} -> {}",
            adapters.len(),
            state.phase
        );
        assert_eq!(
            state.phase,
            if !crate::detile_gpu::enabled() {
                "GPU detile off"
            } else if adapters.len() == 1 || !arc_compute::has_secondary(*id).unwrap() {
                "One GPU"
            } else {
                "Waiting"
            }
        );
        assert!(!state.active);
        assert_eq!((state.samples, state.completed, state.bytes), (0, 0, 0));
        configure(OFF);
        assert_eq!(snapshot().phase, "Off");
        assert!(!READY.load(Ordering::Acquire));
    }
}
