#pragma once

// Included in guests after ours(). Offline test launch only. The original
// actor stays visible where the game left them. No wardrobe, save, freeze,
// inventory, teleport, visibility or deletion calls in the handoff.
constexpr uint32_t audition = 61;
// Zero returns, one uses the current companion. Named starts carry only
// a one-based cast ID. Older versions reject the entire new range.
constexpr uint64_t named_trial = 0x100;

struct PreviewLead {
    SceneQuery scope = nullptr;
    uint32_t identity = 0;
    uint64_t model = 0;
    uint64_t started = 0;
};

inline void follow(Ped actor, Ped leader) {
    TASK::TASK_FOLLOW_TO_OFFSET_OF_ENTITY(actor, leader, {1.2f, -1.6f, 0.f, 0.f},
        2.f, -1, .75f, TRUE, FALSE, FALSE, FALSE, FALSE);
}

class Preview {
    // Never use scene::Owned for the lead. A lead is never ours to delete.
    Ped lead_{};
    uint32_t identity_ = 0;
    uint64_t model_ = 0, deadline_ = 0, retry_ = 0;
    uint64_t pending_until_ = 0;
    unsigned attempts_ = 0;
    SceneQuery scope_ = nullptr;

    // 255 only reads scene state. Free roam includes Rain Fix off (3).
    static bool free_roam(SceneQuery scope) {
        const auto state = scope ? scope(255) : 0u;
        return state == 1 || state == 3;
    }

    static bool supported_here() {
        constexpr uint64_t keys[] = {
            0x0AB768C90340657Cull, // VISE 0.5.2 Protagonist::change_player_to_ped
            0xCFF4391AEED220A9ull, 0x9351E011CE38F58Eull, // persistent lead and ped
            0x7D0DA88AD501AD08ull, 0xB41E31626C906982ull, // phone, aiming
            0xF5C1568E3496F097ull, 0xE152AEA6B1DF64D3ull, // armed, melee
            0xF5B05E48C919637Eull, 0x0F62045B14D3B3B1ull, // save in progress, queued
            0x5ACC207E04945AEFull, // lead speed at handoff
        };
        for (auto key : keys) if (!nativeExists(key)) return false;
        return supported();
    }
    static bool quiet(const char* scope = nullptr) {
        // VISE sdk/include/vise_natives.hpp and Modmee 0.31.21 bodyswap.inc.
        // Read only. The second call has a different label in ViceHook.
        return gate(scope, "saving F5B05E48C919637E()", vh::invoke<BOOL>(0xF5B05E48C919637Eull)) &&
               gate(scope, "queued 0F62045B14D3B3B1()", vh::invoke<BOOL>(0x0F62045B14D3B3B1ull)) &&
               gate(scope, "aiming(0)", PLAYER::IS_PLAYER_FREE_AIMING(0));
    }
    static bool clear(Ped p, const char* scope = nullptr) {
        return gate(scope, "on foot(ped)", PED::IS_PED_ON_FOOT(p), true) &&
               gate(scope, "entering(ped)", PED::IS_PED_GETTING_INTO_A_VEHICLE(p)) &&
               gate(scope, "dying(ped,0)", PED::IS_PED_DEAD_OR_DYING(p, FALSE)) &&
               gate(scope, "ragdoll(ped)", PED::IS_PED_RAGDOLL(p)) &&
               gate(scope, "phone(ped,0)", PED::IS_PED_RUNNING_MOBILE_PHONE_TASK(p, FALSE)) &&
               gate(scope, "armed(ped,7)", WEAPON::IS_PED_ARMED(p, 7)) &&
               gate(scope, "melee(ped)", PED::IS_PED_IN_MELEE_COMBAT(p)) &&
               gate(scope, "render(ped)", PED::IS_PED_READY_TO_RENDER(p), true) &&
               // The player visibility bit can drop out. As in Teleport,
               // require the same actor's independent script flag then.
               ((ENTITY::IS_ENTITY_VISIBLE(p) & 0xff) || (required(0x1880CDE50DEC38DBull, scope) &&
                   gate(scope, "script visibility(ped)", ENTITY::IS_ENTITY_VISIBLE_TO_SCRIPT(p), true)));
    }
    static bool nearby(Ped a, Ped b, float distance) {
        return scene::distance2(ENTITY::GET_ENTITY_COORDS(a, FALSE),
                                ENTITY::GET_ENTITY_COORDS(b, FALSE)) <= distance * distance;
    }
    static bool story_ped(uint32_t identity, Ped p) {
        const auto story = PERSCHAR::VI_GET_PERSISTENT_CHARACTER(identity);
        return story.valid() && PERSCHAR::_GET_PERSCHAR_PED_INDEX(story) == p;
    }
    static bool game_switching() {
        return (STREAMING::IS_PLAYER_SWITCH_IN_PROGRESS() & 0xff) ||
               (MISC::_0xDDDB538E4C474272() & 0xff);
    }
    bool original() const {
        return lead_.valid() && (ENTITY::DOES_ENTITY_EXIST(lead_) & 0xff) &&
               (ENTITY::IS_ENTITY_A_PED(lead_) & 0xff) &&
               vh::invoke<uint64_t>(0x6DEF2C9A2589560Cull, lead_) == model_ &&
               !(PED::IS_PED_DEAD_OR_DYING(lead_, FALSE) & 0xff);
    }

