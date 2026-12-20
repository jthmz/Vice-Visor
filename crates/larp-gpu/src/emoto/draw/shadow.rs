//! Compact road-space shadow map. Re-project all four fitted meshes into
//! the same light basis so wheel roll cannot move the shadow independently.
use super::{CONTACT_GAP, MAX_ROAD_GRADE, Constants, Lighting, Receiver, Road, View,
    belly_patch, contact_patch, road, tread_points};

// Maximum vertical road departure over the full cast. The shader allows
// less close to the tires where the two measured supports constrain it.
pub(super) const CAST_GAP: f32 = 0.16;
const MAX_REACH: f32 = 2.75;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode { Off, SunOnly, Contact }

pub(super) fn mode(pose: &super::super::Frame) -> Mode {
    if pose.front_in == 0 || pose.rear_in == 0 { return Mode::Off; }
    if pose.contact { return Mode::Contact; }
    // A momentary wheel lift on a moving bike does not extinguish the sun.
    // No previous plane or contact state is carried into this frame.
    if pose.bike.is_some() && pose.jet_power.is_none() && pose.mounted && pose.speed_mps >= 0.5 {
        Mode::SunOnly
    } else {
        Mode::Off
    }
}

// A wheelie invalidates the paired plane. For a moving, mounted bike
// (including its frozen Photo Mode pose), test the rear tire alone.
// This requests no front or undertray shading and asserts no ground state.
// tireContact still requires nearly horizontal scene depth within 60 mm.
pub(super) fn rear_patch(mode: Mode, transforms: &[[f32;16];4], radii: [f32;2],
    view: &View, mesh: &Constants) -> Option<Constants> {
    if mode != Mode::SunOnly { return None; }
    let [front, rear] = tread_points([&transforms[2], &transforms[3]], radii)?;
    let [x,y,lift] = std::array::from_fn(|i| front[i] - rear[i]);
    let span = x.hypot(y);
    // A pitched bike retains its wheelbase in 3D, not in plan view.
    // Require positive chassis up and reject a vertical or inverted rig.
    if !(transforms[0][6] > 0. && span > 0. && lift > MAX_ROAD_GRADE * span
        && (0.9..=1.65).contains(&span.hypot(lift))) { return None; }
    contact_patch(&transforms[3], radii[1], view, mesh)
}

pub(super) struct Cast {
    pub parts: [Constants; 4],
    pub receiver: Constants,
    pub lighting: Lighting,
}

impl Cast {
    /// Reuse the three road-only float4 lanes for the current part's
    /// light-space position. This is the same orthographic fit used by
    /// castBike, including the D3D viewport Y flip and the R8 height scale.
    /// Object coordinates enter after the very same suspension and fit.
    pub(super) fn surface(&self, part: usize) -> [[f32; 4]; 3] {
        let m = &self.parts[part];
        [
            std::array::from_fn(|j| 0.5 * (m[j][0] + m[j][3])),
            std::array::from_fn(|j| 0.5 * (m[j][3] - m[j][1])),
            std::array::from_fn(|j| 1.2 * (m[j][2] - 0.125 * m[j][3])),
        ]
    }
}

// The old studio key is useful for highlights when the sky is unavailable.
// Only a live daytime sample can enable a projected shadow.
pub(super) fn key(sun: Option<[f32; 3]>, strength: f32) -> [f32; 4] {
    let fallback = [-0.5, 0.3, 0.8, 0.0];
    let Some([x,y,z]) = sun else { return fallback; };
    let length = x.hypot(y).hypot(z);
    if !(0.8..=1.2).contains(&length) || !strength.is_finite() || z <= 0. {
        return fallback;
    }
    let elevation = z / length;
    if elevation <= 0.09 { return fallback; }
    [x/length, y/length, elevation, strength.clamp(0.,1.)]
}

fn fade(v: f32, low: f32, high: f32) -> f32 {
    let t = ((v - low) / (high - low)).clamp(0.,1.);
    t*t*(3. - 2.*t)
}

// Use the unspun axle basis of the measured road. World positions are
// differenced before multiplying, preserving detail far from the origin.
fn axes(g: &Road, x: f32, y: f32) -> [f32; 2] {
    let (u, v) = (g.middle[0], g.middle[1]);
    [u*x + v*y, u*y - v*x]
}

