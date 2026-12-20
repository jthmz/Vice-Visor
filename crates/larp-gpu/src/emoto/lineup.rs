//! Render-only companions. The Ultra remains the sole interactive bike.
use super::{
    Asset, Bike, Frame, Status, asset, dot,
    pose::{ImportOrigin, Placement, Roll},
};
use std::sync::Arc;

// Right, forward and outward yaw relative to the parked Ultra, in metres and degrees.
const BAYS: [(Bike, f32, f32, f32); 3] = [
    (Bike::Light, -1.27, -0.17, -9.),
    (Bike::Ember, 1.28, -0.22, 8.),
    (Bike::Volta, 2.63, -0.56, 16.),
];
type V = [f32; 3];

fn cross([x, y, z]: V, [a, b, c]: V) -> V {
    [y * c - z * b, z * a - x * c, x * b - y * a]
}
fn unit(v: V) -> Option<V> {
    let n = dot(v, v).sqrt();
    (n.is_finite() && n > 0.001).then(|| v.map(|x| x / n))
}

pub(super) fn eligible(a: &Frame) -> bool {
    a.bike == Some(Bike::Ultra)
        && !a.mounted
        && a.contact
        && !a.burnout
        && a.speed_mps.abs() <= 0.10
        && a.travel_m.abs() <= 0.01
}

fn pavement(a: &Frame) -> Option<Placement> {
    if !eligible(a) {
        return None;
    }
    let [body, _, front, rear] = a.transforms;
    let parts = a.asset.rig.parts;
    // The first column is rider-left. Remove kickstand lean and ignore
    // steering yaw. Only longitudinal grade is measured by the game.
    let right = unit([-body[0], -body[1], 0.])?;
    let heading = [-right[1], right[0], 0.];
    let delta: V = std::array::from_fn(|i| front[12 + i] - rear[12 + i]);
    let length = dot(delta, heading);
    if !(0.75..=2.).contains(&length) {
        return None;
    }
    let front_r = parts.front.radius?;
    let rear_r = parts.rear.radius?;
    let grade = (delta[2] - front_r + rear_r) / length;
    if grade.abs() > 0.30 {
        return None;
    }
    let forward = unit([heading[0], heading[1], grade])?;
    let up = cross(right, forward);
    // Anchor at the mean tread level, including existing tire compression.
    let origin = std::array::from_fn(|i| (front[12 + i] + rear[12 + i] - (front_r + rear_r) * up[i]) * 0.5);
    let base = Placement {
        origin,
        right,
        forward,
        up,
        scale: 1.,
    };
    base.valid().then_some(base)
}

fn bay_pose(ground: Placement, (_, side, along, yaw): (Bike, f32, f32, f32)) -> Placement {
    let (s, c) = yaw.to_radians().sin_cos();
    Placement {
        origin: ground.point([-side, 0., along]),
        right: std::array::from_fn(|i| ground.right[i] * c - ground.forward[i] * s),
        forward: std::array::from_fn(|i| ground.forward[i] * c + ground.right[i] * s),
        ..ground
    }
}

fn treads(base: Placement, model: &Asset) -> [V; 2] {
    let parts = model.rig.parts;
    // The pack decoder takes each radius from its hub's local Y. Both
    // contact points therefore lie on Y=0 even with unequal wheel sizes.
    [parts.front, parts.rear].map(|p| base.point([p.pivot[0], 0., p.pivot[2]]))
}

// Always query the original bay, never a previous fit. Responses use the
// same stable Light / Ember / Volta order and front then rear in each bay.
pub(super) fn contact_points(anchor: &Frame) -> Option<[[[f32; 3]; 2]; 3]> {
    let ground = pavement(anchor)?;
    let mut points = [[[0.; 3]; 2]; 3];
    for (pair, bay) in points.iter_mut().zip(BAYS) {
        let model = asset(bay.0).ok()?;
        *pair = treads(bay_pose(ground, bay), &model);
    }
    Some(points)
}

