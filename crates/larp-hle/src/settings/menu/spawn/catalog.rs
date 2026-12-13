//! Civilian model identifiers from the ViceHook v0.9.0 spawn list (MIT).
//! https://github.com/0x000NULL/vicehook/blob/v0.9.0/menu/spawnlist.h
//! Only names and keys are supplied here. The game provides the models.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Model {
    pub(super) kind: u32,
    pub(super) group: &'static str,
    pub(super) name: &'static str,
    pub(super) code: &'static str,
    pub(super) key: u64,
}

const fn model(
    kind: u32,
    group: &'static str,
    name: &'static str,
    code: &'static str,
    key: u64,
) -> Model {
    Model {
        kind,
        group,
        name,
        code,
        key,
    }
}

// Keep groups contiguous so the menu can navigate by slices.
#[rustfmt::skip]
pub(super) const MODELS: &[Model] = &[
    model(1, "Sports & supercars", "Banshee", "banshee", 0x4892_BE1F_9E76_DE37),
    model(1, "Sports & supercars", "Carbonizzare", "carbonizzare", 0xAB50_F481_7420_4E80),
    model(1, "Sports & supercars", "Comet Retro", "cometretro", 0xD13C_8787_9EDB_AE35),
    model(1, "Sports & supercars", "Coquette", "coquette", 0xEAAF_21F3_8026_627D),
    model(1, "Sports & supercars", "Elegy", "elegy", 0xD3A1_9CEC_E719_C563),
    model(1, "Sports & supercars", "Emerus", "emerus", 0x9132_B1FA_6B15_6C7C),
    model(1, "Sports & supercars", "Furia", "furia", 0x53A3_F4AE_497E_0C3B),
    model(1, "Sports & supercars", "Growler", "growler", 0x45F4_1128_D3E3_CCE2),
    model(1, "Sports & supercars", "Itali RSX", "italirsx", 0xFC18_EF4C_CE88_602D),
    model(1, "Sports & supercars", "Tempesta", "tempesta", 0xC5DF_EB18_0225_A12A),
    model(1, "Sports & supercars", "Thrax", "thrax", 0x9861_6824_B640_027A),
    model(1, "Sports & supercars", "Zorrusso", "zorrusso", 0xE2DB_600C_92AC_9F01),

    model(1, "Muscle & classics", "Buccaneer", "buccaneer", 0x5E9E_7A5F_19DC_7A1A),
    model(1, "Muscle & classics", "Chino", "chino", 0x6B51_DDE7_9631_8472),
    model(1, "Muscle & classics", "Deviant", "deviant", 0xA647_6A75_8597_B199),
    model(1, "Muscle & classics", "Dominator", "dominator", 0x01A1_AE9A_B238_0F78),
    model(1, "Muscle & classics", "Dominator Classic", "dominatorclassic", 0x5C47_1045_99AA_0B25),
    model(1, "Muscle & classics", "Hermes", "hermes", 0xD15B_07BA_93B8_16BD),
    model(1, "Muscle & classics", "Manana", "manana", 0x3FF9_6578_A9E9_4CCE),
    model(1, "Muscle & classics", "Phoenix", "phoenix", 0x7D40_9A35_DAD5_745B),
    model(1, "Muscle & classics", "Ruiner", "ruiner", 0xFD75_43F3_1248_CA3A),
    model(1, "Muscle & classics", "Stallion", "stallion", 0x48AE_8B3A_D2BC_F538),

    model(1, "City cars", "Akane", "akane", 0x81C1_7FD1_616D_25F4),
    model(1, "City cars", "Buffalo", "buffalo", 0x4A10_7770_FE63_D53A),
    model(1, "City cars", "Cypher", "cypher", 0x321B_763D_0586_6BAD),
    model(1, "City cars", "Emperor", "emperor", 0x8DB3_B5E2_06EA_CA67),
    model(1, "City cars", "Futo", "futo", 0x4C40_15FE_B328_AF2C),
    model(1, "City cars", "Intruder", "intruder", 0xF859_BABF_BA96_80C7),
    model(1, "City cars", "Penumbra FF", "penumbraff", 0xAB82_B7E1_69E2_278E),
    model(1, "City cars", "Primo", "primo", 0x334A_71C4_C0F2_E29E),
    model(1, "City cars", "Raiden", "raiden", 0xF212_6B1F_E8E6_E83C),
    model(1, "City cars", "Zion 2", "zion2", 0x460A_E9E4_BC79_92D1),

    model(1, "SUVs & pickups", "Astron", "astron", 0x2331_29AD_7F00_8CCF),
    model(1, "SUVs & pickups", "Bison", "bison", 0x81BD_C927_EE9C_8D03),
    model(1, "SUVs & pickups", "Bobcat XL", "bobcatxl", 0x5003_005B_5D44_2414),
    model(1, "SUVs & pickups", "Contender", "contender", 0xDEAC_7974_8CD8_CB2C),
    model(1, "SUVs & pickups", "Granger", "granger", 0x1226_EFAF_EE3C_CE80),
    model(1, "SUVs & pickups", "Rancher", "rancher", 0xFDC2_3847_0353_3C75),
    model(1, "SUVs & pickups", "Rebel", "rebel", 0xE6D0_23B8_48F1_A02C),
    model(1, "SUVs & pickups", "Toros", "toros", 0xA018_97A6_CC17_886A),

    model(1, "Bikes & cycles", "BMX", "bmx", 0x70D5_4E4D_4361_6BCB),
    model(1, "Bikes & cycles", "Cruiser", "cruiser", 0xC90B_5928_E300_DA7F),
    model(1, "Bikes & cycles", "Scorcher", "scorcher", 0xB8A9_409B_D69C_586C),
    model(1, "Bikes & cycles", "Tribike", "tribike", 0xC688_6898_E7AA_E4AF),
    model(1, "Bikes & cycles", "Carbon RS", "carbonrs", 0x736D_0698_0A83_4213),
    model(1, "Bikes & cycles", "Enduro", "enduro", 0xC638_8101_2176_A9D4),
    model(1, "Bikes & cycles", "Lectro", "lectro", 0x3E6C_5CF4_7EB6_609D),
    model(1, "Bikes & cycles", "Sanchez", "sanchez", 0x10D3_23D5_55AC_74DB),

    model(2, "Locals & visitors", "Cyclist", "a_f_o_aa_cyclist_sports_mixed_mid_00", 0xB5B2_1776_8F8F_56F3),
    model(2, "Locals & visitors", "Golfer", "a_m_o_aa_golfer_sport_mixed_mid_00", 0xAB8D_F6C2_7B09_EB9B),
    model(2, "Locals & visitors", "Beach local", "a_m_o_aa_retireebeachlocal_casual_mixed_mid_00", 0x5BC5_334B_E839_5BD4),
    model(2, "Locals & visitors", "Tourist", "a_f_m_aa_touristhigh_mixed_mixed_high_00", 0x7CA6_31FE_DD1F_9B70),
    model(2, "Locals & visitors", "Winter visitor", "a_m_o_ca_touristsnowbird_mixed_mixed_mid_00", 0x7083_1D22_53DB_2CA9),
    model(2, "Locals & visitors", "Retiree", "a_f_o_aa_retireebeachlocal_casual_mixed_mid_00", 0x0B2A_5CF2_B5C3_D28E),

    model(2, "At work", "Barista", "s_f_x_aa_baristafranchise_00", 0x8D7F_2218_D217_8BB4),
    model(2, "At work", "Dock worker", "s_m_x_aa_dockworker_00", 0x5C11_2C5E_731C_43FB),
    model(2, "At work", "Bus driver", "s_f_x_aa_driverbus_00", 0xE9F3_5370_86D0_599A),
    model(2, "At work", "Hotel valet", "s_m_x_aa_hotelstaffvalet_00", 0x47B9_C46A_2EA1_6FAD),
    model(2, "At work", "Postal worker", "s_f_x_aa_postalworker_00", 0x937B_49E4_AFC2_3440),
    model(2, "At work", "Delivery driver", "s_m_x_aa_deliverydriverfood_00", 0x3938_8063_FAF8_7852),

    model(3, "Street furniture", "Street bench", "prop_am_bench_01a", 0x4492_D5E6_432E_8193),
    model(3, "Street furniture", "Garden bench", "prop_am_bench_garden_01a", 0x81DA_3C3E_DE4D_E7BB),
    model(3, "Street furniture", "Cardboard sign", "prop_am_sign_cardboard_01a", 0x9A64_ABED_46A8_A883),
    model(3, "Street furniture", "Exit sign", "prop_am_sign_exit_01a", 0x0F23_AC4E_1C46_A5AE),

    model(3, "Luggage", "Briefcase", "prop_am_bag_briefcase_01a", 0x2730_74FB_2641_8A13),
    model(3, "Luggage", "Laptop bag", "prop_am_bag_laptop_01a", 0x5B93_90BF_5896_DDB7),
    model(3, "Luggage", "Flight case", "prop_am_flightcase_01a", 0xF53F_C1B7_40B1_092C),
    model(3, "Luggage", "Suitcase", "prop_am_luggage_01a", 0x87B8_5BA0_0CF6_BC27),

    model(3, "Beach gear", "Beach bag", "prop_am_beach_bag_01a", 0x54D3_A6BA_1BF1_A5F2),
    model(3, "Beach gear", "Beach ball", "prop_am_beachball_01a", 0xE5F2_391D_468C_4722),
    model(3, "Beach gear", "Bodyboard", "prop_am_boogie_board_01a", 0xD876_E4DA_700C_A52D),
    model(3, "Beach gear", "Cooler", "prop_am_coolbox_01a", 0x9CF1_60FC_793C_0153),
];

