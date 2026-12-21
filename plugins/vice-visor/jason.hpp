#pragma once

// Jason and Mandy share the collection transport, never the outfit handles.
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
inline constexpr Item mandy_items[] = {
#define VV_MANDY_ITEM(id, variant, layer, key, label) {id, variant, Layer::layer, key},
#include "mandy_items.hpp"
#undef VV_MANDY_ITEM
};
constexpr uint32_t mandy_op = 62;
struct Look { uint32_t id, parts[3]; };
inline constexpr Look looks[] = {
#define VV_JASON_LOOK(id, name, top, bottom, shoes) {id, {top, bottom, shoes}},
#include "jason_looks.hpp"
#undef VV_JASON_LOOK
};

constexpr const Item* find_item(uint32_t id, bool mandy = false) {
    if (mandy) {
        for (const auto& item : mandy_items) if (item.id == id) return &item;
    } else {
        for (const auto& item : items) if (item.id == id) return &item;
    }
    return nullptr;
}
// Quick mixes keep the original 0x4A prefix and three single-byte keys.
constexpr uint32_t mix_prefix = 0x4A;
// Earlier builds reject every nonzero flag. Never retry a check as a wear.
// check_store accepts a single allowlisted garment from Quick or More store items.
constexpr uint32_t check_mix = 1, check_store = 2;

