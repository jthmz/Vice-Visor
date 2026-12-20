//! Rigid e-moto parts on a private scene copy. The same picture feeds
//! direct presentation, generation, frame warp and capture. Never draw
//! into the title's color, history, depth, velocity or UI planes.
use super::{Asset, Vertex};
use crate::dlssfg::{BikeInputs, View, INPUT_REST};
use crate::host::{Host, transition};
use crate::hostmem::Pool;
use crate::resource::HostTexture;
use std::sync::{Arc, Mutex, OnceLock, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, Instant};
use windows::core::{Result, s};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::{Direct3D::ID3DBlob, Direct3D12::*, Dxgi::Common::*};

mod shadow;

const SHADER: &str = include_str!("draw.hlsl");
const FLIGHTS: usize = 4;
const WORDS: u32 = 40;
// Rig-wide meter, sunlight, projection bounds and two tire footprints.
// Reach and lamp state plus the descriptor table take us to 63 of 64 root DWORDs.
const LIGHT_WORDS: u32 = 20;
const CONTROL_WORDS: u32 = 2;
const CAST_SIZE: u32 = 256;
// draw.hlsl uses a fixed 256-texel grid for road coverage, bilinear
// blockage and the half-texel border around its four integer taps.
const _: () = assert!(CAST_SIZE == 256);
const CAST_FORMAT: DXGI_FORMAT = DXGI_FORMAT_R8G8_UNORM;
type Constants = [[f32; 4]; 10];
type Lighting = [[f32; 4]; 5];
const _: () = assert!(size_of::<Vertex>() == 28 && size_of::<Constants>() == WORDS as usize * 4);
const _: () = assert!(size_of::<Lighting>() == LIGHT_WORDS as usize * 4
    && WORDS + LIGHT_WORDS + CONTROL_WORDS + 1 <= 64);

fn lamp_mode(frame: &super::Frame) -> f32 {
    if !frame.mounted || !matches!(frame.bike, Some(super::Bike::Light | super::Bike::Ultra))
        || frame.front_in == 0 || frame.rear_in == 0
    {
        return 0.;
    }
    // Photo Studio changes only the camera. Preserve the brake brightness
    // of the captured pose without polling the camera controls for input.
    if frame.braking { 2. } else { 1. }
}

struct Pass {
    root: ID3D12RootSignature,
    pipeline: ID3D12PipelineState,
    caster: ID3D12PipelineState,
}

// DXBC is device and resolution independent. A remount or a changed
// backbuffer may need new resources but must not recompile these shaders.
pub(super) fn shaders() -> Result<&'static [Vec<u8>; 3]> {
    static CODE: OnceLock<[Vec<u8>; 3]> = OnceLock::new();
    if let Some(code) = CODE.get() { return Ok(code); }
    let code = [
        crate::host::compile(SHADER, s!("projectBike"), s!("vs_5_1"))?,
        crate::host::compile(SHADER, s!("shadeBike"), s!("ps_5_1"))?,
        crate::host::compile(SHADER, s!("castBike"), s!("ps_5_1"))?,
    ];
    Ok(CODE.get_or_init(|| code))
}

impl Pass {
    fn new(device: &ID3D12Device, format: DXGI_FORMAT) -> Result<Self> {
        let range = D3D12_DESCRIPTOR_RANGE {
            RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_SRV,
            NumDescriptors: 3,
            ..Default::default()
        };
        let params = [
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE {
                        NumDescriptorRanges: 1, pDescriptorRanges: &range,
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
            },
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    Constants: D3D12_ROOT_CONSTANTS {
                        ShaderRegister: 0, RegisterSpace: 0, Num32BitValues: WORDS + LIGHT_WORDS,
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    Constants: D3D12_ROOT_CONSTANTS {
                        ShaderRegister: 1, RegisterSpace: 0, Num32BitValues: CONTROL_WORDS,
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_VERTEX,
            },
        ];
        let sampler = D3D12_STATIC_SAMPLER_DESC {
            Filter: D3D12_FILTER_MIN_MAG_MIP_LINEAR,
            AddressU: D3D12_TEXTURE_ADDRESS_MODE_BORDER,
            AddressV: D3D12_TEXTURE_ADDRESS_MODE_BORDER,
            AddressW: D3D12_TEXTURE_ADDRESS_MODE_BORDER,
            BorderColor: D3D12_STATIC_BORDER_COLOR_TRANSPARENT_BLACK,
            ComparisonFunc: D3D12_COMPARISON_FUNC_NEVER,
            ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
            ..Default::default()
        };
        let signature = D3D12_ROOT_SIGNATURE_DESC {
            NumParameters: params.len() as u32,
            pParameters: params.as_ptr(),
            NumStaticSamplers: 1, pStaticSamplers: &sampler,
            Flags: D3D12_ROOT_SIGNATURE_FLAG_ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT,
        };
        // SAFETY: the root parameters, their range and the blob live through use.
        let root: ID3D12RootSignature = unsafe {
            let mut blob: Option<ID3DBlob> = None;
            D3D12SerializeRootSignature(&signature, D3D_ROOT_SIGNATURE_VERSION_1, &mut blob, None)?;
            let blob = blob.ok_or_else(windows::core::Error::empty)?;
            let bytes = std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize());
            device.CreateRootSignature(0, bytes)?
        };
        let [vs, ps, cast] = shaders()?;
        let bytecode = |bytes: &[u8]| D3D12_SHADER_BYTECODE {
            pShaderBytecode: bytes.as_ptr().cast(), BytecodeLength: bytes.len(),
        };
        let element = |name, format, at| D3D12_INPUT_ELEMENT_DESC {
            SemanticName: name, Format: format, AlignedByteOffset: at,
            InputSlotClass: D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA,
            ..Default::default()
        };
        let layout = [
            element(s!("POSITION"), DXGI_FORMAT_R32G32B32_FLOAT, 0),
            element(s!("NORMAL"), DXGI_FORMAT_R32G32B32_FLOAT, 12),
            element(s!("COLOR"), DXGI_FORMAT_R8G8B8A8_UNORM, 24),
            element(s!("TRAVEL"), DXGI_FORMAT_R32_FLOAT, 28),
        ];
        let mut blend = D3D12_BLEND_DESC::default();
        // Road shadows and turbine exhaust use premultiplied transparency.
        blend.RenderTarget[0] = D3D12_RENDER_TARGET_BLEND_DESC {
            BlendEnable: true.into(),
            SrcBlend: D3D12_BLEND_ONE, DestBlend: D3D12_BLEND_INV_SRC_ALPHA,
            BlendOp: D3D12_BLEND_OP_ADD,
            SrcBlendAlpha: D3D12_BLEND_ONE, DestBlendAlpha: D3D12_BLEND_INV_SRC_ALPHA,
            BlendOpAlpha: D3D12_BLEND_OP_ADD,
            LogicOp: D3D12_LOGIC_OP_NOOP,
            RenderTargetWriteMask: D3D12_COLOR_WRITE_ENABLE_ALL.0 as u8,
            ..Default::default()
        };
        let mut targets = [DXGI_FORMAT_UNKNOWN; 8];
        targets[0] = format;
        // SAFETY: borrowed root pointer and array storage through creation only.
        let (pipeline, caster) = unsafe {
            let mut desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::transmute_copy(&root),
                VS: bytecode(vs),
                PS: bytecode(ps),
                InputLayout: D3D12_INPUT_LAYOUT_DESC {
                    pInputElementDescs: layout.as_ptr(),
                    NumElements: layout.len() as u32,
                },
                BlendState: blend,
                SampleMask: u32::MAX,
                RasterizerState: D3D12_RASTERIZER_DESC {
                    FillMode: D3D12_FILL_MODE_SOLID,
                    CullMode: D3D12_CULL_MODE_NONE,
                    DepthClipEnable: true.into(),
                    ..Default::default()
                },
                DepthStencilState: D3D12_DEPTH_STENCIL_DESC {
                    DepthEnable: true.into(),
                    DepthWriteMask: D3D12_DEPTH_WRITE_MASK_ALL,
                    DepthFunc: D3D12_COMPARISON_FUNC_GREATER_EQUAL,
                    ..Default::default()
                },
                PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
                NumRenderTargets: 1,
                RTVFormats: targets,
                DSVFormat: DXGI_FORMAT_D32_FLOAT,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                ..Default::default()
            };
            let pipeline = device.CreateGraphicsPipelineState(&desc)?;
            // Same vertex fitting, but write coverage and tallest blocker
            // once per texel regardless of the number of overlapping parts.
            desc.PS = bytecode(cast);
            desc.RTVFormats[0] = CAST_FORMAT;
            desc.DSVFormat = DXGI_FORMAT_UNKNOWN;
            desc.DepthStencilState.DepthEnable = false.into();
            desc.DepthStencilState.DepthWriteMask = D3D12_DEPTH_WRITE_MASK_ZERO;
            desc.BlendState.RenderTarget[0].BlendOp = D3D12_BLEND_OP_MAX;
            desc.BlendState.RenderTarget[0].DestBlend = D3D12_BLEND_ONE;
            (pipeline, device.CreateGraphicsPipelineState(&desc)?)
        };
        Ok(Self { root, pipeline, caster })
    }
}

// Restrict CopyResource to plain matching display formats. Plane zero of
// the guide can be read as a depth SRV only for compatible typed resources
// or typeless backing textures, never a fully typed DSV.
fn formats(color: D3D12_RESOURCE_DESC, depth: D3D12_RESOURCE_DESC,
    size: [u32; 2], render: [u32; 2], format: DXGI_FORMAT, hdr: bool) -> Option<DXGI_FORMAT> {
    for d in [color, depth] {
        if d.Dimension != D3D12_RESOURCE_DIMENSION_TEXTURE2D || d.DepthOrArraySize != 1
            || d.SampleDesc.Count != 1 || d.SampleDesc.Quality != 0 || d.MipLevels != 1 {
            return None;
        }
    }
    if color.Width != u64::from(size[0]) || color.Height != size[1]
        || size.contains(&0) || render.contains(&0)
        || depth.Width < u64::from(render[0]) || depth.Height < render[1]
        || depth.Flags.contains(D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE)
        || (hdr && format != DXGI_FORMAT_R10G10B10A2_UNORM)
    {
        return None;
    }
    let compatible = match color.Format {
        DXGI_FORMAT_R8G8B8A8_TYPELESS | DXGI_FORMAT_R8G8B8A8_UNORM | DXGI_FORMAT_R8G8B8A8_UNORM_SRGB => DXGI_FORMAT_R8G8B8A8_UNORM,
        DXGI_FORMAT_B8G8R8A8_TYPELESS | DXGI_FORMAT_B8G8R8A8_UNORM | DXGI_FORMAT_B8G8R8A8_UNORM_SRGB => DXGI_FORMAT_B8G8R8A8_UNORM,
        DXGI_FORMAT_R10G10B10A2_TYPELESS | DXGI_FORMAT_R10G10B10A2_UNORM => DXGI_FORMAT_R10G10B10A2_UNORM,
        _ => return None,
    };
    if format != compatible { return None; }
    match depth.Format {
        DXGI_FORMAT_R32_FLOAT | DXGI_FORMAT_R32_TYPELESS => Some(DXGI_FORMAT_R32_FLOAT),
        DXGI_FORMAT_R16_UNORM | DXGI_FORMAT_R16_TYPELESS => Some(DXGI_FORMAT_R16_UNORM),
        DXGI_FORMAT_R24G8_TYPELESS => Some(DXGI_FORMAT_R24_UNORM_X8_TYPELESS),
        DXGI_FORMAT_R32G8X24_TYPELESS => Some(DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS),
        _ => None,
    }
}

// Use the same unjittered area for all parts so the wheels cannot change
// brightness as they rotate. Keep samples off the HUD and screen edges.
fn light_meter(parts: &[Constants; 4], size: [u32; 2], src: D3D12_RESOURCE_DESC) -> Option<[f32; 4]> {
    if parts[0][6][3] < 0.5 || size[0] < 64 || size[1] < 64 ||
        src.Flags.contains(D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE) ||
        matches!(src.Format, DXGI_FORMAT_R8G8B8A8_UNORM_SRGB | DXGI_FORMAT_B8G8R8A8_UNORM_SRGB) {
        return None;
    }
    let a = parts[2][3];
    let b = parts[3][3];
    let w = a[3] + b[3];
    if !w.is_finite() || w < 0.1 { return None; }
    let u = (0.5 + 0.5 * (a[0] + b[0]) / w).clamp(0.21, 0.79);
    let v = (0.5 - 0.5 * (a[1] + b[1]) / w).clamp(0.26, 0.81);
    let [width, height] = size.map(|n| n as f32);
    let meter = [u * width, v * height, 0.085 * width, 0.065 * height];
    meter.iter().all(|x| x.is_finite()).then_some(meter)
}

fn resource(host: &Host, desc: D3D12_RESOURCE_DESC, initial: D3D12_RESOURCE_STATES,
    pool: Pool) -> Result<ID3D12Resource> {
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
    let mut output: Option<ID3D12Resource> = None;
    // SAFETY: ordinary committed buffer or texture, initially ours alone.
    unsafe {
        host.device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, initial, None, &mut output)?;
    }
    let output = output.ok_or_else(windows::core::Error::empty)?;
    crate::hostmem::committed(pool, &heap, &output);
    Ok(output)
}

struct Surface {
    size: [u32; 2],
    format: DXGI_FORMAT,
    color: Arc<HostTexture>,
    z: ID3D12Resource,
    cast: ID3D12Resource,
    pass: Pass,
}

impl Drop for Surface {
    fn drop(&mut self) {
        // Host::dsv caches by raw resource address. The color HostTexture
        // can outlive this owner on later presents, so its Drop is too late
        // to retire the view of the separately allocated self-depth target.
        crate::host::invalidate_target_views();
    }
}

impl Surface {
    fn new(host: &Host, size: [u32; 2], format: DXGI_FORMAT) -> Result<Self> {
        let pass = Pass::new(&host.device, format)?;
        let texture = |format, flags, initial| resource(host, D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: u64::from(size[0]), Height: size[1], DepthOrArraySize: 1, MipLevels: 1,
            Format: format, Flags: flags, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            ..Default::default()
        }, initial, Pool::FrameGen);
        let color = texture(format, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET, D3D12_RESOURCE_STATE_COMMON)?;
        let z = texture(DXGI_FORMAT_D32_FLOAT, D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL, D3D12_RESOURCE_STATE_DEPTH_WRITE)?;
        let cast = resource(host, D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: u64::from(CAST_SIZE), Height: CAST_SIZE, DepthOrArraySize: 1, MipLevels: 1,
            Format: CAST_FORMAT, Flags: D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            ..Default::default()
        }, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE, Pool::FrameGen)?;
        Ok(Self { size, format, pass, z, cast, color: Arc::new(HostTexture::own(color, 0)) })
    }
}

