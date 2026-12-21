//! Local wardrobe slots. The game receives nothing until a separate check or wear.
use super::{Action, Line, Path, Pick, clothes, read_settings, save};

const HEADER: &str = "VV-OUTFITS-1";
const LABELS: [&str; 6] = ["Slot 1", "Slot 2", "Slot 3", "Slot 4", "Slot 5", "Slot 6"];
const INVALID: &str = "Cannot read vice-outfits.txt. Your saved outfits are unchanged.";
const CHANGED: &str = "Outfit file changed or unavailable. Reopen Saved outfits and retry.";
type Keys = [u8; 3];
type Slots = [[Option<Keys>; LABELS.len()]; 2];

#[derive(Default)]
pub(super) struct Outfits {
    pub(super) source: usize,
    draft: Keys,
    slots: Slots,
    previous: Option<String>,
}

fn path(ini: &Path) -> std::path::PathBuf {
    ini.with_file_name("ram-assist").join("vice-outfits.txt")
}

fn decode(text: &str) -> Option<Slots> {
    let mut lines = text.lines();
    if lines.next()? != HEADER {
        return None;
    }
    let mut slots = Slots::default();
    for (lead, group) in slots.iter_mut().enumerate() {
        for slot in group {
            let line = lines.next()?;
            if line != "-" {
                let mut words = line.split(' ');
                let mut keys = Keys::default();
                for key in &mut keys {
                    let field = words.next()?;
                    *key = field.parse().ok()?;
                    if key.to_string() != field {
                        return None;
                    }
                }
                if words.next().is_some() {
                    return None;
                }
                clothes::resolve(keys, lead == 1)?;
                *slot = Some(keys);
            }
        }
    }
    lines.next().is_none().then_some(slots)
}

fn encode(slots: Slots) -> String {
    let mut text = format!("{HEADER}\n");
    for slot in slots.into_iter().flatten() {
        match slot {
            None => text.push_str("-\n"),
            Some([top, legs, shoes]) => text.push_str(&format!("{top} {legs} {shoes}\n")),
        }
    }
    text
}

impl Outfits {
    // Read once on entry. Keep both the selected source and the file snapshot
    // stable through the confirmation, even if the user opened a random look.
    pub(super) fn open(
        ini: &Path,
        mandy: bool,
        source: usize,
        id: u32,
    ) -> Result<Self, &'static str> {
        let [_, top, legs, shoes] = clothes::check_id(id).ok_or(INVALID)?.to_be_bytes();
        let draft = [top, legs, shoes];
        clothes::resolve(draft, mandy).ok_or(INVALID)?;
        let file = path(ini);
        if file.metadata().is_ok_and(|meta| meta.len() > 1024) {
            return Err(INVALID);
        }
        let previous = read_settings(&file).map_err(|_| INVALID)?;
        let slots = match previous.as_deref() {
            Some(text) => decode(text).ok_or(INVALID)?,
            None => Slots::default(),
        };
        Ok(Self {
            source,
            draft,
            slots,
            previous,
        })
    }

    pub(super) fn store(
        &mut self,
        ini: &Path,
        mandy: bool,
        i: usize,
    ) -> Result<String, &'static str> {
        clothes::resolve(self.draft, mandy).ok_or(INVALID)?;
        let mut next = self.slots;
        *next[usize::from(mandy)].get_mut(i).ok_or(INVALID)? = Some(self.draft);
        let text = encode(next);
        let file = path(ini);
        std::fs::create_dir_all(file.parent().unwrap())
            .and_then(|_| save(&file, self.previous.as_deref(), &text))
            .map_err(|_| CHANGED)?;
        self.previous = Some(text);
        self.slots = next;
        Ok(format!("{} saved. Worn clothes unchanged.", LABELS[i]))
    }

    pub(super) fn preview(&self, mandy: bool, i: usize) -> Option<clothes::Roll> {
        let keys = self.slots[usize::from(mandy)].get(i).copied().flatten()?;
        clothes::resolve(keys, mandy).map(|(picks, _)| picks)
    }

    pub(super) fn rows(&self, mandy: bool, pending: Option<Action>) -> Vec<Line> {
        let Some((_, draft)) = clothes::resolve(self.draft, mandy) else {
            return Vec::new();
        };
        let proposed = draft.join(" + ");
        let lead = usize::from(mandy);
        LABELS.into_iter().enumerate().map(|(i, label)| {
            let existing = self.slots[lead][i].and_then(|keys| clothes::resolve(keys, mandy));
            let (value, tag, mut help) = if let Some((_, names)) = existing {
                (names[0], "preview", format!(
                    "{}. {{select}} previews this set in Wear my mix. {{pin}} reviews a replacement.",
                    names.join(" + ")
                ))
            } else {
                ("Empty", "save", format!(
                    "{{pin}} or {{select}} to review saving {proposed}. Extras are excluded."
                ))
            };
            if pending == Some(Action::SaveMix(i)) {
                help = if let Some((_, names)) = existing {
                    format!("Replace {label}? Change {} to {proposed}.", names.join(" + "))
                } else {
                    format!("Save {proposed} to {label}?")
                };
            }
            Line(label, value.into(), tag, help, Pick::Do(Action::SaveMix(i)))
        }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_accept_only_three_keys_in_the_correct_leads_layers() {
        let mut slots = Slots::default();
        slots[0][5] = Some([1, 13, 25]);
        slots[1][5] = Some([80, 160, 240]);
        let text = encode(slots);
        assert_eq!(decode(&text), Some(slots));
        for wrong in [
            "1 81 161",
            "1 25 13",
            "0 13 25",
            "1 13 25 0",
            "01 13 25",
            "1 13",
        ] {
            assert!(decode(&text.replace("1 13 25", wrong)).is_none(), "{wrong}");
        }
        assert!(decode(&text.replace("80 160 240", "1 13 25")).is_none());
        assert!(decode(&format!("{text}-\n")).is_none());
        assert!(decode(&text.replace(HEADER, "VV-OUTFITS-2")).is_none());
    }
}
