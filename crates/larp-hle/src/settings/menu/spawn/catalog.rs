//! Vehicle, civilian and prop identifiers from ViceHook v0.9.0 (MIT).
//! Kerosene 9bdbe08 (MIT) supplies the 1.0.2.1 roster, including the two
//! damaged buses and Sandking XL, vehicle labels and wildlife codes.
//! See docs/catalog.md and third-party/{vicehook,kerosene}/LICENSE.
//! The game provides every model.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Model {
    pub(super) kind: u32,
    pub(super) group: &'static str,
    pub(super) name: &'static str,
    pub(super) code: &'static str,
    pub(super) key: u64,
}

impl Model {
    // These models are useful for staging but have no reliable driver seat.
    // Never ask the game to put the player inside them, even from a pin.
    pub(super) fn placement_only(self) -> bool {
        matches!(self.group, "Cargo trailers" | "Utility trailers" | "Trains")
            || matches!(self.code, "bus2_dmg" | "bus2_frag" | "inflatableflamingo" | "inflatabletowring")
    }

    pub(super) fn start_wide(self) -> bool {
        matches!(self.group,
            "Helicopters" | "Planes" | "Yachts & fishing" | "Buses" | "Industry & farming"
                | "Cargo trailers" | "Utility trailers" | "Trains" | "Military")
            || matches!(self.code, "firetruk2" | "riot")
    }

