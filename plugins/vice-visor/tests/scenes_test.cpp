// Standalone C++17. Simulates the scene API with opaque two-cell references.
// No game files, script host or native DLLs are loaded.
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cwchar>
#include <initializer_list>
#include <limits>
#include <string>
#include <type_traits>

#define CHECK(x) do { if (!(x)) { \
    std::fprintf(stderr, "scenes_test.cpp line %d: %s\n", __LINE__, #x); \
    std::exit(EXIT_FAILURE); \
} } while (false)

namespace {
using Any = uintptr_t;
using BOOL = int;
constexpr BOOL TRUE = 1, FALSE = 0;
struct Entity {
    uint64_t id = 0, generation = 0;
    bool valid() const { return id || generation; }
    bool operator==(Entity b) const { return id == b.id && generation == b.generation; }
    bool operator!=(Entity b) const { return !(*this == b); }
};
using Ped = Entity;
using Vehicle = Entity;
using Object = Entity;
struct Vector3 { float x, y, z, w; };
constexpr Ped joe{1, 11}, replacement{1, 12};
constexpr uint64_t coupe = 0x4892BE1F9E76DE37ull;
struct Entry {
    Entity ref{};
    uint64_t key = 0;
    Vector3 at{};
    bool car = false, occupied = false, protected_ped = false, mission = false;
    bool visible = false, ready = true, held = false, pending = false;
    int passengers = 0;
    float speed = 0, heading = 0;
    bool owned = false, stolen = true, alarm = true;
    uint32_t tracker = 0xBCD8A25Fu;
};
struct Game {
    Ped me = joe;
    Ped partner{}, persistent{}, following{};
    uint32_t lead = 0x072B3FF4u;
    uint64_t lead_model = 0xFBF1DAE41545B75Dull;
    Ped story = joe;
    unsigned opt_in = 0, changes = 0;
    unsigned stands = 0, regroups = 0;
    uint32_t scope = 1, queries = 0, poses = 0, pose_hash = 0;
    bool refuse_switch = false, pretend_success = false, lose_guest = false;
    bool phone = false, aiming = false, armed = false, melee = false, lead_missing = false;
    bool saving = false, queued = false, guest_off_foot = false;
    bool lead_visible = true, lead_script_visible = false;
    float lead_speed = 0;
    bool camera = true, faded_in = true, playing = true;
    Ped indexed = joe;
    bool player_ped = true, frozen = false, freeze_on_wait = false;
    int control_raw = 0; // Observed in 1.0.2.1 free play.
    unsigned control_reads = 0;
    bool teleporting = false, ragdoll = false, entering = false, switching = false;
    bool loading = false, movie = false, swapping = false, ped_ready = true;
    bool switch_on_wait = false, swap_on_wait = false, guest_dead = false;
    bool save_on_wait = false, change_model_on_wait = false;
    bool defer_ped_delete = false, switch_on_cleanup = false;
    float frame = .016f;
    unsigned follows = 0;
    uint64_t now = 0xffffff80ull, unavailable = 0, requested = 0;
    bool foot = true, dying = false, loaded = true, switch_on_spawn = false;
    unsigned ped_latency = 0;
    bool reject_ped = false;
    bool occupied = false, refuse_delete = false, restored = true, is_ped = true;
    bool defer_vehicle_delete = false;
    unsigned spawns = 0, deletes = 0, probes = 0, releases = 0, restores = 0;
    unsigned waits = 0, requests = 0;
    Vector3 origin{10, 15, 6, 0};
    float heading = 0.f;
    Entry slots[40]{};
    Entry& get(Entity ref) {
        CHECK(ref.id >= 2 && ref.id < sizeof slots / sizeof *slots);
        return slots[ref.id];
    }
    Entry& spawn(uint64_t key, Vector3 at, float h, bool car, Entity* out) {
        CHECK(!occupied && key && spawns < sizeof slots / sizeof *slots - 2);
        *out = {2 + spawns++, 13};
        auto& item = get(*out);
        item = {*out, key, at, car};
        item.heading = h;
        if (switch_on_spawn) me = replacement;
        return item;
    }
    void erase(Any ref, bool car) {
        CHECK(ref % 16 == 0);
        auto& copy = *reinterpret_cast<Entity*>(ref);
        auto& item = get(copy);
        CHECK(copy == item.ref && item.car == car && !item.mission &&
              !item.occupied && !item.passengers && !item.protected_ped);
        CHECK(copy != me && copy != joe && copy != partner && copy != persistent);
        ++deletes;
        copy = {};
        if (refuse_delete) return;
        if (car ? defer_vehicle_delete : defer_ped_delete) item.pending = true;
        else item.ref = {};
    }
} game;

// Native booleans may include stale high bytes.
int flag(bool b) { return b ? 0x101 : 0x100; }
uint64_t GetTickCount64() { return game.now; }
void scriptWait(unsigned t) {
    ++game.waits;
    if (game.save_on_wait) game.queued = true;
    if (game.freeze_on_wait) game.frozen = true;
    if (game.swap_on_wait) game.swapping = true;
    if (game.change_model_on_wait) game.lead_model = 0x95460BFDB3907738ull;
    if (game.switch_on_wait || (game.switch_on_cleanup && t == 100)) game.me = replacement;
    game.now += t ? t : 16;
    for (auto& slot : game.slots) if (slot.pending && t >= 100) slot = {};
}
bool nativeExists(uint64_t id) { return game.unavailable != id; }
unsigned GetEnvironmentVariableW(const wchar_t* key, wchar_t* out, unsigned n) {
    CHECK(std::wcscmp(key, L"VICE_VISOR_CAST_PREVIEW") == 0 && n == 2);
    out[0] = game.opt_in == 2 ? L'0' : L'1';
    return game.opt_in == 2 ? 1 : game.opt_in;
}
std::string cast_log;
void logLine(const char* line) {
    cast_log += line;
    cast_log += '\n';
}
bool logged(const char* text) { return cast_log.find(text) != std::string::npos; }
Ped local_player() { return game.me; }
namespace PLAYER {
Ped PLAYER_PED_ID() { return game.me; }
Ped GET_PLAYER_PED(int id) { CHECK(id == 0); return game.indexed; }
Ped VI_GET_SECONDARY_PLAYER_PED() { return game.partner; }
int IS_PLAYER_TELEPORT_ACTIVE() { return flag(game.teleporting); }
int IS_PLAYER_PLAYING(int id) { CHECK(id == 0); return flag(game.playing); }
int IS_PLAYER_FREE_AIMING(int id) { CHECK(id == 0); return flag(game.aiming); }
int _0xBF3072E0CFFAE89E(int id) {
    CHECK(id == 0 && nativeExists(0xBF3072E0CFFAE89Eull));
    ++game.control_reads;
    return game.control_raw;
}
int VI_GET_PLAYER_CHARACTER_HASH(int id) { CHECK(id == 0); return static_cast<int>(game.lead); }
}
namespace PERSCHAR {
Entity VI_GET_PERSISTENT_CHARACTER(uint32_t key) {
    CHECK(key == game.lead);
    return {42, 1};
}
Ped _GET_PERSCHAR_PED_INDEX(Entity actor) { CHECK(actor.id == 42); return game.story; }
Entity _GET_PERSCHAR_INDEX_FROM_PED_INDEX(Ped p) { return p == game.persistent ? p : Ped{}; }
}
namespace WEAPON { int IS_PED_ARMED(Ped, int flags) { CHECK(flags == 7); return flag(game.armed); } }
namespace _UNNAMED {
int _0x0AB768C90340657C(int id, Ped target, int a, int b, int c) {
    CHECK(!id && !a && !b && !c);
    CHECK(!game.switching && !game.swapping);
    CHECK((game.me == joe && target == game.following) || (game.me == game.following && target == joe));
    CHECK(target != game.me && !game.lead_missing);
    ++game.changes;
    if (game.refuse_switch) return flag(game.pretend_success);
    if (game.lose_guest && target == joe) game.get(game.following).held = false;
    game.me = target;
    return flag(true);
}
}
namespace AUDIO { int _0x5729033625EDA6F2() { return flag(game.movie); } }
namespace DLC { int GET_IS_LOADING_SCREEN_ACTIVE() { return flag(game.loading); } }
namespace STREAMING { int IS_PLAYER_SWITCH_IN_PROGRESS() { return flag(game.switching); } }
namespace CAM {
int IS_GAMEPLAY_CAM_RENDERING() { return flag(game.camera); }
int IS_SCREEN_FADED_IN() { return flag(game.faded_in); }
}
namespace TASK {
void TASK_START_SCENARIO_IN_PLACE_HASH(Ped ped, uint32_t hash, int duration, int enter,
                                       uint32_t variant, float heading, int exit) {
    const auto& actor = game.get(ped);
    CHECK(game.scope == 1 || game.scope == 3);
    CHECK(ped == game.following && ped != game.me && ped != game.partner && ped != game.persistent);
    CHECK(actor.ref == ped && actor.visible && actor.ready && actor.held && !actor.mission);
    CHECK(!actor.protected_ped && !actor.car && !game.guest_off_foot && !game.guest_dead);
    CHECK(duration == 8000 && enter == TRUE && !variant && heading == actor.heading && !exit);
    ++game.poses;
    game.pose_hash = hash;
}
void TASK_STAND_STILL(Ped ped, int duration) {
    const auto& actor = game.get(ped);
    CHECK(duration == -1 && ped == game.following && ped != game.me);
    CHECK(ped != game.partner && ped != game.persistent && actor.ref == ped);
    CHECK(actor.held && actor.visible && actor.ready && !actor.mission && !actor.protected_ped);
    CHECK(!actor.car && !game.guest_dead && !game.guest_off_foot);
    ++game.stands;
}
void TASK_FOLLOW_TO_OFFSET_OF_ENTITY(Ped ped, Ped leader, Vector3 offset, float pace,
                                      int duration, float stop, int follow, int a, int b, int c, int d) {
    const auto& actor = game.get(ped);
    CHECK(leader == game.me && ped != leader && ped != game.partner && ped != game.persistent);
    CHECK(actor.ref == ped && actor.held && actor.visible && actor.ready && !actor.mission);
    CHECK(!actor.protected_ped && !actor.car && game.foot && !game.guest_dead);
    CHECK(offset.y < 0 && pace > 0 && duration == -1 && stop > 0 && follow == TRUE);
    CHECK(!a && !b && !c && !d);
    if (offset.x == 0.f) {
        CHECK(ped == game.following && offset.y == -1.1f);
        ++game.regroups;
    }
    ++game.follows;
    game.following = ped;
}
}

namespace ENTITY {
int _IS_ENTITY_FROZEN(Entity p) { CHECK(p == joe); return flag(game.frozen); }
int DOES_ENTITY_EXIST(Entity ref) { return flag(ref == joe ? !game.lead_missing : game.get(ref).ref == ref); }
int IS_ENTITY_A_VEHICLE(Entity ref) { return flag(game.get(ref).car); }
int IS_ENTITY_A_PED(Entity ref) { return flag(ref == joe || !game.get(ref).car); }
int IS_ENTITY_A_MISSION_ENTITY(Entity ref) { return flag(game.get(ref).mission || game.get(ref).held); }
int DOES_ENTITY_BELONG_TO_THIS_SCRIPT(Entity ref) {
    return flag(game.get(ref).held && !game.get(ref).mission);
}
void SET_ENTITY_AS_MISSION_ENTITY(Entity ref, BOOL owned, BOOL grab) {
    CHECK(ref != game.partner && ref != game.persistent);
    CHECK(owned == TRUE && !game.get(ref).mission && !game.get(ref).car);
    CHECK(grab == TRUE || grab == FALSE);
    game.get(ref).held = true;
}
[[maybe_unused]] void SET_ENTITY_AS_NO_LONGER_NEEDED(Any ref) {
    game.get(*reinterpret_cast<Entity*>(ref)).held = false;
}
float GET_ENTITY_HEADING(Entity p) {
    if (p == game.me) return game.heading;
    CHECK(p == game.following);
    return game.get(p).heading;
}
float GET_ENTITY_SPEED(Entity ref) { return ref == joe ? game.lead_speed : game.get(ref).speed; }
Vector3 GET_ENTITY_COORDS(Entity ref, int) { return ref.id == 1 ? game.origin : game.get(ref).at; }
Vector3 GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(Entity p, Vector3 v) {
    CHECK(p == game.me && !v.z && !v.w);
    return {game.origin.x + v.x, game.origin.y + v.y, game.origin.z, 0.f};
}
void SET_ENTITY_VISIBLE(Entity ref, int) { game.get(ref).visible = true; }
int IS_ENTITY_VISIBLE(Entity ref) { return flag(ref == joe ? game.lead_visible : game.get(ref).visible); }
int IS_ENTITY_VISIBLE_TO_SCRIPT(Entity ref) { return flag(ref == joe && game.lead_script_visible); }
}
namespace MISC {
int _0xDDDB538E4C474272() { return flag(game.swapping); }
float GET_FRAME_TIME() { return game.frame; }
int GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD(Vector3, Any height, Any) {
    ++game.probes;
    *reinterpret_cast<float*>(height) = 5.f;
    return flag(true);
}
int IS_POSITION_OCCUPIED(Vector3 at, float radius, int, int cars, int peds, int, int, Ped p, int) {
    CHECK(radius > 0 && p == game.me && cars && peds);
    // Simulate a parked coupe's bounding sphere, including the previous bay.
    for (const auto& e : game.slots) {
        if (!e.ref.valid() || !e.car) continue;
        if (std::hypot(at.x - e.at.x, at.y - e.at.y) < radius + 2.8f) return flag(true);
    }
    return flag(game.occupied);
}
}
namespace PED {
int IS_PED_ON_FOOT(Ped p) { return flag(p.id == 1 ? game.foot : !game.guest_off_foot); }
int IS_PED_DEAD_OR_DYING(Ped p, int) {
    if (p.id == 1) return flag(game.dying);
    CHECK(game.get(p).held && p == game.get(p).ref);
    return flag(game.guest_dead);
}
int IS_PED_RAGDOLL(Ped) { return flag(game.ragdoll); }
int IS_PED_GETTING_INTO_A_VEHICLE(Ped) { return flag(game.entering); }
int IS_PED_RUNNING_MOBILE_PHONE_TASK(Ped, int) { return flag(game.phone); }
int IS_PED_IN_MELEE_COMBAT(Ped) { return flag(game.melee); }
int IS_PED_A_PLAYER(Ped ref) { return flag(ref == joe ? game.player_ped : game.get(ref).protected_ped); }
int IS_PED_READY_TO_RENDER(Ped ref) { return flag(ref == joe || game.get(ref).ready); }
void DELETE_PED(Any ref) { game.erase(ref, false); }
void SET_PED_INTO_VEHICLE(Ped, Vehicle, int) { CHECK(false); }
Vehicle GET_VEHICLE_PED_IS_USING(Ped, int) { return {}; }
}
namespace VEHICLE {
void SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER(Vehicle ref, BOOL value) {
    auto& item = game.get(ref);
    CHECK(value == TRUE && item.car && ref == item.ref && !item.occupied && !item.passengers);
    CHECK(!item.owned && !item.mission && game.me == joe && game.foot);
    item.owned = true;
}
void SET_VEHICLE_IS_STOLEN(Vehicle ref, BOOL value) {
    auto& item = game.get(ref);
    CHECK(value == FALSE && item.owned && item.stolen);
    item.stolen = false;
}
void SET_VEHICLE_ALARM(Vehicle ref, BOOL value) {
    auto& item = game.get(ref);
    CHECK(value == FALSE && item.owned && !item.stolen && item.alarm);
    item.alarm = false;
}
BOOL IS_VEHICLE_STOLEN(Vehicle ref) { return flag(game.get(ref).stolen); }
BOOL IS_VEHICLE_ALARM_ACTIVATED(Vehicle ref) { return flag(game.get(ref).alarm); }
Ped GET_PED_IN_VEHICLE_SEAT(Vehicle ref, int seat) {
    CHECK(seat == -1);
    return game.get(ref).occupied ? joe : Entity{};
}
int IS_VEHICLE_SEAT_FREE(Vehicle ref, int) { return flag(!game.get(ref).occupied); }
int GET_VEHICLE_NUMBER_OF_PASSENGERS(Vehicle ref) { return game.get(ref).passengers; }
void DELETE_VEHICLE(Any ref) { game.erase(ref, true); }
}
bool spawnVehicle(uint64_t key, Vector3 at, float h, Vehicle* out) {
    game.spawn(key, at, h, true, out);
    return true;
}
bool spawnPed(uint64_t key, Vector3 at, float h, Ped* out) {
    CHECK(game.requested == key);
    game.now += game.ped_latency;
    if (game.reject_ped) return false;
    game.spawn(key, at, h, false, out).ready = game.ped_ready;
    return true;
}
bool spawnObject(uint64_t, Vector3, Object*) { CHECK(false); return false; }
namespace visor {
struct Controls {
    static bool valid_style(uint32_t style, uint64_t model) { return model && style <= 7; }
    int restore(Ped p, Vehicle v, uint32_t style, uint32_t request, uint64_t key) {
        CHECK(p == joe && game.me == joe && game.get(v).car && style == 7);
        CHECK(game.get(v).owned && !game.get(v).stolen && !game.get(v).alarm && !game.get(v).tracker);
        CHECK(request == 1 && key == game.get(v).key);
        ++game.restores;
        return game.restored ? 1 : 9;
    }
};
}
namespace vh {
template<class T>
T invoke(uint64_t native) {
    if (native == 0xF5B05E48C919637Eull) return game.saving;
    CHECK(native == 0x0F62045B14D3B3B1ull);
    return game.queued;
}
template<class T>
T invoke(uint64_t native, Entity id, uint64_t part) {
    auto& car = game.get(id);
    CHECK(car.car && car.owned && !car.alarm && !car.stolen);
    if constexpr (std::is_void_v<T>) {
        CHECK(native == 0xBAF45734DD937C4Eull && car.tracker && part == car.tracker);
        car.tracker = 0;
    } else {
        static_assert(std::is_same_v<T,uint32_t>);
        CHECK(native == 0x5F92584040AFFA8Bull && part == 0x8C570222u);
        return car.tracker;
    }
}
template<class T, class Key, class... Args>
T invoke(uint64_t native, Key id, Args...) {
    if constexpr (std::is_same_v<Key, Entity>) {
        static_assert(std::is_same_v<T, uint64_t>);
        CHECK(native == 0x6DEF2C9A2589560Cull);
        return id == joe ? game.lead_model : game.get(id).key;
    } else {
        static_assert(sizeof(Key) == 8);
        if constexpr (std::is_void_v<T>) {
            if (native == 0x9DB903CF05D701C5ull) {
                CHECK(!game.requested || id == game.requested);
                game.requested = id;
                ++game.requests;
            } else {
                CHECK(native == 0xD742B065B5269106ull && game.requested == id);
                game.requested = 0;
                ++game.releases;
            }
        } else {
            CHECK(id == game.requested);
            if (native == 0x622A2E49ED7C4747ull) return game.loaded;
            CHECK(native == 0x292E82253C0F6216ull);
            return game.is_ped;
        }
    }
}
}

#include "../spawn.hpp"
#include "../wildlife.hpp"
#include "../scenes.hpp"
#include "../guests.hpp"

struct Run {
    scene::Scenes scenes{};
    visor::Controls controls{};
    Run() { game = {}; }
    int send(uint32_t op, uint64_t value = 0, uint32_t flags = 0, uint32_t reserved = 0) {
        return scenes.apply({1, op, value, flags, reserved}, game.me, controls);
    }
    void advance(unsigned ms, bool idle = true) {
        game.now += ms;
        scenes.tick(game.me, idle);
    }
};

void lead_readiness() {
    guests::Session session;
    constexpr Request check{1, 60, 0, 0, 0};
    const auto probe = [&] { return session.apply(check, game.me, false); };
    game = {};
    cast_log.clear();
    CHECK(probe() == 1);
    CHECK(cast_log.empty());
    game.lead = 0xD058819Fu;
    CHECK(probe() == 1);
    // A normal gesture is left to the game, even if a direct handoff
    // would fail its control, active swap or protagonist checks.
    game.lead = 0;
    game.frozen = true;
    game.indexed = replacement;
    game.player_ped = false;
    game.swapping = true;
    CHECK(probe() == 1 && cast_log.empty());
    for (auto key : {0xBF3072E0CFFAE89Eull, 0xDDDB538E4C474272ull, 0x6BB683FC651CCE47ull,
                     0x6471F11FF69D8A77ull, 0x2DFE46C8D8A0DAA1ull, 0x73934974EDACB3CBull, 0xA848BFF0F7C2B682ull}) {
        game.unavailable = key;
        CHECK(probe() == 1 && cast_log.empty() && !game.control_reads);
    }
    CHECK(session.apply(check, game.me, true) == 39);
    CHECK(session.apply({0, 60, 0, 0, 0}, game.me, false) == 5);
    CHECK(session.apply({1, 60, 1, 0, 0}, game.me, true) == 5);
    CHECK(session.apply({1, 60, 0, 1, 0}, game.me, false) == 5);
    CHECK(session.apply({1, 60, 0, 0, 1}, game.me, false) == 5);
    game = {};
    for (auto* value : {&game.camera, &game.faded_in, &game.playing,
                        &game.teleporting, &game.ragdoll, &game.switching, &game.loading,
                        &game.movie, &game.dying}) {
        *value = !*value;
        cast_log.clear();
        CHECK(probe() == 7);
        CHECK(logged("blocked"));
        *value = !*value;
    }
    game.frame = 0.f;
    CHECK(probe() == 7);
    game.frame = std::numeric_limits<float>::quiet_NaN();
    CHECK(probe() == 7);
    game.frame = .016f;
    game.entering = true;
    CHECK(probe() == 4);
    game.entering = false;
    game.foot = false;
    CHECK(probe() == 4);
    game.foot = true;
    CHECK(session.apply(check, replacement, false) == 7);
    game.unavailable = 0xAD6886E212DF34E0ull;
    cast_log.clear();
    CHECK(probe() == 7);
    CHECK(logged("switch / missing native AD6886E212DF34E0"));
    CHECK(!game.changes && !game.spawns && !game.deletes && !game.follows && !game.requests && !game.waits);
}

uint32_t guest_scope(uint32_t choice) {
    CHECK(choice == 255);
    ++game.queries;
    return game.scope;
}

struct GuestRun {
    guests::Session session;
    GuestRun() { game = {}; }
    int send(uint64_t id, bool bike = false) {
        return session.apply({1, 59, id, 0, 0}, game.me, bike);
    }
    int order(uint64_t action, bool bike = false) {
        return session.apply({1, 68, action, 0, 0}, game.me, bike, false, guest_scope);
    }
    int audition(uint64_t action = 1, bool bike = false, bool conflict = false) {
        return session.apply({1, 61, action, 0, 0}, game.me, bike, conflict, guest_scope);
    }
};

void audition_guards() {
    GuestRun x;
    for (auto mode : {0u, 2u, 3u}) {
        game.opt_in = mode; // missing, zero, or API reported a longer value
        CHECK(x.audition() == 83 && x.audition(0) == 83);
    }
    game.opt_in = 1;
    CHECK(x.audition() == 82 && x.audition(0) == 86 && x.audition(2) == 5);
    CHECK(x.session.apply({0, 61, 1, 0, 0}, joe, false) == 5);
    CHECK(x.session.apply({1, 61, 1, 1, 0}, joe, false) == 5);
    CHECK(x.session.apply({1, 61, 1, 0, 1}, joe, false) == 5);
    CHECK(x.send(1) == 1);
    CHECK(x.audition(1, true) == 39 && x.audition(1, false, true) == 7);
    for (auto key : {0x0AB768C90340657Cull, 0x73934974EDACB3CBull, 0x93551A734004CA67ull,
                     0x5729033625EDA6F2ull, 0xF5B05E48C919637Eull, 0x0F62045B14D3B3B1ull}) {
        game.unavailable = key;
        CHECK(x.audition() == 2);
    }
    for (auto key : {0x6471F11FF69D8A77ull, 0x2DFE46C8D8A0DAA1ull, 0xA848BFF0F7C2B682ull,
                     0xDDDB538E4C474272ull, 0x6BB683FC651CCE47ull}) {
        game.unavailable = key;
        cast_log.clear();
        CHECK(x.audition() == 7 && logged("preview / missing native"));
    }
    game.unavailable = 0;
    game.lead = 0;
    CHECK(x.audition() == 7 && logged("blocked identity") && logged("model=FBF1DAE41545B75D"));
    game.lead = 0x072B3FF4u;
    game.swapping = true;
    CHECK(x.audition() == 7 && logged("blocked swap"));
    game.swapping = false;
    game.control_raw = 0x101; // Cannot overrule a missing or contradictory signal.
    game.me = replacement;
    CHECK(x.session.apply({1, 61, 1, 0, 0}, joe, false, false, guest_scope) == 7 && logged("blocked same player"));
    game.me = joe;
    for (auto other : {Ped{}, replacement}) {
        game.indexed = other;
        cast_log.clear();
        CHECK(x.audition() == 7 && logged("blocked indexed player") && logged("indexed=0"));
    }
    game.indexed = joe;
    game.player_ped = false;
    CHECK(x.audition() == 7 && logged("blocked player ped") && logged("player=00000100"));
    game.player_ped = true;
    game.frozen = true;
    cast_log.clear();
    CHECK(x.audition() == 7 && logged("blocked frozen") && logged("frozen=00000101"));
    CHECK(logged("diagnostic BF3072E0CFFAE89E(0)=00000101"));
    CHECK(logged("DDDB538E4C474272()=00000100") && logged("identity=072B3FF4"));
    game.frozen = false;
    game.story = replacement;
    CHECK(x.audition() == 7);
    game.story = joe;
    game.entering = true;
    CHECK(x.audition() == 4);
    game.entering = false;
    game.foot = false;
    CHECK(x.audition() == 4);
    game.foot = true;
    game.lead_speed = .35f;
    cast_log.clear();
    CHECK(x.audition() == 7);
    CHECK(logged("blocked lead speed="));
    game.lead_speed = std::numeric_limits<float>::quiet_NaN();
    CHECK(x.audition() == 7);
    game.lead_speed = 0;
    game.lead_visible = false;
    CHECK(x.audition() == 7);
    CHECK(logged("blocked script visibility") && logged("visible=00000100 script=00000100 render=00000101"));
    game.lead_visible = true;
    auto& e = game.get(game.following);
    for (auto* value : {&game.phone, &game.aiming, &game.armed, &game.melee,
                        &game.saving, &game.queued, &game.guest_off_foot, &game.guest_dead,
                        &game.camera, &game.faded_in, &game.playing, &game.teleporting, &game.ragdoll,
                        &game.switching, &game.loading, &game.movie, &game.dying, &e.ready, &e.visible}) {
        *value = !*value;
        cast_log.clear();
        CHECK(x.audition() == 7);
        CHECK(logged("blocked"));
        *value = !*value;
    }
    e.at.x += 9.f;
    CHECK(x.audition() == 7);
    CHECK(logged("blocked guest distance="));
    e.at.x -= 9.f;
    game.persistent = e.ref;
    CHECK(x.audition() == 82);
    game.persistent = {};
    e.held = false;
    CHECK(x.audition() == 82);
    e.held = true;
    e.ref.generation++;
    CHECK(x.audition() == 82);
    CHECK(!game.changes && !game.deletes && !x.session.previewing());
}

void audition_control_diagnostic() {
    for (bool missing : {false, true}) {
        GuestRun x;
        game.opt_in = 1;
        if (missing) game.unavailable = 0xBF3072E0CFFAE89Eull;
        cast_log.clear();
        CHECK(x.audition(0x101) == 0x03000101 && game.me == game.following);
        CHECK(game.control_reads == (missing ? 0u : 1u));
        CHECK(logged("lead signals / indexed=1 player=00000101 frozen=00000100"));
        CHECK(logged(missing ? "diagnostic BF3072E0CFFAE89E(0)=unavailable" : "diagnostic BF3072E0CFFAE89E(0)=00000000"));
        CHECK(x.audition(0) == 1 && game.me == joe && game.changes == 2);
    }
}

void audition_delayed_handoff() {
    for (unsigned mode = 0; mode < 3; ++mode) {
        GuestRun x;
        game.opt_in = 1;
        CHECK(x.send(5) == 1);
        game.refuse_switch = game.pretend_success = true;
        cast_log.clear();
        CHECK(x.audition() == 85 && game.me == joe && x.session.previewing());
        CHECK(logged("result=85 handoff=") && logged("remaining=0ms"));
        CHECK(x.order(0) == 84 && x.order(2) == 84 && !game.stands);
        game.opt_in = 0;
        CHECK(x.audition(0) == 87 && x.send(0) == 84);
        game.now += 3999;
        CHECK(!x.session.watch_preview() && x.session.previewing() && game.changes == 1);
        if (mode == 0) {
            // Time alone cannot release the guard on an unrelated player.
            game.me = replacement;
            ++game.now;
            CHECK(!x.session.watch_preview() && x.audition(0) == 87 && x.session.previewing());
            game.me = joe;
            game.lead_model ^= 1ull << 40;
            CHECK(!x.session.watch_preview() && x.session.previewing());
            game.lead_model ^= 1ull << 40;
            CHECK(x.session.watch_preview() == 1 && game.changes == 1);
        } else {
            // The native completed after the initial polling budget. A
            // late guest gets no trial, even if the opt-in was removed.
            game.me = game.following;
            game.refuse_switch = false;
            x.session.observe(game.me);
            CHECK(x.send(0) == 84);
            CHECK((mode == 1 ? x.session.watch_preview() : x.audition(0)) == 1);
            CHECK(game.changes == 2);
        }
        CHECK(!x.session.previewing() && game.me == joe && !game.deletes);
        game.opt_in = 1;
        CHECK(x.audition(0) == 86 && x.order(0) == 0x02000503);
        CHECK(x.send(0) == 1 && game.deletes == 1);
    }
}

void audition_return() {
    GuestRun x;
    game.opt_in = 1;
    CHECK(x.send(5) == 1);
    const auto guest = game.following;
    game.lead_visible = false;
    game.lead_script_visible = true;
    cast_log.clear();
    CHECK(x.audition() == 1 && game.me == guest && x.session.previewing());
    CHECK(logged("result=1 handoff=16ms remaining=14984ms"));
    CHECK(x.order(1) == 84 && x.order(3) == 84 && !game.regroups);
    const auto queries = game.queries;
    CHECK(x.order(4) == 84 && game.queries == queries && !game.poses);
    x.session.observe(game.me); // never prune the controlled guest
    CHECK(x.send(0) == 84 && x.send(2) == 84 && x.audition() == 84);
    CHECK(x.session.apply({1, 60, 0, 0, 0}, game.me, false) == 84);
    CHECK(x.session.apply({1, 55, 1, 0, 0}, game.me, false) == 84);
    CHECK(x.session.apply({1, 61, 0, 0, 1}, game.me, false) == 5);
    CHECK(!game.deletes && game.follows == 1 && game.changes == 1);
    game.opt_in = 0;
    CHECK(x.audition(0, true, true) == 1 && !x.session.previewing());
    CHECK(game.me == joe && game.follows == 2 && game.following == guest && !game.deletes);
    game.opt_in = 1;
    CHECK(x.audition() == 1);
    game.camera = false;
    game.lose_guest = true;
    CHECK(x.audition(0) == 88 && game.me == joe && !x.session.previewing());
    CHECK(x.send(0) == 82 && !game.deletes && game.follows == 2);
}

void audition_deadline() {
    for (unsigned i = 0; i < 10; ++i) {
        GuestRun x;
        game.opt_in = 1;
        game.lead = 0xD058819Fu;
        CHECK(x.send(4) == 1 && x.audition() == 1);
        game.now += 14900;
        CHECK(x.session.watch_preview() == 0 && x.session.previewing() && game.changes == 1);
        switch (i) {
            case 0: game.now += 101; break;
            case 1: game.phone = true; break;
            case 2: game.guest_off_foot = true; break;
            case 3: game.get(game.following).at.y += 16.f; break;
            case 4: game.movie = true; break;
            case 5: game.aiming = true; break;
            case 6: game.queued = true; break;
            case 7: game.camera = false; break;
            case 8: game.me = joe; break; // game handed the lead back
            case 9: game.guest_dead = true; break;
        }
        cast_log.clear();
        const int status = x.session.watch_preview();
        CHECK(cast_log.empty());
        CHECK((status == 1 || status == 88) && game.me == joe && !x.session.previewing());
        CHECK(game.changes == (i == 8 ? 1u : 2u) && !game.deletes && x.audition(0) == 86);
    }
}

void audition_deferred_return() {
    GuestRun x;
    game.opt_in = 1;
    CHECK(x.send(3) == 1 && x.audition() == 1);
    game.now += 16000;
    game.lead_missing = true;
    for (int i = 0; i < 5; ++i) {
        CHECK(!x.session.watch_preview() && x.session.previewing() && game.changes == 1);
        game.now += 750;
    }
    game.lead_missing = false;
    game.refuse_switch = true;
    CHECK(x.session.watch_preview() == 87 && game.changes == 2);
    game.refuse_switch = false;
    CHECK(!x.session.watch_preview() && game.changes == 2); // Retry delay still applies.
    game.now += 750;
    CHECK(x.session.watch_preview() == 1 && game.me == joe && !x.session.previewing());
    CHECK(game.changes == 3 && !game.deletes);
}

void audition_return_confirmation() {
    for (int i = 0; i < 4; ++i) {
        GuestRun x;
        game.opt_in = 1;
        CHECK(x.send(3) == 1 && x.audition() == 1);
        switch (i) {
            case 0: game.indexed = game.following; break; // Index still reads the guest.
            case 1: game.indexed = replacement; break; // Same first cell, wrong generation.
            case 2: game.player_ped = false; break;
            case 3: game.swap_on_wait = true; break; // A game swap began during the handoff.
        }
        CHECK(x.audition(0) == 87 && game.me == joe && x.session.previewing());
        CHECK(x.send(0) == 84 && x.audition(0) == 87 && !x.session.watch_preview());
        CHECK(game.changes == 2 && game.follows == 1 && !game.deletes);
        game.indexed = joe;
        game.player_ped = true;
        game.swap_on_wait = game.swapping = false;
        CHECK(x.session.watch_preview() == 1 && !x.session.previewing());
        CHECK(game.changes == 2 && game.follows == 2 && !game.deletes);
    }
}

void audition_game_switch() {
    for (bool swap : {false, true}) for (int outcome = 0; outcome < 3; ++outcome) {
        GuestRun x;
        game.opt_in = 1;
        CHECK(x.send(3) == 1 && x.audition() == 1);
        bool& active = swap ? game.swapping : game.switching;
        active = true;
        for (int i = 0; i < 4; ++i) {
            CHECK(!x.session.watch_preview() && x.session.previewing() && game.changes == 1);
            game.now += 750;
        }
        if (outcome != 0) CHECK(x.audition(0) == 87 && game.changes == 1);
        active = false;
        if (outcome == 1) {
            game.me = replacement;
            CHECK(!x.session.watch_preview() && x.audition(0) == 87 && game.changes == 1);
        }
        // Only request a return if the game left us on the guest. The
        // original 15 seconds have not elapsed and must not restart.
        if (outcome != 0) game.me = joe;
        CHECK(x.session.watch_preview() == 1 && game.me == joe && !x.session.previewing());
        CHECK(game.changes == (outcome == 0 ? 2u : 1u) && !game.deletes);
    }
}

void audition_recovery() {
    GuestRun x;
    game.opt_in = 1;
    CHECK(x.send(3) == 1 && x.audition() == 1);
    game.now += 16000;
    game.refuse_switch = true;
    for (int i = 0; i < 6; ++i) {
        CHECK(x.session.watch_preview() == (i < 3 ? 87 : 0));
        game.now += 1000;
        CHECK(x.session.previewing() && game.me == game.following && x.send(0) == 84);
    }
    CHECK(game.changes == 4 && !game.deletes);
    game.refuse_switch = false;
    game.me = replacement; // unrequested third actor
    CHECK(x.audition(0) == 87 && x.session.previewing());
    game.me = game.following;
    game.lead_missing = true;
    CHECK(x.audition(0) == 87 && x.session.previewing());
    game.lead_missing = false;
    game.lead_model ^= 1ull << 40;
    CHECK(x.audition(0) == 87 && x.session.previewing());
    game.lead_model ^= 1ull << 40;
    CHECK(game.changes == 4 && !game.deletes);
    CHECK(x.audition(0) == 1 && game.me == joe && !x.session.previewing());
    CHECK(game.changes == 5 && game.follows == 2 && x.send(0) == 1 && game.deletes == 1);
}

void named_auditions() {
    GuestRun x;
    CHECK(x.audition(0x101) == 83 && !game.requests && !game.spawns);
    game.opt_in = 1;
    CHECK(x.audition(0x100) == 5 && x.audition(0x121) == 5 && x.audition(UINT64_MAX) == 5);
    CHECK(x.audition(0x101, true) == 39 && x.audition(0x101, false, true) == 7);
    CHECK(x.session.apply({1, 61, 0x101, 0, 0}, joe, false) == 7);
    for (unsigned state : {0u, 2u, 99u}) {
        game.scope = state;
        CHECK(x.audition(0x101) == 7 && !game.requests);
    }
    game.scope = 1;
    for (auto* signal : {&game.saving, &game.queued, &game.frozen, &game.player_ped, &game.playing,
                         &game.swapping, &game.movie, &game.switching}) {
        *signal = !*signal;
        CHECK(x.audition(0x101) == 7 && !game.requests && !game.spawns && !game.changes);
        *signal = !*signal;
    }
    for (unsigned slot = 1; slot <= 32; ++slot) {
        game.scope = slot % 2 ? 1u : 3u;
        game.lead = slot % 2 ? 0x072B3FF4u : 0xD058819Fu;
        const int expected = static_cast<int>((slot % 2 ? 0x03000100u : 0x03000200u) | slot);
        CHECK(x.audition(0x100 + slot) == expected);
        CHECK(game.me == game.following && game.get(game.me).key == guests::models[slot - 1]);
        CHECK(x.audition(0x101) == 84 && x.send(0) == 84);
        CHECK(game.spawns == slot && game.releases == slot && game.deletes == slot - 1);
        if (slot % 2) {
            game.now += 15000;
            CHECK(x.session.watch_preview() == 1);
        } else {
            CHECK(x.audition(0) == 1);
        }
        CHECK(game.me == joe && !x.session.previewing() && game.changes == 2 * slot);
    }
    // A matching actor is reused. Distance and ownership still matter.
    const Ped last = game.following;
    CHECK(x.audition(0x120) == 0x03000220 && game.me == last);
    game.scope = 2;
    CHECK(x.session.watch_preview() == 1 && game.me == joe);
    game.scope = 1;
    game.get(last).at.x += 9.f;
    CHECK(x.audition(0x120) == 7 && game.me == joe);
    game.get(last).held = false;
    CHECK(x.audition(0x120) == 82 && game.spawns == 32 && game.deletes == 31);
}

void named_audition_failures() {
    for (unsigned i = 0; i < 7; ++i) {
        GuestRun x;
        game.opt_in = 1;
        CHECK(x.send(1) == 1);
        const auto first = game.following;
        switch (i) {
            case 0: game.reject_ped = true; break;
            case 1: game.ped_latency = 5001; break;
            case 2: game.save_on_wait = true; break;
            case 3: game.change_model_on_wait = true; break;
            case 4: game.guest_off_foot = true; break;
            case 5: game.occupied = true; break;
            case 6: game.freeze_on_wait = true; break;
        }
        CHECK(x.audition(0x102) == (i == 0 ? 81 : i == 5 ? 24 : 7));
        CHECK(game.me == joe && !game.changes && !x.session.previewing());
        CHECK(game.releases == 2 && !game.requested);
        CHECK(game.following == first && x.order(0) == 0x02000103);
        CHECK(game.deletes == (i == 0 || i == 5 ? 0u : 1u));
    }
    GuestRun x;
    game.opt_in = 1;
    game.refuse_switch = true;
    game.pretend_success = true;
    CHECK(x.audition(0x108) == 85 && x.session.previewing() && game.me == joe);
    CHECK(x.audition(0x101) == 84 && x.send(0) == 84 && x.audition(0) == 87);
    game.now += 4001;
    CHECK(x.session.watch_preview() == 1 && !x.session.previewing() && game.me == joe);
}

void companion() {
    constexpr unsigned count = sizeof guests::models / sizeof *guests::models;
    static_assert(count == 32);
    static_assert(guests::models[0] == 0x78B26FDE46360CD8ull && guests::models[7] == 0x95460BFDB3907738ull);
    static_assert(guests::models[11] == 0x416789C687BFC390ull && guests::models[12] == 0x7836E06DB44B1C9Aull);
    static_assert(guests::models[count - 1] == 0x319748DE90CE237Cull);
    GuestRun x;
    CHECK(x.send(0) == 82 && x.send(1, true) == 39);
    CHECK(x.send(count + 1) == 5 && x.send(0x100000001ull) == 5);
    CHECK(x.session.apply({0, 59, 1, 0, 0}, joe, false) == 5);
    CHECK(x.session.apply({1, 59, 1, 1, 0}, joe, false) == 5);
    CHECK(x.session.apply({1, 59, 1, 0, 1}, joe, false) == 5);
    game.unavailable = 0xCA847381CFB51BD1ull;
    CHECK(x.send(1) == 2);
    game.unavailable = 0;
    game.foot = false;
    CHECK(x.send(1) == 4);
    game.foot = true;
    game.movie = true;
    CHECK(x.send(1) == 7);
    game.movie = false;
    CHECK(!game.requests && !game.waits && !game.spawns);
    for (unsigned i = 1; i <= count; ++i) {
        for (unsigned j = 1; j < i; ++j) CHECK(guests::models[j - 1] != guests::models[i - 1]);
        const auto prior = game.following;
        CHECK(x.send(i) == 1 && game.follows == i && game.spawns == i);
        CHECK(game.get(game.following).key == guests::models[i - 1]);
        CHECK(x.order(0) == static_cast<int>(0x02000003u | (i << 8)));
        CHECK(game.releases == i && !game.requested && game.deletes == i - 1);
        if (i > 1) CHECK(!game.get(prior).ref.valid());
        CHECK(x.session.apply({1, 60, 0, 0, 0}, game.me, false) == 1);
        CHECK(game.get(game.following).ref.valid() && game.deletes == i - 1);
    }
    CHECK(x.send(0, true) == 1 && game.deletes == count && x.send(0) == 82);
    game.defer_ped_delete = true;
    CHECK(x.send(2) == 1 && x.send(3) == 1 && game.deletes == count + 1);
    CHECK(x.send(0) == 1 && game.deletes == count + 2);
    CHECK(x.send(1) == 1);
    game.switch_on_cleanup = true;
    CHECK(x.send(2) == 25 && game.follows == count + 3);
    scriptWait(100);
    CHECK(x.send(0) == 82 && game.deletes == count + 4);
}

void guest_orders() {
    GuestRun x;
    CHECK(x.order(0) == 82 && x.order(1) == 82 && x.order(2) == 82 && x.order(3) == 82);
    CHECK(x.order(16) == 5 && x.order(1ull << 32) == 5 && x.order(1, true) == 39);
    CHECK(x.session.apply({0, 68, 2, 0, 0}, joe, false) == 5);
    CHECK(x.session.apply({1, 68, 2, 1, 0}, joe, false) == 5);
    CHECK(x.session.apply({1, 68, 2, 0, 1}, joe, false) == 5);
    CHECK(x.send(32) == 1);
    const auto actor = game.following;
    auto& e = game.get(actor);
    const auto waits = game.waits;
    game.unavailable = 0x126CE6A66E641EC1ull;
    CHECK(x.order(2) == 2 && x.order(0) == 0x02002003 && !game.stands);
    game.unavailable = 0;
    e.at = game.origin;
    e.at.y += 8.6f;
    CHECK(x.order(0) == 0x02002009 && game.follows == 1);
    CHECK(x.order(2) == 1 && game.stands == 1 && game.follows == 1);
    x.session.observe(game.me);
    CHECK(x.order(0) == 0x02002009 && game.stands == 1 && game.follows == 1);
    CHECK(x.order(3) == 1 && game.follows == 2 && game.regroups == 1);
    CHECK(x.order(1) == 1 && game.follows == 3 && game.regroups == 1);
    CHECK(game.following == actor && e.at.y == game.origin.y + 8.6f);
    CHECK(game.spawns == 1 && !game.deletes && !game.changes && game.waits == waits);
    for (auto* value : {&game.guest_off_foot, &game.movie, &game.loading, &e.visible, &e.ready}) {
        *value = !*value;
        CHECK(x.order(1) == 7 && x.order(2) == 7 && x.order(3) == 7);
        *value = !*value;
    }
    game.foot = false;
    CHECK(x.order(2) == 4);
    game.foot = true;
    e.at.x = std::numeric_limits<float>::quiet_NaN();
    CHECK(x.order(0) == 7 && x.order(3) == 7);
    e.at = game.origin;
    e.at.x += 60.f;
    CHECK(x.order(0) == 0x0200203c);
    e.at.x += .1f;
    CHECK(x.order(0) == 82 && x.order(1) == 82);
    CHECK(game.stands == 1 && game.follows == 3 && game.regroups == 1 && !game.deletes && !game.queries);
}

void guest_gestures() {
    GuestRun x;
    CHECK(x.order(4) == 82 && x.send(13) == 1);
    auto& actor = game.get(game.following);
    CHECK(x.session.apply({1, 68, 4, 0, 0}, game.me, false) == 2); // no scene bridge
    game.unavailable = 0xEDD6EAB0ADB4ABC9ull;
    CHECK(x.order(4) == 2 && !game.queries);
    game.unavailable = 0;
    CHECK(x.order(15, true) == 39);
    game.movie = true;
    CHECK(x.order(4) == 7 && !game.queries);
    game.movie = false;
    game.scope = 0;
    CHECK(x.order(4) == 2);
    game.scope = 2;
    CHECK(x.order(5) == 7 && x.order(13) == 7 && !game.poses);
    game.scope = 99;
    CHECK(x.order(6) == 7);
    game.scope = 1;
    actor.heading = std::numeric_limits<float>::quiet_NaN();
    CHECK(x.order(7) == 7 && !game.poses);
    actor.heading = 1.25f;
    constexpr uint32_t expected[] = {
        0x240964F6, 0x739EC644, 0x65591ABB, 0xD9FB3C93,
        0xA9227024, 0x562CB17D, 0x6BDDE801, 0x7785B0CE,
        0x24B4D1A8, 0xC3ED327F, 0x72CD03E6, 0xCFC20DF1
    };
    static_assert(sizeof expected == sizeof guests::gestures);
    const auto before = game.queries;
    const auto waits = game.waits;
    for (unsigned i = 0; i < sizeof expected / sizeof *expected; ++i) {
        game.scope = i % 2 ? 3 : 1;
        CHECK(x.order(i + 4) == 1 && game.pose_hash == expected[i]);
        game.now += 10000;
        x.session.observe(game.me);
        CHECK(game.poses == i + 1 && game.queries == before + i + 1);
    }
    CHECK(x.order(1) == 1 && game.follows == 2 && game.waits == waits);
    CHECK(game.spawns == 1 && !game.changes && !game.deletes && x.send(0) == 1);
}

void guest_failures() {
    GuestRun x;
    CHECK(x.send(1) == 1);
    const auto first = game.following;
    game.occupied = true;
    CHECK(x.send(2) == 24);
    game.occupied = false;
    game.reject_ped = true;
    CHECK(x.send(2) == 81);
    game.reject_ped = false;
    game.is_ped = false;
    CHECK(x.send(2) == 81);
    game.is_ped = true;
    game.loaded = false;
    CHECK(x.send(2) == 81);
    game.loaded = true;
    game.ped_ready = false;
    CHECK(x.send(2) == 81 && game.deletes == 1);
    game.ped_ready = true;
    CHECK(game.get(first).ref == first && game.follows == 1 && game.releases == 6);
    game.refuse_delete = true;
    CHECK(x.send(2) == 25 && game.follows == 1);
    CHECK(x.order(1) == 25 && x.order(2) == 25 && !game.stands);
    CHECK(x.send(3) == 25 && game.spawns == 3);
    game.refuse_delete = false;
    CHECK(x.send(0) == 1 && !game.get(first).ref.valid() && !game.slots[4].ref.valid());
    for (int i = 0; i < 4; ++i) {
        GuestRun y;
        if (i == 0) game.switch_on_spawn = true;
        if (i == 1) game.switch_on_wait = true;
        if (i == 2) game.partner = {2, 13};
        if (i == 3) game.persistent = {2, 13};
        CHECK(y.send(1) == (i < 2 ? 7 : 81));
        CHECK(game.deletes == (i < 2 ? 1u : 0u) && !game.follows && game.releases == 1);
        CHECK(y.send(0) == 82);
    }
}

void guest_lifecycle() {
    for (int i = 0; i < 12; ++i) {
        GuestRun x;
        CHECK(x.send(1) == 1);
        auto& e = game.get(game.following);
        switch (i) {
            case 0: game.me = replacement; break;
            case 1: game.loading = true; break;
            case 2: game.foot = false; break;
            case 3: game.origin.x += 80.f; break;
            case 4: game.guest_dead = true; break;
            case 5: e.ref.generation++; break;
            case 6: e.key ^= 1ull << 49; break;
            case 7: e.protected_ped = true; break;
            case 8: e.mission = true; break;
            case 9: e.held = false; break;
            case 10: game.partner = e.ref; break;
            case 11: game.persistent = e.ref; break;
        }
        for (unsigned action = 0; action < 4 + sizeof guests::gestures / sizeof *guests::gestures; ++action) {
            const int status = x.order(action);
            CHECK(status == 82 || status == 4 || status == 7);
        }
        CHECK(!game.stands && !game.regroups && !game.poses && game.follows == 1 && !game.deletes);
        x.session.observe(game.me);
        CHECK(game.deletes == (i < 5 ? 1u : 0u));
        CHECK(x.send(0) == 82 && game.follows == 1);
    }
}

void garage() {
    Run x;
    CHECK(x.send(41, coupe, 2, 7) == 1 && game.restores == 1);
    CHECK(x.scenes.room.bays() == 4 && game.slots[2].heading == scene::pi);
    game.origin.x += 1.f;
    game.heading = 1.2f;
    CHECK(x.send(41, coupe, 2) == 23 && game.spawns == 1);
    CHECK(x.send(41, coupe, 0) == 1);
    CHECK(x.send(41, coupe, 1) == 1);
    CHECK(x.scenes.room.bays() == 7 && !game.deletes);
    for (int i = 2; i <= 4; ++i)
        CHECK(game.slots[i].owned && !game.slots[i].stolen && !game.slots[i].alarm && !game.slots[i].tracker);
    CHECK(game.slots[2].at.x == 16.25f && game.slots[3].at.x == 3.75f && game.slots[4].at.x == 10);
    CHECK(game.slots[4].heading == scene::pi && game.slots[3].at.y == 23);
    game.slots[2].occupied = true;
    game.slots[3].passengers = 1;
    game.slots[4].speed = 5;
    CHECK(x.send(42) == 25 && game.deletes == 0 && !game.waits);
    game.slots[4].at.x += 6.f; // Taken for a drive.
    game.slots[2].occupied = false;
    game.slots[3].passengers = 0;
    CHECK(x.send(42) == 1 && game.deletes == 2 && !x.scenes.room.bays() && !game.waits);
    CHECK(game.slots[4].ref.valid());
    game.restored = false;
    CHECK(x.send(41, coupe, 0, 7) == 9 && x.scenes.room.bays() == 1);
    game.origin.y += 100;
    CHECK(x.send(41, coupe, 1) == 24);
    game.slots[5].mission = true;
    CHECK(x.send(42) == 25 && game.deletes == 2 && !game.waits);
    game.slots[5].key ^= 1ull << 56;
    CHECK(x.send(42) == 1 && game.deletes == 2);

    // Two delayed deletions share one wait. The last car has a driver.
    Run delayed;
    for (unsigned i = 0; i < 3; ++i) CHECK(delayed.send(41, coupe, i) == 1);
    game.defer_vehicle_delete = true;
    game.slots[4].occupied = true;
    CHECK(delayed.send(42) == 25 && game.deletes == 2 && game.waits == 1);
    CHECK(delayed.scenes.room.bays() == 4 && game.slots[4].ref.valid());
    game.slots[4].occupied = false;
    game.refuse_delete = true;
    CHECK(delayed.send(42) == 25 && game.deletes == 3 && game.waits == 2);
    CHECK(delayed.scenes.room.bays() == 4 && game.slots[4].ref.valid());
    game.refuse_delete = false;
    CHECK(delayed.send(42) == 1 && game.deletes == 4 && game.waits == 3);
    CHECK(!delayed.scenes.room.bays());
}

void malformed() {
    Run x;
    CHECK(x.send(41) == 5 && x.send(41, coupe, 3) == 5 && x.send(41, coupe, 2, 8) == 5);
    CHECK(x.send(42, 1) == 5 && x.send(42, 0, 1) == 5 && x.send(42, 0, 0, 1) == 5);
    CHECK(x.send(50, 6) == 5 && x.send(50, 1ull << 32) == 5 && x.send(50, 0, 0, 1) == 5);
    for (auto flags : {3u, 24u, 32u, 0xfffffffdu}) CHECK(x.send(50, 0, flags) == 5);
    CHECK(x.send(50, 2) == 28 && x.send(52, animal_keys[15]) == 28 && x.send(52, animal_keys[24]) == 28);
    CHECK(x.send(52, animal_keys[16], 3) == 5 && x.send(52, animal_keys[16], 0, 1) == 5);
    CHECK(x.send(51, 1) == 5 && x.send(51, 0, 1) == 5 && x.send(51, 0, 0, 1) == 5);
    game.foot = false;
    CHECK(x.send(41, coupe) == 4 && x.send(50) == 4 && x.send(52, animal_keys[16]) == 4);
    game.foot = true;
    game.unavailable = 0xBC7CEFEA7DA35C12ull;
    CHECK(x.send(41, coupe) == 26 && x.send(50) == 26 && x.send(52, animal_keys[16]) == 26);
    game.unavailable = 0;
    game.occupied = true;
    CHECK(x.send(41, coupe) == 24 && x.send(52, animal_keys[16]) == 24);
    game.origin.x = std::numeric_limits<float>::quiet_NaN();
    CHECK(x.send(41, coupe) == 24 && x.send(50) == 24);
    CHECK(!game.spawns && !game.deletes);
}

void compact() {
    Run x;
    game.heading = 1.5f;
    for (unsigned i = 16; i < 24; ++i) {
        const auto side = i % 3;
        CHECK(x.send(52, animal_keys[i], side) == 1);
        const auto& animal = game.slots[game.spawns + 1];
        CHECK(animal.visible && animal.key == animal_keys[i]);
        CHECK(animal.heading == 1.5f + scene::pi);
        CHECK(animal.at.x == game.origin.x + (side == 1 ? -2.5f : side == 2 ? 2.5f : 0.f));
        CHECK(animal.at.y == game.origin.y + (side ? 0.f : 2.5f));
        CHECK(animal.at.z == 6.f && !game.probes);
    }
    CHECK(game.releases == 8 && !game.requested);
    CHECK(x.send(51) == 1 && !game.deletes); // Singles aren't part of a wave.
}

void all_waves() {
    constexpr unsigned groups[] = {16, 20, 24, 28, 4, 8};
    for (unsigned pick = 0; pick < 6; ++pick) {
        for (unsigned outside = 0; outside <= 1; ++outside) {
            for (unsigned size = 0; size <= 2; ++size) {
                for (unsigned time = 0; time <= 2; ++time) {
                    Run x;
                    const int status = x.send(50, pick, size | outside << 2 | time << 3);
                    if (!outside && pick >= 2) { CHECK(status == 28); continue; }
                    CHECK(status == 1 && game.spawns == 0 && x.send(50) == 27);
                    const auto n = 2 * (size + 1);
                    auto& wave = x.scenes.storm;
                    const auto deadline = game.now + (15000u << time);
                    CHECK(wave.remaining() == n && !wave.live());
                    for (unsigned i = 0; i < n; ++i) {
                        x.advance(600);
                        CHECK(wave.remaining() == n - 1 - i && wave.live() == i + 1);
                        const auto& animal = game.slots[i + 2];
                        CHECK(animal.visible && animal.held && animal.key == animal_keys[groups[pick] + i % 4]);
                        const float expected = n == 2 ? scene::pi * (i ? 6.f : 8.f) / 7.f
                                                      : scene::pi * (1.f - 2.f * i / n);
                        if (n == 2) {
                            const float dx = animal.at.x - game.origin.x;
                            const float dy = animal.at.y - game.origin.y;
                            CHECK(dy > 0.f && (i ? dx > 0.f : dx < 0.f));
                            CHECK(std::fabs(std::hypot(dx, dy) - (outside ? 6.f : 2.5f)) < .00001f);
                        }
                        CHECK(std::fabs(animal.heading - expected) < .00001f);
                        CHECK(animal.at.z == (outside ? 5.f : 6.f));
                        x.advance(50);
                        CHECK(!wave.checking);
                    }
                    CHECK(!game.waits && game.releases == n && game.probes == (outside ? n : 0u));
                    game.now = deadline - 1;
                    x.advance(0);
                    CHECK(wave.live() == n);
                    x.advance(1);
                    CHECK(!wave.live() && !wave.remaining() && game.deletes == n);
                    CHECK(!game.requested && x.send(51) == 1 && game.deletes == n);
                }
            }
        }
    }
}

void quick_waves() {
    // Lock the protocol to the menu. Include the actual predator keys so
    // adding or moving a catalog row cannot silently mix in other animals.
    constexpr unsigned flags[] = {22, 10, 14, 22, 22, 22};
    constexpr unsigned models[][6] = {
        {4, 7, 6, 9, 5, 10}, {22, 17, 21, 19, 16, 23},
        {27, 27, 27, 27, 27, 27}, {30, 30, 31, 31, 11, 11},
        {4, 4, 5, 5, 7, 7}, {0, 1, 3, 0, 1, 3},
    };
    constexpr uint64_t predators[] = {
        0xE7F7F58DC54686D9ull, 0x26417F50D0746FE7ull, 0xFC68E808B510F820ull,
        0xDF44DF5198CAF527ull, 0xC6E7E49266B1EE9Full, 0x2FFE1F58C74E6F91ull,
    };
    constexpr unsigned gap[] = {220, 230, 180, 180, 140, 190};
    constexpr unsigned after_pair[] = {1500, 230, 850, 1050, 510, 190};
    static_assert(scene::preset_count == 6);
    for (unsigned w = 0; w < scene::preset_count; ++w) {
        Run x;
        for (unsigned f = 0; f < 32; ++f)
            if (f != flags[w]) CHECK(x.send(50, 6 + w, f) == 5);
        CHECK(x.send(50, 13, flags[w]) == 5 && x.send(50, 6 + w, flags[w], 1) == 5);
        CHECK(x.send(50, 6 + w, flags[w]) == 1 && x.send(50, 6, 22) == 27);
        auto& wave = x.scenes.storm;
        const auto end = game.now + (w == 0 || w >= 3 ? 60000u : 30000u);
        CHECK(wave.remaining() == 6 && !wave.live());
        for (unsigned i = 0; i < 6; ++i) {
            if (i) {
                x.advance((i % 2 ? gap[w] : after_pair[w]) - 1);
                CHECK(game.spawns == i);
            }
            x.advance(i ? 1 : 0);
            const auto& item = game.slots[i + 2];
            CHECK(game.spawns == i + 1 && wave.live() + wave.remaining() == 6);
            CHECK(item.held && item.visible && item.key == animal_keys[models[w][i]]);
            const auto dx = item.at.x - game.origin.x, dy = item.at.y - game.origin.y;
            if (w == 0) CHECK(item.key == predators[i] && dy > 0.f);
            if (w == 1) CHECK(item.at.z == 6.f && !game.probes);
            if (w == 2) {
                CHECK(dx == (i % 2 ? 2.f : -2.f) && dy == (1 + i / 2) * 3.f);
                CHECK(item.heading == game.heading);
            } else {
                CHECK(std::fabs(std::hypot(dx, dy) - (w == 1 ? 2.5f : 8.f)) < .00001f);
            }
            if ((w == 3 || w == 4) && i % 2) {
                const auto other = game.slots[i + 1].at;
                CHECK(std::fabs(dx + other.x - game.origin.x) < .00001f);
                CHECK(std::fabs(dy + other.y - game.origin.y) < .00001f);
            }
            for (unsigned j = 0; j < i; ++j)
                CHECK(scene::distance2(item.at, game.slots[j + 2].at) > 4.f);
            x.advance(50);
            CHECK(!wave.checking);
        }
        CHECK(game.releases == 6 && !game.waits && !game.requested);
        game.now = end;
        x.advance(0, false);
        CHECK(!wave.live() && !wave.remaining() && game.deletes == 6);
        CHECK(x.send(50, 0) == 1);
        x.advance(0);
        CHECK(game.slots[8].key == animal_keys[16]); // no leaked preset
        CHECK(x.send(51) == 1);
    }
    Run x;
    CHECK(x.send(50, 6, 22) == 1);
    x.advance(0);
    game.slots[2].ready = false;
    x.advance(1500);
    CHECK(game.spawns == 1 && x.scenes.storm.checking);
    x.advance(500);
    CHECK(game.deletes == 1 && !x.scenes.storm.checking);
    x.advance(5000);
    CHECK(game.spawns == 2 && game.slots[3].key == predators[1]);
    CHECK(x.send(51) == 1 && game.deletes == 2);
    x.advance(5000);
    CHECK(game.spawns == 2 && !x.scenes.storm.remaining());
}

void aftershock_rounds() {
    {
        Run x;
        const auto start = game.now;
        auto& wave = x.scenes.storm;
        for (unsigned f = 0; f < 32; ++f)
            if (f != 22) CHECK(x.send(50, 12, f) == 5);
        CHECK(x.send(50, 12, 22, 1) == 5 && x.send(50, 12, 22) == 1);
        constexpr unsigned sequence[] = {0, 5, 4};
        for (unsigned act = 0; act < 3; ++act) {
            CHECK(wave.round == act + 1 && wave.expiry == start + 60000);
            CHECK(wave.preset == &scene::quick_waves[sequence[act]]);
            CHECK(!wave.live() && wave.remaining() == 6 && game.deletes == act * 6);
            for (unsigned i = 0; i < 6; ++i) {
                x.advance(i ? 1500 : 0);
                CHECK(game.spawns == act * 6 + i + 1 && wave.live() == i + 1);
                CHECK(game.slots[game.spawns + 1].key == animal_keys[wave.preset->models[i]]);
                x.advance(50);
                CHECK(!wave.checking && wave.live() + wave.remaining() == 6);
            }
            game.now = start + (act + 1) * 20000 - 1;
            x.advance(0);
            CHECK(wave.live() == 6 && x.send(50, 12, 22) == 27);
            x.advance(1);
        }
        CHECK(!wave.owner.valid() && !wave.live() && !wave.remaining());
        CHECK(game.deletes == 18 && game.releases == 18 && !game.waits);
    }
    {
        Run x;
        CHECK(x.send(50, 12, 22) == 1);
        game.loaded = false;
        x.advance(0);
        CHECK(game.requested);
        x.advance(41000); // long hitch skips the reptile round and cancels loading
        CHECK(!game.requested && !game.spawns && x.scenes.storm.round == 3);
        game.loaded = true;
        x.advance(0);
        CHECK(game.spawns == 1 && game.slots[2].key == animal_keys[4]);
        CHECK(x.send(51) == 1);
        x.advance(20000);
        CHECK(game.spawns == 1 && !x.scenes.storm.remaining());
    }
    {
        Run x;
        CHECK(x.send(50, 12, 22) == 1);
        x.advance(0);
        game.refuse_delete = true;
        x.advance(20000);
        x.advance(20000);
        CHECK(!x.scenes.storm.owner.valid() && x.scenes.storm.live() == 1);
        CHECK(game.spawns == 1 && !x.scenes.storm.remaining());
        game.refuse_delete = false;
        CHECK(x.send(51) == 1);
    }
    {
        Run x;
        CHECK(x.send(50, 12, 22) == 1);
        game.occupied = true;
        for (unsigned i = 0; i < 7; ++i) x.advance(1600);
        CHECK(!game.spawns && x.scenes.storm.remaining() == 6 && game.releases == 6);
        game.occupied = false;
        game.origin.x += 10.f;
        x.advance(8800);
        x.advance(0);
        CHECK(game.spawns == 1 && game.slots[2].key == animal_keys[0]);
        game.origin.x += 6.f; // 16 m from the original start
        x.advance(50, false);
        CHECK(!x.scenes.storm.owner.valid() && game.deletes == 1);
    }
}

void interruptions() {
    {
        Run busy;
        CHECK(busy.send(50) == 1);
        busy.advance(0, false);
        CHECK(!game.requests && !game.spawns && busy.scenes.storm.remaining() == 2);
        busy.advance(0);
        CHECK(busy.scenes.storm.live() == 1);
        busy.advance(15000, false);
        CHECK(!busy.scenes.storm.owner.valid() && !busy.scenes.storm.live());
        CHECK(!busy.scenes.storm.remaining() && game.deletes == 1);
    }
    {
        Run loading;
        game.loaded = false;
        CHECK(loading.send(50) == 1);
        loading.advance(0);
        CHECK(game.requested && !game.spawns);
        game.me = replacement;
        loading.advance(1, false);
        CHECK(!game.requested && game.releases == 1 && !loading.scenes.storm.remaining());
    }
    for (bool rejected : {false, true}) {
        Run blocked;
        game.ped_latency = 15000;
        game.reject_ped = rejected;
        CHECK(blocked.send(50) == 1);
        blocked.advance(0);
        CHECK(!blocked.scenes.storm.owner.valid() && !blocked.scenes.storm.remaining());
        CHECK(!blocked.scenes.storm.live() && !game.requested && game.releases == 1);
        CHECK(game.deletes == (rejected ? 0u : 1u) && !game.slots[2].visible);
        blocked.advance(1000);
        CHECK(game.requests == 1);
    }
    for (unsigned reason = 0; reason < 5; ++reason) {
        Run x;
        CHECK(x.send(50) == 1);
        if (reason == 4) game.switch_on_spawn = true;
        x.advance(0);
        if (!reason) game.me = replacement;
        if (reason == 1) game.origin.x += 7.f;
        if (reason == 2) game.foot = false;
        if (reason == 3) game.dying = true;
        x.advance(200, false);
        CHECK(!x.scenes.storm.live() && !x.scenes.storm.remaining());
        CHECK(game.deletes == 1 && game.spawns == 1 && game.releases == 1);
    }
    Run x;
    game.loaded = false;
    CHECK(x.send(50) == 1);
    x.advance(0);
    CHECK(game.requested && !game.spawns);
    CHECK(x.send(51) == 1 && game.releases == 1 && !game.requested);
    x.advance(1000);
    CHECK(!game.spawns && !game.waits);
    CHECK(x.send(50) == 1);
    x.advance(0);
    x.advance(4000);
    CHECK(game.releases == 2 && !game.spawns && x.scenes.storm.remaining() == 1);
    game.loaded = true;
    x.advance(600);
    game.slots[2].ready = false;
    x.advance(2000);
    CHECK(game.spawns == 1 && game.deletes == 1 && game.releases == 3);
}

void isolation() {
    Run x;
    CHECK(x.send(41, coupe) == 1 && x.send(50, 0, 2) == 1);
    for (int i = 0; i < 6; ++i) {
        x.advance(600);
        x.advance(50);
    }
    game.slots[3].protected_ped = true;
    game.slots[4].ref.generation++;
    game.slots[5].key ^= 1ull << 50;
    game.slots[6].mission = true;
    game.slots[7].car = true;
    game.refuse_delete = true;
    CHECK(x.send(51) == 25 && game.deletes == 1 && x.scenes.storm.live() == 2);
    CHECK(x.send(50) == 27);
    game.refuse_delete = false;
    CHECK(x.send(51) == 25 && game.deletes == 2);
    game.slots[6].mission = false;
    CHECK(x.send(51) == 1 && game.deletes == 3 && x.scenes.room.bays() == 1);
    CHECK(x.send(42) == 1 && game.deletes == 4);
}
} // namespace

int main() {
    lead_readiness();
    audition_guards();
    audition_control_diagnostic();
    audition_delayed_handoff();
    audition_return();
    audition_deadline();
    audition_deferred_return();
    audition_return_confirmation();
    audition_game_switch();
    audition_recovery();
    named_auditions();
    named_audition_failures();
    companion();
    guest_orders();
    guest_gestures();
    guest_failures();
    guest_lifecycle();
    garage();
    malformed();
    compact();
    all_waves();
    quick_waves();
    aftershock_rounds();
    interruptions();
    isolation();
    std::puts("Vice Visor offline scenes passed 108 custom combinations, 7 presets, 32 guests, lead and audition checks.");
}
