//! Verified D3D11 tile conversion on a physical GPU separate from the renderer.

use std::cmp::Reverse;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use larp_formats::texture::{Desc, Dimension, Layout, Swizzle};
use windows::Win32::Foundation::{
    E_FAIL, E_POINTER, HANDLE, HMODULE, LUID, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows::Win32::Graphics::{
    Direct3D::{
        D3D_DRIVER_TYPE_UNKNOWN, D3D_FEATURE_LEVEL_11_0, D3D11_SRV_DIMENSION_BUFFEREX,
        Fxc::D3DCompile,
    },
    Direct3D11::*,
    Dxgi::{
        Common::DXGI_FORMAT_R32_TYPELESS, CreateDXGIFactory1, DXGI_ADAPTER_DESC1,
        DXGI_ADAPTER_FLAG_REMOTE, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_ERROR_NOT_FOUND,
        DXGI_ERROR_WAIT_TIMEOUT, DXGI_ERROR_WAS_STILL_DRAWING, IDXGIAdapter, IDXGIAdapter1,
        IDXGIDevice2, IDXGIFactory1,
    },
};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::core::{Error, Interface, Result, s};

use crate::arc_layout::Plan;

const MAX_BUFFER: usize = 64 * 1024 * 1024;
const READBACK_TIMEOUT_MS: u32 = 100;
const FIRST_READBACK_TIMEOUT_MS: u32 = 500;

struct State {
    worker: Option<Worker>,
    unavailable_for: Option<LUID>,
    // Keep the event valid if DXGI still has a signal queued on a rejected device.
    // A rejected adapter is never tried again during this process.
    rejected: Vec<(LUID, Option<OwnedHandle>)>,
}

struct Worker {
    adapter: LUID,
    name: String,
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    dxgi: IDXGIDevice2,
    copied: OwnedHandle,
    shader: ID3D11ComputeShader,
    constants: ID3D11Buffer,
    buffers: Option<Buffers>,
    first_readback: bool,
}

// DedicatedVideoMemory is a ranking hint. Integrated adapters remain eligible
// when their device, shader and round-trip parity checks succeed.
fn candidate_rank(desc: &DXGI_ADAPTER_DESC1, primary: LUID) -> Option<(bool, usize)> {
    if desc.AdapterLuid == primary
        || desc.Flags & (DXGI_ADAPTER_FLAG_REMOTE.0 | DXGI_ADAPTER_FLAG_SOFTWARE.0) as u32 != 0
        || !matches!(desc.VendorId, 0x8086 | 0x1002 | 0x10de)
    {
        return None;
    }
    Some((
        (desc.VendorId, desc.DeviceId) == (0x8086, 0x56a5),
        desc.DedicatedVideoMemory,
    ))
}

struct Candidate {
    rank: (bool, usize),
    adapter: IDXGIAdapter1,
    desc: DXGI_ADAPTER_DESC1,
}

fn candidates(primary: LUID) -> Result<Vec<Candidate>> {
    // SAFETY: only enumerate adapters and read their descriptors. No device
    // creation or shader compilation on the availability probe.
    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1()? };
    let mut result = Vec::new();
    for index in 0..32 {
        let adapter = match unsafe { factory.EnumAdapters1(index) } {
            Ok(adapter) => adapter,
            Err(error) if error.code() == DXGI_ERROR_NOT_FOUND => break,
            Err(error) => return Err(error),
        };
        let desc = unsafe { adapter.GetDesc1()? };
        if let Some(rank) = candidate_rank(&desc, primary) {
            result.push(Candidate {
                rank,
                adapter,
                desc,
            });
        }
    }
    result.sort_by_key(|candidate| Reverse(candidate.rank));
    Ok(result)
}

pub(crate) fn has_secondary(primary: LUID) -> Result<bool> {
    Ok(!candidates(primary)?.is_empty())
}

struct Buffers {
    capacity: usize,
    input: ID3D11Buffer,
    srv: ID3D11ShaderResourceView,
    output: ID3D11Buffer,
    uav: ID3D11UnorderedAccessView,
    readback: ID3D11Buffer,
}

