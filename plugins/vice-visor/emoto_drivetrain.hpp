#pragma once
#include <cmath>
#include <cstdint>

namespace emoto {

// Optional gameplay sensor. No game handles, native calls or drivetrain writes.
// Future wiring: one detector per Session, set_enabled(true) only on opt-in.
// Feed one same-tick sample for the confirmed rider after Tracker::sample and
// Session::extend. Use the chassis Z, world-space velocity Z (as in BikeCvt),
// raw air and all-wheels flags, game timer and monotonic wall clock. A missing
// wheel plane alone is common on wheelies. Never infer air from road.grounded.
// Call interrupt() on a missed sample, pause, menu, orbit, seat or focus change.
// Consume the event on the story fiber. Repair clears damage, reset disarms.
class DrivetrainBreak {
public:
    struct Input {
        std::uint32_t generation{}, game_ms{};
        std::uint64_t wall_ms{};
        float z_m{}, vz_mps{}; // positive upward
        bool live_ride{};      // same verified spawn, mounted, dry exterior gameplay
        bool airborne{}, all_wheels{};
    };

    void reset() { *this = DrivetrainBreak{}; }
    void set_enabled(bool on) {
        if (on != enabled_) { reset(); enabled_ = on; }
    }
    void interrupt() { phase_ = Phase::Idle; pending_ = false; }
    void repair() { interrupt(); broken_ = false; }
    bool broken() const { return broken_; }
    bool consume_break() {
        const bool fire = pending_;
        pending_ = false;
        return fire;
    }

    void step(const Input& in) {
        if (!enabled_) return;
        if (in.generation && generation_ != in.generation) {
            repair();
            generation_ = in.generation;
        }
        // Neither flag means partial contact. Both means inconsistent input.
        if (!in.live_ride || !in.generation || in.airborne == in.all_wheels ||
            !(std::abs(in.z_m) <= 100000.f && std::abs(in.vz_mps) <= 100.f)) {
            interrupt();
            return;
        }
        if (broken_) return;
        if (phase_ == Phase::Idle) {
            if (in.all_wheels) {
                phase_ = Phase::Ground;
                since_ = in.game_ms;
                last_ = in;
            }
            return;
        }

        // Unsigned subtraction supports game timer rollover. Reject gaps in
        // either clock and vertical steps inconsistent with both velocities.
        const std::uint32_t elapsed = in.game_ms - last_.game_ms;
        const float dt = static_cast<float>(elapsed) * .001f;
        const float dz = in.z_m - last_.z_m;
        const float dv = in.vz_mps - last_.vz_mps;
        if (!elapsed || elapsed > 80 || in.wall_ms < last_.wall_ms ||
            in.wall_ms - last_.wall_ms > 100 ||
            std::abs(dz - .5f * (last_.vz_mps + in.vz_mps) * dt) > .10f + .5f * std::abs(dv) * dt) {
            interrupt();
            return;
        }

        if (phase_ == Phase::Ground && in.airborne) {
            if (last_.game_ms - since_ < 120) { interrupt(); return; }
            launch_z_ = last_.z_m;
            since_ = in.game_ms;
            falling_ms_ = 0;
            phase_ = Phase::Air;
        } else if (phase_ == Phase::Air) {
            if (in.game_ms - since_ > 10000) { interrupt(); return; }
            if (in.airborne) {
                // Count consecutive steep descent at the end of the flight.
                // A single velocity spike or a long level glide cannot qualify.
                falling_ms_ = in.vz_mps <= -12.f && last_.vz_mps <= -12.f && dz <= -10.f * dt
                    ? falling_ms_ + elapsed : 0;
            } else {
                // Provisional game thresholds. A high apex returning to the
                // launch road is an ordinary jump, regardless of peak speed.
                if (last_.game_ms - since_ < 750 || falling_ms_ < 80 ||
                    launch_z_ - in.z_m < 5.f || dv < 10.f || std::abs(in.vz_mps) > 3.f) {
                    interrupt();
                    return;
                }
                phase_ = Phase::Settling;
                since_ = in.game_ms;
            }
        } else if (phase_ == Phase::Settling) {
            if (!in.all_wheels || std::abs(in.vz_mps) > 3.f) { interrupt(); return; }
            if (in.game_ms - since_ >= 80) broken_ = pending_ = true;
        }
        last_ = in;
    }

private:
    enum class Phase { Idle, Ground, Air, Settling };
    Phase phase_ = Phase::Idle;
    Input last_{};
    std::uint32_t generation_{}, since_{}, falling_ms_{};
    float launch_z_{};
    bool enabled_{}, broken_{}, pending_{};
};

} // namespace emoto
