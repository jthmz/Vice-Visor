//! Vice Life. Local roleplay state, isolated from story saves and settings.
//! Only the story plugin samples world coordinates. No game pointers in saves.
use super::*;
use crate::settings::{read_settings, save, visor};
use std::path::Path;

const CAST: [&str; 3] = ["Lucia", "Jason", "Mandy"];
const HOMES: [(&str, u32); 3] = [
    ("Sunset Courts", 1200),
    ("Marina Lofts", 3600),
    ("Palma House", 7800),
];
const CAREERS: [(&str, u32, u32, u32); 3] = [
    ("Foot courier", 1, 100, 320),
    ("Night driver", 2, 450, 680),
    ("Location scout", 1, 225, 480),
];
const FRIENDS: [&str; 3] = ["Kiki Bell", "Jo Cruz", "Sol Reyes"];
const GUESTS: [&str; 3] = ["Barista", "Hotel valet", "Trail hiker (F)"];
const DECOR: [&str; 3] = ["Garden bench", "Beach bag", "Bodyboard"];
const STYLES: [(&str, &[&str]); 11] = [
    (
        "Signature color",
        &[
            "Hot pink",
            "Lagoon",
            "Tangerine",
            "Violet",
            "Ocean",
            "Pearl",
        ],
    ),
    ("Build", &["Slim", "Athletic", "Broad"]),
    (
        "Skin tone",
        &["Porcelain", "Sand", "Honey", "Bronze", "Umber", "Espresso"],
    ),
    ("Hair", &["Crop", "Bob", "Waves", "Ponytail", "Curls"]),
    (
        "Hair color",
        &["Black", "Brown", "Honey", "Copper", "Silver", "Magenta"],
    ),
    ("Top", &["T-shirt", "Varsity", "Tank", "Blazer"]),
    ("Accessories", &["None", "Shades", "Earrings", "Visor"]),
    ("Bottoms", &["Jeans", "Shorts", "Dress pants"]),
    ("Eyes", &["Brown", "Green", "Blue", "Grey"]),
    ("Face", &["Natural", "Freckles", "Lipstick"]),
    ("Trait", &["Energizer", "People person", "Foodie"]),
];
const ALPHABET: &[u8] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-'";
type Point = [f32; 3];
type Location = Option<(Point, u32)>;
const CONNECT: &str = "Waiting for a current location from the Vice Life story plugin.";
const FOOT: &str = "Step out onto solid ground first.";
const SAFE: &str = "Life save unavailable. Check vice-life.txt and reload.";
const CAP: u32 = 99_999_999;
const HOME_RADIUS: f32 = 30.0;

