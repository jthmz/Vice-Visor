//! Spawn offers one-press rides on measured bikes. Garage keeps manual
//! fitting and parked previews. Stock and saved spawns stay unchanged.
use super::*;
use larp_gpu::emoto::{self, Adjustment, Bike, Mode, MotorMix, Status};
use std::time::{Duration, Instant};
mod preset;

const ROWS: usize = 15;
const WINDOW: usize = 8;
const TRIAL: usize = 5;
const FRONT_RIM: usize = 6;
const GRIP_HEIGHT: usize = 9;
const GRIP_REACH: usize = 10;
const MOTOR_SOUND: usize = 11;
const LIVERY: usize = 12;
const RESET_FIT: usize = 13;
const RESTORE: usize = ROWS - 1;
type RowSpec = (String, String, &'static str);

// The narrow dock expects exactly eight populated rows, even when the
// regular menu has room for more.
fn first_visible(at: usize) -> usize {
    at.saturating_sub(WINDOW - 3).min(ROWS - WINDOW)
}

// The last window scrolls past the front rim. Keep the header silhouette
// accurate without another status lookup while both rows are in view.
pub(super) fn hidden_front_rim(top: usize, bike: Bike) -> Option<u8> {
    if top <= FRONT_RIM { return None; }
    emoto::status(bike).map(|s| s.front_in)
}

// The runner validates packs once at startup. Never add a placeholder
// for a missing or rejected optional pack, or shift either existing slot.
fn lineup(mode: impl Fn(Bike) -> Result<Mode, &'static str>) -> Vec<Bike> {
    Bike::ALL.into_iter().filter(|&bike| {
        matches!(bike, Bike::Light | Bike::Ultra) || mode(bike).is_ok()
    }).collect()
}

fn available() -> &'static [Bike] {
    static SHOWN: std::sync::OnceLock<Vec<Bike>> = std::sync::OnceLock::new();
    if !emoto::enabled() { return &[]; }
    SHOWN.get_or_init(|| lineup(emoto::mode))
}

// Spawn only offers validated packs. Garage keeps its two permanent
// troubleshooting slots, even when one of the Surron files is missing.
pub(super) fn installed() -> Vec<(Bike, Mode)> {
    Bike::ALL.into_iter().filter_map(|bike| emoto::mode(bike).ok().map(|mode| (bike, mode))).collect()
}

impl Garage {
    pub(in crate::settings::menu::spawn) fn electric_category(&self) -> Option<Item> {
        let count = self.electric.len();
        if count == 0 { return None; }
        Some(Item {
            name: "E-Moto",
            value: if count == 1 { "1 bike".into() } else { format!("{count} bikes") },
            help: "Ride alone. A passenger brings back the stock bike. Stand on foot facing a clear, level road. {studio} opens tuning.",
            action: Action::Open(Shelf::Electric),
        })
    }

    pub(in crate::settings::menu::spawn) fn electric_rows(&self) -> Vec<Item> {
        let active = emoto::bound_bike().map(|(bike, _)| bike);
        self.electric.iter().map(|&(bike, mode)| {
            let (value, help) = match (mode, self.edit) {
                (Mode::Manual, Some(Edit::SwitchRide { bike: id, .. })) if id == bike =>
                    ("Switching…", "Switching bikes. Stay on foot and keep the road clear. {back} cancels the ride."),
                (Mode::Manual, Some(Edit::QuickRide(_, _, id))) if id == bike =>
                    ("Spawning…", "Stay on foot and face the road. {back} cancels the ride. The bike may still appear."),
                (Mode::Manual, Some(Edit::QuickFit(_, _, id))) if id == bike =>
                    ("Getting on…", "Keep the bike in view. Waiting for the parked model before checking the seat. {back} cancels."),
                (Mode::Manual, Some(Edit::QuickSeat(_, id, _) | Edit::Seated { bike: id, .. })) if id == bike =>
                    ("Checking seat…", "Wait for the driver seat. F10 closes when you’re on the bike."),
                (Mode::Manual, _) if active == Some(bike) =>
                    ("Ride parked bike", "Ride alone. A passenger brings back the stock bike. Face your empty bike within 6 m. {select} mounts. {studio} opens tuning."),
                (Mode::Manual, _) if active.is_some() =>
                    ("Switch & ride", "Ride alone. A passenger brings back the stock bike. Get off. {select} restores the old bike and mounts this one. {studio} opens tuning."),
                (Mode::Manual, _) =>
                    ("Spawn & ride", "Ride alone. A passenger brings back the stock bike. Stand on a clear, level road. {select} spawns and mounts it. {studio} opens tuning."),
                (Mode::Aligned, _) =>
                    ("Fixed fit", "Choose Spawn parked, wait for the fitted model, then close the menu and get on normally."),
                (Mode::Parked, _) =>
                    ("Preview only", "Parked preview only. Mounting shows the original motorcycle. Install a rideable pack to use this model on the road."),
            };
            Item { name: bike.menu_title(), value: value.into(), help, action: Action::Electric(bike, mode) }
        }).collect()
    }
}

// Slot numbers identify the actual asset. A missing Volta moves Ember up
// one visible row, but never changes its ID in a spawn, preset or mount.
fn return_to_list(s: &mut State, bike: Bike, shown: &[Bike]) {
    if let View::Electric(_, BikeSource::Spawn { category, row }) = s.menu.spawn.garage.view {
        // The fitting page borrows Garage's controls. Return to the original
        // Spawn selection even if the player visited other tabs in between.
        home(s);
        s.menu.page = SPAWN;
        s.menu.spawn.root = category;
        jump(s, Shelf::Electric, row);
        return;
    }
    let at = shown.iter().position(|&item| item == bike).map_or(0, |i| MOVIE_BIKES.len() + i);
    enter(s, View::MovieBikes, at);
}

pub(super) fn count() -> usize { available().len() }

pub(super) fn choice(at: usize) -> Option<Bike> {
    available().get(at.checked_sub(MOVIE_BIKES.len())?).copied()
}

pub(super) fn donor(bike: Bike) -> Option<Build> {
    // Don't sell the donor's performance card as an installed replacement.
    if emoto::enabled() && emoto::mode(bike).is_err() { return None; }
    Build::checked(bike.model(), 0)
}

fn mode_text(mode: Result<Mode, &'static str>) -> &'static str {
    match mode {
        Ok(Mode::Manual) => "Fit in game",
        Ok(Mode::Aligned) => "Fitted model",
        Ok(Mode::Parked) => "Parked only",
        Err(why) => why,
    }
}

pub(super) fn list(rows: &mut Vec<RowSpec>) {
    for &bike in available() {
        let mode = emoto::mode(bike);
        rows.push((bike.menu_title().into(), mode_text(mode).into(),
            if mode.is_ok() { "lab" } else { "help" }));
    }
}

pub(super) fn description(at: usize) -> String {
    let Some(bike) = choice(at) else { return String::new() };
    pack_description(bike, emoto::mode(bike))
}

fn pack_description(bike: Bike, mode: Result<Mode, &'static str>) -> String {
    match mode {
        Err(why) => format!("{why}. {{select}} shows the files for this copy. {}", setup_help(why)),
        Ok(Mode::Parked) => parked_help(bike).into(),
        Ok(Mode::Aligned) => format!("The {} has a fixed fit. Get on normally to ride. Handling and sound stay stock.", bike.label()),
        Ok(Mode::Manual) => format!("Fit the {} to your rider. Choose rims, paint and motor sound. Handling and suspension stay stock.", bike.label()),
    }
}

fn parked_help(bike: Bike) -> &'static str {
    match bike {
        Bike::Ember => "Parked preview only. For a rideable Ember MX, use a manual-fit pack and restart the game.",
        Bike::Volta => "Parked preview only. To ride Volta 72, rebuild the pack with --manual-fit and restart the game.",
        _ => "Parked preview only. Mounting shows the original bike. Use a manual-fit or aligned pack to ride the custom model.",
    }
}

fn setup_help(why: &str) -> &'static str {
    match why {
        "Model not installed" =>
            "Put both private files in the e-moto folder beside this copy of vodka.exe. Restart the game.",
        "Model too large" =>
            "Use a smaller VVBK bike pack and its matching checksum. A ZIP or GLB cannot be used directly.",
        "Missing checksum" | "Invalid checksum file" =>
            "Restore the matching .sha256 file from the same private pack. Keep its full filename.",
        "Checksum mismatch" =>
            "The two files don't match. Replace both from the same trusted pack before restarting.",
        "Checksum unavailable" =>
            "This copy couldn't calculate SHA-256. Restart the game. If it persists, check the runner.",
        "Cannot read model" | "Cannot read checksum" =>
            "Check that both files can be opened and neither is a folder. Close the game before replacing them.",
        _ => "Use a compatible private pack for this exact bike. Restart the game after replacing both files.",
    }
}

// Keep all eight rows of the narrow dock. Never advertise fitting controls
// or an available spawn when the runner rejected this pack at startup.
fn setup_rows(bike: Bike, why: &'static str, other: Option<Bike>) -> [RowSpec; WINDOW] {
    let file = bike.pack_name();
    [
        (if matches!(bike, Bike::Volta | Bike::Ember | Bike::Arctic) { "Optional model" } else { "Private model" }.into(), why.into(), "help"),
        ("Folder".into(), "e-moto".into(), "help"),
        ("Beside".into(), "vodka.exe".into(), "help"),
        ("Model file".into(), file.into(), "help"),
        ("Checksum".into(), format!("{file}.sha256"), "help"),
        ("After setup".into(), "Restart game".into(), "help"),
        ("Movie bikes".into(), "Back to list".into(), "help"),
        if let Some(active) = other {
            ("Restore original".into(), active.label().into(), "restore")
        } else {
            ("Selected bike".into(), bike.label().into(), "help")
        },
    ]
}

fn setup_action(s: &mut State, a: u32, bike: Bike, shown: &[Bike]) {
    if a & BACK == 0 && a & CONFIRM != 0 && s.menu.cursor[GARAGE] == WINDOW - 1 && other_active(bike).is_some() {
        s.menu.note = visor::submit(54, 0, 0, "Restore original bike").err().map(String::from);
    } else if a & (BACK | CONFIRM) != 0 {
        return_to_list(s, bike, shown);
    } else if a & (LEFT | RIGHT) == 0 {
        navigate(s, a, WINDOW);
    }
}

