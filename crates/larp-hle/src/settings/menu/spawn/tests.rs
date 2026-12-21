use super::*;
use crate::settings::load;
use std::fs;

// Debug rasterization of a neon panel can exceed the story heartbeat window.
// The test has no script thread, so relay a fresh sample after writing a BMP.
#[cfg(debug_assertions)]
pub(super) fn preview(name: &str) {
    let protection = visor::god_mode();
    let scene = visor::scene();
    overlay::preview_menu(name);
    assert_eq!(visor::poll(1, 0, 0).id, 0);
    if let Some(on) = protection {
        visor::publish_protection(on as u32);
    }
    if let Some((bays, live, pending)) = scene {
        visor::publish_scene(bays, live, pending);
    }
}

#[test]
fn player_review_cannot_be_retargeted_by_a_profile_change() {
    let mut b = Browser::default();
    let rows = items(&b, PLAYER);
    let named = |name| rows.iter().find(|r| r.name == name);
    b.player_review = Some(visor::WANTED);
    b.choice = Some(7);
    assert!(!stale_review(&b, PLAYER, named("Wanted level")));
    assert!(stale_review(&b, PLAYER, named("Player stats")));
    assert!(stale_review(&b, PLAYER, None));
    b.choice = Some(0);
    assert!(stale_review(&b, PLAYER, named("Guest gestures")));
    b.cancel();
    assert!(!stale_review(&b, PLAYER, named("Guest gestures")));
    assert!(b.player_review.is_none());
}

#[test]
fn all_positions_and_option_ranges_fit() {
    let mut b = Browser::default();
    for side in 0..3 {
        for dist in 0..3 {
            for enter in 0..2 {
                b.placement = [side, dist, enter];
                for m in MODELS {
                    let flags = b.flags(*m);
                    assert!(flags < 32);
                    let initial = if m.start_wide() { 2 } else { dist };
                    assert_eq!((flags & 3, (flags >> 2) & 3), (side as u32, initial as u32));
                    assert_eq!(flags & 16 != 0, enter == 1 && m.kind == 1 && !m.placement_only());
                    // An explicit choice always wins over a larger starting distance.
                    b.parking = Some(b.placement);
                    assert_eq!((b.flags(*m) >> 2) & 3, dist as u32);
                    assert_eq!(b.flags(*m) & 16, flags & 16);
                    b.parking = None;
                }
            }
        }
    }
    let shelves = [Shelf::Main, Shelf::Trips]
        .into_iter()
        .chain((0..TRIPS.len()).map(Shelf::Trip));
    let pages = shelves
        .map(|shelf| (SPAWN, shelf))
        .chain((RIDE..=PLAYER).map(|page| (page, Shelf::Main)));
    for (page, shelf) in pages {
        b.shelf = shelf;
        for row in items(&b, page) {
            assert!(row.name.len() <= 31);
            assert!(row.value.len() <= 25);
            assert!(wrap(row.help, 74).len() <= 3);
            if let Action::Option(op, values) = row.action {
                let n = match op {
                    10 | 11 => 1,
                    12 | 19 => 9,
                    17 => 8,
                    13 => 7,
                    16 => 4,
                    22 => 5,
                    FAN_E => {
                        assert_eq!(values, ["On / 68 mph target", "Off / resume tune"]);
                        2
                    }
                    ROCKET => {
                        assert_eq!(values, ["On / Arm jets", "Off / Cut jets"]);
                        2
                    }
                    ROAD_ROCKETS => {
                        assert_eq!(values, ["Street / wheelspin", "Grip / traction", "Off / resume tune"]);
                        3
                    }
                    BIKE_CVT => {
                        // The two ways to leave CVT have different effects on a stacked tune.
                        assert_eq!(values, ["On / 120 or 135", "Extended / 150 or 165",
                            "Off / reset to 1x", "Off / keep tune"]);
                        4
                    }
                    visor::STORY_CASH => {
                        assert!(row.value.contains("BuckMe") && row.help.contains("BuckMe"));
                        assert!(row.help.contains("$20,000") && row.help.contains("$100,000"));
                        1
                    }
                    33..=37 | 39 => 1,
                    visor::WANTED => 8,
                    visor::PLAYER_STATS => 1,
                    visor::PHOTO_CLOCK => 3,
                    visor::GUEST_ORDERS => 4,
                    GUEST_POSE => {
                        assert_eq!(&values[7..], &["Techno dance", "Mellow hip-hop", "Hands-up techno", "Squats", "Catching breath"]);
                        12
                    }
                    38 => SET_NAMES.len(),
                    30 | 100 | 101 => 3,
                    14 | 102 => 2,
                    15 => 6,
                    20 => 24,
                    21 => {
                        assert_eq!(values, ["Automatic", "Sunny", "Clear", "Mixed", "Fog",
                            "Heavy rain", "Thunderstorm", "Max thunderstorm"]);
                        assert_eq!(values[trips::MAX_THUNDERSTORM], "Max thunderstorm");
                        8
                    }
                    31 => 4,
                    NOW => 1,
                    night::MOOD => 5,
                    night::THEORY => 4,
                    teleport::OP => 1,
                    visor::PARTNER | DISMISS_GUEST | RETURN_LEAD => 1,
                    visor::CAST_PREVIEW => GUESTS.len() + 1,
                    visor::STORY_GUEST => {
                        assert_eq!(values[7], "Mandy");
                        assert_eq!(&values[11..13], &["Ricky Miller", "Kent Paul"]);
                        assert_eq!(values.last(), Some(&"Mario the Dancer"));
                        assert!(row.help.contains("Mandy slot can look like Lucia"));
                        32
                    }
                    sets::DIRECTOR | sets::WILDCARD => 6,
                    sets::BUILDER => 4,
                    MANDY_WEAR => {
                        assert_eq!(values, ["Lucia's wardrobe", "Own + game gear", "Fixed outfit"]);
                        for i in 0..3 {
                            assert!(wrap(lead::wears_help(i), usize::from(COLUMNS - 2)).len() <= 3);
                        }
                        3
                    }
                    UNDO_LEAD => 1,
                    LEAD.. => [2, 9, 3, 9, 3, 3, 3][(op - LEAD) as usize],
                    SCENE if page == WORLD => TRIPS.len(),
                    SCENE.. if shelf == Shelf::Trip((op - SCENE) as usize) => 1,
                    _ => panic!("Unsupported action"),
                };
                assert_eq!(values.len(), n, "unexpected option count for {}", row.name);
                assert!(values.iter().all(|v| v.len() <= 21));
            }
        }
    }
}

#[test]
fn guest_shortlist_wraps_in_cast_order_and_keeps_the_review_visible() {
    use prompts::Device;
    let mut b = Browser::default();
    assert_eq!(next_pinned_guest(&b, 0, true), None);
    b.guest_pins.insert(7);
    assert_eq!(next_pinned_guest(&b, 7, true), Some(7));
    b.guest_pins.extend([11, 1]);
    assert_eq!(next_pinned_guest(&b, 6, true), Some(7));
    assert_eq!(next_pinned_guest(&b, 6, false), Some(1));
    assert_eq!(next_pinned_guest(&b, 11, true), Some(1));
    assert_eq!(next_pinned_guest(&b, 1, false), Some(11));
    b.guest_pins.extend(0..GUESTS.len());
    for device in [Device::Keyboard, Device::Xbox, Device::PlayStation] {
        for (i, name) in GUESTS.iter().enumerate() {
            let help = guest_help(&b, i);
            let text = device.help(&help);
            assert!(text.contains("unpin") && text.contains("keep your lead"));
            assert_eq!(text.contains("look like Lucia"), *name == "Mandy");
            assert!(wrap(&text, usize::from(COLUMNS - 2)).len() <= 3);
        }
    }
}

#[test]
fn guest_shuffle_skips_current_and_stays_with_two_or_more_pins() {
    let mut b = Browser::default();
    assert!(!b.can_shuffle_guest());
    b.player_review = Some(visor::CAST_PREVIEW);
    assert!(!b.can_shuffle_guest());
    b.choice = Some(0);
    assert!(b.can_shuffle_guest());
    assert!(roll_guest(&b, None).unwrap() < GUESTS.len());
    for pins in [None, Some(1)] {
        b.guest_pins.extend(pins);
        assert!(trial_help(&b, 0).contains("shuffles all"));
        for i in 0..GUESTS.len() {
            let pick = roll_guest(&b, Some(i)).unwrap();
            assert!(pick < GUESTS.len() && pick != i);
        }
    }
    b.guest_pins.insert(7);
    assert_eq!(roll_guest(&b, Some(1)), Some(7));
    assert_eq!(roll_guest(&b, Some(7)), Some(1));
    b.guest_pins.insert(GUESTS.len() - 1);
    for i in 0..GUESTS.len() {
        let pick = roll_guest(&b, Some(i)).unwrap();
        assert!(b.guest_pins.contains(&pick) && pick != i);
    }
    b.player_review = Some(RETURN_LEAD);
    assert!(!b.can_shuffle_guest());
    b.player_review = Some(visor::STORY_GUEST);
    assert!(b.can_shuffle_guest());
    b.choice = Some(GUESTS.len());
    assert!(!b.can_shuffle_guest());
    b.cancel();
    assert!(!b.can_shuffle_guest());
}

#[test]
fn guest_trial_is_opt_in_and_return_is_immediately_below_start() {
    assert_eq!(cast_trial_rows(false).count(), 0);
    let mut rows = cast_trial_rows(true);
    let Action::Option(visor::CAST_PREVIEW, choices) = rows.next().unwrap().action else { panic!() };
    assert_eq!(choices[0], "Invited guest");
    assert_eq!(&choices[1..], GUESTS);
    assert_eq!(trial_value(0), 1);
    let mut b = Browser::default();
    b.guest_pins.extend([1, 7]);
    for (i, name) in choices.iter().enumerate() {
        if i != 0 { assert_eq!(trial_value(i), 0x100 + i as u64); }
        let text = trial_help(&b, i);
        for (device, key) in [
            (prompts::Device::Keyboard, "V"),
            (prompts::Device::Xbox, "RT"),
            (prompts::Device::PlayStation, "R2"),
        ] {
            let help = device.help(&text);
            if i != 0 { assert!(help.contains(*name)); }
            assert_eq!(help.contains("look like Lucia"), *name == "Mandy");
            assert!(help.contains(&format!("{key} shuffles pins")));
            assert!(help.contains("up to 15 sec") && help.contains("15 m") && help.contains("saves"));
            assert!(help.contains("Return to lead"));
            assert!(wrap(&help, usize::from(COLUMNS - 2)).len() <= 3, "{help}");
        }
    }
    assert!(matches!(rows.next().unwrap().action, Action::Option(RETURN_LEAD, _)));
    assert!(rows.next().is_none());
}

