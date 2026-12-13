// Offline C++17 test of the same create() used in the plugin.
// Example: c++ -std=c++17 spawn_test.cpp -o spawn_test && ./spawn_test
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <limits>
#include <initializer_list>

#define CHECK(expr) do { if (!(expr)) { \
    std::fprintf(stderr, "spawn_test.cpp line %d: %s\n", __LINE__, #expr); \
    std::exit(EXIT_FAILURE); \
} } while (false)

namespace {
using BOOL = int;
using Any = uintptr_t;
constexpr BOOL FALSE = 0, TRUE = 1;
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
    Entity output = created;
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
    unsigned kept = 0;
} scene;
// Outlives a scene, like the plugin's own list of held peds.
unsigned released = 0;
Entity last_released{};

Ped local_player() { return scene.player; }
void check_spawned_ped(Entity e) {
    CHECK(scene.kind == 2 && scene.accept && scene.exists && !scene.empty_output);
    CHECK(e.valid() && e == scene.output && e != joe && e != scene.player);
}
namespace ENTITY {
Vector3 GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(Ped p, Vector3 local) {
    CHECK(p == joe && local.z == 0 && local.w == 0);
    // Simulate the SDK converting local offsets into a rotated world frame.
    return {scene.origin.x + local.y, scene.origin.y - local.x, scene.origin.z, 0};
}
float GET_ENTITY_HEADING(Ped p) { CHECK(p == joe); return scene.heading; }
BOOL DOES_ENTITY_EXIST(Entity e) { return e == scene.output ? scene.exists : e.valid(); }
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
bool IS_PED_ON_FOOT(Ped p) { CHECK(p == scene.player); return scene.on_foot; }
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
BOOL GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD(Vector3 at, Any height, Any normal) {
    CHECK(at.z == scene.origin.z + 4.f && height && normal);
    CHECK(++scene.probes == 1);
    *reinterpret_cast<float*>(height) = scene.ground;
    return scene.ground_found;
}
}
namespace VEHICLE {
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
        }
    }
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
} // namespace

int main() {
    placement();
    people_and_props();
    held_peds();
    wildlife_visibility();
    nearby_terrain();
    protected_ped_handles();
    invalid_requests();
    rejected_spawns();
    driver_seat();
    std::puts("Vice Visor offline spawns: 9 groups passed, including wildlife visibility and all 9 placements.");
}
