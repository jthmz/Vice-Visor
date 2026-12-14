// SPDX-License-Identifier: GPL-3.0-or-later
// Vice Visor contributors, 2026-12-14. Included by Modmee 0.31.21's creator.inc.
// Use the editor's own catalog, slot map, undo and wardrobe write path.
namespace vv_wardrobe {
using Rows = decltype(WearSet::kinds);

// The chosen model can be known while the separate look writer still
// owns an outstanding collection. That collection can replace a full outfit.
bool dressing()
{
    return g_subj.on && !g_subj.cross && g_cc_who == PERSCHAR_LUCIA &&
           (!g_subj.look_in || coll_valid(g_pending));
}

bool equipped(const std::vector<Item>& actual, uint32_t id)
{
    const auto* p = wd_find(id);
    if (!p || size_t(p - wd::PIECES) >= g_wd_kits.size())
        return contains(actual, id);
    const auto& parts = g_wd_kits[size_t(p - wd::PIECES)].items;
    // A raw shop ID can be the complete, unexpanded request, or just one
    // component of a multi-piece kit. In the latter case require the rest.
    if (parts.empty() || std::find(parts.begin(), parts.end(), id) == parts.end())
        if (contains(actual, id)) return true;
    return !parts.empty() && std::all_of(parts.begin(), parts.end(),
        [&](uint32_t part) { return contains(actual, part); });
}

struct Roll {
    Rows planned;
    std::vector<Item> tattoo_off;
    std::unordered_set<uint32_t> picked;
    std::vector<uint32_t> absent;
    double recheck = 0;
    std::vector<Item> prior, held;
    std::vector<Item> before_repair;
    std::unordered_set<uint32_t> orderable;
    uint32_t load = 0;
    uint64_t source = 0;
    uintptr_t actor = 0;
    double opened = 0;
    bool source_clothes = false;
    uint32_t generation = 0;
    size_t undo = 0;
    int sex = 0;
    decltype(g_doll.h) doll{};
    uintptr_t owner = 0;
    uint64_t look = 0;
    bool pending = false;
    bool retried = false;
    unsigned jewelry_swaps = 0, jewelry_skips = 0;
    std::string progress;
    uint32_t note_generation = 0;
    size_t note_undo = 0;
    bool settled = false;
} roll;

// A whole roll owns exactly one existing progress message. A page change,
// Undo, another selection or a newer message always takes precedence.
void track_note()
{
    roll.progress = g_cc_note;
    roll.note_generation = g_wd_gen;
    roll.note_undo = g_cc_undo.size();
    roll.settled = false;
}

std::string result_note(int shown, int total, std::string label, bool stable, bool undo)
{
    const char* again = undo ? " Try again or Undo." : " Try again.";
    if (total <= 0 || shown < 0 || shown > total)
        return std::string("Couldn't check the outfit.") + again;
    const std::string count = std::to_string(shown) + "/" + std::to_string(total);
    if (shown == total && stable)
        return count + " IDs matched. Check the mirror." + (undo ? " Undo to go back." : "");
    if (shown == total)
        return count + " at last check. Fit unconfirmed." + again;

    // Keep a long variant from pushing the action out of the two-line footer.
    if (label.find_first_of("\r\n\t") != std::string::npos) label.clear();
    if (label.size() > 26) {
        const auto variant = label.find(" - ");
        if (variant != std::string::npos) label.resize(variant);
        if (label.size() > 26) {
            size_t n = 23;
            while (n && (static_cast<unsigned char>(label[n]) & 0xc0) == 0x80) --n;
            label = label.substr(0, n) + "...";
        }
    }
    const int left = total - shown;
    std::string out = count + (stable ? " matched. " : " at last check. ");
    if (left == 1 && !label.empty())
        out += label + (stable ? " is missing" : " unconfirmed");
    else {
        out += std::to_string(left) + (stable ? " missing" : " unconfirmed");
        if (!label.empty()) out += ", including " + label;
    }
    if (out.back() != '.') out += '.';
    return out + again;
}

void finish_note(int shown, int total, const std::vector<uint32_t>& left, bool calm)
{
    if (roll.progress.empty() || roll.progress != g_cc_note || !g_cc.open || g_cc.cmp ||
        g_pe.on || su_tryon_on() || g_wd_gen != roll.note_generation || g_cc_undo.size() != roll.note_undo)
        return;
    std::string label;
    if (!left.empty())
        if (const auto* p = wd_find(left.front()); p && p->name) label = wd_label(*p);
    g_cc_note = result_note(shown, total, label, calm && roll.settled, !g_cc_undo.empty());
    if (roll.jewelry_swaps || roll.jewelry_skips) {
        std::string changes;
        if (roll.jewelry_swaps) changes += std::to_string(roll.jewelry_swaps) + " swapped";
        if (roll.jewelry_skips) {
            if (!changes.empty()) changes += ", ";
            changes += std::to_string(roll.jewelry_skips) + " skipped";
        }
        const auto first = g_cc_note.find(". ");
        if (first != std::string::npos) g_cc_note.insert(first + 2, changes + ". ");
    }
    roll.progress.clear();
}

// Only these categories are assigned by the whole-look action. Preserve the
// editor's special rules for hair, body layers and saved clothes.
bool optional_layer(int k)
{
    return (k >= 2 && k <= 5) || (k >= 17 && k <= 25) || (k >= 36 && k <= 40);
}
bool coverage(int k)
{
    return k == 0 || k == 1 || k == 8 || k == 9 || (k >= 10 && k <= 12) || k == 15 || k == 29;
}
bool displaced_cut(uint32_t id)
{
    // These cuts were present on Lucia's preview, then were lost when
    // specific donor looks finished loading. They still work on other looks.
    return id == 0xf37f3a4bu || id == 0xfc0bf729u ||
           id == 0xfbe074e4u || id == 0xe2fdc745u ||
           id == 0xe8cb50f5u; // Braided Cornrows on ie_qqclb_f_00
}
bool unnamed_nails(int k, uint32_t id)
{
    const auto* p = k == 37 ? wd_find(id) : nullptr;
    return p && !p->name;
}

// Two short-sleeved shirts left gaps between cuffs and wrists on the
// Vagrant Shirtless Mixed Low AA donor. Prints share a catalog design.
// No restriction on other models, individual page rolls or hand picks.
bool sleeve_conflict(int k, uint32_t id)
{
    if (k != 1 || g_cc_who != PERSCHAR_LUCIA || !g_subj.on || g_subj.cross ||
        wd_body_sex() != 1 || g_src_active != 0xbd08a3fb1a6619e2ull || g_cfg.src_model != g_src_active)
        return false;
    const auto* piece = wd_find(id);
    const auto* hawaiian = wd_find(0xdab7309au); // Teal Cow Print
    const auto* cuban = wd_find(0xf11c5d68u); // Blue & White Stripes
    return piece && piece->name && ((hawaiian && piece->name == hawaiian->name) ||
                                    (cuban && piece->name == cuban->name));
}

// Prefer other choices for this body after a confirmed miss. Keep the
// history in RAM and never touch the manual catalog or any save file.
std::unordered_set<uint32_t> missed[3];
std::map<int, std::vector<uint32_t>> confirmed[3];
bool unreliable(uint32_t id)
{
    const int body = wd_body_sex();
    if (g_wd_copy_skip.has(id) || (body >= 1 && body <= 2 && missed[body].count(id)))
        return true;
    if (body != 1) return false;
    // Lower priority for duplicate catalog variants of designs which
    // failed both the 0.7.3 preview and the editor's later copy check.
    switch (id) {
    case 0x36960289u: // New Money
    case 0x85fd4e0eu: // Sleepy Eyes
    case 0xffb0b583u: // Smoky Peach
    case 0xa0e11195u: // Sunset Blush
    case 0xb48eb8e8u: case 0xfd9d0c96u: // Silver French Tips
    case 0x8d04f557u: // Tiger Print French Tips
    case 0x9be5ebcdu: case 0xa0f0d879u: // Colored - Eastern Dragon
        return true;
    default: return false;
    }
}

bool tourist_conflict(const Rows& rows, int k, uint32_t id);
struct Slots {
    std::vector<uint32_t> used;
    void keep(uint32_t id)
    {
        const auto places = wd_places(id);
        used.insert(used.end(), places.begin(), places.end());
    }
    uint32_t alternate(int k, uint32_t old, bool repair = false, uint32_t only = 0) const
    {
        const auto pool = su_rand_pool(k); // Modmee filters by body and usability.
        if (pool.empty()) return 0;
        const auto allowed = [&](uint32_t id) {
            if (!id || id == old || roll.picked.count(id) || unreliable(id)) return false;
            if (sleeve_conflict(k, id)) return false;
            if ((k == 22 || k == 39) && tourist_conflict(wd_cur().kinds, k, id)) return false;
            if (unnamed_nails(k, id) || (k == 31 && displaced_cut(id))) return false;
            if (k == 31) {
                const auto* p = wd_find(id);
                if (!p || size_t(p - wd::PIECES) >= g_wd_kits.size()) return false;
                const auto& kit = g_wd_kits[size_t(p - wd::PIECES)].items;
                if (kit.size() != 1 || kit.front() != id) return false;
            }
            const auto places = wd_places(id);
            return !places.empty() && !wd_share_place(places, used);
        };
        // Prior successes are evidence for a retry, never a reason to
        // alter an ordinary roll. Revalidate each against today's pool.
        size_t budget = 32;
        const auto eligible = [&](uint32_t id) {
            if (!budget) return false;
            --budget;
            const auto* p = wd_find(id);
            if (!p || !allowed(id)) return false;
            const auto index = size_t(p - wd::PIECES);
            return index < g_wd_kits.size() && !g_wd_kits[index].items.empty() &&
                std::find(pool.begin(), pool.end(), index) != pool.end();
        };
        if (only) return eligible(only) ? only : 0;
        if (sleeve_conflict(k, old)) {
            // This jersey restored both arms on the affected preview.
            constexpr uint32_t jersey = 0x6e2948afu; // Cruz 11, Pewter & Hot Pink
            if (eligible(jersey)) return jersey;
        }
        const int sex = wd_body_sex();
        if (repair && sex >= 1 && sex <= 2) {
            for (auto id : confirmed[sex][k]) // at most eight per category
                if (eligible(id)) return id;
            if (sex == 1 && k == 36) {
                // Both unnamed makeup IDs repeatedly matched on different
                // 0.7.3 preview donors. Current session evidence wins.
                for (auto id : {0x1b3fcbddu, 0x9f50f269u})
                    if (eligible(id)) return id;
            }
        }
        const size_t start = old % pool.size();
        uint32_t fallback = 0;
        for (size_t n = 0; n < pool.size() && n < budget; ++n) {
            const auto index = pool[(start + n) % pool.size()];
            const auto id = wd::PIECES[index].h;
            if (!allowed(id)) continue;
            if (index >= g_wd_kits.size() || g_wd_kits[index].items.empty()) continue;
            const auto& kit = g_wd_kits[index].items;
            if (kit.size() == 1 && kit.front() == id) return id;
            if (!fallback) fallback = id;
        }
        // A multi-part hairstyle might replace the separate chosen tint.
        return k == 31 ? 0 : fallback;
    }
};

// Stained White repeatedly vanished under the black sweatshirt on this
// Medical Staff donor. The striped top and sweatshirt survived together.
// Preserve both requests if the combination is manual or the tested top
// would conflict with any other selection.
constexpr uint32_t stained = 0xba7d5449u, sweatshirt = 0x324745adu, striped = 0x722872d6u;
bool medical_pair()
{
    return g_cc_who == PERSCHAR_LUCIA && g_subj.on && !g_subj.cross && wd_body_sex() == 1 &&
        g_src_active == 0x8eb4dcf5d5e5a2d4ull && g_cfg.src_model == g_src_active &&
        roll.picked.count(stained) && roll.picked.count(sweatshirt);
}

// This Tourist's keeper alternated the same two groups even after four
// different one-pieces and earlobe hoops were tried. The game reports
// distinct slots, but the two sides cannot stay dressed together.
bool tourist()
{
    return g_cc_who == PERSCHAR_LUCIA && g_subj.on && !g_subj.cross && wd_body_sex() == 1 &&
        g_src_active == 0x8cfeeb080b4bd49eull && g_cfg.src_model == g_src_active;
}
bool earlobe_hoop(uint32_t h)
{
    switch (h) {
    case 0x8fd3fcc7u: case 0x0dcfc490u: case 0x5fffb2a2u: case 0xc9723bd6u:
    case 0x5a71fa8bu: case 0xd83c8de7u: case 0x493604d5u:
        return true; // the catalog's Earlobe Hoop designs
    default: return false;
    }
}
bool tourist_conflict(const Rows& rows, int k, uint32_t id)
{
    if (!tourist()) return false;
    if (k == 39) return roll.picked.count(0x6692140du) && earlobe_hoop(id);
    if (k != 22 || id != 0x21679149u) return false;
    const auto piece = rows.find(9);
    return piece != rows.end() && std::any_of(piece->second.begin(), piece->second.end(),
        [](const Item& i) { return roll.picked.count(i.h) != 0; });
}
void tourist_jewelry(Rows& rows)
{
    if (!tourist()) return;
    constexpr uint32_t cowrie = 0x79cecb14u;
    for (int k : {39, 22}) {
        const auto row = rows.find(k);
        if (row == rows.end()) continue;
        auto& v = row->second;
        for (auto it = v.begin(); it != v.end();) {
            if (!roll.picked.count(it->h) || !tourist_conflict(rows, k, it->h)) { ++it; continue; }
            uint32_t replacement = 0;
            if (k == 22) {
                Slots reserved;
                for (const auto& other : rows)
                    for (const auto& item : other.second)
                        if (&item != &*it) reserved.keep(item.h);
                replacement = reserved.alternate(k, it->h, false, cowrie);
            }
            logf("vice wardrobe: Tourist %s conflict before write, %08x -> %08x (%s)",
                 k == 22 ? "body chain" : "earlobe", it->h, replacement, replacement ? "swapped" : "skipped");
            roll.orderable.erase(it->h);
            roll.picked.erase(it->h);
            if (!replacement) {
                ++roll.jewelry_skips;
                it = v.erase(it);
            } else {
                ++roll.jewelry_swaps;
                *it = wd_catalog_item(replacement);
                roll.orderable.insert(replacement);
                roll.picked.insert(replacement);
                ++it;
            }
        }
    }
}

void compose()
{
    roll = {};
    const auto before = wd_cur().kinds;
    su_surprise_clothes();
    if (!wd_kits_ready() || !g_wd_slots_done || !wd_body_sex()) return;
    auto& rows = wd_cur().kinds;
    // Keep unchanged items, even if the roll picked one of them again.
    Slots occupied;
    for (const auto& [k, items] : rows) {
        const auto prior = before.find(k);
        for (const auto& item : items) {
            const bool fresh = prior == before.end() || !contains(prior->second, item.h);
            if (fresh && (coverage(k) || optional_layer(k) || (k >= 31 && k <= 35) || k == 41))
                roll.orderable.insert(item.h);
            if (fresh && (coverage(k) || optional_layer(k) || k == 31))
                roll.picked.insert(item.h);
            if (!fresh || !(coverage(k) || optional_layer(k)))
                occupied.keep(item.h);
        }
    }
    tourist_jewelry(rows);
    const bool pair = medical_pair();
    // Prioritize a complete outfit over an optional covering layer.
    for (bool base : {true, false}) {
        for (auto& [k, items] : rows) {
            if (!(base ? coverage(k) : optional_layer(k))) continue;
            for (auto it = items.begin(); it != items.end();) {
                if (!roll.picked.count(it->h)) { ++it; continue; }
                if (pair && k == 2 && it->h == sweatshirt) {
                    occupied.keep(it->h);
                    ++it;
                    continue;
                }
                const bool shirt = pair && k == 0 && it->h == stained;
                const bool collision = wd_share_place(wd_places(it->h), occupied.used);
                const bool sleeve = sleeve_conflict(k, it->h);
                if (shirt || collision || sleeve || unreliable(it->h) || unnamed_nails(k, it->h)) {
                    Slots others;
                    if (shirt)
                        for (const auto& row : rows)
                            for (const auto& other : row.second)
                                if (&other != &*it) others.keep(other.h);
                    const auto replacement = shirt ? others.alternate(k, it->h, false, striped) :
                                                     occupied.alternate(k, it->h);
                    logf("vice wardrobe: %s in kind %d, %08x -> %08x", shirt ? "sweatshirt pair" : sleeve ? "sleeve conflict" : collision ? "conflict" :
                         unnamed_nails(k, it->h) ? "unnamed design" : "prior miss", k, it->h,
                         !replacement && (base || !collision) ? it->h : replacement);
                    if (replacement) {
                        if (roll.orderable.erase(it->h)) roll.orderable.insert(replacement);
                        roll.picked.erase(it->h);
                        *it = wd_catalog_item(replacement);
                        roll.picked.insert(it->h);
                    } else if (!base && collision) {
                        roll.orderable.erase(it->h);
                        roll.picked.erase(it->h);
                        it = items.erase(it);
                        continue;
                    }
                }
                occupied.keep(it->h);
                ++it;
            }
        }
    }
    roll.planned = rows;
    roll.tattoo_off = wd_cur().tattoo_off;
    roll.generation = g_wd_gen + 1; // wd_changed directly follows compose().
    roll.undo = g_cc_undo.size();
    roll.sex = wd_body_sex();
    roll.doll = g_doll.h;
    roll.owner = g_doll.owner;
    roll.look = g_doll.look;
    roll.load = g_load_over_gen;
    roll.source = g_src_active;
    roll.actor = g_doll.ptr;
    roll.opened = g_subj.since;
    roll.source_clothes = g_cfg.look_clothes;
    roll.pending = !roll.picked.empty() && g_doll.st == CcDoll::On;
    logf("vice wardrobe: checking %zu new picks, body %d, copy ready %d",
         roll.picked.size(), roll.sex, int(roll.pending));
}

bool same_preview()
{
    return g_cc.open && !g_cc.cmp && !su_tryon_on() && !g_wd_bake_saved &&
        g_wd_gen == roll.generation && g_wd_copy_gen == g_wd_gen && roll.undo == g_cc_undo.size() &&
        g_doll.h == roll.doll && g_doll.owner == roll.owner && g_doll.look == roll.look &&
        wd_body_sex() == roll.sex && wd_cur().kinds == roll.planned && wd_cur().tattoo_off == roll.tattoo_off;
}

// Only Lucia's active F5 copy can temporarily own wardrobe writes. A new
// identity, edit, save load, pending request or editor close wins immediately.
bool owns_copy()
{
    return !roll.picked.empty() && g_subj.on && !g_subj.cross && g_subj.look_in &&
        g_subj.who == PERSCHAR_LUCIA && g_subj.real_who == PERSCHAR_LUCIA &&
        g_cc_who == PERSCHAR_LUCIA && g_who_played == PERSCHAR_LUCIA &&
        g_doll.st == CcDoll::On && roll.actor && roll.actor == g_doll.ptr &&
        g_subj.ptr == roll.actor && g_subj.owner == roll.owner && g_subj.h == roll.doll &&
        roll.opened == g_subj.since && !g_pe.on && !g_load_screen && roll.load == g_load_over_gen &&
        g_cfg.enabled && g_cfg.look_clothes == roll.source_clothes && g_stage == Stage::Ready &&
        roll.source && g_src_active == roll.source && g_cfg.src_model == roll.source &&
        g_bc_want.load() == -1 && !coll_valid(g_pending) && same_preview();
}

// One fixed deadline for the sampler, the competing writer and the retry.
// A slow initial donor can consume most of the original 8 s camera cover.
// Leave that cover alone and finish checking in the background. Neither a
// changed reading nor the retry can restart the clock.
double fit_remaining()
{
    const auto& s = g_su_surp;
    if (!s.on || s.st != 3 || !g_cc.open) return 0;
    return std::min(s.at + 10.0, s.done_at + 7.3) - g_now;
}

bool repair_window()
{
    // Allow for the write, a calm frame and both confirmation readings.
    return fit_remaining() > 1.5;
}

bool fitting()
{
    // Leave the original pending-request poll, release and timeout untouched.
    return fit_remaining() > 0 && owns_copy();
}

// wd_merge retains already worn IDs near the front, but appends replacement
// layers last. A second request can therefore undo a successful haircut,
// nails or a sweatshirt even if only makeup changed. Keep the first fit's
// layering priority on that one repair. Never add, remove or recolor an item.
void order_retry(std::vector<Item>& request, const std::vector<Item>& current)
{
    if (roll.before_repair.empty() || !fitting() ||
        !wd_exact_same(roll.before_repair, current)) return;
    roll.before_repair.clear();
    // A request can contain a catalog ID or its expanded components.
    // Count every possible owner, including hand picks. A shared component
    // or a partial kit cannot safely be assigned to one random layer.
    std::map<uint32_t, unsigned> claims;
    std::vector<std::vector<uint32_t>> groups;
    // Makeup and tattoo kits first, then the full stack in category order
    // (including both earrings in their original row order).
    std::vector<std::vector<uint32_t>> layers;
    for (const auto& [k, items] : roll.planned) {
        auto& dest = k == 36 || k == 38 ? groups : layers;
        for (const Item& pick : items) {
            ++claims[pick.h];
            std::vector<uint32_t> group{pick.h};
            const auto* p = wd_find(pick.h);
            if (p && size_t(p - wd::PIECES) < g_wd_kits.size()) {
                const auto& parts = g_wd_kits[size_t(p - wd::PIECES)].items;
                bool expanded = !contains(request, pick.h);
                for (auto id : parts) {
                    if (id != pick.h) ++claims[id];
                    if (contains(request, id)) expanded = true;
                }
                if (expanded) {
                    if (contains(request, pick.h) &&
                        std::find(parts.begin(), parts.end(), pick.h) == parts.end()) continue;
                    group = parts;
                }
            }
            if (roll.orderable.count(pick.h) && !group.empty()) dest.push_back(std::move(group));
        }
    }
    groups.insert(groups.end(), layers.begin(), layers.end());
    auto ordered = request;
    for (const auto& group : groups) {
        if (!std::all_of(group.begin(), group.end(), [&](uint32_t id) {
            return claims[id] == 1 && std::count_if(ordered.begin(), ordered.end(),
                [=](const Item& i) { return i.h == id; }) == 1;
        })) continue;
        std::stable_partition(ordered.begin(), ordered.end(), [&](const Item& i) {
            return std::find(group.begin(), group.end(), i.h) == group.end();
        });
    }
    if (ordered == request || !wd_exact_same(request, ordered)) return;
    logf("vice wardrobe: restored layer order for one retry, %zu IDs unchanged", ordered.size());
    request.swap(ordered);
}

bool preserve(const std::vector<Item>& actual)
{
    // Retain a stable result only while the ENTIRE collection is
    // unchanged, including variants. Never force it back over another edit.
    if (roll.held.empty()) return false;
    if (!owns_copy() || g_su_surp.on || !contains(actual, g_src_head) || actual != roll.held) {
        roll.held.clear();
        return false;
    }
    return true;
}

// The source keeper can alternate two incompatible fits indefinitely.
// After one repair, leave a dressed, unchanged preview alone if *only*
// freshly rolled accessories or cosmetics are absent. Still report them.
bool optional_misses(const std::vector<uint32_t>& missing)
{
    if (!roll.retried || missing.empty()) return false;
    bool top = false, bottom = false, full = false;
    size_t optional = 0;
    for (const auto& [k, items] : roll.planned) {
        if (items.empty()) continue;
        top |= k == 0 || k == 1;
        bottom |= k >= 10 && k <= 12;
        full |= k == 8 || k == 9 || k == 29;
        for (const auto& item : items) {
            if (std::find(missing.begin(), missing.end(), item.h) == missing.end()) continue;
            if (!roll.orderable.count(item.h) ||
                !((k >= 17 && k <= 25) || (k >= 35 && k <= 40))) return false;
            ++optional;
        }
    }
    return (full || (top && bottom)) && optional == missing.size();
}

// Modmee's own copy validation can lag its first calm frame by 300 ms.
// Require a second matching read, including when the first looks complete.
bool settling(const std::vector<Item>& actual, double now)
{
    if (roll.picked.empty() || !same_preview()) return false;
    if (dressing()) {
        roll.recheck = 0;
        return true;
    }
    if (now < roll.recheck) return true;
    std::vector<uint32_t> missing;
    for (const auto& row : roll.planned)
        for (const auto& item : row.second)
            if (!equipped(actual, item.h)) missing.push_back(item.h);
    if (!roll.recheck || missing != roll.absent || actual.empty()) {
        if (roll.recheck)
            logf("vice wardrobe: readback changed, %zu missing -> %zu, waiting", roll.absent.size(), missing.size());
        roll.absent = std::move(missing);
        roll.prior = actual;
        roll.recheck = now + 0.50;
        return true;
    }
    roll.settled = true;
    if (actual == roll.prior && owns_copy() && contains(actual, g_src_head)) {
        if (missing.empty()) {
            roll.held = actual;
            logf("vice wardrobe: verified %zu pieces on Lucia's unchanged preview", actual.size());
        } else if (optional_misses(missing)) {
            roll.held = actual;
            logf("vice wardrobe: keeping dressed preview stable, %zu optional IDs still missing", missing.size());
        }
    }
    if (roll.sex >= 1 && roll.sex <= 2) {
        for (const auto& [k, items] : roll.planned) {
            for (const auto& item : items) {
                if (!roll.picked.count(item.h)) continue;
                if (std::find(missing.begin(), missing.end(), item.h) != missing.end()) {
                    missed[roll.sex].insert(item.h);
                    continue;
                }
                auto& good = confirmed[roll.sex][k];
                if (std::find(good.begin(), good.end(), item.h) == good.end()) {
                    good.insert(good.begin(), item.h);
                    if (good.size() > 8) good.pop_back();
                }
            }
        }
    }
    return false;
}

// Only a settled, owner-script preview sample can request a second pass.
// Never reopen the editor, extend its timeout or change a save.
bool retry(const std::vector<Item>& actual)
{
    if (!roll.pending) return false;
    roll.pending = false;
    if (actual.empty() || !same_preview() || dressing()) return false;

    auto& rows = wd_cur().kinds;
    int changed = 0;
    for (bool base : {true, false}) {
        for (auto& [k, items] : rows) {
            if (!(base ? coverage(k) : optional_layer(k) || k == 31)) continue;
            for (auto& item : items) {
                if (changed >= 3 || !roll.picked.count(item.h) || equipped(actual, item.h)) continue;
                // Hair color is checked separately. Never infer a missing
                // style from a partial kit while the cut itself is present.
                if (k == 31 && (roll.sex != 1 || !displaced_cut(item.h) || contains(actual, item.h))) continue;
                Slots occupied;
                for (const auto& row : rows)
                    for (const auto& other : row.second)
                        if (&other != &item) occupied.keep(other.h);
                if (const auto id = occupied.alternate(k, item.h, true)) {
                    logf("vice wardrobe: missing kind %d, one retry %08x -> %08x", k, item.h, id);
                    if (roll.orderable.erase(item.h)) roll.orderable.insert(id);
                    roll.picked.erase(item.h);
                    roll.picked.insert(id);
                    item = wd_catalog_item(id);
                    ++changed;
                }
            }
        }
    }
    if (!changed) return false;
    roll.retried = true;
    roll.before_repair = actual;
    g_su_reselect = true;
    wd_changed("Surprise: trying another fit for missing pieces. Undo goes back.");
    track_note();
    roll.generation = g_wd_gen;
    roll.planned = rows;
    roll.recheck = 0;
    roll.absent.clear();
    return true;
}

void report_unresolved(int absent, bool calm, double write_age, double age)
{
    if (!absent) return;
    const char* why = dressing() ? "look still loading" :
        !calm ? "preview still changing" :
        roll.picked.empty() ? "no new supported picks" :
        !same_preview() ? "preview changed" :
        fit_remaining() <= 0 || (roll.pending && !repair_window()) ? "time limit" :
        "retry used or no compatible replacement";
    logf("vice wardrobe: %d unresolved, %s (%.2f s since write, %.2f s total)", absent, why, write_age, age);
}
} // namespace vv_wardrobe
