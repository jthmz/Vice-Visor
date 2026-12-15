//! Story-only travel. The plugin resolves every destination itself. No
//! coordinates, handles or addresses cross the menu request boundary.
use super::{Action, Item};

pub(super) const OP: u32 = 55;

pub(super) fn entry() -> Item {
    Item {
        name: "Teleport",
        value: "Map / return / pin".into(),
        help: "Jump to a map waypoint, retrace your last jump or mark a favorite spot. Stand still outside on foot in free roam. Stay out of missions.",
        action: Action::Teleport,
    }
}

// Row indices are the plugin's Waypoint, Return, Mark and Visit operations.
pub(super) fn items() -> Vec<Item> {
    vec![
        Item {
            name: "Map waypoint",
            value: "Nearby safe ground".into(),
            help: "Set a waypoint on an open street and close the map first. The game must find clear, dry ground near the pin. Vehicles stay behind.",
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
    ]
}

#[test]
fn teleport_rows_match_the_story_commands_and_fit_the_panel() {
    let rows = items();
    // Keep the numeric command contract in sync with teleport.hpp. In
    // particular, the row that promises to save a pin must never move anyone.
    assert_eq!(OP, 55);
    assert_eq!(rows.len(), 4);
    for (row, expected) in rows.iter().zip(["Map waypoint", "Return", "Mark this spot", "Go to my pin"]) {
        assert_eq!(row.name, expected);
        assert!(row.name.len() <= 31 && row.value.len() <= 25);
        assert!(super::wrap(row.help, 74).len() <= 3);
        let Action::Option(OP, options) = row.action else { panic!("Missing teleport review") };
        assert_eq!(options.len(), 1);
        assert!(options[0].len() <= 21);
    }
}
