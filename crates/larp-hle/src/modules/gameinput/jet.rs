//! Read-only link from GameInput to the optional Boomazoom pilot.
//! The vehicle action map can mask lean while the driving stick is live.

use super::{PadState, f10_open, fitting, host, now};
use std::sync::atomic::{AtomicU64, Ordering};

// One word keeps the stick and its poll time together without making the
// script thread lock the input hub. The poll clock counts microseconds.
const MAX_AGE_MS: u32 = 64; // eight ordinary polls
const MISSING: u64 = f32::NAN.to_bits() as u64;
static LAST: AtomicU64 = AtomicU64::new(MISSING);

fn encode(pad: PadState, micros: u64, enabled: bool) -> u64 {
    if !enabled || !(-1.0..=1.0).contains(&pad.left_y) {
        return MISSING;
    }
    // GameInput is up-positive. The pilot pulls back to climb. Leave the
    // dead zone to RocketFlight and preserve the title's button mapping.
    ((micros / 1000) << 32) | u64::from((-pad.left_y).to_bits())
}

fn decode(sample: u64, micros: u64) -> Option<f32> {
    let age = ((micros / 1000) as u32).wrapping_sub((sample >> 32) as u32);
    let pitch = f32::from_bits(sample as u32);
    (age <= MAX_AGE_MS && pitch.is_finite()).then_some(pitch)
}

pub(super) fn publish(pad: PadState, micros: u64, enabled: bool) {
    LAST.store(encode(pad, micros, enabled), Ordering::Release);
}

/// Called on the game script thread. Recheck focus and capture in case
/// they changed since the last poll. Do not traverse mutable HUD objects.
pub fn jet_pitch() -> Option<f32> {
    if !host::focused() || f10_open() || fitting::active() || larp_gpu::pipeline::holding_input()
        || crate::mouselook::story_clock_ms().is_none() || crate::mouselook::story_menu_paused()
    {
        return None;
    }
    let sample = LAST.load(Ordering::Acquire);
    decode(sample, now())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::gameinput::{merged, with_keys};

    fn stick(y: f32) -> PadState {
        PadState { left_y: y, ..PadState::default() }
    }

    #[test]
    fn jet_pitch_reads_merged_stick_and_keyboard_lean_without_capturing_input() {
        let script = PadState { left_y: -1., right_y: 1., ..PadState::default() };
        let pad = merged(&[Some(script), Some(stick(0.25))]);
        let read = |pad| decode(encode(pad, 40_000, true), 40_001);
        assert_eq!(read(pad), Some(1.));
        assert_eq!(read(with_keys(pad, &stick(1.))), Some(-1.));
        assert_eq!(read(with_keys(stick(-0.35), &stick(0.))), Some(0.35));
        assert_eq!(read(stick(0.)), Some(0.));
        assert_eq!(pad, script);
    }

    #[test]
    fn jet_pitch_discards_invalid_captured_and_expired_polls() {
        assert_eq!(decode(MISSING, 0), None);
        for axis in [f32::NAN, f32::INFINITY, -1.01, 1.01] {
            assert_eq!(decode(encode(stick(axis), 0, true), 1), None);
        }
        assert_eq!(decode(encode(stick(-1.), 0, false), 1), None);
        let start = u64::from(u32::MAX) * 1000;
        let sample = encode(stick(-0.5), start, true);
        assert_eq!(decode(sample, start + 8_000), Some(0.5));
        assert_eq!(decode(sample, start + 65_000), None);
        assert_eq!(decode(encode(stick(-0.5), start + 65_000, true), start + 65_000), Some(0.5));
    }
}
