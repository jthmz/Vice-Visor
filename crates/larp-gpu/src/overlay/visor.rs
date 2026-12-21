//! Native text and vector artwork on the existing overlay upload path.
//! Layout is in logical pixels, independent of the game's back buffer.
mod art;
mod canvas;
mod creator;
mod emoto;
mod fitting;
mod glow;
mod icons;
mod life;
mod lookbook;
mod mascot;
mod midnight;
mod motors;
mod prompts;
mod ratings;
mod style;
#[cfg(test)]
mod tests;
use style::{Style, Subject};
use prompts::Prompts;
mod monitor;

use super::{Band, Look, Panel, Picture, Row, Span, Tone, blend, palette, size, tone};
use canvas::{CENTER, Canvas, LEFT, RIGHT, WRAP};
type Color = [u8; 3];

// Only the native header. The game still draws the status icons beneath it.
pub(super) const RIDE_SIZE: (u32, u32) = (302, 73);

pub(super) fn ride_plate(look: Look, plate: super::nameplate::Plate) -> Option<Picture> {
    let mut c = Canvas::condensed(look, RIDE_SIZE.0, RIDE_SIZE.1)?;
    emoto::ride(&mut c, plate);
    Some(c.finish())
}

pub(super) fn checking_plate(look: Look, bike: crate::emoto::Bike) -> Option<Picture> {
    use crate::emoto::Bike;
    let mut c = Canvas::condensed(look, RIDE_SIZE.0, RIDE_SIZE.1)?;
    // F10 already displays the seat check. A second set of letters
    // interpolates into the bike name when frame generation is active.
    if matches!(bike, Bike::Light | Bike::Ultra) {
        emoto::backdrop(&mut c, emoto::colors(bike).1);
    } else {
        emoto::header(&mut c, "VICE VISOR", "CHECKING VIEW", [91, 240, 221]);
    }
    Some(c.finish())
}

pub(super) fn render(panel: &Panel, look: Look) -> Option<Picture> {
    let menu = Menu::from_panel(panel);
    if menu.is_none() && !panel.rows.first().is_some_and(|r| r.band == Band::Head) {
        return None;
    }
    let dock = menu.as_ref().and_then(Menu::dock);
    let (w, h) = dock.map_or_else(|| size(panel, &look), Dock::size);
    let mut c = Canvas::new(look, w, h)?;
    c.rect(0, 0, w as i32, h as i32, palette().bg);
    if let Some(menu) = menu {
        match dock {
            Some(Dock::Fitting) => fitting::draw(&menu, &mut c),
            Some(Dock::Creator) => creator::draw(&menu, &mut c),
            Some(Dock::Bike) => emoto::draw(&menu, &mut c),
            None => menu.draw(&mut c, h as i32),
        }
    } else {
        monitor::draw(&mut c, panel, look, w as i32, h as i32);
    }
    Some(c.finish())
}

#[derive(Clone, Copy, PartialEq)]
enum Dock {
    Fitting,
    Creator,
    Bike,
}

impl Dock {
    fn size(self) -> (u32, u32) {
        match self {
            Self::Fitting => fitting::SIZE,
            Self::Creator => creator::SIZE,
            Self::Bike => emoto::SIZE,
        }
    }
}

