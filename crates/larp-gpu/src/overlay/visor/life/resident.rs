//! A local 40 x 72 pixel dressing room. Draw the same art at three scales
//! for the street, full-length mirror and close-up. No model files needed.
use super::{BLUE, COLORS, Canvas, Color, GOLD, INK, IVORY, MINT, PINK, blend};

const SKINS: [Color; 6] = [
    [255, 214, 177],
    [238, 163, 120],
    [215, 131, 86],
    [169, 93, 70],
    [121, 62, 53],
    [83, 45, 49],
];
const HAIR: [Color; 6] = [
    [52, 32, 76],
    [121, 63, 58],
    [252, 181, 67],
    [212, 62, 56],
    [206, 208, 232],
    [242, 70, 165],
];
const EYES: [Color; 4] = [
    [144, 83, 45],
    [69, 191, 120],
    [56, 143, 227],
    [148, 166, 187],
];

#[test]
fn life_postcards_every_style_option_changes_pixels() {
    for (column, count) in [
        (115, 6),
        (118, 3),
        (119, 6),
        (120, 5),
        (121, 6),
        (122, 4),
        (123, 4),
        (124, 3),
        (125, 4),
        (126, 3),
    ] {
        let mut variations = std::collections::HashSet::new();
        for index in 0..count {
            let resident = Resident::new(|n| (n == column).then_some(index));
            assert!(
                variations.insert(resident.pixels),
                "field {column}, choice {index}"
            );
        }
    }
}

pub(super) struct Resident {
    pixels: [[Option<Color>; 40]; 72],
    pub shirt: Color,
    pub swatches: [Color; 3],
}

impl Resident {
    pub fn new(read: impl Fn(u16) -> Option<usize>) -> Self {
        let field = |n, max| read(n).unwrap_or(0).min(max);
        let shirt = COLORS[field(115, 5)];
        let width = field(118, 2) as i32;
        let skin = SKINS[field(119, 5)];
        let cut = field(120, 4);
        let hair = HAIR[field(121, 5)];
        let eyes = EYES[field(125, 3)];
        let mut art = Self {
            pixels: [[None; 40]; 72],
            shirt,
            swatches: [hair, eyes, shirt],
        };
        art.back_hair(cut, hair);
        art.legs(width, skin, field(124, 2));
        art.top(width, skin, field(122, 3));
        art.face(skin, eyes, field(126, 2));
        art.fringe(cut, hair);
        art.accessory(field(123, 3));
        art
    }

    pub fn draw(&self, c: &Canvas, left: i32, top: i32, scale: i32, close: bool) {
        let (from, to, height) = if close { (5, 36, 31) } else { (0, 40, 72) };
        for (y, row) in self.pixels[..height].iter().enumerate() {
            let mut x = from;
            while x < to {
                let start = x;
                x += 1;
                while x < to && row[x] == row[start] {
                    x += 1;
                }
                if let Some(tint) = row[start] {
                    c.rect(
                        left + (start - from) as i32 * scale,
                        top + y as i32 * scale,
                        (x - start) as i32 * scale,
                        scale,
                        tint,
                    );
                }
            }
        }
    }

    fn block(&mut self, x: i32, y: i32, w: i32, h: i32, tint: Color) {
        for row in &mut self.pixels[y as usize..(y + h) as usize] {
            row[x as usize..(x + w) as usize].fill(Some(tint));
        }
    }

    fn round(&mut self, x: i32, y: i32, rx: i32, ry: i32, tint: Color) {
        for dy in -ry..=ry {
            let dx = (rx as f32 * (1.0 - (dy as f32 / ry as f32).powi(2)).sqrt()).round() as i32;
            self.block(x - dx, y + dy, 2 * dx + 1, 1, tint);
        }
    }

