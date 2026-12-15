//! Side jobs in the dedicated Life world. A stake is paid when the gig
//! starts. Cash-outs validate the current seat and position again on confirm.
use super::*;
use std::fmt::Write;

pub(super) const STARTING_CASH: u32 = 450;
pub(super) const GIG_ENERGY: u32 = 20;
pub(super) const GIG_FOOD: u32 = 10;
pub(super) const RACE_PAY: u32 = 600;
pub(super) const LONG_PAY: u32 = 1150;
pub(super) const LONG_SOCIAL: u32 = 20;
const ENTRY: u32 = 150;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Job {
    Market,
    Race,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Choice {
    Start(Job),
    Collect,
    LongRun,
    Quit,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Record {
    deliveries: u32,
    races: u32,
    pub(super) active: Option<(Job, Point)>,
}

impl Record {
    pub(super) fn write(&self, dest: &mut String) {
        write!(dest, "{} {} ", self.deliveries, self.races).unwrap();
        if let Some((job, [x, y, z])) = self.active {
            let kind = if job == Job::Race { "race" } else { "market" };
            writeln!(dest, "{kind} {x} {y} {z}").unwrap();
        } else {
            dest.push_str("-\n");
        }
    }

    pub(super) fn read(line: &str) -> Option<Self> {
        let mut data = line.split_whitespace();
        let deliveries = data.next()?.parse().ok()?;
        let races = data.next()?.parse().ok()?;
        if deliveries > CAP || races > CAP {
            return None;
        }
        let active = match data.next()? {
            "-" => None,
            kind @ ("race" | "market") => {
                let mut origin = [0.; 3];
                for value in &mut origin {
                    *value = data.next()?.parse::<f32>().ok()?;
                    if !value.is_finite() || value.abs() > 100_000. {
                        return None;
                    }
                }
                Some((
                    if kind == "race" {
                        Job::Race
                    } else {
                        Job::Market
                    },
                    origin,
                ))
            }
            _ => return None,
        };
        data.next().is_none().then_some(Self {
            deliveries,
            races,
            active,
        })
    }
}

impl Job {
    fn position(self, loc: Location) -> Result<Point, &'static str> {
        let (pos, mode, _) = loc.ok_or(CONNECT)?;
        match (self, mode) {
            (Self::Market, 1) | (Self::Race, 2) => Ok(pos),
            (Self::Market, _) => Err("Start and finish the market run on foot."),
            (Self::Race, _) => Err("Start and finish the underground run in the driver's seat."),
        }
    }

    pub(super) fn distance(self, long: bool) -> u32 {
        match self {
            Self::Market => 125,
            Self::Race if long => 900,
            Self::Race => 450,
        }
    }
}

impl Resident {
    // The first two contacts also offer gigs. Sol only offers scout work.
    pub(super) fn contact_jobs(&self, contact: usize) -> u32 {
        self.shifts[contact]
            + match contact {
                0 => self.gigs.deliveries,
                1 => self.gigs.races,
                _ => 0,
            }
    }

    pub(super) fn party_fee(&self, home: usize) -> u32 {
        if self.upgraded[home] {
            0
        } else if (0..FRIENDS.len()).any(|i| self.contact_jobs(i) >= 3) {
            25
        } else {
            50
        }
    }

    pub(super) fn friend_note(&self, contact: usize, pay: u32) -> Option<String> {
        (self.contact_jobs(contact) == 3).then(|| {
            format!(
                "Paid ${pay}. {} is a friend! House parties now cost at most $25.",
                FRIENDS[contact]
            )
        })
    }

    pub(super) fn market_pay(&self) -> u32 {
        400 + 25 * self.gigs.deliveries.min(4)
    }

    fn gig_goal(&self) -> String {
        let Some(i) = self.homes.iter().position(Option::is_none) else {
            return "All three homes owned".into();
        };
        let (name, price) = HOMES[i];
        if self.cash >= price {
            format!("{name} ready")
        } else {
            format!("${}/${}", homes::money(self.cash), homes::money(price))
        }
    }

    pub(super) fn play_gig(
        &mut self,
        choice: Choice,
        loc: Location,
    ) -> Result<String, &'static str> {
        if let Choice::Start(job) = choice {
            if self.start.is_some() || self.gigs.active.is_some() {
                return Err("Finish or cancel the current shift or gig first.");
            }
            let pos = job.position(loc)?;
            if self.energy < GIG_ENERGY || self.food < GIG_FOOD {
                return Err("Take a breather or grab a bite first. No fee charged.");
            }
            if job == Job::Race {
                self.price(ENTRY)?;
            }
            self.energy -= GIG_ENERGY;
            self.food -= GIG_FOOD;
            self.gigs.active = Some((job, pos));
            return Ok(match job {
                Job::Market => "Kiki needs a hand. Walk 125 m from here, then reopen Side gigs.",
                Job::Race => "$150 paid. Drive 450 m to cash out, or push to 900 m for more.",
            }
            .into());
        }
        let (job, origin) = self.gigs.active.ok_or("No active gig.")?;
        if choice == Choice::Quit {
            self.gigs.active = None;
            return Ok(if job == Job::Race {
                "Run called off. The $150 entry fee stays with the crew."
            } else {
                "Market run cancelled. No pay."
            }
            .into());
        }
        let long = choice == Choice::LongRun;
        if long && job != Job::Race {
            return Err("Only the underground crew offers a long run.");
        }
        let pos = job.position(loc)?;
        if range(pos, origin) < job.distance(long) as f32 {
            return Err("Keep going. Distance is measured straight from the start.");
        }
        if long && self.social < LONG_SOCIAL {
            return Err("Need 20 Social for the long run. Take the short payout instead.");
        }
        let pay = match job {
            Job::Market => self.market_pay(),
            Job::Race if long => LONG_PAY,
            Job::Race => RACE_PAY,
        };
        self.collect_pay(pay)?;
        if job == Job::Market {
            self.gigs.deliveries = (self.gigs.deliveries + 1).min(CAP);
            self.social = (self.social + 10).min(100);
        } else {
            self.gigs.races = (self.gigs.races + 1).min(CAP);
            if long {
                self.social -= LONG_SOCIAL;
            }
        }
        self.gigs.active = None;
        let contact = if job == Job::Market { 0 } else { 1 };
        Ok(self
            .friend_note(contact, pay)
            .unwrap_or_else(|| format!("Paid ${pay}.   /   {}", self.gig_goal())))
    }

    pub(super) fn gig_link(&self, loc: Location) -> Line {
        let (value, hint) = if let Some((job, origin)) = self.gigs.active {
            let value = loc.map_or("Waiting for location".into(), |(p, _, _)| {
                format!("{} / {} m", range(p, origin) as u32, job.distance(false))
            });
            (
                value,
                "Check in to collect your pay or cancel the gig. Distance is measured straight from where you started.",
            )
        } else {
            (
                self.gig_goal(),
                "Earn a home with Kiki's market deliveries or Jo's underground runs. Three jobs with either make you friends and cut party costs.",
            )
        };
        Line(
            "Side gigs",
            value,
            "open",
            hint.into(),
            Pick::Go(PageLife::Gigs),
        )
    }

    pub(super) fn gig_status(&self) -> String {
        format!(
            "{} deliveries   /   {} runs   /   {} Social",
            self.gigs.deliveries, self.gigs.races, self.social
        )
    }

    pub(super) fn gig_rows(&self, loc: Location) -> Vec<Line> {
        use Choice::*;
        use Job::*;
        let mut rows = Vec::with_capacity(4);
        let mut add = |label: &'static str, value: String, help: &str, choice| {
            rows.push(Line(
                label,
                value,
                "review",
                help.into(),
                Pick::Do(Action::Gig(choice)),
            ));
        };
        let pay = self.market_pay();
        if let Some((job, origin)) = self.gigs.active {
            let progress = |long| {
                loc.map_or("Waiting for location".into(), |(p, _, _)| {
                    format!("{} / {} m", range(p, origin) as u32, job.distance(long))
                })
            };
            if job == Market {
                add(
                    "Deliver on foot",
                    progress(false),
                    &format!(
                        "Walk 125 m from your start. Collect ${pay} and gain 10 Social. Kiki raises your rate after each delivery up to $500."
                    ),
                    Collect,
                );
            } else {
                add(
                    "Cash out $600",
                    progress(false),
                    "Drive 450 m from your start. End the run for $600, a $450 profit. For the bigger payout, skip this and drive farther.",
                    Collect,
                );
                add(
                    "Push for $1,150",
                    progress(true),
                    "Drive 900 m from your start. Miss a night with your friends. Lose 20 Social and take $1,150, a $1,000 profit. Only one payout.",
                    LongRun,
                );
            }
            add(
                "Cancel gig",
                if job == Race { "No refund" } else { "No pay" }.into(),
                "Walk away with no payout. Energy, food and any entry fee already spent stay spent.",
                Quit,
            );
        } else {
            add(
                "Market delivery",
                format!("+${pay} / 125 m"),
                "Help Kiki at the market. Start on foot and check in 125 m away for cash and 10 Social. Costs 20 energy and 10 food. No entry fee.",
                Start(Market),
            );
            add(
                "Underground run",
                "$150 entry".into(),
                "Illegal driving gig. Start as driver. Pay $150, 20 energy and 10 food. Drive 450 m for $600 or 900 m for $1,150 and lose 20 Social. No refunds.",
                Start(Race),
            );
        }
        rows.push(Line("Homes", self.gig_goal(), "browse",
            "Your own place starts at $1,200. Select a price tier and try the door both ways on foot before you pay.".into(), Pick::Go(PageLife::Homes)));
        rows
    }
}
