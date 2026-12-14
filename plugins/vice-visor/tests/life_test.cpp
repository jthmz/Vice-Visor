// Standalone C++17 test with a mock read-only story API.
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <initializer_list>

#define CHECK(x) do { if (!(x)) { \
    std::fprintf(stderr, "life_test.cpp line %d: %s\n", __LINE__, #x); \
    std::exit(EXIT_FAILURE); \
} } while (false)

namespace {
struct Ped {
    uint64_t id = 0, generation = 0;
    bool valid() const { return id || generation; }
};
struct Vector3 { float x, y, z; };
constexpr Ped player{42, 3};
constexpr Vector3 sample_point{5.f, -1.f, 2.f};
uint64_t missing = 0;
int interior = 37, valid = 0x101, ready = 0x101;
unsigned probes = 0, validations = 0, checks = 0, old_calls = 0, calls = 0;
uint32_t reported_mode = 0, site = 0;
bool nativeExists(uint64_t id) { return id != missing; }
namespace INTERIOR {
int GET_INTERIOR_FROM_ENTITY(Ped p) {
    CHECK(p.id == player.id && p.generation == player.generation);
    ++probes;
    return interior;
}
int IS_VALID_INTERIOR(int id) {
    CHECK(id > 0 && id == interior);
    ++validations;
    return valid;
}
int IS_INTERIOR_READY(int id) {
    CHECK(id > 0 && id == interior && (valid & 0xff) == 1);
    ++checks;
    return ready;
}
}

#include "../life.hpp"

void v1(float x, float y, float z, uint32_t m) {
    CHECK(x == sample_point.x && y == sample_point.y && z == sample_point.z && m == 1);
    ++old_calls;
}
void v2(float x, float y, float z, uint32_t m, uint32_t state) {
    CHECK(x == sample_point.x && y == sample_point.y && z == sample_point.z);
    ++calls;
    reported_mode = m;
    site = state;
}
}

int main() {
    life::Reporter reporter;
    CHECK(!reporter);
    reporter.send(player, sample_point, 1);
    reporter.v1 = v1;
    CHECK(reporter);
    reporter.send(player, sample_point, 1);
    CHECK(old_calls == 1 && calls == 0 && probes == 0);

    reporter.v2 = v2;
    for (uint32_t travel : {0u, 2u, 3u}) {
        reporter.send(player, sample_point, travel);
        CHECK(reported_mode == travel && site == 0);
    }
    reporter.send({}, sample_point, 1);
    CHECK(calls == 4 && site == 0 && probes == 0);
    for (auto id : {0xA89B909E4BE89767ull, 0xA6086093FE83E4CEull, 0x2BA240376BEA9F2Dull}) {
        missing = id;
        reporter.send(player, sample_point, 1);
        CHECK(reported_mode == 1 && site == 0 && probes == 0);
    }
    missing = 0;
    reporter.send(player, sample_point, 1);
    CHECK(site == 2 && validations == 1 && checks == 1);
    ready = 0x100;
    reporter.send(player, sample_point, 1);
    CHECK(site == 0 && checks == 2);
    valid = 0x100;
    reporter.send(player, sample_point, 1);
    CHECK(site == 0 && validations == 3 && checks == 2);
    interior = -1;
    reporter.send(player, sample_point, 1);
    CHECK(site == 0 && validations == 3);
    interior = 0;
    reporter.v1 = nullptr;
    CHECK(reporter);
    reporter.send(player, sample_point, 1);
    CHECK(site == 1 && validations == 3 && checks == 2 && probes == 5);
    CHECK(old_calls == 1 && calls == 12);
    std::puts("Vice Life interior and V1/V2 reporting tests passed.");
}
