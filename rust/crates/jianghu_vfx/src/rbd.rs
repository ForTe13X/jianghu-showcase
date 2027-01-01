//! Disk boundary shared by both RBD players. The optional render feature adds Bevy integration.
//! One compact pivot row, then F delta rows. The rotation upload has F rows and no padding.
use super::{bounded, require, rgba8_png};
use glam::{Vec3, Vec4};
use image::RgbaImage;
use serde::Deserialize;
use std::{io, path::Path};

const FORMAT: &str = "JH_RBD_RGBA32F_LE_V1";
const DIRECTORY: &str = "models/rbd_vat";

#[cfg(feature = "render")]
pub mod render;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    HoudiniF32,
    Png8,
}

#[derive(Debug)]
pub struct Vat {
    pub glb_rel_path: String,
    pub source: Source,
    pub pieces: u32,
    pub frames: u32,
    /// Scale for TEXCOORD_1 in the rest mesh, distinct from the compact upload width.
    pub uv_width: u32,
    pub positions: Vec<u8>,
    pub rotations: Vec<u8>,
    pub min: Vec3,
    pub max: Vec3,
}

impl Vat {
    pub fn upload_bytes(&self) -> u64 {
        (self.positions.len() + self.rotations.len()) as u64
    }
}

/// Both players sample the 60 Hz clip by elapsed simulation ticks, holding the last frame.
pub fn playback(elapsed: u64, frames: u32) -> (f32, f32) {
    let last = frames.saturating_sub(1);
    let frame = elapsed.min(u64::from(last)) as f32;
    (frame, frame / last.max(1) as f32)
}

#[derive(Deserialize)]
struct Motion {
    format: String,
    rel_path: String,
    crc32: u32,
    glb_crc32: u32,
    piece_radii_m: Vec<f32>,
}

#[derive(Deserialize)]
struct Manifest {
    schema_version: u32,
    prop_id: String,
    glb_rel_path: String,
    texture_format: String,
    is_srgb: bool,
    fps: u32,
    piece_count: u32,
    frame_count: u32,
    tex_width: u32,
    tex_height: u32,
    pivot_row: u32,
    frame_row_start: u32,
    pivot_min: [f32; 3],
    pivot_max: [f32; 3],
    pos_min: [f32; 3],
    pos_max: [f32; 3],
    bounds_rest_min: [f32; 3],
    bounds_rest_max: [f32; 3],
    piece_pivots_xyz: Option<Vec<[f32; 3]>>,
    motion: Option<Motion>,
}

fn check_manifest(m: &Manifest, stem: &str) -> io::Result<()> {
    require(
        m.schema_version == 1
            && m.prop_id == stem
            && m.fps == 60
            && m.glb_rel_path == format!("{DIRECTORY}/{stem}_rbd_base.glb")
            && m.texture_format == "RGBA8_PNG_LINEAR"
            && !m.is_srgb,
        "unsupported RBD manifest, path or clock",
    )?;
    // Bound dimensions before arithmetic, decompression and allocation.
    require(
        (1..=64).contains(&m.tex_width)
            && (1..=128).contains(&m.tex_height)
            && (1..=m.tex_width).contains(&m.piece_count)
            && m.frame_row_start < m.tex_height
            && m.pivot_row < m.frame_row_start
            && (1..=m.tex_height - m.frame_row_start).contains(&m.frame_count)
            && m.piece_pivots_xyz
                .as_ref()
                .is_none_or(|p| p.len() == m.piece_count as usize),
        "inconsistent RBD dimensions",
    )?;
    for (lo, hi) in [
        (m.pivot_min, m.pivot_max),
        (m.pos_min, m.pos_max),
        (m.bounds_rest_min, m.bounds_rest_max),
    ] {
        require(
            lo.into_iter()
                .zip(hi)
                .all(|(a, b)| a >= -1024.0 && a <= b && b <= 1024.0),
            "invalid RBD coordinate range",
        )?;
    }
    Ok(())
}

