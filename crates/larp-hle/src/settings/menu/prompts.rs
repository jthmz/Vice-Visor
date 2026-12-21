//! Keep keyboard help and controller legends in the same overlay snapshot.
use super::*;
use super::super::visor;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum Device {
    #[default]
    Keyboard,
    Xbox,
    PlayStation,
}

impl Device {
    // Match only the plugin's wrong-protagonist result. Arbitrary notices
    // (including item names) must never be interpreted as prompt templates.
    pub(super) fn status(self, message: &str) -> std::borrow::Cow<'_, str> {
        if message == visor::SWITCH_TO_JASON {
            return self.help("Switch to Jason. Close F10, then {partner}.");
        }
        message.into()
    }

    pub(super) fn help(self, text: &str) -> std::borrow::Cow<'_, str> {
        if !text.contains('{') {
            return text.into();
        }
        let (select, back, pin, studio, editor_tabs) = match self {
            Self::Keyboard => ("Enter", "Esc", "F", "V", "Page Up/Down"),
            Self::Xbox => ("A", "B", "Y", "RT", "LB/RB"),
            Self::PlayStation => ("Cross", "Circle", "Triangle", "R2", "L1/R1"),
        };
        text.replace("{select}", select)
            .replace("{back}", back)
            .replace("{pin}", pin)
            .replace("{studio}", studio)
            .replace("{editor_tabs}", editor_tabs)
            .replace("{partner}", match self {
                Self::Keyboard => "use Partner Menu + Cover (default E + Q)",
                Self::Xbox => "hold D-pad Right and tap RB",
                Self::PlayStation => "hold D-pad Right and tap R1",
            })
            .replace("{items}", match self {
                Self::Keyboard => "open Loadout > Items",
                Self::Xbox => "hold LB and tap RB",
                Self::PlayStation => "hold L1 and tap R1",
            })
            .into()
    }
}

fn bindings(s: &State) -> &'static str {
    let m = &s.menu;
    if m.rebind.is_some() {
        return "B Cancel binding";
    }
    if m.edit.is_some() {
        return if m.slider.is_some() {
            "Left/Right Adjust   Down Reset   A Save   B Cancel"
        } else {
            "Left/Right Choose   A Confirm   B Cancel"
        };
    }
    match m.page {
        LIFE => life::keys(s, true),
        GARAGE => spawn::garage::pad_keys(&m.spawn),
        SPAWN..=PLAYER => spawn::pad_keys(s),
        PICTURE_PAGE | HDR_FX_PAGE | UNTESTED_PAGE | QUICK => "A Edit   B Close   Y Pin   LB/RB Tabs   X Spawn   LT Garage   RS RAM",
        _ => "Up/Down Move   A Select   B Back   LB/RB Tabs   X Spawn   LT Garage   RS RAM",
    }
}

pub(super) fn footer(s: &State, keyboard: &str) -> Row {
    let family = match s.menu.prompts {
        Device::Keyboard => return row(Band::Plain, vec![span(1, keyboard, Tone::Dim)]),
        Device::Xbox => "xbox",
        Device::PlayStation => "playstation",
    };
    row(
        Band::Plain,
        vec![
            span(1, bindings(s), Tone::Dim),
            span(110, family, Tone::Dim),
        ],
    )
}
