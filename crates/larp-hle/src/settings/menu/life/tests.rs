use super::*;
use std::fs;
fn foot(x: f32) -> Location {
    Some(([x, 35., 8.], 1, Some(true)))
}
fn deed(i: usize, x: f32) -> Action {
    Action::Deed(i, [x, 31., 8.], [x, 35., 8.])
}
fn state_for(file: &Path) -> State {
    State {
        path: file.into(),
        file: file::File::parse(""),
        opts: vec![],
        menu: Menu::for_title(file, &[]),
        manager: None,
        live: false,
        applied: false,
    }
}
#[test]
fn life_home_needs_and_tiered_progression() {
    let mut p = Resident::new(0);
    assert!(p.change(deed(0, 0.), None).is_err());
    assert!(p.change(deed(0, 0.), Some(([0.; 3], 2, None))).is_err());
    assert!(p.change(deed(2, 0.), foot(0.)).is_err());
    assert_eq!(p.cash, 1450);
    p.change(deed(0, -120.), foot(-120.)).unwrap();
    assert_eq!(p.cash, 250);
    p.change(Action::Home(0), foot(500.)).unwrap();
    assert_eq!(p.cash, 250);
    assert!(p.change(Action::Rest, foot(500.)).is_err());
    assert!(
        p.change(Action::Rest, Some(([-120., 35., 50.], 1, Some(true))))
            .is_err()
    );
    p.change(Action::Upgrade, foot(-120.)).unwrap();
    assert!(p.change(Action::Upgrade, foot(-120.)).is_err());
    assert_eq!(p.cash, 0);
    p.change(Action::Party, foot(-120.)).unwrap();
    assert_eq!(p.social, 100);
    p.change(Action::Shift, foot(-120.)).unwrap();
    assert!(p.change(Action::Rest, foot(-120.)).is_err());
    assert!(p.change(Action::Career(1), foot(-120.)).is_err());
    assert!(p.change(Action::Shift, foot(-21.)).is_err());
    assert!(
        p.change(Action::Shift, Some(([800., 0., 0.], 2, None)))
            .is_err()
    );
    assert_eq!(p.cash, 0);
    p.change(Action::Shift, foot(-20.)).unwrap();
    assert_eq!((p.cash, p.energy, p.food, p.shifts[0]), (400, 82, 72, 1));
    p.change(Action::Rest, foot(-120.)).unwrap();
    assert_eq!((p.day, p.energy, p.food), (2, 100, 100));
    p.cash = 20_000;
    assert!(p.change(deed(1, -90.), foot(-90.)).is_err());
    p.change(deed(1, 120.), foot(120.)).unwrap();
    p.change(deed(2, 580.), foot(580.)).unwrap();
    assert_eq!(p.home(foot(125.)).unwrap(), 1);
    assert_eq!(p.home(foot(575.)).unwrap(), 2);
    p.change(Action::Home(0), foot(575.)).unwrap();
    assert_eq!((p.current, p.cash), (0, 8600));
}
#[test]
fn life_every_career_and_compass() {
    for (id, (_, mode, goal, pay)) in CAREERS.into_iter().enumerate() {
        let mut r = Resident::new(id);
        assert!(r.change(Action::Shift, Some(([0.; 3], 3, None))).is_err());
        for _ in 0..9 {
            if r.energy < 25 {
                r.change(Action::Break, foot(0.)).unwrap();
            }
            if r.food < 18 {
                r.change(Action::Eat, foot(0.)).unwrap();
            }
            r.change(Action::Shift, Some(([0.; 3], mode, Some(true))))
                .unwrap();
            let start = r.cash;
            r.change(
                Action::Shift,
                Some(([0., goal as f32, 0.], mode, Some(true))),
            )
            .unwrap();
            assert!(r.cash >= start + pay);
        }
        assert_eq!(r.shifts[id], 9);
        r.energy = 0;
        r.food = 0;
        r.cash = 0;
        r.change(Action::Break, foot(0.)).unwrap();
        r.change(Action::Eat, foot(0.)).unwrap();
        r.change(Action::Shift, Some(([0.; 3], mode, Some(true))))
            .unwrap();
        r.change(Action::Cancel, None).unwrap();
        assert_eq!(r.cash, 0);
    }
    assert_eq!(towards([0.; 3], [0., 200., 0.]), "200 m N");
    assert_eq!(towards([0.; 3], [-150., 0., 0.]), "150 m W");
    assert_eq!(towards([0.; 3], [1000., 0., 0.]), "1000 m E");
    assert_eq!(towards([0.; 3], [-3079., 5455., 0.]), "6.3 km NW");
}

