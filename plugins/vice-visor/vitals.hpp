#pragma once

#include <cmath>
#include <cstdint>
#include <cstdio>

// Include after the ViceHook 0.9.0 SDK. The story script calls this only on
// the supported game build and passes its live local character each tick.
namespace visor {

class Vitals {
public:
    bool god_mode() const { return owner_.valid(); }
    bool active() const { return god_mode() || kit_.owner.valid(); }

    // An explicit on/off choice keeps repeat deliveries idempotent. Only
    // equipped armor can be refilled. A refill never equips or changes clothing.
    int apply(uint32_t op, uint64_t value, Ped p) {
        if (op < 32 || op > 36 || value > (op == 32 ? 1u : 0u)) return 5;
        if (!available(p)) return 7;
        if (god_mode() && owner_ != p) release();
        if (kit_.owner != p) kit_ = {};
        if (op == 36) return place(p);
        if (op == 32) {
            if (!value) return release() ? 1 : 2;
            if (!god_mode()) owner_ = p;
            if (protect()) return 1;
            release();
            return 2;
        }
        if (op != 34 && !heal(p)) return 2;
        if (op == 33) return 1;

        // The game's dedicated armor vital is index one. Its maximum is
        // zero without a vest. Leave other vitals and the maximum untouched.
        constexpr int armor = 1;
        const float limit = PED::VI_GET_PED_VITAL_MAX(p, armor);
        if (!std::isfinite(limit) || limit < 0.f) return 2;
        if (limit == 0.f) return op == 35 ? 15 : 14;
        const float before = PED::VI_GET_PED_VITAL(p, armor);
        if (!std::isfinite(before)) return 2;
        if (before >= limit) return 1;
        PED::VI_SET_PED_VITAL(p, limit, armor);
        const float after = PED::VI_GET_PED_VITAL(p, armor);
        return std::isfinite(after) && after >= limit ? 1 : 2;
    }

    void tick(Ped p) {
        if (!active()) return;
        if (!available(p)) {
            release();
            kit_ = {};
            return;
        }
        if (god_mode() && (owner_ != p || !protect())) release();
        if (kit_.owner.valid()) update_kit(p);
    }

private:
    Ped owner_{};
    bool restore_damage_ = false;
    struct Kit {
        Ped owner{};
        Vector3 point{};
        uint32_t placed = 0;
        bool attempted = false;
    } kit_;
    static constexpr uint32_t lifetime_ms = 120000;
    static constexpr uint64_t projection = 0x3374F13934AF2850ull;

    static bool available(Ped p) {
        return p.valid() && PLAYER::PLAYER_PED_ID() == p &&
               ENTITY::DOES_ENTITY_EXIST(p) && !ENTITY::IS_ENTITY_DEAD(p) &&
               !PED::IS_PED_DEAD_OR_DYING(p, FALSE);
    }

    static bool heal(Ped p) {
        const int limit = ENTITY::GET_ENTITY_MAX_HEALTH(p, FALSE);
        const int hp = ENTITY::GET_ENTITY_HEALTH(p);
        if (limit <= 0 || hp <= 0) return false;
        if (hp >= limit) return true;
        ENTITY::SET_ENTITY_HEALTH(p, limit, Entity{}, FALSE, FALSE);
        return ENTITY::GET_ENTITY_HEALTH(p) >= limit;
    }

    static float distance_sq(Vector3 a, Vector3 b) {
        const float dx = a.x - b.x, dy = a.y - b.y, dz = a.z - b.z;
        return dx * dx + dy * dy + dz * dz;
    }

    int place(Ped p) {
        if (!PED::IS_PED_ON_FOOT(p)) return 4;
        if (!nativeExists(projection)) return 2;
        const auto here = ENTITY::GET_ENTITY_COORDS(p, FALSE);
        const auto ahead = ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(p, {0.f, 3.f, 0.f, 0.f});
        const float d2 = distance_sq(ahead, here);
        if (!std::isfinite(d2) || d2 < 4.f || d2 > 16.f) return 2;
        kit_ = {p, ahead, static_cast<uint32_t>(MISC::GET_GAME_TIMER()), false};
        return 1;
    }

