#pragma once
#include <cstdio>
#include "forward_motion.hpp"
#include "electric_drive.hpp"

namespace visor {

// Virtual motor turns per wheel turn. Use a nominal 2 m circumference for
// every motorcycle. Neither the wheel choice nor the real gearbox changes.
class BikeVariator {
    static constexpr float low = 10.f, high = 4.5f, band_rpm = 6500.f;
    float ratio_ = low;
    bool coupled_ = false;

public:
    float ratio() const { return ratio_; }
    void disengage() { ratio_ = low; coupled_ = false; }

    // Return the fraction of low-speed wheel torque available right now.
    // A rolling engagement matches the current wheel speed. Once coupled,
    // lengthen the drive progressively and shorten it again under load.
    float drive(float speed, float dt) {
        const float wheel_rpm = speed * (60.f / 2.f);
        const float match = band_rpm / wheel_rpm;
        const float target = match > low ? low : match < high ? high : match;
        if (!coupled_) {
            ratio_ = target;
            coupled_ = true;
        } else {
            const float change = target - ratio_;
            const float upshift = -3.f * dt, downshift = 4.f * dt;
            ratio_ += change < upshift ? upshift : change > downshift ? downshift : change;
        }
        return ratio_ / low;
    }
};

// Live ride only. The SDK has no motorcycle model predicate. The generic
// "on any bike" also covers pedal bikes, so compare full catalog keys.
// The Light Bee X and Ultra Bee still use Sanchez and Manchez underneath.
class BikeCvt {
    static constexpr float mph = .44704f;
    static constexpr uint64_t world_speed = 0x95BE623A0D24F67Eull;
    ForwardMotion motion_{};
    BikeVariator variator_{};
    ElectricDrive motor_{};
    bool reported_fill_ = false;
    uint64_t model_ = 0;
    bool extended_ = false;
    float straight_ = 1.f;
    float roll_bonus_ = 0.f;
    float acceleration_ = 0.f, requested_ = 0.f, peak_ = 0.f;
    unsigned pushes_ = 0;
    unsigned left_cuts_ = 0, right_cuts_ = 0;
    uint64_t last_lock_ = 0;
    const char* state_ = "armed";

    static float smooth(float t) {
        if (t <= 0.f) return 0.f;
        if (t >= 1.f) return 1.f;
        return t * t * (3.f - 2.f * t);
    }

    void coast(const char* why) {
        variator_.disengage();
        motor_.reset();
        state_ = why;
        requested_ = acceleration_ = roll_bonus_ = 0.f;
    }

public:
    // Controls grants a profile only to the current, confirmed rider.
    // A regular Sanchez or Manchez must stay on the stock curve.
    enum class Trial { Stock, Light, Ultra };

    static bool motorcycle(uint64_t key) {
        // Motorcycles in settings/menu/spawn/catalog.rs, in shelf order.
        constexpr uint64_t models[] = {
            0x303FCE14BF767611ull, // Alvino V1
            0x94A0AD092C470C9Dull, // Avarus
            0x736D06980A834213ull, // Carbon RS
            0x0664E3ECEF2012C2ull, // Cliffhanger
            0xBBE573F0B7DA49A8ull, // Double-T
            0xC63881012176A9D4ull, // Enduro
            0x87B6C9B709DD0B2Full, // Esskey
            0xC7F646CD87F9A2F4ull, // FCR 1000
            0x3E6C5CF47EB6609Dull, // Lectro
            0x502184DCCEADEC47ull, // Manchez
            0xA31EFFE428B7274Cull, // Nightblade
            0x036FE6FD0A3959A0ull, // Pulsebike
            0x5CC62112F58B4E42ull, // Ragno
            0x074C429DDE950BC5ull, // SFB 1000
            0x10D323D555AC74DBull, // Sanchez
            0x9E726DFFC8D22DECull, // Sovereign 107
            0xABC6A0AF403D7B74ull, // Zombie Bobber
        };
        for (const auto k : models) if (key == k) return true;
        return false;
    }

    static bool supported() {
        return nativeExists(0x5ACC207E04945AEFull) && // GET_ENTITY_SPEED
               nativeExists(0xACD84A9C13C36472ull) && // GET_CONTROL_NORMAL
               nativeExists(0x4C80A64DFE011982ull) && // IS_PED_ON_FOOT
               nativeExists(0xA7E3A4AAB81B1688ull) && // IS_PED_RAGDOLL
               ForwardMotion::supported();
    }