    fn legs(&mut self, width: i32, skin: Color, style: usize) {
        let cloth = [BLUE, [118, 94, 178], [49, 39, 74]][style];
        let edge = blend(cloth, IVORY, 0.28);
        self.block(12 - width, 43, 17 + 2 * width, 7, INK);
        self.block(13 - width, 44, 15 + 2 * width, 5, cloth);
        for side in [-1, 1] {
            for y in 46..66 {
                let offset = (y - 46) / 6;
                let center = 20 + side * (4 + offset + width / 2);
                let r = 4 - i32::from(y >= 56) + width / 2;
                let leg = if style == 1 && y >= 54 { skin } else { cloth };
                self.block(center - r, y, 2 * r + 1, 1, INK);
                self.block(center - r + 1, y, 2 * r - 1, 1, leg);
                self.block(center - r + 1, y, 1, 1, blend(leg, INK, 0.38));
                self.block(center + r - 1, y, 1, 1, blend(leg, IVORY, 0.23));
                if style == 2 {
                    self.block(center, y, 1, 1, edge);
                }
                if style == 0 && (y == 55 || y == 57) {
                    self.block(center - 1, y, 3, 1, edge);
                }
                if style == 1 && y == 53 {
                    self.block(center - r, y, 2 * r + 1, 1, IVORY);
                }
                if style == 1 && y >= 62 {
                    self.block(
                        center - r + 1,
                        y,
                        2 * r - 1,
                        1,
                        if y == 63 { self.shirt } else { IVORY },
                    );
                }
            }
            let shoe = 20 + side * (8 + width / 2);
            self.block(shoe - 4, 65, 9, 5, INK);
            self.block(shoe - 5, 67, 11, 4, INK);
            self.block(shoe - 3, 66, 7, 2, self.shirt);
            self.block(shoe - 4, 68, 9, 2, IVORY);
            self.block(shoe - 1, 66, 3, 2, IVORY);
            self.block(shoe + side * 3, 68, 1, 1, self.shirt);
            self.block(shoe - 4, 69, 9, 1, blend(IVORY, BLUE, 0.35));
        }
    }

    fn top(&mut self, width: i32, skin: Color, style: usize) {
        let shade = blend(self.shirt, INK, 0.42);
        let glint = blend(self.shirt, IVORY, 0.55);
        let tan = blend(skin, INK, 0.30);
        let shoulders = 9 + width * 2;
        let jacket = matches!(style, 1 | 3);
        self.block(14, 25, 13, 1, INK);
        self.block(20 - shoulders, 26, 2 * shoulders + 1, 1, INK);
        self.block(18 - shoulders, 27, 2 * shoulders + 5, 1, INK);
        for side in [-1, 1] {
            // Hands and sleeves. A relaxed stagger puts the right thumb at the pocket.
            for y in 28..47 {
                let shift = (y - 28).min(5) / 2 - (y - 34).max(0) / 3;
                let center = 20 + side * (shoulders + shift);
                let sleeve = jacket || (style == 0 && y < 34);
                let col = if sleeve {
                    if style == 1 { IVORY } else { self.shirt }
                } else {
                    skin
                };
                self.block(center - 3, y, 7, 1, INK);
                self.block(center - 2, y, 5, 1, col);
                self.block(center - 2, y, 1, 1, blend(col, INK, 0.37));
                self.block(center + 2, y, 1, 1, blend(col, IVORY, 0.42));
                if y == 36 || y == 38 {
                    self.block(center - 1, y, 2, 1, blend(col, INK, 0.22));
                }
                if (style == 0 && y == 33) || (jacket && y == 45) {
                    self.block(center - 2, y, 5, 1, shade);
                }
            }
            let hand = 20 + side * (shoulders - 2);
            self.block(hand - 2, 47, 5, 4, INK);
            self.block(hand - 1, 47, 3, 3, tan);
            self.block(hand, 47, 2, 2, skin);
            if side == -1 {
                self.block(hand - 2, 46, 5, 1, GOLD);
            }
        }
        // Shirt contour and collar.
        for y in 26..46 {
            let r = if y == 26 {
                7
            } else if y < 30 {
                shoulders
            } else {
                7 + width + (34 - y).max(0) / 2
            };
            self.block(20 - r, y, 2 * r + 1, 1, INK);
            self.block(21 - r, y, 2 * r - 1, 1, self.shirt);
            self.block(21 - r, y, 2, 1, shade);
            self.block(19 + r, y, 1, 1, glint);
        }
        self.block(16, 23, 9, 5, INK);
        self.block(17, 23, 7, 5, tan);
        self.block(18, 27, 5, 2, skin);
        if jacket {
            self.block(18, 29, 5, 15, IVORY);
            self.block(17, 30, 1, 14, shade);
            self.block(23, 30, 1, 14, shade);
            for i in 0..5 {
                self.block(13 + i, 27 + i, 2, 1, glint);
                self.block(26 - i, 27 + i, 2, 1, glint);
            }
            for (dx, dy) in [(13, 38), (14, 39), (25, 39), (26, 38)] {
                self.block(dx, dy, 2, 1, shade);
            }
            if style == 1 {
                self.block(24, 32, 4, 4, INK);
                self.block(25, 32, 2, 3, GOLD);
                self.block(12 - width, 43, 17 + 2 * width, 1, IVORY);
            } else {
                self.block(20, 30, 1, 8, INK);
                self.block(19, 31, 3, 2, INK);
                self.block(24, 35, 3, 1, IVORY);
                self.block(16, 39, 1, 1, GOLD);
            }
        } else if style == 2 {
            for side in [-1, 1] {
                self.block(20 + side * 6, 27, 2, 7, IVORY);
                self.block(20 + side * 5, 33, 1, 2, IVORY);
            }
            self.block(17, 29, 7, 3, skin);
            self.block(18, 32, 5, 1, skin);
            self.block(18, 33, 5, 1, IVORY);
            self.block(14, 39, 13, 2, shade);
        } else {
            self.block(17, 29, 7, 1, shade);
            for i in 0..4 {
                self.block(16 + i, 34 + i, 2, 1, IVORY);
                self.block(23 - i, 34 + i, 2, 1, IVORY);
            }
        }
        self.block(13 - width, 45, 15 + 2 * width, 1, INK);
    }

