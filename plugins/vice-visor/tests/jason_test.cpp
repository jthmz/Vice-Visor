// Standalone C++17. Simulates the script thread, player and outfit collections.
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cwchar>
#include <initializer_list>
#include <map>
#include <set>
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
    bool refuse_item = false, refuse_stream = false, refuse_commit = false;
    bool supported = true, empty_token = false, token_read = false, ready = false;
    void (*after_insert)() = nullptr;
    void (*during_wait)() = nullptr;
    uint64_t missing = 0, wearing = original, last_pair = 0;
    unsigned allocations = 0, fail_allocation = 0, copies = 0, fail_copy = 0;
    unsigned inserted = 0, starts = 0, polls = 0, commits = 0, writes = 0;
    unsigned waits = 0, delay = 0;
    uint64_t now = 1000;
    uint32_t pending = UINT32_MAX;
    unsigned fail_insert = 0;
    uint32_t candidate = UINT32_MAX;
    std::set<uint32_t> cleared;
    std::set<uint32_t> modified;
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
bool stream_supported() { return w.supported; }
bool begin_stream(uint32_t id) {
    CHECK(stream_supported() && w.outfits.count(id));
    ++w.starts;
    w.pending = id;
    w.token_read = w.ready = false;
    return !w.refuse_stream;
}
uint64_t GetTickCount64() { return w.now; }
void scriptWait(unsigned ms) {
    CHECK(!ms && w.outfits.count(w.pending) && ++w.waits < 100);
    w.now += 100;
    if (w.during_wait) w.during_wait();
}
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
    w.candidate = id;
    w.cleared.clear();
    w.parts.clear();
    w.outfits.at(id) = w.wearing;
    return flag(true);
}
uint64_t call(uint64_t key, uint32_t id, uint32_t tag) {
    CHECK(key == 0xE046A2B252AF148Full && tag);
    CHECK(id == w.candidate && w.outfits.at(id) == w.wearing && w.parts.empty());
    w.modified.insert(id);
    CHECK(w.cleared.insert(tag).second);
    // The old jacket exists. Empty slots must not abort an otherwise valid edit.
    return flag(tag == 0xB82D0DBAu);
}
uint64_t call(uint64_t key, uint32_t id, uint64_t pair) {
    CHECK(key == 0x702229C7017811F7ull && id == w.candidate);
    CHECK(w.outfits.at(id) == (w.parts.empty() ? w.wearing : w.parts.back()));
    ++w.inserted;
    w.last_pair = pair;
    if (w.refuse_item || w.fail_insert == w.inserted) return flag(false);
    w.parts.push_back(pair);
    w.outfits.at(id) = pair;
    if (w.after_insert) w.after_insert();
    return flag(true);
}
uint64_t token_low() { return 0x41122334'5a000000ull | w.pending; }
constexpr uint32_t token_high = 0x8675309u;
jason::OutfitToken read_token(uint64_t key, uint32_t id) {
    CHECK(key == 0xAFA09F8BEEEE7FB7ull && !w.refuse_stream && w.pending == id);
    CHECK(w.outfits.count(id));
    w.token_read = true;
    if (w.empty_token) return {};
    return {token_low(), token_high, 0};
}
uint64_t call(uint64_t key, uint64_t low, uint32_t high) {
    CHECK(key == 0xFCB8DFE9665755DBull && w.token_read && !w.empty_token);
    CHECK(low == token_low() && high == token_high && w.outfits.count(w.pending));
    ++w.polls;
    w.ready = w.waits >= w.delay;
    return flag(w.ready);
}
uint64_t call(uint64_t key, Ped p, uint64_t low, uint32_t high, bool option) {
    CHECK(key == 0x33E80177B03DA5B6ull && !option && w.ready);
    CHECK(low == token_low() && high == token_high && w.outfits.count(w.pending));
    CHECK(!(p != w.player));
    CHECK((w.who == 0x072B3FF4 && w.model == 0xFBF1DAE41545B75Dull) ||
          (w.who == 0xD058819F && (w.model == 0x6B13B6B43F959856ull || w.model == 0x95460BFDB3907738ull)));
    CHECK(w.foot && !w.entering && !w.loading && !w.switching && !w.dying);
    CHECK(w.mandy && !w.vise && !w.editor && !w.core);
    ++w.commits;
    if (w.refuse_commit) return flag(false);
    ++w.writes;
    w.wearing = w.outfits.at(w.pending);
    return flag(true);
}
template <typename R, typename... Args> R invoke(uint64_t key, Args... args) {
    CHECK(nativeExists(key));
    if constexpr (std::is_same_v<R, jason::OutfitToken>) {
        return read_token(key, args...);
    } else {
        const uint64_t result = call(key, args...);
        if constexpr (std::is_same_v<R, bool>) return (result & 0xff) != 0;
        else if constexpr (!std::is_void_v<R>) return static_cast<R>(result);
    }
}
}

