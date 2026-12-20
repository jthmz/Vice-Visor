//! One full-resolution SDR PNG of the game scene, independent of diagnostic captures.

use std::io::{self, Error, ErrorKind};
use std::ops::Range;
use std::sync::OnceLock;

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;

/// The caller has waited for the GPU copy to finish. Use the resolved presentation
/// format, since the texture backing a title's scene may be typeless.
pub(crate) fn photo_png(
    buffer: &ID3D12Resource,
    footprint: &D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
    format: DXGI_FORMAT,
    hdr: bool,
) -> io::Result<Vec<u8>> {
    // SAFETY: the caller owns a live readback resource.
    let desc = unsafe { buffer.GetDesc() };
    if desc.Dimension != D3D12_RESOURCE_DIMENSION_BUFFER {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "Expected a photo readback buffer",
        ));
    }
    let layout = Layout::new(desc.Width, footprint, format)?;
    let mut data = std::ptr::null_mut();
    // SAFETY: the range fits subresource zero and the copy has completed.
    unsafe { buffer.Map(0, Some(&layout.range), Some(&mut data)) }
        .map_err(|_| Error::other("Could not map photo readback"))?;
    let raw = if data.is_null() {
        Err(Error::other("Empty photo mapping"))
    } else {
        layout.scanlines(hdr, |bytes| {
            // SAFETY: Layout checked every row against the buffer. Only include the
            // pixels written by the GPU. Padding between rows may be uninitialized.
            unsafe { std::slice::from_raw_parts(data.cast::<u8>().add(bytes.start), bytes.len()) }
        })
    };
    // SAFETY: one successful mapping above. No writes or borrowed bytes survive.
    unsafe { buffer.Unmap(0, Some(&D3D12_RANGE::default())) };
    super::PngRows { width: layout.width, height: layout.height, raw: raw? }.encode().map_err(io::Error::other)
}

struct Layout {
    range: D3D12_RANGE,
    width: u32,
    height: u32,
    pitch: usize,
    row_bytes: usize,
    format: DXGI_FORMAT,
}

impl Layout {
    fn new(
        size: u64,
        placed: &D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
        format: DXGI_FORMAT,
    ) -> io::Result<Self> {
        let f = placed.Footprint;
        let invalid = || Error::new(ErrorKind::InvalidData, "Invalid photo footprint");
        let limit = D3D12_REQ_TEXTURE2D_U_OR_V_DIMENSION;
        if !(1..=limit).contains(&f.Width) || !(1..=limit).contains(&f.Height) || f.Depth != 1 {
            return Err(invalid());
        }
        // Keep the format families aligned with host::swap_format.
        let bytes = match (format, f.Format.0) {
            (DXGI_FORMAT_R8G8B8A8_UNORM, 27..=32)
            | (DXGI_FORMAT_B8G8R8A8_UNORM, 87 | 90 | 91)
            | (DXGI_FORMAT_R10G10B10A2_UNORM, 23..=25) => 4,
            (DXGI_FORMAT_R16G16B16A16_FLOAT, 9..=14) => 8,
            _ => {
                return Err(Error::new(
                    ErrorKind::Unsupported,
                    "Unsupported photo pixel format",
                ));
            }
        };
        let row_bytes = f.Width * bytes;
        // GetCopyableFootprints can omit the padding after the final row.
        let end = placed
            .Offset
            .checked_add(u64::from(f.Height - 1) * u64::from(f.RowPitch))
            .and_then(|last| last.checked_add(u64::from(row_bytes)))
            .ok_or_else(invalid)?;
        if f.RowPitch < row_bytes || end > size || end > isize::MAX as u64 {
            return Err(invalid());
        }
        Ok(Self {
            range: D3D12_RANGE {
                Begin: placed.Offset as usize,
                End: end as usize,
            },
            width: f.Width,
            height: f.Height,
            pitch: f.RowPitch as usize,
            row_bytes: row_bytes as usize,
            format,
        })
    }

