//! One optional F9 row shared by the compact and detailed panels.
use super::{Band, Row, Tone, right, span};
use std::sync::atomic::{AtomicU64, Ordering};

// Keep all fields in one word. The game callback never takes the sampler
// lock, even when the player is cycling F9. No other state is synchronized.
// High to low: 41 bits of uptime in ms, 20 of mm/s and 3 of power.
static DRIVE: AtomicU64 = AtomicU64::new(0);
const SPEED_MASK: u64 = (1 << 20) - 1;
const STALE_MS: u64 = 2_000;

fn now_ms() -> u64 {
    // SAFETY: a read of system uptime, with no arguments or prerequisites.
    unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() }
}

fn pack(speed_mps: f32, power: u32, now: u64) -> u64 {
    if !matches!(power, 1 | 2 | 5) || !(0.0..=1_000.0).contains(&speed_mps) {
        return 0;
    }
    let speed = (speed_mps * 1_000.0).round() as u64;
    (now << 23) | (speed << 3) | u64::from(power)
}

/// Publish the current driver's speed in meters per second and active power
/// multiplier (1, 2 or 5). Pass power 0 on foot or when the link closes.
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
    if now.checked_sub(sample >> 23)? >= STALE_MS {
        return None;
    }
    let power = sample & 7;
    let accent = match power {
        1 => [93, 191, 255],
        2 => [78, 237, 196],
        5 => [255, 133, 157],
        _ => return None,
    };
    let mps = ((sample >> 3) & SPEED_MASK) as f64 / 1_000.0;
    let speed = format!(
        "{} mph / {} km/h",
        (mps / 0.44704).round(),
        (mps * 3.6).round()
    );
    Some(Row {
        band: Band::Section,
        spans: vec![
            span(0, speed, Tone::Rgb(accent)),
            right(format!("Power {power}x"), Tone::Text),
        ],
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
            (-1.0, 2),
            (f32::NAN, 1),
            (f32::INFINITY, 5),
            (1_001.0, 5),
        ] {
            assert_eq!(pack(speed, power, now), 0);
        }
    }

    #[test]
    fn speed_and_active_power_fit_one_f9_row() {
        for power in [1, 2, 5] {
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
}
