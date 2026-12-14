//! F10 garage stage. All placement is in logical pixels, with no external
//! textures or game reads. A missing scene marker keeps the classic layout.
use super::{
    CENTER, Canvas, Color, LEFT, Menu, RIGHT, Row, Span, Style, Subject, Tone, WRAP, blend, first,
    icons, motors, selected,
};

const INK: Color = [7, 10, 27];
const ICE: Color = [239, 250, 255];
const PINK: Color = [255, 70, 164];

// Controller metadata is carried in the existing hidden span columns. A
// draft is an illustration. The physical bay mask is separate and optional.
struct Meta<'a>(&'a [Span]);

impl<'a> Meta<'a> {
    fn span(&self, at: u16) -> Option<&'a Span> {
        self.0.iter().find(|s| s.column == at)
    }

    fn text(&self, at: u16) -> &'a str {
        self.span(at).map_or("", |s| s.text.as_str())
    }

    fn color(&self, at: u16) -> Option<Color> {
        self.span(at).and_then(|s| match s.tone {
            Tone::Rgb(rgb) => Some(rgb),
            _ => None,
        })
    }

    fn phase(&self) -> i32 {
        // Share the menu's selection sweep. A stationary showroom remains
        // eligible for the unchanged-panel cache after its fourth frame.
        i32::from(self.text(78).parse::<u8>().unwrap_or(4).min(4)) * 2
    }

    fn bay(&self) -> Option<u16> {
        self.text(86).parse::<u16>().ok().filter(|n| *n < 3)
    }

    fn present(&self, bay: u16) -> bool {
        self.text(87)
            .parse::<u8>()
            .ok()
            .is_some_and(|mask| mask & (1 << bay) != 0)
    }

    // Match the seven supported part slots. Wheel positions are never
    // interpreted. The editor's pending part is already in the preview word.
    fn finish(&self, mut s: Style) -> Style {
        let Ok(style) = self.text(85).parse::<u32>() else {
            return s;
        };
        let slot = |n: usize| ((style >> (4 * n)) & 15) as usize;
        s.glass = slot(1).checked_sub(1).and_then(|i| {
            [
                [140, 157, 180],
                [88, 103, 129],
                [64, 72, 92],
                [35, 41, 66],
                [79, 232, 246],
                [173, 108, 255],
            ]
            .get(i)
            .copied()
        });
        s.glow = slot(2).checked_sub(1).and_then(|i| {
            [
                [52, 152, 255],
                [230, 241, 255],
                [255, 53, 181],
                [69, 255, 137],
            ]
            .get(i)
            .copied()
        });
        s.spokes = [7, 6, 8, 10, 5, 10, 9, 12, 18]
            .get(slot(3))
            .copied()
            .unwrap_or(7);
        s
    }
}

fn fit(c: &mut Canvas, text: &str, width: i32, size: i32, weight: i32) -> i32 {
    (13..=size)
        .rev()
        .find(|&px| c.measure(text, px, weight) <= width - 2)
        .unwrap_or(13)
}

fn field(row: &Row, at: u16) -> &str {
    row.spans
        .iter()
        .find(|s| s.column == at)
        .map_or("", |s| s.text.as_str())
}

