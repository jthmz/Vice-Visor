//! F10 keeps its plain text binding legend in the first span. The hidden
//! device hint travels with the same frame, so a controller handoff cannot
//! switch the header while leaving last frame's button labels underneath.
use super::{CENTER, Canvas, Color, LEFT, Row, Style, art, blend};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Prompts {
    Keyboard,
    Xbox,
    PlayStation,
}

impl Prompts {
    pub fn from_row(row: &Row) -> Self {
        match row
            .spans
            .iter()
            .find(|s| s.column == 110)
            .map(|s| s.text.as_str())
        {
            Some("xbox") => Self::Xbox,
            Some("playstation") => Self::PlayStation,
            _ => Self::Keyboard,
        }
    }

    pub fn header(self, c: &mut Canvas, style: Style) {
        // Wider caps for named buttons, keeping both legends clear of the skyline.
        let [(view, vw, vx), (close, cw, cx)] = match self {
            Self::Keyboard => [("F9", 42, 698), ("F10", 42, 842)],
            Self::Xbox => [("View", 53, 674), ("Menu", 58, 826)],
            Self::PlayStation => [("Create", 66, 648), ("Options", 72, 812)],
        };
        for (key, w, x, label) in [(view, vw, vx, "Live stats"), (close, cw, cx, "Close")] {
            art::cap(c, style, x, 28, w, 27, [58, 62, 104]);
            c.text(key, x, 28, w, 27, 15, 700, [234, 238, 255], CENTER);
            c.text(label, x + w + 9, 29, 86, 28, 16, 600, [223, 229, 248], LEFT);
        }
    }

    pub fn name(self, key: &str) -> &str {
        if self != Self::PlayStation {
            return key;
        }
        match key {
            "LB/RB" => "L1/R1",
            "LT/RT" => "L2/R2",
            "LB" => "L1",
            "RB" => "R1",
            "LT" => "L2",
            "RT" => "R2",
            "LS" => "L3",
            "RS" => "R3",
            "Menu" => "Options",
            "View" => "Create",
            _ => key,
        }
    }

    pub fn face(self, key: &str) -> Option<Color> {
        Some(match (self, key) {
            (Self::Xbox, "A") => [119, 244, 146],
            (Self::Xbox, "X") | (Self::PlayStation, "A") => [109, 192, 255],
            (Self::Xbox | Self::PlayStation, "B") => [255, 119, 117],
            (Self::Xbox, "Y") => [255, 216, 91],
            (Self::PlayStation, "X") => [255, 153, 223],
            (Self::PlayStation, "Y") => [92, 243, 199],
            _ => return None,
        })
    }

    pub fn badge(self, c: &mut Canvas, key: &str, color: Color, x: i32, y: i32) {
        let ink = [12, 17, 34];
        let dim = blend(ink, color, 0.38);
        c.glow(x, y, 30, 30, 15, 7, color, 0.16);
        c.fill(x, y, 30, 30, 15, blend(ink, color, 0.21), ink);
        c.ring(x, y, 30, 30, 15, color, dim);
        if self == Self::Xbox {
            c.text(key, x, y, 30, 29, 18, 700, color, CENTER);
            return;
        }
        // Draw the PlayStation shapes directly. No symbol fonts required.
        let (u, v) = (x + 15, y + 15);
        match key {
            "A" => {
                c.stroke((u - 6, v - 6), (u + 6, v + 6), 3, color);
                c.stroke((u - 6, v + 6), (u + 6, v - 6), 3, color);
            }
            "B" => {
                c.oval(u, v, 8, 8, color);
                c.oval(u, v, 5, 5, ink);
            }
            "X" => {
                c.rect(u - 7, v - 7, 14, 14, color);
                c.rect(u - 5, v - 5, 10, 10, ink);
            }
            "Y" => {
                c.poly([(u, v - 9), (u + 9, v + 6), (u - 9, v + 6)], color);
                c.poly([(u, v - 4), (u + 5, v + 4), (u - 5, v + 4)], ink);
            }
            _ => unreachable!(),
        }
    }
}
