# SPDX-License-Identifier: GPL-3.0-or-later
# Dot-sourced by Build-ViceLifeWardrobe.ps1. Only edit the newly staged GPL sources.
$repair = Join-Path $src 'story_repair.inc'
$dress = Join-Path $src 'dressgate.inc'
if ((Get-FileHash -LiteralPath $repair).Hash -ne '7E83C16E819346A5DFB81C2CE349951E269A344EB9739861382DDA582C006C02' -or
    (Get-FileHash -LiteralPath $dress).Hash -ne 'A7EA81FA30A7BF9BEFA423CD93BE2E22B0D2DFF10888D63866A1BBD829744CF3') {
    throw 'Unexpected story wardrobe source. Refusing to modify the staged copy.'
}

$code = [IO.File]::ReadAllText($dress)
Update-WardrobeAnchor 'void shower_tick()' @'
// Modified by Vice Visor contributors. Both observations run under the
// script tick lock. No work in the game's dress callback.
#include "vice_life_arrival.inc"
vv_arrival::Prewarm g_vv_prewarm;
void shower_tick()
'@
Update-WardrobeAnchor '    g_shower.observe(who,actor,g_load_over_gen,g_now,id,g_game_cut);' @'
    g_shower.observe(who,actor,g_load_over_gen,g_now,id,g_game_cut);
    // Reuse this tick's street slot and the actual startup capture. Only
    // request assets during the opening cut. Never dress a player here.
    if (g_vv_prewarm.actor && g_vv_prewarm.take(who,actor,g_load_over_gen,
            g_story_dresses.load(),g_game_cut ? id : 0u,!g_wd_kind_slots.empty()) &&
        g_load_had_screen && !g_load_now && !g_load_screen && g_pool_ok && g_req_ok &&
        gt_active(who) && !*gt_why_not(who) && gt_who_of(actor)==who &&
        !g_gt_test && !g_bs_on && !g_pe.on && !g_story_manual && !g_story_editor_hide &&
        !g_cfg.enabled && !head_on() && !full_pending(who) && !body_preset::active.id.body &&
        !orig_due_for(who) && g_gt_pend < 0 && !g_wd_keep.st && !coll_valid(g_pending) &&
        g_gt_outs.size() < 6) {
        const auto& startup = g_gt_game.at(who);
        if (!startup.from_game && vv_arrival::empty_core(story_body::inspect(startup.pieces))) {
            static_assert(std::size(story_body::lucia) == 25);
            std::vector<Item> parts;
            for (const auto& part : story_body::lucia) parts.push_back({part.h,part.variant});
            if (story_body::own(who,story_body::inspect(parts)) && gt_out_find(parts) < 0) {
                prime_portrait(parts);
                logf("vice arrival: native parts prewarm requested=%d count=%zu load=%u",
                     gt_out_find(parts) >= 0, parts.size(), g_load_over_gen);
            }
        }
    }
'@
Update-WardrobeAnchor '                const auto body = story_body::inspect(cur);' @'
                const auto body = story_body::inspect(cur);
                if (fresh_load && g_load_had_screen && g_game_cut && !g_load_now &&
                    !g_cfg.enabled && !g_pe.on && !g_bs_on && !g_gt_test)
                    g_vv_prewarm.observe(who,real_player_ptr(),g_load_over_gen,
                                         g_story_dresses.load(),cur.size(),body);
