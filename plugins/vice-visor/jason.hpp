#pragma once

// Story thread only, in a Mandy Love session. One explicit selection dresses
// the current player. No character lookup by proximity, save edits or retries
// on later ticks. The game can still save what the player is wearing.
namespace jason {
enum class Layer { unknown, shirt, jacket, legs, shoes, hat, eyewear, chain, watch, gloves };
struct Item { uint32_t id, variant; Layer layer; uint8_t mix_key; };
inline constexpr Item items[] = {
#define VV_JASON_ITEM(id, variant, layer, key, label) {id, variant, Layer::layer, key},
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
// Op 57 still carries one 32-bit selection. A mix is 0x4A followed by
// three catalog keys in top, bottoms, shoes order. Older plugins reject
// unknown IDs without touching the player.
constexpr uint32_t mix_prefix = 0x4A;
// Earlier builds reject every nonzero flag. Never retry a check as a wear.
constexpr uint32_t check_mix = 1;
constexpr unsigned slot(Layer layer) {
    if (layer == Layer::shirt || layer == Layer::jacket) return 0;
    if (layer == Layer::legs) return 1;
    if (layer == Layer::shoes) return 2;
    return 3;
}
constexpr const Item* mix_piece(uint8_t key, unsigned index) {
    for (const auto& item : items)
        if (key && item.mix_key == key && slot(item.layer) == index) return &item;
    return nullptr;
}
constexpr bool valid_looks() {
    bool keys[256]{};
    for (const auto& item : items) {
        if ((item.id >> 24) == mix_prefix || item.layer == Layer::unknown ||
            (slot(item.layer) < 3) != (item.mix_key != 0)) return false;
        if (item.mix_key) {
            if (keys[item.mix_key]) return false;
            keys[item.mix_key] = true;
        }
    }
    for (const auto& look : looks) {
        if (!look.id || (look.id >> 24) == mix_prefix || find_item(look.id)) return false;
        unsigned matches = 0;
        for (const auto& other : looks) if (other.id == look.id) ++matches;
        if (matches != 1) return false;
        for (unsigned i = 0; i < 3; ++i) {
            const Item* part = find_item(look.parts[i]);
            if (!part || slot(part->layer) != i) return false;
        }
    }
    return true;
}
static_assert(valid_looks(), "Invalid Jason outfit references");

// ViceHook 0.9.0 lists these as unnamed natives. Signatures and pair order
// follow VISE 0.5.2 plugins/vise-menu/src/natives.hpp and scarlett_runtime.cpp.
constexpr uint64_t allocate = 0xF3C87E2F9F2FF6B1ull;
constexpr uint64_t release = 0x8D7FC24751107432ull;
constexpr uint64_t copy_worn = 0xB50C7619AE6B8700ull;
constexpr uint64_t insert = 0x702229C7017811F7ull;
constexpr uint64_t appearance = 0xAFA09F8BEEEE7FB7ull;
constexpr uint64_t loaded = 0xFCB8DFE9665755DBull;
constexpr uint64_t commit = 0x33E80177B03DA5B6ull;
struct OutfitToken { uint64_t low; uint32_t high; uint32_t pad; };
constexpr uint64_t model_key = 0x6DEF2C9A2589560Cull;
constexpr uint32_t invalid = UINT32_MAX;

inline bool valid(uint32_t id) { return (id & 0xffffu) != 0xffffu; }

#include "jason_layers.hpp"

inline bool separate() {
    return GetModuleHandleW(L"mandy-love.asi") && !GetModuleHandleW(L"vise_core.dll") &&
        !GetModuleHandleW(L"modmee.asi") && !GetModuleHandleW(L"modmee_core.dll");
}

inline bool supported() {
    constexpr uint64_t required[] = {
        allocate, release, copy_worn, insert, remove_tag, appearance, loaded, commit, model_key,
        0x6BB683FC651CCE47ull, // active player's character
        0x6F9A64F38E2B40A7ull, 0xAD6886E212DF34E0ull, // loading, character switch
        0xB7CB1BED799F158Eull, 0x0430B50DC8065BD9ull, // gameplay camera, fade
        0x7736AFC7CCE82124ull, 0x4C80A64DFE011982ull, // dying, on foot
        0xA8DDB87144F9D4D4ull, 0xA7E3A4AAB81B1688ull // entering a vehicle, ragdoll
    };
    for (auto key : required) if (!nativeExists(key)) return false;
    return stream_supported();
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
    uint32_t streaming_ = invalid;
    unsigned ticks_left_ = 0;

    // The native can accept a collection before the drawables finish
    // streaming. Releasing it on the request tick can cancel the change.
    // Keep at most one in flight and never re-dress a player on a timer.
    void retire() {
        if (valid(streaming_)) vh::invoke<void>(release, streaming_);
        streaming_ = invalid;
        ticks_left_ = 0;
    }

    void retain(Ped p, uint32_t& collection) {
        retire();
        owner_ = p;
        streaming_ = collection;
        collection = invalid;
        ticks_left_ = 30;
    }

    bool active() const { return valid(original_) || valid(streaming_); }

    // This is also called between F10 requests. Never call a game native
    // from a global destructor or DllMain when the script fiber is gone.
    void forget() {
        retire();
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
        if (active() && owner_ != p) forget();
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
        // Force-apply can return true without changing any visible garment.
        // Ask for this collection once and apply its exact loaded ticket once.
        if (!begin_stream(id)) return 74;
        const auto req = vh::invoke<OutfitToken>(appearance, id);
        if (!req.low && !req.high) return 74;
        const auto start = GetTickCount64();
        while (GetTickCount64() - start < 5000) {
            if (const int status = ready(p); status != 1) return status;
            if (vh::invoke<bool>(loaded, req.low, req.high))
                return vh::invoke<bool>(commit, p, req.low, req.high, false) ? 1 : 74;
            scriptWait(0);
        }
        return 74;
    }

public:
    void observe(Ped p) {
        if (!active()) return;
        if (p != owner_ || !separate() || identity(p) != 1) {
            forget();
            return;
        }
        if (ticks_left_ && --ticks_left_ == 0) retire();
    }

    int apply(const Request& r, Ped p) {
        if (r.op != 57 || r.reserved || r.value > UINT32_MAX) return 5;
        const bool check = r.flags == check_mix;
        if (r.flags && (!check || (r.value >> 24) != mix_prefix)) return 5;
        // One request, one working collection and at most one wear. Never
        // equip a partial set or apply the next piece to a different player.
        const Item* selected[3]{};
        unsigned count = 0;
        if (r.value) {
            if ((r.value >> 24) == mix_prefix) {
                for (unsigned i = 0; i < 3; ++i) {
                    const auto key = static_cast<uint8_t>(r.value >> (16 - 8*i));
                    const auto* piece = mix_piece(key, i);
                    if (!piece) return 5;
                    selected[count++] = piece;
                }
            } else if (auto* single = find_item(uint32_t(r.value))) {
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
            if (result == 1) retain(p, original_);
            return result;
        }
        Collection backup, working;
        if (!check && !valid(original_) && !backup.capture(p)) return 75;
        if (!working.capture(p)) return 75;
        // Only touch the disposable copy. If any insert fails, Jason keeps
        // the complete prior look, including head, body and accessories.
        for (unsigned i = 0; i < count; ++i)
            clear_conflicts(working.id, selected[i]->id);
        for (unsigned i = 0; i < count; ++i) {
            const auto& piece = *selected[i];
            const uint64_t pair = (uint64_t(piece.variant) << 32) | piece.id;
            if (!vh::invoke<bool>(insert, working.id, pair))
                return check ? 78 + static_cast<int>(i) : 74; // top, bottoms, shoes
        }
        // Only the inserts were checked. Drop the copy without requesting
        // any drawables or replacing the current outfit or its restore point.
        if (check) return ready(p);
        const int result = wear(p, working.id);
        if (result == 1) {
            retain(p, working.id);
            if (valid(backup.id)) {
                original_ = backup.id;
                backup.id = invalid;
            }
        }
        return result;
    }
};
} // namespace jason
