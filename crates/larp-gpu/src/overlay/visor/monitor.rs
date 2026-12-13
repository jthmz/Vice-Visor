//! Corner readout. Share the exact row metrics used by DPI fitting.
use super::{Band, Canvas, LEFT, Look, Panel, RIGHT, blend, palette, tone};

pub(super) fn draw(c: &mut Canvas, panel: &Panel, look: Look, w: i32, h: i32) {
    let p = palette();
    let x = look.margin as i32;
    let width = w - 2 * x;
    let mut y = x;
    c.rect(0, 0, w, 2, p.accent);
    c.rect(w - 48, 0, 48, 2, [255, 133, 157]);
    c.rect(0, h - 1, w, 1, p.border_strong);
    for r in &panel.rows {
        let ht = super::super::row_height(&r.band, &look) as i32;
        match &r.band {
            Band::Head => {
                let mut at = x;
                for (i, s) in r.spans.iter().enumerate() {
                    if i == 0 {
                        c.text(&s.text, x, y - 5, 155, ht + 6, 40, 700, p.fg, LEFT);
                        at += c.measure(&s.text, 40, 700) + 12;
                    } else if s.text.ends_with(" ms") {
                        c.text(&s.text, w - x - 117, y, 117, ht, 21, 600, p.accent, RIGHT);
                    } else {
                        let t = if s.text == "fps" { "FPS" } else { &s.text };
                        c.text(t, at, y + 4, 125, ht - 5, 18, 700, tone(s.tone), LEFT);
                        at += c.measure(t, 18, 700) + 10;
                    }
                }
            }
            Band::Bars(bars) => {
                c.rect(x, y + 3, width, ht - 5, p.bg_elevated);
                for dy in [ht / 3, 2 * ht / 3, ht - 2] {
                    c.rect(x, y + dy, width, 1, p.border);
                }
                for (i, &(v, t)) in bars.iter().rev().take((width / 3) as usize).enumerate() {
                    if v == 0 {
                        continue;
                    }
                    let h = ((ht - 6) * i32::from(v) / 255).max(1);
                    c.rect(w - x - 2 - i as i32 * 3, y + ht - 2 - h, 2, h, tone(t));
                }
            }
            Band::Meter { parts, mark, thick } => {
                let edge = |n: i32| x + ((n.min(65535) * width + 32767) / 65535);
                let thick = i32::from(*thick);
                c.rect(x, y + 1, width, thick, p.surface_hover);
                let mut at = 0;
                for &(len, color) in parts {
                    let next = at + i32::from(len);
                    c.rect(edge(at), y + 1, edge(next) - edge(at), thick, color);
                    at = next;
                }
                if let Some(m) = mark {
                    c.rect(edge(i32::from(*m)).min(w - x - 2), y, 2, ht, p.fg);
                }
            }
            Band::Rule => c.rect(x, y + ht / 2, width, 1, p.border),
            _ => {
                let section = r.band == Band::Section;
                if section {
                    c.rect(0, y + 2, w, ht - 4, blend(p.bg_elevated, p.accent, 0.05));
                    c.rect(0, y + 2, 4, ht - 4, p.accent);
                }
                let sz = if section { 16 } else { 18 };
                let mut room = width;
                for (idx, s) in r.spans.iter().enumerate().rev() {
                    let weight = if section {
                        700
                    } else if idx == 0 {
                        400
                    } else {
                        600
                    };
                    let align = if idx == 0 { LEFT } else { RIGHT };
                    let size = if c.measure(&s.text, sz, weight) > room {
                        sz - 2
                    } else {
                        sz
                    };
                    c.text(&s.text, x, y, room, ht, size, weight, tone(s.tone), align);
                    room -= c.measure(&s.text, size, weight) + 6;
                }
            }
        }
        y += ht;
    }
}
