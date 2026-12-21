//! Offline story bikes and the optional fitting lab. Models load once before the
//! story plugin starts. Renderer and script never call each other under lock.
pub(crate) mod draw;
pub mod deck;
mod fitting;
mod chase;
mod chain;
mod lineup;
pub mod terrain;
mod motor;
mod pack;
mod pose;
mod preload;
mod sprint;
pub mod profile;

use crate::overlay::nameplate;
use std::sync::{Arc, Mutex, OnceLock, atomic::{AtomicBool, AtomicU8, Ordering}};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Bike { Light = 1, Ultra = 2, Volta = 3, Ember = 4, Arctic = 5 }

impl Bike {
    /// Stable VVBK and plugin slot order, independent of which packs are installed.
    pub const ALL: [Self; 5] = [Self::Light, Self::Ultra, Self::Volta, Self::Ember, Self::Arctic];

    pub fn from_id(id: u32) -> Option<Self> {
        Self::ALL.get(id.checked_sub(1)? as usize).copied()
    }
    /// Maximum F10 handoff after a successful seat reply. A close camera
    /// can delay the first Bee rider draw by over 700 ms.
    pub fn seat_check_window(self) -> Duration {
        match self {
            Self::Light | Self::Ultra => Duration::from_secs(1),
            _ => Duration::from_millis(350),
        }
    }
    pub fn model(self) -> u64 {
        match self {
            Self::Light | Self::Volta => 0x10D3_23D5_55AC_74DB,
            Self::Ultra | Self::Ember | Self::Arctic => 0x5021_84DC_CEAD_EC47,
        }
    }
    fn rear_rims(self) -> &'static [u8] {
        match self {
            Self::Ember => &[16, 17, 19],
            Self::Arctic => &[16, 17, 18],
            _ => &[16, 17],
        }
    }
    pub fn pack_name(self) -> &'static str {
        match self {
            Self::Light => "light-bee-x.vvbike",
            Self::Ultra => "ultra-bee.vvbike",
            Self::Volta => "volta-72.vvbike",
            Self::Ember => "ember-mx.vvbike",
            Self::Arctic => "xe-pro-r.vvbike",
        }
    }
    pub fn menu_title(self) -> &'static str {
        match self {
            Self::Light => "Surron / Light Bee X",
            Self::Ultra => "Surron / Ultra Bee",
            Self::Volta => "E-Moto / Volta 72",
            Self::Ember => "E-Moto / Ember MX",
            Self::Arctic => "Arctic Leopard / XE Pro R",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Light => "Light Bee X",
            Self::Ultra => "Ultra Bee",
            Self::Volta => "Volta 72",
            Self::Ember => "Ember MX",
            Self::Arctic => "XE Pro R",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode { Parked, Aligned, Manual }

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub rgba: [u8; 4],
}
const _: () = assert!(size_of::<Vertex>() == 28);

pub(crate) struct Part {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u16>,
}

pub(crate) struct Asset {
    // A private R12 fitting trial, chosen at asset load, never in a frame.
    ultra_1380: bool,
    pub parts: [Part; 4],
    rig: pose::Rig,
    fit: [f32; 16],
    mode: Mode,
}

type Pack = Result<Arc<Asset>, &'static str>;
static PACKS: OnceLock<[Pack; Bike::ALL.len()]> = OnceLock::new();
static STORY: AtomicBool = AtomicBool::new(false);
static LIVE: Mutex<Option<Session>> = Mutex::new(None);
// Keep GPU resources resident when a bound bike is paused. Only an
// explicit suspension (command 4) yields that pass to a tuned FAN-E.
const UNBOUND: u8 = 0;
const BIKE_VIEW: u8 = 1;
const SUSPENDED: u8 = 2;
static SOURCE: AtomicU8 = AtomicU8::new(UNBOUND);
static MENU_PAUSED: OnceLock<fn() -> bool> = OnceLock::new();
pub fn set_pause_source(read: fn() -> bool) { let _ = MENU_PAUSED.set(read); }
type StoryStamp = (u32, usize);
static STORY_CLOCK: OnceLock<fn() -> Option<StoryStamp>> = OnceLock::new();
pub fn set_story_clock(read: fn() -> Option<StoryStamp>) { let _ = STORY_CLOCK.set(read); }
fn story_stamp() -> Option<StoryStamp> { STORY_CLOCK.get().and_then(|read| read()) }
fn story_paused() -> bool { MENU_PAUSED.get().is_some_and(|read| read()) }
fn bike_view() -> bool { SOURCE.load(Ordering::Acquire) == BIKE_VIEW }
const FRESH: Duration = Duration::from_millis(120);
// Bounds the automatic camera pull-in only, never the age of a proof.
const STAND_CAMERA: Duration = Duration::from_millis(320);
// The depth guide, camera and bike pose travel together through the render
// queue. Keep the existing hard dispatch limit independent of script liveness.
pub(crate) const GUIDE_WINDOW: Duration = Duration::from_millis(200);

pub fn story_bikes() -> bool { STORY.load(Ordering::Acquire) }

fn registered_story(root: &std::path::Path, requested: bool) -> bool {
    root.join("mods/ViceVisor.asi").is_file() && (
        requested || root.join("vice-visor-local.txt").is_file()
        || root.join("vice-visor-mandy.txt").is_file()
        || root.ends_with("target/release")
    )
}

pub fn load_lab() {
    let Ok(exe) = std::env::current_exe() else { return };
    let Some(parent) = exe.parent() else { return };
    // An older dashboard can receive the signed game pair first. Recognise
    // both registered story installs without relying on new launcher flags.
    let external = std::env::var("VICE_VISOR_BIKE_LAB").as_deref() == Ok("1");
    let story = registered_story(parent, std::env::var("VICE_VISOR_STORY_BIKES").as_deref() == Ok("1"))
        && std::env::var("VICE_VISOR_STUDIO").as_deref() != Ok("1")
        && std::env::var("LARP_NO_MODS").as_deref() != Ok("1");
    if !external && !story { return; }
    STORY.store(story, Ordering::Release);
    let root = parent.join("e-moto");
    // Do the lab's device-independent shader work before the game starts
    // streaming poses. A cold compile can outlast the entire freshness window.
    // The normal path can retry on demand if the compiler is unavailable here.
    let start = Instant::now();
    match draw::shaders() {
        Ok(_) => tracing::info!(ms = start.elapsed().as_millis() as u64, "E-Moto shaders ready"),
        Err(error) => tracing::warn!(?error, "E-Moto shader preparation deferred"),
    }
    if let Err(error) = crate::overlay::ride_shader() {
        tracing::warn!(?error, "E-Moto vehicle header preparation deferred");
    }
    PACKS.get_or_init(|| Bike::ALL.map(|bike| {
        let result = if external {
            pack::load(&root, bike).or_else(|error| {
                if !story { return Err(error); }
                tracing::warn!(?bike, error, "Rejected local E-Moto override, using included model");
                pack::bundled(bike)
            })
        } else {
            pack::bundled(bike)
        };
        match &result {
            Ok(asset) => tracing::info!(?bike, mode=?asset.mode, "E-Moto model ready"),
            Err(why) => tracing::warn!(?bike, reason=*why, "E-Moto model unavailable"),
        }
        result
    }));
}

pub fn enabled() -> bool { PACKS.get().is_some() }

fn asset(bike: Bike) -> Pack {
    PACKS.get().ok_or("Bike lab is off")?[bike as usize - 1].clone()
}

pub fn mode(bike: Bike) -> Result<Mode, &'static str> {
    asset(bike).map(|a| a.mode)
}

// The script holds the actual entity reference. This is a copy of numeric
// values only, in right-handed world coordinates, metres, radians and degrees.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub bike: [f32; 3],
    pub right: [f32; 3],
    pub forward: [f32; 3],
    pub up: [f32; 3],
    pub camera: [f32; 3],
    pub camera_right: [f32; 3],
    pub camera_forward: [f32; 3],
    pub camera_up: [f32; 3],
    pub fov_deg: f32,
    pub steer_rad: f32,
    pub travel_m: f32,
    pub speed_mps: f32,
}
const _: () = assert!(size_of::<Sample>() == 112);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SampleV2 {
    pub pose: Sample,
    pub rear_travel_m: f32,
    pub floor_m: f32,
    pub burnout: f32,
}
const _: () = assert!(size_of::<SampleV2>() == 124);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SampleV3 {
    pub v2: SampleV2,
    pub grounded: f32,
    pub slope: f32,
}
const _: () = assert!(size_of::<SampleV3>() == 132);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SampleV5 {
    pub road: SampleV3,
    pub clock_seconds: f32,
    pub direct_light: f32,
}
const _: () = assert!(size_of::<SampleV5>() == 140);

// ViceHook supplies story time, not a renderer light vector. Fit a smooth
// arc to the rider's native shadow in fixed-camera street captures from
// 10:00 to 17:00. Sunrise and sunset are extrapolations. Coordinates are
// +X east, +Y north, +Z up. Bad readings keep only local contact shading.
fn daylight(seconds: f32, direct: f32) -> Option<([f32; 3], f32)> {
    if !(0.0..86400.).contains(&seconds) || !(0.0..=1.0).contains(&direct) || direct == 0. {
        return None;
    }
    const SOLAR_NOON: f32 = 13. * 3600. + 20. * 60.;
    let hour_angle = ((seconds - SOLAR_NOON) * (17.5 / 3600.)).to_radians();
    if hour_angle.abs() >= std::f32::consts::FRAC_PI_2 { return None; }
    let (sin, cos) = hour_angle.sin_cos();
    let dir = [-sin, -0.309017 * cos, 0.95105654 * cos]; // 18 degree tilt
    (dir[2] > 0.09).then_some((dir, direct))
}

#[derive(Clone, Copy)]
struct RoadPlane {
    measured: Instant,
    height: f32,
    slope: f32,
    pitch: f32,
}

impl From<Sample> for SampleV2 {
    fn from(pose: Sample) -> Self {
        Self { pose, rear_travel_m: pose.travel_m, floor_m: 0., burnout: 0. }
    }
}

#[derive(Clone)]
pub(crate) struct Frame {
    pub(crate) studio: bool,
    pub(crate) chain_broken: bool,
    pub(crate) grip_mm: i32,
    pub(crate) reach_mm: i32,
    // The additive scooter deck has no donor-replacement session.
    pub bike: Option<Bike>,
    // Only the Boomazoom has a thrust envelope. No change to the sample ABI.
    jet_power: Option<f32>,
    // Independent of thrust: the scooter can glide with the wings open.
    jet_wings: f32,
    jet_boost: f32,
    pub sun: Option<[f32; 3]>,
    pub sun_strength: f32,
    pub contact: bool,
    pub front_in: u8,
    pub rear_in: u8,
    pub style: u8,
    burnout: bool,
    braking: bool,
    pub generation: u32,
    mounted: bool,
    speed_mps: f32,
    travel_m: f32,
    pub sequence: u64,
    pub taken: Instant,
    pub asset: Arc<Asset>,
    pub transforms: [[f32; 16]; 4],
    pub camera: [f32; 3],
    pub camera_right: [f32; 3],
    pub camera_forward: [f32; 3],
    pub camera_up: [f32; 3],
    pub fov_deg: f32,
}

/// Keep the script's chassis decision with the exact pose submitted for
/// this picture. A later GPU result must not repaint a queued donor frame.
#[derive(Clone)]
pub(crate) struct Guide {
    pub frame: Frame,
    pub probe_only: bool,
}

impl Frame {
    // Temporal history can reset while the scooter is in view. Only an
    // exact dispatch lens can keep the accessory across that boundary.
    pub(crate) fn jets_at(&self, camera: &crate::dlssfg::Camera) -> bool {
        self.bike.is_none() && self.jet_power.is_some() && self.matches_viewport(camera)
    }

    fn moving_ride(&self) -> bool {
        self.bike.is_some() && self.mounted
            && !self.studio && !self.burnout && self.speed_mps > 1.5
    }

    fn camera_offset(&self, viewport: &crate::dlssfg::Camera) -> f32 {
        let delta = std::array::from_fn(|i| self.camera[i] - viewport.matrix[3][i]);
        dot(delta, delta).sqrt()
    }

    // Both records are world-space camera poses. The viewport stores
    // back, while GET_FINAL_RENDERED_CAM_ROT supplies forward.
    fn matches_viewport(&self, viewport: &crate::dlssfg::Camera) -> bool {
        let axes = [self.camera_right, self.camera_up, self.camera_forward.map(|x| -x)];
        self.camera_offset(viewport) <= 0.01 && (self.fov_deg - viewport.fov_degrees).abs() <= 0.025 &&
            axes.into_iter().zip(viewport.matrix).all(|(a, b)| {
                let delta = std::array::from_fn(|i| a[i] - b[i]);
                dot(delta, delta) <= 0.002 * 0.002
            })
    }
}

/// Even a private visibility probe submitted real GPU work. Retire it on
/// the normal after-present path while showing the game's intact scene.
pub(crate) fn select_scene<T>(probe_only: bool, bike: Option<T>, scene: Option<T>) -> (Option<T>, bool) {
    let submitted = bike.is_some();
    (bike.filter(|_| !probe_only).or(scene), submitted)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Adjustment {
    Forward, Height, Scale, Reset, Compare, Trial,
    FrontRim, RearRim, Ground, GripHeight, GripReach, MotorSound, Livery,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MotorMix { Off, Soft, Strong, Street, Solo }

/// Last recent source change for the current ride. A requested mode
/// by itself says nothing about whether a motor was actually identified.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StreetFilter { Listening, Starter, Running }

// The host registers the existing game audio output path. A missing or
// disabled mixer must never be advertised as a working solo control.
static SOLO_AVAILABLE: AtomicBool = AtomicBool::new(false);
pub fn register_solo_output() { SOLO_AVAILABLE.store(true, Ordering::Release); }
pub fn solo_available() -> bool { SOLO_AVAILABLE.load(Ordering::Acquire) }

/// Called by the host's audio thread. No locks, device calls or allocation.
pub fn solo_active() -> bool { motor::solo_active() }

/// Independent of Solo. A route request never authorizes fading a final output.
pub fn street_ride() -> Option<u32> { motor::street_ride() }
pub fn street_bee(ride: u32) -> bool { motor::street_bee(ride) }
pub fn street_filter() -> StreetFilter { motor::street_filter() }
pub fn street_filtered() -> bool { street_filter() != StreetFilter::Listening }
pub fn record_street_block(ride: u32, starter: bool) { motor::record_street_block(ride, starter); }

static SOLO_BLOCKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub fn record_solo_block() { SOLO_BLOCKS.fetch_add(1, Ordering::Relaxed); }

impl MotorMix {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off", Self::Soft => "Soft", Self::Strong => "Strong",
            Self::Street => "Electric + street", Self::Solo => "Whine only",
        }
    }

    fn step(self, direction: i32) -> Self {
        let choices = [Self::Off, Self::Soft, Self::Strong, Self::Street, Self::Solo];
        choices[(self as i32 + direction.signum()).rem_euclid(choices.len() as i32) as usize]
    }

    fn initial(measured: bool, available: bool, requested: bool) -> Self {
        if !measured || !available { Self::Off }
        else if requested { Self::Solo }
        else { Self::Street }
    }
}

