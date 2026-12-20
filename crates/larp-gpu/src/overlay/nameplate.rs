//! Only inspect the vehicle name slot during a confirmed E-Moto mount.
//! The game controls the appearance and duration of its own card. The
//! deadline limits GPU work, including after a skipped or hidden HUD.
use super::{Place, mark_shown, take_away};
use crate::emoto::{self, Bike};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const WINDOW: Duration = Duration::from_secs(9);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Plate {
    pub(super) bike: Bike,
}

#[derive(Clone, Copy)]
pub(super) struct Notice {
    pub(super) plate: Plate,
    generation: u32,
    created: Instant,
    suspended: bool,
}

impl Notice {
    pub(super) fn still_mounted(self) -> bool {
        let now = Instant::now();
        !self.expired(now) && emoto::mounted_ride(self.plate.bike, self.generation, now)
    }

    fn expired(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.created) >= WINDOW
    }

    fn resume(&mut self, bike: Bike, generation: u32, now: Instant) -> bool {
        if !self.suspended || self.plate.bike != bike || self.generation != generation || self.expired(now) {
            return false;
        }
        self.suspended = false;
        true
    }
}

static NOTICE: Mutex<Option<Notice>> = Mutex::new(None);

pub(crate) fn clear() {
    let mut slot = NOTICE.lock().unwrap_or_else(|e| e.into_inner());
    if slot.take().is_some() {
        take_away(Place::Ride);
    }
}

pub(crate) fn suspend() {
    let mut slot = NOTICE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(n) = slot.as_mut() && !n.suspended {
        n.suspended = true;
        take_away(Place::Ride);
    }
}

pub(crate) fn resume(bike: Bike, generation: u32, now: Instant) {
    let mut slot = NOTICE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(n) = slot.as_mut() && n.resume(bike, generation, now) {
        mark_shown(Place::Ride);
    }
}

pub(crate) fn announce(bike: Bike, generation: u32, now: Instant) {
    let mut slot = NOTICE.lock().unwrap_or_else(|e| e.into_inner());
    *slot = Some(Notice { plate: Plate { bike }, generation, created: now, suspended: false });
    if *emoto::RIDE_PROBE {
        tracing::info!(?bike, generation, "E-Moto vehicle name slot armed");
    }
    mark_shown(Place::Ride);
}

fn poll(slot: &mut Option<Notice>, now: Instant, blocked: bool) -> Option<Notice> {
    let n = (*slot)?;
    if n.expired(now) {
        *slot = None;
        return None;
    }
    (!blocked && !n.suspended).then_some(n)
}

pub(super) fn current(blocked: bool) -> Option<Notice> {
    let now = Instant::now();
    let notice = {
        let mut slot = NOTICE.try_lock().ok()?;
        let next = poll(&mut slot, now, blocked);
        if slot.is_none() {
            take_away(Place::Ride);
        }
        next?
    };
    // The script thread publishes in LIVE -> NOTICE order. Drop NOTICE
    // before touching LIVE, and never label by shared donor model alone.
    notice.still_mounted().then_some(notice)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mount(now: Instant, bike: Bike) -> Notice {
        Notice { plate: Plate { bike }, generation: 4, created: now, suspended: false }
    }

    #[test]
    fn a_camera_gap_never_restarts_the_clock_or_relabels_a_different_spawn() {
        let now = Instant::now();
        let mut n = mount(now, Bike::Light);
        n.suspended = true;
        let half = now + WINDOW / 2;
        assert!(poll(&mut Some(n), half, false).is_none());
        assert!(!n.resume(Bike::Volta, 4, half));
        assert!(!n.resume(Bike::Light, 5, half));
        assert!(n.resume(Bike::Light, 4, half));
        assert!(!n.resume(Bike::Light, 4, half));
        n.suspended = true;
        assert!(!n.resume(Bike::Light, 4, now + WINDOW));
    }

    #[test]
    fn a_blocked_card_expires_even_if_never_drawn() {
        let now = Instant::now();
        let mut slot = Some(mount(now, Bike::Ultra));
        assert!(poll(&mut slot, now, true).is_none());
        assert!(poll(&mut slot, now + WINDOW, true).is_none());
        assert!(slot.is_none());
        assert!(poll(&mut slot, now + WINDOW, false).is_none());
    }

    #[test]
    fn identity_never_comes_from_the_shared_chassis() {
        let now = Instant::now();
        for (bike, name) in [
            (Bike::Light, "Light Bee X"), (Bike::Ultra, "Ultra Bee"),
            (Bike::Volta, "Volta 72"), (Bike::Ember, "Ember MX"),
            (Bike::Arctic, "XE Pro R"),
        ] {
            let mut slot = Some(mount(now, bike));
            assert!(poll(&mut slot, now, true).is_none());
            let p = poll(&mut slot, now + WINDOW / 2, false).unwrap().plate;
            assert_eq!(p.bike.label(), name);
            assert!(poll(&mut slot, now + WINDOW, false).is_none());
        }
    }
}
