//! Vice Life. Local roleplay state, isolated from story saves and settings.
//! Only the story plugin samples world coordinates. No game pointers in saves.
use super::*;
use crate::settings::{read_settings, save, visor};
use std::path::Path;
mod clothes;
mod creator;
mod gigs;
mod homes;
mod hunt;
mod outfits;
mod shop;
pub(super) use shop::{focus_styled, styled_names};
mod starter;
pub(super) use starter::STREET_GUIDE;
mod store;
mod studio;
mod walk;
mod wardrobe;
pub(super) mod work;
use homes::doorway_ok;
use walk::Tour;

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
type Location = Option<visor::LifeSite>;
const CONNECT: &str = "Waiting for a current location from the Vice Life story plugin.";
const FOOT: &str = "Step out onto solid ground first.";
const SAFE: &str = "Life save unavailable. Check vice-life.txt and reload.";
const CAP: u32 = 99_999_999;
const LIFE_MONEY: &[(&str, u32)] = &[
    ("Add $250", 250),
    ("Add $1,000", 1_000),
    ("Add $5,000", 5_000),
    ("Add $25,000", 25_000),
    ("Add $100,000", 100_000),
    ("Add $1,000,000", 1_000_000),
];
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
    outfit: Option<usize>,
    cash: u32,
    day: u32,
    energy: u32,
    food: u32,
    social: u32,
    work: usize,
    shifts: [u32; 3],
    start: Option<Point>,
    gigs: gigs::Record,
    homes: [Option<Point>; 3],
    // A legacy map pin has no door. New deeds also record an entrance.
    doors: [Option<Point>; 3],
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
    let (here, mode, _) = loc.ok_or(CONNECT)?;
    if mode != 1 {
        return Err(FOOT);
    }
    Ok(here)
}
fn towards(here: Point, to: Point) -> String {
    if near(here, to) {
        return "At home".into();
    }
    if range(here, to) < HOME_RADIUS && (to[2] - here[2]).abs() > 8. {
        return format!(
            "{} m {}",
            (to[2] - here[2]).abs().round(),
            if here[2] < to[2] { "up" } else { "down" }
        );
    }
    heading(here, to)
}
fn compass_index(here: Point, to: Point) -> usize {
    let x = to[0] - here[0];
    let y = to[1] - here[1];
    let angle = x.atan2(y).to_degrees().rem_euclid(360.0);
    (angle / 45.).round() as usize % 8
}
fn heading(here: Point, to: Point) -> String {
    let heading = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][compass_index(here, to)];
    let metres = range(here, to);
    if metres > 1000. {
        format!("{:.1} km {heading}", metres / 1000.)
    } else {
        format!("{} m {heading}", metres.ceil())
    }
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
            outfit: None,
            day: 1,
            energy: 100,
            food: 90,
            social: 65,
            work: i,
            shifts: [0; 3],
            start: None,
            gigs: Default::default(),
            homes: [None; 3],
            doors: [None; 3],
            current: 0,
            upgraded: [false; 3],
        }
    }
    fn home(&self, loc: Location) -> Result<usize, &'static str> {
        standing(loc)?;
        (0..3)
            .find(|&i| self.at_home(i, loc))
            .ok_or("Walk inside your home on foot. Check Homes for directions.")
    }
    fn price(&mut self, cost: u32) -> Result<(), &'static str> {
        self.cash = self
            .cash
            .checked_sub(cost)
            .ok_or("Save a little more first. Try a shift.")?;
        Ok(())
    }
    fn balance_after_credit(&self, amount: u32) -> Option<u32> {
        self.cash
            .checked_add(amount)
            .filter(|&balance| balance <= CAP)
    }
    fn after_deposit(&self, i: usize) -> Result<u32, &'static str> {
        let &(_, amount) = LIFE_MONEY.get(i).ok_or("Choose a Life money amount.")?;
        self.balance_after_credit(amount)
            .ok_or("This would exceed the $99,999,999 Life limit. No money added.")
    }
    // Never consume the job or its rewards if the full payout won't fit.
    fn collect_pay(&mut self, pay: u32) -> Result<(), &'static str> {
        self.cash = self
            .balance_after_credit(pay)
            .ok_or("Wallet full. Spend some Life money before collecting.")?;
        Ok(())
    }
    fn shift_pay(job: usize, completed: u32) -> u32 {
        CAREERS[job].3 + completed.min(6) * 45
    }
    fn quote(&self, job: usize) -> u32 {
        Self::shift_pay(job, self.shifts[job]) + if self.social >= 75 { 80 } else { 0 }
    }
    fn reward(&self) -> u32 {
        self.quote(self.work)
    }
    fn change(&mut self, action: Action, loc: Location) -> Result<String, &'static str> {
        let (job, mode, meters, _) = CAREERS[self.work];
        let trait_id = self.person.look[10];
        match action {
            Action::Gig(choice) => self.play_gig(choice, loc),
            Action::Deposit(i) => {
                self.cash = self.after_deposit(i)?;
                Ok(format!(
                    "Added ${} to {}'s Life wallet. Balance ${}.",
                    homes::money(LIFE_MONEY[i].1),
                    self.person.name,
                    homes::money(self.cash)
                ))
            }
            Action::Career(i) => {
                if self.start.is_some() {
                    return Err("Finish or cancel this shift before switching careers.");
                }
                self.work = i;
                Ok(format!("{} hired you as a {}.", FRIENDS[i], CAREERS[i].0))
            }
            Action::Home(i) => {
                self.homes[i].ok_or("Visit the property before moving in.")?;
                self.current = i;
                Ok(format!("{} is your home base.", HOMES[i].0))
            }
            Action::Deed(i, door, room) => self.purchase(i, door, room, loc),
            Action::Shift => {
                if self.gigs.active.is_some() {
                    return Err("Finish or cancel your side gig before starting work.");
                }
                let (p, m, _) = loc.ok_or(CONNECT)?;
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
                    self.collect_pay(pay)?;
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
                    if let Some(message) = self.friend_note(self.work, pay) {
                        return Ok(message);
                    }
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
                if self.start.is_some() || self.gigs.active.is_some() {
                    return Err("Finish or cancel your shift or gig before sleeping.");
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
                } else if self.waiting_at_home(loc) {
                    return Err("Waiting for interior detection. No food charge.");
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
                self.price(self.party_fee(i))?;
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
        // Leave older saves byte-compatible until someone takes a side gig.
        let gigs = self.people.iter().any(|p| p.gigs != gigs::Record::default());
        let version = if gigs { 3 } else { 2 };
        let mut t = format!("VV-LIFE-{version} {}\n", self.index);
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
            writeln!(t, "{}", p.outfit.map_or(0, |slot| slot + 1)).unwrap();
            if gigs {
                p.gigs.write(&mut t);
            }
            for point in std::iter::once(p.start).chain(p.homes).chain(p.doors) {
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
        let (header, index) = lines.next()?.split_once(' ')?;
        let legacy = match header {
            "VV-LIFE-1" => true,
            "VV-LIFE-2" | "VV-LIFE-3" => false,
            _ => return None,
        };
        book.index = index.parse().ok()?;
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
            if !legacy {
                let slot: usize = lines.next()?.parse().ok()?;
                if slot > spawn::OUTFITS.len() {
                    return None;
                }
                p.outfit = slot.checked_sub(1);
            }
            if header == "VV-LIFE-3" {
                p.gigs = gigs::Record::read(lines.next()?)?;
            }
            for point in std::iter::once(&mut p.start)
                .chain(&mut p.homes)
                .chain(p.doors.iter_mut().take(if legacy { 0 } else { 3 }))
            {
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
            if (p.start.is_some() && p.gigs.active.is_some()) || p.doors
                .iter()
                .zip(p.homes)
                .any(|(d, h)| d.is_some_and(|door| h.is_none_or(|room| !doorway_ok(door, room))))
                || p.upgraded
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
    Gig(gigs::Choice),
    Create,
    Profile(usize),
    Career(usize),
    Home(usize),
    Deed(usize, Point, Point),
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
    RandomOutfit,
    SaveMix(usize),
    Deposit(usize),
}
#[derive(Clone, Copy, Default, PartialEq)]
enum PageLife {
    #[default]
    Today,
    Clothes,
    Store,
    SavedOutfits,
    Profiles,
    Jobs,
    Gigs,
    Homes,
    Visitors,
    Decor,
    Wallet,
}
#[derive(Default)]
pub(super) struct Life {
    book: Book,
    prev: Option<String>,
    locked: bool,
    page: PageLife,
    pending: Option<Action>,
    // Revalidate the home at confirmation so a late sample cannot turn a
    // free meal into takeout or put a paid upgrade at a different address.
    reviewed_home: Option<usize>,
    draft: Option<Character>,
    job: usize,
    portrait_before: Option<[usize; 11]>,
    studio_mode: bool,
    story_editor: bool,
    bike_lab: bool,
    mandy: bool,
    // A display snapshot only. Check and Wear still revalidate the profile.
    mandy_wear: Option<&'static str>,
    clothes: [clothes::Selection; 2],
    shop: [shop::Rack; 2],
    outfits: outfits::Outfits,
    mandy_store: bool,
    life_story: bool,
    welcome: bool,
    welcome_since: Option<Instant>,
    welcome_probe: Option<Instant>,
    editor_tip: usize,
    manual_editor: bool,
    resume_draft: bool,
    fitting: Option<studio::TryOn>,
    undo_warning: Option<&'static str>,
    tour: Option<Tour>,
    hunt: Option<hunt::Hunt>,
    guide: Option<walk::HomeGuide>,
    starter: Option<starter::Guide>,
    letter: Option<usize>,
    old_name: String,
    custom_name: String,
    typing: creator::Typing,
}
impl Life {
    // The standalone test copy has no wardrobe. Play's local E-Moto pack
    // uses the same renderer, but it must not replace Mandy's outfit menu.
    fn isolated_bike_lab(loaded: bool, play: bool) -> bool {
        loaded && !play
    }

    fn has_editor(&self) -> bool {
        self.studio_mode || self.story_editor
    }

    fn refresh_mandy_mode(&mut self) -> bool {
        self.mandy_wear = if self.has_editor() || self.bike_lab {
            None
        } else {
            spawn::mandy_wear_label()
        };
        self.mandy_wear.is_some()
    }

    fn clothes_title(&self) -> String {
        let wear = self.mandy_wear.unwrap_or("Check Mandy Love");
        match (self.page, self.mandy_store) {
            (PageLife::Store, true) => format!("Store / Mandy / {} extra choices / {wear}", self.shop[1].total()),
            (PageLife::Store, false) => format!("Store   /   Jason   /   {} extra choices", self.shop[0].total()),
            (_, true) => format!("Mandy store clothes   /   {wear}"),
            (_, false) => "Change clothes   /   Jason & Mandy".into(),
        }
    }

    fn outfit_save_hint(&self) -> &'static str {
        if self.life_story {
            "Outfit changes stay in your separate Vice Life save."
        } else if self.studio_mode {
            "Outfit changes stay in your separate Studio save."
        } else {
            "Outfit changes may carry into your regular story save."
        }
    }

    fn path(ini: &Path) -> std::path::PathBuf {
        ini.with_file_name("ram-assist").join("vice-life.txt")
    }
    pub(super) fn load(ini: &Path) -> Self {
        Self::load_in(
            ini,
            visor::editor_mode(),
            std::env::var("VICE_VISOR_LIFE_STORY").as_deref() == Ok("1"),
        )
    }
    fn load_in(ini: &Path, mode: visor::EditorMode, story: bool) -> Self {
        let file = Self::path(ini);
        let mut l = Self {
            studio_mode: mode == visor::EditorMode::Studio,
            story_editor: mode == visor::EditorMode::Story,
            bike_lab: Self::isolated_bike_lab(
                larp_gpu::emoto::enabled(),
                larp_gpu::emoto::story_bikes() || std::env::var("VICE_VISOR_EMOTO").as_deref() == Ok("1"),
            ),
            life_story: mode == visor::EditorMode::Studio && story,
            welcome: mode == visor::EditorMode::Studio,
            ..Self::default()
        };
        l.mandy = l.refresh_mandy_mode();
        if file.metadata().is_ok_and(|m| m.len() > 4096) {
            l.locked = true;
        } else {
            match read_settings(&file) {
                Ok(None) if l.life_story => {
                    let names = ["Alex", "Sam", "Jordan"];
                    for (resident, name) in l.book.people.iter_mut().zip(names) {
                        resident.person.name = name.into();
                        resident.cash = gigs::STARTING_CASH;
                    }
                }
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
    // Only the dedicated, isolated Life launch can take the first menu
    // opening. F10 always works immediately, including on older plugins.
    pub(super) fn auto_open(&mut self, active: bool) -> bool {
        if !self.life_story || !self.welcome || self.locked || self.prev.is_some() {
            return false;
        }
        self.ready_for_creator(
            Instant::now(),
            active || mnk::menu_open() || larp_gpu::pipeline::holding_input(),
            visor::life_site,
        )
    }
    fn ready_for_creator(
        &mut self,
        now: Instant,
        busy: bool,
        location: impl FnOnce() -> Location,
    ) -> bool {
        if busy {
            self.welcome_since = None;
            return false;
        }
        if self.welcome_probe.is_some_and(|next| now < next) {
            return false;
        }
        // Sample at 4 Hz, not on every controller poll. Wait longer than a
        // single location's two-second lifetime and restart after stalls.
        if self
            .welcome_probe
            .is_some_and(|next| now > next + Duration::from_secs(1))
        {
            self.welcome_since = None;
        }
        self.welcome_probe = Some(now + Duration::from_millis(250));
        if !matches!(location(), Some((_, 1, _))) {
            self.welcome_since = None;
            return false;
        }
        now.duration_since(*self.welcome_since.get_or_insert(now)) >= Duration::from_millis(2500)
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
        self.reviewed_home = None;
        self.draft = None;
        self.portrait_before = None;
        self.letter = None;
        self.manual_editor = false;
    }
    fn player(&self) -> &Resident {
        &self.book.people[self.book.index]
    }
    fn apply(&mut self, file: &Path, a: Action, loc: Location) -> Result<String, &'static str> {
        if let Action::SaveMix(i) = a {
            return self.outfits.store(file, self.mandy_store, i);
        }
        if self.locked {
            return Err(SAFE);
        }
        // A reviewed address can go stale while the player reads the
        // price. Require the same live walk until confirmation.
        if let Action::Deed(i, door, room) = a
            && self.checked_door(i, room)? != door
        {
            return Err("The door changed. Review your home again.");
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
        if matches!(a, Action::Profile(_) | Action::Deed(..) | Action::Home(_)) {
            self.hunt = None;
            self.tour = None;
            self.guide = None;
            self.starter = None;
        }
        Ok(result)
    }
}

#[derive(PartialEq)]
enum Pick {
    Go(PageLife),
    OtherWardrobe,
    Do(Action),
    Dress(u32, &'static str),
    View(usize),
    GuideHome,
    Starter,
    StopTour,
}
struct Line(&'static str, String, &'static str, String, Pick);
fn options(l: &Life, loc: Location) -> Vec<Line> {
    options_on(l, loc, l.page)
}
pub(super) fn directory(l: &Life) -> Vec<&'static str> {
    options_on(l, None, PageLife::Today).into_iter().map(|line| line.0).collect()
}
pub(super) fn focus_today(s: &mut State, at: usize) {
    s.menu.page = LIFE;
    // Locating a command does not abandon an active tour or starter walk.
    s.menu.life.hunt = None;
    s.menu.life.page = PageLife::Today;
    s.menu.cursor[LIFE] = at;
    s.menu.top[LIFE] = 0;
    scroll(s);
}
fn options_on(l: &Life, loc: Location, page: PageLife) -> Vec<Line> {
    use Action::*;
    use PageLife::*;
    use self::Pick::{Do, Go};
    let p = l.player();
    let (job, _, meters, _) = CAREERS[p.work];
    let at_home = p.home(loc).ok();
    match page{
        Store => l.shop[usize::from(l.mandy_store)].rows(),
        Clothes => {
            let selection = &l.clothes[usize::from(l.mandy_store)];
            clothes::rows(&selection.choices, selection.random, l.mandy_store)
        },
        SavedOutfits => l.outfits.rows(l.mandy_store, l.pending),
        Profiles=>(0..3).map(|i|{
            let other=&l.book.people[i];
            let label = if l.life_story { ["Resident 1", "Resident 2", "Resident 3"][i] } else { CAST[i] };
            Line(label,format!("{} / ${}",other.person.name,other.cash),if i==l.book.index{"active"}else{"select"},
              "Each resident has a separate portrait, wallet, career and homes. Switching Life profiles leaves your current 3D look alone.".into(),Do(Profile(i)))
        }).collect(),
        Homes=>l.listings(loc),
        Gigs=>p.gig_rows(loc),
        Wallet => LIFE_MONEY.iter().enumerate().map(|(i, &(label, _))| {
            let (value, tag, help) = match p.after_deposit(i) {
                Ok(total) => (
                    format!("To ${}", homes::money(total)),
                    "review",
                    format!(
                        "{label} to {}'s Vice Life wallet? ${} becomes ${}. Story money stays the same.",
                        p.person.name, homes::money(p.cash), homes::money(total)
                    ),
                ),
                Err(reason) => ("Over limit".into(), "full", reason.into()),
            };
            Line(label, value, tag, help, Do(Deposit(i)))
        }).collect(),
        Jobs=>(0..3).map(|i|{
            let (j,m,d,_)=CAREERS[i];
            Line(j,format!("{} / {} shifts",FRIENDS[i],p.shifts[i]),if p.work==i{"current"}else{"choose"},
              format!("{} offers ${} for your next shift. Start and finish {} at least {d} m apart. Pay includes current bonuses.",FRIENDS[i],p.quote(i),if m==2{"as the driver"}else{"on foot"}),Do(Career(i)))
        }).collect(),
        Visitors=>(0..3).map(|i|Line(FRIENDS[i],format!("{} / {}",GUESTS[i],if p.contact_jobs(i)>=3{"friend"}else{"contact"}),"invite",
            "At home on foot, invite a visitor 5 m ahead using a local civilian model. Leave space. Visitors are temporary and may walk away.".into(),Do(Guest(i)))).collect(),
        Decor=>(0..3).map(|i|Line(DECOR[i],"5 m ahead".into(),"place",
            "Stand at home on foot, face an empty spot and confirm. The physical prop lasts for this scene. Your address stays saved.".into(),Do(Furniture(i)))).collect(),
        Today=>{
            let mut v=Vec::with_capacity(18);
            if l.has_editor() {
                let hint = if l.story_editor {
                    "Press {select} for Clothes or {pin} for saved Outfits. Use {editor_tabs} to switch tabs. Changes may carry into your regular save."
                } else {
                    "Press {select} for Clothes or {pin} for Outfits to save or wear a set. Use {editor_tabs} to switch tabs."
                };
                v.push(Line("Change clothes","Live wardrobe".into(),"open",hint.into(),Do(Wardrobe)));
            } else if l.bike_lab {
                v.push(Line("Change clothes","Off in bike lab".into(),"help",
                    "Exit the bike lab and choose Play Vice Life in the launcher. On foot, open Life > Change clothes. Vice Life uses its own save.".into(),
                    Do(Wardrobe)));
            } else if l.mandy {
                v.push(Line("Change clothes", "Jason & Mandy".into(), "open",
                    "{select} for Jason or {pin} for Mandy. Browse without changing characters. Mandy needs Own + game gear to wear store clothes. {studio} opens that setting for review.".into(),
                    Go(Clothes)));
            }
            if l.has_editor() {
                v.push(Line("Random outfit","Clothes only".into(),"roll",
                    "Press {select} to try a new outfit on Lucia or Jason. Your face, hair and Life profile stay the same.".into(),
                    Do(RandomOutfit)));
            }
            if l.has_editor() && l.prev.is_some() {
                v.push(Line("Edit resident",p.person.name.clone(),"edit",
                    "Change your appearance, name, trait, career or portrait. Keep your home, wallet and progress.".into(),Do(Create)));
            } else {
                v.push(Line("Create a character",p.person.name.clone(),"studio","Build your life here. Pick your look, name, personality and first job. A portrait for the Life menu is optional.".into(),Do(Create)));
            }
            v.extend([
                Line("Resident",if l.life_story { p.person.name.clone() } else { CAST[l.book.index].into() },"switch",
                    if l.life_story { "Switch Life profiles here. To change your 3D look, use Saved characters in the editor." }
                    else { "Lucia, Jason and Mandy have separate profiles. Switching profiles does not switch the current story character." }.into(),Go(Profiles)),
                Line("Career",job.into(),"jobs","Meet your contacts and choose a career. Each shift pays more as you build experience.".into(),Go(Jobs)),
            ]);
            if l.life_story || p.gigs.active.is_some() {
                v.push(p.gig_link(loc));
            }
            let how=if CAREERS[p.work].1==2{"as the driver"}else{"on foot"};
            if let Some(start)=p.start{
                let progress=loc.map_or("Waiting for location".into(),|(now,_,_)|format!("{} / {meters} m",range(now,start).floor() as u32));
                v.push(Line("Finish shift",progress,"collect",format!("Get {meters} m from your start and check in {how} for ${}. Distance is measured in a straight line.",p.reward()),Do(Shift)));
            }else{
                v.push(Line("Start shift",format!("+\u{24}{} / {meters} m",p.reward()),"work",format!("Start {how}. Close F10, travel {meters} m from here, then reopen Life and finish {how}. Keep energy above 24 and food above 17."),Do(Shift)));
            }
            v.extend([
                Line("Homes",p.directions(p.current,loc),"browse",if l.offers_starter() {
                    "Pick a price tier at a door you can enter, or try Starter address for a free compass guide. You can tour before you can afford a home.".into()
                } else { p.home_hint(loc) },Go(Homes)),
                Line("Sleep until morning",at_home.map_or("At home only",|i|HOMES[i].0).into(),"rest","Sleep at a home to start a new Life day with full energy and breakfast. The story clock stays the same.".into(),Do(Rest)),
                Line("Grab a bite",if at_home.is_some(){"Home cooking / free"}else if p.waiting_at_home(loc){"Checking location"}else if p.cash>=25{"Takeout / $25"}else{"Free snack"}.into(),"eat","Get out on foot. Cook for free at any owned home or grab takeout elsewhere. A snack is free if cash is tight.".into(),Do(Eat)),
                Line("Take a breather","+35 energy".into(),"free","Step out of the car and take a short break. A free way to recover even before your first home.".into(),Do(Break)),
                Line("House party",match at_home.map(|i|p.party_fee(i)){None=>"At home only", Some(0)=>"Free / social boost",Some(25)=>"$25 / friend rate",_=>"$50 / social boost"}.into(),"host","At home on foot, fill Social for an $80 work bonus. Friends halve the cost. A kitchen upgrade makes it free.".into(),Do(Party)),
                Line("Invite a friend",FRIENDS[p.work].into(),"guests","Bring a guest home. Three jobs with one contact earn friendship. Kiki counts deliveries, Jo counts runs and all three count their career shifts.".into(),Go(Visitors)),
                Line("Home decor","3 props".into(),"place","Bring out a bench or beach gear. Pick an item, find a clear area at home and confirm.".into(),Go(Decor)),
                Line("Upgrade kitchen",if at_home.is_some_and(|i|p.upgraded[i]){"Installed"}else{"$250"}.into(),"upgrade","Upgrade the home where you are standing. Full breakfast after resting and free parties for this address.".into(),Do(Upgrade)),
                Line("Dream Garage","3 display bays".into(),"open","Open your real showroom controls. Find a wide, clear spot before placing your three cars.".into(),Do(Garage)),
            ]);
            if !l.has_editor() && !l.bike_lab && !l.mandy {
                v.push(Line("Wardrobe","Player options".into(),"open","Open Player options for the current character. Mandy outfits require the separate mod. Try live looks in Create a character.".into(),Do(Wardrobe)));
            }
            if p.start.is_some(){v.push(Line("Cancel shift","No pay".into(),"cancel","End this shift without spending energy. Your career remains active.".into(),Do(Cancel)));}
            v.push(Line("Add Life money",format!("${}", homes::money(p.cash)),"open",
                "Choose an amount for this resident's Vice Life wallet. Spend it on homes, meals and upgrades. Story money stays separate.".into(),
                Go(Wallet)));
            v
        }
    }
}

// Refresh at menu open, on a Player edit and before a clothing request.
// Keep file reads out of the menu's periodic redraws.
pub(super) fn refresh_mandy(s: &mut State) {
    let l = &mut s.menu.life;
    let active = l.refresh_mandy_mode();
    if active != l.mandy {
        l.mandy = active;
        if matches!(l.page, PageLife::Today | PageLife::Clothes | PageLife::Store | PageLife::SavedOutfits) && !l.busy() {
            l.page = PageLife::Today;
            s.menu.cursor[LIFE] = 0;
            s.menu.top[LIFE] = 0;
        }
    }
}

pub(super) fn jason_summary() -> String {
    clothes::summary()
}

pub(super) fn open_jason_clothes(s: &mut State) {
    open_clothes(s, false);
}

pub(super) fn open_mandy_clothes(s: &mut State) {
    open_clothes(s, true);
}

pub(super) fn quick_matches(mandy: bool) -> impl Iterator<Item = clothes::QuickPick> {
    clothes::quick_picks(mandy)
}

pub(super) fn focus_quick(s: &mut State, mandy: bool, slot: usize, choice: usize) -> bool {
    if s.menu.life.busy() || s.menu.spawn.busy() || s.menu.edit.is_some()
        || !s.menu.life.refresh_mandy_mode()
        || !quick_matches(mandy).any(|p| p.slot == slot && p.choice == choice)
    {
        return false;
    }
    s.menu.life.mandy = true;
    prepare_clothes(s, mandy);
    s.menu.life.clothes[usize::from(mandy)].choices[slot] = choice;
    jump(s, PageLife::Clothes, slot - usize::from(mandy));
    true
}

pub(super) fn store_matches(
    mandy: bool,
) -> impl Iterator<Item = (u16, &'static str, &'static str, &'static str)> {
    let picker = store::Picker::new(mandy);
    (1..=picker.total() as u16).filter_map(move |key| {
        picker.lookup(key).map(|item| (key, item.layer, item.product, item.color))
    })
}

// Recheck the active profile after Find. As in the manual browser, game gear
// is required only when checking or wearing a piece. Locating one is local.
pub(super) fn focus_store(s: &mut State, mandy: bool, key: u16) -> bool {
    if s.menu.life.busy() || s.menu.spawn.busy() || s.menu.edit.is_some()
        || !s.menu.life.refresh_mandy_mode()
    {
        return false;
    }
    let l = &mut s.menu.life;
    if !l.shop[usize::from(mandy)].select(mandy, key) {
        return false;
    }
    l.mandy = true;
    prepare_clothes(s, mandy);
    jump(s, PageLife::Store, shop::PRODUCT);
    true
}

fn open_clothes(s: &mut State, mandy: bool) {
    refresh_mandy(s);
    if !s.menu.life.mandy || s.menu.life.busy() {
        s.menu.note = Some("Open Life > Change clothes in free play.".into());
        return;
    }
    prepare_clothes(s, mandy);
    jump(s, PageLife::Clothes, 0);
}

fn prepare_clothes(s: &mut State, mandy: bool) {
    s.menu.page = LIFE;
    s.menu.life.mandy_store = mandy;
    let selection = &mut s.menu.life.clothes[usize::from(mandy)];
    if selection.random.is_none() {
        selection.random = clothes::shuffle(None, mandy);
    }
}

pub(super) fn first_open(s: &mut State) {
    refresh_mandy(s);
    if std::mem::take(&mut s.menu.life.welcome) {
        s.menu.page = LIFE;
        if s.menu.life.prev.is_none() && !s.menu.life.locked {
            creator::begin(s);
        } else if s.menu.life.life_story && !s.menu.life.locked {
            let p = s.menu.life.player();
            let greeting = format!(
                "Welcome back, {}. Day {} in Vice City.",
                p.person.name, p.day
            );
            story_focus(s);
            s.menu.note = Some(greeting);
        }
    }
}

// Focus an existing row. A welcome must never start work, spend money,
// change the live character or move the player without a separate action.
fn story_focus(s: &mut State) {
    let p = s.menu.life.player();
    let target = if p.gigs.active.is_some()
        || (p.start.is_none() && p.homes[p.current].is_none() && p.cash < HOMES[0].1)
    {
        Pick::Go(PageLife::Gigs)
    } else if p.start.is_some() || p.homes[p.current].is_some() {
        Pick::Do(Action::Shift)
    } else {
        Pick::Go(PageLife::Homes)
    };
    today(s, target);
}
pub(super) fn appearance_key(s: &mut State, raw: &[u8]) -> bool {
    // F5 goes directly to the editor plugin. Hide our card and release
    // capture, preserving only the in-progress Life character draft.
    let l = &s.menu.life;
    if s.menu.page != LIFE || !l.has_editor() || !raw.contains(&0x74) {
        return false;
    }
    if l.draft.is_some() && l.portrait_before.is_none() && l.letter.is_none() {
        creator::handoff(s);
        return true;
    }
    if l.page == PageLife::Today && !l.busy() {
        // The editor sees F5 itself. Signalling the event as well would open it twice.
        close_with(s, CONFIRM | NEXT_PAGE | RIGHT);
        return true;
    }
    false
}
pub(super) fn ignore_held_name_keys(s: &mut State, raw: &[u8]) {
    if s.menu.page == LIFE && s.menu.life.letter.is_some() {
        s.menu.life.typing.ignore_held(raw);
    }
}
pub(super) fn type_name(s: &mut State, raw: &[u8]) -> bool {
    let l = &mut s.menu.life;
    if s.menu.page != LIFE {
        return false;
    }
    let (Some(cursor), Some(draft)) = (l.letter.as_mut(), l.draft.as_mut()) else {
        return false;
    };
    if l.typing.update(raw, &mut draft.name, cursor) {
        s.menu.note = None;
        s.menu.prompts = prompts::Device::Keyboard;
        return true;
    }
    false
}
pub(super) fn close_editor(s: &mut State) {
    if std::mem::take(&mut s.menu.life.resume_draft) {
        return;
    }
    studio::undo_on_close(&mut s.menu.life);
    if s.menu.life.draft.is_some() {
        return today(s, Pick::Do(Action::Create));
    }
    s.menu.life.cancel();
}
fn jump(s: &mut State, page: PageLife, at: usize) {
    s.menu.life.cancel();
    s.menu.life.hunt = None;
    if page != PageLife::Homes {
        s.menu.life.tour = None;
        s.menu.life.starter = None;
    }
    s.menu.life.page = page;
    s.menu.cursor[LIFE] = at;
    s.menu.top[LIFE] = 0;
    scroll(s);
}
// Editor sessions put the live wardrobe first. Return by destination so navigation
// still lands on the right row for both editions and during a shift.
fn today(s: &mut State, target: Pick) {
    jump(s, PageLife::Today, 0);
    s.menu.cursor[LIFE] = options(&s.menu.life, None)
        .iter()
        .position(|line| line.4 == target)
        .unwrap_or(0);
    scroll(s);
}
fn step(i: usize, n: usize, forward: bool) -> usize {
    (i + if forward { 1 } else { n - 1 }) % n
}
fn studio(s: &mut State, a: u32) {
    if s.menu.life.fitting.is_some() {
        return studio::act(s, a);
    }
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
            l.custom_name = draft.name.clone();
            l.letter = None;
        } else if a & (LEFT | RIGHT) != 0 {
            l.typing.place_cursor();
            l.letter = Some(step(i, 12, a & RIGHT != 0));
        } else if a & (UP | DOWN) != 0 {
            l.typing.place_cursor();
            let mut bytes = draft.name.as_bytes().to_vec();
            bytes.resize(12, b' ');
            let index = ALPHABET.iter().position(|&v| v == bytes[i]).unwrap_or(0);
            bytes[i] = ALPHABET[step(index, ALPHABET.len(), a & UP != 0)];
            draft.name = String::from_utf8(bytes).unwrap();
        }
        return;
    }
    if l.portrait_before.is_some() {
        creator::portrait_input(s, a);
    } else {
        creator::input(s, a);
    }
}
pub(super) fn act(s: &mut State, a: u32) {
    s.menu.life.undo_warning = None;
    if s.menu.life.draft.is_some() {
        return studio(s, a);
    }
    act_at(s, a, visor::life_site())
}

// Simultaneous Check + Wear still checks a copy. If Check was already
// held, only Wear is fresh. Never turn that second press into a live edit.
fn wear_while_check_held(a: u32, held: u32) -> bool {
    a & CONFIRM != 0 && a & PIN == 0 && held & PIN != 0
}

const RELEASE_CHECK: &str = "Release both buttons, then press Wear again.";

fn mandy_gear_hint(device: prompts::Device) -> String {
    device.help("Go to Life > Change clothes and press {studio} to review Own + game gear.").into_owned()
}

fn act_at(s: &mut State, a: u32, loc: Location) {
    use Action::*;
    let l = &mut s.menu.life;
    let at = s.menu.cursor[LIFE];
    let page = l.page;
    if page == PageLife::Store {
        return shop::act(s, a);
    }
    if let Some(pending) = l.pending {
        if a & BACK != 0 {
            l.cancel();
        } else if matches!(pending, SaveMix(_)) && (a != CONFIRM || s.menu.held & !CONFIRM != 0) {
            // Require a fresh, unambiguous press after the review appears.
            // The pad router masks shortcuts while a review is open. A
            // held trigger must not turn a chord into a bare confirmation.
            return;
        } else if a & CONFIRM != 0 {
            let changed = matches!(
                pending,
                Eat | Party | Upgrade | Rest | Furniture(_) | Guest(_)
            ) && l.player().home(loc).ok() != l.reviewed_home;
            l.cancel();
            let result = if changed {
                Err("Your location changed. Review again. No charge.")
            } else {
                l.apply(&s.path, pending, loc)
            };
            if result.is_ok() && page == PageLife::Gigs {
                s.menu.cursor[LIFE] = 0;
                s.menu.top[LIFE] = 0;
            }
            if result.is_ok()
                && matches!(page, PageLife::Jobs | PageLife::Profiles | PageLife::Homes)
            {
                today(
                    s,
                    match page {
                        PageLife::Jobs => Pick::Do(Shift),
                        PageLife::Homes => Pick::Go(PageLife::Homes),
                        _ => Pick::Do(Create),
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
    if page == PageLife::Homes && (l.hunt.is_some() || a & PIN != 0) {
        return hunt::act(s, a, loc);
    }
    if page == PageLife::SavedOutfits && a & BACK != 0 {
        let source = l.outfits.source;
        let parent = if l.outfits.expanded() { PageLife::Store } else { PageLife::Clothes };
        return jump(s, parent, source);
    }
    if page == PageLife::SavedOutfits && a & STUDIO_KEY != 0 { return; }
    if page != PageLife::Today && a & BACK != 0 {
        return today(s, Pick::Go(page));
    }
    let mandy = l.mandy_store;
    let slot = clothes::slot(at, mandy);
    let whole = page == PageLife::Clothes && matches!(slot, 0 | clothes::MIX_ROW | clothes::RANDOM_ROW);
    if whole && a & STUDIO_KEY != 0 {
        if let Some(Line(_, _, _, _, Pick::Dress(id, _))) = options(l, loc).get(at) {
            match outfits::Outfits::open(&s.path, mandy, at, *id) {
                Ok(slots) => {
                    l.outfits = slots;
                    jump(s, PageLife::SavedOutfits, 0);
                }
                Err(reason) => s.menu.note = Some(reason.into()),
            }
        }
        return;
    }
    if page == PageLife::Clothes && a & (LEFT | RIGHT | STUDIO_KEY) != 0 {
        let selection = &mut l.clothes[usize::from(mandy)];
        if slot == clothes::RANDOM_ROW && a & (LEFT | RIGHT) != 0 {
            selection.random = clothes::shuffle(selection.random, mandy);
            s.menu.note = Some("New random outfit. Check it or wear it on foot.".into());
        } else if slot < clothes::MIX_ROW {
            clothes::cycle(&mut selection.choices, slot, a & RIGHT != 0, mandy, a & STUDIO_KEY != 0);
        }
        return;
    }
    let lines = options(l, loc);
    // Check wins over a simultaneous Wear. Never turn a check into an edit.
    let check_mix = whole && a & PIN != 0;
    let quick_piece = page == PageLife::Clothes && (1..clothes::MIX_ROW).contains(&slot)
        && lines.get(at).is_some_and(|line| matches!(line.4, Pick::Dress(id, _) if id != 0));
    let check_piece = quick_piece && a & PIN != 0;
    if (quick_piece || whole) && wear_while_check_held(a, s.menu.held) {
        s.menu.note = Some(RELEASE_CHECK.into());
        return;
    }
    let save_mix = page == PageLife::SavedOutfits && a & PIN != 0;
    let outfits = l.has_editor() && a & PIN != 0
        && lines.get(at).is_some_and(|line| line.4 == Pick::Do(Wardrobe));
    // Pick a wardrobe explicitly. The Life resident and the story character
    // are independent. Opening a list must never switch the active player.
    let dual_wardrobe = page == PageLife::Today && l.mandy
        && lines.get(at).is_some_and(|line| line.4 == Pick::Go(PageLife::Clothes));
    if dual_wardrobe && a == STUDIO_KEY {
        return spawn::review_mandy_gear(s);
    }
    let mandy_shortcut = dual_wardrobe && a & PIN != 0;
    if navigate(s, a, lines.len()) || (a & CONFIRM == 0 && !check_mix && !check_piece && !outfits && !save_mix && !mandy_shortcut) {
        return;
    }
    let Some(line) = lines.get(at) else {
        return;
    };
    let l = &mut s.menu.life;
    match line.4 {
        Pick::View(i) => match l.review(i, loc) {
            Err(why) => s.menu.note = Some(why.into()),
            Ok(()) if l.pending.is_none() => close_with(s, CONFIRM),
            Ok(()) => {}
        },
        Pick::Starter => starter::select(s, loc),
        Pick::GuideHome => {
            if l.guide.take().is_some() {
                s.menu.note = Some("Home guidance stopped. Address unchanged.".into());
            } else if l.tour.is_some() {
                s.menu.note = Some("Finish or cancel your current tour first.".into());
            } else {
                l.guide = Some(walk::HomeGuide::start(Instant::now()));
                close_with(s, CONFIRM);
            }
        }
        Pick::StopTour => {
            l.tour = None;
            s.menu.note = Some("Tour cancelled. No charge.".into());
            s.menu.cursor[LIFE] = 0;
            scroll(s);
        }
        Pick::Go(PageLife::Clothes) => open_clothes(s, mandy_shortcut),
        Pick::Go(PageLife::Store) => {
            l.shop[usize::from(mandy)].open(mandy);
            jump(s, PageLife::Store, 0);
        }
        Pick::OtherWardrobe => open_clothes(s, !mandy),
        Pick::Dress(id, label) => {
            refresh_mandy(s);
            if !s.menu.life.mandy {
                s.menu.note = Some("Mandy Love is off. Check your Player settings.".into());
            } else if mandy && !spawn::mandy_gear_active() {
                s.menu.note = Some(mandy_gear_hint(s.menu.prompts));
            } else {
                let (id, flags, label) = if check_mix {
                    let Some(mix) = clothes::check_id(id) else { return };
                    (mix, visor::CHECK_MIX, "Checking all three on a copy")
                } else if check_piece {
                    (id, visor::CHECK_STORE, "Checking one piece on a copy")
                } else {
                    (id, 0, label)
                };
                let op = if mandy { visor::MANDY_CLOTHES } else { visor::JASON_CLOTHES };
                s.menu.note = visor::submit(op, u64::from(id), flags, label)
                    .err().map(String::from);
            }
        }
        Pick::Go(next) => jump(s, next, 0),
        Pick::Do(Garage) => spawn::garage::dream(s),
        Pick::Do(RandomOutfit) => {
            // The editor checks the live character. The selected Life profile
            // can be different and must never determine the outfit pool.
            if wardrobe::request_random_outfit() {
                close_with(s, CONFIRM | NEXT_PAGE | RIGHT);
            } else {
                let shortcut = wardrobe::shortcut(s.menu.prompts);
                let back = s.menu.prompts.help("{back}");
                s.menu.note = Some(format!("Close with {back}. {shortcut}. Clothes > Surprise me."));
            }
        }
        Pick::Do(Wardrobe) if l.has_editor() => {
            let section = if outfits { wardrobe::Section::Outfits } else { wardrobe::Section::Clothes };
            if section.open() {
                close_with(s, PIN | CONFIRM | NEXT_PAGE | RIGHT);
            } else {
                let shortcut = wardrobe::shortcut(s.menu.prompts);
                let back = s.menu.prompts.help("{back}");
                s.menu.note = Some(format!("Press {back} to close. {shortcut}. Choose {}.", section.label()));
            }
        }
        Pick::Do(Wardrobe) if l.bike_lab => {
            // The isolated bike lab has no editor. Player options would land
            // on Movement or Mandy's outfits, neither of which can dress Lucia.
            s.menu.note = Some("Exit the lab. Choose Play Vice Life, then Life > Change clothes.".into());
        }
        Pick::Do(Wardrobe) => {
            s.menu.page = PLAYER;
            s.menu.cursor[PLAYER] = spawn::wardrobe_index(&s.menu.spawn);
            scroll(s);
        }
        Pick::Do(Create) => creator::begin(s),
        Pick::Do(SaveMix(i)) => {
            if !save_mix && let Some(preview) = l.outfits.preview(mandy, i) {
                match preview {
                    outfits::Preview::Quick(picks) => {
                        l.clothes[usize::from(mandy)].choices[1..=3].copy_from_slice(&picks);
                        jump(s, PageLife::Clothes, clothes::MIX_ROW - usize::from(mandy));
                    }
                    outfits::Preview::Store(keys) => {
                        l.shop[usize::from(mandy)].preview(keys);
                        jump(s, PageLife::Store, shop::OUTFIT);
                    }
                }
                s.menu.note = Some(format!("Slot {} in preview. Check or wear when ready. Extras unchanged.", i + 1));
            } else {
                l.pending = Some(SaveMix(i));
            }
        }
        Pick::Do(Deposit(i)) => {
            if l.locked {
                s.menu.note = Some(SAFE.into());
            } else if let Err(reason) = l.player().after_deposit(i) {
                s.menu.note = Some(reason.into());
            } else {
                l.pending = Some(Deposit(i));
            }
        }
        Pick::Do(do_it) => {
            l.reviewed_home = l.player().home(loc).ok();
            l.pending = Some(do_it);
        }
    }
}
fn scroll_after_action(s: &mut State) {
    let len = options(&s.menu.life, None).len();
    s.menu.cursor[LIFE] = s.menu.cursor[LIFE].min(len.saturating_sub(1));
    // Finishing a shift removes a row. Keep the last page filled after it shrinks.
    s.menu.top[LIFE] = s.menu.top[LIFE].min(len.saturating_sub(VISIBLE));
    scroll(s);
}
pub(super) fn keys(s: &State, pad: bool) -> &'static str {
    let l = &s.menu.life;
    if l.page == PageLife::Homes && !l.busy() {
        if l.hunt.is_some() {
            return if pad { "Up/Down Browse   A Guide/stop   Y List   B Homes" }
                else { "Up/Down browse   Enter guide/stop   F list   Esc homes" };
        }
        if l.tour.is_none() && l.guide.is_none() && l.starter.is_none() {
            return if pad { "Up/Down Move   A Select   Y House hunt   B Back   LB/RB Tabs" }
                else { "Up/Down move   Enter select   F house hunt   Esc back" };
        }
    }
    if l.page == PageLife::Store {
        return shop::keys(s, pad);
    }
    if l.page == PageLife::SavedOutfits {
        let filled = l.outfits.preview(l.mandy_store, s.menu.cursor[LIFE]).is_some();
        return match (l.pending.is_some(), filled, pad) {
            (true, _, true) => "A Confirm save   B Cancel",
            (true, _, false) => "Enter confirm save   Esc cancel",
            (false, true, true) => "Up/Down Slot   Y Replace   A Preview   B Back",
            (false, true, false) => "Up/Down slot   F replace   Enter preview   Esc back",
            (false, false, true) => "Up/Down Slot   Y Save   A Review   B Back",
            (false, false, false) => "Up/Down slot   F save   Enter review   Esc back",
        };
    }
    if l.page == PageLife::Today && l.mandy && !l.busy() && s.menu.cursor[LIFE] == 0 {
        return if pad {
            "A Jason   Y Mandy   RT Mandy gear   B Back   LB/RB Tabs"
        } else {
            "Enter Jason   F Mandy   V Mandy gear   Esc back   Left/Right tabs"
        };
    }
    if l.page == PageLife::Today && l.has_editor() && !l.busy() && s.menu.cursor[LIFE] == 0 {
        return if pad {
            "Up/Down Move   A Clothes   Y Outfits   B Back   LB/RB Tabs"
        } else {
            "Up/Down move   Enter clothes   F outfits   Esc back   Left/Right tabs"
        };
    }
    let slot = clothes::slot(s.menu.cursor[LIFE], l.mandy_store);
    if l.page == PageLife::Clothes && slot == 0 {
        return if pad {
            "Left/Right Outfit   RT Saved outfits   Y Check   A Wear   B Back"
        } else {
            "Left/Right outfit   V saved outfits   F Check   Enter wear   Esc back"
        };
    }
    if l.page == PageLife::Clothes && slot < clothes::MIX_ROW {
        return if pad {
            "Left/Right Item   RT Skip 10   Y Check   A Wear   B Back"
        } else {
            "Left/Right item   V skip 10   F Check   Enter wear   Esc back"
        };
    }
    if l.page == PageLife::Clothes && slot == clothes::MIX_ROW {
        return if pad {
            "Up/Down Move   RT Saved outfits   Y Check my mix   A Wear   B Back"
        } else {
            "Up/Down move   V saved outfits   F Check my mix   Enter wear   Esc back"
        };
    }
    if l.page == PageLife::Clothes && slot == clothes::RANDOM_ROW {
        return if pad {
            "Left/Right Shuffle   RT Saved outfits   Y Check   A Wear   B Back"
        } else {
            "Left/Right shuffle   V saved outfits   F Check   Enter wear   Esc back"
        };
    }
    if l.portrait_before.is_some() || l.page == PageLife::Clothes {
        return if pad {
            "Up/Down Move   Left/Right Change   A Select   B Back"
        } else {
            "Up/Down move   Left/Right change   Enter select   Esc back"
        };
    }
    if l.fitting.is_some() {
        return if pad {
            "Up/Down Browse   A Try   Right Keep   B Undo"
        } else {
            "Up/Down browse   Enter try   Right keep   Esc undo"
        };
    }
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
        l.listing_slot(at)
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
    if l.fitting.is_some() {
        spans.push(span(127, "fitting", Tone::Dim));
    } else if l.draft.is_some() && l.portrait_before.is_none() {
        spans.push(span(127, "creator", Tone::Dim));
        if l.has_editor() {
            let choices = creator::TIPS;
            let i = l.editor_tip;
            if at == 0 {
                spans.push(span(130, format!("{:02} / {}", i + 1, choices.len()), Tone::Dim));
                spans.push(span(131, choices[step(i, choices.len(), false)].label(), Tone::Dim));
                spans.push(span(132, choices[step(i, choices.len(), true)].label(), Tone::Dim));
            }
            for (j, section) in choices.iter().enumerate() {
                let tone = if j == i { Tone::Value } else { Tone::Dim };
                spans.push(span(133 + j as u16, section.label(), tone));
            }
        }
    } else if l.page == PageLife::Homes && l.hunt.is_none() {
        let (stage, amount) = l.sign(at, visor::life_site());
        spans.push(span(128, stage, Tone::Dim));
        spans.push(span(129, amount, Tone::Dim));
    }
}
pub(super) fn show(s: &State) {
    let l = &s.menu.life;
    let p = l.player();
    let at = s.menu.cursor[LIFE];
    let top = s.menu.top[LIFE];
    let loc = visor::life_site();
    if let Some(fitting) = &l.fitting {
        return studio::show(s, fitting);
    }
    if let Some(d) = &l.draft {
        return creator::show(s, d);
    }
    if let Some(hunt) = &l.hunt {
        return hunt.show(s, loc);
    }
    let lines = options(l, loc);
    let title = if matches!(l.page, PageLife::Store | PageLife::Clothes) {
        l.clothes_title()
    } else if l.page == PageLife::SavedOutfits {
        let who = if l.mandy_store { "Mandy" } else { "Jason" };
        if l.outfits.expanded() {
            format!("Saved store outfits   /   {who}   /   No accessories")
        } else {
            format!("Saved outfits   /   {who}   /   Top, bottoms and shoes only")
        }
    } else if l.page == PageLife::Gigs {
        format!("Side gigs   /   {}   /   ${}", p.person.name, homes::money(p.cash))
    } else if l.page == PageLife::Wallet {
        format!("Life wallet   /   {}   /   ${}", p.person.name, homes::money(p.cash))
    } else if l.page == PageLife::Homes {
        format!(
            "Open house   /   {}   /   ${}",
            p.person.name,
            homes::money(p.cash)
        )
    } else {
        format!(
            "Vice Life   /   {}   /   Day {}   /   ${}",
            p.person.name,
            p.day,
            homes::money(p.cash)
        )
    };
    let help = lines.get(at).map_or("", |r| r.3.as_str());
    let review;
    let help = if let Some(Action::Deed(i, _, _)) = l.pending {
        let (name, price) = HOMES[i];
        review = if p.homes[i].is_some() {
            format!(
                "Move {name} here for free? Your old address will be replaced. Your kitchen and balance stay with you."
            )
        } else {
            format!(
                "Buy {name} here for ${}? You will have ${} left in Life. Story money stays separate.",
                homes::money(price),
                homes::money(p.cash.saturating_sub(price))
            )
        };
        review.as_str()
    } else {
        help
    };
    let status = if matches!(l.page, PageLife::Clothes | PageLife::Store) && s.menu.note.is_none() {
        visor::status()
    } else if l.page == PageLife::SavedOutfits && l.pending.is_none() && l.outfits.expanded() {
        if l.outfits.preview(l.mandy_store, at).is_some() {
            s.menu.prompts.help("{select} loads a preview. {pin} reviews replacing this slot.").into_owned()
        } else {
            s.menu.prompts.help("{select} or {pin} reviews saving the three pieces above.").into_owned()
        }
    } else if l.page == PageLife::SavedOutfits && l.pending.is_none() {
        "Local to this profile. Preview leaves worn clothes unchanged.".into()
    } else if l.page == PageLife::SavedOutfits {
        s.menu.prompts.help("Press {select} to save or {back} to cancel. Extras are excluded.").into_owned()
    } else if l.locked {
        SAFE.into()
    } else if let Some(warning) = l.undo_warning {
        format!("Outfit undo failed. {warning}")
    } else if l.pending.is_some() {
        s.menu
            .prompts
            .help("Press {select} again to confirm or {back} to cancel.")
            .into_owned()
    } else if s.menu.note.is_some() {
        String::new()
    } else if lines
        .get(at)
        .is_some_and(|r| r.4 == Pick::Do(Action::RandomOutfit))
    {
        l.outfit_save_hint().into()
    } else if l.has_editor()
        && lines
            .get(at)
            .is_some_and(|r| r.4 == Pick::Do(Action::Wardrobe))
    {
        let shortcut = wardrobe::shortcut(s.menu.prompts);
        format!("From gameplay   /   {shortcut} for the full editor.")
    } else if l.page == PageLife::Homes {
        l.status(at, loc).into()
    } else if l.page == PageLife::Gigs {
        p.gig_status()
    } else if l.page == PageLife::Wallet {
        "Vice Life purchases only. Your story wallet stays separate.".into()
    } else if loc.is_none() {
        CONNECT.into()
    } else if matches!(l.page, PageLife::Visitors | PageLife::Decor) {
        visor::status()
    } else {
        format!(
            "{}   /   {}   /   {} shifts   /   {}",
            if l.life_story {
                p.person.name.as_str()
            } else {
                CAST[l.book.index]
            },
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
