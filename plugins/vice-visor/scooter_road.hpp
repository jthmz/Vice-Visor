#pragma once
#include "rocket_road.hpp"
#include <cstdio>

namespace visor {

// Session ownership, full model key and driver identity belong to Controls.
// This adapter retains no handle, and writes no persistent vehicle settings.
class ScooterRoad {
    using Phase = RocketRoad::Phase;
    RocketRoad road_{};
    bool armed_ = false, grip_ = false, released_ = false;
    bool staged_ = false, spun_ = false;
    std::uint32_t interrupted_ = 0, recovery_ = 0;
    std::uint32_t last_ = 0;
    std::uint64_t wall_ = 0;
    Phase phase_ = Phase::Idle;
    float thrust_ = 0.f, peak_ = 0.f;
    unsigned pushes_ = 0;
    static constexpr std::uint64_t world_speed = 0x95BE623A0D24F67Eull;

    static bool live(Ped p, Vehicle car) {
        return !(PED::IS_PED_DEAD_OR_DYING(p, FALSE) & 0xff) &&
               !(ENTITY::IS_ENTITY_DEAD(car) & 0xff) && !(ENTITY::IS_ENTITY_IN_WATER(car) & 0xff);
    }
    static bool upright(Ped p, Vehicle car) {
        return !(PED::IS_PED_RAGDOLL(p) & 0xff) &&
               ENTITY::GET_ENTITY_UPRIGHT_VALUE(car) >= .70f;
    }
    static bool contact(Vehicle car) {
        return !(ENTITY::IS_ENTITY_IN_AIR(car) & 0xff) &&
               (VEHICLE::IS_VEHICLE_ON_ALL_WHEELS(car) & 0xff);
    }
    void idle() {
        road_.reset();
        phase_ = Phase::Idle;
        thrust_ = 0.f;
    }
    // A missing wheel or a brief contact pulse is not a disarm. Preserve the
    // spool while the suspension settles but never write through an impact,
    // a gap or an airborne frame. No elapsed thrust is repaid on recovery.
    void suspend(std::uint32_t elapsed, bool chatter = false) {
        if (interrupted_ < 160) interrupted_ += elapsed;
        if (interrupted_ >= 160) return idle();
        // Debounce the drive lamp only for a momentary lost wheel. A real
        // jump, collision or roll cuts the plume and drive indication now.
        if (chatter && phase_ == Phase::Drive && interrupted_ <= 80) {
            thrust_ *= std::exp(-float(elapsed) / 100.f);
        } else {
            phase_ = Phase::Idle;
            thrust_ = 0.f;
        }
    }

public:
    bool armed() const { return armed_; }
    bool grip() const { return grip_; }
    void interrupt() {
        idle();
        recovery_ = 60;
        last_ = static_cast<std::uint32_t>(MISC::GET_GAME_TIMER());
        wall_ = GetTickCount64();
    }
    float thrust() const { return thrust_; }
    std::uint32_t sample() const {
        if (grip_) return phase_ == Phase::Idle ? 222u : 223u;
        if (phase_ == Phase::Burnout) return 221u;
        return phase_ == Phase::Idle ? 219u : 220u;
    }

    static bool supported() {
        constexpr std::uint64_t required[] = {
            0xACD84A9C13C36472ull, 0x582C0998B0981713ull, // controls, timer
            0x7736AFC7CCE82124ull, 0xA7E3A4AAB81B1688ull, // rider, ragdoll
            0x18AFB44582A4E077ull, 0x53BB98DC221A3EDAull, // dead, water
            0xB7CB1BED799F158Eull, 0x0430B50DC8065BD9ull, // camera, fade
            0xB68DFF497791C813ull, 0xD69AB11FF2A2EE6Aull, // airborne, wheels
            0x38B06F0020E78AE1ull, 0xAE9F3C41A9C67419ull, // impact, upright
            0x03F9F3B7C0AFD657ull, 0xA44F6468DBED263Full, // burnout, forward
            world_speed, 0x91692E90E3664484ull            // read/write velocity
        };
        for (const auto key : required) if (!nativeExists(key)) return false;
        return true;
    }
    static bool launchable(Ped player, Vehicle car) {
        return live(player, car) && upright(player, car) && contact(car) &&
               !(ENTITY::HAS_ENTITY_COLLIDED_WITH_ANYTHING(car) & 0xff);
    }

