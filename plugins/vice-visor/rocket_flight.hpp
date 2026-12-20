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
        float burner{};                      // mapped handbrake, verified in air only
        float height = -1.f;                 // metres above ground, -1 if unknown
        bool grounded{};
        std::uint64_t now{};                 // monotonic milliseconds
    };
    struct Output {
        bool apply{};
        Vec3 velocity{}, direction{};        // world velocity and horizontal nose
        float turn{}, bank{};                // degrees/s and degrees, positive right
        float thrust{}, dt{};                // plume intensity and elapsed seconds
        float burner{}, nose{};              // 0..1, pitch angle in radians
    };
    static constexpr float departure = 4.f;  // initial climb with centered stick
    static constexpr float ceiling = 42.f;   // existing full-pitch ceiling in metres

    bool flying() const { return flying_; }
    void reset() { *this = RocketFlight{}; }

    Output step(const Input& in) {
        const float speed = planar(in.velocity);
        // A discontinuity larger than the whole telemetry range in a single
        // tick is a corrupt sample. No absolute horizontal speed is commanded.
        if (!valid(in) || !std::isfinite(speed) ||
            (primed_ && in.now > last_ && in.now - last_ <= 120 &&
             std::abs(speed - last_speed_) > 1000.f)) {
            reset();
            return {};
        }
        // No accumulated thrust after a hitch or pause. Keep an existing
        // flight airborne, but restart control from the observed posture.
        if (!primed_ || in.now < last_ || in.now - last_ > 120) {
            if (flying_ && !in.grounded) {
                seed_heading(in.forward);
                burner_ = 0.f;
                last_z_ = in.velocity.z;
                if (in.height >= 0.f) altitude_ = in.height;
            } else reset();
            primed_ = true;
            last_ = in.now;
            last_speed_ = speed;
            return {};
        }
        if (last_ == in.now) return {};
        last_speed_ = speed;
        const float dt = float(in.now - last_) * .001f;
        last_ = in.now;
        // The neutral band also prevents a slightly off-center stick from
        // cancelling takeoff or introducing a long, unintended descent.
        constexpr float dead = .10f;
        const float pitch = std::abs(in.pitch) <= dead ? 0.f :
            std::copysign((std::abs(in.pitch) - dead) / (1.f - dead), in.pitch);
        const bool powered = in.throttle >= .65f && in.brake <= .05f && pitch >= 0.f;
        if (in.grounded && !powered) {
            burner_ = 0.f;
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
            departing_ = true;
            flying_ = true;
        }

        const float gas = in.throttle;
        const float brake = in.brake > .05f ? in.brake : 0.f;
        const float tick = std::fmin(.05f, dt);
        // Deliberate two-control boost. Ramp the extra forward thrust in,
        // cut it immediately on release or braking, never recover lost time.
        const bool boost = !in.grounded && in.height >= .85f &&
            gas >= .65f && !brake && in.burner >= .5f;
        burner_ = boost ? std::fmin(1.f, burner_ + tick * 5.f) : 0.f;
        // Integrate the filtered stick over this exact interval. Slower
        // turns at high speed limit side force and keep stick reversals soft.
        constexpr float response = .14f;
        const float steer = std::abs(in.steer) <= .06f ? 0.f :
            std::copysign((std::abs(in.steer) - .06f) / .94f, in.steer);
        const float desired = steer * 1.65f / (1.f + speed * speed / 680.f);
        const float delta = (desired - yaw_) * (1.f - std::exp(-tick / response));
        // Bound the lateral impulse too, including residual yaw after a
        // sudden change in measured road speed at takeoff.
        const float max_turn = 22.f * tick / std::fmax(1.f, speed);
        const float angle = std::fmin(max_turn, std::fmax(-max_turn, desired * tick - delta * response));
        yaw_ += delta;
        const float cs = std::cos(angle), sn = std::sin(angle);
        const auto rotate = [cs, sn](Vec3 v) -> Vec3 {
            return {v.x * cs + v.y * sn, v.y * cs - v.x * sn, 0.f};
        };
        heading_ = rotate(heading_);
        const float length = planar(heading_);
        heading_.x /= length;
        heading_.y /= length;

        // Rotate actual momentum with the turn. The original plenum has
        // a 15 m/s² budget including slip correction. Afterburner adds up
        // to 15 m/s² straight along the nose, without changing the turn cap.
        Vec3 v = rotate(in.velocity);
        if (brake || gas <= 1.f / 3.f) {
            const float decel = brake ? 10.f + 15.f * brake : 4.f * (1.f - 3.f * gas);
            const float keep = speed > 0.f ? std::fmax(0.f, 1.f - decel * tick / speed) : 0.f;
            v.x *= keep;
            v.y *= keep;
        } else {
            const float power = 15.f * (1.5f * gas - .5f);
            const float slip = v.x * heading_.y - v.y * heading_.x;
            const float scrub = std::fmin(10.f, std::fmax(-10.f, slip * 4.f));
            const float scale = tick * 15.f / std::fmax(15.f, std::hypot(power, scrub));
            const float forward = power * scale + 15.f * burner_ * tick;
            v.x += forward * heading_.x - scrub * heading_.y * scale;
            v.y += forward * heading_.y + scrub * heading_.x * scale;
        }
        const float horizontal = planar(v);

        // Keep a relative height estimate through missing ground probes.
        // Ease into a ceiling without commanding a dive when crossing a cliff.
        if (in.height >= 0.f) altitude_ = in.height;
        else if (in.grounded) altitude_ = 0.f;
        else altitude_ = std::fmax(0.f, altitude_ + .5f * (last_z_ + in.velocity.z) * dt);
        const float headroom = ceiling - altitude_;
        const float climb = std::fmin(10.f, std::fmax(0.f, 1.3f * headroom));
        const float sink = std::fmin(7.f, 1.3f + altitude_);
        // On launch clear the road, then hold level even when coasting.
        // A pilot pitch or brake command cancels automatic departure for
        // this flight. Re-centering never seeks an old altitude.
        if (pitch || brake || altitude_ >= departure - .05f) departing_ = false;
        const float demand = brake ? -3.f - 4.f * brake :
            departing_ ? std::fmin(4.5f, 1.8f * (departure - altitude_)) :
            pitch * (pitch < 0.f ? 7.f : 10.f);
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
        out.burner = burner_;
        out.nose = .024f * (v.z - .5f * gravity);
        out.dt = dt;
        return out;
    }

private:
    bool primed_{}, flying_{}, departing_{};
    std::uint64_t last_{};
    Vec3 heading_{};
    float yaw_{}, altitude_{}, last_z_{}, last_speed_{}, burner_{};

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
            std::abs(v.z) <= 40.f &&
            in.burner >= 0.f && in.burner <= 1.f &&
            in.throttle >= 0.f && in.throttle <= 1.f && in.brake >= 0.f && in.brake <= 1.f &&
            std::abs(in.steer) <= 1.f && std::abs(in.pitch) <= 1.f &&
            (in.height == -1.f || (in.height >= 0.f && in.height <= 10000.f));
    }
};

} // namespace visor