#[test]
fn named_guest_controller_review_and_return() {
    // Never change the preview opt-in on a process running other tests.
    const CHILD: &str = "LARP_TEST_CAST_REVIEW";
    let parent = std::env::var(CHILD).ok().map(|id| id.parse::<u32>().unwrap());
    let id = parent.unwrap_or_else(std::process::id);
    let root = std::env::temp_dir().join(format!("visor-cast-review-{id}"));
    if parent.is_none() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", std::thread::current().name().unwrap(), "--nocapture"])
            .env(CHILD, id.to_string())
            .env("LARP_MODS_DIR", &root)
            .env_remove("LARP_NO_MODS")
            .env("VICE_VISOR_CAST_PREVIEW", "1")
            .output().unwrap();
        assert!(output.status.success() && String::from_utf8_lossy(&output.stdout).contains("1 passed;"),
            "{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        return;
    }
    fs::create_dir(&root).unwrap();
    let plugin = root.join("mandy-love.asi");
    let config = root.join(lead::FILE);
    fs::write(&plugin, []).unwrap();
    fs::write(&config, "mod = off\nlucia = mandy\n").unwrap();
    let mut s = super::super::tests::menu_with_options();
    s.menu.page = PLAYER;
    let row = items(&s.menu.spawn, PLAYER).iter().position(|r| r.name == "Play as guest").unwrap();
    s.menu.cursor[PLAYER] = row;
    s.menu.spawn.guest_pins.extend([1, 7]);
    let pad = |s: &mut State, button| {
        assert!(poll_devices(s, 0, button, true, true, &[], [0; BACK_PADS]));
        poll_devices(s, 0, 0, true, false, &[], [0; BACK_PADS]);
    };
    assert_eq!(visor::poll(1, 0, 0).id, 0);
    pad(&mut s, CONFIRM);
    assert_eq!(s.menu.spawn.choice, Some(0));
    assert!(pad_keys(&s).contains("RT Shuffle") && !pad_keys(&s).contains("Y Pin"));
    pad(&mut s, PIN);
    assert_eq!(s.menu.spawn.guest_pins.len(), 2);
    pad(&mut s, RIGHT);
    assert!(pad_keys(&s).contains("Y Pin"));
    pad(&mut s, PIN);
    assert!(s.menu.spawn.guest_pins.contains(&0));
    assert!(pad_keys(&s).contains("Y Unpin"));
    assert!(super::keys(&s.menu.spawn, PLAYER).contains("F unpin"));
    pad(&mut s, PIN);
    pad(&mut s, LEFT);
    pad(&mut s, UP);
    assert_eq!(s.menu.spawn.choice, Some(8));
    pad(&mut s, STUDIO_KEY | CONFIRM);
    assert_eq!(s.menu.spawn.choice, Some(8));
    assert!(poll_devices(&mut s, 0, STUDIO_KEY, true, true, &[], [0; BACK_PADS]));
    assert_eq!(s.menu.spawn.choice, Some(2));
    pad(&mut s, STUDIO_KEY | CONFIRM);
    assert_eq!(s.menu.spawn.choice, Some(2));
    assert_eq!(s.menu.spawn.last_guest, 0);
    assert_eq!(visor::poll(1, 0, 0).id, 0);
    pad(&mut s, STUDIO_KEY);
    assert_eq!(s.menu.spawn.choice, Some(8));
    pad(&mut s, DOWN);
    assert_eq!(s.menu.spawn.choice, Some(2));
    pad(&mut s, RIGHT | CONFIRM);
    assert_eq!(s.menu.spawn.choice, Some(2));
    pad(&mut s, BACK);
    assert_eq!(visor::poll(1, 0, 0).id, 0);
    pad(&mut s, CONFIRM);
    pad(&mut s, UP);
    pad(&mut s, STUDIO_KEY);
    pad(&mut s, CONFIRM);
    let start = visor::poll(1, 0, 0);
    assert_eq!((start.op, start.value, start.flags, start.reserved), (61, 0x102, 0, 0));
    assert_eq!(s.menu.cursor[PLAYER], row + 1);
    assert_eq!(visor::poll(1, start.id, 0x03000202).id, 0);
    assert_eq!(items(&s.menu.spawn, PLAYER)[row + 1].value, "Back to Lucia");
    assert!(visor::ensure_lead_editable().is_err());
    pad(&mut s, CONFIRM);
    pad(&mut s, CONFIRM);
    let back = visor::poll(1, 0, 0);
    assert_eq!((back.op, back.value), (61, 0));
    assert_eq!(visor::poll(1, back.id, 1).id, 0);
    assert!(visor::ensure_lead_editable().is_ok());
    assert_eq!(visor::cast_return_label(), "End guest trial");
    assert_eq!(visor::poll(1, 0, 0).id, 0);
    visor::publish_scene(1, 0, 0);
    visor::publish_life(1., 2., 3., 1);
    let rows = items(&s.menu.spawn, PLAYER);
    assert_eq!(rows[row + 1].value, "No active trial");
    assert!(matches!(rows[row + 1].action, Action::Option(RETURN_LEAD, _)));

    // The active profile only renames Lucia's slot. Keep the confirmed
    // return name through the automatic return, even across a redraw.
    let enabled = "mod = on\nlucia = mandy\nwardrobe = off\n";
    for (settings, reply, lead) in [
        (enabled, 0x03000202, "Mandy"),
        (enabled, 0x03000102, "Jason"),
        ("mod = on\nlucia = lucia\n", 0x03000202, "Lucia"),
        ("mod = on\nlucia = mandy\nwardrobe = invalid\n", 0x03000202, "Lucia"),
    ] {
        fs::write(&config, settings).unwrap();
        assert_eq!(visor::poll(1, 0, 0).id, 0);
        s.menu.cursor[PLAYER] = row;
        for button in [CONFIRM, DOWN, CONFIRM] {
            pad(&mut s, button);
        }
        let start = visor::poll(1, 0, 0);
        assert_eq!((start.op, start.value, start.flags, start.reserved), (61, 0x102, 0, 0));
        assert_eq!(visor::poll(1, start.id, reply).id, 0);
        assert_eq!(visor::status(), format!("Playing as Raul. Return to lead for {lead}. Do not save."));
        assert_eq!(items(&s.menu.spawn, PLAYER)[row + 1].value, format!("Back to {lead}"));
        assert_eq!(visor::poll(1, 0, 0).id, 0);
        visor::publish_scene(1, 0, 0);
        visor::publish_life(1., 2., 3., 1);
        assert_eq!(visor::status(), format!("Guest trial ended. Check that you can move as {lead}."));
        assert_eq!(items(&s.menu.spawn, PLAYER)[row + 1].value, "No active trial");
        assert_eq!(fs::read_to_string(&config).unwrap(), settings);
    }
    fs::remove_file(config).unwrap();
    fs::remove_file(plugin).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn storm_warning_fits_before_confirmation_on_every_input_device() {
    use prompts::Device;
    for (device, start, cancel) in [
        (Device::Keyboard, "Enter", "Esc"),
        (Device::Xbox, "A", "B"),
        (Device::PlayStation, "Cross", "Circle"),
    ] {
        let help = device.help(STORM_WARNING);
        assert!(help.contains("Lightning flashes") && help.contains("session only"));
        assert!(help.contains("Automatic") && help.contains("reset"));
        assert!(help.contains(&format!("Press {start} to start or {cancel} to cancel")));
        assert!(wrap(&help, usize::from(COLUMNS - 2)).len() <= 3);
    }
}

#[test]
fn night_cases_reveal_one_lead_without_marking_it_and_fit_the_panel() {
    let mut book = night::Book::default();
    assert_eq!(book.index().len(), 4);
    for (case, row) in book.index().iter().enumerate() {
        assert!(matches!(row.action, Action::Case(i) if i == case));
        assert!(row.name.len() <= 31 && row.value.len() <= 25);
        assert!(wrap(row.help, 74).len() <= 3);
        assert_eq!(night::hour(case), [22, 1, 2, 10][case]);
        let total = [6, 3, 3, 2][case];
        for i in 0..total {
            let before = book.page(case);
            // Previously read clues, one spoiler cover, hour, scene and travel.
            assert_eq!(before.len(), i + 4);
            assert_eq!(book.tag(case, i), "reveal");
            assert!(matches!(before[i].action, Action::Clue(id) if id == case));
            if case == 0 && i == 0 {
                assert!(!before.iter().any(|r| r.name.contains("Cemetery") || r.help.contains("candle")));
            }
            book.select(case, i);
            let after = book.page(case);
            assert_eq!(book.resume(case), i);
            assert_eq!(book.tag(case, i), "mark");
            assert_eq!(after[i].value, "Still looking");
            assert!(after.len() <= VISIBLE);
            assert!(matches!(after[after.len()-3].action, Action::Option(20, opts) if opts == HOURS));
            assert!(matches!(after[after.len()-2].action, Action::Option(night::MOOD, opts) if opts.len() == 5));
            assert!(matches!(after.last().unwrap().action, Action::Teleport));
            for item in before.iter().chain(after.iter()) {
                assert!(item.name.len() <= 31 && item.value.len() <= 25);
                assert!(wrap(item.help, 74).len() <= 3);
            }
        }
        assert_eq!(book.page(case).len(), total + 3);
        for i in (0..total).rev() {
            book.select(case, i);
            assert_eq!(book.tag(case, i), "unmark");
            assert_eq!(book.page(case)[i].value, "I saw it");
        }
        assert!(book.status(case).contains(&format!("{total} of {total} marked")));
        book.select(case, 0);
        assert_eq!(book.page(case)[0].value, "Still looking");
        assert_eq!(book.page(case)[1].value, "I saw it");
        assert_eq!(book.page(case).len(), total + 4);
        assert!(matches!(book.page(case)[total + 2].action, Action::Teleport));
    }
    assert_eq!(book.page(0)[4].name, "Pet Cemetery");
    assert_eq!(book.page(0)[5].name, "One last light");
    assert_eq!(night::Book::default().page(0).len(), 4);
}

#[test]
fn endings_require_observation_and_reopen_without_losing_clues() {
    let mut book = night::Book::default();
    for (case, total) in [6, 3, 3, 2].into_iter().enumerate() {
        for row in 0..total {
            book.select(case, row);
            book.file(case, 1);
            assert_eq!(book.answer(case), 0);
            assert!(!book.page(case).iter().any(|r| matches!(r.action, Action::Option(night::THEORY, _))));
        }
        book.select(case, 0);
        let page = book.page(case);
        assert_eq!(page.len(), total + 4);
        assert!(page.len() <= VISIBLE);
        assert!(matches!(page[total + 2].action, Action::Teleport));
        let row = &page[total + 3];
        assert_eq!(row.name, if case == 3 { "Your reflection" } else { "Your theory" });
        let Action::Option(night::THEORY, choices) = row.action else { panic!("missing choice") };
        assert_eq!(choices.len(), 4);
        assert!(wrap(row.help, 74).len() <= 3);
        for (pick, answer) in choices.iter().enumerate().skip(1) {
            assert!(answer.len() <= 21);
            assert!(wrap(night::reflection(case, pick), 74).len() <= 3);
            book.file(case, pick);
            assert_eq!(book.resume(case), total + 3);
            assert_eq!(book.page(case)[total + 3].value, *answer);
            assert_eq!(book.index()[case].help, night::reflection(case, pick));
            assert!(book.index()[case].value.len() <= 25);
        }
        book.file(case, 0);
        assert_eq!(book.resume(case), 0);
        assert_eq!(book.page(case)[0].value, "I saw it");
        book.file(case, 2);
        book.select(case, 0);
        assert_eq!(book.answer(case), 0);
        assert_eq!(book.page(case).len(), total + 3);
        assert_eq!(book.page(case)[0].value, "Still looking");
    }
}

#[test]
fn fan_e_drive_is_optional_and_limited_to_the_standing_scooter() {
    let bike = MODELS.iter().find(|m| m.code == "eboost").unwrap();
    assert_eq!((bike.name, bike.group), ("FAN-E", "Bicycles & scooters"));
    assert_eq!(bike.key, 0x8EA8_FC10_3C51_3F9A);
    let source = include_str!("../../../../../../plugins/vice-visor/scooter.hpp");
    assert!(source.contains(&format!("0x{:016X}ull", bike.key)));
    let live = items(&Browser::default(), RIDE);
    let cvt = live.iter().position(|r| r.name == "Bike CVT").unwrap();
    assert_eq!(live[cvt + 1].name, "FAN-E scooter / 72V");
    assert_eq!(garage::FIELDS[5].2.len(), 7);
    for help in [FAN_HELP, FAN_ON, FAN_OFF] {
        assert!(wrap(help, 74).len() <= 3);
    }
}

#[test]
fn rocket_flight_points_to_the_seated_scooter_and_stays_out_of_saved_tunes() {
    let seated = MODELS.iter().find(|m| m.code == "mobilityscooter").unwrap();
    assert_eq!((seated.name, seated.key), ("Boomazoom scooter", 0x3CBD_42C5_0F14_6E14));
    let rows = items(&Browser::default(), RIDE);
    let rocket = &rows[1];
    assert_eq!(rocket.name, "Arm jets");
    assert!(matches!(rocket.action, Action::Option(ROCKET, _)));
    assert!(rocket.help.contains("Aisle 5 / NOS"));
    assert!(ROCKET_ON.contains("climb") && ROCKET_ON.contains("dive"));
    assert!(ROCKET_ON.contains("handbrake") && ROCKET_ON.contains("afterburner"));
    assert!(matches!(rows[2].name, "NOS Burst" | "Add NOS"));
    assert_eq!(rows[3].name, "Road rockets");
    assert_eq!(rows[3].value, "Off / Choose grip");
    assert!(matches!(rows[3].action, Action::Option(ROAD_ROCKETS, _)));
    assert!(rows[3].help.contains("Street") && rows[3].help.contains("Grip"));
    assert_eq!(garage::FIELDS[5].2.len(), 7);
    for help in [ROCKET_HELP, ROCKET_ON, ROCKET_OFF, ROAD_HELP, ROAD_STREET, ROAD_GRIP, ROAD_OFF, CUT_FLIGHT, CUT_ROAD] {
        assert!(wrap(help, 74).len() <= 3);
    }
}

#[test]
fn bike_cvt_covers_the_motorcycle_shelf_and_stays_out_of_saved_tunes() {
    let source = include_str!("../../../../../../plugins/vice-visor/bike_cvt.hpp");
    let (_, models) = source.split_once("constexpr uint64_t models[] = {").unwrap();
    let (models, _) = models.split_once("};").unwrap();
    let keys: Vec<_> = models.lines().filter_map(|line| {
        let key = line.trim().strip_prefix("0x")?.split_once("ull")?.0;
        Some(u64::from_str_radix(key, 16).unwrap())
    }).collect();
    let motorcycles: Vec<_> = MODELS.iter()
        .filter(|m| m.kind == 1 && m.group == "Motorcycles")
        .map(|m| m.key).collect();
    assert_eq!(keys, motorcycles);
    assert_eq!(garage::FIELDS[5].2.len(), 7);
    for help in [CVT_HELP, CVT_ON, CVT_LONG, CVT_OFF, CVT_RESTORE] {
        assert!(wrap(help, 74).len() <= 3);
    }
}

#[test]
fn live_power_stack_help_matches_the_actual_request() {
    for (base, label) in [(0, "1x"), (10, "10x"), (105, "Smooth"), (205, "Burst")] {
        assert_eq!(stacked_power_label(base), format!("{label} + CVT"));
    }
    for (op, count) in [(13, 7), (22, 5)] {
        for index in 0..count {
            let idle = live_power_help(op, index, false);
            let active = live_power_help(op, index, true);
            assert_eq!(active.starts_with("CVT stays on."), op == 13 || matches!(index, 0 | 4));
            assert!(active.ends_with(&idle));
            assert!(wrap(&active, 74).len() <= 3);
        }
    }
}

#[test]
fn special_vehicle_reviews_keep_defaults_and_never_enter_unseated_models() {
    let mut b = Browser { placement: [0, 0, 1], ..Default::default() };
    let car = |code: &str| *MODELS.iter().find(|m| m.code == code).unwrap();
    let heli = car("polmav");
    assert_eq!(b.spot(heli), [0, 2, 1]);
    assert!(b.vehicle_help(heli).contains("12 m / Enter vehicle"));
    b.parking = Some(b.spot(heli));
    b.aim(LEFT);
    b.aim(DOWN);
    assert_eq!(b.flags(heli), 21);
    b.cancel();
    assert_eq!(b.flags(car("sanchez")), 16);
    assert_eq!(b.placement, [0, 0, 1]);
    assert_eq!(MODELS.iter().filter(|m| m.placement_only()).count(), 41);
    for code in ["bus2_frag", "inflatabletowring", "freight", "trailermotorbike", "graintrailer"] {
        let model = car(code);
        assert_eq!(b.flags(model) & 16, 0, "{code}");
        assert!(b.vehicle_help(model).contains("Stay on foot"));
        assert!(model.site_tip().is_some());
    }
    for m in MODELS.iter().filter(|m| m.kind == 1) {
        assert!(wrap(&b.vehicle_help(*m), 74).len() <= 3, "{}", m.name);
    }
}

#[test]
fn parking_controls_move_one_ride_and_never_edit_the_default() {
    let mut b = Browser { placement: [0, 1, 1], ..Default::default() };
    let car = MODELS[0];
    assert_eq!(car.kind, 1);
    b.aim(LEFT);
    b.aim(UP);
    b.aim(UP);
    assert_eq!(b.flags(car), 25);
    assert!(b.vehicle_help(car).contains("Left / 12 m / Enter vehicle"));
    b.aim(RIGHT);
    b.aim(RIGHT);
    for _ in 0..3 { b.aim(DOWN); }
    assert_eq!(b.flags(car), 18);
    b.cancel();
    assert_eq!(b.flags(car), 20);
    assert_eq!(b.placement, [0, 1, 1]);
}

#[test]
fn inventory_choices_match_the_story_plugin_in_order() {
    let source = include_str!("../../../../../../plugins/vice-visor/loadouts.hpp");
    let (_, table) = source.split_once("player_sets[][3] = {").unwrap();
    let (table, _) = table.split_once("};").unwrap();
    let sets: Vec<_> = table.lines().filter_map(|row| row.split_once("// ")).collect();
    assert_eq!(sets.len(), SET_NAMES.len());
    let mut keys = std::collections::HashSet::new();
    for (i, (ids, label)) in sets.iter().enumerate() {
        assert_eq!(*label, format!("{} | {}", SET_NAMES[i], SET_CONTENTS[i]));
        assert!(wrap(&set_preview(i), 74).len() <= 3);
        let items: Vec<_> = ids.trim().strip_prefix('{').unwrap().strip_suffix("},").unwrap().split(", ").collect();
        assert_eq!(items.len(), 3);
        for item in items {
            let id = u32::from_str_radix(item.strip_prefix("0x").unwrap(), 16).unwrap();
            assert!(id != 0 && keys.insert(id));
        }
    }
}

#[test]
fn shuffle_only_uses_distinct_civilian_presets_from_this_group() {
    assert_eq!(shuffled(0, None), None);
    assert_eq!(shuffled(1, Some(0)), Some(0));
    assert!(shuffle_civilian(Shelf::Models(4, "Wild cats"), None).is_none());
    for &m in MODELS.iter().filter(|m| m.kind == 2) {
        let other = shuffle_civilian(Shelf::Models(2, m.group), Some(m)).unwrap();
        assert_eq!((other.kind, other.group), (2, m.group));
        assert_ne!(other.key, m.key);
    }
    for current in 0..lead::LOOKS.len() {
        let other = shuffled(lead::LOOKS.len(), Some(current)).unwrap();
        assert!(other < lead::LOOKS.len() && other != current);
    }
}

#[test]
fn retired_storm_pins_resolve_to_available_animals() {
    for (old, label) in [
        ("crm_cat_domestic_m_00", "American shorthair"),
        ("crm_dog_dachshund_m_00", "Maltese"),
        ("crm_goat_alpine_m_00", "Alpine goat"),
    ] {
        let new = favorite_code(old);
        assert_ne!(new, old);
        assert!(MODELS.iter().any(|m| m.code == new && m.name == label && m.kind == 4));
    }
}

#[test]
fn polar_bear_pins_resolve_without_rewriting_legacy_favorites() {
    let root = std::env::temp_dir().join(format!("visor-polar-favorites-{}", std::process::id()));
    let ini = root.join("settings.ini");
    let dir = root.join("ram-assist");
    let file = dir.join("spawn-favorites.txt");
    fs::create_dir(&root).unwrap();
    fs::create_dir(&dir).unwrap();

    let legacy = "crm_bear_polar_m_00\r\nunknown_future_model\r\n";
    fs::write(&file, legacy).unwrap();
    let mut browser = Browser::load(&ini);
    assert_eq!(fs::read_to_string(&file).unwrap(), legacy);
    assert_eq!(browser.saved.len(), 1);
    let bear = browser.saved[0];
    assert_eq!((bear.kind, bear.name), (4, "Polar bear"));
    assert_eq!((bear.code, bear.key), ("crm_bear_polar_f_00", 0x2FFE_1F58_C74E_6F91));
    assert_eq!(MODELS.iter().filter(|m| m.kind == 4).count(), 32);
    assert_eq!(MODELS.iter().filter(|m| m.name == "Polar bear").count(), 1);

    let car = *MODELS.iter().find(|m| m.code == "banshee").unwrap();
    browser.toggle(&ini, car);
    let mixed = format!("{legacy}banshee\r\n");
    assert_eq!(fs::read_to_string(&file).unwrap(), mixed);
    // A second writer has added the current spelling. A stale toggle must
    // leave both records untouched until the favorites are reloaded.
    let both = format!("{mixed}crm_bear_polar_f_00\r\n");
    fs::write(&file, &both).unwrap();
    browser.toggle(&ini, bear);
    assert_eq!(fs::read_to_string(&file).unwrap(), both);
    let mut browser = Browser::load(&ini);
    assert_eq!(browser.saved, [bear, car]);
    browser.toggle(&ini, bear);
    assert_eq!(fs::read_to_string(&file).unwrap(), "unknown_future_model\r\nbanshee\r\n");
    browser.toggle(&ini, bear);
    assert_eq!(fs::read_to_string(&file).unwrap(), "unknown_future_model\r\nbanshee\r\ncrm_bear_polar_f_00\r\n");
    assert_eq!(Browser::load(&ini).saved, [car, bear]);

    fs::remove_file(file).unwrap();
    fs::remove_dir(dir).unwrap();
    fs::remove_dir(root).unwrap();
}

// Use the offline child process's isolated Mandy file and a separate menu
// so the caller's selection and undo history are unaffected.
fn check_photo_lookup(swap: &Path, original: &str) {
    let mut s = super::super::tests::menu_with_options();
    let find = |s: &mut State, query: &[u8]| {
        for &vk in [0xbf].iter().chain(query) {
            assert!(poll_devices(s, 0, 0, false, true, &[vk], [0; BACK_PADS]));
            poll_devices(s, 0, 0, false, false, &[], [0; BACK_PADS]);
        }
    };
    let pad = |s: &mut State, button| {
        assert!(poll_devices(s, 0, button, true, true, &[], [0; BACK_PADS]));
        poll_devices(s, 0, 0, true, false, &[], [0; BACK_PADS]);
    };
    find(&mut s, b"MANDY 02");
    // The held Locate button must not become a second confirmation.
    assert!(poll_devices(&mut s, 0, CONFIRM, true, true, &[], [0; BACK_PADS]));
    pad(&mut s, CONFIRM);
    assert!(s.menu.finder.is_none() && s.menu.page == PLAYER);
    assert_eq!(s.menu.spawn.player_review, Some(MANDY_OUTFIT));
    assert_eq!(s.menu.spawn.choice, Some(1));
    assert_eq!(s.menu.cursor[PLAYER], wardrobe_index(&s.menu.spawn));
    pad(&mut s, CONFIRM | RIGHT);
    assert_eq!(s.menu.spawn.choice, Some(1));
    assert_eq!(fs::read_to_string(swap).unwrap(), original);
    pad(&mut s, BACK);
    assert!(s.menu.spawn.lead_edit.is_none() && s.menu.spawn.lead_undo.is_none());
    assert_eq!(fs::read_to_string(swap).unwrap(), original);

    find(&mut s, b"MANDY LEOPARD BIKINI");
    pad(&mut s, CONFIRM);
    assert_eq!(s.menu.spawn.choice, Some(1));
    assert_eq!(fs::read_to_string(swap).unwrap(), original);
    pad(&mut s, CONFIRM);
    assert_eq!(fs::read_to_string(swap).unwrap(), original.replace("look = 2", "look = 1"));
    assert!(s.menu.spawn.lead_undo.is_some());

    // The launcher can disable Mandy between typing a name and locating it.
    find(&mut s, b"MANDY 09");
    let disabled = original.replace("mod = on", "mod = off");
    fs::write(swap, &disabled).unwrap();
    pad(&mut s, CONFIRM);
    assert!(!s.menu.spawn.busy() && s.menu.spawn.lead_edit.is_none());
    assert_eq!(s.menu.note.as_deref(), Some(LEAD_CHANGED));
    assert_eq!(fs::read_to_string(swap).unwrap(), disabled);
    fs::write(swap, original).unwrap();
}

// Called only by the menu test's child process with an isolated LARP_MODS_DIR.
fn check_life_fitting(swap: &Path) {
    assert!(Fitting::open().is_err()); // Previous step disabled Mandy.
    let initial = "mod = on\r\nlucia = mandy\r\nlucia_clothes = off\r\n\
                   look = 6\r\nlucia_look = 6 ; keep\r\nlucia_was_swapped = yes\r\n";
    fs::write(swap, initial).unwrap();
    let mut fitting = Fitting::open().unwrap();
    let original = fitting.selected();
    assert_eq!(original, 6);
    assert!(fitting.wear(OUTFITS.len()).is_err());
    assert_eq!(fitting.selected(), original);
    assert_eq!(fs::read_to_string(swap).unwrap(), initial);

    // The guest guard must protect direct INI writes as well as the plugin
    // mailbox, including an already-open fitting and a previously reviewed undo.
    let mut file = lead_file().unwrap();
    let undo = lead::Undo::capture(initial.replace("look = 6", "look = 1"), file.clone(), 1).unwrap();
    assert_eq!(visor::poll(1, 0, 0).id, 0);
    visor::submit(visor::CAST_PREVIEW, 1, 0, "Trial").unwrap();
    assert!(change_lead(&mut file, 0, 0).unwrap_err().contains("Return to lead"));
    let start = visor::poll(1, 0, 0);
    assert_eq!(start.op, visor::CAST_PREVIEW);
    assert_eq!(visor::poll(1, start.id, 1).id, 0);
    assert!(Fitting::open().is_err());
    assert!(fitting.wear(1).unwrap_err().contains("Return to lead"));
    assert!(undo.restore(Some(&file)).unwrap_err().contains("Return to lead"));
    assert_eq!(fitting.selected(), original);
    assert_eq!(fs::read_to_string(swap).unwrap(), initial);
    visor::submit(visor::CAST_PREVIEW, 0, 0, "Return").unwrap();
    let back = visor::poll(1, 0, 0);
    assert_eq!((back.op, back.value), (visor::CAST_PREVIEW, 0));
    assert_eq!(visor::poll(1, back.id, 1).id, 0);

    for index in [1, 8, 0, original] {
        fitting.wear(index).unwrap();
        assert_eq!(fitting.selected(), index);
        assert_eq!(
            fs::read_to_string(swap).unwrap(),
            initial.replace("look = 6", &format!("look = {index}"))
        );
    }

    // Even an unrelated change invalidates a try-on or undo.
    fitting.wear(2).unwrap();
    let external = format!("{}; launcher edit\r\n", fs::read_to_string(swap).unwrap());
    fs::write(swap, &external).unwrap();
    assert_eq!(fitting.wear(original), Err(LEAD_CHANGED));
    assert_eq!(fitting.selected(), 2);
    assert_eq!(fs::read_to_string(swap).unwrap(), external);
    let mut reopened = Fitting::open().unwrap();
    reopened.wear(original).unwrap();
    assert_eq!(fs::read_to_string(swap).unwrap(), format!("{initial}; launcher edit\r\n"));
}

#[test]
fn offline_menu_to_plugin_and_back() {
    const CHILD: &str = "LARP_TEST_VICE_VISOR_MENU";
    let parent = std::env::var(CHILD).ok().map(|id| id.parse::<u32>().unwrap());
    let id = parent.unwrap_or_else(std::process::id);
    let root = std::env::temp_dir().join(format!("visor-menu-{id}"));
    if parent.is_none() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                std::thread::current().name().unwrap(),
                "--nocapture",
            ])
            .env(CHILD, id.to_string())
            .env("LARP_MODS_DIR", &root)
            .env_remove("LARP_NO_MODS")
            .env_remove("VICE_VISOR_CAST_PREVIEW")
            .output()
            .unwrap();
        assert!(
            output.status.success()
                && String::from_utf8_lossy(&output.stdout).contains("1 passed;"),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        return;
    }
    fs::create_dir(&root).unwrap();
    let ini = root.join("settings.ini");
    fs::write(&ini, "[picture]\n; unchanged\n").unwrap();
    load(ini.clone());
    let favorite = root.join("ram-assist").join("spawn-favorites.txt");
    let press = |a| {
        assert!(input(a, true));
        input(0, false);
    };
    let keys = |seq: &[u32]| {
        for &a in seq {
            press(a);
        }
    };
    let poll = || visor::poll(1, 0, 0);
    let ack = |r: visor::Request, expected| {
        assert_eq!(r.op, expected);
        assert_ne!(r.id, 0);
        assert_eq!(poll().id, 0);
        assert_eq!(visor::poll(1, r.id, 1).id, 0);
    };
    let page = || state().as_ref().unwrap().menu.page;
    press(TOGGLE);
    keys(&[CONFIRM, CONFIRM, CONFIRM]);
    press(CONFIRM); // No plugin. Nothing queued.
    assert_eq!(poll().id, 0);
    #[cfg(debug_assertions)]
    if std::env::var_os("VICE_VISOR_PREVIEW").is_some() {
        keys(&[BACK, BACK]);
        preview("f10");
        keys(&[CONFIRM, CONFIRM, CONFIRM]);
        preview("f10-review");
        press(BACK);
        poll();
    }
    keys(&[PIN, CONFIRM, BACK]);
    assert_eq!(fs::read_to_string(&favorite).unwrap(), "banshee\n");
    assert_eq!(poll().id, 0);
    assert_eq!(visor::recent_models(), [(0, 0); 10]);
    keys(&[CONFIRM, TOGGLE, TOGGLE, CONFIRM]); // Close disarms a spawn.
    assert_eq!(poll().id, 0);
    for _ in 0..10 {
        assert!(input(CONFIRM, true));
    }
    input(0, false);
    let r = poll();
    assert_eq!((r.value, r.flags), (MODELS[0].key, 0));
    assert_eq!(visor::recent_models(), [(0, 0); 10]);
    ack(r, 1);
    assert_eq!(visor::status(), "Spawned Banshee");
    assert_eq!(visor::recent_models()[0], (1, r.value));
    // Back out to Spawn, then open Find on the pad. Left from All reaches
    // Recent. Locate only highlights the original catalog row.
    keys(&[BACK, BACK]);
    assert!(input_devices(0, SPAWN_KEY, false, true, &[]));
    input(0, false);
    keys(&[LEFT, CONFIRM]);
    {
        let guard = state();
        let m = &guard.as_ref().unwrap().menu;
        assert!(m.finder.is_none() && !m.spawn.busy());
        assert!(m.spawn.shelf == Shelf::Models(1, MODELS[0].group));
        assert_eq!(m.cursor[SPAWN], 0);
    }
    assert_eq!(poll().id, 0);
    keys(&[DOWN, CONFIRM, BACK, UP]); // Cancel a different model.
    assert_eq!(visor::recent_models()[0], (1, r.value));
    keys(&[BACK, BACK, DOWN, CONFIRM, CONFIRM, CONFIRM, CONFIRM]);
    let civilian = poll();
    ack(civilian, 2);
    keys(&[BACK, BACK, DOWN, CONFIRM, CONFIRM, CONFIRM, CONFIRM]);
    let prop = poll();
    ack(prop, 3);
    assert_eq!(&visor::recent_models()[..4], &[(3, prop.value), (2, civilian.value), (1, r.value), (0, 0)]);
    keys(&[
        BACK, BACK, DOWN, DOWN, DOWN, DOWN, DOWN, CONFIRM, RIGHT, CONFIRM, DOWN, CONFIRM, RIGHT, CONFIRM,
        DOWN, CONFIRM, RIGHT, CONFIRM, UP, UP, UP, CONFIRM, CONFIRM, CONFIRM,
    ]);
    let r = poll();
    assert_eq!(r.flags, 21);
    ack(r, 1);
    keys(&[RIGHT, RIGHT, CONFIRM]);
    assert_eq!(page(), RIDE);
    let scan = poll();
    press(PIN); // A pending scan has no target, including the last spawned vehicle.
    assert_eq!(fs::read_to_string(&favorite).unwrap(), "banshee\n");
    let elegy = 0xD3A1_9CEC_E719_C563;
    assert!(visor::inspect(scan.id, elegy, 7, 0, 0));
    assert!(visor::inspect(scan.id, elegy, 7, 0xCF23_7743, 0x587B_20F4));
    ack(scan, 23);
    // A press arriving with a reply cannot pin a model the player hasn't seen.
    assert!(input(PIN, true));
    assert!(input(PIN, true));
    input(0, false);
    assert_eq!(fs::read_to_string(&favorite).unwrap(), "banshee\n");
    {
        let lock = state();
        let sheet = lock.as_ref().unwrap().menu.spawn.inspection.as_ref().unwrap();
        assert_eq!(sheet.model.unwrap().code, "elegy");
        assert!(sheet.nitrous && sheet.tune == 7 && sheet.count == 1);
    }
    #[cfg(debug_assertions)]
    preview("vehicle-inspect");
    // Save only the inspected stock model, once per press, without a spawn
    // request or an automatic repeat while the key is held.
    assert!(input(PIN, true));
    assert!(input(PIN, true));
    input(0, false);
    assert_eq!(poll().id, 0);
    assert_eq!(fs::read_to_string(&favorite).unwrap(), "banshee\nelegy\n");
    assert_eq!(Browser::load(&ini).saved[1].key, elegy);
    {
        let lock = state();
        let s = lock.as_ref().unwrap();
        assert!(super::keys(&s.menu.spawn, RIDE).contains("F unpin model"));
        assert!(pad_keys(s).contains("Y Unpin model"));
    }
    // The same action from the controller unpins the inspected model,
    // without switching pages or entering the usual settings favorites.
    assert!(input_devices(0, PIN, true, true, &[]));
    assert!(input_devices(0, PIN, true, true, &[]));
    input_devices(0, 0, true, false, &[]);
    assert_eq!(page(), RIDE);
    assert!(state().as_ref().unwrap().menu.spawn.inspection.is_some());
    assert_eq!(poll().id, 0);
    assert_eq!(fs::read_to_string(&favorite).unwrap(), "banshee\n");
    keys(&[DOWN, BACK]);
    assert_eq!(page(), RIDE);
    assert!(state().as_ref().unwrap().menu.spawn.inspection.is_none());
    let ride_rows = items(&Browser::default(), RIDE);
    let acceleration = ride_rows.iter().position(|r| r.name == "Acceleration").unwrap();
    keys(&vec![DOWN; acceleration]);
    keys(&[CONFIRM, LEFT, CONFIRM]); // wrap from 1x to 10x
    let high = poll();
    assert_eq!(high.value, 6);
    ack(high, 13);
    keys(&[DOWN, CONFIRM, CONFIRM]); // double-tap tune
    let burst = poll();
    assert_eq!(burst.value, 4);
    ack(burst, 13);
    keys(&[CONFIRM, RIGHT, CONFIRM]); // actual part
    let kit = poll();
    assert_eq!(kit.value, 0);
    ack(kit, 22);
    keys(&[DOWN, CONFIRM, BACK]); // cancel with no power change
    assert_eq!(poll().id, 0);
    press(CONFIRM);
    #[cfg(debug_assertions)]
    preview("vehicle-bike-cvt");
    press(CONFIRM);
    let cvt = poll();
    assert_eq!((cvt.value, cvt.flags, cvt.reserved), (7, 0, 0));
    ack(cvt, 13);
    assert!(visor::status().contains("Bike CVT armed"));
    keys(&[CONFIRM, LEFT, CONFIRM]); // wrap to Off / keep tune
    let restore = poll();
    assert_eq!((restore.value, restore.flags, restore.reserved), (0x100, 0, 0));
    ack(restore, 13);
    assert!(visor::status().contains("Current power tune kept"));
    keys(&[CONFIRM, RIGHT, CONFIRM]);
    let extended = poll();
    assert_eq!(extended.value, 0x102);
    ack(extended, 13);
    assert!(visor::status().contains("150 mph"));
    keys(&[CONFIRM, RIGHT, RIGHT, CONFIRM]);
    let reset = poll();
    assert_eq!(reset.value, 0x101);
    ack(reset, 13);
    keys(&[DOWN, CONFIRM, BACK]);
    assert_eq!(poll().id, 0);
    keys(&[CONFIRM, CONFIRM]);
    let on = poll();
    assert_eq!((on.value, on.flags, on.reserved), (0x103, 0, 0));
    ack(on, 13);
    assert!(visor::status().contains("72V armed"));
    keys(&[CONFIRM, RIGHT, CONFIRM]);
    let off = poll();
    assert_eq!(off.value, 0x104);
    ack(off, 13);
    assert!(visor::status().contains("Previous tune restored"));
    // Navigate from FAN-E to the shortcuts next to Inspect. A missing driver
    // must never defer a tune until the next seat. Existing Burst is read-only.
    let fan = ride_rows.iter().position(|row| row.name == "FAN-E scooter / 72V").unwrap();
    keys(&vec![UP; fan - 2]);
    overlay::perf::publish_drive(0., 0);
    press(CONFIRM);
    assert_eq!(poll().id, 0);
    keys(&[UP, CONFIRM, DOWN]); // No driver, no deferred jet request.
    assert_eq!(poll().id, 0);
    overlay::perf::publish_drive(0., 1);
    #[cfg(debug_assertions)]
    { keys(&[UP, DOWN]); preview("vehicle-add-nos"); }
    overlay::perf::publish_drive(0., 1);
    press(CONFIRM);
    let boost = poll();
    assert_eq!((boost.value, boost.flags, boost.reserved), (4, 0, 0));
    ack(boost, 13);
    for power in [201, 204, 210, 211 | (205 << 16), 214, 215] {
        overlay::perf::publish_drive(0., power);
        press(CONFIRM);
        assert_eq!(poll().id, 0);
    }
    overlay::perf::publish_drive(0., 201);
    press(UP);
    #[cfg(debug_assertions)]
    preview("vehicle-arm-jets");
    overlay::perf::publish_drive(0., 201);
    press(CONFIRM);
    let arm = poll();
    assert_eq!((arm.value, arm.flags, arm.reserved), (0x105, 0, 0));
    ack(arm, 13);
    assert!(visor::status().contains("Jets armed"));
    assert!(overlay::perf::rocket_flight_status().is_none());
    for (power, text) in [(216, "On / Ready"), (217, "On / Thrust"), (218, "On / Glide")] {
        overlay::perf::publish_drive(11.0, power);
        assert_eq!(overlay::perf::rocket_flight_status(), Some(text));
        assert!(!overlay::perf::fan_e_enabled() && !overlay::perf::bike_cvt_enabled());
        #[cfg(debug_assertions)]
        if power == 217 {
            input(0, false);
            preview("vehicle-rocket-flight");
        }
    }
    keys(&[DOWN, CONFIRM, UP]); // NOS must not cut jets.
    assert_eq!(poll().id, 0);
    overlay::perf::publish_drive(11., 218);
    keys(&[DOWN, DOWN, CONFIRM, UP, UP]); // Road thrust cannot take over in flight.
    assert_eq!(poll().id, 0);
    for (name, selection) in [("Acceleration", 0), ("NOS options", 0), ("NOS options", LEFT), ("Bike CVT", 0)] {
        overlay::perf::publish_drive(11., 218);
        let distance = ride_rows.iter().position(|r| r.name == name).unwrap() - 1;
        keys(&vec![DOWN; distance]);
        press(CONFIRM);
        if selection != 0 { press(selection); }
        press(CONFIRM);
        assert_eq!(poll().id, 0, "{name} must not cut jets");
        keys(&vec![UP; distance]);
    }
    overlay::perf::publish_drive(11., 218);
    keys(&[CONFIRM, BACK]); // Cancel the cut.
    assert_eq!(poll().id, 0);
    press(CONFIRM);
    overlay::perf::publish_drive(0., 0);
    press(CONFIRM); // Lost the seat while confirming.
    assert_eq!(poll().id, 0);
    overlay::perf::publish_drive(0., 216);
    keys(&[CONFIRM, CONFIRM]); // Active telemetry defaults to Off, no arrows.
    let cut = poll();
    assert_eq!((cut.value, cut.flags, cut.reserved), (0x106, 0, 0));
    ack(cut, 13);
    assert!(visor::status().contains("Jets off"));
    overlay::perf::publish_drive(0.0, 0);
    assert!(overlay::perf::rocket_flight_status().is_none());
    keys(&[DOWN, DOWN, CONFIRM]); // Road rockets also require a live driver.
    assert_eq!(poll().id, 0);
    overlay::perf::publish_drive(0., 201);
    keys(&[CONFIRM, RIGHT, BACK]); // Looking at Grip must not change the tune.
    assert_eq!(poll().id, 0);
    keys(&[CONFIRM, RIGHT]);
    overlay::perf::publish_drive(0., 0);
    press(CONFIRM); // Lost the driver's seat before confirming.
    assert_eq!(poll().id, 0);
    overlay::perf::publish_drive(0., 201);
    press(CONFIRM);
    #[cfg(debug_assertions)]
    preview("vehicle-road-rockets");
    overlay::perf::publish_drive(0., 201);
    press(CONFIRM);
    let street = poll();
    assert_eq!((street.value, street.flags, street.reserved), (0x107, 0, 0));
    ack(street, 13);
    assert!(overlay::perf::rocket_road_grip().is_none()); // Only live telemetry changes the picker.
    for power in 219..=223 {
        overlay::perf::publish_drive(12., power);
        let rows = items(&Browser::default(), RIDE);
        assert!(overlay::perf::rocket_flight_status().is_none());
        assert_eq!(overlay::perf::rocket_road_grip(), Some(power >= 222));
        assert!(matches!(rows[1].action, Action::Unavailable));
        assert!(matches!(rows[2].action, Action::Unavailable));
        assert_eq!(rows[3].value, if power >= 222 { "On / Grip" } else { "On / Street" });
    }
    overlay::perf::publish_drive(10., 220);
    keys(&[UP, CONFIRM, UP, CONFIRM, DOWN, DOWN]); // Block Add NOS and flight until explicitly cut.
    assert_eq!(poll().id, 0);
    for name in ["Acceleration", "NOS options", "Bike CVT", "FAN-E scooter / 72V"] {
        overlay::perf::publish_drive(10., 220);
        let distance = ride_rows.iter().position(|r| r.name == name).unwrap() - 3;
        keys(&vec![DOWN; distance]);
        keys(&[CONFIRM, CONFIRM]);
        assert_eq!(poll().id, 0, "{name} must not interrupt road thrust");
        keys(&vec![UP; distance]);
    }
    overlay::perf::publish_drive(10., 220);
    keys(&[CONFIRM, LEFT, CONFIRM]); // From Off choose Grip.
    let grip = poll();
    assert_eq!((grip.value, grip.flags, grip.reserved), (0x108, 0, 0));
    ack(grip, 13);
    overlay::perf::publish_drive(10., 223);
    keys(&[CONFIRM, LEFT, CONFIRM]); // Same tune cannot reset the throttle gate.
    assert_eq!(poll().id, 0);
    keys(&[CONFIRM, BACK]);
    assert_eq!(poll().id, 0);
    press(CONFIRM);
    overlay::perf::publish_drive(0., 201); // An old Off choice cannot touch a different tune.
    press(CONFIRM);
    assert_eq!(poll().id, 0);
    overlay::perf::publish_drive(0., 222);
    press(CONFIRM);
    overlay::perf::publish_drive(0., 217); // Road's shared Off command must never cut flight.
    press(CONFIRM);
    assert_eq!(poll().id, 0);
    overlay::perf::publish_drive(0., 222);
    keys(&[CONFIRM, CONFIRM]); // Explicit cut restores the pre-rocket tune.
    let off = poll();
    assert_eq!((off.value, off.flags, off.reserved), (0x106, 0, 0));
    ack(off, 13);
    overlay::perf::publish_drive(0., 0);
    keys(&[UP, UP]);
    let paint = ride_rows.iter().position(|r| r.name == "Primary paint").unwrap();
    keys(&vec![DOWN; paint - 1]);
    keys(&[CONFIRM, RIGHT, CONFIRM]);
    let r = poll();
    assert_eq!(r.value, 1);
    ack(r, 12);
    keys(&[RIGHT, CONFIRM, RIGHT, CONFIRM]);
    assert_eq!(page(), WORLD);
    ack(poll(), 21);
    // Left from Automatic previews Max. Browsing and cancel never start a storm.
    keys(&[CONFIRM, LEFT]);
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(7));
    assert_eq!(poll().id, 0);
    press(BACK);
    assert_eq!(poll().id, 0);
    keys(&[CONFIRM, LEFT, LEFT, RIGHT, CONFIRM]);
    let storm = poll();
    assert_eq!((storm.value, storm.flags), (7, 0));
    ack(storm, 21);
    // Reopening Weather defaults to Automatic so reset is one confirmation.
    keys(&[CONFIRM, CONFIRM]);
    let reset = poll();
    assert_eq!((reset.value, reset.flags), (0, 0));
    ack(reset, 21);
    keys(&[DOWN, DOWN, DOWN, DOWN, CONFIRM, RIGHT]);
    #[cfg(debug_assertions)]
    preview("director");
    press(CONFIRM);
    let hour = poll();
    assert_eq!((hour.op, hour.value), (20, 18));
    ack(visor::poll(1, hour.id, 1), 21);
    keys(&[DOWN, CONFIRM]);
    let previous = state().as_ref().unwrap().menu.spawn.choice.unwrap();
    keys(&[BACK, CONFIRM]);
    assert_ne!(state().as_ref().unwrap().menu.spawn.choice.unwrap(), previous);
    #[cfg(debug_assertions)]
    preview("wildcard");
    press(CONFIRM);
    let hour = poll();
    assert_eq!(hour.op, 20);
    let sky = visor::poll(1, hour.id, 1);
    assert_eq!(sky.op, 21);
    let car = visor::poll(1, sky.id, 1);
    assert_ne!(car.reserved, 0);
    assert_eq!(car.flags, 4);
    ack(car, 1);
    keys(&[DOWN, CONFIRM, LEFT, CONFIRM]);
    assert_eq!(poll().id, 0); // Not enough pinned props.
    press(CONFIRM);
    #[cfg(debug_assertions)]
    preview("world-build");
    press(CONFIRM);
    let l = poll();
    let f = visor::poll(1, l.id, 1);
    let r = visor::poll(1, f.id, 1);
    assert_eq!([l, f, r].map(|q| (q.op, q.flags)), [(3, 1), (3, 0), (3, 2)]);
    ack(r, 3);
    keys(&[DOWN, CONFIRM]); // World -> Teleport
    assert!(state().as_ref().unwrap().menu.spawn.world_root.is_some());
    #[cfg(debug_assertions)]
    preview("world-teleport");
    for (i, (result, message)) in (0..14).chain(16..34).chain(14..16).zip([
        (45, "map waypoint"), (46, "Return unlocks"), (50, "Spot marked"), (48, "landing"),
        (53, "Next marker"), (54, "Every marker"), (55, "Auto jump off"),
        (56, "Stop added"), (1, "reached"), (57, "Stops cleared"),
        (50, "Run-up saved"), (1, "Run-up reached"),
        (1, "Return"), (1, "Return"),
        (50, "Home pin saved"), (1, "Home pin reached"),
        (50, "Meetup pin saved"), (1, "Meetup pin reached"),
        (50, "Stunt pin saved"), (1, "Stunt pin reached"),
        (1, "Trip undone"),
        (1, "Near Waterfront"), (1, "Near Rivo Bridge east"), (1, "Near Rivo Bridge west"),
        (1, "Near Vice City Heights"), (1, "Near Grand Majestic"), (1, "Near Eden Grove"),
        (1, "Near Sunlite"), (1, "Near Big Day"), (1, "Near Easy Inn"),
        (1, "Near Plaza Island"), (1, "Near X Hotel"),
        (1, "objective"), (90, "Next objective"),
    ]) {
        if i != 0 { press(DOWN); }
        if i == 4 {
            press(CONFIRM);
            assert_eq!(poll().id, 0);
            assert!(state().as_ref().unwrap().menu.spawn.choice.is_none());
            keys(&[STUDIO_KEY, RIGHT, DOWN, CONFIRM, PIN]);
            assert!(state().as_ref().unwrap().menu.spawn.places.as_ref().unwrap().in_city());
            keys(&[RIGHT, UP, CONFIRM, PIN]);
            assert!(!state().as_ref().unwrap().menu.spawn.places.as_ref().unwrap().in_city());
            press(BACK);
            {
                let mut guard = state();
                let s = guard.as_mut().unwrap();
                assert!(!locate_landmark(s, "invalid"));
                assert!(s.menu.spawn.places.is_none());
                assert!(locate_landmark(s, "L1199"));
                assert!(s.menu.spawn.places.as_ref().unwrap().in_city());
            }
            assert!(input_devices(0, STUDIO_KEY, true, true, &[]));
            assert!(input_devices(0, 0, true, false, &[]));
            assert_eq!(state().as_ref().unwrap().menu.street.tracking(), Some("Big Day Motel"));
            keys(&[PIN, DOWN, STUDIO_KEY]);
            assert_eq!(state().as_ref().unwrap().menu.street.tracking(), None);
            keys(&[CONFIRM, BACK]);
            assert_eq!(poll().id, 0);
            assert_eq!(state().as_ref().unwrap().menu.cursor[WORLD], 4);
            press(DOWN);
        }
        keys(&[CONFIRM, BACK]); // Cancel review without submitting.
        assert_eq!(poll().id, 0);
        if (23..=33).contains(&i) {
            keys(&[CONFIRM, RIGHT | CONFIRM]);
            assert_eq!(poll().id, 0);
            assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(0));
            press(BACK);
        }
        keys(&[CONFIRM, CONFIRM]);
        let r = poll();
        assert_eq!((r.op, r.value, r.flags, r.reserved), (55, i as u64, 0, 0));
        assert_eq!(visor::poll(1, r.id, result).id, 0);
        assert!(visor::status().contains(message));
        // Rejection must leave the cursor on this action with no retry queued.
        let refusals: &[(i32, &str)] = match i {
            3 => &[(47, "Mark this spot")],
            4 | 5 => &[(61, "Map tracking unavailable")],
            7 => &[(58, "Queue full"), (60, "already last"), (62, "Stop auto jump")],
            8 => &[(59, "Queue a map stop"), (48, "landing")],
            10 => &[(44, "Stand still on foot"), (5, "matching plugin")],
            11 => &[(47, "Mark jump run-up"), (48, "landing"), (39, "Restore original")],
            12 => &[(44, "Stand still"), (48, "landing"), (49, "cancelled")],
            13 => &[(46, "Return unlocks"), (48, "landing"), (39, "Restore original")],
            16 | 18 | 20 => &[(44, "Stand still"), (5, "matching plugin")],
            17 => &[(47, "Save Home pin"), (48, "landing")],
            19 => &[(47, "Save Meetup pin"), (49, "cancelled")],
            21 => &[(47, "Save Stunt pin"), (39, "Restore original")],
            22 => &[(46, "No trips"), (48, "landing"), (52, "Step away"), (51, "unconfirmed")],
            23..=33 => &[(48, "clear outdoor path"), (49, "cancelled"), (62, "Stop auto jump"), (5, "matching plugin")],
            14 => &[(64, "No objective"), (49, "route changed"), (48, "landing"), (95, "level"), (39, "Restore original"), (44, "Stand still"), (2, "matching plugin")],
            15 => &[(64, "unsettled"), (62, "Stop auto jump"), (61, "Use Current objective"), (95, "level"), (39, "Restore original"), (44, "Stand still")],
            _ => &[],
        };
        for &(code, reason) in refusals {
            keys(&[CONFIRM, CONFIRM]);
            let retry = poll();
            assert_eq!((retry.op, retry.value), (55, i as u64));
            assert_eq!(visor::poll(1, retry.id, code).id, 0);
            assert!(visor::status().contains(reason));
            assert_eq!(poll().id, 0);
        }
    }
    press(BACK);
    assert!(state().as_ref().unwrap().menu.spawn.world_root.is_none());
    keys(&[DOWN, DOWN, CONFIRM, CONFIRM]); // Street profile, Night cases, Grayson.
    let world = || {
        let lock = state();
        let menu = &lock.as_ref().unwrap().menu;
        (menu.cursor[WORLD], menu.spawn.world_root)
    };
    assert_eq!(world(), (0, Some((9, WorldView::Case(0)))));
    keys(&[CONFIRM, CONFIRM, DOWN, CONFIRM]); // Read, mark, read ahead.
    assert_eq!(poll().id, 0);
    #[cfg(debug_assertions)]
    preview("world-night-cases");
    keys(&[BACK, CONFIRM]); // Reopen at the last clue.
    assert_eq!(world(), (1, Some((9, WorldView::Case(0)))));
    keys(&[DOWN, DOWN, CONFIRM, RIGHT, BACK]);
    assert_eq!(poll().id, 0); // Merely browsing the clock changes nothing.
    keys(&[CONFIRM, CONFIRM]);
    let hour = poll();
    assert_eq!((hour.value, hour.flags), (22, 0));
    ack(hour, 20);
    keys(&[DOWN, CONFIRM, RIGHT, BACK]);
    assert_eq!(poll().id, 0); // No effects while browsing.
    keys(&[CONFIRM, CONFIRM]);
    let clock = poll();
    assert_eq!((clock.op, clock.value), (20, 22));
    assert_eq!(poll().id, 0);
    let fog = visor::poll(1, clock.id, 1);
    assert_eq!((fog.op, fog.value), (21, 4));
    ack(fog, 21);
    keys(&[CONFIRM, LEFT, CONFIRM]);
    let release = poll();
    assert_eq!((release.op, release.value), (21, 0));
    ack(release, 21);
    assert_eq!(poll().id, 0);
    keys(&[DOWN, CONFIRM]); // Open travel without jumping or arming auto travel.
    assert_eq!(world(), (0, Some((9, WorldView::CaseTravel { case: 0, row: 5 }))));
    assert_eq!(poll().id, 0);
    keys(&[DOWN, DOWN, CONFIRM, CONFIRM]); // Mark this spot keeps opcode 55 and index 2.
    let pin = poll();
    assert_eq!((pin.op, pin.value, pin.flags), (55, 2, 0));
    assert_eq!(visor::poll(1, pin.id, 50).id, 0);
    press(BACK);
    assert_eq!(world(), (5, Some((9, WorldView::Case(0)))));
    // Finish reading Grayson. The remaining case actions keep their rows.
    keys(&[UP, UP, UP, CONFIRM, DOWN, CONFIRM, DOWN, CONFIRM, DOWN, CONFIRM]);
    assert_eq!(world(), (5, Some((9, WorldView::Case(0)))));
    keys(&[DOWN, DOWN, DOWN, DOWN, CONFIRM, RIGHT]);
    #[cfg(debug_assertions)]
    preview("world-night-theory");
    press(BACK);
    assert_eq!(world(), (9, Some((9, WorldView::Case(0)))));
    assert_eq!(state().as_ref().unwrap().menu.spawn.night.answer(0), 0);
    keys(&[CONFIRM, RIGHT, CONFIRM, BACK, CONFIRM]);
    assert_eq!(world(), (9, Some((9, WorldView::Case(0)))));
    press(CONFIRM);
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(1));
    keys(&[RIGHT, BACK]); // Cancel preserves the previous answer.
    assert_eq!(state().as_ref().unwrap().menu.spawn.night.answer(0), 1);
    keys(&[UP, CONFIRM]);
    assert_eq!(world(), (0, Some((9, WorldView::CaseTravel { case: 0, row: 8 }))));
    keys(&[BACK, UP, UP, UP, CONFIRM, BACK, CONFIRM]); // Edit last observation.
    assert_eq!(world(), (5, Some((9, WorldView::Case(0)))));
    assert_eq!(state().as_ref().unwrap().menu.spawn.night.answer(0), 0);
    assert_eq!(poll().id, 0); // No plugin calls for filing or revising notes.
    keys(&[BACK, DOWN, CONFIRM]); // Another case has separate progress.
    assert_eq!(world(), (0, Some((9, WorldView::Case(1)))));
    keys(&[PREV_PAGE, NEXT_PAGE]); // Changing tabs exits the subpage.
    assert_eq!(world(), (9, None));
    assert_eq!(poll().id, 0);
    keys(&[CONFIRM, CONFIRM, BACK, BACK]); // Index, Grayson, index, World.
    assert_eq!(world(), (9, None));
    // Draft a private scene and save it without touching live story time.
    keys(&[DOWN, CONFIRM]);
    assert_eq!(world(), (0, Some((10, WorldView::MyScenes))));
    keys(&[CONFIRM, RIGHT, CONFIRM, DOWN, CONFIRM, LEFT, LEFT, CONFIRM]); // 19:00, Max thunderstorm
    keys(&[DOWN, DOWN, DOWN, CONFIRM, BACK]); // Review an empty slot, cancel.
    let scenes = root.join("ram-assist").join("world-scenes.txt");
    assert!(!scenes.exists());
    keys(&[CONFIRM, CONFIRM]);
    assert_eq!(Browser::load(&ini).scenes.rows()[4].value, "19:00 / Max thunderstorm");
    assert_eq!(poll().id, 0);
    // A direction combined with confirm cannot apply a storm or delete a slot.
    keys(&[CONFIRM, LEFT | CONFIRM]);
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(0));
    keys(&[LEFT, RIGHT | CONFIRM]);
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(3));
    keys(&[TOGGLE, TOGGLE]); // Closing F10 cancels the pending deletion.
    assert!(state().as_ref().unwrap().menu.spawn.choice.is_none());
    assert_eq!(Browser::load(&ini).scenes.rows()[4].value, "19:00 / Max thunderstorm");
    keys(&[CONFIRM, BACK]); // Cancel the storm warning.
    assert_eq!(poll().id, 0);
    #[cfg(debug_assertions)]
    preview("world-my-scenes");
    keys(&[CONFIRM, CONFIRM]);
    let hour = poll();
    assert_eq!((hour.op, hour.value), (20, 19));
    assert_eq!(poll().id, 0); // No weather before clock acknowledgement.
    let storm = visor::poll(1, hour.id, 1);
    assert_eq!((storm.op, storm.value), (21, 7));
    ack(storm, 21);
    keys(&[UP, CONFIRM, CONFIRM]);
    let release = poll();
    assert_eq!((release.op, release.value), (21, 0));
    ack(release, 21);
    keys(&[UP, CONFIRM, CONFIRM]); // Apply draft, but the game declines the hour.
    let hour = poll();
    assert_eq!((hour.op, hour.value), (20, 19));
    assert_eq!(visor::poll(1, hour.id, 5).id, 0);
    assert_eq!(poll().id, 0);
    press(BACK);
    assert_eq!(world(), (10, None));
    keys(&[CONFIRM, PREV_PAGE, NEXT_PAGE]);
    assert_eq!(world(), (10, None));
    fs::remove_file(scenes).unwrap();
    keys(&[DOWN, CONFIRM, CONFIRM]);
    let check = poll();
    assert_eq!((check.op, check.value), (67, 2));
    visor::poll(1, check.id, 91);
    assert_eq!(visor::status(), "Photo hold off.");
    keys(&[CONFIRM, LEFT, CONFIRM]);
    let hold = poll();
    assert_eq!((hold.op, hold.value), (67, 1));
    visor::poll(1, hold.id, 1);
    assert!(visor::status().contains("held"));
    keys(&[CONFIRM, RIGHT, CONFIRM]);
    let release = poll();
    assert_eq!((release.op, release.value), (67, 0));
    visor::poll(1, release.id, 1);
    assert!(visor::status().contains("off"));
    press(DOWN); // Back to Weather.
    keys(&[RIGHT, CONFIRM, RIGHT, CONFIRM]);
    assert_eq!(page(), PLAYER);
    ack(poll(), 30);
    keys(&[DOWN, DOWN, CONFIRM]);
    assert_eq!(poll().id, 0); // No state from an older story plugin.
    for enabled in [false, true] {
        visor::publish_protection(u32::from(enabled));
        assert_eq!(visor::god_mode(), Some(enabled));
        #[cfg(debug_assertions)]
        if enabled {
            state().as_mut().unwrap().menu.last_tick = None;
            input(0, false);
            preview("player");
        }
        press(CONFIRM);
        let req = poll();
        assert_eq!(req.value, u64::from(!enabled));
        ack(req, 32);
    }
    visor::publish_protection(0);
    // Story cash starts in review. Neither opening, cancelling, nor holding
    // Confirm may issue a cheat. One fresh confirmation sends one request.
    keys(&[DOWN, CONFIRM, BACK]);
    assert_eq!(poll().id, 0);
    for _ in 0..10 {
        assert!(input(CONFIRM, true));
    }
    input(0, false);
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(0));
    assert_eq!(poll().id, 0);
    #[cfg(debug_assertions)]
    preview("story-cash");
    press(CONFIRM);
    let cash = poll();
    assert_eq!((cash.value, cash.flags, cash.reserved), (0, 0, 0));
    ack(cash, visor::STORY_CASH);
    assert!(visor::status().contains("Cash cheat ran"));
    assert!(visor::status().contains("BuckMe"));
    assert_eq!(poll().id, 0);
    for op in 33..=36 {
        keys(&[DOWN, CONFIRM, CONFIRM]);
        ack(poll(), op);
    }
    keys(&[DOWN, CONFIRM, BACK]);
    assert_eq!(poll().id, 0);
    press(CONFIRM);
    assert_eq!(poll().id, 0);
    #[cfg(debug_assertions)]
    preview("refill");
    press(CONFIRM);
    let refill = poll();
    assert_eq!((refill.value, refill.flags, refill.reserved), (0, 0, 0));
    ack(refill, 37);
    assert!(visor::status().contains("accepted"));
    keys(&[DOWN, CONFIRM, BACK]);
    assert_eq!(poll().id, 0);
    press(CONFIRM);
    assert_eq!(poll().id, 0);
    #[cfg(debug_assertions)]
    preview("refill-all");
    press(CONFIRM);
    let all = poll();
    assert_eq!((all.value, all.flags, all.reserved), (0, 0, 0));
    ack(all, 39);
    assert!(visor::status().contains("reserves refilled"));
    keys(&[DOWN, CONFIRM, LEFT]);
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(SET_NAMES.len() - 1));
    press(BACK);
    assert_eq!(poll().id, 0);
    for (i, name) in SET_NAMES.iter().enumerate() {
        press(CONFIRM);
        assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(i.saturating_sub(1)));
        if i != 0 { press(RIGHT); }
        assert_eq!(page(), PLAYER);
        assert_eq!(poll().id, 0);
        #[cfg(debug_assertions)]
        preview(&format!("loadout-{i}"));
        press(CONFIRM);
        let request = poll();
        assert_eq!((request.value, request.flags, request.reserved), (i as u64, 0, 0));
        ack(request, 38);
        assert_eq!(visor::status(), format!("{name} / All 3 items confirmed."));
    }
    keys(&[DOWN, CONFIRM, BACK]);
    assert_eq!(poll().id, 0);
    keys(&[CONFIRM, CONFIRM]);
    let partner = poll();
    assert_eq!((partner.op, partner.value, partner.flags, partner.reserved), (60, 0, 0, 0));
    assert_eq!(visor::poll(1, partner.id, 4).id, 0);
    assert!(visor::status().contains("on foot"));
    keys(&[DOWN, CONFIRM, LEFT, BACK]);
    assert_eq!(poll().id, 0);
    for (i, name) in GUESTS.iter().enumerate() {
        press(CONFIRM);
        if i > 0 { press(RIGHT); }
        press(CONFIRM);
        let r = poll();
        assert_eq!((r.op, r.value, r.flags, r.reserved), (59, i as u64 + 1, 0, 0));
        ack(r, visor::STORY_GUEST);
        assert!(visor::status().contains(name));
    }
    // Pin the last guest with a held button, then pin the second guest.
    // Pins keep the one-based wire ID even when the shortlist wraps.
    keys(&[CONFIRM, PIN | CONFIRM]);
    assert!(state().as_ref().unwrap().menu.spawn.guest_pins.is_empty());
    assert!(input_devices(0, PIN, true, true, &[]));
    assert!(input_devices(0, PIN, true, true, &[]));
    input_devices(0, 0, true, false, &[]);
    let last = GUESTS.len() - 1;
    keys(&[RIGHT, RIGHT, PIN, RIGHT, DOWN]);
    {
        let lock = state();
        let s = lock.as_ref().unwrap();
        assert_eq!(s.menu.spawn.choice, Some(last));
        assert_eq!(s.menu.spawn.guest_pins.len(), 2);
        assert!(pad_keys(s).contains("Y Unpin"));
        assert!(pad_keys(s).contains("RT Shuffle"));
        assert!(super::keys(&s.menu.spawn, PLAYER).contains("F unpin"));
        assert!(super::keys(&s.menu.spawn, PLAYER).contains("V shuffle"));
    }
    keys(&[STUDIO_KEY | CONFIRM, STUDIO_KEY]);
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(1));
    assert_eq!(poll().id, 0);
    press(STUDIO_KEY);
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(last));
    keys(&[DOWN, BACK, TOGGLE, TOGGLE, CONFIRM]);
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(last));
    keys(&[DOWN | CONFIRM, UP | CONFIRM]);
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(last));
    keys(&[PIN, UP]);
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(1));
    assert!(Browser::load(&ini).guest_pins.is_empty());
    assert_eq!(fs::read_to_string(&favorite).unwrap(), "banshee\n");
    assert_eq!(poll().id, 0);
    press(CONFIRM);
    let invite = poll();
    assert_eq!((invite.value, invite.flags, invite.reserved), (2, 0, 0));
    ack(invite, visor::STORY_GUEST);
    assert!(visor::status().contains(GUESTS[1]));
    keys(&[DOWN, CONFIRM, CONFIRM]);
    let dismiss = poll();
    assert_eq!((dismiss.op, dismiss.value), (59, 0));
    ack(dismiss, visor::STORY_GUEST);
    assert!(visor::status().contains("dismissed"));
    // Only the child's isolated mod folder may receive these edits.
    let plugin = root.join("mandy-love.asi");
    let swap = root.join(lead::FILE);
    let before = "mod = off\nlucia = mandy\n";
    fs::write(&plugin, []).unwrap();
    fs::write(&swap, before).unwrap();
    assert_eq!(lead::path().as_ref(), Some(&swap));
    let lead_rows = || super::lead_rows(state().as_ref().unwrap().menu.spawn.lead_undo.as_ref());
    assert_eq!(lead_rows().last().unwrap().name, "Undo character settings");
    assert!(matches!(lead_rows().last().unwrap().action, Action::Unavailable));
    // An identical INI in another directory is still a different file.
    let other = root.join("other").join(lead::FILE);
    assert_eq!(set_lead(Some((other, before.into())), 0, 1, &mut None), LEAD_CHANGED);
    keys(&[DOWN, CONFIRM, RIGHT, BACK]);
    assert!(state().as_ref().unwrap().menu.spawn.lead_edit.is_none());
    assert_eq!(fs::read_to_string(&swap).unwrap(), before);
    keys(&[CONFIRM, RIGHT]);
    let changed = format!("{before}; external change\n");
    fs::write(&swap, &changed).unwrap();
    press(CONFIRM);
    assert_eq!(state().as_ref().unwrap().menu.note.as_deref(), Some(LEAD_CHANGED));
    assert_eq!(fs::read_to_string(&swap).unwrap(), changed);
    keys(&[CONFIRM, RIGHT]);
    fs::remove_file(&swap).unwrap();
    press(CONFIRM);
    assert!(!swap.exists());
    fs::write(&swap, before).unwrap();
    keys(&[CONFIRM, RIGHT, CONFIRM]);
    assert_eq!(fs::read_to_string(&swap).unwrap(), before.replace("off", "on"));
    // Reviewing and cancelling do not write. Selecting the same lead again
    // keeps the undo point. Restoring Lucia removes the Jason shortcut.
    keys(&[CONFIRM, CONFIRM]);
    assert_eq!(lead_rows().last().unwrap().value, "Lucia");
    keys(&[DOWN; 9]);
    keys(&[CONFIRM, BACK]);
    assert_eq!(fs::read_to_string(&swap).unwrap(), before.replace("off", "on"));
    keys(&[CONFIRM, CONFIRM]);
    assert_eq!(fs::read_to_string(&swap).unwrap(), before);
    assert_eq!(state().as_ref().unwrap().menu.cursor[PLAYER], 21);
    assert_eq!(lead_rows().last().unwrap().value, "Nothing to undo");
    press(CONFIRM);
    assert!(!state().as_ref().unwrap().menu.spawn.busy());
    assert_eq!(poll().id, 0);
    keys(&[UP; 7]);
    keys(&[CONFIRM, RIGHT, CONFIRM]);
    keys(&[DOWN, DOWN, DOWN, CONFIRM]);
    let roll = state().as_ref().unwrap().menu.spawn.choice.unwrap();
    assert_ne!(roll, 0);
    press(CONFIRM);
    let outfit = lead::parse(&fs::read_to_string(&swap).unwrap());
    assert_eq!(outfit.picks[1], roll);
    // Beachwear is unavailable while Lucia's wardrobe overrides Mandy's look.
    keys(&[DOWN, CONFIRM]);
    assert!(state().as_ref().unwrap().menu.spawn.choice.is_none());
    let own = "mod = on\nlucia = mandy\nlucia_clothes = off\nlucia_look = 2 ; keep\n";
    fs::write(&swap, own).unwrap();
    check_photo_lookup(&swap, own);
    assert_eq!(lead_rows()[lead::BEACH_ROW].value, "Outside beachwear");
    assert!(matches!(lead_rows()[7].action, Action::MandyClothes));
    assert!(matches!(lead_rows()[8].action, Action::JasonClothes));
    assert_eq!(lead_rows().last().unwrap().value, "Settings changed");
    keys(&[CONFIRM, LEFT]);
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(2));
    #[cfg(debug_assertions)]
    preview("beachwear");
    press(BACK);
    assert_eq!(fs::read_to_string(&swap).unwrap(), own);
    keys(&[CONFIRM, RIGHT, CONFIRM]);
    let red = own.replace("look = 2", "look = 4");
    assert_eq!(fs::read_to_string(&swap).unwrap(), red);
    assert_eq!(lead_rows()[lead::BEACH_ROW].value, "05 Red wrap + shorts");
    keys(&[DOWN, CONFIRM, LEFT, BACK]);
    assert_eq!(fs::read_to_string(&swap).unwrap(), red);
    keys(&[CONFIRM, LEFT, CONFIRM]);
    assert_eq!(lead_rows()[5].value, "09 Orange tie tee");
    keys(&[DOWN, CONFIRM, LEFT, CONFIRM]);
    assert_eq!(lead_rows()[6].value, "06 Blue hoodie set");
    assert_eq!(poll().id, 0);
    keys(&[UP, UP, CONFIRM, RIGHT, CONFIRM]);
    assert_eq!(fs::read_to_string(&swap).unwrap(), red);
    press(CONFIRM);
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(1));
    let disabled = red.replace("mod = on", "mod = off");
    fs::write(&swap, &disabled).unwrap();
    press(CONFIRM);
    assert_eq!(
        state().as_ref().unwrap().menu.note.as_deref(),
        Some(LEAD_CHANGED)
    );
    assert_eq!(fs::read_to_string(&swap).unwrap(), disabled);
    assert!(!lead_rows().iter().any(|row| matches!(row.action, Action::JasonClothes)));
    assert!(state().as_ref().unwrap().menu.spawn.lead_edit.is_none());
    // Mandy Play starts with both flags off. A gear change must not touch
    // her preset, Jason, another editor's changes or the game command queue.
    let fixed = "mod = on\nlucia = mandy\nlucia_look = 7\nwardrobe = off\nlucia_clothes = off\njason = jason\n";
    fs::write(&swap, fixed).unwrap();
    keys(&[UP, UP, CONFIRM]);
    assert!(input(LEFT, true));
    assert!(state().as_ref().unwrap().menu.repeat.is_none());
    assert!(input(LEFT, true));
    input(0, false);
    press(CONFIRM | LEFT);
    assert!(state().as_ref().unwrap().menu.repeat.is_none());
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(1));
    press(BACK | CONFIRM);
    assert_eq!(fs::read_to_string(&swap).unwrap(), fixed);
    assert_eq!(lead_rows()[2].value, "Fixed outfit");
    keys(&[CONFIRM, LEFT]);
    let external = format!("{fixed}; updated\n");
    fs::write(&swap, &external).unwrap();
    press(CONFIRM);
    assert_eq!(state().as_ref().unwrap().menu.note.as_deref(), Some(LEAD_CHANGED));
    assert_eq!(fs::read_to_string(&swap).unwrap(), external);
    keys(&[CONFIRM, LEFT, CONFIRM]);
    assert_eq!(fs::read_to_string(&swap).unwrap(), external.replace("wardrobe = off", "wardrobe = on"));
    assert_eq!(lead_rows()[2].value, "Own + game gear");
    keys(&[CONFIRM, RIGHT, CONFIRM]);
    assert_eq!(fs::read_to_string(&swap).unwrap(), external);
    assert_eq!(poll().id, 0);
    // Undo only the most recent wardrobe edit. Even an unrelated comment
    // from the launcher must stop a pending confirmation.
    assert_eq!(lead_rows().last().unwrap().value, "Own + game gear");
    keys(&[DOWN; 7]);
    press(CONFIRM);
    let launcher = format!("{external}; launcher\n");
    fs::write(&swap, &launcher).unwrap();
    press(CONFIRM);
    assert_eq!(fs::read_to_string(&swap).unwrap(), launcher);
    assert_eq!(state().as_ref().unwrap().menu.note.as_deref(), Some(LEAD_CHANGED));
    assert!(!state().as_ref().unwrap().menu.spawn.busy());
    keys(&[DOWN, CONFIRM, BACK]);
    assert_eq!(poll().id, 0);
    keys(&[CONFIRM, CONFIRM]);
    let read = poll();
    assert_eq!((read.op, read.value), (65, 7));
    assert_eq!(visor::poll(1, read.id, 103).id, 0);
    assert!(visor::status().contains("3 stars"));
    keys(&[CONFIRM, RIGHT, CONFIRM]);
    let clear = poll();
    assert_eq!((clear.op, clear.value), (65, 0));
    assert_eq!(visor::poll(1, clear.id, 107).id, 0);
    assert!(visor::status().contains("unconfirmed"));
    keys(&[DOWN, CONFIRM, CONFIRM]);
    let stats = poll();
    assert_eq!((stats.op, stats.value), (66, 0));
    assert_eq!(visor::poll(1, stats.id, 0x0103_ff5a).id, 0);
    assert!(visor::status().contains("90%") && visor::status().contains("no vest"));
    keys(&[DOWN, CONFIRM, CONFIRM]);
    let distance = poll();
    assert_eq!((distance.op, distance.value), (68, 0));
    assert_eq!(visor::poll(1, distance.id, 0x0200_0104).id, 0);
    assert!(visor::status().contains("Cal / 4 m"));
    keys(&[CONFIRM, LEFT, CONFIRM]);
    let regroup = poll();
    assert_eq!((regroup.op, regroup.value), (68, 3));
    assert_eq!(visor::poll(1, regroup.id, 1).id, 0);
    assert!(visor::status().contains("walk closer"));
    keys(&[DOWN, CONFIRM, LEFT, BACK]);
    assert_eq!(poll().id, 0);
    // A held pad pin toggles only once. Neither pinning nor reopening the
    // chooser should send a task, even if Pin and Confirm arrive together.
    keys(&[CONFIRM, RIGHT, PIN | CONFIRM]);
    assert_eq!(state().as_ref().unwrap().menu.spawn.gesture_pin, None);
    assert!(input_devices(0, PIN, true, true, &[]));
    assert!(input_devices(0, PIN, true, true, &[]));
    input_devices(0, 0, true, false, &[]);
    {
        let lock = state();
        let s = lock.as_ref().unwrap();
        assert_eq!(s.menu.spawn.gesture_pin, Some(1));
        assert!(pad_keys(s).contains("Y Unpin"));
        assert!(super::keys(&s.menu.spawn, PLAYER).contains("F unpin"));
    }
    press(BACK);
    {
        let lock = state();
        let s = lock.as_ref().unwrap();
        assert_eq!(items(&s.menu.spawn, PLAYER)[s.menu.cursor[PLAYER]].value, "Pinned / Cheer");
    }
    // Locating an exact gesture opens one review. Even a held Locate button
    // cannot play it. Back leaves the next normal open on the existing pin.
    assert!(input_with_keys(0, true, &[0xbf])); // slash
    input_with_keys(0, false, &[]);
    for &vk in b"HANDS UP TECHNO" {
        assert!(input_with_keys(0, true, &[vk]));
        input_with_keys(0, false, &[]);
    }
    assert!(input_devices(0, CONFIRM, true, true, &[]));
    assert!(input_devices(0, CONFIRM, true, true, &[]));
    input_devices(0, 0, true, false, &[]);
    {
        let lock = state();
        let menu = &lock.as_ref().unwrap().menu;
        assert!(menu.finder.is_none());
        assert_eq!(menu.spawn.player_review, Some(GUEST_POSE));
        assert_eq!(GESTURES[menu.spawn.choice.unwrap()], "Hands-up techno");
        assert_eq!(GESTURES[menu.spawn.gesture_pin.unwrap()], "Cheer");
    }
    assert_eq!(poll().id, 0);
    press(BACK);
    press(CONFIRM);
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(1));
    assert_eq!(poll().id, 0);
    // A shuffle is only a preview. Recalling the pin and shuffling again
    // skips both the pin and the previous roll. A chord never plays it.
    assert!(input_devices(0, UP, true, true, &[]));
    let first_roll = state().as_ref().unwrap().menu.spawn.choice.unwrap();
    assert!(input_devices(0, UP, true, true, &[]));
    input_devices(0, 0, true, false, &[]);
    assert_ne!(first_roll, 1);
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(first_roll));
    keys(&[DOWN, UP]);
    let second_roll = state().as_ref().unwrap().menu.spawn.choice.unwrap();
    assert_ne!(second_roll, first_roll);
    assert_ne!(second_roll, 1);
    keys(&[UP | CONFIRM, DOWN | CONFIRM]);
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(second_roll));
    press(DOWN);
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(1));
    assert_eq!(poll().id, 0);
    // Replace the favorite and close F10. The pin survives, the review does not.
    keys(&[LEFT, LEFT, PIN, TOGGLE, TOGGLE, CONFIRM]);
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(11));
    assert_eq!(poll().id, 0);
    assert_eq!(fs::read_to_string(&favorite).unwrap(), "banshee\n");
    assert_eq!(Browser::load(&ini).gesture_pin, None);
    press(CONFIRM);
    let gesture = poll();
    assert_eq!((gesture.op, gesture.value), (68, 15));
    assert_eq!(visor::poll(1, gesture.id, 1).id, 0);
    assert!(visor::status().contains("Gesture requested"));
    keys(&[CONFIRM, PIN, BACK, CONFIRM]);
    assert_eq!(state().as_ref().unwrap().menu.spawn.choice, Some(0));
    press(BACK);
    assert_eq!(poll().id, 0);
    keys(&[UP; 11]);
    keys(&[DOWN, DOWN]);
    fs::write(&swap, &disabled).unwrap();
    check_life_fitting(&swap);
    assert_eq!(poll().id, 0);
    keys(&[UP; 4]);
    fs::remove_file(swap).unwrap();
    fs::remove_file(plugin).unwrap();
    keys(&[UP; 11]);
    keys(&[CONFIRM, SPAWN_KEY]);
    assert_eq!(page(), SPAWN);
    assert_eq!(poll().id, 0);
    // Favorites back to the main list, then the last row: Leonida road trips.
    keys(&[BACK, DOWN, DOWN, DOWN, DOWN, CONFIRM, CONFIRM, CONFIRM, CONFIRM]);
    let trip = &TRIPS[0];
    let clock = poll();
    assert_eq!((clock.op, clock.value, clock.flags), (20, trip.hour, 0));
    assert_eq!(poll().id, 0);
    // The weather follows only once the game confirms the clock.
    let weather = visor::poll(1, clock.id, 1);
    assert_eq!((weather.op, weather.value), (21, trip.weather));
    assert_ne!(weather.id, clock.id);
    assert_eq!(visor::poll(1, weather.id, 1).id, 0);
    assert_eq!(visor::status(), format!("Sent to game / {}", trip.scene));
    keys(&[DOWN, CONFIRM, CONFIRM]);
    let r = poll();
    assert_eq!((r.value, r.flags), (trip.models().next().unwrap().key, 21));
    ack(r, 1);
    keys(&[BACK, BACK]);
    assert_eq!(state().as_ref().unwrap().menu.cursor[SPAWN], 10);
    press(TOGGLE);
    load(ini.clone());
    keys(&[TOGGLE, DOWN, DOWN, DOWN, DOWN, DOWN, DOWN, CONFIRM, PIN]);
    assert_eq!(fs::read_to_string(&favorite).unwrap(), "");
    assert_eq!(
        fs::read_to_string(&ini).unwrap(),
        "[picture]\n; unchanged\n"
    );
    press(TOGGLE);
    fs::remove_file(&favorite).unwrap();
    garage::test_midnight(&ini, &press);
    // Read the driver's current car. An out-of-order reply, duplicate
    // callback or unknown model must not save or replace anything.
    let garage_path = root.join("ram-assist").join("garage.txt");
    let capture = |key: u64, style: u32| {
        press(CONFIRM);
        let r = poll();
        assert_eq!(r.op, 40);
        assert!(!visor::snapshot(r.id + 1, key, style));
        assert!(visor::snapshot(r.id, key, style));
        assert!(!visor::snapshot(r.id, key, style));
        ack(r, 40);
        input(0, false);
    };
    keys(&[TOGGLE, GARAGE_KEY, DOWN, DOWN, DOWN, DOWN, DOWN]);
    assert_eq!(page(), GARAGE);
    poll();
    // The shortcut on Save current vehicle borrows the inspection page.
    // It can refresh, but neither the shortcut nor Enter there can save.
    let prior = {
        let guard = state();
        let menu = &guard.as_ref().unwrap().menu;
        (menu.cursor[RIDE], menu.top[RIDE])
    };
    for key in [STUDIO_KEY | CONFIRM, CONFIRM] {
        press(key);
        assert_eq!(page(), RIDE);
        let inspection = poll();
        assert_eq!(inspection.op, 23);
        assert!(!visor::snapshot(inspection.id, elegy, 0));
        assert!(visor::inspect(inspection.id, elegy, 1, 0, 0));
        assert!(visor::inspect(inspection.id, elegy, 1, 0x1324_C9DA, 0xD4AA_3C37));
        ack(inspection, 23);
        input(0, false);
        assert_eq!(state().as_ref().unwrap().menu.spawn.inspection.as_ref().unwrap().count, 1);
    }
    keys(&[DOWN, BACK]);
    {
        let guard = state();
        let menu = &guard.as_ref().unwrap().menu;
        assert_eq!((menu.page, menu.cursor[GARAGE]), (GARAGE, 5));
        assert_eq!((menu.cursor[RIDE], menu.top[RIDE]), prior);
        assert!(menu.spawn.inspection.is_none());
    }
    // Controller shortcut, then Back while a reply is still pending.
    assert!(input_devices(0, STUDIO_KEY, true, true, &[]));
    input_devices(0, 0, true, false, &[]);
    let inspection = poll();
    assert_eq!(inspection.op, 23);
    press(BACK);
    assert!(visor::inspect(inspection.id, elegy, 1, 0, 0));
    ack(inspection, 23);
    input(0, false);
    assert_eq!(page(), GARAGE);
    assert!(state().as_ref().unwrap().menu.spawn.inspection.is_none());
    assert!(!garage_path.exists());
    assert!(!favorite.exists());
    capture(0xABCD, 0);
    assert!(!garage_path.exists());
    capture(MODELS[0].key, 0x60007121);
    let saved = fs::read_to_string(&garage_path).unwrap();
    assert!(saved.contains("banshee 60007121"));
    // Open the street cinema collection, edit the Skyline-inspired preset.
    keys(&[UP, UP, UP, CONFIRM]);
    #[cfg(debug_assertions)]
    preview("movies");
    press(CONFIRM);
    #[cfg(debug_assertions)]
    preview("garage");
    keys(&[DOWN, DOWN, CONFIRM, RIGHT]);
    #[cfg(debug_assertions)]
    preview("paint");
    keys(&[BACK, UP, UP, CONFIRM, RECALL_KEY, LEFT, UP]);
    assert_eq!(poll().id, 0);
    press(CONFIRM);
    let car = poll();
    let elegy = MODELS.iter().find(|m| m.code == "elegy").unwrap();
    assert_eq!(car.value, elegy.key);
    assert_eq!(car.reserved, 0x9a307121);
    assert_eq!(car.flags, 5);
    ack(car, 1);
    // One-shot placement is discarded. Recall uses the normal spot.
    press(RECALL_KEY);
    let repeated = poll();
    assert_eq!(repeated.flags, 0);
    assert_eq!(
        (repeated.value, repeated.reserved),
        (car.value, car.reserved)
    );
    ack(repeated, 1);
    press(RECALL_KEY);
    assert_eq!(poll().id, 0);
    keys(&[DOWN, CONFIRM]);
    let two = fs::read_to_string(&garage_path).unwrap();
    assert!(two.contains("elegy 9a307121") && two.contains("banshee"));
    keys(&[
        GARAGE_KEY, DOWN, DOWN, DOWN, DOWN, CONFIRM, RIGHT, CONFIRM, TOGGLE,
    ]);
    load(ini.clone());
    keys(&[TOGGLE, GARAGE_KEY]);
    assert_eq!(
        state().as_ref().unwrap().menu.spawn.garage.theme(),
        "Sunset"
    );
    // Garage > Up, even with saved builds. One request binds the tune to
    // the spawned scooter, never the next vehicle polled by the plugin.
    const FAN: u64 = 0x8EA8_FC10_3C51_3F9A;
    poll();
    keys(&[UP, CONFIRM, BACK]);
    assert_eq!(poll().id, 0);
    keys(&[CONFIRM, RIGHT, UP, CONFIRM]);
    let fan = poll();
    assert_eq!((fan.value, fan.flags, fan.reserved), (FAN, 32 | 16 | 4 | 2, 0));
    ack(fan, 1);
    assert!(visor::status().contains("72V armed"));
    keys(&[CONFIRM, PREV_PAGE, CONFIRM]);
    let park = poll();
    assert_eq!((park.value, park.flags, park.reserved), (FAN, 32, 0));
    ack(park, 1);
    assert!(visor::status().contains("parked stock"));
    press(RECALL_KEY);
    let stock = poll();
    assert_eq!((stock.value, stock.flags, stock.reserved), (FAN, 0, 0));
    ack(stock, 1);
    assert_eq!(page(), GARAGE);
    keys(&[UP, UP]); // Skip Rocket scooter to return to the last saved design.
    #[cfg(debug_assertions)]
    preview("collection");
    // Deleting requires explicit confirmation and must survive cancellation.
    keys(&[CONFIRM, UP, CONFIRM, BACK]);
    assert!(fs::read_to_string(&garage_path).unwrap().contains("elegy"));
    keys(&[CONFIRM, CONFIRM]);
    assert!(!fs::read_to_string(&garage_path).unwrap().contains("elegy"));
    keys(&[SPAWN_KEY, DOWN, DOWN, DOWN, CONFIRM, CONFIRM, CONFIRM]);
    #[cfg(debug_assertions)]
    preview("wildlife");
    let mut group = None;
    let mut tested = 0;
    for animal in MODELS.iter().filter(|m| m.kind == 4) {
        if let Some(last) = group {
            if last != animal.group {
                keys(&[BACK, DOWN, CONFIRM]);
            } else {
                press(DOWN);
            }
            press(CONFIRM);
        }
        assert_eq!(poll().id, 0); // Review alone must never create an animal.
        press(CONFIRM);
        let r = poll();
        assert_eq!(r.value, animal.key);
        assert_eq!(r.flags & 16, 0);
        ack(r, 2);
        group = Some(animal.group);
        tested += 1;
    }
    assert_eq!(tested, 32);

    // At the last group, Down reaches Shuffle animal and another Down
    // reaches Animal Storm. Up from the first group is the shortcut.
    keys(&[BACK, DOWN, CONFIRM]);
    let first_roll = state().as_ref().unwrap().menu.spawn.confirm.unwrap();
    keys(&[BACK, CONFIRM]);
    let second_roll = state().as_ref().unwrap().menu.spawn.confirm.unwrap();
    assert_eq!((first_roll.kind, second_roll.kind), (4, 4));
    assert_ne!(first_roll.key, second_roll.key);
    assert_eq!(poll().id, 0);
    press(CONFIRM);
    let random = poll();
    assert_eq!(random.value, second_roll.key);
    ack(random, 2);
    visor::publish_scene(0, 0, 0);
    keys(&[DOWN, CONFIRM]);
    assert!(state().as_ref().unwrap().menu.spawn.shelf == Shelf::Storm);
    #[cfg(debug_assertions)]
    preview("storm");
    keys(&[CONFIRM, BACK]);
    assert_eq!(poll().id, 0);
    keys(&[CONFIRM, CONFIRM]);
    let shop = poll();
    assert_eq!((shop.value, shop.flags, shop.reserved), (0, 0, 0));
    ack(shop, 50);
    visor::publish_scene(0, 1, 1);
    keys(&[CONFIRM, CONFIRM]); // Cannot stack a second wave.
    assert_eq!(poll().id, 0);
    press(DOWN);
    assert_eq!(storm::status("Idle"), "1 live / 1 queued");
    #[cfg(debug_assertions)]
    preview("storm-live");
    press(CONFIRM);
    let stop = poll();
    assert_eq!((stop.value, stop.flags, stop.reserved), (0, 0, 0));
    ack(stop, 51);
    visor::publish_scene(0, 0, 0);

    // One press on a preset fires its fixed plan. Stop remains row two.
    // Starting a preset while that plan is live must never enqueue another.
    for (i, (mix, flags)) in [(12, 22), (6, 22), (7, 10), (8, 14), (9, 22), (10, 22), (11, 22)].into_iter().enumerate() {
        for _ in 0..=i {
            press(DOWN);
        }
        assert_eq!(poll().id, 0);
        press(CONFIRM);
        let quick = poll();
        assert_eq!((quick.value, quick.flags, quick.reserved), (mix, flags, 0));
        ack(quick, 50);
        visor::publish_scene(0, 2, 4);
        press(CONFIRM);
        assert_eq!(poll().id, 0);
        for _ in 0..=i {
            press(UP);
        }
        press(CONFIRM);
        ack(poll(), 51);
        visor::publish_scene(0, 0, 0);
    }

    // Bird parade automatically widens to 6 m. Trying to narrow the
    // ring again leaves the previous valid spacing intact.
    keys(&[DOWN; 7]); // Pass the seven presets.
    keys(&[DOWN, CONFIRM, RIGHT, RIGHT, CONFIRM]); // Mix 2
    keys(&[DOWN, CONFIRM, LEFT, CONFIRM]); // Six animals
    keys(&[DOWN, CONFIRM, LEFT, CONFIRM]); // Compact rejected
    assert!(state().as_ref().unwrap().menu.note.is_some());
    keys(&[DOWN, CONFIRM, RIGHT, CONFIRM]); // 30 seconds
    keys(&[UP; 12]);
    press(CONFIRM);
    assert_eq!(poll().id, 0);
    #[cfg(debug_assertions)]
    preview("storm-birds");
    press(CONFIRM);
    let birds = poll();
    assert_eq!((birds.value, birds.flags, birds.reserved), (2, 2 | 4 | 8, 0));
    ack(birds, 50);
    keys(&[DOWN, CONFIRM]);
    ack(poll(), 51);
    visor::publish_scene(0, 0, 0);
    keys(&[UP, UP, UP, CONFIRM, RIGHT, CONFIRM]); // Single direction, left
    keys(&[DOWN, CONFIRM, LEFT, CONFIRM]); // Last small model
    let nearby = poll();
    let opossum = MODELS.iter().find(|m| m.name == "Virginia opossum").unwrap();
    assert_eq!((nearby.value, nearby.flags, nearby.reserved), (opossum.key, 1, 0));
    ack(nearby, 52);
    keys(&[BACK, DOWN, UP, CONFIRM]);
    assert!(state().as_ref().unwrap().menu.spawn.shelf == Shelf::Storm);
    keys(&[BACK, BACK, UP, UP, CONFIRM, DOWN, DOWN, CONFIRM, CONFIRM]);
    let first = state().as_ref().unwrap().menu.spawn.confirm.unwrap();
    keys(&[BACK, CONFIRM]);
    let reroll = state().as_ref().unwrap().menu.spawn.confirm.unwrap();
    assert_eq!(first.group, reroll.group);
    assert_ne!(first.key, reroll.key);
    assert_eq!(poll().id, 0);
    press(CONFIRM);
    let civilian = poll();
    assert_eq!(civilian.value, reroll.key);
    ack(civilian, 2);
    keys(&[BACK, BACK, UP, CONFIRM, DOWN, CONFIRM]);
    #[cfg(debug_assertions)]
    preview("motorcycles");
    keys(&[STUDIO_KEY, CONFIRM, CONFIRM]);
    let bike = poll();
    assert_eq!(
        bike.value,
        MODELS
            .iter()
            .find(|m| m.group == "Motorcycles")
            .unwrap()
            .key
    );
    ack(bike, 1);
    press(TOGGLE);
    fs::remove_file(garage_path).unwrap();
    fs::remove_file(ini).unwrap();
    fs::remove_dir(root.join("ram-assist")).unwrap();
    fs::remove_dir(root).unwrap();
}
