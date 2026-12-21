//! Local wardrobe slots. The game receives nothing until a separate check or wear.
use super::{Action, Line, Path, Pick, clothes, read_settings, save, shop, store::Picker};

const LABELS: [&str; 6] = ["Slot 1", "Slot 2", "Slot 3", "Slot 4", "Slot 5", "Slot 6"];
const CHANGED: &str = "Outfit file changed or unavailable. Reopen Saved outfits and retry.";
type Slots = [[Option<Mix>; LABELS.len()]; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mix {
    Quick([u8; 3]),
    Store([u16; 3]),
}

impl Default for Mix {
    fn default() -> Self {
        Self::Quick([0; 3])
    }
}

pub(super) enum Preview {
    Quick(clothes::Roll),
    Store([u16; 3]),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Quick,
    Store,
}

impl Format {
    fn header(self) -> &'static str {
        match self {
            Self::Quick => "VV-OUTFITS-1",
            Self::Store => "VV-STORE-OUTFITS-1",
        }
    }

    fn path(self, ini: &Path) -> std::path::PathBuf {
        ini.with_file_name("ram-assist").join(match self {
            Self::Quick => "vice-outfits.txt",
            Self::Store => "vice-store-outfits.txt",
        })
    }

    fn invalid(self) -> &'static str {
        match self {
            Self::Quick => "Cannot read vice-outfits.txt. Your saved outfits are unchanged.",
            Self::Store => "Cannot read vice-store-outfits.txt. Your saved outfits are unchanged.",
        }
    }

    fn decode(self, text: &str) -> Option<Slots> {
        let mut lines = text.lines();
        if lines.next()? != self.header() {
            return None;
        }
        let mut slots = Slots::default();
        for (lead, group) in slots.iter_mut().enumerate() {
            for slot in group {
                let line = lines.next()?;
                if line == "-" {
                    continue;
                }
                let mut fields = line.split(' ');
                *slot = Some(match self {
                    Self::Quick => {
                        let mut keys = [0u8; 3];
                        for key in &mut keys {
                            let field = fields.next()?;
                            *key = field.parse().ok()?;
                            if key.to_string() != field {
                                return None;
                            }
                        }
                        clothes::resolve(keys, lead == 1)?;
                        Mix::Quick(keys)
                    }
                    Self::Store => {
                        let mut hashes = [0u32; 3];
                        for id in &mut hashes {
                            let field = fields.next()?;
                            *id = u32::from_str_radix(field, 16).ok()?;
                            if format!("{id:08X}") != field {
                                return None;
                            }
                        }
                        Mix::Store(Picker::new(lead == 1).outfit_by_id(hashes)?)
                    }
                });
                if fields.next().is_some() {
                    return None;
                }
            }
        }
        lines.next().is_none().then_some(slots)
    }

    fn encode(self, slots: Slots) -> Option<String> {
        let mut text = format!("{}\n", self.header());
        for (lead, group) in slots.into_iter().enumerate() {
            for slot in group {
                match (self, slot) {
                    (_, None) => text.push_str("-\n"),
                    (Self::Quick, Some(Mix::Quick(keys))) => {
                        clothes::resolve(keys, lead == 1)?;
                        let [top, legs, shoes] = keys;
                        text.push_str(&format!("{top} {legs} {shoes}\n"));
                    }
                    (Self::Store, Some(Mix::Store(keys))) => {
                        // The plugin's positions can move across catalog versions.
                        // Persist the actual item IDs, including the selected dye.
                        let [a, b, c] = Picker::new(lead == 1).pieces(keys)?.map(|piece| piece.id);
                        text.push_str(&format!("{a:08X} {b:08X} {c:08X}\n"));
                    }
                    _ => return None,
                }
            }
        }
        Some(text)
    }
}

#[derive(Default)]
pub(super) struct Outfits {
    pub(super) source: usize,
    mandy: bool,
    draft: Mix,
    slots: Slots,
    previous: Option<String>,
}

