// C++17. Synthetic water, terrain and SDK responses only.
#include <cstdint>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <limits>
#include <initializer_list>

#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%d: %s\n", __LINE__, #x); std::abort(); } } while (0)
namespace {
struct Vector3 { float x, y, z, w; };
using Any = uintptr_t;
struct World {
    uint64_t missing = 0;
    bool water = true, ground = true;
    float level = 2.f, bed = -1.f;
    unsigned probes = 0;
} scene;
bool nativeExists(uint64_t id) { return scene.missing != id; }
namespace WATER {
int GET_WATER_HEIGHT_NO_WAVES(Vector3 p, Any output) {
    CHECK(output && p.x == 1 && p.y == 2 && p.z == 4.f);
    ++scene.probes;
    *reinterpret_cast<float*>(output) = scene.level;
    return scene.water ? 0x101 : 0x100;
}
}
namespace MISC {
int GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD(Vector3 p, Any output, Any normal) {
    CHECK(normal && output && p.z == 4.f);
    ++scene.probes;
    *reinterpret_cast<float*>(output) = scene.bed;
    return scene.ground ? 0x101 : 0x100;
}
}
#include "../marina.hpp"
} // namespace

int main() {
    static_assert(sizeof(marina::models) / sizeof(marina::models[0]) == 32);
    for (auto key : marina::models) {
        CHECK(marina::watercraft(key));
        CHECK(!marina::watercraft(uint32_t(key)));
    }
    CHECK(!marina::watercraft(0) && !marina::watercraft(0x10D323D555AC74DBull));
    for (bool bottom : {false, true}) {
        scene = {};
        scene.ground = bottom;
        Vector3 at{1, 2, 3, 0};
        CHECK(marina::surface(at) && scene.probes == 2 && at.x == 1 && at.y == 2 && at.z == 2);
    }
    for (int failure = 0; failure < 8; ++failure) {
        scene = {};
        switch (failure) {
            case 0: scene.missing = 0x5D9D3FC0230C96F5ull; break;
            case 1: scene.missing = 0x9CE61954D5D63565ull; break;
            case 2: scene.water = false; break;
            case 3: scene.level = std::numeric_limits<float>::quiet_NaN(); break;
            case 4: scene.level = -2; break;
            case 5: scene.bed = std::numeric_limits<float>::infinity(); break;
            case 6: scene.bed = scene.level - .15f; break;
            case 7: scene.bed = scene.level + 1.f; break;
        }
        Vector3 at{1, 2, 3, 0};
        CHECK(!marina::surface(at) && at.z == 3.f);
        if (failure < 2) CHECK(!scene.probes);
    }
    std::puts("Watercraft roster and surface checks passed.");
}