#[derive(Default, Clone, Copy)]
struct Region {
    vertex: D3D12_VERTEX_BUFFER_VIEW,
    index: D3D12_INDEX_BUFFER_VIEW,
    bounds: [[f32; 3]; 2],
}

// Conservative frustum check in homogeneous clip coordinates. Behind-camera
// geometry alone must never acknowledge a replacement or hide the donor.
fn in_frustum(mut bounds: [[f32; 3]; 2], c: &Constants, reach: f32) -> bool {
    if c[6][3] == 9. && c[5][3] > 0. {
        // Skids fold under the pod. Cover the 206 mm links and their
        // rounded ends. The forward sweep stays inside the pod's nose.
        bounds[0][1] -= 0.22 * c[4][3];
    }
    if c[5][3] < 0. && (c[6][3] == 1. || c[6][3] == 5.) {
        // Include the wheel-mounted hugger even at the smallest frame
        // scale. Its source lies within 0.38 m of the rear axle in Z.
        for (corner, side) in bounds.iter_mut().zip([-1., 1.]) {
            corner[0] += side * 0.024;
            corner[1] += side * (0.18 + c[4][3].abs());
            corner[2] += side * 0.096;
        }
    }
    if c[5][3] < 0. && [13., 17., 21., 25., 29., 33.].contains(&c[6][3]) {
        // Integrated shells undo Y shear about their seat-to-crown lines.
        let pad = 0.68 * c[4][3].abs();
        bounds[0][1] -= pad;
        bounds[1][1] += pad;
    }
    // Only steering uses this lane as grip lift. The wheels reuse it
    // for contact shading, which must never affect a visibility check.
    if [2., 6., 14., 18., 22., 26., 30., 34.].contains(&c[6][3]) {
        let grip_axis = if [22., 26., 30., 34.].contains(&c[6][3]) { 2 } else { 1 };
        bounds[0][grip_axis] += c[9][3].min(0.);
        bounds[1][grip_axis] += c[9][3].max(0.);
        // The optional height trim is vertical even on Ember, where
        // the fixed grip correction above adjusts longitudinal reach.
        bounds[0][1] += c[4][3].min(0.);
        bounds[1][1] += c[4][3].max(0.);
        bounds[0][2] += reach.min(0.);
        bounds[1][2] += reach.max(0.);
        // Match stabilizeControls on a turned fork. Its blend only moves
        // positive heights, in the direction of the shear. Omitting this
        // can cull the last visible grip at the edge of a close camera.
        let height = bounds[1][1].max(0.);
        let dot_y = |row: usize| (0..3).map(|i| c[row][i] * c[5][i]).sum::<f32>();
        let factor = height * c[5][3] / dot_y(5).max(1e-8);
        for axis in [0, 2] {
            let shift = dot_y(4 + axis) * factor;
            bounds[0][axis] += shift.min(0.);
            bounds[1][axis] += shift.max(0.);
        }
        bounds[1][1] += height * (c[5][3] - 1.).max(0.);
    }
    let mut inside = [false; 6];
    for corner in 0..8 {
        let p = [bounds[corner & 1][0], bounds[(corner >> 1) & 1][1], bounds[(corner >> 2) & 1][2], 1.0];
        let [x, y, z, w] = std::array::from_fn(|column| {
            (0..4).map(|row| p[row] * c[row][column]).sum::<f32>()
        });
        for (hit, visible) in inside.iter_mut().zip([x >= -w, x <= w, y >= -w, y <= w, z >= 0.0, z <= w]) {
            *hit |= visible;
        }
    }
    inside.into_iter().all(|hit| hit)
}

fn rig_in_frustum(ranges: &[Region; 4], parts: &[Constants; 4], reach: f32) -> bool {
    ranges.iter().zip(parts).any(|(part, c)| in_frustum(part.bounds, c, reach))
}

// A guest can keep a picture on screen, never a donor visibility probe.
fn draw_in_frustum(anchor: bool, visible_stands: usize, probe_only: bool) -> bool {
    anchor || (!probe_only && visible_stands != 0)
}

// The private upload carries one extra scalar. On-disk VVBK vertices stay
// unchanged. Negative means linear swingarm travel, 0..1 is the share of
// travel on rigid hardware, 2 is the tire hugger and 3 the skid plate.
#[repr(C)]
#[derive(Clone, Copy)]
struct DrawVertex {
    source: Vertex,
    travel: f32,
}
const _: () = assert!(size_of::<DrawVertex>() == 32);

// The Volta chain starts at the motor, not at the swingarm pivot. Give
// each whole island one affine transform. The pins travel with the chain,
// the caliper and adjusters with the axle, the controls with the frame.
fn volta_joint([lo, hi, top]: [f32; 3], rgba: [u8; 4]) -> f32 {
    if top > 0.67 { return 0.; }
    if matches!(rgba, [181,134,70,_]) && hi - lo < 0.009 {
        return ((0.5 * (lo + hi) + 0.026) / -0.604).clamp(0., 1.);
    }
    if lo < -0.60 && hi > -0.05 { return -2.; } // Both runs of chain
    if hi < -0.50 { return 1.; }
    let bracket = hi < -0.195 && hi - lo < 0.020 && (0.409..0.413).contains(&top);
    if lo < -0.50 || bracket { return -1.; } // Arm and guard
    if (-0.29..-0.22).contains(&lo) && hi < -0.145 { return -3.; } // Coil and clevis
    0.
}

// Ember's pinion and arm have different centres. Only the spring, rod,
// canister and three collars follow the lower mount on the moving arm.
fn ember_joint([lo, hi, top]: [f32; 3], rgba: [u8; 4]) -> f32 {
    if top > 0.815 { return 0.; }
    if matches!(rgba, [206,147,81,_]) && hi - lo < 0.009 {
        return ((0.5 * (lo + hi) + 0.114) / -0.628).clamp(0., 1.);
    }
    if lo < -0.60 && hi > -0.15 && top < 0.55 { return -2.; }
    if hi < -0.55 { return 1.; }
    if lo < -0.35 && top < 0.55 { return -1.; }
    if (-0.32..-0.23).contains(&lo) && hi < -0.135 {
        if top < 0.46 { return -1.; } // Lower clevis
        if top > 0.49 { return -3.; }
    }
    0.
}

// The XE chain runs from -134 mm to -640 mm. Its upper and lower runs
// swivel independently of the swingarm. Keep the low pegs fixed to the frame.
fn arctic_joint([lo, hi, top]: [f32; 3], rgba: [u8; 4]) -> f32 {
    if top > 0.810 { return 0.; }
    if matches!(rgba, [196,172,147,_]) {
        if hi - lo > 0.10 { return -2.; }
        return ((0.5 * (lo + hi) + 0.134) / -0.506).clamp(0., 1.);
    }
    if hi < -0.51 { return 1.; }
    if lo < -0.35 && top < 0.64 { return -1.; }
    if (-0.29..-0.17).contains(&lo) && hi < -0.09 && top > 0.49 { return -3.; }
    0.
}

// A nonlinear bend inside the long, narrow swingarm faces can reverse
// triangles. Classify whole connected components once instead, including
// duplicates at hard normal seams. Only called after index validation.
fn rear_joints(vertices: &mut [DrawVertex], indices: &[u16], bike: super::Bike) {
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while i != parent[i] {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let mut parent: Vec<_> = (0..vertices.len()).collect();
    let mut seams = std::collections::HashMap::with_capacity(vertices.len());
    for (i, v) in vertices.iter().enumerate() {
        let p = v.source.position.map(|n| (n * 1e6).round() as i32);
        let [r,g,b,_] = v.source.rgba;
        parent[i] = *seams.entry((p, [r,g,b])).or_insert(i);
    }
    for tri in indices.chunks_exact(3) {
        let a = root(&mut parent, tri[0] as usize);
        for &index in &tri[1..] {
            let b = root(&mut parent, index as usize);
            parent[b] = a;
        }
    }
    let mut bounds = vec![[f32::MAX, f32::MIN, f32::MIN]; vertices.len()];
    for (i, v) in vertices.iter().enumerate() {
        let [_,y,z] = v.source.position;
        let e = &mut bounds[root(&mut parent, i)];
        e[0] = e[0].min(z);
        e[1] = e[1].max(z);
        e[2] = e[2].max(y);
    }
    let (drive, rear) = match bike {
        super::Bike::Light => (-0.122, -0.6275),
        super::Bike::Ultra => (-0.166, -0.690),
        super::Bike::Volta | super::Bike::Ember | super::Bike::Arctic => {
            let joint = match bike {
                super::Bike::Ember => ember_joint,
                super::Bike::Arctic => arctic_joint,
                _ => volta_joint,
            };
            for (i, v) in vertices.iter_mut().enumerate() {
                v.travel = joint(bounds[root(&mut parent, i)], v.source.rgba);
            }
            return;
        }
    };
    for (i, v) in vertices.iter_mut().enumerate() {
        let [lo,hi,top] = bounds[root(&mut parent, i)];
        // Chain links carry a constant weight per link, capped at the
        // sprockets. Rear axle nuts and the caliper travel with the hub.
        // Use whole islands. The upper hugger sits above the general arm
        // cutoff, and both narrow brackets must move with the shell.
        let trim = matches!(v.source.rgba, [29,31,35,_]);
        v.travel = if trim && lo > -0.550 && hi < -0.230 && top < 0.660 {
            2.
        } else if trim && lo > -0.160 && hi > 0.195 && top < 0.580 {
            3.
        } else if top > 0.565 {
            0.
        } else if matches!(v.source.rgba, [196,172,147,_]) && hi < -0.08 {
            ((0.5 * (lo + hi) - drive) / (rear - drive)).clamp(0., 1.)
        } else if hi < rear + 0.09 {
            1.
        } else if lo < -0.272 {
            -1.
        } else { 0. };
    }
}

// A single immutable GPU-local buffer per model. The staging resource lives
// only through the first flight, never streamed once per camera update.
struct Mesh {
    source: Arc<Asset>,
    buffer: ID3D12Resource,
    ranges: [Region; 4],
}

impl Mesh {
    fn new(host: &Host, frame: &super::Frame, chain: Option<&[Vertex]>) -> Result<(Self, ID3D12Resource)> {
        let asset = &frame.asset;
        let mut vertices = asset.parts.each_ref().map(|p| p.vertices.as_slice());
        if let Some(chassis) = chain {
            if chassis.len() != vertices[0].len() { return Err(windows::core::Error::empty()); }
            vertices[0] = chassis;
        }
        let mut ranges = [Region::default(); 4];
        let mut total = 0u64;
        for ((range, part), points) in ranges.iter_mut().zip(&asset.parts).zip(vertices) {
            if part.vertices.is_empty() || part.vertices.len() > 65536 ||
                part.indices.is_empty() || part.indices.len() > 3_000_000 ||
                part.indices.len() % 3 != 0 || part.indices.iter().any(|&i| i as usize >= part.vertices.len()) {
                return Err(windows::core::Error::empty());
            }
            let v = (part.vertices.len() * size_of::<DrawVertex>()) as u32;
            let i = size_of_val(part.indices.as_slice()) as u32;
            range.bounds = [points[0].position; 2];
            for vertex in points {
                for (axis, value) in vertex.position.into_iter().enumerate() {
                    range.bounds[0][axis] = range.bounds[0][axis].min(value);
                    range.bounds[1][axis] = range.bounds[1][axis].max(value);
                }
            }
            range.vertex = D3D12_VERTEX_BUFFER_VIEW {
                BufferLocation: total, SizeInBytes: v, StrideInBytes: size_of::<DrawVertex>() as u32,
            };
            total += u64::from(v);
            range.index = D3D12_INDEX_BUFFER_VIEW {
                BufferLocation: total, SizeInBytes: i, Format: DXGI_FORMAT_R16_UINT,
            };
            total = (total + u64::from(i) + 3) & !3;
        }
        let buffer = resource(host, D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: total, Height: 1, DepthOrArraySize: 1, MipLevels: 1,
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            ..Default::default()
        }, D3D12_RESOURCE_STATE_COPY_DEST, Pool::Geometry)?;
        let mut upload = vertices.map(|points| points.iter().map(|&source|
            DrawVertex { source, travel: 0. }).collect::<Vec<_>>());
        if let Some(bike) = frame.bike && frame.front_in != 0 && frame.rear_in != 0 {
            rear_joints(&mut upload[0], &asset.parts[0].indices, bike);
            if chain.is_some() {
                for (i, v) in upload[0].iter_mut().enumerate() {
                    if let Some(travel) = super::chain::travel(i, v.source.position[2]) {
                        v.travel = travel;
                    }
                }
            }
            // Reuse TRAVEL on the steering assembly. A value of four
            // marks the blade, including its stripes, on both draw paths.
            for v in &mut upload[1] {
                if super::fitting::front_blade(bike, &v.source) { v.travel = 4.; }
            }
        }
        let (staging, mapped) = host.upload_buffer(Pool::Upload, total).ok_or_else(windows::core::Error::empty)?;
        // SAFETY: the exact byte spans of the validated slices above occupy
        // disjoint ranges in the freshly mapped upload. DrawVertex is repr(C).
        unsafe {
            let base = buffer.GetGPUVirtualAddress();
            for ((r, part), data) in ranges.iter_mut().zip(&asset.parts).zip(&upload) {
                let to = mapped.add(r.vertex.BufferLocation as usize);
                std::ptr::copy_nonoverlapping(data.as_ptr().cast::<u8>(), to, r.vertex.SizeInBytes as usize);
                let to = mapped.add(r.index.BufferLocation as usize);
                std::ptr::copy_nonoverlapping(part.indices.as_ptr().cast::<u8>(), to, r.index.SizeInBytes as usize);
                r.vertex.BufferLocation += base;
                r.index.BufferLocation += base;
            }
            staging.Unmap(0, None);
        }
        Ok((Self { source: asset.clone(), buffer, ranges }, staging))
    }
}

