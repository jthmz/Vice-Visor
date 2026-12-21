// Offline C++17 check. This translation unit needs no SDK, game or DLL.
// Example: c++ -std=c++17 controls_test.cpp -o controls_test && ./controls_test
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <limits>
#include <string>
#include <vector>

// Remain effective with NDEBUG, including in a release build.
#define CHECK(expression) do { if (!(expression)) { \
    std::fprintf(stderr, "controls_test.cpp line %d: %s\n", __LINE__, #expression); \
    std::exit(EXIT_FAILURE); \
} } while (false)

using Hash = uint32_t;
constexpr bool TRUE = true, FALSE = false;
struct Entity {
    uint64_t id = 0, generation = 0;
    bool valid() const { return id != 0 || generation != 0; }
    bool operator==(Entity e) const { return id == e.id && generation == e.generation; }
    bool operator!=(Entity e) const { return !(*this == e); }
};
using Ped = Entity;
using Vehicle = Entity;
struct Vector3 { float x = 0, y = 0, z = 0, _w = 0; };

namespace fake {
constexpr Ped joe{1, 1}, other{1, 2};
constexpr Vehicle coupe{2, 1}, van{2, 2};
constexpr Hash initial_sky = 0x5EBC0DF0u; // am_overcast, outside the menu's presets
struct Rate { Entity target; float multiplier; };
struct Scene {
    Ped player = joe, driver = joe;
    Vehicle ride{}, parked{}, deleted{};
    bool is_vehicle = true, allow_parts = true;
    int calls = 0, hour = -1, lights = -1;
    int minute = 0, second = 0, ms_per_minute = 5000;
    bool paused = false, reject_time = false, cutscene = false, loading = false, switching = false;
    unsigned time_writes = 0;
    bool fixed = false, washed = false;
    float body = 0, engine = 0, tank = 0, speed = 0;
    float throttle = 0, brake = 0, handbrake = 0, exit_control = 0, steer = 0, lean = 0;
    bool extended = false, ultra = false;
    bool dismount = false, ragdoll = false, padded_foot_flag = false;
    Vector3 position{}, forward{0, 1, 0};
    Vector3 velocity{}, attitude{};
    unsigned velocity_calls = 0, attitude_calls = 0;
    unsigned accelerator_blocks = 0;
    float clearance = 0.f, upright = 1.f;
    uint32_t game_ms = 0;
    uint64_t missing_native = 0;
    bool air = false, water = false, collision = false, wheels = true, burnout = false;
    bool gameplay = true, faded = false, dying = false, dead = false, focused = true;
    std::vector<float> nudges;
    unsigned cleaned = 0;
    int count = 0;
    uint32_t part = 0;
    uint64_t model = 0;
    bool can_read_model = true;
    bool can_read_slots = true, can_read_rgb = true;
    uint64_t now = 0;
    unsigned waits = 0;
    void (*on_wait)(unsigned) = nullptr;
    uint32_t boost_slot = 0xCF237743;
    uint32_t tire_slot = 0x85BE39BE, road_slot = 0x85BE39BE, preset_slot = 0x892F1B11, reject = 0;
    std::vector<uint32_t> removed;
    int part_reads = 0, rgb_reads = 0;
    std::vector<uint32_t> installed;
    std::vector<std::string> logs;
    Hash weather = initial_sky, next_weather = initial_sky;
    bool reject_weather = false, persist = false;
    bool keep_previous = false, keep_next = false;
    unsigned weather_writes = 0, weather_clears = 0, weather_reads = 0, bolts = 0;
    uint32_t atmosphere = 1, rain_boost = 0;
    float wind = -1.f;
    std::vector<uint32_t> pulses;
    std::vector<Rate> rates;
    std::vector<uint32_t> parts;

    void check_player(Ped p) { ++calls; CHECK(p == player); }
    void check_car(Vehicle v) {
        ++calls;
        CHECK(v.valid() && v == ride && v != deleted && is_vehicle && player == driver);
    }
    void last_rate(Entity expected, float rate) const {
        CHECK(!rates.empty());
        CHECK(rates.back().target == expected && rates.back().multiplier == rate);
    }
} scene;
} // namespace fake
using fake::scene;

using DWORD = uint32_t;
int GetForegroundWindow() { return 1; }
DWORD GetCurrentProcessId() { return 111; }
DWORD GetWindowThreadProcessId(int window, DWORD* result) {
    CHECK(window == 1);
    *result = scene.focused ? GetCurrentProcessId() : 112;
    return 1;
}

namespace { Ped local_player() { return scene.player; } }
void scriptWait(unsigned ms) {
    ++scene.waits;
    scene.now += ms ? ms : 16;
    if (scene.on_wait) scene.on_wait(scene.waits);
}
namespace PAD {
void DISABLE_CONTROL_ACTION(int index, uint32_t key, bool disable) {
    CHECK(index == 0 && key == 0x5B9FD4E2u && disable);
    CHECK(scene.model == 0x502184DCCEADEC47ull && scene.player == scene.driver && !scene.dismount);
    ++scene.accelerator_blocks;
}
float GET_CONTROL_NORMAL(int index, uint32_t key) {
    CHECK(scene.focused && index == 0 && scene.missing_native != 0xACD84A9C13C36472ull);
    if (key == 0x65D24C98u) return scene.handbrake;
    if (key == 0xFEFAB9B4u) return scene.exit_control;
    if (key == 0xF1E2852Cu) return scene.steer;
    if (key == 0x8A81C00Cu) return scene.lean;
    CHECK(key == 0x5B9FD4E2u || key == 0x6E1F639Bu);
    return key == 0x5B9FD4E2u ? scene.throttle : scene.brake;
}
}

namespace ENTITY {
float GET_ENTITY_SPEED(Entity e) {
    CHECK(scene.missing_native != 0x5ACC207E04945AEFull);
    scene.check_car(e);
    return scene.speed;
}
Vector3 GET_ENTITY_COORDS(Entity e, bool flag) { scene.check_car(e); CHECK(!flag); return scene.position; }
Vector3 GET_ENTITY_FORWARD_VECTOR(Entity e) { scene.check_car(e); return scene.forward; }
float GET_ENTITY_HEIGHT_ABOVE_GROUND(Entity e, bool flag) {
    scene.check_car(e); CHECK(!flag); return scene.clearance;
}
float GET_ENTITY_UPRIGHT_VALUE(Entity e) { scene.check_car(e); return scene.upright; }
void SET_ENTITY_VELOCITY(Entity e, Vector3 v) {
    scene.check_car(e);
    CHECK(scene.gameplay && !scene.faded && !scene.collision && !scene.water && !scene.dead);
    CHECK(!scene.dismount && !scene.ragdoll && !scene.dying);
    CHECK(scene.upright >= .5f);
    if (scene.model == 0x10D323D555AC74DBull || scene.model == 0x502184DCCEADEC47ull) {
        CHECK(!scene.missing_native && !scene.air && scene.wheels && !scene.burnout);
        CHECK(scene.throttle >= .75f && scene.brake <= .05f && scene.handbrake <= .05f && scene.exit_control <= .05f);
        CHECK(std::abs(scene.steer) < .30f && scene.speed > 2.f);
        const float dx = v.x-scene.velocity.x, dy = v.y-scene.velocity.y;
        CHECK(v.z == scene.velocity.z && std::hypot(dx,dy) <= .45001f);
        CHECK(dx*scene.forward.x + dy*scene.forward.y > 0.f);
        CHECK(std::abs(dx*scene.forward.y - dy*scene.forward.x) < .00001f);
        CHECK(std::sqrt(v.x*v.x+v.y*v.y+v.z*v.z) <=
              ((scene.extended ? 150.f : 120.f) + (scene.ultra ? 15.f : 0.f)) * .44704f + .00001f);
    }
    scene.velocity = v;
    ++scene.velocity_calls;
}
void SET_ENTITY_ROTATION(Entity e, Vector3 v, int order, bool check_dead) {
    scene.check_car(e);
    CHECK(scene.air && order == 2 && check_dead);
    scene.attitude = v;
    ++scene.attitude_calls;
}
int IS_ENTITY_DEAD(Entity e) { scene.check_car(e); return scene.dead; }
int IS_ENTITY_IN_AIR(Entity e) { scene.check_car(e); return scene.air ? 0x180 : 0x100; }
int IS_ENTITY_IN_WATER(Entity e) { scene.check_car(e); return scene.water; }
int HAS_ENTITY_COLLIDED_WITH_ANYTHING(Entity e) { scene.check_car(e); return scene.collision; }
int DOES_ENTITY_EXIST(Entity e) { ++scene.calls; return e.valid() && e != scene.deleted; }
int IS_ENTITY_A_VEHICLE(Entity e) { ++scene.calls; return scene.is_vehicle && e.valid() && e != scene.deleted; }
}
namespace CAM {
int IS_GAMEPLAY_CAM_RENDERING() { return scene.gameplay; }
int IS_SCREEN_FADED_IN() { return !scene.faded; }
}
namespace PED {
int IS_PED_DEAD_OR_DYING(Ped p, bool flag) { scene.check_player(p); CHECK(!flag); return scene.dying; }
Vehicle GET_VEHICLE_PED_IS_USING(Ped p, bool last) {
    scene.check_player(p); CHECK(!last); return scene.ride;
}
int IS_PED_ON_FOOT(Ped p) {
    scene.check_player(p);
    return (scene.padded_foot_flag ? 0x100 : 0) | int(!scene.ride.valid() || scene.dismount);
}
int IS_PED_RAGDOLL(Ped p) { scene.check_player(p); return scene.ragdoll ? 0x101 : 0x100; }
void SET_PED_MOVE_RATE_OVERRIDE(Ped p, float rate) {
    scene.check_player(p); scene.rates.push_back({p, rate});
}
void CLEAR_PED_ENV_DIRT(Ped p) { scene.check_player(p); scene.cleaned |= 1; }
void CLEAR_PED_WETNESS(Ped p) { scene.check_player(p); scene.cleaned |= 2; }
void CLEAR_PED_BLOOD_DAMAGE(Ped p) { scene.check_player(p); scene.cleaned |= 4; }
}
namespace VEHICLE {
int IS_VEHICLE_ON_ALL_WHEELS(Vehicle v) { scene.check_car(v); return scene.wheels ? 0x101 : 0x100; }
int IS_VEHICLE_IN_BURNOUT(Vehicle v) { scene.check_car(v); return scene.burnout; }
void SET_VEHICLE_FORWARD_SPEED(Vehicle v, float speed, bool flag) {
    scene.check_car(v);
    CHECK(!flag && !scene.missing_native && scene.gameplay && !scene.faded);
    if (scene.model == 0x3CBD42C50F146E14ull) {
        CHECK(scene.speed >= .75f && speed > scene.speed && speed <= scene.speed + .60005f);
        CHECK(scene.handbrake <= .05f && scene.exit_control <= .05f && !scene.ragdoll);
    } else if (scene.model == 0x8EA8FC103C513F9Aull) {
        CHECK(scene.speed >= 1.5f && speed > scene.speed && speed <= 68.f * .44704f);
        CHECK(speed <= scene.speed + .43001f && std::abs(scene.steer) < .16f);
        CHECK(scene.handbrake <= .05f && scene.exit_control <= .05f && !scene.ragdoll && !scene.dismount);
    } else {
        CHECK(scene.model == 0x10D323D555AC74DBull || scene.model == 0x502184DCCEADEC47ull ||
              scene.model == 0x736D06980A834213ull);
        const float end = (scene.extended ? 150.f : 120.f) + (scene.ultra ? 15.f : 0.f);
        CHECK(!scene.ultra || scene.model == 0x502184DCCEADEC47ull);
        CHECK(scene.speed > 2.f && speed > scene.speed && speed <= end * .44704f);
        CHECK(std::abs(scene.steer) < .40f);
        CHECK(speed <= scene.speed + .45001f);
        CHECK(scene.handbrake <= .05f && scene.exit_control <= .05f && !scene.ragdoll && !scene.dismount);
    }
    CHECK(scene.throttle >= .75f && scene.brake <= .05f && scene.wheels && !scene.burnout);
    CHECK(!scene.air && !scene.water && !scene.collision && !scene.dead && !scene.dying);
    scene.nudges.push_back(speed);
}
Ped GET_PED_IN_VEHICLE_SEAT(Vehicle v, int seat) {
    ++scene.calls; CHECK(seat == -1 && v == scene.ride); return scene.driver;
}
void SET_VEHICLE_FIXED(Vehicle v) { scene.check_car(v); scene.fixed = true; }
void SET_VEHICLE_BODY_HEALTH(Vehicle v, float h) { scene.check_car(v); scene.body = h; }
void SET_VEHICLE_ENGINE_HEALTH(Vehicle v, float h) { scene.check_car(v); scene.engine = h; }
void SET_VEHICLE_PETROL_TANK_HEALTH(Vehicle v, float h) { scene.check_car(v); scene.tank = h; }
void SET_VEHICLE_DIRT_LEVEL(Vehicle v, float d) {
    if (v == scene.parked) CHECK(v.valid() && v != scene.deleted);
    else scene.check_car(v);
    scene.washed = (d == 0);
}
void SET_VEHICLE_LIGHTS(Vehicle v, int state) {
    if (v == scene.parked) CHECK(v.valid() && v != scene.deleted && scene.is_vehicle);
    else scene.check_car(v);
    scene.lights = state;
}
void SET_VEHICLE_CHEAT_POWER_INCREASE(Vehicle v, float rate) {
    // Returning the previous car to normal after exiting is allowed.
    if (rate == 1.0f) { ++scene.calls; CHECK(v.valid() && v != scene.deleted); }
    else scene.check_car(v);
    scene.rates.push_back({v, rate});
}
}
uint64_t GetTickCount64() { return scene.now; }
bool removeVehiclePart(Vehicle v, uint32_t id) {
    scene.check_car(v);
    CHECK(id == 0x4F358237u || id == 0x587B20F4u); // Tread rollback or explicit Nitrous removal.
    scene.removed.push_back(id);
    return scene.allow_parts && scene.reject != id;
}
bool addVehiclePart(Vehicle v, uint32_t id) {
    if (v == scene.parked) CHECK(v.valid() && v != scene.deleted);
    else scene.check_car(v);
    CHECK(id != 0);
    scene.parts.push_back(id);
    scene.part = id;
    return scene.allow_parts && scene.reject != id;
}
int getVehicleParts(Vehicle v, uint32_t* out, int cap) {
    if (v == scene.parked) CHECK(v.valid() && v != scene.deleted);
    else scene.check_car(v);
    ++scene.part_reads;
    CHECK(cap > 0);
    if (!scene.installed.empty()) {
        const auto n = static_cast<int>(scene.installed.size());
        for (int i = 0; i < n && i < cap; ++i) out[i] = scene.installed[i];
        return n;
    }
    out[0] = scene.part;
    return scene.count;
}
void logLine(const char* text) { scene.logs.emplace_back(text); }
bool nativeExists(uint64_t hash) {
    if (hash == scene.missing_native) return false;
    switch (hash) {
    case 0xE140157F368C1995ull: case 0x04D21127C5AD3A60ull:
    case 0x3D4E6E6637D30DF7ull: case 0x47DC2440B1E9DDCEull: case 0x9D4A0F7F49EFE541ull:
    case 0x9AFE13AD1B3472EDull: case 0x6471F11FF69D8A77ull: case 0x6F9A64F38E2B40A7ull:
    case 0xAD6886E212DF34E0ull: case 0x5729033625EDA6F2ull: return true;
    case 0xAD41E5E73182066Bull: case 0xACD84A9C13C36472ull:
    case 0x4C80A64DFE011982ull: case 0xA7E3A4AAB81B1688ull: return true;
    case 0x5ACC207E04945AEFull: case 0x60ED09180606D50Bull: case 0x582C0998B0981713ull:
    case 0x6C660BB25792A0F9ull: case 0xA44F6468DBED263Full: case 0x18AFB44582A4E077ull:
    case 0xB68DFF497791C813ull: case 0x53BB98DC221A3EDAull: case 0x38B06F0020E78AE1ull:
    case 0xD69AB11FF2A2EE6Aull: case 0x03F9F3B7C0AFD657ull: case 0x7736AFC7CCE82124ull:
    case 0xB7CB1BED799F158Eull: case 0x0430B50DC8065BD9ull: return true;
    case 0xAE9F3C41A9C67419ull: case 0x5F709C16F2C4A451ull:
    case 0x95BE623A0D24F67Eull: case 0x91692E90E3664484ull: case 0x0121BBE16337CEB2ull: return true;
    case 0x01F6A4A5A6E8B0E5ull: case 0xECE1B51627A201A3ull: // set / release persistent weather
    case 0x09D5557CAEFDE2C9ull: case 0x4358CD16B414BD51ull: // next / previous weather
    case 0x3ECFDDB46CE4A0B3ull: case 0x23FB56602FF3D27Dull: // rain level / wind
    case 0xAEF05F7FC9624A4Dull: return true; // lightning
    default: break;
    }
    if (hash == 0xAC7E989CA0303B7Aull) return scene.can_read_slots;
    if (hash == 0xCC9674C536710C5Cull) return scene.can_read_rgb;
    CHECK(hash == 0x6DEF2C9A2589560Cull);
    return scene.can_read_model;
}
namespace vh {
template<class T> T invoke(uint64_t hash) {
    CHECK(hash == 0xE140157F368C1995ull && nativeExists(hash));
    return scene.paused ? 0x180 : 0x100;
}
template<class T> T invoke(uint64_t hash, Vehicle car, bool relative) {
    scene.check_car(car);
    CHECK(hash == 0x95BE623A0D24F67Eull && !relative && nativeExists(hash));
    return scene.velocity;
}
template<class T> T invoke(uint64_t hash, Vehicle car) {
    CHECK(nativeExists(hash) && (car == scene.ride || car == scene.parked));
    return static_cast<T>(scene.model);
}
template<class T> T invoke(uint64_t hash, uint32_t item) {
    CHECK(hash == 0xAC7E989CA0303B7Aull && nativeExists(hash));
    switch (item) {
    case 10: case 11: return 0xFDB508CB;
    case 20: return 0x96853611;
    case 0x1E999670: return 0x6111A819;
    case 0x1B03E709: return 0x0EE0D415;
    case 0xD129E425: return 0x805D8F10;
    case 0x9FDFDD32: case 0x14D06071: case 0xA70104D4: case 100: return scene.tire_slot;
    case 0x33BC8B03: return scene.road_slot;
    case 0xDEF5D9C1: case 0x37E6CF97: case 0x9D8CC7A6: return scene.preset_slot;
    case 0x4F358237: case 101: return 0x892F1B11;
    case 0x587B20F4: return scene.boost_slot;
    case 102: return 0xCF237743; // Another boost part.
    default: return 0;
    }
}
template<class T> T invoke(uint64_t hash, uint32_t item, int32_t* r, int32_t* g, int32_t* b) {
    CHECK(hash == 0xCC9674C536710C5Cull && nativeExists(hash));
    ++scene.rgb_reads;
    *r = 31; *g = 89; *b = item == 20 ? 290 : 211;
    return true;
}
}
namespace AUDIO { int _0x5729033625EDA6F2() { return scene.cutscene ? 0x101 : 0x100; } }
namespace DLC { int GET_IS_LOADING_SCREEN_ACTIVE() { return scene.loading ? 0x101 : 0x100; } }
namespace STREAMING { int IS_PLAYER_SWITCH_IN_PROGRESS() { return scene.switching ? 0x101 : 0x100; } }
namespace PLAYER { Ped PLAYER_PED_ID() { return scene.player; } }
namespace CLOCK {
int GET_CLOCK_HOURS() { return scene.hour; }
int GET_CLOCK_MINUTES() { return scene.minute; }
int GET_CLOCK_SECONDS() { return scene.second; }
int GET_MILLISECONDS_PER_GAME_MINUTE() { return scene.ms_per_minute; }
void SET_CLOCK_TIME(int hour, int minute, int second, bool flag) {
    CHECK(!flag && !scene.paused && !scene.loading && !scene.cutscene && !scene.switching);
    CHECK(hour >= 0 && hour < 24 && minute >= 0 && minute < 60 && second >= 0 && second < 60);
    ++scene.calls;
    ++scene.time_writes;
    if (scene.reject_time) return;
    scene.hour = hour;
    scene.minute = minute;
    scene.second = second;
}
}
namespace MISC {
int GET_GAME_TIMER() { return static_cast<int>(scene.game_ms); }
void CLEAR_WEATHER_TYPE_PERSIST() {
    CHECK(nativeExists(0xECE1B51627A201A3ull));
    ++scene.calls;
    ++scene.weather_clears;
    scene.persist = false; // releasing the lock alone does not restore the previous sky
}
void SET_WEATHER_TYPE(Hash key, bool now, bool persist, bool transition, float seconds, int flags, bool clear) {
    CHECK(nativeExists(0x01F6A4A5A6E8B0E5ull));
    CHECK(key && now && !transition && seconds == 0.f && flags == (persist ? 2 : 0) && !clear);
    ++scene.calls;
    ++scene.weather_writes;
    if (scene.reject_weather) return; // native is void, the title can ignore a request
    if (!scene.keep_previous) scene.weather = key;
    if (!scene.keep_next) scene.next_weather = key;
    scene.persist = persist;
}
Hash GET_PREV_WEATHER_TYPE_HASH_NAME() {
    CHECK(nativeExists(0x4358CD16B414BD51ull));
    ++scene.weather_reads;
    return scene.weather;
}
Hash GET_NEXT_WEATHER_TYPE_HASH_NAME() {
    CHECK(nativeExists(0x09D5557CAEFDE2C9ull));
    ++scene.weather_reads;
    return scene.next_weather;
}
float GET_RAIN_LEVEL() {
    CHECK(nativeExists(0x3ECFDDB46CE4A0B3ull));
    return 0.f; // the sky can be accepted before any rain is visible
}
void SET_WIND_SPEED(float speed) {
    CHECK(nativeExists(0x23FB56602FF3D27Dull));
    CHECK(speed == 12.f || speed == -1.f);
    scene.wind = speed;
}
void FORCE_LIGHTNING_FLASH() {
    CHECK(nativeExists(0xAEF05F7FC9624A4Dull));
    CHECK(scene.gameplay && !scene.faded && scene.atmosphere != 2);
    ++scene.bolts;
}
}

