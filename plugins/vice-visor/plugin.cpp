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
            if (!p.valid()) result = 7;
            else if (r.reserved) result = 5;
            else if (r.op >= 1 && r.op <= 3) result = create(r, p);
            else result = r.flags ? 5 : controls.apply(r.op, r.value, p);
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
        if (poll) scriptRegister(module, story);
    } else if (reason == DLL_PROCESS_DETACH && poll) {
        scriptUnregister(module);
    }
    return TRUE;
}
