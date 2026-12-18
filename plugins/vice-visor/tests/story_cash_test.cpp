// Standalone C++17. No game, SDK, memory edits or story saves.
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <initializer_list>

#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%d: %s\n", __LINE__, #x); std::abort(); } } while (0)

namespace {
constexpr int FALSE = 0;
struct Request { uint32_t id, op; uint64_t value; uint32_t flags, reserved; };
struct Ped {
    uint32_t id = 0;
    bool valid() const { return id != 0; }
    bool operator!=(Ped p) const { return p.id != id; }
};
struct Game {
    Ped player{1};
    bool loading = false, switching = false, dying = false;
    bool camera = true, faded_in = true, sdk_accepts = true;
    uint64_t missing = 0;
    unsigned calls = 0;
} game;

Ped local_player() { return game.player; }
bool nativeExists(uint64_t key) { return key != game.missing; }
int flag(bool b) { return b ? 0x1ff : 0x100; }
namespace DLC { int GET_IS_LOADING_SCREEN_ACTIVE() { return flag(game.loading); } }
namespace STREAMING { int IS_PLAYER_SWITCH_IN_PROGRESS() { return flag(game.switching); } }
namespace CAM {
int IS_GAMEPLAY_CAM_RENDERING() { return flag(game.camera); }
int IS_SCREEN_FADED_IN() { return flag(game.faded_in); }
}
namespace PED { int IS_PED_DEAD_OR_DYING(Ped, int) { return flag(game.dying); } }
int addStoryCash() {
    ++game.calls;
    return game.sdk_accepts ? 1 : 0;
}

#include "../story_cash.hpp"
} // namespace

int main() {
    story_cash::Session session;
    const Ped player = game.player;
    const auto send = [&](uint32_t id, uint64_t now = 0) {
        return session.apply({id, 58, 0, 0, 0}, player, now, addStoryCash);
    };
    for (Request bad : {Request{0, 58, 0, 0, 0}, Request{1, 57, 0, 0, 0},
                         Request{1, 58, 250000, 0, 0}, Request{1, 58, 0, 1, 0}, Request{1, 58, 0, 0, 1}}) {
        CHECK(session.apply(bad, player, 0, addStoryCash) == 5);
    }
    CHECK(session.apply({1, 58, 0, 0, 0}, player, 0, nullptr) == 2);
    game.missing = 0xAD6886E212DF34E0ull;
    CHECK(send(2) == 2);
    game.missing = 0;
    CHECK(session.apply({3, 58, 0, 0, 0}, {}, 0, addStoryCash) == 7);
    game.player = {2};
    CHECK(send(4) == 7);
    game.player = player;
    uint32_t next = 5;
    for (bool* blocked : {&game.loading, &game.switching, &game.dying, &game.camera, &game.faded_in}) {
        *blocked = !*blocked;
        CHECK(send(next) == 7);
        *blocked = !*blocked;
        CHECK(send(next++) == 77); // No automatic retry once playable.
    }
    CHECK(!game.calls);
    CHECK(send(10) == 1 && game.calls == 1);
    CHECK(send(11, 1999) == 77 && game.calls == 1);
    CHECK(send(10, 2000) == 77 && send(11, 2001) == 77 && game.calls == 1);
    game.sdk_accepts = false;
    CHECK(send(12, 2100) == 76 && game.calls == 2);
    game.sdk_accepts = true;
    CHECK(send(12, 4300) == 77 && game.calls == 2);
    CHECK(send(13, 4300) == 1 && game.calls == 3);

    story_cash::Session wrapped;
    CHECK(wrapped.apply({UINT32_MAX, 58, 0, 0, 0}, player, 0, addStoryCash) == 1);
    CHECK(wrapped.apply({1, 58, 0, 0, 0}, player, 2000, addStoryCash) == 1);
    CHECK(wrapped.apply({UINT32_MAX, 58, 0, 0, 0}, player, 4000, addStoryCash) == 77);
    CHECK(game.calls == 5);
    std::puts("Story cash checks passed.");
}
