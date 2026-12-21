#pragma once
#include "rocket_flight.hpp"
#include <cstdio>

namespace visor {

// Only Controls' current, revalidated Boomazoom driver may call step().
// Takeoff changes velocity, never position, collision flags or world gravity.
class ScooterRocket {
    RocketFlight flight_{};
    bool armed_ = false, released_ = false;
    uint32_t last_ = 0, sample_ = 216, recovery_ = 0;
    uint64_t clock_ = 0;
    float thrust_ = 0.f, burner_ = 0.f, peak_ = 0.f, launch_z_ = 0.f, climb_ = 0.f;
    float peak_total_ = 0.f, peak_climb_ = 0.f, peak_nose_ = 0.f;
    uint64_t next_sample_ = 0;
    bool burning_ = false;
    bool airborne_ = false;
    unsigned launches_ = 0;
    static constexpr uint64_t world_speed = 0x95BE623A0D24F67Eull;

    // The pods carry two hinged wings and auxiliary skids. Leave the
    // scooter's real tyres, suspension and contact probes entirely stock.
    // Game-clock milliseconds make reversal continuous across tick rates.
    static constexpr uint32_t full_stroke = 1200;
    uint32_t stroke_ = 0, hold_ms_ = 0;
    bool opening_ = false;
    void stow() {
        stroke_ = 0;
        hold_ms_ = 0;
        opening_ = false;
    }
    void hinges(bool air, float clearance, float vz, uint32_t elapsed) {
        // Use the live probe, never the altitude fallback used for flight.
        // A bad contact reading must not put the skids through the road.
        if (!air || !std::isfinite(vz)) return stow();
        if (!(clearance > 0.f && clearance <= 10000.f)) {
            // A streaming seam can drop the probe for a few frames. Hold
            // fully open hardware only against recently verified clearance.
            // Never start deploying or extend a partially open wing blind.
            if (stroke_ == full_stroke && elapsed < hold_ms_) {
                hold_ms_ -= elapsed;
                return;
            }
            return stow();
        }
        // Allow a full 400 ms to fold before touchdown. The wider opening
        // threshold avoids oscillation when coasting close to the surface.
        const float sink = std::fmax(0.f, -vz);
        hold_ms_ = clearance > 3.f + .75f * sink ? 160u : 0u;
        if (clearance <= .55f + .5f * sink) opening_ = false;
        else if (clearance >= .85f + .65f * sink) opening_ = true;
        if (opening_) {
            const auto step = elapsed * 2u; // 600 ms to full extension
            stroke_ = step < full_stroke - stroke_ ? stroke_ + step : full_stroke;
        } else {
            const auto step = elapsed * 3u;
            stroke_ = step < stroke_ ? stroke_ - step : 0u;
        }
    }

    static bool live(Ped p, Vehicle v) {
        return !(PED::IS_PED_DEAD_OR_DYING(p, FALSE) & 0xff) &&
            !(ENTITY::IS_ENTITY_DEAD(v) & 0xff) && !(ENTITY::IS_ENTITY_IN_WATER(v) & 0xff);
    }
    static bool upright(Ped p, Vehicle v) {
        return !(PED::IS_PED_RAGDOLL(p) & 0xff) &&
            ENTITY::GET_ENTITY_UPRIGHT_VALUE(v) >= .5f;
    }

    void idle(bool keep_pose = false) {
        if (!keep_pose) stow();
        thrust_ = burner_ = 0.f;
        sample_ = 216;
    }

public:
    // Optional runner export. The scooter is a road vehicle, so the native
    // driving layer can swallow the lean axis before a plugin gets it.
    using PitchInput = float (*)();
    inline static PitchInput pilot_pitch = nullptr;
    inline static bool flight_test = false;
    bool armed() const { return armed_; }
    float thrust() const { return thrust_; }
    float burner() const { return burner_; }
    float wings() const {
        const float t = float(stroke_) / float(full_stroke);
        return t * t * (3.f - 2.f * t);
    }
    uint32_t sample() const { return sample_; }
    void interrupt() {
        flight_.reset();
        recovery_ = 80;
        idle();
        last_ = static_cast<uint32_t>(MISC::GET_GAME_TIMER());
    }

    // Alt+Tab can leave the simulation running. Keep the hinge on a
    // verified airborne ride, but never carry a control sample across it.
    void suspend(Ped p, Vehicle car) {
        if (!upright(p, car) || (ENTITY::HAS_ENTITY_COLLIDED_WITH_ANYTHING(car) & 0xff))
            return interrupt();
        last_ = static_cast<uint32_t>(MISC::GET_GAME_TIMER());
        if (!(ENTITY::IS_ENTITY_IN_AIR(car) & 0xff) && (VEHICLE::IS_VEHICLE_ON_ALL_WHEELS(car) & 0xff))
            flight_.reset();
        else
            flight_.suspend();
        idle(flight_.flying());
    }

