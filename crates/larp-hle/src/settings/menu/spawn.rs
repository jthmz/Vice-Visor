//! Story-mode menus. Only confirmed items from the built-in catalog can spawn.
mod catalog;
pub(super) mod directory;
pub(super) mod garage;
mod lead;
mod night;
mod sets;
pub(super) mod shop;
mod shop_labels;
mod storm;
mod teleport;
pub(super) use teleport::{guide_reading, house_leads, landmark_index};
#[cfg(test)]
mod tests;
mod trips;
mod world;

use super::*;
use crate::settings::{read_settings, save, visor};
use catalog::{MODELS, Model};
use trips::{SCENES, TRIPS, WEATHER};
use std::path::Path;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Shelf {
    #[default]
    Main,
    Electric,
    Groups(u32),
    Models(u32, &'static str),
    Storm,
    Saved,
    Trips,
    Trip(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WorldView {
    Teleport,
    MyScenes,
    Cases,
    Case(usize),
    CaseTravel { case: usize, row: usize },
}

#[derive(Default)]
pub(super) struct Browser {
    shelf: Shelf,
    root: usize,
    group: usize,
    saved: Vec<Model>,
    previous: Option<String>,
    locked: bool,
    confirm: Option<Model>,
    last_look: Option<Model>,
    last_animal: Option<Model>,
    last_shot: Option<usize>,
    last_set: usize,
    last_guest: usize,
    guest_pins: std::collections::BTreeSet<usize>, // Session only, in cast order.
    gesture_pin: Option<usize>, // Session only. Never written to Spawn favorites.
    last_gesture_roll: Option<usize>,
    world_root: Option<(usize, WorldView)>,
    places: Option<teleport::Places>,
    scenes: world::Scenes,
    night: night::Book,
    storm: storm::Plan,
    choice: Option<usize>,
    // Mandy toggles add or remove rows while F10 is open. A confirmation
    // belongs to the command shown, never just to the old cursor position.
    player_review: Option<u32>,
    lead_edit: Option<LeadFile>,
    lead_undo: Option<lead::Undo>,
    placement: [usize; 3],
    // A confirmation can move just this ride without changing the user's defaults.
    parking: Option<[usize; 3]>,
    garage: garage::Garage,
    inspection: Option<shop::Sheet>,
}

const FAVORITES_LIMIT: usize = 16 * 1024;

// Resolve older pins in memory. Keep their original spelling on disk until
// the player explicitly removes the favorite.
fn favorite_code(line: &str) -> &str {
    match line.trim() {
        "crm_bear_polar_m_00" => "crm_bear_polar_f_00",
        "crm_cat_domestic_m_00" => "crm_cat_shorthairamerican_m_00",
        "crm_dog_dachshund_m_00" => "crm_dog_maltese_m_00",
        "crm_goat_alpine_m_00" => "crm_goat_alpine_f_00",
        code => code,
    }
}

impl Browser {
    pub(super) fn load(ini: &Path) -> Self {
        let file = ini.with_file_name("ram-assist").join("spawn-favorites.txt");
        let mut b = Browser {
            garage: garage::Garage::load(ini),
            scenes: world::Scenes::load(ini),
            ..Browser::default()
        };
        if file.metadata().is_ok_and(|m| m.len() > FAVORITES_LIMIT as u64) {
            b.locked = true;
            return b;
        }
        match read_settings(&file) {
            Ok(Some(data)) => {
                for line in data.lines() {
                    let code = favorite_code(line);
                    if let Some(m) = MODELS.iter().find(|m| m.code == code)
                        && !b.saved.contains(m)
                    {
                        b.saved.push(*m);
                    }
                }
                b.previous = Some(data);
            }
            Ok(None) => {}
            Err(_) => b.locked = true,
        }
        b
    }

    pub(super) fn on_electric_shelf(&self) -> bool { self.shelf == Shelf::Electric }

    pub(super) fn browsing_places(&self) -> bool { self.places.is_some() }

    pub(super) fn busy(&self) -> bool {
        self.confirm.is_some() || self.choice.is_some() || self.garage.editing()
            || self.inspection.is_some() || self.places.is_some()
    }

    pub(super) fn can_shuffle_guest(&self) -> bool {
        match (self.player_review, self.choice) {
            (Some(visor::STORY_GUEST), Some(i)) => i < GUESTS.len(),
            (Some(visor::CAST_PREVIEW), Some(i)) => i < TRIAL_CHOICES.len(),
            _ => false,
        }
    }

    fn shuffle_guest_pins(&self) -> bool {
        self.guest_pins.len() >= 2
    }

    fn guest_pool(&self) -> &'static str {
        if self.shuffle_guest_pins() { "pins" } else { "all" }
    }

    pub(super) fn cancel(&mut self) {
        self.places = None;
        self.inspection = None;
        self.confirm = None;
        self.parking = None;
        self.choice = None;
        self.player_review = None;
        self.lead_edit = None;
        self.garage.cancel();
    }

    fn toggle(&mut self, ini: &Path, m: Model) -> &'static str {
        if self.locked {
            return "Check spawn-favorites.txt before editing it.";
        }
        let mut next = self.saved.clone();
        let removed = next.contains(&m);
        if removed {
            next.retain(|n| *n != m);
        } else {
            next.push(m);
        }
        // Edit just this pin. Preserve unknown codes and remove both aliases
        // when an old and a new polar bear entry refer to the same favorite.
        let previous = self.previous.as_deref().unwrap_or_default();
        let data = if removed {
            previous
                .split_inclusive('\n')
                .filter(|line| favorite_code(line) != m.code)
                .collect::<String>()
        } else {
            let newline = if previous.contains("\r\n") { "\r\n" } else { "\n" };
            let separator = if previous.is_empty() || previous.ends_with('\n') { "" } else { newline };
            format!("{previous}{separator}{}{newline}", m.code)
        };
        if data.len() > FAVORITES_LIMIT {
            return "Spawn favorites full. Remove a favorite first.";
        }
        let dir = ini.with_file_name("ram-assist");
        if std::fs::create_dir_all(&dir)
            .and_then(|_| {
                save(
                    &dir.join("spawn-favorites.txt"),
                    self.previous.as_deref(),
                    &data,
                )
            })
            .is_err()
        {
            return "Could not save. Check permissions or reload changed favorites.";
        }
        self.saved = next;
        self.previous = Some(data);
        if removed {
            "Removed from Spawn favorites."
        } else {
            "Added to Spawn favorites."
        }
    }

    fn aim(&mut self, a: u32) {
        let target = self.parking.get_or_insert(self.placement);
        // Left / ahead / right in physical order. Up moves the spot farther out.
        if a & LEFT != 0 {
            target[0] = [1, 2, 0][target[0]];
        } else if a & RIGHT != 0 {
            target[0] = [2, 0, 1][target[0]];
        } else if a & UP != 0 {
            target[1] = (target[1] + 1).min(DISTANCE.len() - 1);
        } else if a & DOWN != 0 {
            target[1] = target[1].saturating_sub(1);
        }
    }

    // Give larger vehicles more room on the first review. Direction and
    // distance remain editable for this one spawn. Never change the defaults.
    fn spot(&self, m: Model) -> [usize; 3] {
        let mut spot = self.parking.unwrap_or(self.placement);
        if self.parking.is_none() && m.start_wide() {
            spot[1] = DISTANCE.len() - 1;
        }
        if m.placement_only() {
            spot[2] = 0;
        }
        spot
    }

    fn vehicle_help(&self, m: Model) -> String {
        let [side, dist, seat] = self.spot(m);
        let tip = if matches!(visor::life_site(), Some((_, 2 | 3, _))) {
            "Step out of your vehicle and stand on foot first."
        } else {
            m.site_tip().unwrap_or("Choose open ground. If occupied, we'll check nearby spaces.")
        };
        format!(
            "Spawn {}?   {} / {} / {}.\n{}",
            m.name, SIDE[side], DISTANCE[dist], SEAT[seat], tip
        )
    }

    fn flags(&self, m: Model) -> u32 {
        let [side, space, enter] = self.spot(m);
        (side | space << 2 | if m.kind == 1 { enter << 4 } else { 0 }) as u32
    }
}

const SIDE: &[&str] = &["Ahead", "Left", "Right"];
const PARK_PAD: &str = "Left/Right Side   Up/Down Distance   A Spawn   B Cancel";
const PARK_KEYS: &str = "Left/Right side   Up/Down distance   Enter spawn   Esc cancel";
const DISTANCE: &[&str] = &["5 m", "8 m", "12 m"];
const SEAT: &[&str] = &["Stay on foot", "Enter vehicle"];
const SET_NAMES: &[&str] = &[
    "Neon Strip", "Bayfront", "Dust County", "Beach Day",
    "Explosives", "Ocean Drive", "After Hours", "Little Havana",
    "High Tide", "Night Market", "Starfall", "Sunset Run",
];
const SET_CONTENTS: [&str; SET_NAMES.len()] = [
    "Duke 1922, Vom Feuer VF5, Girardi Verro",
    "Klose K17, AdB PD-90, Wortham W-14",
    "Hawk & Little Morgan, Mason & Keen Longshot, Fortune & Son Laird 350",
    "Volleyball, Wheee Disc, Tennis Racket",
    "Flash Grenade, Frag Grenade, Sticky Bomb",
    "Girardi ES9, Vom Feuer VF5C, Duke 556",
    "Klose K17 MCD, Schlamm DW-9, Hillinger Heathen",
    "Scorpio Akulus, Girardi AZ1200, Kozlov Hind",
    "Wortham WCR1, Wortham W-10, Wortham W-22",
    "Schlamm DRX, BZI Vatra, Kozlov KZ-59",
    "Arras Flasher, Coil Shocker, Hillinger Boomer",
    "Scorpio Nipper, Shrewsbury Drifter, AdB FRA",
];

fn set_preview(pick: usize) -> String {
    format!(
        "Set {} of {} / {}.\nAdds missing items only. Inventory may carry into a save.",
        pick + 1,
        SET_NAMES.len(),
        SET_CONTENTS[pick],
    )
}

const HOURS: &[&str] = &[
    "00:00", "01:00", "02:00", "03:00", "04:00", "05:00", "06:00", "07:00", "08:00", "09:00",
    "10:00", "11:00", "12:00", "13:00", "14:00", "15:00", "16:00", "17:00", "18:00", "19:00",
    "20:00", "21:00", "22:00", "23:00",
];

// Options from 100 are worked out in the menu. PLACE + n is a placement
// choice. SCENE + n starts the scene list at trip n, so one row can offer
// every scene or a single trip's own. LEAD + n is a line of the Mandy Love
// mod's settings file. NOW sends this PC's hour as the game clock.
const PLACE: u32 = 100;
const DISMISS_GUEST: u32 = 64; // UI only, op 59 with value 0 on the wire.
const GUEST_POSE: u32 = 69; // UI only. Op 68, values 4 to 15.
pub(super) const GESTURES: &[&str] = &[
    "Arms crossed", "Cheer", "Stretch", "Arm stretch",
    "Hip-hop dance", "Latin dance", "Rock dance", "Techno dance",
    "Mellow hip-hop", "Hands-up techno", "Squats", "Catching breath",
];
const RETURN_LEAD: u32 = 63; // UI only, op 61 with value 0.
const TRIAL_CHOICES: [&str; GUESTS.len() + 1] = {
    let mut choices = ["Invited guest"; GUESTS.len() + 1];
    let mut i = 0;
    while i < GUESTS.len() {
        choices[i + 1] = GUESTS[i];
        i += 1;
    }
    choices
};

fn trial_value(i: usize) -> u64 {
    if i == 0 { 1 } else { visor::NAMED_TRIAL + i as u64 }
}

fn trial_help(b: &Browser, i: usize) -> String {
    let target = if i == 0 {
        "Control your invited guest within 8 m.".to_string()
    } else {
        let warning = if TRIAL_CHOICES[i] == "Mandy" { " Mandy can look like Lucia." } else { "" };
        format!("Invite or replace your guest and play as {}.{warning}", TRIAL_CHOICES[i])
    };
    format!("{target} {{studio}} shuffles {}. {{select}} starts a trial of up to 15 sec. Stay on foot within 15 m. No phone, weapons or saves. Return to lead ends it early.", b.guest_pool())
}

fn cast_trial_rows(enabled: bool) -> impl Iterator<Item = Item> {
    [
        Item {
            name: "Play as guest",
            value: format!("{} guests / 15 sec", GUESTS.len()),
            help: "Test copy only. Control your guest or choose a name. Pin two names to shuffle only pins. Stay on foot. Avoid phones, missions, weapons and saves. Return to lead is just below.",
            action: Action::Option(visor::CAST_PREVIEW, &TRIAL_CHOICES),
        },
        Item {
            name: "Return to lead",
            value: if enabled { visor::cast_return_label() } else { String::new() },
            help: "Return control to the story lead you left behind. Make sure you can move as the original character before continuing.",
            action: Action::Option(RETURN_LEAD, &["Return now?"]),
        },
    ].into_iter().take(if enabled { 2 } else { 0 })
}
pub(super) use visor::GUESTS;
const SCENE: u32 = 200;
const LEAD: u32 = 300;
const MANDY_OUTFIT: u32 = LEAD + 1;
const MANDY_WEAR: u32 = LEAD + 2;
const BEACHWEAR: u32 = LEAD + lead::BEACH_ROW as u32;
const UNDO_LEAD: u32 = LEAD + 99;
const NOW: u32 = 400;
// This chooser only sends a live power request. Keep it out of Garage FIELDS.
const BIKE_CVT: u32 = 700;
const FAN_E: u32 = 701;
const ROCKET: u32 = 704;
const ROAD_ROCKETS: u32 = 705;
const ROCKET_HELP: &str = "Start on level ground with Garage > Rocket scooter or Aisle 5 / NOS. Wings deploy automatically in flight. For speed on the ground choose Road rockets.";
const ROCKET_ON: &str = "Close F10. Release gas, hold past 65%. Pull back / Ctrl to climb straight up, forward / Shift to dive. Center to level. Gas + handbrake for afterburner. Brake to land.";
const ROCKET_OFF: &str = "Land first. Pods stay on this scooter when you get off. Cut jets to remove them and restore your road tune. Cutting in flight stops lift immediately.";
const CUT_FLIGHT: &str = "Land first. Choose Rocket flight > Off / Cut jets before switching to road power.";
const CUT_ROAD: &str = "Choose Road rockets > Off / resume tune first. Release the throttle before changing modes.";
const ROAD_HELP: &str = "Boomazoom ground thrust with no set top speed. Choose Street for wheelspin or Grip for traction control. Rockets pause NOS. Pods stay on this scooter when parked.";
const ROAD_STREET: &str = "Close F10. Release gas, then hold RT / R2 or gas past 65%. For wheelspin, hold brake and gas at a stop. Release brake to launch. Thrust resumes on stable ground after a bump.";
const ROAD_GRIP: &str = "Grip reduces sideways slip. Close F10. Release gas, then hold RT / R2 or gas past 65%. Thrust resumes when the wheels settle. After remounting, release gas before pressing again.";
const ROAD_OFF: &str = "Off removes the pods and restores your road tune. Parking keeps them on this scooter. When you get back on, release gas and press again.";
const ROAD_OPTIONS: &[&str] = &["Street / wheelspin", "Grip / traction", "Off / resume tune"];
const FAN_HELP: &str = "Need a stand-up scooter? Open Garage and press Up for FAN-E / 72V. Already riding one? Switch on the 68 mph assist here. F9 shows speed.";
const FAN_ON: &str = "Pause on flat ground for the wide deck. Roll straight at 75% throttle or more. Turning, braking or jumping pauses the pull.";
const FAN_OFF: &str = "Turn off 72V and resume your previous power tune. Dismounting or choosing another acceleration tune also ends 72V.";
const CVT_HELP: &str = "Stack CVT with any one power tune. Ultra Bee adds 15 mph to both assist ranges. F9 shows the combination. Getting off ends CVT.";
const CVT_ON: &str = "Roll forward at 75% throttle or more. Braking pauses the pull. Assist fades by 120 mph on the Light Bee and 135 mph on the Ultra Bee.";
const CVT_LONG: &str = "Keeps your tune and gearbox. Assist fades by 150 mph on the Light Bee and 165 mph on the Ultra Bee. Actual speed depends on your ride.";
const CVT_OFF: &str = "Reset the current vehicle to normal 1x power. This also clears NOS Burst or any other power tune. Fitted shop parts stay in place.";
const CVT_RESTORE: &str = "Turn off CVT and keep the current acceleration tune. Paint, wheels and fitted parts stay in place.";
const LEAD_MISSING: &str = "Check native mods, mandy-love.asi and protagonist-swap.ini.";
const LEAD_CHANGED: &str = "Mandy Love settings changed. Reopen the choice to try again.";

#[cfg(windows)]
fn local_hour() -> u64 {
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;
    // SAFETY: GetLocalTime fills the plain structure it is handed.
    let now = unsafe {
        let mut now = std::mem::zeroed();
        GetLocalTime(&mut now);
        now
    };
    u64::from(now.wHour).min(23)
}

#[cfg(not(windows))]
fn local_hour() -> u64 {
    12
}

type LeadFile = (std::path::PathBuf, String);

// Same slot order as the launcher's Mandy Love gallery. Leave room in
// the Life studio value column for the selection arrows.
pub(super) const OUTFITS: [&str; 9] = [
    "01 Knotted tank",
    "02 Leopard bikini",
    "03 Ribbed tank",
    "04 Clay tee",
    "05 Red wrap + shorts",
    "06 Blue hoodie",
    "07 Grey cami + denim",
    "08 Pink bikini top",
    "09 Orange tie tee",
];

/// A fitting belongs to a single active Mandy Love configuration. Keep the
/// exact text we wrote so a later try-on or undo can detect another editor.
pub(super) struct Fitting {
    file: LeadFile,
    selected: usize,
}

impl Fitting {
    pub(super) fn open() -> Result<Self, &'static str> {
        visor::ensure_lead_editable()?;
        let file = lead_file().ok_or(LEAD_MISSING)?;
        let selected = lead::fitting(&file.1)?;
        Ok(Self { file, selected })
    }

    pub(super) fn selected(&self) -> usize {
        self.selected
    }

    pub(super) fn wear(&mut self, index: usize) -> Result<(), &'static str> {
        if index >= OUTFITS.len() {
            return Err("Choose a Mandy outfit from 01 to 09.");
        }
        change_lead(&mut self.file, 1, index)?;
        self.selected = index;
        Ok(())
    }
}

