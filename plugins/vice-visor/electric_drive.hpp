#pragma once
#include <cmath>

namespace visor {

// A single reduction for a confirmed e-moto. Constant torque blends into
// constant power over a 4 m/s shoulder. These are game tuning values.
class ElectricDrive {
public:
    struct Vector { float x{}, y{}, z{}; };

    // Accept only a fresh velocity consistent with the chassis speed and
    // its heading. A small crosswind or suspension stroke is fine. Never
    // use this to correct a slide, reverse motion or implausible heave.
    struct Motion {
        Vector velocity{}, direction{};
        float measured{};

        bool sample(Vector v, Vector f, float speed) {
            measured = 0.f;
            const float xy = f.x*f.x + f.y*f.y;
            if (!(speed > 2.f && speed < 85.f && std::abs(f.z) <= .16f &&
                  std::abs(xy + f.z*f.z - 1.f) <= .02f)) return false;
            const float length = std::sqrt(xy);
            const float along = (v.x*f.x + v.y*f.y) / length;
            const float slip = std::abs(v.x*f.y - v.y*f.x) / length;
            const float magnitude = std::sqrt(v.x*v.x + v.y*v.y + v.z*v.z);
            if (!(along > .96f * speed && slip <= std::fmin(.75f,.045f*along) &&
                  std::abs(v.z - f.z*speed) <= .85f + .04f*speed &&
                  std::abs(magnitude - speed) <= .12f + .01f*speed)) return false;
            direction = {f.x/length,f.y/length,0.f};
            velocity = v;
            measured = magnitude;
            return true;
        }

        // Add only longitudinal speed, preserving the entire transverse
        // component and world Z. The cap is a ceiling on assistance alone.
        float push(float delta, float dt, float end, Vector& out) const {
            if (!(measured > 0.f && measured < end && end < 85.f &&
                  delta > 0.f && std::isfinite(delta) && dt > 0.f && dt <= .05001f)) return 0.f;
            const float gain = std::fmin(delta,std::fmin(end - measured,9.f*dt));
            out = {velocity.x + gain*direction.x,velocity.y + gain*direction.y,velocity.z};
            const float next = std::sqrt(out.x*out.x + out.y*out.y + out.z*out.z);
            return next > measured ? next : 0.f;
        }
    };

    static float torque(float speed, bool ultra) {
        const float base = ultra ? 29.f : 26.f;
        const float x = speed - base;
        if (x <= -2.f) return 1.f;
        if (x >= 2.f) return base / speed;
        return base / (base + (x + 2.f) * (x + 2.f) / 8.f);
    }

    static float acceleration(float speed, bool ultra) {
        return (ultra ? 7.8f : 6.6f) * torque(speed, ultra);
    }

    void reset() { *this = {}; }

    // Estimate only the donor's contribution by subtracting our previous
    // command. A stopped, reversing or cruising bike cannot prime a shift
    // from this assist's own requests. Fresh contact, brake, throttle and
    // steering checks happen in BikeCvt before every call.
    float shift_fill(float speed, float dt, bool ultra) {
        if (!(speed > 2.f && speed < 85.f && dt > 0.f && dt <= .05001f)) {
            reset();
            return 0.f;
        }
        const float previous = previous_;
        previous_ = speed;
        if (previous <= 0.f) return 0.f;
        const float measured = (speed - previous) / dt;
        if (measured < -4.f || measured > 18.f) {
            reset();
            return 0.f;
        }
        if (measured >= 1.5f && measured >= .65f * pull_) {
            if (gap_ > 0.f) history_ = 0.f;
            pull_ = history_ > 0.f ? pull_ + (measured - pull_) * (1.f - std::exp(-dt / .07f)) : measured;
            history_ = std::fmin(.1f, history_ + dt);
            gap_ = 0.f;
            return 0.f;
        }
        // One slow sample can be measurement noise. Confirm it on the
        // next sample, but count both toward the original 250 ms window.
        // Never repay the skipped frame as a larger velocity request.
        const bool confirmed = gap_ > 0.f;
        gap_ += dt;
        if (history_ < .07999f || gap_ >= .25f) {
            reset();
            return 0.f;
        }
        if (!confirmed) return 0.f;
        const float blend = std::fmin(1.f, std::fmin(gap_ / .04f, (.25f - gap_) / .08f));
        const float limit = .85f * acceleration(speed, ultra);
        return blend * std::fmin(limit, std::fmax(0.f, pull_ - measured));
    }
    void sent(float speed) { previous_ = speed; }

private:
    float previous_{}, pull_{}, history_{}, gap_{};
};

} // namespace visor
