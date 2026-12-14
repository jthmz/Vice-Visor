// SPDX-License-Identifier: GPL-3.0-or-later
// Synthetic wardrobe. Exercise the same source as the plugin without game data.
#include <algorithm>
#include <cassert>
#include <cstdint>
#include <cstdio>
#include <map>
#include <string>
#include <unordered_set>
#include <vector>

struct Item {
    uint32_t h, v = 0;
    bool operator==(const Item& i) const { return h == i.h && v == i.v; }
};
struct WearSet { std::map<int, std::vector<Item>> kinds; std::vector<Item> tattoo_off; } set, next;
struct Skip { uint32_t blocked = 61; bool has(uint32_t id) const { return id == blocked; } } g_wd_copy_skip;
struct Subject {
    bool on = true, cross = false, look_in = true;
    uint32_t who = 1, real_who = 1, h = 1;
    uintptr_t ptr = 3, owner = 2;
    double since = 1;
} g_subj;
uint32_t g_who_played = 1, g_load_over_gen = 1, g_src_head = 99;
uint64_t g_src_active = 2;
struct Config { bool enabled = true, look_clothes = false; uint64_t src_model = 2; } g_cfg;
struct Pe { bool on = false; } g_pe;
struct Ask { int value = -1; int load() const { return value; } } g_bc_want;
struct Surprise { bool on = true; int st = 3; double done_at = 1, at = 0; } g_su_surp;
enum class Stage { Ready, WaitModel };
Stage g_stage = Stage::Ready;
double g_now = 2;
bool g_load_screen = false;
constexpr uint32_t PERSCHAR_LUCIA = 1;
uint32_t g_cc_who = 1, g_pending = 0;
bool coll_valid(uint32_t value) { return value != 0; }
struct CcDoll {
    enum { Off, On } st = On;
    uint32_t h = 1;
    uintptr_t owner = 2;
    uintptr_t ptr = 3;
    uint64_t look = 3;
} g_doll;
struct Editor { bool open = true, cmp = false; } g_cc;
uint32_t g_wd_gen = 0, g_wd_copy_gen = 0;
bool g_wd_slots_done = true, g_su_reselect = false, trying = false;
const WearSet* g_wd_bake_saved = nullptr;
std::vector<int> g_cc_undo;

namespace wd {
struct Piece { uint32_t h; uint16_t name = 1; };
constexpr Piece PIECES[] = {{10}, {11}, {20}, {21}, {30}, {31}, {40}, {41}, {60}, {61}, {62}, {70}, {71},
                            {0xf37f3a4bu}, {0xfc0bf729u}, {80}, {81}, {0x2803c610u, 0}, {72},
                            {0xdab7309au, 7}, {0x0300020bu, 7}, {102, 8},
                            {0xf11c5d68u, 9}, {0x6ba65356u, 9}, {0x6e2948afu, 10},
                            {0x1b3fcbddu, 0}, {0x9f50f269u, 0}, {0xe8cb50f5u},
                            {0xba7d5449u}, {0x324745adu}, {0x722872d6u},
                            {0x5eb877b8u}, {0x5fffb2a2u}, {0x79cecb14u}, {0x21679149u}};
}
struct Kit { std::vector<uint32_t> items; };
std::vector<Kit> g_wd_kits = {{{50, 51}}, {{11}}, {{20}}, {{21}}, {{30, 33}}, {{31}}, {{}}, {{41}},
                             {{60}}, {{61}}, {{62}}, {{70}}, {{71}},
                             {{0xf37f3a4bu}}, {{0xfc0bf729u, 999}}, {{80, 82}}, {{81}}, {{0x2803c610u}}, {{72}},
                             {{0xdab7309au}}, {{0x0300020bu}}, {{102}},
                             {{0xf11c5d68u}}, {{0x6ba65356u}}, {{0x6e2948afu}},
                             {{0x1b3fcbddu}}, {{0x9f50f269u}}, {{0xe8cb50f5u}},
                             {{0xba7d5449u}}, {{0x324745adu}}, {{0x722872d6u}},
                             {{0x5eb877b8u}}, {{0x5fffb2a2u}}, {{0x79cecb14u}}, {{0x21679149u}}};
