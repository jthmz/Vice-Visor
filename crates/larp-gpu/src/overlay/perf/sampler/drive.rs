//! Live speed, virtual drive ratio and NOS charge on both F9 panels.
use super::{Band, Row, Tone, line, right, span};
use crate::overlay::{blend, palette};
use std::sync::atomic::{AtomicU64, Ordering};

// Keep all fields in one word. The game callback never takes the sampler
// lock, even when the player is cycling F9. No other state is synchronized.
// High to low: 29 bits of uptime in ms, 7 of ratio in tenths, 20 of mm/s
// and 8 of power. The clock wraps every 6.2 days, including during a ride.
static DRIVE: AtomicU64 = AtomicU64::new(0);
const SPEED_MASK: u64 = (1 << 20) - 1;
const RATIO_SHIFT: u32 = 28;
const TIME_SHIFT: u32 = RATIO_SHIFT + 7;
const TIME_MASK: u64 = u64::MAX >> TIME_SHIFT;
const STALE_MS: u64 = 2_000;
const READY: [u8; 3] = [88, 245, 211];
const PULL: [u8; 3] = [102, 201, 255];
const ACTIVE: [u8; 3] = [255, 149, 82];
const CHARGING: [u8; 3] = [153, 184, 255];

fn now_ms() -> u64 {
    // SAFETY: a read of system uptime, with no arguments or prerequisites.
    unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() }
}

fn pack(speed_mps: f32, power: u32, now: u64) -> u64 {
    // Validate the entire high field before narrowing. Only an active CVT
    // may report a ratio. Bare 212 remains a pull with no ratio available.
    let mode = power & 255;
    let tenths = power >> 8;
    if !matches!((mode, tenths), (1 | 2 | 5 | 7 | 10 | 100..=212, 0) | (212, 45..=100))
        || !(0.0..=1_000.0).contains(&speed_mps)
    {
        return 0;
    }
    let speed = (speed_mps * 1_000.0).round() as u64;
    (now << TIME_SHIFT) | (u64::from(tenths) << RATIO_SHIFT) | (speed << 8) | u64::from(mode)
}

/// Publish the current driver's speed in meters per second and active power
/// multiplier (1, 2, 5, 7 or 10), Smooth in hundredths (100..=200),
/// Burst (201 ready, 202..=204 active, 205..=210 cooling down) or
/// virtual bike CVT (211 armed, 212 pulling, optionally OR'd with the
/// virtual drive ratio in tenths, 45..=100 shifted left by eight).
/// Pass power 0 on foot or when the link closes.
/// A stationary vehicle is still a valid reading.
pub fn publish_drive(speed_mps: f32, power: u32) {
    DRIVE.store(pack(speed_mps, power, now_ms()), Ordering::Relaxed);
}

fn fresh_power(sample: u64, now: u64) -> Option<u64> {
    (sample != 0 && (now.wrapping_sub(sample >> TIME_SHIFT) & TIME_MASK) < STALE_MS)
        .then_some(sample & 255)
}

/// The F10 indicator follows the driver's telemetry even when F9 is hidden.
/// Never infer an active assist from a button press or saved vehicle.
pub fn bike_cvt_enabled() -> bool {
    let sample = DRIVE.load(Ordering::Relaxed);
    matches!(fresh_power(sample, now_ms()), Some(211 | 212))
}

fn cvt_ratio(sample: u64, now: u64) -> Option<f32> {
    let tenths = (sample >> RATIO_SHIFT) & 127;
    (fresh_power(sample, now) == Some(212) && (45..=100).contains(&tenths))
        .then_some(tenths as f32 / 10.0)
}

/// The plugin's latest virtual reduction, from 4.5 to 10.0. Coasting,
/// stale samples and plugins reporting only pull state provide no ratio.
pub fn bike_cvt_ratio() -> Option<f32> {
    let sample = DRIVE.load(Ordering::Relaxed);
    cvt_ratio(sample, now_ms())
}

