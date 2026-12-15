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
# Use the same frame as rings and bracelets for Nails. A face close-up
# hides both hands. Manual framing and the auto-frame preference still win.
Update-WardrobeAnchor 'case 41: case 22: case 23: case 24: case 25:' 'case 41: case 22: case 23: case 24: case 25: case 37:'
Update-WardrobeAnchor 'case 35: case 36: case 37: case 39: case 40:' 'case 35: case 36: case 39: case 40:'
Update-WardrobeAnchor 'eyebrows, makeup, nails, piercings, grills: the face' 'eyebrows, makeup, piercings, grills: the face'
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
# Direct visits and the save shortcut land on the first actionable row.
# Keep Defaults available, away from the initial controller selection.
$outfitActions = @'
        cc_defaults_row(v);
        cc_row(v, 4, "An outfit is what the Clothes and the Jewellery and accessories pages show: save it once, put it on again any time, on anyone with the same body (a woman's or a man's).");
        cc_row(v, 0, "Save what " + who + " wears now as a new outfit", A_OUTFIT_NEW);
        cc_row(v, 0, "Surprise me", A_SURPRISE_WD, 3, "a random outfit");
        su_outfit_rows(v,body,who);
'@
Update-WardrobeAnchor $outfitActions @'
        cc_row(v, 0, "Save outfit", A_OUTFIT_NEW, 0, "Clothes + accessories");
        cc_row(v, 0, "Surprise me", A_SURPRISE_WD, 3, "Random outfit");
        vv_fitting::control(v);
        cc_defaults_row(v);
        su_outfit_rows(v,body,who);
'@
Update-WardrobeAnchor '"Save current character", A_SLOT_NEW, 0, "Give it a name"' '"Save current character", A_SLOT_NEW, 0, "New slot"'
Update-WardrobeAnchor '    v.can_undo = !g_pe.on && !g_cc_undo.empty();' @'
    if (n && (v.rows[v.sel].act == A_SLOT_NEW || v.rows[v.sel].act == A_OUTFIT_NEW))
        v.enter = "Save";
    v.can_undo = !g_pe.on && !g_cc_undo.empty();
'@
Update-WardrobeAnchor '    if (g_cc.page == P_SAVED) cc_start_name(n);' @'
    if (g_cc.page == P_SAVED) {
        cc_start_name(n);
        if (g_slot_edit.n == n)
            g_cc_note = "Character " + std::to_string(n) + " saved. Type a name or use Back to skip naming.";
    }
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
// A shortcut only focuses the stock save action. A temporary try-on must
// be accepted or discarded before the player can store the look.
bool vv_save_ready()
{
    if (g_sup.on)
        g_cc_note = "Choose Wear first, or move off this preview to discard it.";
    else if (vv_outfit::visit.who || g_sul.on || g_su_surp.on || g_lc.on)
        g_cc_note = "Wait for the look to finish loading before saving.";
    else
        return true;
    return false;
}
void cc_toggle(vv_clothes::Page destination = vv_clothes::Page::none)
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
    static auto after_swap = vv_clothes::Page::none;
    if (!g_cc.open && bs_editor_wait()) {
        if (destination != vv_clothes::Page::none)
            after_swap = destination == vv_clothes::Page::random ? vv_clothes::Page::clothes : destination;
        return;
    }
    if (destination == vv_clothes::Page::none) destination = after_swap;
    after_swap = vv_clothes::Page::none;
'@
Update-WardrobeAnchor '        cc_ui_start();' @'
        vv_clothes::select_page(destination);
        if (destination != vv_clothes::Page::none)
            vv_clothes::opening_until = GetTickCount64() + vv_clothes::handoff_ms;
        if (destination == vv_clothes::Page::random)
            vv_outfit::begin();
        cc_ui_start();
'@
Update-WardrobeAnchor '    const CcPadHit ph = cc_pad_tick(front);' '    CcPadHit ph = cc_pad_tick(front);'
Update-WardrobeAnchor '    if ((f5 && front) || pad_toggle)
        cc_toggle();' @'
    // A previous close may need one more tick to release the controller.
    auto destination = vv_clothes::take_for_editor(front && !g_cc.open,
                                                   g_cc_release.pending, GetTickCount64());
    if ((f5 && front) || pad_toggle || destination != vv_clothes::Page::none) {
        if (destination == vv_clothes::Page::random &&
            (g_bs_on || bs_native_switching() || g_su_surp.on || g_lc.on || g_pe.on || g_sup.on || g_subj.on))
            destination = vv_clothes::Page::clothes;
        cc_toggle(destination);
    }
    if (g_cc.open) vv_clothes::settle_confirm(ph, kent, GetTickCount64());
