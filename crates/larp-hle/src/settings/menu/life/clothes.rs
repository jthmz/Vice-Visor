//! Independent Jason and Mandy selections. Browsing never dresses the player.
use super::{Action, Line, Pick, step};
use std::sync::LazyLock;

const SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../plugins/vice-visor/jason_items.hpp"
));
const LOOKS_SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../plugins/vice-visor/jason_looks.hpp"
));
const MANDY_SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../plugins/vice-visor/mandy_items.hpp"
));
const COLORS_SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../plugins/vice-visor/quick_colors.hpp"
));
type Color = (&'static str, &'static str);

// A quick pick has a short menu nickname and a catalog product/dye pair.
// Join by garment ID. Do not rely on either menu's display order.
static COLORS: LazyLock<std::collections::BTreeMap<u32, Color>> = LazyLock::new(|| {
    COLORS_SOURCE.lines().filter_map(|line| {
        let body = line.strip_prefix("VV_COLOR(0x")?.strip_suffix("\")")?;
        let (id, rest) = body.split_once(", \"")?;
        let (product, color) = rest.split_once("\", \"")?;
        Some((u32::from_str_radix(id, 16).ok()?, (product, color)))
    }).collect()
});
const GROUPS: [&str; 4] = ["Tops", "Bottoms", "Shoes", "Extras"];
// First row is a complete outfit. The four single-item rows stay independent.
pub(super) type Choices = [usize; GROUPS.len() + 1];
pub(super) const MIX_ROW: usize = GROUPS.len() + 1;
// The random preview is last in each wardrobe. It never overwrites the
// player's manual mix or advances on redraw, checking or wearing.
pub(super) const STORE_ROW: usize = MIX_ROW + 3;
pub(super) const RANDOM_ROW: usize = MIX_ROW + 5;
pub(super) type Roll = [usize; 3];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Selection {
    pub(super) choices: Choices,
    pub(super) random: Option<Roll>,
}

// Both lists use identical slots except that the Jason list starts with
// his named presets. Mandy's existing presets stay in Player.
pub(super) fn slot(row: usize, mandy: bool) -> usize {
    row.saturating_add(usize::from(mandy))
}

// Ops 57 and 62 use 0x4A followed by their own top, bottoms and shoes keys.
const MIX: u8 = 0x4A;
// Stable top, bottoms and shoes keys from jason_items.hpp. These are named
// combinations of existing pieces, so an installed mix-capable plugin can
// check or wear them as a single request without a new selection ID.
const EXTRA_LOOKS: &[(&str, [u8; 3])] = &[
    ("Midnight Mile", [11, 14, 31]),
    ("Coast Road", [1, 15, 26]),
    ("Harbor Club", [6, 17, 34]),
    ("Courtside", [10, 22, 25]),
    ("Paddock Pass", [3, 20, 27]),
    ("Beach Patrol", [2, 24, 36]),
    ("Back Roads", [8, 13, 30]),
    ("Island Time", [7, 23, 35]),
    ("Sunrise Sprint", [4, 19, 29]),
    ("Game Night", [5, 15, 32]),
    ("Bike Meet", [12, 21, 28]),
    ("Campfire", [9, 18, 30]),
    ("White Sands", [1, 17, 35]),
    ("Southbound", [8, 14, 28]),
    ("First Serve", [4, 22, 26]),
    ("Last Call", [7, 14, 34]),
    ("Race Day", [12, 20, 32]),
    ("Open Gym", [5, 19, 29]),
    ("Canal Walk", [2, 16, 33]),
    ("Trail Crew", [3, 18, 31]),
    ("Street Lights", [11, 13, 27]),
    ("Bleacher Seats", [10, 15, 26]),
    ("Poolside", [9, 23, 36]),
    ("Sunset Cruise", [6, 16, 25]),
];

#[derive(Clone, Copy)]
struct Item<'a> {
    id: u32,
    name: &'a str,
    mix_key: u8,
    effect: &'static str,
}
type Catalog<'a> = [Vec<Item<'a>>; GROUPS.len()];
static CATALOG: LazyLock<Option<Catalog<'static>>> = LazyLock::new(|| parse(SOURCE));
static MANDY: LazyLock<Option<Catalog<'static>>> =
    LazyLock::new(|| parse_items(MANDY_SOURCE, "VV_MANDY_ITEM("));

