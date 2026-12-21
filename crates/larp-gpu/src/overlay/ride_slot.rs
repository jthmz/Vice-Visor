//! Match the game's two-line vehicle header in the presented frame. The
//! stock renderer doesn't expose a per-vehicle name setter. A single GPU
//! group checks the card before a conditional copy. There is no readback,
//! global vehicle rename, timer-based mask, or change to the minimap.
use super::Texel;
use crate::host::{self, Host, transition};
use std::sync::{Mutex, OnceLock};
use windows::Win32::Graphics::Direct3D12::*;

#[derive(Clone, Copy)]
pub(crate) enum PresentPath { Game, Generated, GeneratorInput }

const SHADER: &str = r#"
cbuffer Header : register(b0) {
    uint width;
    uint height;
    uint pitch;
    uint formatKind;
    uint mode; // low byte: checking, Manchez offset, exact fade, generator input
               // upper bytes: profile limits for exact SDR cards
    uint strongMin;
    uint faintMin;
    uint localMin;
};
RWStructuredBuffer<uint> scratch : register(u0);
groupshared uint counts;
groupshared uint letters;
groupshared uint faint;
groupshared uint quiet;
groupshared uint shapeVotes;

uint4 votes(uint value) {
    return uint4(value & 255u, (value >> 8u) & 255u, (value >> 16u) & 255u, value >> 24u);
}

// Pixel coordinates are relative to the reference 302 x 73 header.
// The first 512 bytes are reserved for the 64-bit predicate and alignment.
float green(uint x, uint y) {
    uint col = ((2u * x + 1u) * width) / 604u;
    uint row = ((2u * y + 1u) * height) / 146u;
    uint word = scratch[128u + row * pitch + col * (formatKind == 2u ? 2u : 1u)];
    if (formatKind == 0u) return float((word >> 8u) & 255u);
    if (formatKind == 2u) return 255.0 * sqrt(saturate(f16tof32(word >> 16u)));
    float g = float((word >> 10u) & 1023u) / 1023.0;
    // For HDR10 compare in a compressed range around UI paper white.
    if (formatKind == 3u) return 255.0 * saturate((g - 0.20) * 2.5);
    return 255.0 * g;
}

// Sparse second difference of the stroke-minus-cutout signal. An
// affine brightness ramp or a pair of solid bands contributes zero.
float curvature(uint x, uint cut, uint y, float centre) {
    float a = green(x - 3u, y) - green(cut - 3u, y);
    float b = green(x + 3u, y) - green(cut + 3u, y);
    return 2.0 * centre - a - b;
}

