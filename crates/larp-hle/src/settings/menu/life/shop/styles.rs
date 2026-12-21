//! Matched themes use distinct IDs for each lead. Resolve the IDs once
//! against the same allowlist used when loading a saved store outfit.
use super::Picker;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pool {
    Pieces,
    AllStyles,
    Beach,
    Street,
    Sport,
    NightOut,
    Outdoors,
}
use Pool::{Beach, NightOut, Outdoors, Sport, Street};

pub(super) const POOLS: &[Pool] = &[
    Pool::Pieces, Pool::AllStyles, Beach, Street, Sport, NightOut, Outdoors,
];

impl Pool {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Pieces => "All pieces",
            Self::AllStyles => "All styles",
            Beach => "Beach",
            Street => "Street",
            Sport => "Sport",
            NightOut => "Night out",
            Outdoors => "Outdoors",
        }
    }

    // Pick one whole recipe. After applying locks, a different name can
    // still produce the current outfit. Exclude it before drawing.
    pub(super) fn draw(
        self,
        mandy: bool,
        current: [u16; 3],
        locked: [bool; 3],
        sample: usize,
    ) -> Option<(usize, [u16; 3])> {
        let mut choices = SETS.iter().enumerate().filter_map(|(i, style)| {
            if self != Pool::AllStyles && self != style.group {
                return None;
            }
            let next = style.preview(mandy, current, locked);
            (next != current).then_some((i, next))
        });
        let count = choices.clone().count();
        choices.nth(sample.checked_rem(count)?)
    }
}

// Name, group, Jason and Mandy. Each triple is a shirt, bottoms and shoes, including
// the exact dye. No jacket depends on a shirt already worn by the character.
const RECIPES: &[(&str, Pool, [u32; 3], [u32; 3])] = &[
    (
        "Palm Cove",
        Beach,
        [0x54DD_B8BE, 0x1DEC_ACF2, 0x7BA2_CEA2],
        [0xBB24_0803, 0x7A7F_5A24, 0x6310_B740],
    ),
    (
        "Flamingo Friday",
        Street,
        [0xCA91_710B, 0x7C04_37E2, 0x0229_87C7],
        [0x9192_8F85, 0x7E6C_8EE9, 0x0383_BB78],
    ),
    (
        "Velvet Rope",
        NightOut,
        [0xF767_B83D, 0x7F78_BCDD, 0x11EB_277E],
        [0x5513_6539, 0xA868_84D4, 0x40BF_0C35],
    ),
    (
        "Vintage Vinyl",
        Street,
        [0x7D14_8782, 0x08E4_B12C, 0x659C_EB3E],
        [0xD22E_35AB, 0x898D_03B9, 0x4B43_36F3],
    ),
    (
        "Key Lento Dawn",
        Beach,
        [0x38C1_7BF2, 0xEBA2_7835, 0xD4B0_1EA8],
        [0x0A75_B296, 0x034B_989D, 0xD452_6D76],
    ),
    (
        "Track Club",
        Sport,
        [0x35BF_1458, 0x2382_3288, 0xBB3A_BAFB],
        [0xC370_F539, 0x4E9C_E8BE, 0x78CA_7E63],
    ),
    (
        "Mangrove Trail",
        Outdoors,
        [0x3C8B_6AFF, 0xAAE0_7AF0, 0xEDD2_AB63],
        [0x1228_9416, 0x3AFF_CCC4, 0x9970_0AAD],
    ),
    (
        "Moonlit Marina",
        NightOut,
        [0x6874_DC78, 0x4779_48CC, 0xFAB4_EC5A],
        [0xE6E3_79E8, 0x8386_5E92, 0x8010_94C7],
    ),
    (
        "Pit Stop",
        Outdoors,
        [0x3542_D200, 0x0AA9_F1B2, 0xFB77_97A3],
        [0xF403_17DB, 0x6A51_115D, 0x7FF5_9A9F],
    ),
    (
        "Neon Courts",
        Sport,
        [0x7DFE_ECF4, 0x6D8E_6665, 0x8CDE_9F61],
        [0x9BD6_4537, 0xC1D7_E7DB, 0x02C0_49AC],
    ),
    (
        "Lake Cabin",
        Outdoors,
        [0xC0ED_168F, 0x0DA6_4A05, 0x753D_0B38],
        [0x5CB2_0601, 0x3E4F_39A9, 0x08BB_ECEA],
    ),
    (
        "Sunset Terrace",
        NightOut,
        [0x8130_866B, 0x84EE_7E8B, 0xE0C6_4535],
        [0x4831_4B75, 0xD747_6291, 0xAC9B_E75F],
    ),
    (
        "Ocean Beach",
        Beach,
        [0x1EA5_D320, 0x635F_2675, 0xB8A4_248E],
        [0x3906_F85D, 0x9427_1553, 0x9C42_DA8A],
    ),
    (
        "Fairway Green",
        Sport,
        [0x0A6B_F24B, 0xBB5A_E258, 0xE080_B3CE],
        [0x8EC1_0750, 0x1221_8DA4, 0xBECE_09BC],
    ),
    (
        "After Hours",
        NightOut,
        [0x9D56_053B, 0xA39C_3BEA, 0xF218_0BBE],
        [0x249D_1F28, 0x9D8D_DCD1, 0x4526_856C],
    ),
    (
        "Bait Shop",
        Outdoors,
        [0x899D_52A8, 0x20E5_29F9, 0xD266_7814],
        [0xEBD2_B7D5, 0xC87C_7D4C, 0xEF87_E16D],
    ),
    (
        "Boardwalk Run",
        Beach,
        [0x791A_799E, 0x3B4D_B0C6, 0x68B0_49BB],
        [0x6D55_C601, 0x1D1A_AA6B, 0x3CA9_DF52],
    ),
    (
        "Double Denim",
        Street,
        [0x29BB_85EE, 0x9982_FF2F, 0x5A5B_6506],
        [0xD99F_400F, 0xC80D_EEAC, 0xED00_4ACF],
    ),
    (
        "City Limits",
        Street,
        [0xD4D7_EA19, 0x8F51_ED0D, 0xA704_F122],
        [0x2CF6_77CA, 0x0595_AD5A, 0x96F7_F21D],
    ),
    (
        "Power Hour",
        Sport,
        [0x9AA9_BC29, 0x15D8_9735, 0xDDBF_CE94],
        [0xDE5A_E5C4, 0x1624_3BC6, 0xDE39_C9AF],
    ),
];

