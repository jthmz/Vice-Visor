//! Small original illustrations, in logical pixels. The horizon sits
//! behind the wordmark and dissolves into the two edges of the header.
use super::{Canvas, Color, blend, palette};

fn palm(c: &Canvas, x: i32, y: i32, lean: i32, ink: Color) {
    let b = x + lean;
    c.poly([(x, y), (x + 3, y), (b + 4, 85), (b - 3, 85)], ink);
    for d in [-1, 1] {
        let pts = |a: i32, h: i32| (x + d * a, y + h);
        c.poly(
            [
                pts(0, 0),
                pts(9, -9),
                pts(22, -9),
                pts(32, -2),
                pts(20, -5),
                pts(17, -3),
                pts(17, -5),
                pts(11, -3),
                pts(7, -3),
            ],
            ink,
        );
        c.poly(
            [
                pts(0, 0),
                pts(13, -1),
                pts(24, 5),
                pts(31, 16),
                pts(21, 8),
                pts(22, 12),
                pts(16, 7),
                pts(15, 10),
                pts(10, 5),
            ],
            ink,
        );
        c.poly(
            [
                pts(0, 0),
                pts(8, 3),
                pts(14, 14),
                pts(14, 26),
                pts(9, 15),
                pts(9, 19),
                pts(5, 9),
            ],
            ink,
        );
        c.poly([pts(0, 0), pts(1, -10), pts(14, -19), pts(5, -8)], ink);
    }
}

pub(super) fn banner(c: &mut Canvas) {
    let p = palette();
    let ink = [12, 16, 38];
    let sky = [46, 37, 100];
    c.rect(0, 0, 952, 86, ink);
    for i in 0..43 {
        let tint = if i < 32 {
            blend(sky, [236, 99, 145], (i as f32 / 32.).powi(2))
        } else {
            blend([73, 53, 130], ink, (i - 32) as f32 / 11.)
        };
        c.rect(209, i * 2, 534, 2, tint);
    }
    for i in 0..27 {
        c.rect(
            264 + (i * 419 % 432),
            5 + (i * 237 % 37),
            1 + (i % 2),
            1,
            [233, 209, 254],
        );
    }
    // A striped setting sun and its reflection.
    for i in -32i32..24 {
        if i > 1 && (i + 1) % 6 < 2 {
            continue;
        }
        let radius = ((32 * 32 - i * i) as f32).sqrt().round() as i32;
        c.rect(
            489 - radius,
            43 + i,
            2 * radius,
            1,
            blend([255, 225, 144], [255, 88, 126], (i + 32) as f32 / 56.),
        );
    }
    for i in 0..7 {
        c.rect(
            466 + (i * 27) % 18,
            66 + i * 3,
            41 - i * 4,
            1,
            [224, 112, 163],
        );
    }
    for (i, h) in [
        9, 18, 23, 17, 27, 19, 34, 16, 11, 6, 0, 0, 0, 0, 0, 8, 13, 25, 19, 42, 36, 14, 26, 21, 17,
    ]
    .into_iter()
    .enumerate()
    {
        if h == 0 {
            continue;
        }
        let x = 328 + 13 * i as i32;
        c.rect(x, 65 - h, 14, h + 1, ink);
        c.rect(x + 3, 62 - h, 7, 4, ink);
        if h >= 30 {
            c.rect(x + 6, 51 - h, 1, 13, ink);
        }
        for j in 0..h / 6 {
            c.rect(
                x + 2 + ((j + i as i32) % 3) * 3,
                68 - h + 5 * j,
                2,
                1,
                if j % 2 == 0 {
                    p.accent
                } else {
                    [252, 159, 126]
                },
            );
        }
        c.rect(x + 3, 69 + (i % 3) as i32, 9, 1, [34, 29, 70]);
    }
    // Stepped side fades make the shortcuts legible on any theme.
    for i in 0..90 {
        for y in 0..11 {
            let t = (i as f32 / 90.).powi(2);
            let color = blend(ink, blend(sky, [158, 76, 135], y as f32 / 11.), t);
            c.rect(209 + i * 2, y * 8, 2, 8.min(86 - y * 8), color);
            c.rect(741 - i * 2, y * 8, 2, 8.min(86 - y * 8), color);
        }
    }
    palm(c, 381, 27, 11, ink);
    palm(c, 578, 28, -11, ink);
    for (x, y) in [(314, 27), (440, 17), (544, 11), (646, 32)] {
        glint(c, x, y, [255, 224, 194]);
    }
    for i in 0..7 {
        let dx = i * 7;
        let tint = blend([239, 101, 153], ink, 0.18 + i as f32 / 9.);
        c.rect(433 - dx, 68 + i * 2, 21 + i * 2, 1, tint);
        c.rect(522 + dx, 68 + i * 2, 18 + i * 2, 1, tint);
    }
    // Twin angled V's.
    for (x, color) in [(23, [78, 237, 196]), (44, [255, 131, 154])] {
        c.poly(
            [
                (x, 28),
                (x + 9, 28),
                (x + 14, 47),
                (x + 26, 28),
                (x + 36, 28),
                (x + 16, 59),
                (x + 9, 59),
            ],
            color,
        );
    }
}

