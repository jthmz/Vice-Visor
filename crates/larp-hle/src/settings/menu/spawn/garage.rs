//! F10 Garage. Only known vehicle codes and validated part choices cross the
//! save boundary. Names, vehicle handles and game assets never go to disk.
use super::*;
mod midnight;
mod electric;
mod specs;
use midnight::*;

pub(super) fn custom(index: usize) -> Option<(Model, u32)> {
    let build = CUSTOMS.get(index)?.build()?;
    Some((build.model, build.spawn_style()))
}

const MAX: usize = 32;
const SAVE_CURRENT: usize = 5;
const SAVE_HELP: &str = "{select} saves your ride. {studio} checks fitted parts and Garage support. Garage can keep paint, tint, glow, rims, lights and acceleration. It skips damage, plates, inventory and individual shop upgrades.";
const THEMES: &[&str] = &[
    "Coast",
    "Sunset",
    "Lagoon",
    "Midnight",
    "Carbon",
    "Ocean Drive",
    "Contrast",
];
const PAINT: &[&str] = &[
    "Harbor Grey",
    "Mahogany",
    "Yellow Bird",
    "Pistachio Green",
    "Dark Blue",
    "Harbor Blue",
    "Pure Violet",
    "Pink",
    // Appended, so earlier saved builds keep their colors.
    "Met Blue",
];
const RGB: [[u8; 3]; 9] = [
    [185, 199, 215],
    [140, 54, 33],
    [255, 197, 42],
    [143, 213, 115],
    [36, 53, 95],
    [24, 140, 255],
    [155, 75, 240],
    [179, 27, 55], // ViceHook's Pink paint (#B31B37), separate from hot pink neon.
    [22, 62, 148],
];
// Low to high nibbles, matching plugins/vice-visor/controls.hpp.
// Zero leaves a part at the game's default.
pub(super) const FIELDS: &[(&str, u32, &[&str])] = &[
    ("Primary paint", 12, PAINT),
    (
        "Window tint",
        15,
        &[
            "Light Smoke",
            "Medium Smoke",
            "Deep Smoke",
            "Dark Smoke",
            "Cyan",
            "Purple",
        ],
    ),
    ("Underglow", 16, &["Blue", "White", "Hot Pink", "Green"]),
    (
        "Rims",
        17,
        &[
            "Classic Six",
            "Crawler",
            "Split",
            "Sport Five",
            "Ten-spoke Donk",
            "Lightweight Sport",
            "Race Sport",
            "Wire",
        ],
    ),
    (
        "Wheels",
        18,
        &[
            "Set 01", "Set 02", "Set 03", "Set 04", "Set 05", "Set 06", "Set 07", "Set 08",
            "Set 09", "Set 10", "Set 11", "Set 12", "Set 13", "Set 14",
        ],
    ),
    (
        "Acceleration",
        13,
        &["Normal 1x", "Sport 2x", "Quick 5x", "Smooth 2-1x", "NOS Burst 5x", "Overdrive 7x", "Max 10x"],
    ),
    ("Headlights", 14, &["Normal", "On"]),
    ("Accent paint", 19, PAINT),
];
// Garage v1 still reads and preserves slot 4. It selects wheel positions,
// which can make tires disappear. Never offer it or send it to the game.
pub(super) const ORDER: [usize; 7] = [0, 7, 1, 2, 3, 5, 6];
const FINISH: usize = 2 + ORDER.len();
const RANDOM: usize = FINISH + 1;
const ASSIGN: usize = RANDOM + 1;
const BODY: usize = ASSIGN + 1;
const TIRES: usize = BODY + 1;
// Headlights use bits 24 and 25 only. Keep both model-specific options
// independent of the lights and the retired wheel-position slot.
const STREET: u32 = 1 << 26;
const KIT: u32 = 1 << 27;
// The top bit of the acceleration nibble is the independent game part.
const NITROUS: u32 = 1 << 23;
const OPTIONS: u32 = STREET | KIT | NITROUS;
const SAVED: usize = 7;
pub(super) const TIPS: [&str; 8] = [
    "The illustration previews approximate colors. The actual finish depends on the vehicle and light.",
    "Choose a tint for compatible glass. Some vehicles have no tintable windows.",
    "Add a glow under the car. Some vehicles have no lighting kit.",
    "Choose a rim style for compatible wheels.",
    "Factory wheel positions are preserved.",
    "Pick one tune. Changing power replaces NOS Burst. F9 measures road speed.",
    "Use normal lighting or keep the headlights on.",
    "Accent paint affects the second paint surface. A stripe or decal can have its own fixed color.",
];

pub(super) const SCOOTER_POWER: &str = "Drive + NOS";
pub(super) const SCOOTER_HELP: &str = "Hold gas to build speed without a fixed target. For NOS, tap, release, then press again within 0.4s. Hold at least 75% for up to 3s. F9 shows actual speed.";

// One-based Garage choices. Live Vehicle choices use zero-based indices.
pub(super) fn power_help(slot: usize) -> &'static str {
    match slot {
        0 => "Factory leaves the game in charge. Shop parts can still change acceleration.",
        1 => "1x removes Vice Visor's power boost. All fitted shop parts stay in place.",
        2 => "2x asks for double engine power. Grip and gearing still limit road speed.",
        3 => "5x boosts engine power. Wheels may spin. Top speed still depends on gearing.",
        4 => "2x for launch, fading to 1x from 36 to 90 km/h. Keeps the stock gears.",
        5 => "Tap gas, release, then hold within 0.4s. 5x for 3s. Recharges in 6s. No shop kit needed.",
        6 => "Experimental 7x engine power. Ease onto the gas. F9 shows actual speed.",
        7 => "Experimental 10x power replaces NOS Burst. Expect wheelspin. Gearing still limits speed.",
        _ => TIPS[5],
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Build {
    model: Model,
    style: u32,
}

// Inspection is advisory. Capture checks the actual fit on the driver's
// vehicle again before either option is written to the build.
pub(super) fn capture_options(model: Model) -> (bool, bool) {
    let ride = Build { model, style: 0 };
    (ride.supports_nitrous(), ride.supports_street_tires())
}

impl Build {
    fn scooter_nos(self) -> bool {
        self.model.code == "mobilityscooter" && self.slot(5) == 5
    }

    fn supports_street_tires(self) -> bool {
        matches!(self.model.code, "manchez" | "sanchez" | "enduro")
    }
    fn street_tires(self) -> bool {
        self.style & STREET != 0
    }
    fn toggle_street_tires(&mut self) {
        debug_assert!(self.supports_street_tires());
        self.set(3, 0);
        self.style ^= STREET;
    }
    fn available_kit(self) -> Option<&'static str> {
        Some(match self.model.code {
            "elegy" => "Twin stripe",
            "penumbraff" => "Side stripe",
            "gauntlet5" => "Tall blower",
            "futo" => "Tokyo racer",
            "penumbra" => "Street aero",
            "dominatorclassic" => "Side pipes",
            "ruiner" => "Night watch",
            "infernus2" => "Retro wing",
            "coquette2" => "Endurance",
            "cometretro" => "Whaletail",
            "carbonrs" => "Driftline",
            _ if self.supports_street_tires() => "Supermoto",
            _ => return None,
        })
    }
    fn kit(self) -> Option<&'static str> {
        if self.style & KIT == 0 { return None; }
        self.available_kit()
    }
    // Kerosene fa6cc9a, vehicle_model_parts.txt, item 587B20F4.
    // The plugin checks the full model key and the live boost slot as well.
    fn supports_nitrous(self) -> bool {
        matches!(self.model.code,
            "baller8" | "banshee" | "cavalcade3" | "coquette" | "crawler" | "cypher" |
            "dominator9" | "dubsta" | "elegy" | "greta" | "growler" | "hellion" |
            "infernus2" | "italirsx" | "jugular" | "landstalker2" | "mambagt" | "nimbe" |
            "paragon" | "parkland" | "phoenix" | "picador" | "pmp700" | "schafter3" |
            "sfb1000" | "sultan" | "tempesta" | "tulip" | "zorrusso")
    }
    fn nitrous_row(self) -> usize {
        BODY + usize::from(self.available_kit().is_some())
            + usize::from(self.supports_street_tires())
    }
    fn remove_row(self) -> usize {
        self.nitrous_row() + usize::from(self.supports_nitrous())
    }
    fn checked(key: u64, style: u32) -> Option<Self> {
        let model = *MODELS.iter().find(|m| m.kind == 1 && m.key == key)?;
        if model.placement_only() {
            return None;
        }
        let b = Self { model, style };
        if style & NITROUS != 0 && !b.supports_nitrous() {
            return None;
        }
        if style & KIT != 0 && b.available_kit().is_none() {
            return None;
        }
        if b.street_tires() && (!b.supports_street_tires() || b.slot(3) != 0) {
            return None;
        }
        FIELDS
            .iter()
            .enumerate()
            .all(|(i, f)| b.slot(i) <= f.2.len())
            .then_some(b)
    }
    fn slot(self, i: usize) -> usize {
        (((self.style & !OPTIONS) >> (4 * i)) & 15) as usize
    }
    fn set(&mut self, i: usize, n: usize) {
        debug_assert!(n <= FIELDS[i].2.len());
        if i == 3 && n != 0 {
            self.style &= !STREET;
        }
        let mask = (15 << (4 * i)) & !OPTIONS;
        self.style = (self.style & !mask) | (n as u32) << (4 * i);
    }
    fn part(self, i: usize) -> &'static str {
        if i == 5 && self.scooter_nos() {
            return SCOOTER_POWER;
        }
        self.slot(i)
            .checked_sub(1)
            .map_or("Factory", |v| FIELDS[i].2[v])
    }
    fn finish(self) -> String {
        if self.slot(7) > 0 {
            format!("{} / {}", self.part(0), self.part(7))
        } else {
            self.part(0).into()
        }
    }
    fn spawn_style(self) -> u32 {
        self.style & !(15 << 16)
    }
    fn specs(self) -> [&'static str; 3] {
        let power = match self.slot(5) {
            2 => "2x",
            3 => "5x",
            4 => "Smooth",
            5 => "Burst",
            6 => "7x",
            7 => "10x",
            _ => "1x",
        };
        [power, self.part(3), if self.slot(6) == 2 { "On" } else { "Auto" }]
    }
    fn spawn(self, b: &Browser) -> Result<(), &'static str> {
        visor::vehicle(
            self.model.key,
            b.flags(self.model),
            self.spawn_style(),
            self.model.name,
        )
    }
}
fn recent() -> Option<Build> {
    let (key, style) = visor::recent()?;
    Build::checked(key, style)
}

