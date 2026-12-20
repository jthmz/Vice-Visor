//! Three personal display bays and the Midnight Customs paint book.
//! Drafts and previews stay in memory. A confirmed assignment saves a copy
//! of the build, so replacing a Garage slot cannot change the lineup.
use super::*;

#[rustfmt::skip]
pub(super) const CUSTOMS: &[Special] = &[
    Special("Violet Hour", "italirsx", [7,8,6,3,7], "Pure Violet with deep pink accents. Purple glass, race rims and hot pink underglow."),
    Special("Biscayne Blue", "comet7", [6,1,5,1,3], "Harbor Blue with pearl-grey trim, split rims and cool blue neon."),
    Special("Sun King", "coquette4", [3,5,4,2,6], "Racing yellow over midnight blue. Dark glass and white light along the floor."),
    Special("Radio Crush", "cheetah2", [8,6,5,3,1], "Pink bodywork with blue accents. Classic Six rims and cyan glass lean into the 1990s."),
    Special("Cafe Racer", "mambagt", [2,3,2,2,8], "Mahogany and gold, wire rims and white light on a classic roadster."),
    Special("Palm Reader", "windsor2", [4,1,1,4,8], "A pale green convertible with grey accents, wire rims and green neon."),
    Special("Night Ferry", "gauntlet4", [5,7,4,1,4], "Blue muscle with violet highlights, a dark tint and Sport Five rims."),
    Special("Fire Escape", "dominator9", [2,8,3,3,7], "Deep mahogany with pink accents. Smoke glass after sundown."),
    Special("High Voltage", "sultan", [4,7,6,4,6], "Pistachio and purple with lightweight rims and green neon."),
    Special("Ice Machine", "thrax", [1,6,5,2,3], "Harbor Grey and blue on split rims. White light and cyan glass."),
    Special("Pink Noise", "nightblade2", [8,5,0,0,0], "Deep blue trim on pink paint. A cruiser that keeps its original motorcycle fittings."),
    Special("Blue Note", "fcr", [5,3,0,0,0], "Midnight blue and gold on a cafe bike with factory rims."),
    Special("Manchez / Supermoto", "manchez", [5,3,0,0,0], "Navy and gold, Streamlines graphics and Sport 2x. Experimental road-bike tread may leave tires stock."),
    Special("Sanchez / Supermoto", "sanchez", [6,1,0,0,0], "Blue and silver, Signature graphics and Sport 2x. Experimental road-tire cross-fit may leave tires stock."),
    // Append only. Shoot presets, saved finish choices and the Garage shortcut
    // retain the original fourteen paint entries and Aisle 5 at index 14.
    AISLE_5, BOARDWALK, KEY_LIME, BEACH_CAB, NIGHT_RUN, TEST_PILOT,
];

pub(super) const AISLE_5: Special = Special("Aisle 5 / NOS", "mobilityscooter", [7,3,0,0,0],
    "Tap, release, then hold gas for NOS. In Vehicle, choose Road rockets for ground speed or Arm jets for flight.");
const BOARDWALK: Special = Special("Boardwalk / 1x", "mobilityscooter", [1,9,0,0,0],
    "Harbor Grey over Met Blue. Normal 1x power for slow passes and close camera work.");
const KEY_LIME: Special = Special("Key Lime / Smooth", "mobilityscooter", [4,5,0,0,0],
    "Pistachio Green with navy trim. Smooth gives you a 2x launch and eases back to 1x as speed builds.");
const BEACH_CAB: Special = Special("Beach Cab / 2x", "mobilityscooter", [3,2,0,0,0],
    "Yellow Bird with mahogany trim. Sport 2x for city runs. For ground thrust, board and choose Vehicle > Road rockets > Grip.");
const NIGHT_RUN: Special = Special("Night Run / 5x", "mobilityscooter", [9,3,0,0,0],
    "Met Blue and gold with the Quick 5x tune. Ease onto the gas. F9 shows your actual speed.");