fn fit_control(row: usize) -> Option<Adjustment> {
    match row {
        1 => Some(Adjustment::Scale),
        2 => Some(Adjustment::Forward),
        3 => Some(Adjustment::Height),
        FRONT_RIM => Some(Adjustment::FrontRim),
        7 => Some(Adjustment::RearRim),
        8 => Some(Adjustment::Ground),
        GRIP_HEIGHT => Some(Adjustment::GripHeight),
        GRIP_REACH => Some(Adjustment::GripReach),
        MOTOR_SOUND => Some(Adjustment::MotorSound),
        LIVERY => Some(Adjustment::Livery),
        _ => None,
    }
}

fn ready(s: Status) -> bool {
    s.stationary && s.drawing && !s.stock
}

// A missing pose can mean a blocked seat or a lost camera view. Keep
// the retry visible without claiming we know which one suspended the fit.
const WAIT_TO_MOUNT: &str = "Stand on foot by the parked bike. Keep it in view with the seat empty.";
fn offer_ride(mode: Result<Mode, &'static str>, live: Option<Status>) -> bool {
    mode == Ok(Mode::Manual) && live.is_some_and(|v| !v.stock && (!v.trial || v.stationary || !v.observed))
}

// The spawn ticket is also the renderer's generation. The seat request
// gets its own ticket only after both independent checks have passed.
const PARK_LIMIT: Duration = Duration::from_secs(20);
const FIT_LIMIT: Duration = Duration::from_secs(6);

fn selected_ride(s: &State, bike: Bike) -> bool {
    s.menu.open && s.menu.page == SPAWN && s.menu.spawn.shelf == Shelf::Electric &&
        s.menu.spawn.garage.electric.get(s.menu.cursor[SPAWN]) == Some(&(bike, Mode::Manual))
}

fn set_ride_step(s: &mut State, step: Result<Edit, &'static str>) {
    s.menu.repeat = None;
    s.menu.spawn.garage.edit = step.ok();
    s.menu.note = step.err().map(String::from);
}

pub(super) fn start_ride(s: &mut State, bike: Bike, mode: Mode) {
    if mode != Mode::Manual {
        // Fixed and parked-only packs have no verified driver-seat path.
        return super::spawn_electric(s, bike);
    }
    if !selected_ride(s, bike) || s.menu.spawn.garage.editing() { return; }
    let step = begin_ride(bike, emoto::bound_bike(), Instant::now(),
        visor::request_bike, emoto::mount_generation, visor::request_mount);
    set_ride_step(s, step);
}

fn begin_ride(
    bike: Bike, existing: Option<(Bike, u32)>, now: Instant,
    spawn: impl FnOnce(Bike) -> Result<u32, &'static str>,
    generation: impl FnOnce(Bike) -> Option<u32>,
    seat: impl FnOnce(Bike, u32) -> Result<u32, &'static str>,
) -> Result<Edit, &'static str> {
    if let Some((previous, id)) = existing {
        // Never adopt a newer spawn of the same model, even on a remount.
        if previous != bike { return Err("Another bike is active. Choose your bike again."); }
        if generation(bike) != Some(id) { return Err(WAIT_TO_MOUNT); }
        seat(bike, id).map(|ticket| Edit::QuickSeat(ticket, bike, id))
    } else {
        spawn(bike).map(|id| Edit::QuickRide(id, now, bike))
    }
}

pub(super) fn poll_ride(s: &mut State) -> bool {
    if matches!(s.menu.spawn.garage.edit, Some(Edit::SwitchRide { .. })) {
        return advance_switch(s, Instant::now(), visor::bike_result, emoto::bound_bike, visor::request_bike);
    }
    advance_ride(s, Instant::now(), visor::bike_result, emoto::mount_generation, visor::request_mount)
}

fn advance_switch(
    s: &mut State, now: Instant,
    released: impl FnOnce(u32) -> Option<Result<(), &'static str>>,
    bound: impl FnOnce() -> Option<(Bike, u32)>,
    spawn: impl FnOnce(Bike) -> Result<u32, &'static str>,
) -> bool {
    let Some(Edit::SwitchRide { ticket, since, bike, previous }) = s.menu.spawn.garage.edit else {
        return false;
    };
    if !selected_ride(s, bike) || now.saturating_duration_since(since) >= Duration::from_secs(3) {
        s.menu.spawn.garage.cancel();
        s.menu.note = Some("Bike switch cancelled. Choose your bike again.".into());
        return true;
    }
    // The renderer can unbind a frame before the release reply. Require
    // both signals and never remount a different bike that just appeared.
    let reply = released(ticket);
    let current = bound();
    let step = match reply {
        None if current.is_none() || current == Some(previous) => return false,
        Some(Ok(())) if current.is_none() => spawn(bike).map(|id| Edit::QuickRide(id, now, bike)),
        Some(Err(why)) => Err(why),
        _ => {
            s.menu.spawn.garage.cancel();
            Err("Bike changed. Select your ride again.")
        }
    };
    set_ride_step(s, step);
    true
}

fn advance_ride(
    s: &mut State, now: Instant,
    parked: impl FnOnce(u32) -> Option<Result<(), &'static str>>,
    generation: impl FnOnce(Bike) -> Option<u32>,
    seat: impl FnOnce(Bike, u32) -> Result<u32, &'static str>,
) -> bool {
    let (id, since, bike, fitting) = match s.menu.spawn.garage.edit {
        Some(Edit::QuickRide(id, since, bike)) => (id, since, bike, false),
        Some(Edit::QuickFit(id, since, bike)) => (id, since, bike, true),
        _ => return false,
    };
    if !selected_ride(s, bike) {
        s.menu.spawn.garage.cancel();
        return false;
    }
    let limit = if fitting { FIT_LIMIT } else { PARK_LIMIT };
    if now.saturating_duration_since(since) >= limit {
        s.menu.spawn.garage.cancel();
        s.menu.note = Some(if fitting {
            "No clear bike view. Face the parked bike and select it again."
        } else {
            "No parking confirmation. Check for the bike before retrying."
        }.into());
        return true;
    }
    let step = if !fitting {
        let Some(result) = parked(id) else { return false };
        result.map(|()| Edit::QuickFit(id, now, bike))
    } else {
        let Some(actual) = generation(bike) else { return false };
        if actual != id {
            Err("The bike changed. Select it again to ride.")
        } else {
            seat(bike, id).map(|ticket| Edit::QuickSeat(ticket, bike, id))
        }
    };
    set_ride_step(s, step);
    true
}

// The native seat reply can precede the mounted GPU draw by several
// presents. Keep the shelf up until this spawn is visible, with a hard
// limit so a blocked camera or renderer never strands the player in F10.
pub(super) fn reveal_mount(
    s: &mut State, now: Instant, mounted: impl FnOnce(Bike, u32, Instant) -> bool,
) -> bool {
    let Some(Edit::Seated { bike, generation, since, drawn }) = s.menu.spawn.garage.edit else {
        return false;
    };
    if !selected_ride(s, bike) {
        s.menu.spawn.garage.edit = None;
        return false;
    }
    if now.saturating_duration_since(since) < bike.seat_check_window() {
        let first = mounted(bike, generation, now).then(|| drawn.unwrap_or(now));
        if !first.is_some_and(|at| now.saturating_duration_since(at) >= Duration::from_millis(60)) {
            s.menu.spawn.garage.edit = Some(Edit::Seated { bike, generation, since, drawn: first });
            return false;
        }
    }
    close_with(s, CONFIRM);
    true
}

pub(super) fn finish_mount(s: &mut State, ticket: u32, result: Result<(), &'static str>) -> bool {
    if let Some(Edit::QuickSeat(id, bike, generation)) = s.menu.spawn.garage.edit {
        if id != ticket { return false; }
        if !selected_ride(s, bike) {
            s.menu.spawn.garage.edit = None;
            return false;
        }
        set_ride_step(s, result.map(|()| Edit::Seated {
            bike, generation, since: Instant::now(), drawn: None,
        }));
        return true;
    }
    if !matches!(s.menu.spawn.garage.edit, Some(Edit::Boarding(id)) if id == ticket) {
        return false;
    }
    s.menu.spawn.garage.edit = None;
    if !s.menu.open || s.menu.page != GARAGE { return false; }
    match result {
        Ok(()) => close_with(s, CONFIRM),
        Err(why) => s.menu.note = Some(why.into()),
    }
    true
}

fn other_active(bike: Bike) -> Option<Bike> {
    Bike::ALL.into_iter().find(|&other| other != bike && emoto::status(other).is_some())
}

pub(super) fn fit_action_label(g: &Garage, bike: Bike) -> Option<&'static str> {
    if g.edit.is_some() { return None; }
    let current = emoto::profile::capture(bike).ok()?;
    Some(if g.fit_undo.is_some_and(|(after, _)| after == current) {
        "Undo fit"
    } else {
        "Apply my fit"
    })
}

fn fit_action(s: &mut State, bike: Bike, key: u32) -> Result<&'static str, &'static str> {
    let before = emoto::profile::capture(bike)?;
    let g = &mut s.menu.spawn.garage;
    if key == PIN {
        preset::save_fit(&s.path, before.fit)?;
        g.fit_undo = None;
        return Ok("Fit saved for this bike. Sound stays separate.");
    }
    // Undo is available only on this spawn while the recalled fit is
    // untouched. Revalidate again after any disk access before applying.
    if let Some((after, prior)) = g.fit_undo && after == before {
        emoto::profile::apply(before, prior)?;
        g.fit_undo = None;
        return Ok("Previous fit restored. Your saved fit is unchanged.");
    }
    let target = preset::load_fit(&s.path, bike)?;
    let after = emoto::profile::apply(before, target)?;
    g.fit_undo = Some((after, before.fit));
    Ok("Fit applied. Check your seat and wheels before riding.")
}

pub(super) fn act(s: &mut State, a: u32, bike: Bike) {
    match emoto::mode(bike) {
        Ok(mode) => fitting_action(s, a, bike, mode, available()),
        Err(_) => setup_action(s, a, bike, available()),
    }
}

fn confirm_mount(
    s: &mut State,
    refreshing: impl FnOnce(u32) -> bool,
    request_seat: impl FnOnce(u32) -> Result<u32, &'static str>,
    approve_fit: impl FnOnce(u32) -> bool,
) {
    let (generation, instant) = match s.menu.spawn.garage.edit {
        Some(Edit::MountBike(id)) => (id, true),
        Some(Edit::MountOnFoot(id) | Edit::RideTrial(id)) => (id, false),
        _ => return,
    };
    if refreshing(generation) {
        // Keep the prompt for this exact parked view. Discard the press:
        // a later GPU result can never seat the player by itself.
        s.menu.note = Some("View was refreshing. Keep the bike in sight and confirm again.".into());
        return;
    }
    s.menu.spawn.garage.cancel();
    if !instant {
        // Only approve this parked fit. The game's normal entry action
        // chooses the seat later. Never queue a mount or toggle off a trial.
        if approve_fit(generation) {
            close_with(s, CONFIRM);
        } else {
            s.menu.note = Some("Bike or view changed. Face the parked bike and try again.".into());
        }
        return;
    }
    match request_seat(generation) {
        Ok(ticket) => s.menu.spawn.garage.edit = Some(Edit::Boarding(ticket)),
        Err(why) => s.menu.note = Some(why.into()),
    }
}

