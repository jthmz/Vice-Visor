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
pub(super) const FIRST_PRESET: u32 = DIRECTION + 1;
pub(super) const LAST_PRESET: u32 = FIRST_PRESET + PRESETS.len() as u32 - 1;
pub(super) const LAST: u32 = LAST_PRESET;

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

// One press starts a fixed, finite wave without editing the custom plan.
// Values 0..5 remain the original mixes. The plugin validates each new
// value together with its exact size, layout and duration flags.
struct Preset {
    title: &'static str,
    summary: &'static str,
    description: &'static str,
    mix: u64,
    flags: u32,
}

const PRESETS: &[Preset] = &[
    Preset {
        title: "Aftershock / Predators only",
        summary: "3 rounds / 60 s",
        description: "Three rounds, 20 seconds each. Predators ahead, a reptile ring, then big cats on both sides. Leave 8 m clear. Stop & clear cancels all rounds.",
        mix: 12,
        flags: 22,
    },
    Preset {
        title: "Apex Hour / Predators only",
        summary: "6 predators / 60 s",
        description: "Start now in an open field. A tiger, two panthers, bobcat, coyote and polar bear arrive in three pairs across an 8 m arc ahead. The game decides their behavior.",
        mix: 6,
        flags: 22,
    },
    Preset {
        title: "Aisle Six / Checkout rush",
        summary: "6 small animals / 30 s",
        description: "Start now on a clear shop floor. A raccoon, Chihuahua, armadillo, Maltese, cat and opossum appear around you in quick succession. Leave 2.5 m on every side.",
        mix: 7,
        flags: 10,
    },
    Preset {
        title: "Pink Runway / Flamingos",
        summary: "6 birds / 30 s",
        description: "Start now facing a clear stretch of beach or lawn. Six flamingos appear in two lines, one pair at a time. Leave 9 m ahead and room on both sides.",
        mix: 8,
        flags: 14,
    },
    Preset {
        title: "Stampede / Hoofbeats",
        summary: "6 animals / 60 s",
        description: "Start now in a wide clearing. Pairs of goats, deer and wild boar arrive from opposite sides of an 8 m ring. Stop & clear ends the wave.",
        mix: 9,
        flags: 22,
    },
    Preset {
        title: "Midnight Prowl / Big cats",
        summary: "6 predators / 60 s",
        description: "Two tigers on opposite sides. Two black panthers and two Florida panthers fill the gaps. Leave 8 m clear all around.",
        mix: 10,
        flags: 22,
    },
    Preset {
        title: "Swamp Break / Reptiles",
        summary: "6 predators / 60 s",
        description: "Two alligators, two crocodiles and two caimans arrive in a fast circle. Try a flat riverbank with 8 m clear on every side.",
        mix: 11,
        flags: 22,
    },
];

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
        let mut rows = vec![
            start,
            Item {
                name: "Stop & clear",
                value: status("Idle"),
                help: "Stop queued spawns and remove only this wave's animals. Use it again if any remain. Single animals stay in the world.",
                action: Action::StopStorm,
            },
        ];
        for (index, preset) in PRESETS.iter().enumerate() {
            rows.push(Item {
                name: preset.title,
                value: preset.summary.into(),
                help: preset.description,
                action: Action::Option(FIRST_PRESET + index as u32, &["Start now"]),
            });
        }
        rows.extend([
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
        ]);
        rows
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
            START | FIRST_PRESET..=LAST_PRESET if i == 0 => {
                if !matches!(visor::scene().ok_or(OFFLINE)?, (_, 0, 0)) {
                    return Err(ACTIVE);
                }
                if op != START {
                    let preset = &PRESETS[(op - FIRST_PRESET) as usize];
                    return visor::submit(START, preset.mix, preset.flags, preset.title);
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
    fn quick_waves_keep_stop_in_reach_and_leave_the_custom_plan_alone() {
        let mut plan = Plan::default();
        plan.confirm(MIX, 4).unwrap();
        plan.confirm(SIZE, 1).unwrap();
        let rows = plan.rows();
        assert!(matches!(rows[1].action, Action::StopStorm));
        for (i, (mix, flags)) in [(12, 22), (6, 22), (7, 10), (8, 14), (9, 22), (10, 22), (11, 22)].into_iter().enumerate() {
            let Action::Option(op, _) = rows[i + 2].action else {
                panic!("missing preset")
            };
            assert_eq!(op, FIRST_PRESET + i as u32);
            assert_eq!((PRESETS[i].mix, PRESETS[i].flags), (mix, flags));
            assert_eq!(flags & 3, 2);
            assert!(plan.confirm(op, 1).is_err());
        }
        assert_eq!((plan.pick(MIX), plan.flags()), (4, 5));
    }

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