const TEST_PILOT: Special = Special("Test Pilot / NOS", "mobilityscooter", [8,1,0,0,0],
    "Pink and silver with Drive + NOS. For flight, board on level ground and choose Vehicle > Arm jets. Wings open in flight.");

// Only acceleration is saved with the paint. Rocket controls require a
// separate request from the driver, even on the flight-themed build.
pub(super) fn scooter_tune(preset: &Special) -> Option<usize> {
    match *preset {
        BOARDWALK => Some(1),
        BEACH_CAB => Some(2),
        NIGHT_RUN => Some(3),
        KEY_LIME => Some(4),
        AISLE_5 | TEST_PILOT => Some(5),
        _ => None,
    }
}

// (Skyline and the other movie cars are available through individual bays.)
const SHOWS: &[(&str, [usize; 3])] = &[
    ("Neon coast", [0,7,11]),
    ("Ocean Drive", [3,4,5]),
    ("Burnout club", [6,2,8]),
    ("The night shift", [10,9,1]),
    ("Supermoto club", [12,11,13]),
];
const BAY: [&str; 3] = ["Left", "Center", "Right"];
const CHANGE: &str = "Clear the parked display before editing this lineup.";
const FILE: &str = "dream-garage.txt";
type Rows = Vec<(String, String, &'static str)>;

impl Build {
    pub(super) fn displayable(self) -> bool {
        matches!(self.model.group, "Sports & supercars" | "Luxury & coupes" | "Sports classics"
            | "City cars" | "Motorcycles" | "Muscle & classics" | "SUVs")
    }

    fn grade(self) -> &'static str {
        match self.slot(5) {
            7 => "Max / 10x",
            6 => "Overdrive / 7x",
            5 if self.scooter_nos() => SCOOTER_POWER,
            5 => "Burst / 5x",
            4 => "Smooth / 2-1x",
            3 => "S / 5x",
            2 => "A / 2x",
            _ => "Stock / 1x",
        }
    }
}

pub(super) fn finish(mut ride: Build, i: usize) -> Build {
    for (slot, part) in [0, 7, 1, 2, 3].into_iter().zip(CUSTOMS[i].2) {
        // Keep non-paint parts on bikes. Bike finishes are color pairs.
        if matches!(slot, 0 | 7) || (part != 0 && !matches!(ride.model.group, "Motorcycles" | "Bicycles & scooters")) {
            ride.set(slot, part);
        }
    }
    ride
}

pub(super) fn remix(mut ride: Build, previous: Build) -> Build {
    let pick = |n, avoid: usize| shuffled(n, avoid.checked_sub(1)).unwrap_or(0) + 1;
    let eligible = (1..=PAINT.len())
        .filter(|&color| color != previous.slot(0) && color != ride.slot(0));
    let index = shuffled(eligible.clone().count(), None).unwrap_or(0);
    let primary = eligible.into_iter().nth(index).unwrap_or(1);
    ride.set(0, primary);
    ride.set(7, pick(PAINT.len(), primary));
    if !matches!(ride.model.group, "Motorcycles" | "Bicycles & scooters") {
        for i in [1,2,3] {
            ride.set(i, pick(FIELDS[i].2.len(), previous.slot(i)));
        }
    }
    ride
}

pub(super) fn bay_index(at: usize) -> Option<usize> {
    at.checked_sub(1).filter(|&i| i < 3)
}

fn preset(index: usize) -> [Build; 3] {
    SHOWS[index].1.map(|n| CUSTOMS[n].build().expect("checked showroom catalog"))
}

pub(super) struct Floor {
    pub(super) cars: [Build; 3],
    pub(super) locked: bool,
    previous: Option<String>,
}

impl Default for Floor {
    fn default() -> Self {
        Self { cars: preset(0), locked: false, previous: None }
    }
}

impl Floor {
    fn path(ini: &Path) -> std::path::PathBuf {
        ini.with_file_name("ram-assist").join(FILE)
    }

