#pragma once
#include "emoto_drivetrain.hpp"

// Include after spawn.hpp, emoto.hpp and the SDK in plugin.cpp. Session is
// owned by the story fiber. Spawn, switch and mount may yield for confirmation.
#if defined(_MSC_VER)
#pragma comment(lib, "user32.lib")
#endif
namespace emoto {
using Publish = uint32_t (*)(uint32_t command, uint32_t bike_id, uint32_t generation,
                             const Sample* sample, uint32_t size);
// Optional, synchronous value-only companion to V5. The runner supplies
// the six actual rig tread coordinates so bay dimensions live in one place.
using Lineup = uint32_t (*)(uint32_t op, uint32_t generation, float* xyz, uint32_t bytes);
inline bool lineup_requested() {
    wchar_t flag[2]{};
    return GetEnvironmentVariableW(L"VICE_VISOR_LINEUP", flag, 2) == 1 && flag[0] == L'1';
}

namespace detail {
// On foot the camera can orbit independently of the player. Never move
// the camera. Prefer the original parking fan if straight ahead is framed.
// This coarse center test does not replace native occlusion or GPU proof.
struct ParkingView {
    Pose lens{};
    float half_slope = 0.f;

    bool frames(Vector3 at) const {
        const auto d = sub(at, lens.pos);
        const float depth = dot(d, lens.forward);
        const float half_height = depth * half_slope;
        // Leave room around the center, using a conservative 4:3 width.
        return world_point(at) && depth > 1.6f &&
            std::abs(dot(d, lens.up)) <= .90f * half_height &&
            std::abs(dot(d, lens.right)) <= 1.20f * half_height;
    }
    bool prepare(Ped player, Vector3& aim) {
        aim = {};
        float fov{};
        if ((CAM::IS_GAMEPLAY_CAM_RENDERING() & 0xff) != 1 ||
            (CAM::IS_SCREEN_FADED_IN() & 0xff) != 1 || !read_lens(lens, fov)) return false;
        half_slope = std::tan(fov * .00872664626f);
        const Vector3 flat{lens.forward.x, lens.forward.y, 0.f};
        if (dot(flat, flat) < .04f) return false;
        const auto ahead = ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(player, {0.f, 5.f, 0.f});
        if (!world_point(ahead)) return false;
        if (!frames(ahead)) aim = unit(flat);
        return true;
    }
};

// A wall can pull the third-person lens inside the usual 1.6 m cutoff
// as the rider sits down. Work in the bike's own axes, including lean.
// Keep the cockpit excluded even if the player looks to one side.
inline bool exterior_rider_view(const Sample& s) {
    const Vector3 offset{s.camera[0] - s.bike[0], s.camera[1] - s.bike[1], s.camera[2] - s.bike[2]};
    const Vector3 sight{s.camera_forward[0], s.camera_forward[1], s.camera_forward[2]};
    const Vector3 right{s.right[0], s.right[1], s.right[2]};
    const Vector3 forward{s.forward[0], s.forward[1], s.forward[2]};
    const float side = dot(offset, right), along = dot(offset, forward);
    if (std::abs(side) < .40f && std::abs(along) < .80f) return false;
    // The lens must look inward, within 60 degrees of the direction
    // toward the rider in the chassis plane. Reject cutaways and pans.
    const float inward = -(side * dot(sight, right) + along * dot(sight, forward));
    return inward > 0.f && inward * inward >= .25f * (side * side + along * along);
}
} // namespace detail

struct Session {
    Publish publish = nullptr;
    Lineup lineup = nullptr;
    void bind(Publish v1, Publish v2, Publish v3 = nullptr, Publish v4 = nullptr, Publish v5 = nullptr) {
        publish = v5 ? v5 : (v4 ? v4 : (v3 ? v3 : (v2 ? v2 : v1)));
        lighting_ = v5 != nullptr;
        moving_contact_ = lighting_ || v4 != nullptr;
        contact_ = moving_contact_ || v3 != nullptr;
        extended_ = contact_ || v2 != nullptr;
    }
    bool active() const { return generation_ != 0; }

    // The short chassis-only fade while changing seats is visual. Controls
    // checks the exact handle, seat and donor again before either curve.
    // Assistance follows the donor. Each bike keeps its own
    // asset ID, spawn generation and seat approval.
    Vehicle light_trial(Ped player) const {
        return sanchez_slot(bike_) ? mounted_trial(player, bike_) : Vehicle{};
    }
    Vehicle ultra_trial(Ped player) const {
        return manchez_slot(bike_) ? mounted_trial(player, bike_) : Vehicle{};
    }
    // Identity only. A temporary renderer pause keeps this handle, but
    // assistance also needs a matching mounted ultra_trial on every tick.
    Vehicle ember_session(Ped player) const {
        return active() && !ending_ && player == owner_ && bike_ == 4 ? car_ : Vehicle{};
    }
    // Damage belongs to this spawn, including across a renderer pause.
    // Never withhold power from a different Manchez, a passenger or an
    // abandoned bike. Recheck even when the previous pose was accepted.
    Vehicle broken_ride(Ped p) const {
        if (!chain_.broken() || !ember_session(p).valid() || model_ != visor::StreetTires::manchez ||
            !focused() || !matches(car_, model_) || !::same_spawn(p, car_, model_, true) ||
            (ENTITY::IS_ENTITY_DEAD(car_) & 0xff) || (PED::IS_PED_DEAD_OR_DYING(p, FALSE) & 0xff) ||
            (PED::IS_PED_ON_FOOT(p) & 0xff) || PED::GET_VEHICLE_PED_IS_USING(p, FALSE) != car_ ||
            VEHICLE::GET_PED_IN_VEHICLE_SEAT(car_, -1) != p) return {};
        return car_;
    }
    void repair_chain(Ped p) {
        if (!broken_ride(p).valid()) return;
        chain_.repair();
        chain_log("repaired");
    }

    int apply(const Request& r, Ped p) {
        if (!r.id || r.reserved) return 5;
        if (r.op == 56) return mount(r, p);
        if (r.op == 54) {
            if (r.flags || r.value) return release_for_switch(r, p);
            // An explicit restore remains available during a player change.
            if (restore_attempts_ == max_restore_attempts) restore_attempts_ = 0;
            return stop() ? 1 : 39;
        }
        if (r.op != 53 || (!sanchez_slot(r.flags) && !manchez_slot(r.flags)) ||
            r.value != (manchez_slot(r.flags) ? visor::StreetTires::manchez : visor::StreetTires::sanchez))
            return 5;
        if (active()) return 40;
        if (!publish || !available()) return 38;
        if (!p.valid() || ::local_player() != p || !focused()) return 7;
        // Request the exact pack before creating anything. A missing
        // model must never fall back to another slot with the same donor.
        if (publish(0, r.flags, r.id, nullptr, 0) != 1) return 38;

        detail::ParkingView view{};
        Vector3 aim{};
        if (lighting_ && !view.prepare(p, aim)) return 68;
        Vehicle created{};
        const int result = ::create_checked(Request{r.id, 1, r.value, 0, 0}, p, &created, nullptr,
            [&](Vector3& at) {
                // A ground correction can put a candidate outside the view.
                return !lighting_ || (preview_ground(p, at, r.flags) && view.frames(at));
            }, true, aim);
        if (result != 1) return result;
        // Creation can stream for several frames. Leave the donor exactly
        // as created on every failure, including a new driver or lost focus.
        // The native may return a script handle before the first visible
        // frame. Only wait on that flag, never force it or change vehicles.
        for (unsigned wait = 0; ; ++wait) {
            if (created == p || !matches(created, r.value))
                return rejected("model or handle changed");
            if ((ENTITY::IS_ENTITY_DEAD(created) & 0xff)) return rejected("dead vehicle");
            if (::local_player() != p || !(PED::IS_PED_ON_FOOT(p) & 0xff) || !focused())
                return rejected("player moved or focus lost");
            if (!empty(created, VEHICLE::GET_PED_IN_VEHICLE_SEAT(created, -1)))
                return rejected("seat unavailable");
            const unsigned flag = ENTITY::IS_ENTITY_VISIBLE(created) & 0xff;
            const unsigned script = nativeExists(0x1880CDE50DEC38DBull)
                ? ENTITY::IS_ENTITY_VISIBLE_TO_SCRIPT(created) & 0xff : 0;
            // On a live Sanchez the generic flag stayed zero even in clear
            // view. Choose one signal once, and use it for hide AND restore.
            if (flag || script) {
                use_script_flag_ = !flag;
                logLine(use_script_flag_ ? "Vice Visor / E-Moto / script visibility" : "Vice Visor / E-Moto / entity visibility");
                break;
            }
            if (wait == 12) return rejected("donor visibility unavailable");
            scriptWait(0);
        }
        if (publish(1, r.flags, r.id, nullptr, 0) != 1) {
            publish(5, r.flags, r.id, nullptr, 0);
            return rejected("renderer declined binding");
        }
        owner_ = p;
        car_ = created;
        model_ = r.value;
        generation_ = r.id;
        bike_ = r.flags;
        // Register every V5 rig before its first pose. Acknowledged masks
        // also pair the moving rider with the correct rendered viewport.
        // Older runners can decline without changing their existing path.
        receipts_ = lighting_ && publish(10, bike_, generation_, nullptr, 0) == 1;
        if (bike_ == 4 && receipts_ && flag_enabled(L"VICE_VISOR_CHAIN_BREAK") &&
            nativeExists(world_speed) && nativeExists(0xF863094301664992ull)) {
            chain_.set_enabled(true);
            chain_test_ = flag_enabled(L"VICE_VISOR_RIDE_REPLAY");
            chain_log("armed");
        }
        ride_trace_enabled_ = contact_ && ride_diagnostics();
        return 1;
    }

    // These requests finish in this tick. Keep the driver's render active
    // through a wash, repair or tune, even while the previous bike recovers.
    // Streaming operations (including nitrous) still need a clean handoff.
    bool before_request(uint32_t op) {
        interrupt_chain();
        // A stale mount or duplicate Spawn parked request must be rejected
        // before touching the current donor. Preserve pending cleanup.
        if (op == 53 && active() && !ending_ && !restore_attempts_) return true;
        if ((op >= 10 && op <= 21) || op == 23 || (op >= 30 && op <= 36) ||
            op == 40 || op == 54 || op == 56 || op == 57 || op == 58 || op == 62 || op == 67) return true;
        return suspend();
    }

    bool suspend() {
        airborne_cinema_ms_ = 0;
        airborne_ride_ms_ = 0;
        interrupt_chain();
        support_ = {};
        rolling_ = {};
        if (moving_contact_) next_floor_ms_ = 0;
        seat_ = {};
        if (!active()) return true;
        if (ending_ || !publish || !matches(car_, model_) || !pause_renderer()) return stop();
        return restore();
    }

