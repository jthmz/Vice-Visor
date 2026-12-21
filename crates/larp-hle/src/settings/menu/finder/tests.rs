use super::*;

#[test]
fn pin_shortcuts_keep_typed_names_and_do_not_replay_actions() {
    let mut s = state_for_search();
    key(&mut s, 0, &[0xbf]);
    for &vk in b"KENT PAUL" { key(&mut s, 0, &[vk]); }
    key(&mut s, 0, &[0x2d]);
    assert_eq!(s.menu.find_pins.len(), 1);
    key(&mut s, BACK, &[27]);
    key(&mut s, 0, &[0xbf]);
    for &vk in b"REPAIR" { key(&mut s, 0, &[vk]); }
    pad(&mut s, STUDIO_KEY);
    assert_eq!(s.menu.find_pins.len(), 2);
    pad(&mut s, SPAWN_KEY);
    pad(&mut s, LEFT);
    pad(&mut s, LEFT);
    let f = s.menu.finder.as_ref().unwrap();
    assert_eq!(f.selected().unwrap().label, "Repair");
    pad(&mut s, STUDIO_KEY);
    assert_eq!(s.menu.find_pins.len(), 1);
    pad(&mut s, CONFIRM);
    assert_eq!(s.menu.page, PLAYER);
    assert!(!s.menu.spawn.busy());
    assert!(s.menu.note.as_deref().unwrap().contains("Kent Paul selected"));
}

#[test]
fn two_saved_photos_and_styled_looks_stay_distinct_and_filter_by_lead() {
    let mut s = state_for_search();
    let open = || Finder::from_entries(vec![
        Entry::new("Mandy store clothes", "Player", People, TargetRow::Page(PLAYER, 0), ""),
        Entry::new("Mandy's outfit", "Player", People, TargetRow::Page(PLAYER, 1), ""),
    ], &[]);
    let mut f = open();
    for query in ["mandy 02", "mandy 05", "mandy palm cove", "jason palm cove"] {
        assert!(search(&mut f, query).is_some(), "{query}");
        f.toggle_pin(&mut s);
    }
    assert_eq!(s.menu.find_pins.len(), 4);
    let mut f = open();
    f.bookmarks.clone_from(&s.menu.find_pins);
    f.filter = FILTERS.iter().position(|&(s, _)| s == Pinned).unwrap();
    assert_eq!(search(&mut f, ""), Some("Palm Cove"));
    assert_eq!(f.matches.len(), 4);
    assert_eq!(search(&mut f, "jason"), Some("Palm Cove"));
    assert!(matches!(f.selected().unwrap().destination, TargetRow::Styled { mandy: false, .. }));
    assert_eq!(f.matches.len(), 1);
    search(&mut f, "05");
    assert_eq!(f.selected_photo(), Some(4));
    f.toggle_pin(&mut s);
    assert!(f.selected().is_none());
    search(&mut f, "02");
    assert_eq!(f.selected_photo(), Some(1));
}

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

fn search(f: &mut Finder, query: &str) -> Option<&'static str> {
    f.query = query.into();
    f.filter();
    f.selected().map(|entry| entry.label)
}

