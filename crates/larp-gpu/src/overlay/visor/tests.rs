use super::*;

pub(super) fn example(page: &str, group: &str, theme: &str) -> Panel {
    let tabs = [
        "Spawn",
        "Garage",
        "Vehicle",
        "World",
        "Player",
        "Life",
        "Favorites",
        "Performance",
        "Labs",
        "Controls",
        "Drive",
        "Bench",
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
            ("Vehicles", "327 models", "open"),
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
fn life_creator_docks_on_the_right_and_shows_name_edit_controls() {
    let mut panel = example("Life", "", "Coast");
    let span = |column, text: &str| Span { column, text: text.to_owned(), tone: Tone::Dim };
    panel.rows[1].spans.push(span(127, "creator"));
    panel.rows[1].spans[0].text = "Create a life".into();
    let choices = [
        ("3D appearance", "Face, hair & wardrobe", "open"),
        ("Name", "Casey", "edit"),
        ("Trait", "Energizer", "change"),
        ("Career", "Foot courier", "change"),
        ("Portrait", "Optional", "open"),
        ("Begin life", "$1,450", "save"),
    ];
    for (i, (label, value, action)) in choices.into_iter().enumerate() {
        panel.rows[3 + i] = Row {
            band: if i == 0 { Band::Selected } else { Band::Plain },
            spans: vec![span(2, label), span(34, value), span(60, action)],
        };
    }
    panel.rows[9..17].fill(Row { band: Band::Plain, spans: vec![] });
    panel.rows[18].spans[0].text = "Choose a look for the character you control in the world.".into();
    panel.rows[19].spans[0].text = "You can also choose a name, a trait and a career here.".into();
    panel.rows[21].spans[0].text = "Your saved home and earnings stay with this resident.".into();
    let image = render(&panel, Look::menu(1)).unwrap();
    assert_eq!(dock_size(&panel), Some(creator::SIZE));
    assert_eq!((image.width, image.height), creator::SIZE);
    super::super::preview(&panel, true, "f10-life-creator");
    panel.rows[1].spans[0].text = "Edit resident".into();
    let returning = render(&panel, Look::menu(1)).unwrap();
    let header = 86 * image.width as usize;
    assert!(image.pixels[..header] != returning.pixels[..header]);
    assert!(image.pixels[header..] == returning.pixels[header..]);
    panel.rows[1].spans[0].text = "Create a life".into();
    panel.rows[1].spans.extend([
        span(130, "01 / 10"), span(131, "Save look"), span(132, "Face"),
    ]);
    panel.rows[3].spans[1].text = "< Clothes >".into();
    let picker = render(&panel, Look::menu(1)).unwrap().pixels;
    let strip = 392 * image.width as usize..422 * image.width as usize;
    assert!(picker[strip.clone()] != image.pixels[strip]);
    let tools = [
        "Clothes", "Face", "Body", "Hair", "Makeup",
        "Nails", "Accessories", "Surprise me", "Outfits", "Save look",
    ];
    let base = panel.rows[1].spans.len();
    panel.rows[1].spans.extend(tools.iter().enumerate().map(|(i, label)| {
        let mut option = span(133 + i as u16, label);
        if i == 0 {
            option.tone = Tone::Value;
        }
        option
    }));
    let indexed = render(&panel, Look::menu(1)).unwrap();
    assert_eq!((indexed.width, indexed.height), creator::SIZE);
    let region = |a: usize, b: usize| a * image.width as usize..b * image.width as usize;
    assert!(indexed.pixels[region(133, 193)] != picker[region(133, 193)]);
    super::super::preview(&panel, true, "f10-life-sections");
    // Ambiguous or incomplete snapshots must retain the old neighbour strip.
    panel.rows[1].spans[base + 9].tone = Tone::Value;
    assert!(render(&panel, Look::menu(1)).unwrap().pixels == picker);
    panel.rows[1].spans[base].tone = Tone::Dim;
    let save = render(&panel, Look::menu(1)).unwrap();
    for band in [region(133, 161), region(165, 193)] {
        assert!(save.pixels[band.clone()] != indexed.pixels[band]);
    }
    assert!(save.pixels[region(207, 560)] == indexed.pixels[region(207, 560)]);
    panel.rows.last_mut().unwrap().spans.push(span(110, "xbox"));
    let xbox = render(&panel, Look::menu(1)).unwrap();
    assert!(xbox.pixels[region(0, 560)] == save.pixels[region(0, 560)]);
    assert!(xbox.pixels[region(562, 644)] != save.pixels[region(562, 644)]);
    panel.rows.last_mut().unwrap().spans.pop();
    panel.rows[1].spans[base].tone = Tone::Value;
    let mut last = panel.rows[1].spans.pop().unwrap();
    assert!(render(&panel, Look::menu(1)).unwrap().pixels == picker);
    last.tone = Tone::Dim;
    panel.rows[1].spans.push(last);
    panel.rows[3].band = Band::Plain;
    panel.rows[4].band = Band::Selected;
    panel.rows[4].spans[1].text = "C[a]sey".into();
    panel.rows[4].spans[2].text = "accept".into();
    let editing = render(&panel, Look::menu(1)).unwrap().pixels;
    let footer = 562 * image.width as usize;
    assert!(image.pixels[footer..] != editing[footer..]);
    panel.rows.last_mut().unwrap().spans.push(span(110, "playstation"));
    let pad = render(&panel, Look::menu(1)).unwrap().pixels;
    assert!(pad[footer..] != editing[footer..]);
    assert!(pad[..footer] == editing[..footer]);
    panel.rows[3].band = Band::Selected;
    assert!(dock_size(&panel).is_none());
}

#[test]
fn mandy_player_uses_the_visible_outfit_number_even_in_filtered_lists() {
    use lookbook::Portrait;
    for n in 1..=9 {
        let number = format!("{n:02}");
        let value = format!("{number} outfit");
        assert_eq!(Portrait::player("Player", "Mandy's outfit", &value).unwrap().number, number);
    }
    for (label, value, number) in [
        ("Shuffle Mandy outfit", "< 09 Orange tie tee >", "09"),
        ("Beachwear", "< 08 Pink top + shorts >", "08"),
        ("Streetwear", "07 Grey cami + denim", "07"),
        ("Activewear", "< 06 Blue hoodie set >", "06"),
    ] {
        assert_eq!(Portrait::player("Player", label, value).unwrap().number, number);
    }
    for value in [
        "", "Not installed", "Random preset", "Outside beachwear", "0", "2 Bikini",
        "00 Missing", "10 Unknown", "002 Wrong", "< 09 >", "< 03 Incomplete", "🛵 01",
    ] {
        assert!(Portrait::player("Player", "Beachwear", value).is_none(), "{value}");
    }
    assert!(Portrait::player("Garage", "Streetwear", "01 Knotted tank").is_none());
    assert!(Portrait::player("Player", "Jason's clothes", "01 Knotted tank").is_none());
}

// Match the actual portrait, not just a changed row highlight or number.
fn assert_mandy_photo(panel: &Panel, image: &Picture, name: &str, x: usize, y: usize, w: usize) {
    let style = Style::new(&Menu::from_panel(panel).unwrap());
    let photo = lookbook::Portrait::read(name).unwrap();
    let canvas = Canvas::new(Look::menu(1), w as u32, (w * 8 / 5) as u32).unwrap();
    photo.draw(&canvas, style, 0, 0, w as i32);
    let expected = canvas.finish();
    for (row, pixels) in expected.pixels.chunks_exact(w).enumerate() {
        let at = (row + y) * image.width as usize + x;
        assert_eq!(&image.pixels[at..at + w], pixels, "{name}, row {row}");
    }
}

#[test]
fn mandy_player_previews_a_filtered_candidate_in_the_existing_inspector() {
    let mut panel = example("Player", "", "Coast");
    panel.rows[1].spans[0].text = "Player / offline story mode".into();
    panel.rows[1].spans[1].text = "5/9".into();
    for (i, (name, value, action)) in [
        ("Play Lucia as", "Mandy", "choose"),
        ("Mandy's outfit", "07 Grey cami + denim", "choose"),
        ("Mandy wears", "Own + game gear", "choose"),
        ("Shuffle Mandy outfit", "Random preset", "choose"),
        ("Beachwear", "< 05 Red wrap + shorts >", "confirm"),
        ("Streetwear", "07 Grey cami + denim", "choose"),
        ("Activewear", "Outside activewear", "choose"),
        ("Mandy store clothes", "304 quick / 1,551 more", "open"),
        ("Jason's clothes", "36 outfits / 96 items", "open"),
    ].into_iter().enumerate() {
        panel.rows[3 + i] = Row {
            band: if i == 4 { Band::Selected } else { Band::Plain },
            spans: vec![
                Span { column: 2, text: name.into(), tone: Tone::Text },
                Span { column: 34, text: value.into(), tone: Tone::Value },
                Span { column: 60, text: action.into(), tone: Tone::Now },
            ],
        };
    }
    panel.rows[18].spans[0].text = "Leopard bikini, red wrap or pink lace-up top. Left and Right preview the photos.".into();
    panel.rows[19].spans[0].text = "Confirm to wear the highlighted look.".into();
    panel.rows.last_mut().unwrap().spans[0].text = "Left/Right choose    Enter/A confirm    Esc/B cancel".into();
    assert!(dock_size(&panel).is_none());
    let image = render(&panel, Look::menu(1)).unwrap();
    assert_mandy_photo(&panel, &image, "05 Red wrap + shorts", 637, 160, 100);
    super::super::preview(&panel, true, "f10-player-mandy");
}

#[test]
fn life_fitting_room_clears_the_center_and_handles_pad_prompts() {
    let mut panel = example("Life", "", "Coast");
    let span = |column, text: &str| Span { column, text: text.to_owned(), tone: Tone::Dim };
    panel.rows[1].spans.push(span(127, "fitting"));
    assert!(dock_size(&panel).is_none(), "incomplete rows must stay in F10");
    for (i, name) in [
        "01 Knotted tank", "02 Leopard bikini", "03 Ribbed tank", "04 Clay tee",
        "05 Red wrap + shorts", "06 Blue hoodie", "07 Grey cami + denim",
        "08 Pink bikini top", "09 Orange tie tee",
    ].into_iter().enumerate() {
        let action = match i { 0 => "saved", 6 => "on", _ => "try" };
        panel.rows[3 + i] = Row {
            band: if i == 4 { Band::Selected } else { Band::Plain },
            spans: vec![span(2, name), span(34, ""), span(60, action)],
        };
    }
    panel.rows[18].spans[0].text.clear();
    panel.rows[21].spans[0].text = "Try a look on Mandy. Keep it for this resident or undo to go back.".into();
    panel.rows.last_mut().unwrap().spans.push(span(110, "keyboard"));
    assert_eq!(dock_size(&panel), Some((380, 594)));
    assert_eq!(super::super::scale(&panel, 380, 594), 1);
    assert_eq!(super::super::slider_column(&panel, (380, 594), [0.5; 2], true), None);
    let mut previous: Option<Vec<[u8; 3]>> = None;
    for name in ["keyboard", "xbox", "playstation"] {
        panel.rows.last_mut().unwrap().spans[1].text = name.into();
        let image = render(&panel, Look::menu(1)).unwrap();
        assert_eq!((image.width, image.height), fitting::SIZE);
        // Highlight is 05, while 07 is worn and 01 is saved.
        assert_mandy_photo(&panel, &image, "05 Red wrap + shorts", 232, 129, 130);
        if let Some(old) = previous {
            let footer = 510 * image.width as usize;
            assert_eq!(old[..footer], image.pixels[..footer]);
            assert_ne!(old[footer..], image.pixels[footer..]);
        }
        previous = Some(image.pixels);
        super::super::preview(&panel, true, &format!("f10-life-fitting-{name}"));
    }
    let image = render(&panel, Look::menu(2)).unwrap();
    assert_eq!((image.width, image.height), (760, 1188));
    panel.rows[0] = example("Player", "", "Coast").rows[0].clone();
    assert!(dock_size(&panel).is_none());
    assert_eq!(render(&panel, Look::menu(1)).unwrap().width, 952);
}

#[test]
fn life_home_tour_card_tracks_the_door_and_budget_without_covering_listings() {
    let mut panel = example("Life", "", "Coast");
    let span = |column, text: &str| Span { column, text: text.to_owned(), tone: Tone::Dim };
    panel.rows[1].spans.extend((111..=116).map(|i| span(i, "0")));
    panel.rows[1].spans[0].text = "Vice Life   /   Lucia   /   Day 1   /   $1450".into();
    panel.rows[1].spans[1].text = "1/5".into();
    for (row, label) in panel.rows[3..8].iter_mut().zip([
        "Sunset Courts", "Marina Lofts", "Palma House", "Move to a new home", "Cancel tour",
    ]) {
        row.spans = vec![span(2, label), span(34, ""), span(60, "tour")];
    }
    panel.rows[8..17].fill(Row { band: Band::Plain, spans: vec![] });
    let image = |p: &Panel| render(p, Look::menu(1)).unwrap().pixels;
    let plain = image(&panel);
    panel.rows[1].spans.extend([span(128, "marked"), span(129, "After purchase   $250")]);
    let marked = image(&panel);
    assert!(plain[..441 * 952] == marked[..441 * 952]);
    assert!(plain[537 * 952..] == marked[537 * 952..]);
    assert!(plain != marked);
    super::super::preview(&panel, true, "f10-life-keys");
    let set = |p: &mut Panel, n, t: &str| {
        p.rows[1].spans.iter_mut().find(|a| a.column == n).unwrap().text = t.into();
    };
    set(&mut panel, 129, "Moving is free");
    let moving = image(&panel);
    assert!(moving != marked);
    set(&mut panel, 128, "inside");
    assert!(image(&panel) != moving);
    let mut previous = moving;
    for stage in ["enter", "return", "reenter", "walked", "review", "owned", "retry", "leave"] {
        set(&mut panel, 128, stage);
        let next = image(&panel);
        assert_ne!(&previous[441 * 952..537 * 952], &next[441 * 952..537 * 952], "{stage}");
        assert!(plain[..441 * 952] == next[..441 * 952]);
        assert!(plain[537 * 952..] == next[537 * 952..]);
        previous = next;
    }
    set(&mut panel, 128, "unknown");
    assert!(image(&panel) == plain);
}

#[test]
fn life_postcards_show_the_selected_address_and_resident() {
    let mut panel = example("Life", "", "Coast");
    let span = |column, text: &str| Span { column, text: text.to_owned(), tone: Tone::Dim };
    let item = |label: &str, value: &str, action: &str, chosen: bool| Row {
        band: if chosen { Band::Selected } else { Band::Plain },
        spans: vec![span(2,label), span(34,value), span(60,action)],
    };
    panel.rows[1].spans[0].text = "Vice Life   /   Rae Vega   /   Day 3   /   $4350".into();
    panel.rows[1].spans.extend([
        span(111, "72"), span(112, "48"), span(113, "91"),
        span(114, "0"), span(115, "0"), span(116, "0"),
    ]);
    panel.rows[3..17].fill(Row {band: Band::Plain, spans: vec![]});
    panel.rows[18].spans[0].text = "Stand on foot at the real doorway you want. Buy this spot with Life cash. The address stays here. Locked interiors stay locked.".into();
    panel.rows[21].spans[0].text = "Lucia   /   Foot courier   /   8 shifts   /   Choose your first home".into();
    panel.rows.last_mut().unwrap().spans[0].text = "Up/Down move   Enter select   Esc back   Left/Right tabs   G Garage".into();
    let snapshot = |p: &Panel, x: usize, y: usize, w: usize, h: usize| {
        let image = render(p, Look::menu(1)).unwrap();
        image.pixels.chunks_exact(image.width as usize)
            .skip(y).take(h).flat_map(|r| r[x..x+w].iter().copied()).collect::<Vec<_>>()
    };
    let set = |p: &mut Panel, col, text: &str| {
        p.rows[1].spans.iter_mut().find(|s| s.column == col).unwrap().text = text.into();
    };
    let mut previous = Vec::new();
    for index in 0..3 {
        set(&mut panel, 114, &index.to_string());
        panel.rows[1].spans[1].text = format!("{}/3",index+1);
        for (n, (name, price)) in [("Sunset Courts",1200),("Marina Lofts",3600),("Palma House",7800)].into_iter().enumerate() {
            panel.rows[3+n] = item(name, &format!("${price} / buy here"), "review", n==index);
        }
        let facade = snapshot(&panel, 810, 194, 90, 70);
        assert_ne!(previous, facade);
        previous = facade;
        super::super::preview(&panel, true, &format!("f10-life-{}", index + 1));
    }
    for (col, value, x, y) in [(115, "1", 651, 232), (116, "1", 851, 160), (111, "0", 636, 334)] {
        let before = snapshot(&panel, x, y, 48, 21);
        set(&mut panel, col, value);
        assert_ne!(before, snapshot(&panel, x, y, 48, 21));
    }
    panel.rows[3] = item("Change clothes", "Live wardrobe", "open", true);
    panel.rows[4] = item("Edit resident", "Rae Vega", "edit", false);
    panel.rows[5] = item("Resident", "Lucia", "switch", false);
    panel.rows[1].spans[1].text = "1/3".into();
    panel.rows[18].spans[0].text = "Press Enter to open Clothes. Use Page Up/Down to reach Outfits, then save a new set or wear a saved one.".into();
    panel.rows[21].spans[0].text = "From gameplay   /   Press F5 for the full editor.".into();
    let rack = snapshot(&panel, 770, 155, 150, 140);
    set(&mut panel, 116, "0");
    assert_eq!(rack, snapshot(&panel, 770, 155, 150, 140), "no property badges in the wardrobe");
    set(&mut panel, 115, "3");
    assert_ne!(rack, snapshot(&panel, 770, 155, 150, 140), "hanger follows the resident palette");
    super::super::preview(&panel, true, "f10-life-wardrobe");
    let rack = snapshot(&panel, 770, 155, 150, 140);
    panel.rows[3] = item("Random outfit", "Clothes only", "roll", true);
    assert_eq!(rack, snapshot(&panel, 770, 155, 150, 140), "random outfit uses the wardrobe");
    panel.rows[3] = item("Change clothes", "Live wardrobe", "open", true);
    panel.rows[1].spans[0].text = "Vice Life / Character studio".into();
    panel.rows[1].spans[1].text = "5/14".into();
    panel.rows[1].spans.extend((117..=126).map(|n| span(n,"1")));
    panel.rows[18].spans[0].text = "Use Left and Right to see your choice in the mirror. Save character keeps your look in Vice Life.".into();
    panel.rows[21].spans[0].text = "Portrait preview   /   Save character to keep your changes".into();
    panel.rows.last_mut().unwrap().spans[0].text = "Up/Down move   Left/Right change   Enter select   Esc discard".into();
    panel.rows[3] = item("Name","Rae Vega","edit",false);
    panel.rows[15] = item("Shuffle look","Keep name and trait","roll",false);
    panel.rows[16] = item("Save character","Lucia","save",false);
    for (i, values) in [
        ["1","2","2","1","1","2","0","1","1"],
        ["2","4","4","2","3","3","2","2","0"],
        ["0","1","3","5","2","0","1","3","2"],
    ].into_iter().enumerate() {
        for (n, val) in values.into_iter().enumerate() {
            set(&mut panel, 118+n as u16, val);
        }
        for (row, (label, value)) in panel.rows[4..15].iter_mut().zip([
            ("Signature color", "Lagoon"),
            ("Build", ["Athletic","Broad","Slim"][i]),
            ("Skin tone", ["Honey","Umber","Sand"][i]),
            ("Hair", ["Waves","Curls","Ponytail"][i]),
            ("Hair color", ["Brown","Honey","Magenta"][i]),
            ("Top", ["Varsity","Blazer","Tank"][i]),
            ("Accessories", ["Earrings","Visor","None"][i]),
            ("Bottoms", ["Jeans","Dress pants","Shorts"][i]),
            ("Eyes", ["Green","Blue","Grey"][i]),
            ("Face", ["Freckles","Natural","Lipstick"][i]),
            ("Trait", "Energizer"),
        ]) {
            *row = item(label, &format!("< {value} >"), "choose", label=="Hair");
        }
        super::super::preview(&panel, true, &format!("f10-life-create-{}", i + 1));
    }
}

#[test]
fn illustrated_groups_use_the_catalog_category() {
    for (name, subject) in [
        ("Motorcycles", Subject::Moto),
        ("Bicycles & scooters", Subject::Cycle),
        ("Sports & supercars", Subject::Coupe),
        ("Sports classics", Subject::Classic),
        ("Quads & off-road", Subject::Utility),
        ("Helicopters", Subject::Helicopter),
        ("Planes", Subject::Plane),
        ("Boats & jet skis", Subject::Boat),
        ("Yachts & fishing", Subject::Yacht),
        ("Kayaks & floats", Subject::Kayak),
        ("Buses", Subject::Bus),
        ("Industry & farming", Subject::Tractor),
        ("Military", Subject::Armor),
        ("Emergency & security", Subject::Rescue),
        ("Utility trailers", Subject::Trailer),
        ("Cargo trailers", Subject::Trailer),
        ("Trains", Subject::Rail),
        ("Wild mammals", Subject::Animal),
        ("Swamp predators", Subject::Animal),
        ("Snakes", Subject::Animal),
        ("Wild cats", Subject::Animal),
    ] {
        let panel = example("Garage", name, "Coast");
        let menu = Menu::from_panel(&panel).unwrap();
        assert_eq!(menu.subject("Vehicle", ""), subject, "{name}");
    }
    let mut panel = example("Vehicle", "Sports & supercars", "Coast");
    panel.rows[1].spans.push(Span {
        column: 76, text: "Sports & supercars".into(), tone: Tone::Value,
    });
    let menu = Menu::from_panel(&panel).unwrap();
    assert_eq!(menu.subject("Bike CVT", "This ride only"), Subject::Moto);
    assert_eq!(menu.subject("Rocket flight", "Boomazoom only"), Subject::Cycle);
    assert_eq!(menu.subject("Acceleration", "7 options"), Subject::Coupe);
}

#[test]
fn menu_previews_cover_themes_paint_and_focus() {
    for (page, group, theme, name) in [
        ("Spawn", "Vehicles", "Coast", "f10-spawn"),
        ("Spawn", "Wildlife", "Midnight", "f10-wildlife"),
        ("Spawn", "Helicopters", "Sunset", "f10-rotor"),
        ("Spawn", "Planes", "Lagoon", "f10-flight"),
        ("Spawn", "Boats & jet skis", "Ocean Drive", "f10-marine"),
        ("Spawn", "Yachts & fishing", "Lagoon", "f10-marina"),
        ("Spawn", "Kayaks & floats", "Sunset", "f10-kayak"),
        ("Spawn", "Industry & farming", "Coast", "f10-farm"),
        ("Spawn", "Military", "Carbon", "f10-armor"),
        ("Spawn", "Emergency & security", "Contrast", "f10-rescue"),
        ("Spawn", "Cargo trailers", "Sunset", "f10-cargo"),
        ("Spawn", "Trains", "Midnight", "f10-rail"),
        ("Spawn", "Buses", "Ocean Drive", "f10-bus"),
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
        if page == "Spawn" && !matches!(group, "Wildlife" | "Vehicles") {
            panel.rows[1].spans[0].text = "Spawn / vehicles".into();
            panel.rows[1].spans.push(Span { column: 76, text: group.into(), tone: Tone::Dim });
            panel.rows[3].spans[0].text = group.into();
            panel.rows[3].spans[1].text = "Open list".into();
            panel.rows[4..11].fill(Row { band: Band::Plain, spans: vec![] });
        }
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
fn rocket_scooter_preview_only_fires_on_confirmed_thrust() {
    let mut panel = example("Vehicle", "Vehicles", "Midnight");
    panel.rows[1].spans[0].text = "Vehicle / Live studio".into();
    panel.rows[3].spans[0].text = "Rocket flight".into();
    panel.rows[3].spans[2].text = "choose".into();
    for value in ["Boomazoom only", "< On / Arm jets >", "On / Ready", "On / Glide", "On / Thrust"] {
        panel.rows[3].spans[1].text = value.into();
        let menu = Menu::from_panel(&panel).unwrap();
        assert!(Style::new(&menu).kit == motors::Kit::RocketScooter { firing: value == "On / Thrust" });
    }
    panel.rows[18].spans[0].text = "Use gas for lift and steer to turn. Release to glide, brake to descend.".into();
    assert!(render(&panel, Look::menu(1)).is_some());
    panel.rows[3].spans[0].text = "Road rockets".into();
    for value in ["Street / wheelspin", "Grip / traction", "On / Street", "On / Grip"] {
        panel.rows[3].spans[1].text = value.into();
        let menu = Menu::from_panel(&panel).unwrap();
        assert_eq!(menu.subject("Road rockets", value), Subject::Cycle);
        assert!(Style::new(&menu).kit == motors::Kit::RoadScooter { grip: value == "On / Grip" });
    }
    panel.rows[3].spans[0].text = "Nitrous".into();
    let menu = Menu::from_panel(&panel).unwrap();
    assert!(Style::new(&menu).kit == motors::Kit::Stock);
}

#[test]
fn boomazoom_shows_a_scooter_and_only_marks_the_burst_tune() {
    let mut panel = example("Garage", "Bicycles & scooters", "Coast");
    let selected = panel.rows.iter_mut().find(|r| selected(r)).unwrap();
    selected.spans[0].text = "Boomazoom scooter".into();
    let field = |column, text: &str| Span { column, text: text.into(), tone: Tone::Dim };
    let header = &mut panel.rows[1].spans;
    header.iter_mut().find(|s| s.column == 76).unwrap().tone = Tone::Rgb([134, 46, 204]);
    header.iter_mut().find(|s| s.column == 79).unwrap().tone = Tone::Rgb([191, 186, 23]);
    header.extend([
        field(80, "1x"), field(81, "Factory"), field(82, "On"), field(83, "midnight"),
        field(84, "Boomazoom scooter"), field(96, "Bike / scooter"), field(98, "Violet / Gold"),
        field(100, "Factory"), field(104, "1"), field(105, "1"), field(106, "4"), field(107, "1x"),
    ]);
    let lift = |p: &Panel| {
        let picture = render(p, Look::menu(1)).unwrap();
        picture.pixels.chunks_exact(picture.width as usize)
            .skip(189).take(150)
            .flat_map(|row| row[470..930].iter().copied())
            .collect::<Vec<_>>()
    };
    let set = |p: &mut Panel, column, text: &str| {
        p.rows[1].spans.iter_mut().find(|s| s.column == column).unwrap().text = text.into();
    };
    let bicycle = lift(&panel);
    set(&mut panel, 96, "Mobility scooter");
    let stock = lift(&panel);
    assert_ne!(bicycle, stock);
    for power in ["2x", "5x", "7x", "10x", "Smooth"] {
        set(&mut panel, 107, power);
        assert_eq!(stock, lift(&panel));
    }
    set(&mut panel, 107, "Burst");
    set(&mut panel, 80, "Burst");
    set(&mut panel, 98, "Drive + NOS  /  3s boost  /  6s recharge");
    assert_ne!(stock, lift(&panel));
    super::super::preview(&panel, true, "f10-aisle-5");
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
