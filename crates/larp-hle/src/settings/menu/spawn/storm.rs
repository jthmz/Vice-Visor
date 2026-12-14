//! Settings stay in the menu until the player confirms one finite wave.
//! The script plugin owns scheduling and cleanup, even after F10 closes.
use super::*;

pub(super) const START: u32 = 50;
const STOP: u32 = 51;
pub(super) const SINGLE: u32 = 52;

// Menu-only option numbers, separate from the plugin protocol.
const MIX: u32 = 500;
const SIZE: u32 = 501;
const RADIUS: u32 = 502;
const TIMER: u32 = 503;
const DIRECTION: u32 = 504;
pub(super) const FIRST: u32 = MIX;
pub(super) const LAST: u32 = DIRECTION;

const MIXES: &[&str] = &[
    "Checkout crew",
    "Night shift",
    "Bird parade",
    "Sunny side",
    "Wild cats",
    "Wild mammals",
];
const SIZES: &[&str] = &["2 animals", "4 animals", "6 animals"];
const RADII: &[&str] = &["Shop floor / 2.5 m", "Open air / 6 m"];
const TIMES: &[&str] = &["15 seconds", "30 seconds", "60 seconds"];
const SMALL: &[&str] = &[
    "American shorthair",
    "Chihuahua",
    "French bulldog",
    "Maltese",
    "Eastern cottontail",
    "Nine-banded armadillo",
    "Northern raccoon",
    "Virginia opossum",
];
const OFFLINE: &str = "Connect the matching story plugin for Animal Storm.";
const ACTIVE: &str = "Use Stop & clear before starting another wave.";
const WIDE: &str = "Choose Checkout crew or Night shift to use Shop floor.";

pub(super) fn shuffle(last: Option<Model>) -> Option<Model> {
    let wild = MODELS.iter().filter(|m| m.kind == 4);
    let previous = wild.clone().position(|m| Some(*m) == last);
    wild.clone().nth(shuffled(wild.count(), previous)?).copied()
}

pub(super) fn status(idle: &str) -> String {
    match visor::scene() {
        Some((_, 0, 0)) => idle.into(),
        Some((_, live, pending)) => format!("{live} live / {pending} queued"),
        None => "Waiting".into(),
    }
}

pub(super) fn stop() -> Result<(), &'static str> {
    // Stop also retries cleanup of a partially cleared wave.
    visor::submit(STOP, 0, 0, "Stop & clear")
}

#[derive(Default)]
pub(super) struct Plan {
    mix: usize,
    size: usize,
    radius: usize,
    timer: usize,
    direction: usize,
}

impl Plan {
    pub(super) fn pick(&self, op: u32) -> usize {
        match op {
            MIX => self.mix,
            SIZE => self.size,
            RADIUS => self.radius,
            TIMER => self.timer,
            DIRECTION => self.direction,
            _ => 0,
        }
    }

