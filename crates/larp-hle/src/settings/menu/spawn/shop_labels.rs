//! Selected performance and trim IDs from ACDevkit/Kerosene 0.11.1 (fa6cc9a),
//! data/vehicle_parts.txt for game build 1.0.2.1. See third-party/kerosene/LICENSE (MIT).
//! These are catalog names. A part can be factory equipment, and a preset
//! number is an identifier, never a power multiplier or a measured speed.

/// A slot identifies the category even when the fitted item has no label.
pub(super) fn slot(id: u32) -> Option<&'static str> {
    Some(match id {
        0x1324_C9DA => "Engine",
        0x3A25_339A => "Brakes",
        0x03BC_4FB4 => "Transmission",
        0xE6DE_018F => "Suspension",
        0xCF23_7743 => "Nitrous / boost",
        0xFB1F_80FF => "Engine tune",
        0x9C0E_774C => "Weight",
        0x4732_53EA => "Drivetrain",
        0xDA2A_A669 => "Induction",
        0xBA5D_EDEE => "Air intakes",
        0x8A4A_3454 => "Race prep",
        0x46E7_A30F => "Pro build",
        0x235E_97C9 => "Air filter",
        0x3BE3_6A74 => "Camshafts",
        0x2163_7767 => "Cooling",
        0x895F_E9CB => "Cylinder head",
        0x3850_B474 => "Performance exhaust",
        0x8A9A_DBB6 => "Exhaust manifold",
        0x5396_4537 => "Fuel system",
        0x6D52_07FA => "Ignition",
        0x8456_94EE => "Intake manifold",
        0x2B3E_2378 => "Pistons",
        0xEFF9_F698 => "Valves",
        0x975A_C445 => "Rims",
        0x90C4_FF07 => "Tires",
        0x892F_1B11 => "Tire tread",
        0x814A_6407 => "Brake discs",
        0xE2F7_859B => "Calipers",
        0xFDB5_08CB | 0x6111_A819 => "Primary paint",
        0x9685_3611 | 0x0EE0_D415 => "Accent paint",
        0x805D_8F10 | 0x4626_8FEE => "Livery / wrap",
        0x659D_A09B => "Hood",
        0xE7A4_B1F5 => "Front bumper",
        0x8D48_FD33 => "Rear bumper",
        0xA0E3_AB7F => "Side skirts",
        0x8CB8_1681 => "Spoiler",
        0xBC96_A7E5 => "Roof",
        0x8011_6E55 => "Exhaust",
        0xF977_AF0D => "Seats",
        0x74D5_E091 => "Steering wheel",
        _ => return None,
    })
}

/// As in Controls::capture, only a matching item ID identifies a Garage
/// finish. Its field name is available even when the slot is unknown.
pub(super) fn garage_field(id: u32) -> Option<(&'static str, &'static str)> {
    // Known paint, tint, glow and rim items from ViceHook 0.9.0.
    // Keep display names in the same place as the Garage picker.
    for (field, ids) in [
        (0usize, &[0x1E999670u32, 0xBD7415B9, 0x05F909B9, 0x61474F9A, 0xB0682DDC, 0xF2E0D1BB, 0x157F8FF3, 0xC2526BAE, 0xBFA83E59][..]),
        (7, &[0xB0A8AB70, 0xFA3E35A5, 0xA999392E, 0x72F3A38B, 0xCFB2612E, 0x011C9F39, 0x41439184, 0xE775A937, 0x1B03E709][..]),
        (1, &[0x65F5E3D7, 0x616A4F6A, 0x2CF4CAFC, 0x1B1B682D, 0x77551085, 0x9DF037C6][..]),
        (2, &[0x6B5C3311, 0x9A2FFC41, 0xCCB1EBDE, 0xDF912DC6][..]),
        (3, &[0x4C414588, 0x57FC5D06, 0x59CD60A8, 0x7CFC26FD, 0x43B5481D, 0xB2A8A80F, 0x568675D0, 0x7A98FF1A][..]),
    ] {
        if let Some(i) = ids.iter().position(|&part| part == id) {
            let (label, _, choices) = super::garage::FIELDS[field];
            return choices.get(i).map(|&name| (label, name));
        }
    }
    None
}

pub(super) const NITROUS: u32 = 0x587B_20F4;
// StreetTires::installed requires both of these on a supported bike.
pub(super) const ROAD: u32 = 0x33BC_8B03;
pub(super) const TREAD: u32 = 0x4F35_8237;

