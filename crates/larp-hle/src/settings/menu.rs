//! The settings menu over the game: opened with F10 or a hold of Menu/Options, driven by a pad's
//! d-pad or left stick, A and B and the shoulders, or by the keyboard's
//! arrows, Enter, Escape, Tab and the page keys (`crate::modules::gameinput`
//! gives the buttons held at each of its polls). The menu takes the input
//! while open and through release of the closing press. Other held inputs
//! can delay handoff only briefly. Drawn by `larp_gpu::overlay`.

mod drive;
mod finder;
mod fov;
mod life;
mod partner;
pub(crate) use partner::Gesture;
mod quick;
mod prompts;
mod routes;
mod spawn;
mod street;

use std::time::{Duration, Instant};

use larp_game::settings::{Page, Target, When};
use larp_gpu::overlay::{self, Band, Panel, Row, Span, Tone, advisor};

use crate::modules::gameinput::{is_alt, mnk};
use crate::vehicle::AutoCenterMode;

use super::{Pick, QUEUED, State, file, save_choice, state};

/// The menu's actions, as bits of what is held.
pub const UP: u32 = 1;
pub const DOWN: u32 = 2;
pub const LEFT: u32 = 4;
pub const RIGHT: u32 = 8;
pub const CONFIRM: u32 = 0x10;
pub const BACK: u32 = 0x20;
pub const PREV_PAGE: u32 = 0x40;
pub const NEXT_PAGE: u32 = 0x80;
pub const TOGGLE: u32 = 0x100;
/// F7 switches the `first_person` option even when the menu is closed.
pub const FIRST_PERSON: u32 = 0x200;
/// Keep each host slot and the selected HID input distinct from Escape
/// until we compute navigation edges. Only the closing sources get a hold.
pub(crate) const PAD_BACK: u32 = 1 << 22;
pub(crate) const BACK_PADS: usize = 5;
pub(crate) const SCRIPT_BACK: u32 = PAD_BACK << BACK_PADS;
const BACK_SOURCES: u32 = BACK | SCRIPT_BACK | (((1 << BACK_PADS) - 1) * PAD_BACK);

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct BackPads {
    pub held: u32,
    pub ids: [u64; BACK_PADS],
    /// View + Menu held on one routed controller, before joining inputs.
    pub chord: bool,
}

const DIRECTIONS: u32 = UP | DOWN | LEFT | RIGHT;
/// A direction held repeats after this, then this often.
const REPEAT_AFTER: Duration = Duration::from_millis(350);
const REPEAT_EVERY: Duration = Duration::from_millis(90);
/// Bound the wait for neutral input after closing (#1078, @oVolkra's #1118).
const SWALLOW_MAX: Duration = Duration::from_secs(2);

const COLUMNS: u16 = 76;
/// Options shown at once; the list scrolls past them.
const VISIBLE: usize = 14;
const LABEL_AT: u16 = 2;
const VALUE_AT: u16 = 34;
const WHEN_AT: u16 = 60;
/// Rows of the selected option's description.
const ABOUT_ROWS: usize = 2;
/// Rows of when its change takes effect.
const EFFECT_ROWS: usize = 2;

const PICTURE_PAGE: usize = 0;
const HDR_FX_PAGE: usize = 1;
const UNTESTED_PAGE: usize = 2;
const CONTROLS_PAGE: usize = 3;
const DRIVE: usize = 4;
const ROUTES: usize = 5;
const SPAWN: usize = 6;
const GARAGE: usize = 7;
const RIDE: usize = 8;
const WORLD: usize = 9;
const PLAYER: usize = 10;
const LIFE: usize = 11;
const QUICK: usize = 12;
const PAGE_COUNT: usize = 13;
const PAGE_NAMES: [&str; PAGE_COUNT] = [
    "Perf", "HDR & FX", "Labs", "Controls", "Drive", "Bench", "Spawn",
    "Garage", "Vehicle", "World", "Player", "Life", "Favorites",
];
pub const GARAGE_KEY: u32 = 0x1_0000;
pub const RECALL_KEY: u32 = 0x2_0000;
pub const STUDIO_KEY: u32 = 0x4_0000;
pub(crate) const PAD_CLOSE: u32 = 0x8_0000;
pub(crate) const PAD_STATS: u32 = 0x10_0000;
pub(crate) const PAD_FOV: u32 = 0x20_0000;
pub const PIN: u32 = 0x400;
pub const QUICK_KEY: u32 = 0x800;
pub const ROUTE_KEY: u32 = 0x1000;
pub const SPAWN_KEY: u32 = 0x2000;
pub const PERFORMANCE_KEY: u32 = 0x4000;
pub const RAM_KEY: u32 = 0x8000;

// The per-controller closing bits must never turn a shortcut into Back.
const _: () = assert!(BACK_SOURCES & (PIN | QUICK_KEY | ROUTE_KEY | SPAWN_KEY | PERFORMANCE_KEY |
    RAM_KEY | GARAGE_KEY | RECALL_KEY | STUDIO_KEY | PAD_CLOSE | PAD_STATS | PAD_FOV) == 0);

const AIM_SENS_STEPS: &[f32] = &[
    0.0004, 0.0006, 0.0008, 0.0010, 0.0012, 0.0015, 0.0018, 0.0022, 0.0026, 0.0030, 0.0040, 0.0050,
    0.0060,
];

const STICK_SENS_STEPS: &[f32] = &[0.045, 0.075, 0.100, 0.135, 0.175, 0.220, 0.280, 0.350];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ControlRow {
    AimSensitivity,
    StickSensitivity,
    InvertY,
    SprintMode,
    KeyboardDriving,
    VehicleAutoCenter,
    NativeActions,
    WheelWeaponSwitch,
    AutoPadLayout,
    PromptStyle,
    AircraftBumperYaw,
    AircraftTenkeyless,
    Bind(usize),
    ResetDefaults,
}

fn control_rows() -> Vec<ControlRow> {
    let mut rows = vec![
        ControlRow::AimSensitivity,
        ControlRow::StickSensitivity,
        ControlRow::InvertY,
        ControlRow::SprintMode,
        ControlRow::KeyboardDriving,
        ControlRow::VehicleAutoCenter,
        ControlRow::NativeActions,
        ControlRow::WheelWeaponSwitch,
        ControlRow::AutoPadLayout,
        ControlRow::PromptStyle,
        ControlRow::AircraftBumperYaw,
        ControlRow::AircraftTenkeyless,
    ];
    for i in 0..mnk::CONTROLS.len() {
        rows.push(ControlRow::Bind(i));
    }
    rows.push(ControlRow::ResetDefaults);
    rows
}

#[cfg(test)]
pub(crate) fn first_binding_from_performance() -> (usize, usize) {
    let tabs = (CONTROLS_PAGE + PAGE_COUNT - PICTURE_PAGE) % PAGE_COUNT;
    let down = control_rows().iter()
        .position(|row| matches!(row, ControlRow::Bind(0)))
        .expect("Controls must expose the first keyboard binding");
    (tabs, down)
}

fn nearest_idx(steps: &[f32], cur: f32) -> usize {
    steps
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| (*a - cur).abs().total_cmp(&(*b - cur).abs()))
        .map_or(0, |(i, _)| i)
}

#[derive(Debug, Default)]
struct Rebind {
    control_idx: usize,
    /// Wait for the Enter/A press that started rebinding to be released first.
    wait_release: bool,
    /// A key already down when capture starts is not the player's next press.
    ignored: Vec<u8>,
    /// Bind a standalone Alt on release, once we know it wasn't Alt+Enter.
    pending_alt: Option<u8>,
}

impl Rebind {
    fn next_key(&mut self, raw_vks: &[u8]) -> Option<u8> {
        self.ignored.retain(|key| raw_vks.contains(key));
        if raw_vks.contains(&0x0D) && raw_vks.iter().copied().any(is_alt) {
            // Ignore both halves of the fullscreen shortcut until each lifts.
            self.pending_alt = None;
            for &vk in raw_vks {
                if (vk == 0x0D || is_alt(vk)) && !self.ignored.contains(&vk) {
                    self.ignored.push(vk);
                }
            }
        }
        let mut fresh = raw_vks.iter().copied().filter(|vk| *vk != 0 && !self.ignored.contains(vk));
        let key = fresh.clone().find(|&vk| !matches!(vk, 0x10..=0x12 | 0xA0..=0xA5)).or_else(|| fresh.next());
        if key.is_some_and(is_alt) {
            self.pending_alt = key;
            return None;
        }
        key.or_else(|| self.pending_alt.take())
    }
}

struct CloseHold {
    /// Only closing buttons held continuously since close can outlast the deadline.
    sources: u32,
    deadline: Instant,
}

#[derive(Default)]
pub(super) struct Menu {
    open: bool,
    partner: Option<partner::Switch>,
    finder: Option<finder::Finder>,
    find_pins: Vec<finder::Bookmark>,
    find_held: bool,
    replay_focus: Option<std::cell::RefCell<String>>,
    prompts: prompts::Device,
    page: usize,
    /// Per page: the option the cursor is on and the first one shown.
    cursor: [usize; PAGE_COUNT],
    top: [usize; PAGE_COUNT],
    /// While a value is being chosen: its index in the option's picks
    /// (0 the default on settings pages).
    edit: Option<usize>,
    /// Present only while the FOV row is visible on HDR & FX.
    slider: Option<fov::Slider>,
    /// While listening for a key or Mouse1..Mouse5 click to rebind.
    rebind: Option<Rebind>,
    /// What was held at the last poll.
    held: u32,
    back_ids: [u64; BACK_PADS],
    /// The direction repeating and when it repeats next.
    repeat: Option<(u32, Instant)>,
    swallow: Option<CloseHold>,
    /// A line for the next panel (status / feedback note).
    note: Option<String>,
    pins: quick::Pins,
    routes: routes::Routes,
    spawn: spawn::Browser,
    life: life::Life,
    street: street::Display,
    last_tick: Option<Instant>,
    sweep: Option<Instant>,
    frame: u8,
    previous_streets: Option<[Pick; 2]>,
    drive_return: Option<(usize, usize, usize)>,
    /// The advisor's generation the `Limiter:` row was drawn at
    /// (`larp_gpu::overlay::advisor::generation`).
    limiter_seen: u64,
}

/// Split `[picture]` only in F10. New settings stay on Picture unless routed here.
fn picture_page(key: &str) -> usize {
    match key {
        "hdr" | "hdr_peak_brightness" | "hdr_black_level" | "hdr_brightness" | "hdr_paper_white"
        | "gamma" | "first_person" | "first_person_fov" | "depth_of_field" | "vignette"
        | "aim_vignette" | "dark_edges" | "heat_haze" | "motion_blur" | "motion_blur_limit"
        | "motion_blur_scale" | "scaling_mode" | "taa" | "sync_interval" | "rain_fix"
        | "color_filter" | "panel_scale" | "panel_key" | "perf_alerts" => HDR_FX_PAGE,
        _ => PICTURE_PAGE,
    }
}

/// Visible option indices in the settings table's order.
fn on_page(s: &State, page: usize) -> Vec<usize> {
    if page == QUICK {
        return s.menu.pins.items.clone();
    }
    let neural = page == PICTURE_PAGE && s.opts.iter()
        .find(|o| o.def.target == Target::NeuralRendering)
        .is_some_and(|o| o.written().is_some_and(|v| v > 0.0));
    (0..s.opts.len())
        .filter(|&i| {
            let def = s.opts[i].def;
            if def.at_launch() || def.ini_only() || (!neural && def.key.starts_with("neural_rendering_")) {
                return false;
            }
            match def.page {
                Page::Picture => picture_page(def.key) == page,
                Page::Untested => page == UNTESTED_PAGE,
            }
        })
        .collect()
}

fn index(pick: Pick) -> usize {
    pick.map_or(0, |i| i + 1)
}

fn pick(index: usize) -> Pick {
    index.checked_sub(1)
}

/// Hide Native when the active profile, output or backend cannot use it.
/// Recheck on confirmation too, in case the backend changed while editing.
fn hidden(def: &larp_game::settings::Setting, index: usize) -> bool {
    matches!(def.target, Target::UpscalerScale)
        && pick(index).is_some_and(|i| def.choices[i].value == 1.0)
        && !larp_gpu::dlss::native_available()
}

/// The next choice from `from` by `step` (1 or `n - 1`) of `n`, past those
/// the menu leaves out.
fn step_choice(def: &larp_game::settings::Setting, from: usize, step: usize, n: usize) -> usize {
    let mut at = from;
    for _ in 0..n {
        at = (at + step) % n;
        if !hidden(def, at) {
            break;
        }
    }
    at
}

/// The menu's share of a poll of the input (without raw keyboard keys).
pub fn input(held: u32, anything: bool) -> bool {
    input_with_keys(held, anything, &[])
}

/// The menu's share of a poll of the input: `held` actions, `anything` pressed,
/// and `raw_vks` (currently held keyboard virtual keys for live key rebinding).
/// Returns true if the title is to get no input from this poll.
pub fn input_with_keys(held: u32, anything: bool, raw_vks: &[u8]) -> bool {
    input_devices(held, 0, false, anything, raw_vks)
}

/// Single-pad callers do not supply connection identities.
pub(crate) fn input_devices(keys: u32, pad: u32, ps: bool, anything: bool, raw_vks: &[u8]) -> bool {
    let pad = if pad & BACK != 0 { (pad & !BACK) | PAD_BACK } else { pad };
    input_with_pad_ids(keys, pad, ps, anything, raw_vks, [0; BACK_PADS]).0
}

/// Return full capture and the individual closing presses still hidden
/// from gameplay together, using the same poll and connection identities.
pub(crate) fn input_with_pad_ids(
    keys: u32, pad: u32, ps: bool, anything: bool, raw_vks: &[u8], ids: [u64; BACK_PADS],
) -> (bool, u32, Option<Gesture>) {
    let mut guard = state();
    let Some(s) = guard.as_mut() else {
        return (false, 0, None);
    };
    let stats = s.menu.open && pad & !s.menu.held & PAD_STATS != 0;
    let taken = poll_devices(s, keys, pad, ps, anything, raw_vks, ids);
    let gesture = partner::tick(s, taken, anything, Instant::now());
    // The street prompt never captures the controller or the performance shortcut.
    s.menu.street.refresh(&s.menu.life, s.menu.open, s.menu.prompts, s.menu.replay_focus.is_some());
    let closing = s.menu.swallow.as_ref().map_or(0, |hold| hold.sources);
    if stats && s.menu.open {
        drop(guard);
        overlay::perf::toggle();
    }
    (taken, closing, gesture)
}

/// A background window can still hear controllers. Keep the menu and any
/// outfit preview open, without taking a binding or repeating a direction.
pub(crate) fn suspend() -> bool {
    let mut guard = state();
    if let Some(s) = guard.as_mut() { s.menu.partner = None; }
    let Some(s) = guard.as_mut().filter(|s| s.menu.open) else { return false };
    suspend_menu(s);
    true
}

