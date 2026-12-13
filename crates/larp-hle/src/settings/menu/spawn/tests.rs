use super::*;
use crate::settings::load;
use std::fs;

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
                    assert_eq!((flags & 3, (flags >> 2) & 3), (side as u32, dist as u32));
                    assert_eq!(flags & 16 != 0, enter == 1 && m.kind == 1);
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
                    12 | 17 | 19 => 8,
                    16 => 4,
                    18 => 14,
                    13 | 30 | 100 | 101 => 3,
                    14 | 102 => 2,
                    15 => 6,
                    20 => 24,
                    21 => 7,
                    31 => 4,
                    NOW => 1,
                    LEAD.. => [2, 9, 2][(op - LEAD) as usize],
                    SCENE if page == WORLD => TRIPS.len(),
                    SCENE.. if shelf == Shelf::Trip((op - SCENE) as usize) => 1,
                    _ => panic!("Unsupported action"),
                };
                assert_eq!(values.len(), n);
                assert!(values.iter().all(|v| v.len() <= 21));
            }
        }
    }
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
        overlay::preview_menu("f10");
        keys(&[CONFIRM, CONFIRM, CONFIRM]);
        overlay::preview_menu("f10-review");
        press(BACK);
        poll();
    }
    keys(&[PIN, CONFIRM, BACK]);
    assert_eq!(fs::read_to_string(&favorite).unwrap(), "banshee\n");
    assert_eq!(poll().id, 0);
    keys(&[CONFIRM, TOGGLE, TOGGLE, CONFIRM]); // Close disarms a spawn.
    assert_eq!(poll().id, 0);
    for _ in 0..10 {
        assert!(input(CONFIRM, true));
    }
    input(0, false);
    let r = poll();
    assert_eq!((r.value, r.flags), (MODELS[0].key, 0));
    ack(r, 1);
    assert_eq!(visor::status(), "Spawned Banshee");
    keys(&[BACK, BACK, DOWN, CONFIRM, CONFIRM, CONFIRM, CONFIRM]);
    ack(poll(), 2);
    keys(&[BACK, BACK, DOWN, CONFIRM, CONFIRM, CONFIRM, CONFIRM]);
    ack(poll(), 3);
    keys(&[
        BACK, BACK, DOWN, DOWN, DOWN, DOWN, CONFIRM, RIGHT, CONFIRM, DOWN, CONFIRM, RIGHT, CONFIRM,
        DOWN, CONFIRM, RIGHT, CONFIRM, UP, UP, UP, CONFIRM, CONFIRM, CONFIRM,
    ]);
    let r = poll();
    assert_eq!(r.flags, 21);
    ack(r, 1);
    keys(&[RIGHT, RIGHT, CONFIRM, RIGHT, CONFIRM]);
    assert_eq!(page(), RIDE);
    let r = poll();
    assert_eq!(r.value, 1);
    ack(r, 12);
    keys(&[RIGHT, CONFIRM, RIGHT, CONFIRM]);
    assert_eq!(page(), WORLD);
    ack(poll(), 21);
    keys(&[RIGHT, CONFIRM, RIGHT, CONFIRM]);
    assert_eq!(page(), PLAYER);
    ack(poll(), 30);
    // Only the child's isolated mod folder may receive these edits.
    let plugin = root.join("mandy-love.asi");
    let swap = root.join(lead::FILE);
    let before = "mod = off\nlucia = mandy\n";
    fs::write(&plugin, []).unwrap();
    fs::write(&swap, before).unwrap();
    assert_eq!(lead::path().as_ref(), Some(&swap));
    // An identical INI in another directory is still a different file.
    let other = root.join("other").join(lead::FILE);
    assert_eq!(set_lead(Some((other, before.into())), 0, 1), LEAD_CHANGED);
    keys(&[DOWN, DOWN, CONFIRM, RIGHT, BACK]);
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
    fs::remove_file(swap).unwrap();
    fs::remove_file(plugin).unwrap();
    keys(&[UP, UP]);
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
    assert_eq!(state().as_ref().unwrap().menu.cursor[SPAWN], 9);
    press(TOGGLE);
    load(ini.clone());
    keys(&[TOGGLE, DOWN, DOWN, DOWN, DOWN, DOWN, CONFIRM, PIN]);
    assert_eq!(fs::read_to_string(&favorite).unwrap(), "");
    assert_eq!(
        fs::read_to_string(&ini).unwrap(),
        "[picture]\n; unchanged\n"
    );
    press(TOGGLE);
    fs::remove_file(favorite).unwrap();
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
    keys(&[TOGGLE, GARAGE_KEY]);
    assert_eq!(page(), GARAGE);
    poll();
    capture(0xABCD, 0);
    assert!(!garage_path.exists());
    capture(MODELS[0].key, 0x60007121);
    let saved = fs::read_to_string(&garage_path).unwrap();
    assert!(saved.contains("banshee 60007121"));
    // Open the street cinema collection, edit the Skyline-inspired preset.
    keys(&[DOWN, DOWN, CONFIRM]);
    #[cfg(debug_assertions)]
    overlay::preview_menu("movies");
    press(CONFIRM);
    #[cfg(debug_assertions)]
    overlay::preview_menu("garage");
    keys(&[DOWN, DOWN, CONFIRM, RIGHT]);
    #[cfg(debug_assertions)]
    overlay::preview_menu("paint");
    keys(&[BACK, UP, UP, CONFIRM, RECALL_KEY]);
    assert_eq!(poll().id, 0);
    press(CONFIRM);
    let car = poll();
    let elegy = MODELS.iter().find(|m| m.code == "elegy").unwrap();
    assert_eq!(car.value, elegy.key);
    assert_eq!(car.reserved, 0x60007121);
    ack(car, 1);
    press(RECALL_KEY);
    let repeated = poll();
    assert_eq!(
        (repeated.value, repeated.reserved),
        (car.value, car.reserved)
    );
    ack(repeated, 1);
    keys(&[DOWN, CONFIRM]);
    let two = fs::read_to_string(&garage_path).unwrap();
    assert!(two.contains("elegy 60007121") && two.contains("banshee"));
    keys(&[
        GARAGE_KEY, DOWN, DOWN, DOWN, CONFIRM, RIGHT, CONFIRM, TOGGLE,
    ]);
    load(ini.clone());
    keys(&[TOGGLE, GARAGE_KEY]);
    assert_eq!(
        state().as_ref().unwrap().menu.spawn.garage.theme(),
        "Sunset"
    );
    press(UP);
    #[cfg(debug_assertions)]
    overlay::preview_menu("collection");
    // Deleting requires explicit confirmation and must survive cancellation.
    keys(&[CONFIRM, UP, CONFIRM, BACK]);
    assert!(fs::read_to_string(&garage_path).unwrap().contains("elegy"));
    keys(&[CONFIRM, CONFIRM]);
    assert!(!fs::read_to_string(&garage_path).unwrap().contains("elegy"));
    keys(&[SPAWN_KEY, DOWN, DOWN, DOWN, CONFIRM, CONFIRM, CONFIRM]);
    #[cfg(debug_assertions)]
    overlay::preview_menu("wildlife");
    press(CONFIRM);
    let animal = poll();
    assert_eq!(
        animal.value,
        MODELS.iter().find(|m| m.kind == 4).unwrap().key
    );
    assert_eq!(animal.flags & 16, 0);
    ack(animal, 2);
    keys(&[BACK, BACK, UP, UP, UP, CONFIRM, DOWN, CONFIRM]);
    #[cfg(debug_assertions)]
    overlay::preview_menu("motorcycles");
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
