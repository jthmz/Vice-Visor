# SPDX-License-Identifier: GPL-3.0-or-later
# Dot-sourced by Build-ViceLifeWardrobe.ps1. All writes are to fresh staged files.
$utf8 = [Text.UTF8Encoding]::new($false)
$load = Join-Path $src 'ui1.inc'
if ((Get-FileHash -LiteralPath $load).Hash -ne '44C8336336E228FFF487FF7CE5F5B11A6F69C84BD8ABC953CDCCF6330C7FE48E') {
    throw 'Unexpected editor loading source.'
}
$code = [IO.File]::ReadAllText($load)
Update-WardrobeAnchor '    if (d.veiled || g_ol_kick || ol_busy())' @'
    // Modified 2026-12-14 by Vice Visor contributors (GPL-3.0-or-later).
    // Only Jason's alternate look consumes this request. Stock Jason leaves it
    // set, even if we switch back to Lucia. The colour sampler needs that bit,
    // so scope the wait here without changing the underlying look machinery.
    const bool stock = g_ol.loaded && g_ol.who == d.who && g_ol.st == OlState::Off && !g_ol.read_only;
    const bool awaiting_look = !g_pe.on && !d.model && d.who == PERSCHAR_JASON && g_ol_kick && !stock;
    if (d.veiled || awaiting_look || ol_busy())
