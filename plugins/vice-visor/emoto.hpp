#pragma once

// Read only, on ViceHook's story script fiber. The caller supplies the exact
// vehicle returned by its own spawn, never a nearby bike or the current ride.
// The renderer receives values only. Never send it a game reference.
namespace emoto {

struct Sample {
    float bike[3]{}, right[3]{}, forward[3]{}, up[3]{};
    float camera[3]{}, camera_right[3]{}, camera_forward[3]{}, camera_up[3]{};
    float fov_deg = 0;   // vertical
    float steer_rad = 0; // estimated, positive toward the bike's right
    float travel_m = 0;  // signed distance since the previous accepted sample
    float speed_mps = 0; // magnitude reported by the game
};
static_assert(sizeof(float) == 4 && sizeof(Sample) == 112, "E-moto pose ABI");
static_assert(offsetof(Sample, camera) == 48 && offsetof(Sample, fov_deg) == 96);

// Only a V2 export can receive the extra values. Keep the V1 prefix and
// function prototype so the same plugin also works with an older runner.
struct SampleV2 {
    Sample pose{};
    float rear_travel_m = 0; // signed travel or estimated burnout rotation distance
    float floor_m = 0;       // occasional valid reading along chassis up, 0 if unavailable
    float burnout = 0;       // 1 when the game reports a burnout, otherwise 0
};
static_assert(std::is_standard_layout_v<SampleV2> && sizeof(SampleV2) == 124);
static_assert(offsetof(SampleV2, pose) == 0 && offsetof(SampleV2, rear_travel_m) == 112 &&
              offsetof(SampleV2, floor_m) == 116 && offsetof(SampleV2, burnout) == 120);

// Only a V3 runner receives the extra contact signal. Slope is local road
// height change per metre forward, valid only with a fresh floor reading.
struct SampleV3 {
    SampleV2 v2{};
    float grounded = 0;
    float slope = 0;
};
static_assert(std::is_standard_layout_v<SampleV3> && sizeof(SampleV3) == 132);
static_assert(offsetof(SampleV3, v2) == 0 && offsetof(SampleV3, grounded) == 124 &&
              offsetof(SampleV3, slope) == 128);

// V4 uses the V3 layout. Only send lighting data to a V5 runner. Negative
// time explicitly disables the directional projection, retaining contact.
struct SampleV5 {
    SampleV3 road{};
    float clock_seconds = -1.f;
    float direct_light = 0.f;
};
static_assert(std::is_standard_layout_v<SampleV5> && sizeof(SampleV5) == 140);
static_assert(offsetof(SampleV5, road) == 0 && offsetof(SampleV5, clock_seconds) == 132 &&
              offsetof(SampleV5, direct_light) == 136);

namespace detail {
inline bool finite(Vector3 v) {
    return std::isfinite(v.x) && std::isfinite(v.y) && std::isfinite(v.z);
}
inline bool world_point(Vector3 v) {
    // Match the numeric limits checked again by the receiving renderer.
    return finite(v) && std::abs(v.x) <= 100000.f && std::abs(v.y) <= 100000.f && std::abs(v.z) <= 100000.f;
}
inline Vector3 sub(Vector3 a, Vector3 b) {
    return {a.x - b.x, a.y - b.y, a.z - b.z};
}
inline Vector3 scale(Vector3 a, float s) {
    return {a.x * s, a.y * s, a.z * s};
}
inline float dot(Vector3 a, Vector3 b) {
    return a.x * b.x + a.y * b.y + a.z * b.z;
}
inline Vector3 cross(Vector3 a, Vector3 b) {
    return {a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x};
}
inline Vector3 unit(Vector3 v) { return scale(v, 1.f / std::sqrt(dot(v, v))); }
inline void store(float (&out)[3], Vector3 v) {
    out[0] = v.x;
    out[1] = v.y;
    out[2] = v.z;
}
struct Pose { Vector3 pos{}, right{}, forward{}, up{}; };

// Capability probes use the IDs from ViceHook v0.9.0 sdk/inc/natives.h
// (ScriptHook VI NativeDB, CC BY 4.0). The actual calls use its typed API.
inline bool supported() {
    constexpr uint64_t required[] = {
        0xD1F0E9882BD42914ull, // DOES_ENTITY_EXIST
        0xA03313B33C26950Bull, // IS_ENTITY_A_VEHICLE
        0x18AFB44582A4E077ull, // IS_ENTITY_DEAD
        0x6C660BB25792A0F9ull, // GET_ENTITY_COORDS
        0x4F1ED7B7E7660CD7ull, // GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS
        0x5ACC207E04945AEFull, // GET_ENTITY_SPEED
        0x13D4BE90ACAD1FDAull, // GET_FINAL_RENDERED_CAM_COORD
        0x7A22D9359FD97A42ull, // GET_FINAL_RENDERED_CAM_ROT
        0xE1AF7095FB508868ull, // GET_FINAL_RENDERED_CAM_FOV
        0xB7CB1BED799F158Eull, // IS_GAMEPLAY_CAM_RENDERING
        0x0430B50DC8065BD9ull, // IS_SCREEN_FADED_IN
        0xB4913DED09CECB3Aull, // IS_FIRST_PERSON_AIM_CAM_ACTIVE
        0xEB31C3C7A18DFDD6ull, // GET_FRAME_TIME
        0x582C0998B0981713ull, // GET_GAME_TIMER
    };
    for (const auto id : required)
        if (!nativeExists(id)) return false;
    return true;
}

// Transform points instead of reading a heading. The three independent
// axes include lean and wheelies. A longer baseline reduces cancellation
// far from the world origin. Reject torn or mirrored samples before use.
inline bool chassis(Vehicle car, Pose& p) {
    p.pos = ENTITY::GET_ENTITY_COORDS(car, FALSE);
    if (!world_point(p.pos)) return false;
    auto axis = [&](Vector3 offset) {
        return scale(sub(ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(car, offset), p.pos), .25f);
    };
    const auto r = axis({4.f, 0.f, 0.f});
    const auto f = axis({0.f, 4.f, 0.f});
    const auto u = axis({0.f, 0.f, 4.f});
    auto valid = [](Vector3 v) { return finite(v) && std::abs(dot(v, v) - 1.f) < .03f; };
    if (!valid(r) || !valid(f) || !valid(u) || std::abs(dot(f, u)) > .025f ||
        std::abs(dot(r, f)) > .025f || std::abs(dot(r, u)) > .025f ||
        dot(cross(r, f), u) < .95f) return false;
    p.forward = unit(f);
    p.right = unit(cross(f, u));
    p.up = cross(p.right, p.forward);
    return true;
}

// Final camera conventions from Modmee 0.31.21 creator.inc and thumbs.inc:
// order 2, radians, vertical FOV in degrees. Roll rotates the screen basis
// about the sight line. Keep the player's real camera entirely untouched.
inline bool read_lens(Pose& p, float& fov) {
    p.pos = CAM::GET_FINAL_RENDERED_CAM_COORD();
    const auto rot = CAM::GET_FINAL_RENDERED_CAM_ROT(2);
    fov = CAM::GET_FINAL_RENDERED_CAM_FOV();
    if (!world_point(p.pos) || !finite(rot) || !(fov >= 5.f && fov <= 150.f) ||
        std::abs(rot.x) > 6.284f || std::abs(rot.y) > 6.284f || std::abs(rot.z) > 6.284f)
        return false;
    const float sx = std::sin(rot.x), cx = std::cos(rot.x);
    const float sz = std::sin(rot.z), cz = std::cos(rot.z);
    p.forward = {-sz * cx, cz * cx, sx};
    const Vector3 horizontal{cz, sz, 0.f};
    p.right = sub(scale(horizontal, std::cos(rot.y)), scale(cross(horizontal, p.forward), std::sin(rot.y)));
    p.up = cross(p.right, p.forward);
    return true;
}
inline bool camera(Vector3 target, Pose& p, float& fov, bool photo = false, bool owned = false,
                   bool* parked_inspection = nullptr) {
    if (!read_lens(p, fov)) return false;
    // The SDK labels IS_FIRST_PERSON_CAMERA_ACTIVE "guide-order-conflict".
    // Use the verified pose to exclude cockpit-distance and rearward views.
    const auto d = sub(target, p.pos);
    const float d2 = dot(d, d);
    // A detached camera can frame individual parts or pan off the bike
    // during an orbit. The viewport still performs the frustum test.
    if (photo) return std::isfinite(d2) && d2 > .15f * .15f && d2 <= 150.f * 150.f;
    // Only the confirmed, empty, parked case supplies this output.
    // Looking along a row of parked bikes can put the anchor behind us.
    if (owned && parked_inspection && d2 <= 1.6f * 1.6f) {
        *parked_inspection = true;
        return d2 > .15f * .15f;
    }
    // Looking back or panning past the bike is not a visibility reset.
    // Only a verified replacement can leave the view. Keep the cockpit
    // exclusion and let the renderer perform the real frustum test.
    if (owned) return std::isfinite(d2) && d2 > 1.6f * 1.6f && d2 <= 150.f * 150.f;
    return std::isfinite(d2) && d2 > 1.6f * 1.6f && dot(d, p.forward) > 1.f;
}
// The public SDK has no direct pause-map or cutscene query. Both camera
// exceptions require an active player and reject transitions and unknowns.
inline bool live_exterior_world() {
    constexpr uint64_t required[] = {
        0x93551A734004CA67ull, // IS_PLAYER_PLAYING
        0x6F9A64F38E2B40A7ull, // GET_IS_LOADING_SCREEN_ACTIVE
        0xAD6886E212DF34E0ull, // IS_PLAYER_SWITCH_IN_PROGRESS
        0x005D10DBF313339Cull, // IS_SCREEN_FADING_IN
        0x184772FFFD0C6410ull, // IS_SCREEN_FADING_OUT
        0xDE705969AFAB2E5Aull, // GET_INTERIOR_FROM_COLLISION
    };
    for (const auto id : required)
        if (!nativeExists(id)) return false;
    return !(DLC::GET_IS_LOADING_SCREEN_ACTIVE() & 0xff) &&
           !(STREAMING::IS_PLAYER_SWITCH_IN_PROGRESS() & 0xff) &&
           !(CAM::IS_SCREEN_FADING_IN() & 0xff) && !(CAM::IS_SCREEN_FADING_OUT() & 0xff) &&
           (PLAYER::IS_PLAYER_PLAYING(0) & 0xff) == 1;
}
inline bool frames_bike(Vector3 target, const Pose& view, float fov) {
    // Preserve the owned camera's 1.6–150 m limits, including distant
    // parked shots. Reject unrelated views that do not frame the bike.
    const auto d = sub(target, view.pos);
    const float depth = dot(d, view.forward);
    const float half = depth * std::tan(fov * .00872664626f);
    return depth > 1.f && std::abs(dot(d, view.up)) <= half + .6f &&
           std::abs(dot(d, view.right)) <= 2.4f * half + 1.f &&
           INTERIOR::GET_INTERIOR_FROM_COLLISION(view.pos) == 0;
}
inline void store_camera(Sample& out, const Pose& p, float fov) {
    store(out.camera, p.pos);
    store(out.camera_right, p.right);
    store(out.camera_forward, p.forward);
    store(out.camera_up, p.up);
    out.fov_deg = fov;
}
} // namespace detail

class Tracker {
    const char* reason_ = "no sample";
    Vehicle owner_{};
    uint64_t model_ = 0, wall_ = 0;
    uint32_t generation_ = 0, clock_ = 0;
    bool available_ = false, timed_ = false, linked_ = false;
    detail::Pose last_{};
    float speed_ = 0, steering_ = 0, motion_dt_ = 0;
    // A walking-speed bend often advances just 3-6 mm per script tick.
    // Accumulate heading and distance for the visual estimate only.
    // Travel and timing still describe exactly one simulation step.
    struct TurnWindow {
        float step = 0, distance = 0, yaw = 0, seconds = 0, target = 0;
    } turn_{};

