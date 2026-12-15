// SPDX-License-Identifier: GPL-3.0-or-later
// Minimal inputs for Modmee's staged su_load_step and su_load_fill. No game.
#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <windows.h>
#include <algorithm>
#include <cassert>
#include <cstdint>
#include <cstdio>
#include <string>
#include <string_view>
#include <vector>

void logf(const char*, ...) {}
constexpr uint32_t PERSCHAR_JASON = 2, lucia = 1;
struct CcDoll {
    enum { Off, Ask, Wait, Setup, On, Gone } st = On;
    bool want = true, veiled = false;
    uint32_t who = PERSCHAR_JASON, want_who = PERSCHAR_JASON;
    uint64_t model = 0;
    int mir = 0, ptr = 1;
} g_doll;
struct OlState {
    enum { Off, On, Working } st = Off;
    bool loaded = true, read_only = false;
    uint32_t who = PERSCHAR_JASON;
    struct Part { unsigned h; };
    std::vector<Part> settled;
} g_ol;
struct Person { bool on = false, base_ok = true; int look_apply = 0; } g_pe;
struct View { bool open = true; int page = 0, sel = 1, top = 1; std::string search; } g_cc;
struct CcView { int load = 0, load_slot = 0, load_ms = 0; std::string load_who, load_how; };
struct { std::string label; } g_npc;
std::string g_cc_note;
bool g_ol_kick = true, dressing = false;
bool wd_copy_asking() { return dressing; }
bool ol_busy() { return g_ol.st == OlState::Working; }
int g_wd_gen = 0, g_wd_copy_gen = 0;
double g_now = 1;
#include "editor_load_under_test.inc"

constexpr int P_BODY = -1, P_FACE = -3, P_SAVED = -5, P_WD = -7, P_OUTFITS = -21, WD_NPAGES = 5;
struct WDPage { const char* tab; };
// Deliberately shuffled to catch accidentally hardcoded wardrobe tab indices.
constexpr WDPage WD_PAGES[]{{"Tattoos"}, {"Clothes"}, {"Makeup and nails"},
                            {"Jewellery and accessories"}, {"Hair and beard"}};
int g_wd_sel[WD_NPAGES] = {38, 9, 36, 18, 32};
int g_focus_slot = 7;
namespace cpad { constexpr int A = 4; }
struct { int was = 4, mute = 0; double used = 0, a_at = 1; } g_cpad;
struct CcPadHit { bool a = true, a_down = true, b = true; };
struct CcKey { bool was = false; };
bool g_su_reselect = false;
#include "vice_life_clothes.inc"

CcView frame(double now)
{
    g_now = now;
    CcView v;
    su_load_fill(v);
    return v;
}

