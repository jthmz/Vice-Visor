#pragma once

#include <cstdint>

// Included after local_player() in the story plugin. These 32-bit game
// inventory keys come from ViceHook v0.9.0 menu/weaponlist.h (MIT).
// The wire format admits only a preset index. Never accept a raw item ID.
constexpr uint32_t player_sets[][3] = {
    {0x63701876, 0x9B877501, 0x218CBD7D}, // Neon Strip | Duke 1922, Vom Feuer VF5, Girardi Verro
    {0x5875B5DC, 0x78F78BAD, 0x77080F3E}, // Bayfront | Klose K17, AdB PD-90, Wortham W-14
    {0x796A1F2A, 0x6EE185AC, 0x13A8DC79}, // Dust County | Hawk & Little Morgan, Mason & Keen Longshot, Fortune & Son Laird 350
    {0xC35C9BF1, 0x48281305, 0x7B806ACE}, // Beach Day | Volleyball, Wheee Disc, Tennis Racket
    {0x82ACE2D4, 0xC24E18BF, 0x25EAE03C}, // Explosives | Flash Grenade, Frag Grenade, Sticky Bomb
    {0x362C337E, 0xEDDA1BF8, 0x298D4E30}, // Ocean Drive | Girardi ES9, Vom Feuer VF5C, Duke 556
    {0x58A6DAA2, 0x42A2194A, 0x1CDD313E}, // After Hours | Klose K17 MCD, Schlamm DW-9, Hillinger Heathen
    {0xA96D4140, 0x2E40179C, 0x01B42DD9}, // Little Havana | Scorpio Akulus, Girardi AZ1200, Kozlov Hind
    {0x40C2BFB8, 0x241C85A2, 0x5694B416}, // High Tide | Wortham WCR1, Wortham W-10, Wortham W-22
    {0x9FCAD864, 0x5EA6E528, 0x5DD5E66D}, // Night Market | Schlamm DRX, BZI Vatra, Kozlov KZ-59
    {0xCECD88AB, 0xF591E1D5, 0x9A605B86}, // Starfall | Arras Flasher, Coil Shocker, Hillinger Boomer
    {0xA0F6D6A7, 0x3A7F4DE1, 0xD20C3144}, // Sunset Run | Scorpio Nipper, Shrewsbury Drifter, AdB FRA
};

// ViceHook v0.9.0 (MIT, third-party/vicehook/LICENSE). All 117 inventory
// keys in upstream order, including items the game may report as ammo-free.
// https://github.com/0x000NULL/vicehook/blob/v0.9.0/menu/weaponlist.h
// Source SHA-256 F90AECAE2E07A8E92E81AB04F6696726447580C6741EE25A59AC544BFC3ACCE3
constexpr uint32_t refill_catalog[] = {
    0x63701876, 0x29EB8AE0, 0x362C337E, 0x58A6DAA2, 0x5875B5DC, 0x7F0243FE, 0x9FCAD864,
    0xA0F6D6A7, 0x63900E61, 0xB0942FB7, 0x796A1F2A, 0xA96D4140, 0x40C2BFB8, 0x78F78BAD,
    0x5EA6E528, 0x3B209582, 0x42A2194A, 0x9B877501, 0xEDDA1BF8, 0x241C85A2, 0x817F229B,
    0x73C0E6BD, 0xF238661C, 0x2E40179C, 0xA4C51AAE, 0x218CBD7D, 0x8A47693C, 0x62315124,
    0x6EE185AC, 0xDD26FA33, 0xE33BF980, 0x3A7F4DE1, 0xF6A49C8C, 0xD20C3144, 0xA13BCF8E,
    0x298D4E30, 0x1CDD313E, 0x01B42DD9, 0x5DD5E66D, 0xB371B958, 0xE685E32F, 0xACBF3E81,
    0xCF339C0D, 0x77080F3E, 0x5694B416, 0xF6F083A9, 0x2F824957, 0x13A8DC79, 0x3DB03763,
    0xC4E9D4ED, 0xD1882243, 0xF2FB85F4, 0x9C7767FE, 0x7115D13A, 0x1FEF3CBD, 0x5DDF8E20,
    0x9A605B86, 0x82ACE2D4, 0xC24E18BF, 0x517AB3F0, 0x25EAE03C, 0xCECD88AB, 0xF591E1D5,
    0xA856495A, 0x29E48687, 0x304358ED, 0xE9578D10, 0x8D6185FC, 0x98E79C22, 0x3BB4EDF6,
    0xF59F9D17, 0x573FE73A, 0xD5B28DE0, 0x92B24A47, 0x4969611C, 0xD39BACD9, 0xEC26DA4A,
    0xBB98E9A9, 0x1F1A340C, 0x6B992EEE, 0xED6E6008, 0x72E7B75C, 0x2EDAFB4B, 0xDC972F17,
    0x2ADA4BA0, 0x25DCBACC, 0xFB1F3128, 0x57DF654F, 0xCD41EFD4, 0x027DF103, 0x44B3E022,
    0xA17B7528, 0x3DEF9F33, 0xC64CC482, 0x8A545EC9, 0x6531E559, 0x9B1C613C, 0xA120AF7B,
    0xA6023444, 0xEBA4BBDE, 0xA2FB1CAE, 0xD17E2826, 0x665A20B5, 0xCCCA787D, 0x300AEA9F,
    0x0208AC5F, 0x2B14D923, 0x1D1EABBB, 0x6D3C24F6, 0x7B806ACE, 0xC35C9BF1, 0x48281305,
    0xB77A8708, 0xB46F4EFE, 0x74FBF8D2, 0x9BFBEA47, 0x535741A4,
};

