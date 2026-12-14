#pragma once
#include <cstdio>

namespace visor {

// ViceHook 0.9.0: a fitted preset can appear as several installed parts one
// frame later. Sample once on the next script tick, never from a menu callback.
// Item slot and paint RGB signatures: Kerosene fa6cc9a, vehmods.cpp (MIT).
struct PaintReport {
    Ped owner{};
    Vehicle car{};
    uint64_t model = 0;
    uint32_t request = 0, style = 0;
    bool complete = false, washed = false;

    static uint64_t model_key(Vehicle car) {
        constexpr uint64_t get_model = 0x6DEF2C9A2589560Cull;
        // The generated Hash wrapper truncates the model's 64-bit key.
        return nativeExists(get_model) ? vh::invoke<uint64_t>(get_model, car) : 0;
    }

    void inspect(Ped player) {
        if (!request) return;
        const auto id = request;
        request = 0;
        char line[256]{};
        auto unavailable = [&](const char* why) {
            std::snprintf(line, sizeof(line), "Vice Visor / paint %u / inspection unavailable / %s", id, why);
            logLine(line);
        };
        if (!player.valid() || owner != player || !car.valid() || car == player ||
            !(ENTITY::DOES_ENTITY_EXIST(car) & 0xff) || !(ENTITY::IS_ENTITY_A_VEHICLE(car) & 0xff) ||
            !model || model_key(car) != model)
            return unavailable("player, vehicle or model changed");

        constexpr uint64_t slot_of = 0xAC7E989CA0303B7Aull, paint_rgb = 0xCC9674C536710C5Cull;
        if (!nativeExists(slot_of)) return unavailable("item slot lookup unsupported");
        uint32_t parts[512]{};
        const int count = getVehicleParts(car, parts, 512);
        if (count <= 0 || count > 512) return unavailable("no readable installed parts");

        // Keep script work bounded even on a heavily modified vehicle. An
        // unreported slot or an incomplete sample makes no claim about color.
        constexpr uint32_t slots[] = {
            0xFDB508CB, 0x96853611, 0x5A3D8325, 0xE2A9482F, 0xCA4430C4, // direct paint 1-5
            0x6111A819, 0x0EE0D415, 0xAF7C31EC, 0x6B7CD98D, 0xFCC27E2B, // premixes 1-5
            0x805D8F10, 0x46268FEE // livery / wrap, second layer
        };
        constexpr unsigned nslots = sizeof(slots) / sizeof(*slots);
        uint32_t found[nslots]{};
        const int checked = count > 128 ? 128 : count;
        for (int i = 0; i < checked; ++i) {
            const auto item = parts[i];
            if (!item || item == UINT32_MAX) continue;
            const auto slot = vh::invoke<uint32_t>(slot_of, item);
            for (unsigned j = 0; j < nslots; ++j) {
                if (slot != slots[j]) continue;
                // Duplicate components have no known render priority.
                if (found[j] && found[j] != item) found[j] = UINT32_MAX;
                else found[j] = item;
                break;
            }
        }
        char values[nslots][40]{};
        const bool rgb = nativeExists(paint_rgb) != 0;
        for (unsigned j = 0; j < nslots; ++j) {
            const auto item = found[j];
            auto& text = values[j];
            if (!item || item == UINT32_MAX) {
                std::snprintf(text, sizeof(text), "%s", item ? "multiple" : "unreported");
                continue;
            }
            if (j < 5 && rgb) {
                alignas(16) int32_t r[4]{-1}, g[4]{-1}, b[4]{-1};
                if (vh::invoke<bool>(paint_rgb, item, r, g, b) &&
                    r[0] >= 0 && r[0] <= 255 && g[0] >= 0 && g[0] <= 255 && b[0] >= 0 && b[0] <= 255) {
                    std::snprintf(text, sizeof(text), "%08X RGB(%d,%d,%d)", item, r[0], g[0], b[0]);
                    continue;
                }
            }
            std::snprintf(text, sizeof(text), "%08X%s", item, j < 5 ? " RGB unavailable" : "");
        }
        std::snprintf(line, sizeof(line),
            "Vice Visor / paint %u / model %016llX / style %08X / fit %s / wash %s / checked %d of %d parts%s",
            id, static_cast<unsigned long long>(model), style, complete ? "accepted" : "partial",
            washed ? "sent" : "skipped", checked, count, count > checked ? " (partial sample)" : "");
        logLine(line);
        std::snprintf(line, sizeof(line),
            "Vice Visor / paint %u / primary %s / secondary %s / third %s / fourth %s / fifth %s",
            id, values[0], values[1], values[2], values[3], values[4]);
        logLine(line);
        std::snprintf(line, sizeof(line),
            "Vice Visor / paint %u / premixes 1-5: %s, %s, %s, %s, %s / livery %s%s / layer 2 %s",
            id, values[5], values[6], values[7], values[8], values[9], values[10],
            found[10] == 0xD129E425 ? " (Twin Stripe)" : "", values[11]);
        logLine(line);
    }
};
} // namespace visor