fn fitting_action(s: &mut State, a: u32, bike: Bike, mode: Mode, shown: &[Bike]) {
    let row = s.menu.cursor[GARAGE];
    let yes = a & CONFIRM != 0;
    if matches!(s.menu.spawn.garage.edit, Some(Edit::Boarding(_))) { return; }
    if let Some(edit @ (Edit::MountBike(_) | Edit::MountOnFoot(_) | Edit::RideTrial(_))) = s.menu.spawn.garage.edit {
        // A mixed direction + confirm is ignored, including any repeat
        // scheduled for the directional part of that same press.
        s.menu.repeat = None;
        if a & BACK != 0 {
            s.menu.spawn.garage.cancel();
        } else if matches!(a, LEFT | RIGHT) {
            s.menu.spawn.garage.edit = Some(match edit {
                Edit::MountBike(id) => Edit::MountOnFoot(id),
                Edit::MountOnFoot(id) => Edit::MountBike(id),
                _ => edit,
            });
        } else if a == CONFIRM {
            confirm_mount(s, |id| emoto::refreshing_parked_view(bike, id),
                |id| visor::request_mount(bike, id), |id| emoto::approve_mount(bike, id));
        }
        return;
    }
    if a & BACK != 0 {
        return return_to_list(s, bike, shown);
    }
    if matches!(a, PIN | STUDIO_KEY) {
        let note = fit_action(s, bike, a).unwrap_or_else(|why| why);
        s.menu.note = Some(note.into());
        return;
    }
    if a & (LEFT | RIGHT) != 0 {
        if let Some(control) = fit_control(row) {
            let step = if a & LEFT != 0 { -1 } else { 1 };
            s.menu.note = emoto::edit(bike, control, step).err().map(String::from);
        }
        return;
    }
    if navigate(s, a, ROWS) {
        s.menu.top[GARAGE] = first_visible(s.menu.cursor[GARAGE]);
        return;
    }
    if !yes { return; }
    let live = emoto::status(bike);
    let result = match row {
        0 if offer_ride(Ok(mode), live) => {
            if let Some(generation) = emoto::mount_generation(bike) {
                s.menu.repeat = None;
                s.menu.spawn.garage.edit = Some(Edit::MountBike(generation));
                return;
            }
            Err(WAIT_TO_MOUNT)
        }
        0 if live.is_some() => {
            // Re-open the world view without duplicating the current vehicle.
            return close_with(s, CONFIRM);
        }
        0 if other_active(bike).is_some() => Err("Choose Restore original first to switch bikes."),
        0 => visor::submit(53, bike.model(), bike as u32, bike.label()),
        GRIP_HEIGHT | GRIP_REACH if mode != Mode::Manual || live.is_some_and(|s| s.front_in == 0) =>
            Err("Grip adjustments need a measured, adjustable bike."),
        GRIP_HEIGHT | GRIP_REACH if live.is_some_and(|s| s.trial) =>
            Err("Park and choose Ride trial → End trial to adjust the grips."),
        1..=3 | FRONT_RIM..=GRIP_REACH => Err("Use Left and Right while the bike is parked."),
        4 => emoto::edit(bike, Adjustment::Compare, 0),
        TRIAL if mode == Mode::Parked => Err("This study is parked only."),
        TRIAL if live.is_some_and(|v| v.trial) && mode == Mode::Manual => {
            emoto::edit(bike, Adjustment::Trial, 0)
        }
        TRIAL if live.is_some_and(ready) => {
            if mode == Mode::Aligned { return close_with(s, CONFIRM); }
            if let Some(generation) = emoto::mount_generation(bike) {
                s.menu.spawn.garage.edit = Some(Edit::RideTrial(generation));
                return;
            }
            Err(WAIT_TO_MOUNT)
        }
        TRIAL => Err("Stay on foot. Face the parked bike and wait for the custom model."),
        MOTOR_SOUND => emoto::edit(bike, Adjustment::MotorSound, 1),
        LIVERY => emoto::edit(bike, Adjustment::Livery, 1),
        RESET_FIT => emoto::edit(bike, Adjustment::Reset, 0),
        RESTORE if live.is_some() || other_active(bike).is_some() =>
            visor::submit(54, 0, 0, "Restore original bike"),
        _ => Err("Spawn this bike first."),
    };
    s.menu.note = result.err().map(String::from);
}

fn motor_help(mix: Option<MotorMix>, solo_available: bool) -> &'static str {
    match mix {
        None => "Spawn the bike first. Then choose a sound here before you ride or change it on the move.",
        Some(_) if !solo_available =>
            "Street filtering and Whine only are unavailable. Soft and Strong add electric sound over the gas engine.",
        Some(MotorMix::Off) =>
            "Stock sound. Press Left for Whine only. It mutes all other game audio while you ride.",
        Some(MotorMix::Soft) =>
            "A gentle electric tone over the gas engine. Press Right for Strong or Left for stock sound.",
        Some(MotorMix::Strong) =>
            "Race whine over stock sound. Right for Electric + street. Whine only mutes all other game audio.",
        Some(MotorMix::Street) =>
            "Filter the bike motor and keep street audio. If the signal is unclear, stock sound returns. Left for Strong.",
        Some(MotorMix::Solo) =>
            "Just the electric motor. Gas, tires, traffic and dialogue go quiet. Press Left to hear the world again.",
    }
}

// After F10 closes, the default enter-vehicle key uses the same physical
// button as Pin in the menu (F / Y / Triangle). The player can rebind it.
fn boarding_help(on_foot: bool, solo: bool) -> &'static str {
    match (on_foot, solo) {
        (true, true) => "Whine only mutes all other game audio. {select} closes F10. Walk to the bike and press {pin} (default). {back} cancels.",
        (true, false) => "{select} closes F10 and leaves you on foot. Walk up to the bike, then press {pin} (default) to get on. {back} cancels.",
        (false, true) => "Whine only mutes all other game audio. Stand within 6 m. {select} mounts this bike now. {back} cancels.",
        (false, false) => "Stand within 6 m. {select} seats you on this bike now. {back} cancels.",
    }
}

fn instructions(
    row: usize, confirm: bool, mode: Result<Mode,&'static str>, mix: Option<MotorMix>, solo_available: bool,
) -> &'static str {
    if confirm {
        if solo_available && mix == Some(MotorMix::Solo) {
            return "Whine only mutes all other game audio while riding. {select} starts the trial. {back} lets you change Motor sound.";
        }
        return "Check the fit. {select} approves it and closes F10. Walk up and press {pin} (default) to ride alone. {back} keeps fitting.";
    }
    match row {
        0 if mode == Ok(Mode::Parked) => "Spawn on level ground and inspect the parked model. Mounting shows the original bike.",
        0 if mode == Ok(Mode::Aligned) => "Spawn on level ground. Wait for the fitted model, close the menu and get on normally.",
        0 => "Stand outside on level ground. Spawn once, wait for the model and choose Ride this bike to mount.",
        1..=3 | FRONT_RIM..=RESET_FIT if mode != Ok(Mode::Manual) => "This package has a fixed setup. Use a manual-fit package for live adjustments.",
        1 => "Match the distance between the two hubs. Left and Right resize the model by 1%. Set the rims separately below.",
        2 => "Left slides the whole bike back 1 cm. Right moves it forward. If the seat fits, use Grip reach for your hands.",
        3 => "Left lowers the frame 1 cm. Right raises it. Use Grip height for your hands and Ground for tire contact.",
        4 => "Switch between the original motorcycle and the new model. Compare both wheels, seat, handlebars and foot pegs.",
        TRIAL if mode == Ok(Mode::Parked) => "This study stays parked. Mounting always shows the original motorcycle.",
        TRIAL if mode == Ok(Mode::Aligned) => "Mount the bike, then try Vehicle > Bike CVT for a steadier pull. Handling, collision and sound still come from the original.",
        TRIAL => "Approve the fit only. Mount manually or choose Ride this bike. To adjust the fit, get off and choose End trial.",
        FRONT_RIM => "Choose a 19-inch or 21-inch front rim. Either fits all rear sizes. Handling stays the same.",
        7 => "Choose a 16-inch or 17-inch rear rim. Both fit either front. Handling stays the same.",
        8 => "Check both tires from the side. Left lowers them if they float. Right lifts them if they sink. Range ±8 cm.",
        GRIP_HEIGHT => "Left lowers the grips. Right raises them. Adjust in 2 mm steps up to ±20 mm. Mount and steer both ways to check your hands.",
        GRIP_REACH => "Left brings the grips closer. Right moves them forward. Adjust in 2 mm steps up to ±20 mm. The seat stays put.",
        MOTOR_SOUND => motor_help(mix, solo_available),
        LIVERY => "{select} switches between the original paint and Vice Visor’s 80s Signature colors.",
        RESET_FIT => "Reset fit, rims, paint and sound. Saved fits stay safe. Park for {pin} Save my fit or {studio} Apply / undo.",
        _ => "Restore the original model and clear the temporary fit. The motorcycle stays in the world.",
    }
}

fn rim(inches: u8) -> String {
    if inches == 0 { "Original".into() } else { format!("{inches} in") }
}

fn trim_mm(mm: i32) -> String {
    if mm == 0 { "0 mm".into() } else { format!("{mm:+} mm") }
}

