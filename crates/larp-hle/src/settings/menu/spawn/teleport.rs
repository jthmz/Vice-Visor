//! Story-only travel. The plugin resolves every destination itself. No
//! coordinates, handles or addresses cross the menu request boundary.
use super::{Action, Item};
use super::visor::ObjectiveGps;

mod places;
pub(in crate::settings::menu) use places::{guide_reading, house_leads, landmark_index};
pub(super) use places::Places;

pub(super) const OP: u32 = 55;
pub(super) const LOCATION: usize = 4;

// The read-only row has no wire command. Never shift the commands sent
// to a matching plugin or let the inspector arm an automatic jump.
pub(super) fn command(row: usize) -> Option<u64> {
    // Keep Current and Next objective at Up twice / once from the top.
    // The fixed landmarks use new commands, even on older plugins.
    match row {
        0..=3 => Some(row as u64),
        LOCATION => None,
        5..=14 => Some((row - 1) as u64),
        15..=32 => Some((row + 1) as u64),
        33 => Some(14),
        34 => Some(15),
        _ => None,
    }
}

fn location(sample: Option<super::visor::LifeSite>) -> Item {
    // life_site drops disconnected samples and readings older than two seconds.
    // Heading isn't in the report. Never infer it from movement or a pin.
    let (value, help) = match sample {
        Some((xyz, mode @ 1..=3, inside))
            if xyz.iter().all(|v| v.is_finite() && v.abs() <= 100_000.0) =>
        {
            let [x, y, z] = xyz.map(|v| if v.abs() < 0.05 { 0.0 } else { v });
            let mut value = format!("{x:.1}, {y:.1}, {z:.1}");
            if value.len() > 25 {
                // Even three signed six-digit values fit without clipping.
                let [x, y, z] = xyz.map(|v| v.round() as i32);
                value = format!("{x}, {y}, {z}");
            }
            let help = match (mode, inside) {
                // The host can display a valid flight sample at a height
                // that teleport.hpp deliberately excludes from travel.
                _ if x.abs() >= 100_000.0 || y.abs() >= 100_000.0 || z.abs() >= 2_000.0 =>
                    "X, Y, Z in meters. This position is outside teleport limits. Return to open ground before marking a spot.",
                (1, Some(false)) => "X, Y, Z in meters. On foot outdoors. This is a live reading only. Use Mark this spot to save a pin.",
                (1, Some(true)) => "X, Y, Z in meters. Indoors on foot. Go outside before marking a spot or teleporting.",
                (1, None) => "X, Y, Z in meters. On foot. Outside status is unconfirmed. A reading alone cannot establish a safe landing.",
                (2, _) => "X, Y, Z in meters. Driving. Stop and get out on foot before marking a spot or teleporting.",
                _ => "X, Y, Z in meters. Get on foot outdoors to mark a spot or teleport. This reading never moves you.",
            };
            (value, help)
        }
        _ => (
            "Waiting for location".into(),
            "No fresh reading. Return to story mode with the matching plugin. The display drops readings older than two seconds.",
        ),
    };
    Item { name: "Current location", value, help, action: Action::Unavailable }
}

fn auto_label(auto: u32) -> &'static str {
    match auto {
        1 => "Next marker",
        2 => "Every marker",
        3 => "Next objective",
        _ => "Off",
    }
}

pub(super) fn entry() -> Item {
    let (auto, count) = super::visor::travel_status();
    Item {
        name: "Teleport",
        value: match (auto, count) {
            (0, 0) => match super::visor::objective_gps() {
                Some(ObjectiveGps::Found(m)) => format!("Objective / {m} m"),
                Some(ObjectiveGps::Vehicle(m)) => format!("Driving / {m} m"),
                Some(ObjectiveGps::Absent) => "Waypoint / no game GPS".into(),
                _ => "Objective / waypoint".into(),
            },
            (0, _) => format!("Route / {count} of 8"),
            _ => format!("{} / {count} of 8", auto_label(auto)),
        },
        help: "From Map waypoint, press D-pad Up twice for Current objective or once for Next objective. Stand still on foot outdoors. End bike trials first.",
        action: Action::Teleport,
    }
}

pub(super) fn items() -> Vec<Item> {
    let (auto, count) = super::visor::travel_status();
    let gps = if auto == 0 { super::visor::objective_gps() } else { None };
    rows(auto, count, super::visor::life_site(), gps)
}

