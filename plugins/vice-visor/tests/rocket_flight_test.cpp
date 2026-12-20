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
        CHECK(std::isfinite(out.velocity.x) && std::isfinite(out.velocity.y));
        CHECK(out.velocity.z >= -95.f && out.velocity.z <= 258.f);
        CHECK(out.thrust >= 0.f && out.thrust <= 1.f);
        CHECK(out.burner >= 0.f && out.burner <= 1.f);
        CHECK(out.nose >= -1.048f && out.nose <= Flight::vertical);
        CHECK(std::abs(out.bank) <= 34.f && std::abs(out.turn) <= 104.f);
        // Feed the full attitude back, including the singular vertical axis.
        const float flat = out.nose == Flight::vertical ? 0.f : std::cos(out.nose);
        in.forward = {flat * out.direction.x, flat * out.direction.y, std::sin(out.nose)};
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
    for (unsigned t = 0; t < 16000; t += ms) {
        const auto out = r.tick(ms, gravity);
        CHECK(!r.in.grounded && r.altitude <= Flight::ceiling + .2f);
        if (t >= 1200 && t < 4000) {
            CHECK(out.nose == Flight::vertical);
            CHECK(planar(out.velocity) < .005f && out.velocity.z > 38.f);
        }
        if (t >= 14000) {
            CHECK(std::abs(r.altitude - Flight::ceiling) < 1.5f);
            CHECK(out.nose < .005f && out.velocity.y > 150.f);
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
    for (unsigned t = 0; t < (probe ? 60000u : 205000u); t += ms) {
        const auto out = r.tick(ms, gravity);
        if (r.in.grounded) {
            CHECK(out.velocity.z < 0.f && out.velocity.z > -2.f);
            CHECK(std::abs(out.nose) < .01f);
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
    CHECK(r.altitude > 85.f && r.in.velocity.z > 90.f && r.in.velocity.z < 130.f);
    CHECK(r.in.forward.z > .5f && r.in.forward.z < .65f);
    r.in.pitch = 0.f;
    for (unsigned t = 0; t < 1000; t += ms) r.tick(ms);
    const auto level = r.altitude;
    r.in.burner = 1.f;
    for (unsigned t = 0; t < 250; t += ms) r.tick(ms);
    const float speed = r.in.velocity.y;
    for (unsigned t = 0; t < 1000; t += ms) {
        const auto out = r.tick(ms);
        CHECK(out.burner == 1.f && std::abs(out.nose) < .001f);
    }
    CHECK(std::abs(r.in.velocity.y - speed - 72.f) < .03f);
    CHECK(std::abs(r.altitude - level) < .03f);
    r.in.throttle = .5f;
    CHECK(!r.tick(ms).burner);
    r.in.throttle = 1.f;
    CHECK(r.tick(ms).burner > 0.f);
    r.in.burner = 0.f;
    CHECK(!r.tick(ms).burner);
    r.in.pitch = -1.f;
    for (unsigned t = 0; t < 700; t += ms) r.tick(ms);
    CHECK(r.in.velocity.z < -50.f && r.altitude < level - 30.f);
    r.in.pitch = 0.f;
    for (unsigned t = 0; t < 1300; t += ms) r.tick(ms);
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
        CHECK(std::abs(r.tick().velocity.y - speed - .68f) < .0001f);
        r.in.velocity.y -= .12f; // simulated drag stays lost
        CHECK(std::abs(r.tick().velocity.y - speed - 1.24f) < .0001f);
        r.in.throttle = 1.f / 3.f;
        CHECK(std::abs(r.tick().velocity.y - speed - 1.24f) < .0001f);
        r.in.throttle = 0.f;
        CHECK(std::abs(r.tick().velocity.y - speed - 1.14f) < .0001f);
        r.in.brake = 1.f;
        CHECK(std::abs(r.tick().velocity.y - speed + .26f) < .0001f);
        r.in.brake = 0.f;
        r.in.throttle = 1.f;
        CHECK(std::abs(r.tick(120).velocity.y - speed - 1.44f) < .0001f);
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
    for (int i = 0; i < 800; ++i) right.tick();
    CHECK(std::abs(right.altitude - Flight::ceiling) < 1.5f);
    right.in.pitch = 0.f;
    CHECK(right.tick().velocity.z >= -.01f); // neutral never commands a dive
    right.in.pitch = -1.f;
    for (int i = 0; i < 10; ++i) right.tick();
    CHECK(right.in.velocity.z < -1.f);
}

void high_speed_arc(unsigned ms) {
    // Use the neutral throttle detent to isolate turn radius from thrust.
    Ride wide, tight;
    for (Ride* r : {&wide, &tight}) {
        for (unsigned t = 0; t < 4000; t += ms) r->tick(ms);
        r->in.velocity.y = 150.f;
        r->in.throttle = 1.f / 3.f;
    }
    const float level = tight.altitude;
    wide.in.steer = .5f;
    tight.in.steer = 1.f;
    Flight::Output a{}, b{};
    for (unsigned t = 0; t < 1500; t += ms) {
        a = wide.tick(ms);
        b = tight.tick(ms);
        CHECK(a.turn > 0.f && a.turn < b.turn);
        CHECK(std::abs(planar(a.velocity) - 150.f) < .03f);
        CHECK(std::abs(planar(b.velocity) - 150.f) < .03f);
        CHECK(std::abs(wide.altitude - level) < .03f && std::abs(tight.altitude - level) < .03f);
    }
    const float sweeping = 150.f * 57.2957795f / a.turn;
    const float locked = 150.f * 57.2957795f / b.turn;
    CHECK(sweeping > 600.f && sweeping < 950.f && a.bank > 8.f && a.bank < 17.f);
    CHECK(locked > 125.f && locked < 170.f && b.bank > 30.f);
    // Verify the velocity itself followed the commanded heading.
    CHECK(b.velocity.x > 140.f && a.velocity.x < 55.f);
    CHECK(std::abs(b.velocity.x - b.direction.x * 150.f) < .03f);
    tight.in.steer = -1.f;
    CHECK(tight.tick(ms).turn > 0.f);
    for (unsigned t = 0; t < 500; t += ms) b = tight.tick(ms);
    CHECK(b.turn < -45.f && b.bank < -25.f);
    tight.in.steer = .04f;
    for (unsigned t = 0; t < 1300; t += ms) b = tight.tick(ms);
    CHECK(std::abs(b.bank) < .02f && std::abs(b.turn) < .02f);
    CHECK(std::abs(tight.altitude - level) < .03f);
}

void vertical_recovery(unsigned ms) {
    Ride r;
    r.in.pitch = r.in.burner = 1.f;
    for (unsigned t = 0; t < 2000; t += ms) r.tick(ms);
    CHECK(r.in.forward.z == 1.f && planar(r.in.forward) == 0.f);
    CHECK(r.in.velocity.z > 120.f && planar(r.in.velocity) < .001f);
    const float previous = r.in.velocity.z;
    // Crossing the pole can invert a noisy native horizontal projection.
    r.in.forward = {0.f, -.0001f, 1.f};
    r.in.now += 500;
    CHECK(!r.flight.step(r.in).apply && r.flight.flying());
    const auto after = r.tick(ms);
    CHECK(after.direction.y > .999f && after.nose == Flight::vertical);
    CHECK(after.burner > 0.f && after.burner <= .251f);
    CHECK(after.velocity.z > previous && after.velocity.z < previous + 3.f);
    r.in.brake = 1.f;
    for (unsigned t = 0; t < 2000; t += ms) {
        const auto stop = r.tick(ms);
        CHECK(!stop.burner && planar(stop.velocity) < .01f);
    }
    CHECK(r.in.velocity.z < -14.f && std::abs(r.in.forward.z) < .01f);
}

void reverse_and_flare(unsigned ms) {
    Ride r;
    r.in.pitch = 1.f;
    for (unsigned t = 0; t < 1450; t += ms) r.tick(ms);
    CHECK(r.in.forward.z == 1.f && r.in.velocity.z > 45.f);
    r.in.pitch = -1.f;
    float last = Flight::vertical;
    for (unsigned t = 0; t < 1200; t += ms) {
        const auto down = r.tick(ms);
        CHECK(std::abs(down.nose - last) <= 2.601f * down.dt);
        last = down.nose;
    }
    CHECK(last < -1.f && r.in.velocity.z < -35.f);
    // A hill is much closer than the original launch datum suggests.
    r.in.above_start = 480.f;
    r.altitude = .75f;
    r.in.burner = 1.f;
    const auto flare = r.tick(ms);
    CHECK(std::abs(flare.nose) < .07f && !flare.burner);
    CHECK(flare.velocity.z >= -2.f && flare.velocity.z < 0.f);
    CHECK(!r.in.grounded);
    // A stale low ground probe cannot defeat the separate height limit.
    Ride ceiling;
    ceiling.tick(ms);
    ceiling.altitude = 10.f;
    ceiling.in.above_start = Flight::ceiling + 20.f;
    ceiling.in.pitch = 1.f;
    for (unsigned t = 0; t < 1000; t += ms) {
        CHECK(ceiling.tick(ms).nose == 0.f);
        CHECK(std::abs(ceiling.altitude - 10.f) < .01f);
    }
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
    CHECK(planar(resumed.velocity) < 15.f); // no accumulated boost
    r.flight.reset();
    CHECK(!r.flight.flying() && !r.flight.step(r.in).apply);
    r.in.now += 20;
    CHECK(!r.flight.step(r.in).apply);
    for (int i = 0; i < 16; ++i) {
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
            case 13: bad.above_start = nan; break;
            case 14: bad.above_start = 10001.f; break;
            case 15: bad.velocity.z = 301.f; break;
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
        high_speed_arc(ms);
        vertical_recovery(ms);
        reverse_and_flare(ms);
        pitch_and_boost(ms);
        const auto coast = climb_and_land(ms, false, true, 9.81f);
        const auto brake = climb_and_land(ms, true, true, 9.81f);
        CHECK(brake > coast + 500); // deliberate landing is gentler than full-speed dive
    }
    climb_and_land(20, true, false, 9.81f);
    climb_and_land(20, false, true, 0.f);
    handling();
    interrupted();
    std::puts("Boomazoom vertical flight, high-speed steering, thrust, flare and recovery checks passed.");
}
