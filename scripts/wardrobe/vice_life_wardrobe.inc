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
    std::vector<Item> prior, verified;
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
    return id == 0xf37f3a4bu || id == 0xfc0bf729u;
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

struct Slots {
    std::vector<uint32_t> used;
    void keep(uint32_t id)
    {
        const auto places = wd_places(id);
        used.insert(used.end(), places.begin(), places.end());
    }
    uint32_t alternate(int k, uint32_t old, bool repair = false) const
    {
        const auto pool = su_rand_pool(k); // Modmee filters by body and usability.
        if (pool.empty()) return 0;
        const auto allowed = [&](uint32_t id) {
            if (!id || id == old || roll.picked.count(id) || unreliable(id)) return false;
            if (sleeve_conflict(k, id)) return false;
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
        if (sleeve_conflict(k, old)) {
            // This jersey restored both arms on the affected preview.
            constexpr uint32_t jersey = 0x6e2948afu; // Cruz 11, Pewter & Hot Pink
            const auto* p = wd_find(jersey);
            --budget;
            if (p && allowed(jersey) &&
                std::find(pool.begin(), pool.end(), size_t(p - wd::PIECES)) != pool.end())
                return jersey;
        }
        const int sex = wd_body_sex();
        if (repair && sex >= 1 && sex <= 2) {
            for (auto id : confirmed[sex][k]) {
                --budget; // at most eight recent successes per category
                const auto* p = wd_find(id);
                if (p && allowed(id) &&
                    std::find(pool.begin(), pool.end(), size_t(p - wd::PIECES)) != pool.end())
                    return id;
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
            if (fresh && (coverage(k) || optional_layer(k) || k == 31))
                roll.picked.insert(item.h);
            if (!fresh || !(coverage(k) || optional_layer(k)))
                occupied.keep(item.h);
        }
    }
    // Prioritize a complete outfit over an optional covering layer.
    for (bool base : {true, false}) {
        for (auto& [k, items] : rows) {
            if (!(base ? coverage(k) : optional_layer(k))) continue;
            for (auto it = items.begin(); it != items.end();) {
                if (!roll.picked.count(it->h)) { ++it; continue; }
                const bool collision = wd_share_place(wd_places(it->h), occupied.used);
                const bool sleeve = sleeve_conflict(k, it->h);
                if (collision || sleeve || unreliable(it->h) || unnamed_nails(k, it->h)) {
                    const auto replacement = occupied.alternate(k, it->h);
                    logf("vice wardrobe: %s in kind %d, %08x -> %08x", sleeve ? "sleeve conflict" : collision ? "conflict" :
                         unnamed_nails(k, it->h) ? "unnamed design" : "prior miss", k, it->h,
                         !replacement && (base || !collision) ? it->h : replacement);
                    if (replacement) {
                        roll.picked.erase(it->h);
                        *it = wd_catalog_item(replacement);
                        roll.picked.insert(it->h);
                    } else if (!base && collision) {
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

bool fitting()
{
    // Leave the original pending-request poll, release and timeout untouched.
    return g_su_surp.on && g_su_surp.st == 3 && g_now - g_su_surp.done_at < 5.8 &&
        g_now - g_su_surp.at < 7.6 && owns_copy();
}

bool preserve(const std::vector<Item>& actual)
{
    // Retain a successful result only while the ENTIRE collection is
    // unchanged, including variants. Never force it back over another edit.
    if (roll.verified.empty()) return false;
    if (!owns_copy() || g_su_surp.on || !contains(actual, g_src_head) || actual != roll.verified) {
        roll.verified.clear();
        return false;
    }
    return true;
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
    if (missing.empty() && actual == roll.prior && owns_copy()) {
        roll.verified = actual;
        logf("vice wardrobe: verified %zu pieces on Lucia's unchanged preview", actual.size());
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
                    roll.picked.erase(item.h);
                    roll.picked.insert(id);
                    item = wd_catalog_item(id);
                    ++changed;
                }
            }
        }
    }
    if (!changed) return false;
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
        write_age >= 4.6 || age >= 7.0 ? "time limit" :
        "retry used or no compatible replacement";
    logf("vice wardrobe: %d unresolved, %s (%.2f s since write, %.2f s total)", absent, why, write_age, age);
}
} // namespace vv_wardrobe
