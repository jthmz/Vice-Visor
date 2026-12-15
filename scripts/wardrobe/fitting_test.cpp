// SPDX-License-Identifier: GPL-3.0-or-later
// Run the actual wardrobe logic against a disposable stand-in. No game access.
#include <algorithm>
#include <atomic>
#include <cassert>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <limits>
#include <string>

constexpr int P_WD = -7, P_OUTFITS = -21, A_FREEZE_POSE = 907, A_SURPRISE_WD = 42;
constexpr uint32_t PERSCHAR_LUCIA = 1, PERSCHAR_JASON = 2;
struct CcView { std::string label; bool on = false; };
struct CcRow { int act = A_SURPRISE_WD, arg = 3; };
struct { bool open=true, cmp=false; int page=P_WD-3; } g_cc;
struct { bool held=true; float head=180.f; } g_ccam;
void cc_cam_turn(float delta, float pitch) {
    assert(pitch==0.f);
    g_ccam.head = std::remainder(g_ccam.head + delta, 360.f);
}
struct { bool on=false; } g_pe, g_sul;
struct { bool want=true; } g_doll;
bool g_npc_browse=false, g_load_screen=false, ready=true, busy=false, trying=false;
int step = 4;
double g_now = 0;
uint32_t g_cc_who=PERSCHAR_LUCIA;
uintptr_t current=100;
std::string g_cc_note;
void logf(const char*, ...) {}
void cc_row(CcView& v, int, const std::string& name, int act, int arg, const std::string&, bool on) {
    assert(act==A_FREEZE_POSE && arg==1);
    v.label=name; v.on=on;
}
uintptr_t cc_pose_target() { return current; }
int su_load_step() { return step; }
bool subj_pieces_ready() { return ready; }
bool tb_busy() { return busy; }
bool su_tryon_on() { return trying; }
namespace editor_pose {
    std::atomic<uintptr_t> active{0};
    uintptr_t actor=0;
    int starts=0, stops=0;
    bool supported=true;
    void stop() { ++stops; active.store(0); }
    bool start(uintptr_t target) {
        assert(target && target==current);
        ++starts;
        if (!supported) return false;
        actor=target;
        active=target+1;
        return true;
    }
}
#include "vice_life_fitting.inc"

