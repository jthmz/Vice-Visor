//! A deed needs a return trip through one real doorway. Only a live tour
//! observes the plugin. No level coordinates, game handles or route in saves.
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
            _ => self.guidance.unwrap_or_else(|| self.stage.tip()),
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
        // Reject a warp or a floor change. Most game reports are ~300 ms
        // apart. Cap even a delayed step, with a little slack for jitter.
        let step = range(here, pos).hypot(here[2] - pos[2]);
        if step > (6. * elapsed.as_secs_f32() + 0.4).min(4.) || (pos[2] - here[2]).abs() > 2. {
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

impl Life {
    // The menu is usually closed while the player walks. Never poll the
    // plugin, allocate, or even read the clock when there is no tour.
    pub(in crate::settings::menu) fn track_walk(&mut self) {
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
        let tour = self.tour.as_ref()?;
        Some(match tour.stage {
            Retry(_) if tour.poll.elapsed() < Duration::from_secs(8) => {
                "Tour stopped / Retry in Homes"
            }
            Retry(_) => return None,
            _ if tour.guidance.is_some() => tour.tip(),
            Enter => "Walk a few steps into an open home",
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
