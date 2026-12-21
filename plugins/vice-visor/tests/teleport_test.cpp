// Standalone C++17. The only position write in this test is to a local mock.
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cwchar>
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
using Vehicle = Ped;
struct Vector3 { float x = 0, y = 0, z = 0, w = 0; };
struct World {
    Ped player{1};
    uint32_t character = 0x072B3FF4u;
    Vector3 position{20, 25, 2.95f}, waypoint{100, 125, 0};
    Vector3 forward{1, 0, 0};
    Vector3 route_end{175, 80, 2};
    bool route = false, pending = false, rendered = true, readable = true;
    bool xy_only = false;
    bool cutscene = false, switching = false, playing = true;
    int points = 19;
    unsigned route_reads = 0, waypoint_reads = 0;
    bool want_gps = false, observe_gps = false;
    unsigned count_reads = 0;
    unsigned gps_requests = 0, gps_reports = 0, gps_state = 0;
    int gps_meters = 0;
    uint64_t clock = 0, missing = 0;
    unsigned requests = 0, writes = 0, prior_writes = 0;
    bool marker = true, foot = true, camera = true, fade = true, visible = true;
    bool driving = false, seated = true, exiting = false;
    bool script_visible = false, departure_wet = false, departure_no_floor = false;
    bool loading = false, other_jump = false, dying = false, entering = false, ragdoll = false;
    bool air = false, wet = false, indoor = false, occupied = false, blocked = false;
    bool ground_contact = false, scene_active = false, decline_load = false;
    bool owns_scene = false;
    unsigned prior_starts = 0;
    unsigned starts = 0, stops_load = 0, broad_checks = 0, body_checks = 0;
    float obstacle_height = -1.f;
    bool extra_blocked = false, delayed = false, fail_start = false, unwritten = false;
    int shape_status = 2, sweeps = 0, shape_reads = 0, shape_yields = 0, handle = 0;
    int clear_sweeps = 0, invalid_hit = -1, retry_logs = 0;
    float sweep_low = 0, sweep_high = 0;
    Vector3 load_center{};
    bool unknown_site = false;
    bool flooded = false, slope = false, unloaded = false, no_path = false, no_floor = false;
    bool ignore = false, unstable = false, far = false;
    Vector3 search_center{}, streamed{}, previous_query{};
    unsigned landmark_id = 0, path_queries = 0, usable_queries = 0;
    int (*path_rule)(Vector3& nav) = nullptr;
    float road_height = 2.f, west_height = 2.f, path_height = 2.f;
    bool road = false, edge = false;
    bool has_node = false, no_lane = false, roof = false, incomplete_node = false;
    unsigned node_queries = 0, scene_checks = 0;
    bool scene_loaded = false, marked_road = false;
    float approx_floor = 0, node_probe_z = 0;
    char road_log[160]{};
    Vector3 node{};
    float speed = 0;
    float heading = 0;
    unsigned turns = 0;
    unsigned logs = 0, script_checks = 0;
    uint64_t visit = 2;
    uint32_t auto_mode = 0, stops = 0;
    uint32_t reported_mode = 0, reports = 0;
    uint32_t hint_id = 0;
    int hint = 0;
    int outcome = 0;
    char last[128]{}, sweep_log[128]{};
    void (*after_wait)() = nullptr;
    void (*after_write)() = nullptr;
} w;
void logLine(const char* text) {
    ++w.logs;
    if (std::strstr(text, " / scene ")) std::snprintf(w.road_log, sizeof(w.road_log), "%s", text);
    if (std::strstr(text, " / retry ")) ++w.retry_logs;
    if (std::strstr(text, " / polls ")) std::snprintf(w.sweep_log, sizeof(w.sweep_log), "%s", text);
    std::snprintf(w.last, sizeof(w.last), "%s", text);
}
Ped local_player() { return w.player; }
Vehicle driven_vehicle(Ped p) {
    CHECK(!(p != w.player) && !w.foot && !w.entering);
    return w.driving ? Vehicle{8} : Vehicle{};
}
bool nativeExists(uint64_t id) { return id != w.missing; }
uint64_t GetTickCount64() { return w.clock; }
unsigned GetEnvironmentVariableW(const wchar_t* key, wchar_t* out, unsigned size) {
    CHECK(std::wcscmp(key, L"VICE_VISOR_GPS_OBSERVE") == 0 && size == 2);
    if (!w.observe_gps) return 0;
    out[0] = L'1';
    out[1] = 0;
    return 1;
}
void scriptWait(unsigned ms) {
    if (w.handle) {
        CHECK(ms == 0);
        ++w.shape_yields;
    }
    w.clock += ms ? ms : 16;
    if (w.after_wait) w.after_wait();
    if (!ms && !w.handle && w.after_write) w.after_write();
}
namespace life {
enum Site { Inside, Outside, Unknown };
Site site(Ped, Vector3) { return w.unknown_site ? Unknown : w.indoor ? Inside : Outside; }
}
namespace DLC { int GET_IS_LOADING_SCREEN_ACTIVE() { return w.loading; } }
namespace CAM {
int IS_GAMEPLAY_CAM_RENDERING() { return w.camera; }
int IS_SCREEN_FADED_IN() { return w.fade; }
}
namespace PLAYER {
int IS_PLAYER_TELEPORT_ACTIVE() { return w.other_jump; }
uint32_t VI_GET_PLAYER_CHARACTER_HASH(int index) { CHECK(index == 0); return w.character; }
}
namespace guests {
bool gameplay_supported() { return nativeExists(0x5729033625EDA6F2ull); }
int ready(Ped p) {
    CHECK(gameplay_supported());
    if (!p.valid() || p != w.player || !w.camera || !w.fade || w.cutscene || w.loading ||
        w.switching || w.other_jump || !w.playing || w.dying || w.ragdoll) return 7;
    return w.foot && !w.entering ? 1 : 4;
}
}
namespace PED {
int IS_PED_DEAD_OR_DYING(Ped, int) { return w.dying; }
int IS_PED_ON_FOOT(Ped) { return w.foot ? 0x101 : 0x100; }
int IS_PED_GETTING_INTO_A_VEHICLE(Ped) { return w.entering; }
int IS_PED_SITTING_IN_VEHICLE(Ped p, Vehicle car) {
    CHECK(!(p != w.player) && w.driving && car.id == 8 && w.missing != 0x86DCF03D57F755E2ull);
    return w.seated ? 0x101 : 0x100;
}
int IS_PED_RAGDOLL(Ped) { return w.ragdoll; }
}
namespace AITRANSPORT {
int IS_PED_EXITING_TRANSPORT(Ped p, Vehicle car) {
    CHECK(!(p != w.player) && w.driving && car.id == 8 && w.missing != 0x9FEA8FB799F9C643ull);
    return w.exiting ? 0x101 : 0x100;
}
}
namespace ENTITY {
int IS_ENTITY_IN_AIR(Ped) { return w.air; }
int IS_ENTITY_IN_WATER(Ped) { return w.wet; }
int IS_ENTITY_VISIBLE(Ped) { return w.visible ? 0x101 : 0x100; }
int IS_ENTITY_VISIBLE_TO_SCRIPT(Ped p) {
    CHECK(!(p != w.player) && w.missing != 0x1880CDE50DEC38DBull);
    ++w.script_checks;
    return w.script_visible ? 0x180 : 0x100;
}
float GET_ENTITY_SPEED(Ped) { return w.speed; }
Vector3 GET_ENTITY_FORWARD_VECTOR(Ped p) {
    CHECK(!(p != w.player) && w.foot && w.missing != 0xA44F6468DBED263Full);
    return w.forward;
}
float GET_ENTITY_HEADING(Ped p) {
    CHECK(!(p != w.player) && w.foot && w.missing != 0x91D0AAF83DCF226Aull);
    return w.heading;
}
void SET_ENTITY_HEADING(Ped p, float heading) {
    CHECK(!(p != w.player) && w.foot && !w.entering && w.writes && std::isfinite(heading));
    CHECK(w.missing != 0xBA3B9AE430D463F9ull);
    w.heading = heading;
    ++w.turns;
}
Vector3 GET_ENTITY_COORDS(Ped, int) { return w.position; }
int HAS_COLLISION_LOADED_AROUND_POSITION(Vector3) { return !w.unloaded; }
void SET_ENTITY_COORDS_NO_OFFSET(Ped p, Vector3 at, int a, int b, int c, float d) {
    CHECK(!(p != w.player) && w.requests >= 2 && !a && !b && !c && d == 0);
    ++w.writes;
    if (!w.ignore) w.position = at;
}
}
namespace HUD { int IS_WAYPOINT_ACTIVE() { ++w.waypoint_reads; return w.marker; } }
namespace MAP { Vector3 _GET_WAYPOINT_COORDS() { ++w.waypoint_reads; return w.waypoint; } }
namespace vh {
template<typename R>
R invoke(uint64_t key, int slot) {
    CHECK(slot == 1 && key != w.missing);
    if (key == 0x985F76BAEAD4B959ull) return w.pending ? 0x180 : 0x100;
    CHECK(w.route || w.observe_gps);
    if (key == 0xA6B3CD9B125884DCull) return w.rendered ? 0x101 : 0x100;
    CHECK(key == 0x5A9D873E78161EBAull && (w.observe_gps || (!w.pending && w.rendered)));
    ++w.count_reads;
    return w.points;
}
template<typename R>
R invoke(uint64_t key, int slot, int* index, Vector3* output) {
    CHECK(slot == 1 && w.route && !w.pending && w.rendered && w.points >= 2);
    CHECK(key == 0xD60E129B40A3CD50ull && key != w.missing);
    CHECK(*index == w.points - 1 && reinterpret_cast<uintptr_t>(output) % 16 == 0);
    ++w.route_reads;
    output->x = w.route_end.x;
    output->y = w.route_end.y;
    if (!w.xy_only) output->z = w.route_end.z;
    return w.readable ? 0x101 : 0x100;
}
}
namespace STREAMING {
void REQUEST_COLLISION_AT_COORD(Vector3 at) { w.streamed = at; ++w.requests; }
int IS_LOAD_SCENE_ACTIVE() {
    CHECK(w.missing != 0x3888A0D530BA20AFull);
    return w.scene_active ? 0x101 : 0x100;
}
int IS_LOAD_SCENE_LOADED() {
    // The mock world spans multiple commands. Only this command's
    // single successful request may be polled, never a reused scene.
    CHECK(w.scene_active && w.owns_scene && w.starts == w.prior_starts + 1);
    CHECK(!w.decline_load && w.missing != 0xA3F8F868F6F608E4ull);
    ++w.scene_checks;
    return w.scene_loaded ? 0x101 : 0x100;
}
int NEW_LOAD_SCENE_START_SPHERE(Vector3 at, float radius, int flags) {
    CHECK(!w.scene_active && w.missing != 0x40D0E830AEC0755Aull && w.missing != 0x63C1863CA574FEE6ull);
    CHECK(radius == 64.f && !flags && w.writes == w.prior_writes);
    w.load_center = at;
    ++w.starts;
    w.owns_scene = w.scene_active = !w.decline_load;
    return w.scene_active ? 0x101 : 0x100;
}
void NEW_LOAD_SCENE_STOP() {
    CHECK(w.scene_active && w.owns_scene && w.missing != 0x63C1863CA574FEE6ull);
    ++w.stops_load;
    w.owns_scene = w.scene_active = false;
}
int IS_PLAYER_SWITCH_IN_PROGRESS() { return w.switching ? 0x101 : 0x100; }
}
namespace INTERIOR {
int GET_INTERIOR_AT_COORDS(Vector3) { return w.blocked; }
int GET_INTERIOR_FROM_COLLISION(Vector3) { return 0; }
}
namespace PATHFIND {
float GET_APPROX_FLOOR_FOR_POINT(float x, float y) {
    CHECK(w.missing != 0xB0D1AE7ACC9AEE5Cull && x == w.waypoint.x && y == w.waypoint.y);
    return w.approx_floor;
}
int GET_CLOSEST_VEHICLE_NODE_WITH_HEADING(Vector3 at, Any output, Any heading, int type, float scale, int flags) {
    CHECK(w.missing != 0x34DBCCABDC3002B3ull && output % 16 == 0 && heading % 16 == 0);
    CHECK(type == 1 && scale == 3.f && !flags && std::isfinite(at.z));
    ++w.node_queries;
    w.node_probe_z = at.z;
    if (!w.has_node) return 0x100;
    auto& result = *reinterpret_cast<Vector3*>(output);
    result.x = w.node.x;
    result.y = w.node.y;
    if (!w.incomplete_node) result.z = w.node.z;
    *reinterpret_cast<float*>(heading) = 0;
    return 0x101;
}
int GET_GPS_BLIP_ROUTE_FOUND() {
    CHECK(w.missing != 0x41605FF979625534ull);
    return w.route ? 0x101 : 0x100;
}
int IS_POINT_ON_ROAD(Vector3 at, Ped) {
    if ((w.has_node || w.marked_road) && !w.no_lane &&
        std::hypot(at.x - w.node.x, at.y - w.node.y) <= 3.5f) return 0x101;
    // Only the east edge overlaps the lane. The center must look clear.
    return w.road || (w.edge && std::abs(at.x - 80.72f) < .01f);
}
int GET_SAFE_COORD_FOR_PED(Vector3 target, int pavement, Any output, int flags) {
    CHECK(pavement == TRUE && !flags && output % 16 == 0);
    if (w.path_rule) {
        CHECK(++w.path_queries == w.requests);
        CHECK(target.x == w.streamed.x && target.y == w.streamed.y && target.z == w.streamed.z);
        CHECK(target.z == w.search_center.z);
        CHECK(std::hypot(target.x - w.search_center.x, target.y - w.search_center.y) <= 7.f);
        auto& nav = *reinterpret_cast<Vector3*>(output);
        nav = target;
        const auto result = w.path_rule(nav);
        w.previous_query = target;
        return result;
    }
    target.z = w.path_height;
    if (w.unstable && w.requests % 2) target.x += 1.f;
    if (w.far) target.x += 20.f;
    *reinterpret_cast<Vector3*>(output) = target;
    return !w.no_path;
}
}
namespace WATER {
int GET_WATER_HEIGHT_NO_WAVES(Vector3 at, Any z) {
    *reinterpret_cast<float*>(z) = 3.f;
    return at.x > 50 ? w.flooded : w.departure_wet;
}
}
namespace MISC {
int GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD(Vector3 at, Any z, Any n) {
    *reinterpret_cast<float*>(z) = at.x > 50 ? w.road_height : w.west_height;
    if (w.roof && at.x > 50 && at.z > w.road_height + 9.f) *reinterpret_cast<float*>(z) += 4.f;
    reinterpret_cast<float*>(n)[2] = w.slope && at.x > 50 ? .65f : 1.f;
    return !(at.x > 50 ? w.no_floor : w.departure_no_floor);
}
int IS_POSITION_OCCUPIED(Vector3 at, float radius, int a, int cars, int peds, int extra, int b, Ped ignore, int c) {
    CHECK(!a && cars == TRUE && peds == TRUE && !b && !(ignore != w.player) && !c);
    if (!extra) {
        ++w.broad_checks;
        CHECK(radius == 1.2f);
    }
    const float height = at.z - (at.x > 50 ? w.road_height : w.west_height);
    if (extra && (w.extra_blocked || (w.ground_contact && height <= radius))) return 0x101;
    if (extra && height > radius) ++w.body_checks;
    const bool obstacle = extra && w.obstacle_height >= 0 && std::abs(w.obstacle_height - height) <= radius;
    return w.occupied || obstacle ? 0x101 : 0x100;
}
}
namespace SHAPETEST {
int START_SHAPE_TEST_CAPSULE(Vector3 high, Vector3 low, float radius, int flags, Ped p, int options) {
    CHECK(!w.handle && !(p != w.player) && flags == -1 && options == 4);
    CHECK(w.missing != 0x7075537FD7A862E4ull && w.missing != 0xAEF704E212175383ull);
    CHECK(high.x == low.x && high.y == low.y && high.x == w.streamed.x && high.y == w.streamed.y);
    const float floor = high.x > 50 ? w.road_height : w.west_height;
    // A replacement must cover the same volume. Only clearance changes height.
    const bool upper = w.clear_sweeps % 2 != 0;
    CHECK(radius == (upper ? 1.2f : .5f) && std::abs(high.z - floor - 1.5f) < .001f);
    CHECK(std::abs(low.z - floor - (upper ? 1.4f : .6f)) < .001f);
    w.sweep_low = low.z - floor - radius;
    w.sweep_high = high.z - floor + radius;
    if (w.fail_start) return 0;
    w.handle = ++w.sweeps;
    return w.handle;
}
uint32_t GET_SHAPE_TEST_RESULT(int handle, Any hit, Any end, Any normal, Any entity, int option) {
    CHECK(handle && handle == w.handle && !option);
    // Each read follows exactly one frame, including the first read of a new cast.
    CHECK(w.shape_yields == w.shape_reads + 1);
    for (Any out : {hit, end, normal, entity}) CHECK(out && out % 16 == 0);
    ++w.shape_reads;
    if (w.delayed && w.shape_reads % 2) return 1;
    if (w.shape_status == 0) {
        w.handle = 0; // Never poll this nonexistent handle again.
        if (w.invalid_hit >= 0) *reinterpret_cast<uint64_t*>(hit) = w.invalid_hit;
        return 0;
    }
    if (w.shape_status != 2) return w.shape_status;
    w.handle = 0;
    const bool blocked = w.obstacle_height >= w.sweep_low && w.obstacle_height <= w.sweep_high;
    if (!w.unwritten) *reinterpret_cast<uint64_t*>(hit) = blocked ? 0x101 : 0x100;
    if (!w.unwritten && !blocked) ++w.clear_sweeps;
    return 2;
}
}
#include "../teleport.hpp"
}

