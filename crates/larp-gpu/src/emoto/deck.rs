//! Scooter accessories. The stock vehicle, rider and collision
//! stay in the world. No private pack or bike-lab flag.
mod jets;
mod mount;
mod wings;
pub(super) use wings::skid_angle;
use super::{Asset, FRESH, Frame, Mode, Part, SampleV2, Vertex, pose};
use crate::dlssfg::Camera;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

type Point = [f32; 3];
type Color = [u8; 4];
const CASE: Color = [32, 35, 43, 255];
const RUBBER: Color = [22, 24, 29, 255];
const TREAD: Color = [55, 59, 65, 255];
const HEEL: Color = [255, 190, 32, 255];
const SLIDER: Color = [102, 108, 115, 255];
const STRIP: Color = [80, 230, 228, 255];
const TAIL: Color = [255, 47, 72, 255];

fn face(p: &mut Part, points: &[Point], rgba: Color) {
    let sub = |a: Point, b: Point| -> Point { std::array::from_fn(|i| a[i] - b[i]) };
    let [x, y, z] = sub(points[1], points[0]);
    let [a, b, c] = sub(points[2], points[0]);
    let n = [y * c - z * b, z * a - x * c, x * b - y * a];
    let length = pose::dot(n, n).sqrt();
    let normal = n.map(|t| t / length);
    let base = p.vertices.len() as u16;
    p.vertices.extend(points.iter().map(|&position| Vertex { position, normal, rgba }));
    for i in 2..points.len() as u16 {
        p.indices.extend([base, base + i - 1, base + i]);
    }
}

// Local X is left, Y is up, Z is forward. Dimensions in millimetres.
// Lift all four rings on the same incline to keep the bevel faces planar.
fn slab(p: &mut Part, [cx, top, cz]: Point, [width, depth, length]: Point,
        [corner, bevel, slope]: Point, color: Color) {
    let ring = |height: f32, inset: f32| {
        let x = width * 0.5 - inset;
        let z = length * 0.5 - inset;
        let c = corner - 0.5 * inset;
        [
            [-x, -z + c], [-x, z - c], [-x + c, z], [x - c, z],
            [x, z - c], [x, -z + c], [x - c, -z], [-x + c, -z],
        ].map(|[dx, dz]| [cx + dx, top + height - dz * slope, cz + dz].map(|v| v * 0.001))
    };
    let bottom = ring(-depth, bevel);
    let low = ring(-depth + bevel, 0.);
    let high = ring(-bevel, 0.);
    let lid = ring(0., bevel);
    let mut cap = bottom;
    cap.reverse();
    face(p, &cap, color);
    for (from, to) in [(bottom, low), (low, high), (high, lid)] {
        for i in 0..8 {
            let j = (i + 1) % 8;
            face(p, &[from[i], from[j], to[j], to[i]], color);
        }
    }
    face(p, &lid, color);
}

// Each rib sinks into the mat. Separate the two tread fields with a narrow
// water channel and angle the grooves back towards the sides.
fn rib(p: &mut Part, side: f32, z: f32) {
    let ring = |height: f32, half: f32| {
        let mut points = [[7., -half], [7., half], [107., half], [107., -half]]
            .map(|[x, dz]| [side * x, height, z + dz - 0.20 * x].map(|v| v * 0.001));
        if side < 0. { points.reverse(); }
        points
    };
    let bottom = ring(162., 8.);
    let top = ring(167., 5.);
    face(p, &top, TREAD);
    for i in 0..4 {
        let j = (i + 1) % 4;
        face(p, &[bottom[i], bottom[j], top[j], top[i]], TREAD);
    }
}

fn geometry() -> [Part; 4] {
    let mut parts = std::array::from_fn(|_| Part { vertices: Vec::new(), indices: Vec::new() });
    let [tray, pad, heels, lamps] = &mut parts;
    // Sport scooter proportions: 510 x 238 mm of rubber over the alloy box.
    // Stop before the steering head. The two raised heel rails straddle
    // the moving rear wheel instead of painting across its fender.
    slab(tray, [0., 154., -5.], [246., 54., 530.], [26., 8., 0.], CASE);
    slab(pad, [0., 164., -5.], [238., 13., 510.], [23., 4., 0.], RUBBER);
    let pitch = 33_f32.to_radians().tan();
    for side in [-1., 1.] {
        for i in 0..10 {
            rib(pad, side, -181. + i as f32 * 44.);
        }
        let x = 88. * side;
        let y = 155. + 75. * pitch;
        slab(heels, [x, y, -315.], [56., 34., 150.], [10., 5., pitch], HEEL);
        slab(pad, [x, y + 7., -315.], [46., 10., 140.], [8., 3., pitch], RUBBER);
        // Recess both diffusers into solid faces. Keep a dark shoulder
        // above and below the strip and a stop lamp visible in chase view.
        slab(lamps, [122. * side, 137., -5.], [8., 11., 414.], [3., 1., 0.], STRIP);
        slab(lamps, [x, y + 60. * pitch - 11., -375.], [40., 12., 34.],
             [4., 2., pitch], TAIL);
        // The pack rails stop short of the steering head and leave the
        // factory wheels, suspension and contact surfaces clear.
        slab(tray, [121. * side, 122., -5.], [9., 10., 454.], [4., 2., 0.], HEEL);
        for z in [-193., 181.] {
            // Inset the slider into the case. Only its exposed cap and
            // four flanks need geometry at this scale.
            let ring = |x: f32| {
                let mut pts = [[116., -13.], [147., -13.], [147., 13.], [116., 13.]]
                    .map(|[y, dz]| [side*x, y, z+dz].map(|v| v*0.001));
                if side < 0. { pts.reverse(); }
                pts
            };
            let (base, cap) = (ring(114.), ring(126.));
            face(tray, &cap, SLIDER);
            for i in 0..4 {
                let j = (i+1)%4;
                face(tray, &[base[i], base[j], cap[j], cap[i]], SLIDER);
            }
        }
    }
    parts
}