/// The manifest selects the format. A damaged advertised float clip is an error, never
/// silently paired with another mesh or replaced with old quantized data.
pub fn load(assets: &Path, stem: &str) -> io::Result<Vat> {
    require(
        !stem.is_empty()
            && stem.len() <= 64
            && stem.bytes().all(|x| x.is_ascii_alphanumeric() || x == b'_'),
        "invalid RBD prop name",
    )?;
    let dir = assets.join(DIRECTORY);
    let raw = bounded(&dir.join(format!("{stem}_rbd_manifest.json")), 64 * 1024)?;
    let m: Manifest = serde_json::from_slice(&raw)?;
    check_manifest(&m, stem)?;
    let mesh = assets.join(&m.glb_rel_path);
    require(mesh.is_file(), "missing RBD mesh")?;
    let pieces = m.piece_count;
    let frames = m.frame_count;
    let pos_size = (pieces * (frames + 1) * 16) as usize;
    let rot_size = (pieces * frames * 16) as usize;
    let (positions, rotations, source) = if let Some(spec) = &m.motion {
        require(
            spec.format == FORMAT
                && spec.rel_path == format!("{DIRECTORY}/{stem}_rbd_motion.vat")
                && spec.piece_radii_m.len() == pieces as usize,
            "invalid RBD motion metadata",
        )?;
        let mut data = bounded(&assets.join(&spec.rel_path), pos_size + rot_size)?;
        check_pair(
            spec,
            &data,
            pos_size + rot_size,
            &bounded(&mesh, 16 * 1024 * 1024)?,
        )?;
        let rotations = data.split_off(pos_size);
        (data, rotations, Source::HoudiniF32)
    } else {
        let pos = read_png(&dir.join(format!("{stem}_rbd_pos.png")), &m)?;
        let rot = read_png(&dir.join(format!("{stem}_rbd_rot.png")), &m)?;
        let (positions, rotations) = decode_png(&m, &pos, &rot)?;
        (positions, rotations, Source::Png8)
    };
    let (min, max) = validate_and_bound(&m, &positions, &rotations)?;
    Ok(Vat {
        glb_rel_path: m.glb_rel_path,
        source,
        pieces,
        frames,
        uv_width: m.tex_width,
        positions,
        rotations,
        min,
        max,
    })
}

fn check_pair(spec: &Motion, data: &[u8], size: usize, glb: &[u8]) -> io::Result<()> {
    require(
        data.len() == size && crc32fast::hash(data) == spec.crc32,
        "stale or damaged RBD motion",
    )?;
    require(
        crc32fast::hash(glb) == spec.glb_crc32,
        "RBD mesh differs from motion bake",
    )
}

fn read_png(path: &Path, m: &Manifest) -> io::Result<RgbaImage> {
    rgba8_png(bounded(path, 256 * 1024)?, m.tex_width, m.tex_height)
}