pub(super) struct Style {
    pub(super) name: &'static str,
    group: Pool,
    pub(super) outfits: [[u16; 3]; 2],
}

impl Style {
    pub(super) fn preview(&self, mandy: bool, current: [u16; 3], locked: [bool; 3]) -> [u16; 3] {
        let set = self.outfits[usize::from(mandy)];
        std::array::from_fn(|i| if locked[i] { current[i] } else { set[i] })
    }
}

pub(super) static SETS: LazyLock<Vec<Style>> = LazyLock::new(|| {
    let jason = Picker::new(false);
    let mandy = Picker::new(true);
    RECIPES
        .iter()
        .filter_map(|&(name, group, his, hers)| {
            Some(Style {
                name,
                group,
                outfits: [jason.outfit_by_id(his)?, mandy.outfit_by_id(hers)?],
            })
        })
        .collect()
});

#[test]
fn every_style_has_two_distinct_and_complete_sets_with_exact_dyes() {
    let mut names = std::collections::HashSet::new();
    let mut looks = std::collections::HashSet::new();
    assert_eq!(SETS.len(), RECIPES.len());
    assert_eq!(SETS.len(), 20);
    for (style, &(name, group, his, hers)) in SETS.iter().zip(RECIPES) {
        assert_eq!(style.name, name);
        assert_eq!(style.group, group);
        assert!(names.insert(name) && !name.is_empty() && name.len() <= 21);
        for (mandy, ids) in [(false, his), (true, hers)] {
            assert!(looks.insert(ids));
            let picker = Picker::new(mandy);
            let keys = style.outfits[usize::from(mandy)];
            let parts = picker.pieces(keys).unwrap();
            assert_eq!(parts.map(|p| p.layer), ["Shirts", "Bottoms", "Shoes"]);
            assert_eq!(parts.map(|p| p.id), ids);
            assert!(Picker::new(!mandy).outfit_by_id(ids).is_none());
        }
    }
}

#[test]
fn style_draw_reaches_every_matching_set_without_repeating_the_current_preview() {
    assert_eq!(POOLS[0], Pool::Pieces);
    assert_eq!(POOLS[1], Pool::AllStyles);
    let mut groups = Vec::new();
    for &pool in &POOLS[2..] {
        let matches: Vec<_> = SETS.iter().filter(|s| s.group == pool).collect();
        assert_eq!(matches.len(), 4, "{pool:?}");
        groups.extend(matches.into_iter().map(|s| s.name));
    }
    groups.sort_unstable();
    groups.dedup();
    assert_eq!(groups.len(), SETS.len());

    for mandy in [false, true] {
        let lead = usize::from(mandy);
        for &pool in &POOLS[1..] {
            for before in SETS.iter() {
                let current = before.outfits[lead];
                for mask in 0u8..8 {
                    let locked = std::array::from_fn(|i| mask & (1 << i) != 0);
                    let mut expected = Vec::new();
                    for (i, style) in SETS.iter().enumerate() {
                        if pool != Pool::AllStyles && pool != style.group {
                            continue;
                        }
                        let mut next = current;
                        for j in 0..3 {
                            if !locked[j] {
                                next[j] = style.outfits[lead][j];
                            }
                        }
                        if next != current {
                            expected.push((i, next));
                        }
                    }
                    assert_eq!(expected.is_empty(), mask == 7);
                    for (sample, &choice) in expected.iter().enumerate() {
                        assert_eq!(pool.draw(mandy, current, locked, sample), Some(choice));
                    }
                    assert_eq!(
                        pool.draw(mandy, current, locked, expected.len()),
                        expected.first().copied(),
                    );
                }
            }
        }
    }
}
