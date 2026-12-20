//! Prepare the same nine gallery portraits as the desktop Mods Manager.
//! Only the bundled photos are build inputs. No runtime disk access, JPEG
//! decoder, screenshot capture, or access to a player's private gallery.
use std::{env, fs, path::PathBuf};

const WIDTH: usize = 180;
const HEIGHT: usize = 288;

pub(super) fn pack() {
    let mods = PathBuf::from("../../launcher/desktop/mods");
    let guide = mods.join("Outfits.cs");
    println!("cargo:rerun-if-changed={}", guide.display());
    // The launcher owns the framing. Fail at build time on source drift
    // instead of shipping another rider's portrait or an invalid crop.
    let source = fs::read_to_string(guide).expect("Mandy gallery layout");
    let rects = source.split_once("Rectangle[] Portraits=").expect("Mandy portrait list")
        .1.split_once("};").expect("end of portrait list").0;
    let mut strip = Vec::with_capacity(WIDTH * HEIGHT * 3 * 9);
    for (slot, spec) in rects.split("new Rectangle(").skip(1).enumerate() {
        let parts: Vec<usize> = spec.split_once(')').expect("gallery viewport").0.split(',')
            .map(|v| v.trim().parse().expect("gallery viewport coordinate")).collect();
        let [x, y, w, h]: [usize; 4] = parts.try_into().expect("four viewport coordinates");
        let path = mods.join(format!("gallery/mandy-{:02}.jpg", slot + 1));
        println!("cargo:rerun-if-changed={}", path.display());
        let bytes = fs::read(&path).expect("bundled Mandy photo");
        let mut decoder = jpeg_decoder::Decoder::new(&bytes[..]);
        decoder.read_info().expect("gallery JPEG header");
        let info = decoder.info().expect("gallery image info");
        assert_eq!((info.width, info.height), (2560, 1440), "{}", path.display());
        assert_eq!(info.pixel_format, jpeg_decoder::PixelFormat::RGB24);
        assert!(w >= WIDTH && h >= HEIGHT && x + w <= 2560 && y + h <= 1440);
        let rgb = decoder.decode().expect("gallery JPEG");
        // Box filter so the small preview keeps fine clothing details.
        for row in 0..HEIGHT {
            let top = y + row * h / HEIGHT;
            let bottom = y + (row + 1) * h / HEIGHT;
            for col in 0..WIDTH {
                let left = x + col * w / WIDTH;
                let right = x + (col + 1) * w / WIDTH;
                let mut sum = [0usize; 3];
                let n = (bottom - top) * (right - left);
                for v in top..bottom {
                    let start = (v * 2560 + left) * 3;
                    for pixel in rgb[start..start + 3 * (right - left)].chunks_exact(3) {
                        for c in 0..3 { sum[c] += usize::from(pixel[c]); }
                    }
                }
                strip.extend(sum.map(|v| ((v + n / 2) / n) as u8));
            }
        }
    }
    assert_eq!(strip.len(), WIDTH * HEIGHT * 3 * 9, "expected nine Mandy portraits");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    fs::write(out.join("mandy-gallery.rgb"), strip).expect("write F10 portrait data");
}
