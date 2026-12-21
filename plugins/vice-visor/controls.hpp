#pragma once
#include "paint.hpp"
#include "street.hpp"
#include "nitrous.hpp"
#include "burst.hpp"
#include "scooter.hpp"
#include "scooter_rocket.hpp"
#include "scooter_road.hpp"
#include "bike_cvt.hpp"
#include "weather.hpp"
#include "photo_clock.hpp"

// Include after ViceHook 0.9.0 main.h and natives.h. Call on the script fiber.
// Part catalog and example parameters from 0x000NULL/vicehook v0.9.0,
// menu/spawnlist.h and menu/menu.cpp. Only the listed part IDs are accepted.
namespace visor {

// Keep these one-based choices in sync with garage.rs. Zero leaves a slot
// alone. Saved files never supply raw part IDs to ViceHook.
struct Controls {
    // ViceHook v0.9.0 menu/spawnlist.h. Boomazoom uses the throttle tune,
    // never the shop bottle, a car body kit or the dirt-bike tire swap.
    static constexpr uint64_t mobility_scooter = 0x3CBD42C50F146E14ull;
    // Bits 23 and 26-27 are independent of acceleration and lights.
    // Field 4 remains retired.
    static constexpr uint32_t body_kit = 1u << 27;
    static constexpr uint32_t options = body_kit | StreetTires::flag | Nitrous::flag;
    static constexpr uint32_t ops[] = {12, 15, 16, 17, 18, 13, 14, 19};
    static constexpr uint32_t sizes[] = {9, 6, 4, 8, 14, 7, 2, 9};
    // Op 13 has extra LIVE commands. Bit 23 of the packed style is
    // nitrous, so CVT must never enter the saved acceleration nibble.
    static constexpr uint32_t live_cvt = 7;
    static constexpr uint32_t restore_cvt_tune = 0x100; // Disable CVT, keep current acceleration.
    static constexpr uint32_t reset_all_power = 0x101;
    static constexpr uint32_t extended_cvt = 0x102;
    static constexpr uint32_t fan_on = 0x103, fan_off = 0x104;
    static constexpr uint32_t rocket_on = 0x105, rocket_off = 0x106;
    static constexpr uint32_t rocket_street = 0x107, rocket_grip = 0x108;
    static constexpr uint32_t fan_spawn = 32; // Op 1 only. Bit 16 still selects Enter.
    static bool valid_fan_spawn(uint64_t model, uint32_t flags, uint32_t style) {
        return model == FanEDrive::model && !style && (flags & ~31u) == fan_spawn &&
               (flags & 3u) != 3u && (flags & 12u) != 12u;
    }
    enum class Tune : unsigned { Normal = 1, Sport, Quick, Smooth, Burst, Seven, Ten };
    static constexpr uint32_t parts[8][14] = {
        {0x1E999670, 0xBD7415B9, 0x05F909B9, 0x61474F9A,
         0xB0682DDC, 0xF2E0D1BB, 0x157F8FF3, 0xC2526BAE, 0xBFA83E59},
        {0x65F5E3D7, 0x616A4F6A, 0x2CF4CAFC, 0x1B1B682D, 0x77551085, 0x9DF037C6},
        {0x6B5C3311, 0x9A2FFC41, 0xCCB1EBDE, 0xDF912DC6},
        {0x4C414588, 0x57FC5D06, 0x59CD60A8, 0x7CFC26FD,
         0x43B5481D, 0xB2A8A80F, 0x568675D0, 0x7A98FF1A},
        {}, // Legacy wheel positions can hide tires. Keep the original fitment.
        {}, {},
        {0xB0A8AB70, 0xFA3E35A5, 0xA999392E, 0x72F3A38B,
         0xCFB2612E, 0x011C9F39, 0x41439184, 0xE775A937, 0x1B03E709}
    };

    static bool valid_style(uint32_t style, uint64_t model = 0) {
        if (model == mobility_scooter && (style & options)) return false;
        if ((style & Nitrous::flag) && !Nitrous::supports(model)) return false;
        if ((style & StreetTires::flag) && (!StreetTires::supports(model) || (style & 0xf000u)))
            return false;
        style &= ~options;
        for (auto n : sizes) {
            if ((style & 15) > n) return false;
            style >>= 4;
        }
        return style == 0;
    }

    // Only the current driver's car may be sampled. The caller reads the
    // 64-bit model key on the same script tick without yielding.
    int capture(Ped p, Vehicle& car, uint32_t& style) const {
        if (!p.valid()) return 3;
        car = PED::GET_VEHICLE_PED_IS_USING(p, FALSE);
        if (!car.valid() || !ENTITY::DOES_ENTITY_EXIST(car)) return 3;
        if (!ENTITY::IS_ENTITY_A_VEHICLE(car) ||
            VEHICLE::GET_PED_IN_VEHICLE_SEAT(car, -1) != p) return 6;
        uint32_t ids[512]{};
        const int count = getVehicleParts(car, ids, 512);
        if (count < 0 || count > 512) return 10;
        // The SDK can list a preset as its components. Retain successful
        // studio choices for this entity, preferring any identifiable part.
        style = owner_ == p && tracked_ == car ? look_ : 0;
        style &= ~(0xffu << 16); // Never save wheel positions or stale acceleration.
        const auto tune = owner_ == p ? power_for(car) : Tune::Normal;
        if (tune != Tune::Normal) set_slot(style, 5, static_cast<unsigned>(tune));
        for (int i = 0; i < count; ++i)
            for (unsigned field = 0; field < 8; ++field)
                for (unsigned j = 0; j < sizes[field]; ++j)
                    if (ids[i] && parts[field][j] == ids[i]) set_slot(style, field, j + 1);
        // A requested fit is not proof. Save the option only on readback.
        if (!(style & 0xf000u) && StreetTires::installed(car, ids, count))
            style |= StreetTires::flag;
        if (Nitrous::installed(PaintReport::model_key(car), ids, count))
            style |= Nitrous::flag;
        return 1;
    }