constexpr uint32_t first = jason::items[0].id;
int run(jason::Session& s, uint64_t id = first) {
    s.observe(w.player);
    return s.apply({1, 57, id, 0, 0}, w.player);
}

void observe(jason::Session& s, unsigned ticks) {
    while (ticks--) s.observe(w.player);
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
                         jason::remove_tag, jason::appearance, jason::loaded, jason::commit, jason::model_key}) {
        w.missing = key;
        CHECK(run(s) == 2);
    }
    w.missing = 0;
    w.supported = false; CHECK(run(s) == 2); w.supported = true;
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
        CHECK(jason::find_item(piece.id) == &piece);
        if (piece.mix_key)
            CHECK(jason::mix_piece(piece.mix_key, jason::slot(piece.layer)) == &piece);
        CHECK(piece.id && run(s, piece.id) == 1);
        CHECK(w.last_pair == (uint64_t(piece.variant) << 32 | piece.id));
        CHECK(w.wearing == w.last_pair && w.outfits.size() == 2 && w.outfits.at(0) == original);
        CHECK(w.outfits.at(w.candidate) == w.wearing);
    }
    CHECK(w.commits == w.inserted && w.copies == w.inserted + 1);
    w.foot = false; CHECK(run(s, 0) == 72); w.foot = true;
    const auto held = w.outfits;
    w.refuse_commit = true;
    CHECK(run(s) == 74 && run(s, 0) == 74 && w.outfits == held);
    w.refuse_commit = false;
    CHECK(run(s, 0) == 1 && w.wearing == original && w.outfits.size() == 1);
    CHECK(run(s, 0) == 73 && w.outfits.at(0) == original);
    w.wearing = 99;
    CHECK(run(s) == 1 && w.outfits.size() == 2 && !w.outfits.count(0));
    CHECK(run(s, 0) == 1 && w.wearing == 99 && w.outfits.size() == 1);
    observe(s, 30);
    CHECK(w.outfits.empty());
}

void wait_for_appearance() {
    w = {};
    jason::Session s;
    w.delay = 3;
    CHECK(run(s) == 1 && w.waits == 3 && w.commits == 1);
    CHECK(w.starts == 1 && w.polls && w.wearing == w.last_pair);

    // A timed-out change must leave the previous dress and undo handles intact.
    const auto held = w.outfits;
    const auto worn = w.wearing;
    const auto start = w.now;
    w.delay = UINT32_MAX;
    CHECK(run(s, jason::looks[0].id) == 74);
    CHECK(w.now - start >= 5000 && w.now - start <= 5100);
    CHECK(w.commits == 1 && w.outfits == held && w.wearing == worn);
    w.delay = w.waits + 2;
    CHECK(run(s, 0) == 1 && w.wearing == original && w.commits == 2);
    observe(s, 30);
    CHECK(w.outfits.empty());

    // The player can change on the very tick a request becomes ready.
    w = {};
    w.delay = 1;
    w.during_wait = [] { ++w.player.b; };
    CHECK(run(s) == 7 && w.outfits.empty() && !w.commits);
    CHECK(w.wearing == original && run(s, 0) == 73);
}