fn lead_file() -> Option<LeadFile> {
    let path = lead::path()?;
    let text = read_settings(&path).ok()??;
    (text.len() <= lead::LIMIT).then_some((path, text))
}

pub(super) fn mandy_active() -> bool {
    lead_file().is_some_and(|(_, text)| lead::active(&text))
}

// Use the same validated profile and effective wardrobe names as Player.
pub(super) fn mandy_wear_label() -> Option<&'static str> {
    let (_, text) = lead_file()?;
    lead::active(&text).then(|| lead::WEARS[lead::parse(&text).picks[2]])
}

// Confirm the same file and values the player saw when opening the choice.
// save() checks the contents again immediately before replacing the file.
fn change_lead(
    file: &mut LeadFile,
    row: usize,
    pick: usize,
) -> Result<&'static str, &'static str> {
    visor::ensure_lead_editable()?;
    if lead_file().as_ref() != Some(&*file) {
        return Err(LEAD_CHANGED);
    }
    let (path, text) = file;
    let Some((next, note)) = lead::choose(text, row, pick) else {
        return Err("Unknown choice.");
    };
    if next == *text {
        return Ok("Already set.");
    }
    if next.len() > lead::LIMIT {
        return Err("Mandy Love settings would exceed 64 KiB. Nothing saved.");
    }
    save(path, Some(text), &next)
        .map_err(|_| "Could not save protagonist-swap.ini. Try again in a moment.")?;
    *text = next;
    Ok(note)
}

fn set_lead(original: Option<LeadFile>, row: usize, pick: usize, undo: &mut Option<lead::Undo>) -> &'static str {
    let Some(mut file) = original else {
        return LEAD_CHANGED;
    };
    let before = file.1.clone();
    match change_lead(&mut file, row, pick) {
        Ok(note) => {
            if before != file.1 {
                *undo = lead::Undo::capture(before, file, row);
            }
            note
        }
        Err(error) => error,
    }
}
const SCENE_HELP: &str = "Set the clock and weather together for a Leonida mood. You stay where you are. Automatic weather clears it. Story scenes may take priority.";
const STORM_WARNING: &str = "Warning! Lightning flashes and heavy rain. Press {select} to start or {back} to cancel. This session only. Choose Automatic to reset.";

fn set_scene(index: usize) -> Result<(), &'static str> {
    let trip = TRIPS.get(index).ok_or("Unknown scene.")?;
    visor::submit_pair((20, trip.hour), (21, trip.weather), trip.scene)
}

#[derive(Clone, Copy)]
enum Action {
    Open(Shelf),
    Teleport,
    MyScenes,
    Cases,
    Case(usize),
    Clue(usize),
    Inspect,
    ChainTest(u32),
    AddNos,
    Life,
    JasonClothes,
    MandyClothes,
    Movies,
    MovieBikes,
    Electric(larp_gpu::emoto::Bike, larp_gpu::emoto::Mode),
    GodMode,
    ShuffleCivilian,
    ShuffleAnimal,
    StopStorm,
    Model(Model),
    Option(u32, &'static [&'static str]),
    Unavailable,
    Drive,
    Back,
}

struct Item {
    name: &'static str,
    value: String,
    help: &'static str,
    action: Action,
}

