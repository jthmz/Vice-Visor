//! Illustrated postcards for the Life inspector. All state comes from the
//! active panel. No timers, disk access or independent rendering loop.
mod realty;
mod resident;
use super::{
    CENTER, Canvas, Color, LEFT, Menu, RIGHT, Style, WRAP, art, blend, first, icons::Icon, selected,
};
use resident::Resident;

const PINK: Color = [255, 94, 169];
const MINT: Color = [80, 246, 227];
const GOLD: Color = [255, 200, 101];
const IVORY: Color = [255, 244, 225];
const INK: Color = [27, 17, 56];
const BLUE: Color = [58, 50, 116];
const COLORS: [Color; 6] = [PINK, MINT, GOLD, [177, 138, 255], [76, 167, 255], IVORY];

pub(super) fn icon(c: &Canvas, label: &str, y: i32, fg: Color, bg: Color) {
    let line = |a, b, d, e| c.stroke((42 + a, y + b), (42 + d, y + e), 2, fg);
    let basic = |kind| super::icons::draw(c, kind, 42, y, 1, fg, bg);
    match label {
        "House party" | "Trait" => basic(Icon::Star),
        "Sunset Courts" | "Marina Lofts" | "Palma House" | "Homes" => basic(Icon::Place),
        "Walk-in homes" | "Move to a new home" => {
            line(-10, 0, 0, -9);
            line(0, -9, 10, 0);
            c.rect(35, y, 14, 8, fg);
            c.rect(40, y + 2, 5, 6, bg);
        }
        "Career" | "Start shift" | "Finish shift" | "Take a breather" => basic(Icon::Bolt),
        "Sleep until morning" => basic(Icon::Clock),
        "Grab a bite" | "Upgrade kitchen" => basic(Icon::Plus),
        "Signature color" | "Hair color" | "Skin tone" => basic(Icon::Paint),
        "Home decor" => basic(Icon::Box),
        "Dream Garage" | "Night driver" => basic(Icon::Car),
        "Save character" => basic(Icon::Check),
        "Build" => basic(Icon::Ruler),
        "Face" => {
            c.oval(42, y, 8, 8, fg);
            for x in [39, 45] {
                c.rect(x, y - 3, 2, 2, bg);
            }
            c.rect(39, y + 2, 7, 2, bg);
        }
        "Eyes" => {
            c.oval(42, y, 9, 5, fg);
            c.oval(42, y, 4, 4, bg);
            c.oval(42, y, 2, 2, fg);
        }
        "Accessories" => {
            c.tile(32, y - 4, 20, 7, 2, fg);
            c.rect(35, y - 2, 14, 2, bg);
            c.rect(37, y + 3, 10, 1, fg);
        }
        "Random outfit" => {
            c.tile(33, y - 9, 18, 18, 4, fg);
            for (dx, dy) in [(-5, -5), (5, -5), (0, 0), (-5, 5), (5, 5)] {
                c.oval(42 + dx, y + dy, 2, 2, bg);
            }
        }
        "Change clothes" | "Wardrobe" | "3D fitting room" | "Top" => {
            c.poly(
                [
                    (32, y - 4),
                    (38, y - 8),
                    (42, y - 5),
                    (46, y - 8),
                    (52, y - 4),
                    (49, y + 1),
                    (47, y),
                    (47, y + 8),
                    (37, y + 8),
                    (37, y),
                    (35, y + 1),
                ],
                fg,
            );
        }
        "Bottoms" => {
            c.poly(
                [
                    (36, y - 8),
                    (48, y - 8),
                    (49, y + 8),
                    (44, y + 8),
                    (42, y - 2),
                    (40, y + 8),
                    (35, y + 8),
                ],
                fg,
            );
            c.rect(37, y - 6, 10, 1, bg);
        }
        "Hair" => {
            for x in [37, 47] {
                c.oval(x, y + 5, 3, 3, fg);
                c.oval(x, y + 5, 1, 1, bg);
            }
            line(-4, 4, 6, -8);
            line(4, 4, -6, -8);
        }
        "Shuffle look" => {
            c.tile(34, y - 8, 16, 16, 3, fg);
            for (x, h) in [(38, -4), (46, -4), (42, 0), (38, 4), (46, 4)] {
                c.oval(x, y + h, 1, 1, bg);
            }
        }
        _ => basic(Icon::Person),
    }
}

