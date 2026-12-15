// Standalone C++17 mock. No SDK, live game or player data required.
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <map>
#include <set>

#define CHECK(expr) do { if (!(expr)) { \
    std::fprintf(stderr, "loadouts_test.cpp line %d: %s\n", __LINE__, #expr); \
    std::exit(EXIT_FAILURE); \
} } while (false)

constexpr int FALSE = 0;
struct Ped {
    uint64_t a = 0, b = 0;
    bool valid() const { return a || b; }
    bool operator==(Ped other) const { return a == other.a && b == other.b; }
};
constexpr Ped first{5, 1}, other{5, 2};
struct Game {
    Ped current = first;
    bool dying = false, supported = true, swap = false, slow = false;
    int accepted = 0x101, refills = 0, grants = 0, limit = 3;
    uint64_t now = 0;
    std::set<uint32_t> bag;
    std::set<uint32_t> delayed;
    unsigned waits = 0, deliver_after = 0;
    bool change_on_wait = false;
    uint64_t unavailable = 0;
    std::map<uint32_t, uint32_t> types;
    std::map<uint32_t, int> capacities, balances, writes;
    std::set<uint32_t> refused;
    int accepts_up_to = 999;
} game;

Ped local_player() { return game.current; }
uint64_t GetTickCount64() { return game.now; }
void scriptWait(unsigned ms) {
    CHECK(ms == 50 && ++game.waits <= 5);
    game.now += ms;
    if (game.change_on_wait) game.current = other;
    if (game.waits == game.deliver_after)
        game.bag.insert(game.delayed.begin(), game.delayed.end());
}
bool nativeExists(uint64_t id) {
    CHECK(id == 0x543FAA0BF5D54848ull || id == 0x770BD74372134FD0ull ||
          id == 0xCD94608B80152C74ull || id == 0x85DF36CC23E9EDD3ull ||
          id == 0xAA86B93EC62DDFCEull || id == 0xEE189281A02E1E0Full);
    return game.supported && game.unavailable != id;
}
namespace PED {
int IS_PED_DEAD_OR_DYING(Ped p, int) { CHECK(p == first); return game.dying ? 0x101 : 0x100; }
}
namespace WEAPON {
int _REFILL_AMMO_IN_CURRENT_PED_WEAPON(Ped p) {
    CHECK(game.supported && p == first);
    ++game.refills;
    return game.accepted;
}
int HAS_PED_GOT_WEAPON(Ped p, uint32_t id, int index, int flag) {
    CHECK(game.supported && p == first && game.current == first && !index && !flag);
    return 0x100 | int(game.bag.count(id));
}
uint32_t GET_PED_AMMO_TYPE_FROM_WEAPON(Ped p, uint32_t id) {
    CHECK(game.supported && p == first && game.current == first && game.bag.count(id));
    return game.types[id];
}
int GET_MAX_AMMO(Ped p, uint64_t out, uint32_t id) {
    CHECK(p == game.current && out && out % 8 == 0 && game.bag.count(id));
    if (!game.capacities.count(id)) return 0x100;
    *reinterpret_cast<int*>(out) = game.capacities[id];
    return 0x101;
}
int GET_PED_AMMO_BY_TYPE(Ped p, uint32_t type) {
    CHECK(p == game.current && type && type != UINT32_MAX);
    return game.balances[type];
}
void SET_PED_AMMO_BY_TYPE(Ped p, uint32_t type, int value, uint32_t context) {
    CHECK(p == game.current && type && !context && value > game.balances[type]);
    ++game.writes[type];
    if (!game.refused.count(type)) game.balances[type] = value > game.accepts_up_to ? game.accepts_up_to : value;
    if (game.swap) game.current = other;
}
}
bool giveWeapon(Ped p, uint32_t id) {
    CHECK(p == first && game.current == first && !game.bag.count(id));
    if (++game.grants <= game.limit)
        (game.deliver_after ? game.delayed : game.bag).insert(id);
    if (game.swap) game.current = other;
    if (game.slow) game.now += 16000;
    return true; // Pretend to succeed so tests require real readback.
}

#include "../loadouts.hpp"

