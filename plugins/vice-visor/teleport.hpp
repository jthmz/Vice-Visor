#pragma once

// The plugin's existing live driver check. Used only for previewing GPS.
Vehicle driven_vehicle(Ped p);

// Offline story thread only. The runner selects a command, never a coordinate.
namespace travel {
enum Command : uint64_t {
    Waypoint, Return, Mark, Visit, Once, Every, Stop, Queue, Next, Clear,
    MarkRunUp = 10, VisitRunUp = 11, ForwardStep = 12, ReturnToStart = 13,
    Objective = 14, NextObjective = 15,
    MarkHome = 16, VisitHome = 17, MarkMeetup = 18, VisitMeetup = 19,
    MarkStunt = 20, VisitStunt = 21, UndoTrip = 22,
    FirstLandmark = 23, LastLandmark = 33
};
enum Result : int {
    Arrived = 1, Unsupported = 2, Invalid = 5, NotReady = 44, NoWaypoint = 45,
    NoReturn = 46, NoPin = 47, NoLanding = 48, Changed = 49, Saved = 50,
    Unconfirmed = 51, AlreadyHere = 52, OnceReady, EveryReady, Stopped, Queued, Cleared,
    Full, Empty, Duplicate, NoMapEvents, StopFirst, Expired, NoObjective = 64,
    ObjectiveReady = 90, ObjectiveLevel = 95
};

// The runner reports map activity only. No waypoint, save, ped handle or
// camera pointer ever crosses this interface. 0 unavailable, odd unsettled.
using Monitor = uint64_t (*)(uint32_t mode, uint32_t stops, int outcome);
inline Monitor monitor = nullptr;

// Optional detail for the following result 44. Older runners ignore modes
// above 3. In this mode the second field is the request ID (0 for auto),
// and the third is a reason only. Never pass text, coordinates or handles.
constexpr uint32_t refusal_hint = 0x54504831u; // TPH1
enum class DepartureHint : int { GameplayCamera = 1, Indoors = 2, ExteriorUnknown = 3 };

inline bool valid(Vector3 v) {
    return std::isfinite(v.x) && std::isfinite(v.y) && std::isfinite(v.z) &&
        std::abs(v.x) < 100000.f && std::abs(v.y) < 100000.f && std::abs(v.z) < 2000.f;
}
inline float distance(Vector3 a, Vector3 b) {
    return std::hypot(a.x - b.x, a.y - b.y);
}

// Fixed outdoor search centers only. Commands 23-26 follow Vice Life's
// STREET_GUIDE. 27-33 use the doorway XYZs from Kerosene 0.14.1-alpha by
// ACDevkit and contributors (MIT, third-party/kerosene/LICENSE), omitting
// headings. https://github.com/ACDevkit/Kerosene/blob/v0.14.1-alpha/data/locations_surveyed.txt
// Never treat a survey, a saved checkpoint or a marker as proof of a floor.
inline const Vector3 landmark_centers[] = {
    {180.f, 1166.f, 2.8f},           // Waterfront approach
    {40.f, 1129.f, 3.f},             // Rivo Bridge east ramp
    {-290.f, 1016.f, 2.1f},          // Rivo Bridge west exit
    {-466.72f, 1232.15f, 3.91f},     // Vice City Heights entrance
    {-1077.47f, -1303.59f, 2.74f},   // Grand Majestic Aparthotel
    {1941.14f, 1154.59f, 4.14f},     // Eden Grove / The Atoll
    {1914.60f, 414.80f, 6.14f},      // Sunlite Motel
    {-2787.78f, 4520.15f, 22.86f},   // Big Day Motel
    {-6105.68f, 4371.84f, 15.34f},   // Easy Inn Motel
    {-5141.28f, -3120.52f, 2.78f},   // Plaza Island Motel
    {-1778.33f, -512.96f, 2.99f},    // X Hotel
};
static_assert(sizeof(landmark_centers) / sizeof(landmark_centers[0]) == LastLandmark - FirstLandmark + 1);
inline bool landmark(uint64_t command) {
    return command >= FirstLandmark && command <= LastLandmark;
}

// A doorway or GPS endpoint can snap to an interior floor or a distant
// path. Search the surrounding pavement, revisiting the center as collision
// streams in. These are path queries, never landings.
inline Vector3 path_probe(Vector3 center, unsigned index) {
    constexpr float offsets[][2] = {
        {0,0}, {3,0}, {-3,0}, {0,3}, {0,-3},
        {2,2}, {-2,-2}, {2,-2}, {-2,2},
        {0,0}, {6,0}, {-6,0}, {0,6}, {0,-6},
        {4.25f,4.25f}, {-4.25f,-4.25f}, {4.25f,-4.25f}, {-4.25f,4.25f},
        {5.5f,2.5f}, {-5.5f,-2.5f}, {5.5f,-2.5f}, {-5.5f,2.5f},
        {2.5f,5.5f}, {-2.5f,-5.5f}, {2.5f,-5.5f}, {-2.5f,5.5f}
    };
    const auto& delta = offsets[index % (sizeof(offsets) / sizeof(offsets[0]))];
    return {center.x + delta[0], center.y + delta[1], center.z};
}

// Game 1.0.2.1, ragetools/vi-natives a8b3491, natives/PATH/
// _StopRouteInGpsSlot.md and _GetPointOfRouteInGpsSlot.md. The game's
// GET_GPS_BLIP_ROUTE_FOUND reads slot 1. Slot 0 belongs to the personal
// waypoint (VISE v0.5.2 docs/gps-route.md). Never scan other scripts' slots.
namespace objective {
constexpr int slot = 1;
constexpr uint64_t render = 0xA6B3CD9B125884DCull; // _GET_RENDER_ROUTE_IN_GPS_SLOT
constexpr uint64_t pending = 0x985F76BAEAD4B959ull; // _IS_PENDING_ROUTE_IN_GPS_SLOT
constexpr uint64_t count = 0x5A9D873E78161EBAull; // _GET_POINTS_COUNT_OF_ROUTE_IN_GPS_SLOT
constexpr uint64_t point = 0xD60E129B40A3CD50ull; // _GET_POINT_OF_ROUTE_IN_GPS_SLOT

// Optional GPS1 monitor mode. A zero state asks whether F10 wants a
// preview. Old runners return zero. Send only state and straight-line
// distance, never a destination that could be used for a later jump.
constexpr uint32_t preview_mode = 0x47505331u;
enum class Preview : uint32_t {
    Unavailable = 1, OnFoot, Absent, Pending, Hidden, Incomplete, NoLevel, Found, Vehicle = 9
};

// Optional display only. A guest status of 4 also covers transitions,
// passengers and other states that cannot identify a parked driver.
inline bool parked_driver(Ped p) {
    if ((PED::IS_PED_ON_FOOT(p) & 0xff) || (PED::IS_PED_GETTING_INTO_A_VEHICLE(p) & 0xff))
        return false;
    constexpr uint64_t required[] = {
        0xE5D157829F6B52FEull, 0xD1F0E9882BD42914ull, // vehicle in use, entity exists
        0xA03313B33C26950Bull, 0x8F49AC9944BF22DDull, // vehicle type, driver seat
        0x86DCF03D57F755E2ull, 0x9FEA8FB799F9C643ull  // sitting, exiting transport
    };
    for (auto key : required) if (!nativeExists(key)) return false;
    const auto car = driven_vehicle(p);
    if (!car.valid() || !(PED::IS_PED_SITTING_IN_VEHICLE(p, car) & 0xff) ||
        (AITRANSPORT::IS_PED_EXITING_TRANSPORT(p, car) & 0xff)) return false;
    const float speed = ENTITY::GET_ENTITY_SPEED(car);
    return speed >= 0.f && speed < .1f;
}

// Optional diagnostic only. Sample all slot-1 flags independently, even
// during calculation. A nonzero count can belong to a previous route.
// Never read points here or feed these observations into travel decisions.
inline void observe_gps(uint64_t now, int play) {
    if (play != 1 && play != 4) return;
    // The story thread owns this budget across player and session resets.
    static uint64_t next = 0;
    static unsigned samples = 0;
    if (samples >= 60 || now < next) return;
    wchar_t flag[2]{};
    if (GetEnvironmentVariableW(L"VICE_VISOR_GPS_OBSERVE", flag, 2) != 1 || flag[0] != L'1') return;
    next = now + 1000;
    const unsigned found = PATHFIND::GET_GPS_BLIP_ROUTE_FOUND() & 0xff;
    const unsigned calculating = vh::invoke<int>(pending, slot) & 0xff;
    const unsigned visible = vh::invoke<int>(render, slot) & 0xff;
    const int points = vh::invoke<int>(count, slot);
    char line[144]{};
    std::snprintf(line, sizeof(line),
        "Vice Visor / Teleport / GPS1 %u/60 foot=%d found=0x%02x pending=0x%02x render=0x%02x points=%d",
        ++samples, play == 1 ? 1 : 0, found, calculating, visible, points);
    logLine(line);
}

struct Reading {
    const char* issue = nullptr;
    Result failure = NoObjective;
    bool absent = false;
    Preview preview = Preview::Incomplete;
};
inline Reading read(Vector3& at, bool arming = false) {
    if (!(PATHFIND::GET_GPS_BLIP_ROUTE_FOUND() & 0xff)) {
        // A route being calculated at arm time might already belong to the
        // current objective. Do not treat that slot as an empty baseline.
        if (arming && (vh::invoke<int>(pending, slot) & 0xff))
            return {"objective route pending", NoObjective, false, Preview::Pending};
        return {"no objective GPS route", NoObjective, true, Preview::Absent};
    }
    if (vh::invoke<int>(pending, slot) & 0xff)
        return {"objective route pending", NoObjective, false, Preview::Pending};
    if (!(vh::invoke<int>(render, slot) & 0xff))
        return {"objective route hidden", NoObjective, false, Preview::Hidden};
    const int points = vh::invoke<int>(count, slot);
    if (points < 2) return {"objective route incomplete"};
    // The index is passed by reference. The native bounds-checks it and
    // writes one 16-byte vector. Use only the final road point as a search
    // center. The player's actual landing still needs a checked pedestrian path.
    alignas(16) int index[4]{points - 1};
    alignas(16) Vector3 end{100000.f, 100000.f, 5000.f};
    if (!(vh::invoke<int>(point, slot, index, &end) & 0xff) || (end.x == 0 && end.y == 0))
        return {"invalid objective route endpoint"};
    // A flat XY route can supply zero for every Z. A real sea-level point
    // is indistinguishable, so decline both. The sentinel also catches an
    // incomplete vector write. Never use the route height for placement.
    if (!std::isfinite(end.z) || end.z == 0.f || std::abs(end.z) >= 2000.f)
        return {"objective route height unavailable", ObjectiveLevel, false, Preview::NoLevel};
    if (!valid(end)) return {"invalid objective route endpoint"};
    at = end;
    return {nullptr, NoObjective, false, Preview::Found};
}
inline bool same_level(float floor_z, float route_z) {
    // Allow the nearby path to slope away from the road, but reject a
    // different deck even if both paths share the same horizontal point.
    return std::abs(floor_z - route_z) <= 3.f;
}
inline bool changed(Vector3 a, Vector3 b) {
    return distance(a, b) > .1f || std::abs(a.z - b.z) > .1f;
}

// Slot 1 gives us a road endpoint, not a mission ID. Ignore small shifts
// around the old destination, including a disappearing and returning route.
struct Watch {
    Vector3 original{}, candidate{};
    bool had_route = false, tracking = false;
    uint64_t sample_at = 0, since = 0;

