//! Catalog facts and the exact configuration on the selected row. The
//! preview never loads a model or calls gameplay natives on the menu thread.
use super::*;

// Class and dates from Kerosene 9bdbe08 vehicles.txt (MIT, see docs/catalog.md).
// Keep the compact catalog names on the left. A year already printed in
// a model's name need not appear twice. Never infer a year from a model code.
fn profile(model: Model) -> String {
    let class = match model.code {
        "emerus" | "furia" | "tempesta" | "thrax" | "vitello" | "zorrusso" => "Supercar",
        "hermes" | "hustler" | "slamvan" => "Classic",
        "manchez" | "sanchez" | "enduro" => "Dirt bike",
        _ => match model.group {
            "Sports & supercars" => "Sports",
            "Sports classics" => "Sports classic",
            "Muscle & classics" => "Muscle",
            "Bicycles & scooters" => "Bike / scooter",
            "City cars" | "Luxury & coupes" => "Coupe / sedan",
            "Quads & off-road" => "Off-road",
            "Motorcycles" => "Motorcycle",
            "Trucks & utility" => "Utility",
            "Pickups" => "Pickup",
            "SUVs" => "SUV",
            "Vans" => "Van",
            group => group,
        },
    };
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
    spans.push(span(96, profile(build.model), Tone::Dim));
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
        assert_eq!(profile(stock("tempesta").model), "Supercar");
        for code in ["manchez", "sanchez"] {
            assert_eq!(profile(stock(code).model), "Dirt bike");
            assert_eq!(field(&metadata(stock(code), true), 97), "Supermoto");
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