fn measured(base: Placement, model: &Asset, heights: [f32; 2]) -> Option<Placement> {
    let [front, rear] = treads(base, model);
    let [zf, zr] = heights;
    // The native probe accepts 45 cm around the estimate. Leave a small
    // margin for movement since sampling, but reject other surfaces.
    if !((zf - front[2]).abs() <= 0.50 && (zr - rear[2]).abs() <= 0.50) {
        return None;
    }
    let [dx, dy, dz] = [front[0] - rear[0], front[1] - rear[1], zf - zr];
    let run = dx.hypot(dy);
    if dz.abs() > 0.26 * run {
        return None;
    }
    // Only longitudinal grade is observable per bay. Keep the axle
    // horizontal. Rotate the entire bike rigidly about the tread midpoint
    // so both tires are tangent to the measured line without stretching it.
    let right = unit([dy, -dx, 0.])?;
    let forward = unit([dx, dy, dz])?;
    let mut fit = Placement {
        origin: [0.; 3],
        right,
        forward,
        up: cross(right, forward),
        scale: 1.,
    };
    let [f, r] = treads(fit, model);
    let center = [
        0.5 * (front[0] + rear[0]),
        0.5 * (front[1] + rear[1]),
        0.5 * (zf + zr),
    ];
    fit.origin = std::array::from_fn(|i| center[i] - 0.5 * (f[i] + r[i]));
    fit.origin[2] -= 0.008; // Match the live rig's loaded tread in fitting::place.
    fit.valid().then_some(fit)
}

fn display(
    a: &Frame,
    ground: Placement,
    bay: (Bike, f32, f32, f32),
    model: Arc<Asset>,
    heights: Option<[f32; 2]>,
) -> Option<Frame> {
    let bike = bay.0;
    let base = bay_pose(ground, bay);
    let base = heights.and_then(|z| measured(base, &model, z)).unwrap_or(base);
    let transforms = model
        .rig
        .pose(base, 0., Roll::default(), ImportOrigin::Pivot)?
        .map(Placement::column_major);
    let fit = Status::new(bike, &model);
    Some(Frame {
        bike: Some(bike),
        chain_broken: false,
        asset: model,
        transforms,
        front_in: fit.front_in,
        rear_in: fit.rear_in,
        style: fit.style,
        reach_mm: 0,
        grip_mm: 0,
        jet_power: None, jet_wings: 0., jet_boost: 0.,
        speed_mps: 0.,
        travel_m: 0.,
        braking: false,
        burnout: false,
        ..a.clone()
    })
}

