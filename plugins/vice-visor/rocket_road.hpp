#pragma once
#include <cmath>
#include <cstdint>

namespace visor {

// Horizontal thrust for a grounded Boomazoom. The donor retains its tyres,
// brakes, wheel spin, suspension and steering. No orientation or height target.
class RocketRoad {
public:
    struct Vec3 { float x{}, y{}, z{}; };
    struct Input {
        Vec3 velocity{}, forward{};
        float throttle{}, brake{}, handbrake{}, steer{};
        bool grounded{}, burnout{}, grip{};
        std::uint32_t elapsed_ms{};
    };
    enum class Phase { Idle, Staging, Burnout, Drive };
    struct Output {
        Phase phase = Phase::Idle;
        bool apply{};
        Vec3 velocity{};
        float thrust{}, measured{};
    };
    static constexpr float mph = .44704f, target = 125.f * mph;

    void reset() { *this = {}; }

    Output step(const Input& in) {
        const auto v = in.velocity, f = in.forward;
        const float xy = f.x * f.x + f.y * f.y;
        const float speed = std::sqrt(v.x * v.x + v.y * v.y);
        if (!(in.grounded && in.elapsed_ms && in.elapsed_ms <= 120 &&
              in.throttle >= .65f && in.throttle <= 1.f && in.brake >= 0.f && in.brake <= 1.f &&
              in.handbrake >= 0.f && in.handbrake <= .05f && std::abs(in.steer) <= 1.f &&
              std::abs(xy + f.z * f.z - 1.f) <= .03f && std::abs(f.z) <= .32f &&
              speed <= 85.f && std::abs(v.z) <= 1.5f + .32f * speed))
            return idle();

        const float length = std::sqrt(xy);
        const float x = f.x / length, y = f.y / length;
        const float forward = v.x * x + v.y * y, across = v.x * y - v.y * x;
        const float slip = std::abs(across);
        if (forward < 0.f || slip > .4f + .22f * forward) return idle();

        // The game decides whether a brake stand actually spins the wheels.
        // Show a spool while staging, never push against a brake, and never
        // set a sticky burnout flag. Grip waits for clean rolling contact.
        const float dt = .001f * (in.elapsed_ms < 50 ? in.elapsed_ms : 50);
        if (in.brake > .05f || in.burnout) {
            if (in.grip || speed > 2.f || std::abs(in.steer) > .35f) return idle();
            spool_ = std::fmin(.8f, spool_ + 2.5f * dt);
            Output out{};
            out.phase = in.burnout ? Phase::Burnout : Phase::Staging;
            out.thrust = (.2f + .75f * spool_) * in.throttle;
            out.measured = speed;
            return out;
        }

        // Keep corrections gentle at speed. Back out for large steering
        // inputs, yaw or sideways slip, even if the stick is already neutral.
        const float fast = ease((speed - 10.f) / 35.f);
        const float cut = .52f - .30f * fast;
        const float turn = 1.f - ease((std::abs(in.steer) - .055f) / (cut - .055f));
        const float slip_limit = .40f + .10f * forward;
        const float traction = 1.f - ease((slip / slip_limit - (in.grip ? .10f : .30f)) /
                                         (in.grip ? .90f : .70f));
        if (turn <= 0.f || traction <= 0.f) return idle();

        // Street kicks harder off the line. Grip brings power in more
        // gradually and removes at most 4 m/s² of sideways slip. Both
        // use current speed as the baseline on every script tick.
        const float gas = (in.throttle - .5f) * 2.f;
        spool_ = std::fmin(1.f, spool_ + dt * (in.grip ? 2.5f : 5.f));
        const float load = (.20f + .80f * spool_) * gas * turn;
        const float strength = (in.grip ? 13.f + 5.f * fast : 18.f) * load * traction;
        const float room = target * in.throttle - speed;
        Output out{};
        out.measured = speed;
        if (room < -1.f) return idle();
        out.phase = Phase::Drive;
        out.thrust = std::fmax(.15f, load * traction);
        if (room <= 0.f) return out; // Keep exhaust at cruise, never force a slowdown.
        const float add = std::fmin(room, dt * strength);
        const float scrub = in.grip ? std::copysign(std::fmin(slip * 4.f, 4.f) * dt * turn * gas, across) : 0.f;
        out.velocity = {v.x + add * x - scrub * y, v.y + add * y + scrub * x, v.z};
        out.apply = add > 0.f;
        return out;
    }

private:
    float spool_ = 0.f;
    Output idle() { reset(); return {}; }
    static float ease(float t) {
        t = std::fmax(0.f, std::fmin(t, 1.f));
        return t * t * (3.f - 2.f * t);
    }
};

} // namespace visor
