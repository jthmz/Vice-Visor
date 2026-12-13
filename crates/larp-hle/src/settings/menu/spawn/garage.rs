//! F10 Garage. Only known vehicle codes and validated part choices cross the
//! save boundary. Names, vehicle handles and game assets never go to disk.
use super::*;

const MAX: usize = 32;
const THEMES: &[&str] = &["Coast", "Sunset", "Lagoon", "Midnight", "Contrast"];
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
    [240, 60, 129],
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
    ("Acceleration", 13, &["Normal 1x", "Sport 2x", "Quick 5x"]),
    ("Headlights", 14, &["Normal", "On"]),
    ("Accent paint", 19, PAINT),
];
// Garage v1 still reads and preserves slot 4. It selects wheel positions,
// which can make tires disappear. Never offer it or send it to the game.
pub(super) const ORDER: [usize; 7] = [0, 7, 1, 2, 3, 5, 6];
const REMOVE: usize = 2 + ORDER.len();
pub(super) const TIPS: [&str; 8] = [
    "The illustration previews approximate colors. The actual finish depends on the vehicle and light.",
    "Choose a tint for compatible glass. Some vehicles have no tintable windows.",
    "Add a glow under the car. Some vehicles have no lighting kit.",
    "Choose a rim style for compatible wheels.",
    "Factory wheel positions are preserved.",
    "Power kicks in when you drive this build. Pick Normal to clear the boost. Actual speed varies by vehicle.",
    "Use normal lighting or keep the headlights on.",
    "Secondary paint appears on models with a second paint surface.",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Build {
    model: Model,
    style: u32,
}
impl Build {
    fn checked(key: u64, style: u32) -> Option<Self> {
        let model = *MODELS.iter().find(|m| m.kind == 1 && m.key == key)?;
        let b = Self { model, style };
        FIELDS
            .iter()
            .enumerate()
            .all(|(i, f)| b.slot(i) <= f.2.len())
            .then_some(b)
    }
    fn slot(self, i: usize) -> usize {
        ((self.style >> (4 * i)) & 15) as usize
    }
    fn set(&mut self, i: usize, n: usize) {
        debug_assert!(n <= FIELDS[i].2.len());
        self.style = (self.style & !(15 << (4 * i))) | (n as u32) << (4 * i);
    }
    fn part(self, i: usize) -> &'static str {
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

pub(super) struct Special(&'static str, &'static str, [usize; 5], &'static str);
impl Special {
    fn build(&self) -> Option<Build> {
        let model = *MODELS.iter().find(|m| m.kind == 1 && m.code == self.1)?;
        let mut b = Build { model, style: 0 };
        for (i, n) in [0, 7, 1, 2, 3].into_iter().zip(self.2) {
            b.set(i, n);
        }
        b.set(5, 3); // Quick 5x, only active in the driver's seat.
        b.set(6, 2); // Headlights on.
        Some(b)
    }
}
// Original two-tone designs using the game's catalog, without movie decals.
#[rustfmt::skip]
pub(super) const FILMS:&[Special]=&[
    Special("Skyline / Silver Rush","elegy",[1,9,2,1,7],"A street-racing tribute. Harbor Grey with deep Met Blue on an Elegy, blue underglow and race rims."),
    Special("Supra / Solar Flare","penumbraff",[3,2,2,4,6],"Gold and mahogany with green neon. A street-racing tribute on the Penumbra FF."),
    Special("Charger / Midnight Run","gauntlet5",[5,1,4,2,4],"Deep navy muscle with smoke glass and white neon, in the spirit of a quarter-mile legend."),
    Special("Tokyo / Drift Signal","futo",[7,8,6,3,3],"Violet and pink for a midnight drift through the city."),
    Special("Eclipse / Lime Wire","penumbra",[4,5,2,4,7],"A green street coupe with navy accents and green neon."),
    Special("Eleanor / Steel Shadow","dominatorclassic",[1,5,3,2,1],"Silver-grey with dark blue trim and six-spoke rims."),
    Special("Knight / Night Watch","ruiner",[5,2,4,3,3],"A dark retro coupe with mahogany trim, deep tint and pink underglow."),
    Special("Vice / Ocean Drive","infernus2",[8,7,5,1,6],"A coastal supercar with cyan glass and a pink and violet finish."),
    Special("Le Mans / Gold Line","coquette2",[6,3,1,2,4],"Harbor Blue meets racing yellow on a classic sports car."),
    Special("Outrun / After Hours","cometretro",[7,6,2,3,8],"A two-tone Comet with wire rims, smoke glass and hot pink underglow."),
    Special("Neon / Night Rider","carbonrs",[5,6,0,0,0],"A two-tone sport bike. Only supported paint surfaces change."),
    Special("Desert / Dust Devil","sanchez",[3,8,0,0,0],"A bright trail motorcycle with a gold and pink finish.")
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

#[derive(Default, Clone, Copy)]
enum View {
    #[default]
    Home,
    Movies,
    Studio(Build, Option<usize>),
}
#[derive(Clone, Copy)]
enum Edit {
    Part(usize, usize),
    Theme(usize),
    Spawn,
    Delete,
}
#[derive(Default)]
pub(super) struct Garage {
    data: Collection,
    previous: Option<String>,
    locked: bool,
    view: View,
    edit: Option<Edit>,
    origin: Option<(View, usize)>,
}
impl Garage {
    fn path(ini: &Path) -> std::path::PathBuf {
        ini.with_file_name("ram-assist").join("garage.txt")
    }
    pub(super) fn load(ini: &Path) -> Self {
        let file = Self::path(ini);
        let mut g = Self::default();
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
        self.edit = None;
    }
    fn preview(&self, at: usize) -> Option<Build> {
        match self.view {
            View::Home if at == 1 => recent(),
            View::Home if at == 2 => FILMS.first()?.build(),
            View::Home => self.data.cars.get(at.checked_sub(4)?).copied(),
            View::Movies => FILMS.get(at)?.build(),
            View::Studio(mut ride, _) => {
                if let Some(Edit::Part(i, n)) = self.edit {
                    ride.set(i, n);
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
pub(super) fn movies(s: &mut State) {
    enter(s, View::Movies, 0)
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
        ride = g.preview(at);
    }
    if s.menu.page == SPAWN
        && let Some(row) = items(b, SPAWN).get(at)
    {
        match row.action {
            Action::Model(m) if m.kind == 1 => ride = Some(Build { model: m, style: 0 }),
            Action::Open(Shelf::Models(1, name)) => group = name,
            Action::Movies => ride = FILMS[0].build(),
            _ => {}
        }
    }
    if s.menu.page == RIDE {
        group = "Sports & supercars";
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
        for (i, value) in build.specs().into_iter().enumerate() {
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
    let at = s.menu.cursor[GARAGE];
    let g = &mut s.menu.spawn.garage;
    let yes = a & CONFIRM != 0;
    if let Some(edit) = g.edit {
        if a & BACK != 0 {
            g.cancel();
            return;
        }
        match edit {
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
                            enter(s, View::Home, 3 + i);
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
        View::Home => 4 + g.data.cars.len(),
        View::Movies => FILMS.len(),
        View::Studio(_, slot) => REMOVE + usize::from(slot.is_some()),
    };
    if a & BACK != 0 {
        match view {
            View::Home => close(s),
            View::Movies => enter(s, View::Home, 2),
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
    if navigate(s, a, len) || !yes {
        return;
    }
    let g = &mut s.menu.spawn.garage;
    match view {
        View::Home if at == 0 => {
            s.menu.note = visor::submit(40, 0, 0, "Read vehicle")
                .err()
                .map(String::from)
        }
        View::Home if at == 2 => movies(s),
        View::Home if at == 3 => g.edit = Some(Edit::Theme(g.data.theme)),
        View::Home | View::Movies => {
            if let Some(ride) = g.preview(at) {
                g.origin = Some((view, at));
                let slot = if matches!(view, View::Home) {
                    at.checked_sub(4)
                } else {
                    None
                };
                enter(s, View::Studio(ride, slot), 0);
            } else {
                s.menu.note = Some("Spawn a vehicle first, or pick a Movie car.".into());
            }
        }
        View::Studio(ride, index) => match at {
            0 => g.edit = Some(Edit::Spawn),
            1 => match g.save_build(&s.path, ride, index) {
                Ok(i) => {
                    enter(s, View::Home, i + 4);
                    s.menu.note = Some(format!("Saved {} to slot {:02}.", ride.model.name, i + 1));
                }
                Err(e) => s.menu.note = Some(e.into()),
            },
            2..REMOVE => {
                let field = ORDER[at - 2];
                g.edit = Some(Edit::Part(field, ride.slot(field)));
            }
            REMOVE if index.is_some() => g.edit = Some(Edit::Delete),
            _ => {}
        },
    }
}
pub(in crate::settings::menu) fn keys(b: &Browser) -> &'static str {
    match b.garage.edit {
        Some(Edit::Spawn) => "Enter/A spawn    Esc/B cancel    F10 close",
        Some(Edit::Delete) => "Enter/A remove    Esc/B cancel    F10 close",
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
        View::Home => {
            title = format!("Garage / {:02} of {MAX} saved", g.data.cars.len());
            rows.push(("Save current vehicle".into(), "Driver seat".into(), "save"));
            rows.push((
                "Last ride".into(),
                recent().map_or("No ride yet", |b| b.model.name).into(),
                "edit",
            ));
            rows.push((
                "Movie cars".into(),
                format!("{} builds", FILMS.len()),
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
            for (i, ride) in g.data.cars.iter().enumerate() {
                rows.push((
                    format!("{:02}  {}", i + 1, ride.model.name),
                    ride.finish(),
                    "edit",
                ));
            }
            help=match at{
                0=>"Save the catalog vehicle you are driving and its supported parts. For a new build, pick Movie cars or press V on a vehicle in Spawn.",
                1=>"Edit your last successful spawn. Press Q in F10 to recall it directly while on foot.",
                2=>"Choose a movie-inspired build. Change its finish and spawn or save it.",
                3=>"Choose Coast, Sunset, Lagoon, Midnight or high-contrast Contrast. Preview with the arrows, then confirm to keep it.",
                _=>"Open this build to spawn, customize or remove it. Your garage stays on this PC.",
            }.into();
        }
        View::Movies => {
            title = "Garage / Movie cars".into();
            for film in FILMS {
                rows.push((
                    film.0.into(),
                    film.build().map_or("Unavailable", |v| v.model.name).into(),
                    "studio",
                ));
            }
            help = FILMS[at].3.into();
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
            if slot.is_some() {
                rows.push((
                    "Remove from Garage".into(),
                    "Saved build only".into(),
                    "remove",
                ));
            }
            help=match g.edit{
                Some(Edit::Spawn)=>format!("Spawn {}? {} / {} / {}. Stand on foot with room to spare. Confirm once more.",ride.model.name,SIDE[b.placement[0]],DISTANCE[b.placement[1]],SEAT[b.placement[2]]),
                Some(Edit::Delete)=>"Remove this saved build? Enter or A confirms. Esc or B cancels.".into(),
                _=>match at{
                    0=>"Check placement and spawn this design. The picture previews your colors. The game supplies the vehicle.".into(),
                    1=>"Save this combination. The game chooses the remaining factory parts.".into(),
                    REMOVE=>"Remove this design without touching a live vehicle.".into(),
                    _=>TIPS[ORDER[at-2]].into()
                }
            }
        }
    }
    let status = if g.locked {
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
mod tests {
    use super::*;
    #[test]
    fn presets_and_saved_styles_roundtrip() {
        let c = Collection {
            theme: 3,
            cars: FILMS.iter().map(|s| s.build().unwrap()).collect(),
        };
        let copy = Collection::decode(&c.encode()).unwrap();
        assert_eq!(copy.theme, 3);
        assert_eq!(copy.cars, c.cars);
        assert_eq!(copy.cars[0].style, 0x92307121);
        assert_eq!(copy.cars[0].specs(), ["5x", "Race Sport", "On"]);
        assert!(copy.cars.iter().all(|c| c.slot(5) == 3 && c.slot(6) == 2 && c.slot(4) == 0));
        let old = Collection::decode("garage-v1 Coast\nelegy 600e7121\n").unwrap();
        assert_eq!(old.cars[0].style, 0x600e7121);
        assert_eq!(old.cars[0].spawn_style(), 0x60007121);
        assert_eq!(old.cars[0].specs(), ["1x", "Race Sport", "Auto"]);
        assert!(!ORDER.contains(&4));
        assert_eq!(
            FIELDS.iter().map(|x| x.2.len()).collect::<Vec<_>>(),
            [9, 6, 4, 8, 14, 3, 2, 9]
        );
        for invalid in [
            "unknown 00000000",
            "elegy ffffffff",
            "elegy 0000000a",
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
