//! The plugin calls poll on its script thread. The F10 input thread never
//! calls game functions, waits for a spawn or holds a lock across game work.
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

/// ABI version 1. Returned by value, no pointers or allocation across modules.
#[derive(Default, Clone, Copy, Debug)]
#[repr(C)]
pub struct Request {
    pub id: u32,
    pub op: u32,
    pub value: u64,
    pub flags: u32,
    pub reserved: u32,
}

const FRESH: Duration = Duration::from_secs(2);
const LIMIT: Duration = Duration::from_secs(20);

/// The desktop's separate Studio session reserves F5 for the installed editor.
/// Never redirect a normal game session on the basis of a hotkey alone.
pub(crate) fn studio_mode() -> bool {
    static STUDIO: LazyLock<bool> = LazyLock::new(|| {
        std::env::var("VICE_VISOR_STUDIO").as_deref() == Ok("1")
            && std::env::current_exe().ok().and_then(|exe| exe.parent().map(|d| {
                ["vise_core.dll", "plugins/modmee.asi", "plugins/modmee_core/modmee_core.dll"]
                    .iter().all(|name| d.join(name).is_file())
            })).unwrap_or(false)
    });
    *STUDIO
}

// Coordinates, travel mode, and the same sample's optional indoor signal.
type LifeSite = ([f32; 3], u32, Option<bool>);

struct Pending {
    request: Request,
    label: &'static str,
    since: Instant,
    sent: bool,
    // At most two more steps. Advance only on a matched successful reply.
    then: std::collections::VecDeque<Request>,
    sample: Option<(u64, u32)>,
}

#[derive(Default)]
struct Link {
    last: Option<Instant>,
    state: u32,
    next: u32,
    work: Option<Pending>,
    message: String,
    recent: Option<(u64, u32)>,
    captured: Option<(u64, u32)>,
    protection: Option<(Instant, bool)>,
    scene: Option<(Instant, u32, u32, u32)>,
    life: Option<(Instant, LifeSite)>,
}

impl Link {
    fn publish_life(&mut self, at: [f32; 3], mode: u32, site: u32, now: Instant) {
        // Only an on-foot V2 sample can establish an entrance or room.
        // A V1, unsupported, or loading sample must erase any prior signal.
        let inside = match (mode, site) {
            (1, 1) => Some(false),
            (1, 2) => Some(true),
            _ => None,
        };
        // Reject bad native reads before any distance calculations or saves.
        // An invalid report immediately retires the previous good location.
        self.life = (self.unavailable(now).is_none()
            && matches!(mode, 1..=3)
            && at.iter().all(|v| v.is_finite() && v.abs() <= 100_000.0))
        .then_some((now, (at, mode, inside)));
    }

    fn life_site(&self, now: Instant) -> Option<LifeSite> {
        let (sent, sample) = self.life?;
        (self.unavailable(now).is_none() && now.saturating_duration_since(sent) <= FRESH)
            .then_some(sample)
    }

    fn scene(&self, now: Instant) -> Option<(u32, u32, u32)> {
        let (sent, bays, live, pending) = self.scene?;
        (self.unavailable(now).is_none() && now.saturating_duration_since(sent) <= FRESH)
            .then_some((bays, live, pending))
    }

    fn god_mode(&self, now: Instant) -> Option<bool> {
        let (sent, enabled) = self.protection?;
        (self.unavailable(now).is_none() && now.saturating_duration_since(sent) <= FRESH)
            .then_some(enabled)
    }

    fn expire(&mut self, now: Instant) {
        if let Some(p) = &self.work {
            let age = now.saturating_duration_since(p.since);
            if age > if p.sent { LIMIT } else { FRESH } {
                self.message = if p.sent {
                    "No reply. Check the scene before trying again."
                } else {
                    "Request expired before delivery."
                }
                .into();
                self.work = None;
            }
        }
    }

