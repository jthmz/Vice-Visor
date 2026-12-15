//! The two private models appear only in the lab. Saved builds and stock
//! spawns never request a replacement, including ordinary Sanchez/Manchez.
use super::*;
use larp_gpu::emoto::{self, Adjustment, Bike, Mode, MotorMix, Status};

const BIKES: [Bike; 2] = [Bike::Light, Bike::Ultra];
const ROWS: usize = 13;
const WINDOW: usize = 8;
const TRIAL: usize = 5;
const RESTORE: usize = ROWS - 1;
type RowSpec = (String, String, &'static str);

// The narrow dock expects exactly eight populated rows, even when the
// regular menu has room for more. Keep the two rims visible as we scroll.
fn first_visible(at: usize) -> usize {
    at.saturating_sub(WINDOW - 3).min(ROWS - WINDOW)
}

pub(super) fn count() -> usize { if emoto::enabled() { BIKES.len() } else { 0 } }

pub(super) fn choice(at: usize) -> Option<Bike> {
    if !emoto::enabled() { return None; }
    BIKES.get(at.checked_sub(MOVIE_BIKES.len())?).copied()
}

pub(super) fn donor(bike: Bike) -> Option<Build> {
    Build::checked(bike.model(), 0)
}

fn name(bike: Bike) -> &'static str {
    match bike { Bike::Light => "Sanchez", Bike::Ultra => "Manchez" }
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
    for bike in BIKES {
        rows.push((format!("Surron / {}", bike.label()), mode_text(emoto::mode(bike)).into(), "lab"));
    }
}

pub(super) fn description(at: usize) -> String {
    let Some(bike) = choice(at) else { return String::new() };
    format!("Fit the {} to your rider. Choose rims, paint and motor sound. The {} supplies handling and suspension.", bike.label(), name(bike))
}