pub(super) fn draw(menu: &Menu<'_>, c: &mut Canvas, s: Style) -> bool {
    if menu.page() != "Garage" {
        return false;
    }
    let meta = Meta(&menu.intro.spans);
    let dream = match meta.text(83) {
        "dream" if menu.rows.len() <= 7 => true,
        "midnight" => false,
        _ => return false,
    };
    let Some(active) = menu.rows.iter().find(|r| selected(r)) else {
        return false;
    };
    let s = meta.finish(s);
    let p = s.p;
    let (left_w, top, step) = if dream {
        showroom(c, menu, &meta, s);
        (484, 348, 27)
    } else {
        c.text(first(menu.intro), 24, 133, 360, 39, 17, 700, p.fg, LEFT);
        c.text(
            field(menu.intro, 66),
            386,
            133,
            57,
            39,
            14,
            600,
            p.fg_muted,
            RIGHT,
        );
        studio(c, menu, &meta, s, active);
        (432, 174, menu.height())
    };
    for (i, row) in menu.rows.iter().enumerate() {
        let y = top + step * i as i32;
        let ht = step - if step > 34 { 5 } else { 2 };
        let lit = selected(row);
        let label = first(row);
        let value = field(row, 34);
        let action = field(row, 60);
        let right = 18 + left_w;
        let mid = y + ht / 2;
        let rail = if lit { p.accent } else { p.bg_elevated };
        c.tile(18, y, left_w, ht, 6, rail);
        if lit {
            c.rect(25, y, left_w - 14, 1, blend(rail, ICE, 0.6));
            for j in 0..3 {
                let x = 26 + j * 5;
                c.poly(
                    [
                        (x + 3, y + 5),
                        (x + 6, y + 5),
                        (x + 3, y + ht - 5),
                        (x, y + ht - 5),
                    ],
                    blend(p.bg, rail, 0.20 + 0.25 * j as f32),
                );
            }
        }
        let fg = if lit { p.bg } else { p.fg };
        let val = if lit { p.bg } else { p.accent };
        let icon = match label {
            "Dream Garage" | "Open showroom" => icons::Icon::Garage,
            "Midnight Customs" | "Remix this build" => icons::Icon::Bolt,
            "Finish kits" => icons::Icon::Paint,
            "Choose lineup" => icons::Icon::Film,
            "Back to Garage" => icons::Icon::Check,
            _ => icons::kind(label, menu.row_subject(label, value, lit)),
        };
        icons::draw(c, icon, 55, mid, 1, if lit { fg } else { p.fg_muted }, rail);
        let max_font = if step > 36 { 17 } else { 15 };
        let room = right - 105;
        let vw = (c.measure(value, 15, 600) + 4).min((room - c.measure(label, 13, 600)).max(115));
        let lw = room - vw;
        let font = fit(c, label, lw, max_font, 600);
        c.text(label, 74, y, lw, ht, font, 600, fg, LEFT);
        let size = fit(c, value, vw, 15, 600);
        c.text(value, right - 25 - vw, y, vw, ht, size, 600, val, RIGHT);
        if action == "confirm" {
            icons::draw(c, icons::Icon::Check, right - 13, mid, 1, fg, rail);
        } else {
            let arrow = if lit { fg } else { p.border_strong };
            c.stroke((right - 16, mid - 4), (right - 12, mid), 2, arrow);
            c.stroke((right - 12, mid), (right - 16, mid + 4), 2, arrow);
        }
    }
    inspector(c, menu, s, &meta, active, dream);
    true
}

