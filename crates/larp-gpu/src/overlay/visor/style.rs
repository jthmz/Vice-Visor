//! Metadata goes on the title row outside the text grid. The fallback
//! renderer simply clips it. Only the F10 menu uses these local colors.
use super::super::OverlayPalette;
use super::{Color, Menu, Tone, blend, first, palette};

#[derive(Clone, Copy)]
pub(super) struct Style {
    pub p: OverlayPalette,
    pub sky: Color,
    pub dusk: Color,
    pub sun: Color,
    pub paint: Option<Color>,
    pub accent: Option<Color>,
    pub frame: u8,
    pub glow: Option<Color>,
    pub glass: Option<Color>,
    pub spokes: u8,
    pub kit: super::motors::Kit,
}
impl Style {
    pub fn wordmark(&self) -> Color {
        if self.p.accent.iter().copied().max().unwrap_or(0) < 120 {
            [78, 237, 196]
        } else {
            self.p.accent
        }
    }
    pub fn new(menu: &Menu<'_>) -> Self {
        let meta = |at| menu.intro.spans.iter().find(|s| s.column == at);
        let frame = meta(78)
            .and_then(|s| s.text.parse::<u8>().ok())
            .unwrap_or(4)
            .min(4);
        // Give each electric the same accent as its ride card. Never use the
        // chassis to decide this: two different bikes can share a chassis.
        use crate::emoto::Bike;
        let selected_label = menu.rows.iter().find(|row| super::selected(row)).map(first);
        let electric = if menu.page() == "Spawn" {
            match selected_label {
                Some("E-Moto" | "Surron / Light Bee X") => Some(Bike::Light),
                Some("Surron / Ultra Bee") => Some(Bike::Ultra),
                Some("E-Moto / Volta 72") => Some(Bike::Volta),
                Some("E-Moto / Ember MX") => Some(Bike::Ember),
                _ => None,
            }
        } else {
            None
        };
        let paint = electric.map(|bike| super::emoto::colors(bike).1).or_else(|| meta(76).and_then(|s| match s.tone {
            Tone::Rgb(color) => Some(color),
            _ => None,
        }));
        let accent = meta(79).and_then(|s| match s.tone {
            Tone::Rgb(color) => Some(color),
            _ => None,
        });
        // In the studio the list includes the pending part under the cursor.
        // The game remains authoritative for fit and lighting.
        let part = |name: &str| {
            menu.rows
                .iter()
                .find(|r| first(r) == name)
                .and_then(|r| r.spans.iter().find(|s| s.column == 34))
                .map_or("", |s| s.text.trim_matches(['<', '>', ' ']))
        };
        let glow = match part("Underglow") {
            "Hot Pink" => Some([255, 53, 181]),
            "Blue" => Some([52, 152, 255]),
            "Green" => Some([69, 255, 137]),
            "White" => Some([230, 241, 255]),
            _ => None,
        };
        let glass = match part("Window tint") {
            "Cyan" => Some([79, 232, 246]),
            "Purple" => Some([173, 108, 255]),
            "Light Smoke" => Some([140, 157, 180]),
            "Medium Smoke" => Some([88, 103, 129]),
            "Deep Smoke" => Some([64, 72, 92]),
            "Dark Smoke" => Some([35, 41, 66]),
            _ => None,
        };
        let spokes = match part("Rims") {
            "Classic Six" => 6,
            "Sport Five" => 5,
            "Split" | "Ten-spoke Donk" => 10,
            "Wire" => 18,
            _ => 7,
        };
        let theme = meta(77).map_or("", |s| s.text.trim()).to_ascii_lowercase();
        let mut p = *palette();
        let (sky, dusk, sun) = match theme.as_str() {
            "sunset" => {
                p = night([26, 15, 31], [255, 145, 128]);
                ([86, 36, 100], [255, 101, 123], [255, 235, 150])
            }
            "lagoon" => {
                p = night([6, 21, 32], [121, 229, 255]);
                ([31, 59, 117], [39, 185, 199], [255, 238, 162])
            }
            "midnight" => {
                p = night([15, 14, 36], [190, 164, 255]);
                ([39, 32, 94], [123, 93, 236], [244, 196, 255])
            }
            // Black, white and one strong yellow, for readers who need more
            // contrast than the neon looks give.
            "contrast" => {
                p = night([0, 0, 0], [255, 221, 0]);
                p.fg = [255, 255, 255];
                p.fg_muted = [232, 232, 232];
                p.fg_subtle = [200, 200, 200];
                p.border = [150, 150, 150];
                p.border_strong = [255, 255, 255];
                ([18, 18, 18], [0, 229, 255], [255, 255, 255])
            }
            "carbon" => {
                p = night([15, 17, 21], [255, 121, 78]);
                ([47, 55, 72], [247, 79, 58], [255, 222, 169])
            }
            "ocean drive" => {
                p = night([7, 27, 36], [255, 211, 145]);
                ([19, 106, 130], [251, 153, 129], [255, 238, 192])
            }
            _ => ([72, 40, 136], [255, 101, 150], [255, 221, 126]),
        };
        Self {
            p,
            kit: if let Some(bike) = electric {
                super::motors::Kit::Electric(bike)
            } else if menu.page() == "Vehicle" && selected_label == Some("Road rockets") {
                super::motors::Kit::RoadScooter { grip: part("Road rockets") == "On / Grip" }
            } else if (menu.page() == "Vehicle" && matches!(selected_label, Some("Arm jets" | "Rocket flight")))
                || (menu.page() == "Garage" && selected_label == Some("Rocket scooter")) {
                // Only a live thrust sample lights the exhaust. Opening the
                // confirmation prompt never gives a false ignition signal.
                super::motors::Kit::RocketScooter { firing: part("Rocket flight") == "On / Thrust" }
            } else if meta(96).is_some_and(|v| v.text == "Mobility scooter") {
                super::motors::Kit::Scooter {
                    nos: meta(107).is_some_and(|v| v.text == "Burst"),
                }
            } else {
                super::motors::Kit::from_label(meta(99).map_or("", |v| v.text.as_str()))
            },
            sky,
            dusk,
            sun,
            paint,
            accent,
            glow,
            glass,
            spokes,
            frame,
        }
    }
}