    // ViceHook's script overlay takes normalized coordinates every frame.
    // Project a local point and draw a mint cross. No game object or pickup
    // is created, so canceling the marker leaves nothing in the scene.
    void draw_kit(float distance, uint32_t seconds, bool full) const {
        alignas(16) float x[4]{}, y[4]{};
        const BOOL shown = GRAPHICS::GET_SCREEN_COORD_FROM_WORLD_COORD(
            kit_.point, reinterpret_cast<Any>(x), reinterpret_cast<Any>(y));
        const bool on_screen = (shown & 0xff) && x[0] >= .08f && x[0] <= .92f &&
                               y[0] >= .04f && y[0] <= .93f;
        const float cx = on_screen ? x[0] : .50f, cy = on_screen ? y[0] : .86f;
        constexpr uint32_t mint = 0x53F6CAFFu, navy = 0x12192BEBu;
        if (on_screen) {
            drawRect(cx - .013f, cy - .023f, .026f, .046f, navy);
            drawRect(cx - .009f, cy - .005f, .018f, .010f, mint);
            drawRect(cx - .003f, cy - .016f, .006f, .032f, mint);
        }
        char caption[48]{};
        if (full) std::snprintf(caption, sizeof caption, "HEALTH FULL   %us", seconds);
        else std::snprintf(caption, sizeof caption, "FIRST AID   %.0fm   %us", distance, seconds);
        drawRect(cx - .075f, cy + .026f, .15f, .028f, navy);
        drawText(caption, cx, cy + .029f, .017f, mint, 1);
    }

    void update_kit(Ped p) {
        const uint32_t age = static_cast<uint32_t>(MISC::GET_GAME_TIMER()) - kit_.placed;
        if (kit_.owner != p || age >= lifetime_ms) {
            kit_ = {};
            return;
        }
        const float d2 = distance_sq(kit_.point, ENTITY::GET_ENTITY_COORDS(p, FALSE));
        if (!std::isfinite(d2)) return;
        bool full = false;
        if (d2 <= 1.25f * 1.25f && PED::IS_PED_ON_FOOT(p)) {
            const int hp = ENTITY::GET_ENTITY_HEALTH(p);
            const int limit = ENTITY::GET_ENTITY_MAX_HEALTH(p, FALSE);
            full = limit > 0 && hp >= limit;
            if (!kit_.attempted && hp > 0 && hp < limit) {
                kit_.attempted = true;
                if (heal(p)) {
                    kit_ = {};
                    showNotification("First aid collected. Health restored.");
                    return;
                }
                showNotification("First aid unavailable. Step away and try again.");
            }
        } else {
            kit_.attempted = false;
        }
        draw_kit(std::sqrt(d2), (lifetime_ms - age + 999u) / 1000u, full);
    }

    // Use the reversible SDK pair. SET_ENTITY_INVINCIBLE has no matching
    // getter in this SDK. Clearing it could remove another script's protection.
    static bool damage_allowed(Ped p) {
        return (ENTITY::GET_ENTITY_CAN_BE_DAMAGED(p) & 0xff) != 0;
    }

    bool protect() {
        if (!damage_allowed(owner_)) return true;
        ENTITY::SET_ENTITY_CAN_BE_DAMAGED(owner_, FALSE);
        // The game can reset its own protection during a scene. Only undo
        // a transition from damageable to protected that we actually made.
        restore_damage_ = !damage_allowed(owner_);
        return restore_damage_;
    }

    bool release() {
        const Ped previous = owner_;
        const bool restore = restore_damage_;
        owner_ = {};
        restore_damage_ = false;
        if (!restore || !previous.valid() || !ENTITY::DOES_ENTITY_EXIST(previous) ||
            damage_allowed(previous)) return true;
        ENTITY::SET_ENTITY_CAN_BE_DAMAGED(previous, TRUE);
        return damage_allowed(previous);
    }
};

} // namespace visor