#include "../controls.hpp"

namespace {
using namespace fake;
using visor::Controls;
using Fit = Controls::Fit;

void reject_bad_commands() {
    scene = {};
    Controls c;
    CHECK(!c.active() && c.apply(20, 7, Ped{}) == 2);
    CHECK(c.apply(999, 0, joe) == 2);
    constexpr struct { uint32_t op, count; } cases[] = {
        {10, 1}, {11, 1}, {12, 9}, {13, 8}, {14, 2}, {15, 6}, {16, 4}, {17, 8}, {18, 14}, {19, 9},
        {20, 24}, {21, 8}, {22, 3}, {30, 3}, {31, 4}, {67, 3}
    };
    for (auto entry : cases) {
        CHECK(c.apply(entry.op, entry.count, joe) == 5);
        CHECK(c.apply(entry.op, UINT64_MAX, joe) == 5);
    }
    c.tick(joe);
    CHECK(scene.calls == 0);
    for (uint32_t op = 10; op <= 19; ++op) {
        scene = {};
        if (op == 18) {
            CHECK(c.apply(op, 0, joe) == 5 && !scene.calls);
            continue;
        }
        CHECK(c.apply(op, 0, joe) == 3);
        scene.ride = scene.deleted = coupe;
        CHECK(c.apply(op, 0, joe) == 3);
        scene.deleted = {};
        scene.is_vehicle = false;
        CHECK(c.apply(op, 0, joe) == 6);
        scene.is_vehicle = true;
        scene.driver = other;
        CHECK(c.apply(op, 0, joe) == 6);
        CHECK(!c.active() && scene.rates.empty());
    }
}

void garage() {
    scene = {};
    Controls c;
    Vehicle car{};
    uint32_t style = 0;
    CHECK(c.capture(joe, car, style) == 3);
    scene.ride = coupe;
    scene.driver = other;
    CHECK(c.capture(joe, car, style) == 6);
    scene.driver = joe;
    CHECK(c.restore(joe, coupe, 0xFFFFFFFFu) == Fit::Partial);
    for (int i = 0; i < 8; ++i) {
        CHECK(!Controls::valid_style((Controls::sizes[i]+1) << (4*i)));
        const auto choice = i == 5 ? 3u : Controls::sizes[i]-1; // Preserve legacy Smooth fixture.
        CHECK(c.apply(Controls::ops[i], choice, joe) == (i == 4 ? 5 : 1));
    }
    scene.count = 1;
    CHECK(c.capture(joe, car, style) == 1 && car == coupe && style == 0x92408469u);
    CHECK(c.restore(joe, car, style) == Fit::Accepted);
    CHECK(scene.lights == 3 && scene.part == 0x1B03E709 && !scene.washed);
    scene.last_rate(coupe, 2.f);
    scene.count = 513;
    CHECK(c.capture(joe, car, style) == 10);
    scene.count = -1;
    CHECK(c.capture(joe, car, style) == 10);
    scene.count = 1;
    scene.ride = van;
    scene.part = 0xCCB1EBDE;
    CHECK(c.capture(joe, car, style) == 1 && style == 0x300);
    scene.allow_parts = false;
    CHECK(c.restore(joe, van, 0x300) == Fit::Partial);
    scene.driver = other;
    CHECK(c.restore(joe, van, 0x200000) == Fit::Accepted);
    scene.last_rate(coupe, 2.f);
    c.tick(joe);
    CHECK(!c.active());
    scene.last_rate(coupe, 1.f);
}

void model_trim() {
    scene = {};
    Controls c;
    scene.ride = coupe;
    constexpr auto kit = Controls::body_kit;
    constexpr uint64_t elegy = 0xD3A19CECE719C563ull;
    scene.model = static_cast<uint32_t>(elegy); // Matching low bits are insufficient.
    CHECK(c.restore(joe, coupe, kit) == Fit::Partial && scene.parts.empty());
    scene.model = elegy;
    scene.can_read_model = false;
    CHECK(c.restore(joe, coupe, kit) == Fit::Partial && scene.parts.empty());
    scene.can_read_model = true;
    CHECK(c.restore(joe, coupe, 0x9a307121u) == Fit::Accepted);
    const std::vector<uint32_t> expected = {
        0xD129E425, 0x9EF04B6F, 0xEBB33006, 0x9D331A30, 0x11B61978,
        0x616A4F6A, 0x6B5C3311, 0x568675D0, 0x1E999670, 0x1B03E709
    };
    CHECK(scene.parts == expected);
    CHECK(scene.lights == 3 && c.power_multiplier() == 5);
    CHECK(c.apply(14, 0, joe) == 1 && scene.lights == 0);
    Vehicle v{};
    uint32_t style{};
    CHECK(c.capture(joe, v, style) == 1 && style == 0x99307121u);
    for (const auto model : {0x502184DCCEADEC47ull, 0x10D323D555AC74DBull}) {
        scene.model = model;
        scene.parts.clear();
        CHECK(c.restore(joe, coupe, kit) == Fit::Accepted);
        CHECK(scene.parts.size() == 6);
        CHECK(scene.parts.front() == (model == 0x502184DCCEADEC47ull ? 0x7EFE43E3u : 0xBFF232EFu));
    }
    scene.model = 0xC63881012176A9D4ull;
    scene.parts.clear();
    CHECK(c.restore(joe, coupe, kit) == Fit::Accepted);
    const std::vector<uint32_t> enduro = {0x6D97C481, 0x3AAF03DA, 0x12FC5D13, 0x47122FD9};
    CHECK(scene.parts == enduro);
    scene.allow_parts = false;
    CHECK(c.restore(joe, coupe, kit) == Fit::Partial);
    CHECK(c.capture(joe, v, style) == 1 && !(style & kit));
}

void street_tire_stock_pairs() {
    using Tires = visor::StreetTires;
    constexpr auto bit = Tires::flag;
    struct Pair { uint64_t model; uint32_t tire, pattern; };
    constexpr Pair stock[] = {
        // ViceHook requests 20, 21, 45, 46, then the Enduro catalog pair.
        {Tires::manchez, 0xA70104D4, 0xDEF5D9C1},
        {Tires::sanchez, 0x9FDFDD32, 0x9D8CC7A6},
        {Tires::sanchez, 0x14D06071, 0xDEF5D9C1},
        {Tires::manchez, 0xA70104D4, 0x37E6CF97},
        {Tires::enduro,  0xA70104D4, 0x37E6CF97},
    };
    enum Result { Fitted, Missing, Rejected, SlotsChanged, Replaced };
    for (const auto& pair : stock) {
        for (auto outcome : {Fitted, Missing, Rejected, SlotsChanged, Replaced}) {
            scene = {};
            scene.ride = coupe;
            scene.model = pair.model;
            scene.installed = {pair.tire, pair.pattern};
            if (outcome == Rejected) scene.reject = Tires::tread;
            Controls c;
            const auto result = c.restore(joe, coupe, bit, 20, pair.model);
            CHECK(result == (outcome == Rejected ? Fit::TiresSkipped : Fit::Accepted));
            Vehicle bike{};
            uint32_t saved = 0;
            CHECK(c.capture(joe, bike, saved) == 1 && !(saved & bit));
            if (outcome == Fitted) scene.installed = {Tires::road, Tires::tread};
            if (outcome == Missing || outcome == SlotsChanged) scene.installed = {10}; // Paint only.
            if (outcome == SlotsChanged) scene.preset_slot = 0;
            if (outcome == Replaced) scene.installed = {100, 101}; // Player's new selection.
            scene.now = 401;
            c.tick(joe);
            std::vector<uint32_t> expected = {Tires::road, Tires::tread};
            if (outcome == Rejected || outcome == Missing) expected.push_back(pair.tire);
            if (outcome == Missing) expected.push_back(pair.pattern);
            CHECK(scene.parts == expected && scene.removed.empty());
            CHECK(c.capture(joe, bike, saved) == 1 && saved == (outcome == Fitted ? bit : 0u));
            if (outcome == Fitted) {
                scene.installed.push_back(pair.tire);
                CHECK(c.capture(joe, bike, saved) == 1 && !(saved & bit));
            }
        }
    }
    constexpr Pair unknown[] = {
        {Tires::manchez, 0x14D06071, 0xDEF5D9C1},
        {Tires::sanchez, 0xA70104D4, 0x37E6CF97},
        {Tires::enduro,  0xA70104D4, 0xDEF5D9C1},
        {Tires::sanchez, 0x14D06071, 0x37E6CF97},
        {Tires::manchez, 0xA70104D4, 0},
        {Tires::manchez, 0xA70104D4, 101},
    };
    auto reject = [=](Pair pair) {
        scene.ride = coupe;
        scene.model = pair.model;
        scene.installed = {pair.tire, pair.pattern};
        Controls c;
        CHECK(c.restore(joe, coupe, bit, 45, pair.model) == Fit::TiresSkipped);
        CHECK(scene.parts.empty() && scene.removed.empty());
    };
    for (auto pair : unknown) {
        scene = {};
        reject(pair);
    }
    scene = {};
    scene.tire_slot = scene.road_slot = 123;
    reject(stock[0]); // Shared but unverified slot.
    scene = {};
    scene.preset_slot = 0;
    reject(stock[2]);
}

void street_tire_cross_fit_failures(uint64_t target);

void street_tires() {
    using Tires = visor::StreetTires;
    constexpr auto bit = Tires::flag;
    CHECK(!Controls::valid_style(bit));
    CHECK(!Controls::valid_style(bit, 0xD3A19CECE719C563ull));
    constexpr struct { uint64_t model; uint32_t style; unsigned trim; const char* name; } builds[] = {
        {Tires::manchez, 0x3e200005u, 6, "Manchez"},
        {Tires::sanchez, 0x1e200006u, 6, "Sanchez"},
        // Movie bikes use their own paint pairs.
        {Tires::manchez, 0x6e200007u, 6, "Manchez"},
        {Tires::sanchez, 0x8e200003u, 6, "Sanchez"},
        {Tires::enduro,  0x5e200003u, 4, "Enduro"},
    };
    for (const auto& build : builds) {
        const auto model = build.model;
        const auto style = build.style;
        CHECK(!Controls::valid_style(bit, static_cast<uint32_t>(model)));
        CHECK(!Controls::valid_style(bit | 0x1000u, model));
        scene = {};
        scene.ride = coupe;
        scene.model = model;
        scene.installed = {Tires::dirt, 101};
        Controls c;
        CHECK(Controls::valid_style(style, model));
        CHECK(c.restore(joe, coupe, style, 17, model) == Fit::Accepted);
        CHECK(scene.parts.size() == build.trim + 4);
        CHECK(scene.parts[build.trim] == Tires::road && scene.parts[build.trim + 1] == Tires::tread);
        CHECK(scene.lights == 3 && c.power_multiplier() == 2 && scene.removed.empty());
        Vehicle v{};
        uint32_t captured = 0;
        CHECK(c.capture(joe, v, captured) == 1 && !(captured & bit));
        c.tick(joe); // paint readback only
        const int before = scene.part_reads;
        scene.now = 399;
        c.tick(joe);
        CHECK(scene.part_reads == before);
        scene.now = 400;
        scene.installed = {Tires::road, Tires::tread};
        c.tick(joe);
        c.tick(joe);
        CHECK(scene.part_reads == before + 1 && scene.logs.back().find("road tire and tread reported") != std::string::npos);
        CHECK(scene.logs.back().find(build.name) != std::string::npos);
        CHECK(c.capture(joe, v, captured) == 1 && captured == style);
        for (uint32_t conflict : {100u, 101u}) {
            scene.installed.push_back(conflict);
            CHECK(c.capture(joe, v, captured) == 1 && !(captured & bit));
            scene.installed.pop_back();
        }
        CHECK(c.apply(14, 0, joe) == 1 && c.capture(joe, v, captured) == 1);
        CHECK(captured == (style ^ 0x03000000u));
        CHECK(c.apply(17, 0, joe) == 1 && c.capture(joe, v, captured) == 1);
        CHECK(!(captured & bit) && (captured & 0x1000u));
    }
    street_tire_stock_pairs();
    street_tire_cross_fit_failures(Tires::sanchez);
    street_tire_cross_fit_failures(Tires::enduro);

    // An incompatible road tire must leave the Enduro trim and paint usable.
    scene = {};
    scene.ride = coupe;
    scene.model = Tires::enduro;
    scene.installed = {Tires::dirt};
    scene.road_slot = 0;
    Controls enduro;
    constexpr uint32_t movie = 0x5e200003u;
    CHECK(enduro.restore(joe, coupe, movie, 27, scene.model) == Fit::TiresSkipped);
    CHECK(scene.parts.size() == 6 && scene.removed.empty());
    Vehicle vehicle{};
    uint32_t saved = 0;
    CHECK(enduro.capture(joe, vehicle, saved) == 1 && saved == (movie & ~bit));

    // Independent Dream Garage slots can stream in together.
    scene = {};
    scene.ride = coupe;
    scene.parked = van;
    scene.model = Tires::manchez;
    scene.installed = {Tires::dirt};
    Controls c;
    CHECK(c.restore(joe, coupe, bit, 25, scene.model) == Fit::Accepted);
    CHECK(c.restore(joe, van, bit, 26, scene.model) == Fit::Accepted);
    scene.installed = {Tires::road, Tires::tread};
    scene.now = 500;
    c.tick(joe);
    CHECK(scene.part_reads == 4 && scene.logs.size() == 2);
}

void street_tire_cross_fit_failures(uint64_t target) {
    using Tires = visor::StreetTires;
    constexpr auto bit = Tires::flag;
    for (int i = 0; i < 7; ++i) {
        Controls c;
        scene = {};
        scene.ride = coupe;
        scene.model = target;
        scene.installed = {Tires::dirt};
        if (i == 0) scene.can_read_model = false;
        if (i == 1) scene.model = Tires::manchez;
        if (i == 2) scene.can_read_slots = false;
        if (i == 3) scene.road_slot = 0;
        if (i == 4) scene.road_slot = 124;
        if (i == 5) scene.installed = {100}; // Different tire.
        if (i == 6) scene.installed = {Tires::dirt, Tires::road};
        CHECK(c.restore(joe, coupe, bit, 23, target) == (i < 2 ? Fit::Partial : Fit::TiresSkipped));
        CHECK(scene.parts.empty() && scene.removed.empty());
    }
    for (int i = 0; i < 8; ++i) {
        Controls c;
        scene = {};
        scene.ride = coupe;
        scene.model = target;
        scene.installed = {Tires::dirt};
        if (i == 0) scene.reject = Tires::tread;
        if (i == 3) scene.installed.push_back(101);
        CHECK(c.restore(joe, coupe, bit, 24, target) == (i == 0 ? Fit::TiresSkipped : Fit::Accepted));
        if (i == 0) CHECK(scene.parts.size() == 3 && scene.parts.back() == Tires::dirt);
        if (i == 1) scene.installed = {Tires::road};
        if (i == 2 || i == 3) scene.installed = {Tires::dirt, Tires::tread};
        if (i == 4) scene.installed = {100, 101}; // User changed both slots.
        if (i == 5) scene.deleted = coupe;
        if (i == 6) scene.model = Tires::manchez;
        if (i == 7) scene.player = other;
        scene.now = 401;
        c.tick(scene.player);
        if (i == 1) CHECK(scene.parts.size() == 3 && scene.parts.back() == Tires::dirt);
        if (i == 3) CHECK(scene.parts.size() == 3 && scene.parts.back() == 101);
        if (i >= 4) CHECK(scene.parts.size() == 2);
        if (i >= 5) CHECK(scene.part_reads == 1);
        CHECK(scene.removed.size() == (i == 2 ? 1u : 0u));
    }
}

void paint_readback() {
    constexpr uint64_t elegy = 0xD3A19CECE719C563ull;
    Controls c;
    scene = {};
    scene.parked = coupe;
    scene.model = elegy;
    CHECK(c.restore(joe, coupe, 1, 40, elegy ^ (1ull << 32)) == Fit::Partial);
    CHECK(scene.parts.empty() && !scene.washed);
    CHECK(c.restore(joe, coupe, 0x98000001u, 41, elegy) == Fit::Accepted);
    CHECK(scene.washed && scene.logs.empty() && scene.part_reads == 0 && !c.active());
    // The next frame can report components, including colors the catalog
    // did not identify. Numeric RGB must never be guessed or clamped.
    scene.installed = {10, 20, 0x1E999670, 0x1B03E709, 0xD129E425};
    c.tick(joe);
    CHECK(scene.part_reads == 1 && scene.rgb_reads == 2 && scene.logs.size() == 3);
    CHECK(scene.logs[0].find("paint 41 / model D3A19CECE719C563") != std::string::npos);
    CHECK(scene.logs[1].find("primary 0000000A RGB(31,89,211)") != std::string::npos);
    CHECK(scene.logs[1].find("secondary 00000014 RGB unavailable") != std::string::npos);
    CHECK(scene.logs[2].find("1E999670, 1B03E709") != std::string::npos);
    CHECK(scene.logs[2].find("D129E425 (Twin Stripe)") != std::string::npos);
    const int calls = scene.calls;
    c.tick(joe);
    CHECK(scene.calls == calls && scene.logs.size() == 3 && scene.part_reads == 1);

    scene.can_read_rgb = false;
    scene.installed.push_back(11);
    CHECK(c.restore(joe, coupe, 1, 42, elegy) == Fit::Accepted);
    c.tick(joe);
    CHECK(scene.logs[4].find("primary multiple") != std::string::npos && scene.rgb_reads == 2);
    scene.allow_parts = false;
    scene.washed = false;
    CHECK(c.restore(joe, coupe, 1, 43, elegy) == Fit::Partial && !scene.washed);
    c.tick(joe);
    CHECK(scene.logs[6].find("fit partial / wash skipped") != std::string::npos);

    // Missing SDK capabilities, a changed player, or a recycled entity
    // cannot redirect a lookup to a different car or trigger another write.
    for (int i = 0; i < 5; ++i) {
        scene = {};
        scene.ride = coupe;
        scene.model = elegy;
        scene.can_read_model = i != 0;
        scene.can_read_slots = i != 1;
        CHECK(c.restore(joe, coupe, 1, 44, elegy) == Fit::Accepted);
        CHECK(scene.washed == (i != 0));
        if (i == 2) scene.model ^= (1ull << 32);
        if (i == 3) { scene.deleted = coupe; scene.ride = van; }
        if (i == 4) scene.player = other;
        c.tick(scene.player);
        CHECK(scene.part_reads == 0 && scene.parts.size() == 1 && scene.logs.size() == 1);
        CHECK(scene.logs[0].find("inspection unavailable") != std::string::npos);
    }
}

void factory_wheel_positions() {
    scene = {};
    scene.ride = coupe;
    Controls c;
    constexpr uint32_t positions[] = {
        0x1A4F9A66, 0x342B04DA, 0x82B967D4, 0x628D0D5F, 0x1B76F49F,
        0x160C18A8, 0xCF70D000, 0xAF30ACC9, 0xF01C02BB, 0x1CE9C9CA,
        0x3B2EEA52, 0xAC091E72, 0xF10AF009, 0x6AC1534C
    };
    for (unsigned i = 0; i < 14; ++i) {
        CHECK(c.apply(18, i, joe) == 5);
        const uint32_t legacy = (i + 1) << 16;
        CHECK(Controls::valid_style(legacy) && c.restore(joe, coupe, legacy) == Fit::Accepted);
        CHECK(scene.parts.empty());
        scene.part = positions[i];
        scene.count = 1;
        Vehicle car{};
        uint32_t style = 0;
        CHECK(c.capture(joe, car, style) == 1 && style == 0);
    }
    CHECK(c.restore(joe, coupe, 15u << 16) == Fit::Partial);
    // A saved position plus a rim and paint still applies both safe parts.
    CHECK(c.restore(joe, coupe, 0x000E7001u) == Fit::Accepted);
    CHECK(scene.parts.size() == 2 && scene.parts[0] == 0x568675D0u && scene.parts[1] == 0x1E999670u);
    CHECK(c.apply(17, 7, joe) == 1 && scene.parts.back() == 0x7A98FF1Au);
}

void nitrous() {
    using Gas = visor::Nitrous;
    constexpr uint64_t elegy = 0xD3A19CECE719C563ull;
    constexpr uint32_t part = 0x587B20F4, bit = 1u << 23;
    static_assert(Gas::flag == bit && Gas::part == part);
    CHECK(Controls::valid_style(bit | 0x00500000u, elegy));
    CHECK(!Controls::valid_style(bit) && !Controls::valid_style(bit, static_cast<uint32_t>(elegy)));
    CHECK(!Controls::valid_style(bit, visor::StreetTires::manchez));
    CHECK(!Gas::installed(elegy, nullptr, 1) && !Gas::installed(elegy, &part, 513));

    Controls c;
    scene = {};
    CHECK(c.apply(22, 0, joe) == 3);
    scene.ride = coupe;
    scene.driver = other;
    CHECK(c.apply(22, 0, joe) == 6);
    scene.driver = joe;
    scene.model = static_cast<uint32_t>(elegy);
    CHECK(c.apply(22, 0, joe) == 33 && !scene.part_reads);
    scene.model = elegy;
    for (int bad : {-1, 0, 513}) {
        scene.count = bad;
        CHECK(c.apply(22, 0, joe) == 10);
    }
    scene.installed = {10};
    scene.can_read_slots = false;
    CHECK(c.apply(22, 0, joe) == 10);
    scene.can_read_slots = true;
    scene.boost_slot = 0x892F1B11; // A different slot is never interchangeable.
    CHECK(c.apply(22, 0, joe) == 10);
    scene.boost_slot = 0xCF237743;
    scene.installed = {10, 102};
    CHECK(c.apply(22, 0, joe) == 34);
    scene.installed.push_back(part);
    CHECK(c.apply(22, 2, joe) == 34);
    Vehicle v{};
    uint32_t saved = 0;
    CHECK(c.capture(joe, v, saved) == 1 && !(saved & bit));
    scene.installed = {10};
    CHECK(c.apply(22, 1, joe) == 36 && c.apply(22, 2, joe) == 36);
    CHECK(scene.parts.empty() && scene.removed.empty() && !scene.waits);
    scene.on_wait = [](unsigned n) { if (n == 2) scene.installed.push_back(0x587B20F4); };
    CHECK(c.apply(22, 0, joe) == 1 && scene.waits == 2);
    CHECK(c.apply(22, 1, joe) == 1 && c.apply(22, 0, joe) == 1);
    CHECK(scene.parts.size() == 1 && scene.parts[0] == part && scene.waits == 2);
    CHECK(c.apply(13, 2, joe) == 1);
    CHECK(c.capture(joe, v, saved) == 1 && v == coupe && saved == (bit | 0x00300000u));
    scene.on_wait = [](unsigned) { scene.installed = {10}; };
    CHECK(c.apply(22, 2, joe) == 37 && scene.waits == 3);
    CHECK(scene.removed.size() == 1 && scene.removed[0] == part);
    CHECK(c.capture(joe, v, saved) == 1 && saved == 0x00300000u);

    // Never repeat the write or follow the player into a different car.
    for (int event = 0; event < 8; ++event) {
        scene = {};
        scene.ride = coupe;
        scene.model = elegy;
        scene.installed = {10};
        if (event == 0) scene.on_wait = [](unsigned) { scene.player = other; };
        if (event == 1) scene.on_wait = [](unsigned) { scene.driver = other; };
        if (event == 2) scene.on_wait = [](unsigned) { scene.ride = van; };
        if (event == 3) scene.on_wait = [](unsigned) { scene.deleted = coupe; };
        if (event == 4) scene.on_wait = [](unsigned) { scene.model ^= 1ull << 32; };
        if (event == 5) scene.on_wait = [](unsigned) { scene.installed = {10, 102}; };
        if (event == 6) scene.on_wait = [](unsigned) { scene.can_read_slots = false; };
        const int expected = event < 5 ? 7 : event == 5 ? 34 : event == 6 ? 10 : 35;
        CHECK(c.apply(22, 0, joe) == expected);
        CHECK(scene.parts.size() == 1 && scene.removed.empty());
        CHECK(scene.waits >= 1 && scene.waits <= 4 && scene.now <= 400);
        if (event < 5) CHECK(scene.part_reads == 1);
    }
    scene = {};
    scene.parked = van;
    scene.model = elegy;
    scene.installed = {10};
    CHECK(!Gas::fit(van, 0x4892BE1F9E76DE37ull)); // Same eligibility, different model.
    scene.installed.push_back(102);
    CHECK(!Gas::fit(van, elegy) && scene.parts.empty());
    scene.installed = {10};
    CHECK(c.restore(joe, van, bit, 0, elegy) == Fit::Accepted);
    CHECK(scene.parts.size() == 1 && scene.parts[0] == part && !scene.waits);
    scene.installed.push_back(part);
    CHECK(Gas::fit(van, elegy) && scene.parts.size() == 1);
    scene.installed = {10};
    scene.reject = part;
    CHECK(!Gas::fit(van, elegy) && !scene.waits);
}

void boomazoom() {
    // Same packed style as Midnight Customs / Aisle 5. The scooter's
    // catalog has no 0x587B20F4 part. Slot 5 alone selects throttle burst.
    constexpr uint64_t model = 0x3CBD42C50F146E14ull;
    static_assert(Controls::mobility_scooter == model);
    constexpr uint32_t preset = 0x32500007u;
    constexpr Vehicle scooter{5, 31}, replacement{5, 32};
    Controls c;
    scene = {};
    scene.model = model;
    scene.parked = scooter;
    CHECK(Controls::valid_style(preset, model) && !visor::Nitrous::supports(model));
    for (auto flag : {visor::Nitrous::flag, visor::StreetTires::flag, Controls::body_kit}) {
        CHECK(!Controls::valid_style(preset | flag, model));
        CHECK(c.restore(joe, scooter, preset | flag, 1, model) == Fit::Partial);
    }
    scene.model ^= 1ull << 32;
    CHECK(c.restore(joe, scooter, 5u << 20, 1, model) == Fit::Partial);
    scene.model = model;
    scene.can_read_model = false;
    CHECK(c.restore(joe, scooter, preset, 1, model) == Fit::Partial);
    CHECK(!c.armed_count() && scene.rates.empty() && scene.parts.empty());
    scene.can_read_model = true;
    CHECK(c.restore(joe, scooter, preset, 1, model) == Fit::Accepted);
    CHECK(scene.lights == 3 && scene.parts.size() == 2);
    CHECK(scene.parts[0] == 0x157F8FF3 && scene.parts[1] == 0xA999392E);
    c.tick(joe);
    CHECK(c.armed_count() == 1 && !c.active() && scene.rates.empty());
    scene.parked = {};
    scene.ride = scooter;
    scene.driver = other;
    c.tick(joe);
    CHECK(c.apply(13, 6, joe) == 6 && scene.rates.empty());
    scene.driver = joe;
    c.tick(joe);
    CHECK(c.power_sample() == 201 && c.selected_tune(joe, scooter) == 5);
    CHECK(c.apply(22, 0, joe) == 33 && c.apply(22, 2, joe) == 33);
    for (float throttle : {1.f, 0.f, 1.f}) {
        scene.now += 100;
        scene.throttle = throttle;
        c.tick(joe);
    }
    CHECK(c.power_sample() == 204);
    scene.last_rate(scooter, 5.f);
    Vehicle car{};
    uint32_t saved = 0;
    CHECK(c.capture(joe, car, saved) == 1 && car == scooter && saved == preset);
    scene.brake = 1.f;
    scene.now += 100;
    c.tick(joe);
    CHECK(c.power_sample() == 210);
    scene.last_rate(scooter, 1.f);
    scene.brake = 0.f;
    CHECK(c.apply(13, 6, joe) == 1 && c.power_sample() == 10);
    scene.last_rate(scooter, 10.f);
    CHECK(c.capture(joe, car, saved) == 1 && saved == 0x32700007u);
    scene.ride = {};
    c.tick(joe);
    scene.last_rate(scooter, 1.f);
    scene.ride = replacement;
    c.tick(joe);
    CHECK(!c.active() && c.selected_tune(joe, replacement) == 1);
    scene.ride = scooter;
    c.tick(joe);
    scene.last_rate(scooter, 10.f);
    CHECK(c.apply(13, 0, joe) == 1 && !c.armed_count() && !c.active());
    CHECK(scene.parts.size() == 2 && scene.removed.empty() && !scene.waits);
}

void scooter_frame(Controls& c, float gas, float move = .2f, unsigned ms = 50) {
    scene.now += ms;
    scene.game_ms += ms;
    scene.throttle = gas;
    scene.position.y += move;
    c.tick(joe);
}

void scooter_setup(Controls& c, uint64_t model = Controls::mobility_scooter, float gas = 0.f) {
    scene = {};
    scene.ride = coupe;
    scene.model = model;
    scene.speed = 4.f;
    scene.throttle = gas;
    CHECK(c.apply(13, 4, joe) == 1 && c.power_sample() == 201);
}

void scooter_flight() {
    constexpr auto on = Controls::rocket_on, off = Controls::rocket_off;
    static_assert(on == 0x105 && off == 0x106);
    Controls c;
    scene = {};
    CHECK(c.apply(13, on, joe) == 3);
    scene.ride = coupe;
    scene.model = visor::FanEDrive::model;
    CHECK(c.apply(13, on, joe) == 41);
    scene.model = Controls::mobility_scooter ^ (1ull << 40);
    CHECK(c.apply(13, on, joe) == 41);
    scene.model = Controls::mobility_scooter;
    scene.driver = other;
    CHECK(c.apply(13, on, joe) == 6);
    scene.driver = joe;
    for (auto key : {0x91692E90E3664484ull, 0x0121BBE16337CEB2ull, 0x95BE623A0D24F67Eull}) {
        scene.missing_native = key;
        CHECK(c.apply(13, on, joe) == 42 && !c.active());
    }
    scene.missing_native = 0;
    scene.air = true;
    CHECK(c.apply(13, on, joe) == 44);
    scene.air = false;
    CHECK(c.apply(13, off, joe) == 43);
    CHECK(c.apply(13, 4, joe) == 1);
    scene.throttle = 1.f;
    CHECK(c.apply(13, on, joe) == 1 && c.power_sample() == 216);
    CHECK(c.rocket_ride() == coupe && c.selected_tune(joe, coupe) == 5);
    for (int i = 0; i < 3; ++i) scooter_frame(c, 1.f);
    CHECK(!scene.velocity_calls && !scene.attitude_calls && !c.rocket_thrust());
    scooter_frame(c, 0.f);
    scooter_frame(c, 1.f);
    CHECK(scene.velocity_calls == 1 && !scene.attitude_calls && scene.velocity.z > 0);
    CHECK(c.power_sample() == 217 && c.rocket_thrust() > .9f);
    scene.air = true;
    scene.wheels = false;
    scene.clearance = 6.f;
    scene.steer = 1.f;
    c.tick(joe); // a paused simulation never writes a second velocity
    CHECK(scene.velocity_calls == 1);
    scooter_frame(c, 1.f);
    CHECK(scene.velocity_calls == 2 && scene.attitude_calls == 1);
    CHECK(scene.velocity.x > 0.f && scene.attitude.z < 0.f && scene.attitude.z > -.1f);
    CHECK(scene.attitude.y > 0.f && scene.attitude.y < .5f);
    CHECK(c.rocket_wings() > 0.f);
    scooter_frame(c, 0.f);
    CHECK(c.power_sample() == 218 && scene.nudges.empty());
    scene.air = false;
    scene.wheels = true;
    scooter_frame(c, 0.f);
    CHECK(c.power_sample() == 216 && c.rocket_thrust() == 0.f);
    CHECK(!c.rocket_wings());
    CHECK(c.apply(13, off, joe) == 1 && c.power_sample() == 201);
    CHECK(!c.rocket_ride().valid() && !c.rocket_thrust());
    CHECK(c.apply(13, on, joe) == 1);
    CHECK(c.apply(13, Controls::reset_all_power, joe) == 1 && !c.active());
}

void scooter_wings() {
    for (const unsigned ms : {10u, 20u, 50u}) {
        Controls c;
        scene = {};
        scene.ride = coupe;
        scene.model = Controls::mobility_scooter;
        CHECK(c.apply(13, Controls::rocket_on, joe) == 1);
        const auto frame = [&](float gas) { scooter_frame(c, gas, 0.f, ms); };
        frame(0.f);
        frame(1.f);
        CHECK(!c.rocket_wings() && scene.velocity_calls == 1);
        scene.air = true;
        scene.wheels = false;
        scene.clearance = .65f;
        frame(1.f);
        CHECK(!c.rocket_wings());
        scene.clearance = 10.f;
        for (unsigned t = 0; t < 600; t += ms) {
            const float before = c.rocket_wings();
            frame(1.f);
            CHECK(c.rocket_wings() > before && c.rocket_wings() <= 1.f);
            if (t + ms == 300) CHECK(c.rocket_wings() == .5f);
            const float after = c.rocket_wings();
            c.tick(joe); // identical game time, no further movement
            CHECK(c.rocket_wings() == after);
        }
        frame(0.f);
        CHECK(c.rocket_wings() == 1.f && c.power_sample() == 218);
        // Keep a fully extended wing in place across a missing clearance
        // update. A new valid reading must not restart its deployment.
        scene.clearance = 0.f;
        frame(1.f);
        CHECK(c.rocket_wings() == 1.f);
        scene.clearance = 10.f;
        frame(1.f);
        CHECK(c.rocket_wings() == 1.f);
        // Descending under braking starts retraction with the tyres
        // still airborne. The skids reach full extension before contact.
        scene.brake = 1.f;
        for (unsigned t = 0; t < 400; t += ms) {
            const float before = c.rocket_wings();
            scene.clearance = 2.4f - .004f * t;
            scene.velocity.z = -4.f;
            frame(0.f);
            CHECK(c.rocket_wings() < before && c.rocket_wings() >= 0.f);
            if (t + ms == 200) CHECK(c.rocket_wings() == .5f);
        }
        CHECK(!c.rocket_wings() && scene.air && !scene.wheels);
        scene.brake = 0.f;
        scene.velocity.z = 0.f;
        scene.clearance = 3.f;
        frame(1.f);
        CHECK(c.rocket_wings() > 0.f);
        // Height fallback protects flight physics, not wing clearance.
        scene.position.z = 10.f;
        scene.clearance = std::numeric_limits<float>::quiet_NaN();
        frame(1.f);
        CHECK(!c.rocket_wings() && c.rocket_thrust() > 0.f);
        scene.clearance = 3.f;
        frame(1.f);
        CHECK(c.rocket_wings() > 0.f);
        scene.collision = true;
        frame(1.f);
        CHECK(!c.rocket_wings() && !c.rocket_thrust());
    }
}

void scooter_focus() {
    for (auto mode : {Controls::rocket_on, Controls::rocket_street, Controls::rocket_grip}) {
        Controls c;
        scene = {};
        scene.ride = coupe;
        scene.model = Controls::mobility_scooter;
        scene.focused = false;
        CHECK(c.apply(13, mode, joe) == 44 && !c.rocket_mount().valid());
        scene.focused = true;
        CHECK(c.apply(13, mode, joe) == 1);
        scooter_frame(c, 0.f);
        scooter_frame(c, 1.f);
        const bool flight = mode == Controls::rocket_on;
        if (flight) {
            scene.air = true;
            scene.wheels = false;
            scene.clearance = 10.f;
            scene.handbrake = 1.f;
            for (int n = 0; n < 12; ++n) scooter_frame(c, 1.f);
            CHECK(c.rocket_burner() == 1.f && c.rocket_wings() == 1.f);
        }
        const auto velocity = scene.velocity_calls;
        const auto attitude = scene.attitude_calls;
        CHECK(velocity && c.rocket_thrust() > 0.f);
        scene.focused = false;
        scene.steer = scene.lean = scene.exit_control = 1.f;
        for (int n = 0; n < 12; ++n) {
            scooter_frame(c, 1.f);
            CHECK(c.rocket_mount() == coupe && c.rocket_ride() == coupe);
            CHECK(c.rocket_wings() == (flight ? 1.f : 0.f));
            CHECK(!c.rocket_burner() && !c.rocket_thrust());
            CHECK(scene.velocity_calls == velocity && scene.attitude_calls == attitude);
        }
        scene.steer = scene.lean = scene.exit_control = scene.handbrake = 0.f;
        scene.focused = true;
        scooter_frame(c, 1.f);
        CHECK(scene.velocity_calls == velocity && scene.attitude_calls == attitude);
        CHECK(c.rocket_wings() == (flight ? 1.f : 0.f));
        scooter_frame(c, 1.f);
        CHECK(scene.velocity_calls == velocity + 1 && c.rocket_thrust() > 0.f);
        CHECK(!c.rocket_burner());

        scene.focused = false;
        scene.air = false;
        scene.wheels = true;
        scooter_frame(c, 1.f);
        CHECK(!c.rocket_wings() && !c.rocket_thrust());
        scene.dismount = true;
        scooter_frame(c, 1.f);
        CHECK(!c.rocket_ride().valid() && c.rocket_mount() == coupe);
        scene.dismount = false;
        scooter_frame(c, 1.f);
        CHECK(!c.rocket_ride().valid() && scene.velocity_calls == velocity + 1);
        scene.dead = true;
        scooter_frame(c, 1.f);
        CHECK(!c.rocket_mount().valid());
    }
}

void scooter_pilot() {
    // Partial axis for a controller, full deflection for the driving
    // keyboard layer. The scooter stays a land vehicle in both cases.
    for (float axis : {.55f, 1.f}) {
        Controls c;
        scene = {};
        scene.ride = coupe;
        scene.model = Controls::mobility_scooter;
        CHECK(c.apply(13, Controls::rocket_on, joe) == 1);
        scene.handbrake = 1.f;
        scooter_frame(c, 0.f);
        scooter_frame(c, 1.f);
        CHECK(c.power_sample() == 217 && !c.rocket_burner());
        scene.air = true;
        scene.wheels = false;
        scene.clearance = .5f;
        scooter_frame(c, 1.f);
        CHECK(!c.rocket_burner());
        scene.handbrake = 0.f;
        scene.clearance = 9.f;
        scene.lean = axis; // pull back / Ctrl
        for (int i = 0; i < 15; ++i) scooter_frame(c, 1.f);
        CHECK(scene.velocity.z >= 4.95f && scene.attitude.x > .10f);
        scene.lean = 0.f;
        for (int i = 0; i < 16; ++i) scooter_frame(c, 1.f);
        CHECK(std::abs(scene.velocity.z) < .01f && std::abs(scene.attitude.x) < .01f);
        scene.handbrake = 1.f; // A / Cross / Space
        for (int i = 0; i < 5; ++i) scooter_frame(c, 1.f);
        CHECK(c.power_sample() == 224 && c.rocket_burner() == 1.f);
        const float speed = scene.velocity.y;
        scooter_frame(c, 1.f);
        CHECK(std::abs(scene.velocity.y - speed - 3.6f) < .001f);
        scene.brake = 1.f;
        scooter_frame(c, 1.f);
        CHECK(c.power_sample() == 218 && !c.rocket_burner());
        scene.brake = scene.handbrake = 0.f;
        scene.lean = -axis; // push forward / Shift
        scene.steer = axis;
        for (int i = 0; i < 15; ++i) scooter_frame(c, 1.f);
        CHECK(scene.velocity.z < -3.4f && scene.attitude.x < -.08f);
        CHECK(scene.attitude.y > 0.f && scene.velocity.x > 0.f);
        scene.handbrake = 1.f;
        scooter_frame(c, 1.f);
        CHECK(c.rocket_burner() > 0.f);
        scene.ragdoll = true;
        scooter_frame(c, 1.f);
        CHECK(!c.rocket_wings() && !c.rocket_burner() && !c.rocket_thrust());
        CHECK(c.power_sample() == 216 && scene.parts.empty() && scene.removed.empty());
    }
}

void scooter_vertical() {
    // Feed the commanded attitude back as measured orientation at each tick.
    // The strongest possible *opposite* native input exercises the runner
    // bridge rather than accidentally testing the legacy lean fallback.
    Controls c;
    scene = {};
    scene.ride = coupe;
    scene.model = Controls::mobility_scooter;
    CHECK(c.apply(13, Controls::rocket_on, joe) == 1);
    scooter_frame(c, 0.f);
    scooter_frame(c, 1.f);
    scene.air = true;
    scene.wheels = false;
    scene.clearance = scene.position.z = 12.f;
    scene.velocity = {0.f, 30.f, 0.f};
    scene.lean = -1.f;
    visor::ScooterRocket::pilot_pitch = [] { return 1.f; };
    auto advance = [&] {
        const float nose = scene.attitude.x;
        scene.forward = {0.f, std::cos(nose), std::sin(nose)};
        scene.upright = std::cos(nose);
        scene.position.z += scene.velocity.z * .02f;
        scene.clearance = scene.position.z;
        const auto before = scene.velocity_calls;
        scooter_frame(c, 1.f, 0.f, 20);
        CHECK(scene.velocity_calls == before + 1);
        CHECK(std::isfinite(scene.velocity.z) && std::isfinite(scene.attitude.z));
    };
    for (int i = 0; i < 100; ++i) advance();
    CHECK(scene.forward.z > .66f && scene.forward.z < .67f && scene.velocity.z > 40.f);
    CHECK(scene.upright > .74f);
    CHECK(std::abs(scene.velocity.y) < 2.f && c.rocket_wings() == 1.f);
    // Loss of one render/physics tick cannot tear down a deployed wing.
    scooter_frame(c, 1.f, 0.f, 180);
    CHECK(c.rocket_wings() == 1.f);
    advance();
    CHECK(scene.velocity.z > 40.f && std::hypot(scene.velocity.x, scene.velocity.y) < 2.f);
    visor::ScooterRocket::pilot_pitch = [] { return 0.f; };
    for (int i = 0; i < 100; ++i) advance();
    CHECK(scene.upright > .99f && scene.velocity.y > 40.f && std::abs(scene.velocity.z) < 1.f);
    visor::ScooterRocket::pilot_pitch = [] { return 2.f; };
    for (int i = 0; i < 12; ++i) advance();
    CHECK(std::abs(scene.velocity.z) < 1.f); // paused or stale pad does not steer
    visor::ScooterRocket::pilot_pitch = nullptr;
    for (int i = 0; i < 12; ++i) advance();
    CHECK(scene.velocity.z < -1.f); // older runner falls back to native lean
    // A real rollover is still rejected, even after a successful pull-up.
    scene.upright = .05f;
    const auto before = scene.velocity_calls;
    scooter_frame(c, 1.f);
    CHECK(scene.velocity_calls == before && !c.rocket_thrust());
}

void scooter_road() {
    constexpr auto street = Controls::rocket_street, grip = Controls::rocket_grip;
    static_assert(street == 0x107 && grip == 0x108);
    Controls c;
    scooter_setup(c, Controls::mobility_scooter, 1.f);
    scene.velocity = {0.f, 1.f, -.25f};
    scene.missing_native = 0x03F9F3B7C0AFD657ull;
    CHECK(c.apply(13, street, joe) == 42 && c.power_sample() == 201);
    scene.missing_native = 0;
    scene.wheels = false;
    CHECK(c.apply(13, grip, joe) == 44 && c.power_sample() == 201);
    scene.wheels = true;
    CHECK(c.apply(13, street, joe) == 1 && c.power_sample() == 219);
    CHECK(c.rocket_ride() == coupe && c.selected_tune(joe, coupe) == 5);
    CHECK(c.apply(13, Controls::rocket_on, joe) == 46);
    for (int i = 0; i < 3; ++i) scooter_frame(c, 1.f);
    CHECK(c.power_sample() == 219 && !scene.velocity_calls && !c.rocket_thrust());
    scooter_frame(c, 0.f);
    scene.brake = 1.f;
    scooter_frame(c, 1.f);
    CHECK(c.power_sample() == 220 && c.rocket_thrust() > 0.f && !scene.velocity_calls);
    scene.burnout = true;
    scooter_frame(c, 1.f);
    CHECK(c.power_sample() == 221 && !scene.velocity_calls);
    scene.brake = 0.f;
    scene.burnout = false;
    scooter_frame(c, 1.f);
    CHECK(c.power_sample() == 220 && scene.velocity_calls == 1 && scene.velocity.y > 1.f);
    CHECK(scene.velocity.z == -.25f && !scene.attitude_calls && scene.nudges.empty());
    c.tick(joe); // repeated game time cannot double the push
    CHECK(scene.velocity_calls == 1);
    CHECK(c.apply(13, street, joe) == 1 && c.power_sample() == 220);
    CHECK(c.apply(13, grip, joe) == 1 && c.power_sample() == 222);
    scooter_frame(c, 1.f); // changing grip requires a fresh pull
    CHECK(scene.velocity_calls == 1 && !c.rocket_thrust());
    scooter_frame(c, 0.f);
    scene.burnout = true;
    scooter_frame(c, 1.f);
    CHECK(c.power_sample() == 222 && scene.velocity_calls == 1);
    scene.burnout = false;
    scene.velocity = {.4f, 12.f, .5f};
    scooter_frame(c, 1.f);
    CHECK(c.power_sample() == 223 && scene.velocity_calls == 2 && scene.velocity.y > 12.f);
    CHECK(scene.velocity.x >= 0.f && scene.velocity.x < .4f && scene.velocity.z == .5f);
    scene.air = true;
    scooter_frame(c, 1.f);
    CHECK(c.power_sample() == 222 && scene.velocity_calls == 2 && !scene.attitude_calls);
    scene.air = false;
    CHECK(c.apply(13, Controls::rocket_off, joe) == 1 && c.power_sample() == 201);
    CHECK(!c.rocket_ride().valid() && !c.rocket_thrust() && scene.nudges.empty());
    CHECK(c.apply(13, Controls::rocket_on, joe) == 1 && c.power_sample() == 216);
    for (auto mode : {street, grip}) CHECK(c.apply(13, mode, joe) == 46);
    CHECK(c.power_sample() == 216 && c.apply(13, Controls::rocket_off, joe) == 1);
    CHECK(c.power_sample() == 201);
}

void scooter_rough_road() {
    for (const auto mode : {Controls::rocket_street, Controls::rocket_grip}) {
        Controls c;
        scooter_setup(c);
        CHECK(c.apply(13, mode, joe) == 1);
        scene.velocity = {0.f, 125.f * .44704f, .25f};
        for (int i = 0; i < 25; ++i) scooter_frame(c, 1.f, 0.f, 20);
        CHECK(scene.velocity_calls == 25 && c.rocket_thrust() > .99f);
        CHECK(scene.velocity.y > 125.f * .44704f && scene.velocity.z == .25f);
        // Intermittent contact and genuine airtime never receive velocity
        // writes. With the same rider and pedal, full spool survives chatter.
        for (int i = 0; i < 6; ++i) {
            const auto before = scene.velocity_calls;
            scene.wheels = false;
            scene.air = i % 2 != 0;
            scooter_frame(c, 1.f, 0.f, 20);
            CHECK(scene.velocity_calls == before && c.rocket_ride() == coupe);
            CHECK(!c.rocket_wings() && !c.rocket_burner()); // road modes stay folded
            if (scene.air) CHECK(!c.rocket_thrust());
            else {
                CHECK(c.rocket_thrust() > 0.f && c.rocket_thrust() < 1.f);
                CHECK(c.power_sample() == (mode == Controls::rocket_grip ? 223u : 220u));
            }
            scene.air = false;
            scene.wheels = true;
            scene.velocity.y -= .2f;
            const float measured = scene.velocity.y;
            scooter_frame(c, 1.f, 0.f, 20);
            CHECK(scene.velocity_calls == before + 1);
            CHECK(std::abs(scene.velocity.y - measured - .36f) < .0001f);
        }
        // A single contact pulse at speed should not latch the gas off or
        // reset spool. Neither the hit nor the debounce interval adds speed.
        const auto pre_hit = scene.velocity_calls;
        const float approach = scene.velocity.y;
        scene.collision = true;
        scooter_frame(c, 1.f, 0.f, 20);
        scene.collision = false;
        for (int i = 0; i < 2; ++i) scooter_frame(c, 1.f, 0.f, 20);
        CHECK(scene.velocity_calls == pre_hit && !c.rocket_thrust());
        scooter_frame(c, 1.f, 0.f, 20);
        CHECK(scene.velocity_calls == pre_hit + 1 && std::abs(scene.velocity.y - approach - .36f) < .0001f);
        for (int event = 0; event < 3; ++event) {
            const auto before = scene.velocity_calls;
            scene.collision = event == 0;
            scene.ragdoll = event == 1;
            scene.upright = event == 2 ? -.8f : 1.f;
            for (int i = 0; i < 12; ++i) scooter_frame(c, 1.f, 0.f, 20);
            CHECK(c.rocket_ride() == coupe && !c.rocket_thrust() && scene.velocity_calls == before);
            scene.collision = scene.ragdoll = false;
            scene.upright = 1.f;
            scene.velocity.y = 5.f; // an impact cannot restore pre-crash momentum
            for (int i = 0; i < 2; ++i) scooter_frame(c, 1.f, 0.f, 20);
            CHECK(scene.velocity_calls == before);
            scooter_frame(c, 1.f, 0.f, 20);
            CHECK(scene.velocity_calls == before + 1 && scene.velocity.y > 5.f && scene.velocity.y < 5.2f);
        }
        const auto before = scene.velocity_calls;
        scooter_frame(c, 1.f, 0.f, 180); // same driver, one slow script tick
        CHECK(c.rocket_ride() == coupe && scene.velocity_calls == before);
        const float speed = scene.velocity.y;
        scooter_frame(c, 1.f, 0.f, 20);
        CHECK(scene.velocity_calls == before + 1 && scene.velocity.y < speed + .2f);
        scene.brake = 1.f;
        scooter_frame(c, 1.f);
        CHECK(scene.velocity_calls == before + 1);
        CHECK(c.apply(13, Controls::rocket_off, joe) == 1 && !c.rocket_ride().valid());
    }
}

void scooter_flight_tune_guard() {
    Controls c;
    scooter_setup(c);
    CHECK(c.apply(13, Controls::rocket_on, joe) == 1);
    // The HUD has not updated yet. Reject inconsistent contact reports
    // even with the idle 216 sample and a high byte set on native BOOLs.
    scene.air = true;
    CHECK(c.apply(13, 4, joe) == 45 && c.power_sample() == 216);
    scene.air = false;
    scene.wheels = false;
    CHECK(c.apply(13, Controls::reset_all_power, joe) == 45);
    scene.wheels = true;
    for (auto key : {0xB68DFF497791C813ull, 0xD69AB11FF2A2EE6Aull}) {
        scene.missing_native = key;
        CHECK(c.apply(13, 1, joe) == 45);
    }
    scene.missing_native = 0;
    scooter_frame(c, 0.f); // prime the flight clock
    scooter_frame(c, 1.f);
    CHECK(c.power_sample() == 217 && c.rocket_thrust() > .9f);
    scene.air = true;
    scene.wheels = false;
    scene.clearance = 6.f;
    const auto rates = scene.rates.size();
    const auto thrust = c.rocket_thrust();
    constexpr uint32_t commands[] = {
        0, 1, 2, 3, 4, 5, 6, Controls::live_cvt, Controls::extended_cvt,
        Controls::restore_cvt_tune, Controls::reset_all_power, Controls::fan_on, Controls::fan_off,
        Controls::rocket_street, Controls::rocket_grip
    };
    for (auto command : commands) CHECK(c.apply(13, command, joe) == 45);
    CHECK(c.apply(13, 8, joe) == 5);
    scene.padded_foot_flag = true;
    CHECK(c.apply(30, 1, joe) == 4);
    scene.padded_foot_flag = false;
    CHECK(c.apply(22, 0, joe) == 33); // Shop bottle cannot replace the throttle tune.
    CHECK(c.restore(joe, coupe, 7u << 20, 1, Controls::mobility_scooter) == Fit::Partial);
    CHECK(c.apply(13, Controls::rocket_on, joe) == 1);
    CHECK(c.rocket_ride() == coupe && c.rocket_thrust() == thrust && c.power_sample() == 217);
    CHECK(scene.rates.size() == rates && c.selected_tune(joe, coupe) == 5);
    scooter_frame(c, 0.f);
    CHECK(c.power_sample() == 218);
    CHECK(c.apply(13, 0, joe) == 45 && c.rocket_ride() == coupe);
    CHECK(c.apply(13, Controls::rocket_off, joe) == 1);
    CHECK(!c.rocket_ride().valid() && c.selected_tune(joe, coupe) == 5);

    // The driver can choose any road tune immediately upon wheel contact.
    scene.air = false;
    scene.wheels = true;
    CHECK(c.apply(13, Controls::rocket_on, joe) == 1);
    CHECK(c.apply(13, 6, joe) == 1 && !c.rocket_ride().valid());
    scene.last_rate(coupe, 10.f);
    CHECK(c.apply(13, Controls::rocket_on, joe) == 1);
    CHECK(c.apply(13, Controls::reset_all_power, joe) == 1 && !c.active());
    CHECK(c.selected_tune(joe, coupe) == 1);
}

void scooter_flight_interruption() {
    for (unsigned i = 0; i < 12; ++i) {
        Controls c;
        scene = {};
        scene.ride = coupe;
        scene.model = Controls::mobility_scooter;
        CHECK(c.apply(13, Controls::rocket_on, joe) == 1);
        scooter_frame(c, 0.f);
        scooter_frame(c, 1.f);
        CHECK(scene.velocity_calls == 1);
        scene.air = true;
        scene.wheels = false;
        switch (i) {
        case 0: scene.ride = van; break;
        case 1: scene.driver = other; break;
        case 2: scene.model ^= 1ull << 32; break;
        case 3: scene.deleted = coupe; break;
        case 4: scene.water = true; break;
        case 5: scene.collision = true; break;
        case 6: scene.dying = true; break;
        case 7: scene.dead = true; break;
        case 8: scene.ragdoll = true; break;
        case 9: scene.exit_control = 1.f; break;
        case 10: scene.upright = -.8f; break;
        case 11: scene.dismount = true; break;
        }
        scooter_frame(c, 1.f);
        if (i == 5 || i == 8 || i == 10) {
            CHECK(c.active() && c.rocket_ride() == coupe && !c.rocket_thrust());
            CHECK(c.power_sample() == 216 && scene.velocity_calls == 1 && !scene.attitude_calls);
            scene.collision = scene.ragdoll = false;
            scene.upright = 1.f;
            for (int n = 0; n < 5; ++n) scooter_frame(c, 1.f);
            CHECK(scene.velocity_calls == 1 && !scene.attitude_calls); // no airborne relaunch
            scene.air = false;
            scene.wheels = true;
            scene.velocity = {0.f, 2.f, 0.f};
            for (int n = 0; n < 3; ++n) scooter_frame(c, 1.f);
            CHECK(scene.velocity_calls == 2 && scene.velocity.y > 2.f && scene.velocity.z > 0.f);
            CHECK(c.power_sample() == 217 && c.rocket_ride() == coupe);
            continue;
        }
        CHECK(!c.active() && !c.rocket_ride().valid() && !c.rocket_thrust());
        CHECK(scene.velocity_calls == 1 && !scene.attitude_calls);
    }
}

void fan_e_activation() {
    static_assert(Controls::fan_on == 0x103 && Controls::fan_off == 0x104);
    static_assert(visor::FanEDrive::model == 0x8EA8FC103C513F9Aull);
    static_assert(Controls::fan_spawn == 32);
    {
        constexpr auto model = visor::FanEDrive::model;
        CHECK(Controls::valid_fan_spawn(model, 32, 0)); // Park, no arming
        CHECK(Controls::valid_fan_spawn(model, 48 | 4 | 2, 0));
        CHECK(!Controls::valid_fan_spawn(Controls::mobility_scooter, 48, 0));
        CHECK(!Controls::valid_fan_spawn(model, 48, 7u << 20));
        for (const auto flags : {0u, 16u, 51u, 60u, 112u})
            CHECK(!Controls::valid_fan_spawn(model, flags, 0));
        Controls quick;
        scene = {};
        scene.ride = coupe;
        scene.model = model;
        CHECK(quick.arm_spawned_fan(joe, {}) == 8);
        CHECK(quick.arm_spawned_fan(joe, van) == 8); // same ID, different generation
        scene.driver = other;
        CHECK(quick.arm_spawned_fan(joe, coupe) == 8);
        scene.driver = joe;
        scene.dismount = true;
        CHECK(quick.arm_spawned_fan(joe, coupe) == 8);
        scene.dismount = false;
        scene.model = Controls::mobility_scooter;
        CHECK(quick.arm_spawned_fan(joe, coupe) == 41);
        scene.model = model;
        scene.missing_native = 0x5ACC207E04945AEFull;
        CHECK(quick.arm_spawned_fan(joe, coupe) == 42);
        scene.missing_native = 0;
        for (float v : {-1.f, 1.01f, 22.f, std::numeric_limits<float>::quiet_NaN()}) {
            scene.speed = v;
            CHECK(quick.arm_spawned_fan(joe, coupe) == 44);
        }
        scene.speed = 0.f;
        quick.tick(joe);
        CHECK(!quick.active() && !quick.fan_ride().valid()); // never deferred
        CHECK(quick.arm_spawned_fan(joe, coupe) == 1 && quick.power_sample() == 214);
        scene.ride = van;
        quick.tick(joe);
        CHECK(!quick.active() && scene.rates.empty() && scene.nudges.empty());
    }
    Controls c;
    scene = {};
    CHECK(c.apply(13, Controls::fan_on, joe) == 3);
    scene.ride = coupe;
    for (uint64_t model : {0x3CBD42C50F146E14ull, 0xA4E829B7E368EF47ull,
                           0x8EA8FC113C513F9Aull, 0x10D323D555AC74DBull}) {
        scene.model = model; // Boomazoom, Nimbe, same low half or Sanchez
        CHECK(c.apply(13, Controls::fan_on, joe) == 41 && !c.active());
    }
    scene.model = visor::FanEDrive::model;
    scene.driver = other;
    CHECK(c.apply(13, Controls::fan_on, joe) == 6);
    scene.driver = joe;
    scene.missing_native = 0x60ED09180606D50Bull;
    CHECK(c.apply(13, Controls::fan_on, joe) == 42);
    scene.missing_native = 0;
    CHECK(c.apply(13, Controls::fan_off, joe) == 43 && !c.active());
    CHECK(scene.nudges.empty() && scene.rates.empty());
    CHECK(c.apply(13, 6, joe) == 1); // pause the prior tune, never stack 10x
    CHECK(c.apply(13, Controls::fan_on, joe) == 1 && c.power_sample() == 214);
    CHECK(c.fan_ride() == coupe);
    scene.last_rate(coupe, 1.f);
    CHECK(c.apply(13, Controls::fan_on, joe) == 1);
    CHECK(c.selected_tune(joe, coupe) == 7);
    uint32_t style = 0;
    Vehicle saved{};
    CHECK(c.capture(joe, saved, style) == 1 && style == (7u << 20));
    CHECK(c.apply(13, Controls::fan_off, joe) == 1 && c.power_sample() == 10);
    CHECK(!c.fan_ride().valid());
    scene.last_rate(coupe, 10.f);
    CHECK(c.apply(13, Controls::fan_on, joe) == 1);
    CHECK(c.apply(13, 4, joe) == 1 && c.power_sample() == 201);
    CHECK(c.apply(13, Controls::fan_off, joe) == 43);
    CHECK(c.apply(13, Controls::fan_on, joe) == 1);
    CHECK(c.apply(13, 0, joe) == 1 && !c.active() && !c.armed_count());
}

void fan_e_interruptions() {
    for (int event = 0; event < 20; ++event) {
        Controls c;
        scene = {};
        scene.ride = coupe;
        scene.model = visor::FanEDrive::model;
        scene.speed = 4.f;
        scooter_frame(c, 1.f);
        scooter_frame(c, 1.f);
        CHECK(scene.nudges.empty()); // stock until explicitly enabled
        CHECK(c.apply(13, Controls::fan_on, joe) == 1);
        scooter_frame(c, 1.f);
        CHECK(scene.nudges.empty());
        scooter_frame(c, 1.f);
        CHECK(c.power_sample() == 215 && scene.nudges.size() == 1);
        switch (event) {
        case 0: scene.brake = .1f; break;
        case 1: scene.handbrake = 1.f; break;
        case 2: scene.air = true; break;
        case 3: scene.wheels = false; break;
        case 4: scene.steer = -.16f; break;
        case 5: scene.steer = .16f; break;
        case 6: scene.forward = {.04f, .9992f, 0.f}; break;
        case 7: scene.collision = true; break;
        case 8: scene.burnout = true; break;
        case 9: scene.ragdoll = true; break;
        case 10: scene.exit_control = 1.f; break;
        case 11: scene.water = true; break;
        case 12: scene.gameplay = false; break;
        case 13: scene.position.y -= .4f; break;
        case 14: break; // throttle lift
        case 15: scene.now += 250; break;
        case 16: scene.driver = other; break;
        case 17: scene.dismount = true; break;
        case 18: scene.ride = van; break; // same low handle, new generation
        case 19: scene.model ^= 1ull << 32; break;
        }
        scooter_frame(c, event == 14 ? .74f : 1.f);
        CHECK(scene.nudges.size() == 1 && scene.rates.empty());
        CHECK(c.power_sample() == (event < 16 ? 214u : 1u));
        CHECK(c.fan_ride().valid() == (event < 16));
        if (event == 4 || event == 5) {
            scene.steer = 0.f;
            for (int i = 0; i < 3; ++i) scooter_frame(c, 1.f);
            CHECK(scene.nudges.size() == 1);
            scooter_frame(c, 1.f);
            CHECK(scene.nudges.size() == 2);
        }
    }
}

void fan_e_trace() {
    for (unsigned ms : {10u, 25u, 50u}) {
        Controls c;
        scene = {};
        scene.ride = coupe;
        scene.model = visor::FanEDrive::model;
        CHECK(c.apply(13, Controls::fan_on, joe) == 1);
        scene.speed = 0.f;
        for (int i = 0; i < 5; ++i) scooter_frame(c, 1.f, 0.f, ms);
        CHECK(scene.nudges.empty()); // no automatic launch
        scene.speed = 4.f;
        const float dt = .001f * ms;
        for (unsigned t = 0; t < 12000; t += ms) {
            const auto prior = scene.nudges.size();
            scooter_frame(c, 1.f, scene.speed * dt, ms);
            const float next = prior == scene.nudges.size() ? scene.speed : scene.nudges.back();
            CHECK(next >= scene.speed && next <= scene.speed + 8.601f * dt);
            scene.speed = next - 2.f * dt; // synthetic resistance, no donor thrust
            if (t >= 9000) CHECK(scene.speed > 66.f * .44704f && scene.speed < 68.f * .44704f);
        }
        const auto count = scene.nudges.size();
        scene.speed = 31.f;
        for (int i = 0; i < 3; ++i) scooter_frame(c, 1.f, scene.speed * dt, ms);
        CHECK(scene.nudges.size() == count && c.power_sample() == 214);
        CHECK(c.apply(13, Controls::fan_off, joe) == 1 && !c.active());
        CHECK(scene.rates.empty() && scene.logs.back().find("measured peak") != std::string::npos);
    }
}

// Synthetic drive with a loss of 1 m/s per second, read back next tick.
void scooter_drive(Controls& c, float gas = 1.f) {
    const auto count = scene.nudges.size();
    scooter_frame(c, gas, scene.speed * .05f);
    if (scene.nudges.size() != count) scene.speed = scene.nudges.back();
    scene.speed -= .05f;
}

void scooter_sustained_drive() {
    Controls c;
    scooter_setup(c);
    for (int i = 0; i < 160; ++i) {
        const float before = scene.speed;
        scooter_drive(c, .75f);
        CHECK(c.power_sample() == 201 && c.power_multiplier() == 1.f);
        // Once spooled, 7 m/s² forward minus 1 m/s² of simulated resistance.
        if (i > 4) CHECK(std::abs(scene.speed - before - .30f) < .0001f);
    }
    CHECK(scene.logs.empty() && scene.speed > 80.f * .44704f);
    const auto count = scene.nudges.size();
    scooter_drive(c, .74f);
    scooter_drive(c, 0.f);
    CHECK(scene.nudges.size() == count && scene.logs.back().find("partial throttle") != std::string::npos);
    // A low-word match and a different scooter must never get assistance.
    const uint64_t models[] = {Controls::mobility_scooter ^ (1ull << 32),
                               0xA4E829B7E368EF47ull};
    for (auto model : models) {
        Controls other_ride;
        scooter_setup(other_ride, model);
        for (int i = 0; i < 20; ++i) scooter_frame(other_ride, 1.f);
        CHECK(other_ride.power_sample() == 201 && scene.nudges.empty() && scene.logs.empty());
    }
    // An ignored request can't build up a stronger kick for the next tick.
    Controls blocked;
    scooter_setup(blocked);
    for (int i = 0; i < 125; ++i) scooter_frame(blocked, 1.f);
    CHECK(scene.logs.empty() && !scene.nudges.empty() && scene.nudges.back() <= 4.35001f);
    scooter_drive(blocked, 0.f);
    CHECK(scene.logs.size() == 1 && scene.logs[0].find("measured peak 4.00 m/s") != std::string::npos);
    for (float speed : {55.f * .44704f, 80.f * .44704f, 230.f}) {
        Controls fast;
        scooter_setup(fast);
        scene.speed = speed;
        for (int n = 0; n < 6; ++n) scooter_drive(fast);
        CHECK(scene.speed > speed && scene.nudges.size() >= 4);
    }
}

void scooter_double_tap(Controls& c, uint64_t missing = 0) {
    scooter_setup(c);
    scene.missing_native = missing;
    scooter_frame(c, 1.f);
    scooter_frame(c, 0.f);
    scooter_frame(c, 1.f);
    CHECK(c.power_sample() == 204 && scene.nudges.empty());
    CHECK(scene.logs.size() == 1 && scene.logs[0].find("double tap") != std::string::npos);
}

void scooter_after_nos() {
    Controls c;
    scooter_double_tap(c);
    // Stay on the pedal through NOS, recharge and another two seconds.
    // A new NOS cycle still requires a deliberate double tap.
    for (unsigned ms = 50; ms <= 11000; ms += 50) {
        const float before = scene.speed;
        scooter_drive(c);
        const unsigned state = ms < 3000 ? 204 - ms / 1000 :
            ms < 9000 ? 210 - (ms - 3000) / 1000 : 201;
        CHECK(c.power_sample() == state && c.power_multiplier() == (ms < 3000 ? 5.f : 1.f));
        if (ms >= 300) CHECK(std::abs(scene.speed - before - (ms < 3000 ? .55f : .30f)) < .0001f);
    }
    CHECK(scene.logs.size() == 2 && scene.logs[1].find("NOS ended / timer / 3000 ms") != std::string::npos);
    const auto count = scene.nudges.size();
    scooter_drive(c, 0.f);
    CHECK(scene.nudges.size() == count);
    for (int i = 0; i < 12; ++i) scooter_drive(c);
    CHECK(scene.nudges.size() > count && c.power_sample() == 201); // normal drive resumes without a new burst
    CHECK(c.apply(13, 6, joe) == 1 && scene.logs.back().find("tune changed") != std::string::npos);

    // Persistent drag at 29 m/s during NOS cannot create extra thrust
    // during recharge. A hazard drops the spool until contact is verified.
    for (int event = 0; event < 4; ++event) {
        Controls limited;
        scooter_double_tap(limited);
        for (int i = 0; i < 60; ++i) {
            scooter_drive(limited);
            if (scene.speed > 29.f) scene.speed = 29.f;
        }
        const auto before = scene.nudges.size();
        for (int i = 0; i < 15; ++i) {
            const float measured = scene.speed;
            scooter_drive(limited);
            CHECK(std::abs(scene.speed - measured - .30f) < .0001f);
        }
        CHECK(scene.nudges.size() > before);
        const auto held = scene.nudges.size();
        if (event == 0) scene.air = true;
        if (event == 1) scene.collision = true;
        if (event == 2) scene.brake = 1.f;
        if (event == 3) scene.position.x += 20.f;
        scooter_drive(limited);
        CHECK(scene.nudges.size() == held);
        scene.air = scene.collision = false;
        scene.brake = 0.f;
        scooter_drive(limited);
        CHECK(scene.nudges.size() == held);
        for (int i = 0; i < 8; ++i) scooter_drive(limited);
        CHECK(scene.nudges.size() > held && limited.power_multiplier() == 1.f);
    }
}

void scooter_motion() {
    for (auto missing : {0x60ED09180606D50Bull, 0xA44F6468DBED263Full,
                         0x5ACC207E04945AEFull, 0xD69AB11FF2A2EE6Aull, 0xA7E3A4AAB81B1688ull}) {
        Controls c;
        scooter_double_tap(c, missing);
        scooter_frame(c, 1.f);
        scooter_frame(c, 1.f);
        CHECK(c.power_sample() == 204 && scene.nudges.empty());
    }
    // Reject unknown state, stale frames, skids, reverse, impacts, walls,
    // ramps and jumps. None of these may bank a later catch-up impulse.
    for (int event = 0; event < 24; ++event) {
        Controls c;
        scooter_double_tap(c);
        float travel = .2f;
        unsigned ms = 50;
        switch (event) {
        case 0: travel = 0.f; break;
        case 1: travel = -.2f; break;
        case 2: scene.position.x += .1f; break;
        case 3: travel = 50.f; break;
        case 4: scene.forward.z = .5f; break;
        case 5: scene.air = true; break;
        case 6: scene.wheels = false; break;
        case 7: scene.water = true; break;
        case 8: scene.burnout = true; break;
        case 9: scene.collision = true; break;
        case 10: scene.speed = 0.f; break;
        case 11: scene.speed = 38.f; travel = 1.05f; break;
        case 12: scene.speed = std::numeric_limits<float>::quiet_NaN(); break;
        case 13: scene.position.z = std::numeric_limits<float>::infinity(); break;
        case 14: scene.forward = {}; break;
        case 15: scene.game_ms -= 50; break; // Paused simulation.
        case 16: ms = 150; travel = .6f; break;
        case 17: scene.gameplay = false; break;
        case 18: scene.faded = true; break;
        case 19: scene.dying = true; break;
        case 20: scene.dead = true; break;
        case 21: scene.handbrake = .5f; break;
        case 22: scene.ragdoll = true; break;
        case 23: scene.exit_control = 1.f; break;
        }
        scooter_frame(c, 1.f, travel, ms);
        CHECK(scene.nudges.empty());
    }
    Controls c;
    scooter_double_tap(c);
    scooter_frame(c, 1.f, .08f, 20);
    CHECK(scene.nudges.size() == 1 && std::abs(scene.nudges.back() - 4.0192f) < .0001f);
    scooter_frame(c, 1.f, 12.f);
    scooter_frame(c, 1.f);
    CHECK(scene.nudges.size() == 1);
    scooter_frame(c, 1.f);
    CHECK(scene.nudges.size() == 2 && std::abs(scene.nudges.back() - 4.12f) < .0001f);
    scooter_frame(c, 0.f);
    CHECK(scene.logs.back().find("measured peak 4.00 m/s") != std::string::npos);
}

void scooter_interruptions() {
    const char* reasons[] = {"released", "brake", "invalid input", "stale input", "driver", "ride",
                             "model changed", "partial throttle"};
    for (int event = 0; event < 8; ++event) {
        Controls c;
        scooter_double_tap(c);
        scooter_frame(c, 1.f);
        CHECK(scene.nudges.size() == 1);
        float gas = 1.f;
        unsigned ms = 50;
        if (event == 0) gas = 0.f;
        if (event == 1) scene.brake = .1f;
        if (event == 2) gas = std::numeric_limits<float>::quiet_NaN();
        if (event == 3) ms = 251;
        if (event == 4) scene.driver = other;
        if (event == 5) scene.ride = van;
        if (event == 6) scene.model ^= 1ull << 32;
        if (event == 7) gas = .74f;
        scooter_frame(c, gas, .2f, ms);
        CHECK(c.power_multiplier() == 1.f && scene.nudges.size() == 1 && scene.logs.size() == 2);
        CHECK(scene.logs.back().find(reasons[event]) != std::string::npos);
    }
}

constexpr uint64_t carbon = 0x736D06980A834213ull;
void cvt_setup(Controls& c, uint64_t model = visor::StreetTires::sanchez, float speed = 20.f) {
    scene = {};
    scene.ride = coupe;
    scene.model = model;
    scene.speed = speed;
    CHECK(c.apply(13, 7, joe) == 1 && c.power_sample() == 211 && c.active());
    CHECK(c.armed_count() == 0 && c.power_multiplier() == 1.f);
}

void cvt_gate() {
    static_assert(Controls::live_cvt == 7 && Controls::sizes[5] == 7);
    Controls c;
    scene = {};
    CHECK(c.apply(13, 7, joe) == 3);
    scene.ride = coupe;
    scene.driver = other;
    CHECK(c.apply(13, 7, joe) == 6);
    scene.driver = joe;
    for (const uint64_t key : {0x3CBD42C50F146E14ull, 0xA4E829B7E368EF47ull, // scooters
                               0x70D54E4D43616BCBull, 0xD3A19CECE719C563ull, // BMX, car
                               0x0000000055AC74DBull, 0x502184DDCEADEC47ull}) { // truncated, forged
        scene.model = key;
        CHECK(c.apply(13, 7, joe) == 41 && !c.active());
    }
    CHECK(c.apply(13, 7, joe) == 41 && scene.rates.empty() && scene.nudges.empty());
    scene.model = carbon;
    scene.dismount = true;
    CHECK(c.apply(13, 7, joe) == 6);
    scene.dismount = false;
    CHECK(c.apply(13, 2, joe) == 1);
    // Unavailable feedback leaves the previous mode completely intact.
    for (const auto id : {0x6DEF2C9A2589560Cull, 0xACD84A9C13C36472ull, 0x4C80A64DFE011982ull,
                         0x5ACC207E04945AEFull, 0x60ED09180606D50Bull, 0x582C0998B0981713ull,
                         0xD69AB11FF2A2EE6Aull, 0x38B06F0020E78AE1ull, 0xA7E3A4AAB81B1688ull}) {
        scene.missing_native = id;
        CHECK(c.apply(13, 7, joe) == 42 && c.power_sample() == 5);
    }
    scene.missing_native = 0;
    CHECK(c.apply(13, 7, joe) == 1 && c.power_sample() == (211u | (5u << 16)));
    CHECK(c.armed_count() == 1 && c.selected_tune(joe, coupe) == 3);
    scene.last_rate(coupe, 5.f);
    Vehicle car{};
    uint32_t style = UINT32_MAX;
    CHECK(c.capture(joe, car, style) == 1 && car == coupe && style == (3u << 20));
    CHECK(!Controls::valid_style(8u << 20, carbon)); // never encode CVT as Nitrous
    CHECK(c.apply(13, 0, joe) == 1 && c.active() && c.power_sample() == 211);
    CHECK(c.apply(13, Controls::reset_all_power, joe) == 1 && !c.active() && c.power_sample() == 1);
    CHECK(scene.nudges.empty() && !scene.waits);
}

void cvt_safety() {
    for (int event = 0; event < 28; ++event) {
        Controls c;
        cvt_setup(c);
        scooter_frame(c, 1.f, 1.f);
        CHECK(scene.nudges.empty() && c.power_sample() == 211);
        scooter_frame(c, 1.f, 1.f);
        CHECK(scene.nudges.size() == 1 && c.power_sample() == (212u | (100u << 8)));
        auto gas = 1.f, move = 1.f;
        unsigned ms = 50;
        switch (event) {
        case 0: gas = .74f; break;
        case 1: scene.brake = .06f; break;
        case 2: scene.handbrake = 1.f; break;
        case 3: scene.exit_control = 1.f; break;
        case 4: scene.ragdoll = true; break;
        case 5: scene.water = true; break;
        case 6: scene.collision = true; break;
        case 7: scene.air = true; break;
        case 8: scene.wheels = false; break;
        case 9: scene.dead = true; break;
        case 10: scene.dying = true; break;
        case 11: scene.gameplay = false; break;
        case 12: scene.faded = true; break;
        case 13: scene.burnout = true; break;
        case 14: gas = std::numeric_limits<float>::quiet_NaN(); break;
        case 15: scene.speed = std::numeric_limits<float>::infinity(); break;
        case 16: scene.position.z = std::numeric_limits<float>::quiet_NaN(); break;
        case 17: move = 0.f; break; // obstructed
        case 18: move = -1.f; break; // reversing
        case 19: scene.position.x += .15f; break; // sliding
        case 20: move = 10.f; break; // teleport
        case 21: scene.speed = 18.f; break; // abrupt deceleration
        case 22: scene.forward = {0.f, .98f, .2f}; break; // steep ramp
        case 23: scene.game_ms -= ms; break; // simulation paused
        case 24: ms = 130; move = 2.6f; break;
        case 25: scene.now -= 100; break; // reversed wall clock
        case 26: scene.steer = std::numeric_limits<float>::quiet_NaN(); break;
        case 27: scene.steer = -1.01f; break;
        }
        scooter_frame(c, gas, move, ms);
        CHECK(c.power_sample() == 211 && scene.nudges.size() == 1);
    }
    Controls c;
    cvt_setup(c, carbon);
    for (int i = 0; i < 4; ++i) scooter_frame(c, 1.f, 1.f);
    CHECK(scene.nudges.size() == 3);
    scooter_frame(c, 0.f, 1.f);
    scooter_frame(c, .75f, 1.f);
    CHECK(scene.nudges.size() == 3 && c.power_sample() == 211);
    scooter_frame(c, .75f, 1.f);
    CHECK(scene.nudges.size() == 4 && std::abs(scene.nudges.back() - 20.06f) < .0001f);
    // A game ignoring requests must not turn them into stored acceleration.
    for (int i = 0; i < 40; ++i) scooter_frame(c, 1.f, 1.f);
    CHECK(scene.nudges.back() <= 20.45001f && scene.logs.size() == 1);
    for (const auto speed : {0.f, 1.f, 2.f, 120.f * .44704f, 62.f}) {
        Controls coast;
        cvt_setup(coast, carbon, speed);
        for (int i = 0; i < 10; ++i) scooter_frame(coast, 1.f, speed * .05f);
        CHECK(scene.nudges.empty() && coast.power_sample() == 211);
    }
}

void cvt_restore() {
    static_assert(Controls::restore_cvt_tune == 0x100);
    for (unsigned idx = 0; idx < Controls::sizes[5]; ++idx) {
        Controls c;
        scene = {};
        scene.ride = coupe;
        scene.model = visor::StreetTires::manchez;
        scene.speed = 20.f;
        CHECK(c.apply(12, 1, joe) == 1);
        CHECK(c.apply(13, idx, joe) == 1);
        const auto parts = scene.parts;
        const auto sample = c.power_sample();
        CHECK(c.apply(13, Controls::live_cvt, joe) == 1);
        CHECK(c.apply(13, Controls::live_cvt, joe) == 1); // re-selecting keeps the original tune
        CHECK(c.selected_tune(joe, coupe) == idx + 1);
        CHECK(c.power_sample() == (211u | (idx == 0 ? 0u : sample << 16)));
        scene.throttle = 1.f;
        CHECK(c.apply(13, Controls::restore_cvt_tune, joe) == 1);
        CHECK(c.power_sample() == sample && c.selected_tune(joe, coupe) == idx + 1);
        CHECK(scene.parts == parts && scene.removed.empty() && scene.nudges.empty());
        const auto writes = scene.rates.size();
        CHECK(c.apply(13, Controls::restore_cvt_tune, joe) == 43);
        CHECK(scene.rates.size() == writes && c.selected_tune(joe, coupe) == idx + 1);
    }
    Controls c;
    cvt_setup(c);
    CHECK(c.apply(13, 6, joe) == 1);
    CHECK(c.apply(13, Controls::live_cvt, joe) == 1);
    const auto writes = scene.rates.size();
    scene.ride = van; // same model and low handle, different generation, before tick
    CHECK(c.apply(13, Controls::restore_cvt_tune, joe) == 43);
    scene.ride = coupe;
    scene.model = visor::StreetTires::manchez;
    CHECK(c.apply(13, Controls::restore_cvt_tune, joe) == 43);
    CHECK(scene.rates.size() == writes);
    c.tick(joe);
    scene.model = visor::StreetTires::sanchez;
    CHECK(c.apply(13, Controls::restore_cvt_tune, joe) == 43 && !c.active());
}

void cvt_lifetime() {
    for (int event = 0; event < 9; ++event) {
        Controls c;
        cvt_setup(c, visor::StreetTires::manchez);
        scooter_frame(c, 1.f, 1.f);
        scooter_frame(c, 1.f, 1.f);
        CHECK(c.power_sample() == (212u | (100u << 8)));
        auto next = joe;
        switch (event) {
        case 0: scene.driver = other; break;
        case 1: scene.ride = {}; break;
        case 2: scene.ride = van; break; // same low handle, different generation
        case 3: scene.deleted = coupe; break;
        case 4: scene.model = visor::StreetTires::sanchez; break; // still a valid bike
        case 5: scene.can_read_model = false; break;
        case 6: next = {}; break;
        case 7: next = scene.player = scene.driver = other; break;
        case 8: scene.dismount = true; break;
        }
        c.tick(next);
        CHECK(!c.active() && c.power_sample() == 1);
        CHECK(scene.logs.size() == 2 && scene.logs.back().find("measured peak") != std::string::npos);
        scene.driver = scene.player = joe;
        scene.ride = coupe;
        scene.deleted = {};
        scene.model = visor::StreetTires::manchez;
        scene.can_read_model = true;
        scene.dismount = false;
        CHECK(c.apply(13, Controls::restore_cvt_tune, joe) == 43);
        for (int i = 0; i < 3; ++i) scooter_frame(c, 1.f, 1.f);
        CHECK(scene.nudges.size() == 1 && scene.rates.empty() && !c.active());
    }
    for (unsigned idx = 0; idx < 7; ++idx) {
        Controls c;
        cvt_setup(c);
        CHECK(c.apply(13, idx, joe) == 1 && c.selected_tune(joe, coupe) == idx + 1);
        for (int i = 0; i < 3; ++i) scooter_frame(c, 1.f, 1.f);
        CHECK(scene.nudges.size() == 2 && (c.power_sample() & 255u) == 212);
        const auto stacked = (c.power_sample() >> 16) & 255u;
        CHECK(c.apply(13, Controls::restore_cvt_tune, joe) == 1);
        CHECK(c.power_sample() == (idx == 0 ? 1u : stacked));
    }
}

void cvt_cornering() {
    for (const float side : {-1.f, 1.f}) {
        Controls c;
        cvt_setup(c);
        CHECK(c.apply(13, 6, joe) == 1);
        scooter_frame(c, 1.f, 1.f);
        scooter_frame(c, 1.f, 1.f);
        CHECK(scene.nudges.size() == 1);
        scene.last_rate(coupe, 10.f);
        for (const float lock : {side, -side, side * .5f}) {
            scene.steer = lock;
            scooter_frame(c, 1.f, 1.f);
            scene.last_rate(coupe, 1.f);
            CHECK(scene.nudges.size() == 1 && c.power_sample() == (211u | (10u << 16)));
            scene.steer = 0.f;
            scooter_frame(c, 1.f, 1.f);
            scene.last_rate(coupe, 1.f);
            CHECK(scene.nudges.size() == 1);
        }
        scooter_frame(c, 1.f, 1.f);
        scene.last_rate(coupe, 1.f);
        scooter_frame(c, 1.f, 1.f);
        CHECK(scene.nudges.size() == 1 && std::abs(scene.rates.back().multiplier - 5.5f) < .001f);
        // At 24% input after the lock recovery, the engine
        // override and the first speed increment should both be halved.
        scene.steer = side * .24f;
        scooter_frame(c, 1.f, 1.f);
        CHECK(std::abs(scene.rates.back().multiplier - 5.5f) < .001f);
        CHECK(!scene.velocity_calls); // stock motorcycles retain the native CVT path
        CHECK(scene.nudges.size() == 2 && std::abs(scene.nudges.back() - 20.03f) < .0001f);
        // Even with zero mapped input a fast heading change hands the
        // corner to the bike's own physics. The tune stays selected.
        scene.steer = 0.f;
        scene.forward = {side * .02f, .9998f, 0.f};
        scooter_frame(c, 1.f, 1.f);
        CHECK(scene.nudges.size() == 2 && c.selected_tune(joe, coupe) == 7);
        scene.last_rate(coupe, 1.f);
        scooter_frame(c, 1.f, 1.f);
        CHECK(scene.nudges.size() == 3);
        scene.last_rate(coupe, 10.f);
    }
}

void cvt_extended() {
    static_assert(Controls::reset_all_power == 0x101 && Controls::extended_cvt == 0x102);
    for (const float mph : {120.f, 130.f, 149.f, 150.f, 160.f}) {
        Controls c;
        cvt_setup(c, visor::StreetTires::manchez, mph * .44704f);
        const float move = scene.speed * .05f;
        CHECK(c.apply(13, 1, joe) == 1);
        for (int i = 0; i < 3; ++i) scooter_frame(c, 1.f, move);
        CHECK(scene.nudges.empty());
        CHECK(c.apply(13, Controls::extended_cvt, joe) == 1);
        scene.extended = true;
        const auto flags = (1u << 24) | (2u << 16);
        CHECK(c.power_sample() == (211u | flags));
        for (int i = 0; i < 3; ++i) scooter_frame(c, 1.f, move);
        const auto count = scene.nudges.size();
        CHECK(count == (mph < 150.f ? 2u : 0u));
        CHECK(c.power_sample() == (flags | (count ? (212u | (45u << 8)) : 211u)));
        CHECK(c.apply(13, Controls::live_cvt, joe) == 1);
        scene.extended = false;
        for (int i = 0; i < 3; ++i) scooter_frame(c, 1.f, move);
        CHECK(scene.nudges.size() == count && c.power_sample() == (211u | (2u << 16)));
    }
    Controls c;
    cvt_setup(c);
    CHECK(c.apply(13, 6, joe) == 1);
    scene.driver = other;
    for (const auto op : {Controls::extended_cvt, Controls::restore_cvt_tune, Controls::reset_all_power})
        CHECK(c.apply(13, op, joe) == 6);
    scene.driver = joe;
    scene.dismount = true;
    CHECK(c.apply(13, Controls::reset_all_power, joe) == 6);
    c.tick(joe);
    c.tick(joe);
    scene.last_rate(coupe, 1.f);
    CHECK(!c.active());
    scene.dismount = false;
    c.tick(joe);
    CHECK(c.power_sample() == 10 && c.active()); // Parked tune, never a parked CVT.
    CHECK(c.apply(13, Controls::reset_all_power, joe) == 1 && !c.active());
    CHECK(!c.armed_count() && c.power_sample() == 1);
    scene.model = Controls::mobility_scooter;
    CHECK(c.apply(13, Controls::extended_cvt, joe) == 41);
    CHECK(c.apply(13, 2, joe) == 1);
    CHECK(c.apply(13, Controls::reset_all_power, joe) == 1 && !c.active());
}

void trial_frame(Controls& ride, unsigned ms = 50) {
    scene.now += ms;
    scene.game_ms += ms;
    scene.position.y += scene.speed * (.001f * ms);
    scene.velocity = {0.f,scene.speed,0.f};
    ride.tick(joe, scene.ultra ? coupe : Vehicle{}, scene.ultra ? Vehicle{} : coupe);
    CHECK(scene.nudges.empty()); // electric trials never use the stock speed setter
}

void light_trial_power() {
    Controls ride;
    scene = {};
    scene.ride = coupe;
    scene.model = visor::StreetTires::sanchez;
    scene.speed = 10.f;
    scene.throttle = 1.f;
    ride.tick(joe);
    ride.tick(joe, {}, van); // same low handle, different generation
    ride.tick(joe, coupe, coupe); // ambiguous
    ride.tick(joe, coupe); // wrong donor
    scene.missing_native = 0xAD41E5E73182066Bull;
    trial_frame(ride);
    scene.missing_native = 0;
    CHECK(!ride.active() && scene.rates.empty());
    for (int i = 0; i < 7; ++i) trial_frame(ride);
    scene.last_rate(coupe, 1.14f);
    CHECK(!scene.velocity_calls && ride.power_sample() == 1 && !ride.armed_count());
    scene.air = true;
    trial_frame(ride);
    scene.last_rate(coupe, 1.f);
    scene.air = false;
    for (int i = 0; i < 7; ++i) trial_frame(ride);
    CHECK(ride.apply(13, 1, joe) == 1);
    scene.last_rate(coupe, 2.14f);
    ride.tick(joe); // losing the renderer keeps just the user's selected tune
    scene.last_rate(coupe, 2.f);
    CHECK(ride.power_sample() == 2 && scene.nudges.empty() && !scene.velocity_calls);
    CHECK(ride.apply(13, 0, joe) == 1 && !ride.active());
}

void trial_shift_fill() {
    for (bool ultra : {false, true}) {
        Controls ride;
        scene = {};
        scene.ride = coupe;
        scene.ultra = ultra;
        scene.model = ultra ? visor::StreetTires::manchez : visor::StreetTires::sanchez;
        scene.throttle = 1.f;
        scene.speed = 9.7f;
        const auto pending_shift = [&] {
            for (int i = 0; i < 6; ++i) {
                scene.speed += .3f;
                trial_frame(ride);
                CHECK(!scene.velocity_calls);
            }
            trial_frame(ride); // one flat sample after a measured pull
            CHECK(!scene.velocity_calls);
        };
        pending_shift();
        scene.brake = 1.f;
        trial_frame(ride); // braking between samples cancels the pending shift
        scene.brake = 0.f;
        for (int i = 0; i < 5; ++i) trial_frame(ride);
        CHECK(!scene.velocity_calls);
        pending_shift();
        trial_frame(ride); // sustained gap with no explicit CVT tune
        CHECK(ride.power_sample() == 1 && !ride.armed_count() && scene.velocity_calls == 1);
        CHECK(scene.velocity.y > scene.speed && scene.velocity.y <= scene.speed + .31f);
        scene.speed = scene.velocity.y;
        scene.brake = 1.f;
        trial_frame(ride);
        scene.brake = 0.f;
        for (int i = 0; i < 5; ++i) trial_frame(ride);
        CHECK(scene.velocity_calls == 1);
    }
}

void trial_world_push() {
    for (const bool ultra : {false,true}) {
        Controls ride;
        cvt_setup(ride,ultra ? visor::StreetTires::manchez : visor::StreetTires::sanchez);
        scene.ultra = ultra;
        scene.throttle = 1.f;
        scene.forward = {.6f,.8f,0.f};
        const Vector3 rolling{11.8f,16.15f,-.4f}; // 20 forward, .25 sideways plus a suspension stroke
        auto frame = [&](Vector3 velocity) {
            scene.now += 50;
            scene.game_ms += 50;
            scene.position.x += .6f;
            scene.position.y += .8f;
            scene.velocity = velocity;
            ride.tick(joe,ultra ? coupe : Vehicle{},ultra ? Vehicle{} : coupe);
            CHECK(scene.nudges.empty());
        };
        frame(rolling);
        frame(rolling);
        CHECK(scene.velocity_calls == 1 && scene.velocity.z == rolling.z);
        CHECK(std::abs(.8f*scene.velocity.x - .6f*scene.velocity.y + .25f) < .00001f);
        CHECK(scene.velocity.x > rolling.x && scene.velocity.y > rolling.y);
        for (const auto hash : {0x95BE623A0D24F67Eull,0x91692E90E3664484ull,
                                0xA44F6468DBED263Full,0x5ACC207E04945AEFull,0xACD84A9C13C36472ull}) {
            scene.missing_native = hash;
            frame(rolling);
            scene.missing_native = 0;
            frame(rolling); // re-prime only
            CHECK(scene.velocity_calls == 1);
        }
        for (const Vector3 bad : {Vector3{},Vector3{-12.f,-16.f,0.f},Vector3{10.4f,17.2f,0.f},
                                  Vector3{11.8f,16.15f,3.f},Vector3{8.f,9.f,0.f},
                                  Vector3{std::numeric_limits<float>::quiet_NaN(),16.f,0.f}}) {
            frame(bad);
            frame(rolling);
            CHECK(scene.velocity_calls == 1);
        }
        scene.brake = .06f;
        frame(rolling);
        CHECK(scene.velocity_calls == 1);
        scene.brake = .01f; // below the pedal deadzone
        frame(rolling);
        scene.steer = .18f; // about half of the gentle steering ramp at 20 m/s
        frame(rolling);
        CHECK(scene.velocity_calls == 2 && std::hypot(scene.velocity.x-rolling.x,scene.velocity.y-rolling.y) < .045f);
        scene.steer = .35f;
        frame(rolling);
        CHECK(scene.velocity_calls == 2);
    }
}

void trial_steering() {
    for (const bool ultra : {false, true}) {
        Controls ride;
        cvt_setup(ride, ultra ? visor::StreetTires::manchez : visor::StreetTires::sanchez, 46.f);
        scene.ultra = ultra;
        scene.throttle = 1.f;
        CHECK(ride.apply(13, 6, joe) == 1);
        trial_frame(ride);
        trial_frame(ride);
        CHECK(scene.velocity_calls == 1);
        scene.last_rate(coupe, 10.f);
        // At speed even a small correction or a yaw with neutral bars
        // must release both assists. Ignore neutral during a reversal.
        for (float axis : {-.19f, 0.f, .19f, 0.f, 0.f}) {
            scene.steer = axis;
            trial_frame(ride);
            scene.last_rate(coupe, 1.f);
            CHECK(scene.velocity_calls == 1);
        }
        trial_frame(ride); // need two fresh motion samples
        CHECK(scene.velocity_calls == 1);
        trial_frame(ride); // halfway through high-speed recovery
        scene.last_rate(coupe, 5.5f);
        CHECK(scene.velocity_calls == 2);
        scene.forward = {.005f, .9999875f, 0.f}; // 4.6 m/s² lateral
        trial_frame(ride);
        scene.last_rate(coupe, 1.f);
        trial_frame(ride);
        CHECK(scene.velocity_calls == 2 && ride.selected_tune(joe, coupe) == 7);
        scene.dismount = true;
        trial_frame(ride);
        CHECK(!ride.active());
    }
}

void trial_curves() {
    // Compare the two confirmed profiles at matched speed and pedal
    // pressure. Feed requests back to avoid a fictitious drag allowance.
    auto pull = [](bool ultra, float start, float gas) {
        Controls ride;
        cvt_setup(ride, ultra ? visor::StreetTires::manchez : visor::StreetTires::sanchez, start);
        scene.ultra = ultra;
        scene.throttle = gas;
        scene.extended = true;
        CHECK(ride.apply(13, Controls::extended_cvt, joe) == 1);
        trial_frame(ride);
        for (int i = 0; i < 6; ++i) {
            trial_frame(ride);
            CHECK(scene.velocity_calls == static_cast<unsigned>(i + 1));
            scene.speed = scene.velocity.y;
        }
        return scene.speed - start;
    };
    for (const float start : {8.f, 20.f, 30.f, 38.f, 46.f, 55.f, 62.f}) {
        float previous = 0.f;
        for (const float gas : {.75f, .8f, .9f, 1.f}) {
            const float light = pull(false, start, gas);
            const float ultra = pull(true, start, gas);
            CHECK(light > previous && ultra > light * 1.12f);
            previous = light;
        }
    }
    // A long drive should pull through donor roll-off more strongly than
    // the prior 6.0 / 7.8 curves at a 4.5:1 ratio. No speed-floor writes.
    CHECK(pull(false, 50.f, 1.f) > .65f && pull(true, 50.f, 1.f) > .84f);
}

void ultra_trial_power() {
    constexpr uint32_t ultra = 1u << 25;
    auto advance = [](Controls& c, Vehicle trial, unsigned ms = 50) {
        scene.now += ms;
        scene.game_ms += ms;
        scene.position.y += scene.speed * (.001f * ms);
        scene.velocity = {0.f,scene.speed,0.f};
        c.tick(joe, trial);
        CHECK(scene.nudges.empty());
    };
    // The same Manchez is ordinary unless its full handle belongs to a
    // confirmed ride. Stock gears get torque only with a live road sample.
    Controls c;
    scene = {};
    scene.ride = coupe;
    scene.model = visor::StreetTires::manchez;
    scene.throttle = 1.f;
    scene.speed = 20.f;
    advance(c, {});
    advance(c, van); // different generation of the same low handle
    scene.missing_native = 0xAD41E5E73182066Bull;
    advance(c, coupe);
    scene.missing_native = 0;
    CHECK(scene.rates.empty() && !c.active());
    scene.ultra = true;
    for (int i = 0; i < 7; ++i) advance(c, coupe);
    scene.last_rate(coupe, 1.30f);
    CHECK(c.power_sample() == 1 && c.selected_tune(joe, coupe) == 1 && !c.armed_count());
    for (int event = 0; event < 6; ++event) {
        if (event == 0) scene.air = true;
        if (event == 1) scene.wheels = false;
        if (event == 2) scene.steer = -1.f;
        if (event == 3) scene.brake = 1.f;
        if (event == 4) scene.throttle = .5f;
        if (event == 5) scene.collision = true;
        advance(c, coupe);
        scene.last_rate(coupe, 1.f);
        scene.air = scene.collision = false;
        scene.wheels = true;
        scene.brake = scene.steer = 0.f;
        scene.throttle = 1.f;
        for (int i = 0; i < 10; ++i) advance(c, coupe);
        scene.last_rate(coupe, 1.30f);
    }
    CHECK(!scene.velocity_calls);
    CHECK(c.apply(13, 1, joe) == 1);
    scene.last_rate(coupe, 2.30f);
    advance(c, {});
    scene.last_rate(coupe, 2.f);
    CHECK(!scene.velocity_calls && c.power_sample() == 2);
    CHECK(c.apply(13, 0, joe) == 1 && !c.active());

    // Every throttle tune keeps the trial range and the nominal tune.
    // Stock Manchez never inherits it when the renderer releases the bike.
    for (const bool extended : {false, true}) {
        for (unsigned tune = 0; tune < Controls::sizes[5]; ++tune) {
            Controls ride;
            cvt_setup(ride, visor::StreetTires::manchez, (extended ? 155.f : 125.f) * .44704f);
            scene.throttle = 1.f;
            scene.extended = extended;
            if (extended) CHECK(ride.apply(13, Controls::extended_cvt, joe) == 1);
            CHECK(ride.apply(13, tune, joe) == 1);
            advance(ride, {});
            advance(ride, {});
            CHECK(!scene.velocity_calls && !(ride.power_sample() & ultra));
            CHECK(ride.assist_mph() == (extended ? 150u : 120u));
            scene.ultra = true;
            advance(ride, coupe);
            CHECK((ride.power_sample() & (ultra | 255u)) == (ultra | 211u));
            CHECK(ride.assist_mph() == (extended ? 165u : 135u));
            advance(ride, coupe);
            CHECK((ride.power_sample() & (ultra | 255u)) == (ultra | 212u));
            CHECK(ride.selected_tune(joe, coupe) == tune + 1 && scene.velocity_calls == 1);
            scene.steer = 1.f;
            advance(ride, coupe);
            scene.steer = -1.f;
            advance(ride, coupe);
            scene.steer = 0.f;
            advance(ride, coupe);
            CHECK(scene.velocity_calls == 1);
            scene.ultra = false;
            advance(ride, {});
            advance(ride, {});
            CHECK(!(ride.power_sample() & ultra) && scene.velocity_calls == 1);
            scene.dismount = true;
            advance(ride, coupe);
            CHECK(!ride.active() && ride.power_sample() == 1);
        }
    }

    // Matched rolling starts on the same synthetic road at three tick
    // rates. Compare actual velocity after drag, never a menu value.
    for (const auto ms : {10u, 25u, 50u}) {
        for (const bool extended : {false, true}) {
            auto simulate = [&](bool is_ultra, float& early) {
                Controls ride;
                const auto model = is_ultra ? visor::StreetTires::manchez : visor::StreetTires::sanchez;
                cvt_setup(ride, model, 20.f);
                scene.throttle = 1.f;
                scene.extended = extended;
                scene.ultra = is_ultra;
                if (extended) CHECK(ride.apply(13, Controls::extended_cvt, joe) == 1);
                const float dt = ms * .001f;
                for (unsigned t = ms; t <= 30000; t += ms) {
                    const auto count = scene.velocity_calls;
                    trial_frame(ride, ms);
                    const float v = count == scene.velocity_calls ? scene.speed : scene.velocity.y;
                    CHECK(v <= scene.speed + 9.001f * dt);
                    scene.speed = v - (.35f + .0008f * v * v) * dt;
                    if (t == 3000) early = scene.speed;
                }
                return scene.speed;
            };
            float light_early = 0.f, ultra_early = 0.f;
            const float light = simulate(false, light_early);
            const float fast = simulate(true, ultra_early);
            CHECK(ultra_early > light_early + 2.f);
            CHECK(fast > light + 4.f);
            std::printf("Matched CVT synthetic bench (%u ms, %s): Light %.1f, Ultra %.1f mph\n",
                        ms, extended ? "extended" : "normal", light / .44704f, fast / .44704f);
        }
    }
}

void ember_chain_coasting() {
    scene = {};
    scene.ride = coupe;
    scene.model = visor::StreetTires::manchez;
    scene.ultra = scene.extended = true;
    scene.speed = 20.f;
    Controls c;
    const auto tick = [&](Vehicle broken) {
        scene.now += 50;
        scene.game_ms += 50;
        scene.position.y += 1.f;
        scene.velocity = {0.f, scene.speed, 0.f};
        c.tick(joe, coupe, {}, coupe, broken);
    };
    for (float gas : {1.f, 0.f, 1.f, 0.f, 1.f, 1.f}) {
        scene.throttle = gas;
        tick(van); // a different damage handle must not cut this bike
    }
    CHECK(scene.velocity_calls > 0 && !scene.accelerator_blocks);
    const auto writes = scene.velocity_calls;
    for (unsigned i = 1; i <= 5; ++i) {
        tick(coupe);
        CHECK(scene.accelerator_blocks == i && c.power_sample() == 1 && c.power_multiplier() == 1.f);
        CHECK(scene.velocity_calls == writes && scene.nudges.empty() && !scene.fixed);
        scene.last_rate(coupe, 1.f);
    }
    CHECK(c.apply(10, 0, joe) == 1 && scene.fixed);
    tick({});
    CHECK(scene.accelerator_blocks == 5 && c.power_sample() != 1);
}

void ember_mount_power() {
    constexpr uint32_t extended = (1u << 24) | (1u << 25);
    constexpr uint32_t ready = extended | (201u << 16) | 211u;
    for (int stop = 0; stop < 3; ++stop) {
        scene = {};
        scene.ride = coupe;
        scene.model = visor::StreetTires::manchez;
        scene.ultra = scene.extended = true;
        scene.speed = 20.f;
        Controls c;
        const auto frame = [&](float gas, bool approved = true) {
            scene.throttle = gas;
            scene.now += 50;
            scene.game_ms += 50;
            scene.position.y += scene.speed * .05f;
            scene.velocity = {0.f, scene.speed, 0.f};
            c.tick(joe, approved ? coupe : Vehicle{}, {}, coupe);
        };
        // Session identity alone, an ambiguous trial, the wrong chassis
        // or an Ultra on a different generation must never get the pair.
        frame(0.f, false);
        c.tick(joe, coupe, coupe, coupe);
        scene.model = visor::StreetTires::sanchez;
        c.tick(joe, coupe, {}, coupe);
        CHECK(!c.active() && !c.armed_count());
        scene.model = visor::StreetTires::manchez;
        c.tick(joe, coupe, {}, van);
        CHECK(c.power_sample() == 1 && c.selected_tune(joe, coupe) == 1);
        c.tick(joe);
        scene.missing_native = 0xACD84A9C13C36472ull;
        frame(0.f);
        CHECK(!c.active());
        scene.missing_native = 0;
        frame(1.f);
        CHECK(c.power_sample() == ready && c.assist_mph() == 165);
        CHECK(!c.armed_count() && c.selected_tune(joe, coupe) == 5);
        Vehicle captured{};
        uint32_t style{};
        CHECK(c.capture(joe, captured, style) == 1 && captured == coupe && !style);
        for (float gas : {0.f, 1.f, 0.f, 1.f, 1.f}) frame(gas);
        CHECK(c.power_sample() == (extended | (204u << 16) | (100u << 8) | 212u));
        scene.last_rate(coupe, 5.f);
        const auto pushes = scene.velocity_calls;
        CHECK(pushes > 0);
        if (stop == 0) scene.brake = 1.f;
        if (stop == 1) scene.handbrake = 1.f;
        frame(1.f, stop != 2);
        CHECK(scene.velocity_calls == pushes);
        scene.last_rate(coupe, 1.f);
        CHECK(c.power_sample() == (stop == 2 ? 1u : extended | (210u << 16) | 211u));
        scene.brake = scene.handbrake = 0.f;
        frame(0.f, false);
        CHECK(c.power_sample() == 1);
        for (float gas : {0.f, 1.f, 0.f, 1.f}) frame(gas);
        CHECK((c.power_sample() >> 16 & 255u) == 210); // No refill after a renderer pause.
        CHECK(c.apply(13, 1, joe) == 1 && c.apply(13, Controls::live_cvt, joe) == 1);
        frame(0.f);
        CHECK(c.assist_mph() == 135 && c.selected_tune(joe, coupe) == 2 && !c.armed_count());
        CHECK(c.apply(13, Controls::reset_all_power, joe) == 1);
        frame(0.f, false);
        frame(0.f);
        CHECK(c.power_sample() == 1 && c.selected_tune(joe, coupe) == 1);
        scene.dismount = true;
        frame(0.f);
        CHECK(!c.active());
        scene.dismount = false;
        frame(0.f);
        CHECK(c.power_sample() == ready);
        if (stop == 0) scene.driver = other;
        if (stop == 1) scene.model = visor::StreetTires::sanchez;
        if (stop == 2) scene.ride = van;
        frame(0.f);
        CHECK(!c.active() && c.power_sample() == 1 && !c.armed_count());
    }
}

void cvt_burst() {
    Controls c;
    cvt_setup(c);
    CHECK(c.apply(13, 4, joe) == 1);
    for (const float pedal : {1.f, 0.f, 1.f, 1.f}) scooter_frame(c, pedal, 1.f);
    CHECK(scene.nudges.size() == 1);
    CHECK(c.power_sample() == (212u | (100u << 8) | (204u << 16)));
    scene.last_rate(coupe, 5.f);
    CHECK(c.apply(13, Controls::restore_cvt_tune, joe) == 1 && c.power_sample() == 204);
    CHECK(c.apply(13, Controls::extended_cvt, joe) == 1);
    CHECK(c.power_sample() == (211u | (204u << 16) | (1u << 24)));
    scene.extended = true;
    for (int i = 0; i < 59; ++i) scooter_frame(c, 1.f, 1.f);
    CHECK((c.power_sample() >> 16 & 255u) == 210); // 3 s from original tap, no new burst.
    scene.last_rate(coupe, 1.f);
    CHECK(c.apply(13, Controls::reset_all_power, joe) == 1);
    CHECK(!c.active() && !c.armed_count() && c.power_sample() == 1);
}

void cvt_variator() {
    visor::BikeVariator drive;
    CHECK(drive.ratio() == 10.f && drive.drive(5.f, .025f) == 1.f);
    // Even a large speed change cannot move the ratio in a single jump.
    drive.drive(50.f, .025f);
    CHECK(std::abs(drive.ratio() - 9.925f) < .0001f);
    for (int i = 0; i < 100; ++i) {
        const float previous = drive.ratio();
        const float torque = drive.drive(50.f, .025f);
        CHECK(drive.ratio() <= previous && previous - drive.ratio() < .07501f);
        CHECK(torque >= .45f && torque <= 1.f);
    }
    CHECK(drive.ratio() == 4.5f);
    drive.drive(20.f, .025f);
    CHECK(std::abs(drive.ratio() - 4.6f) < .0001f);
    for (int i = 0; i < 100; ++i) drive.drive(20.f, .025f);
    CHECK(drive.ratio() == 10.f);
    // A gradual roll through the stock wall stays in the rotor band.
    for (float speed = 22.f; speed <= 48.f; speed += .125f) {
        drive.drive(speed, .05f);
        if (speed >= 23.f) CHECK(std::abs(speed * 30.f * drive.ratio() - 6500.f) < .01f);
    }
    drive.disengage();
    CHECK(drive.ratio() == 10.f);
    CHECK(drive.drive(51.f, .025f) == .45f); // rolling restart matches wheel speed
}

// A synthetic single-track bench. The mock donor provides a launch and
// runs out of drive at 25 m/s. Quadratic resistance persists above that.
// Each tick consumes the previous request, then measures motion *after*
// drag. These values are test inputs, not real vehicle specifications.
void cvt_trace() {
    for (unsigned ms : {10u, 25u, 50u}) {
        Controls c;
        cvt_setup(c, ms == 25 ? visor::StreetTires::sanchez : visor::StreetTires::manchez, 0.f);
        const float dt = ms * .001f;
        float velocity = 0.f, previous = 0.f;
        std::printf("Bike CVT synthetic bench (%u ms, measured mph):", ms);
        for (unsigned t = ms; t <= 20000; t += ms) {
            const float drag = .35f + .0008f * velocity * velocity;
            const float drive = velocity < 25.f ? 5.f * (1.f - velocity * velocity / 625.f) : 0.f;
            scene.speed = velocity + (drive - drag) * dt;
            CHECK(scene.speed >= previous - .0001f && scene.speed <= previous + 12.f * dt);
            const auto count = scene.nudges.size();
            scooter_frame(c, 1.f, (previous + scene.speed) * .5f * dt, ms);
            previous = scene.speed;
            velocity = count == scene.nudges.size() ? scene.speed : scene.nudges.back();
            CHECK(velocity >= scene.speed && velocity <= scene.speed + 9.001f * dt);
            const float mph = scene.speed / .44704f;
            if (t % 2000 == 0) std::printf(" %us %.1f", t / 1000, mph);
            if (t == 2000) CHECK(mph > 30.f && mph < 35.f);
            if (velocity > scene.speed) {
                const auto ratio = c.power_sample() >> 8;
                CHECK((c.power_sample() & 255u) == 212u && ratio >= 45u && ratio <= 100u);
                if (t == 2000) CHECK(ratio == 100u);
                if (t == 6000) CHECK(ratio >= 60u && ratio <= 62u);
                if (t >= 16000) CHECK(ratio == 45u);
            } else {
                CHECK(c.power_sample() == 211u);
            }
            if (t == 4000) CHECK(mph > 59.f && mph < 62.f);
            if (t == 10000) CHECK(mph > 106.f && mph < 109.f);
            if (t >= 16000) CHECK(mph > 117.f && mph < 118.f);
        }
        std::puts("");
        const auto count = scene.nudges.size();
        scooter_frame(c, 0.f, scene.speed * dt, ms);
        CHECK(c.power_sample() == 211 && scene.nudges.size() == count);
    }
}

void high_power() {
    constexpr uint64_t elegy = 0xD3A19CECE719C563ull;
    for (unsigned choice : {5u, 6u}) {
        const unsigned rate = choice == 5 ? 7u : 10u;
        const unsigned packed = (choice + 1u) << 20;
        Controls c;
        scene = {};
        scene.ride = coupe;
        scene.model = elegy;
        CHECK(c.apply(13, choice, joe) == 1 && c.active() && c.power_sample() == rate);
        CHECK(c.selected_tune(joe, coupe) == choice + 1);
        CHECK(c.selected_tune(other, coupe) == 1 && c.selected_tune(joe, van) == 1);
        scene.last_rate(coupe, static_cast<float>(rate));
        Vehicle car{};
        uint32_t saved = 0;
        CHECK(c.capture(joe, car, saved) == 1 && car == coupe && saved == packed);
        // The extra bit in the same nibble describes a real, fitted part.
        scene.installed = {10, 0x587B20F4};
        CHECK(c.capture(joe, car, saved) == 1 && saved == (packed | visor::Nitrous::flag));
        CHECK(Controls::valid_style(saved, elegy) && !Controls::valid_style(saved));
        scene.installed = {10};
        scene.ride = van;
        c.tick(joe);
        CHECK(!c.active() && c.power_sample() == 1);
        scene.last_rate(coupe, 1.f);
        scene.ride = coupe;
        c.tick(joe);
        scene.last_rate(coupe, static_cast<float>(rate));
        CHECK(c.restore(joe, van, packed) == Fit::Accepted && c.armed_count() == 2);
        scene.ride = van;
        c.tick(joe);
        CHECK(c.power_sample() == rate);
        scene.last_rate(van, static_cast<float>(rate));
        CHECK(c.apply(13, 0, joe) == 1 && !c.active() && c.armed_count() == 1);
        scene.last_rate(van, 1.f);
        scene.ride = coupe;
        c.tick(joe);
        CHECK(c.power_sample() == rate);
        c.tick({});
        CHECK(!c.active() && !c.armed_count());
    }
}

void burst_power() {
    auto pedal = [](Controls& c, float throttle, float brake = 0.f, unsigned elapsed = 100) {
        scene.now += elapsed;
        scene.throttle = throttle;
        scene.brake = brake;
        c.tick(joe);
    };
    auto fire = [&](Controls& c) {
        scene = {};
        scene.ride = coupe;
        CHECK(c.apply(13, 4, joe) == 1 && c.active());
        CHECK(c.selected_tune(joe, coupe) == 5);
        CHECK(c.power_sample() == 201 && c.power_multiplier() == 1.f);
        pedal(c, 1.f);
        pedal(c, 0.f);
        CHECK(c.power_sample() == 201 && c.power_multiplier() == 1.f);
        pedal(c, 1.f);
        CHECK(c.power_sample() == 204 && c.power_multiplier() == 5.f);
        CHECK(scene.logs.size() == 1 && scene.logs[0] == "Vice Visor / NOS Burst / 5x engaged");
        scene.last_rate(coupe, 5.f);
    };
    {
        Controls c;
        fire(c);
        Vehicle car{};
        uint32_t saved = 0;
        CHECK(c.capture(joe, car, saved) == 1 && car == coupe && saved == 0x00500000u);
        // A full three seconds of boost followed by six seconds of cooling.
        for (unsigned t = 100; t < 9000; t += 100) {
            pedal(c, 1.f);
            const auto expected = t < 3000 ? 204 - t / 1000 : 210 - (t - 3000) / 1000;
            CHECK(c.power_sample() == expected && c.power_multiplier() == (t < 3000 ? 5.f : 1.f));
        }
        CHECK(scene.logs.size() == 2 && scene.logs[1] == "Vice Visor / NOS Burst / recharging");
        pedal(c, 1.f);
        CHECK(c.power_sample() == 201 && c.power_multiplier() == 1.f);
        // A held pedal at recharge is not the first tap of another burst.
        pedal(c, 0.f);
        pedal(c, 1.f);
        CHECK(c.power_sample() == 201);
        pedal(c, 0.f);
        pedal(c, 1.f);
        CHECK(c.power_sample() == 204);
    }
    for (int stop = 0; stop < 5; ++stop) {
        Controls c;
        fire(c);
        if (stop == 0) pedal(c, 0.f);
        if (stop == 1) pedal(c, 1.f, .5f);
        if (stop == 2) pedal(c, 1.f, 0.f, 251);
        if (stop == 3) pedal(c, std::numeric_limits<float>::quiet_NaN());
        if (stop == 4) pedal(c, 1.f, std::numeric_limits<float>::infinity());
        CHECK(c.power_sample() == 210 && c.power_multiplier() == 1.f);
        scene.last_rate(coupe, 1.f);
        pedal(c, 1.f);
        pedal(c, 0.f);
        pedal(c, 1.f);
        CHECK(c.power_sample() == 210 && c.power_multiplier() == 1.f);
    }
    for (unsigned choice : {0u, 1u, 2u, 3u, 5u, 6u}) {
        Controls c;
        fire(c);
        constexpr unsigned samples[] = {1, 2, 5, 200, 0, 7, 10};
        CHECK(c.apply(13, choice, joe) == 1 && c.power_sample() == samples[choice]);
        CHECK(c.apply(13, 4, joe) == 1 && c.power_sample() == 201 && c.power_multiplier() == 1.f);
    }
    for (int transition = 0; transition < 4; ++transition) {
        Controls c;
        fire(c);
        if (transition == 0) scene.ride = van; // Same ID, new generation.
        if (transition == 1) scene.driver = other;
        if (transition == 2) scene.deleted = coupe;
        if (transition == 3) scene.driver = scene.player = other;
        c.tick(scene.player);
        CHECK(!c.active() && c.power_sample() == 1);
        if (transition < 2) scene.last_rate(coupe, 1.f);
        else CHECK(c.armed_count() == 0);
        scene.deleted = {};
        scene.ride = coupe;
        scene.player = scene.driver = joe;
        pedal(c, 1.f);
        CHECK(c.power_multiplier() == 1.f && c.power_sample() == (transition < 2 ? 201u : 1u));
    }
}

void smooth_power() {
    Controls c;
    scene = {};
    scene.ride = coupe;
    CHECK(c.apply(13, 3, joe) == 1 && c.active() && c.power_sample() == 200);
    scene.last_rate(coupe, 2.f);
    float previous = 2.f;
    for (int i = 0; i <= 300; ++i) {
        scene.speed = i / 10.f;
        c.tick(joe);
        const float rate = c.power_multiplier();
        CHECK(rate <= previous && rate >= 1.f && previous - rate < .011f);
        if (i <= 100) CHECK(rate == 2.f && c.power_sample() == 200);
        if (i == 175) CHECK(rate == 1.5f && c.power_sample() == 150);
        if (i >= 250) CHECK(rate == 1.f && c.power_sample() == 100);
        previous = rate;
    }
    const auto before = scene.rates.size();
    c.tick(joe);
    CHECK(c.active() && scene.rates.size() == before);
    Vehicle v{};
    uint32_t style = 0;
    CHECK(c.capture(joe, v, style) == 1 && style == 0x00400000u);
    scene.speed = 17.5f;
    c.tick(joe);
    scene.last_rate(coupe, 1.5f);
    for (auto bad : {-1.f, std::numeric_limits<float>::quiet_NaN(), std::numeric_limits<float>::infinity()}) {
        scene.speed = bad;
        c.tick(joe);
        CHECK(c.power_sample() == 100);
        scene.last_rate(coupe, 1.f);
    }
    scene.ride = van;
    c.tick(joe);
    CHECK(c.power_sample() == 1 && !c.active());
    scene.speed = 5.f;
    scene.ride = coupe;
    c.tick(joe);
    CHECK(c.active() && c.power_sample() == 200);
    CHECK(c.apply(13, 2, joe) == 1 && c.power_sample() == 5);
    CHECK(c.apply(13, 0, joe) == 1 && c.power_sample() == 1 && !c.armed_count());
    scene.ride = {};
    CHECK(c.restore(joe, coupe, style) == Fit::Accepted && !c.active() && c.armed_count() == 1);
    scene.ride = coupe;
    scene.driver = other;
    c.tick(joe);
    CHECK(!c.active() && c.power_sample() == 1);
    scene.driver = joe;
    c.tick(joe);
    CHECK(c.power_sample() == 200);
    c.tick({});
    CHECK(!c.active() && !c.armed_count() && c.power_sample() == 1);
}

void parked_power() {
    scene = {};
    Controls c;
    scene.parked = coupe;
    CHECK(c.restore(joe, coupe, 0x003E7001u) == Fit::Accepted);
    CHECK(scene.parts.size() == 2 && scene.ride == Vehicle{});
    CHECK(!c.active() && c.armed_count() == 1 && c.power_multiplier() == 1);
    c.tick(joe);
    scene.ride = van; // Same ID, different generation.
    c.tick(joe);
    scene.ride = coupe;
    scene.driver = other;
    c.tick(joe);
    CHECK(scene.rates.empty() && !c.active());
    scene.driver = joe;
    c.tick(joe);
    CHECK(c.active() && c.power_multiplier() == 5 && c.armed_count() == 1);
    scene.last_rate(coupe, 5.f);
    scene.ride = {};
    c.tick(joe);
    CHECK(!c.active() && c.power_multiplier() == 1 && c.armed_count() == 1);
    scene.last_rate(coupe, 1.f);
    // Movement on foot is separate. Entering the same car restores power.
    CHECK(c.apply(30, 1, joe) == 1 && c.power_multiplier() == 1);
    scene.ride = coupe;
    c.tick(joe);
    scene.last_rate(coupe, 5.f);
    CHECK(c.apply(13, 1, joe) == 1 && c.power_multiplier() == 2 && c.armed_count() == 1);
    scene.ride = {};
    c.tick(joe);
    scene.ride = coupe;
    c.tick(joe);
    scene.last_rate(coupe, 2.f);
    Vehicle car{};
    uint32_t style = 0;
    CHECK(c.capture(joe, car, style) == 1 && style == 0x00207001u);
    CHECK(c.apply(13, 0, joe) == 1 && !c.active() && !c.armed_count());
    scene.last_rate(coupe, 1.f);
    const auto before = scene.rates.size();
    scene.ride = {};
    c.tick(joe);
    scene.ride = coupe;
    c.tick(joe);
    CHECK(scene.rates.size() == before);
    CHECK(c.capture(joe, car, style) == 1 && style == 0x00007001u);
    // A parked Normal preset also cancels any pending boost for that ride.
    scene.ride = {};
    CHECK(c.restore(joe, coupe, 0x00300000u) == Fit::Accepted && c.armed_count() == 1);
    CHECK(c.restore(joe, coupe, 0x00100000u) == Fit::Accepted && !c.armed_count());
    scene.ride = coupe;
    c.tick(joe);
    CHECK(!c.active() && scene.rates.size() == before);
}

void bound_power_to_live_rides() {
    scene = {};
    Controls c;
    for (unsigned i = 1; i <= 13; ++i) {
        CHECK(c.restore(joe, Vehicle{2, i}, 0x00300000u) == Fit::Accepted);
        CHECK(c.armed_count() == (i < 12 ? i : 12));
    }
    scene.ride = coupe; // Oldest of 13 evicted.
    c.tick(joe);
    CHECK(!c.active() && scene.rates.empty());
    scene.ride = van;
    c.tick(joe);
    scene.last_rate(van, 5.f);
    scene.ride = {2, 13};
    c.tick(joe);
    CHECK(scene.rates.size() == 3 && scene.rates[1].target == van && scene.rates[1].multiplier == 1.f);
    scene.last_rate(scene.ride, 5.f);
    const auto before = scene.rates.size();
    scene.deleted = scene.ride;
    c.tick(joe);
    CHECK(c.armed_count() == 11 && !c.active() && scene.rates.size() == before);
    scene.ride = {};
    scene.deleted = van;
    for (unsigned i = 0; i < 12; ++i) c.tick(joe);
    CHECK(c.armed_count() == 10);
    scene.deleted = {};
    scene.ride = van;
    c.tick(joe);
    CHECK(!c.active() && scene.rates.size() == before);
    for (Ped next : {other, Ped{}}) {
        CHECK(c.apply(13, 2, joe) == 1 && c.active());
        const int calls = scene.calls;
        c.tick(next);
        c.tick(joe);
        CHECK(!c.armed_count() && !c.active() && scene.calls == calls);
    }
    CHECK(c.apply(13, 2, joe) == 1);
    scene.is_vehicle = false;
    c.tick(joe);
    CHECK(!c.active() && !c.armed_count());

    // Additional parked builds must not evict the actively driven vehicle.
    scene = {};
    scene.ride = coupe;
    CHECK(c.apply(13, 1, joe) == 1);
    for (unsigned i = 2; i <= 13; ++i)
        CHECK(c.restore(joe, Vehicle{2, i}, 0x00300000u) == Fit::Accepted);
    c.tick(joe);
    CHECK(c.armed_count() == 12 && c.power_multiplier() == 2);
    scene.last_rate(coupe, 2.f);
    scene.ride = van;
    c.tick(joe);
    CHECK(!c.active()); // Oldest parked vehicle was evicted.
    scene.last_rate(coupe, 1.f);
}
void service_and_parts() {
    scene = {};
    scene.ride = coupe;
    Controls c;
    CHECK(c.apply(10, 0, joe) == 1 && scene.fixed && !scene.washed);
    CHECK(scene.body == 1000 && scene.engine == 1000 && scene.tank == 1000);
    CHECK(c.apply(11, 0, joe) == 1 && scene.washed);
    CHECK(c.apply(14, 1, joe) == 1 && scene.lights == 3);
    CHECK(c.apply(14, 0, joe) == 1 && scene.lights == 0);
    CHECK(c.apply(12, 0, joe) == 1 && scene.part == 0x1E999670u);
    CHECK(c.apply(12, 7, joe) == 1 && scene.part == 0xC2526BAEu);
    CHECK(c.apply(12, 8, joe) == 1 && scene.part == 0xBFA83E59u);
    CHECK(c.apply(19, 8, joe) == 1 && scene.part == 0x1B03E709u);
    CHECK(c.apply(15, 0, joe) == 1 && scene.part == 0x65F5E3D7u);
    CHECK(c.apply(15, 5, joe) == 1 && scene.part == 0x9DF037C6u);
    scene.allow_parts = false;
    CHECK(c.apply(12, 1, joe) == 2 && c.apply(15, 1, joe) == 2);
    CHECK(!c.active());
}

uint32_t weather_bridge(uint32_t request) {
    if (request == 255) return scene.atmosphere;
    CHECK(request == 0 || (request >= 5 && request <= 7));
    scene.pulses.push_back(request);
    // Same ownership rule as rain.rs. An explicit Off setting never grants
    // the optional rain lease, even if a wet sky is otherwise available.
    scene.rain_boost = scene.atmosphere == 1 ? request : 0;
    return scene.atmosphere;
}

void weather_steps(Controls& c, unsigned steps, bool advance_story = true) {
    for (unsigned i = 0; i < steps; ++i) {
        scene.now += 100;
        if (advance_story) scene.game_ms += 100;
        c.tick(joe);
    }
}

void world_and_appearance() {
    scene = {};
    Controls c;
    c.bind_weather(weather_bridge);
    for (int h = 0; h < 24; ++h) CHECK(c.apply(20, h, joe) == 1 && scene.hour == h);
    // Max uses the same loaded sky as Thunderstorm. Wind and lightning
    // are independent effects, never a different or invented type hash.
    constexpr Hash weather[] = {0x614A1F91u, 0xCF3A0F21u, 0xE606165Bu,
                                0xD61BDE01u, 0xC989B7CAu, 0xFA4D667Fu, 0xFA4D667Fu};
    unsigned index = 0;
    for (Hash key : weather) {
        const unsigned reads = scene.weather_reads;
        CHECK(c.apply(21, ++index, joe) == 1);
        CHECK(scene.weather == key && scene.next_weather == key && scene.persist);
        CHECK(scene.weather_reads >= reads + 2);
        CHECK(scene.wind == (index == 7 ? 12.f : -1.f) && !scene.bolts);
    }
    CHECK(c.apply(21, 0, joe) == 1);
    CHECK(scene.weather == initial_sky && scene.next_weather == initial_sky);
    CHECK(!scene.persist && scene.weather_clears && scene.wind == -1.f && !scene.rain_boost);
    index = 0;
    for (unsigned mask : {7u, 1u, 2u, 4u}) {
        scene.cleaned = 0;
        CHECK(c.apply(31, index++, joe) == 1 && scene.cleaned == mask);
    }
    CHECK(!c.active());
}

void photo_clock() {
    auto setup = [](Controls& c) {
        scene = {};
        scene.hour = 18;
        scene.minute = 43;
        scene.second = 12;
        c.bind_weather(weather_bridge);
    };
    auto step = [](Controls& c) {
        scene.now += 200;
        scene.second += 2;
        c.tick(scene.player);
    };
    Controls c;
    constexpr uint32_t request = 0xF0011234u;
    uint32_t pending = 0, done = 0;
    int result = 0;
    auto begin = [&] {
        CHECK(!pending && c.apply(67, 1, joe) == visor::PhotoClock::arming && !scene.waits);
        pending = request;
        done = 0;
        result = 0;
    };
    auto finish = [&](int expected) {
        CHECK(c.complete_photo_clock(scene.player, pending, done, result));
        CHECK(!pending && done == request && result == expected && !scene.waits);
        done = 0;
        CHECK(!c.complete_photo_clock(scene.player, pending, done, result) && !done);
    };
    auto arm = [&] {
        begin();
        scene.now += 200;
        scene.second += 2;
        finish(1);
    };
    scene = {};
    CHECK(c.apply(67, 1, joe) == 2 && !scene.waits && !scene.time_writes);
    CHECK(c.apply(67, 2, joe) == 2 && c.apply(67, 0, joe) == 1);
    setup(c);
    CHECK(c.apply(67, 2, joe) == 91 && !scene.waits && !scene.time_writes);
    begin();
    for (int frame = 1; frame < 10; ++frame) {
        scene.now += 20;
        if (frame == 5) ++scene.second;
        CHECK(!c.complete_photo_clock(joe, pending, done, result));
        CHECK(pending == request && !done && !result);
        c.tick(joe);
        CHECK(c.apply(67, 2, joe) == 91 && !scene.waits && !scene.time_writes);
    }
    scene.now += 20;
    ++scene.second;
    finish(1);
    CHECK(c.apply(67, 2, joe) == 92 && !scene.time_writes && !c.active());
    step(c);
    CHECK(scene.hour == 18 && scene.minute == 43 && scene.second == 14 && scene.time_writes == 1);
    CHECK(c.apply(67, 2, joe) == 92 && scene.time_writes == 1 && !scene.paused);
    CHECK(c.apply(67, 0, joe) == 1 && c.apply(67, 2, joe) == 91);
    step(c);
    CHECK(scene.second == 16 && scene.time_writes == 1 && scene.pulses.empty());
    scene.atmosphere = 3; // Rain Fix explicitly off is still free roam.
    arm();
    CHECK(c.apply(20, 24, joe) == 5 && c.apply(67, 2, joe) == 92);
    CHECK(c.apply(20, 7, joe) == 1 && scene.hour == 7 && !scene.minute && !scene.second);
    step(c);
    CHECK(scene.second == 2 && c.apply(67, 2, joe) == 91 && scene.time_writes == 2);

    for (auto key : {0xE140157F368C1995ull, 0x04D21127C5AD3A60ull, 0x3D4E6E6637D30DF7ull,
                     0x47DC2440B1E9DDCEull, 0x9D4A0F7F49EFE541ull, 0x9AFE13AD1B3472EDull,
                     0x5729033625EDA6F2ull, 0x6F9A64F38E2B40A7ull, 0xAD6886E212DF34E0ull,
                     0xB7CB1BED799F158Eull, 0x0430B50DC8065BD9ull, 0x6471F11FF69D8A77ull}) {
        setup(c);
        scene.missing_native = key;
        CHECK(c.apply(67, 1, joe) == 2 && !scene.waits && !scene.time_writes);
    }
    setup(c);
    scene.paused = true;
    CHECK(c.apply(67, 1, joe) == 93 && c.apply(67, 2, joe) == 93);
    CHECK(c.apply(67, 0, joe) == 1 && scene.paused && !scene.waits && !scene.time_writes);
    scene.paused = false;
    scene.atmosphere = 0;
    CHECK(c.apply(67, 1, joe) == 2);
    scene.atmosphere = 2;
    CHECK(c.apply(67, 1, joe) == 71 && !scene.waits);
    scene.atmosphere = 1;
    scene.cutscene = true;
    CHECK(c.apply(67, 1, joe) == 71 && !scene.waits);
    scene.cutscene = false;
    scene.minute = 60;
    CHECK(c.apply(67, 1, joe) == 94 && !scene.waits && !scene.time_writes);
    scene.minute = 43;
    scene.ms_per_minute = 0;
    CHECK(c.apply(67, 1, joe) == 94 && !scene.waits && !scene.time_writes);
    scene.ms_per_minute = 5000;
    begin();
    scene.now += 200;
    finish(94); // Never claim a stopped clock.
    CHECK(c.apply(67, 2, joe) == 91 && !scene.time_writes);

    // Reject a transient scene or pause even before the second sample.
    for (int failure : {2, 71, 93}) {
        setup(c);
        begin();
        scene.now += 20;
        if (failure == 2) scene.atmosphere = 0;
        if (failure == 71) scene.cutscene = true;
        if (failure == 93) scene.paused = true;
        finish(failure);
        scene.atmosphere = 1;
        scene.cutscene = scene.paused = false;
        step(c);
        CHECK(c.apply(67, 2, joe) == 91 && !scene.time_writes);
    }
    setup(c);
    begin();
    CHECK(c.apply(67, 0, joe) == 1);
    step(c);
    finish(94);
    CHECK(c.apply(67, 2, joe) == 91 && !scene.time_writes);
    begin();
    CHECK(c.apply(20, 7, joe) == 1);
    step(c);
    finish(94);
    CHECK(c.apply(67, 2, joe) == 91 && scene.hour == 7 && scene.time_writes == 1);
    begin();
    c.cancel_photo_clock(); // Superseded request has no recipient.
    pending = 0;
    step(c);
    CHECK(!c.complete_photo_clock(joe, pending, done, result) && !done);
    CHECK(c.apply(67, 2, joe) == 91 && scene.time_writes == 1);

    struct Fault { int code; void (*interrupt)(); };
    const Fault faults[] = {
        {71, []{ scene.atmosphere = 2; }}, {2, []{ scene.atmosphere = 0; }},
        {71, []{ scene.player = other; }}, {71, []{ scene.player = {}; }},
        {71, []{ scene.gameplay = false; }}, {71, []{ scene.faded = true; }},
        {71, []{ scene.loading = true; }}, {71, []{ scene.switching = true; }},
        {71, []{ scene.cutscene = true; }}, {93, []{ scene.paused = true; }},
        {94, []{ scene.hour++; }}, {94, []{ scene.second = 5; }}, {94, []{ scene.minute = 60; }},
        {94, []{ scene.ms_per_minute = 6000; }}, {94, []{ scene.now += 1100; }},
        {2, []{ scene.missing_native = 0x04D21127C5AD3A60ull; }}
    };
    for (const auto& fault : faults) {
        setup(c);
        begin();
        scene.now += 200;
        scene.second += 2;
        fault.interrupt();
        finish(fault.code);
        CHECK(!scene.time_writes);
        setup(c);
        arm();
        fault.interrupt();
        step(c);
        CHECK(!scene.time_writes);
        // Return to clean free roam without rebinding or arming again.
        // An interrupted hold must not reappear when play resumes.
        const auto now = scene.now;
        scene = {};
        scene.now = now;
        scene.hour = 18; scene.minute = 43; scene.second = 14;
        CHECK(c.apply(67, 2, joe) == 91);
        step(c);
        CHECK(c.apply(67, 2, joe) == 91 && !scene.time_writes);
    }
    setup(c);
    arm();
    scene.reject_time = true;
    step(c);
    step(c);
    CHECK(c.apply(67, 2, joe) == 91 && scene.time_writes == 1);
    setup(c);
    scene.hour = 23; scene.minute = 59; scene.second = 57;
    arm();
    scene.hour = scene.minute = scene.second = 0;
    scene.now += 200;
    c.tick(joe);
    CHECK(!scene.time_writes && c.apply(67, 2, joe) == 91);
    setup(c);
    arm();
    for (int i = 1; i < 3000; ++i) step(c);
    CHECK(scene.time_writes == 2999 && c.apply(67, 2, joe) == 92);
    step(c); // Exactly ten minutes after confirmation.
    CHECK(scene.time_writes == 2999 && c.apply(67, 2, joe) == 91 && !scene.paused);
}

void weather_guardrails() {
    scene = {};
    Controls unbound;
    CHECK(unbound.apply(21, 7, joe) == 5 && !scene.weather_writes);
    for (const auto missing : {0x01F6A4A5A6E8B0E5ull, 0xECE1B51627A201A3ull,
            0x09D5557CAEFDE2C9ull, 0x4358CD16B414BD51ull,
            0x23FB56602FF3D27Dull, 0xAEF05F7FC9624A4Dull,
            0x582C0998B0981713ull, 0xB7CB1BED799F158Eull, 0x0430B50DC8065BD9ull}) {
        scene = {};
        scene.missing_native = missing;
        Controls c;
        c.bind_weather(weather_bridge);
        CHECK(c.apply(21, 7, joe) == 5);
        CHECK(!scene.weather_writes && !scene.rain_boost && scene.wind == -1.f && !scene.bolts);
    }
    for (int mismatch = 0; mismatch < 3; ++mismatch) {
        scene = {};
        scene.reject_weather = mismatch == 0;
        scene.keep_previous = mismatch == 1;
        scene.keep_next = mismatch == 2;
        Controls c;
        c.bind_weather(weather_bridge);
        CHECK(c.apply(21, 7, joe) == 72);
        weather_steps(c, 35);
        CHECK(!scene.rain_boost && scene.wind == -1.f && !scene.bolts);
        // A partial match is not ownership. No follow-up write, release
        // or attempt to rewind the game's in-progress transition.
        CHECK(scene.weather_writes == 1 && !scene.weather_clears);
        CHECK(scene.weather == (scene.keep_next ? 0xFA4D667Fu : initial_sky));
        CHECK(scene.next_weather == (scene.keep_previous ? 0xFA4D667Fu : initial_sky));
    }
    scene = {};
    Controls c;
    c.bind_weather(weather_bridge);
    scene.atmosphere = 0;
    CHECK(c.apply(21, 7, joe) == 5);
    scene.atmosphere = 2;
    for (unsigned i = 1; i <= 7; ++i) CHECK(c.apply(21, i, joe) == 71);
    CHECK(!scene.weather_writes && !scene.bolts);
    CHECK(c.apply(21, 0, joe) == 1);
    scene.atmosphere = 3;
    scene.missing_native = 0x3ECFDDB46CE4A0B3ull; // optional rain meter
    CHECK(c.apply(21, 6, joe) == 1);
    weather_steps(c, 25);
    CHECK(scene.weather == 0xFA4D667Fu && !scene.bolts && !scene.rain_boost);
    CHECK(c.apply(21, 0, joe) == 1 && scene.weather == initial_sky);
}

void max_thunderstorm() {
    scene = {};
    scene.now = scene.game_ms = 1000;
    Controls c;
    c.bind_weather(weather_bridge);
    CHECK(c.apply(21, 5, joe) == 1);
    weather_steps(c, 30);
    CHECK(scene.rain_boost == 5 && scene.wind == -1.f && !scene.bolts);
    CHECK(c.apply(21, 6, joe) == 1);
    weather_steps(c, 30);
    CHECK(scene.rain_boost == 6 && scene.wind == -1.f && !scene.bolts);
    CHECK(c.apply(21, 7, joe) == 1);
    CHECK(scene.rain_boost == 7 && scene.wind == 12.f);
    const auto heartbeat = scene.pulses.size();
    weather_steps(c, 30, false); // paused story clock, real time still advancing
    CHECK(!scene.bolts);
    weather_steps(c, 22);
    CHECK(!scene.bolts && scene.pulses.size() > heartbeat);
    for (unsigned i = 0; i < 5 && !scene.bolts; ++i) weather_steps(c, 1);
    CHECK(scene.bolts == 1);
    // Re-selecting Max must not restart the shorter first-flash timer.
    CHECK(c.apply(21, 7, joe) == 1);
    weather_steps(c, 89);
    CHECK(scene.bolts == 1);
    CHECK(c.apply(21, 1, joe) == 1); // dry sky must disarm before the next bolt
    CHECK(scene.wind == -1.f && !scene.rain_boost);
    weather_steps(c, 120);
    CHECK(scene.bolts == 1 && scene.weather == 0x614A1F91u);
    CHECK(c.apply(21, 0, joe) == 1 && scene.weather == initial_sky);
    CHECK(!scene.persist && scene.weather_clears && !scene.rain_boost);

    // A legitimate timer wrap produces one bolt. A long stall does not
    // queue missed flashes for the next few ticks.
    scene.game_ms = UINT32_MAX - 1000;
    CHECK(c.apply(21, 7, joe) == 1);
    weather_steps(c, 26);
    CHECK(scene.bolts == 2);
    scene.game_ms += 40000;
    weather_steps(c, 9);
    CHECK(scene.bolts == 3);
    CHECK(c.apply(21, 0, joe) == 1);
    CHECK(scene.wind == -1.f && !scene.rain_boost);
}

void storm_ownership() {
    for (int interruption = 0; interruption < 5; ++interruption) {
        scene = {};
        scene.now = scene.game_ms = 1000;
        Controls c;
        c.bind_weather(weather_bridge);
        CHECK(c.apply(21, 7, joe) == 1);
        weather_steps(c, 12);
        const unsigned writes = scene.weather_writes;
        if (interruption == 0) {
            scene.weather = scene.next_weather = 0xCF3A0F21u; // a different owner took the sky
        } else if (interruption == 1) {
            scene.atmosphere = 2;
        } else if (interruption == 2) {
            scene.gameplay = false;
        } else if (interruption == 3) {
            scene.faded = true;
        } else {
            scene.next_weather = 0xCF3A0F21u; // a transition has only replaced the next sky
        }
        weather_steps(c, 40);
        CHECK(!scene.bolts);
        if (interruption == 0 || interruption == 4) {
            CHECK(scene.next_weather == 0xCF3A0F21u && scene.weather_writes == writes);
            CHECK(!scene.weather_clears);
            CHECK(scene.wind == -1.f && !scene.rain_boost);
            const auto current = scene.weather;
            CHECK(c.apply(21, 0, joe) == 1); // Automatic after ownership was lost
            CHECK(scene.weather == current && scene.next_weather == 0xCF3A0F21u);
            CHECK(!scene.weather_clears && scene.weather_writes == writes);
        }
        if (interruption == 1) CHECK(!scene.rain_boost && scene.wind == -1.f);
    }
}

void walking_and_driving() {
    scene = {};
    Controls c;
    CHECK(c.apply(30, 1, joe) == 1 && c.active());
    scene.last_rate(joe, 1.25f);
    c.tick(joe);
    CHECK(scene.rates.size() == 2);
    scene.last_rate(joe, 1.25f);
    CHECK(c.apply(30, 2, joe) == 1);
    scene.last_rate(joe, 1.5f);
    scene.ride = coupe;
    c.tick(joe);
    CHECK(!c.active() && c.apply(30, 2, joe) == 4);
    scene.last_rate(joe, 1.0f);
    CHECK(c.apply(13, 1, joe) == 1 && c.active());
    scene.last_rate(coupe, 2.0f);
    CHECK(c.apply(13, 2, joe) == 1);
    const auto n = scene.rates.size();
    c.tick(joe);
    CHECK(scene.rates.size() == n + 1);
    scene.last_rate(coupe, 5.0f);
    scene.ride = van;
    c.tick(joe);
    CHECK(!c.active());
    scene.last_rate(coupe, 1.0f);
    CHECK(c.apply(13, 1, joe) == 1);
    scene.driver = other;
    c.tick(joe);
    CHECK(!c.active());
    scene.last_rate(van, 1.0f);
}

void reset_and_transitions() {
    scene = {};
    Controls c;
    CHECK(c.apply(30, 1, joe) == 1 && c.apply(30, 0, joe) == 1 && !c.active());
    scene.last_rate(joe, 1.0f);
    CHECK(c.apply(30, 2, joe) == 1);
    scene.ride = coupe;
    CHECK(c.apply(13, 2, joe) == 1); // Switched mode before tick.
    CHECK(scene.rates.size() == 5 && scene.rates[3].target == joe && scene.rates[3].multiplier == 1);
    scene.last_rate(coupe, 5.0f);
    CHECK(c.apply(13, 0, joe) == 1 && !c.active());
    scene.last_rate(coupe, 1.0f);
    CHECK(c.apply(13, 2, joe) == 1);
    scene.deleted = coupe;
    const auto n = scene.rates.size();
    c.tick(joe);
    CHECK(!c.active() && scene.rates.size() == n);
    scene.ride = {};
    for (Ped next : {Ped{}, other}) {
        CHECK(c.apply(30, 1, joe) == 1);
        const int before = scene.calls;
        c.tick(next);
        c.tick(joe);
        CHECK(!c.active() && scene.calls == before);
    }
}
void scooter_mount_recovery() {
    for (auto mode : {Controls::rocket_street, Controls::rocket_grip, Controls::rocket_on}) {
        Controls c;
        scene = {};
        scene.ride = coupe;
        scene.model = Controls::mobility_scooter;
        CHECK(c.apply(13, mode, joe) == 1);
        const auto armed = c.power_sample();
        scooter_frame(c, 0.f);
        scooter_frame(c, 1.f);
        const auto before = scene.velocity_calls;
        CHECK(before && c.rocket_mount() == coupe);
        scene.can_read_model = false;
        scooter_frame(c, 1.f);
        CHECK(c.rocket_mount() == coupe && !c.rocket_thrust() && scene.velocity_calls == before);
        scene.can_read_model = true;
        for (int i = 0; i < 3; ++i) scooter_frame(c, 1.f);
        const auto pushes = scene.velocity_calls;
        CHECK(pushes > before && c.rocket_thrust() > 0.f);

        scene.parked = coupe;
        scene.ride = {};
        scene.dismount = scene.ragdoll = true;
        scooter_frame(c, 1.f);
        CHECK(!c.active() && !c.rocket_ride().valid() && !c.rocket_thrust());
        CHECK(c.rocket_mount() == coupe);
        CHECK(c.apply(30, 1, joe) == 1); // on-foot speed ends at the next seat
        scene.padded_foot_flag = true;
        scene.ride = van; // same slot, different generation
        scene.dismount = scene.ragdoll = false;
        scooter_frame(c, 1.f);
        CHECK(!c.active() && c.rocket_mount() == coupe);
        scene.ride = coupe;
        scene.driver = other;
        scooter_frame(c, 1.f);
        CHECK(!c.active() && c.rocket_mount() == coupe);
        scene.driver = joe;
        for (int i = 0; i < 4; ++i) scooter_frame(c, 1.f);
        CHECK(c.rocket_ride() == coupe && c.power_sample() == armed);
        CHECK(scene.velocity_calls == pushes && !c.rocket_thrust() && !scene.attitude_calls);
        scooter_frame(c, 0.f);
        scooter_frame(c, 1.f);
        CHECK(scene.velocity_calls > pushes && c.rocket_thrust() > 0.f);
        CHECK(c.apply(13, Controls::rocket_off, joe) == 1);
        scooter_frame(c, 1.f);
        CHECK(!c.active() && !c.rocket_mount().valid());
    }
    for (int i = 0; i < 5; ++i) {
        Controls c;
        scene = {};
        scene.ride = coupe;
        scene.model = Controls::mobility_scooter;
        CHECK(c.apply(13, Controls::rocket_street, joe) == 1);
        switch (i) {
        case 0: scene.ride = {}; scene.deleted = coupe; break;
        case 1: c.tick({}); break;
        case 2: scene.model ^= 1ull << 32; break;
        case 3: CHECK(c.apply(13, Controls::reset_all_power, joe) == 1); break;
        case 4: scene.dead = true; break;
        }
        scooter_frame(c, 1.f);
        CHECK(!c.active() && !c.rocket_mount().valid() && !scene.velocity_calls);
    }
}
} // namespace