    void motion(const detail::Pose& p, float dt, Sample& out, uint32_t slot) {
        using namespace detail;
        const auto d = sub(p.pos, last_.pos);
        const auto a = last_.forward, b = p.forward;
        const float faster = speed_ > out.speed_mps ? speed_ : out.speed_mps;
        const float limit = .35f + 1.5f * faster * dt;
        // Streaming, a teleport or a large attitude jump starts a new
        // baseline. Never run the wheels through the missing distance.
        if (dot(a, b) < .5f || dot(last_.up, p.up) < .5f || dot(d, d) > limit * limit) return;
        const auto tangent = unit({a.x + b.x, a.y + b.y, a.z + b.z});
        const float along = dot(d, tangent);
        if (std::abs(along) > 25.f) return;
        motion_dt_ = dt;
        if (std::abs(along) >= .001f) out.travel_m = along;

        // Project heading onto the road plane. Signed travel naturally
        // reverses the steering inference when backing up. Avoid inferring
        // a lock angle from tiny parking movements or a nearly vertical bike.
        if (out.travel_m != 0.f && faster > .2f && std::abs(a.z) < .9f && std::abs(b.z) < .9f) {
            const float yaw = std::atan2(a.y * b.x - a.x * b.y, a.x * b.x + a.y * b.y);
            // Two 30 Hz ticks including timer rounding. Never combine
            // opposing arcs, or retain forward lock when backing up.
            const bool reverse = turn_.step * along < 0.f;
            if (reverse) steering_ = 0.f;
            if (reverse || turn_.yaw * yaw < 0.f || turn_.target * along * yaw < 0.f ||
                turn_.seconds + dt > .068f) turn_ = {};
            turn_.step = along;
            turn_.distance += along;
            turn_.yaw += yaw;
            turn_.seconds += dt;
            if (std::abs(turn_.distance) >= .01f) {
                // Visual steering follows the XE's shorter wheelbase. The
                // actual chassis still owns steering, collision and traction.
                const float base = model_ == visor::StreetTires::sanchez ? 1.255f :
                    slot == 5 ? 1.300f : 1.38f;
                const float angle = std::atan(base * turn_.yaw / turn_.distance);
                turn_.target = angle < -.6f ? -.6f : angle > .6f ? .6f : angle;
                turn_.distance = turn_.yaw = turn_.seconds = 0.f;
            }
        } else turn_ = {};
        // Smooth every tick, even between qualified estimates.
        out.steer_rad = steering_ + (turn_.target - steering_) * (1.f - std::exp(-dt / .065f));
    }

public:
    const char* reason() const { return reason_; }
    float motion_dt() const { return motion_dt_; }
    void reset() { *this = Tracker{}; }
    void interrupt() { linked_ = false; } // keep the clock to detect pauses