fn buffer(device: &ID3D11Device, desc: D3D11_BUFFER_DESC) -> Result<ID3D11Buffer> {
    let mut buf = None;
    unsafe { device.CreateBuffer(&desc, None, Some(&mut buf))? };
    Ok(buf.ok_or(E_POINTER)?)
}

impl Buffers {
    fn new(device: &ID3D11Device, capacity: usize) -> Result<Self> {
        let raw = D3D11_BUFFER_DESC {
            ByteWidth: capacity as u32,
            Usage: D3D11_USAGE_DEFAULT,
            MiscFlags: D3D11_RESOURCE_MISC_BUFFER_ALLOW_RAW_VIEWS.0 as u32,
            ..Default::default()
        };
        let input = buffer(
            device,
            D3D11_BUFFER_DESC {
                BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
                ..raw
            },
        )?;
        let output = buffer(
            device,
            D3D11_BUFFER_DESC {
                BindFlags: D3D11_BIND_UNORDERED_ACCESS.0 as u32,
                ..raw
            },
        )?;
        let readback = buffer(
            device,
            D3D11_BUFFER_DESC {
                ByteWidth: raw.ByteWidth,
                Usage: D3D11_USAGE_STAGING,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                ..Default::default()
            },
        )?;

        let num_words = raw.ByteWidth / 4;
        let mut srv = None;
        let mut uav = None;
        unsafe {
            device.CreateShaderResourceView(
                &input,
                Some(&D3D11_SHADER_RESOURCE_VIEW_DESC {
                    Format: DXGI_FORMAT_R32_TYPELESS,
                    ViewDimension: D3D11_SRV_DIMENSION_BUFFEREX,
                    Anonymous: D3D11_SHADER_RESOURCE_VIEW_DESC_0 {
                        BufferEx: D3D11_BUFFEREX_SRV {
                            FirstElement: 0,
                            NumElements: num_words,
                            Flags: D3D11_BUFFEREX_SRV_FLAG_RAW.0 as u32,
                        },
                    },
                }),
                Some(&mut srv),
            )?;
            device.CreateUnorderedAccessView(
                &output,
                Some(&D3D11_UNORDERED_ACCESS_VIEW_DESC {
                    Format: DXGI_FORMAT_R32_TYPELESS,
                    ViewDimension: D3D11_UAV_DIMENSION_BUFFER,
                    Anonymous: D3D11_UNORDERED_ACCESS_VIEW_DESC_0 {
                        Buffer: D3D11_BUFFER_UAV {
                            FirstElement: 0,
                            NumElements: num_words,
                            Flags: D3D11_BUFFER_UAV_FLAG_RAW.0 as u32,
                        },
                    },
                }),
                Some(&mut uav),
            )?;
        }
        Ok(Self {
            capacity,
            input,
            srv: srv.ok_or(E_POINTER)?,
            output,
            uav: uav.ok_or(E_POINTER)?,
            readback,
        })
    }
}

impl Worker {
    fn create(primary: LUID, rejected: &mut Vec<(LUID, Option<OwnedHandle>)>) -> Result<Self> {
        for Candidate { adapter, desc, .. } in candidates(primary)? {
            if rejected.iter().any(|item| item.0 == desc.AdapterLuid) {
                continue;
            }
            let end = desc
                .Description
                .iter()
                .position(|&ch| ch == 0)
                .unwrap_or(desc.Description.len());
            let name = String::from_utf16_lossy(&desc.Description[..end]);
            let luid = desc.AdapterLuid;
            let init = adapter
                .cast()
                .and_then(|adapter| Self::on_adapter(adapter, luid, name.clone()));
            match init {
                Ok(mut worker) => match worker.self_check() {
                    Ok(()) => {
                        tracing::info!(adapter = %name, luid_high = luid.HighPart, luid_low = luid.LowPart,
                            "detiling: secondary GPU self-check passed");
                        return Ok(worker);
                    }
                    Err(error) => {
                        tracing::warn!(adapter = %name, %error, "detiling: secondary GPU self-check failed");
                        rejected.push((luid, Some(worker.copied)));
                    }
                },
                Err(error) => {
                    tracing::warn!(adapter = %name, %error, "detiling: secondary GPU device unavailable");
                    rejected.push((luid, None));
                }
            }
        }
        Err(DXGI_ERROR_NOT_FOUND.into())
    }

