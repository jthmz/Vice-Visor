#pragma once

// Watercraft in the offline 1.0.2.1 roster. Match full 64-bit identifiers,
// including floats and kayaks that a conventional boat check can miss.
// scripts/check-vehicle-catalog.py keeps this list aligned with the F10 rows.
namespace marina {
inline constexpr uint64_t models[] = {
    0x0AF5430C4343839Eull, // blade500
    0xEED924E131E0F119ull, // speeder700gt
    0x10880FEC5B245C35ull, // airgator
    0x56A1339AB42CC155ull, // azure
    0xC82C4ABAAC7897A2ull, // bombora
    0xE8C66FF6F335D9C2ull, // clarion
    0xCA0D7CD291657C2Aull, // dinghy
    0x12AD0BECCB5DE87Cull, // coastguard
    0xAF87F68524660D3Cull, // skivvy
    0x4788466D317AC90Cull, // lurepredator
    0x32C29D59D28ACF7Aull, // nepa
    0x9B5FFA9D722EF2D7ull, // rhode
    0x22E9AE3CD4DC5EFFull, // seashark
    0x5C11A6E01395A464ull, // sedna
    0x1894B0C683E7E218ull, // squalo
    0xFA7E8F53297907DCull, // tao
    0x7929BE798B1D0469ull, // calder
    0xEB823EA1DAEE0460ull, // cretacean
    0x253F459366E7DC59ull, // dibnah
    0xC5BD523449A93C6Full, // flatdeck
    0x14B868D41CBF2B96ull, // fortune
    0x743D62FABE07D567ull, // hemming
    0xBACEFD457E065833ull, // marquis
    0x786497C08FD081F8ull, // pontoon
    0x1D607A69053F1E1Dull, // seaenchantress
    0x00408EADCA42BEF4ull, // seacab
    0x59428F74A4FF74E6ull, // shasa
    0x132AA45AE110FEDBull, // torlan
    0x13BE53D008CE965Full, // yakuruna
    0x3B2B126772B99471ull, // inflatableflamingo
    0xB65A13C589DAA389ull, // inflatabletowring
    0x590417B30B283C70ull, // kayak
};

inline bool watercraft(uint64_t model) {
    for (auto key : models) if (key == model) return true;
    return false;
}

// Reject a high bridge, a shallow shelf or an unloaded surface. A missing
// bottom hit is ordinary in deep water. A positive water hit is mandatory.
inline bool surface(Vector3& at) {
    if (!nativeExists(0x5D9D3FC0230C96F5ull) || !nativeExists(0x9CE61954D5D63565ull))
        return false;
    alignas(16) float water[4]{5000.f}, floor[4]{5000.f}, normal[4]{};
    Vector3 probe = at;
    probe.z += 1.f;
    if (!(WATER::GET_WATER_HEIGHT_NO_WAVES(probe, reinterpret_cast<Any>(water)) & 0xff) ||
        !std::isfinite(water[0]) || std::fabs(water[0] - at.z) > 4.f) return false;
    if ((MISC::GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD(probe, reinterpret_cast<Any>(floor),
            reinterpret_cast<Any>(normal)) & 0xff) &&
        (!std::isfinite(floor[0]) || floor[0] > water[0] - .6f)) return false;
    at.z = water[0];
    return true;
}
} // namespace marina
