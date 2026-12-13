#pragma once

struct Request {
    uint32_t id, op;
    uint64_t value;
    uint32_t flags, reserved;
};
static_assert(sizeof(Request) == 24 && offsetof(Request, flags) == 16);

int create(const Request& r, Ped p, Entity* spawned = nullptr) {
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
    const Vector3 at = ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(p, offset);
    const float heading = ENTITY::GET_ENTITY_HEADING(p);
    if (!std::isfinite(at.x) || !std::isfinite(at.y) || !std::isfinite(at.z) ||
        !std::isfinite(heading)) return 7;

    Entity out{};
    BOOL accepted = FALSE;
    switch (r.op) {
        case 1: accepted = spawnVehicle(r.value, at, heading, &out); break;
        case 2: accepted = spawnPed(r.value, at, std::fmod(heading + 180.f, 360.f), &out); break;
        case 3: accepted = spawnObject(r.value, at, &out); break;
        default: return 5;
    }
    if (!accepted || !out.valid() || !ENTITY::DOES_ENTITY_EXIST(out)) return 2;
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