#[cfg(test)]
mod tests {
    use super::MODELS;
    use std::collections::HashSet;

    #[test]
    fn unique_models_fit_the_menu_and_groups_stay_together() {
        let mut keys = HashSet::new();
        let mut codes = HashSet::new();
        let mut labels = HashSet::new();
        let mut groups = HashSet::new();
        let mut previous = None;
        let mut counts = [0; 3];
        for m in MODELS {
            assert!((1..=3).contains(&m.kind));
            counts[m.kind as usize - 1] += 1;
            assert!(m.key != 0 && keys.insert(m.key));
            assert!(codes.insert(m.code) && labels.insert((m.kind, m.name)));
            for (label, limit) in [(m.name, 24), (m.group, 20)] {
                assert!(!label.is_empty() && label.len() <= limit && label.trim() == label);
                assert!(label.bytes().all(|b| b.is_ascii_graphic() || b == b' '));
            }
            assert!(!m.code.is_empty());
            assert!(
                m.code
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
            );
            let group = (m.kind, m.group);
            if previous != Some(group) {
                assert!(groups.insert(group), "noncontiguous group: {group:?}");
                previous = Some(group);
            }
        }
        assert_eq!(counts, [48, 12, 12]);
    }

    #[test]
    fn all_keys_follow_the_source_model_name_algorithm() {
        for model in MODELS {
            assert_eq!(model.key, model_key(model.code), "{}", model.code);
        }
    }

