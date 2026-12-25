//! High-fidelity procedural geometry builders for M4:
//! - True tangent-bearing shared primitives and uniform world-scale tiled walls.
//! - Concave *Yingzao Fashi* (*juzhe* 举折) sweeping hip roofs with upturned flying eaves
//!   (*feiyan* 飞檐), integral curved diagonal hip ridges, main ridge finials, and rafter tails.
//! - Concave 8-sided pagoda pavilion roofs (*八角亭*).
//! - Shared, cutout leaf sprays on shaped riverbank forks and hillside crowns.
//! - Crossed skyward-normal `prairie-understory` botanical groundcover tuft cards.
//! - Gently curving outer spline canal S-bend ribbons + distant Northern Song ink-wash karst peaks.
//! - Deterministic PBR weathering decal scatter (gutter dirt, fallen leaves, moss, damp, puddles).

mod river;

use crate::textures::{ProceduralTextures, SongWaterMaterial};
use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use jianghu_world::{PropKind, SettlementScene, TreeKind};
use std::f32::consts::{PI, TAU};

#[inline]
fn m(mm: i32) -> f32 {
    mm as f32 * 0.001
}

#[inline]
pub fn with_tangents(mut mesh: Mesh) -> Mesh {
    let _ = mesh.generate_tangents();
    mesh
}

#[inline]
fn hash_u32(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x & 0x00FF_FFFF) as f32 / 16_777_215.0
}

