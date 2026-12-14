//! One independent streamed mip for the secondary adapter. Derive the console's
//! intra-tile swizzle from the host layout's address calculation, so the shader
//! needs neither a copy of the addrlib tables nor per-element CPU work.

use std::ops::Range;

use larp_formats::texture::{Dimension, Layout, Swizzle};

pub(crate) struct Plan {
    pub(crate) source: Range<usize>,
    pub(crate) constants: [u32; 8],
    pub(crate) groups: [u32; 2],
    pub(crate) row_bytes: usize,
    pub(crate) rows: usize,
}

impl Plan {
    pub(crate) fn new(layout: &Layout, mip: u32, slice: u32, source_len: usize) -> Option<Self> {
        Self::with_narrow(layout, mip, slice, source_len, false)
    }

    pub(crate) fn with_narrow(
        layout: &Layout,
        mip: u32,
        slice: u32,
        source_len: usize,
        allow_narrow: bool,
    ) -> Option<Self> {
        let d = &layout.desc;
        let m = layout.mips.get(mip as usize)?;
        let [tile_width, tile_height, tile_depth] = layout.block;
        let elements_per_word = match (d.block, d.element_bytes) {
            (1, 1 | 2) if allow_narrow => 4 / d.element_bytes,
            (4, 8 | 16) | (1, 4 | 8 | 16) => 1,
            _ => return None,
        };
        if d.dimension != Dimension::Tex2d
            || d.samples != 1
            || layout.thick
            || !matches!(
                d.swizzle,
                Swizzle::SW_256B_S
                    | Swizzle::SW_256B_D
                    | Swizzle::SW_4KB_S
                    | Swizzle::SW_4KB_D
                    | Swizzle::SW_64KB_S
                    | Swizzle::SW_64KB_D
            )
            || !layout.addressable()
            || m.tail.is_some()
            || mip >= layout.first_tail_mip
            || slice >= layout.slices
            || m.depth != 1
            || m.width == 0
            || m.height == 0
            || tile_depth != 1
            || !tile_width.is_power_of_two()
            || !tile_height.is_power_of_two()
            || tile_width > 256
            || tile_height > 256
            || tile_width < elements_per_word
            || layout.alignment != 1u64 << d.swizzle.block_log2()?
            || layout.alignment != u64::from(tile_width * tile_height * d.element_bytes)
            || !m.width.is_multiple_of(elements_per_word)
            || m.width > m.pitch
            || m.height > m.rows
            || !m.pitch.is_multiple_of(tile_width)
            || !m.rows.is_multiple_of(tile_height)
        {
            return None;
        }

        // Streamed subranges use a relocated layout with a new slice origin.
        // The input upload starts at that origin, regardless of its alignment.
        let bytes = m.pitch.checked_mul(m.rows)?.checked_mul(d.element_bytes)?;
        let base = layout
            .slice_size
            .checked_mul(u64::from(slice))?
            .checked_add(m.offset)?;
        let limit = base.checked_add(u64::from(bytes))?;
        if m.offset.checked_add(u64::from(bytes))? > layout.slice_size
            || limit > layout.size
            || limit > source_len as u64
            || ((source_len as u64) < layout.size && (source_len as u64) < layout.bytes_from(mip))
            || layout.offset(mip, 0, 0, slice).ok()? != base
        {
            return None;
        }
        // A single aligned raw-buffer dword handles adjacent narrow texels.
        // With these non-XOR address patterns, checking the low X address bits
        // proves that every packed group is contiguous. Reject partial words.
        for x in 1..elements_per_word {
            if layout.offset(mip, x, 0, slice).ok()?.checked_sub(base)?
                != u64::from(x * d.element_bytes)
            {
                return None;
            }
        }
        let word_width = m.width / elements_per_word;
        let words_per_tile = tile_width / elements_per_word;
        let shader_element_bytes = d.element_bytes * elements_per_word;
        // Within a supported standalone macro-tile each coordinate bit maps
        // to one byte-address bit. Each nibble holds that bit's shift (0..15).
        // Bits above a short mip's width/height never appear in the dispatch.
        let mut used = u64::from(shader_element_bytes - 1);
        let mut basis = |axis: usize, tile_dim: u32, extent: u32| -> Option<u32> {
            let mut shifts = 0;
            for bit in 0..tile_dim.ilog2() {
                let value = 1 << bit;
                if value >= extent {
                    break;
                }
                let (x, y) = if axis == 0 {
                    (value * elements_per_word, 0)
                } else {
                    (0, value)
                };
                let offset = layout.offset(mip, x, y, slice).ok()?.checked_sub(base)?;
                if !offset.is_power_of_two() || offset >= layout.alignment || offset & used != 0 {
                    return None;
                }
                used |= offset;
                shifts |= offset.trailing_zeros() << (4 * bit);
            }
            Some(shifts)
        };
        let x_shifts = basis(0, words_per_tile, word_width)?;
        let y_shifts = basis(1, tile_height, m.height)?;
        Some(Self {
            source: usize::try_from(base).ok()?..usize::try_from(limit).ok()?,
            constants: [
                word_width,
                m.height,
                shader_element_bytes,
                m.pitch / tile_width,
                words_per_tile.ilog2(),
                tile_height.ilog2(),
                x_shifts,
                y_shifts,
            ],
            groups: [word_width.div_ceil(8), m.height.div_ceil(8)],
            row_bytes: usize::try_from(m.width.checked_mul(d.element_bytes)?).ok()?,
            rows: m.height as usize,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use larp_formats::texture::Desc;

    fn desc() -> Desc {
        Desc {
            dimension: Dimension::Tex2d,
            width: 529,
            height: 301,
            depth: 2,
            mips: 8,
            element_bytes: 8,
            block: 4,
            samples: 1,
            swizzle: Swizzle::SW_64KB_S,
        }
    }

    // Byte-level emulator of the compute invocation. Compare the complete
    // padded rows (including partial edge tiles) against the original detiler.
    fn unfold(mut coordinate: u32, mut shifts: u32) -> usize {
        let mut result = 0;
        while coordinate != 0 {
            result |= (coordinate & 1) << (shifts & 15);
            coordinate >>= 1;
            shifts >>= 4;
        }
        result as usize
    }

    #[test]
    fn shader_addresses_match_cpu_rows() {
        for swizzle in [
            Swizzle::SW_256B_S,
            Swizzle::SW_256B_D,
            Swizzle::SW_4KB_S,
            Swizzle::SW_4KB_D,
            Swizzle::SW_64KB_S,
            Swizzle::SW_64KB_D,
        ] {
            for (block, element_bytes) in [(4, 8), (4, 16), (1, 4), (1, 8), (1, 16), (1, 1), (1, 2)]
            {
                let layout = Layout::new(&Desc {
                    swizzle,
                    block,
                    element_bytes,
                    width: if element_bytes < 4 { 536 } else { desc().width },
                    ..desc()
                })
                .unwrap();
                let mut state = 42u32;
                let source: Vec<u8> = (0..layout.size)
                    .map(|_| {
                        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                        (state >> 24) as u8
                    })
                    .collect();
                for mip in 0..layout.first_tail_mip {
                    for slice in 0..layout.slices {
                        let width = layout.mips[mip as usize].width;
                        if element_bytes < 4 {
                            assert!(Plan::new(&layout, mip, slice, source.len()).is_none());
                            if !(width * element_bytes).is_multiple_of(4) {
                                assert!(
                                    Plan::with_narrow(&layout, mip, slice, source.len(), true)
                                        .is_none()
                                );
                                continue;
                            }
                        }
                        let p = Plan::with_narrow(&layout, mip, slice, source.len(), true).unwrap();
                        let [width, height, stride, tiles, sx, sy, ax, ay] = p.constants;
                        let region = &source[p.source.clone()];
                        assert_eq!(p.groups, [width.div_ceil(8), height.div_ceil(8)]);
                        let pitch = p.row_bytes + 28;
                        let size = p.rows * pitch;
                        let mut expected = vec![0xa9; size];
                        let mut actual = expected.clone();
                        layout
                            .detile(&source, mip, slice, &mut expected, pitch, size)
                            .unwrap();
                        for y in 0..height {
                            for x in 0..width {
                                let tile = (y >> sy) * tiles + (x >> sx);
                                let at = ((tile << (sx + sy)) * stride) as usize
                                    + unfold(x & ((1 << sx) - 1), ax)
                                    + unfold(y & ((1 << sy) - 1), ay);
                                let n = stride as usize;
                                let out = y as usize * pitch + x as usize * n;
                                actual[out..out + n].copy_from_slice(&region[at..at + n]);
                            }
                        }
                        assert!(
                            actual == expected,
                            "{swizzle:?}, block {block}, {element_bytes} B, mip {mip}, slice {slice}"
                        );
                        assert!(
                            Plan::with_narrow(&layout, mip, slice, p.source.end - 1, true)
                                .is_none()
                        );
                    }
                }
                assert!(Plan::new(&layout, layout.first_tail_mip, 0, source.len()).is_none());
                assert!(Plan::new(&layout, 0, layout.slices, source.len()).is_none());
            }
        }
    }

    #[test]
    fn relocated_streamed_mip_keeps_its_local_origin() {
        let original = Layout::new(&desc()).unwrap();
        let mut relocated = original.clone();
        let mip = original.mips[0];
        let len =
            u64::from(mip.pitch) * u64::from(mip.rows) * u64::from(original.desc.element_bytes);
        let prefix = 17u64;
        relocated.mips[0].offset = prefix;
        relocated.slices = 1;
        relocated.slice_size = len + prefix;
        relocated.size = len + prefix;
        let plan = Plan::new(&relocated, 0, 0, relocated.size as usize).unwrap();
        assert_eq!(plan.source, prefix as usize..relocated.size as usize);
        assert_eq!(
            plan.constants,
            Plan::new(&original, 0, 1, original.size as usize)
                .unwrap()
                .constants
        );
        assert!(Plan::new(&relocated, 0, 0, relocated.size as usize - 1).is_none());
        assert!(Plan::new(&relocated, 0, 1, relocated.size as usize).is_none());
    }

    #[test]
    fn rejects_inconsistent_layouts_and_partial_packed_words() {
        let mut layout = Layout::new(&desc()).unwrap();
        layout.mips[0].offset = u64::MAX;
        assert!(Plan::new(&layout, 0, 0, usize::MAX).is_none());
        let mut layout = Layout::new(&desc()).unwrap();
        layout.block[0] *= 2;
        assert!(Plan::new(&layout, 0, 0, usize::MAX).is_none());
        for element_bytes in [1, 2] {
            let layout = Layout::new(&Desc {
                width: 117,
                block: 1,
                element_bytes,
                mips: 1,
                ..desc()
            })
            .unwrap();
            assert!(Plan::with_narrow(&layout, 0, 0, layout.size as usize, true).is_none());
        }
    }

    #[test]
    fn unsupported_layouts_use_cpu() {
        for d in [
            Desc {
                swizzle: Swizzle::SW_64KB_S_X,
                ..desc()
            },
            Desc {
                swizzle: Swizzle::LINEAR,
                ..desc()
            },
            Desc {
                block: 1,
                element_bytes: 2,
                ..desc()
            },
            Desc {
                block: 4,
                element_bytes: 4,
                ..desc()
            },
            Desc {
                samples: 2,
                mips: 1,
                ..desc()
            },
            Desc {
                dimension: Dimension::Tex3d,
                ..desc()
            },
        ] {
            let layout = Layout::new(&d).unwrap();
            assert!(Plan::new(&layout, 0, 0, layout.size as usize).is_none());
        }
    }
}
