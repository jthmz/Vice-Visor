//! Controller shortcuts run on joined hardware input, before the keyboard
//! becomes a virtual pad. Esc and the game's keyboard bindings stay independent.
use super::{
    A, B, DOWN, LEFT, LEFT_SHOULDER, LEFT_STICK, MENU, PadState, RIGHT, RIGHT_SHOULDER,
    RIGHT_STICK, UP, VIEW, X, Y,
};
use crate::settings as menu;
use std::time::{Duration, Instant};

#[cfg(test)]
mod tests;

const OPEN_AFTER: Duration = Duration::from_millis(600);

#[derive(Default)]
enum Press {
    #[default]
    Up,
    Pending(Instant),
    Consumed,
}

#[derive(Default)]
pub(super) struct Controller {
    start: Press,
    view: Press,
    triggers: u32,
    stick: u32,
}

impl Press {
    // A short tap reaches the game on release. In the menu only a fresh
    // press may act. A hold never fires again until the button is up.
    fn sample(
        &mut self,
        pad: &mut PadState,
        button: u32,
        captured: bool,
        holding: bool,
        now: Instant,
    ) -> u32 {
        let (long, inside) = if button == MENU {
            (menu::TOGGLE, menu::PAD_CLOSE)
        } else {
            (menu::FIRST_PERSON, menu::PAD_STATS)
        };
        let down = pad.buttons & button != 0;
        pad.buttons &= !button;
        if holding {
            *self = if down { Self::Consumed } else { Self::Up };
            return 0;
        }
        if !down {
            if let Self::Pending(since) = std::mem::take(self)
                && !captured
            {
                if now.saturating_duration_since(since) >= OPEN_AFTER {
                    return long;
                }
                pad.buttons |= button;
            }
            return 0;
        }
        if captured {
            let fresh = matches!(self, Self::Up);
            *self = Self::Consumed;
            return if fresh { inside } else { 0 };
        }
        match *self {
            Self::Up => *self = Self::Pending(now),
            Self::Pending(since) if now.saturating_duration_since(since) >= OPEN_AFTER => {
                *self = Self::Consumed;
                return long;
            }
            _ => {}
        }
        0
    }
}

impl Controller {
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
        let menu_down = pad.buttons & MENU != 0;
        let mut actions = self.start.sample(pad, MENU, captured, holding, now);
        // Give a simultaneous Menu press priority over a camera change.
        let suppress = holding || menu_down || actions != 0 || pad.buttons & MENU != 0;
        actions |= self.view.sample(pad, VIEW, captured, suppress, now);
        for (button, action) in [
            (X, menu::SPAWN_KEY),
            (Y, menu::PIN),
            (A, menu::CONFIRM),
            (B, menu::BACK),
            (LEFT_SHOULDER, menu::PREV_PAGE),
            (RIGHT_SHOULDER, menu::NEXT_PAGE),
            (RIGHT_STICK, menu::RAM_KEY),
            (LEFT_STICK, menu::PAD_FOV),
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