// On either fade the wall behind the card can break both
// far margins. Match the letter shapes instead. Each lane checks a bright
// stroke against an adjacent cutout and against its own local gutter.
// Four slices per row, eight pairs per slice, in 302 x 73 coordinates.
uint pairedStroke(uint i, bool manchez) {
    static const uint strokeX[64] = {
        109,126,135,147,155,166,174,192,
        113,125,135,141,156,166,175,186,
        117,128,135,147,153,166,179,192,
        109,123,135,141,158,166,174,186,
        113,126,135,142,154,166,173,187,
        113,127,135,142,148,160,175,186,
        117,124,139,142,148,160,173,185,
        119,129,135,142,154,166,173,183
    };
    static const uint cutX[64] = {
        113,130,138,144,151,170,177,189,
        120,121,132,138,160,163,181,189,
        120,131,138,150,150,170,173,189,
        113,120,132,138,161,163,177,189,
        108,122,138,145,157,163,177,182,
        118,131,132,145,154,157,181,182,
        111,121,132,145,154,157,178,190,
        115,132,138,145,157,163,178,188
    };
    static const uint rows[8] = {18,21,24,28,46,49,52,56};
    uint x = strokeX[i], cut = cutX[i];
    uint row = rows[i / 8u];
    bool upper = i < 32u;
    if (!upper && manchez) {
        // Different initial, and ANCHEZ sits two pixels farther right
        // when sampling exact stroke centres without a +/-1 search.
        static const uint mx[4] = {111,115,120,111};
        static const uint mc[4] = {116,107,123,116};
        uint k = (i / 8u) % 4u;
        x = i % 8u == 0u ? mx[k] : x + 2u;
        cut = i % 8u == 0u ? mc[k] : cut + 2u;
    }
    uint gutter = i < 16u ? 7u : (i < 48u ? 37u : 66u);
    float background = green(x, gutter);
    float gutterDelta = background - green(cut, gutter);
    bool gutterOk = abs(gutterDelta) <= 12.0;
    float ink = green(x, row), cutout = green(cut, row);
    // Compare the same signed shape inside and outside the text. A
    // stripe continuing through the gutter cancels. Cap each response so
    // one bright edge cannot stand in for the other letters. Bias even
    // discarded pairs to zero evidence in two independent 16-bit sums.
    float limit = float((mode >> 8u) & 255u);
    float response = gutterOk ? curvature(x, cut, row, ink - cutout)
                              - curvature(x, cut, gutter, gutterDelta) : 0.0;
    uint weighted = uint(clamp(response, -limit, limit) + limit);
    InterlockedAdd(shapeVotes, upper ? weighted : weighted << 16u);
    bool stroke = ink > max(background, cutout) + (upper ? 0.0 : 2.0);
    return gutterOk && stroke ? (upper ? 65536u : 16777216u) : 0u;
}

