//! Original class silhouettes for the Spawn card and Garage lift.
//! Share the paint, glass, rim and scale transforms used by the road cars.
use super::{Color, GLOW, INK, LAMP, Profile, STEEL, blend};

impl Profile<'_> {
    fn panel(&self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        self.shape([(x, y), (x + w, y), (x + w, y + h), (x, y + h)], color);
    }

    fn windows(&self, x: i32, y: i32, count: i32, w: i32, h: i32) {
        for i in 0..count {
            let u = x + i * (w + 4);
            self.panel(u, y, w, h, INK);
            self.shape(
                [
                    (u + 1, y + 1),
                    (u + w - 2, y + 1),
                    (u + w / 2, y + h - 3),
                    (u + 1, y + h - 3),
                ],
                self.glass,
            );
            self.line(u + 2, y + 1, u + w - 2, y + 1, 1, self.light);
        }
    }

    pub(super) fn helicopter(&self) {
        // Swept tail boom, crossed tail rotor and paired skids.
        let stripe = self.accent.unwrap_or(LAMP);
        self.shape(
            [
                (670, 225),
                (654, 194),
                (668, 194),
                (690, 216),
                (790, 227),
                (770, 241),
            ],
            self.mid,
        );
        self.line(668, 216, 760, 227, 3, self.light);
        self.line(660, 204, 686, 230, 3, INK);
        self.line(686, 204, 660, 230, 3, INK);
        self.line(671, 217, 675, 217, 5, stripe);
        self.line(799, 188, 799, 213, 8, INK);
        self.line(684, 186, 912, 186, 4, INK);
        self.line(686, 185, 795, 185, 1, GLOW);
        self.line(899, 185, 912, 185, 3, stripe);
        self.shape(
            [
                (752, 231),
                (778, 202),
                (826, 202),
                (862, 213),
                (894, 241),
                (894, 256),
                (875, 266),
                (777, 266),
                (755, 249),
            ],
            self.dark,
        );
        self.shape(
            [
                (755, 232),
                (777, 210),
                (846, 210),
                (893, 242),
                (890, 253),
                (823, 258),
                (761, 247),
            ],
            self.body,
        );
        self.line(774, 209, 832, 209, 3, self.light);
        self.windows(779, 216, 2, 18, 24);
        self.shape([(825, 216), (850, 216), (885, 243), (835, 242)], INK);
        self.shape([(841, 217), (850, 217), (880, 240), (866, 239)], self.glass);
        self.line(764, 243, 884, 250, 3, stripe);
        for x in [798, 852] {
            self.line(x, 265, x - 9, 279, 4, STEEL);
        }
        self.line(762, 279, 873, 279, 5, INK);
        self.line(762, 278, 873, 278, 2, self.light);
        self.line(873, 278, 884, 273, 2, self.light);
        self.line(880, 254, 890, 252, 3, GLOW);
    }

    pub(super) fn plane(&self) {
        let trim = self.accent.unwrap_or(LAMP);
        self.shape([(682, 241), (653, 189), (677, 189), (722, 237)], self.body);
        self.line(659, 193, 676, 193, 4, trim);
        self.shape([(745, 237), (686, 202), (716, 201), (809, 232)], self.mid);
        self.shape(
            [
                (645, 239),
                (695, 229),
                (838, 222),
                (862, 226),
                (885, 236),
                (910, 242),
                (903, 251),
                (847, 260),
                (740, 260),
            ],
            self.dark,
        );
        self.shape(
            [
                (648, 239),
                (698, 229),
                (843, 223),
                (883, 238),
                (905, 243),
                (860, 250),
                (710, 251),
            ],
            self.light,
        );
        self.line(684, 244, 893, 239, 3, self.body);
        self.windows(724, 232, 10, 6, 6);
        self.shape([(842, 228), (856, 228), (875, 236), (852, 236)], INK);
        self.shape([(747, 246), (822, 245), (724, 279), (694, 279)], self.mid);
        self.line(697, 278, 804, 245, 3, self.body);
        self.line(693, 278, 704, 278, 3, trim);
        self.line(771, 261, 803, 261, 15, self.dark);
        self.line(771, 258, 805, 258, 6, self.body);
        self.line(803, 255, 803, 266, 3, INK);
        self.line(669, 238, 646, 242, 5, trim);
    }

    fn wake(&self) {
        let foam = blend(self.light, GLOW, 0.45);
        for i in 0..10 {
            let x = 650 + (i * 67) % 214;
            let y = 283 + (i * 11) % 13;
            self.line(
                x,
                y,
                x + 20 + (i * 13) % 30,
                y,
                2,
                if i % 3 == 0 { foam } else { self.mid },
            );
        }
    }

    pub(super) fn boat(&self, yacht: bool) {
        if yacht {
            self.line(746, 184, 746, 212, 3, STEEL);
            self.line(733, 190, 759, 190, 5, GLOW);
            self.shape([(698, 247), (712, 202), (774, 202), (845, 247)], self.light);
            self.shape([(723, 207), (773, 207), (807, 227), (727, 227)], INK);
            self.line(702, 202, 781, 202, 4, self.body);
            self.windows(713, 231, 6, 13, 11);
        } else {
            self.shape([(715, 254), (745, 224), (799, 223), (843, 248)], self.dark);
            self.shape([(765, 226), (798, 226), (828, 244), (776, 244)], self.glass);
            self.line(751, 224, 800, 224, 3, self.light);
            self.line(663, 249, 664, 271, 13, INK);
            self.line(659, 247, 666, 247, 3, LAMP);
        }
        self.shape(
            [
                (668, 245),
                (778, 249),
                (910, 237),
                (868, 273),
                (827, 286),
                (688, 286),
            ],
            self.dark,
        );
        self.shape(
            [
                (668, 246),
                (781, 248),
                (907, 238),
                (881, 259),
                (822, 277),
                (677, 266),
            ],
            self.body,
        );
        self.line(666, 245, 772, 248, 4, self.light);
        self.line(772, 248, 909, 237, 4, self.light);
        self.line(685, 268, 875, 259, 4, self.accent.unwrap_or(LAMP));
        for x in [791, 808, 825, 842] {
            self.line(x, 254, x + 5, 253, 3, INK);
        }
        self.wake();
    }

    pub(super) fn kayak(&self) {
        self.shape(
            [
                (654, 255),
                (751, 262),
                (812, 262),
                (903, 251),
                (863, 281),
                (704, 283),
            ],
            self.mid,
        );
        self.shape(
            [(654, 255), (766, 261), (903, 251), (872, 267), (706, 276)],
            self.body,
        );
        self.line(692, 258, 793, 263, 3, self.light);
        self.line(751, 261, 798, 260, 8, INK);
        self.line(704, 210, 850, 281, 4, STEEL);
        self.shape([(676, 196), (704, 199), (733, 222), (695, 214)], LAMP);
        self.shape([(829, 269), (859, 273), (880, 290), (849, 286)], LAMP);
        self.wake();
    }

    pub(super) fn transit(&self, rail: bool) {
        let trim = self.accent.unwrap_or(LAMP);
        self.panel(654, 203, 214, 73, self.mid);
        self.shape(
            [(654, 204), (872, 204), (898, 233), (898, 276), (654, 276)],
            self.body,
        );
        self.panel(661, 195, 189, 9, STEEL);
        self.line(657, 204, 870, 204, 3, self.light);
        self.windows(661, 212, 7, 21, 28);
        self.shape([(839, 212), (872, 212), (894, 236), (839, 240)], INK);
        self.shape([(856, 213), (870, 213), (890, 234), (877, 235)], self.glass);
        self.panel(654, 251, 244, 5, trim);
        self.panel(738, 211, 29, 64, INK);
        self.windows(740, 215, 2, 10, 33);
        self.panel(878, 264, 20, 4, GLOW);
        if rail {
            self.line(744, 194, 770, 178, 3, STEEL);
            self.line(770, 178, 750, 165, 3, STEEL);
            self.line(737, 165, 771, 165, 3, self.light);
            for x in [683, 709, 832, 858] {
                self.wheel(x, 281, 11, false);
            }
            self.line(651, 293, 903, 293, 3, STEEL);
        } else {
            for x in [699, 850] {
                self.wheel(x, 276, 17, false);
            }
        }
    }

    pub(super) fn trailer(&self) {
        self.panel(658, 207, 198, 58, self.mid);
        for x in (662..850).step_by(10) {
            self.panel(x, 211, 6, 49, self.body);
        }
        self.panel(657, 205, 201, 4, self.light);
        self.panel(657, 259, 201, 4, self.accent.unwrap_or(LAMP));
        self.line(658, 269, 901, 269, 6, STEEL);
        self.line(840, 269, 840, 292, 4, INK);
        self.line(898, 267, 903, 267, 3, GLOW);
        for x in [699, 732] {
            self.wheel(x, 278, 15, false);
        }
    }

    pub(super) fn tractor(&self) {
        self.panel(698, 235, 171, 32, self.dark);
        self.shape(
            [
                (702, 235),
                (713, 188),
                (763, 188),
                (776, 231),
                (862, 238),
                (862, 256),
                (746, 256),
                (733, 240),
            ],
            self.body,
        );
        self.line(703, 188, 773, 188, 5, self.light);
        self.windows(716, 195, 2, 20, 34);
        self.panel(814, 205, 8, 30, INK);
        self.panel(846, 240, 15, 5, GLOW);
        self.wheel(721, 259, 34, false);
        self.wheel(839, 271, 22, false);
        self.line(865, 258, 899, 279, 6, STEEL);
        self.shape([(885, 259), (899, 278), (910, 288), (876, 288)], self.mid);
    }

    pub(super) fn rescue(&self) {
        self.panel(666, 198, 135, 78, self.body);
        self.shape(
            [
                (800, 214),
                (839, 214),
                (867, 242),
                (896, 248),
                (896, 276),
                (800, 276),
            ],
            self.mid,
        );
        self.shape([(807, 218), (836, 218), (857, 241), (807, 241)], INK);
        self.line(830, 219, 854, 240, 4, self.glass);
        self.line(668, 198, 798, 198, 4, self.light);
        self.panel(666, 251, 226, 6, self.accent.unwrap_or(LAMP));
        self.panel(720, 209, 12, 34, GLOW);
        self.panel(709, 220, 34, 12, GLOW);
        self.panel(800, 206, 17, 7, LAMP);
        self.panel(819, 206, 17, 7, [66, 164, 255]);
        self.panel(883, 248, 13, 6, GLOW);
        for x in [707, 851] {
            self.wheel(x, 275, 18, false);
        }
    }

    pub(super) fn armor(&self) {
        self.line(682, 270, 865, 270, 46, INK);
        self.line(682, 270, 865, 270, 39, STEEL);
        for x in (682..872).step_by(30) {
            self.wheel(x, 270, 15, false);
        }
        self.shape([(653, 254), (676, 225), (834, 225), (887, 254)], self.mid);
        self.line(668, 245, 859, 245, 6, self.body);
        self.shape([(706, 225), (730, 199), (798, 199), (824, 225)], self.body);
        self.line(728, 199, 796, 199, 3, self.light);
        self.line(793, 211, 902, 195, 9, self.dark);
        self.line(810, 205, 903, 192, 2, self.light);
        self.line(742, 199, 742, 173, 2, STEEL);
    }
}