fn stacked_power_label(power: u32) -> &'static str {
    match power {
        2 => "2x + CVT",
        5 => "5x + CVT",
        7 => "7x + CVT",
        10 => "10x + CVT",
        100..=200 => "Smooth + CVT",
        201..=210 => "Burst + CVT",
        _ => "1x + CVT",
    }
}

fn live_power_help(op: u32, index: usize, cvt: bool) -> String {
    let (help, changes_power) = if op == 13 {
        (garage::power_help(index + 1), true)
    } else {
        (shop::nitrous_help(index), shop::nitrous_choice(index).0 == 13)
    };
    if cvt && changes_power {
        format!("CVT stays on. {help}")
    } else {
        help.into()
    }
}

fn choice(
    name: &'static str,
    op: u32,
    values: &'static [&'static str],
    help: &'static str,
) -> Item {
    Item {
        name,
        value: if values.len() > 1 {
            format!("{} options", values.len())
        } else {
            String::new()
        },
        help,
        action: Action::Option(op, values),
    }
}

fn collection_item(now: Option<lead::Lead>, index: usize, group: &'static lead::Collection) -> Item {
    let (value, action, help) = match now.map(|l| l.in_collection(group)) {
        None => ("Not installed", Action::Unavailable, LEAD_MISSING),
        Some(Err(reason)) => (
            reason,
            Action::Unavailable,
            "Choose Mandy, then Fixed outfit or Own + game gear. Browsing a collection never changes these settings.",
        ),
        Some(Ok(pick)) => (
            pick.map_or(group.outside, |i| group.labels[i]),
            Action::Option(BEACHWEAR + index as u32, &group.labels),
            group.help,
        ),
    };
    Item {
        name: group.name,
        value: value.into(),
        help,
        action,
    }
}

// Mandy's shuffle and collections share her outfit setting. The separate
// Jason shortcut opens Life without making a single change to Mandy.
pub(super) fn mandy_gear_active() -> bool {
    lead_file().is_some_and(|(_, text)| lead::active(&text) && lead::parse(&text).picks[2] == lead::GEAR)
}

pub(super) fn review_mandy_gear(s: &mut State) {
    review_mandy_choice(s, MANDY_WEAR, lead::GEAR);
}

pub(super) fn review_mandy_photo(s: &mut State, slot: usize) {
    review_mandy_choice(s, MANDY_OUTFIT, slot);
}

// Life and Find open the normal Player review. Keep the exact settings
// snapshot so a profile edit during the review invalidates it.
fn review_mandy_choice(s: &mut State, op: u32, pick: usize) {
    if s.menu.spawn.busy() || s.menu.edit.is_some() || s.menu.life.busy() {
        return;
    }
    if let Err(reason) = visor::ensure_lead_editable() {
        s.menu.note = Some(reason.into());
        return;
    }
    let Some(file) = lead_file().filter(|(_, text)| lead::active(text)) else {
        let reason = if op == MANDY_OUTFIT {
            LEAD_CHANGED
        } else {
            "Check Mandy Love in Player before enabling game gear."
        };
        s.menu.note = Some(reason.into());
        return;
    };
    let Some(at) = items(&s.menu.spawn, PLAYER).iter().position(|item|
        matches!(item.action, Action::Option(id, choices) if id == op && pick < choices.len())
    ) else {
        s.menu.note = Some(LEAD_CHANGED.into());
        return;
    };
    s.menu.repeat = None;
    s.menu.spawn.choice = Some(pick);
    s.menu.spawn.lead_edit = Some(file);
    s.menu.spawn.player_review = Some(op);
    s.menu.cursor[PLAYER] = at;
    s.menu.page = PLAYER;
    scroll(s);
}

fn lead_rows(undo: Option<&lead::Undo>) -> Vec<Item> {
    let file = lead_file();
    let now = file.as_ref().map(|(_, text)| lead::parse(text));
    let active = file.as_ref().is_some_and(|(_, text)| lead::active(text));
    [
        ("Play Lucia as", lead::PLAY, "Needs the separate Mandy Love mod, enabled under Mods. Mandy takes Lucia's place in play, missions and cutscenes. Jason stays Jason. Voices do not change."),
        ("Mandy's outfit", lead::LOOKS, "Changes Mandy only, even while playing Jason. For Jason, choose Jason's clothes below or open Life > Change clothes."),
        ("Mandy wears", lead::WEARS, "On a bike, close F10, {items} and choose Headgear. If a helmet disappears, try Own + game gear. This also enables shops and the barber."),
    ]
    .into_iter()
    .enumerate()
    .map(|(row, (name, options, help))| {
        let mut item = choice(name, LEAD + row as u32, options, help);
        item.value = now.map_or("Not installed", |lead| options[lead.picks[row]]).into();
        if row == 2 && now.is_some() && !active {
            item.value = if now.is_some_and(|lead| lead.picks[0] == 0) {
                "Select Mandy first"
            } else {
                "Check Mods Manager"
            }.into();
            item.action = Action::Unavailable;
        }
        item
    })
    .chain([Item {
        name: "Shuffle Mandy outfit",
        value: if now.is_some() { "Random preset" } else { "Not installed" }.into(),
        help: "Roll another preset and confirm to save. Use Fixed outfit or Own + game gear. Leaves your wardrobe settings alone.",
        action: Action::Option(LEAD + 3, lead::LOOKS),
    }])
    .chain(lead::COLLECTIONS.iter().enumerate().map(|(i, group)| collection_item(now, i, group)))
    .chain(active.then(|| Item {
        name: "Mandy store clothes",
        value: "304 quick / 1,551 more".into(),
        help: "On foot as Mandy, set Mandy wears to Own + game gear. Open, then Up for Random outfit or Up three times for More store items. Restore before saving.",
        action: Action::MandyClothes,
    }))
    .chain(active.then(|| Item {
        name: "Jason's clothes",
        value: life::jason_summary(),
        help: "Playing as Mandy? Close F10, then {partner} to switch to Jason. On foot, open here and press Up three times for 2,000 more store choices.",
        action: Action::JasonClothes,
    }))
    .chain([lead::undo_item(undo, file.as_ref())])
    .collect()
}

// A new RandomState supplies a fresh per-call seed. A shuffle always
// skips the last preview when at least two choices are available.
fn shuffled(count: usize, previous: Option<usize>) -> Option<usize> {
    use std::hash::{BuildHasher, RandomState};
    if count < 2 {
        return (count == 1).then_some(0);
    }
    let old = previous.filter(|&i| i < count);
    let i = RandomState::new().hash_one(count) as usize % (count - usize::from(old.is_some()));
    Some(i + usize::from(old.is_some_and(|n| i >= n)))
}

fn shuffle_civilian(shelf: Shelf, previous: Option<Model>) -> Option<Model> {
    let Shelf::Models(2, group) = shelf else { return None };
    let pool = MODELS.iter().filter(|m| m.kind == 2 && m.group == group);
    let old = pool.clone().position(|m| Some(*m) == previous);
    pool.clone().nth(shuffled(pool.count(), old)?).copied()
}

// Life may only request an existing civilian or prop from the offline catalog.
pub(super) fn life_guest(name: &'static str) -> Result<(), &'static str> {
    let m = MODELS.iter().find(|m| matches!(m.kind, 2 | 3) && m.name == name)
        .ok_or("This guest or decoration is unavailable.")?;
    visor::submit(m.kind, m.key, 0, m.name)
}

pub(super) fn wardrobe_index(b: &Browser) -> usize {
    items(b, PLAYER)
        .iter()
        .position(|item| matches!(item.action, Action::Option(MANDY_OUTFIT, _)))
        .unwrap_or(0)
}

fn quick_nos(state: overlay::perf::BurstState, road: bool) -> Item {
    use overlay::perf::BurstState::*;
    let (value, help) = match state {
        Available => return Item {
            name: "Add NOS",
            value: "5x burst".into(),
            help: "Press {select} to replace your power tune. CVT stays on. Tap RT / R2 or gas, release, then hold within 0.4s. No shop kit needed.",
            action: Action::AddNos,
        },
        Equipped(label) => (label, "Tap RT / R2 or gas, release, then hold within 0.4s. Boost lasts 3s and recharges in 6s. F9 shows the timer."),
        Jets if road => ("Road rockets active".into(), CUT_ROAD),
        Jets => ("Flight active".into(), CUT_FLIGHT),
        FanE => ("72V active".into(), "Turn off FAN-E 72V before changing power. Your previous road tune will return."),
        NoDriver => ("Driver seat only".into(), "Take the driver's seat, then choose Add NOS. No shop kit needed."),
    };
    Item { name: "NOS Burst", value, help, action: Action::Unavailable }
}

// Recheck the live seat on both open and confirmation. A rider who steps
// off while choosing tires must never leave a power request for the next ride.
fn road_mode() -> Result<Option<bool>, &'static str> {
    use overlay::perf::BurstState;
    match overlay::perf::nos_burst_state() {
        BurstState::NoDriver => Err("Take the Boomazoom driver's seat first."),
        BurstState::FanE => Err("Road rockets need the seated Boomazoom. Garage > Rocket scooter."),
        BurstState::Jets => overlay::perf::rocket_road_grip().map(Some).ok_or(CUT_FLIGHT),
        _ => Ok(None),
    }
}

fn choose_road_mode(pick: usize) -> Result<(), &'static str> {
    let active = road_mode()?;
    let value = match pick {
        0 | 1 if active == Some(pick == 1) => return Ok(()),
        0 => visor::ROCKET_STREET,
        1 => visor::ROCKET_GRIP,
        2 if active.is_some() => visor::ROCKET_OFF,
        2 => return Err("Road rockets are already off."),
        _ => return Err("Unknown road mode."),
    };
    visor::submit(13, value, 0, ROAD_OPTIONS[pick])
}

fn items(b: &Browser, page: usize) -> Vec<Item> {
    items_in(b, page, b.shelf, b.world_root)
}