    fn on_adapter(adapter: IDXGIAdapter, luid: LUID, name: String) -> Result<Self> {
        let mut device = None;
        let mut context = None;
        let mut code = None;
        let mut shader = None;
        let source = include_str!("arc_detile.hlsl");
        let device = unsafe {
            D3D11CreateDevice(
                &adapter,
                D3D_DRIVER_TYPE_UNKNOWN,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_FLAG::default(),
                Some(&[D3D_FEATURE_LEVEL_11_0]),
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?;
            let device = device.ok_or(E_POINTER)?;
            D3DCompile(
                source.as_ptr().cast(),
                source.len(),
                s!("arc_detile.hlsl"),
                None,
                None,
                s!("main"),
                s!("cs_5_0"),
                0,
                0,
                &mut code,
                None,
            )?;
            let code = code.ok_or(E_POINTER)?;
            let bytes =
                std::slice::from_raw_parts(code.GetBufferPointer().cast(), code.GetBufferSize());
            device.CreateComputeShader(bytes, None, Some(&mut shader))?;
            device
        };
        let constants = buffer(
            &device,
            D3D11_BUFFER_DESC {
                ByteWidth: 32,
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                ..Default::default()
            },
        )?;
        let dxgi = device.cast()?;
        let copied =
            unsafe { OwnedHandle::from_raw_handle(CreateEventW(None, false, false, None)?.0) };
        Ok(Self {
            adapter: luid,
            name,
            device,
            context: context.ok_or(E_POINTER)?,
            dxgi,
            copied,
            shader: shader.ok_or(E_POINTER)?,
            constants,
            buffers: None,
            first_readback: true,
        })
    }

    fn self_check(&mut self) -> Result<()> {
        // Odd dimensions and padded rows exercise partial thread groups, all
        // Load/Store widths, swizzled addresses and the host's row-copy path.
        for (block, element_bytes, width, swizzle) in [
            (1, 4, 137, Swizzle::SW_64KB_S),
            (4, 8, 113, Swizzle::SW_256B_S),
            (4, 16, 113, Swizzle::SW_4KB_D),
            (1, 1, 116, Swizzle::SW_256B_D),
            (1, 2, 114, Swizzle::SW_4KB_S),
            (4, 16, 269, Swizzle::SW_64KB_D),
        ] {
            let layout = Layout::new(&Desc {
                dimension: Dimension::Tex2d,
                width,
                height: 77,
                depth: 1,
                mips: 1,
                element_bytes,
                block,
                samples: 1,
                swizzle,
            })
            .map_err(|_| E_FAIL)?;
            let mut seed = 0xc583_3c99_u32;
            let source: Vec<u8> = (0..layout.size)
                .map(|_| {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    (seed >> 24) as u8
                })
                .collect();
            let plan = if element_bytes < 4 {
                Plan::with_narrow(&layout, 0, 0, source.len(), true)
            } else {
                Plan::new(&layout, 0, 0, source.len())
            }
            .ok_or(E_FAIL)?;
            let pitch = plan.row_bytes + 32;
            let size = pitch * plan.rows;
            let mut expected = vec![0xa9; size];
            let mut got = expected.clone();
            layout
                .detile(&source, 0, 0, &mut expected, pitch, size)
                .map_err(|_| E_FAIL)?;
            let transfer = Transfer::new(&plan, &source, &mut got, pitch).ok_or(E_FAIL)?;
            self.dispatch(transfer)?;
            if got != expected {
                return Err(Error::new(
                    E_FAIL,
                    "detile output differs from the CPU reference",
                ));
            }
        }
        Ok(())
    }

    fn dispatch(&mut self, transfer: Transfer<'_>) -> Result<()> {
        let Transfer {
            plan,
            src,
            dst,
            pitch,
            output_size,
        } = transfer;
        let size = src.len().max(output_size);
        if self.buffers.as_ref().is_none_or(|b| b.capacity < size) {
            self.buffers = Some(Buffers::new(&self.device, size.next_power_of_two())?);
        }
        let buffers = self.buffers.as_ref().ok_or(E_POINTER)?;
        let byte_range = |bytes: usize| D3D11_BOX {
            right: bytes as u32,
            bottom: 1,
            back: 1,
            ..Default::default()
        };
        let ctx = &self.context;
        let timeout_ms = if self.first_readback {
            FIRST_READBACK_TIMEOUT_MS
        } else {
            READBACK_TIMEOUT_MS
        };
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        // SAFETY: Transfer bounds both byte ranges to the allocations. The
        // immediate context is private and accessed only under the worker lock.
        unsafe {
            ctx.UpdateSubresource(
                &buffers.input,
                0,
                Some(&byte_range(src.len())),
                src.as_ptr().cast(),
                0,
                0,
            );
            ctx.UpdateSubresource(
                &self.constants,
                0,
                None,
                plan.constants.as_ptr().cast(),
                0,
                0,
            );
            ctx.CSSetShader(&self.shader, None);
            ctx.CSSetConstantBuffers(0, Some(std::slice::from_ref(&Some(self.constants.clone()))));
            ctx.CSSetShaderResources(0, Some(std::slice::from_ref(&Some(buffers.srv.clone()))));
            ctx.CSSetUnorderedAccessViews(0, 1, Some(&Some(buffers.uav.clone())), None);
            ctx.Dispatch(plan.groups[0], plan.groups[1], 1);
            ctx.CSSetShaderResources(0, Some(&[None]));
            ctx.CSSetUnorderedAccessViews(0, 1, Some(&None), None);
            ctx.CopySubresourceRegion(
                &buffers.readback,
                0,
                0,
                0,
                0,
                &buffers.output,
                0,
                Some(&byte_range(output_size)),
            );
            ctx.Flush();
            let event = HANDLE(self.copied.as_raw_handle());
            self.dxgi.EnqueueSetEvent(event)?;
            let deadline = Instant::now() + Duration::from_millis(timeout_ms.into());
            match WaitForSingleObject(event, timeout_ms) {
                WAIT_OBJECT_0 => (),
                WAIT_TIMEOUT => return Err(DXGI_ERROR_WAIT_TIMEOUT.into()),
                _ => return Err(Error::from_thread()),
            }
            // The Arc driver can still return WAS_STILL_DRAWING after signaling the event.
            // Keep the wait bounded even if the staging resource never becomes mappable.
            loop {
                match ctx.Map(
                    &buffers.readback,
                    0,
                    D3D11_MAP_READ,
                    D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32,
                    Some(&mut mapped),
                ) {
                    Ok(()) => break,
                    Err(error) if error.code() == DXGI_ERROR_WAS_STILL_DRAWING => {
                        if Instant::now() >= deadline {
                            return Err(DXGI_ERROR_WAIT_TIMEOUT.into());
                        }
                        std::thread::sleep(Duration::from_millis(1));
                    }
                    Err(error) => return Err(error),
                }
            }
        }
        // SAFETY: The mapped staging buffer is at least output_size bytes. Each destination row
        // has room for row_bytes, including a final row without trailing padding.
        unsafe {
            if mapped.pData.is_null() {
                ctx.Unmap(&buffers.readback, 0);
                return Err(E_POINTER.into());
            }
            if let Err(error) = self.device.GetDeviceRemovedReason() {
                ctx.Unmap(&buffers.readback, 0);
                return Err(error);
            }
            let compact = std::slice::from_raw_parts(mapped.pData.cast::<u8>(), output_size);
            for (row, data) in dst
                .chunks_mut(pitch)
                .zip(compact.chunks_exact(plan.row_bytes))
            {
                row[..plan.row_bytes].copy_from_slice(data);
            }
            ctx.Unmap(&buffers.readback, 0);
        }
        self.first_readback = false;
        Ok(())
    }
}

// Bound both the CPU row copies and the compact D3D11 buffers before we
// touch hardware. The same checks apply to startup parity and game uploads.
struct Transfer<'a> {
    plan: &'a Plan,
    src: &'a [u8],
    dst: &'a mut [u8],
    pitch: usize,
    output_size: usize,
}

