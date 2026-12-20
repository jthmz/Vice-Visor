//! Live speed, virtual drive ratio and NOS charge on both F9 panels.
use super::{Band, Row, Tone, line, right, span};
use crate::overlay::{blend, palette};
use std::sync::atomic::{AtomicU64, Ordering};

// Keep all fields in one word. The game callback never takes the sampler
// lock, even when the player is cycling F9. No other state is synchronized.
// High to low: 28 bits of uptime in ms, Ultra and Extended flags, 6 of CVT
// state, 20 of mm/s and 8 of base tune. The clock wraps every 3.1 days.
static DRIVE: AtomicU64 = AtomicU64::new(0);
const SPEED_MASK: u64 = (1 << 20) - 1;
const CVT_SHIFT: u32 = 28;
const EXTENDED: u64 = 1 << (CVT_SHIFT + 6);
const ULTRA: u64 = 1 << (CVT_SHIFT + 7);
const TIME_SHIFT: u32 = CVT_SHIFT + 8;
// 0 = no CVT, 1 = armed, 2 = legacy pull without ratio, 3..=58 = 45..=100 tenths.
const RATIO_BIAS: u64 = 45 - 3;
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
    if !(0.0..=1_000.0).contains(&speed_mps) {
        return 0;
    }
    let speed = (speed_mps * 1_000.0).round() as u64;
    let sample = (now << TIME_SHIFT) | (speed << 8);
    // Validate the whole wire value. Non-CVT and legacy bare pulls
    // cannot carry auxiliary data. Only a pulling CVT may send a ratio.
    if matches!(power, 1 | 2 | 5 | 7 | 10 | 100..=210 | 214..=224) {
        return sample | u64::from(power);
    }
    let base = (power >> 16) & 255;
    if power >> 26 != 0 || !matches!(base, 0 | 2 | 5 | 7 | 10 | 100..=210) {
        return 0;
    }
    let state = match (power & 255, (power >> 8) & 255) {
        (211, 0) => 1,
        (212, 0) if power == 212 => 2,
        (212, tenths @ 45..=100) => u64::from(tenths) - RATIO_BIAS,
        _ => return 0,
    };
    let assist = if power & (1 << 24) != 0 { EXTENDED } else { 0 };
    let ultra = if power & (1 << 25) != 0 { ULTRA } else { 0 };
    sample | ultra | assist | (state << CVT_SHIFT) | u64::from(base)
}

/// Publish the current driver's speed in meters per second and active power
/// multiplier (1, 2, 5, 7 or 10), Smooth in hundredths (100..=200),
/// Burst (201 ready, 202..=204 active, 205..=210 cooling down) or
/// virtual bike CVT (211 armed, 212 pulling, optionally OR'd with the
/// virtual drive ratio in tenths, 45..=100 shifted left by eight).
/// FAN-E 72V uses 214 armed or 215 pulling, with no additional flags.
/// Boomazoom flight uses 216 armed, 217 thrust, 218 glide or 224 afterburner. Ground
/// rockets use 219..=221 (Street) or 222..=223 (Grip), without flags.
/// CVT may include the base tune in bits 16..23 (zero for stock) and
/// extended assist in bit 24 and an active Ultra Bee or Ember MX ride in bit 25.
/// All higher bits are reserved.
/// Pass power 0 on foot or when the link closes.
/// A stationary vehicle is still a valid reading.
pub fn publish_drive(speed_mps: f32, power: u32) {
    let now = now_ms();
    let sample = pack(speed_mps, power, now);
    DRIVE.store(sample, Ordering::Relaxed);
    static PROBE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
        std::env::var("VICE_VISOR_BIKE_LAB").as_deref() == Ok("1")
            && std::env::var("VICE_VISOR_RIDE_REPLAY").as_deref() == Ok("1")
    });
    if *PROBE && sample != 0 {
        tracing::info!(speed_mps, mode=power & 255, tenths=(power >> 8) & 255,
            base=(power >> 16) & 255, extended=(power & (1 << 24)) != 0,
            ultra=(power & (1 << 25)) != 0, "Ride test speed");
    }
}

fn cvt_state(sample: u64) -> u64 {
    (sample >> CVT_SHIFT) & 63
}