#[derive(PartialEq, Eq)]
pub(super) struct Special(&'static str, &'static str, [usize; 5], &'static str);
impl Special {
    fn build(&self) -> Option<Build> {
        let model = *MODELS.iter().find(|m| m.kind == 1 && m.code == self.1)?;
        let mut b = Build { model, style: 0 };
        for (i, n) in [0, 7, 1, 2, 3].into_iter().zip(self.2) {
            b.set(i, n);
        }
        // All dirt-bike presets use the same road setup. Factory spawns
        // and saved builds never pass through this preset constructor.
        if b.supports_street_tires() {
            b.toggle_street_tires();
            b.set(5, 2);
        } else if b.model.code == "mobilityscooter" {
            // Boomazoom has no compatible shop bottle. Store a regular
            // acceleration tune, including throttle-activated NOS on slot 5.
            b.set(5, scooter_tune(self)?);
        } else {
            b.set(5, 3);
        }
        b.set(6, 2); // Headlights on.
        if b.available_kit().is_some() {
            b.style |= KIT;
        }
        Some(b)
    }
}
// The game supplies the base vehicle and its own per-model trim options.
// Names are references for original builds. No imported film assets.
#[rustfmt::skip]
pub(super) const FILMS:&[Special]=&[
    Special("Skyline / Silver Rush","elegy",[1,9,2,1,7],"Twin stripes over the hood and roof, tall wing, skirts and splitter. Stripe color can vary independently of the blue accent."),
    Special("Supra / Solar Flare","penumbraff",[3,1,1,0,4],"A gold Penumbra FF with a side stripe, vented hood, performance wing and five-spoke rims."),
    Special("Charger / Midnight Run","gauntlet5",[5,5,2,0,4],"A tall triple blower and dual square exhausts on a 1969 Gauntlet Custom. Deep navy paint, no added neon."),
    Special("Tokyo / Drift Signal","futo",[7,8,2,3,3],"A Tokyo Street Racer graphic, GT wing, retro splitter and street exhaust on the Futo."),
    Special("Eclipse / Lime Wire","penumbra",[4,5,1,4,7],"Green Penumbra with a side stripe, vented hood, roof scoop, race skirts and wing."),
    Special("Eleanor / Steel Shadow","dominatorclassic",[1,5,1,0,4],"Silver-grey with twin stripes, side pipes, a curved splitter and a low rear spoiler."),
    Special("Knight / Night Watch","ruiner",[5,5,4,0,3],"Dark navy Ruiner. Smoothed wing, body splitter, deep tint and a rear diffuser."),
    Special("Vice / Ocean Drive","infernus2",[1,1,1,0,6],"Pearl-grey Infernus with a retro wing, diffuser and street splitter."),
    Special("Le Mans / Gold Line","coquette2",[6,3,1,0,4],"Harbor Blue and yellow on a 1964 Coquette. Wide stripe, side pipes and a curved splitter."),
    Special("Outrun / After Hours","cometretro",[7,6,2,3,8],"A classic stripe and a three-piece whaletail on a violet Comet Retro."),
];
#[rustfmt::skip]
pub(super) const MOVIE_BIKES:&[Special]=&[
    Special("Manchez / Night Shift","manchez",[7,6,0,0,0],"Violet and blue Supermoto with Streamlines graphics. Sport 2x and experimental street tires. Check both wheels."),
    Special("Sanchez / Dust Devil","sanchez",[3,8,0,0,0],"Gold and pink Supermoto with Signature graphics. Sport 2x and experimental street tires. The game may keep stock tread."),
    Special("Enduro / Sun Chaser","enduro",[3,5,0,0,0],"Gold and navy Supermoto with custom guards. Sport 2x and experimental street tires. The game may keep stock tread."),
    Special("Neon / Night Rider","carbonrs",[5,6,0,0,0],"Driftline graphics, sport seat, race screen and aggressive mirrors on a two-tone Carbon RS."),
];

#[derive(Clone, Default)]
struct Collection {
    theme: usize,
    cars: Vec<Build>,
}
impl Collection {
    fn decode(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        let theme = lines.next()?.strip_prefix("garage-v1 ")?;
        let mut out = Self {
            theme: THEMES.iter().position(|&t| t == theme)?,
            cars: vec![],
        };
        for line in lines {
            let (code, hex) = line.split_once(' ')?;
            if hex.len() != 8 || out.cars.len() >= MAX {
                return None;
            }
            let model = MODELS.iter().find(|m| m.code == code)?;
            out.cars.push(Build::checked(
                model.key,
                u32::from_str_radix(hex, 16).ok()?,
            )?);
        }
        Some(out)
    }
    fn encode(&self) -> String {
        let mut out = format!("garage-v1 {}\n", THEMES[self.theme]);
        for b in &self.cars {
            out.push_str(&format!("{} {:08x}\n", b.model.code, b.style));
        }
        out
    }
}

#[derive(Clone, Copy)]
enum BikeSource {
    Movies,
    Spawn { category: usize, row: usize },
}

#[derive(Default, Clone, Copy)]
enum View {
    #[default]
    Home,
    Movies,
    MovieBikes,
    Electric(larp_gpu::emoto::Bike, BikeSource),
    Customs,
    Dream,
    Studio(Build, Option<usize>),
}
#[derive(Clone, Copy)]
enum Edit {
    Part(usize, usize),
    Theme(usize),
    Spawn,
    RocketRide,
    FanRide,
    // All three prompts are bound to the parked spawn, even when entry
    // will be handled by the game after the menu has closed.
    RideTrial(u32),
    MountBike(u32),
    MountOnFoot(u32),
    SwitchRide {
        ticket: u32, since: std::time::Instant, bike: larp_gpu::emoto::Bike,
        previous: (larp_gpu::emoto::Bike, u32),
    },
    QuickRide(u32, std::time::Instant, larp_gpu::emoto::Bike),
    QuickFit(u32, std::time::Instant, larp_gpu::emoto::Bike),
    QuickSeat(u32, larp_gpu::emoto::Bike, u32), // seat ticket, bike, spawn generation
    Seated {
        bike: larp_gpu::emoto::Bike, generation: u32,
        since: std::time::Instant, drawn: Option<std::time::Instant>,
    },
    Boarding(u32), // separate one-shot request ID
    Delete,
    Finish(usize),
    Remix(Build),
    Assign(usize),
    Bay(usize, Build),
    Lineup(usize),
    Display,
    Clear,
}
#[derive(Default)]
pub(super) struct Garage {
    data: Collection,
    electric: Vec<(larp_gpu::emoto::Bike, larp_gpu::emoto::Mode)>,
    floor: Floor,
    previous: Option<String>,
    locked: bool,
    view: View,
    edit: Option<Edit>,
    origin: Option<(View, usize)>,
    fit_undo: Option<(larp_gpu::emoto::profile::Parked, larp_gpu::emoto::profile::Fit)>,
}
impl Garage {
    fn path(ini: &Path) -> std::path::PathBuf {
        ini.with_file_name("ram-assist").join("garage.txt")
    }
    pub(super) fn load(ini: &Path) -> Self {
        let file = Self::path(ini);
        let mut g = Self { floor: Floor::load(ini), electric: electric::installed(), ..Self::default() };
        if file.metadata().is_ok_and(|m| m.len() > 16 * 1024) {
            g.locked = true;
            return g;
        }
        match read_settings(&file) {
            Ok(None) => {}
            Ok(Some(text)) => match Collection::decode(&text) {
                Some(data) => {
                    g.data = data;
                    g.previous = Some(text);
                }
                None => g.locked = true,
            },
            Err(_) => g.locked = true,
        }
        g
    }
    fn store(&mut self, ini: &Path, next: Collection) -> Result<(), &'static str> {
        if self.locked {
            return Err("Garage file unreadable. Check garage.txt before editing.");
        }
        let file = Self::path(ini);
        let text = next.encode();
        std::fs::create_dir_all(file.parent().unwrap())
            .and_then(|_| save(&file, self.previous.as_deref(), &text))
            .map_err(|_| "Save failed. Check permissions or reload the changed garage.")?;
        self.data = next;
        self.previous = Some(text);
        Ok(())
    }
    fn save_build(
        &mut self,
        ini: &Path,
        ride: Build,
        index: Option<usize>,
    ) -> Result<usize, &'static str> {
        let mut next = self.data.clone();
        if let Some(i) = next.cars.iter().position(|v| *v == ride)
            && Some(i) != index
        {
            return Err("This build is already in the Garage.");
        }
        let n = index.unwrap_or(next.cars.len());
        if index.is_some() {
            *next.cars.get_mut(n).ok_or("Slot unavailable.")? = ride;
        } else {
            if n >= MAX {
                return Err("Garage full. Remove a build first.");
            }
            next.cars.push(ride);
        }
        self.store(ini, next)?;
        Ok(n)
    }
    pub(super) fn editing(&self) -> bool {
        self.edit.is_some()
    }
    pub(super) fn cancel(&mut self) {
        match self.edit {
            Some(Edit::Boarding(ticket) | Edit::QuickSeat(ticket, ..)) => visor::cancel_mount(ticket),
            Some(Edit::SwitchRide { ticket, .. } | Edit::QuickRide(ticket, ..)) => visor::cancel_bike(ticket),
            _ => {}
        }
        self.edit = None;
    }
    // Put both shortcuts after the saved slots. Up once still opens the
    // standing FAN-E, and Up twice reaches the seated Boomazoom.
    fn rocket_row(&self) -> usize {
        SAVED + self.data.cars.len()
    }
    fn fan_row(&self) -> usize {
        self.rocket_row() + 1
    }
    fn preview(&self, at: usize) -> Option<Build> {
        match self.view {
            View::Home if at == 0 => CUSTOMS.first()?.build(),
            View::Home if at == 1 => Some(self.floor.cars[1]),
            View::Home if at == 2 => FILMS.first()?.build(),
            View::Home if at == 3 => MOVIE_BIKES.first()?.build(),
            View::Home if at == 6 => recent(),
            View::Home if at == self.rocket_row() => AISLE_5.build(),
            View::Home if at == self.fan_row() => {
                let model = *MODELS.iter().find(|m| m.kind == 1 && m.code == "eboost")?;
                Some(Build { model, style: 0 })
            }
            View::Home => self.data.cars.get(at.checked_sub(SAVED)?).copied(),
            View::Movies => FILMS.get(at)?.build(),
            View::MovieBikes => MOVIE_BIKES.get(at).and_then(Special::build)
                .or_else(|| electric::choice(at).and_then(electric::donor)),
            View::Electric(bike, _) => electric::donor(bike),
            View::Customs => CUSTOMS.get(at)?.build(),
            View::Dream => Some(self.lineup()[bay_index(at).unwrap_or(1)]),
            View::Studio(mut ride, _) => {
                if let Some(Edit::Part(i, n)) = self.edit {
                    ride.set(i, n);
                }
                if let Some(Edit::Finish(i)) = self.edit {
                    ride = finish(ride, i);
                }
                if let Some(Edit::Remix(preview)) = self.edit {
                    ride = preview;
                }
                Some(ride)
            }
        }
    }
    pub(super) fn theme(&self) -> &'static str {
        THEMES[if let Some(Edit::Theme(n)) = self.edit {
            n
        } else {
            self.data.theme
        }]
    }
}