#[derive(Clone, Copy)]
pub struct Status {
    pub front_in: u8,
    pub rear_in: u8,
    pub ground_cm: i32,
    pub grip_mm: i32,
    pub reach_mm: i32,
    pub motor_sound: MotorMix,
    pub style: u8,
    pub forward_cm: i32,
    pub height_cm: i32,
    pub percent: i32,
    pub wheelbase_mm: u32,
    pub stock: bool,
    pub trial: bool,
    pub observed: bool,
    pub drawing: bool,
    pub occluded: bool,
    pub waiting: &'static str,
    pub stationary: bool,
}

impl Status {
    fn new(bike: Bike, asset: &Asset) -> Self {
        Self::defaults(bike, asset).0
    }

    fn defaults(bike: Bike, asset: &Asset) -> (Self, bool) {
        let solo = std::env::var("VICE_VISOR_ELECTRIC_SOLO").as_deref() == Ok("1");
        Self::with_output(bike, asset, solo_available(), solo)
    }

    fn with_output(bike: Bike, asset: &Asset, available: bool, solo: bool) -> (Self, bool) {
        let mode = asset.mode;
        // Match the manual Ultra Bee rig we rode, including its different
        // wheel radii. Repaints keep the fit. A new rig needs a fresh check.
        let parts = &asset.rig.parts;
        let mm = |pivot: [f32; 3]| pivot.map(|m| (m * 1000.).round() as i32);
        let tested_ultra = bike == Bike::Ultra && mode == Mode::Manual
            && mm(parts.front.pivot) == [0, 321, 690]
            && mm(parts.rear.pivot) == [0, 327, -690]
            && mm(parts.steering.pivot) == [0, 949, 373];
        let tested_light = bike == Bike::Light && mode == Mode::Manual
            && mm(parts.front.pivot) == [0, 311, 628]
            && mm(parts.rear.pivot) == [0, 311, -628]
            && mm(parts.steering.pivot) == [0, 872, 312];
        // The compact electric uses its own axle and crown measurements.
        // It shares only the Sanchez physics with the Light Bee.
        let volta = bike == Bike::Volta && mode == Mode::Manual
            && mm(parts.front.pivot) == [0, 297, 630]
            && mm(parts.rear.pivot) == [0, 291, -630]
            && mm(parts.steering.pivot) == [0, 853, 326];
        // Original long-travel shell. Do not infer the fit from the shared Manchez.
        let ember = bike == Bike::Ember && mode == Mode::Manual
            && mm(parts.front.pivot) == [0, 347, 745]
            && mm(parts.rear.pivot) == [0, 340, -742]
            && mm(parts.steering.pivot) == [0, 995, 390];
        let arctic = bike == Bike::Arctic && mode == Mode::Manual
            && mm(parts.front.pivot) == [0, 347, 660]
            && mm(parts.rear.pivot) == [0, 319, -640]
            && mm(parts.steering.pivot) == [0, 949, 353];
        // Leave other rigs and fixed packages untouched.
        let (front_in, rear_in) = if tested_ultra {
            (21, 17)
        } else if ember {
            (21, 19)
        } else if arctic {
            (21, 18)
        } else if tested_light || volta {
            (19, 16)
        } else {
            (0, 0)
        };
        let (percent, height_cm) = match mode {
            Mode::Aligned => (100, 0),
            Mode::Manual if tested_ultra => (92, -46),
            // Full 1,487 mm wheelbase. The compact rider datum is independent
            // of longitudinal fit between 86% and 100% (see fitting::place).
            Mode::Manual if ember => (100, -47),
            Mode::Manual if arctic => (100, -49),
            _ => (100, -32),
        };
        // Keep both wheel radii and the production preset independent of
        // this optional, measured 1,380 mm frame. Reset restores the same
        // rider fit as the one used to prepare this asset's geometry.
        let (percent, height_cm, forward_cm, front_in) = if tested_ultra && asset.ultra_1380 {
            (100, -52, 1, 19)
        } else {
            (percent, height_cm, 0, front_in)
        };
        // A Bee can bind before the host's first audio block. Remember only
        // an unmet Street default, never a request to mute the game mix.
        let pending_street = (tested_ultra || tested_light) && !available && !solo;
        let fit = Self {
            front_in,
            rear_in,
            ground_cm: 0,
            grip_mm: 0,
            reach_mm: 0,
            motor_sound: if !available && (volta || ember || arctic) {
                // Preserve the winding layer in runners without a source filter.
                MotorMix::Strong
            } else {
                MotorMix::initial(tested_ultra || tested_light || volta || ember || arctic, available, solo)
            },
            style: 0,
            forward_cm,
            height_cm,
            percent,
            wheelbase_mm: 0,
            stock: false,
            trial: mode == Mode::Aligned,
            observed: false,
            drawing: false,
            occluded: false,
            waiting: WAIT_FOR_GUIDES,
            stationary: false,
        };
        (fit, pending_street)
    }
}

const WAIT_FOR_GUIDES: &str = "Waiting for depth and camera. Use DLSS, FSR or XeSS.";

pub(crate) static RIDE_PROBE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
    std::env::var("VICE_VISOR_BIKE_LAB").as_deref() == Ok("1")
        && std::env::var("VICE_VISOR_RIDE_REPLAY").as_deref() == Ok("1")
});

// Both Play profiles can feed Measure-ViceVisorBikeRide.ps1 through their
// existing local log. This switch only enables log entries, never lab controls.
fn ride_telemetry() -> bool {
    static ENABLED: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
        std::env::var("VODKA_RIDE_TELEMETRY").as_deref() == Ok("1")
    });
    *RIDE_PROBE || (story_bikes() && *ENABLED)
}

#[derive(Clone, Copy)]
struct Visibility {
    sequence: u64,
    sampled: Instant,
    proved: Instant,
    view: Option<SeatView>,
}

// When the seat bit flips at a stop the camera and both wheels can remain
// in almost exactly the same place. Retain just that visual evidence, never
// a sample or permission to mount. No interpolated pose or extra draw.
#[derive(Clone, Copy)]
struct SeatView {
    sampled: Instant,
    observed: Instant,
    camera: [f32; 3],
    forward: [f32; 3],
    up: [f32; 3],
    fov: f32,
    hubs: [[f32; 3]; 2],
    mounted: bool,
    still_up: Option<[f32; 3]>,
}

impl SeatView {
    fn hubs(f: &Frame) -> [[f32; 3]; 2] {
        [2, 3].map(|i| {
            let m = &f.transforms[i];
            [m[12], m[13], m[14]]
        })
    }
    fn slow(f: &Frame) -> bool {
        !f.burnout && f.speed_mps <= 1.0 && f.travel_m.abs() <= 0.12
    }
    fn chassis_up(f: &Frame) -> [f32; 3] {
        let m = &f.transforms[0];
        let axis = [m[4], m[5], m[6]];
        let length = dot(axis, axis).sqrt();
        axis.map(|v| v / length)
    }
    fn still_up(f: &Frame) -> Option<[f32; 3]> {
        (f.contact && !f.burnout && f.speed_mps <= 0.10
            && f.travel_m.abs() <= 0.01).then(|| Self::chassis_up(f))
    }
    // When seating via the menu the camera can jump several metres in
    // one frame. Compare the actual chassis, never reuse the old camera
    // projection or its depth as a visibility proof for the new seat.
    fn same_chassis(&self, f: &Frame) -> bool {
        // The initial seat impulse reached 1.22 m/s on the Ultra. Permit
        // that short lift from a stopped stand only with both hubs nearby.
        let seating = !self.mounted && f.mounted && matches!(f.bike, Some(Bike::Light | Bike::Ultra))
            && self.still_up.is_some_and(|up| up[2] >= 0.90) && f.contact && !f.burnout
            && f.speed_mps <= 1.5 && f.travel_m.abs() <= 0.12 && Self::chassis_up(f)[2] >= 0.90;
        self.mounted != f.mounted && (Self::slow(f) || seating) &&
            self.hubs.into_iter().zip(Self::hubs(f)).all(|(a, b)| {
                let d = [a[0]-b[0], a[1]-b[1], a[2]-b[2]];
                dot(d,d) <= 0.30 * 0.30
            })
    }
    // On a slope the first mounted tick can lose both floor traces. The
    // Light Bee's two hubs rose 178 and 313 mm before settling 74 ms later.
    // Require the measured grade to account for the unequal rise. Keep the
    // common lift smaller than the normal seat limit and check XY separately.
    fn slope_mount(&self, f: &Frame, slope: f32) -> bool {
        let Some(up) = self.still_up else { return false };
        if self.mounted || !f.mounted || f.studio || f.burnout || f.contact
            || !matches!(f.bike, Some(Bike::Light | Bike::Ultra))
            || f.speed_mps > 0.5 || f.travel_m.abs() > 0.03
            || up[2] < 0.995 || dot(up, Self::chassis_up(f)) < 0.999
            || !(0.08..=0.12).contains(&slope.abs())
        { return false; }
        let [front, rear] = self.hubs;
        let span = (front[0] - rear[0]).hypot(front[1] - rear[1]);
        let rise = |old: [f32; 3], new: [f32; 3]| {
            let dz = new[2] - old[2];
            ((old[0] - new[0]).hypot(old[1] - new[1]) <= 0.04
                && (0.12..=0.33).contains(&dz)).then_some(dz)
        };
        let [a, b] = Self::hubs(f);
        let (Some(df), Some(dr)) = (rise(front, a), rise(rear, b)) else { return false };
        (1.15..=1.45).contains(&span) && (df + dr) * 0.5 <= 0.26
            && (df - dr + span * slope).abs() <= 0.02
    }
    // A stalled script can miss a tick even at road speed. Compare the
    // newly measured hubs and camera relative to the bike. This is a
    // continuity check only. Never extrapolate a vertex or reuse a lens.
    fn same_ride(before: &Frame, after: &Frame) -> bool {
        let gap = after.taken.saturating_duration_since(before.taken);
        if gap <= FRESH || gap > GUIDE_WINDOW || before.generation != after.generation
            || before.bike != after.bike || !Arc::ptr_eq(&before.asset, &after.asset)
            || after.sequence <= before.sequence
            || [before, after].iter().any(|f| !f.mounted || f.studio || f.burnout || !f.contact)
            || (before.speed_mps - after.speed_mps).abs() > 2.
            || (before.fov_deg - after.fov_deg).abs() > 1.
            || dot(before.camera_forward, after.camera_forward) < 0.996195
            || dot(before.camera_up, after.camera_up) < 0.996195
            || dot(Self::chassis_up(before), Self::chassis_up(after)) < 0.996195
        { return false; }
        let sub = |a: [f32; 3], b: [f32; 3]| [a[0]-b[0], a[1]-b[1], a[2]-b[2]];
        let [front, rear] = Self::hubs(before);
        let [next_front, next_rear] = Self::hubs(after);
        let shift = sub(next_rear, rear);
        let axle_delta = sub(sub(next_front, front), shift);
        let lens_delta = sub(sub(after.camera, before.camera), shift);
        let axis = sub(front, rear);
        let along = dot(shift, axis) / dot(axis, axis).sqrt();
        let limit = 0.10 + gap.as_secs_f32() * before.speed_mps.max(after.speed_mps);
        // Allow small suspension changes and a shallow bend. The camera
        // and both axles must have translated together, even on a hitch.
        (-0.10..=limit).contains(&along)
            && dot(shift, shift) - along * along <= (0.10 + 0.08 * along.abs()).powi(2)
            && dot(axle_delta, axle_delta) <= 0.12 * 0.12
            && dot(lens_delta, lens_delta) <= 0.35 * 0.35
    }
    fn from_frame(f: &Frame, now: Instant) -> Option<Self> {
        Self::slow(f).then(|| Self {
            sampled: f.taken, observed: now,
            camera: f.camera, forward: f.camera_forward, up: f.camera_up, fov: f.fov_deg,
            hubs: Self::hubs(f), mounted: f.mounted, still_up: Self::still_up(f),
        })
    }
    fn still_matches(&self, f: &Frame, now: Instant, dismount: bool) -> bool {
        let (Some(a), Some(b)) = (self.still_up, SeatView::still_up(f)) else { return false };
        let near = |p: [f32; 3], q: [f32; 3], radius: f32| {
            let d = [p[0]-q[0], p[1]-q[1], p[2]-q[2]];
            dot(d, d) <= radius * radius
        };
        // matches() bounds readback age to 120 ms and the original pose to
        // 200 ms. Neither deadline can be refreshed by this continuation.
        // The chase camera pulls toward the player as they step off.
        // Keep the stopped chassis, hub, lens and age checks identical.
        let (shift, cosine) = if dismount { (0.35, 0.996195) } else { (0.15, 0.999) };
        self.mounted == f.mounted && self.matches(f, now) && near(self.camera, f.camera, shift)
            && dot(self.forward, f.camera_forward) >= cosine && dot(self.up, f.camera_up) >= cosine
            && (self.fov - f.fov_deg).abs() <= 1.
            && a[2] >= 0.90 && b[2] >= 0.90 && dot(a, b) >= 0.9986
            && self.hubs.into_iter().zip(SeatView::hubs(f)).all(|(p, q)| near(p, q, 0.05))
    }
    fn matches(&self, f: &Frame, now: Instant) -> bool {
        let near = |p: [f32; 3], q: [f32; 3], radius: f32| {
            let d = [p[0]-q[0], p[1]-q[1], p[2]-q[2]];
            dot(d, d) <= radius * radius
        };
        now >= self.observed && now.duration_since(self.observed) <= FRESH
            && now.saturating_duration_since(self.sampled) <= GUIDE_WINDOW
            && Self::slow(f) && near(self.camera, f.camera, 0.70)
            && (self.fov - f.fov_deg).abs() <= 5.
            && dot(self.forward, f.camera_forward) >= 0.985 && dot(self.up, f.camera_up) >= 0.985
            && self.hubs.into_iter().zip(Self::hubs(f)).all(|(a, b)| near(a, b, 0.20))
    }
}

