//! Standalone fixtures. The optional full-pair test reads two local folders
//! so neither of the private development packs is linked into the runner.
use super::*;
use std::{fs, time::{Instant, SystemTime, UNIX_EPOCH}};

#[test]
fn only_the_revised_manual_ember_can_request_a_chain() {
    assert!(eligible(Bike::Ember, &REVISED.to_ascii_uppercase(), Mode::Manual));
    for bike in [Bike::Light, Bike::Ultra, Bike::Volta] {
        assert!(!eligible(bike, REVISED, Mode::Manual));
    }
    for mode in [Mode::Parked, Mode::Aligned] {
        assert!(!eligible(Bike::Ember, REVISED, mode));
    }
    assert!(!eligible(Bike::Ember, HANGING, Mode::Manual));
    assert!(!eligible(Bike::Ember, "another manual conversion", Mode::Manual));
}

#[test]
fn no_other_vertices_indices_or_rig_bytes_can_move() {
    let mut base = vec![0; BYTES];
    base[172] = 2;
    let mut count = 0;
    for (start, end, color) in STRIPS {
        for i in start..end {
            base[256 + i * 28 + 24..256 + i * 28 + 28].copy_from_slice(&color);
            count += 1;
        }
    }
    assert_eq!(count, 1251);
    assert_eq!(travel(9142, -0.68), Some(1.));
    assert_eq!(travel(9142, -0.27), Some(0.));
    assert_eq!(travel(9202, -0.68), None);
    let mut pose = base.clone();
    pose[172] = 0;
    for (start, end, _) in STRIPS {
        pose[256 + start * 28 + 4] = 1;
        pose[256 + (end - 1) * 28 + 23] = 1;
    }
    assert!(same_bike(&base, &pose));
    assert!(!same_bike(&base, &pose[1..]));
    assert!(!same_bike(&pose, &base));
    // Header, mode, steering axis, rear pivot, upper run, lateral position,
    // colour, strip boundary, chassis indices and wheel.
    for i in [0, 172, 164, 236, 256 + 9052 * 28, 256 + 9142 * 28,
              256 + 9142 * 28 + 26, 256 + 9202 * 28 + 4,
              256 + FRAME_VERTICES * 28, BYTES - 1] {
        pose[i] ^= 1;
        assert!(!same_bike(&base, &pose), "accepted a change at {i}");
        pose[i] ^= 1;
    }
}

