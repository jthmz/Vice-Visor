// C++17, no game or SDK. scenes_test.cpp covers guests::ready itself.
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <initializer_list>
#include <limits>

#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%d: %s\n", __LINE__, #x); std::abort(); } } while (false)

namespace {
constexpr int FALSE = 0;
struct Request { uint32_t id, op; uint64_t value; uint32_t flags, reserved; };
struct Ped {
    uint64_t index = 0, generation = 0;
    bool valid() const { return index || generation; }
    bool operator!=(Ped p) const { return index != p.index || generation != p.generation; }
};
constexpr Ped lead{0x123456789abcdef0ull, 0xabcdef0123456789ull};
constexpr Ped replacement{lead.index, lead.generation + 1};
struct World {
    Ped player = lead, vehicle{};
    uint64_t missing = 0;
    bool supported = true, entering = false, refuse = false, changed_after_write = false;
    int state = 1, stars = 3, cap = 6, change_on_read = 0;
    int hp = 175, max_hp = 200;
    float armor = 25.f, max_armor = 100.f;
    int reads = 0, writes = 0, clears = 0, vitals = 0;
} w;

Ped local_player() { return w.player; }
bool nativeExists(uint64_t id) { return w.missing != id; }
void check_actor(Ped p) { CHECK(!(p != lead) && !(p != w.player)); }
namespace guests {
bool gameplay_supported() { return w.supported; }
int ready(Ped p) { return !p.valid() || p != local_player() ? 7 : w.state; }
}
namespace PLAYER {
int GET_PLAYER_WANTED_LEVEL(Ped p) {
    check_actor(p);
    if (++w.reads == w.change_on_read) w.player = replacement;
    return w.stars;
}
void VI_RAISE_PLAYER_WANTED_LEVEL(Ped p, int level) {
    check_actor(p);
    CHECK(level >= 1 && level <= 6);
    ++w.writes;
    if (!w.refuse) w.stars = level < w.cap ? level : w.cap;
    if (w.changed_after_write) w.player = replacement;
}
void CLEAR_PLAYER_WANTED_LEVEL(Ped p) {
    check_actor(p);
    ++w.clears;
    if (!w.refuse) w.stars = 0;
}
}
namespace PED {
int IS_PED_GETTING_INTO_A_VEHICLE(Ped p) { check_actor(p); return w.entering ? 0x101 : 0x100; }
Ped GET_VEHICLE_PED_IS_USING(Ped p, int option) { check_actor(p); CHECK(!option); return w.vehicle; }
float VI_GET_PED_VITAL_MAX(Ped p, int n) { check_actor(p); CHECK(n == 1); return w.max_armor; }
float VI_GET_PED_VITAL(Ped p, int n) {
    check_actor(p);
    CHECK(n == 1 && w.max_armor > 0.f);
    ++w.vitals;
    return w.armor;
}
}
namespace ENTITY {
int GET_ENTITY_HEALTH(Ped p) { check_actor(p); return w.hp; }
int GET_ENTITY_MAX_HEALTH(Ped p, int option) { check_actor(p); CHECK(!option); return w.max_hp; }
}
#include "../spotlight.hpp"

int run(uint64_t value, uint32_t op = 65) { return spotlight::apply({1, op, value, 0, 0}, lead); }

void guards() {
    w = {};
    CHECK(run(8) == 5 && run(1ull << 32) == 5 && run(1, 66) == 5 && run(0, 64) == 5);
    CHECK(spotlight::apply({0, 65, 0, 0, 0}, lead) == 5);
    CHECK(spotlight::apply({1, 66, 0, 1, 0}, lead) == 5);
    CHECK(spotlight::apply({1, 65, 0, 0, 1}, lead) == 5);
    CHECK(spotlight::apply({1, 65, 0, 0, 0}, replacement) == 7);
    w.supported = false;
    CHECK(run(0) == 2 && run(0, 66) == 2);
    w.supported = true;
    w.state = 7;
    CHECK(run(1) == 7 && run(0, 66) == 7);
    w.state = 4;
    CHECK(run(0) == 7);
    w.vehicle = {9, 1};
    w.entering = true;
    CHECK(run(6) == 7);
    w.entering = false;
    w.missing = 0xE5D157829F6B52FEull;
    CHECK(run(0) == 2);
    w.missing = 0xF6740262543ACD06ull;
    CHECK(run(6) == 2 && run(0, 66) == 2);
    CHECK(!w.reads && !w.writes && !w.clears);
    w.missing = 0;
    CHECK(run(7) == 103 && run(0, 66) == 0x01031958);
}

void wanted_level() {
    w = {};
    w.missing = 0x6D738559B1B46693ull;
    CHECK(run(0) == 2 && run(7) == 103);
    w.missing = 0x88C97E5E37D82C5Full;
    CHECK(run(2) == 2 && run(7) == 103);
    CHECK(!w.writes && !w.clears);
    w.missing = 0;
    for (int n = 1; n <= 6; ++n) {
        CHECK(run(n) == 100 + n && run(7) == 100 + n && run(n) == 100 + n);
        CHECK(w.writes == n && !w.clears);
    }
    w.refuse = true;
    CHECK(run(1) == 107 && w.stars == 6 && w.writes == 7 && !w.clears);
    CHECK(run(0) == 107 && w.clears == 1);
    w.refuse = false;
    CHECK(run(0) == 100 && run(7) == 100 && w.clears == 2);
    w.cap = 4;
    CHECK(run(6) == 107 && run(7) == 104 && w.writes == 8 && w.clears == 2);
    w = {};
    w.change_on_read = 1;
    CHECK(run(0) == 7 && !w.clears);
    w = {};
    w.changed_after_write = true;
    CHECK(run(5) == 107 && w.writes == 1 && w.reads == 1);
    w = {};
    w.change_on_read = 2;
    CHECK(run(0) == 107 && w.clears == 1);
}

void snapshot() {
    w = {};
    CHECK(run(0, 66) == 0x01031958); // 3 stars, 25% armor, 87.5% rounds up
    w.stars = 6;
    w.armor = 0.f;
    CHECK(run(0, 66) == 0x01060058);
    w.hp = 225;
    w.max_armor = 0.f;
    w.missing = 0x8A0D044446E8FB87ull;
    CHECK(run(0, 66) == 0x0106ff64 && w.vitals == 2);
    w.max_armor = 100.f;
    for (auto key : {0x158C3F087DC97878ull, 0x92E8F3C3EA28A89Full, 0x9B2B5774602469A3ull, 0x8A0D044446E8FB87ull}) {
        w.missing = key;
        CHECK(run(0, 66) == 2 && run(7) == 106);
    }
    w.missing = 0;
    for (auto bad : {-1.f, std::numeric_limits<float>::infinity(), std::numeric_limits<float>::quiet_NaN()}) {
        w.max_armor = bad;
        CHECK(run(0, 66) == 107);
        w.max_armor = 100.f;
        w.armor = bad;
        CHECK(run(0, 66) == 107);
    }
    w.max_hp = 0;
    CHECK(run(0, 66) == 107);
    for (int bad : {-1, 7}) {
        w.stars = bad;
        CHECK(run(0, 66) == 107 && run(7) == 107 && run(3) == 107);
    }
    CHECK(!w.clears && !w.writes);
}
} // namespace

int main() {
    guards();
    wanted_level();
    snapshot();
    std::puts("Vice Visor wanted levels and player snapshot passed.");
}
