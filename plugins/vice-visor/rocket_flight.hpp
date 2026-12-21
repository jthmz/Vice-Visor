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
        float above_start = -1.f;            // independent launch datum, not terrain clearance
    };
    struct Output {
        bool apply{};
        Vec3 velocity{}, direction{};        // world velocity and horizontal nose
        float turn{}, bank{};                // degrees/s and degrees, positive right
        float thrust{}, dt{};                // plume intensity and elapsed seconds
        float burner{}, nose{};              // 0..1, pitch angle in radians
    };
    static constexpr float departure = 4.f;  // initial climb with centered stick
    static constexpr float ceiling = 550.f; // metres above both terrain and takeoff
    static constexpr float vertical = 1.57079632679f;
    static constexpr float full_power = 34.f, extra_power = 38.f; // m/s²

    bool flying() const { return flying_; }
    void reset() { *this = RocketFlight{}; }
    // Use the hitch recovery path to remeasure a live flight on return.
    void suspend() { primed_ = false; }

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
                bias_ = rate_ = 0.f;
                // The seat can be tilted less than the flight path. Recover
                // from the measured direction of travel, not the seat angle.
                if (std::hypot(in.velocity.z, speed) > 2.f)
                    nose_ = std::fmax(-vertical * (2.f / 3.f), std::atan2(in.velocity.z, speed));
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
            nose_ = rate_ = bias_ = 0.f;
            return {};
        }
        const bool takeoff = !flying_;
        if (takeoff) {
            // An ordinary jump or a curb with the pedals released must not
            // engage flight. Prime heading from the real chassis each launch.
            if (!powered || !in.grounded) return {};
            seed_heading(in.forward);
            altitude_ = nose_ = rate_ = bias_ = 0.f;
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
        // Preserve precision for long arcs while retaining enough authority
        // for a hard turn at 150 m/s (about 145 m steady radius).
        const float wheel = steer * (.24f + .76f * steer * steer);
        const float desired = wheel * 1.8f / std::sqrt(1.f + speed * speed / 11025.f);
        const float delta = (desired - yaw_) * (1.f - std::exp(-tick / response));
        // Bound the lateral impulse too, including residual yaw after a
        // sudden change in measured road speed at takeoff.
        const float max_turn = 185.f * tick / std::fmax(1.f, speed);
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

        // A launch-height guard must never hide approaching terrain. Only
        // the live probe can authorize a fast dive or a boost.
        if (in.grounded) altitude_ = 0.f;
        else if (in.height >= 0.f) altitude_ = in.height;
        else altitude_ = std::fmax(0.f, altitude_ + .5f * (last_z_ + in.velocity.z) * dt);
        const float room = std::fmax(0.f, ceiling - std::fmax(altitude_, in.above_start));
        const float climb = std::fmin(1.6f * room, std::sqrt(2.f * 60.f * room));
        const float sink = std::fmin(1.25f + altitude_,
            std::fmin(in.height < 0.f ? 3.f : 95.f, std::sqrt(1.5625f + 80.f * altitude_)));

        // Repay only measured gravity, then remove the previous midpoint
        // correction before resolving momentum. Otherwise each pull-up
        // converts a fraction of the hover correction into free airspeed.
        const float fall = takeoff ? 0.f : std::fmax(0.f, last_z_ - in.velocity.z);
        const float gravity = std::fmin(fall, 9.81f * dt);
        const float z = in.velocity.z + gravity - bias_;
        bias_ = .5f * gravity;

        // Pull deliberately to go vertical. The short automatic departure
        // uses lift alone. Neither drifting controls nor a terrain drop can
        // pitch up a centered scooter. Start levelling before the ceiling.
        if (pitch || brake || altitude_ >= departure - .05f) departing_ = false;
        const float trim = pitch * (.55f + .45f * std::abs(pitch));
        const float request = brake || in.grounded ? 0.f :
            trim >= 0.f ? trim * vertical * smooth(room / 75.f) :
            trim * (vertical * 2.f / 3.f) * smooth(altitude_ / 16.f);
        const float previous = nose_;
        const float error = request - nose_;
        // Brake angular motion in time to stop at the requested angle.
        // Reverse through zero angular rate instead of snapping the chassis.
        constexpr float angular_accel = 18.f;
        const float aim = std::copysign(std::fmin(2.6f,
            std::sqrt(2.f * angular_accel * std::abs(error))), error);
        rate_ = approach(rate_, aim, angular_accel * tick);
        if (std::abs(error) <= .00001f || (rate_ * tick - error) * error >= 0.f) {
            nose_ = request;
            rate_ = 0.f;
        } else nose_ += rate_ * tick;
        // Flare even after a terrain step. The independent vertical speed
        // bounds below also apply when measured momentum exceeds the limit.
        nose_ = std::fmax(-vertical * (2.f / 3.f) * smooth(altitude_ / 5.f),
                          std::fmin(vertical * smooth(room / 20.f), nose_));

        Vec3 v = rotate(in.velocity);
        if (brake) {
            // The service brake cuts thrust and slows the measured motion
            // on each axis. Never turn a vertical stop into a forward launch.
            const float decel = 12.f + 58.f * brake;
            const float keep = speed > 0.f ? std::fmax(0.f, 1.f - decel * tick / speed) : 0.f;
            v.x *= keep;
            v.y *= keep;
            v.z = approach(z, -3.f - 12.f * brake, (30.f + 80.f * brake) * tick);
        } else {
            // Resolve the measured velocity in the previous nose frame.
            // Rotate the forward momentum with pitch, including through
            // 90 degrees where normalizing a horizontal nose is singular.
            const float along = v.x * heading_.x + v.y * heading_.y;
            const float across = v.x * heading_.y - v.y * heading_.x;
            const float c = cosine(previous), s = std::sin(previous);
            float axial = along * c + z * s;
            float normal = z * c - along * s;
            if (gas <= 1.f / 3.f)
                axial = approach(axial, 0.f, 5.f * (1.f - 3.f * gas) * tick);
            else
                axial += (full_power * (1.5f * gas - .5f) + extra_power * burner_) * tick;
            normal = approach(normal * std::exp(-tick * 8.f), 0.f, 24.f * tick);
            const float slip = approach(across, 0.f, 18.f * tick);
            const float cs_pitch = cosine(nose_), sn_pitch = std::sin(nose_);
            const float ahead = axial * cs_pitch - normal * sn_pitch;
            v.x = ahead * heading_.x + slip * heading_.y;
            v.y = ahead * heading_.y - slip * heading_.x;
            v.z = axial * sn_pitch + normal * cs_pitch;
            if (departing_) {
                const float lift = std::fmin(4.5f, 1.8f * (departure - altitude_));
                v.z = approach(z, lift, 16.f * tick);
            } else if (pitch < 0.f && nose_ <= 0.f && v.z > 7.f * pitch) {
                // Keep a means of descending even after coasting to a stop.
                v.z = std::fmin(v.z, approach(z, 7.f * pitch, 24.f * tick));
            }
        }
        v.z = std::fmax(-sink, std::fmin(climb, v.z)) + bias_;
        if (in.grounded && powered) v.z = std::fmax(v.z, 3.5f);
        last_z_ = v.z;

        constexpr float degrees = 57.2957795f;
        Output out{};
        out.apply = true;
        out.velocity = v;
        out.direction = heading_;
        out.turn = degrees * angle / dt;
        out.bank = std::fmax(-34.f, std::fmin(34.f, degrees * std::atan(planar(v) * yaw_ / 125.f)));
        out.thrust = brake ? .15f : .25f + .75f * gas;
        out.burner = burner_;
        out.nose = nose_;
        out.dt = dt;
        return out;
    }

