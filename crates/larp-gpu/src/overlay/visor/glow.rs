//! Soft light for the F10 menu: glows, shadows, gradients and thin neon
//! rings. Plain arithmetic on the canvas's own pixels, in device pixels.
//! No GDI call, allocation or game data.
use super::{Canvas, Color};

/// The canvas's 32-bit rows, blue in the low byte, top to bottom.
pub(super) struct Bits<'a> {
    pub data: &'a mut [u32],
    pub width: i32,
    pub height: i32,
}

/// A rounded box in device pixels.
#[derive(Clone, Copy)]
struct Shape {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
}

impl Shape {
    fn radius(self) -> f32 {
        self.r.min(self.w / 2.).min(self.h / 2.).max(0.)
    }

    /// Distance from a point to the edge. Negative inside.
    fn distance(self, px: f32, py: f32) -> f32 {
        let r = self.radius();
        let qx = (px - (self.x + self.w / 2.)).abs() - (self.w / 2. - r);
        let qy = (py - (self.y + self.h / 2.)).abs() - (self.h / 2. - r);
        if qx > 0. && qy > 0. {
            qx.hypot(qy) - r
        } else {
            qx.max(qy) - r
        }
    }

    /// The columns of the row centered on `cy` that lie a pixel or more
    /// inside the box. Empty when the row has none.
    fn core(self, cy: f32) -> (i32, i32) {
        let depth = (cy - self.y).min(self.y + self.h - cy);
        if depth < 1. {
            return (0, 0);
        }
        let r = self.radius();
        // Inside a rounded corner the row starts further in.
        let lift = (r - depth).max(0.);
        let inset = r - (r * r - lift * lift).max(0.).sqrt() + 1.;
        (
            (self.x + inset).ceil() as i32,
            (self.x + self.w - inset).floor() as i32,
        )
    }
}

fn unpack(pixel: u32) -> [u32; 3] {
    [(pixel >> 16) & 255, (pixel >> 8) & 255, pixel & 255]
}

fn pack([r, g, b]: [u32; 3]) -> u32 {
    (r.min(255) << 16) | (g.min(255) << 8) | b.min(255)
}

/// `amount` of `color` over the pixel, in 256ths.
fn over(pixel: &mut u32, color: [u32; 3], amount: u32) {
    let old = unpack(*pixel);
    *pixel = pack([0, 1, 2].map(|i| (old[i] * (256 - amount) + color[i] * amount + 128) >> 8));
}

/// `amount` of `color` added to the pixel, in 256ths. Stops at white.
fn add(pixel: &mut u32, color: Color, amount: u32) {
    let old = unpack(*pixel);
    *pixel = pack([0, 1, 2].map(|i| old[i] + ((u32::from(color[i]) * amount + 128) >> 8)));
}

/// Keeps `amount` of the pixel's light, in 256ths.
fn dim(pixel: &mut u32, amount: u32) {
    *pixel = pack(unpack(*pixel).map(|v| (v * amount + 128) >> 8));
}

fn part(t: f32) -> u32 {
    (t.clamp(0., 1.) * 256.).round() as u32
}

fn blend(a: Color, b: Color, t: f32) -> [u32; 3] {
    [0, 1, 2].map(|i| {
        let (a, b) = (f32::from(a[i]), f32::from(b[i]));
        (a + (b - a) * t.clamp(0., 1.)).round() as u32
    })
}

impl Bits<'_> {
    /// Visit a box grown by `reach`, clipped to the canvas. A row's solid
    /// middle goes to `core` as one run. Each remaining pixel goes to `edge`
    /// with its distance from the box, so the menu's large flat areas cost
    /// no per-pixel geometry.
    fn scan(
        &mut self,
        s: Shape,
        reach: f32,
        mut core: impl FnMut(&mut [u32], f32),
        mut edge: impl FnMut(&mut u32, f32, f32, f32),
    ) {
        let x0 = ((s.x - reach).floor() as i32).max(0);
        let x1 = ((s.x + s.w + reach).ceil() as i32).min(self.width);
        let y0 = ((s.y - reach).floor() as i32).max(0);
        let y1 = ((s.y + s.h + reach).ceil() as i32).min(self.height);
        if x0 >= x1 {
            return;
        }
        for y in y0..y1 {
            let cy = y as f32 + 0.5;
            let row = (y * self.width) as usize;
            let row = &mut self.data[row + x0 as usize..row + x1 as usize];
            let (a, b) = s.core(cy);
            let (a, b) = (a.clamp(x0, x1), b.clamp(x0, x1));
            let (a, b) = if a < b { (a, b) } else { (x1, x1) };
            let (left, rest) = row.split_at_mut((a - x0) as usize);
            let (middle, right) = rest.split_at_mut((b - a) as usize);
            for (pixels, start) in [(left, x0), (right, b)] {
                for (pixel, x) in pixels.iter_mut().zip(start..) {
                    let cx = x as f32 + 0.5;
                    edge(pixel, s.distance(cx, cy), cx, cy);
                }
            }
            if !middle.is_empty() {
                core(middle, cy);
            }
        }
    }

    /// A rounded box shaded from `top` to `bottom`, with soft edges.
    fn fill(&mut self, s: Shape, top: Color, bottom: Color) {
        let at = |y: f32| blend(top, bottom, (y - s.y) / s.h.max(1.));
        self.scan(
            s,
            1.,
            |run, y| run.fill(pack(at(y))),
            |pixel, d, _, y| {
                let cover = part(0.5 - d);
                if cover > 0 {
                    over(pixel, at(y), cover);
                }
            },
        );
    }

    /// A thin outline running from `left` to `right`.
    fn ring(&mut self, s: Shape, thick: f32, left: Color, right: Color) {
        self.scan(
            s,
            1.,
            |_, _| {},
            |pixel, d, x, _| {
                let cover = part(thick / 2. + 0.5 - (d + thick / 2.).abs());
                if cover > 0 {
                    over(pixel, blend(left, right, (x - s.x) / s.w.max(1.)), cover);
                }
            },
        );
    }

    /// Light spilling out of a box. Added to what is there, so it never
    /// darkens text or artwork drawn before it.
    fn glow(&mut self, s: Shape, reach: f32, color: Color, strength: f32) {
        let full = (strength.max(0.) * 256.).round() as u32;
        self.scan(
            s,
            reach,
            |run, _| run.iter_mut().for_each(|pixel| add(pixel, color, full)),
            |pixel, d, _, _| {
                let near = 1. - d.max(0.) / reach;
                if near > 0. {
                    add(pixel, color, (near * near * strength.max(0.) * 256.).round() as u32);
                }
            },
        );
    }

    /// A soft shadow around a box, darkest at its edge.
    fn shade(&mut self, s: Shape, reach: f32, strength: f32) {
        let full = part(1. - strength);
        self.scan(
            s,
            reach,
            |run, _| run.iter_mut().for_each(|pixel| dim(pixel, full)),
            |pixel, d, _, _| {
                let near = 1. - d.max(0.) / reach;
                if near > 0. {
                    dim(pixel, part(1. - near * near * strength));
                }
            },
        );
    }
}