fn catalog(mandy: bool) -> Option<&'static Catalog<'static>> {
    if mandy { MANDY.as_ref() } else { CATALOG.as_ref() }
}

pub(in crate::settings::menu) struct QuickPick {
    pub(in crate::settings::menu) slot: usize,
    pub(in crate::settings::menu) choice: usize,
    pub(in crate::settings::menu) label: &'static str,
    pub(in crate::settings::menu) color: &'static str,
    pub(in crate::settings::menu) group: &'static str,
    pub(in crate::settings::menu) alias: &'static str,
}

pub(super) fn quick_picks(mandy: bool) -> impl Iterator<Item = QuickPick> {
    let pieces = catalog(mandy).into_iter().flatten().enumerate().flat_map(|(index, items)| {
        items.iter().enumerate().map(move |(choice, piece)| {
            let (label, color) = COLORS.get(&piece.id).copied().unwrap_or((piece.name, GROUPS[index]));
            QuickPick { slot: index + 1, choice, label, color, group: GROUPS[index], alias: piece.name }
        })
    });
    let looks = LOOKS.as_ref().filter(|_| !mandy).into_iter().flatten().enumerate()
        .map(|(choice, look)| QuickPick {
            slot: 0, choice, label: look.name, color: "Named outfit", group: "Outfits", alias: "",
        });
    pieces.chain(looks)
}

#[test]
fn quick_colors_and_named_presets_cover_both_wardrobes_by_identity() {
    assert_eq!(COLORS.len(), 400);
    let mut seen = std::collections::BTreeSet::new();
    for mandy in [true, false] {
        for piece in catalog(mandy).unwrap().iter().flatten() {
            assert!(seen.insert(piece.id));
            let &(product, color) = COLORS.get(&piece.id).unwrap();
            assert!(!product.is_empty() && product.is_ascii() && product.len() <= 31);
            assert!(!color.is_empty() && color.is_ascii() && color.len() <= 31);
        }
        assert_eq!(quick_picks(mandy).count(), if mandy { 304 } else { 96 + 36 });
    }
    assert_eq!(seen.len(), 400);
    assert_eq!(COLORS[&0xC7FF_B6A3], ("777 Crop Top", "Black"));
}
struct Look<'a> {
    id: u32,
    mix: u32,
    name: &'a str,
    pieces: [&'a str; 3],
    effect: &'static str,
}
static LOOKS: LazyLock<Option<Vec<Look<'static>>>> = LazyLock::new(|| {
    parse_looks(LOOKS_SOURCE, CATALOG.as_ref()?)
});