fn night(bg: Color, accent: Color) -> OverlayPalette {
    let mut p = OverlayPalette::COAST;
    p.bg = bg;
    p.accent = accent;
    p.bg_elevated = blend(bg, accent, 0.05);
    p.surface = blend(bg, accent, 0.11);
    p.surface_hover = blend(bg, accent, 0.18);
    p.border = blend(bg, accent, 0.21);
    p.border_strong = blend(bg, accent, 0.40);
    p.fg_muted = blend(p.fg, accent, 0.26);
    p
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Subject {
    Coupe,
    Classic,
    Utility,
    Moto,
    Cycle,
    Helicopter,
    Plane,
    Boat,
    Yacht,
    Kayak,
    Rescue,
    Armor,
    Bus,
    Tractor,
    Trailer,
    Rail,
    Animal,
    Local,
    Props,
    Star,
    Map,
    Sky,
    None,
}

impl Menu<'_> {
    pub(super) fn page(&self) -> &str {
        self.tabs
            .iter()
            .find(|s| s.tone == Tone::Value)
            .map_or("", |s| s.text.as_str())
    }
    pub(super) fn subject(&self, label: &str, value: &str) -> Subject {
        self.row_subject(label, value, true)
    }

    pub(super) fn row_subject(&self, label: &str, value: &str, active: bool) -> Subject {
        use Subject::*;
        let group = self
            .intro
            .spans
            .iter()
            .find(|s| active && s.column == 76)
            .map_or("", |s| s.text.as_str());
        let page = self.page();
        if page == "World" {
            return Sky;
        }
        if page == "Player" {
            return Local;
        }
        // Vehicle defaults to the sports car illustration until a scan.
        if page == "Vehicle" && label == "Bike CVT" {
            return Moto;
        }
        if (page == "Vehicle" && matches!(label, "Arm jets" | "Rocket flight" | "Road rockets"))
            || (page == "Garage" && label == "Rocket scooter") {
            return Cycle;
        }
        if !matches!(page, "Spawn" | "Garage" | "Vehicle") {
            return None;
        }
        let intro = first(self.intro);
        let is_vehicles = intro.eq_ignore_ascii_case("Spawn / vehicles");
        // Prefer a specific group supplied by the catalog to a generic
        // heading. Never use asset files or treat a name as a model path.
        for hint in [group, value, label, intro] {
            let hint = hint.to_ascii_lowercase();
            // Check the full category before generic substrings such as
            // "utility" or "moto" on the Motorbike Trailer row.
            match hint.as_str() {
                "helicopters" => return Helicopter,
                "planes" => return Plane,
                "boats & jet skis" => return Boat,
                "yachts & fishing" => return Yacht,
                "kayaks & floats" => return Kayak,
                "emergency & security" => return Rescue,
                "military" => return Armor,
                "buses" => return Bus,
                "industry & farming" => return Tractor,
                "cargo trailers" | "utility trailers" => return Trailer,
                "trains" => return Rail,
                _ => {}
            }
            let has = |terms: &[&str]| terms.iter().any(|t| hint.contains(t));
            if has(&[
                "wildlife",
                "predators",
                "animals",
                "alligators",
                "wild cats",
                "wild mammals",
                "snakes",
                "animal storm",
                "checkout crew",
                "night shift",
                "bird parade",
                "sunny side",
            ]) {
                return Animal;
            }
            if has(&["motorcycle", "moto", "bikes", "moped", "surron / "]) {
                return Moto;
            }
            if has(&["bicycle", "cycles", "bmx"]) {
                return Cycle;
            }
            if has(&["muscle", "classic", "vintage"]) {
                return Classic;
            }
            if has(&["suv", "pickups", "truck", "utility", "vans", "off-road"]) {
                return Utility;
            }
            if has(&[
                "supercar",
                "sports",
                "city cars",
                "vehicles",
                "sedans",
                "coupes",
                "compacts",
                "tuners",
            ]) {
                return Coupe;
            }
            if has(&["civilian", "at work", "locals & visitors"]) {
                return Local;
            }
            if has(&["props", "furniture", "beach gear", "luggage"]) {
                return Props;
            }
            if has(&["favorites"]) {
                return Star;
            }
            if has(&["placement", "distance"]) {
                return Map;
            }
        }
        if matches!(page, "Garage" | "Vehicle")
            || is_vehicles
            || label.starts_with("After spawning")
        {
            Coupe
        } else {
            None
        }
    }
}