/// The same effects in the menu's logical pixels.
#[allow(clippy::too_many_arguments)]
impl Canvas {
    fn shape(&self, x: i32, y: i32, w: i32, h: i32, r: i32) -> Shape {
        let k = self.scale();
        Shape {
            x: x as f32 * k,
            y: y as f32 * k,
            w: w as f32 * k,
            h: h as f32 * k,
            r: r as f32 * k,
        }
    }

    pub fn fill(&self, x: i32, y: i32, w: i32, h: i32, r: i32, top: Color, bottom: Color) {
        if w > 0 && h > 0 {
            self.bits().fill(self.shape(x, y, w, h, r), top, bottom);
        }
    }

    pub fn ring(&self, x: i32, y: i32, w: i32, h: i32, r: i32, left: Color, right: Color) {
        if w > 0 && h > 0 {
            let thick = (1.5 * self.scale()).max(1.);
            self.bits()
                .ring(self.shape(x, y, w, h, r), thick, left, right);
        }
    }

    pub fn glow(
        &self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        r: i32,
        reach: i32,
        color: Color,
        strength: f32,
    ) {
        if w > 0 && h > 0 && reach > 0 {
            let reach = reach as f32 * self.scale();
            self.bits()
                .glow(self.shape(x, y, w, h, r), reach, color, strength);
        }
    }

    pub fn shade(&self, x: i32, y: i32, w: i32, h: i32, r: i32, reach: i32, strength: f32) {
        if w > 0 && h > 0 && reach > 0 {
            let reach = reach as f32 * self.scale();
            self.bits()
                .shade(self.shape(x, y, w, h, r), reach, strength);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(data: &[u32], width: i32, x: i32, y: i32) -> [u8; 3] {
        let [b, g, r, _] = data[(y * width + x) as usize].to_le_bytes();
        [r, g, b]
    }

    #[test]
    fn effects_stay_inside_the_canvas_and_their_reach() {
        let (width, height) = (40, 30);
        let mut data = vec![0u32; (width * height) as usize];
        let mut bits = Bits {
            data: &mut data,
            width,
            height,
        };
        let s = Shape {
            x: 10.,
            y: 10.,
            w: 20.,
            h: 10.,
            r: 4.,
        };
        // A box that hangs over every edge must clip and never panic.
        let wide = Shape {
            x: -50.,
            y: -50.,
            w: 200.,
            h: 200.,
            r: 9.,
        };
        bits.fill(wide, [10, 20, 30], [10, 20, 30]);
        assert_eq!(pixel(bits.data, width, 0, 0), [10, 20, 30]);
        bits.fill(s, [200, 0, 0], [0, 0, 200]);
        // The top row is sampled half a pixel into a ten-pixel fade.
        assert_eq!(pixel(bits.data, width, 20, 10)[0], 190);
        assert!(pixel(bits.data, width, 20, 19)[2] > 180);
        // The rounded corner keeps what was under it.
        assert_eq!(pixel(bits.data, width, 10, 10), [10, 20, 30]);
        bits.glow(s, 5., [0, 100, 0], 1.);
        assert!(pixel(bits.data, width, 20, 8)[1] > 20);
        assert_eq!(pixel(bits.data, width, 20, 3), [10, 20, 30]);
        // Light adds and saturates. It never wraps around.
        bits.glow(s, 5., [255, 255, 255], 9.);
        assert_eq!(pixel(bits.data, width, 20, 9), [255, 255, 255]);
        bits.shade(s, 5., 1.);
        assert!(pixel(bits.data, width, 20, 9)[0] < 120);
        assert_eq!(pixel(bits.data, width, 20, 3), [10, 20, 30]);
        bits.ring(s, 1., [255, 0, 0], [0, 255, 0]);
        assert!(pixel(bits.data, width, 10, 15)[0] > 200);
        assert!(pixel(bits.data, width, 29, 15)[1] > 200);
    }
}
