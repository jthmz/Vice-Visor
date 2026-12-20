//! An opaque card on the right leaves the actual story character visible.
//! Like the rest of F10, redraw only on changes to the panel snapshot.
use super::{
    CENTER, Canvas, Color, Dock, LEFT, Menu, Prompts, Style, WRAP, art, blend, first,
    lookbook::Portrait, mascot, selected, tone,
};

pub(super) const SIZE: (u32, u32) = (380, 594);

// The nine numbered Mandy Love slots keep the gallery's order.
const SWATCHES: [Color; 9] = [
    [161, 229, 206],
    [251, 197, 114],
    [255, 224, 186],
    [224, 159, 136],
    [255, 120, 125],
    [122, 179, 255],
    [194, 199, 216],
    [255, 146, 203],
    [255, 165, 102],
];

pub(super) fn draw(menu: &Menu<'_>, c: &mut Canvas) {
    let s = Style::new(menu);
    let p = s.p;
    let ink = [13, 13, 38];
    let accent = s.wordmark();
    c.fill(0, 0, 380, 594, 0, p.bg_elevated, p.bg);
    c.fill(0, 0, 380, 83, 0, blend(s.sky, ink, 0.52), ink);
    // Sunset over the fitting room mirror.
    c.glow(298, 17, 58, 58, 29, 26, s.dusk, 0.39);
    for i in -29i32..22 {
        if i > 0 && i % 6 < 2 {
            continue;
        }
        let r = ((29 * 29 - i * i) as f32).sqrt().round() as i32;
        c.rect(
            327 - r,
            46 + i,
            r * 2,
            1,
            blend(s.sun, s.dusk, (i + 29) as f32 / 51.),
        );
    }
    for (i, h) in [8, 16, 25, 18, 10, 13, 6, 4, 12, 17, 23, 27]
        .into_iter()
        .enumerate()
    {
        let x = 270 + i as i32 * 9;
        c.rect(x, 82 - h, 9, h, ink);
        if h > 12 {
            c.rect(x + 2, 85 - h, 2, 2, s.sun);
            c.rect(x + 5, 89 - h, 2, 2, s.dusk);
        }
    }
    mascot::draw(c, 11, 9, 2, 1);
    c.text(
        "VICE LIFE   /   MANDY",
        83,
        12,
        194,
        22,
        14,
        700,
        accent,
        LEFT,
    );
    c.text(
        "3D fitting room",
        82,
        31,
        210,
        39,
        25,
        900,
        [250, 247, 255],
        LEFT,
    );
    art::beam(c, 0, 82, 380, accent, s.dusk);

    // The cursor drives the photo. The actually worn and saved looks are
    // separate and can both differ from the one being browsed.
    let mut preview = None;
    let mut worn = None;
    let mut saved = None;
    for (i, (row, swatch)) in menu.rows.iter().zip(SWATCHES).enumerate() {
        let y = 96 + i as i32 * 38;
        let focus = selected(row);
        let action = row
            .spans
            .iter()
            .find(|v| v.column == 60)
            .map(|v| v.text.as_str());
        let value = first(row);
        let (number, title) = value.split_once(' ').unwrap_or(("", value));
        if focus {
            preview = Portrait::read(value);
            art::lit(c, s, 12, y, 205, 34, 7);
            c.tile(13, y + 6, 4, 22, 2, s.dusk);
        } else if i % 2 == 0 {
            c.tile(12, y, 205, 34, 7, p.surface);
        }
        c.tile(21, y + 5, 28, 24, 5, ink);
        c.tile(22, y + 6, 26, 22, 4, swatch);
        c.text(number, 22, y + 5, 26, 23, 14, 700, ink, CENTER);
        let fg = if focus { p.bg } else { p.fg };
        let size = (14..=17)
            .rev()
            .find(|&n| c.measure(title, n, 600) <= 155)
            .unwrap_or(14);
        c.text(title, 56, y, 155, 34, size, 600, fg, LEFT);
        match action {
            Some("on") => worn = Some(number),
            Some("saved") => saved = Some(number),
            _ => {}
        }
    }

    art::card(c, s, 225, 96, 144, 338, 8, p.surface);
    if let Some(photo) = preview {
        let caption = format!("PREVIEW   /   {}", photo.number);
        c.text(&caption, 227, 99, 140, 26, 14, 700, accent, CENTER);
        photo.draw(c, s, 232, 129, 130);
    } else {
        c.text("No preview", 227, 129, 140, 208, 14, 600, p.fg_muted, CENTER);
    }
    // A saved look equal to the active one generates only an ON marker.
    // Never infer the absence of a saved look from that single marker.
    for (tag, id, x, color) in [
        ("ON", worn, if saved.is_some() { 231 } else { 266 }, accent),
        ("SAVED", saved, 301, p.warn),
    ] {
        if let Some(id) = id {
            c.tile(x, 352, 62, 70, 6, ink);
            c.text(tag, x, 357, 62, 20, 13, 700, color, CENTER);
            c.text(id, x, 376, 62, 38, 26, 700, [250, 247, 255], CENTER);
        }
    }

    let mut status = String::new();
    let mut color = p.fg_muted;
    for row in menu.details.iter().skip(3).take(2) {
        if !first(row).is_empty() {
            if !status.is_empty() {
                status.push_str("   /   ");
            }
            status.push_str(first(row));
            color = tone(row.spans[0].tone);
        }
    }
    if status.is_empty() {
        status.push_str("Try a look, then keep it or undo your changes.");
    }
    let size = (13..=16)
        .rev()
        .find(|&n| c.wrapped_height(&status, 335, n) <= 60)
        .unwrap_or(13);
    let height = c.wrapped_height(&status, 335, size).min(60);
    c.rect(17, 442, 346, 1, p.border);
    c.text(
        &status,
        22,
        475 - height / 2,
        335,
        height,
        size,
        400,
        color,
        WRAP,
    );
    c.fill(0, 509, 380, 85, 0, p.bg_elevated, p.bg);
    c.rect(17, 509, 346, 1, p.border);
    controls(c, s, menu.prompts, Dock::Fitting, false);
    c.ring(1, 1, 378, 592, 0, accent, s.dusk);
}