#[test]
fn life_home_card_follows_the_owner_and_handles_missing_samples() {
    let mut life = Life::default();
    assert!(options(&life, None)[4].3.contains("Find a room"));
    life.book.people[0].change(deed(0, 0.), foot(0.)).unwrap();
    let here = &options(&life, foot(0.))[4];
    assert_eq!(here.1, "At home");
    assert!(here.3.contains("Sunset Courts") && here.3.contains("Cook for free"));
    assert_eq!(here.3, life.listings(foot(0.))[0].3);
    assert!(life.status(0, foot(0.)).starts_with("At home"));
    let away = &options(&life, exterior(2400.))[4];
    assert_eq!(away.1, "2.4 km W");
    assert!(away.3.contains("compass") && away.3.contains("for free"));
    assert_eq!(life.status(0, None), CONNECT);
    assert!(options(&life, None)[4].3.contains("Waiting for your location"));
    for (mode, site, tip) in [
        (1, None, "room to load"),
        (1, Some(false), "walk inside"),
        (2, Some(true), "Get out"),
    ] {
        let loc = Some(([0., 35., 8.], mode, site));
        let row = &options(&life, loc)[4];
        assert_ne!(row.1, "At home");
        assert!(row.3.contains(tip));
    }
    life.book.people[0].doors[0] = None;
    assert!(options(&life, None)[4].3.contains("old map pin"));
}

