// Standalone C++17 test with a mock read-only story API.
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <initializer_list>
#include <limits>

#define CHECK(x) do { if (!(x)) { \
    std::fprintf(stderr, "life_test.cpp line %d: %s\n", __LINE__, #x); \
    std::exit(EXIT_FAILURE); \
} } while (false)

namespace {
struct Ped {
    uint64_t id = 0, generation = 0;
    bool valid() const { return id || generation; }
};
struct Vector3 { float x, y, z, _w = 0; };
constexpr Ped player{42, 3};
constexpr Vector3 sample_point{5.f, -1.f, 2.f};
uint64_t missing = 0;
int interior = 37, valid = 0x101, ready = 0x101;
int location = 0, collision = 0, outside = 0x100;
unsigned probes = 0, validations = 0, checks = 0, old_calls = 0, calls = 0;
unsigned locations = 0, collisions = 0, outside_checks = 0;
bool scouting = false;
bool tiny_room = false;
Vector3 room_center{};
uint32_t advice = 0;
uint32_t hint(uint32_t v) {
    CHECK(v <= 9);
    if (v) advice = v;
    return advice;
}
uint32_t reported_mode = 0, site = 0;
uint64_t missing_fallback = 0;
bool nativeExists(uint64_t id) { return id != missing && id != missing_fallback; }
int swimming = 0x100, submerged = 0x100, water = 0x100;
unsigned swim_calls = 0, water_calls = 0;
namespace PED {
int IS_PED_SWIMMING(Ped p) {
    CHECK(p.id == player.id && p.generation == player.generation && nativeExists(0xED6A4B3D621CD89Cull));
    ++swim_calls;
    return swimming;
}
int IS_PED_SWIMMING_UNDER_WATER(Ped p) {
    CHECK(p.id == player.id && p.generation == player.generation && nativeExists(0xAC66D0CB3FDB7965ull));
    ++swim_calls;
    return submerged;
}
}
namespace ENTITY {
int IS_ENTITY_IN_WATER(Ped p) {
    CHECK(p.id == player.id && p.generation == player.generation && nativeExists(0x53BB98DC221A3EDAull));
    ++water_calls;
    return water;
}
}
namespace INTERIOR {
int GET_INTERIOR_FROM_ENTITY(Ped p) {
    CHECK(p.id == player.id && p.generation == player.generation);
    ++probes;
    return interior;
}
void check_position(Vector3 at) {
    if (scouting) {
        const float d = std::hypot(at.x - sample_point.x, at.y - sample_point.y);
        CHECK(d >= 1.f && d < 23.01f && at.z == sample_point.z);
        return;
    }
    CHECK(at.x == sample_point.x && at.y == sample_point.y && at.z == sample_point.z);
    CHECK(interior == 0);
}
int GET_INTERIOR_AT_COORDS(Vector3 at) {
    check_position(at);
    ++locations;
    if (tiny_room && std::hypot(at.x - room_center.x, at.y - room_center.y) > .15f) return 0;
    return location;
}
int GET_INTERIOR_FROM_COLLISION(Vector3 at) {
    check_position(at);
    ++collisions;
    return collision;
}
int IS_COLLISION_MARKED_OUTSIDE(Vector3 at) {
    check_position(at);
    CHECK(location > 0 && (collision == location || collision == 0));
    ++outside_checks;
    return outside;
}
int IS_VALID_INTERIOR(int id) {
    CHECK(id > 0 && id == (interior == 0 ? location : interior));
    ++validations;
    return valid;
}
int IS_INTERIOR_READY(int id) {
    CHECK(id > 0 && id == (interior == 0 ? location : interior) && (valid & 0xff) == 1);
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
    CHECK(locations == 0 && collisions == 0 && outside_checks == 0);
    interior = 0;
    reporter.v1 = nullptr;
    CHECK(reporter);
    reporter.send(player, sample_point, 1);
    CHECK(site == 1 && validations == 3 && checks == 2 && probes == 5);
    CHECK(old_calls == 1 && calls == 12);
    CHECK(locations == 1 && collisions == 1 && outside_checks == 0);

    // Never run spatial queries with invalid samples or on behalf of a passenger.
    const float bad = std::numeric_limits<float>::quiet_NaN();
    CHECK(life::site(player, {bad, 0, 0}) == life::Unknown);
    CHECK(life::site(player, {0, bad, 0}) == life::Unknown);
    CHECK(life::site(player, {0, 0, std::numeric_limits<float>::infinity()}) == life::Unknown);
    reporter.send(player, sample_point, 3);
    CHECK(site == life::Unknown && probes == 5 && locations == 1 && collisions == 1);

    valid = ready = 0x101;
    auto expect = [&](int position_id, int collision_id, life::Site expected) {
        location = position_id;
        collision = collision_id;
        reporter.send(player, sample_point, 1);
        CHECK(reported_mode == 1 && site == expected);
    };
    for (auto id : {0xA3B96F8F322C9361ull, 0xDE705969AFAB2E5Aull}) {
        missing = id;
        expect(51, 51, life::Unknown);
    }
    CHECK(locations == 1 && collisions == 1);
    missing = 0xAE81DA4D0D6EC694ull;
    expect(51, 51, life::Unknown);
    expect(51, 0, life::Unknown);
    missing = 0;
    expect(51, 0, life::Unknown);
    expect(0, 51, life::Unknown);
    expect(51, 52, life::Unknown);
    expect(-1, -1, life::Unknown);
    CHECK(outside_checks == 1 && validations == 3);

    outside = 0x101;
    expect(0, 0, life::Outside);
    expect(51, 51, life::Unknown);
    outside = 0x102;
    expect(51, 51, life::Unknown);
    CHECK(validations == 3 && checks == 2);
    outside = 0x100;
    valid = 0x100;
    expect(51, 51, life::Unknown);
    CHECK(validations == 4 && checks == 2);
    valid = 0x101;
    ready = 0x100;
    expect(51, 51, life::Unknown);
    ready = 0x101;
    expect(51, 51, life::Inside);
    CHECK(validations == 6 && checks == 4 && outside_checks == 6);
    expect(0, 0, life::Outside);

    // Starlet Motel driveway. No assigned interior or indoor floor, but
    // the coordinate lies within the valid, loaded motel's bounds.
    constexpr int motel = 339201;
    outside = 0x101;
    expect(motel, 0, life::Outside);
    CHECK(validations == 7 && checks == 5);
    valid = 0x100;
    expect(motel, 0, life::Unknown);
    CHECK(validations == 8 && checks == 5);
    valid = 0x101;
    ready = 0x100;
    expect(motel, 0, life::Unknown);
    ready = 0x101;
    // An outdoor flag cannot override an indoor or mismatched floor.
    expect(motel, motel, life::Unknown);
    expect(motel, motel + 1, life::Unknown);
    expect(motel, -1, life::Unknown);
    expect(-1, 0, life::Unknown);
    outside = 0x102;
    expect(motel, 0, life::Unknown);
    outside = 0x100;
    expect(motel, 0, life::Unknown);
    CHECK(validations == 9 && checks == 6);
    expect(motel, motel, life::Inside);
    scouting = true;
    life::Scout scout;
    scout.hint = hint;
    const unsigned before = locations;
    scout.update(sample_point, life::Outside);
    CHECK(locations == before && advice == 0);
    advice = 1;
    scout.update(sample_point, life::Inside);
    CHECK(locations == before && advice == 1);
    scout.update(sample_point, life::Outside);
    CHECK(locations == before + 1 && advice == 2 && site == life::Inside);
    scout.update(sample_point, life::Unknown);
    CHECK(advice == 1 && !scout.remaining);
    collision = 0;
    scout.update(sample_point, life::Outside);
    CHECK(advice == 1);
    collision = motel;
    ready = 0x100;
    scout.update(sample_point, life::Outside);
    CHECK(advice == 1);
    ready = 0x101;
    scout.update(sample_point, life::Outside);
    CHECK(advice == 4); // E after rejected N and NE
    missing = 0xA3B96F8F322C9361ull;
    for (int i = 0; i < 23; ++i) scout.update(sample_point, life::Outside);
    CHECK(advice == 4 && scout.remaining == 1);
    missing = 0;
    scout.update(sample_point, life::Outside);
    CHECK(advice == 4 && scout.remaining == 24);
    missing = 0xA3B96F8F322C9361ull;
    for (int i = 0; i < 24; ++i) scout.update(sample_point, life::Outside);
    CHECK(advice == 1 && !scout.remaining);

    // A 30 cm patch behind a diagonal threshold is inside the old 7 m ring.
    missing = 0;
    tiny_room = true;
    const auto probe = [&] {
        const auto prior = locations;
        scout.update(sample_point, life::Outside);
        CHECK(locations <= prior + 1);
    };
    const auto reset = [&] {
        advice = 0;
        const auto prior = locations;
        scout.update(sample_point, life::Outside);
        CHECK(!scout.remaining && !scout.cursor && locations == prior);
        advice = 1;
    };
    reset();
    room_center = {sample_point.x + 1.768f, sample_point.y - 1.768f, sample_point.z};
    for (int i = 0; i < 4; ++i) probe();
    CHECK(advice == 5); // SE
    // Other nearby rooms at the same distance must not steal the hint.
    tiny_room = false;
    for (int i = 0; i < 72; ++i) {
        probe();
        CHECK(advice == 5);
    }
    CHECK(scout.remaining == 24);
    outside = 0x101;
    for (int i = 0; i < 24; ++i) probe();
    CHECK(advice == 1 && !scout.remaining);
    outside = 0x100;

    // 7 m away at 67.5 degrees. None of the original headings hit it.
    reset();
    tiny_room = true;
    room_center = {sample_point.x + 6.467f, sample_point.y + 2.679f, sample_point.z};
    for (int i = 0; i < 41; ++i) {
        probe();
        CHECK(advice == 1);
    }
    probe();
    CHECK((advice == 3 || advice == 4) && scout.remaining == 24);
    const auto direction = advice;
    for (int i = 0; i < 48; ++i) {
        probe();
        CHECK(advice == direction);
    }
    ready = 0x100;
    for (int i = 0; i < 24; ++i) probe();
    CHECK(advice == 1 && !scout.remaining);
    ready = 0x101;
    collision = 0;
    for (int i = 0; i < 64; ++i) probe();
    CHECK(advice == 1 && !scout.remaining);
    const auto prior = locations;
    scout.update({bad, 0, 0}, life::Outside);
    scout.update(sample_point, life::Inside);
    scout.update(sample_point, life::Unknown);
    CHECK(locations == prior && advice == 1);
    CHECK(site == life::Inside); // suggestions never publish a player site
    // The script can report ON_FOOT at sea. Both Life APIs must reject
    // collection there, then resume from the next pedestrian observation.
    interior = 37;
    ready = valid = 0x101;
    missing = 0;
    scouting = false;
    life::Reporter trip;
    trip.v1 = [](float, float, float, uint32_t mode) { reported_mode = mode; };
    const auto check_step = [&](uint32_t input, uint32_t expected) {
        reported_mode = site = 99;
        trip.send(player, sample_point, input);
        CHECK(reported_mode == expected);
        if (trip.v2) CHECK(site == (expected == 1 ? life::Inside : life::Unknown));
    };
    check_step(1, 1);
    swimming = 0x102; // any nonzero low byte
    check_step(1, 3);
    trip.v2 = v2;
    const auto dry_probes = probes;
    check_step(1, 3);
    swimming = 0x100;
    submerged = 0x101;
    check_step(1, 3);
    CHECK(probes == dry_probes);
    submerged = 0x100;
    water = 0x101;
    check_step(1, 1); // shallow water alone with both direct flags clear
    CHECK(water_calls == 0);
    for (const auto id : {0xED6A4B3D621CD89Cull, 0xAC66D0CB3FDB7965ull}) {
        missing = id;
        water = 0x101;
        check_step(1, 3);
        water = 0x100;
        check_step(1, 1);
        missing_fallback = 0x53BB98DC221A3EDAull;
        check_step(1, 3);
        missing_fallback = 0;
    }
    missing = 0;
    const auto poll_count = swim_calls;
    for (uint32_t travel : {0u, 2u, 3u}) check_step(travel, travel);
    CHECK(swim_calls == poll_count && water_calls == 4);
    check_step(1, 1);
    std::puts("Vice Life interior, swimming and V1/V2 reporting tests passed.");
}