fn rows(mode: Result<Mode,&'static str>, live: Option<Status>, confirm: bool) -> [RowSpec; ROWS] {
    let manual = mode == Ok(Mode::Manual);
    let trial = live.is_some_and(|v| v.trial);
    let value = |label: &str, data: fn(Status)->String| -> RowSpec {
        let line = if !manual { "Fixed".into() } else {
            live.map(data).unwrap_or_else(|| "Park first".into())
        };
        (label.into(),line,if manual && live.is_some_and(|v| v.stationary && !trial) { "adjust" } else { "fixed" })
    };
    let grip = |label: &str, data: fn(Status) -> String| -> RowSpec {
        if live.is_some_and(|s| s.front_in == 0) { (label.into(), "Fixed".into(), "fixed") }
        else { value(label, data) }
    };
    let mut motor = value("Motor sound", |s| s.motor_sound.label().into());
    if manual && trial { motor.2 = "adjust"; }
    [
        if offer_ride(mode, live) {
            let can_check = live.is_some_and(ready);
            let hint = if can_check { "Check seat" } else { "Waiting for bike" };
            ("Ride this bike".into(), hint.into(), if can_check { "ride" } else { "wait" })
        } else {
            (if live.is_some() { "View bike" } else { "Spawn parked" }.into(), mode_text(mode).into(), "spawn")
        },
        value("Wheelbase", |s| format!("{} mm / {}%", s.wheelbase_mm, s.percent)),
        value("Forward", |s| format!("{:+} cm", s.forward_cm)),
        value("Height", |s| format!("{:+} cm", s.height_cm)),
        ("Compare".into(), if live.is_some_and(|s| s.stock) { "Original" } else { "Custom" }.into(), "switch"),
        ("Ride trial".into(), match mode {
            Ok(Mode::Manual) if confirm => "Confirm fit",
            Ok(Mode::Manual) if trial => "End trial",
            Ok(Mode::Manual) => "Check fit",
            Ok(Mode::Aligned) => "Ride",
            _ => "Unavailable",
        }.into(), if mode == Ok(Mode::Parked) { "fixed" } else if confirm { "confirm" } else { "ride" }),
        value("Front rim", |s| rim(s.front_in)),
        value("Rear rim", |s| rim(s.rear_in)),
        value("Ground", |s| format!("{:+} cm", s.ground_cm)),
        grip("Grip height", |s| trim_mm(s.grip_mm)),
        grip("Grip reach", |s| trim_mm(s.reach_mm)),
        motor,
        value("Livery", |s| if s.style == 1 { "Signature" } else { "Original" }.into()),
        if manual { ("Reset fit".into(), "Defaults".into(), "reset") }
        else { ("Reset fit".into(), "Fixed".into(), "fixed") },
        ("Restore original".into(), "Release bike".into(), "restore"),
    ]
}

fn model_rows(bike: Bike, mode: Result<Mode, &'static str>, live: Option<Status>, confirm: bool) -> [RowSpec; ROWS] {
    let mut items = rows(mode, live, confirm);
    if live.is_some_and(|v| !v.stock) {
        items[4].1 = bike.label().into();
    }
    if bike == Bike::Ember && mode == Ok(Mode::Manual) {
        items[1].0 = "Length".into();
        if let Some(v) = live {
            items[LIVERY].1 = if v.style == 1 { "Ice Flash" } else { "Scarlet" }.into();
        }
    }
    items
}

fn fitting_status(
    bike: Bike, mode: Result<Mode, &'static str>, live: Option<Status>, other: Option<Bike>,
    solo_available: bool, focused: bool,
) -> String {
    match live {
        None => other.map_or_else(visor::status, |active| {
            format!("{} active. Restore original before switching.", active.label())
        }),
        Some(v) if v.stock => {
            let original = donor(bike).map_or("Stock bike", |build| build.model.name);
            format!("{original} visible   /   Original model")
        }
        Some(v) if !v.observed && !focused => "Return to the game window to resume the model".into(),
        Some(v) if !v.observed && !v.trial && mode == Ok(Mode::Manual) =>
            "Waiting for a clear view and an empty bike".into(),
        Some(v) if !v.observed => "Waiting for the bike in your camera view".into(),
        Some(v) if !v.trial && !v.stationary => "Park and get off to continue fitting".into(),
        Some(v) if v.occluded => "Model out of view   /   Try a clear side angle".into(),
        Some(v) if !v.drawing => v.waiting.into(),
        Some(v) if v.trial && v.motor_sound == MotorMix::Street => {
            let state = match emoto::street_filter() {
                emoto::StreetFilter::Listening => "Stock audio until motor detected",
                emoto::StreetFilter::Starter => "Starter reduced",
                emoto::StreetFilter::Running => "Bike filter active",
            };
            format!("{}   /   {state}", bike.label())
        }
        Some(v) if v.trial && solo_available && v.motor_sound == MotorMix::Solo => {
            if emoto::solo_active() {
                format!("{}   /   Whine only   /   Other game audio muted", bike.label())
            } else {
                format!("{}   /   Whine only selected   /   Game audio still on", bike.label())
            }
        }
        Some(v) if v.trial && v.stationary => format!("{}   /   Ready to ride", bike.label()),
        Some(v) if v.trial => format!("{}   /   Ride active   /   Vehicle > Bike CVT", bike.label()),
        Some(_) if mode == Ok(Mode::Manual) => "Ride this bike to mount   /   Ride trial for fit only".into(),
        _ => "Model drawn   /   Check the fit from both sides".into(),
    }
}