fn enter(s: &mut State, view: View, at: usize) {
    s.menu.spawn.cancel();
    s.menu.page = GARAGE;
    s.menu.spawn.garage.view = view;
    s.menu.cursor[GARAGE] = at;
    s.menu.top[GARAGE] = at.saturating_sub(VISIBLE - 1);
}
pub(in crate::settings::menu) fn home(s: &mut State) {
    enter(s, View::Home, 0)
}
pub(in crate::settings::menu) fn dream(s: &mut State) {
    enter(s, View::Dream, 0)
}
pub(super) fn movies(s: &mut State) {
    enter(s, View::Movies, 0)
}
pub(super) fn movie_bikes(s: &mut State) {
    enter(s, View::MovieBikes, 0)
}
pub(super) fn spawn_electric(s: &mut State, bike: larp_gpu::emoto::Bike) {
    let source = BikeSource::Spawn { category: s.menu.spawn.root, row: s.menu.cursor[SPAWN] };
    enter(s, View::Electric(bike, source), 0);
}

pub(super) fn ride_electric(s: &mut State, bike: larp_gpu::emoto::Bike, mode: larp_gpu::emoto::Mode) {
    use larp_gpu::emoto;
    if s.menu.spawn.garage.editing() { return; }
    if mode == emoto::Mode::Manual && let Some((previous, generation)) = emoto::bound_bike()
        && previous != bike
    {
        // The plugin rechecks the original ID and the empty seat. A switch
        // never evicts a driver and cannot release a newer spawn by mistake.
        s.menu.repeat = None;
        match visor::release_bike(previous, generation) {
            Ok(ticket) => s.menu.spawn.garage.edit = Some(Edit::SwitchRide {
                ticket, since: std::time::Instant::now(), bike, previous: (previous, generation),
            }),
            Err(why) => s.menu.note = Some(why.into()),
        }
        return;
    }
    electric::start_ride(s, bike, mode);
}

pub(in crate::settings::menu) fn riding_from_spawn(s: &State) -> bool {
    s.menu.page == SPAWN && s.menu.spawn.shelf == Shelf::Electric &&
        matches!(s.menu.spawn.garage.edit, Some(Edit::QuickRide(..) | Edit::QuickFit(..)
            | Edit::SwitchRide { .. } | Edit::QuickSeat(..) | Edit::Seated { .. }))
}

// Only a successful reply for the selected F10 spawn reaches Seated.
// The pending request, failed replies and the Garage studio have no card.
pub(in crate::settings::menu) fn checking_view(s: &State) -> Option<(larp_gpu::emoto::Bike, u32, std::time::Instant)> {
    let Edit::Seated { bike, generation, since, drawn: None } = s.menu.spawn.garage.edit? else { return None };
    let selected = s.menu.spawn.garage.electric.get(s.menu.cursor[SPAWN]);
    (s.menu.open && riding_from_spawn(s) && generation != 0 &&
        selected == Some(&(bike, larp_gpu::emoto::Mode::Manual))).then_some((bike, generation, since))
}

pub(in crate::settings::menu) fn poll_ride(s: &mut State) -> bool {
    electric::poll_ride(s)
}
pub(super) fn movie_bike_count() -> usize {
    MOVIE_BIKES.len() + electric::count()
}
pub(super) fn draft(s: &mut State, m: Model) {
    s.menu.spawn.garage.origin = None;
    enter(s, View::Studio(Build { model: m, style: 0 }, None), 0);
}
pub(in crate::settings::menu) fn recall(s: &mut State) {
    s.menu.note = recent()
        .ok_or("Spawn a vehicle first. Q recalls your last successful spawn.")
        .and_then(|ride| ride.spawn(&s.menu.spawn))
        .err()
        .map(String::from);
}
pub(in crate::settings::menu) fn capture(s: &mut State) -> bool {
    if matches!(s.menu.spawn.garage.edit, Some(Edit::Seated { .. }))
        && electric::reveal_mount(s, std::time::Instant::now(), larp_gpu::emoto::mounted_ride)
    {
        return true;
    }
    if let Some(Edit::Boarding(ticket) | Edit::QuickSeat(ticket, ..)) = s.menu.spawn.garage.edit
        && let Some(result) = visor::mount_result(ticket)
    {
        return electric::finish_mount(s, ticket, result);
    }
    let Some((key, style)) = visor::take_capture() else {
        return false;
    };
    let result = Build::checked(key, style)
        .ok_or("This vehicle or part is outside the Garage catalog.")
        .and_then(|ride| {
            s.menu
                .spawn
                .garage
                .save_build(&s.path, ride, None)
                .map(|i| (ride, i))
        });
    s.menu.note = Some(match result {
        Ok((ride, i)) => format!("Saved {} to Garage slot {:02}.", ride.model.name, i + 1),
        Err(e) => e.to_owned(),
    });
    true
}