[numthreads(64, 1, 1)]
void main(uint i : SV_GroupIndex) {
    if (i == 0u) { counts = 0u; letters = 0u; faint = 0u; quiet = 0u; shapeVotes = 0u; }
    GroupMemoryBarrierWithGroupSync();
    // A fading card still shows the narrow stems of MAIBATSU and ANCHEZ.
    // Checking can only copy the neutral F10 progress card.
    bool checking = (mode & 1u) != 0u;
    bool manchez = (mode & 2u) != 0u;
    bool fade = (mode & 4u) != 0u;
    bool source = (mode & 8u) != 0u;
    if (checking || fade) {
        static const uint makerX[7] = {109, 117, 134, 141, 166, 186, 192};
        static const uint modelX[6] = {135, 142, 148, 160, 167, 173};
        static const uint makerY[4] = {18, 21, 24, 28};
        static const uint modelY[4] = {46, 49, 52, 56};
        if (i < 52u) {
            bool upper = i < 28u;
            uint col = upper ? makerX[(i / 4u) % 7u] : modelX[((i / 4u) - 7u) % 6u] + ((mode >> 1u) & 1u);
            uint row = upper ? makerY[i % 4u] : modelY[i % 4u];
            float stem = max(green(col, row), max(green(col - 1u, row), green(col + 1u, row)));
            float surround = max(green(col - 3u, row), green(col + 3u, row));
            float contrast = upper ? 6.0 : 12.0;
            if (stem > surround + contrast + (checking ? 0.0 : 4.0))
                InterlockedAdd(letters, upper ? 1u : 256u);
            if (fade && stem > surround + (upper ? 1.0 : 8.0))
                InterlockedAdd(faint, upper ? 1u : 256u);
        }
    }
    uint x = 108u + (i * 86u + 43u) / 64u;
    float gap = max(green(x, 7), max(green(x, 37), green(x, 66)));
    float maker = max(max(green(x, 16), green(x, 21)), max(green(x, 25), green(x, 30)));
    float model = max(max(green(x, 44), green(x, 49)), max(green(x, 54), green(x, 59)));
    uint edge = 8u + i / 2u;
    uint y = 4u + i;
    float side = max(green(edge, y), green(301u - edge, y));
    // Four counters in independent bytes. Require lettering in both rows,
    // dark margins and a distinct space between the two baselines.
    uint vote = (maker > gap + 48.0 ? 1u : 0u)
              + (model > gap + 72.0 ? 256u : 0u)
              + (gap < 80.0 ? 65536u : 0u)
              + (side < 78.0 ? 16777216u : 0u);
    InterlockedAdd(counts, vote);
    if (fade) {
        // Dim strokes must also span both full rows. Narrow vertical bars
        // or a pair of solid bands cannot pass on their own.
        uint coverage = (maker > gap + 16.0 ? 65536u : 0u)
                      + (model > gap + 24.0 ? 16777216u : 0u);
        InterlockedAdd(letters, coverage);
        // The backdrop can still be sunlit on the first frame. In that
        // case demand more aligned stems, coverage in both lines AND
        // smooth horizontal samples across the gutters and side margins.
        float gutters = max(abs(green(x-3u, 7) - green(x+3u, 7)),
                        max(abs(green(x-3u,37) - green(x+3u,37)),
                            abs(green(x-3u,66) - green(x+3u,66))));
        float sides = max(abs(green(edge-3u, y) - green(edge+3u, y)),
                          abs(green(298u-edge, y) - green(304u-edge, y)));
        uint localVotes = (gutters <= 12.0 ? 1u : 0u) + (sides <= 12.0 ? 256u : 0u);
        localVotes += pairedStroke(i, manchez);
        InterlockedAdd(quiet, localVotes);
        InterlockedAdd(faint, (maker > gap + 2.0 ? 65536u : 0u) + (model > gap + 8.0 ? 16777216u : 0u));
    }
    GroupMemoryBarrierWithGroupSync();
    if (i == 0u) {
        bool margins = ((counts >> 16u) & 255u) >= 56u && (counts >> 24u) >= 60u;
        bool bright = (counts & 255u) >= 24u && ((counts >> 8u) & 255u) >= 24u;
        bool neutral = checking && (letters & 255u) >= 12u && ((letters >> 8u) & 255u) >= 18u;
        bool fading = !checking && fade && margins && all(votes(letters) >= votes(strongMin));
        uint4 localCounts = votes(quiet);
        uint4 localThresholds = votes(localMin);
        bool first = fade && all(votes(faint) >= votes(faintMin)) && all(localCounts.xy >= localThresholds.xy);
        // A pending seat still has only the neutral checking plate.
        uint4 limits = votes(mode);
        uint2 shape = uint2(shapeVotes & 65535u, shapeVotes >> 16u);
        // At least 1/4 of full signed agreement per row, 1/2 overall,
        // plus actual ink above the background and cutouts in both rows.
        bool aligned = fade && limits.y != 0u && all(localCounts.zw >= limits.ww)
            && all(shape >= 32u * (limits.y + limits.z))
            && shape.x + shape.y >= 96u * limits.y;
        bool tail = !checking && fade && all(localCounts.zw >= localThresholds.zw);
        // Never inject a name into the generator's scene from two bright
        // bands alone. Its private input must contain the donor lettering.
        bool card = !checking && !source && margins && bright;
        scratch[0] = (neutral || fading || first || aligned || tail || card) ? 1u : 0u;
        scratch[1] = 0u;
    }
}
"#;

pub(crate) fn shader() -> windows::core::Result<&'static [u8]> {
    static CODE: OnceLock<Vec<u8>> = OnceLock::new();
    if let Some(code) = CODE.get() { return Ok(code); }
    let code = host::compile(SHADER, windows::core::s!("main"), windows::core::s!("cs_5_0"))?;
    Ok(CODE.get_or_init(|| code))
}

struct Pass {
    root: ID3D12RootSignature,
    pso: ID3D12PipelineState,
    // One scratch buffer per path. Each list takes it from
    // COMMON and leaves it in COMMON. Older sizes retire with their lists.
    scratch: [Mutex<Option<(u64, ID3D12Resource)>>; 3],
}

