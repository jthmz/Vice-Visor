//! Expanded store. Only explicit wear and restore rows can change an outfit.
//! Each lead has an independent fitting tray. Quick outfit keys stay separate.
use super::{store::Picker, *};
mod styles;
use std::hash::{BuildHasher, RandomState};
use styles::{POOLS, Pool, SETS};

const CATEGORY: usize = 0;
pub(super) const PRODUCT: usize = 1;
const COLOR: usize = 2;
const PIECE: usize = 3;
const ADD: usize = 4;
const DRAW: usize = 5;
const ANY: usize = 6;
const TOP: usize = 7;
const SHOES: usize = 9;
pub(super) const OUTFIT: usize = 10;
const RANDOM: usize = 11;
const STYLED: usize = 12;
const RESTORE: usize = 13;
const COUNT: usize = RESTORE + 1;
const MISSING: &str = "Store unavailable. Go back for quick items.";
const NO_SETS: &str = "No complete sets available. Choose individual pieces above.";
const CLOTHES: [&str; 3] = ["Top", "Bottoms", "Shoes"];
const ALL_LOCKED: &str = "All three locked. Unlock a piece above to shuffle.";

#[derive(Default)]
pub(super) struct Rack {
    picker: Picker,
    outfit: Option<[u16; 3]>,
    // Browsing named sets is independent of the item picker and fitting tray.
    style: usize,
    // Each lead starts with unrestricted shuffling and remembers their own group.
    pool: usize,
    // Session-only locks for Random outfit and partial copies of styled sets.
    // Explicit edits and saved previews can still replace any piece.
    locked: [bool; 3],
    // A dye proposal is separate even from the tray. It cannot be checked,
    // worn or saved until the player explicitly keeps it in the preview.
    colors: Option<[u16; 3]>,
}

pub(in crate::settings::menu) fn styled_names() -> impl Iterator<Item = &'static str> {
    SETS.iter().map(|style| style.name)
}

// Find only highlights the named set. Keep the user's existing tray intact.
pub(in crate::settings::menu) fn focus_styled(s: &mut State, mandy: bool, index: usize) -> bool {
    if index >= SETS.len()
        || s.menu.life.busy()
        || s.menu.spawn.busy()
        || s.menu.edit.is_some()
        || !s.menu.life.mandy_mode()
    {
        return false;
    }
    let rack = &mut s.menu.life.shop[usize::from(mandy)];
    rack.open(mandy);
    rack.style = index;
    s.menu.life.mandy = true;
    prepare_clothes(s, mandy);
    jump(s, PageLife::Store, STYLED);
    true
}

pub(super) fn brief(name: &str) -> String {
    // Product and dye names are ASCII. The inspector carries both in full.
    if name.len() <= 25 {
        name.to_owned()
    } else {
        format!("{}...", &name[..22])
    }
}

impl Rack {
    pub(super) fn select(&mut self, mandy: bool, key: u16) -> bool {
        let mut picker = Picker::new(mandy);
        if !picker.select(key) {
            return false;
        }
        self.open(mandy);
        self.picker = picker;
        true
    }

    pub(super) fn open(&mut self, mandy: bool) {
        self.colors = None;
        if self.picker.mandy() != mandy {
            self.picker.set_mandy(mandy);
            self.outfit = None;
            self.locked = [false; 3];
            self.style = 0;
            self.pool = 0;
        }
        if self.outfit.is_none() {
            self.outfit = self.picker.random_outfit(None);
        }
    }

    pub(super) fn total(&self) -> usize {
        self.picker.total()
    }

    pub(super) fn preview(&mut self, keys: [u16; 3]) {
        self.colors = None;
        self.outfit = Some(keys);
    }

    fn shuffle(&mut self, change: [bool; 3]) {
        let Some(keys) = self.outfit else { return };
        let Some(roll) = self.picker.random_outfit(Some(keys)) else {
            return;
        };
        self.outfit = Some(std::array::from_fn(|i| {
            if change[i] { roll[i] } else { keys[i] }
        }));
    }

    fn mix(&self) -> Option<u64> {
        // Tags and file positions are shared with jason.hpp. A new catalog
        // order requires fresh tags so older plugins refuse the request.
        let [a, b, c] = self.outfit?;
        let tag: u64 = if self.picker.mandy() { 0x4D02 } else { 0x4D01 };
        Some((tag << 48) | (u64::from(a) << 32) | (u64::from(b) << 16) | u64::from(c))
    }

