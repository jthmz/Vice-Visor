//! Folding hardware on the Boomazoom pods. Local X points left, Y up, Z
//! forward. The scooter's real wheels, contact and collision stay untouched.
use super::{Color, Part, Point, face, slab};

const PIN_X: f32 = 0.358;
const PIN_Z: f32 = -0.453;
const SWEEP: f32 = 103.;
const INK: Color = [33, 34, 50, 255];
const VIOLET: Color = [105, 59, 186, 255];
const METAL: Color = [170, 181, 195, 255];
const CORAL: Color = [253, 64, 105, 255];
// These three IDs select the two pivoting arms and their common sliding
// shoe in draw.hlsl. Only the solid pod draw interprets them.
const FRONT_ARM: Color = [147, 158, 178, 255];
const AFT_ARM: Color = [127, 138, 158, 255];
const SKI: Color = [52, 53, 66, 255];

/// Rotate the entire panel about the pod's upright pin, including the
/// translation to and from that pin. The plugin already eased the angle.
pub(super) fn sweep(m: [f32; 16], side: f32, extension: f32) -> [f32; 16] {
    if extension == 0. { return m; }
    let (s, c) = (side * SWEEP.to_radians() * extension).sin_cos();
    let mut wing = m;
    for i in 0..3 {
        wing[i] = m[i] * c - m[8+i] * s;
        wing[8+i] = m[i] * s + m[8+i] * c;
        wing[12+i] += (m[i] - wing[i]) * side * PIN_X + (m[8+i] - wing[8+i]) * PIN_Z;
    }
    wing
}

/// The four-bar linkage opens during transition and retracts against
/// the pods in cruise. Folding for approach reverses the same linkage.
pub(in crate::emoto) fn skid_angle(extension: f32) -> (f32, f32) {
    let ramp = (extension * 5.).min((1. - extension) * 2.5).clamp(0., 1.);
    (78_f32.to_radians() * ramp * ramp * (3. - 2. * ramp)).sin_cos()
}

pub(super) fn mount(p: &mut Part, side: f32) {
    let x = 1000. * PIN_X * side;
    let z = 1000. * PIN_Z;
    slab(p, [x, 294., z], [82., 45., 91.], [15., 5., 0.], INK);
    slab(p, [x, 332., z], [46., 50., 46.], [13., 3., 0.], METAL);
    slab(p, [x, 336., z], [30., 7., 30.], [9., 2., 0.], INK);

    // Two parallel 206 mm links per shoe, slightly offset laterally so
    // they nest when closed. Their pivot axes are shared with draw.hlsl.
    let track = 369. * side;
    slab(p, [track, 110., -308.], [55., 43., 211.], [7., 3., 0.], INK);
    for (hinge, shift, metal) in [(-224., -10., FRONT_ARM), (-392., 10., AFT_ARM)] {
        slab(p, [track + side * shift, 81., hinge - 103.], [14., 18., 222.], [4., 2., 0.], metal);
    }
    slab(p, [track, 72., -514.], [51., 22., 280.], [13., 5., 0.], SKI);
}

// The panels stow along the pods, then open to a swept planform. Build
// complete cross sections so the leading edge and trailing lip stay closed
// from underneath as well as in the chase view.
pub(super) fn panel(p: &mut Part, side: f32) {
    let section = |span: f32| {
        let t = span / 700.;
        let nose = -77. + t * 91.;
        let chord = 244. - 144. * t;
        let thickness = 37. - 21. * t;
        let camber = 299. + 34. * t * t;
        let shape = [
            (0., 0.), (0.08, -0.30), (0.42, -0.38), (0.86, -0.20), (1., -0.08),
            (1., 0.08), (0.82, 0.29), (0.32, 0.59), (0.07, 0.36),
        ];
        shape.map(|(u, h)| [
            side * (PIN_X + (nose + u * chord) * 0.001),
            (camber + h * thickness) * 0.001,
            PIN_Z + span * 0.001,
        ])
    };
    let mut surface = |mut points: [Point; 4], color| {
        if side < 0. { points.reverse(); }
        face(p, &points, color);
    };
    let mut a = section(-35.);
    for (span, finish) in [
        (48., INK), (62., METAL), (104., VIOLET), (124., CORAL),
        (411., VIOLET), (526., VIOLET), (546., METAL), (563., INK),
        (608., CORAL), (672., VIOLET), (700., INK),
    ] {
        let b = section(span);
        for i in 0..a.len() {
            let j = (i + 1) % a.len();
            let color = match i { 0 | 8 => METAL, 1..=4 => INK, _ => finish };
            surface([a[i], a[j], b[j], b[i]], color);
        }
        a = b;
    }
    let mut root = section(-35.);
    if side > 0. { root.reverse(); } else { a.reverse(); }
    face(p, &root, INK);
    face(p, &a, INK);
    // Recessed tip fences with a port red / starboard cyan position light.
    let tip = (PIN_X * 1000. + 64.) * side;
    slab(p, [tip, 396., 228.], [93., 72., 20.], [7., 3., -0.27], INK);
    let light = if side > 0. { [255, 55, 85, 255] } else { super::STRIP };
    slab(p, [tip, 399., 228.], [87., 9., 16.], [5., 2., -0.27], light);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirrored_sweeps_keep_both_pins_fixed_and_clear_the_rider() {
        let base = [1.,0.,0.,0., 0.,1.,0.,0., 0.,0.,1.,0., 0.,0.,0.,1.];
        let parts = super::super::jets::geometry();
        for (side, part) in [(-1., &parts[1]), (1., &parts[2])] {
            assert_eq!(sweep(base, side, 0.), base);
            for step in 0..=32 {
                let m = sweep(base, side, step as f32 / 32.);
                let place = |x, z| (m[0]*x + m[8]*z + m[12], m[2]*x + m[10]*z + m[14]);
                let (px, pz) = place(side * PIN_X, PIN_Z);
                assert!((px - side * PIN_X).abs() < 1e-6 && (pz - PIN_Z).abs() < 1e-6);
                assert!((m[0]*m[10] - m[2]*m[8] - 1.).abs() < 1e-6);
                let mut reach = 0_f32;
                for v in &part.vertices {
                    let [x, y, z] = v.position;
                    let (u, f) = place(x, z);
                    assert!(side * u > 0.25 && y > 0.275 && f > -0.80);
                    reach = reach.max(side * u);
                }
                if step == 0 { assert!(reach < 0.54); }
                if step == 32 { assert!((1.0..1.08).contains(&reach)); }
            }
        }
    }

    #[test]
    fn skid_shoes_retract_on_ground_and_in_cruise() {
        assert_eq!(skid_angle(0.), (0., 1.));
        assert_eq!(skid_angle(1.), (0., 1.));
        let (s, c) = skid_angle(0.4);
        assert!(s > 0.97 && c > 0.20);
        let shoe_height = 0.072 - 0.206 * s;
        assert!((-0.14..-0.12).contains(&shoe_height));
        for pivot in [-0.224, -0.392] {
            let shoe = pivot - 0.206 + 0.206 * (1. - c);
            assert!(((shoe - pivot).hypot(shoe_height - 0.072) - 0.206).abs() < 1e-6);
        }
    }
}
