//! Reference points only. The directory owns a copy of the loaded route labels,
//! never a timer, a map marker, a story request or a destination for a jump.
use crate::settings::menu::{
    CONFIRM, DOWN, LEFT, RIGHT, State, UP, VISIBLE, extra_panel_at, life, routes::Routes,
};
use crate::settings::visor::LifeSite;

type Point = [f32; 3];
const GUIDE: &str = "Vice Life";
const ALL: &str = "All places";

struct Place {
    name: String,
    source: &'static str,
    xyz: Point,
    tip: &'static str,
}

fn valid([x, y, z]: Point) -> bool {
    x.abs() < 100_000.0 && y.abs() < 100_000.0 && z.abs() < 2_000.0
}

// life_site() drops stale samples. An unknown interior flag doesn't prevent
// reading a compass, but neither the compass nor the height certifies access.
fn position(sample: Option<LifeSite>) -> Option<Point> {
    match sample {
        Some((xyz, 1..=3, _)) if valid(xyz) => Some(xyz),
        _ => None,
    }
}

fn distance(here: Point, there: Point) -> f32 {
    (there[0] - here[0]).hypot(there[1] - here[1])
}

fn bearing(here: Point, there: Point) -> String {
    let m = distance(here, there);
    if m < 1.0 {
        let dz = there[2] - here[2];
        return if there[2] == 0.0 {
            "<1 m / level unknown".into()
        } else if dz.abs() > 2.0 {
            format!("<1 m / {:.0} m {}", dz.abs(), if dz > 0.0 { "above" } else { "below" })
        } else {
            "<1 m / check access".into()
        };
    }
    let angle = (there[0] - here[0]).atan2(there[1] - here[1]).to_degrees();
    let sector = (angle.rem_euclid(360.0) / 45.0).round() as usize % 8;
    let dir = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][sector];
    if m >= 1_000.0 {
        format!("{:.1} km {dir}", m / 1_000.0)
    } else {
        format!("{m:.0} m {dir}")
    }
}

impl Place {
    fn help(&self) -> String {
        let [x, y, z] = self.xyz;
        let level = if z == 0.0 { "unknown".into() } else { format!("{z:.1}") };
        format!("X {x:.1}   Y {y:.1}   Z {level}. {} Straight line only. No jump or map change.", self.tip)
    }
}

pub(in crate::settings::menu::spawn) struct Places {
    places: Vec<Place>,
    sources: Vec<&'static str>,
    source: usize,
    order: Vec<usize>,
    at: usize,
    top: usize,
}

impl Places {
    pub(in crate::settings::menu::spawn) fn open(routes: &Routes, site: Option<LifeSite>) -> Self {
        Self::from_points(routes.places(), site)
    }