#[inline]
fn hash_pair(a: i32, b: i32, salt: u32) -> f32 {
    let h = (a as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((b as u32).wrapping_mul(668_265_263))
        .wrapping_add(salt.wrapping_mul(1_442_695_041));
    hash_u32(h)
}

#[inline]
fn hash_range(seed: &mut u32, lo: f32, hi: f32) -> f32 {
    *seed = seed.wrapping_add(0x9e37_79b9);
    lo + hash_u32(*seed) * (hi - lo)
}

/// Box mesh with true world-scale tiling UVs (no stretched stucco/stone on long walls) + tangents.
pub fn tiled_box_mesh(sx: f32, sy: f32, sz: f32, tile_m: f32) -> Mesh {
    let hx = sx * 0.5;
    let hy = sy * 0.5;
    let hz = sz * 0.5;
    let ux = (sx / tile_m).max(0.25);
    let uy = (sy / tile_m).max(0.25);
    let uz = (sz / tile_m).max(0.25);

    type BoxFaceSpec = ([[f32; 3]; 4], [f32; 3], [[f32; 2]; 4]);
    let faces: [BoxFaceSpec; 6] = [
        // +Z front
        (
            [[-hx, -hy, hz], [hx, -hy, hz], [hx, hy, hz], [-hx, hy, hz]],
            [0.0, 0.0, 1.0],
            [[0.0, uy], [ux, uy], [ux, 0.0], [0.0, 0.0]],
        ),
        // -Z back
        (
            [
                [hx, -hy, -hz],
                [-hx, -hy, -hz],
                [-hx, hy, -hz],
                [hx, hy, -hz],
            ],
            [0.0, 0.0, -1.0],
            [[0.0, uy], [ux, uy], [ux, 0.0], [0.0, 0.0]],
        ),
        // +X right
        (
            [[hx, -hy, hz], [hx, -hy, -hz], [hx, hy, -hz], [hx, hy, hz]],
            [1.0, 0.0, 0.0],
            [[0.0, uy], [uz, uy], [uz, 0.0], [0.0, 0.0]],
        ),
        // -X left
        (
            [
                [-hx, -hy, -hz],
                [-hx, -hy, hz],
                [-hx, hy, hz],
                [-hx, hy, -hz],
            ],
            [-1.0, 0.0, 0.0],
            [[0.0, uy], [uz, uy], [uz, 0.0], [0.0, 0.0]],
        ),
        // +Y top
        (
            [[-hx, hy, hz], [hx, hy, hz], [hx, hy, -hz], [-hx, hy, -hz]],
            [0.0, 1.0, 0.0],
            [[0.0, uz], [ux, uz], [ux, 0.0], [0.0, 0.0]],
        ),
        // -Y bottom
        (
            [
                [-hx, -hy, -hz],
                [hx, -hy, -hz],
                [hx, -hy, hz],
                [-hx, -hy, hz],
            ],
            [0.0, -1.0, 0.0],
            [[0.0, uz], [ux, uz], [ux, 0.0], [0.0, 0.0]],
        ),
    ];

    let mut pos = Vec::with_capacity(24);
    let mut norm = Vec::with_capacity(24);
    let mut uv = Vec::with_capacity(24);
    let mut idx = Vec::with_capacity(36);
    for (fi, (pts, n, uvs)) in faces.iter().enumerate() {
        let base = (fi * 4) as u32;
        pos.extend_from_slice(pts);
        norm.extend_from_slice(&[*n; 4]);
        uv.extend_from_slice(uvs);
        idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_indices(Indices::U32(idx));
    with_tangents(mesh)
}

#[inline]
fn song_roof_ring_point(
    width: f32,
    depth: f32,
    height: f32,
    with_ridge: bool,
    face: usize,
    u: f32,
    v: f32,
) -> Vec3 {
    let (top_rx, top_rz) = if with_ridge {
        if width >= depth {
            (
                ((width - depth) * 0.5 + width * 0.14).min(width * 0.44),
                0.08,
            )
        } else {
            (
                0.08,
                ((depth - width) * 0.5 + depth * 0.14).min(depth * 0.44),
            )
        }
    } else {
        (width * 0.34, depth * 0.34)
    };
    let hx = (width * 0.5) + (top_rx - width * 0.5) * u;
    let hz = (depth * 0.5) + (top_rz - depth * 0.5) * u;
    let corners = [
        Vec2::new(-hx, hz),
        Vec2::new(hx, hz),
        Vec2::new(hx, -hz),
        Vec2::new(-hx, -hz),
    ];
    let p_xz = corners[face].lerp(corners[(face + 1) % 4], v);
    let sv = v * 2.0 - 1.0;
    // Northern Song *Yingzao Fashi* concave *juzhe* sag + crisp corner flying-eave kick (*feiyan*)
    let y_slope = height * (0.30 * u + 0.70 * u * u);
    let corner_w = sv.abs().powf(2.6) * (1.0 - u).powf(2.0);
    let lift_scale = (height / 1.75).clamp(0.62, 1.38);
    let y_lift = corner_w * 0.50 * lift_scale;
    let flare = 1.0 + corner_w * 0.105;
    Vec3::new(p_xz.x * flare, y_slope + y_lift, p_xz.y * flare)
}

#[allow(clippy::too_many_arguments)]
fn push_quad_normal(
    pos: &mut Vec<[f32; 3]>,
    norm: &mut Vec<[f32; 3]>,
    uv: &mut Vec<[f32; 2]>,
    idx: &mut Vec<u32>,
    p0: Vec3,
    p1: Vec3,
    p2: Vec3,
    p3: Vec3,
    u_span: f32,
    v_span: f32,
) {
    let n = (p1 - p0).cross(p2 - p0).normalize_or_zero();
    let base = pos.len() as u32;
    pos.extend_from_slice(&[p0.into(), p1.into(), p2.into(), p3.into()]);
    norm.extend_from_slice(&[n.into(); 4]);
    uv.extend_from_slice(&[[0.0, 0.0], [u_span, 0.0], [u_span, v_span], [0.0, v_span]]);
    idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

mod tiles;
pub use tiles::build_curved_song_roof_mesh;

/// Companion sweeping curved diagonal hip ridges (*chuiji* 垂脊) hugging the exact *juzhe* corner seam.
pub fn build_song_hip_ridges_mesh(width: f32, depth: f32, height: f32, with_ridge: bool) -> Mesh {
    let steps = 8usize;
    let hw = 0.13f32;
    let hh = 0.14f32;
    let mut pos = Vec::new();
    let mut norm = Vec::new();
    let mut uv = Vec::new();
    let mut idx = Vec::new();

    for face in 0..4 {
        let mut pts = Vec::with_capacity(steps + 1);
        for r in 0..=steps {
            let u = r as f32 / steps as f32;
            pts.push(song_roof_ring_point(
                width, depth, height, with_ridge, face, u, 0.0,
            ));
        }
        for i in 0..steps {
            let a = pts[i] + Vec3::Y * 0.04;
            let b = pts[i + 1] + Vec3::Y * 0.04;
            let dir = (b - a).normalize_or_zero();
            let side = Vec3::Y.cross(dir).normalize_or_zero() * hw;
            let up = dir.cross(side.normalize_or_zero()).normalize_or_zero() * hh;
            let a_l = a - side;
            let a_r = a + side;
            let b_l = b - side;
            let b_r = b + side;
            // Left bevel, right bevel, and top cap
            push_quad_normal(
                &mut pos,
                &mut norm,
                &mut uv,
                &mut idx,
                a_l,
                b_l,
                b_l + up,
                a_l + up,
                0.5,
                0.25,
            );
            push_quad_normal(
                &mut pos,
                &mut norm,
                &mut uv,
                &mut idx,
                b_r,
                a_r,
                a_r + up,
                b_r + up,
                0.5,
                0.25,
            );
            push_quad_normal(
                &mut pos,
                &mut norm,
                &mut uv,
                &mut idx,
                a_l + up,
                b_l + up,
                b_r + up,
                a_r + up,
                0.5,
                0.35,
            );
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_indices(Indices::U32(idx));
    with_tangents(mesh)
}

/// Spawns a complete concave *Yingzao Fashi* tiled hip roof with soffit fascia, curved hip ridges,
/// exposed perimeter under-eave rafter tails (*chuanzi*), main ridge beam, and twin *chiwen* finials.
#[allow(clippy::too_many_arguments)]
pub fn spawn_curved_song_roof<M: Material>(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    cube_m: &Handle<Mesh>,
    roof_mat: Handle<M>,
    trim_mat: Handle<StandardMaterial>,
    dark_timber_mat: Handle<StandardMaterial>,
    ridge_mat: Handle<StandardMaterial>,
    finial_mat: Handle<StandardMaterial>,
    width: f32,
    depth: f32,
    base_y: f32,
    height: f32,
    with_ridge: bool,
) {
    // Bracket frieze & dark timber cornice collar beneath the overhanging eaves
    parent.spawn((
        Mesh3d(cube_m.clone()),
        MeshMaterial3d(trim_mat),
        Transform::from_xyz(0.0, base_y - 0.04, 0.0).with_scale(Vec3::new(
            width - 1.15,
            0.24,
            depth - 1.15,
        )),
    ));
    // One timber mesh per roof, turned to the real drip edge on every side.
    parent.spawn((
        Mesh3d(meshes.add(tiles::rafter_mesh(width, depth, height, with_ridge))),
        MeshMaterial3d(dark_timber_mat),
        Transform::from_xyz(0., base_y + 0.10, 0.),
    ));
    let roof_mesh = meshes.add(build_curved_song_roof_mesh(
        width, depth, height, with_ridge,
    ));
    let hip_mesh = meshes.add(build_song_hip_ridges_mesh(width, depth, height, with_ridge));
    parent.spawn((
        Mesh3d(roof_mesh),
        MeshMaterial3d(roof_mat),
        Transform::from_xyz(0.0, base_y + 0.10, 0.0),
    ));
    parent.spawn((
        Mesh3d(hip_mesh),
        MeshMaterial3d(ridge_mat.clone()),
        Transform::from_xyz(0.0, base_y + 0.10, 0.0),
    ));
    if with_ridge {
        let along_x = width >= depth;
        let ridge_len = if along_x {
            ((width - depth) + width * 0.28).min(width * 0.88)
        } else {
            ((depth - width) + depth * 0.28).min(depth * 0.88)
        };
        let ry = base_y + height + 0.20;
        let (sx, sz) = if along_x {
            (ridge_len + 0.24, 0.26)
        } else {
            (0.26, ridge_len + 0.24)
        };
        parent.spawn((
            Mesh3d(cube_m.clone()),
            MeshMaterial3d(ridge_mat.clone()),
            Transform::from_xyz(0.0, ry, 0.0).with_scale(Vec3::new(sx, 0.26, sz)),
        ));
        for end in [-1.0f32, 1.0] {
            let off = end * (ridge_len * 0.5 + 0.08);
            let (fx, fz, rot) = if along_x {
                (off, 0.0, Quat::from_rotation_z(-end * 0.24))
            } else {
                (0.0, off, Quat::from_rotation_x(end * 0.24))
            };
            parent.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(finial_mat.clone()),
                Transform::from_xyz(fx, ry + 0.22, fz)
                    .with_rotation(rot)
                    .with_scale(Vec3::new(0.24, 0.50, 0.28)),
            ));
        }
    }
}

/// Concave sweeping octagonal pagoda pavilion roof (*八角攒尖顶*) with upturned eaves + tangents.
pub fn build_curved_oct_roof_mesh() -> Mesh {
    let sides = 8usize;
    let rings = 8usize;
    let segs = 4usize;
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    for side in 0..sides {
        let a0 = (side as f32 / sides as f32) * TAU;
        let a1 = ((side + 1) as f32 / sides as f32) * TAU;
        // Reverse angle step so ds × du faces outward (+Y and radially outward)
        let d0 = Vec2::new(a1.cos(), a1.sin());
        let d1 = Vec2::new(a0.cos(), a0.sin());
        let base = positions.len();
        let stride = segs + 1;
        let mut grid = Vec::with_capacity((rings + 1) * stride);
        for r in 0..=rings {
            let u = r as f32 / rings as f32;
            let rad = 1.0 - u * 0.96;
            for s in 0..=segs {
                let v = s as f32 / segs as f32;
                let sv = v * 2.0 - 1.0;
                let corner_w = sv.abs().powf(2.4) * (1.0 - u).powf(2.1);
                let xz = d0.lerp(d1, v) * rad * (1.0 + corner_w * 0.14);
                let y = (0.26 * u + 0.74 * u * u) + corner_w * 0.26;
                let pt = Vec3::new(xz.x, y, xz.y);
                grid.push(pt);
                positions.push(pt.into());
                uvs.push([(v - 0.5) * rad * 3.0, u * 3.2]);
            }
        }
        for r in 0..=rings {
            for s in 0..=segs {
                let pl = grid[r * stride + s.saturating_sub(1)];
                let pr = grid[r * stride + (s + 1).min(segs)];
                let pd = grid[r.saturating_sub(1) * stride + s];
                let pu = grid[(r + 1).min(rings) * stride + s];
                let n = (pr - pl).cross(pu - pd).normalize_or_zero();
                normals.push(if n.length_squared() < 0.01 {
                    [0.0, 1.0, 0.0]
                } else {
                    n.into()
                });
            }
        }
        for r in 0..rings {
            for s in 0..segs {
                let i00 = (base + r * stride + s) as u32;
                let i10 = i00 + 1;
                let i01 = (base + (r + 1) * stride + s) as u32;
                let i11 = i01 + 1;
                indices.extend_from_slice(&[i00, i10, i11, i00, i11, i01]);
            }
        }
        // Subtle solid underside rim
        for s in 0..segs {
            let e0 = grid[s];
            let e1 = grid[s + 1];
            push_quad_normal(
                &mut positions,
                &mut normals,
                &mut uvs,
                &mut indices,
                e0 - Vec3::Y * 0.07,
                e1 - Vec3::Y * 0.07,
                e1,
                e0,
                0.5,
                0.2,
            );
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    with_tangents(mesh)
}

fn append_tapered_limb(
    pos: &mut Vec<[f32; 3]>,
    norm: &mut Vec<[f32; 3]>,
    uv: &mut Vec<[f32; 2]>,
    col: &mut Vec<[f32; 4]>,
    idx: &mut Vec<u32>,
    pts: &[(Vec3, f32)],
    sides: usize,
) {
    let base = pos.len() as u32;
    let stride = (sides + 1) as u32;
    let mut dist = 0.0f32;
    for (ri, &(center, rad)) in pts.iter().enumerate() {
        if ri > 0 {
            dist += (center - pts[ri - 1].0).length();
        }
        let tangent = if ri == 0 {
            (pts[1].0 - pts[0].0).normalize_or_zero()
        } else if ri + 1 == pts.len() {
            (pts[ri].0 - pts[ri - 1].0).normalize_or_zero()
        } else {
            (pts[ri + 1].0 - pts[ri - 1].0).normalize_or_zero()
        };
        let ref_up = if tangent.y.abs() > 0.92 {
            Vec3::X
        } else {
            Vec3::Y
        };
        let right = ref_up.cross(tangent).normalize_or_zero();
        let fwd = tangent.cross(right).normalize_or_zero();
        let ao = (0.56 + (center.y / 3.4).clamp(0.0, 1.0) * 0.44).min(1.0);
        for s in 0..=sides {
            let frac = s as f32 / sides as f32;
            let a = frac * TAU;
            // Outward CCW cylindrical normal along +tangent
            let n = (right * a.cos() + fwd * a.sin()).normalize_or_zero();
            let p = center + n * rad;
            pos.push(p.into());
            norm.push(n.into());
            uv.push([frac * 1.8, dist * 0.85]);
            col.push([ao, ao * 0.98, ao * 0.95, 1.0]);
        }
    }
    for ri in 0..(pts.len().saturating_sub(1)) as u32 {
        for s in 0..sides as u32 {
            let i00 = base + ri * stride + s;
            let i10 = i00 + 1;
            let i01 = i00 + stride;
            let i11 = i01 + 1;
            idx.extend_from_slice(&[i00, i10, i11, i00, i11, i01]);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn append_arched_spray_card(
    pos: &mut Vec<[f32; 3]>,
    norm: &mut Vec<[f32; 3]>,
    uv: &mut Vec<[f32; 2]>,
    col: &mut Vec<[f32; 4]>,
    idx: &mut Vec<u32>,
    center: Vec3,
    rot: Quat,
    width: f32,
    height: f32,
    arch: f32,
    crown_center: Vec3,
    crown_radii: Vec3,
    tint_jitter: [f32; 3],
    sky_bias: f32,
) {
    // 3x2 softly cambered bough card (6 verts, 4 tris) so silhouettes stay organic from every angle
    let base = pos.len() as u32;
    let us = [-0.5f32, 0.0, 0.5];
    let vs = [-0.5f32, 0.5];
    for (vi, &v) in vs.iter().enumerate() {
        for (ui, &u) in us.iter().enumerate() {
            let bend = -(u * u * 4.0) * arch - (v * v * 2.0) * arch * 0.45;
            let local = Vec3::new(u * width, bend, v * height);
            let wp = center + rot * local;
            let rel = (wp - crown_center) / crown_radii;
            let dist = rel.length();
            let sph = rel.normalize_or_zero();
            let n = sph.lerp(Vec3::Y, sky_bias).normalize_or_zero();
            let ao = (0.44 + dist.clamp(0.0, 1.25) * 0.56).clamp(0.42, 1.14);
            let sun_lift = (0.86 + n.y.max(-0.4) * 0.24).clamp(0.72, 1.16);
            pos.push(wp.into());
            norm.push(n.into());
            uv.push([ui as f32 * 0.5, vi as f32]);
            col.push([
                ao * sun_lift * tint_jitter[0],
                ao * sun_lift * tint_jitter[1],
                ao * sun_lift * tint_jitter[2],
                1.0,
            ]);
        }
    }
    for c in 0..2u32 {
        let i00 = base + c;
        let i10 = base + c + 1;
        let i01 = base + 3 + c;
        let i11 = base + 3 + c + 1;
        idx.extend_from_slice(&[i00, i01, i11, i00, i11, i10]);
    }
}

/// Number of deterministic silhouette variations generated per `TreeKind` (`Wave-12 M120`).
pub const TREE_SILHOUETTE_VARIANTS: usize = 3;

/// Builds a shared GPU-instanced `(trunk_mesh, canopy_mesh)` pair for one Northern Song tree species
/// (variant `0` canonical silhouette).
pub fn build_botanical_tree_meshes(kind: TreeKind) -> (Mesh, Mesh) {
    build_botanical_tree_meshes_variant(kind, 0)
}

/// Wave-12 (`M120`): Builds a deterministic silhouette variant (`0..3`) for a Northern Song tree
/// species so forests break up cloned silhouettes while sharing GPU-instanced mesh pools.
pub fn build_botanical_tree_meshes_variant(kind: TreeKind, variant: u8) -> (Mesh, Mesh) {
    let v = variant % TREE_SILHOUETTE_VARIANTS as u8;
    let v_salt = (v as u32).wrapping_mul(0x9E37_79B9);
    let mut seed = match kind {
        TreeKind::Willow | TreeKind::Ginkgo => v_salt,
        TreeKind::Maple => 0x202 ^ v_salt,
        TreeKind::Birch => 0x404 ^ v_salt,
        TreeKind::Pine => 0x505 ^ v_salt,
        TreeKind::HuYangPoplar => 0x606 ^ v_salt,
        TreeKind::CliffCypress => 0x707 ^ v_salt,
        TreeKind::PeachBlossom => 0x808 ^ v_salt,
    };
    let v_yaw_off = match v {
        0 => 0.0f32,
        1 => 0.64,
        _ => -0.78,
    };
    let v_h_scale = match v {
        0 => 1.0f32,
        1 => 0.94,
        _ => 1.07,
    };
    let v_r_scale = match v {
        0 => 1.0f32,
        1 => 1.08,
        _ => 0.93,
    };
    let v_lean = match v {
        0 => Vec3::ZERO,
        1 => Vec3::new(0.18, 0.0, -0.14),
        _ => Vec3::new(-0.16, 0.0, 0.19),
    };
    let mut tp = Vec::new();
    let mut tn = Vec::new();
    let mut tu = Vec::new();
    let mut tc = Vec::new();
    let mut ti = Vec::new();

    let mut cp = Vec::new();
    let mut cn = Vec::new();
    let mut cu = Vec::new();
    let mut cc = Vec::new();
    let mut ci = Vec::new();

    match kind {
        TreeKind::Willow | TreeKind::Ginkgo => {
            let v_rot = Quat::from_rotation_y(v_yaw_off);
            let vary_pt = |p: Vec3| -> Vec3 {
                if v == 0 {
                    return p;
                }
                let t = (p.y / 4.0).clamp(0.0, 1.25);
                let mut q = v_rot * Vec3::new(p.x * v_r_scale, p.y * v_h_scale, p.z * v_r_scale);
                if v == 1 {
                    q.x = -q.x;
                }
                q + v_lean * t
            };
            river::grow(
                kind == TreeKind::Willow,
                |path, sides| {
                    if v == 0 {
                        append_tapered_limb(
                            &mut tp, &mut tn, &mut tu, &mut tc, &mut ti, path, sides,
                        );
                    } else {
                        let varied: Vec<(Vec3, f32)> =
                            path.iter().map(|&(p, r)| (vary_pt(p), r)).collect();
                        append_tapered_limb(
                            &mut tp, &mut tn, &mut tu, &mut tc, &mut ti, &varied, sides,
                        );
                    }
                },
                |s| {
                    let centre = vary_pt(s.centre);
                    let focus = vary_pt(s.focus);
                    let rot = if v == 0 {
                        s.rotation
                    } else {
                        v_rot * s.rotation
                    };
                    let size = if v == 0 {
                        s.size
                    } else {
                        Vec2::new(s.size.x * v_r_scale, s.size.y * (0.96 + 0.06 * v as f32))
                    };
                    append_arched_spray_card(
                        &mut cp, &mut cn, &mut cu, &mut cc, &mut ci, centre, rot, size.x, size.y,
                        s.bend, focus, s.radii, s.pigment, 0.39,
                    )
                },
            );
        }
        TreeKind::Pine | TreeKind::CliffCypress => {
            append_tapered_limb(
                &mut tp,
                &mut tn,
                &mut tu,
                &mut tc,
                &mut ti,
                &[
                    (Vec3::new(0.0, -0.08, 0.0), 0.34),
                    (
                        Vec3::new(-0.04, 1.1 * v_h_scale, 0.04) + v_lean * 0.25,
                        0.24,
                    ),
                    (
                        Vec3::new(0.08, 2.4 * v_h_scale, -0.04) + v_lean * 0.55,
                        0.18,
                    ),
                    (
                        Vec3::new(0.02, 3.85 * v_h_scale, 0.02) + v_lean * 0.85,
                        0.12,
                    ),
                    (Vec3::new(-0.02, 5.25 * v_h_scale, 0.0) + v_lean, 0.055),
                ],
                8,
            );
            let tiers = [
                (2.38f32 * v_h_scale, 1.72f32 * v_r_scale, 16usize, 2.05f32),
                (3.38 * v_h_scale, 1.42 * v_r_scale, 15, 1.88),
                (4.36 * v_h_scale, 1.04 * v_r_scale, 13, 1.66),
                (5.22 * v_h_scale, 0.56 * v_r_scale, 10, 1.44),
            ];
            let cc_pt = Vec3::new(0.0, 3.65 * v_h_scale, 0.0) + v_lean * 0.75;
            let cc_rad = Vec3::new(2.25 * v_r_scale, 2.15 * v_h_scale, 2.25 * v_r_scale);
            for (ti_idx, &(ty, ring_r, count, card_sz)) in tiers.iter().enumerate() {
                let tier_off = v_lean * (ty / 5.2).clamp(0.0, 1.1);
                for b in 0..4 {
                    let a = (b as f32 / 4.0) * TAU + ti_idx as f32 * 0.78 + v_yaw_off;
                    let dir = Vec3::new(a.cos(), 0.0, a.sin());
                    append_tapered_limb(
                        &mut tp,
                        &mut tn,
                        &mut tu,
                        &mut tc,
                        &mut ti,
                        &[
                            (
                                Vec3::new(0.0, ty - 0.14, 0.0) + tier_off,
                                0.085 - ti_idx as f32 * 0.014,
                            ),
                            (
                                dir * ring_r * 0.92 + Vec3::Y * (ty + 0.06) + tier_off,
                                0.028,
                            ),
                        ],
                        5,
                    );
                }
                for k in 0..count {
                    let a = (k as f32 / count as f32) * TAU
                        + ti_idx as f32 * 0.61
                        + v_yaw_off
                        + hash_range(&mut seed, -0.14, 0.14);
                    let r = ring_r * hash_range(&mut seed, 0.34, 1.02);
                    let pos = Vec3::new(
                        a.cos() * r,
                        ty + hash_range(&mut seed, -0.20, 0.22),
                        a.sin() * r,
                    ) + tier_off;
                    let rot = Quat::from_rotation_y(-a + hash_range(&mut seed, -0.4, 0.4))
                        * Quat::from_rotation_z(hash_range(&mut seed, -0.26, 0.14))
                        * Quat::from_rotation_x(hash_range(&mut seed, -0.22, 0.22));
                    let sz = card_sz * hash_range(&mut seed, 0.88, 1.16);
                    let g = hash_range(&mut seed, 0.88, 1.12);
                    append_arched_spray_card(
                        &mut cp,
                        &mut cn,
                        &mut cu,
                        &mut cc,
                        &mut ci,
                        pos,
                        rot,
                        sz,
                        sz * 0.92,
                        0.22,
                        cc_pt,
                        cc_rad,
                        [g * 0.92, g * 1.03, g * 0.94],
                        0.46,
                    );
                }
            }
        }
        TreeKind::Birch => {
            // Graceful twin slender peeling white silver-birch trunks
            let b_rot = Quat::from_rotation_y(v_yaw_off);
            for &(ox, oz, lean_x, lean_z, r0, top_y) in &[
                (
                    -0.14f32,
                    -0.06f32,
                    -0.34f32 * v_r_scale,
                    -0.18f32 * v_r_scale,
                    0.16f32,
                    4.65f32 * v_h_scale,
                ),
                (
                    0.16,
                    0.08,
                    0.38 * v_r_scale,
                    0.22 * v_r_scale,
                    0.13,
                    4.20 * v_h_scale,
                ),
            ] {
                let p0 = b_rot * Vec3::new(ox, -0.06, oz);
                let p1 = b_rot * Vec3::new(ox + lean_x * 0.35, top_y * 0.34, oz + lean_z * 0.35);
                let p2 = b_rot * Vec3::new(ox + lean_x * 0.72, top_y * 0.68, oz + lean_z * 0.72);
                let p3 = b_rot * Vec3::new(ox + lean_x, top_y, oz + lean_z);
                append_tapered_limb(
                    &mut tp,
                    &mut tn,
                    &mut tu,
                    &mut tc,
                    &mut ti,
                    &[(p0, r0 * 1.3), (p1, r0), (p2, r0 * 0.68), (p3, 0.036)],
                    7,
                );
            }
            let cc_pt = Vec3::new(0.0, 4.10 * v_h_scale, 0.0) + v_lean * 0.5;
            let cc_rad = Vec3::new(1.88 * v_r_scale, 1.52 * v_h_scale, 1.88 * v_r_scale);
            for i in 0..52 {
                let golden = i as f32 * 2.399_963 + v_yaw_off;
                let u = (i as f32 + 0.5) / 52.0;
                let theta = (1.0 - 2.0 * u).acos();
                let rad = hash_range(&mut seed, 0.42, 1.04);
                let pos = cc_pt
                    + Vec3::new(
                        theta.sin() * golden.cos() * 1.56 * v_r_scale * rad,
                        theta.cos() * 1.24 * v_h_scale * rad,
                        theta.sin() * golden.sin() * 1.56 * v_r_scale * rad,
                    );
                let rot = Quat::from_euler(
                    EulerRot::YXZ,
                    golden + hash_range(&mut seed, -0.6, 0.6),
                    hash_range(&mut seed, -0.82, 0.82),
                    hash_range(&mut seed, -0.62, 0.62),
                );
                let sz = hash_range(&mut seed, 1.62, 2.22);
                let warm = hash_range(&mut seed, 0.90, 1.14);
                append_arched_spray_card(
                    &mut cp,
                    &mut cn,
                    &mut cu,
                    &mut cc,
                    &mut ci,
                    pos,
                    rot,
                    sz,
                    sz,
                    0.28,
                    cc_pt,
                    cc_rad,
                    [warm * 1.04, warm * 1.02, warm * 0.84],
                    0.38,
                );
            }
        }
        TreeKind::Maple | TreeKind::HuYangPoplar | TreeKind::PeachBlossom => {
            // HuYang desert poplars twist dramatically; Peach blossoms arch gracefully
            let is_huyang = kind == TreeKind::HuYangPoplar;
            let is_peach = kind == TreeKind::PeachBlossom;
            let lean = if is_huyang {
                0.34
            } else if is_peach {
                0.22
            } else {
                0.06
            };
            let sign = if v == 1 { -1.0 } else { 1.0 };
            append_tapered_limb(
                &mut tp,
                &mut tn,
                &mut tu,
                &mut tc,
                &mut ti,
                &[
                    (
                        Vec3::new(0.0, -0.08, 0.0),
                        if is_huyang { 0.42 } else { 0.34 },
                    ),
                    (
                        Vec3::new(-lean * sign, 0.72 * v_h_scale, 0.06 * sign) + v_lean * 0.25,
                        0.24,
                    ),
                    (
                        Vec3::new(lean * 1.15 * sign, 1.75 * v_h_scale, -0.08 * sign)
                            + v_lean * 0.55,
                        0.19,
                    ),
                    (
                        Vec3::new(lean * 0.4 * sign, 2.85 * v_h_scale, 0.06 * sign) + v_lean * 0.85,
                        0.13,
                    ),
                    (
                        Vec3::new(0.0, (if is_peach { 3.35 } else { 3.85 }) * v_h_scale, 0.0)
                            + v_lean,
                        0.06,
                    ),
                ],
                8,
            );
            for b in 0..5 {
                let a = (b as f32 / 5.0) * TAU + 0.48 + v_yaw_off;
                let dir = Vec3::new(a.cos(), 0.0, a.sin());
                append_tapered_limb(
                    &mut tp,
                    &mut tn,
                    &mut tu,
                    &mut tc,
                    &mut ti,
                    &[
                        (
                            Vec3::new(0.0, (2.05 + (b % 2) as f32 * 0.25) * v_h_scale, 0.0)
                                + v_lean * 0.65,
                            0.11,
                        ),
                        (
                            dir * 0.84 * v_r_scale + Vec3::Y * (2.95 * v_h_scale) + v_lean * 0.8,
                            0.068,
                        ),
                        (
                            dir * 1.48 * v_r_scale + Vec3::Y * (3.45 * v_h_scale) + v_lean * 0.9,
                            0.032,
                        ),
                    ],
                    6,
                );
            }
            let cc_pt = Vec3::new(0.0, (if is_peach { 3.25 } else { 3.68 }) * v_h_scale, 0.0)
                + v_lean * 0.75;
            let cc_rad = Vec3::new(2.05 * v_r_scale, 1.48 * v_h_scale, 2.05 * v_r_scale);
            let is_maple = kind == TreeKind::Maple;
            for i in 0..56 {
                let golden = i as f32 * 2.399_963 + v_yaw_off;
                let u = (i as f32 + 0.5) / 56.0;
                let theta = (1.0 - 2.0 * u).acos();
                let rad = hash_range(&mut seed, 0.38, 1.05);
                let pos = cc_pt
                    + Vec3::new(
                        theta.sin() * golden.cos() * 1.76 * v_r_scale * rad,
                        theta.cos() * 1.18 * v_h_scale * rad,
                        theta.sin() * golden.sin() * 1.76 * v_r_scale * rad,
                    );
                let rot = Quat::from_euler(
                    EulerRot::YXZ,
                    golden + hash_range(&mut seed, -0.65, 0.65),
                    hash_range(&mut seed, -0.78, 0.78),
                    hash_range(&mut seed, -0.58, 0.58),
                );
                let sz = hash_range(&mut seed, 1.78, 2.38);
                let top_t = ((pos.y - 2.5) / 2.2).clamp(0.0, 1.0);
                let jitter = if is_maple {
                    [
                        hash_range(&mut seed, 0.94, 1.12),
                        0.76 + top_t * 0.44 + hash_range(&mut seed, -0.10, 0.10),
                        0.72 + hash_range(&mut seed, -0.08, 0.08),
                    ]
                } else if is_huyang {
                    [
                        hash_range(&mut seed, 0.96, 1.14),
                        0.84 + top_t * 0.24 + hash_range(&mut seed, -0.08, 0.08),
                        0.52 + hash_range(&mut seed, -0.08, 0.08),
                    ]
                } else {
                    [
                        hash_range(&mut seed, 0.98, 1.12),
                        0.82 + top_t * 0.18 + hash_range(&mut seed, -0.06, 0.06),
                        0.86 + hash_range(&mut seed, -0.06, 0.06),
                    ]
                };
                append_arched_spray_card(
                    &mut cp, &mut cn, &mut cu, &mut cc, &mut ci, pos, rot, sz, sz, 0.30, cc_pt,
                    cc_rad, jitter, 0.40,
                );
            }
        }
    }

    let mut trunk = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    trunk.insert_attribute(Mesh::ATTRIBUTE_POSITION, tp);
    trunk.insert_attribute(Mesh::ATTRIBUTE_NORMAL, tn);
    trunk.insert_attribute(Mesh::ATTRIBUTE_UV_0, tu);
    trunk.insert_attribute(Mesh::ATTRIBUTE_COLOR, tc);
    trunk.insert_indices(Indices::U32(ti));

    let mut canopy = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    canopy.insert_attribute(Mesh::ATTRIBUTE_POSITION, cp);
    canopy.insert_attribute(Mesh::ATTRIBUTE_NORMAL, cn);
    canopy.insert_attribute(Mesh::ATTRIBUTE_UV_0, cu);
    canopy.insert_attribute(Mesh::ATTRIBUTE_COLOR, cc);
    canopy.insert_indices(Indices::U32(ci));

    (with_tangents(trunk), canopy)
}

const FRAC_PI_2_F: f32 = PI * 0.5;

/// Three-way crossed alpha-cutout `prairie-understory` tuft card with skyward `+Y` normals
/// (prevents backface derivative collapse under orthographic lighting) and root-to-tip vertex AO.
pub fn build_understory_tuft_mesh() -> Mesh {
    let mut pos = Vec::with_capacity(12);
    let mut norm = Vec::with_capacity(12);
    let mut uv = Vec::with_capacity(12);
    let mut col = Vec::with_capacity(12);
    let mut idx = Vec::with_capacity(18);
    for k in 0..3 {
        let a = (k as f32 / 3.0) * PI;
        let (dx, dz) = (a.cos() * 0.5, a.sin() * 0.5);
        let lean_x = -a.sin() * 0.08;
        let lean_z = a.cos() * 0.08;
        let base = (k * 4) as u32;
        pos.extend_from_slice(&[
            [-dx, -0.02, -dz],
            [dx, -0.02, dz],
            [dx + lean_x, 0.96, dz + lean_z],
            [-dx + lean_x, 0.96, -dz + lean_z],
        ]);
        norm.extend_from_slice(&[[0.0, 1.0, 0.0]; 4]);
        uv.extend_from_slice(&[[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]);
        col.extend_from_slice(&[
            [0.54, 0.56, 0.50, 1.0],
            [0.54, 0.56, 0.50, 1.0],
            [1.06, 1.06, 1.02, 1.0],
            [1.06, 1.06, 1.02, 1.0],
        ]);
        idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    mesh.insert_indices(Indices::U32(idx));
    mesh
}

/// Crossed slender alpha-cutout spray card for bamboo clump crowns.
pub fn build_bamboo_spray_card() -> Mesh {
    let mut pos = Vec::new();
    let mut norm = Vec::new();
    let mut uv = Vec::new();
    let mut col = Vec::new();
    let mut idx = Vec::new();
    for k in 0..2 {
        let rot = Quat::from_rotation_y(k as f32 * FRAC_PI_2_F);
        append_arched_spray_card(
            &mut pos,
            &mut norm,
            &mut uv,
            &mut col,
            &mut idx,
            Vec3::ZERO,
            rot,
            1.45,
            1.28,
            0.22,
            Vec3::new(0.0, -0.5, 0.0),
            Vec3::splat(1.2),
            [1.0, 1.0, 1.0],
            0.65,
        );
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    mesh.insert_indices(Indices::U32(idx));
    mesh
}

/// Gently curving outer S-bend spline extensions for the Qinghe canal (`|x| > 58 m`), keeping the
/// playable settlement straight while winding both distant horizons naturally into aerial mist.
pub fn spawn_outer_canal_splines(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    canal_water_mat: Handle<SongWaterMaterial>,
    bank_mat: Handle<StandardMaterial>,
    turf_mat: Handle<StandardMaterial>,
    canal_c: f32,
    canal_w: f32,
) {
    let half_w = canal_w * 0.5 + 0.3;
    let steps = 18usize;
    let span = 148.0f32;
    for dir_sign in [-1.0f32, 1.0] {
        let mut wp = Vec::new();
        let mut wn = Vec::new();
        let mut wu = Vec::new();
        let mut wi = Vec::new();
        let mut bp = Vec::new();
        let mut bn = Vec::new();
        let mut bu = Vec::new();
        let mut bi = Vec::new();

        let center_at = |t: f32| -> (Vec2, Vec2) {
            let x = dir_sign * (57.0 + t * span);
            let bend = dir_sign * (t * t * 34.0 + (t * PI * 1.15).sin() * t * 14.0);
            let z = canal_c + bend;
            let dx = dir_sign * span;
            let dz = dir_sign
                * (2.0 * t * 34.0
                    + (t * PI * 1.15).cos() * PI * 1.15 * t * 14.0
                    + (t * PI * 1.15).sin() * 14.0);
            let tang = Vec2::new(dx, dz).normalize_or_zero();
            let perp = Vec2::new(-tang.y, tang.x);
            (Vec2::new(x, z), perp)
        };

        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let (c, p) = center_at(t);
            let w_cur = half_w * (1.0 + t * 0.55);
            let (left, right) = (c - p * w_cur, c + p * w_cur);
            wp.push([left.x, 0.015, left.y]);
            wp.push([right.x, 0.015, right.y]);
            wn.push([0.0, 1.0, 0.0]);
            wn.push([0.0, 1.0, 0.0]);
            wu.push([t * 18.0, 0.0]);
            wu.push([t * 18.0, 2.0]);

            // Low grassy-stone embankment berms hugging both sides of the bend
            for side in [-1.0f32, 1.0] {
                let inner = c + p * (side * w_cur * 0.96);
                let outer = c + p * (side * (w_cur + 3.4));
                bp.push([inner.x, 0.08, inner.y]);
                bp.push([outer.x, 0.24, outer.y]);
                bn.push([0.0, 1.0, 0.0]);
                bn.push([0.0, 1.0, 0.0]);
                bu.push([t * 20.0, 0.0]);
                bu.push([t * 20.0, 1.0]);
            }
        }
        for i in 0..steps as u32 {
            let b = i * 2;
            wi.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
            for side in 0..2u32 {
                let s0 = i * 4 + side * 2;
                let s1 = (i + 1) * 4 + side * 2;
                bi.extend_from_slice(&[s0, s0 + 1, s1 + 1, s0, s1 + 1, s1]);
                bi.extend_from_slice(&[s0, s1 + 1, s0 + 1, s0, s1, s1 + 1]);
            }
        }
        let mut wmesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        wmesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, wp);
        wmesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, wn);
        wmesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, wu);
        wmesh.insert_indices(Indices::U32(wi));
        commands.spawn((
            Mesh3d(meshes.add(with_tangents(wmesh))),
            MeshMaterial3d(canal_water_mat.clone()),
            Transform::IDENTITY,
        ));

        let mut bmesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        bmesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, bp);
        bmesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, bn);
        bmesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, bu);
        bmesh.insert_indices(Indices::U32(bi));
        commands.spawn((
            Mesh3d(meshes.add(with_tangents(bmesh))),
            MeshMaterial3d(if dir_sign > 0.0 {
                turf_mat.clone()
            } else {
                bank_mat.clone()
            }),
            Transform::IDENTITY,
        ));
    }
}

/// 24 fluted Northern Song ink-wash (*shan-shui*) karst mountain silhouettes ringing the horizon
/// (`r = 165..265 m`) with elevation vertex tinting receding smoothly into `DistanceFog`.
#[allow(dead_code)]
pub fn spawn_distant_karst_mountains(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
) {
    let mut seed = 0x5096_8811u32;
    let sides = 12usize;
    let rings = 6usize;
    let mut pos = Vec::new();
    let mut uv = Vec::new();
    let mut col = Vec::new();
    let mut idx = Vec::new();
    for r in 0..=rings {
        let u = r as f32 / rings as f32;
        let y = u.powf(1.28);
        let base_rad = (1.0 - u).powf(0.76).max(0.03);
        let c = if u < 0.35 {
            [0.24, 0.33, 0.34, 1.0]
        } else if u < 0.72 {
            [0.39, 0.44, 0.45, 1.0]
        } else {
            [0.64, 0.66, 0.62, 1.0]
        };
        for s in 0..=sides {
            let frac = s as f32 / sides as f32;
            let a = frac * TAU;
            let flute = 1.0 + (a * 3.0).sin() * 0.22 + (a * 5.0 + u * 2.1).cos() * 0.14;
            let rad = base_rad * flute;
            pos.push([a.cos() * rad, y, -a.sin() * rad]);
            uv.push([frac * 4.0, u * 3.0]);
            col.push(c);
        }
    }
    let stride = (sides + 1) as u32;
    for r in 0..rings as u32 {
        for s in 0..sides as u32 {
            let i00 = r * stride + s;
            let i10 = i00 + 1;
            let i01 = i00 + stride;
            let i11 = i01 + 1;
            idx.extend_from_slice(&[i00, i10, i11, i00, i11, i01]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    mesh.insert_indices(Indices::U32(idx));
    mesh.compute_smooth_normals();
    let peak_mesh = meshes.add(with_tangents(mesh));
    let peak_mat = tex
        .limestone
        .to_material(materials, Color::srgb(0.60, 0.66, 0.68), 0.96, 0.0);

    for i in 0..24 {
        let a = (i as f32 / 24.0) * TAU + hash_range(&mut seed, -0.08, 0.08);
        let dist = hash_range(&mut seed, 336.0, 418.0);
        let rx = hash_range(&mut seed, 24.0, 48.0);
        let rz = hash_range(&mut seed, 18.0, 38.0);
        let h = hash_range(&mut seed, 28.0, 68.0);
        commands.spawn((
            crate::world_render::OverworldGroundSlab,
            Mesh3d(peak_mesh.clone()),
            MeshMaterial3d(peak_mat.clone()),
            NotShadowCaster,
            Transform::from_xyz(a.cos() * dist, -1.2, a.sin() * dist)
                .with_rotation(Quat::from_rotation_y(hash_range(&mut seed, 0.0, TAU)))
                .with_scale(Vec3::new(rx, h, rz)),
        ));
    }
    // 8 misty nearer *shan-shui* karst foothills framing the north/northwest horizon
    // (kept >= 324 m out so wide flanks stay strictly outside all 8 playable regions including Region 8 Qilian Wilds)
    let foothill_mat =
        tex.limestone
            .to_material(materials, Color::srgb(0.50, 0.59, 0.62), 0.96, 0.0);
    for i in 0..8 {
        let a = 3.45 + (i as f32 / 7.0) * 2.25;
        let dist = hash_range(&mut seed, 324.0, 372.0);
        let rx = hash_range(&mut seed, 18.0, 32.0);
        let rz = hash_range(&mut seed, 14.0, 24.0);
        let h = hash_range(&mut seed, 18.0, 36.0);
        commands.spawn((
            crate::world_render::OverworldGroundSlab,
            Mesh3d(peak_mesh.clone()),
            MeshMaterial3d(foothill_mat.clone()),
            NotShadowCaster,
            Transform::from_xyz(a.cos() * dist, -1.0, a.sin() * dist)
                .with_rotation(Quat::from_rotation_y(hash_range(&mut seed, 0.0, TAU)))
                .with_scale(Vec3::new(rx, h, rz)),
        ));
    }
}

/// Keep the gilt medallion in the shrine court. The former plaza
/// points on Long Street now fall under two occupied stalls.
pub fn spawn_ceremonial_medallions(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
) {
    let quad = meshes.add(with_tangents(
        Plane3d::default().mesh().size(1.0, 1.0).build(),
    ));
    let mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(tex.plaza_medallion.clone()),
        normal_map_texture: Some(tex.flagstone.normal.clone()),
        perceptual_roughness: 0.72,
        reflectance: 0.36,
        alpha_mode: AlphaMode::Blend,
        depth_bias: 2.0,
        ..default()
    });
    commands.spawn((
        Mesh3d(quad),
        MeshMaterial3d(mat),
        NotShadowCaster,
        Transform::from_xyz(-30.5, 0.062, 27.5).with_scale(Vec3::new(6.8, 1.0, 6.8)),
    ));
}

/// Scatters ~240 tangent-mapped scanned PBR weathering decals (curb gutter dirt, tinted autumn
/// leaf scatter under trees, mossy & damp stone plinth borders, oxcart mud tracks, wet puddles).
pub fn spawn_weathering_decals(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
    scene: &SettlementScene,
) {
    let quad = meshes.add(with_tangents(
        Plane3d::default().mesh().size(1.0, 1.0).build(),
    ));
    let dirt_a = tex.curb_dirt_a.to_decal_material(
        materials,
        Color::srgba(0.50, 0.46, 0.40, 0.74),
        0.92,
        0.25,
    );
    let dirt_b = tex.curb_dirt_b.to_decal_material(
        materials,
        Color::srgba(0.46, 0.42, 0.37, 0.70),
        0.92,
        0.25,
    );
    let leaf_maple = tex.leaf_scatter_a.to_decal_material(
        materials,
        Color::srgba(0.76, 0.26, 0.13, 0.84),
        0.86,
        0.25,
    );
    let leaf_ginkgo = tex.leaf_scatter_b.to_decal_material(
        materials,
        Color::srgba(0.84, 0.66, 0.19, 0.82),
        0.86,
        0.25,
    );
    let leaf_willow = tex.leaf_scatter_a.to_decal_material(
        materials,
        Color::srgba(0.42, 0.50, 0.27, 0.68),
        0.88,
        0.22,
    );
    let moss_m = tex.plinth_moss_a.to_decal_material(
        materials,
        Color::srgba(0.36, 0.48, 0.28, 0.78),
        0.90,
        0.22,
    );
    let damp_m = tex.plinth_damp_a.to_decal_material(
        materials,
        Color::srgba(0.30, 0.33, 0.32, 0.64),
        0.22,
        0.72,
    );
    let mud_m = tex.mud_track_a.to_decal_material(
        materials,
        Color::srgba(0.46, 0.38, 0.28, 0.74),
        0.90,
        0.24,
    );
    let puddle_m =
        tex.puddle_a
            .to_decal_material(materials, Color::srgba(0.34, 0.44, 0.48, 0.82), 0.04, 0.96);

    let mut count = 0usize;
    let mut place =
        |x: f32, y: f32, z: f32, sx: f32, sz: f32, yaw: f32, mat: Handle<StandardMaterial>| {
            let lift = (count % 11) as f32 * 0.0008;
            count += 1;
            commands.spawn((
                Mesh3d(quad.clone()),
                MeshMaterial3d(mat),
                NotShadowCaster,
                Transform::from_xyz(x, y + lift, z)
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::new(sx, 1.0, sz)),
            ));
        };

    let canal_n = m(scene.canal_min_z);
    let canal_s = m(scene.canal_max_z);
    // 1. Canal quay curb grime & damp stone edge patches (68 decals)
    for i in -16..=16 {
        let x = i as f32 * 3.2 + (hash_pair(i, 1, 7) - 0.5) * 1.1;
        let mat_n = if i % 2 == 0 {
            dirt_a.clone()
        } else {
            dirt_b.clone()
        };
        place(
            x,
            0.052,
            canal_n - 0.82,
            2.9,
            1.35,
            (hash_pair(i, 2, 7) - 0.5) * 0.24,
            mat_n,
        );
        place(
            x + 0.6,
            0.052,
            canal_s + 0.82,
            2.9,
            1.35,
            PI + (hash_pair(i, 3, 7) - 0.5) * 0.24,
            if i % 3 == 0 {
                moss_m.clone()
            } else {
                dirt_b.clone()
            },
        );
    }

    // 2. Qinghe Long Street gutter dirt along north building facades & south sidewalk curb (44 decals)
    for i in -10..=11 {
        let x = i as f32 * 4.4 + (hash_pair(i, 4, 13) - 0.5) * 1.0;
        place(
            x,
            0.052,
            1.15 + (hash_pair(i, 5, 13) - 0.5) * 0.45,
            3.2,
            1.45,
            (hash_pair(i, 6, 13) - 0.5) * 0.28,
            if i % 2 == 0 {
                dirt_a.clone()
            } else {
                damp_m.clone()
            },
        );
        place(
            x + 1.1,
            0.052,
            8.75 + (hash_pair(i, 7, 13) - 0.5) * 0.45,
            3.0,
            1.35,
            (hash_pair(i, 8, 13) - 0.5) * 0.26,
            dirt_b.clone(),
        );
    }

    // 3. Fallen foliage scatter beneath scenic broadleaf trees near town core (up to 86 decals)
    let mut leaf_placed = 0usize;
    for (ti, tree) in scene.trees.iter().enumerate() {
        if leaf_placed >= 86 {
            break;
        }
        let tx = m(tree.x_mm);
        let tz = m(tree.z_mm);
        if tx.abs() > 54.0 || tz.abs() > 48.0 || !ti.is_multiple_of(2) {
            continue;
        }
        let mat = match tree.kind {
            TreeKind::Maple | TreeKind::PeachBlossom => leaf_maple.clone(),
            TreeKind::Ginkgo | TreeKind::HuYangPoplar => leaf_ginkgo.clone(),
            TreeKind::Willow | TreeKind::Birch => leaf_willow.clone(),
            TreeKind::Pine | TreeKind::CliffCypress => continue,
        };
        let ox = (hash_pair(tree.x_mm, tree.z_mm, 21) - 0.5) * 1.8;
        let oz = (hash_pair(tree.x_mm, tree.z_mm, 22) - 0.5) * 1.8;
        let sz = 2.6 + hash_pair(tree.x_mm, tree.z_mm, 23) * 1.9;
        place(
            tx + ox,
            0.056,
            tz + oz,
            sz,
            sz * 0.9,
            hash_pair(tree.x_mm, tree.z_mm, 24) * TAU,
            mat,
        );
        leaf_placed += 1;
    }

    // 4. Reflective rain puddles near Hongqiao approaches, mooring piers & tavern street (16 decals)
    for (pi, &(px, pz, sx, sz)) in [
        (-3.6f32, 9.6f32, 2.4f32, 1.7f32),
        (3.8, 9.8, 2.2, 1.5),
        (-11.2, 10.1, 2.7, 1.6),
        (12.4, 9.9, 2.5, 1.6),
        (0.8, 21.6, 2.6, 1.8),
        (-8.6, 21.8, 2.3, 1.5),
        (10.5, 21.9, 2.5, 1.6),
        (-18.5, 7.6, 2.4, 1.7),
        (21.2, 6.4, 2.6, 1.8),
        (28.5, 2.6, 2.3, 1.6),
        (-6.2, 4.9, 2.1, 1.4),
        (5.4, 5.2, 2.0, 1.3),
        (-22.8, 10.0, 2.6, 1.6),
        (26.4, 10.0, 2.4, 1.5),
        (16.2, 28.2, 2.2, 1.6),
        (-14.0, 26.8, 2.3, 1.5),
    ]
    .iter()
    .enumerate()
    {
        place(
            px,
            0.058,
            pz,
            sx,
            sz,
            hash_u32(pi as u32 + 900) * TAU,
            puddle_m.clone(),
        );
    }

    // 5. Mud wheel tracks beneath oxcarts & dirt market approaches + moss around lotus pond rim
    for prop in &scene.props {
        if prop.kind == PropKind::MerchantCart {
            let px = m(prop.x_mm);
            let pz = m(prop.z_mm);
            for off in [-2.6f32, 0.0, 2.6] {
                place(px + off, 0.055, pz, 3.0, 1.7, 0.04, mud_m.clone());
            }
        }
    }
    let p_min_x = m(scene.pond.min_x);
    let p_max_x = m(scene.pond.max_x);
    let p_min_z = m(scene.pond.min_z);
    let p_max_z = m(scene.pond.max_z);
    for k in 0..8 {
        let u = (k as f32 + 0.5) / 8.0;
        let x = p_min_x + (p_max_x - p_min_x) * u;
        place(x, 0.054, p_min_z - 0.65, 2.2, 1.3, u * 2.0, moss_m.clone());
        place(x, 0.054, p_max_z + 0.65, 2.2, 1.3, u * 2.7, damp_m.clone());
    }
}

/// Curated classical textured CC0/original interior dressing (`marsh-rug`, `river-print`, `gallery-stoneware`,
/// plus M66 sheltered Northern Song parlor furnishings across Qinghe 1F/2F, Bianjing Fanlou & Suzhou Pavilion).
pub fn spawn_curated_interior_dressing(commands: &mut Commands, tex: &ProceduralTextures) {
    // Woven patterned floor rugs inside 清河酒楼大堂, 听竹雅间, 2F 雅阁, 汴京樊楼 & 姑苏醉仙楼
    for &(x, y, z, s) in &[
        (-5.6f32, 0.066f32, -6.1f32, 1.52f32),
        (2.4, 0.066, -6.1, 1.24),
        (-3.2, 3.556, -6.2, 1.38),
        (91.5, 0.066, 81.0, 1.65),
        (0.0, 0.066, 145.6, 1.55),
    ] {
        commands.spawn((
            WorldAssetRoot(tex.prop_marsh_rug.clone()),
            Transform::from_xyz(x, y, z).with_scale(Vec3::splat(s)),
        ));
    }
    // Framed classical river landscape prints mounted flush on north interior walls facing +Z
    for &(x, y, z, s) in &[
        (-3.6f32, 1.48f32, -12.04f32, 1.55f32),
        (0.6, 1.48, -12.04, 1.45),
        (3.4, 1.48, -12.04, 1.35),
        (-3.2, 4.92, -12.04, 1.48),
        (28.5, 1.48, -10.04, 1.45),
    ] {
        commands.spawn((
            WorldAssetRoot(tex.prop_river_print.clone()),
            Transform::from_xyz(x, y, z).with_scale(Vec3::splat(s)),
        ));
    }
    // Glazed stoneware ceramic vessel clusters resting neatly beside tea hall, parlor & apothecary walls
    for &(x, y, z, yaw, s) in &[
        (-10.2f32, 0.065f32, -11.2f32, 0.4f32, 2.15f32),
        (4.8, 0.065, -11.1, 1.8, 2.05),
        (-10.8, 0.065, -0.8, 1.2, 1.95),
        (-1.0, 0.065, -11.2, 2.2, 1.85),
        (26.0, 0.065, -9.2, 0.9, 1.95),
        (31.2, 0.065, -9.2, 2.5, 1.95),
    ] {
        commands.spawn((
            WorldAssetRoot(tex.prop_stoneware.clone()),
            Transform::from_xyz(x, y, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(s)),
        ));
    }
    // M66: Sheltered indoor Northern Song parlor furnishings (foyer West Lake oiled-paper parasol stand,
    // indoor *Boshan* bronze censers & 2F VIP chamber carved rosewood brocade garment rack — zero clipping!)
    commands.spawn((
        WorldAssetRoot(tex.glb_m47_parasol_stand.clone()),
        Transform::from_xyz(-1.35, 0.055, -0.55)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI - 0.32))
            .with_scale(Vec3::splat(0.86)),
    ));
    commands.spawn((
        WorldAssetRoot(tex.glb_m47_pibo_crest.clone()),
        Transform::from_xyz(3.2, 3.55, -10.2)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI - 0.18))
            .with_scale(Vec3::splat(0.88)),
    ));
    for &(bx, by, bz, sc) in &[
        (-1.2f32, 0.055f32, -9.8f32, 0.72f32),
        (4.6, 0.055, -1.2, 0.70),
        (1.6, 3.55, -2.4, 0.70),
    ] {
        commands.spawn((
            WorldAssetRoot(tex.glb_m44_incense_brazier.clone()),
            Transform::from_xyz(bx, by, bz).with_scale(Vec3::splat(sc)),
        ));
    }
}

