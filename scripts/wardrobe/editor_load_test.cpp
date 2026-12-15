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

constexpr int P_WD = -6, WD_NPAGES = 2;
struct WDPage { const char* tab; };
constexpr WDPage WD_PAGES[]{{"Other"}, {"Clothes"}};
namespace cpad { constexpr int A = 4; }
struct { int was = 4, mute = 0; double used = 0, a_at = 1; } g_cpad;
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

    // The controller confirm is consumed once and never equips a new item.
    bool random = true;
    assert(!vv_clothes::take(random) && !random);
    auto name = L"Local\\ViceVisor.Clothes.v1." + std::to_wstring(GetCurrentProcessId());
    HANDLE sender = OpenEventW(EVENT_MODIFY_STATE, FALSE, name.c_str());
    assert(sender && SetEvent(sender));
    CloseHandle(sender);
    assert(vv_clothes::take(random) && !random && !vv_clothes::take(random));
    auto roll = L"Local\\ViceVisor.RandomOutfit.v1." + std::to_wstring(GetCurrentProcessId());
    HANDLE random_sender = OpenEventW(EVENT_MODIFY_STATE, FALSE, roll.c_str());
    assert(random_sender && SetEvent(random_sender));
    assert(vv_clothes::take(random) && random && !vv_clothes::take(random));
    sender = OpenEventW(EVENT_MODIFY_STATE, FALSE, name.c_str());
    assert(sender && SetEvent(sender) && SetEvent(random_sender));
    assert(vv_clothes::take(random) && !random && !vv_clothes::take(random));
    // A release spanning two polls keeps one request, including its type.
    assert(SetEvent(random_sender));
    assert(!vv_clothes::take_for_editor(random, true, true, 100) && !random);
    assert(!vv_clothes::take_for_editor(random, true, true, 120));
    assert(vv_clothes::take_for_editor(random, true, false, 140) && random);
    assert(!vv_clothes::take_for_editor(random, true, false, 141) && !random);
    assert(SetEvent(sender));
    assert(!vv_clothes::take_for_editor(random, true, true, 200));
    assert(!vv_clothes::take_for_editor(random, true, false, 450)); // expired
    assert(SetEvent(random_sender));
    assert(!vv_clothes::take_for_editor(random, true, true, 500));
    assert(!vv_clothes::take_for_editor(random, false, false, 520)); // no focus
    assert(!vv_clothes::take_for_editor(random, true, false, 530));
    assert(SetEvent(sender));
    assert(vv_clothes::take_for_editor(random, true, false, 540) && !random);
    CloseHandle(random_sender);
    CloseHandle(sender);
    g_cc.search = "old";
    vv_clothes::select_page();
    assert(g_cc.page == P_WD - 1 && g_cc.search.empty() && g_su_reselect);
    assert(g_cpad.mute == cpad::A && g_cpad.a_at < 0);
    // Exercise the real auto-reset handshake with the same access as the
    // runner. A slow return stays gated. A stale hidden flag cannot lock play.
    auto pid = std::to_wstring(GetCurrentProcessId());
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
    assert(!OpenEventW(EVENT_MODIFY_STATE, FALSE, name.c_str()));
    assert(!OpenEventW(EVENT_MODIFY_STATE, FALSE, roll.c_str()));
    puts("Studio editor: load, switch, settle, timeout and Clothes shortcut checks passed.");
}