    enum class State { Waiting, Settled, NoLevel };
    State sample(uint64_t now, Ped p) {
        if (now < sample_at) return State::Waiting;
        if (now - sample_at > 500) tracking = false; // stalled or paused
        sample_at = now + 250;
        Vector3 end{};
        const auto reading = read(end);
        if (reading.issue && reading.failure == ObjectiveLevel) return State::NoLevel;
        if (reading.issue || (had_route && distance(original, end) < 15.f)) {
            tracking = false;
            return State::Waiting;
        }
        const float speed = ENTITY::GET_ENTITY_SPEED(p);
        if (!(speed >= 0.f && speed < .35f)) {
            tracking = false;
            return State::Waiting;
        }
        if (!tracking || changed(end, candidate)) {
            candidate = end;
            tracking = true;
            since = now;
        }
        return now - since >= 1000 ? State::Settled : State::Waiting;
    }
};
} // namespace objective

inline bool supported(uint64_t command) {
    constexpr uint64_t required[] = {
        0x6F9A64F38E2B40A7ull, 0xAD6886E212DF34E0ull, // loading, character switch
        0x6BB683FC651CCE47ull, // active story character
        0xB7CB1BED799F158Eull, 0x0430B50DC8065BD9ull, // gameplay camera, fade
        0x787C014AF7A11514ull, // a game teleport is already active
        0x7736AFC7CCE82124ull, 0x4C80A64DFE011982ull, 0xA8DDB87144F9D4D4ull,
        0xA7E3A4AAB81B1688ull, 0xB68DFF497791C813ull, 0x53BB98DC221A3EDAull,
        0x805BFB3500369134ull, 0x5ACC207E04945AEFull, 0x6C660BB25792A0F9ull,
        0x9CE61954D5D63565ull, 0x5D9D3FC0230C96F5ull, // floor and water
        0x9D5FCC36F5C8DF0Eull, 0xEC63BA54940423B9ull, // collision
        0xBC7CEFEA7DA35C12ull, // occupied space
        0xA3B96F8F322C9361ull, 0xDE705969AFAB2E5Aull, // interior
        0x53E25C7ADC65CCAEull // SET_ENTITY_COORDS_NO_OFFSET
    };
    for (auto key : required) if (!nativeExists(key)) return false;
    // The same story gameplay gates used for guest checks cover cutscenes,
    // character switches, pause and loss of play. They cannot classify missions.
    if (landmark(command))
        return guests::gameplay_supported() && nativeExists(0x75BE663549E37178ull) &&
            nativeExists(0x03AC94F6EDA40B54ull); // pedestrian path and traffic lanes
    if (command == Objective || command == NextObjective)
        return guests::gameplay_supported() &&
            nativeExists(0x41605FF979625534ull) && nativeExists(objective::render) &&
            nativeExists(objective::pending) && nativeExists(objective::count) &&
            nativeExists(objective::point) && nativeExists(0x75BE663549E37178ull) &&
            nativeExists(0x03AC94F6EDA40B54ull); // keep road endpoints out of traffic
    if (command == ForwardStep)
        return nativeExists(0xA44F6468DBED263Full) && nativeExists(0x03AC94F6EDA40B54ull); // forward, road
    if (command == MarkRunUp || command == VisitRunUp)
        return nativeExists(0x91D0AAF83DCF226Aull) && nativeExists(0xBA3B9AE430D463F9ull); // get/set heading
    return (command != Waypoint && command != Once && command != Every &&
            command != Queue && command != Next) ||
        (nativeExists(0x3954A11BDFD4E440ull) && nativeExists(0x3C0878C4D64CF2F8ull) &&
         nativeExists(0x75BE663549E37178ull)); // pedestrian path for an unvisited waypoint
}
// Report the failing guard once per request. Keep positions and handles private.
inline int rejected(Result code, const char* reason) {
    char line[128]{};
    std::snprintf(line, sizeof(line), "Vice Visor / Teleport / result %d / %s", int(code), reason);
    logLine(line);
    return code;
}
inline bool player_transition() {
    return (DLC::GET_IS_LOADING_SCREEN_ACTIVE() & 0xff) ||
           (STREAMING::IS_PLAYER_SWITCH_IN_PROGRESS() & 0xff);
}
inline uint32_t story_character() {
    return static_cast<uint32_t>(PLAYER::VI_GET_PLAYER_CHARACTER_HASH(0));
}
// A null reason means the sample passed. Check the same player after each yield.
inline const char* departure_issue(Ped p, Vector3& at, const Request* initial = nullptr) {
    // A later sample can instead mean Changed or Unconfirmed. Only annotate
    // a refusal before streaming or moving the player.
    const auto explain = [initial](DepartureHint detail, const char* reason) {
        if (initial && monitor) monitor(refusal_hint, initial->id, static_cast<int>(detail));
        return reason;
    };
    if (!p.valid() || local_player() != p) return "player changed";
    if (player_transition()) return "loading or switching character";
    if (!(CAM::IS_GAMEPLAY_CAM_RENDERING() & 0xff))
        return explain(DepartureHint::GameplayCamera, "gameplay camera");
    if (!(CAM::IS_SCREEN_FADED_IN() & 0xff)) return "screen fade";
    if (PLAYER::IS_PLAYER_TELEPORT_ACTIVE() & 0xff) return "game teleport active";
    if (PED::IS_PED_DEAD_OR_DYING(p, FALSE) & 0xff) return "dead or dying";
    if (!(PED::IS_PED_ON_FOOT(p) & 0xff)) return "not on foot";
    if (PED::IS_PED_GETTING_INTO_A_VEHICLE(p) & 0xff) return "entering vehicle";
    if (PED::IS_PED_RAGDOLL(p) & 0xff) return "ragdoll";
    if (ENTITY::IS_ENTITY_IN_AIR(p) & 0xff) return "airborne";
    if (ENTITY::IS_ENTITY_IN_WATER(p) & 0xff) return "in water";
    // As in the bike lab, the generic bit can be clear for a visible entity.
    // The script flag must independently confirm this same player on every sample.
    if (!(ENTITY::IS_ENTITY_VISIBLE(p) & 0xff)) {
        if (!nativeExists(0x1880CDE50DEC38DBull) ||
            !(ENTITY::IS_ENTITY_VISIBLE_TO_SCRIPT(p) & 0xff)) return "player visibility";
        if (initial) logLine("Vice Visor / Teleport / script visibility");
    }
    const float speed = ENTITY::GET_ENTITY_SPEED(p);
    if (!(speed >= 0 && speed < .35f)) return "player speed";
    at = ENTITY::GET_ENTITY_COORDS(p, FALSE);
    if (!valid(at)) return "invalid player position";
    const auto site = life::site(p, at);
    if (site == life::Inside) return explain(DepartureHint::Indoors, "indoors");
    if (site != life::Outside) return explain(DepartureHint::ExteriorUnknown, "unconfirmed exterior");
    return nullptr;
}
inline bool waypoint(Vector3& at) {
    if (!(HUD::IS_WAYPOINT_ACTIVE() & 0xff)) return false;
    at = MAP::_GET_WAYPOINT_COORDS();
    return valid(at) && (at.x != 0 || at.y != 0);
}
// A fixed horizontal step follows the character, independent of the camera
// and any map route. The landing probe supplies the actual floor height.
inline bool ahead(Ped p, Vector3 start, Vector3& at) {
    const auto f = ENTITY::GET_ENTITY_FORWARD_VECTOR(p);
    if (!valid(f) || std::abs(f.z) > .25f ||
        std::abs(f.x*f.x + f.y*f.y + f.z*f.z - 1.f) > .02f) return false;
    const float scale = 8.f / std::hypot(f.x, f.y);
    at = {start.x + scale*f.x, start.y + scale*f.y, start.z};
    return valid(at);
}

// Probe the floor directly below a standing player or navigation point.
// Never use a marker's altitude, or guess a root height for a different body.
inline const char* ground_issue(Vector3 probe, float& floor_z) {
    probe.z += .45f;
    alignas(16) float height[4]{-5000.f}, normal[4]{}, water[4]{5000.f};
    if (!(MISC::GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD(
        probe, reinterpret_cast<Any>(height), reinterpret_cast<Any>(normal)) & 0xff)) return "no ground hit";
    const float norm = normal[0]*normal[0] + normal[1]*normal[1] + normal[2]*normal[2];
    if (!std::isfinite(norm) || std::abs(norm - 1.f) > .03f) return "invalid ground normal";
    if (normal[2] < .9f) return "steep ground";
    if (!std::isfinite(height[0]) || std::abs(height[0]) >= 2000.f) return "invalid floor height";
    if ((WATER::GET_WATER_HEIGHT_NO_WAVES(probe, reinterpret_cast<Any>(water)) & 0xff) &&
        (!std::isfinite(water[0]) || water[0] >= height[0] - .1f)) return "water over floor";
    floor_z = height[0];
    return nullptr;
}
// Short hops, landmarks and roadside markers share a dry, level off-road footprint.
inline const char* verge_issue(float z, Vector3& nav) {
    nav.z = z + .1f;
    if (PATHFIND::IS_POINT_ON_ROAD(nav, {}) & 0xff) return "traffic lane";
    constexpr float edge[][2] = {{.72f,0}, {-.72f,0}, {0,.72f}, {0,-.72f}};
    for (const auto& d : edge) {
        Vector3 sample{nav.x + d[0], nav.y + d[1], nav.z};
        float h;
        if (ground_issue(sample, h) || std::abs(h - z) > .12f ||
            (PATHFIND::IS_POINT_ON_ROAD(sample, {}) & 0xff) ||
            INTERIOR::GET_INTERIOR_AT_COORDS(sample) != 0 ||
            INTERIOR::GET_INTERIOR_FROM_COLLISION(sample) != 0) return "uneven or blocked verge";
    }
    return nullptr;
}
inline const char* footprint_issue(float origin_floor, Vector3& nav) {
    nav.z = origin_floor + 2.f;
    if (!valid(nav) || !(ENTITY::HAS_COLLISION_LOADED_AROUND_POSITION(nav) & 0xff))
        return "verge unloaded";
    float z;
    if (const char* reason = ground_issue(nav, z)) return reason;
    if (std::abs(z - origin_floor) > 2.f) return "verge elevation";
    return verge_issue(z, nav);
}
// Some highway shoulders have collision and a level verge but no pedestrian
// paths. Try a single candidate per tick and sample its footprint again before use.
inline const char* shoulder_issue(Vector3 start, Vector3 target, float origin_floor, int attempt, Vector3& nav) {
    if (distance(start, target) > 90.f || !nativeExists(0x03AC94F6EDA40B54ull))
        return "no pedestrian path";
    constexpr float offsets[][2] = {
        {0,0}, {6,0}, {-6,0}, {0,6}, {0,-6}, {4.75f,4.75f}, {-4.75f,-4.75f},
        {4.75f,-4.75f}, {-4.75f,4.75f}, {3,0}, {-3,0}, {0,3}, {0,-3}
    };
    const auto& delta = offsets[(attempt / 2) % (sizeof(offsets) / sizeof(offsets[0]))];
    nav = Vector3{target.x + delta[0], target.y + delta[1], 0.f};
    return footprint_issue(origin_floor, nav);
}
// Collision alone need not bring in the pedestrian paths of a distant
// block. A manual map waypoint can request one too, only on a missing path.
// Never move streaming focus, freeze the player or replace an active load.
class PathLoad {
    bool attempted = false, owned = false;
    float map_grade = 0.f;
public:
    PathLoad() = default;
    PathLoad(const PathLoad&) = delete;
    PathLoad& operator=(const PathLoad&) = delete;