    static bool supported() {
        constexpr uint64_t required[] = {
            0xACD84A9C13C36472ull, 0x582C0998B0981713ull, // mapped controls, simulation clock
            0x7736AFC7CCE82124ull, 0xA7E3A4AAB81B1688ull, // rider health, ragdoll
            0x18AFB44582A4E077ull, 0x53BB98DC221A3EDAull, // vehicle health, water
            0xB7CB1BED799F158Eull, 0x0430B50DC8065BD9ull, // gameplay camera, fade
            0xB68DFF497791C813ull, 0xD69AB11FF2A2EE6Aull, // airborne, wheel contact
            0x38B06F0020E78AE1ull, 0xAE9F3C41A9C67419ull, // impact, upright
            0x5F709C16F2C4A451ull, 0xA44F6468DBED263Full, // clearance, nose
            0x6C660BB25792A0F9ull, world_speed, // position, world velocity
            0x91692E90E3664484ull, 0x0121BBE16337CEB2ull // velocity, attitude
        };
        for (auto key : required) if (!nativeExists(key)) return false;
        return true;
    }
    static bool launchable(Ped p, Vehicle car) {
        return live(p, car) && upright(p, car) && !(ENTITY::IS_ENTITY_IN_AIR(car) & 0xff) &&
            !(ENTITY::HAS_ENTITY_COLLIDED_WITH_ANYTHING(car) & 0xff) &&
            (VEHICLE::IS_VEHICLE_ON_ALL_WHEELS(car) & 0xff);
    }
    void arm() {
        *this = ScooterRocket{};
        armed_ = true;
        last_ = static_cast<uint32_t>(MISC::GET_GAME_TIMER());
        // Opening the menu at full road throttle must not launch the rider.
        const float gas = PAD::GET_CONTROL_NORMAL(0, 0x5B9FD4E2u);
        released_ = gas >= 0.f && gas <= .1f;
    }
    void finish() {
        if (!armed_) return;
        char text[160]{};
        std::snprintf(text, sizeof(text),
            "Vice Visor / Boomazoom flight ended / %u lift requests / peak horizontal %.1f mph / climb %.1f m",
            launches_, peak_ / .44704f, climb_);
        logLine(text);
        std::snprintf(text, sizeof(text),
            "Vice Visor / Boomazoom jet / measured peak %.1f mph / upward %.1f m/s / nose %.1f deg",
            peak_total_ / .44704f, peak_climb_, peak_nose_ * 57.2957795f);
        logLine(text);
        *this = ScooterRocket{};
    }

