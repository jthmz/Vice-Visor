#pragma once

// Story thread only, in a Mandy Love session. One explicit selection dresses
// the current player. No character lookup by proximity, save edits or retries
// on later ticks. The game can still save what the player is wearing.
namespace jason {
struct Item { uint32_t id, variant; };
inline constexpr Item items[] = {
#define VV_JASON_ITEM(id, variant, category, label) {id, variant},
#include "jason_items.hpp"
#undef VV_JASON_ITEM
};
struct Look { uint32_t id, parts[3]; };
inline constexpr Look looks[] = {
#define VV_JASON_LOOK(id, name, top, bottom, shoes) {id, {top, bottom, shoes}},
#include "jason_looks.hpp"
#undef VV_JASON_LOOK
};

constexpr const Item* find_item(uint32_t id) {
    for (const auto& item : items) if (item.id == id) return &item;
    return nullptr;
}
constexpr bool valid_looks() {
    for (const auto& look : looks) {
        if (!look.id || find_item(look.id)) return false;
        unsigned matches = 0;
        for (const auto& other : looks) if (other.id == look.id) ++matches;
        if (matches != 1) return false;
        for (const auto id : look.parts) if (!find_item(id)) return false;
    }
    return true;
}
static_assert(valid_looks(), "Invalid Jason outfit references");

// ViceHook 0.9.0 lists these as unnamed natives. Signatures and pair order
// follow VISE 0.5.2 plugins/vise-menu/src/natives.hpp and trainer.cpp.
constexpr uint64_t allocate = 0xF3C87E2F9F2FF6B1ull;
constexpr uint64_t release = 0x8D7FC24751107432ull;
constexpr uint64_t copy_worn = 0xB50C7619AE6B8700ull;
constexpr uint64_t insert = 0x702229C7017811F7ull;
constexpr uint64_t dress_layers = 0xE8D8030504D180D3ull;
constexpr uint64_t dress_plain = 0x445E49C55E96BD9Eull;
constexpr uint64_t model_key = 0x6DEF2C9A2589560Cull;
constexpr uint32_t invalid = UINT32_MAX;

inline bool valid(uint32_t id) { return (id & 0xffffu) != 0xffffu; }

inline bool separate() {
    return GetModuleHandleW(L"mandy-love.asi") && !GetModuleHandleW(L"vise_core.dll") &&
        !GetModuleHandleW(L"modmee.asi") && !GetModuleHandleW(L"modmee_core.dll");
}

inline bool supported() {
    constexpr uint64_t required[] = {
        allocate, release, copy_worn, insert, dress_layers, dress_plain, model_key,
        0x6BB683FC651CCE47ull, // active player's character
        0x6F9A64F38E2B40A7ull, 0xAD6886E212DF34E0ull, // loading, character switch
        0xB7CB1BED799F158Eull, 0x0430B50DC8065BD9ull, // gameplay camera, fade
        0x7736AFC7CCE82124ull, 0x4C80A64DFE011982ull, // dying, on foot
        0xA8DDB87144F9D4D4ull, 0xA7E3A4AAB81B1688ull // entering a vehicle, ragdoll
    };
    for (auto key : required) if (!nativeExists(key)) return false;
    return true;
}

// Both the candidate backup and the working copy are temporary until the
// first accepted edit. An empty or failed copy must never reach the player.
struct Collection {
    uint32_t id = invalid;
    Collection() = default;
    Collection(const Collection&) = delete;
    Collection& operator=(const Collection&) = delete;
    ~Collection() { if (valid(id)) vh::invoke<void>(release, id); }

    bool capture(Ped p) {
        id = vh::invoke<uint32_t>(allocate);
        return valid(id) && vh::invoke<bool>(copy_worn, p, id);
    }
};

class Session {
    Ped owner_{};
    uint32_t original_ = invalid;

    // This is also called between F10 requests. Never call a game native
    // from a global destructor or DllMain when the script fiber is gone.
    void forget() {
        if (valid(original_)) vh::invoke<void>(release, original_);
        original_ = invalid;
        owner_ = {};
    }

    static int identity(Ped p) {
        if (!p.valid() || local_player() != p || (DLC::GET_IS_LOADING_SCREEN_ACTIVE() & 0xff) ||
            (STREAMING::IS_PLAYER_SWITCH_IN_PROGRESS() & 0xff) ||
            (PED::IS_PED_DEAD_OR_DYING(p, FALSE) & 0xff)) return 7;
        // The player_jason story hash and his actual 64-bit playable model
        // must agree. The generated GET_ENTITY_MODEL wrapper loses 32 bits.
        if (PLAYER::VI_GET_PLAYER_CHARACTER_HASH(0) != 0x072B3FF4 ||
            vh::invoke<uint64_t>(model_key, p) != 0xFBF1DAE41545B75Dull) return 71;
        return 1;
    }

    int ready(Ped p) {
        if (valid(original_) && owner_ != p) forget();
        const int who = separate() ? identity(p) : 2;
        if (who != 1) {
            forget();
            return who;
        }
        if (!(CAM::IS_GAMEPLAY_CAM_RENDERING() & 0xff) || !(CAM::IS_SCREEN_FADED_IN() & 0xff))
            return 7;
        if (!(PED::IS_PED_ON_FOOT(p) & 0xff) || (PED::IS_PED_GETTING_INTO_A_VEHICLE(p) & 0xff) ||
            (PED::IS_PED_RAGDOLL(p) & 0xff)) return 72;
        return 1;
    }

    int wear(Ped p, uint32_t id) {
        if (const int status = ready(p); status != 1) return status;
        if (vh::invoke<bool>(dress_layers, id, 0ull, p, 0ull, 0ull, 0u)) return 1;
        if (const int status = ready(p); status != 1) return status;
        return vh::invoke<bool>(dress_plain, id, 0ull, p, 0u) ? 1 : 74;
    }

public:
    void observe(Ped p) {
        if (valid(original_) && (p != owner_ || !separate() || identity(p) != 1)) forget();
    }

    int apply(const Request& r, Ped p) {
        if (r.op != 57 || r.flags || r.reserved || r.value > UINT32_MAX) return 5;
        // One request, one working collection and one dress operation. Never
        // equip a partial set or apply the next piece to a different player.
        const Item* selected[3]{};
        unsigned count = 0;
        if (r.value) {
            if (auto* single = find_item(uint32_t(r.value))) {
                selected[count++] = single;
            } else {
                for (const auto& look : looks) if (look.id == r.value) {
                    for (auto part : look.parts) selected[count++] = find_item(part);
                    break;
                }
                if (!count) return 5;
            }
        }
        if (!supported()) return 2;
        if (const int status = ready(p); status != 1) return status;
        if (!count) {
            if (!valid(original_)) return 73;
            const int result = wear(p, original_);
            if (result == 1) forget();
            return result;
        }
        Collection backup, working;
        if (!valid(original_) && !backup.capture(p)) return 75;
        if (!working.capture(p)) return 75;
        for (unsigned i = 0; i < count; ++i) {
            const auto& piece = *selected[i];
            const uint64_t pair = (uint64_t(piece.variant) << 32) | piece.id;
            if (!vh::invoke<bool>(insert, working.id, pair)) return 74;
        }
        const int result = wear(p, working.id);
        if (result == 1 && valid(backup.id)) {
            owner_ = p;
            original_ = backup.id;
            backup.id = invalid;
        }
        return result;
    }
};
} // namespace jason
