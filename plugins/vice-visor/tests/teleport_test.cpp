// Standalone C++17. The only position write in this test is to a local mock.
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <initializer_list>
#include <limits>

#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%d: %s\n", __LINE__, #x); std::abort(); } } while (0)
namespace {
using Any = uint64_t;
constexpr int TRUE = 1, FALSE = 0;
struct Request { uint32_t id, op; uint64_t value; uint32_t flags, reserved; };
struct Ped {
    int id = 0;
    bool valid() const { return id != 0; }
    bool operator!=(Ped p) const { return id != p.id; }
};
struct Vector3 { float x = 0, y = 0, z = 0, w = 0; };
struct World {
    Ped player{1};
    Vector3 position{20, 25, 2.95f}, waypoint{100, 125, 0};
    uint64_t clock = 0, missing = 0;
    unsigned requests = 0, writes = 0;
    bool marker = true, foot = true, camera = true, fade = true, visible = true;
    bool loading = false, other_jump = false, dying = false, entering = false, ragdoll = false;
    bool air = false, wet = false, indoor = false, occupied = false, blocked = false;
    bool flooded = false, slope = false, unloaded = false, no_path = false, no_floor = false;
    bool ignore = false, unstable = false, far = false;
    float speed = 0;
    void (*after_wait)() = nullptr;
} w;
Ped local_player() { return w.player; }
bool nativeExists(uint64_t id) { return id != w.missing; }
uint64_t GetTickCount64() { return w.clock; }
void scriptWait(unsigned ms) {
    w.clock += ms ? ms : 16;
    if (w.after_wait) w.after_wait();
}
namespace life {
enum Site { Inside, Outside };
Site site(Ped, Vector3) { return w.indoor ? Inside : Outside; }
}
namespace DLC { int GET_IS_LOADING_SCREEN_ACTIVE() { return w.loading; } }
namespace CAM {
int IS_GAMEPLAY_CAM_RENDERING() { return w.camera; }
int IS_SCREEN_FADED_IN() { return w.fade; }
}
namespace PLAYER { int IS_PLAYER_TELEPORT_ACTIVE() { return w.other_jump; } }
namespace PED {
int IS_PED_DEAD_OR_DYING(Ped, int) { return w.dying; }
int IS_PED_ON_FOOT(Ped) { return w.foot ? 0x101 : 0x100; }
int IS_PED_GETTING_INTO_A_VEHICLE(Ped) { return w.entering; }
int IS_PED_RAGDOLL(Ped) { return w.ragdoll; }
}
namespace ENTITY {
int IS_ENTITY_IN_AIR(Ped) { return w.air; }
int IS_ENTITY_IN_WATER(Ped) { return w.wet; }
int IS_ENTITY_VISIBLE(Ped) { return w.visible; }
float GET_ENTITY_SPEED(Ped) { return w.speed; }
Vector3 GET_ENTITY_COORDS(Ped, int) { return w.position; }
int HAS_COLLISION_LOADED_AROUND_POSITION(Vector3) { return !w.unloaded; }
void SET_ENTITY_COORDS_NO_OFFSET(Ped p, Vector3 at, int a, int b, int c, float d) {
    CHECK(!(p != w.player) && w.requests >= 2 && !a && !b && !c && d == 0);
    ++w.writes;
    if (!w.ignore) w.position = at;
}
}
namespace HUD { int IS_WAYPOINT_ACTIVE() { return w.marker; } }
namespace MAP { Vector3 _GET_WAYPOINT_COORDS() { return w.waypoint; } }
namespace STREAMING { void REQUEST_COLLISION_AT_COORD(Vector3) { ++w.requests; } }
namespace INTERIOR {
int GET_INTERIOR_AT_COORDS(Vector3) { return w.blocked; }
int GET_INTERIOR_FROM_COLLISION(Vector3) { return 0; }
}
namespace PATHFIND {
int GET_SAFE_COORD_FOR_PED(Vector3 target, int, Any output, int) {
    target.z = 2.f;
    if (w.unstable && w.requests % 2) target.x += 1.f;
    if (w.far) target.x += 20.f;
    *reinterpret_cast<Vector3*>(output) = target;
    return !w.no_path;
}
}
namespace WATER {
int GET_WATER_HEIGHT_NO_WAVES(Vector3 at, Any z) {
    *reinterpret_cast<float*>(z) = 3.f;
    return w.flooded && at.x > 50;
}
}
namespace MISC {
int GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD(Vector3 at, Any z, Any n) {
    *reinterpret_cast<float*>(z) = 2.f;
    reinterpret_cast<float*>(n)[2] = w.slope && at.x > 50 ? .65f : 1.f;
    return !(w.no_floor && at.x > 50);
}
int IS_POSITION_OCCUPIED(Vector3, float, int, int, int, int, int, Ped, int) {
    return w.occupied;
}
}
#include "../teleport.hpp"
}

