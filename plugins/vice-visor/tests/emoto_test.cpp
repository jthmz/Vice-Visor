// Standalone C++17. No SDK, window or game. All operations use this mock.
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cwchar>
#include <initializer_list>
#include <limits>
#include <type_traits>

#define CHECK(x) do { if (!(x)) { \
    std::fprintf(stderr, "emoto_test.cpp line %d: %s\n", __LINE__, #x); \
    std::exit(EXIT_FAILURE); \
} } while (false)

namespace {
constexpr int FALSE = 0, TRUE = 1;
using Any = uint64_t;
struct Vehicle {
    uint64_t a = 0, b = 0;
    bool valid() const { return a || b; }
    bool operator==(Vehicle other) const { return a == other.a && b == other.b; }
    bool operator!=(Vehicle other) const { return a != other.a || b != other.b; }
};
using Ped = Vehicle;
constexpr Ped player{52, 1}, stranger{52, 2};
struct Vector3 { float x = 0, y = 0, z = 0, _w = 0; };
constexpr Vehicle ride{13, 42}, different{13, 43};
constexpr uint64_t light = 0x10D323D555AC74DBull, ultra = 0x502184DCCEADEC47ull;
constexpr float half_pi = 1.570796327f;
constexpr float nan_value = std::numeric_limits<float>::quiet_NaN();
struct World {
    int hour = 9, minute = 35, second = 23, clock_reads = 0;
    float rain = 0.f;
    uint64_t model = light, missing = 0;
    int exists = 0x101, vehicle = 0x101, dead = 0x100;
    int gameplay = 0x101, faded_in = 0x101, first_aim = 0x100, occluded = 0x100;
    int cinematic = 0x100, idle = 0x100, cockpit = 0x100, aiming = 0x100;
    int playing = 0x101, loading = 0x100, switching = 0x100, fading_in = 0x100, fading_out = 0x100;
    float system_step = .02f;
    int occlusion_queries = 0, model_queries = 0;
    int burnout = 0x100, water = 0x100, air = 0x100, wheels = 0x101, interior = 0;
    int hit = 0x101, ground_queries = 0, spin_queries = 0, interior_queries = 0;
    float ground = 4.52f;
    float expected_front = .63f, expected_rear = .63f;
    bool paired = false, miss_front = false;
    bool preview = false, curb = false;
    int preview_queries = 0;
    unsigned preview_slot = 0;
    bool center_probe = false, unloaded = false, flooded = false;
    int patch_interior = 0, floor_interior = 0;
    bool lane = false, outside = false, near_floor_unloaded = false;
    bool room_valid = false, room_ready = false, rear_only = false;
    int center_room = 0, upper_interior = 0;
    bool center_lane = false, front_upper = false;
    float step_front = 0.f, grade = 0.f;
    Vector3 normal{0, 0, 1};
    uint32_t ms = 100;
    float frame = .02f, speed = 10.f, fov = 65.f;
    Vector3 bike{10, 20, 5}, right{1, 0, 0}, forward{0, 1, 0}, up{0, 0, 1};
    Vector3 camera{10, 15, 6}, rot{};
    Vector3 rider{10, 15, 5};
} world;
struct TerrainStub {
    enum Fault { Clear, Disabled, OutOfRange, ShortPair, Miss, Tall, Tilt, Step, Flooded, Inside, Unknown };
    Fault fault = Clear;
    const wchar_t* env = L"";
    unsigned requests = 0, hits = 0, sent = 0;
    float predicted[18]{};
    float surface(float x, float y) const {
        return world.ground + .035f * (x - world.bike.x) + .03f * (y - world.bike.y);
    }
} terrain;
bool nativeExists(uint64_t id) { return id != world.missing; }
namespace visor {
struct StreetTires { static constexpr uint64_t sanchez = light, manchez = ultra; };
struct Controls { static constexpr uint64_t mobility_scooter = 0x3CBD42C50F146E14ull; };
struct PaintReport {
    static uint64_t model_key(Vehicle) { ++world.model_queries; return world.model; }
};
}
namespace ENTITY {
int DOES_ENTITY_EXIST(Vehicle) { return world.exists; }
int IS_ENTITY_A_VEHICLE(Vehicle) { return world.vehicle; }
int IS_ENTITY_DEAD(Vehicle) { return world.dead; }
int IS_ENTITY_OCCLUDED(Vehicle) { ++world.occlusion_queries; return world.occluded; }
int IS_ENTITY_IN_WATER(Vehicle v) { CHECK(v == ride); return world.water; }
int IS_ENTITY_IN_AIR(Vehicle v) { CHECK(v == ride); return world.air; }
int HAS_COLLISION_LOADED_AROUND_POSITION(Vector3 at) {
    return world.unloaded || (world.near_floor_unloaded && at.z < world.bike.z) ? 0x100 : 0x101;
}
float GET_ENTITY_SPEED(Vehicle) { return world.speed; }
Vector3 GET_ENTITY_COORDS(Vehicle v, int flag) {
    CHECK(flag == FALSE);
    return v == player ? world.rider : world.bike;
}
Vector3 GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(Vehicle who, Vector3 local) {
    auto p = who == player ? world.rider : world.bike;
    auto add = [&](Vector3 axis, float distance) {
        p.x += axis.x * distance;
        p.y += axis.y * distance;
        p.z += axis.z * distance;
    };
    add(world.right, local.x);
    add(world.forward, local.y);
    add(world.up, local.z);
    return p;
}
}
namespace CAM {
int IS_GAMEPLAY_CAM_RENDERING() { return world.gameplay; }
int IS_CINEMATIC_CAM_RENDERING() { return world.cinematic; }
int IS_CINEMATIC_IDLE_CAM_RENDERING() { return world.idle; }
int IS_CINEMATIC_FIRST_PERSON_VEHICLE_INTERIOR_CAM_RENDERING() { return world.cockpit; }
int IS_AIM_CAM_ACTIVE() { return world.aiming; }
int IS_SCREEN_FADED_IN() { return world.faded_in; }
int IS_SCREEN_FADING_IN() { return world.fading_in; }
int IS_SCREEN_FADING_OUT() { return world.fading_out; }
int IS_FIRST_PERSON_AIM_CAM_ACTIVE() { return world.first_aim; }
Vector3 GET_FINAL_RENDERED_CAM_COORD() { return world.camera; }
Vector3 GET_FINAL_RENDERED_CAM_ROT(int order) { CHECK(order == 2); return world.rot; }
float GET_FINAL_RENDERED_CAM_FOV() { return world.fov; }
}
namespace PLAYER {
int IS_PLAYER_PLAYING(int id) { CHECK(id == 0); return world.playing; }
}
namespace STREAMING {
int IS_PLAYER_SWITCH_IN_PROGRESS() { return world.switching; }
}
namespace DLC {
int GET_IS_LOADING_SCREEN_ACTIVE() { return world.loading; }
}
namespace CLOCK {
int GET_CLOCK_HOURS() { ++world.clock_reads; return world.hour; }
int GET_CLOCK_MINUTES() { return world.minute; }
int GET_CLOCK_SECONDS() { return world.second; }
}
namespace MISC {
float GET_RAIN_LEVEL() { return world.rain; }
float GET_FRAME_TIME() { return world.frame; }
float GET_SYSTEM_TIME_STEP() { return world.system_step; }
int GET_GAME_TIMER() { return static_cast<int>(world.ms); }
int GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD(Vector3 p, Any height, Any normal) {
    if (terrain.requests && p.x != world.bike.x) {
        CHECK(height && normal && (height % 16) == 0 && (normal % 16) == 0);
        const unsigned wheel = terrain.hits++ % 6;
        const auto* expected = terrain.predicted + 3 * wheel;
        CHECK(p.x == expected[0] && p.y == expected[1] && p.z > expected[2]);
        auto& z = *reinterpret_cast<float*>(height);
        z = terrain.surface(p.x, p.y);
        auto* n = reinterpret_cast<float*>(normal);
        n[0] = -.035f; n[1] = -.03f; n[2] = .999f;
        if (wheel == 5) {
            if (terrain.fault == TerrainStub::Miss) return 0x100;
            if (terrain.fault == TerrainStub::Tall) z += .7f;
            if (terrain.fault == TerrainStub::Tilt) n[2] = .6f;
            if (terrain.fault == TerrainStub::Step) z -= .35f;
        }
        return 0x101;
    }
    if (world.preview) {
        CHECK(p.x == world.bike.x && p.z == world.bike.z);
        ++world.preview_queries;
    } else if (world.paired) {
        const float offset = world.center_probe && p.y == world.bike.y ? 0.f :
            p.y > world.bike.y ? world.expected_front : -world.expected_rear;
        CHECK(p.x == world.bike.x && std::abs(p.y - world.bike.y - world.forward.y * offset) < .00001f &&
              std::abs(p.z - world.bike.z - world.forward.z * offset) < .00001f);
    } else CHECK(p.x == world.bike.x && p.y == world.bike.y && p.z == world.bike.z);
    CHECK(height && normal && (height % 16) == 0 && (normal % 16) == 0);
    if (!world.preview) ++world.ground_queries;
    if (world.miss_front && p.y > world.bike.y) return 0;
    *reinterpret_cast<float*>(height) = world.ground + world.grade * (p.y - world.bike.y)
        + (p.y > world.bike.y ? world.step_front : 0.f);
    if (world.curb)
        *reinterpret_cast<float*>(height) = world.bike.z -
            (p.y > world.bike.y ? 1.020f : p.y < world.bike.y ? 1.127f : .975f);
    auto* n = reinterpret_cast<float*>(normal);
    n[0] = world.normal.x;
    n[1] = world.normal.y;
    n[2] = world.normal.z;
    return world.hit;
}
}
namespace INTERIOR {
int GET_INTERIOR_FROM_ENTITY(Vehicle v) { CHECK(v == ride); ++world.interior_queries; return world.interior; }
int GET_INTERIOR_AT_COORDS(Vector3 p) {
    if (p.y == world.bike.y && world.center_room) return world.center_room;
    if (world.rear_only && p.y >= world.bike.y) return 0;
    return world.patch_interior;
}
int GET_INTERIOR_FROM_COLLISION(Vector3 p) {
    if (terrain.fault == TerrainStub::Inside && p.x != world.bike.x) return 12;
    if (world.front_upper && p.y > world.bike.y && p.z >= world.bike.z) return 43;
    return p.z >= world.bike.z ? world.upper_interior : world.floor_interior;
}
int IS_VALID_INTERIOR(int room) {
    CHECK(room > 0 && world.missing != 0xA6086093FE83E4CEull);
    return world.room_valid ? 0x101 : 0x100;
}
int IS_INTERIOR_READY(int room) {
    CHECK(room > 0 && world.missing != 0x2BA240376BEA9F2Dull);
    return world.room_ready ? 0x101 : 0x100;
}
int IS_COLLISION_MARKED_OUTSIDE(Vector3) {
    CHECK(world.missing != 0xAE81DA4D0D6EC694ull);
    return world.outside ? 0x101 : 0x100;
}
}
namespace PATHFIND {
int IS_POINT_ON_ROAD(Vector3 at, Vehicle v) {
    CHECK(!v.valid() && world.missing != 0x03AC94F6EDA40B54ull);
    // During placement no runner has been bound. Check both Ultra footprints
    // and each dedicated footprint independently of any live fitted probes.
    if (world.preview) {
        const float dy = at.y - world.bike.y;
        const auto near = [dy](float position) { return std::abs(dy - position) < .001f; };
        CHECK(at.x == world.bike.x && (near(0.f) ||
            (world.preview_slot == 4 ? near(.772f) || near(-.715f) :
            world.preview_slot == 5 ? near(.660f) || near(-.640f) :
            near(.63f) || near(-.63f) || (world.preview_slot == 2 && (near(.700f) || near(-.680f))))));
    } else CHECK(at.x == world.bike.x && at.y - world.bike.y <= world.expected_front + .001f &&
          world.bike.y - at.y <= world.expected_rear + .001f);
    return world.lane || (world.center_lane && at.y == world.bike.y) ? 0x101 : 0x100;
}
}
namespace WATER {
int GET_WATER_HEIGHT_NO_WAVES(Vector3 p, Any height) {
    CHECK(height && (height % 16) == 0 && world.missing != 0x5D9D3FC0230C96F5ull);
    *reinterpret_cast<float*>(height) = world.ground + .2f;
    if (terrain.fault == TerrainStub::Flooded && p.x != world.bike.x) return 0x101;
    return world.flooded && p.y == world.bike.y ? 0x101 : 0x100;
}
}

#include "../emoto.hpp"

// Session-only mocks, deliberately unavailable to the tracker above.
// Independent of the runtime's selector, so a swapped slot fails the mock.
constexpr bool expects_manchez(unsigned slot) { return slot == 2 || slot == 4 || slot == 5; }

struct Request {
    uint32_t id, op;
    uint64_t value;
    uint32_t flags, reserved;
};
constexpr Request spawn{7, 53, light, 1, 0}, stock{8, 54, 0, 0, 0};
struct Lab {
    Ped actor = player, driver{};
    Vehicle result = ride, mounted{}, entering{};
    bool owned = true, blocked_on_restore = false, refuse_seat = false;
    int seat_calls = 0;
    int alpha_at_seat = -1, alpha_at_wait = -1;
    bool reset_at_seat = false, reset_at_wait = false;
    bool delay_seat = false, lose_owner = false, stall_seat = false;
    void (*during_wait)() = nullptr;
    void (*during_pose)() = nullptr;
    bool foot = true, dying = false, seat_free = true, focused = true;
    bool entry_pending = false;
    Vector3 placed{};
    unsigned motion_logs = 0;
    bool telemetry = false;
    unsigned ground_logs = 0;
    char last_ground[256]{};
    unsigned pose_logs = 0, passenger_logs = 0;
    char last_pose[200]{};
    bool switch_on_create = false, visible = true, allow_restore = true, allow_hide = true;
    int creates = 0, passengers = 0, create_code = 1, hides = 0, restores = 0;
    bool script_only = false;
    bool rider_visible = true, hide_with_alpha = false, opacity_accepted = true;
    bool reset_accepted = true;
    int alpha = 0, normal_alpha = 0, fades = 0, resets = 0, full_opacity = 0;
    unsigned calls[6]{};
    bool chain_opt_in = false, chain_supported = false, chain_pending = false;
    bool replay = false, test_snap = false;
    unsigned chain_pulses = 0, chain_events = 0, chain_reads = 0;
    float vertical_mps = 0.f;
    unsigned suppressed = 0, photo_calls = 0;
    float brake = 0.f, handbrake = 0.f, pool_brightness = 0.f, rear_brightness = 0.f;
    unsigned pad_reads = 0, pulses = 0, pulse_before = 0, pools = 0, reflections = 0;
    uint32_t photo_answer = 0;
    uint32_t pause_edge_ms = 0;
    uint32_t mask_answer = 0;
    bool registration_pending = false;
    unsigned registrations = 0, receipt_answer = 0;
    bool masked_at_pose = false;
    uint32_t answers[6]{1, 1, 1, 1, 1, 1};
    uint32_t expected_bike = 1;
    uint32_t axles = 0;
    int fit_queries = 0;
    float travelled = 0.f;
    emoto::SampleV2 sample{};
    emoto::SampleV3 road{};
    emoto::SampleV5 lit{};
    unsigned extended_samples = 0;
} lab;
int wait_count = 0, visible_after = -1, driver_after = -1;
void logLine(const char* s) {
    CHECK(s && *s);
    if (std::strstr(s, "snapped, use Repair")) ++lab.chain_events;
    if (std::strstr(s, "E-Moto / mounted ground")) {
        ++lab.ground_logs;
        std::snprintf(lab.last_ground, sizeof(lab.last_ground), "%s", s);
    }
    if (std::strstr(s, "spawn 7 / passenger aboard, suspending replacement")) ++lab.passenger_logs;
    if (std::strstr(s, "E-Moto / mounted pose")) {
        ++lab.pose_logs;
        std::snprintf(lab.last_pose, sizeof(lab.last_pose), "%s", s);
    }
    if (std::strstr(s, "rider moving")) {
        const char* labels[] = {"", "Light Bee X", "Ultra Bee", "Volta 72", "Ember MX", "XE Pro R"};
        CHECK(lab.expected_bike >= 1 && lab.expected_bike <= 5);
        CHECK(std::strstr(s, labels[lab.expected_bike]) && std::strstr(s, "spawn 7"));
        ++lab.motion_logs;
    }
}
uint64_t GetTickCount64() { return world.ms; }
void scriptWait(int ms) {
    CHECK(ms == 0 && ++wait_count <= 12);
    if (lab.during_wait) lab.during_wait();
    if (lab.seat_calls) {
        lab.alpha_at_wait = lab.alpha;
        if (lab.reset_at_wait) lab.alpha = lab.normal_alpha;
        if (lab.delay_seat) {
            lab.foot = false;
            lab.driver = player;
            lab.mounted = ride;
        }
        if (lab.lose_owner) lab.owned = false;
        if (lab.stall_seat) world.ms += 121;
    }
    if (wait_count == visible_after) lab.visible = true;
    if (wait_count == driver_after) lab.driver = stranger;
}
using DWORD = uint32_t;
DWORD GetEnvironmentVariableW(const wchar_t* name, wchar_t* out, DWORD cap) {
    if ((std::wcscmp(name, L"VICE_VISOR_CHAIN_BREAK") == 0 && lab.chain_opt_in) ||
        (std::wcscmp(name, L"VICE_VISOR_RIDE_REPLAY") == 0 && lab.replay)) {
        CHECK(out && cap == 2);
        out[0] = L'1';
        return 1;
    }
    if (std::wcscmp(name, L"VICE_VISOR_LINEUP") == 0) {
        CHECK(out && cap == 2);
        out[0] = terrain.env[0];
        return static_cast<DWORD>(std::wcslen(terrain.env));
    }
    if (!lab.telemetry || std::wcscmp(name, L"VODKA_RIDE_TELEMETRY") != 0) return 0;
    CHECK(out && cap >= 2);
    out[0] = L'1';
    out[1] = 0;
    return 1;
}
int GetForegroundWindow() { return 1; }
DWORD GetCurrentProcessId() { return 111; }
DWORD GetWindowThreadProcessId(int window, DWORD* result) {
    CHECK(window == 1);
    *result = lab.focused ? GetCurrentProcessId() : 112;
    return 1;
}
Ped local_player() { return lab.actor; }
bool same_spawn(Ped p, Vehicle v, uint64_t model, bool allow_driver, Vehicle entering = {}) {
    CHECK(p == player && v == ride && model == world.model);
    CHECK(!entering.valid() || (allow_driver && entering == lab.entering));
    return lab.owned && !lab.passengers && (lab.driver.valid() ? allow_driver && lab.driver == p :
        lab.seat_free || (allow_driver && entering == v));
}
template<class CheckVehicle>
int create_checked(const Request& r, Ped p, Vehicle* out, void*, CheckVehicle check, bool near_rider, Vector3 aim) {
    CHECK(lab.calls[0] && r.id == 7 && r.op == 1 && r.value == world.model);
    CHECK(!r.flags && !r.reserved && p == player && near_rider);
    world.preview_slot = lab.expected_bike;
    world.preview = true;
    if (aim.x != 0.f || aim.y != 0.f) {
        world.bike = {world.rider.x + aim.x * 5.f, world.rider.y + aim.y * 5.f, world.rider.z};
    }
    lab.placed = world.bike;
    const bool allowed = check(lab.placed);
    world.preview = false;
    if (!allowed) return 68;
    ++lab.creates;
    *out = lab.result;
    if (lab.switch_on_create) lab.actor = stranger;
    return lab.create_code;
}
namespace ENTITY {
int IS_ENTITY_VISIBLE(Vehicle v) {
    CHECK(v == ride);
    return lab.visible && !lab.script_only ? 0x180 : 0x100;
}
int IS_ENTITY_VISIBLE_TO_SCRIPT(Vehicle v) {
    if (v == player) return lab.rider_visible;
    CHECK(v == ride);
    return lab.script_only && lab.visible;
}
int GET_ENTITY_ALPHA(Vehicle v) { CHECK(v == ride); return lab.alpha; }
void SET_ENTITY_ALPHA(Vehicle v, int n, int skin) {
    CHECK(v == ride && world.model == (expects_manchez(lab.expected_bike) ? ultra : light) && skin == FALSE);
    if (n == 255) {
        CHECK(lab.fades && lab.resets && (lab.alpha == 0 || lab.alpha == 1));
        ++lab.full_opacity;
        if (lab.allow_restore) lab.alpha = 255;
        return;
    }
    const bool pending = lab.entry_pending && !lab.entering.valid() && !lab.driver.valid() &&
        lab.owned && lab.seat_free && !lab.passengers && lab.hides && lab.restores && lab.suppressed;
    const bool verified_empty = lab.expected_bike <= 2 && lab.foot && !lab.driver.valid() &&
        !lab.mounted.valid() && lab.owned && lab.seat_free && !lab.passengers && lab.hides &&
        lab.restores && lab.suppressed >= 2 && lab.mask_answer == 1 && lab.rider_visible;
    CHECK(n == 1 && lab.visible && (lab.driver == player || lab.entering == ride ||
          lab.mounted == ride || lab.fades > 0 || pending || verified_empty));
    CHECK(lab.answers[lab.driver == player && !lab.foot && lab.mounted == ride ? 3 : 2] == 2);
    ++lab.fades;
    if (lab.opacity_accepted) lab.alpha = n;
    if (lab.hide_with_alpha) lab.rider_visible = false;
}
void RESET_ENTITY_ALPHA(Vehicle v) {
    CHECK(v == ride && lab.fades > 0 && world.model == (expects_manchez(lab.expected_bike) ? ultra : light));
    ++lab.resets;
    if (lab.allow_restore && lab.reset_accepted) {
        lab.alpha = lab.normal_alpha;
        if (lab.hide_with_alpha) lab.rider_visible = true;
    }
}
void SET_ENTITY_VISIBLE(Vehicle v, int state) {
    CHECK(v == ride && world.exists == 0x101 && world.vehicle == 0x101);
    CHECK(world.model == (expects_manchez(lab.expected_bike) ? ultra : light));
    if (state == TRUE) {
        CHECK(lab.hides > 0);
        ++lab.restores;
        if (lab.allow_restore) lab.visible = true;
        if (lab.blocked_on_restore) lab.driver = stranger;
    } else {
        CHECK(state == FALSE && lab.visible && lab.foot && !lab.entering.valid() &&
              !lab.driver.valid() && !lab.passengers && lab.seat_free && !lab.mounted.valid());
        ++lab.hides;
        if (lab.allow_hide) lab.visible = false;
    }
}
}
namespace PED {
void SET_PED_INTO_VEHICLE(Ped p, Vehicle v, int seat) {
    CHECK(p == player && v == ride && seat == -1 && lab.visible);
    CHECK(lab.foot && lab.owned && lab.seat_free && !lab.driver.valid() && !lab.passengers);
    ++lab.seat_calls;
    lab.alpha_at_seat = lab.alpha;
    if (lab.reset_at_seat) lab.alpha = lab.normal_alpha;
    if (lab.refuse_seat || lab.delay_seat) return;
    lab.foot = false;
    lab.mounted = v;
    lab.driver = p;
}
int IS_PED_ON_FOOT(Ped p) { CHECK(p == player); return lab.foot ? 0x101 : 0x100; }
int IS_PED_GETTING_INTO_A_VEHICLE(Ped p) {
    CHECK(p == player);
    return lab.entry_pending || lab.entering.valid() ? 0x101 : 0x100;
}
Vehicle GET_VEHICLE_PED_IS_ENTERING(Ped p, int flag) { CHECK(p == player && !flag); return lab.entering; }
int IS_PED_DEAD_OR_DYING(Ped p, int) { CHECK(p == player); return lab.dying ? 0x101 : 0x100; }
Vehicle GET_VEHICLE_PED_IS_USING(Ped p, int) { CHECK(p == player); return lab.mounted; }
}
namespace VEHICLE {
int IS_VEHICLE_IN_BURNOUT(Vehicle v) {
    CHECK(v == ride && lab.driver == player);
    ++world.spin_queries;
    return world.burnout;
}
int IS_VEHICLE_ON_ALL_WHEELS(Vehicle v) { CHECK(v == ride); return world.wheels; }
Ped GET_PED_IN_VEHICLE_SEAT(Vehicle v, int seat) {
    CHECK(v == ride && seat == -1);
    return lab.driver;
}
int IS_VEHICLE_SEAT_FREE(Vehicle v, int seat) {
    CHECK(v == ride && seat == -1);
    return lab.seat_free ? 0x101 : 0x100;
}
int GET_VEHICLE_NUMBER_OF_PASSENGERS(Vehicle v) { CHECK(v == ride); return lab.passengers; }
}

namespace PAD {
float GET_CONTROL_NORMAL(int group, uint32_t input) {
    CHECK(world.missing != 0xACD84A9C13C36472ull && group == 0);
    CHECK(lab.expected_bike <= 2 && !lab.foot && lab.mounted == ride && lab.driver == player);
    CHECK(input == 0x6E1F639Bu || input == 0x65D24C98u);
    ++lab.pad_reads;
    return input == 0x6E1F639Bu ? lab.brake : lab.handbrake;
}
}

namespace GRAPHICS {
void DRAW_LIGHT_WITH_RANGE(Vector3 v, int r, int g, int b, float radius, float brightness) {
    CHECK(world.missing != 0xF206D80B2D261FB3ull);
    if (r == 207 || r == 255) {
        CHECK(lab.expected_bike <= 2 && lab.driver == player && !lab.foot && lab.mounted == ride);
        CHECK(lab.focused && lab.rider_visible && lab.answers[3] == 2 && lab.suppressed);
        CHECK(!world.interior && !(world.water & 0xff) && !(world.air & 0xff) && (world.wheels & 0xff));
        CHECK(brightness > 0.f && brightness <= 1.f);
        const float forward = r == 207 ? 2.55f : -1.03f, up = r == 207 ? .10f : .14f;
        CHECK(std::abs(v.x - world.bike.x - forward * world.forward.x - up * world.up.x) < .001f);
        CHECK(std::abs(v.y - world.bike.y - forward * world.forward.y - up * world.up.y) < .001f);
        CHECK(std::abs(v.z - world.bike.z - forward * world.forward.z - up * world.up.z) < .001f);
        if (r == 207) {
            CHECK(g == 229 && b == 255 && radius == 2.35f);
            lab.pool_brightness = brightness;
            ++lab.pools;
        } else {
            CHECK(g == 26 && b == 12 && radius == 1.08f);
            CHECK(lab.pulses && lab.pulse_before + 1 == lab.calls[3]);
            lab.rear_brightness = brightness;
            ++lab.reflections;
        }
        return;
    }
    const float side = lab.calls[2] % 2 == 0 ? -.347f : .347f;
    const auto nozzle = ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(ride, {side, -.825f, .145f});
    CHECK(std::abs(v.x - nozzle.x) < .001f && std::abs(v.y - nozzle.y) < .001f);
    CHECK(std::abs(v.z - nozzle.z) < .001f && r == 87 && g == 192 && b == 255);
    CHECK(radius > 0.f && brightness > 0.f && brightness <= 1.f);
    ++lab.calls[2];
}
}

namespace vh {
template<class T> T invoke(uint64_t hash, Vehicle bike, int relative) {
    CHECK(hash == 0x95BE623A0D24F67Eull && nativeExists(hash) && bike == ride && !relative);
    CHECK(lab.expected_bike == 4 && lab.chain_opt_in && lab.driver == player && !lab.foot);
    ++lab.chain_reads;
    return T{0.f, 0.f, lab.vertical_mps};
}
}
#include "../emoto_session.hpp"
#include "../scooter_jets.hpp"

void rocket_pods() {
    world = {};
    lab = {};
    lab.driver = player;
    emoto::ScooterJets jets;
    static float delivered, wings, burner, mount_y, eye_y;
    const auto v1 = [](const emoto::Sample* pose, uint32_t bytes, float power) -> uint32_t {
        if (!pose) {
            CHECK(!bytes && power == 0.f);
            ++lab.calls[0];
            return 0;
        }
        CHECK(bytes == 112 && pose->bike[2] == 5.f && pose->speed_mps == world.speed);
        CHECK(power >= 0.f && power <= 1.f);
        delivered = power;
        mount_y = pose->bike[1];
        eye_y = pose->camera[1];
        wings = pose->steer_rad;
        burner = pose->travel_m;
        CHECK(wings >= 0.f && wings <= 1.f && burner >= 0.f && burner <= 1.f);
        ++lab.calls[1];
        return lab.answers[1];
    };
    const emoto::ScooterJets::Renderer receive{v1, nullptr};
    world.model = visor::Controls::mobility_scooter ^ (1ull << 32);
    jets.tick(receive, ride, 1.f, 50);
    CHECK(!lab.calls[1] && !lab.calls[2]);
    world.model = visor::Controls::mobility_scooter;
    jets.tick({}, ride, 1.f, 100);
    jets.tick(receive, ride, 0.f, 150);
    CHECK(lab.calls[1] == 1 && !lab.calls[2] && !wings && !burner);
    world.air = 0x101;
    world.speed = 245.f; // Jet telemetry follows F9 beyond the old 220 m/s guard.
    jets.tick(receive, ride, 1.f, 200, false, .625f, .75f);
    CHECK(wings == .625f && burner == .75f);
    CHECK(lab.calls[1] == 2 && lab.calls[2] == 2 && !world.ground_queries);
    world.speed = 1001.f;
    jets.tick(receive, ride, 1.f, 225);
    CHECK(lab.calls[0] == 1 && lab.calls[1] == 2 && lab.calls[2] == 2);
    world.speed = 10.f;
    lab.driver = stranger;
    jets.tick(receive, ride, 1.f, 250);
    lab.driver = player;
    jets.tick(receive, ride, nan_value, 300);
    lab.visible = false;
    jets.tick(receive, ride, 1.f, 400);
    CHECK(lab.calls[0] == 1 && lab.calls[1] == 2 && lab.calls[2] == 2);
    lab.visible = true;
    lab.answers[1] = 0;
    jets.tick(receive, ride, 1.f, 450);
    CHECK(lab.calls[1] == 3 && lab.calls[2] == 2);
    jets.tick(receive, {}, 0.f, 500);
    world.missing = 0xF206D80B2D261FB3ull;
    lab.answers[1] = 1;
    jets.tick(receive, ride, .65f, 550, false, nan_value, nan_value);
    CHECK(!wings && !burner && delivered > 0.f);
    jets.tick(receive, {}, 0.f, 600);
    CHECK(lab.calls[0] == 2 && lab.calls[1] == 4 && lab.calls[2] == 2);
    CHECK(!lab.hides && !lab.fades);

    // A 150 m/s orbit at 40 Hz. Each final lens observes the previous
    // chassis. Losing a sample or changing rides discards that history.
    world.speed = 150.f;
    jets.tick(receive, ride, 0.f, 625);
    CHECK(mount_y == 20.f);
    world.bike.y += 3.75f;
    jets.tick(receive, ride, .75f, 650, false, .8f);
    CHECK(mount_y == 20.f && wings == .8f);
    jets.tick(receive, ride, .75f, 650, false, .9f);
    CHECK(mount_y == 20.f && wings == .9f); // same frame, fresh hinge only
    world.camera.y += 3.75f;
    world.bike.y += 3.75f;
    jets.tick(receive, ride, .75f, 675, false, 1.f);
    CHECK(mount_y == 23.75f && eye_y == 18.75f && wings == 1.f);
    lab.focused = false;
    jets.tick(receive, ride, 0.f, 680, false, 1.f);
    CHECK(jets.visible() && mount_y == 27.5f && wings == 1.f);
    lab.focused = true;
    world.bike.y += 1.f;
    jets.tick(receive, ride, 0.f, 690, false, 1.f);
    CHECK(mount_y == 27.5f && wings == 1.f); // V1 still pairs the previous body
    jets.tick(receive, {}, 0.f, 695);
    world.frame = .04f;
    world.camera.y = 33.5f; // coming toward the lens at 150 m/s
    jets.tick(receive, ride, 0.f, 705);
    world.bike.y = 34.5f; // 6 m actual travel in a 16 ms wall tick
    jets.tick(receive, ride, .5f, 721);
    CHECK(jets.visible() && mount_y == 28.5f && eye_y == 33.5f);
    world.bike.y += 40.f;
    jets.tick(receive, ride, .5f, 736);
    CHECK(mount_y == 74.5f); // teleport breaks the pair
    jets.tick(receive, {}, 0.f, 740);
    world.frame = .02f;
    world.bike.y = 20.f;
    world.camera.y = 15.f;
    world.speed = 10.f;

    // Same elapsed time at different tick rates, including duplicate ticks.
    auto ignition = [&](uint64_t start, unsigned dt) {
        jets.tick(receive, ride, 0.f, start);
        CHECK(delivered == 0.f);
        for (unsigned t = dt; t <= 100; t += dt)
            jets.tick(receive, ride, 1.f, start + t);
        const float hot = delivered;
        CHECK(hot > .8f && hot < .95f);
        jets.tick(receive, ride, 0.f, start + 100);
        CHECK(delivered == hot);
        jets.tick(receive, ride, 0.f, start + 125);
        CHECK(delivered > 0.f && delivered < hot);
        jets.tick(receive, ride, 1.f, start + 300);
        CHECK(delivered > 0.f && delivered < .4f);
        jets.tick(receive, {}, 0.f, start + 325);
        return hot;
    };
    const float fast = ignition(700, 10);
    const float slow = ignition(1100, 50);
    CHECK(std::abs(fast - slow) < .00001f);

    // A chassis occlusion flag can flip on a curb. Keep submitting real
    // poses for depth testing, even when the rider is thrown clear.
    world = {};
    lab = {};
    lab.driver = player;
    world.model = visor::Controls::mobility_scooter;
    world.occluded = 0x101;
    jets.tick(receive, ride, 1.f, 1500);
    CHECK(delivered > 0.f && lab.calls[1] == 1 && lab.calls[2] == 2);
    lab.driver = {};
    world.right = {-1.f, 0.f, 0.f};
    world.up = {0.f, 0.f, -1.f};
    jets.tick(receive, ride, 1.f, 1516, true, 1.f, 1.f);
    CHECK(!wings && !burner);
    CHECK(jets.visible() && !delivered && lab.calls[1] == 2 && lab.calls[2] == 2);
    world.speed = 0.f;
    jets.tick(receive, ride, 0.f, 1532, true);
    CHECK(jets.visible() && !delivered && lab.calls[1] == 3 && lab.calls[2] == 2);
    lab.visible = false;
    jets.tick(receive, ride, 0.f, 1548, true);
    CHECK(!jets.visible() && lab.calls[0] == 1);
    lab.visible = true;
    jets.tick(receive, ride, 0.f, 1564, true);
    jets.tick(receive, {}, 0.f, 1580, true);
    CHECK(!jets.visible() && lab.calls[0] == 2 && lab.calls[1] == 4);
}

void rocket_focus() {
    world = {};
    lab = {};
    lab.driver = player;
    world.model = visor::Controls::mobility_scooter;
    world.air = 0x101;
    emoto::ScooterJets jets;
    const auto current = [](const emoto::Sample* pose, uint32_t bytes, float power) -> uint32_t {
        if (!pose) {
            CHECK(!bytes && !power);
            ++lab.calls[0];
            return 0;
        }
        CHECK(bytes == sizeof(*pose) && !power && !pose->travel_m);
        CHECK(pose->bike[1] == world.bike.y && pose->camera[1] == world.camera.y);
        lab.sample.pose = *pose;
        ++lab.calls[1];
        return 1;
    };
    const emoto::ScooterJets::Renderer renderer{nullptr, current};
    const auto tick = [&](bool parked = false) {
        world.ms += 25;
        world.bike.y += .25f;
        world.camera.y += .25f;
        jets.tick(renderer, ride, 0.f, world.ms, parked, .875f);
    };
    tick();
    lab.focused = false;
    for (int i = 0; i < 12; ++i) tick(); // longer than the renderer's pose lifetime
    CHECK(jets.visible() && lab.sample.pose.steer_rad == .875f);
    CHECK(!lab.calls[0] && lab.calls[1] == 13 && !lab.calls[2]);
    lab.focused = true;
    tick();
    CHECK(jets.visible() && !lab.calls[0] && lab.calls[1] == 14);

    // Actual interruptions still clear immediately and the very next
    // valid frame can reacquire the live body, even in the background.
    lab.focused = false;
    for (unsigned i = 0; i < 6; ++i) {
        switch (i) {
        case 0: world.frame = 0.f; break;
        case 1: world.gameplay = 0x100; break;
        case 2: world.faded_in = 0x100; break;
        case 3: world.first_aim = 0x101; break;
        case 4: lab.driver = stranger; break;
        case 5: world.dead = 0x101; break;
        }
        tick();
        CHECK(!jets.visible() && lab.calls[0] == i + 1);
        world.frame = .025f;
        world.gameplay = world.faded_in = 0x101;
        world.first_aim = world.dead = 0x100;
        lab.driver = player;
        tick();
        CHECK(jets.visible() && lab.sample.pose.steer_rad == .875f);
    }
    lab.driver = {};
    tick(true);
    CHECK(jets.visible() && !lab.sample.pose.steer_rad && !lab.calls[2]);
    jets.tick(renderer, {}, 0.f, world.ms);
    CHECK(!jets.visible() && lab.calls[0] == 7);
}

void rocket_current_chassis() {
    world = {};
    lab = {};
    lab.driver = player;
    world.model = visor::Controls::mobility_scooter;
    world.speed = 150.f;
    world.frame = .025f;
    emoto::ScooterJets jets;
    const auto legacy = [](const emoto::Sample*, uint32_t, float) -> uint32_t {
        ++lab.calls[3];
        return 1;
    };
    const auto current = [](const emoto::Sample* pose, uint32_t bytes, float power) -> uint32_t {
        if (!pose) {
            CHECK(!bytes && !power);
            ++lab.calls[0];
            return 0;
        }
        CHECK(bytes == 112 && pose->speed_mps == world.speed);
        CHECK(power >= 0.f && power <= 1.f);
        lab.sample.pose = *pose;
        ++lab.calls[1];
        return lab.answers[1];
    };
    const emoto::ScooterJets::Renderer renderer{legacy, current};
    const auto& pose = lab.sample.pose;
    jets.tick(renderer, ride, 0.f, 100);
    CHECK(jets.visible() && pose.bike[1] == 20.f);

    // At 150 m/s a single tick brings the scooter within 1.6 m of the
    // previous look-back lens. V2 passes the current pose and untouched
    // final camera, including the chassis turn and the old lens rotation.
    world.camera.y = 24.75f;
    world.rot.z = 2.f * half_pi;
    world.bike.y += 3.75f;
    world.right = {0.f, -1.f, 0.f};
    world.forward = {1.f, 0.f, 0.f};
    jets.tick(renderer, ride, 1.f, 125, false, .8f, .75f);
    CHECK(jets.visible() && pose.bike[1] == 23.75f && pose.camera[1] == 24.75f);
    CHECK(pose.forward[0] == 1.f && pose.right[1] == -1.f && pose.up[2] == 1.f);
    CHECK(pose.camera_forward[1] < -.999f && pose.fov_deg == world.fov);
    CHECK(pose.steer_rad == .8f && pose.travel_m == .75f && lab.calls[2] == 2);
    jets.tick(renderer, ride, 1.f, 125, false, 1.f, 1.f);
    CHECK(pose.bike[1] == 23.75f && pose.steer_rad == 1.f && lab.calls[1] == 3);

    world.camera = {5.f, 23.75f, 6.f};
    world.rot.z = -half_pi;
    world.bike.x += 3.75f;
    jets.tick(renderer, ride, 1.f, 150, false, 1.f, 1.f);
    CHECK(pose.bike[0] == 13.75f && pose.camera[0] == 5.f && pose.camera_forward[0] > .999f);
    CHECK(lab.calls[2] == 6);
    jets.tick(renderer, {}, 0.f, 175);
    CHECK(!jets.visible() && lab.calls[0] == 1 && lab.calls[1] == 4 && !lab.calls[3]);

    // A rejected V2 submission must never be retried as a V1 pose.
    lab.answers[1] = 0;
    jets.tick(renderer, ride, 1.f, 200);
    CHECK(!jets.visible() && lab.calls[1] == 5 && !lab.calls[3] && lab.calls[2] == 6);
}

void fan_deck_calibration() {
    world = {};
    lab = {};
    emoto::FanDeck deck;
    const auto receive = [](const emoto::SampleV2* pose, uint32_t bytes) -> uint32_t {
        if (!pose) {
            CHECK(!bytes);
            ++lab.calls[0];
            return 1;
        }
        CHECK(bytes == 124 && std::abs(pose->floor_m + .48f) < .001f);
        CHECK(pose->pose.bike[2] == 5.f && pose->pose.fov_deg == 65.f);
        CHECK(pose->pose.right[0] == 1.f && pose->pose.camera_forward[1] == 1.f);
        ++lab.calls[1];
        return 1;
    };
    deck.tick(nullptr, ride, 1);
    deck.tick(receive, ride, 10); // moving too quickly for initial calibration
    world.speed = 0.f;
    world.air = 0x101;
    deck.tick(receive, ride, 100);
    CHECK(!world.ground_queries && !lab.calls[1]);
    world.air = 0;
    world.ground = 4.35f;
    deck.tick(receive, ride, 200);
    world.ground = 4.52f;
    deck.tick(receive, ride, 330); // disagreement
    deck.tick(receive, ride, 350); // rate limited
    CHECK(world.ground_queries == 2 && !lab.calls[1]);
    deck.tick(receive, ride, 460);
    CHECK(lab.calls[1] == 1);
    world.speed = 27.f;
    deck.tick(receive, ride, 500);
    CHECK(lab.calls[1] == 2 && world.ground_queries == 3);
    lab.visible = false;
    deck.tick(receive, ride, 550);
    deck.tick(receive, ride, 600);
    CHECK(lab.calls[0] == 1 && lab.calls[1] == 2);
    lab.visible = true;
    lab.script_only = true;
    deck.tick(receive, ride, 650);
    lab.focused = false;
    deck.tick(receive, ride, 700);
    CHECK(lab.calls[0] == 2 && lab.calls[1] == 3);
    lab.focused = true;
    deck.tick(receive, ride, 750);
    deck.tick(receive, {}, 800);
    deck.tick(receive, ride, 850); // a new ride must measure again
    CHECK(lab.calls[0] == 3 && lab.calls[1] == 4 && !lab.hides && !lab.fades);
    deck.tick(receive, {}, 900);
    world.missing = 0x9CE61954D5D63565ull;
    world.speed = 0.f;
    deck.tick(receive, ride, 1000);
    CHECK(world.ground_queries == 3 && lab.calls[1] == 4);
}

uint32_t publish(uint32_t command, uint32_t bike, uint32_t generation,
                 const emoto::Sample* s, uint32_t size) {
    CHECK(command < 6 && bike == lab.expected_bike && generation == 7);
    if (command == 2 || command == 3) {
        CHECK(s && size == 112 && s->fov_deg == world.fov);
        CHECK(command == (lab.driver == player && !lab.foot && lab.mounted == ride ? 3u : 2u));
        lab.travelled = s->travel_m;
    } else {
        CHECK(!s && size == 0);
    }
    ++lab.calls[command];
    return lab.answers[command];
}

void step(emoto::Session& session) {
    world.ms += 20;
    session.tick(lab.actor, world.ms);
}

uint32_t publish_v2(uint32_t command, uint32_t bike, uint32_t generation,
                    const emoto::Sample* s, uint32_t size) {
    if (command == 2 || command == 3) {
        CHECK(s && size == 124);
        lab.sample = *reinterpret_cast<const emoto::SampleV2*>(s);
        ++lab.extended_samples;
        return publish(command, bike, generation, s, sizeof(*s));
    }
    return publish(command, bike, generation, s, size);
}

uint32_t publish_v3(uint32_t command, uint32_t bike, uint32_t generation,
                    const emoto::Sample* s, uint32_t size) {
    if (command == 2 || command == 3) {
        CHECK(s && size == 132);
        lab.road = *reinterpret_cast<const emoto::SampleV3*>(s);
        return publish_v2(command, bike, generation, s, sizeof(emoto::SampleV2));
    }
    return publish(command, bike, generation, s, size);
}

uint32_t publish_v5(uint32_t command, uint32_t bike, uint32_t generation,
                    const emoto::Sample* s, uint32_t size) {
    if (lab.chain_pending) {
        CHECK((command == 2 || command == 3) && bike == 4 && generation == 7);
        lab.chain_pending = false;
    }
    if (command == 12) {
        CHECK(lab.replay && lab.chain_opt_in && !s && !size && generation == 7 && bike == 4);
        if (!lab.test_snap) return 0;
        lab.test_snap = false;
        return 1;
    }
    if (command == 11) {
        CHECK(lab.chain_opt_in && !s && !size && generation == 7 && bike == 4);
        ++lab.chain_pulses;
        lab.chain_pending = true;
        return lab.chain_supported ? 1u : 0u;
    }
    if (command == 10) {
        CHECK(lab.registration_pending && bike == lab.expected_bike && bike >= 1 && bike <= 5 && generation == 7);
        CHECK(!s && !size && lab.visible && lab.alpha == lab.normal_alpha);
        lab.registration_pending = false;
        ++lab.registrations;
        return lab.receipt_answer;
    }
    CHECK(!lab.registration_pending);
    if (command == 1 && lab.answers[1] == 1) lab.registration_pending = true;
    if (command == 9) {
        CHECK(!s && !size && generation == 7 && bike == lab.expected_bike && bike <= 2);
        CHECK(lab.driver == player && !lab.foot && lab.mounted == ride);
        ++lab.pulses;
        lab.pulse_before = lab.calls[3];
        return 0; // Legacy V5 ignores the brake notification.
    }
    if (command == 7 || command == 8) {
        CHECK(generation == 7 && bike == lab.expected_bike);
        CHECK(!lab.visible || (lab.fades && (lab.alpha == 0 || lab.alpha == 1) && lab.rider_visible));
        if (command == 7) {
            CHECK(lab.suppressed);
            if (world.gameplay & 0xff) {
                CHECK(lab.pause_edge_ms && world.ms == lab.pause_edge_ms && world.frame == 0.f);
            }
            CHECK(s && size == sizeof(emoto::SampleV5) && s->fov_deg == world.fov);
            CHECK(s->camera[1] == world.camera.y && s->camera_forward[1] == 1.f &&
                  !s->travel_m && !s->speed_mps && !s->bike[2]);
            ++lab.photo_calls;
            return lab.photo_answer;
        }
        CHECK(!s && !size);
        ++lab.suppressed;
        return lab.mask_answer; // old V5 bridge ignores the notification
    }
    if (command == 6) {
        CHECK(!s && !size && generation == 7 && bike == lab.expected_bike && expects_manchez(bike));
        ++lab.fit_queries;
        return lab.axles;
    }
    if (command == 2 || command == 3) {
        CHECK(s && size == 140);
        lab.masked_at_pose = !lab.visible || lab.alpha == 1;
        lab.lit = *reinterpret_cast<const emoto::SampleV5*>(s);
        const auto result = publish_v3(command, bike, generation, s, sizeof(emoto::SampleV3));
        if (lab.during_pose) lab.during_pose();
        return result;
    }
    return publish(command, bike, generation, s, size);
}

void daylight_samples() {
    world = {};
    world.paired = world.center_probe = true;
    world.speed = 0.f;
    lab = {};
    emoto::Session session;
    session.bind(publish, publish_v2, publish_v3, publish_v3, publish_v5);
    CHECK(session.apply(spawn, player) == 1);
    step(session);
    CHECK(lab.lit.clock_seconds == 34523.f && lab.lit.direct_light == 1.f);
    world.hour = 17;
    step(session);
    CHECK(world.clock_reads == 1 && lab.lit.clock_seconds == 34523.f);
    world.ms += 200;
    world.rain = .3f;
    step(session);
    CHECK(lab.lit.clock_seconds == 63323.f && lab.lit.direct_light == .5f);
    world.ms += 200;
    world.minute = 60;
    step(session);
    CHECK(lab.lit.clock_seconds == -1 && !lab.lit.direct_light);
    world.ms += 200;
    world.minute = 0;
    world.interior = 4;
    step(session);
    CHECK(lab.lit.clock_seconds == -1 && !lab.lit.direct_light);
    CHECK(session.apply(stock, player) == 1);
    world.interior = 0;
    world.missing = 0x3D4E6E6637D30DF7ull;
    CHECK(session.apply(spawn, player) == 1);
    lab.lit.direct_light = 1;
    step(session);
    CHECK(!lab.lit.direct_light && lab.lit.clock_seconds == -1);
    CHECK(session.apply(stock, player) == 1);
}

void daylight_requires_current_exterior() {
    for (unsigned bike : {1u, 2u, 3u, 4u, 5u}) {
        world = {};
        lab = {};
        world.paired = world.center_probe = true;
        world.model = expects_manchez(bike) ? ultra : light;
        lab.expected_bike = bike;
        emoto::Session session;
        session.bind(publish, publish_v2, publish_v3, publish_v3, publish_v5);
        CHECK(session.apply({7, 53, world.model, bike, 0}, player) == 1);
        lab.driver = player;
        lab.mounted = ride;
        lab.foot = false;
        lab.answers[3] = 2;
        const int before = world.interior_queries;
        step(session);
        CHECK(lab.lit.direct_light == 1.f && lab.road.grounded && world.clock_reads == 1);
        CHECK(world.interior_queries == before + 1 && world.ground_queries == 2);
        auto blocked = [&] {
            const auto sent = lab.calls[3];
            step(session);
            CHECK(lab.calls[3] == sent + 1 && !lab.road.grounded);
            CHECK(lab.lit.clock_seconds == -1.f && lab.lit.direct_light == 0.f);
            CHECK(world.clock_reads == 1 && world.ground_queries == 2);
        };
        // Every exclusion takes effect inside the 200 ms clock cache.
        world.interior = 4;
        blocked();
        world.interior = 0;
        world.water = 0x101;
        blocked();
        world.water = 0x100;
        for (auto id : {0x9CE61954D5D63565ull, 0x53BB98DC221A3EDAull, 0xB68DFF497791C813ull,
                        0xD69AB11FF2A2EE6Aull, 0xA89B909E4BE89767ull}) {
            world.missing = id;
            blocked();
        }
        world.missing = 0;
        CHECK(world.interior_queries == before + 2);
        // Genuine lifts retain exterior sunlight without inventing contact.
        world.air = 0x101;
        step(session);
        CHECK(!lab.road.grounded && lab.lit.direct_light == 1.f);
        world.air = 0x100;
        world.wheels = 0x100;
        step(session);
        CHECK(!lab.road.grounded && lab.lit.direct_light == 1.f && world.clock_reads == 1);
        world.ms += 200;
        world.water = 0x101;
        blocked();
        world.water = 0x100;
        world.wheels = 0x101;
        world.rain = .3f;
        step(session);
        CHECK(lab.road.grounded && lab.lit.direct_light == .5f && world.clock_reads == 2);
        CHECK(session.apply(stock, player) == 1);
    }
}

void bee_road_lights() {
    for (unsigned bike : {1u, 2u, 3u, 4u, 5u}) {
        world = {};
        lab = {};
        world.paired = world.center_probe = true;
        world.hour = 22;
        world.model = expects_manchez(bike) ? ultra : light;
        lab.expected_bike = bike;
        emoto::Session session;
        session.bind(publish, publish_v2, publish_v3, publish_v3, publish_v5);
        CHECK(session.apply({7, 53, world.model, bike, 0}, player) == 1);
        lab.driver = player;
        lab.mounted = ride;
        lab.foot = false;
        const auto tick = [&](unsigned pulses, unsigned pools, unsigned red) {
            const unsigned p = lab.pulses, f = lab.pools, r = lab.reflections;
            step(session);
            CHECK(lab.pulses == p + pulses && lab.pools == f + pools && lab.reflections == r + red);
            if (pulses) CHECK(lab.pulse_before + 1 == lab.calls[3]);
        };
        lab.brake = .8f;
        lab.answers[3] = 2;
        if (bike > 2) {
            tick(0, 0, 0);
            CHECK(!lab.pad_reads);
            CHECK(session.apply(stock, player) == 1);
            continue;
        }
        lab.answers[3] = 1;
        tick(1, 0, 0); // The renderer hasn't confirmed the bike yet.
        lab.answers[3] = 2;
        tick(1, 1, 1);
        const float full = lab.pool_brightness;
        lab.brake = .05f;
        tick(0, 1, 0); // released, including trigger drift
        lab.brake = nan_value;
        lab.handbrake = 1.1f;
        tick(0, 1, 0);
        lab.brake = 0.f;
        lab.handbrake = 1.f;
        tick(1, 1, 1);
        world.interior = 12;
        tick(1, 0, 0); // brake lens only
        world.interior = 0;
        world.air = 0x101;
        tick(1, 0, 0);
        world.air = 0x100;
        world.missing = 0xF206D80B2D261FB3ull;
        tick(1, 0, 0);
        world.missing = 0xACD84A9C13C36472ull;
        tick(0, 1, 0);
        world.missing = 0;
        world.hour = 18;
        world.ms += 200;
        tick(1, 1, 1);
        CHECK(lab.pool_brightness < full);
        world.hour = 12;
        world.ms += 200;
        tick(1, 0, 1);
        world.hour = -1;
        world.ms += 200;
        tick(1, 0, 1); // unknown clock is not midnight
        world.hour = 0;
        world.ms += 200;
        tick(1, 1, 1);
        const float red = lab.rear_brightness;
        // A failed floor trace, or either side of the .85 up-vector
        // threshold, must not flash the road lights off mid-corner.
        const auto bank = [](float vertical, float side) {
            const float lean = side * std::sqrt(1.f - vertical * vertical);
            world.up = {lean, 0.f, vertical};
            world.right = {vertical, 0.f, -lean};
        };
        world.hit = 0;
        const int probes = world.ground_queries;
        world.ms += 33;
        bank(.86f, 1.f);
        tick(1, 1, 1);
        CHECK(world.ground_queries > probes && !lab.sample.floor_m && lab.road.grounded);
        world.hit = 0x101;
        for (float side : {1.f, -1.f}) {
            for (float up : {.84f, .65f}) {
                bank(up, side);
                tick(1, 1, 1);
                CHECK(!lab.road.grounded && lab.pool_brightness == full && lab.rear_brightness == red);
            }
        }
        world.wheels = 0x100;
        tick(1, 0, 0);
        world.wheels = 0x101;
        world.water = 0x101;
        tick(1, 0, 0);
        world.water = 0x100;
        bank(.47f, -1.f);
        tick(1, 1, 1);
        CHECK(std::abs(lab.pool_brightness - .5f * full) < .001f);
        CHECK(std::abs(lab.rear_brightness - .5f * red) < .001f);
        bank(.25f, -1.f);
        tick(1, 0, 0);
        bank(1.f, 1.f);
        world.forward = {0.f, .96f, .28f};
        world.up = {0.f, -.28f, .96f};
        tick(1, 1, 1);
        CHECK(!lab.road.grounded && std::abs(lab.pool_brightness - .5f * full) < .001f);
        world.forward = {};
        tick(0, 0, 0); // broken pose must not leave a pool behind
        CHECK(session.apply(stock, player) == 1);
    }
    // Older exports must never receive the extra control operation.
    world = {};
    lab = {};
    world.paired = true;
    world.hour = 23;
    emoto::Session v4;
    v4.bind(publish, publish_v2, publish_v3, publish_v3);
    CHECK(v4.apply(spawn, player) == 1);
    lab.driver = player;
    lab.mounted = ride;
    lab.foot = false;
    lab.answers[3] = 2;
    lab.brake = 1.f;
    step(v4);
    CHECK(lab.calls[3] == 1 && !lab.pad_reads && !lab.pools && !lab.reflections);
    CHECK(v4.apply(stock, player) == 1);
}

void binding() {
    world = {};
    lab = {};
    emoto::Session session;
    CHECK(session.apply(spawn, player) == 38);
    session.publish = publish;
    CHECK(session.apply({7, 53, ultra, 1, 0}, player) == 5);
    CHECK(session.apply({7, 53, light, 2, 0}, player) == 5);
    CHECK(session.apply({7, 53, ultra, 3, 0}, player) == 5);
    CHECK(session.apply({7, 53, light ^ (1ull << 50), 3, 0}, player) == 5);
    CHECK(session.apply({7, 53, light, 4, 0}, player) == 5);
    CHECK(session.apply({7, 53, ultra ^ (1ull << 50), 4, 0}, player) == 5);
    CHECK(session.apply({7, 53, ultra ^ (1ull << 50), 5, 0}, player) == 5);
    CHECK(session.apply({7, 53, ultra, 6, 0}, player) == 5);
    CHECK(session.apply({7, 53, light, 6, 0}, player) == 5);
    CHECK(session.apply({7, 53, light, 5, 0}, player) == 5);
    CHECK(session.apply({7, 53, light, 0, 0}, player) == 5);
    CHECK(session.apply({0, 53, light, 1, 0}, player) == 5);
    CHECK(session.apply({7, 53, light, 1, 1}, player) == 5);
    CHECK(session.apply({7, 54, light, 0, 0}, player) == 5);
    CHECK(session.apply(spawn, {}) == 7);
    world.missing = 0x37B27ED0E86B4B03ull;
    CHECK(session.apply(spawn, player) == 38 && lab.calls[0] == 0);
    world.missing = 0;
    lab.answers[0] = 0;
    CHECK(session.apply(spawn, player) == 38 && lab.creates == 0);
    lab.answers[0] = 1;
    lab.create_code = 4;
    CHECK(session.apply(spawn, player) == 4);
    lab.create_code = 1;
    lab.switch_on_create = true;
    CHECK(session.apply(spawn, player) == 39 && !session.active());
    lab = {};
    lab.driver = stranger;
    CHECK(session.apply(spawn, player) == 39);
    lab.driver = {};
    lab.visible = false;
    CHECK(session.apply(spawn, player) == 39 && lab.calls[1] == 0);
    CHECK(wait_count == 12 && !lab.hides);
    wait_count = 0;
    visible_after = driver_after = 3;
    CHECK(session.apply(spawn, player) == 39 && lab.calls[1] == 0 && wait_count == 3);
    lab = {};
    lab.visible = false;
    wait_count = 0;
    driver_after = -1;
    CHECK(session.apply(spawn, player) == 1 && wait_count == 3 && !lab.hides);
    CHECK(session.apply(stock, {}) == 1);
    visible_after = -1;
    lab = {};
    lab.visible = true;
    lab.answers[1] = 0;
    CHECK(session.apply(spawn, player) == 39 && !session.active());
    CHECK(lab.calls[5] == 1 && lab.hides == 0 && lab.restores == 0);
    lab = {};
    world.model = ultra;
    lab.expected_bike = 2;
    CHECK(session.apply({7, 53, ultra, 2, 0}, player) == 1 && session.active());
    CHECK(session.apply(spawn, player) == 40 && lab.creates == 1);
    CHECK(session.apply(stock, {}) == 1 && !session.active());
    CHECK(lab.calls[5] == 1 && lab.hides == 0 && lab.restores == 0);
}

void visibility_methods() {
    world = {};
    lab = {};
    emoto::Session session;
    session.publish = publish;
    lab.script_only = true;
    CHECK(session.apply(spawn, player) == 1);
    lab.answers[2] = 2;
    step(session);
    CHECK(!lab.visible && session.active());
    CHECK(session.apply(stock, player) == 1 && lab.visible);
    lab = {};
    lab.script_only = true;
    world.missing = 0x1880CDE50DEC38DBull;
    wait_count = 0;
    CHECK(session.apply(spawn, player) == 39 && lab.hides == 0);
}

void volta_preflight() {
    world = {};
    world.speed = 0.f;
    world.paired = world.center_probe = true;
    lab = {};
    lab.expected_bike = 3;
    lab.answers[0] = 0; // old runner, missing model or invalid private pack
    emoto::Session session;
    session.bind(publish, publish_v2, publish_v3, publish_v3, publish_v5);
    const Request volta{7, 53, light, 3, 0};
    CHECK(session.apply(volta, player) == 38 && !session.active());
    CHECK(lab.calls[0] == 1 && !lab.calls[1] && !lab.creates);
    lab.answers[0] = 1;
    CHECK(session.apply(volta, player) == 1 && lab.creates == 1);
    CHECK(session.apply(spawn, player) == 40 && lab.creates == 1);
    step(session);
    CHECK(lab.calls[2] == 1 && lab.lit.direct_light == 1.f);
    CHECK(!session.light_trial(player).valid() && !session.ultra_trial(player).valid());
    CHECK(session.apply(stock, player) == 1 && lab.calls[5] == 1);
    lab.expected_bike = 1;
    CHECK(session.apply(spawn, player) == 1 && lab.creates == 2);
    CHECK(session.apply(stock, player) == 1 && lab.calls[5] == 2);
}

void ember_pack_preflight() {
    world = {};
    world.model = ultra;
    world.speed = 0.f;
    world.paired = world.center_probe = true;
    lab = {};
    lab.expected_bike = 4;
    emoto::Session session;
    session.bind(publish, publish_v2, publish_v3, publish_v3, publish_v5);
    const Request ember{7, 53, ultra, 4, 0};
    const Request bee{7, 53, ultra, 2, 0};
    for (uint32_t failure : {0u, 2u}) {
        // Missing/invalid pack, old runner, or an unexpected return code.
        lab.answers[0] = failure;
        CHECK(session.apply(ember, player) == 38 && !session.active());
        CHECK(!lab.creates && !lab.calls[1] && !lab.hides && lab.visible);
    }
    lab.answers[0] = 1;
    CHECK(session.apply(ember, player) == 1 && lab.creates == 1);
    CHECK(session.apply(bee, player) == 40 && lab.creates == 1);
    step(session);
    CHECK(lab.calls[2] == 1 && lab.lit.direct_light == 1.f);
    CHECK(session.apply({8, 56, 7, 2, 0}, player) == 64 && !lab.seat_calls);
    CHECK(!session.light_trial(player).valid() && !session.ultra_trial(player).valid());
    CHECK(session.apply(stock, player) == 1 && lab.calls[5] == 1);
    lab.expected_bike = 2;
    CHECK(session.apply(bee, player) == 1 && lab.creates == 2);
    CHECK(session.apply({8, 56, 7, 4, 0}, player) == 64 && !lab.seat_calls);
    CHECK(session.apply(stock, player) == 1 && lab.calls[5] == 2);
}

void curb_preflight() {
    for (const auto id : {1u, 2u, 3u, 4u, 5u}) {
        world = {};
        lab = {};
        world.model = expects_manchez(id) ? ultra : light;
        lab.expected_bike = id;
        emoto::Session session;
        session.bind(publish, publish_v2, publish_v3, publish_v3, publish_v5);
        const Request request{7, 53, world.model, id, 0};
        world.curb = true; // replay 1.020 / 1.127 / 0.975 m drops
        CHECK(session.apply(request, player) == 68 && world.preview_queries == 3);
        world.curb = false;
        world.ground = 3.97f;
        world.flooded = true;
        CHECK(session.apply(request, player) == 68);
        world.flooded = false;
        world.hit = 0;
        CHECK(session.apply(request, player) == 68);
        world.hit = 0x101;
        world.unloaded = true;
        CHECK(session.apply(request, player) == 68);
        CHECK(!session.active() && !lab.creates && !lab.calls[1] && !lab.hides && !lab.fit_queries);
        world.unloaded = false;
        world.preview_queries = 0;
        CHECK(session.apply(request, player) == 1 && lab.creates == 1);
        CHECK(world.preview_queries == (id == 2 ? 6 : 3) && !lab.fit_queries);
        CHECK(session.apply(stock, player) == 1);
    }
}

void calibrated_ground_pair() {
    for (const auto id : {2u, 4u, 5u}) for (bool confirmed : {false, true}) {
        world = {};
        lab = {};
        world.speed = 0.f;
        world.model = ultra;
        world.paired = world.center_probe = true;
        world.grade = .05f;
        world.normal = {0.f, -.049938f, .998752f};
        world.expected_front = id == 5 ? .660f : id == 4 ? .772f : .700f;
        world.expected_rear = id == 5 ? .640f : id == 4 ? .715f : .680f;
        lab.axles = id == 5 ? 660u | (640u << 16) :
            id == 4 ? 772u | (715u << 16) : 700u | (680u << 16);
        lab.expected_bike = id;
        emoto::Session session;
        session.bind(publish, publish_v2, publish_v3, publish_v3, publish_v5);
        CHECK(session.apply({7, 53, ultra, id, 0}, player) == 1);
        step(session);
        CHECK(lab.fit_queries == 1 && world.ground_queries == 2 && lab.road.grounded);
        CHECK(std::abs(lab.road.slope - world.grade) < .00001f);
        CHECK(std::abs(lab.sample.floor_m + .48f) < .00001f);
        if (confirmed) lab.answers[2] = 2;
        step(session);
        CHECK(lab.fit_queries == 1 && world.ground_queries == 2);
        CHECK(lab.calls[2] == 2 && lab.visible != confirmed);
        world.ms += 125;
        lab.axles = 0xffffffffu;
        step(session);
        CHECK(lab.fit_queries == 2 && world.ground_queries == 2);
        if (confirmed) {
            // A visible replacement must receive the invalidation.
            CHECK(lab.calls[2] == 3 && !lab.road.grounded && !lab.sample.floor_m);
        } else {
            // No handoff yet. Revoke pending proof instead of publishing.
            CHECK(lab.calls[2] == 2 && lab.calls[4] == 1 && !lab.hides && lab.visible);
        }
        CHECK(session.apply(stock, player) == 1);
    }
}

void conditional_restore() {
    wait_count = 0;
    driver_after = visible_after = -1;
    for (uint32_t bike : {1u, 2u, 3u, 4u, 5u}) {
        world = {};
        lab = {};
        world.speed = 0.f;
        world.model = expects_manchez(bike) ? ultra : light;
        lab.expected_bike = bike;
        lab.answers[2] = 2;
        emoto::Session session;
        session.publish = publish;
        const Request release{8, 54, 7, bike, 0};
        CHECK(session.apply(release, player) == 64); // nothing bound
        CHECK(session.apply({7, 53, world.model, bike, 0}, player) == 1);
        step(session);
        CHECK(!lab.visible && session.before_request(54));
        CHECK(session.apply({8, 54, 0, bike, 0}, player) == 5);
        CHECK(session.apply({8, 54, 7, 0, 0}, player) == 5);
        CHECK(session.apply({8, 54, 7, 6, 0}, player) == 5);
        CHECK(session.apply({8, 54, 7, bike, 1}, player) == 5);
        CHECK(session.apply({8, 54, 6, bike, 0}, player) == 64);
        CHECK(session.apply({8, 54, (1ull << 32) | 7, bike, 0}, player) == 64);
        for (uint32_t other : {1u, 2u, 3u, 4u, 5u}) {
            if (other != bike) CHECK(session.apply({8, 54, 7, other, 0}, player) == 64);
        }
        CHECK(session.apply(release, {}) == 64);
        CHECK(session.apply(release, stranger) == 64);
        lab.actor = stranger;
        CHECK(session.apply(release, player) == 64);
        lab.actor = player;
        lab.focused = false;
        CHECK(session.apply(release, player) == 64);
        lab.focused = true;
        lab.dying = true;
        CHECK(session.apply(release, player) == 64);
        lab.dying = false;
        world.dead = 0x101;
        CHECK(session.apply(release, player) == 64);
        world.dead = 0x100;
        world.model ^= 1ull << 48;
        CHECK(session.apply(release, player) == 64);
        world.model ^= 1ull << 48;
        lab.owned = false;
        CHECK(session.apply(release, player) == 64);
        lab.owned = true;
        lab.driver = stranger;
        CHECK(session.apply(release, player) == 64);
        lab.driver = {};
        lab.passengers = 1;
        CHECK(session.apply(release, player) == 64);
        lab.passengers = 0;
        lab.seat_free = false;
        CHECK(session.apply(release, player) == 64);
        lab.seat_free = true;
        lab.entry_pending = true;
        CHECK(session.apply(release, player) == 64);
        lab.entry_pending = false;
        world.missing = 0xA8DDB87144F9D4D4ull;
        CHECK(session.apply(release, player) == 64);
        world.missing = 0;
        lab.mounted = different;
        CHECK(session.apply(release, player) == 4);
        lab.mounted = {};
        CHECK(session.active() && !lab.visible && !lab.restores && !lab.calls[4] && !lab.calls[5]);
        CHECK(session.apply(release, player) == 1);
        CHECK(!session.active() && lab.visible && lab.restores == 1 && lab.calls[5] == 1);
        CHECK(session.apply(release, player) == 64 && !lab.seat_calls && lab.creates == 1);
    }
    world = {};
    lab = {};
    lab.answers[2] = 2;
    emoto::Session session;
    session.publish = publish;
    CHECK(session.apply(spawn, player) == 1);
    step(session);
    lab.allow_restore = false;
    CHECK(session.apply({8, 54, 7, 1, 0}, player) == 39);
    CHECK(wait_count == 8 && lab.restores == 4 && session.active() && !lab.visible && !lab.calls[5]);
    lab.allow_restore = true;
    CHECK(session.apply({9, 54, 7, 1, 0}, player) == 64); // cleanup belongs to manual restore
    CHECK(session.apply(stock, {}) == 1 && !session.active() && lab.visible);
    CHECK(wait_count == 8 && lab.restores == 5);
    wait_count = 0;
}

void exact_mount() {
    for (uint32_t bike : {1u, 2u, 3u, 4u, 5u}) {
        for (int test = 0; test < 8; ++test) {
            world = {};
            lab = {};
            wait_count = 0;
            driver_after = visible_after = -1;
            world.model = expects_manchez(bike) ? ultra : light;
            world.speed = 0.f;
            lab.expected_bike = bike;
            lab.script_only = bike == 2;
            emoto::Session session;
            session.publish = publish;
            const Request mount{8, 56, 7, bike, 0};
            CHECK(session.apply(mount, player) == 64);
            CHECK(session.apply({7, 53, world.model, bike, 0}, player) == 1);
            CHECK(session.apply(mount, player) == 64); // no pose yet
            lab.answers[2] = 2;
            step(session);
            CHECK(!lab.visible && session.before_request(56) && !lab.restores && !lab.calls[4]);
            CHECK(session.before_request(53) && session.apply({7, 53, world.model, bike, 0}, player) == 40);
            CHECK(!lab.visible && !lab.restores && !lab.calls[4] && lab.creates == 1);
            lab.entry_pending = true;
            CHECK(session.apply(mount, player) == 7 && !lab.seat_calls && !lab.restores);
            lab.entry_pending = false;
            CHECK(session.apply({8, 56, 6, bike, 0}, player) == 64); // prior generation
            // Neither Sanchez (1/3) nor Manchez (2/4/5) slots may cross-mount.
            for (uint32_t other : {1u, 2u, 3u, 4u, 5u}) {
                if (other != bike) CHECK(session.apply({8, 56, 7, other, 0}, player) == 64);
            }
            CHECK(session.apply({8, 56, 7, bike, 1}, player) == 5);
            CHECK(session.apply(mount, stranger) == 7);
            lab.focused = false;
            CHECK(session.apply(mount, player) == 7);
            lab.focused = true;
            lab.dying = true;
            CHECK(session.apply(mount, player) == 7);
            lab.dying = false;
            lab.mounted = different;
            CHECK(session.apply(mount, player) == 7); // never switch rides
            lab.mounted = {};
            lab.driver = stranger;
            CHECK(session.apply(mount, player) == 65);
            lab.driver = {};
            lab.seat_free = false;
            CHECK(session.apply(mount, player) == 65);
            lab.seat_free = true;
            lab.passengers = 1;
            CHECK(session.apply(mount, player) == 65);
            lab.passengers = 0;
            lab.owned = false;
            CHECK(session.apply(mount, player) == 64);
            lab.owned = true;
            world.missing = 0x61E3F9C208A4F29Dull;
            CHECK(session.apply(mount, player) == 5);
            world.missing = 0;
            for (float speed : {-.1f, .3f, nan_value}) {
                world.speed = speed;
                CHECK(session.apply(mount, player) == 66);
            }
            world.speed = 0.f;
            world.rider = {10, 13.99f, 5};
            CHECK(session.apply(mount, player) == 67);
            world.water = 0x101;
            CHECK(session.apply(mount, player) == 66); // too far AND unsafe
            world.water = 0x100;
            for (auto pos : {Vector3{10, 20, 8}, Vector3{nan_value, 20, 5}}) {
                world.rider = pos;
                CHECK(session.apply(mount, player) == 66);
            }
            world.rider = {10, 15, 5};
            world.air = 0x101;
            CHECK(session.apply(mount, player) == 66);
            world.air = 0x100;
            world.water = 0x101;
            CHECK(session.apply(mount, player) == 66);
            world.water = 0x100;
            CHECK(!lab.seat_calls && !wait_count && !lab.restores && lab.creates == 1);
            switch (test) {
            case 0:
                world.rider = {10, 14, 5}; // exact 6 m remains eligible
                CHECK(session.apply(mount, player) == 1 && lab.seat_calls == 1 && wait_count == 1);
                CHECK(lab.mounted == ride && lab.visible && lab.driver == player && lab.restores == 1);
                CHECK(session.apply(mount, player) != 1 && lab.seat_calls == 1);
                lab.answers[3] = 2;
                step(session);
                CHECK(lab.calls[3] == 1 && lab.fades == 1 && lab.rider_visible);
                break;
            case 1:
                lab.allow_restore = false;
                CHECK(session.apply(mount, player) == 39 && !lab.seat_calls);
                break;
            case 2:
                lab.blocked_on_restore = true;
                CHECK(session.apply(mount, player) == 65 && !lab.seat_calls);
                break;
            case 3:
                driver_after = 1;
                CHECK(session.apply(mount, player) == 8 && lab.driver == stranger && lab.seat_calls == 1);
                break;
            case 4:
                lab.refuse_seat = true;
                CHECK(session.apply(mount, player) == 8 && !lab.driver.valid() && lab.seat_calls == 1);
                break;
            case 5:
                world.model = expects_manchez(bike) ? light : ultra;
                CHECK(session.apply(mount, player) != 1 && !lab.seat_calls);
                break;
            case 6:
                CHECK(session.suspend());
                CHECK(session.apply(mount, player) == 64 && !lab.seat_calls);
                break;
            default:
                CHECK(session.apply(stock, player) == 1);
                CHECK(session.apply(mount, player) == 64 && !lab.seat_calls);
            }
        }
    }
    wait_count = 0;
    driver_after = visible_after = -1;
}

void session_ride() {
    world = {};
    lab = {};
    emoto::Session session;
    session.publish = publish;
    CHECK(session.apply(spawn, player) == 1);
    step(session);
    CHECK(lab.calls[2] == 1 && lab.hides == 0 && lab.visible);
    lab.answers[2] = 2;
    step(session);
    CHECK(!lab.visible && lab.hides == 1 && lab.restores == 0);
    world.occluded = 0x101; // hidden donor does not gate a valid depth-tested frame
    step(session);
    CHECK(lab.calls[2] == 3 && lab.hides == 1 && world.occlusion_queries == 2);
    world.occluded = 0x100;
    lab.driver = player;
    lab.foot = false;
    lab.mounted = ride;
    step(session);
    CHECK(lab.calls[3] == 1 && lab.visible && lab.restores == 1); // no trial yet
    lab.answers[3] = 2;
    step(session);
    CHECK(lab.visible && lab.rider_visible && lab.alpha == 1 && lab.fades == 1 && lab.hides == 1);
    lab.driver = stranger;
    step(session);
    CHECK(lab.visible && lab.alpha == 0 && lab.calls[4] == 1 && session.active());
    lab.driver = player;
    lab.mounted = different;
    step(session);
    CHECK(lab.visible && lab.calls[3] == 2);
    lab.mounted = ride;
    lab.passengers = 1;
    step(session);
    CHECK(lab.visible && lab.calls[3] == 2);
    lab.passengers = 0;
    step(session);
    CHECK(lab.visible && lab.alpha == 1 && lab.travelled == 0);
    lab.allow_restore = false;
    CHECK(!session.suspend() && lab.alpha == 1);
    lab.allow_restore = true;
    CHECK(session.suspend());
    CHECK(lab.visible && lab.alpha == 0 && session.active());
    world.bike.y += .15f;
    step(session);
    CHECK(lab.visible && lab.alpha == 1 && lab.travelled == 0);
    lab.focused = false;
    step(session);
    CHECK(lab.visible && lab.alpha == 0);
    lab.focused = true;
    step(session);
    CHECK(lab.visible && lab.alpha == 1);
    session.tick(player, world.ms + 10); // simulation paused
    CHECK(lab.visible && lab.alpha == 0 && session.active());
    step(session);
    CHECK(lab.visible && lab.alpha == 1);
    lab.answers[3] = 0; // stale renderer binding
    step(session);
    CHECK(!session.active() && lab.visible && lab.alpha == 0 && lab.calls[5] == 1);
}

void rider_visibility() {
    for (int failure = 0; failure < 7; ++failure) {
        world = {};
        lab = {};
        lab.script_only = true;
        emoto::Session session;
        session.publish = publish;
        CHECK(session.apply(spawn, player) == 1);
        lab.answers[3] = 2;
        lab.driver = player;
        lab.foot = false;
        lab.mounted = ride;
        lab.alpha = lab.normal_alpha = failure == 1 ? 127 : 255;
        if (failure == 0) world.missing = 0xB88626548BB4610Bull;
        if (failure == 2) lab.rider_visible = false;
        if (failure == 3) lab.hide_with_alpha = true;
        if (failure == 4) lab.opacity_accepted = false;
        step(session);
        CHECK(lab.hides == 0 && lab.visible);
        if (failure <= 4) {
            CHECK(!session.active() && lab.alpha == lab.normal_alpha);
            CHECK(lab.fades == (failure > 2 ? 1 : 0));
            CHECK(lab.rider_visible == (failure != 2));
            continue;
        }
        step(session);
        CHECK(session.active() && lab.alpha == 1 && lab.fades == 1 && lab.rider_visible);
        if (failure == 5) {
            lab.driver = lab.mounted = {};
            lab.foot = true;
            step(session);
            CHECK(lab.resets == 1 && lab.alpha == 255 && lab.visible);
        } else {
            world.model = ultra;
            step(session);
            CHECK(!session.active() && !lab.resets);
        }
    }
}

void parked_to_riding() {
    // A driver can move directly from a hidden parked donor into an
    // acknowledged trial. No intermediate stock frame can be assumed.
    for (unsigned bike : {1u, 2u, 3u, 4u, 5u}) {
        world = {};
        lab = {};
        lab.script_only = true;
        lab.expected_bike = bike;
        world.model = expects_manchez(bike) ? ultra : light;
        lab.alpha = lab.normal_alpha = bike == 1 ? 0 : 255;
        lab.answers[2] = lab.answers[3] = 2;
        emoto::Session session;
        session.publish = publish;
        CHECK(session.apply({7, 53, world.model, bike, 0}, player) == 1);
        step(session);
        CHECK(!lab.visible && lab.hides == 1);
        CHECK(session.ember_session(player) == (bike == 4 ? ride : Vehicle{}));
        CHECK(!session.ember_session(stranger).valid());
        CHECK(!session.ultra_trial(player).valid());
        CHECK(!session.light_trial(player).valid());
        lab.foot = false;
        lab.driver = player;
        lab.mounted = ride;
        step(session);
        CHECK(lab.visible && lab.restores == 1 && lab.alpha == 1 && lab.rider_visible);
        CHECK(session.ultra_trial(player) == (expects_manchez(bike) ? ride : Vehicle{}));
        CHECK(session.ember_session(player) == (bike == 4 ? ride : Vehicle{}));
        CHECK(session.light_trial(player) == (!expects_manchez(bike) ? ride : Vehicle{}));
        CHECK(!session.ultra_trial(stranger).valid());
        CHECK(!session.light_trial(stranger).valid());
        lab.focused = false;
        CHECK(!session.ultra_trial(player).valid());
        CHECK(!session.light_trial(player).valid());
        lab.focused = true;
        lab.foot = true;
        lab.driver = lab.mounted = {};
        step(session);
        CHECK(!lab.visible && lab.hides == 2 && lab.resets == 1 && lab.alpha == lab.normal_alpha);
        CHECK(!session.ultra_trial(player).valid());
        CHECK(!session.light_trial(player).valid());
        lab.foot = false;
        lab.driver = player;
        lab.mounted = ride;
        step(session);
        CHECK(lab.visible && lab.fades == 2 && lab.alpha == 1);
        CHECK(session.apply(stock, player) == 1 && !session.active());
        CHECK(!session.ember_session(player).valid());
        CHECK(!session.ultra_trial(player).valid());
        CHECK(!session.light_trial(player).valid());
        CHECK(lab.visible && lab.rider_visible && lab.resets == 2 && lab.alpha == lab.normal_alpha);
    }
}

void changing_seats() {
    for (unsigned bike : {1u, 2u, 3u, 4u, 5u}) {
        world = {};
        world.speed = 0.f;
        world.rider = {10.6f, 20.f, 5.5f};
        lab = {};
        lab.expected_bike = bike;
        world.model = expects_manchez(bike) ? ultra : light;
        lab.answers[2] = lab.answers[3] = 2;
        emoto::Session session;
        session.bind(publish, publish_v2);
        CHECK(session.apply({7, 53, world.model, bike, 0}, player) == 1);
        step(session);
        CHECK(!lab.visible && lab.hides == 1);
        lab.entering = ride; // Y pressed. Feet are still on the street.
        step(session);
        CHECK(lab.visible && lab.restores == 1 && lab.alpha == 1 && lab.rider_visible);
        lab.foot = false;
        for (int i = 0; i < 81; ++i) step(session);
        CHECK(!lab.calls[3] && !lab.calls[4] && lab.hides == 1 && !lab.resets);
        CHECK(session.apply({8, 56, 7, bike, 0}, player) == 64 && lab.seat_calls == 0);
        lab.entering = {};
        lab.driver = player;
        step(session); // seat set before GET_VEHICLE_PED_IS_USING
        CHECK(!session.light_trial(player).valid() && !session.ultra_trial(player).valid());
        lab.mounted = ride;
        step(session);
        CHECK(lab.calls[3] == 1 && lab.fades == 1 && !lab.resets && lab.rider_visible);
        CHECK(session.apply({8, 54, 7, bike, 0}, player) == 4);
        CHECK((expects_manchez(bike) ? session.ultra_trial(player) : session.light_trial(player)) == ride);

        lab.driver = lab.mounted = {}; // Exit. No handle, still in the animation.
        for (int i = 0; i < 56; ++i) step(session);
        CHECK(!session.light_trial(player).valid() && !session.ultra_trial(player).valid());
        CHECK(lab.alpha == 1 && lab.visible && lab.rider_visible && lab.hides == 1 &&
              !lab.calls[4] && !lab.resets && lab.calls[3] == 1);
        lab.foot = true;
        // The game cleared both handles but the previous seat transfer
        // has not observed a fully parked pose yet.
        CHECK(session.apply({8, 54, 7, bike, 0}, player) == 64 && !lab.resets);
        step(session);
        CHECK(lab.resets == 1 && lab.hides == 2 && !lab.visible);
        CHECK(session.apply(stock, player) == 1 && lab.visible && lab.rider_visible);
    }
    for (int i = 0; i < 13; ++i) {
        world = {};
        world.speed = 0.f;
        world.rider = world.bike;
        lab = {};
        lab.answers[2] = lab.answers[3] = 2;
        emoto::Session session;
        session.publish = publish;
        CHECK(session.apply(spawn, player) == 1);
        step(session);
        lab.foot = false;
        lab.entering = ride;
        switch (i) {
        case 0: lab.entering = different; break;
        case 1: lab.mounted = different; break;
        case 2: lab.driver = stranger; break;
        case 3: lab.passengers = 1; break;
        case 4: lab.owned = false; break;
        case 5: world.rider.x += 2.1f; break;
        case 6: world.air = 0x101; break;
        case 7: world.speed = 1.1f; break;
        case 8: world.missing = 0x27C85A0306D96E51ull; break;
        case 9: world.ms += 121; break;
        case 10: lab.entering = {}; break; // proximity alone cannot infer entry
        case 11: lab.blocked_on_restore = true; break;
        case 12:
            for (int j = 0; j < 91; ++j) step(session);
            CHECK(lab.alpha == 1 && !lab.calls[4]);
            break;
        }
        step(session);
        CHECK(lab.calls[4] == 1 && lab.visible && lab.rider_visible && !lab.alpha);
        CHECK(lab.hides == 1 && !lab.calls[3] && !session.light_trial(player).valid());
        CHECK(session.apply(stock, player) == 1);
    }
}

void dismount_after_hitch() {
    for (unsigned bike : {1u, 2u, 3u, 4u, 5u}) for (int fault = 0; fault < 16; ++fault) {
        world = {};
        lab = {};
        world.speed = 0.f;
        world.rider = world.bike;
        world.model = expects_manchez(bike) ? ultra : light;
        lab.expected_bike = bike;
        lab.answers[2] = lab.answers[3] = 2;
        lab.alpha = lab.normal_alpha = 255;
        emoto::Session session;
        session.publish = publish;
        CHECK(session.apply({7, 53, world.model, bike, 0}, player) == 1);
        lab.driver = player;
        lab.mounted = ride;
        lab.foot = false;
        step(session);
        CHECK(lab.alpha == 1 && lab.fades == 1 && lab.calls[3] == 1);
        lab.driver = lab.mounted = {}; // exit already underway, still off foot
        step(session);
        if (fault == 15) for (int i = 0; i < 63; ++i) step(session); // 1260 ms into exit
        lab.answers[2] = 1;
        step(session);
        CHECK(lab.visible && lab.alpha == 255 && lab.resets == 1 && !lab.hides);
        const auto probes = lab.calls[2];
        step(session);
        CHECK(lab.calls[2] == probes + 1 && !lab.calls[4] && lab.alpha == 255 && lab.fades == 1);
        CHECK(session.apply({8, 56, 7, bike, 0}, player) == 64 && !lab.seat_calls);
        switch (fault) {
        case 1: lab.driver = stranger; break;
        case 2: lab.mounted = different; break;
        case 3: lab.passengers = 1; break;
        case 4: lab.owned = false; break;
        case 5: lab.entering = ride; break; // a new entry cannot borrow an exit
        case 6: world.speed = 1.1f; break;
        case 7: world.air = 0x101; break;
        case 8: world.water = 0x101; break;
        case 9: world.rider.x += 2.1f; break;
        case 10: world.rider.z += 1.6f; break;
        case 11: world.occluded = 0x101; break;
        case 12: lab.focused = false; break;
        case 13: lab.seat_free = false; break;
        case 14: world.ms += 261; break; // 321 ms since ack, only 281 since last miss
        }
        lab.answers[2] = 2;
        step(session);
        CHECK(!session.light_trial(player).valid() && !session.ultra_trial(player).valid());
        CHECK(lab.visible && lab.rider_visible && !lab.hides && lab.calls[3] == 1);
        if (!fault || fault == 15) {
            CHECK(lab.calls[2] == probes + 2 && !lab.calls[4] && lab.alpha == 1 && lab.fades == 2);
            if (fault == 15) {
                step(session); // 1340 ms, still allowed
                CHECK(lab.alpha == 1 && !lab.calls[4]);
                step(session); // 1360 ms, original exit limit still applies
                CHECK(lab.alpha == 255 && lab.calls[4] == 1 && lab.visible);
            } else {
                lab.foot = true;
                step(session);
                CHECK(lab.hides == 1 && !lab.visible && lab.resets == 2 && lab.alpha == 255);
            }
        } else {
            CHECK(lab.calls[2] == probes + 1 && lab.calls[4] == 1 && lab.alpha == 255 && lab.fades == 1);
        }
        CHECK(session.apply(stock, player) == 1 && lab.visible && lab.rider_visible && lab.alpha == 255);
    }
}

void remount_after_hitch() {
    for (unsigned scenario = 0; scenario < 13; ++scenario) {
        world = {};
        world.speed = 0.f;
        world.rider = world.bike;
        lab = {};
        lab.answers[2] = lab.answers[3] = 2;
        emoto::Session session;
        session.publish = publish;
        CHECK(session.apply(spawn, player) == 1);
        step(session);
        CHECK(!lab.visible);
        // Simulate the observed 111 ms hitch and two unconfirmed poses.
        // Neither can hide the bike or enable a mounted feature.
        world.ms += 91;
        lab.answers[2] = 1;
        step(session);
        CHECK(lab.visible && !lab.alpha && !lab.fades);
        lab.seat_free = false;
        lab.entering = ride;
        step(session);
        CHECK(lab.calls[2] == 3 && !lab.calls[4]);
        CHECK(lab.visible && !lab.alpha && !lab.fades && !session.light_trial(player).valid());
        switch (scenario) {
        case 1: lab.owned = false; break;
        case 2: lab.entering = different; break;
        case 3: lab.passengers = 1; break;
        case 4: lab.driver = stranger; break;
        case 5: lab.entering = {}; break;
        case 6: world.ms += 220; break;
        case 7: lab.focused = false; break;
        case 8: world.occluded = 0x101; break;
        // A restored donor must remain visible when a rider or bike has
        // moved during the gap, even if the queued draw succeeded.
        case 9: world.speed = 1.1f; break;
        case 10: world.air = 0x101; break;
        case 11: world.rider.x += 2.1f; break;
        case 12: world.rider.z += 1.6f; break;
        }
        lab.answers[2] = 2;
        step(session);
        if (scenario) {
            CHECK(lab.calls[4] == 1 && lab.calls[2] == 3 && lab.visible && !lab.alpha);
            CHECK(!lab.fades && !session.light_trial(player).valid());
        } else {
            CHECK(lab.calls[2] == 4 && !lab.calls[4] && lab.visible && lab.alpha == 1);
            for (int i = 0; i < 70; ++i) step(session);
            CHECK(!lab.calls[3] && !session.light_trial(player).valid());
            lab.entering = {};
            lab.driver = player;
            lab.mounted = ride;
            lab.foot = false;
            step(session);
            CHECK(lab.calls[3] == 1 && lab.fades == 1 && session.light_trial(player) == ride);
        }
        CHECK(session.apply(stock, player) == 1 && lab.visible && lab.rider_visible && !lab.alpha);
    }
}

void delayed_entry_target() {
    for (unsigned fault = 0; fault < 6; ++fault) {
        world = {};
        lab = {};
        world.speed = 0.f;
        world.rider = world.bike;
        lab.answers[2] = lab.answers[3] = 2;
        emoto::Session session;
        session.publish = publish;
        CHECK(session.apply(spawn, player) == 1);
        step(session);
        CHECK(!lab.visible);
        lab.entry_pending = true;
        step(session);
        step(session);
        CHECK(lab.visible && !lab.fades && lab.calls[4] == 1 && !session.light_trial(player).valid());
        lab.entering = ride;
        switch (fault) {
        case 1: lab.entering = different; break;
        case 2: world.ms += 300; break;
        case 3: lab.driver = stranger; break;
        case 4: lab.passengers = 1; break;
        case 5: world.water = 0x101; break;
        }
        lab.answers[2] = 1;
        step(session);
        CHECK(lab.visible && !lab.fades && !lab.seat_calls);
        lab.answers[2] = 2;
        step(session);
        if (!fault) {
            CHECK(lab.calls[2] == 3 && lab.fades == 1 && lab.alpha == 1);
            CHECK(!session.light_trial(player).valid());
            lab.entering = {};
            lab.entry_pending = lab.foot = false;
            lab.mounted = ride;
            lab.driver = player;
            step(session);
            CHECK(session.light_trial(player) == ride);
        } else CHECK(lab.calls[2] == 1 && !lab.fades && !session.light_trial(player).valid());
        CHECK(session.apply(stock, player) == 1 && lab.visible && !lab.alpha);
    }
}

void confirmed_ember(emoto::Session& session) {
    world = {};
    world.model = ultra;
    world.speed = 0.f;
    world.paired = world.center_probe = true;
    world.rider = world.bike;
    lab = {};
    lab.expected_bike = 4;
    lab.answers[2] = lab.answers[3] = 2;
    session.bind(publish, publish_v2, publish_v3, publish_v3, publish_v5);
    CHECK(session.apply({7, 53, ultra, 4, 0}, player) == 1);
    step(session);
    CHECK(!lab.visible && lab.suppressed == 1);
}

void direct_mount_handoff() {
    for (unsigned fault = 0; fault < 12; ++fault) {
        emoto::Session session;
        wait_count = 0;
        driver_after = visible_after = -1;
        confirmed_ember(session);
        lab.mask_answer = 1;
        switch (fault) {
        case 1: lab.refuse_seat = true; break;
        case 2: lab.delay_seat = true; break;
        case 3: driver_after = 1; break;
        case 4: lab.lose_owner = true; break;
        case 5: lab.rider_visible = false; break;
        case 6: lab.mask_answer = 0; break;
        case 7: world.ms += 121; break;
        case 8: lab.hide_with_alpha = true; break;
        case 9: lab.blocked_on_restore = true; break;
        case 10: lab.stall_seat = true; break;
        case 11: world.first_aim = 0x101; break;
        }
        const int result = session.apply({8, 56, 7, 4, 0}, player);
        CHECK(!session.ultra_trial(player).valid() && !lab.calls[3]);
        if (fault == 9) {
            CHECK(result == 65 && !lab.seat_calls && !wait_count && !lab.fades);
        } else {
            CHECK(lab.seat_calls == 1 && wait_count == 1 && lab.visible);
            CHECK(result == ((fault == 1 || fault == 3 || fault == 4) ? 8 : 1));
            const bool carried = !fault || fault == 3 || fault == 4 || fault == 10;
            CHECK(lab.alpha_at_wait == (carried ? 1 : 0));
            if (!fault) {
                CHECK(lab.alpha == 1 && lab.rider_visible && !lab.calls[4]);
                step(session);
                CHECK(lab.calls[3] == 1 && session.ultra_trial(player) == ride && lab.fades == 1);
            } else {
                CHECK(!lab.alpha);
                if (carried || fault == 8) CHECK(lab.resets == 1 && lab.rider_visible);
                else CHECK(!lab.fades);
            }
        }
        CHECK(session.apply(stock, player) == 1 && lab.visible && !lab.alpha);
    }
    wait_count = 0;
    driver_after = visible_after = -1;
}

void confirmed_entry_handoff() {
    for (unsigned fault = 0; fault < 11; ++fault) {
        emoto::Session session;
        confirmed_ember(session);
        lab.entry_pending = true;
        world.occluded = 0x101; // the previous hidden chassis still reads occluded
        // The native starts the animation well before it returns a target.
        // Preserve geometry for a 1.6s handoff without forcing the driver.
        for (int i = 0; i < 80; ++i) {
            step(session);
            CHECK(lab.visible && lab.rider_visible && lab.alpha == 1 && lab.fades == 1);
            CHECK(!lab.calls[4] && !lab.seat_calls && !session.ultra_trial(player).valid());
        }
        CHECK(lab.calls[2] == 81 && lab.suppressed == 81);
        CHECK(world.occlusion_queries == 1);
        world.occluded = 0x100;
        switch (fault) {
        case 0: lab.entering = ride; break;
        case 1: lab.entering = different; break;
        case 2: lab.owned = false; break;
        case 3: lab.seat_free = false; break;
        case 4: lab.driver = stranger; break;
        case 5: lab.passengers = 1; break;
        case 6: lab.answers[2] = 1; break;
        case 7: world.gameplay = 0x100; break;
        case 8: world.speed = 2.f; break;
        case 9: for (int i = 0; i < 11; ++i) step(session); break;
        case 10: world.interior = 7; break;
        }
        step(session);
        if (!fault) {
            lab.entering = {};
            lab.foot = lab.entry_pending = false;
            lab.mounted = ride;
            lab.driver = player;
            step(session);
            CHECK(lab.calls[3] == 1 && !lab.calls[4] && !lab.resets && lab.fades == 1);
            CHECK(session.ultra_trial(player) == ride);
        } else {
            CHECK(lab.visible && !lab.alpha && lab.resets == 1 && !lab.seat_calls);
            CHECK(!session.ultra_trial(player).valid());
        }
        CHECK(session.apply(stock, player) == 1 && lab.visible && !lab.alpha);
    }
}

void bind_bike(emoto::Session& session, unsigned bike, bool receipts = true, bool telemetry = false) {
    world = {};
    lab = {};
    lab.telemetry = telemetry;
    wait_count = 0;
    driver_after = visible_after = -1;
    world.speed = 0.f;
    world.paired = world.center_probe = true;
    world.rider = world.bike;
    world.model = expects_manchez(bike) ? ultra : light;
    lab.expected_bike = bike;
    lab.script_only = bike == 1;
    lab.normal_alpha = lab.alpha = bike == 1 ? 0 : 255;
    lab.receipt_answer = lab.mask_answer = receipts ? 1 : 0;
    lab.answers[2] = lab.answers[3] = 2;
    session.bind(publish, publish_v2, publish_v3, publish_v3, publish_v5);
    CHECK(session.apply({7, 53, world.model, bike, 0}, player) == 1);
    CHECK(lab.registrations == 1 && !lab.suppressed && !lab.calls[2] && !lab.calls[3]);
}

void deferred_switch_release() {
    // A parked Bee can still be suppressed by opacity after dismount.
    // Reproduce the two 27 ms frames between the reset and its receipt.
    for (unsigned bike : {1u, 2u}) {
        emoto::Session session;
        bind_bike(session, bike);
        lab.alpha = lab.normal_alpha = 255;
        lab.driver = player;
        lab.mounted = ride;
        lab.foot = false;
        step(session);
        lab.driver = lab.mounted = {};
        lab.foot = true;
        step(session);
        CHECK(lab.alpha == 1 && lab.visible && lab.fades == 1 && !lab.resets);
        lab.allow_restore = false;
        lab.during_wait = [] {
            world.ms += 27;
            if (wait_count == 2) lab.alpha = lab.normal_alpha;
        };
        const auto start = world.ms;
        const Request release{8, 54, 7, bike, 0};
        CHECK(session.before_request(54) && session.apply(release, player) == 1);
        CHECK(!session.active() && wait_count == 2 && world.ms == start + 54);
        CHECK(lab.resets == 2 && !lab.full_opacity && lab.alpha == 255);
        CHECK(lab.calls[4] == 1 && lab.calls[5] == 1 && lab.creates == 1 && !lab.seat_calls);
        CHECK(session.apply(release, player) == 64 && lab.calls[5] == 1);
    }
    for (int fault = 0; fault <= 10; ++fault) {
        emoto::Session session;
        bind_bike(session, 1);
        step(session);
        CHECK(!lab.visible);
        lab.allow_restore = false;
        visible_after = 1;
        int expected = 64;
        switch (fault) {
        case 0: expected = 1; break;
        case 1: lab.during_wait = [] { lab.actor = stranger; }; break;
        case 2: lab.during_wait = [] { world.model = ultra; }; break;
        case 3: lab.during_wait = [] { lab.owned = false; }; break;
        case 4: driver_after = 1; break;
        case 5: lab.during_wait = [] { lab.focused = false; }; break;
        case 6: lab.during_wait = [] { lab.entry_pending = true; }; break;
        case 7: lab.during_wait = [] { lab.mounted = different; }; expected = 4; break;
        case 8: lab.during_wait = [] { world.switching = 0x101; }; break;
        case 9: lab.during_wait = [] { world.ms += 250; }; expected = 39; break;
        case 10: lab.answers[5] = 0; break; // unbind was not acknowledged
        }
        CHECK(session.apply({8, 54, 7, 1, 0}, player) == expected);
        CHECK(wait_count == 1 && lab.restores == 1 && lab.creates == 1 && !lab.seat_calls);
        CHECK(lab.calls[4] == 1 && lab.calls[5] == unsigned(fault == 0 || fault == 10));
    }
    wait_count = 0;
    visible_after = driver_after = -1;
}

uint32_t terrain_exchange(uint32_t op, uint32_t generation, float* xyz, uint32_t bytes) {
    CHECK(generation == 7 && xyz && bytes == 72 && lab.expected_bike == 2);
    CHECK(lab.foot && !lab.driver.valid() && !lab.visible && lab.suppressed);
    if (op == 1) {
        ++terrain.requests;
        if (terrain.fault == TerrainStub::Disabled) return 0;
        // Distinct, splayed front/rear XYs and a flat initial prediction.
        constexpr float xy[6][2] = {{-1.37f,.46f}, {-1.17f,-.8f}, {1.39f,.55f},
                                     {1.18f,-.94f}, {2.8f,.04f}, {2.46f,-1.16f}};
        for (unsigned i = 0; i < 6; ++i) {
            xyz[i*3] = world.bike.x + xy[i][0];
            xyz[i*3 + 1] = world.bike.y + xy[i][1];
            xyz[i*3 + 2] = world.ground;
        }
        if (terrain.fault == TerrainStub::OutOfRange) { xyz[0] += 10.f; xyz[3] += 10.f; }
        if (terrain.fault == TerrainStub::ShortPair) xyz[1] = xyz[4];
        if (terrain.fault == TerrainStub::Unknown) xyz[2] = nan_value;
        std::memcpy(terrain.predicted, xyz, sizeof(terrain.predicted));
        return 1;
    }
    CHECK(op == 2 && terrain.fault == TerrainStub::Clear);
    CHECK(terrain.hits == 6 * terrain.requests);
    for (unsigned i = 0; i < 18; i += 3) {
        CHECK(xyz[i] == terrain.predicted[i] && xyz[i+1] == terrain.predicted[i+1]);
        CHECK(xyz[i+2] == terrain.surface(xyz[i], xyz[i+1]));
    }
    ++terrain.sent;
    return 1;
}

void lineup_ground() {
    for (const auto* flag : {L"", L"0", L"true", L"10", L"1"}) {
        terrain.env = flag;
        CHECK(emoto::lineup_requested() == (std::wcscmp(flag, L"1") == 0));
    }
    for (auto fault : {TerrainStub::Clear, TerrainStub::Disabled, TerrainStub::OutOfRange,
                       TerrainStub::ShortPair, TerrainStub::Miss, TerrainStub::Tall, TerrainStub::Tilt,
                       TerrainStub::Step, TerrainStub::Flooded, TerrainStub::Inside, TerrainStub::Unknown}) {
        terrain = {};
        terrain.fault = fault;
        emoto::Session session;
        bind_bike(session, 2);
        session.lineup = terrain_exchange;
        step(session);
        CHECK(terrain.requests == 1 && !lab.visible && !lab.calls[4]);
        CHECK(terrain.sent == unsigned(fault == TerrainStub::Clear));
        if (fault == TerrainStub::Clear) {
            for (unsigned n = 0; n < 12; ++n) step(session);
            CHECK(terrain.requests == 1 && terrain.hits == 6);
            step(session);
            CHECK(terrain.requests == 2 && terrain.hits == 12 && terrain.sent == 2);
        }
        CHECK(session.apply(stock, player) == 1 && session.lineup == terrain_exchange);
    }
    terrain = {};
    for (int fault = 0; fault < 6; ++fault) {
        emoto::Session session;
        bind_bike(session, fault == 1 ? 1u : 2u, fault != 2);
        session.lineup = terrain_exchange;
        if (fault == 0) { lab.driver = player; lab.mounted = ride; lab.foot = false; }
        if (fault == 3) lab.answers[2] = 1;
        if (fault == 4) world.speed = .5f;
        if (fault == 5) world.air = 0x101;
        step(session);
        CHECK(!terrain.requests && !terrain.hits && !terrain.sent);
        CHECK(session.apply(stock, player) == 1);
    }
}

void alternate_ride_receipts() {
    for (unsigned bike : {3u, 4u, 5u}) for (int fault = 0; fault < 4; ++fault) {
        world = {};
        lab = {};
        const bool legacy = fault == 1;
        world.model = expects_manchez(bike) ? ultra : light;
        world.paired = world.center_probe = true;
        lab.expected_bike = bike;
        lab.receipt_answer = lab.mask_answer = legacy ? 0 : 1;
        lab.answers[2] = lab.answers[3] = 2;
        emoto::Session session;
        session.bind(publish, publish_v2, publish_v3, publish_v3, publish_v5);
        CHECK(session.apply({7, 53, world.model, bike, 0}, player) == 1);
        CHECK(lab.registrations == 1 && !lab.suppressed && !lab.calls[3]);
        lab.foot = false;
        lab.driver = player;
        lab.mounted = ride;
        world.speed = 41.f;
        step(session);
        // Four consecutive high-speed samples with the same chase lens.
        for (unsigned frame = 1; frame <= 4; ++frame) {
            world.bike.y += .82f;
            world.camera.y += .82f;
            step(session);
            const auto& pose = lab.lit.road.v2.pose;
            CHECK(lab.calls[3] == frame + 1 && lab.suppressed == frame + 1 && lab.masked_at_pose);
            CHECK(pose.bike[1] == world.bike.y && pose.camera[1] == world.camera.y);
            CHECK(pose.speed_mps == world.speed && std::abs(pose.travel_m - .82f) < .00001f);
            CHECK(lab.fades == 1 && !lab.resets && !lab.pad_reads && !lab.pulses);
        }
        if (fault == 2) lab.mask_answer = 0;
        if (fault == 3) lab.owned = false;
        step(session);
        const bool riding = fault < 2;
        CHECK(session.ultra_trial(player).valid() == (riding && expects_manchez(bike)));
        CHECK(session.light_trial(player).valid() == (riding && bike == 3));
        CHECK(lab.visible && lab.alpha == (riding ? 1 : lab.normal_alpha));
        CHECK(lab.calls[4] == unsigned(!riding) && lab.registrations == 1);
        CHECK(lab.calls[3] == (fault == 3 ? 5u : 6u));
        CHECK(session.apply(stock, player) == 1 && lab.visible && lab.alpha == lab.normal_alpha);
    }
}

void bee_mount_receipts() {
    for (unsigned bike : {1u, 2u}) for (unsigned fault = 0; fault <= 14; ++fault) {
        emoto::Session session;
        bind_bike(session, bike, fault != 12);
        if (fault == 8) lab.answers[2] = 1; // no GPU approval yet
        if (fault == 9) lab.mask_answer = 0; // negotiated receipt lost on first hide
        step(session);
        const Request mount{8, 56, 7, bike, 0};
        if (fault == 8 || fault == 9) {
            CHECK(lab.visible && !lab.fades && lab.suppressed == unsigned(fault == 9));
            CHECK(session.apply(mount, player) == 64 && !lab.seat_calls);
            CHECK(session.apply(stock, player) == 1);
            continue;
        }
        CHECK(!lab.visible && lab.suppressed == 1);
        switch (fault) {
        case 1: lab.delay_seat = true; break;
        case 2: lab.refuse_seat = true; break;
        case 3: lab.blocked_on_restore = true; break;
        case 4: lab.hide_with_alpha = true; break;
        case 5: lab.lose_owner = true; break;
        case 6: lab.stall_seat = true; break;
        case 7: lab.mask_answer = 0; break;
        case 10: lab.reset_at_seat = true; break;
        case 11: world.ms += 121; break;
        case 13: lab.reset_at_wait = true; break;
        case 14: lab.reset_at_seat = lab.reset_at_wait = true; break;
        }
        const int result = session.apply(mount, player);
        CHECK(!session.light_trial(player).valid() && !session.ultra_trial(player).valid());
        CHECK(lab.visible && lab.rider_visible && !lab.calls[3] && lab.registrations == 1);
        if (fault == 3 || fault == 4 || fault == 7 || fault == 11) {
            CHECK(!lab.seat_calls && !wait_count && lab.alpha == lab.normal_alpha);
            CHECK(result == (fault == 3 ? 65 : fault == 4 ? 39 : 64));
        } else {
            CHECK(lab.seat_calls == 1 && wait_count == 1);
            CHECK(lab.alpha_at_seat == (fault == 12 ? lab.normal_alpha : 1));
            CHECK(lab.alpha_at_wait == lab.alpha_at_seat);
            CHECK(result == (fault == 2 || fault == 5 ? 8 : 1));
            if (fault == 2 || fault == 5 || fault == 6 || fault == 14) {
                CHECK(lab.alpha == lab.normal_alpha && lab.resets == 1);
            } else {
                // An older V5 ignores registration and receipts. Its first
                // mounted sample can still authorize the normal rider fade.
                CHECK(lab.alpha == (fault == 12 ? lab.normal_alpha : 1));
                step(session);
                CHECK(lab.alpha == 1 && lab.calls[3] == 1 && lab.fades == (fault == 10 || fault == 13 ? 2 : 1));
                CHECK((bike == 1 ? session.light_trial(player) : session.ultra_trial(player)) == ride);
            }
        }
        CHECK(session.apply(stock, player) == 1 && lab.visible && lab.alpha == lab.normal_alpha);
    }
    wait_count = 0;
}

void fallen_bee(emoto::Session& session, unsigned bike) {
    bind_bike(session, bike);
    lab.driver = player;
    lab.mounted = ride;
    lab.foot = false;
    step(session);
    CHECK(lab.alpha == 1 && lab.fades == 1);
    // Both recorded pickups started without a wheel pair. The last
    // measured vertical components were 0.221 and 0.061.
    const float up = bike == 1 ? .221f : .061f;
    const float side = std::sqrt(1.f - up * up);
    world.up = {side, 0.f, up};
    world.right = {up, 0.f, -side};
    world.wheels = 0x100;
    lab.driver = lab.mounted = {};
    lab.foot = true;
    step(session);
    CHECK(lab.calls[2] == 1 && !lab.road.grounded && !lab.sample.floor_m);
    CHECK(lab.masked_at_pose && lab.visible && lab.alpha == 1 && !lab.hides && !lab.resets);
    CHECK(!session.light_trial(player).valid() && !session.ultra_trial(player).valid());
}

void bee_pickup() {
    for (unsigned bike : {1u, 2u}) for (bool delayed : {false, true}) {
        emoto::Session session;
        fallen_bee(session, bike);
        lab.entry_pending = true;
        for (int i = 0; i < 175; ++i) { // 3.5 s, covering both pickup gaps
            if (i == (delayed ? 170 : 0)) {
                lab.entering = ride;
                lab.seat_free = false;
                lab.foot = false;
            }
            if (i == 150) {
                world.right = {1.f, 0.f, 0.f};
                world.up = {0.f, 0.f, 1.f};
            }
            if (i == 160) world.wheels = 0x101;
            step(session);
            CHECK(lab.masked_at_pose && lab.visible && lab.alpha == 1 && lab.rider_visible);
            CHECK(lab.fades == 1 && !lab.resets && !lab.hides && !lab.calls[4]);
            CHECK(lab.calls[2] == unsigned(i + 2) && lab.calls[3] == 1 && !lab.seat_calls);
            CHECK(!session.light_trial(player).valid() && !session.ultra_trial(player).valid());
            if (i < 160) CHECK(!lab.road.grounded && !lab.sample.floor_m);
        }
        lab.entry_pending = false;
        lab.entering = {};
        lab.driver = player;
        step(session); // the driver arrives one tick before the vehicle reference
        CHECK(lab.alpha == 1 && !session.light_trial(player).valid() && !session.ultra_trial(player).valid());
        lab.mounted = ride;
        step(session);
        CHECK(lab.calls[3] == 2 && lab.fades == 1 && !lab.resets && lab.alpha == 1);
        CHECK((bike == 1 ? session.light_trial(player) : session.ultra_trial(player)) == ride);
        CHECK(session.apply(stock, player) == 1 && lab.alpha == lab.normal_alpha);
    }

    for (unsigned bike : {1u, 2u}) for (unsigned fault = 0; fault <= 17; ++fault) {
        emoto::Session session;
        fallen_bee(session, bike);
        lab.entry_pending = true;
        step(session);
        CHECK(lab.alpha == 1 && lab.calls[2] == 2);
        if (fault <= 2) {
            lab.answers[2] = 1;
            step(session); // lost proof must expose the original immediately
            step(session); // a missing target cannot start a new probe
            CHECK(lab.visible && lab.alpha == lab.normal_alpha && lab.calls[2] == 3);
            lab.entering = ride;
            if (fault == 1) world.ms += 261; // 321 ms after the last acknowledgment
            if (fault == 2) world.occluded = 0x101;
            step(session);
            CHECK(lab.alpha == lab.normal_alpha && lab.fades == 1);
            lab.answers[2] = 2;
            step(session);
            if (!fault) CHECK(lab.alpha == 1 && lab.fades == 2 && lab.calls[2] == 5);
            else CHECK(lab.alpha == lab.normal_alpha && lab.calls[2] == 3);
        } else {
            switch (fault) {
            case 3: lab.entering = different; break;
            case 4: lab.owned = false; break;
            case 5: lab.passengers = 1; break;
            case 6: world.air = 0x101; break;
            case 7: world.water = 0x101; break;
            case 8: world.interior = 12; break;
            case 9: lab.driver = stranger; break;
            case 10: world.rider.x += 2.1f; break;
            case 11: lab.entering = ride; step(session); lab.entering = {}; break;
            case 12: for (int i = 0; i < 200; ++i) step(session); break;
            case 13: lab.rider_visible = false; break;
            case 14: lab.alpha = 123; break; // a different effect owns this fade
            case 15: world.speed = 1.1f; break;
            case 16: lab.seat_free = false; break;
            case 17: lab.mask_answer = 0; break;
            }
            CHECK(!lab.resets && !lab.calls[4]);
            step(session);
            CHECK(lab.visible && lab.alpha == (fault == 14 ? 123 : lab.normal_alpha));
            CHECK(lab.calls[4] == 1 && lab.fades == 1);
        }
        CHECK(!lab.seat_calls && !session.light_trial(player).valid() && !session.ultra_trial(player).valid());
        CHECK(session.apply(stock, player) == 1 && lab.visible);
    }
}

void negotiated_parked_fade() {
    for (unsigned bike : {3u, 4u, 5u}) for (unsigned fault : {0u, 1u, 2u, 3u}) {
        world = {};
        lab = {};
        world.speed = 0.f;
        world.paired = world.center_probe = true;
        world.rider = world.bike;
        world.model = expects_manchez(bike) ? ultra : light;
        lab.expected_bike = bike;
        lab.normal_alpha = lab.alpha = 255;
        lab.receipt_answer = lab.mask_answer = fault == 1 ? 0 : 1;
        lab.answers[2] = lab.answers[3] = 2;
        emoto::Session session;
        session.bind(publish, publish_v2, publish_v3, publish_v3, publish_v5);
        CHECK(session.apply({7, 53, world.model, bike, 0}, player) == 1);
        lab.foot = false;
        lab.driver = player;
        lab.mounted = ride;
        step(session);
        CHECK(lab.fades == 1 && lab.alpha == 1);
        lab.foot = true;
        lab.driver = lab.mounted = {};
        if (fault == 2) lab.mask_answer = 0;
        if (fault == 3) lab.driver = stranger;
        step(session);
        if (!fault) {
            CHECK(lab.masked_at_pose && lab.visible && lab.alpha == 1 && !lab.hides && !lab.resets);
            CHECK(!session.light_trial(player).valid() && !session.ultra_trial(player).valid());
            step(session);
            CHECK(lab.alpha == 1 && lab.fades == 1);
        } else if (fault == 1) {
            CHECK(!lab.visible && lab.hides == 1 && lab.resets == 1);
        } else {
            CHECK(lab.visible && lab.alpha == 255 && lab.resets == 1 && lab.calls[4]);
        }
        CHECK(session.apply(stock, player) == 1 && lab.visible && lab.alpha == 255);
    }
}

void bee_parked_fade() {
    for (unsigned bike : {1u, 2u}) {
        emoto::Session session;
        bind_bike(session, bike);
        step(session);
        CHECK(!lab.visible && lab.hides == 1);
        lab.entering = ride;
        step(session);
        CHECK(lab.masked_at_pose && lab.visible && lab.alpha == 1 && lab.fades == 1);
        lab.entering = {}; // cancel back to a clear seat
        step(session);
        CHECK(lab.alpha == 1 && !lab.resets && !session.light_trial(player).valid() &&
              !session.ultra_trial(player).valid());
        world.gameplay = 0x100;
        world.frame = 0.f;
        lab.photo_answer = 2;
        session.tick(player, world.ms + 10);
        CHECK(lab.photo_calls == 1 && lab.alpha == 1 && !lab.resets);
        world.gameplay = 0x101;
        world.frame = .02f;
        step(session);
        CHECK(session.apply({8, 56, 7, bike, 0}, player) == 1 && lab.alpha_at_wait == 1);
        step(session);
        lab.driver = lab.mounted = {};
        lab.foot = true;
        step(session);
        CHECK(lab.hides == 1 && lab.restores == 1 && lab.fades == 1 && !lab.resets);
        CHECK(session.apply({9, 54, 7, bike, 0}, player) == 1);
        CHECK(lab.visible && lab.alpha == lab.normal_alpha && lab.resets == 1 && !session.active());
    }
    wait_count = 0;
}

void mounted_passenger_diagnostics() {
    for (unsigned bike : {1u, 2u}) for (bool enabled : {false, true}) {
        emoto::Session session;
        bind_bike(session, bike, true, enabled);
        lab.foot = false;
        lab.mounted = ride;
        lab.driver = player;
        step(session);
        CHECK(lab.alpha == 1 && lab.suppressed == 1 && !lab.passenger_logs);

        lab.passengers = 1;
        step(session);
        step(session);
        CHECK(lab.calls[4] == 1 && lab.resets == 1 && lab.alpha == lab.normal_alpha);
        CHECK(lab.passenger_logs == (enabled ? 1u : 0u));

        lab.passengers = 0;
        lab.answers[3] = 1;
        step(session);
        CHECK(lab.alpha == lab.normal_alpha);
        lab.answers[3] = 2;
        step(session);
        CHECK(lab.alpha == 1 && lab.suppressed == 2);
        CHECK(lab.passenger_logs == (enabled ? 1u : 0u));
        CHECK(session.apply(stock, player) == 1 && lab.alpha == lab.normal_alpha);
    }
}

void mounted_focus_diagnostics() {
    for (unsigned bike : {1u, 2u}) for (bool enabled : {false, true}) {
        emoto::Session session;
        bind_bike(session, bike, true, enabled);
        lab.foot = false;
        lab.mounted = ride;
        lab.driver = player;
        step(session);
        CHECK(lab.alpha == 1 && lab.suppressed == 1);

        lab.focused = false;
        step(session);
        step(session);
        CHECK(lab.calls[4] == 1 && lab.resets == 1 && lab.alpha == lab.normal_alpha);
        CHECK(lab.pose_logs == (enabled ? 1u : 0u));
        if (enabled) CHECK(std::strstr(lab.last_pose, "gap=1 reason=window focus lost"));

        lab.focused = true;
        lab.answers[3] = 1;
        step(session);
        CHECK(lab.alpha == lab.normal_alpha && lab.pose_logs == (enabled ? 1u : 0u));
        lab.answers[3] = 2;
        step(session);
        CHECK(lab.alpha == 1 && lab.suppressed == 2 && lab.pose_logs == (enabled ? 2u : 0u));
        if (enabled) CHECK(std::strstr(lab.last_pose, "gap=1 reason=mask confirmed") &&
                           std::strstr(lab.last_pose, "elapsed_ms=60"));
        CHECK(session.apply(stock, player) == 1 && lab.alpha == lab.normal_alpha);
    }
}

void mounted_pose_diagnostics() {
    for (bool enabled : {false, true}) {
        emoto::Session session;
        bind_bike(session, 1, true, enabled);
        lab.telemetry = !enabled; // sampled at spawn
        lab.foot = false;
        lab.mounted = ride;
        lab.driver = player;
        step(session);
        CHECK(lab.suppressed == 1 && lab.alpha == 1 && !lab.pose_logs);

        // A single invalid lens tick still releases the chassis immediately.
        world.fov = 0.f;
        step(session);
        CHECK(lab.resets == 1 && lab.calls[4] == 1 && lab.alpha == lab.normal_alpha);
        CHECK(!session.light_trial(player).valid() && lab.pose_logs == (enabled ? 1u : 0u));
        if (enabled) CHECK(std::strstr(lab.last_pose, "spawn 7 / gap=1 reason=camera transform"));
        world.fov = 65.f;
        lab.answers[3] = 1; // a probe cannot hide or report recovery
        step(session);
        CHECK(lab.fades == 1 && lab.suppressed == 1 && lab.pose_logs == (enabled ? 1u : 0u));
        lab.answers[3] = 2;
        lab.mask_answer = 0;
        step(session);
        CHECK(lab.alpha == lab.normal_alpha && lab.pose_logs == (enabled ? 1u : 0u));
        lab.mask_answer = 1;
        step(session);
        CHECK(session.light_trial(player) == ride && lab.pose_logs == (enabled ? 2u : 0u));
        if (enabled) CHECK(std::strstr(lab.last_pose, "gap=1 reason=mask confirmed") &&
                           std::strstr(lab.last_pose, "elapsed_ms=60"));

        world.gameplay = 0x100;
        world.cockpit = 0x101;
        step(session);
        step(session);
        CHECK(lab.alpha == lab.normal_alpha && lab.pose_logs == (enabled ? 3u : 0u));
        if (enabled) CHECK(std::strstr(lab.last_pose, "gap=2 reason=protected camera"));
        world.gameplay = 0x101;
        world.cockpit = 0x100;
        step(session);
        CHECK(lab.alpha == 1 && lab.pose_logs == (enabled ? 4u : 0u));
        if (enabled) CHECK(std::strstr(lab.last_pose, "elapsed_ms=40"));
        for (int gap = 3; gap <= 32; ++gap) {
            world.fov = 0.f;
            step(session);
            CHECK(lab.alpha == lab.normal_alpha);
            world.fov = 65.f;
            step(session);
            CHECK(lab.alpha == 1);
        }
        CHECK(lab.pose_logs == (enabled ? 10u : 0u));
        if (enabled) CHECK(std::strstr(lab.last_pose, "gap=16 reason=mask confirmed"));
        CHECK(session.apply(stock, player) == 1 && lab.alpha == lab.normal_alpha);
    }
}

void idle_orbit() {
    for (unsigned bike : {1u, 2u, 3u, 4u, 5u}) for (bool mounted : {false, true})
    for (int fault = 0; fault < (bike <= 2 ? 14 : 16); ++fault) {
        emoto::Session session;
        bind_bike(session, bike, fault != 15);
        // A legacy bridge can acknowledge command 8 without committing
        // to per-pose receipts. That alone cannot qualify Volta or Ember.
        if (fault == 15) lab.mask_answer = 1;
        if (mounted) {
            lab.foot = false;
            lab.mounted = ride;
            lab.driver = player;
        }
        step(session);
        CHECK(lab.suppressed == 1);
        lab.photo_answer = 2;
        world.gameplay = 0x100;
        world.idle = 0x101;
        world.cinematic = 0x101; // flags need not be mutually exclusive
        world.camera.y = 18.f;
        world.ms += 35;
        switch (fault) {
        case 1: world.cockpit = 0x101; break;
        case 2: world.idle = 0x100; world.playing = 0x100; break;
        case 3: world.speed = .2f; break;
        case 4: world.camera.y = 19.5f; break;
        case 5: world.bike.x += .010f; break;
        case 6: world.aiming = 0x101; break;
        case 7: lab.owned = false; break;
        case 8: world.faded_in = 0x100; break;
        case 9: world.missing = 0xE140157F368C1995ull; break;
        case 10: world.frame = 0.f; break;
        case 11: lab.photo_answer = 0; break;
        case 12: lab.mask_answer = 0; break;
        case 13: lab.focused = false; break;
        case 14: world.loading = 0x101; break;
        }
        step(session);
        if (!fault) {
            CHECK(lab.photo_calls == 1 && lab.suppressed == 2 && !lab.calls[4]);
            world.camera.y = 15.f;
            world.bike.x += .003f;
            // Continue past the 120 ms seat deadline, even when the
            // broader cinematic flag drops during the automatic orbit.
            world.cinematic = 0x100;
            for (int i = 0; i < 12; ++i) step(session);
            CHECK(lab.photo_calls == 13 && lab.suppressed == 14 && !lab.calls[4]);
            CHECK(!lab.restores && !lab.resets && !session.light_trial(player).valid() &&
                  !session.ultra_trial(player).valid());
            world.gameplay = 0x101;
            world.idle = 0x100;
            step(session);
            CHECK(!lab.calls[4] && lab.suppressed == 15 && lab.calls[mounted ? 3 : 2] == 2);
            CHECK(!lab.restores && !lab.resets && lab.hides + lab.fades == 1);
        } else {
            CHECK(lab.photo_calls == unsigned(fault == 11 || fault == 12));
            CHECK(lab.calls[4] && lab.visible && lab.alpha == lab.normal_alpha);
        }
        CHECK(session.apply(stock, player) == 1);
    }
}

void live_exterior_cinema() {
    // Every model needs a real hide receipt on the preceding pose
    // and each cinema pose.
    for (unsigned bike : {1u, 2u, 3u, 4u, 5u}) for (bool mounted : {false, true}) {
        world = {};
        lab = {};
        world.model = expects_manchez(bike) ? ultra : light;
        world.speed = 0.f;
        world.paired = world.center_probe = true;
        world.rider = world.bike;
        lab.expected_bike = bike;
        lab.receipt_answer = lab.mask_answer = 1;
        lab.answers[2] = lab.answers[3] = 2;
        emoto::Session session;
        session.bind(publish, publish_v2, publish_v3, publish_v3, publish_v5);
        CHECK(session.apply({7, 53, world.model, bike, 0}, player) == 1);
        if (mounted) {
            lab.foot = false;
            lab.mounted = ride;
            lab.driver = player;
        }
        step(session);
        CHECK(lab.suppressed == 1);
        world.gameplay = 0x100;
        world.cinematic = 0x101;
        world.frame = .002548f;
        world.system_step = .025476f;
        world.camera.y = mounted ? 12.f : -60.f;
        if (mounted) {
            world.bike.y += .10f;
            world.speed = 20.f;
        }
        world.ms += 5;
        session.tick(player, world.ms + 20);
        const auto& pose = lab.lit.road.v2.pose;
        CHECK(lab.calls[mounted ? 3 : 2] == 2 && lab.suppressed == 2 && !lab.photo_calls);
        CHECK(lab.masked_at_pose && pose.bike[1] == world.bike.y && pose.camera[1] == world.camera.y);
        CHECK(pose.speed_mps == world.speed && (mounted ? pose.travel_m > .09f : pose.travel_m == 0.f));
        world.frame = world.system_step = .02f;
        world.ms += 20;
        world.camera.y += 1.f;
        session.tick(player, world.ms + 20);
        CHECK(lab.suppressed == 3 && !lab.calls[4] && pose.camera[1] == world.camera.y);
        CHECK(lab.hides == (mounted ? 0 : 1) && lab.fades == (mounted ? 1 : 0));
        world.gameplay = 0x101;
        world.cinematic = 0x100;
        world.ms += 20;
        session.tick(player, world.ms + 20);
        CHECK(lab.suppressed == 4 && !lab.calls[4] && !lab.photo_calls);
        CHECK(session.apply(stock, player) == 1);
    }
    for (int fault = 0; fault <= 24; ++fault) {
        emoto::Session session;
        bind_bike(session, 2, fault != 20);
        if (fault != 0) step(session); // cannot acquire from cinema
        world.gameplay = 0x100;
        world.cinematic = 0x101;
        switch (fault) {
        case 1: world.cinematic = 0x102; break;
        case 2: world.frame = 0.f; break;
        case 3: world.cockpit = 0x101; break;
        case 4: world.first_aim = 0x101; break;
        case 5: world.aiming = 0x101; break;
        case 6: world.loading = 0x101; break;
        case 7: world.switching = 0x101; break;
        case 8: world.fading_in = 0x101; break;
        case 9: world.fading_out = 0x101; break;
        case 10: world.playing = 0x100; break;
        case 11: world.system_step = nan_value; break;
        case 12: world.camera.y = 45.f; break;
        case 13: world.camera.y = 19.75f; break;
        case 14: world.camera.x = 60.f; break;
        case 15: world.interior = 4; break;
        case 16: world.upper_interior = 4; break;
        case 17: world.ms += 200; break;
        case 18: world.missing = 0xAD6886E212DF34E0ull; break;
        case 19: lab.owned = false; break;
        case 21: world.speed = 10.f; break;
        case 22: lab.visible = true; break;
        case 23: lab.answers[2] = 1; break;
        case 24: lab.mask_answer = 0; break;
        }
        step(session);
        CHECK(lab.visible && lab.calls[4] && !lab.photo_calls);
        CHECK(lab.calls[2] == (fault == 0 ? 0u : fault >= 23 ? 2u : 1u));
        CHECK(session.apply(stock, player) == 1);
    }
}

void airborne_camera_handoff() {
    // Ember replay: the exterior cinema flag drops for about 530 ms while
    // the bike pitches through vertical. The simulation advances ~12 ms per
    // 29 ms of wall time. A static studio pose would leave the rider behind.
    enum Case {
        Complete, Expired, NoCinema, GroundedCinema, Landed, Idle, Aiming,
        Cockpit, OffScreen, Loading, Stale, Teleport, LostOwner, NewPlayer, LostSeat,
        LostPose, LostMask, FailedSeed, ReturnedToGameplay, Orbit, CutAway, BadLens,
        FocusLost, OtherVehicle, Passenger, FadeOut
    };
    for (Case test : {Complete, Expired, NoCinema, GroundedCinema, Landed, Idle, Aiming,
                      Cockpit, OffScreen, Loading, Stale, Teleport, LostOwner, NewPlayer, LostSeat,
                      LostPose, LostMask, FailedSeed, ReturnedToGameplay, Orbit, CutAway, BadLens,
                      FocusLost, OtherVehicle, Passenger, FadeOut}) {
        emoto::Session session;
        bind_bike(session, 4);
        lab.foot = false;
        lab.mounted = ride;
        lab.driver = player;
        lab.photo_answer = 2; // A frozen hold would succeed if requested.
        world.speed = 36.f;
        world.air = 0x101;
        world.wheels = 0x100;
        step(session);
        CHECK(lab.calls[3] == 1 && lab.suppressed == 1 && lab.alpha == 1);
        uint64_t wall = world.ms;
        world.frame = .011687f;
        world.system_step = .028929f;
        world.gameplay = 0x100;
        // Keep the attitude continuous in rejection cases so a torn pose
        // cannot stand in for the individual guard each one exercises.
        const bool flip = test == Complete || test == ReturnedToGameplay || test == Orbit;
        const float initial = flip ? 4.05f : 0.f;
        const auto advance = [&](unsigned ms, float angle) {
            wall += ms;
            world.ms += 12;
            world.bike.y += world.speed * .012f;
            world.camera.y = world.bike.y - 5.f;
            if (test == Orbit) {
                // Synthetic orbit during the observed 530 ms gap. Keep the lens
                // centred on this bike while yaw, roll and FOV change each tick.
                const float turn = angle - initial;
                world.rot = {-std::atan(.2f), .12f * turn, turn};
                world.camera.x = world.bike.x + 5.f * std::sin(turn);
                world.camera.y = world.bike.y - 5.f * std::cos(turn);
                world.fov = 62.f - 8.f * turn;
            }
            world.forward = {0.f, std::cos(angle), std::sin(angle)};
            world.up = {0.f, -std::sin(angle), std::cos(angle)};
            session.tick(lab.actor, wall);
        };
        const auto accepted = [&](unsigned ms, float angle) {
            const unsigned poses = lab.calls[3], receipts = lab.suppressed;
            advance(ms, angle);
            CHECK(lab.calls[3] == poses + 1 && lab.suppressed == receipts + 1);
            CHECK(!lab.calls[2] && !lab.calls[4] && !lab.calls[5] && !lab.photo_calls);
            CHECK(lab.masked_at_pose && lab.alpha == 1 && lab.fades == 1 && !lab.resets);
            CHECK(lab.visible && lab.rider_visible && !lab.hides && !lab.restores);
            const auto& pose = lab.lit.road.v2.pose;
            CHECK(pose.bike[1] == world.bike.y && pose.camera[1] == world.camera.y);
            CHECK(std::abs(pose.up[2] - world.up.z) < .00001f && pose.speed_mps == world.speed);
            CHECK(!(world.air & 0xff) || lab.lit.road.grounded == 0.f);
            if (test == Orbit) {
                CHECK(pose.camera[0] == world.camera.x && pose.fov_deg == world.fov);
                const float level = std::cos(world.rot.x);
                CHECK(std::abs(pose.camera_forward[0] + std::sin(world.rot.z) * level) < .00001f);
                CHECK(std::abs(pose.camera_right[2] + std::sin(world.rot.y) * level) < .00001f);
            }
        };
        if (test != NoCinema) {
            world.cinematic = 0x101;
            if (test == GroundedCinema) {
                world.air = 0x100;
                world.wheels = 0x101;
            }
            if (test == FailedSeed) {
                lab.mask_answer = 0;
                advance(29, initial);
                CHECK(lab.calls[3] == 2 && lab.suppressed == 2 && lab.calls[4] == 1);
                CHECK(lab.alpha == lab.normal_alpha && !lab.photo_calls);
                lab.mask_answer = 1;
            } else accepted(29, initial);
            world.cinematic = 0x100;
            world.air = 0x101;
            world.wheels = 0x100;
        }
        if (flip) {
            const auto started = wall;
            for (unsigned i = 1; i <= 18; ++i)
                accepted(i == 18 ? 37 : 29, initial + .055f * static_cast<float>(i));
            CHECK(wall - started == 530);
            world.gameplay = 0x101;
            accepted(29, 5.10f);
            if (test == Complete || test == Orbit) {
                CHECK(session.ultra_trial(player) == ride);
                CHECK(session.apply(stock, player) == 1 && lab.alpha == lab.normal_alpha);
                continue;
            }
            // A fresh gameplay sample closes the window even before expiry.
            world.gameplay = 0x100;
        }
        if (test == Expired) {
            // Each pose is recent. Only the explicit cinema seed is old.
            for (unsigned i = 0; i < 25; ++i) accepted(30, initial);
        }
        // A receipt inside the transition is no authority to cross a later
        // camera cut, focus loss or vehicle change, even on the very next tick.
        if (test == CutAway || test == BadLens || test == FocusLost ||
            test == OtherVehicle || test == Passenger || test == FadeOut)
            accepted(29, initial);
        switch (test) {
        case CutAway: world.rot.z = 2.f * half_pi; break; // same position, bike behind camera
        case BadLens: world.fov = nan_value; break;
        case FocusLost: lab.focused = false; break;
        case OtherVehicle: lab.mounted = different; break;
        case Passenger: lab.passengers = 1; break;
        case FadeOut: world.fading_out = 0x101; break;
        case Landed: world.air = 0x100; world.wheels = 0x101; break;
        case Idle: world.idle = 0x101; break;
        case Aiming: world.aiming = 0x101; break;
        case Cockpit: world.cockpit = 0x101; break;
        case OffScreen: world.camera.x += 40.f; break;
        case Loading: world.loading = 0x101; break;
        case Teleport: world.bike.y += 20.f; break; // lens still frames the bike
        case LostOwner: lab.owned = false; break;
        case NewPlayer: lab.actor = stranger; break;
        case LostSeat: lab.driver = stranger; break;
        case LostPose: lab.answers[3] = 1; break;
        case LostMask: lab.mask_answer = 0; break;
        default: break;
        }
        const unsigned poses = lab.calls[3], receipts = lab.suppressed;
        advance(test == Stale ? 121 : 29, flip ? 5.15f : initial);
        CHECK(lab.calls[3] == poses + unsigned(test == LostPose || test == LostMask));
        CHECK(lab.suppressed == receipts + unsigned(test == LostMask));
        CHECK(lab.visible && lab.alpha == lab.normal_alpha && lab.resets == 1);
        CHECK(lab.calls[4] && !lab.photo_calls && !session.ultra_trial(player).valid());
        CHECK(session.apply(stock, player) == 1 && !session.active());
    }
}

void airborne_empty_seat() {
    // The driver and vehicle handles can both clear before the rider is
    // on foot. Only the moving, empty bike should survive those frames.
    enum Case { Park, Expire, Stale, NoMask, Ground, GroundSeed, Legacy, Driver, VehicleSwap,
                SeatTaken, NoPose, Teleport, NoTravel };
    for (Case test : {Park, Expire, Stale, NoMask, Ground, GroundSeed, Legacy, Driver, VehicleSwap,
                      SeatTaken, NoPose, Teleport, NoTravel}) {
        emoto::Session session;
        bind_bike(session, 4, test != Legacy);
        lab.mask_answer = 1; // A legacy command 8 reply cannot replace negotiation.
        lab.foot = false;
        lab.driver = player;
        lab.mounted = ride;
        world.speed = 36.f;
        world.air = 0x101;
        world.wheels = 0x100;
        const auto advance = [&](unsigned ms, float roll) {
            world.ms += ms;
            world.frame = world.system_step = static_cast<float>(ms) * .001f;
            world.bike.y += world.speed * world.frame;
            world.camera.y = world.bike.y - 5.f;
            world.rider = world.bike;
            world.right = {std::cos(roll), 0.f, -std::sin(roll)};
            world.up = {std::sin(roll), 0.f, std::cos(roll)};
            session.tick(player, world.ms);
        };
        step(session);
        if (test == GroundSeed) world.air = 0x100;
        advance(20, .2f);
        world.air = 0x101;
        CHECK(lab.calls[3] == 2 && lab.suppressed == 2 && lab.travelled > .7f);
        CHECK(session.ultra_trial(player) == ride && lab.alpha == 1);
        const auto mounted_at = world.ms;
        lab.driver = lab.mounted = {};
        const auto unoccupied = [&](unsigned ms, float roll) {
            const auto before = lab.calls[2], receipts = lab.suppressed;
            advance(ms, roll);
            CHECK(lab.calls[2] == before + 1 && lab.calls[3] == 2 && lab.suppressed == receipts + 1);
            CHECK(!lab.calls[4] && !lab.calls[5] && !lab.photo_calls && lab.masked_at_pose);
            CHECK(lab.visible && lab.rider_visible && lab.alpha == 1 && lab.fades == 1);
            CHECK(!lab.hides && !lab.resets && !lab.restores && !session.ultra_trial(player).valid());
            const auto& pose = lab.lit.road.v2.pose;
            CHECK(pose.bike[1] == world.bike.y && pose.camera[1] == world.camera.y);
            CHECK(std::abs(pose.up[2] - world.up.z) < .00001f && pose.travel_m > .01f);
            CHECK(lab.lit.road.grounded == 0.f);
        };
        if (test == Park || test == Expire) {
            unoccupied(67, .7f);
            unoccupied(67, 1.2f);
            unoccupied(67, 1.7f);
            unoccupied(39, 2.f);
            CHECK(world.ms - mounted_at == 240);
            if (test == Park) {
                lab.foot = true;
                unoccupied(20, 2.1f); // ordinary unattended pose after the deadline
                CHECK(session.apply(stock, player) == 1 && lab.alpha == lab.normal_alpha);
                continue;
            }
        }
        switch (test) {
        case NoMask: lab.mask_answer = 0; break;
        case Ground: world.air = 0x100; break; // losing wheel contact alone is insufficient
        case Driver: lab.driver = stranger; break;
        case VehicleSwap: lab.mounted = different; break;
        case SeatTaken: lab.seat_free = false; break;
        case NoPose: lab.answers[2] = 1; break;
        case Teleport: world.bike.y += 40.f; break;
        case NoTravel: world.bike.y -= world.speed * .020f; break;
        default: break;
        }
        const auto before = lab.calls[2], receipts = lab.suppressed;
        advance(test == Stale ? 68 : 20, test == Expire ? 2.1f : .3f);
        CHECK(lab.calls[2] == before + unsigned(test == NoPose || test == NoMask));
        CHECK(lab.suppressed == receipts + unsigned(test == NoMask) && lab.calls[3] == 2);
        CHECK(!lab.photo_calls && !lab.hides && lab.fades == 1 && lab.alpha == lab.normal_alpha);
        CHECK(!session.ultra_trial(player).valid() && session.apply(stock, player) == 1);
    }
}

void bee_close_exit() {
    enum Case { Park, Timeout, FirstPose, Stale, Legacy, Rejected, MaskLost, Driver,
                Passenger, Reserved, ChangedRide, Entering, OwnerLost, Moving, NoContact,
                Cockpit, Aiming, UnknownLens, TooFar, NoEntryCheck };
    for (unsigned bike : {1u, 2u}) for (Case test : {
        Park, Timeout, FirstPose, Stale, Legacy, Rejected, MaskLost, Driver,
        Passenger, Reserved, ChangedRide, Entering, OwnerLost, Moving, NoContact,
        Cockpit, Aiming, UnknownLens, TooFar, NoEntryCheck
    }) {
        emoto::Session session;
        bind_bike(session, bike, test != Legacy);
        lab.mask_answer = 1; // Legacy cannot negotiate receipts by answering command 8 alone.
        lab.foot = false;
        lab.driver = player;
        lab.mounted = ride;
        step(session);
        CHECK(lab.alpha == 1 && lab.calls[3] == 1 && lab.suppressed == 1);
        lab.driver = lab.mounted = {}; // ejected, still off foot
        if (test != FirstPose) {
            step(session);
            CHECK(lab.calls[2] == 1 && lab.suppressed == 2 && !lab.resets);
        }
        world.camera = {10.f, 18.8f, 5.9f}; // 1.5 m from the empty chassis
        switch (test) {
        case Stale: world.ms += 48; break; // 68 ms since the last acknowledgment
        case Rejected: lab.answers[2] = 1; break;
        case MaskLost: lab.mask_answer = 0; break;
        case Driver: lab.driver = stranger; break;
        case Passenger: lab.passengers = 1; break;
        case Reserved: lab.seat_free = false; break;
        case ChangedRide: lab.mounted = different; break;
        case Entering: lab.entering = ride; break;
        case OwnerLost: lab.owned = false; break;
        case Moving: world.speed = .11f; break;
        case NoContact: world.wheels = 0x100; break;
        case Cockpit: world.cockpit = 0x101; break;
        case Aiming: world.aiming = 0x101; break;
        case UnknownLens: world.fov = nan_value; break;
        case TooFar: world.rider.x += 2.1f; break;
        case NoEntryCheck: world.missing = 0xA8DDB87144F9D4D4ull; break;
        default: break;
        }
        step(session);
        CHECK(lab.visible && lab.rider_visible && !lab.photo_calls && !lab.hides && !lab.seat_calls);
        CHECK(!session.light_trial(player).valid() && !session.ultra_trial(player).valid());
        if (test == Park || test == Timeout) {
            CHECK(lab.calls[2] == 2 && lab.suppressed == 3 && lab.alpha == 1 && !lab.resets);
            CHECK(lab.lit.road.v2.pose.camera[1] == world.camera.y);
            if (test == Park) lab.foot = true;
            world.camera.y = 19.5f;
            for (int i = 0; i < 66; ++i) step(session); // 1340 ms from exit
            CHECK(lab.alpha == 1 && !lab.resets && lab.calls[2] == 68);
            CHECK(lab.lit.road.v2.pose.camera[1] == world.camera.y);
            step(session);
            if (test == Park) {
                CHECK(lab.alpha == 1 && !lab.calls[4] && lab.calls[2] == 69);
                CHECK(session.apply(stock, player) == 1 && lab.alpha == lab.normal_alpha);
                continue;
            }
        }
        CHECK(lab.alpha == lab.normal_alpha && lab.calls[4] && lab.resets == 1);
        CHECK(session.apply(stock, player) == 1);
    }
}

void bee_close_ride() {
    for (unsigned bike : {1u, 2u}) {
        emoto::Session session;
        bind_bike(session, bike);
        step(session);
        CHECK(!lab.visible && lab.hides == 1);
        // Reproduce a side-on wall pullback starting in the seat yield.
        // Submit the first rider pose immediately, as the story loop does.
        lab.during_wait = [] {
            world.ms += 26;
            world.camera = {10.5f, 20.f, 5.7f};
            world.rot.z = half_pi;
            world.speed = .118f;
        };
        CHECK(session.apply({8, 56, 7, bike, 0}, player) == 1);
        CHECK(lab.alpha_at_seat == 1 && lab.alpha_at_wait == 1 && lab.alpha == 1);
        CHECK(!session.light_trial(player).valid() && !session.ultra_trial(player).valid());
        const auto receipts = lab.suppressed;
        world.occluded = 0x101; // the faded chassis itself is not proof
        for (unsigned i = 0; i <= 33; ++i) {
            if (i) {
                world.ms += 20;
                world.bike.y += .00236f;
                world.camera.y = world.bike.y;
                world.camera.x += .03f;
            }
            session.tick(player, world.ms);
            const auto& pose = lab.lit.road.v2.pose;
            CHECK(lab.calls[3] == i + 1 && lab.suppressed == receipts + i + 1);
            CHECK(lab.masked_at_pose && lab.visible && lab.rider_visible && lab.alpha == 1);
            CHECK(lab.fades == 1 && !lab.resets && !lab.calls[4] && !lab.photo_calls);
            CHECK(pose.camera[0] == world.camera.x && pose.camera_forward[0] < -.999f);
            CHECK(pose.bike[1] == world.bike.y && (!i || pose.travel_m > .002f));
            CHECK((bike == 1 ? session.light_trial(player) : session.ultra_trial(player)) == ride);
        }
        // Return to chase and pull in again during motion.
        world.rot = {};
        world.speed = 6.f;
        for (float behind : {4.f, 1.f, 4.f}) {
            world.bike.y += .12f;
            world.camera = {world.bike.x, world.bike.y - behind, 5.9f};
            step(session);
            CHECK(lab.masked_at_pose && lab.alpha == 1 && !lab.resets && !lab.calls[4]);
            CHECK(lab.sample.pose.camera[1] == world.camera.y && lab.travelled > .11f);
        }
        CHECK(lab.calls[3] == 37 && lab.suppressed == receipts + 37 && lab.seat_calls == 1);
        CHECK(session.apply(stock, player) == 1 && lab.visible && lab.alpha == lab.normal_alpha);
        CHECK(lab.resets == 1 && lab.hides == 1 && lab.restores == 1 && lab.rider_visible);
    }
    enum Fault { Unmasked, Legacy, Stale, Cockpit, Centerline, LookingAway, Aim, Interior,
                 LensInside, Loading, Airborne, Teleport, Passenger, OtherFade, LostRider,
                 Probe, MaskLost, DriverLeft, VehicleChanged };
    for (unsigned bike : {1u, 2u, 3u, 4u, 5u}) for (Fault fault : {
        Unmasked, Legacy, Stale, Cockpit, Centerline, LookingAway, Aim, Interior,
        LensInside, Loading, Airborne, Teleport, Passenger, OtherFade, LostRider,
        Probe, MaskLost, DriverLeft, VehicleChanged
    }) {
        emoto::Session session;
        bind_bike(session, bike, fault != Legacy);
        lab.mask_answer = 1;
        lab.foot = false;
        lab.driver = player;
        lab.mounted = ride;
        if (fault != Unmasked) step(session);
        world.camera = {9.4f, 20.f, 5.8f};
        world.rot.z = -half_pi;
        switch (fault) {
        case Stale: world.ms += 101; break;
        case Cockpit: world.cockpit = 0x101; break;
        case Centerline: world.camera.x = 9.85f; break;
        case LookingAway: world.rot.z = half_pi; break;
        case Aim: world.aiming = 0x101; break;
        case Interior: world.interior = 4; break;
        case LensInside: world.upper_interior = 4; break;
        case Loading: world.loading = 0x101; break;
        case Airborne: world.air = 0x101; break;
        case Teleport: world.bike.y += 1.f; world.camera.y += 1.f; break;
        case Passenger: lab.passengers = 1; break;
        case OtherFade: lab.alpha = 127; break;
        case LostRider: lab.rider_visible = false; break;
        case Probe: lab.answers[3] = 1; break;
        case MaskLost: lab.mask_answer = 0; break;
        case DriverLeft: lab.during_pose = [] { lab.driver = {}; }; break;
        case VehicleChanged: lab.during_pose = [] { lab.mounted = different; }; break;
        default: break;
        }
        const auto poses = lab.calls[3], receipts = lab.suppressed;
        step(session);
        const bool submitted = bike <= 2 &&
            (fault == Probe || fault == MaskLost || fault == DriverLeft || fault == VehicleChanged);
        CHECK(lab.calls[3] == poses + unsigned(submitted));
        CHECK(lab.suppressed == receipts + unsigned(submitted && fault == MaskLost));
        CHECK(!lab.photo_calls && !lab.hides && lab.visible && lab.calls[4] == 1);
        CHECK(lab.alpha == (fault == OtherFade ? 127 : lab.normal_alpha));
        CHECK(lab.fades == int(fault != Unmasked) && !lab.seat_calls);
        CHECK(!session.light_trial(player).valid() && !session.ultra_trial(player).valid());
        CHECK(session.apply(stock, player) == 1);
    }
}

void parked_inspection() {
    for (unsigned bike : {1u, 2u}) for (int fault = 0; fault <= 12; ++fault) {
        emoto::Session session;
        bind_bike(session, bike, fault != 3);
        if (fault == 2) {
            lab.foot = false;
            lab.driver = player;
            lab.mounted = ride;
        }
        if (fault != 1) step(session);
        world.camera = {10.f, 19.5f, 5.9f};
        switch (fault) {
        case 1: break; // no initial acquisition at close range
        case 2: break; // rider cockpit remains excluded
        case 3: break; // no acknowledged mask
        case 4: world.camera = world.bike; break;
        case 5: world.first_aim = 0x101; break;
        case 6: world.aiming = 0x101; break;
        case 7: world.speed = 2.f; break;
        case 8: world.switching = 0x101; break;
        case 9: lab.owned = false; break;
        case 10: world.ms += 200; break;
        case 11: lab.mask_answer = 0; break;
        case 12: lab.answers[2] = 1; break;
        }
        step(session);
        if (!fault) {
            CHECK(!lab.visible && lab.hides == 1 && lab.suppressed == 2 && !lab.photo_calls);
            CHECK(lab.lit.road.v2.pose.camera[1] == world.camera.y);
            world.camera.y = 20.5f; // off-axis while walking past
            step(session);
            world.camera.y = 15.f;
            step(session);
            CHECK(lab.calls[2] == 4 && lab.suppressed == 4 && !lab.restores && !lab.calls[4]);
        } else {
            CHECK(lab.visible && lab.alpha == lab.normal_alpha && lab.calls[4] && !lab.photo_calls);
            CHECK(lab.calls[2] == (fault == 1 || fault == 2 ? 0u : fault >= 11 ? 2u : 1u));
        }
        CHECK(session.apply(stock, player) == 1);
    }
}

void frozen_studio() {
    for (bool riding : {false, true}) for (unsigned fault = 0; fault < 18; ++fault) {
        emoto::Session session;
        confirmed_ember(session);
        if (riding) {
            lab.foot = false;
            lab.mounted = ride;
            lab.driver = player;
            step(session);
            CHECK(lab.visible && lab.alpha == 1 && lab.suppressed == 2);
        }
        const unsigned receipts = lab.suppressed;
        world.gameplay = 0x100;
        world.frame = 0.f;
        world.camera = {10, 19.5f, 5}; // closer than the gameplay cockpit limit
        lab.photo_answer = 2;
        switch (fault) {
        case 1: lab.photo_answer = 0; break;
        case 2: lab.photo_answer = 1; break;
        case 3: world.cinematic = 0x101; break;
        case 4: world.idle = 0x101; break;
        case 5: world.cockpit = 0x101; break;
        case 6: world.faded_in = 0x100; break;
        case 7: world.first_aim = 0x101; break;
        case 8: world.bike.x += .5f; break;
        case 9: world.fov = 0.f; break;
        case 10: lab.owned = false; break;
        case 11: lab.focused = false; break;
        case 12: world.gameplay = 0x101; break;
        case 13: world.ms += 20; world.frame = .02f; world.speed = 4.f; break;
        case 14: world.ms += 20; world.frame = .02f; world.bike.x += .004f; break;
        case 15: world.aiming = 0x101; break;
        case 16: world.missing = 0xCE552407408387F8ull; break;
        case 17: world.frame = nan_value; break;
        }
        session.tick(player, world.ms + 50);
        CHECK(lab.calls[2] == 1 && lab.calls[3] == unsigned(riding));
        if (!fault) {
            world.camera.y = 17.f;
            session.tick(player, world.ms + 5000);
            CHECK(lab.photo_calls == 2 && lab.suppressed == receipts + 2 && !lab.calls[4]);
            CHECK(!session.ultra_trial(player).valid());
            CHECK(riding ? lab.visible && lab.alpha == 1 : !lab.visible);
            world.frame = .02f;
            world.gameplay = 0x101;
            world.ms += 20;
            session.tick(player, world.ms + 5000);
            CHECK(lab.suppressed == receipts + 3 && lab.photo_calls == 2 && !lab.calls[4]);
            CHECK(session.ultra_trial(player).valid() == riding);
        } else {
            CHECK(lab.photo_calls == unsigned(fault <= 2) && lab.suppressed == receipts);
            CHECK(lab.visible && !lab.alpha && lab.calls[4] == 1);
        }
        CHECK(session.apply(stock, player) == 1 && lab.visible && !lab.alpha);
    }
}

void studio_orbit() {
    {
        emoto::Session session;
        confirmed_ember(session);
        world.camera.y = 24.f; // behind the gameplay camera for two ticks
        step(session);
        step(session);
        world.camera.y = 15.f;
        step(session);
        CHECK(!lab.calls[4] && lab.suppressed == 4 && !lab.visible);
        CHECK(session.apply(stock, player) == 1);
    }
    {
        emoto::Session session;
        confirmed_ember(session);
        lab.photo_answer = 2;
        world.frame = 0.f;
        lab.pause_edge_ms = world.ms;
        session.tick(player, world.ms + 20); // pause precedes camera switch
        CHECK(lab.photo_calls == 1 && !lab.visible && !lab.calls[4]);
        world.gameplay = 0x100;
        world.camera.y = 19.5f;
        session.tick(player, world.ms + 40);
        CHECK(lab.photo_calls == 2 && !lab.visible && !lab.calls[4]);
        CHECK(session.apply(stock, player) == 1 && !session.active());
    }
    for (bool slowed : {false, true}) {
        emoto::Session session;
        confirmed_ember(session);
        world.gameplay = 0x100;
        lab.photo_answer = 2;
        world.frame = slowed ? .00001f : .02f;
        world.speed = slowed ? 15.f : .02f;
        world.camera.y = 21.f; // facing away while framing
        step(session);
        world.camera.y = 18.f;
        step(session);
        CHECK(lab.photo_calls == 2 && !lab.visible && !lab.calls[4] && lab.calls[2] == 1);
        // Drift is measured against the confirmed game pose. It cannot
        // accumulate even if each successive shift is below tolerance.
        const float drift = slowed ? .015f : .0015f;
        world.bike.x += drift;
        step(session);
        CHECK(lab.photo_calls == 3 && !lab.visible);
        world.bike.x += drift;
        step(session);
        CHECK(lab.photo_calls == 3 && lab.visible && lab.calls[4] == 1);
        CHECK(session.apply(stock, player) == 1 && !session.active());
    }
}

void impact_and_refit() {
    for (int scenario = 0; scenario < 6; ++scenario) {
        world = {};
        lab = {};
        lab.script_only = true;
        lab.expected_bike = 2;
        world.model = ultra;
        lab.alpha = lab.normal_alpha = 255;
        emoto::Session session;
        session.bind(publish, publish_v2);
        CHECK(session.apply({7, 53, ultra, 2, 0}, player) == 1);
        lab.driver = player;
        lab.foot = false;
        lab.mounted = ride;
        lab.answers[3] = 2;
        step(session);
        CHECK(lab.alpha == 1 && lab.fades == 1);
        for (auto op : {10u, 11u, 13u, 20u, 23u, 40u, 57u, 58u}) CHECK(session.before_request(op));
        CHECK(!lab.calls[4] && !lab.resets);
        if (scenario == 0) {
            // A repair restored stock opacity without a seat change.
            lab.alpha = 255;
            step(session);
            CHECK(lab.alpha == 1 && lab.fades == 2 && lab.rider_visible);
            step(session);
            CHECK(lab.fades == 2);
            lab.alpha = 255;
            step(session);
            CHECK(!session.active() && lab.alpha == 255 && lab.fades == 2);
        } else if (scenario == 1) {
            lab.alpha = 127;
            step(session);
            CHECK(!session.active() && lab.alpha == 127 && !lab.resets && !lab.full_opacity);
        } else {
            // Ejected. No valid rider or settled on-foot sample yet.
            lab.driver = lab.mounted = {};
            // A reset can either do nothing or report 0 after a 255 baseline.
            lab.reset_accepted = scenario == 5;
            if (scenario == 5) lab.normal_alpha = 0;
            step(session);
            CHECK(lab.calls[4] == 1 && lab.resets == 1 && lab.alpha == (scenario == 5 ? 0 : 1));
            CHECK(session.before_request(10) && session.before_request(11) && session.before_request(13));
            CHECK(!session.before_request(1));
            CHECK(lab.resets == 2 && !lab.full_opacity);
            if (scenario == 2 || scenario == 5) {
                step(session);
                CHECK(lab.full_opacity == 1 && lab.alpha == 255 && lab.visible);
                lab.foot = true;
                step(session);
                CHECK(lab.calls[2] == 1 && lab.travelled == 0 && lab.rider_visible);
                CHECK(session.apply(stock, player) == 1);
            } else if (scenario == 3) {
                // The game eventually completed the reset between ticks.
                lab.alpha = 255;
                step(session);
                CHECK(lab.resets == 2 && !lab.full_opacity);
                CHECK(session.apply(stock, player) == 1);
            } else {
                world.model = light;
                step(session);
                CHECK(!session.active() && !lab.full_opacity && lab.resets == 2);
            }
        }
        CHECK(lab.calls[5] == 1 && lab.visible && lab.rider_visible && !lab.hides);
    }
}

void bounded_cleanup() {
    for (int scenario = 0; scenario < 3; ++scenario) {
        world = {};
        lab = {};
        emoto::Session session;
        session.publish = publish;
        CHECK(session.apply(spawn, player) == 1);
        if (scenario == 0) {
            lab.answers[2] = 2;
        } else {
            lab.driver = player;
            lab.foot = false;
            lab.mounted = ride;
            lab.alpha = lab.normal_alpha = 255;
            lab.answers[3] = 2;
        }
        step(session);
        lab.allow_restore = false;
        CHECK(session.before_request(54));
        CHECK(session.apply(stock, player) == 39);
        for (int i = 0; i < 120; ++i) step(session);
        CHECK(session.active() && lab.calls[4] == 1 && !lab.calls[5]);
        CHECK(lab.restores + lab.resets + lab.full_opacity == 4);
        CHECK(lab.calls[2] + lab.calls[3] == 1);
        CHECK(session.before_request(13) && !session.before_request(53));
        CHECK(lab.restores + lab.resets + lab.full_opacity == 4);
        if (scenario == 1) {
            lab.alpha = 255;
            step(session);
            CHECK(lab.restores + lab.resets + lab.full_opacity == 4);
        } else {
            lab.allow_restore = lab.reset_accepted = true;
            CHECK(session.apply(stock, player) == 1);
        }
        CHECK(!session.active() && lab.visible && lab.rider_visible && lab.calls[5] == 1);
        if (scenario) CHECK(lab.alpha == 255);
    }
}

void restoration() {
    world = {};
    lab = {};
    emoto::Session session;
    session.publish = publish;
    lab.answers[2] = 2;
    CHECK(session.apply(spawn, player) == 1);
    lab.visible = false; // another component hid this bike
    step(session);
    CHECK(!lab.hides && !lab.restores && !lab.calls[2]);
    lab.visible = true;
    lab.allow_hide = false;
    step(session);
    CHECK(!session.active() && lab.visible && lab.hides == 1 && lab.restores == 1);
    CHECK(lab.calls[5] == 1);
    step(session);
    CHECK(lab.hides == 1 && lab.restores == 1); // do not fight the engine each frame
    lab = {};
    lab.answers[2] = 2;
    CHECK(session.apply(spawn, player) == 1);
    step(session);
    CHECK(!lab.visible);
    lab.allow_restore = false;
    CHECK(session.apply(stock, {}) == 39 && session.active());
    CHECK(session.apply(spawn, player) == 40);
    step(session);
    CHECK(!lab.visible && session.active());
    lab.allow_restore = true;
    step(session);
    CHECK(lab.visible && !session.active() && lab.calls[5] == 1);
    CHECK(session.apply(spawn, player) == 1);
    step(session);
    CHECK(!lab.visible);
    lab.actor = stranger;
    step(session);
    CHECK(!session.active() && lab.visible);
    lab.actor = player;
    CHECK(session.apply(spawn, player) == 1);
    step(session);
    CHECK(!lab.visible);
    const auto restored = lab.restores;
    world.model ^= (1ull << 48); // a different entity must never receive the restore
    step(session);
    CHECK(!session.active() && lab.restores == restored);
}

bool close_to(float x, float y) { return std::abs(x - y) < .0001f; }

void park_in_camera_view() {
    for (unsigned id : {1u, 2u, 3u, 4u, 5u}) {
        for (float yaw : {0.f, .1f, half_pi, -half_pi, 2.f * half_pi}) {
            world = {};
            lab = {};
            world.model = expects_manchez(id) ? ultra : light;
            lab.expected_bike = id;
            world.rot.z = yaw;
            emoto::Session session;
            session.bind(publish, publish_v2, publish_v3, publish_v3, publish_v5);
            CHECK(session.apply({7, 53, world.model, id, 0}, player) == 1);
            const float angle = std::abs(yaw) < .2f ? 0.f : yaw;
            CHECK(close_to(lab.placed.x, world.rider.x - std::sin(angle) * 5.f));
            CHECK(close_to(lab.placed.y, world.rider.y + std::cos(angle) * 5.f));
            CHECK(lab.creates == 1 && world.preview_queries > 0);
            CHECK(session.apply(stock, player) == 1);
        }
    }
    for (int fault = 0; fault < 6; ++fault) {
        world = {};
        lab = {};
        if (fault == 0) world.fov = nan_value;
        if (fault == 1) world.rot.x = half_pi;
        if (fault == 2) world.gameplay = 0x100;
        if (fault == 3) world.camera.y = 19.5f; // cockpit distance
        if (fault == 4) {
            world.fov = 32.f; // in frame until corrected to the street
            world.ground = world.bike.z - 1.334f;
        }
        if (fault == 5) world.faded_in = 0x100;
        emoto::Session session;
        session.bind(publish, publish_v2, publish_v3, publish_v3, publish_v5);
        CHECK(session.apply({7, 53, light, 1, 0}, player) == 68);
        CHECK(!session.active() && !lab.creates && !lab.calls[1]);
    }
    // A centered bike still needs a visible donor and an accepted frame.
    world = {};
    lab = {};
    world.rot.z = half_pi;
    world.speed = 0.f;
    world.paired = world.center_probe = true;
    world.occluded = 0x101;
    lab.answers[2] = 2;
    emoto::Session session;
    session.bind(publish, publish_v2, publish_v3, publish_v3, publish_v5);
    CHECK(session.apply(spawn, player) == 1);
    step(session);
    CHECK(world.occlusion_queries && !lab.calls[2] && lab.visible && !lab.seat_calls);
    world.occluded = 0x100;
    step(session);
    CHECK(lab.calls[2] == 1 && !lab.visible);
    CHECK(session.apply(stock, player) == 1 && lab.visible);
}

void park_near_ground() {
    for (unsigned id : {1u, 2u, 3u, 4u, 5u}) {
        for (float slope : {-.06f, 0.f, .06f}) {
            world = {};
            lab = {};
            world.model = expects_manchez(id) ? ultra : light;
            lab.expected_bike = id;
            world.ground = world.bike.z - 1.334f; // the measured jump in Mandy Play
            world.grade = slope;
            world.normal = {0.f, -slope, std::sqrt(1.f - slope * slope)};
            emoto::Session session;
            session.bind(publish, publish_v2, publish_v3, publish_v3, publish_v5);
            const Request request{7, 53, world.model, id, 0};
            CHECK(session.apply(request, player) == 1);
            const float front = id == 5 ? .660f : id == 4 ? .772f : id == 2 ? .700f : .630f;
            const float rear = id == 5 ? .640f : id == 4 ? .715f : id == 2 ? .680f : .630f;
            CHECK(lab.placed.x == world.bike.x && lab.placed.y == world.bike.y);
            CHECK(close_to(lab.placed.z, world.ground + .54f + slope * (slope < 0 ? -rear : front)));
            CHECK(session.apply(stock, player) == 1);
            world.ground = world.bike.z - .48f;
            CHECK(session.apply(request, player) == 1 && lab.placed.z == world.bike.z);
            CHECK(session.apply(stock, player) == 1);
        }
    }
}

void parked_handoff_waits_for_support() {
    for (unsigned id : {1u, 2u, 3u, 4u, 5u}) {
        world = {};
        lab = {};
        world.speed = 0.f;
        world.paired = world.center_probe = true;
        world.model = expects_manchez(id) ? ultra : light;
        world.ground = world.bike.z - .556f;
        world.air = 0x101;
        world.wheels = 0x100;
        lab.expected_bike = id;
        emoto::Session session;
        session.bind(publish, publish_v2, publish_v3, publish_v3, publish_v5);
        const Request request{7, 53, world.model, id, 0};
        CHECK(session.apply(request, player) == 1);
        // In the trace the first GPU reply arrived before the chassis had
        // settled. No probe or hide until the third valid support reading.
        lab.answers[2] = 2;
        for (int i = 0; i < 14; ++i) step(session);
        CHECK(world.ground_queries == 6 && !lab.calls[2] && !lab.hides && lab.visible);
        CHECK(session.apply({8, 56, 7, id, 0}, player) == 64 && !lab.seat_calls);
        lab.answers[2] = 1;
        step(session);
        CHECK(lab.calls[2] == 1 && lab.road.grounded && lab.sample.floor_m < 0.f && lab.visible);
        // The first query is in flight. Revoke it immediately if the actual
        // wheel pair misses, even if its old positive result just arrived.
        lab.answers[2] = 2;
        world.wheels = 0x101;
        world.air = 0x100;
        world.miss_front = true;
        step(session);
        CHECK(lab.calls[4] == 1 && lab.calls[2] == 1 && !lab.hides && lab.visible);
        step(session);
        CHECK(lab.calls[4] == 1 && lab.calls[2] == 1 && !lab.hides && lab.visible);
        world.miss_front = false;
        lab.answers[2] = 1;
        world.ms += 125;
        step(session);
        CHECK(lab.calls[2] == 2 && lab.road.grounded && lab.sample.floor_m < 0.f && lab.visible);
        lab.answers[2] = 2;
        step(session);
        CHECK(lab.calls[2] == 3 && lab.hides == 1 && !lab.visible && !lab.restores);
        CHECK(session.apply(stock, player) == 1 && lab.visible && lab.restores == 1);
        // The user may restore before any supported pose. Do not time out
        // into a hide when the ground never resolves.
        CHECK(session.apply(request, player) == 1);
        world.miss_front = true;
        for (int i = 0; i < 60; ++i) step(session);
        CHECK(lab.calls[2] == 3 && lab.hides == 1 && lab.visible);
        CHECK(session.apply(stock, player) == 1 && lab.restores == 1 && !session.active());
    }
}

void fresh_seat_contact() {
    for (unsigned id : {1u, 2u, 3u, 4u, 5u}) {
        world = {};
        lab = {};
        world.speed = 0;
        world.paired = true;
        world.model = expects_manchez(id) ? ultra : light;
        lab.expected_bike = id;
        lab.answers[2] = lab.answers[3] = 2;
        emoto::Session session;
        session.bind(publish, publish_v2, publish_v3, publish_v3);
        CHECK(session.apply({7, 53, world.model, id, 0}, player) == 1);
        step(session);
        CHECK(world.ground_queries == 2 && close_to(lab.sample.floor_m, -.48f));
        for (int i = 0; i < 2; ++i) {
            world.bike.z -= .04f;
            lab.foot = false;
            lab.driver = player;
            lab.mounted = ride;
            step(session);
            CHECK(close_to(lab.sample.floor_m, -.44f));
            world.bike.z += .04f;
            lab.driver = lab.mounted = {};
            lab.foot = true;
            step(session);
            CHECK(close_to(lab.sample.floor_m, -.48f));
        }
        CHECK(!lab.motion_logs && world.ground_queries == 10);
        lab.foot = false;
        lab.driver = player;
        lab.mounted = ride;
        // A seat impulse, rolling backwards and short, interrupted bursts
        // must never count as proof of a sustained forward ride.
        world.speed = 1.22f;
        world.bike.y += .025f;
        step(session);
        CHECK(!lab.motion_logs);
        world.speed = 5.f;
        for (int i = 0; i < 12; ++i) {
            world.bike.y -= .1f;
            step(session);
        }
        CHECK(!lab.motion_logs);
        for (int i = 0; i < 8; ++i) {
            world.bike.y += .1f;
            step(session);
        }
        CHECK(!lab.motion_logs);
        lab.answers[3] = 1;
        world.bike.y += .1f;
        step(session);
        CHECK(!lab.motion_logs);
        lab.answers[3] = 2;
        for (int i = 0; i < 5; ++i) {
            world.bike.y += .1f;
            step(session);
        }
        CHECK(!lab.motion_logs);
        for (int i = 0; i < 12; ++i) {
            world.bike.y += .1f;
            step(session);
        }
        CHECK(lab.motion_logs == 1);
        CHECK(session.apply(stock, player) == 1);
    }
}

void versions_and_spin() {
    world = {};
    lab = {};
    world.speed = 0;
    world.burnout = 0x180;
    emoto::Session session;
    session.bind(publish, nullptr);
    CHECK(session.apply(spawn, player) == 1);
    step(session);
    lab.driver = player;
    lab.foot = false;
    lab.mounted = ride;
    step(session);
    CHECK(lab.calls[2] == 1 && lab.calls[3] == 1 && !lab.extended_samples);
    CHECK(!world.ground_queries && !world.spin_queries);
    CHECK(session.apply(stock, player) == 1);

    lab = {};
    session.bind(publish, publish_v2);
    CHECK(session.apply(spawn, player) == 1);
    step(session);
    CHECK(lab.extended_samples == 1 && lab.calls[2] == 1 && !world.spin_queries);
    CHECK(lab.sample.burnout == 0 && close_to(lab.sample.floor_m, -.48f));
    lab.foot = false;
    lab.driver = player;
    lab.mounted = ride;
    step(session);
    CHECK(lab.calls[3] == 1 && world.spin_queries == 1);
    CHECK(lab.travelled == 0 && lab.sample.burnout == 1 && close_to(lab.sample.rear_travel_m, .28f));
    CHECK(lab.sample.floor_m == 0);
    world.ms += 80;
    step(session); // 100 ms game tick, spin is capped at 50 ms
    CHECK(close_to(lab.sample.rear_travel_m, .70f) && lab.travelled == 0);
    world.ms += 200;
    step(session); // discontinuity
    CHECK(lab.sample.burnout == 1 && lab.sample.rear_travel_m == 0);
    CHECK(world.ground_queries == 1);
    world.speed = 5.f;
    world.bike.y += .1f;
    step(session);
    CHECK(close_to(lab.travelled, .1f) && close_to(lab.sample.rear_travel_m, .28f));
    world.burnout = 0x100;
    world.bike.y -= .1f;
    step(session);
    CHECK(lab.sample.burnout == 0 && close_to(lab.travelled, -.1f));
    CHECK(lab.travelled == lab.sample.rear_travel_m);
    const int queries = world.spin_queries;
    world.missing = 0x03F9F3B7C0AFD657ull;
    world.burnout = 1;
    world.bike.y += .1f;
    step(session);
    CHECK(lab.sample.burnout == 0 && world.spin_queries == queries);
    CHECK(close_to(lab.sample.rear_travel_m, .1f));
    CHECK(session.apply(stock, player) == 1);

    // Stop resets the tracker and probe timer, but keeps the selected ABI.
    lab = {};
    world.speed = 0;
    CHECK(session.apply(spawn, player) == 1);
    step(session);
    CHECK(lab.extended_samples == 1 && close_to(lab.sample.floor_m, -.48f));
    CHECK(session.apply(stock, player) == 1);
}

// Verify the mounted path through Session, including the V5 mesh receipt.
void ember_chain_session() {
    enum Scenario { Live, OptOut, Unsupported, OtherBike, Menu, MissingPad, Loading, LateDecline, Stationary };
    for (auto scenario : {Live, OptOut, Unsupported, OtherBike, Menu, MissingPad, Loading, LateDecline, Stationary}) {
        world = {};
        lab = {};
        world.model = ultra;
        world.speed = 0.f;
        world.paired = world.center_probe = true;
        world.rider = world.bike;
        lab.expected_bike = scenario == OtherBike ? 2 : 4;
        lab.answers[2] = lab.answers[3] = 2;
        lab.receipt_answer = lab.mask_answer = 1;
        lab.chain_opt_in = scenario != OptOut;
        lab.chain_supported = scenario != Unsupported;
        lab.replay = scenario == Stationary || scenario == OptOut || scenario == OtherBike;
        if (scenario == MissingPad) world.missing = 0xF863094301664992ull;
        emoto::Session session;
        session.bind(publish, publish_v2, publish_v3, publish_v3, publish_v5);
        CHECK(session.apply({7, 53, ultra, lab.expected_bike, 0}, player) == 1);
        step(session);
        if (scenario == Stationary) {
            lab.test_snap = true;
            step(session);
            CHECK(!lab.test_snap && !lab.chain_pulses); // no driver
        }
        lab.driver = player;
        lab.foot = false;
        lab.mounted = ride;
        for (int i = 0; i < 12; ++i) step(session);
        CHECK(session.ultra_trial(player) == ride);
        if (scenario == Stationary) {
            world.speed = 4.f;
            lab.test_snap = true;
            step(session);
            CHECK(!lab.test_snap && !lab.chain_pulses);
            world.speed = 0.f;
            step(session);
            CHECK(!lab.chain_events); // rejected request is not saved
            lab.test_snap = true;
            step(session);
            CHECK(!lab.test_snap && session.broken_ride(player) == ride);
            CHECK(lab.chain_pulses == 1 && lab.chain_events == 1);
            session.repair_chain(player);
            step(session);
            CHECK(lab.chain_pulses == 1 && !session.broken_ride(player).valid());
            CHECK(session.apply(stock, player) == 1);
            continue;
        }
        world.air = 0x101;
        world.wheels = 0x100;
        for (unsigned i = 1; i <= 75; ++i) {
            const float t = static_cast<float>(i) * .02f;
            world.bike.z = 5.f - 5.f * t * t;
            world.camera.z = world.bike.z + 1.f;
            lab.vertical_mps = -10.f * t;
            if (scenario == Menu && i == 64) CHECK(session.before_request(11));
            world.loading = scenario == Loading && i == 64 ? 0x101 : 0x100;
            step(session);
        }
        world.air = 0x100;
        world.wheels = 0x101;
        world.ground = world.bike.z - .48f;
        lab.vertical_mps = 0.f;
        for (int i = 0; i < 4; ++i) step(session);
        CHECK(!session.broken_ride(player).valid() && !lab.chain_pulses);
        step(session);
        step(session);
        if (scenario == Live || scenario == LateDecline) {
            CHECK(lab.chain_events == 1 && lab.chain_pulses == 2 && !lab.chain_pending);
            CHECK(session.broken_ride(player) == ride && !session.broken_ride(stranger).valid());
            lab.owned = false;
            session.repair_chain(player);
            CHECK(!session.broken_ride(player).valid());
            lab.owned = true;
            CHECK(session.broken_ride(player) == ride);
            lab.driver = lab.mounted = {};
            lab.foot = true;
            step(session);
            CHECK(!session.broken_ride(player).valid() && lab.chain_pulses == 3);
            lab.driver = player;
            lab.mounted = ride;
            lab.foot = false;
            step(session);
            CHECK(session.broken_ride(player) == ride && lab.chain_pulses == 4);
            if (scenario == Live) session.repair_chain(player);
            else lab.chain_supported = false;
            step(session);
            CHECK(lab.chain_pulses == (scenario == Live ? 4u : 5u) && lab.chain_events == 1);
        } else {
            CHECK(lab.chain_pulses == (scenario == Unsupported ? 1u : 0u) && !lab.chain_events);
            if (scenario == OtherBike || scenario == OptOut || scenario == MissingPad) CHECK(!lab.chain_reads);
        }
        CHECK(!session.broken_ride(player).valid() && !lab.chain_pending);
        CHECK(session.apply(stock, player) == 1);
    }
}

// Synthetic 50 Hz telemetry only, independent of Session and game natives.
void drivetrain_landings() {
    struct Ride {
        emoto::DrivetrainBreak sensor{};
        emoto::DrivetrainBreak::Input in{7, 100, 5000, 80.f, 0.f, true, false, true};
        void tick() {
            in.game_ms += 20;
            in.wall_ms += 20;
            sensor.step(in);
        }
        void ground(unsigned count) {
            in.airborne = false;
            in.all_wheels = true;
            in.vz_mps = 0.f;
            for (unsigned i = 0; i < count; ++i) tick();
        }
        void partial(unsigned count) {
            in.airborne = in.all_wheels = false;
            in.vz_mps = 0.f;
            for (unsigned i = 0; i < count; ++i) tick();
        }
        void fall(unsigned steps = 75, float launch = 0.f, bool air = true) {
            const float start = in.z_m;
            in.airborne = air;
            in.all_wheels = false;
            for (unsigned i = 1; i <= steps; ++i) {
                const float t = static_cast<float>(i) * .02f;
                in.z_m = start + launch * t - 5.f * t * t;
                in.vz_mps = launch - 10.f * t;
                tick();
            }
        }
    };
    Ride ride_test;
    ride_test.ground(10);
    ride_test.fall();
    ride_test.ground(10);
    CHECK(!ride_test.sensor.broken() && !ride_test.sensor.consume_break()); // default off
    ride_test.sensor.set_enabled(true);
    ride_test.in.game_ms = 0xfffffc00u; // ordinary timer wrap during the fall
    ride_test.ground(10);
    ride_test.fall();
    ride_test.ground(4);
    CHECK(!ride_test.sensor.broken() && !ride_test.sensor.consume_break());
    ride_test.ground(1);
    CHECK(ride_test.sensor.broken() && ride_test.sensor.consume_break());
    ride_test.ground(10);
    CHECK(ride_test.sensor.broken() && !ride_test.sensor.consume_break());
    ride_test.sensor.interrupt();
    CHECK(ride_test.sensor.broken());
    ride_test.sensor.repair();
    CHECK(!ride_test.sensor.broken());
    ride_test.ground(10);
    ride_test.fall();
    ride_test.ground(6);
    CHECK(ride_test.sensor.broken());
    ++ride_test.in.generation;
    ride_test.tick();
    CHECK(!ride_test.sensor.broken() && !ride_test.sensor.consume_break());
    ride_test.sensor.reset();
    ride_test.ground(10);
    ride_test.fall();
    ride_test.ground(6);
    CHECK(!ride_test.sensor.broken());

    // 4 partial ticks + the next sample = exactly 100 ms between known
    // states. One more tick, a wheelie or any interruption cancels it.
    enum Transition { BothEdges, LongLaunch, LongLanding, WheelieLaunch, PauseLaunch, PauseLanding };
    for (auto edge : {BothEdges, LongLaunch, LongLanding, WheelieLaunch, PauseLaunch, PauseLanding}) {
        Ride r;
        r.sensor.set_enabled(true);
        r.ground(10);
        r.partial(edge == WheelieLaunch ? 75 : edge == LongLaunch ? 5 : 4);
        if (edge == PauseLaunch) r.sensor.interrupt();
        r.fall();
        r.partial(edge == LongLanding ? 5 : 4);
        if (edge == PauseLanding) r.sensor.interrupt();
        r.ground(4);
        CHECK(!r.sensor.broken());
        r.ground(1);
        CHECK(r.sensor.broken() == (edge == BothEdges));
        CHECK(r.sensor.consume_break() == (edge == BothEdges));
    }

    enum Fault { Wheelie, SameLevel, Short, Soft, Downhill, NoLaunch, Paused, WallHitch,
                 GameHitch, Menu, Respawn, Warp, Invalid, Bounce, Flags, Disable };
    for (auto fault : {Wheelie, SameLevel, Short, Soft, Downhill, NoLaunch, Paused, WallHitch,
                       GameHitch, Menu, Respawn, Warp, Invalid, Bounce, Flags, Disable}) {
        Ride r;
        r.sensor.set_enabled(true);
        if (fault != NoLaunch) r.ground(10);
        if (fault == Wheelie) r.fall(75, 0.f, false); // no all-wheels signal alone
        else if (fault == SameLevel) r.fall(150, 15.f); // 11 m apex, returns to takeoff
        else if (fault == Short) r.fall(16, -15.f);
        else if (fault == Soft) r.fall(55); // drops 6 m but below impact threshold
        else r.fall();
        if (fault == Paused) r.in.game_ms -= 20;
        if (fault == WallHitch) r.in.wall_ms += 200;
        if (fault == GameHitch) r.in.game_ms += 100;
        if (fault == Menu) r.in.live_ride = false;
        if (fault == Respawn) ++r.in.generation;
        if (fault == Warp) r.in.z_m -= 20.f;
        if (fault == Invalid) r.in.z_m = nan_value;
        if (fault == Flags) { r.in.all_wheels = true; r.tick(); }
        if (fault == Disable) r.sensor.set_enabled(false);
        if (fault == Downhill) { // ground rolls away, no sudden arrest
            r.in.airborne = false;
            r.in.all_wheels = true;
            r.in.vz_mps = -12.f;
            r.in.z_m -= .27f;
            r.tick();
        }
        r.ground(1);
        if (fault == Bounce) r.fall(2);
        r.in.live_ride = true;
        r.ground(10);
        CHECK(!r.sensor.broken() && !r.sensor.consume_break());
    }
}

void wheel_contact() {
    world = {};
    lab = {};
    emoto::Session session;
    session.bind(publish, publish_v2, publish_v3);
    world.speed = 0;
    world.normal = {0.f, -.06f, std::sqrt(1.f - .06f*.06f)};
    CHECK(session.apply(spawn, player) == 1);
    step(session);
    CHECK(lab.road.grounded == 1 && close_to(lab.road.slope, .06f / world.normal.z));
    CHECK(close_to(lab.road.v2.floor_m, -.48f) && world.ground_queries == 1);
    step(session);
    CHECK(lab.road.grounded == 1 && lab.road.slope == 0 && lab.road.v2.floor_m == 0);
    world.air = 0x101;
    step(session);
    CHECK(!lab.road.grounded);
    world.air = 0x100;
    world.wheels = 0x100;
    step(session);
    CHECK(!lab.road.grounded);
    world.wheels = 0x101;
    world.water = 0x101;
    step(session);
    CHECK(!lab.road.grounded);
    world.water = 0x100;
    world.speed = 2;
    world.ms += 140;
    step(session);
    CHECK(lab.road.grounded == 1 && lab.road.slope > 0 && world.ground_queries == 2);
    world.speed = 10;
    world.ms += 140;
    step(session);
    CHECK(lab.road.grounded == 1 && lab.road.slope == 0 && world.ground_queries == 2);
    CHECK(session.apply(stock, player) == 1);
    lab = {};
    world = {};
    world.speed = 0;
    CHECK(session.apply(spawn, player) == 1);
    step(session);
    CHECK(lab.road.grounded == 1 && lab.extended_samples == 1);
    CHECK(session.apply(stock, player) == 1);
}

void rolling_contact() {
    for (unsigned bike : {1u, 2u, 3u, 4u, 5u}) {
        world = {};
        lab = {};
        world.paired = true;
        world.model = expects_manchez(bike) ? ultra : light;
        lab.expected_bike = bike;
        lab.answers[3] = 2;
        emoto::Session session;
        session.bind(publish, publish_v2, publish_v3, publish_v3);
        CHECK(session.apply({7, 53, world.model, bike, 0}, player) == 1);
        lab.foot = false;
        lab.driver = player;
        lab.mounted = ride;
        world.speed = 16.f;
        const float sin = .07f, cos = std::sqrt(1.f - sin*sin);
        world.forward = {0.f, cos, sin};
        world.up = {0.f, -sin, cos};
        step(session);
        CHECK(world.ground_queries == 2 && lab.road.grounded == 1);
        CHECK(close_to(lab.road.slope, -sin/cos));
        CHECK(close_to(lab.road.v2.floor_m, -.48f/cos));
        step(session);
        CHECK(world.ground_queries == 2 && lab.road.v2.floor_m == 0);
        world.step_front = .12f;
        step(session);
        CHECK(world.ground_queries == 4 && lab.road.v2.floor_m == 0);
        world.step_front = 0.f;
        world.miss_front = true;
        world.ms += 35;
        step(session);
        CHECK(world.ground_queries == 5 && lab.road.v2.floor_m == 0);
        world.miss_front = false;
        world.wheels = 0x100;
        world.ms += 35;
        step(session);
        CHECK(!lab.road.grounded && world.ground_queries == 5);
        world.wheels = 0x101;
        step(session);
        CHECK(lab.road.grounded && world.ground_queries == 7 && lab.road.slope < 0.f);
        // At 30 degrees of lean, measure along the chassis up axis.
        world.forward = {0, 1, 0};
        world.up = {.5f, 0, std::sqrt(.75f)};
        world.right = {world.up.z, 0, -.5f};
        world.ms += 35;
        step(session);
        CHECK(lab.road.grounded && world.ground_queries == 9);
        CHECK(close_to(lab.road.v2.floor_m, -.48f / world.up.z));
        world.right = {.8f, 0, -.6f};
        world.up = {.6f, 0, .8f};
        world.ms += 35;
        step(session);
        CHECK(!lab.road.grounded && world.ground_queries == 9);
        CHECK(session.apply(stock, player) == 1);
    }
}

void mounted_ground_diagnostics() {
    for (bool enabled : {false, true}) {
        world = {};
        lab = {};
        lab.telemetry = enabled;
        world.paired = true;
        emoto::Session session;
        session.bind(publish, publish_v2, publish_v3, publish_v3);
        CHECK(session.apply(spawn, player) == 1);
        lab.telemetry = !enabled; // read once at spawn
        lab.foot = false;
        lab.driver = player;
        lab.mounted = ride;
        lab.answers[3] = 2;
        step(session);
        CHECK(lab.road.grounded && world.ground_queries == 2 && !lab.ground_logs);
        auto loss = [&](unsigned count, const char* reason) {
            for (int i = 0; i < 2; ++i) {
                step(session);
                CHECK(!lab.road.grounded && world.ground_queries == 2);
                CHECK(lab.ground_logs == (enabled ? count : 0u));
                if (enabled) CHECK(std::strstr(lab.last_ground, reason));
            }
        };
        world.missing = 0x9CE61954D5D63565ull;
        loss(1, "reason=native");
        world.missing = 0;
        world.water = 0x101;
        loss(2, "reason=water");
        world.water = 0x100;
        world.interior = 1;
        loss(3, "reason=interior");
        world.interior = 0;
        world.air = 0x101;
        loss(4, "reason=air");
        world.air = 0x100;
        world.wheels = 0x100;
        loss(5, "reason=wheels");
        world.wheels = 0x101;
        world.forward = {0, .8f, .6f};
        world.up = {0, -.6f, .8f};
        loss(6, "reason=roll"); // roll threshold wins when both fail
        world.forward = {0, .96f, .28f};
        world.up = {0, -.28f, .96f};
        loss(7, "reason=pitch");
        world.forward = {0, 1, 0};
        world.up = {0, 0, 1};
        step(session);
        step(session);
        CHECK(lab.road.grounded && world.ground_queries == 4);
        CHECK(lab.ground_logs == (enabled ? 8u : 0u));
        if (enabled) {
            CHECK(std::strstr(lab.last_ground, "reason=recovered previous=pitch"));
            CHECK(std::strstr(lab.last_ground, "elapsed_ms=280 "));
            for (int i = 0; i < 30; ++i) {
                world.air = (i & 1) ? 0x100 : 0x101;
                step(session);
            }
            CHECK(lab.ground_logs == 32 && std::strstr(lab.last_ground, "trace_limit=32"));
        }
        CHECK(session.apply(stock, player) == 1);
    }
}

void parked_lean_contact() {
    world = {};
    lab = {};
    world.paired = true;
    world.speed = 0;
    world.up = {.5f, 0, std::sqrt(.75f)};
    world.right = {world.up.z, 0, -.5f};
    emoto::Session session;
    session.bind(publish, publish_v2, publish_v3, publish_v3);
    CHECK(session.apply(spawn, player) == 1);
    step(session);
    CHECK(lab.road.grounded && close_to(lab.road.v2.floor_m, -.48f / world.up.z));
    CHECK(world.ground_queries == 2);
    step(session);
    CHECK(lab.road.grounded && !lab.road.v2.floor_m && world.ground_queries == 2);
    world.ms += 130;
    world.miss_front = true;
    step(session);
    CHECK(!lab.road.grounded && !lab.road.v2.floor_m && world.ground_queries == 3);
    world.ms += 130;
    world.miss_front = false;
    world.wheels = 0x100;
    step(session);
    CHECK(!lab.road.grounded && world.ground_queries == 3);
    world.wheels = 0x101;
    world.speed = .3f;
    step(session);
    CHECK(!lab.road.grounded && world.ground_queries == 3);
    world.speed = 0;
    world.right = {.8f, 0, -.6f};
    world.up = {.6f, 0, .8f};
    step(session);
    CHECK(!lab.road.grounded && world.ground_queries == 3);
    CHECK(session.apply(stock, player) == 1);
}

void parked_spawn_support() {
    auto start = [](emoto::Session& session, unsigned bike) {
        world = {};
        lab = {};
        world.speed = 0;
        world.model = expects_manchez(bike) ? ultra : light;
        world.ground = 4.1f;
        world.wheels = 0x100;
        world.paired = world.center_probe = true;
        lab.expected_bike = bike;
        session.bind(publish, publish_v2, publish_v3, publish_v3);
        CHECK(session.apply({7, 53, world.model, bike, 0}, player) == 1);
    };
    auto read = [](emoto::Session& session) {
        world.ms += 110;
        step(session);
        // All later probes still use the original game coordinates.
        CHECK(world.bike.z == 5.f);
    };
    for (unsigned bike : {1u, 2u, 3u, 4u, 5u}) {
        emoto::Session session;
        start(session, bike);
        step(session);
        CHECK(!lab.road.grounded && world.ground_queries == 3);
        read(session);
        const float height = bike == 3 ? .485f : expects_manchez(bike) ? .44f : .36f;
        CHECK(lab.road.grounded && world.ground_queries == 6);
        CHECK(close_to(lab.sample.pose.bike[2], world.ground + height));
        CHECK(close_to(lab.sample.floor_m, -height));
        step(session);
        CHECK(world.ground_queries == 6 && !lab.sample.floor_m && lab.road.grounded);
        CHECK(close_to(lab.sample.pose.bike[2], world.ground + height));
        read(session);
        CHECK(world.ground_queries == 9 && close_to(lab.sample.floor_m, -height));
        world.ms += 250;
        step(session);
        CHECK(!lab.road.grounded && lab.sample.pose.bike[2] == 5.f);
        read(session);
        CHECK(lab.road.grounded);
        CHECK(session.suspend());
        read(session);
        CHECK(!lab.road.grounded && lab.sample.pose.bike[2] == 5.f);
        read(session);
        CHECK(lab.road.grounded);
        // Mounting immediately restores the untouched original datum.
        lab.foot = false;
        lab.driver = player;
        lab.mounted = ride;
        step(session);
        CHECK(!lab.road.grounded && lab.sample.pose.bike[2] == 5.f);
        lab.foot = true;
        lab.driver = lab.mounted = {};
        for (int n = 0; n < 3; ++n) read(session);
        CHECK(!lab.road.grounded && lab.sample.pose.bike[2] == 5.f);
        CHECK(session.apply(stock, player) == 1);
    }
    // A Volta frozen above a grade must put both tire references on the
    // original pavement. Rebase only the preview, then use the actual
    // mounted reading on the first sample with real wheel contact.
    {
        emoto::Session volta;
        start(volta, 3);
        world.air = 0x101;
        world.ground = 3.83f;
        world.grade = .05f;
        world.normal = {0.f, -.049938f, .998752f};
        read(volta);
        read(volta);
        CHECK(!lab.road.grounded && !lab.sample.floor_m);
        read(volta);
        CHECK(lab.road.grounded && close_to(lab.sample.floor_m, -.485f));
        const float parked = lab.sample.pose.bike[2];
        const auto check_axles = [] {
            for (const float z : {-.630f, .630f}) {
                const float at_tire = lab.sample.pose.bike[2] + lab.sample.floor_m + z * lab.road.slope;
                CHECK(close_to(at_tire, world.ground + z * world.grade));
            }
        };
        check_axles();
        world.air = 0;
        world.wheels = 0x101;
        world.bike.z = world.ground + .493f;
        world.speed = 1.f;
        lab.foot = false;
        lab.driver = player;
        lab.mounted = ride;
        step(volta);
        CHECK(lab.calls[3] == 1 && lab.road.grounded && close_to(lab.sample.floor_m, -.493f));
        CHECK(lab.sample.pose.bike[2] == world.bike.z && lab.sample.pose.travel_m == 0.f);
        CHECK(close_to(lab.sample.pose.bike[2] - parked, .008f));
        check_axles();
        CHECK(volta.apply(stock, player) == 1);
    }
    // A frozen spawn with the airborne flag needs three stable reads.
    emoto::Session frozen;
    start(frozen, 2);
    world.air = 0x101;
    world.ground = 3.98f;
    read(frozen);
    read(frozen);
    CHECK(!lab.road.grounded);
    read(frozen);
    CHECK(lab.road.grounded && close_to(lab.sample.pose.bike[2], 4.45f));
    CHECK(close_to(lab.sample.floor_m, -.47f));
    world.bike.x += .02f;
    step(frozen);
    CHECK(!lab.road.grounded && lab.sample.pose.bike[2] == 5.f);
    CHECK(frozen.apply(stock, player) == 1);

    // A near-level verge below the road requires three confirmations.
    emoto::Session verge;
    start(verge, 2);
    world.ground = 3.75f;
    read(verge);
    read(verge);
    CHECK(!lab.road.grounded);
    read(verge);
    CHECK(lab.road.grounded && close_to(lab.sample.pose.bike[2], 4.19f));
    world.ground = 3.3f;
    for (int n = 0; n < 4; ++n) read(verge);
    CHECK(!lab.road.grounded && lab.sample.pose.bike[2] == 5.f);
    CHECK(verge.apply(stock, player) == 1);

    // Measured on the roadside. Drops of 1.324, 1.279 and 1.233 m.
    for (unsigned bike : {1u, 2u}) {
        emoto::Session shoulder;
        start(shoulder, bike);
        world.ground = 5.f - 1.2785f;
        world.grade = -.091f / 1.26f;
        world.normal = {.069f, .07186f, .995f};
        read(shoulder);
        read(shoulder);
        CHECK(!lab.road.grounded);
        read(shoulder);
        CHECK(lab.road.grounded && close_to(lab.road.slope, world.grade));
        CHECK(close_to(lab.sample.pose.bike[2], world.ground + (bike == 2 ? .44f : .36f)));
        world.normal = {0, 0, 1};
        for (int n = 0; n < 4; ++n) read(shoulder);
        CHECK(!lab.road.grounded && lab.sample.pose.bike[2] == 5.f);
        CHECK(shoulder.apply(stock, player) == 1);
    }

    // Replay the two observed axle drops at the intersection. The original
    // trace stopped before the center, so exercise both ambiguous flags
    // independently. Neither can be resolved by a road hit alone.
    for (unsigned bike : {1u, 2u}) {
        for (int fault = 0; fault < 8; ++fault) {
            emoto::Session session;
            start(session, bike);
            world.ground = 5.f - 1.0905f;
            world.grade = .055f / 1.26f;
            world.normal = {0.f, -.04361f, .99905f};
            world.lane = world.outside = true;
            world.near_floor_unloaded = fault % 2 == 0;
            world.patch_interior = world.near_floor_unloaded ? 0 : 42;
            read(session);
            read(session);
            CHECK(!lab.road.grounded && lab.sample.pose.bike[2] == 5.f);
            read(session);
            CHECK(lab.road.grounded && close_to(lab.road.slope, world.grade));
            CHECK(close_to(lab.sample.pose.bike[2] + lab.sample.floor_m, world.ground));
            CHECK(close_to(lab.sample.floor_m, bike == 2 ? -.44f : -.36f));
            switch (fault) {
            case 0: world.unloaded = true; break;
            case 1: world.outside = false; break;
            case 2: world.missing = 0x03AC94F6EDA40B54ull; break;
            case 3: world.missing = 0xAE81DA4D0D6EC694ull; break;
            case 4: world.flooded = true; break;
            case 5: world.floor_interior = 42; break;
            case 6: world.lane = false; break;
            case 7: world.patch_interior = -1; break;
            }
            for (int n = 0; n < 4; ++n) read(session);
            CHECK(!lab.road.grounded && !lab.sample.floor_m && lab.sample.pose.bike[2] == 5.f);
            CHECK(session.apply(stock, player) == 1);
        }
    }

    // Off-road bounds at both axles (1.096/1.072 m) and only the
    // rear (1.017/1.003 m). The trace did not reach the center or
    // check the outside flag. Exercise positive and negative evidence.
    for (int fault = 0; fault < 14; ++fault) {
        emoto::Session session;
        const bool rear = fault % 2 != 0;
        start(session, rear ? 2u : 1u);
        world.ground = 5.f - (rear ? 1.010f : 1.084f);
        world.grade = (rear ? -.014f : -.024f) / 1.26f;
        world.normal = {0.f, -world.grade, std::sqrt(1.f - world.grade * world.grade)};
        world.rear_only = rear;
        world.patch_interior = 42;
        world.room_valid = world.room_ready = world.outside = true;
        read(session);
        read(session);
        CHECK(!lab.road.grounded && lab.sample.pose.bike[2] == 5.f);
        world.patch_interior = 43; // A new room restarts confirmation.
        read(session);
        read(session);
        CHECK(!lab.road.grounded && lab.sample.pose.bike[2] == 5.f);
        read(session);
        CHECK(lab.road.grounded && close_to(lab.sample.pose.bike[2] + lab.sample.floor_m, world.ground));
        switch (fault) {
        case 0: world.room_valid = false; break;
        case 1: world.room_ready = false; break;
        case 2: world.outside = false; break;
        case 3: world.flooded = true; break;
        case 4: world.missing = 0xA6086093FE83E4CEull; break;
        case 5: world.missing = 0x2BA240376BEA9F2Dull; break;
        case 6: world.near_floor_unloaded = true; break;
        case 7: world.upper_interior = 43; break;
        case 8: world.center_room = 44; break;
        case 9: world.floor_interior = 43; break;
        case 10: world.missing = 0x03AC94F6EDA40B54ull; break;
        case 11: world.step_front = .08f; break;
        case 12: world.center_room = 44; world.center_lane = true; break;
        case 13: world.front_upper = true; break; // Clear front floor beside bounded rear.
        }
        for (int n = 0; n < 4; ++n) read(session);
        CHECK(!lab.road.grounded && !lab.sample.floor_m && lab.sample.pose.bike[2] == 5.f);
        CHECK(session.apply(stock, player) == 1);
    }

    for (int fault = 0; fault < 13; ++fault) {
        emoto::Session session;
        start(session, 2);
        step(session);
        read(session);
        CHECK(lab.road.grounded);
        switch (fault) {
        case 0: world.flooded = true; break; // only the center is wet
        case 1: world.interior = 1; break;
        case 2: world.patch_interior = 1; break;
        case 3: world.water = 0x101; break;
        case 4: world.unloaded = true; break;
        case 5: world.miss_front = true; break;
        case 6: world.step_front = .10f; break;
        case 7: world.ground = 3.80f; break;
        case 8: world.ground = 4.90f; break;
        case 9: world.ground = nan_value; break;
        case 10: world.speed = .02f; break;
        case 11: world.missing = 0x5D9D3FC0230C96F5ull; break;
        case 12: world.ground += .05f; break; // two individually level but mismatched reads
        }
        read(session);
        CHECK(!lab.road.grounded && !lab.sample.floor_m && lab.sample.pose.bike[2] == 5.f);
        CHECK(session.apply(stock, player) == 1);
    }
}

void floor_readings() {
    world = {};
    lab = {};
    world.speed = 0;
    emoto::Session session;
    session.bind(nullptr, publish_v2);
    CHECK(session.apply(spawn, player) == 1);
    step(session);
    CHECK(world.ground_queries == 1 && close_to(lab.sample.floor_m, -.48f));
    for (int i = 0; i < 12; ++i) {
        step(session);
        CHECK(world.ground_queries == 1 && lab.sample.floor_m == 0);
    }
    // The floor is measured along the chassis up direction rather than Z.
    world.up = {.1f, 0, std::sqrt(.99f)};
    world.right = {world.up.z, 0, -.1f};
    step(session);
    CHECK(world.ground_queries == 2 && close_to(lab.sample.floor_m, -.48f / world.up.z));
    CHECK(session.apply(stock, player) == 1);

    auto reject = [&](auto invalidate, int expected_queries) {
        lab = {};
        world = {};
        world.speed = 0;
        CHECK(session.apply(spawn, player) == 1);
        invalidate();
        step(session);
        CHECK(lab.sample.floor_m == 0);
        step(session);
        CHECK(lab.extended_samples == 2 && world.ground_queries == expected_queries);
        CHECK(lab.sample.floor_m == 0 && session.active());
        CHECK(session.apply(stock, player) == 1);
    };
    reject([] { world.speed = .2f; }, 0);
    reject([] { world.up = {.6f,0,.8f}; world.right = {.8f,0,-.6f}; }, 0);
    reject([] { world.up = {0,-.6f,.8f}; world.forward = {0,.8f,.6f}; }, 0);
    reject([] { world.water = 0x101; }, 0);
    reject([] { world.air = 0x101; }, 0);
    reject([] { world.interior = 4; }, 0);
    reject([] { world.wheels = 0x100; }, 0);
    reject([] { world.missing = 0x9CE61954D5D63565ull; }, 0);
    reject([] { world.missing = 0x53BB98DC221A3EDAull; }, 0);
    reject([] { world.hit = 0x100; }, 1);
    reject([] { world.ground = 4.3f; }, 1);
    reject([] { world.ground = 4.8f; }, 1);
    reject([] { world.ground = nan_value; }, 1);
    reject([] { world.normal = {0, .6f, .8f}; }, 1);
    reject([] { world.normal = {0, 0, 2}; }, 1);
    reject([] { world.normal = {0, nan_value, 1}; }, 1);
}

void identity() {
    world = {};
    emoto::Tracker t;
    emoto::Sample s;
    CHECK(!t.sample({}, light, 7, 10, s));
    CHECK(!t.sample(ride, light, 0, 10, s));
    CHECK(!t.sample(ride, 1234, 7, 10, s));
    CHECK(world.model_queries == 0);
    CHECK(t.sample(ride, light, 7, 10, s));
    CHECK(!t.sample(different, light, 7, 30, s));
    CHECK(!t.sample(ride, ultra, 7, 30, s));
    CHECK(s.fov_deg == 0 && s.bike[0] == 0 && s.speed_mps == 0);
    CHECK(world.model_queries == 1);
    world.model = light ^ (1ull << 50); // same low 32 bits, wrong key
    CHECK(!t.sample(ride, light, 7, 30, s));
    world.model = light;
    world.ms += 20;
    CHECK(!t.sample(ride, light, 7, 50, s)); // retired
    CHECK(t.sample(different, light, 8, 50, s));
    world.exists = 0x100;
    CHECK(!t.sample(different, light, 8, 70, s));
    world.exists = 1;
    CHECK(!t.sample(different, light, 8, 90, s));
    t.reset();
    CHECK(t.sample(different, light, 8, 90, s));
    world.vehicle = 0;
    CHECK(!t.sample(different, light, 8, 110, s));
    world.vehicle = 1;
    world.dead = 0x101;
    CHECK(!t.sample(different, light, 9, 130, s));
    world.dead = 0;
    world.missing = 0x4F1ED7B7E7660CD7ull;
    CHECK(!t.sample(different, light, 10, 150, s));
}

void orientation() {
    world = {};
    emoto::Tracker t;
    emoto::Sample s;
    world.right = {.8f, 0, -.6f};
    world.up = {.6f, 0, .8f};
    CHECK(t.sample(ride, light, 101, 1, s));
    CHECK(s.fov_deg == 65 && s.speed_mps == 10 && s.camera[1] == 15 && s.bike[1] == 20);
    CHECK(close_to(s.right[2], -.6f) && close_to(s.up[0], .6f) && close_to(s.forward[1], 1));
    CHECK(s.camera_right[0] == 1 && s.camera_forward[1] == 1 && s.camera_up[2] == 1);
    world.camera = {15, 20, 6};
    world.rot = {-.2f, .3f, half_pi};
    world.ms += 20;
    CHECK(t.sample(ride, light, 101, 21, s));
    CHECK(close_to(s.camera_forward[0], -std::cos(.2f)) && close_to(s.camera_forward[2], -std::sin(.2f)));
    CHECK(close_to(s.camera_right[1], std::cos(.3f)) && close_to(s.camera_up[1], std::sin(.3f)));
    world.right = {1, 0, 0};
    world.forward = {0, .6f, .8f};
    world.up = {0, -.8f, .6f};
    world.ms += 20;
    CHECK(t.sample(ride, light, 101, 41, s));
    CHECK(close_to(s.forward[2], .8f) && close_to(s.up[1], -.8f));
}

void visibility() {
    emoto::Tracker t;
    emoto::Sample s;
    auto reject = [&](auto invalidate) {
        world = {};
        t.reset();
        CHECK(t.sample(ride, light, 1, 10, s));
        world.ms += 20;
        invalidate();
        CHECK(!t.sample(ride, light, 1, 30, s));
        CHECK(s.fov_deg == 0 && s.travel_m == 0 && s.speed_mps == 0);
    };
    reject([] { world.rot.x = nan_value; });
    reject([] { world.rot.z = 90; });
    reject([] { world.fov = 0; });
    reject([] { world.fov = nan_value; });
    reject([] { world.camera.y = 25; }); // behind
    reject([] { world.camera = {10, 19, 5.5f}; }); // near cockpit
    reject([] { world.first_aim = 0x101; });
    reject([] { world.gameplay = 0x100; });
    reject([] { world.faded_in = 0; });
    reject([] { world.bike.z = nan_value; });
    reject([] { world.forward = world.up; });
    reject([] { world.right.x = -1; }); // mirrored
    reject([] { world.up.z = .75f; });
    reject([] { world.speed = nan_value; });
    reject([] { world.speed = 221.f; });
    reject([] { world.camera.x = 100001.f; });
    reject([] { world.frame = 0; });
    reject([] { world.missing = 0x7B9BA9DBEBFE7717ull; });
    reject([] { world.occluded = 0x101; });
    const auto queried = world.occlusion_queries;
    world.ms += 20;
    CHECK(t.sample(ride, light, 1, 50, s, false)); // donor already suppressed
    CHECK(queried == world.occlusion_queries && s.travel_m == 0);
}

void motion() {
    world = {};
    emoto::Tracker t;
    emoto::Sample s;
    auto tick = [&](uint64_t wall) {
        world.ms += 20;
        return t.sample(ride, light, 1, wall, s);
    };
    CHECK(tick(1000) && s.travel_m == 0);
    world.bike.y += .2f;
    CHECK(tick(1020) && close_to(s.travel_m, .2f));
    world.bike.y -= .2f;
    CHECK(tick(1040) && close_to(s.travel_m, -.2f));
    world.bike.x += .2f;
    CHECK(tick(1060) && s.travel_m == 0);
    CHECK(!t.sample(ride, light, 1, 1080, s)); // paused game clock
    CHECK(!t.sample(ride, light, 1, 1100, s));
    world.bike.y += .2f;
    CHECK(tick(1120) && s.travel_m == 0);
    world.bike.y += 12.f;
    CHECK(tick(1140) && s.travel_m == 0);
    world.bike.y += .2f;
    CHECK(tick(1700) && s.travel_m == 0); // script stalled
    world.bike.y += .2f;
    CHECK(tick(1720) && close_to(s.travel_m, .2f));
    world.ms += 20;
    world.bike.y += .2f;
    CHECK(t.sample(ride, light, 2, 1740, s) && s.travel_m == 0 && s.steer_rad == 0);
    t.reset();
    world.ms = UINT32_MAX - 25;
    CHECK(tick(1800) && s.travel_m == 0);
    world.bike.y += .2f;
    CHECK(tick(1820) && close_to(s.travel_m, .2f)); // timer rollover
    world.bike.y += .2f;
    CHECK(tick(1820) && close_to(s.travel_m, .2f)); // same coarse wall tick
    world.bike.y += 25.5f;
    world.ms += 120;
    world.speed = 220.f;
    CHECK(t.sample(ride, light, 1, 1940, s) && s.travel_m == 0); // renderer's hard travel limit
}

// Follow a short circular arc in the mock's XY plane. Neither simulation
// dt nor wheel travel may be accumulated along with fork deflection.
emoto::Sample arc(emoto::Tracker& t, uint32_t ms, float metres, float yaw, uint32_t slot = 0) {
    const float angle = std::atan2(world.forward.x, world.forward.y);
    world.bike.x += metres * std::sin(angle + .5f * yaw);
    world.bike.y += metres * std::cos(angle + .5f * yaw);
    world.right = {std::cos(angle + yaw), -std::sin(angle + yaw), 0};
    world.forward = {std::sin(angle + yaw), std::cos(angle + yaw), 0};
    world.ms += ms;
    world.frame = static_cast<float>(ms) * .001f;
    emoto::Sample s;
    CHECK(t.sample(ride, world.model, 1, world.ms, s, true, false, nullptr, slot));
    CHECK(std::abs(s.steer_rad) <= .6f);
    return s;
}

void slow_turns() {
    // A 350 mm/s turn covers 12 mm per tick at 30 Hz, but only 3 mm
    // at 120 Hz. The rendered fork should trace the same bend at every rate.
    for (unsigned slot : {1u, 2u, 5u}) for (unsigned hz : {30u, 60u, 120u}) {
        world = {};
        const auto model = expects_manchez(slot) ? ultra : light;
        world.model = model;
        world.speed = .35f;
        emoto::Tracker t;
        emoto::Sample s;
        CHECK(t.sample(ride, model, 1, world.ms, s));
        const float base = slot == 1 ? 1.255f : slot == 5 ? 1.30f : 1.38f;
        for (float curvature : {.32f, -.32f, 1.f, -1.f}) {
            for (unsigned i = 1; i <= hz; ++i) {
                const auto dt = i * 1000 / hz - (i - 1) * 1000 / hz;
                const float seconds = static_cast<float>(dt) * .001f;
                const float travel = world.speed * seconds;
                s = arc(t, dt, travel, travel * curvature, slot);
                CHECK(close_to(s.travel_m, travel) && close_to(t.motion_dt(), seconds));
            }
            const float target = std::abs(curvature) < 1.f ? std::atan(base * curvature)
                                                          : std::copysign(.6f, curvature);
            CHECK(std::abs(s.steer_rad - target) < .002f);
        }
    }

    world = {};
    world.speed = .375f;
    emoto::Tracker t;
    emoto::Sample s;
    CHECK(t.sample(ride, light, 1, world.ms, s));
    auto half = [&] { return arc(t, 16, .006f, .002f).steer_rad; };
    CHECK(half() == 0.f);
    CHECK(arc(t, 16, .006f, -.002f).steer_rad == 0.f); // opposite arc starts fresh
    CHECK(half() == 0.f);
    const float locked = half();
    CHECK(locked > 0.f);
    CHECK(arc(t, 16, .006f, -.002f).steer_rad < locked); // unload immediately
    CHECK(arc(t, 16, -.006f, .002f).steer_rad == 0.f); // backing up
    CHECK(arc(t, 16, -.006f, .002f).steer_rad < 0.f);
    CHECK(half() == 0.f);
    CHECK(!t.sample(ride, light, 1, world.ms, s)); // paused game clock
    CHECK(arc(t, 16, .006f, .002f).travel_m == 0.f);
    CHECK(half() == 0.f);
    world.frame = 0.f; // retained Studio view, bypasses sample()
    CHECK(t.studio_view(s).state == emoto::Tracker::CameraCheck::Frozen);
    CHECK(half() == 0.f);
    CHECK(arc(t, 16, 2.f, 0.f).travel_m == 0.f); // teleport
    CHECK(half() == 0.f);
    CHECK(arc(t, 60, .006f, .002f).steer_rad == 0.f); // expired 16 + 60 ms pair
    CHECK(arc(t, 16, 0.f, .005f).steer_rad == 0.f); // no longitudinal travel
    CHECK(half() == 0.f);
    CHECK(half() > 0.f);
}

float corner(uint64_t model, float angle, float travel) {
    world = {};
    world.model = model;
    emoto::Tracker t;
    emoto::Sample s;
    CHECK(t.sample(ride, model, 1, 1000, s));
    world.ms += 20;
    world.right = {std::cos(angle), -std::sin(angle), 0};
    world.forward = {std::sin(angle), std::cos(angle), 0};
    world.bike.x += travel * std::sin(angle * .5f);
    world.bike.y += travel * std::cos(angle * .5f);
    CHECK(t.sample(ride, model, 1, 1020, s));
    CHECK(close_to(s.travel_m, travel) && std::abs(s.steer_rad) <= .6f);
    return s.steer_rad;
}
}

