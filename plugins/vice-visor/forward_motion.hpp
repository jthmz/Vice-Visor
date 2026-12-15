#pragma once
#include <cmath>
#include <cstdint>

namespace visor {

// A fresh forward movement sample is a prerequisite for either velocity
// assist. The caller validates the driver's seat, identity and pedals on
// each tick. This helper never writes to the game or retains a handle.
class ForwardMotion {
    bool linked_ = false;
    uint64_t wall_ = 0;
    uint32_t clock_ = 0;
    Vector3 last_{};
    float previous_speed_ = 0.f;
    Vector3 heading_{};
    float lateral_ = 0.f;

public:
    // ViceHook 0.9.0 sdk/natives.h. Probe only when enabling assistance.
    static bool supported() {
        constexpr uint64_t required[] = {
            0x60ED09180606D50Bull, // SET_VEHICLE_FORWARD_SPEED
            0x582C0998B0981713ull, // GET_GAME_TIMER
            0x6C660BB25792A0F9ull, // GET_ENTITY_COORDS
            0xA44F6468DBED263Full, // GET_ENTITY_FORWARD_VECTOR
            0x18AFB44582A4E077ull, // IS_ENTITY_DEAD
            0xB68DFF497791C813ull, // IS_ENTITY_IN_AIR
            0x53BB98DC221A3EDAull, // IS_ENTITY_IN_WATER
            0x38B06F0020E78AE1ull, // HAS_ENTITY_COLLIDED_WITH_ANYTHING
            0xD69AB11FF2A2EE6Aull, // IS_VEHICLE_ON_ALL_WHEELS
            0x03F9F3B7C0AFD657ull, // IS_VEHICLE_IN_BURNOUT
            0x7736AFC7CCE82124ull, // IS_PED_DEAD_OR_DYING
            0xB7CB1BED799F158Eull, // IS_GAMEPLAY_CAM_RENDERING
            0x0430B50DC8065BD9ull, // IS_SCREEN_FADED_IN
        };
        for (const auto id : required) if (!nativeExists(id)) return false;
        return true;
    }

    static bool point(Vector3 p) {
        return std::abs(p.x) < 100000.f && std::abs(p.y) < 100000.f && std::abs(p.z) < 100000.f;
    }

    static float speed(Vehicle car) {
        const float v = ENTITY::GET_ENTITY_SPEED(car);
        return v >= 0.f && v <= 220.f ? v : -1.f;
    }

    // A successful motorcycle sample also measures turning demand. A bike
    // can follow a bend with very little tire slip or stick deflection.
    float lateral_acceleration() const { return lateral_; }

    // On success, elapsed is positive and the result is null. A gap can
    // seed the next sample, but can never be used as a catch-up impulse.
    const char* sample(Ped player, Vehicle car, uint64_t now, float speed, uint32_t& elapsed,
                       bool motorcycle = false) {
        const bool prior = linked_;
        linked_ = false; // Require two fresh poses after any unsafe sample.
        if (speed < .75f) return speed < 0.f ? "bad speed" : "not rolling";
        if (!(CAM::IS_GAMEPLAY_CAM_RENDERING() & 0xff) || !(CAM::IS_SCREEN_FADED_IN() & 0xff) ||
            (PED::IS_PED_DEAD_OR_DYING(player, FALSE) & 0xff) || (ENTITY::IS_ENTITY_DEAD(car) & 0xff))
            return "gameplay inactive";
        if ((ENTITY::IS_ENTITY_IN_AIR(car) & 0xff) || (ENTITY::IS_ENTITY_IN_WATER(car) & 0xff) ||
            !(VEHICLE::IS_VEHICLE_ON_ALL_WHEELS(car) & 0xff)) return "off ground";
        if ((ENTITY::HAS_ENTITY_COLLIDED_WITH_ANYTHING(car) & 0xff) ||
            (VEHICLE::IS_VEHICLE_IN_BURNOUT(car) & 0xff)) return "impact or slip";

        const auto at = ENTITY::GET_ENTITY_COORDS(car, FALSE);
        const auto f = ENTITY::GET_ENTITY_FORWARD_VECTOR(car);
        if (!point(at) || !point(f) || std::abs(f.z) > (motorcycle ? .16f : .35f) ||
            std::abs(f.x * f.x + f.y * f.y + f.z * f.z - 1.f) > .02f) return "bad pose";
        const auto clock = static_cast<uint32_t>(MISC::GET_GAME_TIMER());
        elapsed = clock - clock_;
        const float dx = at.x - last_.x, dy = at.y - last_.y, dz = at.z - last_.z;
        const float along = dx * f.x + dy * f.y + dz * f.z;
        const bool fresh = prior && elapsed && elapsed <= 120 && now >= wall_ && now - wall_ <= 120;
        const float mean = .5f * (speed + previous_speed_);
        const auto previous = heading_;
        heading_ = f;
        previous_speed_ = speed;
        last_ = at;
        clock_ = clock;
        wall_ = now;
        linked_ = true;
        if (!fresh) return "waiting for motion";

        const float dt = static_cast<float>(elapsed) * .001f;
        // Speed alone includes sideways and backward motion. Compare the
        // projected distance with the reported speed and reject abrupt
        // stops, obstructed tires, skids, jumps and teleports.
        const float travel2 = dx * dx + dy * dy + dz * dz;
        if (along < .65f * mean * dt || along > (1.35f * mean + .3f) * dt ||
            along * along < (motorcycle ? .99f : .94f) * travel2 || mean - speed > .18f + 3.f * dt) {
            linked_ = false;
            return "motion mismatch";
        }
        if (motorcycle) {
            const float yaw = std::atan2(previous.x * f.y - previous.y * f.x,
                                         previous.x * f.x + previous.y * f.y);
            lateral_ = std::abs(yaw) * mean / dt;
        }
        return nullptr;
    }
};

} // namespace visor