int main()
{
    // The real stall: a fresh Jason with no look file, then a return to Lucia.
    g_doll.st = CcDoll::Ask;
    assert(frame(1).load_who == "Jason");
    g_doll.st = CcDoll::On;
    g_ol.loaded = false;
    assert(frame(1.1).load == 3);
    g_ol.loaded = true;
    assert(frame(1.2).load == 4);
    assert(frame(1.4).load == 4 && frame(1.6).load == 0);
    assert(g_ol_kick); // skin sampling still owns this bit
    g_doll.who = g_doll.want_who = lucia;
    assert(su_load_step() == 4);
    g_doll.veiled = true;
    assert(su_load_step() == 3);
    g_doll.veiled = false;
    g_doll.mir = 1;
    assert(su_load_step() == 2);
    g_doll.mir = 0;
    dressing = true;
    assert(su_load_step() == 2);
    dressing = false;
    ++g_wd_gen;
    assert(su_load_step() == 2);
    ++g_wd_copy_gen;
    g_pe.on = true;
    g_pe.base_ok = false;
    assert(su_load_step() == 3);
    g_pe.base_ok = true;
    assert(su_load_step() == 4);
    g_pe.on = false;

    // Only a known, matching stock look can ignore the request for Jason.
    g_doll.who = g_doll.want_who = PERSCHAR_JASON;
    g_ol.who = lucia;
    assert(su_load_step() == 3);
    g_ol.who = PERSCHAR_JASON;
    g_ol.read_only = true;
    assert(su_load_step() == 3);
    g_ol.read_only = false;
    g_ol.st = OlState::On;
    assert(su_load_step() == 3);
    g_ol_kick = false;
    g_ol.settled = {{1}};
    assert(su_load_step() == 3);
    g_ol.settled.clear();
    assert(su_load_step() == 4);
    g_ol.st = OlState::Working;
    assert(su_load_step() == 3);
    g_ol.st = OlState::Off;

    // A target switch restarts the label and settle period. A late outfit
    // change must cancel the first readiness measurement.
    g_doll.st = CcDoll::Wait;
    assert(frame(2).load_who == "Jason");
    g_doll.want_who = lucia;
    assert(frame(6).load_who == "Lucia" && frame(6).load_ms == 0);
    g_doll.st = CcDoll::On;
    g_doll.who = lucia;
    assert(frame(6.1).load == 4);
    dressing = true;
    assert(frame(6.2).load == 2);
    dressing = false;
    assert(frame(6.6).load == 4);
    assert(frame(7).load == 0);
    g_doll.st = CcDoll::Wait;
    assert(frame(8).load == 1);
    assert(frame(29).load == 0 && frame(30).load == 0 && !g_cc_note.empty());
    g_cc.open = false;
    assert(frame(31).load == 0);
    g_cc.open = true;
    assert(frame(32).load == 1);

    // Match the runner's public event names independently of the route table.
    using vv_clothes::Page;
    const auto pid = std::to_wstring(GetCurrentProcessId());
    auto open = [&](const wchar_t* section) {
        const auto name = L"Local\\ViceVisor." + std::wstring(section) + L".v1." + pid;
        return OpenEventW(EVENT_MODIFY_STATE, FALSE, name.c_str());
    };
    auto send = [&](const wchar_t* section) {
        HANDLE sender = open(section);
        assert(sender && SetEvent(sender));
        CloseHandle(sender);
    };
    assert(vv_clothes::take() == Page::none);
    const struct { const wchar_t* section; Page page; int tab, category; } visits[] = {
        {L"Face", Page::face, P_FACE, -1}, {L"Body", Page::body, P_BODY, -1},
        {L"Clothes", Page::clothes, P_WD - 1, 9}, {L"Hair", Page::hair, P_WD - 4, 31},
        {L"Nails", Page::nails, P_WD - 2, 37}, {L"Makeup", Page::makeup, P_WD - 2, 36},
        {L"Accessories", Page::accessories, P_WD - 3, 18}, {L"Saved", Page::saved, P_SAVED, -1},
        {L"Outfits", Page::outfits, P_OUTFITS, -1}, {L"RandomOutfit", Page::random, P_WD - 1, 9}
    };
    for (const auto& visit : visits) {
        send(visit.section);
        const auto page = vv_clothes::take();
        assert(page == visit.page && vv_clothes::take() == Page::none);
        g_cc.search = "old";
        g_cc.sel = g_cc.top = 12;
        g_cpad.mute = 0;
        g_cpad.a_at = 1;
        vv_clothes::select_page(page);
        assert(g_cc.page == visit.tab && g_cc.search.empty() && g_cc.sel == 0 && g_cc.top == 0);
        assert(g_cpad.mute == cpad::A && g_cpad.a_at < 0);
        assert(g_su_reselect == (visit.category >= 0));
        if (visit.category >= 0) assert(g_wd_sel[P_WD - visit.tab] == visit.category);
        if (page == Page::saved) assert(g_focus_slot == 0);
        const bool outfit = page == Page::clothes || page == Page::accessories ||
                            page == Page::random || page == Page::outfits;
        assert(vv_clothes::save_page(visit.tab) == (outfit ? Page::outfits : Page::saved));
    }
    send(L"RandomOutfit");
    send(L"Clothes");
    send(L"Face");
    assert(vv_clothes::take() == Page::clothes && vv_clothes::take() == Page::none);
    // A release spanning two polls keeps one request, including its type.
    using vv_clothes::take_for_editor;
    send(L"RandomOutfit");
    assert(take_for_editor(true, true, 100) == Page::none);
    assert(take_for_editor(true, true, 120) == Page::none);
    assert(take_for_editor(true, false, 140) == Page::random);
    assert(take_for_editor(true, false, 141) == Page::none);
    send(L"Clothes");
    assert(take_for_editor(true, true, 200) == Page::none);
    assert(take_for_editor(true, false, 450) == Page::none); // expired
    send(L"Hair");
    assert(take_for_editor(true, true, 500) == Page::none);
    send(L"Nails");
    assert(take_for_editor(false, false, 520) == Page::none); // no focus
    assert(take_for_editor(true, false, 530) == Page::none);
    send(L"Saved");
    assert(take_for_editor(true, false, 540) == Page::saved);
    send(L"Body");
    assert(take_for_editor(true, true, 550) == Page::none);
    send(L"Makeup");
    assert(take_for_editor(true, false, 560) == Page::makeup);
    // A poll arriving late must not confirm the focused Save row. Back
    // still works immediately and fresh presses work after the handoff.
    CcPadHit hit;
    CcKey enter;
    g_cpad.mute = 0;
    vv_clothes::opening_until = 600 + vv_clothes::handoff_ms;
    vv_clothes::settle_confirm(hit, enter, 640);
    assert(!hit.a && !hit.a_down && hit.b && enter.was && g_cpad.mute == cpad::A);
    hit = {};
    enter = {};
    g_cpad.mute = 0;
    vv_clothes::settle_confirm(hit, enter, 850);
    assert(hit.a && hit.a_down && !enter.was && !g_cpad.mute);
    // Exercise the real auto-reset handshake with the same access as the
    // runner. A slow return stays gated. A stale hidden flag cannot lock play.
    HANDLE pulse = OpenEventW(SYNCHRONIZE, FALSE, (L"Local\\ViceVisor.Fitting.v1." + pid).c_str());
    HANDLE done = OpenEventW(SYNCHRONIZE, FALSE, (L"Local\\ViceVisor.FittingEnd.v1." + pid).c_str());
    assert(pulse && done);
    vv_clothes::tick(false, true, 10);
    assert(WaitForSingleObject(pulse, 0) == WAIT_TIMEOUT);
    vv_clothes::tick(true, false, 20);
    assert(WaitForSingleObject(pulse, 0) == WAIT_OBJECT_0);
    assert(WaitForSingleObject(pulse, 0) == WAIT_TIMEOUT);
    vv_clothes::tick(false, true, 200);
    vv_clothes::tick(false, true, 1200);
    assert(WaitForSingleObject(pulse, 0) == WAIT_OBJECT_0);
    assert(WaitForSingleObject(done, 0) == WAIT_TIMEOUT);
    vv_clothes::tick(false, true, 4700);
    assert(WaitForSingleObject(done, 0) == WAIT_OBJECT_0);
    vv_clothes::tick(false, true, 4800);
    assert(WaitForSingleObject(pulse, 0) == WAIT_TIMEOUT);
    assert(WaitForSingleObject(done, 0) == WAIT_TIMEOUT);
    vv_clothes::tick(true, false, 5000);
    vv_clothes::tick(false, false, 5010);
    assert(WaitForSingleObject(done, 0) == WAIT_OBJECT_0);
    assert(WaitForSingleObject(pulse, 0) == WAIT_TIMEOUT);
    vv_clothes::tick(true, false, 5100);
    vv_clothes::stop();
    assert(WaitForSingleObject(done, 0) == WAIT_OBJECT_0);
    assert(WaitForSingleObject(pulse, 0) == WAIT_TIMEOUT);
    CloseHandle(pulse);
    CloseHandle(done);
    for (const auto& visit : visits) assert(!open(visit.section));
    puts("Studio editor: load, switch, settle, timeout, creator pages and save targets passed.");
}