    fn back_hair(&mut self, cut: usize, hair: Color) {
        let shadow = blend(hair, INK, 0.52);
        self.round(20, 13, 11, 10, INK);
        self.round(20, 12, 10, 9, shadow);
        if cut == 1 || cut == 2 {
            self.block(8, 12, 25, 13, INK);
            self.block(9, 13, 23, 11, hair);
            if cut == 2 {
                for x in [9, 30] {
                    for (k, y) in [(1, 16), (0, 21), (1, 26), (0, 30)] {
                        self.round(x + k, y, 4, 4, INK);
                        self.round(x + k, y, 3, 3, shadow);
                        self.block(x + k - 2, y, 1, 2, hair);
                    }
                }
            }
        }
        if cut == 3 {
            self.round(10, 9, 6, 6, INK);
            self.round(10, 9, 5, 5, hair);
            for y in 11i32..27 {
                let x = 7 + (y - 15).abs() / 3;
                self.block(x - 2, y, 5, 1, INK);
                self.block(x - 1, y, 3, 1, shadow);
            }
            self.block(9, 6, 3, 4, self.shirt);
        }
        if cut == 4 {
            for (x, y) in [
                (10, 11),
                (12, 7),
                (17, 5),
                (22, 5),
                (27, 6),
                (31, 10),
                (31, 14),
                (9, 16),
            ] {
                self.round(x, y, 5, 5, INK);
                self.round(x, y, 4, 4, hair);
                self.block(x - 2, y - 2, 3, 1, blend(hair, IVORY, 0.34));
            }
        }
    }