void test_all_reserves() {
    uint32_t fingerprint = 2166136261u;
    for (const auto key : refill_catalog) fingerprint = (fingerprint ^ key) * 16777619u;
    CHECK(sizeof(refill_catalog) / sizeof(refill_catalog[0]) == 117 && fingerprint == 0xA32277F9u);
    game = {};
    CHECK(player_inventory(39, 0, first) == 18 && game.writes.empty());
    const auto a = refill_catalog[0], b = refill_catalog[1], c = refill_catalog[113];
    game.bag = {a, b, c, player_sets[3][0]};
    game.types = {{a, 101}, {b, 101}, {c, 102}, {refill_catalog[2], 103}};
    game.capacities = {{a, 45}, {b, 60}, {c, 20}};
    game.balances = {{101, 0}, {102, 2}};
    const auto before = game;
    for (auto id : {0x770BD74372134FD0ull, 0xCD94608B80152C74ull, 0x85DF36CC23E9EDD3ull,
                    0xAA86B93EC62DDFCEull, 0xEE189281A02E1E0Full}) {
        game.unavailable = id;
        CHECK(player_inventory(39, 0, first) == 22 && game.writes.empty());
    }
    game = before;
    CHECK(player_inventory(39, 0, first) == 1);
    CHECK(game.balances[101] == 60 && game.balances[102] == 20);
    CHECK(game.writes.size() == 2 && game.writes[101] == 1 && game.writes[102] == 1);
    CHECK(!game.refills && !game.grants && game.bag == before.bag);
    game.writes.clear();
    game.balances[101] = 75;
    CHECK(player_inventory(39, 0, first) == 19 && game.writes.empty() && game.balances[101] == 75);
    game = before;
    game.refused.insert(101);
    CHECK(player_inventory(39, 0, first) == 20 && game.balances[101] == 0);
    CHECK(player_inventory(39, 0, first) == 21);
    game = before;
    game.accepts_up_to = 10;
    CHECK(player_inventory(39, 0, first) == 20 && game.balances[102] == 10);
    game = before;
    game.capacities.clear();
    CHECK(player_inventory(39, 0, first) == 21 && game.writes.empty());
    game = before;
    game.balances[101] = -1;
    game.capacities[c] = 0;
    CHECK(player_inventory(39, 0, first) == 21 && game.writes.empty());
    game = before;
    game.swap = true;
    CHECK(player_inventory(39, 0, first) == 7 && game.writes.size() == 1);
    game = {};
    for (const auto key : refill_catalog) {
        game.bag.insert(key);
        game.types[key] = key;
        game.capacities[key] = 30;
    }
    CHECK(player_inventory(39, 0, first) == 1);
    CHECK(game.writes.size() == 117 && !game.grants && !game.refills);
    for (const auto key : refill_catalog) CHECK(game.writes[key] == 1 && game.balances[key] == 30);
    game = {};
}

int main() {
    CHECK(player_inventory(37, 1, first) == 5);
    constexpr auto count = sizeof(player_sets) / sizeof(player_sets[0]);
    static_assert(count == 12);
    CHECK(player_inventory(38, count, first) == 5);
    CHECK(player_inventory(38, 1ull << 32, first) == 5);
    CHECK(player_inventory(39, 1, first) == 5);
    CHECK(player_inventory(39, 1ull << 32, first) == 5);
    CHECK(player_inventory(39, 0, other) == 7);
    CHECK(player_inventory(40, 0, first) == 5);
    CHECK(player_inventory(37, 0, {}) == 7);
    CHECK(player_inventory(38, 0, other) == 7);
    game.dying = true;
    CHECK(player_inventory(38, 0, first) == 7);
    game.dying = false;
    game.supported = false;
    CHECK(player_inventory(37, 0, first) == 22);
    CHECK(player_inventory(38, 0, first) == 22);
    CHECK(!game.refills && !game.grants);
    game.supported = true;
    CHECK(player_inventory(37, 0, first) == 1 && game.refills == 1);
    game.accepted = 0x100;
    CHECK(player_inventory(37, 0, first) == 18 && game.refills == 2);
    const std::set<uint32_t> catalog(refill_catalog, refill_catalog + 117);
    std::set<uint32_t> distinct;
    for (unsigned i = 0; i < count; ++i) {
        game = {};
        const auto& items = player_sets[i];
        for (auto key : items) CHECK(catalog.count(key) && distinct.insert(key).second);
        game.bag.insert(123);
        game.bag.insert(items[1]);
        CHECK(player_inventory(38, i, first) == 1 && game.grants == 2);
        CHECK(game.bag.size() == 4 && game.bag.count(123));
        CHECK(player_inventory(38, i, first) == 19 && game.grants == 2);
    }
    game = {};
    game.limit = 0;
    CHECK(player_inventory(38, 0, first) == 21 && game.grants == 3 && game.waits == 5);
    game = {};
    game.limit = 1;
    CHECK(player_inventory(38, 0, first) == 31 && game.bag.size() == 1);
    game = {};
    game.limit = 2;
    CHECK(player_inventory(38, 4, first) == 32 && game.grants == 3 && game.waits == 5);
    game = {};
    game.deliver_after = 3;
    CHECK(player_inventory(38, 4, first) == 1 && game.grants == 3 && game.waits == 3);
    game = {};
    game.deliver_after = 3;
    game.change_on_wait = true;
    CHECK(player_inventory(38, 5, first) == 7 && game.grants == 3 && game.waits == 1);
    game = {};
    game.swap = true;
    CHECK(player_inventory(38, 1, first) == 7 && game.grants == 1);
    game = {};
    game.slow = true;
    CHECK(player_inventory(38, 2, first) == 31 && game.grants == 1 && !game.waits);
    test_all_reserves();
    std::puts("PASS current refill, all owned reserves, twelve sets, deferred UI, identity, failures and time limit");
}
