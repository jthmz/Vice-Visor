#pragma once

struct Request {
    uint32_t id, op;
    uint64_t value;
    uint32_t flags, reserved;
};
static_assert(sizeof(Request) == 24 && offsetof(Request, flags) == 16);

struct PedVisibility {
    unsigned checks = 0;
    unsigned elapsed_ms = 0;
    bool visible = false;
    bool ready = false;
};

// Shared by the synchronous single-ped path and the tick-driven storm.
// Zero means the caller should check the same handle on a later frame.
int poll_visibility(Ped ped, Ped player, PedVisibility& check, uint64_t started) {
    ++check.checks;
    check.elapsed_ms = static_cast<unsigned>(GetTickCount64() - started);
    if (!(ENTITY::DOES_ENTITY_EXIST(ped) & 0xff)) return 2;
    if (local_player() != player) return 7;
    check.visible = (ENTITY::IS_ENTITY_VISIBLE(ped) & 0xff) != 0;
    check.ready = (PED::IS_PED_READY_TO_RENDER(ped) & 0xff) != 0;
    if (check.visible && check.ready) return 1;
    if (check.elapsed_ms >= 2000 || check.checks >= 41) return 11;
    if (!check.visible) ENTITY::SET_ENTITY_VISIBLE(ped, TRUE);
    return 0;
}

// The game streams out a new ped it does not own, which can leave an animal
// heard but never seen. Hold the newest few as mission entities, as Kerosene
// 9bdbe08 src/peds.cpp does, and hand the oldest back so they cannot pile up.
struct KeptPeds {
    static constexpr unsigned capacity = 8;
    Ped slots[capacity]{};
    unsigned next = 0;
    void keep(Ped ped, Ped player) {
        for (Ped held : slots) if (held == ped) return;
        ENTITY::SET_ENTITY_AS_MISSION_ENTITY(ped, TRUE, TRUE);
        Ped old = slots[next];
        slots[next] = ped;
        next = (next + 1) % capacity;
        if (old.valid() && old != player && (ENTITY::DOES_ENTITY_EXIST(old) & 0xff))
            ENTITY::SET_ENTITY_AS_NO_LONGER_NEEDED(reinterpret_cast<Any>(&old));
    }
} kept_peds;

// Async creation can return a valid ped with its visibility flag still off.
// Only show the new handle. Wait on the script fiber, never the F10 thread.
// Visible means enabled for drawing, independent of the current camera angle.
int show_spawned_ped(Ped ped, Ped player, PedVisibility& check) {
    if (ped == player) return 2;
    if (local_player() != player) return 7;
    kept_peds.keep(ped, player);
    ENTITY::SET_ENTITY_VISIBLE(ped, TRUE);
    // A fixed frame count cuts the streaming window short on fast PCs.
    // Check on the next frame, then at 50 ms intervals for up to two seconds.
    const auto started = GetTickCount64();
    check = {};
    for (;;) {
        scriptWait(check.checks ? 50 : 0);
        if (const int result = poll_visibility(ped, player, check, started)) return result;
    }
}

// Correct only local height differences. Never use a terrain probe for
// indoor floor placement, where it could pick a roof or another level.
void adjust_terrain(Vector3& at) {
    Vector3 probe = at;
    probe.z += 4.f;
    alignas(16) float height[4]{}, normal[4]{};
    const BOOL hit = MISC::GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD(
        probe, reinterpret_cast<Any>(height), reinterpret_cast<Any>(normal));
    if ((hit & 0xff) && std::isfinite(height[0]) && std::fabs(height[0] - at.z) < 4.f)
        at.z = height[0];
}

// Single vehicle spawns only. The scene manager owns the showroom's fixed bays.
// Collision registration can lag a successful spawn, so briefly reserve its
// world position as well. No entity handles, ownership or cleanup calls.
struct VehicleSpots {
    struct Spot { Vector3 at{}; uint64_t until = 0; };
    static constexpr unsigned capacity = 8;
    Spot recent[capacity]{};
    unsigned next = 0;

    void reserve(Vector3 at) {
        recent[next] = {at, GetTickCount64() + 2000};
        next = (next + 1) % capacity;
    }
    static float distance2(Vector3 a, Vector3 b) {
        const float x = a.x - b.x, y = a.y - b.y, z = a.z - b.z;
        return x*x + y*y + z*z;
    }
    bool reserved(Vector3 at, uint64_t now) const {
        for (const auto& spot : recent)
            if (now < spot.until && distance2(spot.at, at) < 6.f * 6.f) return true;
        return false;
    }