fn mix_id([top, legs, shoes]: [Item<'_>; 3]) -> u32 {
    u32::from_be_bytes([MIX, top.mix_key, legs.mix_key, shoes.mix_key])
}

// Slots persist catalog keys. Only the live catalog can turn them into
// positions in the menu, and only within the matching lead and layer.
pub(super) fn resolve(keys: [u8; 3], mandy: bool) -> Option<(Roll, [&'static str; 3])> {
    let groups = catalog(mandy)?;
    let find = |i: usize| groups[i].iter().position(|piece| piece.mix_key == keys[i]);
    let picks = [find(0)?, find(1)?, find(2)?];
    Some((picks, [0, 1, 2].map(|i| groups[i][picks[i]].name)))
}

// Pick each layer from its entire catalog, skipping only its last preview.
// Sampling without retries also works if a category has just one item.
fn draw(count: usize, previous: Option<usize>, sample: usize) -> usize {
    if count == 1 { return 0; }
    let next = sample % (count - usize::from(previous.is_some()));
    next + usize::from(previous.is_some_and(|old| next >= old))
}

pub(super) fn shuffle(previous: Option<Roll>, mandy: bool) -> Option<Roll> {
    use std::hash::{BuildHasher, RandomState};
    let groups = catalog(mandy)?;
    let seed = RandomState::new();
    Some([0, 1, 2].map(|i| {
        draw(groups[i].len(), previous.map(|roll| roll[i]), seed.hash_one(i) as usize)
    }))
}

impl<'a> Look<'a> {
    fn new(name: &'a str, parts: [Item<'a>; 3], original: Option<u32>) -> Self {
        let mix = mix_id(parts);
        Self {
            id: original.unwrap_or(mix),
            mix,
            name,
            pieces: parts.map(|piece| piece.name),
            effect: parts[0].effect,
        }
    }
}

// The plugin only accepts the check flag on a mix. Keep the original
// selection IDs for wearing the first twelve outfits on older plugins.
pub(super) fn check_id(id: u32) -> Option<u32> {
    if id >> 24 == u32::from(MIX) {
        return Some(id);
    }
    LOOKS.as_ref()?.iter().find(|look| look.id == id).map(|look| look.mix)
}

pub(super) fn summary() -> String {
    match (CATALOG.as_ref(), LOOKS.as_ref()) {
        (Some(groups), Some(looks)) => {
            let items = groups.iter().map(Vec::len).sum::<usize>();
            format!("{} outfits / {items} items", looks.len())
        }
        _ => "Catalog unavailable".into(),
    }
}

fn hash(field: &str) -> Option<u32> {
    let digits = field.strip_prefix("0x")?;
    if digits.len() != 8 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(digits, 16).ok().filter(|&id| id != 0)
}

// The same layer drives clear_conflicts in the plugin. Describe its scope
// without guessing which items are currently worn or loaded in the game.
fn layer(kind: &str) -> Option<(usize, &'static str)> {
    Some(match kind {
        "shirt" => (0, "Removes jackets and coats."),
        "jacket" => (0, "Keeps the shirt underneath."),
        "legs" => (1, "Replaces pants or shorts."),
        "shoes" => (2, "Replaces shoes or boots."),
        "hat" => (3, "Replaces headwear."),
        "eyewear" => (3, "Replaces glasses or goggles."),
        "chain" => (3, "Replaces necklaces or neckwear."),
        "watch" => (3, "Replaces the watch."),
        "gloves" => (3, "Replaces gloves."),
        _ => return None,
    })
}

// Never expose a partial menu if the two readers disagree.
fn parse(source: &str) -> Option<Catalog<'_>> {
    parse_items(source, "VV_JASON_ITEM(")
}

fn parse_items<'a>(source: &'a str, prefix: &str) -> Option<Catalog<'a>> {
    let mut groups = Catalog::default();
    let mut seen = std::collections::HashSet::new();
    let mut keys = std::collections::HashSet::new();
    for line in source.lines().map(str::trim) {
        if line.is_empty() || line.starts_with("//") { continue; }
        let fields = line.strip_prefix(prefix)?.strip_suffix("\")")?;
        let (id, fields) = fields.split_once(", ")?;
        let (variant, fields) = fields.split_once(", ")?;
        let (kind, fields) = fields.split_once(", ")?;
        let (key, name) = fields.split_once(", \"")?;
        let id = hash(id)?;
        hash(variant)?;
        let (index, effect) = layer(kind)?;
        let mix_key = key.parse::<u8>().ok()?;
        if key != mix_key.to_string() || (index < 3) != (mix_key != 0)
            || (mix_key != 0 && !keys.insert(mix_key)) || id >> 24 == u32::from(MIX)
        { return None; }
        // The value column fits 25 characters, including both arrows.
        if !seen.insert(id) || name.is_empty() || name.len() > 21 || name.trim() != name
            || !name.bytes().all(|b| b == b' ' || b.is_ascii_graphic())
            || name.contains(['"', '\\', '{', '}'])
        {
            return None;
        }
        groups[index].push(Item { id, name, mix_key, effect });
    }
    groups.iter().all(|group| !group.is_empty()).then_some(groups)
}

fn parse_looks<'a>(source: &'a str, groups: &Catalog<'a>) -> Option<Vec<Look<'a>>> {
    let mut looks = Vec::new();
    let mut seen: std::collections::HashSet<_> = groups.iter().flatten().map(|item| item.id).collect();
    for line in source.lines().map(str::trim) {
        if line.is_empty() || line.starts_with("//") { continue; }
        let fields = line.strip_prefix("VV_JASON_LOOK(")?.strip_suffix(')')?;
        let (id, fields) = fields.split_once(", \"")?;
        let (name, parts) = fields.split_once("\", ")?;
        let id = hash(id)?;
        if id >> 24 == u32::from(MIX) || !seen.insert(id) || name.trim() != name || name.is_empty() || name.len() > 21
            || !name.bytes().all(|b| b == b' ' || b.is_ascii_alphanumeric())
        {
            return None;
        }
        let mut fields = parts.split(", ");
        let mut part = |group: usize| {
            let key = hash(fields.next()?)?;
            groups[group].iter().find(|item| item.id == key).copied()
        };
        let parts = [part(0)?, part(1)?, part(2)?];
        if fields.next().is_some() { return None; }
        looks.push(Look::new(name, parts, Some(id)));
    }
    if looks.is_empty() { return None; }
    for &(name, keys) in EXTRA_LOOKS {
        let part = |group: usize| {
            groups[group].iter().find(|item| item.mix_key == keys[group]).copied()
        };
        looks.push(Look::new(name, [part(0)?, part(1)?, part(2)?], None));
    }
    let mut names = std::collections::HashSet::new();
    let mut mixes = std::collections::HashSet::new();
    looks.iter().all(|look| names.insert(look.name) && mixes.insert(look.mix)).then_some(looks)
}