    struct CameraCheck {
        enum State { Gameplay, Frozen, Stationary, Protected, Moving, Invalid, Released, Declined, Idle, Cinema,
                     Inspection, AirTransition };
        State state = Gameplay;
        uint32_t elapsed = 0;
        float frame = 0, real_step = 0;
        bool allow_inspection = false;
        unsigned idle_flag = 0, cinema_flag = 0;
    };
    // The SDK does not expose a Photo Studio flag. A detached camera
    // cannot start a replacement, but it can keep the exact last bike in
    // place. Compare against the original pose, not the previous camera
    // tick, so even slow drift releases it. No synthetic wheel motion.
    CameraCheck studio_view(Sample& out, bool allow_idle = false, bool allow_cinema = false,
                            bool airborne_exit = false) {
        using namespace detail;
        using Check = CameraCheck;
        if (!linked_ || !timed_) return {};
        const bool gameplay = (CAM::IS_GAMEPLAY_CAM_RENDERING() & 0xff) != 0;
        const auto dt = static_cast<uint32_t>(MISC::GET_GAME_TIMER()) - clock_;
        const float frame = MISC::GET_FRAME_TIME();
        // The pause overlay can stop time before it switches cameras.
        // Hold through that edge only on a genuine freeze, still using
        // the normal third-person camera clearance on this first view.
        if (gameplay && (dt || frame != 0.f)) return {};
        const float real_step = nativeExists(0x51C501E3C0CE8D01ull) ? MISC::GET_SYSTEM_TIME_STEP() : 0.f;
        if ((CAM::IS_SCREEN_FADED_IN() & 0xff) != 1 ||
            (CAM::IS_FIRST_PERSON_AIM_CAM_ACTIVE() & 0xff) ||
            !nativeExists(0x46F61F889670BA90ull) || (CAM::IS_AIM_CAM_ACTIVE() & 0xff) ||
            !nativeExists(0xCE552407408387F8ull) || !nativeExists(0xE140157F368C1995ull) ||
            !nativeExists(0x7A1B32DF74B52D9Aull) ||
            (CAM::IS_CINEMATIC_FIRST_PERSON_VEHICLE_INTERIOR_CAM_RENDERING() & 0xff))
            return {Check::Protected, dt, frame, real_step};
        // An automatic, external idle orbit can also set the broader
        // cinematic bit. Only the explicit idle signal may disambiguate it.
        // Never acquire a bike or turn an arbitrary cutscene into a hold.
        const auto idle_flag = CAM::IS_CINEMATIC_IDLE_CAM_RENDERING() & 0xff;
        const bool idle = allow_idle && !gameplay && idle_flag == 1 && dt &&
                          std::isfinite(frame) && frame > .0005f && frame <= .25f;
        const auto cinematic = CAM::IS_CINEMATIC_CAM_RENDERING() & 0xff;
        // A live cinema tick goes through the full moving pose pipeline.
        // Keep the steering history and reject paused or stale clocks.
        // A 0.1x cinematic time scale still advances the simulation.
        // On a jump the cinematic flag can fall before the chase camera
        // takes over. Only a previously verified airborne exterior shot
        // can cross this gap. Every frame still needs a new moving pose.
        if (allow_cinema && !gameplay && !idle_flag &&
            (cinematic == 1 || (cinematic == 0 && airborne_exit)) &&
            dt && dt <= 120 && frame > .0005f && frame <= .25f &&
            real_step >= .0005f && real_step <= .25f && live_exterior_world())
            return {cinematic ? Check::Cinema : Check::AirTransition, dt, frame, real_step};
        if (!idle && (idle_flag || cinematic))
            return {Check::Protected, dt, frame, real_step};
        // Studio can retain the rendered bike without calling sample().
        // A brief freeze must not join two unrelated partial turns.
        turn_ = {};
        steering_ = 0.f;
        Pose body, view;
        float fov = 0;
        if (!std::isfinite(frame) || frame < 0.f || !chassis(owner_, body) ||
            !camera(body.pos, view, fov, !gameplay && !idle, idle))
            return {Check::Invalid, dt, frame, real_step};
        const bool frozen = !dt || frame == 0.f ||
            (real_step >= .0005f && real_step <= .25f && frame <= real_step * .001f);
        const float speed = ENTITY::GET_ENTITY_SPEED(owner_);
        const auto delta = sub(body.pos, last_.pos);
        // The bike still settles on its springs when the game clock runs.
        // Compare with the last gameplay sample to cap total drift.
        const float limit = idle ? .008f : frozen ? .020f : .002f;
        if (!(speed >= 0.f && speed <= (frozen && !idle ? 220.f : .10f) &&
              dot(delta, delta) <= limit * limit && dot(body.forward, last_.forward) > .99999f &&
              dot(body.up, last_.up) > .99999f))
            return {Check::Moving, dt, frame, real_step, false, unsigned(idle_flag), unsigned(cinematic)};
        store_camera(out, view, fov);
        return {idle ? Check::Idle : frozen ? Check::Frozen : Check::Stationary, dt, frame, real_step};
    }