fn items_in(b: &Browser, page: usize, shelf: Shelf, world: Option<(usize, WorldView)>) -> Vec<Item> {
    let drive = Item {
        name: "Street profile & traffic",
        value: "Drive".into(),
        help: "Change traffic and crowds together, adjust draw distance or restore your earlier street profile.",
        action: Action::Drive,
    };
    match page {
        RIDE => {
            let mut list = vec![Item {
                name: "Inspect this ride",
                value: "Power & fitted parts".into(),
                help: "Scan from the driver's seat. In the snapshot, {pin} adds or removes the stock model in Spawn favorites. The scan itself changes nothing.",
                action: Action::Inspect,
            }];
            // Keep the shortcuts in fixed positions as the live driver changes.
            // The plugin checks the current seat and exact scooter before arming.
            let flight = overlay::perf::rocket_flight_status();
            let road = overlay::perf::rocket_road_grip();
            list.push(Item {
                name: if flight.is_some() { "Rocket flight" } else { "Arm jets" },
                value: if road.is_some() { "Turn off Road rockets" } else { flight.unwrap_or("Boomazoom flight") }.into(),
                help: if road.is_some() { CUT_ROAD } else if flight.is_some() { ROCKET_ON } else { ROCKET_HELP },
                action: if road.is_some() { Action::Unavailable } else {
                    Action::Option(ROCKET, &["On / Arm jets", "Off / Cut jets"])
                },
            });
            list.push(quick_nos(overlay::perf::nos_burst_state(), road.is_some()));
            let (value, help) = match road {
                Some(false) => ("On / Street", ROAD_STREET),
                Some(true) => ("On / Grip", ROAD_GRIP),
                None if flight.is_some() => ("Cut flight jets first", CUT_FLIGHT),
                None => ("Off / Choose grip", ROAD_HELP),
            };
            list.push(Item {
                name: "Road rockets",
                value: value.into(),
                help,
                action: if flight.is_some() { Action::Unavailable } else { Action::Option(ROAD_ROCKETS, ROAD_OPTIONS) },
            });
            let cvt = overlay::perf::bike_cvt_stack();
            for i in garage::ORDER {
                let (name, op, options) = garage::FIELDS[i];
                let mut item = choice(name, op, options, garage::TIPS[i]);
                if let (13, Some((base, _))) = (op, cvt) {
                    item.value = stacked_power_label(base).into();
                    item.help = "CVT stays on when changing power. Use 1x for CVT alone or pick a tune to stack with it. NOS Burst takes the place of a fixed multiplier.";
                }
                list.push(item);
                if op == 13 {
                    list.push(choice(
                        "NOS options", 22, &["NOS Burst 5x", "Install game kit", "Check game kit", "Remove game kit", "Reset power 1x"],
                        "NOS Burst replaces your acceleration tune. The optional shop kit only fits certain vehicles.",
                    ));
                    list.push(Item {
                        name: "Bike CVT",
                        value: overlay::perf::bike_cvt_assist_mph().map(|mph| format!("On / {mph} mph"))
                            .unwrap_or_else(|| "This ride only".into()),
                        help: if visor::extra_manchez_rideable() {
                            "Stack CVT with any one power tune. Ultra Bee, Ember MX and XE Pro R add 15 mph to both assist ranges. F9 shows the combination. Getting off ends CVT."
                        } else { CVT_HELP },
                        action: Action::Option(BIKE_CVT, &["On / 120 or 135", "Extended / 150 or 165", "Off / reset to 1x", "Off / keep tune"]),
                    });
                    list.push(Item {
                        name: "FAN-E scooter / 72V",
                        value: if overlay::perf::fan_e_enabled() { "On / 68 mph target" } else { "This ride only" }.into(),
                        help: FAN_HELP,
                        action: Action::Option(FAN_E, &["On / 68 mph target", "Off / resume tune"]),
                    });
                }
            }
            let broken = larp_gpu::emoto::chain_broken();
            list.push(choice(
                "Repair",
                10,
                &["Repair vehicle"],
                if broken { "Replace the snapped chain and restore drive on this Ember MX." }
                else { "Repair the vehicle in the driver's seat." },
            ));
            if let Some(generation) = larp_gpu::emoto::chain_test_ride() {
                list.push(Item {
                    name: "Test chain break",
                    value: if broken { "Broken / use Repair" } else { "Ember MX / stopped" }.into(),
                    help: "Test only. Stop on level ground to snap the chain. Choose Repair to reconnect the drive.",
                    action: if broken { Action::Unavailable } else { Action::ChainTest(generation) },
                });
            }
            list.push(choice(
                "Wash",
                11,
                &["Wash vehicle"],
                "Remove exterior dirt from your vehicle.",
            ));
            list.push(drive);
            return list;
        }
        WORLD => {
            if let Some((_, view)) = world {
                return match view {
                    WorldView::MyScenes => b.scenes.rows(),
                    WorldView::Cases => b.night.index(),
                    WorldView::Case(case) => b.night.page(case),
                    WorldView::Teleport | WorldView::CaseTravel { .. } => teleport::items(),
                };
            }
            let [director, wildcard, builder] = sets::rows();
            return vec![
                choice(
                    "Weather",
                    21,
                    WEATHER,
                    "From Automatic, press Left for Max thunderstorm. Thunderstorms have lightning flashes. Choose Automatic to reset. Story scenes may take priority.",
                ),
                choice(
                    "Time of day",
                    20,
                    HOURS,
                    "Set local game time to the chosen hour. The clock keeps running.",
                ),
                choice(
                    "Match my clock",
                    NOW,
                    &["This PC's hour"],
                    "Set the game clock to the hour on this PC, so an evening session plays at dusk. The game clock keeps its own pace afterwards.",
                ),
                choice("Leonida scene", SCENE, &SCENES, SCENE_HELP),
                director,
                wildcard,
                builder,
                teleport::entry(),
                drive,
                b.night.entry(),
                b.scenes.entry(),
                Item {
                    name: "Photo clock",
                    value: "Check / hold / resume".into(),
                    help: "Hold the current light for up to 10 minutes in free roam. Movement continues. Resume here to end early. Setting a new time also ends the hold.",
                    action: Action::Option(visor::PHOTO_CLOCK, &["Resume clock", "Hold for photos", "Check clock"]),
                },
            ];
        }
        PLAYER => {
            return vec![
                choice(
                    "Movement",
                    30,
                    &["Normal 1x", "Brisk 1.25x", "Sprint 1.5x"],
                    "Set your movement rate on foot. Entering a vehicle or changing character ends the override.",
                ),
                choice(
                    "Appearance",
                    31,
                    &["Freshen up", "Remove dirt", "Dry off", "Clear stains"],
                    "Clean up the current character. Freshen up removes dirt, wetness and stains together. Your outfit is unchanged.",
                ),
                Item {
                    name: "God Mode",
                    value: match visor::god_mode() {
                        Some(true) => "On",
                        Some(false) => "Off",
                        None => "Waiting",
                    }.into(),
                    help: "Press {select} to toggle damage protection. It turns off when you change characters or restart.",
                    action: Action::GodMode,
                },
                Item {
                    name: "Add story cash",
                    value: "Cash + BuckMe".into(),
                    help: "Can change both story balances. In testing, Jason reached $20,000 in cash and $100,000 in BuckMe. For Life only, use Life > Add Life money.",
                    action: Action::Option(visor::STORY_CASH, &["Run cash cheat once"]),
                },
                choice("Restore health", 33, &["Restore health"],
                    "Restore your current character to full health."),
                choice("Restore armor", 34, &["Restore armor"],
                    "Refill your equipped vest. Equip armor first."),
                choice("Refill both", 35, &["Health and armor"],
                    "Restore full health and refill any equipped armor."),
                choice("Drop health kit", 36, &["Place health kit"],
                    "Place a first-aid cross 3 m ahead. Walk over it on foot when hurt. One kit at a time, for two minutes."),
                Item {
                    name: "Refill ammo",
                    value: "Current weapon".into(),
                    help: "Select a weapon in the game first. Confirm to request one refill for that selection. The game decides how much it can take.",
                    action: Action::Option(37, &["Refill once"]),
                },
                Item {
                    name: "Refill all ammo",
                    value: "Owned weapons".into(),
                    help: "Fill each supported reserve to the game's limit. Shared ammo counts once. Your selection stays the same and no weapons are added.",
                    action: Action::Option(39, &["Fill all reserves"]),
                },
                choice("Weapon sets", 38, SET_NAMES,
                    "Preview with {select}. Left or Right cycles sets, including Explosives. Confirm again to add missing items to this character."),
                Item {
                    name: "Switch character",
                    value: if mandy_active() { "Jason / Mandy" } else { "Jason / Lucia" }.into(),
                    help: "Switch to your other story lead. Stand still away from interactions. Confirm and let go. This uses the game's Partner menu when available.",
                    action: Action::Option(visor::PARTNER, &["Switch partner?"]),
                },
                Item {
                    name: "Story guest",
                    value: if b.guest_pins.is_empty() {
                        format!("{} guests / on foot", GUESTS.len())
                    } else {
                        format!("{} guests / {} pinned", GUESTS.len(), b.guest_pins.len())
                    },
                    help: "Review a walking companion. You keep control of your lead. Use {pin} to pin guests this session. Pin two or more to shuffle only pins with {studio}. The Mandy slot can look like Lucia.",
                    action: Action::Option(visor::STORY_GUEST, GUESTS),
                },
                Item {
                    name: "Dismiss guest",
                    value: "Leave the scene".into(),
                    help: "Say goodbye to your temporary guest. Story partners and nearby pedestrians stay where they are.",
                    action: Action::Option(DISMISS_GUEST, &["Dismiss guest?"]),
                },
            ]
            .into_iter()
            .chain(cast_trial_rows(std::env::var("VICE_VISOR_CAST_PREVIEW").as_deref() == Ok("1")))
            .chain(lead_rows(b.lead_undo.as_ref()))
            .chain([
                Item {
                    name: "Wanted level",
                    value: "Read / clear / 1-6".into(),
                    help: "Check stars first, or choose Clear or a new level. Confirm to send one request. The story can reject or change it. No permanent police override.",
                    action: Action::Option(visor::WANTED, &[
                        "Clear wanted level", "1 star", "2 stars", "3 stars",
                        "4 stars", "5 stars", "6 stars", "Check current level",
                    ]),
                },
                Item {
                    name: "Player stats",
                    value: "Health / armor / stars".into(),
                    help: "Check your current health, equipped armor and wanted stars. Select again to refresh. This never heals you or changes your wanted level.",
                    action: Action::Option(visor::PLAYER_STATS, &["Check current stats"]),
                },
                Item {
                    name: "Guest commands",
                    value: "Check / follow / wait".into(),
                    help: "Check your invited guest's name and distance. Choose Follow, Wait here or Regroup to walk closer. Stay on foot within 60 m. Other characters stay untouched.",
                    action: Action::Option(visor::GUEST_ORDERS, &["Check distance", "Follow", "Wait here", "Regroup"]),
                },
                Item {
                    name: "Guest gestures",
                    value: match b.gesture_pin {
                        Some(i) => format!("Pinned / {}", GESTURES[i]),
                        None => format!("{} poses and dances", GESTURES.len()),
                    },
                    help: "Invite a Story guest in free roam. Up shuffles the preview. {pin} pins one gesture for this session. Down recalls it. Confirm to play for up to 8 seconds. Use Guest commands to resume Follow.",
                    action: Action::Option(GUEST_POSE, GESTURES),
                },
            ])
            .collect();
        }
        _ => {}
    }
    let mut rows = Vec::new();
    match shelf {
        Shelf::Main => {
            for (kind, name) in [
                (1, "Vehicles"),
                (2, "Civilian NPCs"),
                (3, "Props"),
                (4, "Wildlife"),
            ] {
                rows.push(Item{name,value:format!("{} models",MODELS.iter().filter(|m|m.kind==kind).count()),help:match kind {
                    1=>"Choose a vehicle, then confirm placement. Press {studio} on a model to customize it in the Garage.",
                    4=>"Pick one animal or roll a surprise. Open Wildlife and press Up for Animal Storm, a timed group with a shop floor option.",
                    _=>"Choose a category and model. Stand on foot in a clear area and confirm placement."
                },action:Action::Open(Shelf::Groups(kind))});
            }
            rows.push(Item{name:"Movie cars",value:format!("{} builds",garage::FILMS.len()),help:"Open the Garage collection. Pick a movie-inspired build and make it your own.",action:Action::Movies});
            rows.push(Item{name:"Movie bikes",value:format!("{} builds",garage::movie_bike_count()),help:if larp_gpu::emoto::enabled() {
                "Three supermotos, the Carbon RS and the original electric fitting shortcuts. For electric bikes only, choose E-Moto in Spawn."
            } else {
                "Manchez, Sanchez and Enduro supermotos with experimental street tires, plus the Carbon RS sport bike."
            },action:Action::MovieBikes});
            if let Some(category) = b.garage.electric_category() {
                rows.push(category);
            }
            rows.push(Item{name:"Spawn favorites",value:format!("{} saved",b.saved.len()),help:"Use {pin} on a model to add it here. Favorites are saved for this title.",action:Action::Open(Shelf::Saved)});
            for (i,(name,options,help)) in [
                ("Placement",SIDE,"Choose a direction relative to the character, independent of the camera."),
                ("Distance",DISTANCE,"Choose the starting distance. Vehicles may shift to a nearby clear spot. Leave room for walls and traffic."),
                ("After spawning a vehicle",SEAT,"Stay on foot by default. Enter vehicle requests the driver's seat only after a successful spawn.")
            ].into_iter().enumerate(){
                let mut row=choice(name,PLACE+i as u32,options,help);
                row.value=options[b.placement[i]].into();
                rows.push(row);
            }
            // Keep the existing model and trip shortcuts in place.
            rows.push(Item{name:"Leonida road trips",value:format!("{} regions",TRIPS.len()),help:"Six regions, each with a time-and-weather scene and a short list of models that suit it. Trips never move you.",action:Action::Open(Shelf::Trips)});
            rows.push(Item { name:"Vice Life", value:"Residents & homes".into(), help:"Open your wardrobe, edit a resident, start a job or buy a home. Your Life wallet stays separate.", action:Action::Life });
        }
        Shelf::Electric => return b.garage.electric_rows(),
        Shelf::Storm => return b.storm.rows(),
        Shelf::Trips => {
            for (i, trip) in TRIPS.iter().enumerate() {
                rows.push(Item {
                    name: trip.name,
                    value: format!("{} picks", trip.models().count()),
                    help: trip.about,
                    action: Action::Open(Shelf::Trip(i)),
                });
            }
        }
        Shelf::Trip(i) => {
            let trip = &TRIPS[i];
            let mut scene = choice(
                "Set the scene",
                SCENE + i as u32,
                std::slice::from_ref(&trip.scene),
                SCENE_HELP,
            );
            scene.value = format!("{:02}:00 / {}", trip.hour, WEATHER[trip.weather as usize]);
            rows.push(scene);
            for m in trip.models() {
                rows.push(Item{name:m.name,value:m.group.into(),help:"{select} reviews placement. Press again to spawn. {pin} toggles a favorite.",action:Action::Model(m)});
            }
        }
        Shelf::Groups(k) => {
            for group in MODELS
                .chunk_by(|x, y| x.kind == y.kind && x.group == y.group)
                .filter(|g| g[0].kind == k)
            {
                rows.push(Item{name:group[0].group,value:format!("{} models",group.len()),help:group[0].site_tip().unwrap_or("Open the list, then use {pin} on a model to save a favorite."),action:Action::Open(Shelf::Models(k,group[0].group))});
            }
            if k == 4 {
                rows.push(Item {
                    name: "Shuffle animal",
                    value: b.confirm.map_or("Roll one", |m| m.name).into(),
                    help: "Roll one animal from any group. Review it before spawning. Cancel and roll again for a different animal.",
                    action: Action::ShuffleAnimal,
                });
                rows.push(Item {
                    name: "Animal Storm",
                    value: storm::status("6 presets / 6 mixes"),
                    help: "Bring a timed group of animals into the scene. Try Checkout crew on a clear shop floor. Stop & clear ends the wave.",
                    action: Action::Open(Shelf::Storm),
                });
            }
        }
        Shelf::Models(..) | Shelf::Saved => {
            let list = if shelf == Shelf::Saved {
                b.saved.as_slice()
            } else {
                MODELS
            };
            for &m in list {
                if shelf != Shelf::Saved && shelf != Shelf::Models(m.kind, m.group) {
                    continue;
                }
                rows.push(Item{name:m.name,value:m.group.into(),help:match m.kind {
                    1 if m.code == "eboost" => "Stand-up electric scooter. Spawn stock here or open Garage and press Up for Ride + 72V. Vehicle > FAN-E scooter / 72V changes it on the road.",
                    1 if m.code == "mobilityscooter" => "Seated Boomazoom. In Vehicle, choose Road rockets for ground thrust, Arm jets for flight or Add NOS for short boosts.",
                    1 if m.placement_only() => "Place only. You stay on foot. {select} reviews the spot and {pin} saves a favorite.",
                    1 => m.site_tip().unwrap_or("Review placement with {select}. {studio} opens this vehicle in the Garage studio. {pin} saves a favorite."),
                    4=>"Stand in open space. The game controls this animal's behavior and may decline the request.",
                    _=>"{select} reviews placement. Press again to spawn. {pin} toggles a favorite."
                },action:Action::Model(m)});
            }
            if let Shelf::Models(2, _) = shelf {
                rows.insert(0, Item {
                    name: "Shuffle look",
                    value: b.confirm.map_or("Random preset", |m| m.name).into(),
                    help: "Preview one random civilian in this group. {select} confirms the spawn. Back out and pick again for a different look.",
                    action: Action::ShuffleCivilian,
                });
            }
            if rows.is_empty() {
                rows.push(Item {
                    name: "Browse models",
                    value: "Empty".into(),
                    help: "Choose a model and press {pin} to save it here.",
                    action: Action::Back,
                });
            }
        }
    }
    rows
}

