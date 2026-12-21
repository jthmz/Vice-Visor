//! Match the game's two-line vehicle header in the presented frame. The
//! stock renderer doesn't expose a per-vehicle name setter. A single GPU
//! group checks the card before a conditional copy. There is no readback,
//! global vehicle rename, timer-based mask, or change to the minimap.
use super::Texel;
use crate::host::{self, Host, transition};
use std::sync::{Mutex, OnceLock};
use windows::Win32::Graphics::Direct3D12::*;

#[derive(Clone, Copy)]
pub(crate) enum PresentPath { Game, Generated }

const SHADER: &str = r#"
cbuffer Header : register(b0) {
    uint width;
    uint height;
    uint pitch;
    uint formatKind;
    uint mode; // 0 bright only, 1/2 checking Sanchez/Manchez, otherwise packed Ultra minima
};
RWStructuredBuffer<uint> scratch : register(u0);
groupshared uint counts;
groupshared uint letters;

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
[numthreads(64, 1, 1)]
void main(uint i : SV_GroupIndex) {
    if (i == 0u) { counts = 0u; letters = 0u; }
    GroupMemoryBarrierWithGroupSync();
    // A fading card still shows the narrow stems of MAIBATSU and ANCHEZ.
    // The two checking modes can only copy the neutral F10 progress card.
    // A confirmed Ultra needs additional row and margin tests below.
    bool checking = mode == 1u || mode == 2u;
    bool ultra = mode > 2u;
    if (checking || ultra) {
        static const uint makerX[7] = {109, 117, 134, 141, 166, 186, 192};
        static const uint modelX[6] = {135, 142, 148, 160, 167, 173};
        static const uint makerY[4] = {18, 21, 24, 28};
        static const uint modelY[4] = {46, 49, 52, 56};
        if (i < 52u) {
            bool upper = i < 28u;
            uint col = upper ? makerX[(i / 4u) % 7u] : modelX[((i / 4u) - 7u) % 6u] + (mode == 1u ? 0u : 1u);
            uint row = upper ? makerY[i % 4u] : modelY[i % 4u];
            float stem = max(green(col, row), max(green(col - 1u, row), green(col + 1u, row)));
            float surround = max(green(col - 3u, row), green(col + 3u, row));
            float contrast = upper ? 6.0 : 12.0;
            if (stem > surround + contrast + (ultra ? 4.0 : 0.0))
                InterlockedAdd(letters, upper ? 1u : 256u);
        }
    }
    if (checking) {
        GroupMemoryBarrierWithGroupSync();
        if (i == 0u) {
            scratch[0] = (letters & 255u) >= 12u && (letters >> 8u) >= 18u ? 1u : 0u;
            scratch[1] = 0u;
        }
        return;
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
    if (ultra) {
        // Dim strokes must also span both full rows. Narrow vertical bars
        // or a pair of solid bands cannot pass on their own.
        uint coverage = (maker > gap + 16.0 ? 65536u : 0u)
                      + (model > gap + 24.0 ? 16777216u : 0u);
        InterlockedAdd(letters, coverage);
    }
    GroupMemoryBarrierWithGroupSync();
    if (i == 0u) {
        bool margins = ((counts >> 16u) & 255u) >= 56u && (counts >> 24u) >= 60u;
        bool bright = (counts & 255u) >= 24u && ((counts >> 8u) & 255u) >= 24u;
        bool fading = ultra && all(votes(letters) >= votes(mode));
        scratch[0] = margins && (bright || fading) ? 1u : 0u;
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
    // One scratch buffer per submission queue. Each list takes it from
    // COMMON and leaves it in COMMON. Older sizes retire with their lists.
    scratch: [Mutex<Option<(u64, ID3D12Resource)>>; 2],
}

impl Pass {
    fn new(device: &ID3D12Device) -> windows::core::Result<Self> {
        let root = host::root_signature_from_params(device, &[
            host::root_param_constants(0, 5),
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
        Ok(Self { root, pso, scratch: [const { Mutex::new(None) }; 2] })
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
const ULTRA_FADE: u32 = u32::from_le_bytes([16, 16, 24, 24]);

// The low-contrast measurements are for the Ultra Bee's Manchez name at
// 1080p or larger in SDR. A bridged HUD frame retains the bright test.
fn mounted_mode(bike: crate::emoto::Bike, kind: u32, width: u32, height: u32,
                confirmed: impl FnOnce() -> bool) -> u32 {
    if bike == crate::emoto::Bike::Ultra && kind == 0 && width >= 302 && height >= 73 && confirmed() {
        ULTRA_FADE
    } else {
        0
    }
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
    let buffer = pass.buffer(host, path, layout.Offset + u64::from(f.RowPitch) * u64::from(f.Height))?;
    let kind = match texel {
        Texel::Rgba8 | Texel::Bgra8 => 0,
        Texel::Rgb10a2 if pq => 3,
        Texel::Rgb10a2 => 1,
        Texel::Rgba16f => 2,
    };
    let mode = match notice {
        super::nameplate::Header::Mounted(n) =>
            mounted_mode(n.plate.bike, kind, f.Width, f.Height, || n.confirmed_ride()),
        super::nameplate::Header::Checking(check) => match check.bike {
            crate::emoto::Bike::Light | crate::emoto::Bike::Volta => 1,
            _ => 2,
        },
    };
    let params = [f.Width, f.Height, f.RowPitch / 4, kind, mode];
    let area = D3D12_BOX { left: x, top: y, front: 0, right: x + f.Width, bottom: y + f.Height, back: 1 };
    // Creating the first pipeline, texture or upload can outlast a pose.
    // Revalidate the exact spawn before changing any command-list state.
    if !notice.valid() { return None; }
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
        list.SetComputeRoot32BitConstants(0, 5, params.as_ptr().cast(), 0);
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
fn dim_vehicle_header_requires_confirmed_ultra_and_full_size_sdr() {
    use crate::emoto::Bike;
    assert_eq!(mounted_mode(Bike::Ultra, 0, 302, 73, || true), ULTRA_FADE);
    assert_eq!(mounted_mode(Bike::Ultra, 0, 604, 146, || false), 0);
    for bike in Bike::ALL {
        if bike != Bike::Ultra {
            assert_eq!(mounted_mode(bike, 0, 604, 146, || true), 0);
        }
    }
    for (kind, w, h) in [(0, 301, 73), (0, 302, 72), (1, 604, 146), (2, 604, 146), (3, 604, 146)] {
        assert_eq!(mounted_mode(Bike::Ultra, kind, w, h, || true), 0);
    }
}

#[test]
fn manchez_fade_needs_local_strokes_and_both_rows_inside_dark_margins() {
    // Reference for the shader's four independent votes. The 720p capture
    // is a proxy for the source pixels, not a second runtime detector.
    let matches = |mode: u32, margins: [u8; 2], letters: [u8; 4]| {
        mode > 2 && margins[0] >= 56 && margins[1] >= 60
            && letters.into_iter().zip(mode.to_le_bytes()).all(|(n, min)| n >= min)
    };
    // Menu 11 Ultra frame 31. Neither row cleared its bright threshold.
    let fade = [25, 20, 51, 46];
    assert!(matches(ULTRA_FADE, [64, 64], fade));
    for other in [0, 1, 2] {
        assert!(!matches(other, [64, 64], fade));
    }
    for unrelated in [
        [0, 0, 0, 0],       // empty slot
        [0, 0, 64, 64],     // two bands
        [25, 0, 51, 0],     // single line
        [25, 15, 51, 46],   // unrelated lower lettering
        [15, 20, 51, 46],   // unrelated maker
        [25, 20, 23, 46],   // narrow upper strokes
        [25, 20, 51, 23],   // narrow lower strokes
    ] {
        assert!(!matches(ULTRA_FADE, [64, 64], unrelated));
    }
    assert!(!matches(ULTRA_FADE, [55, 64], fade));
    assert!(!matches(ULTRA_FADE, [64, 59], fade));
}
