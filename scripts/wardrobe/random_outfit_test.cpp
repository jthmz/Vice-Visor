// SPDX-License-Identifier: GPL-3.0-or-later
// Standalone C++17 fixture for the same preview logic included by Modmee.
// No editor DLL, game, saved character or filesystem access.
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <string>
#include <vector>

#define CHECK(expr) do { if (!(expr)) { \
    std::fprintf(stderr, "random_outfit_test.cpp line %d: %s\n", __LINE__, #expr); \
    std::exit(EXIT_FAILURE); \
} } while (false)

namespace {
constexpr uint32_t PERSCHAR_LUCIA = 1, PERSCHAR_JASON = 2;
constexpr int P_WD = -6, A_SURPRISE_WD = 42;
struct CcRow { int act, arg; std::string text, value; };
struct CcView {
    // Include a random action for the wrong category above the clothes row.
    std::vector<CcRow> rows{{A_SURPRISE_WD, 0, "Hair", ""}, {0, 0, "Other", ""},
                            {A_SURPRISE_WD, 3, "Surprise me", "a random outfit"}};
    int sel = 0;
    std::string enter;
};
struct { bool open = true, cmp = false; int page = P_WD - 3, sel = 0, top = 4; std::string search; } g_cc;
struct { bool on = false; } g_pe, g_sul, g_su_surp, g_lc;
struct { uint32_t who = 0; uintptr_t ptr = 1; uint64_t model = 0; } g_doll;
struct { uint32_t real_who = 0; } g_subj;
struct WearSet { int outfit = 7; uint32_t hair = 11, hat = 22; } worn;
struct {
    bool on = false, pe = false, pe_dirty = false, cross = false, subj_changed = false;
    uint32_t owner = 0, originalHair = 0, originalHat = 0;
    int piece = -1, sel = -1, page = 0, arg = -1;
    WearSet saved;
    std::vector<int> uncovered;
    uint64_t cover_worn = 0;
} g_sup;
uint32_t g_cc_who, g_who_played;
bool g_npc_browse, g_ccam_doll_auto, g_wear_cross, g_su_reselect, g_wd_slots_done, g_wd_changed_in_subj;
int g_wd_sel[5]{}, g_wd_gen;
double g_now;
std::string g_cc_note;
struct {
    int step = 4, sex = 1, rolls = 0, saves = 0, returns = 0;
    bool pieces = true, kits = true, baking = false, busy = false, available = true, feminine = false;
} host;

void logf(const char*, ...) {}
void tb_stop(const char*) { host.baking = false; }
bool tb_busy() { return host.baking; }
bool su_look_busy(bool) { return host.busy; }
int su_load_step() { return host.step; }
bool subj_pieces_ready() { return host.pieces; }
bool wd_kits_ready() { return host.kits; }
int wd_body_sex() { return host.sex; }
WearSet& wd_cur() { return worn; }
uint32_t wd_worn_choice(const WearSet& w, int k) {
    CHECK(k == 31 || k == 17);
    return k == 31 ? w.hair : w.hat;
}
bool su_surprise_page(int page, bool feminine) {
    CHECK(page == 3);
    ++host.rolls;
    host.feminine = feminine;
    if (!host.available) return false;
    worn.outfit = 70;
    return true;
}
void cc_touch() { ++host.saves; } // scheduling an autosave is observable
void su_prev_back(const char*) {
    if (!g_sup.on) return;
    ++host.returns;
    // A switch must never put the previous owner's set on the new character.
    if (!g_pe.on && g_sup.owner == g_cc_who && g_sup.cross == g_wear_cross) {
        worn = g_sup.saved;
        g_wd_changed_in_subj = g_sup.subj_changed;
    }
    g_sup.on = false;
    g_sup.piece = g_sup.sel = -1;
}

#include "vice_life_random_outfit.inc"

CcView start(uint32_t who = PERSCHAR_LUCIA, int sex = 1) {
    g_cc = {};
    g_sup = {};
    g_doll = {};
    g_cc_who = g_who_played = g_subj.real_who = g_doll.who = who;
    g_sul.on = g_su_surp.on = g_lc.on = g_pe.on = false;
    g_npc_browse = g_wear_cross = g_wd_changed_in_subj = false;
    g_su_reselect = g_ccam_doll_auto = g_wd_slots_done = true;
    g_wd_gen = 10;
    g_wd_sel[3] = 5;
    g_now = 100;
    g_cc_note.clear();
    worn = {};
    host = {};
    host.sex = sex;
    vv_outfit::visit = {};
    vv_outfit::confirm_after = 0;
    vv_outfit::begin();
    return {};
}

void ready_and_keep() {
    auto v = start();
    auto waiting = [&] {
        CHECK(vv_outfit::show(v) && !vv_outfit::active());
        CHECK(v.sel == 2 && g_cc.sel == 2 && !g_su_reselect);
        CHECK(vv_outfit::press(v.rows[2]));
        CHECK(!host.rolls && !host.saves && worn.outfit == 7 && g_wd_gen == 10);
    };
    g_sul.on = true; waiting(); g_sul.on = false;
    host.step = 2; waiting(); host.step = 4;
    host.pieces = false; waiting(); host.pieces = true;
    g_doll.ptr = 0; waiting(); g_doll.ptr = 1;
    g_doll.who = PERSCHAR_JASON; waiting(); g_doll.who = PERSCHAR_LUCIA;
    g_wd_slots_done = false; waiting(); g_wd_slots_done = true;
    host.kits = false; waiting(); host.kits = true;
    host.sex = 0; waiting(); host.sex = 1;
    host.baking = true; waiting(); host.baking = false;
    host.busy = true; waiting(); host.busy = false;
    g_su_surp.on = true; waiting(); g_su_surp.on = false;
    g_lc.on = true; waiting(); g_lc.on = false;

    CHECK(vv_outfit::show(v) && vv_outfit::active());
    CHECK(host.rolls == 1 && host.feminine && worn.outfit == 70 && g_wd_gen == 11);
    CHECK(g_sup.saved.outfit == 7 && g_sup.originalHair == worn.hair && g_sup.originalHat == worn.hat);
    CHECK(v.enter == "Keep" && !g_wd_changed_in_subj && !host.saves);
    CHECK(vv_outfit::press(v.rows[2]) && vv_outfit::active()); // opening button
    g_now += 0.54;
    CHECK(vv_outfit::press(v.rows[2]) && vv_outfit::active());
    g_now += 1;
    host.step = 2;
    CHECK(vv_outfit::press(v.rows[2]) && vv_outfit::active());
    host.step = 4;
    host.pieces = false;
    CHECK(vv_outfit::press(v.rows[2]) && vv_outfit::active());
    host.pieces = true;
    CHECK(vv_outfit::show(v) && !host.saves && host.rolls == 1);
    CHECK(vv_outfit::press(v.rows[2]) && !vv_outfit::active());
    CHECK(host.saves == 1 && g_wd_changed_in_subj && g_sup.piece == -1);
    g_cc.open = false;
    CHECK(!vv_outfit::show(v));
    su_prev_back("editor closed");
    CHECK(worn.outfit == 70 && !host.returns && host.saves == 1 && host.rolls == 1);
}

void cancellation_and_timeout() {
    for (int reason = 0; reason < 6; ++reason) {
        auto v = start();
        CHECK(vv_outfit::show(v) && vv_outfit::active());
        switch (reason) {
            case 0: v.sel = 1; break;
            case 1: g_cc.open = false; break;
            case 2: g_cc.search = "boots"; break;
            case 3: ++g_wd_sel[3]; break;
            case 4: g_cc.page = P_WD - 2; break;
            case 5: v.rows.pop_back(); break;
        }
        CHECK(!vv_outfit::show(v) && !vv_outfit::active());
        CHECK(worn.outfit == 7 && host.returns == 1 && !host.saves && !g_wd_changed_in_subj);
    }
    auto v = start();
    host.step = 1;
    CHECK(vv_outfit::show(v));
    g_now += 18;
    CHECK(!vv_outfit::show(v));
    host.step = 4;
    CHECK(!vv_outfit::show(v) && !host.rolls && !host.saves && worn.outfit == 7);
    v = start();
    host.available = false;
    CHECK(!vv_outfit::show(v) && !vv_outfit::active());
    CHECK(host.rolls == 1 && !host.saves && g_wd_gen == 10 && worn.outfit == 7);
}

void ownership_and_style() {
    auto v = start(PERSCHAR_JASON, 2);
    CHECK(vv_outfit::show(v) && vv_outfit::active() && !host.feminine);
    CHECK(g_sup.owner == PERSCHAR_JASON);
    g_now += 1;
    CHECK(vv_outfit::press(v.rows[2]) && host.saves == 1 && worn.outfit == 70);

    // The styling preference applies to Lucia only, with a compatible body.
    v = start(PERSCHAR_LUCIA, 2);
    CHECK(vv_outfit::show(v) && !host.feminine);
    v = start(PERSCHAR_JASON, 1);
    CHECK(vv_outfit::show(v) && !host.feminine);
    g_cc_who = g_who_played = PERSCHAR_LUCIA;
    worn.outfit = 91;
    g_now += 1;
    CHECK(vv_outfit::press(v.rows[2]) && !vv_outfit::active());
    CHECK(!host.saves && host.returns == 1 && worn.outfit == 91);

    v = start();
    host.step = 1;
    CHECK(vv_outfit::show(v));
    g_who_played = PERSCHAR_JASON;
    CHECK(!vv_outfit::show(v));
    g_who_played = PERSCHAR_LUCIA;
    host.step = 4;
    CHECK(!vv_outfit::show(v) && !host.rolls && !host.saves);
    v = start(99, 1);
    CHECK(!vv_outfit::show(v) && !host.rolls);
}
} // namespace

int main() {
    ready_and_keep();
    cancellation_and_timeout();
    ownership_and_style();
    std::puts("Story outfit preview: readiness, confirmation, cancellation, timeout, ownership and styling passed.");
}