fn jump(s: &mut State, shelf: Shelf, row: usize) {
    s.menu.spawn.shelf = shelf;
    s.menu.spawn.cancel();
    s.menu.cursor[SPAWN] = row;
    s.menu.top[SPAWN] = row.saturating_sub(VISIBLE - 1);
}

fn back(s: &mut State) {
    match s.menu.spawn.shelf {
        Shelf::Main => close(s),
        Shelf::Groups(_) | Shelf::Saved | Shelf::Trips | Shelf::Electric => jump(s, Shelf::Main, s.menu.spawn.root),
        Shelf::Models(k, _) => jump(s, Shelf::Groups(k), s.menu.spawn.group),
        Shelf::Storm => jump(s, Shelf::Groups(4), s.menu.spawn.group),
        Shelf::Trip(_) => jump(s, Shelf::Trips, s.menu.spawn.group),
    }
}

// The saved shelf may be open behind the Vehicle tab. Removing its last
// item from an inspection must not leave a cursor past the end of the shelf.
fn toggle_pin(s: &mut State, model: Model) {
    let b = &mut s.menu.spawn;
    s.menu.note = Some(b.toggle(&s.path, model).into());
    if b.shelf == Shelf::Saved {
        let at = s.menu.cursor[SPAWN].min(b.saved.len().saturating_sub(1));
        s.menu.cursor[SPAWN] = at;
        s.menu.top[SPAWN] = s.menu.top[SPAWN].min(at);
    }
}

pub(super) fn preview_guest(b: &mut Browser, index: usize) {
    if !b.busy() && index < GUESTS.len() {
        b.last_guest = index;
    }
}

fn guest_help(b: &Browser, i: usize) -> String {
    let toggle = if b.guest_pins.contains(&i) { "unpin" } else { "pin" };
    let warning = if GUESTS[i] == "Mandy" { " Mandy can look like Lucia." } else { "" };
    format!(
        "Guest {}/{}. {{pin}} to {toggle}. {} pinned this session. Left/Right browse all. Up/Down jump to pins. {{studio}} shuffles {}. {{select}} invites or replaces one walking guest. You keep your lead.{warning}",
        i + 1, GUESTS.len(), b.guest_pins.len(), b.guest_pool()
    )
}

// Keep the original cast indices even when jumping through a short list.
// Find and the normal chooser still start on the last selected name.
fn next_pinned_guest(b: &Browser, i: usize, forward: bool) -> Option<usize> {
    let pins = &b.guest_pins;
    if forward {
        pins.range(i + 1..).next().or_else(|| pins.first()).copied()
    } else {
        pins.range(..i).next_back().or_else(|| pins.last()).copied()
    }
}

// Both guest pickers use cast indices. The trial's "Invited guest" has
// no known cast index and is never pinned or selected by a shuffle.
fn roll_guest(b: &Browser, current: Option<usize>) -> Option<usize> {
    let mut choices = (0..GUESTS.len()).filter(|i| {
        Some(*i) != current && (!b.shuffle_guest_pins() || b.guest_pins.contains(i))
    });
    let pick = shuffled(choices.clone().count(), None)?;
    choices.nth(pick)
}

fn roll_gesture(current: usize, last: Option<usize>) -> Option<usize> {
    let mut alternatives = (0..GESTURES.len()).filter(|&i| i != current && Some(i) != last);
    let pick = shuffled(alternatives.clone().count(), None)?;
    alternatives.nth(pick)
}

// Find has already focused the live Guest gestures row. Start its regular
// review for this visit only. A later open still starts at the session pin.
pub(super) fn review_gesture(s: &mut State, index: usize) {
    if s.menu.page != PLAYER || s.menu.spawn.busy() || index >= GESTURES.len() {
        return;
    }
    s.menu.repeat = None;
    s.menu.spawn.choice = Some(index);
    s.menu.spawn.player_review = Some(GUEST_POSE);
}

fn stale_review(b: &Browser, page: usize, row: Option<&Item>) -> bool {
    let Some(i) = b.choice else { return false };
    page == PLAYER && !matches!(row.map(|row| &row.action),
        Some(Action::Option(op, values)) if Some(*op) == b.player_review && i < values.len())
}

// Finder targets an ID, never an ordinal in the distance-sorted list.
// Return to the non-actionable location row on exit, even after a stale search.
pub(super) fn locate_landmark(s: &mut State, id: &str) -> bool {
    let site = visor::life_site();
    let mut places = teleport::Places::open(&s.menu.routes, site);
    if !places.select_city(id, site) { return false; }
    let Some(root) = items_in(&s.menu.spawn, WORLD, Shelf::Main, None)
        .iter().position(|item| matches!(item.action, Action::Teleport)) else { return false; };
    s.menu.spawn.cancel();
    s.menu.page = WORLD;
    s.menu.spawn.world_root = Some((root, WorldView::Teleport));
    s.menu.cursor[WORLD] = teleport::LOCATION;
    s.menu.top[WORLD] = 0;
    s.menu.repeat = None;
    s.menu.spawn.places = Some(places);
    true
}