    // A scene request can succeed without ever streaming the block.
    // Never consult another script's load or assume a missing query passed.
    const char* pending() const {
        if (!owned) return "not owned";
        if (!nativeExists(0xA3F8F868F6F608E4ull)) return "status unavailable";
        return (STREAMING::IS_LOAD_SCENE_LOADED() & 0xff) ? nullptr : "pending";
    }
    float grade_hint() const { return map_grade; }
    void request(Vector3 at, uint64_t command) {
        if (attempted) return;
        attempted = true;
        if (!nativeExists(0x3888A0D530BA20AFull) || // IS_LOAD_SCENE_ACTIVE
            !nativeExists(0x40D0E830AEC0755Aull) || // NEW_LOAD_SCENE_START_SPHERE
            !nativeExists(0x63C1863CA574FEE6ull) || // NEW_LOAD_SCENE_STOP
            (STREAMING::IS_LOAD_SCENE_ACTIVE() & 0xff)) return;
        // A map pin can have a placeholder Z. An approximate floor is
        // useful for streaming and finding road nodes, never for landing.
        if (command == Waypoint) {
            if (nativeExists(0xB0D1AE7ACC9AEE5Cull)) {
                const float h = PATHFIND::GET_APPROX_FLOOR_FOR_POINT(at.x, at.y);
                if (h > 0.f && h <= 64.f) map_grade = h;
            }
            if (map_grade) at.z = map_grade;
            else if (!(at.z > 0.f && at.z <= 64.f)) at.z = 16.f;
        }
        owned = (STREAMING::NEW_LOAD_SCENE_START_SPHERE(at, 64.f, 0) & 0xff) != 0;
        if (command == Waypoint)
            logLine(owned ? "Vice Visor / Teleport / waypoint scene requested"
                          : "Vice Visor / Teleport / waypoint scene request declined");
        else if (command == Objective)
            logLine(owned ? "Vice Visor / Teleport / objective scene requested"
                          : "Vice Visor / Teleport / objective scene request declined");
        else
            logLine(owned ? "Vice Visor / Teleport / landmark scene requested"
                          : "Vice Visor / Teleport / landmark scene request declined");
    }
    void observe() {
        // Once the scene ends, any later load is someone else's.
        if (owned && !(STREAMING::IS_LOAD_SCENE_ACTIVE() & 0xff)) owned = false;
    }
    ~PathLoad() {
        observe();
        if (owned) STREAMING::NEW_LOAD_SCENE_STOP();
    }
};

enum class Surface { Visited, Path, Shoulder, Ahead, UnloadedPath, MissingPath, StreetPath, Curb, PinSweep };

// GET_SAFE_COORD_FOR_PED searches around XYZ, but a map marker need
// not contain a street height. Ask for a nearby road as a reference,
// never as a destination. ViceHook 0.9.0, PATHFIND; the 1, 3, FALSE
// query is also used in ACDevkit/Kerosene v0.14.1-alpha src/teleport.cpp.
inline const char* street_reference(Vector3 target, bool waypoint, const PathLoad& scene,
                                    Vector3& road, bool& direct) {
    if (!nativeExists(0x34DBCCABDC3002B3ull)) return "node native missing";
    if (!nativeExists(0x03AC94F6EDA40B54ull)) return "road test missing";
    if (waypoint && scene.grade_hint()) target.z = scene.grade_hint();
    else if (waypoint && !(target.z > 0.f && target.z <= 64.f)) target.z = 5.f;
    alignas(16) Vector3 output[2]{{100000.f, 100000.f, 5000.f}, {}};
    alignas(16) float heading[4]{};
    if (!(PATHFIND::GET_CLOSEST_VEHICLE_NODE_WITH_HEADING(
        target, reinterpret_cast<Any>(output), reinterpret_cast<Any>(heading), 1, 3.f, FALSE) & 0xff)) {
        // A confirmed pin on a public street can have loaded collision
        // but no vehicle nodes. Only survey that exact XY after our own
        // load completes. Never reinterpret a malformed or remote node.
        if (!waypoint || scene.pending()) return "node not returned";
        float grade;
        if (const auto* why = ground_issue({target.x, target.y, 66.f}, grade)) return why;
        if (!(grade > 0.f && grade <= 64.f)) return "street height unavailable";
        road = {target.x, target.y, grade};
        if (!(ENTITY::HAS_COLLISION_LOADED_AROUND_POSITION(road) & 0xff)) return "road collision unloaded";
        const Vector3 surface{road.x, road.y, grade + .1f};
        if (!(PATHFIND::IS_POINT_ON_ROAD(surface, {}) & 0xff)) return "pin not on road";
        if (INTERIOR::GET_INTERIOR_AT_COORDS(surface) || INTERIOR::GET_INTERIOR_FROM_COLLISION(surface))
            return "road indoors";
        direct = true;
        return nullptr;
    }
    road = output[0];
    if (!valid(road)) return "invalid node";
    if (road.z == 0.f) return "node missing height";
    if (distance(road, target) > (waypoint ? 32.f : 20.f)) return "node too distant";
    if (!waypoint && !objective::same_level(road.z, target.z)) return "node on different level";
    return nullptr;
}

inline Vector3 street_probe(Vector3 target, Vector3 road, bool waypoint, unsigned index) {
    // Keep mission probes at the endpoint. A map pin may be inside a
    // building, so also search around its street, including wider lanes.
    auto at = path_probe(waypoint && index >= 5 ? road : target, index);
    if (waypoint && index >= 18) {
        at.x = road.x + 1.5f * (at.x - road.x);
        at.y = road.y + 1.5f * (at.y - road.y);
    }
    at.z = road.z + .75f;
    return at;
}

// Independently prove the node sits on a loaded road and the proposed
// footprint is beside it at the same level. A low ray alone can hit the
// street under a roof, overpass or covered entrance. Require a second
// clear ground reading from above as well.
inline const char* street_issue(Vector3 road, Vector3 at, float floor_z, bool need_curb) {
    if (!(ENTITY::HAS_COLLISION_LOADED_AROUND_POSITION(road) & 0xff)) return "street collision unloaded";
    float grade, top;
    if (ground_issue(road, grade) || std::abs(grade - road.z) > 1.f ||
        std::abs(grade - floor_z) > 1.f) return "different street level";
    road.z = grade + .1f;
    if (!(PATHFIND::IS_POINT_ON_ROAD(road, {}) & 0xff)) return "unconfirmed road";
    if (ground_issue({at.x, at.y, floor_z + 12.f}, top) || std::abs(top - floor_z) > .12f)
        return "covered or stacked street";
    if (need_curb) {
        // Without pedestrian navigation, or outside the normal 7 m,
        // require the road boundary right beside this clear footprint.
        const float gap = distance(road, at);
        if (gap < 1.f || gap > 14.f) return "no nearby curb";
        const float step = gap <= 3.f ? 1.f : 3.f / gap;
        const Vector3 lane{at.x + step * (road.x - at.x), at.y + step * (road.y - at.y), floor_z + .2f};
        float lane_z;
        if (!(PATHFIND::IS_POINT_ON_ROAD(lane, {}) & 0xff) || ground_issue(lane, lane_z) ||
            std::abs(lane_z - floor_z) > .45f) return "no level curb";
    }
    return nullptr;
}

// A nearby saved pin can report an obstruction in the extra occupancy
// layer even on an open parking lot. Require physical clearance of both
// volumes independently. Only one asynchronous shape handle at a time.
struct PinSweep {
    static constexpr unsigned max_retries = 2;
    Vector3 base{};
    int handle = 0;
    uint32_t status = 0;
    unsigned polls = 0, retries = 0;
    bool started = false, upper = false;

