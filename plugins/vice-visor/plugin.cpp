// Vice Visor, Joe Martin. Offline story mode only. This optional SDK plugin
// consumes requests from our executable, never from files or a network.
#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <main.h>
#include <natives.h>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <type_traits>
#include "controls.hpp"
#include "vitals.hpp"

namespace {
Ped local_player() {
    const Ped p = PLAYER::PLAYER_PED_ID();
    if (!p.valid() || !(ENTITY::DOES_ENTITY_EXIST(p) & 0xff) || (ENTITY::IS_ENTITY_DEAD(p) & 0xff)) return {};
    return p;
}

#include "spawn.hpp"
#include "marina.hpp"
#include "wildlife.hpp"
#include "loadouts.hpp"
#include "scenes.hpp"
#include "guests.hpp"
#include "spotlight.hpp"
#include "life.hpp"
#include "jason_stream.hpp"
#include "jason.hpp"
#include "story_cash.hpp"
#include "teleport.hpp"
#include "emoto.hpp"
#include "emoto_session.hpp"
#include "scooter_jets.hpp"

using Poll = Request (*)(uint32_t state, uint32_t finished, int result);
Poll poll = nullptr;
using Snapshot = uint32_t (*)(uint32_t id, uint64_t key, uint32_t style);
Snapshot snapshot = nullptr;
using Inspect = uint32_t (*)(uint32_t id, uint64_t key, uint32_t tune, uint32_t slot, uint32_t part);
Inspect inspect = nullptr;

// Optional return channel. Send only a current driver sample, never a
// passenger's speed or an on-foot movement override.
using Drive = void (*)(float mps, uint32_t power, uint32_t god);
Drive drive = nullptr;
emoto::FanDeck::Send fan_deck = nullptr;
emoto::ScooterJets::Renderer jets_send;
using SceneReport = void (*)(uint32_t bays, uint32_t tracked, uint32_t pending);
SceneReport scene_report = nullptr;
visor::StoryWeather::Bridge weather_bridge = nullptr;
life::Reporter life_report;
jason::Session clothes;
jason::Session mandy_clothes{true};
guests::Session guests_session;
story_cash::Session cash;
travel::Session travel_session;
emoto::Session bikes;

// ViceHook's BOOL results are meaningful in the low byte. Never count a
// passenger or a character entering a vehicle as an active driver.
Vehicle driven_vehicle(Ped p) {
    const Vehicle car = PED::GET_VEHICLE_PED_IS_USING(p, FALSE);
    if (car.valid() && (ENTITY::DOES_ENTITY_EXIST(car) & 0xff) &&
        (ENTITY::IS_ENTITY_A_VEHICLE(car) & 0xff) && VEHICLE::GET_PED_IN_VEHICLE_SEAT(car, -1) == p)
        return car;
    return {};
}

// Read the current character after any streaming yield. No yield between
// reading coordinates, checking the interior and publishing this sample.
void report_life() {
    const Ped p = local_player();
    if (p.valid() && !(PED::IS_PED_DEAD_OR_DYING(p, FALSE) & 0xff)) {
        const auto at = ENTITY::GET_ENTITY_COORDS(p, FALSE);
        if (scene::finite(at)) {
            const uint32_t mode = (PED::IS_PED_ON_FOOT(p) & 0xff) ? 1u :
                                  driven_vehicle(p).valid() ? 2u : 3u;
            life_report.send(p, at, mode);
            return;
        }
    }
    life_report.send({}, {}, 0);
}

void report(Ped p, const visor::Controls& controls, const visor::Vitals& vitals) {
    if (!drive) return;
    // A request also polls the dashboard before dispatch. Let the tune's
    // compatibility check return its normal error on a partial runtime
    // without calling a missing speed native here first.
    static const bool has_speed = nativeExists(0x5ACC207E04945AEFull);
    const uint32_t god = vitals.god_mode() ? 1u : 0u;
    if (has_speed && p.valid() && !(PED::IS_PED_ON_FOOT(p) & 0xff)) {
        const Vehicle car = driven_vehicle(p);
        if (car.valid()) {
            drive(ENTITY::GET_ENTITY_SPEED(car), controls.power_sample(), god);
            return;
        }
    }
    drive(0.f, 0, god);
}

// One request, one script tick. Read only the driver's current vehicle.
// Send fixed-width values so no game handle or array crosses into the runner.
int inspect_vehicle(const Request& r, Ped p, const visor::Controls& controls) {
    if (r.flags || r.value || r.reserved) return 5;
    if (!inspect) return 2; // Older runners don't expose the inspection channel.
    const auto car = PED::GET_VEHICLE_PED_IS_USING(p, FALSE);
    if (!car.valid() || car == p || !(ENTITY::DOES_ENTITY_EXIST(car) & 0xff)) return 3;
    if (!(ENTITY::IS_ENTITY_A_VEHICLE(car) & 0xff) ||
        VEHICLE::GET_PED_IN_VEHICLE_SEAT(car, -1) != p) return 6;
    const auto model = visor::PaintReport::model_key(car);
    if (!model || model == UINT64_MAX) return 10;
    uint32_t ids[512]{};
    const int count = getVehicleParts(car, ids, 512);
    if (count < 0 || count > 512) return 10;

    const auto tune = controls.selected_tune(p, car);
    if (!inspect(r.id, model, tune, 0, 0)) return 10;
    constexpr auto slot_of = visor::StreetTires::slot_of;
    const bool slots = nativeExists(slot_of) != 0;
    for (int i = 0; i < count; ++i) {
        const uint32_t part = ids[i];
        if (!part || part == UINT32_MAX) continue;
        const auto slot = slots ? vh::invoke<uint32_t>(slot_of, part) : 0u;
        if (!inspect(r.id, model, tune, slot == UINT32_MAX ? 0u : slot, part)) return 10;
    }
    return 1;
}

int dispatch(const Request& r, Ped p, visor::Controls& controls, visor::Vitals& vitals,
             scene::Scenes& scenes) {
    if (r.op == 53 || r.op == 54 || r.op == 56) return bikes.apply(r, p);
    if (r.op == 57) return clothes.apply(r, p);
    if (r.op == jason::mandy_op) return mandy_clothes.apply(r, p);
    if (r.op == guests::invite || r.op == guests::switch_check || r.op == guests::orders)
        return guests_session.apply(r, p, bikes.active(), false, weather_bridge);
    if (spotlight::handles(r.op)) return spotlight::apply(r, p);
    if (r.op == story_cash::op) {
        // Keep all other menu actions usable if the cash export is absent.
        const auto hook = GetModuleHandleW(L"ViceHook.dll");
        const auto run = hook ? reinterpret_cast<decltype(&addStoryCash)>(
            GetProcAddress(hook, "addStoryCash")) : nullptr;
        return cash.apply(r, p, GetTickCount64(), run);
    }
    if (!p.valid()) return 7;
    if (r.op == 55) return travel_session.apply(r, p);
    if (r.op == 23) return inspect_vehicle(r, p, controls);
    if (r.op == 41 || r.op == 42 || (r.op >= 50 && r.op <= 52))
        return scenes.apply(r, p, controls);
    if (r.reserved && (r.op != 1 || !visor::Controls::valid_style(r.reserved, r.value))) return 5;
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
        StreamReport stream{};
        // Only the explicit Garage scooter shortcut may set this bit.
        // Keep the ordinary creation and parking path, then use its actual
        // returned handle on this tick. A failed seat never queues a tune.
        const bool fan = r.op == 1 && (r.flags & visor::Controls::fan_spawn);
        Request spawn = r;
        if (fan) {
            if (!visor::Controls::valid_fan_spawn(r.value, r.flags, r.reserved)) return 5;
            spawn.flags &= ~visor::Controls::fan_spawn;
        }
        const int result = spawn.op == 1 && marina::watercraft(spawn.value)
            ? create_checked(spawn, p, &out, &check, marina::surface)
            : create_streamed(spawn, p, &out, &check, stream);
        if (fan && result == 1 && (spawn.flags & 16)) {
            if (local_player() != p) return 8;
            return controls.arm_spawned_fan(p, out);
        }
        if (stream.wildlife) {
            char data[160]{};
            std::snprintf(data, sizeof(data),
                "Vice Visor / request %u / wildlife %016llX / load %u ms / loaded %d / ped %d",
                r.id, static_cast<unsigned long long>(stream.key), stream.elapsed_ms, stream.loaded, stream.ped);
            logLine(data);
        }
        if (r.op == 2) {
            char info[160]{};
            std::snprintf(info, sizeof(info),
                "Vice Visor / request %u / ped model %016llX / checks %u / %u ms / visible %d / ready %d / result %d",
                r.id, static_cast<unsigned long long>(stream.key), check.checks, check.elapsed_ms,
                check.visible, check.ready, result);
            logLine(info);
        }
        if (r.reserved && (result == 1 || result == 8)) {
            if (local_player() != p) return 9;
            const auto fit = controls.restore(p, out, r.reserved, r.id, r.value);
            if (fit != visor::Controls::Fit::Accepted) return static_cast<int>(fit);
        }
        return result;
    }
    if (r.flags) return 5;
    if (r.op >= 32 && r.op <= 36) return vitals.apply(r.op, r.value, p);
    if (r.op >= 37 && r.op <= 39) return player_inventory(r.op, r.value, p);
    return controls.apply(r.op, r.value, p);
}