#[derive(Clone, Debug, PartialEq)]
struct Character {
    name: String,
    look: [usize; 11],
}
impl Character {
    fn shuffle(&mut self) {
        use std::hash::{BuildHasher, RandomState};
        let seed = RandomState::new();
        for (i, (_, opts)) in STYLES[..10].iter().enumerate() {
            self.look[i] = seed.hash_one(i) as usize % opts.len();
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Resident {
    person: Character,
    cash: u32,
    day: u32,
    energy: u32,
    food: u32,
    social: u32,
    work: usize,
    shifts: [u32; 3],
    start: Option<Point>,
    homes: [Option<Point>; 3],
    current: usize,
    upgraded: [bool; 3],
}

fn range(a: Point, b: Point) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
fn near(a: Point, b: Point) -> bool {
    range(a, b) <= HOME_RADIUS && (a[2] - b[2]).abs() <= 8.0
}
fn standing(loc: Location) -> Result<Point, &'static str> {
    let (here, mode) = loc.ok_or(CONNECT)?;
    if mode != 1 {
        return Err(FOOT);
    }
    Ok(here)
}
fn towards(here: Point, to: Point) -> String {
    if near(here, to) {
        return "At home".into();
    }
    let x = to[0] - here[0];
    let y = to[1] - here[1];
    let angle = x.atan2(y).to_degrees().rem_euclid(360.0);
    let heading = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][(angle / 45.).round() as usize % 8];
    if range(here, to) < HOME_RADIUS {
        return format!(
            "{} m {}",
            (to[2] - here[2]).abs().round(),
            if here[2] < to[2] { "up" } else { "down" }
        );
    }
    format!("{} m {heading}", range(here, to).ceil())
}

impl Resident {
    fn new(i: usize) -> Self {
        Self {
            person: Character {
                name: CAST[i].into(),
                look: [
                    [1, 0, 3, 2, 1, 2, 2, 0, 0, 1, 0],
                    [4, 2, 1, 0, 1, 1, 1, 0, 2, 0, 1],
                    [0, 1, 2, 3, 2, 3, 0, 2, 1, 2, 2],
                ][i],
            },
            cash: 1450,
            day: 1,
            energy: 100,
            food: 90,
            social: 65,
            work: i,
            shifts: [0; 3],
            start: None,
            homes: [None; 3],
            current: 0,
            upgraded: [false; 3],
        }
    }
    fn home(&self, loc: Location) -> Result<usize, &'static str> {
        let pos = standing(loc)?;
        self.homes
            .iter()
            .position(|p| p.is_some_and(|h| near(h, pos)))
            .ok_or("Return to a home you own first. Check Homes for the distance.")
    }
    fn price(&mut self, cost: u32) -> Result<(), &'static str> {
        self.cash = self
            .cash
            .checked_sub(cost)
            .ok_or("Save a little more first. Try a shift.")?;
        Ok(())
    }
    fn reward(&self) -> u32 {
        let level = self.shifts[self.work].min(6);
        CAREERS[self.work].3 + level * 45 + if self.social >= 75 { 80 } else { 0 }
    }
    fn change(&mut self, action: Action, loc: Location) -> Result<String, &'static str> {
        let (job, mode, meters, _) = CAREERS[self.work];
        let trait_id = self.person.look[10];
        match action {
            Action::Career(i) => {
                if self.start.is_some() {
                    return Err("Finish or cancel this shift before switching careers.");
                }
                self.work = i;
                Ok(format!("{} hired you as a {}.", FRIENDS[i], CAREERS[i].0))
            }
            Action::Home(i) => {
                if self.homes[i].is_none() {
                    let pos = standing(loc)?;
                    if self.homes.iter().flatten().any(|p| range(*p, pos) < 80.0) {
                        return Err("Choose a new address at least 80 m from your other homes.");
                    }
                    self.price(HOMES[i].1)?;
                    self.homes[i] = Some(pos);
                }
                self.current = i;
                Ok(format!("{} is your home base.", HOMES[i].0))
            }
            Action::Shift => {
                let (p, m) = loc.ok_or(CONNECT)?;
                if m != mode {
                    return Err(if mode == 1 {
                        "Start and finish this shift on foot."
                    } else {
                        "Start and finish in the driver's seat."
                    });
                }
                if let Some(origin) = self.start {
                    if range(origin, p) < meters as f32 {
                        return Err("Keep going. Check the remaining distance under Finish shift.");
                    }
                    let pay = self.reward();
                    self.cash = (self.cash + pay).min(CAP);
                    self.shifts[self.work] = (self.shifts[self.work] + 1).min(CAP);
                    self.energy = self
                        .energy
                        .saturating_sub(if trait_id == 0 { 18 } else { 25 });
                    self.food = self
                        .food
                        .saturating_sub(if trait_id == 2 { 12 } else { 18 });
                    self.social = self
                        .social
                        .saturating_sub(if trait_id == 1 { 4 } else { 10 });
                    self.start = None;
                    Ok(format!(
                        "{} paid you ${pay}. Shift {} complete.",
                        FRIENDS[self.work], self.shifts[self.work]
                    ))
                } else {
                    if self.energy < 25 || self.food < 18 {
                        return Err("Grab a meal or rest before starting a shift.");
                    }
                    self.start = Some(p);
                    Ok(format!(
                        "{job} / Close F10 and get {meters} m from here. Reopen Life to finish."
                    ))
                }
            }
            Action::Cancel => {
                if self.start.take().is_none() {
                    return Err("No active shift.");
                }
                Ok("Shift cancelled. No payout or energy cost.".into())
            }
            Action::Rest => {
                let place = self.home(loc)?;
                if self.start.is_some() {
                    return Err("Finish or cancel your shift before sleeping.");
                }
                self.day = (self.day + 1).min(CAP);
                self.energy = 100;
                self.food = self.food.max(if self.upgraded[place] { 100 } else { 60 });
                self.social = (self.social + 10).min(100);
                Ok(format!(
                    "Day {} in {}. You woke up rested.",
                    self.day, HOMES[place].0
                ))
            }
            Action::Eat => {
                standing(loc)?;
                if self.food >= 100 {
                    return Err("Already full.");
                }
                if self.home(loc).is_ok() {
                    self.food = 100;
                } else if self.cash >= 25 {
                    self.price(25)?;
                    self.food = 100;
                } else {
                    self.food = (self.food + 25).min(100);
                }
                Ok("Lunch break. Food restored.".into())
            }
            Action::Break => {
                standing(loc)?;
                if self.energy >= 100 {
                    return Err("Your energy is already full.");
                }
                self.energy = (self.energy + 35).min(100);
                Ok("A quiet minute outside. Energy restored.".into())
            }
            Action::Party => {
                let i = self.home(loc)?;
                if self.social >= 100 {
                    return Err("Your social meter is full.");
                }
                self.price(if self.upgraded[i] { 0 } else { 50 })?;
                self.social = 100;
                Ok("House party! High social adds $80 to your next payout.".into())
            }
            Action::Upgrade => {
                let i = self.home(loc)?;
                if self.upgraded[i] {
                    return Err("Already upgraded.");
                }
                self.price(250)?;
                self.upgraded[i] = true;
                Ok("Kitchen upgrade installed. Parties here are now free.".into())
            }
            _ => Err("Choose a Life activity."),
        }
    }
}

