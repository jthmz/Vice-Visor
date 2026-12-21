//! Play as Mandy. A switch for the separately installed Mandy Love mod by
//! DeathWeaver, a Mandy-only build of Sweet-Victory's Protagonist Swap Mod.
//! That mod does the work and rereads `protagonist-swap.ini` beside its own
//! file every second. This module only edits documented settings in that
//! file. No game call, no code from the mod and no model data live here.

use std::path::PathBuf;

pub(super) const FILE: &str = "protagonist-swap.ini";
pub(super) const LIMIT: usize = 64 * 1024;

pub(super) const PLAY: &[&str] = &["Lucia", "Mandy"];
pub(super) const LOOKS: &[&str] = &super::OUTFITS;
// These are effective modes, not just lucia_clothes. When wardrobe is
// off the mod ignores lucia_clothes and replaces composed outfits.
const STORY: usize = 0;
pub(super) const GEAR: usize = 1;
const FIXED: usize = 2;
pub(super) const WEARS: &[&str] = &["Lucia's wardrobe", "Own + game gear", "Fixed outfit"];

pub(super) fn wears_help(pick: usize) -> &'static str {
    match pick {
        STORY => "Use Lucia's saved and story clothes on Mandy. Enables shops and the barber. Outfits can autosave. Use a spare save slot.",
        GEAR => "Keep Mandy's preset and allow game gear, shops and barber. Try Auto Equip Helmet under Gameplay. Outfits can autosave. Use a spare slot.",
        _ => "Keep Mandy in her preset. Turns off shops and barber. If a helmet disappears, try Own + game gear.",
    }
}

// Only original slots from the gallery are written, even in filtered rows.
pub(super) const BEACH_ROW: usize = 4;
pub(super) struct Collection {
    pub(super) name: &'static str,
    pub(super) outside: &'static str,
    pub(super) labels: [&'static str; 3],
    slots: [usize; 3],
    pub(super) help: &'static str,
}
pub(super) static COLLECTIONS: [Collection; 3] = [
    Collection {
        name: "Beachwear",
        outside: "Outside beachwear",
        labels: ["02 Leopard bikini", "05 Red wrap + shorts", "08 Pink top + shorts"],
        slots: [1, 4, 7],
        help: "Leopard bikini, red wrap or pink lace-up top. Left and Right preview the photos. Confirm to wear the highlighted look.",
    },
    Collection {
        name: "Streetwear",
        outside: "Outside streetwear",
        labels: ["01 Knotted tank", "07 Grey cami + denim", "09 Orange tie tee"],
        slots: [0, 6, 8],
        help: "Denim with a knotted tank or grey cami, or a tie-front tee with white shorts. Browse the photos, then confirm to wear one.",
    },
    Collection {
        name: "Activewear",
        outside: "Outside activewear",
        labels: ["03 Ribbed tank", "04 Clay crop tee", "06 Blue hoodie set"],
        slots: [2, 3, 5],
        help: "Running shorts with a ribbed tank, bike shorts with a clay tee or a matching blue hoodie set. Confirm to wear the highlighted look.",
    },
];

pub(super) fn collection(row: usize) -> Option<&'static Collection> {
    COLLECTIONS.get(row.checked_sub(BEACH_ROW)?)
}

/// What the file asks of the mod, as the menu's three choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Lead {
    pub(super) picks: [usize; 3],
}

impl Lead {
    /// Never change the character or wardrobe to make a preset work.
    fn own_outfit(self) -> Result<usize, &'static str> {
        if self.picks[0] == 0 {
            return Err("Select Mandy first");
        }
        if self.picks[2] == STORY {
            return Err("Use a Mandy preset");
        }
        Ok(self.picks[1])
    }

    /// A regular outfit outside the shortcut is different from a disabled choice.
    pub(super) fn in_collection(self, group: &Collection) -> Result<Option<usize>, &'static str> {
        let selected = self.own_outfit()?;
        Ok(group.slots.iter().position(|&look| look == selected))
    }
}

