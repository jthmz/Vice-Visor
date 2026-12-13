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
    /// Distance from a point to the edge. Negative inside.
    fn distance(self, px: f32, py: f32) -> f32 {
        let r = self.r.min(self.w / 2.).min(self.h / 2.);
        let qx = (px - (self.x + self.w / 2.)).abs() - (self.w / 2. - r);
        let qy = (py - (self.y + self.h / 2.)).abs() - (self.h / 2. - r);
        qx.max(0.).hypot(qy.max(0.)) + qx.max(qy).min(0.) - r
    }
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

impl Bits<'_> {
    /// Visit the pixels of a box grown by `reach`, clipped to the canvas.
    fn each(&mut self, s: Shape, reach: f32, mut paint: impl FnMut(f32, f32, &mut [f32; 3])) {
        let x0 = ((s.x - reach).floor() as i32).max(0);
        let x1 = ((s.x + s.w + reach).ceil() as i32).min(self.width);
        let y0 = ((s.y - reach).floor() as i32).max(0);
        let y1 = ((s.y + s.h + reach).ceil() as i32).min(self.height);
        for y in y0..y1 {
            let row = (y * self.width) as usize;
            for x in x0..x1 {
                let at = row + x as usize;
                let [b, g, r, _] = self.data[at].to_le_bytes();
                let mut rgb = [f32::from(r), f32::from(g), f32::from(b)];
                paint(x as f32 + 0.5, y as f32 + 0.5, &mut rgb);
                let [r, g, b] = rgb.map(|v| v.round().clamp(0., 255.) as u8);
                self.data[at] = u32::from_le_bytes([b, g, r, 0]);
            }
        }
    }

    /// A rounded box shaded from `top` to `bottom`, with soft edges.
    fn fill(&mut self, s: Shape, top: Color, bottom: Color) {
        self.each(s, 1., |x, y, rgb| {
            let cover = (0.5 - s.distance(x, y)).clamp(0., 1.);
            if cover > 0. {
                let t = ((y - s.y) / s.h.max(1.)).clamp(0., 1.);
                for i in 0..3 {
                    let color = mix(f32::from(top[i]), f32::from(bottom[i]), t);
                    rgb[i] = mix(rgb[i], color, cover);
                }
            }
        });
    }

    /// A thin outline running from `left` to `right`.
    fn ring(&mut self, s: Shape, thick: f32, left: Color, right: Color) {
        self.each(s, 1., |x, y, rgb| {
            let cover = (thick / 2. + 0.5 - (s.distance(x, y) + thick / 2.).abs()).clamp(0., 1.);
            if cover > 0. {
                let t = ((x - s.x) / s.w.max(1.)).clamp(0., 1.);
                for i in 0..3 {
                    let color = mix(f32::from(left[i]), f32::from(right[i]), t);
                    rgb[i] = mix(rgb[i], color, cover);
                }
            }
        });
    }

    /// Light spilling out of a box. Added to what is there, so it never
    /// darkens text or artwork drawn before it.
    fn glow(&mut self, s: Shape, reach: f32, color: Color, strength: f32) {
        self.each(s, reach, |x, y, rgb| {
            let d = s.distance(x, y).max(0.);
            if d < reach {
                let fall = (1. - d / reach).powi(2) * strength;
                for i in 0..3 {
                    rgb[i] += f32::from(color[i]) * fall;
                }
            }
        });
    }

    /// A soft shadow around a box, darkest at its edge.
    fn shade(&mut self, s: Shape, reach: f32, strength: f32) {
        self.each(s, reach, |x, y, rgb| {
            let d = s.distance(x, y).max(0.);
            if d < reach {
                let keep = 1. - (1. - d / reach).powi(2) * strength;
                for v in rgb {
                    *v *= keep;
                }
            }
        });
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
