//! The launcher's nine included portraits, in the same order as Mandy Love.
//! Only the highlighted example is sampled, when F10 redraws a panel. No
//! decoding, access to personal photos, or communication with the mod.
use super::{Canvas, LEFT, Style, WRAP, blend};

const WIDTH: usize = 180;
const HEIGHT: usize = 288;
const STRIDE: usize = WIDTH * HEIGHT * 3;
const COUNT: usize = 9;
static RGB: &[u8; STRIDE * COUNT] = include_bytes!(concat!(env!("OUT_DIR"), "/mandy-gallery.rgb"));

#[derive(Clone, Copy)]
pub(super) struct Portrait<'a> {
    pub number: &'a str,
    title: &'a str,
    index: usize,
}

impl<'a> Portrait<'a> {
    // The number is stable across filters and shuffles. A row's position
    // in the current list is not an outfit ID.
    pub(super) fn read(value: &'a str) -> Option<Self> {
        let value = value.trim();
        let value = if let Some(choice) = value.strip_prefix('<') {
            choice.strip_suffix('>')?.trim()
        } else {
            value
        };
        let (number, title) = value.split_once(' ')?;
        let [b'0', digit @ b'1'..=b'9'] = number.as_bytes() else { return None };
        let title = title.trim();
        (!title.is_empty()).then_some(Self { number, title, index: usize::from(*digit - b'1') })
    }

    pub(super) fn player(page: &str, label: &str, value: &'a str) -> Option<Self> {
        if page != "Player" || !matches!(
            label,
            "Mandy's outfit" | "Shuffle Mandy outfit" | "Beachwear" | "Streetwear" | "Activewear"
        ) {
            return None;
        }
        Self::read(value)
    }

    /// Only the illustration area. The selector's instructions, confirmation
    /// and any warnings below it stay in the regular Player inspector.
    pub(super) fn inspector(self, c: &mut Canvas, s: Style) {
        let p = s.p;
        let accent = s.wordmark();
        c.fill(631, 155, 292, 170, 7, blend(s.sky, p.surface, 0.85), p.surface);
        self.draw(c, s, 637, 160, 100);
        c.text("MANDY   /   PREVIEW", 752, 168, 164, 21, 13, 700, accent, LEFT);
        c.text(self.number, 751, 191, 74, 49, 42, 900, p.fg, LEFT);
        c.text("/ 09", 812, 204, 68, 32, 18, 600, p.fg_muted, LEFT);
        c.text(self.title, 752, 245, 162, 50, 18, 600, p.fg, WRAP);
        for n in 0..COUNT {
            let selected = n == self.index;
            let color = if selected { accent } else { p.border_strong };
            let h = if selected { 8 } else { 3 };
            c.tile(752 + n as i32 * 18, 306 - h / 2, 14, h, 1, color);
        }
    }

    pub(super) fn draw(self, c: &Canvas, s: Style, x: i32, y: i32, width: i32) {
        let height = width * HEIGHT as i32 / WIDTH as i32;
        c.fill(x - 2, y - 2, width + 4, height + 4, 3, s.wordmark(), s.dusk);
        let start = self.index * STRIDE;
        let image = &RGB[start..start + STRIDE];
        // Match Canvas rounding at both edges, including its 2x text
        // supersampling. Use a single DIB borrow, never one GDI call per pixel.
        let scale = c.scale();
        let px = |n: i32| (n as f32 * scale).round() as i32;
        let (left, top, right, bottom) = (px(x), px(y), px(x + width), px(y + height));
        let bits = c.bits();
        for row in top.max(0)..bottom.min(bits.height) {
            let (y0, y1, fy) = sample(row - top, bottom - top, HEIGHT);
            let a = &image[y0 * WIDTH * 3..][..WIDTH * 3];
            let b = &image[y1 * WIDTH * 3..][..WIDTH * 3];
            for col in left.max(0)..right.min(bits.width) {
                let (x0, x1, fx) = sample(col - left, right - left, WIDTH);
                let channel = |i: usize| {
                    let horizontal = |line: &[u8]| {
                        let u = f32::from(line[x0 * 3 + i]);
                        u + (f32::from(line[x1 * 3 + i]) - u) * fx
                    };
                    let upper = horizontal(a);
                    (upper + (horizontal(b) - upper) * fy).round() as u8
                };
                // GDI's 32-bit top-down bitmap has blue in the low byte.
                bits.data[(row * bits.width + col) as usize] =
                    u32::from_le_bytes([channel(2), channel(1), channel(0), 0]);
            }
        }
    }
}

// Clamp both taps inside the current portrait. Adjacent looks share the
// strip without a gutter, even at fractional DPI and at the top and bottom.
fn sample(pixel: i32, extent: i32, size: usize) -> (usize, usize, f32) {
    let p = ((pixel as f32 + 0.5) * size as f32 / extent as f32 - 0.5)
        .clamp(0., (size - 1) as f32);
    let lo = p as usize;
    (lo, (lo + 1).min(size - 1), p - lo as f32)
}

#[cfg(test)]
#[test]
fn mandy_gallery_rgb_and_all_nine_slot_boundaries_are_preserved() {
    use super::{Look, Menu, tests::example};
    let panel = example("Player", "", "Coast");
    let style = Style::new(&Menu::from_panel(&panel).unwrap());
    for (n, source) in RGB.chunks_exact(STRIDE).enumerate() {
        let value = format!("{:02} preview", n + 1);
        // Use the exact native pixels at 2x, including both edge rows.
        let canvas = Canvas::new(Look::menu(2), 90, 144).unwrap();
        Portrait::read(&value).unwrap().draw(&canvas, style, 0, 0, 90);
        let image = canvas.finish();
        assert!(image.pixels.as_flattened() == source, "wrong crop or channels for {value}");
    }
    assert_eq!(sample(0, 576, HEIGHT), (0, 1, 0.));
    assert_eq!(sample(575, 576, HEIGHT), (287, 287, 0.));
}
