// SPDX-License-Identifier: GPL-3.0-or-later
// Clothes only. Reuse the shop's temporary fitting, original autosave snapshot
// and one-step Undo instead of writing a character file or a saved outfit.
namespace vv_outfit {
constexpr int clothes = 3, preview = -2;
struct Visit {
    uint32_t who = 0;
    int kind = 0, row = -1;
    double until = 0;
} visit;
// Only cache the identity and item IDs of the new clothes. Never retain
// a collection or read the player's body in place of the wardrobe copy.
struct Fitting {
    decltype(g_doll.h) doll{};
    uintptr_t actor = 0, owner = 0;
    uint32_t generation = 0, load = 0;
    double opened = 0, next = 0, deadline = 0;
    std::vector<uint32_t> picks;
    unsigned shown = 0, complete = 0;
    bool hollow = false;
} fit;
bool active() { return g_sup.on && g_sup.piece == preview; }
bool row(const CcRow& r) { return r.act == A_SURPRISE_WD && r.arg == clothes; }
bool on_rack() { return g_cc.open && g_cc.page == P_WD - clothes && !g_pe.on && !g_npc_browse; }
// Keep ends the temporary try-on. The host then rebuilds the same row as
// an immediate randomizer, including for the next press before it repaints.
// Keep that row harmless until the player navigates away. This is UI state
// only, independent of the preview copy, Undo and the player's save.
struct Kept {
    int index = -1, kind = 0;
    uint32_t who = 0, generation = 0, load = 0;
    bool cross = false;
} kept;
constexpr auto kept_note = "Outfit kept. Move away and back to roll again.";
bool still_here(int index) {
    return kept.index == index && on_rack() && !g_sup.on && !g_load_screen &&
        !g_cc.cmp && g_cc.search.empty() && kept.kind == g_wd_sel[clothes] &&
        kept.who == g_cc_who && kept.who == g_who_played && kept.cross == g_wear_cross &&
        kept.generation == g_wd_gen && kept.load == g_load_over_gen;
}
void end_visit() {
    visit = {};
    if (kept.index >= 0 && g_cc_note == kept_note) g_cc_note.clear();
    kept = {};
}
bool same() {
    return on_rack() && g_sup.owner == g_cc_who && g_sup.owner == g_who_played &&
        g_sup.cross == g_wear_cross && g_sup.arg == g_wd_sel[clothes] &&
        g_doll.h == fit.doll && g_doll.ptr == fit.actor && g_doll.owner == fit.owner &&
        g_doll.who == g_sup.owner && g_subj.real_who == g_sup.owner &&
        g_subj.since == fit.opened && g_load_over_gen == fit.load &&
        g_wd_gen == fit.generation && !g_load_screen;
}
bool settling() {
    return g_sul.on || g_su_surp.on || g_lc.on || tb_busy() || su_look_busy(false) ||
           su_load_step() != 4 || !subj_pieces_ready() || vv_wardrobe::dressing();
}
// The editor can also work without a preview copy. Keep that path and
// people's own saves intact. A live story preview must finish dressing.
bool save_ready() {
    if (active())
        g_cc_note = "Trying on an outfit. Keep it first, or move away to discard it.";
    else if (g_sup.on)
        g_cc_note = "Choose Wear first, or move off this preview to discard it.";
    else if (visit.who || g_sul.on || g_su_surp.on || g_lc.on || g_load_screen ||
             (!g_pe.on && !g_npc_browse && g_cc.open && g_doll.want &&
              (g_cc_who == PERSCHAR_LUCIA || g_cc_who == PERSCHAR_JASON) &&
              (g_doll.who != g_cc_who || !g_doll.ptr || settling())))
        g_cc_note = "Wait for this look to finish loading before saving.";
    else
        return true;
    return false;
}
void watch() {
    fit = {};
    fit.doll = g_doll.h;
    fit.actor = g_doll.ptr;
    fit.owner = g_doll.owner;
    fit.generation = g_wd_gen;
    fit.load = g_load_over_gen;
    fit.opened = g_subj.since;
    fit.next = g_now + 0.55;
    fit.deadline = g_now + 8.0;
    // These are exactly the categories written by su_surprise_page(3).
    // Existing makeup, swimsuits and accessories are not part of this roll.
    const auto& kinds = wd_cur().kinds;
    for (int k : {0,1,2,3,4,5,8,9,29,10,11,12,15}) {
        const auto found = kinds.find(k);
        if (found == kinds.end()) continue;
        if (k == 15) {
            const auto old = g_sup.saved.kinds.find(k);
            if (old != g_sup.saved.kinds.end() && old->second == found->second) continue;
        }
        for (const auto& pick : found->second) if (pick.h) fit.picks.push_back(pick.h);
    }
}
bool ready(bool keeping = false) {
    if (settling()) {
        if (fit.complete == 2) fit.deadline = g_now + 8.0;
        fit.complete = fit.shown = 0;
        return false;
    }
    // No reads while admiring a finished look. Re-check on the Keep
    // press itself in case streaming replaced a garment in the meantime.
    if (keeping && fit.complete != 2) return false;
    if (!keeping && fit.complete == 2) return true;
    if ((!keeping && g_now < fit.next) || !in_owner_script(fit.owner)) return false;
    if (keeping) fit.deadline = g_now + 8.0;
    fit.next = g_now + 0.30;
    fit.shown = 0;
    fit.hollow = false;
    if (!fit.actor || cc_pose_target() != fit.actor || !exists(fit.doll)) {
        fit.complete = 0;
        return false;
    }
    const auto actual = capture(fit.doll);
    // A fully populated stock Lucia outfit can still have all four body
    // slots missing. Do not accept it as a good fit or try to dress the
    // real character. Custom body models use different components.
    if (g_cc_who == PERSCHAR_LUCIA && !g_cfg.enabled && !g_subj.cross &&
        !g_doll.look && !body_preset::saved.body && actual.size() >= 16) {
        const auto body = story_body::inspect(actual);
        fit.hollow = !body.f.h && !body.h.h && !body.u.h && !body.l.h;
    }
    for (const auto h : fit.picks) if (vv_wardrobe::equipped(actual,h)) ++fit.shown;
    // A calm load step only means the request ended. Two reads of every
    // requested kit must agree before Keep becomes an available action.
    if (fit.hollow || fit.picks.empty() || fit.shown != fit.picks.size()) fit.complete = 0;
    else if (!keeping) ++fit.complete;
    return fit.complete == 2;
}
bool expired() {
    if (fit.complete == 2 || g_now < fit.deadline) return false;
    logf("vice clothes: incomplete preview (%u/%zu), cancelling",fit.shown,fit.picks.size());
    su_prev_back("incomplete random outfit");
    g_cc_note = fit.hollow ? "Body missing. Close the editor and let Lucia load before trying again."
                          : "This outfit didn't finish fitting. Try Surprise me again.";
    return true;
}
void begin() {
    end_visit();
    if (!on_rack() || g_load_screen || !g_ccam_doll_auto ||
        (g_cc_who != PERSCHAR_LUCIA && g_cc_who != PERSCHAR_JASON) || g_cc_who != g_who_played) {
        g_cc_note = "Open Clothes on Lucia or Jason and choose Surprise me.";
        return;
    }
    visit = {g_cc_who, g_wd_sel[clothes], -1, g_now + 18.0};
    tb_stop("random outfit");
    logf("vice clothes: requested outfit preview for %08X", unsigned(visit.who));
}
bool press(const CcRow& r) {
    if (kept.index >= 0) {
        if (row(r) && still_here(g_cc.sel)) {
            g_cc_note = kept_note;
            return true;
        }
        end_visit();
    }
    if (visit.who) {
        if (row(r)) return true; // opening A/Enter cannot accept or roll a second time
        visit = {};
    }
    if (!active() || !row(r)) return false;
    if (!same()) {
        su_prev_back("outfit owner or page changed");
        return true;
    }
    if (expired()) return true;
    if (!ready(true)) {
        g_cc_note = "Trying on an outfit. Wait for Keep, or move away to cancel.";
        return true;
    }
    g_sup.on = false;
    g_sup.piece = g_sup.sel = -1;
    cc_touch();
    g_wd_changed_in_subj = true;
    kept = {g_cc.sel, g_wd_sel[clothes], g_cc_who, g_wd_gen, g_load_over_gen, g_wear_cross};
    g_cc_note = kept_note;
    logf("vice clothes: accepted outfit preview");
    return true;
}
bool show(CcView& v) {
    if (kept.index >= 0) {
        if (still_here(v.sel) && v.sel < int(v.rows.size()) && row(v.rows[v.sel])) {
            auto& card = v.rows[v.sel];
            card.text = "Outfit kept";
            card.value = "Wearing";
            v.enter = "Kept";
            return true;
        }
        end_visit();
    }
    if (!visit.who && !active()) return false;
    const bool queued = visit.who != 0;
    if (!on_rack() || g_load_screen || !g_cc.search.empty() || g_cc.cmp ||
        (queued && (visit.who != g_cc_who || visit.who != g_who_played ||
                    visit.kind != g_wd_sel[clothes] || g_sup.on)) ||
        (!queued && !same())) {
        visit = {};
        if (active()) su_prev_back("left random outfit");
        return false;
    }
    if (!queued && expired()) return false;
    if (queued && g_now >= visit.until) {
        visit = {};
        g_cc_note = "The preview isn't ready. Try Clothes again in a moment.";
        logf("vice clothes: outfit preview timed out without changing clothes");
        return false;
    }
    int i = 0;
    while (i < int(v.rows.size()) && !row(v.rows[i])) ++i;
    if (i == int(v.rows.size())) {
        if (active()) su_prev_back("outfit row unavailable");
        return queued; // the rack may still be populating
    }
    if (queued && visit.row == -1) {
        g_cc.sel = v.sel = visit.row = i;
        g_cc.top = 0;
        g_su_reselect = false;
    }
    if (v.sel != i) {
        visit = {};
        if (active()) su_prev_back("moved off random outfit");
        return false;
    }
    auto& card = v.rows[i];
    if (queued) {
        card.text = "Finding an outfit";
        card.value = "Preview";
        if (settling() || g_doll.who != visit.who ||
            !g_doll.ptr || g_doll.model || g_subj.real_who != visit.who ||
            !g_wd_slots_done || !wd_kits_ready() || !wd_body_sex()) return true;
        visit = {};
        const auto before = wd_cur();
        const bool feminine = g_cc_who == PERSCHAR_LUCIA && wd_body_sex() == 1;
        if (!su_surprise_page(clothes, feminine)) return false;
        g_sup.saved = before;
        g_sup.originalHair = wd_worn_choice(g_sup.saved,31);
        g_sup.originalHat = wd_worn_choice(g_sup.saved,17);
        g_sup.pe = g_sup.pe_dirty = false;
        g_sup.owner = g_cc_who;
        g_sup.cross = g_wear_cross;
        g_sup.page = g_cc.page;
        g_sup.arg = g_wd_sel[clothes];
        g_sup.sel = i;
        g_sup.subj_changed = g_wd_changed_in_subj;
        g_sup.uncovered.clear();
        g_sup.cover_worn = 0;
        g_sup.piece = preview;
        g_sup.on = true;
        ++g_wd_gen;
        watch();
        g_cc_note = "Trying on an outfit. Wait for Keep, or move away to cancel.";
        logf("vice clothes: previewing %s outfit, waiting for confirmation", feminine ? "Lucia" : "story");
    }
    if (!ready()) {
        card.text = fit.hollow ? "Waiting for Lucia" : "Checking the fit";
        card.value = std::to_string(fit.shown) + "/" + std::to_string(fit.picks.size()) + " pieces";
        v.enter = "Wait";
        return true;
    }
    if (g_cc_note.rfind("Trying on ",0) == 0)
        g_cc_note = "Trying on this look. Keep it or move away to cancel.";
    card.text = "Keep this outfit";
    card.value = "Preview";
    v.enter = "Keep";
    return true;
}
} // namespace vv_outfit