pub(super) fn dock_size(panel: &Panel) -> Option<(u32, u32)> {
    Menu::from_panel(panel)?.dock().map(Dock::size)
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
    prompts: Prompts,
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
        let footer = parts.next()?.first()?;
        Some(Self {
            tabs: &nav.spans,
            intro,
            rows: &rows[..count],
            details,
            keys: first(footer),
            prompts: Prompts::from_row(footer),
        })
    }

    fn height(&self) -> i32 {
        LIST_HEIGHT / (self.rows.len() as i32).max(7)
    }

    // Require the complete picker. Ordinary Life pages, settings sliders
    // and partial panels must keep their original dimensions and position.
    fn dock(&self) -> Option<Dock> {
        let hint = self.intro.spans.iter().find(|s| s.column == 127)?;
        let dock = match (self.page(), hint.text.as_str(), self.rows.len()) {
            ("Life", "fitting", 9) => Dock::Fitting,
            ("Life", "creator", 6) => Dock::Creator,
            ("Garage", "e-moto", 8) => Dock::Bike,
            _ => return None,
        };
        (self.rows.iter().filter(|r| selected(r)).count() == 1
            && self.rows.iter().all(|r| matches!(r.band, Band::Plain | Band::Selected)))
            .then_some(dock)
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

    fn mascot_face(&self) -> u8 {
        if self.details.iter().any(|row| first(row).starts_with("Offline"))
            || self.rows.iter().any(|row| {
                selected(row) && row.spans.iter().any(|span| span.tone == Tone::Fixed)
            })
        {
            return 3;
        }
        match self.page() {
            "Garage" | "Player" | "Life" | "Favorites" => 1,
            "Labs" | "Bench" | "Benchmark" => 2,
            _ => 0,
        }
    }

    fn draw(&self, c: &mut Canvas, h: i32) {
        let style = Style::new(self);
        let p = style.p;
        // Depth behind the lists: a floor lit from the top.
        c.fill(
            0,
            131,
            952,
            h - 131,
            0,
            blend(p.bg, p.accent, 0.05),
            blend(p.bg, [0, 0, 0], 0.28),
        );
        art::banner(c, style, self.mascot_face());
        c.glow(96, 31, 172, 22, 11, 24, style.wordmark(), 0.15);
        c.text("VICE", 92, 13, 77, 58, 31, 900, [248, 250, 255], LEFT);
        c.text("VISOR", 168, 13, 108, 58, 31, 900, style.wordmark(), LEFT);
        self.prompts.header(c, style);
        c.fill(
            0,
            86,
            952,
            45,
            0,
            blend(p.bg_elevated, p.fg, 0.04),
            blend(p.bg_elevated, p.bg, 0.5),
        );
        c.rect(0, 130, 952, 1, p.border);
        art::beam(c, 0, 85, 952, style.wordmark(), style.dusk);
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
                art::lit(c, style, x + 3, 93, width - 6, 31, 7);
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
        if midnight::draw(self, c, style) {
            self.footer(c, h, style);
            return;
        }
        c.text(first(self.intro), 26, 133, 507, 39, 16, 600, p.fg, LEFT);
        if let Some(count) = self.intro.spans.get(1).filter(|s| s.column < 76) {
            c.text(&count.text, 538, 133, 60, 39, 14, 600, p.fg_muted, RIGHT);
        }
        let step = self.height();
        for (i, row) in self.rows.iter().enumerate() {
            self.item(c, style, row, LIST_TOP + step * i as i32, step, i);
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
                match self.prompts {
                    Prompts::Keyboard => "Press P, highlight a setting and press F to pin it.",
                    Prompts::Xbox => "Highlight a Performance setting and press Y to pin it.",
                    Prompts::PlayStation => "Highlight a Performance setting and press Triangle to pin it.",
                },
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
        self.inspector(c, style);
        self.footer(c, h, style);
    }

    fn footer(&self, c: &mut Canvas, h: i32, style: Style) {
        let p = style.p;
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
            status = match self.prompts {
                Prompts::Keyboard => "/   Find in F10      S   Spawn      G   Garage      P   Performance      Home   Favorites      End   Benchmark",
                Prompts::Xbox => "X on Spawn   Find in F10     •     Click LS   First-person FOV     •     In game, hold View for first person",
                Prompts::PlayStation => "Square on Spawn   Find in F10     •     L3   First-person FOV     •     In game, hold Create for first person",
            }.into();
        }
        let dot = if status.ends_with("/ connected") {
            p.accent
        } else if status.starts_with("Offline") {
            p.warn
        } else {
            color
        };
        c.glow(25, footer - 23, 8, 8, 4, 9, dot, 0.5);
        c.tile(25, footer - 23, 8, 8, 4, dot);
        c.text(&status, 46, footer - 37, 888, 36, 15, 600, color, LEFT);
        c.fill(
            0,
            footer,
            952,
            54,
            0,
            blend(p.bg_elevated, p.fg, 0.03),
            blend(p.bg_elevated, p.bg, 0.6),
        );
        keys(c, style, self.prompts, self.keys, footer + 11);
        // One thin neon frame holds the whole menu together.
        c.ring(1, 1, 950, h - 2, 0, style.wordmark(), style.dusk);
    }

    fn item(&self, c: &mut Canvas, style: Style, row: &Row, y: i32, step: i32, index: usize) {
        let p = style.p;
        let active = selected(row);
        let large = step >= 38;
        let ht = step - if large { 6 } else { 1 };
        let label = first(row);
        let favorite = row.spans.iter().any(|s| s.column == 0) || label.starts_with("* ");
        if active {
            art::selection(c, style, y, ht);
        } else if large || index % 2 == 0 {
            art::card(c, style, 18, y, 586, ht, 6, p.bg_elevated);
        }
        let fg = if active { p.bg } else { p.fg };
        let muted = if active {
            blend(p.bg, p.accent, 0.2)
        } else {
            p.fg_muted
        };
        let val = if active { p.bg } else { p.accent };
        let value = row.spans.iter().find(|s| s.column == 34);
        let icon = self.extra()
            && matches!(
                self.page(),
                "Spawn" | "Vehicle" | "Garage" | "World" | "Player" | "Life"
            );
        if icon {
            let icon = if favorite {
                icons::Icon::Star
            } else {
                let group = value.map_or("", |s| s.text.as_str());
                icons::kind(label, self.row_subject(label, group, active))
            };
            let color = if active {
                fg
            } else if favorite {
                p.warn
            } else {
                p.fg_muted
            };
            let back = if active { p.accent } else { p.bg_elevated };
            if self.page() == "Life" {
                life::icon(c, label, y + ht / 2, color, back);
            } else {
                icons::draw(c, icon, 42, y + ht / 2, 1, color, back);
            }
        } else if favorite {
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
        let action = row.spans.iter().find(|s| s.column == 60);
        let label_size = if large { 18 } else { 16 };
        let label_x = if icon { 65 } else { 43 };
        let available = (476 - label_x - c.measure(label, label_size, 600)).clamp(122, 355);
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
            label_x,
            y,
            left - label_x - 5,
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

    fn inspector(&self, c: &mut Canvas, style: Style) {
        let p = style.p;
        if let Some(key) = self.intro.spans.iter()
            .find(|s| s.column == 123)
            .and_then(|s| s.text.strip_prefix("find-key-"))
            .and_then(|n| n.parse::<usize>().ok()).filter(|&n| n < 36)
        {
            art::card(c, style, 624, 150, 308, 387, 10, p.bg_elevated);
            c.text("FIND IN F10", 642, 162, 272, 30, 14, 700, p.accent, LEFT);
            let keys = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
            for k in 0..36 {
                let x = 642 + 46 * (k % 6) as i32;
                let y = 201 + 47 * (k / 6) as i32;
                let ink = if k == key {
                    art::lit(c, style, x, y, 40, 41, 7);
                    p.bg
                } else {
                    art::card(c, style, x, y, 40, 41, 7, p.surface);
                    p.fg
                };
                c.text(&keys[k..k+1], x, y, 40, 41, 18, 700, ink, CENTER);
            }
            c.text("Results update as you type", 642, 489, 272, 30, 14, 600, p.fg_muted, LEFT);
            return;
        }
        if self.page() == "Life" && life::draw(self, c, style) {
            return;
        }
        if self.extra()
            && matches!(
                self.page(),
                "Spawn" | "Vehicle" | "Garage" | "World" | "Player"
            )
            && let Some(active) = self.rows.iter().find(|r| selected(r))
        {
            let label = first(active).trim_start_matches("* ");
            let value = active
                .spans
                .iter()
                .find(|s| s.column == 34)
                .map_or("", |s| s.text.as_str());
            let action = active
                .spans
                .iter()
                .find(|s| s.column == 60)
                .map_or("", |s| s.text.as_str());
            let subject = self.subject(label, value);
            let about = self
                .details
                .iter()
                .take(3)
                .map(first)
                .collect::<Vec<_>>()
                .join(" ");
            c.glow(
                620,
                146,
                314,
                391,
                12,
                20,
                blend(p.accent, style.dusk, 0.5),
                0.13,
            );
            art::card(c, style, 620, 146, 314, 391, 12, p.bg_elevated);
            if let Some(photo) = lookbook::Portrait::player(self.page(), label, value) {
                photo.inspector(c, style);
            } else if self.page() == "Spawn"
                && (first(self.intro) == "Wildlife / Animal Storm" || label == "Animal Storm")
            {
                art::storm(c, style);
            } else {
                art::scene(c, style, subject);
            }
            c.ring(620, 146, 314, 391, 12, style.wordmark(), style.dusk);
            let spec = |column| {
                self.intro
                    .spans
                    .iter()
                    .find(|s| s.column == column)
                    .map(|s| s.text.as_str())
            };
            // Keep the model silhouette unobstructed. Catalog badges sit in
            // the sky, with the selected placement just below the name.
            if let Some(class) = spec(96) {
                for (label, right) in [(class, false), (spec(97).unwrap_or(""), true)] {
                    if label.is_empty() {
                        continue;
                    }
                    let label = if right { format!("KIT  /  {label}") } else { label.to_uppercase() };
                    let width = (c.measure(&label, 12, 700) + 18).min(142);
                    let x = if right { 922 - width } else { 632 };
                    c.tile(x, 157, width, 24, 6, p.bg);
                    c.text(&label, x, 157, width, 24, 12, 700, p.accent, CENTER);
                }
            }
            let title_size = (16..=24)
                .rev()
                .find(|&size| c.measure(label, size, 700) <= 276)
                .unwrap_or(16);
            let about = about.trim();
            if let Some(guide) = ratings::Guide::read(&self.intro.spans) {
                c.text(label, 638, 326, 278, 31, title_size, 700, p.fg, LEFT);
                guide.draw(c, style, (636, 357, 282), spec(98).unwrap_or(""), about);
                return;
            }
            c.text(label, 638, 331, 278, 35, title_size, 700, p.fg, LEFT);
            // The action and value also appear on the active row. Prefer
            // the complete instructions to repeating them in the sidebar.
            let detail = spec(98).filter(|_| c.wrapped_height(about, 278, 14) <= 86);
            let inset = if let Some(info) = detail {
                let size = (12..=14).rev().find(|&n| c.measure(info, n, 600) <= 278).unwrap_or(12);
                c.text(info, 638, 365, 278, 21, size, 600, p.accent, LEFT);
                21
            } else {
                0
            };
            let mut font = 16;
            while font > 14 && c.wrapped_height(about, 278, font) > 107 - inset {
                font -= 1;
            }
            let show_action = c.wrapped_height(about, 278, font) <= 107 - inset;
            let room = if show_action { 107 - inset } else { 156 };
            c.text(about, 638, 370 + inset, 278, room, font, 400, p.fg_muted, WRAP);
            if !show_action {
                return;
            }
            // The selected row already gives the action. A build can use
            // this space for the three settings sent by the Garage instead.
            if let (Some(power), Some(rims), Some(lamps)) = (spec(80), spec(81), spec(82)) {
                for (x, w, key, setting) in [
                    (636, 65, "ACCEL", power),
                    (705, 142, "RIMS", rims),
                    (851, 67, "LIGHTS", lamps),
                ] {
                    art::card(c, style, x, 479, w, 46, 7, p.surface);
                    c.text(key, x, 481, w, 16, 11, 700, p.fg_muted, CENTER);
                    let size = (12..=16)
                        .rev()
                        .find(|&n| c.measure(setting, n, 700) <= w - 6)
                        .unwrap_or(12);
                    c.text(setting, x, 496, w, 26, size, 700, p.accent, CENTER);
                }
                return;
            }
            art::card(c, style, 636, 481, 282, 40, 7, p.surface);
            let col = if action.ends_with('?') {
                p.warn
            } else {
                p.accent
            };
            let action = action.to_ascii_uppercase();
            let action_w = (c.measure(&action, 13, 700) + 4).min(110);
            let action_x = if action == "CONFIRM" {
                icons::draw(c, icons::Icon::Check, 651, 501, 1, col, p.surface);
                665
            } else {
                649
            };
            let w = 899 - action_x - action_w;
            let size = (13..=16)
                .rev()
                .find(|&size| c.measure(value, size, 600) <= w)
                .unwrap_or(13);
            c.text(&action, action_x, 481, action_w, 40, 13, 700, col, LEFT);
            c.text(value, 905 - w, 481, w, 40, size, 600, p.fg, RIGHT);
            return;
        }
        c.glow(
            624,
            150,
            308,
            387,
            10,
            20,
            blend(p.accent, style.dusk, 0.5),
            0.13,
        );
        art::card(c, style, 624, 150, 308, 387, 10, p.bg_elevated);
        c.ring(624, 150, 308, 387, 10, style.wordmark(), style.dusk);
        c.glow(643, 170, 32, 4, 2, 8, p.accent, 0.5);
        c.tile(643, 170, 32, 4, 2, p.accent);
        c.glow(680, 170, 10, 4, 2, 8, style.dusk, 0.5);
        c.tile(680, 170, 10, 4, 2, style.dusk);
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
            art::card(c, style, 642, 404, 272, 114, 8, p.surface);
            c.text("FILE CACHE", 657, 413, 140, 22, 13, 700, p.accent, LEFT);
            c.text(
                match self.prompts {
                    Prompts::Keyboard => "F9   Live stats",
                    Prompts::Xbox => "View   Live stats",
                    Prompts::PlayStation => "Create   Live stats",
                },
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
                art::card(c, style, 642, 430, 272, 88, 8, p.surface);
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

fn keys(c: &mut Canvas, style: Style, prompts: Prompts, keys: &str, y: i32) {
    let p = style.p;
    let groups: Vec<_> = keys
        .split("  ")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.split_once(' ').unwrap_or((s, "")))
        .map(|(k, label)| (prompts.name(k), label))
        .collect();
    let slots = (groups.len() as i32 - 1).max(1);
    for font in (13..=15).rev() {
        let widths: Vec<_> = groups
            .iter()
            .map(|(k, label)| {
                (
                    if prompts.face(k).is_some() { 30 } else { c.measure(k, font - 1, 700) + 20 },
                    c.measure(label, font, 600) + 5,
                )
            })
            .collect();
        let free = 906 - widths.iter().map(|&(w, t)| w + t + 8).sum::<i32>();
        if free < 7 * slots && font > 13 {
            continue;
        }
        let gap = (free / slots).clamp(4, 20);
        let mut x = 23;
        if prompts != Prompts::Keyboard {
            x += (free - gap * (groups.len() as i32 - 1)).max(0) / 2;
        }
        for (&(key, desc), (w, text)) in groups.iter().zip(widths) {
            if let Some(color) = prompts.face(key) {
                prompts.badge(c, key, color, x, y);
            } else {
                art::cap(c, style, x, y, w, 29, p.surface_hover);
                c.text(key, x, y, w, 29, font - 1, 700, p.fg, CENTER);
            }
            c.text(desc, x + w + 8, y, text, 30, font, 600, p.fg_muted, LEFT);
            x += w + text + 8 + gap;
        }
        break;
    }
}