int main() {
    fan_deck_calibration();
    rocket_pods();
    rocket_focus();
    rocket_current_chassis();
    daylight_samples();
    daylight_requires_current_exterior();
    bee_road_lights();
    identity();
    orientation();
    visibility();
    motion();
    slow_turns();
    binding();
    volta_preflight();
    ember_pack_preflight();
    curb_preflight();
    calibrated_ground_pair();
    conditional_restore();
    deferred_switch_release();
    exact_mount();
    visibility_methods();
    session_ride();
    rider_visibility();
    parked_to_riding();
    changing_seats();
    dismount_after_hitch();
    remount_after_hitch();
    delayed_entry_target();
    direct_mount_handoff();
    confirmed_entry_handoff();
    bee_mount_receipts();
    alternate_ride_receipts();
    lineup_ground();
    bee_pickup();
    bee_parked_fade();
    negotiated_parked_fade();
    mounted_passenger_diagnostics();
    mounted_focus_diagnostics();
    mounted_pose_diagnostics();
    idle_orbit();
    live_exterior_cinema();
    airborne_camera_handoff();
    airborne_empty_seat();
    bee_close_exit();
    bee_close_ride();
    parked_inspection();
    frozen_studio();
    studio_orbit();
    park_in_camera_view();
    park_near_ground();
    parked_handoff_waits_for_support();
    fresh_seat_contact();
    impact_and_refit();
    bounded_cleanup();
    versions_and_spin();
    drivetrain_landings();
    ember_chain_session();
    wheel_contact();
    rolling_contact();
    mounted_ground_diagnostics();
    parked_lean_contact();
    parked_spawn_support();
    floor_readings();
    restoration();
    const float right = corner(light, .04f, .2f);
    CHECK(right > 0 && corner(ultra, .04f, .2f) > right);
    CHECK(close_to(corner(light, -.04f, .2f), -right));
    CHECK(close_to(corner(light, -.04f, -.2f), right));
    CHECK(corner(light, .04f, 0.f) == 0.f);
    std::puts("E-moto V1 through V5, daylight, slope, lean, floor, burnout, binding, visibility and restore checks passed.");
}