    void log_status(unsigned retry = 0) const {
        char value[16] = "unavailable";
        if (polls) std::snprintf(value, sizeof(value), "0x%08X", unsigned(status));
        char suffix[32]{};
        if (retry) std::snprintf(suffix, sizeof(suffix), " / retry %u of %u", retry, max_retries);
        char line[128]{};
        std::snprintf(line, sizeof(line), "Vice Visor / Teleport / %s pin sweep / status %s / polls %u%s",
                      upper ? "upper" : "lower", value, polls, suffix);
        logLine(line);
    }

    const char* submit(Ped p, Vector3 at, bool& pending) {
        // Sweep down through the leg and torso volumes used below.
        // Trace all layers, ignoring the player and non-colliding shapes.
        const Vector3 high{at.x, at.y, at.z + 1.5f};
        const Vector3 low{at.x, at.y, at.z + (upper ? 1.4f : .6f)};
        polls = 0;
        handle = SHAPETEST::START_SHAPE_TEST_CAPSULE(high, low, upper ? 1.2f : .5f, -1, p, 4);
        if (handle <= 0) {
            log_status();
            return "pin collision check could not start";
        }
        // The caller yields one frame and rechecks the entire landing
        // before the first read, including after a replacement submission.
        pending = true;
        return nullptr;
    }

