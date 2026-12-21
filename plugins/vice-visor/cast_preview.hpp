#pragma once

// Included in guests after ours(). Offline test launch only. The original
// actor stays visible where the game left them. No wardrobe, save, freeze,
// inventory, teleport, visibility or deletion calls in the handoff.
constexpr uint32_t audition = 61;

inline void follow(Ped actor, Ped leader) {
    TASK::TASK_FOLLOW_TO_OFFSET_OF_ENTITY(actor, leader, {1.2f, -1.6f, 0.f, 0.f},
        2.f, -1, .75f, TRUE, FALSE, FALSE, FALSE, FALSE);
}

class Preview {
    // Never use scene::Owned for the lead. A lead is never ours to delete.
    Ped lead_{};
    uint32_t identity_ = 0;
    uint64_t model_ = 0, deadline_ = 0, retry_ = 0;
    unsigned attempts_ = 0;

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
    static bool quiet() {
        // VISE sdk/include/vise_natives.hpp and Modmee 0.31.21 bodyswap.inc.
        // Read only. The second call has a different label in ViceHook.
        return !vh::invoke<bool>(0xF5B05E48C919637Eull) &&
               !vh::invoke<bool>(0x0F62045B14D3B3B1ull) &&
               !(PLAYER::IS_PLAYER_FREE_AIMING(0) & 0xff);
    }
    static bool clear(Ped p) {
        return (PED::IS_PED_ON_FOOT(p) & 0xff) && !(PED::IS_PED_GETTING_INTO_A_VEHICLE(p) & 0xff) &&
               !(PED::IS_PED_DEAD_OR_DYING(p, FALSE) & 0xff) && !(PED::IS_PED_RAGDOLL(p) & 0xff) &&
               !(PED::IS_PED_RUNNING_MOBILE_PHONE_TASK(p, FALSE) & 0xff) &&
               !(WEAPON::IS_PED_ARMED(p, 7) & 0xff) && !(PED::IS_PED_IN_MELEE_COMBAT(p) & 0xff) &&
               (PED::IS_PED_READY_TO_RENDER(p) & 0xff) &&
               // The player visibility bit can drop out. As in Teleport,
               // require the same actor's independent script flag then.
               ((ENTITY::IS_ENTITY_VISIBLE(p) & 0xff) || (nativeExists(0x1880CDE50DEC38DBull) &&
                   (ENTITY::IS_ENTITY_VISIBLE_TO_SCRIPT(p) & 0xff)));
    }
    static bool nearby(Ped a, Ped b, float distance) {
        return scene::distance2(ENTITY::GET_ENTITY_COORDS(a, FALSE),
                                ENTITY::GET_ENTITY_COORDS(b, FALSE)) <= distance * distance;
    }
    static bool story_ped(uint32_t identity, Ped p) {
        const auto story = PERSCHAR::VI_GET_PERSISTENT_CHARACTER(identity);
        return story.valid() && PERSCHAR::_GET_PERSCHAR_PED_INDEX(story) == p;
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
        if (PLAYER::PLAYER_PED_ID() != lead_ || !original() ||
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

    int start(Ped p, const scene::Owned& actor) {
        if (!supported_here()) return 2;
        if (const int status = check_lead(p); status != 1) return status;
        if (!ours(actor)) return 82;
        const float speed = ENTITY::GET_ENTITY_SPEED(p);
        if (!(speed >= 0.f && speed < .35f) || !quiet() || !clear(p) || !clear(actor.ref) ||
            !nearby(p, actor.ref, 8.f)) return 7;
        const auto identity = static_cast<uint32_t>(PLAYER::VI_GET_PLAYER_CHARACTER_HASH(0));
        const auto model = vh::invoke<uint64_t>(0x6DEF2C9A2589560Cull, p);
        if (!model || model == UINT64_MAX || !story_ped(identity, p)) return 7;
        // Reserve the return path BEFORE asking the game for control. No
        // code may prune, dismiss or replace the guest until we clear it.
        lead_ = p;
        identity_ = identity;
        model_ = model;
        deadline_ = GetTickCount64() + 15000;
        const auto actual = handoff(p, actor.ref);
        if (actual == actor.ref && local_player() == actor.ref && original()) return 1;
        if (actual == lead_ && original() && story_ped(identity_, lead_)) {
            *this = {};
            return 85;
        }
        // Missing or surprising readback. Keep the return path armed.
        deadline_ = 0;
        return 87;
    }

    int back(scene::Owned& actor) {
        if (!active()) return 86;
        deadline_ = 0;
        const auto actual = PLAYER::PLAYER_PED_ID();
        if (actual == lead_) return confirm(actor);
        // Never take control from a third character chosen by the game.
        // Return remains available across pauses, bikes and phone use.
        if (actual != actor.ref || !original() || !nativeExists(0x0AB768C90340657Cull)) return 87;
        if (handoff(actor.ref, lead_) != lead_) return 87;
        return confirm(actor);
    }

    int watch(scene::Owned& actor) {
        if (!active()) return 0;
        const auto actual = PLAYER::PLAYER_PED_ID();
        if (actual == lead_) {
            const int status = confirm(actor);
            return status == 87 ? 0 : status;
        }
        if (actual != actor.ref) { deadline_ = 0; return 0; }
        const auto now = GetTickCount64();
        if (now < deadline_ && original() && ready(actual) == 1 && quiet() &&
            clear(actual) && clear(lead_) && nearby(actual, lead_, 15.f)) return 0;
        if (now < retry_ || attempts_ >= 3) return 0;
        ++attempts_;
        retry_ = now + 750;
        return back(actor);
    }
};