#[derive(Clone, Copy, PartialEq)]
enum Accessory { Deck, Jets }

// One immutable mesh per accessory. The plume uses a separate transform
// so changing throttle never reuploads a model.
fn asset(kind: Accessory) -> Arc<Asset> {
    static BOARD: OnceLock<Arc<Asset>> = OnceLock::new();
    static PODS: OnceLock<Arc<Asset>> = OnceLock::new();
    let mesh = match kind { Accessory::Deck => &BOARD, Accessory::Jets => &PODS };
    Arc::clone(mesh.get_or_init(|| {
        let fixed = pose::Part {
            pivot: [0.; 3],
            #[cfg(test)]
            grounded_offset: [0.; 3],
            radius: None,
        };
        Arc::new(Asset {
            ultra_1380: false,
            parts: match kind {
                Accessory::Deck => geometry(),
                Accessory::Jets => jets::geometry(),
            },
            rig: pose::Rig {
                schema: 1,
                parts: pose::Parts { frame: fixed, steering: fixed, front: fixed, rear: fixed },
                steering_axis: [0., 1., 0.],
            },
            fit: pose::Placement {
                origin: [0.; 3], right: [-1., 0., 0.], forward: [0., 0., 1.],
                up: [0., 1., 0.], scale: 1.,
            }.column_major(),
            mode: Mode::Parked,
        })
    }))
}

fn transform(sample: &SampleV2, kind: Accessory) -> Option<[f32; 16]> {
    let s = sample.pose;
    let camera = pose::Placement {
        origin: s.camera, right: s.camera_right, forward: s.camera_forward,
        up: s.camera_up, scale: 1.,
    };
    let mut chassis = pose::Placement {
        origin: s.bike, right: s.right, forward: s.forward, up: s.up, scale: 1.,
    };
    // The standing deck is road-relative. The Boomazoom hardware is
    // bolted to the chassis, including when it rolls over or comes to rest.
    let speed_limit = match kind { Accessory::Deck => 220., Accessory::Jets => 1000. };
    if !camera.valid() || !chassis.valid() || (kind == Accessory::Deck && s.up[2] < 0.80)
        || (kind == Accessory::Jets && (!(0.0..=1.0).contains(&s.steer_rad)
            || !(0.0..=1.0).contains(&s.travel_m)))
        || !(5.0..=150.).contains(&s.fov_deg) || !(0.0..=speed_limit).contains(&s.speed_mps)
        || !(-1.0..=0.25).contains(&sample.floor_m)
        || s.bike.into_iter().chain(s.camera).any(|x| x.abs() > 100_000.)
    {
        return None;
    }
    // The plugin supplies a per-ride datum measured on the road. Apply
    // that offset along local up, never pin the mesh to a world height.
    chassis.origin = chassis.point([0., sample.floor_m, 0.]);
    Some(chassis.column_major())
}

struct Ride {
    last: Option<Frame>,
    // Only the jets need to match an already-rendered stock chassis. Keep
    // whole samples together, including throttle, plume phase and tilt.
    previous_jets: VecDeque<Frame>,
    current_chassis: bool,
    mount: mount::Tracker,
    generation: u32,
    visible: bool,
    kind: Accessory,
}

impl Ride {
    const fn new() -> Self {
        Self {
            last: None, previous_jets: VecDeque::new(),
            current_chassis: false, mount: mount::Tracker::new(),
            generation: 0, visible: false, kind: Accessory::Deck,
        }
    }

    fn clear(&mut self) {
        self.last = None;
        self.previous_jets.clear();
        self.mount = mount::Tracker::new();
    }

    fn fresh(&self, now: Instant) -> Option<&Frame> {
        self.last.as_ref().filter(|f| now.saturating_duration_since(f.taken) <= FRESH)
    }

    fn accepts(&self, frame: &Frame, now: Instant) -> bool {
        frame.bike.is_none() && now.saturating_duration_since(frame.taken) <= FRESH
            && self.fresh(now).is_some_and(|last| last.generation == frame.generation
                && last.sequence >= frame.sequence && Arc::ptr_eq(&last.asset, &frame.asset))
    }

    // The final viewport can lag the script at dispatch or lead it by
    // the time the copy reaches Present. A sequence alone is not unique
    // across scooters. A new owner starts a new generation at sequence 1.
    fn paired_jets(&self, queued: &Frame, viewport: &Camera, now: Instant) -> Option<Frame> {
        if self.kind != Accessory::Jets || queued.jet_power.is_none()
            || !self.accepts(queued, now) || queued.matches_viewport(viewport)
        { return None; }
        let last = self.last.as_ref()?;
        let mut poses = std::iter::once(last).chain(self.previous_jets.iter().rev());
        if !poses.clone().any(|p| p.sequence == queued.sequence && p.taken == queued.taken) {
            return None;
        }
        if let Some(exact) = poses.find(|p| {
            p.matches_viewport(viewport) && self.accepts(p, now)
        }) {
            return Some(exact.clone());
        }
        // Dispatch and Present can straddle more than one script tick.
        // Search only adjacent, fresh samples on this uninterrupted ride.
        let mut after = last;
        for before in self.previous_jets.iter().rev() {
            if !self.accepts(before, now) { break; }
            if let Some(paired) = jets::chase_pose(before, after, viewport, after.sequence == last.sequence) {
                return Some(paired);
            }
            after = before;
        }
        None
    }

