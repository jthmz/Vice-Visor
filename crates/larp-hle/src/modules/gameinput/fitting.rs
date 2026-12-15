//! Keep gameplay neutral while the optional appearance editor has the player.
//! Its own Windows keyboard, XInput and HID reads are upstream of this filter.
use super::{KeyState, PadState};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use windows_sys::Win32::{
    Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT},
    System::Threading::{OpenEventW, SYNCHRONIZATION_SYNCHRONIZE, WaitForSingleObject},
};

// Outfit changes can briefly stall the editor for nearly a second. A normal
// close has its own signal, so only a missing editor needs this timeout.
const GRACE: Duration = Duration::from_millis(1500);
const RETRY: Duration = Duration::from_millis(64);
const HANDOFF: Duration = Duration::from_millis(250);
const OPEN: &str = r"Local\ViceVisor.Fitting.v1.";
const END: &str = r"Local\ViceVisor.FittingEnd.v1.";

// Only the input poll consumes the auto-reset event. The window and native
// action threads see the same hold without consuming one another's pulses.
static ACTIVE: AtomicBool = AtomicBool::new(false);
static EXPECTED: AtomicBool = AtomicBool::new(false);

// F10 releases capture as soon as the selection button is up. A successful
// wardrobe request can still be waiting for the editor's first script tick.
pub(crate) fn expect_editor() {
    EXPECTED.store(true, Ordering::Release);
}

pub(super) fn active() -> bool {
    ACTIVE.load(Ordering::Acquire)
}

#[derive(Default)]
struct Signal {
    handle: Option<OwnedHandle>,
    retry: Option<Instant>,
}

