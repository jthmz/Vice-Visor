//! Short-range vertex occlusion, baked once before the private GPU upload.
//! A cell contributes at most one surface sample, irrespective of how
//! densely a bolt, cable or side panel was tessellated.
use super::{Asset, Bike, Mode, Part};
use crate::emoto::Status;

const SIDE: usize = 60;
const CELL: f32 = 0.04;
const REACH: f32 = 2. * CELL;
const SLICE: usize = SIDE * SIDE;
type Point = [f32; 3];

#[derive(Clone, Copy, Default)]
struct Cell {
    center: Point,
    count: u32,
}

fn index(p: Point) -> usize {
    let [x, y, z] = p.map(|a| ((a / CELL).floor() as isize + (SIDE / 2) as isize) as usize);
    x + y * SIDE + z * SLICE
}

fn shade(part: &mut Part) {
    // Keep two empty border cells for all samples, including interpolated
    // edge and face points. Unusual geometry simply keeps its source color.
    let limit = (SIDE / 2 - 3) as f32 * CELL;
    if part.vertices.iter().any(|v| v.position.iter().any(|a| !(a.abs() < limit))) { return; }

    let mut grid = vec![Cell::default(); SIDE * SLICE];
    let mut mark = |p: Point| {
        let cell = &mut grid[index(p)];
        for (sum, value) in cell.center.iter_mut().zip(p) { *sum += value; }
        cell.count += 1;
    };
    for v in &part.vertices { mark(v.position); }
    for tri in part.indices.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|i| part.vertices[tri[i] as usize].position);
        for (u, v) in [(a, b), (b, c), (c, a)] {
            mark(std::array::from_fn(|i| (u[i] + v[i]) * 0.5));
        }
        mark(std::array::from_fn(|i| (a[i] + b[i] + c[i]) / 3.));
    }
    for cell in grid.iter_mut().filter(|s| s.count > 1) {
        cell.center = cell.center.map(|x| x / cell.count as f32);
    }

    for v in &mut part.vertices {
        // Projectors, tail lamps and amber markers retain their light.
        if matches!(v.rgba, [255,255,255,_] | [255,48,48,_] | [253,128,11,_]) { continue; }
        let first = index(v.position) - 2 * (1 + SIDE + SLICE);
        let mut blocked = 0.;
        for z in 0..5 {
            for y in 0..5 {
                let start = first + z * SLICE + y * SIDE;
                for cell in &grid[start..start+5] {
                    if cell.count == 0 { continue; }
                    let [x, y, z] = std::array::from_fn(|i| cell.center[i] - v.position[i]);
                    let d2 = x*x + y*y + z*z;
                    if d2 >= REACH * REACH { continue; }
                    // Ignore the back hemisphere and the first 3 mm to
                    // avoid shading a flat panel against its own decals.
                    let facing = x*v.normal[0] + y*v.normal[1] + z*v.normal[2] - 0.003;
                    if facing > 0. {
                        let falloff = 1. - d2 / (REACH * REACH);
                        blocked += falloff * falloff * facing / d2.sqrt();
                    }
                }
            }
        }
        // The shader consumes this lane as ambient light, never opacity.
        v.rgba[3] = 255 - (65. * blocked / (blocked + 1.8)).round() as u8;
    }
}

pub(super) fn bake(asset: &mut Asset, bike: Bike) {
    if asset.mode != Mode::Manual || Status::new(bike, asset).front_in == 0 { return; }
    // Bake in separate rigid spaces. A turning fork must never leave its
    // straight-ahead shadow on the frame. Both spinning wheels stay original.
    for part in &mut asset.parts[..2] { shade(part); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emoto::Vertex;

    fn panel() -> Part {
        let mut vertices = Vec::new();
        for z in [0., 0.03] {
            for [x,y] in [[-0.02,-0.02], [0.02,-0.02], [0.,0.02]] {
                vertices.push(Vertex { position: [x,y,z], normal: [0.,0.,1.], rgba: [68,69,81,255] });
            }
        }
        vertices[1].rgba = [255; 4];
        Part { vertices, indices: vec![0,1,2,3,4,5] }
    }

    #[test]
    fn crevices_attenuate_ambient_only_and_keep_emitters_bright() {
        let mut part = panel();
        shade(&mut part);
        assert!((190..255).contains(&part.vertices[0].rgba[3]));
        assert_eq!(part.vertices[1].rgba, [255; 4]);
        assert_eq!(part.vertices[0].rgba[..3], [68,69,81]);
        assert!(part.vertices[3..].iter().all(|v| v.rgba[3] == 255));
        let mut far = panel();
        far.vertices[5].position[1] = 5.;
        shade(&mut far);
        assert!(far.vertices.iter().all(|v| v.rgba[3] == 255));
    }

    #[test]
    fn only_the_measured_manual_frame_and_fork_are_baked() {
        let mut a = super::super::tests::fixture(Bike::Ultra, Mode::Manual);
        a.parts = std::array::from_fn(|_| panel());
        bake(&mut a, Bike::Ultra);
        assert!(a.parts.iter().all(|p| p.vertices[0].rgba[3] == 255));
        a.rig.parts.front.pivot = [0., 0.3213, 0.69];
        a.rig.parts.rear.pivot = [0., 0.3273, -0.69];
        a.rig.parts.steering.pivot = [0., 0.94878, 0.3734105];
        bake(&mut a, Bike::Ultra);
        for (i, part) in a.parts.iter().enumerate() {
            assert_eq!(part.vertices[0].rgba[3] < 255, i < 2);
        }
    }
}
