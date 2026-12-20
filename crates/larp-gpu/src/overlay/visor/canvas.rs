//! A private, top-down memory bitmap. Native font smoothing is applied at
//! the output's actual scale. No window, screen DC, or font installation.
use super::glow::Bits;
use super::{Color, Look, Picture};
use std::{
    mem::size_of,
    ptr::{NonNull, null_mut},
};
use windows_sys::Win32::{
    Foundation::{POINT, RECT, SIZE},
    Graphics::Gdi::*,
};

pub(super) const LEFT: u32 = DT_LEFT;
pub(super) const CENTER: u32 = DT_CENTER;
pub(super) const RIGHT: u32 = DT_RIGHT;
pub(super) const WRAP: u32 = DT_WORDBREAK;

fn rgb([r, g, b]: Color) -> u32 {
    u32::from_le_bytes([r, g, b, 0])
}

pub(super) struct Canvas {
    dc: HDC,
    bitmap: HBITMAP,
    data: NonNull<u32>,
    width: u32,
    height: u32,
    smooth: bool,
    condensed: bool,
    fonts: Vec<(i32, i32, HFONT)>,
    look: Look,
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // SAFETY: release the private DC before deleting its selected
        // objects. Stock objects are owned by GDI.
        unsafe {
            DeleteDC(self.dc);
            DeleteObject(self.bitmap);
            for &(_, _, font) in &self.fonts {
                DeleteObject(font);
            }
        }
    }
}

