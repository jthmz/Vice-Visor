//! Two original, quiet menu cues on the verified DualSense USB front pair.
//! To check manually, start with one wired controller, no wired headset,
//! feedback and haptics enabled, and VICE_VISOR_PAD_AUDIO=1. Open F10 and
//! close it after a second. Expect an ascending then descending two-note
//! cue on the pad, with the usual vibration and no change to game audio.
//! Repeat with the variable unset, a jack attached or Bluetooth: no cues.
//! Firmware or Windows can silence the speaker. The HID bridge can briefly
//! select the pad speaker for a cue. Do not use the pad as a Windows default
//! audio device. No Windows routing or volume is changed.

use super::RATE;

const NOTE: usize = RATE as usize * 60 / 1000;
const LENGTH: usize = 2 * NOTE;
const PEAK: f32 = 0.045;
// Limit speaker-only buffering to 6 ms even when the haptic ring is empty.
const AHEAD: usize = RATE as usize * 6 / 1000;

pub(super) fn opted_in(value: Option<&str>) -> bool {
    value == Some("1")
}

/// Compare the adapter instance, never the user-editable endpoint label.
pub(super) fn sony_usb(instance: &str) -> bool {
    let mut parts = instance.split('\\');
    let (Some(bus), Some(device), Some(serial), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    if !bus.eq_ignore_ascii_case("USB") || serial.is_empty() {
        return false;
    }
    let mut ids = device.split('&');
    let (Some(vendor), Some(product)) = (ids.next(), ids.next()) else {
        return false;
    };
    vendor.eq_ignore_ascii_case("VID_054C")
        && (product.eq_ignore_ascii_case("PID_0CE6") || product.eq_ignore_ascii_case("PID_0DF2"))
        && ids.all(|id| {
            id.len() == 5
                && id.get(..3).is_some_and(|s| s.eq_ignore_ascii_case("MI_"))
                && id.as_bytes()[3..].iter().all(u8::is_ascii_hexdigit)
        })
}

#[derive(Default)]
pub(super) struct Cue {
    previous: Option<bool>,
    rising: bool,
    remaining: usize,
}

impl Cue {
    pub(super) fn playing(&self) -> bool {
        self.remaining != 0
    }

    /// No replay on connection, unmute, or return from a disabled state.
    pub(super) fn observe(&mut self, allowed: bool, open: bool) {
        if !allowed {
            *self = Self::default();
        } else if self.previous.replace(open) == Some(!open) && self.remaining == 0 {
            self.rising = open;
            self.remaining = LENGTH;
        }
    }

    pub(super) fn frames(&self, got: usize, want: usize, padding: usize) -> usize {
        got.max(self.remaining.min(want).min(AHEAD.saturating_sub(padding)))
    }

    /// Called after interleave has zeroed unused frames. No gain from the
    /// actuator controls, heap allocation or queued menu event backlog.
    pub(super) fn mix(&mut self, out: &mut [f32]) {
        for frame in out.chunks_exact_mut(4).take(self.remaining) {
            let index = LENGTH - self.remaining;
            let t = index % NOTE;
            let high = self.rising == (index >= NOTE);
            let frequency = if high { 988.0 } else { 659.25 };
            let phase = std::f32::consts::TAU * frequency * t as f32 / RATE as f32;
            let envelope = (std::f32::consts::PI * t as f32 / (NOTE - 1) as f32).sin();
            let sample = PEAK * envelope * envelope * phase.sin();
            // DualSense routes the right channel to the internal mono speaker.
            frame[1] = sample;
            self.remaining -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_opt_in_and_hardware_identity() {
        assert!(opted_in(Some("1")));
        for val in [None, Some(""), Some("0"), Some("true"), Some(" 1")] {
            assert!(!opted_in(val));
        }
        assert!(sony_usb(r"USB\VID_054C&PID_0CE6&MI_00\7&1234"));
        assert!(sony_usb(r"usb\vid_054c&pid_0df2\edge"));
        for bad in [
            "Speakers (DualSense Wireless Controller)",
            r"BTHENUM\VID_054C&PID_0CE6\1",
            r"USB\VID_054C&PID_09CC\1",
            r"USB\VID_054C&PID_0CE60\1",
            r"USB\VID_1020&PID_0CE6\1",
            r"USB\VID_054C&PID_0CE6&MI_00\",
        ] {
            assert!(!sony_usb(bad));
        }
    }

    #[test]
    fn both_cues_are_finite_quiet_and_preserve_actuators() {
        let mut cue = Cue::default();
        cue.observe(true, false);
        assert_eq!(cue.frames(0, 1200, 0), 0);
        let mut first = 0.0;
        for open in [true, false] {
            cue.observe(true, open);
            assert_eq!(cue.frames(0, 1200, 0), AHEAD);
            assert_eq!(cue.frames(256, 1200, AHEAD), 256);
            assert_eq!(cue.frames(0, 1200, AHEAD), 0);
            let mut out = vec![0.; 4 * (LENGTH + 4)];
            super::super::interleave(&[[0.125, -0.25]; 16], 2., 4, &mut out);
            for chunk in out.chunks_mut(4 * 113) {
                cue.mix(chunk);
                cue.observe(true, open);
            }
            for (i, frame) in out.chunks_exact(4).enumerate() {
                assert!(frame[1].abs() <= PEAK && frame[0] == 0.);
                assert_eq!(frame[2..], if i < 16 { [0.25, -0.5] } else { [0., 0.] });
            }
            assert!(out[4 * 700 + 1].abs() > 0.001);
            assert_ne!(first, out[4 * 700 + 1]);
            first = out[4 * 700 + 1];
            assert!(out[4 * LENGTH..].iter().all(|&s| s == 0.));
            assert_eq!(cue.frames(0, 80, 0), 0);
        }
    }

    #[test]
    fn losing_the_pad_or_muting_cancels_without_replay() {
        let mut cue = Cue::default();
        cue.observe(true, true);
        cue.observe(true, false);
        assert!(cue.playing());
        assert_eq!(cue.frames(0, 20, 0), 20);
        cue.observe(false, false);
        assert!(!cue.playing());
        cue.observe(true, true);
        assert_eq!(cue.frames(0, 20, 0), 0);
    }
}
