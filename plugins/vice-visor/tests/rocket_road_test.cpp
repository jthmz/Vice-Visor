// Offline C++17 checks. Feed measured velocities back through the controller
// with simulated road loss. The resulting speeds are not in-game results.
#include "../rocket_road.hpp"
#include <cstdio>
#include <cstdlib>
#include <initializer_list>
#include <limits>

#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%d: %s\n", __LINE__, #x); std::abort(); } } while (0)

namespace {
using Road = visor::RocketRoad;
using Phase = Road::Phase;

Road::Input straight() {
    Road::Input in{};
    in.grounded = true;
    in.forward = {0.f, 1.f, 0.f};
    in.throttle = 1.f;
    in.elapsed_ms = 20;
    return in;
}

void stage_and_launch() {
    Road jets;
    auto in = straight();
    in.brake = 1.f;
    for (int i = 0; i < 50; ++i) {
        in.burnout = i >= 25;
        const auto held = jets.step(in);
        CHECK(held.phase == (in.burnout ? Phase::Burnout : Phase::Staging));
        CHECK(!held.apply && held.thrust > 0.f && held.thrust <= 1.f);
    }
    in.brake = 0.f;
    CHECK(!jets.step(in).apply); // still spinning
    in.burnout = false;
    const auto launch = jets.step(in);
    const auto cold = Road{}.step(in);
    CHECK(cold.apply && cold.velocity.y > 0.f); // ordinary full throttle from stationary
    CHECK(launch.phase == Phase::Drive && launch.apply);
    CHECK(launch.velocity.y > cold.velocity.y && launch.velocity.y <= .361f);
    CHECK(launch.velocity.x == 0.f && launch.velocity.z == 0.f);
    in.velocity.y = 8.f;
    in.brake = .06f;
    CHECK(jets.step(in).phase == Phase::Idle);
    in.velocity.y = 0.f;
    in.grip = true;
    CHECK(jets.step(in).phase == Phase::Idle); // grip never stages under brake
    in.brake = 0.f;
    in.burnout = true;
    CHECK(jets.step(in).phase == Phase::Idle);
    in.burnout = false;
    const auto grip = jets.step(in);
    CHECK(grip.apply && grip.velocity.y < cold.velocity.y);
}

float straight_run(bool grip, unsigned ms) {
    Road jets;
    auto in = straight();
    in.grip = grip;
    in.elapsed_ms = ms;
    const float dt = ms * .001f;
    float at_one_second = 0.f;
    for (unsigned t = ms; t <= 6500; t += ms) {
        const auto out = jets.step(in);
        CHECK(out.phase == Phase::Drive && out.apply);
        CHECK(out.thrust > 0.f && out.thrust <= 1.f);
        CHECK(std::abs(out.measured - in.velocity.y) < .0001f);
        CHECK(out.velocity.y > in.velocity.y);
        CHECK(out.velocity.y - in.velocity.y <= 18.f * dt + .0001f);
        CHECK(out.velocity.x == 0.f && out.velocity.z == in.velocity.z);
        in.velocity = out.velocity;
        in.velocity.y -= 2.f * dt; // constant drag, even between the last two ticks
        if (t == 1000) at_one_second = in.velocity.y;
        if (t >= 6000) CHECK(in.velocity.y > 75.f);
    }
    // Hold and taper throttle across the old 125 mph target, the old
    // launch envelope and a much faster sample. No cruise or catch-up.
    for (float speed : {125.f * Road::mph, 86.f, 245.f}) {
        in.velocity.y = speed;
        in.throttle = 1.f;
        const auto full = jets.step(in);
        CHECK(full.apply && full.thrust > .9f && full.velocity.y > speed);
        CHECK(std::abs(full.velocity.y - speed - 18.f * dt) < .0001f);
        in.throttle = .7f;
        const auto reduced = jets.step(in);
        CHECK(reduced.apply && reduced.velocity.y > speed && reduced.velocity.y < full.velocity.y);
    }
    in.throttle = 0.f;
    CHECK(!jets.step(in).apply);
    return at_one_second;
}

void traction() {
    auto in = straight();
    in.velocity = {1.2f, 20.f, -.8f};
    const auto street = Road{}.step(in);
    CHECK(street.apply && street.velocity.x == in.velocity.x);
    in.grip = true;
    const auto grip = Road{}.step(in);
    CHECK(grip.apply && grip.velocity.x > 0.f && grip.velocity.x < in.velocity.x);
    CHECK(grip.velocity.z == in.velocity.z && grip.velocity.y > in.velocity.y);
    CHECK(std::abs(grip.velocity.x - in.velocity.x) <= .0801f);
    in.velocity.x *= -1.f;
    const auto mirrored = Road{}.step(in);
    CHECK(mirrored.velocity.x == -grip.velocity.x && mirrored.velocity.y == grip.velocity.y);
    // Reorient east on an incline. The wheel contact solver owns vertical motion.
    in.forward = {std::sqrt(.96f), 0.f, .2f};
    in.velocity = {20.f, -1.2f, 4.f};
    const auto east = Road{}.step(in);
    CHECK(east.apply && east.velocity.x == grip.velocity.y && east.velocity.y == -grip.velocity.x);
    CHECK(east.velocity.z == 4.f);
    in.steer = .70f;
    CHECK(!Road{}.step(in).apply);
    in = straight();
    in.steer = .28f;
    in.velocity.y = 5.f;
    CHECK(Road{}.step(in).apply);
    in.velocity.y = 50.f;
    CHECK(!Road{}.step(in).apply); // same steering demand backs off at speed
}

void interruption() {
    const auto cold = Road{}.step(straight());
    for (int i = 0; i < 20; ++i) {
        Road jets;
        for (int n = 0; n < 20; ++n) CHECK(jets.step(straight()).apply);
        auto in = straight();
        const float nan = std::numeric_limits<float>::quiet_NaN();
        switch (i) {
            case 0: in.throttle = .64f; break;
            case 1: in.throttle = 0.f; break;
            case 2: in.brake = -1.f; break;
            case 3: in.handbrake = .1f; break;
            case 4: in.steer = -1.f; break;
            case 5: in.velocity.y = -.1f; break;
            case 6: in.velocity.x = 4.f; break;
            case 7: in.velocity.z = 9.f; break;
            case 8: in.grounded = false; break;
            case 9: in.elapsed_ms = 0; break;
            case 10: in.elapsed_ms = 121; break;
            case 11: in.forward = {0.f, 0.f, 1.f}; break;
            case 12: in.forward.z = nan; break;
            case 13: in.velocity.x = nan; break;
            case 14: in.velocity.y = std::numeric_limits<float>::infinity(); break;
            case 15: in.velocity.z = nan; break;
            case 16: in.throttle = nan; break;
            case 17: in.brake = nan; break;
            case 18: in.handbrake = nan; break;
            case 19: in.steer = nan; break;
        }
        const auto cut = jets.step(in);
        CHECK(!cut.apply && cut.phase == Phase::Idle && cut.thrust == 0.f);
        CHECK(jets.step(straight()).velocity.y == cold.velocity.y);
    }
    auto in = straight();
    in.elapsed_ms = 120;
    const auto hitch = Road{}.step(in);
    in.elapsed_ms = 50;
    CHECK(Road{}.step(in).velocity.y == hitch.velocity.y);
}
} // namespace

int main() {
    stage_and_launch();
    for (bool grip : {false, true}) {
        const float reference = straight_run(grip, 20);
        for (unsigned ms : {5u, 10u, 25u, 40u, 50u})
            CHECK(std::abs(straight_run(grip, ms) - reference) < .3f);
    }
    traction();
    interruption();
    std::puts("Boomazoom road thrust, launch staging, wheel contact and grip checks passed.");
}
