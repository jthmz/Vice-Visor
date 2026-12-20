//! Parser for the bounded VVBK0001 interchange in Vice-Visor-EMoto/rig-lab.
//! No external references, scripts, URIs, importer DLLs or runtime model conversion.
use super::{Asset, Bike, Mode, Part, Vertex, pose};
use std::{fs::File, io::{ErrorKind, Read}, path::Path, sync::Arc};

#[path = "ambient.rs"]
mod ambient;
#[path = "body.rs"]
mod body;

const VERTICES: usize = 65_535;
const INDICES: usize = 144_000;
const CAP: usize = 256 + 28 * VERTICES + 2 * INDICES;
#[cfg(test)]
#[path = "pack_tests.rs"]
pub(super) mod tests;
const IDENTITY: [f32; 16] = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];

enum ReadIssue { Missing, TooLarge, Unreadable }

fn read(file: &Path, limit: usize) -> Result<Vec<u8>, ReadIssue> {
    let reader = File::open(file).map_err(|err| match err.kind() {
        ErrorKind::NotFound => ReadIssue::Missing,
        _ => ReadIssue::Unreadable,
    })?;
    let meta = reader.metadata().map_err(|_| ReadIssue::Unreadable)?;
    if !meta.is_file() { return Err(ReadIssue::Unreadable); }
    if meta.len() > limit as u64 { return Err(ReadIssue::TooLarge); }
    // Retain the bounded read in case the file grows after metadata().
    let mut data = Vec::new();
    reader.take(limit as u64 + 1).read_to_end(&mut data).map_err(|_| ReadIssue::Unreadable)?;
    if data.len() > limit { return Err(ReadIssue::TooLarge); }
    Ok(data)
}

pub(super) fn checked(dir: &Path, name: &str) -> Result<(Vec<u8>, String), &'static str> {
    let data = read(&dir.join(name), CAP).map_err(|issue| match issue {
        ReadIssue::Missing => "Model not installed",
        ReadIssue::TooLarge => "Model too large",
        ReadIssue::Unreadable => "Cannot read model",
    })?;
    let hash = read(&dir.join(format!("{name}.sha256")), 70).map_err(|issue| match issue {
        ReadIssue::Missing => "Missing checksum",
        ReadIssue::TooLarge => "Invalid checksum file",
        ReadIssue::Unreadable => "Cannot read checksum",
    })?;
    let hash = std::str::from_utf8(&hash).map_err(|_| "Invalid checksum file")?.trim();
    if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Invalid checksum file");
    }
    let sum = crate::dlss::nr::sha256(data.as_slice()).ok_or("Checksum unavailable")?;
    if !sum.eq_ignore_ascii_case(hash) {
        return Err("Checksum mismatch");
    }
    Ok((data, sum))
}

pub(super) fn load(dir: &Path, bike: Bike) -> Result<Arc<Asset>, &'static str> {
    let name = match bike {
        Bike::Light => "light-bee-x.vvbike",
        Bike::Ultra => "ultra-bee.vvbike",
        Bike::Volta => "volta-72.vvbike",
        Bike::Ember => "ember-mx.vvbike",
    };
    let (data, sum) = checked(dir, name)?;
    // A launcher upgrade can leave an older official pack on disk. Keep
    // custom conversions and lab comparisons intact. In Play a verified
    // stock v2 cannot silently mask the newer bike shipped in the runner.
    if superseded(bike, &sum, super::story_bikes()) {
        tracing::info!(?bike, "Using updated story model in place of the older stock pack");
        return bundled(bike);
    }
    let asset = prepare(&data, bike, &sum, std::env::var("VICE_VISOR_ULTRA_1380").as_deref() == Ok("1"))?;
    super::chain::preload(dir, bike, &sum, &data, &asset);
    Ok(asset)
}

fn superseded(bike: Bike, sum: &str, story: bool) -> bool {
    story && bike == Bike::Ember &&
        sum.eq_ignore_ascii_case("295b175f9b3da9de277d242ae8fa5639b1a815eefa86ee540a43448c62069a03")
}

// These bytes are part of the signed runner. There are no network fetches,
// writable extraction paths or file dependencies for standard story rides.
pub(super) fn bundled(bike: Bike) -> Result<Arc<Asset>, &'static str> {
    let (data, expected): (&[u8], &str) = match bike {
        Bike::Light => (include_bytes!("../../../../e-moto/models/light-bee-x.vvbike"),
            "3db5d3110c6539428a087db91551fe1a7ae29e0df8f16c6ba2a2e09c2e6d2072"),
        Bike::Ultra => (include_bytes!("../../../../e-moto/models/ultra-bee.vvbike"),
            "c83981cd0585c60d82f996261f4344d72a8a19671917d10985ae28ce46fad312"),
        Bike::Volta => (include_bytes!("../../../../e-moto/models/volta-72.vvbike"),
            "e694a2a3648555ad43d86dc7a96d465cda4b9d665c21cf550ce716ff9a4f6820"),
        Bike::Ember => (include_bytes!("../../../../e-moto/models/ember-mx.vvbike"),
            "6b62e870ec2e242dccd335c9bfbea3c2d6972f68675bdf9d1d37e3d351eaa4d3"),
    };
    let sum = crate::dlss::nr::sha256(data).ok_or("Checksum unavailable")?;
    if !sum.eq_ignore_ascii_case(expected) { return Err("Bundled model checksum mismatch"); }
    let model = prepare(data, bike, &sum, true)?;
    if model.mode != Mode::Manual { return Err("Bundled bike is not rideable"); }
    Ok(model)
}

