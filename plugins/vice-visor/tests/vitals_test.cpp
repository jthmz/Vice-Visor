// Offline C++17. No SDK, game, player data or third-party DLL required.
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <limits>

#define CHECK(expr) do { if (!(expr)) { \
    std::fprintf(stderr, "vitals_test.cpp line %d: %s\n", __LINE__, #expr); \
    std::exit(EXIT_FAILURE); \
} } while (false)

using BOOL = int;
constexpr BOOL TRUE = 1, FALSE = 0;
struct Entity {
    uint64_t a = 0, b = 0;
    bool valid() const { return a != 0 || b != 0; }
    bool operator==(Entity other) const { return a == other.a && b == other.b; }
    bool operator!=(Entity other) const { return !(*this == other); }
};
using Ped = Entity;
using Any = uint64_t;
struct Vector3 { float x = 0, y = 0, z = 0, w = 0; };

namespace fake {
constexpr Ped first{4, 1}, next{4, 2};
struct Actor {
    bool present = true, dead = false, dying = false, damage = true;
    int health = 70, max_health = 175;
    float armor = 25.f, max_armor = 150.f;
    int damage_writes = 0, health_writes = 0, armor_writes = 0;
    bool refuse = false;
    int writes() const { return damage_writes + health_writes + armor_writes; }
};
struct Scene {
    Ped current = first;
    Actor a, b;
    bool on_foot = true, project = true, shown = true;
    Vector3 position{}, offset{0.f, 3.f, 0.f, 0.f};
    uint32_t time = 0;
    int draws = 0, notices = 0;
    char caption[48]{};
    Actor& actor(Entity p) {
        CHECK(p == first || p == next);
        return p == first ? a : b;
    }
    Actor& live(Entity p) {
        Actor& actor_ref = actor(p);
        CHECK(actor_ref.present);
        return actor_ref;
    }
} scene;
}
using fake::scene;

BOOL nativeExists(uint64_t hash) {
    CHECK(hash == 0x3374F13934AF2850ull);
    return scene.project;
}
void drawRect(float x, float y, float width, float height, uint32_t) {
    CHECK(x >= 0 && y >= 0 && x + width <= 1 && y + height <= 1);
    ++scene.draws;
}
void drawText(const char* label, float x, float y, float size, uint32_t, int align) {
    CHECK(x > 0 && x < 1 && y > 0 && y < 1 && size > 0 && align == 1);
    std::snprintf(scene.caption, sizeof scene.caption, "%s", label);
}
void showNotification(const char*) { ++scene.notices; }
namespace GRAPHICS {
BOOL GET_SCREEN_COORD_FROM_WORLD_COORD(Vector3, Any x, Any y) {
    CHECK(scene.project && x % 16 == 0 && y % 16 == 0);
    *reinterpret_cast<float*>(x) = .5f;
    *reinterpret_cast<float*>(y) = .35f;
    return scene.shown;
}
}
namespace MISC {
int GET_GAME_TIMER() { return static_cast<int>(scene.time); }
}
namespace PLAYER {
Ped PLAYER_PED_ID() { return scene.current; }
}
namespace ENTITY {
Vector3 GET_ENTITY_COORDS(Entity p, BOOL) {
    CHECK(p == scene.current);
    return scene.position;
}
Vector3 GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(Entity p, Vector3 distance) {
    CHECK(p == scene.current && distance.x == 0 && distance.y == 3 && distance.z == 0);
    return scene.offset;
}
BOOL DOES_ENTITY_EXIST(Entity p) { return scene.actor(p).present; }
BOOL IS_ENTITY_DEAD(Entity p) { return scene.live(p).dead; }
BOOL GET_ENTITY_CAN_BE_DAMAGED(Entity p) { return scene.live(p).damage ? TRUE : FALSE; }
void SET_ENTITY_CAN_BE_DAMAGED(Entity p, BOOL allowed) {
    auto& a = scene.live(p);
    CHECK(allowed || scene.current == p);
    ++a.damage_writes;
    if (!a.refuse) a.damage = allowed != FALSE;
}
int GET_ENTITY_HEALTH(Entity p) { return scene.live(p).health; }
int GET_ENTITY_MAX_HEALTH(Entity p, BOOL extra) {
    CHECK(extra == FALSE);
    return scene.live(p).max_health;
}
void SET_ENTITY_HEALTH(Entity p, int amount, Entity source, BOOL x, BOOL y) {
    auto& a = scene.live(p);
    CHECK(p == scene.current && amount == a.max_health && !source.valid() && !x && !y);
    ++a.health_writes;
    if (!a.refuse) a.health = amount;
}
}
namespace PED {
BOOL IS_PED_ON_FOOT(Entity p) { CHECK(p == scene.current); return scene.on_foot; }
BOOL IS_PED_DEAD_OR_DYING(Entity p, BOOL extra) {
    CHECK(extra == FALSE);
    return scene.live(p).dying;
}
float VI_GET_PED_VITAL(Entity p, int i) {
    CHECK(i == 1);
    return scene.live(p).armor;
}
float VI_GET_PED_VITAL_MAX(Entity p, int i) {
    CHECK(i == 1);
    return scene.live(p).max_armor;
}
void VI_SET_PED_VITAL(Entity p, float amount, int i) {
    auto& a = scene.live(p);
    CHECK(i == 1 && p == scene.current && amount == a.max_armor && amount > 0);
    ++a.armor_writes;
    if (!a.refuse) a.armor = amount;
}
}

