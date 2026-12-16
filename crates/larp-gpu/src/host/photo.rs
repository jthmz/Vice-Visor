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
    composite: bool,
    hdr: bool,
}

impl<T> Scene<T> {
    fn select(frame: u64, base: &Arc<T>, selected: Option<&Arc<T>>, visible: bool, hdr: bool) -> Self {
        // Retain the old title plane for ordinary, NR-only and private probe frames.
        let bike = selected.filter(|_| visible);
        Self {
            frame,
            source: Arc::downgrade(bike.unwrap_or(base)),
            composite: bike.is_some(),
            hdr,
        }
    }

    fn before_bike_draw(&mut self) {
        // Preserve the frame watermark but retire the reusable color surface.
        if self.composite {
            self.source = Weak::new();
        }
    }

    fn live(&self, now: u64) -> Option<Arc<T>> {
        // A present already in progress can have incremented the counter.
        if now.wrapping_sub(self.frame) > 1 {
            return None;
        }
        self.source.upgrade()
    }
}

// No swap-chain buffer, texture allocation or title handle is kept alive
// between frames. A visible bike or scooter deck is part of the scene.
// Extra UI planes, host frame generation and desktop composition are excluded.
static LAST: Mutex<Option<Scene<HostTexture>>> = Mutex::new(None);

// A hidden probe can overwrite the previous visible bike's texture. Invalidate
// before submitting any draw. A reader that already upgraded the Weak holds
// host.submitted, so its copy precedes the draw. Release LAST before submission.
pub(super) fn before_bike_draw() {
    if let Some(scene) = LAST.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        scene.before_bike_draw();
    }
}

pub(super) fn presented(
    frame: u64,
    base: &Arc<HostTexture>,
    selected: Option<&Arc<HostTexture>>,
    visible: bool,
) {
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if last.as_ref().is_none_or(|prev| prev.frame <= frame) {
        *last = Some(Scene::select(frame, base, selected, visible, crate::hdr::hdr_active()));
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
    // A present can be drawing into the previous photo surface. Wait for
    // its decision (visible composite or base scene), in the presenter's
    // own lock order. Never wait for a present while holding submitted.
    let presenter = host.presenter.lock().unwrap_or_else(|e| e.into_inner());
    let submitted = host.submitted.lock().unwrap_or_else(|e| e.into_inner());
    let (scene, hdr) = {
        let last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        last.as_ref()
            .and_then(|s| s.live(crate::queue::presented()).map(|t| (t, s.hdr)))
            .ok_or_else(|| io::Error::other("no current game scene"))?
    };
    // The submission lock now orders the copy before the next reuse.
    drop(presenter);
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
    fn shutter_includes_only_visible_bikes_and_never_a_reused_probe() {
        let (base, nr, color) = (Arc::new(1), Arc::new(2), Arc::new(3));
        for enhanced in [None, Some(&nr)] {
            for (probe, draw, expected) in [
                (false, None, 1),
                (true, Some(&color), 1),
                (false, Some(&color), 3),
            ] {
                let (shown, submitted) = crate::emoto::select_scene(probe, draw, enhanced);
                let mut scene = Scene::select(14, &base, shown, submitted && !probe, false);
                assert_eq!(scene.live(14).as_deref(), Some(&expected));
                assert_eq!(Arc::strong_count(&color), 1);
                scene.before_bike_draw();
                // The next draw may still be pending or fail after reusing the surface.
                assert_eq!(scene.live(15).as_deref(), (expected == 1).then_some(&1));
            }
        }
    }

    #[test]
    fn photo_does_not_pin_textures_or_use_an_old_scene() {
        let owner = Arc::new(123);
        let scene = Scene {
            frame: 14,
            source: Arc::downgrade(&owner),
            composite: false,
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
