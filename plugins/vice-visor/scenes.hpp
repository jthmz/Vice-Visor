#pragma once

// Script-fiber state only. The callback carries aggregate counts, never game
// handles. Every reference originates in a successful local spawn. No area
// search, no ambient cleanup, no entity references persisted across reloads.
namespace scene {

// ViceHook 0.9.0 heading inputs are radians, including spawnVehicle.
constexpr float pi = 3.14159265f;

inline bool finite(Vector3 v) {
    return std::isfinite(v.x) && std::isfinite(v.y) && std::isfinite(v.z);
}

inline float distance2(Vector3 a, Vector3 b) {
    const float x = a.x - b.x, y = a.y - b.y, z = a.z - b.z;
    return x*x + y*y + z*z;
}

inline bool on_foot(Ped p) {
    return p.valid() && local_player() == p && (PED::IS_PED_ON_FOOT(p) & 0xff) &&
           !(PED::IS_PED_DEAD_OR_DYING(p, FALSE) & 0xff);
}

inline bool supported(bool vehicle) {
    if (!nativeExists(0x6DEF2C9A2589560Cull) || // GET_ENTITY_MODEL, full-width key
        !nativeExists(0xBC7CEFEA7DA35C12ull) || // IS_POSITION_OCCUPIED
        !nativeExists(0xB24B442EEC7E6F09ull) || // IS_ENTITY_A_MISSION_ENTITY
        !nativeExists(0x341ECCCD9DD4E67Full)) return false; // script ownership
    if (vehicle) return nativeExists(0x73B58F071DF56F62ull) && // DELETE_VEHICLE
                        nativeExists(0x8832864DA60C0E9Aull) && // passenger count
                        nativeExists(0x355B131B1FAD3E4Eull);   // seat free
    return nativeExists(0x066C9A3A33F10EBFull) && // DELETE_PED
           nativeExists(0xF7D1A79123E63D77ull) && // SET_ENTITY_AS_MISSION_ENTITY
           nativeExists(0x73934974EDACB3CBull) && // IS_PED_A_PLAYER
           nativeExists(0xD225B15A307E896Eull);   // IS_ENTITY_A_PED
}

// Check nearby occupants. This doesn't guarantee clearance from walls.
inline bool free_space(Ped p, Vector3 at, float radius) {
    const auto here = ENTITY::GET_ENTITY_COORDS(p, FALSE);
    return finite(here) && finite(at) && distance2(here, at) > radius * radius &&
           !(MISC::IS_POSITION_OCCUPIED(at, radius, FALSE, TRUE, TRUE, FALSE, FALSE, p, FALSE) & 0xff);
}

enum class Removal { gone, blocked, pending };

struct Owned {
    Entity ref{};
    uint64_t key = 0;

    bool exists() const {
        return ref.valid() && (ENTITY::DOES_ENTITY_EXIST(ref) & 0xff);
    }
    bool matches(bool vehicle) const {
        if (!exists() || ref == PLAYER::PLAYER_PED_ID()) return false;
        if (vehicle) {
            if (!(ENTITY::IS_ENTITY_A_VEHICLE(ref) & 0xff)) return false;
        } else if (!(ENTITY::IS_ENTITY_A_PED(ref) & 0xff) || (PED::IS_PED_A_PLAYER(ref) & 0xff)) {
            return false;
        }
        return vh::invoke<uint64_t>(0x6DEF2C9A2589560Cull, ref) == key;
    }
    Removal remove(bool vehicle) {
        if (!matches(vehicle)) { *this = {}; return Removal::gone; }
        // Never take ownership from an unrelated mission/script.
        if ((ENTITY::IS_ENTITY_A_MISSION_ENTITY(ref) & 0xff) &&
            !(ENTITY::DOES_ENTITY_BELONG_TO_THIS_SCRIPT(ref) & 0xff)) return Removal::blocked;
        if (vehicle) {
            const float speed = ENTITY::GET_ENTITY_SPEED(ref);
            if (!std::isfinite(speed) || std::fabs(speed) > .2f ||
                VEHICLE::GET_PED_IN_VEHICLE_SEAT(ref, -1).valid() ||
                !(VEHICLE::IS_VEHICLE_SEAT_FREE(ref, -1) & 0xff) ||
                VEHICLE::GET_VEHICLE_NUMBER_OF_PASSENGERS(ref) != 0) return Removal::blocked;
        }
        // Native deletion takes an in/out reference. Keep our unmodified
        // copy for verification and allow an explicit retry on refusal.
        alignas(16) Entity temp = ref;
        if (vehicle) VEHICLE::DELETE_VEHICLE(reinterpret_cast<Any>(&temp));
        else PED::DELETE_PED(reinterpret_cast<Any>(&temp));
        if (exists()) return Removal::pending;
        *this = {};
        return Removal::gone;
    }
};

struct Showroom {
    Owned slots[3]{};
    Vector3 spots[3]{};
    float heading = 0;
    uint64_t next_check = 0;