/// Resolve only an item reported on this vehicle. Never infer an upgrade
/// from slot presence, model compatibility or a saved Garage request.
pub(super) fn name(id: u32) -> Option<&'static str> {
    if let Some((_, name)) = garage_field(id) {
        return Some(name);
    }
    Some(match id {
        NITROUS => "Nitrous boost",
        ROAD => "Street tire",
        TREAD => "Street tread",
        0x1B6F_6504 => "KERS boost",
        0x03B0_DBD7 => "Turbo upgrade",
        0xA543_027C => "Supercharger upgrade",
        0x30BE_C6CA => "Full intake upgrade",
        0x6385_9D31 => "Upgraded air filter",
        0xE80A_248A => "Induction 1",
        0xD800_8477 => "Induction 2",
        0x003B_B86C => "Induction 3",
        0x12FC_DDEE => "Induction 4",
        0xFB58_1211 => "Transmission level 1",
        0x31CA_7EF5 => "Transmission level 2",
        0x20D4_DD0A => "Transmission level 3",
        0xE5A6_EC1A => "Lowered suspension kit",
        0xCB2D_3BAF => "Raised suspension kit",
        0xB5A6_2D4F => "Motor stage 1",
        0x8824_D259 => "Motor stage 2",
        0xBA45_B69A => "Motor stage 3",
        0x659A_0D44 => "Motor stage 4",
        // Several distinct engine families share the same stage labels.
        0x1D07_C02C | 0x1E89_30A1 | 0x71F2_D7BB | 0x77B1_96AF | 0xA644_5F6C | 0xAD4B_8624
        | 0xC0B2_2743 | 0xD11F_CC53 | 0xE138_DC3E => "Engine stage 1",
        0x1046_941C | 0x202B_6BE6 | 0x84E1_FD99 | 0x86EB_3522 | 0xA063_46E5 | 0xA807_62F2
        | 0xB278_0ACF | 0xDF3A_6888 | 0xEFEB_79A3 => "Engine stage 2",
        0x04BF_7D0E | 0x11ED_CF6B | 0x194A_586E | 0x2711_E7F7 | 0x5523_1E1C | 0x7887_1B1F
        | 0x93CC_2DB7 | 0xA413_6F72 | 0xC2FB_98DA => "Engine stage 3",
        0x05F7_B77F | 0x2894_C4FC | 0x2D58_8206 | 0x83FD_8E1A | 0x86E8_37E1 | 0xAF00_83DC
        | 0xB46A_82A2 | 0xD4AA_3C37 | 0xEE81_5092 => "Engine stage 4",
        0xF818_8E67 => "Brake preset 1",
        0x6FDE_FD93 => "Brake preset 2",
        0x3E1A_5415 => "Brake preset 3",
        0x3C4C_20BF => "Brake preset 4",
        0xAB02_DF33 => "Brake preset 5",
        0x7ACB_AD5E => "Brake preset 6",
        0x2C40_C14E => "Brake preset 7",
        0x264C_85CB => "Brake preset 8",
        0x0E22_60B4 => "Brake preset 9",
        0x4E21_0F7F => "Brake preset 10",
        0x5214_E279 => "Brake preset 11",
        0xCC77_E5BB => "Brake preset 12",
        0x2AD2_A6AC => "Brake preset 13",
        0xD49A_8B19 => "Brake preset 14",
        0x5D88_940D => "Brake preset 15",
        0x84D3_4F89 => "Brake preset 16",
        0xD885_09B0 => "Brake preset 17",
        0xFD9D_4EF8 => "Brake preset 18",
        0xCCE0_4DC1 => "Brake preset 19",
        0x9B0D_2C20 => "Brake preset 20",
        0x92AF_7EE9 => "Brake preset 21",
        0x17A0_94A5 => "Brake preset 22",
        0x69FE_FCFE => "Brake preset 23",
        0x6770_80D4 => "Brake preset 24",
        0xB7A1_18B9 => "Brake preset 25",
        0xDA06_40B0 => "Brake preset 26",
        0x296A_6730 => "Brake preset 27",
        0x615D_D057 | 0x7520_77DC | 0x3D87_08AA => "Sport brake discs",
        0xF466_7550 | 0xE52C_D6DD | 0x183E_3CFF => "Race brake discs",
        0xEFCD_D5C8 | 0xD483_1F33 => "Track brake discs",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_ids_are_distinct_from_slot_ids() {
        assert_eq!(slot(0xCF23_7743), Some("Nitrous / boost"));
        assert_eq!(name(0x587B_20F4), Some("Nitrous boost"));
        assert_eq!(name(0x1B6F_6504), Some("KERS boost"));
        assert_eq!(name(0xCF23_7743), None);
        assert_eq!(slot(0x587B_20F4), None);
        assert_eq!(slot(0x975A_C445), Some("Rims"));
        assert_eq!(name(0x43B5_481D), Some("Ten-spoke Donk"));
        for unknown in [0, u32::MAX, 0xFFFF_FFFE] {
            assert_eq!(slot(unknown), None);
            assert_eq!(name(unknown), None);
        }
    }

    #[test]
    fn stages_presets_and_equipment_keep_their_catalog_meaning() {
        assert_eq!(name(0xD4AA_3C37), Some("Engine stage 4"));
        assert_eq!(name(0x05F7_B77F), name(0xD4AA_3C37));
        assert_eq!(name(0x659A_0D44), Some("Motor stage 4"));
        assert_eq!(name(0x20D4_DD0A), Some("Transmission level 3"));
        assert_eq!(name(0x296A_6730), Some("Brake preset 27"));
        assert_eq!(name(0xE5A6_EC1A), Some("Lowered suspension kit"));
    }
}
