// C++17 standalone. Simulates feedback between the velocity command and
// gravity, including when display refresh and physics tick rates differ.
#include "../rocket_flight.hpp"
#include <cstdio>
#include <cstdlib>
#include <initializer_list>
#include <limits>

#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%d: %s\n", __LINE__, #x); std::abort(); } } while (0)

namespace {
using Flight = visor::RocketFlight;
float planar(Flight::Vec3 v) { return std::sqrt(v.x * v.x + v.y * v.y); }

struct Ride {
    Flight flight;
    Flight::Input in{};
    float altitude = 0.f;
    bool probe = true;

    Ride() {
        in.grounded = true;
        in.forward = {0.f, 1.f, 0.f};
        in.throttle = 1.f;
        CHECK(!flight.step(in).apply);
    }
    Flight::Output tick(unsigned ms = 20, float gravity = 9.81f) {
        in.now += ms;
        in.height = probe ? altitude : -1.f;
        const auto out = flight.step(in);
        CHECK(out.apply && flight.flying());
        CHECK(std::abs(out.dt - ms * .001f) < .00001f);
        CHECK(std::abs(planar(out.direction) - 1.f) < .001f);
        const float delta = std::hypot(out.velocity.x - in.velocity.x, out.velocity.y - in.velocity.y);
        const float tick = std::fmin(.05f, out.dt);
        CHECK(delta <= (22.f + std::fmax(25.f, 15.f + 15.f*out.burner)) * tick + .0001f);
        CHECK(out.velocity.z >= -7.f && out.velocity.z <= 10.f);
        CHECK(out.thrust >= 0.f && out.thrust <= 1.f);
        CHECK(out.burner >= 0.f && out.burner <= 1.f && std::abs(out.nose) < .26f);
        CHECK(std::abs(out.bank) <= 28.f && std::abs(out.turn) <= 95.f);
        in.forward = out.direction;
        in.velocity = out.velocity;
        in.velocity.z -= gravity * out.dt;
        altitude += .5f * (out.velocity.z + in.velocity.z) * out.dt;
        in.grounded = altitude <= 0.f;
        if (in.grounded) altitude = in.velocity.z = 0.f;
        return out;
    }
};

void launch_and_touchdown() {
    Ride r;
    for (const float gas : {0.f, .25f, .64f}) {
        r.in.throttle = gas;
        r.in.now += 20;
        CHECK(!r.flight.step(r.in).apply && !r.flight.flying());
    }
    r.in.throttle = 1.f;
    r.in.brake = .1f;
    r.in.now += 20;
    CHECK(!r.flight.step(r.in).apply);
    r.in.brake = 0.f;
    r.in.grounded = false; // don't convert a jump into an uncommanded launch
    r.in.now += 20;
    CHECK(!r.flight.step(r.in).apply);
    r.in.throttle = .65f;
    r.in.grounded = true;
    auto first = r.tick(5);
    CHECK(first.velocity.z >= 3.5f && first.velocity.y > 0.f);
    r.in.throttle = 1.f;
    r.in.brake = 1.f;
    for (int i = 0; i < 100 && !r.in.grounded; ++i) r.tick();
    CHECK(r.in.grounded);
    r.in.now += 20;
    CHECK(!r.flight.step(r.in).apply && !r.flight.flying());
}

unsigned climb_and_land(unsigned ms, bool brake, bool probe, float gravity) {
    Ride r;
    r.probe = probe;
    r.in.pitch = 1.f;
    for (unsigned t = 0; t < 9000; t += ms) {
        r.tick(ms, gravity);
        CHECK(!r.in.grounded);
        if (t > 6500) {
            CHECK(std::abs(r.altitude - Flight::ceiling) < .35f);
            CHECK(std::abs(planar(r.in.velocity) - 15.f * (t + ms) * .001f) < .01f);
        }
    }
    // Centered pitch levels the aircraft even when coasting. Brake wins
    // over a conflicting full climb input.
    r.in.throttle = r.in.pitch = 0.f;
    const float previous = r.altitude;
    for (unsigned t = 0; t < 1000; t += ms) r.tick(ms, gravity);
    CHECK(std::abs(r.altitude - previous) < .3f);
    r.in.throttle = r.in.brake = brake ? 1.f : 0.f;
    r.in.pitch = brake ? 1.f : -.55f;
    for (unsigned t = 0; t < 18000; t += ms) {
        const auto out = r.tick(ms, gravity);
        if (r.in.grounded) {
            CHECK(out.velocity.z < 0.f && out.velocity.z > -2.f);
            return t + ms;
        }
    }
    CHECK(false);
    return 0;
}

void pitch_and_boost(unsigned ms) {
    Ride r;
    r.in.burner = 1.f;
    CHECK(!r.tick(ms).burner); // no boost at the launch pad
    r.in.burner = 0.f;
    for (unsigned t = 0; t < 4000; t += ms) r.tick(ms);
    CHECK(std::abs(r.altitude - Flight::departure) < .15f);
    for (float gas : {0.f, .35f, 1.f}) {
        const auto level = r.altitude;
        r.in.pitch = -.08f; // centered stick with slight drift
        r.in.throttle = gas;
        for (unsigned t = 0; t < 1000; t += ms) r.tick(ms);
        CHECK(std::abs(r.altitude - level) < .03f);
    }
    r.in.pitch = .55f;
    for (unsigned t = 0; t < 1200; t += ms) r.tick(ms);
    CHECK(r.altitude > 8.f && r.in.velocity.z > 4.6f && r.in.velocity.z < 5.1f);
    r.in.pitch = 0.f;
    for (unsigned t = 0; t < 500; t += ms) r.tick(ms);
    const auto level = r.altitude;
    r.in.burner = 1.f;
    for (unsigned t = 0; t < 250; t += ms) r.tick(ms);
    const float speed = r.in.velocity.y;
    for (unsigned t = 0; t < 1000; t += ms) {
        const auto out = r.tick(ms);
        CHECK(out.burner == 1.f && std::abs(out.nose) < .001f);
    }
    CHECK(std::abs(r.in.velocity.y - speed - 30.f) < .01f);
    CHECK(std::abs(r.altitude - level) < .03f);
    r.in.throttle = .5f;
    CHECK(!r.tick(ms).burner);
    r.in.throttle = 1.f;
    CHECK(r.tick(ms).burner > 0.f);
    r.in.burner = 0.f;
    CHECK(!r.tick(ms).burner);
    r.in.pitch = -1.f;
    for (unsigned t = 0; t < 700; t += ms) r.tick(ms);
    CHECK(r.in.velocity.z < -5.f && r.altitude < level - 2.f);
    r.in.pitch = 0.f;
    for (unsigned t = 0; t < 600; t += ms) r.tick(ms);
    const float low = r.altitude;
    for (unsigned t = 0; t < 500; t += ms) r.tick(ms);
    CHECK(std::abs(r.altitude - low) < .03f); // no return to the launch target
}

void measured_flight() {
    Ride r;
    r.tick();
    for (float speed : {48.f, 75.f, 125.f, 230.f}) {
        r.in.velocity.y = speed;
        r.in.throttle = 1.f;
        CHECK(std::abs(r.tick().velocity.y - speed - .3f) < .0001f);
        r.in.velocity.y -= .12f; // simulated drag stays lost
        CHECK(std::abs(r.tick().velocity.y - speed - .48f) < .0001f);
        r.in.throttle = 1.f / 3.f;
        CHECK(std::abs(r.tick().velocity.y - speed - .48f) < .0001f);
        r.in.throttle = 0.f;
        CHECK(std::abs(r.tick().velocity.y - speed - .4f) < .0001f);
        r.in.brake = 1.f;
        CHECK(std::abs(r.tick().velocity.y - speed + .1f) < .0001f);
        r.in.brake = 0.f;
        r.in.throttle = 1.f;
        CHECK(std::abs(r.tick(120).velocity.y - speed - .65f) < .0001f);
    }
}

void handling() {
    Ride right, left;
    for (int i = 0; i < 50; ++i) { right.tick(); left.tick(); }
    right.in.steer = 1.f;
    left.in.steer = -1.f;
    for (int i = 0; i < 30; ++i) {
        auto a = right.tick(), b = left.tick();
        CHECK(a.turn > 0.f && a.bank > 0.f && a.velocity.x > 0.f);
        CHECK(a.velocity.x == -b.velocity.x && a.velocity.y == b.velocity.y);
        CHECK(a.bank == -b.bank && a.turn == -b.turn);
    }
    right.in.steer = -1.f;
    CHECK(right.tick().turn > 0.f); // no instant lock-to-lock snap
    for (int i = 0; i < 12; ++i) right.tick();
    CHECK(right.tick().turn < 0.f);
    right.in.steer = 0.f;
    right.in.pitch = 1.f;
    for (int i = 0; i < 400; ++i) right.tick();
    CHECK(right.altitude > 41.f && right.altitude < 42.5f);
    right.in.pitch = 0.f;
    CHECK(right.tick().velocity.z >= -.01f); // neutral never commands a dive
    right.in.pitch = -1.f;
    for (int i = 0; i < 10; ++i) right.tick();
    CHECK(right.in.velocity.z < -1.f);
}

void interrupted() {
    Ride r;
    r.in.steer = 1.f;
    for (int i = 0; i < 20; ++i) r.tick();
    r.in.forward = {1.f, 0.f, 0.f};
    r.in.steer = 0.f;
    for (const auto now : {400u, 521u, 10000u, 2u}) {
        r.in.now = now;
        CHECK(!r.flight.step(r.in).apply && r.flight.flying());
    }
    auto resumed = r.tick();
    CHECK(resumed.turn == 0.f && resumed.direction.x == 1.f);
    CHECK(planar(resumed.velocity) < 7.f); // no accumulated boost
    r.flight.reset();
    CHECK(!r.flight.flying() && !r.flight.step(r.in).apply);
    r.in.now += 20;
    CHECK(!r.flight.step(r.in).apply);
    for (int i = 0; i < 13; ++i) {
        Ride faulty;
        faulty.tick();
        auto bad = faulty.in;
        const float nan = std::numeric_limits<float>::quiet_NaN();
        switch (i) {
            case 0: bad.throttle = nan; break;
            case 1: bad.steer = -1.01f; break;
            case 2: bad.pitch = nan; break;
            case 3: bad.brake = -.2f; break;
            case 4: bad.forward.z = nan; break;
            case 5: bad.forward = {0.f, 0.f, 1.f}; break;
            case 6: bad.velocity.x = nan; break;
            case 7: bad.velocity.z = std::numeric_limits<float>::infinity(); break;
            case 8: bad.velocity.y = 1e6f; break;
            case 9: bad.height = -2.f; break;
            case 10: bad.height = nan; break;
            case 11: bad.burner = nan; break;
            case 12: bad.burner = 1.1f; break;
        }
        bad.now += 20;
        CHECK(!faulty.flight.step(bad).apply && !faulty.flight.flying());
    }
}
} // namespace

int main() {
    launch_and_touchdown();
    measured_flight();
    for (unsigned ms : {5u, 10u, 20u, 25u, 50u}) {
        pitch_and_boost(ms);
        const auto coast = climb_and_land(ms, false, true, 9.81f);
        const auto brake = climb_and_land(ms, true, true, 9.81f);
        CHECK(coast > brake + 500);
    }
    climb_and_land(20, true, false, 9.81f);
    climb_and_land(20, false, true, 0.f);
    handling();
    interrupted();
    std::puts("Boomazoom rocket launch, steering, ceiling, descent and recovery checks passed.");
}
