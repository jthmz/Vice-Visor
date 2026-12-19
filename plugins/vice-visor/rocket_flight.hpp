#pragma once
#include <cmath>
#include <cstdint>

namespace visor {

// One flight per explicitly selected scooter. The caller owns the vehicle,
// collision and rider checks and calls reset() on interruption or disarm.
// No entity references, game natives, gravity overrides or position writes.
class RocketFlight {
public:
    struct Vec3 { float x{}, y{}, z{}; };
    struct Input {
        Vec3 velocity{}, forward{};          // world metres/s and unit nose vector
        float throttle{}, brake{};           // 0..1
        float steer{}, pitch{};              // -1..1, positive right and climb
        float height = -1.f;                 // metres above ground, -1 if unknown
        bool grounded{};
        std::uint64_t now{};                 // monotonic milliseconds
    };
    struct Output {
        bool apply{};
        Vec3 velocity{}, direction{};        // world velocity and horizontal nose
        float turn{}, bank{};                // degrees/s and degrees, positive right
        float thrust{}, dt{};                // plume intensity and elapsed seconds
    };
    static constexpr float top_speed = 48.f; // horizontal m/s
    static constexpr float ceiling = 18.f;   // neutral pitch, metres above ground

    bool flying() const { return flying_; }
    void reset() { *this = RocketFlight{}; }

    Output step(const Input& in) {
        if (!valid(in)) {
            reset();
            return {};
        }
        // No accumulated thrust after a hitch or pause. Keep an existing
        // flight airborne, but restart control from the observed posture.
        if (!primed_ || in.now < last_ || in.now - last_ > 120) {
            if (flying_ && !in.grounded) {
                seed_heading(in.forward);
                last_z_ = in.velocity.z;
                if (in.height >= 0.f) altitude_ = in.height;
            } else reset();
            primed_ = true;
            last_ = in.now;
            return {};
        }
        if (last_ == in.now) return {};
        const float dt = float(in.now - last_) * .001f;
        last_ = in.now;
        const bool powered = in.throttle >= .65f && in.brake <= .05f && in.pitch > -.5f;
        if (in.grounded && !powered) {
            flying_ = false;
            return {};
        }
        const bool takeoff = !flying_;
        if (takeoff) {
            // An ordinary jump or a curb with the pedals released must not
            // engage flight. Prime heading from the real chassis each launch.
            if (!powered || !in.grounded) return {};
            seed_heading(in.forward);
            altitude_ = 0.f;
            flying_ = true;
        }

        const float speed = planar(in.velocity);
        const float gas = in.throttle;
        const float brake = in.brake > .05f ? in.brake : 0.f;
        // Integrate the filtered stick over this exact interval. Slower
        // turns at high speed limit side force and keep stick reversals soft.
        constexpr float response = .14f;
        const float steer = std::abs(in.steer) <= .06f ? 0.f :
            std::copysign((std::abs(in.steer) - .06f) / .94f, in.steer);
        const float desired = steer * 1.65f / (1.f + speed * speed / 680.f);
        const float delta = (desired - yaw_) * (1.f - std::exp(-dt / response));
        const float angle = desired * dt - delta * response;
        yaw_ += delta;
        const float cs = std::cos(angle), sn = std::sin(angle);
        const auto rotate = [cs, sn](Vec3 v) -> Vec3 {
            return {v.x * cs + v.y * sn, v.y * cs - v.x * sn, 0.f};
        };
        heading_ = rotate(heading_);
        const float length = planar(heading_);
        heading_.x /= length;
        heading_.y /= length;

        // Rotate momentum with the turn, then steer the remaining drift
        // towards the nose with a bounded change in horizontal velocity.
        Vec3 v = rotate(in.velocity);
        const float target = brake ? 0.f : top_speed * gas;
        const float limit = brake ? 10.f + 15.f * brake : target > speed ? 15.f : gas > .05f ? 10.f : 4.f;
        const Vec3 diff{target * heading_.x - v.x, target * heading_.y - v.y, 0.f};
        const float error = planar(diff);
        const float scale = error > limit * dt ? limit * dt / error : 1.f;
        v.x += diff.x * scale;
        v.y += diff.y * scale;
        const float horizontal = planar(v);
        if (horizontal > top_speed) {
            v.x *= top_speed / horizontal;
            v.y *= top_speed / horizontal;
        }

        // Keep a relative height estimate through missing ground probes.
        // Ease into a ceiling without commanding a dive when crossing a cliff.
        if (in.height >= 0.f) altitude_ = in.height;
        else if (in.grounded) altitude_ = 0.f;
        else altitude_ = std::fmax(0.f, altitude_ + .5f * (last_z_ + in.velocity.z) * dt);
        const float headroom = ceiling + 24.f * std::fmax(0.f, in.pitch) - altitude_;
        const float climb = std::fmin(10.f, std::fmax(0.f, 1.3f * headroom));
        const float sink = std::fmin(7.f, 1.3f + altitude_);
        const float demand = brake ? -3.f - 4.f * brake : (12.f + 10.f * in.pitch) * gas - 4.f;
        const float vertical = std::fmax(-sink, std::fmin(climb, demand));
        // Repay at most gravity's share of the measured loss. A collision
        // or a missed frame cannot build a reserve of upward acceleration.
        const float fall = takeoff ? 0.f : std::fmax(0.f, last_z_ - in.velocity.z);
        const float gravity = std::fmin(fall, 9.81f * dt);
        const float base = in.velocity.z + gravity;
        // Target velocity at the midpoint of the next physics step, so
        // hover doesn't slowly sink on machines with slower script ticks.
        const float goal = vertical + .5f * gravity;
        const float accel = 16.f * dt;
        v.z = base + std::fmax(-accel, std::fmin(accel, goal - base));
        // Clear the suspension from rest even on a high refresh rate display.
        if (in.grounded && powered) v.z = std::fmax(v.z, 3.5f);
        last_z_ = v.z = std::fmax(-7.f, std::fmin(10.f, v.z));

        constexpr float degrees = 57.2957795f;
        Output out{};
        out.apply = true;
        out.velocity = v;
        out.direction = heading_;
        out.turn = degrees * angle / dt;
        out.bank = std::fmax(-28.f, std::fmin(28.f, degrees * std::atan(horizontal * yaw_ / 38.f)));
        out.thrust = brake ? .15f : .25f + .75f * gas;
        out.dt = dt;
        return out;
    }

private:
    bool primed_{}, flying_{};
    std::uint64_t last_{};
    Vec3 heading_{};
    float yaw_{}, altitude_{}, last_z_{};

    static float planar(Vec3 v) { return std::sqrt(v.x * v.x + v.y * v.y); }
    void seed_heading(Vec3 forward) {
        const float length = planar(forward);
        heading_ = {forward.x / length, forward.y / length, 0.f};
        yaw_ = 0.f;
    }
    static bool valid(const Input& in) {
        const auto f = in.forward;
        const float xy = f.x * f.x + f.y * f.y;
        const auto v = in.velocity;
        return xy >= .4f && std::abs(xy + f.z * f.z - 1.f) <= .05f &&
            v.x * v.x + v.y * v.y <= 75.f * 75.f && std::abs(v.z) <= 40.f &&
            in.throttle >= 0.f && in.throttle <= 1.f && in.brake >= 0.f && in.brake <= 1.f &&
            std::abs(in.steer) <= 1.f && std::abs(in.pitch) <= 1.f &&
            (in.height == -1.f || (in.height >= 0.f && in.height <= 10000.f));
    }
};

} // namespace visor
