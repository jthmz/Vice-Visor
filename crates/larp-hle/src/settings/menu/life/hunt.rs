//! A compass for scouting homes. No offer, deed or room detection is ever
//! derived from a directory entry. Prices in local notes are informational.
use super::*;
use std::time::{Duration, Instant};

const HEADINGS: [&str; 8] = [
    "House hunt   /   Head north",
    "House hunt   /   Head northeast",
    "House hunt   /   Head east",
    "House hunt   /   Head southeast",
    "House hunt   /   Head south",
    "House hunt   /   Head southwest",
    "House hunt   /   Head west",
    "House hunt   /   Head northwest",
];

fn here(loc: Location) -> Option<(Point, u32)> {
    let (p, mode, _) = loc?;
    ((1..=3).contains(&mode) && valid(p)).then_some((p, mode))
}

fn valid([x, y, z]: Point) -> bool {
    x.abs() < 100_000. && y.abs() < 100_000. && z.abs() < 2_000.
}

struct Trip {
    point: Point,
    until: Instant,
    poll: Instant,
    hint: &'static str,
}

impl Trip {
    fn hint(point: Point, loc: Location) -> &'static str {
        let Some((pos, mode)) = here(loc) else {
            return "House hunt   /   Waiting for location";
        };
        if range(pos, point) < 30. {
            if mode != 1 {
                "House hunt   /   Park nearby and look for an open door"
            } else {
                "Look for a door   /   Back to Homes to start a free walk"
            }
        } else {
            HEADINGS[compass_index(pos, point)]
        }
    }
}

struct Lead {
    name: String,
    point: Point,
}

/// Snapshot on explicit input so a moving player never selects a different
/// address by accident. Keep the Homes cursor and Benchmark timer untouched.
pub(super) struct Hunt {
    list: Vec<Lead>,
    local: bool,
    at: usize,
    top: usize,
    trip: Option<Trip>,
}

impl Hunt {
    fn new(routes: &routes::Routes, loc: Location, local: bool) -> Option<Self> {
        let mut list: Vec<Lead> = if local {
            routes
                .places()
                .enumerate()
                .filter(|(_, (_, src, pos))| *src == "Local" && valid(*pos))
                .map(|(i, (name, _, point))| {
                    let safe: String = name
                        .chars()
                        .take(26)
                        .map(|c| {
                            if c.is_ascii_graphic() || c == ' ' {
                                c
                            } else {
                                '?'
                            }
                        })
                        .collect();
                    Lead {
                        name: format!("{:02}  {safe}", i + 1),
                        point,
                    }
                })
                .collect()
        } else {
            spawn::house_leads()
                .map(|(name, point)| Lead {
                    name: name.into(),
                    point,
                })
                .collect()
        };
        if list.is_empty() {
            return None;
        }
        if let Some((pos, _)) = here(loc) {
            list.sort_by(|a, b| range(pos, a.point).total_cmp(&range(pos, b.point)));
        }
        Some(Self {
            list,
            local,
            at: 0,
            top: 0,
            trip: None,
        })
    }

    pub(super) fn track(
        &mut self,
        now: Instant,
        observe: impl FnOnce() -> Option<(Instant, visor::LifeSite)>,
    ) {
        let Some(ref mut trip) = self.trip else {
            return;
        };
        if now >= trip.until {
            self.trip = None;
        } else if now >= trip.poll {
            trip.poll = now + Duration::from_millis(250);
            let loc = observe()
                .filter(|(sent, _)| {
                    *sent <= now && now.duration_since(*sent) <= Duration::from_millis(1500)
                })
                .map(|(_, loc)| loc);
            trip.hint = Trip::hint(trip.point, loc);
        }
    }

    pub(super) fn hint(&self) -> Option<&'static str> {
        self.trip.as_ref().map(|t| t.hint)
    }

    pub(super) fn show(&self, s: &State, loc: Location) {
        let here = here(loc);
        let title = if self.local {
            "House hunt   /   My checkpoints"
        } else {
            "House hunt   /   Residential leads"
        };
        let rows = self
            .list
            .iter()
            .enumerate()
            .skip(self.top)
            .map(|(i, lead)| {
                let value = here.map_or_else(
                    || "Waiting".into(),
                    |(pos, _)| {
                        if range(pos, lead.point) < 1. {
                            "Nearby".into()
                        } else {
                            heading(pos, lead.point)
                        }
                    },
                );
                let tag = if self.trip.as_ref().is_some_and(|t| t.point == lead.point) {
                    "stop"
                } else if self.at == i {
                    "guide"
                } else if self.local {
                    "local"
                } else {
                    "scout"
                };
                (lead.name.clone(), value, tag)
            });
        let help = if self.local {
            "Your own checkpoints. Names and prices are notes only. Select for a compass, then return to Homes to test a real doorway."
        } else {
            "Approximate city locations. Access varies. Select to follow a compass for 15 minutes. At an open door, go back to Homes and choose a free tour."
        };
        let status = self
            .hint()
            .unwrap_or("Scouting is free. No change to your wallet, home or GPS.");
        extra_panel_at(
            s,
            title,
            self.list.len(),
            rows,
            help,
            status,
            (self.at, self.top),
        );
    }
}

pub(super) fn act(s: &mut State, a: u32, loc: Location) {
    let l = &mut s.menu.life;
    let Some(h) = &mut l.hunt else {
        if l.tour.is_some() || l.guide.is_some() || l.starter.is_some() {
            s.menu.note = Some("Finish or stop the current walk first.".into());
        } else if a == PIN {
            l.hunt = Hunt::new(&s.menu.routes, loc, false);
        }
        return;
    };
    let n = h.list.len();
    match a {
        BACK => l.hunt = None,
        PREV_PAGE | NEXT_PAGE | LEFT | RIGHT => {
            l.hunt = None;
            navigate(s, a, 0);
        }
        PIN => {
            if let Some(next) = Hunt::new(&s.menu.routes, loc, !h.local) {
                l.hunt = Some(next);
            } else {
                s.menu.note =
                    Some("Add checkpoints.txt, then choose Bench > Reload checkpoints.".into());
            }
        }
        UP | DOWN => {
            h.at = step(h.at, n, a == DOWN);
            h.top = h.top.min(h.at).max((h.at + 1).saturating_sub(VISIBLE));
        }
        CONFIRM => {
            let point = h.list[h.at].point;
            if h.trip.as_ref().is_some_and(|t| t.point == point) {
                h.trip = None;
                s.menu.note = Some("House hunt directions stopped.".into());
            } else {
                let now = Instant::now();
                h.trip = Some(Trip {
                    point,
                    until: now + Duration::from_secs(900),
                    poll: now,
                    hint: Trip::hint(point, loc),
                });
                close_with(s, CONFIRM);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ignore_unavailable_or_invalid_locations() {
        assert_eq!(here(None), None);
        for mode in [0, 4, u32::MAX] {
            assert_eq!(here(Some(([0.; 3], mode, Some(false)))), None);
        }
        assert_eq!(here(Some(([f32::NAN, 1., 1.], 1, None))), None);
        for mode in 1..=3 {
            assert_eq!(here(Some(([1.; 3], mode, None))), Some(([1.; 3], mode)));
        }
    }
}