impl Visibility {
    fn live(self, now: Instant, continuing: bool) -> bool {
        // The first handoff always needs both a fresh pose and a fresh proof.
        let limit = if continuing { GUIDE_WINDOW } else { FRESH };
        now.saturating_duration_since(self.proved) <= FRESH
            && now.saturating_duration_since(self.sampled) <= limit
    }
}

// The pause menu has Presents but no world dispatches or script ticks.
// Remember only a confirmed hide at that boundary. Never retain a depth
// buffer or issue a new riding, editing, timing or audio approval here.
#[derive(Clone, Copy)]
struct PausedWorld {
    sequence: u64,
    player: usize,
    tick: u32,
    since: Instant,
    seen: Instant,
    signalled: bool,
    gap: bool,
}
impl PausedWorld {
    fn matches(self, seq: u64, player: usize, now: Instant) -> bool {
        self.sequence == seq && player != 0 && self.player == player &&
            now >= self.seen && now.duration_since(self.seen) <= Duration::from_secs(1)
    }
    fn held(self, tick: u32, paused: bool, now: Instant) -> bool {
        // Some photo cameras drop the pause flag when the sidebar goes
        // away. A continuous pause gap and a stopped simulation clock
        // must corroborate that handoff. A dropped render alone cannot.
        paused || (self.gap && tick == self.tick &&
            (self.signalled || now.saturating_duration_since(self.since) >= GUIDE_WINDOW))
    }
}

struct Session {
    ground_samples: Option<terrain::Heights>,
    sprint: sprint::Sprint,
    preload: preload::RiderLoad,
    floor_m: Option<f32>,
    road: Option<RoadPlane>,
    reported: u8,
    interruptions: [u32; 5],
    confirmed: bool,
    // A positive depth query and a verified donor hide are different facts.
    // Only the latter gives the current frame ownership of its appearance.
    mask_receipts: bool,
    masked: Option<u64>,
    last_pass: Option<Instant>,
    // One already-dispatched visible image can straddle a lens cut or ejection.
    // Keep only its sequence and the original pass time, never its camera.
    ending_lens: Option<(u64, Instant)>,
    paused_world: Option<PausedWorld>,
    resume_card: bool,
    announced: bool,
    bike: Bike,
    generation: u32,
    asset: Arc<Asset>,
    fit: Status,
    pending_street: bool,
    roll: pose::Roll,
    frame: Option<Frame>,
    // One adjacent, already masked rider pose for a viewport recorded
    // across the story/render thread boundary. Never a second live pose.
    previous_ride: Option<Frame>,
    chase: chase::Chase,
    sequence: u64,
    revision: u64,
    // A parked cosmetic edit retires its readbacks without taking the
    // visible mesh away while waiting for the first adjusted pose.
    prior_fit: u64,
    last_sample: Option<Instant>,
    pending_brake: Option<Instant>,
    pending_chain: Option<Instant>,
    chain_test: Option<Instant>,
    acknowledged: Option<Visibility>,
    seat_view: Option<SeatView>,
    stand_since: Option<Instant>,
}

const ORIGIN: pose::Placement = pose::Placement {
    origin: [0.; 3], right: [-1.,0.,0.], forward: [0.,0.,1.], up: [0.,1.,0.], scale: 1.,
};

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0]*b[0] + a[1]*b[1] + a[2]*b[2]
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum MountedHeader { Fresh, Hitch }

impl Session {
    fn new(bike: Bike, generation: u32, asset: Arc<Asset>) -> Self {
        let (fit, pending_street) = Status::defaults(bike, &asset);
        Self {
            sprint: sprint::Sprint::default(),
            ground_samples: None,
            pending_brake: None,
            pending_chain: None,
            chain_test: None,
            preload: preload::RiderLoad::default(),
            bike, generation, fit, pending_street, asset, reported: 0, floor_m: None, road: None,
            roll: pose::Roll::default(), sequence: 0, revision: 0, prior_fit: 0,
            interruptions: [0; 5], confirmed: false, mask_receipts: false, masked: None,
            last_pass: None, resume_card: false, announced: false,
            frame: None, previous_ride: None, chase: chase::Chase::default(), last_sample: None, acknowledged: None, seat_view: None, stand_since: None,
            ending_lens: None,
            paused_world: None,
        }
    }
    fn refresh_street(&mut self, available: bool) {
        if self.pending_street && available {
            self.pending_street = false;
            if self.fit.motor_sound == MotorMix::Off {
                self.fit.motor_sound = MotorMix::Street;
            }
        }
    }
    // A mounted pose counts only once the renderer confirms the rider's
    // own view. The parked-to-mounted transition invalidates old queries.
    // Temporary occlusion or a lost sample must not restart the title.
    fn mounted_replacement(&self, now: Instant) -> bool {
        self.fit.trial && !self.fit.stock && self.asset.mode != Mode::Parked
            && self.frame.as_ref().is_some_and(|f| f.mounted && self.accepts(f, now))
            && self.status(now).drawing
    }
    fn confirmed_ride(&self, bike: Bike, generation: u32, now: Instant) -> bool {
        self.bike == bike && self.generation == generation && self.confirmed
            && self.mask_ready() && self.announced && self.mounted_replacement(now)
    }
    // HUD only. Both presentation paths can sample the same script pose
    // during a long frame. Never feed this wider window back into accepts(),
    // model suppression, or the F10 decision to close after a successful ride.
    fn header_trial(&self, bike: Bike, generation: u32) -> bool {
        self.bike == bike && self.generation == generation && generation != 0
            && self.mask_receipts && self.fit.trial && !self.fit.stock
            && self.asset.mode == Mode::Manual && self.paused_world.is_none()
    }
    fn header_seat(&self, bike: Bike, generation: u32, now: Instant) -> bool {
        self.header_trial(bike, generation) && self.frame.as_ref().is_some_and(|f|
            f.mounted && !f.studio && self.belongs(f) && f.sequence == self.sequence
                && self.last_sample == Some(f.taken)
                && now.checked_duration_since(f.taken).is_some_and(|age| age <= GUIDE_WINDOW))
    }
    // F10 has an exact, successful driver-seat reply. During a close lens
    // cut the plugin can suspend the parked view before the first rider
    // pose. Only the unlettered backdrop can cover the donor in that gap.
    fn checking_view(&self, bike: Bike, generation: u32, source: u8, now: Instant) -> bool {
        if self.announced || draw::unavailable() { return false; }
        match source {
            BIKE_VIEW => self.header_seat(bike, generation, now),
            SUSPENDED => matches!(bike, Bike::Light | Bike::Ultra)
                && self.header_trial(bike, generation) && self.sequence != 0
                && self.frame.is_none() && self.last_sample.is_none() && !self.confirmed,
            _ => false,
        }
    }
    fn mounted_header(&self, bike: Bike, generation: u32, now: Instant) -> Option<MountedHeader> {
        if self.confirmed_ride(bike, generation, now) { return Some(MountedHeader::Fresh); }
        if !self.announced || !self.confirmed || self.fit.occluded || draw::unavailable()
            || !self.header_seat(bike, generation, now) { return None; }
        // Keep an existing title across the exact masked hitch, then across
        // its first fresh receipt while waiting for the next GPU readback.
        // recover_hitch retains the original pass time, never a new deadline.
        let hitch = self.masked_hitch(now).is_some() ||
            (self.acknowledged.is_none() && self.owns_image(now)
                && self.last_pass.is_some_and(|t| now.checked_duration_since(t).is_some_and(|age| age <= FRESH)));
        hitch.then_some(MountedHeader::Hitch)
    }
    fn first_ride_draw(&mut self, now: Instant) -> bool {
        if self.announced || !self.mounted_replacement(now) {
            return false;
        }
        self.announced = true;
        true
    }
    fn dismiss_ride(&mut self, command: u32) -> bool {
        // A suspension (4) may also be a focus change. Hide the card
        // without rearming until the script confirms a parked bike (2).
        if self.announced && matches!(command, 2 | 4) {
            self.announced = command != 2;
            return true;
        }
        false
    }