    template<class CheckVehicle>
    int choose(Ped p, Vector3 offset, bool side, Vector3& at, CheckVehicle check,
               bool near_rider, Vector3 aim = {}) const {
        if (!nativeExists(0xBC7CEFEA7DA35C12ull)) return 26; // IS_POSITION_OCCUPIED
        const auto here = ENTITY::GET_ENTITY_COORDS(p, FALSE);
        if (!std::isfinite(here.x) || !std::isfinite(here.y) || !std::isfinite(here.z)) return 7;
        const auto now = GetTickCount64();
        // Ordinary vehicles keep the requested distance along their original
        // axis. The E-Moto seat request has a six-metre reach. Use a small
        // fan ahead of the player instead of sending the bike 8-14 m away.
        constexpr float radius = 2.6f;
        constexpr float shifts[] = {0.f, 1.f, -1.f, 2.f, -2.f};
        const auto occupied = [&](Vector3 where) {
            return distance2(here, where) <= radius * radius || reserved(where, now) ||
                (MISC::IS_POSITION_OCCUPIED(where, radius, FALSE, TRUE, TRUE, FALSE, FALSE, p, FALSE) & 0xff);
        };
        // Optional horizontal unit direction for an E-Moto parking fan.
        // Rotate positions before any occupancy checks. Heading is unchanged.
        const bool rotate = near_rider && (aim.x != 0.f || aim.y != 0.f);
        if (rotate && !(std::abs(aim.x*aim.x + aim.y*aim.y - 1.f) < .001f)) return 7;
        bool bad_surface = false;
        for (float shift : shifts) {
            Vector3 candidate = offset;
            if (shift != 0.f) {
                if (near_rider) {
                    const bool wide = std::abs(shift) > 1.f;
                    candidate.x = (shift < 0.f ? -1.f : 1.f) * (wide ? 5.25f : 3.25f);
                    candidate.y = wide ? 1.6f : 4.25f;
                } else if (side) candidate.y += 7.5f * shift;
                else candidate.x += 6.25f * shift;
            }
            if (rotate) {
                at = {here.x + candidate.y * aim.x + candidate.x * aim.y,
                      here.y + candidate.y * aim.y - candidate.x * aim.x, here.z, 0.f};
            } else if (shift != 0.f) {
                at = ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(p, candidate);
            }
            if (!std::isfinite(at.x) || !std::isfinite(at.y) || !std::isfinite(at.z)) return 7;
            if (occupied(at)) continue;
            const float original_z = at.z;
            if (!check(at)) {
                bad_surface = true;
                continue;
            }
            // Both street and water corrections need clearance at their final
            // height. Only the E-Moto seat has a six-metre reach.
            if (!std::isfinite(at.z) || (near_rider && distance2(here, at) > 36.f) ||
                (at.z != original_z && occupied(at))) continue;
            return 1;
        }
        return bad_surface ? 68 : 30;
    }
} vehicle_spots;

// Both the initial write and each short-lived follow-up operate on the
// original script reference. Never look up a nearby or current vehicle.
inline bool same_spawn(Ped player, Vehicle car, uint64_t expected, bool allow_driver,
                       Vehicle entering = {}) {
    if (!expected || !player.valid() || !car.valid() || car == player ||
        local_player() != player || (!allow_driver && !(PED::IS_PED_ON_FOOT(player) & 0xff)) ||
        !(ENTITY::DOES_ENTITY_EXIST(car) & 0xff) || !nativeExists(0xA03313B33C26950Bull) ||
        !(ENTITY::IS_ENTITY_A_VEHICLE(car) & 0xff))
        return false;

    // Spawning can yield. Confirm the full model key (the SDK's Hash
    // wrapper truncates it), script ownership and an empty cabin first.
    constexpr uint64_t model = 0x6DEF2C9A2589560Cull;
    if (!nativeExists(model) || !nativeExists(0xB24B442EEC7E6F09ull) || // mission entity
        !nativeExists(0x341ECCCD9DD4E67Full) || // belongs to this script
        !nativeExists(0x8F49AC9944BF22DDull) || // driver
        !nativeExists(0x355B131B1FAD3E4Eull) || // seat free
        !nativeExists(0x8832864DA60C0E9Aull) || // passenger count
        vh::invoke<uint64_t>(model, car) != expected ||
        ((ENTITY::IS_ENTITY_A_MISSION_ENTITY(car) & 0xff) &&
         !(ENTITY::DOES_ENTITY_BELONG_TO_THIS_SCRIPT(car) & 0xff)) ||
        VEHICLE::GET_VEHICLE_NUMBER_OF_PASSENGERS(car) != 0)
        return false;
    const Ped driver = VEHICLE::GET_PED_IN_VEHICLE_SEAT(car, -1);
    if (driver.valid()) return allow_driver && driver == player;
    // An exact, locally verified entry target can reserve the empty seat
    // before the driver handle settles. Ordinary callers still need it free.
    return (allow_driver && entering == car) ||
        (VEHICLE::IS_VEHICLE_SEAT_FREE(car, -1) & 0xff) != 0;
}

