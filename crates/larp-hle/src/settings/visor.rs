//! The plugin calls poll on its script thread. The F10 input thread never
//! calls game functions, waits for a spawn or holds a lock across game work.
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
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
pub(super) const SWITCH_TO_JASON: &str = "Switch to Jason in the partner menu first.";
const LIMIT: Duration = Duration::from_secs(20);
// A second tap can arrive just after a fast model is acknowledged.
// Keep deliberate changes (paint, position, model) responsive.
const REPEAT_GUARD: Duration = Duration::from_millis(600);
// Live acceleration choice only. Garage's three-bit tune remains 0..=7
// (factory, then seven one-based choices). Bit 23 belongs to shop nitrous.
pub(super) const BIKE_CVT_TUNE: u64 = 7;
pub(super) const RESTORE_CVT_TUNE: u64 = 0x100;
pub(super) const RESET_CVT_TUNE: u64 = 0x101;
pub(super) const EXTENDED_CVT_TUNE: u64 = 0x102;
pub(super) const FAN_ON: u64 = 0x103;
pub(super) const FAN_OFF: u64 = 0x104;
// Session-only Boomazoom jets. These values never enter a Garage tune.
pub(super) const ROCKET_ON: u64 = 0x105;
pub(super) const ROCKET_OFF: u64 = 0x106;
pub(super) const ROCKET_STREET: u64 = 0x107;
pub(super) const ROCKET_GRIP: u64 = 0x108;
// An item, preset, quick mix or extended store set, or zero to restore.
pub(super) const JASON_CLOTHES: u32 = 57;
pub(super) const MANDY_CLOTHES: u32 = 62;
// Clothing ops only. Older plugins reject unknown actions or nonzero flags.
pub(super) const CHECK_MIX: u32 = 1;
pub(super) const CHECK_STORE: u32 = 2;
// One explicit invocation of ViceHook's fixed story cash cheat. No amount
// parameter, background deposits, or changes to the separate Life wallet.
pub(super) const STORY_CASH: u32 = 58;
pub(super) const STORY_GUEST: u32 = 59;
pub(super) const PARTNER: u32 = 60;
pub(super) const CAST_PREVIEW: u32 = 61;
// Op 61 values 0 and 1 remain return and current guest, respectively.
pub(super) const NAMED_TRIAL: u64 = 0x100; // Plus a one-based GUESTS ID.
pub(super) const WANTED: u32 = 65;
pub(super) const PLAYER_STATS: u32 = 66;
pub(super) const PHOTO_CLOCK: u32 = 67;
pub(super) const GUEST_ORDERS: u32 = 68;
// One-based wire IDs in plugins/vice-visor/guests.hpp. Append only.
pub(super) const GUESTS: &[&str] = &[
    "Cal", "Raul", "Boobie Ike", "Brian Heder", "Dre'Quan", "Bae-Luxe",
    "Roxy", "Mandy", "Chester", "Shanese", "Vicki", "Ricky Miller",
    "Kent Paul", "Jimmy De Santa", "Phil Cassidy", "Ricardo Diaz",
    "Fabien Larouche", "Dr. Ray Dangelo", "Dr. Bill", "Dr. Merle",
    "Farmer Ronny", "Farmer Wendy", "Pilot Pete", "President Russo",
    "Sam the Bookie", "DJ Pretzel", "DJ Tipdollaz", "Hector (bookie)",
    "Rob (car salesman)", "Lance the Dancer", "Lucky the Dancer", "Mario the Dancer",
];

fn guest_report(action: u64, result: i32) -> String {
    let meters = result & 0xff;
    let id = ((result >> 8) & 0xff) as usize;
    if action == 0 && result >> 16 == 0x200 && meters <= 60 && id > 0
        && let Some(name) = GUESTS.get(id - 1)
    {
        return format!("{name} / {meters} m away");
    }
    match (action, result) {
        (1, 1) => "Asked your guest to follow you.",
        (2, 1) => "Asked your guest to wait here. Stay nearby.",
        (3, 1) => "Asked your guest to walk closer.",
        (4..=15, 1) => "Gesture requested. Choose Follow to resume walking.",
        (_, 2 | 5) => "Guest commands unavailable. Check the plugin version.",
        (_, 4) => "Get off your ride before giving guest commands.",
        (_, 25) => "Guest cleanup pending. Try Dismiss guest again.",
        (_, 39) => "End your bike trial before giving guest commands.",
        (_, 82) => "No nearby guest. Invite one under Story guest.",
        _ => "Guest unconfirmed. Stand nearby on foot in free roam.",
    }.into()
}

fn player_report(op: u32, requested: u64, result: i32) -> String {
    if result == 7 { return "Player unavailable. Wait for free roam.".into(); }
    if matches!(result, 2 | 5) { return "Check the game and Vice Visor plugin versions.".into(); }
    if op == WANTED {
        if (100..=106).contains(&result) {
            let stars = result - 100;
            if requested == 7 || requested == stars as u64 {
                return match stars {
                    0 => "No wanted stars.".into(),
                    1 => "Wanted level / 1 star".into(),
                    _ => format!("Wanted level / {stars} stars"),
                };
            }
        }
        return "Wanted level unconfirmed. Check current level before retrying.".into();
    }
    let [hp, armor, stars, tag] = result.to_le_bytes();
    if tag != 1 || hp > 100 || (armor > 100 && armor != 255) || stars > 6 {
        return "Stats unavailable. Try again in free roam.".into();
    }
    let vest = if armor == 255 { "no vest".into() } else { format!("armor {armor}%") };
    let unit = if stars == 1 { "star" } else { "stars" };
    format!("Health {hp}% / {vest} / {stars} {unit}")
}

impl Request {
    fn named_guest(self) -> Option<&'static str> {
        if self.op != CAST_PREVIEW { return None; }
        let index = usize::try_from(self.value.checked_sub(NAMED_TRIAL + 1)?).ok()?;
        GUESTS.get(index).copied()
    }

    // Only a matching transfer identifies the original story slot. Mandy
    // replaces Lucia's display name, never the guest or Jason's slot.
    fn confirmed_pair(self, result: i32, mandy_active: bool) -> Option<(&'static str, &'static str)> {
        let guest = self.named_guest()?;
        if self.value - NAMED_TRIAL != (result & 0xff) as u64 { return None; }
        let lead = match result >> 8 {
            0x030001 => "Jason",
            0x030002 if mandy_active => "Mandy",
            0x030002 => "Lucia",
            _ => return None,
        };
        Some((guest, lead))
    }

    fn starts_guest_trial(self) -> bool {
        self.op == CAST_PREVIEW && self.value != 0
    }

    fn restore_only(self) -> bool {
        self.op == 54 || (self.op == CAST_PREVIEW && self.value == 0 && self.flags == 0 && self.reserved == 0)
    }
}
// Op 1 only. This one-shot intent never goes into Garage's saved build.
// Seat bit 16 selects Ride + 72V. Without it the same shortcut parks stock.
pub(super) const FAN_RIDE: u32 = 32;

// Keep the regular help unchanged if both optional Manchez models are missing,
// rejected or parked-only studies.
pub(super) fn extra_manchez_rideable() -> bool {
    use larp_gpu::emoto::{Bike, Mode, mode};
    [Bike::Ember, Bike::Arctic].into_iter().any(|b| matches!(mode(b), Ok(Mode::Manual | Mode::Aligned)))
}

fn same_ride(a: Request, b: Request) -> bool {
    a.op == 1 && b.op == 1 && (a.value, a.flags, a.reserved) == (b.value, b.flags, b.reserved)
}

/// The launcher selects the save directory. Editor availability alone
/// must never opt a regular player into Studio's onboarding or save claims.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EditorMode { Off, Story, Studio }

fn detect_editor(dir: &std::path::Path, studio: bool, story: bool) -> EditorMode {
    if studio == story || ![
        "xinput1_4.dll", "vise_core.dll", "plugins/modmee.asi",
        "plugins/modmee_core/modmee_core.dll",
    ].iter().all(|name| dir.join(name).is_file()) {
        return EditorMode::Off;
    }
    if studio { EditorMode::Studio } else { EditorMode::Story }
}

pub(crate) fn editor_mode() -> EditorMode {
    static MODE: LazyLock<EditorMode> = LazyLock::new(|| {
        std::env::current_exe().ok().and_then(|exe| exe.parent().map(|dir| {
            detect_editor(dir,
                std::env::var("VICE_VISOR_STUDIO").as_deref() == Ok("1"),
                std::env::var("VICE_VISOR_STORY_EDITOR").as_deref() == Ok("1"))
        })).unwrap_or(EditorMode::Off)
    });
    *MODE
}

pub(crate) fn editor_active() -> bool {
    editor_mode() != EditorMode::Off
}

// Coordinates, travel mode, and the same sample's optional indoor signal.
pub(super) type LifeSite = ([f32; 3], u32, Option<bool>);

struct Pending {
    request: Request,
    // Display only. Snapshot on the menu thread, outside the script poll.
    mandy_active: bool,
    // Private menu metadata. Wildlife and civilians both use plugin op 2.
    catalog_kind: Option<u32>,
    label: &'static str,
    since: Instant,
    sent: bool,
    // At most two more steps. Advance only on a matched successful reply.
    then: std::collections::VecDeque<Request>,
    sample: Option<(u64, u32)>,
    inspection: Option<Inspection>,
    tires_skipped: bool,
}

/// One read-only shop snapshot. No pointers, entity handles or live mod
/// commands cross this channel. Only a complete, acknowledged scan is shown.
#[derive(Debug)]
pub(super) struct Inspection {
    pub key: u64,
    pub tune: u32,
    pub parts: Vec<(u32, u32)>,
}

// The guest trial's deadline only requests a return. The plugin can remain
// in control of the guest after 15 seconds if the handoff fails.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum GuestTrial {
    #[default]
    Off,
    Armed,
    AwaitScene,
    AwaitLife,
}

// GPS1 in teleport.hpp. This preview is informational. Only the story
// thread reads the route again on confirmation and chooses a landing.
const GPS_PREVIEW: u32 = 0x4750_5331;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ObjectiveGps {
    Unavailable,
    OnFoot,
    Absent,
    Pending,
    Hidden,
    Incomplete,
    NoLevel,
    Found(u32),
    // Informational only. Never reuse this distance to construct a jump.
    Vehicle(u32),
}

#[derive(Default)]
struct Link {
    last: Option<Instant>,
    last_bike: Option<Instant>,
    bike_done: Option<(u32, i32)>,
    mount_done: Option<(u32, i32)>,
    partner_ready: Option<(u32, Instant)>,
    guest_trial: GuestTrial,
    return_lead: Option<&'static str>,
    travel_hint: Option<(u32, &'static str)>,
    gps_wanted: Option<Instant>,
    gps_preview: Option<(Instant, ObjectiveGps)>,
    state: u32,
    next: u32,
    work: Option<Pending>,
    message: String,
    recent: Option<(Request, Instant)>,
    // Session only. Zero is never a valid catalog kind or model key.
    recent_models: [(u32, u64); 10],
    captured: Option<(u64, u32)>,
    inspected: Option<Inspection>,
    protection: Option<(Instant, bool)>,
    scene: Option<(Instant, u32, u32, u32)>,
    life: Option<(Instant, LifeSite)>,
}

impl Link {
    fn objective_gps(&mut self, now: Instant) -> Option<ObjectiveGps> {
        if self.unavailable(now).is_some() || self.lead_locked() { return None; }
        self.gps_wanted = Some(now);
        let (sampled, gps) = self.gps_preview?;
        (now.saturating_duration_since(sampled) <= Duration::from_secs(1)).then_some(gps)
    }

    fn gps_event(&mut self, state: u32, meters: i32, now: Instant) -> u64 {
        if self.gps_wanted.is_none_or(|at| now.saturating_duration_since(at) > Duration::from_secs(1))
            || self.unavailable(now).is_some() || self.lead_locked() || self.work.is_some()
        {
            return 0;
        }
        use ObjectiveGps::*;
        let status = match (state, meters) {
            (0, 0) => return 1, // The plugin asks before calling any game natives.
            (1, 0) => Unavailable,
            (2, 0) => OnFoot,
            (3, 0) => Absent,
            (4, 0) => Pending,
            (5, 0) => Hidden,
            (6, 0) => Incomplete,
            (7, 0) => NoLevel,
            (8, 0..=300_000) => Found(meters as u32),
            (9, 0..=300_000) => Vehicle(meters as u32),
            _ => return 0,
        };
        self.gps_preview = Some((now, status));
        0
    }

    // The plugin reports the failing departure guard immediately before
    // result 44. Match only a dispatched teleport or an idle automatic jump.
    fn record_travel_hint(&mut self, id: u32, reason: i32) {
        let expected = match self.work.as_ref() {
            Some(p) => p.sent && p.request.op == 55 && p.request.id == id,
            None => id == 0,
        };
        if !expected { return; }
        let message = match reason {
            1 => "Gameplay camera inactive. Wait for the normal view and try again.",
            2 => "You are indoors. Walk outside and stand still before trying again.",
            3 => "Outside status unconfirmed. Move away from the doorway and retry.",
            _ => return,
        };
        self.travel_hint = Some((id, message));
    }