// Column-major glTF transforms become rows for VODKA's row-vector math.
// Fold the camera translation in double precision before uploading floats.
// Cofactors transform normals correctly even with unequal axis scales.
fn constants(m: &[f32; 16], view: &View, size: [u32; 2], render: [u32; 2],
    jitter: [f32; 2], inverted: bool, paper_white: f32) -> Option<Constants> {
    let mut c = [[0.0; 4]; 10];
    for row in 0..4 {
        let mut eye = [0.0; 4];
        for j in 0..4 {
            for k in 0..4 {
                eye[j] += f64::from(m[row*4 + k]) * view.from_world[k][j];
            }
        }
        for j in 0..4 {
            c[row][j] = (0..4).map(|k| eye[k] * view.to_clip[k][j]).sum::<f64>() as f32;
        }
    }
    for i in 0..3 {
        let a = ((i + 1) % 3) * 4;
        let b = ((i + 2) % 3) * 4;
        for j in 0..3 {
            let u = (j+1)%3;
            let v = (j+2)%3;
            c[4+i][j] = m[a+u] * m[b+v] - m[a+v] * m[b+u];
        }
    }
    let det = (0..3).map(|j| c[4][j] * m[j]).sum::<f32>();
    if !det.is_finite() || det == 0.0 { return None; }
    for row in &mut c[4..7] {
        for n in &mut row[..3] { *n /= det; }
    }
    for j in 0..3 { c[7][j] = (view.to_world[3][j] - f64::from(m[12+j])) as f32; }
    let distance = c[7][0].hypot(c[7][1]).hypot(c[7][2]);
    if !(0.001..=400.0).contains(&distance) { return None; }
    for j in 0..3 { c[7][j] /= distance; }
    c[7][3] = paper_white;
    c[8] = [
        render[0] as f32 / size[0] as f32,
        render[1] as f32 / size[1] as f32,
        render[0] as f32 - 1.0,
        render[1] as f32 - 1.0,
    ];
    c[9] = [jitter[0], jitter[1], if inverted { 1.0 } else { 0.0 }, 0.0];
    c.iter().flatten().all(|v| v.is_finite()).then_some(c)
}

// The two compact wheels have measured radii below the Bees' range.
// Keep the same millimetre tolerance as the matched-rig gate.
fn reviewed_radius(radius: f32) -> bool {
    (0.30..=0.34).contains(&radius) || matches!((radius * 1000.).round() as i32, 291 | 297 | 347)
}

// The two Bees have a nominal 19-inch bead. Model-space radii are
// measured about the local X axle. Keep the hub, tire OD and brake rotor
// fixed, so changing a rim never changes the contact patch or spin rate.
fn rim_profile(m: &[f32; 16], inches: u8, outer_radius: f32) -> [f32; 2] {
    if !matches!(inches, 16 | 17 | 18 | 19 | 21) || !reviewed_radius(outer_radius) {
        return [0.; 2];
    }
    // This part's scale can differ from the frame's. Measure a radial
    // column of the actual wheel matrix, including any calibration.
    let scale = (m[4]*m[4] + m[5]*m[5] + m[6]*m[6]).sqrt();
    if !(0.5..=2.).contains(&scale) { return [0.; 2]; }
    // Front and rear Volta beads were measured separately. Keep the two
    // transition radii in sync with fitRim's plateaus in draw.hlsl.
    let size = f32::from(inches) / scale;
    let (delta, inner, outer, taper) = match (outer_radius * 1000.).round() as i32 {
        347 => (0.0127 * (size - 21.), 0.248, 0.278, 0.320),
        340 => (0.0127 * (size - 19.), 0.222, 0.253, 0.315),
        319 => (0.0127 * (size - 18.), 0.214, 0.244, 0.295),
        297 => (0.0127 * size - 0.22543, 0.212, 0.238, 0.280),
        291 => (0.0127 * (size - 16.), 0.190, 0.216, 0.265),
        _ => (0.0127 * (size - 19.), 0.222, 0.248, 0.285),
    };
    if delta.abs() < 1e-6 { return [0.; 2]; }
    // Leave the knobbies alone at normal scale. On small meshes allow the
    // sidewall to taper farther out, stopping short of the outermost tread.
    // Bound the slope of both ramps in draw.hlsl so radii never fold over.
    let end = (outer + delta / 0.8).clamp(taper, outer_radius - 0.0015);
    let rotor = if matches!((outer_radius * 1000.).round() as i32, 319 | 340 | 347) { 0.136 } else { 0.125 };
    [delta.clamp(-0.8 * (inner - rotor), 0.8 * (end - outer)), end]
}

// The Y column follows the fixed front footprint even at steering lock.
// Compensate its height perpendicular to the X/Z clamp plane. The shader
// separately removes its two shear components on the rigid controls.
fn crown_ratio(m: &[f32; 16]) -> f32 {
    let x = [m[0], m[1], m[2]];
    let y = [m[4], m[5], m[6]];
    let z = [m[8], m[9], m[10]];
    let projection = |v| super::dot(y,v) / super::dot(v,v).max(1e-8);
    let (a, b) = (projection(x), projection(z));
    let vertical = std::array::from_fn(|i| y[i] - a*x[i] - b*z[i]);
    let ratio = (super::dot(x,x) / super::dot(vertical,vertical)).sqrt();
    // The two measured forks retain more than 2/3 of nominal length
    // on compression. Also bound the transition derivative in draw.hlsl.
    if ratio.is_finite() { ratio.clamp(0.6, 1.6) } else { 1. }
}

// fitting::place keeps the hub and crown aligned through rear suspension
// travel. Retain the chassis proportions through that travel. The rider
// contact planes are already fitted in fitting::shoe_datum.
fn rider_fit(bike: super::Bike, m: &[f32; 16]) -> [f32; 2] {
    let axis = |i: usize| m[i].hypot(m[i + 1]).hypot(m[i + 2]);
    let ratio = axis(0) / axis(4);
    if !ratio.is_finite() { return [0., 0.]; }
    // Preserve rider scale for the unscaled wheel-mounted hugger. In
    // the 80..120% fit range the two negative bands never overlap.
    let scale = axis(0).clamp(0.80, 1.20);
    let change = super::fitting::chassis_ratio(bike) * ratio - 1.;
    match bike {
        super::Bike::Light => [change.clamp(-0.34, 0.60), -scale],
        super::Bike::Ultra => [change.clamp(-0.29, 0.36), -2. * scale],
        // A rigid height about the seat-to-crown line raises the platforms
        // 14 cm at normal Sanchez sag. Cap over-correction at hard bottom-out.
        super::Bike::Volta => [(1.10 * ratio - 1.).clamp(-0.34, 0.12), -scale],
        // Preserve the 378 mm seat while matching the same Manchez peg height.
        super::Bike::Ember => [(1.047 * ratio - 1.).clamp(-0.30, 0.39), -scale],
        // The XE uses full-size rider contacts. Its rear hub sits 480 mm
        // below the seat-to-crown line and travels from -200 to +150 mm.
        super::Bike::Arctic => [change.clamp(-0.32, 0.48), -scale],
    }
}

fn appearance(parts: &mut [Constants; 4], frame: &super::Frame) {
    let Some(bike) = frame.bike else {
        // Case, grip, inclined heel rests and lamps. No wheel or rider fit.
        for (i, c) in parts.iter_mut().enumerate() {
            c[6][3] = 9. + i as f32;
        }
        if let Some(power) = frame.jet_power {
            // The fixed case also carries the parallel skid links. Reserve
            // the 10/11 markers for symmetric wing shading on Jets only.
            let (sin, cos) = super::deck::skid_angle(frame.jet_wings);
            parts[0][4][3] = sin;
            parts[0][5][3] = cos;
            parts[1][4][3] = 1.;
            parts[2][4][3] = 1.;
            parts[3][9][3] = frame.jet_boost;
            // Use the pose timestamp so retries, captures and generated frames
            // see the same flame. Integer harmonics meet at the four-second wrap.
            static EPOCH: OnceLock<Instant> = OnceLock::new();
            let age = frame.taken.saturating_duration_since(*EPOCH.get_or_init(|| frame.taken));
            parts[3][4][3] = 1. + power; // zero reserved for FAN-E lamps
            parts[3][5][3] = (age.as_micros() % 4_000_000) as f32 * (std::f32::consts::TAU / 4_000_000.);
        }
        return;
    };
    // Session gates these choices on matching manual rigs. The
    // four spare W lanes preserve the existing 40-word part constants.
    if frame.front_in != 0 && frame.rear_in != 0 {
        // Shading 1..8 is the two original packs, 9..12 is the FAN-E,
        // 13..20 Volta, 21..28 Ember and 29..36 Arctic. Four parts per palette.
        let alternate = if frame.style == 1 { 4. } else { 0. };
        let first = match bike {
            super::Bike::Light | super::Bike::Ultra => 5. - alternate,
            super::Bike::Volta => 13. + alternate,
            super::Bike::Ember => 21. + alternate,
            super::Bike::Arctic => 29. + alternate,
        };
        for (i, c) in parts.iter_mut().enumerate() {
            c[6][3] = first + i as f32; // body, steering, front, rear
        }
        let [compensation, profile] = rider_fit(bike, &frame.transforms[0]);
        parts[0][4][3] = compensation;
        parts[0][5][3] = profile;
        // Keep the personal trim separate from the measured bar fit.
        // On steering only, use the wheel's bead and taper lanes.
        parts[1][4][3] = super::fitting::grip_trim(frame.grip_mm, &frame.transforms[1]);
        parts[1][5][3] = crown_ratio(&frame.transforms[1]);
        parts[1][9][3] = match bike {
            super::Bike::Light => -0.028,
            // At full size the crown follows its authored height. Keep
            // both controls on the former straight-ahead palm plane.
            super::Bike::Ultra if frame.asset.ultra_1380 => super::fitting::ULTRA_GRIP_LIFT,
            // In the front and low side checks the open throttle hand sat
            // about 30 mm above the 45 mm lift at the 92% rider scale.
            super::Bike::Ultra => 0.078,
            super::Bike::Volta | super::Bike::Arctic => 0.,
            // Keep the fitted Ember controls above the same palms as
            // its wheelbase stretches about the saddle.
            super::Bike::Ember => {
                let m = &frame.transforms[1];
                let axis = |i: usize| m[i].hypot(m[i + 1]).hypot(m[i + 2]);
                super::fitting::ember_grip_shift(axis(0), axis(8))
            }
        };
    }
    let rig = &frame.asset.rig.parts;
    for (i, inches, radius) in [(2, frame.front_in, rig.front.radius), (3, frame.rear_in, rig.rear.radius)] {
        let [delta, end] = rim_profile(&frame.transforms[i], inches, radius.unwrap_or_default());
        parts[i][4][3] = delta;
        parts[i][5][3] = end;
        if frame.contact && frame.front_in != 0 && frame.rear_in != 0
            && let Some(r) = radius.filter(|r| reviewed_radius(*r))
        {
            parts[i][9][3] = r;
        }
    }
}

// Bound a short ellipse under the tread. The pixel shader must find an
// actual, nearly horizontal surface here in this frame's scene depth.
// Returns no draw for a fallen bike, low camera or off-screen contact.
fn contact_patch(wheel: &[f32; 16], radius: f32, view: &View, mesh: &Constants) -> Option<Constants> {
    road_patch(wheel, radius, view, mesh, None, None)
}

const CONTACT_GAP: f32 = 0.060;

#[derive(Clone, Copy)]
struct Receiver {
    rect: [f32;4],
    gap: f32,
}

struct Road {
    middle: [f32;16],
    feet: [[f32;3];2],
    span: f32,
    grade: f32,
    case: [f32;3],
    arm: [f32;3],
    lift: f32,
}

const MAX_ROAD_GRADE: f32 = 0.25;

// World-down points on the two rolling circles, independent of wheel spin.
fn tread_points(wheels: [&[f32;16]; 2], radii: [f32;2]) -> Option<[[f32;3];2]> {
    let mut feet = [[0.;3];2];
    for ((foot, m), r) in feet.iter_mut().zip(wheels).zip(radii) {
        let flat = m[0].hypot(m[1]);
        if !reviewed_radius(r) || !(0.82..=1.005).contains(&flat) { return None; }
        *foot = [m[12] + r*m[0]*m[2]/flat, m[13] + r*m[1]*m[2]/flat, m[14] - r*flat];
    }
    Some(feet)
}

// Project the lower case and swingarm with the fitted chassis transform.
// The two rolling circles determine the ground plane, not the direction
// of the casing: the front hub can move sideways at full steering lock.
fn road(wheels: [&[f32;16]; 2], radii: [f32;2], frame: &[f32;16]) -> Option<Road> {
    let feet = tread_points(wheels, radii)?;
    let [x,y,z] = std::array::from_fn(|i| feet[0][i] - feet[1][i]);
    let span = x.hypot(y);
    if !(0.9..=1.65).contains(&span) || !(z.abs() <= MAX_ROAD_GRADE*span) { return None; }
    let mut middle = [0.;16];
    middle[0] = y/span;
    middle[1] = -x/span;
    for i in 0..3 { middle[12+i] = 0.5*(feet[0][i]+feet[1][i]); }
    // At 30 degrees of lean the casing can be 16 cm to one side of
    // the tire line. Project the hub midpoint onto the road's lateral
    // axis so the soft pool follows the bike without shifting up-grade.
    let lateral = |i: usize| (wheels[0][12+i] + wheels[1][12+i]) * 0.5 - middle[12+i];
    let offset = (lateral(0) * middle[0] + lateral(1) * middle[1]).clamp(-0.19, 0.19);
    middle[12] += middle[0] * offset;
    middle[13] += middle[1] * offset;
    let grade = z / span;
    let project = |height: f32, along: f32| {
        // Subtract large world positions before adding the small local offsets.
        let [u, v, h] = std::array::from_fn(|i| {
            (frame[12+i] - middle[12+i]) + height * frame[4+i] + along * frame[8+i]
        });
        let x = u * middle[0] + v * middle[1];
        let y = v * middle[0] - u * middle[1];
        [x, y, h - grade*y]
    };
    // The two measured manual rigs have different skid plate heights and
    // swingarm lengths. Stay inside the lower thirds of those assemblies.
    let (case, arm) = if (radii[0] * 1000.).round() == 347. {
        (project(0.339, 0.045), project(0.372, -0.53))
    } else if radii[0] > 0.316 {
        (project(0.319, 0.045), project(0.350, -0.500))
    } else {
        (project(0.270, 0.060), project(0.335, -0.455))
    };
    if !case.into_iter().chain(arm).all(f32::is_finite)
        || case[0].abs() > 0.28 || arm[0].abs() > 0.28
        || !(0.28..=0.80).contains(&(case[1]-arm[1]))
        || case[1].abs() > 0.33 * span || arm[1].abs() > 0.57 * span
    { return None; }
    // Fade a raised undertray away rather than leaving a detached patch.
    let lift = ((case[2] - 0.30) / 0.28).clamp(0., 1.);
    if lift >= 1. { return None; }
    Some(Road { middle, feet, span, grade, case, arm, lift })
}

fn battery_shadow(wheels: [&[f32;16]; 2], radii: [f32;2], frame: &[f32;16],
    view: &View, mesh: &Constants) -> Option<Constants> {
    let ground = road(wheels, radii, frame)?;
    belly_patch(&ground, view, mesh, None)
}

