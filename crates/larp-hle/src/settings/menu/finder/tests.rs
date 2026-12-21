use super::*;

fn state_for_search() -> State {
    super::super::tests::menu_with_options()
}

fn key(s: &mut State, mask: u32, raw: &[u8]) {
    assert!(poll_devices(s, mask, 0, false, true, raw, [0; BACK_PADS]));
    assert!(poll_devices(s, 0, 0, false, false, &[], [0; BACK_PADS]));
}

fn pad(s: &mut State, mask: u32) {
    assert!(poll_devices(s, 0, mask, true, true, &[], [0; BACK_PADS]));
    assert!(poll_devices(s, 0, 0, true, false, &[], [0; BACK_PADS]));
}

#[test]
fn typing_shortcuts_finds_real_model_without_requesting_it() {
    let mut s = state_for_search();
    key(&mut s, 0, &[0xbf]);
    for c in b"MANCH" {
        key(&mut s, 0, &[*c]);
    }
    assert_eq!(
        s.menu.finder.as_ref().unwrap().selected().unwrap().label,
        "Manchez"
    );
    key(&mut s, CONFIRM, &[13]);
    assert_eq!(s.menu.page, SPAWN);
    assert!(!s.menu.spawn.busy());
    key(&mut s, BACK, &[27]);
    assert!(s.menu.open);
    key(&mut s, BACK, &[27]);
    assert_eq!(s.menu.cursor[SPAWN], 0);
    key(&mut s, 0, &[0xbf]);
    key(&mut s, RAM_KEY, b"R");
    key(&mut s, 0, b"A");
    key(&mut s, 0, b"M");
    assert_eq!(s.menu.finder.as_ref().unwrap().query, "ram");
    key(&mut s, BACK, &[27]);
    assert!(s.menu.open && s.menu.finder.is_none());
    assert_eq!(s.menu.page, SPAWN);
}

#[test]
fn controller_keypad_edits_without_pinning_or_opening_a_result() {
    let mut s = state_for_search();
    pad(&mut s, SPAWN_KEY);
    pad(&mut s, SPAWN_KEY);
    assert!(s.menu.finder.as_ref().unwrap().entries.len() > 200);
    pad(&mut s, PIN);
    pad(&mut s, LEFT);
    pad(&mut s, CONFIRM);
    pad(&mut s, RIGHT);
    pad(&mut s, CONFIRM);
    pad(&mut s, SPAWN_KEY);
    assert_eq!(s.menu.finder.as_ref().unwrap().query, "f");
    #[cfg(debug_assertions)]
    overlay::preview_menu("quick-find-pad");
    pad(&mut s, PREV_PAGE);
    key(&mut s, DOWN, &[0x28]);
    assert_eq!(s.menu.finder.as_ref().unwrap().keypad, None);
    assert_eq!(s.menu.finder.as_ref().unwrap().at, 1);
    pad(&mut s, PIN);
    pad(&mut s, BACK);
    assert_eq!(s.menu.finder.as_ref().unwrap().keypad, None);
    pad(&mut s, RIGHT);
    pad(&mut s, RIGHT);
    assert_eq!(
        s.menu.finder.as_ref().unwrap().selected().unwrap().label,
        "Teleport"
    );
    pad(&mut s, CONFIRM);
    assert_eq!(s.menu.page, WORLD);
    assert!(!s.menu.spawn.busy());
    assert!(s.menu.finder.is_none());
}

#[test]
fn every_result_opens_a_live_row_and_preserves_the_back_path() {
    let mut s = state_for_search();
    let f = Finder::open(&s, &[]);
    for entry in &f.entries {
        assert!(entry.focus(&mut s), "{}", entry.label);
        assert!(!s.menu.spawn.busy() && !s.menu.life.busy());
        assert!(s.menu.edit.is_none() && s.menu.open);
    }
    for (query, label) in [
        ("money", "Add story cash"),
        ("helmet", "Mandy wears"),
        ("night motel", "Lights past the motel"),
        ("scene 6", "Scene 6"),
        ("teleport forward", "Teleport forward"),
    ] {
        let mut f = Finder::open(&s, &[]);
        f.query = query.into();
        f.filter();
        assert!(
            f.matches.iter().any(|&i| f.entries[i].label == label),
            "{query}"
        );
    }
    let entry = f
        .entries
        .iter()
        .find(|e| e.label == "Teleport forward")
        .unwrap();
    assert!(entry.focus(&mut s));
    key(&mut s, BACK, &[27]);
    assert!(s.menu.open);
    assert_eq!(s.menu.cursor[WORLD], 7);
}

#[test]
fn no_match_suspension_and_editor_guards() {
    let mut s = state_for_search();
    s.menu.edit = Some(0);
    key(&mut s, 0, &[0xbf]);
    assert!(s.menu.finder.is_none());
    s.menu.edit = None;
    key(&mut s, 0, &[0xbf]);
    for _ in 0..33 {
        key(&mut s, 0, b"Z");
    }
    key(&mut s, CONFIRM, &[13]);
    let f = s.menu.finder.as_ref().unwrap();
    assert_eq!(f.query.len(), 30);
    assert!(f.selected().is_none());
    key(&mut s, 0, &[0x2e]);
    suspend_menu(&mut s);
    key(&mut s, SPAWN_KEY, b"S");
    assert!(s.menu.finder.as_ref().unwrap().query.is_empty());
    key(&mut s, SPAWN_KEY, b"S");
    assert_eq!(s.menu.finder.as_ref().unwrap().query, "s");
    close(&mut s);
    assert!(s.menu.finder.is_none());
}
