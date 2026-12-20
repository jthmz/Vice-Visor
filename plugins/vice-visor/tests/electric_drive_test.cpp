// Standalone C++17 checks of confirmed electric power. Simulated donor
// torque is supplied separately from the velocity that the helper added.
#include "../electric_drive.hpp"
#include <cstdio>
#include <cstdlib>
#include <initializer_list>
#include <limits>

#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%d: %s\n", __LINE__, #x); std::abort(); } } while (0)

namespace {
using Drive = visor::ElectricDrive;

void horizontal_assist() {
    Drive::Motion motion;
    Drive::Vector out{};
    CHECK(!motion.push(.1f,.02f,60.f,out));
    const float nan = std::numeric_limits<float>::quiet_NaN();
    for (float yaw : {0.f, .61f, 1.57f, 2.4f, 3.1f, 4.4f, 5.9f}) {
        const float x = std::cos(yaw), y = std::sin(yaw);
        for (float vertical : {-1.f,0.f,1.f}) {
            const Drive::Vector v{20.f*x-.3f*y,20.f*y+.3f*x,vertical};
            const Drive::Vector f{.99875f*x,.99875f*y,.05f*vertical};
            CHECK(motion.sample(v,f,20.f));
            for (float dt : {.005f,.01f,.025f,.05f}) {
                const float sent = motion.push(10.f,dt,60.f,out);
                CHECK(sent > motion.measured && sent <= motion.measured + 9.f*dt + .00001f);
                CHECK(std::abs((out.x-v.x)*x + (out.y-v.y)*y - 9.f*dt) < .00001f);
                CHECK(std::abs(y*(out.x-v.x) - x*(out.y-v.y)) < .00001f);
                CHECK(out.z == vertical);
            }
            CHECK(motion.push(.4f,.05f,motion.measured+.05f,out) <= motion.measured+.05001f);
            CHECK(!motion.push(.4f,.05f,motion.measured,out));
            for (float invalid : {0.f,-1.f,nan,std::numeric_limits<float>::infinity()}) {
                CHECK(!motion.push(invalid,.05f,60.f,out));
                CHECK(!motion.push(.1f,invalid,60.f,out));
                CHECK(!motion.sample({invalid,0.f,0.f},{1.f,0.f,0.f},20.f));
                CHECK(!motion.push(.1f,.05f,60.f,out)); // bad read clears previous motion
            }
        }
    }
    CHECK(!motion.sample({20.f,0.f,0.f},{0.f,0.f,0.f},20.f));
    CHECK(!motion.sample({20.f,0.f,0.f},{nan,0.f,0.f},20.f));
    CHECK(!motion.sample({20.f,0.f,0.f},{-1.f,0.f,0.f},20.f));
    CHECK(!motion.sample({20.f,1.f,0.f},{1.f,0.f,0.f},20.f));
    CHECK(!motion.sample({20.f,0.f,3.f},{1.f,0.f,0.f},20.f));
    CHECK(!motion.sample({20.f,0.f,0.f},{1.f,0.f,0.f},19.f));
}

void single_reduction() {
    for (const bool ultra : {false, true}) {
        const float base = ultra ? 29.f : 26.f;
        float last = Drive::acceleration(0.f, ultra);
        for (int i = 1; i <= 750; ++i) {
            const float speed = .1f * i, pull = Drive::acceleration(speed, ultra);
            CHECK(pull > 0.f && pull <= last + .0001f && last - pull < .035f);
            if (speed <= base - 2.f) CHECK(Drive::torque(speed, ultra) == 1.f);
            if (speed >= base + 2.f)
                CHECK(std::abs(pull * speed - Drive::acceleration(0.f, ultra) * base) < .001f);
            CHECK(Drive::acceleration(speed, true) > 1.12f * Drive::acceleration(speed, false));
            last = pull;
        }
    }
}

// Reproduce the short acceleration valleys seen on the donor chassis.
// Always feed the previous command back, even when the controller fills.
float transition(bool ultra, float knee, unsigned ms) {
    Drive motor;
    const float dt = .001f * ms;
    float speed = knee - 6.f * .30f;
    CHECK(motor.shift_fill(speed, dt, ultra) == 0.f);
    for (unsigned t = ms; t <= 300; t += ms) {
        speed += 6.f * dt;
        CHECK(motor.shift_fill(speed, dt, ultra) == 0.f);
    }
    const float initial = speed;
    for (unsigned t = ms; t <= 500; t += ms) {
        const float fill = motor.shift_fill(speed, dt, ultra);
        CHECK(fill >= 0.f && fill <= .85f * Drive::acceleration(speed, ultra));
        if (t < 200) CHECK(fill > 0.f);
        if (t > 250) CHECK(fill == 0.f); // the prior request cannot re-prime a pull
        speed += fill * dt;
        if (fill > 0.f) motor.sent(speed);
    }
    const float gain = speed - initial;
    CHECK(gain > .84f && gain < 1.4f);
    // The donor resumes power. Holding a steady speed after this should
    // never create a second boost from one frame of acceleration.
    speed += 5.f * dt;
    CHECK(motor.shift_fill(speed, dt, ultra) == 0.f);
    for (int i = 0; i < 100; ++i) CHECK(motor.shift_fill(speed, dt, ultra) == 0.f);
    return gain;
}

void coast_and_invalid() {
    for (int i = 0; i < 10; ++i) {
        Drive motor;
        float speed = 11.f;
        for (int tick = 0; tick < 10; ++tick) {
            CHECK(motor.shift_fill(speed, .02f, true) == 0.f);
            if (tick != 9) speed += .12f;
        }
        switch (i) {
            case 0: motor.reset(); break;
            case 1: speed -= .20f; break; // hard deceleration
            case 2: speed += 1.f; break;   // discontinuity
            case 3: speed = 0.f; break;
            case 4: speed = -1.f; break;
            case 5: speed = 2.f; break;
            case 6: speed = std::numeric_limits<float>::quiet_NaN(); break;
            case 7: speed = std::numeric_limits<float>::infinity(); break;
            case 8: CHECK(motor.shift_fill(speed, 0.f, true) == 0.f); break;
            case 9: CHECK(motor.shift_fill(speed, .12f, true) == 0.f); break;
        }
        CHECK(motor.shift_fill(speed, .02f, true) == 0.f);
        // Every bit of the next acceleration comes from the selected CVT.
        // A feedback loop here would create free torque from our own assist.
        speed = 12.f;
        motor.reset();
        for (int tick = 0; tick < 100; ++tick) {
            CHECK(motor.shift_fill(speed, .02f, true) == 0.f);
            speed += .10f;
            motor.sent(speed);
        }
        CHECK(motor.shift_fill(speed, .02f, true) == 0.f);
    }
}
} // namespace

int main() {
    horizontal_assist();
    single_reduction();
    coast_and_invalid();
    for (float knee : {11.5f, 16.7f, 22.7f, 27.8f}) {
        for (bool ultra : {false, true}) {
            const float reference = transition(ultra, knee, 20);
            for (unsigned ms : {5u, 10u, 25u, 50u})
                CHECK(std::abs(transition(ultra, knee, ms) - reference) < .10f);
        }
    }
    std::puts("Single-speed electric curves, shift gap correction and interruption checks passed.");
}