pub(in crate::settings::menu) fn decorate(s: &State, spans: &mut Vec<Span>) {
    let b = &s.menu.spawn;
    let g = &b.garage;
    let at = s.menu.cursor[s.menu.page];
    let mut group = "";
    let mut paint = Tone::Value;
    let mut accent = None;
    let mut ride = None;
    if s.menu.page == GARAGE {
        if let View::Electric(bike, _) = g.view {
            spans.push(span(127, "e-moto", Tone::Dim));
            spans.push(span(128, (bike as u32).to_string(), Tone::Dim));
            if let Some(front) = electric::hidden_front_rim(s.menu.top[GARAGE], bike) {
                spans.push(span(130, front.to_string(), Tone::Dim));
            }
            if let Some(label) = electric::fit_action_label(g, bike) {
                spans.push(span(129, label, Tone::Dim));
            }
        }
        ride = g.preview(at);
        let dream = matches!(g.view, View::Dream);
        spans.push(span(83, if dream { "dream" } else { "midnight" }, Tone::Dim));
        if let Some(car) = ride {
            // The selected pack owns the title. Its stock build still supplies the class guide.
            let electric = match g.view {
                View::Electric(bike, _) => Some(bike),
                View::MovieBikes => electric::choice(at),
                _ => None,
            };
            spans.push(span(84, electric.map_or(car.model.name, |bike| bike.label()), Tone::Dim));
            spans.push(span(85, car.spawn_style().to_string(), Tone::Dim));
        }
        if dream {
            if let Some(bay) = bay_index(at) {
                spans.push(span(86, bay.to_string(), Tone::Dim));
            }
            if let Some((mask, ..)) = visor::scene() {
                spans.push(span(87, mask.to_string(), Tone::Dim));
            }
            for (index, car) in g.lineup().into_iter().enumerate() {
                let tone = |part| car.slot(part).checked_sub(1)
                    .map_or(Tone::Value, |id| Tone::Rgb(RGB[id]));
                spans.push(span(90 + index as u16, car.model.name, tone(0)));
                spans.push(span(93 + index as u16, car.model.group, tone(7)));
                if let Some(kit) = car.kit() {
                    spans.push(span(101 + index as u16, kit, Tone::Dim));
                }
            }
        }
    }
    if s.menu.page == SPAWN
        && let Some(row) = items(b, SPAWN).get(at)
    {
        match row.action {
            Action::Model(m) if m.placement_only() => group = m.group,
            Action::Model(m) if m.kind == 1 => ride = Some(Build { model: m, style: 0 }),
            Action::Open(Shelf::Models(1, name)) => group = name,
            Action::Movies => ride = FILMS[0].build(),
            Action::MovieBikes => ride = MOVIE_BIKES[0].build(),
            Action::Open(Shelf::Electric) | Action::Electric(..) => group = "Motorcycles",
            _ => {}
        }
    }
    if s.menu.page == RIDE {
        if let Some(sheet) = &b.inspection {
            if let Some(model) = sheet.model {
                group = model.group;
                let build = Build { model, style: (sheet.tune as u32) << 20 };
                if let Some((class, ratings)) = specs::class_guide(model) {
                    for (index, value) in ratings.into_iter().enumerate() {
                        spans.push(span(104 + index as u16, value.to_string(), Tone::Dim));
                    }
                    spans.push(span(107, build.specs()[0], Tone::Dim));
                    spans.push(span(96, class, Tone::Dim));
                    spans.push(span(98, format!("{}  /  F9 for speed", model.name), Tone::Dim));
                    spans.push(span(108, if sheet.nitrous { "Detected" } else { "Unconfirmed" }, Tone::Dim));
                    spans.push(span(109, sheet.count.to_string(), Tone::Dim));
                }
            }
        } else {
            group = "Sports & supercars";
        }
        if let Some(i) = b.choice
            && let Some(item) = items(b, RIDE).get(at)
        {
            match item.action {
                Action::Option(12, _) => paint = Tone::Rgb(RGB[i]),
                Action::Option(19, _) => accent = Some(RGB[i]),
                _ => {}
            }
        }
    }
    if let Some(build) = ride {
        group = build.model.group;
        let fan = s.menu.page == GARAGE && matches!(g.view, View::Home) && at == g.fan_row()
            && b.parking.is_none_or(|p| p[2] == 1);
        let mut specs = build.specs();
        if fan {
            specs[0] = "72V";
        }
        specs::describe(spans, build, b, s.menu.page == SPAWN, specs[0]);
        for (i, value) in specs.into_iter().enumerate() {
            spans.push(span(80 + i as u16, value, Tone::Dim));
        }
        if build.slot(0) > 0 {
            paint = Tone::Rgb(RGB[build.slot(0) - 1]);
        }
        if build.slot(7) > 0 {
            accent = Some(RGB[build.slot(7) - 1]);
        }
    }
    spans.push(span(76, group, paint));
    spans.push(span(77, g.theme(), Tone::Dim));
    spans.push(span(78, s.menu.frame.to_string(), Tone::Dim));
    if let Some(color) = accent {
        spans.push(span(79, "Accent", Tone::Rgb(color)));
    }
}
fn step(a: u32, i: usize, count: usize) -> usize {
    (i + if a & (UP | LEFT) != 0 {
        count - 1
    } else if a & (DOWN | RIGHT) != 0 {
        1
    } else {
        0
    }) % count
}
pub(super) fn act(s: &mut State, a: u32) {
    if let View::Electric(bike, _) = s.menu.spawn.garage.view {
        return electric::act(s, a, bike);
    }
    let at = s.menu.cursor[GARAGE];
    let g = &mut s.menu.spawn.garage;
    let yes = a & CONFIRM != 0;
    if let Some(edit) = g.edit {
        if a & BACK != 0 {
            g.cancel();
            s.menu.spawn.parking = None;
            return;
        }
        match edit {
            Edit::Finish(_) | Edit::Remix(_) | Edit::Assign(_) | Edit::Bay(..)
            | Edit::Lineup(_) | Edit::Display | Edit::Clear => {
                s.menu.note = g.adjust(&s.path, edit, a);
            }
            Edit::Part(i, n) => {
                if yes {
                    if let View::Studio(build, _) = &mut g.view {
                        build.set(i, n);
                    }
                    g.cancel();
                } else {
                    g.edit = Some(Edit::Part(i, step(a, n, FIELDS[i].2.len() + 1)));
                }
            }
            Edit::Theme(n) => {
                if yes {
                    let mut data = g.data.clone();
                    data.theme = n;
                    s.menu.note = g.store(&s.path, data).err().map(String::from);
                    g.cancel();
                } else {
                    g.edit = Some(Edit::Theme(step(a, n, THEMES.len())));
                }
            }
            Edit::Spawn if yes => {
                g.cancel();
                if let View::Studio(build, _) = g.view {
                    s.menu.note = build.spawn(&s.menu.spawn).err().map(String::from);
                }
                s.menu.spawn.parking = None;
            }
            Edit::Spawn => s.menu.spawn.aim(a),
            Edit::RocketRide if yes => {
                // Only place the Aisle 5 build. Jets require a separate,
                // explicit action after the player takes the driver's seat.
                g.cancel();
                let ride = g.preview(at).filter(|r| at == g.rocket_row() && r.scooter_nos());
                let b = &mut s.menu.spawn;
                s.menu.note = ride.filter(|_| b.parking.is_some())
                    .ok_or("Boomazoom unavailable. Reopen Garage.")
                    .and_then(|ride| ride.spawn(b))
                    .err().map(String::from);
                b.parking = None;
            }
            Edit::FanRide if yes => {
                g.cancel();
                let ride = g.preview(at).filter(|r| at == g.fan_row() && r.model.code == "eboost");
                let b = &mut s.menu.spawn;
                s.menu.note = ride.ok_or("FAN-E unavailable. Reopen Garage.").and_then(|ride| {
                    let flags = b.flags(ride.model);
                    // A single transaction. Never queue a tune against whatever
                    // vehicle happens to be current when a second request runs.
                    let label = if flags & 16 != 0 { "FAN-E 72V" } else { "FAN-E" };
                    visor::vehicle(ride.model.key, flags | visor::FAN_RIDE, 0, label)
                }).err().map(String::from);
                b.parking = None;
            }
            Edit::FanRide | Edit::RocketRide => {
                if a & (PREV_PAGE | NEXT_PAGE) != 0 {
                    if let Some(spot) = &mut s.menu.spawn.parking {
                        spot[2] ^= 1;
                    }
                } else {
                    s.menu.spawn.aim(a);
                }
            }
            Edit::Delete if yes => {
                g.cancel();
                if let View::Studio(_, Some(i)) = g.view
                    && i < g.data.cars.len()
                {
                    let mut data = g.data.clone();
                    data.cars.remove(i);
                    match g.store(&s.path, data) {
                        Ok(()) => {
                            enter(s, View::Home, SAVED - 1 + i);
                            s.menu.note =
                                Some("Removed from Garage. The live vehicle is untouched.".into());
                        }
                        Err(e) => s.menu.note = Some(e.into()),
                    }
                }
            }
            _ => {}
        }
        return;
    }
    let view = g.view;
    let len = match view {
        View::Home => g.fan_row() + 1,
        View::Movies => FILMS.len(),
        View::MovieBikes => movie_bike_count(),
        View::Electric(..) => return,
        View::Customs => CUSTOMS.len(),
        View::Dream => 7,
        View::Studio(build, slot) => build.remove_row() + usize::from(slot.is_some()),
    };
    if a & BACK != 0 {
        match view {
            View::Home => close(s),
            View::Movies => enter(s, View::Home, 2),
            View::MovieBikes => enter(s, View::Home, 3),
            View::Electric(..) => return,
            View::Customs => enter(s, View::Home, 0),
            View::Dream => enter(s, View::Home, 1),
            View::Studio(..) => {
                if let Some((view, row)) = g.origin.take() {
                    enter(s, view, row)
                } else {
                    s.menu.page = SPAWN;
                }
            }
        }
        return;
    }
    // A simultaneous select must never turn an inspection into a save.
    if matches!(view, View::Home) && at == SAVE_CURRENT && a & STUDIO_KEY != 0 {
        return shop::open(s);
    }
    if navigate(s, a, len) || !yes {
        return;
    }
    let g = &mut s.menu.spawn.garage;
    match view {
        View::Home if at == 0 => enter(s, View::Customs, 0),
        View::Home if at == 1 => enter(s, View::Dream, 0),
        View::Home if at == SAVE_CURRENT => {
            s.menu.note = visor::submit(40, 0, 0, "Read vehicle")
                .err()
                .map(String::from)
        }
        View::Home if at == 2 => movies(s),
        View::Home if at == 3 => movie_bikes(s),
        View::Electric(..) => return,
        View::MovieBikes if at >= MOVIE_BIKES.len() => {
            if let Some(bike) = electric::choice(at) {
                enter(s, View::Electric(bike, BikeSource::Movies), 0);
            }
        }
        View::Home if at == 4 => g.edit = Some(Edit::Theme(g.data.theme)),
        View::Home if at == g.fan_row() || at == g.rocket_row() => {
            g.edit = Some(if at == g.fan_row() { Edit::FanRide } else { Edit::RocketRide });
            // Local to this review. Never alter the regular Spawn preference.
            let [side, dist, _] = s.menu.spawn.placement;
            s.menu.spawn.parking = Some([side, dist, 1]);
        }
        View::Dream if at == 6 => enter(s, View::Home, 1),
        View::Dream => s.menu.note = g.choose_display(at),
        View::Home | View::Movies | View::MovieBikes | View::Customs => {
            if let Some(ride) = g.preview(at) {
                g.origin = Some((view, at));
                let slot = if matches!(view, View::Home) {
                    at.checked_sub(SAVED)
                } else {
                    None
                };
                enter(s, View::Studio(ride, slot), 0);
            } else {
                s.menu.note = Some("Spawn a vehicle first or choose a Garage preset.".into());
            }
        }
        View::Studio(ride, index) => match at {
            0 => {
                g.edit = Some(Edit::Spawn);
                if ride.model.start_wide() {
                    s.menu.spawn.parking = Some(s.menu.spawn.spot(ride.model));
                }
            }
            1 => match g.save_build(&s.path, ride, index) {
                Ok(i) => {
                    enter(s, View::Home, i + SAVED);
                    s.menu.note = Some(format!("Saved {} to slot {:02}.", ride.model.name, i + 1));
                }
                Err(e) => s.menu.note = Some(e.into()),
            },
            2..FINISH => {
                let field = ORDER[at - 2];
                g.edit = Some(Edit::Part(field, ride.slot(field)));
            }
            FINISH => g.edit = Some(Edit::Finish(0)),
            RANDOM => g.edit = Some(Edit::Remix(remix(ride, ride))),
            ASSIGN if ride.displayable() => g.edit = Some(Edit::Assign(1)),
            ASSIGN => s.menu.note = Some("Choose a road car or motorcycle for the display.".into()),
            BODY if ride.available_kit().is_some() => {
                g.view = View::Studio(Build { style: ride.style ^ KIT, ..ride }, index);
            }
            TIRES if ride.supports_street_tires() => {
                let mut draft = ride;
                draft.toggle_street_tires();
                g.view = View::Studio(draft, index);
            }
            n if ride.supports_nitrous() && n == ride.nitrous_row() => {
                g.view = View::Studio(Build { style: ride.style ^ NITROUS, ..ride }, index);
            }
            n if n == ride.remove_row() && index.is_some() => g.edit = Some(Edit::Delete),
            _ => {}
        },
    }
}
pub(in crate::settings::menu) fn pad_keys(b: &Browser) -> &'static str {
    match b.garage.edit {
        Some(Edit::Spawn) => PARK_PAD,
        Some(Edit::FanRide | Edit::RocketRide) => "LB/RB Ride/Park   Left/Right Side   Up/Down Distance   A Spawn   B Cancel",
        Some(Edit::Delete) => "A Remove   B Cancel",
        Some(Edit::MountBike(_) | Edit::MountOnFoot(_)) => "Left/Right Choose   A Confirm   B Cancel",
        Some(Edit::Boarding(_)) => "Checking rider and seat",
        Some(Edit::Display | Edit::Clear | Edit::RideTrial(_)) => "A Confirm   B Cancel",
        None if matches!(b.garage.view, View::Electric(..)) =>
            "Up/Down Move   Left/Right Fit   A Select   B Back",
        Some(Edit::Remix(_)) => "Left/Right Reroll   A Apply   B Cancel",
        Some(_) => "Left/Right Choose   A Confirm   B Cancel",
        None => "Up/Down Move   A Select   B Back   LB/RB Tabs   X Spawn   LT Garage   RS RAM",
    }
}

