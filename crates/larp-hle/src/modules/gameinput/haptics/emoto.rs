//! Whine only. Fade the lab's final native PCM outputs for one approved
//! Surron ride. The independent synth and controller mix never pass here.
//! No endpoint or session volume changes and no persistent mixer state.

use super::{FRAME, GROUP_BUFFERS, GROUP_CHANNELS, GROUP_OUTPUT};
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(windows)]
mod correlation;
#[cfg(windows)]
mod meters;
#[cfg(windows)]
mod trial;
#[cfg(windows)]
mod street;
#[cfg(windows)]
pub(super) use meters::start_test_meters;

const MAX_CHANNELS: usize = (GROUP_OUTPUT - GROUP_BUFFERS) / size_of::<usize>();
const LIMIT: usize = 1024;
static QUIET: [AtomicBool; LIMIT] = [const { AtomicBool::new(false) }; LIMIT];
static CHANGING: AtomicBool = AtomicBool::new(false);

fn index(group: usize, table: usize, count: usize) -> Option<usize> {
    if table == 0 { return None; }
    let offset = group.checked_sub(table)?;
    let i = offset / super::GROUP_SIZE;
    (offset % super::GROUP_SIZE == 0 && i < count && i < LIMIT).then_some(i)
}

fn fade(frame: &mut [f32; FRAME], was_quiet: bool, quiet: bool) {
    if was_quiet == quiet {
        if quiet { frame.fill(0.); }
        return;
    }
    // One mixer block (5.33 ms). No phase discontinuity on either edge.
    for (i, sample) in frame.iter_mut().enumerate() {
        let t = i as f32 / (FRAME - 1) as f32;
        *sample *= if quiet { 1. - t } else { t };
    }
}

/// # Safety
/// Called only from the existing, build-checked group output step. The
/// manager owns this live group's channel buffers for this mix block.
#[cfg(windows)]
pub(super) unsafe fn output(base: usize, group: usize) {
    use larp_gpu::emoto;
    use std::ptr::read_volatile;

    let solo = emoto::solo_active();
    let trial = trial::requested();
    let quiet = solo && !trial;
    let street = emoto::street_ride();
    let measure = meters::enabled();
    if street.is_none() && !measure && !quiet && emoto::solo_available() && !CHANGING.load(Ordering::Relaxed) { return; }
    if base == 0 || group == 0 { return; }
    // SAFETY: same verified group layout as the pad mix. Street and the
    // optional one-shot comparison are separate, mutually exclusive modes.
    unsafe {
        let output = read_volatile((group + GROUP_OUTPUT) as *const usize) != 0;
        if !output && !measure && street.is_none() { return; }
        let manager = read_volatile((base + super::MANAGER) as *const usize);
        if manager == 0 { return; }
        let count = read_volatile((manager + super::GROUP_COUNT) as *const u32) as usize;
        let table = read_volatile((manager + super::GROUPS) as *const usize);
        let Some(i) = index(group, table, count) else { return };
        if i == read_volatile((base + super::PAD_HAPTICS_ID) as *const u16) as usize { return; }
        let channels = read_volatile((group + GROUP_CHANNELS) as *const u32) as usize;
        if !(1..=MAX_CHANNELS).contains(&channels) { return; }
        if measure {
            let sends = read_volatile((group + super::GROUP_SENDS) as *const u32);
            let buffers = (group + GROUP_BUFFERS) as *const *const [f32; FRAME];
            // Use the same live channel buffers as the haptic level meter.
            // Observe before any optional A/B attenuation.
            let mut probe = if trial && solo {
                correlation::Block::begin(i, channels, sends, output)
            } else { None };
            let mut peak = 0.0f32;
            // The new observer sees every channel of a 16-channel output.
            // Keep the original 8-channel meter and trial inputs unchanged.
            let limit = if probe.is_some() { channels } else { channels.min(8) };
            for c in 0..limit {
                let channel = *buffers.add(c);
                if channel.is_null() || !channel.is_aligned() { continue; }
                if c < 8 {
                    peak = peak.max(meters::channel(i, channels, sends, output, c, &*channel));
                }
                if let Some(block) = &mut probe { block.add(c, &*channel); }
            }
            if let Some(block) = probe { block.publish(); }
            meters::record(i, peak, channels, sends, output);
            if trial {
                trial::compare(i, channels, sends, output, peak, solo, buffers);
            }
        }
        if !output {
            if let Some(ride) = street {
                let sends = read_volatile((group + super::GROUP_SENDS) as *const u32);
                let buffers = (group + GROUP_BUFFERS) as *const *const [f32; FRAME];
                street::visit(ride, i, channels, sends, buffers);
            }
            return;
        }
        if !emoto::solo_available() { emoto::register_solo_output(); }
        // A failed, unarmed or completed experiment must leave all
        // final outputs alone. Never fall back to silencing the game.
        if trial { return; }
        let was = QUIET[i].load(Ordering::Relaxed);
        if !quiet && !was { return; }
        let buffers = (group + GROUP_BUFFERS) as *const *mut [f32; FRAME];
        // Only the freshly mixed PCM frame is modified, never a pointer,
        // mixer level or the stored sound. Inactive channels can be null.
        for c in 0..channels {
            let channel = *buffers.add(c);
            if channel.is_null() || !channel.is_aligned() { continue; }
            if (0..c).any(|j| *buffers.add(j) == channel) { continue; }
            fade(&mut *channel, was, quiet);
        }
        if was != quiet {
            QUIET[i].store(quiet, Ordering::Relaxed);
            CHANGING.store(quiet || QUIET.iter().any(|v| v.load(Ordering::Relaxed)), Ordering::Relaxed);
        }
        if quiet { emoto::record_solo_block(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_live_groups_in_the_mixer_table_are_eligible() {
        let table = 1024;
        assert_eq!(index(table + super::super::GROUP_SIZE, table, 2), Some(1));
        assert_eq!(index(table, table, 0), None);
        assert_eq!(index(table + 1, table, 2), None);
        assert_eq!(index(table - 1, table, 2), None);
        assert_eq!(index(table + super::super::GROUP_SIZE, table, 1), None);
        assert_eq!(index(table + LIMIT * super::super::GROUP_SIZE, table, LIMIT + 1), None);
    }

    #[test]
    fn idle_and_rev_blocks_are_zero_until_the_release_ramp() {
        for sample in [-0.85, 0.47] {
            let fresh = [sample; FRAME];
            let mut block = fresh;
            fade(&mut block, false, true);
            assert_eq!(block[0], sample);
            assert_eq!(block[FRAME-1], 0.);
            for _ in 0..20 {
                block = fresh;
                fade(&mut block, true, true);
                assert_eq!(block, [0.; FRAME]);
            }
            block = fresh;
            fade(&mut block, true, false);
            assert_eq!(block[0], 0.);
            assert_eq!(block[FRAME-1], sample);
            block = fresh;
            fade(&mut block, false, false);
            assert_eq!(block, fresh);
        }
    }
}