pub(super) fn act(s: &mut State, a: u32) {
    let page = s.menu.page;
    if page == WORLD && let Some(places) = &mut s.menu.spawn.places {
        if a & (BACK | PREV_PAGE | NEXT_PAGE) != 0 {
            s.menu.spawn.places = None;
            s.menu.repeat = None;
            if a & BACK == 0 {
                navigate(s, a & (PREV_PAGE | NEXT_PAGE), 0);
            }
        } else if a == STUDIO_KEY {
            let (name, xyz) = places.target();
            s.menu.note = Some(s.menu.street.toggle_guide(name, xyz, Instant::now()).into());
        } else {
            places.browse(a, visor::life_site());
        }
        return;
    }
    if page == RIDE && s.menu.spawn.inspection.is_some() {
        shop::act(s, a);
        return;
    }
    if page == GARAGE {
        garage::act(s, a);
        return;
    }
    if garage::riding_from_spawn(s) {
        s.menu.repeat = None;
        if a & (BACK | LEFT | RIGHT | PREV_PAGE | NEXT_PAGE) != 0 {
            s.menu.spawn.cancel();
            s.menu.note = Some("Ride cancelled. A bike may remain parked.".into());
            if a & BACK == 0 { navigate(s, a, 0); }
        }
        return;
    }
    let b = &mut s.menu.spawn;
    let at = s.menu.cursor[page];
    let list = items(b, page);
    if stale_review(b, page, list.get(at)) {
        b.cancel();
        s.menu.repeat = None;
        if a & BACK == 0 { s.menu.note = Some(LEAD_CHANGED.into()); }
        s.menu.cursor[page] = at.min(list.len().saturating_sub(1));
        scroll(s);
        return;
    }
    let Some(row) = list.get(at) else {
        s.menu.cursor[page] = 0;
        scroll(s);
        return;
    };
    if let Some(m) = b.confirm {
        if m.kind == 1 && a & (BACK | CONFIRM) == 0 {
            b.aim(a);
            return;
        }
        b.confirm = None;
        if a & BACK == 0 && a & CONFIRM != 0 {
            s.menu.note = visor::submit_model(m.kind, m.key, b.flags(m), m.name)
                .err().map(String::from);
        }
        b.parking = None;
        return;
    }
    if let Some(i) = b.choice {
        let Action::Option(op, values) = row.action else {
            if b.lead_edit.is_some() && a & BACK == 0 {
                s.menu.note = Some(LEAD_CHANGED.into());
            }
            b.cancel();
            return;
        };
        if matches!(op, teleport::OP | MANDY_OUTFIT | MANDY_WEAR | UNDO_LEAD | visor::PARTNER | visor::STORY_GUEST | visor::GUEST_ORDERS | GUEST_POSE | DISMISS_GUEST | visor::CAST_PREVIEW | RETURN_LEAD) || (world::APPLY..=world::LAST).contains(&op) {
            // Don't repeat into an outfit change or a scene overwrite.
            // Confirm the visible action with an independent press.
            s.menu.repeat = None;
            if page == PLAYER && b.can_shuffle_guest() {
                let offset = usize::from(op == visor::CAST_PREVIEW);
                let current = i.checked_sub(offset);
                if a == STUDIO_KEY {
                    if let Some(next) = roll_guest(b, current) {
                        b.choice = Some(next + offset);
                    }
                    return;
                }
                if a == PIN {
                    s.menu.note = Some(match current {
                        None => "Choose a name with Left/Right to pin a guest.".into(),
                        Some(n) if b.guest_pins.insert(n) =>
                            format!("Pinned {}. Up/Down jumps between pinned guests.", GUESTS[n]),
                        Some(n) => {
                            b.guest_pins.remove(&n);
                            format!("Unpinned {}.", GUESTS[n])
                        }
                    });
                    return;
                }
                // A fresh confirm while still holding the trigger or pin
                // button must not invite or take control of a guest.
                if a == CONFIRM && s.menu.held & (STUDIO_KEY | PIN) != 0 {
                    s.menu.note = Some("Release shuffle and pin before confirming.".into());
                    return;
                }
                if matches!(a, UP | DOWN) && !b.guest_pins.is_empty() {
                    // Invited guest sits immediately before the first cast ID.
                    let from = current.unwrap_or(if a == DOWN { GUESTS.len() - 1 } else { 0 });
                    b.choice = next_pinned_guest(b, from, a == DOWN).map(|next| next + offset);
                    return;
                }
            }
            if op == GUEST_POSE && a == UP {
                if let Some(next) = roll_gesture(i, b.last_gesture_roll) {
                    b.last_gesture_roll = Some(next);
                    b.choice = Some(next);
                }
                return;
            }
            if op == GUEST_POSE && a == DOWN && b.gesture_pin.is_some() {
                b.choice = b.gesture_pin;
                return;
            }
            if op == GUEST_POSE && a == PIN {
                let pin = b.gesture_pin != Some(i);
                b.gesture_pin = pin.then_some(i);
                s.menu.note = Some(if pin {
                    format!("Pinned {} for this session. Reopen to review.", values[i])
                } else {
                    format!("Unpinned {}.", values[i])
                });
                return;
            }
            if a & BACK == 0 && !matches!(a, UP | DOWN | LEFT | RIGHT | CONFIRM) {
                return;
            }
        }
        if a & BACK != 0 {
            b.cancel();
        } else if a & CONFIRM != 0 {
            b.choice = None;
            b.player_review = None;
            if (world::HOUR..=world::LAST).contains(&op) {
                s.menu.note = b.scenes.confirm(&s.path, op, i).unwrap_or_else(Some).map(String::from);
                return;
            }
            if op == night::THEORY {
                if let Some((_, WorldView::Case(case))) = b.world_root && page == WORLD {
                    s.menu.note = Some(b.night.file(case, i).into());
                }
                return;
            }
            if op == UNDO_LEAD {
                let reviewed = b.lead_edit.take();
                let result = b.lead_undo.as_ref().ok_or(LEAD_CHANGED)
                    .and_then(|undo| undo.restore(reviewed.as_ref()));
                s.menu.note = Some(match result {
                    Ok(()) => {
                        b.lead_undo = None;
                        "Character settings restored. Reload your save if needed."
                    }
                    Err(error) => error,
                }.into());
                // Restoring a lead can resize the list above the Undo row.
                s.menu.cursor[PLAYER] = items(b, PLAYER).iter()
                    .position(|item| item.name == "Undo character settings").unwrap_or(0);
                scroll(s);
                life::refresh_mandy(s);
                return;
            }
            if (LEAD..NOW).contains(&op) {
                let row = if op == LEAD + 3 { 1 } else { (op - LEAD) as usize };
                s.menu.note = Some(set_lead(b.lead_edit.take(), row, i, &mut b.lead_undo).into());
                life::refresh_mandy(s);
                return;
            }
            let changes_power = matches!(op, 13 | BIKE_CVT | FAN_E)
                || (op == 22 && shop::nitrous_choice(i).0 == 13);
            let sent = match op {
                _ if changes_power && overlay::perf::rocket_road_grip().is_some() => Err(CUT_ROAD),
                _ if changes_power && overlay::perf::rocket_flight_status().is_some() => Err(CUT_FLIGHT),
                FAN_E => visor::submit(13, if i == 0 { visor::FAN_ON } else { visor::FAN_OFF }, 0, values[i]),
                ROAD_ROCKETS => choose_road_mode(i),
                ROCKET if overlay::perf::rocket_flight_status().is_none() =>
                    Err("Jets are no longer active. Check your seat and F9."),
                ROCKET if i == 0 => Ok(()), // Keep the current jets armed.
                ROCKET => visor::submit(13, visor::ROCKET_OFF, 0, values[i]),
                BIKE_CVT => {
                    let tune = match i {
                        0 => visor::BIKE_CVT_TUNE,
                        1 => visor::EXTENDED_CVT_TUNE,
                        2 => visor::RESET_CVT_TUNE,
                        _ => visor::RESTORE_CVT_TUNE,
                    };
                    visor::submit(13, tune, 0, values[i])
                }
                22 => {
                    let (command, value) = shop::nitrous_choice(i);
                    visor::submit(command, value, 0, values[i])
                }
                sets::DIRECTOR..=sets::BUILDER => sets::apply(b, op, i),
                teleport::OP => teleport::command(at)
                    .ok_or("Location is read only.")
                    .and_then(|value| visor::submit(teleport::OP, value, 0, row.name)),
                visor::PARTNER => visor::check_partner().map(|id| {
                    s.menu.partner = Some(partner::Switch::checking(id));
                }),
                visor::STORY_GUEST => visor::submit(op, i as u64 + 1, 0, values[i]),
                GUEST_POSE => visor::submit(visor::GUEST_ORDERS, i as u64 + 4, 0, values[i]),
                DISMISS_GUEST => visor::submit(visor::STORY_GUEST, 0, 0, row.name),
                RETURN_LEAD => visor::submit(visor::CAST_PREVIEW, 0, 0, row.name),
                visor::CAST_PREVIEW => visor::submit_guest_trial(trial_value(i), values[i], mandy_active()),
                storm::START | storm::SINGLE | storm::FIRST..=storm::LAST => b.storm.confirm(op, i),
                night::MOOD => night::stage(i),
                NOW => visor::submit(20, local_hour(), 0, "This PC's hour"),
                SCENE.. => set_scene((op - SCENE) as usize + i),
                PLACE.. => {
                    b.placement[(op - PLACE) as usize] = i;
                    Ok(())
                }
                _ => visor::submit(op, i as u64, 0, values[i]),
            };
            if op == 38 && sent.is_ok() {
                b.last_set = i;
            }
            if op == visor::STORY_GUEST && sent.is_ok() {
                b.last_guest = i;
            }
            if op == visor::CAST_PREVIEW && sent.is_ok() {
                if i != 0 { b.last_guest = i - 1; }
                // Leave Return selected so even a short trial can be ended
                // immediately. Keep the response visible until the user exits.
                s.menu.cursor[PLAYER] = at + 1;
                scroll(s);
            }
            s.menu.note = sent.err().map(String::from);
        } else if a & (UP | LEFT | DOWN | RIGHT) != 0 {
            let len = values.len();
            b.choice = Some((i + if a & (UP | LEFT) != 0 { len - 1 } else { 1 }) % len);
        }
        return;
    }
    if a & BACK != 0 && page == SPAWN {
        back(s);
        return;
    }
    if page == WORLD && a & (BACK | LEFT | RIGHT | PREV_PAGE | NEXT_PAGE) != 0
        && let Some((root, view)) = b.world_root.take()
    {
        s.menu.cursor[WORLD] = match view {
            WorldView::CaseTravel { case, row } if a & BACK != 0 => {
                b.world_root = Some((root, WorldView::Case(case)));
                row
            }
            WorldView::Case(case) if a & BACK != 0 => {
                b.world_root = Some((root, WorldView::Cases));
                case
            }
            _ => root,
        };
        scroll(s);
        if a & BACK == 0 {
            navigate(s, a, list.len());
        }
        return;
    }
    if page == WORLD && a == STUDIO_KEY && at == teleport::LOCATION
        && matches!(b.world_root, Some((_, WorldView::Teleport | WorldView::CaseTravel { .. })))
    {
        s.menu.repeat = None;
        b.places = Some(teleport::Places::open(&s.menu.routes, visor::life_site()));
        return;
    }
    if a & STUDIO_KEY != 0 && let Action::Electric(bike, _) = row.action {
        garage::spawn_electric(s, bike);
        return;
    }
    if a & STUDIO_KEY != 0
        && let Action::Model(m) = row.action
        && m.kind == 1
    {
        if m.placement_only() {
            s.menu.note = Some("Place only. This model has no Garage controls.".into());
            return;
        }
        garage::draft(s, m);
        return;
    }
    if a & PIN != 0 {
        if let Action::Model(m) = row.action {
            toggle_pin(s, m);
        }
        return;
    }
    if navigate(s, a, list.len()) || a & CONFIRM == 0 {
        return;
    }
    let b = &mut s.menu.spawn;
    match row.action {
        Action::MyScenes => {
            b.world_root = Some((at, WorldView::MyScenes));
            s.menu.cursor[WORLD] = 0;
            scroll(s);
        }
        Action::Teleport => {
            b.world_root = Some(match b.world_root {
                Some((root, WorldView::Case(case))) => (root, WorldView::CaseTravel { case, row: at }),
                _ => (at, WorldView::Teleport),
            });
            s.menu.cursor[WORLD] = 0;
            scroll(s);
        }
        Action::Cases => {
            b.world_root = Some((at, WorldView::Cases));
            s.menu.cursor[WORLD] = 0;
            scroll(s);
        }
        Action::Case(case) => {
            if let Some((root, WorldView::Cases)) = b.world_root {
                b.world_root = Some((root, WorldView::Case(case)));
                s.menu.cursor[WORLD] = b.night.resume(case);
                scroll(s);
            }
        }
        Action::Clue(case) => s.menu.note = Some(b.night.select(case, at).into()),
        Action::Open(shelf) => {
            if b.shelf == Shelf::Main {
                b.root = at;
            } else {
                b.group = at;
            }
            jump(s, shelf, 0);
        }
        Action::Model(m) => {
            if m.kind == 1 && m.start_wide() {
                b.parking = Some(b.spot(m));
            }
            b.confirm = Some(m);
        }
        Action::ShuffleCivilian => {
            b.confirm = shuffle_civilian(b.shelf, b.last_look);
            b.last_look = b.confirm;
        }
        Action::ShuffleAnimal => {
            b.confirm = storm::shuffle(b.last_animal);
            b.last_animal = b.confirm;
        }
        Action::StopStorm => s.menu.note = storm::stop().err().map(String::from),
        Action::Option(sets::WILDCARD, values) => {
            b.last_shot = shuffled(values.len(), b.last_shot);
            b.choice = b.last_shot;
        }
        Action::Inspect => shop::open(s),
        Action::ChainTest(id) => s.menu.note = Some(larp_gpu::emoto::request_chain_test(id).into()),
        Action::AddNos => {
            let (op, value) = shop::nitrous_choice(0);
            s.menu.note = visor::submit(op, value, 0, "NOS Burst 5x").err().map(String::from);
        }
        Action::Option(ROAD_ROCKETS, _) => match road_mode() {
            // Default to Off when active. Back cancels, Left and Right switch grip.
            Ok(active) => b.choice = Some(if active.is_some() { 2 } else { 0 }),
            Err(reason) => s.menu.note = Some(reason.into()),
        },
        Action::Option(ROCKET, _) if overlay::perf::rocket_flight_status().is_none() => {
            s.menu.note = match overlay::perf::nos_burst_state() {
                overlay::perf::BurstState::NoDriver => Some("Take the Boomazoom driver's seat first.".into()),
                overlay::perf::BurstState::FanE => Some("Jets need the seated Boomazoom. Garage > Rocket scooter.".into()),
                overlay::perf::BurstState::Jets => Some("Jets are already armed. Check F9.".into()),
                _ => visor::submit(13, visor::ROCKET_ON, 0, "Arm jets").err().map(String::from),
            };
        }
        Action::Movies => garage::movies(s),
        Action::MovieBikes => garage::movie_bikes(s),
        Action::Electric(bike, mode) => garage::ride_electric(s, bike, mode),
        Action::Life => { s.menu.page = LIFE; scroll(s); }
        Action::JasonClothes => life::open_jason_clothes(s),
        Action::MandyClothes => life::open_mandy_clothes(s),
        Action::GodMode => s.menu.note = visor::toggle_god().err().map(String::from),
        Action::Unavailable if row.name == "Current location" => {}
        Action::Unavailable => s.menu.note = Some(row.value.clone()),
        Action::Option(op, _) if (LEAD..NOW).contains(&op) => match lead_file() {
            Some(file) => {
                if matches!(op, MANDY_WEAR | UNDO_LEAD) {
                    s.menu.repeat = None;
                    if a != CONFIRM { return; }
                }
                let lead = lead::parse(&file.1);
                b.choice = if op == UNDO_LEAD {
                    Some(0)
                } else if let Some(group) = lead::collection((op - LEAD) as usize) {
                    match lead.in_collection(group) {
                        Ok(index) => Some(index.unwrap_or(0)),
                        Err(reason) => {
                            s.menu.note = Some(reason.into());
                            return;
                        }
                    }
                } else if op == LEAD + 3 {
                    shuffled(lead::LOOKS.len(), Some(lead.picks[1]))
                } else {
                    Some(lead.picks[(op - LEAD) as usize])
                };
                b.lead_edit = Some(file);
                b.player_review = Some(op);
            }
            None => s.menu.note = Some(LEAD_MISSING.into()),
        },
        Action::Option(op @ storm::FIRST_PRESET..=storm::LAST_PRESET, _) if page == SPAWN && b.shelf == Shelf::Storm => {
            s.menu.note = b.storm.confirm(op, 0).err().map(String::from);
        }
        Action::Option(op, _) => {
            if op == teleport::OP || (world::APPLY..=world::LAST).contains(&op) {
                s.menu.repeat = None;
                if a != CONFIRM { return; }
            }
            b.player_review = (page == PLAYER).then_some(op);
            b.choice = Some(match op {
                world::HOUR..=world::LAST => b.scenes.pick(op),
                FAN_E => usize::from(overlay::perf::fan_e_enabled()),
                ROCKET => 1, // Active flight always requires a separate cut confirmation.
                storm::FIRST..=storm::LAST => b.storm.pick(op),
                night::THEORY => match b.world_root {
                    Some((_, WorldView::Case(case))) if page == WORLD => b.night.answer(case),
                    _ => 0,
                },
                night::MOOD => match b.world_root {
                    Some((_, WorldView::Case(case))) if page == WORLD => case,
                    _ => 0,
                },
                SCENE.. => 0,
                PLACE.. => b.placement[(op - PLACE) as usize],
                20 => match b.world_root {
                    Some((_, WorldView::Case(case))) if page == WORLD => night::hour(case),
                    _ => 12,
                },
                38 => b.last_set,
                visor::WANTED => 7, // Default to read-only even after an edit.
                visor::PHOTO_CLOCK => 2,
                visor::STORY_GUEST => b.last_guest,
                GUEST_POSE => b.gesture_pin.unwrap_or(0),
                _ => 0,
            })
        }
        Action::Drive => {
            s.menu.page = DRIVE;
            s.menu.cursor[DRIVE] = 0;
            scroll(s);
        }
        Action::Back => back(s),
    }
}