fn decode_png(m: &Manifest, pos: &RgbaImage, rot: &RgbaImage) -> io::Result<(Vec<u8>, Vec<u8>)> {
    fn write(bytes: &mut Vec<u8>, v: Vec4) {
        for x in v.to_array() {
            bytes.extend_from_slice(&x.to_le_bytes())
        }
    }
    fn expand(c: [u8; 4], lo: [f32; 3], hi: [f32; 3]) -> Vec3 {
        let min = Vec3::from_array(lo);
        min + (Vec3::from_array(hi) - min) * (Vec4::from_array(c.map(f32::from)).truncate() / 255.0)
    }
    let mut positions = Vec::with_capacity((m.piece_count * (m.frame_count + 1) * 16) as usize);
    let mut rotations = Vec::with_capacity((m.piece_count * m.frame_count * 16) as usize);
    for i in 0..m.piece_count {
        let pivot = match &m.piece_pivots_xyz {
            Some(p) => Vec3::from_array(p[i as usize]),
            None => expand(pos.get_pixel(i, m.pivot_row).0, m.pivot_min, m.pivot_max),
        };
        write(&mut positions, pivot.extend(1.0));
    }
    for f in 0..m.frame_count {
        // Both *disk* images start on the same row. Neither compact upload keeps the padding.
        let y = m.frame_row_start + f;
        for i in 0..m.piece_count {
            let (delta, rotation) = if f == 0 {
                (Vec3::ZERO, Vec4::W)
            } else {
                let q = Vec4::from_array(rot.get_pixel(i, y).0.map(f32::from)) / 255.0 * 2.0
                    - Vec4::ONE;
                require(
                    (q.length_squared() - 1.0).abs() < 0.02,
                    "invalid RBD PNG rotation",
                )?;
                (
                    expand(pos.get_pixel(i, y).0, m.pos_min, m.pos_max),
                    q.normalize(),
                )
            };
            write(&mut positions, delta.extend(1.0));
            write(&mut rotations, rotation);
        }
    }
    Ok((positions, rotations))
}

fn pixel(bytes: &[u8]) -> Vec4 {
    let words = bytes.as_chunks::<4>().0;
    Vec4::from_array(std::array::from_fn(|i| f32::from_le_bytes(words[i])))
}

/// A sphere around each pivot covers every intermediate rotation. Its center follows
/// a line segment between samples, so the two endpoint boxes bound that whole interval.
fn validate_and_bound(m: &Manifest, pos: &[u8], rot: &[u8]) -> io::Result<(Vec3, Vec3)> {
    let count = m.piece_count as usize;
    require(
        rot.len() == count * m.frame_count as usize * 16 && pos.len() == rot.len() + count * 16,
        "RBD upload does not match dimensions",
    )?;
    let (pivots, deltas) = pos.split_at(count * 16);
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = -min;
    for (i, p) in pivots.chunks_exact(16).enumerate() {
        let v = pixel(p);
        let pivot = v.truncate();
        require(
            v.is_finite()
                && v.w == 1.0
                && pivot
                    .cmpge(Vec3::from_array(m.pivot_min) - Vec3::splat(0.0001))
                    .all()
                && pivot
                    .cmple(Vec3::from_array(m.pivot_max) + Vec3::splat(0.0001))
                    .all(),
            "invalid RBD pivot",
        )?;
        if let Some(p) = &m.piece_pivots_xyz {
            require(
                pivot.abs_diff_eq(Vec3::from_array(p[i]), 0.00001),
                "RBD pivot differs from manifest",
            )?;
        }
        let radius = if let Some(spec) = &m.motion {
            let r = spec.piece_radii_m[i];
            require(
                r.is_finite() && r > 0.0 && r <= 1024.0,
                "invalid RBD piece radius",
            )?;
            r
        } else {
            // Earlier PNG manifests only have a rest box for the complete mesh.
            let lo = Vec3::from_array(m.bounds_rest_min);
            let hi = Vec3::from_array(m.bounds_rest_max);
            (pivot - lo).abs().max((pivot - hi).abs()).length()
        };
        let extent = Vec3::splat(radius + 0.001);
        for f in 0..m.frame_count as usize {
            let offset = (f * count + i) * 16;
            let d = pixel(&deltas[offset..offset + 16]);
            let q = pixel(&rot[offset..offset + 16]);
            require(
                d.is_finite()
                    && d.w == 1.0
                    && d.abs().max_element() <= 1024.0
                    && (q.length_squared() - 1.0).abs() < 1e-4,
                "invalid RBD transform",
            )?;
            require(
                f != 0 || (d == Vec4::W && q == Vec4::W),
                "non-identity RBD rest pose",
            )?;
            let center = pivot + d.truncate();
            min = min.min(center - extent);
            max = max.max(center + extent);
        }
    }
    Ok((min, max))
}

#[cfg(test)]
mod tests;