#[test]
fn travel_lists_places_on_demand_and_preserves_surveyed_jump_actions() {
    let mut f = Finder::open(&state_for_search(), &[]);
    let initial = f.matches.clone();
    let places = |f: &Finder| f.matches.iter().filter(|&&i|
        matches!(f.entries[i].destination, TargetRow::Landmark(_))).count();
    assert_eq!(places(&f), 0);
    search(&mut f, "tp");
    assert_eq!(places(&f), 0);
    for section in [All, World] {
        f.filter = FILTERS.iter().position(|&(s, _)| s == section).unwrap();
        for (name, id) in [
            ("Big Day Motel", "L1199"), ("Grand Majestic Aparthotel", "L240"),
            ("Easy Inn Motel", "L309"), ("Eden Grove", "L21"),
            ("Sunlite Motel", "L46"), ("Plaza Island Motel", "L3587"), ("X Hotel", "L565"),
        ] {
            search(&mut f, name);
            assert!(matches!(f.selected().unwrap().destination, TargetRow::Browser(_)), "{name}");
            assert!(f.matches.iter().any(|&i| f.entries[i].destination == TargetRow::Landmark(id)));
            assert_eq!(search(&mut f, id), Some(name));
            assert!(f.selected().unwrap().destination == TargetRow::Landmark(id));
        }
        assert_eq!(search(&mut f, "l1"), Some("Vice Regal Hotel"));
        assert_eq!(search(&mut f, "ambrosia lodging big day"), Some("Big Day Motel"));
        assert!(f.selected().unwrap().destination == TargetRow::Landmark("L1199"));
        assert_eq!(search(&mut f, "omega pkwy buckskin gas"), Some("Xero Gas Station"));
        assert!(f.selected().unwrap().destination == TargetRow::Landmark("L5113"));
    }
    search(&mut f, "");
    assert_eq!(places(&f), 1410);
    for entry in f.entries.iter().filter(|e| matches!(e.destination, TargetRow::Landmark(_))) {
        assert!(entry.section == World);
        for pinned in [false, true] {
            let title = entry.display_label(None, pinned);
            assert!(title.len() < usize::from(VALUE_AT - LABEL_AT));
            assert_eq!(title.starts_with("* "), pinned);
        }
        let full = format!("{} / {}", entry.label, entry.area.unwrap());
        let lines = wrap(&full, usize::from(COLUMNS - 2));
        assert!(lines.len() <= 2 && lines.iter().all(|l| l.len() <= usize::from(COLUMNS - 2)), "{full}");
    }
    for section in [People, Models, Setup, Rides, Life, Recent, Pinned, All] {
        f.filter = FILTERS.iter().position(|&(s, _)| s == section).unwrap();
        search(&mut f, "");
        assert_eq!(places(&f), 0);
    }
    assert_eq!(f.matches, initial);
}

#[test]
fn directory_pins_keep_duplicate_names_and_jump_actions_distinct() {
    let mut s = state_for_search();
    let mut f = Finder::open(&s, &[]);
    search(&mut f, "nearby places");
    assert!(f.selected().unwrap().focus(&mut s));
    let location = s.menu.cursor[WORLD];
    for query in ["Big Day Motel", "L1199", "L406", "L553", "Repair"] {
        assert!(search(&mut f, query).is_some());
        assert!(!f.is_pinned(), "{query}");
        f.toggle_pin(&mut s);
    }
    assert_eq!(s.menu.find_pins.len(), 5);
    let mut f = Finder::open(&s, &[]);
    f.filter = FILTERS.iter().position(|&(s, _)| s == Pinned).unwrap();
    assert_eq!(search(&mut f, ""), Some("Repair"));
    assert_eq!(f.matches.len(), 5);
    assert_eq!(search(&mut f, "Xero Gas Station"), Some("Xero Gas Station"));
    assert_eq!(f.matches.len(), 2);
    assert!(f.selected().unwrap().destination == TargetRow::Landmark("L553"));
    search(&mut f, "crosstown");
    assert_eq!(f.matches.len(), 1);
    f.toggle_pin(&mut s);
    assert!(f.selected().is_none());
    search(&mut f, "Xero Gas Station");
    assert!(f.selected().unwrap().destination == TargetRow::Landmark("L406"));
    search(&mut f, "Big Day Motel");
    assert_eq!(f.matches.len(), 2);
    assert!(f.selected().unwrap().destination == TargetRow::Landmark("L1199"));
    s.menu.finder = Some(f);
    pad(&mut s, CONFIRM);
    assert!(s.menu.finder.is_none() && s.menu.spawn.busy());
    assert_eq!((s.menu.page, s.menu.cursor[WORLD]), (WORLD, location));
    pad(&mut s, BACK);
    assert!(!s.menu.spawn.busy() && s.menu.open);
    assert_eq!(s.menu.cursor[WORLD], location);
    assert_eq!(s.menu.find_pins.len(), 4);
}

#[test]
fn alternating_directory_and_wardrobe_queries_do_not_duplicate_either_index() {
    let mut f = Finder::open(&state_for_search(), &[]);
    f.entries.push(Entry::new("Mandy store clothes", "Player", People, TargetRow::Page(PLAYER, 0), ""));
    assert_eq!(search(&mut f, "Mandy Palm Cove"), Some("Palm Cove"));
    let count = f.entries.len();
    for _ in 0..2 {
        assert_eq!(search(&mut f, "L1199"), Some("Big Day Motel"));
        assert_eq!(search(&mut f, "Mandy Palm Cove"), Some("Palm Cove"));
        assert_eq!(f.entries.len(), count);
    }
}