fn belly_patch(ground: &Road, view: &View, mesh: &Constants, bounds: Option<Receiver>) -> Option<Constants> {
    let Road { mut middle, span, grade, case, arm, lift, .. } = *ground;
    middle[14] += 0.32;
    let mut c = road_patch(&middle, 0.32, view, mesh, Some((span, grade)), bounds)?;
    c[6][0] *= 1. - lift * lift * (3. - 2. * lift);
    // The contact draw needs neither the mesh eye vector nor the grip
    // adjustment. Preserve paper white, jitter and the depth convention.
    c[7][..3].copy_from_slice(&[case[0], case[1], arm[0]]);
    c[9][3] = arm[1];
    Some(c)
}

fn road_patch(wheel: &[f32; 16], radius: f32, view: &View, mesh: &Constants,
    body: Option<(f32, f32)>, bounds: Option<Receiver>) -> Option<Constants> {
    let [x, y, z] = [wheel[0], wheel[1], wheel[2]].map(f64::from);
    let flat = (x*x + y*y).sqrt();
    if !reviewed_radius(radius) || !(0.99..=1.01).contains(&(flat*flat + z*z))
        || flat < 0.82 { return None; }
    // Project world down into the rolling circle. X is the unspun axle.
    let (a, b) = (x / flat, y / flat);
    let foot = [a*z, b*z, -flat];
    let eye: [f64; 3] = std::array::from_fn(|i| {
        view.to_world[3][i] - f64::from(wheel[12+i]) - foot[i] * f64::from(radius)
    });
    if eye[2] < 0.12 { return None; }
    let axes = [[a,b,0.], [-b,a,0.], [0.,0.,1.]];
    let dot = |u: [f64; 3], v: [f64; 3]| u[0]*v[0] + u[1]*v[1] + u[2]*v[2];
    let mut camera = [[0.; 4]; 4];
    for i in 0..4 {
        let v = if i == 3 { eye } else { std::array::from_fn(|j| view.to_world[i][j]) };
        for j in 0..3 { camera[i][j] = dot(v, axes[j]); }
    }
    camera[3][3] = 1.;
    // Camera rows are right, up, back, eye in tire contact coordinates.
    // Use the same tolerance for the projected volume and the shader fade.
    // A few centimetres of suspension travel should not erase the shadow.
    let max_gap = bounds.map_or(CONTACT_GAP, |b| b.gap);
    let gap = f64::from(max_gap);
    // Project eight corners, keeping the raster area small at low angles.
    let extent = if let Some((span, grade)) = body {
        [0.355, 0.73*f64::from(span), gap + f64::from(grade.abs()*span)]
    } else { [0.145, 0.275, gap] };
    let mut corners = [[0.;3];8];
    for (corner, projected) in corners.iter_mut().enumerate() {
        let mut offset = std::array::from_fn(|j| {
            let s = if corner & (1 << j) == 0 { -1. } else { 1. };
            extent[j] * s - camera[3][j]
        });
        if let Some(Receiver { rect: [x, y, width, length], .. }) = bounds {
            // Both contact and directional receivers follow the grade
            // at each corner, even on a hill.
            let across = f64::from(x + if corner & 1 == 0 { -width } else { width });
            let along = f64::from(y + if corner & 2 == 0 { -length } else { length });
            let slope = f64::from(body?.1);
            let height = slope*along + if corner & 4 == 0 { -gap } else { gap };
            offset = [across - camera[3][0], along - camera[3][1], height - camera[3][2]];
        }
        let component = |i: usize| dot(offset, std::array::from_fn(|j| camera[i][j]));
        // Match the inverse used for depth reconstruction, including
        // the principal point if the camera is off-centre.
        let point = [component(0),component(1),component(2),1.];
        let clip = |j: usize| (0..4).map(|i| point[i]*view.to_clip[i][j]).sum::<f64>();
        *projected = [clip(0),clip(1),clip(3)];
    }
    let rect = shadow::clip(&corners, bounds.is_some())?;

    // Reuse the position rows for the inverse map on these draws. Fold the
    // eye-relative subtraction into the f64 matrix before upload. Both
    // depth conventions are sampled in reverse Z for near-plane precision.
    let mut inverse = view.from_clip;
    if mesh[9][2] == 0. {
        for j in 0..4 {
            inverse[3][j] += view.from_clip[2][j];
            inverse[2][j] = -view.from_clip[2][j];
        }
    }
    let mut c = *mesh;
    for i in 0..4 {
        for j in 0..4 {
            c[i][j] = (0..4).map(|k| inverse[i][k] * camera[k][j]).sum::<f64>() as f32;
        }
    }
    c[4] = rect;
    c[5] = [2./(mesh[8][2]+1.), -2./(mesh[8][3]+1.), 1./extent[0] as f32, 1./extent[1] as f32];
    // Attenuate more gently in PQ code space than for an SDR surface.
    c[6] = if let Some((_, grade)) = body {
        [if mesh[7][3] > 0. { 0.067 } else { 0.210 }, grade, max_gap, -2.]
    } else {
        [if mesh[7][3] > 0. { 0.125 } else { 0.425 }, 0., max_gap, -1.]
    };
    c.iter().flatten().all(|v| v.is_finite()).then_some(c)
}

// Keep the exact model, descriptor, guide pool lease, source and resolved
// scene used by each list until its own signal has completed. The command
// allocator is never reused in flight. No CPU fence wait on presentation.
struct Flight {
    allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
    srv: ID3D12DescriptorHeap,
    visibility: ID3D12QueryHeap,
    samples: ID3D12Resource,
    sent: u64,
    hold: Option<Held>,
}

// Noninteractive photo stands share the anchor camera and private depth
// buffer. Hold their immutable uploads until this particular fence completes.
struct Stand {
    pose: super::Frame,
    parts: [Constants; 4],
    mesh: Arc<Mesh>,
    staging: Option<ID3D12Resource>,
}

struct Held {
    stands: Vec<Stand>,
    inputs: BikeInputs,
    mesh: Arc<Mesh>,
    surface: Arc<Surface>,
    staging: Option<ID3D12Resource>,
    _source: ID3D12Resource,
}

impl Flight {
    fn new(host: &Host) -> Result<Self> {
        let device = &host.device;
        let samples = host.read_back_buffer(Pool::ReadBack, 8).ok_or_else(windows::core::Error::empty)?;
        // SAFETY: private allocator, list, readback and single query/SRV
        // per flight. Resolve writes one u64 at an eight-byte-aligned offset.
        unsafe {
            let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)?;
            let list: ID3D12GraphicsCommandList = device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)?;
            list.Close()?;
            let srv = device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                NumDescriptors: 3,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                NodeMask: 0,
            })?;
            let mut heap: Option<ID3D12QueryHeap> = None;
            device.CreateQueryHeap(&D3D12_QUERY_HEAP_DESC {
                Type: D3D12_QUERY_HEAP_TYPE_OCCLUSION,
                Count: 1,
                NodeMask: 0,
            }, &mut heap)?;
            let visibility = heap.ok_or_else(windows::core::Error::empty)?;
            Ok(Self { allocator, list, srv, visibility, samples, sent: 0, hold: None })
        }
    }

    // The caller has already observed this list's fence. Mapping is never
    // used to force completion. No result is safer than a false positive.
    fn visible_samples(&self) -> Option<u64> {
        let range = D3D12_RANGE { Begin: 0, End: 8 };
        let mut ptr = std::ptr::null_mut();
        // SAFETY: the private resolve completed and its slot is still
        // pinned. Read only that u64 and report no CPU writes on Unmap.
        unsafe {
            self.samples.Map(0, Some(&range), Some(&mut ptr)).ok()?;
            let count = (!ptr.is_null()).then(|| ptr.cast::<u64>().read_unaligned());
            self.samples.Unmap(0, Some(&D3D12_RANGE::default()));
            count
        }
    }

    fn record(&self, host: &Host, scene: &HostTexture, frame: &Held, depth_format: DXGI_FORMAT,
        parts: &[Constants; 4], reach: f32) -> Result<()> {
        let surface = &frame.surface;
        let color = &surface.color.texture;
        let depth = &frame.inputs.depth;
        let z = host.dsv(&surface.z, None);
        let list = &self.list;
        let [w,h] = surface.size;
        let view = D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: depth_format,
            ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() },
            },
        };
        let (read, restore) = crate::barriers::bracket(scene, crate::barriers::ACCESS_COPY_SOURCE);
        let meter = light_meter(parts, surface.size, unsafe { scene.texture.GetDesc() });
        let pose = &frame.inputs.frame;
        let rig = &pose.asset.rig.parts;
        let radii = [rig.front.radius.unwrap_or_default(), rig.rear.radius.unwrap_or_default()];
        let mode = shadow::mode(pose);
        let grounded = mode == shadow::Mode::Contact;
        let mut lighting: Lighting = [[0.;4];5];
        lighting[0] = meter.unwrap_or_default();
        lighting[1] = shadow::key(pose.sun, pose.sun_strength);
        let cast = shadow::for_mode(mode, parts, &pose.transforms, radii, &frame.inputs.view, lighting);
        let ambient = if grounded && cast.is_none() {
            shadow::ambient(&pose.transforms, radii, &frame.inputs.view, &parts[0])
        } else { None };
        let rear = if cast.is_none() {
            shadow::rear_patch(mode, &pose.transforms, radii, &frame.inputs.view, &parts[3])
        } else { None };
        if *super::RIDE_PROBE {
            shadow::report(frame, grounded, radii, lighting, cast.as_ref(), rear.as_ref(), depth_format.0);
        }
        let (sample, unbind) = if meter.is_some() {
            crate::barriers::bracket(scene, crate::barriers::ACCESS_SHADER_RESOURCE)
        } else { (Vec::new(), Vec::new()) };
        // SAFETY: exclusive idle slot. The caller validates the copy and SRV
        // formats and pins every referenced resource to this list's fence.
        unsafe {
            self.allocator.Reset()?;
            list.Reset(&self.allocator, Some(&surface.pass.pipeline))?;
            let cpu = self.srv.GetCPUDescriptorHandleForHeapStart();
            host.device.CreateShaderResourceView(depth, Some(&view), cpu);
            // The shader sees a null SRV and a zero footprint if the title
            // provided a copy-only target. Never reinterpret a typed sRGB view.
            let stride = host.device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) as usize;
            let next = D3D12_CPU_DESCRIPTOR_HANDLE { ptr: cpu.ptr + stride };
            let scene_view = D3D12_SHADER_RESOURCE_VIEW_DESC { Format: surface.format, ..view };
            host.device.CreateShaderResourceView(meter.map(|_| &scene.texture), Some(&scene_view), next);
            let cast_view = D3D12_SHADER_RESOURCE_VIEW_DESC { Format: CAST_FORMAT, ..view };
            host.device.CreateShaderResourceView(cast.as_ref().map(|_| &surface.cast), Some(&cast_view),
                D3D12_CPU_DESCRIPTOR_HANDLE { ptr: next.ptr + stride });
            if let Some(staging) = &frame.staging {
                list.CopyBufferRegion(&frame.mesh.buffer, 0, staging, 0, frame.mesh.buffer.GetDesc().Width);
                list.ResourceBarrier(&[transition(&frame.mesh.buffer, D3D12_RESOURCE_STATE_COPY_DEST,
                    D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER | D3D12_RESOURCE_STATE_INDEX_BUFFER)]);
            }
            for stand in &frame.stands {
                if let Some(staging) = &stand.staging {
                    list.CopyBufferRegion(&stand.mesh.buffer, 0, staging, 0, stand.mesh.buffer.GetDesc().Width);
                    list.ResourceBarrier(&[transition(&stand.mesh.buffer, D3D12_RESOURCE_STATE_COPY_DEST,
                        D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER | D3D12_RESOURCE_STATE_INDEX_BUFFER)]);
                }
            }
            crate::barriers::record_textures(list, &read);
            list.ResourceBarrier(&[transition(color, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_STATE_COPY_DEST)]);
            list.CopyResource(color, &scene.texture);
            crate::barriers::record_textures(list, &restore);
            crate::barriers::record_textures(list, &sample);
            list.ResourceBarrier(&[
                transition(color, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_RENDER_TARGET),
                transition(depth, INPUT_REST, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE),
            ]);
            list.SetDescriptorHeaps(&[Some(self.srv.clone())]);
            list.SetGraphicsRootSignature(&surface.pass.root);
            let target = host.rtv(0, Some(color), None);
            let mask = cast.as_ref().map(|_| host.rtv(1, Some(&surface.cast), None));
            list.ClearDepthStencilView(z, D3D12_CLEAR_FLAG_DEPTH, 0.0, 0, None);
            let primary_draw = (pose, &*frame.mesh, parts, reach, true);
            let additional = frame.stands.iter().map(|g| (&g.pose, &*g.mesh, &g.parts, 0.0, false));
            for (pose, model, parts, reach, primary) in std::iter::once(primary_draw).chain(additional) {
                let rig = &pose.asset.rig.parts;
                let radii = [rig.front.radius.unwrap_or_default(), rig.rear.radius.unwrap_or_default()];
                let grounded = shadow::mode(pose) == shadow::Mode::Contact;
                let stand_cast = if !primary && mask.is_some() {
                    shadow::for_mode(shadow::mode(pose), parts, &pose.transforms, radii, &frame.inputs.view, lighting)
                } else { None };
                let cast = if primary { cast.as_ref() } else { stand_cast.as_ref() };
                let stand_ambient = if !primary && grounded && cast.is_none() {
                    shadow::ambient(&pose.transforms, radii, &frame.inputs.view, &parts[0])
                } else { None };
                let ambient = if primary { ambient.as_ref() } else { stand_ambient.as_ref() };
                // The sun and camera passes must see the very same controls.
                let controls = [reach, lamp_mode(pose)];
                list.SetGraphicsRoot32BitConstants(2, CONTROL_WORDS, controls.as_ptr().cast(), 0);
                list.IASetPrimitiveTopology(windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY(4));
                let lights = cast.map_or(&lighting, |c| &c.lighting);
                list.SetGraphicsRoot32BitConstants(1, LIGHT_WORDS, lights.as_ptr().cast(), WORDS);
                let viewport = |width: u32, height: u32| {
                    list.RSSetViewports(&[D3D12_VIEWPORT {
                        Width: width as f32, Height: height as f32, MinDepth: 0.0, MaxDepth: 1.0, ..Default::default()
                    }]);
                    list.RSSetScissorRects(&[RECT { left: 0, top: 0, right: width as i32, bottom: height as i32 }]);
                };
                let geometry = |matrices: &[Constants;4], surface_cast: Option<&shadow::Cast>| {
                    for (i, (part, words)) in model.ranges.iter().zip(matrices).enumerate() {
                        if let Some(c) = surface_cast {
                            let surface = c.surface(i);
                            list.SetGraphicsRoot32BitConstants(1, 12, surface.as_ptr().cast(), WORDS + 8);
                        }
                        list.SetGraphicsRoot32BitConstants(1, WORDS, words.as_ptr().cast(), 0);
                        list.IASetVertexBuffers(0, Some(std::slice::from_ref(&part.vertex)));
                        list.IASetIndexBuffer(Some(&part.index));
                        list.DrawIndexedInstanced(part.index.SizeInBytes / 2, 1, 0, 0, 0);
                    }
                };
                // Never bind the map for sampling while rendering into it.
                // This private pass is entirely outside the visibility query.
                if let (Some(c), Some(mask)) = (cast, mask) {
                    // Reuse one mask only after the previous receiver has drawn.
                    list.OMSetRenderTargets(0, None, false, None);
                    list.ResourceBarrier(&[transition(&surface.cast, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,
                        D3D12_RESOURCE_STATE_RENDER_TARGET)]);
                    list.SetPipelineState(&surface.pass.caster);
                    list.ClearRenderTargetView(mask, &[0.;4], None);
                    list.OMSetRenderTargets(1, Some(&mask), false, None);
                    viewport(CAST_SIZE, CAST_SIZE);
                    geometry(&c.parts, None);
                    list.OMSetRenderTargets(0, None, false, None);
                    list.ResourceBarrier(&[transition(&surface.cast, D3D12_RESOURCE_STATE_RENDER_TARGET,
                        D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE)]);
                    list.SetPipelineState(&surface.pass.pipeline);
                }
                list.OMSetRenderTargets(1, Some(&target), false, Some(&z));
                list.SetGraphicsRootDescriptorTable(0, self.srv.GetGPUDescriptorHandleForHeapStart());
                viewport(w,h);
                // Query the actual mesh, not its bounding box. Only samples
                // surviving the shader's world-depth discard and our D32 count.
                if primary { list.BeginQuery(&self.visibility, D3D12_QUERY_TYPE_OCCLUSION, 0); }
                geometry(parts, cast);
                if primary { list.EndQuery(&self.visibility, D3D12_QUERY_TYPE_OCCLUSION, 0); }
                if primary { list.ResolveQueryData(&self.visibility, D3D12_QUERY_TYPE_OCCLUSION, 0, 1, &self.samples, 0); }
                // Outside the query: a contact patch cannot authorize hiding
                // the donor. Each triangle instance uses only the first three
                // vertices of the already-bound rear wheel, a validated minimum.
                if let Some(c) = cast {
                    // Resolve the cast and all three contact terms in one blend.
                    // Restore the patch bounds and feet after the mesh reused them.
                    list.SetGraphicsRoot32BitConstants(1, 12, c.lighting[2..].as_ptr().cast(), WORDS + 8);
                    list.SetGraphicsRoot32BitConstants(1, WORDS, c.receiver.as_ptr().cast(), 0);
                    list.DrawInstanced(3, 2, 0, 0);
                } else if let Some(c) = ambient {
                    // Same wheel tangents as the daytime cast. Keep these
                    // constants outside the mesh query and never sample the mask.
                    list.SetGraphicsRoot32BitConstants(1, 8, c.feet.as_ptr().cast(), WORDS + 12);
                    list.SetGraphicsRoot32BitConstants(1, WORDS, c.receiver.as_ptr().cast(), 0);
                    list.DrawInstanced(3, 2, 0, 0);
                } else if primary && let Some(c) = &rear {
                    // Only the ridden bike can request a one-wheel depth test.
                    list.SetGraphicsRoot32BitConstants(1, WORDS, c.as_ptr().cast(), 0);
                    list.DrawInstanced(3, 2, 0, 0);
                } else if grounded {
                    if let Some(c) = battery_shadow([&pose.transforms[2], &pose.transforms[3]],
                        radii,
                        &pose.transforms[0], &frame.inputs.view, &parts[0])
                    {
                        list.SetGraphicsRoot32BitConstants(1, WORDS, c.as_ptr().cast(), 0);
                        list.DrawInstanced(3, 2, 0, 0);
                    }
                    for (i, wheel) in [(2, rig.front), (3, rig.rear)] {
                        if let Some(c) = contact_patch(&pose.transforms[i], wheel.radius.unwrap_or_default(),
                            &frame.inputs.view, &parts[i])
                        {
                            list.SetGraphicsRoot32BitConstants(1, WORDS, c.as_ptr().cast(), 0);
                            list.DrawInstanced(3, 2, 0, 0);
                        }
                    }
                }
            }
            crate::barriers::record_textures(list, &unbind);
            list.ResourceBarrier(&[
                transition(depth, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE, INPUT_REST),
                transition(color, D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_COMMON),
            ]);
            list.Close()
        }
    }
}