#ifdef VV_BUILD_ID
// Keep the same release marker in both binaries and in their startup logs.
#define VV_STRING_LITERAL(x) #x
#define VV_STRINGIFY(x) VV_STRING_LITERAL(x)
#endif

void story() {
    const bool supported = getHookVersion() == 0x000900 && getGameVersion() == 1794606036;
    visor::Controls controls;
    if (supported) controls.bind_weather(weather_bridge);
    emoto::FanDeck deck;
    emoto::ScooterJets jets;
    visor::Vitals vitals;
    scene::Scenes scenes;
    ULONGLONG next_sample = 0, next_scene = 0;
    uint32_t done = 0, photo_request = 0;
    int result = 0;
#ifdef VV_BUILD_ID
    logLine("VODKA-BUILD-ID:" VV_STRINGIFY(VV_BUILD_ID) ";");
#endif
    logLine(supported ? "Vice Visor / story controls connected" : "Vice Visor / unsupported runtime");
    for (;;) {
        if (!supported) {
            poll(2, 0, 0);
            scriptWait(500);
            continue;
        }
        const Ped p = local_player();
        const bool audition = guests_session.previewing();
        if (!audition) {
            travel_session.observe(p);
            clothes.observe(p);
            mandy_clothes.observe(p);
            guests_session.observe(p);
        }
        if (controls.complete_photo_clock(audition ? Ped{} : p, photo_request, done, result)) {
            char message[100]{};
            std::snprintf(message, sizeof(message), "Vice Visor / request %u / action 67 / result %d", done, result);
            logLine(message);
        }
        const Request r = poll(p.valid() ? 1u : 3u, done, result);
        done = 0;
        // The runner has a single outstanding request. If it replaces an
        // unfinished check, discard the sample before accepting new work.
        if (r.id && photo_request) {
            controls.cancel_photo_clock();
            photo_request = 0;
        }
        if (audition || (r.id && r.op == guests::audition)) {
            // While the guest has control, never tick a player's other
            // effects, trigger automatic travel, spawn, or prune the actor.
            if (r.id) {
                done = r.id;
                result = guests_session.apply(r, p, bikes.active(),
                    travel_session.mode || scenes.storm.owner.valid() || vitals.active(), weather_bridge);
                char message[100]{};
                std::snprintf(message, sizeof(message), "Vice Visor / request %u / action %u / result %d / cast %s",
                    r.id, r.op, result, guests_session.previewing() ? "return armed" : "off");
                logLine(message);
            }
            if (audition && (!r.id || r.op != guests::audition || r.value || r.flags || r.reserved)) {
                const int status = guests_session.watch_preview();
                if (status) logLine(status == 1 ? "Vice Visor / cast / returned to lead" :
                    status == 88 ? "Vice Visor / cast / back on lead, follow unconfirmed" :
                                   "Vice Visor / cast / return unconfirmed");
            }
            scriptWait(0);
            continue;
        }
        const auto broken_ride = bikes.broken_ride(p);
        controls.tick(p, bikes.ultra_trial(p), bikes.light_trial(p), bikes.ember_session(p), broken_ride);
        deck.tick(fan_deck, controls.fan_ride(), GetTickCount64());
        jets.tick(jets_send, controls.rocket_mount(), controls.rocket_thrust(), GetTickCount64(),
                  !controls.rocket_ride().valid(), controls.rocket_wings(), controls.rocket_burner());
        vitals.tick(p);
        const auto now = GetTickCount64();
        new_car_checks.tick(p, now);
        if (r.id || now >= next_sample) {
            report(p, controls, vitals);
            next_sample = now + 50;
        }
        if (r.id) {
            // A clothing check, like travel, must not interrupt the bike chain.
            const bool check_mix = (r.op == 57 || r.op == jason::mandy_op) &&
                (r.flags == jason::check_mix || r.flags == jason::check_store);
            const bool ready = r.op == 55 ? (!bikes.active() || r.value == travel::Stop)
                : check_mix ? !bikes.active()
                : r.op == guests::invite || r.op == guests::switch_check || r.op == guests::orders ||
                  spotlight::handles(r.op) || bikes.before_request(r.op);
            done = r.id;
            const auto started = GetTickCount64();
            const bool power_request = r.op == 13 || r.op == 22;
            result = !ready ? 39 : power_request && broken_ride.valid() ? 43 :
                dispatch(r, p, controls, vitals, scenes);
            if (r.op == 10 && result == 1 && broken_ride.valid()) bikes.repair_chain(p);
            const bool fan = r.op == 1 && (r.flags & visor::Controls::fan_spawn) && (r.flags & 16);
            if (r.op == 32 || r.op == 13 || fan) report(local_player(), controls, vitals);
            char status[100]{};
            if (r.op == 67 && r.value == 1 && result == visor::PhotoClock::arming) {
                photo_request = r.id;
                done = 0;
                std::snprintf(status, sizeof(status), "Vice Visor / request %u / action 67 / checking clock", r.id);
            } else if (r.op == 13 && result == 1 &&
                (r.value == visor::Controls::live_cvt || r.value == visor::Controls::extended_cvt))
                std::snprintf(status, sizeof(status), "Vice Visor / request %u / action 13 / result 1 / Bike CVT armed / %u mph assist",
                              r.id, controls.assist_mph());
            else if (r.op == 13 && result == 1 &&
                     (r.value == visor::Controls::fan_on || r.value == visor::Controls::fan_off))
                std::snprintf(status, sizeof(status), "Vice Visor / request %u / action 13 / result 1 / FAN-E 72V %s",
                              r.id, r.value == visor::Controls::fan_on ? "armed / 68 mph assist" : "off");
            else if (r.op == 13 && result == 1 &&
                     (r.value == visor::Controls::rocket_street || r.value == visor::Controls::rocket_grip))
                std::snprintf(status, sizeof(status), "Vice Visor / request %u / action 13 / result 1 / Boomazoom road rockets / %s",
                              r.id, r.value == visor::Controls::rocket_grip ? "Grip" : "Street");
            else if (r.op == 13 && result == 1 &&
                     (r.value == visor::Controls::rocket_on || r.value == visor::Controls::rocket_off))
                std::snprintf(status, sizeof(status), "Vice Visor / request %u / action 13 / result 1 / Boomazoom %s",
                              r.id, r.value == visor::Controls::rocket_on ? "flight armed" : "jets off");
            else if (r.op == 13 && result == 1)
                std::snprintf(status, sizeof(status), "Vice Visor / request %u / action 13 / result 1 / acceleration %s%.2fx",
                              r.id, r.value == 3 ? "Smooth " : r.value == 4 ? "Burst " : "", controls.power_multiplier());
            else if (fan && result == 1)
                std::snprintf(status, sizeof(status), "Vice Visor / request %u / action 1 / result 1 / FAN-E 72V armed / 68 mph assist", r.id);
            else if (r.op == jason::mandy_op)
                std::snprintf(status, sizeof(status), "Vice Visor / request %u / action 62 / result %d / Mandy %08X / %s",
                              r.id, result, static_cast<unsigned>(r.value), check_mix ? "check" : r.value ? "wear" : "restore");
            else if (r.op == 57)
                std::snprintf(status, sizeof(status), "Vice Visor / request %u / action 57 / result %d / Jason %08X",
                              r.id, result, static_cast<unsigned>(r.value));
            else if (r.op == 1 || r.op == 41)
                std::snprintf(status, sizeof(status), "Vice Visor / request %u / action %u / result %d / vehicle %llu ms / %016llX",
                              r.id, r.op, result, static_cast<unsigned long long>(GetTickCount64() - started),
                              static_cast<unsigned long long>(r.value));
            else
                std::snprintf(status, sizeof(status), "Vice Visor / request %u / action %u / result %d", r.id, r.op, result);
            logLine(status);
        } else {
            travel_session.tick(p, bikes.active());
        }
        // Dispatch can yield while streaming. Recheck the player and deadline
        // before reporting the wave, even on consecutive menu requests.
        scenes.tick(r.id ? local_player() : p, r.id == 0, [] { return bikes.suspend(); });
        const auto scene_now = GetTickCount64();
        if (bikes.active()) bikes.tick(local_player(), scene_now);
        if ((scene_report || life_report) && (r.id || scene_now >= next_scene)) {
            if (scene_report) scene_report(scenes.room.bays(), scenes.storm.live(), scenes.storm.remaining());
            if (life_report) report_life();
            next_scene = scene_now + 250;
        }
        scriptWait((done || photo_request || controls.active() || jets.visible() || vitals.active() || bikes.active()) ? 0 : 60);
    }
}
} // namespace