#[test]
fn life_savings_estimate_uses_earned_raises_and_ignores_social_bonus() {
    let mut life = Life::default();
    let p = &mut life.book.people[0];
    p.cash = 250;
    p.social = 100;
    // Seven shifts earn $3,185, then the eighth covers the $3,350 shortfall.
    let hint = &life.listings(None)[1].3;
    assert!(hint.contains("8 shifts") && hint.contains("$3,350"));
    life.book.people[0].work = 1;
    life.book.people[0].shifts[1] = 6;
    assert!(life.listings(None)[1].3.contains("4 shifts"));
    life.book.people[0].cash = 2650;
    assert!(life.listings(None)[1].3.contains("1 shift to earn $950"));
    life.book.people[0].cash = 3600;
    assert_eq!(life.listings(foot(0.))[1].1, "$3,600 / buy here");
}
#[test]
fn life_save_roundtrip_and_invalid_input() {
    let mut b = Book::default();
    for p in &mut b.people {
        p.person.shuffle();
        p.person.name = "Rae O'Conner".into();
        p.change(deed(0, 102.5), foot(102.5)).unwrap();
        p.start = Some([123.45, -28., 900.5]);
    }
    let data = b.encode();
    assert_eq!(Book::decode(&data).unwrap(), b);
    for t in [
        String::new(),
        data.replace("VV-LIFE-2 0", "VV-LIFE-2 3"),
        data.replace("102.5", "NaN"),
        data.replace("-28", "100001"),
        data.replace("Rae", "☃"),
        format!("{data}extra\n"),
    ] {
        assert!(Book::decode(&t).is_none());
    }
}
#[test]
fn life_editor_controls_and_independent_residents() {
    let root = std::env::temp_dir().join(format!("vv-life-editor-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("settings.ini");
    let file = Life::path(&path);
    let mut s = state_for(&path);
    s.menu.page = LIFE;
    let press = |s: &mut State, a| act_on(s, a);
    press(&mut s, CONFIRM);
    assert!(s.menu.life.busy());
    press(&mut s, DOWN); // Name follows the 3D fitting room.
    press(&mut s, CONFIRM);
    press(&mut s, UP);
    press(&mut s, CONFIRM);
    // Cycle the trait and every portrait detail in its own workbench.
    for k in [DOWN, RIGHT, DOWN, DOWN, CONFIRM] {
        press(&mut s, k)
    }
    for _ in 0..10 {
        press(&mut s, RIGHT);
        press(&mut s, DOWN)
    }
    let draft = s.menu.life.draft.clone().unwrap();
    assert_eq!(draft.name, "Mucia");
    assert!(
        draft
            .look
            .iter()
            .zip(Resident::new(0).person.look)
            .all(|(&a, b)| a != b)
    );
    press(&mut s, GARAGE_KEY);
    assert_eq!(s.menu.page, LIFE);
    press(&mut s, BACK);
    press(&mut s, BACK);
    assert!(!file.exists());
    press(&mut s, CONFIRM);
    for a in [UP, UP, CONFIRM, RIGHT, UP, CONFIRM, DOWN, CONFIRM] {
        press(&mut s, a);
    }
    assert_eq!(s.menu.life.player().person.look[0], 2);
    for a in [DOWN, CONFIRM, DOWN, CONFIRM, CONFIRM] {
        press(&mut s, a);
    }
    assert_eq!(Life::load(&path).player().person.name, "Jason");
    let l = &mut s.menu.life;
    l.apply(&path, deed(0, 75.), foot(75.)).unwrap();
    assert_eq!(l.player().cash, 250);
    l.apply(&path, Action::Profile(0), None).unwrap();
    assert_eq!(l.player().cash, 1450);
    assert_eq!(l.player().person.look[0], 2);
    assert_eq!(Life::load(&path).book, l.book);
    fs::write(&file, "someone else's edit").unwrap();
    assert!(l.apply(&path, Action::Profile(2), None).is_err());
    assert!(Life::load(&path).locked);
    assert_eq!(l.book.index, 0);
    assert_eq!(fs::read_to_string(&file).unwrap(), "someone else's edit");
    assert!(!path.exists());
    fs::remove_file(file).unwrap();
    fs::remove_dir(root.join("ram-assist")).unwrap();
    fs::remove_dir(root).unwrap();
}
#[test]
fn life_pages_fit_and_keep_their_own_cursor() {
    let mut s = state_for(
        &std::env::temp_dir()
            .join("vv-life-layout")
            .join("settings.ini"),
    );
    s.menu.page = SPAWN;
    spawn::act(&mut s, UP);
    spawn::act(&mut s, CONFIRM);
    assert_eq!(s.menu.page, LIFE);
    for page in [
        PageLife::Today,
        PageLife::Profiles,
        PageLife::Homes,
        PageLife::Jobs,
        PageLife::Visitors,
        PageLife::Decor,
    ] {
        jump(&mut s, page, 0);
        let rows = options(&s.menu.life, foot(0.));
        for line in &rows {
            assert!(line.0.len() <= 31 && line.1.len() <= 25);
            assert!(wrap(&line.3, 74).len() <= 3);
        }
        let mut spans = vec![];
        decorate(&s, &mut spans);
        assert_eq!(spans.len(), if page == PageLife::Homes { 18 } else { 16 });
        if page == PageLife::Homes {
            assert_eq!(spans[16].column, 128);
            assert_eq!(spans[17].column, 129);
        }
        assert_eq!(spans[15].column, 126);
        act(&mut s, CONFIRM);
        act(&mut s, BACK);
        assert!(!s.menu.life.busy());
    }
    jump(&mut s, PageLife::Today, 0);
    act(&mut s, CONFIRM);
    act(&mut s, UP);
    assert!(s.menu.cursor[LIFE] > 0);
    close_with(&mut s, 0);
    assert!(!s.menu.life.busy());
    assert_eq!((s.menu.cursor[LIFE], s.menu.top[LIFE]), (0, 0));
    act(&mut s, UP);
    act(&mut s, CONFIRM);
    assert_eq!(s.menu.page, PLAYER);
    assert!(s.menu.cursor[PLAYER] > 0);
    s.menu.page = LIFE;
    jump(&mut s, PageLife::Today, 0);
    act(&mut s, RIGHT);
    assert_eq!(s.menu.page, QUICK);
}
#[cfg(debug_assertions)]
#[test]
fn life_menu_preview() {
    if std::env::var_os("VICE_VISOR_PREVIEW").is_none() {
        return;
    }
    let mut s = state_for(
        &std::env::temp_dir()
            .join("vv-life-layout")
            .join("settings.ini"),
    );
    s.menu.page = LIFE;
    let draw = |s: &State, name| {
        show(s);
        overlay::preview_menu(name);
    };
    draw(&s, "life-today");
    act(&mut s, CONFIRM);
    draw(&s, "life-fitting-entry");
    s.menu.life.studio_mode = true;
    draw(&s, "life-studio");
    act(&mut s, UP);
    act(&mut s, UP);
    act(&mut s, CONFIRM);
    s.menu.cursor[LIFE] = 3;
    draw(&s, "life-create");
    jump(&mut s, PageLife::Homes, 1);
    draw(&s, "life-homes");
}

fn exterior(x: f32) -> Location {
    Some(([x, 31., 8.], 1, Some(false)))
}

#[test]
fn a_real_room_is_required_at_review_confirmation_and_return() {
    let root = std::env::temp_dir().join(format!("vv-door-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("settings.ini");
    let file = Life::path(&path);
    let mut s = state_for(&path);
    s.menu.page = LIFE;
    jump(&mut s, PageLife::Homes, 0);
    let check = |s: &mut State, loc| {
        s.menu.note = None;
        act_at(s, CONFIRM, loc);
    };
    for bad in [
        None,
        Some(([1., 2., 3.], 1, None)),
        Some(([0.; 3], 2, Some(true))),
    ] {
        check(&mut s, bad);
        assert!(s.menu.life.pending.is_none() && s.menu.life.tour.is_none());
    }
    check(&mut s, exterior(0.));
    assert!(s.menu.life.tour.is_some());
    close_with(&mut s, 0);
    assert!(s.menu.life.tour.is_some());
    for bad in [
        exterior(1.),
        foot(45.),
        Some(([0., 35., 15.], 1, Some(true))),
    ] {
        check(&mut s, bad);
        assert!(s.menu.life.pending.is_none());
    }
    for departed in [
        None,
        exterior(0.),
        foot(3.),
        Some(([0., 35., 10.], 1, Some(true))),
    ] {
        check(&mut s, foot(0.));
        assert_eq!(s.menu.life.pending, Some(deed(0, 0.)));
        check(&mut s, departed);
        assert!(s.menu.life.pending.is_none());
        assert!(!file.exists());
        assert_eq!(s.menu.life.player().cash, 1450);
    }
    check(&mut s, foot(0.));
    act_at(&mut s, BACK, foot(0.));
    assert!(!file.exists());
    check(&mut s, foot(0.));
    check(&mut s, foot(0.));
    let loaded = Life::load(&path);
    assert_eq!(loaded.book, s.menu.life.book);
    let r = loaded.player();
    assert_eq!(r.cash, 250);
    assert_eq!(r.doors[0], Some([0., 31., 8.]));
    assert_eq!(r.directions(0, exterior(0.)), "Walk inside");
    assert_eq!(r.directions(0, foot(0.)), "At home");
    assert_eq!(r.home(foot(7.)), Ok(0));
    for bad in [
        exterior(0.),
        foot(16.),
        Some(([0., 35., 11.], 1, Some(true))),
        Some(([0., 35., 8.], 2, Some(true))),
        Some(([0., 35., 8.], 1, None)),
    ] {
        assert!(r.home(bad).is_err());
        assert_ne!(r.directions(0, bad), "At home");
    }
    assert!(
        s.menu
            .life
            .apply(&path, Action::Rest, exterior(0.))
            .is_err()
    );
    assert!(
        s.menu
            .life
            .apply(&path, Action::Party, exterior(0.))
            .is_err()
    );
    assert!(
        s.menu
            .life
            .apply(&path, Action::Upgrade, exterior(0.))
            .is_err()
    );
    s.menu.life.apply(&path, Action::Eat, foot(0.)).unwrap();
    assert_eq!(
        (s.menu.life.player().food, s.menu.life.player().cash),
        (100, 250)
    );
    assert!(s.menu.life.tour.is_none());
    fs::remove_file(file).unwrap();
    fs::remove_dir(root.join("ram-assist")).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn legacy_house_can_move_inside_for_free_without_resetting_any_other_progress() {
    let old = "VV-LIFE-1 0\nLucia\n5 2 5 2 2 3 2 0 0 0 0 250 1 100 100 65 0 0 0 0 0 1 0 0\n-\n-3864.3213 -2123.0093 26.790634\n-\n-\nJason\n4 2 1 0 1 1 1 0 2 0 1 1450 1 100 90 65 1 0 0 0 0 0 0 0\n-\n-\n-\n-\nMandy\n0 1 2 3 2 3 0 2 1 2 2 1450 1 100 90 65 2 0 0 0 0 0 0 0\n-\n-\n-\n-\n";
    let mut l = Life {
        book: Book::decode(old).unwrap(),
        page: PageLife::Homes,
        ..Default::default()
    };
    let mut expected = l.book.clone();
    assert!(matches!(options(&l, foot(10.))[3].4, Pick::View(0)));
    assert!(l.review(0, exterior(10.)).is_ok());
    assert!(l.review(0, foot(10.)).is_ok());
    let deed = l.pending.unwrap();
    let r = &mut l.book.people[0];
    r.change(deed, foot(10.)).unwrap();
    expected.people[0].homes[0] = Some([10., 35., 8.]);
    expected.people[0].doors[0] = Some([10., 31., 8.]);
    assert_eq!(expected, l.book);
    l.book.people[0].outfit = Some(8);
    let data = l.book.encode();
    assert_eq!(Book::decode(&data).unwrap(), l.book);
    for bad in [
        data.replace("\n9\n", "\n10\n"),
        data.replace("10 31 8", "100 31 8"),
        data.replace("10 35 8", "-"),
        data.replace("10 31 8", "NaN 31 8"),
        data.replace("VV-LIFE-2", "VV-LIFE-1"),
    ] {
        assert!(Book::decode(&bad).is_none())
    }
}

#[test]
fn viewing_costs_nothing_and_f10_close_discards_a_pending_deed() {
    let mut s = state_for(
        &std::env::temp_dir()
            .join("vv-life-example")
            .join("settings.ini"),
    );
    s.menu.page = LIFE;
    jump(&mut s, PageLife::Homes, 0);
    act_at(&mut s, CONFIRM, exterior(4.));
    act_at(&mut s, UP, exterior(4.));
    act_at(&mut s, CONFIRM, exterior(4.));
    assert!(s.menu.life.tour.is_none());
    act_at(&mut s, CONFIRM, foot(11.));
    assert!(s.menu.life.busy());
    close_editor(&mut s);
    assert!(!s.menu.life.busy());
    assert_eq!(s.menu.life.book, Book::default());
}

#[test]
fn life_fitting_room_undo_keep_and_failed_save() {
    use std::process::{Command, id};
    const FLAG: &str = "VICE_LIFE_FITTING_CHILD";
    let Some(parent) = std::env::var(FLAG).ok() else {
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                std::thread::current().name().unwrap(),
                "--nocapture",
            ])
            .env(FLAG, id().to_string())
            .env(
                "LARP_MODS_DIR",
                std::env::temp_dir().join(format!("vv-fitting-{}", id())),
            )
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
    };
    let root = std::env::temp_dir().join(format!("vv-fitting-{}", parent.parse::<u32>().unwrap()));
    fs::create_dir(&root).unwrap();
    let config = root.join("protagonist-swap.ini");
    let plugin = root.join("mandy-love.asi");
    let path = root.join("settings.ini");
    let file = Life::path(&path);
    let original = "mod = on\nlucia = mandy\nlucia_look = 6\nlucia_clothes = off\n";
    fs::write(&plugin, []).unwrap();
    fs::write(&config, original).unwrap();
    let mut s = state_for(&path);
    s.menu.page = LIFE;
    let keys = |s: &mut State, buttons: &[u32]| {
        for &b in buttons {
            act_on(s, b)
        }
    };
    keys(&mut s, &[CONFIRM, CONFIRM, UP, RIGHT]);
    assert!(s.menu.life.fitting.is_some());
    assert_eq!(fs::read_to_string(&config).unwrap(), original);
    keys(&mut s, &[CONFIRM]);
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        original.replace("6", "5")
    );
    #[cfg(debug_assertions)]
    if std::env::var_os("VICE_VISOR_PREVIEW").is_some() {
        show(&s);
        overlay::preview_menu("life-try-on");
    }
    keys(&mut s, &[LEFT]);
    assert_eq!(s.menu.cursor[LIFE], 5);
    assert_eq!(fs::read_to_string(&config).unwrap(), original);
    keys(&mut s, &[CONFIRM]);
    let view = fs::read_to_string(&config).unwrap();
    fs::write(&config, "; new edit").unwrap();
    keys(&mut s, &[BACK]);
    assert!(s.menu.life.fitting.is_some());
    assert_eq!(fs::read_to_string(&config).unwrap(), "; new edit");
    fs::write(&config, view).unwrap();
    keys(&mut s, &[BACK]);
    assert_eq!(fs::read_to_string(&config).unwrap(), original);
    keys(&mut s, &[CONFIRM, DOWN, CONFIRM]);
    close_with(&mut s, 0);
    assert_eq!(fs::read_to_string(&config).unwrap(), original);
    assert!(!file.exists());
    keys(&mut s, &[CONFIRM, CONFIRM, UP, CONFIRM, RIGHT, BACK]);
    assert!(!s.menu.life.busy());
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        original.replace("6", "5")
    );
    let loaded = Life::load(&path);
    assert_eq!(loaded.player().outfit, Some(5));
    assert_eq!(loaded.book.people[1].outfit, None);
    keys(&mut s, &[CONFIRM, CONFIRM, UP, CONFIRM]);
    fs::write(&file, "Newer edits").unwrap();
    keys(&mut s, &[RIGHT]);
    assert!(s.menu.life.fitting.is_some());
    assert_eq!(s.menu.life.player().outfit, Some(5));
    keys(&mut s, &[BACK]);
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        original.replace("6", "5")
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), "Newer edits");
    for p in [file, plugin, config] {
        fs::remove_file(p).unwrap();
    }
    fs::remove_dir(root.join("ram-assist")).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn life_never_charges_for_late_home_updates_and_can_eat_away_from_home() {
    let mut s = state_for(
        &std::env::temp_dir()
            .join("vv-life-lag")
            .join("settings.ini"),
    );
    s.menu.page = LIFE;
    let r = &mut s.menu.life.book.people[0];
    r.change(deed(0, 10.), foot(10.)).unwrap();
    let here = Some(([10., 35., 8.], 1, None));
    let far = Some(([200., 35., 8.], 1, None));
    assert!(r.change(Action::Eat, here).is_err());
    let copy = r.clone();
    s.menu.cursor[LIFE] = 6;
    act_at(&mut s, CONFIRM, foot(10.));
    act_at(&mut s, CONFIRM, exterior(10.));
    assert_eq!(s.menu.life.player(), &copy);
    assert!(s.menu.note.unwrap().contains("No charge"));
    let r = &mut s.menu.life.book.people[0];
    r.change(Action::Eat, far).unwrap();
    assert_eq!((r.cash, r.food), (225, 100));
}
#[test]
fn life_price_card_and_all_steps() {
    let mut l = Life::default();
    assert_eq!(homes::money(999), "999");
    assert_eq!(homes::money(99_999_999), "99,999,999");
    assert_eq!(l.sign(0, None).0, "waiting");
    assert_eq!(l.sign(1, foot(0.)).1, "Need another $2,150");
    assert_eq!(l.sign(0, exterior(0.)).0, "outside");
    l.review(0, exterior(0.)).unwrap();
    assert_eq!(l.sign(0, exterior(0.)).0, "marked");
    assert_eq!(l.sign(0, foot(0.)).0, "inside");
    l.review(0, foot(0.)).unwrap();
    assert_eq!(
        l.sign(0, foot(0.)),
        ("review", "After purchase   $250".into())
    );
}

