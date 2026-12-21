//! Local time and weather presets. Editing or saving a draft never
//! dispatches a story request. Only an explicit Apply changes the world.
use super::*;

pub(super) const HOUR: u32 = 800;
const SKY: u32 = HOUR + 1;
pub(super) const APPLY: u32 = SKY + 1;
const AUTO: u32 = APPLY + 1;
const FIRST: u32 = AUTO + 1;
const LABELS: [&str; 6] = [
    "Scene 1", "Scene 2", "Scene 3", "Scene 4", "Scene 5", "Scene 6",
];
pub(super) const LAST: u32 = FIRST + LABELS.len() as u32 - 1;
const FILE: &str = "world-scenes.txt";
const LIMIT: u64 = 1024;
const HEADER: &str = "world-scenes-v1";
const LOCKED: &str = "Check ram-assist/world-scenes.txt and restart before saving.";
const SAVED: &[&str] = &[
    "Apply scene",
    "Edit a copy",
    "Replace with draft",
    "Delete scene",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Scene {
    hour: usize,
    sky: usize,
}

impl Default for Scene {
    fn default() -> Self {
        Self { hour: 18, sky: 1 }
    }
}

impl Scene {
    fn label(self) -> String {
        format!("{} / {}", HOURS[self.hour], WEATHER[self.sky])
    }

    fn review(self) -> String {
        let text = self.label();
        if self.sky >= 6 {
            format!(
                "{text}. Warning! Lightning flashes and heavy rain. Press {{select}} to apply or {{back}} to cancel. Automatic weather stops the storm."
            )
        } else {
            format!(
                "Apply {text}? The clock keeps running. Automatic weather returns the sky to the story. Your position stays the same."
            )
        }
    }

    fn apply(self, label: &'static str) -> Result<Option<&'static str>, &'static str> {
        visor::submit_pair((20, self.hour as u64), (21, self.sky as u64), label)?;
        Ok(None)
    }
}

type Slots = [Option<Scene>; LABELS.len()];

#[derive(Default)]
pub(super) struct Scenes {
    draft: Scene,
    slots: Slots,
    previous: Option<String>,
    locked: bool,
}

impl Scenes {
    // A fixed number of independent slots keeps all saved scene numbers stable.
    // Only validated hour and sky indices are accepted, never script commands.
    fn decode(text: &str) -> Option<Slots> {
        let mut lines = text.lines();
        if lines.next()? != HEADER {
            return None;
        }
        let mut slots = Slots::default();
        for slot in &mut slots {
            let line = lines.next()?;
            if line == "-" {
                continue;
            }
            let (hour, sky) = line.split_once(' ')?;
            let hour = hour.parse::<usize>().ok()?;
            let sky = sky.parse::<usize>().ok()?;
            if hour >= HOURS.len() || sky >= WEATHER.len() {
                return None;
            }
            *slot = Some(Scene { hour, sky });
        }
        lines.next().is_none().then_some(slots)
    }

    fn encode(slots: Slots) -> String {
        let mut text = format!("{HEADER}\n");
        for slot in slots {
            if let Some(scene) = slot {
                text.push_str(&format!("{} {}\n", scene.hour, scene.sky));
            } else {
                text.push_str("-\n");
            }
        }
        text
    }

    fn path(ini: &Path) -> std::path::PathBuf {
        ini.with_file_name("ram-assist").join(FILE)
    }

    pub(super) fn load(ini: &Path) -> Self {
        let path = Self::path(ini);
        if !path.metadata().is_ok_and(|info| info.len() > LIMIT) {
            match read_settings(&path) {
                Ok(None) => return Self::default(),
                Ok(Some(text)) if text.len() as u64 <= LIMIT => {
                    if let Some(slots) = Self::decode(&text) {
                        return Self {
                            slots,
                            previous: Some(text),
                            ..Self::default()
                        };
                    }
                }
                _ => {}
            }
        }
        Self {
            locked: true,
            ..Self::default()
        }
    }

    fn store(&mut self, ini: &Path, index: usize, slot: Option<Scene>) -> Result<(), &'static str> {
        if self.locked {
            return Err(LOCKED);
        }
        let mut next = self.slots;
        next[index] = slot;
        let text = Self::encode(next);
        let path = Self::path(ini);
        std::fs::create_dir_all(path.parent().unwrap())
            .and_then(|_| save(&path, self.previous.as_deref(), &text))
            .map_err(|_| "Scenes file changed or unavailable. Check access and reload.")?;
        self.slots = next;
        self.previous = Some(text);
        Ok(())
    }

    pub(super) fn entry(&self) -> Item {
        let count = self.slots.iter().flatten().count();
        Item {
            name: "My scenes",
            value: if self.locked {
                "Draft only".into()
            } else {
                format!("{count} / {} saved", LABELS.len())
            },
            help: "Pair a time with a sky. Save six scenes on this profile, edit a copy or apply one here. Your character stays in place.",
            action: Action::MyScenes,
        }
    }

    pub(super) fn rows(&self) -> Vec<Item> {
        let mut rows = vec![
            Item {
                name: "Draft hour",
                value: HOURS[self.draft.hour].into(),
                help: "Choose an hour for the draft. Only Apply changes the game clock.",
                action: Action::Option(HOUR, HOURS),
            },
            Item {
                name: "Draft weather",
                value: WEATHER[self.draft.sky].into(),
                help: "Choose a sky for the draft. Thunderstorms have lightning flashes. Automatic lets the story choose the weather.",
                action: Action::Option(SKY, WEATHER),
            },
            Item {
                name: "Apply draft",
                value: self.draft.label(),
                help: "Review the hour and weather before applying. The clock keeps running. This leaves saved scenes unchanged.",
                action: Action::Option(APPLY, &["Apply draft"]),
            },
            choice(
                "Automatic weather",
                AUTO,
                &["Release weather"],
                "Stop a weather override without changing the hour or any saved scenes.",
            ),
        ];
        for (i, &name) in LABELS.iter().enumerate() {
            let op = FIRST + i as u32;
            rows.push(if self.locked {
                Item { name, value: "File locked".into(), help: LOCKED, action: Action::Unavailable }
            } else if let Some(scene) = self.slots[i] {
                Item {
                    name, value: scene.label(),
                    help: "Choose Apply scene, Edit a copy, Replace with draft or Delete scene. Review the choice before confirming.",
                    action: Action::Option(op, SAVED),
                }
            } else {
                Item {
                    name, value: "Empty".into(),
                    help: "Save the draft here. The hour and sky stay available after a restart. Saving leaves the world untouched.",
                    action: Action::Option(op, &["Save draft"]),
                }
            });
        }
        rows
    }

    pub(super) fn pick(&self, op: u32) -> usize {
        match op {
            HOUR => self.draft.hour,
            SKY => self.draft.sky,
            _ => 0,
        }
    }

    pub(super) fn help(&self, op: u32, pick: usize) -> String {
        match op {
            HOUR => format!("Use {} in the draft with {}. The game clock stays unchanged until you apply.", HOURS[pick], WEATHER[self.draft.sky]),
            SKY if pick >= 6 => "Warning! Lightning flashes and heavy rain when applied. Confirm to edit the draft only. Automatic weather stops a storm.".into(),
            SKY => format!("Use {} in the draft at {}. Weather stays unchanged until you apply.", WEATHER[pick], HOURS[self.draft.hour]),
            APPLY => self.draft.review(),
            AUTO => "Return weather to the story? The current hour and saved scenes stay unchanged.".into(),
            _ => {
                let index = (op - FIRST) as usize;
                let name = LABELS[index];
                let Some(scene) = self.slots[index] else {
                    return format!("Save {} to {name}? Saving leaves the world untouched.", self.draft.label());
                };
                match pick {
                    0 => scene.review(),
                    1 => format!("Copy {} into the draft? {name} stays saved. This replaces your current draft.", scene.label()),
                    2 => format!("Replace {name} ({}) with {}? This overwrites the saved scene.", scene.label(), self.draft.label()),
                    _ => format!("Delete {name} ({})? This cannot be undone. Other scenes keep their numbers.", scene.label()),
                }
            }
        }
    }

    pub(super) fn confirm(
        &mut self,
        ini: &Path,
        op: u32,
        pick: usize,
    ) -> Result<Option<&'static str>, &'static str> {
        match op {
            HOUR if pick < HOURS.len() => self.draft.hour = pick,
            SKY if pick < WEATHER.len() => self.draft.sky = pick,
            APPLY if pick == 0 => return self.draft.apply("Scene draft"),
            AUTO if pick == 0 => {
                visor::submit(21, 0, 0, "Automatic weather")?;
                return Ok(None);
            }
            FIRST..=LAST => {
                let index = (op - FIRST) as usize;
                match (self.slots[index], pick) {
                    (Some(scene), 0) => return scene.apply(LABELS[index]),
                    (Some(scene), 1) => self.draft = scene,
                    (None, 0) | (Some(_), 2) => {
                        self.store(ini, index, Some(self.draft))?;
                        return Ok(Some("Scene saved on this profile."));
                    }
                    (Some(_), 3) => {
                        self.store(ini, index, None)?;
                        return Ok(Some("Scene deleted."));
                    }
                    _ => return Err("Unknown scene action."),
                }
            }
            _ => return Err("Unknown scene choice."),
        }
        Ok(Some(
            "Draft updated. Choose Apply draft or save it in a scene slot.",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn every_scene_round_trips_and_warns_before_lightning() {
        for hour in 0..HOURS.len() {
            for sky in 0..WEATHER.len() {
                let scene = Scene { hour, sky };
                let slots = [Some(scene); LABELS.len()];
                let text = Scenes::encode(slots);
                assert_eq!(Scenes::decode(&text), Some(slots));
                let book = Scenes {
                    draft: scene,
                    slots,
                    ..Scenes::default()
                };
                assert_eq!(book.pick(HOUR), hour);
                assert_eq!(book.pick(SKY), sky);
                let rows = book.rows();
                assert!(rows.len() <= VISIBLE);
                for row in rows {
                    assert!(row.name.len() <= 31 && row.value.len() <= 25);
                    assert!(wrap(row.help, 74).len() <= 3);
                    let Action::Option(op, values) = row.action else {
                        panic!()
                    };
                    for (pick, value) in values.iter().enumerate() {
                        assert!(value.len() <= 21);
                        let text = book.help(op, pick);
                        if (op == APPLY || op >= FIRST) && pick == 0 {
                            assert!(text.contains(&scene.label()));
                            assert_eq!(text.contains("Lightning flashes"), sky >= 6);
                        }
                        for device in [
                            prompts::Device::Keyboard,
                            prompts::Device::Xbox,
                            prompts::Device::PlayStation,
                        ] {
                            assert!(wrap(&device.help(&text), 74).len() <= 3, "{text}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn stale_or_invalid_files_never_replace_saved_scenes() {
        let root = std::env::temp_dir().join(format!("visor-scenes-{}", std::process::id()));
        let ini = root.join("settings.ini");
        let path = Scenes::path(&ini);
        fs::create_dir(&root).unwrap();
        let mut book = Scenes::load(&ini);
        let mut stale = Scenes::load(&ini);
        assert!(book.confirm(&ini, HOUR, 24).is_err());
        assert!(book.confirm(&ini, SKY, WEATHER.len()).is_err());
        assert!(book.confirm(&ini, LAST, 3).is_err());
        assert!(!path.exists());
        book.confirm(&ini, SKY, 4).unwrap();
        book.confirm(&ini, LAST, 0).unwrap();
        assert!(stale.confirm(&ini, FIRST, 0).is_err());
        assert!(stale.slots.iter().all(Option::is_none));
        let mut book = Scenes::load(&ini);
        book.confirm(&ini, LAST, 1).unwrap();
        assert_eq!(book.draft.sky, 4);
        book.confirm(&ini, HOUR, 23).unwrap();
        assert_eq!(book.slots[5].unwrap().hour, 18);
        book.confirm(&ini, LAST, 2).unwrap();
        book.confirm(&ini, FIRST, 0).unwrap();
        book.confirm(&ini, FIRST, 3).unwrap();
        let loaded = Scenes::load(&ini);
        assert_eq!(loaded.slots[5], Some(Scene { hour: 23, sky: 4 }));
        assert_eq!(loaded.slots[0], None);

        let valid = Scenes::encode(loaded.slots);
        for bad in [
            valid.replace(HEADER, "world-scenes-v2"),
            valid.replace("23 4", "24 4"),
            valid.replace("23 4", "23 8"),
            valid.replace("23 4", "23 -1"),
            format!("{valid}-\n"),
            HEADER.into(),
            "x".repeat(1025),
        ] {
            fs::write(&path, &bad).unwrap();
            let mut invalid = Scenes::load(&ini);
            assert!(invalid.locked);
            assert_eq!(invalid.confirm(&ini, FIRST, 0), Err(LOCKED));
            assert_eq!(fs::read_to_string(&path).unwrap(), bad);
        }
        fs::remove_file(&path).unwrap();
        fs::remove_dir(path.parent().unwrap()).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
