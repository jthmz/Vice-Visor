//! Driving and world controls, backed by VODKA's existing settings.
use super::*;
use crate::settings::{ours, read_settings, save};
use crate::vehicle::{self, Seat};

#[derive(Clone, Copy)]
enum Item {
    Streets,
    Control(ControlRow),
    Setting(&'static str),
}

const ITEMS: &[Item] = &[
    Item::Streets,
    Item::Setting("traffic_density"),
    Item::Setting("crowd_density"),
    Item::Setting("draw_scale"),
    Item::Control(ControlRow::KeyboardDriving),
    Item::Control(ControlRow::VehicleAutoCenter),
    Item::Setting("first_person"),
    Item::Setting("first_person_fov"),
    Item::Setting("ram_assist"),
];

const PROFILES: &[(&str, &str, &str)] = &[
    ("Quiet", "10%", "25%"),
    ("Light", "50%", "50%"),
    ("Normal", "100%", "100%"),
    ("Rush hour", "125%", "125%"),
];
const KEYS: [&str; 2] = ["traffic_density", "crowd_density"];

fn indices(s: &State) -> Option<[usize; 2]> {
    let [a, b] = KEYS.map(|key| s.opts.iter().position(|o| o.def.key == key));
    Some([a?, b?])
}

fn current(s: &State) -> Option<usize> {
    let [a, b] = indices(s)?;
    let label = |i: usize| {
        s.opts[i]
            .wanted
            .map_or("100%", |p| s.opts[i].def.choices[p].text)
    };
    PROFILES
        .iter()
        .position(|&(_, t, c)| (t, c) == (label(a), label(b)))
}

// One checked write for both settings. Apply neither if saving fails.
fn set_profile(s: &mut State, profile: usize) -> Result<String, &'static str> {
    let idx = indices(s).ok_or("The population controls are unavailable.")?;
    if idx.iter().any(|&i| s.opts[i].env.is_some()) {
        return Err("A density setting is fixed by the environment. No change.");
    }
    let before = idx.map(|i| s.opts[i].wanted);
    let restoring = profile == PROFILES.len();
    let (label, picks) = if restoring {
        (
            "Restored",
            s.menu
                .previous_streets
                .ok_or("No previous densities this session.")?,
        )
    } else {
        let &(name, t, c) = PROFILES.get(profile).ok_or("Unknown profile.")?;
        let find = |i: usize, value: &str| {
            s.opts[i]
                .def
                .choices
                .iter()
                .position(|x| x.text == value)
                .ok_or("Unsupported density.")
        };
        (name, [Some(find(idx[0], t)?), Some(find(idx[1], c)?)])
    };
    let previous = read_settings(&s.path).map_err(|_| "Cannot read settings.ini.")?;
    let mut file = match &previous {
        Some(data) => file::File::parse(data),
        None => file::File::parse(&s.file.text()),
    };
    for (&i, p) in idx.iter().zip(picks) {
        let def = s.opts[i].def;
        file.set(
            def.key,
            p.map_or("default", |n| def.choices[n].text),
            def.page,
        );
    }
    save(&s.path, previous.as_deref(), &file.text())
        .map_err(|_| "Could not save both densities. Nothing changed.")?;
    s.file = file;
    if restoring {
        s.menu.previous_streets = None;
    } else {
        s.menu.previous_streets.get_or_insert(before);
    }
    for (&i, p) in idx.iter().zip(picks) {
        let o = &mut s.opts[i];
        o.wanted = p;
        o.running = p;
        ours(o.def.target, o.written());
    }
    tracing::info!(profile = label, "RAM assist street profile");
    if !crate::population::crowd_status().is_empty()
        || !crate::population::traffic_status().is_empty()
    {
        return Ok("Saved. Live population changes unavailable on this build.".into());
    }
    Ok(format!(
        "{label} saved. New spawns use your selected densities."
    ))
}

