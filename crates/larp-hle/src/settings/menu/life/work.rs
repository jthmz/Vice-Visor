//! A read-only quote for the current job. Only the F10 confirmation can
//! collect it, using its own fresh position and seat check.
use super::{CAREERS, Life, Location, gigs, range};
use gigs::Job;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::settings::menu) struct Card {
    pub(in crate::settings::menu) job: &'static str,
    pub(in crate::settings::menu) earned_m: u32,
    pub(in crate::settings::menu) goal_m: u32,
    pub(in crate::settings::menu) pay: u32,
    pub(in crate::settings::menu) guidance: &'static str,
    pub(in crate::settings::menu) ready: bool,
}

impl Life {
    pub(in crate::settings::menu) fn work_active(&self) -> bool {
        if !self.life_story
            || self.locked
            || self.busy()
            || self.fitting.is_some()
            || self.walk_hint().is_some()
        {
            return false;
        }
        let p = self.player();
        p.start.is_some() != p.gigs.active.is_some()
    }

    pub(in crate::settings::menu) fn work_card(&self, loc: Location) -> Option<Card> {
        if !self.work_active() {
            return None;
        }
        let p = self.player();
        let gig = p.gigs.active.map(|(job, _)| job);
        let (job, start, mode, minimum, mut pay) = match p.gigs.active {
            Some((Job::Market, at)) => (
                "Market delivery",
                at,
                1,
                Job::Market.distance(false),
                p.market_pay(),
            ),
            Some((Job::Race, at)) => (
                "Underground run",
                at,
                2,
                Job::Race.distance(false),
                gigs::RACE_PAY,
            ),
            None => {
                let (name, mode, distance, _) = CAREERS[p.work];
                (name, p.start?, mode, distance, p.reward())
            }
        };
        // Whole metres from the origin. Never round up a near miss, count
        // vertical movement, or carry a previously earned distance forward.
        let earned_m = loc.map_or(0, |(pos, _, _)| range(start, pos) as u32);
        let race = gig == Some(Job::Race);
        let social_ok = p.social >= gigs::LONG_SOCIAL;
        let long_fits = p.balance_after_credit(gigs::LONG_PAY).is_some();
        // Once the short payout is available, show progress to the optional
        // higher one without making the already-earned cash disappear.
        let goal_m = if race && earned_m >= minimum && social_ok && long_fits {
            Job::Race.distance(true)
        } else {
            minimum
        };
        let long = goal_m != minimum && earned_m >= goal_m;
        if long {
            pay = gigs::LONG_PAY;
        }
        // Needs are a start condition. A tired rider can still cash out.
        let tired = gig.is_some() && p.energy < gigs::GIG_ENERGY;
        let hungry = gig.is_some() && p.food < gigs::GIG_FOOD;
        let (ready, guidance) = match loc {
            None => (false, "Waiting for location"),
            Some((_, seat, _)) if seat != mode && mode == 1 => (false, "Finish on foot"),
            Some((_, seat, _)) if seat != mode => (false, "Finish in the driver's seat"),
            _ if p.balance_after_credit(pay).is_none() => {
                (false, "Wallet full / Spend Life cash first")
            }
            _ if earned_m < minimum && tired => (false, "Keep going / Rest before your next gig"),
            _ if earned_m < minimum && hungry => (false, "Keep going / Eat before your next gig"),
            _ if earned_m < minimum && mode == 1 => (false, "Walk farther from your start"),
            _ if earned_m < minimum => (false, "Drive farther from your start"),
            _ if long => (true, "F10 / $1,150 costs 20 Social"),
            _ if race && !social_ok => (true, "F10 / $600 now / Need 20 Social"),
            _ if race && !long_fits => (true, "F10 / $600 / No room for more"),
            _ if race => (true, "F10 / $600 now or $1,150 at 900 m"),
            _ if tired => (true, "F10 / Collect / Take a breather"),
            _ if hungry => (true, "F10 / Collect then grab a bite"),
            _ if gig.is_some() => (true, "F10 / Side gigs / Deliver on foot"),
            _ => (true, "F10 / Life / Finish shift"),
        };
        Some(Card {
            job,
            earned_m,
            goal_m,
            pay,
            guidance,
            ready,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Action, CAP, Tour, walk::HomeGuide};
    use super::*;
    use gigs::Choice::{Collect, LongRun, Start};
    use std::time::Instant;

    fn sample(x: f32, mode: u32) -> Location {
        Some(([x, 0., 3.], mode, None))
    }

    fn life() -> Life {
        Life {
            life_story: true,
            studio_mode: true,
            ..Life::default()
        }
    }

    fn check_prompt(c: Card) {
        assert!(c.ready && c.guidance.starts_with("F10"));
        assert!(c.guidance.replace("F10", "Hold Options").len() <= 42);
    }

    #[test]
    fn career_card_tracks_displacement_and_matches_each_actual_check_in() {
        for (i, (job, mode, goal, base)) in CAREERS.into_iter().enumerate() {
            let mut l = life();
            l.book.index = i;
            let p = &mut l.book.people[i];
            p.shifts[i] = 2;
            p.social = 75;
            p.change(Action::Shift, sample(0., mode)).unwrap();
            let before = l.book.clone();
            let end = goal as f32;
            let near = l.work_card(sample(end - 0.01, mode)).unwrap();
            assert_eq!(
                (near.earned_m, near.goal_m, near.ready),
                (goal - 1, goal, false)
            );
            for wrong in [3, 3 - mode] {
                let c = l.work_card(sample(end, wrong)).unwrap();
                assert!(!c.ready);
                assert!(
                    c.guidance
                        .contains(if mode == 1 { "foot" } else { "driver" })
                );
            }
            let ready = l.work_card(sample(end, mode)).unwrap();
            check_prompt(ready);
            assert_eq!((ready.job, ready.pay), (job, base + 90 + 80));
            assert!(!l.work_card(None).unwrap().ready);
            let back = l.work_card(Some(([3., 4., 300.], mode, None))).unwrap();
            assert_eq!((back.earned_m, back.ready), (5, false));
            assert_eq!(l.book, before);
            let p = &mut l.book.people[i];
            let cash = p.cash;
            p.change(Action::Shift, sample(end, mode)).unwrap();
            assert_eq!(p.cash, cash + ready.pay);
            assert!(!l.work_active() && l.work_card(sample(end, mode)).is_none());
        }
    }

    #[test]
    fn market_card_honors_wallet_capacity_and_does_not_charge_energy_twice() {
        let mut l = life();
        let p = &mut l.book.people[0];
        p.energy = gigs::GIG_ENERGY;
        p.play_gig(Start(Job::Market), sample(0., 1)).unwrap();
        assert_eq!(p.energy, 0);
        let end = sample(125., 1);
        assert!(!l.work_card(sample(125., 2)).unwrap().ready);
        assert!(!l.work_card(sample(124.99, 1)).unwrap().ready);
        l.book.people[0].cash = CAP - 399;
        let blocked = l.work_card(end).unwrap();
        assert!(!blocked.ready && blocked.guidance.contains("Wallet"));
        let p = &mut l.book.people[0];
        assert!(p.play_gig(Collect, end).is_err());
        p.cash -= 1;
        let c = l.work_card(end).unwrap();
        check_prompt(c);
        assert!(c.guidance.contains("breather"));
        assert_eq!(c.pay, 400);
        let p = &mut l.book.people[0];
        p.play_gig(Collect, end).unwrap();
        assert_eq!(p.cash, CAP);
        p.energy = 100;
        p.cash = 0;
        p.play_gig(Start(Job::Market), end).unwrap();
        let next = l.work_card(sample(0., 1)).unwrap();
        check_prompt(next);
        assert_eq!(next.pay, 425);
        l.book.people[0].food = 0;
        let hungry = l.work_card(sample(0., 1)).unwrap();
        check_prompt(hungry);
        assert!(hungry.guidance.contains("bite"));
    }

    #[test]
    fn run_keeps_short_cash_out_until_the_long_option_can_actually_pay() {
        let mut l = life();
        l.book.people[0]
            .play_gig(Start(Job::Race), sample(0., 2))
            .unwrap();
        let near = l.work_card(sample(449.99, 2)).unwrap();
        assert_eq!((near.ready, near.goal_m, near.pay), (false, 450, 600));
        for metres in [450., 899.99, 900., 925.] {
            let here = sample(metres, 2);
            let c = l.work_card(here).unwrap();
            check_prompt(c);
            assert!(!l.work_card(sample(metres, 1)).unwrap().ready);
            let long = metres >= 900.;
            assert_eq!((c.goal_m, c.pay), (900, if long { 1150 } else { 600 }));
            let mut trial = l.player().clone();
            let cash = trial.cash;
            trial
                .play_gig(if long { LongRun } else { Collect }, here)
                .unwrap();
            assert_eq!(trial.cash, cash + c.pay);
        }
        let end = sample(900., 2);
        for (social, room, why) in [(19, 1150, "Social"), (20, 1149, "room")] {
            let p = &mut l.book.people[0];
            p.social = social;
            p.cash = CAP - room;
            assert!(p.play_gig(LongRun, end).is_err());
            let c = l.work_card(end).unwrap();
            check_prompt(c);
            assert!(c.guidance.contains(why));
            assert_eq!((c.goal_m, c.pay), (450, 600));
        }
        l.book.people[0].cash = CAP - 599;
        assert!(!l.work_card(end).unwrap().ready);
    }

    #[test]
    fn card_yields_to_creator_and_home_guidance_and_clears_on_cancel_or_switch() {
        let mut l = life();
        let here = sample(0., 1);
        assert!(l.work_card(here).is_none());
        l.book.people[0].change(Action::Shift, here).unwrap();
        l.life_story = false;
        assert!(l.work_card(here).is_none());
        l.life_story = true;
        l.locked = true;
        assert!(l.work_card(here).is_none());
        l.locked = false;
        l.draft = Some(l.player().person.clone());
        assert!(l.work_card(here).is_none());
        l.draft = None;
        l.guide = Some(HomeGuide::start(Instant::now()));
        assert!(l.work_card(here).is_none());
        l.guide = None;
        l.tour = Some(Tour::start(0, [0.; 3], false, Instant::now()));
        assert!(l.work_card(here).is_none());
        l.tour = None;
        l.book.index = 1;
        assert!(l.work_card(here).is_none());
        l.book.index = 0;
        assert!(l.work_active());
        l.book.people[0].change(Action::Cancel, None).unwrap();
        assert!(l.work_card(here).is_none());
    }
}