    const char* sample(Ped p, Vector3 at, bool& pending) {
        if (!started) {
            if (!nativeExists(0x7075537FD7A862E4ull) || !nativeExists(0xAEF704E212175383ull)) {
                log_status();
                return "pin collision checks unavailable";
            }
            started = true;
            base = at;
        }
        if (distance(base, at) > .01f || std::abs(base.z - at.z) > .01f)
            return "pin changed during collision check";
        if (!handle) return submit(p, at, pending);
        // ViceHook 0.9.0. Each output needs its own aligned vector-sized
        // storage. Distinguish untouched output from an explicit 0xff hit.
        constexpr uint64_t untouched = 0xa5a5a5a5a5a5a5a5ull;
        alignas(16) uint64_t hit[2]{untouched}, end[2]{}, normal[2]{}, entity[2]{};
        ++polls;
        status = SHAPETEST::GET_SHAPE_TEST_RESULT(handle, reinterpret_cast<Any>(hit),
            reinterpret_cast<Any>(end), reinterpret_cast<Any>(normal), reinterpret_cast<Any>(entity), FALSE);
        if (status == 1) {
            pending = true;
            return nullptr;
        }
        // A nonexistent handle on the first poll yields no sample. Submit
        // a fresh cast at this same height inside the original time budget.
        // Never retry a hit, a later invalid poll or an unknown status.
        if (status == 0 && polls == 1 && retries < max_retries &&
            (hit[0] == untouched || !(hit[0] & 0xff))) {
            log_status(++retries);
            return submit(p, at, pending);
        }
        if (status != 2 || hit[0] == untouched || (hit[0] & 0xff) == 0xff) log_status();
        if (status != 2) return "invalid pin collision result";
        if (hit[0] & 0xff) return upper ? "landing obstructed above floor / upper pin sweep"
                                       : "landing obstructed above floor / lower pin sweep";
        handle = 0;
        retries = 0;
        upper = !upper;
        pending = upper;
        return nullptr;
    }
};

inline const char* clearance_issue(Ped p, Vector3 root, float floor_z, bool nearby_pin, Surface& surface) {
    constexpr float radius = 1.2f;
    if (!(MISC::IS_POSITION_OCCUPIED(root, radius, FALSE, TRUE, TRUE, TRUE, FALSE, p, FALSE) & 0xff))
        return nullptr;
    // Only reconsider an occupied result where the full sphere could
    // intersect the verified floor, even on the steepest accepted slope.
    if ((root.z - floor_z) * .9f > radius) return "landing occupied";
    // Preserve the original clearance for cars and pedestrians, using the
    // same flags as scene::free_space. ViceHook leaves the extra flag unnamed.
    if (MISC::IS_POSITION_OCCUPIED(root, radius, FALSE, TRUE, TRUE, FALSE, FALSE, p, FALSE) & 0xff)
        return "landing occupied";
    // Retest with all flags at overlapping leg and torso heights. Both
    // spheres clear a plane even at the minimum allowed normal.z of .9.
    // This checks space above the floor, never changes the arrival height.
    const auto blocked = [&](float height, float size) {
        const Vector3 center{root.x, root.y, floor_z + height};
        return MISC::IS_POSITION_OCCUPIED(center, size, FALSE, TRUE, TRUE, TRUE, FALSE, p, FALSE) & 0xff;
    };
    if (blocked(.6f, .5f) || blocked(1.4f, radius)) {
        if (!nearby_pin) return "landing obstructed above floor";
        surface = Surface::PinSweep;
    }
    return nullptr;
}

inline const char* landing_issue(Ped p, Vector3 target, Vector3 probe, uint64_t command, float lift, float saved_floor,
                                 Vector3 start, float origin_floor, int attempt, Vector3& spot,
                                 Surface& surface, const Vector3* street = nullptr, bool direct = false) {
    // A walkable roadside shoulder may have no pedestrian navmesh. A pin
    // records the floor where this exact player already stood. Revalidate
    // that surface instead of snapping to an unrelated path across the road.
    alignas(16) Vector3 nav = target;
    surface = Surface::Visited;
    if (command == ForwardStep) {
        // Never shift a forward step sideways to get around a blocked landing.
        surface = Surface::Ahead;
        if (const char* why = footprint_issue(origin_floor, nav)) return why;
    } else if (command == Waypoint || command == Next || command == Objective || landmark(command)) {
        surface = Surface::Path;
        nav = Vector3{100000.f, 100000.f, 5000.f};
        const bool path = (PATHFIND::GET_SAFE_COORD_FOR_PED(probe, TRUE, reinterpret_cast<Any>(&nav), 0) & 0xff) != 0;
        if (street) {
            surface = path ? Surface::StreetPath : Surface::Curb;
            if (!path) nav = probe;
        } else if (!path) {
            if (landmark(command) || ((command == Objective || command == Waypoint) &&
                                      distance(start, target) > 90.f)) {
                surface = Surface::MissingPath;
                if (command == Waypoint) return "no pedestrian path";
                return command == Objective ? "no objective footpath" : "no landmark footpath";
            }
            if (const char* why = shoulder_issue(start, target, origin_floor, attempt, nav)) return why;
            surface = Surface::Shoulder;
        }
        // Always measure against the original destination, even when the
        // alternative probe itself is right beside the returned path.
        const float limit = street && !direct && command == Waypoint ? 25.f : 7.f;
        if (!valid(nav) || distance(target, nav) > limit) return "path outside target";
    }
    if (!(ENTITY::HAS_COLLISION_LOADED_AROUND_POSITION(nav) & 0xff)) {
        if (landmark(command) || command == Objective) surface = Surface::UnloadedPath;
        return "collision unloaded";
    }
    float floor_z;
    if (const char* issue = ground_issue(nav, floor_z)) return issue;
    if (surface == Surface::Visited && std::abs(floor_z - saved_floor) > .15f) return "saved floor changed";
    if (std::abs(floor_z - nav.z) > 1.5f) return "path height";
    if (street) {
        const bool curb = direct || surface == Surface::Curb || distance(nav, target) > 7.f;
        if (const char* why = street_issue(*street, nav, floor_z, curb)) return why;
        if (const char* why = verge_issue(floor_z, nav)) return why;
    } else if (landmark(command)) {
        if (std::abs(floor_z - target.z) > 1.5f) return "different landmark level";
        if (const char* why = verge_issue(floor_z, nav)) return why;
    } else if (surface == Surface::Path && (command == Objective || command == Waypoint)) {
        // A route point can be in a traffic lane. Require a clear verge
        // around every alternate path. Never use a personal waypoint's Z
        // for the floor, and keep the original objective level check below.
        if (distance(probe, target) > 0.f) {
            if (const char* why = verge_issue(floor_z, nav)) return why;
        } else if (command == Objective &&
                   (PATHFIND::IS_POINT_ON_ROAD({nav.x, nav.y, floor_z + .1f}, {}) & 0xff)) {
            return "objective path in traffic";
        }
    }
    nav.z = floor_z + lift;
    if (surface == Surface::Visited && std::abs(nav.z - target.z) > 1.f) return "different floor";
    if (INTERIOR::GET_INTERIOR_AT_COORDS(nav) != 0 ||
        INTERIOR::GET_INTERIOR_FROM_COLLISION(nav) != 0) return "landing overlaps interior";
    const bool nearby_pin = surface == Surface::Visited && distance(start, target) <= 20.f &&
        std::abs(origin_floor - saved_floor) <= 1.5f &&
        (command == Visit || command == VisitHome || command == VisitMeetup || command == VisitStunt);
    if (const auto* why = clearance_issue(p, nav, floor_z, nearby_pin, surface)) return why;
    spot = nav;
    return nullptr;
}

struct Session {
    Ped owner{};
    Vector3 pin{}, previous{}, first{};
    float pin_floor = 0, previous_floor = 0, first_floor = 0;
    bool marked = false, returned = false;
    // Home, Meetup and Stunt are labels for places the current player
    // stood. observe() clears all three along with the original session pin.
    struct NamedPin {
        Vector3 at{};
        float floor = 0;
        bool marked = false;
    } named[3]{};
    // An approach belongs to the same player and session as the personal
    // pin. Never write either one to the save or capture the bike itself.
    struct RunUp {
        Vector3 at{};
        float floor = 0, heading = 0;
        bool marked = false;
    } run_up{};
    Vector3 stops[8]{};
    uint32_t count = 0, mode = 0;
    uint64_t deadline = 0, visit = 0;
    Vector3 baseline{};
    bool had_marker = false;
    static constexpr uint32_t watch_objective = 3;
    objective::Watch route{};

private:
    uint32_t owner_character = 0;
    uint64_t next_preview = 0;
    void preview_objective(Ped p, bool trial) {
        if (!monitor) return;
        const auto now = GetTickCount64();
        if (now < next_preview) return;
        next_preview = now + 500;
        if (monitor(objective::preview_mode, 0, 0) != 1) return;
        using Preview = objective::Preview;
        auto state = Preview::Unavailable;
        int meters = 0;
        if (!trial && p.valid() && supported(Objective)) {
            const int play = guests::ready(p);
            objective::observe_gps(now, play);
            if (play == 4) state = Preview::OnFoot;
            if (play == 1 || (play == 4 && objective::parked_driver(p))) {
                const auto here = ENTITY::GET_ENTITY_COORDS(p, FALSE);
                if (valid(here)) {
                    Vector3 end{};
                    // Match the manual action. Only NextObjective needs to
                    // distinguish an empty baseline from a pending one.
                    const auto gps = objective::read(end).preview;
                    if (play == 1) state = gps;
                    if (gps == Preview::Found) {
                        if (play == 4) state = Preview::Vehicle;
                        meters = int(std::round(distance(here, end)));
                    }
                }
            }
        }
        monitor(objective::preview_mode, uint32_t(state), meters);
    }