    void tick(Ped p, uint64_t now_ms) {
        in_studio_ = false;
        // Consume once. Only an acknowledged airborne cinema frame can
        // seed this timestamp. Any other path (including an early exit)
        // breaks the handoff, and transition ticks never extend it.
        const auto last_cinema = airborne_cinema_ms_;
        airborne_cinema_ms_ = 0;
        const auto last_air = airborne_ride_ms_;
        airborne_ride_ms_ = 0;
        if (!active()) return;
        if (ending_ || !publish || !matches(car_, model_) || !p.valid() || p != owner_ ||
            (ENTITY::IS_ENTITY_DEAD(car_) & 0xff)) {
            stop();
            return;
        }
        if (!restore_attempts_ && !focused()) {
            // Keep the normal restore. Trace only a previously masked ride,
            // once per sampled gap, until its next confirmed mounted pose.
            trace_ride_gap("window focus lost", now_ms);
            suspend();
            return;
        }
        if (restore_attempts_ || (PED::IS_PED_DEAD_OR_DYING(p, FALSE) & 0xff)) {
            ride_gap_.pending = false;
            suspend();
            return;
        }
        const auto driver = VEHICLE::GET_PED_IN_VEHICLE_SEAT(car_, -1);
        const bool on_foot = (PED::IS_PED_ON_FOOT(p) & 0xff) == 1;
        const Vehicle using_car = PED::GET_VEHICLE_PED_IS_USING(p, FALSE);
        const bool mounted = driver == p && !on_foot && using_car == car_;
        const bool entering = !mounted && nativeExists(0xA8DDB87144F9D4D4ull) &&
                              (PED::IS_PED_GETTING_INTO_A_VEHICLE(p) & 0xff);
        const bool parking = on_foot && !entering && !using_car.valid() && empty(car_, driver);
        const bool changing = !mounted && !parking;
        if (!mounted) {
            ride_gap_.pending = false;
            interrupt_chain();
        }
        // An ejected rider can be off the seat but not yet on foot.
        // Continue only the verified, now empty vehicle image. This
        // never reserves a seat or grants drive, tuning or mount access.
        const bool coast = changing && nativeExists(0xA8DDB87144F9D4D4ull) &&
            !entering && !using_car.valid() &&
            last_air && now_ms >= last_air && now_ms - last_air <= 240 &&
            seat_.riding && !seat_.retry && seat_.ack_ms && now_ms >= seat_.ack_ms &&
            now_ms - seat_.ack_ms <= 67 && receipts_ && mask_confirmed_ && faded_ &&
            !suspended_ && empty(car_, driver) && ::same_spawn(p, car_, model_, true) &&
            still_suppressed(false) && detail::live_exterior_world();
        bool waiting_for_target = false;
        const auto passengers = mounted ? VEHICLE::GET_VEHICLE_NUMBER_OF_PASSENGERS(car_) : 0;
        if (passengers != 0 ||
            ((receipts_ || bee()) && !changing && !::same_spawn(p, car_, model_, mounted)) ||
            (changing && !coast && !seat_change(p, driver, using_car, entering, now_ms, waiting_for_target))) {
            // A story partner can board well after a valid, empty mount.
            // Report the transition once. Do not label unknown counts as a
            // passenger or claim that a pending restore already succeeded.
            if (passengers > 0 && ride_trace_enabled_ && !suspended_) {
                char msg[128]{};
                std::snprintf(msg, sizeof(msg),
                    "Vice Visor / E-Moto / spawn %u / passenger aboard, suspending replacement", generation_);
                logLine(msg);
            }
            // Outside a confirmed parking handoff, leave the donor visible
            // and drop all GPU proof. Only an exact target may restart probes.
            ride_gap_.pending = false;
            const auto parked = seat_;
            if (suspend() && active() && waiting_for_target) {
                seat_ = parked;
                seat_.retry = true;
            }
            return;
        }
        // A bike with verified per-pose masks can keep the same chassis fade
        // when parked. Resetting opacity before switching to a full hide
        // exposes the donor on dismount, then repeats the swap on pickup.
        // An initial parked spawn still needs a full, acknowledged hide.
        const bool parked_fade = parking && seat_fade() && faded_;
        const bool restoring = parking ? faded_ && !parked_fade : hidden_;
        // The native occlusion flag still describes the previous frame's
        // hidden chassis on this handoff. Use the existing depth pass for
        // one sample, and require a fresh GPU confirmation before fading.
        const bool parked_handoff = hidden_ && restoring && moving_contact_ &&
            !suspended_ && !seat_.retry && seat_.ack_ms && now_ms >= seat_.ack_ms &&
            now_ms - seat_.ack_ms <= 120;
        const bool transfer_hide = seat_fade() && parked_handoff;
        if (restoring && !transfer_hide && !restore_for_seat(driver)) return;
        // Never claim another mod's invisibility as our own.
        if (!hidden_ && !visible(car_)) {
            suspend();
            return;
        }
        SampleV5 lit{};
        auto& road = lit.road;
        auto& sample = road.v2;
        using Check = Tracker::CameraCheck;
        Check camera{};
        const bool recent = mask_confirmed_ && seat_.ack_ms && now_ms >= seat_.ack_ms &&
                            now_ms - seat_.ack_ms <= 120;
        // A studio view is read-only. It can retain the last confirmed
        // replacement, never begin a hide or transfer it between seats.
        if (lighting_ && !suspended_ && !changing && !seat_.active && !seat_.retry &&
            (mounted ? faded_ : hidden_ || parked_fade) && seat_.riding == mounted) {
            // An idle orbit may last longer than the last seat pose. Command
            // 7 checks the current mask and GPU deadline on each lens update.
            // Never renew seat eligibility from a camera-only receipt.
            const bool allow_idle = bee() || (receipts_ && mask_confirmed_);
            const bool airborne_exit = mounted && last_cinema && now_ms >= last_cinema &&
                                       now_ms - last_cinema <= 750;
            camera = tracker_.studio_view(sample.pose, allow_idle, recent, airborne_exit);
            if (camera.state == Check::Idle && !bee() && !detail::live_exterior_world())
                camera.state = Check::Protected;
            camera.allow_inspection = recent && parking;
            if (camera.state != Check::Gameplay && camera.state != Check::Cinema &&
                camera.state != Check::AirTransition) {
                if (camera.state == Check::Frozen || camera.state == Check::Stationary ||
                    camera.state == Check::Idle) {
                    if (!::same_spawn(p, car_, model_, mounted) || !still_suppressed(mounted))
                        camera.state = Check::Released;
                    else if (publish(7, bike_, generation_, &sample.pose, sizeof(lit)) != 2)
                        camera.state = Check::Declined;
                    else {
                        if (!confirm_suppression()) return;
                        in_studio_ = true;
                        interrupt_chain();
                        ground_trace_.reason = nullptr;
                        log_camera(camera);
                        return;
                    }
                }
                log_camera(camera);
                if (mounted) trace_ride_gap(camera_label(camera), now_ms);
                suspend();
                return;
            }
        }
        // A shove can swing the gameplay lens inside 1.6 m before the
        // on-foot flag settles. Require an acknowledged unmounted sample
        // from this exit first. A rider pose alone cannot unlock inspection.
        const bool bee_exit = bee() && receipts_ && mask_confirmed_ && faded_ && !suspended_ &&
            !mounted && !entering && !using_car.valid() && empty(car_, driver) &&
            seat_.riding && seat_.active && !seat_.retry && !seat_.target_seen &&
            seat_.began_ms && seat_.ack_ms >= seat_.began_ms && now_ms > seat_.ack_ms &&
            now_ms - seat_.ack_ms <= 67 && now_ms - seat_.began_ms <= exit_window &&
            nativeExists(0xA8DDB87144F9D4D4ull);
        // The menu mount already faded this exact chassis before the
        // seat write. Keep sampling the actual lens during its pullback.
        // A close view cannot start a fade or revive a suspended ride.
        const bool bee_ride = mounted && bee() && receipts_ && recent && faded_ && !suspended_ &&
            !seat_.retry && (seat_.active || seat_.riding);
        if (bee_exit || bee_ride) camera.allow_inspection = true;
        const bool check_occlusion = !parked_handoff && !hidden_ && !faded_;
        const bool owned_image = lighting_ && !suspended_ && (hidden_ || faded_);
        if (!tracker_.sample(car_, model_, generation_, now_ms, sample.pose, check_occlusion, owned_image,
                             &camera, bike_)) {
            if (mounted) trace_ride_gap(tracker_.reason(), now_ms);
            if (++missed_ == 30) {
                char msg[120]{};
                std::snprintf(msg, sizeof(msg), "Vice Visor / E-Moto / no pose: %s", tracker_.reason());
                logLine(msg);
            }
            suspend();
            return;
        }
        missed_ = 0;
        bool exterior = false, wheel_contact = false, airborne = false;
        if (extended_) extend(sample, mounted, now_ms, contact_ ? &road : nullptr, exterior, wheel_contact, airborne);
        if (coast) {
            if (lighting_ && exterior) daylight(lit, now_ms);
            // Renderer independently validates both hubs and retires
            // rider proof. Never reuse a camera, refade or accept a probe.
            if (!exterior || !airborne || sample.pose.speed_mps <= 1.5f ||
                tracker_.motion_dt() <= 0.f || tracker_.motion_dt() > .0671f ||
                sample.pose.travel_m <= .01f ||
                publish(2, bike_, generation_, &sample.pose, sizeof(lit)) != 2 ||
                !focused() || !still_suppressed(false) || !::same_spawn(p, car_, model_, true) ||
                !empty(car_, VEHICLE::GET_PED_IN_VEHICLE_SEAT(car_, -1)) ||
                PED::GET_VEHICLE_PED_IS_USING(p, FALSE).valid()) {
                suspend();
                return;
            }
            if (!confirm_suppression(true)) return;
            if (!seat_.active) {
                seat_.began_ms = last_air;
                logLine("Vice Visor / E-Moto / confirmed empty airborne chassis");
            }
            seat_.active = true;
            seat_.ack_ms = now_ms;
            airborne_ride_ms_ = last_air;
            rolling_ = {};
            return;
        }
        const bool handoff = camera.state == Check::AirTransition;
        const bool retained = handoff || camera.state == Check::Cinema || camera.state == Check::Inspection;
        const bool displaced = !mounted && (sample.pose.speed_mps > .10f || std::abs(sample.pose.travel_m) > .01f);
        const bool inspecting_exit = bee_exit && camera.state == Check::Inspection;
        const bool close_ride = mounted && camera.state == Check::Inspection;
        if (close_ride && (airborne || sample.pose.up[2] < .85f || tracker_.motion_dt() <= 0.f ||
                           !detail::exterior_rider_view(sample.pose))) {
            trace_ride_gap("close rider camera", now_ms);
            suspend();
            return;
        }
        const auto retained_owner = [&] {
            // same_spawn also accepts an empty driver seat. A close rider
            // view needs the exact driver on both sides of the GPU call.
            if (close_ride && ((PED::IS_PED_ON_FOOT(p) & 0xff) ||
                PED::GET_VEHICLE_PED_IS_USING(p, FALSE) != car_ ||
                VEHICLE::GET_PED_IN_VEHICLE_SEAT(car_, -1) != p)) return false;
            // Only the on-foot check can lag during an exit. Recheck the
            // empty seat and the exact local spawn on both sides of publish.
            if (inspecting_exit && (!wheel_contact || airborne || road.grounded != 1.f ||
                sample.pose.up[2] < .95f || (PED::IS_PED_GETTING_INTO_A_VEHICLE(p) & 0xff) ||
                PED::GET_VEHICLE_PED_IS_USING(p, FALSE).valid() ||
                !empty(car_, VEHICLE::GET_PED_IN_VEHICLE_SEAT(car_, -1)))) return false;
            return ::same_spawn(p, car_, model_, mounted || (inspecting_exit && changing)) &&
                   still_suppressed(mounted);
        };
        if (retained && (!exterior || (handoff && !airborne) || displaced ||
                         !retained_owner())) {
            suspend();
            return;
        }
        // A fallen Bee has no wheel plane until it is upright again. Its
        // current chassis pose remains valid. Keep submitting that pose with
        // zero contact while the local rider picks it up, even if the game
        // has started the entry animation before naming its free seat.
        if (changing && bee() && (entering || seat_.pickup)) {
            if (!exterior || sample.pose.up[2] < 0.f) {
                suspend();
                return;
            }
            if (ridden_ && !seat_.riding && seat_.ack_ms && !road.grounded && sample.pose.up[2] < .85f)
                seat_.pickup = true;
        }
        if (waiting_for_target && !road.grounded && !seat_.pickup) {
            suspend();
            return;
        }
        // A new parked chassis can spend several ticks in the air before
        // the stand settles. Do not even submit a V5 preview during that
        // gap. Waiting to hide *after* publish returns 2 would show both
        // bikes. Start with a fresh axle pair or verified frozen support.
        // Between probes, keep pending GPU work only while still supported.
        if (lighting_ && parking && !ridden_ && !logged_hide_ &&
            (!road.grounded || sample.pose.speed_mps > .10f || std::abs(sample.pose.travel_m) > .01f ||
             ((!submitted_ || suspended_) && !sample.floor_m))) {
            if (submitted_ && !suspended_ && !pause_renderer()) stop();
            return;
        }
        if (!submitted_) {
            submitted_ = true;
            logLine("Vice Visor / E-Moto / first valid camera and bike pose");
        }
        suspended_ = false;
        // Only the clock and weather are cached. A blocked or unknown
        // surface keeps this packet's defaults (-1, 0) immediately.
        if (lighting_ && exterior) daylight(lit, now_ms);
        const bool bee_rider = mounted && bee();
        const bool braking = bee_rider && brake_pressed();
        // The lens itself works indoors too. V5 runners without the optional
        // brake pulse ignore command 9. Never treat its reply as pose proof.
        if (braking) publish(9, bike_, generation_, nullptr, 0);
        if (chain_.enabled()) {
            // A one-use request is consumed before eligibility checks.
            // A moving or parked bike cannot save a test for a later stop.
            const bool test = chain_test_ && !retained && mask_confirmed_ &&
                              publish(12, bike_, generation_, nullptr, 0) == 1;
            if (!chain_.broken()) {
                if (mounted && !retained && exterior && mask_confirmed_ && mounted_trial(p, 4).valid() &&
                    detail::live_exterior_world()) {
                    sample_chain(sample.pose, now_ms, airborne, wheel_contact);
                } else interrupt_chain();
            }
            if (test) {
                const bool stopped = mounted && exterior && !airborne && wheel_contact && road.grounded == 1.f &&
                    sample.burnout == 0.f && sample.pose.speed_mps <= .10f && std::abs(sample.pose.travel_m) <= .01f &&
                    ::same_spawn(p, car_, model_, true) && VEHICLE::GET_PED_IN_VEHICLE_SEAT(car_, -1) == p &&
                    PED::GET_VEHICLE_PED_IS_USING(p, FALSE) == car_ && !(PED::IS_PED_ON_FOOT(p) & 0xff);
                chain_log(stopped && chain_.stationary_test() ? "stationary test" : "stationary test rejected");
            }
            // One exact-generation pulse per ordinary pose. A runner without
            // the matching broken mesh must never strand the player.
            if (chain_.broken()) {
                if (publish(11, bike_, generation_, nullptr, 0) != 1) {
                    chain_.set_enabled(false);
                    chain_log("renderer declined, drive restored");
                } else if (chain_.consume_break()) chain_log("snapped, use Repair to restore drive");
            }
        }
        const auto response = publish(mounted ? 3u : 2u, bike_, generation_, &sample.pose,
                                      lighting_ ? sizeof(lit) : contact_ ? sizeof(road) :
                                      extended_ ? sizeof(sample) : sizeof(sample.pose));
        if (!mounted || response != 2) rolling_ = {};
        const auto confirm_pose = [&](bool required = false) {
            if (!confirm_suppression(required)) return false;
            if (mounted && ride_gap_.pending) trace_ride_gap(nullptr, now_ms);
            if (mounted && airborne && exterior && receipts_ && mask_confirmed_ &&
                sample.pose.speed_mps > 1.5f) airborne_ride_ms_ = now_ms;
            if (lineup && bike_ == 2 && parking && mask_confirmed_ && exterior &&
                !displaced && road.grounded == 1.f && now_ms >= next_lineup_ms_) {
                next_lineup_ms_ = now_ms + 250;
                sample_lineup(sample.pose);
            }
            return true;
        };
        if (retained) {
            // These exceptions cannot start, repeat or repair a hide.
            // The current full V5 pose requires its own positive receipt
            // on every model, including those without command 10 support.
            if (response != 2 || !focused() || !matches(car_, model_) || !retained_owner()) {
                suspend();
                return;
            }
            if (!confirm_pose(true)) return;
            // The first full rider pose can be a close view. Finish the
            // seat change only after both the pose and mask were accepted.
            if (close_ride) seat_ = {now_ms, 0, true, false, false};
            if (inspecting_exit && parking) {
                seat_ = {};
                refaded_ = false;
            }
            seat_.ack_ms = now_ms;
            if (mounted && airborne && camera.state == Check::Cinema) airborne_cinema_ms_ = now_ms;
            if (handoff) airborne_cinema_ms_ = last_cinema;
            log_camera(camera);
            if (bee_rider && wheel_contact) road_lights(lit, braking);
            return;
        }
        if (response == 1) {
            interrupt_chain();
            // A short hitch can expire proof during either seat animation.
            // Restore now. Preserve only permission to probe, never to hide.
            // Neither the last acknowledgment nor the exit start advances.
            const bool exiting = changing && !entering && seat_.riding && seat_.active;
            const bool boarding = !seat_.riding && (parking || (changing && entering));
            if ((boarding || exiting) && seat_.ack_ms && now_ms >= seat_.ack_ms &&
                now_ms - seat_.ack_ms <= retry_window) {
                if (!seat_.retry)
                    logLine(exiting ? "Vice Visor / E-Moto / exit proof lost, waiting for fresh GPU result" :
                                      "Vice Visor / E-Moto / parked proof lost, waiting for fresh GPU result");
                seat_.retry = true;
            } else seat_ = {};
            if (!restore() && !pause_renderer()) stop();
            return;
        }
        if (response != 2 || !matches(car_, model_)) {
            stop();
            return;
        }
        if (!focused()) {
            suspend();
            return;
        }
        // Keep an existing parked hide until the renderer accepts the new
        // sample. Switch to the rider-safe alpha in this same script tick.
        if (transfer_hide && !restore_for_seat(driver)) return;
        if (!changing) {
            // Parking used to reset the fade. Keep its single repair
            // attempt per seat even when the same fade now spans both.
            if (seat_fade() && seat_.riding && parking) refaded_ = false;
            seat_ = {now_ms, 0, mounted, false, false};
        } else {
            if (seat_.retry)
                logLine(seat_.riding ? "Vice Visor / E-Moto / exit reacquired after fresh GPU result" :
                                       "Vice Visor / E-Moto / entry reacquired after fresh GPU result");
            seat_.ack_ms = now_ms;
            seat_.retry = false;
        }
        if (!parking || parked_fade) {
            // Never turn the entire vehicle off while it has a driver.
            // Leave the local player, seat, collision and controls alone.
            if (!fade_chassis()) {
                logLine("Vice Visor / E-Moto / rider check failed, returning original");
                stop();
            } else {
                if (!confirm_pose()) return;
                if (bee_rider && wheel_contact) road_lights(lit, braking);
                if (mounted && !logged_motion_) observe_motion(sample.pose);
            }
            return;
        }
        const bool showing = visible(car_);
        if (hidden_) {
            if (!showing) {
                confirm_pose();
                return;
            }
            // The engine or another effect exposed the parked bike again.
            // Don't fight it by hiding the vehicle on every tick.
            hidden_ = false;
            logLine("Vice Visor / E-Moto / parked visibility changed, keeping original");
            stop();
            return;
        }
        if (!showing) {
            suspend();
            return;
        }
        // Only a fresh renderer acknowledgement can suppress this one
        // donor. No collision, physics, seat or ownership changes.
        ENTITY::SET_ENTITY_VISIBLE(car_, FALSE);
        hidden_ = true;
        // Do not flash two models on alternating frames if the engine
        // refuses the change or exposes only deferred visibility updates.
        if (visible(car_)) {
            logLine("Vice Visor / E-Moto / donor hide was not acknowledged");
            stop();
        } else {
            if (!confirm_pose()) return;
            if (!logged_hide_) {
                logged_hide_ = true;
                logLine("Vice Visor / E-Moto / original hidden after GPU confirmation");
            }
        }
    }

private:
    DrivetrainBreak chain_{};
    bool chain_test_ = false;
    static constexpr uint64_t world_speed = 0x95BE623A0D24F67Eull;
    void chain_log(const char* reason) const {
        char msg[140]{};
        std::snprintf(msg, sizeof(msg), "Vice Visor / Ember MX / chain / spawn %u / %s", generation_, reason);
        logLine(msg);
    }
    void interrupt_chain() {
        if (chain_.sustained_flight() && !chain_.broken()) chain_log("flight interrupted");
        chain_.interrupt();
    }
    void sample_chain(const Sample& pose, uint64_t now_ms, bool air, bool wheels) {
        // The generated SDK wrapper takes a Vector3 instead of a handle.
        // Use the same world velocity native and two-cell handle as BikeCvt.
        const auto velocity = vh::invoke<Vector3>(world_speed, car_, FALSE);
        const bool tracking = chain_.sustained_flight();
        chain_.step({generation_, static_cast<uint32_t>(MISC::GET_GAME_TIMER()), now_ms,
                     pose.bike[2], velocity.z, true, air, wheels});
        if (tracking != chain_.sustained_flight())
            chain_log(tracking ? "landing rejected" : "sustained flight");
    }
    bool bee() const { return lighting_ && (bike_ == 1 || bike_ == 2); }

