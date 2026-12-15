//! A class guide, not a speedometer. The catalog supplies the three relative
//! ratings. The configured power setting has its own tile below the guide.
use super::{CENTER, Canvas, LEFT, Span, Style, WRAP, blend};

pub(super) struct Guide<'a> {
    levels: [u8; 3],
    power: &'a str,
    middle: (&'static str, &'a str),
    last: (&'static str, &'a str),
    glow: &'a str,
}

impl<'a> Guide<'a> {
    pub fn read(spans: &'a [Span]) -> Option<Self> {
        let field = |column| {
            spans
                .iter()
                .find(|s| s.column == column && !s.text.is_empty())
                .map(|s| s.text.as_str())
        };
        let level = |column| field(column)?.parse::<u8>().ok().filter(|n| (1..=5).contains(n));
        // A live part scan must never imply factory rims or auto lights
        // just because no matching Garage choice could be identified.
        let (middle, last) = match (field(108), field(109)) {
            (Some(kit), Some(n)) => (("NITROUS KIT", kit), ("PARTS", n)),
            _ => (("RIMS", field(81)?), ("LIGHTS", field(82)?)),
        };
        Some(Self {
            levels: [level(104)?, level(105)?, level(106)?],
            power: field(107).or_else(|| field(80))?,
            middle,
            last,
            glow: field(100).unwrap_or(""),
        })
    }

    // The stock browser has a 282px rail. The studio and selected Dream
    // Garage bay use wider rails and have room for the underglow setting.
    pub fn draw(
        &self,
        c: &mut Canvas,
        s: Style,
        area: (i32, i32, i32),
        detail: &str,
        help: &str,
    ) {
        let (x, y, w) = area;
        let p = s.p;
        let mut top = y;
        if !detail.is_empty() {
            let size = (11..=14).rev().find(|&px| c.measure(detail, px, 600) <= w).unwrap_or(11);
            c.text(detail, x, top, w, 18, size, 600, p.accent, LEFT);
            top += 19;
        }
        // Keep the meters aligned between adjacent selections, leaving
        // extra space for a long confirmation prompt when needed.
        let mut rail = if w < 350 { 446 } else { 454 };
        if c.wrapped_height(help, w, 13) > rail - top - 3 {
            rail = 461;
        }
        let room = rail - top - 3;
        let px = (12..=16).rev().find(|&px| c.wrapped_height(help,w,px) <= room).unwrap_or(12);
        c.text(help, x, top, w, room, px, 400, p.fg_muted, WRAP);
        self.meters(c, s, x, rail, w);
        self.settings(c, s, x, rail + 36, w);
    }

    fn meters(&self, c: &mut Canvas, s: Style, x: i32, y: i32, w: i32) {
        let p = s.p;
        let wide = w >= 350;
        let tag = if wide { 62 } else { 48 };
        let px = if wide { 12 } else { 11 };
        c.tile(x, y, tag, 31, 5, blend(p.surface, p.accent, 0.05));
        c.text("CLASS", x, y+1, tag, 14, px, 700, p.fg, CENTER);
        c.text("GUIDE", x, y+14, tag, 14, px, 700, p.fg, CENTER);
        let gap = if wide { 13 } else { 8 };
        let start = x + tag + gap;
        let span = w - tag;
        for (i, label, tint) in [
            (0, "SPEED", [77, 241, 201]),
            (1, "ACCEL", [255, 130, 184]),
            (2, "HANDLING", [255, 200, 113]),
        ] {
            let left = start + i*span/3;
            let width = (i+1)*span/3 - i*span/3 - gap;
            let level = i32::from(self.levels[i as usize]);
            let bright = if p.bg == [0,0,0] { p.accent } else { tint };
            c.text(label, left, y, width, 15, px, 700, p.fg, LEFT);
            for j in 0..5 {
                let a = left + j * (width+2) / 5;
                let b = left + (j+1) * (width+2) / 5 - 3;
                let lit = j < level;
                let color = if lit {
                    blend(bright, [255,255,255], j as f32 * 0.035)
                } else {
                    blend(p.bg_elevated, p.fg, 0.20)
                };
                c.poly([(a+2,y+18), (b,y+18), (b-2,y+27), (a,y+27)],color);
                if lit {
                    c.rect(a+2,y+18,b-a-2,1, blend(color, [255,255,255], 0.50));
                }
            }
        }
    }

    fn settings(&self, c: &mut Canvas, s: Style, x: i32, y: i32, w: i32) {
        let p = s.p;
        let h = 527 - y;
        let extra = w >= 350 && !self.glow.is_empty();
        let gap = if extra { 6 } else { 4 };
        let count = if extra { 3 } else { 2 };
        let small = (w - count * gap) / (count + 2);
        let rims = w - count * (small + gap);
        let mut left = x;
        for (label, value, width) in [
            ("POWER", self.power, small),
            (self.middle.0, self.middle.1, rims),
            ("GLOW", self.glow, if extra { small } else { 0 }),
            (self.last.0, self.last.1, small),
        ] {
            if width == 0 {
                continue;
            }
            c.tile(left, y, width, h, 5, p.surface);
            let head = if h >= 36 { 16 } else { 13 };
            c.text(label, left, y+1, width, head, 11, 700, p.fg_muted, CENTER);
            let limit = if h >= 36 { 16 } else { 14 };
            let size = (11..=limit).rev().find(|&n| c.measure(value, n, 700) <= width - 6).unwrap_or(11);
            c.text(value, left+3, y + head, width-6, h - head - 1, size, 700, p.accent, CENTER);
            left += width + gap;
        }
    }
}