    // Restore only onto the new entity, never a car selected before a yield.
    // Keep field 4 valid for older saves, but never replay wheel positions.
    enum class Fit : int { Accepted = 1, Partial = 9, TiresSkipped = 29 };
    Fit restore(Ped p, Vehicle car, uint32_t style, uint32_t request = 0, uint64_t expected = 0) {
        select_player(p);
        if (!p.valid() || car == p || !valid_style(style, expected) || !live_vehicle(car)) return Fit::Partial;
        // Garage and showroom restores bypass vehicle_action. Never let a
        // packed acceleration field replace the suspended tune mid-flight.
        if ((style & (7u << 20)) && jets_armed() && ride_ == car &&
            (PED::GET_VEHICLE_PED_IS_USING(p, FALSE) != car ||
             VEHICLE::GET_PED_IN_VEHICLE_SEAT(car, -1) != p || needs_landing(car)))
            return Fit::Partial;
        const bool kit = (style & body_kit) != 0;
        const bool street = (style & StreetTires::flag) != 0;
        const bool nitrous = (style & Nitrous::flag) != 0;
        const bool paint = (style & 0xf000000fu) != 0;
        // Verify the exact spawn even for a power-only scooter preset.
        const bool require_model = street || nitrous || expected == mobility_scooter;
        const uint64_t model = require_model || kit || (request && paint) ? PaintReport::model_key(car) : 0;
        if ((require_model || (model && expected)) && model != expected) return Fit::Partial;
        // Fit the livery and body parts first. Premixes go on last so a kit
        // cannot replace them. No assumption that a stripe uses paint 2.
        bool complete = !kit || (model && fit_body(car, model));
        if (nitrous && !Nitrous::fit(car, model)) complete = false;
        const bool tires_ok = !street || tires_.fit(car, model, request);
        bool painted = false;
        constexpr unsigned order[] = {1, 2, 3, 6, 5, 0, 7};
        for (unsigned field : order) {
            const unsigned n = ((style & ~options) >> (4 * field)) & 15;
            if (!n) continue;
            if (!apply_field(p, car, field, n - 1)) complete = false;
            else if (field == 0 || field == 7) painted = true;
        }
        if (request && (paint || kit)) {
            const bool wash = painted && model && model == expected;
            if (wash) VEHICLE::SET_VEHICLE_DIRT_LEVEL(car, 0.0f);
            // The story loop yields once and ticks before the next dispatch.
            report_ = {p, car, model, request, style, complete && tires_ok, wash};
        }
        if (!complete) return Fit::Partial;
        return tires_ok ? Fit::Accepted : Fit::TiresSkipped;
    }

    // Only a running override needs the script's per-frame wakeup.
    bool active() const { return rate_ > 1.f || smooth_ || burst_mode_ || cvt_.armed() ||
                                in_trial() || ember_ || fan_.armed() || jets_armed(); }
    unsigned assist_mph() const { return cvt_.assist_mph(trial_ == Trial::Ultra); }
    float power_multiplier() const { return ride_.valid() ? rate_ : 1.f; }
    // CVT uses the first two bytes for mode and ratio, the third for an
    // independent acceleration tune (zero for factory), bit 24 for the
    // extended range and bit 25 for a confirmed Ultra Bee trial.
    uint32_t power_sample() const {
        if (ember_ && !in_trial()) return 1u;
        if (rocket_.armed()) return rocket_.sample();
        if (road_.armed()) return road_.sample();
        if (fan_.armed()) return fan_.sample();
        const uint32_t tune = burst_mode_ ? burst_.sample()
            : smooth_ ? static_cast<uint32_t>(rate_ * 100.f + .5f)
            : static_cast<uint32_t>(power_multiplier());
        if (!cvt_.armed()) return tune;
        return cvt_.sample(trial_ == Trial::Ultra) | (tune == 1u ? 0u : tune << 16);
    }
    unsigned armed_count() const { return count_; }
    // Read only after tick, without yielding. The seated rider, model key
    // and generation have been checked on that same story frame.
    Vehicle fan_ride() const { return fan_.armed() ? ride_ : Vehicle{}; }
    Vehicle rocket_ride() const { return jets_armed() ? ride_ : Vehicle{}; }
    // The metalwork belongs to the exact scooter, not the driver's current
    // throttle session. The renderer has one accessory slot, shared with FAN-E.
    Vehicle rocket_mount() const { return fan_.armed() ? Vehicle{} : mount_.car; }
    float rocket_thrust() const { return road_.armed() ? road_.thrust() : rocket_.thrust(); }
    float rocket_wings() const {
        return rocket_.armed() && ride_ == mount_.car ? rocket_.wings() : 0.f;
    }
    float rocket_burner() const {
        return rocket_.armed() && ride_ == mount_.car ? rocket_.burner() : 0.f;
    }
    // Called once, straight after spawn/entry. Never remember a request
    // for the next seat, even on a different FAN-E with the same model key.
    int arm_spawned_fan(Ped player, Vehicle spawned) {
        if (!player.valid() || !spawned.valid() || player == spawned) return 8;
        select_player(player);
        const int result = vehicle_action(13, fan_on, player, spawned);
        return result == 3 || result == 6 ? 8 : result;
    }
    // Read the selected tune, independent of a Burst timer, Smooth's
    // instantaneous multiplier, or any previously requested cosmetics.
    unsigned selected_tune(Ped player, Vehicle car) const {
        if (owner_ == player && ember_ && ride_ == car)
            return static_cast<unsigned>(in_trial() ? ember_power_ : Tune::Normal);
        return static_cast<unsigned>(owner_ == player ? power_for(car) : Tune::Normal);
    }

