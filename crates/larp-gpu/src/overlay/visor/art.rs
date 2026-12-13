//! Original vector artwork for F10. Nothing is loaded from the game.
use super::icons::{self, Icon};
use super::{Canvas, Color, Style, Subject, blend};

const INK: Color = [10, 12, 34];

fn palm(c: &Canvas, x: i32, y: i32, lean: i32, ink: Color) {
    let b = x + lean;
    c.poly([(x, y), (x + 2, y), (b + 4, 86), (b - 3, 86)], ink);
    for d in [-1, 1] {
        let p = |a: i32, h: i32| (x + d * a, y + h);
        c.poly(
            [
                p(0, 0),
                p(9, -9),
                p(22, -9),
                p(32, -2),
                p(20, -5),
                p(17, -3),
                p(17, -5),
                p(11, -3),
                p(7, -3),
            ],
            ink,
        );
        c.poly(
            [
                p(0, 0),
                p(13, -1),
                p(24, 5),
                p(31, 16),
                p(21, 8),
                p(22, 12),
                p(16, 7),
                p(15, 10),
                p(10, 5),
            ],
            ink,
        );
        c.poly(
            [
                p(0, 0),
                p(8, 3),
                p(14, 14),
                p(14, 26),
                p(9, 15),
                p(9, 19),
                p(5, 9),
            ],
            ink,
        );
        c.poly([p(0, 0), p(1, -10), p(14, -19), p(5, -8)], ink);
    }
}

fn glint(c: &Canvas, x: i32, y: i32, color: Color) {
    c.poly(
        [
            (x - 4, y),
            (x - 1, y - 1),
            (x, y - 5),
            (x + 1, y - 1),
            (x + 4, y),
            (x + 1, y + 1),
            (x, y + 5),
            (x - 1, y + 1),
        ],
        color,
    );
}