// Clip the twelve edges of a long cast to the usable depth interval. A
// close side camera can be inside its bounds while still seeing the tires.
// Preserve the stricter old cutoff for individual contact-only draws.
pub(super) fn clip(corners: &[[f64;3];8], paired: bool) -> Option<[f32;4]> {
    let mut rect = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
    let mut add = |[x,y,w]: [f64;3]| {
        for (j,v) in [x/w,y/w].into_iter().enumerate() {
            rect[j] = rect[j].min(v as f32);
            rect[j+2] = rect[j+2].max(v as f32);
        }
    };
    let mut cropped = false;
    for &p in corners {
        if !p.into_iter().all(f64::is_finite) { return None; }
        if (0.65..=20.).contains(&p[2]) { add(p); }
        else if paired { cropped = true; }
        else { return None; }
    }
    if cropped {
        for (i, a) in corners.iter().enumerate() {
            for bit in [1,2,4] {
                if i & bit != 0 { continue; }
                let b = corners[i | bit];
                for w in [0.65,20.] {
                    if a[2].min(b[2]) < w && w < a[2].max(b[2]) {
                        let t = (w - a[2]) / (b[2] - a[2]);
                        add([a[0]+t*(b[0]-a[0]), a[1]+t*(b[1]-a[1]), w]);
                    }
                }
            }
        }
    }
    for v in &mut rect { *v = v.clamp(-1.,1.); }
    (rect[0] < rect[2] && rect[1] < rect[3]).then_some(rect)
}

// Find the tire tangent on the measured slope even without a solar pass.
// Otherwise entering shade can slide a steered footprint several centimetres.
fn footprints(g: &Road, wheels: [&[f32;16]; 2], radii: [f32;2]) -> Option<[[f32;4];2]> {
    let mut feet = [[0.;4];2];
    for (i, wheel) in wheels.into_iter().enumerate() {
        let foot = g.feet[i];
        let [x,y] = axes(g, foot[0]-g.middle[12], foot[1]-g.middle[13]);
        let [a,b] = axes(g, wheel[0], wheel[1]);
        let flat = a.hypot(b);
        if !(0.99..=1.01).contains(&(flat*flat + wheel[2]*wheel[2])) { return None; }
        // road() anchors the cast at the world-down point of each rim.
        // For ambient contact only, project (0,grade,-1) into this wheel's
        // plane. Resolve it along the old down vector and rolling direction
        // (-b,a,0)/flat, scaling both by flat.
        let roll = g.grade * a;
        let down = flat*flat + g.grade*b*wheel[2];
        let len = down.hypot(roll);
        let turn = roll / len;
        let bank = wheel[2] * (down / len - 1.);
        let r = radii[i] / flat;
        feet[i] = [x + r*(a*bank - b*turn), y + r*(b*bank + a*turn), a/flat, b/flat];
    }
    Some(feet)
}

pub(super) struct Ambient {
    pub receiver: Constants,
    pub feet: [[f32;4];2],
}

pub(super) fn ambient(transforms: &[[f32;16];4], radii: [f32;2], view: &View,
    mesh: &Constants) -> Option<Ambient> {
    let wheels = [&transforms[2], &transforms[3]];
    let g = road(wheels, radii, &transforms[0])?;
    let feet = footprints(&g, wheels, radii)?;
    // Cover the undertray and the actual steered ellipses in a single quad.
    // Preserve the 60 mm ambient depth test, even near the camera.
    let mut half_width = 0.355_f32;
    let mut half_length = 0.73 * g.span;
    for [x,y,a,b] in feet {
        half_width = half_width.max(x.abs() + (0.145*a).hypot(0.275*b));
        half_length = half_length.max(y.abs() + (0.275*a).hypot(0.145*b));
    }
    let bounds = Receiver { rect: [0.,0.,half_width,half_length], gap: CONTACT_GAP };
    let mut receiver = belly_patch(&g, view, mesh, Some(bounds))?;
    receiver[6][3] = -4.;
    Some(Ambient { receiver, feet })
}