private:
    bool primed_{}, flying_{}, departing_{};
    std::uint64_t last_{};
    Vec3 heading_{};
    float yaw_{}, altitude_{}, last_z_{}, last_speed_{}, burner_{};

    float nose_{}, rate_{}, bias_{};

    static float cosine(float angle) {
        return angle == vertical ? 0.f : std::cos(angle);
    }
    static float smooth(float v) {
        v = std::fmin(1.f, std::fmax(0.f, v));
        return v * v * (3.f - 2.f * v);
    }
    static float approach(float value, float target, float step) {
        return value + std::fmax(-step, std::fmin(step, target - value));
    }
    static float planar(Vec3 v) { return std::sqrt(v.x * v.x + v.y * v.y); }
    void seed_heading(Vec3 forward) {
        const float length = planar(forward);
        // At the pole a tiny amount of native rotation noise can reverse
        // yaw by 180 degrees. Preserve our last good azimuth across a hitch.
        if (length > .08f) heading_ = {forward.x / length, forward.y / length, 0.f};
        yaw_ = 0.f;
    }
    bool valid(const Input& in) const {
        const auto f = in.forward;
        const float xy = f.x * f.x + f.y * f.y;
        const auto v = in.velocity;
        const bool steep = flying_ && !in.grounded && std::abs(f.z - std::sin(nose_)) < .2f;
        return (xy >= .4f || steep) && std::abs(xy + f.z * f.z - 1.f) <= .05f &&
            std::abs(v.z) <= (flying_ ? 300.f : 40.f) &&
            (in.above_start == -1.f || (in.above_start >= 0.f && in.above_start <= 10000.f)) &&
            in.burner >= 0.f && in.burner <= 1.f &&
            in.throttle >= 0.f && in.throttle <= 1.f && in.brake >= 0.f && in.brake <= 1.f &&
            std::abs(in.steer) <= 1.f && std::abs(in.pitch) <= 1.f &&
            (in.height == -1.f || (in.height >= 0.f && in.height <= 10000.f));
    }
};

} // namespace visor