    bool restore_for_seat(Ped driver) {
        if (!restore()) {
            if (!pause_renderer()) stop();
            return false;
        }
        // A delayed native restore can coincide with a seat change.
        if (VEHICLE::GET_PED_IN_VEHICLE_SEAT(car_, -1) != driver ||
            VEHICLE::GET_VEHICLE_NUMBER_OF_PASSENGERS(car_) != 0) {
            suspend();
            return false;
        }
        return true;
    }

    // Once per outcome per spawn. Includes the time readings needed to
    // distinguish a paused clock from a stationary bike in a live world.
    unsigned logged_camera_ = 0;
    uint64_t airborne_cinema_ms_ = 0;
    uint64_t airborne_ride_ms_ = 0;
    bool in_studio_ = false;
    static const char* camera_label(const Tracker::CameraCheck& camera) {
        static constexpr const char* labels[] = {
            "gameplay", "frozen hold", "stationary hold", "protected camera",
            "chassis moved", "invalid pose", "ownership changed", "renderer declined", "stationary idle orbit",
            "live exterior cinema", "close exterior view", "airborne cinema exit"
        };
        return labels[camera.state];
    }
    void log_camera(const Tracker::CameraCheck& camera) {
        const unsigned bit = 1u << camera.state;
        if (logged_camera_ & bit) return;
        logged_camera_ |= bit;
        char line[224]{};
        const auto n = std::snprintf(line, sizeof(line),
            "Vice Visor / E-Moto / spawn %u / detached camera: %s / clock delta %u ms, frame %.6f, system %.6f",
            generation_, camera_label(camera), camera.elapsed, camera.frame, camera.real_step);
        if (camera.state == Tracker::CameraCheck::Moving && n > 0 && unsigned(n) < sizeof(line))
            std::snprintf(line + n, sizeof(line) - n, " / idle %u cinema %u", camera.idle_flag, camera.cinema_flag);
        logLine(line);
    }
    // Confirmation is separate from submitting geometry. If the game
    // suspends the story fiber, only an acknowledged hide can be retained
    // against the live viewport. Older bridges can ignore this notification.
    bool receipts_ = false;
    bool mask_confirmed_ = false;
    bool confirm_suppression(bool require_current = false) {
        mask_confirmed_ = lighting_ && publish(8, bike_, generation_, nullptr, 0) == 1;
        if (mask_confirmed_ || (!require_current && !receipts_)) return true;
        // A negotiated receiver cannot display this frame without a
        // receipt. Release the local mask if that contract is lost.
        suspend();
        return false;
    }
    // Preserve legacy Bee support. Other bikes must have negotiated
    // the per-pose visibility contract before carrying opacity across seats.
    bool seat_fade() const { return bee() || (receipts_ && (bike_ == 3 || bike_ == 4 || bike_ == 5)); }
    bool still_suppressed(bool mounted) const {
        if (!mounted && hidden_) return !visible(car_);
        if (!mounted && !seat_fade()) return false;
        return faded_ && visible(car_) && ENTITY::GET_ENTITY_ALPHA(car_) == applied_alpha_ &&
            (ENTITY::IS_ENTITY_VISIBLE_TO_SCRIPT(owner_) & 0xff);
    }
    // During a normal Y animation the seat, vehicle reference and on-foot
    // flag can disagree for a second. Never bridge a fresh spawn, a fast
    // ejection, a different vehicle or a paused renderer. Every intermediate
    // pose still needs a renderer acknowledgment and a visible player.
    struct SeatChange {
        uint64_t ack_ms = 0, began_ms = 0;
        bool riding = false, active = false, retry = false;
        bool pickup = false, target_seen = false;
    } seat_{};
    static constexpr uint64_t retry_window = 320, exit_window = 1350;
    bool logged_entry_rejection_ = false;

