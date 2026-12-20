// Offline C++17 test of the same create() used in the plugin.
// Example: c++ -std=c++17 spawn_test.cpp -o spawn_test && ./spawn_test
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <limits>
#include <initializer_list>
#include <type_traits>

#define CHECK(expr) do { if (!(expr)) { \
    std::fprintf(stderr, "spawn_test.cpp line %d: %s\n", __LINE__, #expr); \
    std::exit(EXIT_FAILURE); \
} } while (false)

namespace {
using BOOL = int;
using Any = uintptr_t;
constexpr BOOL FALSE = 0, TRUE = 1;
// Simulate native BOOL results with unrelated high bits.
constexpr BOOL mock_flag(bool value) { return value ? 0x101 : 0x100; }
struct Entity {
    uint64_t id = 0, generation = 0;
    bool valid() const { return id != 0 || generation != 0; }
    bool operator==(Entity e) const { return id == e.id && generation == e.generation; }
    bool operator!=(Entity e) const { return !(*this == e); }
};
using Ped = Entity;
using Vehicle = Entity;
using Object = Entity;
struct Vector3 { float x, y, z, w; };

// Synthetic keys intentionally share the same low 32 bits.
constexpr uint64_t car = 0x100000001ULL, walker = 0x200000001ULL, prop = 0x300000001ULL;
constexpr uint64_t animal = 0x400000001ULL;
constexpr Ped joe{1, 1}, replacement{1, 2};
constexpr Entity created{2, 1};
struct Scene {
    Ped player = joe, after_spawn = joe, after_wait = joe, driver{};
    Entity output = created, vanished{};
    Vehicle current{};
    bool on_foot = true, still_on_foot = true, accept = true, exists = true;
    bool empty_output = false, allow_seat = true;
    unsigned calls = 0, seats = 0, waits = 0, kind = 0;
    uint64_t clock = 0;
    unsigned extra_delay = 0;
    bool visible = false;
    unsigned show_on_call = 1, ready_frame = 1, disappear_frame = 0;
    unsigned show_calls = 0, visibility_checks = 0, readiness_checks = 0;
    Vector3 origin{47, -20, 4, 0}, position{};
    float heading = 270, rotation = 0;
    bool ground_found = false;
    float ground = 0.f;
    unsigned probes = 0;
    bool occupancy_available = true;
    unsigned lookups = 0, checks = 0, blocked = 0;
    Vector3 checked[10]{};
    bool bike = false, block_corrected = false;
    unsigned kept = 0;
    uint64_t unavailable = 0, returned_model = car;
    bool vehicle = true, mission = false, script_owned = false, seat_free = true;
    int passengers = 0;
    bool stolen = true, alarm = true, refuse_change = false;
    unsigned owned_calls = 0, stolen_calls = 0, alarm_calls = 0, warnings = 0;
    uint32_t part = 0;
    unsigned part_reads = 0, part_writes = 0;
    bool slot_only = false, still_fitted = false;
} scene;
// Outlives a scene, like the plugin's own list of held peds.
unsigned released = 0;
Entity last_released{};

Ped local_player() { return scene.player; }
bool nativeExists(uint64_t id) {
    if (id == 0xBC7CEFEA7DA35C12ull) {
        CHECK(++scene.lookups == 1);
        return scene.occupancy_available;
    }
    CHECK(scene.kind == 1 && scene.accept && scene.exists && !scene.empty_output);
    return id != scene.unavailable;
}
void logLine(const char*) { ++scene.warnings; }
void check_new_car(Entity e) {
    CHECK(e == created && e == scene.output && e != scene.player && scene.kind == 1);
    CHECK(scene.exists && scene.accept && scene.vehicle && scene.returned_model == car);
    CHECK(scene.player == joe && scene.on_foot && !scene.seats && !scene.waits);
    CHECK(!scene.driver.valid() && scene.seat_free && !scene.passengers);
    CHECK(!scene.mission || scene.script_owned);
}
namespace vh {
template<class T> T invoke(uint64_t id, Entity e) {
    static_assert(sizeof(T) == sizeof(uint64_t));
    CHECK(id == 0x6DEF2C9A2589560Cull && id != scene.unavailable && e == scene.output);
    return scene.returned_model;
}
template<class T> T invoke(uint64_t id, Entity e, uint64_t item) {
    CHECK(e == scene.output && e.valid() && scene.player == joe && scene.exists &&
          scene.returned_model == car && scene.vehicle && !scene.passengers &&
          (!scene.driver.valid() || scene.driver == joe) && id != scene.unavailable);
    constexpr uint32_t slot = 0x8C570222u;
    if constexpr (std::is_void_v<T>) {
        CHECK(id == 0xBAF45734DD937C4Eull && scene.part && (item == scene.part || item == slot));
        ++scene.part_writes;
        if (!scene.still_fitted && (!scene.slot_only || item == slot)) scene.part = 0;
    } else {
        CHECK(id == 0x5F92584040AFFA8Bull && item == slot);
        ++scene.part_reads;
        return scene.part;
    }
}
}
void check_spawned_ped(Entity e) {
    CHECK(scene.kind == 2 && scene.accept && scene.exists && !scene.empty_output);
    CHECK(e.valid() && e == scene.output && e != joe && e != scene.player);
}
namespace ENTITY {
Vector3 GET_ENTITY_COORDS(Ped p, BOOL alive) {
    CHECK(p == scene.player && !alive);
    return scene.origin;
}
Vector3 GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(Ped p, Vector3 local) {
    CHECK(p == joe && local.z == 0 && local.w == 0);
    // Simulate the SDK converting local offsets into a rotated world frame.
    return {scene.origin.x + local.y, scene.origin.y - local.x, scene.origin.z, 0};
}
float GET_ENTITY_HEADING(Ped p) { CHECK(p == joe); return scene.heading; }
BOOL DOES_ENTITY_EXIST(Entity e) {
    return mock_flag((e != scene.vanished && (e == scene.output ? scene.exists : e.valid())));
}
BOOL IS_ENTITY_A_VEHICLE(Entity e) { CHECK(e == scene.output); return mock_flag(scene.vehicle); }
BOOL IS_ENTITY_A_MISSION_ENTITY(Entity e) { CHECK(e == scene.output); return mock_flag(scene.mission); }
BOOL DOES_ENTITY_BELONG_TO_THIS_SCRIPT(Entity e) { CHECK(e == scene.output); return mock_flag(scene.script_owned); }
void SET_ENTITY_AS_MISSION_ENTITY(Entity e, BOOL owned, BOOL grab) {
    check_spawned_ped(e);
    CHECK(owned == TRUE && grab == TRUE && !scene.show_calls);
    ++scene.kept;
}
void SET_ENTITY_AS_NO_LONGER_NEEDED(Any ref) {
    last_released = *reinterpret_cast<Entity*>(ref);
    CHECK(last_released.valid() && last_released != scene.player);
    ++released;
}
void SET_ENTITY_VISIBLE(Entity e, BOOL enabled) {
    check_spawned_ped(e);
    CHECK(enabled == TRUE);
    if (++scene.show_calls == scene.show_on_call) scene.visible = true;
}
BOOL IS_ENTITY_VISIBLE(Entity e) {
    check_spawned_ped(e);
    CHECK(scene.waits > 0);
    ++scene.visibility_checks;
    return scene.visible ? 1 : 0x100; // High bytes need not be cleared.
}
}
namespace PED {
BOOL IS_PED_ON_FOOT(Ped p) { CHECK(p == scene.player); return mock_flag(scene.on_foot); }
BOOL IS_PED_READY_TO_RENDER(Ped p) {
    check_spawned_ped(p);
    CHECK(scene.waits > 0);
    ++scene.readiness_checks;
    return scene.waits >= scene.ready_frame ? 1 : 0x100;
}
void SET_PED_INTO_VEHICLE(Ped p, Vehicle v, int seat) {
    CHECK(p == scene.player && p == joe && scene.on_foot && !scene.driver.valid());
    CHECK(v == created && scene.kind == 1 && seat == -1);
    ++scene.seats;
    if (scene.allow_seat) scene.current = v;
}
Vehicle GET_VEHICLE_PED_IS_USING(Ped p, BOOL last) {
    CHECK(p == scene.player && !last && scene.waits == 1);
    return scene.current;
}
}
namespace MISC {
BOOL IS_POSITION_OCCUPIED(Vector3 at, float radius, BOOL a, BOOL cars, BOOL peds,
                          BOOL b, BOOL c, Entity player, BOOL d) {
    CHECK(scene.occupancy_available && scene.lookups == 1 && scene.checks < (scene.bike ? 10u : 5u));
    CHECK(player == scene.player && cars && peds && !a && !b && !c && !d);
    CHECK(radius == 2.6f && (at.z == scene.origin.z || (scene.bike && at.z == scene.origin.z - .75f)));
    scene.checked[scene.checks++] = at;
    return mock_flag(scene.checks <= scene.blocked || (scene.block_corrected && at.z != scene.origin.z));
}
BOOL GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD(Vector3 at, Any height, Any normal) {
    CHECK(at.z == scene.origin.z + 4.f && height && normal);
    CHECK(++scene.probes == 1);
    *reinterpret_cast<float*>(height) = scene.ground;
    return scene.ground_found;
}
}
namespace VEHICLE {
BOOL IS_VEHICLE_SEAT_FREE(Vehicle v, int seat) {
    CHECK(v == scene.output && seat == -1);
    return mock_flag(scene.seat_free);
}
int GET_VEHICLE_NUMBER_OF_PASSENGERS(Vehicle v) { CHECK(v == scene.output); return scene.passengers; }
void SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER(Vehicle v, BOOL value) {
    check_new_car(v);
    CHECK(value == TRUE && ++scene.owned_calls == 1 && !scene.stolen_calls && !scene.alarm_calls);
}
void SET_VEHICLE_IS_STOLEN(Vehicle v, BOOL value) {
    check_new_car(v);
    CHECK(value == FALSE && ++scene.stolen_calls == 1 && !scene.alarm_calls);
    if (!scene.refuse_change) scene.stolen = false;
}
void SET_VEHICLE_ALARM(Vehicle v, BOOL value) {
    check_new_car(v);
    CHECK(value == FALSE && ++scene.alarm_calls == 1);
    if (!scene.refuse_change) scene.alarm = false;
}
BOOL IS_VEHICLE_STOLEN(Vehicle v) { check_new_car(v); return mock_flag(scene.stolen); }
BOOL IS_VEHICLE_ALARM_ACTIVATED(Vehicle v) { check_new_car(v); return mock_flag(scene.alarm); }
Ped GET_PED_IN_VEHICLE_SEAT(Vehicle v, int seat) {
    CHECK(v == created && scene.kind == 1 && seat == -1);
    return scene.driver;
}
}
uint64_t GetTickCount64() { return scene.clock; }
void scriptWait(unsigned ms) {
    CHECK(ms == (scene.kind == 2 && scene.waits ? 50u : 0u));
    scene.clock += ms + scene.extra_delay;
    if (scene.kind == 2) {
        CHECK(!scene.seats && scene.show_calls > 0 && scene.waits < 41);
    } else {
        CHECK(scene.kind == 1 && scene.seats == 1);
    }
    ++scene.waits;
    if (scene.waits == scene.disappear_frame) scene.exists = false;
    scene.player = scene.after_wait;
}

// Only the fake SDK knows which synthetic model belongs to each category.
BOOL spawn(unsigned kind, uint64_t model, Vector3 at, float angle, Entity* out) {
    CHECK(++scene.calls == 1);
    scene.kind = kind;
    scene.position = at;
    scene.rotation = angle;
    scene.player = scene.after_spawn;
    scene.on_foot = scene.still_on_foot;
    if (!scene.empty_output) *out = scene.output;
    const uint64_t keys[] = {0, car, walker, prop};
    return scene.accept && (keys[kind] == model || (kind == 2 && model == animal));
}
BOOL spawnVehicle(uint64_t m, Vector3 at, float angle, Vehicle* out) {
    return spawn(1, m, at, angle, out);
}
BOOL spawnPed(uint64_t m, Vector3 at, float angle, Ped* out) {
    return spawn(2, m, at, angle, out);
}
BOOL spawnObject(uint64_t m, Vector3 at, Object* out) {
    return spawn(3, m, at, 0, out);
}

#include "../spawn.hpp"

constexpr float half_turn = 3.14159265f;
int run(uint32_t op, uint64_t model, uint32_t flags = 0) {
    kept_peds = {};
    vehicle_spots = {};
    new_car_checks = {};
    return create(Request{1, op, model, flags, 0}, joe);
}

void placement() {
    constexpr float distances[] = {5, 8, 12};
    for (unsigned space = 0; space < 3; ++space) {
        for (unsigned side = 0; side < 3; ++side) {
            scene = {};
            CHECK(run(1, car, (space << 2) | side) == 1);
            const float d = distances[space];
            CHECK(scene.position.x == 47 + (side == 0 ? d : 0));
            CHECK(scene.position.y == -20 + (side == 1 ? d : side == 2 ? -d : 0));
            CHECK(scene.position.z == 4 && scene.rotation == 270);
            CHECK(scene.kind == 1 && !scene.seats && !scene.waits && !scene.show_calls);
            CHECK(scene.checks == 1);
        }
    }
}

void occupied_placement() {
    // World axes in this mock are rotated. A forward request keeps its
    // forward distance while trying the first open space off to the side.
    scene = {};
    scene.blocked = 1;
    CHECK(run(1, car, 16) == 1 && scene.checks == 2 && scene.seats == 1);
    CHECK(scene.checked[0].x == 52 && scene.checked[0].y == -20);
    CHECK(scene.position.x == 52 && scene.position.y == -26.25f && scene.rotation == 270);
    // Left and right requests stay on the chosen side. Try fore and aft.
    for (unsigned side : {1u, 2u}) {
        scene = {};
        scene.blocked = 2;
        CHECK(run(1, car, side | 4) == 1 && scene.checks == 3);
        const float y = side == 1 ? -12.f : -28.f;
        CHECK(scene.checked[1].x == 54.5f && scene.checked[1].y == y);
        CHECK(scene.position.x == 39.5f && scene.position.y == y);
    }
    scene = {};
    scene.blocked = 4;
    CHECK(run(1, car) == 1 && scene.checks == 5);
    CHECK(scene.checked[3].y == -32.5f && scene.position.y == -7.5f);
    scene = {};
    scene.blocked = 5;
    CHECK(run(1, car, 16) == 30 && scene.checks == 5 && !scene.calls && !scene.seats && !scene.waits);
    scene = {};
    scene.occupancy_available = false;
    CHECK(run(1, car, 16) == 26 && !scene.checks && !scene.calls && !scene.seats);
    for (unsigned kind : {2u, 3u}) {
        scene = {};
        scene.occupancy_available = false;
        CHECK(run(kind, kind == 2 ? walker : prop) == 1 && !scene.lookups && !scene.checks);
    }
}

void bike_placement() {
    const auto place = [](unsigned skip, Vector3 aim = {}) {
        scene.bike = true;
        vehicle_spots = {};
        unsigned probes = 0;
        return create_checked(Request{1, 1, car, 0, 0}, joe, nullptr, nullptr, [&](Vector3& at) {
            if (++probes <= skip) return false;
            at.z -= .75f;
            return true;
        }, true, aim);
    };
    // The simulated player looks along +X, the camera along -Y.
    // A blocked primary must still rotate both clearance checks, leave
    // the original heading alone, and reserve the corrected world spot.
    scene = {};
    scene.blocked = 1;
    CHECK(place(0, {0.f, -1.f, 0.f, 0.f}) == 1);
    CHECK(scene.checked[0].x == scene.origin.x && scene.checked[0].y == scene.origin.y - 5.f);
    CHECK(scene.position.x == scene.origin.x - 3.25f && scene.position.y == scene.origin.y - 4.25f);
    CHECK(scene.checks == 3 && scene.rotation == scene.heading);
    CHECK(VehicleSpots::distance2(scene.checked[2], scene.position) == 0.f);
    CHECK(vehicle_spots.reserved(scene.position, scene.clock));
    scene = {};
    CHECK(place(0, {0.f, 2.f, 0.f, 0.f}) == 7 && !scene.calls && !scene.checks);
    // Try both sides on a busy street or a curb. Every approved fallback
    // can be mounted from the origin and was checked at its final height.
    for (unsigned i = 0; i < 5; ++i) {
        scene = {};
        scene.blocked = i / 2;
        CHECK(place(i - scene.blocked) == 1);
        CHECK(scene.calls == 1 && scene.checks == i + 2 && !scene.seats);
        const auto d2 = VehicleSpots::distance2(scene.origin, scene.position);
        CHECK(d2 <= 36.f && d2 > 2.6f * 2.6f);
        CHECK(scene.position.z == scene.origin.z - .75f);
        CHECK(VehicleSpots::distance2(scene.checked[i+1], scene.position) == 0.f);
        CHECK(vehicle_spots.reserved(scene.position, scene.clock));
    }
    scene = {};
    scene.block_corrected = true;
    CHECK(place(0) == 30 && scene.checks == 10 && !scene.calls);
    scene = {};
    CHECK(place(5) == 68 && scene.checks == 5 && !scene.calls);
    scene = {};
    scene.blocked = 5;
    CHECK(place(0) == 30 && scene.checks == 5 && !scene.calls);

    // The same clearance applies to corrected watercraft outside the
    // E-Moto seat radius. Never spawn through a boat at the waterline.
    for (bool occupied : {false, true}) {
        scene = {};
        scene.bike = true; // allow a second height check in the mock
        scene.block_corrected = occupied;
        vehicle_spots = {};
        auto waterline = [](Vector3& at) { at.z -= .75f; return true; };
        const int result = create_checked({1, 1, car, 8, 0}, joe, nullptr, nullptr, waterline);
        CHECK(result == (occupied ? 30 : 1));
        CHECK(scene.checks == (occupied ? 10 : 2) && scene.calls == (occupied ? 0 : 1));
    }
}

void delayed_occupancy() {
    // The native reports an empty street until physics catches up.
    // Preserve reservations across independent requests, even if seating fails.
    vehicle_spots = {};
    const auto request = [](unsigned id, unsigned flags = 0) {
        return create(Request{id, 1, car, flags, 0}, joe);
    };
    scene = {};
    scene.accept = false;
    CHECK(request(1) == 2);
    scene = {};
    scene.driver = replacement;
    CHECK(request(2, 16) == 8 && scene.position.y == -20);
    constexpr float positions[] = {-26.25f, -13.75f, -32.5f, -7.5f};
    for (unsigned i = 0; i < 4; ++i) {
        scene = {};
        scene.clock = 250 * (i + 1);
        CHECK(request(3 + i) == 1 && scene.position.y == positions[i]);
        CHECK(scene.checks == 1 && scene.calls == 1);
    }
    scene = {};
    scene.clock = 1999;
    CHECK(request(7) == 30 && !scene.calls && !scene.checks);
    // Moving the preferred center by three metres still risks overlap.
    scene = {};
    scene.clock = 1999;
    CHECK(request(8, 4) == 30 && !scene.calls && !scene.checks);
    scene = {};
    scene.clock = 2000;
    CHECK(request(9) == 1 && scene.position.y == -20 && scene.checks == 1);
}

void people_and_props() {
    scene = {};
    CHECK(run(2, walker) == 1 && scene.kind == 2 && !scene.seats);
    // Radians. A ped turns half a circle to face the player.
    CHECK(scene.rotation == 270 + half_turn && scene.position.x == 52);
    CHECK(scene.kept == 1 && !released);
    CHECK(scene.visible && scene.show_calls == 1 && scene.waits == 1);
    CHECK(scene.visibility_checks && scene.readiness_checks);
    scene = {};
    scene.heading = 0;
    CHECK(run(2, walker, 5) == 1 && scene.rotation == half_turn && scene.position.y == -12);
    scene = {};
    CHECK(run(3, prop, 10) == 1 && scene.kind == 3 && !scene.seats);
    CHECK(scene.position.x == 47 && scene.position.y == -32 && scene.position.z == 4);
    CHECK(!scene.show_calls && !scene.waits && !scene.kept);
    scene = {};
    CHECK(run(1, car) == 1 && !scene.kept);
}

// Only the newest eight spawned peds stay held. The ninth hands back the first.
void held_peds() {
    kept_peds = {};
    released = 0;
    const Request request{1, 2, animal, 0, 0};
    for (uint64_t n = 0; n < 10; ++n) {
        scene = {};
        scene.output = Entity{10 + n, 1};
        CHECK(create(request, joe) == 1 && scene.kept == 1);
        CHECK(released == (n < 8 ? 0 : n - 7));
        if (n >= 8) CHECK(last_released == (Entity{10 + n - 8, 1}));
    }
    // A handle that is already held is not registered or released twice.
    scene = {};
    scene.output = Entity{19, 1};
    CHECK(create(request, joe) == 1 && !scene.kept && released == 2);
    // A false low byte means it streamed out, even with nonzero high bytes.
    scene = {};
    scene.output = Entity{20, 1};
    scene.vanished = Entity{12, 1};
    CHECK(create(request, joe) == 1 && scene.kept && released == 2);
    // A former ped that became the player is never handed back.
    kept_peds = {};
    released = 0;
    scene = {};
    scene.kind = 2;
    for (uint64_t n = 0; n < 9; ++n) {
        scene.output = n ? Entity{30 + n, 1} : replacement;
        if (n == 8) scene.player = replacement;
        kept_peds.keep(scene.output, scene.player);
    }
    CHECK(scene.kept == 9 && !released);
    kept_peds = {};
}

void wildlife_visibility() {
    // Wildlife and civilians share op 2. The mock rejects any second spawn.
    scene = {};
    scene.ready_frame = 5;
    CHECK(run(2, animal) == 1 && scene.waits == 5 && scene.visible);
    CHECK(scene.show_calls == 1 && scene.readiness_checks > 1);
    scene = {};
    scene.show_on_call = 3;
    CHECK(run(2, animal) == 1 && scene.show_calls == 3 && scene.visible);
    CHECK(scene.visibility_checks >= 3 && scene.readiness_checks);
    scene = {};
    scene.ready_frame = 41;
    CHECK(run(2, animal) == 1 && scene.waits == 41 && scene.clock == 2000);
    scene = {};
    scene.ready_frame = 25;
    scene.extra_delay = 50; // Slow frames should not hold the script for four seconds.
    CHECK(run(2, animal) == 11 && scene.waits == 21 && scene.clock == 2050);
    scene = {};
    scene.show_on_call = 0; // No visibility request takes effect.
    PedVisibility report{};
    Entity out{};
    const Request request{1, 2, animal, 0, 0};
    CHECK(create(request, joe, &out, &report) == 11 && !out.valid());
    CHECK(report.checks == 41 && report.elapsed_ms == 2000 && !report.visible && report.ready);
    CHECK(scene.waits == 41 && !scene.visible);
    CHECK(scene.show_calls > 1 && scene.visibility_checks);
    scene = {};
    scene.ready_frame = 42;
    CHECK(create(request, joe, &out, &report) == 11 && !out.valid());
    CHECK(report.checks == 41 && report.elapsed_ms == 2000 && report.visible && !report.ready);
    CHECK(scene.waits == 41 && scene.visible);
    CHECK(scene.readiness_checks > 1);
    scene = {};
    scene.ready_frame = 4;
    scene.disappear_frame = 2;
    CHECK(run(2, animal) == 2 && scene.waits == 2 && !scene.exists);
}

void nearby_terrain() {
    for (float z : {2.f, 6.f, 12.f, std::numeric_limits<float>::quiet_NaN()}) {
        scene = {};
        scene.ground_found = true;
        scene.ground = z;
        CHECK(run(2, animal) == 1 && scene.probes == 1);
        CHECK(scene.position.z == (z == 2.f || z == 6.f ? z : scene.origin.z));
    }
    scene = {};
    CHECK(run(2, animal) == 1 && scene.position.z == scene.origin.z);
    scene = {};
    CHECK(run(1, car) == 1 && !scene.probes);
    scene = {};
    CHECK(run(3, prop) == 1 && !scene.probes);
}

void protected_ped_handles() {
    scene = {};
    scene.empty_output = true;
    CHECK(run(2, animal) == 2 && !scene.show_calls && !scene.waits);
    scene = {};
    scene.exists = false;
    CHECK(run(2, animal) == 2 && !scene.show_calls && !scene.waits);
    scene = {};
    scene.accept = false;
    CHECK(run(2, animal) == 2 && !scene.show_calls && !scene.waits);
    scene = {};
    scene.output = joe;
    scene.after_spawn = replacement; // Original player, even after a switch.
    CHECK(run(2, animal) == 2 && !scene.show_calls && !scene.waits);
    scene = {};
    scene.output = replacement;
    scene.after_spawn = replacement; // Current player after the yielding spawn.
    CHECK(run(2, animal) == 7 && !scene.show_calls && !scene.waits);
    scene = {};
    scene.after_wait = replacement;
    scene.show_on_call = 0;
    CHECK(run(2, animal) == 7 && scene.show_calls == 1 && scene.waits == 1);
    CHECK(!scene.visibility_checks && !scene.readiness_checks);
}

void invalid_requests() {
    scene = {};
    CHECK(run(1, 0) == 5 && run(4, car) == 5);
    CHECK(run(1, car, 3) == 5 && run(1, car, 12) == 5);
    CHECK(run(1, car, 32) == 5 && run(1, car, UINT32_MAX) == 5);
    CHECK(run(2, walker, 16) == 5 && run(3, prop, 16) == 5);
    scene.on_foot = false;
    CHECK(run(1, car) == 4 && run(2, walker) == 4 && run(3, prop) == 4);
    CHECK(!scene.calls && !scene.seats);
    for (int field = 0; field < 4; ++field) {
        scene = {};
        float* values[] = {&scene.origin.x, &scene.origin.y, &scene.origin.z, &scene.heading};
        *values[field] = std::numeric_limits<float>::quiet_NaN();
        CHECK(run(1, car, 16) == 7);
        *values[field] = std::numeric_limits<float>::infinity();
        CHECK(run(1, car, 16) == 7 && !scene.calls && !scene.seats);
    }
}

void rejected_spawns() {
    scene = {};
    CHECK(run(1, prop, 16) == 2 && !scene.seats);
    scene = {};
    CHECK(run(2, car) == 2);
    scene = {};
    CHECK(run(3, walker) == 2);
    scene = {};
    scene.accept = false;
    CHECK(run(1, car, 16) == 2 && !scene.seats);
    scene = {};
    scene.empty_output = true;
    CHECK(run(1, car, 16) == 2 && !scene.seats);
    scene = {};
    scene.exists = false;
    CHECK(run(1, car, 16) == 2 && !scene.seats);
}

void driver_seat() {
    scene = {};
    CHECK(run(1, car, 16) == 1 && scene.seats == 1 && scene.waits == 1);
    CHECK(scene.current == created);
    scene = {};
    scene.after_spawn = replacement;
    CHECK(run(1, car, 16) == 8 && !scene.seats);
    scene = {};
    scene.still_on_foot = false;
    CHECK(run(1, car, 16) == 8 && !scene.seats);
    scene = {};
    scene.driver = replacement;
    CHECK(run(1, car, 16) == 8 && !scene.seats);
    scene = {};
    scene.allow_seat = false;
    CHECK(run(1, car, 16) == 8 && scene.seats == 1 && scene.waits == 1);
    scene = {};
    scene.after_wait = {};
    CHECK(run(1, car, 16) == 8 && scene.seats == 1 && scene.waits == 1);
}

void new_car_parts() {
    for (uint32_t item : {0x8BC8BE8Du, 0x3A402C7Eu, 0xBCD8A25Fu, 0x6CFDDD3Eu, 0x2147F71Cu}) {
        scene = {}; scene.part = item;
        CHECK(run(1, car) == 1 && scene.part_writes == 1 && !scene.part && !scene.waits);
    }
    for (uint32_t unknown : {0u, 0xffffffffu, 0x8c570222u, 0x91919191u}) {
        scene = {}; scene.part = unknown;
        CHECK(run(1, car) == 1 && scene.part_reads == 1 && !scene.part_writes);
    }
    scene = {}; scene.part = 0x3A402C7E; scene.slot_only = true;
    CHECK(run(1, car) == 1 && !scene.part && scene.part_writes == 2);
    scene = {}; scene.part = 0x3A402C7E; scene.unavailable = NewCarChecks::read_part;
    CHECK(run(1, car) == 1 && !scene.part_reads && !scene.part_writes && scene.warnings == 1);
    scene = {}; CHECK(run(1, car) == 1);
    scene.driver = joe; scene.on_foot = false;
    scene.part = 0xBCD8A25F;
    new_car_checks.tick(joe, 299); CHECK(scene.part_writes == 0);
    new_car_checks.tick(joe, 300); CHECK(scene.part_writes == 1 && !scene.part);
    scene.part = 0x2147F71C;
    new_car_checks.tick(joe, 1500); CHECK(scene.part_writes == 2 && !scene.part);
    scene.part = 0x6CFDDD3E;
    new_car_checks.tick(joe, 5000); CHECK(scene.part_writes == 3 && !scene.part);
    new_car_checks.tick(joe, 5500); CHECK(scene.part_reads == 7 && scene.warnings == 1);
    for (int reason=0; reason<8; ++reason) {
        scene = {}; CHECK(run(1, car) == 1);
        scene.part = 0xBCD8A25F;
        if (reason == 0) scene.player = replacement;
        if (reason == 1) scene.driver = replacement;
        if (reason == 2) scene.mission = true;
        if (reason == 3) scene.exists = false;
        if (reason == 4) scene.returned_model = prop;
        if (reason == 5) scene.passengers = 1;
        if (reason == 6) scene.unavailable = NewCarChecks::remove_part;
        new_car_checks.tick(scene.player, reason == 7 ? 9000 : 300);
        CHECK(!scene.part_writes && scene.part_reads == 1);
    }
    scene = {}; scene.part = 0x3A402C7E; scene.still_fitted = true;
    CHECK(run(1, car) == 1);
    for(unsigned t=0;t<=9000;t+=100) new_car_checks.tick(joe,t);
    CHECK(scene.part_writes == 8 && scene.warnings == 1 && !scene.waits);
}
void new_vehicle_flags() {
    for (unsigned flags : {0u, 16u}) {
        scene = {};
        CHECK(run(1, car, flags) == 1);
        CHECK(scene.owned_calls == 1 && scene.stolen_calls == 1 && scene.alarm_calls == 1);
        CHECK(!scene.stolen && !scene.alarm && !scene.warnings);
    }
    // The SDK returned a vehicle, but the script can no longer confirm
    // that it is safe to change. No writes or status reads are allowed.
    auto untouched = [] {
        CHECK(run(1, car) == 1);
        CHECK(!scene.owned_calls && !scene.stolen_calls && !scene.alarm_calls && !scene.warnings);
    };
    scene = {}; scene.after_spawn = replacement; untouched();
    scene = {}; scene.still_on_foot = false; untouched();
    scene = {}; scene.output = joe; untouched();
    scene = {}; scene.vehicle = false; untouched();
    scene = {}; scene.returned_model = prop; untouched(); // identical low 32 bits
    scene = {}; scene.mission = true; untouched();
    scene = {}; scene.driver = replacement; untouched();
    scene = {}; scene.seat_free = false; untouched();
    scene = {}; scene.passengers = 1; untouched();
    scene = {}; scene.unavailable = 0x8832864DA60C0E9Aull; untouched();
    scene = {}; scene.unavailable = 0x6DEF2C9A2589560Cull; untouched();
    scene = {}; scene.unavailable = 0xAF1B44ADE11A2AB3ull;
    CHECK(run(1, car, 16) == 1 && scene.seats == 1 && scene.warnings == 1);
    CHECK(scene.owned_calls && scene.stolen_calls && !scene.alarm_calls);
    scene = {}; scene.unavailable = 0x200DA36593CD037Eull;
    CHECK(run(1, car) == 1 && scene.owned_calls && !scene.stolen_calls && scene.alarm_calls);
    scene = {}; scene.unavailable = 0x12C6863A44A5C057ull;
    CHECK(run(1, car) == 1 && !scene.owned_calls && scene.stolen_calls && scene.alarm_calls);
    scene = {}; scene.refuse_change = true;
    CHECK(run(1, car) == 1 && scene.warnings == 2 && !scene.waits);
}
} // namespace

int main() {
    placement();
    occupied_placement();
    bike_placement();
    delayed_occupancy();
    people_and_props();
    held_peds();
    wildlife_visibility();
    nearby_terrain();
    protected_ped_handles();
    invalid_requests();
    rejected_spawns();
    driver_seat();
    new_vehicle_flags();
    new_car_parts();
    std::puts("Vice Visor offline spawns: 14 groups passed, including E-Moto placement, vehicle flags, tracker parts, clearance and wildlife visibility.");
}