type PreparedMesh = (Arc<Mesh>, Option<ID3D12Resource>);

struct Renderer {
    flights: Vec<Flight>,
    fence: ID3D12Fence,
    sent: u64,
    surface: Option<Arc<Surface>>,
    // Keep a prepared upload even if the first pose is offscreen. Only
    // transfer the mesh on the first flight that will actually draw it.
    mesh: Option<PreparedMesh>,
    chain: super::chain::Selection,
    chain_mesh: Option<PreparedMesh>,
    chain_unavailable: bool,
    stand_meshes: Option<Vec<PreparedMesh>>,
    // A cold PSO can stall the script longer than FRESH. Never carry the
    // pose across that gap, just give a new sample a warm surface to use.
    deck_touch: Option<Instant>,
}

fn can_retire(idle: bool, active: bool, deck_touch: Option<Instant>, now: Instant) -> bool {
    idle && !active && deck_touch.is_none_or(|t| now.saturating_duration_since(t) >= Duration::from_secs(2))
}

// Flight slots are reused out of index order. A newer zero must beat
// an older positive when several lists retire on the same present.
fn newest_completed(sent: impl Iterator<Item = Option<u64>>, done: u64) -> Option<usize> {
    if done == u64::MAX {
        return None;
    }
    sent.enumerate()
        .filter_map(|(i, v)| v.filter(|&n| n <= done).map(|n| (n, i)))
        .max()
        .map(|(_, i)| i)
}

impl Renderer {
    fn new(host: &Host) -> Result<Self> {
        // SAFETY: initial value zero, signalled only on our graphics queue.
        let fence = unsafe { host.device.CreateFence(0, D3D12_FENCE_FLAG_NONE)? };
        Ok(Self { flights: Vec::new(), fence, sent: 0, surface: None, mesh: None,
            chain: Default::default(), chain_mesh: None, chain_unavailable: false,
            stand_meshes: Some(Vec::new()), deck_touch: None })
    }

    fn reap(&mut self, opportunistic: bool) -> Result<bool> {
        // SAFETY: only called while our mutex guards the list pool.
        let done = unsafe { self.fence.GetCompletedValue() };
        if done == u64::MAX { return Err(windows::core::Error::empty()); }
        if !self.report_completed(done, opportunistic) { return Ok(false); }
        for f in &mut self.flights {
            if f.sent <= done { f.hold = None; }
        }
        Ok(self.sent <= done)
    }

    // A script poll only reads the most recent completed result. Leave
    // allocator retirement and resource destruction on the present thread.
    fn report_completed(&self, done: u64, opportunistic: bool) -> bool {
        let sent = self.flights.iter().map(|f| f.hold.as_ref().map(|_| f.sent));
        if let Some(index) = newest_completed(sent, done) {
            let flight = &self.flights[index];
            if let Some(held) = &flight.hold {
                let pose = &held.inputs.frame;
                if opportunistic || super::current(pose, false) {
                    let visible = match flight.visible_samples() {
                        Some(0) => Err("zero visible samples"),
                        Some(_) => Ok(()),
                        None => Err("visibility readback failed"),
                    };
                    if pose.bike.is_none() && let Err(reason) = visible {
                        super::deck::probe(5, reason);
                    }
                    if !super::complete(pose, visible, opportunistic) {
                        // Script tick in progress. Leave the slot for the normal reap.
                        return false;
                    }
                }
            }
        }
        true
    }

    fn draw(&mut self, host: &Host, scene: &HostTexture, size: [u32; 2],
        format: DXGI_FORMAT, inputs: BikeInputs, hint: &mut &'static str) -> Result<Option<Arc<HostTexture>>> {
        // SAFETY: both inputs are held for the duration of this call.
        let (color, depth) = unsafe { (scene.texture.GetDesc(), inputs.depth.GetDesc()) };
        let hdr = crate::hdr::hdr_active();
        let Some(srv) = formats(color, depth, size, inputs.render, format, hdr) else {
            *hint = "Unsupported color or depth format. See the game log.";
            static ONCE: AtomicBool = AtomicBool::new(false);
            if !ONCE.swap(true, Ordering::Relaxed) {
                tracing::warn!(color=color.Format.0, depth=depth.Format.0, "E-Moto needs a sampleable depth guide and compatible scene");
            }
            return Ok(None);
        };
        let mut parts = [[[0.0; 4]; 10]; 4];
        let white = if hdr { crate::hdr::paper_white() } else { 0.0 };
        for (c, transform) in parts.iter_mut().zip(&inputs.frame.transforms) {
            let Some(values) = constants(transform, &inputs.view, size, inputs.render, inputs.jitter, inputs.inverted, white) else {
                *hint = "Waiting for a valid camera projection.";
                return Ok(None);
            };
            *c = values;
        }
        appearance(&mut parts, &inputs.frame);
        let index = match self.flights.iter().position(|f| f.hold.is_none()) {
            Some(i) => i,
            None if self.flights.len() < FLIGHTS => {
                self.flights.push(Flight::new(host)?);
                self.flights.len() - 1
            },
            None => {
                *hint = "Graphics queue busy. Waiting for the next frame.";
                return Ok(None);
            }
        };
        if self.surface.as_ref().is_none_or(|t| t.size != size || t.format != format) {
            // Full-resolution color + depth, plus a small allowance for
            // alignment and the mesh. Leave the donor alone on tight cards.
            let bytes = u64::from(size[0]) * u64::from(size[1]) * 8 + (32 << 20);
            if host.video_memory().is_some_and(|[budget,used,..]| budget.saturating_sub(used) < bytes) {
                *hint = "Low video memory. Keeping the original bike visible.";
                return Ok(None);
            }
            self.surface = Some(Arc::new(Surface::new(host, size, format)?));
        }
        let Some(surface) = self.surface.as_ref() else { return Ok(None) };
        // A first shader compilation or a scene change may have aged this
        // dispatch out. Never switch models on the strength of an old pose.
        if !super::current(&inputs.frame, !inputs.probe_only) {
            *hint = "Waiting for a fresh bike position.";
            return Ok(None);
        }
        if self.mesh.as_ref().is_none_or(|(m, _)| !Arc::ptr_eq(&m.source, &inputs.frame.asset)) {
            let (m, upload) = Mesh::new(host, &inputs.frame, None)?;
            self.mesh = Some((Arc::new(m), Some(upload)));
        }
        // Keep independent immutable uploads. A queued flight owns its original
        // mesh until its fence completes, even when the chain snaps or resets.
        let broken = self.chain.vertices(&inputs.frame);
        if let Some(vertices) = broken && !self.chain_unavailable && self.chain_mesh.is_none() {
            match Mesh::new(host, &inputs.frame, Some(vertices)) {
                Ok((mesh, upload)) => self.chain_mesh = Some((Arc::new(mesh), Some(upload))),
                Err(error) => {
                    self.chain_unavailable = true;
                    tracing::warn!(%error, "Keeping the intact Ember mesh after chain upload allocation failed");
                }
            }
        }
        let alternate = self.chain_mesh.as_mut().filter(|(mesh, _)| {
            broken.is_some() && Arc::ptr_eq(&mesh.source, &inputs.frame.asset)
        });
        let Some((mesh, staging)) = alternate.or(self.mesh.as_mut()) else { return Ok(None) };
        let pose = &inputs.frame;
        let reach = super::fitting::grip_reach(pose.reach_mm, &pose.transforms[1]);
        let anchor_visible = rig_in_frustum(&mesh.ranges, &parts, reach);
        // Opt-in local capture. This never creates actors or alters the
        // physics, visibility tests, or ownership of the playable bike.
        let mut stands = Vec::new();
        if !inputs.probe_only && super::lineup::eligible(pose) && super::terrain::enabled()
            && let Some(cache) = self.stand_meshes.as_mut()
            && host.video_memory().is_none_or(
                |[budget, used, ..]| budget.saturating_sub(used) > 32 << 20)
        {
            let heights = super::terrain::for_frame(pose);
            'stand: for guest in super::lineup::parked(pose, heights) {
                let mut local = [[[0.; 4]; 10]; 4];
                for (c, matrix) in local.iter_mut().zip(&guest.transforms) {
                    let Some(value) = constants(matrix, &inputs.view, size, inputs.render,
                        inputs.jitter, inputs.inverted, white) else { continue 'stand; };
                    *c = value;
                }
                appearance(&mut local, &guest);
                let index = match cache.iter().position(|(m, _)| Arc::ptr_eq(&m.source, &guest.asset)) {
                    Some(i) => i,
                    None => match Mesh::new(host, &guest, None) {
                        Ok((model, upload)) => {
                            cache.push((Arc::new(model), Some(upload)));
                            tracing::info!(bike=?guest.bike, "E-Moto parked display prepared");
                            cache.len() - 1
                        }
                        Err(error) => {
                            // A failed optional allocation must not disable the ride.
                            // In-flight stands retain their own buffers until fenced.
                            tracing::warn!(%error, bike=?guest.bike, "E-Moto lineup unavailable");
                            stands.clear();
                            self.stand_meshes = None;
                            break;
                        }
                    },
                };
                let (model, upload) = &mut cache[index];
                if !rig_in_frustum(&model.ranges, &local, 0.) { continue; }
                stands.push(Stand { pose: guest, mesh: model.clone(), parts: local, staging: upload.take() });
            }
        }
        if !draw_in_frustum(anchor_visible, stands.len(), inputs.probe_only) {
            super::complete(&inputs.frame, Err("outside camera frustum"), false);
            return Ok(None);
        }
        // Even when only a stand is in view, record the anchor's own
        // occlusion query. None of the stand geometry contributes to it.
        let draw = Held {
            stands,
            inputs, surface: surface.clone(), mesh: mesh.clone(), staging: staging.take(),
            _source: scene.texture.clone(),
        };
        let flight = &mut self.flights[index];
        flight.record(host, scene, &draw, srv, &parts, reach)?;
        // A queue failure may occur after execution and before Signal. Pin
        // the list and its references *before* submission. On any driver
        // error the renderer is permanently quarantined, no resets or frees.
        flight.hold = Some(draw);
        self.sent += 1;
        flight.sent = self.sent;
        host.run_own_over_picture(&flight.list, &self.fence, self.sent)?;
        Ok(Some(surface.color.clone()))
    }
}

