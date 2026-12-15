//! Real estate is tied to the place the character can physically enter.
//! We never unlock doors, warp through walls or persist an interior handle.
use super::walk::Stage;
use super::*;
use std::time::Instant;

const SCAN: &str = "Waiting for an indoor or outdoor reading from the story plugin.";
const WALK: &str = "Step back inside through the tested door before you confirm.";

pub(super) fn doorway_ok(door: Point, room: Point) -> bool {
    range(door, room) <= 25. && (door[2] - room[2]).abs() <= 6.
}

fn inside(loc: Location) -> Result<Point, &'static str> {
    let pos = standing(loc)?;
    match loc.unwrap().2 {
        Some(true) => Ok(pos),
        Some(false) => Err(WALK),
        None => Err(SCAN),
    }
}

pub(super) fn money(n: u32) -> String {
    match n {
        0..=999 => n.to_string(),
        1000..=999_999 => format!("{},{:03}", n / 1000, n % 1000),
        _ => format!("{},{:03},{:03}", n / 1_000_000, (n / 1000) % 1000, n % 1000),
    }
}

impl Resident {
    pub(super) fn home_hint(&self, loc: Location) -> String {
        let i = self.current;
        let Some(room) = self.homes[i] else {
            return "Find a room you can walk into. Pick a price tier and check the door both ways for free. Locked doors stay locked.".into();
        };
        let name = HOMES[i].0;
        let Some(door) = self.doors[i] else {
            return format!(
                "{name} uses an old map pin. Walk into your new room and select Move to a new home for free."
            );
        };
        let tip = match loc {
            None => "Waiting for your location. Your home and kitchen are saved.",
            _ if self.at_home(i, loc) => {
                "Cook for free or invite a friend. You can move for free and keep your kitchen."
            }
            Some((pos, mode, _)) if mode != 1 && near(pos, door) => {
                "Get out and walk back into your room. You can move for free in Homes."
            }
            Some((pos, 1, None)) if near(pos, door) => {
                "Waiting for the room to load. Stay inside on foot or check the story plugin."
            }
            Some((pos, 1, Some(false))) if range(pos, door) <= 5. && near(pos, door) => {
                "You're by the door. Close F10 and walk inside. If it's locked, you can move for free."
            }
            Some((pos, 1, Some(true))) if near(pos, door) && (room[2] - pos[2]).abs() > 2.5 => {
                "Check the floor of your saved room. You can move for free in Homes."
            }
            _ => "Open Homes and select your base for a compass guide to the door. You can move for free.",
        };
        format!("{name} / {tip}")
    }

    fn savings_hint(&self, shortfall: u32) -> String {
        // Use the same quote as Start/Finish shift. Later raises are known,
        // but the resident's Social level can change before the next job.
        let next = self.reward();
        let mut shifts = 1;
        let mut remaining = shortfall.saturating_sub(next);
        while remaining > 0 {
            remaining = remaining.saturating_sub(Self::shift_pay(self.work, self.shifts[self.work] + shifts));
            shifts += 1;
        }
        let job = CAREERS[self.work].0;
        let unit = if shifts == 1 { "shift" } else { "shifts" };
        format!(
            "{job} / About {shifts} {unit} to earn ${} more. Next pays ${next}. Counts raises, excludes later bonuses.",
            money(shortfall)
        )
    }

    pub(super) fn waiting_at_home(&self, loc: Location) -> bool {
        matches!(loc,Some((pos,1,None)) if self.doors.iter().zip(self.homes).any(|(door,room)|door.is_some() && room.is_some_and(|h| range(pos,h)<=12. && (pos[2]-h[2]).abs()<=2.5)))
    }
    pub(super) fn at_home(&self, slot: usize, loc: Location) -> bool {
        let (Some((pos, 1, indoor)), Some(room)) = (loc, self.homes[slot]) else {
            return false;
        };
        if self.doors[slot].is_none() {
            return near(pos, room);
        }
        // A pavement, a parked car and the apartment upstairs don't count.
        indoor == Some(true) && range(pos, room) <= 12. && (pos[2] - room[2]).abs() <= 2.5
    }
    pub(super) fn directions(&self, slot: usize, loc: Location) -> String {
        let Some(room) = self.homes[slot] else {
            return "Find a home".into();
        };
        let Some((pos, mode, site)) = loc else {
            return "Waiting for location".into();
        };
        if self.at_home(slot, loc) {
            return "At home".into();
        }
        let target = self.doors[slot].unwrap_or(room);
        if !near(pos, target) {
            return towards(pos, target);
        }
        if mode != 1 {
            return "Get out on foot".into();
        }
        match site {
            None => "Checking interior".into(),
            Some(false) if range(pos, target) <= 5. => "Walk inside".into(),
            Some(false) => heading(pos, target),
            Some(true) if (room[2] - pos[2]).abs() > 2.5 => "Check your floor".into(),
            Some(true) => heading(pos, room),
        }
    }
    pub(super) fn purchase(
        &mut self,
        slot: usize,
        door: Point,
        room: Point,
        loc: Location,
    ) -> Result<String, &'static str> {
        // The review stores the exact address and price tier. Read the world
        // again at confirmation, even when the confirmation is a free move.
        let pos = inside(loc)?;
        if !doorway_ok(door, room) || range(pos, room) > 2. || (pos[2] - room[2]).abs() > 1.5 {
            return Err("The address changed. Review the room again.");
        }
        if self
            .homes
            .iter()
            .enumerate()
            .any(|(i, h)| i != slot && h.is_some_and(|p| range(p, room) < 80.))
        {
            return Err("Choose a new address at least 80 m from your other homes.");
        }
        let (name, price) = HOMES[slot];
        let moving = self.homes[slot].is_some();
        if !moving {
            self.price(price)?;
        }
        self.homes[slot] = Some(room);
        self.doors[slot] = Some(door);
        self.current = slot;
        Ok(if moving {
            format!("Moved into {name}. Your kitchen and cash came with you.")
        } else {
            format!("Welcome to {name}! You have ${} left.", money(self.cash))
        })
    }
}