int main() {
    using namespace vv_fitting;
    for (bool* gate : {&g_sul.on,&g_pe.on,&g_npc_browse,&g_load_screen,&g_cc.cmp}) {
        *gate=true; snap_angle(); *gate=false;
    }
    g_cc.page=123; snap_angle();
    g_cc.page=P_WD-3; g_ccam.held=false; snap_angle(); g_ccam.held=true;
    assert(g_ccam.head==180.f);
    g_ccam.head=std::numeric_limits<float>::quiet_NaN(); assert(!can_snap());
    g_ccam.head=180.f;
    // Live cloth and accessories keep following the animated body. Stabilize
    // the framing even through idle movement without capturing the skeleton.
    CcView v;
    control(v);
    assert(!v.on && v.label=="Hold still");
    float target[3]={2,3,4}, scale=1;
    for (int tab : {P_WD-3,P_WD-4,P_OUTFITS,P_WD,P_WD-1,P_WD-2,P_WD-3}) {
        g_cc.page=tab;
        tick();
        steady(current,1,0,2,target,scale);
        assert(target[2]==4 && scale==1 && visit.frame.actor==current);
        target[2]+=0.09f;
        scale=1.1f;
        g_now+=12.;
    }
    assert(!holds() && editor_pose::starts==0 && editor_pose::stops==0);
    toggle(); // Only an explicit Hold still may request a capture.
    for (bool* gate : {&g_sul.on,&g_pe.on,&g_npc_browse,&g_load_screen,&g_cc.cmp,&busy}) {
        *gate=true; tick(); *gate=false;
    }
    step=2; tick(); step=4;
    ready=false; tick(); ready=true;
    current=0; tick(); current=100;
    assert(editor_pose::starts==0);
    tick(); tick();
    assert(holds() && editor_pose::starts==1);
    trying=true;
    for (float angle : {90.f,0.f,-90.f,-180.f,90.f}) {
        snap_angle();
        assert(g_ccam.head==angle && holds() && trying && editor_pose::starts==1);
    }
    g_ccam.head=-38.f; snap_angle(); // recover the front from free orbit
    assert(g_ccam.head==180.f);
    trying=false;
    control(v);
    assert(v.on && v.label=="Resume movement");
    for(int tab=0;tab<=4;++tab) {
        g_cc.page=P_WD-tab; tick();
        assert(holds() && editor_pose::starts==1);
    }
    target[2]=4; scale=1;
    steady(current,1,0,2,target,scale);
    target[2]+=0.09f; scale=1.1f; step=2;
    steady(current,1,0,2,target,scale);
    assert(target[2]==4 && scale==1);
    // A missing head landmark shifts the vertical target by much more
    // than breathing. Bridge a transient only during a refit.
    target[2]=3.15f; scale=1.45f;
    steady(current,1,0,2,target,scale);
    assert(target[2]==4 && scale==1);
    step=4; g_now+=0.15; target[2]=3.35f;
    steady(current,1,0,2,target,scale);
    assert(target[2]==4);
    step=2; g_now+=0.31; target[2]=3.35f;
    steady(current,1,0,2,target,scale);
    assert(target[2]==3.35f && !visit.frame.actor); // bounded, no stale lock
    step=4; target[2]=4.1f;
    steady(current,1,0,1,target,scale);
    assert(target[2]==4.1f); // user zoom
    target[2]=4.25f;
    steady(current,2,1,1,target,scale);
    assert(target[2]==4.25f); // switch to feet
    target[2]=5; steady(current,2,1,1,target,scale);
    assert(target[2]==5); // genuine large move
    target[2]=5.1f; steady(current+1,2,1,1,target,scale);
    assert(target[2]==5.1f && !visit.frame.actor);
    g_cc.page=P_WD-3;
    // Keep the same pose through a clothing write. A skeleton replacement
    // releases it in the host. Reacquire only after the new fitting settles.
    step=2; tick(); assert(holds());
    editor_pose::stop();
    tick(); g_now+=1; tick(); assert(!holds());
    step=4; tick(); assert(holds() && editor_pose::starts==2);
    g_cc.page=P_OUTFITS; tick(); assert(holds());
    toggle(); tick(); assert(!holds());
    // Resume movement must not return to a bobbing camera or re-arm
    // automatic captures on the next idle animation.
    target[2]=4; scale=1;
    steady(current,1,0,2,target,scale);
    target[2]+=0.08f; scale=1.1f;
    steady(current,1,0,2,target,scale);
    assert(visit.frame.actor==current && target[2]==4 && scale==1);
    control(v); assert(v.label=="Hold still" && !v.on);
    g_cc.page=P_WD-4; tick(); g_now+=2; tick();
    assert(!holds() && editor_pose::starts==2);
    toggle(); tick(); assert(holds());
    g_cc.page=123; tick(); assert(!editor_pose::active);
    // A manual hold on the Face tab is never automatically released.
    editor_pose::start(current);
    const int stops=editor_pose::stops;
    g_cc.page=P_WD-3; tick(); g_cc.page=123; tick();
    assert(editor_pose::active && editor_pose::stops==stops);
    editor_pose::stop();
    g_cc.page=P_WD-3; tick();
    assert(holds());
    g_cc_who=PERSCHAR_JASON; current=200; tick();
    assert(holds() && editor_pose::actor==200);
    g_cc.page=P_OUTFITS; snap_angle(); assert(g_ccam.head==90.f);
    g_cc.page=P_WD-3;
    g_cc.open=false; tick(); assert(!editor_pose::active);
    g_cc.open=true;
    editor_pose::supported=false;
    const int before=editor_pose::starts;
    tick(); assert(editor_pose::starts==before && !visit.hold_requested);
    toggle();
    for(int i=0;i<20;++i){ tick(); g_now+=0.55; }
    assert(!holds() && editor_pose::starts==before+4);
    editor_pose::supported=true;
    toggle(); tick(); assert(holds());

    CcRow roll;
    assert(allow(roll));
    rolled(3);
    for(int i=0;i<4;++i) { assert(!allow(roll)); g_now+=0.09; }
    step=2; g_now+=0.6;
    assert(!allow(roll));
    assert(allow({A_SURPRISE_WD,2}) && allow({A_FREEZE_POSE,1}));
    step=4; assert(allow(roll));
    rolled(3);
    trying=true; assert(allow(roll)); // the separate try-on handles Keep
    trying=false; assert(!allow(roll));
    close();
    assert(!holds() && !editor_pose::active && allow(roll));
    // A skeleton that the host immediately drops must not be retried forever.
    const int unstable=editor_pose::starts;
    toggle();
    for (int i=0;i<10;++i) {
        tick(); g_now+=0.02; editor_pose::stop(); tick(); g_now+=0.6;
    }
    assert(!holds() && editor_pose::starts==unstable+4);
    toggle(); tick(); assert(holds());
    g_now+=0.6; tick(); assert(visit.retries==0);
    close();
    std::puts("PASS wardrobe live pose, steady camera, angles, opt-in hold, owner switch, loading, skeleton replacement, bounded retries and rapid rolls");
}
