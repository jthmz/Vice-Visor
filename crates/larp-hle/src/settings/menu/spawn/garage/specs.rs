//! Catalog facts and the exact configuration on the selected row. The
//! preview never loads a model or calls gameplay natives on the menu thread.
use super::*;

// Class labels and dates draw on Kerosene 9bdbe08 (MIT, see docs/catalog.md).
// The three bars are our coarse class guide for speed, acceleration and
// handling. They stay fixed when editing a build. F9 reports actual speed.
fn class_guide(model: Model) -> Option<(&'static str, [u8; 3])> {
    if model.kind != 1 {
        return None;
    }
    Some(match model.code {
        "emerus" | "furia" | "tempesta" | "thrax" | "vitello" | "zorrusso" => {
            ("Supercar", [5, 5, 4])
        }
        "hermes" | "hustler" | "slamvan" => ("Classic", [2, 2, 2]),
        "manchez" | "sanchez" | "enduro" => ("Dirt bike", [3, 4, 5]),
        _ => match model.group {
            "Sports & supercars" => ("Sports", [4, 4, 5]),
            "Sports classics" => ("Sports classic", [4, 3, 3]),
            "Muscle & classics" => ("Muscle", [4, 4, 2]),
            "Bicycles & scooters" => ("Bike / scooter", [1, 2, 5]),
            "City cars" => ("Coupe / sedan", [3, 3, 3]),
            "Luxury & coupes" => ("Coupe / sedan", [3, 3, 4]),
            "Quads & off-road" => ("Off-road", [2, 3, 4]),
            "Motorcycles" => ("Motorcycle", [4, 5, 4]),
            "Trucks & utility" => ("Utility", [1, 1, 1]),
            "Pickups" => ("Pickup", [2, 2, 2]),
            "SUVs" => ("SUV", [3, 3, 2]),
            "Vans" => ("Van", [2, 2, 1]),
            _ => return None,
        },
    })
}

// Omit years already printed in model names. Never infer a year from a code.
fn profile(model: Model, class: &str) -> String {
    let year = match model.code {
        "hermes" => 1950,
        "buccaneer" | "chino" | "dominatorclassic" => 1965,
        "stallion" => 1968,
        "deviant" | "enduro" => 1972,
        "manana" | "phoenix" => 1977,
        "ruiner" => 1982,
        "bobcatxl" | "rebel" => 1984,
        "emperor" | "futo" => 1985,
        "rancher" => 1986,
        "cometretro" => 1988,
        "elegy" => 1990,
        "penumbraff" => 1997,
        "buffalo" => 2007,
        _ => return class.into(),
    };
    format!("{year}  /  {class}")
}