'@
# Preserve the editor's custom open combination. Only a fresh, unmodified
# X (Square) press navigates. Ctrl+S uses the host's normal key latch.
Update-WardrobeAnchor '    bool can_save = false, can_reset = false;' @'
    bool vv_pad_save = false, vv_preview = false, vv_angle = false;
    bool can_save = false, can_reset = false;
'@
Update-WardrobeAnchor '    for (int c : v.kind_count)' @'
    v.vv_pad_save = !(g_cpad.combo & cpad::X);
    v.vv_preview = g_sup.on;
    v.vv_angle = vv_fitting::can_snap() && !g_ccm.st &&
        (su_pad(v) ? !(g_cpad.combo & cpad::L3) : g_cfg.editor_vk != 'R');
    sig += v.vv_pad_save ? "x" : "-";
    sig += v.vv_preview ? "p" : "-";
    sig += v.vv_angle ? "a" : "-";
    for (int c : v.kind_count)
'@
Update-WardrobeAnchor '    bool lr_fresh = false;' @'
    bool save = false, angle = false;
    bool lr_fresh = false;
'@
Update-WardrobeAnchor '    h.r3 = hit(cpad::R3, false);' @'
    h.r3 = hit(cpad::R3, false);
    h.save = b == cpad::X && !(c & cpad::X) && hit(cpad::X, false);
    h.angle = b == cpad::L3 && !(c & cpad::L3) && hit(cpad::L3, false);
'@
Update-WardrobeAnchor 'h.rb || h.r3 || h.turn' 'h.rb || h.r3 || h.save || h.angle || h.turn'
Update-WardrobeAnchor 'khome, ktab;' 'khome, ktab, ksave, kangle;'
Update-WardrobeAnchor '&khome, &ktab})' '&khome, &ktab, &ksave, &kangle})'
Update-WardrobeAnchor '    static CcKey renameKey, copyKey, pasteKey;' @'
    const bool saveShortcut = cc_key('S', ksave, false) && GetAsyncKeyState(VK_CONTROL) < 0;
    const bool angleShortcut = cc_key('R', kangle, false) && g_cfg.editor_vk != 'R' &&
        GetAsyncKeyState(VK_CONTROL) < 0 && GetAsyncKeyState(VK_MENU) >= 0;
    static CcKey renameKey, copyKey, pasteKey;
'@
Update-WardrobeAnchor 'del || pu || pd || home || tab)' 'del || pu || pd || home || tab || saveShortcut || angleShortcut)'
Update-WardrobeAnchor '        if (ph.r3)  // R3: the views in turn' @'
        if ((ph.angle || angleShortcut) && !bk && !ph.r3 && !g_slot_edit.n && !nameAction)
            vv_fitting::snap_angle();
        if (ph.r3)  // R3: the views in turn
'@
Update-WardrobeAnchor '    if (front && !g_ccm.st && !g_cc.cmp) {
        const int n = static_cast<int>(now.rows.size());' @'
    if (front && !g_ccm.st && !g_cc.cmp && !g_pe.on && !g_npc_browse && !bk &&
        !g_slot_edit.n && !nameAction && (ph.save || saveShortcut) &&
        (g_cc_who == PERSCHAR_LUCIA || g_cc_who == PERSCHAR_JASON)) {
        if (vv_save_ready()) {
            vv_clothes::select_page(vv_clothes::save_page(g_cc.page));
            g_cc_note.clear();
        }
        cc_publish();
        return;
    }
    if (front && !g_ccm.st && !g_cc.cmp) {
        const int n = static_cast<int>(now.rows.size());
'@
Update-WardrobeAnchor '    if (!vv_fitting::allow(r)) return;' @'
    if (!vv_fitting::allow(r)) return;
    if (!g_pe.on && (r.act == A_SLOT_NEW || r.act == A_OUTFIT_NEW) && !vv_save_ready()) return;
'@
Update-WardrobeAnchor '            } else if (!g_pe.on && !e.a && !g_npc_browse)
                cc_slot_new();' @'
            } else if (!g_pe.on && !e.a && !g_npc_browse && vv_save_ready())
                cc_slot_new();
'@
Update-WardrobeAnchor '    cc_pad_stop();' @'
    vv_clothes::stop();
    vv_fitting::close();
    cc_pad_stop();
'@
[IO.File]::WriteAllText($creator, $code, $utf8)