BOOL WINAPI DllMain(HINSTANCE module, DWORD reason, LPVOID) {
    if (reason == DLL_PROCESS_ATTACH) {
        const auto app = GetModuleHandleW(nullptr);
        poll = reinterpret_cast<Poll>(GetProcAddress(app, "ViceVisorPollV1"));
        travel::monitor = reinterpret_cast<travel::Monitor>(GetProcAddress(app, "ViceVisorTravelV1"));
        snapshot = reinterpret_cast<Snapshot>(GetProcAddress(app, "ViceVisorRideV1"));
        inspect = reinterpret_cast<Inspect>(GetProcAddress(app, "ViceVisorInspectV1"));
        drive = reinterpret_cast<Drive>(GetProcAddress(app, "ViceVisorDriveV1"));
        fan_deck = reinterpret_cast<emoto::FanDeck::Send>(GetProcAddress(app, "ViceVisorFanDeckV1"));
        jets_send.v2 = reinterpret_cast<emoto::ScooterJets::Send>(GetProcAddress(app, "ViceVisorScooterJetsV2"));
        if (!jets_send.v2)
            jets_send.v1 = reinterpret_cast<emoto::ScooterJets::Send>(GetProcAddress(app, "ViceVisorScooterJetsV1"));
        visor::ScooterRocket::pilot_pitch =
            reinterpret_cast<visor::ScooterRocket::PitchInput>(GetProcAddress(app, "ViceVisorJetPitchV1"));
        wchar_t jet_test[2]{};
        visor::ScooterRocket::flight_test =
            GetEnvironmentVariableW(L"VICE_VISOR_JET_TEST", jet_test, 2) == 1 && jet_test[0] == L'1';
        scene_report = reinterpret_cast<SceneReport>(GetProcAddress(app, "ViceVisorSceneV1"));
        weather_bridge = reinterpret_cast<visor::StoryWeather::Bridge>(GetProcAddress(app, "ViceVisorWeatherV1"));
        life_report.v1 = reinterpret_cast<life::V1>(GetProcAddress(app, "ViceVisorLifeV1"));
        life_report.v2 = reinterpret_cast<life::V2>(GetProcAddress(app, "ViceVisorLifeV2"));
        life_report.scout.hint = reinterpret_cast<life::RoomHint>(GetProcAddress(app, "ViceVisorRoomHintV1"));
        bikes.bind(reinterpret_cast<emoto::Publish>(GetProcAddress(app, "ViceVisorBikeV1")),
                   reinterpret_cast<emoto::Publish>(GetProcAddress(app, "ViceVisorBikeV2")),
                   reinterpret_cast<emoto::Publish>(GetProcAddress(app, "ViceVisorBikeV3")),
                   reinterpret_cast<emoto::Publish>(GetProcAddress(app, "ViceVisorBikeV4")),
                   reinterpret_cast<emoto::Publish>(GetProcAddress(app, "ViceVisorBikeV5")));
        if (poll && emoto::lineup_requested())
            bikes.lineup = reinterpret_cast<emoto::Lineup>(GetProcAddress(app, "ViceVisorLineupV1"));
        if (poll) scriptRegister(module, story);
    } else if (reason == DLL_PROCESS_DETACH && poll) {
        scriptUnregister(module);
    }
    return TRUE;
}