impl Canvas {
    pub fn new(mut look: Look, w: u32, h: u32) -> Option<Self> {
        // Some Windows configurations disable font smoothing globally.
        // Resolve 2x2 samples locally at small sizes without changing that
        // preference or the size of the GPU upload.
        let smooth = look.scale <= 1.0;
        let samples = if smooth { 2 } else { 1 };
        let (width, height) = (
            look.px(w).checked_mul(samples)?,
            look.px(h).checked_mul(samples)?,
        );
        look.scale *= samples as f32;
        if width == 0 || height == 0 || width.checked_mul(height)? > 64 * 1024 * 1024 {
            return None;
        }
        let mut info = BITMAPINFO::default();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width as i32,
            biHeight: -(height as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..Default::default()
        };
        // SAFETY: all GDI objects are local to this draw on this thread.
        // BI_RGB at 32 bpp has no row padding, even at fractional scales.
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            if dc.is_null() {
                return None;
            }
            let mut bits = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bitmap.is_null() || bits.is_null() || SelectObject(dc, bitmap).is_null() {
                DeleteDC(dc);
                if !bitmap.is_null() {
                    DeleteObject(bitmap);
                }
                return None;
            }
            let data = NonNull::new_unchecked(bits.cast::<u32>());
            std::ptr::write_bytes(data.as_ptr(), 0, (width * height) as usize);
            SelectObject(dc, GetStockObject(NULL_PEN));
            SelectObject(dc, GetStockObject(DC_BRUSH));
            SetBkMode(dc, TRANSPARENT as i32);
            Some(Self {
                dc,
                bitmap,
                data,
                width,
                height,
                smooth,
                condensed: false,
                look,
                fonts: Vec::new(),
            })
        }
    }

    // Choose the family before the first draw so the font cache stays
    // local to one typeface for the lifetime of this bitmap.
    pub(super) fn condensed(look: Look, w: u32, h: u32) -> Option<Self> {
        let mut canvas = Self::new(look, w, h)?;
        canvas.condensed = true;
        Some(canvas)
    }

    fn px(&self, x: i32) -> i32 {
        (x as f32 * self.look.scale).round() as i32
    }

    /// Device pixels per logical pixel, supersampling included.
    pub(super) fn scale(&self) -> f32 {
        self.look.scale
    }

    /// The picture's own pixels, for effects GDI cannot draw.
    #[allow(clippy::mut_from_ref)]
    pub(super) fn bits(&self) -> Bits<'_> {
        // SAFETY: the DIB holds width * height pixels for the canvas's whole
        // life. GDI is flushed first, the canvas never leaves its thread, and
        // each effect drops this borrow before the next draw.
        let data = unsafe {
            GdiFlush();
            std::slice::from_raw_parts_mut(self.data.as_ptr(), (self.width * self.height) as usize)
        };
        Bits {
            data,
            width: self.width as i32,
            height: self.height as i32,
        }
    }

    pub fn rect(&self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        if w <= 0 || h <= 0 {
            return;
        }
        let (left, top) = (self.px(x), self.px(y));
        let r = RECT {
            left,
            top,
            right: self.px(x + w).max(left + 1),
            bottom: self.px(y + h).max(top + 1),
        };
        // SAFETY: the DC clips to the selected bitmap.
        unsafe {
            SetDCBrushColor(self.dc, rgb(color));
            FillRect(self.dc, &r, GetStockObject(DC_BRUSH));
        }
    }

    pub fn tile(&self, x: i32, y: i32, w: i32, h: i32, r: i32, color: Color) {
        if w <= 0 || h <= 0 {
            return;
        }
        let d = self.px(2 * r);
        // SAFETY: the DC owns a solid brush with no outline.
        unsafe {
            SetDCBrushColor(self.dc, rgb(color));
            RoundRect(
                self.dc,
                self.px(x),
                self.px(y),
                self.px(x + w) + 1,
                self.px(y + h) + 1,
                d,
                d,
            );
        }
    }

    pub fn oval(&self, x: i32, y: i32, rx: i32, ry: i32, color: Color) {
        if rx <= 0 || ry <= 0 {
            return;
        }
        // SAFETY: brush and clipping area belong to this bitmap.
        unsafe {
            SetDCBrushColor(self.dc, rgb(color));
            Ellipse(
                self.dc,
                self.px(x - rx),
                self.px(y - ry),
                self.px(x + rx) + 1,
                self.px(y + ry) + 1,
            );
        }
    }

    /// Short strokes for the small line icons. The native pen stays null.
    pub fn stroke(&self, a: (i32, i32), b: (i32, i32), width: i32, color: Color) {
        let ((ax, ay), (bx, by)) = (a, b);
        let (vx, vy) = ((bx - ax) as f32, (by - ay) as f32);
        let ratio = (width as f32 * 0.5) / vx.hypot(vy).max(1.);
        let (dx, dy) = ((vy * ratio).round() as i32, (vx * ratio).round() as i32);
        self.poly(
            [
                (ax + dx, ay - dy),
                (bx + dx, by - dy),
                (bx - dx, by + dy),
                (ax - dx, ay + dy),
            ],
            color,
        );
    }

    pub fn poly<const N: usize>(&self, points: [(i32, i32); N], color: Color) {
        let pts = points.map(|(x, y)| POINT {
            x: self.px(x),
            y: self.px(y),
        });
        // SAFETY: the array lives through the synchronous call.
        unsafe {
            SetDCBrushColor(self.dc, rgb(color));
            Polygon(self.dc, pts.as_ptr(), N as i32);
        }
    }

    fn font(&mut self, size: i32, weight: i32) {
        let h = self.px(size).max(9);
        // SAFETY: families are terminated UTF-16. Cache only handles
        // created here, never the stock font returned by SelectObject.
        unsafe {
            let font = match self.fonts.iter().find(|&&(v, w, _)| (v, w) == (h, weight)) {
                Some(&(_, _, f)) => f,
                None => {
                    let name = match weight {
                        _ if self.condensed => windows_sys::w!("Bahnschrift Condensed"),
                        900 => windows_sys::w!("Segoe UI Black"),
                        600 => windows_sys::w!("Segoe UI Semibold"),
                        _ => windows_sys::w!("Segoe UI"),
                    };
                    let f = CreateFontW(
                        -h,
                        0,
                        0,
                        0,
                        weight,
                        u32::from(weight == 900),
                        0,
                        0,
                        1,
                        0,
                        0,
                        ANTIALIASED_QUALITY.into(),
                        0,
                        name,
                    );
                    if f.is_null() {
                        return;
                    }
                    self.fonts.push((h, weight, f));
                    f
                }
            };
            SelectObject(self.dc, font);
        }
    }

    pub fn measure(&mut self, text: &str, size: i32, weight: i32) -> i32 {
        self.font(size, weight);
        let text: Vec<u16> = text.encode_utf16().collect();
        let mut result = SIZE::default();
        // SAFETY: text length is in UTF-16 code units.
        unsafe {
            GetTextExtentPoint32W(self.dc, text.as_ptr(), text.len() as i32, &mut result);
        }
        (result.cx as f32 / self.look.scale).ceil() as i32
    }

    /// Ask GDI to lay out exactly the same words, on the same scale, as
    /// text(..., WRAP). This leaves room for help in long vehicle names.
    pub fn wrapped_height(&mut self, text: &str, width: i32, size: i32) -> i32 {
        if text.is_empty() || width <= 0 {
            return 0;
        }
        self.font(size, 400);
        let text: Vec<u16> = text.encode_utf16().collect();
        let mut bounds = RECT {
            right: self.px(width),
            ..Default::default()
        };
        // SAFETY: DT_CALCRECT writes only to bounds, and the input remains
        // valid for the duration of this synchronous measurement.
        unsafe {
            DrawTextW(
                self.dc,
                text.as_ptr(),
                text.len() as i32,
                &mut bounds,
                DT_CALCRECT | DT_NOPREFIX | DT_WORDBREAK,
            );
        }
        (bounds.bottom as f32 / self.look.scale).ceil() as i32
    }

    #[allow(clippy::too_many_arguments)]
    pub fn text(
        &mut self,
        text: &str,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        size: i32,
        weight: i32,
        color: Color,
        align: u32,
    ) -> i32 {
        if text.is_empty() || w <= 0 || h <= 0 {
            return 0;
        }
        self.font(size, weight);
        let text: Vec<u16> = text.encode_utf16().collect();
        let mut r = RECT {
            left: self.px(x),
            top: self.px(y),
            right: self.px(x + w),
            bottom: self.px(y + h),
        };
        let flags = if align == WRAP {
            DT_WORDBREAK
        } else {
            align | DT_VCENTER | DT_SINGLELINE
        };
        // SAFETY: DrawTextW clips to r. No DT_MODIFYSTRING, so the input
        // is immutable and is never retained.
        let drawn = unsafe {
            SetTextColor(self.dc, rgb(color));
            DrawTextW(
                self.dc,
                text.as_ptr(),
                text.len() as i32,
                &mut r,
                flags | DT_NOPREFIX | DT_END_ELLIPSIS,
            )
        };
        (drawn as f32 / self.look.scale).ceil() as i32
    }

    pub fn finish(self) -> Picture {
        let (width, height) = (self.width, self.height);
        // SAFETY: synchronize before borrowing DIB memory. The DC has no
        // further draws and the bitmap outlives the copy.
        let source = unsafe {
            GdiFlush();
            std::slice::from_raw_parts(self.data.as_ptr(), (width * height) as usize)
        };
        if self.smooth {
            let mut pixels = Vec::with_capacity(source.len() / 4);
            for pair in source.chunks_exact(2 * width as usize) {
                let (a, b) = pair.split_at(width as usize);
                for (u, v) in a.chunks_exact(2).zip(b.chunks_exact(2)) {
                    let average = |shift: u32| {
                        let sum = ((u[0] >> shift) & 255)
                            + ((u[1] >> shift) & 255)
                            + ((v[0] >> shift) & 255)
                            + ((v[1] >> shift) & 255);
                        ((sum + 2) / 4) as u8
                    };
                    pixels.push([average(16), average(8), average(0)]);
                }
            }
            return Picture {
                width: width / 2,
                height: height / 2,
                pixels,
            };
        }
        let pixels = source
            .iter()
            .map(|v| {
                let [b, g, r, _] = v.to_le_bytes();
                [r, g, b]
            })
            .collect();
        Picture {
            width,
            height,
            pixels,
        }
    }
}