    pub(super) fn rows(&self) -> Vec<Line> {
        let p = &self.picker;
        let mut rows = Vec::with_capacity(COUNT);
        // Store input is handled before general Life actions in act_at.
        let mut row = |label, value, verb, detail| {
            rows.push(Line(label, value, verb, detail, Pick::Go(PageLife::Store)));
        };
        let (Some(piece), Some(keys)) = (p.current(), self.outfit) else {
            row(
                "More store items",
                "Unavailable".into(),
                "back",
                MISSING.into(),
            );
            return rows;
        };
        let who = if p.mandy() { "Mandy" } else { "Jason" };
        let item = format!("{} / {}", piece.product, piece.color);
        let mut names = Vec::with_capacity(3);
        row(
            "Category",
            format!("< {} >", piece.layer),
            "browse",
            format!(
                "{} of {}   /   {} choices. Left or Right changes category. {{select}} moves to the item. Browse freely before wearing anything.",
                p.layer() + 1,
                p.layers(),
                p.layer_total()
            ),
        );
        row(
            "Item",
            brief(piece.product),
            "browse",
            format!(
                "{} of {}   /   {item}. Left or Right changes item. {{studio}} skips 10. {{select}} moves to color.",
                p.product() + 1,
                p.products()
            ),
        );
        row(
            "Color",
            brief(piece.color),
            "browse",
            format!(
                "{} of {}   /   {item}. Left or Right changes color. {{select}} moves to Wear this piece.",
                p.color() + 1,
                p.colors()
            ),
        );
        row(
            "Wear this piece",
            brief(piece.product),
            "wear / check",
            format!(
                "{item}. {{pin}} checks on a copy. {{select}} tries this piece on {who}. Stand on foot. Story saves can keep changes."
            ),
        );
        if let Some(slot) = self.picker.outfit_slot() {
            row(
                "Add to outfit",
                CLOTHES[slot].into(),
                "preview",
                format!(
                    "Use {item} in the outfit below. Only the preview changes. Choose Wear outfit to put on the full set."
                ),
            );
        } else {
            row("Accessory", "Wear separately".into(), "view",
                "Accessories stay outside the three-piece outfit. Choose Wear this piece to try one.".into());
        }
        row(
            "Shuffle category",
            piece.layer.into(),
            "roll",
            "Preview another piece in this category. Choose Wear this piece when ready.".into(),
        );
        row(
            "Surprise me",
            "Any category".into(),
            "roll",
            "Preview a piece from any category. Your outfit preview stays the same.".into(),
        );
        for (i, key) in keys.into_iter().enumerate() {
            let Some(part) = p.lookup(key) else {
                return Vec::new();
            };
            // A saved outfit can differ from another only by dye. The wear
            // row must identify all three variants before a check or wear.
            names.push(format!("{} / {}", part.product, part.color));
            let locked = self.locked[i];
            let toggle = if locked { "unlocks" } else { "locks" };
            row(
                CLOTHES[i],
                brief(part.product),
                if locked { "locked" } else { "edit" },
                format!(
                    "{} / {}. {{pin}} {toggle} this piece. Random outfit and Styled outfits can keep locked pieces. Left/Right shuffles it. {{select}} to edit, then Add to outfit.",
                    part.product, part.color
                ),
            );
        }
        row(
            "Wear outfit",
            "Three pieces".into(),
            "wear / check",
            format!("{}. Restore before saving.", names.join(" + ")),
        );
        let locked = self.locked.iter().filter(|&&v| v).count();
        if let Some([top, legs, shoes]) = self.colors.and_then(|keys| p.pieces(keys)) {
            row(
                "Keep these colors?",
                "Preview only".into(),
                "review",
                format!(
                    "Top / {}. Bottoms / {}. Shoes / {}. {{pin}} rerolls. {{select}} keeps this preview. {{back}} cancels.",
                    top.color, legs.color, shoes.color
                ),
            );
        } else {
            let pool = POOLS[self.pool];
            let mut summary = format!("< {} >", pool.label());
            if locked > 0 {
                summary.push_str(&format!(" / {locked} locked"));
            }
            let preview = if pool == Pool::Pieces { "mixes pieces" } else { "picks one complete look" };
            row(
                "Random outfit",
                summary,
                if locked == 3 { "locked" } else { "roll" },
                format!(
                    "Left/Right changes group. {{select}} {preview} for the preview. {{pin}} tries new colors on the current pieces. Both skip locked slots. Use {{pin}} on Top, Bottoms or Shoes to lock or unlock."
                ),
            );
        }
        if let Some(style) = SETS.get(self.style)
            && let Some(parts) = p.pieces(style.outfits[usize::from(p.mandy())])
        {
            let names = parts.map(|part| format!("{} / {}", part.product, part.color));
            row(
                "Styled outfits",
                format!("< {} >", style.name),
                "preview",
                format!(
                    "{} of {}. {}. {{select}} previews all. {{pin}} keeps locked pieces.",
                    self.style + 1,
                    SETS.len(),
                    names.join(" + ")
                ),
            );
        } else {
            row("Styled outfits", "Unavailable".into(), "view", NO_SETS.into());
        }
        row(
            "Restore starting outfit",
            who.into(),
            "restore",
            format!(
                "Return to what {who} wore before the first change in this session. Restore before changing presets, saving or switching characters."
            ),
        );
        rows
    }
}