    void remember_owner(Ped p, uint32_t character) {
        owner = p;
        owner_character = character;
    }
    // A transition seen during streaming can finish before observe() runs
    // again. Check the original lead even on the first trip, before binding.
    bool lost_player(Ped expected, uint32_t character, uint64_t automatic_visit) {
        if (local_player() != expected || player_transition() || story_character() != character) {
            *this = {};
            // tick() reports an automatic outcome itself. Preserve the previous
            // monitor mode until then so an objective keeps its own message.
            if (!automatic_visit) notify();
            return true;
        }
        return false;
    }

    // The runner can ask for one undo. Positions never cross the command
    // boundary and observe() retires them with this character's other pins.
    static constexpr uint32_t history_limit = 10;
    struct Departure {
        Vector3 at{};
        float floor = 0;
    } history[history_limit]{};
    uint32_t history_size = 0;

    void record_departure(Vector3 at, float floor) {
        if (history_size == history_limit) {
            for (uint32_t i = 1; i < history_limit; ++i) history[i - 1] = history[i];
            --history_size;
        }
        history[history_size++] = {at, floor};
    }

public:
    uint64_t notify(int outcome = 0) const {
        return monitor ? monitor(mode, count, outcome) : 0;
    }
    void cancel(int outcome = 0) {
        mode = 0;
        deadline = visit = 0;
        route = {};
        notify(outcome);
    }

