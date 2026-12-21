#pragma once

// Story thread only. A guest is an independent spawn. Only the explicitly
// enabled audition can hand off control. Guests never edit story outfits.
namespace guests {
constexpr uint32_t invite = 59, switch_check = 60, orders = 68;
using SceneQuery = uint32_t (*)(uint32_t); // StoryWeather::Bridge, query 255 only

// Order 4 onward. VISE 0.5.2 plugins/vise-menu/src/scenario_catalog.hpp
// credits shyncf-source/gta6-runtime-hashes data/scenarios.tsv. Standing
// scenarios only, without props, partners or a required piece of scenery.
constexpr uint32_t gestures[] = {
    0x240964F6u, // stand_armscrossed
    0x739EC644u, // stand_cheer
    0x65591ABBu, // stand_stretch
    0xD9FB3C93u, // stand_stretch_arms
    0xA9227024u, // stand_dance_hiphop_high
    0x562CB17Du, // stand_dance_latin_med
    0x6BDDE801u, // stand_dance_rock_med
    0x7785B0CEu, // stand_dance_techno_med
    0x24B4D1A8u, // stand_dance_hiphop_low
    0xC3ED327Fu, // stand_dance_techno_handsinair_high
    0x72CD03E6u, // stand_squats
    0xCFC20DF1u, // stand_exhausted
};

// Wire IDs are one-based, append only. Zero dismisses. Keep the order in
// settings/visor.rs GUESTS. VISE 0.5.2 ped_catalog_data.hpp, Story Characters,
// from Kerosene data/peds.txt (MIT, see third-party/vise/NOTICE.md).
// Kit names do not guarantee a loadable actor or a distinct appearance.
constexpr uint64_t models[] = {
    0x78B26FDE46360CD8ull, // cs_cal
    0x0520920FDF951443ull, // cs_raul
    0x1AC332332A7E7C3Full, // cs_boobie_ike
    0xB6912A80ED6C91A8ull, // cs_brian_heder
    0x7BECE0542858499Bull, // cs_drequan
    0x83B2F7D66155D398ull, // cs_nastydimez_baelux
    0x607D06DA3E308A2Cull, // cs_nastydimez_roxyrashad
    0x95460BFDB3907738ull, // cs_mandy
    0x0273B6861BEE4F7Bull, // cs_chester
    0xE4D48E328CA57B92ull, // cs_shanese
    0x63073D1EE4A0783Aull, // cs_vicki
    0x416789C687BFC390ull, // cs_ricky_miller
    0x7836E06DB44B1C9Aull, // cs_kent_paul
    0x3C8873A0ACCDAB46ull, // cs_jimmy_de_santa
    0xEB357E38621B8C2Eull, // cs_phil_cassidy
    0xAFE577CB43D52A4Bull, // cs_ricardo_diaz
    0x8AF7967D74B6EC24ull, // cs_fabien_larouche
    0x8D3C013202AE605Dull, // cs_dr_ray_dangelo
    0x89A8C70FDD1586B4ull, // cs_dr_bill
    0xED445A06288453DEull, // cs_dr_merle
    0xC0E7588F4EBEC5F4ull, // cs_farmer_ronny
    0x43192BCCFBD93D93ull, // cs_farmer_wendy
    0xB1F37F6DA0F3B21Dull, // cs_pilot_pete
    0xEAC9AC776ADC479Aull, // cs_president_russo
    0x6B9599B1BFD25C45ull, // cs_sam_the_bookie
    0x23A7832683914DDCull, // cs_dj_pretzel
    0xBB8132D80F85861Bull, // cs_dj_tipdollaz
    0x7993F6D07473025Aull, // cs_hector_bookie
    0xF21B7DB3C98F9A00ull, // cs_rob_car_salesman
    0x97EB860B08D7BFB4ull, // cs_lance_the_dancer
    0x67BDB9CC6A2F38BDull, // cs_lucky_the_dancer
    0x319748DE90CE237Cull, // cs_mario_the_dancer
};

// Only an explicit check or trial start supplies a scope. Never log from
// the per-frame watchdog. No entity handles or world coordinates in logs.
inline bool gate(const char* scope, const char* name, int raw, bool expected = false) {
    if (((raw & 0xff) != 0) == expected) return true;
    if (scope) {
        char line[160]{};
        std::snprintf(line, sizeof(line), "Vice Visor / cast / %s / blocked %s raw=%08X low=%u expected=%u",
            scope, name, unsigned(raw), unsigned(raw & 0xff), unsigned(expected));
        logLine(line);
    }
    return false;
}

inline bool required(uint64_t key, const char* scope) {
    if (nativeExists(key)) return true;
    if (scope) {
        char line[128]{};
        std::snprintf(line, sizeof(line), "Vice Visor / cast / %s / missing native %016llX",
            scope, static_cast<unsigned long long>(key));
        logLine(line);
    }
    return false;
}

inline void diagnose_actor(Ped p, const char* scope, uint32_t identity) {
    const auto model = nativeExists(0x6DEF2C9A2589560Cull)
        ? vh::invoke<uint64_t>(0x6DEF2C9A2589560Cull, p) : 0ull;
    const int visible = nativeExists(0x805BFB3500369134ull) ? ENTITY::IS_ENTITY_VISIBLE(p) : -1;
    const int script = nativeExists(0x1880CDE50DEC38DBull) ? ENTITY::IS_ENTITY_VISIBLE_TO_SCRIPT(p) : -1;
    const int render = nativeExists(0x273014C35F437051ull) ? PED::IS_PED_READY_TO_RENDER(p) : -1;
    char line[180]{};
    std::snprintf(line, sizeof(line), "Vice Visor / cast / %s / identity=%08X model=%016llX visible=%08X script=%08X render=%08X",
        scope, unsigned(identity), static_cast<unsigned long long>(model), unsigned(visible), unsigned(script), unsigned(render));
    logLine(line);
}

// Names of the three unnamed ViceHook 0.9.0 natives follow VISE 0.5.2
// sdk/include/vise_natives.hpp. The SDK groups them by hash.
inline bool gameplay_supported(const char* scope = nullptr) {
    constexpr uint64_t checks[] = {
        0x6F9A64F38E2B40A7ull, 0xAD6886E212DF34E0ull, // loading, switch
        0xB7CB1BED799F158Eull, 0x0430B50DC8065BD9ull, // gameplay camera, fade
        0xEB31C3C7A18DFDD6ull, 0x93551A734004CA67ull, // frame time, playing
        0x787C014AF7A11514ull, 0x7736AFC7CCE82124ull, // teleport, dying
        0x4C80A64DFE011982ull, 0xA8DDB87144F9D4D4ull, // on foot, entering
        0xA7E3A4AAB81B1688ull, 0x5729033625EDA6F2ull, // ragdoll, cutscene
    };
    for (auto key : checks) if (!required(key, scope)) return false;
    return true;
}

inline int ready(Ped p, const char* scope = nullptr) {
    if (!gate(scope, "valid player", p.valid(), true) ||
        !gate(scope, "same player", local_player() == p, true) ||
        !gate(scope, "loading()", DLC::GET_IS_LOADING_SCREEN_ACTIVE()) ||
        !gate(scope, "switch()", STREAMING::IS_PLAYER_SWITCH_IN_PROGRESS()) ||
        !gate(scope, "teleport()", PLAYER::IS_PLAYER_TELEPORT_ACTIVE()) ||
        !gate(scope, "playing(0)", PLAYER::IS_PLAYER_PLAYING(0), true) ||
        !gate(scope, "gameplay camera()", CAM::IS_GAMEPLAY_CAM_RENDERING(), true) ||
        !gate(scope, "faded in()", CAM::IS_SCREEN_FADED_IN(), true) ||
        !gate(scope, "cutscene 5729033625EDA6F2()", AUDIO::_0x5729033625EDA6F2()) ||
        !gate(scope, "dying(ped,0)", PED::IS_PED_DEAD_OR_DYING(p, FALSE)) ||
        !gate(scope, "ragdoll(ped)", PED::IS_PED_RAGDOLL(p))) return 7;
    const float dt = MISC::GET_FRAME_TIME();
    if (!std::isfinite(dt) || dt <= 0.f) {
        if (scope) {
            char line[100]{};
            std::snprintf(line, sizeof(line), "Vice Visor / cast / %s / blocked frame time=%g", scope, double(dt));
            logLine(line);
        }
        return 7;
    }
    return (PED::IS_PED_ON_FOOT(p) & 0xff) && !(PED::IS_PED_GETTING_INTO_A_VEHICLE(p) & 0xff) ? 1 : 4;
}

// Read-only. The host may ask for a controller gesture on a fresh reply.
// Story progression, availability of the partner and the switch itself
// remain the game's decision. No direct change of lead or persistent ped.
inline int check_switch(Ped p) {
    return gameplay_supported("switch") ? ready(p, "switch") : 7;
}

// Only an audition transfers control directly. ready() already checks the
// live local player, playing state and scene. Require the indexed player
// to be the same unfrozen player ped, with a known lead and no active swap.
inline int check_preview_lead(Ped p, uint32_t& lead, bool first) {
    constexpr const char* scope = "preview";
    constexpr uint64_t checks[] = {
        0x6471F11FF69D8A77ull, 0x2DFE46C8D8A0DAA1ull, // PLAYER_PED_ID, GET_PLAYER_PED
        0x73934974EDACB3CBull, 0xA848BFF0F7C2B682ull, // IS_PED_A_PLAYER, _IS_ENTITY_FROZEN
        0x6BB683FC651CCE47ull, 0xDDDB538E4C474272ull, // character hash, active swap
    };
    if (!gameplay_supported(scope)) return 7;
    for (auto key : checks) if (!required(key, scope)) return 7;
    if (int status = ready(p, scope); status != 1) return status;
    const bool indexed = PLAYER::GET_PLAYER_PED(0) == p;
    const int player = PED::IS_PED_A_PLAYER(p);
    const int frozen = ENTITY::_IS_ENTITY_FROZEN(p);
    const int swap = MISC::_0xDDDB538E4C474272();
    lead = static_cast<uint32_t>(PLAYER::VI_GET_PLAYER_CHARACTER_HASH(0));
    const char* blocked = !indexed ? "blocked indexed player" : !(player & 0xff) ? "blocked player ped"
        : (frozen & 0xff) ? "blocked frozen" : (swap & 0xff) ? "blocked swap"
        : (lead != 0x072B3FF4u && lead != 0xD058819Fu) ? "blocked identity" : nullptr;
    if (blocked || first) {
        // On 1.0.2.1 the presumed IS_PLAYER_CONTROL_ON stays zero in free
        // play (also documented in Modmee 0.31.21 wear_ui.inc:3250).
        // Diagnostic only, once per request and on a failed recheck.
        char diagnostic[16] = "unavailable";
        if (nativeExists(0xBF3072E0CFFAE89Eull))
            std::snprintf(diagnostic, sizeof(diagnostic), "%08X", unsigned(PLAYER::_0xBF3072E0CFFAE89E(0)));
        char line[224]{};
        std::snprintf(line, sizeof(line), "Vice Visor / cast / %s / %s / indexed=%u player=%08X frozen=%08X swap DDDB538E4C474272()=%08X hash(0)=%08X diagnostic BF3072E0CFFAE89E(0)=%s",
            scope, blocked ? blocked : "lead signals", unsigned(indexed), unsigned(player),
            unsigned(frozen), unsigned(swap), unsigned(lead), diagnostic);
        logLine(line);
    }
    if (!blocked) return 1;
    diagnose_actor(p, scope, lead);
    return 7;
}

inline bool supported() {
    constexpr uint64_t checks[] = {
        0x9DB903CF05D701C5ull, 0x622A2E49ED7C4747ull, // model request, loaded
        0x292E82253C0F6216ull, 0xD742B065B5269106ull, // ped model, release
        0x91D0AAF83DCF226Aull, 0x4F1ED7B7E7660CD7ull, // heading, offset
        0x6C660BB25792A0F9ull, 0x805BFB3500369134ull, // coordinates, visible
        0x37B27ED0E86B4B03ull, 0x273014C35F437051ull, // set visible, ready
        0xDA47D31E9BE29968ull, 0xC2AFEF69CD5E1C47ull, // partner, persistent character
        0xCA847381CFB51BD1ull, // TASK_FOLLOW_TO_OFFSET_OF_ENTITY
    };
    for (auto key : checks) if (!nativeExists(key)) return false;
    return gameplay_supported() && scene::supported(false);
}

// Exclude story actors before even trying to claim a fresh spawn. For all
// later actions require the original two-cell reference AND script ownership.
inline bool independent(const scene::Owned& actor) {
    return actor.matches(false) && actor.ref != PLAYER::VI_GET_SECONDARY_PLAYER_PED() &&
           !PERSCHAR::_GET_PERSCHAR_INDEX_FROM_PED_INDEX(actor.ref).valid();
}
inline bool ours(const scene::Owned& actor) {
    return independent(actor) && (ENTITY::IS_ENTITY_A_MISSION_ENTITY(actor.ref) & 0xff) &&
           (ENTITY::DOES_ENTITY_BELONG_TO_THIS_SCRIPT(actor.ref) & 0xff);
}

#include "cast_preview.hpp"

class Session {
    Ped owner_{};
    scene::Owned guest_{}, staged_{};
    uint64_t next_check_ = 0;
    Preview preview_{};

