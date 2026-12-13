// Vice Visor, Joe Martin. Offline story mode only. This optional SDK plugin
// consumes requests from our executable, never from files or a network.
#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <main.h>
#include <natives.h>
#include <cmath>
#include <cstddef>
#include <cstdio>
#include "controls.hpp"

namespace {
Ped local_player() {
    const Ped p = PLAYER::PLAYER_PED_ID();
    if (!p.valid() || !ENTITY::DOES_ENTITY_EXIST(p) || ENTITY::IS_ENTITY_DEAD(p)) return {};
    return p;
}

#include "spawn.hpp"

using Poll = Request (*)(uint32_t state, uint32_t finished, int result);
Poll poll = nullptr;
using Snapshot = uint32_t (*)(uint32_t id, uint64_t key, uint32_t style);
Snapshot snapshot = nullptr;

int dispatch(const Request& r, Ped p, visor::Controls& controls) {
    if (!p.valid()) return 7;
    if (r.reserved && (r.op != 1 || !visor::Controls::valid_style(r.reserved))) return 5;
    if (r.op == 40) {
        if (!snapshot || r.flags || r.value) return 5;
        Vehicle car{};
        uint32_t style = 0;
        const int result = controls.capture(p, car, style);
        if (result != 1) return result;
        // ViceHook v0.9.0 menu/menu.cpp: GET_ENTITY_MODEL returns a 64-bit
        // key, though the SDK's generated Hash wrapper truncates it.
        const auto key = vh::invoke<uint64_t>(0x6DEF2C9A2589560Cull, car);
        return snapshot(r.id, key, style) ? 1 : 10;
    }
    if (r.op >= 1 && r.op <= 3) {
        Entity out{};
        PedVisibility check{};
        const int result = create(r, p, &out, &check);
        if (r.op == 2) {
            char info[160]{};
            std::snprintf(info, sizeof(info),
                "Vice Visor / request %u / ped model %016llX / frames %u / visible %d / ready %d / result %d",
                r.id, static_cast<unsigned long long>(r.value), check.frames, check.visible, check.ready, result);
            logLine(info);
        }
        if (r.reserved && (result == 1 || result == 8)) {
            if (local_player() != p || !controls.restore(p, out, r.reserved)) return 9;
        }
        return result;
    }
    return r.flags ? 5 : controls.apply(r.op, r.value, p);
}

void story() {
    const bool supported = getHookVersion() == 0x000900 && getGameVersion() == 1794606036;
    visor::Controls controls;
    uint32_t done = 0;
    int result = 0;
    logLine(supported ? "Vice Visor / story controls connected" : "Vice Visor / unsupported runtime");
    for (;;) {
        if (!supported) {
            poll(2, 0, 0);
            scriptWait(500);
            continue;
        }
        const Ped p = local_player();
        const Request r = poll(p.valid() ? 1u : 3u, done, result);
        done = 0;
        controls.tick(p);
        if (r.id) {
            done = r.id;
            result = dispatch(r, p, controls);
            char status[100]{};
            std::snprintf(status, sizeof(status), "Vice Visor / request %u / action %u / result %d", r.id, r.op, result);
            logLine(status);
        }
        // Per-frame updates only while an ongoing rate override needs them.
        scriptWait((done || controls.active()) ? 0 : 60);
    }
}
} // namespace

BOOL WINAPI DllMain(HINSTANCE module, DWORD reason, LPVOID) {
    if (reason == DLL_PROCESS_ATTACH) {
        const auto app = GetModuleHandleW(nullptr);
        poll = reinterpret_cast<Poll>(GetProcAddress(app, "ViceVisorPollV1"));
        snapshot = reinterpret_cast<Snapshot>(GetProcAddress(app, "ViceVisorRideV1"));
        if (poll) scriptRegister(module, story);
    } else if (reason == DLL_PROCESS_DETACH && poll) {
        scriptUnregister(module);
    }
    return TRUE;
}
