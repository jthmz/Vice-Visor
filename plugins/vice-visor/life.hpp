#pragma once

// Called only on ViceHook's supported story script thread. V1 runners never
// probe interiors. V2 receives a small classification, never a game handle.
namespace life {
using V1 = void (*)(float, float, float, uint32_t);
using V2 = void (*)(float, float, float, uint32_t, uint32_t);
enum Site : uint32_t { Unknown = 0, Outside = 1, Inside = 2 };

inline Site site(Ped p, Vector3 at) {
    if (!p.valid() || !std::isfinite(at.x) || !std::isfinite(at.y) || !std::isfinite(at.z) ||
        !nativeExists(0xA89B909E4BE89767ull) || // GET_INTERIOR_FROM_ENTITY
        !nativeExists(0xA6086093FE83E4CEull) || // IS_VALID_INTERIOR
        !nativeExists(0x2BA240376BEA9F2Dull))   // IS_INTERIOR_READY
        return Unknown;
    int id = INTERIOR::GET_INTERIOR_FROM_ENTITY(p);
    Site result = Inside;
    if (id == 0) {
        // The entity has no room assignment. Check the exact on-foot sample,
        // never a camera position or a nearby point across a wall.
        if (!nativeExists(0xA3B96F8F322C9361ull) || // GET_INTERIOR_AT_COORDS
            !nativeExists(0xDE705969AFAB2E5Aull))   // GET_INTERIOR_FROM_COLLISION
            return Unknown;
        const int room_at_point = INTERIOR::GET_INTERIOR_AT_COORDS(at);
        const int floor_room = INTERIOR::GET_INTERIOR_FROM_COLLISION(at);
        if (room_at_point == 0 && floor_room == 0) return Outside;
        if (room_at_point <= 0 || (floor_room != 0 && floor_room != room_at_point) ||
            !nativeExists(0xAE81DA4D0D6EC694ull)) // IS_COLLISION_MARKED_OUTSIDE
            return Unknown;
        // A building's coordinate bounds can extend over its driveway. With
        // no floor room, require an explicit outdoor surface and a loaded
        // building before accepting the point as a potential entrance.
        const int exterior = INTERIOR::IS_COLLISION_MARKED_OUTSIDE(at) & 0xff;
        if (floor_room == 0) {
            if (exterior != 1) return Unknown;
            result = Outside;
        } else if (exterior != 0) {
            return Unknown;
        }
        id = room_at_point;
    }
    // Invalid or still streaming is inconclusive. Never label it a doorway.
    if (id < 0 || (INTERIOR::IS_VALID_INTERIOR(id) & 0xff) != 1 ||
        (INTERIOR::IS_INTERIOR_READY(id) & 0xff) != 1)
        return Unknown;
    return result;
}

// Query one nearby point per outdoor report, only when the player has
// explicitly started a tour. A loaded room is a lead, never proof of access.
using RoomHint = uint32_t (*)(uint32_t);
struct Scout {
    RoomHint hint = nullptr;
    Vector3 target{};
    unsigned cursor = 0, remaining = 0;

    static bool room(Vector3 at) {
        if (!nativeExists(0xA3B96F8F322C9361ull) || !nativeExists(0xDE705969AFAB2E5Aull) ||
            !nativeExists(0xAE81DA4D0D6EC694ull) || !nativeExists(0xA6086093FE83E4CEull) ||
            !nativeExists(0x2BA240376BEA9F2Dull)) return false;
        const int id = INTERIOR::GET_INTERIOR_AT_COORDS(at);
        return id > 0 && INTERIOR::GET_INTERIOR_FROM_COLLISION(at) == id &&
            (INTERIOR::IS_COLLISION_MARKED_OUTSIDE(at) & 0xff) == 0 &&
            (INTERIOR::IS_VALID_INTERIOR(id) & 0xff) == 1 &&
            (INTERIOR::IS_INTERIOR_READY(id) & 0xff) == 1;
    }