pub(super) fn parked(anchor: &Frame, heights: Option<[[f32; 2]; 3]>) -> Vec<Frame> {
    let Some(ground) = pavement(anchor) else {
        return Vec::new();
    };
    BAYS.into_iter()
        .enumerate()
        .filter_map(|(i, bay)| display(anchor, ground, bay, asset(bay.0).ok()?, heights.map(|z| z[i])))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::pack;
    use super::*;

    fn anchor() -> Frame {
        let asset = pack::bundled(Bike::Ultra).unwrap();
        let (s, c) = 0.075_f32.sin_cos();
        let base = Placement {
            origin: [10., -4., 2.],
            right: [1., 0., 0.],
            forward: [0., c, s],
            up: [0., -s, c],
            scale: 1.,
        };
        let transforms = asset
            .rig
            .pose(base, 0., Roll::default(), ImportOrigin::Pivot)
            .unwrap()
            .map(Placement::column_major);
        Frame {
            asset,
            transforms,
            bike: Some(Bike::Ultra),
            studio: true,
            chain_broken: false,
            grip_mm: 3,
            reach_mm: 2,
            jet_power: None, jet_wings: 0., jet_boost: 0.,
            sun: None,
            sun_strength: 0.,
            contact: true,
            front_in: 19,
            rear_in: 17,
            style: 1,
            burnout: false,
            braking: false,
            generation: 7,
            mounted: false,
            speed_mps: 0.,
            travel_m: 0.,
            sequence: 6,
            taken: std::time::Instant::now(),
            camera: [5., -1., 4.],
            camera_forward: [0., 1., 0.],
            camera_right: [1., 0., 0.],
            camera_up: [0., 0., 1.],
            fov_deg: 60.,
        }
    }

    #[test]
    fn own_hubs_follow_grade_and_splay_outward() {
        let a = anchor();
        let ground = pavement(&a).unwrap();
        assert!((ground.origin[2] - 2.).abs() < 0.0001);
        for bay in BAYS {
            let f = display(&a, ground, bay, pack::bundled(bay.0).unwrap(), None).unwrap();
            assert_eq!(f.camera, a.camera);
            assert_eq!(f.bike, Some(bay.0));
            let [_, _, front, rear] = f.transforms;
            assert!((front[12] - rear[12]) * bay.1 > 0.);
            let p = f.asset.rig.parts;
            for (wheel, radius) in [(front, p.front.radius), (rear, p.rear.radius)] {
                let hub = std::array::from_fn(|i| wheel[12 + i] - ground.origin[i]);
                assert!((dot(hub, ground.up) - radius.unwrap()).abs() < 0.0001);
            }
        }
    }

    #[test]
    fn each_bay_follows_its_own_front_and_rear_samples() {
        let a = anchor();
        let ground = pavement(&a).unwrap();
        for (bay, (height, slope)) in BAYS.into_iter().zip([(2.12, -0.16), (2.04, 0.19), (1.79, 0.)]) {
            let model = pack::bundled(bay.0).unwrap();
            let base = bay_pose(ground, bay);
            let [front, rear] = treads(base, &model);
            let dx = front[0] - rear[0];
            let dy = front[1] - rear[1];
            let run = dx.hypot(dy);
            let z = [height + 0.5 * run * slope, height - 0.5 * run * slope];
            let f = display(&a, ground, bay, model, Some(z)).unwrap();
            let p = f.asset.rig.parts;
            let [_, _, front_hub, rear_hub] = f.transforms;
            for (wheel, part) in [(front_hub, p.front), (rear_hub, p.rear)] {
                let along = ((wheel[12] - rear[0]) * dx + (wheel[13] - rear[1]) * dy) / run;
                let road = z[1] + along * slope;
                let support = part.radius.unwrap() * (1. + slope * slope).sqrt();
                assert!((wheel[14] - road - support + 0.008).abs() < 0.0001);
            }
            // Rigid rotation preserves each bike's native axle distance.
            let hubs: V = std::array::from_fn(|i| front_hub[12 + i] - rear_hub[12 + i]);
            let raw: V = std::array::from_fn(|i| p.front.pivot[i] - p.rear.pivot[i]);
            assert!((dot(hubs, hubs) - dot(raw, raw)).abs() < 0.0001);
        }
    }

    #[test]
    fn invalid_samples_preserve_the_original_bay() {
        let a = anchor();
        let ground = pavement(&a).unwrap();
        let bay = BAYS[2];
        let model = pack::bundled(bay.0).unwrap();
        let pose = |heights| {
            display(&a, ground, bay, model.clone(), heights)
                .unwrap()
                .transforms
        };
        let fallback = pose(None);
        for pair in [[f32::NAN, 2.], [2., f32::INFINITY], [5., 5.], [2.25, 1.75]] {
            assert_eq!(pose(Some(pair)), fallback);
        }
    }

    #[test]
    fn volta_tread_probes_match_the_mesh_and_its_own_wheelbase() {
        let model = pack::bundled(Bike::Volta).unwrap();
        let parts = model.rig.parts;
        for (i, part, radius) in [(2, parts.front, 0.297429), (3, parts.rear, 0.291429)] {
            let low = model.parts[i]
                .vertices
                .iter()
                .map(|v| v.position[1])
                .fold(f32::INFINITY, f32::min);
            assert!((part.radius.unwrap() - radius).abs() < 0.00001);
            assert!((part.pivot[1] + low).abs() < 0.002);
        }
        let ground = pavement(&anchor()).unwrap();
        let base = bay_pose(ground, BAYS[2]);
        let [front, rear] = treads(base, &model);
        for (point, offset) in [(front, 0.630), (rear, -0.630)] {
            let delta: V = std::array::from_fn(|i| point[i] - base.origin[i]);
            assert!((dot(delta, base.forward) - offset).abs() < 0.00001);
            assert!(dot(delta, base.up).abs() < 0.00001);
        }
    }

    #[test]
    fn no_display_for_rider_motion_or_wrong_anchor() {
        let mut a = anchor();
        a.contact = false;
        assert!(contact_points(&a).is_none());
        assert!(parked(&a, Some([[2.; 2]; 3])).is_empty());
        a.contact = true;
        a.mounted = true;
        assert!(pavement(&a).is_none());
        assert!(contact_points(&a).is_none());
        assert!(parked(&a, Some([[2.; 2]; 3])).is_empty());
        a.mounted = false;
        a.speed_mps = 1.;
        assert!(pavement(&a).is_none());
        a.speed_mps = 0.;
        a.bike = None;
        assert!(pavement(&a).is_none());
        a.bike = Some(Bike::Light);
        assert!(pavement(&a).is_none());
    }
}
