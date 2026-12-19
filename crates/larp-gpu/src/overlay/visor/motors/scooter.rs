//! F10 illustration. The blue bottle marks the NOS tune, not a fitted shop part.
use super::{GLOW, INK, LAMP, Profile, STEEL, blend};

impl Profile<'_> {
    // Twin turbine housings on the luggage rack. Keep the nozzles and
    // plumes inside the compact preview even on the first slide-in frame.
    pub(super) fn jets(&self, firing: bool) {
        let ice = [88, 233, 255];
        self.line(680, 209, 694, 246, 6, INK);
        self.line(681, 209, 695, 246, 2, STEEL);
        for (x, y, tint) in [(663, 207, LAMP), (670, 230, ice)] {
            if firing {
                self.shape([(x-6,y-5),(x-28,y+8),(x-18,y+6),(x-30,y+15),
                            (x-9,y+10),(x-4,y+6)], blend(tint, INK, 0.35));
                self.shape([(x-7,y-3),(x-24,y+10),(x-6,y+5)], tint);
                self.line(x-7, y, x-16, y+5, 3, GLOW);
            }
            self.shape([(x-9,y-7),(x+1,y-8),(x+22,y-13),(x+33,y-6),
                        (x+26,y+1),(x,y+6),(x-7,y+9)], INK);
            self.line(x+4, y-1, x+22, y-6, 11, self.mid);
            self.line(x+3, y-4, x+22, y-9, 3, STEEL);
            self.line(x+5, y+2, x+24, y-3, 2, tint);
            self.line(x+8, y-7, x+11, y+2, 2, INK);
            self.line(x+20, y-10, x+23, y-1, 2, GLOW);
            self.line(x-6, y-4, x-4, y+5, 3, tint);
            if firing {
                self.line(x-5, y-2, x-4, y+3, 2, GLOW);
            }
        }
    }

    pub(super) fn scooter(&self, nos: bool) {
        let trim = self.accent.unwrap_or(self.light);
        let vinyl = [35, 40, 65];
        let blue = [30, 130, 250];
        let ice = [82, 245, 255];

        // Tall captain's chair, piping, armrest and sprung pedestal.
        self.line(733, 217, 741, 256, 12, INK);
        self.line(739, 235, 743, 250, 5, STEEL);
        self.shape([(697, 185), (710, 184), (719, 218), (761, 218),
                    (763, 232), (709, 233), (695, 197)], INK);
        self.shape([(699, 187), (708, 186), (717, 221), (757, 220),
                    (760, 226), (711, 228)], vinyl);
        self.line(699, 189, 711, 226, 2, trim);
        self.line(717, 220, 756, 220, 2, STEEL);
        self.line(721, 223, 721, 209, 4, STEEL);
        self.line(714, 207, 750, 207, 7, INK);
        self.line(716, 205, 748, 205, 2, STEEL);
        if nos {
            // A stylized bright blue NOS badge on the tail rack.
            self.line(679, 237, 707, 237, 6, INK);
            self.line(682, 199, 682, 228, 20, INK);
            self.line(682, 200, 682, 229, 16, blue);
            self.line(682, 189, 682, 195, 6, STEEL);
            self.line(677, 188, 687, 188, 3, LAMP);
            self.line(679, 198, 679, 230, 2, ice);
            for y in [203, 225] {
                self.line(674, y, 690, y, 4, INK);
                self.line(675, y - 1, 689, y - 1, 1, STEEL);
            }
            self.shape([(683, 206), (677, 215), (682, 214), (680, 222),
                        (688, 211), (683, 212)], GLOW);
            for i in 0..3 {
                self.line(648 + i * 5, 210 + i * 5, 666, 210 + i * 5, 2, ice);
            }
        }

        // Low step-through deck, raked steering column, controls and basket.
        self.line(838, 269, 802, 201, 12, INK);
        self.line(834, 258, 808, 207, 7, self.body);
        self.line(836, 256, 811, 207, 2, self.light);
        self.line(789, 202, 817, 202, 9, INK);
        self.line(789, 199, 801, 199, 3, STEEL);
        self.line(813, 206, 822, 208, 6, GLOW);
        self.shape([(824, 213), (863, 212), (858, 237), (835, 237)], INK);
        for i in 0..5 {
            self.line(830 + i * 7, 216, 837 + i * 5, 234, 2, STEEL);
        }
        self.line(823, 212, 863, 211, 3, trim);
        self.line(832, 225, 860, 224, 2, vinyl);
        self.shape([(684, 246), (698, 238), (752, 238), (774, 257), (817, 257),
                    (830, 244), (856, 243), (870, 254), (864, 266), (820, 278),
                    (715, 278), (684, 264)], self.dark);
        self.shape([(685, 245), (698, 239), (752, 239), (774, 258), (817, 258),
                    (831, 245), (853, 244), (868, 254), (819, 271), (698, 269)], self.body);
        self.line(693, 243, 751, 241, 3, self.light);
        self.line(754, 243, 773, 260, 3, trim);
        self.line(774, 260, 816, 260, 3, INK);
        self.line(768, 268, 815, 268, 2, if nos { ice } else { trim });
        self.line(685, 247, 690, 253, 5, LAMP);
        self.line(854, 247, 865, 253, 4, GLOW);
        for (x, r) in [(719, 21), (841, 18)] {
            self.wheel(x, 293 - r, r, false);
            self.line(x - r + 1, 273 - r, x + r - 3, 273 - r, 3, blend(trim, GLOW, 0.2));
        }
    }
}
