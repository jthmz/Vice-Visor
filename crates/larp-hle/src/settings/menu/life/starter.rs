//! A suggestion for a first visit, never an address in a deed. The only
//! way to record a threshold remains a live, on-foot tour in walk.rs.
use super::*;
use std::time::{Duration, Instant};

// One observed pavement exit. The opening may be blocked in a different
// game state. Do not synthesize interior flags or use a stored room point.
const STREET: Point = [-466.72, 1232.15, 3.91];
const LIMIT: Duration = Duration::from_secs(15 * 60);
const POLL: Duration = Duration::from_millis(250);
const BEARINGS: [&str; 8] = [
    "Starter address   /   Head north",
    "Starter address   /   Head northeast",
    "Starter address   /   Head east",
    "Starter address   /   Head southeast",
    "Starter address   /   Head south",
    "Starter address   /   Head southwest",
    "Starter address   /   Head west",
    "Starter address   /   Head northwest",
];

// The door bearing points over water at this one waterfront. These are
// observed road samples, east to west. Use them only to suggest the next
// landmark. Neither the player nor the target street point ever moves.
const RAMP: Point = [40., 1129., 3.];
const EXIT: Point = [-290., 1016., 2.1];
const CROSSING: [Point; 7] = [
    [180., 1166., 2.8], RAMP, [-22., 1108., 5.7], [-75., 1087., 8.6],
    [-128., 1070., 8.1], [-215., 1037., 4.5], EXIT,
];

// Observed outdoor references for the read-only World directory. Never
// offer the interior point or assume this route is open on another save.
pub(in crate::settings::menu) const STREET_GUIDE: [(&str, [f32; 3], &str); 4] = [
    ("Waterfront approach", CROSSING[0], "Find the road north of the waterfront, then head west to Rivo Bridge."),
    ("Rivo Bridge east ramp", RAMP, "Follow the sidewalk beside the green bike lane west. Wait if the barriers are down."),
    ("Rivo Bridge west exit", EXIT, "Stay on the crossing to the west exit before turning toward Vice City Heights."),
    ("Vice City Heights entrance", STREET, "Look for glass doors by the green dumpster. Check access on foot before a home tour."),
];

struct Leg {
    tip: &'static str,
    landmark: &'static str,
    metres: f32,
}

// The car can report an unknown room. Match both the road strip and its
// height so the guide doesn't mistake someone below the bridge for a rider.
fn bridge(pos: Point, indoor: Option<bool>) -> Option<Leg> {
    if indoor == Some(true) { return None; }
    let [x, y, z] = pos;
    let pair = CROSSING.windows(2).find(|p| (p[1][0]..=p[0][0]).contains(&x))?;
    let (a, b) = (pair[0], pair[1]);
    let t = (x - a[0]) / (b[0] - a[0]);
    let north = a[1] + (b[1] - a[1]) * t - y;
    let height = a[2] + (b[2] - a[2]) * t;
    if z < 0.8 || (z - height).abs() > 2.4 { return None; }

    // The small strip south of the eastern approach includes the waterfront
    // start. Reach the road first. Once there, stay on the westbound road.
    if x >= 90. && north > 23. && north <= 60. {
        let tip = if north > 40. {
            "Bridge access   /   Road 40-60 m north, then west"
        } else {
            "Bridge access   /   Road 20-40 m north, then west"
        };
        return Some(Leg { tip, landmark: "Road", metres: north });
    }
    if north < -17. || north > (if x > RAMP[0] { 23. } else { 17. }) {
        return None;
    }
    if x > RAMP[0] + 10. {
        return Some(Leg {
            tip: "To the bridge   /   Follow the westbound road",
            landmark: "Ramp", metres: range(pos, RAMP),
        });
    }
    let metres = range(pos, EXIT);
    let tip = if metres > 150. {
        "Bridge   /   Follow the crossing west"
    } else if metres > 50. {
        "Bridge   /   Stay west   /   Exit within 150 m"
    } else {
        "Bridge   /   Stay west   /   Exit within 50 m"
    };
    Some(Leg { tip, landmark: "Exit", metres })
}

pub(super) struct Guide {
    poll: Instant,
    until: Instant,
    pub(super) hint: &'static str,
}

fn site(loc: Location) -> Location {
    loc.filter(|(p, mode, _)| {
        (1..=3).contains(mode) && p.iter().all(|v| v.is_finite() && v.abs() <= 100_000.)
    })
}

// None also covers missing room data. Even at exactly the suggested
// coordinate a passenger or a driver cannot start a walkthrough.
fn ready(loc: Location) -> Option<bool> {
    let (pos, 1, indoor) = site(loc)? else { return None };
    if range(pos, STREET) > 3. || (pos[2] - STREET[2]).abs() > 1.5 {
        return None;
    }
    indoor
}

