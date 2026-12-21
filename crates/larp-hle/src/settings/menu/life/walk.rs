//! A deed needs a return trip through one real doorway. A saved visit
//! uses the same crossing check, without authorizing purchases or moves.
use super::*;
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(300);
const GAP: Duration = Duration::from_millis(1500);
const SAMPLE: Duration = Duration::from_millis(100);
const SETTLE: Duration = Duration::from_millis(200);
const DOOR_RADIUS: f32 = 3.;
const LOADING: &str = "Checking the room   /   Stay on foot";
const STEP_IN: &str = "Step a little farther inside";
const STEP_OUT: &str = "Step a little farther outside";
// Same compass as the saved address in Homes. These are locations the
// player actually visited, never the nearby-room scout's best guess.
const BACK_TO_DOOR: [&str; 8] = [
    "Your entrance is north   /   Head back",
    "Your entrance is northeast   /   Head back",
    "Your entrance is east   /   Head back",
    "Your entrance is southeast   /   Head back",
    "Your entrance is south   /   Head back",
    "Your entrance is southwest   /   Head back",
    "Your entrance is west   /   Head back",
    "Your entrance is northwest   /   Head back",
];
const SIGNAL: &str = "Walk interrupted. Wait for a steady location on foot and try again.";
const JUMP: &str = "Walk interrupted. Stay on foot and use a nearby open door.";
const OTHER: &str = "Different doorway or floor. Start again near the door you want.";

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Stage {
    Enter,
    Leave,
    Return,
    Reenter,
    Walked,
    Retry(&'static str),
}

impl Stage {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Enter => "enter",
            Self::Leave => "leave",
            Self::Return => "return",
            Self::Reenter => "reenter",
            Self::Walked => "walked",
            Self::Retry(_) => "retry",
        }
    }

    pub(super) fn tip(self) -> &'static str {
        match self {
            Self::Enter => "Walk a few steps inside an open home. Skip blocked doors.",
            Self::Leave => "Walk outside through the front door, then come back inside.",
            Self::Return => "Walk back outside through the same door, then come in again.",
            Self::Reenter => "Walk back into the room through the same door.",
            Self::Walked => "Door checked both ways. Select this row inside to review.",
            Self::Retry(why) => why,
        }
    }
}

pub(super) struct Tour {
    pub(super) slot: usize,
    pub(super) stage: Stage,
    began: Instant,
    // Timestamp of the next input-thread read and latest real game sample.
    poll: Instant,
    last: (Instant, Point),
    approach: Point,
    crossing: Option<(Instant, Point)>,
    // Refresh with real observations. Reading the closed-menu HUD can
    // happen much more often, so don't compute a bearing on each input.
    guidance: Option<&'static str>,
    door: Point,
    room: Point,
}

fn same_level(a: Point, b: Point, metres: f32) -> bool {
    range(a, b) <= metres && (a[2] - b[2]).abs() <= 1.5
}

// Reports are normally ~300 ms apart. Bound a delayed step too, allowing
// a little jitter without bridging a warp or a change of floor.
fn walking_step(from: Point, to: Point, elapsed: Duration) -> bool {
    let dz = (to[2] - from[2]).abs();
    dz <= 2. && range(from, to).hypot(dz) <= (6. * elapsed.as_secs_f32() + 0.4).min(4.)
}

impl Tour {
    pub(super) fn start(slot: usize, pos: Point, indoor: bool, now: Instant) -> Self {
        Self {
            slot,
            stage: if indoor { Stage::Leave } else { Stage::Enter },
            began: now,
            poll: now,
            last: (now, pos),
            approach: pos,
            crossing: None,
            guidance: None,
            // Only usable after the first complete crossing in either direction.
            door: pos,
            room: pos,
        }
    }