    pub(super) fn site_tip(self) -> Option<&'static str> {
        Some(match self.group {
            "Helicopters" => "Use an open pad. Leave room for the rotors and tail.",
            "Planes" => "Face an empty runway. Check both wingtips before you spawn.",
            "Boats & jet skis" | "Yachts & fishing" | "Kayaks & floats" =>
                "Face open water from a low dock. Check the landing spot.",
            "Trains" => "Place one piece on open track. No driving or rail alignment.",
            "Cargo trailers" | "Utility trailers" =>
                "Use an empty lot. Places one trailer without a tow vehicle.",
            "Buses" | "Industry & farming" | "Military" | "Emergency & security" =>
                "Leave space on all sides. Use an empty lot or a wide road.",
            _ => return None,
        })
    }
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
    model(1, "Sports & supercars", "Comet S2", "comet7", 0xF061_C096_18DF_81F2),
    model(1, "Sports & supercars", "Coquette", "coquette", 0xEAAF_21F3_8026_627D),
    model(1, "Sports & supercars", "Coquette D10", "coquette4", 0x96F7_9E5E_3405_B7E9),
    model(1, "Sports & supercars", "Elegy", "elegy", 0xD3A1_9CEC_E719_C563),
    model(1, "Sports & supercars", "Emerus", "emerus", 0x9132_B1FA_6B15_6C7C),
    model(1, "Sports & supercars", "Furia", "furia", 0x53A3_F4AE_497E_0C3B),
    model(1, "Sports & supercars", "Growler", "growler", 0x45F4_1128_D3E3_CCE2),
    model(1, "Sports & supercars", "Itali RSX", "italirsx", 0xFC18_EF4C_CE88_602D),
    model(1, "Sports & supercars", "Jugular", "jugular", 0x910B_1F81_91B0_BE04),
    model(1, "Sports & supercars", "Neon", "neon", 0xE37C_F089_BDAF_E9F0),
    model(1, "Sports & supercars", "Tempesta", "tempesta", 0xC5DF_EB18_0225_A12A),
    model(1, "Sports & supercars", "Thrax", "thrax", 0x9861_6824_B640_027A),
    model(1, "Sports & supercars", "Vitello", "vitello", 0xB6D4_DCD1_E5AC_CBE0),
    model(1, "Sports & supercars", "Zorrusso", "zorrusso", 0xE2DB_600C_92AC_9F01),

    model(1, "Motorcycles", "Alvino V1", "alvinov1", 0x303F_CE14_BF76_7611),
    model(1, "Motorcycles", "Avarus", "avarus", 0x94A0_AD09_2C47_0C9D),
    model(1, "Motorcycles", "Carbon RS", "carbonrs", 0x736D_0698_0A83_4213),
    model(1, "Motorcycles", "Cliffhanger (1972)", "cliffhanger", 0x0664_E3EC_EF20_12C2),
    model(1, "Motorcycles", "Double-T", "double", 0xBBE5_73F0_B7DA_49A8),
    model(1, "Motorcycles", "Enduro", "enduro", 0xC638_8101_2176_A9D4),
    model(1, "Motorcycles", "Esskey", "esskey", 0x87B6_C9B7_09DD_0B2F),
    model(1, "Motorcycles", "FCR 1000", "fcr", 0xC7F6_46CD_87F9_A2F4),
    model(1, "Motorcycles", "Lectro", "lectro", 0x3E6C_5CF4_7EB6_609D),
    model(1, "Motorcycles", "Manchez", "manchez", 0x5021_84DC_CEAD_EC47),
    model(1, "Motorcycles", "Nightblade", "nightblade2", 0xA31E_FFE4_28B7_274C),
    model(1, "Motorcycles", "Pulsebike", "pulsebike", 0x036F_E6FD_0A39_59A0),
    model(1, "Motorcycles", "Ragno", "ragno", 0x5CC6_2112_F58B_4E42),
    model(1, "Motorcycles", "SFB 1000", "sfb1000", 0x074C_429D_DE95_0BC5),
    model(1, "Motorcycles", "Sanchez", "sanchez", 0x10D3_23D5_55AC_74DB),
    model(1, "Motorcycles", "Sovereign 107", "sovereign107", 0x9E72_6DFF_C8D2_2DEC),
    model(1, "Motorcycles", "Zombie Bobber", "zombieb", 0xABC6_A0AF_403D_7B74),

    model(1, "Quads & off-road", "Bandito (1977)", "bandito", 0xAE4C_6DB4_025A_B2FE),
    model(1, "Quads & off-road", "Bison (1995)", "bison4", 0x6034_E585_C058_FD02),
    model(1, "Quads & off-road", "Blast", "blast", 0xFDA9_BEA1_D416_F987),
    model(1, "Quads & off-road", "Dominator Buggy (1967)", "dominatorbuggy", 0x10B5_62DE_C1E1_38AA),
    model(1, "Quads & off-road", "Injection (1973)", "bfinjection4", 0xE154_8070_616D_0EAA),
    model(1, "Quads & off-road", "Marshall", "marshall", 0x218E_D659_6DF2_B209),
    model(1, "Quads & off-road", "Mesa", "mesa", 0xBFB1_B6CF_400D_352A),
    model(1, "Quads & off-road", "Outlaw", "outlaw", 0x047F_7E80_7B40_7545),
    model(1, "Quads & off-road", "Street Blazer", "blazer4", 0xF72D_3397_7C9E_3BBB),
    model(1, "Quads & off-road", "Swamp Blaster", "swamp", 0x1064_EA86_4C37_F874),
    model(1, "Quads & off-road", "Verus", "verus", 0x4B82_320C_C529_3143),
    model(1, "Quads & off-road", "Wastelander", "wastelander", 0x37BB_C466_9497_0469),

    model(1, "Sports classics", "Cheetah (1995)", "cheetah2", 0xA7F6_AF9F_0637_077C),
    model(1, "Sports classics", "Coquette (1964)", "coquette2", 0xD71B_36A1_BD18_A62C),
    model(1, "Sports classics", "Devanity (1959)", "devanity", 0xE0E7_4980_BEB4_5423),
    model(1, "Sports classics", "Impaler (1980)", "impaler6", 0x263B_ED25_BE0A_4AFA),
    model(1, "Sports classics", "Infernus (1996)", "infernus2", 0x5416_13F9_417C_82BA),
    model(1, "Sports classics", "Kit Car", "wymankitcar", 0x4D7D_198C_1208_432D),
    model(1, "Sports classics", "Lasso (1990)", "lasso", 0xEBFC_1000_21CE_01E2),
    model(1, "Sports classics", "Mamba GT (1964)", "mambagt", 0x7BC4_9229_355A_3150),
    model(1, "Sports classics", "Manana", "manana", 0x3FF9_6578_A9E9_4CCE),
    model(1, "Sports classics", "Parkland (1971)", "parkland", 0xB0BE_6E84_D970_FC62),
    model(1, "Sports classics", "Sentinel (1985)", "sentinelclassic2", 0x4956_E53A_FB9A_E09A),
    model(1, "Sports classics", "Stanier (1955)", "stanier55", 0xE573_5C41_2901_4981),
    model(1, "Sports classics", "Sungrazer (1961)", "sungrazer", 0x4491_DD0C_59FF_2889),
    model(1, "Sports classics", "Woodland (1985)", "woodland", 0x78BD_E005_5076_A5DE),

    model(1, "Muscle & classics", "Buccaneer", "buccaneer", 0x5E9E_7A5F_19DC_7A1A),
    model(1, "Muscle & classics", "Chino", "chino", 0x6B51_DDE7_9631_8472),
    model(1, "Muscle & classics", "Deviant", "deviant", 0xA647_6A75_8597_B199),
    model(1, "Muscle & classics", "Dominator", "dominator", 0x01A1_AE9A_B238_0F78),
    model(1, "Muscle & classics", "Dominator Classic", "dominatorclassic", 0x5C47_1045_99AA_0B25),
    model(1, "Muscle & classics", "Dominator GT", "dominator9", 0x72D7_BF7E_D381_CA0C),
    model(1, "Muscle & classics", "Gauntlet Custom (1969)", "gauntlet5", 0x89A0_FB6C_8537_830E),
    model(1, "Muscle & classics", "Gauntlet Hellfire", "gauntlet4", 0x1E4C_5B33_9626_C217),
    model(1, "Muscle & classics", "Hermes", "hermes", 0xD15B_07BA_93B8_16BD),
    model(1, "Muscle & classics", "Hustler (1932)", "hustler", 0x2F81_C06C_C0A6_06B0),
    model(1, "Muscle & classics", "Phoenix", "phoenix", 0x7D40_9A35_DAD5_745B),
    model(1, "Muscle & classics", "Ruiner", "ruiner", 0xFD75_43F3_1248_CA3A),
    model(1, "Muscle & classics", "Slamvan (1956)", "slamvan", 0xC510_1D81_7A67_6095),
    model(1, "Muscle & classics", "Stallion", "stallion", 0x48AE_8B3A_D2BC_F538),
    model(1, "Muscle & classics", "Transgressor (1967)", "transgressor", 0x7243_9F02_BA1A_9AC3),
    model(1, "Muscle & classics", "Tulip (1972)", "tulip", 0x3D45_E1E6_9EC0_9232),
    model(1, "Muscle & classics", "Tulip M-100 (1978)", "tulip2", 0x606B_3275_2096_2239),
    model(1, "Muscle & classics", "Vamos (1974)", "vamos", 0x4D2A_4F54_6914_F0A4),

    model(1, "City cars", "Akane", "akane", 0x81C1_7FD1_616D_25F4),
    model(1, "City cars", "Animus", "animus", 0xDA58_F0E6_EFC4_0711),
    model(1, "City cars", "Asterope GZ", "asterope2", 0x3E06_C578_06FD_ECD2),
    model(1, "City cars", "Blista (1985)", "blista2", 0x2C2A_ED8C_DC20_8C27),
    model(1, "City cars", "Bogan", "bogan", 0xF2AE_22B4_FF88_4488),
    model(1, "City cars", "Buffalo", "buffalo", 0x4A10_7770_FE63_D53A),
    model(1, "City cars", "Buffalo (2019)", "buffalo6", 0x006F_B871_5D52_8CAE),
    model(1, "City cars", "Chavos XS", "chavosxs", 0x08B5_2B6B_0C6D_8F2C),
    model(1, "City cars", "Emperor", "emperor", 0x8DB3_B5E2_06EA_CA67),
    model(1, "City cars", "Feroci (1998)", "feroci", 0x0964_12BE_222F_408B),
    model(1, "City cars", "Greta", "greta", 0x1A57_DBC3_7E9F_7092),
    model(1, "City cars", "Grouse (1992)", "grouse", 0xD9B8_ECE0_77B5_5D68),
    model(1, "City cars", "Impaler (2020)", "meritlx", 0xD955_DFF6_2D34_D472),
    model(1, "City cars", "Impaler SZ (1995)", "impaler5", 0xA8F6_8CE7_E46E_0D83),
    model(1, "City cars", "Intruder", "intruder", 0xF859_BABF_BA96_80C7),
    model(1, "City cars", "Lowline", "lowline", 0xE72C_8698_3FEF_4C16),
    model(1, "City cars", "PMP 700", "pmp700", 0x3907_B800_D618_0FB1),
    model(1, "City cars", "Primo", "primo", 0x334A_71C4_C0F2_E29E),
    model(1, "City cars", "Raiden", "raiden", 0xF212_6B1F_E8E6_E83C),
    model(1, "City cars", "Schafter S", "schafters", 0xFC18_BB00_1EEE_AB2F),
    model(1, "City cars", "Schafter V12", "schafter3", 0x503D_4B61_78ED_53FF),
    model(1, "City cars", "Schutzen", "schutzen", 0x2334_AD44_ED97_1FF4),
    model(1, "City cars", "Stanier (1998)", "stanier", 0x7237_3068_D9E0_599E),
    model(1, "City cars", "Stanier G2", "stanierg2", 0xBF0A_70C5_2349_C98F),
    model(1, "City cars", "Sugoi", "sugoi", 0x370B_E17E_0B6B_7ED5),
    model(1, "City cars", "Sultan", "sultan", 0x17E4_7FD6_41C9_4862),
    model(1, "City cars", "Tailgater S", "tailgater2", 0x973E_6181_F0D8_79DD),
    model(1, "City cars", "V-STR", "vstr", 0xFD47_A5EC_186F_2E11),
    model(1, "City cars", "Willard", "willard", 0xB30F_87FE_30CA_5AC0),

    model(1, "Luxury & coupes", "8F Drafter", "drafter", 0x23C1_7EE8_ED35_894A),
    model(1, "Luxury & coupes", "Arcturus (1993)", "arcturus", 0x6CA9_6923_A869_BA29),
    model(1, "Luxury & coupes", "Cypher", "cypher", 0x321B_763D_0586_6BAD),
    model(1, "Luxury & coupes", "Dominator ASP", "dominator7", 0xC9B1_8CF6_B7CC_F553),
    model(1, "Luxury & coupes", "FR36", "fr36", 0xD8AD_81C9_4214_C243),
    model(1, "Luxury & coupes", "Futo", "futo", 0x4C40_15FE_B328_AF2C),
    model(1, "Luxury & coupes", "Jubilee", "jubilee", 0xDFED_AFE6_AF05_44CA),
    model(1, "Luxury & coupes", "Paragon", "paragon", 0xD97C_B42A_0C5C_C67D),
    model(1, "Luxury & coupes", "Penumbra", "penumbra", 0xF213_540D_1A44_A7F7),
    model(1, "Luxury & coupes", "Penumbra FF", "penumbraff", 0xAB82_B7E1_69E2_278E),
    model(1, "Luxury & coupes", "Vectre", "vectre", 0xCAD6_2DB3_5E82_D608),
    model(1, "Luxury & coupes", "Vigero ZX Convertible", "vigero3", 0x3003_4415_462A_23E1),
    model(1, "Luxury & coupes", "Windsor Drop", "windsor2", 0xE35F_4C93_2B2E_9C3F),
    model(1, "Luxury & coupes", "APOC (Zion 2)", "zion2", 0x460A_E9E4_BC79_92D1),

    model(1, "SUVs", "Aleutian", "aleutian", 0x96CE_D66C_2114_14ED),
    model(1, "SUVs", "Allander", "allander", 0xF6A2_671D_B763_F034),
    model(1, "SUVs", "Astron", "astron", 0x2331_29AD_7F00_8CCF),
    model(1, "SUVs", "Baller", "baller2", 0xAC66_DA55_BED1_EB5F),
    model(1, "SUVs", "Baller ST-D", "baller8", 0x4099_2EE4_E6B8_203D),
    model(1, "SUVs", "Cavalcade XL", "cavalcade3", 0xE10E_C779_8610_3679),
    model(1, "SUVs", "Dorado", "dorado", 0x109C_2715_0483_CB0F),
    model(1, "SUVs", "Dubsta", "dubsta", 0x2E0B_7176_D197_8A5C),
    model(1, "SUVs", "Granger", "granger", 0x1226_EFAF_EE3C_CE80),
    model(1, "SUVs", "Granger 3600LX", "granger3600lx", 0xEAA6_3C6E_490A_96D5),
    model(1, "SUVs", "Gresley XT", "gresleyxt", 0x879E_06EC_BD25_69E2),
    model(1, "SUVs", "Hellion (1995)", "hellion", 0xFDF0_D712_CD97_F52C),
    model(1, "SUVs", "Landstalker XL", "landstalker2", 0x0969_E976_D376_E60B),
    model(1, "SUVs", "Montagne", "montagne", 0xAB8A_9425_D879_B1C4),
    model(1, "SUVs", "Montagne XL", "montagnexl", 0xA50F_1E01_37DD_851F),
    model(1, "SUVs", "Rebla GTS", "reblagts", 0x98DF_87F7_F6F8_963D),
    model(1, "SUVs", "Toros", "toros", 0xA018_97A6_CC17_886A),
    model(1, "SUVs", "XLS", "xls", 0x4BAA_0F62_2BBA_B2AD),

    model(1, "Pickups", "Bison", "bison", 0x81BD_C927_EE9C_8D03),
    model(1, "Pickups", "Bison 1800", "bison1800", 0x0900_32E0_9079_F6FE),
    model(1, "Pickups", "Bison 3800", "bison3800", 0x8F3A_F4A6_D609_6AE5),
    model(1, "Pickups", "Bison 900 (1995)", "bison900", 0x9F29_DF31_FB88_898F),
    model(1, "Pickups", "Bobcat 500 (1955)", "declasse500", 0xB9B9_435D_F4F3_2CE5),
    model(1, "Pickups", "Bobcat XL", "bobcatxl", 0x5003_005B_5D44_2414),
    model(1, "Pickups", "Caracara 4x4", "caracara4x4", 0x72FF_33CB_56CB_AFCB),
    model(1, "Pickups", "Contender", "contender", 0xDEAC_7974_8CD8_CB2C),
    model(1, "Pickups", "Crawler (1982)", "crawler", 0xAEBB_E86D_FF3F_AC68),
    model(1, "Pickups", "Ganado (1970)", "ganado", 0x65A4_6D35_B8A9_CFAD),
    model(1, "Pickups", "Kamacho", "kamacho", 0x42DC_813E_B4C3_3611),
    model(1, "Pickups", "Montagne Pickup", "montagnepu", 0xF872_5D4D_916C_3935),
    model(1, "Pickups", "Picador (1972)", "picador", 0x0BF6_0E40_7434_5147),
    model(1, "Pickups", "Rancher", "rancher", 0xFDC2_3847_0353_3C75),
    model(1, "Pickups", "Rebel", "rebel", 0xE6D0_23B8_48F1_A02C),
    model(1, "Pickups", "Reclaimer", "reclaimer", 0x2C53_994D_504C_B073),
    model(1, "Pickups", "Reclaimer (1970)", "reclaimerclassic", 0x272C_FEA2_B47C_0A26),
    model(1, "Pickups", "Riata", "riata", 0x1798_B68C_10F9_C5D6),
    model(1, "Pickups", "Riata (1970)", "riataclassic", 0xFD9F_B602_2CD2_E727),
    model(1, "Pickups", "Sandking XT", "sandkingxt", 0x0BC3_14DB_3E5F_F14F),
    model(1, "Pickups", "Sandking XL", "sandking_4dr", 0x5414_B212_485D_F7C9),
    model(1, "Pickups", "Walton (1981)", "walton", 0xB74B_3DC9_EF39_491E),
    model(1, "Pickups", "Yosemite (1967)", "yosemite", 0x3A3B_70BC_9FAE_DEE9),
    model(1, "Pickups", "Yosemite 1500", "yosemite1500", 0x896C_98E9_E590_C2EB),

    model(1, "Bicycles & scooters", "Aphid", "aphid", 0x64C0_0B97_DCD6_5192),
    model(1, "Bicycles & scooters", "BMX", "bmx", 0x70D5_4E4D_4361_6BCB),
    model(1, "Bicycles & scooters", "Boomazoom scooter", "mobilityscooter", 0x3CBD_42C5_0F14_6E14),
    model(1, "Bicycles & scooters", "Cruiser", "cruiser", 0xC90B_5928_E300_DA7F),
    model(1, "Bicycles & scooters", "Crusher", "crusher", 0x4750_05FA_8339_4E3E),
    model(1, "Bicycles & scooters", "Erode", "erode", 0x80E3_E11F_E143_AFD4),
    model(1, "Bicycles & scooters", "FAN-E", "eboost", 0x8EA8_FC10_3C51_3F9A),
    model(1, "Bicycles & scooters", "Lombike", "lombike", 0x51FE_2129_8AB0_8763),
    model(1, "Bicycles & scooters", "Nimbe", "nimbe", 0xA4E8_29B7_E368_EF47),
    model(1, "Bicycles & scooters", "Scorcher", "scorcher", 0xB8A9_409B_D69C_586C),
    model(1, "Bicycles & scooters", "Aerobike (Tribike)", "tribike", 0xC688_6898_E7AA_E4AF),
    model(1, "Bicycles & scooters", "Wheelchair", "wheelchair", 0x7F65_8022_2551_992E),

    model(1, "Vans", "Boxville", "boxville", 0xEFBD_E46D_13A6_E565),
    model(1, "Vans", "Burrito (1998)", "burrito", 0x6D2E_53BD_C086_7BE1),
    model(1, "Vans", "Journey (1978)", "journey", 0x21D5_0613_07A2_8EDC),
    model(1, "Vans", "Moocher (1983)", "moocher", 0x071F_190F_26C0_24CC),
    model(1, "Vans", "Rumpo", "rumpo", 0xF1F7_FF01_F23F_E089),
    model(1, "Vans", "Shifter", "shifter", 0x72B5_1224_1F9B_B986),
    model(1, "Vans", "Sojourn", "minivan", 0xAFB9_906D_03F7_6A66),
    model(1, "Vans", "Speedo", "speedo", 0xFBE6_4412_FD71_2CE6),
    model(1, "Vans", "Spritz", "spritz", 0xCECE_28CC_3ED6_1D3E),
    model(1, "Vans", "Taco Van", "taco", 0x17CB_D268_6317_A450),
    model(1, "Vans", "Trotter (1995)", "trotter", 0x2559_BA9E_0E35_B891),
    model(1, "Vans", "Vivanite", "vivanite", 0xBCAF_15C8_4573_7BDD),
    model(1, "Vans", "Voyager", "voyager", 0x2D3A_D15F_D56B_CBC0),
    model(1, "Vans", "Youga (1974)", "youga2", 0x9694_FFEC_7633_9500),
    model(1, "Vans", "Youga XL (1979)", "yougaxl", 0x96E1_80FB_D726_5F71),

    model(1, "Trucks & utility", "Airtug", "airtug", 0xF5CC_DB99_2CA0_BFD0),
    model(1, "Trucks & utility", "Benson (1997)", "benson", 0xB1AA_BBE3_79E6_C06B),
    model(1, "Trucks & utility", "Biff", "biff", 0xDDEF_8843_112B_2F92),
    model(1, "Trucks & utility", "Caddy", "caddy", 0x7859_CDC2_6928_CE2D),
    model(1, "Trucks & utility", "Caddy (1982)", "caddy2", 0xB961_DE72_C18E_DF77),
    model(1, "Trucks & utility", "D7700", "tiptruck", 0x8164_1535_832F_BD74),
    model(1, "Trucks & utility", "Golfer (1932)", "golfcarthotrod", 0xB59F_FDA0_14CF_5C1A),
    model(1, "Trucks & utility", "Guardian TX2", "guardiantx2", 0xA3BA_78A1_19B7_3731),
    model(1, "Trucks & utility", "Hauler", "hauler", 0xA2D9_8D0B_FF75_BABB),
    model(1, "Trucks & utility", "Iota", "iota", 0x585D_8E38_D55E_D8B4),
    model(1, "Trucks & utility", "Lifta", "forklift", 0x1E24_E10B_AA8F_013A),
    model(1, "Trucks & utility", "MB2-10", "mb210", 0x449A_8943_A9DA_8B26),
    model(1, "Trucks & utility", "Mule", "mule", 0x2E5F_37F8_732E_594F),
    model(1, "Trucks & utility", "Packer", "packer", 0xD9DF_B2A3_3DCC_6CD0),
    model(1, "Trucks & utility", "Phantom Custom (1981)", "phantom3", 0xEFA1_6C1F_C306_C197),
    model(1, "Trucks & utility", "Ripley", "ripley", 0x61E7_A0A5_901B_7F5C),
    model(1, "Trucks & utility", "Rubble", "rubble", 0xA8E5_B3B7_5595_F855),
    model(1, "Trucks & utility", "Yankee (1980)", "towtruck", 0x3F0D_910B_190D_B6FC),

    model(1, "Emergency & security", "Ambulance", "ambulance", 0x3B06_70BE_A710_2573),
    model(1, "Emergency & security", "Ambulance 2", "ambulance2", 0x4987_C27A_FC04_1E6D),
    model(1, "Emergency & security", "Police Riot", "riot", 0x0BB9_FDEF_C4BD_E3DB),
    model(1, "Emergency & security", "Pumper", "firetruk2", 0x9F17_4535_F077_6A5B),
    model(1, "Emergency & security", "Stockade (1999)", "stockade", 0xBD61_21AD_5672_9DC4),

    model(1, "Military", "APC", "apc", 0x3E44_C05A_19E2_EBBD),
    model(1, "Military", "Brigade", "brigade", 0x813B_4B53_0E46_3889),
    model(1, "Military", "Patriot (1992)", "patriot3", 0x4F97_3E5E_2320_1EB3),
    model(1, "Military", "Rhino Tank", "rhino", 0x833F_7939_ECB6_A4E3),
    model(1, "Military", "Ridgway", "ridgway", 0x4F0A_932D_E35A_0E73),

    model(1, "Helicopters", "Buzzard", "buzzard", 0x964E_35F7_7D2E_6F77),
    model(1, "Helicopters", "Cargobob", "cargobob", 0x2716_9B29_EB40_B641),
    model(1, "Helicopters", "Crake", "crake", 0x785D_0AEF_E4DF_ABBB),
    model(1, "Helicopters", "DZY 200", "dzy200", 0xA63B_AA8E_11CB_BCFF),
    model(1, "Helicopters", "DZY 80", "dzy80", 0x8262_6DC5_93D0_A997),
    model(1, "Helicopters", "Maverick", "maverick", 0x7261_F9EA_A39B_720E),
    model(1, "Helicopters", "Police Maverick", "polmav", 0x58FC_7079_F9A3_0ABA),
    model(1, "Helicopters", "Sea Sparrow", "seasparrow", 0xA71A_14DE_62AB_C578),
    model(1, "Helicopters", "SuperVolito", "supervolito", 0x1B71_D290_1009_EB57),
    model(1, "Helicopters", "Swift", "swift", 0x82DB_2B6C_2C21_A79A),
    model(1, "Helicopters", "Valkyrie", "valkyrie", 0x8BE7_2B31_90F3_264E),
    model(1, "Helicopters", "Volatus", "volatus", 0xD1AC_77F0_E14D_BC67),

    model(1, "Planes", "015A", "jet2", 0xC4B9_3568_5524_5200),
    model(1, "Planes", "020", "jet", 0x719E_595B_D68E_4625),
    model(1, "Planes", "216C Streamer", "216cstreamer", 0xA10B_B1F7_EDA7_D841),
    model(1, "Planes", "300-H", "duster2", 0x0170_7A89_3E97_0344),
    model(1, "Planes", "Dodo", "dodo", 0xAFBE_2516_20DA_F34D),
    model(1, "Planes", "Duster", "duster", 0xA445_99A2_25B9_44EE),
    model(1, "Planes", "Mallard", "mallard", 0xF9C6_1F0E_9075_2BED),
    model(1, "Planes", "Mammatus", "mammatus", 0x67A1_CBFE_0ADD_FD54),
    model(1, "Planes", "Nimbus", "nimbus", 0xE083_1068_7813_3705),
    model(1, "Planes", "P-996 LAZER", "lazer", 0x6C00_88BE_0B14_40A1),
    model(1, "Planes", "Shamal", "shamal", 0xA12D_0ADF_B58E_0BC1),

    model(1, "Boats & jet skis", "500", "blade500", 0x0AF5_430C_4343_839E),
    model(1, "Boats & jet skis", "700 GT", "speeder700gt", 0xEED9_24E1_31E0_F119),
    model(1, "Boats & jet skis", "Airgator", "airgator", 0x1088_0FEC_5B24_5C35),
    model(1, "Boats & jet skis", "Azure", "azure", 0x56A1_339A_B42C_C155),
    model(1, "Boats & jet skis", "Bombora", "bombora", 0xC82C_4ABA_AC78_97A2),
    model(1, "Boats & jet skis", "Clarion", "clarion", 0xE8C6_6FF6_F335_D9C2),
    model(1, "Boats & jet skis", "Como", "dinghy", 0xCA0D_7CD2_9165_7C2A),
    model(1, "Boats & jet skis", "Garda", "coastguard", 0x12AD_0BEC_CB5D_E87C),
    model(1, "Boats & jet skis", "L20S", "skivvy", 0xAF87_F685_2466_0D3C),
    model(1, "Boats & jet skis", "Lure Predator", "lurepredator", 0x4788_466D_317A_C90C),
    model(1, "Boats & jet skis", "Nepa", "nepa", 0x32C2_9D59_D28A_CF7A),
    model(1, "Boats & jet skis", "Rhode", "rhode", 0x9B5F_FA9D_722E_F2D7),
    model(1, "Boats & jet skis", "Seashark", "seashark", 0x22E9_AE3C_D4DC_5EFF),
    model(1, "Boats & jet skis", "Sedna", "sedna", 0x5C11_A6E0_1395_A464),
    model(1, "Boats & jet skis", "Squalo", "squalo", 0x1894_B0C6_83E7_E218),
    model(1, "Boats & jet skis", "Tao", "tao", 0xFA7E_8F53_2979_07DC),

    model(1, "Yachts & fishing", "Calder", "calder", 0x7929_BE79_8B1D_0469),
    model(1, "Yachts & fishing", "Cretacean", "cretacean", 0xEB82_3EA1_DAEE_0460),
    model(1, "Yachts & fishing", "Dibnah", "dibnah", 0x253F_4593_66E7_DC59),
    model(1, "Yachts & fishing", "Flatdeck", "flatdeck", 0xC5BD_5234_49A9_3C6F),
    model(1, "Yachts & fishing", "Fortune", "fortune", 0x14B8_68D4_1CBF_2B96),
    model(1, "Yachts & fishing", "Hemming (1985)", "hemming", 0x743D_62FA_BE07_D567),
    model(1, "Yachts & fishing", "Marquis", "marquis", 0xBACE_FD45_7E06_5833),
    model(1, "Yachts & fishing", "Pontoon", "pontoon", 0x7864_97C0_8FD0_81F8),
    model(1, "Yachts & fishing", "Sea Enchantress", "seaenchantress", 0x1D60_7A69_053F_1E1D),
    model(1, "Yachts & fishing", "Seacab", "seacab", 0x0040_8EAD_CA42_BEF4),
    model(1, "Yachts & fishing", "Shasa", "shasa", 0x5942_8F74_A4FF_74E6),
    model(1, "Yachts & fishing", "Torlan", "torlan", 0x132A_A45A_E110_FEDB),
    model(1, "Yachts & fishing", "Yakuruna", "yakuruna", 0x13BE_53D0_08CE_965F),

    model(1, "Kayaks & floats", "Inflatable Flamingo", "inflatableflamingo", 0x3B2B_1267_72B9_9471),
    model(1, "Kayaks & floats", "Inflatable Tow Ring", "inflatabletowring", 0xB65A_13C5_89DA_A389),
    model(1, "Kayaks & floats", "Kayak", "kayak", 0x5904_17B3_0B28_3C70),

    model(1, "Buses", "Airport Bus", "airbus", 0xEEBA_E6AD_3830_E800),
    model(1, "Buses", "Bus", "bus2", 0x684A_6B97_B6B0_AC27),
    model(1, "Buses", "Bus (Damaged)", "bus2_dmg", 0x0418_3F18_C5BB_63B7),
    model(1, "Buses", "Bus (Wrecked)", "bus2_frag", 0x8B94_5862_63CA_99C1),
    model(1, "Buses", "Dashound", "coach", 0x49BC_B0CD_2D5C_EE43),
    model(1, "Buses", "Rental Bus", "rentalbus", 0x8FDC_F2BD_589C_7CA0),
    model(1, "Buses", "Shuttle", "shuttle", 0xC387_02A7_8B32_861B),

    model(1, "Industry & farming", "Bulldozer", "bulldozer", 0xDB43_99E4_3A1C_19DE),
    model(1, "Industry & farming", "CR5013", "crane", 0xF930_24C9_90FA_5BEE),
    model(1, "Industry & farming", "Digger", "digger", 0xC5D7_B9CD_1CA9_D5DE),
    model(1, "Industry & farming", "Dump", "dump", 0x14A5_04B2_366C_4081),
    model(1, "Industry & farming", "Fieldmaster (1999)", "tractor2", 0x3849_76E3_228F_B145),
    model(1, "Industry & farming", "Furrow TC2350", "furrowtc2350", 0xEF09_B242_B682_B9A9),
    model(1, "Industry & farming", "Muck Spreader", "muckspreader", 0xF348_2F1C_2BBA_4F6F),
    model(1, "Industry & farming", "Sprayer", "sprayer", 0x87B4_C6DC_5B0F_23AE),
    model(1, "Industry & farming", "Spreader", "spreader", 0x9308_1C85_322F_5E40),
    model(1, "Industry & farming", "TH42 Telehandler", "telehandler", 0xE335_F173_8A07_3FEB),

    model(1, "Utility trailers", "Advert Trailer", "traileradvert", 0x8121_59B6_3354_BDF5),
    model(1, "Utility trailers", "Boat Trailer 1", "trailerboats1", 0xC604_6E50_D9AA_B079),
    model(1, "Utility trailers", "Boat Trailer 2", "trailerboats2", 0xB237_161F_01B3_A9AD),
    model(1, "Utility trailers", "Boat Trailer 3", "trailerboats3", 0x3D4C_96A3_B2BD_14FE),
    model(1, "Utility trailers", "Boat Trailer 4", "trailerboats4", 0x5E5E_5958_D4AD_69D2),
    model(1, "Utility trailers", "Boat Trailer 5", "trailerboats5", 0xE9C2_0F73_6C4E_CA84),
    model(1, "Utility trailers", "Car Trailer", "trailercar", 0x1AE7_FB94_02B1_9C09),
    model(1, "Utility trailers", "Food Trailer", "trailerfood", 0xC7D1_1853_C8F8_DDBD),
    model(1, "Utility trailers", "Generator Trailer", "trailergenerator", 0x4828_42F9_30E9_CB85),
    model(1, "Utility trailers", "Motorbike Trailer", "trailermotorbike", 0xDDAE_B6DE_B3F0_CBDA),
    model(1, "Utility trailers", "Quad Trailer", "quadtrailer", 0x2E60_77A8_514A_5F6C),
    model(1, "Utility trailers", "Small Trailer", "trailersmall", 0x7D26_ACDB_D3BC_B481),
    model(1, "Utility trailers", "Smoker Trailer", "trailersmoker", 0xFD51_227D_82AD_B62F),
    model(1, "Utility trailers", "Wyman Trailer", "trailerwyman", 0x7B4E_1D9F_1CB8_5552),

    model(1, "Cargo trailers", "Baggage Trailer 1", "trailerbaggage1", 0x9541_9D13_0DB9_CFC8),
    model(1, "Cargo trailers", "Baggage Trailer 2", "trailerbaggage2", 0x5206_C866_C9A1_2887),
    model(1, "Cargo trailers", "Bale Trailer", "baletrailer", 0x36A5_5933_34CF_0B3A),
    model(1, "Cargo trailers", "Box Trailer", "trailerbox", 0x8AB3_B730_A31F_A764),
    model(1, "Cargo trailers", "Freight Trailer", "freighttrailer", 0x1D8B_67FC_5923_E749),
    model(1, "Cargo trailers", "Fuel Trailer", "trailerfuel", 0x4B07_DB89_65F3_9AB4),
    model(1, "Cargo trailers", "Gooseneck Trailer", "trailergooseneck", 0x524E_E43F_2896_3650),
    model(1, "Cargo trailers", "Grain Trailer", "graintrailer", 0xE629_C671_9A92_536F),
    model(1, "Cargo trailers", "Jet Fuel Trailer", "trailerjetfuel", 0xDB8C_B92A_4CBA_3353),
    model(1, "Cargo trailers", "Livestock Trailer", "trailerlivestock", 0x590D_9A86_2B15_0F3B),
    model(1, "Cargo trailers", "Semi Trailer", "trailers", 0xFE29_572E_616C_25AD),
    model(1, "Cargo trailers", "Tipper Trailer", "trailertip", 0x8FFF_5E42_7EB5_B1CE),
    model(1, "Cargo trailers", "ULD Trailer 1", "traileruld1", 0x8970_C692_A0DA_E75C),
    model(1, "Cargo trailers", "ULD Trailer 2", "traileruld2", 0x15A0_62E3_FD99_3486),

    model(1, "Trains", "Airmule", "airmule", 0x36D5_B35F_2DB4_DECF),
    model(1, "Trains", "AML 205", "train", 0xB93E_52D4_DD90_36FF),
    model(1, "Trains", "AML C2", "traincar2", 0x2B33_B068_0B74_5963),
    model(1, "Trains", "Freight Car", "freightcar", 0x9D6C_E814_87AA_FE39),
    model(1, "Trains", "Freight Container", "freightgrain", 0x6478_4D26_585B_4C19),
    model(1, "Trains", "Freight Train", "freight", 0x9C1E_F98E_53D9_15CF),
    model(1, "Trains", "Metro Train", "metrotrain2", 0x0D9C_A116_D9C1_B64A),
    model(1, "Trains", "Metromule", "metromule", 0xFC6D_3606_FCE5_C4B4),
    model(1, "Trains", "TR5000", "tankercar", 0xDDED_95FD_84DE_C483),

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

    model(2, "Women's looks", "Daywear (F)", "a_f_x_aa_localdaywear_casual_mixed_mid_00", 0x3D4B_2FC9_1417_85F8),
    model(2, "Women's looks", "Hip-hop casual (F)", "a_f_x_aa_hiphop_casual_mixed_mid_00", 0xF019_A3A9_EAB9_C7A6),
    model(2, "Women's looks", "Classic biker (F)", "a_f_x_aa_motorcycleclassic_casual_mixed_mid_00", 0x18D8_649A_7495_B197),
    model(2, "Women's looks", "Trail hiker (F)", "a_f_x_aa_hiker_casual_mixed_mid_00", 0xDD02_DB0F_61E4_BB6F),
    model(2, "Women's looks", "Night out (F)", "a_f_x_aa_tourist_nightlife_mixed_mid_00", 0xD4CB_29AF_7A2C_9401),
    model(2, "Women's looks", "Hip-hop club (F)", "a_f_x_aa_hiphop_nightlife_mixed_mid_00", 0xD7BE_F0BF_9AED_C957),
    model(2, "Women's looks", "Lounge night (F)", "a_f_x_aa_localrefined_nightlife_mixed_high_00", 0x2F49_4440_329F_BCE4),
    model(2, "Women's looks", "Business formal (F)", "a_f_m_aa_corporate_formal_mixed_high_00", 0x05FE_32FB_3876_D61D),
    model(2, "Women's looks", "Tennis (F)", "a_f_x_aa_activeweartennis_sport_mixed_mid_00", 0x63A2_CEF9_521D_27BA),
    model(2, "Women's looks", "Yoga (F)", "a_f_x_aa_yoga_sport_mixed_mid_00", 0x2018_23EA_D37C_AABA),
    model(2, "Women's looks", "Motocross racer (F)", "a_f_x_aa_motocrossrace_sport_mixed_mid_00", 0x4E57_18C6_C3FD_5F0A),
    model(2, "Women's looks", "Mountain biker (F)", "a_f_x_aa_mountainbiker_sport_mixed_mid_00", 0x7A3E_D3A0_7493_3635),

    model(2, "Men's looks", "Daywear (M)", "a_m_x_aa_localdaywear_casual_mixed_mid_00", 0x3B62_9271_B16A_085E),
    model(2, "Men's looks", "Hip-hop casual (M)", "a_m_x_aa_hiphop_casual_mixed_mid_00", 0xCB49_7456_9032_93DE),
    model(2, "Men's looks", "Classic biker (M)", "a_m_x_aa_motorcycleclassic_casual_mixed_mid_00", 0x3276_F5C8_FE1C_1571),
    model(2, "Men's looks", "Trail hiker (M)", "a_m_x_aa_hiker_casual_mixed_mid_00", 0xB50E_CC15_B661_FDE5),
    model(2, "Men's looks", "Night out (M)", "a_m_x_aa_tourist_nightlife_mixed_mid_00", 0x91D8_F38C_8213_4E06),
    model(2, "Men's looks", "Hip-hop club (M)", "a_m_x_aa_hiphop_nightlife_mixed_mid_00", 0x5811_C765_9F82_FBAB),
    model(2, "Men's looks", "Alt nightlife (M)", "a_m_x_aa_altfashion_nightlife_mixed_high_00", 0xA734_059C_D725_03F9),
    model(2, "Men's looks", "Business formal (M)", "a_m_m_aa_corporate_formal_mixed_high_00", 0x37E4_6824_DE00_01A9),
    model(2, "Men's looks", "Tennis (M)", "a_m_x_aa_activeweartennis_sport_mixed_mid_00", 0x6DE7_657E_99FE_7B11),
    model(2, "Men's looks", "Yoga (M)", "a_m_x_aa_yoga_sport_mixed_mid_00", 0x91E1_6AFB_10DB_2C21),
    model(2, "Men's looks", "Motocross racer (M)", "a_m_x_aa_motocrossrace_sport_mixed_mid_00", 0x7C0F_1FA2_4BC1_B66A),
    model(2, "Men's looks", "Mountain biker (M)", "a_m_x_aa_mountainbiker_sport_mixed_mid_00", 0xF8DF_3FCD_B50F_EDCF),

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

    // Wildlife is a separate browsing category. The SDK creates these as peds.
    model(4, "Swamp predators", "American alligator", "crr_alligator_american_m_00", 0xD824_844D_21A1_8524),
    model(4, "Swamp predators", "American crocodile", "crr_crocodile_american_m_00", 0x4F1E_A219_DAA1_FD01),
    model(4, "Swamp predators", "Nile monitor", "crr_monitor_nile_m_00", 0x09DF_2A8F_EA54_9FC7),
    model(4, "Swamp predators", "Spectacled caiman", "crr_caiman_spectacled_m_00", 0x60B6_B703_517A_E350),

    model(4, "Wild cats", "Bengal tiger", "crm_tiger_bengal_m_00", 0xE7F7_F58D_C546_86D9),
    model(4, "Wild cats", "Black panther", "crm_panther_black_m_00", 0xC6E7_E492_66B1_EE9F),
    model(4, "Wild cats", "Florida bobcat", "crm_bobcat_florida_m_00", 0xFC68_E808_B510_F820),
    model(4, "Wild cats", "Florida panther", "crm_panther_florida_m_00", 0x2641_7F50_D074_6FE7),

    model(4, "Wild mammals", "American black bear", "crm_bear_blackamerican_m_00", 0x77DC_3510_037D_CE9B),
    model(4, "Wild mammals", "Coyote", "crm_coyote_m_00", 0xDF44_DF51_98CA_F527),
    model(4, "Wild mammals", "Polar bear", "crm_bear_polar_f_00", 0x2FFE_1F58_C74E_6F91),
    model(4, "Wild mammals", "Wild boar", "crm_boar_wild_m_00", 0x63CD_79FA_8E9A_2350),

    model(4, "Snakes", "Burmese python", "crr_snake_pythonburmese_m_00", 0xF5D2_68E5_D381_D898),
    model(4, "Snakes", "Eastern coral snake", "crr_snake_coraleastern_m_00", 0x2B85_548F_F876_EBAC),
    model(4, "Snakes", "Eastern diamondback", "crr_snake_rattlediamondbackeastern_m_00", 0xDA41_6CD9_6220_4047),
    model(4, "Snakes", "Florida cottonmouth", "crr_snake_cottonmouthflorida_m_00", 0x00B0_08B1_5630_F9F8),

    model(4, "Checkout crew", "American shorthair", "crm_cat_shorthairamerican_m_00", 0xE691_75F2_00B5_51C1),
    model(4, "Checkout crew", "Chihuahua", "crm_dog_chihuahua_m_00", 0x4CEF_56F7_4A60_D46A),
    model(4, "Checkout crew", "French bulldog", "crm_dog_bulldogfrench_m_00", 0xC968_E544_7A26_CB76),
    model(4, "Checkout crew", "Maltese", "crm_dog_maltese_m_00", 0xEB46_F305_5CFC_D3B6),

    model(4, "Night shift", "Eastern cottontail", "crm_rabbit_cottontaileastern_m_00", 0x1140_7CE8_4A6C_4684),
    model(4, "Night shift", "Nine-banded armadillo", "crm_armadillo_ninebanded_m_00", 0xB2C7_7AE9_4D15_791C),
    model(4, "Night shift", "Northern raccoon", "crm_raccoon_northern_m_00", 0xFB70_E5F4_1A8E_B361),
    model(4, "Night shift", "Virginia opossum", "crm_opossum_virginia_m_00", 0x8C68_5EA7_5A1C_78D2),

    model(4, "Bird parade", "Leghorn chicken", "crb_chicken_leghorn_f_00", 0xD4B6_BD55_42F3_59A2),
    model(4, "Bird parade", "Pekin duck", "crb_duck_pekinamerican_m_00", 0xF85D_A27F_7CF0_47AE),
    model(4, "Bird parade", "Canada goose", "crb_goose_canada_m_00", 0x19C2_9F14_560B_5178),
    model(4, "Bird parade", "American flamingo", "crb_flamingo_american_m_00", 0xF54F_E917_BD4C_3602),

    model(4, "Sunny side", "Green iguana", "crr_iguana_green_m_00", 0xF5AF_AB9D_3DC3_D199),
    model(4, "Sunny side", "White-headed capuchin", "crm_monkey_capuchinwhiteheaded_m_00", 0xC24C_B529_9FDF_7046),
    model(4, "Sunny side", "Alpine goat", "crm_goat_alpine_f_00", 0xCAFD_9090_0985_BFF8),
    model(4, "Sunny side", "White-tailed deer", "crm_deer_whitetailed_m_00", 0x7527_005B_005C_813E),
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
        let mut counts = [0; 4];
        for m in MODELS {
            assert!((1..=4).contains(&m.kind));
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
        assert_eq!(counts, [327, 36, 12, 32]);
        assert_eq!(groups.iter().filter(|(kind, _)| *kind == 1).count(), 24);
    }

    #[test]
    fn civilian_looks_stay_in_their_own_groups() {
        for (group, prefix) in [("Women's looks", "a_f_"), ("Men's looks", "a_m_")] {
            let looks: Vec<_> = MODELS.iter().filter(|m| m.group == group).collect();
            assert_eq!(looks.len(), 12);
            assert!(looks.iter().all(|m| m.kind == 2 && m.code.starts_with(prefix)));
            for style in ["_casual_", "_nightlife_", "_formal_", "_sport_"] {
                assert!(looks.iter().any(|m| m.code.contains(style)), "{group}: {style}");
            }
        }
    }

    #[test]
    fn motorcycles_and_wildlife_have_distinct_shelves() {
        let bikes = MODELS.iter().filter(|m| m.group == "Motorcycles");
        assert_eq!(bikes.clone().count(), 17);
        assert!(bikes.clone().all(|m| m.kind == 1));
        for code in ["carbonrs", "enduro", "lectro", "sanchez"] {
            assert!(bikes.clone().any(|m| m.code == code), "{code}");
        }
        for m in MODELS {
            let animal = ["crr_", "crm_", "crb_"]
                .iter()
                .any(|&prefix| m.code.starts_with(prefix));
            assert_eq!(animal, m.kind == 4, "{}", m.code);
        }
        for group in [
            "Swamp predators", "Wild cats", "Wild mammals", "Snakes",
            "Checkout crew", "Night shift", "Bird parade", "Sunny side",
        ] {
            let count = MODELS
                .iter()
                .filter(|m| m.kind == 4 && m.group == group)
                .count();
            assert_eq!(count, 4, "{group}");
        }
    }

    #[test]
    fn every_wildlife_pick_uses_the_plugins_streaming_path() {
        let source = include_str!("../../../../../../plugins/vice-visor/wildlife.hpp");
        let (_, table) = source.split_once("animal_keys[] = {").unwrap();
        let (table, _) = table.split_once("};").unwrap();
        // Storm groups are sequential slices of this list. Compare order too.
        let native: Vec<_> = table
            .lines()
            .filter_map(|line| line.trim().strip_prefix("0x"))
            .map(|key| u64::from_str_radix(key.split_once("ull").unwrap().0, 16).unwrap())
            .collect();
        let menu: Vec<_> = MODELS.iter().filter(|m| m.kind == 4).map(|m| m.key).collect();
        assert_eq!(menu.len(), 32);
        assert_eq!(menu, native);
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
