// C++17, offline. The real create() is covered by spawn_test.cpp. This
// fixture exercises the streaming boundary without a game, SDK or DLL.
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <initializer_list>
#include <type_traits>

#define CHECK(expr) do { if (!(expr)) { \
    std::fprintf(stderr, "wildlife_test.cpp line %d: %s\n", __LINE__, #expr); \
    std::exit(EXIT_FAILURE); \
} } while (false)

namespace {
constexpr int FALSE = 0;
struct Entity {
    uint64_t id = 0, generation = 0;
    bool valid() const { return id || generation; }
    bool operator==(Entity other) const { return id == other.id && generation == other.generation; }
    bool operator!=(Entity other) const { return !(*this == other); }
};
using Ped = Entity;
constexpr Ped player{1, 1}, replacement{1, 2};
constexpr Entity spawned{2, 1};
struct Request {
    uint32_t id, op;
    uint64_t value;
    uint32_t flags, reserved;
};
struct PedVisibility {
    unsigned checks = 0, elapsed_ms = 0;
    bool visible = false, ready = false;
};
constexpr uint64_t polar = 0x2FFE1F58C74E6F91ull, old_polar = 0xA10C2CC40A899475ull;
constexpr uint64_t catalog[] = {
    0xD824844D21A18524ull, 0x4F1EA219DAA1FD01ull, 0x09DF2A8FEA549FC7ull, 0x60B6B703517AE350ull,
    0xE7F7F58DC54686D9ull, 0xC6E7E49266B1EE9Full, 0xFC68E808B510F820ull, 0x26417F50D0746FE7ull,
    0x77DC3510037DCE9Bull, 0xDF44DF5198CAF527ull, polar, 0x63CD79FA8E9A2350ull,
    0xF5D268E5D381D898ull, 0x2B85548FF876EBACull, 0xDA416CD962204047ull, 0x00B008B15630F9F8ull,
    0xE69175F200B551C1ull, 0x4CEF56F74A60D46Aull, 0xC968E5447A26CB76ull, 0xEB46F3055CFCD3B6ull,
    0x11407CE84A6C4684ull, 0xB2C77AE94D15791Cull, 0xFB70E5F41A8EB361ull, 0x8C685EA75A1C78D2ull,
    0xD4B6BD5542F359A2ull, 0xF85DA27F7CF047AEull, 0x19C29F14560B5178ull, 0xF54FE917BD4C3602ull,
    0xF5AFAB9D3DC3D199ull, 0xC24CB5299FDF7046ull, 0xCAFD90900985BFF8ull, 0x7527005B005C813Eull,
};

struct Scene {
    Ped current = player;
    bool on_foot = true, is_ped = true, switch_player = false, enter_vehicle = false;
    unsigned requests = 0, loads = 0, classifications = 0, releases = 0, waits = 0, creates = 0;
    unsigned ready_after = 0, frame_ms = 50;
    uint64_t key = polar;
    Request delivered{};
    int result = 1;
} scene;

Ped local_player() { return scene.current; }
namespace PED {
int IS_PED_ON_FOOT(Ped p) { CHECK(p == scene.current); return scene.on_foot; }
}
uint64_t GetTickCount64() { return 0xfffffff0ull + scene.waits * scene.frame_ms; }
void scriptWait(unsigned delay) {
    CHECK(delay == 50 && ++scene.waits <= 80 && scene.releases == 0);
    if (scene.switch_player) scene.current = replacement;
    if (scene.enter_vehicle) scene.on_foot = false;
}

namespace vh {
template<typename Result, typename Key, typename... Args>
Result invoke(uint64_t native, Key key, Args... args) {
    static_assert(sizeof(Key) == 8, "Streaming requires a full 64-bit model key");
    CHECK(key == scene.key && scene.releases == 0);
    if constexpr (std::is_void_v<Result>) {
        if constexpr (sizeof...(Args) == 1) {
            CHECK(native == 0x9DB903CF05D701C5ull && ((args == FALSE) && ...));
            ++scene.requests;
        } else {
            static_assert(sizeof...(Args) == 0);
            CHECK(native == 0xD742B065B5269106ull && scene.requests > 0);
            ++scene.releases;
        }
    } else {
        static_assert(std::is_same_v<Result, bool> && sizeof...(Args) == 0);
        CHECK(scene.requests > 0);
        if (native == 0x622A2E49ED7C4747ull) {
            ++scene.loads;
            return scene.waits >= scene.ready_after;
        }
        CHECK(native == 0x292E82253C0F6216ull);
        ++scene.classifications;
        return scene.is_ped;
    }
}
}

int create(const Request& r, Ped p, Entity* out, PedVisibility* check) {
    CHECK(p == player && scene.current == p && ++scene.creates == 1 && scene.releases == 0);
    if (scene.requests) {
        CHECK(scene.is_ped && scene.classifications && scene.waits >= scene.ready_after);
        CHECK(r.value == scene.key && scene.on_foot);
    }
    scene.delivered = r;
    if (out) *out = spawned;
    if (check) check->checks = 7;
    return scene.result;
}

#include "../wildlife.hpp"

constexpr Request animal{42, 2, polar, 10, 0};

void all_models() {
    CHECK(wildlife_key(0x4E96EEC008E84A97ull) == catalog[16]);
    CHECK(wildlife_key(0x5FA031C389DF74ADull) == catalog[19]);
    CHECK(wildlife_key(0x00DA84A590E30D7Cull) == catalog[30]);
    for (const auto key : catalog) {
        scene = {};
        scene.key = key;
        scene.ready_after = 3;
        StreamReport report{};
        Entity out{};
        PedVisibility check{};
        CHECK(create_streamed({42, 2, key, 10, 0}, player, &out, &check, report) == 1);
        CHECK(report.key == key && report.wildlife && report.loaded && report.ped);
        CHECK(report.elapsed_ms == 150 && scene.waits == 3 && scene.requests == 4);
        CHECK(scene.requests == scene.loads && scene.releases == 1 && scene.creates == 1);
        CHECK(out == spawned && check.checks == 7);
        CHECK(scene.delivered.id == 42 && scene.delivered.op == 2 && scene.delivered.flags == 10);
    }
    scene = {};
    StreamReport report{};
    const Request legacy{1, 2, old_polar, 0, 0};
    CHECK(create_streamed(legacy, player, nullptr, nullptr, report) == 1);
    CHECK(report.key == polar && scene.delivered.value == polar && legacy.value == old_polar);
    CHECK(scene.requests == 1 && scene.releases == 1 && scene.creates == 1 && !scene.waits);
}

void bypass() {
    // A colliding low word must never turn an ordinary pedestrian into a bear.
    for (const Request r : {Request{2, 1, old_polar, 16, 3}, Request{3, 3, polar, 0, 0},
                            Request{4, 2, 0xB5B217768F8F56F3ull, 2, 0},
                            Request{5, 2, polar ^ (1ull << 48), 2, 0}}) {
        scene = {};
        scene.result = 8;
        StreamReport report{1, true, true, true, 333};
        CHECK(create_streamed(r, player, nullptr, nullptr, report) == 8);
        CHECK(!report.wildlife && !report.loaded && !report.ped && !report.elapsed_ms);
        CHECK(report.key == r.value && scene.delivered.value == r.value);
        CHECK(scene.delivered.flags == r.flags && scene.delivered.reserved == r.reserved);
        CHECK(!scene.requests && !scene.releases && !scene.waits && scene.creates == 1);
    }
}

void rejected_before_request() {
    scene = {};
    StreamReport report{};
    for (unsigned flags : {3u, 12u, 16u, 32u})
        CHECK(create_streamed({1, 2, polar, flags, 0}, player, nullptr, nullptr, report) == 5);
    CHECK(create_streamed({1, 2, polar, 0, 1}, player, nullptr, nullptr, report) == 5);
    CHECK(create_streamed(animal, {}, nullptr, nullptr, report) == 7);
    CHECK(create_streamed(animal, replacement, nullptr, nullptr, report) == 7);
    scene.on_foot = false;
    CHECK(create_streamed(animal, player, nullptr, nullptr, report) == 4);
    CHECK(!scene.requests && !scene.creates && !scene.releases);
}

void interrupted() {
    for (int result : {4, 7}) {
        scene = {};
        scene.ready_after = 1;
        scene.enter_vehicle = result == 4;
        scene.switch_player = result == 7;
        StreamReport report{};
        CHECK(create_streamed(animal, player, nullptr, nullptr, report) == result);
        CHECK(scene.waits == 1 && scene.requests == 1 && scene.releases == 1 && !scene.creates);
    }
}

void failures() {
    StreamReport report{};
    scene = {};
    scene.is_ped = false;
    CHECK(create_streamed(animal, player, nullptr, nullptr, report) == 16);
    CHECK(report.loaded && !report.ped && !scene.creates && scene.releases == 1);
    for (unsigned step : {50u, 250u, 0u}) {
        scene = {};
        scene.ready_after = 999;
        scene.frame_ms = step;
        CHECK(create_streamed(animal, player, nullptr, nullptr, report) == 17);
        CHECK(!report.loaded && report.ped && !scene.creates && scene.releases == 1);
        CHECK(scene.waits == (step ? 4000u / step : 80u));
        CHECK(report.elapsed_ms == (step ? 4000u : 0u));
    }
    for (int result : {2, 7, 11}) {
        scene = {};
        scene.result = result;
        CHECK(create_streamed(animal, player, nullptr, nullptr, report) == result);
        CHECK(scene.creates == 1 && scene.releases == 1 && !scene.waits);
    }
}
}

int main() {
    all_models();
    bypass();
    rejected_before_request();
    interrupted();
    failures();
    std::puts("Vice Visor offline wildlife: 5 groups passed, 32 models and legacy polar bear.");
}