    // VISE and Modmee use this synchronous, five-argument ViceHook native.
    // Never assume its BOOL proves control. Re-read the two-cell handle on
    // the script fiber, and never issue a second change in the same frame.
    static Ped handoff(Ped from, Ped to) {
        _UNNAMED::_0x0AB768C90340657C(0, to, FALSE, FALSE, FALSE);
        const auto start = GetTickCount64();
        for (unsigned i = 0; i < 24; ++i) {
            scriptWait(0);
            const auto now = PLAYER::PLAYER_PED_ID();
            if ((now.valid() && now != from) || GetTickCount64() - start >= 400) return now;
        }
        return PLAYER::PLAYER_PED_ID();
    }

    int confirm(scene::Owned& actor) {
        // A still-visible lead immediately after a timed-out start may
        // precede a late transfer. Neither a manual return nor a normal
        // tick may unlock edits during this short observation window.
        if (pending_until_ && GetTickCount64() < pending_until_) return 87;
        // The local handle can settle before the indexed player does.
        // Keep edits locked until both identify the original player ped.
        if (game_switching() || local_player() != lead_ || PLAYER::GET_PLAYER_PED(0) != lead_ ||
            !original() || !(PED::IS_PED_A_PLAYER(lead_) & 0xff) ||
            static_cast<uint32_t>(PLAYER::VI_GET_PLAYER_CHARACTER_HASH(0)) != identity_ ||
            !story_ped(identity_, lead_)) return 87;
        const auto p = lead_;
        *this = {};
        if (!ours(actor)) { actor = {}; return 88; }
        if (ready(p) != 1 || !quiet() || !clear(actor.ref) || !nearby(p, actor.ref, 60.f)) return 88;
        follow(actor.ref, p);
        return 1;
    }

public:
    bool active() const { return lead_.valid(); }

    // Streaming can yield for several seconds. Bind a named request to the
    // same original lead, model and short window across all of those waits.
    static int check_lead(Ped p, PreviewLead& source) {
        wchar_t opt_in[2]{};
        if (GetEnvironmentVariableW(L"VICE_VISOR_CAST_PREVIEW", opt_in, 2) != 1 ||
            opt_in[0] != L'1') return 83;
        if (!free_roam(source.scope)) {
            logLine("Vice Visor / cast / preview / blocked free roam unconfirmed");
            return 7;
        }
        if (!supported_here()) return 2;
        uint32_t identity = 0;
        if (const int status = check_preview_lead(p, identity, !source.identity); status != 1) return status;
        const float speed = ENTITY::GET_ENTITY_SPEED(p);
        if (!(speed >= 0.f && speed < .35f)) {
            char line[100]{};
            std::snprintf(line, sizeof(line), "Vice Visor / cast / preview / blocked lead speed=%g m/s", double(speed));
            logLine(line);
            return 7;
        }
        if (!quiet("preview")) return 7;
        if (!clear(p, "preview lead")) {
            diagnose_actor(p, "preview lead", identity);
            return 7;
        }
        const auto model = vh::invoke<uint64_t>(0x6DEF2C9A2589560Cull, p);
        if (!model || model == UINT64_MAX || !story_ped(identity, p)) {
            logLine(!model || model == UINT64_MAX ? "Vice Visor / cast / preview / blocked lead model"
                : "Vice Visor / cast / preview / blocked persistent lead mismatch");
            diagnose_actor(p, "preview lead", identity);
            return 7;
        }
        if (!source.identity) source = {source.scope, identity, model, GetTickCount64()};
        if (source.identity != identity || source.model != model ||
            GetTickCount64() - source.started > 5000) {
            logLine("Vice Visor / cast / preview / lead changed or named request expired");
            return 7;
        }
        return 1;
    }
    static int check_guest(Ped p, const scene::Owned& actor) {
        if (!ours(actor)) return 82;
        if (!clear(actor.ref, "preview guest")) {
            diagnose_actor(actor.ref, "preview guest", 0);
            return 7;
        }
        const float distance2 = scene::distance2(ENTITY::GET_ENTITY_COORDS(p, FALSE),
                                                  ENTITY::GET_ENTITY_COORDS(actor.ref, FALSE));
        if (!(distance2 <= 64.f)) {
            char line[100]{};
            std::snprintf(line, sizeof(line), "Vice Visor / cast / preview / blocked guest distance=%g m", std::sqrt(double(distance2)));
            logLine(line);
            return 7;
        }
        return 1;
    }