    void bind_weather(StoryWeather::Bridge bridge) { sky_.bind(bridge); clock_.bind(bridge); }

    // Keep the original mailbox ID until the second clock sample has a
    // verdict. No reply (including success) while the check is in progress.
    bool complete_photo_clock(Ped player, uint32_t& pending, uint32_t& done, int& result) {
        if (!pending) return false;
        const int status = clock_.finish(player);
        if (status == PhotoClock::arming) return false;
        done = pending;
        pending = 0;
        result = status;
        return true;
    }
    void cancel_photo_clock() { clock_.stop(); }

    // The menu sends a selection index. Acknowledging a void SDK operation
    // means it was issued. The game may still override it during a scene.
    int apply(uint32_t op, uint64_t value, Ped player) {
        select_player(player);
        if (!player.valid()) return 2;
        switch (op) {
        case 18: return 5; // Old live wheel-position command.
        case 10: case 11: case 12: case 13: case 14: case 15: case 16: case 17: case 19:
            return vehicle_action(op, value, player);
        case 20:
            if (value >= 24) return 5;
            clock_.stop(); // Manual hour changes, including saved scenes, take priority.
            CLOCK::SET_CLOCK_TIME(static_cast<int>(value), 0, 0, FALSE);
            return 1;
        case 67:
            return clock_.apply(value, player);
        case 21:
            return sky_.apply(value, player);
        case 22:
            return Nitrous::apply(player, value);
        case 30: {
            if (value > 2) return 5;
            if (!(PED::IS_PED_ON_FOOT(player) & 0xff)) return 4;
            constexpr float speeds[] = {1.0f, 1.25f, 1.5f};
            set_rate(player, Vehicle{}, speeds[value]);
            return 1;
        }
        case 31:
            if (value > 3) return 5;
            if (value == 0 || value == 1) PED::CLEAR_PED_ENV_DIRT(player);
            if (value == 0 || value == 2) PED::CLEAR_PED_WETNESS(player);
            if (value == 0 || value == 3) PED::CLEAR_PED_BLOOD_DAMAGE(player);
            return 1;
        default:
            return 2;
        }
    }

