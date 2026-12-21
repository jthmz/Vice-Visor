//! Expanded store. Only explicit wear and restore rows can change an outfit.
//! Each lead has an independent fitting tray. Quick outfit keys stay separate.
use super::{store::Picker, *};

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
const RESTORE: usize = 12;
const COUNT: usize = RESTORE + 1;
const MISSING: &str = "Store unavailable. Go back for quick items.";

#[derive(Default)]
pub(super) struct Rack {
    picker: Picker,
    outfit: Option<[u16; 3]>,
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
        if self.picker.mandy() != mandy {
            self.picker.set_mandy(mandy);
            self.outfit = None;
        }
        if self.outfit.is_none() {
            self.outfit = self.picker.random_outfit(None);
        }
    }

    pub(super) fn total(&self) -> usize {
        self.picker.total()
    }

    pub(super) fn preview(&mut self, keys: [u16; 3]) {
        self.outfit = Some(keys);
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
        let clothes = ["Top", "Bottoms", "Shoes"];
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
                clothes[slot].into(),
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
            names.push(part.product);
            row(
                clothes[i],
                brief(part.product),
                "edit",
                format!(
                    "{} / {}. {{select}} opens this piece in the browser. Use Add to outfit to replace it. Left or Right shuffles only this slot.",
                    part.product, part.color
                ),
            );
        }
        row(
            "Wear outfit",
            "Three pieces".into(),
            "wear / check",
            format!(
                "{}. {{studio}} opens saved store outfits. {{pin}} checks a copy. {{select}} wears all three. Restore before saving.",
                names.join(", ")
            ),
        );
        row("Random outfit", "Shuffle all three".into(), "roll",
            "Preview a different top, bottoms and shoes. Wear outfit applies them together. The quick outfit slots stay separate.".into());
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
    if a & BACK != 0 {
        return jump(
            s,
            PageLife::Clothes,
            clothes::STORE_ROW - usize::from(mandy),
        );
    }
    let index = usize::from(mandy);
    let at = s.menu.cursor[LIFE];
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
            PRODUCT if a & STUDIO_KEY != 0 => rack.picker.page(d),
            _ if a & STUDIO_KEY != 0 => {}
            CATEGORY => rack.picker.step_layer(d),
            PRODUCT => rack.picker.step_product(d),
            COLOR => rack.picker.step_color(d),
            TOP..=SHOES => {
                if let (Some(mut original), Some(roll)) =
                    (rack.outfit, rack.picker.random_outfit(rack.outfit))
                {
                    original[at - TOP] = roll[at - TOP];
                    rack.outfit = Some(original);
                }
            }
            _ => {}
        }
        return;
    }
    let check = a & PIN != 0;
    if check && !matches!(at, PIECE | OUTFIT) || !check && a & CONFIRM == 0 {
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
            rack.outfit = rack.picker.random_outfit(rack.outfit);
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

pub(super) fn keys(at: usize, pad: bool) -> &'static str {
    match (at, pad) {
        (PIECE, true) => "Up/Down Move   Y Check   A Wear   B Back",
        (PIECE, false) => "Up/Down move   F Check   Enter wear   Esc back",
        (OUTFIT, true) => "RT Saved outfits   Y Check   A Wear   B Back",
        (OUTFIT, false) => "V saved outfits   F Check   Enter wear   Esc back",
        (PRODUCT, true) => "Left/Right Browse   RT Skip 10   A Color   B Back",
        (PRODUCT, false) => "Left/Right browse   V skip 10   Enter color   Esc back",
        (TOP..=SHOES, true) => "Left/Right Shuffle piece   A Edit   B Back",
        (TOP..=SHOES, false) => "Left/Right shuffle piece   Enter edit   Esc back",
        (_, true) => "Up/Down Move   Left/Right Browse   A Select   B Back",
        (_, false) => "Up/Down move   Left/Right browse   Enter select   Esc back",
    }
}