pub(in crate::settings::menu) fn keys(b: &Browser) -> &'static str {
    match b.garage.edit {
        Some(Edit::Spawn) => PARK_KEYS,
        Some(Edit::FanRide | Edit::RocketRide) => "PgUp/PgDn Ride/Park   Arrows Place   Enter Spawn   Esc Cancel",
        Some(Edit::Delete) => "Enter/A remove    Esc/B cancel    F10 close",
        Some(Edit::MountBike(_) | Edit::MountOnFoot(_)) => "Left/Right choose    Enter confirm    Esc cancel",
        Some(Edit::Boarding(_)) => "Checking rider and seat",
        Some(Edit::Display | Edit::Clear | Edit::RideTrial(_)) => "Enter/A confirm    Esc/B cancel    F10 close",
        None if matches!(b.garage.view, View::Electric(..)) =>
            "Up/Down Move    Left/Right Fit    Enter Select    Esc Back",
        Some(Edit::Remix(_)) => "Left/Right reroll    Enter/A apply    Esc/B cancel",
        Some(_) => "Left/Right choose    Enter/A confirm    Esc/B cancel",
        None => "Enter/A select   Esc/B back   G Garage   Q Recall   S Spawn   R RAM assist",
    }
}

pub(super) fn show(s: &State) {
    let b = &s.menu.spawn;
    let g = &b.garage;
    let at = s.menu.cursor[GARAGE];
    let mut rows: Vec<(String, String, &'static str)> = vec![];
    let title: String;
    let help: String;
    match g.view {
        View::Electric(bike, _) => return electric::show(s, bike),
        View::Home => {
            title = format!("Garage / {:02} of {MAX} saved", g.data.cars.len());
            rows.push(("Midnight Customs".into(), format!("{} builds", CUSTOMS.len()), "open"));
            rows.push(("Dream Garage".into(), "3 display bays".into(), "open"));
            rows.push((
                "Movie cars".into(),
                format!("{} builds", FILMS.len()),
                "open",
            ));
            rows.push((
                "Movie bikes".into(),
                format!("{} builds", movie_bike_count()),
                "open",
            ));
            rows.push((
                "Visor theme".into(),
                g.theme().into(),
                if g.edit.is_some() {
                    "confirm"
                } else {
                    "choose"
                },
            ));
            rows.push(("Save current vehicle".into(), "Driver seat".into(), "save"));
            rows.push(("Last ride".into(), recent().map_or("No ride yet", |b| b.model.name).into(), "edit"));
            for (i, ride) in g.data.cars.iter().enumerate() {
                rows.push((
                    format!("{:02}  {}", i + 1, ride.model.name),
                    ride.finish(),
                    "edit",
                ));
            }
            let [side, dist, seat] = b.parking.unwrap_or([0, 0, 1]);
            let rocket = matches!(g.edit, Some(Edit::RocketRide));
            let rocket_action = if seat == 1 { "Ride now" } else { "Park only" };
            rows.push((
                "Rocket scooter".into(),
                if rocket { rocket_action } else { "Boomazoom / NOS" }.into(),
                if rocket { "SPAWN?" } else { "review" },
            ));
            let review = matches!(g.edit, Some(Edit::FanRide));
            let action = if seat == 1 { "Ride + 72V" } else { "Park stock" };
            rows.push((
                "FAN-E / 72V".into(),
                if review { action } else { "Stand-up scooter" }.into(),
                if review { "SPAWN?" } else { "review" },
            ));
            help = if rocket {
                format!("{rocket_action}   /   {}   /   {}\nVehicle > Road rockets for speed or Arm jets for flight. Jets start off.", SIDE[side], DISTANCE[dist])
            } else if review {
                let tip = if seat == 1 {
                    "Arms only in this driver's seat at low speed. Roll straight, then hold gas."
                } else {
                    "Stay on foot. To add 72V later, board and choose Vehicle > FAN-E 72V."
                };
                format!("{action}   /   {}   /   {}\n{tip}", SIDE[side], DISTANCE[dist])
            } else { match at {
                0=>"Open Midnight Customs for custom builds. Press Up once for the stand-up FAN-E or twice for the seated Rocket scooter.",
                1=>"Pick three builds. Stand in a wide, empty lot and open your own walkable display. Take any car out for a drive.",
                2=>"Choose a movie-inspired build. Change its finish and spawn or save it.",
                3=>"Manchez, Sanchez and Enduro supermotos with experimental street tires, plus the Carbon RS sport bike.",
                4=>"Preview seven palettes with Left or Right. Try Contrast for brighter text. Confirm to save.",
                SAVE_CURRENT=>SAVE_HELP,
                6=>"Edit your last successful spawn. Open the build to review it before placing another copy.",
                n if n == g.rocket_row() => "Aisle 5 with NOS. Choose Ride now, then open Vehicle. Pick Road rockets for ground speed or Arm jets for flight.",
                n if n == g.fan_row() => "Stand on foot in the open. Choose Ride + 72V or Park stock. Assist targets 68 mph. F9 shows actual speed.",
                _=>"Open this build to spawn, customize or remove it. Your garage stays on this PC.",
            }.into() };
        }
        View::Dream => {
            title = "Garage / Dream Garage".into();
            help = g.show_floor(at, &mut rows);
        }
        View::Movies | View::MovieBikes | View::Customs => {
            let films = if matches!(g.view, View::Movies) {
                title = "Garage / Movie cars".into();
                FILMS
            } else if matches!(g.view, View::MovieBikes) {
                title = "Garage / Movie bikes".into();
                MOVIE_BIKES
            } else {
                title = "Garage / Midnight Customs".into();
                CUSTOMS
            };
            for film in films {
                rows.push((
                    film.0.into(),
                    film.build().map_or("Unavailable", |v| v.model.name).into(),
                    "studio",
                ));
            }
            if matches!(g.view, View::MovieBikes) && electric::count() != 0 {
                electric::list(&mut rows);
            }
            help = films.get(at).map_or_else(
                || electric::description(at), |film| film.3.into()
            );
        }
        View::Studio(build, slot) => {
            let ride = g.preview(at).unwrap_or(build);
            title = format!("Garage / {}", ride.model.name);
            rows.push((
                "Spawn this build".into(),
                ride.model.name.into(),
                if matches!(g.edit, Some(Edit::Spawn)) {
                    "SPAWN?"
                } else {
                    "review"
                },
            ));
            rows.push((
                (if slot.is_some() {
                    "Save changes"
                } else {
                    "Add to Garage"
                })
                .into(),
                ride.finish(),
                "save",
            ));
            for i in ORDER {
                let choosing = matches!(g.edit,Some(Edit::Part(j,_)) if j==i);
                let value = if choosing {
                    format!("< {} >", ride.part(i))
                } else {
                    ride.part(i).into()
                };
                rows.push((
                    FIELDS[i].0.into(),
                    value,
                    if choosing { "confirm" } else { "edit" },
                ));
            }
            g.studio_rows(ride, &mut rows);
            if ride.available_kit().is_some() {
                rows.push(("Body kit".into(), ride.kit().unwrap_or("Factory").into(), "toggle"));
            }
            if ride.supports_street_tires() {
                let tires = if ride.street_tires() { "On" } else { "Off" };
                rows.push(("Street tires (test)".into(), tires.into(), "toggle"));
            }
            if ride.supports_nitrous() {
                let kit = if ride.style & NITROUS != 0 { "Fit on spawn" } else { "Factory" };
                rows.push(("Nitrous kit".into(), kit.into(), "toggle"));
            }
            if slot.is_some() {
                rows.push((
                    "Remove from Garage".into(),
                    "Saved build only".into(),
                    "remove",
                ));
            }
            help=match g.edit{
                Some(Edit::Spawn)=>b.vehicle_help(ride.model),
                Some(Edit::Delete)=>"Remove this saved build? {select} confirms. {back} cancels.".into(),
                _=>match at{
                    0 if ride.scooter_nos() => SCOOTER_HELP.into(),
                    0=>"Check placement and spawn this design. The picture previews your colors. The game supplies the vehicle.".into(),
                    1=>"Save this combination. The game chooses the remaining factory parts.".into(),
                    FINISH=>"Preview a complete color treatment. Confirm to apply it to this design. Power and headlights stay as set.".into(),
                    RANDOM=>"Roll a new finish with Left or Right. Confirm to keep it on this draft. Back cancels the preview.".into(),
                    ASSIGN=>g.assignment_help(),
                    BODY if ride.available_kit().is_some()=>format!(
                        "Press {{select}} to switch between {} and factory trim for the next spawn. Keeps factory wheel positions.",
                        ride.available_kit().unwrap()
                    ),
                    TIRES if ride.supports_street_tires() => match ride.model.code {
                        "manchez" => "Experimental road-bike tread for the Manchez. Resets rims to Factory. Tires may stay stock.".into(),
                        _ => "Experimental road-bike tread. Resets rims to Factory. The game may keep the original tires.".into(),
                    },
                    n if ride.supports_nitrous() && n == ride.nitrous_row() =>
                        "Request the game part on spawn. Check it in Vehicle. NOS Burst is a separate tune.".into(),
                    n if n == ride.remove_row()=>"Remove this design without touching a live vehicle.".into(),
                    2..FINISH if ORDER[at-2] == 5 && ride.scooter_nos() => SCOOTER_HELP.into(),
                    2..FINISH if ORDER[at-2] == 5 => power_help(ride.slot(5)).into(),
                    2..FINISH if ORDER[at-2] == 3 && ride.supports_street_tires() =>
                        "Custom rims turn off Street tires (test). For road tread, toggle Street tires below Body kit.".into(),
                    _=>TIPS[ORDER[at-2]].into()
                }
            }
        }
    }
    let status = if matches!(g.view, View::Dream) && g.floor.locked {
        "Check dream-garage.txt. Editing is locked.".into()
    } else if g.locked {
        "Garage file unreadable. Check garage.txt.".into()
    } else {
        visor::status()
    };
    extra_panel(
        s,
        &title,
        rows.len(),
        rows.into_iter().skip(s.menu.top[GARAGE]),
        &help,
        &status,
    );
}

#[cfg(test)]
pub(super) fn test_midnight(ini: &Path, press: &impl Fn(u32)) {
    let keys = |seq: &[u32]| { for &key in seq { press(key); } };
    let poll = || visor::poll(1, 0, 0);
    let scene = |bays| { poll(); visor::publish_scene(bays, 0, 0); };
    let snapshot = || {
        let guard = state();
        let s = guard.as_ref().unwrap();
        s.menu.spawn.garage.preview(s.menu.cursor[GARAGE]).unwrap()
    };
    scene(0);
    keys(&[TOGGLE, GARAGE_KEY]);
    #[cfg(debug_assertions)]
    super::tests::preview("midnight-home");
    // Garage > Up twice opens Aisle 5. Neither a confirmed seat nor
    // failed boarding may queue a jet command against a later vehicle.
    keys(&[UP, UP, CONFIRM, NEXT_PAGE, BACK]);
    assert_eq!(poll().id, 0);
    assert!(!state().as_ref().unwrap().menu.spawn.busy());
    let rocket = snapshot();
    assert_eq!(rocket.model.key, 0x3CBD_42C5_0F14_6E14);
    assert_eq!(rocket.spawn_style(), 0x3250_0007);
    keys(&[CONFIRM, RIGHT, UP]);
    #[cfg(debug_assertions)]
    super::tests::preview("garage-rocket-scooter");
    press(CONFIRM);
    let ride = poll();
    assert_eq!((ride.op, ride.value, ride.flags, ride.reserved),
               (1, rocket.model.key, 16 | 4 | 2, rocket.spawn_style()));
    assert_eq!(visor::poll(1, ride.id, 8).id, 0);
    keys(&[CONFIRM, PREV_PAGE, CONFIRM]);
    let park = poll();
    assert_eq!((park.op, park.value, park.flags, park.reserved),
               (1, rocket.model.key, 0, rocket.spawn_style()));
    assert_eq!(visor::poll(1, park.id, 1).id, 0);
    keys(&[CONFIRM, CONFIRM]);
    let seated = poll();
    assert_eq!((seated.op, seated.value, seated.flags, seated.reserved),
               (1, rocket.model.key, 16, rocket.spawn_style()));
    assert_eq!(visor::poll(1, seated.id, 1).id, 0);
    assert_eq!(poll().id, 0);
    assert_eq!(state().as_ref().unwrap().menu.spawn.placement, [0, 0, 0]);
    assert_eq!(state().as_ref().unwrap().menu.spawn.parking, None);
    press(GARAGE_KEY);
    keys(&[DOWN, CONFIRM]);
    #[cfg(debug_assertions)]
    super::tests::preview("dream-neon");
    keys(&[BACK, UP]);
    press(CONFIRM);
    #[cfg(debug_assertions)]
    super::tests::preview("midnight");
    press(CONFIRM);
    let draft = snapshot();
    assert_eq!(draft, CUSTOMS[0].build().unwrap());
    keys(&[DOWN; FINISH]);
    keys(&[CONFIRM, RIGHT]);
    #[cfg(debug_assertions)]
    super::tests::preview("midnight-kit");
    assert_ne!(snapshot(), draft);
    press(BACK);
    assert_eq!(snapshot(), draft);
    keys(&[DOWN, CONFIRM, RIGHT]);
    let rolled = snapshot();
    assert_ne!(rolled.slot(0), draft.slot(0));
    assert_eq!(rolled.slot(5), draft.slot(5));
    keys(&[CONFIRM, DOWN, CONFIRM, LEFT, CONFIRM]);
    assert_eq!(Floor::load(ini).cars[0], rolled);
    keys(&[GARAGE_KEY, DOWN, CONFIRM, DOWN, DOWN, CONFIRM, RIGHT, BACK]);
    assert_eq!(poll().id, 0);
    keys(&[DOWN, DOWN, CONFIRM, RIGHT, CONFIRM]);
    let expected = Floor::load(ini).cars;
    assert_eq!(expected[0], CUSTOMS[3].build().unwrap());
    keys(&[UP; 4]);
    scene(0);
    #[cfg(debug_assertions)]
    super::tests::preview("dream");
    keys(&[CONFIRM, BACK]);
    assert_eq!(poll().id, 0);
    keys(&[CONFIRM, CONFIRM]);
    let mut r = poll();
    for (i, car) in expected.iter().enumerate() {
        assert_eq!((r.op, r.flags, r.value, r.reserved), (41, i as u32, car.model.key, car.spawn_style()));
        assert!(visor::display_locked());
        assert_eq!(poll().id, 0);
        visor::publish_scene((1 << (i + 1)) - 1, 0, 0);
        r = visor::poll(1, r.id, 1);
    }
    assert_eq!(r.id, 0);
    press(DOWN);
    #[cfg(debug_assertions)]
    super::tests::preview("dream-live");
    press(CONFIRM);
    assert!(!state().as_ref().unwrap().menu.spawn.garage.editing());
    keys(&[UP, UP, UP, CONFIRM, CONFIRM]);
    let clear = poll();
    assert_eq!((clear.op, clear.value, clear.flags, clear.reserved), (42, 0, 0, 0));
    scene(0);
    assert_eq!(visor::poll(1, clear.id, 1).id, 0);
    assert_eq!(Floor::load(ini).cars, expected);
    press(TOGGLE);
    std::fs::remove_file(ini.with_file_name("ram-assist").join("dream-garage.txt")).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checking_view_requires_the_selected_successful_f10_seat() {
        use larp_gpu::emoto::{Bike, Mode};
        let mut s = State {
            path: Default::default(), file: crate::settings::file::File::parse(""),
            opts: vec![], menu: Default::default(), manager: None, live: false, applied: false,
        };
        s.menu.open = true;
        s.menu.page = SPAWN;
        s.menu.spawn.shelf = Shelf::Electric;
        s.menu.spawn.garage.electric = vec![(Bike::Ultra, Mode::Manual), (Bike::Light, Mode::Manual)];
        s.menu.cursor[SPAWN] = 1;
        for reply in [Err("busy"), Err("rejected"), Ok(())] {
            s.menu.spawn.garage.edit = Some(Edit::QuickSeat(18, Bike::Light, 17));
            assert!(checking_view(&s).is_none());
            assert!(!electric::finish_mount(&mut s, 19, Ok(())));
            assert!(checking_view(&s).is_none());
            assert!(electric::finish_mount(&mut s, 18, reply));
            assert_eq!(checking_view(&s).is_some(), reply.is_ok());
        }
        let (bike, generation, since) = checking_view(&s).unwrap();
        assert_eq!((bike, generation), (Bike::Light, 17));
        s.menu.cursor[SPAWN] = 0;
        assert!(checking_view(&s).is_none());
        s.menu.cursor[SPAWN] = 1;
        s.menu.open = false;
        assert!(checking_view(&s).is_none());
        s.menu.open = true;
        s.menu.page = GARAGE;
        assert!(checking_view(&s).is_none());
        s.menu.page = SPAWN;
        assert!(!electric::reveal_mount(&mut s, since, |_, _, _| true));
        assert!(checking_view(&s).is_none());
        s.menu.spawn.garage.cancel();
        assert!(checking_view(&s).is_none());
    }

    #[test]
    fn garage_save_explains_inspection_and_limits_on_every_device() {
        use prompts::Device;
        for (device, save, inspect) in [
            (Device::Keyboard, "Enter", "V"),
            (Device::Xbox, "A", "RT"),
            (Device::PlayStation, "Cross", "R2"),
        ] {
            let help = device.help(SAVE_HELP);
            assert!(help.starts_with(&format!("{save} saves")));
            assert!(help.contains(&format!("{inspect} checks fitted parts")));
            for limit in ["damage", "plates", "inventory", "individual shop upgrades"] {
                assert!(help.contains(limit));
            }
            assert!(wrap(&help, usize::from(COLUMNS - 2)).len() <= 3);
        }
    }

    #[test]
    fn boomazoom_burst_is_a_reversible_tune_and_factory_stays_stock() {
        let key = 0x3CBD_42C5_0F14_6E14;
        let stock = Build::checked(key, 0).unwrap();
        assert_eq!(stock.model.code, "mobilityscooter");
        assert_eq!(stock.spawn_style(), 0);
        assert!(!stock.supports_nitrous());
        assert!(Build::checked(key, NITROUS).is_none());
        let mut scooter = AISLE_5.build().unwrap();
        assert_eq!(scooter.model, stock.model);
        assert_eq!(scooter.specs(), ["Burst", "Factory", "On"]);
        assert_eq!(scooter.part(5), "Drive + NOS");
        assert!(!stock.scooter_nos());
        assert_eq!(scooter.spawn_style() & (OPTIONS | 0x00ff_f000), 5 << 20);
        for tune in [1, 2, 3, 4, 5, 6, 7] {
            scooter.set(5, tune);
            assert_eq!(scooter.scooter_nos(), tune == 5);
            let saved = Collection { theme: 0, cars: vec![scooter] }.encode();
            let restored = Collection::decode(&saved).unwrap().cars[0];
            assert_eq!(restored, scooter);
            assert_eq!(restored.spawn_style() >> 20 & 15, tune as u32);
        }
        assert_eq!(Build::checked(key, 0), Some(stock));
    }

    #[test]
    fn trim_is_model_specific_and_independent_of_power_lights_and_wheels() {
        assert!(FILMS.iter().chain(MOVIE_BIKES).all(|film| film.build().unwrap().kit().is_some()));
        let stock = Build::checked(CUSTOMS[0].build().unwrap().model.key, 0x82307367).unwrap();
        assert!(Build::checked(stock.model.key, stock.style | KIT).is_none());
        let old = Collection::decode("garage-v1 Coast\nelegy 92307121\n").unwrap();
        assert_eq!(old.cars[0].kit(), None);
        for (name, style) in [("manchez", 0x3e200005), ("sanchez", 0x1e200006)] {
            let mut bike = CUSTOMS.iter().find(|x| x.1 == name).unwrap().build().unwrap();
            assert_eq!(bike.kit(), Some("Supermoto"));
            assert!(bike.street_tires());
            assert_eq!(bike.spawn_style(), style);
            assert_eq!(bike.specs(), ["2x", "Factory", "On"]);
            assert_eq!(Build::checked(bike.model.key, style), Some(bike));
            for light in 0..=2 {
                bike.set(6, light);
                assert_eq!(bike.slot(6), light);
                assert_eq!(bike.kit(), Some("Supermoto"));
                assert_eq!(bike.spawn_style(), (style & !(3 << 24)) | (light as u32) << 24);
            }
        }
    }

    #[test]
    fn street_tires_preserve_old_builds_and_reject_incompatible_parts() {
        let text = "garage-v1 Coast\nmanchez 3a300005\nsanchez 1a300006\nmanchez 3e200005\nsanchez 1e200006\n";
        let saved = Collection::decode(text).unwrap();
        assert_eq!(saved.encode(), text);
        for (i, bike) in saved.cars.iter().enumerate() {
            assert_eq!(bike.street_tires(), i >= 2);
            assert_eq!(bike.specs()[0], if i >= 2 { "2x" } else { "5x" });
            assert_eq!(bike.spawn_style(), bike.style);
            assert!(Build::checked(bike.model.key, bike.style | STREET | (1 << 12)).is_none());
            assert!(Build::checked(bike.model.key, bike.style | (3 << 24)).is_none());
            let legacy = Build::checked(bike.model.key, bike.style | (14 << 16)).unwrap();
            assert_eq!(legacy.spawn_style(), bike.style);
        }
        for model in MODELS.iter().filter(|m| m.kind == 1) {
            let supported = matches!(model.code, "manchez" | "sanchez" | "enduro");
            assert_eq!(Build::checked(model.key, STREET).is_some(), supported);
        }
        let old = Collection::decode("garage-v1 Coast\nsanchez 8a300003\n").unwrap();
        assert_eq!(old.cars[0].spawn_style(), 0x8a300003);
        assert_eq!(old.cars[0].specs(), ["5x", "Factory", "On"]);
        assert!(!old.cars[0].street_tires());
    }

    #[test]
    fn live_cvt_cannot_be_replayed_as_a_power_tune_or_hide_shop_nitrous() {
        // Saving a one-based 8 would occupy the existing shop kit flag.
        let eighth = (visor::BIKE_CVT_TUNE as u32 + 1) << 20;
        assert_eq!(eighth, NITROUS);
        for bike in MODELS.iter().filter(|m| m.kind == 1 && m.group == "Motorcycles") {
            let stock = Build::checked(bike.key, 0).unwrap();
            let mut restored = Build::checked(bike.key, eighth);
            assert_eq!(restored.is_some(), stock.supports_nitrous());
            if let Some(kit) = restored.as_mut() {
                assert_eq!(kit.slot(5), 0);
                kit.set(5, 7);
                assert_eq!(kit.spawn_style(), NITROUS | (7 << 20));
            }
        }
    }

    #[test]
    fn optional_bike_presets_round_trip_with_exact_spawn_styles() {
        let text = "garage-v1 Coast\nsanchez 32400005\nmanchez 62200005\nenduro 7e500001\n";
        let saved = Collection::decode(text).unwrap();
        assert_eq!(saved.encode(), text);
        let expected = [
            ("sanchez", 0x32400005, "Smooth", "Dark Blue", "Yellow Bird"),
            ("manchez", 0x62200005, "2x", "Dark Blue", "Harbor Blue"),
            ("enduro", 0x7e500001, "Burst", "Harbor Grey", "Pure Violet"),
        ];
        assert_eq!(saved.cars.len(), expected.len());
        for (bike, (code, style, power, primary, accent)) in saved.cars.iter().zip(expected) {
            assert_eq!(bike.model.code, code);
            assert!(bike.displayable());
            assert_eq!(bike.spawn_style(), style);
            assert_eq!(bike.specs()[0], power);
            assert_eq!((bike.part(0), bike.part(7)), (primary, accent));
            assert_eq!(bike.street_tires(), code == "enduro");
            assert_eq!(bike.kit(), (code == "enduro").then_some("Supermoto"));
        }
    }

    #[test]
    fn movie_bikes_keep_their_own_paint_and_use_the_supermoto_tune_on_dirt_bikes() {
        assert_eq!(MOVIE_BIKES.len(), 4);
        assert!(FILMS.iter().all(|s| s.build().unwrap().model.group != "Motorcycles"));
        for (slot, (code, style)) in [
            ("manchez", 0x6e200007),
            ("sanchez", 0x8e200003),
            ("enduro", 0x5e200003),
        ].into_iter().enumerate() {
            let bike = MOVIE_BIKES[slot].build().unwrap();
            assert_eq!(bike.model.code, code);
            assert_eq!(bike.kit(), Some("Supermoto"));
            assert_eq!(bike.spawn_style(), style);
            assert_eq!(bike.specs(), ["2x", "Factory", "On"]);
            assert!(bike.street_tires());
            assert_eq!(Build::checked(bike.model.key, style), Some(bike));
        }
        let road = MOVIE_BIKES[3].build().unwrap();
        assert_eq!(road.model.code, "carbonrs");
        assert_eq!(road.kit(), Some("Driftline"));
        assert_eq!(road.spawn_style(), 0x6a300005);
        assert!(!road.street_tires());
    }

    #[test]
    fn every_theme_loads_by_name_and_round_trips() {
        for (index, name) in THEMES.iter().enumerate() {
            let saved = format!("garage-v1 {name}\n");
            let collection = Collection::decode(&saved).unwrap();
            assert_eq!(collection.theme, index);
            assert_eq!(collection.encode(), saved);
        }
    }

    #[test]
    fn presets_and_saved_styles_roundtrip() {
        let c = Collection {
            theme: 3,
            cars: FILMS.iter().chain(MOVIE_BIKES).map(|s| s.build().unwrap()).collect(),
        };
        let copy = Collection::decode(&c.encode()).unwrap();
        assert_eq!(copy.theme, 3);
        assert_eq!(copy.cars, c.cars);
        assert_eq!(copy.cars[0].style, 0x9a307121);
        assert_eq!(copy.cars[0].specs(), ["5x", "Race Sport", "On"]);
        for car in &copy.cars {
            assert_eq!(car.slot(5), if car.supports_street_tires() { 2 } else { 3 });
            assert_eq!((car.slot(6), car.slot(4)), (2, 0));
        }
        let old = Collection::decode("garage-v1 Coast\nelegy 600e7121\n").unwrap();
        assert_eq!(old.cars[0].style, 0x600e7121);
        assert_eq!(old.cars[0].spawn_style(), 0x60007121);
        assert_eq!(old.cars[0].specs(), ["1x", "Race Sport", "Auto"]);
        assert!(!ORDER.contains(&4));
        assert_eq!(
            FIELDS.iter().map(|x| x.2.len()).collect::<Vec<_>>(),
            [9, 6, 4, 8, 14, 7, 2, 9]
        );
        for invalid in [
            "unknown 00000000",
            "elegy ffffffff",
            "elegy 0000000a",
            "sanchez 00800000",
            "elegy 0000000",
            "prop_am_bench_01a 00000000",
        ] {
            assert!(Collection::decode(&format!("garage-v1 Coast\n{invalid}\n")).is_none());
        }
        assert!(
            Collection::decode(&format!(
                "garage-v1 Coast\n{}",
                "elegy 00000000\n".repeat(MAX + 1)
            ))
            .is_none()
        );
    }
}