fn current_objective(auto: u32, gps: Option<ObjectiveGps>) -> Item {
    use ObjectiveGps::*;
    let (value, help) = match (auto, gps) {
        (3, _) => ("Next objective armed".into(), "Use Stop auto jump before choosing the current destination."),
        (_, Some(Found(m))) => (format!("Game GPS / {m} m"), "Straight-line distance to the game route end. Stand still outdoors on foot. Confirm twice to try a nearby path. A jump does not finish a task."),
        (_, Some(Vehicle(m))) => (format!("Driving / {m} m"), "Straight-line distance while parked. If the task needs this vehicle, drive the route. Only a route that stays active on foot can jump."),
        (_, Some(Absent)) => ("No game GPS route".into(), "If the task says to get in a car, follow the route in that car. For your own pin, press Down twice and use Map waypoint."),
        (_, Some(Pending)) => ("GPS calculating".into(), "Wait for the game to finish drawing the route, then check its distance before confirming."),
        (_, Some(Hidden)) => ("GPS route hidden".into(), "Wait for the game to show its route. A hidden route cannot be used for travel."),
        (_, Some(Incomplete)) => ("GPS route incomplete".into(), "Wait for a complete, readable game route. Your own map marker stays separate."),
        (_, Some(NoLevel)) => ("GPS level unknown".into(), "The route has no usable height. Travel stays blocked to avoid a different street or bridge deck."),
        (_, Some(OnFoot)) => ("Vehicle / park to check".into(), "Stop to check the route. If the game needs this vehicle, keep driving. Jumps only work on foot and leave vehicles behind."),
        (_, Some(Unavailable)) => ("GPS check unavailable".into(), "Return to regular story gameplay, end bike trials and wait for the normal camera before checking the route."),
        _ => ("Check game GPS".into(), "Use the game's active route on foot outdoors. Choose Map waypoint for a destination you set yourself. Confirm twice to try a jump."),
    };
    Item { name: "Current objective", value, help, action: Action::Option(OP, &["Go to objective?"]) }
}

