//! Native text and vector artwork on the existing overlay upload path.
//! Layout is in logical pixels, independent of the game's back buffer.
mod art;
mod canvas;
mod monitor;

use super::{Band, Look, Panel, Picture, Row, Span, Tone, blend, palette, size, tone};
use canvas::{CENTER, Canvas, LEFT, RIGHT, WRAP};
type Color = [u8; 3];

pub(super) fn render(panel: &Panel, look: Look) -> Option<Picture> {
    let menu = Menu::from_panel(panel);
    if menu.is_none() && !panel.rows.first().is_some_and(|r| r.band == Band::Head) {
        return None;
    }
    let (w, h) = size(panel, &look);
    let mut c = Canvas::new(look, w, h)?;
    c.rect(0, 0, w as i32, h as i32, palette().bg);
    if let Some(menu) = menu {
        menu.draw(&mut c, h as i32);
    } else {
        monitor::draw(&mut c, panel, look, w as i32, h as i32);
    }
    Some(c.finish())
}

fn selected(r: &Row) -> bool {
    matches!(r.band, Band::Selected | Band::Slider { selected: true, .. })
}

fn first(row: &Row) -> &str {
    row.spans.first().map_or("", |s| s.text.as_str())
}

const LIST_TOP: i32 = 174;
const LIST_HEIGHT: i32 = 364;
const GRID_LEFT: i32 = 22;
const GRID_STEP: i32 = 8;

pub(super) struct Menu<'a> {
    tabs: &'a [Span],
    intro: &'a Row,
    rows: &'a [Row],
    details: &'a [Row],
    keys: &'a str,
}

impl<'a> Menu<'a> {
    pub(super) fn from_panel(panel: &'a Panel) -> Option<Self> {
        let [nav, intro, _, body @ ..] = panel.rows.as_slice() else {
            return None;
        };
        if nav.band != Band::Navigation || panel.columns != 76 {
            return None;
        }
        let mut parts = body.split(|r| r.band == Band::Rule);
        let rows = parts.next()?;
        let count = rows
            .iter()
            .rposition(|r| !r.spans.is_empty())
            .map_or(0, |n| n + 1);
        let details = parts.next()?;
        let keys = first(parts.next()?.first()?);
        Some(Self {
            tabs: &nav.spans,
            intro,
            rows: &rows[..count],
            details,
            keys,
        })
    }

    fn height(&self) -> i32 {
        LIST_HEIGHT / (self.rows.len() as i32).max(7)
    }

    pub(super) fn slider(&self, x: f32, y: f32, dragging: bool) -> Option<f32> {
        let slot = self
            .rows
            .iter()
            .position(|r| matches!(r.band, Band::Slider { .. }))?;
        let top = LIST_TOP + self.height() * slot as i32;
        (dragging || (top as f32..(top + self.height()) as f32).contains(&y))
            .then_some((x - GRID_LEFT as f32) / GRID_STEP as f32)
    }

    fn draw(&self, c: &mut Canvas, h: i32) {
        let p = palette();
        art::banner(c);
        c.text("VICE", 92, 13, 77, 58, 31, 900, [248, 250, 255], LEFT);
        c.text("VISOR", 168, 13, 108, 58, 31, 900, [78, 237, 196], LEFT);
        for (x, key, label) in [(698, "F9", "Live stats"), (842, "F10", "Close")] {
            c.tile(x, 29, 42, 28, 6, [46, 50, 84]);
            c.text(key, x, 29, 42, 28, 15, 700, [234, 238, 255], CENTER);
            c.text(label, x + 51, 29, 86, 28, 16, 600, [223, 229, 248], LEFT);
        }
        c.rect(0, 86, 952, 45, p.bg_elevated);
        c.rect(0, 130, 952, 1, p.border);
        let widths: Vec<_> = self
            .tabs
            .iter()
            .map(|s| c.measure(&s.text, 15, 600))
            .collect();
        let room = 924 - widths.iter().sum::<i32>();
        let mut x = 14;
        for (i, (tab, w)) in self.tabs.iter().zip(widths).enumerate() {
            let allot = |j: usize| j as i32 * room / self.tabs.len() as i32;
            let width = w + allot(i + 1) - allot(i);
            let active = tab.tone == Tone::Value;
            if active {
                c.tile(x + 3, 93, width - 6, 31, 7, p.accent);
            }
            c.text(
                &tab.text,
                x,
                93,
                width,
                31,
                15,
                600,
                if active { p.bg } else { p.fg_muted },
                CENTER,
            );
            x += width;
        }
        c.text(first(self.intro), 26, 133, 507, 39, 16, 600, p.fg, LEFT);
        if let Some(count) = self.intro.spans.get(1) {
            c.text(&count.text, 538, 133, 60, 39, 14, 600, p.fg_muted, RIGHT);
        }
        let step = self.height();
        for (i, row) in self.rows.iter().enumerate() {
            self.item(c, row, LIST_TOP + step * i as i32, step, i);
        }
        if self.rows.is_empty() {
            c.text(
                "No pinned settings",
                42,
                234,
                534,
                36,
                24,
                700,
                p.fg,
                CENTER,
            );
            c.text(
                "Press P, highlight a setting and press F to pin it.",
                42,
                274,
                534,
                36,
                17,
                400,
                p.fg_muted,
                CENTER,
            );
        }
        self.inspector(c);
        let footer = h - 54;
        c.rect(20, footer - 38, 912, 1, p.border);
        let mut status = String::new();
        let mut color = p.fg_muted;
        for r in self.details.iter().skip(if self.extra() { 3 } else { 4 }) {
            let s = first(r);
            if s.is_empty() {
                continue;
            }
            if !status.is_empty() {
                status.push_str("     /     ");
            }
            status.push_str(s);
            color = tone(r.spans[0].tone);
        }
        if status.is_empty() {
            status="S   Spawn          P   Performance          Home   Favorites          End   Benchmark".into();
        }
        let dot = if status.ends_with("/ connected") {
            p.accent
        } else if status.starts_with("Offline") {
            p.warn
        } else {
            color
        };
        c.tile(21, footer - 27, 16, 16, 8, blend(p.bg, dot, 0.19));
        c.tile(25, footer - 23, 8, 8, 4, dot);
        c.text(&status, 46, footer - 37, 888, 36, 15, 600, color, LEFT);
        c.rect(0, footer, 952, 54, p.bg_elevated);
        keys(c, self.keys, footer + 12);
    }