int main() {
    using namespace travel;
    Session trip;
    auto run = [&](uint64_t command) {
        w.prior_writes = w.writes;
        w.prior_starts = w.starts;
        return trip.apply({1, 55, command, 0, 0}, w.player);
    };
    static_assert(Clear == 9 && MarkRunUp == 10 && VisitRunUp == 11);
    static_assert(ForwardStep == 12 && ReturnToStart == 13);
    static_assert(Objective == 14 && Expired == 63 && NoObjective == 64);
    static_assert(NextObjective == 15 && ObjectiveReady == 90 && ObjectiveLevel == 95);
    static_assert(MarkHome == 16 && VisitHome == 17 && MarkMeetup == 18 && VisitMeetup == 19);
    static_assert(MarkStunt == 20 && VisitStunt == 21);
    static_assert(UndoTrip == 22 && NoReturn == 46);
    static_assert(FirstLandmark == 23 && LastLandmark == 33);
    CHECK(run(34) == Invalid && trip.apply({1,55,0,1,0}, w.player) == Invalid);
    for (uint64_t command = MarkHome; command <= LastLandmark; ++command) {
        CHECK(trip.apply({1,55,command,1,0}, w.player) == Invalid);
        CHECK(trip.apply({1,55,command,0,1}, w.player) == Invalid);
        CHECK(trip.perform({0,55,command,0,0}, w.player, w.visit) == Invalid);
    }
    CHECK(trip.apply({1,55,NextObjective,1,0}, w.player) == Invalid);
    CHECK(trip.apply({1,55,NextObjective,0,1}, w.player) == Invalid);
    CHECK(trip.apply({1,55,Objective,1,0}, w.player) == Invalid);
    CHECK(trip.apply({1,55,Objective,0,1}, w.player) == Invalid);
    CHECK(trip.apply({1,55,ForwardStep,1,0}, w.player) == Invalid);
    CHECK(trip.apply({1,55,ReturnToStart,0,1}, w.player) == Invalid);
    CHECK(run(Return) == NoReturn && run(ReturnToStart) == NoReturn && run(Visit) == NoPin);
    CHECK(run(UndoTrip) == NoReturn && !w.requests && !w.writes);
    // Every destination has a fixed XY and level. The native path and
    // verified floor supply the actual arrival, including the player's lift.
    for (uint64_t command = FirstLandmark; command <= LastLandmark; ++command) {
        trip = {};
        w = {};
        w.marker = false;
        const auto target = landmark_centers[command - FirstLandmark];
        CHECK(valid(target) && target.z != 0);
        if (target.x > 50) w.road_height = target.z;
        else { w.position.x = 100; w.west_height = target.z; }
        w.path_height = target.z;
        const auto start = w.position;
        CHECK(run(command) == Arrived && w.requests == 2 && w.writes == 1);
        CHECK(!w.starts && !w.stops_load); // an already loaded path needs no scene
        CHECK(distance(w.position, target) < .01f && std::abs(w.position.z - target.z - .95f) < .01f);
        CHECK(!w.waypoint_reads && !w.route_reads && !w.turns && !trip.mode);
        CHECK(run(command) == AlreadyHere && w.writes == 1);
        CHECK(run(UndoTrip) == Arrived && distance(w.position, start) < .01f);
        CHECK(run(UndoTrip) == NoReturn && trip.returned);
    }
    trip = {};
    w = {};
    for (auto missing : {0x75BE663549E37178ull, 0x03AC94F6EDA40B54ull, 0x5729033625EDA6F2ull}) {
        w.missing = missing;
        CHECK(run(FirstLandmark) == Unsupported && !w.requests && !w.writes);
    }
    w.missing = 0;
    w.cutscene = true;
    CHECK(run(FirstLandmark) == NotReady && !w.requests && !w.writes);
    w.cutscene = false;
    w.after_wait = +[]{ w.playing = false; };
    CHECK(run(FirstLandmark) == Changed && w.requests == 1 && !w.writes);
    for (auto flag : {&w.road, &w.no_floor, &w.occupied, &w.unloaded, &w.blocked,
                      &w.flooded, &w.slope, &w.unstable, &w.far, &w.no_path}) {
        w = {};
        // Close enough to use a waypoint shoulder, never a landmark fallback.
        if (flag == &w.no_path) w.position = {122.f, 1166.f, 2.95f};
        *flag = true;
        CHECK(run(FirstLandmark) == NoLanding && !w.writes && !trip.returned);
    }
    w = {};
    w.path_height = w.road_height = 10.f;
    CHECK(run(FirstLandmark) == NoLanding && !w.writes && std::strstr(w.last, "different landmark level"));
    CHECK(run(UndoTrip) == NoReturn);
    // A distant block can lack navigation even after collision requests.
    // The scene makes data available but does not count as either sample.
    for (bool missing_path : {false, true}) {
        w = {};
        trip = {};
        w.no_path = missing_path;
        w.unloaded = !missing_path;
        w.ground_contact = true;
        w.after_wait = +[] {
            if (w.scene_active && w.requests == 4) w.no_path = w.unloaded = false;
        };
        CHECK(run(FirstLandmark) == Arrived && w.writes == 1 && w.requests == 6);
        CHECK(w.starts == 1 && w.stops_load == 1 && !w.scene_active);
        CHECK(distance(w.load_center, landmark_centers[0]) == 0.f);
        CHECK(w.load_center.z == landmark_centers[0].z && w.broad_checks == 2 && w.body_checks == 4);
    }
    // Unavailable streaming helpers and pre-existing scenes leave ordinary
    // path retries intact. No start without a stop native and no stolen scene.
    for (uint64_t missing : {0ull, 0x3888A0D530BA20AFull, 0x40D0E830AEC0755Aull, 0x63C1863CA574FEE6ull}) {
        w = {};
        trip = {};
        w.missing = missing;
        w.scene_active = !missing;
        w.no_path = true;
        w.after_wait = +[]{ w.no_path = false; };
        CHECK(run(FirstLandmark) == Arrived && w.requests == 3 && !w.starts && !w.stops_load);
        CHECK(w.scene_active == !missing);
    }
    for (bool declined : {false, true}) {
        w = {};
        trip = {};
        w.no_path = true;
        w.decline_load = declined;
        CHECK(run(FirstLandmark) == NoLanding && !w.writes && !trip.returned);
        CHECK(w.starts == 1 && w.stops_load == unsigned(!declined) && !w.scene_active);
        CHECK(w.requests == 32 && w.clock <= 3000 && std::strstr(w.last, "no landmark footpath"));
    }
    w = {};
    w.position = {150.f, 1166.f, 2.95f};
    w.no_path = true;
    CHECK(run(FirstLandmark) == NoLanding && !w.starts && !w.writes);
    w = {};
    w.no_path = true;
    w.after_wait = +[]{ w.playing = false; };
    CHECK(run(FirstLandmark) == Changed && !w.writes && w.starts == 1 && w.stops_load == 1);
    w = {};
    w.no_path = true;
    w.after_wait = +[]{ w.clock += 3000; };
    CHECK(run(FirstLandmark) == NoLanding && w.requests == 1 && !w.writes && w.stops_load == 1);
    w = {};
    w.no_path = true;
    w.after_wait = +[]{
        if (w.requests == 1) w.owns_scene = w.scene_active = false; // game retired our request
        if (w.requests == 2) w.scene_active = true;  // unrelated scene
    };
    CHECK(run(FirstLandmark) == NoLanding && w.starts == 1 && !w.stops_load && w.scene_active);
    w = {};
    w.no_path = true;
    w.ignore = true;
    w.after_wait = +[]{ w.no_path = false; };
    CHECK(run(FirstLandmark) == Unconfirmed && !trip.returned && w.writes == 1);
    CHECK(w.starts == 1 && w.stops_load == 1 && !w.scene_active);
    // Reproduce the three observed center failures. Only the outer ring
    // has a usable path. The second sample must query that same spot.
    for (const auto command : {30u, 26u, 25u}) {
        w = {};
        trip = {};
        w.position.x = 100.f;
        const auto start = w.position;
        w.landmark_id = command;
        w.search_center = landmark_centers[command - FirstLandmark];
        w.path_rule = +[](Vector3& nav) {
            w.west_height = nav.z;
            if (distance(nav, w.search_center) < 5.5f) {
                if (w.landmark_id == 30) return 0; // Big Day Motel, no path
                if (w.landmark_id == 26) { // Heights, wrong deck
                    nav.z += 2.f;
                    w.west_height = nav.z;
                } else { // Rivo west, snapped past the original search radius
                    nav.x = w.search_center.x + 7.25f;
                    nav.y = w.search_center.y;
                }
                return 1;
            }
            if (++w.usable_queries == 2) CHECK(distance(w.previous_query, nav) == 0.f);
            return 1;
        };
        CHECK(run(command) == Arrived && w.writes == 1 && w.usable_queries == 2);
        CHECK(std::strstr(w.last, "queries / path") && std::strstr(w.last, "floor delta"));
        CHECK(w.path_queries > 2 && w.path_queries <= 32 && w.clock < 3000);
        CHECK(distance(w.position, w.search_center) >= 5.5f && distance(w.position, w.search_center) <= 7.f);
        CHECK(std::abs(w.position.z - w.search_center.z - .95f) < .01f);
        CHECK(!w.waypoint_reads && !w.route_reads && run(Return) == Arrived);
        CHECK(distance(w.position, start) < .01f);
    }
    // Even a path just beside an offset probe must be rejected when its
    // final XY is too far from the original survey.
    trip = {};
    w = {};
    w.search_center = landmark_centers[0];
    w.path_rule = +[](Vector3& nav) {
        nav.x = w.search_center.x + 7.01f;
        nav.y = w.search_center.y;
        return 1;
    };
    CHECK(run(FirstLandmark) == NoLanding && !w.writes && !trip.returned);
    CHECK(w.path_queries == 32 && w.clock <= 3000 && std::strstr(w.last, "path outside target"));
    // An occupied second sample invalidates the entire pair. Start the
    // next candidate from scratch and keep monitoring the player.
    w = {};
    w.search_center = landmark_centers[0];
    w.path_rule = +[](Vector3& nav) {
        w.occupied = w.requests == 2;
        if (w.requests == 3) CHECK(distance(w.previous_query, nav) > 1.f);
        else if (w.requests > 1) CHECK(distance(w.previous_query, nav) == 0.f);
        return 1;
    };
    w.after_wait = +[]{ if (w.requests == 3) w.speed = 1.f; };
    CHECK(run(FirstLandmark) == Changed && !w.writes && w.path_queries == 3);
    w.after_wait = nullptr;
    w.speed = 0;
    w.requests = w.path_queries = 0;
    CHECK(run(FirstLandmark) == Arrived && w.writes == 1 && w.path_queries == 4);
    trip = {};
    w = {};
    CHECK(run(Queue) == Queued && run(Mark) == Saved);
    const auto reads = w.waypoint_reads;
    CHECK(run(FirstLandmark) == Arrived && w.waypoint_reads == reads);
    CHECK(trip.count == 1 && trip.marked && run(Return) == Arrived && run(Visit) == AlreadyHere);
    trip = {};
    w = {};
    for (auto missing : {0x53E25C7ADC65CCAEull, 0xAD6886E212DF34E0ull, 0x6BB683FC651CCE47ull}) {
        w.missing = missing;
        CHECK(run(Waypoint) == Unsupported && run(UndoTrip) == Unsupported);
    }
    w.missing = 0;
    w.marker = false;
    CHECK(run(Waypoint) == NoWaypoint);
    w.marker = true;
    w.waypoint.x = std::numeric_limits<float>::infinity();
    CHECK(run(Waypoint) == NoWaypoint && !w.writes);
    w = {};
    for (auto flag : {&w.foot, &w.camera, &w.fade, &w.visible, &w.loading, &w.switching, &w.other_jump,
                      &w.dying, &w.entering, &w.ragdoll, &w.air, &w.wet, &w.indoor}) {
        *flag = !*flag;
        CHECK(run(Waypoint) == NotReady && !w.writes && !w.requests);
        *flag = !*flag;
    }
    w.speed = 1;
    CHECK(run(Mark) == NotReady && !trip.marked);
    CHECK(std::strstr(w.last, "result 44 / player speed"));
    w.speed = 0;
    w.blocked = true;
    CHECK(run(Mark) == NotReady && !trip.marked);
    CHECK(std::strstr(w.last, "pin overlaps interior"));
    w = {};
    w.visible = false;
    w.script_visible = true;
    w.missing = 0x1880CDE50DEC38DBull;
    CHECK(run(Mark) == NotReady && !trip.marked && !w.script_checks);
    CHECK(std::strstr(w.last, "player visibility"));
    w.missing = 0;
    CHECK(run(Mark) == Saved && trip.marked && !w.writes && w.script_checks == 1);
    CHECK(std::strstr(w.last, "script visibility"));
    w.after_wait = +[]{ w.script_visible = false; };
    CHECK(run(Waypoint) == Changed && !w.writes && w.script_checks >= 4);
    CHECK(std::strstr(w.last, "result 49 / player visibility"));
    trip = {};
    w = {};
    w.departure_wet = true;
    CHECK(run(Mark) == NotReady && !trip.marked && std::strstr(w.last, "water over floor"));
    w.departure_wet = false;
    w.departure_no_floor = true;
    CHECK(run(Mark) == NotReady && !trip.marked && std::strstr(w.last, "no ground hit"));
    w.departure_no_floor = false;
    w.position.z = 4.f;
    CHECK(run(Mark) == NotReady && !trip.marked && std::strstr(w.last, "height above floor"));
    for (auto flag : {&w.occupied, &w.blocked, &w.flooded, &w.slope, &w.unloaded,
                      &w.no_path, &w.no_floor, &w.unstable, &w.far}) {
        w = {};
        *flag = true;
        CHECK(run(Waypoint) == NoLanding && !w.writes && w.requests <= 32);
        CHECK(w.starts == unsigned(w.no_path) && w.stops_load == w.starts);
        CHECK(w.logs == 1 + 2 * w.starts && std::strstr(w.last, "result 48 / "));
        if (w.no_path) CHECK(std::strstr(w.road_log, "scene pending / default Z / street node not returned"));
    }
    // A confirmed distant map waypoint can stream its block once. The
    // path returns before collision. Neither counts as a landing sample.
    for (float z : {0.f, 8.f, -1000.f, 1500.f}) {
        trip = {};
        w = {};
        w.waypoint = {3200, 450, z};
        w.no_path = w.unloaded = true;
        w.after_wait = +[]{
            if (w.requests < 6) CHECK(!w.writes);
            if (w.scene_active && w.requests == 3) w.no_path = false;
            if (w.requests == 4) w.unloaded = false;
        };
        CHECK(run(Waypoint) == Arrived && w.requests == 6 && w.writes == 1);
        CHECK(w.starts == 1 && w.stops_load == 1 && !w.scene_active && !w.route_reads);
        CHECK(distance(w.load_center, w.waypoint) == 0.f && w.load_center.z == (z == 8.f ? z : 16.f));
        CHECK(w.streamed.z == z && w.position.z == 2.95f && distance(w.position, w.waypoint) <= 7.f);
    }
    // A path appeared and one sample passed, then traffic blocked it.
    trip = {};
    w = {};
    w.no_path = true;
    w.after_wait = +[]{
        w.no_path = false;
        if (w.requests == 2) w.occupied = true;
    };
    CHECK(run(Waypoint) == NoLanding && !w.writes && !trip.returned);
    CHECK(w.starts == 1 && w.stops_load == 1 && w.requests == 32);
    // Optional helpers and another owner's scene never block a normal retry.
    for (uint64_t missing : {0ull, 0x5729033625EDA6F2ull, 0x63C1863CA574FEE6ull}) {
        trip = {};
        w = {};
        w.missing = missing;
        w.scene_active = !missing;
        w.no_path = true;
        w.after_wait = +[]{ w.no_path = false; };
        CHECK(run(Waypoint) == Arrived && w.requests == 3 && !w.starts && !w.stops_load);
        CHECK(w.scene_active == !missing);
    }
    for (void (*change)() : {+[]{ w.waypoint.x++; }, +[]{ w.cutscene = true; }, +[]{ w.entering = true; }}) {
        trip = {};
        w = {};
        w.no_path = true;
        w.after_wait = change;
        CHECK(run(Waypoint) == Changed && !w.writes && !trip.returned);
        CHECK(w.starts == 1 && w.stops_load == 1 && !w.scene_active);
    }
    trip = {};
    w = {};
    w.no_path = true;
    CHECK(run(Queue) == Queued && run(Next) == NoLanding && trip.count == 1);
    CHECK(!w.writes && !w.starts && !w.stops_load && !w.node_queries);
    // A 2D map icon over a building can land at a road edge outside
    // the ordinary 7 m radius. Get the street level and curb twice.
    const auto street_case = [&] {
        trip = {};
        w = {};
        w.has_node = w.no_path = true;
        w.waypoint = {3200, 450, 0};
        w.node = {3220, 450, 8};
        w.path_height = w.road_height = 8;
    };
    street_case();
    CHECK(run(Waypoint) == Arrived && w.node_queries >= 2 && w.writes == 1);
    CHECK(w.starts == 1 && w.stops_load == 1 && w.requests <= 32 && w.clock < 3000);
    CHECK(w.streamed.z == 8.75f && std::abs(w.position.z - 8.95f) < .001f);
    CHECK(distance(w.position, w.waypoint) > 7.f && distance(w.position, w.waypoint) <= 25.f);
    CHECK(std::strstr(w.last, "checked curb") && !w.route_reads && !w.sweeps);
    // A street pin can have loaded ground without any vehicle nodes.
    // Neither a scene status nor the approximate height can prove grade.
    const auto direct_case = [&] {
        street_case();
        w.has_node = false;
        w.node = {3200, 450, 8};
        w.marked_road = w.scene_loaded = true;
        w.approx_floor = 7.5f;
    };
    direct_case();
    CHECK(run(Waypoint) == Arrived && w.scene_checks >= 2 && w.writes == 1 && w.stops_load == 1);
    CHECK(w.load_center.z == 7.5f && w.node_probe_z == 7.5f);
    CHECK(std::abs(w.position.z - 8.95f) < .001f && distance(w.position, w.waypoint) <= 7.f);
    CHECK(std::strstr(w.last, "checked curb") && w.requests <= 32 && w.clock < 3000);
    direct_case();
    w.scene_loaded = false;
    CHECK(run(Waypoint) == NoLanding && !w.writes && w.starts == 1 && w.stops_load == 1);
    const auto previous_checks = w.scene_checks;
    w.scene_loaded = true;
    CHECK(run(Waypoint) == Arrived && w.writes == 1 && w.scene_checks >= previous_checks + 2);
    CHECK(w.starts == 2 && w.stops_load == 2 && !w.owns_scene && !w.scene_active);
    direct_case();
    w.no_lane = true;
    CHECK(run(Waypoint) == NoLanding && !w.writes && std::strstr(w.road_log, "loaded / grade hint / street pin not on road"));
    for (auto flag : {&w.unloaded, &w.blocked, &w.road, &w.slope, &w.no_floor, &w.roof,
                      &w.occupied, &w.extra_blocked, &w.flooded}) {
        direct_case();
        *flag = true;
        if (flag == &w.flooded) w.road_height = 2.f;
        CHECK(run(Waypoint) == NoLanding && !w.writes && !trip.returned && !w.sweeps);
    }
    direct_case();
    w.scene_active = true; // another owner's load, never used as proof
    CHECK(run(Waypoint) == NoLanding && !w.scene_checks && !w.writes && !w.stops_load);
    direct_case();
    w.missing = 0xA3F8F868F6F608E4ull;
    CHECK(run(Waypoint) == NoLanding && !w.writes && std::strstr(w.road_log, "status unavailable"));
    direct_case();
    w.approx_floor = std::numeric_limits<float>::quiet_NaN();
    w.scene_loaded = false;
    CHECK(run(Waypoint) == NoLanding && !w.writes && w.load_center.z == 16.f);
    direct_case();
    w.has_node = w.incomplete_node = true; // invalid positive reply must not fall through
    CHECK(run(Waypoint) == NoLanding && !w.writes && std::strstr(w.road_log, "invalid node"));
    direct_case();
    w.ground_contact = true;
    w.after_wait = +[]{ if (w.broad_checks) w.scene_loaded = false; };
    CHECK(run(Waypoint) == NoLanding && !w.writes && w.broad_checks);
    direct_case();
    w.route = true;
    w.route_end = w.node;
    CHECK(run(Objective) == NoLanding && !w.writes && !w.waypoint_reads);
    // Path searches themselves can recover at measured street height.
    street_case();
    w.after_wait = +[]{ if (w.node_queries) w.no_path = false; };
    CHECK(run(Waypoint) == Arrived && std::strstr(w.last, "street path"));
    for (auto flag : {&w.no_lane, &w.roof, &w.incomplete_node, &w.road, &w.occupied, &w.unloaded,
                      &w.extra_blocked, &w.slope, &w.blocked, &w.no_floor, &w.flooded}) {
        street_case();
        *flag = true;
        if (flag == &w.flooded) w.node.z = w.road_height = 2.f;
        CHECK(run(Waypoint) == NoLanding && !w.writes && !trip.returned);
        CHECK(w.node_queries && !w.sweeps && w.stops_load == 1);
    }
    street_case();
    w.missing = 0x34DBCCABDC3002B3ull;
    CHECK(run(Waypoint) == NoLanding && !w.node_queries && !w.writes);
    for (float z : {0.f, 13.f, std::numeric_limits<float>::quiet_NaN()}) {
        street_case();
        w.node.z = z;
        CHECK(run(Waypoint) == NoLanding && !w.writes);
    }
    street_case();
    w.node.x += 12.f; // nearest 6 m edge lies outside 25 m
    CHECK(run(Waypoint) == NoLanding && !w.writes);
    street_case();
    w.after_wait = +[]{ w.node.z = w.requests % 2 ? 8.2f : 8.f; };
    CHECK(run(Waypoint) == NoLanding && !w.writes);
    street_case();
    w.ground_contact = true;
    w.after_wait = +[]{ if (w.broad_checks) w.occupied = true; };
    CHECK(run(Waypoint) == NoLanding && !w.writes && w.broad_checks);
    // A mission can use the same evidence, never the wider map radius.
    street_case();
    w.route = true;
    w.node = w.route_end = {3200, 450, 8};
    CHECK(run(Objective) == Arrived && w.node_queries >= 2 && !w.waypoint_reads);
    CHECK(distance(w.position, w.route_end) <= 7.f && w.route_reads == w.requests);
    street_case();
    w.route = true;
    w.route_end = {3200, 450, 8};
    CHECK(run(Objective) == NoLanding && !w.writes && !w.waypoint_reads);
    street_case();
    w.route = true;
    w.route_end = {3220, 450, 13};
    CHECK(run(Objective) == NoLanding && !w.writes);
    street_case();
    w.route = true;
    w.route_end = w.node;
    w.after_wait = +[]{ if (w.node_queries) w.route_end.x++; };
    CHECK(run(Objective) == Changed && !w.writes && w.stops_load == 1);
    trip = {};
    for (void (*change)() : {+[]{ w.player.id++; }, +[]{ w.waypoint.x++; },
                              +[]{ w.position.y++; }, +[]{ w.loading = true; }}) {
        w = {};
        w.after_wait = change;
        CHECK(run(Waypoint) == Changed && !w.writes);
    }
    w = {};
    w.ignore = true;
    CHECK(run(Waypoint) == Unconfirmed && w.writes == 1 && run(Return) == NoReturn);
    CHECK(run(ReturnToStart) == NoReturn && run(UndoTrip) == NoReturn);
    w = {};
    CHECK(run(Mark) == Saved && !w.writes);
    CHECK(run(Visit) == AlreadyHere && !w.writes);
    CHECK(run(Waypoint) == Arrived && w.writes == 1 && w.position.x == 100 && w.position.z == 2.95f);
    CHECK(run(Waypoint) == AlreadyHere);
    w.no_path = true;
    CHECK(run(Return) == Arrived && w.position.x == 20);
    const auto writes = w.writes;
    CHECK(run(Waypoint) == NoLanding && w.writes == writes);
    w.road_height = 2.3f;
    CHECK(run(Return) == NoLanding && w.writes == writes);
    CHECK(std::strstr(w.last, "saved floor changed"));
    w.road_height = 2.f;
    for (auto flag : {&w.occupied, &w.blocked, &w.flooded, &w.slope, &w.unloaded, &w.no_floor}) {
        *flag = true;
        CHECK(run(Return) == NoLanding && w.writes == writes);
        *flag = false;
    }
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
    // The old full sphere reached through the curb beneath a saved root.
    // Check the unchanged pin, departure and return, with no path available.
    for (uint64_t save : {Mark, MarkHome, MarkMeetup, MarkStunt}) {
        w = {};
        trip = {};
        w.no_path = w.ground_contact = true;
        const auto saved = w.position;
        CHECK(run(save) == Saved);
        w.position.x += 12.f;
        CHECK(run(save + 1) == Arrived && w.requests == 2 && w.writes == 1);
        CHECK(w.broad_checks == 2 && w.body_checks == 4 && !w.starts);
        CHECK(distance(saved, w.position) == 0.f && std::abs(saved.z - w.position.z) < .001f);
        CHECK(run(Return) == Arrived && w.position.x == saved.x + 12.f);
    }
    // Reproduce a clear parking lot with the extra flag set everywhere.
    // One leg sweep plus one torso sweep is only ONE clearance sample.
    auto parking_lot = [&](uint64_t save = Mark) {
        w = {};
        trip = {};
        w.extra_blocked = true;
        w.position.x = 80.f;
        CHECK(run(save) == Saved && !w.sweeps);
        w.position.x += 7.f;
    };
    for (uint64_t save : {Mark, MarkHome, MarkMeetup, MarkStunt}) {
        parking_lot(save);
        w.delayed = true;
        CHECK(run(save + 1) == Arrived && w.writes == 1 && w.position.x == 80.f);
        CHECK(w.sweeps == 4 && w.shape_reads == 8 && !w.handle && w.broad_checks == 12);
        CHECK(w.shape_yields == 8 && !w.sweep_log[0]);
        CHECK(w.clock == 8 * 16 + 3 * 75 + 16); // Polls, completed casts, then arrival.
        CHECK(std::strstr(w.last, "arrived at pin after collision sweeps"));
    }
    for (uint64_t key : {0x7075537FD7A862E4ull, 0xAEF704E212175383ull}) {
        parking_lot();
        w.missing = key;
        CHECK(run(Visit) == NoLanding && !w.sweeps && !w.writes);
        CHECK(std::strstr(w.sweep_log, "status unavailable / polls 0"));
    }
    for (int status : {1, 3, 0x100, 0x102}) {
        parking_lot();
        w.shape_status = status;
        CHECK(run(Visit) == NoLanding && w.sweeps == 1 && !w.writes && !trip.returned);
        CHECK(!w.retry_logs);
        CHECK(w.shape_reads == (status == 1 ? 31 : 1));
        char expected[80]{};
        std::snprintf(expected, sizeof(expected), "lower pin sweep / status 0x%08X / polls %d",
                      unsigned(status), w.shape_reads);
        CHECK(std::strstr(w.sweep_log, expected));
    }
    // Both heights on both samples can lose the first read. Every fresh
    // submission gets a frame and a complete guard pass, even on retry.
    for (int output : {-1, 0x100}) {
        parking_lot();
        w.invalid_hit = output; // Untouched or an explicit false low byte.
        w.after_wait = +[]{ w.shape_status = w.sweeps % 3 ? 0 : 2; };
        CHECK(run(Visit) == Arrived && w.writes == 1 && w.position.x == 80.f);
        CHECK(w.sweeps == 12 && w.shape_reads == 12 && w.shape_yields == 12);
        CHECK(w.clear_sweeps == 4 && w.broad_checks == 16 && w.retry_logs == 8);
        CHECK(w.clock == 12 * 16 + 3 * 75 + 16);
        CHECK(std::strstr(w.sweep_log, "upper pin sweep / status 0x00000000 / polls 1 / retry 2 of 2"));
    }
    for (int height : {0, 1}) {
        parking_lot();
        if (height == 0) w.shape_status = 0;
        else w.after_wait = +[]{ if (w.sweeps >= 2) w.shape_status = 0; };
        CHECK(run(Visit) == NoLanding && !w.writes && !trip.returned);
        CHECK(w.sweeps == height + 3 && w.shape_reads == w.sweeps && w.retry_logs == 2);
        CHECK(w.clear_sweeps == height && std::strstr(w.sweep_log, "status 0x00000000 / polls 1"));
        CHECK(std::strstr(w.sweep_log, height ? "upper pin sweep" : "lower pin sweep"));
    }
    for (int hit : {1, 0x101, 0xff, 0xa5}) {
        parking_lot();
        w.shape_status = 0;
        w.invalid_hit = hit;
        CHECK(run(Visit) == NoLanding && !w.writes && w.sweeps == 1 && !w.retry_logs);
    }
    parking_lot();
    w.shape_status = 0;
    w.after_wait = +[]{ w.fail_start = true; };
    CHECK(run(Visit) == NoLanding && !w.writes && w.sweeps == 1 && w.retry_logs == 1);
    CHECK(std::strstr(w.last, "could not start"));
    parking_lot();
    w.shape_status = 0;
    w.after_wait = +[]{ if (w.sweeps == 2) { w.shape_status = 2; w.obstacle_height = .2f; } };
    CHECK(run(Visit) == NoLanding && !w.writes && w.sweeps == 2 && w.retry_logs == 1);
    CHECK(std::strstr(w.last, "lower pin sweep"));
    for (void (*change)() : {+[]{ if (w.sweeps == 2) w.occupied = true; },
                              +[]{ if (w.sweeps == 2) w.unloaded = true; },
                              +[]{ if (w.sweeps == 2) w.extra_blocked = false; },
                              +[]{ if (w.sweeps == 2) w.road_height += .05f; },
                              +[]{ if (w.sweeps == 2) w.clock += 3000; }}) {
        parking_lot();
        w.shape_status = 0;
        w.after_wait = change;
        CHECK(run(Visit) == NoLanding && !w.writes && !trip.returned);
        CHECK(w.sweeps == 2 && w.shape_reads == 1 && w.retry_logs == 1);
    }
    parking_lot();
    w.shape_status = 0;
    w.after_wait = +[]{ if (w.sweeps == 2) w.speed = 1.f; };
    CHECK(run(Visit) == Changed && !w.writes && w.shape_reads == 1 && w.retry_logs == 1);
    parking_lot();
    w.delayed = true;
    w.after_wait = +[]{ if (w.sweeps == 2) w.shape_status = 0; };
    CHECK(run(Visit) == NoLanding && w.shape_reads == 4 && !w.writes && !w.retry_logs);
    CHECK(std::strstr(w.sweep_log, "upper pin sweep / status 0x00000000 / polls 2"));
    parking_lot();
    w.fail_start = true;
    CHECK(run(Visit) == NoLanding && !w.shape_reads && !w.writes);
    CHECK(std::strstr(w.sweep_log, "status unavailable / polls 0"));
    parking_lot();
    w.unwritten = true;
    CHECK(run(Visit) == NoLanding && !w.writes && w.sweeps == 1 && !w.retry_logs);
    CHECK(std::strstr(w.sweep_log, "status 0x00000002 / polls 1"));
    parking_lot();
    w.position.x += 20.f;
    CHECK(run(Visit) == NoLanding && !w.sweeps && !w.writes);
    parking_lot();
    CHECK(run(ForwardStep) == NoLanding && !w.sweeps && !w.writes);
    CHECK(run(FirstLandmark) == NoLanding && !w.sweeps && !w.writes);
    for (void (*change)() : {+[]{ w.occupied = true; }, +[]{ w.unloaded = true; },
                              +[]{ w.extra_blocked = false; }, +[]{ w.road_height += .05f; }}) {
        parking_lot();
        w.after_wait = change;
        CHECK(run(Visit) == NoLanding && !w.writes && !trip.returned);
    }
    parking_lot();
    w.after_wait = +[]{ if (w.sweeps == 3) w.obstacle_height = 2.3f; };
    CHECK(run(Visit) == NoLanding && w.sweeps == 4 && !w.writes && !trip.returned);
    CHECK(std::strstr(w.last, "upper pin sweep"));
    parking_lot();
    w.obstacle_height = .2f;
    CHECK(run(Visit) == NoLanding && !w.writes && std::strstr(w.last, "lower pin sweep"));
    parking_lot();
    w.road_height += .2f;
    w.position.z += .2f;
    CHECK(run(Visit) == NoLanding && !w.sweeps && !w.writes && std::strstr(w.last, "saved floor changed"));
    parking_lot();
    w.position.x = 51.f;
    CHECK(run(Mark) == Saved);
    w.position.x = 44.f;
    w.west_height = 6.f;
    w.position.z = 6.95f;
    CHECK(run(Visit) == NoLanding && !w.sweeps && !w.writes);
    parking_lot();
    w.ignore = true;
    CHECK(run(Visit) == Unconfirmed && w.writes == 1 && !trip.returned && run(UndoTrip) == NoReturn);
    parking_lot();
    w.after_wait = +[]{ w.speed = 1.f; };
    CHECK(run(Visit) == Changed && !w.writes && w.sweeps == 1 && !w.shape_reads);
    for (float height : {.15f, .8f, 1.9f}) {
        w = {};
        trip = {};
        w.ground_contact = true;
        CHECK(run(Mark) == Saved);
        w.position.x += 12.f;
        w.obstacle_height = height;
        CHECK(run(Visit) == NoLanding && !w.writes && !trip.returned);
        CHECK(std::strstr(w.last, "obstructed above floor"));
    }
    w = {};
    trip = {};
    w.ground_contact = true;
    CHECK(run(Mark) == Saved);
    w.position.x += 12.f;
    w.after_wait = +[]{ w.occupied = true; }; // pedestrian enters after first check
    CHECK(run(Visit) == NoLanding && !w.writes && !trip.returned && w.body_checks == 2);
    CHECK(std::strstr(w.last, "landing occupied"));
    w = {};
    trip = {};
    w.position.z = w.west_height + 1.45f; // original sphere already clears the floor
    CHECK(run(Mark) == Saved);
    w.position.x += 12.f;
    w.occupied = true;
    CHECK(run(Visit) == NoLanding && !w.writes && !w.broad_checks);
    // Save three distinct standing positions. The labels do not replace
    // the personal pin, map route, run-up or either Return point.
    auto mark_places = [&] {
        CHECK(run(VisitHome) == NoPin && run(VisitMeetup) == NoPin && run(VisitStunt) == NoPin);
        w.position.x = 60;
        CHECK(run(MarkHome) == Saved && run(VisitHome) == AlreadyHere);
        w.position.x = 80;
        CHECK(run(MarkMeetup) == Saved && run(VisitMeetup) == AlreadyHere);
        w.position.x = 100;
        CHECK(run(MarkStunt) == Saved && run(VisitStunt) == AlreadyHere);
        CHECK(!w.requests && !w.writes && !w.turns && !trip.returned);
    };
    w = {};
    trip = {};
    CHECK(run(Mark) == Saved && run(MarkRunUp) == Saved && run(Queue) == Queued);
    const auto marker_reads = w.waypoint_reads;
    w.marker = false;
    w.missing = 0x3C0878C4D64CF2F8ull; // A named place never asks for the personal waypoint.
    w.no_path = true;
    mark_places();
    w.position.x = 30;
    w.blocked = true;
    CHECK(run(MarkHome) == NotReady);
    w.blocked = false;
    w.foot = false;
    CHECK(run(MarkMeetup) == NotReady && run(VisitHome) == NotReady);
    w.foot = true;
    w.departure_wet = true;
    CHECK(run(MarkStunt) == NotReady);
    w.departure_wet = false;
    w.road_height = 2.3f;
    CHECK(run(VisitHome) == NoLanding && std::strstr(w.last, "saved floor changed"));
    w.road_height = 2.f;
    for (auto flag : {&w.occupied, &w.blocked, &w.flooded, &w.slope, &w.unloaded, &w.no_floor}) {
        *flag = true;
        CHECK(run(VisitMeetup) == NoLanding && !w.writes && !trip.returned);
        *flag = false;
    }
    CHECK(run(VisitHome) == Arrived && w.position.x == 60 && trip.previous.x == 30);
    CHECK(run(VisitMeetup) == Arrived && w.position.x == 80);
    CHECK(run(VisitStunt) == Arrived && w.position.x == 100);
    CHECK(run(Return) == Arrived && w.position.x == 80);
    CHECK(run(ReturnToStart) == Arrived && w.position.x == 30);
    CHECK(run(MarkMeetup) == Saved && trip.previous.x == 80 && trip.first.x == 30);
    CHECK(run(Visit) == Arrived && w.position.x == 20);
    CHECK(run(VisitMeetup) == Arrived && w.position.x == 30);
    CHECK(run(VisitHome) == Arrived && w.position.x == 60);
    CHECK(run(VisitStunt) == Arrived && w.position.x == 100);
    CHECK(trip.run_up.marked && trip.run_up.at.x == 20 && !w.turns);
    CHECK(trip.count == 1 && trip.stops[0].x == 100 && w.waypoint_reads == marker_reads);
    // Same map vicinity on another deck still needs a verified floor.
    w = {};
    trip = {};
    w.road_height = 15.f;
    w.position = {50.5f, 25, 15.95f};
    CHECK(run(MarkHome) == Saved);
    w.position = {49.5f, 25, 2.95f};
    CHECK(run(VisitHome) == Arrived && w.requests == 2 && w.position.x == 50.5f);
    CHECK(run(Return) == Arrived && w.position.x == 49.5f);
    CHECK(run(UndoTrip) == Arrived && w.position.x == 50.5f);
    CHECK(run(UndoTrip) == Arrived && w.position.x == 49.5f);
    CHECK(run(UndoTrip) == NoReturn);
    for (bool loading : {false, true}) {
        w = {};
        trip = {};
        mark_places();
        w.after_wait = loading ? +[]{ w.loading = true; } : +[]{ ++w.player.id; };
        CHECK(run(VisitHome) == Changed && w.requests == 1 && !w.writes);
        trip.observe(w.player);
        w.loading = false;
        w.after_wait = nullptr;
        CHECK(run(VisitHome) == NoPin && run(VisitMeetup) == NoPin && run(VisitStunt) == NoPin);
    }
    // Twelve confirmed jumps keep the ten newest departures, including
    // repeated trips through the same area. Neither pins nor queue are history.
    w = {};
    trip = {};
    CHECK(run(Queue) == Queued && run(Mark) == Saved && run(MarkHome) == Saved);
    CHECK(run(VisitHome) == AlreadyHere && run(UndoTrip) == NoReturn);
    for (int i = 0; i < 12; ++i) CHECK(run(ForwardStep) == Arrived);
    CHECK(w.position.x == 116 && trip.first.x == 20 && trip.previous.x == 108);
    const auto reads_before_undo = w.waypoint_reads;
    w.missing = 0x3C0878C4D64CF2F8ull;
    w.marker = false;
    w.no_path = true;
    for (int i = 0; i < 10; ++i) {
        CHECK(run(UndoTrip) == Arrived && w.position.x == 108.f - 8.f*i);
        CHECK(trip.first.x == 20 && trip.previous.x == 108);
    }
    CHECK(run(UndoTrip) == NoReturn && w.position.x == 36 && w.writes == 22);
    CHECK(w.waypoint_reads == reads_before_undo && trip.count == 1 && trip.stops[0].x == 100);
    CHECK(run(Return) == Arrived && w.position.x == 108);
    CHECK(run(UndoTrip) == Arrived && w.position.x == 36);
    CHECK(run(ReturnToStart) == Arrived && w.position.x == 20);
    CHECK(run(VisitHome) == AlreadyHere && run(Visit) == AlreadyHere);
    // The same entry survives floor changes, blocked landings, interruptions,
    // unconfirmed writes and a manual walk back to the saved spot.
    w = {};
    trip = {};
    w.position.x = 100;
    w.waypoint = {20, 25, 0};
    CHECK(run(Queue) == Queued);
    w.waypoint.x = 75;
    CHECK(run(Queue) == Queued && run(Next) == Arrived && w.position.x == 20);
    w.road_height = 2.3f;
    CHECK(run(UndoTrip) == NoLanding && std::strstr(w.last, "saved floor changed"));
    w.road_height = 2.f;
    for (auto flag : {&w.occupied, &w.blocked, &w.flooded, &w.slope, &w.unloaded, &w.no_floor}) {
        *flag = true;
        CHECK(run(UndoTrip) == NoLanding && w.writes == 1);
        *flag = false;
    }
    w.after_wait = +[]{ w.foot = false; };
    CHECK(run(UndoTrip) == Changed && w.writes == 1);
    w.after_wait = nullptr;
    w.foot = true;
    w.ignore = true;
    CHECK(run(UndoTrip) == Unconfirmed && w.writes == 2 && w.position.x == 20);
    w.ignore = false;
    w.position.x = 100;
    CHECK(run(UndoTrip) == AlreadyHere && w.writes == 2);
    w.position.x = 20;
    CHECK(run(UndoTrip) == Arrived && w.position.x == 100 && w.writes == 3);
    CHECK(run(UndoTrip) == NoReturn && trip.count == 1 && trip.stops[0].x == 75);
    w = {};
    trip = {};
    w.no_path = true;
    w.waypoint = {80, 25, 0};
    for (auto flag : {&w.road, &w.occupied, &w.unloaded, &w.no_floor, &w.slope, &w.blocked, &w.flooded}) {
        *flag = true;
        CHECK(run(Waypoint) == NoLanding && w.writes == 0);
        *flag = false;
    }
    w.road_height = 6.f;
    CHECK(run(Waypoint) == NoLanding && !w.writes);
    w.road_height = 2.f;
    w.after_wait = +[]{ w.no_path = !w.no_path; };
    CHECK(run(Waypoint) == NoLanding && !w.writes && !trip.returned);
    w.after_wait = nullptr;
    w.no_path = true;
    w.edge = true;
    CHECK(run(Waypoint) == Arrived && w.writes == 1 && w.position.x == 86 && !w.starts);
    CHECK(std::strstr(w.last, "arrived via roadside"));
    CHECK(run(Return) == Arrived && w.position.x == 20);
    w.no_path = false;
    CHECK(run(Waypoint) == Arrived && w.position.x == 80);
    CHECK(std::strstr(w.last, "arrived via path"));
    w = {};
    trip = {};
    CHECK(run(Once) == NoMapEvents && !trip.mode);
    monitor = +[](uint32_t mode, uint32_t count, int outcome) {
        if (mode == 0x47505331u) {
            if (!count) {
                CHECK(!outcome);
                ++w.gps_requests;
                return uint64_t(w.want_gps);
            }
            CHECK(w.want_gps && count <= uint32_t(travel::objective::Preview::Vehicle));
            ++w.gps_reports;
            w.gps_state = count;
            w.gps_meters = outcome;
            return uint64_t{};
        }
        if (mode == 0x54504831u) {
            w.hint_id = count;
            w.hint = outcome;
            return uint64_t{};
        }
        if (outcome) {
            w.reported_mode = w.auto_mode;
            ++w.reports;
            w.outcome = outcome;
        }
        w.auto_mode = mode;
        w.stops = count;
        return w.visit;
    };
    auto tick = [&]{ trip.tick(w.player, false); };
    // Automatic marker visits may poll collision, never open a new scene.
    for (auto mode : {Once, Every}) {
        trip = {};
        w = {};
        CHECK(run(mode) == (mode == Once ? OnceReady : EveryReady));
        w.waypoint.x = 3200;
        w.no_path = true;
        w.visit += 2;
        tick();
        CHECK(w.outcome == NoLanding && w.requests == 32 && !w.writes);
        CHECK(!w.starts && !w.stops_load && !w.node_queries);
    }
    trip = {};
    w = {};
    // The first failed guard owns the explanation. Neither the public
    // result, log message, queue nor automatic mode changes on a hint.
    w.indoor = true;
    w.camera = false;
    CHECK(trip.apply({101,55,Objective,0,0}, w.player) == 44);
    CHECK(w.hint_id == 101 && w.hint == 1 && std::strstr(w.last, "result 44 / gameplay camera"));
    w.camera = true;
    CHECK(trip.apply({102,55,FirstLandmark,0,0}, w.player) == 44);
    CHECK(w.hint_id == 102 && w.hint == 2 && std::strstr(w.last, "result 44 / indoors"));
    w.unknown_site = true;
    CHECK(run(Mark) == 44 && w.hint_id == 1 && w.hint == 3);
    CHECK(!w.writes && !w.requests && !w.stops && !w.auto_mode && !w.reports);
    w = {};
    CHECK(run(Once) == OnceReady);
    w.visit = 4;
    w.waypoint.x += 5;
    w.indoor = true;
    tick();
    CHECK(w.hint_id == 0 && w.hint == 2 && w.outcome == 44 && w.reports == 1);
    CHECK(!w.writes && !trip.mode);
    w = {};
    trip = {};
    w.after_wait = +[]{ w.camera = false; };
    CHECK(run(Waypoint) == Changed && !w.hint && !w.writes);
    w = {};
    trip = {};
    CHECK(run(Once) == OnceReady && w.auto_mode == 1 && !w.writes);
    CHECK(run(FirstLandmark) == StopFirst && trip.mode == 1 && !w.writes);
    w.visit = 4;
    tick(); // opened and closed but no different marker
    CHECK(!w.writes && trip.mode);
    w.waypoint.x = 95;
    tick(); // no map activity since last visit
    w.visit = 7;
    tick(); // map still active
    CHECK(!w.writes && trip.mode);
    w.visit = 6;
    tick();
    CHECK(w.writes == 1 && w.position.x == 95 && !trip.mode && !w.auto_mode && w.outcome == Arrived);
    w.visit = 8; w.waypoint.x = 105;
    tick();
    CHECK(w.writes == 1 && run(Return) == Arrived && w.position.x == 20);
    CHECK(run(Every) == EveryReady && w.auto_mode == 2);
    CHECK(run(LastLandmark) == StopFirst && trip.mode == 2);
    CHECK(run(Queue) == StopFirst);
    w.visit = 10; w.waypoint.x = 110; w.occupied = true;
    tick();
    CHECK(w.writes == 2 && w.outcome == NoLanding);
    w.occupied = false;
    tick(); // never retry a failed visit
    CHECK(w.writes == 2);
    w.visit = 12; w.waypoint.x = 114;
    tick();
    CHECK(w.writes == 3 && w.position.x == 114 && trip.mode == 2);
    w.visit = 14; w.waypoint.x = 118;
    tick();
    CHECK(w.writes == 4 && w.position.x == 118 && trip.mode == 2);
    CHECK(run(Stop) == Stopped && !trip.mode);
    CHECK(run(Once) == OnceReady);
    w.clock += 120000;
    tick();
    CHECK(!trip.mode && w.outcome == Expired);
    CHECK(run(Every) == EveryReady);
    trip.tick(w.player, true);
    CHECK(!trip.mode);
    CHECK(run(Once) == OnceReady);
    w.visit = 16; w.waypoint.x = 122;
    w.after_wait = +[]{ w.visit = 0; };
    tick();
    CHECK(w.writes == 4 && !trip.mode && w.outcome == Changed);
    w.after_wait = nullptr;
    w.visit = 20;
    CHECK(run(Queue) == Queued && w.stops == 1 && run(Queue) == Duplicate);
    w.waypoint.x = 140;
    CHECK(run(Queue) == Queued && w.stops == 2);
    w.marker = false; w.occupied = true;
    CHECK(run(Next) == NoLanding && trip.count == 2 && w.writes == 4);
    w.occupied = false;
    CHECK(run(Next) == Arrived && w.position.x == 122 && w.stops == 1);
    CHECK(run(Next) == Arrived && w.position.x == 140 && !w.stops);
    CHECK(run(Next) == Empty && run(Queue) == NoWaypoint);
    w.marker = true;
    CHECK(run(Queue) == Queued && run(Next) == AlreadyHere && !w.stops);
    for (unsigned i = 1; i <= 8; ++i) {
        w.waypoint.x += 4;
        CHECK(run(Queue) == Queued && w.stops == i);
    }
    CHECK(run(Queue) == Full && run(Clear) == Cleared && !w.stops && trip.returned);
    CHECK(run(Queue) == Queued && run(Every) == EveryReady);
    ++w.player.id;
    tick();
    CHECK(!trip.mode && !w.auto_mode && !trip.count && !w.stops && !trip.returned);

    // A switch or load can start and finish between ordinary monitor ticks.
    // Reset immediately, even if the original player is back on the next poll.
    for (void (*interrupt)() : {+[]{ ++w.player.id; }, +[]{ w.loading = true; },
                                +[]{ w.switching = true; }, +[]{ w.character = 0xD058819Fu; }}) {
        for (bool after_write : {false, true}) {
            w = {};
            trip = {};
            CHECK(run(MarkHome) == Saved && run(Queue) == Queued && run(Waypoint) == Arrived);
            CHECK(run(Every) == EveryReady && w.stops == 1 && w.auto_mode == 2);
            if (after_write) w.after_write = interrupt;
            else w.after_wait = interrupt;
            CHECK(run(UndoTrip) == (after_write ? Unconfirmed : Changed));
            CHECK(w.writes == (after_write ? 2u : 1u));
            CHECK(!trip.owner.valid() && !trip.returned && !trip.count && !trip.mode);
            CHECK(!w.stops && !w.auto_mode && !w.reports);
            w = {};
            CHECK(run(UndoTrip) == NoReturn && run(Return) == NoReturn && run(VisitHome) == NoPin);
            CHECK(run(Next) == Empty && !w.writes);
        }
        // No previous owner exists on the first departure. A new lead at
        // the arrival coordinates must not inherit a Return or an undo.
        w = {};
        trip = {};
        w.after_write = interrupt;
        CHECK(run(Waypoint) == Unconfirmed && w.writes == 1 && !trip.owner.valid());
        w = {};
        CHECK(run(Return) == NoReturn && run(UndoTrip) == NoReturn);
    }
    for (bool switching : {false, true}) {
        w = {};
        trip = {};
        CHECK(run(Queue) == Queued && run(Waypoint) == Arrived && run(NextObjective) == ObjectiveReady);
        if (switching) w.switching = true;
        else w.character = 0xD058819Fu; // different hero with the same ped handle
        tick();
        CHECK(!trip.mode && !w.auto_mode && !w.stops && !trip.returned);
        CHECK(w.outcome == Expired && w.reports == 1 && w.reported_mode == 3);
        if (switching) CHECK(run(Queue) == NotReady && !trip.count);
        w.switching = false;
        CHECK(run(UndoTrip) == NoReturn && w.writes == 1);
    }
    w = {};
    trip = {};
    CHECK(run(VisitRunUp) == NoPin);
    CHECK(trip.apply({1,55,MarkRunUp,1,0}, w.player) == Invalid);
    CHECK(trip.apply({1,55,VisitRunUp,0,1}, w.player) == Invalid);
    for (auto missing : {0x91D0AAF83DCF226Aull, 0xBA3B9AE430D463F9ull}) {
        w.missing = missing;
        CHECK(run(MarkRunUp) == Unsupported && run(VisitRunUp) == Unsupported);
        CHECK(run(Mark) == Saved); // Older builds can still use the personal pin.
    }
    w.missing = 0;
    w.position = {105.f, 90.f, 3.45f};
    w.road_height = 2.5f; // Deliberately different from the personal pin.
    w.heading = -1.25f;
    w.foot = false;
    CHECK(run(MarkRunUp) == NotReady && !trip.run_up.marked);
    w.foot = true;
    CHECK(run(MarkRunUp) == Saved && !w.writes && !w.turns);
    CHECK(run(VisitRunUp) == AlreadyHere && !w.writes && !w.turns);
    w.position = {12.f, 30.f, 2.95f};
    w.heading = std::numeric_limits<float>::quiet_NaN();
    CHECK(run(MarkRunUp) == NotReady); // A failed replacement preserves the approach.
    w.heading = .75f;
    w.foot = false;
    CHECK(run(VisitRunUp) == NotReady && !w.writes && !w.turns);
    w.foot = true;
    w.road_height = 2.f;
    CHECK(run(VisitRunUp) == NoLanding && !w.writes && !w.turns);
    w.road_height = 2.5f;
    for (auto flag : {&w.occupied, &w.blocked, &w.flooded, &w.slope, &w.unloaded, &w.no_floor}) {
        *flag = true;
        CHECK(run(VisitRunUp) == NoLanding && !w.writes && !w.turns);
        *flag = false;
    }
    w.no_path = true;
    w.marker = false;
    CHECK(run(VisitRunUp) == Arrived && w.position.x == 105 && w.position.y == 90);
    CHECK(w.turns == 1 && w.heading == -1.25f && trip.pin.x == 20);
    CHECK(run(Return) == Arrived && w.position.x == 12 && w.turns == 1);
    CHECK(run(Visit) == Arrived && w.position.x == 20 && w.turns == 1);
    w.heading = 1.f;
    CHECK(run(VisitRunUp) == Arrived && w.position.x == 105 && w.turns == 2 && w.heading == -1.25f);
    w.position = {12.f, 30.f, 2.95f};
    w.after_wait = +[]{ if (w.position.x == 105) w.entering = true; };
    CHECK(run(VisitRunUp) == Unconfirmed && w.turns == 2);
    w.after_wait = nullptr;
    w.entering = false;
    ++w.player.id;
    CHECK(run(VisitRunUp) == NoPin && run(Visit) == NoPin);
    CHECK(run(MarkRunUp) == Saved);
    w.loading = true;
    trip.observe(w.player);
    w.loading = false;
    CHECK(run(VisitRunUp) == NoPin && w.turns == 2);

    w = {};
    trip = {};
    w.position.x = 48.f;
    for (auto missing : {0xA44F6468DBED263Full, 0x03AC94F6EDA40B54ull}) {
        w.missing = missing;
        CHECK(run(ForwardStep) == Unsupported && !w.requests && !w.writes);
        CHECK(run(Mark) == Saved);
    }
    w.missing = 0;
    w.foot = false;
    CHECK(run(ForwardStep) == NotReady && !w.requests && !w.writes);
    w.foot = true;
    for (auto facing : {Vector3{}, Vector3{0, 0, 1}, Vector3{2, 0, 0},
                        Vector3{std::numeric_limits<float>::quiet_NaN(), 0, 0}}) {
        w.forward = facing;
        CHECK(run(ForwardStep) == NotReady && !w.requests && !w.writes);
    }
    w.forward = {1, 0, 0};
    for (auto flag : {&w.occupied, &w.blocked, &w.flooded, &w.slope, &w.unloaded, &w.road, &w.no_floor}) {
        *flag = true;
        CHECK(run(ForwardStep) == NoLanding && !w.writes && !trip.returned);
        *flag = false;
    }
    w.road_height = 5.f;
    CHECK(run(ForwardStep) == NoLanding && !w.writes);
    w.road_height = 2.f;
    w.position.x = 72.f;
    w.edge = true; // An edge of the target at x=80 is in traffic. No sideways fallback.
    CHECK(run(ForwardStep) == NoLanding && !w.writes);
    w.edge = false;
    w.after_wait = +[]{ w.forward = {0, 1, 0}; };
    CHECK(run(ForwardStep) == Changed && !w.writes && std::strstr(w.last, "facing changed"));
    w.after_wait = nullptr;
    CHECK(run(ReturnToStart) == NoReturn && run(Queue) == Queued);
    w.no_path = true;
    w.marker = false;
    w.requests = 0;
    CHECK(run(ForwardStep) == Arrived && w.position.x == 72.f && w.position.y == 33.f);
    CHECK(w.requests == 2 && w.writes == 1 && !w.turns && w.stops == 1 && trip.pin.x == 48.f);
    w.forward = {-.6f, .8f, 0};
    CHECK(run(ForwardStep) == Arrived && std::abs(w.position.x - 67.2f) < .001f &&
          std::abs(w.position.y - 39.4f) < .001f);
    CHECK(run(ReturnToStart) == Arrived && w.position.x == 72.f && w.position.y == 25.f);
    CHECK(run(ReturnToStart) == AlreadyHere && w.stops == 1 && run(Return) == Arrived);
    CHECK(std::abs(w.position.x - 67.2f) < .001f && std::abs(w.position.y - 39.4f) < .001f);

    w = {};
    trip = {};
    w.position = {60.f, 30.f, 3.45f};
    w.road_height = 2.5f;
    for (unsigned i = 0; i < 8; ++i) {
        w.waypoint = {10.f + 4.f*i, 20.f, 0.f};
        CHECK(run(Queue) == Queued);
    }
    w.marker = false;
    for (unsigned i = 0; i < 8; ++i)
        CHECK(run(Next) == Arrived && w.position.x == 10.f + 4.f*i && w.stops == 7-i);
    CHECK(run(Clear) == Cleared && !w.stops && w.writes == 8);
    w.road_height = 2.f;
    CHECK(run(ReturnToStart) == NoLanding && w.writes == 8 && trip.previous.x == 34.f);
    w.road_height = 2.5f;
    w.occupied = true;
    CHECK(run(ReturnToStart) == NoLanding && w.writes == 8);
    w.occupied = false;
    CHECK(run(ReturnToStart) == Arrived && w.position.x == 60.f && w.position.z == 3.45f);
    CHECK(run(Return) == Arrived && w.position.x == 38.f);
    ++w.player.id;
    CHECK(run(ReturnToStart) == NoReturn);
    CHECK(run(ForwardStep) == Arrived);
    w.loading = true;
    trip.observe(w.player);
    w.loading = false;
    CHECK(run(ReturnToStart) == NoReturn);
    trip = {};
    w = {};
    // A runner without a preview request receives no reports and causes no
    // endpoint reads. An open menu sees status only, twice a second at most.
    w.route = true;
    tick();
    CHECK(w.gps_requests == 1 && !w.gps_reports && !w.route_reads);
    w.want_gps = true;
    w.clock += 499;
    tick();
    CHECK(w.gps_requests == 1 && !w.gps_reports);
    auto preview = [&](unsigned state, int meters = 0, bool trial = false) {
        const auto reports = w.gps_reports;
        w.clock += 500;
        trip.tick(w.player, trial);
        CHECK(w.gps_reports == reports + 1 && w.gps_state == state && w.gps_meters == meters);
        CHECK(!w.writes && !w.requests && !w.starts && !w.waypoint_reads && !trip.returned);
        CHECK(!w.auto_mode && !trip.mode && !w.reports && !w.logs);
    };
    preview(1, 0, true);
    w.cutscene = true;
    preview(1);
    w.cutscene = false;
    w.missing = 0xD60E129B40A3CD50ull;
    preview(1);
    w.missing = 0;
    w.foot = false;
    preview(2);
    w.foot = true;
    w.route = false;
    preview(3);
    w.pending = true;
    preview(3); // Raul: a pending flag alone is not a current route.
    w.route = true;
    preview(4);
    w.pending = w.rendered = false;
    preview(5);
    w.rendered = true;
    w.points = 1;
    preview(6);
    CHECK(!w.route_reads);
    w.points = 2;
    w.xy_only = true;
    preview(7);
    w.xy_only = false;
    w.route_end = {23, 29, 2};
    preview(8, 5);
    const auto before_vehicle = w.route_reads;
    w.foot = false;
    preview(2); // passenger
    w.driving = w.entering = true;
    preview(2);
    w.entering = false;
    w.seated = false;
    preview(2);
    w.seated = w.exiting = true;
    preview(2);
    w.exiting = false;
    for (auto missing : {0xE5D157829F6B52FEull, 0xD1F0E9882BD42914ull, 0xA03313B33C26950Bull,
                         0x8F49AC9944BF22DDull, 0x86DCF03D57F755E2ull, 0x9FEA8FB799F9C643ull}) {
        w.missing = missing;
        preview(2);
    }
    w.missing = 0;
    for (float speed : {-.1f, .1f, 8.f, std::numeric_limits<float>::quiet_NaN()}) {
        w.speed = speed;
        preview(2);
    }
    w.speed = 0;
    w.route = false;
    preview(2); // stationary, no mission GPS
    w.route = w.pending = true;
    preview(2);
    w.pending = w.rendered = false;
    preview(2);
    w.rendered = true;
    CHECK(w.route_reads == before_vehicle);
    preview(9, 5);
    CHECK(w.route_reads == before_vehicle + 1);
    CHECK(run(Objective) == NotReady && run(NextObjective) == NotReady);
    CHECK(!trip.mode && !w.requests && !w.writes && w.route_reads == before_vehicle + 1);
    w.foot = true;
    w.driving = false;
    w.route = false; // Confirmation must never reuse the preview.
    w.pending = true;
    CHECK(run(Objective) == NoObjective && !w.requests && !w.writes && !w.waypoint_reads);
    CHECK(std::strstr(w.last, "no objective GPS route"));
    CHECK(run(NextObjective) == NoObjective && !trip.mode);
    CHECK(std::strstr(w.last, "objective route pending"));
    trip = {};
    w = {};
    // GPS1 observation requires both opt-in and live preview demand.
    // Pending and hidden routes may retain old points. Never consume them.
    w.observe_gps = w.pending = true;
    w.rendered = false;
    w.foot = false;
    tick();
    w.want_gps = true;
    w.clock += 500;
    trip.tick(w.player, true);
    w.cutscene = true;
    w.clock += 500;
    tick();
    w.cutscene = false;
    w.missing = objective::count;
    w.clock += 500;
    tick();
    CHECK(!w.logs && !w.count_reads);
    w.missing = 0;
    w.clock += 500;
    tick();
    CHECK(w.logs == 1 && w.count_reads == 1 && w.gps_state == 2 && !w.gps_meters);
    CHECK(std::strstr(w.last, "GPS1 1/60 foot=0 found=0x00 pending=0x80 render=0x00 points=19"));
    w.clock += 500;
    tick();
    CHECK(w.logs == 1 && w.count_reads == 1);
    w.route = w.foot = w.rendered = true;
    w.clock += 500;
    tick();
    CHECK(w.logs == 2 && w.count_reads == 2 && w.gps_state == 4 && !w.gps_meters);
    CHECK(std::strstr(w.last, "GPS1 2/60 foot=1 found=0x01 pending=0x80 render=0x01 points=19"));
    trip = {};
    for (unsigned i = 0; i < 65; ++i) {
        w.clock += 1000;
        tick();
    }
    CHECK(w.logs == 60 && w.count_reads == 60 && w.gps_state == 4);
    CHECK(!w.route_reads && !w.waypoint_reads && !w.writes && !w.requests && !w.starts && !trip.mode);
    CHECK(run(Objective) == NoObjective && !w.route_reads && !w.requests && !w.writes);
    w.foot = false;
    CHECK(run(Objective) == NotReady && !w.route_reads && !w.requests && !w.writes);
    trip = {};
    w = {};
    // A personal marker alone is never an objective, even with a valid path.
    CHECK(w.marker && run(Objective) == NoObjective && !w.requests && !w.writes);
    CHECK(std::strstr(w.last, "no objective GPS route") && !w.waypoint_reads);
    w.route = true;
    for (auto missing : {0x41605FF979625534ull, 0x985F76BAEAD4B959ull, 0xA6B3CD9B125884DCull,
                         0x5A9D873E78161EBAull, 0xD60E129B40A3CD50ull, 0x75BE663549E37178ull,
                         0x5729033625EDA6F2ull, 0x03AC94F6EDA40B54ull}) {
        w.missing = missing;
        CHECK(run(Objective) == Unsupported && !w.requests && !w.route_reads);
        CHECK(run(NextObjective) == Unsupported && !trip.mode);
    }
    w.missing = 0;
    for (bool* flag : {&w.pending, &w.rendered, &w.readable}) {
        *flag = !*flag;
        CHECK(run(Objective) == NoObjective && !w.requests && !w.writes);
        CHECK(run(NextObjective) == NoObjective && !trip.mode);
        *flag = !*flag;
    }
    for (int points : {-1, 0, 1}) {
        w.points = points;
        CHECK(run(Objective) == NoObjective && !w.requests);
    }
    w.points = 2;
    for (auto end : {Vector3{}, Vector3{0,0,10},
                     Vector3{std::numeric_limits<float>::quiet_NaN(), 35, 2}}) {
        w.route_end = end;
        CHECK(run(Objective) == NoObjective && !w.requests && !w.writes);
    }
    for (float z : {0.f, -2000.f, 2000.f, std::numeric_limits<float>::infinity(),
                    std::numeric_limits<float>::quiet_NaN()}) {
        w.route_end = {150, 50, z};
        CHECK(run(Objective) == ObjectiveLevel && !w.requests && !w.writes);
        CHECK(run(NextObjective) == ObjectiveLevel && !trip.mode && !w.requests);
    }
    w.route_end = {150, 50, 2};
    w.xy_only = true;
    CHECK(run(Objective) == ObjectiveLevel && !w.requests && !w.writes);
    CHECK(std::strstr(w.last, "height unavailable"));
    for (void (*change)() : {+[]{ w.route = false; }, +[]{ w.pending = true; },
                              +[]{ w.rendered = false; }, +[]{ w.route_end.z++; },
                              +[]{ w.route_end.z = 0; },
                              +[]{ w.route_end.x++; }, +[]{ w.readable = false; },
                              +[]{ w.cutscene = true; }, +[]{ w.switching = true; }}) {
        w = {};
        w.route = true;
        w.after_wait = change;
        CHECK(run(Objective) == Changed && w.requests == 1 && !w.writes && !trip.returned);
        CHECK(!w.waypoint_reads);
    }
    // XY proximity alone must not report arrival on the road beneath a
    // bridge. Test a remote path, a close unmeshed verge and the player's
    // own horizontal coordinates, all on a different floor.
    for (auto end : {Vector3{175, 80, 30}, Vector3{80, 25, 30}, Vector3{20, 25, 30},
                     Vector3{175, 80, 5.5f}}) {
        w = {};
        w.route = true;
        w.route_end = end;
        w.no_path = end.x == 80;
        CHECK(run(Objective) == ObjectiveLevel && w.requests && !w.writes && !trip.returned);
        CHECK(std::strstr(w.last, "different objective level"));
    }
    w = {};
    w.route = true;
    w.route_end = {20, 25, 2};
    CHECK(run(Objective) == AlreadyHere && !w.requests && !w.writes);
    // Two independent matching samples are required even if streaming
    // first returned the road below. Only the accepted floor is used.
    w.route_end = {175, 80, 30};
    w.after_wait = +[]{ w.path_height = w.road_height = 30.f; };
    CHECK(run(Objective) == Arrived && w.requests == 3 && w.writes == 1);
    CHECK(std::abs(w.position.z - 30.95f) < .01f);
    trip = {};
    w = {};
    w.route = true;
    w.road_height = 15.f;
    w.position = {50.5f, 25, 15.95f};
    w.route_end = {49.5f, 25, 2}; // Same XY vicinity, confirmed lower path.
    CHECK(run(Objective) == Arrived && w.requests == 2 && w.writes == 1);
    CHECK(std::abs(w.position.z - 2.95f) < .01f);
    CHECK(run(Return) == Arrived && std::abs(w.position.z - 15.95f) < .01f);
    CHECK(run(Objective) == Arrived && std::abs(w.position.z - 2.95f) < .01f);
    CHECK(run(ReturnToStart) == Arrived && std::abs(w.position.z - 15.95f) < .01f);
    trip = {};
    w = {};
    w.route = true;
    w.route_end.z = 4.9f; // Near enough to the 2 m floor, never used as player Z.
    CHECK(run(Objective) == Arrived && std::abs(w.position.z - 2.95f) < .01f);
    trip = {};
    w = {};
    w.route = true;
    w.foot = false;
    CHECK(run(Objective) == NotReady && !w.requests && !w.route_reads);
    w.foot = true;
    for (auto flag : {&w.occupied, &w.blocked, &w.flooded, &w.unloaded, &w.no_path, &w.far,
                      &w.road, &w.unstable, &w.extra_blocked}) {
        *flag = true;
        CHECK(run(Objective) == NoLanding && !w.writes && !trip.returned);
        CHECK(!w.sweeps);
        *flag = false;
    }
    // Alternate pavement must be checked at the same probe twice. The
    // game blip and personal marker share landing tests, never a source.
    for (auto command : {Objective, Waypoint}) {
        w = {};
        trip = {};
        w.route = command == Objective;
        w.search_center = w.route ? w.route_end : w.waypoint;
        w.path_rule = +[](Vector3& nav) {
            const float d = distance(nav, w.search_center);
            nav.z = 2.f;
            if (d < 1.f) { nav.x = w.search_center.x + 7.1f; return 1; }
            w.occupied = d < 5.f;
            if (!w.occupied && ++w.usable_queries == 2) CHECK(distance(nav, w.previous_query) == 0.f);
            return 1;
        };
        CHECK(run(command) == Arrived && w.usable_queries == 2 && w.writes == 1);
        CHECK(w.path_queries <= 32 && w.clock < 3000 && !w.starts);
        CHECK(distance(w.position, w.search_center) >= 5.f && distance(w.position, w.search_center) <= 7.f);
        CHECK(w.position.z == 2.95f);
        if (command == Objective) CHECK(w.route_reads == w.requests && !w.waypoint_reads);
        else CHECK(!w.route_reads && w.waypoint_reads > 0);
    }
    for (bool foreign : {false, true}) {
        trip = {};
        w = {};
        w.route = w.no_path = true;
        w.scene_active = foreign;
        w.after_wait = +[]{ if (w.requests == 3) w.no_path = false; };
        CHECK(run(Objective) == Arrived && w.requests == 5 && w.writes == 1);
        CHECK(w.starts == unsigned(!foreign) && w.stops_load == w.starts && w.scene_active == foreign);
        CHECK(w.route_reads == w.requests && !w.waypoint_reads);
        if (!foreign) CHECK(!objective::changed(w.load_center, w.route_end));
    }
    // A new endpoint, cutscene or driver transition aborts a scene we
    // started, including after the first valid pavement sample.
    for (void (*change)() : {+[]{ if (w.requests == 2) w.route_end.x++; },
                              +[]{ if (w.requests == 2) w.cutscene = true; },
                              +[]{ if (w.requests == 2) w.entering = true; }}) {
        trip = {};
        w = {};
        w.route = true;
        w.search_center = w.route_end;
        w.path_rule = +[](Vector3&) { return w.requests == 1 ? 0 : 1; };
        w.after_wait = change;
        CHECK(run(Objective) == Changed && w.requests == 2 && !w.writes && !trip.returned);
        CHECK(w.starts == 1 && w.stops_load == 1 && !w.scene_active && !w.waypoint_reads);
    }
    trip = {};
    w = {};
    w.route = true;
    CHECK(run(Queue) == Queued && run(Mark) == Saved);
    w.waypoint_reads = 0;
    w.missing = 0x3C0878C4D64CF2F8ull; // The objective has no dependency on waypoint reads.
    CHECK(run(Objective) == Arrived && w.writes == 1 && w.route_reads == 2);
    CHECK(w.position.x == 175 && w.position.y == 80 && w.position.z == 2.95f);
    CHECK(!w.waypoint_reads && w.marker && trip.count == 1 && trip.stops[0].x == 100);
    CHECK(std::strstr(w.last, "arrived near objective") && trip.marked && trip.pin.x == 20);
    CHECK(run(Objective) == AlreadyHere && w.writes == 1);
    w.route = false;
    CHECK(run(ReturnToStart) == Arrived && w.position.x == 20);
    CHECK(run(Objective) == NoObjective && w.writes == 2); // Never reuse the old route.
    w.missing = 0;
    CHECK(run(Next) == Arrived && w.position.x == 100);

    // Slot 1 is independent of the map pin. A pending calculation cannot
    // establish an empty baseline and a live marker mode must be stopped.
    auto samples = [&](int count) {
        for (int i = 0; i < count; ++i) { w.clock += 250; tick(); }
    };
    // The runner identifies objective results from the previous monitor
    // mode. Report one final outcome without an intermediate idle event.
    for (auto command : {Once, Every, NextObjective}) {
        for (bool after_write : {false, true}) {
            trip = {};
            w = {};
            CHECK(run(Queue) == Queued && run(Waypoint) == Arrived);
            CHECK(run(command) == (command == Once ? OnceReady :
                                   command == Every ? EveryReady : ObjectiveReady));
            const auto armed = w.auto_mode;
            CHECK(armed && w.stops == 1);
            if (after_write) w.after_write = +[]{ w.loading = true; };
            else w.after_wait = +[]{ w.character = 0xD058819Fu; };
            if (command == NextObjective) {
                w.route = true;
                samples(5);
            } else {
                w.waypoint.x += 30;
                w.visit += 2;
                tick();
            }
            CHECK(!trip.mode && !w.auto_mode && !trip.returned && !w.stops);
            CHECK(w.reports == 1 && w.reported_mode == armed);
            CHECK(w.outcome == (after_write ? Unconfirmed : Changed));
            CHECK(w.writes == (after_write ? 2u : 1u));
            w.loading = false;
            w.character = 0x072B3FF4u;
            CHECK(run(UndoTrip) == NoReturn);
        }
    }
    // A missing elevation or mismatched deck consumes the one-shot watch.
    // Neither retires the player's earlier Return point or triggers a retry.
    for (float height : {0.f, 30.f}) {
        trip = {};
        w = {};
        CHECK(run(Waypoint) == Arrived && trip.previous.x == 20);
        CHECK(run(NextObjective) == ObjectiveReady);
        w.route = true;
        w.route_end.z = height;
        samples(5);
        CHECK(w.outcome == ObjectiveLevel && !trip.mode && w.writes == 1 && trip.previous.x == 20);
        w.route_end.z = 2;
        samples(6);
        CHECK(w.writes == 1 && run(Return) == Arrived && w.position.x == 20);
    }
    trip = {};
    w = {};
    w.pending = true;
    CHECK(run(NextObjective) == NoObjective && !trip.mode);
    w.pending = false;
    w.cutscene = true;
    CHECK(run(NextObjective) == NotReady && run(Objective) == NotReady);
    w.cutscene = false;
    for (auto visit : {0u, 3u}) {
        w.visit = visit;
        CHECK(run(NextObjective) == NoMapEvents && !trip.mode && !w.auto_mode);
    }
    w.visit = 2;
    CHECK(run(Every) == EveryReady && run(NextObjective) == StopFirst && trip.mode == 2);
    CHECK(run(Stop) == Stopped);
    CHECK(run(Queue) == Queued && run(Mark) == Saved);
    w.waypoint_reads = 0;
    CHECK(run(NextObjective) == ObjectiveReady && w.auto_mode == 3 && !w.requests);
    CHECK(run(MarkHome) == StopFirst && run(VisitStunt) == StopFirst && trip.mode == 3);
    CHECK(run(UndoTrip) == StopFirst && trip.mode == 3);
    CHECK(run(FirstLandmark) == StopFirst && trip.mode == 3);
    CHECK(run(Once) == StopFirst && run(NextObjective) == StopFirst && run(Next) == StopFirst);
    w.waypoint.x = 295;
    samples(5);
    CHECK(!w.requests && !w.waypoint_reads);
    w.route = true;
    samples(4);
    w.pending = true;
    samples(2);
    w.pending = false;
    samples(4);
    w.route_end.x++;
    samples(4);
    w.speed = 1.f;
    samples(5);
    w.speed = 0;
    samples(4);
    CHECK(trip.mode == 3 && !w.requests && !w.writes);
    samples(1);
    CHECK(w.outcome == Arrived && !trip.mode && !w.auto_mode && w.position.x == 176);
    CHECK(!w.waypoint_reads && trip.count == 1 && trip.pin.x == 20 && trip.stops[0].x == 100);
    w.route_end.x += 30;
    samples(6);
    CHECK(w.writes == 1 && run(Return) == Arrived && w.position.x == 20);
    CHECK(run(ReturnToStart) == AlreadyHere);

    // Route disappearance, reappearance and small adjustments are not a
    // new destination. An explicit Stop immediately retires the candidate.
    trip = {};
    w = {};
    w.route = true;
    CHECK(run(NextObjective) == ObjectiveReady);
    samples(5);
    w.route = false;
    samples(3);
    w.route = true;
    w.route_end.x += 14;
    samples(5);
    w.route_end.x += 20;
    samples(4);
    CHECK(!w.requests && trip.mode == 3 && run(Stop) == Stopped);
    samples(5);
    CHECK(!w.auto_mode && !w.writes);
    CHECK(run(NextObjective) == ObjectiveReady);
    w.route_end.x += 20;
    samples(5);
    CHECK(w.outcome == Arrived && w.position.x == 229 && w.writes == 1);

    for (void (*change)() : {+[]{ w.visit = 0; }, +[]{ w.visit = 3; }, +[]{ w.visit = 4; },
                              +[]{ w.camera = false; }, +[]{ w.cutscene = true; },
                              +[]{ w.switching = true; }, +[]{ w.playing = false; },
                              +[]{ w.foot = false; }, +[]{ w.player.id++; }, +[]{ w.loading = true; }}) {
        trip = {};
        w = {};
        CHECK(run(NextObjective) == ObjectiveReady);
        w.route = true;
        samples(4);
        change();
        tick();
        CHECK(!trip.mode && !w.auto_mode && !w.requests && !w.writes);
    }
    trip = {};
    w = {};
    CHECK(run(NextObjective) == ObjectiveReady);
    trip.tick(w.player, true);
    CHECK(!trip.mode && w.outcome == Expired);
    CHECK(run(NextObjective) == ObjectiveReady);
    w.clock = 120000;
    tick();
    CHECK(!trip.mode && w.outcome == Expired && !w.requests);

    // A move must still be authorized after the streaming yield.
    for (void (*change)() : {+[]{ w.route = false; }, +[]{ w.route_end.z++; },
                              +[]{ w.pending = true; }, +[]{ w.cutscene = true; },
                              +[]{ w.visit = 0; }, +[]{ w.speed = 1; }}) {
        trip = {};
        w = {};
        CHECK(run(NextObjective) == ObjectiveReady);
        w.route = true;
        w.after_wait = change;
        samples(5);
        CHECK(!trip.mode && w.outcome == Changed && w.requests == 1 && !w.writes);
    }
    trip = {};
    w = {};
    CHECK(run(NextObjective) == ObjectiveReady);
    w.route = true;
    w.clock = 118700; // Candidate settles 50 ms before the two-minute limit.
    samples(5);
    CHECK(!trip.mode && w.outcome == Expired && w.requests == 1 && !w.writes);
    for (bool uncertain : {false, true}) {
        trip = {};
        w = {};
        CHECK(run(NextObjective) == ObjectiveReady);
        w.route = true;
        w.ignore = uncertain;
        w.occupied = !uncertain;
        samples(5);
        CHECK(!trip.mode && !trip.returned && w.outcome == (uncertain ? Unconfirmed : NoLanding));
        const auto attempts = w.requests;
        w.ignore = w.occupied = false;
        w.route_end.x += 30;
        samples(6);
        CHECK(attempts && attempts == w.requests && !w.waypoint_reads && w.writes == unsigned(uncertain));
    }
    std::puts("PASS distant landmark scene ownership, interrupted loads and mandatory repeat checks");
    std::puts("PASS curb pins, occupant and obstacle checks above the verified floor");
    std::puts("PASS nearby pin collision sweeps, failed queries, moving obstacles and caller cancellation");
    std::puts("PASS objective elevation, missing height, bridge decks and streaming correction");
    std::puts("PASS objective GPS preview, controller discovery data, repeat pavement search and scene cleanup");
    std::puts("PASS one-shot next objective, stable GPS, stop, expiry, cutscenes and Return");
    std::puts("PASS routed objective, waypoint isolation, endpoint changes and safe landing");
    std::puts("PASS teleport review, grounding, interruptions, return and session pin");
    std::puts("PASS Home, Meetup and Stunt pins, replacement, floor checks and session reset");
    std::puts("PASS ten-trip undo, blocked retries, queue and Return isolation, identity reset");
    std::puts("PASS marker arming, map-close checks, expiry, queue order and disarm");
    std::puts("PASS jump run-up, facing, visited floor, repeat visits and independent personal pin");
    std::puts("PASS forward landing, facing changes and first departure across eight stops");
}