fn fit_control(row: usize) -> Option<Adjustment> {
    match row {
        1 => Some(Adjustment::Scale),
        2 => Some(Adjustment::Forward),
        3 => Some(Adjustment::Height),
        6 => Some(Adjustment::FrontRim),
        7 => Some(Adjustment::RearRim),
        8 => Some(Adjustment::Ground),
        9 => Some(Adjustment::MotorSound),
        10 => Some(Adjustment::Livery),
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

pub(super) fn finish_mount(s: &mut State, ticket: u32, result: Result<(), &'static str>) -> bool {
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
    BIKES.into_iter().find(|&other| other != bike && emoto::status(other).is_some())
}

pub(super) fn act(s: &mut State, a: u32, bike: Bike) {
    let row = s.menu.cursor[GARAGE];
    let yes = a & CONFIRM != 0;
    if matches!(s.menu.spawn.garage.edit, Some(Edit::Boarding(_))) { return; }
    if let Some(Edit::MountBike(generation)) = s.menu.spawn.garage.edit {
        if a & BACK != 0 {
            s.menu.spawn.garage.cancel();
        } else if yes {
            s.menu.spawn.garage.cancel();
            match visor::request_mount(bike, generation) {
                Ok(ticket) => s.menu.spawn.garage.edit = Some(Edit::Boarding(ticket)),
                Err(why) => s.menu.note = Some(why.into()),
            }
        }
        return;
    }
    if matches!(s.menu.spawn.garage.edit, Some(Edit::RideTrial)) {
        if a & BACK != 0 || yes {
            s.menu.spawn.garage.cancel();
            if yes && a & BACK == 0 {
                match emoto::edit(bike, Adjustment::Trial, 0) {
                    Ok(()) => close_with(s, CONFIRM),
                    Err(why) => s.menu.note = Some(why.into()),
                }
            }
        }
        return;
    }
    if a & BACK != 0 {
        return enter(s, View::MovieBikes, MOVIE_BIKES.len() + bike as usize - 1);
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
        0 if offer_ride(emoto::mode(bike), live) => {
            if let Some(generation) = emoto::mount_generation(bike) {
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
        0 => emoto::mode(bike).and_then(|_| {
            visor::submit(53, bike.model(), bike as u32, bike.label())
        }),
        1..=3 | 6..=8 => Err("Use Left and Right while the bike is parked."),
        4 => emoto::edit(bike, Adjustment::Compare, 0),
        TRIAL if emoto::mode(bike) == Ok(Mode::Parked) => Err("This study is parked only."),
        TRIAL if live.is_some_and(|v| v.trial) && emoto::mode(bike) == Ok(Mode::Manual) => {
            emoto::edit(bike, Adjustment::Trial, 0)
        }
        TRIAL if live.is_some_and(ready) => {
            if emoto::mode(bike) == Ok(Mode::Aligned) { return close_with(s, CONFIRM); }
            s.menu.spawn.garage.edit = Some(Edit::RideTrial);
            return;
        }
        TRIAL => Err("Stay on foot. Face the parked bike and wait for the custom model."),
        9 => emoto::edit(bike, Adjustment::MotorSound, 1),
        10 => emoto::edit(bike, Adjustment::Livery, 1),
        11 => emoto::edit(bike, Adjustment::Reset, 0),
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
            "Whine only is unavailable in this runner. Soft and Strong add an electric tone over the gas engine.",
        Some(MotorMix::Off) =>
            "Stock sound. Press Left for Whine only. It mutes all other game audio while you ride.",
        Some(MotorMix::Soft) =>
            "A gentle electric tone over the gas engine. Press Right for Strong or Left for stock sound.",
        Some(MotorMix::Strong) =>
            "Race whine with the gas engine. Press Right for Whine only. It mutes all other game audio while riding.",
        Some(MotorMix::Solo) =>
            "Just the electric motor. Gas, tires, traffic and dialogue go quiet. Press Left for Strong to hear them again.",
    }
}

fn instructions(
    row: usize, confirm: bool, mode: Result<Mode,&'static str>, mix: Option<MotorMix>, solo_available: bool,
) -> &'static str {
    if confirm {
        if solo_available && mix == Some(MotorMix::Solo) {
            return "Whine only mutes all other game audio while riding. {select} starts the trial. {back} lets you change Motor sound.";
        }
        return "Check the fit. {select} starts a solo ride. A passenger restores the stock bike. {back} keeps fitting. Once aboard, try Vehicle > Bike CVT.";
    }
    match row {
        0 if mode.is_err() => "The private model was unavailable at launch. Check the bike file and its checksum in the lab's e-moto folder.",
        0 => "Stand outside on level ground. Spawn once, wait for the model and choose Ride this bike to mount.",
        1..=3 | 6..=11 if mode != Ok(Mode::Manual) => "This package has a fixed setup. Use a manual-fit package for live adjustments.",
        1 => "Match the distance between the two hubs. Left and Right resize the model by 1%. Set the rims separately below.",
        2 => "Move the bike under the rider. Left slides it back 1 cm. Right slides it forward. Check the seat and grips.",
        3 => "Set the seat under the rider. Left lowers the frame 1 cm. Right raises it. Use Ground for tire contact.",
        4 => "Switch between the original motorcycle and the new model. Compare both wheels, seat, handlebars and foot pegs.",
        TRIAL if mode == Ok(Mode::Parked) => "This study stays parked. Mounting always shows the original motorcycle.",
        TRIAL if mode == Ok(Mode::Aligned) => "Mount the bike, then try Vehicle > Bike CVT for a steadier pull. Handling, collision and sound still come from the original.",
        TRIAL => "Approve the fit only. Mount manually or choose Ride this bike. To adjust the fit, get off and choose End trial.",
        6 => "Choose a 19-inch or 21-inch front rim. Both fit either rear. Handling stays the same.",
        7 => "Choose a 16-inch or 17-inch rear rim. Both fit either front. Handling stays the same.",
        8 => "Check both tires from the side. Left lowers them if they float. Right lifts them if they sink. Range ±8 cm.",
        9 => motor_help(mix, solo_available),
        10 => "{select} switches between the original paint and Vice Visor’s 80s Signature colors.",
        11 => "Return to the starting fit, rims, paint and sound for this bike. Your saved garage stays unchanged.",
        _ => "Restore the original model and clear the temporary fit. The motorcycle stays in the world.",
    }
}

fn rim(inches: u8) -> String {
    if inches == 0 { "Original".into() } else { format!("{inches} in") }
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
        }.into(), if confirm { "confirm" } else { "ride" }),
        value("Front rim", |s| rim(s.front_in)),
        value("Rear rim", |s| rim(s.rear_in)),
        value("Ground", |s| format!("{:+} cm", s.ground_cm)),
        motor,
        value("Livery", |s| if s.style == 1 { "Signature" } else { "Original" }.into()),
        ("Reset fit".into(), "Defaults".into(), "reset"),
        ("Restore original".into(), "Release bike".into(), "restore"),
    ]
}

