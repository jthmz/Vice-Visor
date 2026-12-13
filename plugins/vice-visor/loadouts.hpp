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
};

int player_inventory(uint32_t op, uint64_t value, Ped p) {
    constexpr auto count = sizeof(player_sets) / sizeof(player_sets[0]);
    if (!((op == 37 && value == 0) || (op == 38 && value < count))) return 5;
    const auto ready = [p] {
        return p.valid() && local_player() == p && !(PED::IS_PED_DEAD_OR_DYING(p, FALSE) & 0xff);
    };
    if (!ready()) return 7;
    if (op == 37) {
        if (!nativeExists(0x543FAA0BF5D54848ull)) return 22;
        // The game decides whether the current selection accepts a refill.
        // This one-shot call does not enable the infinite-ammo override.
        return (WEAPON::_REFILL_AMMO_IN_CURRENT_PED_WEAPON(p) & 0xff) ? 1 : 18;
    }

    if (!nativeExists(0x770BD74372134FD0ull)) return 22;
    const auto owns = [p](uint32_t key) {
        return (WEAPON::HAS_PED_GOT_WEAPON(p, key, 0, FALSE) & 0xff) != 0;
    };
    const auto& items = player_sets[value];
    bool missing = false;
    const auto start = GetTickCount64();
    for (const auto key : items) {
        if (owns(key)) continue;
        missing = true;
        // Leave a margin before the menu's 20 s reply timeout. The helper
        // can yield for several frames, including on a refused request.
        if (GetTickCount64() - start >= 15000) break;
        giveWeapon(p, key);
        if (!ready()) return 7;
    }
    if (!missing) return 19;
    // Check the whole set together. A later item can displace an earlier
    // one, and a successful SDK call alone does not prove what stayed.
    unsigned present = 0;
    for (const auto key : items) present += owns(key);
    return present == 3 ? 1 : (present ? 20 : 21);
}
