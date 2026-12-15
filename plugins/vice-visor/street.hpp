#pragma once
#include "paint.hpp"

namespace visor {

// Only called for a freshly spawned Garage bike on the ViceHook script thread.
// Kerosene fa6cc9a (MIT), data/vehicle_{model_parts,parts}.txt and vehshop.cpp.
// Manchez, Carbon RS, FCR and Lectro list these road components. Sanchez
// and Enduro lack the road pair. Road fitment is experimental.
struct StreetTires {
    static constexpr uint32_t flag = 1u << 26;
    static constexpr uint64_t manchez = 0x502184DCCEADEC47ull;
    static constexpr uint64_t sanchez = 0x10D323D555AC74DBull;
    static constexpr uint64_t enduro = 0xC63881012176A9D4ull;
    static constexpr uint32_t dirt = 0x9FDFDD32, road = 0x33BC8B03, tread = 0x4F358237;
    static constexpr uint32_t offroad1 = 0x14D06071, offroad2 = 0xA70104D4;
    static constexpr uint32_t preset47 = 0xDEF5D9C1, preset49 = 0x37E6CF97;
    static constexpr uint32_t offroad_slot = 0x85BE39BE;
    static constexpr uint32_t tread_slot = 0x892F1B11;
    static constexpr uint64_t slot_of = 0xAC7E989CA0303B7Aull;

    static const char* model_name(uint64_t model) {
        switch (model) {
        case manchez: return "Manchez";
        case sanchez: return "Sanchez";
        case enduro: return "Enduro";
        default: return nullptr;
        }
    }
    static bool supports(uint64_t model) { return model_name(model) != nullptr; }

    // Don't remove a wheel or touch wheel placement, grip, dimensions or
    // presets. ViceHook replaces an item in its own slot. Record only the
    // original components so that an incomplete swap can be undone.
    struct Parts { uint32_t tire = 0, pattern = 0; };
    struct Fit {
        Vehicle bike{};
        uint64_t model = 0, due = 0;
        uint32_t request = 0, tire_slot = 0;
        Parts stock{};

        bool report(const char* result) const {
            char line[208]{};
            const auto* name = model_name(model);
            std::snprintf(line, sizeof(line),
                "Vice Visor / street tires %u / %s / slot %08X / original %08X %08X / %s",
                request, name ? name : "Unknown", tire_slot, stock.tire, stock.pattern, result);
            logLine(line);
            return false;
        }

        bool slots_match() {
            if (!nativeExists(slot_of)) return false;
            const auto slot = vh::invoke<uint32_t>(slot_of, dirt);
            if (tire_slot && slot != tire_slot) return false;
            tire_slot = slot;
            return tire_slot && tire_slot != UINT32_MAX && tire_slot != dirt &&
                   tire_slot != road && tire_slot != tread_slot &&
                   vh::invoke<uint32_t>(slot_of, road) == tire_slot &&
                   vh::invoke<uint32_t>(slot_of, tread) == tread_slot;
        }

        bool parse(Parts& out, const uint32_t* ids, int n) const {
            if (n <= 0 || n > 512 || !nativeExists(slot_of)) return false;
            for (int i = 0; i < n; ++i) {
                if (!ids[i] || ids[i] == UINT32_MAX) continue;
                const auto slot = vh::invoke<uint32_t>(slot_of, ids[i]);
                if (slot != tire_slot && slot != tread_slot) continue;
                auto& item = slot == tire_slot ? out.tire : out.pattern;
                if (item && item != ids[i]) return false;
                item = ids[i];
            }
            return true;
        }

        bool read(Parts& out) const {
            uint32_t ids[512]{};
            const auto n = getVehicleParts(bike, ids, 512);
            return parse(out, ids, n);
        }

        bool known_original() const {
            if (stock.tire == dirt || stock.tire == road) return true;
            // Fresh spawns can use generic Offroad 1/2 with a preset in
            // the tread slot. Keep the exact pairs logged by ViceHook on
            // Manchez and Sanchez. Enduro also lists Offroad 2 + Preset 49.
            if (tire_slot != offroad_slot) return false;
            if (stock.tire == offroad1) return model == sanchez && stock.pattern == preset47;
            if (stock.tire != offroad2) return false;
            return (model == manchez && (stock.pattern == preset47 || stock.pattern == preset49)) ||
                   (model == enduro && stock.pattern == preset49);
        }

        bool start() {
            if (!slots_match()) return report("skipped, incompatible slots");
            if (!read(stock) || !known_original())
                return report("skipped, unknown original tires");
            if (stock.tire != road && !addVehiclePart(bike, road)) return report("tire rejected");
            due = GetTickCount64() + 400;
            if (stock.pattern != tread && !addVehiclePart(bike, tread)) {
                if (stock.tire != road && !addVehiclePart(bike, stock.tire))
                    return report("tread rejected, original tire rejected");
                return report("tread rejected, checking original tire");
            }
            return true;
        }

        void check() {
            if (!(ENTITY::DOES_ENTITY_EXIST(bike) & 0xff) || !(ENTITY::IS_ENTITY_A_VEHICLE(bike) & 0xff) ||
                PaintReport::model_key(bike) != model) {
                report("skipped, bike changed");
                return;
            }
            // Recheck the saved parts before a delayed rollback. A changed
            // slot lookup must not turn an unrelated item into a tire.
            if (!slots_match() || vh::invoke<uint32_t>(slot_of, stock.tire) != tire_slot ||
                (stock.pattern && vh::invoke<uint32_t>(slot_of, stock.pattern) != tread_slot)) {
                report("skipped, original slots changed");
                return;
            }
            Parts now{};
            if (!read(now)) {
                report("readback unavailable");
                return;
            }
            if (now.tire == road && now.pattern == tread) {
                report("road tire and tread reported, check both wheels visually");
                return;
            }
            // Never overwrite a different part the player put on later.
            bool ok = true;
            if (stock.tire != now.tire && (now.tire == road || !now.tire))
                ok = addVehiclePart(bike, stock.tire) != 0;
            if (stock.pattern != now.pattern && (now.pattern == tread || !now.pattern)) {
                const bool restored = stock.pattern ? addVehiclePart(bike, stock.pattern) != 0
                                                    : removeVehiclePart(bike, tread) != 0;
                ok = ok && restored;
            }
            report(ok ? "incomplete, original parts kept or requested" : "incomplete, rollback rejected");
        }
    };

    static bool installed(Vehicle bike, const uint32_t* ids, int count) {
        // No slot queries on ordinary vehicles. A duplicate tire or tread
        // has unknown render priority, so don't save such a fitment.
        for (int i = 0; i < count; ++i) {
            if (ids[i] != road) continue;
            Fit scan{};
            Parts found{};
            return supports(PaintReport::model_key(bike)) && scan.slots_match() &&
                   scan.parse(found, ids, count) && found.tire == road && found.pattern == tread;
        }
        return false;
    }

    bool fit(Vehicle bike, uint64_t model, uint32_t request) {
        if (!supports(model)) return false;
        for (const auto& f : pending) if (f.due && f.bike == bike) return false;
        for (auto& f : pending) {
            if (f.due) continue;
            f = {};
            f.bike = bike;
            f.model = model;
            f.request = request;
            return f.start();
        }
        return false;
    }

    // Independent readback for multiple Dream Garage bays, no sleeping on
    // the script thread and no part scans after the one scheduled check.
    void tick() {
        for (auto& f : pending) {
            if (!f.due || GetTickCount64() < f.due) continue;
            f.check();
            f = {};
        }
    }

private:
    Fit pending[4]{};
};

} // namespace visor