fn suspend_menu(s: &mut State) {
    s.menu.find_held = true;
    if let Some(search) = &mut s.menu.finder {
        search.suspend();
    }
    if spawn::garage::riding_from_spawn(s) {
        s.menu.spawn.cancel();
        s.menu.note = Some("Ride cancelled while the game was out of focus.".into());
        show(s);
    }
    // A button held on return needs a real release before its next edge.
    s.menu.held = !0;
    s.menu.repeat = None;
    if s.menu.rebind.take().is_some() {
        mnk::set_capturing_rebind(false);
        s.menu.note = Some("Rebind cancelled.".to_owned());
        show(s);
    }
}

fn poll_devices(
    s: &mut State, keys: u32, pad: u32, ps: bool, anything: bool, raw_vks: &[u8], ids: [u64; BACK_PADS],
) -> bool {
    s.menu.life.track_walk();
    // Retire a replaced connection permanently, even if it returns during grace.
    // Leave the navigation mask alone so uninterrupted B is still one Back edge.
    if let Some(hold) = &mut s.menu.swallow {
        for (slot, (&old, &new)) in s.menu.back_ids.iter().zip(&ids).enumerate() {
            if old != new {
                hold.sources &= !(PAD_BACK << slot);
            }
        }
    }
    s.menu.back_ids = ids;
    let captured = spawn::garage::capture(s) || spawn::shop::receive(s);
    let held = keys | pad;
    let fresh = held & !s.menu.held;
    // Only an actual press changes prompts. Keep B's device until after
    // this step, so a pad press never draws keyboard prompts.
    if fresh & keys != 0 {
        s.menu.prompts = prompts::Device::Keyboard;
    } else if fresh & pad != 0 {
        s.menu.prompts = if ps { prompts::Device::PlayStation } else { prompts::Device::Xbox };
    }
    // Switching between Escape and B without releasing both is still one
    // Back action, but a different button must not prolong the closing press.
    let mut pressed = fresh & !BACK_SOURCES;
    if held & BACK_SOURCES != 0 && s.menu.held & BACK_SOURCES == 0 {
        pressed |= BACK;
    }
    s.menu.held = held;
    let slash = raw_vks.contains(&0xbf) || raw_vks.contains(&0x6f);
    let find = slash && !s.menu.find_held && !raw_vks.iter().copied().any(is_alt);
    s.menu.find_held = slash;

    // F10 and the pad close action must work even while listening for a binding.
    if s.menu.open && pressed & (TOGGLE | PAD_CLOSE) != 0 {
        close_with(s, TOGGLE | PAD_CLOSE);
        return true;
    }
    if pressed & TOGGLE != 0 || (!s.menu.open && s.menu.life.auto_open(anything || held != 0)) {
        s.menu.open = true;
        life::first_open(s);
        s.menu.swallow = None;
        s.menu.sweep = Some(Instant::now());
        s.menu.frame = 0;
        show(s);
        return true;
    }
    if s.menu.open && life::appearance_key(s, raw_vks) {
        return true;
    }
    if s.menu.open && s.menu.rebind.is_none() && s.menu.edit.is_none()
        && !s.menu.life.busy() && !s.menu.spawn.busy()
        && (find || (s.menu.page == SPAWN && pressed & SPAWN_KEY != 0 && pad & SPAWN_KEY != 0))
        && s.menu.finder.is_none() && pressed & (BACK | CONFIRM) == 0
    {
        if find { s.menu.prompts = prompts::Device::Keyboard; }
        s.menu.finder = Some(finder::Finder::open(s, raw_vks));
        s.menu.repeat = None;
        show(s);
        return true;
    }
    if s.menu.finder.is_some() {
        if finder::input(s, pressed, held, raw_vks) { show(s); }
        return true;
    }
    if s.menu.open && life::type_name(s, raw_vks) && pressed & (BACK | CONFIRM) == 0 {
        show(s);
        return true;
    }
    if s.menu.open && pressed & PAD_STATS != 0 {
        show(s);
        return true;
    }
    // While listening for a rebind, capture the next keyboard key or Mouse1..Mouse5 click.
    if s.menu.open
        && let Some(rb) = &mut s.menu.rebind
    {
        // A fresh Escape or B cancels even on the poll that releases Enter/A.
        let cancel = fresh & BACK_SOURCES != 0;
        if rb.wait_release && !cancel {
            mnk::set_capturing_rebind(false);
            let _ = mnk::take_rebind_mouse_vk();
            if held & CONFIRM == 0 {
                rb.wait_release = false;
                rb.ignored.extend_from_slice(raw_vks);
                mnk::set_capturing_rebind(true);
            }
            return true;
        }
        let mouse = mnk::take_rebind_mouse_vk();
        let key_vk = if cancel { Some(0x1b) } else { mouse.or_else(|| rb.next_key(raw_vks)) };
        if let Some(vk) = key_vk {
            mnk::set_capturing_rebind(false);
            let meta = mnk::CONTROLS[rb.control_idx];
            // The next poll uses rising edges against this poll's held mask.
            // The captured key cannot navigate or repeat until pressed again.
            s.menu.rebind = None;
            s.menu.repeat = None;
            if vk == 0x1B /* Esc */ {
                s.menu.note = Some("Rebind cancelled.".to_owned());
            } else if vk != 0x2e && crate::modules::gameinput::is_perf_key(vk) {
                s.menu.note = Some(format!("{} is used by the performance overlay.", mnk::vk_name(vk)));
            } else if vk == 0x2E /* Delete */ {
                s.menu.note = Some(match mnk::set_binding(meta.key, None) {
                    Ok(path) => format!(
                        "Cleared {} (saved {}).",
                        meta.label,
                        path.file_name().and_then(|n| n.to_str()).unwrap_or("bindings.ini")
                    ),
                    Err(e) => format!("Cleared {}, could not save ({e}).", meta.label),
                });
            } else {
                let name = mnk::vk_name(vk);
                s.menu.note = Some(match mnk::set_binding(meta.key, Some(vk)) {
                    Ok(path) => format!(
                        "Bound {} -> {name} ({}).",
                        meta.label,
                        path.file_name().and_then(|n| n.to_str()).unwrap_or("bindings.ini")
                    ),
                    Err(e) => format!("Could not bind {} -> {name} ({e}).", meta.label),
                });
            }
            show(s);
        }
        return true;
    }

    if pressed & FIRST_PERSON != 0
        && let Some(o) = s.opts.iter().position(|o| o.def.target == Target::FirstPerson)
    {
        change(s, o, Some(usize::from(!crate::firstperson::on())));
        if s.menu.open {
            show(s);
        }
    }
    if !s.menu.open {
        if let Some(hold) = &mut s.menu.swallow {
            hold.sources &= held;
            if anything && Instant::now() < hold.deadline {
                return true;
            }
            // The grace period is bounded even if Escape, F10 or a single
            // pad's B never comes up. GameInput filters just those sources.
            if hold.sources == 0 {
                s.menu.swallow = None;
            }
        }
        return false;
    }
    let now = Instant::now();
    let mut act = pressed;
    // The first frame of an inspection has not been shown yet. Require
    // another press after the player has seen which model was identified.
    if captured && s.menu.page == RIDE {
        act &= !PIN;
    }
    // Resting on a trigger or clicking the stick must not discard a preview.
    // Let the player finish with A or B before accepting another pad shortcut.
    if s.menu.spawn.busy() || s.menu.life.busy() || s.menu.edit.is_some() {
        let local_trigger = s.menu.edit.is_none() && !s.menu.life.busy() && (
            (s.menu.page == WORLD && s.menu.spawn.browsing_places()) ||
            (s.menu.page == PLAYER && s.menu.spawn.can_shuffle_guest())
        );
        let blocked_trigger = if local_trigger { 0 } else { STUDIO_KEY };
        act &= !(pad & (GARAGE_KEY | blocked_trigger | RAM_KEY | SPAWN_KEY | PAD_FOV));
    }
    match s.menu.repeat {
        _ if pressed & DIRECTIONS != 0 => {
            let d = pressed & DIRECTIONS;
            s.menu.repeat = Some((d & d.wrapping_neg(), now + REPEAT_AFTER));
        }
        Some((d, _)) if held & d == 0 => s.menu.repeat = None,
        Some((d, at)) if now >= at => {
            act |= d;
            s.menu.repeat = Some((d, now + REPEAT_EVERY));
        }
        _ => {}
    }
    if act != 0 {
        let prior = (s.menu.page,s.menu.cursor[s.menu.page]);
        act_on(s, act);
        if act & CONFIRM != 0 {
            // The key held while entering the name field isn't new text.
            life::ignore_held_name_keys(s, raw_vks);
        }
        if prior != (s.menu.page,s.menu.cursor[s.menu.page]) {
            s.menu.sweep = Some(now);
            s.menu.frame = 0;
        }
        if s.menu.open {
            show(s);
        }
    } else if spawn::garage::poll_ride(s) || captured || pressed & pad != 0 {
        show(s);
    } else if let Some(start) = s.menu.sweep
        && let frame = (now.saturating_duration_since(start).as_millis()/45).min(4) as u8
        && frame != s.menu.frame
    {
        s.menu.frame=frame;
        if frame == 4 {s.menu.sweep=None;}
        show(s);
    } else if fov::mouse(s) {
        if s.menu.edit.is_none() { drive::return_to_drive(s); }
        show(s);
    } else if ((s.menu.page == ROUTES && s.menu.routes.is_running())
        || (SPAWN..=LIFE).contains(&s.menu.page)
        || matches!(s.menu.page, 0 | QUICK | DRIVE))
        && (super::visor::status_changed()
            || s.menu.last_tick.is_none_or(|last| now.duration_since(last) >= Duration::from_millis(250)))
    {
        s.menu.last_tick = Some(now);
        show(s);
    } else if matches!(s.menu.page, PICTURE_PAGE | HDR_FX_PAGE | UNTESTED_PAGE | CONTROLS_PAGE)
        && s.menu.limiter_seen != advisor::generation()
    {
        // Refresh the settings header only when the diagnosis changes.
        show(s);
    }
    true
}

fn close(s: &mut State) {
    close_with(s, BACK_SOURCES);
}

fn close_with(s: &mut State, sources: u32) {
    s.menu.partner = None;
    s.menu.finder = None;
    // Hand the player straight back to the street for a walk-up or ride.
    // GameInput masks just the confirming press until release. A neutral
    // poll is not required before moving the stick or pressing Y.
    let boarding = sources == CONFIRM && (s.menu.page == GARAGE ||
        (s.menu.page == SPAWN && s.menu.spawn.on_electric_shelf()));
    if let Some(last) = &mut s.menu.replay_focus {
        last.get_mut().clear();
        tracing::info!("Vice Visor / F10 replay / closed");
    }
    spawn::shop::leave(s);
    s.menu.spawn.cancel();
    life::close_editor(s);
    cancel_preview(s);
    fov::cancel(s);
    drive::return_to_drive(s);
    s.menu.slider = None;
    mnk::set_capturing_rebind(false);
    s.menu.open = false;
    s.menu.edit = None;
    s.menu.rebind = None;
    s.menu.repeat = None;
    s.menu.note = None;
    s.menu.swallow = Some(CloseHold {
        sources: s.menu.held & sources,
        deadline: Instant::now() + if boarding { Duration::ZERO } else { SWALLOW_MAX },
    });
    overlay::hide();
}

fn control_choice_count(row: ControlRow) -> usize {
    match row {
        ControlRow::AimSensitivity => AIM_SENS_STEPS.len(),
        ControlRow::StickSensitivity => STICK_SENS_STEPS.len(),
        ControlRow::InvertY
        | ControlRow::KeyboardDriving
        | ControlRow::NativeActions
        | ControlRow::AircraftBumperYaw
        | ControlRow::AircraftTenkeyless
        | ControlRow::AutoPadLayout
        | ControlRow::WheelWeaponSwitch => 2,
        ControlRow::SprintMode => mnk::SprintMode::ALL.len(),
        ControlRow::VehicleAutoCenter => 3,
        ControlRow::PromptStyle => mnk::PromptMode::ALL.len(),
        ControlRow::Bind(_) | ControlRow::ResetDefaults => 0,
    }
}

fn control_current_idx(row: ControlRow) -> usize {
    match row {
        ControlRow::AimSensitivity => nearest_idx(AIM_SENS_STEPS, mnk::aim_sensitivity()),
        ControlRow::StickSensitivity => nearest_idx(STICK_SENS_STEPS, mnk::stick_sensitivity()),
        ControlRow::InvertY => usize::from(mnk::invert_y()),
        ControlRow::SprintMode => mnk::SprintMode::ALL
            .iter()
            .position(|&m| m == mnk::sprint_mode())
            .unwrap_or(0),
        ControlRow::KeyboardDriving => usize::from(mnk::keyboard_driving_setting()),
        ControlRow::VehicleAutoCenter => match mnk::vehicle_auto_center_mode() {
            AutoCenterMode::Off => 0,
            AutoCenterMode::Auto => 1,
            AutoCenterMode::On => 2,
        },
        ControlRow::NativeActions => usize::from(mnk::native_actions_enabled()),
        ControlRow::AircraftBumperYaw => usize::from(mnk::aircraft_bumper_yaw_enabled()),
        ControlRow::AircraftTenkeyless => usize::from(mnk::aircraft_tenkeyless_enabled()),
        ControlRow::WheelWeaponSwitch => usize::from(mnk::wheel_weapon_switch_enabled()),
        ControlRow::AutoPadLayout => usize::from(mnk::auto_pad_layout_enabled()),
        ControlRow::PromptStyle => mnk::PromptMode::ALL
            .iter()
            .position(|&m| m == mnk::prompt_mode())
            .unwrap_or(0),
        ControlRow::Bind(_) | ControlRow::ResetDefaults => 0,
    }
}

fn control_choice_text(row: ControlRow, idx: usize) -> String {
    match row {
        ControlRow::AimSensitivity => {
            format!("{:.4}", AIM_SENS_STEPS[idx.min(AIM_SENS_STEPS.len() - 1)])
        }
        ControlRow::StickSensitivity => {
            format!("{:.3}", STICK_SENS_STEPS[idx.min(STICK_SENS_STEPS.len() - 1)])
        }
        ControlRow::InvertY
        | ControlRow::KeyboardDriving
        | ControlRow::NativeActions
        | ControlRow::AircraftBumperYaw
        | ControlRow::AircraftTenkeyless
        | ControlRow::AutoPadLayout
        | ControlRow::WheelWeaponSwitch => {
            if idx != 0 { "on" } else { "off" }.to_owned()
        }
        ControlRow::SprintMode => mnk::SprintMode::ALL
            .get(idx)
            .copied()
            .unwrap_or_default()
            .as_str()
            .to_owned(),
        ControlRow::VehicleAutoCenter => match idx {
            0 => "off",
            1 => "auto (1.5s)",
            _ => "on",
        }
        .to_owned(),
        ControlRow::PromptStyle => mnk::PromptMode::ALL
            .get(idx)
            .copied()
            .unwrap_or_default()
            .as_str()
            .to_owned(),
        ControlRow::Bind(_) | ControlRow::ResetDefaults => String::new(),
    }
}