    uint32_t bays() const {
        uint32_t mask = 0;
        for (unsigned i = 0; i < 3; ++i)
            if (slots[i].ref.valid()) mask |= 1u << i;
        return mask;
    }

    void refresh() {
        for (unsigned i = 0; i < 3; ++i) {
            auto& slot = slots[i];
            if (!slot.ref.valid()) continue;
            // A car driven away belongs to the player, even if parked later.
            if (!slot.matches(true) ||
                !(distance2(ENTITY::GET_ENTITY_COORDS(slot.ref, FALSE), spots[i]) <= 16.f)) slot = {};
        }
        next_check = GetTickCount64() + 250;
    }

    int apply(const Request& r, Ped p, visor::Controls& controls) {
        if (r.op == 42) {
            if (r.value || r.flags || r.reserved) return 5;
            refresh();
            bool pending = false;
            for (auto& slot : slots) {
                if (slot.ref.valid() && slot.remove(true) == Removal::pending) pending = true;
            }
            // A deletion can complete a few frames later. Recheck the entire
            // lineup once without issuing a second delete or waiting per car.
            if (pending) {
                scriptWait(100);
                refresh();
            }
            return bays() ? 25 : 1;
        }
        if (r.op != 41 || !r.value || r.flags >= 3 ||
            !visor::Controls::valid_style(r.reserved, r.value)) return 5;
        if (!on_foot(p)) return 4;
        if (!supported(true)) return 26;
        refresh();
        auto& slot = slots[r.flags];
        if (slot.ref.valid()) return 23;
        // Capture all three positions in a single coordinate frame. Moving
        // and turning between confirmations cannot reorder the display.
        if (!bays()) {
            heading = ENTITY::GET_ENTITY_HEADING(p) + pi;
            if (!std::isfinite(heading)) return 24;
            // A parked coupe's bounds can reach the next 2.6 m clearance
            // probe at 5 m spacing. Keep the full probe for traffic and peds.
            constexpr float spacing = 6.25f;
            for (unsigned i = 0; i < 3; ++i) {
                spots[i] = ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(
                    p, {spacing * (static_cast<float>(i) - 1.f), 8.f, 0.f, 0.f});
                if (!finite(spots[i])) return 24;
            }
        }
        const auto at = spots[r.flags];
        if (!(distance2(ENTITY::GET_ENTITY_COORDS(p, FALSE), spots[1]) <= 400.f) ||
            !free_space(p, at, 2.6f)) return 24;
        Vehicle car{};
        if (!spawnVehicle(r.value, at, heading, &car) || !car.valid()) return 2;
        Owned fresh{car, r.value};
        if (!fresh.matches(true)) return 2;
        for (const auto& other : slots) if (other.ref == car) return 23;
        slot = fresh;
        if (!on_foot(p)) return 7;
        prepare_new_vehicle(p, car, r.value);
        return r.reserved ? static_cast<int>(controls.restore(p, car, r.reserved, r.id, r.value)) : 1;
    }
};

// One wave at a time. The six groups use four contiguous keys apiece in
// wildlife.hpp, matching F10. Only the first two can use shop-floor spacing.
constexpr unsigned group_base[] = {16, 20, 24, 28, 4, 8};
static_assert(sizeof animal_keys / sizeof *animal_keys >= 32);

// Operation 50, values 6..11. Each value has exactly one accepted set of
// flags. Keep the same six owned handles, model streaming and visibility
// checks as custom waves. No AI task or change to ambient characters.
enum class Formation { Fan, Circle, Runway, Opposite };
struct WavePreset {
    uint32_t flags;
    Formation shape;
    unsigned gap_ms, pair_gap_ms;
    unsigned models[6];
};
constexpr WavePreset quick_waves[] = {
    // Apex Hour. Tiger / Florida panther, bobcat / coyote, black panther / polar bear.
    {22, Formation::Fan,      220, 1500, {4, 7, 6, 9, 5, 10}},
    // Aisle Six. Only the eight compact-compatible models are eligible here.
    {10, Formation::Circle,   230,  230, {22, 17, 21, 19, 16, 23}},
    {14, Formation::Runway,   180,  850, {27, 27, 27, 27, 27, 27}},
    {22, Formation::Opposite, 180, 1050, {30, 30, 31, 31, 11, 11}},
    // Midnight Prowl. Two tigers, then two black and two Florida panthers.
    {22, Formation::Opposite, 140,  510, {4, 4, 5, 5, 7, 7}},
    // Swamp Break. Reptiles encircle the starting point clockwise.
    {22, Formation::Circle,   190,  190, {0, 1, 3, 0, 1, 3}},
};
constexpr unsigned custom_count = sizeof group_base / sizeof *group_base;
constexpr unsigned preset_count = sizeof quick_waves / sizeof *quick_waves;
// Operation 50, value 12. Reuse the three predator rosters and formations.
// Each round has a fixed slot on the same 60-second clock.
constexpr unsigned aftershock = 12;
constexpr unsigned rounds[] = {6, 11, 10};
static_assert(custom_count + preset_count == aftershock);

inline int compact_single(Request r, Ped p) {
    if (r.flags > 2 || r.reserved) return 5;
    r.value = wildlife_key(r.value);
    bool small = false;
    for (unsigned i = 16; i < 24; ++i) if (r.value == animal_keys[i]) small = true;
    if (!small) return 28;
    if (!on_foot(p)) return 4;
    if (!supported(false)) return 26;
    StreamReport stream{r.value, true};
    return load_animal(p, stream, [&] {
        const Vector3 offset{r.flags == 1 ? -2.5f : r.flags == 2 ? 2.5f : 0.f,
                             r.flags ? 0.f : 2.5f, 0.f, 0.f};
        const auto at = ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(p, offset);
        const float heading = ENTITY::GET_ENTITY_HEADING(p) + pi;
        if (!std::isfinite(heading) || !free_space(p, at, .7f)) return 24;
        Ped animal{};
        if (!spawnPed(r.value, at, heading, &animal) || !animal.valid() || animal == p) return 2;
        if (local_player() != p) return 7;
        if (!Owned{animal, r.value}.matches(false)) return 2;
        PedVisibility check{};
        return show_spawned_ped(animal, p, check);
    });
}

struct Storm {
    Owned animals[6]{};
    Ped owner{};
    Vector3 origin{}, points[6]{};
    float facing[6]{};
    unsigned first = 0, count = 0, attempted = 0;
    unsigned round = 0; // zero for a single wave, otherwise 1..3
    const WavePreset* preset = nullptr;
    bool outdoor = false;
    uint64_t expiry = 0, next = 0, started = 0;
    StreamReport model{};
    unsigned tries = 0;
    PedVisibility check{};
    bool checking = false;