fn focus(s: &mut State, at: usize) {
    s.menu.cursor[LIFE] = at;
    scroll(s);
}

pub(super) fn act(s: &mut State, a: u32) {
    let mandy = s.menu.life.mandy_store;
    let index = usize::from(mandy);
    let at = s.menu.cursor[LIFE];
    let rack = &mut s.menu.life.shop[index];
    if let Some(colors) = rack.colors {
        if at != RANDOM || a & (BACK | UP | DOWN | NEXT_PAGE | PREV_PAGE) != 0 {
            rack.colors = None;
            if at == RANDOM && a & BACK != 0 {
                s.menu.note = Some("Colors canceled. Outfit preview unchanged.".into());
                return;
            }
        } else if a == CONFIRM {
            rack.preview(colors);
            s.menu.note = Some("New colors in preview. Clothes unchanged.".into());
            return focus(s, OUTFIT);
        } else if a != PIN {
            return;
        }
    }
    if a & BACK != 0 {
        return jump(
            s,
            PageLife::Clothes,
            clothes::STORE_ROW - usize::from(mandy),
        );
    }
    if a & (UP | DOWN | NEXT_PAGE | PREV_PAGE) != 0 {
        let len = if s.menu.life.shop[index].outfit.is_some() {
            COUNT
        } else {
            1
        };
        navigate(s, a & (UP | DOWN | NEXT_PAGE | PREV_PAGE), len);
        return;
    }
    let rack = &mut s.menu.life.shop[index];
    if rack.picker.mandy() != mandy || rack.outfit.is_none() || rack.picker.current().is_none() {
        s.menu.note = Some(MISSING.into());
        return;
    }
    if at == STYLED {
        let Some(style) = SETS.get(rack.style) else {
            s.menu.note = Some(NO_SETS.into());
            return;
        };
        match a {
            LEFT | RIGHT => rack.style = step(rack.style, SETS.len(), a == RIGHT),
            PIN | CONFIRM => {
                let Some(current) = rack.outfit else { return };
                if a == PIN && rack.locked == [true; 3] {
                    s.menu.note = Some("All locked. Unlock a piece or preview the full set.".into());
                    return;
                }
                let locked = if a == PIN { rack.locked } else { [false; 3] };
                rack.preview(style.preview(mandy, current, locked));
                s.menu.note = Some("Outfit preview updated. Clothes unchanged.".into());
                return focus(s, OUTFIT);
            }
            _ => {}
        }
        return;
    }
    if at == OUTFIT && a & STUDIO_KEY != 0 {
        let Some(keys) = rack.outfit else { return };
        match outfits::Outfits::open_store(&s.path, mandy, keys) {
            Ok(slots) => {
                s.menu.life.outfits = slots;
                jump(s, PageLife::SavedOutfits, 0);
            }
            Err(reason) => s.menu.note = Some(reason.into()),
        }
        return;
    }
    if a & (LEFT | RIGHT | STUDIO_KEY) != 0 {
        let d = if a & LEFT != 0 { -1 } else { 1 };
        match at {
            RANDOM if matches!(a, LEFT | RIGHT) => {
                rack.pool = step(rack.pool, POOLS.len(), a == RIGHT);
            }
            PRODUCT if a & STUDIO_KEY != 0 => rack.picker.page(d),
            _ if a & STUDIO_KEY != 0 => {}
            CATEGORY => rack.picker.step_layer(d),
            PRODUCT => rack.picker.step_product(d),
            COLOR => rack.picker.step_color(d),
            TOP..=SHOES => {
                rack.shuffle(std::array::from_fn(|i| i == at - TOP));
            }
            _ => {}
        }
        return;
    }
    let check = a & PIN != 0;
    if at == RANDOM && a == PIN {
        if rack.locked == [true; 3] {
            s.menu.note = Some(ALL_LOCKED.into());
            return;
        }
        let Some(keys) = rack.outfit else { return };
        let Some(colors) = rack.picker.random_colors(keys, rack.locked, rack.colors) else {
            s.menu.note = Some(MISSING.into());
            return;
        };
        if colors == keys {
            s.menu.note = Some("No other colors for the unlocked pieces.".into());
        } else if rack.colors == Some(colors) {
            s.menu.note = Some("Only one alternative color combination.".into());
        } else {
            rack.colors = Some(colors);
            s.menu.note = Some("Same pieces. Locked slots and single colors stay put.".into());
        }
        return;
    }
    if check && (TOP..=SHOES).contains(&at) {
        let slot = at - TOP;
        rack.locked[slot] = !rack.locked[slot];
        let state = if rack.locked[slot] {
            "locked"
        } else {
            "unlocked"
        };
        s.menu.note = Some(format!("{} {state} for Random outfit.", CLOTHES[slot]));
        return;
    }
    if check && !matches!(at, PIECE | OUTFIT) || !check && a & CONFIRM == 0 {
        return;
    }
    // Y on Styled outfits moves directly onto Wear outfit. It may still
    // be down when A arrives on the next frame.
    if matches!(at, PIECE | OUTFIT) && wear_while_check_held(a, s.menu.held) {
        s.menu.note = Some(RELEASE_CHECK.into());
        return;
    }
    let (id, label, flags) = match at {
        CATEGORY | PRODUCT | COLOR => return focus(s, at + 1),
        ADD => {
            if let Some(slot) = rack.picker.outfit_slot() {
                if let Some(outfit) = &mut rack.outfit {
                    outfit[slot] = rack.picker.key();
                }
                s.menu.note = Some("Outfit preview updated. Clothes unchanged.".into());
                return focus(s, TOP + slot);
            }
            return focus(s, PIECE);
        }
        DRAW | ANY => {
            if at == DRAW {
                rack.picker.random_layer();
            } else {
                rack.picker.random();
            }
            return focus(s, PRODUCT);
        }
        TOP..=SHOES => {
            if let Some(keys) = rack.outfit {
                rack.picker.select(keys[at - TOP]);
            }
            return focus(s, PRODUCT);
        }
        RANDOM => {
            if a != CONFIRM {
                return;
            }
            if rack.locked == [true; 3] {
                s.menu.note = Some(ALL_LOCKED.into());
                return;
            }
            let pool = POOLS[rack.pool];
            if pool == Pool::Pieces {
                rack.shuffle(rack.locked.map(|locked| !locked));
            } else {
                let Some(current) = rack.outfit else { return };
                let sample = RandomState::new().hash_one(current) as usize;
                let Some((style, next)) = pool.draw(mandy, current, rack.locked, sample) else {
                    s.menu.note = Some("No other look available. Try another group or unlock a piece.".into());
                    return;
                };
                rack.style = style;
                rack.preview(next);
                let kept = if rack.locked.contains(&true) { " Locked pieces kept." } else { "" };
                s.menu.note = Some(format!("{} in preview.{kept} Clothes unchanged.", SETS[style].name));
            }
            return focus(s, OUTFIT);
        }
        PIECE => {
            let Some(piece) = rack.picker.current() else {
                return;
            };
            (
                u64::from(piece.id),
                piece.product,
                if check { visor::CHECK_STORE } else { 0 },
            )
        }
        OUTFIT => {
            let Some(mix) = rack.mix() else { return };
            (
                mix,
                "store outfit",
                if check { visor::CHECK_MIX } else { 0 },
            )
        }
        RESTORE => (0, "starting outfit", 0),
        _ => return,
    };
    refresh_mandy(s);
    if !s.menu.life.mandy {
        s.menu.note = Some("Mandy Love is off. Check your Player settings.".into());
    } else if mandy && !spawn::mandy_gear_active() {
        s.menu.note = Some("Set Player > Mandy wears to Own + game gear first.".into());
    } else {
        let op = if mandy {
            visor::MANDY_CLOTHES
        } else {
            visor::JASON_CLOTHES
        };
        s.menu.note = visor::submit(op, id, flags, label).err().map(String::from);
    }
}