    static void prune(scene::Owned& actor) {
        if (actor.ref.valid() && !ours(actor)) actor = {};
    }
    static void remove(scene::Owned& actor) {
        prune(actor);
        if (actor.ref.valid()) actor.remove(false);
    }
    // Orders always refer to the existing guest. No target handle or model
    // is accepted from the caller. Never reacquire an actor by proximity.
    int order(Ped p, uint64_t action, SceneQuery scope) const {
        if (!supported()) return 2;
        if (const int status = ready(p); status != 1) return status;
        if (staged_.ref.valid() || (guest_.ref.valid() && !owner_.valid())) return 25;
        if (owner_ != p || !ours(guest_)) return 82;
        const Ped actor = guest_.ref;
        if (PED::IS_PED_DEAD_OR_DYING(actor, FALSE) & 0xff) return 82;
        const float d2 = scene::distance2(ENTITY::GET_ENTITY_COORDS(p, FALSE),
                                          ENTITY::GET_ENTITY_COORDS(actor, FALSE));
        if (!std::isfinite(d2)) return 7;
        if (d2 > 60.f * 60.f) return 82;
        if (!action) {
            // Report the verified model's one-based menu ID and rounded
            // distance in meters. No task is issued or assumed to be live.
            int id = 0;
            for (auto key : models) {
                ++id;
                if (key == guest_.key)
                    return 0x02000000 | (id << 8) | static_cast<int>(std::sqrt(d2) + .5f);
            }
            return 82;
        }
        if (!(PED::IS_PED_ON_FOOT(actor) & 0xff) || (PED::IS_PED_GETTING_INTO_A_VEHICLE(actor) & 0xff) ||
            (PED::IS_PED_RAGDOLL(actor) & 0xff) || !(ENTITY::IS_ENTITY_VISIBLE(actor) & 0xff) ||
            !(PED::IS_PED_READY_TO_RENDER(actor) & 0xff)) return 7;
        // Each task is submitted once. The game decides how the guest
        // moves. Regroup follows more closely without warping the guest.
        if (action == 1) {
            follow(actor, p);
        } else if (action == 2) {
            if (!nativeExists(0x126CE6A66E641EC1ull)) return 2;
            TASK::TASK_STAND_STILL(actor, -1);
        } else if (action == 3) {
            TASK::TASK_FOLLOW_TO_OFFSET_OF_ENTITY(actor, p, {0.f, -1.1f, 0.f, 0.f},
                2.f, -1, .75f, TRUE, FALSE, FALSE, FALSE, FALSE);
        } else {
            // The runner distinguishes story scenes from free roam even
            // when Rain Fix is off (3). Never take a weather lease here.
            if (!scope || !nativeExists(0xEDD6EAB0ADB4ABC9ull)) return 2;
            const auto state = scope(255);
            if (!state) return 2;
            if (state != 1 && state != 3) return 7;
            const float heading = ENTITY::GET_ENTITY_HEADING(actor);
            if (!std::isfinite(heading)) return 7;
            // VISE scripts/lib/npc_director.luau set_scenario uses
            // milliseconds. One request, no forced task clearing or loop.
            TASK::TASK_START_SCENARIO_IN_PLACE_HASH(actor, gestures[action - 4],
                8000, TRUE, 0, heading, FALSE);
        }
        return 1;
    }
    int dismiss(bool wait) {
        prune(guest_);
        prune(staged_);
        if (!guest_.ref.valid() && !staged_.ref.valid()) return 82;
        remove(guest_);
        remove(staged_);
        owner_ = {};
        if (wait && (guest_.ref.valid() || staged_.ref.valid())) {
            scriptWait(100);
            prune(guest_);
            prune(staged_);
        }
        // Retain handles if native deletion is deferred. No automatic
        // retries or additional spawns until cleanup has been confirmed.
        return guest_.ref.valid() || staged_.ref.valid() ? 25 : 1;
    }

