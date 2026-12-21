//! One immutable index of the same single-piece allowlist used by Vice Visor.
//! Menu state is a lead plus two offsets. Browsing never submits a request.
use std::hash::{BuildHasher, RandomState};
use std::ops::Range;
use std::sync::LazyLock;

const SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../plugins/vice-visor/store_catalog.hpp"
));

pub(super) const LAYERS: [&str; 8] = [
    "Shirts", "Jackets", "Bottoms", "Shoes", "Hats", "Eyewear", "Chains", "Watches",
];
const KEYS: [&str; LAYERS.len()] = [
    "shirt", "jacket", "legs", "shoes", "hat", "eyewear", "chain", "watch",
];
// Protocol tags 0x4D01 and 0x4D02 address the exact per-lead ranges in
// jason.hpp. Dropping a record would shift every key that follows it.
const COUNTS: [usize; 2] = [2000, 1551];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Item {
    pub(super) layer: &'static str,
    pub(super) product: &'static str,
    pub(super) color: &'static str,
    pub(super) id: u32,
}

struct Product {
    layer: usize,
    name: &'static str,
    variants: Range<usize>,
}

#[derive(Default)]
struct Catalog {
    // Every range is contiguous because the shared source is in browse order.
    layers: [Range<usize>; LAYERS.len()],
    products: Vec<Product>,
    variants: Vec<(&'static str, u32)>,
}

impl Catalog {
    fn layer_range(&self, layer: usize) -> Range<usize> {
        let group = &self.layers[layer];
        self.products[group.start].variants.start..self.products[group.end - 1].variants.end
    }

    fn item(&self, product: &Product, variant: usize) -> Item {
        let (color, id) = self.variants[variant];
        Item {
            layer: LAYERS[product.layer],
            product: product.name,
            color,
            id,
        }
    }

    fn product_at(&self, variant: usize) -> usize {
        self.products
            .partition_point(|product| product.variants.end <= variant)
    }
}

static CATALOG: LazyLock<Option<[Catalog; 2]>> = LazyLock::new(|| parse(SOURCE));

fn label(s: &str) -> bool {
    !s.is_empty()
        && s == s.trim()
        && !s.contains(['"', '\\', '{', '}'])
        && s.bytes().all(|b| b == b' ' || b.is_ascii_graphic())
}

fn folded(s: &str) -> impl Iterator<Item = u8> + '_ {
    s.bytes().map(|b| b.to_ascii_lowercase())
}

