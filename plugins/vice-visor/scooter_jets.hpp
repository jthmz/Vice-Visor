#pragma once
#include <cmath>

// Include after emoto.hpp. Only Controls' fitted Boomazoom supplies a ride.
// The renderer receives pose, thrust and hinge position, never an entity reference.
namespace emoto {
class ScooterJets {
    Vehicle owner_{};
    bool supported_ = false, glow_ = false, sent_ = false;
    uint64_t sampled_ = 0;
    float heat_ = 0.f;
    Sample previous_{};
    Sample submitted_{};
    uint64_t captured_ = 0;
    bool moving_ = false;

    // The script reads the new rigid body, but the final-rendered camera
    // belongs to the last completed frame. At 150 m/s and 40 Hz the two
    // chassis positions are 3.75 m apart. Keep the preceding transform
    // for the lens-distance check and for legacy V1 renderers.
    static void mount(Sample& s, const Sample& from) {
        for (int i = 0; i < 3; ++i) {
            s.bike[i] = from.bike[i];
            s.right[i] = from.right[i];
            s.forward[i] = from.forward[i];
            s.up[i] = from.up[i];
        }
    }

    void pair_chassis(Sample& s, uint64_t now, bool parked, float frame) {
        const auto raw = s;
        const auto elapsed = now - captured_;
        if (sent_ && moving_ && !parked && elapsed <= 90) {
            // GetTickCount64 can tick in ~16 ms quanta. A turn can also
            // straddle a short and a long script tick. Check travel against
            // measured game time too, or the mount jumps by an entire tick.
            const float dt = std::fmax(.001f * float(elapsed), std::fmin(frame, .09f));
            const float limit = .3f + std::fmax(s.speed_mps, previous_.speed_mps) * (dt + .017f);
            float d2 = 0.f;
            bool same_lens = s.fov_deg == previous_.fov_deg;
            for (int i = 0; i < 3; ++i) {
                const float d = s.bike[i] - previous_.bike[i];
                d2 += d * d;
                same_lens &= s.camera[i] == previous_.camera[i] &&
                    s.camera_forward[i] == previous_.camera_forward[i] && s.camera_up[i] == previous_.camera_up[i];
            }
            // Reject teleports. Never pull a parked or re-mounted scooter
            // toward the last known location of another ride.
            if (elapsed == 0 && d2 == 0.f && same_lens) {
                mount(s, submitted_);
                return;
            }
            if (d2 <= limit * limit) mount(s, previous_);
        }
        submitted_ = s;
        previous_ = raw;
        captured_ = now;
        moving_ = !parked;
    }

    // Smooth the light and geometry together, independently of physics.
    // Restart from cold after a missed pose rather than integrating a pause.
    float spool(float throttle, uint64_t now) {
        uint64_t elapsed = now - sampled_;
        if (!sent_ || elapsed > 120) {
            heat_ = 0.f;
            elapsed = 16;
        }
        sampled_ = now;
        const float response_ms = throttle > heat_ ? 48.f : 34.f;
        heat_ += (throttle - heat_) * (1.f - std::exp(-float(elapsed) / response_ms));
        if (throttle == 0.f && heat_ < .005f) heat_ = 0.f;
        return heat_;
    }

