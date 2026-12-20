//! Electric garage illustrations. Silhouettes use the ride card colors and
//! remain independent of the private mesh files and the original chassis.
use super::{GLOW, INK, LAMP, Profile, STEEL};
use crate::emoto::Bike;

impl Profile<'_> {
    pub(super) fn electric(&self, bike: Bike) {
        let (_, trim, flash) = super::super::emoto::colors(bike);
        let (rear, front, radius, fork, tail) = match bike {
            Bike::Light => (710, 843, 33, 816, 200),
            Bike::Ultra => (703, 851, 35, 821, 194),
            Bike::Volta => (707, 844, 34, 815, 202),
            Bike::Ember => (697, 857, 37, 824, 190),
            Bike::Arctic => (706, 845, 37, 816, 195),
        };
        let top = tail + 16;
        let axle = 294 - radius;
        let pivot = 761;
        let steel = [167, 183, 211];
        let vinyl = [25, 28, 53];
        let gold = [236, 173, 87];
        let white = [255, 241, 202];
        self.wheel(rear, axle + 3, radius - 3, true);
        self.wheel(front, axle, radius, true);

        // Separate the triangular subframe, sprung rear arm and chain.
        self.line(rear, axle + 3, pivot, 256, 10, INK);
        self.line(rear, axle + 3, pivot, 256, 4, STEEL);
        self.line(rear, axle + 10, pivot, 266, 2, gold);
        self.line(rear + 9, tail + 6, pivot, 253, 5, vinyl);
        self.line(rear + 9, tail + 6, pivot, 253, 2, steel);
        self.line(743, 246, 757, 212, 8, INK);
        for n in 0..5 {
            self.line(741 + n * 2, 240 - n * 5, 750 + n * 2, 244 - n * 5, 2, flash);
        }
        // Skid plate, battery, lightning mark and chainring.
        self.shape([(748, top), (fork, top - 11), (790, 271), (757, 270)], INK);
        self.shape([(753, top + 3), (fork - 6, top - 7), (788, 264), (762, 264)], self.dark);
        self.line(787, 266, fork - 5, top - 8, 3, steel);
        self.line(758, 268, 791, 268, 3, trim);
        self.shape([(781, 227), (791, 227), (782, 239), (790, 239),
                    (771, 258), (778, 244), (771, 244)], trim);
        let (x, y) = self.point(pivot, 257);
        for (r, color) in [(11, INK), (8, steel), (6, vinyl), (3, flash)] {
            self.c.oval(x, y, self.px(r), self.px(r), color);
        }
        // Fork tubes, leading guard and raised front fender.
        self.line(fork - 4, top - 25, front, axle, 10, INK);
        self.line(fork - 3, top - 25, front, axle, 5, gold);
        self.line(front - 14, axle - 29, front, axle, 4, GLOW);
        self.line(fork - 2, top - 21, fork - 21, top - 32, 4, INK);
        self.line(fork - 29, top - 32, fork - 18, top - 32, 5, trim);
        self.shape([(fork, top), (front + 17, top - 10), (front + 34, top - 6),
                    (front - 8, top - 2), (fork, top + 6)], trim);
        self.shape([(fork, top - 24), (fork + 14, top - 26),
                    (fork + 18, top - 8), (fork + 6, top - 5)], white);
        self.line(fork + 5, top - 19, fork + 13, top - 20, 3, INK);
        self.line(fork + 6, top - 14, fork + 14, top - 15, 2, flash);

        self.shape([(rear - 24, tail), (733, top - 6), (765, top - 3),
                    (fork - 4, top - 13), (791, top + 8), (745, top + 4)], trim);
        self.line(rear - 22, tail + 2, rear - 14, tail + 5, 3, LAMP);
        self.line(rear + 2, tail + 2, 756, top - 3, 7, INK);
        self.line(rear + 2, tail, 756, top - 5, 2, steel);
        match bike {
            Bike::Light => self.line(752, top + 3, 804, top - 5, 3, flash),
            Bike::Ultra => {
                self.shape([(756, 210), (811, 193), (796, 220), (774, 229)], trim);
                self.line(775, 216, 798, 204, 4, flash);
                self.line(778, 220, 791, 214, 2, GLOW);
            }
            Bike::Volta => {
                self.shape([(712, 211), (748, 218), (739, 235), (724, 232)], white);
                self.line(726, 217, 732, 218, 2, vinyl);
                self.line(732, 218, 727, 227, 2, vinyl);
                self.line(737, 219, 741, 220, 2, vinyl);
                self.line(741, 220, 734, 227, 2, vinyl);
                self.line(734, 227, 739, 228, 2, vinyl);
                self.line(752, 218, 802, 210, 4, flash);
            }
            Bike::Ember => {
                self.shape([(709, 199), (763, 207), (741, 232), (723, 218)], white);
                self.shape([(741, 210), (817, 189), (799, 224), (771, 237)], trim);
                self.shape([(749, 210), (806, 198), (773, 219)], vinyl);
                self.line(758, 214, 804, 200, 2, flash);
            }
            Bike::Arctic => {
                self.shape([(712, 202), (766, 208), (747, 227), (728, 218)], vinyl);
                self.shape([(757, 211), (815, 195), (796, 227), (774, 231)], vinyl);
                for i in 0..3 {
                    let x = 781 + 9*i;
                    self.line(x, 206 - i*2, x - 11, 221 - i*2, 3, trim);
                }
                self.line(721, 211, 744, 219, 3, trim);
            }
        }
    }
}