inline void format_result(char* line, size_t size, const Request& r, int result) {
    const char* action = (r.flags == check_mix || r.flags == check_store) ? "check"
        : r.flags ? "invalid" : r.value ? "wear" : "restore";
    // Expanded mixes carry the catalog tag and top in the upper 32 bits.
    // Keep the eight-digit spelling of Quick IDs for existing log readers.
    std::snprintf(line, size, "Vice Visor / request %u / action %u / result %d / %s %0*llX / %s",
        r.id, r.op, result, r.op == mandy_op ? "Mandy" : "Jason",
        r.value > UINT32_MAX ? 16 : 8, static_cast<unsigned long long>(r.value), action);
}
constexpr unsigned slot(Layer layer) {
    if (layer == Layer::shirt || layer == Layer::jacket) return 0;
    if (layer == Layer::legs) return 1;
    if (layer == Layer::shoes) return 2;
    return 3;
}
template<size_t N>
constexpr const Item* from_group(const Item (&group)[N], uint8_t key, unsigned index) {
    for (const auto& item : group)
        if (key && item.mix_key == key && slot(item.layer) == index) return &item;
    return nullptr;
}
constexpr const Item* mix_piece(uint8_t key, unsigned index, bool mandy = false) {
    return mandy ? from_group(mandy_items, key, index) : from_group(items, key, index);
}
template<size_t N>
constexpr bool valid_items(const Item (&group)[N]) {
    bool keys[256]{};
    for (const auto& item : group) {
        if (!item.id || !item.variant || (item.id >> 24) == mix_prefix || item.layer == Layer::unknown ||
            (slot(item.layer) < 3) != (item.mix_key != 0)) return false;
        if (item.mix_key) {
            if (keys[item.mix_key]) return false;
            keys[item.mix_key] = true;
        }
    }
    return true;
}
constexpr bool valid_looks() {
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
static_assert(valid_items(items) && valid_looks(), "Invalid Jason outfit references");
static_assert(valid_items(mandy_items), "Invalid Mandy garment keys");

// Separate allowlist for individual store garments. Product names and
// colors are UI labels, not state hashes. Keep preset validation and
// quick mix lookup independent of this larger catalog.
enum class StoreLead { jason, mandy };
struct StoreEntry { StoreLead lead; Item item; };
inline constexpr StoreEntry store[] = {
#define VV_STORE(owner, layer, id, name, color) {StoreLead::owner, {id, 0x44E21C90u, Layer::layer, 0}},
#include "store_catalog.hpp"
#undef VV_STORE
};
constexpr size_t jason_count = 2000, mandy_count = 1551;
static_assert(sizeof store / sizeof *store == jason_count + mandy_count);
static_assert(store[jason_count - 1].lead == StoreLead::jason && store[jason_count].lead == StoreLead::mandy);

// The 64-bit store mix has a versioned character tag followed by three
// one-based positions within that character's part of store_catalog.hpp.
// Change both tags before reordering or replacing those positions.
constexpr uint16_t store_tag(bool mandy) { return mandy ? 0x4D02 : 0x4D01; }
inline const Item* store_piece(size_t position, bool mandy) {
    if (!position || position > (mandy ? mandy_count : jason_count)) return nullptr;
    const auto& row = store[(mandy ? jason_count : 0) + position - 1];
    return row.lead == (mandy ? StoreLead::mandy : StoreLead::jason) ? &row.item : nullptr;
}
inline const Item* find_store(uint32_t id, bool mandy) {
    const size_t count = mandy ? mandy_count : jason_count;
    for (size_t i = 1; i <= count; ++i) {
        const Item* piece = store_piece(i, mandy);
        if (piece && piece->id == id) return piece;
    }
    return nullptr;
}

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
    const bool mandy_;
    Ped owner_{};
    uint64_t outfit_model_ = 0;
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
        // After restoring, the last streaming ticket is the only reason
        // to remember this model. A later preset may change the body.
        if (!valid(original_)) outfit_model_ = 0;
    }

    void retain(Ped p, uint32_t& collection) {
        const auto model = outfit_model_;
        retire();
        outfit_model_ = model;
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
        outfit_model_ = 0;
    }

    int identity(Ped p) const {
        if (!p.valid() || local_player() != p || (DLC::GET_IS_LOADING_SCREEN_ACTIVE() & 0xff) ||
            (STREAMING::IS_PLAYER_SWITCH_IN_PROGRESS() & 0xff) ||
            (PED::IS_PED_DEAD_OR_DYING(p, FALSE) & 0xff)) return 7;
        // The story slot and the full 64-bit playable model must agree.
        // With Mandy Love the slot is still Lucia. Never dress a spawned guest.
        const auto lead = static_cast<uint32_t>(PLAYER::VI_GET_PLAYER_CHARACTER_HASH(0));
        if (lead != (mandy_ ? 0xD058819Fu : 0x072B3FF4u)) return 71;
        const auto model = vh::invoke<uint64_t>(model_key, p);
        if (mandy_ ? (model != 0x6B13B6B43F959856ull && model != 0x95460BFDB3907738ull)
                   : model != 0xFBF1DAE41545B75Dull) return 71;
        if (outfit_model_ && outfit_model_ != model) return 71;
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
    explicit Session(bool mandy = false) : mandy_(mandy) {}

    void observe(Ped p) {
        if (!active()) return;
        if (p != owner_ || !separate() || identity(p) != 1) {
            forget();
            return;
        }
        if (ticks_left_ && --ticks_left_ == 0) retire();
    }

    int apply(const Request& r, Ped p) {
        if (!r.id || r.op != (mandy_ ? mandy_op : 57u) || r.reserved || r.flags > check_store) return 5;
        const bool extended = (r.value >> 48) == store_tag(mandy_);
        if (!extended && r.value > UINT32_MAX) return 5;
        const bool mix = extended || (r.value >> 24) == mix_prefix;
        if (r.flags == check_mix && !mix) return 5;
        if (r.flags == check_store && (!r.value || mix)) return 5;
        if (!active()) outfit_model_ = 0;
        const bool check = r.flags != 0;
        // One request, one working collection and at most one wear. Never
        // equip a partial set or apply the next piece to a different player.
        const Item* selected[3]{};
        unsigned count = 0;
        if (r.value) {
            if (mix) {
                for (unsigned i = 0; i < 3; ++i) {
                    const auto* piece = extended
                        ? store_piece(static_cast<uint16_t>(r.value >> (32 - 16*i)), mandy_)
                        : mix_piece(static_cast<uint8_t>(r.value >> (16 - 8*i)), i, mandy_);
                    if (!piece || slot(piece->layer) != i) return 5;
                    selected[count++] = piece;
                }
            } else if (auto* single = find_item(uint32_t(r.value), mandy_)) {
                selected[count++] = single;
            } else if (auto* garment = find_store(uint32_t(r.value), mandy_)) {
                selected[count++] = garment;
            } else {
                if (mandy_ || check) return 5;
                for (const auto& look : looks) if (look.id == r.value) {
                    for (auto part : look.parts) selected[count++] = find_item(part);
                    break;
                }
                if (!count) return 5;
            }
        }
        if (!supported()) return 2;
        if (const int status = ready(p); status != 1) return status;
        // Require the same model through the asynchronous load and restore.
        if (!check && count && !active()) outfit_model_ = vh::invoke<uint64_t>(model_key, p);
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
            clear_layer(working.id, selected[i]->layer);
        for (unsigned i = 0; i < count; ++i) {
            const auto& piece = *selected[i];
            const uint64_t pair = (uint64_t(piece.variant) << 32) | piece.id;
            if (!vh::invoke<bool>(insert, working.id, pair))
                return r.flags == check_mix ? 78 + static_cast<int>(i) : 74; // top, bottoms, shoes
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