// Versioned, size-limited records with canonical numeric fields. Never partially
// load a profile or let a bad file turn into an empty, writeable new save.
#[derive(Clone, Debug, PartialEq)]
struct Book {
    index: usize,
    people: [Resident; 3],
}
impl Default for Book {
    fn default() -> Self {
        Self {
            index: 0,
            people: std::array::from_fn(Resident::new),
        }
    }
}
impl Book {
    fn encode(&self) -> String {
        use std::fmt::Write;
        let mut t = format!("VV-LIFE-1 {}\n", self.index);
        for p in &self.people {
            writeln!(t, "{}", p.person.name).unwrap();
            for i in p.person.look {
                write!(t, "{i} ").unwrap();
            }
            writeln!(
                t,
                "{} {} {} {} {} {} {} {} {} {} {} {} {}",
                p.cash,
                p.day,
                p.energy,
                p.food,
                p.social,
                p.work,
                p.shifts[0],
                p.shifts[1],
                p.shifts[2],
                p.current,
                p.upgraded[0] as u8,
                p.upgraded[1] as u8,
                p.upgraded[2] as u8
            )
            .unwrap();
            for point in [p.start, p.homes[0], p.homes[1], p.homes[2]] {
                if let Some([x, y, z]) = point {
                    writeln!(t, "{x} {y} {z}").unwrap();
                } else {
                    t.push_str("-\n");
                }
            }
        }
        t
    }
    fn decode(t: &str) -> Option<Self> {
        fn number(it: &mut std::str::SplitWhitespace<'_>, max: u32) -> Option<u32> {
            it.next()?.parse::<u32>().ok().filter(|n| *n <= max)
        }
        let mut lines = t.lines();
        let mut book = Self::default();
        book.index = lines.next()?.strip_prefix("VV-LIFE-1 ")?.parse().ok()?;
        if book.index >= 3 {
            return None;
        }
        for p in &mut book.people {
            let name = lines.next()?;
            if name.trim().is_empty()
                || name.len() > 12
                || !name.bytes().all(|b| ALPHABET.contains(&b))
            {
                return None;
            }
            p.person.name = name.into();
            let mut it = lines.next()?.split_whitespace();
            for (i, (_, opts)) in STYLES.iter().enumerate() {
                p.person.look[i] = number(&mut it, opts.len() as u32 - 1)? as usize;
            }
            p.cash = number(&mut it, CAP)?;
            p.day = number(&mut it, CAP)?;
            if p.day == 0 {
                return None;
            }
            p.energy = number(&mut it, 100)?;
            p.food = number(&mut it, 100)?;
            p.social = number(&mut it, 100)?;
            p.work = number(&mut it, 2)? as usize;
            for n in &mut p.shifts {
                *n = number(&mut it, CAP)?;
            }
            p.current = number(&mut it, 2)? as usize;
            for flag in &mut p.upgraded {
                *flag = number(&mut it, 1)? == 1;
            }
            if it.next().is_some() {
                return None;
            }
            for point in std::iter::once(&mut p.start).chain(&mut p.homes) {
                let l = lines.next()?;
                if l == "-" {
                    *point = None;
                    continue;
                }
                let mut xyz = l.split_whitespace();
                let mut pos = [0.0f32; 3];
                for x in &mut pos {
                    *x = xyz.next()?.parse().ok()?;
                    if !x.is_finite() || x.abs() > 100000.0 {
                        return None;
                    }
                }
                if xyz.next().is_some() {
                    return None;
                }
                *point = Some(pos);
            }
            if p.upgraded
                .iter()
                .zip(p.homes)
                .any(|(up, h)| *up && h.is_none())
                || (p.homes.iter().any(Option::is_some) && p.homes[p.current].is_none())
            {
                return None;
            }
        }
        lines.next().is_none().then_some(book)
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Action {
    Create,
    Profile(usize),
    Career(usize),
    Home(usize),
    Shift,
    Cancel,
    Rest,
    Eat,
    Break,
    Party,
    Upgrade,
    Guest(usize),
    Furniture(usize),
    Garage,
    Wardrobe,
}
#[derive(Clone, Copy, Default, PartialEq)]
enum PageLife {
    #[default]
    Today,
    Profiles,
    Jobs,
    Homes,
    Visitors,
    Decor,
}
#[derive(Default)]
pub(super) struct Life {
    book: Book,
    prev: Option<String>,
    locked: bool,
    page: PageLife,
    pending: Option<Action>,
    draft: Option<Character>,
    letter: Option<usize>,
    old_name: String,
}
impl Life {
    fn path(ini: &Path) -> std::path::PathBuf {
        ini.with_file_name("ram-assist").join("vice-life.txt")
    }
    pub(super) fn load(ini: &Path) -> Self {
        let file = Self::path(ini);
        let mut l = Self::default();
        if file.metadata().is_ok_and(|m| m.len() > 4096) {
            l.locked = true;
        } else {
            match read_settings(&file) {
                Ok(None) => {}
                Ok(Some(t)) => match Book::decode(&t) {
                    Some(b) => {
                        l.book = b;
                        l.prev = Some(t);
                    }
                    None => l.locked = true,
                },
                Err(_) => l.locked = true,
            }
        }
        l
    }
    fn commit(&mut self, path: &Path, next: Book) -> Result<(), &'static str> {
        if self.locked {
            return Err(SAFE);
        }
        let f = Self::path(path);
        let text = next.encode();
        std::fs::create_dir_all(f.parent().unwrap())
            .and_then(|_| save(&f, self.prev.as_deref(), &text))
            .map_err(|_| "Life save changed or cannot be written. Reload before trying again.")?;
        self.prev = Some(text);
        self.book = next;
        Ok(())
    }
    pub(super) fn busy(&self) -> bool {
        self.pending.is_some() || self.draft.is_some()
    }
    fn cancel(&mut self) {
        self.pending = None;
        self.draft = None;
        self.letter = None;
    }
    fn player(&self) -> &Resident {
        &self.book.people[self.book.index]
    }
    fn apply(&mut self, file: &Path, a: Action, loc: Location) -> Result<String, &'static str> {
        if self.locked {
            return Err(SAFE);
        }
        let mut book = self.book.clone();
        let result = match a {
            Action::Profile(i) => {
                book.index = i;
                format!(
                    "Playing {}'s Life. Story model unchanged.",
                    book.people[i].person.name
                )
            }
            Action::Guest(i) | Action::Furniture(i) => {
                self.player().home(loc)?;
                let name = if matches!(a, Action::Guest(_)) {
                    GUESTS[i]
                } else {
                    DECOR[i]
                };
                spawn::life_guest(name)?;
                return Ok("Placement requested. Check the space ahead.".into());
            }
            _ => book.people[book.index].change(a, loc)?,
        };
        self.commit(file, book)?;
        Ok(result)
    }
}