bool inventory_ready(Ped p) {
    return p.valid() && local_player() == p && !(PED::IS_PED_DEAD_OR_DYING(p, FALSE) & 0xff);
}

bool owns_item(Ped p, uint32_t key) {
    return (WEAPON::HAS_PED_GOT_WEAPON(p, key, 0, FALSE) & 0xff) != 0;
}

// Only the current ammo type of each owned catalog item is addressed.
// A reserve can be shared by multiple items. Resolve its capacity before
// writing anything, then request one change per type and check the count.
int refill_all(Ped p) {
    if (!nativeExists(0xCD94608B80152C74ull) || !nativeExists(0x85DF36CC23E9EDD3ull) ||
        !nativeExists(0xAA86B93EC62DDFCEull) || !nativeExists(0xEE189281A02E1E0Full)) return 22;
    struct Reserve { uint32_t type; int capacity; };
    Reserve pools[sizeof(refill_catalog) / sizeof(refill_catalog[0])]{};
    unsigned count = 0;
    for (const auto key : refill_catalog) {
        if (!owns_item(p, key)) continue;
        const auto type = WEAPON::GET_PED_AMMO_TYPE_FROM_WEAPON(p, key);
        if (!type || type == UINT32_MAX) continue;
        unsigned i = 0;
        while (i < count && pools[i].type != type) ++i;
        if (i == count) pools[count++].type = type;
        // ViceHook represents the int* output as one untyped VM cell.
        // https://gta6.gg/natives/0x85DF36CC23E9EDD3/
        alignas(8) int out[2]{};
        if ((WEAPON::GET_MAX_AMMO(p, reinterpret_cast<uintptr_t>(out), key) & 0xff)
            && out[0] > pools[i].capacity) pools[i].capacity = out[0];
    }
    if (!count) return 18;
    bool incomplete = false, increased = false;
    for (unsigned i = 0; i < count; ++i) {
        if (!inventory_ready(p)) return 7;
        const auto& pool = pools[i];
        const int before = WEAPON::GET_PED_AMMO_BY_TYPE(p, pool.type);
        if (pool.capacity <= 0 || before < 0) {
            incomplete = true;
            continue;
        }
        if (before >= pool.capacity) continue;
        // The SDK's final context hash is unspecified. Send zero and
        // treat an unchanged or partial readback as unconfirmed.
        WEAPON::SET_PED_AMMO_BY_TYPE(p, pool.type, pool.capacity, 0);
        if (!inventory_ready(p)) return 7;
        const int after = WEAPON::GET_PED_AMMO_BY_TYPE(p, pool.type);
        increased |= after > before;
        incomplete |= after < pool.capacity;
    }
    if (incomplete) return increased ? 20 : 21;
    return increased ? 1 : 19;
}

int player_inventory(uint32_t op, uint64_t value, Ped p) {
    constexpr auto count = sizeof(player_sets) / sizeof(player_sets[0]);
    if (!(((op == 37 || op == 39) && value == 0) || (op == 38 && value < count))) return 5;
    if (!inventory_ready(p)) return 7;
    if (op == 37) {
        if (!nativeExists(0x543FAA0BF5D54848ull)) return 22;
        // The game decides whether the current selection accepts a refill.
        // This one-shot call does not enable the infinite-ammo override.
        return (WEAPON::_REFILL_AMMO_IN_CURRENT_PED_WEAPON(p) & 0xff) ? 1 : 18;
    }

    if (!nativeExists(0x770BD74372134FD0ull)) return 22;
    if (op == 39) return refill_all(p);
    const auto& items = player_sets[value];
    bool missing = false;
    const auto start = GetTickCount64();
    for (const auto key : items) {
        if (owns_item(p, key)) continue;
        missing = true;
        // Leave a margin before the menu's 20 s reply timeout. The helper
        // can yield for several frames, including on a refused request.
        if (GetTickCount64() - start >= 15000) break;
        giveWeapon(p, key);
        if (!inventory_ready(p)) return 7;
    }
    if (!missing) return 19;
    // Check the whole set together. A later item can displace an earlier
    // one, and a successful SDK call alone does not prove what stayed.
    // Allow the game's inventory UI a short settling window. Re-read only.
    // Do not issue another grant or combine observations from different frames.
    for (unsigned attempt = 0;; ++attempt) {
        unsigned present = 0;
        for (const auto key : items) present += owns_item(p, key);
        if (present == 3) return 1;
        if (attempt == 5 || GetTickCount64() - start >= 15000)
            return present ? static_cast<int>(30 + present) : 21;
        scriptWait(50);
        if (!inventory_ready(p)) return 7;
    }
}