#[test]
fn missing_bad_and_self_signed_local_comparisons_do_not_enable_the_swap() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("ember-chain-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let source = pack::tests::fixture(Bike::Ember, Mode::Manual);
    assert!(load(&dir, &[], &source).is_err());
    let file = dir.join(FILE);
    let sidecar = dir.join(format!("{FILE}.sha256"));
    fs::write(&file, b"wrong model").unwrap();
    assert!(matches!(load(&dir, &[], &source), Err("Missing checksum")));
    fs::write(&sidecar, HANGING).unwrap();
    assert!(matches!(load(&dir, &[], &source), Err("Checksum mismatch")));
    let hash = crate::dlss::nr::sha256(b"wrong model".as_slice()).unwrap();
    fs::write(&sidecar, hash).unwrap();
    assert!(matches!(load(&dir, &[], &source), Err("Chain pose does not match revised Ember")));
    fs::remove_file(sidecar).unwrap();
    fs::remove_file(file).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn copy_only_the_moving_geometry_preserving_fitted_live_shading() {
    let mut live = pack::tests::fixture(Bike::Ember, Mode::Manual);
    let mut parked = pack::tests::fixture(Bike::Ember, Mode::Parked);
    assert!(refit(&live, &parked).is_none());
    let a = Vertex { position: [0.08, 0.30, -0.4], normal: [1., 0., 0.], rgba: [219,177,107,211] };
    let b = Vertex { position: [0.08, 0.12, -0.5], normal: [0., 1., 0.], rgba: [219,177,107,255] };
    live.parts[0].vertices = vec![a; FRAME_VERTICES];
    parked.parts[0].vertices = vec![b; FRAME_VERTICES];
    let visual = refit(&live, &parked).unwrap();
    assert_eq!(visual.iter().filter(|v| v.position == b.position).count(), 1251);
    assert_eq!(visual[9142].normal, b.normal);
    assert_eq!(visual[9202].position, a.position);
    assert!(visual.iter().all(|v| v.rgba == a.rgba));
    assert!(live.parts[0].vertices.iter().all(|v| v.position == a.position));
    assert_eq!(parked.mode, Mode::Parked);
    parked.mode = Mode::Manual;
    assert!(refit(&live, &parked).is_none());
}

fn frame(asset: Arc<Asset>) -> Frame {
    Frame {
        asset, bike: Some(Bike::Ember), studio: false, chain_broken: false,
        generation: 1, sequence: 10, taken: Instant::now(), mounted: true,
        grip_mm: 0, reach_mm: 0, jet_power: None, jet_wings: 0., jet_boost: 0., sun: None, sun_strength: 0.,
        contact: true, front_in: 21, rear_in: 19, style: 0, burnout: false, braking: false,
        speed_mps: 0., travel_m: 0., transforms: [[0.; 16]; 4], camera: [0.; 3],
        camera_right: [1., 0., 0.], camera_forward: [0., 1., 0.], camera_up: [0., 0., 1.],
        fov_deg: 60.,
    }
}

#[test]
fn delayed_dispatch_does_not_repair_or_break_a_chain_again() {
    let source = Arc::new(pack::tests::fixture(Bike::Ember, Mode::Manual));
    let pair = Chain { live: source.clone(), frame: Box::new([]) };
    let mut cache = Selection::default();
    let before = frame(source);
    assert!(cache.select(&before, &pair).is_none());
    let mut broken = before.clone();
    broken.chain_broken = true;
    broken.sequence += 1;
    assert!(cache.select(&broken, &pair).is_some());
    assert!(cache.select(&before, &pair).is_some());
    let mut duplicate = broken.clone();
    duplicate.chain_broken = false;
    assert!(cache.select(&duplicate, &pair).is_some());
    let mut photo = broken.clone();
    photo.studio = true;
    photo.sequence += 1;
    assert!(cache.select(&photo, &pair).is_some());
    let mut repair = photo.clone();
    repair.sequence += 1;
    repair.chain_broken = false;
    assert!(cache.select(&repair, &pair).is_none());
    assert!(cache.select(&photo, &pair).is_none());
    broken.sequence = repair.sequence + 1;
    assert!(cache.select(&broken, &pair).is_some());
    let mut fresh = before.clone();
    fresh.generation += 1;
    assert!(cache.select(&fresh, &pair).is_none());
    for bike in [None, Some(Bike::Light), Some(Bike::Ultra), Some(Bike::Volta)] {
        let mut other = broken.clone();
        other.bike = bike;
        assert!(cache.select(&other, &pair).is_none());
    }
    let mut wrong = broken.clone();
    wrong.asset = Arc::new(pack::tests::fixture(Bike::Ember, Mode::Manual));
    assert!(cache.select(&wrong, &pair).is_none());
    wrong.asset = pair.live.clone();
    wrong.generation = 0;
    assert!(cache.select(&wrong, &pair).is_none());
}

#[test]
#[ignore = "requires the revised Ember and parked prototype in separate local folders"]
fn local_ember_chain_pair() {
    let live_dir = std::env::var_os("VICE_VISOR_CHAIN_TEST_LIVE").unwrap();
    let pose_dir = std::env::var_os("VICE_VISOR_CHAIN_TEST_POSE").unwrap();
    let (raw, digest) = pack::checked(Path::new(&live_dir), "ember-mx.vvbike").unwrap();
    let live = pack::parse(&raw, Bike::Ember).unwrap();
    assert!(eligible(Bike::Ember, &digest, live.mode));
    let visual = load(Path::new(&pose_dir), &raw, &live).unwrap();
    let changed = visual.iter().zip(&live.parts[0].vertices)
        .filter(|(a, b)| a.position != b.position || a.normal != b.normal).count();
    assert_eq!(changed, 1251);
    assert!(visual.iter().zip(&live.parts[0].vertices).all(|(a, b)| a.rgba == b.rgba));
}