static STATE: Mutex<Option<Renderer>> = Mutex::new(None);
static RESIDENT: AtomicBool = AtomicBool::new(false);
static DISABLED: AtomicBool = AtomicBool::new(false);

pub(super) fn unavailable() -> bool {
    DISABLED.load(Ordering::Acquire)
}

pub(crate) fn accepting() -> bool {
    super::active() && !unavailable()
}

fn quarantine(error: windows::core::Error) {
    DISABLED.store(true, Ordering::Release);
    tracing::warn!(%error, "E-Moto renderer unavailable for this session. Keeping the original bike.");
}

// A completed query may arrive between Present and a mount decision.
// Always call BEFORE taking LIVE. Avoid waiting on either lock, skip
// pending work, and never retire a flight on the script thread. Normal
// reap can see the same result again; sequence checks forbid renewal.
pub(super) fn poll_bike() {
    if !super::bike_view() || unavailable() { return; }
    let Ok(guard) = STATE.try_lock() else { return; };
    let Some(renderer) = guard.as_ref() else { return; };
    // SAFETY: the pool is locked. Only already signaled slots are mapped.
    let done = unsafe { renderer.fence.GetCompletedValue() };
    if done != u64::MAX { renderer.report_completed(done, true); }
}

// Present may retire our query before the next script tick. Never wait for
// either mutex or the GPU here. Normal presentation still handles retirement.
pub(crate) fn after_present() {
    let Ok(mut guard) = STATE.try_lock() else { return; };
    if unavailable() || !super::active() { return; }
    if let Some(renderer) = guard.as_mut() && let Err(error) = renderer.reap(true) {
        quarantine(error);
    }
}