fn entry(line: &str) -> Option<(String, String)> {
    let (key, value) = line.split(';').next()?.split_once('=')?;
    Some((
        key.trim().to_ascii_lowercase(),
        value.trim().to_ascii_lowercase(),
    ))
}

/// Player can show a clamped value for repair. Life needs a valid config
/// before offering either a Mandy fitting or Jason's wardrobe.
fn checked(text: &str) -> Result<Lead, &'static str> {
    for (key, value) in text.lines().filter_map(entry) {
        let valid = match key.as_str() {
            "mod" | "lucia_clothes" => matches!(value.as_str(), "0" | "1" | "off" | "on"),
            "wardrobe" | "lucia_wardrobe" => {
                matches!(value.as_str(), "0" | "1" | "off" | "on" | "auto")
            }
            "lucia" => matches!(value.as_str(), "lucia" | "mandy"),
            "jason" => value == "jason",
            "look" | "lucia_look" => value.parse::<usize>().is_ok_and(|n| n < LOOKS.len()),
            _ => true,
        };
        if !valid {
            return Err("Check Mandy Love settings in Mods Manager.");
        }
    }
    Ok(parse(text))
}

pub(super) fn active(text: &str) -> bool {
    checked(text).is_ok_and(|lead| lead.picks[0] == 1)
}

pub(super) fn fitting(text: &str) -> Result<usize, &'static str> {
    checked(text)?.own_outfit()
}

// One successful Player edit, scoped to this menu session. Life's temporary
// fitting has its own rollback. No file reads or writes occur while indexing
// this row beyond the snapshot the Player page already reads.
pub(super) struct Undo {
    before: String,
    written: super::LeadFile,
    previous: &'static str,
}

impl Undo {
    pub(super) fn capture(before: String, written: super::LeadFile, row: usize) -> Option<Self> {
        // The regular menu may repair damaged settings. Never offer to put
        // those settings back, even if the parser could display a default.
        let lead = checked(&before).ok()?;
        checked(&written.1).ok()?;
        let previous = match row {
            0 => PLAY[lead.picks[0]],
            2 => WEARS[lead.picks[2]],
            _ => LOOKS[lead.picks[1]],
        };
        Some(Self { before, written, previous })
    }

    pub(super) fn restore(&self, reviewed: Option<&super::LeadFile>) -> Result<(), &'static str> {
        super::visor::ensure_lead_editable()?;
        if reviewed != Some(&self.written) || super::lead_file().as_ref() != Some(&self.written) {
            return Err(super::LEAD_CHANGED);
        }
        // Recheck all bytes just before replacement, including comments,
        // aliases, line endings and any fields owned by another editor.
        super::save(&self.written.0, Some(&self.written.1), &self.before)
            .map_err(|_| "Undo failed. Check protagonist-swap.ini before trying again.")
    }
}

pub(super) fn undo_item(undo: Option<&Undo>, file: Option<&super::LeadFile>) -> super::Item {
    use super::{Action, Item, UNDO_LEAD};
    let (value, help, action) = match undo {
        None => (
            "Nothing to undo",
            "Change Play Lucia as, Mandy's outfit or Mandy wears in Player to enable one undo this session. Jason's clothes have a separate restore.",
            Action::Unavailable,
        ),
        Some(saved) if Some(&saved.written) != file => (
            "Settings changed",
            "The Mandy Love file has changed or is unavailable. Undo is blocked to protect other edits. Your next Player change creates a new undo point.",
            Action::Unavailable,
        ),
        Some(saved) => (
            saved.previous,
            "Undo the last Mandy Love change made in Player. This restores the settings file only. Jason's clothes and any changes already saved in the game are separate.",
            Action::Option(UNDO_LEAD, &["Undo last change?"]),
        ),
    };
    Item { name: "Undo character settings", value: value.into(), help, action }
}

