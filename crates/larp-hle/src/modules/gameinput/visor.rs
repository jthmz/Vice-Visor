//! Controller shortcuts run on joined hardware input, before the keyboard
//! becomes a virtual pad. Esc and the game's keyboard bindings stay independent.
use super::{
    A, B, DOWN, LEFT, LEFT_SHOULDER, MENU, PadState, RIGHT, RIGHT_SHOULDER, RIGHT_STICK, UP, VIEW,
    X, Y,
};
use crate::settings as menu;
use std::time::{Duration, Instant};

#[cfg(test)]
mod tests;

const OPEN_AFTER: Duration = Duration::from_millis(600);

#[derive(Default)]
enum Start {
    #[default]
    Up,
    Pending(Instant),
    Consumed,
}

#[derive(Default)]
pub(super) struct Controller {
    start: Start,
    triggers: u32,
    stick: u32,
}

impl Controller {
    // A quick tap becomes a single game pause on release. State::pause
    // retains the tap until the game reads it, even on a slow frame.
    fn menu_button(
        &mut self,
        pad: &mut PadState,
        captured: bool,
        holding: bool,
        now: Instant,
    ) -> u32 {
        let down = pad.buttons & MENU != 0;
        pad.buttons &= !MENU;
        if holding {
            self.start = if down { Start::Consumed } else { Start::Up };
            return 0;
        }
        if !down {
            if let Start::Pending(since) = std::mem::take(&mut self.start)
                && !captured
            {
                if now.saturating_duration_since(since) >= OPEN_AFTER {
                    return menu::TOGGLE;
                }
                pad.buttons |= MENU;
            }
            return 0;
        }
        if captured {
            let fresh = matches!(self.start, Start::Up);
            self.start = Start::Consumed;
            return if fresh { menu::PAD_CLOSE } else { 0 };
        }
        match self.start {
            Start::Up => self.start = Start::Pending(now),
            Start::Pending(since) if now.saturating_duration_since(since) >= OPEN_AFTER => {
                self.start = Start::Consumed;
                return menu::TOGGLE;
            }
            _ => {}
        }
        0
    }

    pub(super) fn sample(
        &mut self,
        pad: &mut PadState,
        connected: bool,
        captured: bool,
        holding: bool,
        now: Instant,
    ) -> u32 {
        if !connected {
            *self = Self::default();
            return 0;
        }
        let mut actions = self.menu_button(pad, captured, holding, now);
        for (button, action) in [
            (X, menu::SPAWN_KEY),
            (Y, menu::PIN),
            (A, menu::CONFIRM),
            (B, menu::BACK),
            (LEFT_SHOULDER, menu::PREV_PAGE),
            (RIGHT_SHOULDER, menu::NEXT_PAGE),
            (RIGHT_STICK, menu::RAM_KEY),
            (VIEW, menu::PAD_STATS),
        ] {
            if pad.buttons & button != 0 {
                actions |= action;
            }
        }
        // A trigger already held when the menu opens must be released
        // before it can take the player to a different page.
        for (value, action) in [
            (pad.left_trigger, menu::GARAGE_KEY),
            (pad.right_trigger, menu::STUDIO_KEY),
        ] {
            if value >= 0.7 {
                self.triggers |= action;
            } else if value <= 0.35 {
                self.triggers &= !action;
            }
        }
        // Prefer the D-pad. Lock the dominant axis of the stick until
        // released so a diagonal nudge cannot also change tabs.
        let (x, y) = (pad.left_x, pad.left_y);
        let reach = match self.stick {
            menu::LEFT => -x,
            menu::RIGHT => x,
            menu::UP => y,
            menu::DOWN => -y,
            _ => 0.0,
        };
        if reach < 0.35 {
            self.stick = if x.abs().max(y.abs()) <= 0.5 {
                0
            } else if y.abs() >= x.abs() {
                if y > 0.0 { menu::UP } else { menu::DOWN }
            } else if x > 0.0 {
                menu::RIGHT
            } else {
                menu::LEFT
            };
        }
        let direction = [
            (UP, menu::UP),
            (DOWN, menu::DOWN),
            (LEFT, menu::LEFT),
            (RIGHT, menu::RIGHT),
        ]
        .into_iter()
        .find(|(bit, _)| pad.buttons & bit != 0)
        .map_or(self.stick, |(_, dir)| dir);
        actions | direction | self.triggers
    }
}
