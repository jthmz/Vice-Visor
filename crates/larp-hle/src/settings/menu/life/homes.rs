//! Real estate is tied to the place the character can physically enter.
//! We never unlock doors, warp through walls or persist an interior handle.
use super::*;
use std::time::{Duration, Instant};

const SCAN: &str = "No interior signal yet. Wait inside or check the preview plugin.";
const WALK: &str = "Walk through the door first. Close F10, go inside, then reopen Homes.";
const TOUR_LIMIT: Duration = Duration::from_secs(5 * 60);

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

pub(super) struct Tour {
    slot: usize,
    door: Point,
    began: Instant,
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
            return "Find a room you can enter again. Walk inside, open Homes and choose a price tier.".into();
        };
        let name = HOMES[i].0;
        let Some(door) = self.doors[i] else {
            return format!("{name} uses an old map pin. Walk into your new room and select Move to a new home for free.");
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
            _ => "Follow the compass home and walk inside. You can move to another room for free.",
        };
        format!("{name} / {tip}")
    }

    fn savings_hint(&self, shortfall: u32) -> String {
        // Estimate gross earnings at this job, including guaranteed raises only.
        let mut shifts = 0;
        let mut remaining = shortfall;
        while remaining > 0 {
            remaining = remaining.saturating_sub(self.shift_pay(self.shifts[self.work] + shifts));
            shifts += 1;
        }
        let job = CAREERS[self.work].0;
        let unit = if shifts == 1 { "shift" } else { "shifts" };
        format!(
            "{job} / About {shifts} {unit} to earn ${} more. Includes raises, before bonuses and spending.",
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
    pub(super) fn sign(&self, at: usize, loc: Location) -> (&'static str, String) {
        let p = self.player();
        let i = if at < 3 { at } else { p.current };
        let owned = p.homes[i].is_some();
        let price = HOMES[i].1;
        let stage = match loc {
            _ if self.pending.is_some() => "review",
            _ if at < 3 && owned => "owned",
            Some((_, 1, Some(true))) => "inside",
            Some((_, 1, Some(false))) if self.tour_for(i).is_some() => "marked",
            Some((_, 1, Some(false))) => "outside",
            Some((_, 2 | 3, _)) => "driving",
            _ => "waiting",
        };
        let label = if at < 3 && owned {
            if p.current == i {
                "Your home base"
            } else {
                "Owned"
            }
            .to_owned()
        } else if at >= 3 && !(owned && at == 3) {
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
        self.tour
            .as_ref()
            .filter(|t| t.slot == slot && t.began.elapsed() < TOUR_LIMIT)
    }

    pub(super) fn review(&mut self, slot: usize, loc: Location) -> Result<(), &'static str> {
        if self.locked {
            return Err(SAFE);
        }
        let pos = standing(loc)?;
        let resident = self.player();
        let moving = resident.homes[slot].is_some();
        if !moving && resident.cash < HOMES[slot].1 {
            return Err("Try another shift to cover the balance.");
        }
        let tour = self.tour_for(slot);
        match loc.unwrap().2 {
            None => Err(SCAN),
            Some(false) if tour.is_some() => Err(WALK),
            Some(false) => {
                self.tour = Some(Tour {
                    slot,
                    door: pos,
                    began: Instant::now(),
                });
                Ok(())
            }
            Some(true) => {
                // Starting indoors works too, e.g. loading a save in a flat.
                let door = tour.map_or(pos, |t| t.door);
                if !doorway_ok(door, pos) {
                    return Err("Too far from the marked door. Cancel this tour or go back.");
                }
                self.pending = Some(Action::Deed(slot, door, pos));
                Ok(())
            }
        }
    }

    pub(super) fn status(&self, at: usize, loc: Location) -> &'static str {
        let p = self.player();
        if at < HOMES.len() && p.homes[at].is_some() {
            if loc.is_none() {
                return CONNECT;
            }
            return if at != p.current {
                "Owned   /   Select to make this your home base."
            } else if p.at_home(at, loc) {
                "At home   /   Return to Life for free meals, rest and friends."
            } else {
                "Home base   /   Follow the compass or choose Move to a new home."
            };
        }
        match loc {
            None => CONNECT,
            Some((_, 1, None)) => SCAN,
            Some((_, 1, Some(true))) => {
                "Inside   /   Choose a home, review the price and confirm here on foot."
            }
            Some((_, 1, Some(false)))
                if self
                    .tour
                    .as_ref()
                    .is_some_and(|t| self.tour_for(t.slot).is_some()) =>
            {
                WALK
            }
            Some((_, 1, Some(false))) => {
                "Outside   /   Pick a listing here or walk inside a home first."
            }
            _ => FOOT,
        }
    }

    fn listing(&self, i: usize, loc: Location, relocate: bool) -> Line {
        let p = self.player();
        let (place, price) = HOMES[i];
        let touring = self.tour_for(i).is_some();
        let label = if relocate {
            "Move to a new home"
        } else {
            place
        };
        let ready = inside(loc).is_ok();
        let tag = if !relocate && price > p.cash {
            "locked"
        } else if ready {
            "review"
        } else if touring {
            "enter"
        } else {
            "tour"
        };
        let value = if relocate {
            format!("{place} / free")
        } else {
            let action = if price > p.cash {
                "save up"
            } else if ready {
                "buy here"
            } else if touring {
                "door marked"
            } else {
                "walk in"
            };
            format!("${} / {action}", money(price))
        };
        if !relocate && price > p.cash {
            return Line(
                label,
                value,
                tag,
                p.savings_hint(price - p.cash),
                Pick::View(i),
            );
        }
        let hint = if relocate && touring && !ready {
            "The front door is marked. Close F10, walk inside, then return to this row to move your home for free."
        } else if relocate {
            "Transfer your base to another accessible interior for free. This replaces its address and keeps your kitchen upgrade."
        } else if ready {
            "You're indoors. Choose a room you can return to. After you confirm, walk back inside for meals, rest and visitors."
        } else if touring {
            "Door marked for five minutes. Close F10, walk inside, then reopen Homes and select this listing to finish the purchase."
        } else {
            "Stand by an open front door and select to mark it. Walk inside before buying. Life cannot open locked buildings."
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
            let hint = if i == p.current {
                p.home_hint(loc)
            } else if old {
                "Make this old pin your base, then select Move to a new home to transfer it indoors for free.".into()
            } else {
                "Make this your home base to see directions in Life. Your other addresses stay yours.".into()
            };
            let tag = if old {
                "old pin"
            } else if i == p.current {
                "base"
            } else {
                "move in"
            };
            rows.push(Line(place, p.directions(i, loc), tag, hint, Pick::Do(Action::Home(i))));
        }
        if p.homes[p.current].is_some() {
            rows.push(self.listing(p.current, loc, true))
        }
        if self.tour.is_some() {
            rows.push(Line("Cancel tour","No charge".into(),"clear",
            "Forget the temporary front door. Your money and every owned address stay the same.".into(), Pick::StopTour))
        }
        rows
    }
}