/// A generic coupe for the vehicle category. The menu never loads model
/// data or textures to show this illustration.
fn coupe(c: &Canvas) {
    let p = palette();
    let dark = p.bg;
    let light = p.accent;
    let mid = blend(dark, light, 0.55);
    for j in 0..4 {
        c.rect(645 + 6 * j, 392 + 6 * j, 265 - 12 * j, 1, p.surface_hover);
    }
    c.tile(665, 391, 226, 4, 2, dark);
    c.poly(
        [
            (666, 361),
            (702, 355),
            (733, 340),
            (788, 339),
            (833, 357),
            (872, 363),
            (887, 372),
            (888, 384),
            (879, 387),
            (677, 387),
            (664, 380),
        ],
        mid,
    );
    c.poly(
        [
            (666, 361),
            (702, 355),
            (733, 340),
            (788, 339),
            (833, 357),
            (872, 363),
            (887, 372),
            (813, 366),
            (737, 377),
            (705, 365),
            (666, 367),
        ],
        light,
    );
    c.poly([(704, 358), (737, 343), (754, 343), (754, 357)], dark);
    c.poly([(760, 343), (787, 343), (823, 357), (757, 357)], dark);
    c.poly([(732, 374), (810, 367), (787, 378), (722, 383)], dark);
    c.rect(658, 356, 33, 4, light);
    c.rect(667, 365, 15, 5, [255, 117, 149]);
    c.poly([(866, 366), (880, 367), (887, 373), (874, 372)], p.fg);
    for x in [703, 848] {
        for (r, col) in [
            (17, dark),
            (12, p.fg_muted),
            (10, p.surface),
            (5, p.fg),
            (3, mid),
        ] {
            c.tile(x - r, 381 - r, 2 * r, 2 * r, r, col);
        }
    }
}

fn glint(c: &Canvas, x: i32, y: i32, color: Color) {
    c.poly(
        [
            (x - 5, y),
            (x - 1, y - 1),
            (x, y - 6),
            (x + 1, y - 1),
            (x + 5, y),
            (x + 1, y + 1),
            (x, y + 6),
            (x - 1, y + 1),
        ],
        color,
    );
}

/// Keep the accent and foreground from the player's theme. The soft
/// highlights and the angled end caps leave the label area uncluttered.
pub(super) fn selection(c: &Canvas, y: i32, ht: i32) {
    let p = palette();
    c.tile(18, y, 586, ht, 6, p.accent);
    let edge = blend(p.accent, p.fg, 0.28);
    for i in 0..72 {
        let x = 25 + i * 8;
        c.rect(x, y, 8, ht, blend(p.accent, edge, (i as f32 / 72.).powi(2)));
    }
    c.tile(596, y, 8, ht, 5, edge);
    for (x, d) in [(18, 1), (604, -1)] {
        c.tile(
            x.min(x + d * 7),
            y + 4,
            7,
            ht - 8,
            2,
            if d == 1 { p.accent } else { edge },
        );
    }
    c.rect(27, y, 567, 1, blend(p.accent, p.fg, 0.45));
}

pub(super) fn category(c: &Canvas, label: &str) {
    let p = palette();
    let pink = [255, 133, 157];
    let teal = p.accent;
    match label {
        "Vehicles" => {
            for i in 0..11 {
                let width = 46 - (i - 6i32).pow(2);
                c.rect(
                    784 - width,
                    327 + i * 5,
                    width * 2,
                    3,
                    blend([255, 192, 130], pink, i as f32 / 10.),
                );
            }
            coupe(c);
            glint(c, 693, 343, teal);
            glint(c, 856, 348, pink);
        }
        "Civilian NPCs" => {
            for (x, y, col) in [(738, 359, pink), (816, 359, p.ok), (777, 343, teal)] {
                c.tile(x - 16, y - 16, 32, 32, 16, col);
                c.tile(x - 32, y + 20, 64, 42, 20, col);
                c.rect(x - 32, y + 42, 64, 20, p.bg_elevated);
            }
        }
        "Props" => {
            for (x, y, ink) in [(742, 370, p.ok), (804, 370, pink), (773, 338, teal)] {
                c.poly([(x, y - 13), (x + 27, y), (x, y + 13), (x - 27, y)], ink);
                c.poly(
                    [
                        (x - 27, y + 2),
                        (x - 1, y + 15),
                        (x - 1, y + 45),
                        (x - 27, y + 32),
                    ],
                    blend(ink, p.bg, 0.32),
                );
                c.poly(
                    [
                        (x + 27, y + 2),
                        (x + 1, y + 15),
                        (x + 1, y + 45),
                        (x + 27, y + 32),
                    ],
                    blend(ink, p.bg, 0.6),
                );
            }
        }
        "Spawn favorites" => {
            c.poly(
                [
                    (777, 326),
                    (789, 353),
                    (819, 355),
                    (797, 376),
                    (803, 405),
                    (777, 390),
                    (751, 405),
                    (757, 376),
                    (735, 355),
                    (765, 353),
                ],
                [255, 193, 105],
            );
            glint(c, 721, 344, pink);
            glint(c, 832, 371, teal);
        }
        _ => {}
    }
}