    fn scanlines<'a>(
        &self,
        hdr: bool,
        row: impl Fn(Range<usize>) -> &'a [u8],
    ) -> io::Result<Vec<u8>> {
        let mut raw = Vec::new();
        raw.try_reserve_exact((self.width as usize * 3 + 1) * self.height as usize)
            .map_err(Error::other)?;
        for y in 0..self.height as usize {
            let start = self.range.Begin + y * self.pitch;
            let src = row(start..start + self.row_bytes);
            raw.push(0); // PNG filter None
            match self.format {
                DXGI_FORMAT_R8G8B8A8_UNORM => {
                    for p in src.chunks_exact(4) {
                        raw.extend_from_slice(&p[..3]);
                    }
                }
                DXGI_FORMAT_B8G8R8A8_UNORM => {
                    for p in src.chunks_exact(4) {
                        raw.extend([p[2], p[1], p[0]]);
                    }
                }
                DXGI_FORMAT_R10G10B10A2_UNORM => {
                    for p in src.chunks_exact(4) {
                        let word = u32::from_le_bytes([p[0], p[1], p[2], p[3]]);
                        let rgb = [word & 1023, (word >> 10) & 1023, (word >> 20) & 1023];
                        raw.extend(if hdr {
                            hdr_to_sdr(rgb)
                        } else {
                            rgb.map(|v| ((v * 255 + 511) / 1023) as u8)
                        });
                    }
                }
                DXGI_FORMAT_R16G16B16A16_FLOAT => {
                    for p in src.chunks_exact(8) {
                        for i in [0, 2, 4] {
                            raw.push(srgb(super::half(u16::from_le_bytes([p[i], p[i + 1]]))));
                        }
                    }
                }
                _ => {
                    return Err(Error::new(
                        ErrorKind::Unsupported,
                        "Unsupported photo pixel format",
                    ));
                }
            }
        }
        Ok(raw)
    }
}

// The same BT.2020 to BT.709 matrix and peak-channel rolloff used by
// dlss/nr/shader.hlsl. Preserve highlight hue when bringing HDR into SDR.
fn hdr_to_sdr(rgb: [u32; 3]) -> [u8; 3] {
    static LINEAR: OnceLock<[f32; 1024]> = OnceLock::new();
    let table = LINEAR.get_or_init(|| {
        let white = crate::hdr::paper_white();
        std::array::from_fn(|i| crate::hdr::pq_decode(i as u16) / white)
    });
    let [r, g, b] = rgb.map(|i| table[i as usize]);
    let linear = [
        1.660491 * r - 0.5876411 * g - 0.0728499 * b,
        -0.1245505 * r + 1.1328999 * g - 0.0083494 * b,
        -0.0181508 * r - 0.1005789 * g + 1.1187297 * b,
    ];
    let peak = linear.into_iter().fold(0.0f32, f32::max);
    let scale = (1.0 + peak * peak).sqrt().recip();
    linear.map(|v| srgb(v * scale))
}

