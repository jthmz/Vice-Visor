use super::*;
use std::fs;
fn foot(x: f32) -> Location {
    Some(([x, 35., 8.], 1))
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
    assert!(p.change(Action::Home(0), None).is_err());
    assert!(p.change(Action::Home(0), Some(([0.; 3], 2))).is_err());
    assert!(p.change(Action::Home(2), foot(0.)).is_err());
    assert_eq!(p.cash, 1450);
    p.change(Action::Home(0), foot(-120.)).unwrap();
    assert_eq!(p.cash, 250);
    p.change(Action::Home(0), foot(500.)).unwrap();
    assert_eq!(p.cash, 250);
    assert!(p.change(Action::Rest, foot(500.)).is_err());
    assert!(
        p.change(Action::Rest, Some(([-120., 35., 50.], 1)))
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
    assert!(p.change(Action::Shift, Some(([800., 0., 0.], 2))).is_err());
    assert_eq!(p.cash, 0);
    p.change(Action::Shift, foot(-20.)).unwrap();
    assert_eq!((p.cash, p.energy, p.food, p.shifts[0]), (400, 82, 72, 1));
    p.change(Action::Rest, foot(-120.)).unwrap();
    assert_eq!((p.day, p.energy, p.food), (2, 100, 100));
    p.cash = 20_000;
    assert!(p.change(Action::Home(1), foot(-90.)).is_err());
    p.change(Action::Home(1), foot(120.)).unwrap();
    p.change(Action::Home(2), foot(580.)).unwrap();
    assert_eq!(p.home(foot(125.)).unwrap(), 1);
    assert_eq!(p.home(foot(575.)).unwrap(), 2);
    p.change(Action::Home(0), foot(575.)).unwrap();
    assert_eq!((p.current, p.cash), (0, 8600));
}
#[test]
fn life_every_career_and_compass() {
    for (id, (_, mode, goal, pay)) in CAREERS.into_iter().enumerate() {
        let mut r = Resident::new(id);
        assert!(r.change(Action::Shift, Some(([0.; 3], 3))).is_err());
        for _ in 0..9 {
            if r.energy < 25 {
                r.change(Action::Break, foot(0.)).unwrap();
            }
            if r.food < 18 {
                r.change(Action::Eat, foot(0.)).unwrap();
            }
            r.change(Action::Shift, Some(([0.; 3], mode))).unwrap();
            let start = r.cash;
            r.change(Action::Shift, Some(([0., goal as f32, 0.], mode)))
                .unwrap();
            assert!(r.cash >= start + pay);
        }
        assert_eq!(r.shifts[id], 9);
        r.energy = 0;
        r.food = 0;
        r.cash = 0;
        r.change(Action::Break, foot(0.)).unwrap();
        r.change(Action::Eat, foot(0.)).unwrap();
        r.change(Action::Shift, Some(([0.; 3], mode))).unwrap();
        r.change(Action::Cancel, None).unwrap();
        assert_eq!(r.cash, 0);
    }
    assert_eq!(towards([0.; 3], [0., 200., 0.]), "200 m N");
    assert_eq!(towards([0.; 3], [-150., 0., 0.]), "150 m W");
}
#[test]
fn life_save_roundtrip_and_invalid_input() {
    let mut b = Book::default();
    for p in &mut b.people {
        p.person.shuffle();
        p.person.name = "Rae O'Conner".into();
        p.change(Action::Home(0), foot(102.5)).unwrap();
        p.start = Some([123.45, -28., 900.5]);
    }
    let data = b.encode();
    assert_eq!(Book::decode(&data).unwrap(), b);
    for t in [
        String::new(),
        data.replace("VV-LIFE-1 0", "VV-LIFE-1 3"),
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
    press(&mut s, CONFIRM);
    press(&mut s, UP);
    press(&mut s, CONFIRM);
    for _ in 0..11 {
        press(&mut s, DOWN);
        press(&mut s, RIGHT);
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
    assert!(!file.exists());
    press(&mut s, CONFIRM);
    for a in [DOWN, RIGHT, UP, UP, CONFIRM] {
        press(&mut s, a);
    }
    assert_eq!(s.menu.life.player().person.look[0], 2);
    for a in [DOWN, CONFIRM, DOWN, CONFIRM, CONFIRM] {
        press(&mut s, a);
    }
    assert_eq!(Life::load(&path).player().person.name, "Jason");
    let l = &mut s.menu.life;
    l.apply(&path, Action::Home(0), foot(75.)).unwrap();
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
        assert_eq!(spans.len(), 16);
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
    s.menu.cursor[LIFE] = 3;
    draw(&s, "life-create");
    jump(&mut s, PageLife::Homes, 1);
    draw(&s, "life-homes");
}