impl Signal {
    fn take(&mut self, prefix: &str, now: Instant) -> bool {
        if self.handle.is_none() {
            if self.retry.is_some_and(|next| now < next) {
                return false;
            }
            let name: Vec<_> = format!("{prefix}{}", std::process::id())
                .encode_utf16()
                .chain([0])
                .collect();
            // SAFETY: the NUL-terminated name lives through the call. Only
            // request SYNCHRONIZE, with no right to signal the editor.
            let raw = unsafe { OpenEventW(SYNCHRONIZATION_SYNCHRONIZE, 0, name.as_ptr()) };
            if raw.is_null() {
                self.retry = Some(now + RETRY);
                return false;
            }
            // SAFETY: OpenEventW returned a newly owned kernel handle.
            self.handle = Some(unsafe { OwnedHandle::from_raw_handle(raw) });
        }
        let handle = self.handle.as_ref().unwrap().as_raw_handle();
        // SAFETY: the handle remains owned for this nonblocking wait.
        match unsafe { WaitForSingleObject(handle, 0) } {
            WAIT_OBJECT_0 => true,
            WAIT_TIMEOUT => false,
            _ => {
                self.handle = None;
                self.retry = Some(now + RETRY);
                false
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Reader {
    end: Signal,
    heartbeat: Signal,
    gate: Gate,
}

impl Reader {
    fn sample(&mut self, now: Instant, pad: &mut PadState, keys: &mut Vec<KeyState>) -> bool {
        // The editor resets its heartbeat before a normal close. Drain End
        // first so a fresh heartbeat wins if it reopens between polls.
        let ended = self.end.take(END, now);
        let pulse = self.heartbeat.take(OPEN, now);
        self.gate.filter(now, ended, pulse, pad, keys)
    }

    pub(super) fn poll(&mut self, pad: &mut PadState, keys: &mut Vec<KeyState>) {
        let now = Instant::now();
        if EXPECTED.swap(false, Ordering::AcqRel) {
            self.gate.expect(now);
        }
        let captured = self.sample(now, pad, keys);
        if captured != active() {
            ACTIVE.store(captured, Ordering::Release);
        }
    }
}

// Keep only still-held inputs masked after close. A fresh F10 press or
// stick movement can work even if Y/Triangle or a bound key is still down.
#[derive(Default)]
struct Gate {
    until: Option<Instant>,
    buttons: u32,
    keys: [u64; 4],
    axes: [bool; 4],
}

impl Gate {
    fn expect(&mut self, now: Instant) {
        self.until = self.until.max(Some(now + HANDOFF));
    }

    fn filter(
        &mut self,
        now: Instant,
        ended: bool,
        pulse: bool,
        pad: &mut PadState,
        keys: &mut Vec<KeyState>,
    ) -> bool {
        if pulse {
            self.until = Some(now + GRACE);
        } else if ended || self.until.is_some_and(|at| now >= at) {
            self.until = None;
        }
        let capture = self.until.is_some();
        if !capture && self.buttons == 0 && self.keys == [0; 4] && self.axes == [false; 4] {
            return false;
        }
        let down = [
            pad.left_trigger > 0.25,
            pad.right_trigger > 0.25,
            pad.left_x.abs().max(pad.left_y.abs()) > 0.25,
            pad.right_x.abs().max(pad.right_y.abs()) > 0.25,
        ];
        // Track physical virtual keys before custom bindings, fallback gamepad
        // emulation and tap retention. Vehicle entry is rebindable.
        let mut still_down = [0_u64; 4];
        keys.retain(|key| {
            let vk = usize::from(key.virtual_key);
            let bit = 1_u64 << (vk % 64);
            if capture || self.keys[vk / 64] & bit != 0 {
                still_down[vk / 64] |= bit;
                false
            } else {
                true
            }
        });
        self.keys = still_down;
        if capture {
            self.buttons = pad.buttons;
            self.axes = down;
            *pad = PadState::default();
            return true;
        }
        self.buttons &= pad.buttons;
        pad.buttons &= !self.buttons;
        for (held, pressed) in self.axes.iter_mut().zip(down) {
            *held &= pressed;
        }
        if self.axes[0] {
            pad.left_trigger = 0.0;
        }
        if self.axes[1] {
            pad.right_trigger = 0.0;
        }
        if self.axes[2] {
            pad.left_x = 0.0;
            pad.left_y = 0.0;
        }
        if self.axes[3] {
            pad.right_x = 0.0;
            pad.right_y = 0.0;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::super::{A, MENU, RIGHT, RIGHT_SHOULDER, Y, fallback};
    use super::*;
    use windows_sys::Win32::System::Threading::{CreateEventW, ResetEvent, SetEvent};

    fn keys(codes: &[u8]) -> Vec<KeyState> {
        codes
            .iter()
            .map(|&virtual_key| KeyState {
                virtual_key,
                ..Default::default()
            })
            .collect()
    }

    #[test]
    fn a_held_vehicle_button_or_rebound_key_needs_a_fresh_press() {
        let mut gate = Gate::default();
        let now = Instant::now();
        let held = PadState {
            buttons: Y | RIGHT_SHOULDER | RIGHT,
            left_x: 0.8,
            right_trigger: 1.0,
            ..Default::default()
        };
        let mut pad = held;
        // Default vehicle entry, fallback Y, movement, and a custom extended key.
        let mut raw = keys(&[b'F', b'Y', b'W', 0xdc]);
        assert!(gate.filter(now, false, true, &mut pad, &mut raw));
        assert_eq!(pad, PadState::default());
        assert!(raw.is_empty());

        // A new F10 and an unrelated button still work on the closing poll.
        let mut pad = PadState {
            buttons: held.buttons | A,
            ..held
        };
        let mut raw = keys(&[b'F', b'Y', b'W', 0xdc, 0x79]);
        assert!(!gate.filter(now + super::super::POLL, true, false, &mut pad, &mut raw));
        assert_eq!(
            pad,
            PadState {
                buttons: A,
                ..Default::default()
            }
        );
        assert_eq!(raw, keys(&[0x79]));
        assert_eq!(fallback(&raw), PadState::default());
        pad = held;
        raw = keys(&[b'F', b'Y']);
        assert!(!gate.filter(now + GRACE, false, false, &mut pad, &mut raw));
        assert_eq!(pad, PadState::default());
        assert!(raw.is_empty());
        gate.filter(now + GRACE, false, false, &mut pad, &mut raw);
        pad = held;
        raw = keys(&[b'F', b'Y', b'W', 0xdc]);
        assert!(!gate.filter(now + GRACE, false, false, &mut pad, &mut raw));
        assert_eq!(pad, held);
        assert_eq!(raw, keys(&[b'F', b'Y', b'W', 0xdc]));
        assert_eq!(fallback(&raw).buttons & Y, Y);
    }

    #[test]
    fn handoff_is_bounded_and_a_slow_wardrobe_tick_does_not_release_input() {
        let mut gate = Gate::default();
        let now = Instant::now();
        gate.expect(now);
        let mut pad = PadState {
            buttons: MENU,
            ..Default::default()
        };
        let mut raw = keys(&[b'F']);
        assert!(gate.filter(now, false, false, &mut pad, &mut raw));
        assert_eq!(pad, PadState::default());
        assert!(raw.is_empty());
        assert!(!gate.filter(now + HANDOFF, false, false, &mut pad, &mut raw));
        let open = now + HANDOFF;
        assert!(gate.filter(open, false, true, &mut pad, &mut raw));
        let slow = open + Duration::from_millis(981);
        assert!(gate.filter(slow, false, false, &mut pad, &mut raw));
        assert!(gate.filter(slow, false, true, &mut pad, &mut raw));
        assert!(gate.filter(open + GRACE, false, false, &mut pad, &mut raw));
        assert!(!gate.filter(slow + GRACE, false, false, &mut pad, &mut raw));
    }

    #[test]
    fn game_poll_retries_missing_editor_then_observes_close_and_fast_reopen() {
        // No process-wide state is changed here. Only this test owns these
        // per-process signals and polls them using the local reader.
        let create = |prefix: &str| {
            let name: Vec<_> = format!("{prefix}{}", std::process::id())
                .encode_utf16()
                .chain([0])
                .collect();
            // SAFETY: NUL-terminated name and default security, auto-reset, initially quiet.
            let raw = unsafe { CreateEventW(std::ptr::null(), 0, 0, name.as_ptr()) };
            assert!(!raw.is_null());
            // SAFETY: the test owns the handle returned by CreateEventW.
            unsafe { OwnedHandle::from_raw_handle(raw) }
        };
        let now = Instant::now();
        let mut reader = Reader::default();
        let mut pad = PadState {
            buttons: Y,
            ..Default::default()
        };
        let mut raw = keys(&[b'F']);
        assert!(!reader.sample(now, &mut pad, &mut raw));
        assert_eq!(pad.buttons, Y);
        assert_eq!(raw, keys(&[b'F']));
        let heartbeat = create(r"Local\ViceVisor.Fitting.v1.");
        let end = create(r"Local\ViceVisor.FittingEnd.v1.");
        let signal = |h: &OwnedHandle| {
            // SAFETY: the event is owned for this entire call.
            assert_ne!(unsafe { SetEvent(h.as_raw_handle()) }, 0);
        };
        signal(&heartbeat);
        let t = now + RETRY;
        assert!(reader.sample(t, &mut pad, &mut raw));
        assert_eq!(pad.buttons, 0);
        assert!(raw.is_empty());
        // Closing clears an unconsumed heartbeat before raising End.
        signal(&heartbeat);
        // SAFETY: the producer owns the handle.
        assert_ne!(unsafe { ResetEvent(heartbeat.as_raw_handle()) }, 0);
        signal(&end);
        assert!(!reader.sample(t, &mut pad, &mut raw));
        signal(&end);
        signal(&heartbeat);
        assert!(reader.sample(t, &mut pad, &mut raw));
        assert!(reader.sample(t + Duration::from_millis(50), &mut pad, &mut raw));
        signal(&end);
        assert!(!reader.sample(t + Duration::from_millis(60), &mut pad, &mut raw));
    }
}
