#pragma once

namespace visor {
// Photo lighting only. VISE v0.5.2 documents a null
// script-handler crash in PAUSE_CLOCK on 1.0.2.1 (v0.3.2 release notes).
// Never set the global pause flag or change the clock rate. If this script
// stops ticking, normal time simply continues from the last displayed time.
class PhotoClock {
    // VISE v0.5.2 sdk/include/vise_natives.hpp and
    // docs/re-deep/weather-time-water-1.0.2.1.md, clock table. ViceHook
    // 0.9.0 labels this zero-argument BOOL as an inferred camera native.
    static constexpr uint64_t paused_key = 0xE140157F368C1995ull;
    static constexpr uint64_t duration_ms = 10 * 60 * 1000;
    static constexpr uint64_t interval_ms = 200;
    enum Status : int {
        Accepted = 1, Unavailable = 2, Invalid = 5, Scene = 71,
        Running = 91, Held = 92, External = 93, Unconfirmed = 94
    };

    StoryWeather::Bridge scope_ = nullptr;
    Ped owner_{}, checking_{};
    int target_ = 0, rate_ = 0;
    uint64_t start_ = 0, last_ = 0;

    static bool available() {
        constexpr uint64_t keys[] = {
            paused_key, 0x04D21127C5AD3A60ull, // SET_CLOCK_TIME, no skip event
            0x3D4E6E6637D30DF7ull, 0x47DC2440B1E9DDCEull, 0x9D4A0F7F49EFE541ull,
            0x9AFE13AD1B3472EDull, // milliseconds per game minute
            0x6471F11FF69D8A77ull, 0x6F9A64F38E2B40A7ull, 0xAD6886E212DF34E0ull,
            0xB7CB1BED799F158Eull, 0x0430B50DC8065BD9ull, 0x5729033625EDA6F2ull
        };
        for (auto key : keys) if (!nativeExists(key)) return false;
        return true;
    }
    static bool paused() { return (vh::invoke<int>(paused_key) & 0xff) != 0; }
    int guard(Ped player) const {
        if (!scope_ || !available()) return Unavailable;
        // 255 only queries. Free roam includes Rain Fix explicitly off (3).
        const auto state = scope_(255);
        if (!state) return Unavailable;
        if ((state != 1 && state != 3) || !player.valid() ||
            (DLC::GET_IS_LOADING_SCREEN_ACTIVE() & 0xff) ||
            (STREAMING::IS_PLAYER_SWITCH_IN_PROGRESS() & 0xff) ||
            (AUDIO::_0x5729033625EDA6F2() & 0xff) ||
            !(CAM::IS_GAMEPLAY_CAM_RENDERING() & 0xff) ||
            !(CAM::IS_SCREEN_FADED_IN() & 0xff) ||
            PLAYER::PLAYER_PED_ID() != player) return Scene;
        return paused() ? External : Accepted;
    }
    static int seconds() {
        const int h = CLOCK::GET_CLOCK_HOURS(), m = CLOCK::GET_CLOCK_MINUTES(),
                  s = CLOCK::GET_CLOCK_SECONDS();
        if (h < 0 || h > 23 || m < 0 || m > 59 || s < 0 || s > 59) return -1;
        return h * 3600 + m * 60 + s;
    }
    // Only correct normal forward drift. In particular, never wind the
    // clock back across midnight or undo another script's time selection.
    static bool advanced(int from, int to, int rate, uint64_t elapsed) {
        return rate > 0 && elapsed <= 1000 && to > from &&
            static_cast<uint64_t>(to - from) <= elapsed * 60 / static_cast<uint64_t>(rate) + 2;
    }

public:
    // Internal dispatch signal only. The request stays open until finish()
    // produces a normal response code on a subsequent story frame.
    static constexpr int arming = 0;
    void bind(StoryWeather::Bridge scope) { stop(); scope_ = scope; }
    void stop() { owner_ = {}; checking_ = {}; }

    int apply(uint64_t value, Ped player) {
        if (value > 2) return Invalid;
        if (!value) { stop(); return Accepted; }
        if (value == 1) stop();
        if (int state = guard(player); state != Accepted) return state;
        if (value == 2) return owner_.valid() ? Held : Running;
        const auto began = GetTickCount64();
        const int before = seconds(), rate = CLOCK::GET_MILLISECONDS_PER_GAME_MINUTE();
        if (before < 0 || rate <= 0) return Unconfirmed;
        // The same story fiber publishes the bike every frame. Keep the
        // baseline here instead of sleeping through the observation window.
        checking_ = player;
        last_ = began;
        target_ = before;
        rate_ = rate;
        return arming;
    }

    int finish(Ped player) {
        if (!checking_.valid()) return Unconfirmed;
        if (player != checking_) { stop(); return Scene; }
        if (int state = guard(player); state != Accepted) { stop(); return state; }
        const auto now = GetTickCount64();
        const auto elapsed = now - last_;
        if (elapsed < interval_ms) return arming;
        checking_ = {};
        const int current = seconds();
        if (rate_ != CLOCK::GET_MILLISECONDS_PER_GAME_MINUTE() ||
            !advanced(target_, current, rate_, elapsed)) return Unconfirmed;
        start_ = last_ = now;
        target_ = current;
        owner_ = player;
        return Accepted;
    }

    void tick(Ped player) {
        if (!owner_.valid()) return;
        const auto now = GetTickCount64();
        if (player != owner_ || now - start_ >= duration_ms || now - last_ > 1000)
            return stop();
        if (guard(player) != Accepted) return stop();
        const auto elapsed = now - last_;
        if (elapsed < interval_ms) return;
        if (CLOCK::GET_MILLISECONDS_PER_GAME_MINUTE() != rate_ ||
            !advanced(target_, seconds(), rate_, elapsed)) return stop();
        CLOCK::SET_CLOCK_TIME(target_ / 3600, target_ / 60 % 60, target_ % 60, FALSE);
        if (seconds() != target_) {
            logLine("Vice Visor / photo clock / time not confirmed, hold ended");
            return stop();
        }
        last_ = now;
    }
};
} // namespace visor
