use super::*;

fn example(page: &str, group: &str, theme: &str) -> Panel {
    let tabs = [
        "Spawn",
        "Garage",
        "Vehicle",
        "World",
        "Player",
        "Favorites",
        "Performance",
        "Labs",
        "Controls",
        "Drive",
        "Benchmark",
    ];
    let span = |column, text: &str, tone| Span {
        column,
        tone,
        text: text.to_owned(),
    };
    let line = |s: &str, tone| Row {
        band: Band::Plain,
        spans: vec![span(1, s, tone)],
    };
    let rule = || Row {
        band: Band::Rule,
        spans: vec![],
    };
    let nav = Row {
        band: Band::Navigation,
        spans: tabs
            .iter()
            .map(|&name| span(0, name, if name == page { Tone::Value } else { Tone::Dim }))
            .collect(),
    };
    let garage = page == "Garage";
    let mut intro = line(
        if garage {
            "Garage / saved vehicles"
        } else {
            "Spawn / offline story mode"
        },
        Tone::Dim,
    );
    intro.spans.push(span(66, "1/8", Tone::Dim));
    if garage {
        intro.spans.push(span(76, group, Tone::Rgb([255, 119, 71])));
        intro
            .spans
            .push(span(79, "Accent", Tone::Rgb([235, 245, 255])));
    }
    intro.spans.push(span(77, theme, Tone::Dim));
    let mut rows = vec![nav, intro, rule()];
    let list = if garage {
        [
            ("Banshee", "Sports & supercars", "review"),
            ("Carbon RS", "Motorcycles", "review"),
            ("Dominator Classic", "Muscle & classics", "review"),
            ("Rebel", "Pickups", "review"),
            ("BMX", "Bicycles & scooters", "review"),
            ("Hermes", "Muscle & classics", "review"),
            ("Enduro", "Motorcycles", "review"),
            ("Bison", "Pickups", "review"),
        ]
    } else {
        [
            ("Vehicles", "140 models", "open"),
            ("Civilian NPCs", "12 models", "open"),
            ("Props", "12 models", "open"),
            ("Wildlife", "10 models", "open"),
            ("Spawn favorites", "3 saved", "open"),
            ("Placement", "Ahead", "choose"),
            ("Distance", "5 m", "choose"),
            ("After spawning a vehicle", "Stay on foot", "choose"),
        ]
    };
    let at = list
        .iter()
        .position(|&(label, value, _)| group == value || group == label)
        .unwrap_or(0);
    rows[1].spans[1].text = format!("{}/{}", at + 1, list.len());
    for (i, (label, value, action)) in list.into_iter().enumerate() {
        rows.push(Row {
            band: if i == at { Band::Selected } else { Band::Plain },
            spans: vec![
                span(2, label, Tone::Text),
                span(34, value, Tone::Value),
                span(60, action, Tone::Now),
            ],
        });
    }
    rows.resize(
        17,
        Row {
            band: Band::Plain,
            spans: Vec::new(),
        },
    );
    rows.push(rule());
    let help = if garage {
        "Choose a saved vehicle. Press Enter to review placement before spawning."
    } else {
        "Choose a category, then a model. Confirm once more to spawn. Stand on foot in a clear, level area."
    };
    rows.extend([
        line(help, Tone::Text),
        line("", Tone::Text),
        line("", Tone::Text),
        line("Story mode / connected", Tone::Dim),
        line("", Tone::Later),
        rule(),
        line(
            "Enter/A select   F/Y pin   Esc/B back   G Garage   Q Recall   S/X Spawn   R RAM",
            Tone::Dim,
        ),
    ]);
    Panel { columns: 76, rows }
}

#[test]
fn illustrated_groups_use_the_catalog_category() {
    for (name, subject) in [
        ("Motorcycles", Subject::Moto),
        ("Bicycles & scooters", Subject::Cycle),
        ("Sports & supercars", Subject::Coupe),
        ("Sports classics", Subject::Classic),
        ("Quads & off-road", Subject::Utility),
        ("Wild mammals", Subject::Animal),
        ("Swamp predators", Subject::Animal),
        ("Snakes", Subject::Animal),
        ("Wild cats", Subject::Animal),
    ] {
        let panel = example("Garage", name, "Coast");
        let menu = Menu::from_panel(&panel).unwrap();
        assert_eq!(menu.subject("Vehicle", ""), subject, "{name}");
    }
}

#[test]
fn menu_previews_cover_themes_paint_and_focus() {
    for (page, group, theme, name) in [
        ("Spawn", "Vehicles", "Coast", "f10-spawn"),
        ("Spawn", "Wildlife", "Midnight", "f10-wildlife"),
        ("Garage", "Motorcycles", "Sunset", "f10-moto"),
        ("Garage", "Sports & supercars", "Lagoon", "f10-garage"),
        ("Garage", "Bicycles & scooters", "Midnight", "f10-cycle"),
        ("Garage", "Pickups", "Coast", "f10-pickup"),
        ("Garage", "Muscle & classics", "Coast", "f10-muscle"),
    ] {
        let mut panel = example(page, group, theme);
        let menu = Menu::from_panel(&panel).unwrap();
        let style = Style::new(&menu);
        assert_eq!(style.frame, 4);
        assert_eq!(style.paint.is_some(), page == "Garage");
        assert_eq!(style.accent.is_some(), page == "Garage");
        if theme != "Coast" {
            assert_ne!(style.p.bg, palette().bg);
        }
        super::super::preview(&panel, true, name);
        panel.rows[1].spans.push(Span {
            column: 78,
            text: "1".into(),
            tone: Tone::Dim,
        });
        assert_eq!(Style::new(&Menu::from_panel(&panel).unwrap()).frame, 1);
    }
}
#[test]
fn garage_focus_does_not_restyle_other_rows() {
    let panel = example("Garage", "Motorcycles", "Coast");
    let menu = Menu::from_panel(&panel).unwrap();
    assert_eq!(menu.row_subject("Carbon RS", "", true), Subject::Moto);
    assert_eq!(
        menu.row_subject("Banshee", "Sports & supercars", false),
        Subject::Coupe
    );
    assert_eq!(
        menu.row_subject("Pickup", "Pickups", false),
        Subject::Utility
    );
    assert_eq!(
        menu.row_subject("BMX", "Bicycles & scooters", false),
        Subject::Cycle
    );
}
#[test]
fn studio_edits_tint_glow_and_rims_in_the_preview() {
    let mut panel = example("Garage", "Sports & supercars", "Coast");
    for (i, (label, value)) in [
        ("Underglow", "< Hot Pink >"),
        ("Window tint", "Cyan"),
        ("Rims", "Sport Five"),
    ]
    .iter()
    .enumerate()
    {
        panel.rows[i + 4].spans[0].text = label.to_string();
        panel.rows[i + 4].spans[1].text = value.to_string();
    }
    let style = Style::new(&Menu::from_panel(&panel).unwrap());
    assert_eq!(style.glow, Some([255, 53, 181]));
    assert_eq!(style.glass, Some([79, 232, 246]));
    assert_eq!(style.spokes, 5);
    super::super::preview(&panel, true, "f10-studio");
}
