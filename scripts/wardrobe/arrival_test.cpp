// SPDX-License-Identifier: GPL-3.0-or-later
#include <cassert>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <initializer_list>
#include <vector>
#include <algorithm>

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

    // The first frame can have no witnessed dress. A later callback, a
    // reused pointer or an updated wardrobe must cancel the old request.
    const Companion first{23,3,0,2,42,1};
    assert(first.stable(first,0.25,true));
    assert(!first.stable(first,0.25,false));
    assert(!first.stable(first,0.76,true));
    assert(!first.stable(first,-1,true));
    assert(!Companion{}.same(Companion{}));
    for (unsigned change = 0; change < 6; ++change) {
        auto next = first;
        if (change == 0) ++next.player;
        if (change == 1) ++next.actor;
        if (change == 2) ++next.event;
        if (change == 3) ++next.load;
        if (change == 4) ++next.wardrobe;
        if (change == 5) ++next.mirror;
        assert(!first.stable(next,0.25,true));
        assert(next.stable(next,0.75,true));
    }
    struct Piece {
        uint32_t h, v;
        bool operator==(const Piece&) const = default;
    };
    struct Mesh { uint32_t h, place, variant; };
    const Mesh stock[] = {{100,0,1},{1,1,2},{2,2,3},{3,3,4},{4,4,5},{200,5,6}};
    const auto mesh = [](uint32_t place) { return place >= 1 && place <= 4; };
    for (size_t n : {43u,44u,251u}) {
        std::vector<Piece> outfit(n, {9,4});
        outfit[1].v = 22;
        const auto completed = supplement(outfit,stock,mesh);
        assert(completed.size() == n + 4);
        assert(std::equal(outfit.begin(),outfit.end(),completed.begin()));
        for (unsigned i = 0; i != 4; ++i)
            assert((completed[n+i] == Piece{i+1,i+2}));
        assert(supplement(outfit,stock,[](uint32_t){return true;}).empty());
    }
    for (size_t n : {0u,15u,252u,255u})
        assert(supplement(std::vector<Piece>(n),stock,mesh).empty());

    // A separate appearance record may be a partial, reordered multiset.
    // Keep appearance-only layers without replacing any worn slot or tint.
    using Items = std::vector<Piece>;
    const auto slot = [](uint32_t h) { return h == 99 ? 0u : h == 11 ? 10u : h; };
    Items worn(43, {9, 4});
    worn[0] = {10, 2};
    worn[1] = {99, 7}; // an unknown worn piece is still preserved verbatim
    const Items subset{{9, 4}, {10, 2}, {9, 4}, {99, 7}};
    assert(companion_layers(worn, {}, slot) == worn);
    assert(companion_layers(worn, subset, slot) == worn);
    assert(companion_layers(worn, worn, slot) == worn);
    auto extra = subset;
    extra.insert(extra.begin(), {12, 6});
    extra.push_back({13, 5});
    auto expected = worn;
    expected.push_back({12, 6});
    expected.push_back({13, 5});
    const auto combined = companion_layers(worn, extra, slot);
    assert(combined == expected);
    const auto fixed = supplement(combined, stock, mesh);
    assert(fixed.size() == expected.size() + 4 && std::equal(expected.begin(), expected.end(), fixed.begin()));
    assert(companion_layers(worn, Items{{10, 3}}, slot).empty()); // different variant
    assert(companion_layers(worn, Items{{11, 2}}, slot).empty()); // same slot
    assert(companion_layers(worn, Items{{10, 2}, {10, 2}}, slot).empty()); // excess copy
    assert(companion_layers(worn, Items{{12, 6}, {12, 3}}, slot).empty());
    const Items plain(43, {9, 4});
    assert(companion_layers(plain, Items{{99, 7}}, slot).empty()); // unknown slot
    assert(companion_layers(Items(250, {9, 4}), Items{{12, 6}}, slot).size() == 251);
    assert(companion_layers(Items(251, {9, 4}), Items{{12, 6}}, slot).empty());
    assert(companion_layers(plain, Items(252, {9, 4}), slot).empty());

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
    puts("Vice Life arrival: prewarm, empty slots, stable reads, companion identity and layer preservation passed.");
}