int main() {
    using namespace travel;
    Session trip;
    auto run = [&](uint64_t command) { return trip.apply({1, 55, command, 0, 0}, w.player); };
    CHECK(run(9) == Invalid && trip.apply({1,55,0,1,0}, w.player) == Invalid);
    CHECK(run(Return) == NoReturn && run(Visit) == NoPin);
    w.missing = 0x53E25C7ADC65CCAEull;
    CHECK(run(Waypoint) == Unsupported);
    w.missing = 0;
    w.marker = false;
    CHECK(run(Waypoint) == NoWaypoint);
    w.marker = true;
    w.waypoint.x = std::numeric_limits<float>::infinity();
    CHECK(run(Waypoint) == NoWaypoint && !w.writes);
    w = {};
    for (auto flag : {&w.foot, &w.camera, &w.fade, &w.visible, &w.loading, &w.other_jump,
                      &w.dying, &w.entering, &w.ragdoll, &w.air, &w.wet, &w.indoor}) {
        *flag = !*flag;
        CHECK(run(Waypoint) == NotReady && !w.writes && !w.requests);
        *flag = !*flag;
    }
    w.speed = 1;
    CHECK(run(Mark) == NotReady && !trip.marked);
    w.speed = 0;
    w.blocked = true;
    CHECK(run(Mark) == NotReady && !trip.marked);
    w.blocked = false;
    for (auto flag : {&w.occupied, &w.blocked, &w.flooded, &w.slope, &w.unloaded,
                      &w.no_path, &w.no_floor, &w.unstable, &w.far}) {
        w = {};
        *flag = true;
        CHECK(run(Waypoint) == NoLanding && !w.writes && w.requests <= 32);
    }
    for (void (*change)() : {+[]{ w.player.id++; }, +[]{ w.waypoint.x++; },
                              +[]{ w.position.y++; }, +[]{ w.loading = true; }}) {
        w = {};
        w.after_wait = change;
        CHECK(run(Waypoint) == Changed && !w.writes);
    }
    w = {};
    w.ignore = true;
    CHECK(run(Waypoint) == Unconfirmed && w.writes == 1 && run(Return) == NoReturn);
    w = {};
    CHECK(run(Mark) == Saved && !w.writes);
    CHECK(run(Visit) == AlreadyHere && !w.writes);
    CHECK(run(Waypoint) == Arrived && w.writes == 1 && w.position.x == 100 && w.position.z == 2.95f);
    CHECK(run(Waypoint) == AlreadyHere);
    CHECK(run(Return) == Arrived && w.position.x == 20);
    CHECK(run(Return) == Arrived && w.position.x == 100);
    w.marker = false;
    CHECK(run(Visit) == Arrived && w.position.x == 20);
    w.player.id++;
    CHECK(run(Return) == NoReturn && run(Visit) == NoPin);
    CHECK(run(Mark) == Saved);
    w.loading = true;
    trip.observe(w.player);
    w.loading = false;
    CHECK(run(Visit) == NoPin);
    std::puts("PASS teleport review, grounding, interruptions, return and session pin");
}