'@
Update-WardrobeAnchor 'struct SuLoad {' @'
struct SuLoad {
    bool timed_out = false;
    uint32_t target = 0;
    uint64_t model = 0;
'@
Update-WardrobeAnchor '    if (!L.on) {' @'
    // A quick character change can skip the idle frame. Reset its name,
    // readiness and deadline together, never just the visible progress.
    const auto target = g_doll.want_who ? g_doll.want_who : g_doll.who;
    if (st == 1 && (L.target != target || L.model != g_doll.model))
        L = SuLoad{};
    if (L.timed_out) {
        if (st != 1)
            L = SuLoad{};
        return; // don't immediately restart another 20 seconds for the same request
    }
    if (!L.on) {
        L.target = target;
        L.model = g_doll.model;
'@
Update-WardrobeAnchor '    L.step = std::max(L.step, st);' @'
    // A previously ready preview can go back to dressing during settling.
    L.step = st;
'@
Update-WardrobeAnchor '    if (g_now - L.t0 > 20.0) {' @'
    if (g_now - L.t0 > 20.0) {
        g_cc_note = "Preview took too long. Close the editor and try again.";
'@
Update-WardrobeAnchor '        logf("ui1: loading %s still at step %d (now %d) after 20 s - the curtain lifts anyway", L.who.c_str(), L.step, st);' @'
        logf("ui1: loading %s still at step %d after 20 s (veil=%d kick=%d busy=%d) - releasing curtain",
             L.who.c_str(), st, int(g_doll.veiled), int(g_ol_kick), int(ol_busy()));
'@
Update-WardrobeAnchor '        L = SuLoad{};
        return;
    }
    v.load = L.step;' @'
        L.on = false;
        L.timed_out = true;
        return;
    }
    v.load = L.step;
'@
Update-WardrobeAnchor 'Story character, in the clothes he wears in the game' 'Your current outfit'
Update-WardrobeAnchor 'Story character, in the clothes she wears in the game' 'Your current outfit'
Update-WardrobeAnchor 'A person of the world - what you change stays on them in the world' 'Changes stay with this person'
Update-WardrobeAnchor 'the steps only go forward while one character loads' 'show the current state, including a retry'
[IO.File]::WriteAllText($load, $code, $utf8)
# Exercise the real, patched functions in a tiny model of the host.
$end = $code.IndexOf('// ---- the Character page', [StringComparison]::Ordinal)
if ($end -lt 0) { throw 'No end marker for editor loading checks.' }
[IO.File]::WriteAllText((Join-Path $tools 'editor_load_under_test.inc'), $code.Substring(0, $end), $utf8)

$shop = Join-Path $src 'shopui.inc'
$code = [IO.File]::ReadAllText($shop)
$startCard = $code.IndexOf('            const float mx = (PW + W) / 2.f, cw = 620 * s', [StringComparison]::Ordinal)
if ($startCard -lt 0) { throw 'Editor loading card not found.' }
$endCard = $code.IndexOf('            if (layered)', $startCard, [StringComparison]::Ordinal)
if ($endCard -lt 0 -or !$code.Substring($startCard, $endCard - $startCard).Contains('LOADING INTO THE EDITOR')) {
    throw 'Unexpected loading panel layout.'
}
Update-WardrobeAnchor ($code.Substring($startCard, $endCard - $startCard)) @'
            // Modified 2026-12-14 by Vice Visor contributors (GPL-3.0-or-later).
            #include "vice_life_load_card.inc"

'@
[IO.File]::WriteAllText($shop, $code, $utf8)

$code = [IO.File]::ReadAllText($wear)
Update-WardrobeAnchor 'void wd_build(CcView& v, int page)' @'
namespace vv_fitting { void control(CcView&); }
void wd_build(CcView& v, int page)
'@
Update-WardrobeAnchor '    g_wd_strip_kinds.clear();' @'
    if (page >= 0 && page <= 4) vv_fitting::control(v);
    g_wd_strip_kinds.clear();
'@
[IO.File]::WriteAllText($wear, $code, $utf8)
$code = [IO.File]::ReadAllText($creator)
Update-WardrobeAnchor 'void cc_cam_tick()  // open: every tick the point the camera circles follows the character' @'
namespace vv_fitting { void steady(uintptr_t, int, int, float, float*, float&); }
void cc_cam_tick()  // open: every tick the point the camera circles follows the character
'@
Update-WardrobeAnchor '        const float raw_tall = std::clamp((hd[2] - pel[2]) / 0.64f, 1.f, 1.6f);' @'
        float raw_tall = std::clamp((hd[2] - pel[2]) / 0.64f, 1.f, 1.6f);
        vv_fitting::steady(pp, g_ccam.view, g_ccam.low, g_ccam.dist, raw, raw_tall);
'@
Update-WardrobeAnchor 'void su_surprise_wd(int page)' @'
#include "vice_life_fitting.inc"
void su_surprise_wd(int page)
'@
Update-WardrobeAnchor '    if (!su_surprise_page(page))
        return;' @'
    if (!su_surprise_page(page))
        return;
    vv_fitting::rolled(page);
'@
Update-WardrobeAnchor '        su_outfit_rows(v,body,who);' @'
        vv_fitting::control(v);
        su_outfit_rows(v,body,who);
'@
Update-WardrobeAnchor '    tk_lap("editor: the stand-in");' @'
    vv_fitting::tick();
    tk_lap("editor: the stand-in");
'@
Update-WardrobeAnchor '    case A_FREEZE_POSE:' @'
    case A_FREEZE_POSE:
        if (r.arg == 1) {
            if (vv_fitting::wardrobe()) vv_fitting::toggle();
            break;
        }
'@
Update-WardrobeAnchor 'void cc_press(const CcRow& r, int chip)
{' @'
void cc_press(const CcRow& r, int chip)
{
    if (!vv_fitting::allow(r)) return;
'@
# Only the Vice Life button changes the clothing weights. Leave the original
# page action and whole-character randomizer on their original distributions.
Update-WardrobeAnchor 'bool su_surprise_page(int page)' 'bool su_surprise_page(int page, bool feminine = false)'
Update-WardrobeAnchor 'const int full = su_chance(sex == 1 ? 0.25f : 0.06f) ? su_pick_kind({{8, 3.f}, {9, 1.f}, {29, 1.f}}) : -1;' @'
const int full = feminine ? (su_chance(0.48f) ? su_pick_kind({{8, 5.f}, {29, 1.f}}) : -1)
                                  : su_chance(sex == 1 ? 0.25f : 0.06f) ? su_pick_kind({{8, 3.f}, {9, 1.f}, {29, 1.f}}) : -1;
'@
Update-WardrobeAnchor 'const int bot = sex == 1 ? su_pick_kind({{10, 1.8f}, {11, 1.2f}, {12, 1.f}})' @'
const int bot = feminine ? su_pick_kind({{10, 0.5f}, {11, 1.5f}, {12, 4.f}})
                                 : sex == 1 ? su_pick_kind({{10, 1.8f}, {11, 1.2f}, {12, 1.f}})
'@
Update-WardrobeAnchor '    if (same)
        wd_cur() = g_sup.saved;' @'
    const bool random_preview = g_sup.piece == -2;
    if (same)
        wd_cur() = g_sup.saved;
'@
Update-WardrobeAnchor '        if (!g_pe.on) wd_cancel_preview();
        cc_touch();' @'
        if (!g_pe.on) wd_cancel_preview();
        if (!random_preview) cc_touch();
'@
Update-WardrobeAnchor 'void cc_publish()' @'
#include "vice_life_random_outfit.inc"
void cc_publish()
'@
Update-WardrobeAnchor '    su_open_on_worn(v);' @'
    if (!vv_outfit::active()) su_open_on_worn(v);
    const bool outfit_card = vv_outfit::show(v);
'@
Update-WardrobeAnchor '    tb_tick(v);' '    if (!outfit_card) tb_tick(v);'
Update-WardrobeAnchor '        su_prev_tick(v);' '        if (!outfit_card) su_prev_tick(v);'
Update-WardrobeAnchor '    if (su_prev_press(r))' '    if (vv_outfit::press(r) || su_prev_press(r))'
Update-WardrobeAnchor '        su_prev_back("the editor closed");
        g_pe.leave();' @'
        vv_outfit::visit = {};
        vv_fitting::close();
        su_prev_back("the editor closed");
        g_pe.leave();
'@
Update-WardrobeAnchor 'void cc_toggle()' @'
#include "vice_life_clothes.inc"
void cc_toggle(bool clothes = false, bool random_outfit = false)
'@
Update-WardrobeAnchor '    g_cc.open = !g_cc.open;' @'
    g_cc.open = !g_cc.open;
    vv_clothes::tick(g_cc.open, ch_hold() || g_story_editor_hide, GetTickCount64());
'@
Update-WardrobeAnchor '    cc_doll_tick();' @'
    cc_doll_tick();
    vv_clothes::tick(g_cc.open, ch_hold() || g_story_editor_hide, GetTickCount64());
'@
Update-WardrobeAnchor '    if (!g_cc.open && bs_editor_wait())
        return;' @'
    // A body swap can defer the normal open. Preserve only that visit's
    // destination until Modmee calls cc_toggle() again after the handoff.
    static bool after_swap = false;
    if (!g_cc.open && bs_editor_wait()) {
        after_swap |= clothes;
        return;
    }
    clothes |= std::exchange(after_swap, false);
'@
Update-WardrobeAnchor '        cc_ui_start();' @'
        if (clothes)
            vv_clothes::select_page();
        if (random_outfit)
            vv_outfit::begin();
        cc_ui_start();
'@
Update-WardrobeAnchor '    if ((f5 && front) || pad_toggle)
        cc_toggle();' @'
    // A previous close may need one more tick to release the controller.
    bool random_outfit = false;
    const bool clothes = vv_clothes::take_for_editor(random_outfit, front && !g_cc.open,
                                                     g_cc_release.pending, GetTickCount64());
    if ((f5 && front) || pad_toggle || clothes) {
        if (clothes)
            kent.was = true; // Enter selected Clothes in F10. Don't equip a piece with it.
        const bool roll = clothes && random_outfit && !g_bs_on && !bs_native_switching() &&
            !g_su_surp.on && !g_lc.on && !g_pe.on && !g_sup.on && !g_subj.on;
        cc_toggle(clothes, roll);
    }
'@
Update-WardrobeAnchor '    cc_pad_stop();' @'
    vv_clothes::stop();
    vv_fitting::close();
    cc_pad_stop();
'@
[IO.File]::WriteAllText($creator, $code, $utf8)