    fn report_interruption(&mut self, reason: usize, hint: &'static str) {
        self.previous_ride = None;
        self.chase = chase::Chase::default();
        self.paused_world = None;
        self.ending_lens = None;
        self.masked = None;
        self.last_pass = None;
        self.sprint.interrupt();
        self.seat_view = None;
        self.stand_since = None;
        // The handoff state matters even with the optional probe disabled.
        if !std::mem::take(&mut self.confirmed) || !ride_telemetry() { return; }
        let count = self.interruptions[reason].saturating_add(1);
        self.interruptions[reason] = count;
        // Preserve evidence of recurring faults, without logging each frame.
        if count.is_power_of_two() {
            tracing::info!(bike=?self.bike, generation=self.generation, count, hint, "E-Moto drawing interrupted");
        }
    }
    // Consume at most once. A disconnected, parked or paused bike must
    // never inherit the brake state from the last valid sample.
    fn take_brake(&mut self, command: u32, now: Instant) -> bool {
        let signal = self.pending_brake.take();
        command == 3 && matches!(self.bike, Bike::Light | Bike::Ultra)
            && signal.and_then(|t| now.checked_duration_since(t))
                .is_some_and(|age| age <= Duration::from_millis(120))
    }
    // V5 command 11 is renewed by the plugin before each verified pose.
    // Absent on repair. A lost pose cannot affect a replacement generation.
    fn take_chain(&mut self, command: u32, now: Instant) -> bool {
        let pending = self.pending_chain.take();
        matches!(command, 2 | 3) && self.bike == Bike::Ember &&
            pending.and_then(|t| now.checked_duration_since(t))
                .is_some_and(|age| age <= Duration::from_millis(120))
    }
    fn invalidate(&mut self) {
        self.ground_samples = None;
        self.previous_ride = None;
        self.chase = chase::Chase::default();
        self.pending_brake = None;
        self.pending_chain = None;
        self.chain_test = None;
        self.paused_world = None;
        self.ending_lens = None;
        self.prior_fit = 0;
        self.masked = None;
        self.last_pass = None;
        self.sprint.interrupt();
        self.confirmed = false;
        self.road = None;
        self.frame = None;
        self.acknowledged = None;
        self.seat_view = None;
        self.stand_since = None;
        self.fit.occluded = false;
        self.fit.waiting = WAIT_FOR_GUIDES;
        self.revision = self.sequence;
    }
    fn refit(&mut self, now: Instant) {
        self.paused_world = None;
        self.ending_lens = None;
        if self.owns_image(now) && self.fit.stationary &&
            self.frame.as_ref().is_some_and(|f| !f.mounted && !f.studio && SeatView::slow(f)) {
            self.prior_fit = self.sequence;
            self.acknowledged = None;
            self.seat_view = None;
            self.stand_since = None;
            self.fit.waiting = WAIT_FOR_GUIDES;
        } else {
            self.invalidate();
        }
    }
    fn status(&self, now: Instant) -> Status {
        let mut state = self.fit;
        let axles = &self.asset.rig.parts;
        let delta = |i: usize| axles.front.pivot[i] - axles.rear.pivot[i];
        let m = &self.asset.fit;
        let length = m[2] * delta(0) + m[6] * delta(1) + m[10] * delta(2);
        state.wheelbase_mm = (length * state.percent as f32 * 10.).round() as u32;
        state.observed = self.last_sample.is_some_and(|t| now.saturating_duration_since(t) <= FRESH);
        state.stationary &= state.observed;
        state.drawing = state.observed && self.acknowledged.is_some_and(|ack| ack.live(now, self.confirmed));
        if draw::unavailable() {
            state.drawing = false;
            state.occluded = false;
            state.waiting = "Bike renderer stopped. Restore original and check the log.";
        }
        state
    }
    fn mount_candidate(&self, now: Instant) -> bool {
        let s = self.status(now);
        self.asset.mode == Mode::Manual && self.generation != 0 &&
            s.stationary && s.drawing && !s.occluded && !s.stock && self.mask_ready()
    }
    fn refreshing_parked_view(&self, bike: Bike, generation: u32, now: Instant) -> bool {
        self.bike == bike && generation != 0 && self.generation == generation
            && !self.mount_candidate(now) && self.continuing_parked_view(now)
    }
    fn approve_mount(&mut self, bike: Bike, generation: u32, now: Instant) -> bool {
        // Already fitted riders may remount. Never toggle an active trial off.
        self.bike == bike && self.generation == generation && self.mount_candidate(now) &&
            (self.fit.trial || self.edit(Adjustment::Trial, 0, now).is_ok())
    }
    fn edit(&mut self, what: Adjustment, step: i32, now: Instant) -> Result<(), &'static str> {
        let current = self.status(now);
        if what == Adjustment::Compare {
            self.fit.stock = !self.fit.stock;
        } else if what == Adjustment::Trial && self.asset.mode == Mode::Manual && current.trial {
            self.fit.trial = false;
        } else {
            if self.asset.mode != Mode::Manual {
                return Err("This package has a fixed fit.");
            }
            // The mix is local to this custom ride. A/B it without
            // invalidating the last rendered pose or resetting the wheels.
            if what == Adjustment::MotorSound && (current.trial || current.stationary) {
                let mut next = current.motor_sound.step(step);
                if step != 0 {
                    while (next == MotorMix::Solo && !solo_available())
                        || (next == MotorMix::Street && (!solo_available() || current.front_in == 0)) {
                        next = next.step(step);
                    }
                }
                self.fit.motor_sound = next;
                // Cycling back to Off is an explicit choice too.
                self.pending_street = false;
                return Ok(());
            }
            if !current.stationary {
                return Err("Stand beside this parked bike with it in view.");
            }
            if current.trial {
                return Err("End the ride trial before changing the fit.");
            }
            let d = step.signum();
            if current.front_in == 0 && matches!(what, Adjustment::FrontRim | Adjustment::RearRim |
                Adjustment::Ground | Adjustment::GripHeight | Adjustment::GripReach | Adjustment::Livery) {
                return Err("This pack has no matching wheel and body measurements.");
            }
            match what {
                Adjustment::FrontRim => self.fit.front_in = fitting::cycle(current.front_in, &[19, 21], d),
                Adjustment::RearRim => {
                    let sizes = self.bike.rear_rims();
                    self.fit.rear_in = fitting::cycle(current.rear_in, sizes, d);
                }
                Adjustment::Ground => self.fit.ground_cm = (current.ground_cm + d).clamp(-8, 8),
                Adjustment::GripHeight => self.fit.grip_mm = (current.grip_mm + 2*d).clamp(-20, 20),
                Adjustment::GripReach => self.fit.reach_mm = (current.reach_mm + 2*d).clamp(-20, 20),
                Adjustment::Livery => self.fit.style = current.style ^ 1,
                Adjustment::Forward => self.fit.forward_cm = (current.forward_cm+d).clamp(-60,60),
                Adjustment::Height => self.fit.height_cm = (current.height_cm+d).clamp(-100,50),
                Adjustment::Scale => self.fit.percent = (current.percent+d).clamp(80,120),
                Adjustment::Reset => {
                    (self.fit, self.pending_street) = Status::defaults(self.bike, &self.asset);
                }
                Adjustment::Trial if current.drawing && !current.stock && self.mask_ready() => {
                    self.fit.trial = true;
                    // Recheck riding after a refit on the same spawn. Keep the
                    // parked acknowledgement so menu adjustments don't spam logs.
                    self.reported &= 1;
                    if self.owns_image(now) && !current.occluded &&
                        self.frame.as_ref().is_some_and(|f| !f.mounted && SeatView::slow(f))
                    { return Ok(()); }
                    // Arming a ride does not move a single part. Dropping
                    // an already visible parked bike here flashed its donor
                    // before the player even started to mount. Preserve only
                    // the exact stopped view, with the original timestamps.
                    // The first seated pose still invalidates this proof.
                    if self.confirmed && !current.occluded && self.road.is_some()
                        && self.frame.as_ref().is_some_and(|f| !f.mounted && self.belongs(f)
                            && self.acknowledged.and_then(|a| a.view)
                                .is_some_and(|v| v.still_matches(f, now, false)))
                    {
                        return Ok(());
                    }
                }
                Adjustment::Trial => return Err("Show the custom model and wait for a live fit first."),
                Adjustment::Compare | Adjustment::MotorSound => unreachable!(),
            }
        }
        if matches!(what, Adjustment::Compare | Adjustment::Trial) {
            self.invalidate();
        } else {
            self.refit(now);
        }
        Ok(())
    }
    #[cfg(test)]
    fn update(&mut self, s: Sample, mounted: bool, now: Instant) -> Option<Frame> {
        self.update_pose(s.into(), mounted, now)
    }
    #[cfg(test)]
    fn update_pose(&mut self, sample: SampleV2, mounted: bool, now: Instant) -> Option<Frame> {
        self.update_road(sample, None, mounted, now)
    }
    fn update_road(&mut self, sample: SampleV2, road: Option<(f32, f32)>, mounted: bool, now: Instant) -> Option<Frame> {
        let s = sample.pose;
        let (grounded, slope) = road.unwrap_or_default();
        if !(grounded == 0. || grounded == 1.) || !(-0.12..=0.12).contains(&slope)
            || (sample.floor_m == 0. && slope != 0.)
            || (road.is_some() && sample.floor_m != 0. && grounded != 1.)
        { return None; }
        let burnout = sample.burnout == 1.;
        if !(sample.burnout == 0. || (mounted && burnout))
            || !(-25.0..=25.0).contains(&sample.rear_travel_m)
            || (!burnout && sample.rear_travel_m != s.travel_m)
            || (burnout && !(0.0..=0.701).contains(&sample.rear_travel_m) && sample.rear_travel_m != s.travel_m)
            || (sample.floor_m != 0. && !(-0.62..=-0.28).contains(&sample.floor_m))
        { return None; }
        let camera = pose::Placement {
            origin: s.camera, right: s.camera_right, forward: s.camera_forward,
            up: s.camera_up, scale: 1.,
        };
        let mut bike = pose::Placement {
            origin: s.bike, right: s.right, forward: s.forward, up: s.up, scale: 1.,
        };
        if !camera.valid() || !bike.valid() || !(5.0..=150.).contains(&s.fov_deg)
            || !(0.0..=220.).contains(&s.speed_mps) || s.steer_rad.abs() > 1.35
            || !s.steer_rad.is_finite() || !s.travel_m.is_finite() || s.travel_m.abs() > 25.
            || s.bike.into_iter().chain(s.camera).any(|x| x.abs() > 100_000.)
        {
            return None;
        }
        // The parked pass can hide the whole donor. The ridden pass only
        // fades its chassis. Retire every pending query. Only an already
        // confirmed trial with a *fresh* positive in this same view may
        // overlap the new phase's first probe. A script gap is never a handoff.
        if let Some(prev) = &self.frame
            && (prev.mounted != mounted || now.saturating_duration_since(prev.taken) > FRESH)
        {
            let overlap = self.acknowledged
                .filter(|ack| self.confirmed && self.fit.trial && !self.fit.stock &&
                    self.asset.mode == Mode::Manual && !self.fit.occluded &&
                    self.belongs(prev) && prev.mounted != mounted && ack.live(now, false))
                .and_then(|ack| ack.view)
                .filter(|view| view.matches(prev, now));
            let dismount = !mounted && self.road.is_some()
                && overlap.is_some_and(|v| v.mounted && v.still_matches(prev, now, true));
            self.invalidate();
            self.seat_view = overlap;
            self.stand_since = dismount.then_some(now);
            self.fit.waiting = if mounted { "Waiting for the rider view" } else { "Waiting for the parked bike" };
        }
        self.fit.stationary = !mounted && s.speed_mps < 0.3;
        self.last_sample = Some(now);
        // The road in suspension space changes as soon as the nose rises.
        // Do not fall back to the parked fit just because we passed 4 m/s.
        let moving = mounted && s.speed_mps > 0.5;
        // On the stand the frame can lean more than 18 degrees. Only
        // accept that angle at rest with a recently measured road plane.
        // The V4 plugin still checks both wheels, pitch and both normals.
        let resting = !mounted && s.speed_mps <= 0.10 && s.travel_m.abs() <= 0.01;
        let min_up = if moving || resting { 0.85 } else { 0.95 };
        let contact = grounded == 1. && self.fit.front_in != 0 && s.up[2] >= min_up
            && s.forward[2].abs() <= 0.20;
        let ttl = Duration::from_millis(if moving { 85 } else { 240 });
        if !contact || self.road.is_some_and(|p| now.saturating_duration_since(p.measured) > ttl) {
            self.road = None;
        }
        if contact && sample.floor_m != 0. {
            // Take the fresh pair without a low-pass delay while rolling.
            // Only the parked estimate smooths small idle oscillations.
            let (height, slope) = self.road.filter(|_| !moving).map_or((sample.floor_m, slope), |prev| (
                prev.height + (sample.floor_m - prev.height).clamp(-0.035, 0.035) * 0.70,
                prev.slope + (slope - prev.slope).clamp(-0.05, 0.05) * 0.70,
            ));
            if self.road.is_none() {
                tracing::debug!(bike=?self.bike, height, slope, "E-Moto wheel contact plane");
            }
            if moving && s.speed_mps > 4. && self.reported & 16 == 0 {
                self.reported |= 16;
                tracing::info!(bike=?self.bike, speed_mps=s.speed_mps, height, slope,
                    pitch=s.forward[2], "E-Moto moving road sample");
            }
            if resting && self.reported & 32 == 0 {
                self.reported |= 32;
                tracing::info!(bike=?self.bike, height, slope, up=s.up[2], pitch=s.forward[2],
                    "E-Moto parked road sample");
            }
            self.road = Some(RoadPlane { measured: now, height, slope, pitch: s.forward[2] });
        } else if moving && let Some(p) = &mut self.road {
            // Between probes retain local grade through pitch changes.
            // Small-angle adjustment only. Never extend a sample's lifetime.
            p.slope = (p.slope + p.pitch - s.forward[2]).clamp(-0.12, 0.12);
            p.pitch = s.forward[2];
        }
        let contact = contact && (!resting || self.road.is_some());
        if !contact || !resting || self.stand_since.is_some_and(|t| now.saturating_duration_since(t) > STAND_CAMERA) {
            self.stand_since = None;
        }
        if ride_telemetry() {
            static CHECK: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);
            if let Ok(mut last) = CHECK.try_lock()
                && last.is_none_or(|t| now.saturating_duration_since(t) >= std::time::Duration::from_millis(200))
            {
                *last = Some(now);
                tracing::info!(bike=?self.bike, generation=self.generation, mounted, contact, plane=self.road.is_some(),
                    solo=solo_active(), solo_blocks=SOLO_BLOCKS.load(Ordering::Relaxed),
                    street=street_filtered(), street_blocks=motor::street_blocks(),
                    street_phase=?street_filter(),
                    sound=self.fit.motor_sound != MotorMix::Off, speed_mps=s.speed_mps, pitch=s.forward[2],
                    mix=?self.fit.motor_sound, right_z=s.right[2],
                    up=s.up[2], steer=s.steer_rad, heading=s.forward[1].atan2(s.forward[0]).to_degrees(),
                    road_m=self.road.map(|p|p.height), slope=self.road.map(|p|p.slope),
                    grounded, measured_floor=sample.floor_m != 0.,
                    plane_age_ms=self.road.map(|p| now.saturating_duration_since(p.measured).as_millis() as u64),
                    "Ride test geometry");
            }
        }
        if self.fit.front_in != 0 && sample.floor_m != 0. && !burnout
            && s.speed_mps <= 0.10 && s.up[2] >= 0.98 && s.forward[2].abs() <= 0.08
            && s.travel_m.abs() <= 0.01 {
            if self.floor_m.is_none() {
                tracing::info!(bike=?self.bike, floor_m=sample.floor_m, "E-Moto floor calibrated");
            }
            self.floor_m = Some(self.floor_m.map_or(sample.floor_m, |prev| {
                prev + (sample.floor_m - prev).clamp(-0.025, 0.025) * 0.4
            }));
        }
        if self.fit.stock || (!self.fit.trial && !self.fit.stationary) {
            return None;
        }
        let shift = self.fit;
        bike.origin = bike.point([0., shift.height_cm as f32 * 0.01, shift.forward_cm as f32 * 0.01]);
        bike.scale = shift.percent as f32 * 0.01;
        let base = bike.calibrated(self.asset.fit)?;
        let rig = &self.asset.rig;
        // The front wheel travels a longer arc through a bend. Use the
        // inferred steering deflection with a conservative steering limit.
        let front_m = s.travel_m / s.steer_rad.clamp(-0.6, 0.6).cos();
        let wheel_scale = if shift.front_in == 0 { base.scale } else { 1. };
        let roll = rig.advance(self.roll, front_m, sample.rear_travel_m, wheel_scale)?;
        // Do not tare again on a GPU handoff. A rider can be in the process
        // of sitting down while the old occlusion result is being retired.
        let supported = contact && self.road.is_some();
        let extension = if shift.front_in != 0 {
            self.preload.sample(mounted, supported, resting, s.up[2], now)
        } else { 0. };
        let (transforms, applied) = fitting::place(self, base, roll, -s.steer_rad, contact, extension)?;
        if supported { self.preload.applied(applied); }
        if ride_telemetry() && shift.front_in != 0 && self.preload.should_report(applied, mounted) {
            let (seat_y, seat_z) = fitting::saddle(self.bike);
            let body = &transforms[0];
            let seat_z = body[14] + seat_y * body[6] + seat_z * body[10];
            tracing::info!(bike=?self.bike, generation=self.generation, mounted, contact, supported,
                up=s.up[2], pitch=s.forward[2], steer=s.steer_rad, slope=self.road.map(|p| p.slope),
                lift_mm=applied*1000., requested_mm=extension*1000., seat_z,
                floor_m=self.road.map(|r| r.height), front_z=transforms[2][14],
                rear_z=transforms[3][14], crown_z=transforms[1][14],
                "E-Moto suspension");
        }
        self.roll = roll;
        self.sequence = self.sequence.checked_add(1)?;
        Some(Frame {
            studio: false, chain_broken: false, grip_mm: shift.grip_mm, reach_mm: shift.reach_mm,
            jet_power: None, jet_wings: 0., jet_boost: 0., sun: None, sun_strength: 0.,
            bike: Some(self.bike), front_in: shift.front_in, rear_in: shift.rear_in, style: shift.style, burnout, contact,
            mounted, braking: false, speed_mps: s.speed_mps, travel_m: s.travel_m,
            generation: self.generation, sequence: self.sequence, taken: now,
            asset: Arc::clone(&self.asset), transforms,
            camera: s.camera, camera_forward: s.camera_forward, camera_right: s.camera_right,
            camera_up: s.camera_up, fov_deg: s.fov_deg,
        })
    }
    fn belongs(&self, f: &Frame) -> bool {
        f.bike == Some(self.bike) && f.generation == self.generation && Arc::ptr_eq(&f.asset, &self.asset)
            && f.sequence > self.revision && f.sequence <= self.sequence
    }
    fn install_ride_pose(&mut self, next: Frame, retain: bool) {
        // A retained previous pose can supply a better camera match. Share
        // only the chain state, never a transform or visibility receipt.
        let broken = next.chain_broken;
        let keep = retain && self.mask_receipts && self.fit.trial && next.moving_ride();
        self.previous_ride = self.frame.replace(next)
            .filter(|old| keep && old.moving_ride() && self.masked == Some(old.sequence));
        if let Some(old) = &mut self.previous_ride { old.chain_broken = broken; }
    }

    // The tracker projects displacement onto the average forward axis.
    // During a flip that signed distance can pass through zero while both
    // hubs are still moving quickly. Check the hub midpoint and the signed
    // projection independently. Neither is used to extrapolate a pose.
    fn flip_motion(before: &Frame, after: &Frame, lens: [f32; 3]) -> bool {
        if before.contact || after.contact || before.taken >= after.taken
            || dot(SeatView::chassis_up(before), SeatView::chassis_up(after)) < 0.98
        { return false; }
        let [a, b] = [before, after].map(SeatView::hubs);
        let [u, v] = [a, b].map(|[front, rear]| {
            let axis = std::array::from_fn(|i| front[i] - rear[i]);
            let length = dot(axis, axis).sqrt();
            axis.map(|x| x / length)
        });
        if u[2] > -0.75 || v[2] > -0.75 || dot(u, v) < 0.98 { return false; }
        let tangent = std::array::from_fn(|i| u[i] + v[i]);
        let center = std::array::from_fn(|i| ((b[0][i]-a[0][i]) + (b[1][i]-a[1][i])) * 0.5);
        let along = dot(center, tangent) / dot(tangent, tangent).sqrt();
        let delta = std::array::from_fn(|i| center[i] - lens[i]);
        dot(center, center) >= 0.10 * 0.10 && dot(delta, delta) <= 0.10 * 0.10
            && (along - after.travel_m).abs() <= 0.04
    }

    // A moving script tick and the title's viewport can cross in either
    // order. Select only the adjacent pose whose own final camera exactly
    // matches the depth guide. Never estimate travel from the display lag,
    // replace the viewport or alter a pose timestamp/sequence for readback.
    fn adjacent_ride(&self, queued: &Frame, viewport: &crate::dlssfg::Camera, now: Instant) -> Option<&Frame> {
        let before = self.previous_ride.as_ref()?;
        let after = self.frame.as_ref()?;
        let gap = after.taken.checked_duration_since(before.taken)?;
        if !self.mask_receipts || !self.fit.trial || self.fit.occluded || !self.owns_image(now)
            || !self.belongs(queued) || !self.belongs(before) || !self.belongs(after)
            || !before.moving_ride() || !after.moving_ride() || !queued.moving_ride()
            || before.sequence.checked_add(1) != Some(after.sequence) || before.sequence <= self.prior_fit
            || gap > Duration::from_millis(67) || now.checked_duration_since(before.taken)? > FRESH
            || (before.speed_mps - after.speed_mps).abs() > 4.
            || dot(before.camera_forward, after.camera_forward) < 0.98
            || dot(before.camera_up, after.camera_up) < 0.98
            || (before.fov_deg - after.fov_deg).abs() > 1.
            || queued.camera_offset(viewport) < 0.08
        { return None; }
        let same = |f: &Frame| queued.sequence == f.sequence && queued.taken == f.taken;
        let candidate = if same(before) { after } else if same(after) { before } else { return None };
        if !candidate.matches_viewport(viewport) { return None; }
        // A pan, an orbit, or a teleport is not a one-tick chase-camera
        // translation. Compare rigid frame origins, independent of tire
        // contact, steering and wheel travel over a curb.
        let shift = std::array::from_fn(|i| after.transforms[0][12+i] - before.transforms[0][12+i]);
        let lens = std::array::from_fn(|i| after.camera[i] - before.camera[i]);
        if after.travel_m < 0.04 && !Self::flip_motion(before, after, lens) { return None; }
        let delta = std::array::from_fn(|i| shift[i] - lens[i]);
        let limit = 0.20 + 1.5 * gap.as_secs_f32() * before.speed_mps.max(after.speed_mps);
        (dot(shift, shift) <= limit.min(2.).powi(2) && dot(shift, lens) > 0.
            && dot(delta, delta) <= 0.35 * 0.35).then_some(candidate)
    }
    // The original V5 bridge predates suppression receipts. Only a new
    // binding may opt in. A pause or seat change clears the receipt but
    // must never silently downgrade the rest of this spawn to that bridge.
    fn require_mask_receipts(&mut self, bike: Bike, generation: u32) -> bool {
        if self.bike != bike
            || generation == 0 || self.generation != generation || self.asset.mode != Mode::Manual
            || self.sequence != 0
        { return false; }
        self.mask_receipts = true;
        true
    }
    fn mask_ready(&self) -> bool {
        !self.mask_receipts || (self.confirmed && self.masked == Some(self.sequence))
    }
    fn mark_masked(&mut self, now: Instant) -> bool {
        let Some(f) = &self.frame else { return false };
        if !self.confirmed || self.fit.stock || self.asset.mode != Mode::Manual
            || f.sequence != self.sequence || now < f.taken || now.duration_since(f.taken) > FRESH
        { return false; }
        self.masked = Some(f.sequence);
        true
    }
    // Exact script-confirmed hide + a functioning geometry pass. A camera
    // orbit can produce zero pixels for many consecutive frames. That is
    // normal occlusion, not permission to swap in a different motorcycle.
    // A missing dispatch cannot extend the watchdog by submitting poses.
    fn owns_image(&self, now: Instant) -> bool {
        self.confirmed && !self.fit.stock && self.asset.mode == Mode::Manual &&
            self.frame.as_ref().is_some_and(|f| self.masked == Some(f.sequence) &&
                now >= f.taken && now.duration_since(f.taken) <= FRESH &&
                self.last_pass.is_some_and(|t| now.saturating_duration_since(t) <= GUIDE_WINDOW))
    }
    // On ejection the script reports the same bike without a rider while
    // both wheels are still moving. The stopped seat comparison cannot
    // describe that handoff. Require a verified fade AND a positive draw
    // before retiring the rider, never just a successful zero-pixel pass.
    fn masked_exit(&self, now: Instant) -> Option<(&Frame, Instant)> {
        let f = self.frame.as_ref()?;
        let ack = self.acknowledged?;
        if !f.moving_ride() || !self.mask_receipts || !self.fit.trial || self.fit.occluded
            || !self.same_mask() || !self.belongs(f) || !self.owns_image(now)
            || self.last_sample != Some(f.taken) || f.sequence <= self.prior_fit
            || self.last_pass != Some(ack.proved) || now < ack.proved || !ack.live(now, false)
        { return None; }
        Some((f, ack.proved))
    }
    // Compare both measured hubs across one script step. A crash can kill
    // speed, contact and the chase camera at once. The signed travel still
    // has to agree with the chassis. Never predict the bike from the lens.
    fn same_moving_exit(&self, before: &Frame, next: &Frame) -> bool {
        let Some(gap) = next.taken.checked_duration_since(before.taken) else { return false };
        if !self.mask_receipts || !self.fit.trial || self.fit.stock || self.fit.occluded
            || self.asset.mode != Mode::Manual || !before.moving_ride() || next.mounted || next.studio
            || next.burnout || !self.belongs(next) || self.revision != before.sequence
            || before.sequence.checked_add(1) != Some(next.sequence) || before.bike != next.bike
            || before.generation != next.generation || !Arc::ptr_eq(&before.asset, &next.asset)
            || gap > Duration::from_millis(67) || next.travel_m <= 0.01
        { return false; }
        let [front, rear] = SeatView::hubs(before);
        let [new_front, new_rear] = SeatView::hubs(next);
        let sub = |a: [f32; 3], b: [f32; 3]| [a[0]-b[0], a[1]-b[1], a[2]-b[2]];
        let shift = sub(new_rear, rear);
        let twist = sub(sub(new_front, front), shift);
        let axle = sub(front, rear);
        let along = dot(shift, axle) / dot(axle, axle).sqrt();
        let limit = (0.35 + 1.5 * before.speed_mps * gap.as_secs_f32()).min(4.);
        dot(shift, shift) <= limit * limit && dot(twist, twist) <= 0.45 * 0.45
            && (along - next.travel_m).abs() <= 0.25
            && dot(shift, shift) - along * along <= (0.30 + 0.15 * along.abs()).powi(2)
    }
    fn continue_exit(&mut self, before: &Frame, pass: Instant, next: &Frame) -> bool {
        if !self.same_moving_exit(before, next) { return false; }
        // update_road retired the rider's proof and mask. The empty
        // chassis needs a new suppression receipt before it can display.
        self.last_pass = Some(pass);
        self.ending_lens = Some((before.sequence, pass));
        true
    }
    // A repeated dispatch was observed at 125/127 ms, with a positive
    // readback only 64/72 ms old for that exact sequence. Never extend
    // the script timeout, start a ride, or refresh the original proof.
    fn masked_hitch(&self, now: Instant) -> Option<(&Frame, Instant)> {
        let f = self.frame.as_ref()?;
        let age = now.checked_duration_since(f.taken)?;
        // Ember can use this short recovery only when the plugin has
        // negotiated per-pose donor suppression for this spawn.
        let eligible = matches!(self.bike, Bike::Light | Bike::Ultra)
            || (self.bike == Bike::Ember && self.mask_receipts);
        if age <= FRESH || age > GUIDE_WINDOW || self.last_sample != Some(f.taken)
            || !eligible || !self.fit.trial || self.fit.occluded
            || !f.mounted || f.studio || f.burnout || !f.contact || !self.same_mask()
            || !self.belongs(f) || f.sequence <= self.prior_fit
        { return None; }
        let ack = self.acknowledged?;
        (ack.sequence == f.sequence && ack.sampled == f.taken && self.last_pass == Some(ack.proved)
            && now >= ack.proved && ack.live(now, true)).then_some((f, ack.proved))
    }
    fn recover_hitch(&mut self, before: &Frame, pass: Instant, next: &Frame) -> bool {
        if !self.belongs(next) || self.revision != before.sequence
            || !SeatView::same_ride(before, next) { return false; }
        // update_road retired every pre-hitch query. Carry just the
        // original pass deadline until a current pose gets its own result.
        self.last_pass = Some(pass);
        true
    }
    fn repeated_hitch(&self, f: &Frame, now: Instant) -> bool {
        self.masked_hitch(now).is_some_and(|(live, _)| self.belongs(f)
            && live.sequence == f.sequence && live.taken == f.taken && !f.studio && f.mounted
            && live.transforms == f.transforms)
    }
    fn finish_stopped_hitch(&self, f: &Frame, now: Instant) -> bool {
        if !self.repeated_hitch(f, now) { return false; }
        let Some(view) = self.acknowledged.and_then(|ack| ack.view) else { return false };
        if view.still_matches(f, now, false) { return true; }
        // The Ultra settled at 0.141 m/s while the upscaler repeated the
        // exact same image. Allow that image only, never a moving reprojection.
        self.mask_receipts && matches!(self.bike, Bike::Light | Bike::Ultra)
            && f.contact && !f.burnout && f.speed_mps <= 0.20 && f.travel_m.abs() <= 0.01
            && SeatView::chassis_up(f)[2] >= 0.90 && view.mounted && view.matches(f, now)
            && self.frame.as_ref().is_some_and(|live| live.camera == f.camera
                && live.camera_forward == f.camera_forward && live.camera_right == f.camera_right
                && live.camera_up == f.camera_up && live.fov_deg == f.fov_deg
                && live.speed_mps == f.speed_mps && live.travel_m == f.travel_m)
    }
    // A long Present can separate the first already-masked rider image
    // from the next script tick before the first rider readback. Finish
    // only that queued picture with its own lens and depth. The stand
    // must have been verified when both poses were captured. This cannot
    // issue a new guide, grant the seat, or renew the watchdog.
    fn finish_mount_pair(&self, f: &Frame, now: Instant) -> bool {
        let (Some(live), Some(stand), Some(pass)) = (&self.frame, self.seat_view, self.last_pass)
            else { return false };
        if !self.mask_receipts || !matches!(self.bike, Bike::Light | Bike::Ultra)
            || self.announced || !self.fit.trial || self.fit.occluded || !self.same_mask()
            || self.acknowledged.is_some() || self.paused_world.is_some() || stand.mounted
            || !self.belongs(f) || !self.belongs(live) || self.last_sample != Some(live.taken)
            || f.sequence.checked_add(1) != Some(live.sequence) || f.sequence <= self.prior_fit
            || pass > f.taken || stand.observed > f.taken || f.taken >= live.taken || live.taken > now
            || now.duration_since(f.taken) > GUIDE_WINDOW || now.duration_since(live.taken) > FRESH
            || live.taken.duration_since(pass) > GUIDE_WINDOW
            || live.taken.duration_since(f.taken) > Duration::from_millis(67)
        { return false; }
        [f, live].into_iter().all(|p| p.mounted && !p.studio && p.contact && SeatView::slow(p)
            && SeatView::chassis_up(p)[2] >= 0.90 && stand.same_chassis(p))
            && SeatView::from_frame(f, f.taken).is_some_and(|view| view.matches(live, live.taken))
    }
    fn can_continue_motor(&self, command: u32) -> bool {
        command == 3 && self.announced && self.fit.trial && self.fit.motor_sound != MotorMix::Solo
    }
    fn continuing_motor(&self, now: Instant, command: u32) -> bool {
        // Losing sight of the bike for a frame must not restart the
        // winding. Never prolong a whole-game mute on a missing query.
        self.can_continue_motor(command) && self.owns_image(now) &&
            self.frame.as_ref().is_some_and(|f| f.mounted && !f.studio)
    }
    fn orbit(&mut self, s: Sample, now: Instant) -> bool {
        let camera = pose::Placement {
            origin: s.camera, right: s.camera_right, forward: s.camera_forward,
            up: s.camera_up, scale: 1.,
        };
        self.orbit_lens(camera, s.fov_deg, now)
    }
    fn retire_lens(&mut self, sequence: u64) {
        self.previous_ride = None;
        self.chase = chase::Chase::default();
        // Both callers have checked owns_image() on this exact sequence.
        // Retire its proof immediately. Only presentation can use this tag.
        // A zero-pixel pass may keep the hide but revoke the frame.
        // Never make a revoked dispatch eligible again.
        self.ending_lens = self.last_pass
            .filter(|_| self.masked == Some(sequence) && sequence > self.revision)
            .map(|pass| (sequence, pass));
        self.revision = sequence;
    }
    fn orbit_lens(&mut self, camera: pose::Placement, fov: f32, now: Instant) -> bool {
        if !self.owns_image(now) { return false; }
        self.move_lens(camera, fov, now)
    }
    fn move_lens(&mut self, camera: pose::Placement, fov: f32, now: Instant) -> bool {
        if !(5.0..=150.).contains(&fov) || !camera.valid()
            || camera.origin.into_iter().any(|v| v.abs() > 100_000.)
        { return false; }
        let Some(next) = self.sequence.checked_add(1) else { return false };
        if self.frame.as_ref().is_some_and(|f| !f.studio) {
            self.retire_lens(self.sequence);
        }
        let Some(f) = self.frame.as_mut() else { return false };
        if !f.studio {
            self.resume_card = self.announced && f.mounted;
            self.sprint.interrupt();
            self.acknowledged = None;
            self.last_sample = None;
            self.seat_view = None;
            self.stand_since = None;
        }
        // Change the lens only. Retain all four world transforms, tire
        // rotations, suspension, contact, lighting and the exact same mesh.
        self.sequence = next;
        f.sequence = next;
        f.studio = true;
        f.taken = now;
        f.camera = camera.origin;
        f.camera_right = camera.right;
        f.camera_up = camera.up;
        f.camera_forward = camera.forward;
        f.fov_deg = fov;
        true
    }
    fn same_mask(&self) -> bool {
        self.confirmed && !self.fit.stock && self.asset.mode == Mode::Manual &&
            self.last_pass.is_some() && self.masked == Some(self.sequence) &&
            self.frame.as_ref().is_some_and(|f| f.sequence == self.sequence &&
                f.bike == Some(self.bike) && f.generation == self.generation &&
                Arc::ptr_eq(&f.asset, &self.asset))
    }
    // Read this before update_road retires the parked frame. Only a fresh
    // positive result on this exact stationary stand can qualify its grade.
    fn verified_stand_slope(&self, now: Instant) -> Option<f32> {
        let f = self.frame.as_ref()?;
        let road = self.road?;
        if !matches!(self.bike, Bike::Light | Bike::Ultra) || f.mounted || f.studio
            || !self.mask_receipts || !self.same_mask() || !self.owns_image(now)
            || !self.fit.trial || self.fit.occluded || !self.belongs(f)
            || now.checked_duration_since(road.measured)? > GUIDE_WINDOW
            || !self.acknowledged?.view?.still_matches(f, now, false)
        { return None; }
        Some(road.slope)
    }
    fn observe_menu(&mut self, stamp: Option<StoryStamp>, paused: bool, gap: bool, now: Instant) {
        let prev = self.paused_world.take();
        let Some((tick, player)) = stamp else { return };
        if player == 0 || !self.same_mask() { return; }
        if let Some(mut p) = prev {
            if !p.matches(self.sequence, player, now) { return; }
            if paused || (gap && (p.signalled || tick == p.tick)) || p.held(tick, paused, now) {
                p.gap |= gap;
                p.signalled |= paused;
                p.seen = now;
                if p.tick != tick {
                    p.since = now;
                    p.tick = tick;
                }
                self.paused_world = Some(p);
            }
            return;
        }
        if !(paused || gap) || !self.owns_image(now) { return; }
        self.paused_world = Some(PausedWorld {
            sequence: self.sequence, player, tick, since: now, seen: now, signalled: paused, gap,
        });
        if *RIDE_PROBE {
            tracing::info!(bike=?self.bike, generation=self.generation, tick, paused, gap,
                "E-Moto paused scene latched");
        }
    }
    fn paused_lens(&mut self, stamp: Option<StoryStamp>, paused: bool,
                   camera: pose::Placement, fov: f32, now: Instant) -> bool {
        let Some((tick, player)) = stamp else { self.paused_world = None; return false; };
        if player == 0 || self.paused_world.is_some_and(|p| !p.matches(self.sequence, player, now)) {
            return false;
        }
        let held = self.paused_world.is_some_and(|p|
            p.matches(self.sequence, player, now) && p.held(tick, paused, now));
        if !self.same_mask() || !(held || (paused && self.owns_image(now))) { return false; }
        if !self.move_lens(camera, fov, now) { return false; }
        self.masked = Some(self.sequence);
        if let Some(p) = &mut self.paused_world {
            p.sequence = self.sequence;
        }
        true
    }
    fn studio_pass(&mut self, f: &Frame, now: Instant) {
        // Re-polling a completed submission cannot keep the renderer alive.
        if f.studio && self.accepts(f, now) && self.last_pass.is_none_or(|t| t < f.taken) {
            self.last_pass = Some(f.taken);
        }
    }
    fn same_seat_view(&self, now: Instant) -> bool {
        self.acknowledged.is_none() && self.seat_view.is_some_and(|view|
            self.frame.as_ref().is_some_and(|f| self.belongs(f) && view.matches(f, now)))
    }
    // A stationary shot can queue for several frames before the positive
    // query returns. Continue the picture only while that readback is fresh
    // and the exact parked view is still present. This never changes status,
    // approves a mount, accepts a stale query or restarts a lost view.
    fn continuing_parked_view(&self, now: Instant) -> bool {
        self.continuing_still_view(now, None)
    }
    // A repeated dispatch can carry a pose whose positive result was
    // already consumed. It cannot renew that proof. While both views still
    // match, allow just the already-displaying picture with its own depth.
    fn continuing_still_view(&self, now: Instant, guide: Option<&Frame>) -> bool {
        if !self.confirmed || self.fit.stock || self.fit.occluded || self.asset.mode != Mode::Manual
        { return false; }
        let (Some(ack), Some(f)) = (self.acknowledged, &self.frame) else { return false };
        // A manual preview has no trial until the player confirms the seat.
        // Require a calibrated stationary fit on a measured road before then.
        if !self.fit.trial && (f.mounted || !self.fit.stationary || self.fit.front_in == 0 || self.road.is_none())
        { return false; }
        if !self.belongs(f) || ack.sequence <= self.revision || ack.sequence >= f.sequence
            || self.last_sample != Some(f.taken) || now < f.taken || now.duration_since(f.taken) > FRESH
        { return false; }
        let Some(view) = ack.view else { return false };
        // Only the presentation decision for an already proven parked
        // frame. Never admit a late query, a first draw or a mount this way.
        let dismount = guide.is_none() && self.fit.trial && !f.mounted && self.road.is_some()
            && self.stand_since.is_some_and(|t| ack.sampled >= t && now >= t
                && now.duration_since(t) <= STAND_CAMERA);
        if !view.still_matches(f, now, dismount) { return false; }
        match guide {
            None => !f.mounted && self.fit.stationary,
            Some(g) => self.belongs(g) && g.sequence < f.sequence && g.taken <= f.taken
                && now.duration_since(g.taken) <= GUIDE_WINDOW && view.still_matches(g, now, false),
        }
    }
    fn guide(&self, now: Instant) -> Option<Guide> {
        let frame = self.frame.as_ref()?;
        if now.saturating_duration_since(frame.taken) > FRESH { return None; }
        // Response 1 keeps the original visible both while riding and on
        // the stand (including after a brief loss of GPU confirmation).
        // Probe against this view's depth without displaying a second bike.
        // Only a subsequent script response 2 hides or fades the donor.
        // Static comparison packs never hide it, so they must draw directly.
        // In a negotiated session the GPU can run between the request to
        // fade the chassis and the script's verification. Keep that queued
        // picture private even if the receipt arrives before Present.
        let probe_only = self.asset.mode != Mode::Parked && (!self.confirmed || !self.mask_ready());
        Some(Guide { frame: frame.clone(), probe_only })
    }
    // A dispatch captured the old pose, camera and depth before the switch,
    // but the host has not presented that same image yet. Allow it once,
    // strictly for display. A lens cut requires the same frozen bike. The
    // only moving case is the verified last rider image on an ejection.
    fn take_ending_lens(&mut self, f: &Frame, displaying: bool, now: Instant) -> bool {
        let (Some((seq, pass)), Some(live)) = (self.ending_lens, &self.frame) else { return false };
        if !displaying || !self.confirmed || self.fit.stock || self.asset.mode != Mode::Manual
            || f.sequence != seq || seq != self.revision || seq <= self.prior_fit
            || !self.belongs(live) || live.sequence != self.sequence
            || f.bike != Some(self.bike) || f.generation != self.generation
            || !Arc::ptr_eq(&f.asset, &self.asset)
            || f.taken > live.taken || now < live.taken || now.duration_since(f.taken) > FRESH
            || now < pass || now.duration_since(pass) > GUIDE_WINDOW || self.last_pass.is_none()
            // Commands 7 and 8 are separate. The previous hide is still
            // owned while the script confirms the unchanged new view.
            || (self.masked != Some(seq) && self.masked != Some(live.sequence))
        { return false; }
        let lens_cut = f.studio != live.studio && f.mounted == live.mounted && f.transforms == live.transforms;
        if !lens_cut && !(self.masked == Some(live.sequence) && self.same_moving_exit(f, live)) {
            return false;
        }
        self.ending_lens = None;
        true
    }
    // The upscaler can dispatch the last seated pose just before a script
    // tick retires it. Present that guide only with its own depth/camera,
    // never as proof for the next phase. No older sequence is eligible.
    fn finishing_seat_guide(&self, f: &Frame, now: Instant) -> bool {
        if !self.confirmed || !self.fit.trial || self.fit.stock || self.fit.occluded
            || self.asset.mode != Mode::Manual || f.sequence != self.revision
            || f.bike != Some(self.bike) || f.generation != self.generation
            || !Arc::ptr_eq(&f.asset, &self.asset) || !self.same_seat_view(now)
        { return false; }
        let Some(live) = &self.frame else { return false };
        if f.mounted == live.mounted || f.taken > live.taken || now < live.taken
            || now.duration_since(f.taken) > FRESH
            || !self.seat_view.is_some_and(|view| view.matches(f, now))
        { return false; }
        // During dismount a ground probe can miss for a tick. Allow the
        // existing suspension tolerance, but neither rolling nor tipping.
        let stopped = |x: &Frame| x.speed_mps <= 0.10 && x.travel_m.abs() <= 0.01;
        let (a, b) = (SeatView::chassis_up(f), SeatView::chassis_up(live));
        stopped(f) && stopped(live) && a[2] >= 0.90 && b[2] >= 0.90 && dot(a, b) >= 0.9986
            && SeatView::hubs(f).into_iter().zip(SeatView::hubs(live)).all(|(p, q)| {
                let (x, y) = (p[0] - q[0], p[1] - q[1]);
                x*x + y*y <= 0.05 * 0.05
            })
    }
    fn accepts(&self, f: &Frame, now: Instant) -> bool {
        if !self.belongs(f) || self.frame.as_ref().is_some_and(|live| live.studio != f.studio) { return false; }
        let age = now.saturating_duration_since(f.taken);
        if age <= FRESH { return true; }
        // On a slow queue the next *new* parked query can complete 3-4
        // ticks late. Consume it only while already showing this same
        // grounded view. The previous frame must still have a recent GPU
        // proof, and a repeated dispatch may never renew that proof.
        // acknowledge() stamps parked authority at f.taken, so this can
        // continue its picture but cannot authorize a mount or edit.
        if !f.mounted {
            return self.acknowledged.is_some_and(|a| a.sequence < f.sequence)
                && self.continuing_still_view(now, Some(f));
        }
        // A slow present can be three or four script ticks behind. Keep
        // *its own* pose with that picture, never paste a newer pose over
        // old depth. Only continue an already confirmed ride with live
        // script samples and positive GPU evidence. A stale frame cannot
        // initiate a handoff, resume a lost ride or extend its own proof.
        age <= GUIDE_WINDOW && self.confirmed
            && self.acknowledged.is_some_and(|ack| ack.sequence < f.sequence && ack.live(now, self.confirmed))
            && self.frame.as_ref().is_some_and(|live| live.mounted && live.sequence > f.sequence
                && now.saturating_duration_since(live.taken) <= FRESH)
    }
    fn acknowledge(&mut self, f: &Frame, now: Instant) {
        if f.sequence <= self.prior_fit { return; }
        if f.studio { self.studio_pass(f, now); return; }
        if self.accepts(f, now)
            && self.acknowledged.is_none_or(|ack| f.sequence > ack.sequence)
        {
            // A positive mounted GPU result proves visibility at readback.
            // Charge queue time to the guide limit, not twice against the
            // 120 ms watchdog. Parked selection retains its strict pose age.
            self.seat_view = None;
            self.last_pass = Some(now);
            self.acknowledged = Some(Visibility {
                sequence: f.sequence, sampled: f.taken, proved: if f.mounted { now } else { f.taken },
                view: SeatView::from_frame(f, now),
            });
            // Once parked per spawn, then mounted and moving per trial.
            // Use the submitted sample paired with a positive GPU result,
            // never a later driver tick.
            let moving = f.mounted && f.speed_mps > 0.5 && f.travel_m.abs() > 0.002;
            let phase = if f.burnout { 8 } else if moving { 4 } else if f.mounted { 2 } else { 1 };
            if self.reported & phase == 0 {
                self.reported |= phase;
                tracing::info!(bike=?self.bike, generation=f.generation,
                    mounted=f.mounted, moving, speed_mps=f.speed_mps,
                    scale=self.fit.percent, forward_cm=self.fit.forward_cm,
                    height_cm=self.fit.height_cm, burnout=f.burnout, front_in=f.front_in, rear_in=f.rear_in,
                    ground_cm=self.fit.ground_cm, grip_mm=f.grip_mm, reach_mm=f.reach_mm, style=f.style,
                    "E-Moto visible samples confirmed");
            }
            self.fit.occluded = false;
            self.fit.waiting = WAIT_FOR_GUIDES;
        }
    }
    fn missed(&mut self, f: &Frame, now: Instant, hint: &'static str) {
        if f.sequence <= self.prior_fit { return; }
        if f.studio {
            if matches!(hint, "zero visible samples" | "outside camera frustum") { self.studio_pass(f, now); }
            return;
        }
        // Completion order of separate allocator slots is not necessarily
        // their submission order. A late zero must not cancel a newer draw.
        let accepted = self.accepts(f, now);
        if (accepted || self.repeated_hitch(f, now))
            && self.acknowledged.is_none_or(|ack| f.sequence >= ack.sequence)
        {
            if accepted && matches!(hint, "zero visible samples" | "outside camera frustum") {
                self.last_pass = Some(now);
            } else {
                self.masked = None;
                self.last_pass = None;
            }
            self.acknowledged = None;
            self.seat_view = None;
            self.stand_since = None;
            self.revision = f.sequence;
            self.sprint.interrupt();
            self.fit.occluded = true;
            self.fit.waiting = hint;
        }
    }
    fn skipped(&mut self, f: &Frame, hint: &'static str) {
        if f.studio || f.sequence <= self.prior_fit { return; }
        // A missing guide or busy frame isn't evidence of occlusion. Revoke
        // the last positive result, without rejecting newer in-flight work.
        if !self.belongs(f) || self.acknowledged.is_some_and(|ack| ack.sequence > f.sequence)
        { return; }
        self.seat_view = None;
        self.stand_since = None;
        self.fit.waiting = hint;
        self.fit.occluded = false;
        self.sprint.interrupt();
        if let Some(ack) = self.acknowledged.take() {
            self.revision = self.revision.max(ack.sequence);
        }
    }
}

