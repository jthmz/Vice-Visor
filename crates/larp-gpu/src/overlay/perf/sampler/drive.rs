//! One optional F9 row shared by the compact and detailed panels.
use super::{Band, Row, Tone, right, span};
use std::sync::atomic::{AtomicU64, Ordering};

// Keep all fields in one word. The game callback never takes the sampler
// lock, even when the player is cycling F9. No other state is synchronized.
// High to low: 36 bits of uptime in ms, 20 of mm/s and 8 of power.
static DRIVE: AtomicU64 = AtomicU64::new(0);
const SPEED_MASK: u64 = (1 << 20) - 1;
const TIME_MASK: u64 = (1 << 36) - 1;
const STALE_MS: u64 = 2_000;

fn now_ms() -> u64 {
    // SAFETY: a read of system uptime, with no arguments or prerequisites.
    unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() }
}

fn pack(speed_mps: f32, power: u32, now: u64) -> u64 {
    if !matches!(power, 1 | 2 | 5 | 7 | 10 | 100..=210) || !(0.0..=1_000.0).contains(&speed_mps) {
        return 0;
    }
    let speed = (speed_mps * 1_000.0).round() as u64;
    (now << 28) | (speed << 8) | u64::from(power)
}

/// Publish the current driver's speed in meters per second and active power
/// multiplier (1, 2, 5, 7 or 10), Smooth in hundredths (100..=200), or
/// Burst (201 ready, 202..=204 active, 205..=210 cooling down).
/// Pass power 0 on foot or when the link closes.
/// A stationary vehicle is still a valid reading.
pub fn publish_drive(speed_mps: f32, power: u32) {
    DRIVE.store(pack(speed_mps, power, now_ms()), Ordering::Relaxed);
}

pub(super) fn row() -> Option<Row> {
    let sample = DRIVE.load(Ordering::Relaxed);
    if sample == 0 {
        return None;
    }
    render(sample, now_ms())
}

fn render(sample: u64, now: u64) -> Option<Row> {
    if (now.wrapping_sub(sample >> 28) & TIME_MASK) >= STALE_MS {
        return None;
    }
    let power = sample & 255;
    let accent = match power {
        1 => [93, 191, 255],
        2 => [78, 237, 196],
        5 => [255, 133, 157],
        7 => [206, 158, 255],
        10 => [255, 107, 198],
        100..=200 => [244, 202, 113],
        201 => [88, 245, 211],
        202..=204 => [255, 149, 82],
        205..=210 => [153, 184, 255],
        _ => return None,
    };
    let mps = ((sample >> 8) & SPEED_MASK) as f64 / 1_000.0;
    let mut speed = format!(
        "{} mph / {} km/h",
        (mps / 0.44704).round(),
        (mps * 3.6).round()
    );
    let label = match power {
        100..=200 => {
            if speed.len() >= 18 {
                speed = speed.replace(" / ", "/");
            }
            let mode = if speed.len() >= 18 { "S" } else { "Smooth" };
            format!("{mode} {}.{:02}x", power / 100, power % 100)
        }
        // Keep each label to nine columns, leaving a one-column gap even
        // beside two four-digit speeds in the compact HUD.
        201 => "NOS READY".to_owned(),
        202..=204 => format!("NOS 5x {}s", power - 201),
        205..=210 => format!("NOS in {}s", power - 204),
        _ => format!("Power {power}x"),
    };
    let tone = if power >= 100 {
        Tone::Rgb(accent)
    } else {
        Tone::Text
    };
    Some(Row {
        band: Band::Section,
        spans: vec![span(0, speed, Tone::Rgb(accent)), right(label, tone)],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parked_is_valid_but_stale_or_invalid_readings_disappear() {
        let now = (1 << 32) + 123;
        let parked = pack(0.0, 1, now);
        assert_eq!(
            render(parked, now + 1_999).unwrap().spans[0].text,
            "0 mph / 0 km/h"
        );
        assert!(render(parked, now + 2_000).is_none());
        assert!(render(parked, now - 1).is_none());
        for (speed, power) in [
            (25.0, 0),
            (25.0, 3),
            (25.0, 99),
            (25.0, 211),
            (25.0, 256 + 201),
            (-1.0, 2),
            (f32::NAN, 1),
            (f32::INFINITY, 5),
            (1_001.0, 5),
        ] {
            assert_eq!(pack(speed, power, now), 0);
        }
    }

    #[test]
    fn smooth_shows_the_live_fraction_and_expires_across_timer_wrap() {
        for (speed, power, text) in [
            (0.0, 200, "Smooth 2.00x"),
            (17.5, 150, "Smooth 1.50x"),
            (23.0, 105, "Smooth 1.05x"),
            (55.0, 100, "Smooth 1.00x"),
            (1000.0, 100, "S 1.00x"),
        ] {
            let packed = pack(speed, power, TIME_MASK - 10);
            let row = render(packed, TIME_MASK + 20).unwrap();
            assert_eq!(row.spans[1].text, text);
            assert!(row.spans[0].text.len() < row.spans[1].column as usize);
            assert!(render(packed, TIME_MASK + 1990).is_none());
        }
    }

    #[test]
    fn speed_and_active_power_fit_one_f9_row() {
        for power in [1, 2, 5, 7, 10] {
            for (speed, text) in [
                (30.0, "67 mph / 108 km/h"),
                (1_000.0, "2237 mph / 3600 km/h"),
            ] {
                let row = render(pack(speed, power, 0), 0).unwrap();
                assert_eq!(row.band, Band::Section);
                assert_eq!(row.spans[0].text, text);
                assert_eq!(row.spans[1].text, format!("Power {power}x"));
                assert!(text.len() < row.spans[1].column as usize);
            }
        }
    }

    #[test]
    fn burst_distinguishes_ready_active_and_recharge_at_any_speed() {
        for (power, expected) in [
            (201, "NOS READY"),
            (204, "NOS 5x 3s"),
            (203, "NOS 5x 2s"),
            (202, "NOS 5x 1s"),
            (210, "NOS in 6s"),
            (209, "NOS in 5s"),
            (208, "NOS in 4s"),
            (207, "NOS in 3s"),
            (206, "NOS in 2s"),
            (205, "NOS in 1s"),
        ] {
            for speed in [0.0, 35.0, 120.0, 1_000.0] {
                let packed = pack(speed, power, TIME_MASK - 10);
                let row = render(packed, TIME_MASK + 20).unwrap();
                let label = &row.spans[1];
                assert_eq!(label.text, expected);
                assert!(matches!(label.tone, Tone::Rgb(_)));
                assert_eq!(label.tone, row.spans[0].tone);
                assert!(row.spans[0].text.len() < usize::from(label.column));
                if speed == 1_000.0 {
                    assert_eq!(row.spans[0].text, "2237 mph / 3600 km/h");
                }
                assert!(render(packed, TIME_MASK + 1990).is_none());
            }
        }
    }
}
