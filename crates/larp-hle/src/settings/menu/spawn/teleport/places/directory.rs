//! The map index has horizontal fixes only. A row here can display a
//! bearing but cannot be converted into a Teleport command.
use super::{LifeSite, Point, bearing, position, valid};
use crate::settings::menu::{CONFIRM, DOWN, LEFT, RIGHT, State, UP, VISIBLE, extra_panel_at};
use std::sync::LazyLock;

const SOURCE: &str = include_str!("../../../../../../../../third-party/kerosene/landmarks.txt");
const GROUPS: &[(&str, &str)] = &[
    ("All", "All"),
    ("Food & Drink", "Food"),
    ("Shops", "Shops"),
    ("Gas Stations", "Gas stations"),
    ("Hotels & Motels", "Lodging"),
    ("Transport", "Transport"),
    ("Entertainment & Leisure", "Leisure"),
    ("Nature & Landmarks", "Outdoors"),
    ("Homes & Apartments", "Homes"),
    ("Services", "Services"),
    ("Emergency & Government", "Public"),
    ("Industrial & Utilities", "Industry"),
    ("Businesses & Other", "Business"),
];

struct Landmark {
    id: &'static str,
    name: &'static str,
    district: &'static str,
    area: &'static str,
    flags: &'static str,
    group: usize,
    point: Point,
}

fn parse(line: &'static str) -> Option<Landmark> {
    let mut fields = line.split('|');
    let id = fields.next()?;
    let x = fields.next()?.parse().ok()?;
    let y = fields.next()?.parse().ok()?;
    let region = fields.next()?;
    let district = fields.next()?.trim();
    let category = fields.next()?;
    let group = GROUPS.iter().position(|(title, _)| category == *title)?;
    let flags = fields.next()?;
    let name = fields.next()?;
    let area = fields.next()?;
    let point = [x, y, 0.0];
    if !valid(point)
        || name.is_empty()
        || group == 0
        || fields.next().is_some()
        || !line.is_ascii()
        || id.strip_prefix('L')?.parse::<u16>().ok()? == 0
    {
        return None;
    }
    Some(Landmark {
        id,
        name,
        group,
        point,
        area,
        flags,
        district: if district.is_empty() {
            region
        } else {
            district
        },
    })
}

// Parse once. Reopening Nearby, changing tabs or walking around never
// rescans a text file or copies the names of 1,410 destinations.
static FIXES: LazyLock<Vec<Landmark>> = LazyLock::new(|| {
    SOURCE
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
        .filter_map(parse)
        .collect()
});

pub(in crate::settings::menu) fn landmark_index() -> impl Iterator<
    Item = (
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        &'static str,
    ),
> {
    FIXES
        .iter()
        .map(|p| (p.id, p.name, GROUPS[p.group].1, p.district, p.area))
}

// Keep new or story-specific listings (including Jason's house, L266)
// out of Life until reviewed. A second flag can qualify "enterable".
fn house_lead(p: &Landmark) -> bool {
    const REVIEWED: &[&str] = &[
        "L179", "L744", "L228", "L226", "L4", "L2266", "L1383", "L182", "L221",
        "L10", "L208", "L1539", "L461", "L192", "L8", "L9", "L193", "L231",
    ];
    p.flags == "enterable" && GROUPS[p.group].0 == "Homes & Apartments" && REVIEWED.contains(&p.id)
}

/// Approximate map leads in directory order. Ignore the zero height.
/// Only a live walk can establish a usable door and room.
pub(in crate::settings::menu) fn house_leads() -> impl Iterator<Item = (&'static str, [f32; 3])> {
    FIXES
        .iter()
        .filter(|p| house_lead(p))
        .map(|p| (p.name, p.point))
}

pub(super) struct Directory {
    group: usize,
    order: Vec<usize>,
    at: usize,
    top: usize,
}

impl Directory {
    pub(super) fn open(id: Option<&str>, site: Option<LifeSite>) -> Option<Self> {
        if FIXES.is_empty() {
            return None;
        }
        let mut page = Self {
            group: 0,
            at: 0,
            top: 0,
            order: Vec::with_capacity(FIXES.len()),
        };
        page.sort(site);
        if let Some(key) = id {
            page.at = page.order.iter().position(|&i| FIXES[i].id == key)?;
            page.top = page
                .at
                .saturating_sub(VISIBLE / 2)
                .min(page.order.len().saturating_sub(VISIBLE));
        }
        Some(page)
    }

    fn sort(&mut self, site: Option<LifeSite>) {
        self.order.clear();
        self.order
            .extend((0..FIXES.len()).filter(|&i| self.group == 0 || FIXES[i].group == self.group));
        if self.order.is_empty() {
            self.group = 0;
            self.order.extend(0..FIXES.len());
        }
        if let Some([x, y, _]) = position(site) {
            // Use squared distance for sorting. Only visible rows need a compass label.
            self.order.sort_by_cached_key(|&i| {
                let [a, b, _] = FIXES[i].point;
                ((x - a).powi(2) + (y - b).powi(2)).to_bits()
            });
        }
        self.at = 0;
        self.top = 0;
    }