/// Sleek tapered fuselage for soaring canal white egrets (*白鹭*, flying along `+X`).
pub fn build_egret_body_mesh() -> Mesh {
    let mut pos = Vec::new();
    let mut norm = Vec::new();
    let mut uv = Vec::new();
    let mut col = Vec::new();
    let mut idx = Vec::new();
    append_tapered_limb(
        &mut pos,
        &mut norm,
        &mut uv,
        &mut col,
        &mut idx,
        &[
            (Vec3::new(-0.46, 0.0, 0.0), 0.012),
            (Vec3::new(-0.20, 0.01, 0.0), 0.052),
            (Vec3::new(0.05, 0.02, 0.0), 0.072),
            (Vec3::new(0.28, 0.04, 0.0), 0.034),
            (Vec3::new(0.46, 0.05, 0.0), 0.028),
            (Vec3::new(0.60, 0.035, 0.0), 0.006),
        ],
        6,
    );
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    mesh.insert_indices(Indices::U32(idx));
    mesh
}

/// Gracefully cambered swept-back double-sided airfoil wing spanning along `+Z` (mirror with `side`).
pub fn build_egret_wing_mesh(side: f32) -> Mesh {
    let stations: [(f32, f32, f32, f32, [f32; 4]); 5] = [
        (0.02, 0.14, -0.14, 0.02, [0.92, 0.93, 0.90, 1.0]),
        (0.26, 0.18, -0.12, 0.09, [0.96, 0.96, 0.94, 1.0]),
        (0.54, 0.12, -0.16, 0.11, [0.95, 0.95, 0.93, 1.0]),
        (0.80, -0.02, -0.24, 0.04, [0.80, 0.82, 0.84, 1.0]),
        (0.98, -0.18, -0.28, -0.04, [0.46, 0.50, 0.55, 1.0]),
    ];
    let mut pos = Vec::new();
    let mut norm = Vec::new();
    let mut col = Vec::new();
    let mut idx = Vec::new();
    for &(span, lead, trail, lift, c) in &stations {
        let z = span * side;
        pos.push([lead, lift, z]);
        pos.push([trail, lift - 0.02, z]);
        norm.push([0.0, 1.0, 0.0]);
        norm.push([0.0, 1.0, 0.0]);
        col.push(c);
        col.push(c);
    }
    for i in 0..4u32 {
        let b = i * 2;
        idx.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
        idx.extend_from_slice(&[b, b + 3, b + 1, b, b + 2, b + 3]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    mesh.insert_indices(Indices::U32(idx));
    mesh
}

#[cfg(test)]
mod w12_tree_variant_tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn w12_three_tree_silhouette_variants_differ_with_valid_normals_and_tangents() {
        let all_kinds = [
            TreeKind::Willow,
            TreeKind::Pine,
            TreeKind::Maple,
            TreeKind::Ginkgo,
            TreeKind::Birch,
            TreeKind::HuYangPoplar,
            TreeKind::CliffCypress,
            TreeKind::PeachBlossom,
        ];
        for kind in all_kinds {
            let mut centroids = Vec::with_capacity(TREE_SILHOUETTE_VARIANTS);
            for v in 0..TREE_SILHOUETTE_VARIANTS as u8 {
                let (trunk, canopy) = build_botanical_tree_meshes_variant(kind, v);
                assert!(
                    trunk.attribute(Mesh::ATTRIBUTE_TANGENT).is_some(),
                    "{kind:?} variant {v} trunk must generate tangents"
                );
                let Some(VertexAttributeValues::Float32x3(pts)) =
                    canopy.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    panic!("missing canopy positions for {kind:?} v{v}");
                };
                let Some(VertexAttributeValues::Float32x3(nrms)) =
                    canopy.attribute(Mesh::ATTRIBUTE_NORMAL)
                else {
                    panic!("missing canopy normals for {kind:?} v{v}");
                };
                assert!(nrms.iter().all(|n| Vec3::from(*n).is_normalized()));
                let sum: Vec3 = pts.iter().map(|p| Vec3::from(*p)).sum();
                centroids.push(sum / pts.len() as f32);
            }
            assert!(
                centroids[0].distance(centroids[1]) > 0.05
                    && centroids[1].distance(centroids[2]) > 0.05
                    && centroids[0].distance(centroids[2]) > 0.05,
                "{kind:?} must produce 3 distinct tree silhouette variants (centroids={centroids:?})"
            );
        }
    }
}
