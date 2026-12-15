//! Keep the player in the scene while editing their Vice Life profile.
use super::{
    CENTER, Canvas, Color, Dock, LEFT, Menu, RIGHT, Row, Style, WRAP, art, blend, first, fitting,
    icons::{self, Icon}, selected, tone,
};

pub(super) const SIZE: (u32, u32) = (428, 646);
const GLYPHS: [Icon; 6] = [
    Icon::Paint, Icon::Person, Icon::Star, Icon::Bolt, Icon::Film, Icon::Check,
];

fn field(row: &Row, col: u16) -> &str {
    row.spans
        .iter()
        .find(|span| span.column == col)
        .map_or("", |s| s.text.as_str())
}

fn header(c: &mut Canvas, s: Style, title: &str) {
    let ink = [14, 13, 38];
    c.fill(0, 0, 428, 86, 0, blend(s.sky, ink, 0.15), s.dusk);
    c.glow(299, 11, 76, 76, 38, 27, s.sun, 0.4);
    for i in -38i32..29 {
        if i > 0 && i % 6 < 2 {
            continue;
        }
        let w = ((38 * 38 - i * i) as f32).sqrt().round() as i32;
        c.rect(
            338 - w,
            50 + i,
            2 * w,
            1,
            blend(s.sun, s.dusk, (i + 38) as f32 / 74.),
        );
    }
    for i in 0..20 {
        c.rect(
            215 + (i * 43) % 204,
            5 + (i * 17) % 29,
            1 + i % 2,
            1,
            [255, 248, 237],
        );
    }
    c.rect(0, 75, 428, 11, ink);
    for i in 0..4 {
        c.rect(316 + (i * 7) % 13, 75 + i * 3, 43 - i * 5, 1, s.dusk);
    }
    art::palm(c, 393, 25, -10, ink);
    art::palm(c, 274, 46, 8, ink);
    // Sweep a cool band behind the lettering as the horizon gets brighter.
    c.fill(0, 0, 213, 86, 0, blend(s.sky, ink, 0.6), ink);
    for x in 0..45 {
        let t = x as f32 / 45.;
        c.fill(
            213 + x,
            0,
            1,
            86,
            0,
            blend(s.sky, ink, 0.6 - t * 0.45),
            blend(ink, s.dusk, t),
        );
    }
    c.text(
        "VICE VISOR   /   LIFE",
        24,
        11,
        180,
        22,
        14,
        700,
        s.wordmark(),
        LEFT,
    );
    let size = (25..=33)
        .rev()
        .find(|&n| c.measure(title, n, 900) <= 224)
        .unwrap_or(25);
    c.text(title, 21, 28, 224, 47, size, 900, [255, 252, 242], LEFT);
    art::beam(c, 0, 86, 428, s.wordmark(), s.dusk);
}

pub(super) fn paragraph(c: &mut Canvas, text: &str, y: i32, h: i32, color: Color) {
    if text.is_empty() {
        return;
    }
    let size = (12..=17)
        .rev()
        .find(|&n| c.wrapped_height(text, 378, n) <= h)
        .unwrap_or(12);
    let height = c.wrapped_height(text, 378, size).min(h);
    c.text(
        text,
        25,
        y + (h - height) / 2,
        378,
        height,
        size,
        400,
        color,
        WRAP,
    );
}

pub(super) fn draw(menu: &Menu<'_>, c: &mut Canvas) {
    let s = Style::new(menu);
    let p = s.p;
    let accent = s.wordmark();
    c.fill(0, 0, 428, 646, 0, blend(p.bg, s.sky, 0.18), p.bg);
    header(c, s, first(menu.intro));
    let mut editing = false;
    for (i, row) in menu.rows.iter().enumerate() {
        let active = selected(row);
        let save = field(row, 60) == "save";
        let y = 101 + i as i32 * 47 + if save { 5 } else { 0 };
        let label = first(row);
        let value = field(row, 34);
        editing |= active && field(row, 60) == "accept";
        if active {
            art::lit(c, s, 14, y, 400, 42, 8);
            c.tile(15, y + 7, 4, 28, 2, s.dusk);
        } else if save {
            c.fill(14, y, 400, 42, 8, blend(p.bg, accent, 0.23), p.bg_elevated);
            c.ring(14, y, 400, 42, 8, accent, s.dusk);
        } else {
            c.tile(14, y, 400, 42, 8, p.bg_elevated);
        }
        let fg = if active { p.bg } else { p.fg };
        let key = if active { p.bg } else { accent };
        c.tile(26, y + 8, 27, 26, 6, p.bg);
        let icon = GLYPHS.get(i).copied().unwrap_or(Icon::Dial);
        icons::draw(c, icon, 39, y + 21, 1, if active { accent } else { p.fg_muted }, p.bg);
        c.text(label, 64, y, 142, 42, 17, 700, fg, LEFT);
        let size = (13..=17)
            .rev()
            .find(|&n| c.measure(value, n, 600) <= 192)
            .unwrap_or(13);
        c.text(value, 208, y, 192, 42, size, 600, key, RIGHT);
    }
    let lines = |offset, count| {
        menu.details
            .iter()
            .skip(offset)
            .take(count)
            .map(first)
            .filter(|v| !v.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    };
    let counter = field(menu.intro, 130);
    if !counter.is_empty() && menu.rows.first().is_some_and(selected) {
        // Show both neighbours, especially the one-step path back to Save look.
        let left = format!("<  {}", field(menu.intro, 131));
        let right = format!("{}  >", field(menu.intro, 132));
        c.tile(14, 392, 400, 30, 8, blend(p.bg_elevated, accent, 0.07));
        c.tile(174, 395, 80, 24, 6, p.bg);
        c.text(&left, 25, 392, 142, 30, 15, 600, p.fg, LEFT);
        c.text(counter, 174, 392, 80, 30, 14, 700, accent, CENTER);
        c.text(&right, 261, 392, 142, 30, 15, 600, p.fg, RIGHT);
        paragraph(c, &lines(0, 3), 426, 55, p.fg);
    } else {
        paragraph(c, &lines(0, 3), 392, 88, p.fg);
    }
    let status = lines(3, 2);
    if !status.is_empty() {
        let color = menu
            .details
            .iter()
            .skip(3)
            .take(2)
            .filter_map(|r| r.spans.first())
            .filter(|s| !s.text.is_empty())
            .last()
            .map_or(p.fg_muted, |s| tone(s.tone));
        c.tile(14, 485, 400, 67, 8, blend(p.bg, color, 0.09));
        paragraph(c, &status, 488, 61, color);
    }
    c.fill(0, 561, 428, 85, 0, p.bg_elevated, p.bg);
    c.rect(17, 561, 394, 1, p.border);
    fitting::controls(c, s, menu.prompts, Dock::Creator, editing);
    c.ring(1, 1, 426, 644, 0, accent, s.dusk);
}