impl Pass {
    fn new(device: &ID3D12Device) -> windows::core::Result<Self> {
        let root = host::root_signature_from_params(device, &[
            host::root_param_constants(0, 8),
            host::root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_UAV, 0),
        ])?;
        let code = shader()?;
        // SAFETY: the bytecode and borrowed root live through creation.
        let pso = unsafe {
            device.CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                ..Default::default()
            })?
        };
        Ok(Self { root, pso, scratch: [const { Mutex::new(None) }; 3] })
    }

    fn buffer(&self, host: &Host, path: PresentPath, size: u64) -> Option<ID3D12Resource> {
        let mut cache = self.scratch[path as usize].try_lock().ok()?;
        if let Some((capacity, buffer)) = &*cache && *capacity >= size {
            return Some(buffer.clone());
        }
        let buffer = host.uav_buffer(crate::hostmem::Pool::Copies, size)?;
        *cache = Some((size, buffer.clone()));
        Some(buffer)
    }
}

// Independent byte counts for maker stems, model stems and row coverage.
const STRONG: u32 = u32::from_le_bytes([16, 16, 24, 24]);
const FAINT: u32 = u32::from_le_bytes([18, 18, 28, 28]);
const QUIET: u32 = u32::from_le_bytes([56, 60, 0, 0]);
// The upper bytes hold two independent 32-lane stroke/cutout votes.
const PAIRED: u32 = u32::from_le_bytes([0, 0, 19, 26]);
const CHECKING: u32 = 1;
const MANCHEZ: u32 = 2;
const FADE: u32 = 4;
const INPUT: u32 = 8;

// The upper mode bytes carry the response cap, minimum signed mean
// per row and minimum count of independently verified ink pairs.
const PROFILE: u32 = u32::from_le_bytes([0, 12, 3, 10]);

fn shader_mode(flags: u32) -> u32 {
    if flags & FADE != 0 { flags | PROFILE } else { flags }
}

// Only the two measured name slots at full-size SDR can use the faint
// matcher. The display-only hitch bridge keeps its bright-card guard.
// The private DLSS copy has no broad fallback of any kind.
fn mode_for(path: PresentPath, bike: crate::emoto::Bike, kind: u32, [width, height]: [u32; 2],
            checking: bool, confirmed: impl FnOnce() -> bool) -> Option<u32> {
    use crate::emoto::Bike;
    let measured = matches!(bike, Bike::Light | Bike::Ultra) && kind == 0 && width >= 302 && height >= 73;
    let fade = measured && (checking || confirmed());
    let input = matches!(path, PresentPath::GeneratorInput);
    if input && !fade { return None; }
    let mut mode = if checking { CHECKING } else { 0 };
    if (checking || fade) && !matches!(bike, Bike::Light | Bike::Volta) { mode |= MANCHEZ; }
    if fade { mode |= FADE; }
    if input { mode |= INPUT; }
    Some(mode)
}