// Do not keep stale frames when an earlier dispatch finishes after a new
// selection. No lock held across driver work, I/O, or SDK callbacks.
pub(crate) fn active() -> bool {
    SOURCE.load(Ordering::Acquire) != UNBOUND || deck::active()
}

/// The temporary F10 backdrop cannot authorize a mount or display a name.
pub(crate) fn checking_view(bike: Bike, generation: u32) -> bool {
    if story_paused() { return false; }
    let Ok(guard) = LIVE.lock() else { return false };
    !deck::active() && guard.as_ref().is_some_and(|s|
        s.checking_view(bike, generation, SOURCE.load(Ordering::Acquire), Instant::now()))
}

/// Read authorization and fade eligibility together. A missed opportunistic
/// read here would leave donor text in the frame generator's history. As in
/// current(), hold LIVE only for the CPU check, after all resource setup.
pub(crate) fn mounted_header(bike: Bike, generation: u32) -> Option<MountedHeader> {
    if story_paused() { return None; }
    let guard = LIVE.lock().ok()?;
    if !bike_view() { return None; }
    guard.as_ref()?.mounted_header(bike, generation, Instant::now())
}

/// Spawn handoff always requires fresh, mounted draw evidence.
pub fn mounted_ride(bike: Bike, generation: u32, now: Instant) -> bool {
    if !bike_view() { return false; }
    let Ok(guard) = LIVE.try_lock() else { return false };
    guard.as_ref().is_some_and(|s| s.confirmed_ride(bike, generation, now))
}