fn fresh_power(sample: u64, now: u64) -> Option<u64> {
    (sample != 0 && (now.wrapping_sub(sample >> TIME_SHIFT) & TIME_MASK) < STALE_MS)
        .then_some(match cvt_state(sample) {
            0 => sample & 255,
            1 => 211,
            _ => 212,
        })
}

fn cvt_stack(sample: u64, now: u64) -> Option<(u32, bool)> {
    matches!(fresh_power(sample, now), Some(211 | 212))
        .then_some(((sample & 255) as u32, sample & EXTENDED != 0))
}

/// F10 must not restart a running burst or displace a scooter controller.
/// Read the base tune even when F9 also reports a virtual drive ratio.
#[derive(Debug, PartialEq, Eq)]
pub enum BurstState {
    NoDriver,
    Jets,
    FanE,
    Available,
    Equipped(String),
}

fn burst_state(sample: u64, now: u64) -> BurstState {
    match fresh_power(sample, now) {
        None => BurstState::NoDriver,
        Some(214 | 215) => BurstState::FanE,
        Some(216..=224) => BurstState::Jets,
        Some(_) => match sample & 255 {
            tune @ 201..=210 => BurstState::Equipped(tune_label(tune, false)),
            _ => BurstState::Available,
        },
    }
}

pub fn nos_burst_state() -> BurstState {
    burst_state(DRIVE.load(Ordering::Relaxed), now_ms())
}

/// The menu follows the live driver, never a saved acceleration setting.
pub fn fan_e_enabled() -> bool {
    matches!(fresh_power(DRIVE.load(Ordering::Relaxed), now_ms()), Some(214 | 215))
}

/// Show only the flight state the plugin last observed on the current ride.
/// Confirmation alone never arms the menu or carries flight into Garage.
pub fn rocket_flight_status() -> Option<&'static str> {
    match fresh_power(DRIVE.load(Ordering::Relaxed), now_ms())? {
        216 => Some("On / Ready"),
        217 => Some("On / Thrust"),
        218 => Some("On / Glide"),
        224 => Some("On / Afterburner"),
        _ => None,
    }
}

fn road_grip(sample: u64, now: u64) -> Option<bool> {
    match fresh_power(sample, now)? {
        219..=221 => Some(false),
        222 | 223 => Some(true),
        _ => None,
    }
}

/// Read the driver's active traction mode. A stale or airborne flight
/// sample must never arm the road menu on a different ride.
pub fn rocket_road_grip() -> Option<bool> {
    road_grip(DRIVE.load(Ordering::Relaxed), now_ms())
}

/// Live base tune (0 means stock) and extended assist for F10.
/// Both fields expire together on dismount or loss of the plugin feed.
pub fn bike_cvt_stack() -> Option<(u32, bool)> {
    let sample = DRIVE.load(Ordering::Relaxed);
    cvt_stack(sample, now_ms())
}

fn assist_mph(sample: u64, extended: bool) -> u32 {
    let base = if extended { 150 } else { 120 };
    if sample & ULTRA != 0 { base + 15 } else { base }
}

/// The last live driver's CVT assist range. A parked model, a saved tune
/// or a different Manchez cannot select the Ultra Bee / Ember MX range.
pub fn bike_cvt_assist_mph() -> Option<u32> {
    let sample = DRIVE.load(Ordering::Relaxed);
    cvt_stack(sample, now_ms()).map(|(_, extended)| assist_mph(sample, extended))
}

/// The F10 indicator follows the driver's telemetry even when F9 is hidden.
/// Never infer an active assist from a button press or saved vehicle.
pub fn bike_cvt_enabled() -> bool {
    bike_cvt_stack().is_some()
}

fn cvt_ratio(sample: u64, now: u64) -> Option<f32> {
    let tenths = cvt_state(sample) + RATIO_BIAS;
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
        let now = now_ms();
        append(rows, sample, now);
        if fresh_power(sample, now).is_some()
            && let Some((bike, peak, best)) = crate::emoto::ride_result()
        {
            let label = format!("{}  /  Peak", bike.label());
            rows.push(line(&label, format!("{peak:.1} mph"), Tone::Rgb(cvt_ink(READY))));
            if let Some(seconds) = best {
                rows.push(line("Best 0-60 mph", format!("{seconds:.2} s"), Tone::Rgb(cvt_ink(PULL))));
            }
        }
    }
}