pub(super) fn hint(loc: Location) -> &'static str {
    let Some((pos, mode, indoor)) = site(loc) else {
        return "Starter address   /   Waiting for your location";
    };
    let metres = range(pos, STREET);
    if metres <= HOME_RADIUS && mode != 1 {
        return "Starter address nearby   /   Park and continue on foot";
    }
    if metres <= 3. {
        if pos[2] > STREET[2] + 1.5 {
            return "Starter address   /   Return to street level below";
        }
        if pos[2] < STREET[2] - 1.5 {
            return "Starter address   /   Return to street level above";
        }
        return if ready(loc).is_some() {
            "Homes > Starter address   /   Select to tour for free"
        } else {
            "Near the suggested door   /   Waiting for room data"
        };
    }
    if let Some(leg) = bridge(pos, indoor) { return leg.tip; }
    BEARINGS[compass_index(pos, STREET)]
}

fn distance(loc: Location) -> String {
    match site(loc) {
        None => "Locating".into(),
        Some((pos, _, _)) if range(pos, STREET) < 1. => "<1 m".into(),
        Some((pos, _, indoor)) => match bridge(pos, indoor) {
            Some(leg) => format!("{} {} m", leg.landmark, leg.metres.ceil().max(1.)),
            None => heading(pos, STREET),
        },
    }
}

pub(super) fn sign(loc: Location) -> (&'static str, String) {
    match ready(loc) {
        Some(true) => ("inside", "Free tour / Sunset Courts".into()),
        Some(false) => ("outside", "Free tour / Sunset Courts".into()),
        None => ("starter", format!("Free guide / {}", distance(loc))),
    }
}

pub(super) fn row(loc: Location, active: bool) -> Line {
    let (tag, action, help) = match ready(loc) {
        Some(true) => ("walk", "Tour free", "Select to tour Sunset Courts for free. Walk outside and back in within five minutes. Buying later is optional. Back cancels guidance."),
        Some(false) => ("walk", "Tour free", "Look west for a possible entrance. Select for a free Sunset Courts tour. Walk in, out and back in within five minutes. Back cancels guidance."),
        None if active => ("stop", "Stop", "Close the menu to follow the compass. Select again or press Back to stop. If this door is locked, try another door with any price tier."),
        None => ("guide", "Guide", "Free 15-minute compass guide. At the waterfront, distances point to the road, ramp or exit. Follow open paths. Return on foot at the door to tour."),
    };
    Line("Starter address", format!("{} / {action}", distance(loc)), tag, help.into(), Pick::Starter)
}

impl Life {
    pub(super) fn offers_starter(&self) -> bool {
        self.life_story && !self.locked && self.tour.is_none() && self.guide.is_none()
            && self.player().homes.iter().all(Option::is_none)
    }

    pub(super) fn starter_row(&self, at: usize) -> bool {
        at == HOMES.len() && self.offers_starter()
    }

    pub(super) fn track_starter(
        &mut self, now: Instant, observe: impl FnOnce() -> Option<(Instant, visor::LifeSite)>,
    ) {
        if !self.offers_starter() || self.starter.as_ref().is_some_and(|g| now >= g.until) {
            self.starter = None;
            return;
        }
        let Some(g) = &mut self.starter else { return };
        if now >= g.poll {
            g.poll = now + POLL;
            let loc = observe()
                .filter(|(sent, _)| *sent <= now && now.duration_since(*sent) <= Duration::from_millis(1500))
                .map(|(_, loc)| loc);
            g.hint = hint(loc);
        }
    }
}