// Reject malformed, ambiguous or out-of-order rows rather than silently
// displaying a partial catalog. Product and color names can contain commas.
fn parse(source: &'static str) -> Option<[Catalog; 2]> {
    let mut leads = [Catalog::default(), Catalog::default()];
    let mut ids = std::collections::HashSet::new();
    let mut previous: Option<((usize, usize), &str, &str)> = None;
    for line in source.lines().map(str::trim) {
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        let fields = line.strip_prefix("VV_STORE(")?.strip_suffix("\")")?;
        let (who, fields) = fields.split_once(", ")?;
        let lead = match who {
            "jason" => 0,
            "mandy" => 1,
            _ => return None,
        };
        let (key, fields) = fields.split_once(", ")?;
        let layer = KEYS.iter().position(|&k| k == key)?;
        let (code, names) = fields.split_once(", \"")?;
        let digits = code.strip_prefix("0x")?;
        if digits.len() != 8 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let id = u32::from_str_radix(digits, 16).ok()?;
        let (name, color) = names.split_once("\", \"")?;
        if id == 0
            || matches!(id >> 24, 0x4A | 0x4D)
            || !ids.insert(id)
            || !label(name)
            || !label(color)
        {
            return None;
        }
        let group = (lead, layer);
        let new_product = if let Some((old_group, old_name, old_color)) = previous {
            let order = old_group
                .cmp(&group)
                .then_with(|| folded(old_name).cmp(folded(name)));
            if !order
                .then_with(|| folded(old_color).cmp(folded(color)))
                .is_lt()
            {
                return None;
            }
            order.is_lt()
        } else {
            true
        };
        previous = Some((group, name, color));
        let catalog = &mut leads[lead];
        if new_product {
            let products = &mut catalog.layers[layer];
            if products.is_empty() {
                products.start = catalog.products.len();
            }
            products.end = catalog.products.len() + 1;
            let first = catalog.variants.len();
            catalog.products.push(Product {
                layer,
                name,
                variants: first..first,
            });
        }
        catalog.variants.push((color, id));
        catalog.products.last_mut()?.variants.end += 1;
    }
    leads
        .iter()
        .zip(COUNTS)
        .all(|(lead, count)| {
            lead.variants.len() == count && lead.layers.iter().all(|range| !range.is_empty())
        })
        .then_some(leads)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Picker {
    mandy: bool,
    // Absolute product index within this character. Color is relative to it.
    index: usize,
    color: usize,
}

fn step(at: usize, delta: isize, count: usize) -> usize {
    (at + delta.rem_euclid(count as isize) as usize) % count
}

fn sample(range: Range<usize>, previous: Option<usize>, entropy: usize) -> usize {
    let skip = previous.filter(|at| range.len() > 1 && range.contains(at));
    let next = range.start + entropy % (range.len() - usize::from(skip.is_some()));
    next + usize::from(skip.is_some_and(|at| next >= at))
}

impl Picker {
    pub(super) fn new(mandy: bool) -> Self {
        Self {
            mandy,
            ..Self::default()
        }
    }

    pub(super) fn mandy(&self) -> bool {
        self.mandy
    }

    pub(super) fn set_mandy(&mut self, mandy: bool) {
        if self.mandy != mandy {
            *self = Self::new(mandy);
        }
    }

    fn selection(&self) -> Option<(&'static Catalog, &'static Product)> {
        let catalog = &CATALOG.as_ref()?[usize::from(self.mandy)];
        Some((catalog, catalog.products.get(self.index)?))
    }

    pub(super) fn current(&self) -> Option<Item> {
        let (catalog, product) = self.selection()?;
        Some(catalog.item(product, product.variants.start + self.color))
    }

    // One-based file positions within a single lead. Zero is never a piece.
    pub(super) fn key(&self) -> u16 {
        self.selection()
            .map_or(0, |(_, p)| (p.variants.start + self.color + 1) as u16)
    }

    pub(super) fn lookup(&self, key: u16) -> Option<Item> {
        let mut cursor = *self;
        if !cursor.select(key) {
            return None;
        }
        cursor.current()
    }

    // Restore the product and its exact color, without changing the current
    // character. An invalid slot must leave the previous preview intact.
    pub(super) fn select(&mut self, key: u16) -> bool {
        let Some((catalog, _)) = self.selection() else {
            return false;
        };
        if key == 0 || usize::from(key) > catalog.variants.len() {
            return false;
        }
        self.set_variant(catalog, usize::from(key) - 1);
        true
    }

    fn set_variant(&mut self, catalog: &Catalog, variant: usize) {
        self.index = catalog.product_at(variant);
        self.color = variant - catalog.products[self.index].variants.start;
    }

    pub(super) fn outfit_slot(&self) -> Option<usize> {
        match self.layer() {
            0 | 1 => Some(0),
            2 => Some(1),
            3 => Some(2),
            _ => None,
        }
    }

    pub(super) fn pieces(&self, keys: [u16; 3]) -> Option<[Item; 3]> {
        let mut cursor = *self;
        let mut part = |i: usize| {
            if !cursor.select(keys[i]) || cursor.outfit_slot() != Some(i) {
                return None;
            }
            cursor.current()
        };
        Some([part(0)?, part(1)?, part(2)?])
    }

    // Only resolve file hashes on opening the local slots. Redraws and
    // controller input continue to use the immutable catalog's live keys.
    pub(super) fn outfit_by_id(&self, ids: [u32; 3]) -> Option<[u16; 3]> {
        let (catalog, _) = self.selection()?;
        let key = |id| {
            catalog
                .variants
                .iter()
                .position(|&(_, candidate)| candidate == id)
                .map(|index| (index + 1) as u16)
        };
        let keys = [key(ids[0])?, key(ids[1])?, key(ids[2])?];
        self.pieces(keys)?;
        Some(keys)
    }

    pub(super) fn random_outfit(&self, previous: Option<[u16; 3]>) -> Option<[u16; 3]> {
        let (catalog, _) = self.selection()?;
        // Shirts and jackets share the top slot. Accessories are separate.
        let bottoms = catalog.layer_range(2);
        let groups = [0..bottoms.start, bottoms, catalog.layer_range(3)];
        let rng = RandomState::new();
        Some([0usize, 1, 2].map(|i| {
            let old = previous
                .and_then(|keys| keys[i].checked_sub(1))
                .map(usize::from);
            let at = sample(groups[i].clone(), old, rng.hash_one(i) as usize);
            (at + 1) as u16
        }))
    }

    // Browse variants of the three exact products without moving the item
    // picker. Offset zero is the original dye. Avoid the last proposal too
    // when a product has at least two alternative colors.
    pub(super) fn random_colors(
        &self,
        outfit: [u16; 3],
        locked: [bool; 3],
        previous: Option<[u16; 3]>,
    ) -> Option<[u16; 3]> {
        let mut cursor = *self;
        let mut next = outfit;
        let rng = RandomState::new();
        for (i, key) in outfit.into_iter().enumerate() {
            if !cursor.select(key) || cursor.outfit_slot() != Some(i) {
                return None;
            }
            let count = cursor.colors();
            if locked[i] || count < 2 {
                continue;
            }
            let avoid = previous.and_then(|keys| {
                let mut last = cursor;
                (last.select(keys[i]) && last.index == cursor.index)
                    .then(|| (last.color + count - cursor.color) % count)
            });
            let offset = sample(1..count, avoid, rng.hash_one(i) as usize);
            cursor.step_color(offset as isize);
            next[i] = cursor.key();
        }
        Some(next)
    }

    pub(super) fn layer(&self) -> usize {
        self.selection().map_or(0, |(_, p)| p.layer)
    }

    pub(super) fn product(&self) -> usize {
        self.selection()
            .map_or(0, |(c, p)| self.index - c.layers[p.layer].start)
    }

    pub(super) fn color(&self) -> usize {
        self.color
    }

    pub(super) fn layers(&self) -> usize {
        self.selection().map_or(0, |(c, _)| c.layers.len())
    }

    pub(super) fn products(&self) -> usize {
        self.selection().map_or(0, |(c, p)| c.layers[p.layer].len())
    }

    pub(super) fn colors(&self) -> usize {
        self.selection().map_or(0, |(_, p)| p.variants.len())
    }

    pub(super) fn total(&self) -> usize {
        self.selection().map_or(0, |(c, _)| c.variants.len())
    }

    fn layer_range(&self) -> Range<usize> {
        let Some((c, p)) = self.selection() else {
            return 0..0;
        };
        c.layer_range(p.layer)
    }

    pub(super) fn layer_total(&self) -> usize {
        self.layer_range().len()
    }

    fn select_product(&mut self, index: usize) {
        if self.index != index {
            self.index = index;
            self.color = 0;
        }
    }

    pub(super) fn step_layer(&mut self, delta: isize) {
        if let Some((c, p)) = self.selection() {
            let next = step(p.layer, delta, c.layers.len());
            if next != p.layer {
                self.select_product(c.layers[next].start);
            }
        }
    }

    pub(super) fn step_product(&mut self, delta: isize) {
        if let Some((c, p)) = self.selection() {
            let group = &c.layers[p.layer];
            self.select_product(group.start + step(self.index - group.start, delta, group.len()));
        }
    }

    // For a flat next/previous shortcut that can cross layer boundaries.
    pub(super) fn step_all(&mut self, delta: isize) {
        if let Some((c, _)) = self.selection() {
            self.select_product(step(self.index, delta, c.products.len()));
        }
    }

    pub(super) fn step_color(&mut self, delta: isize) {
        if let Some((_, p)) = self.selection() {
            self.color = step(self.color, delta, p.variants.len());
        }
    }

    // A signed jump of ten products, even from the short final page.
    pub(super) fn page(&mut self, delta: isize) {
        let count = self.products() as isize;
        if count > 0 {
            self.step_product(delta.rem_euclid(count) * 10);
        }
    }

    pub(super) fn random(&mut self) {
        self.draw(0..self.total());
    }

    pub(super) fn random_layer(&mut self) {
        self.draw(self.layer_range());
    }

    // Sample individual variants, including every color of a product. Skip
    // the previous piece without a retry loop or repeated catalog filtering.
    fn draw(&mut self, range: Range<usize>) {
        if range.len() < 2 {
            return;
        }
        let Some((catalog, current)) = self.selection() else {
            return;
        };
        let old = current.variants.start + self.color;
        let next = sample(range, Some(old), RandomState::new().hash_one(old) as usize);
        self.set_variant(catalog, next);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_keys_match_every_piece_in_file_order_for_each_lead() {
        let mut ids = std::collections::HashSet::new();
        let mut picker = Picker::default();
        for (mandy, products, layers) in [
            (false, 764, [782, 105, 318, 414, 189, 153, 10, 29]),
            (true, 607, [554, 90, 231, 343, 158, 142, 14, 19]),
        ] {
            picker.set_mandy(mandy);
            assert_eq!(picker.mandy(), mandy);
            assert_eq!(picker.layers(), layers.len());
            assert_eq!(picker.total(), layers.iter().sum::<usize>());
            let mut reopened = picker;
            let mut next = 1;
            let mut models = 0;
            for (layer, expected) in layers.into_iter().enumerate() {
                assert_eq!(picker.layer(), layer);
                assert_eq!(picker.layer_total(), expected);
                models += picker.products();
                for product in 0..picker.products() {
                    assert_eq!(picker.product(), product);
                    let first = picker.current().unwrap();
                    for color in 0..picker.colors() {
                        let piece = picker.current().unwrap();
                        assert!(ids.insert(piece.id));
                        assert_eq!(piece.layer, LAYERS[layer]);
                        assert_eq!(piece.product, first.product);
                        assert_eq!(picker.color(), color);
                        assert_eq!(picker.key(), next);
                        assert_eq!(picker.lookup(next), Some(piece));
                        assert!(reopened.select(next));
                        assert_eq!(reopened, picker);
                        assert_eq!(reopened.current(), Some(piece));
                        picker.step_color(1);
                        next += 1;
                    }
                    assert_eq!(picker.current(), Some(first));
                    picker.step_product(1);
                }
                assert_eq!(picker.product(), 0);
                picker.step_layer(1);
            }
            assert_eq!(models, products);
            assert_eq!(usize::from(next - 1), picker.total());
            let last = reopened;
            for invalid in [0, next, u16::MAX] {
                assert!(reopened.lookup(invalid).is_none());
                assert!(!reopened.select(invalid));
                assert_eq!(reopened, last);
            }
            reopened.step_color(1);
            assert_eq!(reopened.color(), 0);
            reopened.step_all(1);
            assert_eq!(reopened, Picker::new(mandy));
            assert_eq!(picker, Picker::new(mandy));
            assert_eq!(
                picker.current().unwrap().id,
                if mandy { 0xC289_6A70 } else { 0xC04C_0DEC }
            );
        }
        assert_eq!(ids.len(), 3551);
    }

    #[test]
    fn first_mix_keys_match_the_plugin_for_both_leads() {
        for (mandy, keys, ids) in [
            (
                false,
                [1, 0x0378, 0x04B6],
                [0xC04C_0DECu32, 0xFD8E_278A, 0x32ED_DEE1],
            ),
            (
                true,
                [1, 0x0285, 0x036C],
                [0xC289_6A70, 0x7C2F_E4B0, 0xF3A2_81F3],
            ),
        ] {
            let picker = Picker::new(mandy);
            assert_eq!(keys.map(|key| picker.lookup(key).unwrap().id), ids);
        }
    }

    #[test]
    fn color_rolls_keep_products_and_locks_and_skip_available_previous_dyes() {
        for (mandy, ids) in [
            (false, [0x0C6B_C76F, 0xD74B_96C7, 0xB4C7_E277]),
            (true, [0x26AC_DD66, 0xB327_52A2, 0x9C58_5364]),
        ] {
            let picker = Picker::new(mandy);
            let original = picker.outfit_by_id(ids).unwrap();
            let pieces = picker.pieces(original).unwrap();
            for mask in 0u8..8 {
                let locked = std::array::from_fn(|i| mask & (1 << i) != 0);
                let first = picker.random_colors(original, locked, None).unwrap();
                let next = picker.random_colors(original, locked, Some(first)).unwrap();
                let changed = picker.pieces(next).unwrap();
                for i in 0..3 {
                    assert_eq!(pieces[i].layer, changed[i].layer);
                    assert_eq!(pieces[i].product, changed[i].product);
                    assert_eq!(pieces[i].color == changed[i].color, locked[i]);
                    assert_eq!(first[i] == original[i], locked[i]);
                    // Both jackets have just one alternative. The bottoms
                    // and shoes have at least two dyes besides the original.
                    assert_eq!(next[i] == first[i], locked[i] || i == 0);
                }
            }
            let [top, legs, shoes] = original;
            for bad in [[0, legs, shoes], [top, shoes, legs], [top, legs, u16::MAX]] {
                assert_eq!(picker.random_colors(bad, [true; 3], None), None);
            }
        }
    }

    #[test]
    fn pages_and_layers_wrap_in_both_directions() {
        for mandy in [false, true] {
            let mut picker = Picker::new(mandy);
            picker.step_all(-1);
            assert_eq!(picker.layer(), LAYERS.len() - 1);
            assert_eq!(picker.product() + 1, picker.products());
            picker.step_color(-1);
            assert_eq!(picker.color() + 1, picker.colors());
            assert_eq!(usize::from(picker.key()), picker.total());
            picker.step_all(1);
            assert_eq!(picker, Picker::new(mandy));
            for _ in 0..LAYERS.len() {
                let first = picker;
                picker.page(-1);
                let mut compare = first;
                compare.step_product(-10);
                assert_eq!(picker, compare);
                picker.page(1);
                assert_eq!(picker, first);
                picker.step_layer(-1);
            }
        }
    }

    #[test]
    fn random_items_and_outfits_stay_in_their_categories_and_skip_the_last_piece() {
        for mandy in [false, true] {
            let mut picker = Picker::new(mandy);
            let mut old = picker.random_outfit(None).unwrap();
            for _ in 0..32 {
                let id = picker.key();
                picker.random();
                assert_ne!(picker.key(), id);
                let (layer, id) = (picker.layer(), picker.key());
                picker.random_layer();
                assert_eq!(picker.layer(), layer);
                assert_ne!(picker.key(), id);
                let before = picker;
                let new = picker.random_outfit(Some(old)).unwrap();
                assert_eq!(picker, before);
                assert!((0..3).all(|i| old[i] != new[i]));
                let [top, legs, shoes] = new.map(|key| picker.lookup(key).unwrap().layer);
                assert!(LAYERS[..2].contains(&top));
                assert_eq!([legs, shoes], [LAYERS[2], LAYERS[3]]);
                old = new;
            }
        }
    }
}