    bool seat_change(Ped p, Ped driver, Vehicle using_car, bool entering, uint64_t now,
                     bool& waiting_for_target) {
        // The two Ultra pickups took 2.63 and 3.48 s between samples.
        // The longer animation budget never extends the GPU deadline.
        const uint64_t limit = seat_.riding ? exit_window : seat_.pickup ? 4000 : 1800;
        const auto reject = [&](const char* reason) {
            if (!logged_entry_rejection_ && entering) {
                logged_entry_rejection_ = true;
                char msg[120]{};
                std::snprintf(msg, sizeof(msg), "Vice Visor / E-Moto / entry paused / %s", reason);
                logLine(msg);
            }
            return false;
        };
        const bool probing = seat_.retry && !hidden_ && !faded_ &&
            (seat_.riding ? seat_.active && !entering && !suspended_ : entering);
        if ((!probing && (suspended_ || (!hidden_ && !faded_))) || now < seat_.ack_ms ||
            now - seat_.ack_ms > (probing ? retry_window : 120) ||
            (seat_.active && now - seat_.began_ms > limit))
            return reject("missing or expired previous view");
        if ((driver.valid() && driver != p) || (using_car.valid() && using_car != car_))
            return reject("different driver or vehicle");
        // A target is required to reacquire rendering. On contact-aware
        // runners an already confirmed bike can continue during the short
        // gap before the game names its Y target. This grants no seat or
        // tune: same_spawn still requires a free seat or the exact driver.
        Vehicle target{};
        if (entering) {
            if (!nativeExists(0x27C85A0306D96E51ull))
                return reject("entry lookup unavailable");
            target = PED::GET_VEHICLE_PED_IS_ENTERING(p, FALSE);
            if (target != car_ && (target.valid() || !moving_contact_ || probing || seat_.riding || !seat_.ack_ms)) {
                waiting_for_target = !target.valid() && !seat_.riding && !seat_.target_seen &&
                    (!seat_.active || (seat_.pickup && probing)) &&
                    !driver.valid() && !using_car.valid() && empty(car_, driver);
                return reject("entry target not confirmed");
            }
            // While the target is pending we only have authority over
            // this free parked bike. Never substitute another reservation
            // or keep a pickup going after the game drops its exact target.
            if (bee() && !target.valid() && driver != p && using_car != car_ &&
                (seat_.target_seen || !empty(car_, driver)))
                return reject("entry target released");
            if (target == car_) seat_.target_seen = true;
        } else if (driver != p && using_car != car_ && !seat_.riding) return false;
        if (!::same_spawn(p, car_, model_, true, target))
            return reject("ownership, passenger or seat check");
        const auto delta = detail::sub(ENTITY::GET_ENTITY_COORDS(p, FALSE),
                                       ENTITY::GET_ENTITY_COORDS(car_, FALSE));
        const float speed = ENTITY::GET_ENTITY_SPEED(car_);
        if (!(speed >= 0.f && speed <= 1.f && detail::dot(delta, delta) <= 4.f &&
              std::abs(delta.z) <= 1.5f) ||
            !nativeExists(0xB68DFF497791C813ull) || (ENTITY::IS_ENTITY_IN_AIR(car_) & 0xff) ||
            !nativeExists(0x53BB98DC221A3EDAull) || (ENTITY::IS_ENTITY_IN_WATER(car_) & 0xff))
            return reject("distance, speed or surface check");
        if (!seat_.active) seat_.began_ms = now;
        seat_.active = true;
        waiting_for_target = entering && !target.valid();
        return true;
    }

    // The slot travels unchanged through package preflight, binding, exact
    // mount, poses and release. Only the in-game chassis and tune are shared.
    static bool sanchez_slot(uint32_t id) { return id == 1 || id == 3; }
    static bool manchez_slot(uint32_t id) { return id == 2 || id == 4 || id == 5; }
    const char* bike_name() const {
        return bike_ == 1 ? "Light Bee X" : bike_ == 2 ? "Ultra Bee" :
            bike_ == 3 ? "Volta 72" : bike_ == 4 ? "Ember MX" : "XE Pro R";
    }
    // A successful mount alone produced a 1.22 m/s speed spike on the
    // Ultra Bee. Require sustained forward travel on consecutive, confirmed
    // driver poses. This affects the local ride log only, never assistance.
    struct Roll { float seconds = 0.f, metres = 0.f; } rolling_{};
    void observe_motion(const Sample& pose) {
        const float dt = tracker_.motion_dt();
        if (dt <= 0.f || pose.speed_mps <= 1.5f || pose.travel_m <= .002f) {
            rolling_ = {};
            return;
        }
        rolling_.seconds += dt;
        rolling_.metres += pose.travel_m;
        if (rolling_.seconds < .20f || rolling_.metres < .50f) return;
        logged_motion_ = true;
        char line[144]{};
        std::snprintf(line, sizeof(line),
            "Vice Visor / E-Moto / %s / spawn %u / rider moving %.2f m/s, chassis faded",
            bike_name(), generation_, pose.speed_mps);
        logLine(line);
    }
    Vehicle mounted_trial(Ped player, uint32_t id) const {
        if (!active() || bike_ != id || player != owner_ || !faded_ || !seat_.riding ||
            ending_ || suspended_ || in_studio_ || seat_.active || restore_attempts_ || !focused()) return {};
        return car_;
    }

    // Only relinquish the specific parked bike selected for replacement.
    // A failed switch must not consume an explicit Restore original retry.
    int release_for_switch(const Request& r, Ped p) {
        if (!r.value || (!sanchez_slot(r.flags) && !manchez_slot(r.flags))) return 5;
        if (ending_ || restore_attempts_ || r.id == r.value) return 64;
        const auto original = car_;
        const auto model = model_;
        const auto ready = [&] {
            if (r.value != generation_ || r.flags != bike_ || car_ != original || model_ != model ||
                in_studio_ || !focused() || !detail::live_exterior_world() ||
                !p.valid() || p != owner_ || ::local_player() != p ||
                (PED::IS_PED_DEAD_OR_DYING(p, FALSE) & 0xff) || !matches(original, model) ||
                (ENTITY::IS_ENTITY_DEAD(original) & 0xff)) return 64;
            if ((PED::IS_PED_ON_FOOT(p) & 0xff) != 1 || PED::GET_VEHICLE_PED_IS_USING(p, FALSE).valid())
                return 4;
            if (seat_.active || seat_.riding || seat_.retry ||
                !nativeExists(0xA8DDB87144F9D4D4ull) || (PED::IS_PED_GETTING_INTO_A_VEHICLE(p) & 0xff) ||
                !::same_spawn(p, original, model, false)) return 64;
            return 1;
        };
        if (const int status = ready(); status != 1) return status;
        if (faded_ && !still_suppressed(false)) return 64;

        // Opacity can settle several ticks after dismount. Hold this one
        // reply while the usual capped restoration runs. On failure tick()
        // still owns cleanup, never a second release or an automatic spawn.
        const bool check_alpha = faded_;
        const auto start = GetTickCount64();
        ending_ = true;
        if (!pause_renderer()) return 64;
        for (unsigned waits = 0; !restore(); ++waits) {
            if (waits == 8 || GetTickCount64() - start >= 250) return 39;
            scriptWait(0);
            if (GetTickCount64() - start >= 250) return 39;
            if (const int status = ready(); status != 1) return status;
        }
        if (const int status = ready(); status != 1) return status;
        if (!visible(original)) return 39;
        if (check_alpha) {
            const int alpha = ENTITY::GET_ENTITY_ALPHA(original);
            if (alpha != original_alpha_ && alpha != 255) return 39;
        }
        return release_binding() ? 1 : 64;
    }

    // The caller confirmed this spawn generation, never a nearby model.
    // The standard spawn is 5 m ahead. Stay within one parking space and
    // reject a bike on another level, in motion, airborne or occupied.
    int mount(const Request& r, Ped p) {
        if (!active() || !submitted_ || ending_ || suspended_ || in_studio_ || seat_.active || restore_attempts_ ||
            r.value != generation_ || r.flags != bike_ || r.id == generation_) return 64;
        if (!nativeExists(0x61E3F9C208A4F29Dull) || // SET_PED_INTO_VEHICLE
            !nativeExists(0xB68DFF497791C813ull) || // IS_ENTITY_IN_AIR
            !nativeExists(0x53BB98DC221A3EDAull)) return 5; // IS_ENTITY_IN_WATER
        const auto valid = [&] {
            return p.valid() && p == owner_ && ::local_player() == p && focused() &&
                !(PED::IS_PED_DEAD_OR_DYING(p, FALSE) & 0xff) && matches(car_, model_) &&
                !(ENTITY::IS_ENTITY_DEAD(car_) & 0xff);
        };
        const auto ready = [&] {
            if (!valid() || (PED::IS_PED_ON_FOOT(p) & 0xff) != 1 ||
                PED::GET_VEHICLE_PED_IS_USING(p, FALSE).valid() ||
                (nativeExists(0xA8DDB87144F9D4D4ull) && (PED::IS_PED_GETTING_INTO_A_VEHICLE(p) & 0xff)))
                return 7;
            if (!empty(car_, VEHICLE::GET_PED_IN_VEHICLE_SEAT(car_, -1))) return 65;
            if (!::same_spawn(p, car_, model_, false)) return 64;
            const auto a = ENTITY::GET_ENTITY_COORDS(p, FALSE);
            const auto b = ENTITY::GET_ENTITY_COORDS(car_, FALSE);
            const float x = a.x - b.x, y = a.y - b.y, z = a.z - b.z;
            const float speed = ENTITY::GET_ENTITY_SPEED(car_);
            if (!detail::world_point(a) || !detail::world_point(b) || std::abs(z) > 2.f ||
                !(speed >= 0.f && speed < .3f) || (ENTITY::IS_ENTITY_IN_AIR(car_) & 0xff) ||
                (ENTITY::IS_ENTITY_IN_WATER(car_) & 0xff)) return 66;
            if (x*x + y*y + z*z > 36.f) return 67;
            return 1;
        };
        if (const int check = ready(); check != 1) return check;
        // The runner already checked the visible parked frame for op 56.
        // Carry that one picture across the seat call only if V5 still
        // recognizes this exact hide. An older V5 receiver returns zero.
        const auto fresh_view = [&] {
            const auto now = GetTickCount64();
            return seat_.ack_ms && now >= seat_.ack_ms && now - seat_.ack_ms <= 120 &&
                (CAM::IS_GAMEPLAY_CAM_RENDERING() & 0xff) == 1 &&
                (CAM::IS_SCREEN_FADED_IN() & 0xff) == 1 && !(CAM::IS_FIRST_PERSON_AIM_CAM_ACTIVE() & 0xff);
        };
        const bool transfer = lighting_ && !seat_.riding && !seat_.retry &&
            still_suppressed(false) && fresh_view() && publish(8, bike_, generation_, nullptr, 0) == 1;
        if (receipts_ && !transfer) {
            suspend();
            return 64;
        }
        // The parking pass may hide the whole donor. Never seat a rider
        // on a hidden entity or borrow someone else's visibility override.
        const bool carry_bee = seat_fade() && transfer;
        const bool keep_fade = carry_bee && faded_;
        if ((!keep_fade && !restore()) || !visible(car_)) return 39;
        if (const int check = ready(); check != 1) {
            if (transfer) suspend();
            return check;
        }
        const auto seated = [&] {
            return valid() && !(PED::IS_PED_ON_FOOT(p) & 0xff) &&
                PED::GET_VEHICLE_PED_IS_USING(p, FALSE) == car_ &&
                VEHICLE::GET_PED_IN_VEHICLE_SEAT(car_, -1) == p &&
                VEHICLE::GET_VEHICLE_NUMBER_OF_PASSENGERS(car_) == 0;
        };
        // Prime the verified empty Bee before the seat native. The seat may
        // settle a tick later, or the native may reset opacity immediately.
        // A delayed result can retain the parked picture for that one wait
        // only while the same empty seat still passes all preflight checks.
        if (carry_bee && (!fresh_view() || !fade_chassis())) {
            suspend();
            return 39;
        }
        if (carry_bee) refaded_ = false;
        PED::SET_PED_INTO_VEHICLE(p, car_, -1);
        const bool carried = transfer &&
            ((seated() && ::same_spawn(p, car_, model_, true)) || (carry_bee && ready() == 1)) &&
            fresh_view() && fade_chassis();
        if (carried) {
            seat_.active = true;
            seat_.began_ms = GetTickCount64();
            confirm_suppression();
        } else if (transfer) suspend();
        scriptWait(0);
        if (!seated() || (lighting_ && !::same_spawn(p, car_, model_, true))) {
            if (carried) suspend();
            return 8;
        }
        // Some seat writes restore stock opacity during the yield. Recheck
        // the exact rider above, then allow the same single full-reset
        // repair as a live ride. Never replace another effect's partial fade.
        if (carried && (!fresh_view() || (!still_suppressed(true) &&
            !(carry_bee && faded_ && fade_chassis())))) suspend();
        return 1;
    }

