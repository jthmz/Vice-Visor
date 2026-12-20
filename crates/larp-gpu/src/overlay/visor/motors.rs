//! Illustrated vehicle classes. Paint is a swatch, never sampled from a
//! player's files. Local coordinates are translated as one piece.
use super::{Canvas, Color, Style, Subject, blend};
mod elegy;
mod electric;
mod fleet;
mod scooter;
const INK: Color = [7, 10, 24];
const STEEL: Color = [106, 124, 157];
const GLOW: Color = [240, 251, 255];
const LAMP: Color = [255, 68, 124];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kit {
    Stock,
    Scooter { nos: bool },
    RocketScooter { firing: bool },
    RoadScooter { grip: bool },
    Supermoto,
    Electric(crate::emoto::Bike),
    Elegy,
    Stripes,
}

impl Kit {
    pub(super) fn from_label(name: &str) -> Self {
        match name {
            "Supermoto" => Self::Supermoto,
            // The catalog assigns the Twin stripe kit only to the Elegy.
            "Twin stripe" => Self::Elegy,
            "Side pipes" => Self::Stripes,
            _ => Self::Stock,
        }
    }
}

struct Profile<'a> {
    c: &'a Canvas,
    center: i32,
    floor: i32,
    scale: f32,
    body: Color,
    light: Color,
    mid: Color,
    dark: Color,
    accent: Option<Color>,
    glass: Color,
    spokes: u8,
}

pub(super) fn draw(c: &Canvas, s: Style, subject: Subject) {
    let offset = [-11, -6, -3, -1, 0][s.frame as usize];
    display(c, s, subject, 777 + offset, 294, 1.);
}