impl Life {
    // The last row can be Cancel tour for another price tier, even if
    // the player already owns a different home with a Move row.
    fn cancel_row(&self, at: usize) -> bool {
        let p = self.player();
        self.tour.is_some() && at == HOMES.len() + usize::from(p.homes[p.current].is_some())
    }

    pub(super) fn listing_slot(&self, at: usize) -> usize {
        if at < HOMES.len() {
            return at;
        }
        if self.starter_row(at) {
            return 0;
        }
        if self.cancel_row(at)
            && let Some(t) = &self.tour
        {
            return t.slot;
        }
        self.player().current
    }

    pub(super) fn sign(&self, at: usize, loc: Location) -> (&'static str, String) {
        if self.starter_row(at) {
            return starter::sign(loc);
        }
        let p = self.player();
        let i = self.listing_slot(at);
        let owned = p.homes[i].is_some();
        let price = HOMES[i].1;
        let stage = match (loc, self.tour_for(i)) {
            _ if self.pending.is_some() => "review",
            _ if at < 3 && owned => "owned",
            (_, Some(t)) => t.stage.label(),
            (Some((_, 1, Some(true))), _) => "inside",
            (Some((_, 1, Some(false))), _) => "outside",
            (Some((_, 2 | 3, _)), _) => "driving",
            _ => "waiting",
        };
        let label = if at < 3 && owned {
            if p.current == i && p.doors[i].is_some() {
                if self.guide.is_some() { "Stop guidance" } else { "Guide me home" }
            } else if p.current == i {
                "Your home base"
            } else {
                "Owned"
            }
            .to_owned()
        } else if self.cancel_row(at) {
            "Cancel for free".into()
        } else if owned {
            "Moving is free".into()
        } else if let Some(balance) = p.cash.checked_sub(price) {
            format!("After purchase   ${}", money(balance))
        } else {
            format!("Need another ${}", money(price - p.cash))
        };
        (stage, label)
    }

    fn tour_for(&self, slot: usize) -> Option<&Tour> {
        self.tour.as_ref().filter(|t| t.slot == slot)
    }