/// F9 may skip a refresh rather than wait for the game thread or a GPU query.
pub(crate) fn ride_result() -> Option<(Bike, f32, Option<f32>)> {
    if !bike_view() { return None; }
    let guard = LIVE.try_lock().ok()?;
    let s = guard.as_ref()?;
    let frame = s.frame.as_ref()?;
    if !s.confirmed || !s.fit.trial || !frame.mounted || !s.status(Instant::now()).drawing {
        return None;
    }
    let (peak, elapsed) = s.sprint.result()?;
    Some((s.bike, peak, elapsed))
}
/// Only stages a brake input for the next mounted pose. It cannot
/// refresh a stale pose, approve a seat or request a visibility change.
pub fn brake_signal(bike: Bike, generation: u32) -> u32 {
    if !bike_view() || !matches!(bike, Bike::Light | Bike::Ultra) { return 0; }
    let mut guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(s) = guard.as_mut().filter(|s| s.bike == bike && s.generation == generation) else { return 0 };
    s.pending_brake = Some(Instant::now());
    1
}

fn test_chain_enabled() -> bool {
    static ENABLED: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
        ["VICE_VISOR_CHAIN_BREAK", "VICE_VISOR_RIDE_REPLAY"].iter()
            .all(|key| std::env::var(key).as_deref() == Ok("1"))
    });
    *ENABLED
}