pub(super) fn pad_keys(s: &State) -> &'static str {
    let b = &s.menu.spawn;
    if s.menu.page == WORLD && let Some(places) = &b.places {
        return if places.in_city() {
            "Up/Down   Left/Right Group   Y Nearby   RT Track   A Nearest   B Back"
        } else {
            "Up/Down   Left/Right List   Y Directory   RT Track   A Nearest   B Back"
        };
    }
    if s.menu.page == SPAWN && b.shelf == Shelf::Electric {
        return if garage::riding_from_spawn(s) { "B Cancel" }
        else { "Up/Down Move   A Select   RT Tune   B Back   LB/RB Tabs   X Find" };
    }
    if s.menu.page == RIDE && let Some(sheet) = &b.inspection {
        return sheet.keys(b, true);
    }
    if let Some(m) = b.confirm {
        return if m.kind == 1 { PARK_PAD } else { "A Spawn   B Cancel" };
    }
    if let Some(choice) = b.choice {
        if b.player_review == Some(visor::CAST_PREVIEW) {
            return match choice.checked_sub(1) {
                None => "Left/Right All   Up/Down Pins   RT Shuffle   A Start trial   B Back",
                Some(i) if b.guest_pins.contains(&i) =>
                    "Left/Right All   Up/Down Pins   RT Shuffle   Y Unpin   A Start   B Back",
                Some(_) => "Left/Right All   Up/Down Pins   RT Shuffle   Y Pin   A Start   B Back",
            };
        }
        if b.player_review == Some(visor::STORY_GUEST) {
            return if b.guest_pins.contains(&choice) {
                "Left/Right All   Up/Down Pins   RT Shuffle   Y Unpin   A Invite   B Back"
            } else {
                "Left/Right All   Up/Down Pins   RT Shuffle   Y Pin   A Invite   B Back"
            };
        }
        if b.player_review == Some(GUEST_POSE) {
            return if b.gesture_pin == b.choice {
                "Left/Right Choose   Up Shuffle   Y Unpin   A Play   B Back"
            } else {
                "Left/Right Choose   Up Shuffle   Y Pin   A Play   B Back"
            };
        }
        return "Left/Right Choose   A Confirm   B Cancel";
    }
    if s.menu.page == SPAWN
        && let Some(Item { action: Action::Model(m), .. }) = items(b, SPAWN).get(s.menu.cursor[SPAWN])
    {
        return if m.kind == 1 && !m.placement_only() {
            "A Review   B Back   Y Pin   RT Studio   LT Garage   LB/RB Tabs   X Find"
        } else {
            "A Review   B Back   Y Pin   LT Garage   LB/RB Tabs   X Find   RS RAM"
        };
    }
    if s.menu.page == SPAWN {
        "X Find   Up/Down Move   A Select   B Back   LB/RB Tabs   LT Garage"
    } else {
        "Up/Down Move   A Select   B Back   LB/RB Tabs   X Spawn   LT Garage   RS RAM"
    }
}