pub(crate) fn present(host: &Host, scene: &HostTexture, size: [u32; 2],
    format: DXGI_FORMAT, inputs: Option<BikeInputs>) -> Option<Arc<HostTexture>> {
    if inputs.is_none() && super::deck::active() {
        super::deck::probe(2, "no depth or camera dispatch for the current pose");
    }
    if DISABLED.load(Ordering::Acquire) || (inputs.is_none() && !RESIDENT.load(Ordering::Acquire)) {
        return None;
    }
    let attempted = inputs.as_ref().map(|b| b.frame.clone()).or_else(super::frame);
    let mut hint = super::WAIT_FOR_GUIDES;
    let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if unavailable() { return None; }
    let result = (|| -> Result<Option<Arc<HostTexture>>> {
        if guard.is_none() {
            if inputs.is_none() { return Ok(None); }
            *guard = Some(Renderer::new(host)?);
            RESIDENT.store(true, Ordering::Release);
        }
        let Some(renderer) = guard.as_mut() else { return Ok(None) };
        let idle = renderer.reap(false)?;
        if let Some(inputs) = inputs {
            let deck = inputs.frame.bike.is_none();
            let drawn = renderer.draw(host, scene, size, format, inputs, &mut hint)?;
            // Start the grace period *after* the potentially slow device work.
            renderer.deck_touch = deck.then(Instant::now);
            if deck {
                if drawn.is_some() { super::deck::probe(4, "submitted to graphics queue"); }
                else { super::deck::probe(3, hint); }
            }
            return Ok(drawn);
        }
        if can_retire(idle, super::active(), renderer.deck_touch, Instant::now()) {
            *guard = None;
            RESIDENT.store(false, Ordering::Release);
            crate::dlssfg::release_nr_inputs();
        }
        Ok(None)
    })();
    if !matches!(&result, Ok(Some(_))) && let Some(frame) = attempted {
        super::skipped(&frame, hint);
    }
    match result {
        Ok(color) => color,
        Err(error) => {
            quarantine(error);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looking_past_the_anchor_keeps_only_visible_stands_outside_probes() {
        let ranges = [Region { bounds: [[-0.2; 3], [0.2; 3]], ..Default::default() }; 4];
        let rig = |x| {
            let mut c = [[0.; 4]; 10];
            c[0][0] = 1.;
            c[3] = [x, 0., 0.5, 1.];
            rig_in_frustum(&ranges, &[c; 4], 0.)
        };
        let anchor = rig(-2.);
        let stands = [-3., -1.5, 0.].into_iter().filter(|&x| rig(x)).count();
        assert!(!anchor);
        assert_eq!(stands, 1);
        assert!(draw_in_frustum(anchor, stands, false));
        assert!(!draw_in_frustum(anchor, stands, true));
        assert!(!draw_in_frustum(anchor, 0, false));
        assert!(draw_in_frustum(rig(0.), 0, true));
    }

    #[test]
    fn tipped_jet_hardware_projects_with_the_chassis_and_still_obeys_the_frustum() {
        // A chase camera three metres behind the scooter, looking along +Y.
        let view = View {
            to_world: [[1.,0.,0.,0.], [0.,0.,1.,0.], [0.,-1.,0.,0.], [0.,-3.,0.,1.]],
            from_world: [[1.,0.,0.,0.], [0.,0.,-1.,0.], [0.,1.,0.,0.], [0.,0.,-3.,1.]],
            to_clip: [[1.,0.,0.,0.], [0.,1.,0.,0.], [0.,0.,0.,-1.], [0.,0.,0.1,0.]],
            from_clip: [[1.,0.,0.,0.], [0.,1.,0.,0.], [0.,0.,0.,10.], [0.,0.,-1.,0.]],
            near: 0.1, far: 10000., fov: 1., aspect: 1.,
        };
        let visible = |m: &[f32; 16]| {
            let mut c = constants(m, &view, [1080; 2], [1080; 2], [0.; 2], true, 0.).unwrap();
            c[6][3] = 9.; // casing
            in_frustum([[-0.44, 0.07, -0.71], [0.44, 0.27, -0.115]], &c, 0.)
        };
        for mut m in [
            [0.,0.,-1.,0., -1.,0.,0.,0., 0.,1.,0.,0., 0.,0.,0.,1.],
            [1.,0.,0.,0., 0.,0.,-1.,0., 0.,1.,0.,0., 0.,0.,0.,1.],
        ] {
            assert!(visible(&m));
            m[13] = -6.;
            assert!(!visible(&m));
        }
    }

    #[test]
    fn underbody_follows_fitted_frame_and_suspension_without_moving_the_tires() {
        let view = View {
            to_world: [[1.,0.,0.,0.], [0.,1.,0.,0.], [0.,0.,1.,0.], [0.,0.,3.,1.]],
            from_world: [[1.,0.,0.,0.], [0.,1.,0.,0.], [0.,0.,1.,0.], [0.,0.,-3.,1.]],
            to_clip: [[1.,0.,0.,0.], [0.,1.,0.,0.], [0.,0.,0.,-1.], [0.,0.,0.1,0.]],
            from_clip: [[1.,0.,0.,0.], [0.,1.,0.,0.], [0.,0.,0.,10.], [0.,0.,-1.,0.]],
            near: 0.1, far: 10000., fov: 1., aspect: 1.,
        };
        let mut mesh = [[0.;4];10];
        mesh[7] = [0.3, 0.2, 0.6, 180.];
        mesh[8] = [0.5,0.5,959.,539.];
        mesh[9] = [0.25,-0.125,1.,0.065];
        for (radius, half, cover, arm) in [(0.3113, 0.6275, 0.060, -0.455),
                                           (0.3213, 0.6900, 0.045, -0.500)] {
            let frame = [1.,0.,0.,0., 0.,0.,1.,0., 0.,1.,0.,0., 0.,0.,0.,1.];
            let mut front = frame;
            front[13] = half;
            front[14] = radius;
            let mut rear = front;
            rear[13] = -half;
            let patch = |m: &[f32;16]| battery_shadow([&front,&rear], [radius;2], m, &view, &mesh);
            let flat = patch(&frame).unwrap();
            assert_eq!(flat[7], [0.,cover,0.,180.]);
            assert_eq!(flat[9], [0.25,-0.125,1.,arm]);
            // Simulate a steering correction. The tire line stays fixed
            // while the two ends of the casing move in opposite directions.
            let mut turned = frame;
            turned[8] = 0.20;
            turned[9] = 0.96_f32.sqrt();
            let yaw = patch(&turned).unwrap();
            assert_eq!(yaw[4], flat[4]);
            assert!((yaw[7][0] - cover * 0.20).abs() < 1e-6);
            assert!((yaw[7][2] - arm * 0.20).abs() < 1e-6);
            let mut lifted = frame;
            lifted[14] = 0.15;
            let raised = patch(&lifted).unwrap();
            assert!(raised[6][0] > 0. && raised[6][0] < flat[6][0]);
            lifted[14] = 0.4;
            assert!(patch(&lifted).is_none());
            lifted[14] = f32::NAN;
            assert!(patch(&lifted).is_none());
            assert!(patch(&[0.;16]).is_none());
        }
    }

    #[test]
    fn contact_reconstruction_handles_both_depth_modes_and_rejects_unseen_tires() {
        // Straight down, three metres above a tire on the road at Z=0.
        // World coordinates are large to check camera-relative subtraction.
        let mut view = View {
            to_world: [[1.,0.,0.,0.], [0.,1.,0.,0.], [0.,0.,1.,0.], [5000.,-6000.,3.,1.]],
            from_world: [[1.,0.,0.,0.], [0.,1.,0.,0.], [0.,0.,1.,0.], [-5000.,6000.,-3.,1.]],
            to_clip: [[1.,0.,0.,0.], [0.,1.,0.,0.], [0.,0.,0.,-1.], [0.,0.,0.1,0.]],
            from_clip: [[1.,0.,0.,0.], [0.,1.,0.,0.], [0.,0.,0.,10.], [0.,0.,-1.,0.]],
            near: 0.1, far: 10000., fov: 1., aspect: 1.,
        };
        let mut m = [1.,0.,0.,0., 0.,0.,1.,0., 0.,1.,0.,0., 5000.,-6000.,0.3213,1.];
        let mut mesh = [[0.;4];10];
        mesh[8] = [0.5,0.5,959.,539.];
        mesh[9] = [0.25,-0.125,1.,0.];
        let c = contact_patch(&m, 0.3213, &view, &mesh).unwrap();
        assert_eq!(c[6][3], -1.);
        let mut offset = view;
        offset.to_clip[2][0] = -0.125;
        offset.from_clip[3][0] = -0.125;
        let shifted = contact_patch(&m, 0.3213, &offset, &mesh).unwrap();
        for i in [0,2] {
            assert!((shifted[4][i]-c[4][i]-0.125).abs() < 1e-6);
        }
        assert!((0.125*shifted[0][0]+shifted[3][0]).abs() < 1e-6);
        let mut other = m;
        other[13] -= 1.25;
        other[14] -= 0.10;
        let mut chassis = m;
        chassis[13] -= 0.625;
        chassis[14] = -0.05;
        let body = battery_shadow([&m,&other], [0.3213;2], &chassis, &view, &mesh).unwrap();
        assert_eq!(body[6][3], -2.);
        assert!((body[6][1] - 0.08).abs() < 1e-5 && body[6][0] < c[6][0]);
        assert!(battery_shadow([&m,&m], [0.3213;2], &chassis, &view, &mesh).is_none());
        let mut steep = other;
        steep[14] -= 0.4;
        assert!(battery_shadow([&m,&steep], [0.3213;2], &chassis, &view, &mesh).is_none());
        assert!(c[4][0] < 0. && c[4][1] < 0. && c[4][2] > 0. && c[4][3] > 0.);
        let height = |c: &Constants, distance: f32| {
            let z = 0.1 / distance;
            (z*c[2][2] + c[3][2]) / (z*c[2][3] + c[3][3])
        };
        assert!(height(&c, 3.).abs() < 1e-5);
        let max_gap = c[6][2];
        assert_eq!(body[6][2], max_gap);
        assert!(height(&c, 2.95) < max_gap && height(&c, 3.05) > -max_gap);
        assert!(height(&c, 2.93) > max_gap && height(&c, 3.07) < -max_gap);
        // The near edge of the faded contact volume must be inside the
        // rasterized quad at both ends, even with a top-down camera.
        let half_height = c[5][3].recip() / (3. - max_gap);
        assert!((c[4][1] + half_height).abs() < 1e-5);
        assert!((c[4][3] - half_height).abs() < 1e-5);
        mesh[9][2] = 0.;
        mesh[7][3] = 200.;
        view.from_clip[2][3] = -10.;
        view.from_clip[3][3] = 10.;
        let forward = contact_patch(&m, 0.3213, &view, &mesh).unwrap();
        assert_eq!(forward[..4], c[..4]);
        assert!(forward[6][0] < c[6][0]);
        let pq_body = battery_shadow([&m,&other], [0.3213;2], &chassis, &view, &mesh).unwrap();
        assert!(pq_body[6][0] > 0. && pq_body[6][0] < forward[6][0]);
        assert!(pq_body[6][0] < body[6][0]);
        let mut banked = m;
        banked[0] = 0.75_f32.sqrt();
        banked[2] = -0.5;
        assert!(contact_patch(&banked, 0.3213, &view, &mesh).is_some());
        for side in [-1., 1.] {
            banked[2] = side * 0.5;
            // Keep the tire on the original centerline and roll the hubs
            // to either side. Only the body projection should move.
            banked[12] = m[12] - side * 0.5 * 0.3213;
            banked[14] = 0.3213 * banked[0];
            let mut trailing = banked;
            trailing[13] -= 1.25;
            let tire = contact_patch(&banked, 0.3213, &view, &mesh).unwrap();
            let belly = battery_shadow([&banked, &trailing], [0.3213; 2], &chassis, &view, &mesh).unwrap();
            // The 5 km world offset quantizes the axle to ~0.49 mm.
            assert!((tire[4][0] + tire[4][2]).abs() < 0.0002);
            assert!(side * (belly[4][0] + belly[4][2]) < -0.05);
            assert_eq!(belly[6][1], 0.);
        }
        banked[0] = 0.8;
        banked[2] = -0.6;
        assert!(contact_patch(&banked, 0.3213, &view, &mesh).is_none());
        m[0] = 0.;
        m[2] = 1.;
        assert!(contact_patch(&m, 0.3213, &view, &mesh).is_none());
        m[0] = 1.;
        m[2] = 0.;
        m[12] += 10.;
        assert!(contact_patch(&m, 0.3213, &view, &mesh).is_none());
        m[12] -= 10.;
        for (axis, offset) in [(12, -10.), (13, 10.), (13, -10.)] {
            let mut hidden = m;
            hidden[axis] += offset;
            assert!(contact_patch(&hidden, 0.3213, &view, &mesh).is_none());
        }
        let mut edge = m;
        edge[12] += 3.;
        let bounds = contact_patch(&edge, 0.3213, &view, &mesh).unwrap()[4];
        assert!(bounds[0] > 0.9 && bounds[0] < bounds[2]);
        assert_eq!(bounds[2], 1.);
        m[14] += 4.;
        assert!(contact_patch(&m, 0.3213, &view, &mesh).is_none());
    }

    #[test]
    fn nominal_bead_diameter_uses_wheel_scale_and_preserves_tread() {
        for outer in [0.3113, 0.3213, 0.3273] {
            for scale in [0.92, 1., 1.2] {
                let mut m = [0.; 16];
                m[5] = 0.6 * scale;
                m[6] = 0.8 * scale;
                for size in [16, 17, 19, 21] {
                    let [delta, end] = rim_profile(&m, size, outer);
                    assert!(((0.2413 + delta) * scale - f32::from(size) * 0.0127).abs() < 1e-6);
                    if delta != 0. {
                        assert!(end <= outer - 0.0015);
                        assert!(0.125 < 0.222 + delta && 0.248 + delta < end);
                    }
                }
                for stock in [0, 12, 30] {
                    assert_eq!(rim_profile(&m, stock, outer), [0.; 2]);
                }
            }
        }
        let mut m = [0.; 16];
        m[5] = 0.80;
        let [delta, end] = rim_profile(&m, 21, 0.3113);
        assert!(0.248 + delta < end && end < 0.3113);
        m[5] = f32::NAN;
        assert_eq!(rim_profile(&m, 21, 0.3113), [0.; 2]);
    }

    #[test]
    fn volta_rim_changes_keep_both_measured_tires_and_contact_planes() {
        let frame = [1.,0.,0.,0., 0.,0.,1.,0., 0.,1.,0.,0., 0.,0.,0.,1.];
        let [rf, rr] = [0.29742858, 0.29142857];
        let mut front = frame;
        let mut rear = frame;
        front[13] = 0.630;
        rear[13] = -0.630;
        front[14] = rf;
        rear[14] = rr;
        let ground = road([&front, &rear], [rf, rr], &frame).unwrap();
        assert_eq!(ground.grade, 0.);
        assert_eq!(ground.span, 1.26);
        for (radius, sizes, bead, end_band) in [
            (rf, [19, 21], 0.22543, 0.238),
            (rr, [16, 17], 0.20320, 0.216),
        ] {
            for size in sizes {
                let [delta, end] = rim_profile(&frame, size, radius);
                assert!((bead + delta - f32::from(size) * 0.0127).abs() < 1e-6);
                if delta != 0. {
                    assert!(end <= radius - 0.0015);
                    assert!(delta <= 0.8 * (end - end_band) + 1e-6);
                }
            }
        }
        for unknown in [0.27, 0.294, 0.299, 0.35, f32::NAN] {
            assert_eq!(rim_profile(&frame, 21, unknown), [0.; 2]);
            assert!(road([&front, &rear], [rf, unknown], &frame).is_none());
        }
    }

    #[test]
    fn full_size_rim_profiles_preserve_rotors_and_knobbies() {
        let m = [1.,0.,0.,0., 0.,1.,0.,0., 0.,0.,1.,0., 0.,0.,0.,1.];
        for (radius, stock, options, outer) in [
            (0.347, 21_u8, &[19_u8, 21][..], 0.278),
            (0.340, 19, &[16, 17, 19][..], 0.253),
            (0.319, 18, &[16, 17, 18][..], 0.244),
        ] {
            assert!(reviewed_radius(radius));
            for &size in options {
                let [delta, end] = rim_profile(&m, size, radius);
                assert!((delta - (f32::from(size) - f32::from(stock)) * 0.0127).abs() < 1e-6);
                if size == stock { assert_eq!(end, 0.); }
                else { assert!(end > outer && end < radius - 0.014); }
            }
        }
    }

    #[test]
    fn ember_preserves_its_independent_rear_pivots() {
        let steel = [147,150,152,255];
        assert_eq!(ember_joint([-0.778,-0.161,0.491], steel), -1.); // Arm
        assert_eq!(ember_joint([-0.770,-0.665,0.375], steel), 1.); // Axle
        assert_eq!(ember_joint([-0.697,-0.095,0.54], steel), -2.); // Chain
        assert_eq!(ember_joint([-0.302,-0.162,0.738], steel), -3.); // Coil
        assert_eq!(ember_joint([-0.189,-0.124,0.367], steel), 0.); // Peg
        assert_eq!(ember_joint([-0.861,-0.28,1.105], steel), 0.); // Tail
        let link = ember_joint([-0.431,-0.425,0.40], [206,147,81,255]);
        assert!((link - 0.5).abs() < 1e-6);
    }

    #[test]
    fn volta_frame_keeps_the_platform_under_the_sole_through_observed_travel() {
        let steel = [115,125,130,255];
        assert_eq!(volta_joint([-0.139,-0.081,0.265], steel), 0.); // Platform
        assert_eq!(volta_joint([-0.654,-0.107,0.404], steel), -1.); // Swingarm
        assert_eq!(volta_joint([-0.220,-0.206,0.412], steel), -1.); // Guard bracket
        assert_eq!(volta_joint([-0.626,-0.024,0.407], steel), -2.); // Chain
        assert_eq!(volta_joint([-0.275,-0.157,0.601], steel), -3.); // Spring
        assert_eq!(volta_joint([-0.571,-0.510,0.360], steel), 1.); // Caliper
        assert_eq!(volta_joint([-0.791,-0.156,0.910], steel), 0.); // Tail
        let link = volta_joint([-0.331,-0.325,0.403], [181,134,70,255]);
        assert!((link - 0.5).abs() < 1e-6);
        let hub = -0.49208368_f32;
        for step in -280..=150 {
            let travel = step as f32 * 0.001;
            let mut m = [0.;16];
            m[0] = 1.;
            m[5] = 1. + travel / hub;
            let [change, profile] = rider_fit(super::super::Bike::Volta, &m);
            assert_eq!(profile, -1.);
            let fitted = |y: f32, z: f32, w: f32| {
                let hinge = 0.82919365 + z * 0.07251016;
                hinge + m[5] * (y - hinge + change * (y - hinge - hub*w))
            };
            let peg = fitted(0.26785, -0.110, 0.);
            if travel <= 0. { assert!((peg - 0.2125).abs() < 0.001); }
            assert!(peg - travel > 0.19);
            // Lower front corner at 30 degrees of bank, including the
            // unscaled tire radius and eight millimetres of compression.
            for scale in [0.8, 1., 1.2] {
                let low = fitted(0.253, -0.081, 0.) - travel - 0.209 * 0.577351;
                assert!(low * scale + (1. - scale) * 0.29143 - 0.008 > 0.008);
            }
            assert!((fitted(0.29142857, -0.630, 1.) - 0.29142857 - travel).abs() < 1e-6);
            let arm = (-0.249 + 0.147) / -0.483;
            let coil = (0.344 - 0.660) * (0.102 / 0.483) / -0.316;
            assert!((fitted(0.344, -0.249, arm) - fitted(0.344, -0.249, coil)).abs() < 1e-6);
            assert!(1. + change * (1. - hub * (0.102 / 0.483) / -0.316) > 0.7);
        }
    }

    #[test]
    fn steering_travel_stays_below_the_hands_at_any_rider_scale() {
        // Control centres after the static reach adjustment in fitting.rs.
        for (height, bar) in [(0.174_f32, -0.028), (0.206, 0.078), (0.179299, 0.)] {
            for scale in [0.8, 0.92, 1., 1.2] {
                for travel in [0.73, 0.88, 1., 1.18, 1.5] {
                    let mut m = [0.; 16];
                    m[1] = -scale;
                    m[4] = 0.6 * scale * travel;
                    m[6] = 0.8 * scale * travel;
                    let ratio = crown_ratio(&m);
                    let grip = (height + bar) * scale;
                    assert!((grip * ratio * travel - grip).abs() < 1.0e-6);
                }
            }
        }
        assert_eq!(crown_ratio(&[0.; 16]), 1.);
        for ratio in [0.6_f32, 1.6] {
            for i in 0..=100 {
                let t = i as f32 / 100.;
                let derivative = 1. + (ratio - 1.) * t * t * (9. - 8. * t);
                assert!(derivative > 0.3);
            }
        }
    }

    #[test]
    fn volta_grips_remain_visible_under_compression_without_static_lift() {
        // Bottom of the view at Y=-1. A 25% crown correction moves the
        // top edge from -1.02 to -0.97 without moving the fork base.
        let bounds = [[-0.36, -0.59, -0.14], [0.36, 0.20, 0.40]];
        let mut c = [[0.; 4]; 10];
        c[1][1] = 1.;
        c[3] = [0., -1.22, 0.5, 1.];
        c[5][3] = 1.25;
        for slot in [14., 18., 22., 26., 30., 34.] {
            c[6][3] = slot;
            assert!(in_frustum(bounds, &c, 0.));
        }
        for slot in [0., 10., 13., 15., 17., 19.] {
            c[6][3] = slot;
            assert!(!in_frustum(bounds, &c, 0.));
        }
        // A grounded wheel carries a radius in the steering-lift lane.
        // It must not make an off-screen wheel pass the visibility gate.
        c[9][3] = 0.3273;
        for slot in [3., 4., 7., 8., 15., 16., 19., 20., 23., 24., 27., 28., 31., 32., 35., 36.] {
            c[6][3] = slot;
            assert!(!in_frustum(bounds, &c, 0.));
        }
    }

    #[test]
    fn turned_fork_keeps_the_last_grip_visible_on_both_camera_edges() {
        let bounds = [[-0.25,-0.35,-0.25],[0.25,0.2,0.25]];
        for axis in [0,2] {
            for sign in [-1.,1.] {
                let mut c = [[0.;4];10];
                c[axis][0] = 1.;
                c[3] = [1.27*sign, 0., 0.5, 1.];
                c[5] = [0.,1.,0.,1.1];
                c[6][3] = 6.;
                assert!(!in_frustum(bounds, &c, 0.));
                c[4 + axis][1] = -0.11*sign;
                assert!(in_frustum(bounds, &c, 0.));
                c[4 + axis][1] = 0.11*sign;
                assert!(!in_frustum(bounds, &c, 0.));
                c[4 + axis][1] = -0.11*sign;
                c[6][3] = 7.;
                assert!(!in_frustum(bounds, &c, 0.));
            }
        }
    }

    #[test]
    fn grip_reach_extends_only_the_steering_bounds_and_only_in_the_trim_direction() {
        let bounds = [[-0.39, -0.42, -0.13], [0.39, 0.2, 0.33]];
        let mut c = [[0.;4];10];
        c[2][0] = 1.;
        c[5][3] = 1.;
        for (edge, trim) in [(-1.345, 0.020), (1.145, -0.020)] {
            c[3] = [edge, 0., 0.5, 1.];
            for slot in [2., 6., 14., 18., 22., 26., 30., 34.] {
                c[6][3] = slot;
                assert!(!in_frustum(bounds, &c, 0.));
                assert!(!in_frustum(bounds, &c, -trim));
                assert!(in_frustum(bounds, &c, trim));
            }
            for slot in [0., 1., 3., 4., 8., 10., 12., 15., 20., 23., 28., 31., 36.] {
                c[6][3] = slot;
                assert!(!in_frustum(bounds, &c, trim));
            }
        }
    }

    #[test]
    fn grip_trim_keeps_the_visible_bar_in_bounds_without_expanding_the_other_parts() {
        let bounds = [[-0.39, -0.42, -0.13], [0.39, 0.2, 0.33]];
        let mut c = [[0.;4];10];
        c[1][1] = 1.;
        c[5][3] = 1.;
        for (edge, trim) in [(-1.215, 0.020), (1.435, -0.020)] {
            c[3] = [0., edge, 0.5, 1.];
            for slot in [2., 6., 14., 18., 22., 26., 30., 34.] {
                c[6][3] = slot;
                c[4][3] = 0.;
                assert!(!in_frustum(bounds, &c, 0.));
                c[4][3] = trim;
                assert!(in_frustum(bounds, &c, 0.));
            }
            for slot in [0., 3., 4., 8., 10., 12., 15., 20., 23., 28., 31., 36.] {
                c[6][3] = slot;
                assert!(!in_frustum(bounds, &c, 0.));
            }
        }
    }

    #[test]
    fn rear_joints_weld_the_arm_across_hard_normals_and_isolate_the_frame() {
        let v = |y,z| DrawVertex {
            source: Vertex { position: [0., y, z], normal: [1.,0.,0.], rgba: [68,69,81,255] },
            travel: 0.,
        };
        let mut vertices = [
            v(0.41,-0.14), v(0.44,-0.17), v(0.38,-0.20),
            v(0.38,-0.20), v(0.29,-0.65), v(0.33,-0.63),
            v(0.40,-0.19), v(0.71,-0.26), v(0.61,-0.36),
            v(0.34,-0.62), v(0.34,-0.64), v(0.32,-0.63),
        ];
        vertices[3].source.normal = [0.,1.,0.];
        rear_joints(&mut vertices, &[0,1,2,3,4,5,6,7,8,9,10,11], super::super::Bike::Light);
        assert_eq!(vertices.map(|v| v.travel), [-1.,-1.,-1.,-1.,-1.,-1.,0.,0.,0.,1.,1.,1.]);
    }

    #[test]
    fn hugger_brackets_follow_the_cover_while_the_skid_plate_stays_on_the_frame() {
        let v = |y, z| DrawVertex {
            source: Vertex { position: [0.,y,z], normal: [1.,0.,0.], rgba: [29,31,35,255] },
            travel: 0.,
        };
        let mut vertices = [
            v(0.43,-0.32), v(0.61,-0.49), v(0.56,-0.42),
            v(0.40,-0.25), v(0.44,-0.32), v(0.42,-0.30),
            v(0.27,-0.06), v(0.47,0.22), v(0.35,0.12),
            v(0.42,-0.62), v(0.45,-0.31), v(0.44,-0.48),
        ];
        rear_joints(&mut vertices, &[0,1,2,3,4,5,6,7,8,9,10,11], super::super::Bike::Light);
        assert_eq!(vertices.map(|v| v.travel), [2.,2.,2.,2.,2.,2.,3.,3.,3.,-1.,-1.,-1.]);
    }

    #[test]
    fn rear_travel_keeps_rider_contacts_fixed_and_the_axle_aligned() {
        use crate::emoto::Bike;
        // Signed distances to the fitted seat-to-crown line. The shader's
        // swingarm weight is zero at both footrests and one at the axle.
        for (bike, reference, hub, peg, min_travel, profile) in [
            (Bike::Light, 1.075_f32, -0.4638449, -0.467, -0.28, -1.),
            (Bike::Ultra, 0.980, -0.5443214, -0.482, -0.20, -2.),
            (Bike::Ember, 1.047, -0.6377952, -0.621, -0.20, -1.),
            (Bike::Arctic, 1., -0.4797184, -0.495, -0.20, -1.),
        ] {
            for scale in [0.8, 0.92, 1., 1.2] {
                for i in 0..=100 {
                    let travel = min_travel + (0.15 - min_travel) * i as f32 / 100.;
                    let stretch = 1. + travel / hub;
                    let mut m = [0.; 16];
                    m[0] = -scale;
                    m[5] = scale * stretch * 0.6;
                    m[6] = scale * stretch * 0.8;
                    let [change, id] = rider_fit(bike, &m);
                    assert!((id - profile * scale).abs() < 1e-6);
                    // Undo the frame scaling around the moving hub.
                    let inverse = (1. + change) / reference;
                    let s = if id > -1.5 { -id } else { -0.5 * id };
                    let local = hub + inverse * 0.30 / s;
                    let height = (stretch * local - hub - travel) * scale;
                    assert!((height - 0.30).abs() < 1e-6);
                    let fitted = |d: f32, w: f32| (d + change * (d - hub * w)) * stretch;
                    assert!((fitted(peg, 0.) - reference * peg).abs() < 1e-6);
                    assert!((fitted(hub, 1.) - hub - travel).abs() < 1e-6);
                    // The linear hinge has no Y derivative of its own.
                    assert!(1. + change > 0.2);
                }
            }
        }
        assert_eq!(rider_fit(Bike::Light, &[0.; 16]), [0., 0.]);
    }

    #[test]
    fn trim_and_riser_touch_only_their_own_parts_and_constant_lanes() {
        use crate::emoto::{Bike, Mode, Sample, Session, pack};
        let asset = Arc::new(pack::tests::fixture(Bike::Ultra, Mode::Manual));
        let mut session = Session::new(Bike::Ultra, 7, asset);
        let parked = Sample {
            bike: [5.,10.,1.], right: [1.,0.,0.], forward: [0.,1.,0.], up: [0.,0.,1.],
            camera: [5.,5.,2.], camera_right: [1.,0.,0.],
            camera_forward: [0.,1.,0.], camera_up: [0.,0.,1.],
            fov_deg: 65., steer_rad: 0., travel_m: 0., speed_mps: 0.,
        };
        let mut frame = session.update(parked, false, std::time::Instant::now()).unwrap();
        let encode = |f: &crate::emoto::Frame| {
            let mut parts = [[[0.; 4]; 10]; 4];
            appearance(&mut parts, f);
            parts
        };
        // The synthetic pack is not a matched rig.
        assert_eq!(encode(&frame), [[[0.; 4]; 10]; 4]);
        frame.grip_mm = 20;
        assert_eq!(encode(&frame), [[[0.; 4]; 10]; 4]);
        frame.grip_mm = 0;
        frame.front_in = 21;
        frame.rear_in = 16;
        frame.style = 1;
        frame.contact = false;
        let parts = encode(&frame);
        for mm in [-20,-2,2,20] {
            frame.grip_mm = mm;
            let trimmed = encode(&frame);
            let mut expected = parts;
            expected[1][4][3] = mm as f32 * 0.001;
            assert_eq!(trimmed, expected);
        }
        frame.grip_mm = 0;
        for (i, c) in parts.iter().enumerate() {
            assert_eq!(c[6][3], (i + 1) as f32);
            assert_eq!(c[9][3], if i == 1 { 0.078 } else { 0. });
            assert_eq!(c[5][3] > 0., i >= 1);
            assert!((c[4][3] - [-0.020, 0., 0.0254, -0.0381][i]).abs() < 1e-6);
            for (row, values) in c.iter().enumerate() {
                assert_eq!(&values[..3], &[0.; 3]);
                if !matches!(row, 4 | 5 | 6 | 9) { assert_eq!(values[3], 0.); }
            }
        }
        frame.contact = true;
        let mut loaded = parts;
        loaded[2][9][3] = 0.3;
        loaded[3][9][3] = 0.3;
        assert_eq!(encode(&frame), loaded);
        frame.contact = false;
        frame.bike = Some(Bike::Light);
        {
            let mut ride = frame.clone();
            assert_eq!(lamp_mode(&ride), 0.);
            ride.mounted = true;
            for bike in [Bike::Light, Bike::Ultra] {
                ride.bike = Some(bike);
                assert_eq!(lamp_mode(&ride), 1.);
                ride.braking = true;
                assert_eq!(lamp_mode(&ride), 2.);
                ride.studio = true;
                assert_eq!(lamp_mode(&ride), 2.);
                ride.braking = false;
                assert_eq!(lamp_mode(&ride), 1.);
                ride.studio = false;
            }
            for other in [None, Some(Bike::Volta), Some(Bike::Ember), Some(Bike::Arctic)] {
                ride.bike = other;
                assert_eq!(lamp_mode(&ride), 0.);
            }
            ride.bike = Some(Bike::Light);
            ride.speed_mps = 0.;
            assert_eq!(shadow::mode(&ride), shadow::Mode::Off);
            ride.speed_mps = 15.7;
            assert_eq!(shadow::mode(&ride), shadow::Mode::SunOnly);
            ride.studio = true;
            assert_eq!(shadow::mode(&ride), shadow::Mode::SunOnly);
            ride.studio = false;
            assert!(!ride.contact);
            ride.contact = true;
            assert_eq!(shadow::mode(&ride), shadow::Mode::Contact);
            ride.contact = false;
            ride.mounted = false;
            assert_eq!(shadow::mode(&ride), shadow::Mode::Off);
            ride.mounted = true;
            ride.front_in = 0;
            assert_eq!(shadow::mode(&ride), shadow::Mode::Off);
        }
        frame.style = 0;
        frame.front_in = 19;
        frame.rear_in = 17;
        let mut expected = [[[0.; 4]; 10]; 4];
        // Factory paint uses the matched rig's own material response.
        for (i, c) in expected.iter_mut().enumerate() { c[6][3] = 5. + i as f32; }
        // The front keeps its original bead. Only the rear profile changes.
        expected[0][4][3] = 1.075 - 1.;
        expected[0][5][3] = -1.;
        expected[1][5][3] = 1.;
        expected[1][9][3] = -0.028;
        expected[3][4][3] = -2. * 0.0127;
        expected[3][5][3] = 0.285;
        assert_eq!(encode(&frame), expected);
        // The additive footboard never inherits a rim or grip adjustment.
        frame.bike = None;
        frame.grip_mm = 20;
        let mut deck = [[[0.; 4]; 10]; 4];
        for (i, c) in deck.iter_mut().enumerate() { c[6][3] = 9. + i as f32; }
        assert_eq!(encode(&frame), deck);
        frame.jet_power = Some(0.75);
        frame.taken = Instant::now();
        let jets = encode(&frame);
        assert_eq!(jets, encode(&frame));
        assert_eq!(jets[0][4][3], 0.);
        assert_eq!(jets[0][5][3], 1.);
        assert_eq!(jets[1][4][3], 1.);
        assert_eq!(jets[2][4][3], 1.);
        assert_eq!(jets[3][9][3], 0.);
        assert_eq!(jets[3][4][3], 1.75);
        frame.taken += Duration::from_millis(115);
        assert_ne!(jets[3][5][3], encode(&frame)[3][5][3]);
        frame.taken += Duration::from_millis(3885);
        assert_eq!(jets, encode(&frame));
        frame.jet_wings = 0.4;
        frame.jet_boost = 0.85;
        let extended = encode(&frame);
        assert!(extended[0][4][3] > 0.97 && extended[0][5][3] > 0.20);
        assert_eq!(extended[3][9][3], 0.85);
        assert_eq!(extended[3][4][3], jets[3][4][3]);
    }

    #[test]
    fn only_the_newest_finished_flight_can_report_visibility() {
        let slots = [Some(11), None, Some(10), Some(12)];
        assert_eq!(newest_completed(slots.into_iter(), 9), None);
        assert_eq!(newest_completed(slots.into_iter(), 10), Some(2));
        assert_eq!(newest_completed(slots.into_iter(), 11), Some(0));
        assert_eq!(newest_completed(slots.into_iter(), 15), Some(3));
        assert_eq!(newest_completed(slots.into_iter(), u64::MAX), None);
        assert_eq!(newest_completed([None; 4].into_iter(), 15), None);
    }

    #[test]
    fn light_meter_is_rig_wide_and_bounded_and_ignores_copy_only_targets() {
        let mut p = [[[0.;4];10];4];
        let mut src = D3D12_RESOURCE_DESC { Format: DXGI_FORMAT_R8G8B8A8_TYPELESS, ..Default::default() };
        let size = [1920, 1080];
        p[2][3] = [-3.,0.,0.,4.];
        p[3][3] = [3.,0.,0.,4.];
        assert!(light_meter(&p, size, src).is_none());
        p[0][6][3] = 1.;
        let center = light_meter(&p, size, src).unwrap();
        assert_eq!(center[..2], [960.,540.]);
        p[0][6][3] = 5.;
        p[2][3] = [30.,-22.,0.,4.];
        let [u,v,dx,dy] = light_meter(&p, size, src).unwrap();
        assert!(u + 2.*dx < 1920. && v + 2.*dy < 1080.);
        src.Flags = D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE;
        assert!(light_meter(&p, size, src).is_none());
        src.Flags = D3D12_RESOURCE_FLAG_NONE;
        src.Format = DXGI_FORMAT_B8G8R8A8_UNORM_SRGB;
        assert!(light_meter(&p, size, src).is_none());
    }

    #[test]
    fn deck_can_publish_a_fresh_pose_after_a_cold_surface_expires_the_old_one() {
        let first_pose = Instant::now();
        let warm = first_pose + Duration::from_millis(1507);
        assert!(warm - first_pose > super::super::FRESH);
        let last = Some(warm);
        assert!(!can_retire(true, false, last, warm + Duration::from_millis(530)));
        assert!(!can_retire(true, true, last, warm + Duration::from_secs(3)));
        assert!(!can_retire(false, false, last, warm + Duration::from_secs(3)));
        assert!(can_retire(true, false, last, warm + Duration::from_secs(2)));
        assert!(can_retire(true, false, None, warm));
    }

    #[test]
    fn rigid_bike_shaders_compile_with_the_host_compiler() {
        let code = shaders().unwrap();
        assert!(std::ptr::eq(code, shaders().unwrap()));
        for blob in code {
            assert!(blob.starts_with(b"DXBC"));
        }
    }

    #[test]
    fn real_d3d12_bike_and_shadow_pipelines_accept_the_same_bar_fit() -> Result<()> {
        use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_0;
        use windows::Win32::Graphics::Dxgi::{
            CreateDXGIFactory2, IDXGIAdapter, IDXGIFactory4, DXGI_CREATE_FACTORY_FLAGS,
        };
        // Shader compilation alone cannot detect a mismatched root binding.
        // SAFETY: create an isolated software device without a swap chain.
        let device = unsafe {
            let factory = CreateDXGIFactory2::<IDXGIFactory4>(DXGI_CREATE_FACTORY_FLAGS(0))?;
            let adapter: IDXGIAdapter = factory.EnumWarpAdapter()?;
            let mut device: Option<ID3D12Device> = None;
            D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_11_0, &mut device)?;
            device.expect("D3D12 device on WARP")
        };
        for format in [DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_R10G10B10A2_UNORM] {
            let _pass = Pass::new(&device, format)?;
        }
        Ok(())
    }

    #[test]
    fn accepts_a_smaller_depth_guide_but_never_an_incompatible_view() {
        let plain = |format| D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: 1920,
            Height: 1080,
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: format,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            ..Default::default()
        };
        let color = plain(DXGI_FORMAT_R8G8B8A8_TYPELESS);
        let check = |d, hdr| formats(color, d, [1920,1080], [1280,720], DXGI_FORMAT_R8G8B8A8_UNORM, hdr);
        let mut depth = plain(DXGI_FORMAT_R32_TYPELESS);
        depth.Width = 1280;
        depth.Height = 720;
        assert_eq!(check(depth, false), Some(DXGI_FORMAT_R32_FLOAT));
        assert_eq!(check(depth, true), None);
        assert_eq!(check(plain(DXGI_FORMAT_R24G8_TYPELESS), false), Some(DXGI_FORMAT_R24_UNORM_X8_TYPELESS));
        assert_eq!(check(plain(DXGI_FORMAT_D32_FLOAT), false), None);
        depth.Height = 719;
        assert_eq!(check(depth, false), None);
        depth.Height = 720;
        depth.Flags = D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE;
        assert_eq!(check(depth, false), None);
        depth.Flags = D3D12_RESOURCE_FLAG_NONE;
        depth.SampleDesc.Count = 4;
        assert_eq!(check(depth, false), None);
    }

    #[test]
    fn source_columns_land_in_clip_space_and_keep_depth_and_jitter_separate() {
        let mut identity = [[0.0; 4]; 4];
        for i in 0..4 { identity[i][i] = 1.0; }
        let mut view = View {
            to_world: identity, from_world: identity, to_clip: identity, from_clip: identity,
            near: 0.1, far: 100.0, fov: 1.0, aspect: 1.0,
        };
        view.to_world[3][0] = 5000.0;
        view.from_world[3][0] = -5000.0;
        let mut m = [0.,2.,0.,0., -1.,0.,0.,0., 0.,0.,1.,0., 5000.,0.,0.5,1.];
        let encode = |m: &[f32; 16]| constants(m, &view, [1920,1080], [960,540], [0.25,-0.25], true, 0.);
        let c = encode(&m).unwrap();
        assert_eq!(c[0], [0.,2.,0.,0.]);
        assert_eq!(c[3], [0.,0.,0.5,1.]);
        assert_eq!(c[4], [0.,0.5,0.,0.]);
        assert_eq!(c[8], [0.5,0.5,959.,539.]);
        assert_eq!(c[9], [0.25,-0.25,1.,0.]);
        let bounds = [[-0.25;3], [0.25;3]];
        assert!(in_frustum(bounds, &c, 0.));
        m[12] += 3.0;
        assert!(!in_frustum(bounds, &encode(&m).unwrap(), 0.));
        m[1] = 0.0;
        assert!(encode(&m).is_none());
    }
}
