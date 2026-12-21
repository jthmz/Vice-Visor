//! A vehicle name needs a confirmed mount. While F10 checks a successful
//! seat request, only a separate neutral progress message is eligible.
//! The game controls the appearance and duration of its own card. The
//! deadline limits GPU work, including after a skipped or hidden HUD.
use super::{Place, mark_shown, take_away};
use crate::emoto::{self, Bike};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const WINDOW: Duration = Duration::from_secs(9);
// The shelf waits up to 350 ms for a seated draw and closes on the next
// menu tick. Allow one delayed present, still only while F10 owns the check.
const CHECK_WINDOW: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Check {
    pub(super) bike: Bike,
    generation: u32,
    since: Instant,
}

static CHECK: Mutex<Option<Check>> = Mutex::new(None);

pub(super) fn set_check(check: Option<(Bike, u32, Instant)>) {
    *CHECK.lock().unwrap_or_else(|e| e.into_inner()) =
        check.map(|(bike, generation, since)| Check { bike, generation, since });
}

impl Check {
    fn fresh(self, now: Instant) -> bool {
        self.generation != 0 && now.checked_duration_since(self.since)
            .is_some_and(|age| age < CHECK_WINDOW)
    }
}

pub(super) fn checking() -> Option<Check> {
    if !super::menu_shown() { return None; }
    let check = (*CHECK.try_lock().ok()?)?;
    check.fresh(Instant::now()).then_some(check)
}

#[derive(Clone, Copy)]
pub(super) enum Header {
    Mounted(Notice),
    Checking(Check),
}

impl Header {
    pub(super) fn valid(self) -> bool {
        match self {
            Self::Mounted(notice) => notice.still_mounted(),
            Self::Checking(check) => checking() == Some(check)
                && emoto::checking_view(check.bike, check.generation, Instant::now()),
        }
    }

    // The first pipeline or upload can take long enough for the script
    // thread to confirm this seat. A failed guard has recorded no commands.
    // Only that transition may try once more, with the real plate and guard.
    pub(super) fn with_handoff<T>(
        self,
        mounted: impl FnOnce() -> Option<Notice>,
        mut guard: impl FnMut(Self) -> Option<T>,
    ) -> Option<T> {
        if let Some(ready) = guard(self) {
            return Some(ready);
        }
        let Self::Checking(check) = self else { return None };
        let next = mounted()?;
        if check.generation == 0 || next.generation != check.generation || next.plate.bike != check.bike {
            return None;
        }
        guard(Self::Mounted(next))
    }
}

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
    // Only a current mounted draw may use the low-contrast fade-in test.
    // The short presentation bridge keeps the original bright-card guard.
    pub(super) fn confirmed_ride(self) -> bool {
        let now = Instant::now();
        !self.suspended && !self.expired(now)
            && emoto::mounted_ride(self.plate.bike, self.generation, now)
    }

    pub(super) fn still_mounted(self) -> bool {
        let now = Instant::now();
        !self.expired(now) && emoto::mounted_header(self.plate.bike, self.generation, now)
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

    #[test]
    fn a_seat_check_expires_even_if_f10_never_refreshes() {
        let since = Instant::now();
        let check = Check { bike: Bike::Ultra, generation: 3, since };
        assert!(check.fresh(since));
        // Light Bee reached its first mounted readback 367 ms after the seat reply.
        assert!(check.fresh(since + Duration::from_millis(367)));
        assert!(check.fresh(since + Duration::from_millis(499)));
        assert!(!check.fresh(since + Duration::from_millis(500)));
        assert!(!Check { generation: 0, ..check }.fresh(since));
        assert!(!Check { since: since + Duration::from_millis(1), ..check }.fresh(since));
    }

    fn mount(now: Instant, bike: Bike) -> Notice {
        Notice { plate: Plate { bike }, generation: 4, created: now, suspended: false }
    }

    #[test]
    fn confirmation_during_first_upload_reselects_the_exact_vehicle_header() {
        for bike in [Bike::Light, Bike::Ultra] {
            let since = Instant::now();
            let check = Check { bike, generation: 4, since };
            let published = std::cell::Cell::new(None);
            let mut attempts = 0;
            let plate = Header::Checking(check).with_handoff(
                || published.get(),
                |header| {
                    attempts += 1;
                    match header {
                        Header::Checking(pending) => {
                            assert_eq!(pending, check);
                            // The first upload is ready, but the game thread
                            // has just made its pending predicate obsolete.
                            published.set(Some(mount(since + Duration::from_millis(109), bike)));
                            None
                        }
                        Header::Mounted(n) => Some(n.plate),
                    }
                },
            );
            assert_eq!(plate, Some(Plate { bike }));
            assert_eq!(attempts, 2);
        }
    }

    #[test]
    fn header_handoff_never_crosses_spawns_or_retries_a_mounted_guard() {
        let since = Instant::now();
        let check = Header::Checking(Check { bike: Bike::Light, generation: 4, since });
        let mounted = mount(since, Bike::Light);
        for other in [
            None,
            Some(mount(since, Bike::Ultra)),
            Some(Notice { generation: 5, ..mounted }),
        ] {
            let result = check.with_handoff(|| other, |header| {
                assert!(matches!(header, Header::Checking(_)));
                None::<()>
            });
            assert!(result.is_none());
        }
        let mut attempts = 0;
        assert!(check.with_handoff(|| Some(mounted), |_| {
            attempts += 1;
            None::<()>
        }).is_none());
        assert_eq!(attempts, 2);
        assert!(check.with_handoff(|| panic!("already guarded"), |_| Some(())).is_some());
        assert!(Header::Mounted(mounted)
            .with_handoff(|| panic!("already mounted"), |_| None::<()>)
            .is_none());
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