    // Low word of MurmurHash3 x64_128, seed 0. Recompute independently in
    // tests so a mistyped model name or numeric key cannot silently pass.
    fn model_key(code: &str) -> u64 {
        const C1: u64 = 0x87c3_7b91_1142_53d5;
        const C2: u64 = 0x4cf5_ad43_2745_937f;

        fn finish(mut x: u64) -> u64 {
            x = (x ^ (x >> 33)).wrapping_mul(0xff51_afd7_ed55_8ccd);
            x = (x ^ (x >> 33)).wrapping_mul(0xc4ce_b9fe_1a85_ec53);
            x ^ (x >> 33)
        }

        let (mut a, mut b) = (0u64, 0u64);
        for block in code.as_bytes().chunks(16) {
            let mut bytes = [0u8; 16];
            bytes[..block.len()].copy_from_slice(block);
            let left = u64::from_le_bytes(bytes[..8].try_into().unwrap());
            let right = u64::from_le_bytes(bytes[8..].try_into().unwrap());
            a ^= left.wrapping_mul(C1).rotate_left(31).wrapping_mul(C2);
            if block.len() == 16 {
                a = a
                    .rotate_left(27)
                    .wrapping_add(b)
                    .wrapping_mul(5)
                    .wrapping_add(0x52dc_e729);
            }
            b ^= right.wrapping_mul(C2).rotate_left(33).wrapping_mul(C1);
            if block.len() == 16 {
                b = b
                    .rotate_left(31)
                    .wrapping_add(a)
                    .wrapping_mul(5)
                    .wrapping_add(0x3849_5ab5);
            }
        }
        a ^= code.len() as u64;
        b ^= code.len() as u64;
        a = a.wrapping_add(b);
        b = b.wrapping_add(a);
        finish(a).wrapping_add(finish(b))
    }
}