pub(super) fn cycle(choices: &mut Choices, row: usize, forward: bool, mandy: bool, skip: bool) {
    let len = if row == 0 {
        LOOKS.as_ref().map(Vec::len)
    } else {
        catalog(mandy).and_then(|groups| groups.get(row - 1)).map(Vec::len)
    };
    if let Some(len) = len {
        choices[row] = if skip { (choices[row] + 10) % len } else { step(choices[row], len, forward) };
    }
}

pub(super) fn rows(choices: &Choices, roll: Option<Roll>, mandy: bool) -> Vec<Line> {
    let mut rows = Vec::with_capacity(RANDOM_ROW + 1);
    if !mandy && let Some(looks) = LOOKS.as_ref() {
        let look = &looks[choices[0]];
        rows.push(Line(
            "Jason's outfit", format!("< {} >", look.name), "wear / check",
            format!("{} of {}   /   {}. {} On foot as Jason, {{pin}} checks on a copy. {{select}} wears all three. Story saves may keep it.",
                choices[0] + 1, looks.len(), look.pieces.join(", "), look.effect),
            Pick::Dress(look.id, look.name),
        ));
    }
    let groups = catalog(mandy).filter(|_| mandy || LOOKS.is_some());
    let who = if mandy { "Mandy" } else { "Jason" };
    if let Some(groups) = groups {
        for (i, items) in groups.iter().enumerate() {
            let at = choices[i + 1];
            let Item { id, name, effect, .. } = items[at];
            let (product, color) = COLORS.get(&id).copied().unwrap_or((name, GROUPS[i]));
            let action = if mandy { "Mandy on foot, Own + game gear." } else { "Jason on foot." };
            let help = format!("{} of {}. {product} / {color}. {effect} {action} {{pin}} checks a copy. {{select}} wears it. Restore before saving.", at + 1, items.len());
            rows.push(Line(
                GROUPS[i], format!("< {name} >"), "wear / check",
                help,
                Pick::Dress(id, name),
            ));
        }
        let [top, legs, shoes] = [0, 1, 2].map(|i| groups[i][choices[i + 1]]);
        let mix = mix_id([top, legs, shoes]);
        let help = if mandy {
            format!("{} + {} + {}. Mandy on foot, Own + game gear. {{pin}} checks a copy. {{select}} wears all three. Restore before saving or changing presets.",
                top.name, legs.name, shoes.name)
        } else {
            format!("{} + {} + {}. {} On foot as Jason, {{pin}} checks all three on a copy. {{select}} wears them. Story saves may keep the outfit.",
                top.name, legs.name, shoes.name, top.effect)
        };
        rows.push(Line(
            "Wear my mix", "Top + bottoms + shoes".into(), "wear / check",
            help,
            Pick::Dress(mix, "your three-piece mix"),
        ));
        rows.push(Line(
            "Restore starting outfit", who.into(), "restore",
            format!("Return to what {who} wore before your first change. Restore before saving, changing presets, switching characters or loading a save."),
            Pick::Dress(0, "starting outfit"),
        ));
    }
    rows.push(Line(
        "Mandy's outfits", "Presets + shuffle".into(), "open",
        "In Player, choose Mandy's outfit or Shuffle Mandy outfit. Restore store clothes first. Her nine presets use Fixed outfit or Own + game gear.".into(),
        Pick::Do(Action::Wardrobe),
    ));
    rows.push(Line(
        "More store items", if mandy { "1,551 more choices" } else { "2,000 more choices" }.into(), "open",
        "Choose a category, item and color, or press Up twice for Styled outfits. Preview a set and edit individual pieces. Checking a copy leaves your character unchanged. Visual fit varies.".into(),
        Pick::Go(super::PageLife::Store),
    ));
    rows.push(if mandy {
        Line("Jason's clothes", summary(), "open",
            "Browse Jason's wardrobe without switching characters. Restore Mandy's outfit before leaving her.".into(), Pick::OtherWardrobe)
    } else {
        let count = MANDY.as_ref().map_or_else(
            || "Catalog unavailable".to_owned(),
            |items| format!("{} quick / 1,551 more", items.iter().map(Vec::len).sum::<usize>()),
        );
        Line("Mandy store clothes", count, "open",
            "Browse Mandy's store items and random outfits. To wear them, stand on foot as Mandy and set Player > Mandy wears to Own + game gear. Restore before saving or changing presets.".into(), Pick::OtherWardrobe)
    });
    if let (Some(groups), Some(roll)) = (groups, roll) {
        let [top, legs, shoes] = [0, 1, 2].map(|i| groups[i][roll[i]]);
        let hint = if mandy {
            "Mandy on foot, Own + game gear. Restore before saving or changing presets."
        } else {
            "Jason on foot. Story saves may keep it."
        };
        rows.push(Line(
            "Random outfit", format!("< {} >", top.name), "wear / check",
            format!("{} + {} + {}. Left/Right reshuffles. {{pin}} checks a copy. {{select}} wears it. {hint}",
                top.name, legs.name, shoes.name),
            Pick::Dress(mix_id([top, legs, shoes]), "your random outfit"),
        ));
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::super::prompts::Device;
    use super::*;

    #[test]
    fn all_four_groups_wrap_independently_and_keep_the_exact_item_id() {
        let groups = CATALOG.as_ref().expect("invalid shared Jason catalog");
        let mut picks = Choices::default();
        assert!(groups.iter().all(|items| items.len() >= 12));
        for (index, items) in groups.iter().enumerate() {
            let row = index + 1;
            cycle(&mut picks, row, false, false, false);
            assert_eq!(picks[row], items.len() - 1);
            cycle(&mut picks, row, true, false, false);
            for &Item { id, name: label, .. } in items {
                let lines = rows(&picks, None, false);
                assert_eq!(lines[row].0, GROUPS[index]);
                assert_eq!(lines[row].1, format!("< {label} >"));
                assert_eq!(lines[row].2, "wear / check");
                assert!(lines[row].3.contains("{pin} checks a copy"));
                let help = Device::PlayStation.help(&lines[row].3);
                assert!(super::super::wrap(&help, 74).len() <= 3, "{help}");
                assert!(lines[row].4 == Pick::Dress(id, label));
                cycle(&mut picks, row, true, false, false);
            }
            assert_eq!(picks, Choices::default());
        }
        cycle(&mut picks, GROUPS.len() + 1, true, false, false);
        assert_eq!(picks, Choices::default());
    }

    #[test]
    fn shuffle_can_reach_every_piece_and_never_repeats_the_previous_layer() {
        assert_eq!(draw(1, Some(0), 0), 0);
        let groups = CATALOG.as_ref().unwrap();
        for group in &groups[..3] {
            let n = group.len();
            assert!((0..n).all(|i| draw(n, None, i) == i));
            for last in 0..n {
                let choices = (0..n - 1).map(|i| draw(n, Some(last), i));
                assert!(choices.eq((0..n).filter(|&i| i != last)));
            }
        }
        for mandy in [false, true] {
            let groups = catalog(mandy).unwrap();
            let mut roll = shuffle(None, mandy).unwrap();
            for _ in 0..128 {
                let previous = roll;
                roll = shuffle(Some(previous), mandy).unwrap();
                for i in 0..3 {
                    assert_ne!(previous[i], roll[i]);
                    assert!(roll[i] < groups[i].len());
                }
            }
        }
    }

    #[test]
    fn mandy_store_rows_wrap_and_map_every_item_to_the_correct_slot() {
        let groups = MANDY.as_ref().expect("invalid Mandy catalog");
        assert_eq!(groups.each_ref().map(Vec::len), [80, 80, 80, 64]);
        let mut choices = Choices::default();
        for (i, group) in groups.iter().enumerate() {
            for item in group {
                let lines = rows(&choices, Some([79; 3]), true);
                assert_eq!(lines[i].0, GROUPS[i]);
                assert_eq!(lines[i].2, "wear / check");
                assert!(lines[i].3.contains("{pin} checks a copy"));
                assert!(lines[i].4 == Pick::Dress(item.id, item.name));
                assert!(lines[MIX_ROW - 1].3.contains(item.name) == (i < 3));
                assert!(lines[RANDOM_ROW - 1].4 == Pick::Dress(0x4A50_A0F0, "your random outfit"));
                for line in &lines {
                    assert!(line.1.len() <= 25);
                    let help = Device::PlayStation.help(&line.3);
                    assert!(super::super::wrap(&help, 74).len() <= 3, "{help}");
                }
                cycle(&mut choices, slot(i, true), true, true, false);
            }
            assert_eq!(choices, Choices::default());
        }
    }

    #[test]
    fn every_mix_previews_exactly_the_three_requested_layers() {
        let groups = CATALOG.as_ref().unwrap();
        let mut seen = std::collections::HashSet::new();
        let defaults = rows(&Choices::default(), None, false);
        assert!(defaults[5].3.starts_with("White Crew Tee + Indigo Jeans + White Sneakers."));
        assert!(defaults[5].3.contains("Removes jackets and coats."));
        assert!(defaults[5].4 == Pick::Dress(0x4A01_0D19, "your three-piece mix"));
        for (i, top) in groups[0].iter().enumerate() {
            for (j, legs) in groups[1].iter().enumerate() {
                for (k, shoes) in groups[2].iter().enumerate() {
                    let lines = rows(&[4, i, j, k, 6], Some([i, j, k]), false);
                    let mix = &lines[5];
                    let Pick::Dress(id, _) = mix.4 else { panic!("missing mix") };
                    let random = &lines[RANDOM_ROW];
                    assert!(random.4 == Pick::Dress(id, "your random outfit"));
                    assert_eq!(random.1, format!("< {} >", top.name));
                    assert!(random.1.len() <= 25);
                    assert!(random.3.starts_with(&format!("{} + {} + {}.", top.name, legs.name, shoes.name)));
                    assert!(seen.insert(id));
                    assert_eq!(id.to_be_bytes(), [0x4A, top.mix_key, legs.mix_key, shoes.mix_key]);
                    assert!(mix.3.starts_with(&format!("{} + {} + {}. {}", top.name, legs.name, shoes.name, top.effect)));
                    assert!(!mix.3.contains(groups[3][6].name));
                    for (device, key) in [
                        (Device::Keyboard, "F"), (Device::Xbox, "Y"), (Device::PlayStation, "Triangle"),
                    ] {
                        let help = device.help(&mix.3);
                        assert!(help.contains(&format!("{key} checks all three on a copy.")));
                        assert!(super::super::wrap(&help, 74).len() <= 3);
                        let help = device.help(&random.3);
                        assert!(help.contains(&format!("{key} checks a copy.")));
                        assert!(super::super::wrap(&help, 74).len() <= 3, "{help}");
                    }
                }
            }
        }
        assert_eq!(seen.len(), groups[..3].iter().map(Vec::len).product::<usize>());
    }

    #[test]
    fn outfits_wrap_as_one_request_and_only_reference_matching_categories() {
        let looks = LOOKS.as_ref().unwrap();
        let groups = CATALOG.as_ref().unwrap();
        assert_eq!(looks.len(), 36);
        assert_eq!(summary(), format!("36 outfits / {} items", groups.iter().flatten().count()));
        assert_eq!(check_id(0), None);
        assert!(groups.iter().flatten().all(|item| check_id(item.id).is_none()));
        let mut checked = std::collections::HashSet::new();
        let mut picks = Choices::default();
        cycle(&mut picks, 0, false, false, false);
        assert_eq!(picks[0], looks.len() - 1);
        cycle(&mut picks, 0, true, false, false);
        for (n, look) in looks.iter().enumerate() {
            let lines = rows(&picks, None, false);
            assert!(lines[0].4 == Pick::Dress(look.id, look.name));
            assert!(lines[0].3.contains(&look.pieces.join(", ")));
            assert!(lines[0].1.len() <= 25);
            for device in [Device::Keyboard, Device::Xbox, Device::PlayStation] {
                let help = device.help(&lines[0].3);
                assert!(!help.contains('{') && super::super::wrap(&help, 74).len() <= 3, "{help}");
            }
            let mix = check_id(look.id).unwrap();
            assert!(checked.insert(mix));
            assert_eq!(look.id, if n < 12 { 0x101 + n as u32 } else { mix });
            let [prefix, top, legs, shoes] = mix.to_be_bytes();
            assert_eq!(prefix, 0x4A);
            for (i, key) in [top, legs, shoes].into_iter().enumerate() {
                let picked = groups[i].iter().find(|item| item.mix_key == key).unwrap();
                assert_eq!(picked.name, look.pieces[i]);
            }
            cycle(&mut picks, 0, true, false, false);
        }
        assert_eq!(picks, Choices::default());
        for invalid in [
            LOOKS_SOURCE.replace("Ocean Drive", "Midnight Mile"),
            LOOKS_SOURCE.replace("0x0CDBDA20, 0xB2C8256D, 0xED1C2082", "0xB8D6C42A, 0x4F1FD997, 0xC906E1C8"),
            LOOKS_SOURCE.replace("0x00000101", "0x4A010D19"),
            LOOKS_SOURCE.replace("0x00000101", "0x00000102"),
            LOOKS_SOURCE.replace("0x00000101", "0xAFEC22C6"),
            LOOKS_SOURCE.replace("0x0CDBDA20", "0xED1C2082"),
            LOOKS_SOURCE.replace("0x0CDBDA20", "0xFFFFFFFF"),
            LOOKS_SOURCE.replace(", 0xED1C2082)", ")"),
            LOOKS_SOURCE.replace("0xED1C2082)", "0xED1C2082, 0xA9AE6F62)"),
        ] {
            assert!(parse_looks(&invalid, groups).is_none());
        }
        let mut retired = groups.clone();
        retired[2].retain(|item| item.mix_key != 34); // Black Oxfords, only used by new presets.
        assert!(parse_looks(LOOKS_SOURCE, &retired).is_none());
    }

    #[test]
    fn dirt_circuit_uses_separates_that_can_be_worn_together() {
        // Jason's motocross pants eject both the Atomic tee and the matching
        // jersey on 1.0.2.1, even though the outfit request reports success.
        let groups = CATALOG.as_ref().unwrap();
        assert!(!groups[1].iter().any(|item| item.id == 0x12C94970));
        let dirt = LOOKS.as_ref().unwrap().iter().find(|look| look.id == 0x103).unwrap();
        assert_eq!(dirt.pieces, ["Atomic Racing Tee", "Black Slim Cargos", "Yellow Eris High Tops"]);
    }

    #[test]
    fn one_bad_row_rejects_the_entire_catalog() {
        assert!(parse("").is_none());
        assert!(parse(SOURCE.lines().find(|l| l.starts_with("VV_JASON_ITEM")).unwrap()).is_none());
        for bad in [
            "VV_JASON_ITEM(0x00000000, 0x44E21C90, shirt, 37, \"Reserved\")",
            "VV_JASON_ITEM(0xAFEC22C6, 0x44E21C90, shoes, 37, \"Duplicate ID\")",
            "VV_JASON_ITEM(0x4A010D19, 0x44E21C90, shoes, 37, \"Mix collision\")",
            "VV_JASON_ITEM(0x123456789, 0x44E21C90, shirt, 37, \"Wide\")",
            "VV_JASON_ITEM(0x12345678, 0xZZZZZZZZ, shirt, 37, \"Bad variant\")",
            "VV_JASON_ITEM(0x12345678, 0x44E21C90, hair, 37, \"Other group\")",
            "VV_JASON_ITEM(0x12345678, 0x44E21C90, shirt, 0, \"Missing key\")",
            "VV_JASON_ITEM(0x12345678, 0x44E21C90, shirt, 1, \"Duplicate key\")",
            "VV_JASON_ITEM(0x12345678, 0x44E21C90, hat, 37, \"Accessory key\")",
            "VV_JASON_ITEM(0x12345678, 0x44E21C90, shirt, 037, \"Octal key\")",
            "VV_JASON_ITEM(0x12345678, 0x44E21C90, shirt, 37, \"\")",
            "VV_JASON_ITEM(0x12345678, 0x44E21C90, shirt, 37, \"A\", \"B\")",
            "VV_JASON_ITEM(0x12345678, 0x44E21C90, shirt, 37, \"Shirt\") suffix",
        ] {
            assert!(parse(&format!("{SOURCE}\n{bad}")).is_none(), "{bad}");
        }
    }
}