/// Read the file the way the mod does: comments after `;`, the last line wins.
pub(super) fn parse(text: &str) -> Lead {
    let (mut on, mut mandy, mut look, mut own) = (true, false, 0, false);
    let mut wardrobe = true;
    for (key, value) in text.lines().filter_map(entry) {
        match key.as_str() {
            "mod" => on = !matches!(value.as_str(), "off" | "0"),
            "lucia" => mandy = value == "mandy",
            "look" | "lucia_look" => {
                if let Ok(n) = value.parse::<usize>() {
                    look = n.min(LOOKS.len() - 1);
                }
            }
            "wardrobe" | "lucia_wardrobe" => wardrobe = !matches!(value.as_str(), "off" | "0"),
            "lucia_clothes" => own = matches!(value.as_str(), "off" | "0"),
            _ => {}
        }
    }
    let wears = match (wardrobe, own) {
        (false, _) => FIXED,
        (true, true) => GEAR,
        (true, false) => STORY,
    };
    Lead { picks: [usize::from(on && mandy), look, wears] }
}

/// Replace every line that sets `key`, keeping its comment and line ending.
/// Everything else in the file is returned byte for byte.
pub(super) fn set(text: &str, key: &str, value: &str) -> String {
    let mut out = String::with_capacity(text.len() + 32);
    let mut found = false;
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\r', '\n']);
        // Both spellings participate in last-line-wins parsing.
        if let Some((k, _)) = entry(body)
            && (k == key
                || (key == "lucia_look" && k == "look")
                || (key == "wardrobe" && k == "lucia_wardrobe"))
        {
            found = true;
            out.push_str(&k);
            out.push_str(" = ");
            out.push_str(value);
            if let Some(at) = body.find(';') {
                out.push(' ');
                out.push_str(&body[at..]);
            }
            out.push_str(&line[body.len()..]);
        } else {
            out.push_str(line);
        }
    }
    if !found {
        let ending = if text.contains("\r\n") { "\r\n" } else { "\n" };
        if !out.is_empty() && !out.ends_with('\n') {
            out.push_str(ending);
        }
        out.push_str(key);
        out.push_str(" = ");
        out.push_str(value);
        out.push_str(ending);
    }
    out
}

/// The new text for one menu choice, with the line shown once it is saved.
pub(super) fn choose(text: &str, row: usize, pick: usize) -> Option<(String, &'static str)> {
    const RELOAD: &str = "Save your game, then load that save once.";
    let (row, pick) = if let Some(group) = collection(row) {
        checked(text).ok()?.own_outfit().ok()?;
        (1, *group.slots.get(pick)?)
    } else {
        (row, pick)
    };
    Some(match (row, pick) {
        (0, 0) => (set(text, "mod", "off"), RELOAD),
        (0, 1) => (set(&set(text, "mod", "on"), "lucia", "mandy"), RELOAD),
        (1, n) if n < LOOKS.len() => (
            set(text, "lucia_look", &n.to_string()),
            "Outfit saved. The mod applies it within a second.",
        ),
        (2, STORY | GEAR | FIXED) => {
            let current = checked(text).ok()?;
            if current.picks[0] != 1 {
                return None;
            }
            // A single compare-and-save applies the pair. Never expose the
            // mod to an intermediate wardrobe=on with stale story clothes.
            let next = if current.picks[2] == pick {
                text.to_owned()
            } else {
                let next = set(text, "lucia_clothes", if pick == STORY { "on" } else { "off" });
                set(&next, "wardrobe", if pick == FIXED { "off" } else { "on" })
            };
            (next, "Check Mandy's face and outfit. Save to a new slot and reload once.")
        }
        _ => return None,
    })
}

/// Where the mod keeps its file: `LARP_MODS_DIR` when set, then `mods`
/// beside the executable, the same order the mod loader uses.
pub(super) fn path() -> Option<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(dir) = std::env::var_os("LARP_MODS_DIR").filter(|v| !v.is_empty()) {
        dirs.push(PathBuf::from(dir));
    }
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|d| d.join("mods")))
        && !dirs.contains(&dir)
    {
        dirs.push(dir);
    }
    find(&dirs, std::env::var("LARP_NO_MODS").ok().as_deref())
}