pub(super) fn banner(c: &Canvas, s: Style) {
    let p = s.p;
    let ink = [12, 16, 38];
    let sky = blend(s.sky, ink, 0.26);
    c.rect(0, 0, 952, 86, ink);
    for i in 0..43 {
        let tint = if i < 32 {
            blend(sky, blend(s.dusk, sky, 0.07), (i as f32 / 32.).powi(2))
        } else {
            blend(s.sky, ink, (i - 32) as f32 / 11.)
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
    c.glow(457, 11, 64, 64, 32, 30, blend(s.sun, s.dusk, 0.6), 0.22);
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
            blend(s.sun, s.dusk, (i + 32) as f32 / 56.),
        );
    }
    for i in 0..7 {
        c.rect(
            466 + (i * 27) % 18,
            66 + i * 3,
            41 - i * 4,
            1,
            blend(s.dusk, s.sun, 0.17),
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
            let color = blend(ink, blend(sky, blend(s.dusk, sky, 0.47), y as f32 / 11.), t);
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
        let tint = blend(s.dusk, ink, 0.18 + i as f32 / 9.);
        c.rect(433 - dx, 68 + i * 2, 21 + i * 2, 1, tint);
        c.rect(522 + dx, 68 + i * 2, 18 + i * 2, 1, tint);
    }
    helmet(c);
}

/// A pearl racing shell with a single wraparound lens. The badge has its
/// own lighting so that the glass reads as cyan under every F10 theme.
fn helmet(c: &Canvas) {
    let ice = [245, 253, 255];
    let pearl = [188, 210, 235];
    let steel = [87, 112, 158];
    let navy = [11, 21, 44];
    let cyan = [40, 238, 255];
    let rose = [255, 113, 178];

    c.glow(30, 21, 38, 39, 16, 19, [62, 154, 255], 0.20);
    c.glow(67, 34, 5, 19, 2, 13, rose, 0.18);
    // The dome, temple hinges and lower jaw share an unbroken silhouette.
    c.poly(
        [
            (23, 36), (27, 25), (36, 17), (44, 14), (56, 14), (64, 17),
            (73, 25), (77, 36), (77, 48), (73, 57), (61, 68), (50, 71),
            (39, 68), (27, 57), (23, 48),
        ],
        steel,
    );
    c.poly(
        [
            (23, 36), (27, 25), (36, 17), (44, 14), (56, 14), (64, 17),
            (73, 25), (77, 36), (61, 30), (39, 30),
        ],
        pearl,
    );
    c.poly([(27, 25), (36, 17), (44, 14), (56, 14), (65, 18), (51, 18)], ice);
    c.poly([(31, 29), (44, 18), (56, 18), (66, 28), (50, 25)], ice);
    c.poly([(50, 25), (56, 18), (66, 28)], [217, 228, 249]);
    c.poly([(64, 17), (73, 25), (77, 36), (69, 30)], [146, 157, 202]);

    // Recessed graphite faceplate, broad at the brow and cut into a V.
    c.poly(
        [
            (24, 35), (33, 29), (50, 27), (67, 29), (76, 35), (74, 50),
            (62, 60), (50, 67), (38, 60), (26, 50),
        ],
        navy,
    );
    c.poly([(28, 34), (35, 30), (50, 28), (65, 30), (72, 34), (50, 31)], steel);
    for (side, edge, shell) in [(-1, cyan, ice), (1, rose, pearl)] {
        let p = |dx, y| (50 + side * dx, y);
        c.poly([p(27, 36), p(26, 49), p(23, 57), p(22, 53), p(25, 38)], edge);
        c.poly([p(24, 46), p(22, 56), p(10, 66), p(14, 56)], shell);
        c.poly([p(24, 46), p(14, 56), p(8, 57), p(14, 51)], ice);
        c.poly([p(20, 53), p(17, 59), p(13, 62), p(16, 56)], navy);
    }
    c.poly([(38, 60), (50, 64), (62, 60), (58, 67), (50, 70), (42, 67)], ice);
    c.poly([(50, 64), (62, 60), (58, 67), (50, 70)], pearl);
    c.poly([(43, 55), (50, 57), (57, 55), (50, 60)], steel);

    // A cyan ribbon runs through the glass, catching pink on the far bevel.
    c.glow(31, 38, 38, 4, 2, 10, cyan, 0.34);
    c.poly(
        [
            (27, 37), (37, 34), (63, 34), (73, 37), (69, 44), (60, 48),
            (40, 48), (31, 44),
        ],
        [17, 134, 194],
    );
    c.poly([(27, 37), (37, 35), (63, 35), (73, 37), (62, 44), (38, 44)], cyan);
    c.poly([(31, 38), (41, 36), (61, 36), (68, 38), (58, 41), (42, 41)], ice);
    c.poly([(63, 35), (73, 37), (69, 44), (62, 45), (68, 38)], rose);
    c.poly([(65, 36), (73, 37), (67, 39)], [255, 222, 245]);
}

/// A lit neon tube: a thin line from `left` to `right` and its halo.
pub(super) fn beam(c: &Canvas, x: i32, y: i32, w: i32, left: Color, right: Color) {
    c.glow(x, y, w, 2, 1, 9, blend(left, right, 0.5), 0.42);
    c.ring(x, y, w, 2, 1, left, right);
}

/// A raised surface: a soft shadow below, lit from above.
pub(super) fn card(c: &Canvas, s: Style, x: i32, y: i32, w: i32, h: i32, r: i32, base: Color) {
    let p = s.p;
    c.shade(x, y + 2, w, h, r, 5, 0.34);
    c.fill(
        x,
        y,
        w,
        h,
        r,
        blend(base, p.fg, 0.07),
        blend(base, p.bg, 0.38),
    );
    c.rect(x + r, y, w - 2 * r, 1, blend(base, p.fg, 0.13));
}

/// A key cap with a darker lip under it.
pub(super) fn cap(c: &Canvas, s: Style, x: i32, y: i32, w: i32, h: i32, base: Color) {
    let p = s.p;
    c.fill(
        x,
        y + 3,
        w,
        h,
        6,
        blend(base, p.bg, 0.72),
        blend(base, p.bg, 0.72),
    );
    c.fill(
        x,
        y,
        w,
        h,
        6,
        blend(base, p.fg, 0.16),
        blend(base, p.bg, 0.18),
    );
    c.rect(x + 6, y, w - 12, 1, blend(base, p.fg, 0.30));
}

/// The tab or row in focus: a glowing, glossy bar in the theme's accent.
pub(super) fn lit(c: &Canvas, s: Style, x: i32, y: i32, w: i32, h: i32, r: i32) -> (Color, Color) {
    let p = s.p;
    let (top, bottom) = (blend(p.accent, p.fg, 0.40), blend(p.accent, p.bg, 0.14));
    c.shade(x, y + 3, w, h, r, 7, 0.45);
    c.glow(x, y, w, h, r, 15, p.accent, 0.36);
    c.fill(x, y, w, h, r, top, bottom);
    c.rect(x + r, y, w - 2 * r, 1, blend(p.accent, p.fg, 0.72));
    (top, bottom)
}

/// Bright active band with a specular wipe only during focus changes.
pub(super) fn selection(c: &Canvas, s: Style, y: i32, ht: i32) {
    let p = s.p;
    let (top, bottom) = lit(c, s, 18, y, 586, ht, 7);
    for i in 0..72 {
        let wave = (1. - ((i - [-8, 17, 44, 69, 86][s.frame as usize]) as f32 / 10.).abs()).max(0.);
        if wave > 0. {
            let lift = |color| blend(color, p.fg, 0.42 * wave);
            c.fill(25 + i * 8, y + 1, 8, ht - 2, 0, lift(top), lift(bottom));
        }
    }
    // A second tube in the theme's dusk color marks the cursor.
    c.glow(19, y + 5, 4, ht - 10, 2, 9, s.dusk, 0.6);
    c.fill(19, y + 5, 4, ht - 10, 2, blend(s.dusk, p.fg, 0.35), s.dusk);
}

/// Illustration built from geometry, never a capture of a game model.
pub(super) fn scene(c: &Canvas, s: Style, subject: Subject) {
    use Subject::*;
    // Frame the model on an illuminated floor with a receding grid.
    let edge = blend(INK, s.sky, 0.34);
    let haze = blend(s.sky, s.dusk, 0.56);
    c.tile(620, 146, 314, 178, 12, edge);
    for i in 0..95 {
        let t = i as f32 / 94.;
        let tint = blend(edge, haze, t * t);
        c.rect(620, 158 + i, 314, 1, tint);
    }
    for i in 0..30 {
        c.rect(
            631 + i * 197 % 291,
            153 + i * 59 % 70,
            1 + i % 2,
            1,
            [204, 195, 245],
        );
    }
    for i in 0..4 {
        let y = 167 + 14 * i;
        c.poly(
            [(818 + i * 13, y), (908, y), (886, y + 2)],
            blend(edge, s.dusk, 0.16 + 0.07 * i as f32),
        );
    }
    c.glow(774, 159, 90, 90, 45, 34, blend(s.sun, s.dusk, 0.55), 0.26);
    for dy in -45i32..45 {
        if dy > 0 && dy % 7 < 2 {
            continue;
        }
        let r = ((45 * 45 - dy * dy) as f32).sqrt().round() as i32;
        c.rect(
            819 - r,
            204 + dy,
            r * 2,
            1,
            blend(s.sun, s.dusk, (dy + 45) as f32 / 90.),
        );
    }
    for i in 0..44 {
        let x = 620 + 7 * i;
        let h = 7 + i * 19 % 22 + (i - 21i32).abs() / 2;
        let color = blend(INK, s.sky, 0.6);
        c.rect(x, 251 - h, 8, h + 2, color);
        c.rect(x + 2, 248 - h, 4, 3, color);
        c.rect(x + 2, 254 - h, 3, 2, blend(color, s.dusk, 0.57));
    }
    c.rect(620, 251, 314, 3, blend(s.dusk, s.sun, 0.18));
    c.rect(620, 254, 314, 58, INK);
    c.tile(620, 292, 314, 32, 12, INK);
    // A neon floor: the grid brightens toward the viewer.
    let wire = blend(INK, s.dusk, 0.5);
    for i in -5..=5 {
        let end = 777 + i * 28;
        c.poly(
            [
                (777 + i * 11, 254),
                (778 + i * 11, 254),
                (end + 2, 323),
                (end, 323),
            ],
            blend(INK, wire, 0.62),
        );
    }
    for (i, y) in [257, 263, 272, 284, 301, 321].into_iter().enumerate() {
        c.rect(625, y, 304, 1, blend(INK, wire, 0.36 + 0.11 * i as f32));
    }
    c.glow(620, 251, 314, 3, 1, 16, s.dusk, 0.34);
    match subject {
        Coupe | Classic | Utility | Moto | Cycle => super::motors::draw(c, s, subject),
        Sky => {}
        Animal => wildlife(c, s),
        Local | Props | Star | Map | None => {
            let icon = match subject {
                Local => Icon::Person,
                Props => Icon::Box,
                Star => Icon::Star,
                _ => Icon::Place,
            };
            c.oval(777, 236, 49, 49, INK);
            c.oval(777, 236, 46, 46, blend(edge, INK, 0.55));
            icons::draw(c, icon, 777, 236, 3, s.sun, blend(edge, INK, 0.55));
        }
    }
    glint(c, 681, 178, s.sun);
    glint(c, 887, 201, blend(s.sun, s.dusk, 0.32));
}

/// A flamingo and a stowaway cat escaping the checkout in a rainstorm.
pub(super) fn storm(c: &mut Canvas, s: Style) {
    let neon = blend(s.dusk, [255, 73, 163], 0.54);
    let night = blend(INK, s.sky, 0.48);
    let aqua = blend(s.p.accent, [69, 216, 255], 0.54);
    let white = [253, 244, 252];
    c.tile(620, 146, 314, 178, 12, INK);
    for i in 0..61 {
        c.rect(620, 156+i*2, 314, 2, blend(INK, s.sky, (i as f32/60.).powi(2)));
    }
    for i in 0..57 {
        let x = 627 + i*131%299;
        let y = 154 + i*91%116;
        c.poly([(x,y),(x+1,y),(x-4,y+9),(x-5,y+9)],blend(s.sky,aqua,0.38));
    }
    c.poly([(898,153),(863,191),(877,190),(855,227),(899,181),(883,182)],s.sun);
    // Shuttered shop. A small pool of light catches the striped canopy.
    c.rect(620,204,110,74,INK);
    for i in 0..4 {
        c.rect(624+i*26,208,22,66,night);
        c.rect(625+i*26,209,2,64,blend(night,neon,0.23));
    }
    for i in 0..10 {
        let x = 621+i*11;
        let tint = if i%2==0 {neon} else {white};
        c.tile(x,190,11,17,5,tint);
        c.poly([(x,201),(x+11,201),(x+11,188),(x,188)],tint);
    }
    c.rect(621,185,110,3,blend(INK,neon,0.64));
    c.tile(638,216,55,24,4,neon);
    c.tile(640,218,51,20,3,INK);
    c.text("OPEN",640,218,51,20,13,900,neon,super::CENTER);
    for (i, tint) in [neon,aqua,night,night,aqua,neon].into_iter().enumerate() {
        let i = i as i32;
        c.rect(626+i*41,284+i%3*8,49,2,blend(INK,tint,0.48));
        c.rect(653+i*39,309-i%3*8,30,1,tint);
    }
    // Pink bird with an articulated S-neck and black-tipped bill.
    for (w,col) in [(16,INK),(10,neon)] {
        for (a,b) in [
            ((802,247),(824,223)),((824,223),(815,207)),
            ((815,207),(793,200)),((793,200),(793,184)),((793,184),(807,174))
        ] {
            c.stroke(a,b,w,col);
            c.oval(a.0,a.1,w/2,w/2,col);
        }
    }
    c.oval(811,175,15,12,neon);
    c.poly([(821,172),(838,178),(840,191),(830,184),(820,182)],white);
    c.poly([(835,177),(841,183),(840,194),(833,185)],INK);
    c.oval(815,173,4,4,white);
    c.oval(816,173,2,2,INK);
    c.oval(792,243,31,17,neon);
    c.poly([(763,234),(808,244),(787,253)],blend(neon,INK,0.27));
    // The cat peeks over the cart, paws on the rim.
    c.poly([(720,207),(738,220),(751,220),(768,207),(767,244),(748,254),(726,250),(719,238)],neon);
    c.poly([(722,211),(738,222),(751,222),(766,211),(765,243),(748,252),(728,249),(721,238)],INK);
    c.poly([(725,216),(734,222),(726,225)],neon);
    c.poly([(762,216),(753,222),(762,225)],neon);
    for j in 0..2 {
        c.rect(716,236+4*j,12,1,white);
        c.rect(760,236+4*j,12,1,white);
    }
    for x in [734,753] {
        c.oval(x,233,4,4,s.sun);
        c.rect(x-1,230,2,6,INK);
    }
    c.poly([(740,239),(747,239),(744,243)],neon);
    for x in [748,834] {
        c.oval(x,291,10,10,aqua);
        c.oval(x,291,7,7,INK);
        c.oval(x,291,2,2,white);
    }
    c.poly([(723,248),(852,248),(841,278),(738,278)],night);
    for i in 0..9 {
        c.stroke((730+14*i,248),(741+12*i,278),2,aqua);
    }
    for (a,b) in [
        ((696,235),(718,235)),((718,235),(738,279)),((738,279),(844,279)),
        ((722,247),(856,247)),((856,247),(844,279)),((730,262),(848,262))
    ] { c.stroke(a,b,4,aqua); }
    for x in [734,755] { c.oval(x,248,5,6,white); }
    glint(c,772,186,s.sun);
    glint(c,867,265,aqua);
}

fn wildlife(c: &Canvas, s: Style) {
    // An alligator crossing a sliver of moonlit water.
    for i in 0..9 {
        c.rect(
            642 + 17 * i,
            269 + 3 * i,
            50 + 12 * (i % 3),
            1,
            blend(s.sky, s.dusk, i as f32 / 9.),
        );
    }
    c.poly(
        [
            (628, 261),
            (664, 249),
            (702, 239),
            (736, 231),
            (754, 227),
            (761, 218),
            (773, 215),
            (784, 225),
            (837, 240),
            (867, 239),
            (883, 232),
            (892, 231),
            (911, 239),
            (917, 248),
            (905, 252),
            (885, 258),
            (829, 254),
            (806, 257),
            (792, 268),
            (652, 268),
        ],
        INK,
    );
    for i in 0..6 {
        let x = 654 + i * 14;
        let y = 254 - i * 4;
        c.poly([(x, y), (x + 4, y - 6), (x + 16, y)], INK);
    }
    c.poly([(784, 228), (836, 241), (868, 240), (830, 244)], s.dusk);
    c.poly([(760, 226), (778, 227), (774, 231), (768, 232)], s.sun);
    c.rect(770, 226, 2, 5, INK);
    c.oval(891, 238, 3, 2, s.dusk);
    c.poly(
        [(795, 247), (838, 252), (906, 250), (870, 256), (826, 254)],
        s.dusk,
    );
    for i in 0..8 {
        let x = 833 + i * 8;
        c.poly([(x, 251), (x + 4, 251), (x + 1, 255)], s.sun);
    }
}