// Hidden columns follow the three showroom models (90..=95). The fallback
// text grid clips these just like the existing 80..=82 settings.
pub(super) fn describe(spans: &mut Vec<Span>, build: Build, browser: &Browser, spawn: bool) {
    let guide = class_guide(build.model);
    let label = guide.map_or(build.model.group, |(name, _)| name);
    spans.push(span(96, profile(build.model, label), Tone::Dim));
    if spawn && let Some(kit) = build.available_kit() {
        spans.push(span(97, kit, Tone::Dim));
    }
    let detail = if spawn && build.style == 0 {
        let [side, distance, seat] = browser.placement;
        let after = if seat == 1 { "Driver seat" } else { "On foot" };
        let bay = if build.displayable() {
            "  /  Dream Garage"
        } else {
            ""
        };
        if browser.confirm == Some(build.model) {
            format!("Factory build{bay}")
        } else {
            format!(
                "{} {}  /  {after}{bay}",
                DISTANCE[distance],
                SIDE[side].to_lowercase()
            )
        }
    } else {
        build.finish()
    };
    spans.push(span(98, detail, Tone::Dim));
    if let Some(kit) = build.kit() {
        spans.push(span(99, kit, Tone::Dim));
    }
    spans.push(span(100, build.part(2), Tone::Dim));
    // 101–103 belong to the three Dream Garage body kits. 107 is the
    // configured driver boost, separate from the stock class estimates.
    if let Some((_, ratings)) = guide {
        for (index, rating) in ratings.into_iter().enumerate() {
            spans.push(span(104 + index as u16, rating.to_string(), Tone::Dim));
        }
        spans.push(span(107, build.specs()[0], Tone::Dim));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stock(code: &str) -> Build {
        Build {
            model: *MODELS.iter().find(|m| m.code == code).unwrap(),
            style: 0,
        }
    }

    fn metadata(build: Build, spawn: bool) -> Vec<Span> {
        let mut spans = vec![];
        describe(
            &mut spans,
            build,
            &Browser {
                placement: [2, 2, 1],
                ..Default::default()
            },
            spawn,
        );
        spans
    }

    fn field(spans: &[Span], column: u16) -> &str {
        &spans.iter().find(|s| s.column == column).unwrap().text
    }

    fn menu(page: usize) -> State {
        State {
            path: Default::default(),
            file: crate::settings::file::File::parse(""),
            opts: vec![],
            menu: Menu {
                page,
                ..Default::default()
            },
            manager: None,
            live: false,
            applied: false,
        }
    }

    fn selected(s: &State, boost: &str) -> [u8; 3] {
        let mut spans = vec![];
        decorate(s, &mut spans);
        assert_eq!(field(&spans, 80), boost);
        assert_eq!(field(&spans, 107), boost);
        assert_eq!(
            spans
                .iter()
                .filter(|s| (104..=107).contains(&s.column))
                .count(),
            4
        );
        [104, 105, 106].map(|column| {
            let rating = field(&spans, column).parse::<u8>().unwrap();
            assert!((1..=5).contains(&rating));
            rating
        })
    }

    #[test]
    fn each_spawn_vehicle_has_a_class_guide() {
        let mut s = menu(SPAWN);
        s.menu.spawn.shelf = Shelf::Groups(1);
        let mut seen = std::collections::HashSet::new();
        for group in items(&s.menu.spawn, SPAWN) {
            let Action::Open(shelf) = group.action else {
                panic!("expected vehicle group")
            };
            s.menu.spawn.shelf = shelf;
            for (at, row) in items(&s.menu.spawn, SPAWN).into_iter().enumerate() {
                let Action::Model(m) = row.action else {
                    panic!("expected vehicle")
                };
                s.menu.cursor[SPAWN] = at;
                assert!(seen.insert(m.key));
                assert_eq!(selected(&s, "1x"), class_guide(m).unwrap().1, "{}", m.code);
            }
        }
        assert_eq!(seen.len(), 205);
        for &m in MODELS {
            assert_eq!(seen.contains(&m.key), m.kind == 1);
            assert_eq!(class_guide(m).is_some(), m.kind == 1);
        }
    }

    #[test]
    fn showcase_bays_and_studio_keep_class_separate_from_configured_power() {
        let mut s = menu(GARAGE);
        for (view, list) in [(View::Movies, FILMS), (View::Customs, CUSTOMS)] {
            s.menu.spawn.garage.view = view;
            for (at, preset) in list.iter().enumerate() {
                s.menu.cursor[GARAGE] = at;
                let car = preset.build().unwrap();
                assert_eq!(selected(&s, "5x"), class_guide(car.model).unwrap().1);
            }
        }
        s.menu.spawn.garage.view = View::Dream;
        for (i, car) in s.menu.spawn.garage.lineup().into_iter().enumerate() {
            s.menu.cursor[GARAGE] = i + 1;
            assert_eq!(selected(&s, "5x"), class_guide(car.model).unwrap().1);
        }
        let ride = stock("sanchez");
        s.menu.spawn.garage.view = View::Studio(ride, None);
        for (choice, power) in ["1x", "1x", "2x", "5x"].into_iter().enumerate() {
            s.menu.spawn.garage.edit = Some(Edit::Part(5, choice));
            assert_eq!(selected(&s, power), [3, 4, 5]);
        }
    }

    #[test]
    fn catalog_uses_known_years_and_actual_placement() {
        let elegy = metadata(stock("elegy"), true);
        assert_eq!(field(&elegy, 96), "1990  /  Sports");
        assert_eq!(
            field(&elegy, 98),
            "12 m right  /  Driver seat  /  Dream Garage"
        );
        let bmx = metadata(stock("bmx"), true);
        assert_eq!(field(&bmx, 98), "12 m right  /  Driver seat");
        assert_eq!(field(&metadata(stock("tempesta"), true), 96), "Supercar");
        for code in ["manchez", "sanchez"] {
            let bike = metadata(stock(code), true);
            assert_eq!(field(&bike, 96), "Dirt bike");
            assert_eq!(field(&bike, 97), "Supermoto");
        }
    }

    #[test]
    fn drafts_show_the_current_finish_and_glow() {
        let mut b = stock("sanchez");
        b.set(0, 3);
        b.set(7, 5);
        b.set(2, 1);
        let info = metadata(b, false);
        assert_eq!(field(&info, 98), "Yellow Bird / Dark Blue");
        assert_eq!(field(&info, 100), "Blue");
        assert_eq!(field(&metadata(stock("sanchez"), false), 98), "Factory");
    }
}