fn prepare(data: &[u8], bike: Bike, sum: &str, full_size: bool) -> Result<Arc<Asset>, &'static str> {
    let mut asset = parse(data, bike).ok_or("Invalid bike or fit")?;
    // Only validated, opaque data reaches the in-memory fit and shading passes.
    // Keep the decoder and the authenticated file byte-for-byte faithful.
    // Only this complete manual rig was measured. A pack with similar
    // axle locations, a repaint or a missing flag keeps its normal fit.
    asset.ultra_1380 = bike == Bike::Ultra && asset.mode == Mode::Manual
        && sum.eq_ignore_ascii_case("c83981cd0585c60d82f996261f4344d72a8a19671917d10985ae28ce46fad312")
        && full_size;
    super::fitting::rider_contacts(&mut asset, bike);
    body::fit(&mut asset, bike);
    ambient::bake(&mut asset, bike);
    Ok(Arc::new(asset))
}

struct Cursor<'a>(&'a [u8]);
impl Cursor<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (bytes, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(*bytes)
    }
    fn count(&mut self) -> Option<usize> {
        Some(u32::from_le_bytes(self.take()?) as usize)
    }
    fn real(&mut self) -> Option<f32> {
        let n = f32::from_le_bytes(self.take()?);
        (n.is_finite() && n.abs() <= 5.).then_some(n)
    }
    fn vector(&mut self) -> Option<[f32; 3]> {
        Some([self.real()?, self.real()?, self.real()?])
    }
    fn normal(&mut self) -> Option<[f32; 3]> {
        let v = self.vector()?;
        ((super::dot(v,v) - 1.).abs() < 0.001).then_some(v)
    }
}

pub(super) fn parse(data: &[u8], bike: Bike) -> Option<Asset> {
    let mut c = Cursor(data);
    if data.len() > CAP || c.take::<8>()? != *b"VVBK0001" || c.count()? != data.len()
        || c.count()? != bike as usize || u64::from_le_bytes(c.take()?) != bike.model()
    {
        return None;
    }
    let (nv, ni) = (c.count()?, c.count()?);
    if !(12..=VERTICES).contains(&nv) || !(12..=INDICES).contains(&ni)
        || data.len() != 256 + nv * 28 + ni * 2
    {
        return None;
    }
    let donor = c.take::<32>()?;
    let source = c.take::<32>()?;
    if source == [0; 32] || donor == source {
        return None;
    }
    let mut fit = [0.; 16];
    for number in &mut fit {
        *number = c.real()?;
    }
    let steering_axis = c.normal()?;
    if steering_axis[1] <= 0. {
        return None;
    }
    let mode = match (c.count()?, donor == [0; 32], fit == IDENTITY) {
        (0, true, true) => Mode::Parked,
        (1, false, _) => Mode::Aligned,
        (2, true, true) => Mode::Manual,
        _ => return None,
    };
    let mut desc = [([0.; 3], 0, 0); 4];
    let (mut verts, mut indices) = (0, 0);
    for entry in &mut desc {
        let (v,n,i) = (c.vector()?, c.count()?, c.count()?);
        if n < 3 || n > nv - verts || i < 3 || i > ni - indices || i % 3 != 0 {
            return None;
        }
        *entry = (v,n,i);
        verts += n;
        indices += i;
    }
    if verts != nv || indices != ni || desc[0].0 != [0.; 3]
        || !(0.5..=2.5).contains(&(desc[2].0[2] - desc[3].0[2]))
        || (desc[2].0[0]-desc[3].0[0]).abs() > 0.002
    {
        return None;
    }
    let mount = |n: usize| pose::Part {
        pivot: desc[n].0,
        #[cfg(test)]
        grounded_offset: [0.; 3],
        radius: (n >= 2).then_some(desc[n].0[1]),
    };
    let rig = pose::Rig {
        schema: 1,
        steering_axis,
        parts: pose::Parts { frame: mount(0), steering: mount(1), front: mount(2), rear: mount(3) },
    };
    let basis = super::ORIGIN.calibrated(fit)?;
    if !(0.89..=1.11).contains(&basis.scale) || fit[10] <= 0. || fit[5] <= 0. {
        return None;
    }
    rig.advance(pose::Roll::default(), 0., 0., basis.scale)?;
    rig.pose(basis, 0., pose::Roll::default(), pose::ImportOrigin::Pivot)?;
    let mut parts = Vec::with_capacity(4);
    for (_,n,i) in desc {
        let mut vertices = Vec::with_capacity(n);
        for _ in 0..n {
            let v = Vertex { position: c.vector()?, normal: c.normal()?, rgba: c.take()? };
            if v.rgba[3] != 255 {
                return None;
            }
            vertices.push(v);
        }
        let mut indices = Vec::with_capacity(i);
        for _ in 0..i {
            let index = u16::from_le_bytes(c.take()?);
            if index as usize >= n {
                return None;
            }
            indices.push(index);
        }
        parts.push(Part { vertices, indices });
    }
    if !c.0.is_empty() {
        return None;
    }
    Some(Asset { parts: parts.try_into().ok()?, rig, fit, mode, ultra_1380: false })
}