// In-game part IDs and slot semantics documented by the Kerosene team:
// https://kerosene.gg/research/vehicles/trackers/ . Signatures from the
// pinned ViceHook SDK. Do not swap presets or touch unrelated parts.
struct NewCarChecks {
    static constexpr uint32_t slot = 0x8C570222u;
    static constexpr uint64_t read_part = 0x5F92584040AFFA8Bull;
    static constexpr uint64_t remove_part = 0xBAF45734DD937C4Eull;
    struct Pending {
        Ped owner{};
        Vehicle car{};
        uint64_t model = 0, born = 0;
        unsigned step = 0;
    };
    Pending pending[32]{};
    unsigned next = 0;

    static bool known(uint32_t item) {
        return item == 0x8BC8BE8Du || item == 0x3A402C7Eu || item == 0xBCD8A25Fu ||
               item == 0x6CFDDD3Eu || item == 0x2147F71Cu;
    }
    static uint32_t read(Vehicle car) {
        return vh::invoke<uint32_t>(read_part, car, uint64_t(slot));
    }
    static void clear_tracker(Vehicle car, bool final) {
        uint32_t part = read(car);
        if (known(part)) {
            vh::invoke<void>(remove_part, car, uint64_t(part));
            part = read(car);
            if (known(part)) {
                vh::invoke<void>(remove_part, car, uint64_t(slot));
                part = read(car);
            }
        }
        if (final) logLine(!part ? "Vice Visor / new vehicle / tracker slot clear" :
            known(part) ? "Vice Visor / new vehicle / tracker still fitted" :
                          "Vice Visor / new vehicle / tracker slot unknown, left unchanged");
    }
    void start(Ped player, Vehicle car, uint64_t model) {
        if (!nativeExists(read_part) || !nativeExists(remove_part)) {
            logLine("Vice Visor / new vehicle / tracker check unavailable");
            return;
        }
        clear_tracker(car, false);
        for (auto& old : pending) if (old.car == car) old = {};
        for (auto& job : pending) if (!job.car.valid()) {
            job = {player, car, model, GetTickCount64(), 0};
            return;
        }
        logLine("Vice Visor / new vehicle / late tracker checks at capacity");
    }
    // A preset can install its parts after the spawner returns. Limit
    // follow-ups to one due vehicle per existing script tick, never wait.
    void tick(Ped player, uint64_t now) {
        constexpr unsigned delays[] = {300, 1500, 5000};
        for (unsigned i = 0; i < 32; ++i) {
            const unsigned at = (next + i) % 32;
            auto& job = pending[at];
            if (!job.car.valid()) continue;
            const auto age = now - job.born;
            if (job.owner != player || age > 8000) { job = {}; continue; }
            if (age < delays[job.step]) continue;
            next = (at + 1) % 32;
            if (!same_spawn(player, job.car, job.model, true) ||
                !nativeExists(read_part) || !nativeExists(remove_part)) {
                job = {};
                return;
            }
            const bool final = age >= delays[2];
            clear_tracker(job.car, final);
            if (final) job = {};
            else job.step = age >= delays[1] ? 2u : 1u;
            return;
        }
    }
};
NewCarChecks new_car_checks;

