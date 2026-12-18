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
type Catalog<'a> = [Vec<(u32, &'a str)>; GROUPS.len()];
static CATALOG: LazyLock<Option<Catalog<'static>>> = LazyLock::new(|| parse(SOURCE));
struct Look<'a> {
    id: u32,
    name: &'a str,
    pieces: [&'a str; 3],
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

// The plugin uses the variant as well. Only the unique item ID crosses the
// request queue. Never expose a partial menu if the two readers disagree.
fn parse(source: &str) -> Option<Catalog<'_>> {
    let mut groups = Catalog::default();
    let mut seen = std::collections::HashSet::new();
    for line in source.lines().map(str::trim) {
        if line.is_empty() || line.starts_with("//") { continue; }
        let fields = line.strip_prefix("VV_JASON_ITEM(")?.strip_suffix("\")")?;
        let (id, fields) = fields.split_once(", ")?;
        let (variant, fields) = fields.split_once(", \"")?;
        let (group, name) = fields.split_once("\", \"")?;
        let id = hash(id)?;
        hash(variant)?;
        let index = GROUPS.iter().position(|&g| g == group)?;
        // The value column fits 25 characters, including both arrows.
        if !seen.insert(id) || name.is_empty() || name.len() > 21 || name.trim() != name
            || !name.bytes().all(|b| b == b' ' || b.is_ascii_graphic())
            || name.contains(['"', '\\', '{', '}'])
        {
            return None;
        }
        groups[index].push((id, name));
    }
    groups.iter().all(|group| !group.is_empty()).then_some(groups)
}

fn parse_looks<'a>(source: &'a str, groups: &Catalog<'a>) -> Option<Vec<Look<'a>>> {
    let mut looks = Vec::new();
    let mut seen: std::collections::HashSet<_> = groups.iter().flatten().map(|&(id, _)| id).collect();
    for line in source.lines().map(str::trim) {
        if line.is_empty() || line.starts_with("//") { continue; }
        let fields = line.strip_prefix("VV_JASON_LOOK(")?.strip_suffix(')')?;
        let (id, fields) = fields.split_once(", \"")?;
        let (name, parts) = fields.split_once("\", ")?;
        let id = hash(id)?;
        if !seen.insert(id) || name.trim() != name || name.is_empty() || name.len() > 21
            || !name.bytes().all(|b| b == b' ' || b.is_ascii_alphanumeric())
        {
            return None;
        }
        let mut pieces = [""; 3];
        let mut fields = parts.split(", ");
        for (group, piece) in pieces.iter_mut().enumerate() {
            let key = hash(fields.next()?)?;
            *piece = groups[group].iter().find(|(id, _)| *id == key)?.1;
        }
        if fields.next().is_some() { return None; }
        looks.push(Look { id, name, pieces });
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
    let mut rows = Vec::with_capacity(GROUPS.len() + 3);
    if let (Some(groups), Some(looks)) = (CATALOG.as_ref(), LOOKS.as_ref()) {
        let look = &looks[choices[0]];
        rows.push(Line(
            "Jason's outfit", format!("< {} >", look.name), "wear",
            format!("{} of {}   /   {}. On foot as Jason, press {{select}} to wear all three. Story saves may keep this outfit.",
                choices[0] + 1, looks.len(), look.pieces.join(", ")),
            Pick::Dress(look.id, look.name),
        ));
        for (i, items) in groups.iter().enumerate() {
            let at = choices[i + 1];
            let (id, name) = items[at];
            rows.push(Line(
                GROUPS[i], format!("< {name} >"), "try",
                format!("Jason on foot   /   {} of {}. Browse with Left/Right. Press {{select}} to try this item. Outfit changes may carry into story saves.", at + 1, items.len()),
                Pick::Dress(id, name),
            ));
        }
        rows.push(Line(
            "Restore starting outfit", "Jason".into(), "restore",
            "Return to what Jason wore before your first change. Restore before switching characters or loading a save.".into(),
            Pick::Dress(0, "starting outfit"),
        ));
    }
    rows.push(Line(
        "Mandy's outfits", "Player options".into(), "open",
        "Open Mandy's outfit in Player. Set Mandy wears to Her own outfit to use her nine presets.".into(),
        Pick::Do(Action::Wardrobe),
    ));
    rows
}

#[cfg(test)]
mod tests {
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
            for &(id, label) in items {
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
        assert!(!groups[1].iter().any(|(id, _)| *id == 0x12C94970));
        let dirt = LOOKS.as_ref().unwrap().iter().find(|look| look.id == 0x103).unwrap();
        assert_eq!(dirt.pieces, ["Atomic Racing Tee", "Black Slim Cargos", "Yellow Eris High Tops"]);
    }

    #[test]
    fn one_bad_row_rejects_the_entire_catalog() {
        assert!(parse("").is_none());
        assert!(parse(SOURCE.lines().find(|l| l.starts_with("VV_JASON_ITEM")).unwrap()).is_none());
        for bad in [
            "VV_JASON_ITEM(0x00000000, 0x44E21C90, \"Tops\", \"Reserved\")",
            "VV_JASON_ITEM(0xAFEC22C6, 0x44E21C90, \"Shoes\", \"Duplicate ID\")",
            "VV_JASON_ITEM(0x123456789, 0x44E21C90, \"Tops\", \"Wide\")",
            "VV_JASON_ITEM(0x12345678, 0xZZZZZZZZ, \"Tops\", \"Bad variant\")",
            "VV_JASON_ITEM(0x12345678, 0x44E21C90, \"Hair\", \"Other group\")",
            "VV_JASON_ITEM(0x12345678, 0x44E21C90, \"Tops\", \"\")",
            "VV_JASON_ITEM(0x12345678, 0x44E21C90, \"Tops\", \"A\", \"B\")",
            "VV_JASON_ITEM(0x12345678, 0x44E21C90, \"Tops\", \"Shirt\") suffix",
        ] {
            assert!(parse(&format!("{SOURCE}\n{bad}")).is_none(), "{bad}");
        }
    }
}