#[test]
fn studio_starts_in_the_world_and_returns_to_the_same_draft_after_f5() {
    let root = std::env::temp_dir().join(format!("vv-founder-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("settings.ini");
    let mut s = state_for(&path);
    s.menu.life.welcome = true;
    s.menu.life.studio_mode = true;
    let tap = |s: &mut State, b: u32, raw: &[u8]| {
        poll_devices(s, b, 0, false, true, raw, [0; BACK_PADS]);
        poll_devices(s, 0, 0, false, false, &[], [0; BACK_PADS]);
    };
    tap(&mut s, TOGGLE, &[0x79]);
    assert!(s.menu.open && s.menu.life.busy());
    assert_eq!(s.menu.page, LIFE);
    let mut spans = vec![];
    decorate(&s, &mut spans);
    assert!(spans.iter().any(|x| x.column == 127 && x.text == "creator"));
    for a in [DOWN, DOWN, RIGHT, DOWN, RIGHT] {
        act_on(&mut s, a);
    }
    let original = s.menu.life.draft.clone();
    tap(&mut s, 0, &[0x74]);
    assert!(!s.menu.open);
    assert!(!Life::path(&path).exists());
    tap(&mut s, TOGGLE, &[0x79]);
    assert_eq!(s.menu.life.draft, original);
    assert_eq!(s.menu.cursor[LIFE], 0);
    assert_eq!(s.menu.life.job, 1);
    act_on(&mut s, UP);
    act_on(&mut s, CONFIRM);
    let loaded = Life::load(&path);
    assert_eq!(loaded.player().work, 1);
    assert_eq!(loaded.player().person.look[10], 1);
    assert_eq!(loaded.player().cash, 1450);
    assert!(loaded.player().homes.iter().all(Option::is_none));
    assert!(!s.menu.life.busy());
    s.menu.life.studio_mode = false;
    act_on(&mut s, CONFIRM);
    assert!(!appearance_key(&mut s, &[0x74]));
    fs::remove_file(Life::path(&path)).unwrap();
    fs::remove_dir(root.join("ram-assist")).unwrap();
    fs::remove_dir(root).unwrap();
}