    fn unavailable(&self, now: Instant) -> Option<&'static str> {
        if self
            .last
            .is_none_or(|t| now.saturating_duration_since(t) > FRESH)
        {
            return Some("Offline. Check ViceHook.dll and ViceVisor.asi in mods.");
        }
        match self.state {
            1 => None,
            2 => Some("Needs ViceHook 0.9.0 and story build 1.0.2.1."),
            _ => Some("Waiting for a playable character in story mode."),
        }
    }

    fn submit(
        &mut self,
        r: Request,
        then: Option<Request>,
        label: &'static str,
        now: Instant,
    ) -> Result<(), &'static str> {
        self.expire(now);
        if self.work.is_some() {
            return Err("Wait for the current action to finish.");
        }
        if let Some(reason) = self.unavailable(now) {
            return Err(reason);
        }
        if matches!(r.op, 41 | 42 | 50..=52) && self.scene(now).is_none() {
            return Err("Waiting for the matching story plugin to report the scene.");
        }
        self.next = self.next.wrapping_add(1).max(1);
        self.work = Some(Pending {
            request: Request { id: self.next, ..r },
            label,
            since: now,
            sent: false,
            then: then.into_iter().collect(),
            sample: None,
        });
        self.message.clear();
        Ok(())
    }

    fn exchange(&mut self, state: u32, done: u32, result: i32, now: Instant) -> Request {
        self.expire(now);
        self.state = state;
        self.last = Some(now);
        if state != 1 {
            self.scene = None;
            self.life = None;
        }
        if let Some(p) = self.work.as_mut()
            && p.sent
            && done == p.request.id
        {
            if result == 1 && let Some(next) = p.then.pop_front() {
                // Each step gets its own ID and a fresh delivery window.
                self.next = self.next.wrapping_add(1).max(1);
                p.request = Request {
                    id: self.next,
                    ..next
                };
                p.since = now;
                p.sent = false;
            } else {
                if p.request.op == 1 && matches!(result, 1 | 8 | 9) {
                    self.recent = Some((p.request.value, p.request.reserved));
                }
                if p.request.op == 40 && result == 1 {
                    self.captured = p.sample;
                }
                self.message = match result {
                    1 if p.request.op == 40 && p.sample.is_some() => "Vehicle scan complete.".into(),
                    1 if p.request.op == 40 => "No vehicle data. Update the story plugin.".into(),
                    1 if p.request.op == 41 => "Showroom ready. Walk up to a ride to take it out.".into(),
                    1 if p.request.op == 42 => "Showroom cleared. Your saved lineup is unchanged.".into(),
                    1 if p.request.op == 50 => "Animal Storm started. Stop & clear removes this wave.".into(),
                    1 if p.request.op == 51 => "Animal Storm stopped and cleared.".into(),
                    1 if p.request.op == 52 => format!("Spawned {} nearby.", p.label),
                    9 if p.request.op == 41 => "Lineup paused. Some parts could not be fitted.".into(),
                    23 => "Bay already occupied. Clear the display or drive away.".into(),
                    24 if matches!(p.request.op, 50 | 52) => "Choose a clear spot on foot and try again.".into(),
                    24 => "Check the space and stand within 20 m of the display.".into(),
                    25 if p.request.op == 42 => "Some cars remain. Leave them empty and try Clear again.".into(),
                    25 => "Some animals remain. Try Stop & clear again.".into(),
                    26 => "Scene controls unavailable. Check the story plugin.".into(),
                    27 => "A wave is still active. Stop & clear it first.".into(),
                    28 => "Choose a small animal for tight spaces.".into(),
                    9 => "Spawned. Some parts could not be applied.".into(),
                    14 => "No armor to refill. Equip a vest first.".into(),
                    15 => "Health restored. No armor equipped.".into(),
                    1 if p.request.op == 32 => "God Mode updated for this character.".into(),
                    1 if p.request.op == 36 => "Health kit placed. Walk over the cross when hurt.".into(),
                    1 if p.request.op == 37 => "Game accepted the current ammo refill.".into(),
                    1 if p.request.op == 38 => format!("{} / All 3 items confirmed.", p.label),
                    1 if p.request.op == 39 => "All supported ammo reserves refilled.".into(),
                    2 if matches!(p.request.op, 37..=39) => "Update ViceVisor.asi to match this build.".into(),
                    7 if p.request.op == 38 => "Set interrupted. Check your inventory before retrying.".into(),
                    7 if p.request.op == 39 => "Refill interrupted. Check your ammo before retrying.".into(),
                    18 if p.request.op == 37 => "No refill. Check the selection or whether ammo is full.".into(),
                    19 if p.request.op == 38 => format!("{} / All 3 items already owned.", p.label),
                    20 if p.request.op == 38 => format!("{} / Partial set. Check your inventory.", p.label),
                    21 if p.request.op == 38 => format!("{} / No items confirmed. Check your inventory.", p.label),
                    18 if p.request.op == 39 => "No supported ammo reserves found on this character.".into(),
                    19 if p.request.op == 39 => "All supported ammo reserves are already full.".into(),
                    20 if p.request.op == 39 => "Partial refill. Check the remaining ammo in your inventory.".into(),
                    21 if p.request.op == 39 => "Could not confirm a refill. Check your inventory.".into(),
                    22 if matches!(p.request.op, 37..=39) => "Inventory action unavailable on this game build.".into(),
                    10 => "Could not read vehicle parts. Try another ride.".into(),
                    16 if matches!(p.request.op, 2 | 52) => "Animal model unavailable on this game build.".into(),
                    17 if matches!(p.request.op, 2 | 52) => "Animal model still loading. No spawn was sent.".into(),
                    11 if matches!(p.request.op, 2 | 52) => "Visibility unconfirmed. Check the area before spawning again.".into(),
                    1 if p.request.op <= 3 => format!("Spawned {}", p.label),
                    1 => format!("Sent to game / {}", p.label),
                    3 => "Get into a vehicle first.".into(),
                    4 => "Stand on foot in an open area first.".into(),
                    5 => "Invalid choice. Check the plugin version.".into(),
                    6 => "Take the driver's seat first.".into(),
                    7 => "Player unavailable. Return to free play.".into(),
                    8 => "Vehicle spawned. Enter the vehicle manually.".into(),
                    _ => format!("Game declined {}. Check ViceHook.log.", p.label),
                };
                self.work = None;
            }
        }
        if let Some(p) = self.work.as_mut()
            && !p.sent
        {
            if state != 1 {
                self.work = None;
                self.message = "Player unavailable. Request cancelled.".into();
            } else {
                p.sent = true;
                return p.request;
            }
        }
        Request::default()
    }
}

