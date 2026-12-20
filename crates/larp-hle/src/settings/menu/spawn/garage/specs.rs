//! Catalog facts and the exact configuration on the selected row. The
//! preview never loads a model or calls gameplay natives on the menu thread.
use super::*;

// Class labels and dates draw on Kerosene 9bdbe08 (MIT, see docs/catalog.md).
// The three bars are our coarse class guide for speed, acceleration and
// handling. They stay fixed when editing a build. F9 reports actual speed.
pub(super) fn class_guide(model: Model) -> Option<(&'static str, [u8; 3])> {
    if model.kind != 1 || model.placement_only() {
        return None;
    }
    Some(match model.code {
        "emerus" | "furia" | "tempesta" | "thrax" | "vitello" | "zorrusso" => {
            ("Supercar", [5, 5, 4])
        }
        "hermes" | "hustler" | "slamvan" => ("Classic", [2, 2, 2]),
        "manchez" | "sanchez" | "enduro" => ("Dirt bike", [3, 4, 5]),
        "mobilityscooter" => ("Mobility scooter", [1, 1, 4]),
        "eboost" => ("Stand-up scooter", [1, 2, 5]),
        "wheelchair" => ("Wheelchair", [1, 1, 4]),
        "lazer" => ("Fighter jet", [5, 5, 4]),
        "seashark" => ("Jet ski", [3, 4, 5]),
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
            "Emergency & security" => ("Emergency", [2, 2, 2]),
            "Military" => ("Military", [2, 2, 1]),
            "Helicopters" => ("Helicopter", [4, 3, 4]),
            "Planes" => ("Plane", [5, 3, 2]),
            "Boats & jet skis" => ("Powerboat", [3, 3, 3]),
            "Yachts & fishing" => ("Boat", [2, 1, 2]),
            "Kayaks & floats" => ("Kayak", [1, 1, 4]),
            "Buses" => ("Bus", [1, 1, 1]),
            "Industry & farming" => ("Industrial", [1, 1, 1]),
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
pub(super) fn describe(spans: &mut Vec<Span>, build: Build, browser: &Browser, spawn: bool, power: &str) {
    let guide = class_guide(build.model);
    let label = guide.map_or(build.model.group, |(name, _)| name);
    spans.push(span(96, profile(build.model, label), Tone::Dim));
    if spawn && let Some(kit) = build.available_kit() {
        spans.push(span(97, kit, Tone::Dim));
    }
    let detail = if spawn && build.style == 0 {
        let [side, distance, seat] = browser.spot(build.model);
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
    } else if power == "72V" {
        "68 mph target  /  F9 for speed".into()
    } else if build.scooter_nos() {
        "Drive + NOS  /  3s boost  /  6s recharge".into()
    } else if build.style & NITROUS != 0 {
        format!("Nitrous kit  /  {}", build.finish())
    } else if build.street_tires() {
        format!("{}  /  Street tires (test)", build.finish())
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
        spans.push(span(107, power, Tone::Dim));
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
            build.specs()[0],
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
    fn fan_shortcut_wraps_past_saved_slots_and_separates_ride_from_park() {
        let mut s = menu(GARAGE);
        let scooter = stock("eboost");
        let old = [stock("mobilityscooter"), scooter];
        s.menu.spawn.garage.data.cars.extend(old);
        s.menu.spawn.placement = [2, 1, 0];
        act(&mut s, UP);
        assert_eq!(s.menu.cursor[GARAGE], SAVED + old.len() + 1);
        assert_eq!(selected(&s, "72V"), [1, 2, 5]);
        act(&mut s, CONFIRM);
        assert_eq!(s.menu.spawn.parking, Some([2, 1, 1]));
        act(&mut s, UP);
        act(&mut s, LEFT);
        act(&mut s, NEXT_PAGE);
        assert_eq!(s.menu.spawn.parking, Some([0, 2, 0]));
        assert_eq!(selected(&s, "1x"), [1, 2, 5]);
        act(&mut s, PREV_PAGE);
        assert_eq!(selected(&s, "72V"), [1, 2, 5]);
        act(&mut s, BACK);
        assert!(!s.menu.spawn.busy());
        assert_eq!(s.menu.spawn.parking, None);
        assert_eq!(s.menu.spawn.placement, [2, 1, 0]);
        act(&mut s, UP);
        assert_eq!(s.menu.cursor[GARAGE], SAVED + old.len());
        assert_eq!(selected(&s, "Burst"), [1, 1, 4]);
        act(&mut s, UP);
        assert_eq!(s.menu.cursor[GARAGE], SAVED + 1);
        assert_eq!(selected(&s, "1x"), [1, 2, 5]);
        act(&mut s, UP);
        assert_eq!(selected(&s, "1x"), [1, 1, 4]);
        assert_eq!(s.menu.spawn.garage.data.cars, old);
    }

    #[test]
    fn scooter_builds_open_in_the_studio_and_return_to_the_selected_preset() {
        let mut s = menu(GARAGE);
        act(&mut s, CONFIRM);
        for (at, preset) in CUSTOMS.iter().enumerate().rev().take_while(|(_, p)| p.1 == "mobilityscooter") {
            act(&mut s, UP);
            assert_eq!(s.menu.cursor[GARAGE], at);
            let bike = preset.build().unwrap();
            assert_eq!(s.menu.spawn.garage.preview(at), Some(bike));
            act(&mut s, CONFIRM);
            assert!(matches!(s.menu.spawn.garage.view, View::Studio(ride, None) if ride == bike));
            assert_eq!(selected(&s, bike.specs()[0]), [1, 1, 4]);
            act(&mut s, BACK);
            assert!(matches!(s.menu.spawn.garage.view, View::Customs));
            assert_eq!(s.menu.cursor[GARAGE], at);
        }
        assert!(s.menu.spawn.garage.data.cars.is_empty());
        assert_eq!(s.menu.spawn.parking, None);
    }

    #[test]
    fn rocket_shortcut_reuses_aisle_5_without_changing_saved_builds_or_seat_preferences() {
        let preset = AISLE_5.build().unwrap();
        for count in [0, MAX] {
            let mut s = menu(GARAGE);
            let old = vec![stock("mobilityscooter"); count];
            s.menu.spawn.garage.data.cars.clone_from(&old);
            s.menu.spawn.placement = [1, 2, 0];
            act(&mut s, UP);
            act(&mut s, UP);
            let at = s.menu.cursor[GARAGE];
            assert_eq!(at, SAVED + count);
            assert_eq!(s.menu.spawn.garage.preview(at), Some(preset));
            assert_eq!(selected(&s, "Burst"), [1, 1, 4]);
            act(&mut s, CONFIRM);
            assert!(matches!(s.menu.spawn.garage.edit, Some(Edit::RocketRide)));
            assert!(pad_keys(&s.menu.spawn).contains("LB/RB Ride/Park"));
            assert!(keys(&s.menu.spawn).contains("PgUp/PgDn Ride/Park"));
            assert_eq!(s.menu.spawn.parking, Some([1, 2, 1]));
            act(&mut s, NEXT_PAGE);
            act(&mut s, RIGHT);
            act(&mut s, DOWN);
            assert_eq!(s.menu.spawn.parking, Some([0, 1, 0]));
            assert_eq!(s.menu.spawn.flags(preset.model), 4);
            act(&mut s, PREV_PAGE);
            assert_eq!(s.menu.spawn.flags(preset.model), 4 | 16);
            act(&mut s, BACK);
            assert_eq!(s.menu.spawn.parking, None);
            assert_eq!(s.menu.spawn.placement, [1, 2, 0]);
            assert!(!s.menu.spawn.busy());
            assert_eq!(s.menu.spawn.garage.data.cars, old);
        }
    }

    #[test]
    fn each_driveable_spawn_has_a_guide_and_placement_only_models_have_no_tuning() {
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
                if m.placement_only() {
                    assert!(Build::checked(m.key, 0).is_none());
                    let mut spans = vec![];
                    decorate(&s, &mut spans);
                    assert!(!spans.iter().any(|v| matches!(v.column, 80..=82 | 104..=107)));
                } else {
                    assert_eq!(selected(&s, "1x"), class_guide(m).unwrap().1, "{}", m.code);
                }
            }
        }
        assert_eq!(seen.len(), 327);
        for &m in MODELS {
            assert_eq!(seen.contains(&m.key), m.kind == 1);
            assert_eq!(class_guide(m).is_some(), m.kind == 1 && !m.placement_only());
        }
    }

    #[test]
    fn movie_bikes_open_from_spawn_and_garage_and_keep_the_selected_bike() {
        let mut s = menu(SPAWN);
        let row = items(&s.menu.spawn, SPAWN)
            .iter()
            .position(|item| matches!(item.action, Action::MovieBikes))
            .unwrap();
        s.menu.cursor[SPAWN] = row;
        assert_eq!(selected(&s, "2x"), [3, 4, 5]);
        crate::settings::menu::spawn::act(&mut s, CONFIRM);
        assert_eq!(s.menu.page, GARAGE);
        assert!(matches!(s.menu.spawn.garage.view, View::MovieBikes));
        assert_eq!(
            s.menu.spawn.garage.preview(0).unwrap().model.code,
            "manchez"
        );
        act(&mut s, DOWN);
        act(&mut s, CONFIRM);
        let bike = s.menu.spawn.garage.preview(0).unwrap();
        assert_eq!(bike.model.code, "sanchez");
        assert!(bike.street_tires());
        act(&mut s, BACK);
        assert_eq!(s.menu.cursor[GARAGE], 1);
        act(&mut s, BACK);
        assert!(matches!(s.menu.spawn.garage.view, View::Home));
        assert_eq!(s.menu.cursor[GARAGE], 3);
        act(&mut s, CONFIRM);
        assert!(matches!(s.menu.spawn.garage.view, View::MovieBikes));
        assert_eq!(s.menu.cursor[GARAGE], 0);
        for model in MODELS
            .iter()
            .filter(|&&m| class_guide(m).is_some_and(|(class, _)| class == "Dirt bike"))
        {
            let preset = MOVIE_BIKES.iter().find(|p| p.1 == model.code).unwrap();
            assert!(preset.build().unwrap().street_tires());
        }
    }

    #[test]
    fn showcase_bays_and_studio_keep_class_separate_from_configured_power() {
        let mut s = menu(GARAGE);
        for (view, list) in [
            (View::Movies, FILMS),
            (View::MovieBikes, MOVIE_BIKES),
            (View::Customs, CUSTOMS),
        ] {
            s.menu.spawn.garage.view = view;
            for (at, preset) in list.iter().enumerate() {
                s.menu.cursor[GARAGE] = at;
                let car = preset.build().unwrap();
                let street = class_guide(car.model).unwrap().0 == "Dirt bike";
                let boost = match car.model.code {
                    "mobilityscooter" => car.specs()[0],
                    _ if street => "2x",
                    _ => "5x",
                };
                assert_eq!(selected(&s, boost), class_guide(car.model).unwrap().1);
                assert_eq!(
                    field(&metadata(car, false), 98).contains("Street tires (test)"),
                    street
                );
            }
        }
        s.menu.spawn.garage.view = View::Dream;
        for (i, car) in s.menu.spawn.garage.lineup().into_iter().enumerate() {
            s.menu.cursor[GARAGE] = i + 1;
            assert_eq!(selected(&s, "5x"), class_guide(car.model).unwrap().1);
        }
        s.menu.spawn.garage.edit = Some(Edit::Lineup(4));
        for (bay, boost) in [(1, "2x"), (2, "5x"), (3, "2x")] {
            s.menu.cursor[GARAGE] = bay;
            selected(&s, boost);
        }
        let ride = stock("sanchez");
        s.menu.spawn.garage.view = View::Studio(ride, None);
        for (choice, power) in ["1x", "1x", "2x", "5x", "Smooth", "Burst", "7x", "10x"].into_iter().enumerate() {
            s.menu.spawn.garage.edit = Some(Edit::Part(5, choice));
            assert_eq!(selected(&s, power), [3, 4, 5]);
        }
    }

    #[test]
    fn smooth_is_an_opt_in_fourth_choice_for_every_vehicle() {
        let live = items(&Browser::default(), RIDE);
        let row = live.iter().find(|r| r.name == "Acceleration").unwrap();
        let Action::Option(13, choices) = row.action else {
            panic!("expected live acceleration option")
        };
        assert_eq!(choices[3], "Smooth 2-1x");
        for model in MODELS.iter().filter(|m| m.kind == 1 && !m.placement_only()) {
            let mut draft = Build::checked(model.key, 0).unwrap();
            assert_eq!(draft.specs()[0], "1x");
            draft.set(5, 4);
            assert_eq!(draft.part(5), choices[3]);
            assert_eq!(draft.spawn_style(), 4 << 20);
            assert_eq!(Build::checked(model.key, draft.spawn_style()), Some(draft));
            assert_eq!(field(&metadata(draft, false), 107), "Smooth");
        }
    }

    #[test]
    fn nitrous_kit_survives_every_tune_and_never_overlaps_delete() {
        let mut count = 0;
        for model in MODELS.iter().filter(|m| m.kind == 1 && !m.placement_only()) {
            let mut car = Build::checked(model.key, 0).unwrap();
            if !car.supports_nitrous() {
                assert!(Build::checked(model.key, NITROUS).is_none());
                continue;
            }
            count += 1;
            let mut s = menu(GARAGE);
            enter(&mut s, View::Studio(car, Some(0)), car.nitrous_row());
            act(&mut s, CONFIRM);
            let View::Studio(changed, Some(0)) = s.menu.spawn.garage.view else { panic!() };
            assert_eq!(changed.style, NITROUS);
            assert_eq!(changed.remove_row(), changed.nitrous_row() + 1);
            car = changed;
            for power in 0..=7 {
                car.set(5, power);
                assert_eq!(car.spawn_style(), NITROUS | ((power as u32) << 20));
                assert_eq!(car.slot(5), power);
                assert_eq!(Build::checked(model.key, car.spawn_style()), Some(car));
                let saved = Collection { theme: 0, cars: vec![car] }.encode();
                assert_eq!(Collection::decode(&saved).unwrap().cars, [car]);
                assert!(field(&metadata(car, false), 98).contains("Nitrous kit"));
            }
        }
        assert_eq!(count, 29);
    }

    #[test]
    fn tire_and_rim_choices_are_exclusive_and_preview_cancels_cleanly() {
        let mut s = menu(GARAGE);
        let rims = 2 + ORDER.iter().position(|&i| i == 3).unwrap();
        for code in ["manchez", "sanchez", "enduro"] {
            let bike = stock(code);
            let preview = |s: &State| s.menu.spawn.garage.preview(s.menu.cursor[GARAGE]).unwrap();
            enter(&mut s, View::Studio(bike, Some(0)), TIRES);
            act(&mut s, CONFIRM);
            assert_eq!(preview(&s).style, STREET);
            s.menu.cursor[GARAGE] = rims;
            act(&mut s, CONFIRM);
            act(&mut s, RIGHT);
            assert_eq!(preview(&s).style, 1 << 12);
            act(&mut s, BACK);
            assert_eq!(preview(&s).style, STREET);
            for key in [CONFIRM, RIGHT, CONFIRM] {
                act(&mut s, key);
            }
            assert_eq!(preview(&s).style, 1 << 12);
            s.menu.cursor[GARAGE] = TIRES;
            act(&mut s, CONFIRM);
            assert_eq!(preview(&s).style, STREET);
            act(&mut s, CONFIRM);
            assert_eq!(preview(&s), bike);
            act(&mut s, DOWN);
            assert_eq!(s.menu.cursor[GARAGE], TIRES + 1);
            act(&mut s, CONFIRM);
            assert!(matches!(s.menu.spawn.garage.edit, Some(Edit::Delete)));
            act(&mut s, BACK);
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
        for code in ["manchez", "sanchez", "enduro"] {
            let bike = metadata(stock(code), true);
            let label = if code == "enduro" {
                "1972  /  Dirt bike"
            } else {
                "Dirt bike"
            };
            assert_eq!(field(&bike, 96), label);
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
