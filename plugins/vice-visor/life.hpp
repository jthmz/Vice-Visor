#pragma once

// Called only on ViceHook's supported story script thread. V1 runners never
// probe interiors. V2 receives a small classification, never a game handle.
namespace life {
using V1 = void (*)(float, float, float, uint32_t);
using V2 = void (*)(float, float, float, uint32_t, uint32_t);
enum Site : uint32_t { Unknown = 0, Outside = 1, Inside = 2 };

inline Site site(Ped p) {
    if (!p.valid() ||
        !nativeExists(0xA89B909E4BE89767ull) || // GET_INTERIOR_FROM_ENTITY
        !nativeExists(0xA6086093FE83E4CEull) || // IS_VALID_INTERIOR
        !nativeExists(0x2BA240376BEA9F2Dull))   // IS_INTERIOR_READY
        return Unknown;
    const int id = INTERIOR::GET_INTERIOR_FROM_ENTITY(p);
    if (id == 0) return Outside;
    // Invalid or still streaming is inconclusive. Never label it a doorway.
    if (id < 0 || (INTERIOR::IS_VALID_INTERIOR(id) & 0xff) != 1 ||
        (INTERIOR::IS_INTERIOR_READY(id) & 0xff) != 1)
        return Unknown;
    return Inside;
}

struct Reporter {
    V1 v1 = nullptr;
    V2 v2 = nullptr;
    explicit operator bool() const { return v2 || v1; }

    void send(Ped p, Vector3 at, uint32_t mode) const {
        if (v2) v2(at.x, at.y, at.z, mode, mode == 1 ? site(p) : Unknown);
        else if (v1) v1(at.x, at.y, at.z, mode);
    }
};
} // namespace life