    bool armed() const { return model_ != 0; }
    uint64_t model() const { return model_; }
    bool extended() const { return extended_; }
    unsigned assist_mph(bool ultra) const { return (extended_ ? 150u : 120u) + (ultra ? 15u : 0u); }
    void change_profile() {
        motion_ = {};
        reported_fill_ = false;
        coast("profile changed");
    }
    // Ease only the extra torque. A turn never takes away stock throttle.
    float corner_rate(float rate) const {
        const float tuned = rate + roll_bonus_;
        return 1.f + ((tuned < 10.f ? tuned : 10.f) - 1.f) * straight_;
    }
    // Retain the low-byte state. Only a pull carries the live reduction
    // (tenths) so the HUD and audio share the same slew-limited variator.
    uint32_t sample(bool ultra) const {
        const uint32_t mode = (extended_ ? 1u << 24 : 0u) | (ultra ? 1u << 25 : 0u);
        if (!(requested_ > 0.f)) return 211u | mode;
        const auto tenths = static_cast<uint32_t>(variator_.ratio() * 10.f + .5f);
        return 212u | (tenths << 8) | mode;
    }
    void enable(uint64_t model, bool extended) { model_ = model; extended_ = extended; }

    void finish() {
        if (!armed()) {
            *this = BikeCvt{};
            return;
        }
        char line[180]{};
        std::snprintf(line, sizeof(line),
            "Vice Visor / Bike CVT / ended / %016llX / measured peak %.1f mph / %u requests / %s / steering cuts L%u R%u",
            static_cast<unsigned long long>(model_), peak_ / mph, pushes_, state_, left_cuts_, right_cuts_);
        logLine(line);
        *this = BikeCvt{};
    }

