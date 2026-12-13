//! Play as Mandy. A switch for the separately installed Mandy Love mod by
//! DeathWeaver, a Mandy-only build of Sweet-Victory's Protagonist Swap Mod.
//! That mod does the work and rereads `protagonist-swap.ini` beside its own
//! file every second. This module only edits three documented lines of that
//! file. No game call, no code from the mod and no model data live here.

use std::path::{Path, PathBuf};

pub(super) const FILE: &str = "protagonist-swap.ini";
const LIMIT: u64 = 64 * 1024;

pub(super) const PLAY: &[&str] = &["Lucia", "Mandy"];
pub(super) const LOOKS: &[&str] = &[
    "Outfit 1", "Outfit 2", "Outfit 3", "Outfit 4", "Outfit 5", "Outfit 6", "Outfit 7",
    "Outfit 8", "Outfit 9",
];
pub(super) const WEARS: &[&str] = &["Lucia's wardrobe", "Her own outfit"];

/// What the file asks of the mod, as the menu's three choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Lead {
    pub(super) picks: [usize; 3],
}

fn entry(line: &str) -> Option<(String, String)> {
    let (key, value) = line.split(';').next()?.split_once('=')?;
    Some((
        key.trim().to_ascii_lowercase(),
        value.trim().to_ascii_lowercase(),
    ))
}

/// Read the file the way the mod does: comments after `;`, the last line wins.
pub(super) fn parse(text: &str) -> Lead {
    let (mut on, mut mandy, mut look, mut own) = (true, false, 0, false);
    for (key, value) in text.lines().filter_map(entry) {
        match key.as_str() {
            "mod" => on = !matches!(value.as_str(), "off" | "0"),
            "lucia" => mandy = value == "mandy",
            "look" | "lucia_look" => {
                if let Ok(n) = value.parse::<usize>() {
                    look = n.min(LOOKS.len() - 1);
                }
            }
            "lucia_clothes" => own = matches!(value.as_str(), "off" | "0"),
            _ => {}
        }
    }
    Lead {
        picks: [usize::from(on && mandy), look, usize::from(own)],
    }
}

/// Replace every line that sets `key`, keeping its comment and line ending.
/// Everything else in the file is returned byte for byte.
pub(super) fn set(text: &str, key: &str, value: &str) -> String {
    let mut out = String::with_capacity(text.len() + 32);
    let mut found = false;
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\r', '\n']);
        if entry(body).is_some_and(|(k, _)| k == key) {
            found = true;
            out.push_str(key);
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
    Some(match (row, pick) {
        (0, 0) => (set(text, "mod", "off"), RELOAD),
        (0, 1) => (set(&set(text, "mod", "on"), "lucia", "mandy"), RELOAD),
        (1, n) if n < LOOKS.len() => (
            set(text, "lucia_look", &n.to_string()),
            "Outfit saved. The mod applies it within a second.",
        ),
        (2, 0) => (set(text, "lucia_clothes", "on"), RELOAD),
        (2, 1) => (set(text, "lucia_clothes", "off"), RELOAD),
        _ => return None,
    })
}

/// Where the mod keeps its file: `LARP_MODS_DIR` when set, then `mods`
/// beside the executable, the same order the mod loader uses.
pub(super) fn folders() -> Vec<PathBuf> {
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
    dirs
}

/// The first settings file of a plausible size. The mod writes it at its
/// first start, so a missing file means the mod has not run from here.
pub(super) fn find(folders: &[PathBuf]) -> Option<PathBuf> {
    folders
        .iter()
        .map(|dir| dir.join(FILE))
        .find(|file| usable(file))
}

fn usable(file: &Path) -> bool {
    file.metadata()
        .is_ok_and(|m| m.is_file() && m.len() <= LIMIT)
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
    fn finds_the_first_folder_that_holds_the_file() {
        let root = std::env::temp_dir().join(format!("visor-lead-{}", std::process::id()));
        let (a, b) = (root.join("a"), root.join("b"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let dirs = [a.clone(), b.clone()];
        assert_eq!(find(&dirs), None);
        std::fs::write(b.join(FILE), WRITTEN).unwrap();
        assert_eq!(find(&dirs), Some(b.join(FILE)));
        std::fs::write(a.join(FILE), vec![b' '; LIMIT as usize + 1]).unwrap();
        assert_eq!(find(&dirs), Some(b.join(FILE)));
        std::fs::remove_dir_all(root).unwrap();
    }
}