fn apply_control_choice(s: &mut State, row: ControlRow, idx: usize) {
    let file_label = |p: &std::path::Path| {
        p.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("bindings.ini")
            .to_owned()
    };
    let res = match row {
        ControlRow::AimSensitivity => {
            let v = AIM_SENS_STEPS[idx.min(AIM_SENS_STEPS.len() - 1)];
            mnk::set_aim_sensitivity(v).map(|p| format!("AimSensitivity -> {v:.4} ({})", file_label(&p)))
        }
        ControlRow::StickSensitivity => {
            let v = STICK_SENS_STEPS[idx.min(STICK_SENS_STEPS.len() - 1)];
            mnk::set_stick_sensitivity(v).map(|p| format!("Sensitivity -> {v:.3} ({})", file_label(&p)))
        }
        ControlRow::InvertY => {
            let on = idx != 0;
            mnk::set_invert_y(on).map(|p| {
                format!("InvertY -> {} ({})", if on { "on" } else { "off" }, file_label(&p))
            })
        }
        ControlRow::SprintMode => {
            let mode = mnk::SprintMode::ALL.get(idx).copied().unwrap_or_default();
            mnk::set_sprint_mode(mode)
                .map(|p| format!("SprintMode -> {} ({})", mode.as_str(), file_label(&p)))
        }
        ControlRow::KeyboardDriving => {
            let on = idx != 0;
            mnk::set_keyboard_driving(on).map(|p| {
                format!("KeyboardDriving -> {} ({})", if on { "on" } else { "off" }, file_label(&p))
            })
        }
        ControlRow::VehicleAutoCenter => {
            let mode = match idx {
                0 => AutoCenterMode::Off,
                1 => AutoCenterMode::Auto,
                _ => AutoCenterMode::On,
            };
            mnk::set_vehicle_auto_center_mode(mode)
                .map(|p| format!("VehicleAutoCenter -> {} ({})", mode.as_str(), file_label(&p)))
        }
        ControlRow::NativeActions => {
            let on = idx != 0;
            mnk::set_native_actions_enabled(on).map(|p| {
                format!("NativeActions -> {} ({})", if on { "on" } else { "off" }, file_label(&p))
            })
        }
        ControlRow::AircraftBumperYaw => mnk::set_aircraft_bumper_yaw_enabled(idx != 0)
            .map(|p| format!("Aircraft bumper yaw {} ({})", control_choice_text(row, idx), file_label(&p))),
        ControlRow::AircraftTenkeyless => mnk::set_aircraft_tenkeyless_enabled(idx != 0)
            .map(|p| format!("Aircraft tenkeyless {} ({})", control_choice_text(row, idx), file_label(&p))),
        ControlRow::WheelWeaponSwitch => {
            let on = idx != 0;
            mnk::set_wheel_weapon_switch_enabled(on).map(|p| {
                format!(
                    "WheelWeaponSwitch -> {} ({})",
                    if on { "on" } else { "off" },
                    file_label(&p)
                )
            })
        }
        ControlRow::AutoPadLayout => {
            let on = idx != 0;
            mnk::set_auto_pad_layout(on).map(|p| {
                format!("AutoPadLayout -> {} ({})", if on { "on" } else { "off" }, file_label(&p))
            })
        }
        ControlRow::PromptStyle => {
            let mode = mnk::PromptMode::ALL.get(idx).copied().unwrap_or_default();
            mnk::set_prompt_mode(mode).map(|p| {
                format!("Prompts -> {} (next start, {})", mode.as_str(), file_label(&p))
            })
        }
        ControlRow::Bind(_) | ControlRow::ResetDefaults => return,
    };
    s.menu.note = Some(match res {
        Ok(msg) => msg,
        Err(e) => format!("Could not save bindings.ini ({e})."),
    });
}

fn act_on_controls(s: &mut State, act: u32) {
    let list = control_rows();
    let at = s.menu.cursor[CONTROLS_PAGE].min(list.len().saturating_sub(1));
    let Some(&row) = list.get(at) else { return };
    s.menu.note = None;

    if let Some(e) = s.menu.edit {
        let n = control_choice_count(row).max(1);
        if act & (UP | LEFT) != 0 {
            s.menu.edit = Some((e + n - 1) % n);
        } else if act & (DOWN | RIGHT) != 0 {
            s.menu.edit = Some((e + 1) % n);
        } else if act & CONFIRM != 0 {
            s.menu.edit = None;
            apply_control_choice(s, row, e);
        } else if act & BACK != 0 {
            s.menu.edit = None;
        }
        return;
    }

    if act & UP != 0 {
        s.menu.cursor[CONTROLS_PAGE] = (at + list.len() - 1) % list.len();
    } else if act & DOWN != 0 {
        s.menu.cursor[CONTROLS_PAGE] = (at + 1) % list.len();
    } else if act & (LEFT | PREV_PAGE) != 0 {
        s.menu.page = (s.menu.page + PAGE_COUNT - 1) % PAGE_COUNT;
    } else if act & (RIGHT | NEXT_PAGE) != 0 {
        s.menu.page = (s.menu.page + 1) % PAGE_COUNT;
    } else if act & CONFIRM != 0 {
        if !mnk::enabled() {
            s.menu.note = Some("Mouse & Keyboard inactive (check Enabled=1 or bindings.ini syntax).".to_owned());
            return;
        }
        match row {
            ControlRow::Bind(i) => {
                s.menu.rebind = Some(Rebind { control_idx: i, wait_release: true, ..Default::default() });
                return;
            }
            ControlRow::ResetDefaults => {
                s.menu.note = Some(match mnk::reset_defaults() {
                    Ok(p) => format!(
                        "Reset controls to defaults ({}).",
                        p.file_name().and_then(|n| n.to_str()).unwrap_or("bindings.ini")
                    ),
                    Err(e) => format!("Could not reset bindings.ini ({e})."),
                });
            }
            _ => s.menu.edit = Some(control_current_idx(row)),
        }
    } else if act & BACK != 0 {
        close(s);
        return;
    }

    let page = s.menu.page;
    let at = s.menu.cursor[page];
    let top = &mut s.menu.top[page];
    if at < *top {
        *top = at;
    } else if at >= *top + VISIBLE {
        *top = at + 1 - VISIBLE;
    }
}

/// Keep existing Page numbers stable. The new panels reuse the stored cursor
/// and only consume shortcuts while the settings menu is visible.
impl Menu {
    pub(super) fn for_title(path: &std::path::Path, opts: &[super::Opt]) -> Self {
        let mut menu = Self { page: SPAWN, spawn: spawn::Browser::load(path), life: life::Life::load(path), pins: quick::Pins::load(path, opts), ..Self::default() };
        if std::env::var("VICE_VISOR_BIKE_LAB").as_deref() == Ok("1")
            && std::env::var("VICE_VISOR_RIDE_REPLAY").as_deref() == Ok("1")
        {
            menu.replay_focus = Some(Default::default());
        }
        menu.routes.reload(path);
        menu
    }

    // Only fixed bike-navigation panels can contribute text. Never record
    // saves, bindings, typed names, status messages, or arbitrary settings.
    fn trace_focus(&self, intro: &str, label: &str, value: &str) {
        let Some(last) = &self.replay_focus else { return };
        let at = self.cursor[self.page];
        let page = PAGE_NAMES[self.page];
        let focus = match (self.page, intro) {
            (GARAGE, "Light Bee X" | "Ultra Bee" | "Volta 72" | "Ember MX" | "XE Pro R" | "Garage / Movie bikes")
            | (SPAWN, "Spawn / E-Moto")
            | (RIDE, "Vehicle / Live studio") =>
                format!("{intro} / row {} / {label} / {value}", at + 1),
            (GARAGE, _) if intro.starts_with("Garage / ") && intro.ends_with(" saved") && at < 4 =>
                format!("Garage / row {} / {label} / {value}", at + 1),
            (SPAWN, "Spawn / offline story mode") if at < 6 || label == "E-Moto" =>
                format!("Spawn / row {} / {label} / {value}", at + 1),
            _ => format!("{page} / row {}", at + 1),
        };
        let mut last = last.borrow_mut();
        if *last != focus {
            tracing::info!("Vice Visor / F10 replay / {focus}");
            *last = focus;
        }
    }
}

fn scroll(s: &mut State) {
    let page = s.menu.page;
    let at = s.menu.cursor[page];
    let top = &mut s.menu.top[page];
    if at < *top {
        *top = at;
    } else if at >= *top + VISIBLE {
        *top = at + 1 - VISIBLE;
    }
}

fn navigate(s: &mut State, act: u32, len: usize) -> bool {
    let page = s.menu.page;
    let at = s.menu.cursor[page];
    if act & UP != 0 && len != 0 {
        s.menu.cursor[page] = (at + len - 1) % len;
    } else if act & DOWN != 0 && len != 0 {
        s.menu.cursor[page] = (at + 1) % len;
    } else if act & (LEFT | PREV_PAGE) != 0 {
        s.menu.page = (page + PAGE_COUNT - 1) % PAGE_COUNT;
    } else if act & (RIGHT | NEXT_PAGE) != 0 {
        s.menu.page = (page + 1) % PAGE_COUNT;
    } else if act & BACK != 0 {
        close(s);
    } else {
        return false;
    }
    scroll(s);
    true
}

fn route_action(s: &mut State, act: u32) {
    let len = s.menu.routes.len();
    if navigate(s, act, len + 1) || act & CONFIRM == 0 { return; }
    let index = s.menu.cursor[ROUTES];
    let msg = if index == len {
        let result = s.menu.routes.reload(&s.path);
        if !s.menu.routes.is_running() {
            s.menu.cursor[ROUTES] = 0;
            s.menu.top[ROUTES] = 0;
        }
        result
    } else {
        let result = s.menu.routes.activate(index);
        if index == 0 && s.menu.routes.is_running() {
            s.menu.cursor[ROUTES] = if len > 4 { 4 } else { 1 };
        } else if index >= 4 && s.menu.routes.is_running() {
            s.menu.cursor[ROUTES] = if index + 1 < len { index + 1 } else { 2 };
        }
        scroll(s);
        result
    };
    s.menu.note = Some(msg);
}

fn show_routes(s: &State) {
    let r = &s.menu.routes;
    let at = s.menu.cursor[ROUTES];
    let top = s.menu.top[ROUTES];
    let caption = if r.is_running() {
        format!("Recording    /    {}    /    {}", r.value(0), r.value(1))
    } else {
        format!("Route timer    /    {} checkpoints", r.len() - 4)
    };
    let items = (top..=r.len()).map(|n| {
        if n == r.len() {
            ("Reload checkpoints".to_owned(), "ram-assist folder".to_owned(), "read")
        } else {
            (r.label(n), r.value(n), if n < 4 { "timer" } else { "split" })
        }
    });
    let help = if at == r.len() {
        "Read checkpoints.txt, bookmarks.txt and worldsmith.txt beside settings.ini in the ram-assist folder. Clears completed times.".into()
    } else { r.info(at) };
    extra_panel(s, &caption, r.len() + 1, items, &help, "Location formats    /    worldsmith by worldsmithh + Kerosene by ACDevkit");
}