    fn take_travel_hint(&mut self, done: u32, result: i32) -> Option<&'static str> {
        let (id, message) = self.travel_hint.take()?;
        (id == done && result == 44).then_some(message)
    }

    fn lead_locked(&self) -> bool {
        self.guest_trial != GuestTrial::Off
            || self.work.as_ref().is_some_and(|p| p.request.starts_guest_trial())
    }

    fn cast_return_label(&self, now: Instant) -> String {
        if let Some(lead) = self.return_lead {
            return format!("Back to {lead}");
        }
        // During a handoff the plugin skips both reports. An empty local
        // trial alone cannot establish that the game is back on a lead.
        if self.guest_trial == GuestTrial::Off
            && self.work.as_ref().is_none_or(|p| p.request.op != CAST_PREVIEW)
            && self.scene(now).is_some() && self.life_site(now).is_some()
        {
            "No active trial".into()
        } else {
            "End guest trial".into()
        }
    }

    fn publish_scene(&mut self, bays: u32, live: u32, pending: u32, now: Instant) {
        self.scene = (bays <= 7 && live.saturating_add(pending) <= 6)
            .then_some((now, bays, live, pending));
        if self.guest_trial != GuestTrial::Off {
            self.guest_trial = if self.guest_trial == GuestTrial::AwaitScene
                && self.scene.is_some() && self.last.is_some_and(|poll| poll <= now)
                && self.unavailable(now).is_none()
            {
                GuestTrial::AwaitLife
            } else {
                GuestTrial::Armed
            };
        }
    }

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
        if self.guest_trial != GuestTrial::Off {
            // plugin.cpp emits scene then Life on a normal tick. It skips
            // both while the guest return is armed. Neither alone suffices.
            if self.guest_trial == GuestTrial::AwaitLife && self.life.is_some()
                && self.scene.is_some_and(|(sent, ..)| sent <= now)
                && (site == 0 || (mode == 1 && site <= 2))
            {
                self.guest_trial = GuestTrial::Off;
                if let Some(lead) = self.return_lead.take() {
                    self.message = format!("Guest trial ended. Check that you can move as {lead}.");
                }
            } else {
                self.guest_trial = GuestTrial::Armed;
                self.life = None;
            }
        }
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
            // Power and jet requests refer to the current driver's seat.
            // Never deliver one long after a frame stall or character switch.
            let limit = if p.sent && (p.request.op == STORY_GUEST || p.request.named_guest().is_some()) {
                // Loading a guest model and verifying visibility can take
                // several seconds. Never allow a second invite in that window.
                LIMIT
            } else if matches!(p.request.op, 13 | 56 | STORY_CASH | PARTNER | STORY_GUEST | WANTED | PLAYER_STATS | GUEST_ORDERS | PHOTO_CLOCK)
                || p.request.starts_guest_trial() {
                if p.sent { FRESH } else { Duration::from_millis(350) }
            } else if p.sent { LIMIT } else { FRESH };
            if age > limit {
                self.message = if p.sent && p.request.op == STORY_CASH {
                    "No reply. Check story cash before retrying."
                } else if p.sent {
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
        self.enqueue(r, then, label, None, now)
    }

    fn submit_model(
        &mut self,
        kind: u32,
        value: u64,
        flags: u32,
        label: &'static str,
        now: Instant,
    ) -> Result<(), &'static str> {
        let op = match kind {
            1..=3 => kind,
            4 => 2,
            _ => return Err("Unknown model category."),
        };
        let r = Request { op, value, flags, ..Request::default() };
        self.enqueue(r, None, label, Some(kind), now)
    }

