//! Optional, local Ember chain pose. The parked pack is a source of positions
//! and normals only. It never enters PACKS, session fitting, or rider control.
use super::{Asset, Bike, Frame, Mode, Vertex, pack};
use std::{path::Path, sync::{Arc, OnceLock}};

const FILE: &str = "ember-mx-parked-chain-break.vvbike";
const REVISED: &str = "13cc6fb19e2e609370614d136bef617f189235c20c3d92ba361cce3eda9d71a5";
const HANGING: &str = "079dc2b0d974d9f6e8f5030dc7bfbf590cc5cce78919f569e3ad56108e02d535";
const BYTES: usize = 1_444_876;
const FRAME_VERTICES: usize = 16_321;
// Zero-based chassis vertices in the revised exporter. The unbroken upper
// run, the two sprockets and every other part must remain byte-identical.
const STRIPS: [(usize, usize, [u8; 4]); 4] = [
    (9142, 9202, [219, 177, 107, 255]),
    (10087, 10763, [219, 177, 107, 255]),
    (11434, 11474, [161, 122, 70, 255]),
    (11989, 12464, [161, 122, 70, 255]),
];

struct Chain {
    live: Arc<Asset>,
    frame: Box<[Vertex]>,
}
static CHAIN: OnceLock<Chain> = OnceLock::new();

fn eligible(bike: Bike, hash: &str, mode: Mode) -> bool {
    bike == Bike::Ember && mode == Mode::Manual && hash.eq_ignore_ascii_case(REVISED)
}

// Check the actual byte ranges before borrowing any mesh data. Hashes bind
// the pair to this study, even if a different model has the same colours.
fn same_bike(base: &[u8], pose: &[u8]) -> bool {
    if base.len() != BYTES || pose.len() != BYTES || base[..172] != pose[..172]
        || base[172..176] != 2u32.to_le_bytes() || pose[172..176] != 0u32.to_le_bytes()
    {
        return false;
    }
    let mut cursor = 176;
    for (first, end, color) in STRIPS {
        let start = 256 + first * 28;
        if base[cursor..start] != pose[cursor..start] { return false; }
        cursor = 256 + end * 28;
        for (a, b) in base[start..cursor].chunks_exact(28).zip(pose[start..cursor].chunks_exact(28)) {
            // Fixed lateral plane and material. The export updates only
            // vertical/longitudinal position and the rotated surface normal.
            if a[..4] != b[..4] || a[24..] != color || b[24..] != color { return false; }
        }
    }
    base[cursor..] == pose[cursor..]
}

fn refit(live: &Asset, parked: &Asset) -> Option<Box<[Vertex]>> {
    if live.mode != Mode::Manual || parked.mode != Mode::Parked
        || live.parts[0].vertices.len() != FRAME_VERTICES
        || parked.parts[0].vertices.len() != FRAME_VERTICES
    {
        return None;
    }
    // Start with the live model's calibrated positions and baked shading.
    // Discard the entire parked asset after copying just the moving links.
    let mut frame = live.parts[0].vertices.clone();
    for (first, end, _) in STRIPS {
        for (dst, src) in frame[first..end].iter_mut().zip(&parked.parts[0].vertices[first..end]) {
            dst.position = src.position;
            dst.normal = src.normal;
        }
    }
    Some(frame.into_boxed_slice())
}

fn load(dir: &Path, raw: &[u8], live: &Asset) -> Result<Box<[Vertex]>, &'static str> {
    let (data, digest) = pack::checked(dir, FILE)?;
    if !digest.eq_ignore_ascii_case(HANGING) || !same_bike(raw, &data) {
        return Err("Chain pose does not match revised Ember");
    }
    let parked = pack::parse(&data, Bike::Ember).ok_or("Invalid chain pose")?;
    refit(live, &parked).ok_or("Invalid chain rig")
}

// Called only by the local pack loader, never by bundled bikes or a draw.
pub(super) fn preload(dir: &Path, bike: Bike, digest: &str, raw: &[u8], live: &Arc<Asset>) {
    if !eligible(bike, digest, live.mode) || !dir.join(FILE).is_file() { return; }
    match load(dir, raw, live) {
        Ok(frame) => {
            if CHAIN.set(Chain { live: live.clone(), frame }).is_ok() {
                tracing::info!("E-Moto Ember chain pose ready");
            }
        }
        Err(reason) => tracing::warn!(reason, "Ignoring optional Ember chain pose"),
    }
}

pub(super) fn available(source: &Arc<Asset>) -> bool {
    CHAIN.get().is_some_and(|pair| Arc::ptr_eq(&pair.live, source))
}

// The loose strands sit on opposite sides of a 27 cm gap. The normal
// clevis classifier would shear a few countershaft links under suspension.
// Keep the whole short tail with the axle and the long one with the pinion.
pub(super) fn travel(index: usize, forward: f32) -> Option<f32> {
    STRIPS.iter().any(|&(first, end, _)| (first..end).contains(&index))
        .then_some(if forward < -0.40 { 1. } else { 0. })
}

// A delayed camera/depth guide may still be drawable. Keep its own transforms
// while using the most recent chain state for this generation, including photos.
#[derive(Default)]
pub(super) struct Selection {
    generation: u32,
    sequence: u64,
    broken: bool,
}

impl Selection {
    fn select<'a>(&mut self, frame: &Frame, pair: &'a Chain) -> Option<&'a [Vertex]> {
        if frame.bike != Some(Bike::Ember) || frame.generation == 0
            || !Arc::ptr_eq(&frame.asset, &pair.live) { return None; }
        if frame.generation != self.generation || frame.sequence > self.sequence {
            self.generation = frame.generation;
            self.sequence = frame.sequence;
            self.broken = frame.chain_broken;
        } else if frame.sequence == self.sequence {
            self.broken |= frame.chain_broken;
        }
        self.broken.then_some(pair.frame.as_ref())
    }

    pub(super) fn vertices(&mut self, frame: &Frame) -> Option<&'static [Vertex]> {
        self.select(frame, CHAIN.get()?)
    }
}

#[cfg(test)]
#[path = "chain_tests.rs"]
mod tests;