fn has_chain(s: &Session) -> bool {
    s.bike == Bike::Ember && s.mask_receipts && chain::available(&s.asset)
}

/// Ride status for the repair prompt. Never wait on the live renderer from F9.
pub fn chain_broken() -> bool {
    if !bike_view() { return false; }
    LIVE.try_lock().is_ok_and(|guard| guard.as_ref().is_some_and(|s|
        has_chain(s) && s.frame.as_ref().is_some_and(|f| f.mounted && f.chain_broken)))
}

/// Keep the test button stable while a menu is open. Revalidate the live
/// seat again at selection time and on the story thread before applying.
pub fn chain_test_ride() -> Option<u32> {
    if !test_chain_enabled() || !bike_view() { return None; }
    let guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    guard.as_ref().filter(|s| has_chain(s)).map(|s| s.generation)
}

pub fn request_chain_test(generation: u32) -> &'static str {
    if !test_chain_enabled() || !bike_view() { return "Test unavailable."; }
    let mut guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(s) = guard.as_mut().filter(|s| has_chain(s) && s.generation == generation)
        else { return "Ride the Ember MX first."; };
    let now = Instant::now();
    if !s.confirmed || !s.fit.trial || !s.frame.as_ref().is_some_and(|f|
        f.mounted && !f.studio && f.speed_mps <= 0.1 && now.saturating_duration_since(f.taken) < FRESH) {
        return "Stop the Ember on level ground first.";
    }
    if s.frame.as_ref().is_some_and(|f| f.chain_broken) { return "Use Repair to replace the chain."; }
    s.chain_test = Some(now);
    "Chain test requested. Use Repair to restore drive."
}

pub fn take_chain_test(bike: Bike, generation: u32) -> u32 {
    if bike != Bike::Ember || !test_chain_enabled() || !bike_view() { return 0; }
    let mut guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(s) = guard.as_mut().filter(|s| has_chain(s) && s.generation == generation) else { return 0 };
    u32::from(s.chain_test.take().is_some_and(|request| request.elapsed() < Duration::from_secs(2)))
}

/// Damage is visual only here. The caller may apply the gameplay penalty
/// only after a positive reply for its exact model, mesh and session.
pub fn chain_signal(bike: Bike, generation: u32) -> u32 {
    if bike != Bike::Ember || generation == 0 || !bike_view() { return 0; }
    let mut guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(s) = guard.as_mut().filter(|s| s.bike == bike && s.generation == generation
        && s.mask_receipts && chain::available(&s.asset)) else { return 0 };
    s.pending_chain = Some(Instant::now());
    1
}

/// V5 control 10 declares support for per-pose hide receipts. It neither
/// authorizes a mount nor confirms a hide on its own.
pub fn require_mask_receipts(bike: Bike, generation: u32) -> u32 {
    if !bike_view() || !draw::accepting() { return 0; }
    let mut guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    u32::from(guard.as_mut().is_some_and(|s| s.require_mask_receipts(bike, generation)))
}

pub fn suppressed(bike: Bike, generation: u32) -> u32 {
    if !bike_view() || !draw::accepting() { return 0; }
    let mut guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    u32::from(guard.as_mut().is_some_and(|s| s.bike == bike && s.generation == generation &&
        s.mark_masked(Instant::now())))
}

pub fn photo_camera(bike: Bike, generation: u32, camera: Sample) -> u32 {
    if !bike_view() || !draw::accepting() { return 0; }
    let mut guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(s) = guard.as_mut().filter(|s| s.bike == bike && s.generation == generation) else { return 0 };
    let entering = s.frame.as_ref().is_some_and(|f| !f.studio);
    if !s.orbit(camera, Instant::now()) { return 0; }
    if entering {
        motor::stop();
        nameplate::suspend();
        tracing::info!(?bike, generation, "E-Moto camera orbit started");
    }
    2
}

/// Called for every presentation, including the 2D-only pause menu. There
/// is no world upscaler dispatch on which to observe this transition.
pub(crate) fn observe_pause(no_dispatch: bool) {
    if !bike_view() { return; }
    let paused = story_paused();
    let stamp = story_stamp();
    let mut guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = guard.as_mut() {
        s.observe_menu(stamp, paused, no_dispatch, Instant::now());
    }
}

/// When the title pauses the script fiber, the only allowed source of
/// camera-only updates is a positively paused world and its actual viewport.
/// The same frame still has to pass View::of and the scene depth test.
pub(crate) fn dispatch_guide(camera: impl FnOnce() -> Option<crate::dlssfg::Camera>) -> Option<Guide> {
    if !bike_view() { return guide(); }
    let paused = story_paused();
    let stamp = story_stamp();
    let mut guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    let s = guard.as_mut()?;
    if !paused && s.paused_world.is_none() { return s.guide(Instant::now()); }
    let Some(camera) = camera() else { return s.guide(Instant::now()); };
    let axis = |i: usize| [camera.matrix[i][0], camera.matrix[i][1], camera.matrix[i][2]];
    let placement = pose::Placement {
        origin: axis(3), right: axis(0), up: axis(1), forward: axis(2).map(|v| -v), scale: 1.,
    };
    let now = Instant::now();
    let entering = s.frame.as_ref().is_some_and(|f| !f.studio);
    if s.paused_lens(stamp, paused, placement, camera.fov_degrees, now) {
        if entering {
            motor::stop();
            nameplate::suspend();
            tracing::info!(bike=?s.bike, generation=s.generation, "E-Moto paused viewport active");
        }
    }
    s.guide(now)
}

pub(crate) fn guide() -> Option<Guide> {
    if !bike_view() {
        return deck::frame().map(|frame| Guide { frame, probe_only: false });
    }
    let guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    guard.as_ref()?.guide(Instant::now())
}

/// The dispatch's camera and depth are fixed. A script publishing on
/// another thread can be one sample either side of that image. Only
/// resolve a clear mismatch, never wait for another sample to arrive.
pub(crate) fn align_ride(frame: &mut Frame, viewport: &crate::dlssfg::Camera) {
    if frame.bike.is_none() && frame.jet_power.is_some() {
        deck::align_jets(frame, viewport);
        return;
    }
    if !frame.moving_ride() || !bike_view() || story_paused() {
        return;
    }
    // Controlled capture only. A dropped transform and a lost donor
    // mask look similar from the chase view. Keep one short trace of
    // signed travel, including frames with no mismatch, to tell them apart.
    static TRACE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
        *RIDE_PROBE && std::env::var("VICE_VISOR_TRACE_LENS").as_deref() == Ok("1")
    });
    static COUNTER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let trace = *TRACE && COUNTER.fetch_update(Ordering::Relaxed, Ordering::Relaxed,
        |v| (v < 12000).then_some(v + 1)).is_ok();
    if !trace && frame.camera_offset(viewport) < 0.08 { return; }
    let Ok(mut guard) = LIVE.try_lock() else {
        if trace {
            tracing::info!(queued=frame.sequence, generation=frame.generation, "E-Moto pose busy");
        }
        return;
    };
    let Some(s) = guard.as_mut().filter(|s| s.mask_receipts && s.paused_world.is_none()) else { return; };
    let now = Instant::now();
    let shift = s.chase_delta(frame, viewport, now);
    let matched = if shift.is_some() { None }
        else { s.adjacent_ride(frame, viewport, now).cloned() };
    let live = s.frame.as_ref().map(|f| f.sequence);
    let prev = s.previous_ride.as_ref().map(|f| f.sequence);
    let mask = s.masked;
    drop(guard);
    if trace {
        let delta = std::array::from_fn(|i| viewport.matrix[3][i] - frame.camera[i]);
        let axis = std::array::from_fn(|i| frame.transforms[0][8+i]);
        let center = std::array::from_fn(|i| frame.transforms[0][12+i] - viewport.matrix[3][i]);
        tracing::info!(bike=?frame.bike, generation=frame.generation, queued=frame.sequence,
            ?prev, ?live, ?mask, ?shift, paired=?matched.as_ref().map(|m| m.sequence),
            along=dot(delta, axis), depth=dot(center, frame.camera_forward),
            tick_m=frame.travel_m, speed_mps=frame.speed_mps,
            age_ms=now.saturating_duration_since(frame.taken).as_millis() as u64,
            "E-Moto lens trace");
    }
    if frame.camera_offset(viewport) < 0.08 { return; }
    if let Some(offset) = shift {
        chase::translate(frame, offset);
        return;
    }
    if ride_telemetry() {
        static COUNTS: [std::sync::atomic::AtomicU32; 2] =
            [const { std::sync::atomic::AtomicU32::new(0) }; 2];
        let count = COUNTS[usize::from(matched.is_some())].fetch_add(1, Ordering::Relaxed).wrapping_add(1);
        if count.is_power_of_two() {
            tracing::info!(bike=?frame.bike, generation=frame.generation, count, queued=frame.sequence,
                matched=?matched.as_ref().map(|m| m.sequence), lens_delta_m=frame.camera_offset(viewport),
                age_ms=now.saturating_duration_since(frame.taken).as_millis() as u64,
                speed_mps=frame.speed_mps, "E-Moto moving viewport mismatch");
        }
    }
    if let Some(paired) = matched { *frame = paired; }
}

fn frame() -> Option<Frame> {
    guide().map(|g| g.frame)
}
// Only a contended opportunistic poll defers a result. Both paths recheck
// generation, revision and the original pose age after GPU readback.
fn complete(f: &Frame, visible: Result<(), &'static str>, opportunistic: bool) -> bool {
    if f.bike.is_none() {
        return deck::complete(f, visible.is_ok(), opportunistic);
    }
    let mut guard = if opportunistic {
        let Ok(guard) = LIVE.try_lock() else { return false; };
        guard
    } else {
        LIVE.lock().unwrap_or_else(|e| e.into_inner())
    };
    if let Some(live) = guard.as_mut().filter(|s| s.frame.is_some()) {
        let now = Instant::now();
        match visible {
            Ok(()) => live.acknowledge(f, now),
            Err(hint) => live.missed(f, now, hint),
        }
    }
    true
}
fn skipped(f: &Frame, hint: &'static str) {
    if f.bike.is_none() { return; }
    if let Some(live) = LIVE.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        // A repeated, now-expired dispatch cannot undo the positive
        // result for that exact frame. A real GPU miss still revokes it.
        if !live.repeated_hitch(f, Instant::now()) { live.skipped(f, hint); }
    }
}
fn current(f: &Frame, displaying: bool) -> bool {
    if f.bike.is_none() { return deck::current(f); }
    let mut guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(s) = guard.as_mut().filter(|s| s.frame.is_some()) else { return false };
    let now = Instant::now();
    if s.accepts(f, now) { return true; }
    if s.take_ending_lens(f, displaying, now) { return true; }
    if !displaying { return false; }
    if !s.finishing_seat_guide(f, now) {
        let keep = s.continuing_still_view(now, Some(f)) || s.finish_stopped_hitch(f, now)
            || s.finish_mount_pair(f, now);
        if *RIDE_PROBE && s.confirmed && s.belongs(f) {
            let age = |t| now.saturating_duration_since(t).as_millis() as u64;
            tracing::info!(bike=?s.bike, sequence=f.sequence, mounted=f.mounted, keep,
                pose_ms=age(f.taken), live_ms=?s.frame.as_ref().map(|x| age(x.taken)),
                proof=?s.acknowledged.map(|a| (a.sequence, age(a.sampled), age(a.proved))),
                "E-Moto late stationary guide check");
        }
        return keep;
    }
    if *RIDE_PROBE {
        tracing::info!(bike=?s.bike, sequence=f.sequence, mounted=f.mounted,
            "E-Moto retained final seat guide for presentation only");
    }
    true
}
/// V5 control 6. Unsigned millimetres ahead (low word) and behind (high)
/// the origin at straight steering. Zero preserves the donor sampling pair.
/// A busy or stale binding cannot authorize a measurement for another fit.
pub fn axle_offsets(bike: Bike, generation: u32) -> u32 {
    let Ok(live) = LIVE.try_lock() else { return u32::MAX };
    let Some(s) = live.as_ref().filter(|s| s.bike == bike && s.generation == generation)
        else { return u32::MAX };
    fitting::axle_offsets(s)
}