pub(super) fn draw(menu: &Menu<'_>, c: &mut Canvas, style: Style) -> bool {
    let read = |column| {
        menu.intro
            .spans
            .iter()
            .find(|s| s.column == column)?
            .text
            .parse::<usize>()
            .ok()
    };
    let Some(row) = menu.rows.iter().find(|r| selected(r)) else {
        return false;
    };
    let [
        Some(energy),
        Some(food),
        Some(social),
        Some(home),
        Some(_),
        Some(owned),
    ] = [111, 112, 113, 114, 115, 116].map(read)
    else {
        return false;
    };
    let p = style.p;
    let avatar = Resident::new(read);
    let creator = read(117) == Some(1);
    c.glow(620, 146, 314, 391, 12, 18, avatar.shirt, 0.15);
    art::card(c, style, 620, 146, 314, 391, 12, p.bg_elevated);
    if creator {
        let clear =
            matches!(read(123), Some(1 | 3)) && first(row).to_ascii_lowercase().contains("eye");
        let face = clear.then(|| Resident::new(|n| if n == 123 { Some(0) } else { read(n) }));
        mirrors(
            c,
            style,
            &avatar,
            face.as_ref().unwrap_or(&avatar),
            avatar.swatches,
        );
    } else if matches!(first(row), "Change clothes" | "Random outfit") {
        wardrobe(c, &avatar);
        meters(c, style, energy, food, social);
    } else {
        realty::draw(menu, c, style);
        postcard(c, home.min(2), &avatar, owned == 1);
        meters(c, style, energy, food, social);
    }
    c.ring(620, 146, 314, 391, 12, style.wordmark(), style.dusk);
    let field = |column| {
        row.spans
            .iter()
            .find(|s| s.column == column)
            .map_or("", |s| s.text.as_str())
    };
    let title = first(row);
    let size = (15..=23)
        .rev()
        .find(|&n| c.measure(title, n, 700) <= 282)
        .unwrap_or(15);
    let y = if creator { 378 } else { 354 };
    c.text(title, 636, y, 282, 32, size, 700, p.fg, LEFT);
    let help = menu
        .details
        .iter()
        .take(if menu.extra() { 3 } else { 2 })
        .map(first)
        .collect::<Vec<_>>()
        .join(" ");
    let help = help.trim();
    let top = y + 36;
    let room = 478 - top;
    let font = (13..=16)
        .rev()
        .find(|&n| c.wrapped_height(help, 282, n) <= room)
        .unwrap_or(13);
    if c.wrapped_height(help, 282, font) > room {
        // The active list row already includes the action and price.
        c.text(help, 636, top, 282, 525 - top, 13, 400, p.fg_muted, WRAP);
    } else {
        c.text(help, 636, top, 282, room, font, 400, p.fg_muted, WRAP);
        let action = field(60).to_uppercase();
        let value = field(34);
        let tag = (c.measure(&action, 13, 700) + 8).min(116);
        let width = 258 - tag;
        art::card(c, style, 636, 483, 282, 39, 7, p.surface);
        c.text(
            &action,
            648,
            483,
            tag,
            39,
            13,
            700,
            if action.ends_with('?') {
                p.warn
            } else {
                p.accent
            },
            LEFT,
        );
        let size = (12..=16)
            .rev()
            .find(|&n| c.measure(value, n, 600) <= width)
            .unwrap_or(12);
        c.text(value, 648 + tag, 483, width, 39, size, 600, p.fg, RIGHT);
    }
    true
}

fn meters(c: &mut Canvas, style: Style, energy: usize, food: usize, social: usize) {
    let p = style.p;
    for (x, name, value, color) in [
        (636, "Energy", energy, MINT),
        (734, "Food", food, GOLD),
        (832, "Social", social, PINK),
    ] {
        let value = value.min(100) as i32;
        let color = if p.bg == [0; 3] { p.accent } else { color };
        c.text(name, x, 311, 56, 23, 14, 600, p.fg, LEFT);
        c.text(
            &value.to_string(),
            x + 54,
            311,
            32,
            23,
            14,
            700,
            color,
            RIGHT,
        );
        c.tile(x, 337, 86, 7, 3, blend(p.bg_elevated, p.fg, 0.18));
        let width = (value * 86 + 50) / 100;
        if width > 0 {
            c.tile(x, 337, width, 7, 3, color);
        }
    }
}