void streaming_lifetime() {
    w = {};
    jason::Session s;
    CHECK(run(s) == 1);
    const auto held = w.outfits;
    CHECK(held.size() == 2 && held.at(0) == original && held.at(w.candidate) == w.wearing);
    observe(s, 29);
    CHECK(w.outfits == held && w.writes == 1);
    observe(s, 1);
    CHECK(w.outfits.size() == 1 && w.outfits.at(0) == original);
    CHECK(run(s, 0) == 1 && w.wearing == original);
    CHECK(s.apply({1, 57, 0, 0, 0}, w.player) == 73); // consumed immediately
    observe(s, 29);
    CHECK(w.outfits.size() == 1 && w.outfits.at(0) == original);
    observe(s, 1);
    CHECK(w.outfits.empty() && w.writes == 2 && w.copies == 2);

    CHECK(run(s) == 1 && run(s, 0) == 1 && w.outfits.size() == 1);
    w.switching = true;
    observe(s, 1);
    CHECK(w.outfits.empty() && w.writes == 4);
}

void conflicts() {
    w = {};
    jason::Session s;
    // Changing from the leopard jacket to a tee must expose the tee. A jacket
    // replacement, by contrast, should leave the existing shirt underneath.
    const auto check = [&](uint32_t item, unsigned count, std::initializer_list<uint32_t> tags) {
        CHECK(run(s, item) == 1 && w.cleared.size() == count);
        for (auto tag : tags) CHECK(w.cleared.count(tag));
        CHECK(!w.modified.count(0) && w.outfits.at(0) == original);
    };
    check(0xAFEC22C6, 27, {0xB7174333, 0x1B3E549C, 0xB82D0DBA, 0xE06D30CE});
    check(0x66593843, 6, {0xB82D0DBA, 0xAD664D61, 0x53D302D9, 0xE06D30CE, 0xECE2D351, 0x9DEBFCC2});
    check(0x4F1FD997, 6, {0x1D4C528A, 0x917311A8});
    check(0x44F20695, 6, {0xD7C6BADD, 0x777EC6EF});
    check(0xA9AE6F62, 3, {0x9925C067});
    check(0x7386601B, 6, {0xD49A5421, 0x7A4CDFC3});
    check(0x7394658E, 6, {0x284F1925, 0x5FC29285});
    check(0x55C9D860, 3, {0x7FE84E9E});
    check(0xD63D6549, 3, {0xEABE0032});
    // Pit Lane replaces outerwear, trousers and shoes in the same candidate.
    check(0x102, 18, {0xB82D0DBA, 0x1D4C528A, 0xD7C6BADD});
    CHECK(run(s, 0) == 1 && !w.modified.count(0) && w.wearing == original);
    observe(s, 30);
    CHECK(w.outfits.empty());
}

void failed_first_edit() {
    for (unsigned failure = 1; failure <= 8; ++failure) {
        w = {};
        jason::Session s;
        if (failure <= 2) w.fail_allocation = failure;
        else if (failure <= 4) w.fail_copy = failure - 2;
        else if (failure == 5) w.refuse_item = true;
        else if (failure == 6) w.refuse_stream = true;
        else if (failure == 7) w.empty_token = true;
        else w.refuse_commit = true;
        CHECK(run(s) == (failure <= 4 ? 75 : 74));
        CHECK(w.outfits.empty() && !w.writes && run(s, 0) == 73);
        if (failure < 6) CHECK(!w.starts);
        if (failure < 7) CHECK(!w.token_read);
        if (failure < 8) CHECK(!w.polls && !w.commits);
        else CHECK(w.commits == 1);
    }
}

void custom_mixes() {
    w = {};
    jason::Session s;
    // Empty, swapped, incomplete and unknown keys must fail before a
    // collection is captured, even if the other two pieces are valid.
    for (auto bad : {0x4A000000u, 0x4A0D0119u, 0x4A010D00u, 0x4A010DFFu, 0x4A010101u})
        CHECK(run(s, bad) == 5);
    CHECK(!w.allocations && !w.writes);
    CHECK(run(s, 0x4A010D19) == 1);
    CHECK(w.parts.size() == 3 && w.starts == 1 && w.commits == 1);
    CHECK(uint32_t(w.parts[0]) == 0xAFEC22C6 && uint32_t(w.parts[1]) == 0xA4CF18E7 &&
          uint32_t(w.parts[2]) == 0xED1C2082);
    CHECK(w.cleared.count(0xB7174333) && w.cleared.count(0xB82D0DBA));
    const auto held = w.outfits;
    const auto worn = w.wearing;
    for (unsigned i = 1; i <= 3; ++i) {
        w.fail_insert = w.inserted + i;
        CHECK(run(s, 0x4A0C0E24) == 74);
        CHECK(w.outfits == held && w.wearing == worn && w.starts == 1 && w.writes == 1);
    }
    w.fail_insert = 0;
    CHECK(run(s, 0x4A0C0E24) == 1);
    CHECK(w.parts.size() == 3 && w.starts == 2 && w.commits == 2);
    CHECK(uint32_t(w.parts[0]) == 0x66593843 && uint32_t(w.parts[1]) == 0x4F1FD997 &&
          uint32_t(w.parts[2]) == 0x83707EFF);
    CHECK(!w.cleared.count(0xB7174333) && w.cleared.count(0xB82D0DBA));
    CHECK(run(s, 0) == 1 && w.wearing == original);
    observe(s, 30);
    CHECK(w.outfits.empty());
}