    // Never carry a rate across a character, vehicle or session change.
    // An empty player means the caller has suspended all game operations.
    void tick(Ped player, Vehicle ultra_trial = {}, Vehicle light_trial = {}, Vehicle ember_session = {},
              Vehicle broken_ride = {}) {
        sky_.tick(player);
        clock_.tick(player);
        if (report_.request) report_.inspect(player);
        select_player(player);
        tires_.tick();
        // The renderer can own exactly one mounted vehicle. Reject ambiguous input.
        const bool has_trial = ultra_trial.valid() != light_trial.valid();
        if (!player.valid()) return;
        if (mount_.car.valid() && !live_vehicle(mount_.car)) discard_vehicle(mount_.car);
        const bool chain = broken_ride.valid() && broken_ride == ember_session;
        if (!active() && !count_ && !has_trial && !mount_.car.valid() && !chain) return;
        // Amortize parked-car cleanup. A selected ride is always checked now.
        if (count_) {
            if (scan_ >= count_) scan_ = 0;
            const auto parked = powers_[scan_++].car;
            if (parked != ride_ && !live_vehicle(parked)) discard_vehicle(parked);
        }
        if (active() && !ride_.valid()) {
            if (PED::IS_PED_ON_FOOT(player) & 0xff) {
                write_rate(player, {}, rate_);
                return;
            }
            reset();
        }
        if (!count_ && !ride_.valid() && !has_trial && !mount_.car.valid() && !chain) return;
        const Vehicle car = PED::GET_VEHICLE_PED_IS_USING(player, FALSE);
        if (ride_.valid() && ride_ != car) reset();
        if (chain && car == broken_ride && car != player && live_vehicle(car) &&
            PaintReport::model_key(car) == StreetTires::manchez &&
            !(PED::IS_PED_ON_FOOT(player) & 0xff) && VEHICLE::GET_PED_IN_VEHICLE_SEAT(car, -1) == player) {
            // This frame only. Let the game coast, steer and brake normally.
            // No velocity, health or persistent input changes on release.
            PAD::DISABLE_CONTROL_ACTION(0, 0x5B9FD4E2u, TRUE); // INPUT_VEH_ACCELERATE
            if (ember_) pause_ember(player, car);
            else if (ride_ == car) reset();
            return;
        }
        if (mount_.car.valid() && car == mount_.car) {
            // A thrown rider must not power an empty scooter, a passenger
            // seat or the next vehicle to reuse this slot. Arm cold on a
            // verified remount, never continuing a pre-crash flight vector.
            if (car == player) return discard_vehicle(car);
            if ((PED::IS_PED_ON_FOOT(player) & 0xff) ||
                VEHICLE::GET_PED_IN_VEHICLE_SEAT(car, -1) != player) return forget();
            const auto model = PaintReport::model_key(car);
            if (!model || model == UINT64_MAX) {
                // The same seat and handle survived. Suppress all motion
                // until a fresh model read and stable contact confirm it.
                if (road_.armed()) road_.interrupt();
                if (rocket_.armed()) rocket_.interrupt();
                return;
            }
            if (model != mobility_scooter) return discard_vehicle(car);
            // A background window may keep rendering and polling mapped
            // controls. Keep the fit, but never read a pedal or move it.
            if (!rocket_focused()) {
                if (ENTITY::IS_ENTITY_DEAD(car) & 0xff) return discard_vehicle(car);
                if (!jets_armed()) return;
                if ((PED::IS_PED_DEAD_OR_DYING(player, FALSE) & 0xff) ||
                    (ENTITY::IS_ENTITY_IN_WATER(car) & 0xff)) return forget();
                if (road_.armed()) road_.interrupt();
                else rocket_.suspend(player, car);
                return;
            }
            if (jets_armed()) {
                if (!(road_.armed() ? road_.step(player, car) : rocket_.step(player, car))) {
                    if (ENTITY::IS_ENTITY_DEAD(car) & 0xff) return discard_vehicle(car);
                    forget();
                }
                return;
            }
            if (ENTITY::IS_ENTITY_DEAD(car) & 0xff) return discard_vehicle(car);
            const auto exit = PAD::GET_CONTROL_NORMAL(0, 0xFEFAB9B4u);
            if (!(exit >= 0.f && exit <= .05f)) return;
            if (mount_.mode == rocket_on) {
                if (!ScooterRocket::launchable(player, car)) return;
                rocket_.arm();
            } else {
                if (!ScooterRoad::launchable(player, car)) return;
                road_.arm(mount_.mode == rocket_grip);
            }
            ride_ = car;
            return;
        }
        if (fan_.armed()) {
            if (car == player || !live_vehicle(car) || PaintReport::model_key(car) != FanEDrive::model)
                return discard_vehicle(car);
            if ((PED::IS_PED_ON_FOOT(player) & 0xff) ||
                VEHICLE::GET_PED_IN_VEHICLE_SEAT(car, -1) != player) return reset();
            return fan_.step(player, car, GetTickCount64());
        }
        const Vehicle trial_car = ultra_trial.valid() ? ultra_trial : light_trial;
        const bool candidate = has_trial && trial_car == car;
        if (cvt_.armed() || in_trial() || ember_ || candidate) {
            // CVT belongs to this one rider, generation and exact model.
            // It is never remembered as a parked tune or carried over.
            if (car == player || !live_vehicle(car)) {
                discard_vehicle(car);
                return;
            }
            const auto model = PaintReport::model_key(car);
            if ((cvt_.armed() && model != cvt_.model()) ||
                ((trial_ == Trial::Ultra || ember_) && model != StreetTires::manchez) ||
                (trial_ == Trial::Light && model != StreetTires::sanchez)) {
                discard_vehicle(car);
                return;
            }
            if ((PED::IS_PED_ON_FOOT(player) & 0xff) ||
                VEHICLE::GET_PED_IN_VEHICLE_SEAT(car, -1) != player) {
                reset();
                return;
            }
            Trial approved = Trial::Stock;
            if (candidate && (in_trial() || (nativeExists(0xAD41E5E73182066Bull) && BikeCvt::supported()))) {
                if (car == ultra_trial && model == StreetTires::manchez) approved = Trial::Ultra;
                if (car == light_trial && model == StreetTires::sanchez) approved = Trial::Light;
            }
            // Ember shares the Ultra chassis. Neither the chassis nor the
            // session handle alone grants its temporary ride defaults.
            if (ember_ && car != ember_session) return reset();
            if (ember_ && (approved != Trial::Ultra || !nativeExists(0xACD84A9C13C36472ull))) {
                // Same driver and seat, but focus or rendering paused. Cut
                // both assists without refilling NOS or undoing a manual edit.
                return pause_ember(player, car);
            }
            if (!ember_ && approved == Trial::Ultra && car == ember_session) {
                ember_ = true;
                ember_power_ = Tune::Burst;
                cvt_.enable(model, true);
                logLine("Vice Visor / Ember MX / NOS Burst and extended Bike CVT armed");
            }
            if (trial_ != approved) {
                // A suspended or restored custom bike must immediately lose
                // its trial-only gain. Preserve the driver's selected tune.
                if (roll_applied_) write_rate(player, car, rate_);
                roll_applied_ = false;
                trial_ = approved;
                cvt_.change_profile();
            }
            if (cvt_.armed() || in_trial()) {
                ride_ = car;
                cvt_.step(player, car, GetTickCount64(), trial_);
                const auto tune = ember_ ? ember_power_ : power_for(car);
                if (tune != Tune::Normal || roll_applied_ || cvt_.corner_rate(1.f) > 1.f)
                    apply_tune(player, car, tune);
                return;
            }
        }
        const auto power = power_for(car);
        if (power == Tune::Normal) {
            if (ride_.valid()) reset();
            return;
        }
        if (!live_vehicle(car)) {
            discard_vehicle(car);
            return;
        }
        if (VEHICLE::GET_PED_IN_VEHICLE_SEAT(car, -1) != player ||
            (PED::IS_PED_ON_FOOT(player) & 0xff)) {
            if (ride_ == car) reset();
            return;
        }
        apply_tune(player, car, power);
    }

private:
    StoryWeather sky_{};
    PhotoClock clock_{};
    PaintReport report_{};
    StreetTires tires_{};
    Vehicle tracked_{};
    uint32_t look_ = 0;
    bool fit_body(Vehicle car, uint64_t model) {
        // Model-specific cosmetic items, checked against both Kerosene
        // fa6cc9a/data/vehicle_{model_parts,parts}.txt (MIT, Xbox 1.0.2.1).
        // No wheel layouts, tire presets, untrusted part IDs or whole kits.
        struct Trim { uint64_t model; uint32_t items[6]; };
        static constexpr Trim trims[] = {
            // Elegy: twin stripe, race wing, street splitter, skirts, tuner exhaust.
            {0xD3A19CECE719C563ull, {0xD129E425, 0x9EF04B6F, 0xEBB33006, 0x9D331A30, 0x11B61978}},
            // Penumbra FF: side stripe, performance wing, vents, splitter, skirts.
            {0xAB82B7E169E2278Eull, {0xCF62E852, 0x5E9BC822, 0xB243E129, 0x54CBDBDC, 0x45C77427}},
            // Gauntlet Custom: tall blower and twin square exhaust tips.
            {0x89A0FB6C8537830Eull, {0xDD647D5A, 0x50F9DFA9}},
            // Futo: Tokyo Street Racer, GT wing, retro splitter, street exhaust.
            {0x4C4015FEB328AF2Cull, {0x3B5AE6CB, 0xF7429BDC, 0xB894FE0C, 0xFFF1EEF1}},
            // Penumbra: side stripe, vents, race wing, roof scoop and skirts.
            {0xF213540D1A44A7F7ull, {0x0AE71521, 0x520A9F23, 0x6CF492B7, 0xCDB57463, 0x610AD45B}},
            // Dominator Classic: twin stripe, side pipes, curved splitter and lip.
            {0x5C47104599AA0B25ull, {0xA3DBC2C4, 0xFD55D8B8, 0xE377CA6E, 0xCF32F610}},
            // Ruiner: smoothed wing, body splitter, skirts and diffuser.
            {0xFD7543F31248CA3Aull, {0xB7F4A204, 0xD8151260, 0xA04EA9B9, 0x9DA8D411}},
            // Infernus: retro wing, retro diffuser and low splitter.
            {0x541613F9417C82BAull, {0xD93DC30C, 0x9C09EB4F, 0x0E5F3D22}},
            // Coquette: wide stripe, side pipes and curved splitter.
            {0xD71B36A1BD18A62Cull, {0xC0B0C672, 0xB04692F2, 0x8EE42DEB}},
            // Comet Retro: classic stripe and matching whaletail pieces.
            {0xD13C87879EDBAE35ull, {0x7987B095, 0x3F8F812B, 0xEAD43DD5, 0x67E3C6A3}},
            // Carbon RS: Driftline, race screen, sport seat and mirrors.
            {0x736D06980A834213ull, {0x410D1A61, 0xCFB79890, 0xAF040AB8, 0x744A525F}},
            // Manchez: Streamlines, handguards, bars, mirrors, high guard and seat.
            {StreetTires::manchez, {0x7EFE43E3, 0x07B6D2EC, 0xC4889506, 0xC6284551, 0x4F063BB3, 0x0C7CDD23}},
            // Sanchez: Signature, handguards, bars, mirrors, high guard and seat.
            {StreetTires::sanchez, {0xBFF232EF, 0x0076F84C, 0x814A18BA, 0xF13164D0, 0x13EAB9B9, 0x929BA26B}},
            // Enduro: custom front and rear mudguards, extended handguards and custom bars.
            {StreetTires::enduro, {0x6D97C481, 0x3AAF03DA, 0x12FC5D13, 0x47122FD9}},
        };
        for (const auto& trim : trims) {
            if (trim.model != model) continue;
            bool complete = true;
            for (const auto id : trim.items)
                if (id && !addVehiclePart(car, id)) complete = false;
            // Retain the option on a capture of this build only if every
            // part was accepted. The SDK can expand a part into components.
            if (tracked_ != car) { tracked_ = car; look_ = 0; }
            look_ = (look_ & ~body_kit) | (complete ? body_kit : 0u);
            return complete;
        }
        return false;
    }
    static void set_slot(uint32_t& style, unsigned field, unsigned n) {
        const unsigned shift = 4 * field;
        style = (style & ~((15u << shift) & ~options)) | (n << shift);
    }
    static int find_field(uint32_t op) {
        for (int i = 0; i < 8; ++i) if (ops[i] == op) return i;
        return -1;
    }
    bool apply_field(Ped p, Vehicle car, unsigned field, unsigned idx) {
        if (field >= 8 || field == 4 || idx >= sizes[field]) return false;
        if (field == 5) {
            const auto tune = static_cast<Tune>(idx + 1);
            if (mount_.car == car) mount_ = {};
            if (ember_ && ride_ == car) {
                if (!in_trial()) return false;
                ember_power_ = tune;
            } else remember_power(car, tune);
            if (PED::GET_VEHICLE_PED_IS_USING(p, FALSE) == car &&
                VEHICLE::GET_PED_IN_VEHICLE_SEAT(car, -1) == p)
                apply_tune(p, car, tune);
            return true;
        }
        if (field == 6) VEHICLE::SET_VEHICLE_LIGHTS(car, idx == 0 ? 0 : 3);
        else if (!addVehiclePart(car, parts[field][idx])) return false;
        if (tracked_ != car) { tracked_ = car; look_ = 0; }
        set_slot(look_, field, idx + 1);
        return true;
    }
    Ped owner_{};
    Vehicle ride_{};
    float rate_ = 1.0f;
    bool smooth_ = false;
    bool burst_mode_ = false;
    Burst burst_{};
    bool scooter_mode_ = false;
    ScooterBoost scooter_{};
    ScooterRocket rocket_{};
    ScooterRoad road_{};
    // One reversible, session-only fit. Never serialize a vehicle handle.
    struct RocketMount { Vehicle car{}; uint32_t mode{}; };
    RocketMount mount_{};
    bool jets_armed() const { return rocket_.armed() || road_.armed(); }
    static bool rocket_focused() {
        DWORD process = 0;
        const auto window = GetForegroundWindow();
        return window && GetWindowThreadProcessId(window, &process) && process == GetCurrentProcessId();
    }
    FanEDrive fan_{};
    BikeCvt cvt_{};
    using Trial = BikeCvt::Trial;
    Trial trial_ = Trial::Stock;
    // Live only. Never put the Ember default or its overrides in powers_.
    bool ember_ = false;
    Tune ember_power_ = Tune::Normal;
    bool in_trial() const { return trial_ != Trial::Stock; }
    bool roll_applied_ = false;