pub fn status(bike: Bike) -> Option<Status> {
    draw::poll_bike();
    let guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    guard.as_ref().filter(|s| s.bike == bike).map(|s| s.status(Instant::now()))
}
/// An opaque ID can request release of this exact session on the story
/// thread. It cannot authorize a seat change or suppress any model.
pub fn bound_bike() -> Option<(Bike, u32)> {
    LIVE.lock().unwrap_or_else(|e| e.into_inner()).as_ref()
        .map(|s| (s.bike, s.generation))
}
/// Opaque spawn ID for a fresh visible parked model. No entity crosses the bridge.
pub fn mount_generation(bike: Bike) -> Option<u32> {
    draw::poll_bike();
    let guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    guard.as_ref().filter(|s| s.bike == bike && s.mount_candidate(Instant::now()))
        .map(|s| s.generation)
}

/// UI only. A stationary picture may persist briefly while its next
/// readback is pending. It never authorizes a seat change or a new mount.
pub fn refreshing_parked_view(bike: Bike, generation: u32) -> bool {
    let guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    draw::accepting() && guard.as_ref().is_some_and(|s|
        s.refreshing_parked_view(bike, generation, Instant::now()))
}

/// Revalidate the selected generation at delivery, never by model alone.
pub fn approve_mount(bike: Bike, generation: u32) -> bool {
    draw::poll_bike();
    let mut guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(s) = guard.as_mut() else { return false };
    if !s.approve_mount(bike, generation, Instant::now()) { return false; }
    s.refresh_street(solo_available());
    let prepare = s.fit.motor_sound == MotorMix::Street;
    drop(guard);
    if prepare { motor::prepare_street(); }
    true
}

pub fn edit(bike: Bike, what: Adjustment, step: i32) -> Result<(), &'static str> {
    let mut guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    let session = guard.as_mut().filter(|s| s.bike == bike)
        .ok_or("Spawn this bike first.")?;
    let prior = session.fit.motor_sound;
    session.edit(what, step, Instant::now())?;
    if !session.fit.trial || session.fit.stock {
        nameplate::clear();
    }
    if !session.fit.trial || session.fit.stock ||
        (matches!(prior, MotorMix::Solo | MotorMix::Street) && session.fit.motor_sound != prior) {
        motor::stop();
    }
    Ok(())
}

/// Commands 0,1 validate the package and bind an explicit spawn, respectively.
/// 2,3 publish unoccupied or rider samples. 4 suspends, 5 releases the binding.
/// Only return 2 on a fresh, previously drawn replacement for this exact bike.
pub fn publish(command: u32, bike: Bike, generation: u32, sample: Option<SampleV2>) -> u32 {
    publish_inner(command, bike, generation, sample, None, None)
}

pub fn publish_road(command: u32, bike: Bike, generation: u32, sample: SampleV3) -> u32 {
    if !matches!(command, 2 | 3) { return 0; }
    publish_inner(command, bike, generation, Some(sample.v2), Some((sample.grounded, sample.slope)), None)
}

pub fn publish_daylight(command: u32, bike: Bike, generation: u32, sample: SampleV5) -> u32 {
    if !matches!(command, 2 | 3) { return 0; }
    let road = sample.road;
    let light = daylight(sample.clock_seconds, sample.direct_light);
    publish_inner(command, bike, generation, Some(road.v2), Some((road.grounded, road.slope)), light)
}

fn publish_inner(command: u32, bike: Bike, generation: u32, sample: Option<SampleV2>,
                 road: Option<(f32, f32)>, light: Option<([f32; 3], f32)>) -> u32 {
    if generation == 0 || !enabled() {
        return 0;
    }
    if command <= 1 {
        if draw::unavailable() { return 0; }
        let Ok(model) = asset(bike) else { return 0 };
        if command == 1 {
            let mut guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
            motor::stop();
            nameplate::clear();
            *guard = Some(Session::new(bike, generation, model));
            SOURCE.store(BIKE_VIEW, Ordering::Release);
            deck::publish(None);
        }
        return 1;
    }
    // Consume completed queries before a seat change or a slow Present
    // expires them. The Bees can still be settling at 0.7 m/s after
    // mounting. Don't add polling at riding speeds or wait on the GPU.
    if command == 2 || (command == 3 && sample.is_some_and(|s| {
        let settling = matches!(bike, Bike::Light | Bike::Ultra) && s.pose.speed_mps <= 1.
            && s.pose.travel_m.abs() <= 0.12;
        s.burnout == 0. && (settling || (s.pose.speed_mps <= 0.10 && s.pose.travel_m.abs() <= 0.01))
    }))
    {
        draw::poll_bike();
    }
    let mut guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(session) = guard.as_mut().filter(|s| s.bike == bike && s.generation == generation) else {
        return 0;
    };
    // This is a real script sample, never a paused camera update.
    session.paused_world = None;
    if command == 5 {
        motor::stop();
        nameplate::clear();
        *guard = None;
        SOURCE.store(UNBOUND, Ordering::Release);
        return 1;
    }
    if session.dismiss_ride(command) {
        if command == 4 {
            nameplate::suspend();
        } else {
            nameplate::clear();
        }
    }
    if command == 2 {
        session.sprint = sprint::Sprint::default();
    }
    let now = Instant::now();
    let braking = session.take_brake(command, now);
    let chain_broken = session.take_chain(command, now);
    let retain = session.owns_image(now);
    let mut same_motor = session.continuing_motor(now, command);
    let hitch = session.masked_hitch(now).map(|(prev, pass)| (prev.clone(), pass));
    let exit = if command == 2 {
        session.masked_exit(now).map(|(prev, pass)| (prev.clone(), pass))
    } else { None };
    let previous_seat = session.frame.as_ref()
        .filter(|f| retain && session.fit.trial && !f.studio && f.mounted != (command == 3))
        .and_then(|f| SeatView::from_frame(f, now))
        .zip(session.last_pass)
        .map(|(seat, pass)| (seat, pass, session.verified_stand_slope(now)));
    session.last_sample = None;
    if matches!(command, 2 | 3)
        && let Some(mut next) = sample.and_then(|s| session.update_road(s, road, command == 3, now))
    {
        session.refresh_street(solo_available());
        next.braking = braking;
        next.chain_broken = chain_broken;
        if session.frame.as_ref().is_some_and(|f| f.chain_broken != chain_broken) {
            tracing::info!(?bike, generation, chain_broken, "E-Moto chain state changed");
        }
        if let Some((direction, strength)) = light {
            next.sun = Some(direction);
            next.sun_strength = strength;
        }
        if *RIDE_PROBE && next.contact && (session.reported & 64 == 0 ||
            session.frame.as_ref().is_some_and(|prev| match (prev.sun, next.sun) {
                (Some(a), Some(b)) => (a[0] - b[0]).abs() > 0.12 || (a[2] - b[2]).abs() > 0.12,
                (None, None) => false,
                _ => true,
            })) {
            session.reported |= 64;
            tracing::info!(bike=?bike, sun=?next.sun, direct=next.sun_strength, "E-Moto daylight");
        }
        let mix = if next.mounted && !chain_broken { session.fit.motor_sound } else { MotorMix::Off };
        let sound = (bike, next.speed_mps, next.burnout);
        let mut continue_image = false;
        if let Some((prev, pass)) = hitch && session.recover_hitch(&prev, pass, &next) {
            continue_image = true;
            same_motor = session.can_continue_motor(command);
            if ride_telemetry() {
                tracing::info!(?bike, generation, gap_ms=now.duration_since(prev.taken).as_millis() as u64,
                    proof_ms=now.duration_since(pass).as_millis() as u64, "E-Moto resumed on fresh rider pose");
            }
        }
        if let Some((prev, pass)) = exit && session.continue_exit(&prev, pass, &next) {
            continue_image = true;
            if ride_telemetry() {
                tracing::info!(?bike, generation, speed_mps=prev.speed_mps, travel_m=next.travel_m,
                    "E-Moto retained moving chassis on rider exit");
            }
        }
        if let Some((seat, pass, slope)) = previous_seat
            && (seat.same_chassis(&next) || slope.is_some_and(|grade| seat.slope_mount(&next, grade)))
        {
            // Preserve only the previous pass deadline. A new view still
            // needs its own GPU result before any live controls are granted.
            session.last_pass = Some(pass);
            continue_image = true;
        }
        if retain && let Some(prev) = &session.frame && prev.mounted == next.mounted {
            if prev.studio {
                // Bound the first post-camera readback, never extend it on
                // subsequent live poses without a real pass.
                let retired = prev.sequence;
                session.retire_lens(retired);
                session.last_pass = Some(now);
                tracing::info!(?bike, generation, "E-Moto camera returned to play");
            }
            continue_image = true;
        }
        session.install_ride_pose(next, retain);
        if !bike_view() {
            // Reclaim the render slot before considering any visibility
            // result. The new bike frame still needs its own GPU readback.
            SOURCE.store(BIKE_VIEW, Ordering::Release);
            deck::publish(None);
        }
        // Static geometry studies never suppress the original bike, even
        // while stationary. The manual fitting pass can compare either view.
        let accepting = draw::accepting();
        if session.asset.mode != Mode::Parked && accepting && session.status(now).drawing {
            let handoff = !session.confirmed;
            session.confirmed = true;
            if command == 3 && session.first_ride_draw(now) {
                nameplate::announce(bike, generation, now);
            } else if command == 3 && (handoff || session.resume_card) && session.announced {
                nameplate::resume(bike, generation, now);
            }
            session.resume_card = false;
            if command == 3 && session.fit.trial && let Some(f) = &session.frame {
                let before = session.sprint.result().and_then(|r| r.1);
                session.sprint.record(now, f.speed_mps, f.travel_m, f.burnout);
                if ride_telemetry() && let Some((_, Some(seconds))) = session.sprint.result()
                    && before != Some(seconds)
                {
                    tracing::info!(?bike, seconds, "E-Moto best 0-60 mph this ride");
                }
            }
            // Serialize the command with release, replacement and live edits.
            // The audio worker never locks LIVE.
            motor::drive(sound, mix);
            return 2;
        }
        if accepting && command == 2 && session.continuing_parked_view(now) {
            if *RIDE_PROBE && session.reported & 128 == 0 {
                session.reported |= 128;
                tracing::info!(bike=?bike, generation, "E-Moto stationary parked view continued after readback");
            }
            motor::stop();
            return 2;
        }
        if accepting && (continue_image || session.same_seat_view(now)) {
            // No timing, fit or mount approval from the old seat's proof.
            // A live rider panning away keeps the same winding and street
            // filter. A seat or camera transition cannot start a motor.
            session.confirmed = true;
            if same_motor && continue_image { motor::drive(sound, mix); } else { motor::stop(); }
            return 2;
        }
        if !accepting {
            session.report_interruption(0, "renderer unavailable");
        } else if session.fit.occluded {
            let hint = session.fit.waiting;
            session.report_interruption(1, hint);
        } else if session.acknowledged.is_some() {
            session.report_interruption(2, "confirmation expired");
        } else {
            let hint = session.fit.waiting;
            session.report_interruption(3, hint);
        }
    } else {
        if matches!(command, 2 | 3) { session.report_interruption(4, "invalid pose"); }
        session.invalidate();
        if command == 4 {
            // The parked bike remains bound, but has no pending pose or
            // acknowledgment. Do not transfer either to the deck.
            SOURCE.store(SUSPENDED, Ordering::Release);
        }
    }
    motor::stop();
    1
}

#[cfg(test)]
mod tests;

#[test]
fn ride_title_needs_a_confirmed_replacement_and_rearms_only_after_dismount() {
    let now = Instant::now();
    let pose = Sample {
        bike: [5., 10., 1.],
        right: [1., 0., 0.], forward: [0., 1., 0.], up: [0., 0., 1.],
        camera: [5., 5., 2.],
        camera_right: [1., 0., 0.], camera_forward: [0., 1., 0.], camera_up: [0., 0., 1.],
        fov_deg: 65., steer_rad: 0., travel_m: 0., speed_mps: 0.,
    };
    for bike in Bike::ALL {
        let asset = Arc::new(pack::tests::fixture(bike, Mode::Manual));
        let mut s = Session::new(bike, 9, asset);
        let parked = s.update(pose, false, now).unwrap();
        s.frame = Some(parked.clone());
        s.acknowledge(&parked, now);
        assert!(!s.first_ride_draw(now));
        s.fit.trial = true;
        let mounted = s.update(pose, true, now).unwrap();
        s.frame = Some(mounted.clone());
        s.acknowledge(&parked, now);
        assert!(!s.first_ride_draw(now));
        let mut wrong = mounted.clone();
        wrong.generation += 1;
        s.acknowledge(&wrong, now);
        assert!(!s.first_ride_draw(now));
        s.acknowledge(&mounted, now);
        s.fit.stock = true;
        assert!(!s.mounted_replacement(now));
        assert!(!s.first_ride_draw(now));
        s.fit.stock = false;
        assert!(s.first_ride_draw(now));
        assert!(s.mounted_replacement(now));
        assert!(!s.first_ride_draw(now));
        assert!(s.dismiss_ride(4));
        assert!(!s.first_ride_draw(now));
        assert!(s.dismiss_ride(2));
        let later = now + FRESH + Duration::from_millis(1);
        assert!(!s.mounted_replacement(later));
        assert!(!s.first_ride_draw(later));
        s.invalidate();
        let next = s.update(pose, true, later).unwrap();
        s.frame = Some(next.clone());
        s.acknowledge(&next, later);
        assert!(s.first_ride_draw(later));
    }
}