    pub(super) fn tip(&self) -> &'static str {
        match self.stage {
            Stage::Retry(why) => why,
            Stage::Enter if self.guidance.is_none() => self.street_tip(),
            _ => self.guidance.unwrap_or_else(|| self.stage.tip()),
        }
    }

    // A listing is a price tier. Waiting on an empty street won't bring
    // the player to a building. Don't turn this fallback into guidance:
    // doing that would turn off the nearby-room scout. Prefer a live
    // bearing or an actual crossing at every stage of the search.
    fn street_tip(&self) -> &'static str {
        let elapsed = self.last.0.saturating_duration_since(self.began);
        match elapsed.as_secs() {
            0..=11 => "Walk a few steps into an open home",
            12..=39 => "Local search   /   Walk within 23 m of a home",
            40..=89 => "No door here? Try a different street on foot",
            90..=239 => "Homes   /   Cancel and start inside a home you can leave",
            _ => "Last minute   /   Try an open door or cancel in Homes",
        }
    }

    fn return_hint(&self, pos: Point) -> Option<&'static str> {
        // Aim at the approach on the player's current side, so the hint
        // stays useful even when the other side is several metres away.
        let target = match self.stage {
            Stage::Return => self.room,
            Stage::Reenter => self.door,
            _ => return None,
        };
        if (target[2] - pos[2]).abs() > 1.5 {
            return Some(if pos[2] > target[2] {
                "Head back down toward your entrance"
            } else {
                "Head back up toward your entrance"
            });
        }
        (range(pos, target) > DOOR_RADIUS).then(|| BACK_TO_DOOR[compass_index(pos, target)])
    }

    pub(super) fn address(&self, now: Instant, pos: Point) -> Result<Point, &'static str> {
        if self.stage != Stage::Walked {
            return Err(self.tip());
        }
        if now.saturating_duration_since(self.began) >= LIMIT
            || now.saturating_duration_since(self.last.0) > GAP
        {
            return Err(SIGNAL);
        }
        if !same_level(pos, self.room, 6.) || !same_level(pos, self.last.1, 2.) {
            return Err("Stand inside by the door you tested, on the same floor.");
        }
        Ok(self.door)
    }

    pub(super) fn observe(&mut self, now: Instant, sample: Option<(Instant, visor::LifeSite)>) {
        use Stage::*;
        if matches!(self.stage, Retry(_)) {
            return;
        }
        if now.saturating_duration_since(self.began) >= LIMIT {
            self.stage = Retry("Five minutes are up. Select the listing to try another door.");
            return;
        }
        if now.saturating_duration_since(self.last.0) > GAP {
            self.stage = Retry(SIGNAL);
            return;
        }
        // A loading doorway can briefly have no interior signal. Never let
        // that uncertainty count as a crossing or bridge a long gap.
        let Some((sent, (pos, mode, site))) = sample else {
            self.crossing = None;
            self.guidance = Some(LOADING);
            return;
        };
        let (last, here) = self.last;
        let elapsed = sent.saturating_duration_since(last);
        if mode != 1 || elapsed > GAP {
            self.stage = Retry(SIGNAL);
            return;
        }
        if sent <= last {
            return;
        }
        let Some(indoor) = site else {
            self.crossing = None;
            self.guidance = Some(LOADING);
            return;
        };
        if !walking_step(here, pos, elapsed) {
            self.stage = Retry(JUMP);
            return;
        }
        self.last = (sent, pos);
        self.guidance = None;
        if self.stage == Walked {
            if !indoor || !same_level(self.room, pos, 6.) {
                self.stage =
                    Retry("You left the checked room. Select the listing to test this door again.");
            }
            return;
        }
        if matches!(self.stage, Leave | Return) == indoor {
            // Still on the original side. Move the approach with the player
            // so an outdoor tour can search a whole street on foot.
            self.approach = pos;
            self.crossing = None;
            self.guidance = self.return_hint(pos);
            return;
        }
        // A flickering indoor flag on the pavement is insufficient. Require
        // movement on the new side and two independently timed readings.
        let (since, first) = *self.crossing.get_or_insert((sent, pos));
        if sent.saturating_duration_since(since) < SETTLE
            || range(first, pos) < 0.35
            || range(self.approach, pos) < 1.2
        {
            self.guidance = Some(if indoor { STEP_IN } else { STEP_OUT });
            return;
        }
        let (outside, inside) = if indoor {
            (self.approach, pos)
        } else {
            (pos, self.approach)
        };
        if !same_level(outside, inside, 6.) {
            self.stage = Retry(OTHER);
            return;
        }
        self.stage = match self.stage {
            Leave | Enter => {
                self.door = outside;
                self.room = inside;
                if indoor { Return } else { Reenter }
            }
            _ if !same_level(outside, self.door, DOOR_RADIUS)
                || !same_level(inside, self.room, DOOR_RADIUS) =>
            {
                Retry(OTHER)
            }
            Return => Reenter,
            Reenter => {
                self.room = inside;
                Walked
            }
            Walked | Retry(_) => unreachable!(),
        };
        self.approach = pos;
        self.crossing = None;
    }
}

