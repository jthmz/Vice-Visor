#pragma once
#include <cmath>

namespace visor {

// A single reduction for a confirmed e-moto. Constant torque blends into
// constant power over a 4 m/s shoulder. These are game tuning values.
class ElectricDrive {
public:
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
        // Require a sustained pull and a real hole in it. A single noisy
        // tick, a speed ceiling or a prolonged slowdown cannot keep giving
        // power. Blend out by 250 ms even if the donor hasn't recovered.
        gap_ += dt;
        if (history_ < .07999f || gap_ >= .25f) {
            reset();
            return 0.f;
        }
        const float blend = std::fmin(1.f, std::fmin(gap_ / .04f, (.25f - gap_) / .08f));
        const float limit = .85f * acceleration(speed, ultra);
        return blend * std::fmin(limit, std::fmax(0.f, pull_ - measured));
    }
    void sent(float speed) { previous_ = speed; }

private:
    float previous_{}, pull_{}, history_{}, gap_{};
};

} // namespace visor
