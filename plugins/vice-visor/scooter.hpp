#pragma once
#include <cmath>
#include <cstdint>
#include <cstdio>
#include "forward_motion.hpp"

namespace visor {

// Aisle 5 only. The throttle must be pressed on every tick, including
// recharge. Targets limit our additional acceleration, never road speed.
class ScooterBoost {
    static constexpr float mph = .44704f, cruise = 55.f * mph, boost = 80.f * mph;
    bool running_ = false, speed_available_ = false, supported_ = false;
    bool boosting_ = false, reported_ = false, delayed_ = false;
    uint64_t start_ = 0;
    uint32_t steady_ms_ = 0;
    ForwardMotion motion_{};
    float peak_ = -1.f;
    float carry_ = cruise, acceleration_ = 0.f, requested_ = 0.f;
    unsigned pulses_ = 0;
    const char* status_ = "no sample";

    static void speed_text(char (&out)[32], float speed) {
        if (speed >= 0.f) std::snprintf(out, sizeof(out), "%.2f m/s", speed);
        else std::snprintf(out, sizeof(out), "unavailable");
    }

    void reset_motion() {
        carry_ = cruise;
        acceleration_ = requested_ = 0.f;
        steady_ms_ = 0;
    }

    const char* assist(Ped player, Vehicle car, uint64_t now, float speed, bool nos) {
        if (!supported_) return "missing native";
        uint32_t elapsed{};
        if (const char* reason = motion_.sample(player, car, now, speed, elapsed)) {
            reset_motion();
            return reason;
        }
        const float dt = static_cast<float>(elapsed) * .001f;
        // Keep only the speed actually observed during this uninterrupted
        // NOS run. Include the first sample after its last speed request.
        // Losing contact, letting go or braking discards the higher target.
        if ((nos || boosting_) && speed > carry_) carry_ = speed < boost ? speed : boost;
        const float target = nos ? boost : carry_;
        if (!nos && std::abs(speed - target) <= .6f) {
            if (steady_ms_ < 10000) steady_ms_ += elapsed;
        } else steady_ms_ = 0;
        if (speed >= target) {
            requested_ = 0.f;
            return "at or above target";
        }

        // Ease into the pull. Offset only last tick's measured loss, with
        // a 3 m/s² budget for drag. Never bank impulses or force a slowdown.
        const float step = dt < .05f ? dt : .05f;
        const float limit = nos ? 12.f : 7.f;
        acceleration_ += 48.f * step;
        if (acceleration_ > limit) acceleration_ = limit;
        const float loss = requested_ > speed ? requested_ - speed : 0.f;
        const float drag = loss < 3.f * step ? loss : 3.f * step;
        const float next = speed + acceleration_ * step + drag;
        requested_ = next < target ? next : target;
        if (!(requested_ > speed)) return "at target";
        VEHICLE::SET_VEHICLE_FORWARD_SPEED(car, requested_, FALSE);
        ++pulses_;
        return "assisting";
    }

    void summary(const char* reason, uint64_t now) const {
        char line[208]{}, peak[32]{};
        speed_text(peak, peak_);
        std::snprintf(line, sizeof(line),
            "Vice Visor / Boomazoom / %s ended / %s / %llu ms / measured peak %s / %u nudges / %s",
            boosting_ ? "NOS" : "drive", reason, static_cast<unsigned long long>(now >= start_ ? now - start_ : 0),
            peak, pulses_, status_);
        logLine(line);
    }

public:
    // Controls verifies the complete model key and the player's driver
    // seat on this tick. No yielding or saved vehicle handle in this path.
    void step(Ped player, Vehicle car, uint64_t now, bool nos) {
        if (!running_) speed_available_ = nativeExists(0x5ACC207E04945AEFull) != 0; // GET_ENTITY_SPEED
        const float speed = speed_available_ ? ForwardMotion::speed(car) : -1.f;
        if (!running_) {
            running_ = true;
            start_ = now;
            supported_ = speed_available_ && ForwardMotion::supported();
            if (nos) {
                char line[156]{}, initial[32]{};
                speed_text(initial, speed);
                std::snprintf(line, sizeof(line),
                    "Vice Visor / NOS Burst / 5x engaged / Boomazoom / double tap / start %s / assist %s",
                    initial, supported_ ? "armed" : "unavailable");
                logLine(line);
            }
        }
        if (speed > peak_) peak_ = speed;
        if (boosting_ && !nos) {
            summary("timer", now);
            start_ = now;
            peak_ = speed;
            pulses_ = 0;
            delayed_ = reported_ = false;
        }
        status_ = assist(player, car, now, speed, nos);
        boosting_ = nos;
        // A request isn't a speed measurement. Report the actual hold just
        // once per pull. A delayed start can still reach the target later.
        if (!nos && !reported_ && (steady_ms_ >= 1000 || (!delayed_ && now - start_ >= 5000))) {
            char line[176]{}, measured_mph[32]{};
            if (speed >= 0.f) std::snprintf(measured_mph, sizeof(measured_mph), "%.1f mph", speed / mph);
            else std::snprintf(measured_mph, sizeof(measured_mph), "unavailable");
            std::snprintf(line, sizeof(line),
                "Vice Visor / Boomazoom / %s / target %.1f mph / measured %s / %u nudges / %s",
                steady_ms_ >= 1000 ? "held for 1 s" : "not settled after 5 s",
                carry_ / mph, measured_mph, pulses_, status_);
            logLine(line);
            if (steady_ms_ >= 1000) reported_ = true;
            else delayed_ = true;
        }
    }

    void finish(const char* reason) {
        if (!running_) return;
        const auto now = GetTickCount64();
        // Don't turn short pedal taps into a stream of drive logs.
        if (boosting_ || (now >= start_ && now - start_ > 350)) summary(reason, now);
        *this = ScooterBoost{};
    }
};

} // namespace visor
