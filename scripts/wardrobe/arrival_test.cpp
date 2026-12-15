// SPDX-License-Identifier: GPL-3.0-or-later
#include <cassert>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <initializer_list>

constexpr uint32_t PERSCHAR_LUCIA = 0xd058819f;
constexpr uint32_t other = 0x072b3ff4;
struct Part { uint32_t h = 0; };
struct Sample {
    Part f, h, u, l;
    bool wrong = false;
    bool mixed(uint32_t) const { return wrong; }
};

#include "vice_life_arrival.inc"

int main() {
    using namespace vv_arrival;
    const Sample empty{};
    for (size_t n : {43u, 44u, 50u}) {
        assert(candidate(PERSCHAR_LUCIA, n, empty, empty, 1, 255));
    }
    for (size_t n : {0u, 1u, 15u, 256u}) {
        assert(!candidate(PERSCHAR_LUCIA, n, empty, empty, 1, 255));
    }
    assert(!candidate(other, 44, empty, empty, 1, 255));
    assert(!candidate(PERSCHAR_LUCIA, 44, empty, empty, 0, 255));
    assert(!candidate(PERSCHAR_LUCIA, 44, empty, empty, 1, 0));
    assert(!candidate(PERSCHAR_LUCIA, 44, empty, empty, 1, -1));
    for (auto part : {&Sample::f, &Sample::h, &Sample::u, &Sample::l}) {
        Sample partial{};
        (partial.*part).h = 1;
        assert(!candidate(PERSCHAR_LUCIA, 50, partial, empty, 1, 255));
        assert(!candidate(PERSCHAR_LUCIA, 50, empty, partial, 1, 255));
    }
    Sample mixed{};
    mixed.wrong = true;
    assert(!candidate(PERSCHAR_LUCIA, 50, mixed, empty, 1, 255));
    assert(!candidate(PERSCHAR_LUCIA, 50, empty, mixed, 1, 255));

    Prewarm warm{};
    const auto claim = [&] { return warm.take(PERSCHAR_LUCIA, 23, 1, 8, street, true); };
    warm.observe(PERSCHAR_LUCIA, 23, 1, 8, 50, empty);
    assert(!warm.take(PERSCHAR_LUCIA, 23, 1, 8, street, false));
    assert(claim() && !claim());
    warm.observe(PERSCHAR_LUCIA, 23, 1, 8, 50, empty);
    assert(!claim()); // a refusal cannot create a retry loop in the cut
    for (unsigned change = 0; change < 5; ++change) {
        warm = {};
        warm.observe(PERSCHAR_LUCIA, 23, 1, 8, 50, empty);
        assert(!warm.take(change == 0 ? other : PERSCHAR_LUCIA, change == 1 ? 99 : 23,
                          change == 2 ? 2 : 1, change == 3 ? 9 : 8,
                          change == 4 ? 0 : street, false));
        assert(!claim());
    }
    Sample complete{};
    complete.f.h = complete.h.h = complete.u.h = complete.l.h = 1;
    for (const auto& skip : {mixed, complete}) {
        warm = {};
        warm.observe(PERSCHAR_LUCIA, 23, 1, 8, 50, skip);
        assert(!claim());
    }
    warm = {};
    warm.observe(other, 23, 1, 8, 50, empty);
    assert(!claim());
    warm.observe(PERSCHAR_LUCIA, 23, 2, 9, 50, empty);
    assert(warm.take(PERSCHAR_LUCIA, 23, 2, 9, street, true));

    Window w{};
    assert(w.check(1, street, true, false) == Step::defer);
    w.normal_at = 2.5;
    assert(w.check(1, street, false, false) == Step::defer);
    assert(w.check(1, 0, true, false) == Step::defer);
    assert(w.check(1, street, true, false) == Step::sample);
    w.slot = street;
    assert(w.check(1 + settle, street, true, false) == Step::defer);
    assert(w.check(1 + settle, street, true, true) == Step::request);
    assert(w.check(2.5, street, true, true) == Step::defer);
    w.requested = true;
    assert(w.check(3, street, true, true) == Step::pending);
    assert(w.check(3, street, false, true) == Step::defer);
    assert(w.check(3, 0xebb951c3, true, true) == Step::defer);
    assert(w.check(3, street, true, false) == Step::defer);
    puts("Vice Life arrival: one prewarm, four empty slots, identity, stable reads, expiry and cancellation passed.");
}