void expanded_mixes() {
    w = {};
    jason::Session s;
    // The appended keys sit outside the three original key ranges. Each
    // layer still has to resolve in Jason's own catalog before capture.
    constexpr uint32_t mix = 0x4A25313D;
    CHECK(run(s, 0x4A31253D) == 5 && run(s, 0x4A253149) == 5);
    CHECK(run(s, 0xC7FFB6A3) == 5 && !w.allocations); // Mandy's 777 Crop Top
    CHECK(s.apply({1, 57, mix, 1, 0}, w.player) == 1);
    CHECK(w.outfits.empty() && w.wearing == original && !w.writes && !w.starts);
    CHECK(w.parts.size() == 3 && uint32_t(w.parts[0]) == 0x2EE206EE &&
          uint32_t(w.parts[1]) == 0x1B3B55D9 && uint32_t(w.parts[2]) == 0x64C3DC17);
    const auto checked = w.parts;
    CHECK(run(s, mix) == 1 && w.parts == checked && w.writes == 1);
    const auto held = w.outfits;
    w.fail_insert = w.inserted + 3;
    CHECK(run(s, 0x4A303C48) == 74 && w.outfits == held && w.writes == 1);
    CHECK(run(s, 0x4A303C48) == 1 && w.writes == 2);
    CHECK(w.parts.size() == 3 && uint32_t(w.parts[0]) == 0x8BB119A8 &&
          uint32_t(w.parts[1]) == 0xF06DC5BF && uint32_t(w.parts[2]) == 0x6B85BEC6);
    CHECK(run(s, 0) == 1 && w.wearing == original);
    observe(s, 30);
    CHECK(w.outfits.empty());
}

void mandy_wardrobe() {
    w = {};
    jason::Session m(true), j;
    constexpr uint32_t mix = 0x4A0151A1, end = 0x4A50A0F0;
    const auto use = [&](uint32_t choice, uint32_t flags = 0) {
        m.observe(w.player);
        return m.apply({1, 62, choice, flags, 0}, w.player);
    };
    CHECK(use(mix) == 71 && !w.allocations);
    CHECK(m.apply({1, 57, mix, 0, 0}, w.player) == 5);
    CHECK(j.apply({1, 62, mix, 0, 0}, w.player) == 5);
    w.who = 0xD058819F;
    CHECK(use(mix) == 71); // A stale Jason body is never Mandy.
    w.model = 0x6B13B6B43F959856ull;
    CHECK(use(first) == 5 && use(jason::looks[0].id) == 5);
    CHECK(use(0x4A0151A0) == 5 && use(0x4A5101A1) == 5);
    CHECK(use(0, 1) == 5 && use(mix, 2) == 5 && !w.allocations);
    CHECK(use(mix, 1) == 1 && w.outfits.empty() && !w.writes);
    CHECK(w.parts.size() == 3 && uint32_t(w.parts[0]) == 0xC7FFB6A3 &&
          uint32_t(w.parts[1]) == 0x0161CA1E && uint32_t(w.parts[2]) == 0x67529CC3);
    CHECK(use(0) == 73 && use(end) == 1);
    const auto before = w.outfits;
    w.fail_insert = w.inserted + 2;
    CHECK(use(mix, 1) == 79 && w.outfits == before && w.writes == 1);
    w.fail_insert = w.inserted + 3;
    CHECK(use(mix) == 74 && w.writes == 1 && w.outfits == before);
    for (const auto& piece : jason::mandy_items) {
        CHECK(!jason::find_item(piece.id) && jason::find_item(piece.id, true) == &piece);
        CHECK(use(piece.id) == 1 && w.last_pair == ((uint64_t(piece.variant) << 32) | piece.id));
    }
    CHECK(use(0) == 1 && w.wearing == original);
    observe(m, 30);
    CHECK(w.outfits.empty());
    w.model = 0x95460BFDB3907738ull;
    CHECK(use(mix) == 1);
    w.during_wait = [] { w.model = 0x6B13B6B43F959856ull; };
    w.delay = w.waits + 2;
    const auto count = w.writes;
    CHECK(use(end) == 71 && w.outfits.empty() && count == w.writes);
    CHECK(use(0) == 73);
}