pub(super) fn show(s: &State, bike: Bike) {
    let mode = emoto::mode(bike);
    let live = emoto::status(bike);
    let solo_available = mode == Ok(Mode::Manual) && emoto::solo_available();
    let confirm = matches!(s.menu.spawn.garage.edit, Some(Edit::RideTrial));
    let mut items = rows(mode, live, confirm);
    let other = other_active(bike);
    let mounting = matches!(s.menu.spawn.garage.edit, Some(Edit::MountBike(_)));
    let boarding = matches!(s.menu.spawn.garage.edit, Some(Edit::Boarding(_)));
    if mounting || boarding {
        items[0] = ("Ride this bike".into(), if boarding { "Checking seat" } else { "Confirm & mount" }.into(), "confirm");
    } else if let Some(active) = other {
        items[0].1 = "Other bike active".into();
        items[RESTORE].1 = active.label().into();
    }
    let status = match live {
        None => other.map_or_else(visor::status, |active| {
            format!("{} active. Restore original before switching.", active.label())
        }),
        Some(v) if v.stock => format!("{} visible   /   Original model", name(bike)),
        Some(v) if !v.observed && mode == Ok(Mode::Manual) => "Waiting for a clear view and an empty bike".into(),
        Some(v) if !v.observed => "Waiting for the bike in your camera view".into(),
        Some(v) if !v.trial && !v.stationary => "Park and get off to continue fitting".into(),
        Some(v) if v.occluded => "Model out of view   /   Try a clear side angle".into(),
        Some(v) if !v.drawing => v.waiting.into(),
        Some(v) if v.trial && solo_available && v.motor_sound == MotorMix::Solo => {
            if emoto::solo_active() {
                "Whine only   /   Other game audio muted".into()
            } else {
                "Whine only selected   /   Game audio still on".into()
            }
        }
        Some(v) if v.trial => format!("{} handling   /   Ride active   /   Vehicle > Bike CVT", name(bike)),
        Some(_) if mode == Ok(Mode::Manual) => "Ride this bike to mount   /   Ride trial for fit only".into(),
        _ => "Model drawn   /   Check the fit from both sides".into(),
    };
    let row = s.menu.cursor[GARAGE];
    let help = match (row, live) {
        (0, _) if boarding => "Checking the selected bike. Stay on foot. The menu closes after the driver seat is confirmed.",
        (0, _) if mounting && solo_available && live.is_some_and(|v| v.motor_sound == MotorMix::Solo) =>
            "{select} mounts this bike only. Whine only mutes all other game audio while riding. {back} cancels.",
        (0, _) if mounting => "{select} approves the fit and seats you on this bike only. Stand within 6 m. {back} cancels.",
        (0, Some(v)) if offer_ride(mode, live) && !ready(v) =>
            "Wait for an empty seat and a clear view of the custom bike. When Check seat appears, select twice to mount.",
        (0, Some(_)) if offer_ride(mode, live) => "Check the seat and wheels. Select twice to mount this bike. Choose Ride trial to approve only the fit.",
        (0, Some(_)) => "Close the menu and view the current bike. This won’t spawn a second one.",
        (0, None) if other.is_some() => "Go up one row to Restore original, then return here to spawn the other bike.",
        (1..=3 | 6..=8 | 10..=11, Some(v)) if mode == Ok(Mode::Manual) && v.trial =>
            "Get off and choose Ride trial → End trial before changing the setup. Keep the parked bike in view.",
        _ => instructions(row, confirm, mode, live.map(|v| v.motor_sound), solo_available),
    };
    let visible = items.into_iter().skip(s.menu.top[GARAGE]).take(WINDOW);
    extra_panel(s, bike.label(), ROWS, visible, help, &status);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parked() -> Status {
        Status {
            forward_cm: 0, height_cm: -32, percent: 100, wheelbase_mm: 1255,
            front_in: 19, rear_in: 16, ground_cm: 0, motor_sound: emoto::MotorMix::Off, style: 0,
            stock: false, trial: false, observed: true, drawing: true,
            occluded: false, waiting: "", stationary: true,
        }
    }

    #[test]
    fn scroll_keeps_both_rims_and_the_selected_row_in_the_dock() {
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
        enter(&mut state, View::Electric(bike), 0);
        let items = rows(Ok(Mode::Manual), Some(parked()), false);
        for key in [UP, DOWN] {
            for step in 1..=ROWS {
                super::act(&mut state, key, bike);
                let at = state.menu.cursor[GARAGE];
                assert_eq!(at, if key == UP { ROWS - step } else { step % ROWS });
                let top = state.menu.top[GARAGE];
                let visible = &items[top..top+WINDOW];
                assert_eq!(visible[at-top], items[at]);
                assert!(visible.iter().any(|row| row.0 == "Front rim"));
                assert!(visible.iter().any(|row| row.0 == "Rear rim"));
            }
        }
        assert_eq!(items[RESTORE].0, "Restore original");
        for _ in 0..TRIAL { super::act(&mut state, DOWN, bike); }
        state.menu.spawn.garage.edit = Some(Edit::RideTrial);
        super::act(&mut state, DOWN, bike);
        super::act(&mut state, BACK, bike);
        assert!(state.menu.spawn.garage.edit.is_none());
        assert_eq!(state.menu.cursor[GARAGE], TRIAL);
        assert!(matches!(state.menu.spawn.garage.view, View::Electric(_)));
        super::act(&mut state, BACK, bike);
        assert!(matches!(state.menu.spawn.garage.view, View::MovieBikes));
        assert_eq!(state.menu.cursor[GARAGE], MOVIE_BIKES.len() + 1);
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
            (9, Adjustment::MotorSound, "Strong"),
            (10, Adjustment::Livery, "Signature"),
        ] {
            assert_eq!(fit_control(at), Some(adjustment));
            assert_eq!(custom[at].1, value);
            assert_eq!(custom[at].2, "adjust");
            assert_eq!(riding[at].2, if at == 9 { "adjust" } else { "fixed" });
            assert_eq!(fixed[at].1, "Fixed");
        }
        assert_eq!(rim(0), "Original");
        assert_eq!(rows(mode, Some(parked()), false)[9].1, "Off");
        let soft = Status { motor_sound: emoto::MotorMix::Soft, ..live };
        assert_eq!(rows(mode, Some(soft), false)[9].1, "Soft");
        assert_eq!(rows(mode, Some(parked()), false)[10].1, "Original");
        assert_eq!(riding[TRIAL].1, "End trial");
    }

    #[test]
    fn whine_only_explains_the_full_mix_before_mounting_and_how_to_restore_it() {
        let mode = Ok(Mode::Manual);
        let mix = Some(MotorMix::Solo);
        let on_bike = Status {
            trial: true, stationary: false, motor_sound: MotorMix::Solo, ..parked()
        };
        let row = &rows(mode, Some(on_bike), false)[9];
        assert_eq!((row.1.as_str(), row.2), ("Whine only", "adjust"));
        let warning = instructions(TRIAL, true, mode, mix, true);
        assert!(warning.contains("all other game audio") && warning.contains("{back}"));
        for sound in [MotorMix::Off, MotorMix::Strong] {
            assert!(motor_help(Some(sound), true).contains("all other game audio"));
        }
        let active = instructions(9, false, mode, mix, true);
        assert!(active.contains("dialogue") && active.contains("Left for Strong"));
        assert!(motor_help(Some(MotorMix::Off), false).contains("unavailable"));
        assert!(instructions(9, false, Ok(Mode::Aligned), mix, true).contains("fixed"));
    }

    #[test]
    fn matches_donors_and_separates_parked_and_trial_actions() {
        for bike in BIKES {
            assert_eq!(donor(bike).unwrap().model.name, name(bike));
        }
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
    fn mount_confirmation_is_cancelable_and_closes_only_on_the_right_success() {
        let mut s = State {
            path: Default::default(),
            file: crate::settings::file::File::parse(""),
            opts: vec![], menu: Default::default(), manager: None, live: false, applied: false,
        };
        for bike in BIKES {
            s.menu.open = true;
            enter(&mut s, View::Electric(bike), 0);
            s.menu.spawn.garage.edit = Some(Edit::MountBike(7));
            super::act(&mut s, DOWN, bike);
            assert_eq!(s.menu.cursor[GARAGE], 0);
            super::act(&mut s, CONFIRM | BACK, bike);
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