    fn enqueue(
        &mut self,
        r: Request,
        then: Option<Request>,
        label: &'static str,
        catalog_kind: Option<u32>,
        now: Instant,
    ) -> Result<(), &'static str> {
        self.expire(now);
        if r.starts_guest_trial() && self.guest_trial != GuestTrial::Off {
            return Err("Guest trial active. Choose Player > Return to lead.");
        }
        // A quick switch (54 with an ID) must not release the previous
        // bike if the immediately following spawn would still be blocked.
        if (r.op == 53 || (r.op == 54 && r.value != 0))
            && self.last_bike.is_some_and(|t| now.saturating_duration_since(t) < REPEAT_GUARD)
        {
            return Err("Wait for the previous bike request.");
        }
        if let Some(p) = &self.work {
            return if same_ride(r, p.request) {
                Ok(())
            } else {
                Err("Wait for the current action to finish.")
            };
        }
        // The plugin may release a bound bike or return its own audition
        // to the original lead during a transition. No new swap is allowed.
        let restoring = r.restore_only() && self.state == 3
            && self.last.is_some_and(|t| now.saturating_duration_since(t) <= FRESH);
        if !restoring && let Some(reason) = self.unavailable(now) {
            return Err(reason);
        }
        if r.op == 1
            && let Some((last, at)) = self.recent
            && same_ride(r, last)
            && now.saturating_duration_since(at) < REPEAT_GUARD
        {
            // Keep the real result visible, including any part/seat warning.
            return Ok(());
        }
        if matches!(r.op, 41 | 42 | 50..=52) && self.scene(now).is_none() {
            return Err("Waiting for the matching story plugin to report the scene.");
        }
        self.next = self.next.wrapping_add(1).max(1);
        if matches!(r.op, 53 | 54) {
            self.bike_done = None;
        }
        if r.op == 56 {
            self.mount_done = None;
        }
        if r.op == 23 {
            self.inspected = None;
        }
        self.work = Some(Pending {
            request: Request { id: self.next, ..r },
            mandy_active: false,
            catalog_kind,
            label,
            since: now,
            sent: false,
            then: then.into_iter().collect(),
            sample: None,
            inspection: None,
            tires_skipped: false,
        });
        self.message.clear();
        Ok(())
    }

    fn exchange(&mut self, state: u32, done: u32, result: i32, now: Instant) -> Request {
        self.expire(now);
        // Consume once, including on a mismatched or expired reply. Never
        // infer a refusal from a later position or camera reading.
        let travel_hint = self.take_travel_hint(done, result);
        if self.guest_trial != GuestTrial::Off {
            // Never carry half a report over to a later tick, accept a
            // pre-start sample or count a reply as a normal idle poll.
            self.guest_trial = if state == 1 && done == 0 && self.work.is_none() {
                GuestTrial::AwaitScene
            } else {
                GuestTrial::Armed
            };
        }
        self.state = state;
        self.last = Some(now);
        if state != 1 {
            self.scene = None;
            self.life = None;
            self.gps_wanted = None;
            self.gps_preview = None;
            self.partner_ready = None;
        }
        if let Some(p) = self.work.as_mut()
            && p.sent
            && done == p.request.id
        {
            // The bike itself is parked. Only a declined experimental tire
            // fit may advance the lineup with a warning. Other failures stop.
            let tire_warning = result == 29
                && matches!(p.request.op, 1 | 41)
                && p.request.reserved & (1 << 26) != 0;
            p.tires_skipped |= tire_warning;
            let can_continue = result == 1 || (tire_warning && p.request.op == 41);
            if can_continue && let Some(next) = p.then.pop_front() {
                // Each step gets its own ID and a fresh delivery window.
                self.next = self.next.wrapping_add(1).max(1);
                p.request = Request {
                    id: self.next,
                    ..next
                };
                p.since = now;
                p.sent = false;
            } else {
                // Only an exact, successful reply to a Spawn confirmation.
                // Keep Garage warnings, Life guests and chained scene actions out.
                if state == 1 && result == 1 && let Some(kind) = p.catalog_kind {
                    let model = (kind, p.request.value);
                    let index = self.recent_models.iter().position(|&m| m == model)
                        .unwrap_or(self.recent_models.len() - 1);
                    self.recent_models[..=index].rotate_right(1);
                    self.recent_models[0] = model;
                }
                if matches!(p.request.op, 53 | 54) {
                    self.bike_done = Some((p.request.id, if state == 1 { result } else { 7 }));
                }
                if p.request.op == 53 {
                    self.last_bike = Some(now);
                }
                if p.request.op == PARTNER {
                    self.partner_ready = (state == 1 && result == 1).then_some((p.request.id, now));
                }
                if p.request.op == CAST_PREVIEW && p.request.restore_only()
                    && matches!(state, 1 | 3) && matches!(result, 1 | 86 | 88)
                {
                    self.guest_trial = GuestTrial::Off;
                    self.return_lead = None;
                }
                let fan_ride = p.request.op == 1 && p.request.flags & FAN_RIDE != 0;
                if p.request.op == 1 && (matches!(result, 1 | 8 | 9) || tire_warning
                    || (fan_ride && matches!(result, 41 | 42 | 44))) {
                    self.recent = Some((p.request, now));
                }
                if p.request.op == 40 && result == 1 {
                    self.captured = p.sample;
                }
                if p.request.op == 23 && state == 1 && result == 1 {
                    self.inspected = p.inspection.take();
                }
                let bike_cvt = p.request.op == 13 && matches!(p.request.value,
                    BIKE_CVT_TUNE | RESTORE_CVT_TUNE | RESET_CVT_TUNE | EXTENDED_CVT_TUNE);
                let fan = p.request.op == 13 && matches!(p.request.value, FAN_ON | FAN_OFF);
                let road = p.request.op == 13 && matches!(p.request.value, ROCKET_STREET | ROCKET_GRIP);
                let rocket = road || (p.request.op == 13 && matches!(p.request.value, ROCKET_ON | ROCKET_OFF));
                self.message = match result {
                    84 => "Guest trial active. Choose Player > Return to lead.".into(),
                    code if matches!(p.request.op, WANTED | PLAYER_STATS) =>
                        player_report(p.request.op, p.request.value, code),
                    code if p.request.op == PHOTO_CLOCK => match code {
                        1 if p.request.value == 0 => "Photo hold off. F10 leaves the clock alone.",
                        1 if p.request.value == 1 => "Photo light held for up to 10 min. Resume clock ends it early.",
                        91 => "Photo hold off.",
                        92 => "Photo hold active. Use Resume clock to end early.",
                        93 => "The game already paused the clock. Left it alone.",
                        94 => "Clock change unconfirmed. Check game time.",
                        2 | 5 => "Photo clock needs a supported build and plugin.",
                        _ => "Wait for free roam before holding the clock.",
                    }.into(),
                    code if p.request.op == CAST_PREVIEW => if let Some((guest, lead)) =
                        p.request.confirmed_pair(code, p.mandy_active).filter(|_| state == 1)
                    {
                        self.return_lead = Some(lead);
                        format!("Playing as {guest}. Return to lead for {lead}. Do not save.")
                    } else { match code {
                        1 if p.request.value == 0 => "Control returned to the original story lead.",
                        1 if p.request.value == 1 => "Guest trial started. Return to lead ends it early.",
                        2 | 5 | 83 => "Guest trials need a separate test copy with preview enabled.",
                        4 => "Stay on foot to try a guest.",
                        7 => "Stand still within 8 m in free roam. Wait for saves to finish.",
                        24 => "Move to open ground to invite this guest.",
                        25 => "Guest cleanup pending. Try Dismiss guest again.",
                        39 => "End the active bike trial first.",
                        81 => "Guest could not appear. Try another name or location.",
                        82 => "Invite a Story guest first. Stand close to them.",
                        85 => "Handoff unconfirmed. Wait for your lead. Do not save.",
                        86 => "No active guest trial.",
                        87 => "Return unconfirmed. Try Return to lead. Do not save.",
                        88 => "Back on your lead. Invite a new guest to walk together.",
                        _ => "Handoff unconfirmed. Try Return to lead. Do not save.",
                    }.into() },
                    code if p.request.op == PARTNER => match code {
                        1 if state == 1 => "Release the controls. The game decides if your partner is available.",
                        4 => "Get off your ride first. Switch on foot in free roam.",
                        39 => "End your bike trial before switching partners.",
                        2 | 5 => "Update the story plugin to switch partners.",
                        _ => "Partner unavailable. Try again in free roam.",
                    }.into(),
                    code if p.request.op == GUEST_ORDERS => guest_report(p.request.value, code),
                    code if p.request.op == STORY_GUEST => match code {
                        1 if p.request.value == 0 => "Guest dismissed.".into(),
                        1 => format!("{} joined you. Walk together or choose Dismiss guest.", p.label),
                        2 | 5 => "Guest unavailable. Check the game and plugin versions.".into(),
                        4 => "Get on foot first, then invite a guest.".into(),
                        7 => "Wait for free roam before inviting a guest.".into(),
                        24 => "Move to an open spot on foot, then try again.".into(),
                        25 => "Guest cleanup pending. Try Dismiss guest again.".into(),
                        39 => "End your bike trial before inviting a guest.".into(),
                        81 => format!("{} could not appear here. Try another guest.", p.label),
                        82 => "No guest to dismiss.".into(),
                        _ => "Guest change unconfirmed. Check the scene.".into(),
                    },
                    71 if p.request.op == 21 =>
                        "Story weather is active. Try again in free roam.".into(),
                    72 if p.request.op == 21 =>
                        "Sky change unconfirmed. Try outdoors in free roam.".into(),
                    5 if p.request.op == 21 =>
                        "Weather unavailable. Check the runner and plugin versions.".into(),
                    1 if p.request.op == 21 && p.request.value == 0 =>
                        "Automatic weather. Story controls the sky.".into(),
                    1 if p.request.op == 21 && matches!(p.request.value, 5..=7)
                        && super::rain_fix() == Some(false) =>
                        "Sky changed. Rain Fix is Off in HDR & FX.".into(),
                    1 if p.request.op == 21 && p.request.value == 7 =>
                        "Max thunderstorm. Wind and lightning on. Automatic to stop.".into(),
                    45 if p.request.op == 13 => "Land on all wheels before changing power. Jets still armed.".into(),
                    code if rocket => match code {
                        1 if p.request.value == ROCKET_ON => "Jets armed. Close F10, release gas, then push past 65% throttle.".into(),
                        1 if p.request.value == ROCKET_STREET => "Street jets ready. Release gas, then press past 65% for thrust.".into(),
                        1 if p.request.value == ROCKET_GRIP => "Grip jets ready. Release gas, then press past 65% for traction assist.".into(),
                        1 => "Jets off. Pods removed and previous road tune restored.".into(),
                        2 | 5 => "Update ViceVisor.asi to use these jets.".into(),
                        3 | 41 => "Ride the Boomazoom. Garage > Rocket scooter or Aisle 5 / NOS.".into(),
                        6 => "Take the Boomazoom driver's seat first.".into(),
                        42 => "These jets are unavailable on this game build.".into(),
                        43 => "Jets already off. Power unchanged.".into(),
                        44 if road => "Set all wheels on level ground before arming road rockets.".into(),
                        44 => "Start on level ground with room overhead.".into(),
                        46 if road => "Cut flight jets first. Then choose Road rockets.".into(),
                        46 => "Turn Road rockets off before arming flight.".into(),
                        _ => "Jet change unconfirmed. Check your ride and F9.".into(),
                    },
                    code if matches!(p.request.op, MANDY_CLOTHES | JASON_CLOTHES)
                        && p.request.flags == CHECK_STORE => match code {
                        1 => "Piece accepted on a copy. Visual fit unknown. Clothes unchanged.".into(),
                        2 | 5 => "Check requires the matching Vice Visor plugin and Mandy Love.".into(),
                        39 => "End the bike trial before checking clothes.".into(),
                        71 if p.request.op == JASON_CLOTHES => SWITCH_TO_JASON.into(),
                        71 => "Switch to Mandy with Own + game gear first.".into(),
                        74 => "The game refused that piece on the copy. Try another.".into(),
                        75 => "Could not copy the current outfit. Try again in free play.".into(),
                        _ => "Check unconfirmed. Stand on foot in free play and try again.".into(),
                    },
                    code if p.request.op == MANDY_CLOTHES => match code {
                        1 if p.request.flags == CHECK_MIX => "All three accepted on a copy. Mandy's clothes are unchanged.".into(),
                        1 if p.request.value == 0 => "Game accepted Mandy's starting outfit. Check her clothes.".into(),
                        1 => format!("Game accepted {}. Check Mandy's outfit.", p.label),
                        2 | 5 => "Update Vice Visor and check Mandy Love in Mods.".into(),
                        7 => "Wait for free play and move to wake the camera.".into(),
                        39 => "End the bike trial before changing clothes.".into(),
                        71 => "Switch to Mandy on foot. Jason has his own clothes.".into(),
                        72 => "Stand on foot as Mandy and try again.".into(),
                        73 => "Nothing to restore. Wear an item first.".into(),
                        74 => "Game refused the look. Choose another or restore.".into(),
                        75 => "Could not copy Mandy's outfit. Try again in free play.".into(),
                        78 => "Choose another top.".into(),
                        79 => "Choose another pair of bottoms.".into(),
                        80 => "Choose another pair of shoes.".into(),
                        _ => "Mandy's change is unconfirmed. Check her outfit.".into(),
                    },
                    code if p.request.op == JASON_CLOTHES && p.request.flags == CHECK_MIX => match code {
                        1 => "Last check accepted all three on a copy. Jason's outfit is unchanged.".into(),
                        2 => "Mix check unavailable. Use Mandy Love in a supported story build.".into(),
                        5 => "Mix check unavailable. Update ViceVisor.asi to check without wearing.".into(),
                        7 => "Player unavailable. Return to free play.".into(),
                        39 => "Finish the bike trial before checking your mix.".into(),
                        71 => SWITCH_TO_JASON.into(),
                        72 => "Stand on foot as Jason to check your mix.".into(),
                        75 => "Could not copy Jason's outfit. Try again in free play.".into(),
                        78 => "Last check rejected the top. Pick another under Tops.".into(),
                        79 => "Last check rejected the bottoms. Pick another pair under Bottoms.".into(),
                        80 => "Last check rejected the shoes. Pick another pair under Shoes.".into(),
                        _ => "Mix check unconfirmed. Try again in free play.".into(),
                    },
                    code if p.request.op == JASON_CLOTHES => match code {
                        1 => format!("Game accepted {}. Check Jason's outfit.", p.label),
                        2 => "Jason's wardrobe is unavailable on this game or plugin build.".into(),
                        5 => "Invalid clothing choice. Check the Vice Visor plugin version.".into(),
                        7 => "Player unavailable. Return to free play.".into(),
                        71 => SWITCH_TO_JASON.into(),
                        72 => "Get out of the vehicle and stand on foot as Jason.".into(),
                        73 => "No starting outfit saved for this Jason. Try an item first.".into(),
                        74 => "The game refused the clothing change. Check Jason's outfit.".into(),
                        75 => "Could not read Jason's starting outfit. Try again in free play.".into(),
                        _ => "Clothing change unconfirmed. Check Jason's outfit.".into(),
                    },
                    code if p.request.op == STORY_CASH => match code {
                        1 => "Cash cheat ran. Check your cash and BuckMe balances.".into(),
                        2 | 5 => "Story cash needs the matching ViceVisor.asi and ViceHook 0.9.0.".into(),
                        7 => "Cash cancelled. Return to free play after loading or switching.".into(),
                        76 => "Cash cheat unavailable. Return to free play or check ViceHook.log.".into(),
                        77 => "Repeat blocked. Check your story cash before trying again.".into(),
                        _ => "Cash request unconfirmed. Check your story wallet.".into(),
                    },
                    code if p.request.op == 56 => {
                        self.mount_done = Some((p.request.id, code));
                        mount_message(code).into()
                    }
                    1 if p.request.op == 55 && p.request.value == 11 => "Run-up reached. Spawn a bike when the road is clear.".into(),
                    1 if p.request.op == 55 && p.request.value == 12 => "Moved ahead. Return goes back to your departure point.".into(),
                    1 if p.request.op == 55 && p.request.value == 14 => "Near the objective. Choose Return to go back.".into(),
                    1 if p.request.op == 55 && p.request.value == 22 => "Trip undone. Choose Undo last trip to step farther back.".into(),
                    1 if p.request.op == 55 && (23..=33).contains(&p.request.value) =>
                        format!("Near {}. Choose Return to go back.", p.label),
                    48 if p.request.op == 55 && (23..=33).contains(&p.request.value) =>
                        "No clear outdoor path on this level. Try a nearby street.".into(),
                    49 if p.request.op == 55 && (23..=33).contains(&p.request.value) =>
                        "Gameplay or player changed. Landmark jump cancelled.".into(),
                    46 if p.request.op == 55 && p.request.value == 22 => "No trips to undo for this character.".into(),
                    52 if p.request.op == 55 && p.request.value == 22 => "Already at this departure. Step away and retry to continue.".into(),
                    1 | 47 | 50 if p.request.op == 55 && (16..=21).contains(&p.request.value) => {
                        let slot = ["Home", "Meetup", "Stunt"][((p.request.value - 16) / 2) as usize];
                        match result {
                            47 => format!("Choose Save {slot} pin first."),
                            50 => format!("{slot} pin saved for this session. Other pins are unchanged."),
                            _ => format!("{slot} pin reached. Choose Return to go back."),
                        }
                    }
                    1 if p.request.op == 55 => format!("{} reached. Return goes back to your departure point.", p.label),
                    2 | 5 if p.request.op == 55 => "Teleport needs the matching plugin and supported game build.".into(),
                    39 if p.request.op == 55 => "Choose Restore original in the bike menu before teleporting.".into(),
                    44 if p.request.op == 55 => travel_hint
                        .unwrap_or("Stand still on foot, outside, on level ground in free roam.").into(),
                    45 if p.request.op == 55 => "Set a map waypoint on an open street first.".into(),
                    46 if p.request.op == 55 => "Return unlocks after your first successful jump.".into(),
                    47 if p.request.op == 55 && p.request.value == 11 => "Choose Mark jump run-up first.".into(),
                    47 if p.request.op == 55 && p.request.value == 13 => "Complete a jump first to remember your starting point.".into(),
                    47 if p.request.op == 55 => "Choose Mark this spot first.".into(),
                    48 if p.request.op == 55 && p.request.value == 12 => "No clear landing 8 m ahead. Face open ground away from traffic.".into(),
                    48 if p.request.op == 55 && p.request.value == 14 => "No safe landing near the objective. Try an open street nearby.".into(),
                    49 if p.request.op == 55 && p.request.value == 14 => "Your position or objective route changed. Jump cancelled.".into(),
                    64 if p.request.op == 55 && p.request.value == 14 => "No objective route ready. Use Map waypoint for your own pin.".into(),
                    90 if p.request.op == 55 && p.request.value == 15 => "Next objective armed for 2 min. Stop auto jump cancels it.".into(),
                    61 if p.request.op == 55 && p.request.value == 15 => "Map tracking unavailable. Use Current objective manually.".into(),
                    95 if p.request.op == 55 && matches!(p.request.value, 14 | 15) => "Cannot confirm the objective's level. Jump cancelled.".into(),
                    64 if p.request.op == 55 && p.request.value == 15 => "Current GPS route is unsettled. Wait and try again.".into(),
                    62 if p.request.op == 55 && p.request.value == 15 => "Stop auto jump first, then arm Next objective.".into(),
                    48 if p.request.op == 55 => "No clear landing found. Try a closer open street.".into(),
                    49 if p.request.op == 55 => "Character, position or waypoint changed. Jump cancelled.".into(),
                    50 if p.request.op == 55 && p.request.value == 10 => "Run-up saved for this session. Choose Go to run-up to retry.".into(),
                    50 if p.request.op == 55 => "Spot marked for this session. Choose Go to my pin to revisit.".into(),
                    51 if p.request.op == 55 => "Arrival unconfirmed. Check your position before trying again.".into(),
                    52 if p.request.op == 55 => "Already here. Your return point is unchanged.".into(),
                    53 if p.request.op == 55 => "Next marker armed for 2 min. Close F10, set a new marker and exit the map.".into(),
                    54 if p.request.op == 55 => "Every marker armed. Use Stop auto jump before marking a route.".into(),
                    55 if p.request.op == 55 => "Auto jump off. Map markers work normally.".into(),
                    56 if p.request.op == 55 => "Stop added. Set a new marker or choose Next stop.".into(),
                    57 if p.request.op == 55 => "Stops cleared. Your pin, run-up and Return are unchanged.".into(),
                    58 if p.request.op == 55 => "Queue full. Visit the next stop or clear your stops.".into(),
                    59 if p.request.op == 55 => "Queue a map stop first. Set a marker on a nearby street.".into(),
                    60 if p.request.op == 55 => "That marker is already last in your queue.".into(),
                    61 if p.request.op == 55 => "Map tracking unavailable. Use Map waypoint to jump manually.".into(),
                    62 if p.request.op == 55 => "Stop auto jump first, then try this action.".into(),
                    1 if p.request.op == 53 => format!("{} parked.", p.label),
                    64 if p.request.op == 54 => "Bike changed or occupied. Step off and try again.".into(),
                    1 if p.request.op == 54 => "Original bike restored. Session fit cleared.".into(),
                    38 if p.request.op == 53 => "Model or rendering support unavailable.".into(),
                    39 if matches!(p.request.op, 53 | 54) =>
                        "Bike handoff incomplete. Check the original before retrying.".into(),
                    39 => "Waiting for the original bike to return. Try again.".into(),
                    40 if p.request.op == 53 => "Restore the current bike before spawning another.".into(),
                    30 if p.request.op == 53 => "Move to open ground and try the bike again.".into(),
                    68 if p.request.op == 53 => "Bike not spawned. Look at clear, flat pavement 5 m ahead.".into(),
                    68 if p.request.op == 1 => "No open water here. Face deeper water from a low dock.".into(),
                    2 | 5 | 26 if matches!(p.request.op, 53 | 54) =>
                        "Check the matching Vice Visor bike plugin and game build.".into(),
                    1 if p.request.op == 23 && self.inspected.is_some() =>
                        "Scan complete. Refresh after changing vehicles or parts.".into(),
                    1 if p.request.op == 23 => "No scan returned. Check the story plugin.".into(),
                    1 if p.request.op == 22 => "Nitrous kit confirmed on this vehicle.".into(),
                    33 if p.request.op == 22 => "Kit incompatible. NOS Burst works separately.".into(),
                    34 if p.request.op == 22 => "Another boost part occupies this slot. Kept it.".into(),
                    35 if p.request.op == 22 => "Change unconfirmed. Use Check kit to read it again.".into(),
                    36 if p.request.op == 22 => "No nitrous kit detected on this vehicle.".into(),
                    37 if p.request.op == 22 => "Nitrous kit removed.".into(),
                    7 if p.request.op == 22 => "Driver or vehicle changed. Check the original ride.".into(),
                    2 if matches!(p.request.op, 22 | 23) => "Update ViceVisor.asi to match this build.".into(),
                    1 if p.request.op == 13 && p.request.value == 4 =>
                        "NOS Burst selected. Tap gas, release, then hold. F9 shows recharge.".into(),
                    1 if p.request.op == 13 && p.request.value == 6 =>
                        "10x power selected. NOS Burst is off.".into(),
                    1 if fan_ride && p.request.flags & 16 == 0 =>
                        "FAN-E parked stock. Board, then choose Vehicle > FAN-E 72V.".into(),
                    5 if fan_ride => "Update ViceVisor.asi to spawn the 72V scooter.".into(),
                    8 | 41 if fan_ride => "FAN-E seat unconfirmed. 72V off. Board and use Vehicle > FAN-E 72V.".into(),
                    42 if fan_ride => "FAN-E spawned stock. 72V unavailable on this build.".into(),
                    44 if fan_ride => "FAN-E spawned stock. Stop and use Vehicle > FAN-E 72V.".into(),
                    1 if fan_ride || (fan && p.request.value == FAN_ON) =>
                        "72V armed. Roll straight, then hold gas. Watch F9 for 72V PULL.".into(),
                    1 if fan => "72V off. Previous tune restored.".into(),
                    41 if fan => "Try Garage > FAN-E / 72V or Spawn > Vehicles > Bicycles & scooters.".into(),
                    42 if fan => "72V assist unavailable on this game build.".into(),
                    43 if fan => "72V already off. Power unchanged.".into(),
                    2 | 5 if fan => "Update ViceVisor.asi to use FAN-E 72V.".into(),
                    1 if p.request.op == 13 && p.request.value == BIKE_CVT_TUNE =>
                        if extra_manchez_rideable() { "Bike CVT armed. Assist to 120 mph or 135 on Ultra Bee, Ember MX or XE Pro R." }
                        else { "Bike CVT armed. Assist to 120 mph or 135 on the Ultra Bee." }.into(),
                    1 if p.request.op == 13 && p.request.value == EXTENDED_CVT_TUNE =>
                        if extra_manchez_rideable() { "Extended CVT armed. Assist to 150 mph or 165 on Ultra Bee, Ember MX or XE Pro R." }
                        else { "Extended CVT armed. Assist to 150 mph or 165 on the Ultra Bee." }.into(),
                    1 if p.request.op == 13 && p.request.value == RESET_CVT_TUNE =>
                        "Bike CVT off. Engine power reset to 1x.".into(),
                    1 if p.request.op == 13 && p.request.value == RESTORE_CVT_TUNE =>
                        "Bike CVT off. Current power tune kept.".into(),
                    43 if p.request.op == 13 && p.request.value == RESTORE_CVT_TUNE =>
                        "No active CVT on this bike. Power unchanged.".into(),
                    41 if bike_cvt =>
                        "Bike CVT needs a motorcycle from the catalog or a fitted e-moto.".into(),
                    42 if bike_cvt =>
                        "Bike CVT unavailable on this game build.".into(),
                    2 | 5 if bike_cvt =>
                        "Update ViceVisor.asi to use Bike CVT.".into(),
                    1 if p.request.op == 40 && p.sample.is_some() => "Vehicle scan complete.".into(),
                    1 if p.request.op == 40 => "No vehicle data. Update the story plugin.".into(),
                    _ if p.request.op == 41 && p.tires_skipped && can_continue =>
                        "Showroom ready. Some street tires could not be fitted.".into(),
                    29 if tire_warning => "Bike spawned. Street tires could not be fitted.".into(),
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
                    26 if p.request.op == 1 => "Parking check unavailable. Check the story plugin.".into(),
                    26 => "Scene controls unavailable. Check the story plugin.".into(),
                    30 if p.request.op == 1 => "No clear space. Move or change spawn direction.".into(),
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
                    31 | 32 if p.request.op == 38 =>
                        format!("{} / {} of 3 confirmed. Check inventory.", p.label, result - 30),
                    5 if p.request.op == 38 => "This set needs the matching ViceVisor.asi.".into(),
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
                    4 if p.request.op == 1 => "Step out and stand on foot before spawning a ride.".into(),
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
            if state != 1 && !(state == 3 && p.request.restore_only()) {
                self.work = None;
                self.message = "Player unavailable. Request cancelled.".into();
            } else {
                p.sent = true;
                if p.request.starts_guest_trial() {
                    self.guest_trial = GuestTrial::Armed;
                    self.return_lead = None;
                    self.life = None;
                    self.scene = None;
                }
                return p.request;
            }
        }
        Request::default()
    }
}

static LINK: LazyLock<Mutex<Link>> = LazyLock::new(|| Mutex::new(Link::default()));

pub(super) fn ensure_lead_editable() -> Result<(), &'static str> {
    let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    if link.work.as_ref().is_some_and(|p| p.request.starts_guest_trial()) {
        link.expire(Instant::now());
    }
    if link.lead_locked() {
        Err("Guest trial active. Choose Player > Return to lead.")
    } else {
        Ok(())
    }
}

