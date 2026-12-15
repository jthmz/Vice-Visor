// Offline C++17. All pedal samples and timestamps are synthetic.
#include "../burst.hpp"
#include <cstdio>
#include <cstdlib>
#include <limits>

#define CHECK(expr) do { if (!(expr)) { \
    std::fprintf(stderr, "burst_test.cpp line %d: %s\n", __LINE__, #expr); \
    std::exit(EXIT_FAILURE); \
} } while (false)

using visor::Burst;

static void fire(Burst& b, uint64_t start = 0) {
    CHECK(b.step(start, 0.f, 0.f) == 1.f);
    CHECK(b.step(start + 50, 1.f, 0.f) == 1.f);
    CHECK(b.step(start + 100, 0.f, 0.f) == 1.f);
    CHECK(b.step(start + 150, 1.f, 0.f) == 5.f);
    CHECK(b.sample() == 204);
}

static void ordinary_driving() {
    Burst b;
    CHECK(b.sample() == 201);
    // Selecting the tune while already driving, then holding the gas for
    // several seconds, must never prime a second tap.
    for (unsigned ms = 0; ms < 2000; ms += 50)
        CHECK(b.step(ms, 1.f, 0.f) == 1.f);
    CHECK(b.step(2000, 0.f, 0.f) == 1.f);
    for (unsigned ms = 2050; ms < 4000; ms += 50)
        CHECK(b.step(ms, 1.f, 0.f) == 1.f);
    CHECK(b.step(4000, 0.f, 0.f) == 1.f);
    CHECK(b.step(4050, 1.f, 0.f) == 1.f);
    // Feathering the gas without releasing it is still the first press.
    CHECK(b.step(4100, .26f, 0.f) == 1.f);
    CHECK(b.step(4150, 1.f, 0.f) == 1.f);
    CHECK(b.step(4200, .25f, 0.f) == 1.f);
    CHECK(b.step(4400, .74f, 0.f) == 1.f);
    CHECK(b.step(4600, .75f, 0.f) == 5.f);
    b.reset();
    CHECK(b.sample() == 201);
    CHECK(b.step(4610, 1.f, 0.f) == 1.f);
    CHECK(b.step(4620, 0.f, 0.f) == 1.f);
    CHECK(b.step(4630, 1.f, 0.f) == 1.f);
}

static void timing() {
    Burst b;
    const uint64_t start = (uint64_t{1} << 32) - 200;
    fire(b, start);
    const uint64_t ignition = start + 150;
    for (unsigned ms = 0; ms < 3000; ms += 100) {
        CHECK(b.step(ignition + ms, 1.f, 0.f) == 5.f);
        CHECK(b.sample() == 204u - ms / 1000);
    }
    CHECK(b.step(ignition + 2999, .5f, 0.f) == 5.f);
    for (unsigned ms = 0; ms < 6000; ms += 100) {
        CHECK(b.step(ignition + 3000 + ms, 1.f, 0.f) == 1.f);
        CHECK(b.sample() == 210u - ms / 1000);
    }
    CHECK(b.step(ignition + 8999, 1.f, 0.f) == 1.f);
    CHECK(b.sample() == 205);
    CHECK(b.step(ignition + 9000, 1.f, 0.f) == 1.f);
    CHECK(b.sample() == 201);
    CHECK(b.step(ignition + 9010, 0.f, 0.f) == 1.f);
    CHECK(b.step(ignition + 9020, 1.f, 0.f) == 1.f);
    CHECK(b.step(ignition + 9030, 0.f, 0.f) == 1.f);
    CHECK(b.step(ignition + 9040, 1.f, 0.f) == 5.f);
}

static void interruptions() {
    const float bad = std::numeric_limits<float>::quiet_NaN();
    const float inf = std::numeric_limits<float>::infinity();
    struct Inputs { float throttle, brake; };
    const Inputs invalid[] = {
        {0.f, 0.f}, {1.f, .06f}, {1.f, 1.f}, {bad, 0.f}, {inf, 0.f},
        {1.f, bad}, {1.f, inf}, {-.1f, 0.f}, {1.01f, 0.f}, {1.f, -.01f},
    };
    for (auto input : invalid) {
        Burst b;
        fire(b);
        CHECK(b.step(200, input.throttle, input.brake) == 1.f);
        CHECK(b.sample() == 210);
        // A new double tap while recharging cannot shorten the delay.
        CHECK(b.step(250, 1.f, 0.f) == 1.f);
        CHECK(b.step(300, 0.f, 0.f) == 1.f);
        CHECK(b.step(350, 1.f, 0.f) == 1.f);
        CHECK(b.step(6199, 0.f, 0.f) == 1.f && b.sample() == 205);
        fire(b, 6200);
    }
    Burst b;
    fire(b);
    CHECK(b.step(400, 1.f, 0.f) == 5.f);
    CHECK(b.step(651, 1.f, 0.f) == 1.f && b.sample() == 210);
    b.reset();
    fire(b);
    CHECK(b.step(140, 1.f, 0.f) == 1.f && b.sample() == 210);
    CHECK(b.step(12000, 1.f, 0.f) == 1.f && b.sample() == 201);
}

static void incomplete_gestures() {
    for (unsigned reason = 0; reason < 5; ++reason) {
        Burst b;
        CHECK(b.step(0, 0.f, 0.f) == 1.f);
        CHECK(b.step(20, 1.f, 0.f) == 1.f);
        if (reason == 0) {
            CHECK(b.step(200, 1.f, 0.f) == 1.f);
            CHECK(b.step(371, 0.f, 0.f) == 1.f); // First press too long.
            CHECK(b.step(390, 1.f, 0.f) == 1.f);
        } else {
            CHECK(b.step(50, 0.f, 0.f) == 1.f);
            if (reason == 1) {
                CHECK(b.step(250, 0.f, 0.f) == 1.f);
                CHECK(b.step(451, 1.f, 0.f) == 1.f); // Second press too late.
            } else if (reason == 2) {
                CHECK(b.step(301, 1.f, 0.f) == 1.f); // Missed polls.
            } else {
                if (reason == 3) b.reset();
                else CHECK(b.step(70, 0.f, .9f) == 1.f);
                CHECK(b.step(90, 1.f, 0.f) == 1.f);
            }
        }
        CHECK(b.sample() == 201);
    }
}

int main() {
    ordinary_driving();
    timing();
    interruptions();
    incomplete_gestures();
    std::puts("Vice Visor offline Burst: pedal, timing, recharge and interruption checks passed.");
}