    int start(Ped p, const scene::Owned& actor, PreviewLead source) {
        if (const int status = check_lead(p, source); status != 1) return status;
        if (const int status = check_guest(p, actor); status != 1) return status;
        // Reserve the return path BEFORE asking the game for control. No
        // code may prune, dismiss or replace the guest until we clear it.
        lead_ = p;
        scope_ = source.scope;
        identity_ = source.identity;
        model_ = source.model;
        const auto started = GetTickCount64();
        deadline_ = started + 15000;
        const auto actual = handoff(p, actor.ref);
        const auto report = [&](int status) {
            const auto now = GetTickCount64();
            const auto remaining = status == 1 && now < deadline_ ? deadline_ - now : 0;
            char line[128]{};
            std::snprintf(line, sizeof(line), "Vice Visor / cast / preview / result=%d handoff=%llums remaining=%llums",
                status, static_cast<unsigned long long>(now - started), static_cast<unsigned long long>(remaining));
            logLine(line);
            return status;
        };
        if (actual == actor.ref && local_player() == actor.ref && original()) return report(1);
        // No trial time on an inconclusive start. Retain the original
        // handle while the game settles and return any late guest at once.
        // The timer only permits a fresh confirmation, never an unlock
        // based on elapsed time alone.
        deadline_ = 0;
        if (actual != actor.ref) pending_until_ = GetTickCount64() + 4000;
        if (actual == lead_ && original() && story_ped(identity_, lead_)) return report(85);
        return report(87);
    }

    int back(scene::Owned& actor, bool automatic = false) {
        if (!active()) return 86;
        deadline_ = 0;
        const auto actual = PLAYER::PLAYER_PED_ID();
        if (actual == lead_) return confirm(actor);
        // Never take control from a third character chosen by the game.
        // Return remains available across pauses, bikes and phone use.
        if (actual != actor.ref || game_switching() || !original() || !nativeExists(0x0AB768C90340657Cull))
            return automatic ? 0 : 87;
        pending_until_ = 0; // The guest actually took control. Return now.
        // A temporarily missing original must not spend a handoff attempt.
        if (automatic) ++attempts_;
        if (handoff(actor.ref, lead_) != lead_) return 87;
        return confirm(actor);
    }

    int watch(scene::Owned& actor) {
        if (!active()) return 0;
        // End the trial, but never issue a competing switch. Re-read the
        // controlled actor after the game's own transition settles.
        if (game_switching()) { deadline_ = 0; return 0; }
        const auto actual = PLAYER::PLAYER_PED_ID();
        if (actual == lead_) {
            deadline_ = 0;
            const int status = confirm(actor);
            return status == 87 ? 0 : status;
        }
        if (actual != actor.ref) { deadline_ = 0; return 0; }
        const auto now = GetTickCount64();
        if (now < deadline_ && free_roam(scope_) && original() && ready(actual) == 1 && quiet() &&
            clear(actual) && clear(lead_) && nearby(actual, lead_, 15.f)) return 0;
        if (now < retry_ || attempts_ >= 3) return 0;
        retry_ = now + 750;
        return back(actor, true);
    }
};