fn append(rows: &mut Vec<Row>, sample: u64, now: u64) {
    // Keep the countdown and meter on the same snapshot, including when
    // the player gets off the vehicle between two sampler refreshes.
    let Some(speed) = render(sample, now) else {
        return;
    };
    rows.push(speed);
    if crate::emoto::chain_broken() {
        rows.push(line("Chain snapped", "Vehicle > Repair", Tone::Rgb(ACTIVE)));
        return;
    }
    if let Some((base, extended)) = cvt_stack(sample, now) {
        // Keep the two rows together through throttle changes. Blend the
        // accent as the drive shifts. Show the same ratio the audio reads.
        let mph = assist_mph(sample, extended);
        let label = match (base, mph != 120) {
            (0, false) => "Virtual drive".to_owned(),
            (0, true) => format!("{mph} mph assist"),
            (_, false) => tune_label(u64::from(base), false),
            (_, true) => format!("{} / {mph} mph", tune_label(u64::from(base), false)),
        };
        let drive = if let Some(ratio) = cvt_ratio(sample, now) {
            let color = blend(PULL, [255, 133, 193], (ratio - 4.5) / 5.5);
            line(&label, format!("{ratio:.1}:1"), Tone::Rgb(cvt_ink(color)))
        } else if cvt_state(sample) == 1 {
            line(&label, "Ready", Tone::Rgb(cvt_ink(READY)))
        } else {
            line(&label, "Ratio n/a", Tone::Dim)
        };
        rows.push(drive);
        return;
    }
    let power = sample & 255;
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
        214 => READY,
        215 => PULL,
        216 | 219 | 222 => cvt_ink(READY),
        217 | 220 => cvt_ink(ACTIVE),
        218 => cvt_ink(PULL),
        221 => cvt_ink([255, 173, 77]),
        223 => cvt_ink([84, 248, 198]),
        224 => cvt_ink([255, 139, 67]),
        _ => return None,
    };
    let mps = ((sample >> 8) & SPEED_MASK) as f64 / 1_000.0;
    let mut speed = format!(
        "{} mph / {} km/h",
        (mps / 0.44704).round(),
        (mps * 3.6).round()
    );
    if matches!(power, 100..=200) && speed.len() >= 18 {
        speed = speed.replace(" / ", "/");
    }
    let label = tune_label(power, speed.len() >= 18);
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