    uint32_t live() const {
        uint32_t tracked = 0;
        for (const auto& animal : animals) tracked += animal.ref.valid();
        return tracked;
    }
    bool between_rounds() const { return round == 1 || round == 2; }
    uint32_t remaining() const {
        // Keep the menu busy even if a whole round was blocked. Never
        // report more than six live and queued animals combined.
        if (attempted == count && between_rounds() && !live()) return count;
        return count - attempted;
    }

    unsigned delay() const {
        if (!preset) return 600;
        return attempted % 2 ? preset->gap_ms : preset->pair_gap_ms;
    }

    int stop() {
        if (model.key) model.release();
        model = {};
        count = attempted = round = 0;
        preset = nullptr;
        owner = {};
        checking = false;
        for (auto& animal : animals) if (animal.ref.valid()) animal.remove(false);
        return live() ? 25 : 1;
    }

    int apply(const Request& r, Ped p) {
        if (r.reserved) return 5;
        if (r.op == 51) return (r.value || r.flags) ? 5 : stop();
        const unsigned size = r.flags & 3, duration = r.flags >> 3;
        const bool outside = (r.flags & 4) != 0;
        if (r.op != 50 || r.value > aftershock || size >= 3 || duration >= 3) return 5;
        const auto mix = r.value == aftershock ? rounds[0] : r.value;
        const auto* quick = mix < custom_count ? nullptr : &quick_waves[mix - custom_count];
        if (quick && quick->flags != r.flags) return 5;
        if (!quick && !outside && r.value > 1) return 28;
        if (owner.valid() || live()) return 27;
        if (!on_foot(p)) return 4;
        if (!supported(false)) return 26;
        origin = ENTITY::GET_ENTITY_COORDS(p, FALSE);
        const float heading = ENTITY::GET_ENTITY_HEADING(p);
        if (!finite(origin) || !std::isfinite(heading)) return 24;
        const unsigned n = (size + 1) * 2;
        const auto shape = quick ? quick->shape : Formation::Circle;
        const float radius = !outside ? 2.5f : quick ? 8.f : 6.f;
        for (unsigned i = 0; i < n; ++i) {
            // A pair starts in front, clear of the character in a chase camera.
            // Larger waves keep the full circle around the starting position.
            const float pair = static_cast<float>(i / 2);
            const float side = i % 2 ? 1.f : -1.f;
            if (shape == Formation::Runway) {
                points[i] = ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(
                    p, {side * 2.f, 3.f * (pair + 1.f), 0.f, 0.f});
                facing[i] = heading;
            } else {
                float angle = n == 2 ? side * pi / 7.f
                                     : 2.f * pi * static_cast<float>(i) / static_cast<float>(n);
                if (shape == Formation::Fan) angle = side * pi * (1.f + 2.f * pair) / 12.f;
                if (shape == Formation::Opposite) angle = pi * (pair / 3.f + static_cast<float>(i % 2));
                points[i] = ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(
                    p, {radius * std::sin(angle), radius * std::cos(angle), 0.f, 0.f});
                facing[i] = heading + pi - angle;
            }
            if (!finite(points[i])) return 24;
        }
        preset = quick;
        first = quick ? 0 : group_base[mix];
        round = r.value == aftershock ? 1 : 0;
        count = n;
        outdoor = outside;
        owner = p;
        next = GetTickCount64();
        expiry = next + (15000u << duration);
        return 1;
    }