void quick_piece_checks() {
    const auto exercise = [](bool mandy, const auto& items, uint32_t other) {
        w = {};
        if (mandy) { w.who = 0xD058819F; w.model = 0x95460BFDB3907738ull; }
        jason::Session s(mandy);
        const auto use = [&](uint64_t value, uint32_t flags = 2) {
            return s.apply({1, mandy ? 62u : 57u, value, flags, 0}, w.player);
        };
        const auto id = items[0].id;
        CHECK(use(other) == 5 && use((1ull << 32) | id) == 5 && use(id, 1) == 5);
        CHECK(!w.allocations);
        for (const auto& piece : items) {
            CHECK(use(piece.id) == 1 && w.parts.size() == 1);
            CHECK(w.last_pair == ((uint64_t(piece.variant) << 32) | piece.id));
            CHECK(w.outfits.empty() && w.wearing == original);
        }
        CHECK(!w.starts && !w.commits && !w.writes && use(0, 0) == 73);
        CHECK(use(id, 0) == 1);
        const auto held = w.outfits;
        const auto worn = w.wearing;
        w.refuse_item = true;
        CHECK(use(items[1].id) == 74);
        w.refuse_item = false;
        CHECK(use(items[1].id) == 1 && w.outfits == held && w.wearing == worn);
        CHECK(w.writes == 1 && w.starts == 1 && w.commits == 1);
        CHECK(use(0, 0) == 1 && w.wearing == original);
        observe(s, 30);
        CHECK(w.outfits.empty());
    };
    exercise(false, jason::items, jason::mandy_items[0].id);
    exercise(true, jason::mandy_items, jason::items[0].id);
}

