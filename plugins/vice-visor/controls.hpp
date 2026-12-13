#pragma once

// Include after ViceHook 0.9.0 main.h and natives.h. Call on the script fiber.
// Part catalog and example parameters from 0x000NULL/vicehook v0.9.0,
// menu/spawnlist.h and menu/menu.cpp. Only the listed part IDs are accepted.
namespace visor {

struct Controls {
    bool active() const { return owner_.valid(); }

    // The menu sends a selection index. Acknowledging a void SDK operation
    // means it was issued. The game may still override it during a scene.
    int apply(uint32_t op, uint64_t value, Ped player) {
        if (!player.valid()) return 2;
        switch (op) {
        case 10: case 11: case 12: case 13: case 14: case 15:
            return vehicle_action(op, value, player);
        case 20:
            if (value >= 24) return 5;
            CLOCK::SET_CLOCK_TIME(static_cast<int>(value), 0, 0, FALSE);
            return 1;
        case 21:
            return weather(value);
        case 30: {
            if (value > 2) return 5;
            if (!PED::IS_PED_ON_FOOT(player)) return 4;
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
    void tick(Ped player) {
        if (!active()) return;
        if (!player.valid() || player != owner_) {
            forget();
            return;
        }
        if (ride_.valid()) {
            if (!ENTITY::DOES_ENTITY_EXIST(ride_)) {
                forget();
                return;
            }
            if (PED::GET_VEHICLE_PED_IS_USING(player, FALSE) != ride_ ||
                VEHICLE::GET_PED_IN_VEHICLE_SEAT(ride_, -1) != player) {
                reset();
                return;
            }
        } else if (!PED::IS_PED_ON_FOOT(player)) {
            reset();
            return;
        }
        write_rate(owner_, ride_, rate_);
    }

private:
    Ped owner_{};
    Vehicle ride_{};
    float rate_ = 1.0f;

    void forget() {
        owner_ = {};
        ride_ = {};
        rate_ = 1.0f;
    }

    static void write_rate(Ped player, Vehicle ride, float rate) {
        if (ride.valid()) VEHICLE::SET_VEHICLE_CHEAT_POWER_INCREASE(ride, rate);
        else PED::SET_PED_MOVE_RATE_OVERRIDE(player, rate);
    }

    void reset() {
        write_rate(owner_, ride_, 1.0f);
        forget();
    }

    void set_rate(Ped player, Vehicle ride, float rate) {
        // A command may arrive before the next per-frame validation.
        if (active() && owner_ != player) forget();
        if (active() && ride_ != ride) {
            if (!ride_.valid() || ENTITY::DOES_ENTITY_EXIST(ride_)) reset();
            else forget();
        }
        write_rate(player, ride, rate);
        if (rate == 1.0f) {
            forget();
            return;
        }
        owner_ = player;
        ride_ = ride;
        rate_ = rate;
    }

    int vehicle_action(uint32_t op, uint64_t value, Ped player) {
        // Paint 1: Harbor Grey, Mahogany, Yellow Bird, Pistachio Green,
        // Dark Blue, Harbor Blue, Pure Violet, Pink.
        constexpr uint32_t paint[] = {
            0x1E999670u, 0xBD7415B9u, 0x05F909B9u, 0x61474F9Au,
            0xB0682DDCu, 0xF2E0D1BBu, 0x157F8FF3u, 0xC2526BAEu
        };
        // Window tint: Light Smoke, Medium Smoke, Deep Smoke, Dark Smoke,
        // Cyan, Purple.
        constexpr uint32_t tint[] = {
            0x65F5E3D7u, 0x616A4F6Au, 0x2CF4CAFCu,
            0x1B1B682Du, 0x77551085u, 0x9DF037C6u
        };
        constexpr float power[] = {1.0f, 2.0f, 5.0f};
        constexpr uint32_t counts[] = {1, 1, 8, 3, 2, 6};
        if (value >= counts[op - 10]) return 5;
        const Vehicle car = PED::GET_VEHICLE_PED_IS_USING(player, FALSE);
        if (!car.valid() || !ENTITY::DOES_ENTITY_EXIST(car)) return 3;
        if (!ENTITY::IS_ENTITY_A_VEHICLE(car) ||
            VEHICLE::GET_PED_IN_VEHICLE_SEAT(car, -1) != player) return 6;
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
        case 12:
            return addVehiclePart(car, paint[value]) ? 1 : 2;
        case 13:
            set_rate(player, car, power[value]);
            return 1;
        case 14:
            VEHICLE::SET_VEHICLE_LIGHTS(car, value == 0 ? 0 : 3);
            return 1;
        case 15:
            return addVehiclePart(car, tint[value]) ? 1 : 2;
        default:
            return 2;
        }
    }

    // Jenkins one-at-a-time hash for lowercase weather names.
    static constexpr Hash weather_key(const char* name) {
        Hash key = 0;
        while (*name) {
            key += static_cast<unsigned char>(*name++);
            key *= 1025u;
            key ^= key >> 6;
        }
        key *= 9u;
        key ^= key >> 11;
        return key * 32769u;
    }

    static int weather(uint64_t choice) {
        static constexpr Hash keys[] = {
            weather_key("sunny"), weather_key("am_clear"), weather_key("am_mixed"),
            weather_key("fog"), weather_key("am_heavyrain"), weather_key("am_thunder_storm")
        };
        if (choice > 6) return 5;
        if (choice == 0) MISC::CLEAR_WEATHER_TYPE_PERSIST();
        else MISC::SET_WEATHER_TYPE(keys[choice - 1], TRUE, FALSE, TRUE, 0.0f, FALSE, FALSE);
        return 1;
    }
};

} // namespace visor
