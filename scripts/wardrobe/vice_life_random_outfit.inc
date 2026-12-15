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
double confirm_after = 0;
bool active() { return g_sup.on && g_sup.piece == preview; }
bool row(const CcRow& r) { return r.act == A_SURPRISE_WD && r.arg == clothes; }
bool on_rack() { return g_cc.open && g_cc.page == P_WD - clothes && !g_pe.on && !g_npc_browse; }
bool same() {
    return on_rack() && g_sup.owner == g_cc_who && g_sup.owner == g_who_played &&
        g_sup.cross == g_wear_cross && g_sup.arg == g_wd_sel[clothes];
}
void begin() {
    visit = {};
    if (!on_rack() || !g_ccam_doll_auto ||
        (g_cc_who != PERSCHAR_LUCIA && g_cc_who != PERSCHAR_JASON) || g_cc_who != g_who_played) {
        g_cc_note = "Open Clothes on Lucia or Jason and choose Surprise me.";
        return;
    }
    visit = {g_cc_who, g_wd_sel[clothes], -1, g_now + 18.0};
    tb_stop("random outfit");
    logf("vice clothes: requested outfit preview for %08X", unsigned(visit.who));
}
bool press(const CcRow& r) {
    if (visit.who) {
        if (row(r)) return true; // opening A/Enter cannot accept or roll a second time
        visit = {};
    }
    if (!active() || !row(r)) return false;
    if (!same()) {
        su_prev_back("outfit owner or page changed");
        return true;
    }
    if (g_now < confirm_after || su_load_step() != 4 || !subj_pieces_ready() ||
        g_doll.who != g_sup.owner || !g_doll.ptr) {
        g_cc_note = "Trying on an outfit. Wait for the clothes to finish loading.";
        return true;
    }
    g_sup.on = false;
    g_sup.piece = g_sup.sel = -1;
    cc_touch();
    g_wd_changed_in_subj = true;
    g_cc_note = "Outfit kept. Undo restores the last look.";
    logf("vice clothes: accepted outfit preview");
    return true;
}
bool show(CcView& v) {
    if (!visit.who && !active()) return false;
    const bool queued = visit.who != 0;
    if (!on_rack() || !g_cc.search.empty() || g_cc.cmp ||
        (queued && (visit.who != g_cc_who || visit.who != g_who_played ||
                    visit.kind != g_wd_sel[clothes] || g_sup.on)) ||
        (!queued && !same())) {
        visit = {};
        if (active()) su_prev_back("left random outfit");
        return false;
    }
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
        if (g_sul.on || su_load_step() != 4 || !subj_pieces_ready() || g_doll.who != visit.who ||
            !g_doll.ptr || g_doll.model || g_subj.real_who != visit.who ||
            !g_wd_slots_done || !wd_kits_ready() || !wd_body_sex() || tb_busy() ||
            g_su_surp.on || g_lc.on || su_look_busy(false)) return true;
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
        confirm_after = g_now + 0.55;
        g_cc_note = "Trying on a random outfit. Confirm to keep it or move away to cancel.";
        logf("vice clothes: previewing %s outfit, waiting for confirmation", feminine ? "Lucia" : "story");
    }
    card.text = "Keep this outfit";
    card.value = "Preview";
    v.enter = "Keep";
    return true;
}
} // namespace vv_outfit