fn extra_panel(
    s: &State, intro: &str, len: usize,
    items: impl Iterator<Item=(String, String, &'static str)>, help: &str, status: &str,
) {
    let page = s.menu.page;
    extra_panel_at(s, intro, len, items, help, status, (s.menu.cursor[page], s.menu.top[page]));
}

// A read-only directory can scroll independently of the action underneath.
fn extra_panel_at(
    s: &State, intro: &str, len: usize,
    mut items: impl Iterator<Item=(String, String, &'static str)>, help: &str, status: &str,
    (at, top): (usize, usize),
) {
    let page = s.menu.page;
    let mut rows = vec![
        title_bar(page),
        row(Band::Plain, vec![span(1, intro, Tone::Dim), span(66, format!("{}/{}", at + 1, len), Tone::Dim)]),
        rule(),
    ];
    for slot in 0..VISIBLE {
        let Some((label, value, action)) = items.next() else {
            rows.push(row(Band::Plain, Vec::new()));
            continue;
        };
        let selected = top + slot == at;
        if selected && matches!(page, SPAWN | GARAGE | RIDE) {
            s.menu.trace_focus(intro, &label, &value);
        }
        rows.push(row(if selected { Band::Selected } else { Band::Plain }, vec![
            span(LABEL_AT, label, if selected { Tone::Heading } else { Tone::Text }),
            span(VALUE_AT, value.chars().take(25).collect::<String>(), Tone::Value),
            span(WHEN_AT, action, Tone::Now),
        ]));
    }
    rows.push(rule());
    let mut lines = wrap(&s.menu.prompts.help(help), usize::from(COLUMNS-2));
    lines.resize(3, String::new());
    for line in lines { rows.push(row(Band::Plain, vec![span(1, line, Tone::Text)])); }
    let status = s.menu.prompts.status(status);
    rows.push(row(Band::Plain, vec![span(1, status.as_ref(), Tone::Dim)]));
    rows.push(row(Band::Plain, vec![span(1, s.menu.note.as_deref().unwrap_or(""), Tone::Later)]));
    rows.push(rule());
    let keys = if page == LIFE {life::keys(s, false)} else if page == GARAGE {spawn::garage::keys(&s.menu.spawn)} else if (SPAWN..=PLAYER).contains(&page) {
        spawn::keys(&s.menu.spawn, page)
    } else if s.menu.edit.is_some() {
        "Left/Right choose   A/Enter save   B/Esc cancel"
    } else {
        "Up/Down move   Left/Right page   Enter select   Home Favorites   S Spawn"
    };
    rows.push(prompts::footer(s, keys));
    spawn::garage::decorate(s, &mut rows[1].spans);
    if page == LIFE { life::decorate(s, &mut rows[1].spans); }
    overlay::show_with_seat_check(Panel { columns: COLUMNS, rows }, spawn::garage::checking_view(s));
}

fn act_on(s: &mut State, act: u32) {
    let page = s.menu.page;
    s.menu.note = None;
    if page == RIDE && act & (GARAGE_KEY | RECALL_KEY | RAM_KEY | PAD_FOV | QUICK_KEY |
        ROUTE_KEY | SPAWN_KEY | PERFORMANCE_KEY) != 0 {
        spawn::shop::leave(s);
    }
    if page == LIFE && (s.menu.life.busy() ||
        act & (GARAGE_KEY | RECALL_KEY | RAM_KEY | PAD_FOV | QUICK_KEY | ROUTE_KEY | SPAWN_KEY | PERFORMANCE_KEY) == 0) {
        life::act(s, act);
        return;
    }
    if s.menu.edit.is_none() && act & GARAGE_KEY != 0 {
        spawn::garage::home(s);
        return;
    }
    if s.menu.edit.is_none() && act & RECALL_KEY != 0 {
        if !s.menu.spawn.busy() {spawn::garage::recall(s);}
        return;
    }
    if s.menu.edit.is_none() && act & (RAM_KEY | PAD_FOV) != 0 {
        let camera = act & PAD_FOV != 0;
        let target = if camera { Target::FirstPersonFov } else { Target::RamAssist };
        let page = if camera { HDR_FX_PAGE } else { PICTURE_PAGE };
        if let Some(row) = on_page(s, page).iter().position(|&o| s.opts[o].def.target == target) {
            s.menu.spawn.cancel();
            s.menu.page = page;
            s.menu.cursor[page] = row;
            scroll(s);
            if camera {
                // Enter the existing slider so preview, cancel, save and locks
                // match the Drive page. A pressed-in stick may also tilt.
                s.menu.repeat = None;
                act_on_standard(s, CONFIRM);
            }
        }
        return;
    }
    if s.menu.edit.is_none() && act & (QUICK_KEY | ROUTE_KEY | SPAWN_KEY | PERFORMANCE_KEY) != 0 {
        s.menu.spawn.cancel();
        s.menu.page = if act & SPAWN_KEY != 0 { SPAWN }
            else if act & PERFORMANCE_KEY != 0 { 0 }
            else if act & QUICK_KEY != 0 { QUICK } else { ROUTES };
        return;
    }
    if (SPAWN..=PLAYER).contains(&page) {
        spawn::act(s, act);
        return;
    }
    if page == ROUTES {
        route_action(s, act);
        return;
    }
    if page == DRIVE {
        drive::act(s, act);
        return;
    }
    if s.menu.edit.is_none() && page != CONTROLS_PAGE && act & PIN != 0 {
        if let Some(&o) = on_page(s, page).get(s.menu.cursor[page]) {
            quick::toggle(s, o);
        }
        return;
    }
    act_on_standard(s, act);
    if s.menu.edit.is_none() {
        drive::return_to_drive(s);
    }
}

fn previews(target: Target) -> bool {
    matches!(target, Target::PanelScale | Target::PanelKey | Target::ColorFilter)
}

fn cancel_preview(s: &State) {
    if s.menu.edit.is_none() || !matches!(s.menu.page, HDR_FX_PAGE | QUICK) { return; }
    if let Some(&o) = on_page(s, s.menu.page).get(s.menu.cursor[s.menu.page]) {
        let opt = &s.opts[o];
        if previews(opt.def.target) { super::ours(opt.def.target, opt.written()); }
    }
}

fn act_on_standard(s: &mut State, act: u32) {
    let page = s.menu.page;
    if page == CONTROLS_PAGE {
        act_on_controls(s, act);
        return;
    }
    let list = on_page(s, page);
    let at = s.menu.cursor[page].min(list.len().saturating_sub(1));
    let Some(&o) = list.get(at) else {
        navigate(s, act, 0);
        return;
    };
    s.menu.note = None;
    if let Some(e) = s.menu.edit {
        let def = s.opts[o].def;
        if def.target == Target::FirstPersonFov {
            fov::adjust(s, o, e, act);
            return;
        }
        let n = def.choices.len() + 1;
        if act & DIRECTIONS != 0 {
            let step = if act & (UP | LEFT) != 0 { n - 1 } else { 1 };
            let next = step_choice(def, e, step, n);
            s.menu.edit = Some(next);
            if previews(def.target) {
                super::ours(def.target, pick(next).map(|i| def.choices[i].value));
            }
        } else if act & CONFIRM != 0 {
            s.menu.edit = None;
            if !hidden(def, e) {
                change(s, o, pick(e));
            }
        } else if act & BACK != 0 {
            cancel_preview(s);
            s.menu.edit = None;
        }
        return;
    }
    if act & UP != 0 {
        s.menu.cursor[page] = (at + list.len() - 1) % list.len();
    } else if act & DOWN != 0 {
        s.menu.cursor[page] = (at + 1) % list.len();
    } else if act & (LEFT | PREV_PAGE) != 0 {
        s.menu.page = (page + PAGE_COUNT - 1) % PAGE_COUNT;
    } else if act & (RIGHT | NEXT_PAGE) != 0 {
        s.menu.page = (page + 1) % PAGE_COUNT;
    } else if act & CONFIRM != 0 {
        match s.opts[o].def.env.filter(|_| s.opts[o].env.is_some()) {
            Some(var) => {
                s.menu.note = Some(format!(
                    "Fixed by {var} in the environment: not changed here."
                ))
            }
            None => {
                let opt = &s.opts[o];
                let current = index(opt.wanted);
                // A saved Native may have come from a different profile.
                // Open on the effective choice without overwriting the file.
                s.menu.edit = Some(if hidden(opt.def, current) {
                    index(opt.def.choices.iter().position(|c| c.text == "quality"))
                } else {
                    current
                });
            }
        }
    } else if act & BACK != 0 {
        close(s);
        return;
    }
    let page = s.menu.page;
    let at = s.menu.cursor[page];
    let top = &mut s.menu.top[page];
    if at < *top {
        *top = at;
    } else if at >= *top + VISIBLE {
        *top = at + 1 - VISIBLE;
    }
}

/// The file's value of option `o` becomes `to`: written to the file at
/// once, and given to the title at once or at the next start.
fn change(s: &mut State, o: usize, to: Pick) {
    let opt = &mut s.opts[o];
    if opt.wanted == to {
        return;
    }
    let (was, def) = (opt.text(opt.wanted), opt.def);
    let text = to.map_or("default", |i| def.choices[i].text);
    if let Err(e) = save_choice(&s.path, &mut s.file, def, text) {
        // Restore the last saved value when a live preview cannot be saved.
        if def.target == Target::FirstPersonFov || previews(def.target) {
            super::ours(def.target, opt.written());
        }
        s.menu.note = Some("Could not save settings.ini. Check file access and try again.".into());
        tracing::warn!(path = %s.path.display(), %e, "settings: menu choice not saved");
        return;
    }
    opt.wanted = to;
    let saved = format!("written to {}", s.path.display());
    let when = match opt.when(s.live) {
        w @ (When::Now | When::Reset) if !def.target.in_block() => {
            opt.running = to;
            super::ours(def.target, to.map(|i| def.choices[i].value));
            if def.target == Target::Upscaler && s.live && super::queue_taa_for_switch(&mut s.opts) {
                QUEUED.store(true, std::sync::atomic::Ordering::Release);
            }
            if w == When::Now { "at once, by the layer" } else { "at the title's frame reset, which the layer asks for" }
                .to_owned()
        }
        w @ (When::Now | When::Reset) => {
            opt.queued = Some(to);
            QUEUED.store(true, std::sync::atomic::Ordering::Release);
            if w == When::Now { "at once" } else { "at once, by the title's frame reset" }.to_owned()
        }
        When::Start(why) => format!("at the next start ({why})"),
    };
    println!(
        "settings       menu: {} {} -> {}, {when}; {saved}",
        def.key,
        was,
        s.opts[o].text(to)
    );
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let line = lines.last_mut().expect("one line at least");
        if !line.is_empty() && line.len() + 1 + word.len() > width {
            lines.push(word.to_owned());
        } else {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
    }
    lines
}

fn span(column: u16, text: impl Into<String>, tone: Tone) -> Span {
    Span { column, text: text.into(), tone }
}

fn row(band: Band, spans: Vec<Span>) -> Row {
    Row { band, spans }
}

fn rule() -> Row {
    row(Band::Rule, Vec::new())
}

fn when_text(when: When) -> (&'static str, Tone) {
    match when {
        When::Now => ("now", Tone::Now),
        When::Reset => ("now, resets", Tone::Now),
        When::Start(_) => ("next start", Tone::Later),
    }
}

fn title_bar(page: usize) -> Row {
    let mut title = Vec::with_capacity(PAGE_COUNT);
    let mut column = 0;
    for offset in 0..PAGE_COUNT {
        let i = (SPAWN + offset) % PAGE_COUNT;
        let name = PAGE_NAMES[i];
        let tone = if i == page { Tone::Value } else { Tone::Dim };
        title.push(span(column, name, tone));
        column += name.len() as u16;
    }
    row(Band::Navigation, title)
}

/// The Vice panel expects exactly one intro row before the first rule.
/// Fold the advisor into that row so its list and mouse slider stay aligned.
fn settings_intro(about: String, at: usize, total: usize, advise: bool) -> Row {
    let (text, tone) = match advisor::latest() {
        Some(d) if advise && d != advisor::Diagnosis::Measuring => {
            let mut text = format!("Limiter: {}", d.short());
            if let Some(tip) = d.tip() {
                text.push_str(" / ");
                text.push_str(tip);
            }
            (text, d.tone())
        }
        _ => (about, Tone::Dim),
    };
    row(Band::Plain, vec![
        span(1, text, tone),
        span(WHEN_AT + 6, format!("{}/{}", (at + 1).min(total), total), Tone::Dim),
    ])
}

fn control_row_view(r: ControlRow) -> (&'static str, String, &'static str, &'static str) {
    match r {
        ControlRow::AimSensitivity => (
            "Aim sensitivity",
            format!("{:.4}", mnk::aim_sensitivity()),
            "now",
            "1:1 native mouse sensitivity (rad/count). Hotkeys: [ / ] adjust live.",
        ),
        ControlRow::StickSensitivity => (
            "Stick sensitivity",
            format!("{:.3}", mnk::stick_sensitivity()),
            "now",
            "Mouse-to-right-stick speed (used on weapon wheel and Alt RightStickMouse).",
        ),
        ControlRow::InvertY => (
            "Invert Y",
            if mnk::invert_y() { "on" } else { "off" }.to_owned(),
            "now",
            "Invert vertical 1:1 mouse aiming.",
        ),
        ControlRow::SprintMode => (
            "Sprint mode",
            mnk::sprint_mode().as_str().to_owned(),
            "now",
            "Optional Auto-Sprint mode: tap (auto-tap A), holda (hold A), click/hold (LS for Standard FPS).",
        ),
        ControlRow::KeyboardDriving => (
            "Keyboard driving",
            if mnk::keyboard_driving_setting() { "on" } else { "off" }.to_owned(),
            "now",
            if super::visor::editor_active() {
                "Toggle keyboard driving here. W/S gas/brake, Shift/Ctrl lean, Space handbrake. F5 opens the editor."
            } else {
                "W/S gas/brake or throttle, Shift/Ctrl lean or pitch, Space handbrake/boat jump, Q/E yaw, G gear. F5 toggles."
            },
        ),
        ControlRow::VehicleAutoCenter => (
            "Vehicle auto-center",
            match mnk::vehicle_auto_center_mode() {
                AutoCenterMode::Off => "off",
                AutoCenterMode::Auto => "auto (1.5s)",
                AutoCenterMode::On => "on",
            }
            .to_owned(),
            if crate::vehicle::auto_center_hook_active() { "now" } else { "next start" },
            "Vehicle follow camera: auto (1.5s mouse hold), off (never), or on (stock). F8 cycles live.",
        ),
        ControlRow::NativeActions => (
            "Native PC actions",
            if mnk::native_actions_enabled() { "on" } else { "off" }.to_owned(),
            "now",
            "Direct PC native controls: wheel weapon switch, H headlights, G quick-throw, X shoulder, Ctrl dive, RMB car aim.",
        ),
        ControlRow::AircraftBumperYaw => (
            "Aircraft bumper yaw",
            control_choice_text(r, control_current_idx(r)),
            "now",
            "With Native PC actions on, LB/RB or L1/R1 control yaw. Hold X or Square for weapons. A or Cross fires and confirms.",
        ),
        ControlRow::AircraftTenkeyless => (
            "Aircraft tenkeyless",
            control_choice_text(r, control_current_idx(r)),
            "now",
            "With Aircraft bumper yaw on, use the keyboard look keys for pitch and roll. The defaults are I/K and J/L.",
        ),
        ControlRow::WheelWeaponSwitch => (
            "Wheel weapon switch",
            if mnk::wheel_weapon_switch_enabled() { "on" } else { "off" }.to_owned(),
            "now",
            "Scroll wheel cycles weapons on foot and items inside Weapon Wheel (Map zoom and Menus unaffected).",
        ),
        ControlRow::AutoPadLayout => (
            "Automatic controller layout",
            if mnk::auto_pad_layout_enabled() { "on" } else { "off" }.to_owned(),
            "now",
            "Adapt on-foot keys to the controller layout. Turn off to send the buttons you mapped.",
        ),
        ControlRow::PromptStyle => (
            "Button prompts",
            mnk::prompt_mode().as_str().to_owned(),
            "next start",
            "On-screen icon style: auto (PC key caps with bindings.ini), keys, xbox, or playstation.",
        ),
        ControlRow::Bind(i) => {
            let m = mnk::CONTROLS[i];
            (m.label, mnk::format_binding(m.key), "rebind", m.about)
        }
        ControlRow::ResetDefaults => (
            "Reset controls to defaults",
            "press Enter".to_owned(),
            "now",
            "Restore all default Mouse & Keyboard settings and bindings in bindings.ini.",
        ),
    }
}

fn show_controls(s: &State) {
    let list = control_rows();
    let at = s.menu.cursor[CONTROLS_PAGE].min(list.len().saturating_sub(1));
    let top = s.menu.top[CONTROLS_PAGE];
    let mut rows = Vec::new();
    rows.push(title_bar(CONTROLS_PAGE));
    rows.push(settings_intro(
        "Live Mouse & Keyboard (set in-game Controls preset to Classic).".into(), at, list.len(), true,
    ));
    rows.push(rule());

    for slot in 0..VISIBLE {
        let Some(&item) = list.get(top + slot) else {
            rows.push(row(Band::Plain, Vec::new()));
            continue;
        };
        let selected = top + slot == at;
        let (label, value, when, _) = control_row_view(item);
        let label_tone = if selected { Tone::Heading } else { Tone::Text };
        let when_tone = match when {
            "next start" => Tone::Later,
            "rebind" => Tone::Dim,
            _ => Tone::Now,
        };
        let mut spans = vec![span(LABEL_AT, label, label_tone)];
        if selected && s.menu.rebind.is_some() {
            spans.push(span(VALUE_AT, "[ Press key... ]", Tone::Later));
            spans.push(span(WHEN_AT, "listening", Tone::Later));
        } else if let Some(e) = s.menu.edit.filter(|_| selected) {
            spans.push(span(VALUE_AT, format!("< {} >", control_choice_text(item, e)), Tone::Value));
            spans.push(span(WHEN_AT, when, when_tone));
        } else {
            spans.push(span(VALUE_AT, value, Tone::Value));
            spans.push(span(WHEN_AT, when, when_tone));
        }
        rows.push(row(if selected { Band::Selected } else { Band::Plain }, spans));
    }

    rows.push(rule());
    let about_text = list.get(at).map_or("", |&item| control_row_view(item).3);
    let mut about = wrap(about_text, (COLUMNS - 2) as usize);
    about.resize(ABOUT_ROWS, String::new());
    for line in about.into_iter().take(ABOUT_ROWS) {
        rows.push(row(Band::Plain, vec![span(1, line, Tone::Text)]));
    }

    let effect_text = if s.menu.rebind.is_some() {
        "Press any keyboard key or Mouse1..Mouse5 to bind. Esc cancels; Delete clears.".to_owned()
    } else if let Some(ControlRow::Bind(i)) = list.get(at).copied() {
        format!("Default: {}. Applies immediately and saves to bindings.ini.", mnk::CONTROLS[i].default_text)
    } else {
        if super::visor::editor_active() {
            "Changes save to bindings.ini. F5 editor, F6 cursor, F8 auto-center, [/] sensitivity.".to_owned()
        } else {
            "Applies immediately and saves to bindings.ini. Hotkeys: F5 on-foot, F6 cursor, F8 auto-center, [/] sens.".to_owned()
        }
    };
    let mut effect = wrap(&effect_text, (COLUMNS - 2) as usize);
    effect.resize(EFFECT_ROWS, String::new());
    for line in effect.into_iter().take(EFFECT_ROWS) {
        rows.push(row(
            Band::Plain,
            vec![span(1, line, if s.menu.rebind.is_some() { Tone::Later } else { Tone::Now })],
        ));
    }

    let status = s.menu.note.clone().unwrap_or_else(|| match mnk::bindings_path() {
        Some(p) => format!("File: {}", p.display()),
        None => "Inactive: Mouse & Keyboard disabled (LARP_MNK=0, Enabled=0, or invalid bindings.ini).".to_owned(),
    });
    let max_status = (COLUMNS - 2) as usize;
    let status = if status.chars().count() > max_status {
        let tail: String = status
            .chars()
            .rev()
            .take(max_status - 3)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        format!("...{tail}")
    } else {
        status
    };
    rows.push(row(Band::Plain, vec![span(1, status, Tone::Later)]));
    rows.push(rule());
    let hints = if s.menu.rebind.is_some() {
        "Press key or Mouse1-5   Esc cancel   Delete clear"
    } else if s.menu.edit.is_some() {
        "Left/Right choose   A/Enter set   B/Esc cancel"
    } else {
        "Up/Down move  Left/Right tab  Enter edit/rebind  Esc close  F10 hide"
    };
    rows.push(prompts::footer(s, hints));
    spawn::garage::decorate(s, &mut rows[1].spans);
    overlay::show(Panel { columns: COLUMNS, rows });
}

/// The panel for the menu as it stands, shown from the next present.
fn show(s: &mut State) {
    if let Some(search) = &s.menu.finder {
        search.show(s);
        return;
    }
    let page = s.menu.page;
    if !matches!(page, SPAWN | GARAGE | RIDE) {
        s.menu.trace_focus("", "", "");
    }
    s.menu.limiter_seen = advisor::generation();
    let mut previous = s.menu.slider.take();
    if page == LIFE {
        life::show(s);
        return;
    }
    if (SPAWN..=PLAYER).contains(&page) {
        spawn::show(s);
        return;
    }
    if page == ROUTES {
        show_routes(s);
        return;
    }
    if page == DRIVE {
        drive::show(s);
        return;
    }
    if page == CONTROLS_PAGE {
        show_controls(s);
        return;
    }
    let list = on_page(s, page);
    let at = s.menu.cursor[page].min(list.len().saturating_sub(1));
    let top = s.menu.top[page];
    let mut rows = Vec::new();
    rows.push(title_bar(page));
    let about_page = match page {
        QUICK if list.is_empty() => "Use {pin} on a Performance or Labs row.",
        QUICK => "Pinned settings. {pin} removes the selected pin.",
        PICTURE_PAGE => "Performance and picture settings",
        HDR_FX_PAGE => "HDR, camera, effects and overlay settings",
        _ => "Untested on this host. {pin} pins a setting.",
    };
    rows.push(settings_intro(
        s.menu.prompts.help(about_page).into(), at, list.len(), page != QUICK,
    ));
    rows.push(rule());
    for slot in 0..VISIBLE {
        let Some(&o) = list.get(top + slot) else {
            rows.push(row(Band::Plain, Vec::new()));
            continue;
        };
        let opt = &s.opts[o];
        let pinned = s.menu.pins.items.contains(&o);
        let selected = top + slot == at;
        if opt.def.target == Target::FirstPersonFov {
            let edit = s.menu.edit.filter(|_| selected);
            let mut slider = fov::row(opt, selected, edit);
            if pinned { slider.spans.push(span(0, "*", Tone::Now)); }
            rows.push(slider);
            if selected || s.menu.edit.is_none() {
                s.menu.slider = Some(previous.take()
                    .filter(|slider| slider.matches(top + slot, o))
                    .unwrap_or_else(|| fov::Slider::new(top + slot, o)));
            }
            continue;
        }
        let label_tone = if selected { Tone::Heading } else { Tone::Text };
        let mut spans = vec![span(LABEL_AT, opt.def.label, label_tone)];
        if pinned { spans.push(span(0, "*", Tone::Now)); }
        match (&opt.env, s.menu.edit.filter(|_| selected)) {
            (Some((text, value)), _) => {
                let label = match opt.def.target {
                    Target::PanelKey | Target::ColorFilter | Target::FramePacing => opt.number(*value),
                    _ => text.clone(),
                };
                spans.push(span(VALUE_AT, label, Tone::Fixed));
                spans.push(span(WHEN_AT, "environment", Tone::Fixed));
            }
            (None, Some(e)) => {
                spans.push(span(
                    VALUE_AT,
                    format!("< {} >", opt.text(pick(e))),
                    Tone::Value,
                ));
                let (w, t) = when_text(opt.when(s.live));
                spans.push(span(WHEN_AT, w, t));
            }
            (None, None) => {
                spans.push(span(VALUE_AT, opt.text(opt.wanted), Tone::Value));
                let (w, t) = when_text(opt.when(s.live));
                spans.push(span(WHEN_AT, w, t));
            }
        }
        rows.push(row(
            if selected {
                Band::Selected
            } else {
                Band::Plain
            },
            spans,
        ));
    }
    rows.push(rule());
    let selected = list.get(at).map(|&o| &s.opts[o]);
    let mut about = selected.map_or_else(Vec::new, |o| wrap(o.def.about, (COLUMNS - 2) as usize));
    about.resize(ABOUT_ROWS, String::new());
    for line in about.into_iter().take(ABOUT_ROWS) {
        rows.push(row(Band::Plain, vec![span(1, line, Tone::Text)]));
    }
    let (effect, effect_tone, state_line) = match selected {
        Some(o) => match (&o.env, o.def.env) {
            (Some((text, _)), Some(var)) => (
                format!("Fixed by {var}={text} in the environment; the file's value is not used."),
                Tone::Fixed,
                if o.def.target == Target::UpscalerScale {
                    super::ours_status(o.def)
                } else {
                    String::new()
                },
            ),
            _ => {
                let when = o.when(s.live);
                let tone = if matches!(when, When::Now | When::Reset) {
                    Tone::Now
                } else {
                    Tone::Later
                };
                let running = if o.wanted != o.running && !matches!(when, When::Now | When::Reset) {
                    format!("This run: {}.", o.text(o.running))
                } else {
                    super::ours_status(o.def)
                };
                (file::when(when), tone, running)
            }
        },
        None => (String::new(), Tone::Dim, String::new()),
    };
    let mut effect = wrap(&effect, (COLUMNS - 2) as usize);
    effect.resize(EFFECT_ROWS, String::new());
    for line in effect.into_iter().take(EFFECT_ROWS) {
        rows.push(row(Band::Plain, vec![span(1, line, effect_tone)]));
    }
    let line = s.menu.note.clone().unwrap_or(state_line);
    let ram = selected.is_some_and(|o| o.def.target == Target::RamAssist);
    rows.push(row(if ram {Band::Assist} else {Band::Plain}, vec![
        span(1, line, if ram && s.menu.note.is_none() {Tone::Dim} else {Tone::Later})
    ]));
    if s.menu.note.is_none() && s.manager.is_none() && selected.is_some_and(|o| o.def.target.in_block()) {
        let last = rows.len() - 1;
        rows[last] = row(
            Band::Plain,
            vec![span(
                1,
                "No hooks for this build: the title's settings are not changed.",
                Tone::Fixed,
            )],
        );
    }
    rows.push(rule());
    let hints = if s.menu.edit.is_some() && selected.is_some_and(|o| o.def.target == Target::FirstPersonFov) {
        "Left/Right adjust   Down reset   A/Enter save   B/Esc cancel"
    } else if s.menu.edit.is_some() {
        "Left/Right choose   A/Enter set   B/Esc cancel"
    } else {
        "Up/Down move   Left/Right page   A/Enter edit   F/Y pin   R RAM assist   Esc close"
    };
    rows.push(prompts::footer(s, hints));
    spawn::garage::decorate(s, &mut rows[1].spans);
    overlay::show(Panel {
        columns: COLUMNS,
        rows,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn poll_with_pad_ids(s: &mut State, held: u32, anything: bool, raw_vks: &[u8], ids: [u64; BACK_PADS]) -> bool {
        let pad = held & BACK_SOURCES & !BACK;
        poll_devices(s, held & !pad, pad, false, anything, raw_vks, ids)
    }

    fn poll(s: &mut State, held: u32, anything: bool, raw_vks: &[u8]) -> bool {
        let ids = s.menu.back_ids;
        poll_with_pad_ids(s, held, anything, raw_vks, ids)
    }

    fn open_menu() -> State {
        State {
            path: Default::default(),
            file: file::File::parse(""),
            opts: Vec::new(),
            menu: Menu { open: true, ..Menu::default() },
            manager: None,
            live: false,
            applied: false,
        }
    }

    pub(super) fn menu_with_options() -> State {
        let mut s = open_menu();
        s.opts = crate::settings::options(&s.path, &s.file);
        s
    }

    #[test]
    fn picture_and_hdr_fx_partition_the_visible_picture_settings() {
        let s = menu_with_options();
        let keys = |page| {
            on_page(&s, page).into_iter().map(|i| s.opts[i].def.key).collect::<Vec<_>>()
        };
        let visible = |page| {
            larp_game::settings::SETTINGS.iter()
                .filter(|def| def.page == page && !def.at_launch() && !def.ini_only()
                    && !def.key.starts_with("neural_rendering_"))
                .map(|def| def.key)
                .collect::<Vec<_>>()
        };
        let picture = keys(PICTURE_PAGE);
        let fx = keys(HDR_FX_PAGE);
        let mut actual = [picture.as_slice(), fx.as_slice()].concat();
        let mut expected = visible(Page::Picture);
        actual.sort_unstable();
        expected.sort_unstable();
        assert_eq!(actual, expected);
        assert!(actual.windows(2).all(|pair| pair[0] != pair[1]));
        assert_eq!(keys(UNTESTED_PAGE), visible(Page::Untested));
        assert!(keys(CONTROLS_PAGE).is_empty());

        assert!(picture.starts_with(&["display_mode", "frame_rate", "frame_pacing", "upscaler", "upscaler_mode"]));
        assert!(!picture.iter().any(|key| key.starts_with("hdr")));
        for key in ["ray_reconstruction", "frame_generation", "reflex"] {
            assert!(picture[..VISIBLE].contains(&key), "{key}");
        }
        assert!(fx.starts_with(&[
            "hdr", "hdr_peak_brightness", "hdr_black_level", "hdr_brightness", "hdr_paper_white",
        ]));
        for key in [
            "gamma", "first_person", "first_person_fov", "depth_of_field", "vignette",
            "aim_vignette", "dark_edges", "heat_haze", "motion_blur", "motion_blur_limit",
            "motion_blur_scale", "scaling_mode", "taa", "sync_interval", "rain_fix",
            "color_filter", "panel_scale", "panel_key", "perf_alerts",
        ] {
            assert!(fx.contains(&key), "{key}");
        }
        assert_eq!(picture_page("future_picture_option"), PICTURE_PAGE);
    }

    #[test]
    fn title_tabs_follow_navigation_from_spawn_in_visor_order() {
        for page in 0..PAGE_COUNT {
            let title = title_bar(page);
            assert_eq!(title.spans.len(), PAGE_COUNT);
            let mut end = 0;
            for (offset, span) in title.spans.iter().enumerate() {
                let tab = (SPAWN + offset) % PAGE_COUNT;
                assert_eq!(span.text, PAGE_NAMES[tab]);
                assert_eq!(span.tone, if tab == page { Tone::Value } else { Tone::Dim });
                assert!(span.column >= end);
                end = span.column + span.text.len() as u16;
                assert!(end <= COLUMNS);
            }
        }
    }

    #[test]
    fn page_keys_and_arrows_wrap_and_preserve_scroll_positions() {
        let mut s = menu_with_options();
        for page in PICTURE_PAGE..=CONTROLS_PAGE {
            assert_eq!(s.menu.page, page);
            assert_eq!((s.menu.cursor[page], s.menu.top[page]), (0, 0));
            act_on(&mut s, UP);
            assert!(s.menu.top[page] > 0);
            act_on(&mut s, NEXT_PAGE);
        }
        assert_eq!(s.menu.page, DRIVE);
        let positions = (s.menu.cursor, s.menu.top);
        for action in [PREV_PAGE, LEFT] {
            s.menu.page = DRIVE;
            for page in (PICTURE_PAGE..=CONTROLS_PAGE).rev().chain([QUICK]) {
                act_on(&mut s, action);
                assert_eq!(s.menu.page, page);
                assert_eq!((s.menu.cursor, s.menu.top), positions);
            }
            for page in PICTURE_PAGE..=CONTROLS_PAGE {
                act_on(&mut s, RIGHT);
                assert_eq!(s.menu.page, page);
                assert_eq!((s.menu.cursor, s.menu.top), positions);
            }
        }
    }

    #[test]
    fn fov_slider_activates_only_on_hdr_fx_while_its_row_is_visible() {
        let mut s = menu_with_options();
        show(&mut s);
        assert!(s.menu.slider.is_none());
        act_on(&mut s, NEXT_PAGE);
        show(&mut s);
        assert_eq!(s.menu.page, HDR_FX_PAGE);
        assert!(s.menu.slider.is_some());
        let row = on_page(&s, HDR_FX_PAGE)
            .iter()
            .position(|&i| s.opts[i].def.target == Target::FirstPersonFov)
            .unwrap();
        // Wrapping to the last row scrolls the slider out of mouse reach.
        act_on(&mut s, UP);
        show(&mut s);
        assert!(s.menu.top[HDR_FX_PAGE] > row);
        assert!(s.menu.slider.is_none());
        act_on(&mut s, DOWN);
        for _ in 0..row {
            act_on(&mut s, DOWN);
        }
        act_on(&mut s, CONFIRM);
        show(&mut s);
        assert!(s.menu.slider.is_some() && s.menu.edit.is_some());
        act_on(&mut s, CONFIRM);
        act_on(&mut s, NEXT_PAGE);
        show(&mut s);
        assert!(s.menu.slider.is_none());
        act_on(&mut s, PREV_PAGE);
        show(&mut s);
        assert_eq!(s.menu.cursor[HDR_FX_PAGE], row);
        assert!(s.menu.slider.is_some());
        overlay::hide();
    }

    #[test]
    fn automatic_pad_layout_is_one_switch_outside_the_action_list() {
        let rows = control_rows();
        assert_eq!(rows.iter().filter(|r| matches!(r, ControlRow::AutoPadLayout)).count(), 1);
        assert_eq!(control_choice_count(ControlRow::AutoPadLayout), 2);
        assert_eq!(control_choice_text(ControlRow::AutoPadLayout, 0), "off");
        assert_eq!(control_choice_text(ControlRow::AutoPadLayout, 1), "on");
        assert!(!mnk::CONTROLS.iter().any(|m| m.key == "AutoPadLayout"));
    }

    #[test]
    fn aircraft_switches_and_bindings_are_available_once_each() {
        let rows = control_rows();
        for row in [ControlRow::AircraftBumperYaw, ControlRow::AircraftTenkeyless] {
            assert_eq!(rows.iter().filter(|&&r| r == row).count(), 1);
            assert_eq!(control_choice_count(row), 2);
            assert_eq!(control_choice_text(row, 0), "off");
            assert_eq!(control_choice_text(row, 1), "on");
        }
        for key in ["AircraftRollLeft", "AircraftRollRight", "AircraftFire"] {
            assert_eq!(rows.iter().filter(|&&row| matches!(row, ControlRow::Bind(i)
                if mnk::CONTROLS[i].key == key)).count(), 1, "{key}");
        }
    }

    #[test]
    fn close_returns_gameplay_at_the_deadline_and_tracks_only_the_original_press() {
        for (action, keys) in [(TOGGLE, &[0x79][..]), (BACK, &[0x1b][..]), (PAD_BACK, &[][..])] {
            let mut s = open_menu();
            // Controls accepts Back without a settings file or picture rows.
            s.menu.page = CONTROLS_PAGE;
            assert!(poll(&mut s, action, true, keys));
            assert!(!s.menu.open);
            assert!(poll(&mut s, action, true, keys));
            s.menu.swallow.as_mut().unwrap().deadline = Instant::now();
            let mut moving = keys.to_vec();
            moving.push(b'W');
            assert!(!poll(&mut s, action | UP, true, &moving));
            assert_eq!(s.menu.swallow.as_ref().unwrap().sources, action);
            assert!(!poll(&mut s, UP, true, b"W"));
            assert!(s.menu.swallow.is_none());
            assert!(!poll(&mut s, 0, false, &[]));
            assert!(!poll(&mut s, BACK, true, &[0x1b]));
        }
    }

    #[test]
    fn boarding_allows_immediate_movement_and_entry_without_a_neutral_poll() {
        for keyboard in [false, true] {
            let mut s = open_menu();
            s.menu.page = GARAGE;
            s.menu.held = CONFIRM;
            close_with(&mut s, CONFIRM);
            let step = |s: &mut State, held| {
                let (key, pad) = if keyboard { (held, 0) } else { (0, held) };
                poll_devices(s, key, pad, false, true, &[], [0; BACK_PADS])
            };
            assert!(!step(&mut s, CONFIRM | UP));
            assert_eq!(s.menu.swallow.as_ref().unwrap().sources, CONFIRM);
            assert!(!step(&mut s, UP | PIN)); // walk + enter the vehicle
            assert!(s.menu.swallow.is_none());
            assert!(!step(&mut s, UP | CONFIRM));
            assert!(s.menu.swallow.is_none());
        }
    }

    #[test]
    fn closing_back_follows_only_continuous_visible_connections() {
        use crate::modules::gameinput::back_sample;
        let sample = |reports: &[(u64, bool)]| back_sample(true, Some((1, true)), true, reports);
        let hid = sample(&[(8, true)]);
        let replaced = sample(&[(7, true), (8, false)]);
        let disconnected = sample(&[(7, true)]);
        let overlap = back_sample(false, Some((1, true)), false, &[(8, true)]);
        let host = back_sample(false, Some((1, true)), false, &[]);
        let script = back_sample(false, None, true, &[]);
        let script_on_idle_pad = back_sample(false, Some((1, false)), true, &[]);
        assert_eq!(script_on_idle_pad.held, SCRIPT_BACK);
        let both = back_sample(false, Some((1, true)), true, &[]);
        assert_eq!(hid.held, PAD_BACK << 4);
        assert_eq!(sample(&[(7, false), (8, true)]).held, 0);
        assert_eq!(both.held, PAD_BACK | SCRIPT_BACK);
        assert_eq!(overlap.held, PAD_BACK | (PAD_BACK << 4));
        let read = |s: &mut State, b: BackPads| poll_with_pad_ids(s, b.held, b.held != 0, &[], b.ids);
        for (first, next, last, taken) in [
            (hid, hid, hid, true),
            (hid, replaced, replaced, false),
            (hid, replaced, hid, false),
            (hid, disconnected, disconnected, false),
            (overlap, host, host, true),
            (overlap, hid, hid, true),
            (host, both, script, false),
            (script, both, host, false),
            (script_on_idle_pad, both, host, false),
            (both, script, script, true),
            (host, host, back_sample(false, Some((2, true)), false, &[]), false),
            (both, hid, hid, false),
        ] {
            let mut s = open_menu();
            s.menu.page = CONTROLS_PAGE;
            assert!(read(&mut s, first));
            assert!(!s.menu.open);
            s.menu.swallow.as_mut().unwrap().deadline = Instant::now() + Duration::from_secs(3600);
            assert!(read(&mut s, next));
            s.menu.swallow.as_mut().unwrap().deadline = Instant::now();
            assert!(!read(&mut s, last));
            assert_eq!(s.menu.swallow.is_some(), taken, "{first:?} -> {next:?} -> {last:?}");
        }
    }

    fn poll_back(s: &mut State, sources: u32) -> bool {
        let keys: &[u8] = if sources & BACK != 0 { &[0x1b] } else { &[] };
        poll(s, sources, sources != 0, keys)
    }

    #[test]
    fn back_handoff_without_a_neutral_poll_keeps_only_the_grace_period() {
        for (first, second) in [(BACK, PAD_BACK), (PAD_BACK, BACK), (PAD_BACK, PAD_BACK << 1)] {
            let mut s = open_menu();
            s.menu.page = CONTROLS_PAGE;
            assert!(poll_back(&mut s, first));
            assert!(!s.menu.open);
            assert!(poll_back(&mut s, second));
            s.menu.swallow.as_mut().unwrap().deadline = Instant::now();
            assert!(!poll_back(&mut s, second));
            assert!(s.menu.swallow.is_none());
        }
    }

    #[test]
    fn back_handoff_during_overlap_waits_only_for_continuous_closing_presses() {
        for (first, second) in [(BACK, PAD_BACK), (PAD_BACK, BACK), (PAD_BACK << 4, PAD_BACK << 1)] {
            let mut s = open_menu();
            s.menu.page = CONTROLS_PAGE;
            assert!(poll_back(&mut s, first));
            s.menu.swallow.as_mut().unwrap().deadline = Instant::now();
            assert!(!poll_back(&mut s, first | second));
            assert_eq!(s.menu.swallow.as_ref().unwrap().sources, first);
            assert!(!poll_back(&mut s, second));
            assert!(s.menu.swallow.is_none());

            // Both closed together. Once released, the first button cannot
            // take over again when the second is finally released.
            let mut s = open_menu();
            s.menu.page = CONTROLS_PAGE;
            assert!(poll_back(&mut s, first | second));
            s.menu.swallow.as_mut().unwrap().deadline = Instant::now();
            assert!(!poll_back(&mut s, second));
            assert!(!poll_back(&mut s, first | second));
            assert_eq!(s.menu.swallow.as_ref().unwrap().sources, second);
            assert!(!poll_back(&mut s, first));
            assert!(s.menu.swallow.is_none());
        }
    }

    #[test]
    fn back_handoff_does_not_turn_edit_cancel_into_a_second_navigation_press() {
        let mut s = open_menu();
        // Redraw an in-memory settings row without loading live bindings.
        s.opts = crate::settings::options(&s.path, &s.file);
        s.opts.retain(|o| o.def.key == "reflection_quality");
        s.menu.page = UNTESTED_PAGE;
        s.menu.edit = Some(0);
        assert!(poll_back(&mut s, PAD_BACK));
        assert!(s.menu.open && s.menu.edit.is_none());
        let mut ids = [0; BACK_PADS];
        ids[0] = 7;
        assert!(poll_with_pad_ids(&mut s, PAD_BACK, true, &[], ids));
        assert!(s.menu.open);
        assert!(poll_back(&mut s, PAD_BACK | BACK));
        assert!(poll_back(&mut s, BACK));
        assert!(s.menu.open);
        assert!(poll_back(&mut s, 0));
        assert!(poll_back(&mut s, BACK));
        assert!(!s.menu.open);
    }

    #[test]
    fn a_neutral_poll_releases_immediately_but_drift_and_unrelated_holds_are_bounded() {
        let mut s = open_menu();
        assert!(poll(&mut s, TOGGLE, true, &[0x79]));
        assert!(!poll(&mut s, 0, false, &[]));
        assert!(!poll(&mut s, 0, true, b"W"));

        // A trigger or mild drift contributes only to "anything". Larger
        // left-stick drift also contributes a menu direction.
        for (held, keys) in [(0, &[][..]), (UP, &[][..]), (0, &b"W"[..]), (BACK, &[0x1b][..])] {
            let mut s = open_menu();
            assert!(poll(&mut s, TOGGLE | held, true, &[0x79]));
            assert!(poll(&mut s, held, true, keys));
            s.menu.swallow.as_mut().unwrap().deadline = Instant::now();
            assert!(!poll(&mut s, held, true, keys));
            assert!(s.menu.swallow.is_none());
            assert!(!poll(&mut s, held, true, keys));
        }
    }

    #[test]
    fn reopening_cancels_the_previous_hold_and_a_new_back_press_is_not_the_old_one() {
        let mut s = open_menu();
        assert!(poll(&mut s, TOGGLE, true, &[0x79]));
        assert!(poll(&mut s, 0, true, &[]));
        assert!(poll(&mut s, TOGGLE, true, &[0x79]));
        assert!(s.menu.open && s.menu.swallow.is_none());
        assert!(poll(&mut s, 0, false, &[]));
        s.menu.page = CONTROLS_PAGE;
        assert!(poll(&mut s, PAD_BACK, true, &[]));
        assert!(poll(&mut s, 0, true, &[]));
        s.menu.swallow.as_mut().unwrap().deadline = Instant::now();
        assert!(!poll(&mut s, PAD_BACK, true, &[]));
    }

    #[test]
    fn escape_cancels_even_when_confirm_releases_in_the_same_poll() {
        for confirm in [0, CONFIRM] {
            let mut s = open_menu();
            s.menu.rebind = Some(Rebind { wait_release: true, ..Default::default() });
            assert!(poll(&mut s, CONFIRM, true, &[0x0d]));
            assert!(poll(&mut s, confirm | BACK, true, &[0x1b]));
            assert!(s.menu.open && s.menu.rebind.is_none());
            assert_eq!(s.menu.note.as_deref(), Some("Rebind cancelled."));
            assert!(poll(&mut s, BACK, true, &[0x1b, b'K']));
            assert!(s.menu.open && s.menu.rebind.is_none());
        }
    }

    #[test]
    fn escape_beats_a_fresh_key_and_click_on_release_or_during_rebind() {
        use windows_sys::Win32::UI::WindowsAndMessaging::WM_LBUTTONDOWN;

        // The bindings store and mouse queue are process-wide. An empty file
        // loads built-in defaults. Block the atomic writer even on regression.
        const CHILD: &str = "LARP_TEST_REBIND_ESCAPE";
        let Some(root) = std::env::var_os(CHILD) else {
            let root = std::env::temp_dir().join(format!("larp-rebind-{}", std::process::id()));
            std::fs::create_dir(&root).unwrap();
            let path = root.join("bindings.ini");
            std::fs::File::create_new(&path).unwrap();
            let blocker = path.with_extension("ini.new");
            std::fs::create_dir(&blocker).unwrap();
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", std::thread::current().name().unwrap(), "--nocapture"])
                .env(CHILD, &root)
                .env("LARP_MNK", "1")
                .env("LARP_MNK_BINDINGS", &path)
                .env("LARP_DATA_DIR", &path)
                .output();
            std::fs::remove_dir(blocker).unwrap();
            std::fs::remove_file(path).unwrap();
            std::fs::remove_dir(root).unwrap();
            let output = output.unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(
                output.status.success() && stdout.contains("1 passed;"),
                "{stdout}{}",
                String::from_utf8_lossy(&output.stderr)
            );
            return;
        };
        let root = std::path::PathBuf::from(root);
        let path = root.join("bindings.ini");
        assert_eq!(root.parent(), Some(std::env::temp_dir().as_path()));
        assert_eq!(std::env::var_os("LARP_MNK_BINDINGS").as_deref(), Some(path.as_os_str()));
        assert!(path.is_file() && path.with_extension("ini.new").is_dir());
        assert_eq!(mnk::bindings_path(), Some(path));

        let mut s = open_menu();
        s.menu.page = CONTROLS_PAGE;
        s.menu.cursor[CONTROLS_PAGE] = control_rows().iter()
            .position(|r| matches!(r, ControlRow::Bind(0))).unwrap();
        crate::modules::gameinput::set_perf_key(0x7b);
        assert!(poll(&mut s, CONFIRM, true, &[0x0d]));
        assert!(poll(&mut s, 0, false, &[]));
        assert!(poll(&mut s, 0, true, &[0x7b]));
        assert!(s.menu.rebind.is_none());
        assert!(s.menu.note.as_deref().unwrap().contains("performance overlay"));
        crate::modules::gameinput::set_perf_key(0x78);

        for (capturing, click) in [(false, false), (true, false), (true, true)] {
            let mut s = open_menu();
            s.menu.page = CONTROLS_PAGE;
            s.menu.cursor[CONTROLS_PAGE] = control_rows()
                .iter()
                .position(|r| matches!(r, ControlRow::Bind(0)))
                .unwrap();
            assert!(poll(&mut s, CONFIRM, true, &[0x0d, b'W']));
            assert!(s.menu.rebind.as_ref().unwrap().wait_release);
            if capturing {
                assert!(poll(&mut s, 0, true, b"W"));
                assert!(!s.menu.rebind.as_ref().unwrap().wait_release);
            }
            if click {
                assert_eq!(mnk::window_message(std::ptr::null_mut(), WM_LBUTTONDOWN, 0, 0), Some(0));
            }
            // K precedes Escape so ordinary first-key selection would try to save.
            assert!(poll(&mut s, BACK, true, &[b'W', b'K', 0x1b]));
            assert!(s.menu.open && s.menu.rebind.is_none());
            // A save attempt, including a failed one, reports a different note.
            assert_eq!(s.menu.note.as_deref(), Some("Rebind cancelled."));
            assert_eq!(mnk::take_rebind_mouse_vk(), None);
            assert!(poll(&mut s, BACK, true, &[b'W', b'K', 0x1b]));
            assert!(s.menu.open);

            // Start another edit without releasing W or K. Neither key nor
            // the cancelled click may complete it, even after both keys lift.
            assert!(poll(&mut s, CONFIRM, true, &[0x0d, b'W', b'K']));
            assert!(poll(&mut s, 0, true, b"WK"));
            assert!(poll(&mut s, 0, true, b"WK"));
            assert!(poll(&mut s, 0, false, &[]));
            let rb = s.menu.rebind.as_mut().unwrap();
            assert!(!rb.wait_release);
            assert_eq!(rb.next_key(b"K"), Some(b'K'));
            assert!(poll(&mut s, BACK, true, &[0x1b]));
            assert_eq!(s.menu.note.as_deref(), Some("Rebind cancelled."));
        }
    }

    #[test]
    fn rebind_skips_fullscreen_in_either_release_order_but_accepts_standalone_keys() {
        for alt in [0x12, 0xA4, 0xA5] {
            for last in [alt, 0x0D] {
                let mut rb = Rebind::default();
                assert_eq!(rb.next_key(&[alt]), None);
                assert_eq!(rb.next_key(&[alt, 0x0D]), None);
                assert_eq!(rb.next_key(&[last]), None);
                assert_eq!(rb.next_key(&[]), None);
                assert_eq!(rb.next_key(&[0x0D]), Some(0x0D));
            }
            let mut rb = Rebind::default();
            assert_eq!(rb.next_key(&[alt]), None);
            assert_eq!(rb.next_key(&[]), Some(alt));
        }
    }

    #[test]
    fn losing_focus_ends_a_rebind_and_ignores_what_is_still_held_on_return() {
        let mut s = menu_with_options();
        s.menu.page = CONTROLS_PAGE;
        s.menu.rebind = Some(Rebind { pending_alt: Some(0xA4), ..Default::default() });
        s.menu.repeat = Some((DOWN, Instant::now()));
        suspend_menu(&mut s);
        assert!(s.menu.open && s.menu.rebind.is_none() && s.menu.repeat.is_none());
        assert_eq!(s.menu.note.as_deref(), Some("Rebind cancelled."));
        assert!(poll(&mut s, NEXT_PAGE | TOGGLE | PAD_BACK | DOWN, true, b"W"));
        assert!(s.menu.open && s.menu.page == CONTROLS_PAGE && s.menu.repeat.is_none());
        assert!(poll(&mut s, 0, false, &[]));
        assert!(poll(&mut s, NEXT_PAGE, true, &[]));
        assert_ne!(s.menu.page, CONTROLS_PAGE);
    }

    #[test]
    fn rebind_ignores_preexisting_keys_and_f10_can_always_close() {
        let mut s = open_menu();
        s.menu.rebind = Some(Rebind { wait_release: true, ..Default::default() });
        assert!(poll(&mut s, CONFIRM, true, &[0x0d, b'W']));
        assert!(poll(&mut s, 0, true, b"W"));
        let rb = s.menu.rebind.as_mut().unwrap();
        assert!(!rb.wait_release);
        assert_eq!(rb.next_key(b"W"), None);
        assert_eq!(rb.next_key(&[b'W', 0x10, b'K']), Some(b'K'));
        assert_eq!(rb.next_key(&[]), None);
        assert_eq!(rb.next_key(b"W"), Some(b'W'));
        // Escape cancels the rebind. A held Escape must not close the menu too.
        assert!(poll(&mut s, BACK, true, &[0x1b]));
        assert!(s.menu.open && s.menu.rebind.is_none());
        assert!(poll(&mut s, BACK, true, &[0x1b]));
        assert!(s.menu.open);
        assert!(poll(&mut s, BACK | TOGGLE, true, &[0x1b, 0x79]));
        assert!(!s.menu.open);
        for wait_release in [false, true] {
            let mut s = open_menu();
            s.menu.rebind = Some(Rebind { wait_release, ..Default::default() });
            assert!(poll(&mut s, CONFIRM | TOGGLE, true, &[0x0d, 0x79]));
            assert!(!s.menu.open && s.menu.rebind.is_none());
            s.menu.swallow.as_mut().unwrap().deadline = Instant::now();
            assert!(!poll(&mut s, TOGGLE, true, &[0x79]));
            assert_eq!(s.menu.swallow.as_ref().unwrap().sources, TOGGLE);
            assert!(!poll(&mut s, CONFIRM, true, &[0x0d]));
        }
    }

    #[test]
    fn reflection_quality_waits_for_restart_in_both_directions() {
        use crate::settings::{BLOCK_SIZE, applying, load};
        use std::sync::atomic::Ordering;

        // load and applying touch process-wide settings shared with other tests.
        const CHILD: &str = "LARP_TEST_REFLECTION_RESTART";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", std::thread::current().name().unwrap(), "--nocapture"])
                .env(CHILD, "1")
                .output()
                .unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(
                output.status.success() && stdout.contains("1 passed;"),
                "{stdout}{}",
                String::from_utf8_lossy(&output.stderr)
            );
            return;
        }

        let root = std::env::temp_dir().join(format!("larp-reflections-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let path = root.join("settings.ini");
        std::fs::write(&path, "[untested]\nreflection_quality = default\n").unwrap();
        let apply = |title: i32| {
            let mut block = [0u8; BLOCK_SIZE];
            block[0x4c4..0x4c8].copy_from_slice(&title.to_le_bytes());
            // SAFETY: this test owns a complete, writable settings block.
            unsafe { applying(block.as_mut_ptr()) };
            i32::from_le_bytes(block[0x4c4..0x4c8].try_into().unwrap())
        };
        load(path.clone());
        assert_eq!(apply(0), 0);
        for (actions, saved, title, current, next) in [
            (&[LEFT][..], "ultra", 0, 0, 3),
            (&[RIGHT, RIGHT][..], "low", 1, 3, 0),
            (&[LEFT][..], "default", 1, 0, 1),
        ] {
            {
                let mut guard = state();
                let s = guard.as_mut().unwrap();
                s.live = true;
                s.menu.page = UNTESTED_PAGE;
                let rows = on_page(s, UNTESTED_PAGE);
                let row = rows.iter()
                    .position(|&i| s.opts[i].def.key == "reflection_quality")
                    .unwrap();
                s.menu.cursor[UNTESTED_PAGE] = row;
                act_on(s, CONFIRM);
                for &action in actions {
                    act_on(s, action);
                }
                act_on(s, CONFIRM);
                let opt = &s.opts[rows[row]];
                assert_eq!(when_text(opt.when(s.live)).0, "next start");
                assert_ne!(opt.wanted, opt.running);
                assert_eq!(opt.queued, None);
                assert!(!QUEUED.load(Ordering::Acquire));
            }
            assert_eq!(apply(title), current);
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                format!("[untested]\nreflection_quality = {saved}\n")
            );
            load(path.clone());
            assert_eq!(apply(1), next);
        }

        let mut guard = state();
        let s = guard.as_mut().unwrap();
        s.live = true;
        for (key, when) in [("mirror_quality", When::Reset), ("particle_quality", When::Now)] {
            let i = s.opts.iter().position(|o| o.def.key == key).unwrap();
            assert_eq!(s.opts[i].when(s.live), when);
            change(s, i, Some(1));
            assert_eq!(s.opts[i].queued, Some(Some(1)));
            assert!(QUEUED.swap(false, Ordering::AcqRel));
        }
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(root).unwrap();
    }

    #[test]
    fn the_limiter_row_fits_and_follows_the_advisor() {
        let r = settings_intro("Favorites".into(), 0, 0, false);
        assert_eq!(r.band, Band::Plain);
        assert_eq!(r.spans[0].text, "Favorites");
        assert_eq!(r.spans[1].text, "0/0");
        let header = settings_intro("Performance".into(), 4, 21, true);
        assert_eq!(header.spans[1].text, "5/21");
        assert!(header.spans[0].text.len() + 1 < usize::from(header.spans[1].column));
        // Drawing records the advisor's generation, so the menu redraws
        // only when the summary moves.
        let mut s = open_menu();
        s.menu.limiter_seen = u64::MAX;
        show(&mut s);
        assert_ne!(s.menu.limiter_seen, u64::MAX);
        s.menu.page = CONTROLS_PAGE;
        s.menu.limiter_seen = u64::MAX;
        show(&mut s);
        assert_ne!(s.menu.limiter_seen, u64::MAX);
        overlay::hide();
    }

    #[test]
    fn upscaler_mode_default_fits_and_resets_without_baking_in_the_profile() {
        use crate::console::{self, Console};
        // The profile and frame-reset hooks are process-wide.
        const CHILD: &str = "LARP_TEST_F10_UPSCALER";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", std::thread::current().name().unwrap(), "--nocapture"])
                .env(CHILD, "1")
                .output().unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(output.status.success() && stdout.contains("1 passed;"), "{stdout}{}", String::from_utf8_lossy(&output.stderr));
            return;
        }
        let mut s = open_menu();
        s.path = std::env::temp_dir().join(format!("larp-upscaler-menu-{}.ini", std::process::id()));
        let contents = "[picture]\nupscaler = off\nupscaler_mode = performance\n";
        std::fs::write(&s.path, contents).unwrap();
        s.file = file::File::parse(contents);
        s.opts = crate::settings::options(&s.path, &s.file);
        let i = s.opts.iter().position(|o| o.def.target == Target::UpscalerScale).unwrap();
        s.opts[i].env = None;
        let def = s.opts[i].def;
        assert!(on_page(&s, PICTURE_PAGE).contains(&i));
        assert!(wrap(def.about, (COLUMNS - 2) as usize).len() <= ABOUT_ROWS);
        assert!(def.label.len() < usize::from(VALUE_AT - LABEL_AT));
        for (profile, label) in [
            (Console::SeriesX, "default (performance)"),
            (Console::SeriesS, "default (quality)"),
            (Console::SeriesX, "default (performance)"),
        ] {
            console::set(profile);
            assert_eq!(s.opts[i].text(None), label);
            assert!(format!("< {label} >").len() < usize::from(WHEN_AT - VALUE_AT));
            assert_eq!(s.opts[i].text(s.opts[i].wanted), "performance");
        }
        console::set(Console::SeriesS);
        let mut request = 0_u8;
        larp_gpu::dlss::reset_hooked(&raw mut request as usize);
        larp_gpu::dlss::render_thread_hooked();
        assert_eq!(s.opts[i].when(s.live), When::Reset);
        let performance = s.opts[i].wanted;
        for choice in [None, performance, None] {
            change(&mut s, i, choice);
            assert_eq!(s.opts[i].running, choice);
            assert_eq!(s.opts[i].text(choice), if choice.is_some() { "performance" } else { "default (quality)" });
            let saved = std::fs::read_to_string(&s.path).unwrap();
            assert!(saved.contains("upscaler = off"));
            assert_eq!(crate::settings::options(&s.path, &file::File::parse(&saved))[i].running, choice);
        }
        std::fs::remove_file(s.path).unwrap();
    }

    #[test]
    fn rain_fix_changes_live_and_reset_restores_the_launcher_default() {
        let mut s = open_menu();
        s.path = std::env::temp_dir().join(format!("larp-rain-menu-{}.ini", std::process::id()));
        let contents = "[picture]\nrain_fix = default\n; keep\n";
        std::fs::write(&s.path, contents).unwrap();
        s.file = file::File::parse(contents);
        s.opts = crate::settings::options(&s.path, &s.file);
        let i = s.opts.iter().position(|o| o.def.target == Target::RainFix).unwrap();
        assert!(on_page(&s, HDR_FX_PAGE).contains(&i));
        assert_eq!(s.opts[i].when(false), When::Now);
        assert_eq!(s.opts[i].written(), None);
        for (pick, expected) in [(Some(1), Some(true)), (Some(0), Some(false)), (None, None)] {
            change(&mut s, i, pick);
            assert_eq!(crate::settings::rain_fix(), expected);
            let saved = std::fs::read_to_string(&s.path).unwrap();
            assert!(saved.contains("; keep"));
            let reread = crate::settings::options(&s.path, &file::File::parse(&saved));
            assert_eq!(reread[i].running, pick);
        }
        std::fs::remove_file(s.path).unwrap();
    }

    #[test]
    fn rc3_live_settings_preserve_locks_and_undo_unconfirmed_previews() {
        use crate::modules::gameinput::is_perf_key;
        use larp_gpu::{color_filter, frame};
        // Live keys and GPU settings are shared across the process.
        const CHILD: &str = "LARP_TEST_RC3_LIVE";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", std::thread::current().name().unwrap(), "--nocapture"])
                .env(CHILD, "1")
                .env("LARP_PANEL_KEY", "F10")
                .env("LARP_FRAME_PACING", "0")
                .env("LARP_RAIN_FIX", " On ")
                .env_remove("LARP_COLOR_FILTER")
                .output().unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(output.status.success() && stdout.contains("1 passed;"), "{stdout}{}", String::from_utf8_lossy(&output.stderr));
            return;
        }
        let mut s = open_menu();
        s.path = std::env::temp_dir().join(format!("larp-live-settings-{}.ini", std::process::id()));
        let contents = "[picture]\nframe_pacing = on\npanel_key = f12\ncolor_filter = 0%\n; keep\n";
        std::fs::write(&s.path, contents).unwrap();
        s.file = file::File::parse(contents);
        s.opts = crate::settings::options(&s.path, &s.file);
        let find = |target| s.opts.iter().position(|o| o.def.target == target).unwrap();
        let pacing = find(Target::FramePacing);
        let key = find(Target::PanelKey);
        let color = find(Target::ColorFilter);
        assert_eq!(s.opts[find(Target::RainFix)].text(None), "launcher (on)");
        assert_eq!(s.opts[color].number(37.0), "37%");
        assert!(s.opts[key].env.is_none()); // F10 stays reserved for settings.
        for i in [key, pacing, color] {
            let opt = &s.opts[i];
            crate::settings::ours(opt.def.target, opt.written());
        }
        assert!(is_perf_key(0x7b) && !is_perf_key(0x79));
        assert!(!frame::frame_pacing());
        let select = |s: &mut State, page, i| {
            s.menu.page = page;
            s.menu.cursor[page] = on_page(s, page).iter().position(|&o| o == i).unwrap();
        };
        select(&mut s, PICTURE_PAGE, pacing);
        act_on_standard(&mut s, CONFIRM);
        assert!(s.menu.edit.is_none() && s.menu.note.as_deref().unwrap().contains("LARP_FRAME_PACING"));
        assert_eq!(std::fs::read_to_string(&s.path).unwrap(), contents);
        s.opts[pacing].env = None;
        for (pick, on) in [(Some(0), false), (Some(1), true), (Some(0), false), (None, true)] {
            change(&mut s, pacing, pick);
            assert_eq!(frame::frame_pacing(), on);
        }

        select(&mut s, HDR_FX_PAGE, key);
        act_on_standard(&mut s, CONFIRM);
        act_on_standard(&mut s, RIGHT);
        assert!(is_perf_key(0x2d));
        assert!(std::fs::read_to_string(&s.path).unwrap().contains("panel_key = f12"));
        act_on_standard(&mut s, BACK);
        assert!(is_perf_key(0x7b));
        act_on_standard(&mut s, CONFIRM);
        act_on_standard(&mut s, LEFT);
        act_on_standard(&mut s, CONFIRM);
        assert!(is_perf_key(0x7a));
        assert!(std::fs::read_to_string(&s.path).unwrap().contains("panel_key = f11"));
        change(&mut s, key, None);
        assert!(is_perf_key(0x78));

        select(&mut s, HDR_FX_PAGE, color);
        for percent in [25, 50, 75, 100] {
            act_on_standard(&mut s, CONFIRM);
            act_on_standard(&mut s, RIGHT);
            assert_eq!(color_filter::reduction_percent(), percent);
            act_on_standard(&mut s, CONFIRM);
            let saved = std::fs::read_to_string(&s.path).unwrap();
            assert!(saved.contains(&format!("color_filter = {percent}%")));
            assert!(saved.contains("; keep") && saved.contains("panel_key = default"));
        }
        act_on_standard(&mut s, CONFIRM);
        act_on_standard(&mut s, RIGHT);
        assert_eq!(color_filter::reduction_percent(), 0);
        close(&mut s);
        assert_eq!(color_filter::reduction_percent(), 100);
        change(&mut s, color, None);
        assert_eq!(color_filter::reduction_percent(), 0);
        assert!(!QUEUED.load(std::sync::atomic::Ordering::Acquire));
        std::fs::remove_file(s.path).unwrap();
    }

    #[test]
    fn neural_rendering_round_trips_launcher_and_f10_choices() {
        use crate::settings::options;
        use larp_gpu::dlss::nr;

        let mut s = open_menu();
        s.path = std::env::temp_dir().join(format!("larp-nr-menu-{}.ini", std::process::id()));
        let launcher = "[picture]
neural_rendering = off
neural_rendering_scale = 75%
neural_rendering_passes = 2x
neural_rendering_style = standard
neural_rendering_strength = 60%
neural_rendering_detail = 50%
neural_rendering_local_tone = 75%
neural_rendering_skin_detail = 25%
neural_rendering_auto_mask = off
neural_rendering_preset = B
; keep";
        std::fs::write(&s.path, launcher).unwrap();
        s.file = file::File::parse(launcher);
        s.opts = options(&s.path, &s.file);
        let find = |target| s.opts.iter().position(|o| o.def.target == target).unwrap();
        let on = find(Target::NeuralRendering);
        let scale = find(Target::NeuralRenderingScale);
        let passes = find(Target::NeuralRenderingPasses);
        let style = find(Target::NeuralRenderingStyle);
        let strength = find(Target::NeuralRenderingStrength);
        let detail = find(Target::NeuralRenderingDetail);
        let local_tone = find(Target::NeuralRenderingLocalTone);
        let skin_detail = find(Target::NeuralRenderingSkinDetail);
        let auto_mask = find(Target::NeuralRenderingAutoMask);
        let preset = find(Target::NeuralRenderingPreset);
        let all = [
            on,
            scale,
            passes,
            style,
            strength,
            detail,
            local_tone,
            skin_detail,
            auto_mask,
            preset,
        ];
        for index in all {
            let opt = &s.opts[index];
            assert_eq!(on_page(&s, PICTURE_PAGE).contains(&index), index == on);
            assert!(wrap(opt.def.about, (COLUMNS - 2) as usize).len() <= ABOUT_ROWS);
            assert!(opt.def.label.chars().count() < usize::from(VALUE_AT - LABEL_AT));
            assert!(opt.def.env.is_none());
            assert_eq!(opt.when(false), When::Now);
            crate::settings::ours(opt.def.target, opt.written());
        }
        assert!(!nr::asked());
        assert_eq!(nr::scale(), 0.75);
        assert_eq!(nr::passes(), 2);
        assert_eq!(nr::style(), nr::STYLE_STANDARD);
        assert_eq!(nr::strength(), 0.6);
        assert_eq!(nr::detail(), 0.5);
        assert_eq!(nr::local_tone(), 0.75);
        assert_eq!(nr::skin_detail(), 0.25);
        assert!(!nr::auto_mask());
        assert_eq!(nr::preset(), nr::PRESET_B);
        change(&mut s, on, Some(1));
        let rows = on_page(&s, PICTURE_PAGE);
        for index in all { assert!(rows.contains(&index)); }
        assert_eq!(s.opts[style].text(Some(0)), "Natural");
        assert_eq!(s.opts[style].text(Some(1)), "Standard");
        assert_eq!(s.opts[style].text(Some(2)), "Cinematic");
        change(&mut s, scale, Some(2));
        change(&mut s, passes, Some(2));
        change(&mut s, style, Some(2));
        change(&mut s, strength, Some(3));
        change(&mut s, detail, Some(3));
        change(&mut s, local_tone, Some(2));
        change(&mut s, skin_detail, Some(4));
        change(&mut s, auto_mask, Some(1));
        change(&mut s, preset, Some(1));
        assert!(nr::asked());
        assert_eq!(nr::scale(), 0.5);
        assert_eq!(nr::passes(), 3);
        assert_eq!(nr::style(), nr::STYLE_CINEMATIC);
        assert_eq!(nr::strength(), 0.4);
        assert_eq!(nr::detail(), 0.25);
        assert_eq!(nr::local_tone(), 0.5);
        assert_eq!(nr::skin_detail(), 0.75);
        assert!(nr::auto_mask());
        assert_eq!(nr::preset(), nr::PRESET_A);
        assert!(nr::status().chars().count() <= usize::from(COLUMNS - 2));
        let saved = std::fs::read_to_string(&s.path).unwrap();
        assert!(saved.contains("; keep"));
        let reread = options(&s.path, &file::File::parse(&saved));
        assert_eq!(reread[on].written(), Some(1.0));
        assert_eq!(reread[scale].written(), Some(0.5));
        assert_eq!(reread[passes].written(), Some(3.0));
        assert_eq!(reread[style].written(), Some(2.0));
        assert_eq!(reread[strength].written(), Some(0.4));
        assert_eq!(reread[detail].written(), Some(0.25));
        assert_eq!(reread[local_tone].written(), Some(0.5));
        assert_eq!(reread[skin_detail].written(), Some(0.75));
        assert_eq!(reread[auto_mask].written(), Some(1.0));
        assert_eq!(reread[preset].written(), Some(1.0));
        for index in all {
            change(&mut s, index, None);
        }
        assert!(!nr::asked());
        assert_eq!(nr::scale(), 1.0);
        assert_eq!(nr::passes(), 1);
        assert_eq!(nr::style(), nr::STYLE_NATURAL);
        assert_eq!(nr::strength(), 1.0);
        assert_eq!(nr::detail(), 1.0);
        assert_eq!(nr::local_tone(), 0.0);
        assert_eq!(nr::skin_detail(), -1.0);
        assert!(nr::auto_mask());
        assert_eq!(nr::preset(), nr::PRESET_AUTO);
        std::fs::remove_file(s.path).unwrap();
    }

    /// The screen effects' help texts carry their warnings: each is shown whole in the
    /// panel's rows for it, and each label fits before the value's column.
    #[test]
    fn the_screen_effects_help_fits_the_panel() {
        for key in ["depth_of_field", "vignette", "aim_vignette", "dark_edges", "heat_haze"] {
            let def = larp_game::settings::SETTINGS.iter().find(|s| s.key == key).expect(key);
            let about = wrap(def.about, (COLUMNS - 2) as usize);
            assert!(about.len() <= ABOUT_ROWS, "{key}: {about:?}");
            assert!(def.about.starts_with("Experimental"), "{key}");
            assert!(def.label.chars().count() < usize::from(VALUE_AT - LABEL_AT), "{key}");
        }
    }
}

#[cfg(test)]
mod integration {
    use super::*;
    use std::fs;

    // This exercises the real F10 input path in a private process, without
    // touching the player's menu, settings, controller bindings or save data.
    #[test]
    fn shortcuts_profiles_and_manual_route() {
        const CHILD: &str = "LARP_TEST_MENU_ROUTES";
        if std::env::var_os(CHILD).is_none() {
            let result = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    std::thread::current().name().unwrap(),
                    "--nocapture",
                ])
                .env(CHILD, "1")
                .env_remove("LARP_TRAFFIC_DENSITY")
                .env_remove("LARP_CROWD_DENSITY")
                .env_remove("LARP_FIRST_PERSON_FOV")
                .output()
                .unwrap();
            assert!(
                result.status.success()
                    && String::from_utf8_lossy(&result.stdout).contains("1 passed;"),
                "{}{}",
                String::from_utf8_lossy(&result.stdout),
                String::from_utf8_lossy(&result.stderr)
            );
            return;
        }
        let dir = std::env::temp_dir().join(format!("vodka-quick-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let files = dir.join("ram-assist");
        fs::create_dir(&files).unwrap();
        let path = dir.join("settings.ini");
        let pins = files.join("favorites.txt");
        let points = files.join("checkpoints.txt");
        let input_file = "Pier|10|20|30|0\nPark|0|20|10|1.2\n";
        fs::write(&points, input_file).unwrap();
        let original = "[picture]\n; preserve\ntraffic_density = 40%\ncrowd_density = default\n";
        fs::write(&path, original).unwrap();
        let press = |a| {
            assert!(input(a, true));
            input(0, false);
        };
        let page = || state().as_ref().unwrap().menu.page;
        let page_at = || {
            let guard = state();
            let m = &guard.as_ref().unwrap().menu;
            m.cursor[m.page]
        };
        crate::settings::load(path.clone());
        assert!(!input(PIN | ROUTE_KEY | QUICK_KEY | SPAWN_KEY | PERFORMANCE_KEY, true));
        input(0, false);
        press(TOGGLE);
        assert_eq!(page(), SPAWN);
        press(PERFORMANCE_KEY);
        assert_eq!(page(), 0);
        press(QUICK_KEY);
        assert_eq!(page(), QUICK);
        assert!(!pins.exists());
        press(PIN);
        let text = fs::read_to_string(&pins).unwrap();
        assert!(!text.contains("ram_assist"));
        assert!(text.contains("first_person"));
        press(BACK);
        crate::settings::load(path.clone());
        press(TOGGLE);
        press(PERFORMANCE_KEY);
        press(LEFT);
        assert_eq!(page(), QUICK);
        assert_eq!(state().as_ref().unwrap().menu.pins.items.len(), 5);
        for _ in 0..5 {
            press(PIN);
        }
        assert_eq!(fs::read_to_string(&pins).unwrap(), "");
        press(RIGHT);
        assert_eq!(page(), PICTURE_PAGE);
        press(NEXT_PAGE);
        assert_eq!(page(), HDR_FX_PAGE);
        let row = {
            let guard = state();
            let s = guard.as_ref().unwrap();
            on_page(s, HDR_FX_PAGE)
                .iter()
                .position(|&i| s.opts[i].def.key == "first_person_fov")
                .unwrap()
        };
        for _ in 0..row {
            press(DOWN);
        }
        press(PIN);
        press(QUICK_KEY);
        assert_eq!(page_at(), 0);
        assert_eq!(fs::read_to_string(&pins).unwrap(), "first_person_fov\n");
        press(CONFIRM);
        press(RIGHT);
        press(BACK);
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
        // Do not replace concurrent user edits to the favorite list.
        fs::write(&pins, "frame_rate\n").unwrap();
        press(PIN);
        assert_eq!(fs::read_to_string(&pins).unwrap(), "frame_rate\n");
        assert_eq!(state().as_ref().unwrap().menu.pins.items.len(), 1);
        press(ROUTE_KEY);
        assert_eq!(page(), ROUTES);
        press(CONFIRM);
        assert_eq!(page_at(), 4);
        press(TOGGLE);
        assert!(state().as_ref().unwrap().menu.routes.is_running());
        press(TOGGLE);
        press(CONFIRM);
        assert_eq!(page_at(), 5);
        press(CONFIRM);
        assert_eq!(page_at(), 2);
        press(CONFIRM);
        assert!(!state().as_ref().unwrap().menu.routes.is_running());
        assert_eq!(state().as_ref().unwrap().menu.routes.value(1), "2 splits");
        assert_eq!(fs::read_to_string(&points).unwrap(), input_file);

        press(LEFT);
        assert_eq!(page(), DRIVE);
        press(CONFIRM);
        press(RIGHT);
        press(BACK);
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
        press(CONFIRM);
        press(LEFT);
        press(CONFIRM);
        let saved = fs::read_to_string(&path).unwrap();
        assert!(saved.contains("traffic_density = 50%") && saved.contains("crowd_density = 50%"));
        assert!(saved.contains("; preserve"));
        press(CONFIRM);
        press(LEFT);
        press(LEFT);
        press(CONFIRM);
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
        // Shortcut goes through the original Picture editor, then returns.
        press(DOWN);
        press(CONFIRM);
        assert_eq!(page(), 0);
        press(BACK);
        assert_eq!(page(), DRIVE);
        assert_eq!(page_at(), 1);
        press(BACK);
        for f in [path, points, pins] {
            fs::remove_file(f).unwrap();
        }
        fs::remove_dir(files).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn all_tab_names_fit() {
        for page in 0..PAGE_COUNT {
            let bar = title_bar(page);
            assert_eq!(bar.spans.len(), PAGE_COUNT);
            assert_eq!(bar.spans.iter().filter(|s| s.tone == Tone::Value).count(),1);
            for col in bar.spans {
                assert!(usize::from(col.column) + col.text.len() <= usize::from(COLUMNS));
            }
        }
    }
}