    fn decode(text: &str) -> Option<[Build; 3]> {
        let mut lines = text.lines();
        if lines.next()? != "dream-v1" { return None; }
        let mut cars = Vec::with_capacity(3);
        for line in lines {
            let (code, hex) = line.split_once(' ')?;
            if cars.len() >= 3 || hex.len() != 8 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
            let model = MODELS.iter().find(|v| v.code == code)?;
            let car = Build::checked(model.key, u32::from_str_radix(hex, 16).ok()?)?;
            if !car.displayable() || car.style != car.spawn_style() { return None; }
            cars.push(car);
        }
        cars.try_into().ok()
    }

    pub(super) fn load(ini: &Path) -> Self {
        let file = Self::path(ini);
        if file.metadata().is_ok_and(|m| m.len() > 1024) {
            return Self { locked: true, ..Self::default() };
        }
        match read_settings(&file) {
            Ok(None) => Self::default(),
            Ok(Some(text)) if text.len() <= 1024 => match Self::decode(&text) {
                Some(cars) => Self { cars, previous: Some(text), locked: false },
                None => Self { locked: true, ..Self::default() },
            },
            _ => Self { locked: true, ..Self::default() },
        }
    }

    fn store(&mut self, ini: &Path, cars: [Build; 3]) -> Result<(), &'static str> {
        if self.locked { return Err("Review dream-garage.txt before editing."); }
        if visor::display_locked() { return Err(CHANGE); }
        let mut text = "dream-v1\n".to_owned();
        for ride in cars {
            text.push_str(&format!("{} {:08x}\n", ride.model.code, ride.spawn_style()));
        }
        let valid = Self::decode(&text).ok_or("Choose a car or motorcycle for each bay.")?;
        let path = Self::path(ini);
        std::fs::create_dir_all(path.parent().unwrap())
            .and_then(|_| save(&path, self.previous.as_deref(), &text))
            .map_err(|_| "Could not save the lineup. Check for other edits or permissions.")?;
        self.cars = valid;
        self.previous = Some(text);
        Ok(())
    }
}

impl Garage {
    pub(super) fn lineup(&self) -> [Build; 3] {
        let mut cars = self.floor.cars;
        match self.edit {
            Some(Edit::Bay(i, b)) => cars[i] = b,
            Some(Edit::Lineup(i)) => cars = preset(i),
            _ => {}
        }
        cars
    }

    fn choices(&self) -> Vec<Build> {
        let mut all = vec![];
        for c in self.data.cars.iter().copied()
            .chain(CUSTOMS.iter().chain(FILMS).chain(MOVIE_BIKES).filter_map(Special::build))
            .chain(self.floor.cars)
        {
            if c.displayable() && !all.contains(&c) { all.push(c); }
        }
        all
    }

    pub(super) fn choose_display(&mut self, at: usize) -> Option<String> {
        if (1..=4).contains(&at) && visor::display_locked() { return Some(CHANGE.into()); }
        self.edit = Some(match at {
            0 if self.floor.locked => return Some("Check dream-garage.txt before displaying.".into()),
            0 => Edit::Display,
            1..=3 => Edit::Bay(at - 1, self.floor.cars[at - 1]),
            4 => Edit::Lineup(SHOWS.iter().enumerate().position(|(i, _)| preset(i) == self.floor.cars).unwrap_or(0)),
            5 => Edit::Clear,
            _ => return None,
        });
        None
    }