enum Pick {
    Go(PageLife),
    Do(Action),
}
struct Line(&'static str, String, &'static str, String, Pick);
fn options(l: &Life, loc: Location) -> Vec<Line> {
    use Action::*;
    use PageLife::*;
    use Pick::{Do, Go};
    let p = l.player();
    let (job, _, meters, _) = CAREERS[p.work];
    let home = p.homes[p.current];
    let at_home = p.home(loc).ok();
    let address = |target| match (target, loc) {
        (Some(to), Some((from, _))) => towards(from, to),
        (Some(_), _) => "Waiting for location".to_string(),
        _ => "Find a home".to_string(),
    };
    match l.page{
        Profiles=>(0..3).map(|i|{
            let other=&l.book.people[i];
            Line(CAST[i],format!("{} / ${}",other.person.name,other.cash),if i==l.book.index{"active"}else{"select"},
              "Each resident has a separate look, wallet, career and homes. Switching Life profiles leaves your current story model alone.".into(),Do(Profile(i)))
        }).collect(),
        Homes=>(0..3).map(|i|{
            let (place,price)=HOMES[i];
            if let Some(to)=p.homes[i]{
                Line(place,address(Some(to)),if i==p.current{"home"}else{"move in"},
                    "Select to make this home your base. Follow the distance on foot to rest, invite friends and decorate. Moving in keeps every address.".into(),Do(Home(i)))
            }else{
                Line(place,format!("${price} / buy here"),"review",
                    "Stand on foot at the real doorway you want. Buy this spot with Life cash. The address stays here. Locked interiors stay locked.".into(),Do(Home(i)))
            }
        }).collect(),
        Jobs=>(0..3).map(|i|{
            let (j,m,d,base)=CAREERS[i];
            Line(j,format!("{} / {} shifts",FRIENDS[i],p.shifts[i]),if p.work==i{"current"}else{"choose"},
              format!("{} pays ${base} plus bonuses. Start and finish {} at least {d} m apart. Six raises are available.",FRIENDS[i],if m==2{"as the driver"}else{"on foot"}),Do(Career(i)))
        }).collect(),
        Visitors=>(0..3).map(|i|Line(FRIENDS[i],format!("{} / {}",GUESTS[i],if p.shifts[i]>=3{"friend"}else{"contact"}),"invite",
            "At home on foot, invite a visitor 5 m ahead using a local civilian model. Leave space. Visitors are temporary and may walk away.".into(),Do(Guest(i)))).collect(),
        Decor=>(0..3).map(|i|Line(DECOR[i],"5 m ahead".into(),"place",
            "Stand at home on foot, face an empty spot and confirm. The physical prop lasts for this scene. Your address stays saved.".into(),Do(Furniture(i)))).collect(),
        Today=>{
            let mut v=vec![
                Line("Create a character",p.person.name.clone(),"studio","Design your Life portrait, choose a name and pick a trait with a gameplay perk. The 3D story model keeps its own wardrobe.".into(),Do(Create)),
                Line("Resident",CAST[l.book.index].into(),"switch","Lucia, Jason and Mandy have separate profiles. Switching profiles does not switch the current story character.".into(),Go(Profiles)),
                Line("Career",job.into(),"jobs","Meet your contacts and choose a career. Each shift pays more as you build experience.".into(),Go(Jobs)),
            ];
            let how=if CAREERS[p.work].1==2{"as the driver"}else{"on foot"};
            if let Some(start)=p.start{
                let progress=loc.map_or("Waiting for location".into(),|(now,_)|format!("{} / {meters} m",range(now,start).floor() as u32));
                v.push(Line("Finish shift",progress,"collect",format!("Get {meters} m from your start and check in {how} for ${}. Distance is measured in a straight line.",p.reward()),Do(Shift)));
            }else{
                v.push(Line("Start shift",format!("+\u{24}{} / {meters} m",p.reward()),"work",format!("Start {how}. Close F10, travel {meters} m from here, then reopen Life and finish {how}. Keep energy above 24 and food above 17."),Do(Shift)));
            }
            v.extend([
                Line("Homes",address(home),"browse","Walk to any address you like, pick a home and confirm. Your first place costs $1200. Return on foot to use the amenities.".into(),Go(Homes)),
                Line("Sleep until morning",at_home.map_or("At home only",|i|HOMES[i].0).into(),"rest","Sleep at a home to start a new Life day with full energy and breakfast. The story clock stays the same.".into(),Do(Rest)),
                Line("Grab a bite",if at_home.is_some(){"Home cooking / free"}else if p.cash>=25{"Takeout / $25"}else{"Free snack"}.into(),"eat","Get out on foot. Cook for free at any owned home or grab takeout elsewhere. A snack is free if cash is tight.".into(),Do(Eat)),
                Line("Take a breather","+35 energy".into(),"free","Step out of the car and take a short break. A free way to recover even before your first home.".into(),Do(Break)),
                Line("House party",if at_home.is_some_and(|i|p.upgraded[i]){"Free / social boost"}else{"$50 / social boost"}.into(),"host","At home on foot, fill Social for an $80 work bonus at 75 or higher. Use Invite a friend for a visitor in your scene.".into(),Do(Party)),
                Line("Invite a friend",FRIENDS[p.work].into(),"guests","Bring a guest to your address. Work three shifts with a contact to see their friend badge.".into(),Go(Visitors)),
                Line("Home decor","3 props".into(),"place","Bring out a bench or beach gear. Pick an item, find a clear area at home and confirm.".into(),Go(Decor)),
                Line("Upgrade kitchen",if at_home.is_some_and(|i|p.upgraded[i]){"Installed"}else{"$250"}.into(),"upgrade","Upgrade the home where you are standing. Full breakfast after resting and free parties for this address.".into(),Do(Upgrade)),
                Line("Dream Garage","3 display bays".into(),"open","Open your real showroom controls. Find a wide, clear spot before placing your three cars.".into(),Do(Garage)),
                Line("Wardrobe","Player options".into(),"open","Open Player options for the current character. Mandy outfits require the separate mod. Life portraits do not replace game models.".into(),Do(Wardrobe)),
            ]);
            if p.start.is_some(){v.push(Line("Cancel shift","No pay".into(),"cancel","End this shift without spending energy. Your career remains active.".into(),Do(Cancel)));}
            v
        }
    }
}