fn mount_message(code: i32) -> &'static str {
    match code {
        1 => "Mounted the selected bike.",
        7 => "Mount cancelled. Stand on foot beside your bike.",
        8 => "Seat unconfirmed. Check the bike before retrying.",
        39 => "Bike visibility not restored. Check the bike first.",
        64 => "Bike or fit changed. Wait for an empty bike in view and confirm again.",
        65 => "Seat unavailable. Wait for an empty bike, then retry.",
        66 => "Use dry, level ground. Wait for both wheels to settle.",
        67 => "Walk closer to your bike. Stand within 6 m and try again.",
        _ => "Mount unavailable. Check the matching bike plugin.",
    }
}

impl Link {
    fn bike_result(&mut self, ticket: u32, now: Instant) -> Option<Result<(), &'static str>> {
        self.expire(now);
        if self.work.as_ref().is_some_and(|p| matches!(p.request.op, 53 | 54) && p.request.id == ticket) {
            return None;
        }
        let Some((id, code)) = self.bike_done.filter(|(id, _)| *id == ticket) else {
            return Some(Err("Bike request expired. Check the road before retrying."));
        };
        self.bike_done = None;
        debug_assert_eq!(ticket, id);
        Some(match code {
            1 => self.unavailable(now).map_or(Ok(()), Err),
            4 => Err("Get off your current ride first."),
            7 => Err("Player changed or game paused. Pick your bike again."),
            30 | 68 => Err("Look at clear, level pavement 5 m ahead and try again."),
            38 => Err("This model or its renderer is unavailable."),
            39 | 40 | 64 => Err("The last bike is busy. Get off and keep its seat clear."),
            2 | 5 | 26 => Err("Check the matching Vice Visor runner and plugin."),
            _ => Err("Bike unavailable. Move to open ground and try again."),
        })
    }

    fn cancel_bike(&mut self, ticket: u32) {
        // Once delivered a spawn may still park. Never chain a mount from
        // that completion if the player has left the menu.
        if self.work.as_ref().is_some_and(|p| !p.sent && matches!(p.request.op, 53 | 54) && p.request.id == ticket) {
            self.work = None;
        }
        if self.bike_done.is_some_and(|(id, _)| id == ticket) { self.bike_done = None; }
    }

    fn mount_result(&mut self, ticket: u32, now: Instant) -> Option<Result<(), &'static str>> {
        self.expire(now);
        if self.work.as_ref().is_some_and(|p| p.request.op == 56 && p.request.id == ticket) {
            return None;
        }
        if let Some((id, code)) = self.mount_done && id == ticket {
            self.mount_done = None;
            return Some(if code == 1 { Ok(()) } else { Err(mount_message(code)) });
        }
        Some(Err("No mount confirmation. Check your rider before retrying."))
    }

    fn cancel_mount(&mut self, ticket: u32) {
        if self.work.as_ref().is_some_and(|p| !p.sent && p.request.op == 56 && p.request.id == ticket) {
            self.work = None;
        }
    }

    fn decline_mount(&mut self, ticket: u32) {
        if self.work.as_ref().is_some_and(|p| p.sent && p.request.op == 56 && p.request.id == ticket) {
            self.work = None;
            self.mount_done = Some((ticket, 64));
            self.message = mount_message(64).into();
        }
    }
}

pub(super) fn request_bike(bike: larp_gpu::emoto::Bike) -> Result<u32, &'static str> {
    let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    let request = Request { op: 53, value: bike.model(), flags: bike as u32, ..Request::default() };
    link.submit(request, None, bike.label(), Instant::now())?;
    Ok(link.next)
}

pub(super) fn release_bike(bike: larp_gpu::emoto::Bike, generation: u32) -> Result<u32, &'static str> {
    let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    let now = Instant::now();
    if generation == 0 { return Err("No bike to switch."); }
    if let Some(why) = link.unavailable(now) { return Err(why); }
    let request = Request { op: 54, value: u64::from(generation), flags: bike as u32, ..Request::default() };
    link.submit(request, None, bike.label(), now)?;
    Ok(link.next)
}

pub(super) fn bike_result(ticket: u32) -> Option<Result<(), &'static str>> {
    LINK.lock().unwrap_or_else(|e| e.into_inner()).bike_result(ticket, Instant::now())
}

pub(super) fn cancel_bike(ticket: u32) {
    LINK.lock().unwrap_or_else(|e| e.into_inner()).cancel_bike(ticket);
}

pub(super) fn request_mount(bike: larp_gpu::emoto::Bike, generation: u32) -> Result<u32, &'static str> {
    if larp_gpu::emoto::mount_generation(bike) != Some(generation) {
        return Err(mount_message(64));
    }
    let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    let request = Request { op: 56, value: u64::from(generation), flags: bike as u32, ..Request::default() };
    link.submit(request, None, bike.label(), Instant::now())?;
    Ok(link.next)
}

pub(super) fn mount_result(ticket: u32) -> Option<Result<(), &'static str>> {
    LINK.lock().unwrap_or_else(|e| e.into_inner()).mount_result(ticket, Instant::now())
}

pub(super) fn cancel_mount(ticket: u32) {
    LINK.lock().unwrap_or_else(|e| e.into_inner()).cancel_mount(ticket);
}
static TRAVEL: AtomicU32 = AtomicU32::new(0);

pub(super) fn travel_status() -> (u32, u32) {
    let bits = TRAVEL.load(Ordering::Relaxed);
    (bits >> 8, bits & 255)
}

pub(super) fn objective_gps() -> Option<ObjectiveGps> {
    LINK.lock().unwrap_or_else(|e| e.into_inner()).objective_gps(Instant::now())
}

/// Called on state changes and while explicitly armed. No game memory or
/// addresses cross this channel. The story thread owns all landing checks.
pub fn travel_event(mode: u32, stops: u32, outcome: i32) -> u64 {
    // The preview has no effect on map visits, queue state or receipts.
    if mode == GPS_PREVIEW {
        return LINK.lock().unwrap_or_else(|e| e.into_inner()).gps_event(stops, outcome, Instant::now());
    }
    // TPH1 is an optional reason for result 44 (teleport.hpp). This call
    // carries request ID and hint, never changes mode, queue or map visit.
    if mode == 0x5450_4831 {
        LINK.lock().unwrap_or_else(|e| e.into_inner()).record_travel_hint(stops, outcome);
        return 0;
    }
    if mode > 3 || stops > 8 { return 0; }
    let bits = (mode << 8) | stops;
    let previous = TRAVEL.swap(bits, Ordering::Relaxed);
    if previous != bits || outcome != 0 {
        if outcome != 0 {
            let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
            let hint = link.take_travel_hint(0, outcome);
            if link.work.is_none() {
                link.message = if let Some(message) = hint {
                    message.into()
                } else if previous >> 8 == 3 {
                    match outcome {
                        1 => "Near the next objective. Return takes you back.",
                        44 => "Objective skipped. Stand still on foot outdoors in free roam.",
                        48 => "No clear landing near the next objective. Jump cancelled.",
                        49 => "Focus, map or GPS route changed. Objective jump cancelled.",
                        51 => "Arrival unconfirmed. Check your position.",
                        52 => "Already near the next objective. Return is unchanged.",
                        63 => "Next objective expired. Arm it again when ready.",
                        95 => "Cannot confirm the objective's level. Jump cancelled.",
                        _ => "Objective jump stopped. Check the route before trying again.",
                    }.into()
                } else { match outcome {
                    1 => "New marker reached. Return takes you back.",
                    48 => "No clear landing near that marker. Try a closer street.",
                    51 => "Check your location. Arrival could not be verified.",
                    52 => "Already at the new marker. Return is unchanged.",
                    63 => "Auto jump off. Arm it again when ready.",
                    _ => "Skipped this marker. Stand still outdoors on foot.",
                }.into() };
            }
        }
        STATUS_CHANGED.store(true, Ordering::Relaxed);
    }
    if mode == 0 || !crate::modules::gameinput::travel_focused() { return 0; }
    // The story thread can be waiting on collision streaming. Do not
    // finish a jump while a cancellation is queued for its next poll.
    if mode == 3 && LINK.lock().unwrap_or_else(|e| e.into_inner()).work.as_ref()
        .is_some_and(|w| w.request.op == 55 && w.request.value == 6) {
        return 0;
    }
    crate::mouselook::travel_map_visit()
}
static STATUS_CHANGED: AtomicBool = AtomicBool::new(false);