// Keep every row in place, including when there is no current location.
fn rows(auto: u32, count: u32, sample: Option<super::visor::LifeSite>, gps: Option<ObjectiveGps>) -> Vec<Item> {
    let mut page = vec![
        Item {
            name: "Map waypoint",
            value: "Nearby safe ground".into(),
            help: "For a destination you set on the map, confirm here. For the game's GPS route, press D-pad Up twice for Current objective or once for Next objective.",
            action: Action::Option(OP, &["Go to waypoint?"]),
        },
        Item {
            name: "Return",
            value: "Last departure".into(),
            help: "Revisit the place you left on your last confirmed jump. Return again to switch between the two spots. Only for this character and session.",
            action: Action::Option(OP, &["Go back?"]),
        },
        Item {
            name: "Mark this spot",
            value: "Session pin".into(),
            help: "Remember the outdoor spot where you are standing. Replaces your last pin without moving you. Changing character or reloading clears the pin.",
            action: Action::Option(OP, &["Save or replace pin?"]),
        },
        Item {
            name: "Go to my pin",
            value: "Session pin".into(),
            help: "Visit the spot you marked here. This leaves the game's map waypoint alone. Stand still in outdoor free roam before confirming.",
            action: Action::Option(OP, &["Go to saved pin?"]),
        },
        location(sample),
        Item {
            name: "Jump on next marker",
            value: if auto == 1 { "Armed / 2 min limit" } else { "Once / 2 min limit" }.into(),
            help: "Confirm, put a new map marker on your objective and close the map. One jump within 2 minutes. The current marker is ignored. On foot in outdoor free roam only.",
            action: Action::Option(OP, &["Arm next marker?"]),
        },
        Item {
            name: "Every new marker",
            value: if auto == 2 { "On / every marker" } else { "Off" }.into(),
            help: "Jump each time you set a new marker and close the map. Outdoor free roam on foot only. Stop before missions or bike trials. Loading or switching characters turns it off.",
            action: Action::Option(OP, &["Arm every marker?"]),
        },
        Item {
            name: "Stop auto jump",
            value: auto_label(auto).into(),
            help: "Cancel Next objective or automatic marker jumps. Your map marker, saved pin, Return point and queued stops stay in place.",
            action: Action::Option(OP, &["Turn auto jump off?"]),
        },
        Item {
            name: "Queue map stop",
            value: if count == 8 { "Full / 8 of 8".into() } else { format!("{count} of 8 saved") },
            help: "Turn off auto jump first. Mark an objective on the map, close it and select this to add a stop without moving. Repeat in travel order for up to 8 stops this session.",
            action: Action::Option(OP, &["Add current marker?"]),
        },
        Item {
            name: "Next stop",
            value: match count {
                0 => "Queue empty".into(),
                1 => "Last stop".into(),
                _ => format!("{count} stops left"),
            },
            help: "Visit the first stop you queued. Arriving or already being there removes that stop. If no landing is clear, the stop stays first in line.",
            action: Action::Option(OP, &["Go to next stop?"]),
        },
        Item {
            name: "Clear stops",
            value: match count {
                0 => "Queue empty".into(),
                1 => "1 stop".into(),
                _ => format!("{count} stops"),
            },
            help: "Remove every queued stop for this session. Keep your saved pin, jump run-up and Return point.",
            action: Action::Option(OP, &["Clear all stops?"]),
        },
        Item {
            name: "Mark jump run-up",
            value: "Position and facing".into(),
            help: "Stand still on foot, facing the jump. Save this start separately from your pin. Switching characters or reloading clears it.",
            action: Action::Option(OP, &["Set new run-up?"]),
        },
        Item {
            name: "Go to run-up",
            value: "This session".into(),
            help: "Return to your start on foot, then spawn a bike. Try Farmers Walk from the Mala Fruit Farm sign. Ride SSE about 390 m, under the viaduct and up the next rise.",
            action: Action::Option(OP, &["Go to saved run-up?"]),
        },
        Item {
            name: "Teleport forward",
            value: "8 m / on foot".into(),
            help: "Face clear, dry ground 8 m ahead and stand still. Traffic lanes and blocked landings cancel the jump. Your map marker and queued stops stay in place.",
            action: Action::Option(OP, &["Jump 8 m ahead?"]),
        },
        Item {
            name: "Return to start",
            value: "First departure".into(),
            help: "Go back to where you started your first jump this session, even after several stops. Use Return to undo the trip back. Reloading or changing characters clears both points.",
            action: Action::Option(OP, &["Return to start?"]),
        },
        Item {
            name: "Save Home pin",
            value: "This character only".into(),
            help: "Stand still outside your front door. Confirm to replace only your Home pin. Switching characters or loading clears all pins.",
            action: Action::Option(OP, &["Replace Home pin?"]),
        },
        Item {
            name: "Go to Home pin",
            value: "This session only".into(),
            help: "Visit your Home pin on foot. The plugin checks the ground again. Choose Return to come back. Vehicles stay behind.",
            action: Action::Option(OP, &["Go to Home pin?"]),
        },
        Item {
            name: "Save Meetup pin",
            value: "This character only".into(),
            help: "Stand still outdoors where you want to meet up. Confirm to replace only your Meetup pin. Switching characters or loading clears all pins.",
            action: Action::Option(OP, &["Replace Meetup pin?"]),
        },
        Item {
            name: "Go to Meetup pin",
            value: "This session only".into(),
            help: "Visit your Meetup pin on foot. The plugin checks the ground again. Choose Return to come back. Vehicles stay behind.",
            action: Action::Option(OP, &["Go to Meetup pin?"]),
        },
        Item {
            name: "Save Stunt pin",
            value: "This character only".into(),
            help: "Stand still outdoors near your next stunt. Confirm to replace only your Stunt pin. Switching characters or loading clears all pins.",
            action: Action::Option(OP, &["Replace Stunt pin?"]),
        },
        Item {
            name: "Go to Stunt pin",
            value: "This session only".into(),
            help: "Visit your Stunt pin on foot. The plugin checks the ground again. Choose Return to come back. Vehicles stay behind.",
            action: Action::Option(OP, &["Go to Stunt pin?"]),
        },
        Item {
            name: "Undo last trip",
            value: "Up to 10 departures".into(),
            help: "Retrace one successful trip on foot. Repeat to step farther back. A blocked spot stays in history. Pins, Return and your queued route stay intact.",
            action: Action::Option(OP, &["Undo last trip?"]),
        },
    ];
    page.extend(places::destinations(sample));
    page.extend([
        current_objective(auto, gps),
        Item {
            name: "Next objective",
            value: if auto == 3 { "Armed / 2 min limit" } else { "Once / 2 min limit" }.into(),
            help: "Confirm on foot in outdoor free roam. One try in 2 min for a new GPS destination at least 15 m from the old one. Stand still for 1 sec. Use Stop auto jump or open the map to cancel.",
            action: Action::Option(OP, &["Arm next objective?"]),
        },
    ]);
    page
}

#[test]
fn current_objective_shows_only_the_game_route_and_keeps_the_pad_shortcut() {
    use ObjectiveGps::*;
    for (gps, label) in [
        (None, "Check game GPS"),
        (Some(Unavailable), "GPS check unavailable"),
        (Some(OnFoot), "Vehicle / park to check"),
        (Some(Vehicle(300_000)), "Driving / 300000 m"),
        (Some(Absent), "No game GPS route"),
        (Some(Pending), "GPS calculating"),
        (Some(Hidden), "GPS route hidden"),
        (Some(Incomplete), "GPS route incomplete"),
        (Some(NoLevel), "GPS level unknown"),
        (Some(Found(300_000)), "Game GPS / 300000 m"),
    ] {
        let page = rows(0, 0, None, gps);
        let i = page.len() - 2;
        assert!(page[0].help.contains("D-pad Up twice for Current objective"));
        assert_eq!(page[i].name, "Current objective");
        assert_eq!(page[i].value, label);
        assert!(page[i].value.len() <= 25 && super::wrap(page[i].help, 74).len() <= 3);
        assert_eq!(command(i), Some(14));
        assert!(matches!(page[i].action, Action::Option(OP, _)));
    }
    assert_eq!(current_objective(3, Some(Found(100))).value, "Next objective armed");
}