pub(super) fn act(s: &mut State, action: u32) {
    let at = s.menu.cursor[DRIVE];
    let item = ITEMS[at];
    if let Some(e) = s.menu.edit {
        let count = match item {
            Item::Streets => PROFILES.len() + usize::from(s.menu.previous_streets.is_some()),
            Item::Control(r) => control_choice_count(r),
            Item::Setting(_) => return,
        };
        if action & BACK != 0 {
            s.menu.edit = None;
        } else if action & CONFIRM != 0 {
            s.menu.edit = None;
            match item {
                Item::Streets => s.menu.note = Some(set_profile(s, e).unwrap_or_else(String::from)),
                Item::Control(r) => apply_control_choice(s, r, e),
                Item::Setting(_) => {}
            }
        } else if action & (UP | LEFT) != 0 {
            s.menu.edit = Some((e + count - 1) % count);
        } else if action & (DOWN | RIGHT) != 0 {
            s.menu.edit = Some((e + 1) % count);
        }
        return;
    }
    if navigate(s, action, ITEMS.len()) {
        return;
    }
    if action & CONFIRM == 0 {
        return;
    }
    match item {
        Item::Streets => s.menu.edit = Some(current(s).unwrap_or(2)),
        Item::Control(r) if mnk::enabled() => s.menu.edit = Some(control_current_idx(r)),
        Item::Control(_) => s.menu.note = Some("Mouse & keyboard controls are disabled.".into()),
        Item::Setting(key) => {
            // Edit through the matching settings page, retaining its preview,
            // environment checks, descriptions and live status.
            let page = picture_page(key);
            let list = on_page(s, page);
            if let Some(pos) = list.iter().position(|&i| s.opts[i].def.key == key) {
                s.menu.drive_return = Some((page, s.menu.cursor[page], s.menu.top[page]));
                s.menu.page = page;
                s.menu.cursor[page] = pos;
                s.menu.top[page] = pos.saturating_sub(VISIBLE - 1);
                s.menu.slider = None;
                act_on(s, CONFIRM);
                if s.menu.edit.is_none() {
                    return_to_drive(s);
                }
            } else {
                s.menu.note = Some("This setting is unavailable.".into());
            }
        }
    }
}

pub(super) fn return_to_drive(s: &mut State) {
    if let Some((page, cursor, top)) = s.menu.drive_return.take() {
        s.menu.page = DRIVE;
        s.menu.cursor[page] = cursor;
        s.menu.top[page] = top;
        s.menu.slider = None;
    }
}

fn seat() -> &'static str {
    match vehicle::seat() {
        Seat::Driver => "Driving",
        Seat::BoatDriver => "Boat",
        Seat::AircraftPilot => "Aircraft",
        Seat::DronePilot => "Drone",
        Seat::Passenger => "Passenger",
        Seat::None if vehicle::in_world() => "On foot",
        Seat::None => "No vehicle",
    }
}

pub(super) fn show(s: &State) {
    let at = s.menu.cursor[DRIVE];
    let mut lines = Vec::new();
    let mut help = String::new();
    let mut status = String::new();
    for (n, &item) in ITEMS.iter().enumerate() {
        let edit = s.menu.edit.filter(|_| n == at);
        let (label, value, about, when) = match item {
            Item::Streets => {
                let (name,details) = match edit.or_else(|| current(s)) {
                    Some(i) if i==PROFILES.len()=> ("Restore", "Restore the two densities from before your first profile this session.".to_owned()),
                    Some(i)=> {
                        let (name,t,c)=PROFILES[i];
                        (name, format!("Traffic {t} / crowds {c}. Saves both together. Restore is available until you exit VODKA."))
                    }
                    None=>("Custom","Your densities differ from the presets. {select} previews choices. Confirm to save both.".to_owned()),
                };
                ("Street profile", name.to_owned(), details, "choose")
            }
            Item::Control(r) => {
                let (label, v, w, a) = control_row_view(r);
                (
                    label,
                    edit.map_or(v, |e| control_choice_text(r, e)),
                    a.to_owned(),
                    w,
                )
            }
            Item::Setting(key) => {
                let Some(o) = s.opts.iter().find(|o| o.def.key == key) else {
                    lines.push(("Unavailable", String::new(), ""));
                    continue;
                };
                if n == at {
                    status = super::super::ours_status(o.def);
                }
                let value = o
                    .env
                    .as_ref()
                    .map_or_else(|| o.text(o.wanted), |v| v.0.clone());
                (
                    o.def.label,
                    value,
                    o.def.about.to_owned(),
                    if o.env.is_some() { "fixed" } else { "edit" },
                )
            }
        };
        if n == at {
            help = about;
        }
        let text = if edit.is_some() {
            format!("< {value} >")
        } else {
            value
        };
        lines.push((label, text, when));
    }
    let intro = format!("Vehicle & world    /    {}", seat());
    let rows = lines.into_iter().map(|(l, v, w)| (l.to_owned(), v, w));
    extra_panel(s, &intro, ITEMS.len(), rows, &help, &status);
}