const wd::Piece* wd_find(uint32_t id) {
    for (const auto& piece : wd::PIECES) if (piece.h == id) return &piece;
    return nullptr;
}
std::string g_cc_note;
std::string wd_label(const wd::Piece&) { return "Soft E-Girl"; }
bool contains(const std::vector<Item>& v, uint32_t id) {
    return std::any_of(v.begin(), v.end(), [=](const Item& i) { return i.h == id; });
}
bool wd_exact_same(const std::vector<Item>& a, const std::vector<Item>& b) {
    return std::is_permutation(a.begin(), a.end(), b.begin(), b.end());
}
WearSet& wd_cur() { return set; }
int body = 1;
int wd_body_sex() { return body; }
bool wd_kits_ready() { return true; }
bool su_tryon_on() { return trying; }
void su_surprise_clothes() { set = next; }
void wd_changed(const std::string& note) { g_cc_note = note; ++g_wd_gen; }
Item wd_catalog_item(uint32_t id) { return {id}; }
void logf(const char*, ...) {}
std::map<int, std::vector<uint16_t>> pools = {{0,{0,1}},{2,{2,3}},{36,{4,5}},{15,{6,7}},{38,{8,9,10}},{37,{11,12}}};
std::vector<uint16_t> su_rand_pool(int k) { return pools[k]; }
std::vector<uint32_t> wd_places(uint32_t h) { return {h == 20 ? 1u : h == 21 ? 2u : h / 10}; }
bool wd_share_place(const std::vector<uint32_t>& a, const std::vector<uint32_t>& b) {
    for (auto slot : a) if (std::find(b.begin(), b.end(), slot) != b.end()) return true;
    return false;
}

#include "vice_life_wardrobe.inc"

void compose_preview() {
    vv_wardrobe::compose();
    wd_changed("");
    g_wd_copy_gen = g_wd_gen;
}