fn cvt_ink(neon: [u8; 3]) -> [u8; 3] {
    // Keep the light shades legible on the Paper theme.
    let p = palette();
    if p.bg[1] > 140 { blend(neon, p.fg, 0.60) } else { neon }
}

pub(super) fn rows(rows: &mut Vec<Row>) {
    let sample = DRIVE.load(Ordering::Relaxed);
    if sample != 0 {
        append(rows, sample, now_ms());
    }
}

fn append(rows: &mut Vec<Row>, sample: u64, now: u64) {
    // Keep the countdown and meter on the same snapshot, including when
    // the player gets off the vehicle between two sampler refreshes.
    let Some(speed) = render(sample, now) else {
        return;
    };
    rows.push(speed);
    let power = sample & 255;
    if matches!(power, 211 | 212) {
        // Keep the two rows together through throttle changes. Blend the
        // accent as the drive shifts. Show the same ratio the audio reads.
        let drive = if let Some(ratio) = cvt_ratio(sample, now) {
            let color = blend(PULL, [255, 133, 193], (ratio - 4.5) / 5.5);
            line("Virtual drive", format!("{ratio:.1}:1"), Tone::Rgb(cvt_ink(color)))
        } else if power == 211 {
            line("Virtual drive", "Ready", Tone::Rgb(cvt_ink(READY)))
        } else {
            line("Virtual drive", "Ratio n/a", Tone::Dim)
        };
        rows.push(drive);
        return;
    }
    let (lit, start, end) = match power {
        201 => (6, [75, 182, 255], READY),
        202..=204 => (2 * (power - 201), [255, 94, 164], ACTIVE),
        205..=210 => (210 - power, [154, 131, 255], CHARGING),
        _ => return,
    };

    // The exact seconds come from the plugin. Drain two cells per second
    // of boost and refill one per second of recharge. No animation clock.
    // Five 3-pixel gaps on the 360-pixel panel leave six equal cells.
    const GAP: u16 = 549;
    const CELL: u16 = (u16::MAX - 5 * GAP) / 6;
    let p = palette();
    let mut parts = Vec::with_capacity(11);
    for i in 0..6 {
        if i > 0 {
            parts.push((GAP, p.bg));
        }
        let color = if i < lit {
            let neon = blend(start, end, i as f32 / 5.0);
            // Keep the mint charge visible against Paper's pale track.
            if p.bg[1] > 140 {
                blend(neon, p.fg, 0.40)
            } else {
                neon
            }
        } else {
            p.surface_hover
        };
        parts.push((CELL, color));
    }
    rows.push(Row {
        band: Band::Meter {
            parts,
            mark: None,
            thick: 5,
        },
        spans: Vec::new(),
    });
}