    int stage(Ped p, uint64_t key) {
        if (const int status = ready(p); status != 1) return status;
        const float heading = ENTITY::GET_ENTITY_HEADING(p) + scene::pi;
        if (!std::isfinite(heading)) return 7;
        Vector3 at{};
        constexpr Vector3 offsets[] = {{1.5f, 3.f, 0.f, 0.f}, {-1.5f, 3.f, 0.f, 0.f}, {0.f, 4.f, 0.f, 0.f}};
        bool clear = false;
        for (auto offset : offsets) {
            at = ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(p, offset);
            if (scene::free_space(p, at, 1.f)) { clear = true; break; }
        }
        if (!clear) return 24;
        Ped made{};
        if (!spawnPed(key, at, heading, &made) || !made.valid() || made == p ||
            made == guest_.ref) return 81;
        const scene::Owned fresh{made, key};
        if (!independent(fresh)) return 81;
        if (!(ENTITY::IS_ENTITY_A_MISSION_ENTITY(made) & 0xff))
            ENTITY::SET_ENTITY_AS_MISSION_ENTITY(made, TRUE, FALSE);
        if (!ours(fresh)) return 81;
        staged_ = fresh;
        if (const int status = ready(p); status != 1) return status;
        ENTITY::SET_ENTITY_VISIBLE(made, TRUE);
        PedVisibility check{};
        const auto start = GetTickCount64();
        for (;;) {
            scriptWait(check.checks ? 50 : 0);
            if (const int status = ready(p); status != 1) return status;
            if (!ours(staged_) || (PED::IS_PED_DEAD_OR_DYING(made, FALSE) & 0xff)) return 81;
            const int status = poll_visibility(made, p, check, start);
            if (status) return status == 1 ? 1 : 81;
        }
    }

public:
    bool previewing() const { return preview_.active(); }
    int watch_preview() { return preview_.watch(guest_); }