// The saved address never becomes a listing tour. The only crossing we
// need on the way home is the first street-to-room leg, on foot.
const ARRIVED: &str = "Welcome home   /   Open Life for meals, rest and friends";
const WALK_IN: &str = "At your entrance   /   Walk inside on foot";
const APPROACH: &str = "Approach your saved door from the street";
const TO_ROOM: [&str; 8] = [
    "Inside   /   Your room is north", "Inside   /   Your room is northeast",
    "Inside   /   Your room is east", "Inside   /   Your room is southeast",
    "Inside   /   Your room is south", "Inside   /   Your room is southwest",
    "Inside   /   Your room is west", "Inside   /   Your room is northwest",
];

pub(super) struct HomeGuide {
    poll: Instant,
    until: Instant,
    crossing: Option<Tour>,
    threshold: Option<(Instant, Point)>,
    hint: &'static str,
}

impl HomeGuide {
    pub(super) fn start(now: Instant) -> Self {
        Self {
            poll: now,
            until: now + Duration::from_secs(900),
            crossing: None,
            threshold: None,
            hint: "Finding your saved entrance",
        }
    }

    fn update(&mut self, now: Instant, sample: Option<(Instant, visor::LifeSite)>, p: &Resident) {
        self.poll = now + SAMPLE;
        let threshold = self.threshold.take();
        let i = p.current;
        let (Some(door), Some(room)) = (p.doors[i], p.homes[i]) else { return };
        let Some((sent, loc @ (pos, mode, indoor))) =
            sample.filter(|(at, _)| now.saturating_duration_since(*at) <= GAP)
        else {
            self.crossing = None;
            self.hint = "Waiting for your location   /   Reopen Homes to stop";
            return;
        };

        // A loaded porch can briefly have no assigned room. Retain one
        // real on-foot sample before the first indoor reading. Repeated
        // polls of that sample neither extend the gap nor prove entry.
        if mode == 1 && indoor.is_none()
            && let Some(t) = &self.crossing
            && t.stage == Stage::Enter && t.crossing.is_none()
            && threshold.is_none_or(|old| old == (sent, pos))
            && sent > t.last.0 && now.saturating_duration_since(t.last.0) <= GAP
            && same_level(door, pos, DOOR_RADIUS) && same_level(t.last.1, pos, DOOR_RADIUS)
            && walking_step(t.last.1, pos, sent.duration_since(t.last.0))
        {
            self.threshold = Some((sent, pos));
            self.hint = LOADING;
            return;
        }

        // The existing tour verifies continuous on-foot movement and two
        // independent interior observations. An indoor flag on a nearby
        // street, by itself, never produces a welcome.
        if mode == 1 && indoor == Some(true)
            && threshold.is_none_or(|(at, from)| sent > at && same_level(from, pos, DOOR_RADIUS)
                && walking_step(from, pos, sent.duration_since(at)))
            && let Some(t) = &mut self.crossing
        {
            t.observe(now, Some((sent, loc)));
            if t.stage == Stage::Return && same_level(door, t.door, DOOR_RADIUS) {
                if p.at_home(i, Some(loc)) {
                    self.hint = ARRIVED;
                    self.crossing = None;
                    self.until = now + Duration::from_secs(5);
                    self.poll = self.until;
                } else if (room[2] - pos[2]).abs() > 2.5 {
                    self.hint = if pos[2] > room[2] { "Your room is below you" } else { "Your room is above you" };
                } else {
                    self.hint = TO_ROOM[compass_index(pos, room)];
                }
                return;
            }
            if t.stage == Stage::Enter {
                self.hint = STEP_IN;
                return;
            }
        }
        self.crossing = None;
        self.hint = if range(pos, door) > HOME_RADIUS {
            BACK_TO_DOOR[compass_index(pos, door)]
        } else if mode != 1 {
            "Near home   /   Park and get out to find your door"
        } else if (door[2] - pos[2]).abs() > 1.5 {
            if pos[2] > door[2] { "Your entrance is below you" } else { "Your entrance is above you" }
        } else if indoor.is_none() {
            LOADING
        } else if indoor == Some(true) {
            APPROACH
        } else if range(pos, door) > DOOR_RADIUS {
            BACK_TO_DOOR[compass_index(pos, door)]
        } else {
            self.crossing = Some(Tour::start(i, pos, false, sent));
            WALK_IN
        };
    }
}