pub(super) fn for_mode(mode: Mode, parts: &[Constants; 4], transforms: &[[f32;16];4],
    radii: [f32;2], view: &View, lighting: Lighting) -> Option<Cast> {
    if mode == Mode::Off { return None; }
    let mut cast = project(parts, transforms, radii, view, lighting)?;
    if mode == Mode::SunOnly {
        cast.receiver[6][3] = -5.;
    }
    Some(cast)
}

fn project(parts: &[Constants; 4], transforms: &[[f32;16];4], radii: [f32;2],
    view: &View, mut lighting: Lighting) -> Option<Cast> {
    let [x, y, z, power] = lighting[1];
    if power <= 0. || lighting[0][2] <= 0. { return None; }
    let wheels = [&transforms[2], &transforms[3]];
    let g = road(wheels, radii, &transforms[0])?;
    let [dx, dy] = axes(&g, x, y);
    let incidence = z - g.grade*dy;
    // One grazing fade. Multiplying separate horizon and grade fades
    // all but erased a late-afternoon cast even on a 4.5% road.
    let strength = power * fade(z.min(incidence), 0.09, 0.20);
    if !(strength > 0.001) { return None; }
    lighting[1][3] = strength;
    // Bound grazing reach without rotating the silhouette or clipping
    // the taller parts of the bike at the edge of the shadow map.
    let divisor = incidence.max(dx.hypot(dy) / MAX_REACH);
    let ray = [-dx/divisor, -dy/divisor];
    // Include the whole footprint and another 1.5 m of projected height.
    // directionalCoverage uses the same midpoint to recover the ray.
    let [cx,cy] = ray.map(|v| 0.75*v);
    let width = 0.90 + cx.abs();
    let length = 0.5*g.span + 0.57 + cy.abs();
    // An elevated or depressed receiver moves the sampling point along
    // this ray. Expand just the raster bounds, retaining map resolution.
    let bounds = [cx,cy,width + CAST_GAP*ray[0].abs(),length + CAST_GAP*ray[1].abs()];
    let mut receiver = belly_patch(&g, view, &parts[0], Some(Receiver { rect: bounds, gap: CAST_GAP }))?;
    receiver[6][3] = -3.;
    lighting[2] = [cx,cy,0.5/width,0.5/length];
    lighting[3..].copy_from_slice(&footprints(&g, wheels, radii)?);
    let mut caster = *parts;
    for (words, m) in caster.iter_mut().zip(transforms) {
        // Keep every deformation lane (including rim, rider, fork and
        // rear suspension). Only the camera and depth convention change.
        for (i, row) in words[..4].iter_mut().enumerate() {
            let w = if i == 3 { 1. } else { 0. };
            let [u,v,h] = std::array::from_fn(|j| m[4*i+j] - w*g.middle[12+j]);
            let [a,b] = axes(&g,u,v);
            let height = h - g.grade*b;
            // D3D raster Y points down while homogeneous clip Y points up.
            *row = [(a + height*ray[0] - w*cx)/width,
                   -(b + height*ray[1] - w*cy)/length,
                    height*0.5 + w*0.125, w];
            if !row.iter().all(|v| v.is_finite()) { return None; }
        }
        words[9][2] = 1.;
    }
    Some(Cast { parts: caster, receiver, lighting })
}