impl<'a> Transfer<'a> {
    fn new(plan: &'a Plan, tiled: &'a [u8], linear: &'a mut [u8], pitch: usize) -> Option<Self> {
        let src = tiled.get(plan.source.clone())?;
        let output_size = plan.rows.checked_mul(plan.row_bytes)?;
        let [width, height, stride, tiles, sx, sy, _, _] = plan.constants;
        if output_size == 0
            || output_size > src.len()
            || src.len() > MAX_BUFFER
            || !src.len().is_multiple_of(4)
            || pitch < plan.row_bytes
            || !matches!(stride, 4 | 8 | 16)
            || width.checked_mul(stride)? as usize != plan.row_bytes
            || height as usize != plan.rows
            || sx > 8
            || sy > 8
            || width.div_ceil(1 << sx) > tiles
            || plan.groups != [width.div_ceil(8), height.div_ceil(8)]
            || plan.groups.iter().any(|&n| !(1..=65535).contains(&n))
        {
            return None;
        }
        let tile_bytes = stride << (sx + sy);
        let padded = tiles
            .checked_mul(height.div_ceil(1 << sy))?
            .checked_mul(tile_bytes)?;
        if padded as usize > src.len() {
            return None;
        }
        let required = (plan.rows - 1)
            .checked_mul(pitch)?
            .checked_add(plan.row_bytes)?;
        let dst = linear.get_mut(..required)?;
        Some(Self {
            plan,
            src,
            dst,
            pitch,
            output_size,
        })
    }
}

