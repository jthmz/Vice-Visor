//! One portable, visual-only fit per model. Only explicit button presses
//! access disk. A bad or incompatible record stays intact for recovery.
use super::Bike;
use crate::settings::save;
use larp_gpu::emoto::profile::Fit;
use std::io::{ErrorKind, Read as _};
use std::path::{Path, PathBuf};

const BAD: &str = "Invalid bike fit. Check the file in ram-assist.";
const READ: &str = "Can't read this fit. Check the ram-assist folder.";
const WRITE: &str = "Fit not saved. Check folder access or a file change.";
const LIMIT: usize = 96;

fn path(ini: &Path, bike: Bike) -> PathBuf {
    ini.with_file_name("ram-assist").join(match bike {
        Bike::Light => "light-bee-x-fit.txt",
        Bike::Ultra => "ultra-bee-fit.txt",
        Bike::Volta => "volta-72-fit.txt",
        Bike::Ember => "ember-mx-fit.txt",
        Bike::Arctic => "xe-pro-r-fit.txt",
    })
}

fn record(f: Fit, with_grip: bool) -> String {
    let fields = format!(
        "{} {} {} {} {} {} {} {}",
        f.bike as u32, f.percent, f.forward_cm, f.height_cm,
        f.front_in, f.rear_in, f.ground_cm, f.style
    );
    if f.reach_mm != 0 { format!("VV-FIT-3 {fields} {} {}\n", f.grip_mm, f.reach_mm) }
    else if with_grip { format!("VV-FIT-2 {fields} {}\n", f.grip_mm) }
    else { format!("VV-FIT-1 {fields}\n") }
}

fn encode(f: Fit) -> String {
    // Use the oldest compatible format. Only a reach offset requires v3.
    record(f, f.grip_mm != 0)
}

fn decode(bike: Bike, text: &str) -> Option<Fit> {
    if text.len() > LIMIT || !text.is_ascii() {
        return None;
    }
    let mut parts = text.split_ascii_whitespace();
    let (with_grip, with_reach) = match parts.next()? {
        "VV-FIT-1" => (false, false),
        "VV-FIT-2" => (true, false),
        "VV-FIT-3" => (true, true),
        _ => return None,
    };
    if Bike::from_id(parts.next()?.parse().ok()?)? != bike {
        return None;
    }
    let f = Fit {
        bike,
        percent: parts.next()?.parse().ok()?,
        forward_cm: parts.next()?.parse().ok()?,
        height_cm: parts.next()?.parse().ok()?,
        front_in: parts.next()?.parse().ok()?,
        rear_in: parts.next()?.parse().ok()?,
        ground_cm: parts.next()?.parse().ok()?,
        style: parts.next()?.parse().ok()?,
        grip_mm: if with_grip { parts.next()?.parse().ok()? } else { 0 },
        reach_mm: if with_reach { parts.next()?.parse().ok()? } else { 0 },
    };
    let line = text.strip_suffix("\r\n").or_else(|| text.strip_suffix('\n'))?;
    // Preserve v2's explicit zero-height spelling on read. A v3 record
    // with zero reach cannot match the older format produced by record().
    (f.valid() && line == record(f, with_grip).trim_end()).then_some(f)
}

fn read(file: &Path, bike: Bike) -> Result<Option<(Fit, String)>, &'static str> {
    match std::fs::symlink_metadata(file) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(READ),
        Ok(m) if !m.is_file() || m.len() > LIMIT as u64 => return Err(BAD),
        _ => {}
    }
    let mut text = String::new();
    std::fs::File::open(file).map_err(|_| READ)?
        .take(LIMIT as u64 + 1).read_to_string(&mut text).map_err(|_| READ)?;
    Ok(Some((decode(bike, &text).ok_or(BAD)?, text)))
}

pub(super) fn load_fit(ini: &Path, bike: Bike) -> Result<Fit, &'static str> {
    read(&path(ini, bike), bike)?.map(|(f, _)| f)
        .ok_or("No saved fit for this bike. Choose Save my fit first.")
}

