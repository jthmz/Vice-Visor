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

struct Reporter {
    V1 v1 = nullptr;
    V2 v2 = nullptr;
    explicit operator bool() const { return v2 || v1; }

    void send(Ped p, Vector3 at, uint32_t mode) const {
        if (v2) v2(at.x, at.y, at.z, mode, mode == 1 ? site(p, at) : Unknown);
        else if (v1) v1(at.x, at.y, at.z, mode);
    }
};
} // namespace life
