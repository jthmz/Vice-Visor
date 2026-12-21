#pragma once

// Script thread, offline story mode. No wanted cap, police suppression,
// per-frame enforcement, inventory changes or retained player handles.
namespace spotlight {
constexpr uint32_t wanted = 65, stats = 66;
constexpr uint64_t read_level = 7;
constexpr int unconfirmed = 107;

inline bool handles(uint32_t op) { return op == wanted || op == stats; }

inline int ready(Ped p) {
    if (!guests::gameplay_supported()) return 2;
    const int status = guests::ready(p);
    if (status != 4) return status;
    // Keep the same gameplay checks while driving. A vehicle transition
    // or any other off-foot state is not a stable observation point.
    if (!nativeExists(0xE5D157829F6B52FEull)) return 2;
    return !(PED::IS_PED_GETTING_INTO_A_VEHICLE(p) & 0xff) &&
           PED::GET_VEHICLE_PED_IS_USING(p, FALSE).valid() ? 1 : 7;
}

inline int percent(double value, double limit) {
    return value >= limit ? 100 : static_cast<int>(value / limit * 100.0 + .5);
}

inline int snapshot(Ped p, int stars) {
    if (!nativeExists(0x158C3F087DC97878ull) || !nativeExists(0x92E8F3C3EA28A89Full) ||
        !nativeExists(0x9B2B5774602469A3ull)) return 2;
    const int hp = ENTITY::GET_ENTITY_HEALTH(p);
    const int max_hp = ENTITY::GET_ENTITY_MAX_HEALTH(p, FALSE);
    if (hp <= 0 || max_hp <= 0) return unconfirmed;
    // Same vest vital as Vitals. A zero maximum means no vest. The
    // snapshot distinguishes that from an equipped, depleted vest.
    constexpr int vest = 1;
    const float max_armor = PED::VI_GET_PED_VITAL_MAX(p, vest);
    if (!std::isfinite(max_armor) || max_armor < 0.f) return unconfirmed;
    int armor = 255;
    if (max_armor > 0.f) {
        if (!nativeExists(0x8A0D044446E8FB87ull)) return 2;
        const float current = PED::VI_GET_PED_VITAL(p, vest);
        if (!std::isfinite(current) || current < 0.f) return unconfirmed;
        armor = percent(current, max_armor);
    }
    if (local_player() != p) return 7;
    return 0x01000000 | (stars << 16) | (armor << 8) | percent(hp, max_hp);
}

inline int apply(const Request& r, Ped p) {
    if (!r.id || !handles(r.op) || r.flags || r.reserved ||
        (r.op == stats ? r.value != 0 : r.value > read_level)) return 5;
    if (const int status = ready(p); status != 1) return status;
    if (!nativeExists(0xF6740262543ACD06ull)) return 2;
    // VISE 0.5.2 vise_game.hpp Player::get/set/clear_wanted_level. All
    // three 1.0.2.1 calls take the complete two-cell Ped, even though
    // ViceHook 0.9.0 names the set operation VI_RAISE_PLAYER_WANTED_LEVEL.
    const int stars = PLAYER::GET_PLAYER_WANTED_LEVEL(p);
    if (local_player() != p) return 7;
    if (stars < 0 || stars > 6) return unconfirmed;
    if (r.op == stats) return snapshot(p, stars);
    if (r.value == read_level || r.value == static_cast<uint64_t>(stars)) return 100 + stars;
    const int target = static_cast<int>(r.value);
    if (target == 0) {
        if (!nativeExists(0x6D738559B1B46693ull)) return 2;
        PLAYER::CLEAR_PLAYER_WANTED_LEVEL(p);
    } else {
        if (!nativeExists(0x88C97E5E37D82C5Full)) return 2;
        PLAYER::VI_RAISE_PLAYER_WANTED_LEVEL(p, target);
    }
    // A story cap or a refusal can leave the actual level different.
    // Never clear to force a reduction or queue a second attempt.
    if (local_player() != p) return unconfirmed;
    const int actual = PLAYER::GET_PLAYER_WANTED_LEVEL(p);
    if (actual != target || local_player() != p) return unconfirmed;
    return 100 + actual;
}
} // namespace spotlight