// Keep each compact label to nine columns, leaving a one-column gap even
// beside two four-digit speeds. The stacked row has room for full names.
fn tune_label(power: u64, compact: bool) -> String {
    match power {
        100..=200 => {
            let mode = if compact { "S" } else { "Smooth" };
            format!("{mode} {}.{:02}x", power / 100, power % 100)
        }
        201 => "NOS READY".to_owned(),
        202..=204 => format!("NOS 5x {}s", power - 201),
        205..=210 => format!("NOS in {}s", power - 204),
        211 => "CVT ARMED".to_owned(),
        212 => "CVT PULL".to_owned(),
        214 => "72V READY".to_owned(),
        215 => "72V PULL".to_owned(),
        216 => "JET READY".to_owned(),
        217 => "JET POWER".to_owned(),
        218 => "JET GLIDE".to_owned(),
        219 => "ROAD IDLE".to_owned(),
        220 => "ROAD JETS".to_owned(),
        221 => "WHEELSPIN".to_owned(),
        222 => "GRIP IDLE".to_owned(),
        223 => "GRIP JETS".to_owned(),
        224 => "AFTERBURN".to_owned(),
        _ => format!("Power {power}x"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fan_e_reports_real_speed_without_a_cvt_or_gear_ratio() {
        for (wire, label) in [(214u32, "72V READY"), (215, "72V PULL")] {
            let sample = pack(10.0, wire, 100);
            let row = render(sample, 200).unwrap();
            assert_eq!(row.spans[0].text, "22 mph / 36 km/h");
            assert_eq!(row.spans[1].text, label);
            assert_eq!(cvt_stack(sample, 101), None);
            assert_eq!(cvt_ratio(sample, 101), None);
            assert!(render(sample, 2_100).is_none());
            assert_eq!(pack(10.0, wire | (1 << 24), 100), 0);
        }
    }

    #[test]
    fn quick_nos_reads_the_base_tune_and_expires_with_the_driver() {
        use BurstState::*;
        let at = |wire| burst_state(pack(0., wire, 100), 110);
        assert_eq!(at(0), NoDriver);
        assert_eq!(at(1), Available);
        assert_eq!(at(211), Available);
        for mode in 214..=215 { assert_eq!(at(mode), FanE); }
        for mode in 216..=224 { assert_eq!(at(mode), Jets); }
        for mode in 201..=210 {
            let status = Equipped(tune_label(mode.into(), false));
            assert_eq!(at(mode), status);
            assert_eq!(at(211 | mode << 16), status);
            assert_eq!(at(212 | 60 << 8 | mode << 16), status);
            assert_eq!(burst_state(pack(1., mode, 100), 2100), NoDriver);
        }
    }

    #[test]
    fn rocket_states_show_real_speed_and_expire_without_a_ratio_or_nos_meter() {
        for (wire, label) in [(216, "JET READY"), (217, "JET POWER"), (218, "JET GLIDE"), (224, "AFTERBURN")] {
            let sample = pack(30.0, wire, 100);
            let mut rows = Vec::new();
            append(&mut rows, sample, 200);
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].spans[0].text, "67 mph / 108 km/h");
            assert_eq!(rows[0].spans[1].text, label);
            assert_eq!(cvt_stack(sample, 200), None);
            assert_eq!(cvt_ratio(sample, 200), None);
            assert_eq!(fresh_power(sample, 2_100), None);
            for extra in [1 << 8, 5 << 16, 1 << 24, 1 << 25] {
                assert_eq!(pack(30.0, wire | extra, 100), 0);
            }
        }
        assert_eq!(pack(30.0, 225, 100), 0);
    }

    #[test]
    fn road_rockets_publish_measured_speed_and_expire_with_the_ride() {
        for (wire, label) in [(219, "ROAD IDLE"), (220, "ROAD JETS"), (221, "WHEELSPIN"),
                              (222, "GRIP IDLE"), (223, "GRIP JETS")] {
            let sample = pack(44.704, wire, 100);
            let mut rows = Vec::new();
            append(&mut rows, sample, 200);
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].spans[0].text, "100 mph / 161 km/h");
            assert_eq!(rows[0].spans[1].text, label);
            assert!(label.len() <= 9);
            assert_eq!(road_grip(sample, 200), Some(wire >= 222));
            assert_eq!(road_grip(sample, 2_100), None);
            assert_eq!(cvt_stack(sample, 200), None);
            for extra in [1 << 8, 5 << 16, 1 << 24, 1 << 25] {
                assert_eq!(pack(0., wire | extra, 100), 0);
            }
        }
        for wire in [0, 1, 201, 214, 216, 217, 218, 224] {
            assert_eq!(road_grip(pack(0., wire, 100), 200), None);
        }
    }

    #[test]
    fn boomazoom_high_speed_keeps_the_mode_and_fits_the_f9_row() {
        // The telemetry range is independent of the scooter's thrust.
        // Four-digit readings must not overlap the label or set CVT bits.
        for (mode, label) in [
            (201, "NOS READY"), (204, "NOS 5x 3s"), (210, "NOS in 6s"),
            (216, "JET READY"), (217, "JET POWER"), (218, "JET GLIDE"),
            (219, "ROAD IDLE"), (220, "ROAD JETS"), (221, "WHEELSPIN"),
            (222, "GRIP IDLE"), (223, "GRIP JETS"), (224, "AFTERBURN"),
        ] {
            for (mps, speed) in [
                (223.52, "500 mph / 805 km/h"),
                (447.04, "1000 mph / 1609 km/h"),
                (1_000., "2237 mph / 3600 km/h"),
            ] {
                let sample = pack(mps, mode, 100);
                let row = render(sample, 200).unwrap();
                assert_eq!(row.spans[0].text, speed);
                assert_eq!(row.spans[1].text, label);
                assert!(speed.len() < usize::from(row.spans[1].column));
                assert_eq!(cvt_stack(sample, 200), None);
                assert_eq!(road_grip(sample, 200), (219..=223).contains(&mode).then_some(mode >= 222));
                assert!(render(sample, 2_100).is_none());
            }
            assert_eq!(pack(1_000.1, mode, 100), 0);
        }
    }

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
        for bit in [15].into_iter().chain(26..32) {
            assert_eq!(pack(10.0, (1 << bit) | (74 << 8) | 212, now), 0);
        }
        for power in [0, 1, 10, 201, 211, 212] {
            assert_eq!(cvt_ratio(pack(10.0, power, now), now), None);
        }
    }

    #[test]
    fn cvt_base_and_assist_are_checked_before_packing_and_expire_with_the_ratio() {
        let now = TIME_MASK - 10;
        for base in 0..=255 {
            for (extended, ultra, mph) in [
                (false, false, 120), (true, false, 150),
                (false, true, 135), (true, true, 165),
            ] {
                let extra = (base << 16) | (u32::from(extended) << 24) | (u32::from(ultra) << 25);
                for mode in [211, 212 | (45 << 8), 212 | (100 << 8)] {
                    let sample = pack(1_000., mode | extra, now);
                    if !matches!(base, 0 | 2 | 5 | 7 | 10 | 100..=210) {
                        assert_eq!(sample, 0, "unexpected base tune {base}");
                        continue;
                    }
                    assert_eq!(cvt_stack(sample, now + 1_999), Some((base, extended)));
                    assert_eq!(assist_mph(sample, extended), mph);
                    assert_eq!(fresh_power(sample, now), Some(u64::from(mode & 255)));
                    assert_eq!(cvt_ratio(sample, now), (mode != 211).then_some((mode >> 8) as f32 / 10.));
                    assert_eq!(cvt_stack(sample, now + 2_000), None);
                    assert_eq!(cvt_stack(sample, now - 1), None);
                    assert_eq!(cvt_ratio(sample, now + 2_000), None);
                    let mut rows = Vec::new();
                    append(&mut rows, sample, now + 20);
                    assert_eq!(rows.len(), 2);
                    if ultra {
                        assert!(rows[1].spans[0].text.contains(&format!("{mph} mph")));
                    }
                    for row in rows {
                        assert!(row.spans[0].text.len() < usize::from(row.spans[1].column));
                    }
                }
                if extra != 0 {
                    for mode in [0, 1, 5, 100, 200, 204, 210, 212, 213, 211 | (74 << 8),
                        212 | (44 << 8), 212 | (101 << 8), 212 | (200 << 8)] {
                        assert_eq!(pack(25., mode | extra, now), 0);
                    }
                }
            }
        }
        assert_eq!(cvt_stack(pack(10., 212, now), now), Some((0, false)));
        for power in [0, 1, 10, 100, 201, 210] {
            assert_eq!(cvt_stack(pack(10., power, now), now), None);
        }
    }

    #[test]
    fn stacked_tunes_share_the_ratio_row_and_keep_the_live_nos_timer() {
        let mut preview = driving_preview();
        for (base, extended, label) in [
            (0, true, "150 mph assist"),
            (10, false, "Power 10x"),
            (10, true, "Power 10x / 150 mph"),
            (175, true, "Smooth 1.75x / 150 mph"),
            (201, false, "NOS READY"),
            (203, true, "NOS 5x 2s / 150 mph"),
            (210, true, "NOS in 6s / 150 mph"),
        ] {
            let extra = (base << 16) | (u32::from(extended) << 24);
            for (mode, name, value) in [(211, "CVT ARMED", "Ready"), (212 | (74 << 8), "CVT PULL", "7.4:1")] {
                let mut rows = Vec::new();
                append(&mut rows, pack(30., mode | extra, 10), 10);
                assert_eq!(rows.len(), 2);
                assert_eq!(rows[0].spans[0].text, "67 mph / 108 km/h");
                assert_eq!(rows[0].spans[1].text, name);
                assert_eq!(rows[1].spans[0].text, label);
                assert_eq!(rows[1].spans[1].text, value);
                if mode != 211 && extended {
                    preview.rows.append(&mut rows);
                }
            }
        }
        crate::overlay::preview(&preview, false, "f9-cvt-stack");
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