    bool valid(Ped p, uint64_t now) const {
        return now < expiry && p == owner && on_foot(p) &&
               distance2(origin, ENTITY::GET_ENTITY_COORDS(p, FALSE)) <= (outdoor ? 225.f : 36.f);
    }

    int place(unsigned i, uint64_t key) {
        Vector3 at = points[i];
        if (outdoor) adjust_terrain(at);
        if (!free_space(owner, at, outdoor ? 1.35f : .7f)) return 24;
        Ped animal{};
        if (!spawnPed(key, at, facing[i], &animal) || !animal.valid() || animal == owner) return 2;
        Owned fresh{animal, key};
        if (!fresh.matches(false)) return 2;
        for (const auto& prior : animals) if (prior.ref == animal) return 2;
        animals[i] = fresh;
        if (!valid(local_player(), GetTickCount64())) return 7;
        // Keep wave references separate from the ring of ordinary singles.
        // Never transfer a mission actor away from a different script.
        if (!(ENTITY::IS_ENTITY_A_MISSION_ENTITY(animal) & 0xff))
            ENTITY::SET_ENTITY_AS_MISSION_ENTITY(animal, TRUE, FALSE);
        ENTITY::SET_ENTITY_VISIBLE(animal, TRUE);
        checking = true;
        started = GetTickCount64();
        check = {};
        return 1;
    }