/// On success the caller must call finish immediately after the name copy
/// and retain the returned buffer until its list retires.
pub(super) fn guard_copy(
    host: &Host, list: &ID3D12GraphicsCommandList, back: &ID3D12Resource,
    path: PresentPath, [x, y]: [u32; 2], mut layout: D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
    texel: Texel, pq: bool, notice: super::nameplate::Header,
) -> Option<ID3D12Resource> {
    static PASS: OnceLock<Option<Pass>> = OnceLock::new();
    let pass = PASS.get_or_init(|| Pass::new(&host.device).map_err(|error| {
        tracing::warn!(%error, "E-Moto HUD unavailable, keeping the original vehicle header");
    }).ok()).as_ref()?;
    layout.Offset = 512;
    let f = layout.Footprint;
    let kind = match texel {
        Texel::Rgba8 | Texel::Bgra8 => 0,
        Texel::Rgb10a2 if pq => 3,
        Texel::Rgb10a2 => 1,
        Texel::Rgba16f => 2,
    };
    let buffer = pass.buffer(host, path, layout.Offset + u64::from(f.RowPitch) * u64::from(f.Height))?;
    // Creating the first pipeline, texture or upload can outlast a pose.
    // Revalidate the exact spawn before changing any command-list state.
    use super::nameplate::Header;
    let (bike, checking, fresh) = match notice {
        Header::Mounted(n) => (n.plate.bike, false, n.verify()? == crate::emoto::MountedHeader::Fresh),
        Header::Checking(check) if check.valid() => (check.bike, true, false),
        Header::Checking(_) => return None,
    };
    let mode = mode_for(path, bike, kind, [f.Width, f.Height], checking, || fresh)?;
    let params = [f.Width, f.Height, f.RowPitch / 4, kind, shader_mode(mode), STRONG, FAINT, QUIET | PAIRED];
    let area = D3D12_BOX { left: x, top: y, front: 0, right: x + f.Width, bottom: y + f.Height, back: 1 };
    // SAFETY: the validated anchor fits the back buffer and the footprint
    // starts on a 512-byte boundary. Both resources are retained for the
    // submitted list. No CPU access or waits on either presentation path.
    unsafe {
        let from = D3D12_TEXTURE_COPY_LOCATION {
            pResource: std::mem::transmute_copy(back),
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
        };
        let to = D3D12_TEXTURE_COPY_LOCATION {
            pResource: std::mem::transmute_copy(&buffer),
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: layout },
        };
        list.ResourceBarrier(&[
            transition(back, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_COPY_SOURCE),
            transition(&buffer, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_STATE_COPY_DEST),
        ]);
        list.CopyTextureRegion(&to, 0, 0, 0, &from, Some(&area));
        list.ResourceBarrier(&[
            transition(back, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_COPY_DEST),
            transition(&buffer, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_UNORDERED_ACCESS),
        ]);
        list.SetComputeRootSignature(&pass.root);
        list.SetPipelineState(&pass.pso);
        list.SetComputeRoot32BitConstants(0, params.len() as u32, params.as_ptr().cast(), 0);
        list.SetComputeRootUnorderedAccessView(1, buffer.GetGPUVirtualAddress());
        list.Dispatch(1, 1, 1);
        list.ResourceBarrier(&[transition(&buffer, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_PREDICATION)]);
        // EQUAL_ZERO suppresses the following copy if no name was found.
        list.SetPredication(&buffer, 0, D3D12_PREDICATION_OP_EQUAL_ZERO);
    }
    Some(buffer)
}

pub(super) fn finish(list: &ID3D12GraphicsCommandList, buffer: &ID3D12Resource) {
    // SAFETY: the immediately preceding guard placed this buffer in PREDICATION.
    unsafe {
        list.SetPredication(None::<&ID3D12Resource>, 0, D3D12_PREDICATION_OP_EQUAL_ZERO);
        list.ResourceBarrier(&[transition(buffer, D3D12_RESOURCE_STATE_PREDICATION, D3D12_RESOURCE_STATE_COMMON)]);
    }
}

#[test]
fn vehicle_header_shader_compiles() {
    assert!(!shader().unwrap().is_empty());
}