pub(super) fn close_editor(s: &mut State) {
    if s.menu.life.draft.is_some() {
        s.menu.cursor[LIFE] = 0;
        s.menu.top[LIFE] = 0;
    }
    s.menu.life.cancel();
}
fn jump(s: &mut State, page: PageLife, at: usize) {
    s.menu.life.cancel();
    s.menu.life.page = page;
    s.menu.cursor[LIFE] = at;
    s.menu.top[LIFE] = 0;
    scroll(s);
}
fn step(i: usize, n: usize, forward: bool) -> usize {
    (i + if forward { 1 } else { n - 1 }) % n
}
fn studio(s: &mut State, a: u32) {
    let at = s.menu.cursor[LIFE];
    let l = &mut s.menu.life;
    let draft = l.draft.as_mut().unwrap();
    if let Some(i) = l.letter {
        if a & BACK != 0 {
            draft.name = l.old_name.clone();
            l.letter = None;
        } else if a & CONFIRM != 0 {
            if draft.name.trim().is_empty() {
                s.menu.note = Some("Choose at least one letter.".into());
                return;
            }
            draft.name = draft.name.trim().into();
            l.letter = None;
        } else if a & (LEFT | RIGHT) != 0 {
            l.letter = Some(step(i, 12, a & RIGHT != 0));
        } else if a & (UP | DOWN) != 0 {
            let mut bytes = draft.name.as_bytes().to_vec();
            bytes.resize(12, b' ');
            let index = ALPHABET.iter().position(|&v| v == bytes[i]).unwrap_or(0);
            bytes[i] = ALPHABET[step(index, ALPHABET.len(), a & UP != 0)];
            draft.name = String::from_utf8(bytes).unwrap();
        }
        return;
    }
    if a & BACK != 0 {
        jump(s, PageLife::Today, 0);
        return;
    }
    if a & (UP | DOWN) != 0 {
        s.menu.cursor[LIFE] = step(at, 14, a & DOWN != 0);
        scroll(s);
    } else if at == 0 && a & CONFIRM != 0 {
        l.old_name = draft.name.clone();
        l.letter = Some(0);
    } else if (1..=11).contains(&at) && a & (LEFT | RIGHT | CONFIRM) != 0 {
        let k = at - 1;
        draft.look[k] = step(draft.look[k], STYLES[k].1.len(), a & LEFT == 0);
    } else if at == 12 && a & CONFIRM != 0 {
        draft.shuffle();
    } else if at == 13 && a & CONFIRM != 0 {
        let mut next = l.book.clone();
        next.people[next.index].person = draft.clone();
        match l.commit(&s.path, next) {
            Ok(()) => {
                jump(s, PageLife::Today, 0);
                s.menu.note = Some("Character saved. Your career and home are unchanged.".into());
            }
            Err(e) => s.menu.note = Some(e.into()),
        }
    }
}
pub(super) fn act(s: &mut State, a: u32) {
    use Action::*;
    if s.menu.life.draft.is_some() {
        return studio(s, a);
    }
    let loc = visor::life_location();
    let l = &mut s.menu.life;
    let at = s.menu.cursor[LIFE];
    let page = l.page;
    if let Some(pending) = l.pending {
        if a & BACK != 0 {
            l.cancel();
        } else if a & CONFIRM != 0 {
            l.cancel();
            let result = l.apply(&s.path, pending, loc);
            if result.is_ok()
                && matches!(page, PageLife::Jobs | PageLife::Profiles | PageLife::Homes)
            {
                jump(
                    s,
                    PageLife::Today,
                    match page {
                        PageLife::Jobs => 3,
                        PageLife::Homes => 4,
                        _ => 0,
                    },
                );
            }
            // The plugin reports placements asynchronously. Leave the status
            // line free for its result unless the request itself failed.
            s.menu.note = if matches!(pending, Guest(_) | Furniture(_)) {
                result.err().map(String::from)
            } else {
                Some(result.unwrap_or_else(String::from))
            };
            scroll_after_action(s);
        }
        return;
    }
    if page != PageLife::Today && a & BACK != 0 {
        let origin = match page {
            PageLife::Profiles => 1,
            PageLife::Jobs => 2,
            PageLife::Homes => 4,
            PageLife::Visitors => 9,
            PageLife::Decor => 10,
            _ => 0,
        };
        return jump(s, PageLife::Today, origin);
    }
    let lines = options(l, loc);
    if navigate(s, a, lines.len()) || a & CONFIRM == 0 {
        return;
    }
    let Some(line) = lines.get(at) else {
        return;
    };
    let l = &mut s.menu.life;
    match line.4 {
        Pick::Go(next) => jump(s, next, 0),
        Pick::Do(Garage) => spawn::garage::dream(s),
        Pick::Do(Wardrobe) => {
            s.menu.page = PLAYER;
            s.menu.cursor[PLAYER] = spawn::wardrobe_index(&s.menu.spawn);
            scroll(s);
        }
        Pick::Do(Create) => {
            l.draft = Some(l.player().person.clone());
            s.menu.cursor[LIFE] = 0;
            s.menu.top[LIFE] = 0;
        }
        Pick::Do(do_it) => l.pending = Some(do_it),
    }
}
fn scroll_after_action(s: &mut State) {
    let max = options(&s.menu.life, None).len() - 1;
    s.menu.cursor[LIFE] = s.menu.cursor[LIFE].min(max);
    scroll(s);
}
pub(super) fn keys(s: &State, pad: bool) -> &'static str {
    let l = &s.menu.life;
    match (
        l.draft.is_some(),
        l.letter.is_some(),
        l.pending.is_some(),
        pad,
    ) {
        (_, true, _, true) => "Left/Right Cursor   Up/Down Letter   A Accept   B Cancel",
        (_, true, _, _) => "Left/Right cursor   Up/Down letter   Enter accept   Esc cancel",
        (true, _, _, true) => "Up/Down Move   Left/Right Change   A Select   B Discard",
        (true, _, _, _) => "Up/Down move   Left/Right change   Enter select   Esc discard",
        (_, _, true, true) => "A Confirm   B Cancel",
        (_, _, true, _) => "Enter confirm   Esc cancel",
        (_, _, _, true) => "Up/Down Move   A Select   B Back   LB/RB Tabs   LT Garage",
        _ => "Up/Down move   Enter select   Esc back   Left/Right tabs   G Garage",
    }
}
pub(super) fn decorate(s: &State, spans: &mut Vec<Span>) {
    let l = &s.menu.life;
    let at = s.menu.cursor[LIFE];
    let p = if l.page == PageLife::Profiles {
        &l.book.people[at.min(2)]
    } else {
        l.player()
    };
    let h = if l.page == PageLife::Homes {
        at.min(2)
    } else {
        p.current
    };
    let look = l.draft.as_ref().unwrap_or(&p.person).look;
    let attrs = [
        p.energy as usize,
        p.food as usize,
        p.social as usize,
        h,
        look[0],
        usize::from(p.homes[h].is_some()),
        usize::from(l.draft.is_some()),
    ];
    for (j, v) in attrs.iter().chain(&look[1..10]).enumerate() {
        spans.push(span(111 + j as u16, v.to_string(), Tone::Dim));
    }
}
pub(super) fn show(s: &State) {
    let l = &s.menu.life;
    let p = l.player();
    let at = s.menu.cursor[LIFE];
    let top = s.menu.top[LIFE];
    let loc = visor::life_location();
    if let Some(d) = &l.draft {
        let mut name = d.name.clone();
        if let Some(k) = l.letter {
            name = format!("{name:12}");
            name.insert(k + 1, ']');
            name.insert(k, '[');
        }
        let mut rows = vec![("Name".into(), name, "edit")];
        for (i, (label, opts)) in STYLES.iter().enumerate() {
            rows.push((
                label.to_string(),
                format!("< {} >", opts[d.look[i]]),
                "choose",
            ));
        }
        rows.push(("Shuffle look".into(), "Keep name and trait".into(), "roll"));
        rows.push(("Save character".into(), CAST[l.book.index].into(), "save"));
        let help = match at {
            0 if l.letter.is_some() => {
                "Move left or right. Use Up or Down to cycle letters. Choose spaces to erase. Press {select} when done."
            }
            0 => {
                "Choose up to 12 letters for your Life name. This portrait lives in F10 and leaves the 3D story character unchanged."
            }
            11 => [
                "Energizer uses 18 energy per shift instead of 25.",
                "People person loses only 4 social per shift. Keep 75 for an $80 bonus.",
                "Foodie uses only 12 food per shift instead of 18.",
            ][d.look[10]],
            12 => "Try a new combination of all ten looks. Your name and trait stay the same.",
            13 => {
                "Keep this portrait, name and trait for this resident. Your Life wallet, homes and progress stay with you."
            }
            _ => {
                "Use Left and Right to see your choice in the mirror. Save character keeps your look in Vice Life."
            }
        };
        extra_panel(
            s,
            "Vice Life / Character studio",
            rows.len(),
            rows.into_iter().skip(top),
            help,
            if l.locked {
                SAFE
            } else {
                "Portrait preview   /   Save character to keep your changes"
            },
        );
        return;
    }
    let lines = options(l, loc);
    let title = format!(
        "Vice Life   /   {}   /   Day {}   /   ${}",
        p.person.name, p.day, p.cash
    );
    let help = lines.get(at).map_or("", |r| r.3.as_str());
    let status = if l.locked {
        SAFE.into()
    } else if l.pending.is_some() {
        s.menu
            .prompts
            .help("Press {select} again to confirm or {back} to cancel.")
            .into_owned()
    } else if s.menu.note.is_some() {
        String::new()
    } else if loc.is_none() {
        CONNECT.into()
    } else if matches!(l.page, PageLife::Visitors | PageLife::Decor) {
        visor::status()
    } else {
        format!(
            "{}   /   {}   /   {} shifts   /   {}",
            CAST[l.book.index],
            CAREERS[p.work].0,
            p.shifts[p.work],
            if p.homes[p.current].is_some() {
                HOMES[p.current].0
            } else {
                "Choose your first home"
            }
        )
    };
    let rows = lines.iter().enumerate().skip(top).map(|(i, r)| {
        (
            r.0.to_string(),
            r.1.clone(),
            if i == at && l.pending.is_some() {
                "confirm"
            } else {
                r.2
            },
        )
    });
    extra_panel(s, &title, lines.len(), rows, help, &status);
}
#[cfg(test)]
mod tests;
