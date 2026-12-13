// Standalone C++17 mock. No SDK, live game or player data required.
#include <cstdint>
#include <cstdio>
#include <cstdlib>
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
} game;

Ped local_player() { return game.current; }
uint64_t GetTickCount64() { return game.now; }
bool nativeExists(uint64_t id) {
    CHECK(id == 0x543FAA0BF5D54848ull || id == 0x770BD74372134FD0ull);
    return game.supported;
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
}
bool giveWeapon(Ped p, uint32_t id) {
    CHECK(p == first && game.current == first && !game.bag.count(id));
    if (++game.grants <= game.limit) game.bag.insert(id);
    if (game.swap) game.current = other;
    if (game.slow) game.now += 16000;
    return true; // Pretend to succeed so tests require real readback.
}

#include "../loadouts.hpp"

int main() {
    CHECK(player_inventory(37, 1, first) == 5);
    CHECK(player_inventory(38, 4, first) == 5);
    CHECK(player_inventory(38, 1ull << 32, first) == 5);
    CHECK(player_inventory(39, 0, first) == 5);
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
    for (unsigned i = 0; i < 4; ++i) {
        game = {};
        const auto& items = player_sets[i];
        game.bag.insert(123);
        game.bag.insert(items[1]);
        CHECK(player_inventory(38, i, first) == 1 && game.grants == 2);
        CHECK(game.bag.size() == 4 && game.bag.count(123));
        CHECK(player_inventory(38, i, first) == 19 && game.grants == 2);
    }
    game = {};
    game.limit = 0;
    CHECK(player_inventory(38, 0, first) == 21 && game.grants == 3);
    game = {};
    game.limit = 1;
    CHECK(player_inventory(38, 0, first) == 20 && game.bag.size() == 1);
    game = {};
    game.swap = true;
    CHECK(player_inventory(38, 1, first) == 7 && game.grants == 1);
    game = {};
    game.slow = true;
    CHECK(player_inventory(38, 2, first) == 20 && game.grants == 1);
    std::puts("PASS current refill, four sets, ownership, identity, failures and time limit");
}
