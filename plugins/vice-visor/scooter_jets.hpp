#pragma once

// Include after emoto.hpp. Only Controls' armed Boomazoom supplies a ride.
// The renderer receives axes and scalar thrust, never an entity reference.
namespace emoto {
class ScooterJets {
    Vehicle owner_{};
    bool supported_ = false, glow_ = false, sent_ = false;

    static bool capture(Vehicle car, Sample& s) {
        using namespace detail;
        DWORD process = 0;
        const auto window = GetForegroundWindow();
        if (!window || !GetWindowThreadProcessId(window, &process) || process != GetCurrentProcessId() ||
            !(MISC::GET_FRAME_TIME() > 0.f) || !(CAM::IS_GAMEPLAY_CAM_RENDERING() & 0xff) ||
            !(CAM::IS_SCREEN_FADED_IN() & 0xff) || (CAM::IS_FIRST_PERSON_AIM_CAM_ACTIVE() & 0xff))
            return false;
        if (!(ENTITY::DOES_ENTITY_EXIST(car) & 0xff) || !(ENTITY::IS_ENTITY_A_VEHICLE(car) & 0xff) ||
            (ENTITY::IS_ENTITY_DEAD(car) & 0xff) || (ENTITY::IS_ENTITY_OCCLUDED(car) & 0xff) ||
            (!(ENTITY::IS_ENTITY_VISIBLE(car) & 0xff) &&
             !(ENTITY::IS_ENTITY_VISIBLE_TO_SCRIPT(car) & 0xff)) ||
            visor::PaintReport::model_key(car) != visor::Controls::mobility_scooter)
            return false;
        const auto p = local_player();
        if (!p.valid() || VEHICLE::GET_PED_IN_VEHICLE_SEAT(car, -1) != p) return false;
        Pose body, view;
        if (!chassis(car, body) || !camera(body.pos, view, s.fov_deg)) return false;
        s.speed_mps = ENTITY::GET_ENTITY_SPEED(car);
        if (!(s.speed_mps >= 0.f && s.speed_mps <= 220.f)) return false;
        store(s.bike, body.pos); store(s.right, body.right);
        store(s.forward, body.forward); store(s.up, body.up);
        store(s.camera, view.pos); store(s.camera_right, view.right);
        store(s.camera_forward, view.forward); store(s.camera_up, view.up);
        return true;
    }

    // These transient lights illuminate nearby surfaces. Pod geometry and
    // luminous exhaust stay available when the light native is missing.
    static void glow(const Sample& s, float thrust) {
        for (float side : {-0.347f, 0.347f}) {
            const auto axis = [&](unsigned i) {
                return s.bike[i] + side * s.right[i] + .145f * s.up[i] - .825f * s.forward[i];
            };
            GRAPHICS::DRAW_LIGHT_WITH_RANGE({axis(0), axis(1), axis(2)},
                87, 192, 255, 1.25f, .95f * thrust);
        }
    }

public:
    using Send = uint32_t (*)(const Sample*, uint32_t, float);
    void tick(Send send, Vehicle car, float thrust, uint64_t now) {
        if (!send) return;
        if (car != owner_) {
            if (sent_) send(nullptr, 0, 0.f);
            sent_ = false;
            owner_ = car;
            supported_ = car.valid() && detail::supported() && nativeExists(0x7B9BA9DBEBFE7717ull) &&
                nativeExists(0x805BFB3500369134ull) && nativeExists(0x1880CDE50DEC38DBull) &&
                nativeExists(0x8F49AC9944BF22DDull);
            glow_ = supported_ && nativeExists(0xF206D80B2D261FB3ull);
        }
        if (!supported_) return;
        Sample pose{};
        if (thrust >= 0.f && thrust <= 1.f && capture(car, pose)) {
            // Oscillate length only, at 5 Hz, independently of render rate.
            const float power = thrust * (.96f + .04f * std::sin(float(now % 200) * .031415927f));
            sent_ = send(&pose, sizeof(pose), power) == 1;
            if (sent_ && glow_ && power > .05f) glow(pose, power);
        } else if (sent_) {
            send(nullptr, 0, 0.f);
            sent_ = false;
        }
    }
};
} // namespace emoto