    // Neither model polling nor visibility waits block normal menu requests.
    // Only the SDK spawn itself may yield. No missed ticks are replayed.
    void tick(Ped p, uint64_t now, bool idle, bool (*before_spawn)() = nullptr) {
        if (!owner.valid()) return;
        if (!valid(p, now)) { stop(); return; }
        // Menu traffic may defer a spawn, but must never defer cleanup.
        if (!idle) return;
        if (between_rounds()) {
            const auto left = expiry - now;
            const unsigned due = left <= 20000 ? 3 : left <= 40000 ? 2 : 1;
            if (due > round) {
                // Skip missed rounds. Drop any in-flight stream and require
                // verified cleanup before reusing the six owned slots.
                const auto end = expiry;
                const auto anchor = origin;
                if (stop() != 1 || apply({0, 50, rounds[due - 1], 22, 0}, p) != 1) {
                    logLine("Vice Visor / Aftershock ended before next round");
                    return;
                }
                // Face the player's new heading, but never extend the
                // session by resetting the walk-away boundary or timer.
                origin = anchor;
                expiry = end;
                round = due;
                return;
            }
        }
        if (now < next) return;
        if (checking) {
            auto& current = animals[attempted - 1];
            const int result = current.matches(false)
                ? poll_visibility(current.ref, owner, check, started) : 2;
            if (!result) { next = now + 50; return; }
            checking = false;
            if (result != 1) {
                current.remove(false);
                logLine("Vice Visor / storm / visibility unconfirmed, slot skipped");
            }
            next = now + delay();
            return;
        }
        if (attempted == count) {
            if (!live() && !between_rounds()) owner = {};
            return;
        }
        if (!model.key) {
            const auto index = preset ? preset->models[attempted] : first + attempted % 4;
            model = {animal_keys[index], true};
            started = now;
            tries = 0;
        }
        int result = model.step(started, tries++);
        if (!result) { next = now + 50; return; }
        const auto key = model.key;
        if (result == 1) {
            // Do not yield in place() until the bike is back on screen.
            if (before_spawn && !before_spawn()) { next = now + 50; return; }
            result = place(attempted, key);
        }
        model.release();
        model = {};
        ++attempted;
        char line[128]{};
        std::snprintf(line, sizeof(line), "Vice Visor / storm %u of %u / model %016llX / creation %d",
            attempted, count, static_cast<unsigned long long>(key), result);
        logLine(line);
        // Even a failed SDK spawn can resume after the wave has expired.
        const auto resumed = GetTickCount64();
        if (result == 7 || !valid(p, resumed)) { stop(); return; }
        next = resumed + (checking ? 50 : delay());
    }
};

struct Scenes {
    Showroom room;
    Storm storm;
    int apply(const Request& r, Ped p, visor::Controls& controls) {
        if (r.op == 41 || r.op == 42) return room.apply(r, p, controls);
        if (r.op == 52) return compact_single(r, p);
        return storm.apply(r, p);
    }
    void tick(Ped p, bool idle, bool (*before_spawn)() = nullptr) {
        const auto now = GetTickCount64();
        if (now >= room.next_check) {
            room.refresh();
            for (auto& animal : storm.animals)
                if (animal.ref.valid() && !animal.matches(false)) animal = {};
        }
        storm.tick(p, now, idle, before_spawn);
    }
};

} // namespace scene