pub(super) fn save_fit(ini: &Path, fit: Fit) -> Result<(), &'static str> {
    if !fit.valid() {
        return Err(BAD);
    }
    let file = path(ini, fit.bike);
    let previous = read(&file, fit.bike)?.map(|(_, text)| text);
    std::fs::create_dir_all(file.parent().ok_or(WRITE)?).map_err(|_| WRITE)?;
    save(&file, previous.as_deref(), &encode(fit)).map_err(|_| WRITE)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIGHT: Fit = Fit {
        bike: Bike::Light,
        percent: 80,
        forward_cm: -60,
        height_cm: -100,
        front_in: 19,
        rear_in: 16,
        ground_cm: -8,
        grip_mm: 0,
        reach_mm: 0,
        style: 0,
    };
    const ULTRA: Fit = Fit {
        bike: Bike::Ultra,
        percent: 120,
        forward_cm: 60,
        height_cm: 50,
        front_in: 21,
        rear_in: 17,
        ground_cm: 8,
        grip_mm: 0,
        reach_mm: 0,
        style: 1,
    };
    const VOLTA: Fit = Fit {
        bike: Bike::Volta, percent: 100, forward_cm: 0, height_cm: 0,
        front_in: 21, rear_in: 16, ground_cm: -2, style: 1, grip_mm: 0, reach_mm: 0,
    };

    const EMBER: Fit = Fit {
        bike: Bike::Ember, percent: 100, forward_cm: 0, height_cm: 0,
        front_in: 21, rear_in: 19, ground_cm: 0, style: 0, grip_mm: 0, reach_mm: 0,
    };
    const ARCTIC: Fit = Fit { bike: Bike::Arctic, height_cm: -49, rear_in: 18, ..EMBER };

    #[test]
    fn fits_are_bounded_versioned_and_cannot_smuggle_trial_or_sound() {
        for f in [LIGHT, ULTRA, VOLTA, EMBER, ARCTIC] {
            let text = encode(f);
            assert_eq!(decode(f.bike, &text), Some(f));
            assert_eq!(decode(f.bike, &text.replace('\n', "\r\n")), Some(f));
            assert_eq!(decode(f.bike, &format!("{text}trial 1\n")), None);
            assert_eq!(decode(f.bike, &text.replace('\n', " Solo\n")), None);
            assert_eq!(decode(f.bike, &text.replace("FIT-1", "FIT-2")), None);
        }
        assert_eq!(decode(Bike::Light, &encode(ULTRA)), None);
        assert_eq!(decode(Bike::Light, &encode(VOLTA)), None);
        assert_eq!(decode(Bike::Volta, &encode(LIGHT)), None);
        assert_eq!(decode(Bike::Ember, &encode(ULTRA)), None);
        assert_eq!(decode(Bike::Ultra, &encode(EMBER)), None);
        assert_eq!(decode(Bike::Arctic, &encode(EMBER)), None);
        assert_eq!(decode(Bike::Arctic, &encode(Fit { rear_in: 19, ..ARCTIC })), None);
        assert_eq!(decode(Bike::Ember, &encode(Fit { rear_in: 18, ..EMBER })), None);
        assert_eq!(decode(Bike::Ultra, &encode(Fit { rear_in: 19, ..ULTRA })), None);
        assert_eq!(decode(Bike::Light, &"0".repeat(LIMIT + 1)), None);
        for line in [
            "NaN 0 -20 19 16 0 0", "101 61 -20 19 16 0 0", "101 0 -101 19 16 0 0",
            "101 0 -20 18 16 0 0", "101 0 -20 19 0 0 0", "101 0 -20 0 0 1 0",
            "101 0 -20 19 16 9 0", "101 0 -20 19 16 0 2", "101 0 -20 19 16 0",
        ] {
            assert_eq!(decode(Bike::Light, &format!("VV-FIT-1 1 {line}\n")), None);
        }
    }

    #[test]
    fn old_fits_keep_the_original_bars_and_new_heights_round_trip() {
        assert_eq!(decode(Bike::Light, "VV-FIT-1 1 80 -60 -100 19 16 -8 0\r\n"), Some(LIGHT));
        assert_eq!(decode(Bike::Light, "VV-FIT-2 1 80 -60 -100 19 16 -8 0 0\n"), Some(LIGHT));
        for original in [LIGHT, ULTRA, VOLTA, EMBER, ARCTIC] {
            for grip_mm in (-20..=20).step_by(2) {
                let fit = Fit { grip_mm, ..original };
                let text = encode(fit);
                assert!(text.starts_with(if grip_mm == 0 { "VV-FIT-1 " } else { "VV-FIT-2 " }));
                assert_eq!(decode(fit.bike, &text), Some(fit));
                assert_eq!(decode(fit.bike, &text.replace('\n', "\r\n")), Some(fit));
            }
        }
        for field in ["-22", "-1", "1", "21", "22", "+2", "2 0", "2.0", "NaN"] {
            let text = format!("VV-FIT-2 1 80 -60 -100 19 16 -8 0 {field}\n");
            assert_eq!(decode(Bike::Light, &text), None, "{field}");
        }
        assert_eq!(decode(Bike::Light, "VV-FIT-1 1 80 -60 -100 19 16 -8 0 2\n"), None);
        assert_eq!(decode(Bike::Light, "VV-FIT-2 1 80 -60 -100 0 0 0 0 2\n"), None);
    }

    #[test]
    fn reach_round_trips_independently_of_height_and_requires_a_valid_pair() {
        for original in [LIGHT, ULTRA, VOLTA, EMBER, ARCTIC] {
            for grip_mm in [-20, 0, 20] {
                for reach_mm in (-20..=20).step_by(2).filter(|&mm| mm != 0) {
                    let fit = Fit { grip_mm, reach_mm, ..original };
                    let text = encode(fit);
                    assert!(text.starts_with("VV-FIT-3 "));
                    assert!(text.ends_with(&format!(" {grip_mm} {reach_mm}\n")));
                    assert_eq!(decode(fit.bike, &text), Some(fit));
                    assert_eq!(decode(fit.bike, &text.replace('\n', "\r\n")), Some(fit));
                }
            }
        }
        for pair in [
            "0", "0 0", "0 -22", "0 22", "0 1", "0 -3", "0 +2", "0 02", "0 2.0", "0 NaN",
            "1 2", "22 2", "2 2 0", "2 2 Solo", "2 2\ntrial 1",
        ] {
            let text = format!("VV-FIT-3 1 80 -60 -100 19 16 -8 0 {pair}\n");
            assert_eq!(decode(Bike::Light, &text), None, "{pair}");
        }
        assert_eq!(decode(Bike::Light, "VV-FIT-3 1 80 -60 -100 0 0 0 0 0 2\n"), None);
        assert_eq!(decode(Bike::Ultra, &encode(Fit { reach_mm: 2, ..LIGHT })), None);
    }

    #[test]
    fn files_survive_reload_stay_separate_and_reject_overwriting_bad_data() {
        let base = std::env::temp_dir().join(format!("vv-fit-{}", std::process::id()));
        std::fs::create_dir(&base).unwrap();
        let ini = base.join("settings.ini");
        assert!(load_fit(&ini, Bike::Ultra).is_err());
        save_fit(&ini, LIGHT).unwrap();
        save_fit(&ini, ULTRA).unwrap();
        assert!(load_fit(&ini, Bike::Volta).is_err());
        save_fit(&ini, VOLTA).unwrap();
        assert!(load_fit(&ini, Bike::Ember).is_err());
        save_fit(&ini, EMBER).unwrap();
        assert!(load_fit(&ini, Bike::Arctic).is_err());
        save_fit(&ini, ARCTIC).unwrap();
        let tuned = Fit { style: 1, grip_mm: -6, reach_mm: 8, ..LIGHT };
        save_fit(&ini, tuned).unwrap();
        assert_eq!(save_fit(&ini, Fit { reach_mm: -21, ..tuned }), Err(BAD));
        assert_eq!(load_fit(&ini, Bike::Light), Ok(tuned));
        assert_eq!(load_fit(&ini, Bike::Ultra), Ok(ULTRA));
        assert_eq!(load_fit(&ini, Bike::Volta), Ok(VOLTA));
        assert_eq!(load_fit(&ini, Bike::Ember), Ok(EMBER));
        assert_eq!(load_fit(&ini, Bike::Arctic), Ok(ARCTIC));
        let broken = path(&ini, Bike::Light);
        std::fs::write(&broken, "damaged").unwrap();
        assert_eq!(save_fit(&ini, LIGHT), Err(BAD));
        assert_eq!(std::fs::read_to_string(&broken).unwrap(), "damaged");
        assert_eq!(load_fit(&ini, Bike::Light), Err(BAD));
        assert!(!ini.exists());
        std::fs::remove_file(&broken).unwrap();
        std::fs::remove_file(path(&ini, Bike::Ultra)).unwrap();
        std::fs::remove_file(path(&ini, Bike::Volta)).unwrap();
        std::fs::remove_file(path(&ini, Bike::Ember)).unwrap();
        std::fs::remove_file(path(&ini, Bike::Arctic)).unwrap();
        std::fs::remove_dir(broken.parent().unwrap()).unwrap();
        std::fs::remove_dir(base).unwrap();
    }
}