/// Draw the same vehicle artwork at a lift or a showroom bay, centered
/// at x. The tires meet the floor independently of the silhouette.
pub(super) fn display(c: &Canvas, s: Style, subject: Subject, x: i32, floor: i32, scale: f32) {
    let body = s.paint.unwrap_or(s.p.accent);
    let car = Profile {
        c,
        accent: s.accent,
        glass: s.glass.unwrap_or(STEEL),
        spokes: s.spokes,
        center: x,
        floor,
        scale,
        body,
        light: blend(body, GLOW, 0.55),
        mid: blend(body, INK, 0.38),
        dark: blend(body, INK, 0.73),
    };
    let halo = s.glow.unwrap_or_else(|| blend(body, s.dusk, 0.38));
    for i in 0..6 {
        c.oval(
            x,
            floor - car.px(4),
            car.px(130 - 13 * i),
            car.px(10 - i),
            blend(
                INK,
                halo,
                (i as f32 + 1.) / if s.glow.is_some() { 8. } else { 14. },
            ),
        );
    }
    if let Some(glow) = s.glow {
        c.tile(
            x - car.px(56),
            floor - car.px(12),
            car.px(113),
            car.px(3),
            1,
            blend(glow, GLOW, 0.3),
        );
    }
    match subject {
        Subject::Coupe if s.kit == Kit::Elegy => car.elegy(),
        Subject::Moto if s.kit == Kit::Supermoto => car.supermoto(),
        Subject::Moto => match s.kit {
            Kit::Electric(bike) => car.electric(bike),
            _ => car.motorcycle(false),
        },
        Subject::Cycle => match s.kit {
            Kit::Scooter { nos } => car.scooter(nos),
            Kit::RoadScooter { grip } => {
                car.scooter(false);
                car.jets(false);
                // Two separate tire contact patches at road height. Only
                // highlight Grip after the live session acknowledges it.
                let color = if grip { [72, 248, 186] } else { [255, 171, 88] };
                for x in [719, 841] {
                    car.line(x-14, 294, x+14, 294, 3, color);
                    if grip { car.line(x-10, 290, x+10, 290, 2, color); }
                }
            }
            Kit::RocketScooter { firing } => {
                // Keep the shadow on the lift as the jets pick up the scooter.
                let rise = if firing { car.px(9) } else { 0 };
                let flying = Profile { floor: floor - rise, ..car };
                flying.scooter(false);
                flying.jets(firing);
            }
            _ => car.motorcycle(true),
        },
        Subject::Utility => car.utility(),
        Subject::Helicopter => car.helicopter(),
        Subject::Plane => car.plane(),
        Subject::Boat => car.boat(false),
        Subject::Yacht => car.boat(true),
        Subject::Kayak => car.kayak(),
        Subject::Bus => car.transit(false),
        Subject::Rail => car.transit(true),
        Subject::Trailer => car.trailer(),
        Subject::Tractor => car.tractor(),
        Subject::Rescue => car.rescue(),
        Subject::Armor => car.armor(),
        Subject::Classic => car.coupe(true, s.kit),
        _ => car.coupe(false, s.kit),
    }
}
impl Profile<'_> {
    fn px(&self, n: i32) -> i32 {
        (n as f32 * self.scale).round() as i32
    }
    fn point(&self, x: i32, y: i32) -> (i32, i32) {
        (
            self.center + self.px(x - 777),
            self.floor + self.px(y - 294),
        )
    }
    fn shape<const N: usize>(&self, points: [(i32, i32); N], color: Color) {
        self.c.poly(points.map(|(u, v)| self.point(u, v)), color);
    }
    fn line(&self, x: i32, y: i32, u: i32, v: i32, w: i32, color: Color) {
        self.c
            .stroke(self.point(x, y), self.point(u, v), self.px(w).max(1), color);
    }
    fn wheel(&self, x: i32, y: i32, r: i32, cycle: bool) {
        let (x, y) = self.point(x, y);
        for (radius, color) in [(r + 1, self.dark), (r, INK), (r - 5, STEEL), (r - 7, INK)] {
            self.c.oval(x, y, self.px(radius), self.px(radius), color);
        }
        for i in 0..self.spokes {
            let angle = i as f32 * std::f32::consts::TAU / f32::from(self.spokes);
            let pos = |a: f32, r: i32| {
                let r = self.px(r);
                (
                    x + (a.sin() * r as f32).round() as i32,
                    y + (a.cos() * r as f32).round() as i32,
                )
            };
            self.c.poly(
                [
                    pos(angle, 3),
                    pos(angle + 0.27, r - 6),
                    pos(angle + 0.43, r - 6),
                    pos(angle + 0.27, 3),
                ],
                if cycle { STEEL } else { GLOW },
            );
        }
        self.c.oval(x, y, self.px(4), self.px(4), STEEL);
        self.c.oval(x, y, self.px(2), self.px(2), self.body);
    }

    fn coupe(&self, classic: bool, kit: Kit) {
        let (light, body, mid, dark) = (self.light, self.body, self.mid, self.dark);
        if classic {
            self.shape(
                [
                    (653, 243),
                    (696, 239),
                    (726, 212),
                    (773, 211),
                    (809, 237),
                    (890, 242),
                    (899, 250),
                    (899, 276),
                    (649, 276),
                    (649, 253),
                ],
                body,
            );
            self.shape([(705, 238), (729, 215), (739, 215), (736, 237)], INK);
            self.shape([(741, 237), (744, 215), (771, 215), (799, 236)], INK);
            self.shape([(743, 232), (746, 216), (767, 216), (783, 228)], self.glass);
            self.shape([(651, 245), (896, 242), (899, 248), (656, 250)], light);
            self.shape([(651, 251), (898, 247), (899, 264), (649, 270)], mid);
            self.shape([(645, 265), (899, 261), (899, 274), (651, 275)], dark);
            self.line(648, 260, 899, 256, 2, INK);
            self.line(721, 224, 728, 218, 2, GLOW);
            self.line(649, 252, 663, 252, 4, LAMP);
            self.line(885, 247, 900, 247, 5, GLOW);
            self.line(722, 266, 829, 264, 3, STEEL);
        } else {
            self.shape(
                [
                    (646, 244),
                    (690, 235),
                    (724, 217),
                    (777, 215),
                    (828, 237),
                    (881, 244),
                    (903, 256),
                    (908, 276),
                    (648, 276),
                    (642, 258),
                ],
                body,
            );
            self.shape(
                [
                    (647, 244),
                    (685, 235),
                    (723, 216),
                    (777, 214),
                    (829, 236),
                    (877, 242),
                    (886, 247),
                    (824, 240),
                    (776, 218),
                    (725, 220),
                    (688, 240),
                ],
                light,
            );
            self.shape([(692, 238), (726, 220), (776, 219), (817, 237)], INK);
            self.shape([(711, 234), (729, 221), (754, 221), (739, 234)], self.glass);
            self.shape(
                [(753, 234), (761, 221), (775, 221), (807, 235)],
                blend(self.glass, INK, 0.46),
            );
            self.shape([(748, 238), (756, 218), (760, 218), (756, 238)], body);
            self.shape([(770, 220), (776, 220), (818, 237), (808, 237)], self.glass);
            self.shape(
                [
                    (647, 245),
                    (681, 240),
                    (733, 248),
                    (829, 240),
                    (881, 244),
                    (899, 255),
                    (829, 251),
                    (716, 260),
                    (644, 254),
                ],
                light,
            );
            self.shape(
                [
                    (643, 252),
                    (702, 246),
                    (743, 256),
                    (815, 246),
                    (865, 246),
                    (902, 256),
                    (907, 276),
                    (649, 276),
                ],
                mid,
            );
            self.shape(
                [
                    (666, 265),
                    (690, 250),
                    (727, 255),
                    (812, 248),
                    (773, 265),
                    (710, 272),
                ],
                body,
            );
            self.shape(
                [
                    (706, 251),
                    (736, 255),
                    (804, 250),
                    (756, 263),
                    (709, 269),
                    (733, 258),
                ],
                dark,
            );
            self.shape(
                [
                    (658, 272),
                    (744, 267),
                    (783, 261),
                    (827, 247),
                    (814, 266),
                    (894, 267),
                    (899, 277),
                    (651, 277),
                ],
                dark,
            );
            self.shape(
                [(707, 271), (771, 266), (803, 258), (792, 269), (710, 275)],
                INK,
            );
            self.shape([(775, 268), (801, 263), (817, 252), (815, 268)], light);
            self.shape(
                [(870, 263), (884, 260), (904, 263), (907, 272), (875, 272)],
                INK,
            );
            self.shape([(874, 247), (889, 248), (900, 255), (883, 254)], INK);
            self.shape([(881, 249), (892, 250), (899, 254), (886, 253)], GLOW);
            self.shape([(649, 245), (671, 246), (663, 253), (642, 252)], INK);
            self.line(644, 249, 663, 249, 3, LAMP);
            self.line(707, 243, 720, 243, 2, dark);
            self.line(802, 238, 797, 233, 3, INK);
            self.line(791, 233, 802, 233, 4, body);
            self.line(664, 241, 655, 230, 3, INK);
            self.line(640, 230, 684, 230, 4, body);
            self.line(641, 228, 681, 228, 1, light);
            self.line(655, 276, 906, 276, 3, INK);
            self.line(710, 278, 833, 278, 1, light);
            self.line(895, 276, 911, 276, 3, light);
        }
        if let Some(stripe) = self.accent {
            self.shape(
                [
                    (646, 244),
                    (686, 244),
                    (760, 248),
                    (883, 244),
                    (897, 249),
                    (774, 252),
                    (690, 248),
                    (646, 249),
                ],
                stripe,
            );
            self.line(717, 271, 817, 268, 3, stripe);
        }
        if kit == Kit::Stripes {
            let ink = self.accent.unwrap_or(INK);
            for dx in [0, 12] {
                let x = 736 + dx;
                self.shape([(x, 241), (x + 7, 241), (x + 22, 271), (x + 15, 272)], ink);
                self.line(x, 241, x + 15, 271, 1, light);
            }
            self.line(710, 275, 829, 275, 3, ink);
            self.line(879, 278, 909, 278, 3, ink);
        }
        for x in [687, 854] {
            self.wheel(x, 271, 22, false);
        }
    }

    fn utility(&self) {
        let (light, body, mid, dark) = (self.light, self.body, self.mid, self.dark);
        self.shape(
            [
                (653, 227),
                (724, 227),
                (724, 204),
                (788, 204),
                (818, 227),
                (885, 231),
                (895, 244),
                (895, 269),
                (653, 269),
            ],
            body,
        );
        self.shape([(728, 208), (747, 208), (747, 226), (728, 226)], INK);
        self.shape([(753, 208), (786, 208), (809, 226), (753, 226)], INK);
        self.shape([(755, 211), (783, 211), (796, 222), (755, 218)], self.glass);
        self.line(653, 228, 818, 228, 3, light);
        self.line(818, 228, 884, 232, 3, light);
        self.shape([(653, 243), (895, 239), (895, 271), (653, 271)], mid);
        self.shape(
            [(651, 252), (732, 253), (895, 250), (895, 271), (651, 271)],
            dark,
        );
        self.line(723, 228, 723, 256, 2, dark);
        self.line(754, 234, 762, 234, 2, INK);
        self.line(731, 265, 808, 265, 4, STEEL);
        self.line(652, 233, 652, 246, 6, LAMP);
        self.line(880, 235, 891, 237, 5, GLOW);
        if let Some(stripe) = self.accent {
            self.line(656, 244, 894, 240, 5, stripe);
        }
        for x in [690, 849] {
            self.wheel(x, 267, 27, false);
        }
    }

    // Slim saddle, raised fenders and long forks over road wheels.
    fn supermoto(&self) {
        let accent = self.accent.unwrap_or(self.light);
        self.wheel(698, 264, 30, false);
        self.wheel(854, 264, 30, false);
        self.line(696, 264, 764, 252, 7, STEEL);
        self.line(697, 268, 764, 258, 2, INK);
        self.line(763, 252, 817, 207, 7, self.body);
        self.line(744, 216, 766, 255, 6, accent);
        self.shape(
            [(751, 231), (790, 222), (805, 244), (790, 263), (750, 261)],
            INK,
        );
        self.line(783, 240, 773, 250, 13, STEEL);
        for j in 0..3 {
            self.line(769, 232 + j * 4, 789, 228 + j * 4, 2, self.mid);
        }
        self.line(817, 197, 854, 264, 8, STEEL);
        self.line(815, 197, 834, 232, 5, [255, 187, 63]);
        self.line(820, 198, 802, 184, 4, INK);
        self.line(798, 184, 810, 184, 4, accent);
        self.shape(
            [
                (677, 200),
                (756, 208),
                (795, 196),
                (816, 203),
                (801, 231),
                (745, 222),
            ],
            self.body,
        );
        self.shape(
            [
                (690, 198),
                (760, 205),
                (786, 198),
                (779, 207),
                (754, 213),
                (710, 205),
            ],
            INK,
        );
        self.shape([(715, 211), (773, 215), (745, 230), (727, 221)], accent);
        self.shape([(773, 213), (809, 202), (789, 222), (761, 230)], self.light);
        self.line(684, 213, 724, 223, 7, STEEL);
        self.line(683, 211, 706, 217, 2, GLOW);
        self.line(680, 203, 690, 205, 3, LAMP);
        self.shape([(816, 191), (836, 193), (839, 211), (828, 216)], accent);
        self.shape([(823, 195), (832, 197), (836, 206), (829, 206)], GLOW);
        self.shape(
            [(824, 216), (855, 214), (883, 219), (856, 220), (840, 224)],
            self.body,
        );
        self.line(837, 216, 861, 216, 2, self.light);
    }

    fn motorcycle(&self, bicycle: bool) {
        let (light, body, mid, dark) = (self.light, self.body, self.mid, self.dark);
        self.wheel(703, 264, 30, true);
        self.wheel(846, 264, 30, true);
        self.line(703, 264, 770, 266, 6, dark);
        self.line(703, 264, 747, 223, 4, body);
        self.line(747, 223, 770, 266, 5, body);
        self.line(770, 266, 817, 213, 5, body);
        self.line(747, 223, 817, 213, 4, light);
        self.line(813, 204, 846, 264, 6, light);
        self.line(801, 202, 816, 205, 4, INK);
        self.line(812, 201, 796, 192, 2, INK);
        self.line(795, 191, 802, 191, 5, body);
        if bicycle {
            self.line(742, 221, 735, 208, 4, INK);
            self.line(722, 208, 749, 208, 5, INK);
            self.line(761, 256, 779, 276, 3, STEEL);
            self.line(778, 276, 786, 276, 4, STEEL);
            return;
        }
        self.shape(
            [
                (684, 209),
                (729, 215),
                (760, 220),
                (784, 202),
                (817, 208),
                (831, 196),
                (848, 219),
                (806, 245),
                (790, 272),
                (747, 269),
                (730, 232),
                (703, 225),
            ],
            body,
        );
        self.shape(
            [
                (683, 207),
                (705, 203),
                (738, 216),
                (760, 216),
                (787, 201),
                (802, 202),
                (770, 225),
                (719, 221),
            ],
            INK,
        );
        self.shape([(710, 218), (758, 224), (747, 242), (732, 231)], dark);
        self.shape(
            [(774, 219), (787, 205), (802, 204), (821, 213), (801, 211)],
            light,
        );
        self.shape([(828, 198), (815, 186), (831, 191), (846, 211)], INK);
        self.shape(
            [
                (735, 234),
                (789, 225),
                (775, 239),
                (820, 226),
                (785, 266),
                (747, 266),
            ],
            mid,
        );
        self.shape(
            [(792, 229), (834, 221), (812, 245), (797, 262), (759, 265)],
            light,
        );
        self.shape([(774, 255), (799, 236), (807, 234), (795, 245)], dark);
        self.shape([(733, 249), (772, 254), (756, 272), (722, 255)], INK);
        self.shape(
            [(696, 243), (760, 260), (764, 266), (719, 261), (686, 249)],
            STEEL,
        );
        self.line(684, 245, 703, 250, 5, GLOW);
        self.line(691, 211, 700, 215, 4, LAMP);
        self.line(831, 212, 845, 216, 4, GLOW);
        if let Some(stripe) = self.accent {
            self.line(784, 216, 820, 221, 5, stripe);
            self.line(767, 259, 800, 243, 4, stripe);
        }
        self.line(816, 235, 832, 231, 5, body);
        self.line(830, 231, 851, 232, 5, body);
    }
}