/// A false result always leaves the destination untouched for the CPU path.
pub(crate) fn try_detile(
    plan: &Plan,
    tiled: &[u8],
    linear: &mut [u8],
    pitch: usize,
    primary: LUID,
) -> bool {
    let Some(transfer) = Transfer::new(plan, tiled, linear, pitch) else {
        return false;
    };
    static STATE: Mutex<State> = Mutex::new(State {
        worker: None,
        unavailable_for: None,
        rejected: Vec::new(),
    });
    let Ok(mut state) = STATE.try_lock() else {
        return false;
    };
    if state.unavailable_for == Some(primary) {
        return false;
    }
    if state
        .worker
        .as_ref()
        .is_none_or(|worker| worker.adapter == primary)
    {
        state.worker = match Worker::create(primary, &mut state.rejected) {
            Ok(worker) => {
                state.unavailable_for = None;
                crate::dual_gpu::set_worker(&worker.name);
                Some(worker)
            }
            Err(error) => {
                state.unavailable_for = Some(primary);
                crate::dual_gpu::worker_failed();
                tracing::warn!(%error, "detiling: no verified secondary GPU available, using CPU");
                None
            }
        };
    }
    let Some(worker) = state.worker.as_mut() else {
        return false;
    };
    if let Err(error) = worker.dispatch(transfer) {
        crate::dual_gpu::worker_failed();
        tracing::warn!(adapter = %worker.name, %error, "detiling: secondary GPU transfer failed, using CPU");
        if let Some(failed) = state.worker.take() {
            state.rejected.push((failed.adapter, Some(failed.copied)));
        }
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adapter_rank_excludes_renderer_remote_software_and_unknown_vendors() {
        let primary = LUID {
            LowPart: 7,
            HighPart: 1,
        };
        let secondary = LUID {
            LowPart: 7,
            HighPart: 2,
        };
        let desc = DXGI_ADAPTER_DESC1 {
            AdapterLuid: secondary,
            VendorId: 0x10de,
            ..Default::default()
        };
        assert!(candidate_rank(&desc, primary).is_some());
        assert!(candidate_rank(&desc, secondary).is_none());
        for flag in [DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_ADAPTER_FLAG_REMOTE] {
            assert!(
                candidate_rank(
                    &DXGI_ADAPTER_DESC1 {
                        Flags: flag.0 as u32,
                        ..desc
                    },
                    primary
                )
                .is_none()
            );
        }
        assert!(
            candidate_rank(
                &DXGI_ADAPTER_DESC1 {
                    VendorId: 0xffff,
                    ..desc
                },
                primary
            )
            .is_none()
        );
    }

    #[test]
    fn proven_a380_then_dedicated_memory_then_integrated() {
        let primary = LUID {
            LowPart: 17,
            HighPart: 0,
        };
        let rank = |vendor, device, mib| {
            candidate_rank(
                &DXGI_ADAPTER_DESC1 {
                    VendorId: vendor,
                    DeviceId: device,
                    DedicatedVideoMemory: mib * 1_048_576_usize,
                    ..Default::default()
                },
                primary,
            )
            .unwrap()
        };
        assert!(rank(0x8086, 0x56a5, 6144) > rank(0x10de, 1, 8192));
        assert!(rank(0x10de, 1, 8192) > rank(0x1002, 2, 4096));
        assert!(rank(0x1002, 2, 4096) > rank(0x8086, 3, 0));
    }

    #[test]
    fn checked_transfer_accepts_short_last_row_and_rejects_bad_spans() {
        let layout = Layout::new(&Desc {
            dimension: Dimension::Tex2d,
            width: 29,
            height: 13,
            depth: 1,
            mips: 1,
            element_bytes: 4,
            block: 1,
            samples: 1,
            swizzle: Swizzle::SW_4KB_D,
        })
        .unwrap();
        let src = vec![0; layout.size as usize];
        let mut plan = Plan::new(&layout, 0, 0, src.len()).unwrap();
        let pitch = 256;
        let span = (plan.rows - 1) * pitch + plan.row_bytes;
        let mut dst = vec![0xab; span];
        let valid = Transfer::new(&plan, &src, &mut dst, pitch).unwrap();
        assert_eq!(valid.output_size, 29 * 13 * 4);
        assert_eq!(valid.dst.len(), span);
        assert!(Transfer::new(&plan, &src[1..], &mut dst, pitch).is_none());
        assert!(Transfer::new(&plan, &src, &mut dst[1..], pitch).is_none());
        assert!(Transfer::new(&plan, &src, &mut dst, plan.row_bytes - 1).is_none());
        assert!(Transfer::new(&plan, &src, &mut dst, usize::MAX).is_none());
        plan.groups[0] = 65_536;
        assert!(Transfer::new(&plan, &src, &mut dst, pitch).is_none());
        plan.groups[0] = 4;
        plan.constants[3] = u32::MAX;
        assert!(Transfer::new(&plan, &src, &mut dst, pitch).is_none());
        assert!(dst.iter().all(|&byte| byte == 0xab));
    }

    #[test]
    #[ignore = "requires two distinct local D3D12 hardware adapters with D3D11 compute"]
    fn real_secondary_matches_cpu_on_each_render_adapter() {
        use windows::Win32::Graphics::{
            Direct3D::D3D_FEATURE_LEVEL_12_0,
            Direct3D12::{D3D12CreateDevice, ID3D12Device},
            Dxgi::{
                CreateDXGIFactory2, DXGI_CREATE_FACTORY_FLAGS,
                DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE, IDXGIFactory6,
            },
        };
        // Use the same DXGI high-performance order as the game. Reverse the render role
        // for the second pass to exercise worker reselection on two physical adapters.
        let factory: IDXGIFactory6 =
            unsafe { CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)) }.unwrap();
        let mut tested = Vec::new();
        for index in 0..32 {
            let Ok(adapter) = (unsafe {
                factory.EnumAdapterByGpuPreference::<IDXGIAdapter1>(
                    index,
                    DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
                )
            }) else {
                break;
            };
            let desc = unsafe { adapter.GetDesc1() }.unwrap();
            if desc.Flags & (DXGI_ADAPTER_FLAG_SOFTWARE.0 | DXGI_ADAPTER_FLAG_REMOTE.0) as u32 != 0
                || tested.contains(&desc.AdapterLuid)
            {
                continue;
            }
            let mut render: Option<ID3D12Device> = None;
            if unsafe { D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_12_0, &mut render) }.is_err()
            {
                continue;
            }
            let render = render.unwrap();
            let primary = unsafe { render.GetAdapterLuid() };
            assert_eq!(primary, desc.AdapterLuid);
            assert!(has_secondary(primary).unwrap());
            let name = String::from_utf16_lossy(&desc.Description);
            let name = name.trim_end_matches('\0');
            eprintln!(
                "Render device: {name}, LUID {}:{}",
                primary.HighPart, primary.LowPart
            );
            let compressed = compare_dispatches_to_cpu(primary, 4, 1021, 691, &[8, 16]);
            let uncompressed = compare_dispatches_to_cpu(primary, 1, 255, 171, &[4, 8, 16]);
            // Both the base and first mip have whole dwords on each row;
            // the dimensions still cross macro-tiles and partial thread groups.
            let packed = compare_dispatches_to_cpu(primary, 1, 264, 171, &[1, 2]);
            eprintln!(
                "{compressed} block-compressed, {uncompressed} uncompressed, and {packed} packed secondary dispatches matched CPU bytes including row padding, with {name} as the render adapter."
            );
            tested.push(primary);
            if tested.len() == 2 {
                break;
            }
        }
        assert_eq!(
            tested.len(),
            2,
            "two distinct hardware render adapters are required"
        );
    }

    fn compare_dispatches_to_cpu(
        primary: LUID,
        block: u32,
        width: u32,
        height: u32,
        element_sizes: &[u32],
    ) -> usize {
        let mut cases = 0;
        for swizzle in [
            Swizzle::SW_256B_S,
            Swizzle::SW_256B_D,
            Swizzle::SW_4KB_S,
            Swizzle::SW_4KB_D,
            Swizzle::SW_64KB_S,
            Swizzle::SW_64KB_D,
        ] {
            for &element_bytes in element_sizes {
                let layout = Layout::new(&Desc {
                    dimension: Dimension::Tex2d,
                    width,
                    height,
                    depth: 2,
                    mips: 4,
                    element_bytes,
                    block,
                    samples: 1,
                    swizzle,
                })
                .unwrap();
                let mut seed = 0x3429_0aad_u32;
                let tiled: Vec<u8> = (0..layout.size)
                    .map(|_| {
                        seed ^= seed << 13;
                        seed ^= seed >> 17;
                        seed ^= seed << 5;
                        (seed >> 24) as u8
                    })
                    .collect();
                for mip in 0..layout.first_tail_mip.min(2) {
                    for slice in 0..2 {
                        let plan =
                            Plan::with_narrow(&layout, mip, slice, tiled.len(), true).unwrap();
                        let pitch = plan.row_bytes.next_multiple_of(256) + 256;
                        let span = (plan.rows - 1) * pitch + plan.row_bytes;
                        let mut expected = vec![0x93; span];
                        let mut actual = expected.clone();
                        layout
                            .detile(&tiled, mip, slice, &mut expected, pitch, span)
                            .unwrap();
                        assert!(
                            crate::arc_compute::try_detile(
                                &plan,
                                &tiled,
                                &mut actual,
                                pitch,
                                primary
                            ),
                            "no secondary dispatch for {swizzle:?}, block {block}, {element_bytes} B, mip {mip}, slice {slice}"
                        );
                        assert!(
                            actual == expected,
                            "byte mismatch in {swizzle:?}, block {block}, {element_bytes} B, mip {mip}, slice {slice}"
                        );
                        cases += 1;
                    }
                }
            }
        }
        assert!(cases >= 12 * element_sizes.len());
        cases
    }
}
