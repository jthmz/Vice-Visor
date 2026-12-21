//! Story-only travel. The plugin resolves every destination itself. No
//! coordinates, handles or addresses cross the menu request boundary.
use super::{Action, Item};

pub(super) const OP: u32 = 55;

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
            (0, 0) => "Objective / waypoint".into(),
            (0, _) => format!("Route / {count} of 8"),
            _ => format!("{} / {count} of 8", auto_label(auto)),
        },
        help: "From Map waypoint, press Up once for Next objective or twice for Current objective. Stand still outdoors on foot in free roam. End bike trials first.",
        action: Action::Teleport,
    }
}

pub(super) fn items() -> Vec<Item> {
    let (auto, count) = super::visor::travel_status();
    rows(auto, count)
}

// Row indices are the plugin's command numbers, even when a mode is off
// or the queue is empty. Never hide a row based on the live status.
fn rows(auto: u32, count: u32) -> Vec<Item> {
    vec![
        Item {
            name: "Map waypoint",
            value: "Nearby safe ground".into(),
            help: "Set your own marker on an open street and close the map. For the game's GPS route, press Up twice for Current objective. Up once arms a different route after confirmation.",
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
            name: "Current objective",
            value: "Active GPS route".into(),
            help: "Go near the end of the active objective route. Stop outdoors on foot first. A map icon alone has no route. Your personal waypoint stays separate.",
            action: Action::Option(OP, &["Go to objective?"]),
        },
        Item {
            name: "Next objective",
            value: if auto == 3 { "Armed / 2 min limit" } else { "Once / 2 min limit" }.into(),
            help: "Confirm in outdoor free roam on foot. Stand still for 1 sec when a new GPS route appears. One try in 2 min. Stop auto jump or open the map to cancel. Avoid missions.",
            action: Action::Option(OP, &["Arm next objective?"]),
        },
    ]
}

#[test]
fn teleport_rows_match_the_story_commands_and_fit_the_panel() {
    let expected = [
        "Map waypoint", "Return", "Mark this spot", "Go to my pin",
        "Jump on next marker", "Every new marker", "Stop auto jump",
        "Queue map stop", "Next stop", "Clear stops", "Mark jump run-up", "Go to run-up",
        "Teleport forward", "Return to start", "Current objective", "Next objective",
    ];
    // Keep the numeric command contract in sync with teleport.hpp. In
    // particular, neither row that saves a position may move the player.
    assert_eq!(OP, 55);
    for auto in 0..=3 {
        for count in 0..=8 {
            let page = rows(auto, count);
            assert_eq!(page.len(), expected.len());
            for (row, name) in page.iter().zip(expected) {
                assert_eq!(row.name, name);
                assert!(row.name.len() <= 31 && row.value.len() <= 25);
                assert!(super::wrap(row.help, 74).len() <= 3);
                let Action::Option(OP, options) = row.action else { panic!("Missing teleport review") };
                assert_eq!(options.len(), 1);
                assert!(options[0].len() <= 21);
            }
            assert_eq!(page[4].value.starts_with("Armed"), auto == 1);
            assert_eq!(page[5].value.starts_with("On"), auto == 2);
            assert_eq!(page[6].value, ["Off", "Next marker", "Every marker", "Next objective"][auto as usize]);
            assert_eq!(page[15].value.starts_with("Armed"), auto == 3);
            assert_eq!(page[7].value.starts_with("Full"), count == 8);
            assert_eq!(page[8].value == "Queue empty", count == 0);
            assert_eq!(page[9].value == "Queue empty", count == 0);
        }
    }
}
