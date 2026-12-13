// Offline C++17 check. This translation unit needs no SDK, game or DLL.
// Example: c++ -std=c++17 controls_test.cpp -o controls_test && ./controls_test
#include <cstdint>
#include <cstdio>
#include <cstdlib>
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
    Vehicle ride{}, deleted{};
    bool is_vehicle = true, allow_parts = true;
    int calls = 0, hour = -1, lights = -1;
    bool fixed = false, washed = false;
    float body = 0, engine = 0, tank = 0;
    unsigned cleaned = 0;
    int count = 0;
    uint32_t part = 0;
    Hash weather = 0;
    std::vector<Rate> rates;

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
bool DOES_ENTITY_EXIST(Entity e) { ++scene.calls; return e.valid() && e != scene.deleted; }
bool IS_ENTITY_A_VEHICLE(Entity e) { ++scene.calls; return scene.is_vehicle && scene.ride == e; }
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
void SET_VEHICLE_DIRT_LEVEL(Vehicle v, float d) { scene.check_car(v); scene.washed = (d == 0); }
void SET_VEHICLE_LIGHTS(Vehicle v, int state) { scene.check_car(v); scene.lights = state; }
void SET_VEHICLE_CHEAT_POWER_INCREASE(Vehicle v, float rate) {
    // Returning the previous car to normal after exiting is allowed.
    if (rate == 1.0f) { ++scene.calls; CHECK(v.valid() && v != scene.deleted); }
    else scene.check_car(v);
    scene.rates.push_back({v, rate});
}
}
bool addVehiclePart(Vehicle v, uint32_t id) {
    scene.check_car(v); scene.part = id; return scene.allow_parts;
}
int getVehicleParts(Vehicle v, uint32_t* out, int cap) {
    scene.check_car(v); CHECK(cap > 0);
    out[0] = scene.part;
    return scene.count;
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
        {10, 1}, {11, 1}, {12, 8}, {13, 3}, {14, 2}, {15, 6}, {16, 4}, {17, 8}, {18, 14}, {19, 8},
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
        CHECK(c.apply(Controls::ops[i], Controls::sizes[i]-1, joe) == 1);
    }
    scene.count = 1;
    CHECK(c.capture(joe, car, style) == 1 && car == coupe && style == 0x823E8468u);
    CHECK(c.restore(joe, car, style));
    CHECK(scene.lights == 3 && scene.part == 0x7A98FF1A);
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
    CHECK(!c.restore(joe, van, 0x200000));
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
    service_and_parts();
    world_and_appearance();
    walking_and_driving();
    reset_and_transitions();
    std::puts("Vice Visor offline controls: 6 groups passed, including Garage and Studio.");
}
