//! Release model checks and synthetic VVBK0001 fixtures. No game files.
use super::*;

#[test]
fn only_the_verified_older_story_ember_defers_to_the_bundled_rig() {
    let legacy = "295b175f9b3da9de277d242ae8fa5639b1a815eefa86ee540a43448c62069a03";
    assert!(superseded(Bike::Ember, &legacy.to_uppercase(), true));
    assert!(!superseded(Bike::Ember, legacy, false));
    assert!(!superseded(Bike::Light, legacy, true));
    assert!(!superseded(Bike::Ember, &"f".repeat(64), true));
}

#[test]
fn signed_story_has_five_rideable_rigs_without_external_files() {
    assert_eq!(Bike::from_id(0), None);
    assert_eq!(Bike::from_id(6), None);
    assert_eq!(Bike::from_id(u32::MAX), None);
    for bike in Bike::ALL {
        let asset = bundled(bike).unwrap();
        assert_eq!(Bike::from_id(bike as u32), Some(bike));
        assert_eq!(asset.mode, Mode::Manual);
        assert_eq!(asset.ultra_1380, bike == Bike::Ultra);
        let setup = super::super::Status::new(bike, &asset);
        if matches!(bike, Bike::Volta | Bike::Ember | Bike::Arctic) {
            assert_eq!(setup.motor_sound, super::super::MotorMix::Strong);
        }
        assert!(asset.parts.iter().all(|p| !p.indices.is_empty() && !p.vertices.is_empty()));
    }
}

#[test]
fn registered_story_handles_both_profiles_and_older_shared_install() {
    use std::{fs, time::{SystemTime, UNIX_EPOCH}};
    let id = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let base = std::env::temp_dir().join(format!("visor-story-{}-{id}", std::process::id()));
    for (profile, marker, default) in [
        ("runtime", "vice-visor-local.txt", true), ("mandy-play", "vice-visor-mandy.txt", true),
        ("target/release", "", true), ("preview", "", false),
    ] {
        let root = base.join(profile);
        fs::create_dir_all(root.join("mods")).unwrap();
        if !marker.is_empty() { fs::write(root.join(marker), "fixture").unwrap(); }
        assert!(!super::super::registered_story(&root, true));
        fs::write(root.join("mods/ViceVisor.asi"), "fixture").unwrap();
        assert_eq!(super::super::registered_story(&root, false), default);
        assert!(super::super::registered_story(&root, true));
    }
    fs::remove_dir_all(base).unwrap();
}

const BODY: usize = 256;
const FIRST_INDEX: usize = BODY + 3 * 28;
const STEERING: usize = FIRST_INDEX + 3 * 2;
const VERTEX_COUNT: u32 = 14;
const INDEX_COUNT: u32 = 18;