#[test]
fn dim_vehicle_header_requires_the_exact_surron_and_full_size_sdr() {
    use crate::emoto::Bike;
    use PresentPath::{Game, Generated, GeneratorInput};
    for (bike, offset) in [(Bike::Light, 0), (Bike::Ultra, MANCHEZ)] {
        for path in [Game, Generated, GeneratorInput] {
            let input = if matches!(path, GeneratorInput) { INPUT } else { 0 };
            let exact = FADE | offset | input;
            assert_eq!(mode_for(path, bike, 0, [302, 73], false, || true), Some(exact));
            // Pending checks can only copy the neutral progress card.
            assert_eq!(mode_for(path, bike, 0, [604, 146], true, || panic!()), Some(exact | CHECKING));
            let fallback = (input == 0).then_some(0);
            assert_eq!(mode_for(path, bike, 0, [604, 146], false, || false), fallback);
            for (kind, w, h) in [(0, 301, 73), (0, 302, 72), (1, 604, 146), (2, 604, 146), (3, 604, 146)] {
                assert_eq!(mode_for(path, bike, kind, [w, h], false, || true), fallback);
            }
        }
    }
    for bike in Bike::ALL {
        if !matches!(bike, Bike::Light | Bike::Ultra) {
            assert_eq!(mode_for(Game, bike, 0, [604, 146], false, || true), Some(0));
            for checking in [true, false] {
                assert_eq!(mode_for(GeneratorInput, bike, 0, [604, 146], checking, || true), None);
            }
        }
    }
}

#[test]
fn fading_donor_strokes_require_both_rows_and_a_confirmed_mount() {
    use crate::emoto::Bike;
    use PresentPath::{Game, Generated, GeneratorInput};
    let [gap, side, maker, model] = (QUIET | PAIRED).to_le_bytes();
    assert_eq!([gap, side], [56, 60]); // the early, sunlit test is unchanged
    let matches = |mode: Option<u32>, [top, bottom]: [u8; 2]| {
        mode.is_some_and(|flags| flags & (CHECKING | FADE) == FADE)
            && top >= maker && bottom >= model
    };
    // Menu 15 RC4. Nearest samples of the 720p captures projected onto
    // the reference grid, counting only pairs with a quiet local gutter.
    for (bike, votes) in [
        (Bike::Light, [31, 30]), // 137, the far margin is already showing the wall
        (Bike::Light, [32, 32]), // 138
        (Bike::Light, [20, 28]), // 139, final faint text
        (Bike::Ultra, [22, 30]), // 148, generated Manchez blend
    ] {
        for path in [Game, Generated, GeneratorInput] {
            let mode = |checking, confirmed| mode_for(path, bike, 0, [302, 73], checking, || confirmed);
            assert!(matches(mode(false, true), votes));
            assert!(!matches(mode(true, true), votes));
            assert!(!matches(mode(false, false), votes));
        }
    }
    for counts in [
        [9, 5],    // Light 140, wall after the card is gone
        [14, 21],  // Ultra 147 and 149, replacement alone
        [12, 10],  // Ultra 157, transition into the next HUD
        [0, 0],    // solid bands have no matching cutouts
        [maker - 1, 32], [32, model - 1],
    ] {
        assert!(!matches(Some(FADE), counts));
    }
}