#[test]
fn recent_reuses_available_catalog_rows_and_preserves_order_during_search() {
    let mut s = state_for_search();
    let mut f = Finder::open(&s, &[]);
    let model = |name| {
        f.entries
            .iter()
            .find_map(|e| match e.destination {
                TargetRow::Browser(path) if e.label == name => path.model,
                _ => None,
            })
            .unwrap()
    };
    let sanchez = model("Sanchez");
    let bear = model("Polar bear");
    let manchez = model("Manchez");
    assert_eq!(bear.0, 4);
    let history = [
        (2, bear.1),   // Same plugin op, wrong catalog category.
        (1, u64::MAX), // No current model with this key.
        sanchez,
        bear,
        manchez,
    ];
    f.matches.clear();
    f.filter_recent(&history, &[]);
    let names = |f: &Finder| {
        f.matches
            .iter()
            .map(|&i| f.entries[i].label)
            .collect::<Vec<_>>()
    };
    assert_eq!(names(&f), ["Sanchez", "Polar bear", "Manchez"]);
    f.matches.clear();
    f.filter_recent(&history, &["bike".into()]);
    assert_eq!(names(&f), ["Sanchez", "Manchez"]);
    let entry = f.selected().unwrap();
    let TargetRow::Browser(mut path) = entry.destination else {
        panic!()
    };
    path.model = Some(manchez);
    assert!(!path.focus(&mut s, entry.label));
    assert!(entry.focus(&mut s));
    assert_eq!(s.menu.page, SPAWN);
    assert!(!s.menu.spawn.busy());
}

#[test]
fn short_names_find_only_the_available_bikes_and_keep_section_filters() {
    use larp_gpu::emoto::Bike;
    let light = Bike::Light.menu_title();
    let ultra = Bike::Ultra.menu_title();
    let ride =
        |name: &'static str| Entry::new(name, "E-Moto", Rides, TargetRow::Page(SPAWN, 0), "");
    // Supply the menu labels directly so this works without local bike packs.
    let mut entries = Finder::open(&state_for_search(), &[]).entries;
    entries.retain(|e| e.parent != "E-Moto");
    entries.push(ride(ultra));
    let mut f = Finder::from_entries(entries, &[]);
    assert_eq!(search(&mut f, "LBX"), None);
    assert_eq!(search(&mut f, "sur ron"), Some(ultra));
    f.entries.push(ride(light));
    let mut f = Finder::from_entries(f.entries, &[]);
    for (query, expected) in [
        ("sur ron", light),
        ("Surron", light),
        ("surrons", light),
        ("light bee x", light),
        ("lbx", light),
        ("spawn LBX", light),
        ("bike", light),
        ("Ultra B", ultra),
        ("UB", ultra),
        ("electric bike ultra", ultra),
        ("bike cvt", "Bike CVT"),
        ("spawn bike manchez", "Manchez"),
        ("eboost", "FAN-E"),
    ] {
        assert_eq!(search(&mut f, query), Some(expected), "{query}");
    }
    f.filter = FILTERS.iter().position(|&(s, _)| s == Models).unwrap();
    assert_eq!(search(&mut f, "bike"), Some("Motorcycles"));
    assert_eq!(search(&mut f, "LBX"), None);
}