impl Life {
    // The menu is usually closed while the player walks. Never poll the
    // plugin, allocate, or even read the clock without an explicit request.
    pub(in crate::settings::menu) fn track_walk(&mut self) {
        if let Some(hunt) = &mut self.hunt {
            if hunt.hint().is_some() {
                hunt.track(Instant::now(), visor::life_observation);
            }
            return;
        }
        if self.starter.is_some() {
            self.track_starter(Instant::now(), visor::life_observation);
            return;
        }
        if let Some(guide) = &mut self.guide {
            let now = Instant::now();
            if now >= guide.until {
                self.guide = None;
            } else if now >= guide.poll {
                guide.update(now, visor::life_observation(), &self.book.people[self.book.index]);
            }
            return;
        }
        let Some(tour) = self.tour.as_mut() else {
            return;
        };
        if matches!(tour.stage, Stage::Retry(_)) {
            return;
        }
        let now = Instant::now();
        if now >= tour.poll {
            tour.poll = now + SAMPLE;
            tour.observe(now, visor::life_observation());
        }
    }

    pub(in crate::settings::menu) fn looking_for_door(&self) -> bool {
        // A nearby room can be behind a locked wall. Never let that hint
        // replace a real threshold crossing or a pending site reading.
        self.tour
            .as_ref()
            .is_some_and(|t| t.stage == Stage::Enter && t.guidance.is_none())
    }

