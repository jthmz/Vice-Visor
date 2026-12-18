#pragma once

// Offline only. ViceHook 0.9.0's addStoryCash runs the game's fixed
// playercash cheat. Its BOOL reports execution, never the amount received.
// The game owns the carry cap and the resulting balance.
namespace story_cash {
constexpr uint32_t op = 58;

class Session {
    uint32_t last_id_ = 0;
    uint64_t next_ms_ = 0;

public:
    int apply(const Request& r, Ped p, uint64_t now, decltype(&addStoryCash) run) {
        if (!r.id || r.op != op || r.value || r.flags || r.reserved) return 5;
        // A delayed or duplicated packet must not credit the player twice.
        // The runner assigns increasing nonzero 32-bit IDs, wrapping to 1.
        const uint32_t delta = r.id - last_id_;
        if (last_id_ && (!delta || delta >= 0x80000000u)) return 77;
        last_id_ = r.id;
        if (now < next_ms_) return 77;
        if (!run) return 2;
        constexpr uint64_t checks[] = {
            0x6F9A64F38E2B40A7ull, 0xAD6886E212DF34E0ull, // loading, character switch
            0xB7CB1BED799F158Eull, 0x0430B50DC8065BD9ull, // gameplay camera, fade
            0x7736AFC7CCE82124ull // dying
        };
        for (auto id : checks) if (!nativeExists(id)) return 2;
        if (!p.valid() || (DLC::GET_IS_LOADING_SCREEN_ACTIVE() & 0xff) ||
            (STREAMING::IS_PLAYER_SWITCH_IN_PROGRESS() & 0xff) ||
            !(CAM::IS_GAMEPLAY_CAM_RENDERING() & 0xff) || !(CAM::IS_SCREEN_FADED_IN() & 0xff) ||
            local_player() != p || (PED::IS_PED_DEAD_OR_DYING(p, FALSE) & 0xff)) return 7;

        // Activate only on the script thread following a fresh confirmation.
        // A declined call is never scheduled to retry after a scene change.
        next_ms_ = now + 2000;
        return run() ? 1 : 76;
    }
};
} // namespace story_cash