#include "../vitals.hpp"

int main() {
    using namespace fake;
    visor::Vitals v;
    CHECK(!v.active());
    CHECK(v.apply(32, 0, first) == 1 && scene.a.writes() == 0);
    CHECK(v.apply(32, 1, first) == 1 && v.active() && !scene.a.damage);
    CHECK(v.apply(32, 1, first) == 1);
    v.tick(first);
    CHECK(scene.a.writes() == 1);
    scene.a.damage = true; // game scripts cleared the override
    v.tick(first);
    CHECK(!scene.a.damage && scene.a.writes() == 2);
    CHECK(v.apply(32, 0, first) == 1 && !v.active() && scene.a.damage);
    CHECK(v.apply(32, 0, first) == 1 && scene.a.writes() == 3);

    scene = {};
    scene.a.damage = false; // existing story protection belongs to the game
    CHECK(v.apply(32, 1, first) == 1);
    v.tick(first);
    CHECK(v.apply(32, 0, first) == 1);
    CHECK(!scene.a.damage && scene.a.writes() == 0);

    scene = {};
    CHECK(v.apply(32, 1, first) == 1);
    scene.current = next;
    v.tick(next);
    CHECK(!v.active() && scene.a.damage && scene.b.writes() == 0);
    CHECK(v.apply(32, 1, next) == 1);
    scene.b.present = false;
    v.tick({});
    CHECK(!v.active() && scene.b.damage_writes == 1);
    scene = {};
    CHECK(v.apply(32, 1, first) == 1);
    v.tick({});
    CHECK(!v.active() && scene.a.damage);

    scene = {};
    CHECK(v.apply(31, 0, first) == 5 && v.apply(37, 0, first) == 5);
    CHECK(v.apply(32, 2, first) == 5 && v.apply(34, UINT64_MAX, first) == 5);
    CHECK(v.apply(33, 0, {}) == 7 && v.apply(35, 0, next) == 7);
    scene.a.dying = true;
    CHECK(v.apply(32, 1, first) == 7);
    scene.a.dead = true;
    CHECK(v.apply(35, 0, first) == 7);
    CHECK(scene.a.writes() == 0 && !v.active());

    scene = {};
    CHECK(v.apply(33, 0, first) == 1 && scene.a.health == 175 && scene.a.armor == 25.f);
    CHECK(v.apply(34, 0, first) == 1 && scene.a.armor == 150.f);
    CHECK(v.apply(35, 0, first) == 1 && scene.a.writes() == 2);
    scene.a.health = 60;
    scene.a.armor = 0;
    CHECK(v.apply(35, 0, first) == 1 && scene.a.health == 175 && scene.a.armor == 150.f);
    scene.a.health = 200;
    scene.a.armor = 160;
    CHECK(v.apply(35, 0, first) == 1 && scene.a.health == 200 && scene.a.armor == 160.f);
    CHECK(scene.a.writes() == 4);

    scene = {};
    scene.a.max_armor = 0;
    CHECK(v.apply(34, 0, first) == 14 && scene.a.writes() == 0);
    CHECK(v.apply(35, 0, first) == 15 && scene.a.health == 175 && scene.a.writes() == 1);
    scene.a.max_armor = std::numeric_limits<float>::quiet_NaN();
    CHECK(v.apply(34, 0, first) == 2 && scene.a.armor_writes == 0);
    scene.a.max_health = 0;
    CHECK(v.apply(33, 0, first) == 2 && scene.a.writes() == 1);

    scene = {};
    scene.a.refuse = true;
    CHECK(v.apply(32, 1, first) == 2 && !v.active());
    CHECK(v.apply(33, 0, first) == 2);
    CHECK(v.apply(34, 0, first) == 2);
    CHECK(scene.a.damage && scene.a.health == 70 && scene.a.armor == 25.f);

    scene = {};
    scene.on_foot = false;
    CHECK(v.apply(36, 0, first) == 4 && !v.active());
    scene.on_foot = true;
    scene.project = false;
    CHECK(v.apply(36, 0, first) == 2 && !v.active());
    scene.project = true;
    scene.offset.y = std::numeric_limits<float>::infinity();
    CHECK(v.apply(36, 0, first) == 2 && !v.active());
    scene.offset.y = 0;
    CHECK(v.apply(36, 0, first) == 2 && !v.active());
    scene.offset.y = 3;
    CHECK(v.apply(36, 1, first) == 5 && !v.active());
    CHECK(v.apply(36, 0, first) == 1 && v.active() && !v.god_mode());
    v.tick(first);
    CHECK(scene.draws == 4 && std::strstr(scene.caption, "120s"));
    scene.position.y = 3;
    scene.on_foot = false;
    v.tick(first);
    CHECK(v.active() && scene.a.health == 70);
    scene.on_foot = true;
    scene.position.z = 2;
    v.tick(first);
    CHECK(v.active() && scene.a.health == 70);
    scene.position.z = 0;
    v.tick(first);
    CHECK(!v.active() && scene.a.health == 175 && scene.a.armor == 25.f && scene.notices == 1);
    v.tick(first);
    CHECK(scene.a.writes() == 1);

    scene = {};
    scene.time = UINT32_MAX - 100;
    CHECK(v.apply(36, 0, first) == 1);
    scene.shown = false;
    scene.time += 119999;
    v.tick(first);
    CHECK(scene.draws == 1 && std::strstr(scene.caption, "1s") && v.active());
    ++scene.time;
    scene.position.y = 3;
    v.tick(first);
    CHECK(!v.active() && scene.a.writes() == 0);

    scene = {};
    CHECK(v.apply(36, 0, first) == 1);
    scene.offset.y = -3;
    CHECK(v.apply(36, 0, first) == 1);
    scene.position.y = 3;
    v.tick(first);
    CHECK(v.active() && scene.a.writes() == 0);
    scene.position.y = -3;
    scene.a.health = scene.a.max_health;
    v.tick(first);
    CHECK(std::strstr(scene.caption, "HEALTH FULL") && v.active());
    scene.a.health = 50;
    scene.a.refuse = true;
    v.tick(first);
    v.tick(first);
    CHECK(v.active() && scene.a.health_writes == 1);
    scene.a.refuse = false;
    scene.position.y = 0;
    v.tick(first);
    scene.position.y = -3;
    v.tick(first);
    CHECK(!v.active() && scene.a.health == scene.a.max_health);

    scene = {};
    CHECK(v.apply(36, 0, first) == 1);
    CHECK(v.apply(32, 1, first) == 1 && v.god_mode());
    CHECK(v.apply(32, 0, first) == 1 && !v.god_mode() && v.active());
    scene.current = next;
    scene.position.y = 3;
    v.tick(next);
    CHECK(!v.active() && scene.b.writes() == 0);
    std::puts("Vice Visor offline vitals: 11 groups passed.");
}