pub(super) fn keys(b: &Browser, page: usize) -> &'static str {
    if page == WORLD && let Some(places) = &b.places {
        return if places.in_city() {
            "Up/Down   Left/Right group   F nearby   V track   Enter nearest   Esc back"
        } else {
            "Up/Down   Left/Right list   F directory   V track   Enter nearest   Esc back"
        };
    }
    if let Some(sheet) = &b.inspection {
        return sheet.keys(b, false);
    }
    if b.confirm.is_some_and(|m| m.kind == 1) {
        PARK_KEYS
    } else if b.confirm.is_some() {
        "Enter/A spawn     Esc/B cancel     F10 close"
    } else if let (Some(visor::CAST_PREVIEW), Some(choice)) = (b.player_review, b.choice) {
        match choice.checked_sub(1) {
            None => "Left/Right all   Up/Down pins   V shuffle   Enter start trial   Esc back",
            Some(i) if b.guest_pins.contains(&i) =>
                "Left/Right all  Up/Down pins  V shuffle  F unpin  Enter start  Esc back",
            Some(_) => "Left/Right all  Up/Down pins  V shuffle  F pin  Enter start  Esc back",
        }
    } else if b.player_review == Some(visor::STORY_GUEST) && b.choice.is_some() {
        if b.choice.is_some_and(|i| b.guest_pins.contains(&i)) {
            "Left/Right all  Up/Down pins  V shuffle  F unpin  Enter invite  Esc back"
        } else {
            "Left/Right all  Up/Down pins  V shuffle  F pin  Enter invite  Esc back"
        }
    } else if b.player_review == Some(GUEST_POSE) && b.choice.is_some() {
        if b.gesture_pin == b.choice {
            "Left/Right choose   Up shuffle   F unpin   Enter play   Esc back"
        } else {
            "Left/Right choose   Up shuffle   F pin   Enter play   Esc back"
        }
    } else if b.choice.is_some() {
        "Left/Right choose    Enter/A confirm    Esc/B cancel"
    } else if page == SPAWN && b.shelf == Shelf::Electric {
        if b.garage.editing() { "Esc/B cancel" }
        else { "Up/Down move   Enter/A select   V tune   Esc/B back" }
    } else if page == SPAWN && b.shelf == Shelf::Storm {
        "Up/Down move   Enter/A select   Esc/B back   G Garage   S/X Spawn   R RAM"
    } else {
        "/ Find   Enter select   F Pin   Esc Back   G Garage   Q Recall   S Spawn"
    }
}

pub(super) fn show(s: &State) {
    let page = s.menu.page;
    if page == WORLD && let Some(places) = &s.menu.spawn.places {
        places.show(s, visor::life_site());
        return;
    }
    if page == RIDE && let Some(sheet) = &s.menu.spawn.inspection {
        sheet.show(s);
        return;
    }
    if page == GARAGE {
        garage::show(s);
        return;
    }
    let b = &s.menu.spawn;
    let list = items(b, page);
    let at = s.menu.cursor[page];
    let title = match page {
        RIDE => "Vehicle / Live studio",
        WORLD => match b.world_root {
            Some((_, WorldView::MyScenes)) => "World / My scenes",
            Some((_, WorldView::Cases)) => "Night cases   /   Player reports",
            Some((_, WorldView::Case(case))) => night::title(case),
            Some(_) => "World / Teleport   •   Outdoor free roam",
            None => "World / time and streets",
        },
        PLAYER => "Player / current character",
        _ => match b.shelf {
            Shelf::Main => "Spawn / offline story mode",
            Shelf::Electric => "Spawn / E-Moto",
            Shelf::Groups(1) => "Spawn / vehicles",
            Shelf::Groups(2) => "Spawn / civilians",
            Shelf::Groups(4) => "Spawn / Wildlife",
            Shelf::Groups(_) => "Spawn / props",
            Shelf::Models(_, name) => name,
            Shelf::Storm => "Wildlife / Animal Storm",
            Shelf::Saved => "Spawn / favorites",
            Shelf::Trips => "Spawn / Leonida road trips",
            Shelf::Trip(i) => TRIPS[i].name,
        },
    };
    let stale = stale_review(b, page, list.get(at));
    let help = if stale {
        LEAD_CHANGED.into()
    } else if page == WORLD && list.get(at).is_some_and(|row| row.name == "Current location") {
        format!("{{studio}} opens Nearby places for distances and directions. {}", list[at].help)
    } else if let Some(m) = b.confirm {
        let [side, dist, _] = b.placement;
        if m.kind == 1 {
            b.vehicle_help(m)
        } else {
            format!(
                "Spawn {}?   {} / {} / Stay on foot.\nCheck for open ground first. Press {{select}} to confirm.",
                m.name, SIDE[side], DISTANCE[dist]
            )
        }
    } else if let (Some(Item { action: Action::Option(op @ world::HOUR..=world::LAST, _), .. }), Some(i)) = (list.get(at), b.choice) {
        b.scenes.help(*op, i)
    } else if let (Some(Item { action: Action::Option(night::THEORY, _), .. }), Some(i),
        Some((_, WorldView::Case(case)))) = (list.get(at), b.choice, b.world_root)
    {
        night::reflection(case, i).into()
    } else if let (Some(Item { action: Action::Option(21, _), .. }), Some(6 | trips::MAX_THUNDERSTORM)) = (list.get(at), b.choice) {
        STORM_WARNING.into()
    } else if let (Some(Item { action: Action::Option(visor::STORY_GUEST, _), .. }), Some(i)) = (list.get(at), b.choice) {
        guest_help(b, i)
    } else if let (Some(Item { action: Action::Option(visor::CAST_PREVIEW, _), .. }), Some(i)) = (list.get(at), b.choice) {
        trial_help(b, i)
    } else if let (Some(Item { action: Action::Option(MANDY_WEAR, _), .. }), Some(i)) = (list.get(at), b.choice) {
        lead::wears_help(i).into()
    } else if let (Some(Item { action: Action::Option(13, _), .. }), Some(i)) = (list.get(at), b.choice) {
        live_power_help(13, i, overlay::perf::bike_cvt_enabled())
    } else if let (Some(Item { action: Action::Option(22, _), .. }), Some(i)) = (list.get(at), b.choice) {
        live_power_help(22, i, overlay::perf::bike_cvt_enabled())
    } else if let (Some(Item { action: Action::Option(FAN_E, _), .. }), Some(i)) = (list.get(at), b.choice) {
        if i == 0 { FAN_ON } else { FAN_OFF }.into()
    } else if let (Some(Item { action: Action::Option(ROCKET, _), .. }), Some(i)) = (list.get(at), b.choice) {
        if i == 0 { ROCKET_ON } else { ROCKET_OFF }.into()
    } else if let (Some(Item { action: Action::Option(ROAD_ROCKETS, _), .. }), Some(i)) = (list.get(at), b.choice) {
        match i {
            0 => ROAD_STREET,
            1 => ROAD_GRIP,
            _ => ROAD_OFF,
        }.into()
    } else if let (Some(Item { action: Action::Option(BIKE_CVT, _), .. }), Some(i)) = (list.get(at), b.choice) {
        match i {
            0 if visor::extra_manchez_rideable() => "Roll forward at 75% throttle or more. Braking pauses the pull. Assist fades by 120 mph, or 135 mph on Ultra Bee, Ember MX or XE Pro R trials.",
            1 if visor::extra_manchez_rideable() => "Keeps your tune and gearbox. Assist fades by 150 mph, or 165 mph on Ultra Bee, Ember MX or XE Pro R trials. Actual speed depends on your ride.",
            0 => CVT_ON,
            1 => CVT_LONG,
            2 => CVT_OFF,
            _ => CVT_RESTORE,
        }.into()
    } else if page == SPAWN && b.shelf == Shelf::Storm {
        list.get(at)
            .map_or_else(String::new, |row| b.storm.help(row, b.choice))
    } else if let (Some(Item { action: Action::Option(op @ sets::DIRECTOR..=sets::BUILDER, _), .. }), Some(i)) = (list.get(at), b.choice) {
        sets::help(b, *op, i)
    } else if let (Some(Item { action: Action::Option(visor::STORY_CASH, _), .. }), Some(_)) = (list.get(at), b.choice) {
        "Change cash and BuckMe? Both can persist in story saves. Press {select} to run the cheat once.".into()
    } else if let (Some(Item { action: Action::Option(38, _), .. }), Some(i)) = (list.get(at), b.choice) {
        set_preview(i)
    } else {
        list.get(at).map_or("", |r| r.help).into()
    };
    let rows = list
        .iter()
        .enumerate()
        .skip(s.menu.top[page])
        .map(|(i, item)| {
            let mut value = item.value.clone();
            let mut label = item.name.to_owned();
            let tag = match item.action {
                Action::Model(m) => {
                    if b.saved.contains(&m) {
                        label.insert_str(0, "* ");
                    }
                    if b.confirm == Some(m) {
                        "SPAWN?"
                    } else {
                        "review"
                    }
                }
                Action::Option(_, options) if i == at && !stale && b.choice.is_some() => {
                    value = format!("< {} >", options.get(b.choice.unwrap()).unwrap_or(&"Unavailable"));
                    "confirm"
                }
                Action::GodMode => "toggle",
                Action::AddNos => "equip",
                Action::Option(ROCKET, _) if item.name == "Arm jets" => "arm",
                Action::Unavailable if item.name == "Current location" => "places",
                Action::Unavailable if matches!(item.name, "NOS Burst" | "Arm jets" | "Road rockets") => "info",
                Action::Electric(bike, _) if larp_gpu::emoto::status(bike).is_some() => "active",
                Action::Electric(_, larp_gpu::emoto::Mode::Parked) => "parked",
                Action::Electric(..) => "ready",
                Action::Clue(case) => b.night.tag(case, i),
                Action::ShuffleCivilian | Action::ShuffleAnimal if b.confirm.is_some() => "SPAWN?",
                Action::ShuffleCivilian | Action::ShuffleAnimal => "roll",
                Action::StopStorm => "stop",
                Action::Option(storm::FIRST_PRESET..=storm::LAST_PRESET, _) => "start",
                Action::Inspect => "scan",
                Action::ChainTest(_) => "test",
                Action::Option(storm::START, _) => "review",
                Action::Option(teleport::OP | visor::STORY_CASH | visor::PARTNER | DISMISS_GUEST | visor::CAST_PREVIEW | RETURN_LEAD | UNDO_LEAD, _) => "review",
                Action::Option(..) => "choose",
                Action::Unavailable => "off",
                _ => "open",
            };
            (label, value, tag)
        });
    let status = match (page, b.world_root, list.get(at).map(|r| r.action)) {
        (WORLD, Some((_, WorldView::Cases)), _) => night::GUIDE.into(),
        (WORLD, Some((_, WorldView::Case(case))), Some(Action::Clue(_) | Action::Option(night::THEORY, _))) =>
            b.night.status(case),
        _ => visor::status(),
    };
    extra_panel(s, title, list.len(), rows, &help, &status);
}