    void observe(Ped p) {
        if (owner.valid() && (p != owner || player_transition() || story_character() != owner_character)) {
            const bool watching = mode == watch_objective;
            *this = {};
            notify(watching ? Expired : 0);
        }
    }
    int apply(const Request& r, Ped p) {
        if (r.value > LastLandmark || r.flags || r.reserved) return Invalid;
        if (r.value == Stop) { cancel(); return Stopped; }
        if (!supported(r.value)) return Unsupported;
        observe(p);
        if (mode == watch_objective || ((r.value == NextObjective || landmark(r.value)) && mode)) return StopFirst;
        if (r.value == Clear) { count = 0; notify(); return Cleared; }
        if (r.value == Queue) {
            if (mode) return StopFirst;
            if (!p.valid() || local_player() != p || player_transition()) return NotReady;
            if (count >= 8) return Full;
            Vector3 at{};
            if (!waypoint(at)) return NoWaypoint;
            if (count && distance(stops[count - 1], at) < 2.f) return Duplicate;
            stops[count++] = at;
            remember_owner(p, story_character());
            notify();
            return Queued;
        }
        if (r.value == Next && !count) return Empty;
        const int result = perform(r, p);
        if (r.value == Next && (result == Arrived || result == AlreadyHere)) {
            for (uint32_t i = 1; i < count; ++i) stops[i - 1] = stops[i];
            --count;
            notify();
        }
        return result;
    }
    // Consume each map visit once, even if the hero cannot move. Never
    // carry an unfulfilled jump into a later cutscene, mission or ride.
    void tick(Ped p, bool trial) {
        if (!mode) {
            preview_objective(p, trial);
            return;
        }
        observe(p);
        if (!mode) return;
        const auto now = GetTickCount64();
        if (trial || (mode != 2 && now >= deadline)) { cancel(Expired); return; }
        const auto stamp = notify();
        if (mode == watch_objective) {
            if (stamp != visit || guests::ready(p) != 1) { cancel(Changed); return; }
            const auto status = route.sample(now, p);
            if (status == objective::Watch::State::Waiting) return;
            if (status == objective::Watch::State::NoLevel) { cancel(ObjectiveLevel); return; }
            // Exactly one attempt. Failed landings never follow a later route.
            const int outcome = perform({0,55,Objective,0,0}, p, stamp);
            cancel(outcome);
            char line[96]{};
            std::snprintf(line, sizeof(line), "Vice Visor / Teleport / next objective / result %d", outcome);
            logLine(line);
            return;
        }
        if (!stamp) { cancel(Expired); return; }
        if ((stamp & 1) || stamp == visit) return;
        visit = stamp;
        Vector3 point{};
        if (!waypoint(point)) { had_marker = false; return; }
        if (had_marker && distance(baseline, point) < 2.f) return;
        baseline = point;
        had_marker = true;
        const auto outcome = perform({0,55,Waypoint,0,0}, p, stamp);
        if (mode == 1 || outcome == Unconfirmed) cancel(outcome);
        else notify(outcome);
        char line[96]{};
        std::snprintf(line, sizeof(line), "Vice Visor / Teleport / new marker / result %d / mode %u", outcome, mode);
        logLine(line);
    }
    int perform(const Request& r, Ped p, uint64_t automatic_visit = 0) {
        if (automatic_visit && r.value != Waypoint && r.value != Objective) return Invalid;
        Vector3 start{};
        if (const char* issue = departure_issue(p, start, &r)) return rejected(NotReady, issue);
        const auto character = story_character();
        if ((r.value == Objective || r.value == NextObjective) && guests::ready(p) != 1)
            return rejected(NotReady, "objective needs active gameplay");
        if (landmark(r.value) && guests::ready(p) != 1)
            return rejected(NotReady, "landmark needs active gameplay");
        float floor_z;
        if (const char* issue = ground_issue(start, floor_z)) return rejected(NotReady, issue);
        const float lift = start.z - floor_z;
        if (lift < -.05f || lift > 1.5f) return rejected(NotReady, "player height above floor");
        if (r.value == NextObjective) {
            route = {};
            const auto reading = objective::read(route.original, true);
            if (reading.issue && !reading.absent) return rejected(reading.failure, reading.issue);
            route.had_route = !reading.absent;
            mode = watch_objective;
            visit = notify();
            if (!visit || (visit & 1)) { cancel(); return NoMapEvents; }
            deadline = GetTickCount64() + 120000;
            remember_owner(p, character);
            return ObjectiveReady;
        }
        if (r.value == Once || r.value == Every) {
            mode = r.value == Once ? 1u : 2u;
            visit = notify();
            if (!visit || (visit & 1)) { cancel(); return NoMapEvents; }
            had_marker = waypoint(baseline);
            deadline = GetTickCount64() + 120000;
            remember_owner(p, character);
            return mode == 1 ? OnceReady : EveryReady;
        }
        // Each label has one explicit Save/Go pair. Only Save can replace it.
        NamedPin* label = r.value >= MarkHome && r.value <= VisitStunt
            ? &named[(r.value - MarkHome) / 2] : nullptr;
        if (r.value == Mark || r.value == MarkRunUp || (label && (r.value & 1) == 0)) {
            if (INTERIOR::GET_INTERIOR_AT_COORDS(start) != 0 ||
                INTERIOR::GET_INTERIOR_FROM_COLLISION(start) != 0)
                return rejected(NotReady, "pin overlaps interior");
            if (r.value == MarkRunUp) {
                const float heading = ENTITY::GET_ENTITY_HEADING(p);
                if (!std::isfinite(heading)) return rejected(NotReady, "invalid run-up heading");
                run_up = {start, floor_z, heading, true};
            } else if (label) {
                *label = {start, floor_z, true};
            } else {
                pin = start;
                pin_floor = floor_z;
                marked = true;
            }
            remember_owner(p, character);
            return Saved;
        }
        Vector3 target{};
        float saved_floor = 0;
        if (r.value == Waypoint) {
            if (!waypoint(target)) return NoWaypoint;
            if (automatic_visit && distance(target, baseline) > .1f) return Changed;
        } else if (r.value == Objective) {
            const auto reading = objective::read(target);
            if (reading.issue) return rejected(reading.failure, reading.issue);
            if (automatic_visit && objective::changed(target, route.candidate))
                return rejected(Changed, "objective candidate changed");
            char line[96]{};
            std::snprintf(line, sizeof(line), "Vice Visor / Teleport / objective GPS slot %d / %.0f m",
                          objective::slot, distance(start, target));
            logLine(line);
        } else if (landmark(r.value)) {
            target = landmark_centers[r.value - FirstLandmark];
        } else if (r.value == Next) {
            target = stops[0];
        } else if (r.value == ForwardStep) {
            if (!ahead(p, start, target)) return rejected(NotReady, "invalid facing");
        } else if (r.value == UndoTrip) {
            if (!history_size) return NoReturn;
            const auto& last_trip = history[history_size - 1];
            target = last_trip.at;
            saved_floor = last_trip.floor;
        } else if (r.value == Return || r.value == ReturnToStart) {
            if (!returned) return NoReturn;
            target = r.value == Return ? previous : first;
            saved_floor = r.value == Return ? previous_floor : first_floor;
        } else if (r.value == VisitRunUp) {
            if (!run_up.marked) return NoPin;
            target = run_up.at;
            saved_floor = run_up.floor;
        } else if (label) {
            if (!label->marked) return NoPin;
            target = label->at;
            saved_floor = label->floor;
        } else {
            if (!marked) return NoPin;
            target = pin;
            saved_floor = pin_floor;
        }
        // A bridge and the road below can share map coordinates. Keep the
        // return trip available after an objective jump between those decks.
        bool on_level = true;
        if (r.value == Objective) on_level = objective::same_level(floor_z, target.z);
        if (landmark(r.value)) on_level = std::abs(floor_z - target.z) <= 1.5f;
        if (r.value == Return || r.value == ReturnToStart)
            on_level = objective::same_level(floor_z, saved_floor);
        if (label || r.value == Visit || r.value == UndoTrip)
            on_level = std::abs(floor_z - saved_floor) <= .15f;
        if (on_level && distance(start, target) < 2.f) return AlreadyHere;
        const auto began = GetTickCount64();
        // Request streaming without relocating or freezing the character.
        // Require two consistent samples across a yield. Abort on any change.
        Vector3 last{};
        Surface last_surface{};
        PathLoad scene;
        PinSweep sweep;
        const bool manual_waypoint = r.value == Waypoint && r.id && !automatic_visit;
        bool waypoint_load = false, street_search = false, street_reported = false;
        Vector3 last_road{};
        bool last_direct = false;
        const char* road_failure = nullptr;
        const bool search_paths = landmark(r.value) || r.value == Objective ||
            (r.value == Waypoint && !automatic_visit && nativeExists(0x03AC94F6EDA40B54ull));
        unsigned probe_index = 0;
        bool seen = false;
        bool wrong_level = false;
        const char* issue = nullptr;
        for (int i = 0; i < 32 && GetTickCount64() - began < 3000; ++i) {
            if (automatic_visit && notify() != automatic_visit) return rejected(Changed, "map or focus changed");
            if (landmark(r.value) && guests::ready(p) != 1)
                return rejected(Changed, "landmark gameplay interrupted");
            if (waypoint_load && guests::ready(p) != 1)
                return rejected(Changed, "waypoint gameplay interrupted");
            if (r.value == Objective) {
                if (automatic_visit && GetTickCount64() >= deadline) return rejected(Expired, "objective watch expired");
                if (guests::ready(p) != 1) return rejected(Changed, "objective gameplay interrupted");
            }
            Vector3 now{}, check{}, spot{};
            if (const char* why = departure_issue(p, now)) return rejected(Changed, why);
            if (distance(start, now) > .35f || std::abs(start.z - now.z) > .35f)
                return rejected(Changed, "player moved");
            if (r.value == Waypoint && (!waypoint(check) || distance(check, target) > .1f))
                return rejected(Changed, "waypoint changed");
            if (r.value == Objective && i > 0) {
                const auto reading = objective::read(check);
                if (reading.issue) return rejected(Changed, reading.issue);
                if (objective::changed(check, target))
                    return rejected(Changed, "objective route changed");
            }
            if (r.value == ForwardStep && (!ahead(p, now, check) || distance(check, target) > .35f))
                return rejected(Changed, "facing changed");
            // One path query per tick. Hold a promising probe until its
            // second full check, within the original 32-tick / 3 s budget.
            Vector3 road{};
            bool direct = false;
            if (street_search) road_failure = street_reference(target, manual_waypoint, scene, road, direct);
            const bool street = street_search && !road_failure;
            if (street && !street_reported) {
                logLine(direct ? "Vice Visor / Teleport / verified road under waypoint" :
                        manual_waypoint ? "Vice Visor / Teleport / waypoint street reference found"
                                        : "Vice Visor / Teleport / objective street reference found");
                street_reported = true;
            }
            const auto probe = street ? street_probe(target, road, manual_waypoint && !direct, probe_index) :
                search_paths ? path_probe(target, probe_index) : target;
            auto stream = probe;
            if (manual_waypoint && !street && scene.grade_hint()) stream.z = scene.grade_hint();
            STREAMING::REQUEST_COLLISION_AT_COORD(stream);
            Surface surface{};
            issue = landing_issue(p, target, probe, r.value, lift, saved_floor,
                                  start, floor_z, i, spot, surface, street ? &road : nullptr, direct);
            // Poll inside the existing time budget, repeating all player,
            // ground and dynamic checks each tick. A partial sweep never
            // counts as a sample or replaces a different clearance method.
            if (sweep.started && (issue || surface != Surface::PinSweep))
                return rejected(NoLanding, issue ? issue : "pin occupancy changed");
            bool pending = false;
            if (!issue && surface == Surface::PinSweep) {
                const Vector3 base{spot.x, spot.y, spot.z - lift};
                if (const char* why = sweep.sample(p, base, pending)) return rejected(NoLanding, why);
                if (pending) issue = "pin collision check pending";
            }
            // Both path and shoulder landings include the player's lift.
            // Compare the independently sampled floor before accepting either.
            wrong_level = !issue && r.value == Objective && !objective::same_level(spot.z - lift, target.z);
            if (wrong_level) issue = "landing on different objective level";
            // A path sample cannot replace a shoulder check. A shifting
            // path loses its first sample before the next probe.
            const bool matched = !issue && seen && surface == last_surface &&
                (!street || (direct == last_direct && !objective::changed(road, last_road))) &&
                distance(last, spot) < .25f && std::abs(last.z - spot.z) < .15f;
            if (search_paths && !issue && seen && !matched)
                issue = landmark(r.value) ? "unstable landmark footpath" : "unstable route footpath";
            if (!issue) {
                if (on_level && distance(start, spot) < 2.f &&
                    (r.value != Objective || objective::same_level(start.z, spot.z))) return AlreadyHere;
                if (matched) {
                    ENTITY::SET_ENTITY_COORDS_NO_OFFSET(p, spot, FALSE, FALSE, FALSE, 0.f);
                    scriptWait(0);
                    if (lost_player(p, character, automatic_visit)) return Unconfirmed;
                    const auto at = ENTITY::GET_ENTITY_COORDS(p, FALSE);
                    if (!valid(at) || distance(spot, at) > 1.5f || std::abs(spot.z - at.z) > 1.5f)
                        return Unconfirmed;
                    if (r.value == UndoTrip) {
                        // Consume only on confirmed arrival. Do not turn the
                        // undo into a redo or change either Return point.
                        history[--history_size] = {};
                        return Arrived;
                    }
                    // Preserve the first departure across queued and manual jumps.
                    // Ordinary Return still toggles between the two most recent places.
                    if (!returned) {
                        first = start;
                        first_floor = floor_z;
                    }
                    previous = start;
                    previous_floor = floor_z;
                    remember_owner(p, character);
                    returned = true;
                    // Recheck after the yield. Never rotate a new player,
                    // a vehicle or someone who has started moving on arrival.
                    if (r.value == VisitRunUp) {
                        Vector3 arrived{};
                        if (const char* why = departure_issue(p, arrived)) return rejected(Unconfirmed, why);
                        ENTITY::SET_ENTITY_HEADING(p, run_up.heading);
                    }
                    record_departure(start, floor_z);
                    if (surface == Surface::PinSweep)
                        logLine("Vice Visor / Teleport / arrived at pin after collision sweeps");
                    else if (landmark(r.value)) {
                        char line[128]{};
                        std::snprintf(line, sizeof(line),
                            "Vice Visor / Teleport / landmark %u / %d queries / path %.2f m / floor delta %.2f m",
                            static_cast<unsigned>(r.value), i + 1, distance(target, spot), spot.z - lift - target.z);
                        logLine(line);
                    } else if (r.value == Objective) {
                        char line[144]{};
                        std::snprintf(line, sizeof(line),
                            "Vice Visor / Teleport / arrived near objective GPS endpoint / %d queries / path %.2f m / floor delta %.2f m",
                            i + 1, distance(target, spot), spot.z - lift - target.z);
                        logLine(line);
                    } else if (street) {
                        char line[128]{};
                        std::snprintf(line, sizeof(line),
                            "Vice Visor / Teleport / waypoint via %s / %d queries / offset %.2f m",
                            surface == Surface::Curb ? "checked curb" : "street path", i + 1, distance(target, spot));
                        logLine(line);
                    } else if (r.value == Waypoint || r.value == Next)
                        logLine(surface == Surface::Shoulder ? "Vice Visor / Teleport / arrived via roadside"
                                                            : "Vice Visor / Teleport / arrived via path");
                    return Arrived;
                }
                seen = true;
                last_surface = surface;
                last = spot;
                last_road = road;
                last_direct = direct;
            } else if (!pending) {
                seen = false;
                if ((surface == Surface::UnloadedPath || surface == Surface::MissingPath) &&
                    distance(start, target) > 90.f) {
                    // Never start an extra scene for an automatic map visit
                    // or a queued stop. Keep normal collision polling if
                    // the optional gameplay or streaming checks are absent.
                    if (manual_waypoint && !waypoint_load && guests::gameplay_supported()) {
                        if (guests::ready(p) != 1) return rejected(Changed, "waypoint gameplay interrupted");
                        waypoint_load = true;
                    }
                    if (r.value != Waypoint || waypoint_load) scene.request(target, r.value);
                    // No alternative on an obstructed path or an automatic
                    // marker. Leave time for the scene's ordinary nav first.
                    if (surface == Surface::MissingPath && i >= 2 &&
                        (waypoint_load || r.value == Objective)) street_search = true;
                }
                if (search_paths) ++probe_index;
            }
            // Only a live asynchronous cast needs polling on the next frame.
            scriptWait(sweep.handle > 0 ? 0 : 75);
            scene.observe();
            if (lost_player(p, character, automatic_visit))
                return rejected(Changed, "player or session changed");
        }
        if (road_failure) {
            const auto* wait = scene.pending();
            char line[160]{};
            std::snprintf(line, sizeof(line), "Vice Visor / Teleport / scene %s / %s / street %s",
                          wait ? wait : "loaded", scene.grade_hint() ? "grade hint" : "default Z", road_failure);
            logLine(line);
        }
        if (sweep.handle > 0) sweep.log_status();
        return rejected(wrong_level ? ObjectiveLevel : NoLanding, issue ? issue : "unstable landing");
    }
};
} // namespace travel