#[test]
fn teleport_rows_match_the_story_commands_and_fit_the_panel() {
    let expected = [
        "Map waypoint", "Return", "Mark this spot", "Go to my pin",
        "Current location", "Jump on next marker", "Every new marker", "Stop auto jump",
        "Queue map stop", "Next stop", "Clear stops", "Mark jump run-up", "Go to run-up",
        "Teleport forward", "Return to start",
        "Save Home pin", "Go to Home pin", "Save Meetup pin", "Go to Meetup pin",
        "Save Stunt pin", "Go to Stunt pin", "Undo last trip",
        "Waterfront approach", "Rivo Bridge east ramp", "Rivo Bridge west exit",
        "Vice City Heights entrance", "Grand Majestic Aparthotel", "Eden Grove / The Atoll",
        "Sunlite Motel", "Big Day Motel", "Easy Inn Motel", "Plaza Island Motel", "X Hotel",
        "Current objective", "Next objective",
    ];
    // Keep the numeric command contract in sync with teleport.hpp. In
    // particular, no row that saves a position may move the player.
    assert_eq!(OP, 55);
    for auto in 0..=3 {
        for count in 0..=8 {
            let page = rows(auto, count, None, None);
            assert_eq!(page.len(), expected.len());
            let mut wire = (0..14).chain(16..34).chain(14..16);
            for (i, (row, name)) in page.iter().zip(expected).enumerate() {
                assert_eq!(row.name, name);
                assert!(row.name.len() <= 31 && row.value.len() <= 25);
                assert!(super::wrap(row.help, 74).len() <= 3);
                if i == LOCATION {
                    assert_eq!(command(i), None);
                    assert!(matches!(row.action, Action::Unavailable));
                    continue;
                }
                assert_eq!(command(i), wire.next());
                let Action::Option(OP, options) = row.action else { panic!("Missing teleport review") };
                assert_eq!(options.len(), 1);
                assert!(options[0].len() <= 21);
            }
            assert_eq!(wire.next(), None);
            assert_eq!(command(page.len()), None);
            assert_eq!(page[5].value.starts_with("Armed"), auto == 1);
            assert_eq!(page[6].value.starts_with("On"), auto == 2);
            assert_eq!(page[7].value, ["Off", "Next marker", "Every marker", "Next objective"][auto as usize]);
            assert_eq!(page.last().unwrap().value.starts_with("Armed"), auto == 3);
            assert_eq!(page[8].value.starts_with("Full"), count == 8);
            assert_eq!(page[9].value == "Queue empty", count == 0);
            assert_eq!(page[10].value == "Queue empty", count == 0);
        }
    }
}

#[test]
fn location_is_read_only_and_only_shows_the_current_sample() {
    for (mode, site, phrase) in [
        (1, Some(false), "On foot outdoors"),
        (1, Some(true), "Indoors"),
        (1, None, "unconfirmed"),
        (2, None, "Driving"),
        (3, None, "Get on foot"),
    ] {
        let row = location(Some(([-0.01, 832.24, -41.6], mode, site)));
        assert_eq!(row.value, "0.0, 832.2, -41.6");
        assert!(row.help.contains(phrase));
        assert!(super::wrap(row.help, 74).len() <= 3);
        assert!(matches!(row.action, Action::Unavailable));
    }
    let row = location(Some(([-100_000.0; 3], 1, None)));
    assert_eq!(row.value, "-100000, -100000, -100000");
    assert_eq!(row.value.len(), 25);
    assert!(row.help.contains("outside teleport limits"));
    assert!(location(Some(([100.0, 200.0, 2000.0], 2, None))).help.contains("outside teleport limits"));
    for bad in [
        None, Some(([0.0; 3], 0, None)), Some(([0.0; 3], 4, None)),
        Some(([0.0, f32::NAN, 0.0], 1, None)),
        Some(([f32::INFINITY, 0.0, 0.0], 1, None)),
        Some(([0.0, 0.0, -100_001.0], 2, None)),
    ] {
        let page = rows(3, 8, bad, None);
        assert_eq!(page[LOCATION].value, "Waiting for location");
        assert!(matches!(page[LOCATION].action, Action::Unavailable));
        assert_eq!(page[page.len() - 2].name, "Current objective");
        assert_eq!(page.last().unwrap().name, "Next objective");
    }
}
