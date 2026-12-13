#pragma once

// Include after ViceHook 0.9.0 main.h and natives.h. Call on the script fiber.
// Part catalog and example parameters from 0x000NULL/vicehook v0.9.0,
// menu/spawnlist.h and menu/menu.cpp. Only the listed part IDs are accepted.
namespace visor {

// Keep these one-based choices in sync with garage.rs. Zero leaves a slot
// alone. Saved files never supply raw part IDs to ViceHook.
struct Controls {
    static constexpr uint32_t ops[] = {12, 15, 16, 17, 18, 13, 14, 19};
    static constexpr uint32_t sizes[] = {8, 6, 4, 8, 14, 3, 2, 8};
    static constexpr uint32_t parts[8][14] = {
        {0x1E999670, 0xBD7415B9, 0x05F909B9, 0x61474F9A,
         0xB0682DDC, 0xF2E0D1BB, 0x157F8FF3, 0xC2526BAE},
        {0x65F5E3D7, 0x616A4F6A, 0x2CF4CAFC, 0x1B1B682D, 0x77551085, 0x9DF037C6},
        {0x6B5C3311, 0x9A2FFC41, 0xCCB1EBDE, 0xDF912DC6},
        {0x4C414588, 0x57FC5D06, 0x59CD60A8, 0x7CFC26FD,
         0x43B5481D, 0xB2A8A80F, 0x568675D0, 0x7A98FF1A},
        {0x1A4F9A66, 0x342B04DA, 0x82B967D4, 0x628D0D5F, 0x1B76F49F,
         0x160C18A8, 0xCF70D000, 0xAF30ACC9, 0xF01C02BB, 0x1CE9C9CA,
         0x3B2EEA52, 0xAC091E72, 0xF10AF009, 0x6AC1534C},
        {}, {},
        {0xB0A8AB70, 0xFA3E35A5, 0xA999392E, 0x72F3A38B,
         0xCFB2612E, 0x011C9F39, 0x41439184, 0xE775A937}
    };

    static bool valid_style(uint32_t style) {
        for (auto n : sizes) {
            if ((style & 15) > n) return false;
            style >>= 4;
        }
        return style == 0;
    }

    // Only the current driver's car may be sampled. The caller reads the
    // 64-bit model key on the same script tick without yielding.
    int capture(Ped p, Vehicle& car, uint32_t& style) const {
        car = PED::GET_VEHICLE_PED_IS_USING(p, FALSE);
        if (!car.valid() || !ENTITY::DOES_ENTITY_EXIST(car)) return 3;
        if (!ENTITY::IS_ENTITY_A_VEHICLE(car) ||
            VEHICLE::GET_PED_IN_VEHICLE_SEAT(car, -1) != p) return 6;
        uint32_t ids[512]{};
        const int count = getVehicleParts(car, ids, 512);
        if (count < 0 || count > 512) return 10;
        // The SDK can list a preset as its components. Retain successful
        // studio choices for this entity, preferring any identifiable part.
        style = tracked_ == car ? look_ : 0;
        style &= ~(15u << 20);
        if (owner_ == p && ride_ == car) style |= (rate_ == 5.f ? 3u : 2u) << 20;
        for (int i = 0; i < count; ++i)
            for (unsigned field = 0; field < 8; ++field)
                for (unsigned j = 0; j < sizes[field]; ++j)
                    if (ids[i] && parts[field][j] == ids[i]) set_slot(style, field, j + 1);
        return 1;
    }

    // Restore only onto the new entity, never a car selected before a yield.
    // Apply wheels before rims. Power requires taking the driver's seat.
    bool restore(Ped p, Vehicle car, uint32_t style) {
        if (!valid_style(style) || !car.valid() || !ENTITY::DOES_ENTITY_EXIST(car) ||
            !ENTITY::IS_ENTITY_A_VEHICLE(car)) return false;
        bool complete = true;
        constexpr unsigned order[] = {0, 7, 1, 2, 4, 3, 6, 5};
        for (unsigned field : order) {
            const unsigned n = (style >> (4 * field)) & 15;
            if (!n) continue;
            if (field == 5 && VEHICLE::GET_PED_IN_VEHICLE_SEAT(car, -1) != p) {
                if (n > 1) complete = false;
                continue;
            }
            if (!apply_field(p, car, field, n - 1)) complete = false;
        }
        return complete;
    }

    bool active() const { return owner_.valid(); }

    // The menu sends a selection index. Acknowledging a void SDK operation
    // means it was issued. The game may still override it during a scene.
    int apply(uint32_t op, uint64_t value, Ped player) {
        if (!player.valid()) return 2;
        switch (op) {
        case 10: case 11: case 12: case 13: case 14: case 15: case 16: case 17: case 18: case 19:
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
        if (!player.valid()) { tracked_ = {}; look_ = 0; }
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
    Vehicle tracked_{};
    uint32_t look_ = 0;
    static void set_slot(uint32_t& style, unsigned field, unsigned n) {
        const unsigned shift = 4 * field;
        style = (style & ~(15u << shift)) | (n << shift);
    }
    static int find_field(uint32_t op) {
        for (int i = 0; i < 8; ++i) if (ops[i] == op) return i;
        return -1;
    }
    bool apply_field(Ped p, Vehicle car, unsigned field, unsigned idx) {
        constexpr float power[] = {1.f, 2.f, 5.f};
        if (field >= 8 || idx >= sizes[field]) return false;
        if (field == 5) set_rate(p, car, power[idx]);
        else if (field == 6) VEHICLE::SET_VEHICLE_LIGHTS(car, idx == 0 ? 0 : 3);
        else if (!addVehiclePart(car, parts[field][idx])) return false;
        if (tracked_ != car) { tracked_ = car; look_ = 0; }
        set_slot(look_, field, idx + 1);
        return true;
    }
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
        if (op < 10 || op > 19) return 5;
        if (op == 10 || op == 11) {
            if (value != 0) return 5;
        } else {
            const int field = find_field(op);
            if (field < 0 || value >= sizes[field]) return 5;
        }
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
        default:
            return apply_field(player, car, find_field(op), static_cast<unsigned>(value)) ? 1 : 2;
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
