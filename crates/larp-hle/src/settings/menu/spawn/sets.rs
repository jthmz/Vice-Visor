//! Specific, previewable combinations of existing clock, weather, prop and
//! garage requests. Nothing is submitted until the second confirmation.
use super::*;
use visor::Request;

pub(super) const DIRECTOR: u32 = 600;
pub(super) const WILDCARD: u32 = 601;
pub(super) const BUILDER: u32 = 602;
const SHOTS: &[&str] = &[
    "After hours",
    "Golden causeway",
    "Milk glass",
    "Rain check",
    "Last light",
    "High noon",
];
// Local hour, weather index, matching Midnight Customs build.
const LIGHTS: [(u64, u64, usize); SHOTS.len()] = [
    (1, 2, 0),
    (18, 1, 2),
    (6, 4, 9),
    (23, 5, 7),
    (19, 3, 10),
    (12, 1, 5),
];
const SETS: &[&str] = &[
    "Beach break",
    "Last flight",
    "Closing time",
    "My pinned props",
];
const PROPS: [[&str; 3]; 3] = [
    [
        "prop_am_coolbox_01a",
        "prop_am_beachball_01a",
        "prop_am_boogie_board_01a",
    ],
    [
        "prop_am_luggage_01a",
        "prop_am_bag_laptop_01a",
        "prop_am_flightcase_01a",
    ],
    [
        "prop_am_bench_01a",
        "prop_am_sign_cardboard_01a",
        "prop_am_sign_exit_01a",
    ],
];
const PINS: &str = "Pin three props with F or Y in Spawn > Props. The first three pinned props fill the left, front and right spots.";

pub(super) fn rows() -> [Item; 3] {
    [
        choice(
            "Vice Director",
            DIRECTOR,
            SHOTS,
            "Pick a light and weather setup. Review the exact hour and sky before applying it. Your camera stays in your hands.",
        ),
        choice(
            "Wildcard",
            WILDCARD,
            SHOTS,
            "Roll a surprise shoot with a matching Midnight Customs ride. Preview first, then confirm or cancel. Allow 8 m ahead.",
        ),
        choice(
            "World Builder",
            BUILDER,
            SETS,
            "Stage three props on open ground. Choose a set or your first three pinned props. The game manages their cleanup.",
        ),
    ]
}

fn props(b: &Browser, pick: usize) -> Result<[Model; 3], &'static str> {
    if pick == PROPS.len() {
        let mut pins = b.saved.iter().copied().filter(|m| m.kind == 3);
        return Ok([
            pins.next().ok_or(PINS)?,
            pins.next().ok_or(PINS)?,
            pins.next().ok_or(PINS)?,
        ]);
    }
    let [a, b, c] = *PROPS.get(pick).ok_or("Unknown prop set.")?;
    let prop = |code| {
        MODELS
            .iter()
            .copied()
            .find(|m| m.kind == 3 && m.code == code)
            .ok_or("Missing catalog prop.")
    };
    Ok([prop(a)?, prop(b)?, prop(c)?])
}

pub(super) fn help(b: &Browser, op: u32, pick: usize) -> String {
    if op == BUILDER {
        return match props(b, pick) {
            Ok([l, f, r]) => format!(
                "Left / {}. Ahead / {}. Right / {}. Stand still with 5 m clear on each side. No undo.",
                l.name, f.name, r.name
            ),
            Err(reason) => reason.into(),
        };
    }
    let (hour, sky, index) = LIGHTS[pick];
    let time = format!("{hour:02}:00 / {}", WEATHER[sky as usize]);
    if op == WILDCARD
        && let Some((model, _)) = garage::custom(index)
    {
        format!(
            "{time} / {} with a 5x tune, 8 m ahead. Stand on foot. Clock and weather change first, even if the ride fails.",
            model.name
        )
    } else {
        format!(
            "{time}. The clock keeps running. Use Weather > Automatic to let the story choose the sky again."
        )
    }
}

pub(super) fn apply(b: &Browser, op: u32, pick: usize) -> Result<(), &'static str> {
    if op == BUILDER {
        let models = props(b, pick)?;
        return visor::submit_three(
            std::array::from_fn(|i| Request {
                op: 3,
                value: models[i].key,
                flags: [1, 0, 2][i],
                ..Request::default()
            }),
            SETS[pick],
        );
    }
    let &(hour, sky, index) = LIGHTS.get(pick).ok_or("Unknown scene.")?;
    if op == DIRECTOR {
        return visor::submit_pair((20, hour), (21, sky), SHOTS[pick]);
    }
    let (model, style) = garage::custom(index).ok_or("Unknown Customs build.")?;
    visor::submit_three(
        [
            Request {
                op: 20,
                value: hour,
                ..Request::default()
            },
            Request {
                op: 21,
                value: sky,
                ..Request::default()
            },
            Request {
                op: 1,
                value: model.key,
                flags: 4,
                reserved: style,
                ..Request::default()
            },
        ],
        model.name,
    )
}

#[test]
fn previews_resolve_only_valid_sets_and_the_first_three_pinned_props() {
    let mut b = Browser::default();
    for (i, &(hour, sky, index)) in LIGHTS.iter().enumerate() {
        assert!(hour < 24 && (1..WEATHER.len()).contains(&(sky as usize)));
        // Never roll Max thunderstorm without the Weather page's flash warning.
        assert_ne!(sky as usize, trips::MAX_THUNDERSTORM);
        let (model, style) = garage::custom(index).unwrap();
        assert_eq!(model.kind, 1);
        assert_ne!(style, 0);
        assert!(help(&b, WILDCARD, i).contains(model.name));
    }
    for i in 0..PROPS.len() {
        assert!(props(&b, i).unwrap().iter().all(|m| m.kind == 3));
    }
    b.saved.push(garage::custom(0).unwrap().0);
    assert_eq!(props(&b, 3), Err(PINS));
    let trio = props(&b, 1).unwrap();
    b.saved.extend(trio);
    b.saved.extend(props(&b, 0).unwrap());
    assert_eq!(props(&b, 3), Ok(trio));
}
