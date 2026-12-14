// Offline C++17 check. This translation unit needs no SDK, game or DLL.
// Example: c++ -std=c++17 controls_test.cpp -o controls_test && ./controls_test
#include <cstdint>
#include <cstdio>
#include <cstdlib>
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

namespace fake {
constexpr Ped joe{1, 1}, other{1, 2};
constexpr Vehicle coupe{2, 1}, van{2, 2};
struct Rate { Entity target; float multiplier; };
struct Scene {
    Ped player = joe, driver = joe;
    Vehicle ride{}, parked{}, deleted{};
    bool is_vehicle = true, allow_parts = true;
    int calls = 0, hour = -1, lights = -1;
    bool fixed = false, washed = false;
    float body = 0, engine = 0, tank = 0;
    unsigned cleaned = 0;
    int count = 0;
    uint32_t part = 0;
    uint64_t model = 0;
    bool can_read_model = true;
    bool can_read_slots = true, can_read_rgb = true;
    int part_reads = 0, rgb_reads = 0;
    std::vector<uint32_t> installed;
    std::vector<std::string> logs;
    Hash weather = 0;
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

namespace ENTITY {
int DOES_ENTITY_EXIST(Entity e) { ++scene.calls; return e.valid() && e != scene.deleted; }
int IS_ENTITY_A_VEHICLE(Entity e) { ++scene.calls; return scene.is_vehicle && e.valid() && e != scene.deleted; }
}
namespace PED {
Vehicle GET_VEHICLE_PED_IS_USING(Ped p, bool last) {
    scene.check_player(p); CHECK(!last); return scene.ride;
}
bool IS_PED_ON_FOOT(Ped p) { scene.check_player(p); return !scene.ride.valid(); }
void SET_PED_MOVE_RATE_OVERRIDE(Ped p, float rate) {
    scene.check_player(p); scene.rates.push_back({p, rate});
}
void CLEAR_PED_ENV_DIRT(Ped p) { scene.check_player(p); scene.cleaned |= 1; }
void CLEAR_PED_WETNESS(Ped p) { scene.check_player(p); scene.cleaned |= 2; }
void CLEAR_PED_BLOOD_DAMAGE(Ped p) { scene.check_player(p); scene.cleaned |= 4; }
}
namespace VEHICLE {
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
void SET_VEHICLE_LIGHTS(Vehicle v, int state) { scene.check_car(v); scene.lights = state; }
void SET_VEHICLE_CHEAT_POWER_INCREASE(Vehicle v, float rate) {
    // Returning the previous car to normal after exiting is allowed.
    if (rate == 1.0f) { ++scene.calls; CHECK(v.valid() && v != scene.deleted); }
    else scene.check_car(v);
    scene.rates.push_back({v, rate});
}
}
bool addVehiclePart(Vehicle v, uint32_t id) {
    if (v == scene.parked) CHECK(v.valid() && v != scene.deleted);
    else scene.check_car(v);
    CHECK(id != 0);
    scene.parts.push_back(id);
    scene.part = id;
    return scene.allow_parts;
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
    if (hash == 0xAC7E989CA0303B7Aull) return scene.can_read_slots;
    if (hash == 0xCC9674C536710C5Cull) return scene.can_read_rgb;
    CHECK(hash == 0x6DEF2C9A2589560Cull);
    return scene.can_read_model;
}
namespace vh {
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
namespace CLOCK {
void SET_CLOCK_TIME(int hour, int minute, int second, bool flag) {
    ++scene.calls; CHECK(minute == 0 && second == 0 && !flag); scene.hour = hour;
}
}
namespace MISC {
void CLEAR_WEATHER_TYPE_PERSIST() { ++scene.calls; scene.weather = 0; }
void SET_WEATHER_TYPE(Hash key, bool a, bool b, bool c, float duration, bool d, bool e) {
    ++scene.calls; CHECK(a && !b && c && duration == 0 && !d && !e); scene.weather = key;
}
}

#include "../controls.hpp"

namespace {
using namespace fake;
using visor::Controls;

void reject_bad_commands() {
    scene = {};
    Controls c;
    CHECK(!c.active() && c.apply(20, 7, Ped{}) == 2);
    CHECK(c.apply(999, 0, joe) == 2);
    constexpr struct { uint32_t op, count; } cases[] = {
        {10, 1}, {11, 1}, {12, 9}, {13, 3}, {14, 2}, {15, 6}, {16, 4}, {17, 8}, {18, 14}, {19, 9},
        {20, 24}, {21, 7}, {30, 3}, {31, 4}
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
    CHECK(!c.restore(joe, coupe, 0xFFFFFFFFu));
    for (int i = 0; i < 8; ++i) {
        CHECK(!Controls::valid_style((Controls::sizes[i]+1) << (4*i)));
        CHECK(c.apply(Controls::ops[i], Controls::sizes[i]-1, joe) == (i == 4 ? 5 : 1));
    }
    scene.count = 1;
    CHECK(c.capture(joe, car, style) == 1 && car == coupe && style == 0x92308469u);
    CHECK(c.restore(joe, car, style));
    CHECK(scene.lights == 3 && scene.part == 0x1B03E709 && !scene.washed);
    scene.last_rate(coupe, 5.f);
    scene.count = 513;
    CHECK(c.capture(joe, car, style) == 10);
    scene.count = -1;
    CHECK(c.capture(joe, car, style) == 10);
    scene.count = 1;
    scene.ride = van;
    scene.part = 0xCCB1EBDE;
    CHECK(c.capture(joe, car, style) == 1 && style == 0x300);
    scene.allow_parts = false;
    CHECK(!c.restore(joe, van, 0x300));
    scene.driver = other;
    CHECK(c.restore(joe, van, 0x200000));
    scene.last_rate(coupe, 5.f);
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
    CHECK(!c.restore(joe, coupe, kit) && scene.parts.empty());
    scene.model = elegy;
    scene.can_read_model = false;
    CHECK(!c.restore(joe, coupe, kit) && scene.parts.empty());
    scene.can_read_model = true;
    CHECK(c.restore(joe, coupe, 0x9a307121u));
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
        CHECK(c.restore(joe, coupe, kit));
        CHECK(scene.parts.size() == 6);
        CHECK(scene.parts.front() == (model == 0x502184DCCEADEC47ull ? 0x7EFE43E3u : 0xBFF232EFu));
    }
    scene.allow_parts = false;
    CHECK(!c.restore(joe, coupe, kit));
    CHECK(c.capture(joe, v, style) == 1 && !(style & kit));
}

void paint_readback() {
    constexpr uint64_t elegy = 0xD3A19CECE719C563ull;
    Controls c;
    scene = {};
    scene.parked = coupe;
    scene.model = elegy;
    CHECK(!c.restore(joe, coupe, 1, 40, elegy ^ (1ull << 32)));
    CHECK(scene.parts.empty() && !scene.washed);
    CHECK(c.restore(joe, coupe, 0x98000001u, 41, elegy));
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
    CHECK(c.restore(joe, coupe, 1, 42, elegy));
    c.tick(joe);
    CHECK(scene.logs[4].find("primary multiple") != std::string::npos && scene.rgb_reads == 2);
    scene.allow_parts = false;
    scene.washed = false;
    CHECK(!c.restore(joe, coupe, 1, 43, elegy) && !scene.washed);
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
        CHECK(c.restore(joe, coupe, 1, 44, elegy));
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
        CHECK(Controls::valid_style(legacy) && c.restore(joe, coupe, legacy));
        CHECK(scene.parts.empty());
        scene.part = positions[i];
        scene.count = 1;
        Vehicle car{};
        uint32_t style = 0;
        CHECK(c.capture(joe, car, style) == 1 && style == 0);
    }
    CHECK(!c.restore(joe, coupe, 15u << 16));
    // A saved position plus a rim and paint still applies both safe parts.
    CHECK(c.restore(joe, coupe, 0x000E7001u));
    CHECK(scene.parts.size() == 2 && scene.parts[0] == 0x568675D0u && scene.parts[1] == 0x1E999670u);
    CHECK(c.apply(17, 7, joe) == 1 && scene.parts.back() == 0x7A98FF1Au);
}

void parked_power() {
    scene = {};
    Controls c;
    scene.parked = coupe;
    CHECK(c.restore(joe, coupe, 0x003E7001u));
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
    CHECK(c.restore(joe, coupe, 0x00300000u) && c.armed_count() == 1);
    CHECK(c.restore(joe, coupe, 0x00100000u) && !c.armed_count());
    scene.ride = coupe;
    c.tick(joe);
    CHECK(!c.active() && scene.rates.size() == before);
}

void bound_power_to_live_rides() {
    scene = {};
    Controls c;
    for (unsigned i = 1; i <= 13; ++i) {
        CHECK(c.restore(joe, Vehicle{2, i}, 0x00300000u));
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
        CHECK(c.restore(joe, Vehicle{2, i}, 0x00300000u));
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

void world_and_appearance() {
    scene = {};
    Controls c;
    for (int h = 0; h < 24; ++h) CHECK(c.apply(20, h, joe) == 1 && scene.hour == h);
    // Fixed reference hashes, independent of the plugin's hash implementation.
    constexpr Hash weather[] = {0x614A1F91u, 0xCF3A0F21u, 0xE606165Bu,
                                0xD61BDE01u, 0xC989B7CAu, 0xFA4D667Fu};
    unsigned index = 0;
    for (Hash key : weather) CHECK(c.apply(21, ++index, joe) == 1 && scene.weather == key);
    CHECK(c.apply(21, 0, joe) == 1 && scene.weather == 0);
    index = 0;
    for (unsigned mask : {7u, 1u, 2u, 4u}) {
        scene.cleaned = 0;
        CHECK(c.apply(31, index++, joe) == 1 && scene.cleaned == mask);
    }
    CHECK(!c.active());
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
} // namespace

int main() {
    reject_bad_commands();
    garage();
    model_trim();
    paint_readback();
    factory_wheel_positions();
    parked_power();
    bound_power_to_live_rides();
    service_and_parts();
    world_and_appearance();
    walking_and_driving();
    reset_and_transitions();
    std::puts("Vice Visor offline controls: 11 groups passed, including paint readback, body kits, factory wheel positions and parked power.");
}
