#pragma once
#include <cstdint>

namespace visor {

// A temporary acceleration tune. Read the game's mapped throttle and brake,
// so remapped pedals work without reserving another button or hotkey.
// One instance belongs to the current driver and ride. Reset on either change.
class Burst {
    enum class Phase { Release, Ready, Tap, Again, Active, Cooling };
    Phase phase_ = Phase::Release;
    uint64_t since_ = 0, last_ = 0;
    bool driving_ = false;
    const char* reason_ = "released";

    static constexpr uint64_t tap_ms = 350, again_ms = 400, gap_ms = 250;
    static constexpr uint64_t duration_ms = 3000, cooldown_ms = 6000;

    void begin(Phase phase, uint64_t now) {
        phase_ = phase;
        since_ = now;
    }

public:
    void reset() { *this = Burst{}; }
    bool driving() const { return driving_; }
    const char* end_reason() const { return reason_; }

    // F9's one-byte power field. Codes 202..204 encode 1..3 seconds of
    // boost, 205..210 encode 1..6 seconds of recharge. 201 means ready.
    uint32_t sample() const {
        if (phase_ == Phase::Active) return 204u - static_cast<uint32_t>((last_ - since_) / 1000);
        if (phase_ == Phase::Cooling) return 210u - static_cast<uint32_t>((last_ - since_) / 1000);
        return 201u;
    }

    float step(uint64_t now_ms, float throttle, float brake, bool scooter = false) {
        const bool reversed = now_ms < last_;
        const bool gap = reversed || now_ms - last_ > gap_ms;
        last_ = now_ms;
        if (reversed) {
            const bool spent = phase_ == Phase::Active || phase_ == Phase::Cooling;
            begin(spent ? Phase::Cooling : Phase::Release, now_ms);
        }

        // Ordered comparisons reject nonfinite or out-of-range native reads.
        const bool valid = throttle >= 0.f && throttle <= 1.f && brake >= 0.f && brake <= 1.f;
        const bool clear = valid && brake <= .05f;
        const bool released = throttle <= .25f;
        const bool pressed = throttle >= .75f;
        // Scooter drive demand is independent of the NOS timer. Check it
        // even on cooling ticks. Never latch the last good pedal sample.
        driving_ = !gap && clear && pressed;
        if (!driving_) reason_ = reversed ? "clock reversed" : gap ? "stale input" :
            !valid ? "invalid input" : !clear ? "brake" : released ? "released" : "partial throttle";
        if (phase_ == Phase::Active) {
            if (now_ms - since_ >= duration_ms) {
                begin(Phase::Cooling, since_ + duration_ms);
            } else if (gap || !clear || (scooter ? !pressed : released)) {
                begin(Phase::Cooling, now_ms);
            } else return 5.f;
        }
        if (phase_ == Phase::Cooling) {
            if (now_ms - since_ < cooldown_ms) return 1.f;
            begin(Phase::Release, now_ms);
        }

        // Never count a held pedal on entry, after a stall, or at recharge.
        if (gap || !clear) begin(Phase::Release, now_ms);
        if (!clear) return 1.f;
        if (phase_ == Phase::Tap && now_ms - since_ > tap_ms) begin(Phase::Release, now_ms);
        if (phase_ == Phase::Again && now_ms - since_ > again_ms) begin(Phase::Ready, now_ms);

        if (released) {
            if (phase_ == Phase::Release) begin(Phase::Ready, now_ms);
            else if (phase_ == Phase::Tap && now_ms > since_) begin(Phase::Again, now_ms);
        } else if (pressed) {
            if (phase_ == Phase::Ready) begin(Phase::Tap, now_ms);
            else if (phase_ == Phase::Again && now_ms > since_) {
                begin(Phase::Active, now_ms);
                return 5.f;
            }
        }
        return 1.f;
    }
};

} // namespace visor