#[test]
fn phrases_rank_specific_character_and_world_rows_above_generic_matches() {
    let mut entries = Finder::open(&state_for_search(), &[]).entries;
    entries.retain(|e| {
        !matches!(e.label, "Wardrobe" | "Change clothes" | "Jason's clothes" | "Mandy store clothes")
    });
    entries.push(Entry::new(
        "Change clothes",
        "Life",
        Life,
        TargetRow::Today,
        "",
    ));
    let mut f = Finder::from_entries(entries, &[]);
    assert_eq!(search(&mut f, "wear my mix"), None);
    f.entries.push(Entry::new(
        "Jason's clothes",
        "Player",
        People,
        TargetRow::Page(PLAYER, 0),
        "",
    ));
    let mut f = Finder::from_entries(f.entries, &[]);
    for (query, expected) in [
        ("clothes", "Change clothes"),
        ("outfits", "Change clothes"),
        ("Jason", "Jason's clothes"),
        ("jason outfit", "Jason's clothes"),
        ("wear my mix", "Jason's clothes"),
        ("Mandy", "Mandy's outfit"),
        ("mandy clothes", "Mandy's outfit"),
        ("mandy helmet", "Mandy wears"),
        ("play as mandy", "Play Lucia as"),
        ("cash", "Add story cash"),
        ("life cash", "Add Life money"),
        ("weather", "Weather"),
        ("change weather", "Weather"),
        ("save time and weather", "My scenes"),
        ("waypoint", "Map waypoint"),
        ("teleport to waypoint", "Map waypoint"),
        ("tp", "Teleport"),
        ("tp objective", "Current objective"),
        ("save location", "Mark this spot"),
        ("undo teleport", "Undo last trip"),
        ("saved locations", "Go to my pin"),
        ("tp home", "Go to Home pin"),
        ("save meetup", "Save Meetup pin"),
        ("stunt spot", "Go to Stunt pin"),
        ("live objective", "Current objective"),
        ("mission marker", "Current objective"),
        ("mission", "Current objective"),
        ("swap character", "Switch character"),
        ("character swap", "Switch character"),
        ("change character", "Switch character"),
        ("raul", "Story guest"),
        ("DreQuan", "Story guest"),
        ("bae luxe", "Story guest"),
        ("kent paul", "Story guest"),
        ("jimmy de santa", "Story guest"),
        ("mario the dancer", "Story guest"),
        ("companion", "Story guest"),
        ("dismiss companion", "Dismiss guest"),
        ("jump forward", "Teleport forward"),
    ] {
        assert_eq!(search(&mut f, query), Some(expected), "{query}");
    }
    assert_eq!(search(&mut f, "obwo"), None);
}

#[test]
fn everyday_shortcuts_use_the_live_rows_and_respect_section_filters() {
    let mut f = Finder::open(&state_for_search(), &[]);
    for label in ["Player stats", "Repair", "Wash", "Current objective"] {
        assert!(f.entries.iter().take(VISIBLE).any(|e| e.label == label), "{label}");
        assert_eq!(f.entries.iter().filter(|e| e.label == label).count(), 1);
    }
    for (query, label, section) in [
        ("check health", "Player stats", People),
        ("check armour", "Player stats", People),
        ("fix car", "Repair", Rides),
        ("repair bike", "Repair", Rides),
        ("car wash", "Wash", Rides),
        ("clean vehicle", "Wash", Rides),
        ("GPS objective", "Current objective", World),
        ("mission GPS", "Current objective", World),
        ("nearby places", "Current location", World),
    ] {
        f.filter = FILTERS.iter().position(|&(s, _)| s == section).unwrap();
        assert_eq!(search(&mut f, query), Some(label), "{query}");
        assert!(matches!(f.selected().unwrap().destination, TargetRow::Browser(_)));
        f.filter = FILTERS.iter().position(|&(s, _)| s == Models).unwrap();
        search(&mut f, query);
        assert!(!f.matches.iter().any(|&i| f.entries[i].label == label));
    }
}

#[test]
fn held_locate_never_starts_a_check_repair_wash_or_jump() {
    for (query, label, page) in [
        ("check stats", "Player stats", PLAYER),
        ("fix vehicle", "Repair", RIDE),
        ("wash car", "Wash", RIDE),
        ("GPS objective", "Current objective", WORLD),
        ("places near me", "Current location", WORLD),
    ] {
        let mut s = state_for_search();
        key(&mut s, 0, &[0xbf]);
        assert_eq!(search(s.menu.finder.as_mut().unwrap(), query), Some(label));
        for _ in 0..2 {
            assert!(poll_devices(&mut s, 0, CONFIRM, true, true, &[], [0; BACK_PADS]));
            assert!(s.menu.finder.is_none());
            assert_eq!(s.menu.page, page);
            assert!(!s.menu.spawn.busy(), "{query}");
        }
        assert!(poll_devices(&mut s, 0, 0, true, false, &[], [0; BACK_PADS]));
        pad(&mut s, CONFIRM);
        if label == "Current location" {
            // This is an information row. Select cannot arm a teleport.
            assert!(!s.menu.spawn.busy());
            pad(&mut s, STUDIO_KEY);
        }
        assert!(s.menu.spawn.busy(), "{query}");
        pad(&mut s, BACK);
        assert!(!s.menu.spawn.busy());
    }
}