    bool capture(Vehicle car, Sample& s, bool parked, uint64_t now, bool current_body) {
        using namespace detail;
        const float frame = MISC::GET_FRAME_TIME();
        DWORD process = 0;
        const auto window = GetForegroundWindow();
        if (!window || !GetWindowThreadProcessId(window, &process) || process != GetCurrentProcessId() ||
            !(frame > 0.f) || !(CAM::IS_GAMEPLAY_CAM_RENDERING() & 0xff) ||
            !(CAM::IS_SCREEN_FADED_IN() & 0xff) || (CAM::IS_FIRST_PERSON_AIM_CAM_ACTIVE() & 0xff))
            return false;
        // The chassis can briefly report occlusion behind the rider or a
        // curb while the nozzles are still visible. The renderer depth-tests
        // each pixel against the actual road, rider and other vehicles.
        if (!(ENTITY::DOES_ENTITY_EXIST(car) & 0xff) || !(ENTITY::IS_ENTITY_A_VEHICLE(car) & 0xff) ||
            (ENTITY::IS_ENTITY_DEAD(car) & 0xff) ||
            (!(ENTITY::IS_ENTITY_VISIBLE(car) & 0xff) &&
             !(ENTITY::IS_ENTITY_VISIBLE_TO_SCRIPT(car) & 0xff)) ||
            visor::PaintReport::model_key(car) != visor::Controls::mobility_scooter)
            return false;
        const auto p = local_player();
        if (!p.valid() || car == p || (!parked && VEHICLE::GET_PED_IN_VEHICLE_SEAT(car, -1) != p))
            return false;
        Pose body, view;
        if (!chassis(car, body) || !read_lens(view, s.fov_deg)) return false;
        s.speed_mps = ENTITY::GET_ENTITY_SPEED(car);
        // Match F9's telemetry range. This affects the jet visuals only.
        if (!(s.speed_mps >= 0.f && s.speed_mps <= 1000.f)) return false;
        store(s.bike, body.pos); store(s.right, body.right);
        store(s.forward, body.forward); store(s.up, body.up);
        store(s.camera, view.pos); store(s.camera_right, view.right);
        store(s.camera_forward, view.forward); store(s.camera_up, view.up);
        // During a look-back the new body can pass through the previous
        // lens. Check distance against the body that lens actually saw.
        // V2 needs the current body for the upcoming dispatch viewport.
        auto paired = s;
        pair_chassis(paired, now, parked, frame);
        if (!current_body) s = paired;
        const auto d = sub({paired.bike[0], paired.bike[1], paired.bike[2]}, view.pos);
        const float d2 = dot(d, d);
        return std::isfinite(d2) && d2 > 1.6f * 1.6f && d2 <= 150.f * 150.f;
    }

    // These transient lights illuminate nearby surfaces. Pod geometry and
    // luminous exhaust stay available when the light native is missing.
    static void glow(const Sample& s, float thrust, uint64_t now) {
        const float phase = float(now % 4000) * .001570796327f;
        constexpr float nozzle_offsets[] = {-0.347f, 0.347f};
        for (float side : nozzle_offsets) {
            const auto axis = [&](unsigned i) {
                return s.bike[i] + side * s.right[i] + .145f * s.up[i] - .825f * s.forward[i];
            };
            const float intensity = .94f + .045f * std::sin(17.f * phase + (side < 0.f ? 1.1f : -1.1f));
            GRAPHICS::DRAW_LIGHT_WITH_RANGE({axis(0), axis(1), axis(2)},
                87, 192, 255, .62f + .72f * thrust, intensity * thrust);
        }
    }

public:
    using Send = uint32_t (*)(const Sample*, uint32_t, float);
    struct Renderer { Send v1 = nullptr, v2 = nullptr; };
    bool visible() const { return sent_; }
    void tick(Renderer renderer, Vehicle car, float thrust, uint64_t now, bool parked = false,
              float wings = 0.f, float burner = 0.f) {
        const auto send = renderer.v2 ? renderer.v2 : renderer.v1;
        if (!send) return;
        if (car != owner_) {
            if (sent_) send(nullptr, 0, 0.f);
            sent_ = false;
            owner_ = car;
            supported_ = car.valid() && detail::supported() &&
                nativeExists(0x805BFB3500369134ull) && nativeExists(0x1880CDE50DEC38DBull) &&
                nativeExists(0x8F49AC9944BF22DDull);
            glow_ = supported_ && nativeExists(0xF206D80B2D261FB3ull);
        }
        if (!supported_) return;
        Sample pose{};
        if (thrust >= 0.f && thrust <= 1.f && capture(car, pose, parked, now, renderer.v2 != nullptr)) {
            // Never leave even a residual exhaust or light on a riderless
            // scooter. Still submit the rigid attachment during an ejection.
            if (parked) { heat_ = 0.f; sampled_ = now; }
            const float power = parked ? 0.f : spool(thrust, now);
            // Both versions use the same 112-byte pose. The unused steering
            // cell carries the eased hinge travel.
            pose.steer_rad = !parked && wings >= 0.f && wings <= 1.f ? wings : 0.f;
            // No rolling meshes in this accessory. Reuse its unused travel
            // cell for the afterburner plume only while applying flight thrust.
            pose.travel_m = !parked && thrust > 0.f && burner >= 0.f && burner <= 1.f ? burner : 0.f;
            sent_ = send(&pose, sizeof(pose), power) == 1;
            if (sent_ && glow_ && power > .05f) glow(pose, power, now);
        } else if (sent_) {
            send(nullptr, 0, 0.f);
            sent_ = false;
        }
    }
};
} // namespace emoto