fn put_u32(data: &mut [u8], offset: usize, value: u32) {
    data[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn put_f32(data: &mut [u8], offset: usize, value: f32) {
    put_u32(data, offset, value.to_bits());
}

fn put_point(data: &mut [u8], offset: usize, xyz: [f32; 3]) {
    for (i, value) in xyz.into_iter().enumerate() {
        put_f32(data, offset + 4 * i, value);
    }
}

// Match the byte contract independently of the parser's constants and methods.
// The fork starts two bytes off a four-byte boundary after a one-triangle frame.
fn binary(bike: Bike, mode: Mode) -> Vec<u8> {
    let (id, model): (u32, u64) = match bike {
        Bike::Light => (1, 0x10D3_23D5_55AC_74DB),
        Bike::Ultra => (2, 0x5021_84DC_CEAD_EC47),
        Bike::Volta => (3, 0x10D3_23D5_55AC_74DB),
        Bike::Ember => (4, 0x5021_84DC_CEAD_EC47),
        Bike::Arctic => (5, 0x5021_84DC_CEAD_EC47),
    };
    let mut data = vec![0; BODY];
    data[..8].copy_from_slice(b"VVBK0001");
    put_u32(&mut data, 12, id);
    data[16..24].copy_from_slice(&model.to_le_bytes());
    put_u32(&mut data, 24, VERTEX_COUNT);
    put_u32(&mut data, 28, INDEX_COUNT);
    if mode == Mode::Aligned {
        data[32..64].fill(0x55);
    }
    data[64..96].fill(0xa0 + id as u8);
    for k in [0, 5, 10, 15] {
        put_f32(&mut data, 96 + k * 4, 1.);
    }
    put_point(&mut data, 160, [0., 0.8, -0.6]);
    let flag = match mode {
        Mode::Parked => 0,
        Mode::Aligned => 1,
        Mode::Manual => 2,
    };
    put_u32(&mut data, 172, flag);

    let pivots = [
        [0.; 3],
        [0., 0.8, 0.35],
        [0., 0.3, 0.65],
        [0., 0.3, -0.65],
    ];
    for (i, pivot) in pivots.into_iter().enumerate() {
        let descriptor = 176 + i * 20;
        let wheel = i >= 2;
        let n = if wheel { 4 } else { 3 };
        let indices: &[u16] = if wheel { &[0, 1, 2, 0, 2, 3] } else { &[0, 1, 2] };
        put_point(&mut data, descriptor, pivot);
        put_u32(&mut data, descriptor + 12, n as u32);
        put_u32(&mut data, descriptor + 16, indices.len() as u32);
        let r = if wheel { 0.3 } else { 0.2 };
        let points = [[0., r, 0.], [0., 0., r], [0., -r, 0.], [0., 0., -r]];
        for &position in &points[..n] {
            let mut vertex = [0; 28];
            put_point(&mut vertex, 0, position);
            put_point(&mut vertex, 12, [1., 0., 0.]);
            vertex[24..].copy_from_slice(&[10 + i as u8, 90, 170, 255]);
            data.extend_from_slice(&vertex);
        }
        for index in indices {
            data.extend_from_slice(&index.to_le_bytes());
        }
    }
    let len = data.len() as u32;
    put_u32(&mut data, 8, len);
    data
}

pub(in crate::emoto) fn fixture(bike: Bike, mode: Mode) -> Asset {
    parse(&binary(bike, mode), bike).expect("synthetic bike must pass the real decoder")
}

#[test]
fn same_donor_cannot_swap_model_packs() {
    for (bike, other) in [
        (Bike::Light, Bike::Volta), (Bike::Volta, Bike::Light),
        (Bike::Ultra, Bike::Ember), (Bike::Ember, Bike::Ultra),
        (Bike::Ultra, Bike::Arctic), (Bike::Arctic, Bike::Ultra),
        (Bike::Ember, Bike::Arctic), (Bike::Arctic, Bike::Ember),
    ] {
        assert_eq!(bike.model(), other.model());
        assert!(parse(&binary(bike, Mode::Manual), other).is_none());
    }
}

#[test]
fn all_bikes_decode_with_odd_triangle_offsets_and_local_indices() {
    for bike in Bike::ALL {
        for mode in [Mode::Parked, Mode::Manual, Mode::Aligned] {
            let asset = fixture(bike, mode);
            assert_eq!(asset.mode, mode);
            assert_eq!(asset.fit, IDENTITY);
            assert_eq!(asset.rig.steering_axis, [0., 0.8, -0.6]);
            assert_eq!(asset.rig.parts.steering.pivot, [0., 0.8, 0.35]);
            assert_eq!(asset.rig.parts.front.radius, Some(0.3));
            assert_eq!(asset.rig.parts.rear.radius, Some(0.3));
            assert_eq!(asset.rig.parts.rear.pivot[2], -0.65);
            for (i, part) in asset.parts.iter().enumerate() {
                assert_eq!(part.vertices.len(), if i >= 2 { 4 } else { 3 });
                let expected: &[u16] = if i >= 2 { &[0, 1, 2, 0, 2, 3] } else { &[0, 1, 2] };
                assert_eq!(part.indices.as_slice(), expected);
                let first = part.vertices[0];
                assert_eq!(first.normal, [1., 0., 0.]);
                assert_eq!(first.position[1], if i >= 2 { 0.3 } else { 0.2 });
                assert_eq!(first.rgba, [10 + i as u8, 90, 170, 255]);
            }
        }
    }
}

fn reject(base: &[u8], edit: impl FnOnce(&mut [u8])) {
    let mut bytes = base.to_vec();
    edit(&mut bytes);
    assert!(parse(&bytes, Bike::Light).is_none(), "accepted a damaged fixture");
}

#[test]
fn bindings_modes_and_fingerprints_must_agree() {
    let light = binary(Bike::Light, Mode::Parked);
    let ultra = binary(Bike::Ultra, Mode::Parked);
    assert!(parse(&light, Bike::Ultra).is_none());
    assert!(parse(&ultra, Bike::Light).is_none());
    reject(&light, |b| b[0] = b'X');
    reject(&light, |b| b[7] = b'2');
    reject(&light, |b| put_u32(b, 12, 2));
    reject(&light, |b| b[16..24].copy_from_slice(&ultra[16..24]));
    reject(&light, |b| b[23] ^= 1);
    reject(&light, |b| b[64..96].fill(0));
    reject(&light, |b| put_u32(b, 172, 3));

    for mode in [Mode::Parked, Mode::Manual] {
        let preview = binary(Bike::Light, mode);
        reject(&preview, |b| b[32] = 1);
        reject(&preview, |b| put_f32(b, 144, 0.12));
        reject(&preview, |b| put_u32(b, 172, 1));
    }
    let measured = binary(Bike::Light, Mode::Aligned);
    reject(&measured, |b| b[32..64].fill(0));
    reject(&measured, |b| b.copy_within(64..96, 32));
    reject(&measured, |b| put_u32(b, 172, 0));
    reject(&measured, |b| put_u32(b, 172, 2));
}

#[test]
fn counts_lengths_and_local_indices_are_bounded_before_drawing() {
    let good = binary(Bike::Light, Mode::Manual);
    for end in 0..good.len() {
        assert!(parse(&good[..end], Bike::Light).is_none());
    }
    let mut extra = good.clone();
    extra.push(0);
    put_u32(&mut extra, 8, good.len() as u32 + 1);
    assert!(parse(&extra, Bike::Light).is_none());
    for (at, value) in [
        (8, 0), (24, u32::MAX), (28, u32::MAX), (24, VERTEX_COUNT - 1),
        (28, INDEX_COUNT - 1), (188, 2), (192, 4), (208, u32::MAX),
        (212, u32::MAX), (248, 3), (252, 3),
    ] {
        reject(&good, |b| put_u32(b, at, value));
    }
    // Index 3 exists in the combined file but is outside the frame primitive.
    reject(&good, |b| b[FIRST_INDEX..FIRST_INDEX + 2].copy_from_slice(&3u16.to_le_bytes()));
    reject(&good, |b| b[good.len() - 2..].copy_from_slice(&u16::MAX.to_le_bytes()));
    let mut oversized = good;
    oversized.resize(CAP + 1, 0);
    put_u32(&mut oversized, 8, CAP as u32 + 1);
    assert!(parse(&oversized, Bike::Light).is_none());
}

#[test]
fn malformed_rig_vertex_and_non_uniform_fit_are_rejected() {
    let good = binary(Bike::Light, Mode::Aligned);
    for (at, value) in [
        (96, -1.), (116, 1.03), (144, f32::INFINITY), (156, 0.9),
        // 0.8003 passes normal-vector tolerance but fails the rig's unit test.
        (164, -0.8), (164, 0.8003), (168, 0.), (176, 0.2), (216, 0.1), (220, 0.01),
        (224, -0.65), (240, 1.2), (BODY, f32::NAN), (BODY + 12, 0.),
        (STEERING, 6.), (STEERING + 12, f32::NEG_INFINITY),
    ] {
        reject(&good, |b| put_f32(b, at, value));
    }
    reject(&good, |b| b[STEERING + 27] = 0);
    reject(&good, |b| {
        for at in [96, 116, 136] {
            put_f32(b, at, 1.5);
        }
    });
    let mut translated = good;
    put_f32(&mut translated, 148, 0.125);
    let asset = parse(&translated, Bike::Light).unwrap();
    assert_eq!(asset.fit[13], 0.125);
}

#[test]
fn checksum_sidecar_must_match_the_actual_binary() {
    use std::{fs, time::{SystemTime, UNIX_EPOCH}};
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("emoto-pack-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let model = dir.join("light-bee-x.vvbike");
    let digest = dir.join("light-bee-x.vvbike.sha256");
    let mut bytes = binary(Bike::Light, Mode::Manual);
    assert_eq!(load(&dir, Bike::Light).err(), Some("Model not installed"));
    fs::create_dir(&model).unwrap();
    assert_eq!(load(&dir, Bike::Light).err(), Some("Cannot read model"));
    fs::remove_dir(&model).unwrap();
    fs::File::create(&model).unwrap().set_len(CAP as u64 + 1).unwrap();
    assert_eq!(load(&dir, Bike::Light).err(), Some("Model too large"));
    fs::write(&model, &bytes).unwrap();
    assert_eq!(load(&dir, Bike::Light).err(), Some("Missing checksum"));
    fs::create_dir(&digest).unwrap();
    assert_eq!(load(&dir, Bike::Light).err(), Some("Cannot read checksum"));
    fs::remove_dir(&digest).unwrap();
    fs::write(&digest, [b'0'; 71]).unwrap();
    assert_eq!(load(&dir, Bike::Light).err(), Some("Invalid checksum file"));
    fs::write(&digest, b"not a checksum").unwrap();
    assert_eq!(load(&dir, Bike::Light).err(), Some("Invalid checksum file"));
    let hash = crate::dlss::nr::sha256(bytes.as_slice()).unwrap().to_ascii_lowercase();
    fs::write(&digest, format!("{hash}\n")).unwrap();
    assert_eq!(load(&dir, Bike::Light).unwrap().mode, Mode::Manual);
    bytes[BODY + 24] ^= 1; // A valid paint edit should still invalidate the digest.
    assert!(parse(&bytes, Bike::Light).is_some());
    fs::write(&model, bytes).unwrap();
    assert_eq!(load(&dir, Bike::Light).err(), Some("Checksum mismatch"));
    fs::remove_file(digest).unwrap();
    fs::remove_file(model).unwrap();
    fs::remove_dir(dir).unwrap();
}