    // False ends this particular session. Duplicate game-clock ticks and
    // pause screens cannot accumulate thrust for the next frame.
    bool step(Ped p, Vehicle car) {
        const auto now = static_cast<uint32_t>(MISC::GET_GAME_TIMER());
        const auto elapsed = now - last_;
        last_ = now;
        if (!elapsed) return true;
        clock_ += elapsed;
        const float exit = PAD::GET_CONTROL_NORMAL(0, 0xFEFAB9B4u);
        if (!live(p, car) || !(exit >= 0.f && exit <= .05f)) return false;
        if (!(CAM::IS_GAMEPLAY_CAM_RENDERING() & 0xff) || !(CAM::IS_SCREEN_FADED_IN() & 0xff)) {
            idle(flight_.flying());
            return true;
        }
        const bool air = (ENTITY::IS_ENTITY_IN_AIR(car) & 0xff) != 0;
        const bool ground = !air && (VEHICLE::IS_VEHICLE_ON_ALL_WHEELS(car) & 0xff);
        const float z = ENTITY::GET_ENTITY_COORDS(car, FALSE).z;
        if (!(std::abs(z) < 100000.f)) return false;
        if (ground && !flight_.flying()) launch_z_ = z;
        if (ground && airborne_) {
            airborne_ = false;
            logLine("Vice Visor / Boomazoom flight / wheel contact restored");
        }
        // A crash suspends lift without uninstalling jets on a verified
        // rider. Wait for stable ground, seed heading again, then allow
        // previously accepted throttle. Mounts still need a fresh release.
        const auto f = ENTITY::GET_ENTITY_FORWARD_VECTOR(car);
        if (!upright(p, car) ||
            (ENTITY::HAS_ENTITY_COLLIDED_WITH_ANYTHING(car) & 0xff)) {
            interrupt();
            return true;
        }
        if (recovery_) {
            if (!ground || elapsed > 120) recovery_ = 80;
            else recovery_ = elapsed < recovery_ ? recovery_ - elapsed : 0;
            if (recovery_) return true;
        }
        RocketFlight::Input in{};
        in.throttle = PAD::GET_CONTROL_NORMAL(0, 0x5B9FD4E2u);
        if (in.throttle >= 0.f && in.throttle <= .1f) released_ = true;
        if (!released_) return true;
        in.brake = PAD::GET_CONTROL_NORMAL(0, 0x6E1F639Bu);
        in.steer = PAD::GET_CONTROL_NORMAL(0, 0xF1E2852Cu);
        const float stick = pilot_pitch ? pilot_pitch() : 2.f;
        const bool merged = stick >= -1.f && stick <= 1.f;
        in.pitch = !pilot_pitch ? PAD::GET_CONTROL_NORMAL(0, 0x8A81C00Cu) : (merged ? stick : 0.f);
        in.grounded = ground;
        in.now = clock_;
        const float height = ENTITY::GET_ENTITY_HEIGHT_ABOVE_GROUND(car, FALSE);
        if (air && height >= .85f && height <= 10000.f)
            in.burner = PAD::GET_CONTROL_NORMAL(0, 0x65D24C98u); // INPUT_VEH_HANDBRAKE
        // Some ground probes return zero over unloaded terrain. Keep the
        // launch datum as a second limit so a stuck probe can't climb forever.
        const float above_start = z - launch_z_;
        in.height = ground ? 0.f : height > 0.f && height <= 10000.f ? height : -1.f;
        in.above_start = ground ? 0.f : std::fmax(0.f, above_start);
        // The generated 0.9 wrapper mislabels its first two cells Vector3.
        // VISE 0.5.2 vise_game.hpp documents (entity handle, relative).
        const auto v = vh::invoke<Vector3>(world_speed, car, FALSE);
        in.forward = {f.x, f.y, f.z};
        in.velocity = {v.x, v.y, v.z};
        const bool previous = flight_.flying();
        const auto out = flight_.step(in);
        if (!out.apply) {
            idle(air && flight_.flying());
            return true;
        }
        if (!previous) {
            ++launches_;
            logLine("Vice Visor / Boomazoom flight / lift requested");
        }
        if (air || ground) hinges(air, height, v.z, elapsed);
        thrust_ = out.thrust;
        burner_ = out.burner;
        sample_ = burner_ > 0.f ? 224u : (in.brake > .05f || in.throttle < .1f ? 218u : 217u);
        if (air) {
            if (!airborne_ && above_start > .5f) {
                airborne_ = true;
                logLine("Vice Visor / Boomazoom flight / airborne above launch");
            }
            if (above_start > climb_) climb_ = above_start;
            const float speed = std::sqrt(v.x * v.x + v.y * v.y);
            if (speed > peak_) peak_ = speed;
            const float total = std::hypot(speed, v.z);
            peak_total_ = std::fmax(peak_total_, total);
            peak_climb_ = std::fmax(peak_climb_, v.z);
            peak_nose_ = std::fmax(peak_nose_, std::asin(std::fmin(1.f, f.z)));
            // Rotation order 2, radians. Level both wheels for touchdown.
            const float bank = in.height >= 0.f && in.height < 2.f ? in.height * .5f : 1.f;
            // The road chassis ejects its rider on a near-vertical wheelie.
            // Vector thrust through the full 90 degrees but ease the seat
            // to 42. Even at full bank, up.z stays above 0.61. Never force
            // the rider into the seat or change their ragdoll settings.
            const float seat = .733038286f * std::sin(out.nose) * bank;
            const Vector3 angle{seat, out.bank * .017453293f * bank,
                                std::atan2(-out.direction.x, out.direction.y)};
            if (clock_ >= next_sample_ || (burner_ > 0.f) != burning_) {
                next_sample_ = clock_ + (flight_test ? 200 : 1000);
                burning_ = burner_ > 0.f;
                char text[208]{};
                std::snprintf(text, sizeof(text),
                    "Vice Visor / Boomazoom jet / %s pitch=%.2f / nose=%.1f target=%.1f / mph=%.1f vz=%.1f clearance=%.1f / wings=%.2f burner=%.2f",
                    merged ? "pad" : pilot_pitch ? "paused" : "native", in.pitch, std::asin(std::fmin(1.f, std::fmax(-1.f, f.z))) * 57.2957795f,
                    seat * 57.2957795f, total / .44704f, v.z, in.height, wings(), burner_);
                logLine(text);
                if (flight_test) {
                    // Measured travel bearing and horizontal speed, before
                    // the next velocity write. Bearing is undefined in hover.
                    std::snprintf(text, sizeof(text),
                        "Vice Visor / Boomazoom path / ms=%llu steer=%.3f xy=%.2f bearing=%.2f thrustPitch=%.1f bank=%.1f",
                        static_cast<unsigned long long>(clock_), in.steer, speed,
                        speed > .5f ? std::atan2(v.x, v.y) * 57.2957795f : -999.f,
                        out.nose * 57.2957795f, out.bank);
                    logLine(text);
                }
            }
            ENTITY::SET_ENTITY_ROTATION(car, angle, 2, TRUE);
        }
        ENTITY::SET_ENTITY_VELOCITY(car, {out.velocity.x, out.velocity.y, out.velocity.z});
        return true;
    }
};
} // namespace visor