    fn face(&mut self, skin: Color, eyes: Color, detail: usize) {
        let tan = blend(skin, [96, 24, 52], 0.43);
        let cheek = blend(skin, PINK, 0.28);
        let light = blend(skin, IVORY, 0.35);
        for (dy, r) in [6, 7, 8, 9, 9, 9, 9, 9, 9, 9, 9, 8, 8, 7, 6, 5, 4, 3]
            .into_iter()
            .enumerate()
        {
            let y = 8 + dy as i32;
            self.block(21 - r, y, 2 * r + 1, 1, INK);
            self.block(22 - r, y, 2 * r - 1, 1, skin);
            self.block(22 - r, y, 2, 1, tan);
            self.block(20 + r, y, 1, 1, light);
        }
        self.block(11, 15, 3, 5, INK);
        self.block(12, 16, 2, 3, skin);
        self.block(12, 17, 1, 1, tan);
        for x in [16, 24] {
            self.block(x, 13, 4, 1, INK);
            self.block(x, 15, 4, 1, INK);
            self.block(x, 16, 4, 2, IVORY);
            self.block(x + 1, 16, 2, 2, eyes);
            self.block(x + 2, 16, 1, 1, INK);
            self.block(x + 1, 16, 1, 1, IVORY);
            self.block(x, 19, 4, 1, cheek);
            if detail == 1 {
                self.block(x, 19, 1, 1, INK);
                self.block(x + 2, 18, 1, 1, INK);
                self.block(x + 3, 20, 1, 1, INK);
            }
        }
        self.block(22, 17, 1, 3, tan);
        self.block(23, 19, 1, 1, light);
        self.block(20, 22, 5, 1, INK);
        self.block(24, 21, 1, 1, INK);
        if detail == 2 {
            self.block(19, 21, 6, 1, [184, 30, 77]);
            self.block(20, 22, 4, 1, PINK);
            self.block(22, 22, 1, 1, IVORY);
        }
    }

    fn fringe(&mut self, cut: usize, hair: Color) {
        let sheen = blend(hair, IVORY, 0.37);
        let low = blend(hair, INK, 0.41);
        self.round(20, 8, 10, 5, hair);
        self.block(16, 3, 9, 1, hair);
        self.block(17, 3, 6, 1, sheen);
        for x in 11i32..31 {
            let end = match cut {
                0 => 10 + (x % 3) / 2,
                1 => 11 + (x - 22).abs() / 6,
                2 => 9 + (x - 25).abs() / 3,
                3 => 8 + (x - 22).abs() / 2,
                _ => 11 + (x % 4) / 2,
            };
            self.block(x, 8, 1, end - 7, hair);
            self.block(x, end, 1, 1, low);
            if (x % 5) != 0 {
                self.block(x, 5 + (x - 20).abs() / 4, 1, 1, sheen);
            }
        }
        if cut == 0 {
            self.block(26, 3, 3, 4, hair);
            self.block(27, 3, 2, 1, sheen);
            self.block(11, 12, 3, 1, sheen);
        }
        if cut == 1 || cut == 2 {
            self.block(10, 10, 3, 6, hair);
            self.block(30, 12, 2, 9, hair);
            self.block(30, 14, 1, 3, sheen);
        }
        if cut == 2 {
            for i in 0..5 {
                self.block(17 + i, 13 - i, 2, 1, hair);
            }
        }
        if cut == 4 {
            for x in [11, 15, 19, 23, 27, 31] {
                self.round(x, 10, 2, 2, hair);
                self.block(x - 1, 9, 2, 1, sheen);
            }
        }
    }

    fn accessory(&mut self, choice: usize) {
        match choice {
            1 => {
                self.block(12, 14, 18, 2, INK);
                for x in [15, 24] {
                    self.block(x, 15, 6, 3, INK);
                    self.block(x + 1, 18, 4, 1, INK);
                    self.block(x + 1, 15, 4, 1, BLUE);
                    self.block(x + 2, 15, 2, 1, MINT);
                    self.block(x + 1, 16, 1, 1, IVORY);
                }
            }
            2 => {
                for x in [12, 30] {
                    self.block(x - 1, 19, 3, 4, GOLD);
                    self.block(x, 20, 1, 2, INK);
                    self.block(x - 1, 19, 1, 1, IVORY);
                }
            }
            3 => {
                self.block(11, 13, 21, 5, INK);
                self.block(14, 18, 15, 1, INK);
                self.block(14, 14, 17, 3, BLUE);
                self.block(15, 15, 15, 1, MINT);
                self.block(24, 15, 4, 1, IVORY);
                self.block(12, 14, 1, 3, PINK);
            }
            _ => {}
        }
    }
}
