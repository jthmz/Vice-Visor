//! The four expressions share a 32-bit sprite sheet with the desktop app.
//! Regenerate from the pixel drawings in scripts/Build-ViceVisorToon.cjs.
use super::Canvas;

const SHEET: &[u8; 32 * 32 * 4 * 4] = include_bytes!("mascot.rgba");

pub(super) fn draw(c: &Canvas, x: i32, y: i32, scale: i32, face: u8) {
    let offset = usize::from(face.min(3)) * 4096;
    for (row, pixels) in SHEET[offset..offset + 4096].chunks_exact(128).enumerate() {
        let mut left = 0;
        while left < 32 {
            let pixel = &pixels[left * 4..left * 4 + 4];
            let mut right = left + 1;
            while right < 32 && &pixels[right * 4..right * 4 + 4] == pixel {
                right += 1;
            }
            if pixel[3] != 0 {
                c.rect(
                    x + left as i32 * scale,
                    y + row as i32 * scale,
                    (right - left) as i32 * scale,
                    scale,
                    [pixel[0], pixel[1], pixel[2]],
                );
            }
            left = right;
        }
    }
}