    bool lighting_ = false;
    uint64_t light_read_ms_ = 0;
    float clock_seconds_ = -1.f, direct_light_ = 0.f;

    static bool brake_pressed() {
        if (!nativeExists(0xACD84A9C13C36472ull)) return false; // GET_CONTROL_NORMAL
        const auto pressed = [](float value) { return value > .05f && value <= 1.f; };
        return pressed(PAD::GET_CONTROL_NORMAL(0, 0x6E1F639Bu)) || // INPUT_VEH_BRAKE
               pressed(PAD::GET_CONTROL_NORMAL(0, 0x65D24C98u));   // INPUT_VEH_HANDBRAKE
    }

    // The faded chassis still renders. ViceHook 0.9 has no light-state
    // getter, so leave the game's headlight settings and beam alone. Add
    // only a near-road pool and brake reflection, each for this frame.
    static void road_lights(const SampleV5& lit, bool braking) {
        const auto ease = [](float x) {
            if (!(x > 0.f)) return 0.f;
            return x >= 1.f ? 1.f : x * x * (3.f - 2.f * x);
        };
        const float t = lit.clock_seconds;
        float dark = 0.f;
        if (t >= 0.f && t < 86400.f) {
            // Ease into the evening over one story hour, back out by 08:00.
            const float h = t / 3600.f;
            dark = ease(h < 12.f ? 8.f - h : h - 18.f);
        }
        if ((!braking && !dark) || !nativeExists(0xF206D80B2D261FB3ull)) return;
        const auto& pose = lit.road.v2.pose;
        // Hold full brightness through a 50-degree bank. Fade as the bike
        // tips onto its side or the pool would project into a steep slope.
        const float gain = ease((pose.up[2] - .30f) / .34f) *
                           ease((.36f - std::abs(pose.forward[2])) / .16f);
        if (!gain) return;
        // Use the same validated basis as the wheels. The floor and slope
        // readings are intermittent, so never alternate between them and
        // an offset on successive ticks. Keep the forward pool off the rider.
        const auto at = [&](float forward, float up) {
            const auto axis = [&](unsigned i) {
                return pose.bike[i] + forward * pose.forward[i] + up * pose.up[i];
            };
            return Vector3{axis(0), axis(1), axis(2)};
        };
        if (dark > 0.f) {
            const auto front = at(2.55f, .10f);
            if (detail::world_point(front))
                GRAPHICS::DRAW_LIGHT_WITH_RANGE(front, 207, 229, 255, 2.35f, .86f * dark * gain);
        }
        if (braking) {
            const auto rear = at(-1.03f, .14f);
            if (detail::world_point(rear))
                GRAPHICS::DRAW_LIGHT_WITH_RANGE(rear, 255, 26, 12, 1.08f, (.32f + .24f * dark) * gain);
        }
    }

    void daylight(SampleV5& out, uint64_t now) {
        // Sample the game clock on the script fiber. Do not assume the wall
        // clock follows the story clock, which can be paused or jumped.
        if (!light_read_ms_ || now < light_read_ms_ || now - light_read_ms_ >= 200) {
            light_read_ms_ = now;
            clock_seconds_ = -1.f;
            direct_light_ = 0.f;
            if (nativeExists(0x3D4E6E6637D30DF7ull) && nativeExists(0x47DC2440B1E9DDCEull) &&
                nativeExists(0x9D4A0F7F49EFE541ull)) {
                const int h = CLOCK::GET_CLOCK_HOURS();
                const int m = CLOCK::GET_CLOCK_MINUTES();
                const int s = CLOCK::GET_CLOCK_SECONDS();
                const float rain = nativeExists(0x3ECFDDB46CE4A0B3ull) ? MISC::GET_RAIN_LEVEL() : 0.f;
                if (h >= 0 && h < 24 && m >= 0 && m < 60 && s >= 0 && s < 60 &&
                    std::isfinite(rain) && rain >= 0.f) {
                    clock_seconds_ = static_cast<float>(h * 3600 + m * 60 + s);
                    direct_light_ = rain < .6f ? 1.f - rain / .6f : 0.f;
                }
            }
        }
        out.clock_seconds = clock_seconds_;
        out.direct_light = direct_light_;
    }
    bool extended_ = false, contact_ = false, moving_contact_ = false;
    uint64_t next_floor_ms_ = 0;
    unsigned parked_reports_ = 0;
    struct ParkedSupport {
        Vector3 position{}, forward{}, up{};
        float height = 0.f, slope = 0.f;
        uint64_t measured = 0;
        unsigned matches = 0;
        bool airborne = false, street = false;
        int overlap = 0; // Loaded exterior in a building's coordinate bounds.
        uint32_t axles = 0;
    } support_{};
    uint64_t next_support_ms_ = 0;
    bool ridden_ = false;

    // Same switches as the runner's ride telemetry. Read once per spawn,
    // never from the per-frame road probe or the graphics packet.
    static bool flag_enabled(const wchar_t* name) {
        wchar_t flag[2]{};
        return GetEnvironmentVariableW(name, flag, 2) == 1 && flag[0] == L'1';
    }
    static bool ride_diagnostics() {
        return flag_enabled(L"VODKA_RIDE_TELEMETRY") ||
               (flag_enabled(L"VICE_VISOR_BIKE_LAB") && flag_enabled(L"VICE_VISOR_RIDE_REPLAY"));
    }
    bool ride_trace_enabled_ = false;
    struct RideGap {
        uint64_t since = 0;
        unsigned count = 0;
        bool pending = false;
    } ride_gap_{};
    // Measure from a lost foreground, camera or pose to the next mask
    // receipt. This does not measure how long the donor was visible.
    void trace_ride_gap(const char* reason, uint64_t now) {
        auto& gap = ride_gap_;
        if (!ride_trace_enabled_ || !mask_confirmed_ || !faded_ || suspended_ ||
            !seat_.riding || seat_.active || seat_.retry) return;
        if (reason) {
            // Sample gaps 1, 2, 4, 8 and 16 per spawn, never each missed tick.
            if (gap.pending || gap.count >= 16) return;
            ++gap.count;
            if (gap.count & (gap.count - 1)) return;
            gap.since = now;
            gap.pending = true;
        } else {
            if (!gap.pending) return;
            gap.pending = false;
        }
        char msg[200]{};
        std::snprintf(msg, sizeof(msg),
            "Vice Visor / E-Moto / mounted pose / %s / spawn %u / gap=%u reason=%s at_ms=%llu elapsed_ms=%llu",
            bike_name(), generation_, gap.count, reason ? reason : "mask confirmed",
            static_cast<unsigned long long>(now),
            static_cast<unsigned long long>(now >= gap.since ? now - gap.since : 0));
        logLine(msg);
    }
    struct GroundTrace {
        const char* reason = nullptr;
        uint64_t since = 0;
        unsigned lines = 0;
    } ground_trace_{};
    // First failed check, any change in reason and the first confirmed
    // contact. A recovery says nothing about the separate axle-plane probe.
    // Elapsed wall time starts at the first rejection, not at takeoff.
    void mounted_ground(const char* reason, const Sample& s, uint64_t now) {
        auto& t = ground_trace_;
        constexpr unsigned limit = 32;
        if (!ride_trace_enabled_ || t.lines >= limit ||
            (!reason && !t.reason) || (reason && t.reason && !std::strcmp(reason, t.reason))) return;
        if (!t.reason || now < t.since) t.since = now;
        ++t.lines;
        char msg[256]{};
        std::snprintf(msg, sizeof(msg),
            "Vice Visor / E-Moto / mounted ground / %s / spawn %u / reason=%s previous=%s "
            "at_ms=%llu elapsed_ms=%llu speed_mps=%.2f up=%.3f pitch=%.3f%s",
            bike_name(), generation_, reason ? reason : "recovered", t.reason ? t.reason : "none",
            static_cast<unsigned long long>(now), static_cast<unsigned long long>(now - t.since),
            s.speed_mps, s.up[2], s.forward[2], t.lines == limit ? " trace_limit=32" : "");
        logLine(msg);
        t.reason = t.lines == limit ? nullptr : reason;
    }

    // At most one line per outcome per bike. A missing upright calibration
    // by itself says nothing about the stand or the parked surface sample.
    void parked_report(unsigned bit, const char* reason, const Sample& s, const SampleV3& road) {
        if (parked_reports_ & bit) return;
        parked_reports_ |= bit;
        char msg[180]{};
        std::snprintf(msg, sizeof(msg),
            "Vice Visor / E-Moto / parked %s / up %.3f pitch %.3f speed %.2f floor %.3f slope %.3f",
            reason, s.up[2], s.forward[2], s.speed_mps, road.v2.floor_m, road.slope);
        logLine(msg);
    }