    pub(super) fn adjust(&mut self, ini: &Path, edit: Edit, a: u32) -> Option<String> {
        let studio = if let View::Studio(ride, _) = self.view { Some(ride) } else { None };
        if a & CONFIRM == 0 {
            if a & (LEFT | RIGHT | UP | DOWN) == 0 { return None; }
            self.edit = Some(match edit {
                Edit::Finish(n) => Edit::Finish(step(a, n, CUSTOMS.len())),
                Edit::Remix(previous) => Edit::Remix(remix(studio?, previous)),
                Edit::Assign(bay) => Edit::Assign(step(a, bay, 3)),
                Edit::Lineup(n) => Edit::Lineup(step(a, n, SHOWS.len())),
                Edit::Bay(bay, ride) => {
                    let all = self.choices();
                    let n = all.iter().position(|&r| r == ride).unwrap_or(0);
                    Edit::Bay(bay, all[step(a, n, all.len())])
                }
                _ => edit,
            });
            return None;
        }
        let cars = self.lineup();
        self.cancel();
        match edit {
            Edit::Finish(_) | Edit::Remix(_) => {
                if let View::Studio(ride, _) = &mut self.view {
                    *ride = match edit {
                        Edit::Finish(n) => finish(*ride, n),
                        Edit::Remix(draft) => draft,
                        _ => unreachable!(),
                    };
                }
                Some("Draft updated. Save or spawn when ready.".into())
            }
            Edit::Assign(bay) => {
                let mut next = self.floor.cars;
                next[bay] = studio?;
                Some(match self.floor.store(ini, next) {
                    Ok(()) => format!("Saved to Dream Garage / {} bay.", BAY[bay]),
                    Err(msg) => msg.into(),
                })
            }
            Edit::Lineup(_) | Edit::Bay(..) => Some(match self.floor.store(ini, cars) {
                Ok(()) => "Lineup saved. Open the showroom to display it.".into(),
                Err(msg) => msg.into(),
            }),
            Edit::Display => visor::open_showroom(cars.map(|c| (c.model.key, c.spawn_style())))
                .err().map(String::from),
            Edit::Clear => visor::submit(42, 0, 0, "Clear display").err().map(String::from),
            _ => None,
        }
    }

    pub(super) fn studio_rows(&self, ride: Build, rows: &mut Rows) {
        rows.push(("Finish kits".into(), if let Some(Edit::Finish(n)) = self.edit {
            format!("< {} >", CUSTOMS[n].0)
        } else { format!("{} looks", CUSTOMS.len()) }, "preview"));
        rows.push(("Remix this build".into(), if matches!(self.edit, Some(Edit::Remix(_))) {
            ride.finish()
        } else { "Random finish".into() }, "roll"));
        rows.push(("Send to Dream Garage".into(), if let Some(Edit::Assign(bay)) = self.edit {
            format!("< {} >", BAY[bay])
        } else if ride.displayable() { "Pick a bay".into() } else { "Unavailable".into() }, "save"));
    }

    pub(super) fn assignment_help(&self) -> String {
        if let Some(Edit::Assign(i)) = self.edit {
            format!("Replace {} in the {} bay? Confirm to save a copy of this design. Your garage slots stay as they are.", self.floor.cars[i].model.name, BAY[i])
        } else {
            "Save a copy of this design in one of three display bays. Pick a bay and confirm to replace its build.".into()
        }
    }

