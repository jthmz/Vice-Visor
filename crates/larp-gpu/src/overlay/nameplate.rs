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
            Bike::Ultra | Bike::Ember => "MANCHEZ CHASSIS",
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
    suspended: bool,
    reported_block: bool,
}

impl Notice {
    fn new(plate: Plate, created: Instant) -> Self {
        Self { plate, created, started: None, suspended: false, reported_block: false }
    }

    fn trace(&self, event: &'static str) {
        if *crate::emoto::RIDE_PROBE {
            tracing::info!(bike=?self.plate.bike, event, "E-Moto ride card");
        }
    }

    fn resume(&mut self, bike: Bike, now: Instant) -> bool {
        if !self.suspended || self.plate.bike != bike || self.expired(now) {
            return false;
        }
        self.suspended = false;
        true
    }

    // A queued card is not visible until the copy is actually recorded.
    // Ignore an old in-flight copy after a dismount or a switch.
    fn start(&mut self, created: Instant, now: Instant) -> bool {
        if self.created != created || self.started.is_some() || self.suspended || self.expired(now) {
            return false;
        }
        self.started = Some(now);
        true
    }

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
    if let Some(old) = notice.take() {
        old.trace("cleared");
        take_away(Place::Ride);
    }
}

// A brief camera/focus interruption is not a dismount. Keep the original
// deadline, with no badge on screen until a new mounted GPU confirmation.
pub(crate) fn suspend() {
    let mut slot = NOTICE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(n) = slot.as_mut() && !n.suspended {
        n.suspended = true;
        n.trace("suspended");
        take_away(Place::Ride);
    }
}

pub(crate) fn resume(bike: Bike, now: Instant) {
    let mut slot = NOTICE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(n) = slot.as_mut() && n.resume(bike, now) {
        n.trace("resumed");
        mark_shown(Place::Ride);
    }
}

pub(crate) fn announce(bike: Bike, front: u8, rear: u8, now: Instant) {
    let mut notice = NOTICE.lock().unwrap_or_else(|e| e.into_inner());
    let next = Notice::new(Plate { bike, front, rear }, now);
    next.trace("queued");
    *notice = Some(next);
    mark_shown(Place::Ride);
}

fn poll(slot: &mut Option<Notice>, now: Instant, blocked: bool) -> Option<Plate> {
    let notice = slot.as_mut()?;
    if notice.expired(now) {
        notice.trace(if notice.started.is_some() { "finished" } else { "expired before copy" });
        *slot = None;
        return None;
    }
    if blocked || notice.suspended {
        if blocked && !notice.reported_block {
            notice.trace("waiting for HUD space");
            notice.reported_block = true;
        }
        return None;
    }
    Some(notice.plate)
}

pub(super) fn current(blocked: bool) -> Option<(Plate, Option<Instant>)> {
    // Never wait on the producer in the graphics path. A skipped present
    // simply retries next time. The event lock is released before drawing.
    let mut slot = NOTICE.try_lock().ok()?;
    let plate = poll(&mut slot, Instant::now(), blocked);
    if slot.is_none() {
        take_away(Place::Ride);
    }
    let n = slot.as_ref()?;
    Some((plate?, n.started.is_none().then_some(n.created)))
}

pub(super) fn recorded(created: Instant, width: u32, height: u32) {
    let Ok(mut slot) = NOTICE.try_lock() else { return };
    if let Some(n) = slot.as_mut() && n.start(created, Instant::now()) && *crate::emoto::RIDE_PROBE {
        tracing::info!(bike=?n.plate.bike, width, height, "E-Moto ride card copy recorded");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mount(now: Instant, bike: Bike) -> Option<Notice> {
        Some(Notice::new(Plate { bike, front: 19, rear: 16 }, now))
    }

    #[test]
    fn a_camera_gap_only_resumes_the_remainder_of_a_confirmed_ride() {
        let now = Instant::now();
        let mut slot = mount(now, Bike::Light);
        let plate = poll(&mut slot, now, false).unwrap();
        assert!(slot.as_mut().unwrap().start(now, now));
        slot.as_mut().unwrap().suspended = true;
        let half = now + SHOW / 2;
        assert_eq!(poll(&mut slot, half, false), None);
        assert!(!slot.as_mut().unwrap().resume(Bike::Ultra, half));
        assert!(slot.as_mut().unwrap().resume(Bike::Light, half));
        assert_eq!(poll(&mut slot, half, false), Some(plate));
        assert!(!slot.as_mut().unwrap().start(now, half));
        slot.as_mut().unwrap().suspended = true;
        assert!(!slot.as_mut().unwrap().resume(Bike::Light, now + SHOW));
        assert_eq!(poll(&mut slot, now + SHOW, false), None);
    }

    #[test]
    fn delayed_uploads_do_not_spend_viewing_time_or_start_a_different_mount() {
        let now = Instant::now();
        let copy = now + SHOW;
        let mut slot = mount(now, Bike::Volta);
        assert!(poll(&mut slot, now, false).is_some());
        assert!(poll(&mut slot, copy, false).is_some());
        assert!(slot.as_mut().unwrap().start(now, copy));
        assert!(poll(&mut slot, copy + SHOW / 2, false).is_some());
        assert!(poll(&mut slot, copy + SHOW, false).is_none());
        let mut other = mount(copy, Bike::Ultra).unwrap();
        assert!(!other.start(now, copy));
        other.suspended = true;
        assert!(!other.start(copy, copy));
        assert!(!other.resume(Bike::Ultra, copy + QUEUE));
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
        let ember = Plate { bike: Bike::Ember, ..light };
        assert_eq!(ember.bike.label(), "Ember MX");
        assert_eq!(ember.chassis(), ultra.chassis());
        assert_ne!(ember.key(), ultra.key());
        assert_ne!(ember.key(), volta.key());
    }

    #[test]
    fn yields_to_other_huds_and_never_replays_a_stale_mount() {
        let now = Instant::now();
        let mut slot = mount(now, Bike::Light);
        let start = now + Duration::from_secs(1);
        assert_eq!(poll(&mut slot, now, true), None);
        let first = poll(&mut slot, start, false).unwrap();
        assert_eq!(first.bike, Bike::Light);
        assert!(slot.as_mut().unwrap().start(now, start));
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