static LINK: LazyLock<Mutex<Link>> = LazyLock::new(|| Mutex::new(Link::default()));

/// Called by the matching optional Vice Visor plugin, once per script tick.
pub fn poll(state: u32, done: u32, result: i32) -> Request {
    LINK.lock()
        .unwrap_or_else(|e| e.into_inner())
        .exchange(state, done, result, Instant::now())
}

/// Called only by plugins that can report the live toggle.
pub fn publish_protection(god: u32) {
    let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    link.protection = (god <= 1).then(|| (Instant::now(), god == 1));
}

pub fn publish_scene(bays: u32, live: u32, pending: u32) {
    let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    link.scene = (bays <= 7 && live.saturating_add(pending) <= 6)
        .then(|| (Instant::now(), bays, live, pending));
}

/// One local story sample. 0 clears it, 1 is on foot, 2 driving, 3 other.
pub fn publish_life(x: f32, y: f32, z: f32, mode: u32) {
    publish_life_site(x, y, z, mode, 0);
}

/// V2 keeps the interior signal and coordinates together, even across reconnects.
pub fn publish_life_site(x: f32, y: f32, z: f32, mode: u32, site: u32) {
    LINK.lock()
        .unwrap_or_else(|e| e.into_inner())
        .publish_life([x, y, z], mode, site, Instant::now());
}

pub(super) fn life_site() -> Option<LifeSite> {
    LINK.lock()
        .unwrap_or_else(|e| e.into_inner())
        .life_site(Instant::now())
}

pub(super) fn scene() -> Option<(u32, u32, u32)> {
    LINK.lock().unwrap_or_else(|e| e.into_inner()).scene(Instant::now())
}