int main() {
    using namespace vv_wardrobe;
    assert(equipped({{50},{51}}, 10) && !equipped({{50}}, 10));
    assert(!equipped({{30}}, 30) && equipped({{30},{33}}, 30));
    assert(!equipped({}, 40) && equipped({{40}}, 40) && equipped({{99}}, 99));
    next.kinds = {{0,{{10}}},{2,{{20}}}};
    compose_preview();
    assert(set.kinds[0][0].h == 10 && set.kinds[2][0].h == 21);
    assert(!retry({{50},{51},{21}}));
    pools[2] = {2};
    set = {};
    compose_preview();
    assert(set.kinds[2].empty() && set.kinds[0][0].h == 10);
    next.kinds = {{0,{{10}}},{36,{{30}}},{15,{{40}}},{38,{{60}}}};
    set = {};
    compose_preview();
    assert(retry({{99}}) && set.kinds[0][0].h == 11 && set.kinds[15][0].h == 41);
    assert(set.kinds[36][0].h == 31 && set.kinds[38][0].h == 60 && !retry({{99}}));
    set = {};
    set.kinds[0] = {{10}}; // unchanged hand pick
    compose_preview();
    assert(retry({{40}}) && set.kinds[0][0].h == 10 && set.kinds[36][0].h == 31);
    for (int test = 0; test < 8; ++test) {
        set = {};
        compose_preview();
        switch (test) {
            case 0: ++g_wd_gen; break;
            case 1: set.kinds[0][0].v = 1; break;
            case 2: ++g_doll.h; break;
            case 3: g_cc.open = false; break;
            case 4: g_cc_undo.push_back(0); break;
            case 5: trying = true; break;
            case 6: --g_wd_copy_gen; break;
            case 7: set.tattoo_off.push_back({60}); break;
        }
        assert(!retry({{99}}) && !retry({{99}}));
        g_cc.open = true;
        trying = false;
    }
    set = {};
    next.kinds = {{36,{{30}}},{37,{{70}}},{38,{{60}}}};
    compose_preview();
    assert(settling({{99}}, 1.0) && settling({{99}}, 1.3));
    assert(settling({{30},{33}}, 1.6)); // makeup arrived late
    assert(!settling({{30},{33}}, 2.2));
    assert(!unreliable(30) && unreliable(70) && unreliable(60));
    assert(retry({{30},{33}}) && set.kinds[36][0].h == 30);
    assert(set.kinds[37][0].h == 71 && set.kinds[38][0].h == 62);
    g_wd_copy_gen = g_wd_gen;
    assert(settling({{30},{33},{71},{62}}, 3.0));
    assert(settling({{30},{33},{71}}, 3.6)); // apparently complete, then lost a tattoo
    assert(!settling({{30},{33},{71}}, 4.2) && !retry({{30},{33},{71}}));
    assert(unreliable(62) && !equipped({{30},{33},{71}}, 62));
    assert(unreliable(0x36960289u) && unreliable(0xb48eb8e8u) && unreliable(0xa0f0d879u));
    set = {};
    set.kinds[37] = {{70}};
    compose_preview();
    assert(set.kinds[37][0].h == 70 && set.kinds[38][0].h == 60);
    set = {};
    next.kinds = {{36,{{30}}}};
    compose_preview();
    assert(settling({{99}}, 10));
    g_pending = 1;
    assert(dressing() && settling({{99}}, 11) && !roll.recheck);
    g_pending = 0;
    g_subj.look_in = false;
    assert(dressing() && !retry({{99}}) && set.kinds[36][0].h == 30);
    g_subj.look_in = true;
    assert(!dressing() && !confirmed[1][36].empty());
    roll.picked.clear();
    assert(Slots{}.alternate(36, 99, true) == 30);
    pools[36] = {5};
    assert(Slots{}.alternate(36, 99, true) == 31); // old success no longer allowed
    constexpr uint32_t makeup1 = 0x1b3fcbddu, makeup2 = 0x9f50f269u;
    pools[36] = {5,25,26,4};
    assert(Slots{}.alternate(36, 99, true) == 30); // session wins
    pools[36] = {5,25,26};
    assert(Slots{}.alternate(36, 99) == 31); // ordinary roll
    body = 2;
    assert(Slots{}.alternate(36, 99, true) == 31);
    body = 1;
    assert(Slots{}.alternate(36, 99, true) == makeup1);
    assert(Slots{}.alternate(36, makeup1, true) == makeup2);
    Slots blocked;
    blocked.keep(makeup1);
    assert(blocked.alternate(36, 99, true) == makeup2);
    g_wd_copy_skip.blocked = makeup2;
    assert(blocked.alternate(36, 99, true) == 31);
    g_wd_copy_skip.blocked = 61;
    missed[1].insert(makeup1);
    assert(Slots{}.alternate(36, 99, true) == makeup2);
    missed[1].erase(makeup1);
    g_wd_kits[25].items.clear();
    assert(Slots{}.alternate(36, 99, true) == makeup2);
    g_wd_kits[25].items = {makeup1};
    set = {};
    next.kinds = {{36,{{30}}}};
    compose_preview();
    assert(retry({{99}}) && set.kinds[36][0].h == makeup1);
    assert(!retry({{99}})); // no second retry for makeup
    pools[36] = {5};
    pools[31] = {13,14,15,16,27};
    for (uint32_t cut : {0xf37f3a4bu, 0xfc0bf729u, 0xe8cb50f5u}) {
        next.kinds = {{31,{{cut}}},{32,{{95}}}};
        set = {};
        compose_preview();
        assert(set.kinds[31][0].h == cut && !retry({{cut},{95}}));
        set = {};
        compose_preview();
        assert(retry({{95}}) && set.kinds[31][0].h == 81 && set.kinds[32][0].h == 95);
        set = next; // an existing hand pick must stay
        compose_preview();
        assert(!retry({{95}}) && set.kinds[31][0].h == cut);
    }
    pools[37] = {17,18};
    next.kinds = {{37,{{0x2803c610u}}}};
    compose_preview();
    assert(set.kinds[37][0].h == 72);
    g_subj.h = g_doll.h;
    assert(fitting());
    g_pending = 1; assert(!fitting()); g_pending = 0;
    g_subj.cross = true; assert(!fitting()); g_subj.cross = false;
    g_cc.open = false; assert(!fitting()); g_cc.open = true;
    g_bc_want.value = 3; assert(!fitting()); g_bc_want.value = -1;
    g_now = 8.4; assert(!fitting()); g_now = 2;
    const std::vector<Item> fit = {{99},{72}};
    assert(settling(fit, 1) && !settling(fit, 2));
    g_su_surp.on = false;
    assert(!fitting() && preserve(fit));
    assert(!preserve({{99},{72,1}}) && !preserve(fit));
    roll.held = fit; ++g_load_over_gen;
    assert(!preserve(fit));
    assert(result_note(15,15,"",true,true) == "15/15 IDs matched. Check the mirror. Undo to go back.");
    assert(result_note(13,14,"Soft E-Girl",true,true) ==
           "13/14 matched. Soft E-Girl is missing. Try again or Undo.");
    assert(result_note(12,14,"T-shirt - A very long name for a variant",true,false) ==
           "12/14 matched. 2 missing, including T-shirt. Try again.");
    assert(result_note(12,14,"",false,true) == "12/14 at last check. 2 unconfirmed. Try again or Undo.");
    assert(result_note(14,14,"",false,true).find("unconfirmed") != std::string::npos);
    assert(result_note(0,0,"",false,false) == "Couldn't check the outfit. Try again.");
    assert(result_note(1,2,"bad\nlabel",true,false) == "1/2 matched. 1 missing. Try again.");
    const std::string utf8 = std::string(22, 'A') + "\xc3\xa9long";
    assert(result_note(1,2,utf8,true,false).find(std::string(22,'A') + "...") != std::string::npos);
    g_cc_undo.assign(1, 1);
    g_cc_note = "Trying another fit";
    track_note();
    roll.settled = true;
    finish_note(13,14,{30},true);
    assert(g_cc_note == "13/14 matched. Soft E-Girl is missing. Try again or Undo.");
    finish_note(14,14,{},true);
    assert(g_cc_note.find("Soft E-Girl") != std::string::npos);
    track_note();
    g_cc_note = "New manual pick";
    finish_note(0,0,{},false);
    assert(g_cc_note == "New manual pick");
    track_note();
    ++g_wd_gen;
    finish_note(0,0,{},false);
    assert(g_cc_note == "New manual pick");
    pools[1] = {19, 20, 21};
    const uint32_t shirt = 0xdab7309au;
    next.kinds = {{1,{{shirt}}}};
    set = {};
    compose_preview();
    assert(set.kinds[1][0].h == shirt); // same shirt on a different donor
    g_src_active = g_cfg.src_model = 0xbd08a3fb1a6619e2ull;
    compose_preview();
    assert(set.kinds[1][0].h == shirt && !retry({{99}})); // unchanged manual choice
    set = {};
    compose_preview();
    assert(set.kinds[1][0].h == 102); // different shirt, not just a different print
    pools[1] = {19, 20, 22, 23};
    assert(!Slots{}.alternate(1, 102, true)); // a retry cannot reintroduce it
    pools[1] = {19, 20, 21, 22, 23, 24};
    // Reproduce the 15-ID look that matched but had invisible arms, plus
    // the other three prints verified on that donor in the live editor.
    next.kinds = {{11,{{0xc28ba9a8u}}}, {15,{{0x6deb7b70u}}}, {17,{{0x0b733d3eu}}},
                  {23,{{0x1dbc24acu}}}, {31,{{0x1b4dbfc8u}}}, {32,{{0x263707e6u}}},
                  {35,{{0xc5853363u}}}, {36,{{0x1b3fcbddu}}}, {37,{{0xf427741bu}}},
                  {38,{{0x2f55fe3eu}, {0xf6d91d40u}, {0x322d7907u}, {0xece9acbbu}, {0x3ec75579u}}}};
    for (auto top : {shirt, 0x0300020bu, 0xf11c5d68u, 0x6ba65356u}) {
        next.kinds[1] = {{top}};
        auto expected = next;
        expected.kinds[1] = {{0x6e2948afu}};
        set = {};
        compose_preview();
        assert(set.kinds == expected.kinds);
    }
    roll.picked.clear();
    Slots unavailable;
    assert(unavailable.alternate(1, shirt) == 0x6e2948afu);
    unavailable.keep(0x6e2948afu);
    assert(unavailable.alternate(1, shirt) == 102);
    g_subj.cross = true;
    assert(!sleeve_conflict(1, shirt));
    g_subj.cross = false;
    pools[1] = {19};
    next.kinds = {{1,{{shirt}}}};
    set = {};
    compose_preview();
    assert(set.kinds[1].size() == 1 && set.kinds[1][0].h == shirt); // never drop a base layer
    // All of these designs were initially present, then disappeared when
    // a second request appended a replacement after the original layers.
    g_su_surp.on = true;
    constexpr uint32_t shirt2 = 0xf0863a19u, sweat = 0x324745adu, hat = 0x838c21b1u, dye = 0x3cbfd9b5u;
    for (auto cut : {0xfbe074e4u, 0xe2fdc745u}) {
        for (auto nails : {0x4cd5987fu,0x7cacd44cu,0x9b2e340fu,0xe0d55fe8u,0x36f433dau,0xae13e7f5u}) {
            set = {};
            next.kinds = {{0,{{shirt2}}},{2,{{sweat}}},{31,{{cut}}},{32,{{dye}}},{36,{{30}}},{37,{{nails}}}};
            if (cut == 0xfbe074e4u) next.kinds[17] = {{hat}};
            compose_preview();
            std::vector<Item> worn = {{99},{shirt2},{sweat},{cut},{dye},{nails}};
            if (next.kinds.count(17)) worn.push_back({hat});
            assert(retry(worn));
            g_wd_copy_gen = g_wd_gen;
            std::vector<Item> request = {{sweat,3},{cut},{nails},{99},{dye},{shirt2,2},{31}};
            if (next.kinds.count(17)) request.push_back({hat});
            const auto before = request;
            auto changed = worn;
            changed.front().v = 8;
            order_retry(request, changed);
            assert(request == before); // another variant is already worn
            order_retry(request, worn);
            assert(wd_exact_same(request, before));
            std::vector<Item> expected = {{99},{31},{shirt2,2},{sweat,3}};
            if (next.kinds.count(17)) expected.push_back({hat});
            expected.insert(expected.end(), {{cut},{dye},{nails}});
            assert(request == expected && roll.before_repair.empty());
            request = before;
            order_retry(request, worn);
            assert(request == before); // one repair only
        }
    }
    // Recreate the late donor from the 7.62 s live sample. A camera cover
    // ending at 8 s must not release the writer before confirmation.
    g_su_surp.at = 100;
    g_su_surp.done_at = 104.26;
    g_now = 106.44;
    set = {};
    next.kinds = {{36,{{30}}}};
    compose_preview();
    assert(repair_window() && fitting());
    assert(retry({{99}}));
    g_wd_copy_gen = g_wd_gen;
    g_now = 107.62;
    const std::vector<Item> late = {{99},{31}};
    assert(fitting() && settling(late, g_now));
    g_now = 108.14;
    assert(fitting() && !settling(late, g_now) && roll.settled && roll.held == late);
    g_cc.open = false;
    assert(!fitting() && !repair_window());
    g_cc.open = true;
    ++g_wd_gen;
    assert(!fitting() && !preserve(late));
    --g_wd_gen;
    g_now = 108.36;
    assert(repair_window()); // 7.86 s donor plus another half-second check
    g_now = 108.50;
    assert(!repair_window() && fitting());
    g_now = 110.0;
    assert(!fitting() && !repair_window());
    g_su_surp.done_at = 101.0;
    g_now = 108.29;
    assert(fitting() && !repair_window());
    g_now = 108.31;
    assert(!fitting()); // 7.3 s write cap is tighter for an early donor

    // Medical Staff, 13:19:30. The black sweatshirt and stained tee
    // conflicted on this donor. Never change a retained or unavailable pair.
    pools[0] = {28,30};
    pools[2] = {29};
    next.kinds = {{0,{{stained}}},{2,{{sweatshirt}}}};
    set = {};
    compose_preview();
    assert(set.kinds == next.kinds); // other donor
    g_src_active = g_cfg.src_model = 0x8eb4dcf5d5e5a2d4ull;
    for (int k : {0,2}) {
        set = {};
        set.kinds[k] = next.kinds[k];
        compose_preview();
        assert(set.kinds == next.kinds); // one hand pick
    }
    set = {};
    pools[0] = {28,1};
    compose_preview();
    assert(set.kinds == next.kinds); // unavailable, even with a different top
    pools[0] = {28,30};
    set = {};
    g_wd_copy_skip.blocked = striped;
    compose_preview();
    assert(set.kinds == next.kinds);
    g_wd_copy_skip.blocked = 61;
    set = {};
    next.kinds[35] = {{striped - 1}}; // other selection occupies the striped top's slot
    compose_preview();
    assert(set.kinds == next.kinds);
    next.kinds.erase(35);

    // Slow level load. Read two arrives 5.33 s after write, 8.20 s total.
    g_su_surp.done_at = 102.87;
    g_now = 108.20;
    set = {};
    next.kinds[36] = {{30}};
    pools[36] = {25,26};
    compose_preview();
    assert(set.kinds[0][0].h == striped && set.kinds[2][0].h == sweatshirt);
    assert(roll.picked.count(striped) && !roll.picked.count(stained));
    const std::vector<Item> partial = {{99},{striped},{sweatshirt}};
    assert(settling(partial, 104) && !settling(partial, g_now));
    assert(fitting() && repair_window() && retry(partial));
    assert(set.kinds[36][0].h == makeup1);
    g_wd_copy_gen = g_wd_gen;
    auto full = partial;
    full.push_back({makeup1});
    g_now = 109.00;
    assert(fitting() && settling(full, g_now));
    ++g_wd_gen;
    assert(!fitting()); // a manual edit cannot extend the original 6 second wait
    --g_wd_gen;
    g_now = 109.55;
    assert(fitting() && !settling(full, g_now) && roll.held == full);
    g_now = 110;
    assert(!fitting());
    // 13:25:46, Tourist. An appended one-piece and earring displaced
    // the body chain, gel and other earring. The keeper then alternated.
    g_su_surp.at = 110;
    g_su_surp.done_at = 114;
    g_now = 115;
    g_src_active = g_cfg.src_model = 0x8cfeeb080b4bd49eull;
    pools[9] = {31};
    pools[39] = {32};
    constexpr uint32_t suit = 0x5eb877b8u, chain = 0x21679149u, gel = 0xfe41a91eu;
    constexpr uint32_t hoop1 = 0x5fffb2a2u, hoop2 = 0x6692140du, shoe = 0x3793fb46u;
    constexpr uint32_t buzz = 0x2f59d6c2u, tint = 0x1121b4aau, ink1 = 0x29220527u, ink2 = 0x8baa1011u;
    set = {};
    next.kinds = {{9,{{0xb86a3e72u}}},{15,{{shoe}}},{22,{{chain}}},{31,{{buzz}}},{32,{{tint}}},
                  {35,{{gel}}},{38,{{ink1},{ink2}}},{39,{{0xd83c8de7u},{hoop2}}}};
    // Four different one-pieces and earlobe designs oscillated on the
    // same donor. Resolve those collisions before the first write.
    constexpr uint32_t necklace = 0x79cecb14u;
    const auto tourist_fit = next;
    pools[22] = {33,34};
    for (auto outfit : {0xb86a3e72u,suit,0xec90aa99u,0xa6779a8du}) {
        for (auto ear : {0xd83c8de7u,hoop1,0xc9723bd6u,0x5a71fa8bu}) {
            next.kinds[9] = {{outfit}};
            next.kinds[39] = {{hoop2,4},{ear}};
            set = {};
            compose_preview();
            auto ideal = next;
            ideal.kinds[22] = {{necklace}};
            ideal.kinds[39] = {{hoop2,4}};
            assert(set.kinds == ideal.kinds);
            assert(roll.jewelry_skips == 1 && roll.jewelry_swaps == 1);
            assert(!roll.picked.count(ear) && !roll.picked.count(chain));
            assert(!Slots{}.alternate(22, necklace, true)); // never retry the chain
        }
    }
    g_cc_note = "checking";
    track_note();
    roll.settled = true;
    finish_note(9,9,{},true);
    assert(g_cc_note == "9/9 IDs matched. 1 swapped, 1 skipped. Check the mirror. Undo to go back.");
    next = tourist_fit;
    set = {};
    g_wd_copy_skip.blocked = necklace;
    compose_preview();
    assert(set.kinds[22].empty() && roll.jewelry_skips == 2 && !roll.jewelry_swaps);
    g_wd_copy_skip.blocked = 61;
    for (bool manual : {false,true}) {
        set = {};
        if (manual) {
            set.kinds[9] = next.kinds[9];
            set.kinds[39] = {{hoop2}};
        } else {
            set.kinds[22] = next.kinds[22];
            set.kinds[39] = {{0xd83c8de7u}};
        }
        compose_preview();
        assert(set.kinds == next.kinds && !roll.jewelry_skips && !roll.jewelry_swaps);
    }
    // No restriction on other donors. Keep exercising reordering and
    // preserving a stable partial copy if a new conflict is discovered.
    g_src_active = g_cfg.src_model = 2;
    set = {};
    compose_preview();
    assert(set.kinds == next.kinds);
    const std::vector<Item> initial = {{99},{chain},{gel},{hoop2},{buzz},{tint},{shoe},{ink1},{ink2}};
    assert(retry(initial) && set.kinds[9][0].h == suit && set.kinds[39][0].h == hoop1);
    g_wd_copy_gen = g_wd_gen;
    std::vector<Item> repaired = {{99},{gel},{chain},{hoop2,4},{ink2},{buzz},{tint},{shoe},{ink1},{suit},{hoop1,3}};
    const auto original = repaired;
    order_retry(repaired, initial);
    const std::vector<Item> wanted = {{99},{ink1},{ink2},{suit},{shoe},{chain},{buzz},{tint},{gel},{hoop1,3},{hoop2,4}};
    assert(repaired == wanted && wd_exact_same(original, repaired));
    const std::vector<Item> seven = {{99},{ink1},{ink2},{shoe},{suit},{hoop1},{buzz},{tint}};
    assert(settling(seven, 116) && !settling(seven, 116.6));
    assert(roll.held == seven && roll.absent.size() == 3 && !optional_misses({suit,gel}));
    assert(!optional_misses({buzz}) && optional_misses({chain,gel,hoop2}));
    roll.orderable.erase(hoop2);
    assert(!optional_misses({hoop2})); // hand pick
    g_su_surp.on = false;
    assert(preserve(seven));
    ++g_wd_gen;
    assert(!preserve(seven));
    g_su_surp.on = true;
    set = {};
    next.kinds = {{0,{{10}}}};
    compose_preview();
    // A complete expanded group moves as one, retaining component order
    // and exact state. Partial and duplicate groups stay put.
    for (auto v : std::vector<std::vector<Item>>{{{51,3},{50,2},{99}},{{50},{99}},{{50},{51},{51,1},{99}}}) {
        roll.before_repair = initial;
        const auto old = v;
        order_retry(v, initial);
        const std::vector<Item> moved = {{99},{51,3},{50,2}};
        assert(v == (old.size() == 3 ? moved : old));
    }
    set = {};
    set.kinds[35] = {{51}};
    next.kinds[35] = {{51}};
    compose_preview();
    roll.before_repair = initial;
    std::vector<Item> shared = {{50},{51},{99}};
    const auto same = shared;
    order_retry(shared, initial);
    assert(shared == same); // the kit shares a retained item
    std::puts("PASS: kits, collisions, readback, retry budget, manual/stale preview, writer ordering, prior successes, haircuts, dyes, nails, ownership, result notes, sleeves, retry layer order, shared deadline, makeup fallback, braided cornrows, sweatshirt pair, late makeup repair, multi-earring repair, partial keeper, expanded kits, tourist jewelry preflight");
}