// Lab replay only. Report CPU submission decisions, never pixels or
// absolute world coordinates. Do not stall presentation for a readback.
pub(super) fn report(frame: &super::Held, grounded: bool, radii: [f32;2],
    lighting: Lighting, cast: Option<&Cast>, rear: Option<&Constants>, depth: i32) {
    use std::time::{Duration, Instant};
    static LAST: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);
    let Ok(mut last) = LAST.try_lock() else { return; };
    let now = Instant::now();
    if last.is_some_and(|t| now.saturating_duration_since(t) < Duration::from_secs(1)) { return; }
    *last = Some(now);
    drop(last);
    let input = &frame.inputs;
    let pose = &input.frame;
    let m = &pose.transforms;
    let ground = road([&m[2],&m[3]], radii, &m[0]);
    let meter = lighting[0];
    let [x,y,z,power] = lighting[1];
    let mode = if !grounded && cast.is_some() { "sun only" }
        else if rear.is_some() { "rear depth test" }
        else if !grounded { "off" }
        else if cast.is_some() { "projected" }
        else if meter[2] <= 0. { "ambient/no meter" }
        else if power <= 0. { "ambient/no sun" }
        else if ground.is_none() { "ambient/no plane" }
        else { "ambient/angle or bounds" };
    let incidence = ground.as_ref().map(|g| z-g.grade*axes(g,x,y)[1]);
    let eye_m = ground.as_ref().map(|g| {
        [0,1,2].map(|j| (input.view.to_world[3][j]-f64::from(g.middle[12+j])) as f32)
    });
    let Some(bike) = pose.bike else { return; };
    tracing::info!(?bike, generation=pose.generation, mounted=pose.mounted, mode, ?meter, ?eye_m,
        sun=?pose.sun, direct=pose.sun_strength,
        grade=?ground.as_ref().map(|g| g.grade), ?incidence,
        effective=cast.map_or(0., |c| c.lighting[1][3]), map=?cast.map(|c| c.lighting[2]),
        rect=?cast.map(|c| c.receiver[4]).or_else(|| rear.map(|c| c[4])),
        render=?input.render, output=?frame.surface.size,
        jitter=?input.jitter, reverse=input.inverted, color=frame.surface.format.0, depth,
        "E-Moto road shadow");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shader_float(name: &str) -> f32 {
        let prefix = format!("const float {name} = ");
        let (_, tail) = super::super::SHADER.split_once(prefix.as_str()).unwrap();
        tail.split_once(';').unwrap().0.trim().parse().unwrap()
    }

    #[test]
    fn sdr_contact_core_survives_sun_without_clipping_the_road_response() {
        // Exercise the actual shader gain against the peak tire density,
        // roadExposure ramp and direct cast, including the shade floor.
        let gain = shader_float("tireOverlap");
        let limit = shader_float("maxContact");
        let floor = shader_float("sdrShadeFloor");
        let ramp = shader_float("sdrShadeRamp");
        let opacity = shader_float("sdrSunOpacity");
        assert!(opacity < ramp && opacity < limit && limit <= 0.68);
        let cast = |gray: f32| opacity * ((gray - floor) / (ramp * gray).max(0.001)).clamp(0., 1.);
        let blend = |tire: f32, solar: f32| {
            let high = tire.max(solar);
            high + ((1. - high) * gain).min(2. * (limit - high)) * tire.min(solar)
        };
        // Ember side capture. A native shadow leaves approx. [88,83,84]
        // on the same [232,220,204] concrete. Before calibration the bike
        // left [111,106,98]. Preserve the red/blue balance to within 6.
        let gray = (0.23*232. + 0.67*220. + 0.10*204.) / 255.;
        let alpha = cast(gray);
        for (source, sky, target) in [(232., 0., 88.), (220., 0.002, 83.), (204., 0.034, 84.)] {
            let pixel = source * (1. - alpha) + 255. * sky * alpha;
            assert!((pixel - target).abs() <= 6.);
        }
        assert_eq!(cast(70./255.), 0.);
        // Mid-grey pavement right beneath the rear tread in chase view.
        assert!((0.58..0.62).contains(&blend(0.308, 0.497)));
        for density in [0., 0.30, 0.65, 1.09] {
            for coverage in [0., 0.25, 0.5, 0.75, 1.] {
                let mut prev = 0.;
                for pixel in 0..=255 {
                    let gray = pixel as f32 / 255.;
                    let tire = density * 0.425 * (0.63 + 0.43 * fade(gray, 0.035, 0.42));
                    let solar = coverage * cast(gray);
                    let alpha = blend(tire, solar);
                    assert!((tire.max(solar)..0.68).contains(&alpha));
                    if tire == 0. || solar == 0. { assert_eq!(alpha, tire.max(solar)); }
                    let road = gray * (1. - alpha);
                    assert!(road >= prev);
                    prev = road;
                }
            }
        }
    }

    #[test]
    fn no_solar_cast_for_night_bad_samples_or_dark_weather() {
        for sun in [None, Some([0.,0.,-1.]), Some([1.,0.,0.06]), Some([f32::NAN,1.,0.])] {
            assert_eq!(key(sun, 1.)[3], 0.);
        }
        let up = Some([0.,0.,1.]);
        assert_eq!(key(up, 0.)[3], 0.);
        assert_eq!(key(up, f32::NAN)[3], 0.);
        assert_eq!(key(up, 0.45)[3], 0.45);
        assert_eq!(key(up, 2.)[3], 1.);
        // Defer fading until the measured road angle is available.
        assert_eq!(key(Some([0.98,0.,0.20]), 1.)[3], 1.);
    }

    #[test]
    fn camera_inside_the_cast_does_not_erase_the_visible_contact() {
        let corners = std::array::from_fn(|i| [
            if i & 1 == 0 { -0.26 } else { 0.26 },
            if i & 2 == 0 { -0.13 } else { 0.13 },
            if i & 4 == 0 { -0.5 } else { 2. },
        ]);
        assert!(clip(&corners,false).is_none());
        let rect = clip(&corners,true).unwrap();
        for (a,b) in rect.into_iter().zip([-0.4,-0.2,0.4,0.2]) { assert!((a-b).abs() < 1e-6); }
        assert!(clip(&[[0.,0.,-1.];8],true).is_none());
        assert!(clip(&[[0.,0.,25.];8],true).is_none());
        assert!(clip(&[[f64::NAN,0.,1.];8],true).is_none());
    }

    fn overhead() -> View {
        View {
            to_world: [[1.,0.,0.,0.], [0.,1.,0.,0.], [0.,0.,1.,0.], [5000.,-6000.,3.,1.]],
            from_world: [[1.,0.,0.,0.], [0.,1.,0.,0.], [0.,0.,1.,0.], [-5000.,6000.,-3.,1.]],
            to_clip: [[1.,0.,0.,0.], [0.,1.,0.,0.], [0.,0.,0.,-1.], [0.,0.,0.1,0.]],
            from_clip: [[1.,0.,0.,0.], [0.,1.,0.,0.], [0.,0.,0.,10.], [0.,0.,-1.,0.]],
            near: 0.1, far: 10000., fov: 1., aspect: 1.,
        }
    }

    #[test]
    fn lifted_front_requests_only_the_current_rear_tire_depth_test() {
        let view = overhead();
        let mut mesh = [[0.;4];10];
        mesh[8] = [0.5,0.5,959.,539.];
        mesh[9] = [0.25,-0.125,1.,0.];
        // Ember immediately before Photo Mode latched: forward.z ~.717,
        // up.z ~.697. The shorter wheelbase also falls below 0.9 m in XY.
        for (radii, base) in [([0.347,0.340],1.38), ([0.3113,0.3113],1.255)] {
            let rear = [-1.,0.,0.,0., 0.,-0.717,0.697,0., 0.,0.697,0.717,0., 5000.,-6000.,radii[1],1.];
            let mut rig = [rear;4];
            rig[2][13] += 0.697 * base;
            rig[2][14] = radii[0] + 0.717 * base;
            let patch = |mode, rig: &[[f32;16];4]| rear_patch(mode, rig, radii, &view, &mesh);
            assert!(road([&rig[2],&rig[3]], radii, &rig[0]).is_none());
            let c = patch(Mode::SunOnly, &rig).unwrap();
            assert_eq!(c, contact_patch(&rear, radii[1], &view, &mesh).unwrap());
            assert_eq!(c[6][1..], [0., CONTACT_GAP, -1.]);
            assert!(patch(Mode::Contact, &rig).is_none());
            assert!(patch(Mode::Off, &rig).is_none());
            for (part, lane, value) in [
                (2,14,radii[0]), (2,14,radii[0]+0.15), (2,14,radii[0]-0.8), (2,14,f32::NAN),
                (2,13,-5996.), (0,6,-0.697), (3,0,0.5),
            ] {
                let mut bad = rig;
                bad[part][lane] = value;
                assert!(patch(Mode::SunOnly, &bad).is_none());
            }
            let mut unseen = rig;
            for m in &mut unseen { m[12] += 8.; }
            assert!(patch(Mode::SunOnly, &unseen).is_none());
        }
    }

    #[test]
    fn both_rigs_cast_away_from_the_sun_and_anchor_to_both_tires_on_grade() {
        let view = overhead();
        for (radius,half) in [(0.3113,0.6275),(0.3273,0.690)] {
            let frame = [1.,0.,0.,0., 0.,0.,1.,0., 0.,1.,0.,0., 5000.,-6000.,0.,1.];
            let mut transforms = [frame;4];
            for (i, along) in [(2,half),(3,-half)] {
                transforms[i][13] += along;
                transforms[i][14] = radius + 0.10*along;
            }
            let mut parts = [[[0.;4];10];4];
            for (i,c) in parts.iter_mut().enumerate() {
                c[6][3] = i as f32 + 1.;
                c[8] = [0.5,0.5,959.,539.];
                c[9] = [0.25,-0.125,1.,0.055];
            }
            let mut lights = [[0.;4];5];
            lights[1] = key(Some([0.6,0.,0.8]),1.);
            assert!(project(&parts,&transforms,[radius;2],&view,lights).is_none());
            lights[0] = [960.,540.,140.,70.];
            // Volta and Ember have asymmetric tire pairs. The road
            // angle comes from contacts, not from the axle heights.
            for pair in [[0.297,0.291],[0.347,0.340]] {
                let mut rig = transforms;
                rig[2][14] = pair[0] + 0.10*half;
                rig[3][14] = pair[1] - 0.10*half;
                let day = project(&parts,&rig,pair,&view,lights).unwrap();
                let shade = ambient(&rig,pair,&view,&parts[0]).unwrap();
                assert_eq!(shade.feet[..],day.lighting[3..]);
                assert!((shade.receiver[6][1]-0.1).abs() < 0.0001);
                assert_eq!(shade.receiver[6][2..],[0.060,-4.]);
                rig[3][14] += 1.;
                assert!(ambient(&rig,pair,&view,&parts[0]).is_none());
            }
            let cast = project(&parts,&transforms,[radius;2],&view,lights).unwrap();
            assert_eq!(cast.receiver[6][3], -3.);
            let render = |mode, rig: &[[f32;16];4], light| {
                for_mode(mode,&parts,rig,[radius;2],&view,light)
            };
            let lifted = render(Mode::SunOnly,&transforms,lights).unwrap();
            assert_eq!(lifted.receiver[6][3], -5.);
            assert_eq!(lifted.parts, cast.parts);
            assert_eq!(lifted.lighting, cast.lighting);
            assert_eq!(render(Mode::Contact,&transforms,lights).unwrap().receiver,cast.receiver);
            assert!(render(Mode::Off,&transforms,lights).is_none());
            let mut dark = lights;
            dark[1][3] = 0.;
            assert!(render(Mode::SunOnly,&transforms,dark).is_none());
            let mut steep = transforms;
            steep[2][14] += 1.;
            assert!(render(Mode::SunOnly,&steep,lights).is_none());
            assert!((cast.receiver[6][1]-0.1).abs() < 0.0001);
            // A blocker and a surface point on the same sun ray hit the
            // same texel. Only the former may darken the latter. Check the
            // viewport orientation on all four distinct geometry draws.
            for i in 0..4 {
                let surface = cast.surface(i);
                let at = |p: [f32; 4]| surface.map(|axis| {
                    axis.into_iter().zip(p).map(|(x,y)| x*y).sum::<f32>()
                });
                let low = at([0., 0., 0., 1.]);
                let high = at([0.3, 0.4, 0., 1.]);
                assert!((high[0] - low[0]).abs() < 1e-6);
                assert!((high[1] - low[1]).abs() < 1e-6);
                assert!((high[2] - low[2] - 0.24).abs() < 1e-6);
                assert!(at([0.,0.,0.1,1.])[1] > low[1]);
                assert_eq!(low[0], 0.5 * (cast.parts[i][3][0] + 1.));
                assert_eq!(low[1], 0.5 * (1. - cast.parts[i][3][1]));
            }
            let footprint = |part: usize, height: f32| {
                let [cx,cy,sx,sy] = cast.lighting[2];
                let c = &cast.parts[part];
                [cx+(c[3][0]+height*c[1][0])/(2.*sx), cy-(c[3][1]+height*c[1][1])/(2.*sy)]
            };
            for i in [2,3] {
                let [x,y] = footprint(i,-radius);
                // The cast stays anchored at world down. Only contact
                // lighting moves to the tire tangent on the measured grade.
                let [fx,fy,_,_] = cast.lighting[i+1];
                let grade = cast.receiver[6][1];
                let shift = radius * grade / grade.hypot(1.);
                assert!((x-fx).abs() < 0.0001 && (y+shift-fy).abs() < 0.0001);
            }
            // At +5.66749% the Light's front tire needs about 17.6 mm of
            // uphill shift. Reverse the hill, then turn only the front
            // axle. The patch must stay on that wheel's rolling line.
            for grade in [0., 0.0566749, -0.0566749] {
                let mut angled = transforms;
                angled[2][14] = radius + grade*half;
                angled[3][14] = radius - grade*half;
                angled[2][0] = 0.8;
                angled[2][1] = 0.6;
                angled[2][8] = -0.6;
                angled[2][9] = 0.8;
                let result = project(&parts,&angled,[radius;2],&view,lights).unwrap();
                let dark = ambient(&angled,[radius;2],&view,&parts[0]).unwrap();
                assert_eq!(dark.feet[..],result.lighting[3..]);
                assert_eq!(dark.receiver[6][1],result.receiver[6][1]);
                assert_eq!(dark.receiver[6][2..],[0.060,-4.]);
                let g = result.receiver[6][1];
                let shift = |slope: f32| radius * slope / slope.hypot(1.);
                let [x,y,..] = result.lighting[3];
                let [_,rear,..] = result.lighting[4];
                let along = angled[2][13] - frame[13];
                assert!((x + 0.6*shift(0.8*g)).abs() < 1e-5);
                assert!((y - along - 0.8*shift(0.8*g)).abs() < 1e-5);
                assert!((rear + along - shift(g)).abs() < 1e-5);
            }
            // A point 80 cm up must move 60 cm west with this sun.
            assert!((footprint(0,0.8)[0]+0.6).abs() < 1e-5);
            for i in 0..4 { assert_eq!(cast.parts[i][4..], parts[i][4..]); }
            // A changed fork matrix moves only its own shadow.
            transforms[1][12] += 0.125;
            let turned = project(&parts,&transforms,[radius;2],&view,lights).unwrap();
            assert_ne!(cast.parts[1],turned.parts[1]);
            for i in [0,2,3] { assert_eq!(cast.parts[i],turned.parts[i]); }
            let mut forward = view.clone();
            forward.from_clip[2][3] = -10.;
            forward.from_clip[3][3] = 10.;
            parts[0][9][2] = 0.;
            let forward_cast = project(&parts,&transforms,[radius;2],&forward,lights).unwrap();
            assert_eq!(forward_cast.receiver[..4],cast.receiver[..4]);
            assert_eq!(forward_cast.parts[0],cast.parts[0]);
            // Near the measured 17:00 incidence, direct light should be
            // preserved and the cast length bounded along its azimuth.
            lights[1] = key(Some([-0.917,0.323,0.23256]),0.85);
            let low = project(&parts,&transforms,[radius;2],&view,lights).unwrap();
            assert!((low.lighting[1][3]-0.85).abs() < 0.001);
            assert_eq!(low.receiver[6][2], CAST_GAP);
            let [cx,cy,..] = low.lighting[2];
            assert!((cx.hypot(cy)/0.75-MAX_REACH).abs() < 1e-5);
            assert!((cx*0.323+cy*0.917).abs() < 1e-5);
            // The receiving surface slopes across the bike by 5%.
            // Following the ray back from that surface recovers the
            // exact footprint of a caster one metre above the axle line.
            let across = cx/0.75;
            let bank_x = across/(1.+0.05*across);
            let bank_z = 0.05*bank_x;
            assert!(bank_z > 0.060 && bank_z < CAST_GAP);
            let sample = (bank_x + cx*(bank_z/0.75-1.))*low.lighting[2][2]+0.5;
            let caster = 0.5*(low.parts[0][3][0]+low.parts[0][1][0])+0.5;
            assert!((sample-caster).abs() < 1e-5);
            lights[1] = key(Some([0.,0.975,0.225]),1.);
            let grazing = project(&parts,&transforms,[radius;2],&view,lights).unwrap();
            assert!((0.1..0.5).contains(&grazing.lighting[1][3]));
            lights[1] = key(Some([0.,0.99,0.15]),1.);
            assert!(project(&parts,&transforms,[radius;2],&view,lights).is_none());
        }
    }
}