pub(super) fn display_locked() -> bool {
    let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    let now = Instant::now();
    link.expire(now);
    link.scene(now).is_some_and(|(mask, ..)| mask != 0)
        || link.work.as_ref().is_some_and(|p| matches!(p.request.op, 41 | 42))
}

fn showroom(link: &mut Link, cars: [(u64, u32); 3], now: Instant) -> Result<(), &'static str> {
    let (occupied, ..) = link.scene(now).ok_or("Connect the matching story plugin to open a showroom.")?;
    let mut requests = cars.into_iter().enumerate()
        .filter(|(bay, (key, _))| *key != 0 && occupied & (1 << bay) == 0)
        .map(|(bay, (value, style))| Request {
            op: 41, value, flags: bay as u32, reserved: style, ..Request::default()
        });
    let first = requests.next().ok_or("Every bay is occupied. Drive a car away or clear the display.")?;
    link.submit(first, None, "Dream Garage", now)?;
    if let Some(p) = link.work.as_mut() {
        p.then.extend(requests);
    }
    Ok(())
}

pub(super) fn open_showroom(cars: [(u64, u32); 3]) -> Result<(), &'static str> {
    let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    showroom(&mut link, cars, Instant::now())
}

pub(super) fn god_mode() -> Option<bool> {
    LINK.lock().unwrap_or_else(|e| e.into_inner()).god_mode(Instant::now())
}

pub(super) fn toggle_god() -> Result<(), &'static str> {
    let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    let now = Instant::now();
    let active = link.god_mode(now).ok_or("Waiting for the Vice Visor plugin in story mode.")?;
    let req = Request { op: 32, value: u64::from(!active), ..Request::default() };
    link.submit(req, None, "God Mode", now)
}

/// No game pointers cross the ABI. Reject out-of-order or duplicate data.
pub fn snapshot(id: u32, key: u64, style: u32) -> bool {
    let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    link.expire(Instant::now());
    if let Some(p) = link.work.as_mut()
        && p.sent
        && p.request.op == 40
        && p.request.id == id
        && key != 0
        && p.sample.is_none()
    {
        p.sample = Some((key, style));
        return true;
    }
    false
}

pub(super) fn take_capture() -> Option<(u64, u32)> {
    LINK.lock()
        .unwrap_or_else(|e| e.into_inner())
        .captured
        .take()
}

pub(super) fn recent() -> Option<(u64, u32)> {
    LINK.lock().unwrap_or_else(|e| e.into_inner()).recent
}

pub(super) fn vehicle(
    value: u64,
    flags: u32,
    style: u32,
    label: &'static str,
) -> Result<(), &'static str> {
    LINK.lock().unwrap_or_else(|e| e.into_inner()).submit(
        Request {
            op: 1,
            value,
            flags,
            reserved: style,
            ..Request::default()
        },
        None,
        label,
        Instant::now(),
    )
}

pub(super) fn submit(
    op: u32,
    value: u64,
    flags: u32,
    label: &'static str,
) -> Result<(), &'static str> {
    LINK.lock().unwrap_or_else(|e| e.into_inner()).submit(
        Request {
            op,
            value,
            flags,
            ..Request::default()
        },
        None,
        label,
        Instant::now(),
    )
}

/// Two plain actions under one label. The second goes out only after the game
/// confirms the first, so the plugin still sees one request at a time.
pub(super) fn submit_pair(
    first: (u32, u64),
    second: (u32, u64),
    label: &'static str,
) -> Result<(), &'static str> {
    let step = |(op, value)| Request {
        op,
        value,
        ..Request::default()
    };
    LINK.lock().unwrap_or_else(|e| e.into_inner()).submit(
        step(first),
        Some(step(second)),
        label,
        Instant::now(),
    )
}

/// A story setup is limited to three ordinary actions, each acknowledged
/// before the next is issued. No script or arbitrary command list is read.
pub(super) fn submit_three(
    [first, second, third]: [Request; 3],
    label: &'static str,
) -> Result<(), &'static str> {
    let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    link.submit(first, Some(second), label, Instant::now())?;
    if let Some(work) = link.work.as_mut() {
        work.then.push_back(third);
    }
    Ok(())
}