    // Compare the complete opaque 16-byte handle. Never key power by model.
    struct Boost { Vehicle car; Tune power; };
    static constexpr unsigned capacity = 12;
    Boost powers_[capacity]{};
    unsigned count_ = 0, scan_ = 0;

    static bool live_vehicle(Vehicle car) {
        return car.valid() && (ENTITY::DOES_ENTITY_EXIST(car) & 0xff) &&
               (ENTITY::IS_ENTITY_A_VEHICLE(car) & 0xff);
    }
    // Read contact on the command tick. The HUD can still say "armed" on
    // takeoff, or show thrust briefly after landing. Require both probes.
    bool needs_landing(Vehicle car) const {
        if (!rocket_.armed() || ride_ != car) return false;
        return !nativeExists(0xB68DFF497791C813ull) || !nativeExists(0xD69AB11FF2A2EE6Aull) ||
               (ENTITY::IS_ENTITY_IN_AIR(car) & 0xff) ||
               !(VEHICLE::IS_VEHICLE_ON_ALL_WHEELS(car) & 0xff);
    }
    void select_player(Ped player) {
        if (owner_ == player) return;
        clock_.stop();
        owner_ = player;
        mount_ = {};
        tires_ = {};
        forget();
        count_ = scan_ = 0;
        tracked_ = {};
        look_ = 0;
    }
    Tune power_for(Vehicle car) const {
        for (unsigned i = 0; i < count_; ++i)
            if (powers_[i].car == car) return powers_[i].power;
        return Tune::Normal;
    }
    void remove_power(Vehicle car) {
        for (unsigned i = 0; i < count_; ++i) {
            if (powers_[i].car != car) continue;
            for (unsigned j = i + 1; j < count_; ++j) powers_[j - 1] = powers_[j];
            --count_;
            return;
        }
    }
    void remember_power(Vehicle car, Tune power) {
        remove_power(car);
        if (power == Tune::Normal) return;
        // Keep a driven car active if another build is placed beside it.
        if (count_ == capacity) {
            const unsigned oldest = powers_[0].car == ride_ ? 1 : 0;
            remove_power(powers_[oldest].car);
        }
        powers_[count_++] = {car, power};
    }
    void discard_vehicle(Vehicle car) {
        if (mount_.car == car) mount_ = {};
        remove_power(car);
        if (car == ride_) forget();
        if (car == tracked_) {
            tracked_ = {};
            look_ = 0;
        }
    }
    void finish_burst(const char* reason) {
        scooter_.finish(reason);
        scooter_mode_ = false;
        burst_.reset();
    }
    void pause_ember(Ped player, Vehicle car) {
        if (!in_trial()) return;
        if (rate_ != 1.f || roll_applied_) write_rate(player, car, 1.f);
        rate_ = 1.f;
        roll_applied_ = false;
        trial_ = Trial::Stock;
        cvt_.change_profile();
        if (burst_mode_) burst_.step(GetTickCount64(), 0.f, 1.f);
    }
    void forget() {
        rocket_.finish();
        road_.finish();
        fan_.finish();
        cvt_.finish();
        trial_ = Trial::Stock;
        ember_ = false;
        ember_power_ = Tune::Normal;
        roll_applied_ = false;
        finish_burst("driver or ride changed");
        ride_ = {};
        rate_ = 1.0f;
        smooth_ = false;
        burst_mode_ = false;
    }