    // A street can overlap an interior's coordinate bounds. The surface,
    // unlike those bounds, has to be exterior. Only resolve an ambiguous
    // near-floor streaming flag at the column we just hit, never by looking
    // up a nearby lane (which could be on the other side of a wall).
    static const char* parked_surface(Vector3 at, float z, bool& street, int& overlap) {
        const Vector3 floor{at.x, at.y, z + .1f};
        if (INTERIOR::GET_INTERIOR_FROM_COLLISION(floor) != 0) return "floor interior";
        const int room = INTERIOR::GET_INTERIOR_AT_COORDS(floor);
        if (room < 0) return "unknown room";
        // A single axle can straddle the edge of a lane or a covered apron.
        // Validate all three columns independently of their road flags.
        if (INTERIOR::GET_INTERIOR_FROM_COLLISION(at) != 0) return "column interior";
        if (room > 0) {
            if (overlap && overlap != room) return "different bounds";
            overlap = room;
        }
        const bool loaded = (ENTITY::HAS_COLLISION_LOADED_AROUND_POSITION(floor) & 0xff) != 0;
        if (!loaded || room) {
            if (!nativeExists(0x03AC94F6EDA40B54ull)) return "road check unavailable";
            const bool lane = (PATHFIND::IS_POINT_ON_ROAD(floor, {}) & 0xff) != 0;
            if (!loaded && !lane) return "unloaded off street";
            if ((!loaded || !lane) && !(ENTITY::HAS_COLLISION_LOADED_AROUND_POSITION(at) & 0xff))
                return "column unloaded";
            if (!nativeExists(0xAE81DA4D0D6EC694ull) || // IS_COLLISION_MARKED_OUTSIDE
                (INTERIOR::IS_COLLISION_MARKED_OUTSIDE(floor) & 0xff) != 1)
                return "outside unconfirmed";
            if (lane) street = true;
            else {
                // Like life::site, allow a loaded exterior apron inside a
                // ready building's bounds. No lane is needed on a sidewalk.
                // Reject any actual interior hit, including up at the donor.
                if (room <= 0 || !nativeExists(0xA6086093FE83E4CEull) ||
                    !nativeExists(0x2BA240376BEA9F2Dull) ||
                    (INTERIOR::IS_VALID_INTERIOR(room) & 0xff) != 1 ||
                    (INTERIOR::IS_INTERIOR_READY(room) & 0xff) != 1)
                    return "bounds not ready";
            }
        }
        alignas(16) float water[4]{5000.f};
        if ((WATER::GET_WATER_HEIGHT_NO_WAVES(at, reinterpret_cast<Any>(water)) & 0xff) &&
            (!std::isfinite(water[0]) || water[0] >= z - .1f)) return "water";
        return nullptr;
    }

    uint64_t next_lineup_ms_ = 0;
    bool logged_lineup_ = false;
    void sample_lineup(const Sample& anchor) {
        // Op 1 writes [Light, Ember, Volta], front then rear world xyz.
        // Op 2 receives exactly the same XYs with absolute road Z values.
        // Never publish a partial set or let a probe affect the donor.
        float xyz[18]{};
        static_assert(sizeof(xyz) == 72);
        if (lineup(1, generation_, xyz, sizeof(xyz)) != 1 ||
            !nativeExists(0x9CE61954D5D63565ull) || !nativeExists(0xEC63BA54940423B9ull) ||
            !nativeExists(0xA3B96F8F322C9361ull) || !nativeExists(0xDE705969AFAB2E5Aull) ||
            !nativeExists(0x5D9D3FC0230C96F5ull)) return;
        for (unsigned bay = 0; bay < 3; ++bay) {
            auto* pair = xyz + 6 * bay;
            const float dx = pair[0] - pair[3], dy = pair[1] - pair[4];
            const float length2 = dx * dx + dy * dy;
            if (!(length2 >= 1.f && length2 <= 1.9f * 1.9f)) return;
            int overlap = 0;
            for (unsigned wheel = 0; wheel < 2; ++wheel) {
                auto* point = pair + 3 * wheel;
                const Vector3 from{point[0], point[1], point[2] + .70f};
                const float x = from.x - anchor.bike[0], y = from.y - anchor.bike[1];
                if (!detail::world_point(from) || x*x + y*y > 4.f * 4.f ||
                    std::abs(point[2] - anchor.bike[2]) > 1.5f) return;
                alignas(16) float height[4]{}, normal[4]{};
                const auto hit = MISC::GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD(
                    from, reinterpret_cast<Any>(height), reinterpret_cast<Any>(normal));
                const Vector3 n{normal[0], normal[1], normal[2]};
                bool lane = false;
                if (!(hit & 0xff) || !std::isfinite(height[0]) ||
                    std::abs(height[0] - point[2]) > .45f || !detail::finite(n) ||
                    std::abs(detail::dot(n, n) - 1.f) > .01f || n.z < .965f ||
                    parked_surface(from, height[0], lane, overlap)) return;
                point[2] = height[0];
            }
            const float rise = pair[2] - pair[5];
            if (rise * rise > .25f * .25f * length2) return;
        }
        if (lineup(2, generation_, xyz, sizeof(xyz)) == 1 && !logged_lineup_) {
            logged_lineup_ = true;
            logLine("Vice Visor / E-Moto / lineup ground accepted for six tires");
        }
    }

    // The spawner can hold a new donor at player elevation. Check the
    // actual empty space BEFORE creating it, with the same parked surface,
    // curb and water requirements. Never move, hide or delete a rejected bike.
    bool preview_ground(Ped player, Vector3& at, uint32_t slot) const {
        if (!nativeExists(0x9CE61954D5D63565ull) || !nativeExists(0xEC63BA54940423B9ull) ||
            !nativeExists(0xA3B96F8F322C9361ull) || !nativeExists(0xDE705969AFAB2E5Aull) ||
            !nativeExists(0x5D9D3FC0230C96F5ull) || !detail::world_point(at)) return false;
        const auto origin = ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(player, {});
        const auto ahead = ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS(player, {0.f, 4.f, 0.f});
        auto f = detail::scale(detail::sub(ahead, origin), .25f);
        if (!detail::finite(f) || std::abs(f.z) > .10f ||
            std::abs(detail::dot(f, f) - 1.f) > .03f) return false;
        f.z = 0.f;
        Sample probe{};
        detail::store(probe.forward, detail::unit(f));
        detail::store(probe.bike, at);
        probe.up[2] = 1.f;
        // No renderer binding exists yet. Check both supported Ultra
        // footprints. After creation only the live fit supplies offsets.
        float correction = -1.f;
        auto clear = [&](uint32_t front, uint32_t rear) {
            float height{}, slope{};
            if (!axle_plane(probe, height, slope, true, false, nullptr, nullptr, nullptr,
                            front | (rear << 16))) return false;
            // At player height, parked donors have appeared nearly a metre
            // above their eventual fit. For a high spawn only, leave 54 cm
            // above the higher tyre patch, including the longer Ultra fit.
            // This is the initial spawn position. Never move a live chassis.
            const float rise = slope * (slope < 0.f ? -float(rear) : float(front)) * .001f;
            const float dz = height < -.62f ? height + rise + .54f : 0.f;
            if (dz > correction) correction = dz;
            return true;
        };
        const bool clear_fit = slot == 4 ? clear(772, 715) :
            slot == 5 ? clear(660, 640) :
            clear(630, 630) && (slot != 2 || clear(700, 680));
        if (!clear_fit) return false;
        if (correction < 0.f) at.z += correction;
        return true;
    }

    // V4 uses the same packet as V3. Measure near each axle in this
    // chassis pose. Compression at the back and extension at the front
    // can move in opposite directions when the throttle opens.
    bool axle_plane(const Sample& s, float& height_out, float& slope_out,
                    bool parked_probe = false, bool trace = false, bool* street = nullptr,
                    int* verified_room = nullptr, uint32_t* footprint = nullptr,
                    uint32_t preview_pair = 0) const {
        int overlap = 0;
        // Query only on an existing probe tick. V5 returns the straight-ahead
        // graphics fit, never a change to game entities or handling.
        const uint32_t pair = preview_pair ? preview_pair :
            (lighting_ && manchez_slot(bike_) ? publish(6, bike_, generation_, nullptr, 0) : 0);
        const uint32_t front_mm = pair ? (pair & 0xffffu) : 630;
        const uint32_t rear_mm = pair ? (pair >> 16) : 630;
        if (front_mm < 200 || front_mm > 1100 || rear_mm < 200 || rear_mm > 1100 ||
            front_mm + rear_mm < 1050 || front_mm + rear_mm > 1800) return false;
        if (footprint) *footprint = pair;
        const float ahead = front_mm * .001f, behind = rear_mm * .001f;
        const Vector3 up{s.up[0], s.up[1], s.up[2]};
        auto query = [&](float offset, float& local, Vector3& n) {
            const Vector3 at{s.bike[0] + offset * s.forward[0],
                             s.bike[1] + offset * s.forward[1],
                             s.bike[2] + offset * s.forward[2]};
            alignas(16) float h[4]{}, normal[4]{};
            const auto hit = MISC::GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD(
                at, reinterpret_cast<Any>(h), reinterpret_cast<Any>(normal));
            n = {normal[0], normal[1], normal[2]};
            auto report = [&](const char* reason) {
                if (trace) {
                    char line[180]{};
                    std::snprintf(line, sizeof(line),
                        "Vice Visor / E-Moto / parked %s hit %d drop %.3f normal %.3f / %s",
                        offset > 0 ? "front" : offset < 0 ? "rear" : "center",
                        int(hit & 0xff), (hit & 0xff) ? at.z - h[0] : 0.f, n.z, reason);
                    logLine(line);
                }
                return false;
            };
            if (!(hit & 0xff) || !std::isfinite(h[0]) || !detail::finite(n) ||
                std::abs(detail::dot(n,n) - 1.f) > .01f || n.z < .965f) return report("invalid plane");
            const float projection = detail::dot(n, up);
            // A rider banking through a flat turn leans relative to the
            // pavement. Keep the world-normal/curb checks above and below.
            if (!(projection > .82f)) return report("tilt");
            local = (h[0] - at.z) * n.z / projection;
            if (parked_probe) {
                // The donor itself can be dry above a flooded ditch. Probe
                // the supporting surface at both axles and the midpoint.
                if (!(local >= -1.50f && local <= -.23f) || n.z < .98f) return report("range");
                bool lane = false;
                if (const char* reason = parked_surface(at, h[0], lane, overlap)) return report(reason);
                if (lane && street) *street = true;
                if (trace) report(lane ? "exterior road" : overlap ? "verified exterior" : "clear");
                return true;
            }
            return local >= -.64f && local <= -.23f;
        };
        float front = 0, rear = 0;
        Vector3 nf{}, nr{};
        const bool have_front = query(ahead, front, nf);
        if ((!have_front && !trace) || !query(-behind, rear, nr) || !have_front ||
            detail::dot(nf,nr) < .97f) return false;
        const float slope = (front - rear) / (ahead + behind);
        // The origin need not be halfway between the two fitted hubs.
        const float center = pair ? front - slope * ahead : .5f * (front + rear);
        if (std::abs(slope) > .12f || center > -.28f) return false;
        if (parked_probe) {
            float mid{};
            Vector3 nm{};
            if (center < -1.36f || !query(0, mid, nm) ||
                std::abs(mid - center) > .035f || detail::dot(nm,nf) < .98f ||
                detail::dot(nm,nr) < .98f) return false;
            // A smooth shoulder can drop more than 5% along the wheelbase.
            // For a deep spawn also check its midpoint tangent against the
            // axle-to-axle grade. A flat step must not look like a slope.
            if (center < -1.05f || overlap) {
                const Vector3 forward{s.forward[0], s.forward[1], s.forward[2]};
                const float mid_grade = -detail::dot(nm, forward) / detail::dot(nm, up);
                if (std::abs(slope) > .10f || std::abs(mid - center) > .02f ||
                    nm.z < .99f || nf.z < .99f || nr.z < .99f ||
                    std::abs(mid_grade - slope) > .035f) return false;
            }
        } else if (center < -.62f) return false;
        // A curb can give two flat normals at different heights. Reject
        // steps that disagree with both local surface tangents.
        const Vector3 f{s.forward[0], s.forward[1], s.forward[2]};
        const float grade = -.5f * (detail::dot(nf,f) / detail::dot(nf,up) +
                                     detail::dot(nr,f) / detail::dot(nr,up));
        if (std::abs(grade - slope) > .06f) return false;
        if (verified_room) *verified_room = overlap;
        height_out = center;
        slope_out = slope;
        return true;
    }