    fn update(&mut self, sample: SampleV2, matrix: [f32; 16], now: Instant,
              kind: Accessory, thrust: f32) {
        if self.kind != kind {
            self.clear();
            self.kind = kind;
        }
        // Landing, driver loss and interrupted flight publish a folded pose.
        // Retire the previous generation so neither a delayed viewport nor
        // a queued draw can replay a deployed assembly after it is stowed.
        if kind == Accessory::Jets && self.last.as_ref().is_some_and(|p| {
            (sample.pose.steer_rad == 0. && p.jet_wings > 0.) ||
                (sample.pose.travel_m == 0. && p.jet_boost > 0.)
        })
        {
            self.clear();
        }
        let sequence = match self.fresh(now) {
            Some(previous) => previous.sequence + 1,
            None => {
                self.generation = self.generation.wrapping_add(1);
                self.visible = false;
                1
            }
        };
        let s = sample.pose;
        let transforms = match kind {
            Accessory::Jets => jets::assembly(matrix, s.steer_rad, thrust, s.travel_m),
            Accessory::Deck => [matrix; 4],
        };
        let next = Frame {
            chain_broken: false, bike: None, generation: self.generation, sequence, taken: now,
            studio: false, grip_mm: 0, reach_mm: 0, jet_power: (kind == Accessory::Jets).then_some(thrust),
            jet_wings: if kind == Accessory::Jets { s.steer_rad } else { 0. },
            jet_boost: if kind == Accessory::Jets { s.travel_m } else { 0. },
            asset: asset(kind), transforms,
            sun: None, sun_strength: 0., contact: false, mounted: true,
            front_in: 0, rear_in: 0, style: 0, burnout: false, braking: false,
            speed_mps: s.speed_mps, travel_m: 0.,
            camera: s.camera, camera_right: s.camera_right,
            camera_forward: s.camera_forward, camera_up: s.camera_up, fov_deg: s.fov_deg,
        };
        if kind == Accessory::Jets && sequence > 1
            && let Some(previous) = self.last.take()
            && jets::continuous(&previous, &next)
        {
            // Fixed bound even if the script publishes multiple times
            // per display tick. FRESH is still enforced on every lookup.
            if self.previous_jets.len() == 8 { self.previous_jets.pop_front(); }
            self.previous_jets.push_back(previous);
        } else {
            self.previous_jets.clear();
        }
        self.last = Some(next);
    }
}

static RIDE: Mutex<Ride> = Mutex::new(Ride::new());
static ACTIVE: AtomicBool = AtomicBool::new(false);

// The optional replay log reports stages once per process. A sample,
// submission or query does not prove that any mesh pixels survived.
pub(super) fn probe(stage: u32, reason: &'static str) {
    static REPORTED: AtomicU32 = AtomicU32::new(0);
    let bit = 1u32 << stage;
    if *super::RIDE_PROBE && REPORTED.load(Ordering::Relaxed) & bit == 0 &&
        REPORTED.fetch_or(bit, Ordering::Relaxed) & bit == 0 {
        tracing::info!(stage, reason, "Scooter accessory probe");
    }
}

/// The plugin verifies the exact tuned model, visibility and driver on
/// every tick. Reject malformed samples immediately, including on remount.
pub fn publish(sample: Option<SampleV2>) -> bool {
    submit(sample, Accessory::Deck, 0., false)
}

/// Coordinates are measured relative to the live chassis. The pods stay
/// attached over ramps and in the air, without sampling a road underneath.
/// Only on this dedicated V1 call, the formerly unused steer_rad lane is
/// wing extension and travel_m is afterburner power. Both are normalized
/// to 0..1. Older plugins leave both lanes zero.
pub fn publish_jets(pose: Option<super::Sample>, thrust: f32) -> bool {
    let sample = pose.filter(|_| (0.0..=1.0).contains(&thrust)).map(SampleV2::from);
    submit(sample, Accessory::Jets, thrust, false)
}

/// Keep the raw current body for the matching dispatch, including on
/// curves where the lagging script camera travels on a different arc.
pub fn publish_current_jets(pose: Option<super::Sample>, thrust: f32) -> bool {
    let sample = pose.filter(|_| (0.0..=1.0).contains(&thrust)).map(SampleV2::from);
    submit(sample, Accessory::Jets, thrust, true)
}

fn submit(sample: Option<SampleV2>, kind: Accessory, thrust: f32, current: bool) -> bool {
    let next = sample.and_then(|s| transform(&s, kind).map(|m| (s, m)));
    let mut ride = RIDE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((s, m)) = next
        && !super::bike_view() && !super::draw::unavailable()
    {
        if ride.current_chassis != current {
            ride.clear();
            ride.current_chassis = current;
        }
        ride.update(s, m, Instant::now(), kind, thrust);
        ACTIVE.store(true, Ordering::Release);
        probe(0, "pose accepted");
        true
    } else {
        if sample.is_some() {
            probe(1, if next.is_none() { "unsafe pose" } else if super::bike_view() {
                "bike active"
            } else { "renderer unavailable" });
        }
        // A dismount callback from the old attachment can arrive after a
        // new mount in the same tick. A bike takeover always clears both.
        if ride.kind == kind || super::bike_view() {
            ride.clear();
            ACTIVE.store(false, Ordering::Release);
        }
        false
    }
}