int main() {
    scooter_mount_recovery();
    reject_bad_commands();
    garage();
    model_trim();
    street_tires();
    paint_readback();
    factory_wheel_positions();
    nitrous();
    boomazoom();
    scooter_flight();
    scooter_wings();
    scooter_focus();
    scooter_pilot();
    scooter_vertical();
    scooter_road();
    scooter_rough_road();
    scooter_flight_tune_guard();
    scooter_flight_interruption();
    fan_e_activation();
    fan_e_interruptions();
    fan_e_trace();
    scooter_sustained_drive();
    scooter_after_nos();
    scooter_motion();
    scooter_interruptions();
    cvt_gate();
    cvt_safety();
    cvt_restore();
    cvt_lifetime();
    cvt_cornering();
    cvt_extended();
    light_trial_power();
    trial_shift_fill();
    trial_world_push();
    trial_steering();
    trial_curves();
    ultra_trial_power();
    ember_mount_power();
    ember_chain_coasting();
    cvt_burst();
    cvt_variator();
    cvt_trace();
    high_power();
    burst_power();
    smooth_power();
    parked_power();
    bound_power_to_live_rides();
    service_and_parts();
    world_and_appearance();
    photo_clock();
    weather_guardrails();
    max_thunderstorm();
    storm_ownership();
    walking_and_driving();
    reset_and_transitions();
    std::puts("Vice Visor offline controls passed, including weather readback and Max thunderstorm, Boomazoom flight, jet mounts and impact recovery, FAN-E 72V, electric drive vectors, Light and Ultra Bee ride curves, Bike CVT, stacked power, steering and extended assist, Boomazoom drive and NOS, Nitrous, 7x and 10x, Burst, street tires, Smooth power, paint readback, body kits and parked power.");
}