pub(super) fn keys(s: &State, pad: bool) -> &'static str {
    let at = s.menu.cursor[LIFE];
    let life = &s.menu.life;
    if at == RANDOM && life.shop[usize::from(life.mandy_store)].colors.is_some() {
        return if pad {
            "Y Reroll   A Keep preview   B Cancel"
        } else {
            "F reroll   Enter keep preview   Esc cancel"
        };
    }
    match (at, pad) {
        (PIECE, true) => "Up/Down Move   Y Check   A Wear   B Back",
        (PIECE, false) => "Up/Down move   F Check   Enter wear   Esc back",
        (OUTFIT, true) => "RT Saved outfits   Y Check copy   A Wear   B Back",
        (OUTFIT, false) => "V saved outfits   F Check copy   Enter wear   Esc back",
        (PRODUCT, true) => "Left/Right Browse   RT Skip 10   A Color   B Back",
        (PRODUCT, false) => "Left/Right browse   V skip 10   Enter color   Esc back",
        (TOP..=SHOES, true) => "Left/Right Shuffle piece   Y Lock/Unlock   A Edit   B Back",
        (TOP..=SHOES, false) => "Left/Right shuffle piece   F lock/unlock   Enter edit   Esc back",
        (RANDOM, true) => "Left/Right Group   Y Shuffle colors   A Preview   B Back",
        (RANDOM, false) => "Left/Right group   F shuffle colors   Enter preview   Esc back",
        (STYLED, true) => "Left/Right Browse   Y Keep locked   A Preview all   B Back",
        (STYLED, false) => "Left/Right browse   F keep locked   Enter preview all   Esc back",
        (_, true) => "Up/Down Move   Left/Right Browse   A Select   B Back",
        (_, false) => "Up/Down move   Left/Right browse   Enter select   Esc back",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browsing_styled_outfits_wraps_independently_and_shows_all_dyes() {
        let mut s = super::super::super::tests::menu_with_options();
        s.menu.page = LIFE;
        s.menu.life.page = PageLife::Store;
        s.menu.cursor[LIFE] = STYLED;
        for mandy in [false, true] {
            s.menu.life.mandy_store = mandy;
            let index = usize::from(mandy);
            let rack = &mut s.menu.life.shop[index];
            rack.open(mandy);
            let picker = rack.picker;
            let before = rack.outfit;
            assert_eq!(rack.style, 0);
            super::act(&mut s, LEFT);
            assert_eq!(s.menu.life.shop[index].style, SETS.len() - 1);
            for (i, name) in styled_names().enumerate() {
                super::act(&mut s, RIGHT);
                let rack = &s.menu.life.shop[index];
                let rows = rack.rows();
                let line = &rows[STYLED];
                assert_eq!(rack.style, i);
                assert_eq!(line.1, format!("< {name} >"));
                let parts = picker.pieces(SETS[i].outfits[index]).unwrap();
                for part in parts {
                    assert!(line.3.contains(&format!("{} / {}", part.product, part.color)));
                }
                for device in [prompts::Device::Keyboard, prompts::Device::Xbox, prompts::Device::PlayStation] {
                    let help = device.help(&line.3);
                    assert!(!help.contains('{') && wrap(&help, 74).len() <= 3, "{help}");
                }
                assert_eq!(rack.picker, picker);
                assert_eq!(rack.outfit, before);
            }
        }
    }

    #[test]
    fn random_groups_wrap_per_lead_and_only_confirm_changes_the_preview() {
        let mut s = super::super::super::tests::menu_with_options();
        s.menu.page = LIFE;
        s.menu.life.page = PageLife::Store;
        for mandy in [false, true] {
            s.menu.life.mandy_store = mandy;
            let index = usize::from(mandy);
            let rack = &mut s.menu.life.shop[index];
            rack.open(mandy);
            rack.preview(SETS[0].outfits[index]);
            let before = rack.outfit.unwrap();
            let picker = rack.picker;
            assert_eq!(rack.pool, 0);
            s.menu.cursor[LIFE] = RANDOM;
            super::act(&mut s, LEFT);
            assert_eq!(s.menu.life.shop[index].pool, POOLS.len() - 1);
            for (i, pool) in POOLS.iter().enumerate() {
                super::act(&mut s, RIGHT);
                for chord in [PIN | CONFIRM, RIGHT | CONFIRM, LEFT | RIGHT, STUDIO_KEY | CONFIRM] {
                    super::act(&mut s, chord);
                }
                let rack = &s.menu.life.shop[index];
                assert_eq!(rack.pool, i);
                assert_eq!(rack.style, 0);
                assert_eq!(rack.picker, picker);
                assert_eq!(rack.outfit, Some(before));
                assert_eq!(s.menu.cursor[LIFE], RANDOM);
                let rows = rack.rows();
                assert_eq!(rows[RANDOM].1, format!("< {} >", pool.label()));
                for device in [prompts::Device::Keyboard, prompts::Device::Xbox, prompts::Device::PlayStation] {
                    let help = device.help(&rows[RANDOM].3);
                    assert!(help.contains("Left/Right") && !help.contains('{'));
                    assert!(wrap(&help, 74).len() <= 3, "{help}");
                }
            }
            // Browse back to Beach. Force a draw away from Palm Cove while
            // retaining its shoes. A second draw must change the preview.
            for _ in 3..POOLS.len() {
                super::act(&mut s, LEFT);
            }
            assert_eq!(POOLS[s.menu.life.shop[index].pool], Pool::Beach);
            s.menu.cursor[LIFE] = SHOES;
            super::act(&mut s, PIN);
            s.menu.cursor[LIFE] = RANDOM;
            let mut current = before;
            for _ in 0..2 {
                super::act(&mut s, CONFIRM);
                assert_eq!(s.menu.cursor[LIFE], OUTFIT);
                let rack = &s.menu.life.shop[index];
                let chosen = &SETS[rack.style];
                assert!(matches!(chosen.name, "Key Lento Dawn" | "Palm Cove" | "Ocean Beach" | "Boardwalk Run"));
                assert!(s.menu.note.as_deref().unwrap().contains(chosen.name));
                let next = rack.outfit.unwrap();
                assert_ne!(next, current);
                assert_eq!(next[..2], chosen.outfits[index][..2]);
                assert_eq!(next[2], before[2]);
                assert_eq!(rack.picker, picker);
                assert_eq!(rack.locked, [false, false, true]);
                current = next;
                super::act(&mut s, DOWN);
            }
            let rack = &mut s.menu.life.shop[index];
            rack.locked = [true; 3];
            let rows = rack.rows();
            assert_eq!(rows[RANDOM].1, "< Beach > / 3 locked");
            super::act(&mut s, CONFIRM);
            assert_eq!(s.menu.note.as_deref(), Some(ALL_LOCKED));
            assert_eq!(s.menu.cursor[LIFE], RANDOM);
            assert_eq!(s.menu.life.shop[index].outfit, Some(current));
            // A change on Mandy's side must leave Jason's group intact.
            if mandy {
                super::act(&mut s, RIGHT);
            }
        }
        assert_eq!(POOLS[s.menu.life.shop[0].pool], Pool::Beach);
        assert_eq!(POOLS[s.menu.life.shop[1].pool], Pool::Street);
    }

    #[test]
    fn styled_outfits_copy_all_or_only_unlocked_layers_into_the_preview() {
        let mut s = super::super::super::tests::menu_with_options();
        s.menu.page = LIFE;
        s.menu.life.page = PageLife::Store;
        for mandy in [false, true] {
            let index = usize::from(mandy);
            s.menu.life.mandy_store = mandy;
            s.menu.life.shop[index].open(mandy);
            let original = SETS[1].outfits[index];
            let chosen = SETS[0].outfits[index];
            for mask in 0u8..8 {
                let locks = std::array::from_fn(|i| mask & (1 << i) != 0);
                let rack = &mut s.menu.life.shop[index];
                rack.preview(original);
                rack.locked = locks;
                s.menu.cursor[LIFE] = STYLED;
                for chord in [PIN | CONFIRM, STUDIO_KEY | CONFIRM, RIGHT | CONFIRM] {
                    super::act(&mut s, chord);
                    assert_eq!(s.menu.cursor[LIFE], STYLED);
                    assert_eq!(s.menu.life.shop[index].outfit, Some(original));
                }
                super::act(&mut s, PIN);
                let rack = &s.menu.life.shop[index];
                let expected = std::array::from_fn(|i| if locks[i] { original[i] } else { chosen[i] });
                assert_eq!(rack.outfit, Some(expected));
                assert_eq!(rack.locked, locks);
                assert_eq!(s.menu.cursor[LIFE], if mask == 7 { STYLED } else { OUTFIT });
                s.menu.cursor[LIFE] = STYLED;
                super::act(&mut s, CONFIRM);
                let rack = &s.menu.life.shop[index];
                assert_eq!(rack.outfit, Some(chosen));
                assert_eq!(rack.locked, locks);
                assert_eq!(s.menu.cursor[LIFE], OUTFIT);
            }
        }
    }

    #[test]
    fn wear_preview_distinguishes_dyes_when_recalling_and_editing_the_same_product() {
        let mut s = super::super::super::tests::menu_with_options();
        s.menu.page = LIFE;
        s.menu.life.page = PageLife::Store;
        for (mandy, ids, white_id) in [
            (false, [0x5F24_D28A, 0xFD8E_278A, 0x32ED_DEE1], 0x0DD2_2C86),
            (true, [0x164B_3906, 0x7C2F_E4B0, 0xF3A2_81F3], 0xF44E_F832),
        ] {
            let index = usize::from(mandy);
            s.menu.life.mandy_store = mandy;
            let rack = &mut s.menu.life.shop[index];
            rack.open(mandy);
            let saved = rack.picker.outfit_by_id(ids).unwrap();
            rack.preview(saved);
            let teal = rack.rows()[OUTFIT].3.clone();
            assert!(teal.contains("247 Road Sign Tank / Light Teal"));

            // Edit the recalled top, change only its color and add it back.
            s.menu.cursor[LIFE] = TOP;
            for key in [CONFIRM, CONFIRM, RIGHT, DOWN, DOWN, CONFIRM] {
                super::act(&mut s, key);
            }
            assert_eq!(s.menu.cursor[LIFE], TOP);
            let rack = &mut s.menu.life.shop[index];
            let parts = rack.picker.pieces(rack.outfit.unwrap()).unwrap();
            assert_eq!(parts.map(|p| p.id), [white_id, ids[1], ids[2]]);
            let white = rack.rows()[OUTFIT].3.clone();
            assert_eq!(white, teal.replace("Light Teal", "White"));
            for piece in parts {
                assert!(white.contains(&format!("{} / {}", piece.product, piece.color)));
            }
            rack.preview(saved);
            assert_eq!(rack.rows()[OUTFIT].3, teal);
        }
    }

    #[test]
    fn color_review_can_cancel_or_update_the_tray_without_changing_garments() {
        let mut s = super::super::super::tests::menu_with_options();
        s.menu.page = LIFE;
        s.menu.life.page = PageLife::Store;
        for (mandy, ids) in [
            (false, [0x5F24_D28A, 0xD74B_96C7, 0xB4C7_E277]),
            (true, [0x164B_3906, 0xB327_52A2, 0x9C58_5364]),
        ] {
            let index = usize::from(mandy);
            s.menu.life.mandy_store = mandy;
            let rack = &mut s.menu.life.shop[index];
            rack.open(mandy);
            let picker = rack.picker;
            let original = picker.outfit_by_id(ids).unwrap();
            rack.preview(original);
            let old_mix = rack.mix();
            s.menu.cursor[LIFE] = SHOES;
            super::act(&mut s, PIN);
            s.menu.cursor[LIFE] = RANDOM;
            assert!(keys(&s, true).contains("Left/Right Group   Y Shuffle colors"));
            assert!(keys(&s, false).contains("Left/Right group   F shuffle colors"));
            super::act(&mut s, PIN);
            assert_eq!(keys(&s, true), "Y Reroll   A Keep preview   B Cancel");
            assert_eq!(keys(&s, false), "F reroll   Enter keep preview   Esc cancel");
            let rack = &s.menu.life.shop[index];
            let proposal = rack.colors.unwrap();
            assert_eq!(rack.mix(), old_mix);
            assert_eq!(proposal[2], original[2]);
            let rows = rack.rows();
            let help = prompts::Device::PlayStation.help(&rows[RANDOM].3);
            assert!(help.contains("Triangle") && help.contains("Circle") && help.contains("Cross"));
            assert!(wrap(&help, 74).len() <= 3);
            for part in picker.pieces(proposal).unwrap() {
                assert!(help.contains(part.color));
            }
            for mixed in [PIN | CONFIRM, STUDIO_KEY | CONFIRM, LEFT, RIGHT] {
                super::act(&mut s, mixed);
                assert_eq!(s.menu.life.shop[index].colors, Some(proposal));
                assert_eq!(s.menu.life.shop[index].pool, 0);
                assert_eq!(s.menu.life.shop[index].mix(), old_mix);
            }
            super::act(&mut s, BACK | CONFIRM);
            assert!(s.menu.life.page == PageLife::Store);
            assert_eq!(s.menu.cursor[LIFE], RANDOM);
            assert!(keys(&s, true).contains("Left/Right Group"));
            assert_eq!(s.menu.life.shop[index].colors, None);
            assert_eq!(s.menu.life.shop[index].mix(), old_mix);
            // Navigating away also discards the proposal before Check or Wear.
            for key in [PIN, UP | CONFIRM] {
                super::act(&mut s, key);
            }
            assert_eq!(s.menu.cursor[LIFE], OUTFIT);
            assert_eq!(s.menu.life.shop[index].colors, None);
            assert_eq!(s.menu.life.shop[index].mix(), old_mix);
            for key in [DOWN, PIN, PIN] {
                super::act(&mut s, key);
            }
            let kept = s.menu.life.shop[index].colors.unwrap();
            super::act(&mut s, CONFIRM);
            let rack = &s.menu.life.shop[index];
            assert_eq!(s.menu.cursor[LIFE], OUTFIT);
            assert_eq!(rack.outfit, Some(kept));
            assert_eq!(rack.colors, None);
            assert_ne!(rack.mix(), old_mix);
            assert_eq!(rack.picker, picker);
            assert_eq!(rack.locked, [false, false, true]);
            assert_eq!(kept[2], original[2]);
            assert!(rack.rows()[OUTFIT].3.contains("247 Road Sign Tank / White"));
        }
    }

    #[test]
    fn colors_dont_propose_an_unchanged_tray() {
        let mut s = super::super::super::tests::menu_with_options();
        s.menu.page = LIFE;
        s.menu.life.page = PageLife::Store;
        s.menu.life.mandy_store = false;
        s.menu.cursor[LIFE] = RANDOM;
        // The first Jason shirt, shorts and shoes each have just one dye.
        let original = [1, 0x0378, 0x04B6];
        s.menu.life.shop[0].preview(original);
        super::act(&mut s, PIN);
        assert!(s.menu.note.as_deref().unwrap().contains("No other colors"));
        s.menu.life.shop[0].locked = [true; 3];
        super::act(&mut s, PIN);
        assert_eq!(s.menu.note.as_deref(), Some(ALL_LOCKED));
        assert_eq!(s.menu.life.shop[0].colors, None);
        assert_eq!(s.menu.life.shop[0].outfit, Some(original));
    }

    #[test]
    fn long_product_and_dye_names_leave_room_for_the_restore_reminder() {
        let mut rack = Rack::default();
        let ids = [0x2BCA_6492, 0xECAE_0CB1, 0x450D_2A58];
        rack.preview(rack.picker.outfit_by_id(ids).unwrap());
        let rows = rack.rows();
        let help = &rows[OUTFIT].3;
        assert!(help.ends_with("Restore before saving."));
        assert!(wrap(help, 74).len() <= 3);
    }

    #[test]
    fn random_outfit_respects_every_lock_combination_for_both_leads() {
        let mut s = super::super::super::tests::menu_with_options();
        s.menu.page = LIFE;
        s.menu.life.page = PageLife::Store;
        for mandy in [false, true] {
            let index = usize::from(mandy);
            s.menu.life.mandy_store = mandy;
            s.menu.life.shop[index].open(mandy);
            let picker = s.menu.life.shop[index].picker;
            assert_eq!(s.menu.life.shop[index].locked, [false; 3]);
            for mask in 0u8..8 {
                let before = s.menu.life.shop[index].outfit.unwrap();
                let locks: [bool; 3] = std::array::from_fn(|i| mask & (1 << i) != 0);
                for (i, &locked) in locks.iter().enumerate() {
                    s.menu.cursor[LIFE] = TOP + i;
                    if s.menu.life.shop[index].locked[i] != locked {
                        super::act(&mut s, PIN | CONFIRM);
                    }
                    assert_eq!(s.menu.cursor[LIFE], TOP + i);
                    assert!(keys(&s, true).contains("Y Lock"));
                    assert!(keys(&s, false).contains("F lock"));
                }
                let rack = &s.menu.life.shop[index];
                assert_eq!(rack.outfit, Some(before));
                assert_eq!(rack.locked, locks);
                let rows = rack.rows();
                for (i, &locked) in locks.iter().enumerate() {
                    let row = &rows[TOP + i];
                    assert_eq!(row.2 == "locked", locked);
                    let help = prompts::Device::PlayStation.help(&row.3);
                    assert!(help.contains("Triangle") && wrap(&help, 74).len() <= 3);
                }
                assert_eq!(rows[RANDOM].2 == "locked", mask == 7);
                s.menu.cursor[LIFE] = RANDOM;
                super::act(&mut s, CONFIRM);
                let rack = &s.menu.life.shop[index];
                assert_eq!(rack.picker, picker);
                let after = rack.outfit.unwrap();
                for i in 0..3 {
                    assert_eq!(before[i] == after[i], locks[i]);
                }
                if mask == 7 {
                    assert_eq!(s.menu.cursor[LIFE], RANDOM);
                    assert_eq!(s.menu.note.as_deref(), Some(ALL_LOCKED));
                } else {
                    assert_eq!(s.menu.cursor[LIFE], OUTFIT);
                }
            }
            // A deliberate single-piece edit still works with all slots
            // locked, and protects the newly chosen piece on the next roll.
            let before = s.menu.life.shop[index].outfit.unwrap();
            s.menu.cursor[LIFE] = TOP;
            super::act(&mut s, LEFT);
            let edited = s.menu.life.shop[index].outfit.unwrap();
            assert_ne!(before[0], edited[0]);
            assert_eq!(before[1..], edited[1..]);
            s.menu.cursor[LIFE] = SHOES;
            super::act(&mut s, PIN);
            s.menu.cursor[LIFE] = RANDOM;
            super::act(&mut s, CONFIRM);
            let rolled = s.menu.life.shop[index].outfit.unwrap();
            assert_eq!(rolled[..2], edited[..2]);
            assert_ne!(rolled[2], edited[2]);
        }
    }
}