fn inspector(c: &mut Canvas, menu: &Menu<'_>, s: Style, m: &Meta<'_>, row: &Row, dream: bool) {
    let p = s.p;
    let (x, y, w) = if dream {
        (516, 348, 418)
    } else {
        (464, 362, 470)
    };
    c.tile(x, y, w, 537 - y, 10, p.bg_elevated);
    if !dream {
        c.rect(x, y, w, 12, p.bg_elevated);
    }
    let title = if dream || m.text(84).is_empty() {
        first(row)
    } else {
        m.text(84)
    };
    let kit_title = (!m.text(99).is_empty() && (!dream || m.bay().is_some()))
        .then(|| format!("{}  /  {}", title, m.text(99)));
    let title = kit_title.as_deref().unwrap_or(title);
    let guide = super::ratings::Guide::read(&menu.intro.spans)
        .filter(|_| !dream || m.bay().is_some());
    let shift = if guide.is_some() { 6 } else { 0 };
    let action = field(row, 60).to_ascii_uppercase();
    let badge = if action.ends_with('?') {
        p.warn
    } else {
        p.accent
    };
    let bw = (c.measure(&action, 12, 700) + 22).clamp(63, 112);
    let title_size = fit(c, title, w - bw - 44, 23, 700);
    c.text(
        title,
        x + 15,
        y + 7 - shift,
        w - bw - 44,
        33,
        title_size,
        700,
        p.fg,
        LEFT,
    );
    if !action.is_empty() {
        c.tile(
            x + w - bw - 15,
            y + 12 - shift,
            bw,
            24,
            5,
            blend(p.surface, badge, 0.12),
        );
        c.text(
            &action,
            x + w - bw - 15,
            y + 12 - shift,
            bw,
            24,
            12,
            700,
            badge,
            CENTER,
        );
    }
    let help = menu
        .details
        .iter()
        .take(3)
        .map(first)
        .collect::<Vec<_>>()
        .join(" ");
    let help = help.trim();
    let slots = !m.text(80).is_empty() && (!dream || m.bay().is_some());
    let width = w - 30;
    let detail = [m.text(96), m.text(98)]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("   •   ");
    if let Some(guide) = guide {
        guide.draw(c, s, (x + 15, y + 32, width), &detail, help);
        return;
    }
    // A draft carries its pending paint and trim. Keep the complete
    // instructions on long confirmation prompts and older menu builds.
    let mut help_y = y + 46;
    if slots && !m.text(96).is_empty() && c.wrapped_height(help, width, 14) <= 477 - y - 63 {
        let px = fit(c, &detail, width, 14, 600);
        if c.measure(&detail, px, 600) <= width {
            c.text(&detail, x + 15, y + 39, width, 20, px, 600, p.accent, LEFT);
            help_y = y + 63;
        }
    }
    let room = 477 - help_y;
    let size = (14..=16)
        .rev()
        .find(|&px| c.wrapped_height(help, width, px) <= room);
    let show_stats = size.is_some() && slots;
    let max_height = if show_stats { room } else { 526 - help_y };
    c.text(
        help,
        x + 15,
        help_y,
        width,
        max_height,
        if show_stats { size.unwrap_or(14) } else { 16 },
        400,
        p.fg_muted,
        WRAP,
    );
    if !show_stats {
        // General actions have no selected car. Only repeat their value
        // when there is room left after the full help text.
        let value = field(row, 34);
        if !value.is_empty() && c.wrapped_height(help, width, 16) <= room {
            c.tile(x+15, 482, width, 45, 6, p.surface);
            let label = if dream { "SHOWROOM" } else { "GARAGE" };
            c.text(label, x+28, 482, 104, 45, 12, 700, p.fg_muted, LEFT);
            c.text(value, x+134, 482, w-162, 45, 16, 700, p.accent, RIGHT);
        }
        return;
    }
    let glow = m.text(100);
    let small = if glow.is_empty() { (width - 14) / 4 } else { (width - 21) / 5 };
    let glow_w = if glow.is_empty() { 0 } else { small + 7 };
    let numbers = [
        ("ACCEL", m.text(80), small),
        ("RIMS", m.text(81), width - 14 - 2 * small - glow_w),
        ("GLOW", glow, glow_w - 7),
        ("LIGHTS", m.text(82), small),
    ];
    let mut left = x + 15;
    for (label, value, ww) in numbers {
        if ww <= 0 {
            continue;
        }
        c.tile(left, 482, ww, 45, 6, p.surface);
        c.text(label, left, 483, ww, 17, 11, 700, p.fg_muted, CENTER);
        let value = if value.is_empty() { "Factory" } else { value };
        let size = fit(c, value, ww - 10, 16, 700);
        c.text(
            value,
            left + 5,
            498,
            ww - 10,
            25,
            size,
            700,
            p.accent,
            CENTER,
        );
        left += ww + 7;
    }
}