    fn from_points<'a>(
        points: impl Iterator<Item = (&'a str, &'static str, Point)>,
        site: Option<LifeSite>,
    ) -> Self {
        let mut places: Vec<_> = life::STREET_GUIDE.into_iter().map(|(name, xyz, tip)| {
            Place { name: name.into(), source: GUIDE, xyz, tip }
        }).collect();
        let mut sources = vec![ALL, GUIDE];
        for (i, (name, source, xyz)) in points.enumerate() {
            if !valid(xyz) {
                continue;
            }
            if !sources.contains(&source) {
                sources.push(source);
            }
            // Keep Benchmark's original row number even if a point is out
            // of bounds or the same name occurs in two different files.
            let mut label = format!("{:02}  ", i + 1);
            label.extend(name.chars().take(30 - label.len()).map(|c| {
                if c.is_ascii_graphic() || c == ' ' { c } else { '?' }
            }));
            places.push(Place {
                name: label, source, xyz,
                tip: "Imported checkpoint. Verify the level and approach yourself. Set your own marker on an open street.",
            });
        }
        let mut page = Self { places, sources, source: 0, order: Vec::new(), at: 0, top: 0 };
        page.nearest(site);
        page
    }

    // Sort only on open, source change or an explicit refresh. Live movement
    // updates the readings without moving the highlighted name under the user.
    fn nearest(&mut self, site: Option<LifeSite>) {
        let source = self.sources[self.source];
        self.order = (0..self.places.len())
            .filter(|&i| source == ALL || self.places[i].source == source)
            .collect();
        if let Some(here) = position(site) {
            self.order.sort_by(|&i, &j| {
                distance(here, self.places[i].xyz).total_cmp(&distance(here, self.places[j].xyz))
            });
        }
        self.at = 0;
        self.top = 0;
    }

    pub(in crate::settings::menu::spawn) fn browse(&mut self, a: u32, site: Option<LifeSite>) {
        let len = self.order.len();
        match a {
            UP => self.at = (self.at + len - 1) % len,
            DOWN => self.at = (self.at + 1) % len,
            LEFT | RIGHT => {
                let n = self.sources.len();
                self.source = (self.source + if a == LEFT { n - 1 } else { 1 }) % n;
                self.nearest(site);
            }
            CONFIRM if position(site).is_some() => self.nearest(site),
            _ => return,
        }
        self.top = self.top.min(self.at).max((self.at + 1).saturating_sub(VISIBLE));
    }

    pub(in crate::settings::menu::spawn) fn show(&self, s: &State, site: Option<LifeSite>) {
        let here = position(site);
        let title = format!("Nearby places   /   {}   /   Read only", self.sources[self.source]);
        let rows = self.order.iter().skip(self.top).map(|&i| {
            let p = &self.places[i];
            let value = here.map_or_else(|| "No live position".into(), |pos| bearing(pos, p.xyz));
            (p.name.clone(), value, p.source)
        });
        let status = if here.is_none() {
            "Waiting for a live story position. Refresh nearest when connected."
        } else if self.sources.len() == 2 {
            "Add your own places with Benchmark > Reload checkpoints."
        } else {
            "Live distances. Refresh nearest to sort. Numbers match Benchmark."
        };
        extra_panel_at(s, &title, self.order.len(), rows, &self.places[self.order[self.at]].help(),
            status, (self.at, self.top));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::menu::{STUDIO_KEY, wrap};

    fn site(x: f32, y: f32) -> Option<LifeSite> {
        Some(([x, y, 3.0], 1, Some(false)))
    }

    fn selected(page: &Places) -> &Place {
        &page.places[page.order[page.at]]
    }

    #[test]
    fn four_observed_street_points_work_without_imports() {
        let routes = Routes::default();
        for (name, xyz, _) in life::STREET_GUIDE {
            let page = Places::open(&routes, Some((xyz, 2, None)));
            assert_eq!(page.order.len(), 4);
            assert_eq!(selected(&page).name, name);
            assert_eq!(selected(&page).source, GUIDE);
            assert!(wrap(&selected(&page).help(), 74).len() <= 3);
        }
        assert!(!routes.is_running());
        assert_eq!(routes.places().count(), 0);
    }

    #[test]
    fn nearest_only_reorders_on_request_and_source_filters_skip_empty_files() {
        let points = [
            ("Pier", "Local", [0.0, 0.0, 0.0]),
            ("Pier", "Kerosene", [10.0, 0.0, 4.0]),
            ("Pier", "Kerosene", [10.0, 0.0, 8.0]),
        ];
        let mut page = Places::from_points(points.into_iter(), site(0.0, 0.0));
        let other = site(10.0, 0.0);
        assert_eq!(selected(&page).name, "01  Pier");
        assert!(selected(&page).help().contains("Z unknown"));
        for a in [0, STUDIO_KEY, RIGHT | CONFIRM] {
            page.browse(a, other);
            assert_eq!(selected(&page).name, "01  Pier");
        }
        page.browse(CONFIRM, other);
        assert_eq!(selected(&page).name, "02  Pier");
        page.browse(LEFT, other);
        assert_eq!(page.order.len(), 2);
        assert_eq!(selected(&page).source, "Kerosene");
        page.browse(UP, other);
        assert_eq!(selected(&page).name, "03  Pier");
        page.browse(CONFIRM, None);
        assert_eq!(selected(&page).name, "03  Pier");
        page.browse(RIGHT, other);
        assert_eq!(page.order.len(), 7);
        page.browse(RIGHT, other);
        assert_eq!(page.order.len(), 4);
        page.browse(RIGHT, other);
        assert_eq!(page.order.len(), 1);
        assert_eq!(selected(&page).source, "Local");
    }

    #[test]
    fn horizontal_distance_does_not_certify_a_floor_or_an_arrival() {
        let here = [0.0, 0.0, 3.0];
        assert_eq!(bearing(here, [0.0, 12.0, 25.0]), "12 m N");
        assert_eq!(bearing(here, [4.0, -4.0, 3.0]), "6 m SE");
        assert_eq!(bearing(here, [-1256.0, 0.0, 0.0]), "1.3 km W");
        assert!(bearing(here, [0.0, 0.0, 0.0]).contains("unknown"));
        assert!(bearing(here, [0.0, 0.0, 30.0]).contains("27 m above"));
        assert!(bearing(here, [0.0, 0.0, -4.0]).contains("7 m below"));
        assert!(bearing(here, here).contains("check access"));
        for bad in [
            None, Some((here, 0, None)), Some((here, 4, None)),
            site(f32::NAN, 0.0), site(0.0, f32::INFINITY), site(-100_000.0, 3.0),
            Some(([10.0, 20.0, 2_000.0], 2, None)),
        ] {
            assert!(position(bad).is_none());
        }
    }

    #[test]
    fn long_lists_scroll_and_keep_original_indices_after_invalid_rows() {
        let points = (0..138).map(|n| {
            let xyz = if n == 0 { [f32::NAN; 3] } else { [-99_999.0, 99_999.0, -1_999.0] };
            ("Café east waterfront long checkpoint label", "WorldSmith", xyz)
        });
        let mut page = Places::from_points(points, None);
        page.browse(LEFT, None);
        assert_eq!(page.order.len(), 137);
        assert!(selected(&page).name.starts_with("02  Caf?"));
        page.browse(UP, None);
        assert_eq!(page.top + VISIBLE, page.order.len());
        let last = selected(&page);
        assert!(last.name.starts_with("138  Caf?"));
        assert!(last.name.len() <= 30);
        assert!(wrap(&last.help(), 74).len() <= 3);
        page.browse(DOWN, None);
        assert_eq!((page.at, page.top), (0, 0));
    }
}