pub(super) fn active() -> bool { ACTIVE.load(Ordering::Acquire) }

pub(super) fn frame() -> Option<Frame> {
    if !active() { return None; }
    let mut ride = RIDE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(frame) = ride.fresh(Instant::now()) { return Some(frame.clone()); }
    probe(6, "pose expired before dispatch");
    ride.clear();
    ACTIVE.store(false, Ordering::Release);
    None
}

pub(super) fn current(f: &Frame) -> bool {
    !super::bike_view()
        && RIDE.lock().unwrap_or_else(|e| e.into_inner()).accepts(f, Instant::now())
}

pub(super) fn align_jets(frame: &mut Frame, viewport: &Camera) {
    if super::bike_view() || super::story_paused() {
        return;
    }
    let mut mode = "queued";
    let matched = RIDE.try_lock().ok().and_then(|mut ride| {
        let now = Instant::now();
        if !ride.current_chassis { return ride.paired_jets(frame, viewport, now); }
        if ride.accepts(frame, now) {
            mode = ride.mount.align(frame, viewport, now);
        }
        None
    });
    static TRACE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(||
        std::env::var("VICE_VISOR_JET_TEST").as_deref() == Ok("1"));
    static TRACED: AtomicU32 = AtomicU32::new(0);
    if *TRACE && frame.speed_mps > 10. && TRACED.load(Ordering::Relaxed) < 1800
        && TRACED.fetch_add(1, Ordering::Relaxed) < 1800
    {
        let selected = matched.as_ref().unwrap_or(frame);
        let d = std::array::from_fn::<_, 3, _>(|i| selected.transforms[0][12+i] - viewport.matrix[3][i]);
        let lens = |row: usize| -> f32 { (0..3).map(|i| d[i] * viewport.matrix[row][i]).sum() };
        tracing::info!(queued=frame.sequence, used=selected.sequence, mode,
            age=selected.taken.elapsed().as_millis() as u64, speed=selected.speed_mps,
            offset=selected.camera_offset(viewport), x=lens(0), y=lens(1), z=lens(2), "Jet dispatch");
    }
    if let Some(paired) = matched {
        if paired.sequence == frame.sequence { probe(8, "jet chase translation"); }
        else { probe(7, "jet viewport paired"); }
        *frame = paired;
    }
}

