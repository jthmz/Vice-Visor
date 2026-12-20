#pragma once

// Offline story script only. Type names and immediate/persistent flag meanings
// checked against Kerosene's 1.0.2.1 weather notes:
// https://kerosene.gg/research/world/weather/
// https://kerosene.gg/research/database/weather/
namespace visor {
class StoryWeather {
public:
    // The runner's weather thread owns the rain fix and detects story scenes.
    // 255 queries only. 5..7 renew a short lease. Zero returns it immediately.
    using Bridge = uint32_t (*)(uint32_t);

    void bind(Bridge fn) {
        bridge_ = fn;
        if (bridge_) bridge_(255);
    }

    int apply(uint64_t choice, Ped player) {
        if (choice > 7) return 5;
        if (!available()) return 5;
        const auto scope = bridge_ ? bridge_(255) : 0u;
        if (!choice) {
            release(scope != 2 && (!bridge_ || scope != 0));
            return 1;
        }
        if (scope == 2) return 71;
        if (bridge_ && !scope) return 5;
        if (choice == 7 && (!bridge_ || !storm_available())) return 5;
        const Hash wanted = types[choice - 1];
        const auto before = MISC::GET_NEXT_WEATHER_TYPE_HASH_NAME();
        const auto saved = active_ && before == selected_ ? original_ : before;
        // now + nonpersistent is only a seek within the current cycle. It
        // can silently skip the requested storm. Use the immediate path,
        // switch clouds in the same update, and never freeze the story.
        MISC::SET_WEATHER_TYPE(wanted, TRUE, TRUE, FALSE, 0.0f, 2, FALSE);
        const auto prev = MISC::GET_PREV_WEATHER_TYPE_HASH_NAME();
        const auto next = MISC::GET_NEXT_WEATHER_TYPE_HASH_NAME();
        if (prev != wanted || next != wanted) {
            trace("unconfirmed", choice, wanted, prev, next);
            // Partial readback can belong to a mission transition. Do not
            // overwrite it or leave our extra effects attached to its sky.
            if (active_ && (prev != selected_ || next != selected_)) {
                clear_effects();
            }
            return 72;
        }

        if (choice != 7) restore_wind();
        original_ = saved;
        selected_ = wanted;
        owner_ = player;
        active_ = static_cast<uint32_t>(choice);
        const auto now = GetTickCount64();
        check_ = now + 300;
        verify_ = now + 600;
        followup_ = 2;
        if (bridge_) bridge_(active_ >= 5 ? active_ : 0);
        if (active_ == 7 && !wind_) {
            MISC::SET_WIND_SPEED(12.f);
            wind_ = true;
            bolt_clock_ = static_cast<uint32_t>(MISC::GET_GAME_TIMER());
            delay_ = 2300;
        }
        trace("sky accepted", choice, wanted, prev, next);
        return 1;
    }

    void tick(Ped player) {
        if (!active_) return;
        // No native calls during a missing-player/loading tick. A stopped
        // plugin also loses the temporary precipitation lease automatically.
        if (!player.valid()) {
            if (bridge_) bridge_(0);
            owner_ = {};
            return;
        }
        const auto now = GetTickCount64();
        if (now < check_ && player == owner_) return;
        check_ = now + 300;
        const auto scope = bridge_ ? bridge_(255) : 0u;
        if (scope == 2 || (bridge_ && !scope) || player != owner_) {
            release(scope != 2 && (!bridge_ || scope != 0));
            return;
        }
        const auto prev = MISC::GET_PREV_WEATHER_TYPE_HASH_NAME();
        const auto next = MISC::GET_NEXT_WEATHER_TYPE_HASH_NAME();
        if (prev != selected_ || next != selected_) {
            // Another script took the sky. Do not fight it or clear its choice.
            trace("story took over", active_, selected_, prev, next);
            clear_effects();
            return;
        }
        if (followup_ && now >= verify_) {
            trace("follow-up", active_, selected_, prev, next);
            verify_ = now + 1400;
            --followup_;
        }
        if (active_ >= 5 && bridge_) bridge_(active_);
        if (!wind_) return;
        // Use the game clock so a pause never queues a burst. Only give
        // full-screen flashes in a visible gameplay view, never on a timer
        // thread or inside a cutscene. Each interval can produce one bolt.
        const auto clock = static_cast<uint32_t>(MISC::GET_GAME_TIMER());
        const auto dt = clock - bolt_clock_;
        if (dt > 0x7fffffffu) { bolt_clock_ = clock; return; }
        if (dt >= delay_ && (CAM::IS_GAMEPLAY_CAM_RENDERING() & 0xff) &&
            (CAM::IS_SCREEN_FADED_IN() & 0xff)) {
            MISC::FORCE_LIGHTNING_FLASH();
            bolt_clock_ = clock;
            delay_ = 9000 + (clock % 6001);
            logLine("Vice Visor / Max thunderstorm / lightning requested");
        }
    }

private:
    // Joaat names in menu order: sunny, am_clear, am_mixed, fog,
    // am_heavyrain, am_thunder_storm. Max uses the same verified storm sky.
    static constexpr Hash types[] = {
        0x614A1F91u, 0xCF3A0F21u, 0xE606165Bu, 0xD61BDE01u,
        0xC989B7CAu, 0xFA4D667Fu, 0xFA4D667Fu,
    };
    static bool available() {
        return nativeExists(0x01F6A4A5A6E8B0E5ull) && nativeExists(0xECE1B51627A201A3ull) &&
               nativeExists(0x4358CD16B414BD51ull) && nativeExists(0x09D5557CAEFDE2C9ull);
    }
    static bool storm_available() {
        return nativeExists(0x23FB56602FF3D27Dull) && nativeExists(0xAEF05F7FC9624A4Dull) &&
               nativeExists(0x582C0998B0981713ull) && nativeExists(0xB7CB1BED799F158Eull) &&
               nativeExists(0x0430B50DC8065BD9ull);
    }
    static void trace(const char* phase, uint64_t choice, Hash target, Hash prev, Hash next) {
        const float rain = nativeExists(0x3ECFDDB46CE4A0B3ull) ? MISC::GET_RAIN_LEVEL() : -1.f;
        char line[160]{};
        std::snprintf(line, sizeof(line),
            "Vice Visor / Weather / %s choice=%u target=%08X previous=%08X next=%08X rain=%.3f",
            phase, static_cast<unsigned>(choice), target, prev, next, rain);
        logLine(line);
    }
    static void cycle(Hash sky) {
        MISC::SET_WEATHER_TYPE(sky, TRUE, FALSE, FALSE, 0.f, 0, FALSE);
    }
    void restore_wind() {
        if (wind_) MISC::SET_WIND_SPEED(-1.f);
        wind_ = false;
    }
    void clear_effects() {
        if (bridge_) bridge_(0);
        restore_wind();
        active_ = 0;
        owner_ = {};
    }
    void release(bool restore) {
        const bool ours = active_ && MISC::GET_NEXT_WEATHER_TYPE_HASH_NAME() == selected_ &&
                          MISC::GET_PREV_WEATHER_TYPE_HASH_NAME() == selected_;
        if (ours) {
            MISC::CLEAR_WEATHER_TYPE_PERSIST();
            if (restore && original_ && original_ != selected_) cycle(original_);
        }
        clear_effects();
    }

    Bridge bridge_ = nullptr;
    Ped owner_{};
    Hash original_ = 0, selected_ = 0;
    uint32_t active_ = 0, followup_ = 0, bolt_clock_ = 0, delay_ = 0;
    uint64_t check_ = 0, verify_ = 0;
    bool wind_ = false;
};
} // namespace visor