'@
Update-WardrobeAnchor '                    logf("dress gate: %s''s starting game outfit verified (%zu pieces; %s)", who == PERSCHAR_JASON ? "Jason" : "Lucia", cur.size(),' @'
                    // 'body' is the live capture before a hot load can substitute a baseline.
                    const auto& liveParts = body;
                    logf("dress gate: %s startup capture face=%08x head=%08x upper=%08x lower=%08x own=%d (%zu pieces; %s)",
                         who == PERSCHAR_JASON ? "Jason" : "Lucia", liveParts.f.h, liveParts.h.h,
                         liveParts.u.h, liveParts.l.h, story_body::own(who,liveParts), cur.size(),
'@
[IO.File]::WriteAllText($dress, $code, $utf8)

$code = [IO.File]::ReadAllText($repair)
Update-WardrobeAnchor 'struct StoryFix {' @'
// Modified by Vice Visor contributors. Isolate the first free-roam read
// from ordinary clothing edits, player-requested resets and donor changes.
struct StoryFix {
    vv_arrival::Window arrival;
    bool verify_early = false;
    std::vector<Item> expected;
'@
Update-WardrobeAnchor '        returning = false;' @'
        returning = false;
        arrival = {};
        verify_early = false;
        expected.clear();
'@
Update-WardrobeAnchor 'std::vector<Item> story_appearance(vise::NativeHandle me)' @'
std::vector<Item> story_read_appearance(vise::NativeHandle me, bool* complete)
'@
Update-WardrobeAnchor '        if (coll_capture_appearance(c, me)) app = coll_items(c);' @'
        if (coll_capture_appearance(c, me)) app = coll_items(c, complete);
'@
Update-WardrobeAnchor 'void story_repair_tick()' @'
std::vector<Item> story_appearance(vise::NativeHandle me)
{
    return story_read_appearance(me, nullptr);
}
void story_repair_tick()
'@
Update-WardrobeAnchor '        f.arm(changed ? 1.5 : 0.65);' @'
        const bool entered = who == PERSCHAR_LUCIA && ptr &&
            (who != f.who || ptr != f.ptr || f.load != g_load_over_gen);
        f.arm(changed ? 1.5 : 0.65);
        if (entered && !g_story_manual && !g_cfg.enabled && !g_game_cut) {
            f.arrival.normal_at = f.next;
            f.next = g_now;
        }
'@
Update-WardrobeAnchor '        if (f.put.st || !f.observed.empty()) f.arm(0.75);' @'
        if (f.arrival.normal_at) {
            if (f.arrival.slot || g_now >= f.arrival.normal_at)
                f.arm(std::max(0.0, f.arrival.normal_at - g_now));
            // Otherwise try again at the stock 250 ms cadence, inside the original window.
        } else if (f.put.st || !f.observed.empty()) f.arm(0.75);
'@
Update-WardrobeAnchor '        if (f.put.st) f.arm(0.75);' @'
        if (!f.arrival.slot && g_now < f.arrival.normal_at) {
            f.next = g_now + vv_arrival::settle;
            return;
        }
        if (f.arrival.normal_at) f.arm(std::max(0.0, f.arrival.normal_at - g_now));
        else if (f.put.st) f.arm(0.75);
'@
Update-WardrobeAnchor '    const auto app = story_appearance(me);' @'
    bool read_ok = false;
    const auto app = story_read_appearance(me, f.arrival.normal_at ? &read_ok : nullptr);
'@
Update-WardrobeAnchor '    const bool hidden = visible == 0 || alpha == 0;' @'
    const bool hidden = visible == 0 || alpha == 0;
    if (f.arrival.normal_at) {
        // All ordinary checks above still apply, including the real player
        // model, save flags, editor ownership and pending outfit requests.
        const bool streaming = !read_ok || visible != 1 || alpha != 255 || g_wd_kind_slots.empty();
        if (streaming && !f.arrival.slot && g_now < f.arrival.normal_at) {
            f.next = g_now + vv_arrival::settle;
            return;
        }
        const bool eligible = !streaming && !manual && !g_game_cut && g_pool_ok && !g_cfg.enabled &&
            !head_on() && cc_look_now() == -1 && !full_pending(who) && !g_bs_on &&
            !g_wheel_picked && !g_wd_kind_slots.empty() && !body_preset::active.id.body &&
            !garment::pending() && !g_wd_exact.who && !g_load_now && !orig_busy() &&
            vv_arrival::candidate(who, cur.size(), story_body::inspect(cur),
                                  story_body::inspect(app), visible, alpha);
        const auto key = eligible ? orig_active_key(who) : 0u;
        const bool same = f.arrival.slot && bs_same(me,f.on) &&
            orig_sorted(cur) == f.observed && orig_sorted(app) == f.appearance;
        const auto step = f.arrival.check(g_now, key, eligible, same);
        if (step == vv_arrival::Step::defer) {
            // A healthy, partial, stale or changing sample is never a
            // reason to cancel the ordinary delayed check.
            if (!native)
                logf("vice arrival: deferred (read=%d ready=%d slot=%08x same=%d live=%zu appearance=%zu)",
                     read_ok, eligible, key, same, cur.size(), app.size());
            f.arm(std::max(0.0, f.arrival.normal_at - g_now));
            return;
        }
        if (step == vv_arrival::Step::sample) {
            f.arrival.slot = key;
            f.on = me;
            f.observed = orig_sorted(cur);
            f.appearance = orig_sorted(app);
            f.next = g_now + vv_arrival::settle;
            return;
        }
        // The existing collection request and poll below stay in charge.
        // Cancel on new input, generation changes or lost ownership.
        if (seq != g_story_dresses.load() || f.set != g_wd_gen ||
            real_player_ptr() != ptr || !bs_same(real_player_ped(), me)) {
            f.arm(std::max(0.0, f.arrival.normal_at - g_now));
            return;
        }
        if (g_now < f.arrival.normal_at) f.next = g_now + vv_arrival::poll;
    }
'@
Update-WardrobeAnchor '        logf("body repair: %s %s on played body, visible=%d alpha=%d head=%08x upper=%08x lower=%08x (%zu pieces)",' @'
        const auto actual = story_body::inspect(cur);
        logf("body repair: %s %s on played body, visible=%d alpha=%d head=%08x upper=%08x lower=%08x face=%08x (%zu pieces)",
'@
Update-WardrobeAnchor '             orig_name(who), native && equipped && visible == 1 && alpha > 0 ? "verified" : "NOT verified", visible, alpha, body.h.h, body.u.h, body.l.h, cur.size());' @'
             orig_name(who), native && equipped && visible == 1 && alpha > 0 ? "verified" : "NOT verified", visible, alpha, actual.h.h, actual.u.h, actual.l.h, actual.f.h, cur.size());
'@
Update-WardrobeAnchor '        f.armed = f.returning = !f.fallback.empty() && hollow;' @'
        if (f.verify_early && !(native && equipped && visible == 1 && alpha > 0)) {
            // Acknowledgement can precede streaming. Re-enter the ordinary
            // two-read path once. Only a new actor or load can accelerate again.
            logf("vice arrival: early readback incomplete, scheduling ordinary check");
            f.arm(0.25);
            return;
        }
        f.verify_early = false;
        f.armed = f.returning = !f.fallback.empty() && hollow;
'@
Update-WardrobeAnchor '        int result = f.put.poll(me);' @'
        int result = f.put.poll(me, f.expected.empty() ? nullptr : &f.expected);
'@
Update-WardrobeAnchor '            f.verify = true;' @'
            f.verify_early = f.arrival.requested;
            f.arrival = {};
            f.expected.clear();
            f.verify = true;
'@
Update-WardrobeAnchor '        const auto want = story_restore(who, cur, app);' @'
        const auto want = story_restore(who, cur, app);
        // Read the stored appearance separately. No repair requests to
        // OrigGuard and no writes to the player's stored appearance.
        if (!manual && who == PERSCHAR_LUCIA && !g_game_cut && g_pool_ok && !orig_busy()) {
            const auto stored = orig_stored(who,ORIG_APPEARANCE);
            const auto record = story_body::inspect(stored);
            logf("vice arrival: %s stored=%zu face=%08x head=%08x upper=%08x lower=%08x own=%d live=%zu appearance=%zu street=%08x",
                 f.arrival.normal_at ? "early" : "standard", stored.size(), record.f.h, record.h.h,
                 record.u.h, record.l.h, story_body::own(who,record), cur.size(), app.size(), orig_active_key(who));
        }
'@
Update-WardrobeAnchor '        if (!want.empty() && f.put.ask(want, &why)) {' @'
        if (f.arrival.normal_at) {
            f.arrival.requested = true;
            // The street outfit still belongs to the game after a handoff.
            // Check for incomplete garments as well as a valid body at poll.
            f.expected = want;
        }
        if (!want.empty() && f.put.ask(want, &why)) {
'@
[IO.File]::WriteAllText($repair, $code, $utf8)