#[test]
fn stale_vehicle_shortcut_cannot_focus_the_replacement_row() {
    let mut s = state_for_search();
    let before = s.menu.page;
    let mut f = Finder::open(&s, &[]);
    assert_eq!(search(&mut f, "car wash"), Some("Wash"));
    // A changing ride can move Wash. Simulate a stale row index without
    // activating a test bike or depending on either live cursor number.
    let stale = f.entries.iter().find(|e| e.label == "Repair").unwrap().destination;
    f.entries[f.matches[f.at]].destination = stale;
    s.menu.finder = Some(f);
    pad(&mut s, CONFIRM);
    assert_eq!(s.menu.page, before);
    assert!(s.menu.note.as_deref().unwrap().contains("row changed"));
    assert!(s.menu.finder.is_none() && !s.menu.spawn.busy());
}

#[test]
fn wardrobe_results_follow_the_live_profile_and_preserve_the_first_five_picks() {
    let row = |label, section| Entry::new(label, "Player", section, TargetRow::Page(PLAYER, 0), "");
    let mut f = Finder::from_entries(
        vec![
            row("Mandy's outfit", People),
            row("Shuffle Mandy outfit", People),
            row("Change clothes", Life),
            row("Story guest", People),
            row("Current objective", World),
            row("Teleport", World),
            row("Switch character", People),
        ],
        &[],
    );
    assert_eq!(search(&mut f, "store clothes"), None);
    assert_eq!(search(&mut f, "random outfit"), None);
    f.entries.push(row("Jason's clothes", People));
    f.entries.push(row("Mandy store clothes", People));
    let mut f = Finder::from_entries(f.entries, &[]);
    let first: Vec<_> = f.entries.iter().take(6).map(|e| e.label).collect();
    assert_eq!(first, [
        "Change clothes", "Teleport", "Switch character", "Current objective",
        "Story guest", "Mandy store clothes",
    ]);
    for (query, expected) in [
        ("store items", "Mandy store clothes"),
        ("mandy clothes", "Mandy store clothes"),
        ("mandy shoes", "Mandy store clothes"),
        ("random outfit", "Mandy store clothes"),
        ("jason random outfit", "Jason's clothes"),
        ("mandy outfits", "Mandy's outfit"),
        ("mandy preset shuffle", "Shuffle Mandy outfit"),
    ] {
        assert_eq!(search(&mut f, query), Some(expected), "{query}");
    }
    f.filter = FILTERS.iter().position(|&(s, _)| s == Life).unwrap();
    assert_eq!(search(&mut f, "store clothes"), None);
    f.entries.push(row("Random outfit", Life));
    assert_eq!(search(&mut f, "random clothes"), Some("Random outfit"));
}

#[test]
fn find_exact_store_colors_only_in_an_available_wardrobe() {
    let mut f = Finder::from_entries(Vec::new(), &[]);
    assert_eq!(search(&mut f, "mandy chug light pink"), None);
    f.entries.push(Entry::new(
        "Mandy store clothes", "Player", People, TargetRow::Page(PLAYER, 0), "",
    ));
    assert_eq!(search(&mut f, "pi"), None);
    assert_eq!(f.entries.len(), 1);
    for (who, target) in [("mandy", true), ("jason", false)] {
        assert_eq!(search(&mut f, &format!("{who} big chug light pink")), Some("247 Big Chug T-Shirt"));
        assert_eq!(f.selected().unwrap().parent, "Light Pink");
        assert!(matches!(f.selected().unwrap().destination,
            TargetRow::Garment { mandy, key: 1 } if mandy == target));
        assert_eq!(f.entries.len(), 1 + 3551 + 400 + 36 + life::styled_names().count() * 2);
    }
    assert_eq!(search(&mut f, "Mandy 777 crop black"), Some("777 Crop Top"));
    assert_eq!(f.selected().unwrap().parent, "Black");
    assert_eq!(search(&mut f, "Mandy 777 crop neon orange"), Some("777 Crop Top"));
    assert_eq!(f.selected().unwrap().parent, "Neon Orange");
    assert_eq!(search(&mut f, "Jason quick white crew tee"), Some("Crew Neck T-Shirt"));
    assert_eq!(search(&mut f, "Jason midnight mile"), Some("Midnight Mile"));
    assert_eq!(search(&mut f, "Mandy midnight mile"), None);
    search(&mut f, "");
    assert_eq!(f.matches.len(), 1);
    f.filter = FILTERS.iter().position(|&(s, _)| s == Life).unwrap();
    assert_eq!(search(&mut f, "jason chug light pink"), None);
}