    // One tracker per live spawn. A nonzero generation belongs to one full
    // opaque handle and model. A lost or repurposed handle retires that
    // generation. Only the caller can register a new spawn or reset it.
    bool sample(Vehicle car, uint64_t expected_model, uint32_t generation, uint64_t now_ms,
                Sample& out, bool check_occlusion = true, bool owned = false,
                CameraCheck* check = nullptr, uint32_t slot = 0) {
        using namespace detail;
        out = {};
        motion_dt_ = 0;
        reason_ = "vehicle or model";
        const bool had_pose = linked_;
        linked_ = false; // all exits on bad data break the integration chain
        if (!car.valid() || !generation ||
            (expected_model != visor::StreetTires::sanchez && expected_model != visor::StreetTires::manchez))
            return false;
        if (generation_ != generation) {
            reset();
            owner_ = car;
            model_ = expected_model;
            generation_ = generation;
            available_ = supported();
        }
        if (!available_ || car != owner_ || expected_model != model_) return false;
        if ((ENTITY::DOES_ENTITY_EXIST(car) & 0xff) != 1 ||
            (ENTITY::IS_ENTITY_A_VEHICLE(car) & 0xff) != 1 ||
            (ENTITY::IS_ENTITY_DEAD(car) & 0xff) || visor::PaintReport::model_key(car) != model_) {
            available_ = false;
            return false;
        }
        // The simulation can pause while wall time continues. Keep the
        // last clock even on a rejected sample so a paused tick stays dark.
        const auto timer = static_cast<uint32_t>(MISC::GET_GAME_TIMER());
        const uint32_t elapsed = timer - clock_; // unsigned wrap at 2^32 ms
        const bool paused = timed_ && !elapsed;
        // GetTickCount64 can repeat on a high-refresh display. Count movement
        // whenever the simulation advanced and neither clock skipped a frame budget.
        const bool continuous = had_pose && timed_ && now_ms >= wall_ && now_ms - wall_ <= 120 && elapsed <= 120;
        timed_ = true;
        clock_ = timer;
        wall_ = now_ms;
        const float frame = MISC::GET_FRAME_TIME();
        reason_ = "game clock";
        if (paused || !std::isfinite(frame) || frame <= 0.f) return false;
        reason_ = "gameplay camera";
        const bool handoff = check && check->state == CameraCheck::AirTransition;
        const bool cinema = handoff || (check && check->state == CameraCheck::Cinema);
        const auto gameplay = CAM::IS_GAMEPLAY_CAM_RENDERING() & 0xff;
        if (cinema) {
            if (!owned || check_occlusion || !continuous || gameplay ||
                (CAM::IS_CINEMATIC_CAM_RENDERING() & 0xff) != (handoff ? 0 : 1) ||
                (handoff && (CAM::IS_CINEMATIC_IDLE_CAM_RENDERING() & 0xff))) return false;
        } else if (gameplay != 1) return false;
        reason_ = "fade or aiming";
        if ((CAM::IS_SCREEN_FADED_IN() & 0xff) != 1 ||
            (CAM::IS_FIRST_PERSON_AIM_CAM_ACTIVE() & 0xff)) return false;
        // A hidden donor can itself affect engine visibility queries.
        // The caller may skip this preflight while its depth pass is active.
        reason_ = "occluded";
        if (check_occlusion && (!nativeExists(0x7B9BA9DBEBFE7717ull) ||
                                (ENTITY::IS_ENTITY_OCCLUDED(car) & 0xff))) return false;

        Pose p, view;
        float fov = 0;
        reason_ = "chassis basis";
        if (!chassis(car, p)) return false;
        reason_ = "camera transform";
        bool inspection = false;
        const bool allow_close = check && check->state == CameraCheck::Gameplay &&
                                 check->allow_inspection && continuous && !check_occlusion;
        if (!camera(p.pos, view, fov, false, owned, allow_close ? &inspection : nullptr)) return false;
        if (cinema && !frames_bike(p.pos, view, fov)) return false;
        if (inspection) {
            if (!nativeExists(0x46F61F889670BA90ull) || (CAM::IS_AIM_CAM_ACTIVE() & 0xff) ||
                !nativeExists(0x7A1B32DF74B52D9Aull) ||
                (CAM::IS_CINEMATIC_FIRST_PERSON_VEHICLE_INTERIOR_CAM_RENDERING() & 0xff) ||
                !live_exterior_world() || INTERIOR::GET_INTERIOR_FROM_COLLISION(view.pos) != 0)
                return false;
            *check = {CameraCheck::Inspection, elapsed, frame,
                      nativeExists(0x51C501E3C0CE8D01ull) ? MISC::GET_SYSTEM_TIME_STEP() : 0.f};
        }
        reason_ = "speed";
        const float speed = ENTITY::GET_ENTITY_SPEED(car);
        if (!std::isfinite(speed) || speed < 0.f || speed > 220.f) return false;
        store(out.bike, p.pos);
        store(out.right, p.right);
        store(out.forward, p.forward);
        store(out.up, p.up);
        store_camera(out, view, fov);
        out.speed_mps = speed;
        if (continuous) motion(p, static_cast<float>(elapsed) * .001f, out, slot);
        if (handoff && !motion_dt_) {
            reason_ = "discontinuous airborne camera handoff";
            return false;
        }
        if (!motion_dt_) turn_ = {}; // fresh baseline, interrupted sample or failed motion checks
        last_ = p;
        speed_ = speed;
        steering_ = out.steer_rad;
        linked_ = true;
        reason_ = "ready";
        return true;
    }
};
} // namespace emoto