    pub(super) fn rows(&self) -> Vec<Item> {
        let mut start = choice("Start Animal Storm", START, &["Start this wave"], "");
        start.value = format!("{} / {} s", SIZES[self.size], 15 << self.timer);
        let option = |name, op, values: &'static [&'static str], help| {
            let mut row = choice(name, op, values, help);
            row.value = values[self.pick(op)].into();
            row
        };
        vec![
            start,
            Item {
                name: "Stop & clear",
                value: status("Idle"),
                help: "Stop queued spawns and remove only this wave's animals. Use it again if any remain. Single animals stay in the world.",
                action: Action::StopStorm,
            },
            option("Animal mix", MIX, MIXES, ""),
            option(
                "Group size",
                SIZE,
                SIZES,
                "A pair appears ahead, one on each side. Groups of four or six arrive one at a time around you. Some spots may be blocked.",
            ),
            option(
                "Spawn radius",
                RADIUS,
                RADII,
                "Shop floor keeps small animals at your height. Open air gives them more room and follows the terrain.",
            ),
            option(
                "Wave timer",
                TIMER,
                TIMES,
                "The timer includes loading. Walking away, changing character or entering a vehicle ends the wave early.",
            ),
            option(
                "Single direction",
                DIRECTION,
                SIDE,
                "Choose a side for one nearby animal relative to your character. Your usual Spawn placement stays the same.",
            ),
            choice("Single nearby", SINGLE, SMALL, ""),
        ]
    }

    pub(super) fn help(&self, row: &Item, choice: Option<usize>) -> String {
        match row.action {
            Action::Option(START, _) => format!(
                "{} / Up to {} / {} / {}. Stand on foot. {} Walls and shelves are not checked.",
                MIXES[self.mix], SIZES[self.size], RADII[self.radius], TIMES[self.timer],
                if self.size == 0 { "Face a clear spot." } else { "Clear the ring first." },
            ),
            Action::Option(MIX, _) => {
                let i = choice.unwrap_or(self.mix);
                let names = MODELS
                    .iter()
                    .filter(|m| m.kind == 4 && m.group == MIXES[i])
                    .map(|m| m.name)
                    .collect::<Vec<_>>()
                    .join(", ");
                let rule = if i < 2 {
                    "Shop floor or Open air."
                } else {
                    "Switches to Open air."
                };
                format!("{names}. {rule}")
            }
            Action::Option(RADIUS, _) if self.mix >= 2 => WIDE.into(),
            Action::Option(SINGLE, _) => format!(
                "Place one small animal 2.5 m from you on a clear floor. Side / {}. This single spawn has no timer or storm cleanup.",
                SIDE[self.direction],
            ),
            _ => row.help.into(),
        }
    }

    // Bits 0..1 are the size index, bit 2 selects the wide ring and bits
    // 3..4 set the lifetime. Only the first two mixes fit a compact ring.
    fn flags(&self) -> u32 {
        (self.size | (self.radius << 2) | (self.timer << 3)) as u32
    }

    pub(super) fn confirm(&mut self, op: u32, i: usize) -> Result<(), &'static str> {
        match op {
            MIX if i < MIXES.len() => {
                self.mix = i;
                if i >= 2 {
                    self.radius = 1;
                }
            }
            SIZE if i < SIZES.len() => self.size = i,
            RADIUS if i == 0 && self.mix >= 2 => return Err(WIDE),
            RADIUS if i < RADII.len() => self.radius = i,
            TIMER if i < TIMES.len() => self.timer = i,
            DIRECTION if i < SIDE.len() => self.direction = i,
            START if i == 0 => {
                if !matches!(visor::scene().ok_or(OFFLINE)?, (_, 0, 0)) {
                    return Err(ACTIVE);
                }
                return visor::submit(START, self.mix as u64, self.flags(), MIXES[self.mix]);
            }
            SINGLE if i < SMALL.len() => {
                visor::scene().ok_or(OFFLINE)?;
                let animal = MODELS
                    .iter()
                    .find(|m| m.kind == 4 && m.name == SMALL[i] && MIXES[..2].contains(&m.group))
                    .ok_or("Unknown animal.")?;
                return visor::submit(SINGLE, animal.key, self.direction as u32, animal.name);
            }
            _ => return Err("Unknown storm option."),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menus_match_the_native_groups_and_all_allowed_wave_settings() {
        let animals: Vec<_> = MODELS.iter().filter(|m| m.kind == 4).collect();
        assert_eq!(
            animals[16..24].iter().map(|m| m.name).collect::<Vec<_>>(),
            SMALL
        );
        let mut plan = Plan::default();
        assert_eq!(plan.flags(), 0);
        let mut tested = 0;
        for (mix, first) in [16, 20, 24, 28, 4, 8].into_iter().enumerate() {
            assert!(
                animals[first..first + 4]
                    .iter()
                    .all(|m| m.group == MIXES[mix])
            );
            plan.confirm(MIX, mix).unwrap();
            for radius in 0..2 {
                if radius == 0 && mix >= 2 {
                    assert_eq!(plan.confirm(RADIUS, radius), Err(WIDE));
                    assert_eq!(plan.radius, 1);
                    continue;
                }
                plan.confirm(RADIUS, radius).unwrap();
                for size in 0..3 {
                    plan.confirm(SIZE, size).unwrap();
                    for timer in 0..3 {
                        plan.confirm(TIMER, timer).unwrap();
                        assert_eq!(plan.flags() as usize, size + radius * 4 + timer * 8);
                        tested += 1;
                    }
                }
            }
        }
        assert_eq!(tested, 72);
        for op in [START, SINGLE, MIX, SIZE, RADIUS, TIMER, DIRECTION] {
            assert!(plan.confirm(op, usize::MAX).is_err());
        }
        for row in plan.rows() {
            assert!(row.name.len() <= 31 && row.value.len() <= 25);
            assert!(wrap(&plan.help(&row, None), 74).len() <= 3);
            if let Action::Option(_, values) = row.action {
                for (i, value) in values.iter().enumerate() {
                    assert!(value.len() <= 21);
                    assert!(wrap(&plan.help(&row, Some(i)), 74).len() <= 3);
                }
            }
        }
    }
}
