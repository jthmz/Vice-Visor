use super::*;
use std::fs;

#[test]
fn comparing_jobs_shows_the_residents_next_pay_without_changing_careers() {
    let mut life = Life { page: PageLife::Jobs, ..Life::default() };
    let p = &mut life.book.people[0];
    p.social = 75;
    p.work = 1;
    p.shifts = [1, 6, 7];
    let before = life.book.clone();
    let jobs = options(&life, None);
    for (i, offered) in [445, 1030, 830].into_iter().enumerate() {
        assert!(jobs[i].3.contains(&format!("${offered} ")));
        let mut hired = life.player().clone();
        hired.change(Action::Career(i), None).unwrap();
        assert_eq!(hired.reward(), offered);
    }
    assert_eq!(life.book, before);
}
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
fn life_wallet_adds_only_the_confirmed_amount_to_the_active_resident() {
    let root = std::env::temp_dir().join(format!("vv-life-wallet-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("settings.ini");
    let file = Life::path(&path);
    let mut s = state_for(&path);
    s.menu.page = LIFE;
    s.menu.life.story_editor = true;
    s.menu.life.book.index = 1;
    s.menu.life.book.people[1].start = Some([10., 12., 3.]);
    let mut expected = s.menu.life.book.clone();
    let press = |s: &mut State, key| act_at(s, key, None);
    press(&mut s, UP);
    let at = s.menu.cursor[LIFE];
    assert_eq!(options(&s.menu.life, None)[at].0, "Add Life money");
    press(&mut s, CONFIRM);
    assert!(s.menu.life.page == PageLife::Wallet);
    let rows = options(&s.menu.life, None);
    for (i, (label, amount)) in LIFE_MONEY.iter().enumerate() {
        assert_eq!(rows[i].0, *label);
        assert_eq!(rows[i].1, format!("To ${}", homes::money(1450 + *amount)));
        assert!(rows[i].3.contains("Jason") && rows[i].3.contains("Story money"));
        press(&mut s, CONFIRM);
        assert_eq!(s.menu.life.pending, Some(Action::Deposit(i)));
        press(&mut s, BACK);
        assert_eq!(s.menu.life.book, expected);
        assert!(!file.exists());
        press(&mut s, DOWN);
    }
    press(&mut s, DOWN);
    press(&mut s, CONFIRM);
    press(&mut s, CONFIRM);
    expected.people[1].cash += 1000;
    assert_eq!(s.menu.life.book, expected);
    assert_eq!(Life::load(&path).book, expected);
    assert!(!path.exists());
    assert!(s.menu.note.as_deref().unwrap().contains("$2,450"));
    press(&mut s, BACK);
    assert!(s.menu.life.page == PageLife::Today);
    assert_eq!(s.menu.cursor[LIFE], at);
    fs::write(&file, "newer edit").unwrap();
    assert!(s.menu.life.apply(&path, Action::Deposit(2), None).is_err());
    assert_eq!(s.menu.life.book, expected);
    assert_eq!(fs::read_to_string(&file).unwrap(), "newer edit");
    fs::remove_file(file).unwrap();
    fs::remove_dir(root.join("ram-assist")).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn life_wallet_rejects_over_limit_invalid_and_locked_requests() {
    let mut p = Resident::new(0);
    p.cash = CAP - 250;
    p.change(Action::Deposit(0), None).unwrap();
    assert_eq!(p.cash, CAP);
    for index in [0, LIFE_MONEY.len(), usize::MAX] {
        assert!(p.change(Action::Deposit(index), None).is_err());
        assert_eq!(p.cash, CAP);
    }
    let mut s = state_for(&std::env::temp_dir().join("vv-life-limit").join("settings.ini"));
    s.menu.page = LIFE;
    jump(&mut s, PageLife::Wallet, 0);
    s.menu.life.book.people[0] = p;
    act_at(&mut s, CONFIRM, None);
    assert!(s.menu.life.pending.is_none());
    assert!(s.menu.note.as_deref().unwrap().contains("limit"));
    s.menu.life.book.people[0].cash = 0;
    s.menu.life.locked = true;
    act_at(&mut s, CONFIRM, None);
    assert!(s.menu.life.pending.is_none());
    assert_eq!(s.menu.note.as_deref(), Some(SAFE));
}

#[test]
fn shift_and_gig_preserve_the_entire_job_until_full_pay_fits() {
    use gigs::{Choice::*, Job::Market};
    for (start, finish, pay) in [
        (Action::Shift, Action::Shift, 320),
        (Action::Gig(Start(Market)), Action::Gig(Collect), 400),
    ] {
        let mut p = Resident::new(0);
        p.cash = CAP - pay + 1;
        p.change(start, foot(0.)).unwrap();
        let active = p.clone();
        assert!(p.change(finish, foot(125.)).unwrap_err().contains("Wallet full"));
        assert_eq!(p, active);
        p.cash -= 1;
        p.change(finish, foot(125.)).unwrap();
        assert_eq!(p.cash, CAP);
        assert!(p.start.is_none() && p.gigs.active.is_none());
        assert_eq!(p.contact_jobs(0), 1);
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
    assert!(
        options(&life, None)[4]
            .3
            .contains("Waiting for your location")
    );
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
fn life_savings_estimate_counts_current_pay_and_raises_without_repeating_the_bonus() {
    let mut life = Life::default();
    life.book.people[0].cash = 850;
    life.book.people[0].social = 74;
    assert!(life.listings(None)[0].3.contains("2 shifts to earn $350"));
    life.book.people[0].social = 75;
    assert!(life.listings(None)[0].3.contains("1 shift to earn $350"));
    life.book.people[0].cash = 400;
    // $400 now and $365 next time leave $35 to earn.
    assert!(life.listings(None)[0].3.contains("3 shifts to earn $800"));
    let p = &mut life.book.people[0];
    p.cash = 250;
    p.social = 100;
    // Seven shifts earn $3,185 plus the current $80 bonus, still short of $3,350.
    let hint = &life.listings(None)[1].3;
    assert!(hint.contains("8 shifts") && hint.contains("$3,350"));
    life.book.people[0].work = 1;
    life.book.people[0].shifts[1] = 6;
    assert!(life.listings(None)[1].3.contains("4 shifts"));
    life.book.people[0].cash = 2650;
    assert!(life.listings(None)[1].3.contains("1 shift to earn $950"));
    life.book.people[0].cash = 3600;
    assert_eq!(life.listings(foot(0.))[1].1, "$3,600 / test exit");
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
fn naming_swallows_shortcuts_and_ignores_keys_held_on_entry() {
    let root = std::env::temp_dir().join(format!("vv-life-typing-{}", std::process::id()));
    let mut s = state_for(&root.join("settings.ini"));
    s.menu.open = true;
    s.menu.page = LIFE;
    creator::begin(&mut s);
    s.menu.cursor[LIFE] = 1;
    let input = |s: &mut State, key: u32, raw: &[u8]| {
        poll_devices(s, key, 0, false, !raw.is_empty(), raw, [0; BACK_PADS]);
    };
    let original = s.menu.life.draft.clone();
    input(&mut s, CONFIRM, &[0x0d, b'W']);
    input(&mut s, 0, &[b'W']);
    assert_eq!(s.menu.life.draft, original);
    for (key, vk) in [(GARAGE_KEY, b'G'), (0, b' '), (SPAWN_KEY, b'S')] {
        input(&mut s, key, &[vk]);
        input(&mut s, 0, &[]);
    }
    assert_eq!(s.menu.page, LIFE);
    assert_eq!(s.menu.life.draft.as_ref().unwrap().name, "g s");
    input(&mut s, BACK, &[0x1b]);
    assert_eq!(s.menu.life.draft, original);
    assert!(s.menu.life.letter.is_none());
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
    l.review(0, exterior(75.)).unwrap();
    walk_through(l, 75.);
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
        PageLife::Wallet,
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
    act(&mut s, UP); // Add Life money
    act(&mut s, UP); // Wardrobe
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

// One metre per new plugin report. The door is at y=31, the room at y=35.
fn walk_through(life: &mut Life, x: f32) {
    let tour = life.tour.as_mut().unwrap();
    let mut now = Instant::now();
    let inward = tour.stage == walk::Stage::Enter;
    let mut advance = |y, indoor| {
        now += Duration::from_millis(300);
        tour.observe(now, Some((now, ([x, y, 8.], 1, Some(indoor)))));
    };
    if inward {
        advance(32., true);
        advance(33., true);
    } else {
        advance(34., true);
        advance(33., true);
    }
    advance(32., false);
    advance(31., false);
    for y in [32., 33., 34., 35.] {
        advance(y, true);
    }
    assert_eq!(tour.stage.label(), "walked");
}

#[test]
fn starter_address_preserves_all_listing_indexes_and_never_buys_or_verifies_a_room() {
    let root = std::env::temp_dir().join(format!("vv-starter-{}", std::process::id()));
    let path = root.join("settings.ini");
    let mut s = state_for(&path);
    s.menu.page = LIFE;
    s.menu.open = true;
    s.menu.life = Life::default();
    jump(&mut s, PageLife::Homes, 0);
    let road = Some(([-666.72, 1232.15, 3.91], 2, None));
    let outside = Some(([-466.72, 1232.15, 3.91], 1, Some(false)));
    let inside = Some(([-469.32, 1232.1, 3.92], 1, Some(true)));
    assert_eq!(options(&s.menu.life, road).len(), HOMES.len());
    s.menu.life.life_story = true;
    s.menu.life.locked = true;
    assert_eq!(options(&s.menu.life, road).len(), HOMES.len());
    s.menu.life.locked = false;
    s.menu.life.book.people[0].cash = 0;
    let before = s.menu.life.book.clone();
    let rows = options(&s.menu.life, road);
    for (i, (label, _)) in HOMES.iter().enumerate() {
        assert_eq!(rows[i].0, *label);
        assert!(rows[i].4 == Pick::View(i));
    }
    assert!(rows[3].4 == Pick::Starter);
    assert!(rows[3].1.len() <= 25 && wrap(&rows[3].3, 74).len() <= 3);
    act_at(&mut s, UP, road);
    assert_eq!(s.menu.cursor[LIFE], 3);
    act_at(&mut s, CONFIRM, road);
    assert!(!s.menu.open && s.menu.life.starter.is_some());
    assert!(s.menu.life.walk_hint().unwrap().contains("east"));
    assert!(!s.menu.life.looking_for_door() && s.menu.life.tour.is_none());
    s.menu.open = true;
    act_at(&mut s, BACK, road);
    assert!(s.menu.life.page == PageLife::Today && s.menu.life.walk_hint().is_none());
    jump(&mut s, PageLife::Homes, 3);
    act_at(&mut s, CONFIRM, road);
    s.menu.open = true;
    act_at(&mut s, CONFIRM, None);
    assert!(s.menu.open && s.menu.life.starter.is_none() && s.menu.life.tour.is_none());
    for (start, stage) in [(outside, walk::Stage::Enter), (inside, walk::Stage::Leave)] {
        jump(&mut s, PageLife::Homes, 3);
        act_at(&mut s, CONFIRM, road);
        s.menu.open = true;
        act_at(&mut s, CONFIRM, start);
        assert_eq!(s.menu.cursor[LIFE], 0);
        assert!(!s.menu.open && s.menu.life.starter.is_none());
        let tour = s.menu.life.tour.as_ref().unwrap();
        assert_eq!((tour.slot, tour.stage), (0, stage));
        assert!(s.menu.life.checked_door(0, inside.unwrap().0).is_err());
        // Synthetic intermediate reports exercise the ordinary crossing
        // test in both directions. No coordinate alone is a verified visit.
        let mut now = Instant::now();
        let mut cross = |enter: bool| {
            let midway = ([-468.0, 1232.12, 3.91], 1, Some(enter));
            for sample in [midway, (if enter { inside } else { outside }).unwrap()] {
                now += Duration::from_millis(300);
                s.menu.life.tour.as_mut().unwrap().observe(now, Some((now, sample)));
            }
        };
        if stage == walk::Stage::Enter { cross(true); }
        cross(false);
        cross(true);
        assert_eq!(s.menu.life.tour.as_ref().unwrap().stage, walk::Stage::Walked);
        assert!(s.menu.life.review(0, inside).is_err());
        assert!(s.menu.life.pending.is_none());
        let rows = options(&s.menu.life, start);
        assert_eq!(rows.len(), 4);
        assert!(rows[3].4 == Pick::StopTour);
        s.menu.open = true;
        act_at(&mut s, UP, start);
        act_at(&mut s, CONFIRM, start);
        assert!(s.menu.life.tour.is_none() && s.menu.life.pending.is_none());
        assert_eq!(s.menu.life.book, before);
        assert!(!Life::path(&path).exists());
    }
    s.menu.life.book.people[0].homes[0] = Some(inside.unwrap().0);
    let owned = options(&s.menu.life, outside);
    assert!(owned.len() == 4 && owned[3].4 == Pick::View(0));
}

#[test]
fn first_day_budget_allows_a_free_tour_but_no_deed() {
    let mut l = Life { life_story: true, page: PageLife::Homes, ..Life::default() };
    l.book.people[0].cash = gigs::STARTING_CASH;
    let before = l.book.clone();
    assert!(l.listings(exterior(2.))[0].1.contains("tour free"));
    assert!(l.walk_hint().is_none() && !l.looking_for_door());
    l.review(0, exterior(2.)).unwrap();
    assert!(l.walk_hint().is_some() && l.looking_for_door());
    walk_through(&mut l, 2.);
    assert!(!l.looking_for_door());
    assert_eq!(l.listings(foot(2.))[0].2, "locked");
    assert!(l.review(0, foot(2.)).is_err());
    assert!(l.pending.is_none());
    assert_eq!(l.book, before);
}

#[test]
fn a_bought_home_can_guide_after_reload_without_rewriting_the_deed() {
    let root = std::env::temp_dir().join(format!("vv-return-guide-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("settings.ini");
    let file = Life::path(&path);
    let mut s = state_for(&path);
    s.menu.life = Life::default();
    s.menu.open = true;
    s.menu.page = LIFE;
    jump(&mut s, PageLife::Homes, 0);
    act_at(&mut s, CONFIRM, exterior(0.));
    walk_through(&mut s.menu.life, 0.);
    s.menu.open = true;
    act_at(&mut s, CONFIRM, foot(0.));
    act_at(&mut s, CONFIRM, foot(0.));
    assert_eq!(s.menu.life.player().cash, 250);
    let deed = fs::read(&file).unwrap();
    s.menu.life = Life::load_in(&path, visor::EditorMode::Off, false);
    let before = s.menu.life.book.clone();
    jump(&mut s, PageLife::Homes, 0);
    assert_eq!(s.menu.life.sign(0, exterior(200.)).1, "Guide me home");
    assert!(s.menu.life.listings(None)[0].4 == Pick::GuideHome);
    act_at(&mut s, CONFIRM, exterior(200.));
    assert!(!s.menu.open && !s.menu.life.busy() && !s.menu.life.looking_for_door());
    assert!(s.menu.life.guide.is_some() && s.menu.life.tour.is_none());
    assert_eq!(s.menu.life.sign(0, None).1, "Stop guidance");
    s.menu.open = true;
    act_at(&mut s, CONFIRM, None);
    assert!(s.menu.open && s.menu.life.guide.is_none());
    act_at(&mut s, CONFIRM, exterior(200.));
    s.menu.open = true;
    s.menu.cursor[LIFE] = 1;
    act_at(&mut s, CONFIRM, exterior(200.));
    assert!(s.menu.life.guide.is_none() && s.menu.life.looking_for_door());
    s.menu.open = true;
    s.menu.cursor[LIFE] = 0;
    act_at(&mut s, CONFIRM, exterior(200.));
    assert!(s.menu.life.guide.is_none() && s.menu.life.looking_for_door());
    assert!(s.menu.note.as_deref().unwrap().contains("cancel your current tour"));
    assert_eq!(s.menu.life.book, before);
    assert_eq!(fs::read(&file).unwrap(), deed);

    s.menu.life.tour = None;
    act_at(&mut s, CONFIRM, exterior(200.));
    assert!(s.menu.life.guide.is_some());
    let p = &mut s.menu.life.book.people[0];
    p.homes[1] = Some([200., 35., 8.]);
    p.doors[1] = Some([200., 31., 8.]);
    assert!(s.menu.life.listings(None)[1].4 == Pick::Do(Action::Home(1)));
    s.menu.life.apply(&path, Action::Home(1), None).unwrap();
    assert!(s.menu.life.guide.is_none());
    assert_eq!(s.menu.life.player().cash, before.people[0].cash);
    let switched = s.menu.life.book.clone();
    s.menu.open = true;
    s.menu.cursor[LIFE] = 1;
    act_at(&mut s, CONFIRM, exterior(0.));
    assert!(s.menu.life.guide.is_some());
    s.menu.life.apply(&path, Action::Profile(1), None).unwrap();
    assert!(s.menu.life.walk_hint().is_none());
    assert_eq!(s.menu.life.book.people[0], switched.people[0]);
    fs::remove_file(file).unwrap();
    fs::remove_dir(root.join("ram-assist")).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn a_lost_walk_after_review_never_writes_a_deed() {
    let root = std::env::temp_dir().join(format!("vv-lost-walk-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("settings.ini");
    let mut s = state_for(&path);
    s.menu.open = true;
    s.menu.page = LIFE;
    jump(&mut s, PageLife::Homes, 0);
    act_at(&mut s, CONFIRM, exterior(0.));
    assert!(!s.menu.open);
    assert!(!s.menu.life.busy());
    walk_through(&mut s.menu.life, 0.);
    s.menu.open = true;
    act_at(&mut s, CONFIRM, foot(0.));
    assert_eq!(s.menu.life.pending, Some(deed(0, 0.)));
    assert!(!Life::path(&path).exists());
    let t = s.menu.life.tour.as_mut().unwrap();
    t.observe(Instant::now() + Duration::from_secs(300), None);
    act_at(&mut s, CONFIRM, foot(0.));
    assert_eq!(s.menu.life.book, Book::default());
    assert!(s.menu.life.pending.is_none());
    assert!(!Life::path(&path).exists());
    assert_eq!(s.menu.life.sign(0, foot(0.)).0, "retry");
    act_at(&mut s, CONFIRM, foot(0.));
    assert_eq!(s.menu.life.sign(0, foot(0.)).0, "leave");
    assert!(s.menu.life.pending.is_none());
    fs::remove_dir(root).unwrap();
}

#[test]
fn moving_a_purchased_home_keeps_the_old_deed_until_the_last_confirm() {
    let root = std::env::temp_dir().join(format!("vv-move-home-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("settings.ini");
    let mut s = state_for(&path);
    let p = &mut s.menu.life.book.people[0];
    p.change(deed(0, -120.), foot(-120.)).unwrap();
    p.change(Action::Upgrade, foot(-120.)).unwrap();
    assert!(p.upgraded[0] && p.cash == 0);
    let before = s.menu.life.book.clone();
    s.menu.page = LIFE;
    jump(&mut s, PageLife::Homes, 3);
    act_at(&mut s, CONFIRM, exterior(10.));
    walk_through(&mut s.menu.life, 10.);
    s.menu.open = true;
    act_at(&mut s, CONFIRM, foot(10.));
    assert_eq!(s.menu.life.pending, Some(deed(0, 10.)));
    act_at(&mut s, BACK, foot(10.));
    assert_eq!(s.menu.life.book, before);
    assert!(!Life::path(&path).exists());
    act_at(&mut s, CONFIRM, foot(10.));
    act_at(&mut s, CONFIRM, foot(10.));
    let mut expected = before;
    expected.people[0].homes[0] = Some([10., 35., 8.]);
    expected.people[0].doors[0] = Some([10., 31., 8.]);
    assert_eq!(s.menu.life.book, expected);
    assert_eq!(Life::load(&path).book, expected);
    fs::remove_file(Life::path(&path)).unwrap();
    fs::remove_dir(root.join("ram-assist")).unwrap();
    fs::remove_dir(root).unwrap();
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
    check(&mut s, foot(0.));
    assert!(s.menu.life.pending.is_none(), "indoor coordinates alone never qualify");
    walk_through(&mut s.menu.life, 0.);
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
    assert!(matches!(options(&l, foot(10.))[0].4, Pick::Do(Action::Home(0))));
    assert!(matches!(options(&l, foot(10.))[3].4, Pick::View(0)));
    assert!(l.review(0, exterior(10.)).is_ok());
    walk_through(&mut l, 10.);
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
    assert_eq!(s.menu.life.sign(0, foot(11.)).0, "leave");
    assert!(!s.menu.life.busy());
    walk_through(&mut s.menu.life, 11.);
    act_at(&mut s, CONFIRM, foot(11.));
    assert!(s.menu.life.busy());
    close_editor(&mut s);
    assert!(!s.menu.life.busy());
    assert_eq!(s.menu.life.book, Book::default());
}

// Isolate both the profile directory and the story mailbox in a child. Each
// test uses its own prefix so their parallel parent runners cannot collide.
fn fitting_test_root(prefix: &str) -> Option<std::path::PathBuf> {
    use std::process::{Command, id};
    const FLAG: &str = "VICE_LIFE_FITTING_CHILD";
    let folder = |pid: u32| std::env::temp_dir().join(format!("{prefix}-{pid}"));
    let Some(parent) = std::env::var(FLAG).ok() else {
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                std::thread::current().name().unwrap(),
                "--nocapture",
            ])
            .env(FLAG, id().to_string())
            .env("LARP_MODS_DIR", folder(id()))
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
        return None;
    };
    let root = folder(parent.parse::<u32>().unwrap());
    fs::create_dir(&root).unwrap();
    Some(root)
}

#[test]
fn finder_locates_exact_store_color_without_wearing() {
    let Some(root) = fitting_test_root("vv-store-find") else { return };
    let path = root.join("settings.ini");
    let config = root.join("protagonist-swap.ini");
    let plugin = root.join("mandy-love.asi");
    let original = "mod = on\nlucia = mandy\nlucia_look = 6\nwardrobe = on\nlucia_clothes = off\n";
    fs::write(&plugin, []).unwrap();
    fs::write(&config, original).unwrap();
    let mut s = state_for(&path);
    s.menu.open = true;
    let profile = s.menu.life.book.clone();
    let release = |s: &mut State| {
        assert!(poll_devices(s, 0, 0, false, false, &[], [0; BACK_PADS]));
    };
    let search = |s: &mut State, query: &str| {
        for vk in std::iter::once(0xbf).chain(query.bytes()) {
            let mask = match vk {
                b'S' => SPAWN_KEY,
                b'P' => PERFORMANCE_KEY,
                b'R' => RAM_KEY,
                _ => 0,
            };
            assert!(poll_devices(s, mask, 0, false, true, &[vk], [0; BACK_PADS]));
            release(s);
            assert!(s.menu.finder.is_some());
            assert_eq!(visor::poll(1, 0, 0).id, 0);
        }
    };
    // Quick picks use a separate path from product/color and never equip
    // a piece on Locate, even if the user holds Enter through the change.
    for (query, mandy, row, detail) in [
        ("MANDY QUICK ANNA REX", true, 0, "Anna Rex Crop Top / Faded Red"),
        ("JASON QUICK CORAL VICE CITY", false, 1, "Vice City T-Shirt / Coral"),
        ("JASON MIDNIGHT MILE", false, 0, "Midnight Mile"),
    ] {
        search(&mut s, query);
        for _ in 0..2 {
            assert!(poll_devices(&mut s, CONFIRM, 0, false, true, &[13], [0; BACK_PADS]));
            assert!(s.menu.finder.is_none() && s.menu.life.page == PageLife::Clothes);
            assert_eq!((s.menu.page, s.menu.cursor[LIFE], s.menu.life.mandy_store), (LIFE, row, mandy));
            let rows = options(&s.menu.life, None);
            assert!(rows[row].1.contains(detail) || rows[row].3.contains(detail));
            assert_eq!(visor::poll(1, 0, 0).id, 0);
        }
        release(&mut s);
        assert_eq!(fs::read_to_string(&config).unwrap(), original);
    }
    // Enter from Find only highlights the set. A held key must not copy it
    // into the fitting tray, let alone send the newly focused wear action.
    for (mandy, query) in [(true, "MANDY PALM COVE"), (false, "JASON PALM COVE")] {
        search(&mut s, query);
        for _ in 0..2 {
            assert!(poll_devices(&mut s, CONFIRM, 0, false, true, &[13], [0; BACK_PADS]));
            assert!(s.menu.finder.is_none() && s.menu.life.page == PageLife::Store);
            assert_eq!((s.menu.page, s.menu.cursor[LIFE], s.menu.life.mandy_store), (LIFE, 12, mandy));
            let rows = options(&s.menu.life, None);
            assert_eq!(rows[12].1, "< Palm Cove >");
            assert!(rows[12].3.contains("Hawaiian Shirt / Teal Palms"));
            assert_eq!(visor::poll(1, 0, 0).id, 0);
        }
        release(&mut s);
        for _ in 0..2 {
            assert!(poll_devices(&mut s, CONFIRM, 0, false, true, &[13], [0; BACK_PADS]));
            assert_eq!(s.menu.cursor[LIFE], shop::OUTFIT);
            assert!(options(&s.menu.life, None)[shop::OUTFIT].3.contains("Hawaiian Shirt / Teal Palms"));
            assert_eq!(visor::poll(1, 0, 0).id, 0);
        }
        release(&mut s);
        assert_eq!(fs::read_to_string(&config).unwrap(), original);
    }
    for (mandy, query, product, color, op, id) in [
        (true, "MANDY 247 BIG CHUG LIGHT PINK", "247 Big Chug T-Shirt", "Light Pink", 62, 0xC289_6A70u64),
        (false, "JASON CHRONOGRAPH GUNMETAL", "Triple Chronograph Watch", "Gunmetal Chainlink", 57, 0x79EE_EBD3),
    ] {
        search(&mut s, query);
        let press = |s: &mut State, button| {
            if mandy {
                let vk = if button == PIN { b'F' } else { 13 };
                assert!(poll_devices(s, button, 0, false, true, &[vk], [0; BACK_PADS]));
            } else {
                assert!(poll_devices(s, 0, button, true, true, &[], [0; BACK_PADS]));
            }
        };
        // Enter or Cross locates the row. Holding it across the transition
        // cannot move to Color, trigger a check or submit a wear request.
        for _ in 0..2 {
            press(&mut s, CONFIRM);
            assert!(s.menu.finder.is_none() && s.menu.life.page == PageLife::Store);
            assert_eq!((s.menu.page, s.menu.cursor[LIFE], s.menu.life.mandy_store), (LIFE, 1, mandy));
            assert_eq!(visor::poll(1, 0, 0).id, 0);
        }
        release(&mut s);
        let rows = options(&s.menu.life, None);
        assert_eq!(rows[1].1, product);
        assert_eq!(rows[2].1, color);
        for row in [2, 3] {
            press(&mut s, CONFIRM);
            release(&mut s);
            assert_eq!(s.menu.cursor[LIFE], row);
            assert_eq!(visor::poll(1, 0, 0).id, 0);
        }
        for (button, flags) in [(PIN, 2), (CONFIRM, 0)] {
            press(&mut s, button);
            release(&mut s);
            let req = visor::poll(1, 0, 0);
            assert_eq!((req.op, req.value, req.flags, req.reserved), (op, id, flags, 0));
            assert_eq!(visor::poll(1, req.id, 1).id, 0);
        }
        assert!(poll_devices(&mut s, 0, PAD_BACK, true, true, &[], [0; BACK_PADS]));
        release(&mut s);
        assert!(s.menu.life.page == PageLife::Clothes);
        assert_eq!(s.menu.cursor[LIFE], clothes::STORE_ROW - usize::from(mandy));
        assert_eq!(fs::read_to_string(&config).unwrap(), original);
    }
    // The result became stale while the user was typing. Recheck the
    // profile on Locate and leave the original page and cursor alone.
    search(&mut s, "MANDY 247 BIG CHUG LIGHT PINK");
    fs::write(&config, "mod = off\nlucia = mandy\n").unwrap();
    assert!(!focus_styled(&mut s, true, 0));
    assert!(poll_devices(&mut s, CONFIRM, 0, false, true, &[13], [0; BACK_PADS]));
    release(&mut s);
    assert!(s.menu.finder.is_none() && s.menu.life.page == PageLife::Clothes);
    assert_eq!(s.menu.cursor[LIFE], clothes::STORE_ROW);
    assert!(s.menu.note.as_deref().unwrap().contains("changed"));
    assert_eq!(visor::poll(1, 0, 0).id, 0);
    assert_eq!(s.menu.life.book, profile);
    assert!(!Life::path(&path).exists());
    fs::remove_file(plugin).unwrap();
    fs::remove_file(config).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn life_fitting_room_undo_keep_and_failed_save() {
    let Some(root) = fitting_test_root("vv-fitting") else { return };
    let config = root.join("protagonist-swap.ini");
    let plugin = root.join("mandy-love.asi");
    let path = root.join("settings.ini");
    let file = Life::path(&path);
    let original = "mod = on\nlucia = mandy\nlucia_look = 6\nwardrobe = on\nlucia_clothes = off\n";
    fs::write(&plugin, []).unwrap();
    fs::write(&config, original).unwrap();
    // This child already has its own mod directory and story mailbox.
    check_mandy_gear_review(&path, &config, original);
    check_mandy_clothes(&path, &config, original);
    check_extended_store(&path, &config, original);
    check_saved_outfits(&path);
    assert_eq!(fs::read_to_string(&config).unwrap(), original);
    let mut s = state_for(&path);
    s.menu.page = LIFE;
    let keys = |s: &mut State, buttons: &[u32]| {
        for &b in buttons {
            act_on(s, b)
        }
    };
    keys(&mut s, &[DOWN, CONFIRM, CONFIRM, UP, RIGHT]); // Create a character follows Change clothes.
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

// Exercise the shortcut in the isolated Mandy fixture. Opening and
// canceling Player must leave the profile and both outfit previews alone.
fn check_mandy_gear_review(path: &Path, config: &Path, original: &str) {
    let fixed = original.replace("wardrobe = on", "wardrobe = off");
    fs::write(config, &fixed).unwrap();
    let mut s = state_for(path);
    s.menu.open = true;
    s.menu.page = LIFE;
    let press = |s: &mut State, button| {
        assert!(poll_devices(s, 0, button, false, true, &[], [0; BACK_PADS]));
        assert!(poll_devices(s, 0, 0, false, false, &[], [0; BACK_PADS]));
        assert_eq!(visor::poll(1, 0, 0).id, 0);
    };
    press(&mut s, PIN);
    assert_eq!(s.menu.life.clothes_title(), "Mandy store clothes   /   Fixed outfit");
    let previews = s.menu.life.clothes;
    press(&mut s, PIN);
    assert_eq!(s.menu.note.as_deref(), Some("Go to Life > Change clothes and press RT to review Own + game gear."));
    press(&mut s, PAD_BACK);
    assert!(s.menu.life.page == PageLife::Today);
    assert_eq!(s.menu.cursor[LIFE], 0);
    for action in [PAD_BACK, CONFIRM] {
        s.menu.page = LIFE;
        press(&mut s, STUDIO_KEY);
        assert!(s.menu.page == PLAYER && s.menu.spawn.busy());
        assert_eq!(fs::read_to_string(config).unwrap(), fixed);
        press(&mut s, action);
        if action == PAD_BACK {
            assert_eq!(fs::read_to_string(config).unwrap(), fixed);
            assert_eq!(s.menu.life.mandy_wear, Some("Fixed outfit"));
        }
    }
    assert_eq!(fs::read_to_string(config).unwrap(), original);
    assert_eq!(s.menu.life.mandy_wear, Some("Own + game gear"));
    assert_eq!(s.menu.life.clothes, previews);
    s.menu.page = LIFE;
    press(&mut s, PIN);
    assert_eq!(s.menu.life.clothes_title(), "Mandy store clothes   /   Own + game gear");
}

#[test]
fn mandy_gear_hints_match_the_active_device_and_fit_the_note_row() {
    use prompts::Device;
    for (device, key) in [(Device::Keyboard, "V"), (Device::Xbox, "RT"), (Device::PlayStation, "R2")] {
        let note = mandy_gear_hint(device);
        assert!(note.contains(&format!("Life > Change clothes and press {key} to review Own + game gear")));
        assert!(note.len() <= usize::from(COLUMNS - 2));
    }
}

// Run through the real input edges in the isolated fitting child. The mock
// mailbox must stay empty after every browse, roll, edit or search input.
fn check_extended_store(path: &Path, config: &Path, original: &str) {
    let slots = path.with_file_name("ram-assist").join("vice-store-outfits.txt");
    let quick_file = slots.with_file_name("vice-outfits.txt");
    let mut s = state_for(path);
    s.menu.open = true;
    s.menu.page = LIFE;
    let before = s.menu.life.book.clone();
    for (mandy, op, piece, outfit) in [
        (false, 57, 0xC04C_0DECu64, 0x4D01_0001_0378_04B6u64),
        (true, 62, 0xC289_6A70, 0x4D02_0001_0285_036C),
    ] {
        let pad = |s: &mut State, button| {
            assert!(poll_devices(s, 0, button, mandy, true, &[], [0; BACK_PADS]));
            assert!(poll_devices(s, 0, 0, mandy, false, &[], [0; BACK_PADS]));
        };
        let browse = |s: &mut State, buttons: &[u32]| {
            for &button in buttons {
                pad(s, button);
                assert_eq!(visor::poll(1, 0, 0).id, 0, "browse button {button}");
            }
        };
        let request = |s: &mut State, button, flags, reply| {
            pad(s, button);
            let req = visor::poll(1, 0, 0);
            assert_ne!(req.id, 0);
            assert_eq!((req.op, req.flags, req.reserved), (op, flags, 0));
            assert_eq!(visor::poll(1, req.id, reply).id, 0);
            assert_eq!(visor::poll(1, 0, 0).id, 0);
            req.value
        };
        // Settle any copy check before pressing A. An outstanding request
        // must not be what prevents a live wear while Y remains down.
        let hold_y = |s: &mut State, check| {
            assert!(poll_devices(s, 0, PIN, mandy, true, &[], [0; BACK_PADS]));
            let req = visor::poll(1, 0, 0);
            if let Some(flags) = check {
                assert_ne!(req.id, 0);
                assert_eq!((req.op, req.flags, req.reserved), (op, flags, 0));
                assert_eq!(visor::poll(1, req.id, 1).id, 0);
            } else {
                assert_eq!(req.id, 0);
                assert_eq!(s.menu.cursor[LIFE], shop::OUTFIT);
            }
            for held in [PIN | CONFIRM, CONFIRM, 0] {
                assert!(poll_devices(s, 0, held, mandy, held != 0, &[], [0; BACK_PADS]));
                if held == (PIN | CONFIRM) {
                    assert_eq!(s.menu.note.as_deref(), Some(RELEASE_CHECK));
                }
                assert_eq!(visor::poll(1, 0, 0).id, 0);
            }
            req.value
        };
        // Jason enters from Today. From his store shortcut, one Down opens
        // Mandy's independent quick wardrobe, then three Up reaches her shop.
        if mandy { browse(&mut s, &[DOWN]); }
        browse(&mut s, &[CONFIRM]);
        assert!(s.menu.life.page == PageLife::Clothes);
        assert_eq!(s.menu.life.mandy_store, mandy);
        let quick = s.menu.life.clothes;
        if !mandy { browse(&mut s, &[DOWN]); }
        let top = &options(&s.menu.life, None)[s.menu.cursor[LIFE]];
        let Pick::Dress(id, _) = top.4 else { panic!("missing Quick top") };
        assert!(keys(&s, true).contains("Y Check") && keys(&s, false).contains("F Check"));
        assert_eq!(request(&mut s, PIN | CONFIRM, 2, 74), u64::from(id));
        assert!(visor::status().contains("refused"));
        assert_eq!(hold_y(&mut s, Some(2)), u64::from(id));
        assert!(visor::status().contains("unchanged"));
        browse(&mut s, &[DOWN; 4]);
        assert_eq!(s.menu.cursor[LIFE], clothes::MIX_ROW - usize::from(mandy));
        hold_y(&mut s, Some(1));
        browse(&mut s, &[UP; 4]);
        assert_eq!(s.menu.life.clothes, quick);
        if !mandy { browse(&mut s, &[UP]); }
        browse(&mut s, &[UP, UP, UP, CONFIRM]);
        assert!(s.menu.life.page == PageLife::Store);
        let title = s.menu.life.clothes_title();
        assert_eq!(title.contains("Own + game gear"), mandy);
        assert!(title.len() < 65);
        let rows = options(&s.menu.life, None);
        assert_eq!(rows.len(), 14);
        assert_eq!(rows[1].1, "247 Big Chug T-Shirt");
        assert_eq!(rows[2].1, "Light Pink");
        assert_eq!(rows[12].0, "Styled outfits");
        assert_eq!(rows[13].0, "Restore starting outfit");
        assert!(!focus_styled(&mut s, mandy, styled_names().count()));
        browse(&mut s, &[UP, UP, LEFT, RIGHT]);
        // Styled outfits previews the set and focuses Wear outfit while
        // Y is down. Only a separate press after release may wear it.
        hold_y(&mut s, None);
        assert_eq!(s.menu.cursor[LIFE], shop::OUTFIT);
        let palm = hold_y(&mut s, Some(1));
        browse(&mut s, &[DOWN, DOWN, CONFIRM]);
        assert_eq!(s.menu.cursor[LIFE], shop::OUTFIT);
        let picker = store::Picker::new(mandy);
        let ids = picker.pieces([(palm >> 32) as u16, (palm >> 16) as u16, palm as u16]).unwrap();
        assert_eq!(ids.map(|part| part.id), if mandy {
            [0xBB24_0803, 0x7A7F_5A24, 0x6310_B740]
        } else {
            [0x54DD_B8BE, 0x1DEC_ACF2, 0x7BA2_CEA2]
        });
        assert_eq!(request(&mut s, CONFIRM, 0, 1), palm);
        browse(&mut s, &[DOWN, DOWN, DOWN, DOWN]);
        assert_eq!(s.menu.cursor[LIFE], 0);
        browse(&mut s, &[RIGHT, LEFT, CONFIRM]);
        assert!(keys(&s, true).contains("RT Skip 10"));
        browse(&mut s, &[STUDIO_KEY, LEFT | STUDIO_KEY, CONFIRM, RIGHT, LEFT, CONFIRM]);
        assert_eq!(s.menu.cursor[LIFE], 3);
        assert!(keys(&s, true).contains("Y Check"));

        // Searching over Wear must neither leak a button nor lose the cursor.
        for vk in [0xbf, b'S', b'T', b'O', b'R', b'E'] {
            assert!(poll_devices(&mut s, 0, 0, false, true, &[vk], [0; BACK_PADS]));
            assert!(poll_devices(&mut s, 0, 0, false, false, &[], [0; BACK_PADS]));
            assert!(s.menu.finder.is_some());
            assert_eq!(visor::poll(1, 0, 0).id, 0);
        }
        browse(&mut s, &[DOWN, PAD_BACK]);
        assert!(s.menu.finder.is_none() && s.menu.life.page == PageLife::Store);
        assert_eq!(s.menu.cursor[LIFE], 3);
        assert_eq!(request(&mut s, PIN | CONFIRM, 2, 74), piece);
        assert!(visor::status().contains("refused"));
        assert_eq!(hold_y(&mut s, Some(2)), piece);
        assert!(visor::status().contains("unchanged"));
        assert_eq!(request(&mut s, CONFIRM, 0, 1), piece);

        // Add the first shirt, first bottoms and first shoes to the tray.
        // Each slot returns to the browser at its exact product and color.
        browse(&mut s, &[DOWN, CONFIRM]);
        assert_eq!(s.menu.cursor[LIFE], 7);
        for slot in [8, 9] {
            browse(&mut s, &[CONFIRM, UP, RIGHT]);
            if slot == 8 { browse(&mut s, &[RIGHT]); }
            browse(&mut s, &[DOWN, DOWN, DOWN, DOWN, CONFIRM]);
            assert_eq!(s.menu.cursor[LIFE], slot);
        }
        browse(&mut s, &[DOWN]);
        assert_eq!(request(&mut s, PIN | CONFIRM, 1, 1), outfit);
        assert_eq!(request(&mut s, CONFIRM, 0, 1), outfit);
        browse(&mut s, &[DOWN, CONFIRM]);
        assert_eq!(s.menu.cursor[LIFE], 10);
        let rolled = request(&mut s, PIN, 1, 1);
        assert_eq!(rolled >> 48, outfit >> 48);
        let picker = store::Picker::new(mandy);
        let rows = options(&s.menu.life, None);
        for (i, shift) in [32, 16, 0].into_iter().enumerate() {
            let key = (rolled >> shift) as u16;
            assert_ne!(key, (outfit >> shift) as u16);
            let part = picker.lookup(key).unwrap();
            assert!(rows[7 + i].3.starts_with(&format!("{} / {}.", part.product, part.color)));
        }
        assert_eq!(request(&mut s, CONFIRM, 0, 1), rolled);
        browse(&mut s, &[UP, LEFT, DOWN]);
        let edited = request(&mut s, PIN, 1, 1);
        assert_eq!(edited >> 16, rolled >> 16);
        assert_ne!(edited as u16, rolled as u16);

        // Saving, cancelling a replacement and recalling are entirely local.
        // A trigger plus Wear must open the slots without submitting a wear.
        assert!(keys(&s, true).contains("RT Saved outfits"));
        assert!(keys(&s, false).contains("V saved outfits"));
        let previous = fs::read_to_string(&slots).ok();
        browse(&mut s, &[STUDIO_KEY | PIN | CONFIRM]);
        let empty = options(&s.menu.life, None);
        assert!(s.menu.life.page == PageLife::SavedOutfits && s.menu.life.outfits.expanded());
        assert_eq!(empty.len(), 6);
        assert!(empty.iter().all(|row| row.1 == "Empty"));
        let parts = picker.pieces([(edited >> 32) as u16, (edited >> 16) as u16, edited as u16]).unwrap();
        for part in parts {
            assert!(empty[0].3.contains(&format!("{} / {}", part.product, part.color)));
        }
        browse(&mut s, &[PIN | CONFIRM, PIN | CONFIRM, STUDIO_KEY | CONFIRM]);
        assert!(s.menu.life.busy());
        assert!(!focus_store(&mut s, !mandy, 1));
        assert!(!focus_styled(&mut s, !mandy, 0));
        assert_eq!(fs::read_to_string(&slots).ok(), previous);
        browse(&mut s, &[PAD_BACK, CONFIRM, CONFIRM]);
        assert!(!s.menu.life.busy());
        let saved = fs::read_to_string(&slots).unwrap();
        let hashes = parts.map(|piece| format!("{:08X}", piece.id)).join(" ");
        assert_eq!(saved.lines().nth(if mandy { 7 } else { 1 }), Some(hashes.as_str()));
        if let Some(jason) = previous {
            assert_eq!(saved.lines().nth(1), jason.lines().nth(1));
        }
        assert!(!quick_file.exists());
        browse(&mut s, &[PAD_BACK]);
        assert!(s.menu.life.page == PageLife::Store && s.menu.cursor[LIFE] == 10);
        browse(&mut s, &[DOWN, CONFIRM, STUDIO_KEY, PIN | CONFIRM]);
        assert_eq!(options(&s.menu.life, None)[0].1, "Replace Slot 1?");
        // The pad router masks RT while a confirmation is open. Its A must
        // not count as a standalone press, including on occupied slots.
        browse(&mut s, &[STUDIO_KEY | CONFIRM]);
        assert_eq!(s.menu.life.pending, Some(Action::SaveMix(0)));
        assert_eq!(fs::read_to_string(&slots).unwrap(), saved);
        browse(&mut s, &[PAD_BACK, CONFIRM]);
        assert!(s.menu.life.page == PageLife::Store && s.menu.cursor[LIFE] == 10);
        assert_eq!(request(&mut s, PIN, 1, 1), edited);
        assert_eq!(fs::read_to_string(&slots).unwrap(), saved);

        // Reopen via Find on a fresh menu, preserving exact color and the
        // quick wardrobe's Back path. Loading a saved mix never sends it.
        let mut fresh = state_for(path);
        fresh.menu.open = true;
        assert!(!focus_store(&mut fresh, mandy, 0));
        let (key, _, product, color) = store_matches(mandy).last().unwrap();
        assert!(focus_store(&mut fresh, mandy, key));
        assert_eq!(fresh.menu.cursor[LIFE], 1);
        assert!(options(&fresh.menu.life, None)[1].3.contains(&format!("{product} / {color}.")));
        assert_eq!(visor::poll(1, 0, 0).id, 0);
        browse(&mut fresh, &[UP, UP, UP, UP, UP, STUDIO_KEY, CONFIRM]);
        assert_eq!(request(&mut fresh, PIN, 1, 1), edited);
        browse(&mut fresh, &[DOWN, CONFIRM]);
        let replacement = request(&mut fresh, PIN, 1, 1);
        browse(&mut fresh, &[STUDIO_KEY]);
        // Start the review with Y, keep Y down while pressing A, then
        // release Y before A. Only a new A press after neutral may save.
        for held in [PIN, PIN | CONFIRM, CONFIRM, 0] {
            assert!(poll_devices(&mut fresh, 0, held, mandy, held != 0, &[], [0; BACK_PADS]));
            assert_eq!(fresh.menu.life.pending, Some(Action::SaveMix(0)));
            assert_eq!(fs::read_to_string(&slots).unwrap(), saved);
            assert_eq!(visor::poll(1, 0, 0).id, 0);
        }
        browse(&mut fresh, &[CONFIRM]);
        assert!(!fresh.menu.life.busy());
        let changed = fs::read_to_string(&slots).unwrap();
        assert_ne!(saved, changed);
        browse(&mut fresh, &[CONFIRM]);
        assert_eq!(request(&mut fresh, PIN, 1, 1), replacement);
        browse(&mut fresh, &[STUDIO_KEY, DOWN, PIN]);
        fs::write(&slots, &saved).unwrap();
        browse(&mut fresh, &[CONFIRM]);
        assert!(fresh.menu.note.as_deref().unwrap().contains("changed"));
        assert_eq!(fs::read_to_string(&slots).unwrap(), saved);
        assert_eq!(options(&fresh.menu.life, None)[1].1, "Empty");
        assert_eq!(s.menu.life.clothes, quick);

        browse(&mut s, &[DOWN, DOWN, DOWN, PIN]);
        assert_eq!(request(&mut s, CONFIRM, 0, 1), 0);
        browse(&mut s, &[UP, UP, UP, UP, CONFIRM]);
        let shoe = picker.lookup(edited as u16).unwrap();
        assert!(options(&s.menu.life, None)[1].3.contains(&format!("{} / {}.", shoe.product, shoe.color)));

        // Hats stay outside the outfit. Both shuffle commands are previews.
        browse(&mut s, &[UP, RIGHT, DOWN, DOWN, DOWN, DOWN, CONFIRM]);
        assert_eq!(s.menu.cursor[LIFE], 3);
        browse(&mut s, &[DOWN, DOWN, CONFIRM]);
        assert_eq!(options(&s.menu.life, None)[0].1, "< Hats >");
        browse(&mut s, &[DOWN, DOWN, DOWN, DOWN, DOWN, CONFIRM, CONFIRM, CONFIRM]);
        assert_eq!(s.menu.cursor[LIFE], 3);
        if mandy {
            fs::write(config, original.replace("wardrobe = on", "wardrobe = off")).unwrap();
            browse(&mut s, &[PIN, CONFIRM]);
            assert_eq!(s.menu.note.as_deref(), Some("Go to Life > Change clothes and press R2 to review Own + game gear."));
            assert!(s.menu.life.clothes_title().ends_with("Fixed outfit"));
            fs::write(config, original).unwrap();
        }
        browse(&mut s, &[PAD_BACK]);
        assert!(s.menu.life.page == PageLife::Clothes);
        assert_eq!(s.menu.cursor[LIFE], clothes::STORE_ROW - usize::from(mandy));
        assert_eq!(s.menu.life.clothes, quick);
        assert_eq!(fs::read_to_string(config).unwrap(), original);
        if mandy {
            browse(&mut s, &[CONFIRM, UP, UP, UP, UP]);
            assert_eq!(s.menu.cursor[LIFE], 10);
            assert_eq!(request(&mut s, PIN, 1, 1), edited);
            fs::write(config, original.replace("mod = on", "mod = off")).unwrap();
            browse(&mut s, &[CONFIRM]);
            assert!(s.menu.life.page == PageLife::Today && !s.menu.life.mandy);
            assert!(s.menu.note.as_deref().unwrap().contains("Mandy Love is off"));
            assert!(!focus_store(&mut s, mandy, 1));
            fs::write(config, original).unwrap();
        }
    }
    fs::remove_file(slots).unwrap();
    assert_eq!(s.menu.life.book, before);
    assert!(!Life::path(path).exists());
}

fn check_saved_outfits(path: &Path) {
    let file = path.with_file_name("ram-assist").join("vice-outfits.txt");
    let mut s = state_for(path);
    let press = |s: &mut State, buttons: &[u32]| {
        for &button in buttons {
            act_on(s, button);
            assert_eq!(visor::poll(1, 0, 0).id, 0);
        }
    };
    // Named looks use their three catalog keys, even for older preset IDs.
    open_jason_clothes(&mut s);
    assert!(keys(&s, true).contains("RT Saved outfits"));
    press(&mut s, &[RIGHT, STUDIO_KEY | CONFIRM]);
    assert!(s.menu.life.page == PageLife::SavedOutfits);
    assert_eq!(options(&s.menu.life, None).len(), 6);
    press(&mut s, &[PIN | CONFIRM]);
    assert!(s.menu.life.busy() && !file.exists());
    press(&mut s, &[BACK, PIN, CONFIRM]);
    let first = fs::read_to_string(&file).unwrap();
    assert_eq!(first.lines().nth(1), Some("12 14 27"));
    press(&mut s, &[BACK]);
    assert_eq!(s.menu.cursor[LIFE], 0);
    // A different manual mix can replace the slot only after review.
    press(&mut s, &[DOWN, DOWN, DOWN, DOWN, RIGHT, DOWN, STUDIO_KEY, PIN]);
    assert!(options(&s.menu.life, None)[0].3.contains("Replace Slot 1"));
    assert_eq!(fs::read_to_string(&file).unwrap(), first);
    press(&mut s, &[BACK, CONFIRM]);
    assert_eq!(s.menu.cursor[LIFE], clothes::MIX_ROW);
    assert_eq!(s.menu.life.clothes[0].choices[4], 1);
    assert!(options(&s.menu.life, None)[5].4 == Pick::Dress(0x4A0C_0E1B, "your three-piece mix"));
    press(&mut s, &[UP, UP, UP, UP, RIGHT, DOWN, DOWN, DOWN, DOWN, STUDIO_KEY, PIN, CONFIRM]);
    let edited = fs::read_to_string(&file).unwrap();
    assert_ne!(edited, first);
    let jason = s.menu.life.clothes[0];
    open_mandy_clothes(&mut s);
    press(&mut s, &[UP, RIGHT]);
    let roll = s.menu.life.clothes[1].random.unwrap();
    press(&mut s, &[STUDIO_KEY]);
    assert!(options(&s.menu.life, None).iter().all(|r| r.1 == "Empty"));
    press(&mut s, &[PIN, CONFIRM, BACK]);
    assert_eq!(s.menu.cursor[LIFE], clothes::RANDOM_ROW - 1);
    assert_eq!(s.menu.life.clothes[0], jason);
    let both = fs::read_to_string(&file).unwrap();
    assert_eq!(both.lines().nth(1), edited.lines().nth(1));
    assert_ne!(both.lines().nth(7), Some("-"));
    // Reopen from a clean menu. Preview is separate from wear and shuffle.
    let mut s = state_for(path);
    open_mandy_clothes(&mut s);
    let before = s.menu.life.clothes[1].random;
    press(&mut s, &[UP, STUDIO_KEY, CONFIRM]);
    assert_eq!(s.menu.cursor[LIFE], clothes::MIX_ROW - 1);
    assert_eq!(s.menu.life.clothes[1].choices[1..=3], roll);
    assert_eq!(s.menu.life.clothes[1].random, before);
    assert!(!Life::path(path).exists());
    // A newer local edit wins, even between review and confirm.
    press(&mut s, &[STUDIO_KEY, DOWN, PIN]);
    fs::write(&file, &first).unwrap();
    press(&mut s, &[CONFIRM]);
    assert!(s.menu.note.as_deref().unwrap().contains("changed"));
    assert_eq!(fs::read_to_string(&file).unwrap(), first);
    assert_eq!(options(&s.menu.life, None)[1].1, "Empty");
    fs::write(&file, "future version").unwrap();
    press(&mut s, &[BACK, STUDIO_KEY]);
    assert!(s.menu.life.page == PageLife::Clothes);
    assert_eq!(fs::read_to_string(&file).unwrap(), "future version");
    fs::remove_file(file).unwrap();
}

fn check_mandy_clothes(path: &Path, config: &Path, original: &str) {
    let mut s = state_for(path);
    s.menu.page = LIFE;
    let before = s.menu.life.book.clone();
    let main = options(&s.menu.life, None);
    assert_eq!((main[0].0, main[0].1.as_str()), ("Change clothes", "Jason & Mandy"));
    assert_eq!(main[1].0, "Create a character");
    assert!(!main.iter().any(|r| r.4 == Pick::Do(Action::Wardrobe)));
    assert!(keys(&s, false).contains("Enter Jason   F Mandy"));
    assert!(keys(&s, true).contains("A Jason   Y Mandy"));
    let hint = prompts::Device::PlayStation.help(&main[0].3);
    assert!(hint.contains("Triangle") && hint.contains("R2") && wrap(&hint, 74).len() <= 3);
    act_on(&mut s, STUDIO_KEY);
    assert_eq!(s.menu.page, PLAYER);
    assert!(s.menu.spawn.busy());
    act_on(&mut s, BACK);
    assert!(!s.menu.spawn.busy());
    assert_eq!(fs::read_to_string(config).unwrap(), original);
    s.menu.page = LIFE;
    for button in [PIN, PIN | CONFIRM] {
        act_on(&mut s, button);
        assert!(s.menu.life.page == PageLife::Clothes && s.menu.life.mandy_store);
        assert_eq!(s.menu.cursor[LIFE], 0);
        assert_eq!(visor::poll(1, 0, 0).id, 0);
        act_on(&mut s, BACK);
        assert!(s.menu.life.page == PageLife::Today);
        assert_eq!(s.menu.cursor[LIFE], 0);
        assert_eq!(fs::read_to_string(config).unwrap(), original);
    }
    assert_eq!(visor::poll(1, 0, 0).id, 0);
    act_on(&mut s, CONFIRM);
    assert!(s.menu.life.page == PageLife::Clothes);
    assert!(!s.menu.life.mandy_store);
    let menu = options(&s.menu.life, None);
    assert_eq!(menu.iter().map(|r| r.0).collect::<Vec<_>>(), [
        "Jason's outfit", "Tops", "Bottoms", "Shoes", "Extras", "Wear my mix", "Restore starting outfit", "Mandy's outfits", "More store items", "Mandy store clothes", "Random outfit",
    ]);
    for row in &menu {
        assert!(row.1.len() <= 25 && wrap(&row.3, 74).len() <= 3);
    }
    // One Up reaches the random preview. Shuffling never equips pieces or
    // changes the preset or manual mix. Checking cannot advance the roll.
    assert!(menu[7].3.contains("Shuffle Mandy outfit"));
    act_on(&mut s, UP);
    assert_eq!(s.menu.cursor[LIFE], clothes::RANDOM_ROW);
    assert!(keys(&s, false).contains("Left/Right shuffle"));
    assert!(keys(&s, true).contains("Y Check   A Wear"));
    let mut last_roll = s.menu.life.clothes[0].random.unwrap();
    for key in [RIGHT, LEFT] {
        act_on(&mut s, key);
        let roll = s.menu.life.clothes[0].random.unwrap();
        assert!((0..3).all(|i| last_roll[i] != roll[i]));
        assert_eq!(visor::poll(1, 0, 0).id, 0);
        let preview = options(&s.menu.life, None);
        let Pick::Dress(id, _) = preview[clothes::RANDOM_ROW].4 else { panic!("missing preview") };
        assert_eq!(id >> 24, 0x4A);
        for (button, flags) in [(PIN | CONFIRM, 1), (CONFIRM, 0)] {
            act_on(&mut s, button);
            let req = visor::poll(1, 0, 0);
            assert_eq!((req.op, req.value, req.flags, req.reserved), (57, u64::from(id), flags, 0));
            assert_eq!(visor::poll(1, req.id, 1).id, 0);
            assert_eq!(s.menu.life.clothes[0].random, Some(roll));
            assert_eq!(s.menu.life.clothes[0].choices, clothes::Choices::default());
            assert_eq!(fs::read_to_string(config).unwrap(), original);
        }
        last_roll = roll;
    }
    act_on(&mut s, DOWN);
    assert_eq!(s.menu.cursor[LIFE], 0);
    check_mandy_store(&mut s, config, original);
    // One step back reaches the newest outfit. Checking it must leave the
    // original look, independent mix, and Mandy settings alone.
    assert!(keys(&s, false).contains("F Check") && keys(&s, true).contains("Y Check"));
    act_on(&mut s, LEFT);
    let last = options(&s.menu.life, None);
    assert_eq!(last[0].1, "< Sunset Cruise >");
    assert!(last[0].3.contains("Black Palm Shirt, Olive Chinos, White Sneakers"));
    assert_eq!(visor::poll(1, 0, 0).id, 0);
    for (button, flags) in [(PIN | CONFIRM, 1), (CONFIRM, 0)] {
        act_on(&mut s, button);
        let req = visor::poll(1, 0, 0);
        assert_eq!((req.op, req.value, req.flags, req.reserved), (57, 0x4A06_1019, flags, 0));
        assert_eq!(visor::poll(1, req.id, 1).id, 0);
        assert_eq!(s.menu.life.clothes[0].choices, [35, 0, 0, 0, 0]);
        assert_eq!(fs::read_to_string(config).unwrap(), original);
    }
    act_on(&mut s, RIGHT);
    for (row, key) in [RIGHT, LEFT, RIGHT, LEFT, RIGHT].into_iter().enumerate() {
        act_on(&mut s, key);
        assert_eq!((s.menu.page, s.menu.cursor[LIFE]), (LIFE, row));
        let line = &options(&s.menu.life, None)[row];
        let Pick::Dress(id, label) = line.4 else { panic!("missing Jason item") };
        assert_ne!(id, 0);
        assert_ne!(line.1, menu[row].1);
        act_on(&mut s, PIN);
        if row == 0 {
            // Pit Lane still wears via the original ID. Only its check
            // uses the mix representation, even if the plugin rejects it.
            assert_eq!(id, 0x102);
            let req = visor::poll(1, 0, 0);
            assert_eq!((req.op, req.value, req.flags), (57, 0x4A0C_0E1B, 1));
            assert_eq!(visor::poll(1, req.id, 5).id, 0);
            assert!(visor::status().contains("unavailable"));
        } else {
            let req = visor::poll(1, 0, 0);
            assert_eq!((req.op, req.value, req.flags, req.reserved), (57, u64::from(id), 2, 0));
            assert_eq!(visor::poll(1, req.id, 5).id, 0);
            assert!(visor::status().contains("matching"));
        }
        assert_eq!(visor::poll(1, 0, 0).id, 0);
        act_on(&mut s, CONFIRM);
        let request = visor::poll(1, 0, 0);
        assert_eq!((request.op, request.value, request.flags, request.reserved), (57, u64::from(id), 0, 0));
        assert_eq!(visor::poll(1, request.id, 1).id, 0);
        assert!(s.menu.note.is_none() && visor::status().contains(label));
        act_on(&mut s, DOWN);
    }
    // The preset and the accessory both changed, but only these three
    // independent selections should appear in the mix.
    let mixed = options(&s.menu.life, None);
    assert!(mixed[5].3.starts_with("Red Racing Jacket + Slim Black Jeans + Black Slides."));
    assert!(mixed[5].3.contains("Keeps the shirt underneath."));
    act_on(&mut s, LEFT);
    assert_eq!(visor::poll(1, 0, 0).id, 0);
    assert!(keys(&s, false).contains("F Check my mix"));
    assert!(keys(&s, true).contains("Y Check my mix"));
    let choices = s.menu.life.clothes;
    // Old plugins reject nonzero flags. No fallback, double press or
    // simultaneous input can silently turn a check into a wear request.
    for (button, code, hint) in [(PIN, 5, "unavailable"), (PIN | CONFIRM, 1, "on a copy")] {
        act_on(&mut s, button);
        let check = visor::poll(1, 0, 0);
        assert_eq!((check.op, check.value, check.flags, check.reserved), (57, 0x4A0C_0E24, 1, 0));
        assert_eq!(visor::poll(1, check.id, code).id, 0);
        assert!(visor::status().contains(hint));
        assert_eq!(visor::poll(1, 0, 0).id, 0);
        assert_eq!((s.menu.cursor[LIFE], s.menu.life.clothes), (5, choices));
        assert_eq!(fs::read_to_string(config).unwrap(), original);
    }
    act_on(&mut s, CONFIRM);
    let mix = visor::poll(1, 0, 0);
    assert_eq!((mix.op, mix.value, mix.flags, mix.reserved), (57, 0x4A0C_0E24, 0, 0));
    assert_eq!(visor::poll(1, mix.id, 1).id, 0);
    act_on(&mut s, DOWN);
    assert!(!keys(&s, true).contains("Check my mix"));
    act_on(&mut s, PIN);
    assert_eq!(visor::poll(1, 0, 0).id, 0);
    act_on(&mut s, CONFIRM);
    let restore = visor::poll(1, 0, 0);
    assert_eq!((restore.op, restore.value, restore.flags, restore.reserved), (57, 0, 0, 0));
    assert_eq!(visor::poll(1, restore.id, 73).id, 0);
    assert!(visor::status().contains("No starting outfit"));
    act_on(&mut s, DOWN);
    act_on(&mut s, CONFIRM);
    assert_eq!(s.menu.page, PLAYER);
    assert_eq!(s.menu.cursor[PLAYER], spawn::wardrobe_index(&s.menu.spawn));
    assert_eq!(visor::poll(1, 0, 0).id, 0);
    // The store shortcut follows Mandy's three collections.
    for _ in 0..6 { act_on(&mut s, DOWN); }
    act_on(&mut s, CONFIRM);
    assert!(s.menu.life.mandy_store && s.menu.life.page == PageLife::Clothes);
    assert_eq!((s.menu.page, s.menu.cursor[LIFE]), (LIFE, 0));
    assert_eq!(visor::poll(1, 0, 0).id, 0);
    for _ in 0..6 { act_on(&mut s, DOWN); }
    act_on(&mut s, CONFIRM);
    assert_eq!(s.menu.page, PLAYER);
    assert_eq!(s.menu.cursor[PLAYER], spawn::wardrobe_index(&s.menu.spawn));
    // From Mandy's row, move through source, shuffle, all three collections and store.
    // The Jason shortcut must open the page without dressing either character.
    for _ in 0..7 {
        act_on(&mut s, DOWN);
    }
    act_on(&mut s, CONFIRM);
    assert_eq!((s.menu.page, s.menu.cursor[LIFE]), (LIFE, 0));
    assert!(s.menu.life.page == PageLife::Clothes);
    assert!(!s.menu.life.mandy_store);
    assert_eq!(visor::poll(1, 0, 0).id, 0);
    assert_eq!(fs::read_to_string(config).unwrap(), original);
    act_on(&mut s, BACK);
    assert!(s.menu.life.page == PageLife::Today && s.menu.cursor[LIFE] == 0);
    act_on(&mut s, CONFIRM);
    fs::write(config, "mod = off\nlucia = mandy\n").unwrap();
    act_on(&mut s, CONFIRM);
    assert_eq!(visor::poll(1, 0, 0).id, 0);
    assert!(s.menu.life.page == PageLife::Today && !s.menu.life.mandy);
    assert_eq!(options(&s.menu.life, None)[0].0, "Create a character");
    assert_eq!(s.menu.life.book, before);
    assert!(!Life::path(path).exists());
    fs::write(config, original).unwrap();
    for (studio_mode, story_editor, bike_lab, expected) in [
        (true, false, false, "Live wardrobe"),
        (false, true, false, "Live wardrobe"),
        (false, false, true, "Off in bike lab"),
    ] {
        s.menu.life = Life { studio_mode, story_editor, bike_lab, ..Life::default() };
        refresh_mandy(&mut s);
        assert!(!s.menu.life.mandy);
        assert_eq!(options(&s.menu.life, None)[0].1, expected);
    }
}

// Runs in the fitting test's isolated controller process. Neither preview
// nor switching catalogs may transfer a choice or touch the preset file.
fn check_mandy_store(s: &mut State, config: &Path, original: &str) {
    let jason = s.menu.life.clothes[0];
    for button in [UP, UP, CONFIRM] { act_on(s, button); }
    assert!(s.menu.life.mandy_store && s.menu.life.page == PageLife::Clothes);
    let menu = options(&s.menu.life, None);
    assert_eq!(menu.iter().map(|r| r.0).collect::<Vec<_>>(), [
        "Tops", "Bottoms", "Shoes", "Extras", "Wear my mix", "Restore starting outfit",
        "Mandy's outfits", "More store items", "Jason's clothes", "Random outfit",
    ]);
    assert!(menu[0].3.contains("Own + game gear") && menu[0].3.contains("Mandy on foot"));
    assert!(menu[4].3.contains("777 Crop Top + Adorn Baggy Jeans + Ballet Flats"));
    assert!(keys(s, true).contains("RT Skip 10"));
    for (disabled, mode) in [
        (original.replace("wardrobe = on", "wardrobe = off"), "Fixed outfit"),
        (original.replace("lucia_clothes = off", "lucia_clothes = on"), "Lucia's wardrobe"),
    ] {
        fs::write(config, &disabled).unwrap();
        for button in [PIN, CONFIRM] {
            act_on(s, button);
            assert_eq!(s.menu.note, Some(mandy_gear_hint(s.menu.prompts)));
            assert_eq!(s.menu.life.clothes_title(), format!("Mandy store clothes   /   {mode}"));
            assert_eq!(visor::poll(1, 0, 0).id, 0);
        }
        assert_eq!(fs::read_to_string(config).unwrap(), disabled);
    }
    fs::write(config, original).unwrap();
    act_on(s, STUDIO_KEY | CONFIRM);
    assert_eq!(s.menu.life.clothes[1].choices[1], 10);
    for _ in 0..7 { act_on(s, STUDIO_KEY); }
    assert_eq!(s.menu.life.clothes[1].choices[1], 0);
    assert_eq!(visor::poll(1, 0, 0).id, 0);
    let request = |s: &mut State, button, value, flags| {
        act_on(s, button);
        let req = visor::poll(1, 0, 0);
        assert_eq!((req.op, req.value, req.flags, req.reserved), (62, value, flags, 0));
        assert_eq!(visor::poll(1, req.id, 1).id, 0);
        assert_eq!(s.menu.life.clothes[0], jason);
        assert_eq!(fs::read_to_string(config).unwrap(), original);
    };
    request(s, CONFIRM, 0xC7FF_B6A3, 0);
    for line in &menu[..4] {
        let Pick::Dress(id, _) = line.4 else { panic!("missing Mandy item") };
        request(s, PIN | CONFIRM, u64::from(id), 2);
        act_on(s, DOWN);
    }
    request(s, PIN | CONFIRM, 0x4A01_51A1, 1);
    request(s, CONFIRM, 0x4A01_51A1, 0);
    act_on(s, DOWN);
    request(s, CONFIRM, 0, 0);
    for _ in 0..4 { act_on(s, DOWN); }
    let before = s.menu.life.clothes[1].random;
    act_on(s, RIGHT);
    let rolled = s.menu.life.clothes[1];
    assert_ne!(before, rolled.random);
    let rows = options(&s.menu.life, None);
    let Pick::Dress(id, _) = rows[clothes::RANDOM_ROW - 1].4 else { panic!("Mandy random outfit missing") };
    request(s, PIN, u64::from(id), 1);
    request(s, CONFIRM, u64::from(id), 0);
    act_on(s, UP);
    act_on(s, CONFIRM);
    assert_eq!(s.menu.cursor[LIFE], 0);
    assert!(!s.menu.life.mandy_store);
    assert_eq!(s.menu.life.clothes, [jason, rolled]);
    assert_eq!(visor::poll(1, 0, 0).id, 0);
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
    l.review(1, exterior(0.)).unwrap();
    assert_eq!(l.listing_slot(3), 1);
    assert_eq!(l.sign(3, exterior(0.)), ("enter", "Cancel for free".into()));
    l.review(0, exterior(0.)).unwrap();
    assert_eq!(l.sign(0, exterior(0.)).0, "enter");
    assert_eq!(l.sign(0, foot(0.)).0, "enter");
    walk_through(&mut l, 0.);
    assert_eq!(l.sign(0, foot(0.)).0, "walked");
    l.review(0, foot(0.)).unwrap();
    assert_eq!(
        l.sign(0, foot(0.)),
        ("review", "After purchase   $250".into())
    );
}

#[test]
fn first_life_welcome_waits_for_idle_on_foot_samples_and_recovers_after_stalls() {
    let mut l = Life::default();
    let now = Instant::now();
    let sample = |life: &mut Life, ms, busy, loc| {
        life.ready_for_creator(now + Duration::from_millis(ms), busy, || loc)
    };
    assert!(!sample(&mut l, 0, false, None));
    assert!(!sample(&mut l, 250, false, foot(0.)));
    let soon = now + Duration::from_millis(260);
    assert!(!l.ready_for_creator(soon, false, || panic!("polled too soon")));
    assert!(!sample(&mut l, 500, false, Some(([0.; 3], 2, None))));
    assert!(l.welcome_since.is_none());
    assert!(!sample(&mut l, 750, false, foot(0.)));
    assert!(!sample(&mut l, 800, true, foot(0.)));
    assert!(l.welcome_since.is_none());
    assert!(!sample(&mut l, 1000, false, foot(0.)));
    assert!(!sample(&mut l, 4200, false, foot(0.)));
    for ms in (4450..6700).step_by(250) {
        assert!(!sample(&mut l, ms, false, foot(0.)));
    }
    assert!(sample(&mut l, 6700, false, foot(0.)));
}

#[test]
fn standalone_life_guides_a_new_resident_then_resumes_without_auto_spending() {
    let root = std::env::temp_dir().join(format!("vv-first-day-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("settings.ini");
    let mut s = state_for(&path);
    s.menu.life = Life::load_in(&path, visor::EditorMode::Studio, true);
    assert_eq!(s.menu.life.player().person.name, "Alex");
    assert_eq!(s.menu.life.player().cash, 450);
    for mode in [visor::EditorMode::Off, visor::EditorMode::Story] {
        let ordinary = Life::load_in(&path, mode, true);
        assert!(!ordinary.life_story && !ordinary.welcome);
        assert_eq!(ordinary.book, Book::default());
        assert!(!options(&ordinary, None).iter().any(|row| row.0 == "Side gigs"));
    }
    s.menu.open = true;
    first_open(&mut s);
    assert_eq!(s.menu.page, LIFE);
    assert!(!s.menu.life.welcome);
    assert!(!s.menu.life.auto_open(false));
    let initial = s.menu.life.draft.clone().unwrap();
    for i in 0..creator::TIPS.len() {
        assert_eq!(s.menu.life.editor_tip, i);
        act_on(&mut s, RIGHT);
    }
    assert_eq!(s.menu.life.editor_tip, 0);
    act_on(&mut s, LEFT);
    assert_eq!(s.menu.life.editor_tip, creator::TIPS.len() - 1);
    assert_eq!(s.menu.life.draft.as_ref(), Some(&initial));
    assert!(!Life::path(&path).exists());
    act_on(&mut s, UP);
    act_on(&mut s, CONFIRM);
    let selected = |s: &State| options(&s.menu.life, None)[s.menu.cursor[LIFE]].0;
    assert_eq!(selected(&s), "Side gigs");
    assert!(!s.menu.life.busy());
    let saved = fs::read(Life::path(&path)).unwrap();
    for (working, housed, expected) in [
        (false, false, "Side gigs"),
        (true, false, "Finish shift"),
        (false, true, "Start shift"),
    ] {
        s.menu.life = Life::load_in(&path, visor::EditorMode::Studio, true);
        let l = &mut s.menu.life;
        l.book.people[0].start = working.then_some([0.; 3]);
        l.book.people[0].homes[0] = housed.then_some([0.; 3]);
        assert!(!l.auto_open(false));
        let before = l.book.clone();
        first_open(&mut s);
        assert_eq!(selected(&s), expected);
        assert!(!s.menu.life.busy());
        assert_eq!(before, s.menu.life.book);
        assert_eq!(fs::read(Life::path(&path)).unwrap(), saved);
    }
    // A delivery is an actual walk between two current location samples.
    // Resume mid-job, earn enough for a first home and buy the room.
    s.menu.life = Life::load_in(&path, visor::EditorMode::Studio, true);
    first_open(&mut s);
    let press = |s: &mut State, button, x| act_at(s, button, foot(x));
    press(&mut s, CONFIRM, 0.);
    assert_eq!(selected(&s), "Market delivery");
    press(&mut s, BACK, 0.);
    assert_eq!(selected(&s), "Side gigs");
    press(&mut s, CONFIRM, 0.);
    for (index, expected) in [(0, 850), (1, 1275)] {
        let x = index as f32 * 125.;
        press(&mut s, CONFIRM, x);
        assert!(s.menu.life.pending.is_some() && s.menu.life.player().gigs.active.is_none());
        press(&mut s, CONFIRM, x);
        let working = s.menu.life.book.clone();
        s.menu.life = Life::load_in(&path, visor::EditorMode::Studio, true);
        assert_eq!(working, s.menu.life.book);
        first_open(&mut s);
        assert_eq!(selected(&s), "Side gigs");
        press(&mut s, CONFIRM, x);
        assert_eq!(selected(&s), "Deliver on foot");
        press(&mut s, CONFIRM, x + 125.);
        press(&mut s, CONFIRM, x + 124.);
        assert_eq!(working, s.menu.life.book);
        press(&mut s, CONFIRM, x + 125.);
        press(&mut s, CONFIRM, x + 125.);
        assert_eq!(s.menu.life.player().cash, expected);
    }
    assert_eq!(s.menu.life.player().social, 85);
    press(&mut s, UP, 250.);
    assert_eq!(selected(&s), "Homes");
    assert!(options(&s.menu.life, None).last().unwrap().1.contains("Sunset Courts"));
    press(&mut s, CONFIRM, 250.);
    assert_eq!(selected(&s), "Sunset Courts");
    press(&mut s, CONFIRM, 250.);
    assert!(!s.menu.open && s.menu.life.pending.is_none());
    assert_eq!(s.menu.life.player().cash, 1275);
    walk_through(&mut s.menu.life, 250.);
    s.menu.open = true;
    press(&mut s, CONFIRM, 250.);
    press(&mut s, CONFIRM, 250.);
    let loaded = Life::load_in(&path, visor::EditorMode::Studio, true);
    assert_eq!(loaded.player().cash, 75);
    assert_eq!(loaded.player().home(foot(250.)), Ok(0));
    assert_eq!(loaded.book.people[1].cash, 450);
    fs::remove_file(Life::path(&path)).unwrap();
    fs::remove_dir(root.join("ram-assist")).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn market_then_courier_survives_a_restart_and_buys_a_first_home() {
    let root = std::env::temp_dir().join(format!("vv-life-courier-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("settings.ini");
    let file = Life::path(&path);
    let load = || Life::load_in(&path, visor::EditorMode::Studio, true);
    let mut s = state_for(&path);
    let selected = |s: &State| options(&s.menu.life, None)[s.menu.cursor[LIFE]].0;
    let press = |s: &mut State, keys: &[u32], x| {
        for &key in keys {
            act_at(s, key, foot(x));
        }
    };
    s.menu.life = load();
    s.menu.open = true;
    first_open(&mut s);
    act_on(&mut s, UP);
    act_on(&mut s, CONFIRM);
    assert_eq!(selected(&s), "Side gigs");
    press(&mut s, &[CONFIRM, CONFIRM, CONFIRM], 0.);
    assert_eq!(selected(&s), "Deliver on foot");
    press(&mut s, &[CONFIRM, CONFIRM], 125.);
    let p = s.menu.life.player();
    assert_eq!((p.cash, p.social, p.reward()), (850, 75, 400));
    assert!(s.menu.life.listings(None)[0].3.contains("1 shift to earn $350"));
    press(&mut s, &[BACK, DOWN], 125.);
    assert_eq!(selected(&s), "Start shift");
    press(&mut s, &[CONFIRM, CONFIRM], 125.);
    let working = s.menu.life.book.clone();
    assert_eq!(working.people[0].start, Some([125., 35., 8.]));
    s.menu.life = load();
    first_open(&mut s);
    assert_eq!(s.menu.life.book, working);
    assert_eq!(selected(&s), "Finish shift");
    for bad in [foot(26.), Some(([25., 35., 8.], 2, None)), None] {
        act_at(&mut s, CONFIRM, foot(25.));
        act_at(&mut s, CONFIRM, bad);
        assert_eq!(s.menu.life.book, working);
        assert_eq!(load().book, working);
    }
    // Another writer changed the file during the walk. Do not lose
    // their change or consume the active shift in memory on a failed save.
    let mut newer = working.clone();
    newer.people[1].person.name = "Robin".into();
    fs::write(&file, newer.encode()).unwrap();
    press(&mut s, &[CONFIRM, CONFIRM], 25.);
    assert_eq!(s.menu.life.book, working);
    s.menu.life = load();
    assert_eq!(s.menu.life.book, newer);
    first_open(&mut s);
    press(&mut s, &[CONFIRM, CONFIRM], 25.);
    let p = s.menu.life.player();
    assert_eq!((p.cash, p.shifts, p.contact_jobs(0)), (1250, [1, 0, 0], 2));
    assert!(p.start.is_none() && p.gigs.active.is_none());
    press(&mut s, &[DOWN, CONFIRM], 25.);
    assert_eq!(selected(&s), "Sunset Courts");
    press(&mut s, &[CONFIRM], 25.);
    walk_through(&mut s.menu.life, 25.);
    s.menu.open = true;
    press(&mut s, &[CONFIRM, CONFIRM], 25.);
    let saved = load();
    assert_eq!(saved.player().cash, 50);
    assert_eq!(saved.player().home(foot(25.)), Ok(0));
    assert_eq!(saved.book.people[1], newer.people[1]);
    fs::remove_file(file).unwrap();
    fs::remove_dir(root.join("ram-assist")).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn courier_first_blocks_overlapping_gigs_and_does_not_earn_a_retroactive_bonus() {
    use gigs::{Choice::*, Job::*};
    let mut p = Resident::new(0);
    p.cash = gigs::STARTING_CASH;
    let fresh = p.clone();
    p.change(Action::Shift, foot(0.)).unwrap();
    let working = p.clone();
    assert!(p.play_gig(Start(Market), foot(0.)).is_err());
    assert!(p.play_gig(Start(Race), Some(([0.; 3], 2, None))).is_err());
    assert_eq!(p, working);
    p.change(Action::Cancel, None).unwrap();
    assert_eq!(p, fresh);
    p.change(Action::Shift, foot(0.)).unwrap();
    p.change(Action::Shift, foot(100.)).unwrap();
    assert_eq!(p.cash, 770);
    p.play_gig(Start(Market), foot(100.)).unwrap();
    p.play_gig(Collect, foot(-25.)).unwrap();
    assert_eq!((p.cash, p.contact_jobs(0)), (1170, 2));
    assert!(p.change(deed(0, -25.), foot(-25.)).is_err());
}

#[test]
fn three_jobs_with_a_contact_unlock_one_party_discount_per_resident() {
    use gigs::{Choice::*, Job::*};
    for (contact, job, mode, distance) in [(0, Market, 1, 125.), (1, Race, 2, 450.)] {
        let mut l = Life::default();
        let p = &mut l.book.people[0];
        p.shifts[contact] = 1;
        let origin = Some(([0.; 3], mode, None));
        let end = Some(([distance, 0., 0.], mode, None));
        p.play_gig(Start(job), origin).unwrap();
        p.play_gig(Collect, end).unwrap();
        assert_eq!(p.party_fee(0), 50);
        p.play_gig(Start(job), origin).unwrap();
        let note = p.play_gig(Collect, end).unwrap();
        assert!(note.contains(FRIENDS[contact]) && note.contains("$25"));
        l.book = Book::decode(&l.book.encode()).unwrap();
        l.page = PageLife::Visitors;
        let visitors = options(&l, foot(0.));
        assert!(visitors[contact].1.contains("friend"));
        assert!(visitors[1 - contact].1.contains("contact"));
        assert!(visitors[2].1.contains("contact"));
        assert_eq!(l.book.people[1].party_fee(0), 50);
        let p = &mut l.book.people[0];
        p.change(deed(0, 0.), foot(0.)).unwrap();
        let before = p.cash;
        p.change(Action::Party, foot(0.)).unwrap();
        assert_eq!((p.cash, p.social), (before - 25, 100));
        p.upgraded[0] = true;
        assert_eq!(p.party_fee(0), 0);
    }
}

#[test]
fn underground_gigs_charge_once_recheck_the_driver_and_offer_exclusive_payouts() {
    use gigs::{Choice::*, Job::*};
    let drive = |x| Some(([x, 35., 8.], 2, None));
    let mut book = Book::default();
    book.people[0].cash = 450;
    let old = book.encode();
    assert!(old.starts_with("VV-LIFE-2 "));
    let mut book = Book::decode(&old).unwrap();
    let player = &mut book.people[0];
    let before = player.clone();
    for loc in [None, foot(0.), Some(([0.; 3], 3, None))] {
        assert!(player.play_gig(Start(Race), loc).is_err());
        assert_eq!(*player, before);
    }
    player.play_gig(Start(Race), drive(0.)).unwrap();
    assert_eq!((player.cash, player.energy, player.food), (300, 80, 80));
    let during = book.encode();
    assert!(during.starts_with("VV-LIFE-3 "));
    assert_eq!(Book::decode(&during), Some(book.clone()));
    for invalid in ["0 0 race NaN 35 8", "0 0 race 0 35", "0 0 chase 0 35 8", "0 0 - 0"] {
        assert!(Book::decode(&during.replace("0 0 race 0 35 8", invalid)).is_none());
    }
    let mut overlapping = book.clone();
    overlapping.people[0].start = Some([0.; 3]);
    assert!(Book::decode(&overlapping.encode()).is_none());
    let runner = book.people[0].clone();
    for (choice, loc) in [
        (Start(Race), drive(0.)),
        (Start(Market), foot(0.)),
        (Collect, drive(449.)),
        (Collect, foot(450.)),
        (LongRun, drive(899.)),
    ] {
        assert!(book.people[0].play_gig(choice, loc).is_err());
        assert_eq!(book.people[0], runner);
    }
    assert!(book.people[0].change(Action::Shift, foot(0.)).is_err());
    for (choice, amount, social) in [(Quit, 300, 65), (Collect, 900, 65), (LongRun, 1450, 45)] {
        let mut player = runner.clone();
        player.play_gig(choice, drive(900.)).unwrap();
        assert_eq!((player.cash, player.social), (amount, social));
        assert!(player.play_gig(Collect, drive(900.)).is_err());
        assert_eq!(player.cash, amount);
    }
    let mut blocked = runner;
    blocked.social = 19;
    assert!(blocked.play_gig(LongRun, drive(900.)).is_err());
    blocked.cash = CAP;
    assert!(blocked.play_gig(Collect, drive(900.)).is_err());
    assert!(blocked.gigs.active.is_some());
    blocked.play_gig(Quit, None).unwrap();
    blocked.cash = 149;
    let before = blocked.clone();
    assert!(blocked.play_gig(Start(Race), drive(0.)).is_err());
    assert_eq!(blocked, before);
}

#[test]
fn dedicated_f5_returns_to_name_only_on_the_first_draft_and_keeps_the_tool() {
    let path = std::env::temp_dir()
        .join(format!("vv-first-appearance-{}", std::process::id()))
        .join("settings.ini");
    let tap = |s: &mut State, b: u32, raw: &[u8]| {
        poll_devices(s, b, 0, false, true, raw, [0; BACK_PADS]);
        poll_devices(s, 0, 0, false, false, &[], [0; BACK_PADS]);
    };
    for saved in [false, true] {
        let mut s = state_for(&path);
        s.menu.life = Life::load_in(&path, visor::EditorMode::Studio, true);
        let book = s.menu.life.book.clone();
        s.menu.life.prev = saved.then(|| book.encode());
        tap(&mut s, TOGGLE, &[0x79]);
        if saved { creator::begin(&mut s); }
        assert_eq!(s.menu.cursor[LIFE], 0);
        // Face, a suggested name, a new trait and the next career.
        for key in [RIGHT, DOWN, RIGHT, DOWN, RIGHT, DOWN, RIGHT] {
            act_on(&mut s, key);
        }
        let draft = s.menu.life.draft.clone().unwrap();
        let job = s.menu.life.job;
        assert_eq!(s.menu.life.editor_tip, 1);
        tap(&mut s, 0, &[0x74]);
        assert!(!s.menu.open && !s.menu.life.auto_open(false));
        tap(&mut s, TOGGLE, &[0x79]);
        assert!(s.menu.open && s.menu.page == LIFE);
        assert_eq!(s.menu.cursor[LIFE], usize::from(!saved));
        assert_eq!(s.menu.life.draft.as_ref(), Some(&draft));
        assert_eq!(s.menu.life.job, job);
        assert!(s.menu.life.letter.is_none() && s.menu.life.pending.is_none());
        let tip = |at| creator::first_day_tip(&s.menu.life, at, s.menu.prompts);
        if saved {
            assert!(tip(0).is_none() && tip(1).is_none());
        } else {
            let next = tip(1).unwrap();
            for step in ["Next", "Name", "Trait", "Career", "Begin life"] {
                assert!(next.contains(step));
            }
            for at in 0..6 { assert!(tip(at).unwrap().len() <= 66); }
            act_on(&mut s, UP);
            assert_eq!((s.menu.cursor[LIFE], s.menu.life.editor_tip), (0, 1));
            for _ in 0..5 { act_on(&mut s, DOWN); }
            assert_eq!(s.menu.cursor[LIFE], 5);
            assert_eq!(s.menu.life.draft.as_ref(), Some(&draft));
        }
        assert_eq!(s.menu.life.book, book);
        assert!(!Life::path(&path).exists());
    }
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
    for (j, section) in creator::TIPS.iter().enumerate() {
        let label = spans.iter().find(|x| x.column == 133 + j as u16).unwrap();
        assert_eq!(label.text, section.label());
        assert_eq!(matches!(label.tone, Tone::Value), j == s.menu.life.editor_tip);
    }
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
    assert_eq!(
        options(&s.menu.life, None)[s.menu.cursor[LIFE]].0,
        "Edit resident"
    );
    s.menu.life.studio_mode = false;
    s.menu.cursor[LIFE] = 0;
    act_on(&mut s, CONFIRM);
    assert!(!appearance_key(&mut s, &[0x74]));
    fs::remove_file(Life::path(&path)).unwrap();
    fs::remove_dir(root.join("ram-assist")).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn studio_wardrobe_shortcut_opens_once_and_preserves_the_resident() {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, WAIT_OBJECT_0, WAIT_TIMEOUT},
        System::Threading::{CreateEventW, WaitForSingleObject},
    };
    let path = std::env::temp_dir()
        .join(format!("vv-wardrobe-{}", std::process::id()))
        .join("settings.ini");
    let mut s = state_for(&path);
    let book = Book::default();
    s.menu.life = Life {
        studio_mode: true,
        welcome: true,
        prev: Some(book.encode()),
        ..Default::default()
    };
    s.menu.open = true;
    first_open(&mut s);
    assert_eq!(s.menu.page, LIFE);
    let rows = options(&s.menu.life, None);
    assert_eq!(
        (rows[0].0, rows[1].0, rows[2].0),
        ("Change clothes", "Random outfit", "Edit resident")
    );
    assert!(rows[1].4 == Pick::Do(Action::RandomOutfit));
    assert!(!s.menu.life.busy());
    // Stock editor builds have no event. Keep the menu and explain the
    // shortcut for the current input device instead of opening Player.
    for (device, back, shortcut, tabs, resume) in [
        (
            prompts::Device::Keyboard,
            "Esc",
            "Press F5",
            "Page Up/Down",
            "press F10",
        ),
        (
            prompts::Device::Xbox,
            "B",
            "Hold RB, then tap D-pad Right",
            "LB/RB",
            "hold Menu",
        ),
        (
            prompts::Device::PlayStation,
            "Circle",
            "Hold R1, then tap D-pad Right",
            "L1/R1",
            "hold Options",
        ),
    ] {
        let help = device.help(&rows[0].3);
        assert!(help.contains(tabs) && help.contains("Outfits") && !help.contains('{'));
        assert!(wrap(&help, 74).len() <= 3);
        let mut guide = String::new();
        for tip in 0..creator::TIPS.len() {
            let hint = creator::editor_help(device, tip);
            let hint = device.help(&hint);
            assert!(!hint.contains('{') && wrap(&hint, 74).len() <= 3);
            guide.push_str(&hint);
        }
        for term in [
            resume,
            tabs,
            "Face",
            "Hair and beard",
            "Makeup and nails",
            "Outfits",
            "Save current character",
        ] {
            assert!(guide.contains(term), "Guide missing {term}");
        }
        s.menu.prompts = device;
        act_on(&mut s, CONFIRM);
        assert!(s.menu.open && s.menu.page == LIFE && !s.menu.life.busy());
        let note = s.menu.note.as_deref().unwrap();
        assert_eq!(
            note,
            format!("Press {back} to close. {shortcut}. Choose Clothes.")
        );
        assert!(note.len() <= 74);
        // On a stock editor the first press explains the shortcut and
        // the second releases the controls while retaining the draft.
        creator::begin(&mut s);
        let draft = s.menu.life.draft.clone();
        act_on(&mut s, CONFIRM);
        assert!(s.menu.open && s.menu.note.as_ref().unwrap().contains(shortcut));
        act_on(&mut s, CONFIRM);
        assert!(!s.menu.open && s.menu.life.draft == draft);
        s.menu.open = true;
        jump(&mut s, PageLife::Today, 0);
    }
    let event_name: Vec<_> = format!(r"Local\ViceVisor.Clothes.v1.{}", std::process::id())
        .encode_utf16()
        .chain([0])
        .collect();
    // SAFETY: this test owns the sole listener, named just like the Studio
    // editor. Waits are non-blocking and the test releases its handle below.
    let listener = unsafe { CreateEventW(std::ptr::null(), 0, 0, event_name.as_ptr()) };
    assert!(!listener.is_null());
    assert!(appearance_key(&mut s, &[0x74]));
    assert!(!s.menu.open);
    // F5 is seen directly by the editor and must not send an extra request.
    assert_eq!(unsafe { WaitForSingleObject(listener, 0) }, WAIT_TIMEOUT);
    for (keys, pad) in [(0, CONFIRM), (CONFIRM, 0)] {
        s.menu.open = true;
        for _ in 0..2 {
            poll_devices(&mut s, keys, pad, false, true, &[], [0; BACK_PADS]);
            assert!(!s.menu.open && !s.menu.life.busy());
        }
        assert_eq!(unsafe { WaitForSingleObject(listener, 0) }, WAIT_OBJECT_0);
        assert_eq!(unsafe { WaitForSingleObject(listener, 0) }, WAIT_TIMEOUT);
        poll_devices(&mut s, 0, 0, false, false, &[], [0; BACK_PADS]);
    }
    // Reuse the single native listener. Opening Clothes yields to the
    // editor once. Returning on either pad never reopens the editor.
    for (saved, ps, device, resume) in [
        (false, false, prompts::Device::Xbox, "hold Menu"),
        (false, true, prompts::Device::PlayStation, "hold Options"),
        (true, true, prompts::Device::PlayStation, "hold Options"),
    ] {
        s.menu.life = Life {
            studio_mode: true,
            life_story: true,
            prev: saved.then(|| book.encode()),
            ..Default::default()
        };
        s.menu.page = LIFE;
        s.menu.open = true;
        creator::begin(&mut s);
        let tip = creator::first_day_tip(&s.menu.life, 0, device);
        assert_eq!(tip.is_some_and(|t| t.contains(resume)), !saved);
        let draft = s.menu.life.draft.clone();
        poll_devices(&mut s, 0, CONFIRM, ps, true, &[], [0; BACK_PADS]);
        poll_devices(&mut s, 0, 0, ps, false, &[], [0; BACK_PADS]);
        assert!(!s.menu.open);
        assert_eq!(unsafe { WaitForSingleObject(listener, 0) }, WAIT_OBJECT_0);
        poll_devices(&mut s, 0, TOGGLE, ps, true, &[], [0; BACK_PADS]);
        poll_devices(&mut s, 0, 0, ps, false, &[], [0; BACK_PADS]);
        assert_eq!(unsafe { WaitForSingleObject(listener, 0) }, WAIT_TIMEOUT);
        assert!(s.menu.open && s.menu.life.letter.is_none());
        assert_eq!(s.menu.cursor[LIFE], usize::from(!saved));
        assert_eq!(s.menu.life.draft, draft);
        assert_eq!(s.menu.life.book, book);
        assert!(!Life::path(&path).exists());
    }
    // Regular Play must not create a draft or route the first menu opening
    // through Studio onboarding, even on a fresh Life profile.
    for saved in [false, true] {
        s.menu.life = Life {
            story_editor: true,
            prev: saved.then(|| book.encode()),
            ..Default::default()
        };
        s.menu.open = true;
        s.menu.page = SPAWN;
        first_open(&mut s);
        assert_eq!(s.menu.page, SPAWN);
        assert!(!s.menu.life.busy());
        s.menu.page = LIFE;
        s.menu.cursor[LIFE] = 0;
        let rows = options(&s.menu.life, None);
        assert_eq!(rows[0].0, "Change clothes");
        assert!(rows[0].3.contains("regular save"));
        assert_eq!(rows[1].0, "Random outfit");
        assert_eq!(rows.len(), 16);
        assert_eq!(
            rows.iter().filter(|r| r.4 == Pick::Do(Action::Wardrobe)).count(),
            1
        );
        assert_eq!(
            rows[2].0,
            if saved { "Edit resident" } else { "Create a character" }
        );
        for (keys, pad) in [(CONFIRM, 0), (0, CONFIRM)] {
            s.menu.open = true;
            poll_devices(&mut s, keys, pad, false, true, &[], [0; BACK_PADS]);
            assert_eq!(unsafe { WaitForSingleObject(listener, 0) }, WAIT_OBJECT_0);
            assert_eq!(unsafe { WaitForSingleObject(listener, 0) }, WAIT_TIMEOUT);
            assert!(!s.menu.open && !s.menu.life.busy());
            poll_devices(&mut s, 0, 0, false, false, &[], [0; BACK_PADS]);
        }
        // Unlike F5, explicit selection sends one request to open Clothes.
        s.menu.open = true;
        act_on(&mut s, DOWN);
        act_on(&mut s, DOWN);
        act_on(&mut s, CONFIRM);
        let draft = s.menu.life.draft.clone().unwrap();
        act_on(&mut s, CONFIRM);
        assert!(!s.menu.open && s.menu.life.fitting.is_none());
        assert_eq!(unsafe { WaitForSingleObject(listener, 0) }, WAIT_OBJECT_0);
        assert_eq!(unsafe { WaitForSingleObject(listener, 0) }, WAIT_TIMEOUT);
        poll_devices(&mut s, 0, TOGGLE, true, true, &[], [0; BACK_PADS]);
        poll_devices(&mut s, 0, 0, true, false, &[], [0; BACK_PADS]);
        assert!(s.menu.open && s.menu.page == LIFE);
        assert_eq!(s.menu.life.draft.as_ref(), Some(&draft));
        assert_eq!(s.menu.cursor[LIFE], 0);
        assert!(creator::first_day_tip(&s.menu.life, 0, s.menu.prompts).is_none());
        act_on(&mut s, BACK);
        assert_eq!(s.menu.cursor[LIFE], 2);
        assert_eq!(s.menu.life.book, book);
        assert!(!Life::path(&path).exists());
    }
    assert_ne!(unsafe { CloseHandle(listener) }, 0);
    assert!(
        !wardrobe::request_clothes(),
        "the runner leaked its event handle"
    );
    assert_eq!(s.menu.life.book, book);
    assert!(!Life::path(&path).exists());
}

#[test]
fn saved_outfits_shortcut_opens_the_editor_once_without_changing_the_profile() {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, WAIT_OBJECT_0, WAIT_TIMEOUT},
        System::Threading::{CreateEventW, WaitForSingleObject},
    };
    let path = std::env::temp_dir()
        .join(format!("vv-saved-outfits-{}", std::process::id()))
        .join("settings.ini");
    let mut s = state_for(&path);
    s.menu.open = true;
    s.menu.page = LIFE;
    s.menu.life.story_editor = true;
    let book = s.menu.life.book.clone();
    assert!(keys(&s, false).contains("F outfits"));
    assert!(keys(&s, true).contains("Y Outfits"));
    for (device, pin) in [
        (prompts::Device::Keyboard, "F"),
        (prompts::Device::Xbox, "Y"),
        (prompts::Device::PlayStation, "Triangle"),
    ] {
        let help = options(&s.menu.life, None)[0].3.clone();
        assert!(device.help(&help).contains(&format!("{pin} for saved Outfits")));
        s.menu.prompts = device;
        act_on(&mut s, PIN);
        let note = s.menu.note.as_deref().unwrap();
        assert!(note.contains(wardrobe::shortcut(device)) && note.contains("Choose Outfits."));
        assert!(note.len() <= 74 && s.menu.open && !s.menu.life.busy());
    }
    let name: Vec<_> = format!(r"Local\ViceVisor.Outfits.v1.{}", std::process::id())
        .encode_utf16()
        .chain([0])
        .collect();
    // SAFETY: this test owns the process-local auto-reset event until CloseHandle.
    let listener = unsafe { CreateEventW(std::ptr::null(), 0, 0, name.as_ptr()) };
    assert!(!listener.is_null());
    for (keyboard, pad, ps) in [(PIN, 0, false), (0, PIN, false), (0, PIN | CONFIRM, true)] {
        s.menu.open = true;
        poll_devices(&mut s, keyboard, pad, ps, true, &[], [0; BACK_PADS]);
        assert_eq!(unsafe { WaitForSingleObject(listener, 0) }, WAIT_OBJECT_0);
        poll_devices(&mut s, keyboard, pad, ps, true, &[], [0; BACK_PADS]);
        assert_eq!(unsafe { WaitForSingleObject(listener, 0) }, WAIT_TIMEOUT);
        assert!(!s.menu.open && !s.menu.life.busy());
        poll_devices(&mut s, 0, 0, ps, false, &[], [0; BACK_PADS]);
    }
    s.menu.life.story_editor = false;
    s.menu.life.bike_lab = true;
    s.menu.open = true;
    act_on(&mut s, PIN);
    assert!(s.menu.open && !keys(&s, true).contains("Y Outfits"));
    assert_eq!(unsafe { WaitForSingleObject(listener, 0) }, WAIT_TIMEOUT);
    assert_ne!(unsafe { CloseHandle(listener) }, 0);
    assert!(!wardrobe::Section::Outfits.open());
    assert_eq!(s.menu.life.book, book);
    assert!(!Life::path(&path).exists());
}

#[test]
fn story_random_outfit_signals_once_per_press_without_changing_the_profile() {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, WAIT_OBJECT_0, WAIT_TIMEOUT},
        System::Threading::{CreateEventW, WaitForSingleObject},
    };
    let path = std::env::temp_dir()
        .join(format!("vv-random-outfit-{}", std::process::id()))
        .join("settings.ini");
    let mut s = state_for(&path);
    s.menu.open = true;
    s.menu.page = LIFE;
    s.menu.life.story_editor = true;
    // The active Life profile is independent of the story character.
    s.menu.life.book.index = 2;
    let before = s.menu.life.book.clone();
    act_on(&mut s, DOWN);
    let rows = options(&s.menu.life, None);
    assert_eq!(s.menu.cursor[LIFE], 1);
    assert_eq!((rows[0].0, rows[1].0), ("Change clothes", "Random outfit"));
    assert!(rows[1].4 == Pick::Do(Action::RandomOutfit));
    for (device, select) in [
        (prompts::Device::Keyboard, "Enter"),
        (prompts::Device::Xbox, "A"),
        (prompts::Device::PlayStation, "Cross"),
    ] {
        let help = device.help(&rows[1].3);
        assert!(help.starts_with(&format!("Press {select} ")));
        assert!(help.contains("Lucia or Jason") && help.contains("face, hair and Life profile"));
        assert!(wrap(&help, 74).len() <= 3);
        s.menu.prompts = device;
        act_on(&mut s, CONFIRM);
        let note = s.menu.note.as_deref().unwrap();
        assert!(note.contains(wardrobe::shortcut(device)));
        assert!(note.contains("Clothes > Surprise me") && note.len() <= 74);
        assert!(s.menu.open && !s.menu.life.busy());
        assert_eq!(s.menu.cursor[LIFE], 1);
    }

    let name: Vec<_> = format!(r"Local\ViceVisor.RandomOutfit.v1.{}", std::process::id())
        .encode_utf16()
        .chain([0])
        .collect();
    // SAFETY: this test owns a process-scoped, auto-reset event and closes it below.
    let listener = unsafe { CreateEventW(std::ptr::null(), 0, 0, name.as_ptr()) };
    assert!(!listener.is_null());
    assert!(appearance_key(&mut s, &[0x74]));
    assert_eq!(unsafe { WaitForSingleObject(listener, 0) }, WAIT_TIMEOUT);
    for (keys, pad, ps) in [(CONFIRM, 0, false), (0, CONFIRM, false), (0, CONFIRM, true)] {
        s.menu.open = true;
        poll_devices(&mut s, keys, pad, ps, true, &[], [0; BACK_PADS]);
        assert_eq!(unsafe { WaitForSingleObject(listener, 0) }, WAIT_OBJECT_0);
        // Consume the signal before polling a held input to catch repeat sends.
        poll_devices(&mut s, keys, pad, ps, true, &[], [0; BACK_PADS]);
        assert_eq!(unsafe { WaitForSingleObject(listener, 0) }, WAIT_TIMEOUT);
        assert!(!s.menu.open && !s.menu.life.busy());
        assert_eq!(s.menu.cursor[LIFE], 1);
        poll_devices(&mut s, 0, 0, ps, false, &[], [0; BACK_PADS]);
    }
    assert_ne!(unsafe { CloseHandle(listener) }, 0);
    assert!(!wardrobe::request_random_outfit());
    assert_eq!(s.menu.life.book, before);
    assert!(!Life::path(&path).exists());
}

#[test]
fn regular_electric_rides_keep_mandy_wardrobe_and_story_editor_distinct() {
    assert!(Life::isolated_bike_lab(true, false));
    for loaded in [true, false] {
        let mut s = state_for(&std::env::temp_dir().join("vv-electric-wardrobe").join("settings.ini"));
        s.menu.page = LIFE;
        s.menu.open = true;
        s.menu.life = Life { bike_lab: Life::isolated_bike_lab(loaded, true), ..Default::default() };
        let rows = options(&s.menu.life, None);
        let at = rows.iter().position(|r| r.4 == Pick::Do(Action::Wardrobe)).unwrap();
        assert_eq!((rows[at].0, rows[at].1.as_str()), ("Wardrobe", "Player options"));
        s.menu.cursor[LIFE] = at;
        act_on(&mut s, CONFIRM);
        assert_eq!(s.menu.page, PLAYER);
        assert_eq!(s.menu.cursor[PLAYER], spawn::wardrobe_index(&s.menu.spawn));
        s.menu.life.story_editor = true;
        let story = options(&s.menu.life, None);
        assert_eq!((story[0].0, story[0].1.as_str()), ("Change clothes", "Live wardrobe"));
    }
}

#[test]
fn bike_lab_wardrobe_explains_the_separate_save_without_redirecting() {
    let path = std::env::temp_dir()
        .join(format!("vv-bike-wardrobe-{}", std::process::id()))
        .join("settings.ini");
    let mut s = state_for(&path);
    s.menu.page = LIFE;
    s.menu.open = true;
    s.menu.life = Life { bike_lab: true, ..Default::default() };
    let before = s.menu.life.book.clone();
    let rows = options(&s.menu.life, None);
    assert_eq!((rows[0].0, rows[0].1.as_str()), ("Change clothes", "Off in bike lab"));
    assert!(rows[0].3.contains("Play Vice Life") && rows[0].3.contains("own save"));
    assert!(wrap(&rows[0].3, 74).len() <= 3);
    assert_eq!(rows.iter().filter(|r| r.4 == Pick::Do(Action::Wardrobe)).count(), 1);
    assert!(!rows.iter().any(|r| r.4 == Pick::Do(Action::RandomOutfit)));
    for (keys, pad, ps) in [(CONFIRM, 0, false), (0, CONFIRM, false), (0, CONFIRM, true)] {
        poll_devices(&mut s, keys, pad, ps, true, &[], [0; BACK_PADS]);
        assert!(s.menu.open && !s.menu.life.busy() && !s.menu.life.has_editor());
        assert_eq!((s.menu.page, s.menu.cursor[LIFE]), (LIFE, 0));
        let note = s.menu.note.as_deref().unwrap();
        assert!(note.contains("Play Vice Life") && note.contains("Life > Change clothes"));
        assert!(note.len() <= 74);
        poll_devices(&mut s, 0, 0, ps, false, &[], [0; BACK_PADS]);
    }
    act_on(&mut s, DOWN);
    assert_eq!(rows[s.menu.cursor[LIFE]].0, "Create a character");
    act_on(&mut s, CONFIRM);
    assert!(s.menu.life.draft.is_some());
    act_on(&mut s, BACK);
    assert_eq!(s.menu.cursor[LIFE], 1);
    assert_eq!(s.menu.life.book, before);
    assert!(!Life::path(&path).exists());
}

#[test]
fn bike_lab_help_never_replaces_a_registered_editor() {
    for story_editor in [true, false] {
        let life = Life {
            bike_lab: true,
            studio_mode: !story_editor,
            story_editor,
            ..Default::default()
        };
        let rows = options(&life, None);
        assert_eq!((rows[0].0, rows[0].1.as_str()), ("Change clothes", "Live wardrobe"));
        assert_eq!(rows.iter().filter(|r| r.4 == Pick::Do(Action::Wardrobe)).count(), 1);
    }
}

#[test]
fn life_back_returns_to_the_selected_row_with_or_without_studio() {
    let mut s = state_for(
        &std::env::temp_dir()
            .join("vv-life-nav")
            .join("settings.ini"),
    );
    s.menu.page = LIFE;
    for (studio_mode, story_editor, life_story, count, save_hint) in [
        (false, false, false, 16, None),
        (false, true, false, 17, Some("regular story save")),
        (true, false, false, 17, Some("separate Studio save")),
        (true, false, true, 18, Some("separate Vice Life save")),
    ] {
        s.menu.life = Life {
            studio_mode,
            story_editor,
            life_story,
            ..Default::default()
        };
        s.menu.life.book.people[0].start = Some([0.; 3]);
        let rows = options(&s.menu.life, None);
        assert_eq!(rows.len(), count);
        assert_eq!(rows.iter().any(|r| r.4 == Pick::Go(PageLife::Gigs)), life_story);
        assert_eq!(
            rows.iter().filter(|r| r.4 == Pick::Do(Action::RandomOutfit)).count(),
            usize::from(save_hint.is_some())
        );
        if let Some(hint) = save_hint {
            assert!(s.menu.life.outfit_save_hint().contains(hint));
        }
        s.menu.cursor[LIFE] = 0;
        act_on(&mut s, UP);
        assert_eq!((s.menu.cursor[LIFE], s.menu.top[LIFE]), (count - 1, count - VISIBLE));
        assert!(rows[s.menu.cursor[LIFE]].4 == Pick::Go(PageLife::Wallet));
        act_on(&mut s, DOWN);
        assert_eq!((s.menu.cursor[LIFE], s.menu.top[LIFE]), (0, 0));
        for (index, row) in rows.iter().enumerate() {
            if !matches!(row.4, Pick::Go(_) | Pick::Do(Action::Create)) {
                continue;
            }
            s.menu.cursor[LIFE] = index;
            act_on(&mut s, CONFIRM);
            assert!(s.menu.life.page != PageLife::Today || s.menu.life.busy());
            act_on(&mut s, BACK);
            assert!(s.menu.life.page == PageLife::Today && !s.menu.life.busy());
            assert_eq!(s.menu.cursor[LIFE], index, "{}", row.0);
        }
        assert_eq!(rows[rows.len() - 2].0, "Cancel shift");
        assert_eq!(rows.last().unwrap().0, "Add Life money");
        s.menu.life.book.people[0].start = None;
        scroll_after_action(&mut s);
        assert_eq!((s.menu.cursor[LIFE], s.menu.top[LIFE]), (count - 2, count - 1 - VISIBLE));
        assert!(options(&s.menu.life, None)[s.menu.cursor[LIFE]].4 == Pick::Go(PageLife::Wallet));
    }
}

#[test]
fn house_hunt_is_a_free_compass_and_preserves_the_deed_cursor() {
    let mut s = state_for(&std::env::temp_dir().join("vv-life-scout/settings.ini"));
    s.menu.life = Life::default();
    s.menu.page = LIFE;
    s.menu.open = true;
    jump(&mut s, PageLife::Homes, 2);
    let before = s.menu.life.book.clone();
    let [x, y, _] = spawn::house_leads().next().unwrap().1;
    let here = Some(([x, y, 8.], 1, Some(false)));
    act_at(&mut s, PIN, here);
    assert!(s.menu.life.hunt.is_some());
    assert!(keys(&s, true).contains("Guide"));
    act_at(&mut s, CONFIRM, here);
    assert!(!s.menu.open);
    assert!(s.menu.life.walk_hint().unwrap().contains("door"));
    assert!(s.menu.life.pending.is_none() && s.menu.life.tour.is_none());
    s.menu.open = true;
    act_at(&mut s, BACK, here);
    assert!(s.menu.life.hunt.is_none() && s.menu.life.walk_hint().is_none());
    assert!(s.menu.life.page == PageLife::Homes);
    assert_eq!(s.menu.cursor[LIFE], 2);
    assert_eq!(s.menu.life.book, before);
    act_at(&mut s, CONFIRM, here);
    assert!(s.menu.life.tour.is_some());
    act_at(&mut s, PIN, here);
    assert!(s.menu.life.hunt.is_none() && s.menu.life.tour.is_some());
}

#[test]
fn house_hunt_handles_expiry_missing_samples_and_local_only_checkpoints() {
    let root = std::env::temp_dir().join(format!("vv-scout-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let dir = root.join("ram-assist");
    fs::create_dir(&dir).unwrap();
    let file = dir.join("checkpoints.txt");
    fs::write(&file, "Far|103|35|40\nMy street|10|35|14\nInvalid|2|6|9999\n").unwrap();
    let path = root.join("settings.ini");
    let mut s = state_for(&path);
    s.menu.routes.reload(&path);
    s.menu.life = Life::default();
    s.menu.page = LIFE;
    jump(&mut s, PageLife::Homes, 0);
    act_at(&mut s, PIN, foot(0.));
    act_at(&mut s, PIN, foot(0.));
    act_at(&mut s, CONFIRM, foot(0.));
    let now = Instant::now();
    let h = s.menu.life.hunt.as_mut().unwrap();
    assert!(h.hint().unwrap().contains("door"));
    h.track(now, || Some((now - Duration::from_secs(3), foot(103.).unwrap())));
    assert!(h.hint().unwrap().contains("Waiting"));
    h.track(now + Duration::from_secs(1), || Some((now, foot(103.).unwrap())));
    assert!(h.hint().unwrap().contains("west"));
    h.track(now + Duration::from_secs(901), || unreachable!());
    assert!(h.hint().is_none());
    assert!(!Life::path(&path).exists());
    fs::remove_file(file).unwrap();
    fs::remove_dir(dir).unwrap();
    fs::remove_dir(root).unwrap();
}
