#pragma once

// Include after spawn.hpp. ViceHook 0.9.0 declares Hash as uint32_t in
// natives.h. The streaming calls need the entire 64-bit catalog key.
constexpr uint64_t animal_keys[] = {
    0xD824844D21A18524ull, // American alligator
    0x4F1EA219DAA1FD01ull, // American crocodile
    0x09DF2A8FEA549FC7ull, // Nile monitor
    0x60B6B703517AE350ull, // Spectacled caiman
    0xE7F7F58DC54686D9ull, // Bengal tiger
    0xC6E7E49266B1EE9Full, // Black panther
    0xFC68E808B510F820ull, // Florida bobcat
    0x26417F50D0746FE7ull, // Florida panther
    0x77DC3510037DCE9Bull, // American black bear
    0xDF44DF5198CAF527ull, // Coyote
    0x2FFE1F58C74E6F91ull, // Polar bear
    0x63CD79FA8E9A2350ull, // Wild boar
    0xF5D268E5D381D898ull, // Burmese python
    0x2B85548FF876EBACull, // Eastern coral snake
    0xDA416CD962204047ull, // Eastern diamondback
    0x00B008B15630F9F8ull, // Florida cottonmouth
};

struct StreamReport {
    uint64_t key = 0;
    bool wildlife = false;
    bool loaded = false;
    bool ped = false;
    unsigned elapsed_ms = 0;
};

int create_streamed(const Request& r, Ped p, Entity* out, PedVisibility* check, StreamReport& report) {
    report = {};
    report.key = r.value;
    if (r.op != 2) return create(r, p, out, check);
    // Older menus and favorites send the male variant. It has no usable
    // actor on this story build. Select the female before making any request.
    if (r.value == 0xA10C2CC40A899475ull) report.key = 0x2FFE1F58C74E6F91ull;
    for (const auto key : animal_keys) {
        if (key == report.key) { report.wildlife = true; break; }
    }
    if (!report.wildlife) return create(r, p, out, check);
    if (r.reserved || r.flags >= 16 || (r.flags & 3) == 3 || (r.flags & 12) == 12) return 5;
    if (!p.valid() || local_player() != p) return 7;
    if (!PED::IS_PED_ON_FOOT(p)) return 4;

    constexpr uint64_t is_ped = 0x292E82253C0F6216ull;
    constexpr uint64_t request_model = 0x9DB903CF05D701C5ull;
    constexpr uint64_t has_loaded = 0x622A2E49ED7C4747ull;
    constexpr uint64_t release_model = 0xD742B065B5269106ull;
    const auto started = GetTickCount64();
    const auto key = report.key;
    int result = 17;
    for (unsigned attempt = 0; attempt <= 80; ++attempt) {
        report.elapsed_ms = static_cast<unsigned>(GetTickCount64() - started);
        if (attempt && local_player() != p) { result = 7; break; }
        if (attempt && !PED::IS_PED_ON_FOOT(p)) { result = 4; break; }
        vh::invoke<void>(request_model, key, FALSE);
        report.loaded = vh::invoke<bool>(has_loaded, key);
        if (report.loaded || report.elapsed_ms >= 4000 || attempt == 80) {
            report.ped = vh::invoke<bool>(is_ped, key);
            if (!report.ped) result = 16;
            else if (report.loaded) {
                auto selected = r;
                selected.value = key;
                // Recompute placement only after loading. A timed-out creation
                // may complete later, so never try another creation here.
                result = create(selected, p, out, check);
            }
            break;
        }
        scriptWait(50);
    }
    vh::invoke<void>(release_model, key);
    return result;
}
