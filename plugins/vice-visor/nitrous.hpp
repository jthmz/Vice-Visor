#pragma once
#include "paint.hpp"

namespace { Ped local_player(); }

namespace visor {

// Kerosene fa6cc9a (MIT), data/vehicle_{model_parts,parts}.txt and vehshop.cpp.
// These 29 models list the Nitrous Boost part in at least one kit. Check the
// actual fit separately. Full model keys from ViceHook v0.9.0 menu/spawnlist.h.
struct Nitrous {
    static constexpr uint32_t flag = 1u << 23;
    static constexpr uint32_t part = 0x587B20F4, slot = 0xCF237743;

    static bool supports(uint64_t model) {
        switch (model) {
        case 0x40992EE4E6B8203Dull: // baller8
        case 0x4892BE1F9E76DE37ull: // banshee
        case 0xE10EC77986103679ull: // cavalcade3
        case 0xEAAF21F38026627Dull: // coquette
        case 0xAEBBE86DFF3FAC68ull: // crawler
        case 0x321B763D05866BADull: // cypher
        case 0x72D7BF7ED381CA0Cull: // dominator9
        case 0x2E0B7176D1978A5Cull: // dubsta
        case 0xD3A19CECE719C563ull: // elegy
        case 0x1A57DBC37E9F7092ull: // greta
        case 0x45F41128D3E3CCE2ull: // growler
        case 0xFDF0D712CD97F52Cull: // hellion
        case 0x541613F9417C82BAull: // infernus2
        case 0xFC18EF4CCE88602Dull: // italirsx
        case 0x910B1F8191B0BE04ull: // jugular
        case 0x0969E976D376E60Bull: // landstalker2
        case 0x7BC49229355A3150ull: // mambagt
        case 0xA4E829B7E368EF47ull: // nimbe
        case 0xD97CB42A0C5CC67Dull: // paragon
        case 0xB0BE6E84D970FC62ull: // parkland
        case 0x7D409A35DAD5745Bull: // phoenix
        case 0x0BF60E4074345147ull: // picador
        case 0x3907B800D6180FB1ull: // pmp700
        case 0x503D4B6178ED53FFull: // schafter3
        case 0x074C429DDE950BC5ull: // sfb1000
        case 0x17E47FD641C94862ull: // sultan
        case 0xC5DFEB180225A12Aull: // tempesta
        case 0x3D45E1E69EC09232ull: // tulip
        case 0xE2DB600C92AC9F01ull: // zorrusso
            return true;
        default:
            return false;
        }
    }

    // Garage captures record only an observed part. Ordinary vehicles with
    // no such part require no extra slot queries.
    static bool installed(uint64_t model, const uint32_t* ids, int n) {
        if (!supports(model) || !ids || n <= 0 || n > capacity) return false;
        for (int i = 0; i < n; ++i)
            if (ids[i] == part) return inspect(ids, n) == Present;
        return false;
    }

    // A freshly spawned car can be parked. Don't yield or change the driver's
    // vehicle here. Submission is provisional until a check or capture.
    static bool fit(Vehicle car, uint64_t expected) {
        if (!supports(expected) || !live(car) || PaintReport::model_key(car) != expected)
            return false;
        const auto state = read(car);
        return state == Present || (state == Empty && addVehiclePart(car, part));
    }

    // Operation 22. Install, inspect or remove exactly the catalog item.
    static int apply(Ped player, uint64_t choice) {
        if (choice > 2) return 5;
        if (!player.valid() || local_player() != player) return 7;
        const auto car = PED::GET_VEHICLE_PED_IS_USING(player, FALSE);
        if (!car.valid() || car == player || !(ENTITY::DOES_ENTITY_EXIST(car) & 0xff)) return 3;
        if (!(ENTITY::IS_ENTITY_A_VEHICLE(car) & 0xff) ||
            VEHICLE::GET_PED_IN_VEHICLE_SEAT(car, -1) != player) return 6;
        const auto model = PaintReport::model_key(car);
        if (!model) return Unreadable;
        if (!supports(model)) return 33;

        const auto before = read(car);
        const bool remove = choice == 2;
        if (choice == 1 || before != (remove ? Present : Empty)) return before;
        if (!(remove ? removeVehiclePart(car, part) : addVehiclePart(car, part))) return 35;

        // ViceHook applies part updates a frame later. Allow a slow kit to
        // settle. Never repeat a write or touch a new occupant's vehicle.
        constexpr unsigned waits[] = {0, 50, 100, 200};
        for (const auto ms : waits) {
            scriptWait(ms);
            if (local_player() != player || PED::GET_VEHICLE_PED_IS_USING(player, FALSE) != car ||
                !live(car) || VEHICLE::GET_PED_IN_VEHICLE_SEAT(car, -1) != player ||
                PaintReport::model_key(car) != model) return 7;
            const auto after = read(car);
            if (after == Unreadable || after == Conflict) return after;
            if (after != before) return remove ? 37 : Present;
        }
        return 35;
    }

private:
    static constexpr int capacity = 512;
    enum State : int { Present = 1, Unreadable = 10, Conflict = 34, Empty = 36 };

    static bool live(Vehicle car) {
        return car.valid() && (ENTITY::DOES_ENTITY_EXIST(car) & 0xff) &&
               (ENTITY::IS_ENTITY_A_VEHICLE(car) & 0xff);
    }

    static State inspect(const uint32_t* ids, int n) {
        constexpr uint64_t slot_of = 0xAC7E989CA0303B7Aull;
        if (n <= 0 || n > capacity || !nativeExists(slot_of) ||
            vh::invoke<uint32_t>(slot_of, part) != slot) return Unreadable;
        State state = Empty;
        for (int i = 0; i < n; ++i) {
            const uint32_t item = ids[i];
            if (!item || item == UINT32_MAX) return Unreadable;
            if (item == part) state = Present;
            else if (vh::invoke<uint32_t>(slot_of, item) == slot) return Conflict;
        }
        return state;
    }

    static State read(Vehicle car) {
        uint32_t ids[capacity]{};
        const int count = getVehicleParts(car, ids, capacity);
        return inspect(ids, count);
    }
};
} // namespace visor