    void observe(Ped p) {
        if (previewing()) return;
        if (!guest_.ref.valid() && !staged_.ref.valid()) return;
        const auto now = GetTickCount64();
        if (now < next_check_ && (!owner_.valid() || p == owner_)) return;
        next_check_ = now + 300;
        prune(guest_);
        prune(staged_);
        if (!owner_.valid() || !guest_.ref.valid()) return;
        if (owner_ != p || (DLC::GET_IS_LOADING_SCREEN_ACTIVE() & 0xff) ||
            (STREAMING::IS_PLAYER_SWITCH_IN_PROGRESS() & 0xff) || !(PED::IS_PED_ON_FOOT(p) & 0xff) ||
            (PED::IS_PED_DEAD_OR_DYING(guest_.ref, FALSE) & 0xff) ||
            !(scene::distance2(ENTITY::GET_ENTITY_COORDS(p, FALSE),
                               ENTITY::GET_ENTITY_COORDS(guest_.ref, FALSE)) <= 60.f * 60.f))
            dismiss(false);
    }

    int apply(const Request& r, Ped p, bool bike_active, bool conflict = false, SceneQuery scope = nullptr) {
        if (previewing() && r.op != audition) return 84;
        if (!r.id || r.flags || r.reserved) return 5;
        if (r.op == orders) {
            if (r.value >= 4 + sizeof gestures / sizeof *gestures) return 5;
            return bike_active ? 39 : order(p, r.value, scope);
        }
        if (r.op == audition) {
            if (r.value > 1 && (r.value <= named_trial ||
                r.value - named_trial > sizeof models / sizeof *models)) return 5;
            if (!r.value && previewing()) return preview_.back(guest_);
            if (previewing()) return 84;
            wchar_t opt_in[2]{};
            if (GetEnvironmentVariableW(L"VICE_VISOR_CAST_PREVIEW", opt_in, 2) != 1 ||
                opt_in[0] != L'1') return 83;
            if (!r.value) return 86;
            if (bike_active) return 39;
            if (conflict || staged_.ref.valid()) {
                logLine(conflict ? "Vice Visor / cast / preview / blocked active travel, storm or vitals"
                                 : "Vice Visor / cast / preview / blocked guest cleanup");
                return 7;
            }
            PreviewLead source{scope};
            if (r.value == 1) {
                if (p != owner_ || !guest_.ref.valid()) return 82;
                return preview_.start(p, guest_, source);
            }
            if (const int status = Preview::check_lead(p, source); status != 1) return status;
            const auto slot = r.value - named_trial;
            const auto key = models[slot - 1];
            // A matching guest must pass the same proximity and ownership
            // checks. Never swap to a different guest as a fallback.
            if (!guest_.ref.valid() || guest_.key != key) {
                if (const int status = invite_one(p, key, &source); status != 1) return status;
            }
            if (owner_ != p || guest_.key != key) return 82;
            const int status = preview_.start(p, guest_, source);
            if (status != 1) return status;
            // Only after a verified handoff. Report catalog IDs, no handles.
            const int lead = source.identity == 0x072B3FF4u ? 1 : 2;
            return 0x03000000 | (lead << 8) | static_cast<int>(slot);
        }
        if (r.op == switch_check) return r.value ? 5 : bike_active ? 39 : check_switch(p);
        if (r.op != invite || r.value > sizeof models / sizeof *models) return 5;
        if (!r.value) return dismiss(true);
        if (bike_active) return 39;
        return invite_one(p, models[r.value - 1], nullptr);
    }

private:
    int invite_one(Ped p, uint64_t key, PreviewLead* source) {
        if (!supported()) return 2;
        if (const int status = ready(p); status != 1) return status;
        prune(staged_);
        prune(guest_);
        if (staged_.ref.valid() || (guest_.ref.valid() && owner_ != p)) return 25;

        StreamReport stream{key};
        int status = load_ped(p, stream, [&] {
            if (source) {
                const int check = Preview::check_lead(p, *source);
                if (check != 1) return check;
            }
            return stage(p, stream.key);
        });
        if (status == 1 && source) {
            status = Preview::check_lead(p, *source);
            if (status == 1) status = Preview::check_guest(p, staged_);
        }
        // Keep the previous guest until the replacement is visible and
        // ready to render. A failed cleanup keeps both handles retrievable.
        if (status == 1) {
            remove(guest_);
            if (guest_.ref.valid()) {
                // Some deletions complete a few frames later. No second
                // delete. Recheck both actors and the leader after waiting.
                scriptWait(100);
                prune(guest_);
                status = ready(p);
                if (status == 1 && (!ours(staged_) ||
                    (PED::IS_PED_DEAD_OR_DYING(staged_.ref, FALSE) & 0xff) ||
                    !(ENTITY::IS_ENTITY_VISIBLE(staged_.ref) & 0xff) ||
                    !(PED::IS_PED_READY_TO_RENDER(staged_.ref) & 0xff))) status = 81;
            }
        }
        if (status != 1 || guest_.ref.valid()) {
            remove(staged_);
            if (staged_.ref.valid() || status == 1) return 25;
            return status == 16 || status == 17 ? 81 : status;
        }
        guest_ = staged_;
        staged_ = {};
        owner_ = p;
        // One walking task, matching the SDK's full signature. The native
        // is void. Success confirms the actor and task submission only.
        follow(guest_.ref, p);
        return 1;
    }
};
} // namespace guests
