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
    let Some((pos, mode, _)) = site(loc) else {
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
    BEARINGS[compass_index(pos, STREET)]
}

fn distance(loc: Location) -> String {
    match site(loc) {
        None => "Locating".into(),
        Some((pos, _, _)) if range(pos, STREET) < 1. => "<1 m".into(),
        Some((pos, _, _)) => heading(pos, STREET),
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
        None => ("guide", "Guide", "Select for a free 15-minute compass guide. Drive or walk to this suggested door, then return here on foot for a tour. Access can vary."),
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