// A glass-walled workshop seen through the doors. The neon channels tint
// the masonry, ceiling fixtures and polished floor independently.
fn portal(c: &Canvas, s: Style, x: i32, w: i32, horizon: i32, bottom: i32, phase: i32) {
    let right = x + w;
    let mid = x + w / 2;
    let ice = blend([64, 215, 255], s.p.accent, 0.55);
    let rose = blend(PINK, s.dusk, 0.36);
    let navy = blend(INK, s.sky, 0.26);
    c.tile(x, 144, w, bottom - 144, 10, navy);
    // Violet haze beyond the loading doors.
    for i in 0..52 {
        let top = 154 + (horizon - 154) * i / 52;
        let end = 154 + (horizon - 154) * (i + 1) / 52;
        let f = (i as f32 / 51.).powi(2);
        c.rect(x, top, w, end - top, blend(navy, s.dusk, f * 0.84));
    }
    for j in 0..w / 9 {
        let bx = x + j * 9;
        let h = 9 + (j * 21 + 7) % 34;
        let color = blend(INK, s.sky, (j % 4) as f32 / 8.);
        c.rect(bx, horizon - h, 10, h, color);
        if h > 35 {
            c.rect(bx + 3, horizon - h - 4, 5, 4, color);
            c.rect(bx + 5, horizon - h - 10, 1, 9, color);
            c.rect(bx + 5, horizon - h - 10, 1, 1, rose);
        }
        for k in 0..h / 6 {
            c.rect(
                bx + 2 + (j + k) % 3 * 2,
                horizon - h + 4 + k * 5,
                2,
                1,
                if (j + k) % 4 == 1 {
                    ice
                } else {
                    blend(s.dusk, INK, 0.3)
                },
            );
        }
    }
    // Foreshortened strip lighting stops short of the shop lettering.
    for (dir, tint) in [(-1, rose), (1, ice)] {
        let a = if dir < 0 { x } else { right };
        let at = |dx: i32, y: i32| (a - dir * dx, y);
        c.poly(
            [at(0, 154), at(w / 4, 154), at(w / 4 - 35, 177), at(0, 211)],
            INK,
        );
        for j in 0..3 {
            let x0 = 7 + j * 21;
            let x1 = x0 + 17;
            let y0 = 189 - j * 10;
            let pulse = (phase / 2 + 3 - j) % 10 == 1;
            c.poly(
                [
                    at(x0, y0 + 15),
                    at(x1, y0 - 3),
                    at(x1 + 4, y0 - 3),
                    at(x0 + 6, y0 + 15),
                ],
                blend(navy, tint, 0.19),
            );
            c.poly(
                [
                    at(x0 + 1, y0 + 13),
                    at(x1, y0 - 2),
                    at(x1 + 4, y0 - 2),
                    at(x0 + 5, y0 + 13),
                ],
                if pulse { ICE } else { tint },
            );
        }
        let left = if dir < 0 { x + 7 } else { right - 23 };
        c.rect(left, 207, 16, horizon - 207, INK);
        c.rect(left + 2, 209, 12, horizon - 213, blend(navy, tint, 0.24));
        c.rect(left + 6, 210, 4, horizon - 217, tint);
        c.rect(left + 7, 210, 2, horizon - 217, ICE);
        for j in 0..3 {
            let tx = if dir < 0 {
                left + 18 + j * 23
            } else {
                left - 21 - j * 23
            };
            c.rect(tx, 199, 3, horizon - 199, INK);
        }
        // Color tubes behind the lift.
        let left = if dir < 0 { x } else { mid };
        c.rect(left, horizon - 5, w / 2, 6, INK);
        c.rect(left, horizon - 3, w / 2, 2, tint);
    }
    // Floor in two tones fading toward the viewer.
    let d = bottom - horizon;
    for j in 0..d {
        let f = j as f32 / d as f32;
        let color = blend(INK, s.sky, 0.10 + 0.30 * (1. - f));
        c.rect(x, horizon + j, w, 1, color);
    }
    for j in -6..=6 {
        let x1 = mid + j * (w / 29);
        let x2 = mid + j * (w / 13);
        c.poly(
            [
                (x1, horizon),
                (x1 + 1, horizon),
                (x2 + 2, bottom),
                (x2, bottom),
            ],
            blend(navy, s.dusk, 0.16),
        );
    }
    for dy in [3, 9, 18, 31, 49, 72] {
        if dy < d {
            c.rect(x, horizon + dy, w, 1, blend(navy, s.sky, 0.36));
        }
    }
    for (left, dir, tint) in [(x, 1, rose), (right, -1, ice)] {
        for j in 0..12 {
            let len = 5 + (j * 13 + phase / 3) % 19;
            c.rect(
                left + (5 + (j * 7) % 9) * dir - if dir < 0 { len } else { 0 },
                horizon + j * d / 13,
                len,
                1,
                blend(navy, tint, 0.47 - j as f32 / 32.),
            );
        }
    }
}