    fn item(&self, c: &mut Canvas, row: &Row, y: i32, step: i32, index: usize) {
        let p = palette();
        let active = selected(row);
        let large = step >= 38;
        let ht = step - if large { 6 } else { 1 };
        let label = first(row);
        let favorite = row.spans.iter().any(|s| s.column == 0) || label.starts_with("* ");
        if active {
            art::selection(c, y, ht);
        } else if large || index % 2 == 0 {
            c.tile(18, y, 586, ht, 6, p.bg_elevated);
        }
        let fg = if active { p.bg } else { p.fg };
        let muted = if active {
            blend(p.bg, p.accent, 0.2)
        } else {
            p.fg_muted
        };
        let val = if active { p.bg } else { p.accent };
        if favorite {
            c.text(
                "★",
                20,
                y,
                21,
                ht,
                14,
                600,
                if active { fg } else { p.warn },
                CENTER,
            );
        } else if active {
            let mid = y + ht / 2;
            c.poly([(27, mid - 5), (33, mid), (27, mid + 5)], fg);
        }
        if let Band::Slider {
            start, end, mark, ..
        } = row.band
        {
            c.text(label, 43, y, 166, ht, 15, 600, fg, LEFT);
            let edge = |n: u16| GRID_LEFT + i32::from(n) * GRID_STEP;
            if let Some(v) = row.spans.get(1) {
                c.text(&v.text, 206, y, 80, ht, 14, 600, val, RIGHT);
            }
            let (l, r) = (edge(start), edge(end));
            let x = l + (r - l) * i32::from(mark) / 65535;
            let mid = y + ht / 2;
            c.tile(
                l,
                mid - 2,
                r - l,
                4,
                2,
                blend(fg, if active { p.accent } else { p.surface }, 0.72),
            );
            c.rect(l, mid - 2, x - l, 4, val);
            c.tile(x - 5, mid - 5, 10, 10, 5, fg);
            for s in row.spans.iter().filter(|s| s.column >= end) {
                c.text(&s.text, edge(s.column), y, 68, ht, 14, 600, muted, LEFT);
            }
            return;
        }
        let value = row.spans.iter().find(|s| s.column == 34);
        let action = row.spans.iter().find(|s| s.column == 60);
        let label_size = if large { 18 } else { 16 };
        let available = (426 - c.measure(label, label_size, 600)).clamp(135, 356);
        let value_size = if value.is_some_and(|s| c.measure(&s.text, 16, 600) > available - 3) {
            14
        } else {
            16
        };
        let value_w = value.map_or(0, |s| {
            (c.measure(&s.text, value_size, 600) + 3).min(available)
        });
        let left = 486 - value_w;
        c.text(
            label.trim_start_matches("* "),
            43,
            y,
            left - 48,
            ht,
            label_size,
            600,
            fg,
            LEFT,
        );
        if let Some(s) = value {
            c.text(
                &s.text,
                left,
                y,
                value_w,
                ht,
                value_size,
                600,
                if !active && s.tone == Tone::Fixed {
                    p.warn
                } else {
                    val
                },
                RIGHT,
            );
        }
        if let Some(s) = action {
            let tag = if !active && matches!(s.tone, Tone::Later | Tone::Fixed) {
                p.warn
            } else {
                muted
            };
            let tw = c.measure(&s.text, 14, 600);
            if large && !s.text.is_empty() && tw <= 79 {
                let mid = y + ht / 2;
                c.tile(
                    590 - tw - 16,
                    mid - 12,
                    tw + 16,
                    24,
                    6,
                    if active {
                        blend(p.accent, p.bg, 0.13)
                    } else {
                        p.surface
                    },
                );
                c.text(&s.text, 590 - tw - 16, y, tw + 16, ht, 14, 600, tag, CENTER);
            } else {
                c.text(&s.text, 496, y, 95, ht, 14, 600, tag, RIGHT);
            }
        }
    }

