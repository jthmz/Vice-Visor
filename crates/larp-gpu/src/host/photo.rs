//! A title may request a screenshot on the very thread responsible for
//! presenting the next frame. Read the last live scene on demand instead of
//! waiting for another Present or continuously copying 4K frames to RAM.

use crate::resource::HostTexture;
use std::io;
use std::sync::{Arc, Mutex, Weak};
use windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_DIMENSION_TEXTURE2D;

struct Scene<T> {
    frame: u64,
    source: Weak<T>,
    hdr: bool,
}

impl<T> Scene<T> {
    fn live(&self, now: u64) -> Option<Arc<T>> {
        // A present already in progress can have incremented the counter.
        if now.wrapping_sub(self.frame) > 1 {
            return None;
        }
        self.source.upgrade()
    }
}

// No swap-chain buffer, texture allocation or title handle is kept alive
// between frames. The scene is the title's base plane, before extra UI planes,
// the Vice Visor overlay, host frame generation and desktop composition.
static LAST: Mutex<Option<Scene<HostTexture>>> = Mutex::new(None);

pub(crate) fn presented(frame: u64, source: &Arc<HostTexture>) {
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if last.as_ref().is_none_or(|prev| prev.frame <= frame) {
        *last = Some(Scene {
            frame,
            source: Arc::downgrade(source),
            hdr: crate::hdr::hdr_active(),
        });
    }
}

/// Encode one full-resolution game scene as an SDR PNG. No desktop fallback.
pub fn screenshot_png() -> io::Result<Vec<u8>> {
    let host = super::host().ok_or_else(|| io::Error::other("GPU is not ready"))?;
    let list = host
        .new_list()
        .map_err(|e| io::Error::other(e.to_string()))?;
    // Like the diagnostic target readback, bracket the copy using the source's
    // actual layouts. Unlike a present, this can run on an arbitrary thread.
    // Keep the submission lock from layout sampling through queue submission
    // so another list cannot change those layouts between the two.
    let submitted = host.submitted.lock().unwrap_or_else(|e| e.into_inner());
    let (scene, hdr) = {
        let last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        last.as_ref()
            .and_then(|s| s.live(crate::queue::presented()).map(|t| (t, s.hdr)))
            .ok_or_else(|| io::Error::other("no current game scene"))?
    };
    // SAFETY: the upgraded Arc owns the texture for the entire copy.
    let desc = unsafe { scene.texture.GetDesc() };
    if desc.Dimension != D3D12_RESOURCE_DIMENSION_TEXTURE2D
        || desc.SampleDesc.Count != 1
        || desc.Width == 0
        || desc.Height == 0
        || desc.Width > 16384
        || desc.Height > 16384
        || desc.Width * u64::from(desc.Height) > 8192 * 4320
    {
        return Err(io::Error::other("unsupported photo dimensions"));
    }
    let format = super::swap_format(desc.Format)
        .ok_or_else(|| io::Error::other("unsupported game scene format"))?;
    let (before, after) = crate::barriers::bracket(&scene, crate::barriers::ACCESS_COPY_SOURCE);
    crate::barriers::record_textures(&list.list, &before);
    let read = crate::capture::read_back(&host.device, &list.list, &scene.texture);
    crate::barriers::record_textures(&list.list, &after);
    list.note_gpu_work();
    list.close();
    let (buffer, footprint) =
        read.ok_or_else(|| io::Error::other("could not allocate photo readback"))?;
    // Same synchronous submission as Host::execute, with the lock already
    // taken. It waits for the GPU and releases the lock before encoding.
    let _ = host.submit(
        &[&list],
        false,
        false,
        crate::queues::GRAPHICS,
        [0; 2],
        false,
        Some(submitted),
    );
    drop(scene);
    drop(list);
    crate::capture::photo_png(&buffer, &footprint, format, hdr)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn photo_does_not_pin_textures_or_use_an_old_scene() {
        let owner = Arc::new(123);
        let scene = Scene {
            frame: 14,
            source: Arc::downgrade(&owner),
            hdr: false,
        };
        assert_eq!(Arc::strong_count(&owner), 1);
        assert_eq!(scene.live(14).as_deref(), Some(&123));
        assert!(scene.live(15).is_some());
        assert!(scene.live(16).is_none());
        assert!(scene.live(13).is_none());
        drop(owner);
        assert!(scene.live(14).is_none());
    }
}