impl Link {
    fn bike_requested(&self, id: u32, bike: larp_gpu::emoto::Bike, now: Instant) -> bool {
        self.work.as_ref().is_some_and(|p| {
            let r = p.request;
            p.sent && now.saturating_duration_since(p.since) <= LIMIT && r.op == 53
                && r.id == id && r.value == bike.model() && r.flags == bike as u32 && r.reserved == 0
        })
    }
}

/// Only the outstanding F10 request can start a new visual binding.
/// Do not keep this lock across a draw, native call, or GPU resource upload.
pub fn bike_requested(id: u32, bike: larp_gpu::emoto::Bike) -> bool {
    LINK.lock().unwrap_or_else(|e| e.into_inner()).bike_requested(id, bike, Instant::now())
}

/// Wake an open panel on delivery or completion instead of waiting for the
/// next 250 ms refresh. Only the menu thread touches the panel itself.
pub(super) fn status_changed() -> bool {
    STATUS_CHANGED.swap(false, Ordering::Relaxed)
}

/// Called by the matching optional Vice Visor plugin, once per script tick.
pub fn poll(state: u32, done: u32, result: i32) -> Request {
    let request = LINK.lock()
        .unwrap_or_else(|e| e.into_inner())
        .exchange(state, done, result, Instant::now());
    if done != 0 || request.id != 0 {
        STATUS_CHANGED.store(true, Ordering::Relaxed);
    }
    // Drop the mailbox lock before checking a live renderer. An older,
    // replaced, hidden or moving preview cannot authorize a seat request.
    if request.op == 56 && !larp_gpu::emoto::Bike::from_id(request.flags).is_some_and(|bike| {
        u32::try_from(request.value).is_ok_and(|generation| larp_gpu::emoto::approve_mount(bike, generation))
    }) {
        LINK.lock().unwrap_or_else(|e| e.into_inner()).decline_mount(request.id);
        return Request::default();
    }
    request
}

/// Called only by plugins that can report the live toggle.
pub fn publish_protection(god: u32) {
    let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    link.protection = (god <= 1).then(|| (Instant::now(), god == 1));
}

pub fn publish_scene(bays: u32, live: u32, pending: u32) {
    LINK.lock().unwrap_or_else(|e| e.into_inner())
        .publish_scene(bays, live, pending, Instant::now());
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
    life_observation().map(|(_, site)| site)
}

// This channel can only suggest a compass direction. Never let a reading
// across a wall stand in for the player's actual position or indoor signal.
static ROOM: AtomicU32 = AtomicU32::new(0);
const HINTS: [&str; 8] = [
    "Possible room N   /   Look for an open door",
    "Possible room NE   /   Look for an open door",
    "Possible room E   /   Look for an open door",
    "Possible room SE   /   Look for an open door",
    "Possible room S   /   Look for an open door",
    "Possible room SW   /   Look for an open door",
    "Possible room W   /   Look for an open door",
    "Possible room NW   /   Look for an open door",
];

fn room_signal(cell: &AtomicU32, value: u32) -> u32 {
    if (1..=9).contains(&value) {
        // A late report must never re-enable scouting after a tour ends.
        let _ = cell.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |old| {
            (old != 0).then_some(value)
        });
    }
    cell.load(Ordering::Relaxed)
}

pub fn room_hint(value: u32) -> u32 {
    room_signal(&ROOM, value)
}

pub(super) fn scout_room(active: bool) -> Option<&'static str> {
    let old = ROOM.load(Ordering::Relaxed);
    if active != (old != 0) {
        ROOM.store(u32::from(active), Ordering::Relaxed);
        return None;
    }
    HINTS.get(old.checked_sub(2)? as usize).copied()
}

#[test]
fn room_advice_cannot_start_a_tour_or_accept_bad_directions() {
    let cell = AtomicU32::new(0);
    assert_eq!(room_signal(&cell, 6), 0);
    cell.store(1, Ordering::Relaxed);
    assert_eq!(room_signal(&cell, 2), 2);
    assert_eq!(room_signal(&cell, 0), 2);
    assert_eq!(room_signal(&cell, 10), 2);
    assert_eq!(room_signal(&cell, 9), 9);
    assert_eq!(room_signal(&cell, 1), 1);
}

// Repeated input polls can see the same location. A doorway crossing needs
// distinct reports from the game, not multiple reads of one cached sample.
pub(super) fn life_observation() -> Option<(Instant, LifeSite)> {
    let link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    let site = link.life_site(Instant::now())?;
    Some((link.life?.0, site))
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

impl Link {
    fn inspect(&mut self, id: u32, key: u64, tune: u32, slot: u32, part: u32) -> bool {
        let Some(p) = self.work.as_mut() else { return false };
        if !p.sent || p.request.op != 23 || p.request.id != id || key == 0 || tune > 7 {
            return false;
        }
        if let Some(scan) = p.inspection.as_mut() {
            if (key, tune) != (scan.key, scan.tune) || matches!(part, 0 | u32::MAX) || scan.parts.len() >= 512 {
                return false;
            }
            scan.parts.push((slot, part));
        } else {
            if (slot, part) != (0, 0) { return false; }
            p.inspection = Some(Inspection { key, tune, parts: Vec::new() });
        }
        true
    }
}

pub fn inspect(id: u32, key: u64, tune: u32, slot: u32, part: u32) -> bool {
    let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    link.expire(Instant::now());
    link.inspect(id, key, tune, slot, part)
}

pub(super) fn take_inspection() -> Option<Inspection> {
    LINK.lock().unwrap_or_else(|e| e.into_inner()).inspected.take()
}

pub(super) fn take_capture() -> Option<(u64, u32)> {
    LINK.lock()
        .unwrap_or_else(|e| e.into_inner())
        .captured
        .take()
}

pub(super) fn recent() -> Option<(u64, u32)> {
    LINK.lock().unwrap_or_else(|e| e.into_inner()).recent.map(|(r, _)| (r.value, r.reserved))
}

pub(super) fn recent_models() -> [(u32, u64); 10] {
    LINK.lock().unwrap_or_else(|e| e.into_inner()).recent_models
}

pub(super) fn submit_model(
    kind: u32,
    value: u64,
    flags: u32,
    label: &'static str,
) -> Result<(), &'static str> {
    LINK.lock().unwrap_or_else(|e| e.into_inner())
        .submit_model(kind, value, flags, label, Instant::now())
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

pub(super) fn check_partner() -> Result<u32, &'static str> {
    let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    let now = Instant::now();
    link.expire(now);
    if link.work.is_some() { return Err("Wait for the current action to finish."); }
    link.partner_ready = None;
    link.submit(Request { op: PARTNER, ..Request::default() }, None, "Switch character", now)?;
    Ok(link.next)
}