    // No gearbox or handling writes. The donor supplies its own launch,
    // steering and braking. Only add speed during sustained forward travel.
    void step(Ped rider, Vehicle bike, uint64_t now, Trial trial) {
        const bool electric = trial != Trial::Stock;
        const bool ultra = trial == Trial::Ultra;
        // Keep an unavailable electric channel from silently falling back
        // to the stock forward-speed setter, even on a previously armed CVT.
        if (electric && (!nativeExists(world_speed) || !nativeExists(0x91692E90E3664484ull) ||
                         !nativeExists(0xA44F6468DBED263Full) || !nativeExists(0x5ACC207E04945AEFull) ||
                         !nativeExists(0xACD84A9C13C36472ull))) {
            straight_ = 0.f;
            motion_ = {};
            return coast("velocity unavailable");
        }
        const float gas = PAD::GET_CONTROL_NORMAL(0, 0x5B9FD4E2u); // INPUT_VEH_ACCELERATE
        const float brake = PAD::GET_CONTROL_NORMAL(0, 0x6E1F639Bu); // INPUT_VEH_BRAKE
        const float hand = PAD::GET_CONTROL_NORMAL(0, 0x65D24C98u); // INPUT_VEH_HANDBRAKE
        const float exit = PAD::GET_CONTROL_NORMAL(0, 0xFEFAB9B4u); // INPUT_VEH_EXIT
        // A forward-speed write can straighten a corner even if its speed
        // delta is tiny. Give the rider full control before half lock.
        const float axis = PAD::GET_CONTROL_NORMAL(0, 0xF1E2852Cu); // INPUT_VEH_MOVE_LR
        const float steer = std::abs(axis);
        // A small correction at motorway speed can be a full corner.
        // Give the bars priority by 30% stick in town and 16% at speed.
        const float trial_speed = electric ? ForwardMotion::speed(bike) : 0.f;
        const float fast = smooth((trial_speed - 18.f) / 27.f);
        const float cut = electric ? .30f - .14f * fast : .40f;
        const float slack = electric ? .06f : .08f;
        straight_ = steer <= 1.f ? 1.f - smooth((steer - slack) / (cut - slack)) : 0.f;
        if (!(straight_ > 0.f)) {
            // Count samples, never store the raw stick or a controller ID.
            if (steer <= 1.f) ++(axis < 0.f ? left_cuts_ : right_cuts_);
            last_lock_ = now;
            motion_ = {};
            return coast("steering");
        }
        // A lock-to-lock reversal passes through neutral. Keep both assists
        // quiet for 100 ms, then ease back in more slowly at high speed.
        if (last_lock_) {
            const auto gap = now >= last_lock_ ? now - last_lock_ : 0;
            if (now < last_lock_) last_lock_ = now;
            if (gap <= 100) {
                straight_ = 0.f;
                return coast("changing direction");
            }
            const float recovery = float(gap - 100) * .01f / (1.f + fast);
            if (recovery < 1.f) straight_ *= smooth(recovery);
            else last_lock_ = 0;
        }
        if (!(gas >= .75f && gas <= 1.f && brake >= 0.f && brake <= .05f &&
              hand >= 0.f && hand <= .05f && exit >= 0.f && exit <= .05f) ||
            (PED::IS_PED_RAGDOLL(rider) & 0xff)) {
            motion_ = {};
            return coast("released or interrupted");
        }
        const float speed = electric ? trial_speed : ForwardMotion::speed(bike);
        uint32_t elapsed{};
        if (const char* reason = motion_.sample(rider, bike, now, speed, elapsed, true))
            return coast(reason);
        if (speed > peak_) peak_ = speed;
        const float bend = 1.f - smooth((motion_.lateral_acceleration() - 1.5f) / (4.f - 1.5f * fast));
        if (bend < straight_) straight_ = bend;
        if (!(straight_ > 0.f)) {
            if (electric) {
                last_lock_ = now;
                motion_ = {};
            }
            return coast("cornering");
        }
        if (speed <= 2.f) return coast("outside assist range");
        ElectricDrive::Motion road{};
        if (electric) {
            // ViceHook takes a two-cell handle and FALSE for world space.
            const auto v = vh::invoke<Vector3>(world_speed,bike,FALSE);
            const auto f = ENTITY::GET_ENTITY_FORWARD_VECTOR(bike);
            if (!road.sample({v.x,v.y,v.z},{f.x,f.y,f.z},speed)) {
                straight_ = 0.f;
                motion_ = {};
                return coast("velocity mismatch");
            }
        }

        // Ramp over several simulation steps. Taper at high wheel speed
        // instead of resetting the pull after a gear change. Never collect
        // missed ticks or apply a requested speed as if we measured it.
        const float dt = (elapsed < 50 ? elapsed : 50) * .001f;
        const float launch = smooth((speed - 2.f) / 6.f);
        const float trigger = smooth((gas - .75f) * 4.f);
        const float demand = electric ? .05f + .95f * trigger : .35f + .65f * trigger;
        const float end = assist_mph(ultra) * mph; // end of help, never a speed cap
        const float fade = smooth((end - speed) / 2.f);
        const auto push_electric = [&](float delta) {
            ElectricDrive::Vector out{};
            const float sent = road.push(delta,dt,end,out);
            if (sent > 0.f) {
                ENTITY::SET_ENTITY_VELOCITY(bike,{out.x,out.y,out.z});
                motor_.sent(sent);
            }
            return sent;
        };
        // The gear-change detector is exclusive to confirmed electric
        // riders. Never treat a delayed physics tick as lost wheel torque.
        const float fill = electric ? motor_.shift_fill(speed, .001f * elapsed, ultra) : 0.f;
        if (!armed()) {
            if (!electric) return;
            // Normal riding gets a small engine gain and a brief bridge
            // over a measured shift. No continuous speed request at cruise.
            const float bonus = ultra ? .30f : .14f;
            const float target = bonus * ElectricDrive::torque(speed, ultra) * launch * demand;
            roll_bonus_ += bonus * 4.f * dt;
            if (roll_bonus_ > target) roll_bonus_ = target;
            const float delta = fill * dt * launch * demand * straight_ * fade;
            if (push_electric(delta) > 0.f) {
                if (!reported_fill_) {
                    logLine("Vice Visor / E-Moto / first measured shift gap assisted");
                    reported_fill_ = true;
                }
            }
            return;
        }
        if (speed >= end) return coast("outside assist range");
        // Keep the ratio for the CVT HUD and for ordinary combustion bikes.
        // Electric power has one reduction, independent of simulated shifts.
        const float ratio = variator_.drive(speed, dt);
        const float strength = electric ? ElectricDrive::acceleration(speed, ultra) : 6.f * ratio;
        const float pull = launch * strength * demand;
        acceleration_ += (electric ? strength : 6.f) * 4.f * dt;
        if (acceleration_ > pull) acceleration_ = pull;
        // A small drag allowance only for loss measured since the last
        // request. A stall, skid, impact or missing sample clears it.
        const float loss = requested_ > speed ? requested_ - speed : 0.f;
        const float drag = loss < 3.f * dt ? loss : 3.f * dt;
        // Back off the loss allowance with the trigger as well. At full
        // demand retain the same combined 9 m/s² per-step budget.
        const float correction = electric ? std::fmax(drag, fill * dt * launch) * demand : drag;
        const float gain = acceleration_ * dt + correction;
        const float next = speed + (gain < 9.f * dt ? gain : 9.f * dt) * fade * straight_;
        requested_ = next < end ? next : end;
        if (!(requested_ > speed)) return coast("outside assist range");
        if (electric) {
            requested_ = push_electric(requested_ - speed);
            if (!(requested_ > 0.f)) return coast("outside assist range");
        } else {
            VEHICLE::SET_VEHICLE_FORWARD_SPEED(bike, requested_, FALSE);
        }
        state_ = "assisting";
        if (++pushes_ == 1) logLine("Vice Visor / Bike CVT / first forward assist");
    }
};

} // namespace visor