    void arm(bool grip = false) {
        *this = ScooterRoad{};
        armed_ = true;
        grip_ = grip;
        last_ = static_cast<std::uint32_t>(MISC::GET_GAME_TIMER());
        wall_ = GetTickCount64();
        const float gas = PAD::GET_CONTROL_NORMAL(0, 0x5B9FD4E2u);
        released_ = gas >= 0.f && gas <= .1f;
    }
    void finish() {
        if (!armed_) return;
        char line[180]{};
        std::snprintf(line, sizeof(line),
            "Vice Visor / Boomazoom road jets / %s ended / measured peak %.1f mph / %u pushes / burnout %s",
            grip_ ? "Grip" : "Street", peak_ / RocketRoad::mph, pushes_, spun_ ? "confirmed" : "unconfirmed");
        logLine(line);
        *this = ScooterRoad{};
    }

    bool step(Ped player, Vehicle car) {
        const float exit = PAD::GET_CONTROL_NORMAL(0, 0xFEFAB9B4u);
        if (!armed_ || !live(player, car) || !(exit >= 0.f && exit <= .05f)) return false;
        const auto now = static_cast<std::uint32_t>(MISC::GET_GAME_TIMER());
        const auto wall = GetTickCount64();
        const auto elapsed = now - last_;
        if (!elapsed && wall >= wall_ && wall - wall_ <= 120) return true;
        const bool fresh = elapsed && elapsed <= 120 && wall >= wall_ && wall - wall_ <= 120;
        last_ = now;
        wall_ = wall;
        if (!fresh || !(CAM::IS_GAMEPLAY_CAM_RENDERING() & 0xff) || !(CAM::IS_SCREEN_FADED_IN() & 0xff)) {
            if (recovery_) recovery_ = 60;
            idle();
            return true;
        }

        RocketRoad::Input in{};
        in.throttle = PAD::GET_CONTROL_NORMAL(0, 0x5B9FD4E2u);
        if (in.throttle >= 0.f && in.throttle <= .1f) released_ = true;
        if (!released_) {
            idle();
            return true;
        }
        if (!upright(player, car) || (ENTITY::HAS_ENTITY_COLLIDED_WITH_ANYTHING(car) & 0xff)) {
            recovery_ = 60;
            suspend(elapsed);
            return true;
        }
        in.brake = PAD::GET_CONTROL_NORMAL(0, 0x6E1F639Bu);
        in.handbrake = PAD::GET_CONTROL_NORMAL(0, 0x65D24C98u);
        const bool air = (ENTITY::IS_ENTITY_IN_AIR(car) & 0xff) != 0;
        if (air || !(VEHICLE::IS_VEHICLE_ON_ALL_WHEELS(car) & 0xff)) {
            if (recovery_) recovery_ = 60;
            if (in.throttle >= .65f && in.throttle <= 1.f && in.brake >= 0.f && in.brake <= .05f &&
                in.handbrake >= 0.f && in.handbrake <= .05f) suspend(elapsed, !air);
            else idle();
            return true;
        }
        if (recovery_ > elapsed) {
            recovery_ -= elapsed;
            suspend(elapsed);
            return true;
        }
        recovery_ = interrupted_ = 0;
        in.grounded = true;
        in.elapsed_ms = elapsed;
        in.steer = PAD::GET_CONTROL_NORMAL(0, 0xF1E2852Cu);
        in.grip = grip_;
        in.burnout = (VEHICLE::IS_VEHICLE_IN_BURNOUT(car) & 0xff) != 0;
        const auto f = ENTITY::GET_ENTITY_FORWARD_VECTOR(car);
        // As in ScooterRocket: two-cell vehicle handle, world coordinates.
        const auto v = vh::invoke<Vector3>(world_speed, car, FALSE);
        in.forward = {f.x, f.y, f.z};
        in.velocity = {v.x, v.y, v.z};
        const auto out = road_.step(in);
        phase_ = out.phase;
        thrust_ = out.thrust;
        if (!staged_ && phase_ == Phase::Staging) {
            staged_ = true;
            logLine("Vice Visor / Boomazoom road jets / brake launch staged");
        }
        if (!spun_ && phase_ == Phase::Burnout) {
            spun_ = true;
            logLine("Vice Visor / Boomazoom road jets / game reported wheelspin");
        }
        if (out.apply) {
            ENTITY::SET_ENTITY_VELOCITY(car, {out.velocity.x, out.velocity.y, v.z});
            if (++pushes_ == 1) logLine(grip_ ? "Vice Visor / Boomazoom road jets / Grip engaged"
                                             : "Vice Visor / Boomazoom road jets / Street engaged");
        }
        if (phase_ == Phase::Drive && out.measured > peak_) peak_ = out.measured;
        return true;
    }
};

} // namespace visor