fn render(sample: u64, now: u64) -> Option<Row> {
    let power = fresh_power(sample, now)?;
    let accent = match power {
        1 => [93, 191, 255],
        2 => [78, 237, 196],
        5 => [255, 133, 157],
        7 => [206, 158, 255],
        10 => [255, 107, 198],
        100..=200 => [244, 202, 113],
        201 => READY,
        202..=204 => ACTIVE,
        205..=210 => CHARGING,
        211 => cvt_ink(READY),
        212 => cvt_ink(PULL),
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
        211 => "CVT ARMED".to_owned(),
        212 => "CVT PULL".to_owned(),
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
            (25.0, 213),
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
    fn only_active_cvt_accepts_a_valid_ratio_without_truncating_other_bits() {
        let now = (TIME_MASK + 1) * 3 - 10;
        for mode in 0..=255 {
            for tenths in 1..=128 {
                let sample = pack(1_000.0, (tenths << 8) | mode, now);
                if mode != 212 || !(45..=100).contains(&tenths) {
                    assert_eq!(sample, 0, "mode {mode}, tenths {tenths}");
                    continue;
                }
                assert_eq!(fresh_power(sample, now), Some(212));
                assert_eq!(cvt_ratio(sample, now + 1_999), Some(tenths as f32 / 10.0));
                assert_eq!(cvt_ratio(sample, now + 2_000), None);
                assert_eq!(cvt_ratio(sample, now - 1), None);
                let row = render(sample, now + 15).unwrap();
                assert_eq!(row.spans[0].text, "2237 mph / 3600 km/h");
                assert_eq!(row.spans[1].text, "CVT PULL");
            }
        }
        for bit in 15..32 {
            assert_eq!(pack(10.0, (1 << bit) | (74 << 8) | 212, now), 0);
        }
        for power in [0, 1, 10, 201, 211, 212] {
            assert_eq!(cvt_ratio(pack(10.0, power, now), now), None);
        }
    }

    fn driving_preview() -> crate::overlay::Panel {
        crate::overlay::Panel {
            columns: super::super::COLUMNS,
            rows: vec![Row {
                band: Band::Head,
                spans: vec![span(0, "60", Tone::Heading), span(5, "fps", Tone::Dim)],
            }],
        }
    }

    #[test]
    fn cvt_ratio_and_speed_share_one_sample_and_keep_the_same_height() {
        let mut preview = driving_preview();
        for (speed, power, expected) in [
            (0.0, 211, "Ready"),
            (6.0, (100 << 8) | 212, "10.0:1"),
            (26.0, (74 << 8) | 212, "7.4:1"),
            (50.0, (45 << 8) | 212, "4.5:1"),
            (12.0, 212, "Ratio n/a"),
        ] {
            let sample = pack(speed, power, TIME_MASK - 30);
            let mut rows = Vec::new();
            append(&mut rows, sample, TIME_MASK + 10);
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0], render(sample, TIME_MASK + 10).unwrap());
            assert_eq!(rows[1].band, Band::Plain);
            let spans = &rows[1].spans;
            assert_eq!(spans[0].text, "Virtual drive");
            assert_eq!(spans[1].text, expected);
            assert!(spans[0].text.len() < usize::from(spans[1].column));
            assert_eq!(usize::from(spans[1].column) + expected.len(), usize::from(preview.columns));
            if power != 212 {
                preview.rows.append(&mut rows);
            }
            rows.clear();
            append(&mut rows, sample, TIME_MASK - 30 + STALE_MS);
            assert!(rows.is_empty());
        }
        crate::overlay::preview(&preview, false, "f9-cvt");
    }

    #[test]
    fn nos_cells_follow_the_live_timer_and_share_its_expiry() {
        let p = palette();
        let mut preview = driving_preview();
        for (power, lit) in [
            (201, 6),
            (204, 6),
            (203, 4),
            (202, 2),
            (210, 0),
            (209, 1),
            (208, 2),
            (207, 3),
            (206, 4),
            (205, 5),
        ] {
            let sample = pack(15.0, power, 10);
            let mut rows = Vec::new();
            append(&mut rows, sample, 10);
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0], render(sample, 10).unwrap());
            let Band::Meter { parts, .. } = &rows[1].band else {
                panic!("missing NOS gauge");
            };
            assert_eq!(parts.len(), 11);
            assert_eq!(parts.iter().map(|v| u32::from(v.0)).sum::<u32>(), 65535);
            for (i, &(_, color)) in parts.iter().enumerate() {
                if i % 2 == 1 {
                    assert_eq!(color, p.bg);
                } else {
                    assert_eq!(color != p.surface_hover, i / 2 < lit, "power {power}");
                }
            }
            if matches!(power, 201 | 203 | 207) {
                preview.rows.append(&mut rows);
            }
            rows.clear();
            append(&mut rows, sample, 10 + STALE_MS);
            assert!(rows.is_empty());
        }
        crate::overlay::preview(&preview, false, "f9-nos");
    }

    #[test]
    fn other_tunes_keep_the_single_speed_row() {
        for power in [1, 2, 5, 7, 10, 100, 150, 200] {
            let mut rows = Vec::new();
            append(&mut rows, pack(15.0, power, 10), 10);
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].band, Band::Section);
        }
    }

    #[test]
    fn burst_and_cvt_report_distinct_states_at_any_speed() {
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
            (211, "CVT ARMED"),
            (212, "CVT PULL"),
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
