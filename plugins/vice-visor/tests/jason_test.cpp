// Standalone C++17. Simulates the script thread, player and outfit collections.
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cwchar>
#include <initializer_list>
#include <map>
#include <type_traits>
#include <vector>

#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%d: %s\n", __LINE__, #x); std::abort(); } } while (0)

namespace {
constexpr int FALSE = 0;
struct Request { uint32_t id, op; uint64_t value; uint32_t flags, reserved; };
struct Ped {
    uint64_t a = 0, b = 0;
    bool valid() const { return a || b; }
    bool operator!=(Ped p) const { return a != p.a || b != p.b; }
};
constexpr uint64_t original = 0x12121212'34343434ull;
struct World {
    Ped player{1, 2};
    uint32_t who = 0x072B3FF4;
    uint64_t model = 0xFBF1DAE41545B75Dull;
    bool mandy = true, vise = false, editor = false, core = false;
    bool foot = true, camera = true, fade = true, dying = false, entering = false;
    bool loading = false, switching = false, ragdoll = false;
    bool refuse_item = false, refuse_layers = false, refuse_plain = false;
    void (*after_insert)() = nullptr;
    void (*after_refusal)() = nullptr;
    uint64_t missing = 0, wearing = original, last_pair = 0;
    unsigned allocations = 0, fail_allocation = 0, copies = 0, fail_copy = 0;
    unsigned inserted = 0, layered = 0, plain = 0, writes = 0;
    unsigned fail_insert = 0;
    std::vector<uint64_t> parts;
    std::map<uint32_t, uint64_t> outfits;
} w;

bool GetModuleHandleW(const wchar_t* name) {
    if (!std::wcscmp(name, L"mandy-love.asi")) return w.mandy;
    if (!std::wcscmp(name, L"vise_core.dll")) return w.vise;
    if (!std::wcscmp(name, L"modmee.asi")) return w.editor;
    CHECK(!std::wcscmp(name, L"modmee_core.dll"));
    return w.core;
}
Ped local_player() { return w.player; }
bool nativeExists(uint64_t key) { return key != w.missing; }
int flag(bool b) { return b ? 0x101 : 0x100; } // only the low byte is significant
namespace DLC { int GET_IS_LOADING_SCREEN_ACTIVE() { return flag(w.loading); } }
namespace STREAMING { int IS_PLAYER_SWITCH_IN_PROGRESS() { return flag(w.switching); } }
namespace CAM {
int IS_GAMEPLAY_CAM_RENDERING() { return flag(w.camera); }
int IS_SCREEN_FADED_IN() { return flag(w.fade); }
}
namespace PED {
// ViceHook treats any nonzero low byte as true, regardless of the upper bits.
int IS_PED_ON_FOOT(Ped) { return w.foot ? 0x1ff : 0x100; }
int IS_PED_DEAD_OR_DYING(Ped, int) { return flag(w.dying); }
int IS_PED_GETTING_INTO_A_VEHICLE(Ped) { return flag(w.entering); }
int IS_PED_RAGDOLL(Ped) { return flag(w.ragdoll); }
}
namespace PLAYER {
int VI_GET_PLAYER_CHARACTER_HASH(int index) { CHECK(index == 0); return int(w.who); }
}
namespace vh {
template <typename R, typename... Args> R invoke(uint64_t key, Args... args);
}
#include "../jason.hpp"

namespace vh {
uint64_t call(uint64_t key) {
    CHECK(key == 0xF3C87E2F9F2FF6B1ull);
    if (++w.allocations == w.fail_allocation) return 0x1234ffffu;
    const uint32_t id = w.allocations - 1; // zero is a legal collection
    CHECK(w.outfits.emplace(id, 0).second);
    return id;
}
uint64_t call(uint64_t key, uint32_t id) {
    CHECK(key == 0x8D7FC24751107432ull && w.outfits.erase(id) == 1);
    return 0;
}
uint64_t call(uint64_t key, Ped p) {
    CHECK(key == 0x6DEF2C9A2589560Cull && !(p != w.player));
    return w.model;
}
uint64_t call(uint64_t key, Ped p, uint32_t id) {
    CHECK(key == 0xB50C7619AE6B8700ull && !(p != w.player));
    if (++w.copies == w.fail_copy) return flag(false);
    w.parts.clear();
    w.outfits.at(id) = w.wearing;
    return flag(true);
}
uint64_t call(uint64_t key, uint32_t id, uint64_t pair) {
    CHECK(key == 0x702229C7017811F7ull);
    CHECK(w.outfits.at(id) == (w.parts.empty() ? w.wearing : w.parts.back()));
    ++w.inserted;
    w.last_pair = pair;
    if (w.refuse_item || w.fail_insert == w.inserted) return flag(false);
    w.parts.push_back(pair);
    w.outfits.at(id) = pair;
    if (w.after_insert) w.after_insert();
    return flag(true);
}
uint64_t apply(Ped p, uint32_t id, bool refused) {
    CHECK(!(p != w.player) && w.who == 0x072B3FF4 && w.model == 0xFBF1DAE41545B75Dull);
    CHECK(w.foot && !w.entering && !w.loading && !w.switching && !w.dying);
    CHECK(w.mandy && !w.vise && !w.editor && !w.core);
    if (refused) {
        if (w.after_refusal) w.after_refusal();
        return flag(false);
    }
    ++w.writes;
    w.wearing = w.outfits.at(id);
    return flag(true);
}
uint64_t call(uint64_t key, uint32_t id, uint64_t pair, Ped p, uint64_t a, uint64_t b, uint32_t flags) {
    CHECK(key == 0xE8D8030504D180D3ull && !pair && !a && !b && !flags);
    ++w.layered;
    return apply(p, id, w.refuse_layers);
}
uint64_t call(uint64_t key, uint32_t id, uint64_t pair, Ped p, uint32_t flags) {
    CHECK(key == 0x445E49C55E96BD9Eull && !pair && !flags);
    ++w.plain;
    return apply(p, id, w.refuse_plain);
}
template <typename R, typename... Args> R invoke(uint64_t key, Args... args) {
    CHECK(nativeExists(key));
    const uint64_t result = call(key, args...);
    if constexpr (std::is_same_v<R, bool>) return (result & 0xff) != 0;
    else if constexpr (!std::is_void_v<R>) return static_cast<R>(result);
}
}

constexpr uint32_t first = jason::items[0].id;
int run(jason::Session& s, uint64_t id = first) {
    s.observe(w.player);
    return s.apply({1, 57, id, 0, 0}, w.player);
}

void validation() {
    w = {};
    jason::Session s;
    CHECK(run(s, 0) == 73);
    CHECK(run(s, uint64_t(first) | (1ull << 32)) == 5);
    CHECK(run(s, UINT32_MAX) == 5);
    CHECK(s.apply({1, 56, first, 0, 0}, w.player) == 5);
    CHECK(s.apply({1, 57, first, 1, 0}, w.player) == 5);
    CHECK(s.apply({1, 57, 0, 0, 1}, w.player) == 5);
    for (uint64_t key : {jason::allocate, jason::release, jason::copy_worn, jason::insert,
                         jason::dress_layers, jason::dress_plain, jason::model_key}) {
        w.missing = key;
        CHECK(run(s) == 2);
    }
    w.missing = 0;
    w.mandy = false; CHECK(run(s) == 2); w.mandy = true;
    for (auto* busy : {&w.vise, &w.editor, &w.core}) {
        *busy = true; CHECK(run(s) == 2); *busy = false;
    }
    CHECK(run(s, 0) == 73 && !w.allocations && !w.writes);
    w.who = 0xD058819F; CHECK(run(s) == 71); w.who = 0x072B3FF4;
    w.model ^= 1ull << 48; CHECK(run(s) == 71); w.model ^= 1ull << 48;
    w.foot = false; CHECK(run(s) == 72); w.foot = true;
    for (auto* blocked : {&w.ragdoll, &w.entering}) {
        *blocked = true; CHECK(run(s) == 72); *blocked = false;
    }
    for (auto* blocked : {&w.loading, &w.switching, &w.dying}) {
        *blocked = true; CHECK(run(s) == 7); *blocked = false;
    }
    w.camera = false; CHECK(run(s) == 7); w.camera = true;
    w.fade = false; CHECK(run(s) == 7); w.fade = true;
    w.player = {}; CHECK(run(s) == 7);
    CHECK(!w.allocations && !w.writes);
}

void restore() {
    w = {};
    jason::Session s;
    for (const auto& piece : jason::items) {
        CHECK(piece.id && run(s, piece.id) == 1);
        CHECK(w.last_pair == (uint64_t(piece.variant) << 32 | piece.id));
        CHECK(w.wearing == w.last_pair && w.outfits.size() == 1 && w.outfits.at(0) == original);
    }
    CHECK(!w.plain && w.copies == w.inserted + 1);
    w.foot = false; CHECK(run(s, 0) == 72); w.foot = true;
    w.refuse_layers = w.refuse_plain = true;
    CHECK(run(s) == 74 && run(s, 0) == 74 && w.outfits.size() == 1);
    w.refuse_plain = false;
    CHECK(run(s, 0) == 1 && w.wearing == original && w.outfits.empty());
    CHECK(run(s, 0) == 73);
    w.wearing = 99;
    CHECK(run(s) == 1 && run(s, 0) == 1 && w.wearing == 99 && w.outfits.empty());
}

void failed_first_edit() {
    for (unsigned failure = 1; failure <= 6; ++failure) {
        w = {};
        jason::Session s;
        if (failure <= 2) w.fail_allocation = failure;
        else if (failure <= 4) w.fail_copy = failure - 2;
        else if (failure == 5) w.refuse_item = true;
        else w.refuse_layers = w.refuse_plain = true;
        CHECK(run(s) == (failure <= 4 ? 75 : 74));
        CHECK(w.outfits.empty() && !w.writes && run(s, 0) == 73);
        if (failure < 6) CHECK(!w.layered && !w.plain);
    }
}

void full_looks() {
    for (const auto& look : jason::looks) {
        w = {};
        jason::Session s;
        CHECK(run(s, look.id) == 1);
        CHECK(w.parts.size() == 3 && w.writes == 1 && w.layered == 1 && !w.plain);
        for (unsigned i = 0; i < 3; ++i) {
            const auto* piece = jason::find_item(look.parts[i]);
            CHECK(piece && w.parts[i] == ((uint64_t(piece->variant) << 32) | piece->id));
        }
        CHECK(run(s, 0) == 1 && w.wearing == original && w.outfits.empty());
    }
    for (unsigned part = 1; part <= 3; ++part) {
        w = {};
        jason::Session s;
        w.fail_insert = part;
        CHECK(run(s, jason::looks[0].id) == 74);
        CHECK(w.inserted == part && !w.layered && !w.plain && !w.writes);
        CHECK(w.outfits.empty() && w.wearing == original);
    }
    w = {};
    jason::Session s;
    CHECK(run(s, first) == 1);
    const auto prior = w.wearing;
    w.fail_insert = w.inserted + 2;
    CHECK(run(s, jason::looks[0].id) == 74 && w.wearing == prior);
    CHECK(run(s, 0) == 1 && w.wearing == original && w.outfits.empty());
}

void transitions() {
    for (int event = 0; event < 8; ++event) {
        w = {};
        jason::Session s;
        CHECK(run(s) == 1);
        switch (event) {
            case 0: w.player = {}; break;
            case 1: ++w.player.b; break;
            case 2: w.who = 0xD058819F; break;
            case 3: w.model = 0x6B13B6B43F959856ull; break;
            case 4: w.loading = true; break;
            case 5: w.switching = true; break;
            case 6: w.dying = true; break;
            case 7: w.editor = true; break;
        }
        s.observe(w.player);
        CHECK(w.outfits.empty() && w.writes == 1);
        w = {};
        CHECK(run(s, 0) == 73);
    }
    w = {};
    jason::Session s;
    w.after_insert = [] { ++w.player.b; };
    CHECK(run(s) == 7 && w.outfits.empty() && !w.layered);
    w.after_insert = [] { w.who = 0xD058819F; };
    CHECK(run(s) == 71 && w.outfits.empty() && !w.layered);
    w = {};
    CHECK(run(s) == 1);
    w.refuse_layers = true;
    w.after_refusal = [] { w.who = 0xD058819F; };
    CHECK(run(s, 0) == 71 && !w.plain && w.writes == 1 && w.outfits.empty());
}
} // namespace

int main() {
    validation();
    restore();
    failed_first_edit();
    full_looks();
    transitions();
}
