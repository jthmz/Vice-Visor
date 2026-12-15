// SPDX-License-Identifier: GPL-3.0-or-later
// Only the temporary editor copy may hold a pose. The host verifies its
// identity every tick and stops the pose when the copy or skeleton changes.
namespace vv_fitting {
struct Framing {
    uintptr_t actor = 0;
    uint32_t who = 0;
    int view = -1, low = 0;
    float distance = 0, target[3] = {}, height = 1;
    double bridge_until = 0;
};
struct Visit {
    Framing frame;
    // A pose snapshot replays the skeleton, but loose fabric and attachments
    // can keep moving. Stabilize the camera by default, not the mannequin.
    bool hold_requested = false;
    uintptr_t owned = 0, actor = 0;
    double retry_at = 0, roll_at = 0;
    unsigned retries = 0;
    uint32_t who = 0;
} visit;

bool wardrobe() {
    return g_cc.open && !g_pe.on && !g_npc_browse &&
        (g_cc_who == PERSCHAR_LUCIA || g_cc_who == PERSCHAR_JASON) &&
        ((g_cc.page <= P_WD && g_cc.page >= P_WD - 4) || g_cc.page == P_OUTFITS);
}
// Turn the editor camera in place. Moving to a separate row would abandon
// the current try-on. Keep the framing, zoom, pitch and held pose unchanged.
bool can_snap() {
    return wardrobe() && !g_cc.cmp && !g_load_screen && !g_sul.on &&
        g_ccam.held && std::isfinite(g_ccam.head);
}
void snap_angle() {
    if (!can_snap()) return;
    // The editor faces the character at +/-180 degrees. From a free orbit
    // return to front first, then step through both profiles and the back.
    const float heading = g_ccam.head;
    const float nearest = 90.f * std::round(heading / 90.f);
    const float next = std::abs(heading - nearest) < 0.5f ? nearest - 90.f : 180.f;
    cc_cam_turn(next - heading, 0.f);
}
// Keep breathing, heels and brief skeleton changes out of the camera aim.
// No writes to the scene. The normal orbit, zoom and deliberate reframing
// still apply. Only sample a verified temporary actor once it has settled.
void steady(uintptr_t actor, int view, int low, float distance, float* raw, float& height) {
    auto& frame = visit.frame;
    if (!wardrobe() || g_load_screen || g_cc.cmp || !actor ||
        !std::isfinite(distance) || !std::isfinite(height) || !std::isfinite(raw[0]) ||
        !std::isfinite(raw[1]) || !std::isfinite(raw[2])) {
        frame = {};
        return;
    }
    if (frame.actor == actor && frame.who == g_cc_who && frame.view == view &&
        frame.low == low && std::abs(frame.distance - distance) < 0.002f) {
        const float x = raw[0] - frame.target[0], y = raw[1] - frame.target[1], z = raw[2] - frame.target[2];
        // During a redress, missing head or heel bones can send the same
        // actor's camera aim straight up or down for a few frames. Preserve
        // the last settled framing across that gap, never track a stale
        // actor or lock a deliberate zoom. Use one deadline per excursion.
        const bool vertical = x*x + y*y < 0.12f * 0.12f && std::abs(z) < 1.25f;
        const bool near_target = x*x + y*y + z*z <= 0.25f * 0.25f;
        if (near_target) frame.bridge_until = 0;
        else if (vertical && !frame.bridge_until && (g_sul.on || su_load_step() != 4 ||
                 !subj_pieces_ready() || tb_busy()))
            frame.bridge_until = g_now + 0.45;
        if (near_target || (vertical && frame.bridge_until && g_now < frame.bridge_until)) {
            std::copy_n(frame.target, 3, raw);
            height = frame.height;
            return;
        }
    }
    frame = {};
    if (g_sul.on || su_load_step() != 4 || !subj_pieces_ready() || tb_busy() || actor != cc_pose_target()) return;
    frame.actor = actor;
    frame.who = g_cc_who;
    frame.view = view;
    frame.low = low;
    frame.distance = distance;
    std::copy_n(raw, 3, frame.target);
    frame.height = height;
}
bool holds() {
    return visit.owned && visit.owned == editor_pose::active.load() &&
        visit.actor == editor_pose::actor;
}
void release() {
    if (holds()) {
        editor_pose::stop();
        logf("vice fitting: released the wardrobe pose");
    }
    visit.owned = visit.actor = 0;
}
void close() {
    release();
    visit = {};
}
void tick() {
    if (!g_cc.open) { close(); return; }
    if (!wardrobe() || g_load_screen || g_cc.cmp) {
        release();
        visit.frame = {};
        visit.retries = 0;
        visit.retry_at = 0;
        return;
    }
    if (visit.who != g_cc_who) {
        release();
        visit.who = g_cc_who;
        visit.retries = 0;
        visit.retry_at = visit.roll_at = 0;
    }
    if (!visit.hold_requested) return;
    if (editor_pose::active.load()) {
        if (holds() && g_now >= visit.retry_at) visit.retries = 0;
        return;
    }
    // Changing clothes can replace the preview skeleton. Let the new
    // outfit finish loading before asking the editor to hold this copy.
    if (visit.owned) {
        release();
        // Some skeletons can be captured but fail on their first pose
        // update. Bound that retry loop too, even if start() succeeds.
        if (g_now < visit.retry_at && ++visit.retries == 4)
            logf("vice fitting: pose unstable, leaving the preview animated");
        visit.retry_at = g_now + 0.08;
    }
    if (visit.retries >= 4 || g_now < visit.retry_at || g_sul.on ||
        su_load_step() != 4 || !subj_pieces_ready() || tb_busy()) return;
    const auto preview = cc_pose_target();
    if (!preview) return;
    visit.retry_at = g_now + 0.5;
    if (!editor_pose::start(preview)) {
        if (++visit.retries == 4)
            logf("vice fitting: pose unavailable, leaving the preview animated");
        return;
    }
    visit.actor = preview;
    visit.owned = editor_pose::active.load();
    logf("vice fitting: holding the wardrobe copy for %08X", unsigned(g_cc_who));
}
void control(CcView& v) {
    if (!wardrobe()) return;
    const bool held = editor_pose::active.load() != 0;
    const bool waiting = !held && visit.hold_requested && visit.retries < 4;
    cc_row(v, 0, held || waiting ? "Resume movement" : "Hold still",
           A_FREEZE_POSE, 1, held ? "Pose held" : waiting ? "Settling" : "Live pose", held);
}
void toggle() {
    // A player's explicit choice wins until they close the editor, even
    // if they visit another tab or their outfit gets a new skeleton.
    if (editor_pose::active.load() || (visit.hold_requested && visit.retries < 4)) {
        editor_pose::stop();
        visit.owned = visit.actor = 0;
        visit.hold_requested = false;
        g_cc_note = "Live pose. The camera stays steady while clothes move.";
    } else {
        visit.hold_requested = true;
        visit.retries = 0;
        visit.retry_at = 0;
        g_cc_note = "Holding the preview when ready. If clothes drift, choose Resume movement.";
    }
}
bool allow(const CcRow& r) {
    if (r.act != A_SURPRISE_WD || r.arg != 3 || !wardrobe() || !g_doll.want || su_tryon_on()) return true;
    if (g_now >= visit.roll_at && !g_sul.on && su_load_step() == 4 && subj_pieces_ready()) return true;
    g_cc_note = "Still fitting this outfit. Try again in a moment.";
    return false;
}
void rolled(int page) {
    if (page == 3 && wardrobe()) visit.roll_at = g_now + 0.4;
}
} // namespace vv_fitting
