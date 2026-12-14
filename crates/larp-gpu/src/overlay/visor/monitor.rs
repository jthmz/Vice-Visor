//! Corner readout. Share the exact row metrics used by DPI fitting.
use super::{Band, CENTER, Canvas, Color, LEFT, Look, Panel, RIGHT, Tone, blend, palette, tone};

// The meter colors are designed for a dark surface. Keep the hue on
// light themes too, but use the theme foreground for most of the ink.
fn ink(t: Tone) -> Color {
    let p = palette();
    match t {
        Tone::Rgb(rgb) if p.bg[1] > 140 => blend(rgb, p.fg, 0.70),
        Tone::Rgb(rgb) => blend(rgb, p.fg, 0.12),
        _ => tone(t),
    }
}

fn ramp(c: &Canvas, x: i32, y: i32, width: i32, ht: i32, start: Color, end: Color) {
    // Bound work per meter. The final edge is the actual measured fill.
    let steps = width.min(32);
    for i in 0..steps {
        let left = width * i / steps;
        let right = width * (i + 1) / steps;
        let mix = i as f32 / (steps - 1).max(1) as f32;
        c.rect(x + left, y, right - left, ht, blend(start, end, mix));
    }
}

// Use the same snapshot the player sees, without polling the helper or
// taking a second telemetry sample. Memory warnings take precedence.
pub(super) fn mascot_face(panel: &Panel) -> u8 {
    let mut face = 0;
    for row in panel.rows.iter().filter(|r| r.band == Band::Section) {
        let Some(badge) = row.spans.get(1) else { continue };
        let label = super::first(row);
        match badge.text.as_str() {
            "Low free RAM" | "Over VRAM budget" if label == "LIVE INSIGHT" => return 3,
            phase if label.starts_with("DUAL GPU  ") => {
                face = match phase {
                    "GPU active" | "GPU faster" => 1,
                    "Sampling" | "Verifying" | "Waiting" => 2,
                    "Mismatch" | "No helper" | "Paused" => 3,
                    _ => 0,
                };
            }
            _ => {}
        }
    }
    face
}