void clothing_logs() {
    char line[128]{};
    jason::format_result(line, sizeof(line), {7, 57, 0x4D01'0001'0378'04B6ull, 1, 0}, 1);
    CHECK(std::strcmp(line, "Vice Visor / request 7 / action 57 / result 1 / Jason 4D010001037804B6 / check") == 0);
    jason::format_result(line, sizeof(line), {8, 62, 0x4D02'0001'0285'036Cull, 0, 0}, 1);
    CHECK(std::strcmp(line, "Vice Visor / request 8 / action 62 / result 1 / Mandy 4D0200010285036C / wear") == 0);
    jason::format_result(line, sizeof(line), {9, 62, 0x0161CA1Eu, 2, 0}, 74);
    CHECK(std::strcmp(line, "Vice Visor / request 9 / action 62 / result 74 / Mandy 0161CA1E / check") == 0);
    jason::format_result(line, sizeof(line), {10, 57, 0, 0, 0}, 1);
    CHECK(std::strcmp(line, "Vice Visor / request 10 / action 57 / result 1 / Jason 00000000 / restore") == 0);
}

void store_catalog() {
    std::set<uint32_t> ids;
    for (const auto& item : jason::items) CHECK(ids.insert(item.id).second);
    for (const auto& item : jason::mandy_items) CHECK(ids.insert(item.id).second);
    for (const auto& look : jason::looks) CHECK(ids.insert(look.id).second);
    for (bool mandy : {false, true}) {
        const size_t count = mandy ? 1551 : 2000;
        CHECK(!jason::store_piece(0, mandy) && !jason::store_piece(count + 1, mandy));
        for (size_t i = 1; i <= count; ++i) {
            const auto* item = jason::store_piece(i, mandy);
            CHECK(item && item->id && ids.insert(item->id).second);
            CHECK(item->variant == 0x44E21C90 && !item->mix_key && item->layer != jason::Layer::unknown);
            CHECK((item->id >> 24) != 0x4A && (item->id >> 24) != 0x4D);
        }

        w = {};
        if (mandy) { w.who = 0xD058819F; w.model = 0x95460BFDB3907738ull; }
        jason::Session s(mandy);
        const auto use = [&](uint64_t value, uint32_t flags = 0) {
            s.observe(w.player);
            return s.apply({1, mandy ? 62u : 57u, value, flags, 0}, w.player);
        };
        // File-order indices are per character, not global or per layer.
        const uint64_t mix = mandy ? 0x4D02'0001'0285'036Cull : 0x4D01'0001'0378'04B6ull;
        const uint32_t top = mandy ? 0xC2896A70 : 0xC04C0DEC;
        const uint32_t watch = mandy ? 0x9C5E55C1 : 0x79EEEBD3;
        const uint32_t other = mandy ? 0xC04C0DEC : 0xC2896A70;
        CHECK(use(other) == 5 && use(other, 2) == 5);
        CHECK(use(mix ^ (3ull << 48), 1) == 5 && use(mix ^ (3ull << 48)) == 5);
        CHECK(use(mix & ~(0xffffull << 32)) == 5 && use(mix | 0xffffull) == 5);
        CHECK(use((mix & ~0xffffull) | count, 1) == 5); // watch in shoes slot
        CHECK(use(mix, 2) == 5 && use(top, 1) == 5 && use(watch, 3) == 5);
        CHECK(use(0, 2) == 5 && use(UINT32_MAX, 2) == 5);
        CHECK(use(jason::looks[0].id, 2) == 5 && use(0x4A010D19, 2) == 5);
        CHECK(use(0x12C94970) == 5 && use(0xE044705E) == 5 && !w.allocations);

        CHECK(use(watch, 2) == 1 && w.parts.size() == 1 && w.cleared.count(0x7FE84E9E));
        CHECK(w.last_pair == (0x44E21C9000000000ull | watch));
        w.fail_insert = w.inserted + 1;
        CHECK(use(watch, 2) == 74 && w.outfits.empty());
        CHECK(use(mix, 1) == 1 && w.parts.size() == 3 && w.outfits.empty());
        CHECK(uint32_t(w.parts[0]) == top);
        CHECK(uint32_t(w.parts[1]) == (mandy ? 0x7C2FE4B0u : 0xFD8E278Au));
        CHECK(uint32_t(w.parts[2]) == (mandy ? 0xF3A281F3u : 0x32EDDEE1u));
        CHECK(!w.starts && !w.writes && w.wearing == original && use(0) == 73);
        CHECK(use(watch) == 1 && w.writes == 1);
        const auto held = w.outfits;
        w.fail_insert = w.inserted + 2;
        CHECK(use(mix, 1) == 79 && w.outfits == held);
        w.fail_insert = w.inserted + 3;
        CHECK(use(mix) == 74 && w.outfits == held && w.writes == 1);
        CHECK(use(mix) == 1 && w.writes == 2 && w.parts.size() == 3);
        CHECK(use(top, 2) == 1 && w.writes == 2);
        CHECK(use(0) == 1 && w.wearing == original);
        observe(s, 30);
        CHECK(w.outfits.empty());
    }
}

void check_mix() {
    w = {};
    jason::Session s;
    constexpr uint32_t mix = 0x4A010D19;
    const auto check = [&](uint64_t value) {
        return s.apply({1, 57, value, 1, 0}, w.player);
    };
    // A check never doubles as restore, a single item or a preset.
    for (auto id : {0u, first, jason::looks[0].id, 0x4A0D0119u, 0x4A010D00u, 0x4A010DFFu})
        CHECK(check(id) == 5);
    CHECK(check((1ull << 32) | mix) == 5);
    CHECK(s.apply({1, 57, mix, 3, 0}, w.player) == 5);
    CHECK(s.apply({1, 57, mix, 1, 1}, w.player) == 5);
    w.foot = false; CHECK(check(mix) == 72); w.foot = true;
    w.who = 0; CHECK(check(mix) == 71); w.who = 0x072B3FF4;
    w.mandy = false; CHECK(check(mix) == 2); w.mandy = true;
    w.camera = false; CHECK(check(mix) == 7); w.camera = true;
    CHECK(!w.allocations);

    CHECK(check(mix) == 1);
    CHECK(w.allocations == 1 && w.copies == 1 && w.outfits.empty());
    CHECK(w.parts.size() == 3 && w.cleared.count(0xB7174333) && w.cleared.count(0xB82D0DBA));
    const auto parts = w.parts;
    const auto cleared = w.cleared;
    w.fail_allocation = w.allocations + 1;
    CHECK(check(mix) == 75 && w.outfits.empty());
    w.fail_copy = w.copies + 1;
    CHECK(check(mix) == 75 && w.outfits.empty());
    for (unsigned i = 0; i < 3; ++i) {
        w.fail_insert = w.inserted + 1 + i;
        CHECK(check(mix) == 78 + static_cast<int>(i) && w.outfits.empty());
    }
    w.after_insert = [] { w.switching = true; };
    CHECK(check(mix) == 7 && w.outfits.empty());
    w.after_insert = nullptr;
    w.switching = false;
    CHECK(!w.starts && !w.polls && !w.waits && !w.commits && !w.writes);
    CHECK(w.wearing == original && run(s, 0) == 73);

    // Wear still runs the whole assembly again. Subsequent checks must not
    // replace or release either the in-flight collection or the undo handle.
    CHECK(run(s, mix) == 1 && w.parts == parts && w.cleared == cleared);
    const auto held = w.outfits;
    const auto worn = w.wearing;
    CHECK(check(0x4A0C0E24) == 1 && w.parts != parts && w.outfits == held);
    w.fail_insert = w.inserted + 2;
    CHECK(check(mix) == 79 && w.outfits == held);
    CHECK(w.wearing == worn && w.starts == 1 && w.commits == 1 && w.writes == 1);
    CHECK(run(s, 0) == 1 && w.wearing == original);
    observe(s, 30);
    CHECK(w.outfits.empty());
}

void full_looks() {
    for (const auto& look : jason::looks) {
        w = {};
        jason::Session s;
        CHECK(run(s, look.id) == 1);
        CHECK(w.parts.size() == 3 && w.writes == 1 && w.starts == 1 && w.commits == 1);
        for (unsigned i = 0; i < 3; ++i) {
            const auto* piece = jason::find_item(look.parts[i]);
            CHECK(piece && w.parts[i] == ((uint64_t(piece->variant) << 32) | piece->id));
        }
        CHECK(run(s, 0) == 1 && w.wearing == original && w.outfits.size() == 1);
        observe(s, 30);
        CHECK(w.outfits.empty());
    }
    for (unsigned part = 1; part <= 3; ++part) {
        w = {};
        jason::Session s;
        w.fail_insert = part;
        CHECK(run(s, jason::looks[0].id) == 74);
        CHECK(w.inserted == part && !w.starts && !w.writes);
        CHECK(w.outfits.empty() && w.wearing == original);
    }
    w = {};
    jason::Session s;
    CHECK(run(s, first) == 1);
    const auto prior = w.wearing;
    const auto held = w.outfits;
    w.fail_insert = w.inserted + 2;
    CHECK(run(s, jason::looks[0].id) == 74 && w.wearing == prior && w.outfits == held);
    CHECK(run(s, 0) == 1 && w.wearing == original && w.outfits.size() == 1);
    observe(s, 30);
    CHECK(w.outfits.empty());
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
    CHECK(run(s) == 7 && w.outfits.empty() && !w.starts);
    w.after_insert = [] { w.who = 0xD058819F; };
    CHECK(run(s) == 71 && w.outfits.empty() && !w.starts);
    w = {};
    CHECK(run(s) == 1);
    w.delay = w.waits + 2;
    w.during_wait = [] { w.who = 0xD058819F; };
    CHECK(run(s, 0) == 71 && w.commits == 1 && w.writes == 1 && w.outfits.empty());
}
} // namespace

int main() {
    validation();
    restore();
    wait_for_appearance();
    streaming_lifetime();
    conflicts();
    failed_first_edit();
    custom_mixes();
    expanded_mixes();
    mandy_wardrobe();
    quick_piece_checks();
    clothing_logs();
    store_catalog();
    check_mix();
    full_looks();
    transitions();
}