#[test]
fn mandy_photos_require_an_exact_query_and_the_active_character_directory() {
    for (slot, &label) in spawn::OUTFITS.iter().enumerate() {
        let (number, title) = label.split_once(' ').unwrap();
        for term in [number, title, label] {
            assert_eq!(mandy_photo(&normalized(&format!("Mandy {term}"))), Some(slot), "{term}");
        }
    }
    for term in ["Mandy", "02", "Mandy 00", "Mandy 10", "Mandy pink", "Mandy leopard",
        "Mandy blue hoodie red", "Jason leopard bikini", "Mandy 02 blue hoodie"] {
        assert_eq!(mandy_photo(&normalized(term)), None, "{term}");
    }

    let row = |label| Entry::new(label, "Player", People, TargetRow::Page(PLAYER, 0), "");
    let mut f = Finder::from_entries(vec![row("Mandy's outfit")], &[]);
    assert_eq!(search(&mut f, "Mandy 02"), None);
    assert_eq!(search(&mut f, "Mandy leopard bikini"), None);
    assert_eq!(f.selected_photo(), None);
    f.entries.push(row("Mandy store clothes"));
    for section in [All, People, World, Life, Rides, Models, Setup] {
        f.filter = FILTERS.iter().position(|&(s, _)| s == section).unwrap();
        let found = search(&mut f, "Mandy 02");
        if matches!(section, All | People) {
            assert_eq!(found, Some("Mandy's outfit"));
            assert_eq!(f.selected_photo(), Some(1));
        } else {
            assert_eq!(found, None);
            assert_eq!(f.selected_photo(), None);
        }
    }
    f.filter = 0;
    assert_eq!(search(&mut f, "Mandy LEOPARD bikini"), Some("Mandy's outfit"));
    assert_eq!(f.selected_photo(), Some(1));
    assert_eq!(search(&mut f, "Mandy outfits"), Some("Mandy's outfit"));
    assert_eq!(f.selected_photo(), None);
}

#[test]
fn only_full_picker_names_preview_guest_gestures() {
    let mut f = Finder::open(&state_for_search(), &[]);
    // Other categories can share a name. Select the gesture result by label.
    let locate = |f: &mut Finder, query: &str| {
        search(f, query);
        f.at = f.matches.iter().position(|&i| f.entries[i].label == "Guest gestures")
            .unwrap_or_else(|| panic!("Missing Guest gestures for {query}"));
        f.exact_gesture()
    };
    for (id, &name) in spawn::GESTURES.iter().enumerate() {
        assert_eq!(locate(&mut f, name), Some(id), "{name}");
    }
    for query in ["Hands up techno", "HANDSUP TECHNO", "hands-up techno"] {
        assert_eq!(search(&mut f, query), Some("Guest gestures"));
        assert_eq!(spawn::GESTURES[f.exact_gesture().unwrap()], "Hands-up techno");
    }
    for query in ["dance", "techno", "exhausted", "pin gesture", "Guest gestures"] {
        assert_eq!(locate(&mut f, query), None, "{query}");
    }
}

#[test]
fn a_guest_name_preselects_the_actor_without_inviting_them() {
    let mut s = state_for_search();
    key(&mut s, 0, &[0xbf]);
    for &vk in b"KENT PAUL" { key(&mut s, 0, &[vk]); }
    key(&mut s, CONFIRM, &[13]);
    assert_eq!(s.menu.page, PLAYER);
    assert!(!s.menu.spawn.busy());
    assert!(s.menu.note.as_deref().unwrap().contains("Kent Paul selected"));
    key(&mut s, CONFIRM, &[13]);
    assert!(s.menu.spawn.busy());
    key(&mut s, BACK, &[27]);
    assert!(!s.menu.spawn.busy());
}

#[test]
fn locating_an_alias_still_requires_a_separate_action() {
    let mut s = state_for_search();
    key(&mut s, 0, &[0xbf]);
    for &c in b"TP WAYPOINT" {
        key(&mut s, if c == b'P' { PERFORMANCE_KEY } else { 0 }, &[c]);
    }
    key(&mut s, CONFIRM, &[13]);
    assert_eq!(s.menu.page, WORLD);
    assert_eq!(s.menu.cursor[WORLD], 0);
    assert!(!s.menu.spawn.busy());
    key(&mut s, BACK, &[27]);
    assert!(s.menu.open);
    assert_eq!(s.menu.cursor[WORLD], 7);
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