impl Outfits {
    pub(super) fn open(
        ini: &Path,
        mandy: bool,
        source: usize,
        id: u32,
    ) -> Result<Self, &'static str> {
        let [_, top, legs, shoes] = clothes::check_id(id)
            .ok_or(Format::Quick.invalid())?
            .to_be_bytes();
        let keys = [top, legs, shoes];
        clothes::resolve(keys, mandy).ok_or(Format::Quick.invalid())?;
        Self::load(ini, mandy, source, Mix::Quick(keys))
    }

    pub(super) fn open_store(
        ini: &Path,
        mandy: bool,
        keys: [u16; 3],
    ) -> Result<Self, &'static str> {
        Picker::new(mandy)
            .pieces(keys)
            .ok_or(Format::Store.invalid())?;
        Self::load(ini, mandy, shop::OUTFIT, Mix::Store(keys))
    }

    fn format(&self) -> Format {
        match self.draft {
            Mix::Quick(_) => Format::Quick,
            Mix::Store(_) => Format::Store,
        }
    }

    pub(super) fn expanded(&self) -> bool {
        self.format() == Format::Store
    }

    // Freeze the candidate and file bytes together, including for random rolls.
    fn load(ini: &Path, mandy: bool, source: usize, draft: Mix) -> Result<Self, &'static str> {
        let mut view = Self {
            source,
            mandy,
            draft,
            ..Self::default()
        };
        let format = view.format();
        let file = format.path(ini);
        if file.metadata().is_ok_and(|meta| meta.len() > 1024) {
            return Err(format.invalid());
        }
        view.previous = read_settings(&file).map_err(|_| format.invalid())?;
        if let Some(text) = view.previous.as_deref() {
            view.slots = format.decode(text).ok_or(format.invalid())?;
        }
        Ok(view)
    }

    pub(super) fn store(
        &mut self,
        ini: &Path,
        mandy: bool,
        i: usize,
    ) -> Result<String, &'static str> {
        let format = self.format();
        if self.mandy != mandy {
            return Err(CHANGED);
        }
        let mut next = self.slots;
        *next[usize::from(mandy)]
            .get_mut(i)
            .ok_or(format.invalid())? = Some(self.draft);
        let text = format.encode(next).ok_or(format.invalid())?;
        let file = format.path(ini);
        std::fs::create_dir_all(file.parent().unwrap())
            .and_then(|_| save(&file, self.previous.as_deref(), &text))
            .map_err(|_| CHANGED)?;
        self.previous = Some(text);
        self.slots = next;
        Ok(format!("{} saved. Worn clothes unchanged.", LABELS[i]))
    }

    pub(super) fn preview(&self, mandy: bool, i: usize) -> Option<Preview> {
        if self.mandy != mandy {
            return None;
        }
        match self.slots[usize::from(mandy)].get(i).copied().flatten()? {
            Mix::Quick(keys) => Some(Preview::Quick(clothes::resolve(keys, mandy)?.0)),
            Mix::Store(keys) => Some(Preview::Store(keys)),
        }
    }

    pub(super) fn rows(&self, mandy: bool, pending: Option<Action>) -> Vec<Line> {
        let lead = usize::from(mandy);
        LABELS.into_iter().enumerate().map(|(i, label)| {
            let slot = self.slots[lead][i];
            let reviewing = pending == Some(Action::SaveMix(i));
            let tag = if slot.is_some() { "preview" } else { "save" };
            let (value, help) = match self.draft {
                Mix::Store(draft) => {
                    // Keep the full three product/color pairs in the inspector.
                    // Put the pending action in the value column so it always fits.
                    let existing = match slot { Some(Mix::Store(keys)) => Some(keys), _ => None };
                    let keys = if reviewing { draft } else { existing.unwrap_or(draft) };
                    let Some(parts) = Picker::new(mandy).pieces(keys) else {
                        return Line(label, "Unavailable".into(), "back", Format::Store.invalid().into(), Pick::Go(super::PageLife::Store));
                    };
                    let value = match (reviewing, existing.is_some()) {
                        (true, true) => format!("Replace {label}?"),
                        (true, false) => format!("Save to {label}?"),
                        (false, false) => "Empty".into(),
                        (false, true) => shop::brief(parts[0].product),
                    };
                    let details = parts.map(|p| format!("{} / {}", p.product, p.color));
                    (value, details.join("  +  "))
                }
                Mix::Quick(draft) => {
                    let proposed = clothes::resolve(draft, mandy).map(|(_, names)| names.join(" + ")).unwrap_or_default();
                    let names = match slot {
                        Some(Mix::Quick(keys)) => clothes::resolve(keys, mandy).map(|(_, names)| names),
                        _ => None,
                    };
                    let value = names.map_or("Empty", |names| names[0]);
                    let help = match (reviewing, names) {
                        (true, Some(names)) => format!("Replace {label}? Change {} to {proposed}.", names.join(" + ")),
                        (true, None) => format!("Save {proposed} to {label}?"),
                        (false, Some(names)) => format!(
                            "{}. {{select}} previews this set in Wear my mix. {{pin}} reviews a replacement.", names.join(" + ")
                        ),
                        (false, None) => format!("{{pin}} or {{select}} to review saving {proposed}. Extras are excluded."),
                    };
                    (value.into(), help)
                }
            };
            Line(label, value, tag, help, Pick::Do(Action::SaveMix(i)))
        }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_slots_resolve_hashes_only_for_the_correct_lead_and_layer() {
        let mut slots = Slots::default();
        slots[0][5] = Some(Mix::Store([1, 0x378, 0x4B6]));
        slots[1][5] = Some(Mix::Store([1, 0x285, 0x36C]));
        let text = Format::Store.encode(slots).unwrap();
        let jason = "C04C0DEC FD8E278A 32EDDEE1";
        let mandy = "C2896A70 7C2FE4B0 F3A281F3";
        assert_eq!(text.lines().nth(6), Some(jason));
        assert_eq!(text.lines().nth(12), Some(mandy));
        assert_eq!(Format::Store.decode(&text), Some(slots));
        assert!(Format::Quick.decode(&text).is_none());
        assert!(Format::Quick.encode(slots).is_none());
        for invalid in [
            mandy,
            "C04C0DEC 32EDDEE1 FD8E278A",
            "C04C0DEC FD8E278A C04C0DEC",
            "C04C0DEC FD8E278A 79EEEBD3", // Watch, never shoes.
            "C04C0DEC FD8E278A 32EDDEE1 79EEEBD3",
            "C04C0DEC FD8E278A",
            "00000000 FD8E278A 32EDDEE1",
            "c04c0dec FD8E278A 32EDDEE1",
            "1 888 1206",
        ] {
            assert!(
                Format::Store
                    .decode(&text.replace(jason, invalid))
                    .is_none(),
                "{invalid}"
            );
        }
        assert!(Format::Store.decode(&text.replace(mandy, jason)).is_none());
        assert!(Format::Store.decode(&format!("{text}-\n")).is_none());
        let mut wrong = slots;
        wrong[0][0] = Some(Mix::Store([1, 1, 1]));
        assert!(Format::Store.encode(wrong).is_none());
        // The quick file's version, decimal keys, row order and empty marker stay intact.
        let old = format!(
            "VV-OUTFITS-1\n1 13 25\n{}1 81 161\n{}",
            "-\n".repeat(5),
            "-\n".repeat(5)
        );
        assert_eq!(
            Format::Quick.encode(Format::Quick.decode(&old).unwrap()),
            Some(old)
        );
    }

    #[test]
    fn slots_accept_only_three_keys_in_the_correct_leads_layers() {
        let mut slots = Slots::default();
        slots[0][5] = Some(Mix::Quick([1, 13, 25]));
        slots[1][5] = Some(Mix::Quick([80, 160, 240]));
        let text = Format::Quick.encode(slots).unwrap();
        assert_eq!(Format::Quick.decode(&text), Some(slots));
        for wrong in [
            "1 81 161",
            "1 25 13",
            "0 13 25",
            "1 13 25 0",
            "01 13 25",
            "1 13",
        ] {
            assert!(
                Format::Quick
                    .decode(&text.replace("1 13 25", wrong))
                    .is_none(),
                "{wrong}"
            );
        }
        assert!(
            Format::Quick
                .decode(&text.replace("80 160 240", "1 13 25"))
                .is_none()
        );
        assert!(Format::Quick.decode(&format!("{text}-\n")).is_none());
        assert!(
            Format::Quick
                .decode(&text.replace(Format::Quick.header(), "VV-OUTFITS-2"))
                .is_none()
        );
    }
}