fn lettering(c: &mut Canvas, center: i32, a: &str, b: &str, s: Style) {
    let size = 26;
    let aw = c.measure(a, size, 900);
    let bw = c.measure(b, size, 900);
    let left = center - (aw + bw + 10) / 2;
    for (x, dir, tint) in [(left - 11, -1, PINK), (left + aw + bw + 20, 1, s.p.accent)] {
        for j in 0..3 {
            let a = x + dir * j * 7;
            c.poly(
                [(a, 159), (a + 4, 159), (a - 2, 173), (a - 6, 173)],
                blend(tint, INK, j as f32 * 0.27),
            );
        }
    }
    c.text(
        a,
        left,
        149,
        aw + 5,
        37,
        size,
        900,
        blend(PINK, INK, 0.45),
        LEFT,
    );
    c.text(a, left, 147, aw + 5, 37, size, 900, ICE, LEFT);
    c.text(
        b,
        left + aw + 9,
        149,
        bw + 5,
        37,
        size,
        900,
        blend(s.p.accent, INK, 0.62),
        LEFT,
    );
    c.text(
        b,
        left + aw + 9,
        147,
        bw + 5,
        37,
        size,
        900,
        s.p.accent,
        LEFT,
    );
}

// A beveled turntable with a moving strip in the near edge. Turning
// the light instead of the profile keeps the tire contact points fixed.
fn lift(c: &Canvas, x: i32, floor: i32, w: i32, tint: Color, phase: i32) {
    let y = floor - 10;
    let n = w / 2;
    let edge = blend(INK, tint, 0.30);
    c.oval(x, y + 10, n + 1, 24, INK);
    c.oval(x, y + 7, n, 23, edge);
    c.oval(x, y + 4, n, 24, tint);
    c.oval(x, y + 2, n, 24, INK);
    c.oval(x, y, n - 4, 23, edge);
    c.oval(x, y, n - 7, 22, blend(INK, tint, 0.06));
    c.oval(x, y, n - 18, 18, blend(INK, tint, 0.14));
    c.oval(x, y, n - 20, 17, INK);
    for j in 0..7 {
        let t = ((phase + j) % 48) as f32 / 47. * 1.7 - 0.85;
        let dx = (t * n as f32).round() as i32;
        let dy = (24. * (1. - t * t).sqrt()).round() as i32;
        c.rect(
            x + dx,
            y + 3 + dy,
            n / 28,
            2,
            blend(tint, ICE, j as f32 / 6.),
        );
    }
}