inline void prepare_new_vehicle(Ped player, Vehicle car, uint64_t expected) {
    if (!same_spawn(player, car, expected, false)) return;

    // These are independent optional natives. A missing flag must not
    // break spawning, seating, paint or the player's existing vehicles.
    if (nativeExists(0x12C6863A44A5C057ull)) VEHICLE::SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER(car, TRUE);
    if (nativeExists(0x200DA36593CD037Eull)) VEHICLE::SET_VEHICLE_IS_STOLEN(car, FALSE);
    if (nativeExists(0xAF1B44ADE11A2AB3ull)) VEHICLE::SET_VEHICLE_ALARM(car, FALSE);
    new_car_checks.start(player, car, expected);

    // Report what the game actually returned, not success from a void call.
    if (nativeExists(0x14E9193CDDCCA2CFull) && (VEHICLE::IS_VEHICLE_STOLEN(car) & 0xff))
        logLine("Vice Visor / new vehicle / still marked stolen");
    if (nativeExists(0xBADBA0A62170658Bull) && (VEHICLE::IS_VEHICLE_ALARM_ACTIVATED(car) & 0xff))
        logLine("Vice Visor / new vehicle / alarm still active");
}

template<class CheckVehicle>
int create_checked(const Request& r, Ped p, Entity* spawned, PedVisibility* visibility, CheckVehicle check,
                   bool near_rider = false, Vector3 aim = {}) {
    // Low bits choose forward / left / right. Bits 2-3 select spacing.
    const unsigned side = r.flags & 3;
    const unsigned space = (r.flags >> 2) & 3;
    const bool enter = (r.flags & 16) != 0;
    if (!r.value || r.flags >= 32 || side == 3 || space == 3 ||
        (enter && r.op != 1)) return 5;
    if (!(PED::IS_PED_ON_FOOT(p) & 0xff)) return 4;
    constexpr float metres[] = {5.f, 8.f, 12.f};
    const float d = metres[space];
    const Vector3 offset{side == 1 ? -d : side == 2 ? d : 0.f, side ? 0.f : d, 0.f, 0.f};
    Vector3 at = ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(p, offset);
    const float heading = ENTITY::GET_ENTITY_HEADING(p);
    if (!std::isfinite(at.x) || !std::isfinite(at.y) || !std::isfinite(at.z) ||
        !std::isfinite(heading)) return 7;

    // A horizontal offset on a rising trail can put a small animal underground.
    // Correct only local height differences. Ignore distant roofs and failed probes.
    if (r.op == 2) adjust_terrain(at);
    Entity out{};
    BOOL accepted = FALSE;
    switch (r.op) {
        case 1: {
            const int space_result = vehicle_spots.choose(p, offset, side != 0, at, check, near_rider, aim);
            if (space_result != 1) return space_result;
            accepted = spawnVehicle(r.value, at, heading, &out);
            break;
        }
        // Headings are radians in this game (ViceHook v0.9.0 docs/lua-api.md).
        // Adding 180 turned the ped about 233 degrees, never to face the player.
        case 2: accepted = spawnPed(r.value, at, heading + 3.14159265f, &out); break;
        case 3: accepted = spawnObject(r.value, at, &out); break;
        default: return 5;
    }
    if (!accepted || !out.valid() || !(ENTITY::DOES_ENTITY_EXIST(out) & 0xff)) return 2;
    if (r.op == 1) {
        vehicle_spots.reserve(at);
        prepare_new_vehicle(p, out, r.value);
    }
    if (r.op == 2) {
        PedVisibility local{};
        const int result = show_spawned_ped(out, p, visibility ? *visibility : local);
        if (result != 1) return result;
    }
    if (spawned) *spawned = out;
    // A spawn can yield across game frames. Recheck before taking the seat.
    if (enter) {
        if (local_player() != p || !(PED::IS_PED_ON_FOOT(p) & 0xff) ||
            VEHICLE::GET_PED_IN_VEHICLE_SEAT(out, -1).valid()) return 8;
        PED::SET_PED_INTO_VEHICLE(p, out, -1);
        scriptWait(0);
        if (local_player() != p || PED::GET_VEHICLE_PED_IS_USING(p, FALSE) != out) return 8;
    }
    return 1;
}

int create(const Request& r, Ped p, Entity* spawned = nullptr, PedVisibility* visibility = nullptr) {
    return create_checked(r, p, spawned, visibility, [](Vector3) { return true; });
}