    fn extra(&self) -> bool {
        self.details
            .get(2)
            .and_then(|r| r.spans.first())
            .is_some_and(|s| s.tone == Tone::Text)
    }

    fn inspector(&self, c: &mut Canvas) {
        let p = palette();
        c.tile(624, 150, 308, 387, 10, p.bg_elevated);
        c.tile(643, 170, 32, 4, 2, p.accent);
        c.tile(680, 170, 10, 4, 2, [255, 133, 157]);
        let active = self.rows.iter().find(|r| selected(r));
        let label = active
            .map(|r| first(r).trim_start_matches("* "))
            .unwrap_or("Favorites");
        let title_size = if c.measure(label, 25, 700) > 268 {
            20
        } else {
            25
        };
        let height = c.text(label, 643, 188, 270, 58, title_size, 700, p.fg, WRAP);
        let mut y = 188 + height + 11;
        let extra = self.extra();
        let count = if extra { 3 } else { 2 };
        let about = self
            .details
            .iter()
            .take(count)
            .map(first)
            .collect::<Vec<_>>()
            .join(" ");
        y += c.text(
            about.trim(),
            643,
            y,
            269,
            419 - y,
            17,
            400,
            p.fg_muted,
            WRAP,
        );
        let effect = if extra {
            String::new()
        } else {
            self.details
                .iter()
                .skip(2)
                .take(2)
                .map(first)
                .collect::<Vec<_>>()
                .join(" ")
        };
        let assist = self.details.last().is_some_and(|r| r.band == Band::Assist);
        if assist && let Some(stats) = super::perf::archive_snapshot() {
            const GIB: f64 = (1u64 << 30) as f64;
            let cap = stats.cap;
            let amount = if cap == 0 {
                if stats.used != 0 {
                    "Releasing files".to_owned()
                } else if stats.preset <= 2 {
                    "Off".to_owned()
                } else {
                    "Waiting for RAM".to_owned()
                }
            } else {
                format!(
                    "{:.2} / {:.1} GiB",
                    stats.used as f64 / GIB,
                    cap as f64 / GIB
                )
            };
            c.tile(642, 404, 272, 114, 8, p.surface);
            c.text("FILE CACHE", 657, 413, 140, 22, 13, 700, p.accent, LEFT);
            c.text(
                "F9   Live stats",
                781,
                413,
                117,
                22,
                13,
                600,
                p.fg_muted,
                RIGHT,
            );
            c.text(&amount, 657, 437, 242, 38, 22, 700, p.fg, LEFT);
            c.tile(657, 488, 242, 8, 4, p.bg);
            if cap > 0 {
                let fill = (stats.used.min(cap) as f64 / cap as f64 * 242.).round() as i32;
                c.tile(657, 488, fill, 8, 4, p.accent);
            }
        }
        if !effect.trim().is_empty() {
            y += 15;
            c.rect(643, y, 268, 1, p.border);
            let color = self.details[2].spans.first().map_or(p.ok, |s| tone(s.tone));
            c.text(
                effect.trim(),
                643,
                y + 12,
                268,
                if assist { 390 - y } else { 508 - y },
                16,
                600,
                color,
                WRAP,
            );
        } else if !assist {
            // The active action and value stay visible while editing.
            if let Some(r) = active {
                if y < 332 {
                    art::category(c, label);
                }
                let value = r
                    .spans
                    .iter()
                    .find(|s| s.column == 34)
                    .map_or("", |s| s.text.as_str());
                let tag = r
                    .spans
                    .iter()
                    .find(|s| s.column == 60)
                    .map_or("", |s| s.text.as_str());
                c.tile(642, 430, 272, 88, 8, p.surface);
                c.text(
                    &tag.to_ascii_uppercase(),
                    658,
                    440,
                    240,
                    24,
                    13,
                    700,
                    p.accent,
                    LEFT,
                );
                c.text(value, 658, 463, 240, 40, 21, 700, p.fg, LEFT);
            }
        }
    }
}

fn keys(c: &mut Canvas, keys: &str, y: i32) {
    let p = palette();
    let groups = keys.split("  ").map(str::trim).filter(|s| !s.is_empty());
    let mut x = 23;
    for group in groups {
        let (key, desc) = group.split_once(' ').unwrap_or((group, ""));
        let w = c.measure(key, 14, 700) + 20;
        let text = c.measure(desc, 15, 600) + 5;
        c.tile(x, y, w, 30, 6, p.surface_hover);
        c.text(key, x, y, w, 30, 14, 700, p.fg, CENTER);
        c.text(desc, x + w + 8, y, text, 30, 15, 600, p.fg_muted, LEFT);
        x += w + text + 28;
    }
}