/// The loader skips duplicate plugin names. Never fall back to an unrelated
/// swap config if the first copy of Mandy Love has no usable settings yet.
fn find(folders: &[PathBuf], no_mods: Option<&str>) -> Option<PathBuf> {
    if no_mods.is_some_and(|v| v.trim() == "1") {
        return None;
    }
    let dir = folders
        .iter()
        .find(|dir| dir.join("mandy-love.asi").is_file())?;
    let file = dir.join(FILE);
    let meta = file.symlink_metadata().ok()?;
    (meta.is_file() && meta.len() <= LIMIT as u64).then_some(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    // The file as Mandy Love writes it, shortened to two comment lines.
    const WRITTEN: &str = "; The Protagonist Swap mod, Mandy-only build (no menu).\r\n; mod: on, or off.\r\nmod = on\r\nlucia = mandy\r\nlucia_look = 0\r\nwardrobe = on\r\nlucia_clothes = on\r\njason = jason\r\nswap_places = on\r\nlucia_was_swapped = yes\r\n";

    #[test]
    fn reads_the_mods_own_file_and_its_aliases() {
        assert_eq!(parse(WRITTEN).picks, [1, 0, 0]);
        assert_eq!(parse("").picks, [0, 0, 0]);
        assert_eq!(parse("lucia = mandy\nmod = 0\n").picks, [0, 0, 0]);
        assert_eq!(parse("MOD = On ; yes\nLucia = Mandy\nlook = 7").picks, [1, 7, 0]);
        assert_eq!(parse("lucia = lucia\nlucia_look = 99\nlucia_clothes = off").picks, [0, 8, 1]);
        // The last line wins, as in the mod's reader. A comment is not a setting.
        assert_eq!(parse("lucia = lucia\nlucia = mandy\n; mod = off\n").picks, [1, 0, 0]);
    }

    #[test]
    fn edits_only_the_chosen_lines() {
        let (lucia, _) = choose(WRITTEN, 0, 0).unwrap();
        assert_eq!(lucia, WRITTEN.replace("mod = on", "mod = off"));
        assert_eq!(parse(&lucia).picks, [0, 0, 0]);
        let (mandy, _) = choose(&lucia, 0, 1).unwrap();
        assert_eq!(mandy, WRITTEN);
        let (look, _) = choose(WRITTEN, 1, 8).unwrap();
        assert_eq!(look, WRITTEN.replace("lucia_look = 0", "lucia_look = 8"));
        let (own, _) = choose(WRITTEN, 2, 1).unwrap();
        assert_eq!(parse(&own).picks, [1, 0, 1]);
        assert_eq!(choose(&own, 2, 0).unwrap().0, WRITTEN);
        assert!(choose(WRITTEN, 1, 9).is_none() && choose(WRITTEN, 3, 0).is_none());
        for row in 0..3 {
            for pick in 0..[PLAY.len(), LOOKS.len(), WEARS.len()][row] {
                let (text, note) = choose(WRITTEN, row, pick).unwrap();
                assert_eq!(parse(&text).picks[row], pick);
                assert!(note.len() <= 74);
            }
        }
    }

    #[test]
    fn game_gear_respects_the_effective_wardrobe_and_preserves_the_rider() {
        let held = WRITTEN
            .replace("lucia_look = 0", "lucia_look = 7")
            .replace("wardrobe = on", "wardrobe = on ; old\r\nlucia_wardrobe = off ; locked");
        // The old UI said Lucia's wardrobe here, despite the effective lock.
        assert_eq!(parse(&held).picks, [1, 7, FIXED]);
        assert_eq!(choose(&held, 2, FIXED).unwrap().0, held);
        let (gear, note) = choose(&held, 2, GEAR).unwrap();
        assert_eq!(gear, held.replace("off ; locked", "on ; locked")
            .replace("lucia_clothes = on", "lucia_clothes = off"));
        assert_eq!(parse(&gear).picks, [1, 7, GEAR]);
        assert_eq!(fitting(&gear), Ok(7));
        assert!(note.contains("new slot") && wears_help(GEAR).contains("Helmet"));
        let fixed = choose(&gear, 2, FIXED).unwrap().0;
        assert_eq!(fixed, gear.replace("wardrobe = on", "wardrobe = off"));
        assert_eq!(parse(&fixed).picks, [1, 7, FIXED]);
        let story = choose(&fixed, 2, STORY).unwrap().0;
        assert_eq!(story, gear.replace("lucia_clothes = off", "lucia_clothes = on"));
        assert!(fitting(&story).is_err());
        assert_eq!(parse(&story).picks, [1, 7, STORY]);
    }

    #[test]
    fn gear_is_opt_in_and_rejects_an_inactive_or_damaged_profile() {
        let short = "lucia = mandy\nwardrobe = 0\n";
        assert_eq!(choose(short, 2, GEAR).unwrap().0,
            "lucia = mandy\nwardrobe = on\nlucia_clothes = off\n");
        for extra in ["mod = off", "lucia = lucia", "jason = mandy", "wardrobe = invalid", "look = 10"] {
            assert!(choose(&format!("{short}{extra}"), 2, GEAR).is_none());
        }
        assert!(choose(short, 2, WEARS.len()).is_none());
        assert!(WEARS.iter().all(|name| name.len() <= 21));
    }

    #[test]
    fn collections_cover_all_nine_looks_and_only_write_the_outfit_number() {
        let start = WRITTEN
            .replace("lucia_clothes = on", "lucia_clothes = off")
            .replace("lucia_look = 0", "lucia_look = 0 ; keep\r\nlook = 0");
        let mut seen = [false; 9];
        for (index, slots) in [[1, 4, 7], [0, 6, 8], [2, 3, 5]].into_iter().enumerate() {
            let row = BEACH_ROW + index;
            let group = collection(row).unwrap();
            for (i, raw) in slots.into_iter().enumerate() {
                let (saved, _) = choose(&start, row, i).unwrap();
                assert_eq!(saved, start.replace("look = 0", &format!("look = {raw}")));
                assert_eq!(parse(&saved).in_collection(group), Ok(Some(i)));
                assert_eq!(parse(&saved).picks, [1, raw, GEAR]);
                assert!(group.labels[i].starts_with(&format!("{:02} ", raw + 1)));
                assert!(group.labels[i].len() <= 21);
                assert!(!std::mem::replace(&mut seen[raw], true));
            }
            assert!(choose(&start, row, group.labels.len()).is_none());
            for raw in 0..9 {
                let (saved, _) = choose(&start, 1, raw).unwrap();
                assert_eq!(parse(&saved).picks[1], raw);
                assert_eq!(parse(&saved).in_collection(group).unwrap().is_some(), slots.contains(&raw));
            }
        }
        assert!(seen.into_iter().all(|v| v));
    }

    #[test]
    fn beachwear_requires_an_active_mandy_look() {
        for disabled in [
            WRITTEN,
            "mod = 0\nlucia = mandy\nwardrobe = off\n",
            "lucia = lucia\nlucia_clothes = off\n",
            "lucia = mandy\nwardrobe = off\nlucia_wardrobe = auto\n",
        ] {
            for (i, group) in COLLECTIONS.iter().enumerate() {
                assert!(parse(disabled).in_collection(group).is_err());
                assert!(choose(disabled, BEACH_ROW + i, 0).is_none());
            }
        }
        let own = format!("{WRITTEN}lucia_wardrobe = 0\r\n");
        assert_eq!(parse(&own).in_collection(&COLLECTIONS[0]), Ok(None));
        assert_eq!(
            choose(&own, BEACH_ROW, 2).unwrap().0,
            own.replace("lucia_look = 0", "lucia_look = 7")
        );
    }

    #[test]
    fn fitting_requires_mandy_and_a_recoverable_own_look() {
        assert!(active(WRITTEN)); // Jason's clothes are independent of Mandy's outfit source.
        for line in ["mod = off", "mod = unknown", "lucia = lucia", "jason = mandy"] {
            assert!(!active(&format!("{WRITTEN}{line}\n")));
        }
        assert!(fitting(WRITTEN).is_err()); // Story wardrobe takes precedence.
        let own = format!("{WRITTEN}lucia_clothes = off\r\nlook = 6\r\n");
        assert_eq!(fitting(&own), Ok(6));
        assert_eq!(fitting(&format!("{WRITTEN}lucia_wardrobe = 0\n")), Ok(0));
        for setting in [
            "mod = off",
            "mod = unknown",
            "lucia = lucia",
            "lucia_clothes = on",
            "lucia_look = 9",
            "look = -1",
            "look = nope",
        ] {
            assert!(fitting(&format!("{own}{setting}\n")).is_err(), "{setting}");
        }
        for (i, label) in LOOKS.iter().enumerate() {
            assert!(label.len() <= 20);
            assert!(label.starts_with(&format!("{:02} ", i + 1)));
        }
    }

    #[test]
    fn keeps_comments_endings_and_adds_missing_lines() {
        assert_eq!(set("mod=on ; keep me\n", "mod", "off"), "mod = off ; keep me\n");
        assert_eq!(set("a = 1\r\nMod = on", "mod", "off"), "a = 1\r\nmod = off");
        assert_eq!(set("a = 1\r\n", "lucia", "mandy"), "a = 1\r\nlucia = mandy\r\n");
        assert_eq!(set("a = 1", "lucia", "mandy"), "a = 1\nlucia = mandy\n");
        assert_eq!(set("", "mod", "on"), "mod = on\n");
        assert_eq!(set("mod = on\nmod = on\n", "mod", "off"), "mod = off\nmod = off\n");
        assert_eq!(set("; mod = on\nmodel = x\n", "mod", "off"), "; mod = on\nmodel = x\nmod = off\n");
    }

    #[test]
    fn outfit_aliases_agree_in_either_order() {
        for text in [
            "look = 7\n",
            "lucia_look = 0\nlook = 7\n",
            "look = 7\nlucia_look = 0\n",
        ] {
            let (next, _) = choose(text, 1, 4).unwrap();
            assert_eq!(next, text.replace(['7', '0'], "4"));
            assert_eq!(parse(&next).picks[1], 4);
        }
    }

    #[test]
    fn selects_the_first_plugin_before_looking_for_its_settings() {
        let root = std::env::temp_dir().join(format!("visor-lead-{}", std::process::id()));
        let (a, b) = (root.join("a"), root.join("b"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let dirs = [a.clone(), b.clone()];
        assert_eq!(find(&dirs, None), None);
        std::fs::write(a.join(FILE), WRITTEN).unwrap();
        assert_eq!(find(&dirs, None), None); // Orphaned INI.
        std::fs::write(b.join("mandy-love.asi"), []).unwrap();
        std::fs::write(b.join(FILE), WRITTEN).unwrap();
        assert_eq!(find(&dirs, None), Some(b.join(FILE)));
        assert_eq!(find(&dirs, Some(" 1 ")), None);
        std::fs::write(a.join("mandy-love.asi"), []).unwrap();
        assert_eq!(find(&dirs, Some("0")), Some(a.join(FILE)));
        std::fs::write(a.join(FILE), vec![b' '; LIMIT + 1]).unwrap();
        assert_eq!(find(&dirs, None), None);
        std::fs::remove_file(a.join(FILE)).unwrap();
        assert_eq!(find(&dirs, None), None);
        std::fs::remove_dir_all(root).unwrap();
    }
}