    // At spawn a stationary, empty donor can be held at the player's
    // elevation without a wheel flag. Correct only the outgoing V4 pose.
    // Neither the donor nor Tracker ever sees the shifted coordinates.
    void parked_support(SampleV3& road, bool air, uint64_t now) {
        auto& s = road.v2.pose;
        const Vector3 pos{s.bike[0], s.bike[1], s.bike[2]};
        const Vector3 f{s.forward[0], s.forward[1], s.forward[2]};
        const Vector3 up{s.up[0], s.up[1], s.up[2]};
        const auto delta = detail::sub(pos, support_.position);
        if (support_.matches && (now < support_.measured || now - support_.measured > 220 ||
            support_.airborne != air || detail::dot(delta, delta) > .000025f ||
            detail::dot(f, support_.forward) < .99995f || detail::dot(up, support_.up) < .99995f))
            support_ = {};
        bool fresh = false;
        if (now >= next_support_ms_) {
            next_support_ms_ = now + 125;
            float height{}, slope{};
            bool street = false;
            int overlap = 0;
            uint32_t axles = 0;
            if (!nativeExists(0xEC63BA54940423B9ull) || !nativeExists(0xA3B96F8F322C9361ull) ||
                !nativeExists(0xDE705969AFAB2E5Aull) || !nativeExists(0x5D9D3FC0230C96F5ull) ||
                !axle_plane(s, height, slope, true,
                            !(parked_reports_ & (16u | 32u)) && !support_.matches, &street, &overlap, &axles)) {
                support_ = {};
                parked_report(16, "support rejected", s, road);
                return;
            }
            if (axles != support_.axles || street != support_.street || overlap != support_.overlap ||
                std::abs(height - support_.height) > .015f ||
                std::abs(slope - support_.slope) > .015f)
                support_ = {};
            if (!support_.matches) support_ = {pos, f, up, height, slope, now, 1, air, street, overlap, axles};
            else {
                support_.measured = now;
                if (support_.matches < 3) ++support_.matches;
            }
            fresh = true;
        }
        // At zero velocity the air flag can also describe a frozen spawn.
        // Require a third independent read and never infer this after a ride.
        if (support_.matches < (air || support_.street || support_.overlap ||
                               support_.height < -1.05f ? 3u : 2u)) return;
        // The Volta and Light share a donor, but use different seat fits.
        // Volta settled at 48 to 49 cm above the road in mounted samples.
        // Keep its frozen preview in the same reference frame so mounting
        // doesn't lift the seat by 12.5 cm before the suspension settles.
        const float datum = bike_ == 3 ? -.485f : manchez_slot(bike_) ? -.44f : -.36f;
        const float excess = support_.height - datum;
        const float limit = support_.height < -1.05f ? -1.f : -.55f;
        const float shift = excess < limit ? limit : excess < 0.f ? excess : 0.f;
        for (int i = 0; i < 3; ++i) s.bike[i] += s.up[i] * shift;
        road.grounded = 1.f;
        if (fresh) {
            // Respect the renderer's [-.62, -.28] envelope. Publish the
            // plane only on actual reads, never renew it from an old pose.
            road.v2.floor_m = support_.height - shift;
            road.slope = support_.slope;
            if (!(parked_reports_ & 32)) {
                parked_reports_ |= 32;
                char msg[160]{};
                std::snprintf(msg, sizeof(msg),
                    "Vice Visor / E-Moto / parked support verified / raw %.3f shift %.3f floor %.3f slope %.3f",
                    support_.height, shift, road.v2.floor_m, road.slope);
                logLine(msg);
            }
        }
    }

    bool was_mounted_ = false;
    void extend(SampleV2& out, bool mounted, uint64_t now_ms, SampleV3* road,
                bool& exterior, bool& wheel_contact, bool& airborne) {
        const Sample& s = out.pose;
        if (!mounted) ground_trace_.reason = nullptr;
        // Frame and shadow support cannot borrow the other seat's plane.
        // Measure immediately on either transition, not after the previous
        // parked 125 ms or riding 33 ms interval.
        if (moving_contact_ && was_mounted_ != mounted) {
            was_mounted_ = mounted;
            next_floor_ms_ = 0;
        }
        if (mounted) ridden_ = true;
        out.rear_travel_m = s.travel_m;
        if (mounted && nativeExists(0x03F9F3B7C0AFD657ull) &&
            (VEHICLE::IS_VEHICLE_IN_BURNOUT(car_) & 0xff)) {
            // Visual estimate only. Never turn on a burnout, alter speed or
            // spin the front tire. No catch-up across a jump or lost sample.
            const float dt = tracker_.motion_dt();
            const float spin_m = 14.f * (dt < .05f ? dt : .05f);
            if (spin_m > out.rear_travel_m) out.rear_travel_m = spin_m;
            out.burnout = 1.f;
            if (!road) return;
        }

        // V2 calibrates only at rest. V3 also reports current wheel contact
        // so neither a jump nor a wheelie inherits the previous road plane.
        if (!road && (now_ms < next_floor_ms_ || s.speed_mps > .10f || s.up[2] < .98f ||
            std::abs(s.forward[2]) > .08f || std::abs(s.travel_m) > .01f)) return;
        if (!road) next_floor_ms_ = now_ms + 250;
        const bool unavailable =
            !nativeExists(0x9CE61954D5D63565ull) || // ground Z and normal
            !nativeExists(0x53BB98DC221A3EDAull) || // in water
            !nativeExists(0xB68DFF497791C813ull) || // airborne
            !nativeExists(0xD69AB11FF2A2EE6Aull) || // on all wheels
            !nativeExists(0xA89B909E4BE89767ull);   // interior
        const bool water = !unavailable && (ENTITY::IS_ENTITY_IN_WATER(car_) & 0xff);
        if (unavailable || water || INTERIOR::GET_INTERIOR_FROM_ENTITY(car_) != 0) {
            if (mounted && road)
                mounted_ground(unavailable ? "native" : water ? "water" : "interior", s, now_ms);
            support_ = {};
            return;
        }
        // A lift may lose tire contact and still cast an exterior shadow.
        // Reuse this tick's native checks even when the clock is cached.
        exterior = true;
        const bool parked = road && moving_contact_ && !mounted && s.speed_mps <= .10f &&
                            std::abs(s.travel_m) <= .01f;
        const bool air = (ENTITY::IS_ENTITY_IN_AIR(car_) & 0xff) != 0;
        airborne = air;
        if (air || !(VEHICLE::IS_VEHICLE_ON_ALL_WHEELS(car_) & 0xff)) {
            if (mounted && road) mounted_ground(air ? "air" : "wheels", s, now_ms);
            if (parked) parked_report(1, "wheel contact unavailable", s, *road);
            if (parked && !ridden_ && s.speed_mps <= .01f && std::abs(s.travel_m) <= .001f &&
                s.up[2] >= .99f && std::abs(s.forward[2]) <= .05f)
                parked_support(*road, air, now_ms);
            else support_ = {};
            return;
        }
        // Both wheels are on an exterior surface this tick. A corner can
        // exceed the tighter axle-fit limits below without losing contact.
        wheel_contact = true;
        support_ = {};

        if (road) {
            const bool riding = moving_contact_ && mounted && s.speed_mps > .5f;
            const bool roll = s.up[2] < (riding || parked ? .85f : .95f);
            if (roll || std::abs(s.forward[2]) > .20f) {
                if (mounted) mounted_ground(roll ? "roll" : "pitch", s, now_ms);
                if (parked) parked_report(2, "tilt rejected", s, *road);
                return;
            }
            road->grounded = 1.f;
            if (mounted && ground_trace_.reason) mounted_ground(nullptr, s, now_ms);
            if (moving_contact_) {
                if (now_ms < next_floor_ms_) return;
                next_floor_ms_ = now_ms + (mounted ? 33 : 125);
                // A partial pair cannot authorize a wheel position.
                const bool measured = axle_plane(s, out.floor_m, road->slope);
                if (parked) {
                    if (!measured) road->grounded = 0.f;
                    parked_report(measured ? 4 : 8, measured ? "pair accepted" : "pair rejected", s, *road);
                }
                return;
            }
            // At walking speed measure the road under the frame. Limit
            // ground probes to 8 Hz. Never chase terrain at riding speed.
            if (now_ms < next_floor_ms_ || s.speed_mps > 4.f) return;
            next_floor_ms_ = now_ms + 125;
        }
        const Vector3 at{s.bike[0], s.bike[1], s.bike[2]};
        alignas(16) float height[4]{}, normal[4]{};
        const auto hit = MISC::GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD(
            at, reinterpret_cast<Any>(height), reinterpret_cast<Any>(normal));
        const Vector3 n{normal[0], normal[1], normal[2]};
        if (!(hit & 0xff) || !std::isfinite(height[0]) || !detail::finite(n) ||
            std::abs(detail::dot(n, n) - 1.f) > .01f || n.z < (road ? .975f : .99f)) return;
        // Intersect the chassis up axis with the measured plane under it.
        const float projection = detail::dot(n, {s.up[0], s.up[1], s.up[2]});
        if (projection < .97f) return;
        const float floor = (height[0] - at.z) * n.z / projection;
        if (floor < -.62f || floor > -.28f) return;
        if (road) {
            // dh/dz along the chassis, rather than the world's slope.
            const float slope = -detail::dot(n, {s.forward[0], s.forward[1], s.forward[2]}) / projection;
            if (!std::isfinite(slope) || std::abs(slope) > .12f) return;
            road->slope = slope;
        }
        out.floor_m = floor;
    }

    bool faded_ = false, logged_fade_ = false, refaded_ = false;
    int original_alpha_ = 0, applied_alpha_ = 0;

    bool fade_chassis() {
        if (!nativeExists(0x1880CDE50DEC38DBull) ||
            !nativeExists(0xB050D415E44AFE9Dull) ||
            !nativeExists(0xE2618458F20896D4ull) ||
            !nativeExists(0xB88626548BB4610Bull)) return false;
        const auto rider_visible = [&] {
            return (ENTITY::IS_ENTITY_VISIBLE_TO_SCRIPT(owner_) & 0xff) != 0;
        };
        if (!rider_visible() || !visible(car_)) return false;
        const int current = ENTITY::GET_ENTITY_ALPHA(car_);
        if (faded_ && (current == applied_alpha_ || current == 1)) {
            applied_alpha_ = current;
            return true;
        }
        // An impact or repair can restore the chassis while the driver
        // stays mounted. Retry once on this same GPU-confirmed ride. Never
        // overwrite a partial fade from a different effect.
        if (current != 0 && current != 255) return false;
        if (faded_) {
            if (refaded_) return false;
            refaded_ = true;
            logLine("Vice Visor / E-Moto / chassis opacity changed, retrying once");
        } else {
            original_alpha_ = current;
            refaded_ = false;
        }
        // Keep the vehicle renderable so attachment visibility is independent.
        // Some renderers quantize the smallest nonzero opacity down to zero.
        ENTITY::SET_ENTITY_ALPHA(car_, 1, FALSE);
        faded_ = true;
        applied_alpha_ = ENTITY::GET_ENTITY_ALPHA(car_);
        const bool driver = rider_visible();
        if (!logged_fade_) {
            logged_fade_ = true;
            char line[124]{};
            std::snprintf(line, sizeof(line),
                         "Vice Visor / E-Moto / chassis opacity %d -> %d, rider script visibility %d",
                         original_alpha_, applied_alpha_, int(driver));
            logLine(line);
        }
        return driver && visible(car_) && (applied_alpha_ == 0 || applied_alpha_ == 1);
    }

    bool use_script_flag_ = false;
    bool logged_hide_ = false, logged_motion_ = false;
    static int rejected(const char* why) {
        char msg[128]{};
        std::snprintf(msg, sizeof(msg), "Vice Visor / E-Moto / handoff: %s", why);
        logLine(msg);
        return 39;
    }
    unsigned missed_ = 0;
    bool submitted_ = false;
    Tracker tracker_{};
    Ped owner_{};
    Vehicle car_{};
    uint64_t model_ = 0;
    uint32_t generation_ = 0, bike_ = 0;
    bool hidden_ = false, suspended_ = false, ending_ = false;
    static constexpr unsigned max_restore_attempts = 4;
    unsigned restore_attempts_ = 0;