// Only a fresh, matching reply from this foreground free-roam check can
// permit the partner gesture. None means the plugin is still checking.
pub(super) fn partner_ready(id: u32, now: Instant) -> Option<bool> {
    let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    link.expire(now);
    if link.work.as_ref().is_some_and(|w| w.request.id == id && w.request.op == PARTNER) {
        return None;
    }
    Some(link.next == id && link.state == 1 && link.partner_ready.is_some_and(|(ticket, at)|
        ticket == id && now.saturating_duration_since(at) < Duration::from_millis(600)))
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

pub(super) fn submit_guest_trial(
    value: u64,
    label: &'static str,
    mandy_active: bool,
) -> Result<(), &'static str> {
    let request = Request { op: CAST_PREVIEW, value, ..Request::default() };
    let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    link.submit(request, None, label, Instant::now())?;
    if let Some(work) = link.work.as_mut() {
        work.mandy_active = mandy_active;
    }
    Ok(())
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

pub(super) fn cast_return_label() -> String {
    LINK.lock().unwrap_or_else(|e| e.into_inner()).cast_return_label(Instant::now())
}

pub(super) fn status() -> String {
    let now = Instant::now();
    let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    link.expire(now);
    if let Some(p) = &link.work {
        if p.request.op == 1 {
            return vehicle_progress(p, now);
        }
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

fn vehicle_progress(p: &Pending, now: Instant) -> String {
    if !p.sent {
        return format!("Queued / {}", p.label);
    }
    let seconds = now.saturating_duration_since(p.since).as_secs();
    if seconds >= 2 {
        format!("Loading {} / {seconds}s / No need to retry", p.label)
    } else {
        format!("Loading {}...", p.label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_models_require_a_matching_live_spawn_success() {
        let now = Instant::now();
        let mut link = Link::default();
        link.exchange(1, 0, 0, now);
        // Regular requests (Garage, Life, etc.) may use the same operation
        // and key. A duplicate Spawn press must not relabel a pending ride.
        let car = Request { op: 1, value: 42, ..Request::default() };
        link.submit(car, None, "Garage", now).unwrap();
        link.submit_model(1, 42, 0, "Car", now).unwrap();
        let sent = link.exchange(1, 0, 0, now);
        link.exchange(1, sent.id, 1, now);
        assert_eq!(link.recent.unwrap().0.value, 42);
        assert_eq!(link.recent_models, [(0, 0); 10]);
        for (kind, state, result) in [(1, 1, 30), (1, 1, 8), (2, 1, 11), (3, 3, 1)] {
            link.submit_model(kind, 50, 0, "Model", now).unwrap();
            let sent = link.exchange(1, 0, 0, now);
            assert_ne!(sent.id, 0);
            link.exchange(state, sent.id, result, now);
            link.exchange(1, 0, 0, now);
            assert_eq!(link.recent_models, [(0, 0); 10]);
        }
        link.submit_model(4, 84, 0, "Wildlife", now).unwrap();
        let sent = link.exchange(1, 0, 0, now);
        assert_eq!(sent.op, 2);
        link.exchange(1, sent.id + 1, 1, now);
        assert_eq!(link.recent_models, [(0, 0); 10]);
        link.exchange(1, sent.id, 1, now + LIMIT + Duration::from_millis(1));
        assert_eq!(link.recent_models, [(0, 0); 10]);
    }

    #[test]
    fn recent_models_keep_ten_unique_picks_newest_first() {
        let now = Instant::now();
        let mut link = Link::default();
        link.exchange(1, 0, 0, now);
        let spawn = |link: &mut Link, kind, key| {
            link.submit_model(kind, key, 0, "Model", now).unwrap();
            let sent = link.exchange(1, 0, 0, now);
            assert_ne!(sent.id, 0);
            assert_eq!(sent.op, if kind == 4 { 2 } else { kind });
            link.exchange(1, sent.id, 1, now);
        };
        for key in 1..=11 {
            spawn(&mut link, 1 + (key as u32 % 4), key);
        }
        assert_eq!(link.recent_models.map(|m| m.1), [11, 10, 9, 8, 7, 6, 5, 4, 3, 2]);
        spawn(&mut link, 4, 7);
        assert_eq!(link.recent_models[0], (4, 7));
        assert_eq!(link.recent_models.map(|m| m.1), [7, 11, 10, 9, 8, 6, 5, 4, 3, 2]);
    }

    #[test]
    fn only_cast_return_works_through_a_transition_and_start_expires() {
        let now = Instant::now();
        let mut link = Link::default();
        let back = Request { op: CAST_PREVIEW, ..Request::default() };
        let start = Request { value: 1, ..back };
        link.exchange(3, 0, 0, now);
        assert!(link.submit(start, None, "Trial", now).is_err());
        assert!(link.submit(Request { flags: 1, ..back }, None, "Return", now).is_err());
        link.submit(back, None, "Return", now).unwrap();
        let late = now + Duration::from_millis(450);
        let sent = link.exchange(3, 0, 0, late);
        assert_eq!((sent.op, sent.value), (61, 0));
        link.exchange(1, sent.id, 1, late);
        assert!(link.message.contains("original story lead"));
        link.submit(start, None, "Trial", late).unwrap();
        assert!(link.lead_locked());
        assert_eq!(link.exchange(1, 0, 0, late + Duration::from_millis(400)).id, 0);
        assert!(link.work.is_none() && !link.lead_locked());
    }

    #[test]
    fn objective_preview_needs_recent_demand_and_never_replays_a_destination() {
        let mut link = Link::default();
        let now = Instant::now();
        assert_eq!(link.objective_gps(now), None);
        link.exchange(1, 0, 0, now);
        assert_eq!(link.gps_event(0, 0, now), 0);
        link.gps_event(8, 80, now);
        assert_eq!(link.objective_gps(now), None);
        assert_eq!(link.gps_event(0, 0, now), 1);
        for (state, meters, expected) in [
            (1, 0, ObjectiveGps::Unavailable), (2, 0, ObjectiveGps::OnFoot),
            (3, 0, ObjectiveGps::Absent), (4, 0, ObjectiveGps::Pending),
            (5, 0, ObjectiveGps::Hidden), (6, 0, ObjectiveGps::Incomplete),
            (7, 0, ObjectiveGps::NoLevel), (9, 0, ObjectiveGps::Vehicle(0)),
            (9, 300_000, ObjectiveGps::Vehicle(300_000)), (8, 125, ObjectiveGps::Found(125)),
        ] {
            assert_eq!(link.gps_event(state, meters, now), 0);
            assert_eq!(link.objective_gps(now), Some(expected));
        }
        for (state, meters) in [(0, 1), (3, 1), (8, -1), (8, 300_001), (9, -1), (9, 300_001), (10, 0)] {
            assert_eq!(link.gps_event(state, meters, now), 0);
            assert_eq!(link.objective_gps(now), Some(ObjectiveGps::Found(125)));
        }
        let later = now + Duration::from_millis(1001);
        assert_eq!(link.gps_event(0, 0, later), 0);
        assert_eq!(link.objective_gps(later), None);
        link.gps_event(8, 45, later);
        link.exchange(3, 0, 0, later);
        link.exchange(1, 0, 0, later);
        assert_eq!(link.objective_gps(later), None);
        assert!(link.work.is_none() && link.travel_hint.is_none());
    }

    #[test]
    fn travel_refusal_hint_only_explains_its_own_result_44() {
        let now = Instant::now();
        let mut link = Link::default();
        link.exchange(1, 0, 0, now);
        let request = Request { op: 55, value: 14, ..Request::default() };
        for (reason, phrase) in [
            (1, "Gameplay camera"), (2, "indoors"), (3, "unconfirmed"),
            (99, "Stand still"), (0, "Stand still"),
        ] {
            link.submit(request, None, "Current objective", now).unwrap();
            let id = link.exchange(1, 0, 0, now).id;
            link.record_travel_hint(id + 1, 1);
            link.record_travel_hint(0, 2);
            assert!(link.travel_hint.is_none());
            if reason != 0 { link.record_travel_hint(id, reason); }
            link.exchange(1, id, 44, now);
            assert!(link.message.contains(phrase));
            assert!(link.travel_hint.is_none());
        }
        link.submit(request, None, "Current objective", now).unwrap();
        let id = link.exchange(1, 0, 0, now).id;
        link.record_travel_hint(id, 2);
        link.exchange(1, id, 64, now);
        assert!(link.message.contains("No objective") && link.travel_hint.is_none());
        link.record_travel_hint(0, 2);
        assert!(link.take_travel_hint(0, 44).unwrap().contains("indoors"));
        assert_eq!(link.take_travel_hint(0, 44), None);
        link.record_travel_hint(0, 1);
        assert_eq!(link.take_travel_hint(0, 49), None);
        assert_eq!(link.take_travel_hint(0, 44), None);
    }

    #[test]
    fn named_guest_requires_matching_slot_and_authoritative_return() {
        let now = Instant::now();
        let start = Request { op: CAST_PREVIEW, value: 0x102, ..Request::default() };
        assert_eq!(start.named_guest(), Some("Raul"));
        for value in [0, 1, 0x100, 0x121, u64::MAX] {
            assert_eq!(Request { value, ..start }.named_guest(), None);
        }
        for code in [1, 0x03000103, 0x03000002, 0x03000302, 0x02000102, -1] {
            assert_eq!(start.confirmed_pair(code, false), None);
            assert_eq!(start.confirmed_pair(code, true), None);
        }
        assert_eq!(start.confirmed_pair(0x03000202, false), Some(("Raul", "Lucia")));
        assert_eq!(start.confirmed_pair(0x03000202, true), Some(("Raul", "Mandy")));
        assert_eq!(start.confirmed_pair(0x03000102, true), Some(("Raul", "Jason")));
        let mut link = Link::default();
        link.exchange(1, 0, 0, now);
        link.submit(start, None, "Raul", now).unwrap();
        let late = now + Duration::from_millis(400);
        assert_eq!(link.exchange(1, 0, 0, late).id, 0);
        assert!(!link.lead_locked());
        link.submit(start, None, "Raul", late).unwrap();
        let id = link.exchange(1, 0, 0, late).id;
        assert_ne!(id, 0);
        let ready = late + Duration::from_secs(3);
        link.exchange(1, id, 0x03000102, ready);
        assert_eq!(link.return_lead, Some("Jason"));
        assert!(link.message.contains("Raul") && link.message.contains("Jason"));
        assert!(link.submit(start, None, "Raul", ready).is_err());
        let later = ready + Duration::from_secs(16);
        link.exchange(1, 0, 0, later);
        link.publish_scene(1, 0, 0, later);
        assert!(link.lead_locked() && link.return_lead.is_some());
        link.publish_life([1., 2., 3.], 1, 0, later);
        assert!(!link.lead_locked() && link.return_lead.is_none());
        assert!(link.message.contains("ended") && link.message.contains("Jason"));
    }

    #[test]
    fn guest_trial_requires_a_fresh_normal_tick_for_automatic_return() {
        let now = Instant::now();
        let mut link = Link::default();
        let at = [5., 6., 7.];
        let normal = |link: &mut Link, now| {
            link.publish_scene(1, 0, 0, now);
            link.publish_life(at, 1, 1, now);
        };
        let start = Request { op: CAST_PREVIEW, value: 1, ..Request::default() };
        assert_eq!(link.cast_return_label(now), "End guest trial");
        link.exchange(1, 0, 0, now);
        link.publish_scene(1, 0, 0, now);
        assert_eq!(link.cast_return_label(now), "End guest trial");
        link.publish_life(at, 1, 1, now);
        assert_eq!(link.cast_return_label(now), "No active trial");
        assert_eq!(link.cast_return_label(now + FRESH + Duration::from_secs(1)), "End guest trial");
        link.submit(start, None, "Trial", now).unwrap();
        assert_eq!(link.cast_return_label(now), "End guest trial");
        assert!(link.lead_locked());
        let ticket = link.exchange(1, 0, 0, now).id;
        assert!(link.life_site(now).is_none() && link.scene(now).is_none());
        normal(&mut link, now); // A start tick cannot be a normal reporting tick.
        assert!(link.lead_locked());
        link.exchange(1, ticket, 1, now);
        normal(&mut link, now); // Nor can the acknowledgement itself unlock.
        assert!(link.lead_locked());
        assert_eq!(link.cast_return_label(now), "End guest trial");

        let later = now + Duration::from_secs(20);
        link.exchange(1, 0, 0, later);
        normal(&mut link, now); // Earlier sample arriving after a newer poll.
        assert!(link.lead_locked());
        link.exchange(1, 0, 0, later);
        link.publish_life(at, 1, 0, later); // No scene for this tick.
        assert!(link.lead_locked());
        link.exchange(1, 0, 0, later);
        link.publish_scene(1, 0, 0, later);
        link.exchange(1, 0, 0, later);
        link.publish_life(at, 1, 0, later); // Split across two polls.
        assert!(link.lead_locked());
        link.exchange(1, 0, 0, later);
        link.publish_scene(1, 5, 2, later);
        link.publish_life(at, 1, 1, later);
        assert!(link.lead_locked());
        for (position, mode, site) in [([f32::NAN; 3], 1, 1), (at, 0, 0), (at, 1, 9)] {
            link.exchange(1, 0, 0, later);
            link.publish_scene(1, 0, 0, later);
            link.publish_life(position, mode, site, later);
            link.publish_life(at, 1, 1, later);
            assert!(link.lead_locked() && link.life_site(later).is_none());
        }
        link.exchange(3, 0, 0, later);
        normal(&mut link, later);
        assert!(link.lead_locked());
        link.exchange(1, 0, 0, later);
        normal(&mut link, later + FRESH + Duration::from_millis(1));
        assert!(link.lead_locked());
        let fresh = later + Duration::from_secs(4);
        link.exchange(1, 0, 0, fresh);
        normal(&mut link, fresh);
        assert!(!link.lead_locked() && link.life_site(fresh).is_some());
        assert_eq!(link.cast_return_label(fresh), "No active trial");
    }

    #[test]
    fn guest_status_accepts_only_known_ids_and_sensible_distances() {
        for (i, name) in GUESTS.iter().enumerate() {
            let report = 0x0200_003c | (((i + 1) as i32) << 8);
            assert_eq!(guest_report(0, report), format!("{name} / 60 m away"));
            assert!(guest_report(1, report).contains("unconfirmed"));
        }
        for value in [0x0200_0000, 0x0200_2100, 0x0200_013d, 0x0201_0100, -1] {
            assert!(guest_report(0, value).contains("unconfirmed"));
        }
        assert!(guest_report(2, 1).contains("wait"));
        assert!(guest_report(0, 82).contains("No nearby guest"));
        for action in 4..=15 {
            assert!(guest_report(action, 1).contains("Gesture requested"));
        }
        assert!(guest_report(16, 1).contains("unconfirmed"));
    }

    #[test]
    fn guest_trial_missing_start_reply_and_return_failures_stay_locked() {
        let now = Instant::now();
        let back = Request { op: CAST_PREVIEW, ..Request::default() };
        for success in [1, 86, 88] {
            let mut link = Link::default();
            link.exchange(1, 0, 0, now);
            link.submit(Request { value: 1, ..back }, None, "Trial", now).unwrap();
            let start = link.exchange(1, 0, 0, now).id;
            let late = now + Duration::from_secs(25);
            link.exchange(3, start, 1, late); // Stale start reply.
            assert!(link.work.is_none() && link.lead_locked());
            link.submit(back, None, "Return", late).unwrap();
            let first = link.exchange(3, 0, 0, late).id;
            link.exchange(3, first + 1, 1, late);
            assert!(link.lead_locked());
            link.exchange(3, first, 87, late);
            assert!(link.lead_locked());
            link.submit(back, None, "Return", late).unwrap();
            let second = link.exchange(3, 0, 0, late).id;
            link.exchange(3, second, success, late);
            assert!(!link.lead_locked());
        }
    }

    #[test]
    fn partner_reply_matches_the_exact_ticket_and_guest_streaming_can_finish() {
        let now = Instant::now();
        let mut link = Link::default();
        link.exchange(1, 0, 0, now);
        let req = Request { op: PARTNER, ..Request::default() };
        link.submit(req, None, "Partner", now).unwrap();
        let late = now + Duration::from_millis(355);
        assert_eq!(link.exchange(1, 0, 0, late).id, 0);
        link.submit(req, None, "Partner", late).unwrap();
        let id = link.exchange(1, 0, 0, late).id;
        assert_ne!(id, 0);
        link.exchange(1, id + 1, 1, late);
        assert_eq!(link.partner_ready, None);
        link.exchange(1, id, 1, late);
        assert_eq!(link.partner_ready, Some((id, late)));
        link.exchange(3, 0, 0, late);
        assert_eq!(link.partner_ready, None);
        link.exchange(1, 0, 0, late);
        let guest = Request { op: STORY_GUEST, value: 1, ..Request::default() };
        link.submit(guest, None, "Cal", late).unwrap();
        let invite = link.exchange(1, 0, 0, late).id;
        assert_ne!(invite, 0);
        let ready = late + Duration::from_secs(5);
        assert!(link.submit(req, None, "Partner", ready).is_err());
        link.exchange(1, invite, 1, ready);
        assert!(link.message.contains("Cal joined"));
    }

    #[test]
    fn player_reports_require_verified_stars_and_well_formed_stats() {
        assert!(player_report(WANTED, 1, 101).ends_with("1 star"));
        assert!(player_report(WANTED, 6, 103).contains("unconfirmed"));
        assert!(player_report(WANTED, 7, 100).contains("No wanted stars"));
        assert_eq!(player_report(PLAYER_STATS, 0, 0x0106_2564), "Health 100% / armor 37% / 6 stars");
        for invalid in [0x0000_0001, 0x0107_0000, 0x0104_ff65, 0x0104_6570, -1] {
            assert!(player_report(PLAYER_STATS, 0, invalid).contains("unavailable"));
        }
    }

    #[test]
    fn power_changes_expire_before_a_delayed_driver_poll() {
        let now = Instant::now();
        for value in [4, ROCKET_ON, ROCKET_OFF, ROCKET_STREET, ROCKET_GRIP, EXTENDED_CVT_TUNE] {
            let mut link = Link::default();
            link.exchange(1, 0, 0, now);
            let request = Request { op: 13, value, ..Request::default() };
            link.submit(request, None, "Power", now).unwrap();
            let later = now + Duration::from_millis(351);
            assert_eq!(link.exchange(1, 0, 0, later).id, 0);
            assert!(link.message.contains("expired") && link.work.is_none());
            link.submit(request, None, "Power", later).unwrap();
            let sent = link.exchange(1, 0, 0, later);
            assert_ne!(sent.id, 0);
            link.exchange(1, sent.id, 45, later);
            assert!(link.message.contains("Jets still armed"));
        }
    }

    #[test]
    fn story_cash_requires_fresh_delivery_and_never_infers_a_deposit() {
        let now = Instant::now();
        let mut link = Link::default();
        let cash = Request { op: STORY_CASH, ..Request::default() };
        assert!(link.submit(cash, None, "Cash", now).is_err());
        link.exchange(1, 0, 0, now);
        for (code, hint) in [
            (1, "Cash cheat ran"), (2, "matching"), (5, "matching"), (7, "cancelled"),
            (76, "unavailable"), (77, "Repeat blocked"), (0, "unconfirmed"),
        ] {
            link.submit(cash, None, "Cash", now).unwrap();
            let sent = link.exchange(1, 0, 0, now);
            assert_eq!((sent.op, sent.value, sent.flags, sent.reserved), (58, 0, 0, 0));
            assert!(link.submit(cash, None, "Cash", now).is_err());
            assert_eq!(link.exchange(1, sent.id + 1, code, now).id, 0);
            assert!(link.work.is_some() && link.message.is_empty());
            assert_eq!(link.exchange(1, sent.id, code, now).id, 0);
            assert!(link.message.contains(hint) && link.message.len() <= 74);
            assert!(!link.message.contains('$'));
            assert!(link.work.is_none());
        }
        link.submit(cash, None, "Cash", now).unwrap();
        let later = now + Duration::from_millis(351);
        assert_eq!(link.exchange(1, 0, 0, later).id, 0);
        assert!(link.work.is_none() && link.message.contains("expired"));
        link.submit(cash, None, "Cash", later).unwrap();
        let sent = link.exchange(1, 0, 0, later);
        assert_eq!(link.exchange(1, sent.id, 1, later + FRESH + Duration::from_millis(1)).id, 0);
        assert!(link.work.is_none() && link.message.contains("Check story cash"));
    }

    #[test]
    fn clothing_replies_are_scoped_to_the_sent_clothing_request() {
        let now = Instant::now();
        let mut link = Link::default();
        link.exchange(1, 0, 0, now);
        for (code, hint) in [
            (1, "Game accepted"), (2, "unavailable"), (5, "Invalid"), (7, "Player unavailable"),
            (71, "Switch to Jason"), (72, "on foot"), (73, "No starting outfit"),
            (74, "refused"), (75, "Could not read"), (99, "unconfirmed"),
        ] {
            let request = Request { op: JASON_CLOTHES, value: 0xffff_ff01, ..Request::default() };
            link.submit(request, None, "Blue shirt", now).unwrap();
            let sent = link.exchange(1, 0, 0, now);
            assert_eq!((sent.op, sent.value, sent.flags, sent.reserved), (57, 0xffff_ff01, 0, 0));
            assert_eq!(link.exchange(1, sent.id + 1, code, now).id, 0);
            assert!(link.message.is_empty() && link.work.is_some());
            assert_eq!(link.exchange(1, sent.id, code, now).id, 0);
            assert!(link.message.contains(hint) && link.message.len() <= 74);
            if code == 1 {
                assert_eq!(link.message, "Game accepted Blue shirt. Check Jason's outfit.");
            }
        }
    }

    #[test]
    fn mix_checks_wait_for_the_exact_reply_and_never_fall_back_to_wearing() {
        let now = Instant::now();
        let mut link = Link::default();
        link.exchange(1, 0, 0, now);
        let check = Request {
            op: JASON_CLOTHES, value: 0x4A01_0D19, flags: CHECK_MIX, ..Request::default()
        };
        for (code, hint) in [
            (1, "on a copy"), (2, "unavailable"), (5, "Update ViceVisor.asi"),
            (7, "free play"), (39, "bike trial"), (71, "Switch to Jason"), (72, "on foot"),
            (75, "Could not copy"), (78, "Tops"), (79, "Bottoms"), (80, "Shoes"), (99, "unconfirmed"),
        ] {
            link.submit(check, None, "Check my mix", now).unwrap();
            let sent = link.exchange(1, 0, 0, now);
            assert_eq!((sent.op, sent.value, sent.flags, sent.reserved), (57, 0x4A01_0D19, 1, 0));
            assert_eq!(link.exchange(1, sent.id + 1, code, now).id, 0);
            assert!(link.message.is_empty() && link.work.is_some());
            assert!(link.submit(Request { flags: 0, ..check }, None, "Wear", now).is_err());
            assert_eq!(link.exchange(1, sent.id, code, now).id, 0);
            assert!(link.message.contains(hint) && link.message.len() <= 74);
            assert!(!link.message.contains("Game accepted") && link.work.is_none());
            assert_eq!(link.exchange(1, 0, 0, now).id, 0);
        }
    }

    #[test]
    fn exact_mount_is_single_use_and_requires_a_matching_reply() {
        let now = Instant::now();
        let mut link = Link::default();
        link.exchange(1, 0, 0, now);
        for (result, expected) in [(1, ""), (5, "plugin"), (7, "on foot"), (8, "unconfirmed"),
                                   (39, "visibility"), (64, "changed"), (65, "Seat unavailable"),
                                   (66, "dry"), (67, "Walk closer to your bike")] {
            let target = Request { op: 56, flags: 2, value: 90, ..Request::default() };
            link.submit(target, None, "Ultra Bee", now).unwrap();
            let ticket = link.next;
            assert!(link.submit(target, None, "Ultra Bee", now).is_err());
            assert!(link.mount_result(ticket, now).is_none());
            let r = link.exchange(1, 0, 0, now);
            assert_eq!((r.op, r.id, r.flags, r.value, r.reserved), (56, ticket, 2, 90, 0));
            link.cancel_mount(ticket); // already delivered
            assert_eq!(link.exchange(1, 90, 1, now).id, 0);
            assert!(link.mount_result(ticket, now).is_none());
            assert_eq!(link.exchange(1, ticket, result, now).id, 0);
            let got = link.mount_result(ticket, now).unwrap();
            if result == 1 { assert!(got.is_ok()); }
            else {
                let reason = got.unwrap_err();
                assert!(reason.contains(expected));
                if result == 66 { assert!(reason.contains("settle")); }
                if result == 67 { assert!(reason.contains("6 m")); }
            }
            assert!(link.mount_result(ticket, now).unwrap().is_err());
        }
        let request = Request { op: 56, value: 90, flags: 1, ..Request::default() };
        link.submit(request, None, "Light Bee X", now).unwrap();
        let first = link.next;
        link.cancel_mount(first);
        assert_eq!(link.exchange(1, 0, 0, now).id, 0);
        link.submit(request, None, "Light Bee X", now).unwrap();
        let current = link.exchange(1, 0, 0, now).id;
        link.decline_mount(first);
        assert!(link.mount_result(current, now).is_none());
        link.decline_mount(current);
        assert!(link.mount_result(current, now).unwrap().unwrap_err().contains("changed"));
        link.submit(request, None, "Light Bee X", now).unwrap();
        let later = now + Duration::from_millis(400);
        assert_eq!(link.exchange(1, 0, 0, later).id, 0);
        assert!(link.work.is_none());
    }

    #[test]
    fn editor_needs_a_single_launch_mode_and_complete_installation() {
        let root = std::env::temp_dir().join(format!("vv-editor-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        std::fs::create_dir_all(root.join("plugins/modmee_core")).unwrap();
        for file in ["xinput1_4.dll", "vise_core.dll", "plugins/modmee.asi",
                     "plugins/modmee_core/modmee_core.dll"] {
            assert_eq!(detect_editor(&root, false, true), EditorMode::Off);
            std::fs::write(root.join(file), b"fixture").unwrap();
        }
        assert_eq!(detect_editor(&root, false, true), EditorMode::Story);
        assert_eq!(detect_editor(&root, true, false), EditorMode::Studio);
        assert_eq!(detect_editor(&root, false, false), EditorMode::Off);
        assert_eq!(detect_editor(&root, true, true), EditorMode::Off);
        std::fs::remove_dir_all(root).unwrap();
    }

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
    fn showroom_keeps_going_after_a_tire_warning_only() {
        let mut link = Link::default();
        let now = Instant::now();
        link.exchange(1, 0, 0, now);
        link.scene = Some((now, 0, 0, 0));
        let bikes = [(1, 0x3e200005), (2, 0), (3, 0x1e200006)];
        for (first, last) in [(29, 1), (1, 29), (29, 29)] {
            showroom(&mut link, bikes, now).unwrap();
            let left = link.exchange(1, 0, 0, now);
            let middle = link.exchange(1, left.id, first, now);
            assert_eq!(middle.value, 2);
            let right = link.exchange(1, middle.id, 1, now);
            assert_eq!(right.value, 3);
            assert_eq!(link.exchange(1, right.id, last, now).id, 0);
            assert!(link.message.contains("street tires"));
        }
        showroom(&mut link, bikes, now).unwrap();
        let left = link.exchange(1, 0, 0, now);
        assert_eq!(link.exchange(1, left.id, 9, now).id, 0);
        assert!(link.message.contains("Lineup paused"));
        showroom(&mut link, bikes, now).unwrap();
        let left = link.exchange(1, 0, 0, now);
        let middle = link.exchange(1, left.id, 1, now);
        assert_eq!(link.exchange(1, middle.id, 29, now).id, 0);
        assert!(!link.message.contains("Showroom ready"));
    }
    #[test]
    fn weather_replies_distinguish_story_control_and_rejected_skies() {
        let now = Instant::now();
        for (value, result, text) in [
            (7, 71, "free roam"), (6, 72, "unconfirmed"), (7, 5, "unavailable"), (0, 1, "Automatic"),
        ] {
            let mut link = Link::default();
            link.exchange(1, 0, 0, now);
            link.submit(Request { op: 21, value, ..Request::default() }, None, "Weather", now).unwrap();
            let request = link.exchange(1, 0, 0, now);
            assert_ne!(request.id, 0);
            link.exchange(1, request.id, result, now);
            assert!(link.message.contains(text), "{}", link.message);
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
            (38, 31, "1 of 3 confirmed"),
            (38, 32, "2 of 3 confirmed"),
            (38, 5, "matching ViceVisor.asi"),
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
    fn fan_shortcut_never_queues_a_followup_tune() {
        let now = Instant::now();
        for (result, message) in [
            (1, "72V armed"), (5, "Update ViceVisor.asi"), (8, "seat unconfirmed"),
            (30, "No clear space"), (41, "72V off"), (42, "unavailable"), (44, "Stop"),
        ] {
            let mut link = Link::default();
            link.exchange(1, 0, 0, now);
            let ride = Request { op: 1, value: 0x8EA8_FC10_3C51_3F9A,
                flags: FAN_RIDE | 16, ..Request::default() };
            link.submit(ride, None, "FAN-E 72V", now).unwrap();
            let sent = link.exchange(1, 0, 0, now);
            assert_eq!((sent.op, sent.flags), (1, 48));
            assert_eq!(link.exchange(1, sent.id, result, now).id, 0);
            assert!(link.message.contains(message), "{}", link.message);
            assert!(link.work.is_none());
            if matches!(result, 1 | 8 | 41 | 42 | 44) {
                link.submit(ride, None, "FAN-E 72V", now).unwrap();
                assert_eq!(link.exchange(1, 0, 0, now).id, 0);
            }
        }
    }

    #[test]
    fn fan_e_never_retries_or_resets_an_unsupported_vehicle() {
        let mut link = Link::default();
        let now = Instant::now();
        assert_eq!(link.exchange(1, 0, 0, now).id, 0);
        for (value, result, message) in [
            (FAN_ON, 5, "Update ViceVisor.asi"),
            (FAN_ON, 41, "Bicycles & scooters"),
            (FAN_ON, 42, "unavailable"),
            (FAN_ON, 6, "driver"),
            (FAN_ON, 1, "72V armed"),
            (FAN_OFF, 1, "Previous tune restored"),
            (FAN_OFF, 43, "Power unchanged"),
        ] {
            link.submit(Request { op: 13, value, ..Request::default() }, None, "FAN-E", now).unwrap();
            let sent = link.exchange(1, 0, 0, now);
            assert_ne!(sent.id, 0);
            assert_eq!(link.exchange(1, sent.id, result, now).id, 0);
            assert!(link.message.contains(message), "{}", link.message);
            assert!(link.work.is_none());
        }
    }

    #[test]
    fn rocket_flight_rejects_missing_or_wrong_rides_without_retrying() {
        let mut link = Link::default();
        let now = Instant::now();
        assert_eq!(link.exchange(1, 0, 0, now).id, 0);
        for (value, result, message) in [
            (ROCKET_ON, 2, "Update ViceVisor.asi"),
            (ROCKET_ON, 3, "Boomazoom"),
            (ROCKET_ON, 5, "Update ViceVisor.asi"),
            (ROCKET_ON, 6, "driver"),
            (ROCKET_ON, 41, "Aisle 5 / NOS"),
            (ROCKET_ON, 42, "unavailable"),
            (ROCKET_ON, 44, "level ground"),
            (ROCKET_ON, 1, "65% throttle"),
            (ROCKET_STREET, 1, "Street jets ready"),
            (ROCKET_GRIP, 1, "traction assist"),
            (ROCKET_GRIP, 5, "Update ViceVisor.asi"),
            (ROCKET_STREET, 41, "Boomazoom"),
            (ROCKET_GRIP, 44, "all wheels"),
            (ROCKET_STREET, 46, "Cut flight jets first"),
            (ROCKET_ON, 46, "Road rockets off"),
            (ROCKET_OFF, 1, "Jets off"),
            (ROCKET_OFF, 43, "already off"),
        ] {
            link.submit(Request { op: 13, value, ..Request::default() }, None, "Rocket flight", now).unwrap();
            let sent = link.exchange(1, 0, 0, now);
            assert_ne!(sent.id, 0);
            assert_eq!(link.exchange(1, sent.id, result, now).id, 0);
            assert!(link.message.contains(message), "{}", link.message);
            assert!(link.work.is_none() && link.captured.is_none());
        }
    }

    #[test]
    fn bike_cvt_waits_for_story_and_never_retries_an_unsupported_tune() {
        let now = Instant::now();
        let mut link = Link::default();
        let request = Request { op: 13, value: BIKE_CVT_TUNE, ..Request::default() };
        assert!(link.submit(request, None, "Bike CVT", now).is_err());
        assert_eq!(link.exchange(1, 0, 0, now).id, 0);
        for (result, message) in [
            (5, "Update ViceVisor.asi"),
            (2, "Update ViceVisor.asi"),
            (41, "motorcycle"),
            (42, "unavailable"),
            (6, "driver"),
            (1, "Bike CVT armed"),
        ] {
            link.submit(request, None, "Bike CVT", now).unwrap();
            let sent = link.exchange(1, 0, 0, now);
            assert_ne!(sent.id, 0);
            assert_eq!((sent.op, sent.value, sent.flags, sent.reserved), (13, 7, 0, 0));
            assert_eq!(link.exchange(1, sent.id, result, now).id, 0);
            assert!(link.message.contains(message), "{}", link.message);
            assert!(link.work.is_none() && link.captured.is_none());
        }
    }

    #[test]
    fn restore_cvt_never_falls_back_to_a_power_reset() {
        let now = Instant::now();
        let mut link = Link::default();
        link.exchange(1, 0, 0, now);
        let request = Request { op: 13, value: RESTORE_CVT_TUNE, ..Request::default() };
        for (result, message) in [(5, "Update ViceVisor.asi"), (41, "motorcycle"), (43, "Power unchanged")] {
            link.submit(request, None, "Off / keep tune", now).unwrap();
            let sent = link.exchange(1, 0, 0, now);
            assert_eq!((sent.op, sent.value), (13, 0x100));
            assert_eq!(link.exchange(1, sent.id, result, now).id, 0);
            assert!(link.message.contains(message), "{}", link.message);
            assert!(link.work.is_none() && link.captured.is_none());
        }
    }

    #[test]
    fn inspection_is_bounded_acknowledged_and_never_a_garage_save() {
        let now = Instant::now();
        let mut link = Link::default();
        link.exchange(1, 0, 0, now);
        let request = Request { op: 23, ..Default::default() };
        link.submit(request, None, "Inspect", now).unwrap();
        assert!(!link.inspect(link.next, 42, 7, 0, 0));
        let id = link.exchange(1, 0, 0, now).id;
        assert!(!link.inspect(id, 42, 7, 5, 9));
        assert!(!link.inspect(id, 42, 8, 0, 0));
        assert!(link.inspect(id, 42, 7, 0, 0));
        assert!(!link.inspect(id, 42, 7, 0, 0));
        assert!(!link.inspect(id, 43, 7, 5, 9));
        assert!(!link.inspect(id, 42, 2, 5, 9));
        for part in 1..=512 {
            assert!(link.inspect(id, 42, 7, 5, part));
        }
        assert!(!link.inspect(id, 42, 7, 5, 513));
        assert!(link.inspected.is_none());
        link.exchange(1, id, 1, now);
        assert_eq!(link.inspected.as_ref().unwrap().parts.len(), 512);
        assert!(link.captured.is_none() && link.recent.is_none());
        link.submit(request, None, "Inspect", now).unwrap();
        let next = link.exchange(1, 0, 0, now).id;
        assert!(link.inspected.is_none());
        assert!(!link.inspect(id, 42, 7, 0, 0));
        assert!(link.inspect(next, 42, 7, 0, 0));
        link.exchange(1, next, 10, now);
        assert!(link.inspected.is_none());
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
        l.submit(r, None, "Car", now).unwrap();
        assert!(l.submit(Request { value: 2, ..r }, None, "Other", now).is_err());
        assert_eq!(vehicle_progress(l.work.as_ref().unwrap(), now), "Queued / Car");
        let cmd = l.exchange(1, 0, 0, now);
        assert_eq!(cmd.id, 1);
        assert!(vehicle_progress(l.work.as_ref().unwrap(), now).starts_with("Loading Car"));
        assert!(vehicle_progress(l.work.as_ref().unwrap(), now + FRESH).contains("2s"));
        assert_eq!((cmd.value, cmd.flags), (u64::MAX, 17));
        assert_ne!(cmd.id, 0);
        assert_eq!(l.exchange(1, 0, 0, now).id, 0);
        l.exchange(1, cmd.id + 1, 1, now);
        assert!(l.work.is_some());
        l.exchange(1, cmd.id, 1, now);
        assert_eq!(l.message, "Spawned Car");
        l.submit(r, None, "Car", now + Duration::from_millis(250)).unwrap();
        assert!(l.work.is_none());
        assert_eq!(l.next, cmd.id);
        assert_eq!(l.message, "Spawned Car");
        l.submit(r, None, "Car", now + REPEAT_GUARD).unwrap();
        assert!(l.work.is_some());
        assert_eq!(
            l.exchange(1, 0, 0, now + FRESH + Duration::from_secs(1)).id,
            0
        );
        assert!(l.work.is_none());
    }
    #[test]
    fn repeated_cars_only_debounce_after_actual_creation() {
        let now = Instant::now();
        let again = now + Duration::from_millis(266);
        let car = Request { op: 1, value: 7, reserved: 1 << 26, ..Request::default() };
        for result in [1, 8, 9, 29, 2, 4, 26, 30] {
            for retry in [car, Request { flags: 1, ..car }, Request { reserved: 0, ..car },
                          Request { value: 8, ..car }] {
                let mut link = Link::default();
                link.exchange(1, 0, 0, now);
                link.submit(car, None, "Bike", now).unwrap();
                let id = link.exchange(1, 0, 0, now).id;
                link.exchange(1, id, result, now);
                if result == 30 { assert!(link.message.contains("No clear space")); }
                if result == 4 { assert!(link.message.contains("Step out")); }
                let prior = link.message.clone();
                link.submit(retry, None, "Bike", again).unwrap();
                let ignored = matches!(result, 1 | 8 | 9 | 29)
                    && retry.value == 7 && retry.reserved != 0 && retry.flags == 0;
                assert_eq!(link.work.is_none(), ignored);
                if ignored { assert_eq!(link.message, prior); }
            }
        }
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
    fn direct_ride_needs_the_exact_success_once_and_cancels_queued_work() {
        let now = Instant::now();
        for op in [53,54] {
            for code in [1,4,7,38,39,40,64,68] {
                let mut l = Link::default();
                l.exchange(1, 0, 0, now);
                let r = Request { op, value: 71, flags: 2, ..Request::default() };
                l.submit(r, None, "Ultra Bee", now).unwrap();
                let ticket = l.next;
                l.cancel_bike(ticket);
                assert_eq!(l.exchange(1, 0, 0, now).id, 0);
                l.submit(r, None, "Ultra Bee", now).unwrap();
                let current = l.exchange(1, 0, 0, now).id;
                assert!(l.bike_result(current, now).is_none());
                assert_ne!(current, ticket);
                l.exchange(1, ticket, 1, now);
                assert!(l.bike_result(current, now).is_none());
                l.exchange(1, current, code, now);
                assert!(l.bike_result(ticket, now).unwrap().is_err());
                assert_eq!(l.bike_result(current, now).unwrap().is_ok(), code == 1);
                assert!(l.bike_result(current, now).unwrap().is_err());
            }
        }
    }

    #[test]
    fn shared_chassis_cannot_bind_to_each_others_bike_requests() {
        use larp_gpu::emoto::Bike;
        let now = Instant::now();
        for (selected, other) in [
            (Bike::Light, Bike::Volta), (Bike::Volta, Bike::Light),
            (Bike::Ultra, Bike::Ember), (Bike::Ember, Bike::Ultra),
            (Bike::Ultra, Bike::Arctic), (Bike::Arctic, Bike::Ultra),
            (Bike::Ember, Bike::Arctic), (Bike::Arctic, Bike::Ember),
        ] {
            assert_eq!(selected.model(), other.model());
            assert_ne!(selected as u32, other as u32);
            let mut link = Link::default();
            let spawn = Request {
                op: 53, flags: selected as u32, value: selected.model(), ..Request::default()
            };
            link.exchange(1, 0, 0, now);
            link.submit(spawn, None, selected.label(), now).unwrap();
            let id = link.exchange(1, 0, 0, now).id;
            assert!(link.bike_requested(id, selected, now));
            assert!(!link.bike_requested(id, other, now));
            link.exchange(1, id, 1, now);
            assert!(!link.bike_requested(id, selected, now));
            assert!(link.message.contains(&format!("{} parked", selected.label())));
        }
    }

    #[test]
    fn a_rejected_bike_surface_leaves_the_slot_free_to_retry() {
        use larp_gpu::emoto::Bike;
        let now = Instant::now();
        let mut link = Link::default();
        let spawn = Request { op: 53, flags: Bike::Ultra as u32, value: Bike::Ultra.model(), ..Request::default() };
        link.exchange(1, 0, 0, now);
        link.submit(spawn, None, "Ultra Bee", now).unwrap();
        let id = link.exchange(1, 0, 0, now).id;
        link.exchange(1, id, 68, now);
        assert!(link.message.contains("flat pavement"));
        assert!(!link.bike_requested(id, Bike::Ultra, now));
        assert!(link.submit(spawn, None, "Ultra Bee", now).is_err());
        link.submit(spawn, None, "Ultra Bee", now + REPEAT_GUARD).unwrap();
    }

    #[test]
    fn bike_binding_is_specific_to_one_outstanding_spawn_and_restore_requires_a_live_plugin() {
        use larp_gpu::emoto::Bike;
        let now = Instant::now();
        let mut l = Link::default();
        let spawn = Request {
            op: 53, flags: Bike::Light as u32, value: Bike::Light.model(), ..Request::default()
        };
        let release = Request { op: 54, ..Request::default() };
        l.exchange(1, 0, 0, now);
        l.submit(spawn, None, "Light Bee X", now).unwrap();
        assert!(!l.bike_requested(l.next, Bike::Light, now));
        let id = l.exchange(1, 0, 0, now).id;
        assert!(l.bike_requested(id, Bike::Light, now));
        assert!(!l.bike_requested(id + 1, Bike::Light, now));
        assert!(!l.bike_requested(id, Bike::Ultra, now));
        assert!(!l.bike_requested(id, Bike::Light, now + LIMIT + Duration::from_millis(1)));
        l.exchange(1, id, 1, now);
        assert!(l.message.contains("Light Bee X parked"));
        assert!(!l.bike_requested(id, Bike::Light, now));
        assert!(l.submit(spawn, None, "Light Bee X", now).is_err());
        let switch = Request { value: u64::from(id), ..release };
        assert!(l.submit(switch, None, "Switch", now).is_err());
        l.exchange(3, 0, 0, now);
        l.submit(release, None, "Restore", now).unwrap();
        let sent = l.exchange(3, 0, 0, now);
        assert_eq!(sent.op, 54);
        l.exchange(3, sent.id, 1, now);
        assert!(l.message.contains("restored"));
        let later = now + FRESH + Duration::from_millis(1);
        assert!(l.submit(release, None, "Restore", later).is_err());
        l.exchange(2, 0, 0, later);
        assert!(l.submit(release, None, "Restore", later).is_err());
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