// A 150 x 76 pixel strip at 2x. The postcard is independent of the
// selected theme so the homes keep their identities in contrast mode.
struct Street<'a>(&'a Canvas);
impl Street<'_> {
    fn block(&self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        self.0.rect(627 + 2 * x, 153 + 2 * y, 2 * w, 2 * h, color);
    }

    fn skyline(&self, home: usize) {
        let (night, horizon, sea) = [
            ([113, 52, 156], [255, 141, 119], [41, 167, 190]),
            ([51, 65, 152], [240, 123, 163], [57, 100, 168]),
            ([37, 28, 91], [195, 77, 154], [35, 69, 132]),
        ][home];
        self.0.fill(627, 153, 300, 112, 0, night, horizon);
        let b = |x, y, w, h, col| self.block(x, y, w, h, col);
        for (x, y) in [
            (6, 20),
            (21, 5),
            (38, 12),
            (47, 5),
            (70, 12),
            (83, 6),
            (141, 24),
        ] {
            b(x, y, 1, 1, IVORY);
            if x % 2 == 0 {
                b(x - 1, y, 3, 1, IVORY);
                b(x, y - 1, 1, 3, IVORY);
            }
        }
        // Bright, banded solar disc with progressively wider gaps.
        for row in -17..=17 {
            if matches!(row, 0 | 4 | 8 | 9 | 13..=15) {
                continue;
            }
            let dx = ((289 - row * row) as f32).sqrt() as i32;
            b(
                52 - dx,
                33 + row,
                dx * 2 + 1,
                1,
                blend(IVORY, GOLD, (row + 17) as f32 / 34.),
            );
        }
        for (x, y, w) in [
            (4, 14, 18),
            (29, 22, 12),
            (34, 24, 13),
            (62, 30, 14),
            (85, 14, 25),
            (110, 17, 22),
        ] {
            b(x, y, w, 1, blend(horizon, IVORY, 0.34));
        }
        // Backlit towers behind the seawall.
        for x in (0..150).step_by(6) {
            let h = 4 + (x * 19) % 13;
            let wall = blend(BLUE, horizon, if x % 4 == 0 { 0.27 } else { 0.46 });
            b(x, 56 - h, 6, h, wall);
            b(x, 56 - h, 1, h, horizon);
            for n in 0..h / 4 {
                b(x + 2, 57 - h + n * 4, 2, 1, GOLD);
            }
        }
        b(0, 55, 150, 1, IVORY);
        b(0, 56, 150, 14, sea);
        for i in 0..26 {
            b(
                (27 * i) % 138,
                57 + (7 * i) % 11,
                3 + i % 7,
                1,
                blend(sea, MINT, 0.6),
            );
        }
        for (x, y, w) in [
            (43, 56, 17),
            (47, 57, 9),
            (49, 59, 10),
            (44, 62, 9),
            (50, 64, 6),
        ] {
            b(x, y, w, 1, GOLD);
        }
        b(0, 69, 150, 7, BLUE);
        b(0, 69, 150, 1, PINK);
        b(0, 71, 150, 1, INK);
    }

    fn palm(&self, x: i32, y: i32, flip: i32) {
        for i in y..56 {
            let lean = flip * (i - y) * (i - y) / 200;
            self.block(x - lean, i, 3, 1, INK);
        }
        // Hand-cut fan with serrated leaf tips.
        for side in [1, -1] {
            for i in 0..14 {
                let u = x + 1 + i * side;
                let lift = (i - 7) * (i - 7) / 8;
                self.block(u, y - 6 + lift, 1, 2 + i % 2, INK);
                self.block(u, y - 1 + lift / 2, 1, 2 + i % 3, INK);
                if i < 9 {
                    self.block(u, y + i * i / 6, 1, 3, INK);
                }
            }
        }
        for i in 0..7 {
            self.block(x + i * flip / 2, y - i, 2, 2, INK);
        }
    }

    fn courts(&self) {
        let b = |x, y, w, h, col| self.block(x, y, w, h, col);
        let stucco = [255, 168, 154];
        b(79, 17, 30, 38, PINK);
        b(83, 16, 22, 3, stucco);
        b(70, 26, 68, 30, BLUE);
        for y in [26, 40] {
            b(68, y, 72, 3, stucco);
            b(68, y, 72, 1, IVORY);
            for x in [72, 88, 104, 120] {
                b(x, y + 3, 5, 11, [127, 67, 140]);
                b(x + 1, y + 5, 1, 3, MINT);
                b(x + 6, y + 4, 9, 6, INK);
                b(
                    x + 7,
                    y + 5,
                    7,
                    4,
                    if x == 104 || (x == 72 && y == 26) {
                        GOLD
                    } else {
                        MINT
                    },
                );
                b(x + 9, y + 5, 1, 4, BLUE);
                b(x + 13, y + 5, 1, 4, IVORY);
            }
            b(70, y + 11, 68, 1, PINK);
            for x in (70..138).step_by(4) {
                b(x, y + 12, 1, 2, PINK);
            }
        }
        b(66, 54, 76, 4, INK);
        b(66, 54, 76, 1, MINT);
        // Pool coping and ladder.
        b(72, 59, 70, 7, IVORY);
        b(74, 60, 66, 5, [45, 181, 203]);
        for x in [77, 89, 106, 121] {
            b(x, 61 + x % 3, 9, 1, MINT);
        }
        for x in [112, 117] {
            b(x, 56, 1, 6, INK);
            b(x, 56, 3, 1, INK);
        }
    }

    fn lofts(&self) {
        let b = |x, y, w, h, col| self.block(x, y, w, h, col);
        // Converted boat shed, steel transoms and dock.
        b(78, 31, 54, 25, [139, 64, 113]);
        for x in (78..132).step_by(3) {
            b(x, 32, 1, 23, [185, 80, 113]);
        }
        for i in 0..15 {
            b(104 - 2 * i, 16 + i, 2 + 4 * i, 2, BLUE);
            b(103 - 2 * i, 16 + i, 3, 1, MINT);
            b(104 + 2 * i, 16 + i, 3, 1, PINK);
        }
        b(102, 23, 6, 6, INK);
        b(103, 24, 4, 4, GOLD);
        b(76, 31, 58, 2, INK);
        for x in [81, 98, 115] {
            b(x, 34, 14, 21, INK);
            for i in 0..3 {
                for j in 0..4 {
                    let color = if x == 98 { MINT } else { GOLD };
                    b(
                        x + 1 + 4 * i,
                        35 + j * 5,
                        3,
                        4,
                        blend(color, PINK, 0.1 * j as f32),
                    );
                }
            }
        }
        b(71, 55, 65, 4, INK);
        b(71, 55, 65, 1, GOLD);
        for x in [72, 89, 118, 133] {
            b(x, 53, 2, 11, INK);
            b(x, 53, 2, 1, IVORY);
            b(x - 1, 65, 4, 1, MINT);
        }
        // A little day sailer moored to the far side.
        b(61, 37, 1, 21, BLUE);
        for i in 0..14 {
            b(60 - i / 2, 39 + i, 1 + i / 2, 1, IVORY);
        }
        b(62, 37, 5, 2, PINK);
        b(52, 57, 16, 2, INK);
        b(54, 59, 12, 1, INK);
    }

    fn palma(&self) {
        let b = |x, y, w, h, col| self.block(x, y, w, h, col);
        // Staggered glass cantilevers above a lit infinity pool.
        b(77, 21, 45, 36, INK);
        b(114, 26, 18, 30, BLUE);
        for (x, y, w) in [(74, 19, 54), (62, 35, 76)] {
            b(x, y, w, 3, IVORY);
            b(x, y + 3, w, 1, PINK);
            b(x + 3, y + 4, w - 7, 12, INK);
            for k in 0..(w - 8) / 7 {
                let tint = if (k + y) % 4 < 2 { MINT } else { GOLD };
                let a = x + 4 + k * 7;
                b(a, y + 5, 6, 11, blend(BLUE, tint, 0.67));
                b(a, y + 6, 6, 1, tint);
                b(a, y + 7, 1, 9, IVORY);
                b(a + 3, y + 11, 3, 5, BLUE);
            }
            b(x + 2, y + 14, w - 4, 1, IVORY);
        }
        b(59, 51, 84, 5, IVORY);
        b(62, 52, 78, 2, PINK);
        b(60, 56, 83, 9, MINT);
        b(60, 57, 83, 7, [54, 166, 191]);
        for x in [75, 100, 115, 120, 136] {
            b(x - 4, 58 + x % 5, 9, 1, MINT);
        }
        b(60, 65, 83, 3, INK);
        self.palm(82, 13, 1);
    }
}
// Standing mirror and cropped ID portrait share the same pixels. An eye
// color check peeks behind sunglasses without changing the selected outfit.
fn mirrors(
    c: &mut Canvas,
    style: Style,
    resident: &Resident,
    head: &Resident,
    swatches: [Color; 3],
) {
    let top = blend(BLUE, resident.shirt, 0.10);
    let base = blend(INK, resident.shirt, 0.19);
    c.fill(627, 153, 300, 220, 0, top, base);
    c.fill(627, 154, 138, 162, 0, style.sky, style.dusk);
    for y in -50..=50 {
        if y > 0 && y % 6 < 2 {
            continue;
        }
        let w = ((2500 - y * y) as f32).sqrt() as i32;
        c.rect(
            696 - w,
            249 + y,
            2 * w,
            1,
            blend(IVORY, GOLD, (y + 50) as f32 / 100.),
        );
    }
    for (x, y) in [(640, 210), (751, 238), (738, 177), (650, 278), (633, 170)] {
        c.rect(x - 3, y, 7, 1, IVORY);
        c.rect(x, y - 3, 1, 7, IVORY);
    }
    c.fill(627, 316, 138, 57, 0, blend(INK, PINK, 0.36), INK);
    for y in [317, 320, 326, 336, 351, 371] {
        c.rect(627, y, 138, 1, blend(PINK, INK, 0.55));
    }
    for i in -2..=2 {
        c.stroke(
            (696 + 6 * i, 316),
            (696 + 32 * i, 372),
            2,
            blend(PINK, INK, 0.57),
        );
    }
    c.oval(696, 365, 47, 5, INK);
    resident.draw(c, 636, 154, 3, false);

    c.rect(765, 153, 2, 220, INK);
    c.rect(768, 153, 159, 158, INK);
    c.fill(770, 155, 155, 155, 0, blend(resident.shirt, INK, 0.4), BLUE);
    for y in (158..310).step_by(6) {
        c.rect(770, y, 155, 1, blend(BLUE, resident.shirt, 0.26));
    }
    head.draw(c, 770, 155, 5, true);
    for (i, (tag, tint)) in ["Hair", "Eyes", "Style"]
        .into_iter()
        .zip(swatches)
        .enumerate()
    {
        let x = 770 + i as i32 * 52;
        c.text(tag, x, 315, 50, 25, 13, 600, IVORY, CENTER);
        c.tile(x + 5, 343, 40, 15, 5, tint);
        c.ring(x + 5, 343, 40, 15, 5, blend(tint, IVORY, 0.4), tint);
    }
}