pub(super) fn controls(c: &mut Canvas, s: Style, prompts: Prompts, dock: Dock, editing: bool) {
    let labels = match (dock, editing) {
        (Dock::Fitting, _) => ["Browse", "Keep", "Try on", "Undo"],
        (Dock::Creator, true) => ["Letter", "Cursor", "Accept", "Cancel"],
        (Dock::Creator, false) => ["Move", "Change", "Select", "Back"],
        (Dock::Bike, false) => ["Move", "Adjust", "Select", "Back"],
        (Dock::Bike, true) => ["", "", "Confirm", "Cancel"],
    };
    labeled_controls(c, s, prompts, dock, labels);
}

pub(super) fn labeled_controls(
    c: &mut Canvas,
    s: Style,
    prompts: Prompts,
    dock: Dock,
    [browse_key, horizontal_key, select_key, exit_key]: [&str; 4],
) {
    let (w, h) = dock.size();
    let x = (w as i32 - SIZE.0 as i32) / 2;
    let y0 = h as i32 - 76;
    let creator = dock != Dock::Fitting;
    let p = s.p;
    let keyboard = prompts == Prompts::Keyboard;
    for (y, browse, key, label) in [
        (y0, true, "Up / Down", browse_key),
        (
            y0 + 37,
            false,
            if creator { "Left / Right" } else { "Right" },
            horizontal_key,
        ),
    ] {
        if label.is_empty() { continue; }
        if keyboard {
            art::cap(c, s, x + 20, y, 84, 27, p.surface_hover);
            c.text(key, x + 20, y, 84, 27, 14, 700, p.fg, CENTER);
        } else {
            // Highlight the direction on a D-pad, separate from the face buttons.
            c.tile(x + 25, y + 9, 30, 12, 2, p.border_strong);
            c.tile(x + 34, y, 12, 30, 2, p.border_strong);
            if browse {
                c.poly([(x + 40, y + 2), (x + 36, y + 8), (x + 44, y + 8)], p.fg);
                c.poly([(x + 40, y + 28), (x + 36, y + 22), (x + 44, y + 22)], p.fg);
            } else {
                if creator {
                    c.poly([(x + 27, y + 15), (x + 33, y + 11), (x + 33, y + 19)], p.fg);
                }
                c.poly([(x + 53, y + 15), (x + 47, y + 11), (x + 47, y + 19)], p.fg);
            }
        }
        c.text(
            label,
            x + if keyboard { 114 } else { 68 },
            y,
            80,
            30,
            16,
            600,
            p.fg,
            LEFT,
        );
    }
    let x = if browse_key.is_empty() && horizontal_key.is_empty() { x - 105 } else { x };
    for (y, kb, pad, label) in [
        (y0, "Enter", "A", select_key),
        (y0 + 37, "Esc", "B", exit_key),
    ] {
        if let Some(color) = prompts.face(pad) {
            prompts.badge(c, pad, color, x + 214, y);
        } else {
            art::cap(c, s, x + 210, y, 63, 27, p.surface_hover);
            c.text(kb, x + 210, y, 63, 27, 14, 700, p.fg, CENTER);
        }
        c.text(
            label,
            x + if keyboard { 283 } else { 257 },
            y,
            80,
            30,
            16,
            600,
            p.fg,
            LEFT,
        );
    }
}