pub(super) fn draw(c: &mut Canvas, panel: &Panel, look: Look, w: i32, h: i32) {
    let p = palette();
    let x = look.margin as i32;
    let width = w - 2 * x;
    let mut y = x;
    let mut section_ink = p.accent;
    ramp(c, 0, 0, w / 2, 3, p.accent, [93, 191, 255]);
    ramp(c, w / 2, 0, w - w / 2, 3, [93, 191, 255], [255, 133, 157]);
    c.rect(0, h - 1, w, 1, p.border_strong);
    for r in &panel.rows {
        let ht = super::super::row_height(&r.band, &look) as i32;
        match &r.band {
            Band::Head => {
                let mut at = x;
                let mut time = None;
                for (i, s) in r.spans.iter().enumerate() {
                    if i == 0 {
                        c.text(&s.text, x, y - 5, 155, ht + 6, 40, 700, p.fg, LEFT);
                        at += c.measure(&s.text, 40, 700) + 12;
                    } else if s.text.ends_with(" ms") {
                        time = Some(s.text.as_str());
                    } else {
                        let t = if s.text == "fps" { "FPS" } else { &s.text };
                        c.text(t, at, y + 4, 125, ht - 5, 18, 700, tone(s.tone), LEFT);
                        at += c.measure(t, 18, 700) + 10;
                    }
                }
                // Keep FPS fixed when frame generation adds a second rate.
                // Reserve the right edge for the mascot only if both fit.
                let mut end = w - x;
                let reserve = time.map_or(0, |t| c.measure(t, 21, 600) + 4);
                if end - at >= 40 + reserve && ht >= 32 {
                    super::mascot::draw(c, end - 32, y + (ht - 32) / 2, 1, mascot_face(panel));
                    end -= 40;
                }
                if let Some(t) = time {
                    c.text(t, at, y, end - at, ht, 21, 600, p.accent, RIGHT);
                }
            }
            Band::Section => {
                let Some(title) = r.spans.first() else {
                    y += ht;
                    continue;
                };
                let accent = if title.tone == Tone::Heading {
                    p.accent
                } else {
                    ink(title.tone)
                };
                let surface = blend(p.bg_elevated, accent, 0.06);
                section_ink = accent;
                c.rect(0, y + 2, w, ht - 4, surface);
                c.rect(0, y + 2, 4, ht - 4, accent);
                let mut room = width;
                if let Some(value) = r.spans.get(1).filter(|v| !v.text.is_empty()) {
                    let badge = (c.measure(&value.text, 16, 700) + 20).min(width / 2);
                    let left = w - x - badge;
                    c.tile(left, y + 4, badge, ht - 8, 6, blend(surface, accent, 0.14));
                    c.text(&value.text, left, y, badge, ht, 16, 700, p.fg, CENTER);
                    room -= badge + 6;
                }
                c.text(&title.text, x, y, room, ht, 17, 700, accent, LEFT);
            }
            Band::Bars(bars) => {
                c.rect(x, y + 3, width, ht - 5, p.bg_elevated);
                for dy in [ht / 3, 2 * ht / 3, ht - 2] {
                    c.rect(x, y + dy, width, 1, p.border);
                }
                if let Some(message) = r.spans.first() {
                    let tag = (c.measure(&message.text, 17, 600) + 28).min(width);
                    c.tile(
                        (w - tag) / 2,
                        y + (ht - 26) / 2,
                        tag,
                        26,
                        7,
                        p.surface_hover,
                    );
                    c.text(
                        &message.text,
                        x,
                        y,
                        width,
                        ht,
                        17,
                        600,
                        ink(message.tone),
                        CENTER,
                    );
                }
                for (i, &(v, t)) in bars.iter().rev().take((width / 3) as usize).enumerate() {
                    if v == 0 {
                        continue;
                    }
                    let h = ((ht - 6) * i32::from(v) / 255).max(1);
                    let left = w - x - 2 - i as i32 * 3;
                    let top = y + ht - 2 - h;
                    let color = tone(t);
                    c.rect(left, top, 2, h, color);
                    if h >= 5 {
                        c.rect(left, top, 2, 2, blend(color, p.fg, 0.48));
                    }
                }
            }
            Band::Meter { parts, mark, thick } => {
                let edge = |n: i32| x + ((n.min(65535) * width + 32767) / 65535);
                let thick = i32::from(*thick);
                c.rect(x, y + 1, width, thick, p.surface_hover);
                let mut at = 0;
                for &(len, color) in parts {
                    let next = at + i32::from(len);
                    let length = edge(next) - edge(at);
                    if thick >= 5 && parts.len() == 1 {
                        ramp(
                            c,
                            edge(at),
                            y + 1,
                            length,
                            thick,
                            blend(color, [85, 157, 255], 0.55),
                            color,
                        );
                    } else {
                        c.rect(edge(at), y + 1, length, thick, color);
                    }
                    at = next;
                }
                if let Some(m) = mark {
                    c.rect(edge(i32::from(*m)).min(w - x - 2), y, 2, ht, p.fg);
                }
            }
            Band::Rule => c.rect(x, y + ht / 2, width, 1, p.border),
            Band::Plain if r.spans.len() == 1 => {
                // A full-width suggestion below its live insight badge.
                let message = &r.spans[0];
                c.rect(0, y - 2, w, ht + 2, blend(p.bg, section_ink, 0.06));
                c.rect(0, y - 2, 4, ht + 2, section_ink);
                c.text(
                    &message.text,
                    x,
                    y - 1,
                    width,
                    ht,
                    17,
                    600,
                    ink(message.tone),
                    LEFT,
                );
            }
            _ => {
                let sz = 18;
                let mut room = width;
                for (idx, s) in r.spans.iter().enumerate().rev() {
                    let weight = if idx == 0 && s.tone == Tone::Dim {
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
                    c.text(&s.text, x, y, room, ht, size, weight, ink(s.tone), align);
                    room -= c.measure(&s.text, size, weight) + 6;
                }
            }
        }
        y += ht;
    }
}
