#pragma once

struct Request {
    uint32_t id, op;
    uint64_t value;
    uint32_t flags, reserved;
};
static_assert(sizeof(Request) == 24 && offsetof(Request, flags) == 16);

struct PedVisibility {
    unsigned checks = 0;
    unsigned elapsed_ms = 0;
    bool visible = false;
    bool ready = false;
};

// Shared by the synchronous single-ped path and the tick-driven storm.
// Zero means the caller should check the same handle on a later frame.
int poll_visibility(Ped ped, Ped player, PedVisibility& check, uint64_t started) {
    ++check.checks;
    check.elapsed_ms = static_cast<unsigned>(GetTickCount64() - started);
    if (!(ENTITY::DOES_ENTITY_EXIST(ped) & 0xff)) return 2;
    if (local_player() != player) return 7;
    check.visible = (ENTITY::IS_ENTITY_VISIBLE(ped) & 0xff) != 0;
    check.ready = (PED::IS_PED_READY_TO_RENDER(ped) & 0xff) != 0;
    if (check.visible && check.ready) return 1;
    if (check.elapsed_ms >= 2000 || check.checks >= 41) return 11;
    if (!check.visible) ENTITY::SET_ENTITY_VISIBLE(ped, TRUE);
    return 0;
}

// The game streams out a new ped it does not own, which can leave an animal
// heard but never seen. Hold the newest few as mission entities, as Kerosene
// 9bdbe08 src/peds.cpp does, and hand the oldest back so they cannot pile up.
struct KeptPeds {
    static constexpr unsigned capacity = 8;
    Ped slots[capacity]{};
    unsigned next = 0;
    void keep(Ped ped, Ped player) {
        for (Ped held : slots) if (held == ped) return;
        ENTITY::SET_ENTITY_AS_MISSION_ENTITY(ped, TRUE, TRUE);
        Ped old = slots[next];
        slots[next] = ped;
        next = (next + 1) % capacity;
        if (old.valid() && old != player && ENTITY::DOES_ENTITY_EXIST(old))
            ENTITY::SET_ENTITY_AS_NO_LONGER_NEEDED(reinterpret_cast<Any>(&old));
    }
} kept_peds;

// Async creation can return a valid ped with its visibility flag still off.
// Only show the new handle. Wait on the script fiber, never the F10 thread.
// Visible means enabled for drawing, independent of the current camera angle.
int show_spawned_ped(Ped ped, Ped player, PedVisibility& check) {
    if (ped == player) return 2;
    if (local_player() != player) return 7;
    kept_peds.keep(ped, player);
    ENTITY::SET_ENTITY_VISIBLE(ped, TRUE);
    // A fixed frame count cuts the streaming window short on fast PCs.
    // Check on the next frame, then at 50 ms intervals for up to two seconds.
    const auto started = GetTickCount64();
    check = {};
    for (;;) {
        scriptWait(check.checks ? 50 : 0);
        if (const int result = poll_visibility(ped, player, check, started)) return result;
    }
}

// Correct only local height differences. Never use a terrain probe for
// indoor floor placement, where it could pick a roof or another level.
void adjust_terrain(Vector3& at) {
    Vector3 probe = at;
    probe.z += 4.f;
    alignas(16) float height[4]{}, normal[4]{};
    const BOOL hit = MISC::GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD(
        probe, reinterpret_cast<Any>(height), reinterpret_cast<Any>(normal));
    if ((hit & 0xff) && std::isfinite(height[0]) && std::fabs(height[0] - at.z) < 4.f)
        at.z = height[0];
}

int create(const Request& r, Ped p, Entity* spawned = nullptr, PedVisibility* visibility = nullptr) {
    // Low bits choose forward / left / right. Bits 2-3 select spacing.
    const unsigned side = r.flags & 3;
    const unsigned space = (r.flags >> 2) & 3;
    const bool enter = (r.flags & 16) != 0;
    if (!r.value || r.flags >= 32 || side == 3 || space == 3 ||
        (enter && r.op != 1)) return 5;
    if (!PED::IS_PED_ON_FOOT(p)) return 4;
    constexpr float metres[] = {5.f, 8.f, 12.f};
    const float d = metres[space];
    const Vector3 offset{side == 1 ? -d : side == 2 ? d : 0.f, side ? 0.f : d, 0.f, 0.f};
    Vector3 at = ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(p, offset);
    const float heading = ENTITY::GET_ENTITY_HEADING(p);
    if (!std::isfinite(at.x) || !std::isfinite(at.y) || !std::isfinite(at.z) ||
        !std::isfinite(heading)) return 7;

    // A horizontal offset on a rising trail can put a small animal underground.
    // Correct only local height differences. Ignore distant roofs and failed probes.
    if (r.op == 2) adjust_terrain(at);
    Entity out{};
    BOOL accepted = FALSE;
    switch (r.op) {
        case 1: accepted = spawnVehicle(r.value, at, heading, &out); break;
        // Headings are radians in this game (ViceHook v0.9.0 docs/lua-api.md).
        // Adding 180 turned the ped about 233 degrees, never to face the player.
        case 2: accepted = spawnPed(r.value, at, heading + 3.14159265f, &out); break;
        case 3: accepted = spawnObject(r.value, at, &out); break;
        default: return 5;
    }
    if (!accepted || !out.valid() || !ENTITY::DOES_ENTITY_EXIST(out)) return 2;
    if (r.op == 2) {
        PedVisibility local{};
        const int result = show_spawned_ped(out, p, visibility ? *visibility : local);
        if (result != 1) return result;
    }
    if (spawned) *spawned = out;
    // A spawn can yield across game frames. Recheck before taking the seat.
    if (enter) {
        if (local_player() != p || !PED::IS_PED_ON_FOOT(p) ||
            VEHICLE::GET_PED_IN_VEHICLE_SEAT(out, -1).valid()) return 8;
        PED::SET_PED_INTO_VEHICLE(p, out, -1);
        scriptWait(0);
        if (local_player() != p || PED::GET_VEHICLE_PED_IS_USING(p, FALSE) != out) return 8;
    }
    return 1;
}
