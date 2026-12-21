//! Jason's choices in the Mandy Love session. Browsing never dresses the player.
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
const GROUPS: [&str; 4] = ["Tops", "Bottoms", "Shoes", "Extras"];
// First row is a complete outfit. The four single-item rows stay independent.
pub(super) type Choices = [usize; GROUPS.len() + 1];
pub(super) const MIX_ROW: usize = GROUPS.len() + 1;
// Op 57 reserves 0x4A followed by top, bottoms and shoes keys in jason.hpp.
const MIX: u8 = 0x4A;
#[derive(Clone, Copy)]
struct Item<'a> {
    id: u32,
    name: &'a str,
    mix_key: u8,
    effect: &'static str,
}
type Catalog<'a> = [Vec<Item<'a>>; GROUPS.len()];
static CATALOG: LazyLock<Option<Catalog<'static>>> = LazyLock::new(|| parse(SOURCE));
struct Look<'a> {
    id: u32,
    name: &'a str,
    pieces: [&'a str; 3],
    effect: &'static str,
}
static LOOKS: LazyLock<Option<Vec<Look<'static>>>> = LazyLock::new(|| {
    parse_looks(LOOKS_SOURCE, CATALOG.as_ref()?)
});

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
    let mut groups = Catalog::default();
    let mut seen = std::collections::HashSet::new();
    let mut keys = std::collections::HashSet::new();
    for line in source.lines().map(str::trim) {
        if line.is_empty() || line.starts_with("//") { continue; }
        let fields = line.strip_prefix("VV_JASON_ITEM(")?.strip_suffix("\")")?;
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
        let mut pieces = [""; 3];
        let mut effect = "";
        let mut fields = parts.split(", ");
        for (group, piece) in pieces.iter_mut().enumerate() {
            let key = hash(fields.next()?)?;
            let item = groups[group].iter().find(|item| item.id == key)?;
            *piece = item.name;
            if group == 0 { effect = item.effect; }
        }
        if fields.next().is_some() { return None; }
        looks.push(Look { id, name, pieces, effect });
    }
    (!looks.is_empty()).then_some(looks)
}

pub(super) fn cycle(choices: &mut Choices, row: usize, forward: bool) {
    let len = if row == 0 {
        LOOKS.as_ref().map(Vec::len)
    } else {
        CATALOG.as_ref().and_then(|groups| groups.get(row - 1)).map(Vec::len)
    };
    if let Some(len) = len {
        choices[row] = step(choices[row], len, forward);
    }
}

pub(super) fn rows(choices: &Choices) -> Vec<Line> {
    let mut rows = Vec::with_capacity(GROUPS.len() + 4);
    if let (Some(groups), Some(looks)) = (CATALOG.as_ref(), LOOKS.as_ref()) {
        let look = &looks[choices[0]];
        rows.push(Line(
            "Jason's outfit", format!("< {} >", look.name), "wear",
            format!("{} of {}   /   {}. {} On foot as Jason, press {{select}} to wear all three. Story saves may keep this outfit.",
                choices[0] + 1, looks.len(), look.pieces.join(", "), look.effect),
            Pick::Dress(look.id, look.name),
        ));
        for (i, items) in groups.iter().enumerate() {
            let at = choices[i + 1];
            let Item { id, name, effect, .. } = items[at];
            let hint = if i < 3 {
                "Use Left/Right to build a set for Wear my mix."
            } else {
                "Extras are separate from Wear my mix."
            };
            rows.push(Line(
                GROUPS[i], format!("< {name} >"), "try",
                format!("Jason on foot   /   {} of {}. {effect} {hint} Press {{select}} to wear just this item. Story saves may keep it.", at + 1, items.len()),
                Pick::Dress(id, name),
            ));
        }
        let [top, legs, shoes] = [0, 1, 2].map(|i| groups[i][choices[i + 1]]);
        let mix = u32::from_be_bytes([MIX, top.mix_key, legs.mix_key, shoes.mix_key]);
        rows.push(Line(
            "Wear my mix", "Top + bottoms + shoes".into(), "wear / check",
            format!("{} + {} + {}. {} On foot as Jason, {{pin}} checks all three on a copy. {{select}} wears them. Story saves may keep the outfit.",
                top.name, legs.name, shoes.name, top.effect),
            Pick::Dress(mix, "your three-piece mix"),
        ));
        rows.push(Line(
            "Restore starting outfit", "Jason".into(), "restore",
            "Return to what Jason wore before your first change. Restore before switching characters or loading a save.".into(),
            Pick::Dress(0, "starting outfit"),
        ));
    }
    rows.push(Line(
        "Mandy's outfits", "Player options".into(), "open",
        "In Player, set Mandy wears to Fixed outfit or Own + game gear to use her nine presets.".into(),
        Pick::Do(Action::Wardrobe),
    ));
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
        assert_eq!(groups.each_ref().map(Vec::len), [12; 4]);
        for (index, items) in groups.iter().enumerate() {
            let row = index + 1;
            cycle(&mut picks, row, false);
            assert_eq!(picks[row], items.len() - 1);
            cycle(&mut picks, row, true);
            for &Item { id, name: label, .. } in items {
                let lines = rows(&picks);
                assert_eq!(lines[row].0, GROUPS[index]);
                assert_eq!(lines[row].1, format!("< {label} >"));
                assert!(lines[row].4 == Pick::Dress(id, label));
                cycle(&mut picks, row, true);
            }
            assert_eq!(picks, Choices::default());
        }
        cycle(&mut picks, GROUPS.len() + 1, true);
        assert_eq!(picks, Choices::default());
    }

    #[test]
    fn every_mix_previews_exactly_the_three_requested_layers() {
        let groups = CATALOG.as_ref().unwrap();
        let mut seen = std::collections::HashSet::new();
        let defaults = rows(&Choices::default());
        assert!(defaults[5].3.starts_with("White Crew Tee + Indigo Jeans + White Sneakers."));
        assert!(defaults[5].3.contains("Removes jackets and coats."));
        assert!(defaults[5].4 == Pick::Dress(0x4A01_0D19, "your three-piece mix"));
        for (i, top) in groups[0].iter().enumerate() {
            for (j, legs) in groups[1].iter().enumerate() {
                for (k, shoes) in groups[2].iter().enumerate() {
                    let lines = rows(&[4, i, j, k, 6]);
                    let mix = &lines[5];
                    let Pick::Dress(id, _) = mix.4 else { panic!("missing mix") };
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
                    }
                }
            }
        }
        assert_eq!(seen.len(), 1728);
    }

    #[test]
    fn outfits_wrap_as_one_request_and_only_reference_matching_categories() {
        let looks = LOOKS.as_ref().unwrap();
        assert_eq!(looks.len(), 12);
        let mut picks = Choices::default();
        cycle(&mut picks, 0, false);
        assert_eq!(picks[0], looks.len() - 1);
        cycle(&mut picks, 0, true);
        for look in looks {
            let lines = rows(&picks);
            assert!(lines[0].4 == Pick::Dress(look.id, look.name));
            assert!(lines[0].3.contains(&look.pieces.join(", ")));
            assert!(lines[0].1.len() <= 25);
            cycle(&mut picks, 0, true);
        }
        assert_eq!(picks, Choices::default());
        let groups = CATALOG.as_ref().unwrap();
        for invalid in [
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