    void update(Vector3 at, Site here) {
        if (!hint) return;
        const auto state = hint(0);
        if (!state || here != Outside || !std::isfinite(at.x) ||
            !std::isfinite(at.y) || !std::isfinite(at.z)) {
            cursor = remaining = 0;
            if (state > 1) hint(1);
            return;
        }
        // Drop cached candidates when the menu begins a fresh search.
        if (state == 1) remaining = 0;
        const float distance = std::hypot(target.x - at.x, target.y - at.y);
        if (std::abs(target.z - at.z) > 1.5f || distance > 23.01f || distance < 1.f) remaining = 0;
        // Renew the actual lead on its own tick, not whichever compass
        // point comes next. Streaming can invalidate even a stationary tip.
        constexpr unsigned lifetime = 24;
        if (remaining && --remaining == 0) {
            target.z = at.z;
            if (room(target)) remaining = lifetime;
        } else {
            // Start at the doorstep. Sweep the eight compass spokes, then
            // the gaps between them, at the player's elevation throughout.
            constexpr float axis[] = {0.f, .382683f, .707107f, .923880f, 1.f, .923880f, .707107f, .382683f,
                0.f, -.382683f, -.707107f, -.923880f, -1.f, -.923880f, -.707107f, -.382683f};
            constexpr float radii[] = {2.5f, 7.f, 14.f, 23.f};
            const unsigned bearing = (cursor % 8) * 2 + cursor / 32;
            const float radius = radii[(cursor / 8) % 4];
            cursor = (cursor + 1) % 64;
            // Keep similarly close rooms from trading places every tick.
            if (!remaining || radius + .5f < distance) {
                Vector3 test = at;
                test.x += radius * axis[bearing];
                test.y += radius * axis[(bearing + 4) % 16];
                if (room(test)) {
                    target = test;
                    remaining = lifetime;
                }
            }
        }
        if (!remaining) {
            if (state != 1) hint(1);
            return;
        }
        // 2..9 go clockwise from north. World +X is east and +Y is north.
        const float angle = std::atan2(target.x - at.x, target.y - at.y);
        const int sector = static_cast<int>(std::round(angle * (4.f / 3.14159265f)));
        hint(2u + static_cast<uint32_t>((sector + 8) % 8));
    }
};

// IS_PED_ON_FOOT can remain set in the bay. Ask ViceHook v0.9.0 about
// swimming only for Life foot samples. Prefer the specific flags so
// standing in shallow water does not by itself disqualify a pedestrian.
inline bool on_foot_for_life(Ped p) {
    if (!p.valid()) return false;
    const bool has_surface = nativeExists(0xED6A4B3D621CD89Cull) != 0; // IS_PED_SWIMMING
    const bool has_submerged = nativeExists(0xAC66D0CB3FDB7965ull) != 0; // IS_PED_SWIMMING_UNDER_WATER
    if ((has_surface && (PED::IS_PED_SWIMMING(p) & 0xff)) ||
        (has_submerged && (PED::IS_PED_SWIMMING_UNDER_WATER(p) & 0xff))) return false;
    if (has_surface && has_submerged) return true;
    // Without both flags, accept a dry reading only. Never call an absent native.
    return nativeExists(0x53BB98DC221A3EDAull) && // IS_ENTITY_IN_WATER
           !(ENTITY::IS_ENTITY_IN_WATER(p) & 0xff);
}

struct Reporter {
    V1 v1 = nullptr;
    V2 v2 = nullptr;
    Scout scout;
    explicit operator bool() const { return v2 || v1; }

    void send(Ped p, Vector3 at, uint32_t mode) {
        // Mode 3 is already "other" for both receivers. A later dry sample
        // restores eligibility without clearing the active job or its start.
        if (mode == 1 && !on_foot_for_life(p)) mode = 3;
        if (v2) {
            const Site here = mode == 1 ? site(p, at) : Unknown;
            v2(at.x, at.y, at.z, mode, here);
            scout.update(at, here);
        } else if (v1) v1(at.x, at.y, at.z, mode);
    }
};
} // namespace life