    pub(super) fn show_floor(&self, at: usize, rows: &mut Rows) -> String {
        let cars = self.lineup();
        let mask = visor::scene().map(|(b, ..)| b);
        let occupancy = mask.map_or_else(|| "Preview only".to_owned(), |m| format!("{} / 3 parked", m.count_ones()));
        rows.push(("Open showroom".into(), occupancy, if matches!(self.edit, Some(Edit::Display)) { "PARK?" } else { "review" }));
        for (i, car) in cars.iter().enumerate() {
            let parked = mask.is_some_and(|m| m & (1 << i) != 0);
            let choosing = matches!(self.edit, Some(Edit::Bay(bay, _)) if i == bay);
            rows.push((format!("{} bay", BAY[i]), if choosing { format!("< {} >", car.model.name) } else { car.model.name.into() },
                if parked { "parked" } else if choosing { "confirm" } else { "choose" }));
        }
        rows.push(("Choose lineup".into(), if let Some(Edit::Lineup(i)) = self.edit {
            format!("< {} >", SHOWS[i].0)
        } else {
            SHOWS.iter().enumerate().find(|(i, _)| preset(*i) == cars)
                .map_or("Custom", |(_, (label, _))| *label).into()
        }, "choose"));
        rows.push(("Clear display".into(), "Parked cars".into(), if matches!(self.edit, Some(Edit::Clear)) { "CLEAR?" } else { "review" }));
        rows.push(("Back to Garage".into(), String::new(), "back"));
        match self.edit {
            Some(Edit::Display) => "Park the missing cars 8 m ahead? Face an empty, flat lot at least 16 m wide. The game may place cars through obstacles.".into(),
            Some(Edit::Clear) => "Remove the empty parked cars from this display? Your lineup stays saved. Cars driven away stay in the world.".into(),
            Some(Edit::Lineup(_)) => "Choose a trio with Left or Right. Confirm to replace all three saved bays. Back keeps your lineup.".into(),
            _ => match at {
                0 => "Stand on foot in a flat, empty lot. Park up to three cars, walk around them and drive one out. Reopen to fill empty bays.".into(),
                1..=3 => {
                    let c = cars[at-1];
                    format!("{} / {} / {}. Browse saved builds, Customs and movie cars. Confirm to keep this bay.", c.model.name, c.finish(), c.grade())
                }
                4 => "Preview a lineup. Confirm to replace all three bays together.".into(),
                5 => "Clear only empty display vehicles. Leave the cars before clearing them.".into(),
                _ => "Return to the Garage. The display remains in place.".into(),
            },
        }
    }
}

#[test]
fn scooter_presets_round_trip_paint_and_tune_without_live_rocket_modes() {
    // Explicit expectations protect the ABI and pre-existing catalog indices.
    assert_eq!(CUSTOMS[12].0, "Manchez / Supermoto");
    assert_eq!(CUSTOMS[13].0, "Sanchez / Supermoto");
    assert_eq!(CUSTOMS[14].0, "Aisle 5 / NOS");
    for (i, style, label) in [
        (14, 0x3250_0007, "Burst"), (15, 0x9210_0001, "1x"), (16, 0x5240_0004, "Smooth"),
        (17, 0x2220_0003, "2x"), (18, 0x3230_0009, "5x"), (19, 0x1250_0008, "Burst"),
    ] {
        let ride = CUSTOMS[i].build().unwrap();
        assert_eq!(ride.model.code, "mobilityscooter");
        assert_eq!(ride.spawn_style(), style);
        assert_eq!(ride.specs(), [label, "Factory", "On"]);
        assert_eq!(ride.scooter_nos(), label == "Burst");
        assert_eq!(ride.style & OPTIONS, 0);
        assert!(!ride.displayable());
        let save = Collection { theme: 0, cars: vec![ride] }.encode();
        assert_eq!(Collection::decode(&save).unwrap().cars, [ride]);
        // A finish-only preview must never copy power or activate a mode.
        let painted = finish(BOARDWALK.build().unwrap(), i);
        assert_eq!(painted.finish(), ride.finish());
        assert_eq!(painted.specs(), ["1x", "Factory", "On"]);
    }
}

#[test]
fn smooth_power_survives_saves_and_display_bays() {
    let rows = "elegy 9a407121\nmanchez 3e400005\nsanchez 1e400006\n";
    let file = format!("garage-v1 Coast\n{rows}");
    let saved = Collection::decode(&file).unwrap();
    assert_eq!(saved.encode(), file);
    let bays = Floor::decode(&format!("dream-v1\n{rows}")).unwrap();
    assert_eq!(saved.cars.as_slice(), bays.as_slice());
    for car in bays {
        assert_eq!(car.grade(), "Smooth / 2-1x");
        assert_eq!(car.specs()[0], "Smooth");
        assert_eq!(finish(car, 0).slot(5), 4);
    }
}