fn srgb(linear: f32) -> u8 {
    static SRGB: OnceLock<[u8; 4097]> = OnceLock::new();
    let table = SRGB.get_or_init(|| {
        std::array::from_fn(|i| {
            let x = i as f32 / 4096.0;
            let v = if x <= 0.0031308 {
                12.92 * x
            } else {
                1.055 * x.powf(1.0 / 2.4) - 0.055
            };
            (255.0 * v).round() as u8
        })
    });
    table[(linear.clamp(0.0, 1.0) * 4096.0).round() as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(format: DXGI_FORMAT) -> D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
        D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
            Offset: 512,
            Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                Format: format,
                Width: 2,
                Height: 2,
                Depth: 1,
                RowPitch: 256,
            },
        }
    }

    #[test]
    fn png_retains_both_rows_without_padding_alpha_or_subsampling() {
        let placed = fixture(DXGI_FORMAT_B8G8R8A8_TYPELESS);
        let mut data = [0xcd; 776]; // no padding after row two
        data[512..520].copy_from_slice(&[3, 2, 1, 0, 6, 5, 4, 255]);
        data[768..776].copy_from_slice(&[9, 8, 7, 42, 12, 11, 10, 0]);
        let layout = Layout::new(data.len() as u64, &placed, DXGI_FORMAT_B8G8R8A8_UNORM).unwrap();
        assert_eq!((layout.range.Begin, layout.range.End), (512, 776));
        let raw = layout.scanlines(false, |bytes| &data[bytes]).unwrap();
        let expected = [0, 1, 2, 3, 4, 5, 6, 0, 7, 8, 9, 10, 11, 12];
        assert_eq!(raw, expected);

        let png = super::super::PngRows { width: layout.width, height: layout.height, raw }.encode().unwrap();
        assert_eq!(&png[..16], b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR");
        assert_eq!(&png[16..29], &[0, 0, 0, 2, 0, 0, 0, 2, 8, 2, 0, 0, 0]);
        assert_eq!(&png[29..33], &0xfdd4_9a73u32.to_be_bytes());
        assert_eq!(&png[37..41], b"IDAT");
        let end = 41 + u32::from_be_bytes(png[33..37].try_into().unwrap()) as usize;
        assert_eq!(
            &png[end..end + 4],
            &zlib_rs::crc32::crc32(0, &png[37..end]).to_be_bytes()
        );
        assert_eq!(&png[end + 4..], b"\0\0\0\0IEND\xaeB\x60\x82");
        let mut out = [0; 32];
        let (decoded, status) =
            zlib_rs::decompress_slice(&mut out, &png[41..end], Default::default());
        assert_eq!(status, zlib_rs::ReturnCode::Ok);
        assert_eq!(decoded, &expected);
    }

    fn pixel(format: DXGI_FORMAT, hdr: bool, data: &[u8]) -> Vec<u8> {
        let mut placed = fixture(format);
        placed.Offset = 0;
        placed.Footprint.Width = 1;
        placed.Footprint.Height = 1;
        Layout::new(data.len() as u64, &placed, format)
            .unwrap()
            .scanlines(hdr, |bytes| &data[bytes])
            .unwrap()
    }

    #[test]
    fn sdr_channels_are_ordered_and_rounded() {
        assert_eq!(
            pixel(DXGI_FORMAT_R8G8B8A8_UNORM, false, &[19, 127, 234, 0]),
            [0, 19, 127, 234]
        );
        let ten = (1023u32 | 512 << 10 | 1 << 20 | 3 << 30).to_le_bytes();
        assert_eq!(
            pixel(DXGI_FORMAT_R10G10B10A2_UNORM, false, &ten),
            [0, 255, 128, 0]
        );
        // IEEE binary16 for 0.5, 1.0, -1.0, 0.0 (alpha ignored).
        let half = [0, 0x38, 0, 0x3c, 0, 0xbc, 0, 0];
        assert_eq!(
            pixel(DXGI_FORMAT_R16G16B16A16_FLOAT, false, &half),
            [0, 188, 255, 0]
        );
    }

    #[test]
    fn hdr10_is_converted_to_sdr_before_encoding() {
        assert!((crate::hdr::pq_decode(520) - 100.0).abs() < 1.0);
        assert_eq!(
            pixel(DXGI_FORMAT_R10G10B10A2_UNORM, true, &[0; 4]),
            [0, 0, 0, 0]
        );
        assert_eq!(
            pixel(DXGI_FORMAT_R10G10B10A2_UNORM, true, &[255; 4]),
            [0, 255, 255, 255]
        );
        let gray = crate::hdr::pq_word([255; 3], crate::hdr::paper_white()).to_le_bytes();
        let rgb = pixel(DXGI_FORMAT_R10G10B10A2_UNORM, true, &gray);
        assert_eq!(rgb[1], rgb[2]);
        assert_eq!(rgb[2], rgb[3]);
        assert!((217..=221).contains(&rgb[1]));
    }

    #[test]
    fn malformed_footprints_fail_before_mapping() {
        let format = DXGI_FORMAT_R8G8B8A8_UNORM;
        let placed = fixture(format);
        assert!(Layout::new(775, &placed, format).is_err());
        assert!(Layout::new(1024, &placed, DXGI_FORMAT_R16G16B16A16_FLOAT).is_err());
        assert!(Layout::new(1024, &placed, DXGI_FORMAT_UNKNOWN).is_err());
        for (width, height, depth, pitch, offset) in [
            (2, 2, 1, 7, 512),
            (0, 2, 1, 256, 512),
            (2, 0, 1, 256, 512),
            (2, 2, 2, 256, 512),
            (u32::MAX, 2, 1, 256, 512),
            (2, 2, 1, 256, u64::MAX - 1),
            (2, 2, 1, 256, isize::MAX as u64),
        ] {
            let mut bad = placed;
            bad.Offset = offset;
            bad.Footprint.Width = width;
            bad.Footprint.Height = height;
            bad.Footprint.Depth = depth;
            bad.Footprint.RowPitch = pitch;
            assert!(Layout::new(u64::MAX, &bad, format).is_err());
        }
    }
}