// The wardrobe gets its own illustrated preview instead of the home sale sign.
fn wardrobe(c: &Canvas, avatar: &Resident) {
    c.fill(627, 153, 300, 152, 0, BLUE, INK);
    c.fill(635, 159, 92, 137, 4, blend(PINK, BLUE, 0.6), INK);
    c.ring(635, 159, 92, 137, 4, PINK, MINT);
    c.rect(627, 295, 300, 2, PINK);
    c.oval(681, 297, 33, 4, INK);
    avatar.draw(c, 641, 156, 2, false);

    // Rail and three hangers in the resident's palette.
    c.rect(746, 187, 164, 3, MINT);
    for (i, tint) in [PINK, avatar.shirt, GOLD].into_iter().enumerate() {
        let x = 774 + 54 * i as i32;
        c.ring(x - 4, 183, 9, 10, 4, IVORY, IVORY);
        c.rect(x - 1, 193, 2, 7, IVORY);
        for side in [-1, 1] {
            c.stroke((x, 199), (x + side * 19, 209), 2, IVORY);
        }
        c.poly(
            [
                (x - 24, 217),
                (x - 10, 205),
                (x - 6, 205),
                (x, 211),
                (x + 6, 205),
                (x + 10, 205),
                (x + 24, 217),
                (x + 18, 228),
                (x + 14, 226),
                (x + 14, 255),
                (x - 14, 255),
                (x - 14, 226),
                (x - 18, 228),
            ],
            tint,
        );
        let trim = blend(tint, INK, 0.48);
        match i {
            0 => c.rect(x - 14, 244, 28, 4, trim),
            1 => c.rect(x - 1, 211, 2, 44, trim),
            _ => c.rect(x + 3, 220, 7, 7, trim),
        }
        c.oval(x, 277, 17, 2, blend(tint, INK, 0.75));
    }
}

fn postcard(c: &mut Canvas, home: usize, avatar: &Resident, owned: bool) {
    let street = Street(c);
    street.skyline(home);
    street.palm(14, 15, 1);
    street.palm(135, 23, -1);
    match home {
        0 => street.courts(),
        1 => street.lofts(),
        _ => street.palma(),
    }
    avatar.draw(c, 637, 156, 2, false);
    if home == 0 {
        c.text("SUNSET", 785, 187, 60, 17, 12, 700, INK, CENTER);
    }
    c.tile(825, 159, 95, 23, 5, INK);
    c.text(
        if owned { "OWNED" } else { "FOR SALE" },
        825,
        159,
        95,
        23,
        12,
        700,
        if owned { MINT } else { IVORY },
        CENTER,
    );
}