pub(super) fn show(s: &State, bike: Bike) {
    let mode = emoto::mode(bike);
    if let Err(why) = mode {
        let other = other_active(bike);
        let restore = other.is_some() && s.menu.cursor[GARAGE] == WINDOW - 1;
        let items = setup_rows(bike, why, other);
        return extra_panel(s, bike.label(), WINDOW, items.into_iter(), setup_help(why),
            if restore { "Select to restore the other bike." } else { "Select or go back to return to Movie bikes." });
    }
    let live = emoto::status(bike);
    let solo_available = mode == Ok(Mode::Manual) && emoto::solo_available();
    let edit = s.menu.spawn.garage.edit;
    let confirm = matches!(edit, Some(Edit::RideTrial(_)));
    let mut items = model_rows(bike, mode, live, confirm);
    let other = other_active(bike);
    let on_foot = matches!(edit, Some(Edit::MountOnFoot(_)));
    let mounting = on_foot || matches!(edit, Some(Edit::MountBike(_)));
    let boarding = matches!(edit, Some(Edit::Boarding(_)));
    if mounting || boarding {
        let value = if boarding { "Checking seat" } else if on_foot { "< Mount on foot >" } else { "< Instant mount >" };
        items[0] = ("Ride this bike".into(), value.into(), "confirm");
    } else if let Some(active) = other {
        items[0].1 = "Other bike active".into();
        items[RESTORE].1 = active.label().into();
    }
    let status = if mounting {
        "Left / Right to choose how to get on".into()
    } else {
        let focused = live.is_none_or(|v| v.observed || v.stock) || crate::modules::gameinput::travel_focused();
        fitting_status(bike, mode, live, other, solo_available, focused)
    };
    let row = s.menu.cursor[GARAGE];
    let help = match (row, live) {
        (0, _) if boarding => "Checking the selected bike. Stay on foot. The menu closes after the driver seat is confirmed.",
        (0, _) if mounting => boarding_help(on_foot, solo_available && live.is_some_and(|v| v.motor_sound == MotorMix::Solo)),
        (0, Some(v)) if offer_ride(mode, live) && !ready(v) =>
            "Wait for an empty seat and a clear view of the custom bike. When Check seat appears, choose how to get on.",
        (0, Some(_)) if offer_ride(mode, live) => "Check the seat and wheels. Press {select}, then use Left or Right to choose Instant mount or Mount on foot.",
        (0, None) if other.is_some() => "Go up one row to Restore original, then return here to spawn the other bike.",
        (0 | TRIAL, Some(_)) if mode == Ok(Mode::Parked) => parked_help(bike),
        (0, Some(v)) if mode == Ok(Mode::Aligned) && !v.stock =>
            "Close the menu and get on normally. The custom model uses the original bike's handling and sound.",
        (0, Some(_)) => "Close the menu and view the current bike. This won’t spawn a second one.",
        (GRIP_HEIGHT | GRIP_REACH, Some(v)) if mode == Ok(Mode::Manual) && v.front_in == 0 =>
            "This model has no grip measurements. Try one of the included bikes.",
        (1..=3 | FRONT_RIM..=GRIP_REACH | LIVERY..=RESET_FIT, Some(v)) if mode == Ok(Mode::Manual) && v.trial =>
            "Get off and choose Ride trial → End trial before changing the setup. Keep the parked bike in view.",
        (1, _) if bike == Bike::Ember && mode == Ok(Mode::Manual) =>
            "Left and Right change axle spacing. Try 86% for a compact fit or 100% for full length. Rim sizes stay separate.",
        (LIVERY, _) if bike == Bike::Ember && mode == Ok(Mode::Manual) =>
            "{select} switches between Scarlet and the deep blue Ice Flash finish. Save my fit remembers the look.",
        (7, _) if bike == Bike::Ember && mode == Ok(Mode::Manual) =>
            "Choose 16, 17 or 19 inches at the rear. Ember MX starts on a 21-inch front and 19-inch rear. Handling stays the same.",
        (7, _) if bike == Bike::Arctic && mode == Ok(Mode::Manual) =>
            "Choose a 16, 17 or 18-inch rear rim. The XE Pro R starts with a 21-inch front and an 18-inch rear. Handling stays the same.",
        _ => instructions(row, confirm, mode, live.map(|v| v.motor_sound), solo_available),
    };
    let visible = items.into_iter().skip(s.menu.top[GARAGE]).take(WINDOW);
    extra_panel(s, bike.label(), ROWS, visible, help, &status);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optional_movie_rows_are_independent_and_keep_their_wire_ids() {
        let ok = Ok(Mode::Manual);
        for why in ["Model not installed", "Checksum mismatch", "Invalid model"] {
            assert_eq!(lineup(|_| Err(why)), &Bike::ALL[..2]);
            for optional in [Bike::Volta, Bike::Ember, Bike::Arctic] {
                assert_eq!(lineup(|bike| if bike == optional { ok } else { Err(why) }),
                    [Bike::Light, Bike::Ultra, optional]);
            }
        }
        for mode in [Mode::Manual, Mode::Aligned, Mode::Parked] {
            assert_eq!(lineup(|_| Ok(mode)), Bike::ALL);
            assert_eq!(MOVIE_BIKES.len() + lineup(|_| Ok(mode)).len(), 9);
        }
        assert_eq!(Bike::ALL.map(|bike| bike as u32), [1, 2, 3, 4, 5]);
        assert_eq!(Bike::Light.menu_title(), "Surron / Light Bee X");
        assert_eq!(Bike::Ultra.menu_title(), "Surron / Ultra Bee");
        assert_eq!(Bike::Volta.menu_title(), "E-Moto / Volta 72");
        assert_eq!(Bike::Ember.menu_title(), "E-Moto / Ember MX");
        assert_eq!(Bike::Arctic.menu_title(), "Arctic Leopard / XE Pro R");
        assert!(pack_description(Bike::Ember, ok).contains("Ember MX"));
        assert!(pack_description(Bike::Ember, Ok(Mode::Parked)).contains("Parked preview only"));
        let mut live = parked();
        live.front_in = 21;
        live.rear_in = 19;
        let items = rows(ok, Some(live), false);
        assert_eq!(items[6].1, "21 in");
        assert_eq!(items[7].1, "19 in");
    }

    #[test]
    fn ember_labels_respect_the_live_fit_and_leave_other_models_alone() {
        let mode = Ok(Mode::Manual);
        let mut live = parked();
        live.wheelbase_mm = 1487;
        let full = model_rows(Bike::Ember, mode, Some(live), false);
        assert_eq!(full[1].0, "Length");
        assert_eq!(full[1].1, "1487 mm / 100%");
        assert_eq!(full[LIVERY].1, "Scarlet");
        live.style = 1;
        live.percent = 86;
        live.wheelbase_mm = 1279;
        let compact = model_rows(Bike::Ember, mode, Some(live), false);
        assert_eq!(compact[1].1, "1279 mm / 86%");
        assert_eq!(compact[LIVERY].1, "Ice Flash");
        assert_eq!(model_rows(Bike::Ember, mode, None, false)[LIVERY].1, "Park first");
        assert_eq!(model_rows(Bike::Ember, Ok(Mode::Parked), Some(live), false)[LIVERY].1, "Fixed");
        assert_eq!(model_rows(Bike::Ultra, mode, Some(live), false)[LIVERY].1, "Signature");
        assert_eq!(model_rows(Bike::Volta, mode, Some(live), false)[1].0, "Wheelbase");
    }

    #[test]
    fn spawn_electric_shelf_only_lists_validated_bikes_and_preserves_ids() {
        use crate::settings::menu::prompts::Device;
        let mut browser = Browser::default();
        let names = |b: &Browser| items(b, SPAWN).into_iter().map(|row| row.name).collect::<Vec<_>>();
        let base = names(&browser);
        assert!(!base.contains(&"E-Moto"));
        for mask in 1..(1 << Bike::ALL.len()) {
            browser.shelf = Shelf::Main;
            browser.garage.electric = Bike::ALL.into_iter()
                .filter(|bike| mask & (1 << (*bike as u32 - 1)) != 0)
                .map(|bike| (bike, Mode::Manual))
                .collect();
            let mut main = names(&browser);
            assert_eq!(main.remove(6), "E-Moto");
            assert_eq!(main, base);
            browser.shelf = Shelf::Electric;
            let models = items(&browser, SPAWN);
            assert_eq!(models.len(), browser.garage.electric.len());
            for (item, &(bike, mode)) in models.iter().zip(&browser.garage.electric) {
                assert_eq!(item.name, bike.menu_title());
                assert!(matches!(item.action, Action::Electric(id, m) if id == bike && m == mode));
                assert_eq!(item.value, "Spawn & ride");
                assert!(item.help.starts_with("Ride alone. A passenger brings back the stock bike."));
                for device in [Device::Keyboard, Device::Xbox, Device::PlayStation] {
                    assert!(wrap(&device.help(item.help), usize::from(COLUMNS - 2)).len() <= 3);
                }
                assert!(item.help.contains("{select}") && item.help.contains("{studio}"));
                assert!(item.name.ends_with(bike.label()));
                assert!(item.value.len() <= 25 && item.name.len() <= 31);
                assert!(wrap(item.help, 74).len() <= 3);
            }
        }
        browser.garage.electric = vec![(Bike::Ember, Mode::Parked), (Bike::Volta, Mode::Aligned)];
        let rows = items(&browser, SPAWN);
        assert_eq!(rows[0].value, "Preview only");
        assert_eq!(rows[1].name, "E-Moto / Volta 72");
        assert_eq!(rows[1].value, "Fixed fit");
    }

    #[test]
    fn optional_studio_shortcut_and_mount_cancel_return_to_the_same_bike() {
        let mut s = State {
            path: Default::default(), file: crate::settings::file::File::parse(""),
            opts: vec![], menu: Default::default(), manager: None, live: false, applied: false,
        };
        s.menu.open = true;
        s.menu.page = SPAWN;
        s.menu.spawn.garage.electric = Bike::ALL.map(|bike| (bike, Mode::Manual)).into();
        s.menu.spawn.placement = [2, 1, 1];
        let tap = |s: &mut State, pad, ps| {
            poll_devices(s, 0, pad, ps, true, &[], [0; BACK_PADS]);
            poll_devices(s, 0, 0, ps, false, &[], [0; BACK_PADS]);
        };
        for _ in 0..6 { tap(&mut s, DOWN, false); }
        #[cfg(debug_assertions)]
        overlay::preview_menu("spawn-emoto");
        for (row, bike) in Bike::ALL.into_iter().enumerate() {
            let ps = row % 2 == 1;
            tap(&mut s, CONFIRM, ps);
            assert!(s.menu.spawn.shelf == Shelf::Electric);
            for _ in 0..row { tap(&mut s, DOWN, ps); }
            #[cfg(debug_assertions)]
            overlay::preview_menu(&format!("spawn-emoto-{}", bike as u32));
            tap(&mut s, STUDIO_KEY, ps);
            assert_eq!((s.menu.page, s.menu.cursor[GARAGE]), (GARAGE, 0));
            assert!(matches!(s.menu.spawn.garage.view, View::Electric(id, BikeSource::Spawn { .. }) if id == bike));
            let mut spans = Vec::new();
            decorate(&s, &mut spans);
            assert_eq!(spans.iter().find(|s| s.column == 84).unwrap().text, bike.label());
            s.menu.spawn.garage.edit = Some(Edit::MountBike(7));
            fitting_action(&mut s, BACK, bike, Mode::Manual, &Bike::ALL);
            assert!(s.menu.spawn.garage.edit.is_none() && s.menu.page == GARAGE);
            fitting_action(&mut s, BACK, bike, Mode::Manual, &Bike::ALL);
            assert!(s.menu.open && s.menu.spawn.shelf == Shelf::Electric);
            assert_eq!((s.menu.page, s.menu.cursor[SPAWN]), (SPAWN, row));
            tap(&mut s, PAD_BACK, ps);
            assert!(s.menu.spawn.shelf == Shelf::Main);
            assert_eq!(s.menu.cursor[SPAWN], 6);
            assert_eq!(s.menu.spawn.placement, [2, 1, 1]);
        }
    }

    #[test]
    fn back_from_fitting_tracks_available_rows_not_slot_ids() {
        let mut s = State {
            path: Default::default(), file: crate::settings::file::File::parse(""),
            opts: vec![], menu: Default::default(), manager: None, live: false, applied: false,
        };
        let yes = Ok(Mode::Manual);
        let no = Err("Checksum mismatch");
        for (volta, ember, bike, expected) in [
            (yes, no, Bike::Volta, 6), (no, yes, Bike::Ember, 6),
            (yes, yes, Bike::Volta, 6), (yes, yes, Bike::Ember, 7),
            (no, no, Bike::Ultra, 5),
            (no, no, Bike::Arctic, 6), (yes, yes, Bike::Arctic, 8),
        ] {
            let shown = lineup(|bike| match bike { Bike::Volta => volta, Bike::Ember => ember, _ => yes });
            enter(&mut s, View::Electric(bike, BikeSource::Movies), 0);
            fitting_action(&mut s, BACK, bike, Mode::Manual, &shown);
            assert!(matches!(s.menu.spawn.garage.view, View::MovieBikes));
            assert_eq!(s.menu.cursor[GARAGE], expected);
            assert_eq!(shown[expected - MOVIE_BIKES.len()], bike);
        }
    }

    fn ride_shelf(bike: Bike) -> State {
        let mut s = State {
            path: Default::default(), file: crate::settings::file::File::parse(""),
            opts: vec![], menu: Default::default(), manager: None, live: false, applied: false,
        };
        s.menu.open = true;
        s.menu.page = SPAWN;
        s.menu.spawn.shelf = Shelf::Electric;
        // The selected row is deliberately independent of the bike ID.
        s.menu.spawn.garage.electric = vec![(bike, Mode::Manual)];
        s.menu.cursor[SPAWN] = 0;
        s
    }

    fn no_park_reply(_: u32) -> Option<Result<(), &'static str>> { panic!("unexpected spawn poll") }
    fn no_view(_: Bike) -> Option<u32> { panic!("unexpected fit check") }
    fn no_mount(_: Bike, _: u32) -> Result<u32, &'static str> { panic!("unexpected mount request") }
    fn no_spawn(_: Bike) -> Result<u32, &'static str> { panic!("unexpected spawn") }

    fn switching(since: Instant) -> State {
        let mut s = ride_shelf(Bike::Ultra);
        s.menu.spawn.garage.edit = Some(Edit::SwitchRide {
            ticket: 91, since, bike: Bike::Ultra, previous: (Bike::Light, 77),
        });
        s
    }

    #[test]
    fn switch_waits_for_the_exact_release_and_requests_the_new_bike_once() {
        let now = Instant::now();
        let mut s = switching(now);
        for old in [Some((Bike::Light, 77)), None] {
            assert!(!advance_switch(&mut s, now, |ticket| {
                assert_eq!(ticket, 91);
                None
            }, || old, no_spawn));
        }
        assert!(advance_switch(&mut s, now + Duration::from_millis(54), |ticket| {
            assert_eq!(ticket, 91);
            Some(Ok(()))
        }, || None, |bike| {
            assert_eq!(bike, Bike::Ultra);
            Ok(92)
        }));
        assert!(matches!(s.menu.spawn.garage.edit, Some(Edit::QuickRide(92, _, Bike::Ultra))));
        assert!(!advance_switch(&mut s, now, no_park_reply, || None, no_spawn));
    }

    #[test]
    fn interrupted_or_failed_switch_never_adopts_a_new_binding_or_retries() {
        let now = Instant::now();
        for fault in 0..9 {
            let mut s = switching(now);
            let mut at = now;
            match fault {
                0 => s.menu.spawn.garage.cancel(),
                1 => s.menu.open = false,
                2 => s.menu.cursor[SPAWN] = 1,
                3 => at += Duration::from_secs(3),
                _ => {}
            }
            let bound = match fault {
                4 => Some((Bike::Light, 78)),
                5 => Some((Bike::Ultra, 92)),
                6 => Some((Bike::Light, 77)),
                _ => None,
            };
            advance_switch(&mut s, at, |_| match fault {
                0..=3 => panic!("cancelled ticket polled"),
                4 => None,
                7 => Some(Err("release declined")),
                _ => Some(Ok(())),
            }, || bound, |_| {
                assert_eq!(fault, 8);
                Err("spawn declined")
            });
            assert!(s.menu.spawn.garage.edit.is_none());
            assert!(!advance_switch(&mut s, at, no_park_reply, || None, no_spawn));
        }
    }

    #[test]
    fn one_press_parks_then_waits_for_the_matching_fit_and_driver_seat() {
        let now = Instant::now();
        for bike in Bike::ALL {
            let mut s = ride_shelf(bike);
            s.menu.held = CONFIRM;
            s.menu.repeat = Some((DOWN, now));
            let pending = begin_ride(bike, None, now, |selected| {
                assert_eq!(selected, bike);
                Ok(72)
            }, no_view, no_mount);
            set_ride_step(&mut s, pending);
            assert!(s.menu.repeat.is_none());
            assert_eq!(items(&s.menu.spawn, SPAWN)[0].value, "Spawning…");
            assert!(!advance_ride(&mut s, now, |_| None, no_view, no_mount));
            assert!(advance_ride(&mut s, now, |ticket| {
                assert_eq!(ticket, 72);
                Some(Ok(()))
            }, no_view, no_mount));
            assert_eq!(items(&s.menu.spawn, SPAWN)[0].value, "Getting on…");
            assert!(!advance_ride(&mut s, now, no_park_reply, |_| None, no_mount));
            assert!(advance_ride(&mut s, now, no_park_reply, |_| Some(72), |selected, id| {
                assert_eq!((selected, id), (bike, 72));
                Ok(73)
            }));
            assert!(!advance_ride(&mut s, now, no_park_reply, no_view, no_mount));
            assert!(!finish_mount(&mut s, 72, Ok(())));
            assert!(s.menu.open && selected_ride(&s, bike));
            assert!(finish_mount(&mut s, 73, Ok(())));
            assert!(s.menu.open && super::super::riding_from_spawn(&s));
            let Some(Edit::Seated { since, .. }) = s.menu.spawn.garage.edit else { panic!() };
            let at = |ms| since + Duration::from_millis(ms);
            let visible = |b: Bike, generation: u32, _: Instant| (b, generation) == (bike, 72);
            assert!(!reveal_mount(&mut s, at(5), |_, generation, _| generation == 73));
            assert!(!reveal_mount(&mut s, at(80), visible));
            assert!(!reveal_mount(&mut s, at(139), visible));
            assert!(reveal_mount(&mut s, at(140), visible));
            assert!(!s.menu.open && s.menu.spawn.garage.edit.is_none());
            assert_eq!(s.menu.swallow.as_ref().unwrap().sources & CONFIRM, CONFIRM);
        }
    }

    #[test]
    fn a_close_bee_camera_keeps_the_same_successful_check_until_the_draw_settles() {
        for bike in [Bike::Light, Bike::Ultra] {
            let mut s = ride_shelf(bike);
            s.menu.spawn.garage.edit = Some(Edit::QuickSeat(31, bike, 17));
            assert!(finish_mount(&mut s, 31, Ok(())));
            let Some(Edit::Seated { since, .. }) = s.menu.spawn.garage.edit else { panic!() };
            let at = |ms| since + Duration::from_millis(ms);
            for ms in [350, 500, 724] {
                assert!(!reveal_mount(&mut s, at(ms), |_, _, _| false));
                assert_eq!(super::super::checking_view(&s), Some((bike, 17, since)));
            }
            let visible = |b: Bike, generation: u32, _: Instant| (b, generation) == (bike, 17);
            assert!(!reveal_mount(&mut s, at(725), visible));
            assert!(super::super::checking_view(&s).is_none());
            assert!(!reveal_mount(&mut s, at(784), visible));
            assert!(reveal_mount(&mut s, at(785), visible));
            assert!(!s.menu.open && s.menu.spawn.garage.edit.is_none());
        }
    }

    #[test]
    fn mounted_handoff_loses_stale_proof_and_never_waits_past_the_deadline() {
        let bike = Bike::Light;
        let mut s = ride_shelf(bike);
        let pending = begin_ride(bike, Some((bike, 17)), Instant::now(),
            |_| panic!("duplicate spawn"), |_| Some(17), |_, _| Ok(31));
        set_ride_step(&mut s, pending);
        assert!(finish_mount(&mut s, 31, Ok(())));
        let Some(Edit::Seated { since, generation: 17, .. }) = s.menu.spawn.garage.edit else { panic!() };
        let at = |ms| since + Duration::from_millis(ms);
        assert!(!reveal_mount(&mut s, at(0), |_, _, _| true));
        assert!(!reveal_mount(&mut s, at(40), |_, _, _| false));
        assert!(!reveal_mount(&mut s, at(80), |_, _, _| true));
        assert!(!reveal_mount(&mut s, at(999), |_, _, _| false));
        assert!(s.menu.open);
        assert!(reveal_mount(&mut s, at(1000), |_, _, _| panic!("past the deadline")));
        assert!(!s.menu.open && s.menu.spawn.garage.edit.is_none());
    }

    #[test]
    fn cancelled_handoff_cannot_close_the_next_menu() {
        let mut s = ride_shelf(Bike::Ember);
        s.menu.spawn.garage.edit = Some(Edit::QuickSeat(18, Bike::Ember, 17));
        assert!(finish_mount(&mut s, 18, Ok(())));
        s.menu.spawn.cancel();
        assert!(!reveal_mount(&mut s, Instant::now() + Duration::from_secs(1), |_, _, _| true));
        assert!(s.menu.open);
    }

    #[test]
    fn parked_remount_never_spawns_again_or_waits_for_a_different_bike() {
        let now = Instant::now();
        let bike = Bike::Ultra;
        let mut s = ride_shelf(bike);
        assert!(begin_ride(bike, Some((Bike::Light, 9)), now, no_spawn, no_view, no_mount).is_err());
        let parked = Some((bike, 9));
        for view in [None, Some(10)] {
            let failed = begin_ride(bike, parked, now, no_spawn, |_| view, no_mount);
            assert_eq!(failed.err(), Some(WAIT_TO_MOUNT));
        }
        let pending = begin_ride(bike, parked, now, no_spawn, |_| Some(9), |selected, id| {
            assert_eq!((selected, id), (bike, 9));
            Ok(10)
        });
        set_ride_step(&mut s, pending);
        assert!(finish_mount(&mut s, 10, Err("Seat unavailable")));
        assert_eq!(s.menu.note.as_deref(), Some("Seat unavailable"));
        assert!(selected_ride(&s, bike) && s.menu.spawn.garage.edit.is_none());
    }

    #[test]
    fn fixed_and_preview_packs_keep_their_manual_flow() {
        for mode in [Mode::Aligned, Mode::Parked] {
            let mut s = ride_shelf(Bike::Volta);
            s.menu.spawn.garage.electric[0].1 = mode;
            start_ride(&mut s, Bike::Volta, mode);
            assert!(s.menu.open && s.menu.page == GARAGE);
            assert!(matches!(s.menu.spawn.garage.view, View::Electric(Bike::Volta, BikeSource::Spawn { row: 0, .. })));
            assert!(s.menu.spawn.garage.edit.is_none());
        }
    }

    #[test]
    fn failed_or_cancelled_spawns_never_grant_a_future_mount() {
        let bike = Bike::Ember;
        let now = Instant::now();
        let mut s = ride_shelf(bike);
        s.menu.spawn.garage.edit = Some(Edit::QuickRide(41, now, bike));
        assert!(advance_ride(&mut s, now, |_| Some(Err("Road blocked")), no_view, no_mount));
        assert_eq!(s.menu.note.as_deref(), Some("Road blocked"));
        assert!(s.menu.spawn.garage.edit.is_none());
        s.menu.spawn.garage.edit = Some(Edit::QuickFit(41, now, bike));
        assert!(advance_ride(&mut s, now, no_park_reply, |_| Some(42), no_mount));
        assert!(s.menu.spawn.garage.edit.is_none());
        s.menu.spawn.garage.edit = Some(Edit::QuickFit(41, now, bike));
        assert!(advance_ride(&mut s, now, no_park_reply, |_| Some(41), |_, _| Err("View lost")));
        assert_eq!(s.menu.note.as_deref(), Some("View lost"));
        assert!(s.menu.spawn.garage.edit.is_none());
        for (state, limit) in [
            (Edit::QuickRide(u32::MAX, now, bike), PARK_LIMIT),
            (Edit::QuickFit(u32::MAX, now, bike), FIT_LIMIT),
        ] {
            s.menu.spawn.garage.edit = Some(state);
            assert!(advance_ride(&mut s, now + limit, no_park_reply, no_view, no_mount));
            assert!(s.menu.open && s.menu.spawn.garage.edit.is_none());
            s.menu.spawn.garage.edit = Some(state);
            s.menu.cursor[SPAWN] = 1;
            assert!(!advance_ride(&mut s, now, no_park_reply, no_view, no_mount));
            assert!(s.menu.spawn.garage.edit.is_none());
            s.menu.cursor[SPAWN] = 0;
            assert!(!advance_ride(&mut s, now, no_park_reply, no_view, no_mount));
        }
    }

    #[test]
    fn failed_packs_offer_exact_setup_files_instead_of_fit_or_spawn() {
        for (bike, file) in [
            (Bike::Light, "light-bee-x.vvbike"),
            (Bike::Ultra, "ultra-bee.vvbike"),
            (Bike::Volta, "volta-72.vvbike"),
            (Bike::Ember, "ember-mx.vvbike"),
            (Bike::Arctic, "xe-pro-r.vvbike"),
        ] {
            for (why, hint) in [
                ("Model not installed", "e-moto folder beside this copy of vodka.exe"),
                ("Model too large", "smaller VVBK"),
                ("Missing checksum", ".sha256"),
                ("Invalid checksum file", ".sha256"),
                ("Checksum unavailable", "SHA-256"),
                ("Checksum mismatch", "don't match"),
                ("Cannot read model", "can be opened"),
                ("Cannot read checksum", "can be opened"),
            ] {
                let rows = setup_rows(bike, why, None);
                assert_eq!(rows[0].1, mode_text(Err(why)));
                assert!(rows.iter().all(|(_, value, kind)| value.chars().count() <= 25 && *kind == "help"));
                assert_eq!(rows[3].1, file);
                assert_eq!(rows[4].1, format!("{file}.sha256"));
                assert_eq!(rows[WINDOW - 1].1, bike.label());
                assert!(setup_help(why).contains(hint));
            }
        }
        let rows = setup_rows(Bike::Light, "Model not installed", Some(Bike::Ultra));
        assert_eq!(rows[WINDOW - 1].2, "restore");
    }

    #[test]
    fn unavailable_model_keeps_confirm_and_fit_keys_out_of_the_spawn_flow() {
        let mut state = State {
            path: Default::default(), file: crate::settings::file::File::parse(""),
            opts: vec![], menu: Default::default(), manager: None, live: false, applied: false,
        };
        for bike in Bike::ALL {
            for key in [CONFIRM, BACK] {
                enter(&mut state, View::Electric(bike, BikeSource::Movies), 0);
                for input in [PIN, STUDIO_KEY, LEFT, RIGHT, UP, DOWN] {
                    setup_action(&mut state, input, bike, &Bike::ALL);
                    assert!(state.menu.note.is_none() && state.menu.spawn.garage.edit.is_none());
                    assert!(matches!(state.menu.spawn.garage.view, View::Electric(..)));
                }
                assert_eq!(state.menu.cursor[GARAGE], 0);
                setup_action(&mut state, key, bike, &Bike::ALL);
                assert!(matches!(state.menu.spawn.garage.view, View::MovieBikes));
                assert_eq!(state.menu.cursor[GARAGE], MOVIE_BIKES.len() + bike as usize - 1);
                assert!(state.menu.note.is_none() && state.menu.spawn.garage.edit.is_none());
            }
        }
    }

    fn parked() -> Status {
        Status {
            forward_cm: 0, height_cm: -32, percent: 100, wheelbase_mm: 1255,
            front_in: 19, rear_in: 16, ground_cm: 0, grip_mm: 0, reach_mm: 0,
            motor_sound: emoto::MotorMix::Off, style: 0,
            stock: false, trial: false, observed: true, drawing: true,
            occluded: false, waiting: "", stationary: true,
        }
    }

    #[test]
    fn scroll_keeps_both_grip_rows_together_and_restore_one_step_from_spawn() {
        let mut state = State {
            path: Default::default(),
            file: crate::settings::file::File::parse(""),
            opts: vec![],
            menu: Default::default(),
            manager: None,
            live: false,
            applied: false,
        };
        let bike = Bike::Ultra;
        enter(&mut state, View::Electric(bike, BikeSource::Movies), 0);
        let items = rows(Ok(Mode::Manual), Some(parked()), false);
        for key in [UP, DOWN] {
            for step in 1..=ROWS {
                fitting_action(&mut state, key, bike, Mode::Manual, &Bike::ALL);
                let at = state.menu.cursor[GARAGE];
                assert_eq!(at, if key == UP { ROWS - step } else { step % ROWS });
                let top = state.menu.top[GARAGE];
                let visible = &items[top..top+WINDOW];
                assert_eq!(visible[at-top], items[at]);
                assert!(visible.iter().any(|row| row.0 == "Rear rim"));
                assert_eq!(visible.iter().any(|row| row.0 == "Front rim"), top <= FRONT_RIM);
                if matches!(at, GRIP_HEIGHT | GRIP_REACH) {
                    assert!(visible.iter().any(|row| row.0 == "Grip height"));
                    assert!(visible.iter().any(|row| row.0 == "Grip reach"));
                }
            }
        }
        assert_eq!(items[RESTORE].0, "Restore original");
        assert_eq!((ROWS, TRIAL, RESTORE), (15, 5, 14));
        for key in [PIN, STUDIO_KEY] {
            fitting_action(&mut state, key, bike, Mode::Manual, &Bike::ALL);
            assert_eq!(state.menu.cursor[GARAGE], 0);
            assert!(state.menu.note.as_deref().is_some_and(|n| n.contains("Spawn")));
            assert!(state.menu.spawn.garage.fit_undo.is_none());
        }
        for _ in 0..TRIAL { fitting_action(&mut state, DOWN, bike, Mode::Manual, &Bike::ALL); }
        state.menu.spawn.garage.edit = Some(Edit::RideTrial(7));
        state.menu.note = None;
        for key in [PIN, STUDIO_KEY] {
            fitting_action(&mut state, key, bike, Mode::Manual, &Bike::ALL);
            assert!(state.menu.note.is_none());
            assert!(matches!(state.menu.spawn.garage.edit, Some(Edit::RideTrial(7))));
        }
        fitting_action(&mut state, DOWN, bike, Mode::Manual, &Bike::ALL);
        fitting_action(&mut state, BACK, bike, Mode::Manual, &Bike::ALL);
        assert!(state.menu.spawn.garage.edit.is_none());
        assert_eq!(state.menu.cursor[GARAGE], TRIAL);
        assert!(matches!(state.menu.spawn.garage.view, View::Electric(..)));
        fitting_action(&mut state, BACK, bike, Mode::Manual, &Bike::ALL);
        assert!(matches!(state.menu.spawn.garage.view, View::MovieBikes));
        assert_eq!(state.menu.cursor[GARAGE], MOVIE_BIKES.len() + 1);
    }

    #[test]
    fn parked_grip_height_and_reach_are_independent_on_measured_bikes() {
        let mode = Ok(Mode::Manual);
        for bike in Bike::ALL {
            for (grip_mm, height, reach) in [
                (-20, "-20 mm", "+20 mm"), (0, "0 mm", "0 mm"),
                (2, "+2 mm", "-2 mm"), (20, "+20 mm", "-20 mm"),
            ] {
                let live = Status { grip_mm, reach_mm: -grip_mm, ..parked() };
                let items = model_rows(bike, mode, Some(live), false);
                for (at, label, text) in [(GRIP_HEIGHT, "Grip height", height), (GRIP_REACH, "Grip reach", reach)] {
                    let row = &items[at];
                    assert_eq!((row.0.as_str(), row.1.as_str(), row.2), (label, text, "adjust"));
                }
            }
        }
        let fixed = Status { front_in: 0, rear_in: 0, ..parked() };
        for at in [GRIP_HEIGHT, GRIP_REACH] {
            assert_eq!(rows(mode, Some(fixed), false)[at].2, "fixed");
            assert_eq!(rows(mode, None, false)[at].1, "Park first");
            let help = instructions(at, false, mode, None, false);
            assert!(help.contains("2 mm") && help.contains("±20 mm"));
        }
        assert!(instructions(GRIP_HEIGHT, false, mode, None, false).contains("steer both ways"));
        let reach = instructions(GRIP_REACH, false, mode, None, false);
        assert!(reach.contains("closer") && reach.contains("forward"));
    }

    #[test]
    fn only_motor_sound_remains_adjustable_during_a_manual_ride() {
        let mode = Ok(Mode::Manual);
        let live = Status {
            front_in: 21, rear_in: 17, ground_cm: -3, motor_sound: emoto::MotorMix::Strong, style: 1,
            ..parked()
        };
        let custom = rows(mode, Some(live), false);
        let riding = rows(mode, Some(Status { trial: true, stationary: false, ..live }), false);
        let fixed = rows(Ok(Mode::Aligned), Some(live), false);
        for (at, adjustment, value) in [
            (6, Adjustment::FrontRim, "21 in"),
            (7, Adjustment::RearRim, "17 in"),
            (8, Adjustment::Ground, "-3 cm"),
            (GRIP_HEIGHT, Adjustment::GripHeight, "0 mm"),
            (GRIP_REACH, Adjustment::GripReach, "0 mm"),
            (MOTOR_SOUND, Adjustment::MotorSound, "Strong"),
            (LIVERY, Adjustment::Livery, "Signature"),
        ] {
            assert_eq!(fit_control(at), Some(adjustment));
            assert_eq!(custom[at].1, value);
            assert_eq!(custom[at].2, "adjust");
            assert_eq!(riding[at].2, if at == MOTOR_SOUND { "adjust" } else { "fixed" });
            assert_eq!(fixed[at].1, "Fixed");
        }
        assert_eq!(rim(0), "Original");
        assert_eq!(rows(mode, Some(parked()), false)[MOTOR_SOUND].1, "Off");
        let soft = Status { motor_sound: emoto::MotorMix::Soft, ..live };
        assert_eq!(rows(mode, Some(soft), false)[MOTOR_SOUND].1, "Soft");
        assert_eq!(rows(mode, Some(parked()), false)[LIVERY].1, "Original");
        assert_eq!(riding[TRIAL].1, "End trial");
    }

    #[test]
    fn whine_only_explains_the_full_mix_before_mounting_and_how_to_restore_it() {
        let mode = Ok(Mode::Manual);
        let mix = Some(MotorMix::Solo);
        let on_bike = Status {
            trial: true, stationary: false, motor_sound: MotorMix::Solo, ..parked()
        };
        let row = &rows(mode, Some(on_bike), false)[MOTOR_SOUND];
        assert_eq!((row.1.as_str(), row.2), ("Whine only", "adjust"));
        let warning = instructions(TRIAL, true, mode, mix, true);
        assert!(warning.contains("all other game audio") && warning.contains("{back}"));
        for sound in [MotorMix::Off, MotorMix::Strong] {
            assert!(motor_help(Some(sound), true).contains("all other game audio"));
        }
        let active = instructions(MOTOR_SOUND, false, mode, mix, true);
        assert!(active.contains("dialogue") && active.contains("Press Left"));
        let street = motor_help(Some(MotorMix::Street), true);
        assert!(street.contains("keep street audio") && street.contains("stock sound returns"));
        assert!(motor_help(Some(MotorMix::Off), false).contains("unavailable"));
        assert!(instructions(MOTOR_SOUND, false, Ok(Mode::Aligned), mix, true).contains("fixed"));
    }

    #[test]
    fn pack_help_offers_only_actions_supported_by_this_mode() {
        for mode in [Mode::Parked, Mode::Aligned] {
            let list = pack_description(Bike::Volta, Ok(mode));
            let first = instructions(0, false, Ok(mode), None, false);
            assert!(!list.contains("Choose rims"));
            assert!(!first.contains("Ride this bike"));
            let items = rows(Ok(mode), Some(parked()), false);
            assert_eq!(items[RESET_FIT].2, "fixed");
            if mode == Mode::Parked {
                assert!(list.contains("--manual-fit"));
                assert!(first.contains("parked"));
                assert_eq!(items[TRIAL].2, "fixed");
            } else {
                assert!(list.contains("Volta 72"));
                assert!(first.contains("get on normally"));
            }
        }
        assert!(!parked_help(Bike::Light).contains("--manual-fit"));
        assert!(instructions(0, false, Ok(Mode::Manual), None, false).contains("Ride this bike"));
        assert_eq!(rows(Ok(Mode::Manual), Some(parked()), false)[RESET_FIT].2, "reset");
    }

    #[test]
    fn fitted_names_follow_the_pack_and_only_stock_comparison_shows_the_original() {
        for (bike, label, original) in [
            (Bike::Light, "Light Bee X", "Sanchez"),
            (Bike::Ultra, "Ultra Bee", "Manchez"),
            (Bike::Volta, "Volta 72", "Sanchez"),
            (Bike::Ember, "Ember MX", "Manchez"),
            (Bike::Arctic, "XE Pro R", "Manchez"),
        ] {
            let build = donor(bike).unwrap();
            assert_eq!(build.model.key, bike.model());
            assert_eq!(build.model.name, original);
            for mode in [Ok(Mode::Manual), Ok(Mode::Aligned)] {
                let description = pack_description(bike, mode);
                assert!(description.contains(label) && !description.contains(original));
                let mut live = Status { trial: true, ..parked() };
                let status = |v| fitting_status(bike, mode, Some(v), None, true, true);
                let missing = Status { observed: false, drawing: false, stationary: false, ..live };
                assert_eq!(fitting_status(bike, mode, Some(missing), None, true, false),
                    "Return to the game window to resume the model");
                assert_eq!(status(missing), "Waiting for the bike in your camera view");
                assert_eq!(model_rows(bike, mode, Some(live), false)[4].1, label);
                assert_eq!(status(live), format!("{label}   /   Ready to ride"));
                live.stationary = false;
                assert_eq!(status(live), format!("{label}   /   Ride active   /   Vehicle > Bike CVT"));
                for mix in [MotorMix::Street, MotorMix::Solo] {
                    let text = status(Status { motor_sound: mix, ..live });
                    assert!(text.starts_with(label) && !text.contains(original));
                }
                live.stock = true;
                assert_eq!(model_rows(bike, mode, Some(live), false)[4].1, "Original");
                assert_eq!(status(live), format!("{original} visible   /   Original model"));
            }
        }
    }

    #[test]
    fn separates_parked_and_trial_actions() {
        assert_eq!(rows(Ok(Mode::Parked), None, false)[5].1, "Unavailable");
        assert_eq!(rows(Ok(Mode::Manual), None, true)[5].1, "Confirm fit");
        assert_eq!(rows(Ok(Mode::Aligned), None, false)[5].1, "Ride");
        assert!(fit_control(5).is_none() && fit_control(3).is_some());
    }

    #[test]
    fn only_a_custom_manual_preview_offers_the_ride_shortcut() {
        let mode = Ok(Mode::Manual);
        let mut live = parked();
        assert_eq!(rows(mode, None, false)[0].0, "Spawn parked");
        assert_eq!(rows(mode, Some(live), false)[0].0, "Ride this bike");
        assert!(!offer_ride(Ok(Mode::Parked), Some(live)));
        assert!(!offer_ride(Ok(Mode::Aligned), Some(live)));
        live.drawing = false;
        assert!(!ready(live));
        live.stock = true;
        assert!(!offer_ride(mode, Some(live)));
        live.stock = false;
        live.trial = true;
        live.drawing = true;
        assert_eq!(rows(mode, Some(live), false)[0].0, "Ride this bike");
        assert_eq!(rows(mode, Some(live), false)[TRIAL].1, "End trial");
        live.stationary = false;
        assert_eq!(rows(mode, Some(live), false)[0].0, "View bike");
        // An occupied seat suspends the live pose. A previous trial
        // must not turn a retry into an accidental menu close.
        live.observed = false;
        live.drawing = false;
        for trial in [true, false] {
            live.trial = trial;
            let row = &rows(mode, Some(live), false)[0];
            assert_eq!(row.0, "Ride this bike");
            assert_eq!(row.2, "wait");
            assert!(!ready(live));
        }
        assert_eq!(rows(mode, Some(parked()), false)[0].2, "ride");
    }

    #[test]
    fn entry_instructions_explain_when_to_use_the_game_button_and_solo_audio() {
        use crate::settings::menu::prompts::Device;
        for (device, confirm, enter, cancel) in [
            (Device::Keyboard, "Enter", "F", "Esc"),
            (Device::Xbox, "A", "Y", "B"),
            (Device::PlayStation, "Cross", "Triangle", "Circle"),
        ] {
            for solo in [false, true] {
                let walk = device.help(boarding_help(true, solo));
                let direct = device.help(boarding_help(false, solo));
                assert!(walk.contains(&format!("{confirm} closes F10")));
                assert!(walk.contains(&format!("press {enter} (default)")));
                assert!(direct.contains("within 6 m") && direct.contains("now"));
                for hint in [walk, direct] {
                    assert!(hint.contains(&format!("{cancel} cancels")));
                    assert_eq!(hint.contains("all other game audio"), solo);
                    assert!(wrap(&hint, usize::from(COLUMNS - 2)).len() <= 3);
                }
            }
        }
    }

    #[test]
    fn walk_up_and_fit_only_bind_the_exact_parked_bike_without_requesting_a_seat() {
        let mut s = State {
            path: Default::default(), file: crate::settings::file::File::parse(""),
            opts: vec![], menu: Default::default(), manager: None, live: false, applied: false,
        };
        fn no_seat(_: u32) -> Result<u32, &'static str> { panic!("walk-up must not request a seat") }
        for bike in Bike::ALL {
            s.menu.open = true;
            enter(&mut s, View::Electric(bike, BikeSource::Movies), 0);
            s.menu.spawn.garage.edit = Some(Edit::MountBike(7));
            s.menu.repeat = Some((RIGHT, std::time::Instant::now()));
            fitting_action(&mut s, RIGHT, bike, Mode::Manual, &Bike::ALL);
            assert!(s.menu.repeat.is_none());
            assert!(matches!(s.menu.spawn.garage.edit, Some(Edit::MountOnFoot(7))));
            fitting_action(&mut s, LEFT, bike, Mode::Manual, &Bike::ALL);
            assert!(matches!(s.menu.spawn.garage.edit, Some(Edit::MountBike(7))));
            fitting_action(&mut s, LEFT, bike, Mode::Manual, &Bike::ALL);
            s.menu.repeat = Some((RIGHT, std::time::Instant::now()));
            fitting_action(&mut s, CONFIRM | RIGHT, bike, Mode::Manual, &Bike::ALL);
            assert!(s.menu.repeat.is_none());
            assert!(matches!(s.menu.spawn.garage.edit, Some(Edit::MountOnFoot(7))));
            assert_eq!(s.menu.cursor[GARAGE], 0);
            fitting_action(&mut s, BACK | CONFIRM, bike, Mode::Manual, &Bike::ALL);
            assert!(s.menu.open && s.menu.spawn.garage.edit.is_none());

            for (edit, row) in [(Edit::MountOnFoot(7), 0), (Edit::RideTrial(7), TRIAL)] {
                s.menu.open = true;
                s.menu.cursor[GARAGE] = row;
                s.menu.spawn.garage.edit = Some(edit);
                confirm_mount(&mut s, |id| id == 7, no_seat, |_| panic!("must wait for a fresh frame"));
                assert!(s.menu.spawn.garage.edit.is_some() && s.menu.open);
                confirm_mount(&mut s, |_| false, no_seat, |id| id == 8); // same model, new spawn
                assert!(s.menu.spawn.garage.edit.is_none() && s.menu.open);
                assert!(s.menu.note.as_deref().unwrap().contains("changed"));
                s.menu.spawn.garage.edit = Some(edit);
                confirm_mount(&mut s, |_| false, no_seat, |id| id == 7);
                assert!(!s.menu.open && s.menu.spawn.garage.edit.is_none());
            }
        }
    }

    #[test]
    fn a_refresh_preserves_only_the_prompt_and_requires_another_press() {
        let mut s = State {
            path: Default::default(), file: crate::settings::file::File::parse(""),
            opts: vec![], menu: Default::default(), manager: None, live: false, applied: false,
        };
        s.menu.open = true;
        enter(&mut s, View::Electric(Bike::Light, BikeSource::Movies), 0);
        s.menu.spawn.garage.edit = Some(Edit::MountBike(7));
        fn no_fit(_: u32) -> bool { panic!("instant mounting must wait for delivery") }
        confirm_mount(&mut s, |_| true, |_| panic!("must not request a seat while refreshing"), no_fit);
        assert!(s.menu.note.as_deref().unwrap().contains("confirm again"));
        fitting_action(&mut s, 0, Bike::Light, Mode::Manual, &Bike::ALL);
        assert!(matches!(s.menu.spawn.garage.edit, Some(Edit::MountBike(7))));
        confirm_mount(&mut s, |_| false, |_| Err("Bike changed"), no_fit);
        assert!(s.menu.spawn.garage.edit.is_none() && s.menu.open);
        assert_eq!(s.menu.note.as_deref(), Some("Bike changed"));
        s.menu.spawn.garage.edit = Some(Edit::MountBike(9));
        confirm_mount(&mut s, |_| true, |_| panic!("must not queue a retry"), no_fit);
        confirm_mount(&mut s, |_| false, |id| { assert_eq!(id, 9); Ok(10) }, no_fit);
        assert!(matches!(s.menu.spawn.garage.edit, Some(Edit::Boarding(10))));
        assert!(s.menu.open);
    }

    #[test]
    fn mount_confirmation_is_cancelable_and_closes_only_on_the_right_success() {
        let mut s = State {
            path: Default::default(),
            file: crate::settings::file::File::parse(""),
            opts: vec![], menu: Default::default(), manager: None, live: false, applied: false,
        };
        for bike in Bike::ALL {
            s.menu.open = true;
            enter(&mut s, View::Electric(bike, BikeSource::Movies), 0);
            s.menu.spawn.garage.edit = Some(Edit::MountBike(7));
            fitting_action(&mut s, DOWN, bike, Mode::Manual, &Bike::ALL);
            assert_eq!(s.menu.cursor[GARAGE], 0);
            fitting_action(&mut s, CONFIRM | BACK, bike, Mode::Manual, &Bike::ALL);
            assert!(s.menu.open && s.menu.spawn.garage.edit.is_none());
            s.menu.spawn.garage.edit = Some(Edit::Boarding(8));
            assert!(!finish_mount(&mut s, 7, Ok(())));
            assert!(finish_mount(&mut s, 8, Err("Seat unavailable")));
            assert!(s.menu.open && s.menu.spawn.garage.edit.is_none());
            assert_eq!(s.menu.note.as_deref(), Some("Seat unavailable"));
            s.menu.spawn.garage.edit = Some(Edit::Boarding(9));
            assert!(finish_mount(&mut s, 9, Ok(())));
            assert!(!s.menu.open && s.menu.spawn.garage.edit.is_none());
        }
    }
}