    static void write_rate(Ped player, Vehicle ride, float rate) {
        if (ride.valid()) VEHICLE::SET_VEHICLE_CHEAT_POWER_INCREASE(ride, rate);
        else PED::SET_PED_MOVE_RATE_OVERRIDE(player, rate);
    }

    void reset() {
        if (fan_.armed() || jets_armed()) return forget(); // no persistent engine override
        if (cvt_.armed() && rate_ == 1.f && !roll_applied_) return forget();
        if (!ride_.valid() || live_vehicle(ride_)) write_rate(owner_, ride_, 1.0f);
        else discard_vehicle(ride_);
        forget();
    }

    // Keep the low-speed punch, then ease off the extra power from 36 to
    // 90 km/h. No speed limit, transmission edits, or invented RPM values.
    static float smooth_rate(float mps) {
        if (!(mps >= 0.f && mps < 25.f)) return 1.f;
        if (mps <= 10.f) return 2.f;
        const float t = (mps - 10.f) / 15.f;
        return 2.f - t * t * (3.f - 2.f * t);
    }
    void apply_tune(Ped player, Vehicle ride, Tune tune) {
        if (tune == Tune::Burst) {
            // Sample the game's mapped throttle/brake only for the current
            // driver. Never synthesize a key, change the horn or stack tunes.
            if (active() && ride_ != ride) reset();
            const bool scooter = PaintReport::model_key(ride) == mobility_scooter;
            const bool changed = scooter_mode_ != scooter;
            if (changed) {
                finish_burst("model changed");
                scooter_mode_ = scooter;
            }
            const float throttle = PAD::GET_CONTROL_NORMAL(0, 0x5B9FD4E2u); // INPUT_VEH_ACCELERATE
            float brake = PAD::GET_CONTROL_NORMAL(0, 0x6E1F639Bu); // INPUT_VEH_BRAKE
            if (ember_) {
                const float hand = PAD::GET_CONTROL_NORMAL(0, 0x65D24C98u);
                const float exit = PAD::GET_CONTROL_NORMAL(0, 0xFEFAB9B4u);
                if (!(hand >= 0.f && hand <= .05f && exit >= 0.f && exit <= .05f) ||
                    (PED::IS_PED_RAGDOLL(player) & 0xff)) brake = 1.f;
            }
            const auto now = GetTickCount64();
            const float rate = burst_.step(now, throttle, brake, scooter);
            // Log transitions only. A short throttle pulse can begin and end
            // between F9 samples. Never log continuous pedal input.
            if (scooter) {
                if (burst_.driving()) scooter_.step(player, ride, now, rate > 1.f);
                else scooter_.finish(burst_.end_reason());
            } else if (rate > 1.f && (!burst_mode_ || rate_ == 1.f))
                logLine("Vice Visor / NOS Burst / 5x engaged");
            else if (!changed && rate == 1.f && burst_mode_ && rate_ > 1.f)
                logLine("Vice Visor / NOS Burst / recharging");
            if (!in_trial() && burst_mode_ && ride_ == ride && rate_ == 1.f && rate == 1.f) return;
            set_rate(player, ride, rate, false, true);
        } else if (tune == Tune::Smooth) {
            const auto rate = smooth_rate(ENTITY::GET_ENTITY_SPEED(ride));
            if (!in_trial() && smooth_ && ride_ == ride && rate_ == 1.f && rate == 1.f) return;
            set_rate(player, ride, rate, true);
        } else {
            const float rate = tune == Tune::Ten ? 10.f : tune == Tune::Seven ? 7.f :
                               tune == Tune::Quick ? 5.f : tune == Tune::Sport ? 2.f : 1.f;
            set_rate(player, ride, rate);
        }
    }
    void set_rate(Ped player, Vehicle ride, float rate, bool smooth = false, bool burst = false) {
        // A command may arrive before the next per-frame validation.
        if (active() && ride_ != ride) reset();
        rocket_.finish();
        road_.finish();
        fan_.finish(); // a new throttle tune replaces the temporary 72V ride
        if (burst_mode_ && !burst) finish_burst("tune changed");
        // Keep the requested setting for F9 and the Garage. Only the live
        // engine override is eased while turning in CVT or a mounted trial.
        const float applied = cvt_.armed() || in_trial() ? cvt_.corner_rate(rate) : rate;
        roll_applied_ = in_trial() && !cvt_.armed() && applied > rate;
        write_rate(player, ride, applied);
        if (rate == 1.0f && !smooth && !burst && !cvt_.armed() && !in_trial()) {
            forget();
            return;
        }
        ride_ = ride;
        rate_ = rate;
        smooth_ = smooth;
        burst_mode_ = burst;
    }