    pub(super) fn checked_door(&self, slot: usize, pos: Point) -> Result<Point, &'static str> {
        self.tour_for(slot)
            .ok_or("Start a walk from Homes before you buy.")?
            .address(Instant::now(), pos)
    }

    pub(super) fn review(&mut self, slot: usize, loc: Location) -> Result<(), &'static str> {
        if self.locked {
            return Err(SAFE);
        }
        let pos = standing(loc)?;
        let indoor = loc.unwrap().2.ok_or(SCAN)?;
        match self.tour_for(slot).map(|t| t.stage) {
            Some(Stage::Walked) => {
                // Looking for a door is free, including on the first day.
                let resident = self.player();
                if resident.homes[slot].is_none() && resident.cash < HOMES[slot].1 {
                    return Err("Save up before buying. The walk cost you nothing.");
                }
                let pos = inside(loc)?;
                let door = self.checked_door(slot, pos)?;
                self.pending = Some(Action::Deed(slot, door, pos));
            }
            None | Some(Stage::Retry(_)) => {
                self.guide = None;
                self.starter = None;
                self.tour = Some(Tour::start(slot, pos, indoor, Instant::now()));
            }
            // Return to the walk without resetting its progress or timer.
            Some(_) => {}
        }
        Ok(())
    }

    pub(super) fn status(&self, at: usize, loc: Location) -> &'static str {
        let p = self.player();
        if self.starter_row(at) {
            return starter::hint(loc);
        }
        if at == 0 && self.starter.is_some() {
            return starter::hint(loc);
        }
        if at == 0 && self.offers_starter() && loc.is_some() {
            return "Need a door? Choose Starter address below for a free guide.";
        }
        if self.cancel_row(at) {
            return "Select to end this tour. Your saved homes stay in place.";
        }
        if at < HOMES.len() && p.homes[at].is_some() {
            if at == p.current && self.guide.is_some() {
                return "Guiding you home   /   Select to stop. Close F10 to keep going.";
            }
            if loc.is_none() {
                return CONNECT;
            }
            return if at != p.current {
                "Owned   /   Select to make this your home base."
            } else if p.at_home(at, loc) {
                "At home   /   Return to Life for free meals, rest and friends."
            } else if p.doors[at].is_some() {
                "Select Guide me home for directions while F10 is closed."
            } else {
                "Home base   /   Follow the compass or choose Move to a new home."
            };
        }
        let i = if at < HOMES.len() { at } else { p.current };
        if let Some(tour) = self.tour_for(i) {
            if tour.stage == Stage::Walked && p.homes[i].is_none() && p.cash < HOMES[i].1 {
                return "Door checked. Save up, then take the walk again when ready.";
            }
            return tour.tip();
        }
        match loc {
            None => CONNECT,
            Some((_, 1, None)) => SCAN,
            Some((_, 1, Some(true))) => {
                "Inside   /   Check the exit and walk back in before you pay."
            }
            Some((_, 1, Some(false))) => "Choose a price tier at an open door. The walk is free.",
            _ => FOOT,
        }
    }

    fn listing(&self, i: usize, loc: Location, relocate: bool) -> Line {
        let p = self.player();
        let (place, price) = HOMES[i];
        let label = if relocate {
            "Move to a new home"
        } else {
            place
        };
        let stage = self.tour_for(i).map(|t| t.stage);
        if !relocate && price > p.cash {
            let (action, tag, hint) = match stage {
                Some(Stage::Walked) => ("save up", "locked", "Your wallet is unchanged."),
                Some(Stage::Retry(_)) => ("try again", "retry", "Select to restart the free walk."),
                Some(_) => ("walking", "resume", "Select to continue the free walk."),
                None => (
                    "tour free",
                    "walk",
                    "Start at an open home. Test the door both ways for free.",
                ),
            };
            return Line(
                label,
                format!("${} / {action}", money(price)),
                tag,
                format!("{hint} {}", p.savings_hint(price - p.cash)),
                Pick::View(i),
            );
        }
        let (action, tag, hint) = match stage {
            Some(Stage::Retry(_)) => (
                "try again",
                "retry",
                "Select to try a door again on foot. Your old home and balance stay yours until you confirm a new address.",
            ),
            Some(Stage::Walked) => (
                "door checked",
                "review",
                "Review the price from inside. Your last confirmation saves this entrance and room. No money changes hands yet.",
            ),
            Some(_) => (
                "walking",
                "resume",
                "Select to continue the five-minute walk. Take a few steps past the doorway in each direction. Reopen Homes when the door is checked.",
            ),
            None if relocate => (
                "test door",
                "move",
                "Move for free. Test another door on foot first. Keep your kitchen and wallet. Only confirmation replaces the old address.",
            ),
            None if matches!(loc, Some((_, 1, Some(true)))) => (
                "test exit",
                "walk",
                "Select to close the menu. Walk outside and back inside through the same door. Reopen Homes to review. You have five minutes.",
            ),
            None => (
                "find a door",
                "walk",
                "Choose the price here and the address on foot. Start beside an open home. Walk in, out and back in within five minutes.",
            ),
        };
        let value = if relocate {
            format!("Free / {action}")
        } else {
            format!("${} / {action}", money(price))
        };
        Line(label, value, tag, hint.into(), Pick::View(i))
    }
    pub(super) fn listings(&self, loc: Location) -> Vec<Line> {
        let p = self.player();
        let mut rows = Vec::new();
        for (i, (place, _)) in HOMES.iter().enumerate() {
            if p.homes[i].is_none() {
                rows.push(self.listing(i, loc, false));
                continue;
            }
            let old = p.doors[i].is_none();
            let base = i == p.current && !old;
            let guiding = base && self.guide.is_some();
            let hint = if guiding {
                "Follow the compass to your saved entrance. Approach from the street and walk in on foot. Select again to stop.".into()
            } else if i == p.current {
                p.home_hint(loc)
            } else if old {
                "Make this old pin your base, then select Move to a new home to transfer it indoors for free.".into()
            } else {
                "Make this your home base to see directions in Life. Your other addresses stay yours.".into()
            };
            let tag = if old {
                "old pin"
            } else if guiding {
                "stop"
            } else if base {
                "guide"
            } else {
                "move in"
            };
            rows.push(Line(
                place,
                p.directions(i, loc),
                tag,
                hint,
                if base { Pick::GuideHome } else { Pick::Do(Action::Home(i)) },
            ));
        }
        if p.homes[p.current].is_some() {
            rows.push(self.listing(p.current, loc, true))
        }
        if self.tour.is_some() {
            rows.push(Line("Cancel tour","No charge".into(),"clear",
            "Forget the temporary front door. Your money and every owned address stay the same.".into(), Pick::StopTour))
        }
        if self.offers_starter() {
            rows.push(starter::row(loc, self.starter.is_some()));
        }
        rows
    }
}
