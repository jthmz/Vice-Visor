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
    0xE69175F200B551C1ull, // American shorthair
    0x4CEF56F74A60D46Aull, // Chihuahua
    0xC968E5447A26CB76ull, // French bulldog
    0xEB46F3055CFCD3B6ull, // Maltese
    0x11407CE84A6C4684ull, // Eastern cottontail
    0xB2C77AE94D15791Cull, // Nine-banded armadillo
    0xFB70E5F41A8EB361ull, // Northern raccoon
    0x8C685EA75A1C78D2ull, // Virginia opossum
    0xD4B6BD5542F359A2ull, // Leghorn chicken
    0xF85DA27F7CF047AEull, // Pekin duck
    0x19C29F14560B5178ull, // Canada goose
    0xF54FE917BD4C3602ull, // American flamingo
    0xF5AFAB9D3DC3D199ull, // Green iguana
    0xC24CB5299FDF7046ull, // White-headed capuchin
    0xCAFD90900985BFF8ull, // Alpine goat
    0x7527005B005C813Eull, // White-tailed deer
};

// Older Midnight previews used model names present in the source catalog
// that do not resolve to actors in the supported story build.
constexpr uint64_t wildlife_key(uint64_t key) {
    switch (key) {
        case 0xA10C2CC40A899475ull: return animal_keys[10]; // polar bear
        case 0x4E96EEC008E84A97ull: return animal_keys[16]; // domestic cat
        case 0x5FA031C389DF74ADull: return animal_keys[19]; // dachshund
        case 0x00DA84A590E30D7Cull: return animal_keys[30]; // Alpine goat
        default: return key;
    }
}

struct StreamReport {
    uint64_t key = 0;
    bool wildlife = false;
    bool loaded = false;
    bool ped = false;
    unsigned elapsed_ms = 0;

    // One step of the same bounded model request for singles and storms.
    // A zero result leaves the model pending. Release once after the
    // creation attempt, failure or cancellation, including mid-load stops.
    int step(uint64_t start, unsigned attempt) {
        elapsed_ms = static_cast<unsigned>(GetTickCount64() - start);
        vh::invoke<void>(0x9DB903CF05D701C5ull, key, FALSE);
        loaded = vh::invoke<bool>(0x622A2E49ED7C4747ull, key);
        if (!loaded && elapsed_ms < 4000 && attempt < 80) return 0;
        ped = vh::invoke<bool>(0x292E82253C0F6216ull, key);
        return !ped ? 16 : loaded ? 1 : 17;
    }
    void release() const { vh::invoke<void>(0xD742B065B5269106ull, key); }
};

template <class Spawn>
int load_animal(Ped p, StreamReport& report, Spawn spawn) {
    if (!p.valid() || local_player() != p) return 7;
    if (!(PED::IS_PED_ON_FOOT(p) & 0xff)) return 4;
    const auto started = GetTickCount64();
    int result = 17;
    for (unsigned attempt = 0; attempt <= 80; ++attempt) {
        if (attempt && local_player() != p) { result = 7; break; }
        if (attempt && !(PED::IS_PED_ON_FOOT(p) & 0xff)) { result = 4; break; }
        result = report.step(started, attempt);
        if (result) {
            if (result == 1) result = spawn();
            break;
        }
        scriptWait(50);
    }
    report.release();
    return result;
}

int create_streamed(const Request& r, Ped p, Entity* out, PedVisibility* check, StreamReport& report) {
    report = {};
    report.key = r.value;
    if (r.op != 2) return create(r, p, out, check);
    report.key = wildlife_key(r.value);
    for (const auto key : animal_keys) {
        if (key == report.key) { report.wildlife = true; break; }
    }
    if (!report.wildlife) return create(r, p, out, check);
    if (r.reserved || r.flags >= 16 || (r.flags & 3) == 3 || (r.flags & 12) == 12) return 5;
    return load_animal(p, report, [&] {
        auto selected = r;
        selected.value = report.key;
        return create(selected, p, out, check);
    });
}
