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
            ("Vehicles", "205 models", "open"),
            ("Civilian NPCs", "36 models", "open"),
            ("Props", "12 models", "open"),
            ("Wildlife", "32 models", "open"),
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
        ("Garage", "Sports classics", "Carbon", "f10-carbon"),
        ("Garage", "Sports & supercars", "Ocean Drive", "f10-ocean-drive"),
        ("Garage", "Sports & supercars", "Contrast", "f10-contrast"),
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

#[test]
fn garage_stage_draws_packed_finish_finite_animation_and_three_bays() {
    let mut panel = example("Garage", "Sports & supercars", "Coast");
    let meta = |column, text: &str, tone| Span { column, text: text.to_owned(), tone };
    panel.rows[1].spans.extend([
        meta(78, "4", Tone::Dim),
        meta(80, "5x", Tone::Dim),
        meta(81, "Race Sport", Tone::Dim),
        meta(82, "On", Tone::Dim),
        meta(83, "midnight", Tone::Dim),
        meta(84, "Banshee", Tone::Dim),
        meta(85, &0x62307121u32.to_string(), Tone::Dim),
        meta(96, "Sports", Tone::Dim),
        meta(98, "Coral / Pearl", Tone::Dim),
        meta(100, "Blue", Tone::Dim),
        meta(104, "4", Tone::Dim),
        meta(105, "4", Tone::Dim),
        meta(106, "5", Tone::Dim),
        meta(107, "5x", Tone::Dim),
    ]);
    let image = |p: &Panel| render(p, Look::menu(1)).unwrap();
    let studio = image(&panel);
    assert_eq!((studio.width, studio.height), (952, 637));
    super::super::preview(&panel, true, "f10-customs");
    let set = |panel: &mut Panel, col, value: &str| {
        panel.rows[1].spans.iter_mut().find(|s| s.column == col).unwrap().text = value.into();
    };
    set(&mut panel, 78, "244");
    assert_eq!(studio.pixels, image(&panel).pixels);
    set(&mut panel, 78, "1");
    assert_ne!(studio.pixels, image(&panel).pixels);
    set(&mut panel, 78, "4");
    set(&mut panel, 85, "0");
    assert_ne!(studio.pixels, image(&panel).pixels);
    set(&mut panel, 83, "dream");
    panel.rows[10].spans.clear();
    panel.rows[1].spans.extend([
        meta(86, "0", Tone::Dim),
        meta(87, "1", Tone::Dim),
        meta(90, "Banshee", Tone::Rgb([255,100,143])),
        meta(91, "Dominator Classic", Tone::Rgb([133,193,255])),
        meta(92, "Carbon RS", Tone::Rgb([104,247,196])),
        meta(93, "Sports & supercars", Tone::Rgb([229,245,255])),
        meta(94, "Muscle & classics", Tone::Dim),
        meta(95, "Motorcycles", Tone::Dim),
    ]);
    let dream = image(&panel);
    super::super::preview(&panel, true, "f10-dream");
    set(&mut panel, 87, "0");
    assert_ne!(dream.pixels, image(&panel).pixels);
    set(&mut panel, 86, "2");
    set(&mut panel, 92, "");
    assert_ne!(dream.pixels, image(&panel).pixels);
}

#[test]
fn animal_storm_uses_the_checkout_scene() {
    let mut panel = example("Spawn", "Wildlife", "Midnight");
    panel.rows[1].spans[0].text = "Wildlife / Animal Storm".into();
    let menu = Menu::from_panel(&panel).unwrap();
    for name in ["Checkout crew", "Bird parade", "Night shift", "Sunny side"] {
        assert_eq!(menu.row_subject("", name, true), Subject::Animal);
    }
    super::super::preview(&panel, true, "f10-storm");
}

#[test]
fn vehicle_class_guide_and_driver_power_render_independently() {
    let mut panel = example("Spawn", "Vehicles", "Midnight");
    let rides = example("Garage", "Sports & supercars", "Midnight");
    panel.rows[3..11].clone_from_slice(&rides.rows[3..11]);
    panel.rows[1].spans[0].text = "Spawn / favorites".into();
    panel.rows[18].spans[0].text = "Press Enter to review placement. F toggles a favorite.".into();
    let add = |column, text: &str| Span { column, text: text.into(), tone: Tone::Dim };
    panel.rows[1].spans.extend([
        add(76, "Sports & supercars"), add(80, "1x"), add(81, "Factory"), add(82, "Auto"),
        add(96, "Sports"), add(98, "5 m ahead  /  On foot  /  Dream Garage"),
    ]);
    let image = |p: &Panel| render(p, Look::menu(1)).unwrap();
    let original = image(&panel);
    panel.rows[1].spans.extend([
        add(104, "4"), add(105, "4"), add(106, "5"), add(107, "1x"),
    ]);
    let stock = image(&panel);
    super::super::preview(&panel, true, "f10-vehicle-ratings");
    let crop = |img: &Picture, y, h| {
        img.pixels.chunks_exact(img.width as usize)
            .skip(y).take(h)
            .flat_map(|line| line[636..918].iter().copied())
            .collect::<Vec<_>>()
    };
    let change = |p: &mut Panel, col, text: &str| {
        p.rows[1].spans.iter_mut().find(|s| s.column == col).unwrap().text = text.into();
    };
    change(&mut panel, 107, "5x");
    let boost = image(&panel);
    assert_eq!(crop(&stock, 446, 31), crop(&boost, 446, 31));
    assert_ne!(crop(&stock, 482, 45), crop(&boost, 482, 45));
    for col in 104..=106 {
        change(&mut panel, col, "1");
        let low = image(&panel);
        assert_ne!(crop(&boost, 464, 9), crop(&low, 464, 9));
        assert_eq!(crop(&boost, 482, 45), crop(&low, 482, 45));
        change(&mut panel, col, if col == 106 { "5" } else { "4" });
    }
    change(&mut panel, 104, "6");
    assert_eq!(original.pixels, image(&panel).pixels);
}