    pub(in crate::settings::menu) fn walk_hint(&self) -> Option<&'static str> {
        use Stage::*;
        if let Some(hunt) = &self.hunt {
            return hunt.hint();
        }
        if let Some(guide) = &self.starter {
            return Some(guide.hint);
        }
        if let Some(guide) = &self.guide {
            return Some(guide.hint);
        }
        let tour = self.tour.as_ref()?;
        Some(match tour.stage {
            Retry(_) if tour.poll.elapsed() < Duration::from_secs(8) => {
                "Tour stopped / Retry in Homes"
            }
            Retry(_) => return None,
            Enter => tour.tip(),
            _ if tour.guidance.is_some() => tour.tip(),
            Leave => "Walk outside through an open door",
            Return => "Inside   /   Walk out the same door",
            Reenter => "Last step   /   Walk back inside",
            Walked
                if self.player().homes[tour.slot].is_none()
                    && self.player().cash < HOMES[tour.slot].1 =>
            {
                "Door checked / Open Homes to see the cost"
            }
            Walked => "Door checked / Open Homes to review",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Stage::*;

    fn step(tour: &mut Tour, x: f32, y: f32, indoor: bool) {
        let at = tour.last.0 + Duration::from_millis(300);
        tour.observe(at, Some((at, ([x, y, 0.], 1, Some(indoor)))));
    }

    fn street() -> Tour {
        Tour::start(0, [0.; 3], false, Instant::now())
    }

    #[test]
    fn stopped_tour_returns_the_street_to_the_job_without_losing_retry() {
        let mut life = Life { life_story: true, studio_mode: true, ..Life::default() };
        let here = Some(([0.; 3], 1, Some(false)));
        life.book.people[0].change(super::super::Action::Shift, here).unwrap();
        let mut t = street();
        t.stage = Retry(SIGNAL);
        life.tour = Some(t);
        assert!(life.work_card(here).is_none());
        life.tour.as_mut().unwrap().poll -= Duration::from_secs(10);
        assert!(life.work_card(here).is_some());
        assert!(matches!(life.tour.unwrap().stage, Retry(_)));
    }

    #[test]
    fn empty_street_offers_a_way_out_without_disabling_room_hints() {
        let mut life = Life { tour: Some(street()), ..Life::default() };
        let before = life.book.clone();
        for (seconds, text) in [(0, "open home"), (12, "23 m"), (40, "street"),
                                (90, "start inside"), (240, "Last minute")] {
            let t = life.tour.as_mut().unwrap();
            for _ in 0..800 {
                if t.last.0.duration_since(t.began).as_secs() >= seconds { break; }
                step(t, 0., 0., false);
            }
            assert!(life.looking_for_door());
            let tip = life.walk_hint().unwrap();
            assert!(tip.contains(text) && tip.len() <= 66);
            assert_eq!(life.status(0, None), tip);
        }
        step(life.tour.as_mut().unwrap(), 0., 1., true);
        assert_eq!(life.walk_hint(), Some(STEP_IN));
        assert!(!life.looking_for_door());
        step(life.tour.as_mut().unwrap(), 0., 2., true);
        assert_eq!(life.tour.as_ref().unwrap().stage, Return);
        assert_eq!(life.book, before);
        assert!(life.pending.is_none());
    }

    #[test]
    fn a_saved_visit_needs_a_live_walk_through_the_right_door() {
        let start = Instant::now();
        let mut life = Life::default();
        let p = &mut life.book.people[0];
        p.doors[0] = Some([0.; 3]);
        p.homes[0] = Some([0., 4., 0.]);
        let before = life.book.clone();
        let mut guide = HomeGuide::start(start);
        let visit = |guide: &mut HomeGuide, ms, pos, mode, site| {
            let at = start + Duration::from_millis(ms);
            guide.update(at, Some((at, (pos, mode, site))), life.player());
            guide.hint
        };
        const IN: Option<bool> = Some(true);
        const OUT: Option<bool> = Some(false);
        assert_eq!(visit(&mut guide, 0, [-90., 0., 0.], 2, None), BACK_TO_DOOR[2]);
        assert!(visit(&mut guide, 300, [0.; 3], 2, None).contains("Park"));
        assert_eq!(visit(&mut guide, 600, [0., 1., 0.], 1, IN), APPROACH);
        assert!(visit(&mut guide, 900, [0., 0., 4.], 1, OUT).contains("below"));
        assert_eq!(visit(&mut guide, 1200, [0.; 3], 1, OUT), WALK_IN);
        assert_eq!(visit(&mut guide, 1500, [0., 1., 0.], 1, IN), STEP_IN);
        assert_eq!(visit(&mut guide, 1500, [0., 2., 0.], 1, IN), STEP_IN); // duplicate timestamp
        assert_eq!(visit(&mut guide, 1800, [0.; 3], 1, None), LOADING);
        assert_eq!(visit(&mut guide, 2100, [0., 2., 0.], 1, IN), APPROACH);
        visit(&mut guide, 2400, [0.; 3], 1, OUT);
        assert_eq!(visit(&mut guide, 2700, [0., 6., 0.], 1, IN), APPROACH); // jump
        visit(&mut guide, 3000, [0.; 3], 1, OUT);
        guide.update(start + Duration::from_secs(5),
            Some((start + Duration::from_secs(3), ([0., 1., 0.], 1, IN))), life.player());
        assert!(guide.hint.contains("Waiting") && guide.crossing.is_none());
        assert_eq!(visit(&mut guide, 5300, [0.; 3], 1, OUT), WALK_IN);
        assert_eq!(visit(&mut guide, 5600, [0., 1., 0.], 1, IN), STEP_IN);
        assert_eq!(visit(&mut guide, 5900, [0., 2., 0.], 1, IN), ARRIVED);
        assert_eq!(guide.until, start + Duration::from_millis(10900));
        assert_eq!(guide.poll, guide.until);
        guide.until = Instant::now();
        life.guide = Some(guide);
        life.track_walk();
        assert!(life.walk_hint().is_none() && life.tour.is_none());
        assert!(life.checked_door(0, [0.; 3]).is_err());
        assert_eq!(life.book, before);
    }

    #[test]
    fn a_saved_visit_can_cross_one_unclassified_porch_sample() {
        let start = Instant::now();
        let mut p = Resident::new(0);
        p.doors[0] = Some([0., 0., 8.]);
        p.homes[0] = Some([0., 2., 8.2]);
        let mut guide = HomeGuide::start(start);
        for (ms, sent_ms, y, z, site, expected) in [
            (0, 0, 0., 8., Some(false), WALK_IN),
            (300, 300, 0.45, 8.1, None, LOADING),
            (400, 300, 0.45, 8.1, None, LOADING), // same report, no new evidence
            (600, 600, 1.3, 8.2, Some(true), STEP_IN),
            (800, 600, 1.3, 8.2, Some(true), STEP_IN),
            (900, 900, 1.8, 8.2, Some(true), ARRIVED),
        ] {
            let now = start + Duration::from_millis(ms);
            let sent = start + Duration::from_millis(sent_ms);
            guide.update(now, Some((sent, ([0., y, z], 1, site))), &p);
            assert_eq!(guide.hint, expected);
        }
        assert!(guide.crossing.is_none() && guide.threshold.is_none());
    }

    #[test]
    fn an_unknown_threshold_never_bridges_a_gap_jump_or_second_unknown() {
        let start = Instant::now();
        let mut p = Resident::new(0);
        p.doors[0] = Some([0.; 3]);
        p.homes[0] = Some([0., 2., 0.]);
        let porch = ([0., 0.45, 0.], 1, None);
        for (threshold, next_ms, y, site) in [
            (None, 600, 1., Some(true)), // missing position
            (Some(([0., 0.45, 0.], 2, None)), 600, 1., Some(true)),
            (Some(([0., 0.45, 1.6], 1, None)), 600, 1., Some(true)),
            (Some(([0., 2.5, 0.], 1, None)), 600, 1., Some(true)), // jump onto porch
            (Some(porch), 600, 2.9, Some(true)), // jump off porch
            (Some(porch), 600, 0.6, None), // another distinct unknown
            (Some(porch), 1600, 1., Some(true)), // original approach expired
            (Some(porch), 300, 1., Some(true)), // changed at the same timestamp
        ] {
            let mut guide = HomeGuide::start(start);
            guide.update(start, Some((start, ([0.; 3], 1, Some(false)))), &p);
            let at = start + Duration::from_millis(300);
            guide.update(at, threshold.map(|sample| (at, sample)), &p);
            let next = start + Duration::from_millis(next_ms);
            guide.update(next, Some((next, ([0., y, 0.], 1, site))), &p);
            assert!(guide.crossing.is_none() && guide.threshold.is_none());
            for (ms, dy) in [(300, 0.6), (600, 1.2)] {
                let at = next + Duration::from_millis(ms);
                guide.update(at, Some((at, ([0., y + dy, 0.], 1, Some(true)))), &p);
                assert_eq!(guide.hint, APPROACH);
            }
        }
    }

    #[test]
    fn a_deep_saved_room_gets_its_own_direction_after_crossing() {
        let start = Instant::now();
        let mut life = Life::default();
        let p = &mut life.book.people[0];
        p.doors[0] = Some([0.; 3]);
        p.homes[0] = Some([0., 15., 0.]);
        let mut guide = HomeGuide::start(start);
        for (step, hint) in [WALK_IN, STEP_IN, TO_ROOM[0], ARRIVED].into_iter().enumerate() {
            let sent = start + Duration::from_millis(300 * step as u64);
            let site = ([0., step as f32, 0.], 1, Some(step != 0));
            guide.update(sent, Some((sent, site)), p);
            assert_eq!(guide.hint, hint);
        }
    }

    #[test]
    fn crossing_coach_takes_priority_over_possible_rooms_without_approving_a_flicker() {
        let mut life = Life {
            tour: Some(street()),
            ..Life::default()
        };
        let before = life.book.clone();
        assert!(life.looking_for_door());
        step(life.tour.as_mut().unwrap(), 0., 1., true);
        assert!(!life.looking_for_door());
        assert_eq!(life.walk_hint(), Some(STEP_IN));
        assert_eq!(life.status(0, None), STEP_IN);
        let tour = life.tour.as_mut().unwrap();
        let at = tour.last.0 + SAMPLE;
        tour.observe(at, Some((at, ([0., 1., 0.], 1, None))));
        assert!(!life.looking_for_door());
        assert_eq!(life.walk_hint(), Some(LOADING));
        step(life.tour.as_mut().unwrap(), 0., 0., false);
        assert!(life.looking_for_door());
        assert_eq!(life.tour.as_ref().unwrap().stage, Enter);
        assert_eq!(life.book, before);
        assert!(life.pending.is_none());
    }

    #[test]
    fn compass_returns_to_the_same_threshold_on_both_sides() {
        let mut t = street();
        step(&mut t, 0., 1., true);
        step(&mut t, 0., 2., true);
        for x in 1..=4 {
            step(&mut t, x as f32, 2., true);
        }
        assert_eq!(t.tip(), BACK_TO_DOOR[6]); // West to the inside approach.
        assert_eq!(t.stage, Return);
        for x in (0..4).rev() {
            step(&mut t, x as f32, 2., true);
        }
        assert_eq!(t.tip(), Return.tip());
        step(&mut t, 0., 1., false);
        assert_eq!(t.tip(), STEP_OUT);
        step(&mut t, 0., 0., false);
        for d in 1..=4 {
            step(&mut t, -(d as f32), -(d as f32), false);
        }
        assert_eq!(t.tip(), BACK_TO_DOOR[1]); // Northeast to the pavement.
        assert_eq!(t.stage, Reenter);
        assert!(t.address(t.last.0, t.last.1).is_err());
        for d in (0..4).rev() {
            step(&mut t, -(d as f32), -(d as f32), false);
        }
        assert_eq!(t.tip(), Reenter.tip());
        step(&mut t, 0., 1., true);
        step(&mut t, 0., 2., true);
        assert_eq!(t.address(t.last.0, t.last.1), Ok([0.; 3]));
    }

    #[test]
    fn starting_indoors_guides_back_down_stairs_and_never_hides_a_retry() {
        let mut t = Tour::start(1, [0., 2., 0.], true, Instant::now());
        step(&mut t, 0., 1., false);
        step(&mut t, 0., 0., false);
        for z in [1., 2.] {
            let at = t.last.0 + Duration::from_millis(300);
            t.observe(at, Some((at, ([0., 0., z], 1, Some(false)))));
        }
        assert_eq!(t.stage, Reenter);
        assert!(t.tip().contains("back down"));
        t.observe(t.last.0 + GAP + SAMPLE, None);
        assert_eq!(t.tip(), SIGNAL);
        assert!(t.address(t.last.0, t.last.1).is_err());
    }

    #[test]
    fn street_search_saves_the_door_not_the_start_of_the_walk() {
        let mut t = street();
        for x in 1..=50 {
            step(&mut t, x as f32, 0., false);
        }
        let wait = t.last.0 + Duration::from_millis(250);
        t.observe(wait, Some((wait, ([50., 0.5, 0.], 1, None))));
        assert_eq!(t.stage, Enter);
        step(&mut t, 50., 1., true);
        step(&mut t, 50., 2., true);
        assert_eq!(t.stage, Return);
        assert!(t.address(t.last.0, t.last.1).is_err());
        step(&mut t, 50., 1., false);
        step(&mut t, 50., 0., false);
        assert_eq!(t.stage, Reenter);
        assert!(t.address(t.last.0, t.last.1).is_err());
        step(&mut t, 50., 1., true);
        step(&mut t, 50., 2., true);
        assert_eq!(t.stage, Walked);
        assert_eq!(t.address(t.last.0, t.last.1), Ok([50., 0., 0.]));
        assert!(t.address(t.last.0, [50., 2., 4.]).is_err());
        assert!(
            t.address(t.last.0 + Duration::from_secs(2), t.last.1)
                .is_err()
        );
        assert!(t.address(t.began + LIMIT, t.last.1).is_err());
        step(&mut t, 50., 1., false);
        assert!(matches!(t.stage, Retry(_)));
    }

    #[test]
    fn a_blocked_door_signal_flicker_or_repeated_poll_is_not_a_walk() {
        let mut t = street();
        for inside in [true, true, false, true, true, false] {
            step(&mut t, 0., 0., inside);
        }
        step(&mut t, 0., 1., true);
        let sent = t.last.0;
        t.observe(sent + SETTLE, Some((sent, ([0., 2., 0.], 1, Some(true)))));
        assert_eq!(t.stage, Enter);
        // A brief gap clears the unconfirmed half-crossing.
        t.observe(sent + SETTLE, None);
        step(&mut t, 0., 2., true);
        assert_eq!(t.stage, Enter);
        t.observe(sent + Duration::from_secs(3), None);
        assert!(matches!(t.stage, Retry(_)));
    }

    #[test]
    fn reject_a_vehicle_jump_floor_change_expired_walk_or_another_exit() {
        for (pos, mode) in [
            ([0.; 3], 2),
            ([0.; 3], 3),
            ([4., 0., 0.], 1),
            ([0., 0., 3.], 1),
        ] {
            let mut t = street();
            let at = t.began + Duration::from_millis(300);
            t.observe(at, Some((at, (pos, mode, Some(true)))));
            assert!(matches!(t.stage, Retry(_)));
        }
        let mut t = street();
        let expired = t.began + LIMIT;
        t.observe(expired, Some((expired, ([0.; 3], 1, Some(true)))));
        assert!(matches!(t.stage, Retry(_)));
        let mut t = street();
        step(&mut t, 0., 1., true);
        step(&mut t, 0., 2., true);
        for x in 1..=6 {
            step(&mut t, x as f32, 2., true);
        }
        step(&mut t, 6., 1., false);
        step(&mut t, 6., 0., false);
        assert!(matches!(t.stage, Retry(_)));
    }
}