fn studio(c: &mut Canvas, menu: &Menu<'_>, m: &Meta<'_>, mut s: Style, active: &Row) {
    let phase = m.phase();
    let center = 699;
    c.tile(464, 144, 470, 393, 10, s.p.bg_elevated);
    portal(c, s, 464, 470, 277, 362, phase);
    lettering(c, center, "MIDNIGHT", "CUSTOMS", s);
    let subject = menu.subject(first(active), field(active, 34));
    let scale = match subject {
        Subject::Moto | Subject::Cycle => 1.19,
        Subject::Utility => 1.39,
        _ => 1.41,
    };
    // A sample car illustrates the shop home. Avoid suggesting an
    // unidentified live vehicle was scanned.
    if m.text(84).is_empty() {
        s.paint = Some(blend(PINK, s.dusk, 0.36));
        s.accent = Some(ICE);
        s.glass = Some(blend(s.sky, s.p.accent, 0.50));
        s.glow = Some(s.p.accent);
    }
    let tint = s.glow.unwrap_or(s.p.accent);
    let floor = 331;
    lift(c, center, floor, 432, tint, phase);
    let shift = [-9, -6, -3, -1, 0][s.frame as usize];
    motors::display(c, s, subject, center + shift, floor, scale);
    // A short, low-energy glint on a windshield or the bike's fairing.
    let flash = phase % 40;
    if flash < 7 {
        let (xx, yy) = match subject {
            Subject::Moto | Subject::Cycle => (center + 46, 227),
            Subject::Utility => (center + 12, 217),
            Subject::Classic => (center - 22, 226),
            _ => (center + 6, 232),
        };
        let x = xx + shift + flash * 2;
        let r = 4 - (flash - 3).abs();
        c.poly(
            [
                (x - r * 2, yy),
                (x - 1, yy - 1),
                (x, yy - r * 2),
                (x + 1, yy - 1),
                (x + r * 2, yy),
                (x + 1, yy + 1),
                (x, yy + r * 2),
                (x - 1, yy + 1),
            ],
            ICE,
        );
    }
}

fn showroom(c: &mut Canvas, menu: &Menu<'_>, m: &Meta<'_>, s: Style) {
    let phase = m.phase();
    portal(c, s, 18, 916, 239, 340, phase);
    lettering(c, 476, "DREAM", "GARAGE", s);
    for i in 0u16..3 {
        let center = 176 + i32::from(i) * 300;
        let focus = m.bay() == Some(i);
        let name = m.text(90 + i);
        let ready = m.present(i);
        let hot = [PINK, s.p.accent, [132, 151, 255]][i as usize];
        let tint = if focus || m.bay().is_none() {
            hot
        } else {
            blend(INK, hot, 0.67)
        };
        let light = blend(INK, tint, 0.27);
        // Freestanding illuminated posts flank each bay.
        for d in [-1, 1] {
            let left = center + 142 * d - 4;
            c.rect(left - 1, 184, 10, 77, INK);
            c.rect(left, 186, 8, 71, light);
            c.rect(left + 2, 187, 4, 69, tint);
            c.rect(left + 3, 188, 2, 67, blend(tint, ICE, 0.68));
        }
        let floor = 277;
        lift(c, center, floor, 283, tint, phase + i32::from(i) * 5);
        if name.is_empty() {
            icons::draw(c, icons::Icon::Plus, center, 229, 2, tint, INK);
        } else {
            let car = Style {
                paint: m.color(90 + i),
                kit: motors::Kit::from_label(m.text(101 + i)),
                accent: m.color(93 + i),
                glow: None,
                glass: None,
                spokes: 7,
                ..s
            };
            let kind = menu.row_subject(name, m.text(93 + i), false);
            let scale = if matches!(kind, Subject::Moto | Subject::Cycle) {
                0.82
            } else {
                0.93
            };
            motors::display(c, car, kind, center, floor, scale);
        }
        let left = center - 140;
        let plate = if focus { tint } else { blend(INK, tint, 0.14) };
        let fg = if focus { INK } else { ICE };
        c.tile(left, 306, 280, 29, 5, plate);
        c.text(
            &format!("0{}", i + 1),
            left + 6,
            306,
            26,
            29,
            15,
            900,
            if focus { INK } else { tint },
            CENTER,
        );
        c.rect(left + 35, 313, 1, 15, blend(plate, fg, 0.4));
        let model = if name.is_empty() { "Empty bay" } else { name };
        let font = fit(c, model, 184, 15, 600);
        c.text(model, left + 45, 306, 184, 29, font, 600, fg, LEFT);
        let state = if ready {
            "LIVE"
        } else if name.is_empty() {
            ""
        } else {
            "PLAN"
        };
        c.text(state, left + 229, 306, 43, 29, 11, 700, fg, RIGHT);
    }
}
