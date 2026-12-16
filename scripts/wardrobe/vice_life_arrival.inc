// SPDX-License-Identifier: GPL-3.0-or-later
// Vice Visor contributors. Guarded inspection of story characters.
// No native calls, file access, visibility changes or persistent state here.
namespace vv_arrival {
constexpr uint32_t street = 0x9d26590d;
constexpr double settle = 0.10;
constexpr double poll = 0.05;
enum class Step { defer, sample, request, pending };

struct Window {
    double normal_at = 0;
    uint32_t slot = 0;
    bool requested = false;

    // StoryFix owns the sorted observations, identity, dress and load epochs.
    // An unrelated arm() drops this window along with the pending collection.
    Step check(double now, uint32_t key, bool eligible, bool same) const {
        if (!eligible || key != street || !normal_at || (!requested && now >= normal_at))
            return Step::defer;
        if (!slot) return Step::sample;
        if (!same || slot != key) return Step::defer;
        return requested ? Step::pending : Step::request;
    }
};

template<class Seen>
bool empty_core(const Seen& s) {
    return !s.f.h && !s.h.h && !s.u.h && !s.l.h;
}

// An opening cut can show the affected street outfit before the catalog
// is ready. Keep only its identity, never an outfit or a collection handle.
struct Prewarm {
    uintptr_t actor = 0;
    uint32_t load = 0, dresses = 0;

    template<class Seen>
    void observe(uint32_t who, uintptr_t player, uint32_t generation, uint32_t seq,
                 size_t count, const Seen& worn) {
        if (load == generation) return;
        load = generation;
        dresses = seq;
        actor = who == PERSCHAR_LUCIA && count >= 16 && count <= 255 &&
                !worn.mixed(who) && empty_core(worn) ? player : 0;
    }

    bool take(uint32_t who, uintptr_t player, uint32_t generation, uint32_t seq,
              uint32_t key, bool catalog) {
        if (!actor) return false;
        const bool same = who == PERSCHAR_LUCIA && player == actor &&
                          load == generation && dresses == seq && key == street;
        if (same && !catalog) return false;
        actor = 0; // A refusal or changed context also consumes this attempt.
        return same;
    }
};

// A missing entry by itself can be supplied by the separate appearance
// record. Only accelerate the observed four-empty case on a substantial,
// otherwise loaded outfit, never a single missing part or a mixed switch.
template<class Seen>
bool candidate(uint32_t who, size_t count, const Seen& worn, const Seen& appearance,
               int visible, int alpha) {
    return who == PERSCHAR_LUCIA && count >= 16 && count <= 255 &&
           visible == 1 && alpha == 255 && !worn.mixed(who) && !appearance.mixed(who) &&
           empty_core(worn) && empty_core(appearance);
}

// Actor is the mirror's generation number, never the reusable game pointer.
// Event zero is legitimate when the companion was already there at load.
struct Companion {
    uintptr_t player = 0;
    uint64_t actor = 0, event = 0;
    uint32_t load = 0, wardrobe = 0;
    int mirror = 0;
    bool same(const Companion& b) const {
        return player && actor && player == b.player && actor == b.actor && event == b.event &&
               load == b.load && wardrobe == b.wardrobe && mirror == b.mirror;
    }
    bool stable(const Companion& b, double gap, bool unchanged) const {
        return same(b) && gap >= 0 && gap <= 0.75 && unchanged;
    }
};

// The game's appearance collection can omit clothes or report extra layers.
// Consume exact matches once, regardless of order. Preserve the equipped
// order and append appearance-only pieces solely in known, unused slots.
// A slot conflict is ambiguous because the last piece in a slot wins.
template<class Items, class Place>
Items companion_layers(const Items& worn, const Items& appearance, Place place) {
    if (worn.size() < 16 || worn.size() > 251 || appearance.size() > 251) return {};
    auto remaining = worn;
    auto layers = worn;
    for (const auto& piece : appearance) {
        const auto it = std::find(remaining.begin(), remaining.end(), piece);
        if (it != remaining.end()) {
            remaining.erase(it);
            continue;
        }
        const auto slot = place(piece.h);
        if (!slot || layers.size() >= 251 || std::any_of(layers.begin(), layers.end(),
            [&](const auto& other) { return other.h == piece.h || place(other.h) == slot; }))
            return {};
        layers.push_back(piece);
    }
    return layers;
}

// Only add four missing native meshes, preserving the original list in
// order, including variants, repeated layers and unclassified accessories.
template<class Items, class Parts, class Essential>
Items supplement(const Items& worn, const Parts& parts, Essential essential) {
    if (worn.size() < 16 || worn.size() > 251) return {};
    auto want = worn;
    for (const auto& piece : parts)
        if (essential(piece.place)) want.push_back({piece.h, piece.variant});
    return want.size() == worn.size() + 4 ? want : Items{};
}
} // namespace vv_arrival