    pub(super) fn browse(&mut self, a: u32, site: Option<LifeSite>) {
        let len = self.order.len();
        match a {
            UP => self.at = (self.at + len - 1) % len,
            DOWN => self.at = (self.at + 1) % len,
            LEFT | RIGHT => {
                let n = GROUPS.len();
                self.group = (self.group + if a == LEFT { n - 1 } else { 1 }) % n;
                self.sort(site);
            }
            CONFIRM if position(site).is_some() => self.sort(site),
            _ => return,
        }
        self.top = self
            .top
            .min(self.at)
            .max((self.at + 1).saturating_sub(VISIBLE));
    }

    pub(super) fn target(&self) -> (&'static str, Point) {
        let p = &FIXES[self.order[self.at]];
        (p.name, p.point)
    }

    fn detail(&self) -> String {
        let p = &FIXES[self.order[self.at]];
        let [x, y, _] = p.point;
        let area = if p.area == p.district || p.area.is_empty() {
            String::new()
        } else {
            format!(" / {}", p.area)
        };
        format!(
            "{}   {}   {}{area}   X {x:.1}   Y {y:.1}",
            p.id, p.name, p.district
        )
    }

    pub(super) fn show(&self, s: &State, site: Option<LifeSite>) {
        let here = position(site);
        let title = format!(
            "City directory   /   {}   /   Kerosene",
            GROUPS[self.group].0
        );
        let rows = self.order.iter().skip(self.top).map(|&i| {
            let p = &FIXES[i];
            let value = here.map_or_else(|| p.district.into(), |pos| bearing(pos, p.point));
            let label = if p.name.len() > 30 {
                format!("{}...", &p.name[..27])
            } else {
                p.name.to_owned()
            };
            (label, value, GROUPS[p.group].1)
        });
        let flags = FIXES[self.order[self.at]].flags;
        let status = if flags.contains("closed") {
            "Listed as closed. Map estimate only. No jump or marker changes."
        } else if flags.contains("under-construction") {
            "Listed as under construction. Map estimate only. No jump or marker changes."
        } else {
            "Map estimates only. Floor and entry unknown. No jump or marker changes."
        };
        extra_panel_at(
            s,
            &title,
            self.order.len(),
            rows,
            &self.detail(),
            &super::guide_status(s, status),
            (self.at, self.top),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::menu::wrap;

    #[test]
    fn residential_leads_keep_directory_names_and_horizontal_positions() {
        let leads: Vec<_> = house_leads().collect();
        assert_eq!(leads.len(), 18);
        let mut names = std::collections::HashSet::new();
        for (name, point) in leads {
            assert!(names.insert(name));
            let p = FIXES.iter().find(|p| p.point == point).unwrap();
            assert_eq!((p.name, p.flags, point[2]), (name, "enterable", 0.0));
            assert_eq!(GROUPS[p.group].0, "Homes & Apartments");
            assert_ne!(p.id, "L266");
        }
    }

    #[test]
    fn housing_requires_a_reviewed_residence_with_no_qualifying_flags() {
        let mut p = parse("L179|1|2|R|D|Homes & Apartments|enterable|Home|A").unwrap();
        assert!(house_lead(&p));
        for flags in [
            "",
            "closed",
            "enterable,unconfirmed",
            "closed,enterable",
            "locked",
        ] {
            p.flags = flags;
            assert!(!house_lead(&p));
        }
        p.flags = "enterable";
        p.id = "L9999";
        assert!(!house_lead(&p));
        let shop = parse("L179|1|2|R|D|Shops|enterable|Shop|A").unwrap();
        assert!(!house_lead(&shop));
    }

    #[test]
    fn all_map_rows_have_an_id_category_and_readable_details() {
        let mut ids = std::collections::HashSet::new();
        let mut page = Directory::open(None, None).unwrap();
        assert_eq!(page.order.len(), 1410);
        assert_eq!(
            SOURCE
                .lines()
                .filter(|s| !s.starts_with('#') && !s.is_empty())
                .count(),
            FIXES.len()
        );
        for p in FIXES.iter() {
            assert!(ids.insert(p.id));
            assert_eq!(p.point[2], 0.0);
            assert!(GROUPS[p.group].1.len() <= 12);
            assert!(wrap(&page.detail(), 74).len() <= 3, "{}", page.detail());
            page.browse(DOWN, None);
        }
        assert_eq!((page.at, page.top), (0, 0));
        for count in [160, 216, 20, 89, 77, 89, 140, 94, 84, 59, 51, 331, 1410] {
            page.browse(RIGHT, None);
            assert_eq!(page.order.len(), count);
        }
        assert_eq!(page.group, 0);
        page.browse(LEFT, None);
        assert_eq!(page.group, GROUPS.len() - 1);
        page.browse(UP, None);
        assert_eq!(page.top + VISIBLE, page.order.len());
    }

    #[test]
    fn locate_keeps_the_exact_id_until_an_explicit_resort() {
        let here = Some((FIXES[0].point, 1, Some(false)));
        let mut page = Directory::open(Some("L1199"), here).unwrap();
        assert!(page.detail().contains("Big Day Motel"));
        assert!(page.top <= page.at && page.at < page.top + VISIBLE);
        page.browse(CONFIRM | RIGHT, here);
        page.browse(CONFIRM, None);
        assert_eq!(FIXES[page.order[page.at]].id, "L1199");
        page.browse(CONFIRM, here);
        assert_eq!(page.order[0], 0);
        assert_eq!((page.at, page.top), (0, 0));
        assert!(Directory::open(Some("L99999"), here).is_none());
        assert!(parse("L7|nan|1|Region|City|Shops||Shop|Street").is_none());
    }
}
