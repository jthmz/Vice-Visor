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

/// Only the wardrobe opens native pages. The runner sends one process-local
/// event after an explicit selection. Browsing the carousel never edits a look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Section {
    Clothes,
    Face,
    Body,
    Hair,
    Makeup,
    Nails,
    Accessories,
    Random,
    Outfits,
    Saved,
}

impl Section {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Clothes => "Clothes",
            Self::Face => "Face",
            Self::Body => "Body",
            Self::Hair => "Hair",
            Self::Makeup => "Makeup",
            Self::Nails => "Nails",
            Self::Accessories => "Accessories",
            Self::Random => "Surprise me",
            Self::Outfits => "Outfits",
            Self::Saved => "Save look",
        }
    }

    fn event(self) -> &'static str {
        match self {
            Self::Clothes => r"Local\ViceVisor.Clothes.v1.",
            Self::Face => r"Local\ViceVisor.Face.v1.",
            Self::Body => r"Local\ViceVisor.Body.v1.",
            Self::Hair => r"Local\ViceVisor.Hair.v1.",
            Self::Makeup => r"Local\ViceVisor.Makeup.v1.",
            Self::Nails => r"Local\ViceVisor.Nails.v1.",
            Self::Accessories => r"Local\ViceVisor.Accessories.v1.",
            Self::Random => r"Local\ViceVisor.RandomOutfit.v1.",
            Self::Outfits => r"Local\ViceVisor.Outfits.v1.",
            Self::Saved => r"Local\ViceVisor.Saved.v1.",
        }
    }

    pub(super) fn open(self) -> bool {
        request(self.event())
    }
}

pub(super) fn request_clothes() -> bool {
    Section::Clothes.open()
}

pub(super) fn request_random_outfit() -> bool {
    Section::Random.open()
}

#[test]
fn every_creator_link_has_a_distinct_label_and_local_event() {
    let editor = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/wardrobe/vice_life_clothes.inc"
    ));
    let choices = super::creator::TIPS;
    for (n, item) in choices.iter().enumerate() {
        assert!(item.event().starts_with(r"Local\ViceVisor."));
        assert!(item.event().ends_with(".v1."));
        let page = format!("{item:?}").to_ascii_lowercase();
        let prefix = item.event().replace('\\', "\\\\");
        let route = format!("{{Page::{page}, L\"{prefix}\"}}");
        assert!(editor.contains(&route), "No matching native route for {item:?}");
        for other in &choices[..n] {
            assert_ne!(item.label(), other.label());
            assert_ne!(item.event(), other.event());
        }
    }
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
