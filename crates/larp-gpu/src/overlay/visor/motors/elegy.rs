//! Silver Rush in three-quarter view. Keep the doors clean and run the
//! two bands over the roof, hood and nose. Their color is the requested
//! accent swatch. The vehicle's actual wrap material is game-controlled.
use super::{GLOW, INK, LAMP, Profile, STEEL, blend};

impl Profile<'_> {
    pub(super) fn elegy(&self) {
        let (light, body, mid, dark) = (self.light, self.body, self.mid, self.dark);
        let stripe = self.accent.unwrap_or(INK);
        let glass = self.glass;
        let shadow = blend(INK, STEEL, 0.18);

        // Contact shadow and high rear wing. The rear axle sits farther
        // back on the lift, so its tires meet the deck above the front pair.
        self.shape(
            [(640, 278), (773, 266), (892, 265), (778, 293), (735, 292)],
            INK,
        );
        self.shape([(642, 241), (647, 240), (641, 224), (635, 225)], INK);
        self.shape([(681, 234), (685, 232), (683, 220), (677, 220)], INK);
        self.shape(
            [(631, 224), (677, 216), (702, 216), (660, 224), (632, 228)],
            INK,
        );
        self.line(632, 224, 678, 216, 1, STEEL);
        self.shape([(630, 222), (635, 223), (639, 234), (633, 234)], shadow);

        // Rear quarter, cabin and side panels.
        self.shape(
            [
                (635, 243),
                (639, 237),
                (657, 231),
                (674, 214),
                (701, 206),
                (742, 201),
                (762, 203),
                (800, 218),
                (852, 221),
                (891, 229),
                (901, 237),
                (906, 255),
                (781, 289),
                (637, 269),
            ],
            body,
        );
        self.shape(
            [
                (638, 238),
                (656, 231),
                (675, 214),
                (695, 211),
                (709, 234),
                (775, 256),
                (727, 241),
                (659, 237),
            ],
            light,
        );
        self.shape(
            [
                (635, 243),
                (653, 241),
                (709, 243),
                (763, 256),
                (779, 285),
                (637, 271),
            ],
            mid,
        );
        self.shape(
            [
                (635, 244),
                (654, 240),
                (712, 242),
                (742, 248),
                (708, 245),
                (655, 242),
            ],
            body,
        );
        self.shape([(661, 267), (726, 276), (723, 283), (658, 274)], dark);
        self.shape([(662, 268), (724, 277), (721, 281), (660, 272)], light);
        self.line(663, 273, 724, 282, 2, INK);
        self.line(635, 242, 646, 242, 3, LAMP);
        self.line(674, 248, 681, 249, 1, dark);
        self.line(720, 256, 724, 257, 1, [255, 186, 94]);

        // Pillars, smoke glass and the two painted roof bands.
        self.shape(
            [(656, 233), (675, 216), (693, 219), (708, 239), (678, 234)],
            INK,
        );
        self.shape([(663, 231), (676, 219), (680, 220), (675, 232)], glass);
        self.shape(
            [(678, 232), (683, 220), (692, 221), (703, 236)],
            blend(glass, INK, 0.35),
        );
        self.shape(
            [(674, 214), (701, 206), (742, 201), (762, 203), (695, 219)],
            light,
        );
        self.shape([(682, 212), (696, 208), (721, 213), (707, 216)], stripe);
        self.shape([(699, 207), (716, 204), (742, 208), (725, 212)], stripe);
        self.shape([(695, 218), (757, 202), (800, 218), (710, 235)], INK);
        self.shape(
            [(699, 219), (757, 204), (790, 217), (711, 231)],
            blend(glass, INK, 0.53),
        );
        self.shape(
            [(721, 214), (757, 204), (790, 217), (750, 222)],
            blend(glass, INK, 0.25),
        );
        self.line(710, 235, 800, 218, 1, dark);
        self.line(696, 238, 702, 240, 3, INK);
        self.shape([(688, 233), (698, 233), (700, 237), (687, 237)], light);

        // The bands follow the hood in perspective and leave a narrow
        // body-colored strip between them, including on the front valance.
        self.shape(
            [
                (710, 235),
                (800, 218),
                (854, 222),
                (890, 229),
                (823, 247),
                (779, 256),
            ],
            body,
        );
        self.shape([(710, 235), (731, 234), (789, 251), (779, 256)], light);
        self.shape([(753, 228), (771, 224), (846, 242), (824, 248)], stripe);
        self.shape([(775, 224), (790, 221), (864, 238), (850, 242)], stripe);
        self.line(800, 218, 854, 222, 1, light);
        self.line(854, 222, 889, 229, 1, light);

        // Dark grille, angled lamps and full-width lower splitter.
        self.shape([(763, 258), (891, 228), (897, 235), (779, 265)], dark);
        self.shape([(812, 247), (877, 232), (874, 242), (822, 255)], INK);
        self.shape([(766, 259), (810, 249), (816, 254), (773, 264)], STEEL);
        self.shape([(776, 258), (809, 251), (814, 253), (782, 261)], GLOW);
        self.shape(
            [(770, 259), (778, 257), (783, 261), (774, 263)],
            [255, 190, 95],
        );
        self.shape([(881, 234), (891, 230), (895, 233), (880, 239)], GLOW);
        self.shape(
            [
                (776, 265),
                (898, 234),
                (905, 252),
                (779, 286),
                (759, 280),
                (758, 259),
            ],
            mid,
        );
        self.shape([(767, 264), (898, 234), (901, 241), (780, 273)], body);
        self.shape([(823, 253), (846, 247), (853, 254), (829, 260)], stripe);
        self.shape([(850, 246), (870, 241), (878, 247), (856, 253)], stripe);
        self.shape([(815, 264), (887, 244), (890, 252), (832, 268)], INK);
        self.shape([(775, 274), (798, 269), (805, 276), (781, 282)], INK);
        self.shape(
            [
                (781, 285),
                (898, 254),
                (906, 251),
                (910, 257),
                (894, 266),
                (780, 293),
                (754, 286),
                (754, 277),
            ],
            INK,
        );
        self.line(807, 278, 888, 257, 1, STEEL);
        self.elegy_wheel(653, 263, 14, 20);
        self.elegy_wheel(742, 268, 20, 26);
    }

    // The rims are ellipses in this view. Keep the selected spoke count
    // and project the spokes onto the same ellipse as the polished lip.
    fn elegy_wheel(&self, u: i32, v: i32, rx: i32, ry: i32) {
        let (x, y) = self.point(u, v);
        for (inset, color) in [(-1, self.dark), (0, INK), (5, STEEL), (6, INK)] {
            self.c
                .oval(x, y, self.px(rx - inset), self.px(ry - inset), color);
        }
        let n = self.spokes.max(1);
        let rim = blend(STEEL, GLOW, 0.57);
        let edge = |a: f32| {
            self.point(
                u + (a.sin() * (rx - 5) as f32).round() as i32,
                v + (a.cos() * (ry - 5) as f32).round() as i32,
            )
        };
        for i in 0..n {
            let angle = f32::from(i) * std::f32::consts::TAU / f32::from(n);
            for offset in [-0.14, 0.14] {
                let a = angle + offset;
                self.c.poly([(x, y), edge(a - 0.071), edge(a + 0.071)], rim);
            }
        }
        self.c.oval(x, y, self.px(3), self.px(4), STEEL);
        self.c.oval(x, y, self.px(2), self.px(2), INK);
    }
}