pub(super) fn status() -> String {
    let now = Instant::now();
    let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    link.expire(now);
    if let Some(p) = &link.work {
        return format!("Working / {}", p.label);
    }
    if let Some(msg) = link.unavailable(now) {
        return msg.into();
    }
    if link.message.is_empty() {
        "Story mode / connected".into()
    } else {
        link.message.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn life_requires_fresh_playable_story_and_current_sample() {
        let mut link = Link::default();
        let now = Instant::now();
        let at = [-42.0, 50.0, 2.0];
        link.publish_life(at, 1, 2, now);
        link.exchange(1, 0, 0, now);
        assert_eq!(link.life_site(now), None);
        for mode in 1..=3 {
            link.publish_life(at, mode, 0, now);
            assert_eq!(link.life_site(now + FRESH), Some((at, mode, None)));
        }
        let later = now + FRESH + Duration::from_millis(1);
        assert_eq!(link.life_site(later), None);
        link.publish_life(at, 1, 1, later); // A stale connection cannot be revived by a sample.
        link.exchange(1, 0, 0, later);
        assert_eq!(link.life_site(later), None);
        link.publish_life(at, 1, 2, later);
        link.exchange(1, 0, 0, later + FRESH);
        let reconnect = later + FRESH + Duration::from_millis(1);
        assert_eq!(link.life_site(reconnect), None);
        for state in [2, 3] {
            link.publish_life(at, 1, 2, reconnect);
            assert_eq!(link.life_site(reconnect), Some((at, 1, Some(true))));
            link.exchange(state, 0, 0, reconnect);
            link.exchange(1, 0, 0, reconnect);
            assert_eq!(link.life_site(reconnect), None);
        }
    }

    #[test]
    fn life_site_never_reuses_an_interior_across_samples() {
        let mut link = Link::default();
        let now = Instant::now();
        link.exchange(1, 0, 0, now);
        let door = [7., 4., 3.];
        let room = [7., 9., 3.];
        for (mode, site, inside) in [
            (1, 1, Some(false)),
            (1, 0, None), // V1 or loading
            (1, 3, None),
            (1, u32::MAX, None),
            (2, 2, None),
            (3, 1, None),
        ] {
            link.publish_life(room, 1, 2, now);
            assert_eq!(link.life_site(now), Some((room, 1, Some(true))));
            link.publish_life(door, mode, site, now);
            assert_eq!(link.life_site(now), Some((door, mode, inside)));
        }
    }

    #[test]
    fn invalid_life_samples_clear_last_good_position() {
        let mut link = Link::default();
        let now = Instant::now();
        link.exchange(1, 0, 0, now);
        let edge = [-100_000.0, 100_000.0, 0.0];
        for mode in [0, 4, u32::MAX] {
            link.publish_life(edge, 1, 1, now);
            assert_eq!(link.life_site(now), Some((edge, 1, Some(false))));
            link.publish_life(edge, mode, 2, now);
            assert_eq!(link.life_site(now), None);
        }
        for axis in 0..3 {
            for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 100_001.0, -100_001.0] {
                let mut bad = edge;
                bad[axis] = value;
                link.publish_life(edge, 1, 2, now);
                link.publish_life(bad, 1, 2, now);
                assert_eq!(link.life_site(now), None);
            }
        }
    }

    #[test]
    fn showroom_skips_occupied_stops_on_error_and_requires_current_reports() {
        let mut link = Link::default();
        let cars = [(1, 10), (2, 20), (3, 30)];
        let now = Instant::now();
        link.exchange(1, 0, 0, now);
        assert!(showroom(&mut link, cars, now).is_err());
        link.scene = Some((now, 0, 0, 0));
        showroom(&mut link, cars, now).unwrap();
        let left = link.exchange(1, 0, 0, now);
        assert_eq!((left.op, left.value, left.flags, left.reserved), (41, 1, 0, 10));
        let middle = link.exchange(1, left.id, 1, now);
        assert_eq!(middle.flags, 1);
        assert_eq!(link.exchange(1, middle.id, 24, now).id, 0);
        assert_eq!(link.exchange(1, middle.id, 1, now).id, 0);
        assert!(link.work.is_none());
        link.scene = Some((now, 0b011, 0, 0));
        showroom(&mut link, cars, now).unwrap();
        let right = link.exchange(1, 0, 0, now);
        assert_eq!((right.flags, right.value, right.reserved), (2, 3, 30));
        assert_eq!(link.exchange(1, right.id, 1, now).id, 0);
        let stale = now + FRESH + Duration::from_millis(1);
        link.exchange(1, 0, 0, stale);
        assert!(showroom(&mut link, cars, stale).is_err());
        for op in [42, 50, 51, 52] {
            assert!(link.submit(Request { op, ..Request::default() }, None, "Scene", stale).is_err());
        }
    }
    #[test]
    fn inventory_reports_only_confirmed_results() {
        let now = Instant::now();
        let mut l = Link::default();
        l.exchange(1, 0, 0, now);
        for (op, result, message) in [
            (37, 18, "No refill"),
            (37, 22, "unavailable"),
            (38, 19, "already owned"),
            (38, 20, "Partial set"),
            (38, 21, "No items confirmed"),
            (38, 7, "interrupted"),
            (38, 22, "unavailable"),
            (38, 2, "Update ViceVisor.asi"),
            (39, 1, "reserves refilled"),
            (39, 2, "Update ViceVisor.asi"),
            (39, 7, "interrupted"),
            (39, 18, "No supported"),
            (39, 19, "already full"),
            (39, 20, "Partial refill"),
            (39, 21, "Could not confirm"),
            (39, 22, "unavailable"),
        ] {
            l.submit(Request { op, ..Request::default() }, None, "Neon Strip", now).unwrap();
            let request = l.exchange(1, 0, 0, now);
            assert_ne!(request.id, 0);
            assert_eq!(l.exchange(1, request.id, result, now).id, 0);
            assert!(l.message.contains(message), "{}", l.message);
            assert!(l.work.is_none());
        }
    }

    #[test]
    fn only_fresh_requests_once_and_matched_replies() {
        assert_eq!(std::mem::size_of::<Request>(), 24);
        let mut l = Link::default();
        let now = Instant::now();
        let r = Request {
            op: 1,
            value: u64::MAX,
            flags: 17,
            ..Request::default()
        };
        assert!(l.submit(r, None, "Car", now).is_err());
        l.exchange(1, 0, 0, now);
        l.submit(r, None, "Car", now).unwrap();
        assert!(l.submit(r, None, "Car", now).is_err());
        let cmd = l.exchange(1, 0, 0, now);
        assert_eq!((cmd.value, cmd.flags), (u64::MAX, 17));
        assert_ne!(cmd.id, 0);
        assert_eq!(l.exchange(1, 0, 0, now).id, 0);
        l.exchange(1, cmd.id + 1, 1, now);
        assert!(l.work.is_some());
        l.exchange(1, cmd.id, 1, now);
        assert_eq!(l.message, "Spawned Car");
        l.submit(r, None, "Car", now).unwrap();
        assert_eq!(
            l.exchange(1, 0, 0, now + FRESH + Duration::from_secs(1)).id,
            0
        );
        assert!(l.work.is_none());
    }
    #[test]
    fn hidden_ped_is_not_reported_as_spawned_or_retried() {
        let mut link = Link::default();
        let now = Instant::now();
        link.exchange(1, 0, 0, now);
        let request = Request { op: 2, value: u64::MAX, ..Request::default() };
        link.submit(request, None, "Alligator", now).unwrap();
        let id = link.exchange(1, 0, 0, now).id;
        assert_ne!(id, 0);
        assert_eq!(link.exchange(1, id, 11, now).id, 0);
        assert!(link.message.starts_with("Visibility unconfirmed"));
        assert!(link.work.is_none());
        assert_eq!(link.exchange(1, 0, 0, now).id, 0);
        link.submit(request, None, "Alligator", now).unwrap();
        let next = link.exchange(1, 0, 0, now).id;
        link.exchange(1, next, 1, now);
        assert_eq!(link.message, "Spawned Alligator");
    }

    #[test]
    fn wildlife_streaming_replies_do_not_repeat_a_request() {
        for (code, expected) in [
            (16, "Animal model unavailable on this game build."),
            (17, "Animal model still loading. No spawn was sent."),
            (1, "Spawned Polar bear"),
        ] {
            let mut link = Link::default();
            let now = Instant::now();
            link.exchange(1, 0, 0, now);
            let request = Request { op: 2, value: 0x2FFE_1F58_C74E_6F91, ..Request::default() };
            link.submit(request, None, "Polar bear", now).unwrap();
            let id = link.exchange(1, 0, 0, now).id;
            assert_ne!(id, 0);
            let later = now + Duration::from_secs(5);
            assert_eq!(link.exchange(1, id, code, later).id, 0);
            assert_eq!(link.message, expected);
            assert!(link.work.is_none());
            assert_eq!(link.exchange(1, 0, 0, later).id, 0);
        }
    }

    #[test]
    fn unavailable_and_busy_sessions_never_replay_work() {
        let mut l = Link::default();
        let now = Instant::now();
        for state in [2, 3] {
            l.exchange(state, 0, 0, now);
            assert!(l.submit(Request::default(), None, "Test", now).is_err());
        }
        l.exchange(1, 0, 0, now);
        l.submit(Request::default(), None, "Test", now).unwrap();
        assert_eq!(l.exchange(3, 0, 0, now).id, 0);
        assert_eq!(l.exchange(1, 0, 0, now).id, 0);
        l.submit(Request::default(), None, "Test", now).unwrap();
        let id = l.exchange(1, 0, 0, now).id;
        l.exchange(1, id, 1, now + LIMIT + Duration::from_secs(1));
        assert!(l.message.starts_with("No reply"));
    }
    #[test]
    fn a_pair_sends_its_second_step_only_after_the_first_succeeds() {
        let step = |op, value| Request {
            op,
            value,
            ..Request::default()
        };
        let mut l = Link::default();
        let now = Instant::now();
        l.exchange(1, 0, 0, now);
        l.submit(step(20, 18), Some(step(21, 1)), "Dusk", now)
            .unwrap();
        let first = l.exchange(1, 0, 0, now);
        assert_eq!((first.op, first.value), (20, 18));
        assert_eq!(l.exchange(1, 0, 0, now).id, 0);
        // The reply to the first step carries the second, under a new ID.
        let later = now + FRESH + Duration::from_secs(1);
        let second = l.exchange(1, first.id, 1, later);
        assert_eq!((second.op, second.value), (21, 1));
        assert!(second.id != 0 && second.id != first.id);
        assert!(l.message.is_empty());
        assert!(l.submit(step(10, 0), None, "Repair", later).is_err());
        // A stale reply to the first step cannot finish the second.
        assert_eq!(l.exchange(1, first.id, 1, later).id, 0);
        assert!(l.work.is_some());
        l.exchange(1, second.id, 1, later);
        assert_eq!(l.message, "Sent to game / Dusk");
        assert!(l.work.is_none());

        // A refused first step drops the second.
        l.submit(step(20, 18), Some(step(21, 1)), "Dusk", later)
            .unwrap();
        let first = l.exchange(1, 0, 0, later);
        assert_eq!(l.exchange(1, first.id, 7, later).id, 0);
        assert!(l.work.is_none() && l.message.starts_with("Player unavailable"));
        assert_eq!(l.exchange(1, 0, 0, later).id, 0);

        // Losing the player between steps cancels the rest.
        l.submit(step(20, 18), Some(step(21, 1)), "Dusk", later)
            .unwrap();
        let first = l.exchange(1, 0, 0, later);
        assert_eq!(l.exchange(3, first.id, 1, later).id, 0);
        assert!(l.work.is_none() && l.message.ends_with("Request cancelled."));
    }
}
