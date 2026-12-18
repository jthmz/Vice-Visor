#pragma once

// Included inside jason. Clothing IDs and MetaPed tags from VISE 0.5.2
// wardrobe_catalog_data.hpp and wardrobe_logic.hpp (MIT, (c) 2026 letilav0).
// Catalog derived from ACDevkit/Kerosene (MIT, (c) 2026 ACDevkit and contributors).
constexpr uint64_t remove_tag = 0xE046A2B252AF148Full;

// Match by ID, independent of menu order and translated category labels.
enum class Layer { unknown, shirt, jacket, legs, shoes, hat, eyewear, chain, watch, gloves };
constexpr Layer layer_for(uint32_t id) {
    switch (id) {
    case 0xAFEC22C6: case 0x0CDBDA20: case 0xBAD1B72D: case 0x18A076CA:
    case 0x4CE70E1D: case 0xE634DC46: case 0x27B29C32: case 0xD8F19181:
    case 0x68012ED4: return Layer::shirt;
    case 0xEEDF1EE6: case 0xB8D6C42A: case 0x66593843: return Layer::jacket;
    case 0xA4CF18E7: case 0x4F1FD997: case 0xB2C8256D: case 0x51E161AB:
    case 0x553B6450: case 0x97EF550E: case 0x239BE3CC: case 0xFE95E8C4:
    case 0x7DCFB6C3: case 0xEB346EDF: case 0x0D7BED20: case 0xB3D7869D: return Layer::legs;
    case 0xED1C2082: case 0x60C5BBF0: case 0x44F20695: case 0xCAA4B869:
    case 0x35C9B1DC: case 0x7D943A92: case 0xC906E1C8: case 0xA8E2CC61:
    case 0xD7E126AF: case 0xAA3D323F: case 0x24D56FEC: case 0x83707EFF: return Layer::shoes;
    case 0xA9AE6F62: case 0xD44B50EE: case 0xA0EE4A34: case 0x2D127B47:
    case 0x1321EB02: return Layer::hat;
    case 0x7386601B: case 0x3E2AB6EF: case 0xA9EECB28: return Layer::eyewear;
    case 0x7394658E: case 0xB17D49FB: return Layer::chain;
    case 0x55C9D860: return Layer::watch;
    case 0xD63D6549: return Layer::gloves;
    default: return Layer::unknown;
    }
}
static_assert([] {
    for (const auto& piece : items) if (layer_for(piece.id) == Layer::unknown) return false;
    return true;
}(), "Classify each new Jason garment before enabling it");

// Only the disposable copy, before inserting the replacement. An absent tag
// is normal. Never clear the base body, full outfits, armor or generic extras.
inline void clear_conflicts(uint32_t working, uint32_t piece_id) {
    if ((working & 0xffffu) == 0xffffu) return;
    const auto drop = [working](uint32_t base, uint32_t alt, uint32_t proxy) {
        const uint32_t tags[] = {base, alt, proxy};
        for (auto tag : tags) (void)vh::invoke<bool>(remove_tag, working, tag);
    };
    switch (layer_for(piece_id)) {
    case Layer::shirt:
        drop(0xB7174333, 0x2530336D, 0x1D36A415); // tees
        drop(0x3F50F104, 0xCDC8E407, 0xC18815D6); // tanks
        drop(0x1B3E549C, 0xD0C4E8D3, 0xC4F25EB5); // shirts
        drop(0x690FFEE0, 0x2CAA4535, 0x332E92D8); // sweatshirts
        drop(0x70D4BE6A, 0x0818A780, 0x7C3C43E7); // hoodies
        drop(0x485EE834, 0x52B16A2E, 0x995B4F19); // vests
        drop(0xAC641C9A, 0x69BE105F, 0x58FED40C); // gilets
        // Reveal a new shirt. Choosing a jacket preserves the shirt underneath.
        [[fallthrough]];
    case Layer::jacket:
        drop(0xB82D0DBA, 0xAD664D61, 0x53D302D9); // jackets
        drop(0xE06D30CE, 0xECE2D351, 0x9DEBFCC2); // coats
        break;
    case Layer::legs:
        drop(0x1D4C528A, 0xC9A23663, 0xAED56539); // pants
        drop(0x917311A8, 0x49C12CE0, 0xF5D208E9); // shorts
        break;
    case Layer::shoes:
        drop(0xD7C6BADD, 0xC694E875, 0xF861E7CA); // shoes
        drop(0x777EC6EF, 0x2393DFC8, 0xABDEF141); // boots
        break;
    case Layer::hat: drop(0x9925C067, 0x1D79B81C, 0xF9C3EB12); break;
    case Layer::eyewear:
        drop(0xD49A5421, 0xBE054C73, 0x1C1DD8CE); // shades
        drop(0x7A4CDFC3, 0xBD36AE49, 0x3599A872); // goggles
        break;
    case Layer::chain:
        drop(0x284F1925, 0xC9789984, 0x357638EA); // necklaces
        drop(0x5FC29285, 0xFE75E818, 0xE55253E8); // neckwear
        break;
    case Layer::watch: drop(0x7FE84E9E, 0xFA35111F, 0x5B72184A); break;
    case Layer::gloves: drop(0xEABE0032, 0xBF41715D, 0x8947A41C); break;
    case Layer::unknown: break;
    }
}