    int vehicle_action(uint32_t op, uint64_t value, Ped player, Vehicle spawned = {}) {
        if (op < 10 || op > 19) return 5;
        const bool cvt = op == 13 && (value == live_cvt || value == extended_cvt ||
                                     value == restore_cvt_tune || value == reset_all_power);
        const bool fan = op == 13 && (value == fan_on || value == fan_off);
        const bool road = op == 13 && (value == rocket_street || value == rocket_grip);
        const bool rocket = road || (op == 13 && (value == rocket_on || value == rocket_off));
        if (op == 10 || op == 11) {
            if (value != 0) return 5;
        } else if (!cvt && !fan && !rocket) {
            const int field = find_field(op);
            if (field < 0 || value >= sizes[field]) return 5;
        }
        const Vehicle car = PED::GET_VEHICLE_PED_IS_USING(player, FALSE);
        if (spawned.valid() && car != spawned) return 8;
        if (!car.valid() || car == player || !(ENTITY::DOES_ENTITY_EXIST(car) & 0xff)) return 3;
        if (!(ENTITY::IS_ENTITY_A_VEHICLE(car) & 0xff) ||
            VEHICLE::GET_PED_IN_VEHICLE_SEAT(car, -1) != player) return 6;
        if (op == 13) {
            if (ember_ && ride_ == car && !in_trial()) return 43;
            if (!nativeExists(0x4C80A64DFE011982ull)) return 42;
            if (PED::IS_PED_ON_FOOT(player) & 0xff) return 6;
            // Reject before changing the saved road tune or resetting CVT.
            // Explicit disarm and repeat arm remain available while flying.
            if ((!rocket || road) && needs_landing(car)) return 45;
        }
        if (rocket) {
            const auto model = PaintReport::model_key(car);
            if (!model || model == UINT64_MAX) return 42;
            if (model != mobility_scooter) return 41;
            const bool current = jets_armed() && ride_ == car;
            if (value == rocket_off) {
                if (!current && mount_.car != car) return 43;
                mount_ = {};
                forget();
                const auto tune = power_for(car);
                if (tune != Tune::Normal) apply_tune(player, car, tune);
                return 1;
            }
            // A stale F10 action must never turn a held road throttle into
            // a takeoff. Only a deliberate cut can change motion axes.
            if (current && road != road_.armed()) return 46;
            const bool grip = value == rocket_grip;
            if (current && (!road || road_.grip() == grip)) return 1;
            if (!rocket_focused()) return 44;
            if (road) {
                if (!ScooterRoad::supported()) return 42;
                if (!ScooterRoad::launchable(player, car)) return 44;
            } else {
                if (!ScooterRocket::supported()) return 42;
                if (!ScooterRocket::launchable(player, car)) return 44;
            }
            // Pause NOS or the driver's tune without changing the Garage snapshot.
            if (active()) reset();
            ride_ = car;
            mount_ = {car, static_cast<uint32_t>(value)};
            if (road) road_.arm(grip);
            else rocket_.arm();
            return 1;
        }
        if (fan) {
            const auto model = PaintReport::model_key(car);
            if (!model || model == UINT64_MAX) return 42;
            if (model != FanEDrive::model) return 41;
            const bool current = fan_.armed() && ride_ == car;
            if (value == fan_off) {
                if (!current) return 43;
                forget();
                const auto tune = power_for(car);
                if (tune != Tune::Normal) apply_tune(player, car, tune);
                return 1;
            }
            // Use the same validated motion and pedal natives as Bike CVT.
            // Pause the selected acceleration tune. Garage saves retain it.
            if (!BikeCvt::supported()) return 42;
            if (spawned.valid()) {
                const float speed = ForwardMotion::speed(car);
                if (!(speed >= 0.f && speed <= 1.f)) return 44;
            }
            if (current) return 1;
            if (active()) reset();
            ride_ = car;
            fan_.arm();
            return 1;
        }
        if (cvt) {
            if (value == reset_all_power) {
                if (ride_ == car) cvt_.finish();
                return apply_field(player, car, 5, 0) ? 1 : 2;
            }
            const auto model = PaintReport::model_key(car);
            if (!model || model == UINT64_MAX) return 42;
            if (!BikeCvt::motorcycle(model)) return 41;
            if (!BikeCvt::supported()) return 42;
            const bool current = cvt_.armed() && ride_ == car && cvt_.model() == model;
            if (value == restore_cvt_tune) {
                if (!current) return 43;
                cvt_.finish();
                if (!active()) forget();
                return 1;
            }
            const bool extended = value == extended_cvt;
            if (current && cvt_.extended() == extended) return 1;
            // Keep the independent tune (and any running NOS timer). Only
            // the CVT session restarts when its assist ceiling changes.
            if (active() && ride_ != car) reset();
            if (cvt_.armed() && !current) discard_vehicle(car);
            cvt_.finish();
            ride_ = car;
            cvt_.enable(model, extended);
            return 1;
        }
        if (op == 13 && cvt_.armed() && ride_ == car && PaintReport::model_key(car) != cvt_.model())
            discard_vehicle(car);
        switch (op) {
        case 10:
            VEHICLE::SET_VEHICLE_FIXED(car);
            VEHICLE::SET_VEHICLE_BODY_HEALTH(car, 1000.0f);
            VEHICLE::SET_VEHICLE_ENGINE_HEALTH(car, 1000.0f);
            VEHICLE::SET_VEHICLE_PETROL_TANK_HEALTH(car, 1000.0f);
            return 1;
        case 11:
            VEHICLE::SET_VEHICLE_DIRT_LEVEL(car, 0.0f);
            return 1;
        default:
            return apply_field(player, car, find_field(op), static_cast<unsigned>(value)) ? 1 : 2;
        }
    }

};

} // namespace visor