#[test]
fn both_fades_match_signed_letter_shapes_across_slopes_and_stripes() {
    use crate::emoto::Bike;
    use PresentPath::{Game, Generated, GeneratorInput};
    // Scores below are signed (before adding the shader's cap per lane).
    let aligned = |flags, [top, bottom, maker, model]: [i32; 4]| {
        let [mode, cap, mean, pairs] = shader_mode(flags).to_le_bytes().map(i32::from);
        assert_eq!(mode as u32, flags);
        cap > 0 && maker.min(model) >= pairs && top.min(bottom) >= 32 * mean
            && top + bottom >= 32 * cap
    };
    // Menu 16/17 RC4. Project each 720p recording to the 1440p card
    // footprint. Both pending checks and confirmed mounts retain their
    // own header, never a name for a pending check.
    for path in [Game, Generated, GeneratorInput] {
        for checking in [false, true] {
            for (bike, votes) in [
                (Bike::Light, [294, 316, 28, 18]), // Menu 16 frame 37
                (Bike::Light, [208, 297, 25, 14]), // Menu 17 frame 41
                (Bike::Light, [229, 181, 22, 21]), // frame 160
                (Bike::Ultra, [162, 300, 24, 29]), // frame 34
                (Bike::Ultra, [133, 305, 16, 22]), // frame 149
                (Bike::Light, [252, 306, 21, 27]), // Menu 19 frame 98, still checking
                (Bike::Ultra, [156, 312, 21, 30]), // Menu 19 frame 171, generated blend
                (Bike::Ultra, [184, 300, 21, 29]), // frame 172
            ] {
                let flags = mode_for(path, bike, 0, [403, 97], checking, || true).unwrap();
                assert_eq!(flags & CHECKING != 0, checking);
                assert!(aligned(flags, votes));
            }
        }
        for (kind, size, confirmed) in [(0, [403, 97], false), (0, [301, 73], true), (3, [403, 97], true)] {
            let flags = mode_for(path, Bike::Light, kind, size, false, || confirmed);
            assert!(!flags.is_some_and(|mode| aligned(mode, [384, 384, 32, 32])));
        }
    }
    for votes in [
        [-56, 56, 7, 0],   // Light 40, sloping wall
        [62, 23, 17, 14],  // Light 42, new plate
        [38, 72, 8, 11],   // Light 161, road stripes
        [60, 171, 15, 22], // Ultra 33, new plate
        [0, 0, 32, 32],    // bands or stripes repeated in the gutter
        [95, 384, 32, 32], [384, 95, 32, 32], [192, 191, 32, 32],
        [384, 384, 9, 32], [384, 384, 32, 9],
    ] {
        assert!(!aligned(FADE, votes));
    }
}

#[test]
fn early_header_needs_both_donor_rows_and_clear_gutters_even_on_bright_scenery() {
    let enough = |counts: [u8; 4], min: u32| counts.into_iter().zip(min.to_le_bytes()).all(|(n, limit)| n >= limit);
    let first = |letters, gaps, sides| enough(letters, FAINT) && enough([gaps, sides, 0, 0], QUIET);
    // Decoded 720p proxies of the measured SDR frames, with votes in
    // maker/model stem order followed by maker/model row coverage.
    let sunlit = [19, 19, 35, 37]; // Menu 12 Ultra, frame 35
    assert!(first(sunlit, 64, 64));
    assert!(first([27, 21, 62, 56], 64, 64)); // Menu 10 Light, frame 33
    assert!(!first([6, 0, 17, 0], 64, 61)); // Menu 12 Ultra, frame 34
    assert!(!first([7, 0, 6, 24], 61, 52)); // Menu 12 Light, frame 34
    assert!(!first([0, 0, 64, 64], 64, 64));
    for index in 0..4 {
        let mut short = sunlit;
        short[index] = FAINT.to_le_bytes()[index] - 1;
        assert!(!first(short, 64, 64));
    }
    assert!(!first(sunlit, 55, 64));
    assert!(!first(sunlit, 64, 59));
}

#[test]
fn manchez_fade_needs_local_strokes_and_both_rows_inside_dark_margins() {
    // Reference for the shader's four independent votes. The 720p capture
    // is a proxy for the source pixels, not a second runtime detector.
    let matches = |margins: [u8; 2], letters: [u8; 4]| {
        margins[0] >= 56 && margins[1] >= 60
            && letters.into_iter().zip(STRONG.to_le_bytes()).all(|(n, min)| n >= min)
    };
    // Menu 11 Ultra frame 31. Neither row cleared its bright threshold.
    let fade = [25, 20, 51, 46];
    assert!(matches([64, 64], fade));
    for unrelated in [
        [0, 0, 0, 0],       // empty slot
        [0, 0, 64, 64],     // two bands
        [25, 0, 51, 0],     // single line
        [25, 15, 51, 46],   // unrelated lower lettering
        [15, 20, 51, 46],   // unrelated maker
        [25, 20, 23, 46],   // narrow upper strokes
        [25, 20, 51, 23],   // narrow lower strokes
    ] {
        assert!(!matches([64, 64], unrelated));
    }
    assert!(!matches([55, 64], fade));
    assert!(!matches([64, 59], fade));
}