pub(super) fn select(s: &mut State, loc: Location) {
    let l = &mut s.menu.life;
    if !l.offers_starter() || l.busy() {
        return;
    }
    // Recompute from the current menu observation, never from the HUD.
    if ready(loc).is_some() {
        if let Err(why) = l.review(0, loc) {
            s.menu.note = Some(why.into());
            return;
        }
        s.menu.cursor[LIFE] = 0;
        s.menu.top[LIFE] = 0;
    } else if l.starter.take().is_some() {
        s.menu.note = Some("Starter guide stopped. No charge.".into());
        return;
    } else {
        let now = Instant::now();
        l.starter = Some(Guide { poll: now, until: now + LIMIT, hint: hint(loc) });
    }
    close_with(s, CONFIRM);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn street_side_requires_ground_floor_on_foot_and_an_actual_site_reading() {
        let [x, y, z] = STREET;
        let at = |dx: f32, dz: f32, mode, site| Some(([x + dx, y, z + dz], mode, site));
        let road = at(-250., 0., 2, None);
        assert_eq!(hint(road), BEARINGS[2]);
        assert_eq!(row(road, false).1, "250 m E / Guide");
        assert_eq!(sign(road).0, "starter");
        assert!(hint(at(20., 0., 2, None)).contains("Park"));
        assert!(hint(at(0., 1.6, 1, Some(false))).contains("below"));
        assert!(hint(at(0., -1.6, 1, Some(false))).contains("above"));
        assert!(hint(at(0., 0., 1, None)).contains("room data"));
        for loc in [
            None, at(0., 0., 1, None), at(0., 0., 2, Some(false)),
            at(0., 0., 3, Some(true)), at(0., 1.6, 1, Some(true)),
            at(0., -1.6, 1, Some(false)), at(3.01, 0., 1, Some(true)),
            at(f32::NAN, 0., 1, Some(true)), at(0., f32::INFINITY, 1, Some(false)),
        ] {
            assert_eq!(ready(loc), None);
            assert_ne!(row(loc, true).2, "walk");
        }
        assert_eq!(ready(at(3., 1.49, 1, Some(false))), Some(false));
        let inside = Some(([-469.32, 1232.1, 3.92], 1, Some(true)));
        assert_eq!(ready(inside), Some(true));
        assert_eq!(sign(inside).0, "inside");
        assert!(row(inside, true).1.ends_with("Tour free"));
        for tip in BEARINGS { assert!(tip.len() <= 66); }
    }

    #[test]
    fn waterfront_guides_to_road_then_crossing_without_starting_a_tour() {
        let start = Some(([141.49, 1106.26, 2.41], 1, Some(false)));
        assert!(hint(start).contains("north, then west"));
        assert_eq!(row(start, false).1, "Road 50 m / Guide");
        assert_eq!(sign(start).1, "Free guide / Road 50 m");
        let now = Instant::now();
        let mut life = Life { life_story: true, ..Life::default() };
        let before = life.book.clone();
        life.starter = Some(Guide { poll: now, until: now + LIMIT, hint: hint(start) });
        // A car reports a position without an interior reading. Include
        // observations in both lanes and on the rising and falling deck.
        for (i, (pos, landmark, cue)) in [
            ([141., 1120., 2.4], "Road", "20-40 m north"),
            ([142., 1157., 2.8], "Ramp", "westbound"),
            ([103., 1130., 3.8], "Ramp", "westbound"),
            ([33., 1124., 3.4], "Exit", "crossing west"),
            ([-99., 1074., 8.4], "Exit", "crossing west"),
            ([-186., 1050., 5.9], "Exit", "within 150 m"),
            ([-274., 1022., 2.4], "Exit", "within 50 m"),
        ].into_iter().enumerate() {
            let t = now + POLL * i as u32;
            life.track_starter(t, || Some((t, (pos, 2, None))));
            let tip = life.walk_hint().unwrap();
            assert!(tip.contains(cue) && tip.len() <= 66);
            let loc = Some((pos, 2, None));
            assert_eq!(hint(loc), tip);
            assert!(distance(loc).starts_with(landmark));
            assert!(row(loc, true).1.len() <= 25 && sign(loc).1.len() <= 25);
            assert_eq!(ready(loc), None);
        }
        assert_eq!(life.starter.as_ref().unwrap().until, now + LIMIT);
        assert_eq!(life.book, before);
        assert!(life.tour.is_none() && life.pending.is_none());
    }

    #[test]
    fn crossing_cannot_redirect_other_shores_interiors_or_the_real_door() {
        for (p, indoor) in [
            ([-299., 1013., 2.], None), // past the west exit
            ([201., 1171., 2.4], None),
            ([141., 1250., 3.], Some(false)),
            ([141., 1106., 2.4], Some(true)),
            ([-99., 1074., 2.], None), // below the deck
            ([-99., 1074., 28.], None),
            ([-99., 1042., 8.4], None),
        ] {
            let loc = Some((p, 1, indoor));
            assert_eq!(hint(loc), BEARINGS[compass_index(p, STREET)]);
            assert_eq!(distance(loc), heading(p, STREET));
        }
        assert!(hint(Some((STREET, 1, Some(false)))).contains("tour for free"));
    }

    #[test]
    fn optional_guide_skips_off_or_expired_polls_and_ignores_stale_arrivals() {
        let now = Instant::now();
        let mut l = Life { life_story: true, ..Life::default() };
        let before = l.book.clone();
        l.track_starter(now, || panic!("off"));
        l.starter = Some(Guide { poll: now, until: now + LIMIT, hint: "" });
        let at = (STREET, 1, Some(false));
        l.track_starter(now, || Some((now, at)));
        assert!(l.walk_hint().unwrap().contains("tour for free"));
        assert!(!l.looking_for_door() && l.tour.is_none() && l.pending.is_none());
        l.track_starter(now + POLL / 2, || panic!("too early"));
        l.track_starter(now + Duration::from_secs(2), || Some((now, at)));
        assert!(l.walk_hint().unwrap().contains("Waiting"));
        l.track_starter(now + LIMIT, || panic!("expired"));
        assert!(l.walk_hint().is_none() && l.starter.is_none() && l.tour.is_none());
        assert_eq!(l.book, before);
    }
}
