//! The editor owns a separate auto-reset event for each wardrobe action.
//! Older installations can still use the editor's own shortcut.
use super::prompts::Device;

pub(super) fn shortcut(device: Device) -> &'static str {
    match device {
        Device::Keyboard => "Press F5",
        Device::Xbox => "Hold RB, then tap D-pad Right",
        Device::PlayStation => "Hold R1, then tap D-pad Right",
    }
}

pub(super) fn request_clothes() -> bool {
    request(r"Local\ViceVisor.Clothes.v1.")
}

pub(super) fn request_random_outfit() -> bool {
    request(r"Local\ViceVisor.RandomOutfit.v1.")
}

fn request(prefix: &str) -> bool {
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::Threading::{EVENT_MODIFY_STATE, OpenEventW, SetEvent},
    };
    let name: Vec<_> = format!("{prefix}{}", std::process::id())
        .encode_utf16()
        .chain([0])
        .collect();
    // SAFETY: the event name remains NUL terminated throughout OpenEventW.
    // This handle is ours and is closed on both outcomes of SetEvent.
    let sent = unsafe {
        let event = OpenEventW(EVENT_MODIFY_STATE, 0, name.as_ptr());
        if event.is_null() {
            return false;
        }
        let sent = SetEvent(event) != 0;
        let _ = CloseHandle(event);
        sent
    };
    if sent {
        crate::modules::gameinput::expect_editor();
    }
    sent
}