#[test]
fn supermoto_and_stripes_change_the_illustration_as_well_as_the_title() {
    for (group, code, class, kit) in [
        ("Motorcycles", "Manchez", "Dirt bike", "Supermoto"),
        ("Sports & supercars", "Elegy", "1990  /  Sports", "Twin stripe"),
    ] {
        let mut panel = example("Garage", group, "Coast");
        let selected = panel.rows.iter_mut().find(|r| selected(r)).unwrap();
        selected.spans[0].text = code.into();
        panel.rows[1].spans[0].text = "Garage / saved vehicles".into();
        let field = |column, text: &str| Span { column, text: text.into(), tone: Tone::Dim };
        panel.rows[1].spans.extend([
            field(80, "5x"), field(81, "Factory"), field(82, "On"),
            field(83, "midnight"), field(84, code), field(96, class),
            field(98, "Mahogany / Harbor Grey"), field(100, "Factory"),
            field(104, if code == "Manchez" { "3" } else { "4" }),
            field(105, "4"), field(106, "5"), field(107, "5x"),
        ]);
        // Compare the lift only, excluding text and controls.
        let lift = |p: &Panel| {
            let image = render(p, Look::menu(1)).unwrap();
            image.pixels.chunks_exact(image.width as usize)
                .skip(189).take(150)
                .flat_map(|row| row[470..930].iter().copied())
                .collect::<Vec<_>>()
        };
        let stock = lift(&panel);
        panel.rows[1].spans.push(field(99, kit));
        assert_ne!(stock, lift(&panel));
        super::super::preview(&panel, true, &format!("f10-{code}"));
    }
}

#[test]
fn controller_prompts_follow_the_active_pad_and_preserve_the_keyboard_layout() {
    let mut panel = example("Spawn", "Vehicles", "Coast");
    // A vehicle in Spawn favorites exposes all four face buttons and both triggers.
    let rides = example("Garage", "Sports & supercars", "Coast");
    panel.rows[3..11].clone_from_slice(&rides.rows[3..11]);
    panel.rows[1].spans[0].text = "Spawn / favorites".into();
    panel.rows[18].spans[0].text = "Review placement or open the Garage studio to customize this vehicle.".into();
    let legends = "A Review   B Back   Y Pin   RT Studio   LT Garage   LB/RB Tabs   X Spawn";
    let frame = |p: &Panel| render(p, Look::menu(1)).unwrap().pixels;
    let keys = frame(&panel);
    let footer = panel.rows.last_mut().unwrap();
    assert_eq!(Prompts::from_row(footer), Prompts::Keyboard);
    footer.spans.push(Span { column: 110, text: "unknown".into(), tone: Tone::Dim });
    assert_eq!(keys, frame(&panel));
    let mut render_pad = |name: &str, expected| {
        let footer = panel.rows.last_mut().unwrap();
        footer.spans[0].text = legends.into();
        footer.spans[1].text = name.into();
        assert_eq!(Menu::from_panel(&panel).unwrap().prompts, expected);
        super::super::preview(&panel, true, &format!("f10-{name}"));
        frame(&panel)
    };
    let xbox = render_pad("xbox", Prompts::Xbox);
    let ps = render_pad("playstation", Prompts::PlayStation);
    let header = 86 * 952;
    let footer = keys.len() - 54 * 952;
    assert_ne!(xbox[..header], keys[..header]);
    assert_ne!(xbox[..header], ps[..header]);
    assert_ne!(xbox[footer..], ps[footer..]);
    assert_eq!(xbox[header..footer], ps[header..footer]);
    assert_eq!(Prompts::PlayStation.name("LB/RB"), "L1/R1");
    assert_eq!(Prompts::PlayStation.name("RS"), "R3");
    assert_eq!(Prompts::Xbox.name("LT"), "LT");
    for button in ["A", "B", "X", "Y"] {
        assert!(Prompts::PlayStation.face(button).is_some());
        assert!(Prompts::Xbox.face(button).is_some());
        assert!(Prompts::Keyboard.face(button).is_none());
    }
}