pub(super) fn complete(f: &Frame, visible: bool, opportunistic: bool) -> bool {
    if !visible { return true; }
    let mut ride = if opportunistic {
        let Ok(guard) = RIDE.try_lock() else { return false; };
        guard
    } else {
        RIDE.lock().unwrap_or_else(|e| e.into_inner())
    };
    if !ride.visible && ride.accepts(f, Instant::now()) {
        ride.visible = true;
        let kind = ride.kind;
        drop(ride);
        match kind {
            Accessory::Deck => tracing::info!("FAN-E 72V deck visible samples confirmed"),
            Accessory::Jets => tracing::info!("Boomazoom rocket pods visible samples confirmed"),
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emoto::{Bike, Sample};
    use std::time::Duration;

    fn rider() -> SampleV2 {
        let mut v = SampleV2::from(Sample {
            bike: [3., 4., 1.], right: [1., 0., 0.], forward: [0., 1., 0.], up: [0., 0., 1.],
            camera: [3., 1., 2.], camera_right: [1., 0., 0.], camera_forward: [0., 1., 0.],
            camera_up: [0., 0., 1.], fov_deg: 63., steer_rad: 0., travel_m: 0., speed_mps: 18.,
        });
        v.floor_m = -0.25;
        v
    }

    fn viewport(frame: &Frame) -> Camera {
        let axis = |[x, y, z]: Point, w| [x, y, z, w];
        Camera {
            matrix: [
                axis(frame.camera_right, 0.), axis(frame.camera_up, 0.),
                axis(frame.camera_forward.map(|x| -x), 0.), axis(frame.camera, 1.),
            ],
            near: 0.1, far: 1000., fov_degrees: frame.fov_deg, aspect: 16. / 9.,
        }
    }

    fn jets_at(ride: &mut Ride, now: Instant, distance: f32, speed: f32, power: f32) -> Frame {
        let mut pose = rider().pose;
        pose.bike[1] += distance;
        pose.camera[1] += distance;
        pose.speed_mps = speed;
        let sample = SampleV2::from(pose);
        ride.update(sample, transform(&sample, Accessory::Jets).unwrap(), now, Accessory::Jets, power);
        ride.last.as_ref().unwrap().clone()
    }

    #[test]
    fn jets_validate_only_their_own_fold_and_boost_lanes() {
        let mut sample = SampleV2::from(rider().pose);
        for bad in [f32::NAN, f32::INFINITY, -0.01, 1.01] {
            sample.pose.steer_rad = bad;
            sample.pose.travel_m = 0.;
            assert!(transform(&sample, Accessory::Jets).is_none());
            sample.pose.steer_rad = 0.;
            sample.pose.travel_m = bad;
            assert!(transform(&sample, Accessory::Jets).is_none());
        }
        // A signed distance and steer angle are still valid for FAN-E.
        sample.pose.travel_m = -0.001;
        sample.pose.steer_rad = -0.2;
        assert!(transform(&sample, Accessory::Deck).is_some());
    }

    #[test]
    fn stowing_retires_deployed_hardware_and_queued_chase_poses() {
        let mut ride = Ride::new();
        let now = Instant::now();
        let mut s = SampleV2::from(rider().pose);
        let m = transform(&s, Accessory::Jets).unwrap();
        for (wings, boost) in [(1., 0.), (0.45, 0.85), (0., 1.)] {
            s.pose.steer_rad = wings;
            s.pose.travel_m = boost;
            ride.update(s, m, now, Accessory::Jets, 1.);
            let air = ride.last.as_ref().unwrap().clone();
            assert_eq!(air.transforms[0], m);
            assert_eq!(air.transforms[1] == m, wings == 0.);
            assert_eq!(air.transforms[2] == m, wings == 0.);
            assert_eq!(air.jet_boost, boost);
            s.pose.steer_rad = 0.;
            s.pose.travel_m = 0.;
            ride.update(s, m, now, Accessory::Jets, 1.);
            let ground = ride.last.as_ref().unwrap();
            assert_eq!(ground.transforms[..3], [m; 3]);
            assert_eq!((ground.jet_wings, ground.jet_boost), (0., 0.));
            assert!(ride.previous_jets.is_empty());
            assert!(!ride.accepts(&air, now));
            assert!(ride.accepts(ground, now));
            ride.clear();
            assert!(ride.fresh(now).is_none() && !ride.accepts(&air, now));
        }
    }

    #[test]
    fn jet_hardware_tracks_tipped_and_stationary_scooters_without_relaxing_the_deck() {
        let mut s = SampleV2::from(rider().pose);
        for (speed, deck, jets) in [
            (220., true, true), (221., false, true), (1000., false, true),
            (1000.1, false, false), (-1., false, false), (f32::NAN, false, false),
        ] {
            s.pose.speed_mps = speed;
            assert_eq!(transform(&s, Accessory::Deck).is_some(), deck);
            assert_eq!(transform(&s, Accessory::Jets).is_some(), jets);
        }
        let mut ride = Ride::new();
        s.pose.speed_mps = 0.;
        for (right, up) in [
            ([0., 0., 1.], [-1., 0., 0.]),
            ([-1., 0., 0.], [0., 0., -1.]),
        ] {
            s.pose.right = right;
            s.pose.up = up;
            assert!(transform(&s, Accessory::Deck).is_none());
            let m = transform(&s, Accessory::Jets).unwrap();
            ride.update(s, m, Instant::now(), Accessory::Jets, 0.);
            let frame = ride.last.as_ref().unwrap();
            assert_eq!(frame.jet_power, Some(0.));
            assert_eq!(frame.transforms[..3], [m; 3]);
            assert_eq!(&m[4..7], &up);
            assert_eq!(&m[12..15], &s.pose.bike);
        }
        s.pose.up = s.pose.forward;
        assert!(transform(&s, Accessory::Jets).is_none());
    }

    #[test]
    fn jet_viewport_selects_the_whole_pose_across_ticks_without_crossing_owners() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut ride = Ride::new();
        // At 45 m/s a single 30 Hz script tick moves the mount by 1.5 m.
        // Simulate one cold and two lit poses in flight at the same time.
        let a = jets_at(&mut ride, at(0), 0., 45., 0.);
        let b = jets_at(&mut ride, at(33), 1.5, 45., 0.4);
        let c = jets_at(&mut ride, at(67), 3., 45., 1.);
        for (queued, actual) in [(&c, &a), (&a, &c), (&b, &a), (&b, &c)] {
            let paired = ride.paired_jets(queued, &viewport(actual), at(70)).unwrap();
            assert_eq!(paired.sequence, actual.sequence);
            assert_eq!(paired.taken, actual.taken);
            assert_eq!(paired.jet_power, actual.jet_power);
            assert_eq!(paired.transforms, actual.transforms);
            assert!(ride.accepts(&paired, at(70)));
        }
        assert!(ride.paired_jets(&c, &viewport(&c), at(70)).is_none());
        assert!(ride.paired_jets(&c, &viewport(&a), at(121)).is_none());
        assert_eq!(ride.last.as_ref().unwrap().sequence, c.sequence);
        // The bridge ends the previous owner even if the very next
        // callback publishes a new scooter in the same game tick.
        ride.clear();
        let other = jets_at(&mut ride, at(70), 0., 45., 0.);
        assert_eq!(other.sequence, a.sequence);
        assert_ne!(other.generation, a.generation);
        let next = jets_at(&mut ride, at(103), 1.5, 45., 1.);
        assert!(!ride.accepts(&a, at(104)));
        assert!(ride.paired_jets(&a, &viewport(&next), at(104)).is_none());
        assert!(ride.paired_jets(&next, &viewport(&c), at(104))
            .is_none_or(|f| f.generation == other.generation && f.taken == next.taken));
    }

    fn orbit_sample(distance: f32, speed: f32, yaw: f32) -> SampleV2 {
        let mut p = rider().pose;
        p.speed_mps = speed;
        p.bike[1] += distance;
        let (s, c) = yaw.sin_cos();
        p.camera = [p.bike[0] - 5.5 * s, p.bike[1] - 5.5 * c, p.bike[2] + 1.];
        p.camera_forward = [s, c, 0.];
        p.camera_right = [c, -s, 0.];
        p.steer_rad = 1.;
        SampleV2::from(p)
    }

    fn orbit_frame(ride: &mut Ride, now: Instant, sample: SampleV2) -> Frame {
        let m = transform(&sample, Accessory::Jets).unwrap();
        ride.update(sample, m, now, Accessory::Jets, 0.75);
        ride.last.as_ref().unwrap().clone()
    }

    #[test]
    fn raw_jet_mount_keeps_body_at_dispatch_through_a_full_speed_turn() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut tracker = mount::Tracker::new();
        let sample = |ms, distance, yaw| orbit_frame(&mut Ride::new(), at(ms),
            orbit_sample(distance, 150., yaw));
        let mut previous = sample(0, 0., 1.5);
        let first_view = viewport(&previous);
        tracker.align(&mut previous, &first_view, at(10));
        let measured = sample(22, 3.3, 1.55);
        let mut raw = previous.clone();
        raw.transforms = measured.transforms;
        raw.taken = at(22);
        raw.sequence += 1;
        let view = viewport(&measured);
        assert!(raw.camera_offset(&view) > 3.);
        let mut dispatch = raw.clone();
        assert_eq!(tracker.align(&mut dispatch, &view, at(32)), "current");
        assert_eq!(dispatch.transforms, measured.transforms);
        // The same queued pose can appear again on the next render.
        let next = sample(44, 6.6, 1.61);
        let mut repeated = raw.clone();
        assert_eq!(tracker.align(&mut repeated, &viewport(&next), at(54)), "repeat");
        for (got, expected) in repeated.transforms.iter().zip(next.transforms) {
            assert!(got.iter().zip(expected).all(|(a,b)| (a-b).abs() < 0.0001));
        }
        // No correction can leak into the next mount or a stale picture.
        let mut fresh = raw.clone();
        fresh.generation += 1;
        assert_eq!(tracker.align(&mut fresh, &view, at(70)), "current");
        assert_eq!(fresh.transforms, raw.transforms);
        assert_eq!(tracker.align(&mut fresh, &view, at(160)), "current");
        assert_eq!(fresh.transforms, raw.transforms);
    }

    #[test]
    fn raw_jets_reuse_a_body_only_for_an_unchanged_view_on_the_same_ride() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        for fault in 0..5 {
            let mut ride = Ride::new();
            let mut tracker = mount::Tracker::new();
            let mut a = jets_at(&mut ride, at(0), 0., 150., 0.7);
            let mut view = viewport(&a);
            tracker.align(&mut a, &view, at(10));
            let mut b = jets_at(&mut ride, at(20), 3., 150., 0.7);
            b.camera = a.camera;
            let mut now = at(30);
            match fault {
                1 => b.generation += 1,
                2 => now = at(200),
                3 => view.matrix[3][1] += 3.,
                4 => b.transforms[0][13] += 80.,
                _ => (),
            }
            let original = b.transforms;
            let result = tracker.align(&mut b, &view, now);
            assert_eq!(result == "held", fault == 0);
            assert_eq!(b.transforms, if fault == 0 { a.transforms } else { original });
        }
    }

    #[test]
    fn jet_orbit_pairs_only_exact_views_at_speed_and_in_hover() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        for speed in [0., 150.] {
            let mut ride = Ride::new();
            // A 15 degree orbit moves the lens 1.44 m relative to the
            // chassis. A delayed dispatch can contain either endpoint.
            let step = speed * 0.025;
            let a = orbit_frame(&mut ride, at(0), orbit_sample(0., speed, 0.));
            let b = orbit_frame(&mut ride, at(25), orbit_sample(step, speed, 0.262));
            let c = orbit_frame(&mut ride, at(50), orbit_sample(2. * step, speed, 0.524));
            for (queued, actual) in [(&a, &c), (&c, &a), (&a, &b), (&c, &b)] {
                let paired = ride.paired_jets(queued, &viewport(actual), at(51)).unwrap();
                assert_eq!((paired.sequence, paired.taken), (actual.sequence, actual.taken));
                assert_eq!(paired.transforms, actual.transforms);
                assert!(paired.matches_viewport(&viewport(actual)));
                assert!(paired.jets_at(&viewport(actual)));
                assert!(!paired.jets_at(&viewport(queued)));
            }
            let mid = orbit_frame(&mut Ride::new(), at(37), orbit_sample(1.5 * step, speed, 0.393));
            assert!(ride.paired_jets(&a, &viewport(&mid), at(51)).is_none());
            assert!(ride.paired_jets(&c, &viewport(&a), at(121)).is_none());
            let mut forged = b.clone();
            forged.taken = at(26);
            assert!(ride.paired_jets(&forged, &viewport(&c), at(51)).is_none());
        }
    }

    #[test]
    fn jet_orbit_does_not_bridge_lens_cuts_teleports_or_stalls() {
        let start = Instant::now();
        for fault in 0..5 {
            let mut ride = Ride::new();
            let a = orbit_frame(&mut ride, start, orbit_sample(0., 150., 0.));
            let mut s = orbit_sample(3.75, 150., 0.262);
            let mut ms = 25;
            match fault {
                0 => s.pose.camera[0] -= 2., // camera leaves the subject
                1 => s.pose.fov_deg += 6.,
                2 => s = orbit_sample(3.75, 150., 1.),
                3 => s = orbit_sample(300., 150., 0.262),
                _ => ms = 81,
            }
            let now = start + Duration::from_millis(ms);
            let b = orbit_frame(&mut ride, now, s);
            assert!(ride.previous_jets.is_empty());
            assert!(ride.paired_jets(&a, &viewport(&b), now).is_none());
            assert!(ride.paired_jets(&b, &viewport(&a), now).is_none());
        }
    }

    #[test]
    fn jet_chase_bridges_only_the_measured_motion_without_changing_the_flame() {
        let start = Instant::now();
        let mut ride = Ride::new();
        let at = |ms| start + Duration::from_millis(ms);
        let _ = jets_at(&mut ride, at(0), 0., 1000., 0.3);
        let now = jets_at(&mut ride, at(20), 20., 1000., 0.7);
        for distance in [-10., 20.] {
            let mut lens = viewport(&now);
            lens.matrix[3][1] += distance;
            let pose = ride.paired_jets(&now, &lens, at(22)).unwrap();
            for (mut original, translated) in now.transforms.into_iter().zip(pose.transforms) {
                original[13] += distance;
                assert_eq!(translated, original);
            }
            assert_eq!(pose.taken, now.taken);
            assert_eq!(pose.jet_power, now.jet_power);
        }
        for fault in 0..5 {
            let mut lens = viewport(&now);
            lens.matrix[3][1] += 20.;
            match fault {
                0 => lens.fov_degrees += 1.,
                1 => lens.matrix[3][0] += 0.2,
                2 => lens.matrix[3][1] += 10.,
                3 => lens.matrix[0][2] += 0.01,
                _ => lens.matrix[3][1] = f32::NAN,
            }
            assert!(ride.paired_jets(&now, &lens, at(22)).is_none());
        }
        let cut = jets_at(&mut ride, at(41), 500., 1000., 1.);
        assert!(ride.paired_jets(&cut, &viewport(&now), at(42)).is_none());
        assert!(ride.previous_jets.is_empty());
    }

    #[test]
    fn jet_chase_follows_the_chassis_through_pitch_bank_and_changing_camera_distance() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        // Four metres of camera travel for 4.25 m of chassis motion per
        // tick. The lens tilts independently of the banked scooter.
        let capture = |ride: &mut Ride, t: f32| {
            let mut p = rider().pose;
            p.speed_mps = 212.5;
            p.bike[1] += 4.25 * t;
            p.camera[1] += 4. * t;
            let (s, c) = (0.04 * t).sin_cos();
            let (roll, level) = (0.05 * t).sin_cos();
            p.right = [level, -roll * s, roll * c];
            p.forward = [0., c, s];
            p.up = [-roll, -level * s, level * c];
            let (s, c) = (0.02 * t).sin_cos();
            p.camera_forward = [0., c, s];
            p.camera_up = [0., -s, c];
            p.fov_deg += 0.5 * t;
            p.steer_rad = 0.8;
            p.travel_m = 0.6;
            let sample = SampleV2::from(p);
            let m = transform(&sample, Accessory::Jets).unwrap();
            ride.update(sample, m, at((20. * t) as u64), Accessory::Jets, 0.75);
            ride.last.as_ref().unwrap().clone()
        };
        let mut ride = Ride::new();
        let a = capture(&mut ride, 0.);
        let b = capture(&mut ride, 1.);
        let c = capture(&mut ride, 2.);
        for (queued, t, source) in [(&c, 0.5, &b), (&a, 0.5, &b), (&b, 1.5, &c), (&c, 2.5, &c)] {
            let expected = capture(&mut Ride::new(), t);
            let lens = viewport(&expected);
            let paired = ride.paired_jets(queued, &lens, at(45)).unwrap();
            assert_eq!((paired.sequence, paired.taken), (source.sequence, source.taken));
            assert_eq!(paired.camera, source.camera);
            assert_eq!(paired.jet_power, source.jet_power);
            assert_eq!(paired.transforms[0][13], expected.transforms[0][13]);
            // Both wings and the root of each plume follow the same
            // rigid basis, even for an older bracket or a half-tick lead.
            for (actual, target) in paired.transforms.into_iter().zip(expected.transforms) {
                for (x, y) in actual.into_iter().zip(target) {
                    assert!((x - y).abs() < 0.003, "phase {t}: {x} vs {y}");
                }
            }
            for (i, side) in [(1, -1.), (2, 1.)] {
                let pin = |m: [f32; 16], k: usize| {
                    m[12 + k] + side * 0.358 * m[k] + 0.32 * m[4 + k] - 0.453 * m[8 + k]
                };
                for k in 0..3 {
                    assert!((pin(paired.transforms[0], k) - pin(paired.transforms[i], k)).abs() < 1e-5);
                }
            }
        }
        let half = viewport(&capture(&mut Ride::new(), 0.5));
        // Earlier endpoint expired, later endpoint still fresh.
        assert!(ride.paired_jets(&c, &half, at(121)).is_none());
        assert_eq!(ride.last.as_ref().unwrap().transforms, c.transforms);
    }

    #[test]
    fn jet_chase_rejects_a_camera_pan_or_tumble_between_samples() {
        let start = Instant::now();
        let now = start + Duration::from_millis(20);
        for tumble in [false, true] {
            let mut ride = Ride::new();
            let a = jets_at(&mut ride, start, 0., 20., 1.);
            let mut p = rider().pose;
            p.speed_mps = 20.;
            p.camera[1] += 0.4;
            if tumble {
                p.bike[1] += 0.4;
                p.forward = [0., 0., 1.];
                p.up = [0., -1., 0.];
            }
            let sample = SampleV2::from(p);
            let m = transform(&sample, Accessory::Jets).unwrap();
            ride.update(sample, m, now, Accessory::Jets, 1.);
            assert_eq!(ride.previous_jets.len(), 1);
            let mut lens = viewport(&a);
            lens.matrix[3][1] += 0.2;
            assert!(ride.paired_jets(ride.last.as_ref().unwrap(), &lens, now).is_none());
        }
    }

    #[test]
    fn grip_and_tail_clear_the_road_and_rear_wheel() {
        let parts = geometry();
        assert!(parts.iter().map(|p| p.indices.len()).sum::<usize>() < 3000);
        for part in &parts {
            assert!(!part.vertices.is_empty() && !part.indices.is_empty());
            assert!(part.indices.len().is_multiple_of(3));
            for &i in &part.indices {
                let v = part.vertices[i as usize];
                assert!((pose::dot(v.normal, v.normal) - 1.).abs() < 0.0001);
                let [x, y, z] = v.position;
                assert!(x.abs() < 0.127 && (-0.393..=0.261).contains(&z));
                assert!(y <= 0.260 && y * 0.80 - x.abs() * 0.60 > 0.010);
                if z < -0.271 { assert!(x.abs() > 0.059); }
            }
        }
        let [tray, pad, _, lamps] = &parts;
        for paint in [HEEL, SLIDER] {
            for side in [-1., 1.] {
                assert!(tray.vertices.iter().any(|v| v.rgba == paint && v.position[0] * side > 0.12));
            }
        }
        for (axis, size) in [(0, 0.238), (2, 0.510)] {
            let coords = pad.vertices.iter().filter(|v| v.rgba == RUBBER && v.position[1] < 0.165)
                .map(|v| v.position[axis]);
            let min = coords.clone().fold(f32::INFINITY, f32::min);
            let max = coords.fold(f32::NEG_INFINITY, f32::max);
            assert!((max - min - size).abs() < 0.0001);
        }
        for color in [TAIL, STRIP] {
            assert!(lamps.vertices.iter().any(|v| v.rgba == color));
        }
    }

    #[test]
    fn floor_tracks_chassis_up_and_rejects_bad_input() {
        let mut s = rider();
        assert_eq!(&transform(&s, Accessory::Deck).unwrap()[12..15], &[3., 4., 0.75]);
        s.pose.right = [0.8, 0., 0.6];
        s.pose.up = [-0.6, 0., 0.8];
        let m = transform(&s, Accessory::Deck).unwrap();
        assert!((m[12] - 3.15).abs() < 0.0001 && (m[14] - 0.8).abs() < 0.0001);
        s.pose.up = [0., 0., 1.];
        assert!(transform(&s, Accessory::Deck).is_none());
        for height in [f32::NAN, -1.1, 0.26] {
            let mut s = rider();
            s.floor_m = height;
            assert!(transform(&s, Accessory::Deck).is_none());
        }
        let mut s = rider();
        s.pose.camera[1] = f32::INFINITY;
        assert!(transform(&s, Accessory::Deck).is_none());
    }

    #[test]
    fn only_live_deck_frames_can_be_acknowledged() {
        let mut ride = Ride::new();
        let s = rider();
        let now = Instant::now();
        let m = transform(&s, Accessory::Deck).unwrap();
        ride.update(s, m, now, Accessory::Deck, 0.);
        let f = ride.fresh(now).unwrap().clone();
        assert!(f.bike.is_none() && !f.contact && f.transforms == [m; 4]);
        assert_eq!((f.grip_mm, f.reach_mm), (0, 0));
        assert_eq!(f.jet_power, None);
        ride.update(s, m, now, Accessory::Deck, 0.);
        assert!(ride.accepts(&f, now));
        let mut donor = f.clone();
        donor.bike = Some(Bike::Light);
        assert!(!ride.accepts(&donor, now));
        let stale = now + FRESH + Duration::from_millis(1);
        assert!(ride.fresh(stale).is_none() && !ride.accepts(&f, stale));
        let warm = now + Duration::from_millis(1507);
        ride.update(s, m, warm, Accessory::Deck, 0.);
        let replacement = ride.fresh(warm).unwrap().clone();
        assert_ne!(replacement.generation, f.generation);
        assert!(!ride.accepts(&f, warm));
        assert!(ride.accepts(&replacement, warm));
        ride.last = None;
        assert!(!ride.accepts(&replacement, warm));
        ride.update(s, m, warm, Accessory::Deck, 0.);
        assert!(!ride.accepts(&replacement, warm));
        assert!(Arc::ptr_eq(&f.asset, &ride.last.as_ref().unwrap().asset));
        ride.update(s, m, warm, Accessory::Jets, 0.);
        let jets = ride.fresh(warm).unwrap().clone();
        assert_eq!(jets.jet_power, Some(0.));
        assert_eq!((jets.grip_mm, jets.reach_mm), (0, 0));
        assert!(!ride.accepts(&replacement, warm));
        assert!(!Arc::ptr_eq(&jets.asset, &f.asset));
        ride.update(s, m, warm, Accessory::Jets, 1.);
        let hot = ride.fresh(warm).unwrap();
        assert!(ride.accepts(&jets, warm));
        assert_eq!(hot.jet_power, Some(1.));
        assert_eq!(jets.transforms[..3], hot.transforms[..3]);
        assert_ne!(jets.transforms[3], hot.transforms[3]);
        ride.update(s, m, warm, Accessory::Deck, 0.);
        assert!(!ride.accepts(&jets, warm));
        assert_eq!(ride.last.as_ref().unwrap().jet_power, None);
        assert!(Arc::ptr_eq(&f.asset, &ride.last.unwrap().asset));
    }
}
