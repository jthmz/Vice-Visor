//! One short identification card per confirmed mount of a replacement.
//! Never infer a ride from the underlying stock bike's model or speed.
use super::{Place, mark_shown, take_away};
use crate::emoto::Bike;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const SHOW: Duration = Duration::from_secs(6);
const QUEUE: Duration = Duration::from_secs(8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Plate {
    pub(super) bike: Bike,
    pub(super) front: u8,
    pub(super) rear: u8,
}

impl Plate {
    // The native HUD still names the underlying vehicle on entry.
    pub(super) fn chassis(self) -> &'static str {
        match self.bike {
            Bike::Light | Bike::Volta => "SANCHEZ CHASSIS",
            Bike::Ultra => "MANCHEZ CHASSIS",
        }
    }

    // Reuse a cached upload on a later ride with the same fit. These are
    // the only inputs to the artwork. Zero is reserved for an empty cache.
    pub(super) fn key(self) -> u64 {
        (self.bike as u64) << 16 | u64::from(self.front) << 8 | u64::from(self.rear)
    }
}

struct Notice {
    plate: Plate,
    created: Instant,
    started: Option<Instant>,
}

impl Notice {
    fn expired(&self, now: Instant) -> bool {
        let (from, duration) = self.started.map_or((self.created, QUEUE), |at| (at, SHOW));
        now.saturating_duration_since(from) >= duration
    }
}

// One renderer-independent clock for regular and generated presents.
// No timers, worker threads or per-frame formatting.
static NOTICE: Mutex<Option<Notice>> = Mutex::new(None);

pub(crate) fn clear() {
    let mut notice = NOTICE.lock().unwrap_or_else(|e| e.into_inner());
    if notice.take().is_some() {
        take_away(Place::Ride);
    }
}

pub(crate) fn announce(bike: Bike, front: u8, rear: u8, now: Instant) {
    let mut notice = NOTICE.lock().unwrap_or_else(|e| e.into_inner());
    *notice = Some(Notice {
        plate: Plate { bike, front, rear },
        created: now,
        started: None,
    });
    mark_shown(Place::Ride);
}

fn poll(slot: &mut Option<Notice>, now: Instant, blocked: bool) -> Option<Plate> {
    let notice = slot.as_mut()?;
    if notice.expired(now) {
        *slot = None;
        return None;
    }
    if blocked {
        return None;
    }
    notice.started.get_or_insert(now);
    Some(notice.plate)
}

pub(super) fn current(blocked: bool) -> Option<Plate> {
    // Never wait on the producer in the graphics path. A skipped present
    // simply retries next time. The event lock is released before drawing.
    let mut slot = NOTICE.try_lock().ok()?;
    let plate = poll(&mut slot, Instant::now(), blocked);
    if slot.is_none() {
        take_away(Place::Ride);
    }
    plate
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mount(now: Instant, bike: Bike) -> Option<Notice> {
        Some(Notice {
            plate: Plate { bike, front: 19, rear: 16 },
            created: now,
            started: None,
        })
    }

    #[test]
    fn ride_cards_explain_the_stock_hud_name_without_losing_the_model() {
        let light = Plate { bike: Bike::Light, front: 19, rear: 16 };
        let ultra = Plate { bike: Bike::Ultra, ..light };
        let volta = Plate { bike: Bike::Volta, ..light };
        assert_eq!(light.chassis(), "SANCHEZ CHASSIS");
        assert_eq!(ultra.chassis(), "MANCHEZ CHASSIS");
        assert_eq!(volta.chassis(), light.chassis());
        assert_ne!(light.key(), volta.key());
    }

    #[test]
    fn yields_to_other_huds_and_never_replays_a_stale_mount() {
        let now = Instant::now();
        let mut slot = mount(now, Bike::Light);
        let start = now + Duration::from_secs(1);
        assert_eq!(poll(&mut slot, now, true), None);
        let first = poll(&mut slot, start, false).unwrap();
        assert_eq!(first.bike, Bike::Light);
        assert_eq!(poll(&mut slot, start + SHOW / 2, true), None);
        assert_eq!(poll(&mut slot, start + SHOW / 2, false), Some(first));
        assert_eq!(poll(&mut slot, start + SHOW, false), None);
        assert!(slot.is_none());
        slot = mount(now, Bike::Ultra);
        assert_eq!(poll(&mut slot, now + QUEUE, false), None);
        assert!(slot.is_none());
    }

    #[test]
    fn a_switch_replaces_the_badge_and_rim_changes_invalidate_the_artwork() {
        let now = Instant::now();
        let mut slot = mount(now, Bike::Light);
        let light = poll(&mut slot, now, false).unwrap();
        slot = mount(now + SHOW / 2, Bike::Ultra);
        let ultra = poll(&mut slot, now + SHOW, false).unwrap();
        assert_eq!(ultra.bike, Bike::Ultra);
        assert_ne!(ultra.key(), light.key());
        assert_ne!(ultra.key(), Plate { front: 21, ..ultra }.key());
        assert_ne!(ultra.key(), Plate { rear: 17, ..ultra }.key());
    }
}