    static bool available() {
        return detail::supported() &&
            nativeExists(0x6DEF2C9A2589560Cull) && // GET_ENTITY_MODEL, full key through PaintReport
            nativeExists(0x7B9BA9DBEBFE7717ull) && // IS_ENTITY_OCCLUDED
            nativeExists(0x805BFB3500369134ull) && // IS_ENTITY_VISIBLE
            nativeExists(0x37B27ED0E86B4B03ull) && // SET_ENTITY_VISIBLE
            nativeExists(0x8F49AC9944BF22DDull) && // GET_PED_IN_VEHICLE_SEAT
            nativeExists(0x355B131B1FAD3E4Eull) && // IS_VEHICLE_SEAT_FREE
            nativeExists(0x8832864DA60C0E9Aull) && // GET_VEHICLE_NUMBER_OF_PASSENGERS
            nativeExists(0xE5D157829F6B52FEull) && // GET_VEHICLE_PED_IS_USING
            nativeExists(0x4C80A64DFE011982ull) && // IS_PED_ON_FOOT
            nativeExists(0x7736AFC7CCE82124ull);   // IS_PED_DEAD_OR_DYING
    }
    static bool focused() {
        DWORD process = 0;
        const auto window = GetForegroundWindow();
        return window && GetWindowThreadProcessId(window, &process) && process == GetCurrentProcessId();
    }
    static bool matches(Vehicle car, uint64_t model) {
        return car.valid() && (ENTITY::DOES_ENTITY_EXIST(car) & 0xff) == 1 &&
               (ENTITY::IS_ENTITY_A_VEHICLE(car) & 0xff) == 1 &&
               visor::PaintReport::model_key(car) == model;
    }
    static bool empty(Vehicle car, Ped driver) {
        return !driver.valid() &&
               (VEHICLE::IS_VEHICLE_SEAT_FREE(car, -1) & 0xff) == 1 &&
               VEHICLE::GET_VEHICLE_NUMBER_OF_PASSENGERS(car) == 0;
    }
    // As in the wildlife path, only the low byte is meaningful. The SDK's
    // BOOL can carry a set bit other than bit zero.
    bool visible(Vehicle car) const {
        if (use_script_flag_) return (ENTITY::IS_ENTITY_VISIBLE_TO_SCRIPT(car) & 0xff) != 0;
        return (ENTITY::IS_ENTITY_VISIBLE(car) & 0xff) != 0;
    }

    bool pause_renderer() {
        ground_trace_.reason = nullptr;
        mask_confirmed_ = false;
        tracker_.interrupt();
        if (suspended_) return true;
        suspended_ = true;
        return publish && publish(4, bike_, generation_, nullptr, 0) == 1;
    }

    bool restore() {
        if (!hidden_ && !faded_) return true;
        if (!matches(car_, model_)) return false;
        const bool retry = restore_attempts_ < max_restore_attempts;
        int alpha = -1;
        if (faded_) {
            alpha = ENTITY::GET_ENTITY_ALPHA(car_);
            if (alpha > 1 && alpha < 255) {
                // A different effect took over. Its override is not ours.
                logLine("Vice Visor / E-Moto / external opacity, releasing chassis");
                faded_ = false;
            } else {
                const auto restored = [&] { return alpha == original_alpha_ || alpha == 255; };
                if (retry && alpha >= 0 && alpha <= 255 && (!restore_attempts_ || !restored())) {
                    // Some stock bikes report 0 when the override is absent,
                    // others 255. Prefer reset, then explicitly restore full
                    // opacity only if our 0/1 fade still appears stuck.
                    if (restore_attempts_ >= 2 && (alpha == 0 || alpha == 1))
                        ENTITY::SET_ENTITY_ALPHA(car_, 255, FALSE);
                    else
                        ENTITY::RESET_ENTITY_ALPHA(car_);
                    alpha = ENTITY::GET_ENTITY_ALPHA(car_);
                }
                faded_ = !restored();
            }
        } else {
            // Undo even a deferred hide, but allow delayed acknowledgements.
            if (retry && (!restore_attempts_ || !visible(car_)))
                ENTITY::SET_ENTITY_VISIBLE(car_, TRUE);
            hidden_ = !visible(car_);
        }
        if (!hidden_ && !faded_) {
            if (restore_attempts_ > 1) logLine("Vice Visor / E-Moto / original confirmed after retry");
            restore_attempts_ = 0;
            return true;
        }
        // After the final attempt only observe the same handle. No repeated
        // writes while the game owns a fade or while the camera is paused.
        if (retry) {
            ++restore_attempts_;
            if (restore_attempts_ == max_restore_attempts) ending_ = true;
            // The game often acknowledges a reset one script tick later.
            // Only report an unresolved second write or the final attempt.
            if (restore_attempts_ == 2 || restore_attempts_ == max_restore_attempts) {
                char line[148]{};
                std::snprintf(line, sizeof(line),
                    "Vice Visor / E-Moto / restore %s: %s, alpha %d, original %d, attempt %u",
                    restore_attempts_ == max_restore_attempts ? "waiting for Restore original" : "pending",
                    faded_ ? "opacity" : "visibility", alpha, original_alpha_, restore_attempts_);
                logLine(line);
            }
        }
        return false;
    }
    bool stop() {
        if (!active()) return true;
        // Drop every rendered sample now. Keep the inactive binding available
        // for the menu's Restore original until cleanup is confirmed.
        pause_renderer();
        ending_ = true;
        if (!restore() && matches(car_, model_)) return false;
        release_binding();
        return true;
    }
    bool release_binding() {
        // Only Switch & ride needs a matching unbind receipt before it can
        // continue. Ordinary Restore keeps its previous cleanup semantics.
        const bool released = publish && publish(5, bike_, generation_, nullptr, 0) == 1;
        const auto callback = publish;
        const auto lineup_callback = lineup;
        const bool extended = extended_;
        const bool contact = contact_;
        const bool moving = moving_contact_;
        const bool lighting = lighting_;
        *this = Session{};
        publish = callback;
        lineup = lineup_callback;
        extended_ = extended;
        contact_ = contact;
        moving_contact_ = moving;
        lighting_ = lighting;
        return released;
    }
};
// Optional additive FAN-E deck. No replacement session, private pack,
// hide/fade, game reference or modification of the original scooter.
class FanDeck {
    Vehicle ride_{};
    bool capable_ = false, sent_ = false, measured_ = false, prior_ = false;
    float floor_ = 0.f;
    uint64_t next_ = 0;
    // An accepted pose is not a GPU visibility result. Count each drop
    // at the source and log once at dismount, never on every script tick.
    unsigned accepted_ = 0, declined_ = 0, camera_ = 0, hidden_ = 0, invalid_ = 0;
    void summarize() const {
        if (!measured_) return;
        char msg[200]{};
        std::snprintf(msg, sizeof(msg),
            "Vice Visor / FAN-E deck / poses accepted=%u declined=%u camera=%u hidden=%u invalid=%u",
            accepted_, declined_, camera_, hidden_, invalid_);
        logLine(msg);
    }

    bool calibrate(Vehicle car, const detail::Pose& p, float speed, uint64_t now) {
        using namespace detail;
        // Measure the local floor twice before drawing. Keep it for this
        // exact chassis, including while moving. Never guess its origin.
        if (speed > 4.f || p.up.z < .99f || std::abs(p.forward.z) > .07f ||
            (ENTITY::IS_ENTITY_IN_AIR(car) & 0xff) || (ENTITY::IS_ENTITY_IN_WATER(car) & 0xff) ||
            !(VEHICLE::IS_VEHICLE_ON_ALL_WHEELS(car) & 0xff) ||
            INTERIOR::GET_INTERIOR_FROM_ENTITY(car) != 0) {
            prior_ = false;
            return false;
        }
        if (now < next_) return false;
        next_ = now + 125;
        alignas(16) float h[4]{}, normal[4]{};
        const auto hit = MISC::GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD(
            p.pos, reinterpret_cast<Any>(h), reinterpret_cast<Any>(normal));
        const Vector3 n{normal[0], normal[1], normal[2]};
        const float projection = dot(n, p.up);
        const bool previous = prior_;
        prior_ = false;
        if (!(hit & 0xff) || !finite(n) || std::abs(dot(n, n) - 1.f) > .01f ||
            n.z < .99f || projection < .98f) return false;
        const float floor = (h[0] - p.pos.z) * n.z / projection;
        if (!(floor >= -1.f && floor <= .25f)) return false;
        const bool stable = previous && std::abs(floor - floor_) <= .015f;
        floor_ = stable ? .5f * (floor_ + floor) : floor;
        prior_ = true;
        if (!stable) return false;
        char msg[100]{};
        std::snprintf(msg, sizeof(msg), "Vice Visor / FAN-E deck / measured local floor %.3f m", floor_);
        logLine(msg);
        measured_ = true;
        return true;
    }

    bool sample(Vehicle car, uint64_t now, SampleV2& out) {
        using namespace detail;
        DWORD process = 0;
        const auto window = GetForegroundWindow();
        if (!window || !GetWindowThreadProcessId(window, &process) || process != GetCurrentProcessId() ||
            !(MISC::GET_FRAME_TIME() > 0.f) || !(CAM::IS_GAMEPLAY_CAM_RENDERING() & 0xff) ||
            !(CAM::IS_SCREEN_FADED_IN() & 0xff) || (CAM::IS_FIRST_PERSON_AIM_CAM_ACTIVE() & 0xff)) {
            ++camera_;
            return false;
        }
        if ((ENTITY::IS_ENTITY_DEAD(car) & 0xff) || (ENTITY::IS_ENTITY_OCCLUDED(car) & 0xff) ||
            (!(ENTITY::IS_ENTITY_VISIBLE(car) & 0xff) &&
             !(ENTITY::IS_ENTITY_VISIBLE_TO_SCRIPT(car) & 0xff))) {
            ++hidden_;
            return false;
        }
        Pose p, view;
        auto& s = out.pose;
        if (!chassis(car, p)) { ++invalid_; return false; }
        if (!camera(p.pos, view, s.fov_deg)) { ++camera_; return false; }
        s.speed_mps = ENTITY::GET_ENTITY_SPEED(car);
        if (!(s.speed_mps >= 0.f && s.speed_mps <= 220.f)) { ++invalid_; return false; }
        if (!measured_ && !calibrate(car, p, s.speed_mps, now)) return false;
        store(s.bike, p.pos); store(s.right, p.right); store(s.forward, p.forward); store(s.up, p.up);
        store(s.camera, view.pos); store(s.camera_right, view.right);
        store(s.camera_forward, view.forward); store(s.camera_up, view.up);
        out.floor_m = floor_;
        return true;
    }

public:
    using Send = uint32_t (*)(const SampleV2*, uint32_t);
    void tick(Send send, Vehicle car, uint64_t now) {
        if (!send) return;
        if (ride_ != car) {
            if (sent_) send(nullptr, 0);
            summarize();
            *this = FanDeck{};
            ride_ = car;
            capable_ = car.valid() && detail::supported() &&
                nativeExists(0x7B9BA9DBEBFE7717ull) && nativeExists(0x805BFB3500369134ull) &&
                nativeExists(0x1880CDE50DEC38DBull) && nativeExists(0xA89B909E4BE89767ull) &&
                nativeExists(0x9CE61954D5D63565ull);
        }
        if (!capable_) return;
        SampleV2 pose{};
        if (sample(car, now, pose)) {
            sent_ = send(&pose, sizeof(pose)) == 1;
            if (sent_) ++accepted_;
            else ++declined_;
        } else if (sent_) {
            send(nullptr, 0);
            sent_ = false;
        }
    }
};
} // namespace emoto
