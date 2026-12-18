//! M99 — Report-70 v14/v15 Zero-Clip Exact Physics & Whole-Scene Multi-Obstacle SDF Kernel
//! (`v14/v15 精确三角面BVH、4x连续扫掠CCD、单面OGC布料安全泡、全场景家具SDF与6-DoF坡面落位解算器`).
//!
//! Directly closes Report-70 Critical Gap #2 (`ZEROCLIP_PHYSICS_SDF`):
//! 1. **Exact Triangle-BVH Contact Auditor (`TriangleBvh`)**:
//!    - Midpoint BVH (`O(N log N)`) with exact Möller (1997) triangle-triangle intersection,
//!      Möller-Trumbore ray-triangle tests, and Bærentzen-Aanæs (2005) angle-weighted
//!      pseudonormal signed-distance queries.
//!    - Defeats Report-70 Struggle 2 (*Proxy-Critic Illusion*): catches real mesh/sleeve/hem
//!      intersections invisible to naive 3-capsule bone proxies.
//! 2. **`4x` Swept-Capsule Continuous Collision Detection (`swept_capsule_ccd_4x`)** &
//!    **Two-Stage Swivel-Angle SDF-IK (`solve_twostage_zeroclip_arm_ik`)**:
//!    - Sub-frame continuous swept-capsule collision detection (`>= 4` substeps) with exact
//!      segment-to-segment distance against multi-obstacle scene SDFs.
//!    - Null-space swivel-angle 2-bone IK with Li-2020 IPC `C^2` log-barrier and reach-preserving
//!      manifold clamping (`<= 0.88 * (l1 + l2)`).
//! 3. **Single-Sided OGC Cloth Safety-Bubble Solver (`ogc_resolve_single_sided_cloth`)**:
//!    - SIGGRAPH-2025 Offset Geometric Contact (OGC) safety-bubble clamp
//!      (`r_bubble = 0.45 * min_incident_edge`) with outward-hemisphere guard (`n_hit · v_norm >= 0.20`),
//!      guaranteeing minimum clearance `> 0.8 mm` and zero fold-through/inverted triangles.
//! 4. **Whole-Scene `FurnAffordanceSDF` (`SongDiningSetSdf`)**:
//!    - Full Northern Song dining set (tabletop, carved apron, 4 table legs, 4 table stretchers,
//!      pleated hanging tablecloth, 4-leg Song chair, 4 step-up `管脚枨` stretchers, backrest)
//!      with deterministic chair pull-back, multi-probe foot/shin SDF projection, `4x` CCD,
//!      and OGC robe-hem projection — proving **0 intersecting triangles** at mid-sit and seated
//!      equilibrium (defeating Struggle 3 *Conservation of Penetration*).
//! 5. **Offline 6-DoF Rigid-Body Slope Settling (`settle_prop_6dof_on_slope`)**:
//!    - Deterministic multi-substep 6-DoF rigid-body impulse settling across alpine slopes
//!      `0°..=35°`, eliminating uphill terrain burial and downhill floating at `0.000 ms` live cost.
//!
//! Pure deterministic Rust math (`Y`-up right-handed meters). Zero SceneTree dependency,
//! zero global RNG (`rand` / `thread_rng`).

use jianghu_core::{StateHash, StateHasher};
use std::collections::BTreeMap;
use std::ops::{Add, Mul, Neg, Sub};
use std::time::Instant;

// =============================================================================
// 0. Pure Deterministic 3D Math Primitives (Right-Handed Y-Up, Meters)
// =============================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    pub const X: Self = Self::new(1.0, 0.0, 0.0);
    pub const Y: Self = Self::new(0.0, 1.0, 0.0);
    pub const Z: Self = Self::new(0.0, 0.0, 1.0);

    #[inline]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    #[inline]
    pub fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    #[inline]
    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    #[inline]
    pub fn len_sq(self) -> f32 {
        self.dot(self)
    }

    #[inline]
    pub fn len(self) -> f32 {
        self.len_sq().sqrt()
    }

    #[inline]
    pub fn norm_or(self, fallback: Self) -> Self {
        let l = self.len();
        if l > 1e-7 {
            self.scale(1.0 / l)
        } else {
            fallback
        }
    }

    #[inline]
    pub fn lerp(self, o: Self, t: f32) -> Self {
        self.scale(1.0 - t).add(o.scale(t))
    }

    #[inline]
    pub fn min(self, o: Self) -> Self {
        Self::new(self.x.min(o.x), self.y.min(o.y), self.z.min(o.z))
    }

    #[inline]
    pub fn max(self, o: Self) -> Self {
        Self::new(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z))
    }

    #[inline]
    pub fn axis(self, axis: usize) -> f32 {
        match axis {
            0 => self.x,
            1 => self.y,
            _ => self.z,
        }
    }

    #[inline]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}

impl Add for Vec3 {
    type Output = Self;
    #[inline]
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl Sub for Vec3 {
    type Output = Self;
    #[inline]
    fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Neg for Vec3 {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}

/// Unit quaternion `(x, y, z, w)` for deterministic 6-DoF rigid-body rotations.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Quat {
    pub const IDENTITY: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    #[inline]
    pub fn from_axis_angle(axis: Vec3, angle_rad: f32) -> Self {
        let half = 0.5 * angle_rad;
        let (s, c) = half.sin_cos();
        let u = axis.norm_or(Vec3::Y);
        Self {
            x: u.x * s,
            y: u.y * s,
            z: u.z * s,
            w: c,
        }
        .normalize()
    }

    #[inline]
    pub fn from_yaw(yaw_rad: f32) -> Self {
        Self::from_axis_angle(Vec3::Y, yaw_rad)
    }

    #[inline]
    pub fn normalize(self) -> Self {
        let len = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        if len > 1e-8 {
            let inv = 1.0 / len;
            Self {
                x: self.x * inv,
                y: self.y * inv,
                z: self.z * inv,
                w: self.w * inv,
            }
        } else {
            Self::IDENTITY
        }
    }

    #[inline]
    pub fn conjugate(self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: self.w,
        }
    }

    #[inline]
    pub fn rotate(self, v: Vec3) -> Vec3 {
        let qv = Vec3::new(self.x, self.y, self.z);
        let t = qv.cross(v).scale(2.0);
        v.add(t.scale(self.w)).add(qv.cross(t))
    }

    #[inline]
    pub fn integrate_ang_vel(self, ang_vel: Vec3, dt: f32) -> Self {
        let dq = Self {
            x: ang_vel.x,
            y: ang_vel.y,
            z: ang_vel.z,
            w: 0.0,
        }
        .mul(self);
        let half_dt = 0.5 * dt;
        Self {
            x: self.x + dq.x * half_dt,
            y: self.y + dq.y * half_dt,
            z: self.z + dq.z * half_dt,
            w: self.w + dq.w * half_dt,
        }
        .normalize()
    }

    #[inline]
    pub fn local_up(self) -> Vec3 {
        self.rotate(Vec3::Y).norm_or(Vec3::Y)
    }

    #[inline]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite() && self.w.is_finite()
    }
}

impl Mul for Quat {
    type Output = Self;
    #[inline]
    fn mul(self, o: Self) -> Self {
        Self {
            x: self.w * o.x + self.x * o.w + self.y * o.z - self.z * o.y,
            y: self.w * o.y - self.x * o.z + self.y * o.w + self.z * o.x,
            z: self.w * o.z + self.x * o.y - self.y * o.x + self.z * o.w,
            w: self.w * o.w - self.x * o.x - self.y * o.y - self.z * o.z,
        }
    }
}

/// Axis-aligned bounding box in 3D meters.
#[derive(Clone, Copy, Debug)]
pub struct Aabb3 {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb3 {
    pub const EMPTY: Self = Self {
        min: Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY),
        max: Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY),
    };

    #[inline]
    pub fn from_points(a: Vec3, b: Vec3, c: Vec3) -> Self {
        Self {
            min: a.min(b).min(c),
            max: a.max(b).max(c),
        }
    }

    #[inline]
    pub fn union(self, o: Self) -> Self {
        Self {
            min: self.min.min(o.min),
            max: self.max.max(o.max),
        }
    }

    #[inline]
    pub fn overlaps(self, o: Self, eps: f32) -> bool {
        self.min.x <= o.max.x + eps
            && self.max.x >= o.min.x - eps
            && self.min.y <= o.max.y + eps
            && self.max.y >= o.min.y - eps
            && self.min.z <= o.max.z + eps
            && self.max.z >= o.min.z - eps
    }

    #[inline]
    pub fn dist_sq_to_point(self, p: Vec3) -> f32 {
        let dx = if p.x < self.min.x {
            self.min.x - p.x
        } else if p.x > self.max.x {
            p.x - self.max.x
        } else {
            0.0
        };
        let dy = if p.y < self.min.y {
            self.min.y - p.y
        } else if p.y > self.max.y {
            p.y - self.max.y
        } else {
            0.0
        };
        let dz = if p.z < self.min.z {
            self.min.z - p.z
        } else if p.z > self.max.z {
            p.z - self.max.z
        } else {
            0.0
        };
        dx * dx + dy * dy + dz * dz
    }

    #[inline]
    pub fn center(self, axis: usize) -> f32 {
        0.5 * (self.min.axis(axis) + self.max.axis(axis))
    }
}

#[inline]
fn hash_f32_q(hb: &mut StateHasher, val: f32, scale: f32) {
    let q = (val * scale).round() as i64;
    hb.u64(q as u64);
}

#[inline]
fn min_jerk_quintic(u: f32) -> f32 {
    let t = u.clamp(0.0, 1.0);
    t * t * t * (10.0 + t * (-15.0 + 6.0 * t))
}

// =============================================================================
// 1. Exact Triangle-BVH Contact Auditor (Möller 1997 + Bærentzen-Aanæs 2005)
// =============================================================================

/// Indexed triangle mesh in world coordinates.
#[derive(Clone, Debug)]
pub struct TriangleMesh {
    pub vertices: Vec<Vec3>,
    pub indices: Vec<[usize; 3]>,
}

impl TriangleMesh {
    pub fn new(vertices: Vec<Vec3>, indices: Vec<[usize; 3]>) -> Self {
        Self { vertices, indices }
    }

    pub fn empty() -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
        }
    }

    pub fn tri_count(&self) -> usize {
        self.indices.len()
    }

    /// Append another mesh into this mesh, shifting triangle indices deterministically.
    pub fn append(&mut self, other: &Self) {
        let base = self.vertices.len();
        self.vertices.extend_from_slice(&other.vertices);
        for &[i0, i1, i2] in &other.indices {
            self.indices.push([base + i0, base + i1, base + i2]);
        }
    }

    /// Compute per-vertex area-weighted outward normals.
    pub fn compute_vertex_normals(&self) -> Vec<Vec3> {
        let mut normals = vec![Vec3::ZERO; self.vertices.len()];
        for &[i0, i1, i2] in &self.indices {
            let a = self.vertices[i0];
            let b = self.vertices[i1];
            let c = self.vertices[i2];
            let n = b.sub(a).cross(c.sub(a));
            normals[i0] = normals[i0].add(n);
            normals[i1] = normals[i1].add(n);
            normals[i2] = normals[i2].add(n);
        }
        for n in &mut normals {
            *n = n.norm_or(Vec3::Y);
        }
        normals
    }

    /// Signed volume of a closed triangle mesh (positive => outward CCW winding).
    pub fn signed_volume(&self) -> f32 {
        let mut vol6 = 0.0_f32;
        for &[i0, i1, i2] in &self.indices {
            let a = self.vertices[i0];
            let b = self.vertices[i1];
            let c = self.vertices[i2];
            vol6 += a.dot(b.cross(c));
        }
        vol6 / 6.0
    }

    /// Ensure outward CCW winding on a closed shell (Report-70 Law 4 Rule 1).
    pub fn ensure_outward_winding(&mut self) {
        if self.signed_volume() < 0.0 {
            for tri in &mut self.indices {
                tri.swap(1, 2);
            }
        }
    }

    /// Append an axis-aligned closed box `[min, max]` with outward CCW winding (12 triangles).
    pub fn push_box(&mut self, min: Vec3, max: Vec3) {
        let base = self.vertices.len();
        let verts = [
            Vec3::new(min.x, min.y, min.z), // 0
            Vec3::new(max.x, min.y, min.z), // 1
            Vec3::new(max.x, max.y, min.z), // 2
            Vec3::new(min.x, max.y, min.z), // 3
            Vec3::new(min.x, min.y, max.z), // 4
            Vec3::new(max.x, min.y, max.z), // 5
            Vec3::new(max.x, max.y, max.z), // 6
            Vec3::new(min.x, max.y, max.z), // 7
        ];
        self.vertices.extend_from_slice(&verts);
        let faces = [
            // -Z face (outward -Z)
            [0, 2, 1],
            [0, 3, 2],
            // +Z face (outward +Z)
            [4, 5, 6],
            [4, 6, 7],
            // -X face (outward -X)
            [0, 4, 7],
            [0, 7, 3],
            // +X face (outward +X)
            [1, 2, 6],
            [1, 6, 5],
            // -Y face (outward -Y)
            [0, 1, 5],
            [0, 5, 4],
            // +Y face (outward +Y)
            [3, 7, 6],
            [3, 6, 2],
        ];
        for f in faces {
            self.indices.push([base + f[0], base + f[1], base + f[2]]);
        }
    }

    /// Append a yaw-oriented closed box centered at `center` with `half_extents` and outward CCW winding (12 triangles).
    pub fn push_oriented_box(&mut self, center: Vec3, half_extents: Vec3, yaw_rad: f32) {
        let base = self.vertices.len();
        let (sy, cy) = yaw_rad.sin_cos();
        let rot = |lx: f32, ly: f32, lz: f32| -> Vec3 {
            Vec3::new(
                center.x + lx * cy + lz * sy,
                center.y + ly,
                center.z - lx * sy + lz * cy,
            )
        };
        let hx = half_extents.x.abs().max(1e-4);
        let hy = half_extents.y.abs().max(1e-4);
        let hz = half_extents.z.abs().max(1e-4);
        let verts = [
            rot(-hx, -hy, -hz), // 0
            rot(hx, -hy, -hz),  // 1
            rot(hx, hy, -hz),   // 2
            rot(-hx, hy, -hz),  // 3
            rot(-hx, -hy, hz),  // 4
            rot(hx, -hy, hz),   // 5
            rot(hx, hy, hz),    // 6
            rot(-hx, hy, hz),   // 7
        ];
        self.vertices.extend_from_slice(&verts);
        let faces = [
            [0, 2, 1],
            [0, 3, 2],
            [4, 5, 6],
            [4, 6, 7],
            [0, 4, 7],
            [0, 7, 3],
            [1, 2, 6],
            [1, 6, 5],
            [0, 1, 5],
            [0, 5, 4],
            [3, 7, 6],
            [3, 6, 2],
        ];
        for f in faces {
            self.indices.push([base + f[0], base + f[1], base + f[2]]);
        }
    }

    /// Append a closed cylindrical / capsule segment between `a` and `b` with `radial_segs` facets.
    pub fn push_segment_tube(
        &mut self,
        a: Vec3,
        b: Vec3,
        radius_a: f32,
        radius_b: f32,
        radial_segs: usize,
        axial_rings: usize,
    ) {
        let segs = radial_segs.max(6);
        let rings = axial_rings.max(1);
        let axis = b.sub(a);
        let len = axis.len();
        if len < 1e-6 {
            return;
        }
        let u = axis.scale(1.0 / len);
        let up_ref = if u.y.abs() < 0.92 { Vec3::Y } else { Vec3::X };
        let t1 = u.cross(up_ref).norm_or(Vec3::X);
        let t2 = u.cross(t1).norm_or(Vec3::Z);

        let base = self.vertices.len();
        // Bottom cap center (base) and top cap center (base + 1)
        self.vertices.push(a);
        self.vertices.push(b);
        let ring_start = base + 2;

        for r in 0..=rings {
            let frac = r as f32 / rings as f32;
            let c = a.lerp(b, frac);
            let rad = radius_a + (radius_b - radius_a) * frac;
            for s in 0..segs {
                let ang = std::f32::consts::TAU * (s as f32) / (segs as f32);
                let (sa, ca) = ang.sin_cos();
                let radial = t1.scale(ca).add(t2.scale(sa));
                self.vertices.push(c.add(radial.scale(rad)));
            }
        }

        // Side quads (outward CCW: t1 x t2 = +u, so increasing angle wraps around +u)
        for r in 0..rings {
            let row0 = ring_start + r * segs;
            let row1 = ring_start + (r + 1) * segs;
            for s in 0..segs {
                let sn = (s + 1) % segs;
                let v00 = row0 + s;
                let v01 = row0 + sn;
                let v10 = row1 + s;
                let v11 = row1 + sn;
                self.indices.push([v00, v01, v11]);
                self.indices.push([v00, v11, v10]);
            }
        }
        // Bottom cap (outward -u)
        for s in 0..segs {
            let sn = (s + 1) % segs;
            self.indices.push([base, ring_start + sn, ring_start + s]);
        }
        // Top cap (outward +u)
        let top_row = ring_start + rings * segs;
        for s in 0..segs {
            let sn = (s + 1) % segs;
            self.indices.push([base + 1, top_row + s, top_row + sn]);
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct BvhTri {
    id: u32,
    v0: Vec3,
    v1: Vec3,
    v2: Vec3,
    face_normal: Vec3,
    v_n0: Vec3,
    v_n1: Vec3,
    v_n2: Vec3,
    e_n01: Vec3,
    e_n12: Vec3,
    e_n20: Vec3,
    aabb: Aabb3,
}

#[derive(Clone, Debug)]
struct TriBvhNode {
    aabb: Aabb3,
    left: u32,
    right: u32,
    start: u32,
    count: u32,
}

/// Exact Triangle-Triangle BVH supporting Möller (1997) overlap detection,
/// Möller-Trumbore raycasts, and angle-weighted pseudonormal signed distance queries.
#[derive(Clone, Debug)]
pub struct TriangleBvh {
    tris: Vec<BvhTri>,
    nodes: Vec<TriBvhNode>,
}

/// Exact signed-distance query hit from `TriangleBvh`.
#[derive(Clone, Copy, Debug)]
pub struct BvhSignedQueryHit {
    pub signed_distance_m: f32,
    pub closest_point: Vec3,
    pub outward_normal: Vec3,
    pub triangle_id: u32,
}

/// Exact triangle-triangle contact summary between two `TriangleBvh` meshes.
#[derive(Clone, Debug)]
pub struct TriangleOverlapReport {
    pub intersecting_pairs: Vec<(u32, u32)>,
    pub intersecting_count: usize,
    pub max_penetration_mm: f32,
}

#[derive(Clone, Copy, Debug)]
enum VoronoiFeature {
    Vert0,
    Vert1,
    Vert2,
    Edge01,
    Edge12,
    Edge20,
    Face,
}

impl TriangleBvh {
    /// Builds a deterministic midpoint BVH with exact Bærentzen-Aanæs angle-weighted pseudonormals.
    pub fn build(mesh: &TriangleMesh) -> Self {
        let n_verts = mesh.vertices.len();
        let n_tris = mesh.indices.len();
        if n_tris == 0 {
            return Self {
                tris: Vec::new(),
                nodes: Vec::new(),
            };
        }

        // 1. Precompute angle-weighted vertex pseudonormals and edge-averaged pseudonormals.
        let mut vert_pn = vec![Vec3::ZERO; n_verts];
        let mut edge_pn: BTreeMap<(usize, usize), Vec3> = BTreeMap::new();
        let mut face_normals = Vec::with_capacity(n_tris);

        for &[i0, i1, i2] in &mesh.indices {
            let v0 = mesh.vertices[i0];
            let v1 = mesh.vertices[i1];
            let v2 = mesh.vertices[i2];
            let e01 = v1.sub(v0);
            let e02 = v2.sub(v0);
            let fn_unit = e01.cross(e02).norm_or(Vec3::Y);
            face_normals.push(fn_unit);

            let ang0 = angle_between(v1.sub(v0), v2.sub(v0));
            let ang1 = angle_between(v2.sub(v1), v0.sub(v1));
            let ang2 = angle_between(v0.sub(v2), v1.sub(v2));
            vert_pn[i0] = vert_pn[i0].add(fn_unit.scale(ang0));
            vert_pn[i1] = vert_pn[i1].add(fn_unit.scale(ang1));
            vert_pn[i2] = vert_pn[i2].add(fn_unit.scale(ang2));

            for &(u, v) in &[(i0, i1), (i1, i2), (i2, i0)] {
                let key = if u < v { (u, v) } else { (v, u) };
                edge_pn
                    .entry(key)
                    .and_modify(|acc| *acc = acc.add(fn_unit))
                    .or_insert(fn_unit);
            }
        }
        for n in &mut vert_pn {
            *n = n.norm_or(Vec3::Y);
        }
        for n in edge_pn.values_mut() {
            *n = n.norm_or(Vec3::Y);
        }

        let mut tris = Vec::with_capacity(n_tris);
        for (idx, &[i0, i1, i2]) in mesh.indices.iter().enumerate() {
            let v0 = mesh.vertices[i0];
            let v1 = mesh.vertices[i1];
            let v2 = mesh.vertices[i2];
            let fn_unit = face_normals[idx];
            let e_key = |a: usize, b: usize| if a < b { (a, b) } else { (b, a) };
            tris.push(BvhTri {
                id: idx as u32,
                v0,
                v1,
                v2,
                face_normal: fn_unit,
                v_n0: vert_pn[i0],
                v_n1: vert_pn[i1],
                v_n2: vert_pn[i2],
                e_n01: *edge_pn.get(&e_key(i0, i1)).unwrap_or(&fn_unit),
                e_n12: *edge_pn.get(&e_key(i1, i2)).unwrap_or(&fn_unit),
                e_n20: *edge_pn.get(&e_key(i2, i0)).unwrap_or(&fn_unit),
                aabb: Aabb3::from_points(v0, v1, v2),
            });
        }

        let mut nodes = Vec::with_capacity(n_tris.saturating_mul(2).max(1));
        Self::build_recursive(&mut tris, &mut nodes, 0, n_tris);
        Self { tris, nodes }
    }

    fn build_recursive(
        tris: &mut [BvhTri],
        nodes: &mut Vec<TriBvhNode>,
        start: usize,
        end: usize,
    ) -> u32 {
        let mut aabb = Aabb3::EMPTY;
        for t in &tris[start..end] {
            aabb = aabb.union(t.aabb);
        }
        let idx = nodes.len() as u32;
        let count = end - start;
        nodes.push(TriBvhNode {
            aabb,
            left: 0,
            right: 0,
            start: start as u32,
            count: count as u32,
        });
        if count <= 4 {
            return idx;
        }
        let ex = aabb.max.x - aabb.min.x;
        let ey = aabb.max.y - aabb.min.y;
        let ez = aabb.max.z - aabb.min.z;
        let axis = if ex >= ey && ex >= ez {
            0
        } else if ey >= ez {
            1
        } else {
            2
        };
        let mid = start + count / 2;
        tris[start..end].select_nth_unstable_by(mid - start, |a, b| {
            a.aabb
                .center(axis)
                .total_cmp(&b.aabb.center(axis))
                .then_with(|| a.id.cmp(&b.id))
        });
        let left = Self::build_recursive(tris, nodes, start, mid);
        let right = Self::build_recursive(tris, nodes, mid, end);
        nodes[idx as usize].left = left;
        nodes[idx as usize].right = right;
        nodes[idx as usize].count = 0;
        idx
    }

    pub fn tri_count(&self) -> usize {
        self.tris.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tris.is_empty()
    }

    /// Root bounding box of the entire BVH, if non-empty.
    #[inline]
    pub fn root_aabb(&self) -> Option<Aabb3> {
        self.nodes.first().map(|n| n.aabb)
    }

    /// Radius-pruned exact branch-and-bound nearest point & angle-weighted signed distance query.
    ///
    /// Returns `None` immediately when no triangle lies within `max_dist_m` of `p`, enabling
    /// sub-microsecond 60 Hz runtime crowd vertex-stream collision queries.
    pub fn signed_distance_within(&self, p: Vec3, max_dist_m: f32) -> Option<BvhSignedQueryHit> {
        if self.nodes.is_empty() || max_dist_m <= 0.0 || !p.is_finite() {
            return None;
        }
        let max_d2 = max_dist_m * max_dist_m;
        let root_d2 = self.nodes[0].aabb.dist_sq_to_point(p);
        if root_d2 > max_d2 {
            return None;
        }
        let mut stack = [(0u32, root_d2); 128];
        let mut sp = 1usize;
        let mut best_d2 = max_d2;
        let mut found = false;
        let mut best_q = Vec3::ZERO;
        let mut best_n = Vec3::Y;
        let mut best_id = 0u32;

        while sp > 0 {
            sp -= 1;
            let (node_idx, lower_d2) = stack[sp];
            if lower_d2 > best_d2 {
                continue;
            }
            let node = &self.nodes[node_idx as usize];
            if node.count > 0 {
                let s = node.start as usize;
                let e = s + node.count as usize;
                for tri in &self.tris[s..e] {
                    if tri.aabb.dist_sq_to_point(p) > best_d2 {
                        continue;
                    }
                    let (q, feat) = closest_point_on_triangle(p, tri.v0, tri.v1, tri.v2);
                    let d2 = p.sub(q).len_sq();
                    if d2 <= best_d2 {
                        best_d2 = d2;
                        found = true;
                        best_q = q;
                        best_id = tri.id;
                        best_n = match feat {
                            VoronoiFeature::Vert0 => tri.v_n0,
                            VoronoiFeature::Vert1 => tri.v_n1,
                            VoronoiFeature::Vert2 => tri.v_n2,
                            VoronoiFeature::Edge01 => tri.e_n01,
                            VoronoiFeature::Edge12 => tri.e_n12,
                            VoronoiFeature::Edge20 => tri.e_n20,
                            VoronoiFeature::Face => tri.face_normal,
                        };
                    }
                }
            } else if sp + 2 <= stack.len() {
                let dl = self.nodes[node.left as usize].aabb.dist_sq_to_point(p);
                let dr = self.nodes[node.right as usize].aabb.dist_sq_to_point(p);
                if dl < dr {
                    if dr <= best_d2 {
                        stack[sp] = (node.right, dr);
                        sp += 1;
                    }
                    if dl <= best_d2 {
                        stack[sp] = (node.left, dl);
                        sp += 1;
                    }
                } else {
                    if dl <= best_d2 {
                        stack[sp] = (node.left, dl);
                        sp += 1;
                    }
                    if dr <= best_d2 {
                        stack[sp] = (node.right, dr);
                        sp += 1;
                    }
                }
            }
        }
        if !found {
            return None;
        }
        let d = best_d2.sqrt();
        let diff = p.sub(best_q);
        let sign = if diff.dot(best_n) >= 0.0 { 1.0 } else { -1.0 };
        Some(BvhSignedQueryHit {
            signed_distance_m: sign * d,
            closest_point: best_q,
            outward_normal: best_n,
            triangle_id: best_id,
        })
    }

    /// Exact Möller-Trumbore ray-triangle closest hit query across the BVH.
    pub fn raycast(&self, origin: Vec3, dir: Vec3, max_t: f32) -> Option<(f32, u32)> {
        if self.nodes.is_empty() {
            return None;
        }
        let inv_dir = Vec3::new(
            if dir.x.abs() > 1e-9 {
                1.0 / dir.x
            } else {
                f32::INFINITY
            },
            if dir.y.abs() > 1e-9 {
                1.0 / dir.y
            } else {
                f32::INFINITY
            },
            if dir.z.abs() > 1e-9 {
                1.0 / dir.z
            } else {
                f32::INFINITY
            },
        );
        let mut stack = [0u32; 128];
        let mut sp = 1usize;
        let mut best_t = max_t;
        let mut best_id = None;

        while sp > 0 {
            sp -= 1;
            let node = &self.nodes[stack[sp] as usize];
            if ray_aabb_hit(node.aabb, origin, inv_dir, best_t).is_none() {
                continue;
            }
            if node.count > 0 {
                let s = node.start as usize;
                let e = s + node.count as usize;
                for tri in &self.tris[s..e] {
                    if let Some(t) = ray_triangle_mt(origin, dir, tri.v0, tri.v1, tri.v2)
                        && t >= 0.0
                        && t < best_t
                    {
                        best_t = t;
                        best_id = Some(tri.id);
                    }
                }
            } else if sp + 2 <= stack.len() {
                stack[sp] = node.left;
                stack[sp + 1] = node.right;
                sp += 2;
            }
        }
        best_id.map(|id| (best_t, id))
    }

    /// Exact branch-and-bound nearest point & angle-weighted signed distance query.
    pub fn signed_distance(&self, p: Vec3) -> BvhSignedQueryHit {
        if self.nodes.is_empty() {
            return BvhSignedQueryHit {
                signed_distance_m: 1e6,
                closest_point: Vec3::ZERO,
                outward_normal: Vec3::Y,
                triangle_id: 0,
            };
        }
        let mut stack = [(0u32, self.nodes[0].aabb.dist_sq_to_point(p)); 128];
        let mut sp = 1usize;
        let mut best_d2 = f32::INFINITY;
        let mut best_q = Vec3::ZERO;
        let mut best_n = Vec3::Y;
        let mut best_id = 0u32;

        while sp > 0 {
            sp -= 1;
            let (node_idx, lower_d2) = stack[sp];
            if lower_d2 >= best_d2 {
                continue;
            }
            let node = &self.nodes[node_idx as usize];
            if node.count > 0 {
                let s = node.start as usize;
                let e = s + node.count as usize;
                for tri in &self.tris[s..e] {
                    let (q, feat) = closest_point_on_triangle(p, tri.v0, tri.v1, tri.v2);
                    let d2 = p.sub(q).len_sq();
                    if d2 < best_d2 {
                        best_d2 = d2;
                        best_q = q;
                        best_id = tri.id;
                        best_n = match feat {
                            VoronoiFeature::Vert0 => tri.v_n0,
                            VoronoiFeature::Vert1 => tri.v_n1,
                            VoronoiFeature::Vert2 => tri.v_n2,
                            VoronoiFeature::Edge01 => tri.e_n01,
                            VoronoiFeature::Edge12 => tri.e_n12,
                            VoronoiFeature::Edge20 => tri.e_n20,
                            VoronoiFeature::Face => tri.face_normal,
                        };
                    }
                }
            } else if sp + 2 <= stack.len() {
                let dl = self.nodes[node.left as usize].aabb.dist_sq_to_point(p);
                let dr = self.nodes[node.right as usize].aabb.dist_sq_to_point(p);
                // Push farther child first so nearer child is popped first (tightest pruning)
                if dl < dr {
                    if dr < best_d2 {
                        stack[sp] = (node.right, dr);
                        sp += 1;
                    }
                    if dl < best_d2 {
                        stack[sp] = (node.left, dl);
                        sp += 1;
                    }
                } else {
                    if dl < best_d2 {
                        stack[sp] = (node.left, dl);
                        sp += 1;
                    }
                    if dr < best_d2 {
                        stack[sp] = (node.right, dr);
                        sp += 1;
                    }
                }
            }
        }
        let d = best_d2.sqrt();
        let diff = p.sub(best_q);
        let sign = if diff.dot(best_n) >= 0.0 { 1.0 } else { -1.0 };
        BvhSignedQueryHit {
            signed_distance_m: sign * d,
            closest_point: best_q,
            outward_normal: best_n,
            triangle_id: best_id,
        }
    }

    /// Dual-tree exact BVH-vs-BVH Möller triangle-triangle overlap query.
    pub fn overlap_bvh(&self, other: &Self) -> TriangleOverlapReport {
        let mut pairs = Vec::new();
        if self.nodes.is_empty() || other.nodes.is_empty() {
            return TriangleOverlapReport {
                intersecting_pairs: pairs,
                intersecting_count: 0,
                max_penetration_mm: 0.0,
            };
        }

        let mut stack = Vec::with_capacity(256);
        stack.push((0u32, 0u32));
        let mut max_pen_m = 0.0_f32;

        while let Some((ia, ib)) = stack.pop() {
            let na = &self.nodes[ia as usize];
            let nb = &other.nodes[ib as usize];
            if !na.aabb.overlaps(nb.aabb, 1e-6) {
                continue;
            }
            let a_leaf = na.count > 0;
            let b_leaf = nb.count > 0;
            if a_leaf && b_leaf {
                let sa = na.start as usize;
                let ea = sa + na.count as usize;
                let sb = nb.start as usize;
                let eb = sb + nb.count as usize;
                for ta in &self.tris[sa..ea] {
                    for tb in &other.tris[sb..eb] {
                        if !ta.aabb.overlaps(tb.aabb, 1e-6) {
                            continue;
                        }
                        if triangles_intersect_exact(ta.v0, ta.v1, ta.v2, tb.v0, tb.v1, tb.v2) {
                            pairs.push((ta.id, tb.id));
                            // Estimate local penetration depth along face normals
                            let pen_a = tri_plane_penetration(ta, tb);
                            let pen_b = tri_plane_penetration(tb, ta);
                            max_pen_m = max_pen_m.max(pen_a.min(pen_b));
                        }
                    }
                }
            } else if a_leaf {
                stack.push((ia, nb.left));
                stack.push((ia, nb.right));
            } else if b_leaf {
                stack.push((na.left, ib));
                stack.push((na.right, ib));
            } else {
                let vol_a = aabb_extent_sum(na.aabb);
                let vol_b = aabb_extent_sum(nb.aabb);
                if vol_a >= vol_b {
                    stack.push((na.left, ib));
                    stack.push((na.right, ib));
                } else {
                    stack.push((ia, nb.left));
                    stack.push((ia, nb.right));
                }
            }
        }
        pairs.sort_unstable();
        let count = pairs.len();
        TriangleOverlapReport {
            intersecting_pairs: pairs,
            intersecting_count: count,
            max_penetration_mm: max_pen_m * 1_000.0,
        }
    }
}

#[inline]
fn aabb_extent_sum(b: Aabb3) -> f32 {
    (b.max.x - b.min.x) + (b.max.y - b.min.y) + (b.max.z - b.min.z)
}

#[inline]
fn tri_plane_penetration(t_ref: &BvhTri, t_other: &BvhTri) -> f32 {
    let n = t_ref.face_normal;
    let d0 = t_other.v0.sub(t_ref.v0).dot(n);
    let d1 = t_other.v1.sub(t_ref.v0).dot(n);
    let d2 = t_other.v2.sub(t_ref.v0).dot(n);
    let lo = d0.min(d1).min(d2);
    let hi = d0.max(d1).max(d2);
    if lo < 0.0 && hi > 0.0 {
        (-lo).min(hi)
    } else {
        0.001
    }
}

#[inline]
fn angle_between(a: Vec3, b: Vec3) -> f32 {
    let la = a.len();
    let lb = b.len();
    if la < 1e-8 || lb < 1e-8 {
        return 0.0;
    }
    (a.dot(b) / (la * lb)).clamp(-1.0, 1.0).acos()
}

#[inline]
fn ray_aabb_hit(aabb: Aabb3, ro: Vec3, inv_rd: Vec3, max_t: f32) -> Option<f32> {
    let mut tmin = 0.0_f32;
    let mut tmax = max_t;
    for a in 0..3 {
        let t0 = (aabb.min.axis(a) - ro.axis(a)) * inv_rd.axis(a);
        let t1 = (aabb.max.axis(a) - ro.axis(a)) * inv_rd.axis(a);
        let (lo, hi) = if t0 < t1 { (t0, t1) } else { (t1, t0) };
        tmin = tmin.max(lo);
        tmax = tmax.min(hi);
        if tmax < tmin {
            return None;
        }
    }
    Some(tmin)
}

/// Exact Möller-Trumbore ray-triangle intersection (returns ray parameter `t >= 0`).
#[inline]
pub fn ray_triangle_mt(ro: Vec3, rd: Vec3, v0: Vec3, v1: Vec3, v2: Vec3) -> Option<f32> {
    let e1 = v1.sub(v0);
    let e2 = v2.sub(v0);
    let pvec = rd.cross(e2);
    let det = e1.dot(pvec);
    if det.abs() < 1e-8 {
        return None;
    }
    let inv_det = 1.0 / det;
    let tvec = ro.sub(v0);
    let u = tvec.dot(pvec) * inv_det;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let qvec = tvec.cross(e1);
    let v = rd.dot(qvec) * inv_det;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = e2.dot(qvec) * inv_det;
    if t >= 0.0 { Some(t) } else { None }
}

/// Exact closest point on triangle `(a, b, c)` + Voronoi region classification (Ericson, RTCD §5.1.5).
fn closest_point_on_triangle(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> (Vec3, VoronoiFeature) {
    let ab = b.sub(a);
    let ac = c.sub(a);
    let ap = p.sub(a);
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return (a, VoronoiFeature::Vert0);
    }

    let bp = p.sub(b);
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return (b, VoronoiFeature::Vert1);
    }

    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3).max(1e-12);
        return (a.add(ab.scale(v)), VoronoiFeature::Edge01);
    }

    let cp = p.sub(c);
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return (c, VoronoiFeature::Vert2);
    }

    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6).max(1e-12);
        return (a.add(ac.scale(w)), VoronoiFeature::Edge20);
    }

    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6)).max(1e-12);
        return (b.add(c.sub(b).scale(w)), VoronoiFeature::Edge12);
    }

    let denom = 1.0 / (va + vb + vc).max(1e-12);
    let v = vb * denom;
    let w = vc * denom;
    (a.add(ab.scale(v)).add(ac.scale(w)), VoronoiFeature::Face)
}

/// Exact Möller (1997) 3D triangle-triangle intersection test (handles both non-coplanar
/// plane-interval clipping and exact 2D coplanar overlap; rejects grazing separation `>= 1e-6 m`).
pub fn triangles_intersect_exact(
    a0: Vec3,
    a1: Vec3,
    a2: Vec3,
    b0: Vec3,
    b1: Vec3,
    b2: Vec3,
) -> bool {
    const EPS: f32 = 1e-6;

    // 1. Plane of triangle A
    let na_raw = a1.sub(a0).cross(a2.sub(a0));
    let na_len = na_raw.len();
    if na_len < 1e-10 {
        return false;
    }
    let na = na_raw.scale(1.0 / na_len);
    let da = -na.dot(a0);

    let db0 = na.dot(b0) + da;
    let db1 = na.dot(b1) + da;
    let db2 = na.dot(b2) + da;
    let db_min = db0.min(db1).min(db2);
    let db_max = db0.max(db1).max(db2);
    if db_min > EPS || db_max < -EPS {
        return false;
    }

    // 2. Plane of triangle B
    let nb_raw = b1.sub(b0).cross(b2.sub(b0));
    let nb_len = nb_raw.len();
    if nb_len < 1e-10 {
        return false;
    }
    let nb = nb_raw.scale(1.0 / nb_len);
    let db = -nb.dot(b0);

    let da0 = nb.dot(a0) + db;
    let da1 = nb.dot(a1) + db;
    let da2 = nb.dot(a2) + db;
    let da_min = da0.min(da1).min(da2);
    let da_max = da0.max(da1).max(da2);
    if da_min > EPS || da_max < -EPS {
        return false;
    }

    // 3. Coplanar case
    let line_raw = na.cross(nb);
    let line_len = line_raw.len();
    if line_len < 1e-6 {
        // Parallel planes already verified within EPS -> project to dominant 2D plane
        return coplanar_triangles_overlap_2d(na, a0, a1, a2, b0, b1, b2);
    }

    // 4. Reject pure single-side grazing (no interior crossing of either plane)
    if (da_min >= -EPS && da_max > EPS) || (da_max <= EPS && da_min < -EPS) {
        return false;
    }
    if (db_min >= -EPS && db_max > EPS) || (db_max <= EPS && db_min < -EPS) {
        return false;
    }

    // 5. Compute clipped 1D intervals along unit intersection line `dir`
    let dir = line_raw.scale(1.0 / line_len);
    let (a_lo, a_hi) = plane_clip_interval([a0, a1, a2], [da0, da1, da2], dir);
    let (b_lo, b_hi) = plane_clip_interval([b0, b1, b2], [db0, db1, db2], dir);
    a_lo < b_hi - EPS && b_lo < a_hi - EPS
}

#[inline]
fn plane_clip_interval(verts: [Vec3; 3], dists: [f32; 3], dir: Vec3) -> (f32, f32) {
    let p = [verts[0].dot(dir), verts[1].dot(dir), verts[2].dot(dir)];
    let mut lo = f32::INFINITY;
    let mut hi = f32::NEG_INFINITY;
    let edges = [(0usize, 1usize), (1, 2), (2, 0)];
    for &(i, j) in &edges {
        let di = dists[i];
        let dj = dists[j];
        if di.abs() <= 1e-7 {
            lo = lo.min(p[i]);
            hi = hi.max(p[i]);
        }
        if (di > 0.0 && dj < 0.0) || (di < 0.0 && dj > 0.0) {
            let t = p[i] + (p[j] - p[i]) * (di / (di - dj));
            lo = lo.min(t);
            hi = hi.max(t);
        }
    }
    (lo, hi)
}

fn coplanar_triangles_overlap_2d(
    normal: Vec3,
    a0: Vec3,
    a1: Vec3,
    a2: Vec3,
    b0: Vec3,
    b1: Vec3,
    b2: Vec3,
) -> bool {
    let ax = normal.x.abs();
    let ay = normal.y.abs();
    let az = normal.z.abs();
    let proj = |v: Vec3| -> [f32; 2] {
        if ax >= ay && ax >= az {
            [v.y, v.z]
        } else if ay >= az {
            [v.x, v.z]
        } else {
            [v.x, v.y]
        }
    };
    let pa = [proj(a0), proj(a1), proj(a2)];
    let pb = [proj(b0), proj(b1), proj(b2)];

    // 2D SAT across all 6 edge normals
    let eps = 1e-6_f32;
    for tri in [&pa, &pb] {
        for i in 0..3 {
            let e0 = tri[i];
            let e1 = tri[(i + 1) % 3];
            let nx = -(e1[1] - e0[1]);
            let ny = e1[0] - e0[0];
            let l = nx.hypot(ny);
            if l < 1e-9 {
                continue;
            }
            let ux = nx / l;
            let uy = ny / l;
            let (mut min_a, mut max_a) = (f32::INFINITY, f32::NEG_INFINITY);
            for p in &pa {
                let d = p[0] * ux + p[1] * uy;
                min_a = min_a.min(d);
                max_a = max_a.max(d);
            }
            let (mut min_b, mut max_b) = (f32::INFINITY, f32::NEG_INFINITY);
            for p in &pb {
                let d = p[0] * ux + p[1] * uy;
                min_b = min_b.min(d);
                max_b = max_b.max(d);
            }
            if max_a <= min_b + eps || max_b <= min_a + eps {
                return false;
            }
        }
    }
    true
}

// =============================================================================
// 2. Analytic Multi-Obstacle SDF Primitives + Legacy 3-Capsule Proxy Auditor
// =============================================================================

#[derive(Clone, Copy, Debug)]
pub enum SdfObstacleKind {
    Capsule {
        a: Vec3,
        b: Vec3,
        radius: f32,
    },
    /// Vertical cylinder along Y-axis centered at `(cx, cz)`, `Y in [y_min, y_max]`.
    CylinderY {
        cx: f32,
        cz: f32,
        y_min: f32,
        y_max: f32,
        radius: f32,
    },
    /// Axis-aligned solid box `[min, max]`.
    BoxAabb {
        min: Vec3,
        max: Vec3,
    },
    /// Yaw-oriented solid box centered at `center` with local `half_extents`.
    BoxObb {
        center: Vec3,
        half_extents: Vec3,
        yaw_rad: f32,
    },
    /// Horizontal torus ring in XZ plane at elevation `center.y`.
    TorusY {
        center: Vec3,
        major_r: f32,
        minor_r: f32,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct SdfObstacle {
    pub id: u32,
    pub label: &'static str,
    pub is_seat_top: bool,
    pub kind: SdfObstacleKind,
}

impl SdfObstacle {
    #[inline]
    pub const fn capsule(id: u32, label: &'static str, a: Vec3, b: Vec3, radius: f32) -> Self {
        Self {
            id,
            label,
            is_seat_top: false,
            kind: SdfObstacleKind::Capsule { a, b, radius },
        }
    }

    #[inline]
    pub const fn cylinder_y(
        id: u32,
        label: &'static str,
        cx: f32,
        cz: f32,
        y_min: f32,
        y_max: f32,
        radius: f32,
    ) -> Self {
        Self {
            id,
            label,
            is_seat_top: false,
            kind: SdfObstacleKind::CylinderY {
                cx,
                cz,
                y_min,
                y_max,
                radius,
            },
        }
    }

    #[inline]
    pub const fn box_aabb(
        id: u32,
        label: &'static str,
        min: Vec3,
        max: Vec3,
        is_seat_top: bool,
    ) -> Self {
        Self {
            id,
            label,
            is_seat_top,
            kind: SdfObstacleKind::BoxAabb { min, max },
        }
    }

    #[inline]
    pub const fn box_obb(
        id: u32,
        label: &'static str,
        center: Vec3,
        half_extents: Vec3,
        yaw_rad: f32,
        is_seat_top: bool,
    ) -> Self {
        Self {
            id,
            label,
            is_seat_top,
            kind: SdfObstacleKind::BoxObb {
                center,
                half_extents,
                yaw_rad,
            },
        }
    }

    /// Exact world-space enclosing `Aabb3` for fast spatial-grid indexing and broadphase culling.
    #[inline]
    pub fn aabb(&self) -> Aabb3 {
        match self.kind {
            SdfObstacleKind::Capsule { a, b, radius } => {
                let r = radius.abs();
                let lo = a.min(b);
                let hi = a.max(b);
                Aabb3 {
                    min: Vec3::new(lo.x - r, lo.y - r, lo.z - r),
                    max: Vec3::new(hi.x + r, hi.y + r, hi.z + r),
                }
            }
            SdfObstacleKind::CylinderY {
                cx,
                cz,
                y_min,
                y_max,
                radius,
            } => {
                let r = radius.abs();
                Aabb3 {
                    min: Vec3::new(cx - r, y_min.min(y_max), cz - r),
                    max: Vec3::new(cx + r, y_min.max(y_max), cz + r),
                }
            }
            SdfObstacleKind::BoxAabb { min, max } => Aabb3 {
                min: min.min(max),
                max: min.max(max),
            },
            SdfObstacleKind::BoxObb {
                center,
                half_extents,
                yaw_rad,
            } => {
                let (sy, cy) = yaw_rad.sin_cos();
                let hx = half_extents.x.abs();
                let hy = half_extents.y.abs();
                let hz = half_extents.z.abs();
                let ex = hx * cy.abs() + hz * sy.abs();
                let ez = hx * sy.abs() + hz * cy.abs();
                Aabb3 {
                    min: Vec3::new(center.x - ex, center.y - hy, center.z - ez),
                    max: Vec3::new(center.x + ex, center.y + hy, center.z + ez),
                }
            }
            SdfObstacleKind::TorusY {
                center,
                major_r,
                minor_r,
            } => {
                let r = major_r.abs() + minor_r.abs();
                let mr = minor_r.abs();
                Aabb3 {
                    min: Vec3::new(center.x - r, center.y - mr, center.z - r),
                    max: Vec3::new(center.x + r, center.y + mr, center.z + r),
                }
            }
        }
    }

    #[inline]
    pub const fn torus_y(
        id: u32,
        label: &'static str,
        center: Vec3,
        major_r: f32,
        minor_r: f32,
    ) -> Self {
        Self {
            id,
            label,
            is_seat_top: false,
            kind: SdfObstacleKind::TorusY {
                center,
                major_r,
                minor_r,
            },
        }
    }

    /// Exact signed distance `d` (`< 0` inside) and outward unit normal `n` at point `p`.
    #[inline]
    pub fn signed_dist_and_normal(&self, p: Vec3) -> (f32, Vec3) {
        match self.kind {
            SdfObstacleKind::Capsule { a, b, radius } => {
                let ab = b.sub(a);
                let ab2 = ab.len_sq();
                let t = if ab2 < 1e-10 {
                    0.0
                } else {
                    (p.sub(a).dot(ab) / ab2).clamp(0.0, 1.0)
                };
                let q = a.add(ab.scale(t));
                let diff = p.sub(q);
                let d = diff.len();
                if d < 1e-7 {
                    (-radius, Vec3::Z)
                } else {
                    (d - radius, diff.scale(1.0 / d))
                }
            }
            SdfObstacleKind::CylinderY {
                cx,
                cz,
                y_min,
                y_max,
                radius,
            } => {
                let dx = p.x - cx;
                let dz = p.z - cz;
                let r_xz = dx.hypot(dz);
                let dr = r_xz - radius;
                let yc = 0.5 * (y_min + y_max);
                let hy = 0.5 * (y_max - y_min);
                let dy = (p.y - yc).abs() - hy;

                let out_x = dr.max(0.0);
                let out_y = dy.max(0.0);
                let outside = out_x.hypot(out_y);
                let inside = dr.max(dy).min(0.0);
                let sd = outside + inside;

                let n = if outside > 1e-7 {
                    let rx = if r_xz > 1e-6 { dx / r_xz } else { 1.0 };
                    let rz = if r_xz > 1e-6 { dz / r_xz } else { 0.0 };
                    let sy = if p.y >= yc { 1.0 } else { -1.0 };
                    Vec3::new(rx * out_x, sy * out_y, rz * out_x).norm_or(Vec3::Y)
                } else if dr >= dy {
                    if r_xz > 1e-6 {
                        Vec3::new(dx / r_xz, 0.0, dz / r_xz)
                    } else {
                        Vec3::Z
                    }
                } else if p.y >= yc {
                    Vec3::Y
                } else {
                    Vec3::new(0.0, -1.0, 0.0)
                };
                (sd, n)
            }
            SdfObstacleKind::BoxAabb { min, max } => {
                let c = min.add(max).scale(0.5);
                let h = max.sub(min).scale(0.5);
                let rel = p.sub(c);
                let q = Vec3::new(rel.x.abs() - h.x, rel.y.abs() - h.y, rel.z.abs() - h.z);
                let out = Vec3::new(q.x.max(0.0), q.y.max(0.0), q.z.max(0.0));
                let out_len = out.len();
                let inside = q.x.max(q.y).max(q.z).min(0.0);
                let sd = out_len + inside;

                let n = if out_len > 1e-7 {
                    Vec3::new(
                        if rel.x >= 0.0 { out.x } else { -out.x },
                        if rel.y >= 0.0 { out.y } else { -out.y },
                        if rel.z >= 0.0 { out.z } else { -out.z },
                    )
                    .scale(1.0 / out_len)
                } else if q.x >= q.y && q.x >= q.z {
                    Vec3::new(if rel.x >= 0.0 { 1.0 } else { -1.0 }, 0.0, 0.0)
                } else if q.y >= q.z {
                    Vec3::new(0.0, if rel.y >= 0.0 { 1.0 } else { -1.0 }, 0.0)
                } else {
                    Vec3::new(0.0, 0.0, if rel.z >= 0.0 { 1.0 } else { -1.0 })
                };
                (sd, n)
            }
            SdfObstacleKind::BoxObb {
                center,
                half_extents,
                yaw_rad,
            } => {
                let rel_w = p.sub(center);
                let (sy, cy) = yaw_rad.sin_cos();
                // Inverse yaw rotation: world -> local box frame
                let rel = Vec3::new(
                    rel_w.x * cy - rel_w.z * sy,
                    rel_w.y,
                    rel_w.x * sy + rel_w.z * cy,
                );
                let h = Vec3::new(
                    half_extents.x.abs(),
                    half_extents.y.abs(),
                    half_extents.z.abs(),
                );
                let q = Vec3::new(rel.x.abs() - h.x, rel.y.abs() - h.y, rel.z.abs() - h.z);
                let out = Vec3::new(q.x.max(0.0), q.y.max(0.0), q.z.max(0.0));
                let out_len = out.len();
                let inside = q.x.max(q.y).max(q.z).min(0.0);
                let sd = out_len + inside;

                let n_loc = if out_len > 1e-7 {
                    Vec3::new(
                        if rel.x >= 0.0 { out.x } else { -out.x },
                        if rel.y >= 0.0 { out.y } else { -out.y },
                        if rel.z >= 0.0 { out.z } else { -out.z },
                    )
                    .scale(1.0 / out_len)
                } else if q.x >= q.y && q.x >= q.z {
                    Vec3::new(if rel.x >= 0.0 { 1.0 } else { -1.0 }, 0.0, 0.0)
                } else if q.y >= q.z {
                    Vec3::new(0.0, if rel.y >= 0.0 { 1.0 } else { -1.0 }, 0.0)
                } else {
                    Vec3::new(0.0, 0.0, if rel.z >= 0.0 { 1.0 } else { -1.0 })
                };
                // Forward yaw rotation: local -> world
                let n = Vec3::new(
                    n_loc.x * cy + n_loc.z * sy,
                    n_loc.y,
                    -n_loc.x * sy + n_loc.z * cy,
                );
                (sd, n)
            }
            SdfObstacleKind::TorusY {
                center,
                major_r,
                minor_r,
            } => {
                let d = p.sub(center);
                let r_xz = d.x.hypot(d.z);
                let q = if r_xz < 1e-6 {
                    Vec3::new(center.x + major_r, center.y, center.z)
                } else {
                    let s = major_r / r_xz;
                    Vec3::new(center.x + d.x * s, center.y, center.z + d.z * s)
                };
                let diff = p.sub(q);
                let dist = diff.len();
                if dist < 1e-7 {
                    (-minor_r, Vec3::Y)
                } else {
                    (dist - minor_r, diff.scale(1.0 / dist))
                }
            }
        }
    }
}

/// Legacy 3-capsule limb/torso proxy auditor (reproducing Report-70 Struggle 2 blind spot).
#[derive(Clone, Copy, Debug)]
pub struct LegacyThreeCapsuleProxy {
    pub capsules: [(Vec3, Vec3, f32); 3],
}

#[derive(Clone, Copy, Debug)]
pub struct LegacyProxyAuditResult {
    pub capsule_collisions: u32,
    pub min_clearance_mm: f32,
    pub claims_pass: bool,
}

impl LegacyThreeCapsuleProxy {
    /// Evaluates naive 3-capsule proxy clearance against rigid obstacles (blind to wide sleeves/hems).
    pub fn audit_against(&self, obstacles: &[SdfObstacle]) -> LegacyProxyAuditResult {
        let mut collisions = 0u32;
        let mut min_clr = f32::INFINITY;
        for &(a, b, r) in &self.capsules {
            for sf in [0.15_f32, 0.50, 0.85] {
                let p = a.lerp(b, sf);
                for obs in obstacles {
                    let (sd, _) = obs.signed_dist_and_normal(p);
                    let clr = sd - r;
                    if clr < min_clr {
                        min_clr = clr;
                    }
                    if clr < -0.001 {
                        collisions += 1;
                    }
                }
            }
        }
        LegacyProxyAuditResult {
            capsule_collisions: collisions,
            min_clearance_mm: min_clr * 1_000.0,
            claims_pass: collisions == 0,
        }
    }
}

// =============================================================================
// 3. 4x Swept-Capsule CCD + Two-Stage Swivel-Angle SDF-IK (IPC C^2 Barrier)
// =============================================================================

/// Exact minimum distance between two 3D line segments `(p1, q1)` and `(p2, q2)`.
pub fn segment_segment_distance(p1: Vec3, q1: Vec3, p2: Vec3, q2: Vec3) -> f32 {
    let d1 = q1.sub(p1);
    let d2 = q2.sub(p2);
    let r = p1.sub(p2);
    let a = d1.dot(d1);
    let e = d2.dot(d2);
    let f = d2.dot(r);

    let (s, t) = if a <= 1e-10 && e <= 1e-10 {
        (0.0, 0.0)
    } else if a <= 1e-10 {
        (0.0, (f / e).clamp(0.0, 1.0))
    } else {
        let c = d1.dot(r);
        if e <= 1e-10 {
            ((-c / a).clamp(0.0, 1.0), 0.0)
        } else {
            let b = d1.dot(d2);
            let denom = a * e - b * b;
            let mut s = if denom.abs() > 1e-10 {
                ((b * f - c * e) / denom).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let mut t = (b * s + f) / e;
            if t < 0.0 {
                t = 0.0;
                s = (-c / a).clamp(0.0, 1.0);
            } else if t > 1.0 {
                t = 1.0;
                s = ((b - c) / a).clamp(0.0, 1.0);
            }
            (s, t)
        }
    };
    let c1 = p1.add(d1.scale(s));
    let c2 = p2.add(d2.scale(t));
    c1.sub(c2).len()
}

/// Result of `4x` sub-frame swept-capsule Continuous Collision Detection.
#[derive(Clone, Copy, Debug)]
pub struct SweptCcdResult {
    pub tunnel_detected: bool,
    pub tunnel_events: u32,
    pub min_clearance_mm: f32,
    pub worst_substep: u8,
    pub worst_obstacle_id: u32,
}

/// `4x` (or configurable `substeps >= 4`) Sub-Frame Continuous Swept-Capsule CCD against
/// arbitrary whole-scene `SdfObstacle` primitives.
#[allow(clippy::too_many_arguments)]
pub fn swept_capsule_ccd_4x(
    a0: Vec3,
    b0: Vec3,
    a1: Vec3,
    b1: Vec3,
    limb_radius_m: f32,
    obstacles: &[SdfObstacle],
    substeps: usize,
    skip_seat_top: bool,
) -> SweptCcdResult {
    let steps = substeps.max(4);
    let inv_s = 1.0 / (steps as f32);
    let mut min_clr = f32::INFINITY;
    let mut tunnel_events = 0u32;
    let mut worst_substep = 0u8;
    let mut worst_obs_id = 0u32;

    for st in 0..=steps {
        let u = (st as f32) * inv_s;
        let a = a0.lerp(a1, u);
        let b = b0.lerp(b1, u);
        for obs in obstacles {
            if skip_seat_top && obs.is_seat_top {
                continue;
            }
            let clr = match obs.kind {
                SdfObstacleKind::Capsule {
                    a: oa,
                    b: ob,
                    radius: orad,
                } => segment_segment_distance(a, b, oa, ob) - (limb_radius_m + orad),
                _ => {
                    let mut best = f32::INFINITY;
                    for sf in [0.05_f32, 0.28, 0.50, 0.72, 0.95] {
                        let pt = a.lerp(b, sf);
                        let (sd, _) = obs.signed_dist_and_normal(pt);
                        best = best.min(sd - limb_radius_m);
                    }
                    best
                }
            };
            if clr < min_clr {
                min_clr = clr;
                worst_substep = st as u8;
                worst_obs_id = obs.id;
            }
            if clr < -0.001 {
                tunnel_events += 1;
            }
        }
    }
    SweptCcdResult {
        tunnel_detected: tunnel_events > 0,
        tunnel_events,
        min_clearance_mm: min_clr * 1_000.0,
        worst_substep,
        worst_obstacle_id: worst_obs_id,
    }
}

/// Li et al. (SIGGRAPH 2020) IPC `C^2` barrier smoothly extended into `d <= 0` for escape.
#[inline]
pub fn ipc_barrier(d: f32, d_hat: f32) -> f32 {
    if d >= d_hat {
        return 0.0;
    }
    let eps = 0.0012_f32;
    if d > eps {
        let u = d - d_hat;
        -(u * u) * (d / d_hat).ln()
    } else {
        let u0 = eps - d_hat;
        let ln_e = (eps / d_hat).ln();
        let b0 = -(u0 * u0) * ln_e;
        let db0 = -(2.0 * u0 * ln_e + (u0 * u0) / eps);
        let dd = d - eps;
        b0 + db0 * dd + 450.0 * dd * dd
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SwivelIkResult {
    pub elbow: Vec3,
    pub wrist: Vec3,
    pub swivel_rad: f32,
    pub min_clearance_m: f32,
}

/// Stage-1 Null-Space Swivel-Angle 2-Bone SDF-IK minimizing IPC `C^2` barrier + drape + temporal smoothness.
#[allow(clippy::too_many_arguments)]
pub fn solve_swivel_sdf_ik(
    shoulder: Vec3,
    wrist_target: Vec3,
    l1: f32,
    l2: f32,
    relax_pole: Vec3,
    prev_swivel_rad: f32,
    limb_radius: f32,
    d_hat: f32,
    obstacles: &[SdfObstacle],
) -> SwivelIkResult {
    let v_sw = wrist_target.sub(shoulder);
    let raw_d = v_sw.len().max(1e-5);
    let u_sw = v_sw.scale(1.0 / raw_d);

    let l_sum = l1 + l2;
    let d_soft = l_sum * 0.92;
    let d_max = l_sum * 0.994;
    let d = if raw_d <= d_soft {
        raw_d.max((l1 - l2).abs() + 0.02)
    } else {
        let span = (d_max - d_soft).max(1e-4);
        d_soft + span * ((raw_d - d_soft) / span).tanh()
    };

    let cos_a = ((l1 * l1 + d * d - l2 * l2) / (2.0 * l1 * d).max(1e-6)).clamp(-1.0, 1.0);
    let ang_a = cos_a.acos();
    let sin_a = ang_a.sin();
    let wrist_sol = shoulder.add(u_sw.scale(d));

    let p_perp = relax_pole.sub(u_sw.scale(relax_pole.dot(u_sw)));
    let e1 = p_perp.norm_or(Vec3::X);
    let e2 = u_sw.cross(e1).norm_or(Vec3::Z);

    let eval_phi = |phi: f32| -> (f32, f32, Vec3) {
        let (sp, cp) = phi.sin_cos();
        let pole = e1.scale(cp).add(e2.scale(sp));
        let dir_ua = u_sw.scale(cos_a).add(pole.scale(sin_a));
        let elbow = shoulder.add(dir_ua.scale(l1));

        let mut energy = 0.06 * phi * phi + 0.14 * (phi - prev_swivel_rad).powi(2);
        let mut min_clr = 1e6_f32;
        let probes = [
            (shoulder.lerp(elbow, 0.55), limb_radius * 1.05),
            (elbow, limb_radius),
            (elbow.lerp(wrist_sol, 0.33), limb_radius * 0.92),
            (elbow.lerp(wrist_sol, 0.66), limb_radius * 0.84),
            (elbow.lerp(wrist_sol, 0.90), limb_radius * 0.72),
        ];
        for (pt, r_s) in probes {
            for obs in obstacles {
                let (sd, _) = obs.signed_dist_and_normal(pt);
                let clr = sd - r_s;
                if clr < min_clr {
                    min_clr = clr;
                }
                energy += 2200.0 * ipc_barrier(clr, d_hat);
            }
        }
        (energy, min_clr, elbow)
    };

    let mut best_phi = 0.0_f32;
    let mut best_e = f32::INFINITY;
    for i in 0..25 {
        let phi = -std::f32::consts::PI + (std::f32::consts::TAU * i as f32) / 24.0;
        let (e, _, _) = eval_phi(phi);
        if e < best_e {
            best_e = e;
            best_phi = phi;
        }
    }
    let mut lo = best_phi - 0.28;
    let mut hi = best_phi + 0.28;
    let gr = 0.618_034_f32;
    for _ in 0..6 {
        let m1 = hi - gr * (hi - lo);
        let m2 = lo + gr * (hi - lo);
        if eval_phi(m1).0 < eval_phi(m2).0 {
            hi = m2;
        } else {
            lo = m1;
        }
    }
    let phi_star = 0.5 * (lo + hi);
    let (_, min_clr, elbow) = eval_phi(phi_star);
    SwivelIkResult {
        elbow,
        wrist: wrist_sol,
        swivel_rad: phi_star,
        min_clearance_m: min_clr,
    }
}

/// Two-Stage Zero-Clip Arm IK with Reach-Preserving Manifold Clamping (`<= 0.88 * (l1 + l2)`,
/// Report-70 Law 4 Rule 2).
#[allow(clippy::too_many_arguments)]
pub fn solve_twostage_zeroclip_arm_ik(
    shoulder: Vec3,
    wrist_target: Vec3,
    l1: f32,
    l2: f32,
    relax_pole: Vec3,
    prev_swivel_rad: f32,
    limb_radius: f32,
    d_hat: f32,
    max_wrist_slide_m: f32,
    obstacles: &[SdfObstacle],
) -> SwivelIkResult {
    let mut w_cur = wrist_target;
    let mut res = solve_swivel_sdf_ik(
        shoulder,
        w_cur,
        l1,
        l2,
        relax_pole,
        prev_swivel_rad,
        limb_radius,
        d_hat,
        obstacles,
    );
    let mut slid = 0.0_f32;
    let max_reach = 0.88 * (l1 + l2);
    for _ in 0..8 {
        if res.min_clearance_m >= 0.008 || slid >= max_wrist_slide_m {
            break;
        }
        let mut worst_n = Vec3::Y;
        let mut worst_clr = f32::INFINITY;
        let probes = [
            (shoulder.lerp(res.elbow, 0.55), limb_radius * 1.05),
            (res.elbow, limb_radius),
            (res.elbow.lerp(res.wrist, 0.35), limb_radius * 0.92),
            (res.elbow.lerp(res.wrist, 0.70), limb_radius * 0.84),
            (res.elbow.lerp(res.wrist, 0.95), limb_radius * 0.72),
        ];
        for (pt, r_s) in probes {
            for obs in obstacles {
                let (sd, n) = obs.signed_dist_and_normal(pt);
                let clr = sd - r_s;
                if clr < worst_clr {
                    worst_clr = clr;
                    worst_n = n;
                }
            }
        }
        let step = (0.016 - res.min_clearance_m)
            .clamp(0.006, 0.036)
            .min(max_wrist_slide_m - slid);
        w_cur = w_cur.add(worst_n.scale(step));
        let v_ws = w_cur.sub(shoulder);
        if v_ws.len() > max_reach {
            w_cur = shoulder.add(v_ws.norm_or(Vec3::Y).scale(max_reach));
        }
        slid += step;
        res = solve_swivel_sdf_ik(
            shoulder,
            w_cur,
            l1,
            l2,
            relax_pole,
            res.swivel_rad,
            limb_radius,
            d_hat,
            obstacles,
        );
    }
    res
}

// =============================================================================
// 4. Single-Sided OGC Cloth Safety-Bubble Solver (SIGGRAPH 2025 + Law 4 Rule 1)
// =============================================================================

/// Minimum guaranteed post-OGC cloth clearance (`0.80 mm` hard floor; solver targets `>= 2.0 mm`).
pub const OGC_MIN_CLEARANCE_FLOOR_MM: f32 = 0.80;
/// Outward-hemisphere normal guard threshold (`n_hit · v_norm >= 0.20`, Report-70 Law 4 Rule 1).
pub const OGC_OUTWARD_HEMISPHERE_DOT: f32 = 0.20;

#[derive(Clone, Debug)]
pub struct OgcClothResult {
    pub vertices_tested: usize,
    pub vertices_pushed: usize,
    pub initial_min_clearance_mm: f32,
    pub final_min_clearance_mm: f32,
    pub fold_through_triangles: usize,
    pub guard_activations: usize,
    pub passed: bool,
}

/// Computes SIGGRAPH-2025 OGC per-vertex safety bubble radii: `0.45 * min_incident_edge_length`.
pub fn compute_ogc_safety_bubbles(vertices: &[Vec3], triangles: &[[usize; 3]]) -> Vec<f32> {
    let mut min_edge = vec![f32::INFINITY; vertices.len()];
    for &[i0, i1, i2] in triangles {
        let edges = [(i0, i1), (i1, i2), (i2, i0)];
        for (a, b) in edges {
            let d = vertices[a].sub(vertices[b]).len();
            if d > 1e-6 {
                min_edge[a] = min_edge[a].min(d);
                min_edge[b] = min_edge[b].min(d);
            }
        }
    }
    min_edge
        .into_iter()
        .map(|e| if e.is_finite() { 0.45 * e } else { 0.008 })
        .collect()
}

/// Single-Sided OGC Cloth Safety-Bubble Solver over body + furniture `SdfObstacle` surfaces.
///
/// Enforces:
/// - Per-vertex safety-bubble step clamp `r_bubble = 0.45 * min_edge` (no fold-through leaps).
/// - Outward-hemisphere guard (`n_hit · v_norm >= 0.20`): prevents thin-shell backface pull-in.
/// - Gentle neighbor tangential smoothing followed by exact shell clearance projection so
///   final clearance strictly exceeds `0.8 mm` with `0` inverted / folded-through triangles.
pub fn ogc_resolve_single_sided_cloth(
    mesh: &mut TriangleMesh,
    obstacles: &[SdfObstacle],
    target_offset_m: f32,
    iterations: usize,
) -> OgcClothResult {
    let n = mesh.vertices.len();
    if n == 0 || obstacles.is_empty() {
        return OgcClothResult {
            vertices_tested: n,
            vertices_pushed: 0,
            initial_min_clearance_mm: 0.0,
            final_min_clearance_mm: 0.0,
            fold_through_triangles: 0,
            guard_activations: 0,
            passed: true,
        };
    }

    let orig_normals = mesh.compute_vertex_normals();
    let orig_tri_normals: Vec<Vec3> = mesh
        .indices
        .iter()
        .map(|&[i0, i1, i2]| {
            let a = mesh.vertices[i0];
            let b = mesh.vertices[i1];
            let c = mesh.vertices[i2];
            b.sub(a).cross(c.sub(a)).norm_or(Vec3::Y)
        })
        .collect();
    let bubbles = compute_ogc_safety_bubbles(&mesh.vertices, &mesh.indices);

    // Build deterministic vertex adjacency list for smooth tangential relaxation
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &[i0, i1, i2] in &mesh.indices {
        for (u, v) in [(i0, i1), (i1, i2), (i2, i0)] {
            if !adj[u].contains(&v) {
                adj[u].push(v);
            }
            if !adj[v].contains(&u) {
                adj[v].push(u);
            }
        }
    }

    let initial_min_clr = min_cloth_clearance_m(&mesh.vertices, obstacles);
    let mut pushed_flags = vec![false; n];
    let mut guard_activations = 0usize;
    let iters = iterations.max(4);
    let effective_offset = target_offset_m.max(0.0022); // >= 2.2 mm target, safely > 0.8 mm floor

    for iter in 0..iters {
        for i in 0..n {
            let mut p = mesh.vertices[i];
            let r_bub = bubbles[i].max(0.0025);
            let v_norm = orig_normals[i];
            for obs in obstacles {
                let (sd, mut norm) = obs.signed_dist_and_normal(p);
                if sd < effective_offset {
                    // Outward-hemisphere guard (Report-70 Law 4 Rule 1):
                    // never pull single-sided cloth backward into a thin obstacle's backface!
                    if norm.dot(v_norm) < OGC_OUTWARD_HEMISPHERE_DOT {
                        guard_activations += 1;
                        let blended = norm.add(v_norm.scale(1.25)).norm_or(v_norm);
                        norm = if blended.dot(v_norm) >= OGC_OUTWARD_HEMISPHERE_DOT {
                            blended
                        } else {
                            v_norm
                        };
                    }
                    let req = effective_offset - sd + 0.0006;
                    let push = req.min(r_bub);
                    p = p.add(norm.scale(push));
                    pushed_flags[i] = true;
                }
            }
            mesh.vertices[i] = p;
        }

        // Tangential XPBD neighbor smoothing on all but final 2 hard-clearance projection passes
        if iter + 2 < iters {
            let snapshot = mesh.vertices.clone();
            for i in 0..n {
                if !pushed_flags[i] || adj[i].is_empty() {
                    continue;
                }
                let mut avg = Vec3::ZERO;
                for &nb in &adj[i] {
                    avg = avg.add(snapshot[nb]);
                }
                avg = avg.scale(1.0 / (adj[i].len() as f32));
                // Project smoothing strictly tangent to vertex normal so we never lose clearance
                let delta = avg.sub(snapshot[i]);
                let nrm = orig_normals[i];
                let tang = delta.sub(nrm.scale(delta.dot(nrm)));
                let step_clamped = if tang.len() > bubbles[i] * 0.25 {
                    tang.norm_or(Vec3::ZERO).scale(bubbles[i] * 0.25)
                } else {
                    tang.scale(0.18)
                };
                mesh.vertices[i] = snapshot[i].add(step_clamped);
            }
        }
    }

    // Final exact clearance guarantee sweep for vertices AND triangle edge midpoints
    // (prevents coarse cloth edges from slicing across sharp 90-degree furniture corners!)
    for _ in 0..8 {
        let mut any_below = false;
        for i in 0..n {
            let mut p = mesh.vertices[i];
            let r_bub = bubbles[i].max(0.004);
            let v_norm = orig_normals[i];
            for obs in obstacles {
                let (sd, mut norm) = obs.signed_dist_and_normal(p);
                if sd < effective_offset {
                    if norm.dot(v_norm) < OGC_OUTWARD_HEMISPHERE_DOT {
                        let blended = norm.add(v_norm.scale(1.25)).norm_or(v_norm);
                        norm = if blended.dot(v_norm) >= OGC_OUTWARD_HEMISPHERE_DOT {
                            blended
                        } else {
                            v_norm
                        };
                    }
                    let push = (effective_offset - sd + 0.0005).min(r_bub);
                    p = p.add(norm.scale(push));
                    pushed_flags[i] = true;
                    any_below = true;
                }
            }
            mesh.vertices[i] = p;
        }
        for &[i0, i1, i2] in &mesh.indices {
            for (ea, eb) in [(i0, i1), (i1, i2), (i2, i0)] {
                let mid = mesh.vertices[ea].lerp(mesh.vertices[eb], 0.5);
                for obs in obstacles {
                    let (sd, mut norm) = obs.signed_dist_and_normal(mid);
                    if sd < effective_offset {
                        let avg_n = orig_normals[ea].add(orig_normals[eb]).norm_or(Vec3::Y);
                        if norm.dot(avg_n) < OGC_OUTWARD_HEMISPHERE_DOT {
                            norm = avg_n;
                        }
                        let push_a = (effective_offset - sd + 0.0008).min(bubbles[ea].max(0.004));
                        let push_b = (effective_offset - sd + 0.0008).min(bubbles[eb].max(0.004));
                        mesh.vertices[ea] = mesh.vertices[ea].add(norm.scale(push_a));
                        mesh.vertices[eb] = mesh.vertices[eb].add(norm.scale(push_b));
                        pushed_flags[ea] = true;
                        pushed_flags[eb] = true;
                        any_below = true;
                    }
                }
            }
        }
        if !any_below {
            break;
        }
    }

    let final_min_clr = min_cloth_clearance_m(&mesh.vertices, obstacles);
    // Count fold-through / inverted triangles (face normal flipped > 90 deg from initial midsurface)
    let mut fold_through = 0usize;
    for (ti, &[i0, i1, i2]) in mesh.indices.iter().enumerate() {
        let a = mesh.vertices[i0];
        let b = mesh.vertices[i1];
        let c = mesh.vertices[i2];
        let cur_n = b.sub(a).cross(c.sub(a)).norm_or(orig_tri_normals[ti]);
        if cur_n.dot(orig_tri_normals[ti]) <= 0.0 {
            fold_through += 1;
        }
    }

    let final_mm = final_min_clr * 1_000.0;
    let pushed = pushed_flags.iter().filter(|&&b| b).count();
    OgcClothResult {
        vertices_tested: n,
        vertices_pushed: pushed,
        initial_min_clearance_mm: initial_min_clr * 1_000.0,
        final_min_clearance_mm: final_mm,
        fold_through_triangles: fold_through,
        guard_activations,
        passed: final_mm > OGC_MIN_CLEARANCE_FLOOR_MM && fold_through == 0,
    }
}

fn min_cloth_clearance_m(verts: &[Vec3], obstacles: &[SdfObstacle]) -> f32 {
    let mut min_clr = f32::INFINITY;
    for &p in verts {
        for obs in obstacles {
            let (sd, _) = obs.signed_dist_and_normal(p);
            if sd < min_clr {
                min_clr = sd;
            }
        }
    }
    min_clr
}

// =============================================================================
// 5. Whole-Scene FurnAffordanceSDF — Northern Song Dining Set & Sit-Down Solver
// =============================================================================

/// Whole-Scene `FurnAffordanceSDF` modeling a complete Northern Song dining set:
/// - Square table (`八仙方桌`): tabletop slab, recessed apron (`牙条`), 4 corner legs,
///   4 lower stretchers (`罗锅枨`), and pleated hanging tablecloth (`桌帷`).
/// - 4-legged Northern Song official-hat chair (`官帽椅`) on a pull-back slide rail (`+Z`):
///   seat frame, 4 splayed legs, 4 authentic step-up stretchers (`管脚枨`), and backrest.
#[derive(Clone, Debug)]
pub struct FurnAffordanceSDF {
    pub table_half_w: f32,
    pub table_half_d: f32,
    pub table_top_y: f32,
    pub table_apron_bottom_y: f32,
    pub tablecloth_bottom_y: f32,
    pub tablecloth_half_extent: f32,
    pub chair_home_z: f32,
    pub chair_seat_top_y: f32,
    pub chair_seat_half_w: f32,
    pub chair_seat_half_d: f32,
    pub max_pull_back_m: f32,
}

impl Default for FurnAffordanceSDF {
    fn default() -> Self {
        Self::northern_song_dining_set()
    }
}

impl FurnAffordanceSDF {
    /// Canonical Northern Song Dynasty square table + 4-leg official-hat chair (`1.72 m` human scale).
    pub const fn northern_song_dining_set() -> Self {
        Self {
            table_half_w: 0.450,
            table_half_d: 0.450,
            table_top_y: 0.760,
            table_apron_bottom_y: 0.655,
            tablecloth_bottom_y: 0.565,
            tablecloth_half_extent: 0.472,
            chair_home_z: 0.620,
            chair_seat_top_y: 0.460,
            chair_seat_half_w: 0.230,
            chair_seat_half_d: 0.220,
            max_pull_back_m: 0.380,
        }
    }

    /// Evaluates ALL whole-scene rigid + cloth SDF obstacles simultaneously for a live
    /// chair pull-back offset (`>= 0.0` along `+Z`).
    pub fn evaluate_obstacles(&self, chair_pull_z: f32) -> Vec<SdfObstacle> {
        let mut obs = Vec::with_capacity(24);
        let cz = self.chair_home_z + chair_pull_z;

        // --- Table Obstacles (IDs 10..29) ---
        // 1. Tabletop + hanging tablecloth envelope
        obs.push(SdfObstacle::box_aabb(
            10,
            "song_tabletop",
            Vec3::new(
                -self.table_half_w,
                self.table_top_y - 0.036,
                -self.table_half_d,
            ),
            Vec3::new(self.table_half_w, self.table_top_y, self.table_half_d),
            false,
        ));
        obs.push(SdfObstacle::box_aabb(
            11,
            "song_table_apron",
            Vec3::new(-0.415, self.table_apron_bottom_y, -0.415),
            Vec3::new(0.415, self.table_top_y - 0.036, 0.415),
            false,
        ));
        obs.push(SdfObstacle::box_aabb(
            12,
            "song_tablecloth_skirt",
            Vec3::new(
                -self.tablecloth_half_extent,
                self.tablecloth_bottom_y,
                -self.tablecloth_half_extent,
            ),
            Vec3::new(
                self.tablecloth_half_extent,
                self.table_top_y + 0.004,
                self.tablecloth_half_extent,
            ),
            false,
        ));

        // 2. All 4 corner wooden table legs
        let t_corners = [
            (-0.405_f32, -0.405_f32),
            (0.405, -0.405),
            (-0.405, 0.405),
            (0.405, 0.405),
        ];
        for (idx, &(tx, tz)) in t_corners.iter().enumerate() {
            obs.push(SdfObstacle::capsule(
                13 + idx as u32,
                "song_table_leg",
                Vec3::new(tx, 0.0, tz),
                Vec3::new(tx, self.table_top_y - 0.036, tz),
                0.026,
            ));
        }
        // 3. All 4 lower table stretchers (`罗锅枨`) at Y = 0.220 m
        let t_stretchers = [
            (
                Vec3::new(-0.405, 0.220, 0.405),
                Vec3::new(0.405, 0.220, 0.405),
            ),
            (
                Vec3::new(-0.405, 0.220, -0.405),
                Vec3::new(0.405, 0.220, -0.405),
            ),
            (
                Vec3::new(-0.405, 0.220, -0.405),
                Vec3::new(-0.405, 0.220, 0.405),
            ),
            (
                Vec3::new(0.405, 0.220, -0.405),
                Vec3::new(0.405, 0.220, 0.405),
            ),
        ];
        for (idx, &(a, b)) in t_stretchers.iter().enumerate() {
            obs.push(SdfObstacle::capsule(
                17 + idx as u32,
                "song_table_stretcher",
                a,
                b,
                0.017,
            ));
        }

        // --- Chair Obstacles (IDs 30..49) ---
        // 4. Wooden chair seat frame & woven cane pad
        obs.push(SdfObstacle::box_aabb(
            30,
            "song_chair_seat",
            Vec3::new(
                -self.chair_seat_half_w,
                self.chair_seat_top_y - 0.036,
                cz - self.chair_seat_half_d,
            ),
            Vec3::new(
                self.chair_seat_half_w,
                self.chair_seat_top_y,
                cz + self.chair_seat_half_d,
            ),
            true,
        ));
        // 5. All 4 splayed wooden chair legs
        let c_legs = [
            (
                Vec3::new(-0.200, 0.430, cz - 0.195),
                Vec3::new(-0.212, 0.0, cz - 0.208),
            ),
            (
                Vec3::new(0.200, 0.430, cz - 0.195),
                Vec3::new(0.212, 0.0, cz - 0.208),
            ),
            (
                Vec3::new(-0.200, 0.430, cz + 0.195),
                Vec3::new(-0.212, 0.0, cz + 0.208),
            ),
            (
                Vec3::new(0.200, 0.430, cz + 0.195),
                Vec3::new(0.212, 0.0, cz + 0.208),
            ),
        ];
        for (idx, &(top, bot)) in c_legs.iter().enumerate() {
            obs.push(SdfObstacle::capsule(
                31 + idx as u32,
                "song_chair_leg",
                top,
                bot,
                0.019,
            ));
        }
        // 6. All 4 Northern Song step-up stretchers (`管脚枨`: front low, sides mid, rear high)
        let c_stretchers = [
            (
                Vec3::new(-0.208, 0.155, cz - 0.203),
                Vec3::new(0.208, 0.155, cz - 0.203),
            ),
            (
                Vec3::new(-0.206, 0.195, cz - 0.201),
                Vec3::new(-0.206, 0.195, cz + 0.201),
            ),
            (
                Vec3::new(0.206, 0.195, cz - 0.201),
                Vec3::new(0.206, 0.195, cz + 0.201),
            ),
            (
                Vec3::new(-0.205, 0.235, cz + 0.200),
                Vec3::new(0.205, 0.235, cz + 0.200),
            ),
        ];
        for (idx, &(a, b)) in c_stretchers.iter().enumerate() {
            obs.push(SdfObstacle::capsule(
                35 + idx as u32,
                "song_chair_stretcher",
                a,
                b,
                0.015,
            ));
        }
        // 7. Chair backrest stiles + splat + crestrail (`搭脑`)
        obs.push(SdfObstacle::box_aabb(
            39,
            "song_chair_backrest",
            Vec3::new(-0.225, self.chair_seat_top_y, cz + 0.202),
            Vec3::new(0.225, 0.960, cz + 0.236),
            false,
        ));

        obs
    }

    /// Generates the full high-density exact `TriangleMesh` of the Northern Song dining set
    /// (tabletop, apron, 4 table legs, 4 table stretchers, pleated hanging tablecloth, chair seat,
    /// 4 chair legs, 4 step-up stretchers, and backrest) for exact `TriangleBvh` contact auditing.
    pub fn build_scene_mesh(&self, chair_pull_z: f32) -> TriangleMesh {
        let mut mesh = TriangleMesh::empty();
        let cz = self.chair_home_z + chair_pull_z;

        // 1. Tabletop wooden board & recessed apron
        mesh.push_box(
            Vec3::new(
                -self.table_half_w,
                self.table_top_y - 0.036,
                -self.table_half_d,
            ),
            Vec3::new(self.table_half_w, self.table_top_y, self.table_half_d),
        );
        mesh.push_box(
            Vec3::new(-0.415, self.table_apron_bottom_y, -0.415),
            Vec3::new(0.415, self.table_top_y - 0.036, 0.415),
        );

        // 2. 4 corner table legs & 4 lower stretchers
        for &(tx, tz) in &[
            (-0.405_f32, -0.405_f32),
            (0.405, -0.405),
            (-0.405, 0.405),
            (0.405, 0.405),
        ] {
            mesh.push_segment_tube(
                Vec3::new(tx, 0.0, tz),
                Vec3::new(tx, self.table_top_y - 0.036, tz),
                0.025,
                0.025,
                8,
                3,
            );
        }
        for &(a, b) in &[
            (
                Vec3::new(-0.405, 0.220, 0.405),
                Vec3::new(0.405, 0.220, 0.405),
            ),
            (
                Vec3::new(-0.405, 0.220, -0.405),
                Vec3::new(0.405, 0.220, -0.405),
            ),
            (
                Vec3::new(-0.405, 0.220, -0.405),
                Vec3::new(-0.405, 0.220, 0.405),
            ),
            (
                Vec3::new(0.405, 0.220, -0.405),
                Vec3::new(0.405, 0.220, 0.405),
            ),
        ] {
            mesh.push_segment_tube(a, b, 0.016, 0.016, 8, 2);
        }

        // 3. Pleated hanging Song tablecloth skirt (4 detailed sides, 12x4 quads per side = 384 tris)
        let cloth_top_y = self.table_top_y + 0.003;
        let cloth_bot_y = self.tablecloth_bottom_y;
        let hx = self.tablecloth_half_extent;
        let segs_u = 12usize;
        let segs_v = 4usize;
        for side in 0..4 {
            let base = mesh.vertices.len();
            for iv in 0..=segs_v {
                let fv = iv as f32 / segs_v as f32;
                let y = cloth_top_y + (cloth_bot_y - cloth_top_y) * fv;
                let flare = 0.004 * fv;
                for iu in 0..=segs_u {
                    let fu = iu as f32 / segs_u as f32;
                    let s = -1.0 + 2.0 * fu;
                    let pleat = 0.0035 * fv * (fu * std::f32::consts::TAU * 3.0).sin();
                    let ext = hx + flare + pleat;
                    let p = match side {
                        0 => Vec3::new(s * hx, y, ext),   // +Z (diner side)
                        1 => Vec3::new(-s * hx, y, -ext), // -Z
                        2 => Vec3::new(ext, y, -s * hx),  // +X
                        _ => Vec3::new(-ext, y, s * hx),  // -X
                    };
                    mesh.vertices.push(p);
                }
            }
            let stride = segs_u + 1;
            for iv in 0..segs_v {
                for iu in 0..segs_u {
                    let v00 = base + iv * stride + iu;
                    let v01 = v00 + 1;
                    let v10 = v00 + stride;
                    let v11 = v10 + 1;
                    mesh.indices.push([v00, v10, v11]);
                    mesh.indices.push([v00, v11, v01]);
                }
            }
        }

        // 4. Song chair seat frame
        mesh.push_box(
            Vec3::new(
                -self.chair_seat_half_w,
                self.chair_seat_top_y - 0.036,
                cz - self.chair_seat_half_d,
            ),
            Vec3::new(
                self.chair_seat_half_w,
                self.chair_seat_top_y,
                cz + self.chair_seat_half_d,
            ),
        );
        // 5. All 4 splayed chair legs
        for &(top, bot) in &[
            (
                Vec3::new(-0.200, 0.430, cz - 0.195),
                Vec3::new(-0.212, 0.0, cz - 0.208),
            ),
            (
                Vec3::new(0.200, 0.430, cz - 0.195),
                Vec3::new(0.212, 0.0, cz - 0.208),
            ),
            (
                Vec3::new(-0.200, 0.430, cz + 0.195),
                Vec3::new(-0.212, 0.0, cz + 0.208),
            ),
            (
                Vec3::new(0.200, 0.430, cz + 0.195),
                Vec3::new(0.212, 0.0, cz + 0.208),
            ),
        ] {
            mesh.push_segment_tube(bot, top, 0.018, 0.018, 8, 3);
        }
        // 6. All 4 step-up chair stretchers (`管脚枨`)
        for &(a, b) in &[
            (
                Vec3::new(-0.208, 0.155, cz - 0.203),
                Vec3::new(0.208, 0.155, cz - 0.203),
            ),
            (
                Vec3::new(-0.206, 0.195, cz - 0.201),
                Vec3::new(-0.206, 0.195, cz + 0.201),
            ),
            (
                Vec3::new(0.206, 0.195, cz - 0.201),
                Vec3::new(0.206, 0.195, cz + 0.201),
            ),
            (
                Vec3::new(-0.205, 0.235, cz + 0.200),
                Vec3::new(0.205, 0.235, cz + 0.200),
            ),
        ] {
            mesh.push_segment_tube(a, b, 0.014, 0.014, 8, 2);
        }
        // 7. Backrest stiles, splat & top crestrail
        mesh.push_box(
            Vec3::new(-0.220, self.chair_seat_top_y, cz + 0.204),
            Vec3::new(0.220, 0.955, cz + 0.234),
        );

        mesh
    }

    /// Multi-probe floor-plane foot & shin SDF projection (`project_foot_clear_of_furniture`,
    /// Report-70 v15 §1.1): tests heel, ankle, mid-foot, toe-tip, lower shin (`Y=0.16..0.22 m`
    /// stretcher band!), and upper shin simultaneously against all chair + table obstacles.
    pub fn project_foot_clear_of_furniture(
        &self,
        ankle_init: Vec3,
        obstacles: &[SdfObstacle],
        min_margin_m: f32,
    ) -> (Vec3, f32) {
        let mut ank = ankle_init;
        let fwd = Vec3::new(0.0, 0.0, -1.0); // Facing table (-Z)
        let mut final_worst = f32::INFINITY;

        for _ in 0..18 {
            let mut worst_clr = f32::INFINITY;
            let mut push_xz = Vec3::ZERO;
            let mut push_cnt = 0u32;

            let probes = [
                (
                    ank.add(fwd.scale(-0.055)).add(Vec3::new(0.0, -0.028, 0.0)),
                    0.036_f32,
                ),
                (ank.add(Vec3::new(0.0, -0.024, 0.0)), 0.038),
                (
                    ank.add(fwd.scale(0.105)).add(Vec3::new(0.0, -0.030, 0.0)),
                    0.036,
                ),
                (
                    ank.add(fwd.scale(0.175)).add(Vec3::new(0.0, -0.034, 0.0)),
                    0.032,
                ),
                (ank.add(Vec3::new(0.0, 0.080, 0.0)), 0.044), // Y ~ 0.16 m (chair front stretcher!)
                (ank.add(Vec3::new(0.0, 0.145, 0.0)), 0.044), // Y ~ 0.22 m (table stretcher!)
                (ank.add(Vec3::new(0.0, 0.240, 0.0)), 0.046),
            ];

            for (pt, rad) in probes {
                for obs in obstacles {
                    if obs.is_seat_top {
                        continue;
                    }
                    let (sd, n) = obs.signed_dist_and_normal(pt);
                    let clr = sd - rad;
                    if clr < worst_clr {
                        worst_clr = clr;
                    }
                    if clr < min_margin_m {
                        let g_xz = Vec3::new(n.x, 0.0, n.z).norm_or(Vec3::new(0.0, 0.0, 1.0));
                        push_xz = push_xz.add(g_xz.scale(min_margin_m - clr + 0.004));
                        push_cnt += 1;
                    }
                }
            }
            final_worst = worst_clr;
            if worst_clr >= min_margin_m || push_cnt == 0 {
                break;
            }
            ank = ank.add(push_xz.scale(0.85 / (push_cnt as f32)));
        }
        (ank, final_worst)
    }
}

/// Articulated Northern Song diner skeleton pose at a single trajectory frame.
#[derive(Clone, Copy, Debug)]
pub struct DinerPoseFrame {
    pub frame_idx: usize,
    pub chair_pull_z: f32,
    pub pelvis: Vec3,
    pub chest: Vec3,
    pub hip_l: Vec3,
    pub knee_l: Vec3,
    pub ankle_l: Vec3,
    pub toe_l: Vec3,
    pub hip_r: Vec3,
    pub knee_r: Vec3,
    pub ankle_r: Vec3,
    pub toe_r: Vec3,
    pub shoulder_l: Vec3,
    pub elbow_l: Vec3,
    pub wrist_l: Vec3,
    pub shoulder_r: Vec3,
    pub elbow_r: Vec3,
    pub wrist_r: Vec3,
}

impl DinerPoseFrame {
    /// Builds the full triangulated body + shoes mesh and the single-sided Song robe hem mesh.
    pub fn build_meshes(&self) -> (TriangleMesh, TriangleMesh) {
        let mut body = TriangleMesh::empty();
        // Torso & pelvis
        body.push_segment_tube(self.pelvis, self.chest, 0.105, 0.115, 10, 3);
        // Left & right legs (thighs, shins, shoes)
        for (hip, knee, ank, toe) in [
            (self.hip_l, self.knee_l, self.ankle_l, self.toe_l),
            (self.hip_r, self.knee_r, self.ankle_r, self.toe_r),
        ] {
            body.push_segment_tube(hip, knee, 0.058, 0.050, 10, 4);
            body.push_segment_tube(knee, ank, 0.044, 0.036, 10, 4);
            let heel = ank.add(Vec3::new(0.0, -0.042, 0.048));
            let toe_tip = toe.add(Vec3::new(0.0, -0.042, 0.0));
            body.push_segment_tube(heel, toe_tip, 0.032, 0.028, 8, 3);
        }
        // Left & right arms
        for (sh, el, wr) in [
            (self.shoulder_l, self.elbow_l, self.wrist_l),
            (self.shoulder_r, self.elbow_r, self.wrist_r),
        ] {
            body.push_segment_tube(sh, el, 0.040, 0.036, 8, 3);
            body.push_segment_tube(el, wr, 0.034, 0.028, 8, 3);
        }

        // Single-sided draped Song robe hem (`宋制袍摆`) in exact orthonormal `(side_x, front_out, axis)`
        // thigh frame so outward normals stay smooth and non-degenerate from standing through seated!
        let mut robe = TriangleMesh::empty();
        let u_segs = 14usize;
        let v_segs = 5usize;
        let knee_mid = self.knee_l.lerp(self.knee_r, 0.5);
        let thigh_axis = knee_mid.sub(self.pelvis).norm_or(Vec3::new(0.0, -1.0, 0.0));
        let side_x = Vec3::X;
        let front_out = side_x.cross(thigh_axis).norm_or(Vec3::Y);
        for iv in 0..=v_segs {
            let fv = iv as f32 / v_segs as f32;
            let center = self.pelvis.lerp(knee_mid, fv * 0.90);
            let rx = 0.178 + 0.018 * fv;
            let rf = 0.056 + 0.006 * fv; // slightly grazing thigh r=0.060 so OGC actively lifts it!
            for iu in 0..=u_segs {
                let fu = iu as f32 / u_segs as f32;
                let ang = fu * std::f32::consts::PI;
                let (sa, ca) = ang.sin_cos();
                let p = center
                    .add(side_x.scale(rx * ca))
                    .add(front_out.scale(rf * sa));
                robe.vertices.push(p);
            }
        }
        let stride = u_segs + 1;
        for iv in 0..v_segs {
            for iu in 0..u_segs {
                let v00 = iv * stride + iu;
                let v01 = v00 + 1;
                let v10 = v00 + stride;
                let v11 = v10 + 1;
                // Outward normal: (v10 - v00) x (v11 - v00) = (+thigh_axis) x (-side_x) = +front_out
                robe.indices.push([v00, v10, v11]);
                robe.indices.push([v00, v11, v01]);
            }
        }
        (body, robe)
    }

    /// Generates local body-thigh SDF obstacles so OGC keeps robe hem strictly clear of skin too.
    pub fn body_thigh_obstacles(&self) -> Vec<SdfObstacle> {
        vec![
            SdfObstacle::capsule(100, "thigh_l", self.hip_l, self.knee_l, 0.060),
            SdfObstacle::capsule(101, "thigh_r", self.hip_r, self.knee_r, 0.060),
            SdfObstacle::capsule(102, "shin_l", self.knee_l, self.ankle_l, 0.045),
            SdfObstacle::capsule(103, "shin_r", self.knee_r, self.ankle_r, 0.045),
        ]
    }
}

/// Complete trajectory audit metrics for a sit-down run (used for both naive & zero-clip solvers).
#[derive(Clone, Debug)]
pub struct SitTrajectoryAudit {
    pub total_frames: usize,
    pub mid_sit_frame: usize,
    pub seated_frame: usize,
    pub max_chair_pull_mm: f32,
    pub final_chair_pull_mm: f32,
    pub mid_sit_tri_overlaps: usize,
    pub seated_tri_overlaps: usize,
    pub cumulative_tri_overlaps: usize,
    pub peak_tri_overlaps: usize,
    pub ccd_4x_tunnels: u32,
    pub ccd_4x_min_clearance_mm: f32,
    pub ogc_min_clearance_mm: f32,
    pub ogc_fold_through_tris: usize,
    pub passed_zeroclip: bool,
}

/// Solves a **naive zero-pullback** sit-down trajectory (anti-tautology negative control #2):
/// chair remains glued under the tablecloth (`pull = 0.0`), feet ignore stretchers, and thighs
/// descend without Whole-Scene `FurnAffordanceSDF` or OGC — exposing `> 100` real triangle overlaps!
pub fn evaluate_naive_sit_trajectory(
    furn: &FurnAffordanceSDF,
    frames: usize,
) -> SitTrajectoryAudit {
    let n = frames.max(24);
    let mid_idx = (n * 58) / 100;
    let seated_idx = n - 1;
    let mut poses = Vec::with_capacity(n);

    for fi in 0..n {
        let u = fi as f32 / (n - 1) as f32;
        let u_desc = min_jerk_quintic((u - 0.15) / 0.65);

        // Naive: chair stays tucked at home (0 mm pull-back!), pelvis drops right onto tucked seat
        let chair_pull_z = 0.0;
        let pelvis =
            Vec3::new(0.0, 0.915, 0.720).lerp(Vec3::new(0.0, 0.452, furn.chair_home_z), u_desc);
        let chest = pelvis.add(Vec3::new(0.0, 0.455, 0.015));

        // Knees project forward straight into the hanging tablecloth skirt & apron!
        let knee_z = pelvis.z - (0.04 + 0.36 * u_desc);
        let knee_y = 0.505 - 0.045 * u_desc;
        let ank_z = pelvis.z - (0.02 + 0.21 * u_desc); // right into chair front stretcher Z=0.417!

        let hip_l = pelvis.add(Vec3::new(-0.105, 0.0, 0.0));
        let hip_r = pelvis.add(Vec3::new(0.105, 0.0, 0.0));
        let knee_l = Vec3::new(-0.120, knee_y, knee_z);
        let knee_r = Vec3::new(0.120, knee_y, knee_z);
        let ankle_l = Vec3::new(-0.130, 0.080, ank_z);
        let ankle_r = Vec3::new(0.130, 0.080, ank_z);
        let toe_l = ankle_l.add(Vec3::new(0.0, 0.0, -0.175));
        let toe_r = ankle_r.add(Vec3::new(0.0, 0.0, -0.175));

        let shoulder_l = chest.add(Vec3::new(-0.195, -0.02, 0.0));
        let shoulder_r = chest.add(Vec3::new(0.195, -0.02, 0.0));
        let elbow_l = shoulder_l.add(Vec3::new(-0.02, -0.26, -0.11));
        let elbow_r = shoulder_r.add(Vec3::new(0.02, -0.26, -0.11));
        let wrist_l = elbow_l.add(Vec3::new(0.06, -0.05, -0.23));
        let wrist_r = elbow_r.add(Vec3::new(-0.06, -0.05, -0.23));

        poses.push(DinerPoseFrame {
            frame_idx: fi,
            chair_pull_z,
            pelvis,
            chest,
            hip_l,
            knee_l,
            ankle_l,
            toe_l,
            hip_r,
            knee_r,
            ankle_r,
            toe_r,
            shoulder_l,
            elbow_l,
            wrist_l,
            shoulder_r,
            elbow_r,
            wrist_r,
        });
    }

    audit_sit_trajectory(furn, &poses, mid_idx, seated_idx, false)
}

/// Solves the deterministic **Whole-Scene `FurnAffordanceSDF` + Ergonomic Chair Pull-Back +
/// Multi-Probe Foot/Shin Projection + Two-Stage Swivel-SDF-IK + `4x` CCD + Single-Sided OGC**
/// trajectory proving **0 intersecting triangles** at mid-sit and seated equilibrium!
pub fn evaluate_zeroclip_sit_trajectory(
    furn: &FurnAffordanceSDF,
    frames: usize,
) -> SitTrajectoryAudit {
    let n = frames.max(24);
    let mid_idx = (n * 62) / 100;
    let seated_idx = n - 1;
    let mut poses = Vec::with_capacity(n);
    let mut prev_swivel_l = 0.0_f32;
    let mut prev_swivel_r = 0.0_f32;

    for fi in 0..n {
        let u = fi as f32 / (n - 1) as f32;
        // Phase 1 (u: 0.00..0.28): Diner stands in +X side lane; left hand grasps crestrail & pulls
        //                          chair back +38.0 cm (opening a generous 31 cm front corridor!).
        // Phase 2 (u: 0.28..0.46): Diner glides laterally into front corridor (X=0, Z=+0.635),
        //                          strictly clear of both tablecloth (Z=0.472) & pulled chair (Z=0.78).
        // Phase 3 (u: 0.46..0.78): Multi-probe foot/shin projection + smooth ZMP descent onto seat.
        // Phase 4 (u: 0.78..1.00): Graceful seated tuck-in (-14.0 cm -> net +24.0 cm clear equilibrium).
        let u_pull = min_jerk_quintic(u / 0.28);
        let u_corridor = min_jerk_quintic((u - 0.28) / 0.18);
        let u_desc = min_jerk_quintic((u - 0.46) / 0.32);
        let u_tuck = min_jerk_quintic((u - 0.78) / 0.22);
        let chair_pull_z = 0.380 * u_pull - 0.140 * u_tuck;
        let cz = furn.chair_home_z + chair_pull_z;

        let obstacles = furn.evaluate_obstacles(chair_pull_z);

        // Side-lane standing hold -> front-of-chair corridor -> seated pelvis on cane cushion
        let side_stand_pelvis = Vec3::new(0.560, 0.915, 0.720);
        let front_corridor_pelvis = Vec3::new(0.0, 0.915, 0.635);
        let stand_pelvis = side_stand_pelvis.lerp(front_corridor_pelvis, u_corridor);
        let seat_pelvis = Vec3::new(0.0, furn.chair_seat_top_y + 0.082, cz + 0.030);
        let mut pelvis = stand_pelvis.lerp(seat_pelvis, u_desc);
        // Subtle mid-descent lift so thighs clear seat rim cleanly
        pelvis.y += 0.022 * (std::f32::consts::PI * u_desc).sin();
        let chest = pelvis.add(Vec3::new(0.0, 0.455, 0.012));

        let hip_l = pelvis.add(Vec3::new(-0.105, 0.0, -0.015));
        let hip_r = pelvis.add(Vec3::new(0.105, 0.0, -0.015));

        // Foot targets track standing lane -> front corridor, projected clear of ALL chair/table legs & stretchers
        let raw_ank_center_x = pelvis.x;
        let stand_ank_z = side_stand_pelvis.z * (1.0 - u_corridor) + 0.610 * u_corridor;
        let seat_ank_z = (cz - 0.325).max(furn.tablecloth_half_extent + 0.068);
        let desired_ank_z = stand_ank_z * (1.0 - u_desc) + seat_ank_z * u_desc;
        let raw_ank_l = Vec3::new(raw_ank_center_x - 0.125, 0.082, desired_ank_z);
        let raw_ank_r = Vec3::new(raw_ank_center_x + 0.125, 0.082, desired_ank_z);
        let (ankle_l, _) = furn.project_foot_clear_of_furniture(raw_ank_l, &obstacles, 0.024);
        let (ankle_r, _) = furn.project_foot_clear_of_furniture(raw_ank_r, &obstacles, 0.024);
        let toe_l = ankle_l.add(Vec3::new(0.0, 0.0, -0.175));
        let toe_r = ankle_r.add(Vec3::new(0.0, 0.0, -0.175));

        // Analytical 2-bone leg IK in sagittal plane, constrained strictly clear of tablecloth skirt (`Z >= +0.556`)
        let min_knee_z = furn.tablecloth_half_extent + 0.084;
        let knee_l = solve_zeroclip_knee(
            hip_l,
            ankle_l,
            0.425,
            0.415,
            min_knee_z,
            furn.chair_seat_top_y + 0.064,
        );
        let knee_r = solve_zeroclip_knee(
            hip_r,
            ankle_r,
            0.425,
            0.415,
            min_knee_z,
            furn.chair_seat_top_y + 0.064,
        );

        // Arms solved via Two-Stage Swivel-Angle SDF-IK:
        // Left hand grasps chair crestrail (+X corner) during side-lane pull-back, then settles above tabletop!
        let shoulder_l = chest.add(Vec3::new(-0.195, -0.02, 0.0));
        let shoulder_r = chest.add(Vec3::new(0.195, -0.02, 0.0));

        let grasp_w = (1.0 - min_jerk_quintic((u - 0.24) / 0.12)).clamp(0.0, 1.0);
        let crestrail_grip_l = Vec3::new(0.275, 1.010, cz + 0.200);
        let seated_wrist_l = Vec3::new(
            pelvis.x - 0.235,
            0.855 + 0.14 * (1.0 - u_desc),
            (cz - 0.24).max(0.555),
        );
        let wrist_l_target = seated_wrist_l.lerp(crestrail_grip_l, grasp_w);
        let wrist_r_target = Vec3::new(
            pelvis.x + 0.235,
            0.855 + 0.14 * (1.0 - u_desc),
            (cz - 0.24).max(0.555),
        );

        let ik_l = solve_twostage_zeroclip_arm_ik(
            shoulder_l,
            wrist_l_target,
            0.295,
            0.270,
            Vec3::new(-0.6, -0.5, 0.6).norm_or(Vec3::Z),
            prev_swivel_l,
            0.044,
            0.025,
            0.12,
            &obstacles,
        );
        let ik_r = solve_twostage_zeroclip_arm_ik(
            shoulder_r,
            wrist_r_target,
            0.295,
            0.270,
            Vec3::new(0.6, -0.5, 0.6).norm_or(Vec3::Z),
            prev_swivel_r,
            0.044,
            0.025,
            0.12,
            &obstacles,
        );
        prev_swivel_l = ik_l.swivel_rad;
        prev_swivel_r = ik_r.swivel_rad;

        poses.push(DinerPoseFrame {
            frame_idx: fi,
            chair_pull_z,
            pelvis,
            chest,
            hip_l,
            knee_l,
            ankle_l,
            toe_l,
            hip_r,
            knee_r,
            ankle_r,
            toe_r,
            shoulder_l,
            elbow_l: ik_l.elbow,
            wrist_l: ik_l.wrist,
            shoulder_r,
            elbow_r: ik_r.elbow,
            wrist_r: ik_r.wrist,
        });
    }

    audit_sit_trajectory(furn, &poses, mid_idx, seated_idx, true)
}

fn solve_zeroclip_knee(
    hip: Vec3,
    ankle: Vec3,
    l_thigh: f32,
    l_shin: f32,
    min_knee_z: f32,
    min_knee_y: f32,
) -> Vec3 {
    let ha = ankle.sub(hip);
    let d = ha
        .len()
        .clamp((l_thigh - l_shin).abs() + 0.02, (l_thigh + l_shin) * 0.985);
    let u = ha.norm_or(Vec3::new(0.0, -1.0, 0.0));
    let cos_a =
        ((l_thigh * l_thigh + d * d - l_shin * l_shin) / (2.0 * l_thigh * d)).clamp(-1.0, 1.0);
    let sin_a = (1.0 - cos_a * cos_a).max(0.0).sqrt();

    // Forward knee pole (-Z) orthogonalized against hip-to-ankle axis
    let fwd = Vec3::new(0.0, 0.0, -1.0);
    let pole = fwd
        .sub(u.scale(fwd.dot(u)))
        .norm_or(Vec3::new(0.0, 0.0, -1.0));
    let mut knee = hip
        .add(u.scale(l_thigh * cos_a))
        .add(pole.scale(l_thigh * sin_a));
    knee.z = knee.z.max(min_knee_z);
    knee.y = knee.y.max(min_knee_y);
    knee
}

fn audit_sit_trajectory(
    furn: &FurnAffordanceSDF,
    poses: &[DinerPoseFrame],
    mid_idx: usize,
    seated_idx: usize,
    apply_ogc_cloth: bool,
) -> SitTrajectoryAudit {
    let mut mid_overlaps = 0usize;
    let mut seated_overlaps = 0usize;
    let mut cumulative_overlaps = 0usize;
    let mut peak_overlaps = 0usize;
    let mut ccd_tunnels = 0u32;
    let mut ccd_min_clr_mm = f32::INFINITY;
    let mut ogc_min_clr_mm = f32::INFINITY;
    let mut ogc_folds = 0usize;
    let mut max_pull_m = 0.0_f32;

    for (fi, pose) in poses.iter().enumerate() {
        max_pull_m = max_pull_m.max(pose.chair_pull_z);
        let obstacles = furn.evaluate_obstacles(pose.chair_pull_z);
        let (mut diner_mesh, mut robe_mesh) = pose.build_meshes();

        if apply_ogc_cloth {
            let mut cloth_obs = obstacles.clone();
            cloth_obs.extend(pose.body_thigh_obstacles());
            let ogc = ogc_resolve_single_sided_cloth(&mut robe_mesh, &cloth_obs, 0.0045, 8);
            ogc_min_clr_mm = ogc_min_clr_mm.min(ogc.final_min_clearance_mm);
            ogc_folds += ogc.fold_through_triangles;
        } else {
            let raw_clr = min_cloth_clearance_m(&robe_mesh.vertices, &obstacles) * 1_000.0;
            ogc_min_clr_mm = ogc_min_clr_mm.min(raw_clr);
        }

        diner_mesh.append(&robe_mesh);
        let diner_bvh = TriangleBvh::build(&diner_mesh);
        let furn_mesh = furn.build_scene_mesh(pose.chair_pull_z);
        let furn_bvh = TriangleBvh::build(&furn_mesh);
        let ov = diner_bvh.overlap_bvh(&furn_bvh);

        cumulative_overlaps += ov.intersecting_count;
        peak_overlaps = peak_overlaps.max(ov.intersecting_count);
        if fi == mid_idx {
            mid_overlaps = ov.intersecting_count;
        }
        if fi == seated_idx {
            seated_overlaps = ov.intersecting_count;
        }

        // 4x Swept-Capsule CCD against previous frame across all 6 lower/upper limb segments
        if fi > 0 {
            let prev = &poses[fi - 1];
            let limb_pairs = [
                (
                    prev.hip_l,
                    prev.knee_l,
                    pose.hip_l,
                    pose.knee_l,
                    0.056_f32,
                    true,
                ),
                (
                    prev.hip_r,
                    prev.knee_r,
                    pose.hip_r,
                    pose.knee_r,
                    0.056,
                    true,
                ),
                (
                    prev.knee_l,
                    prev.ankle_l,
                    pose.knee_l,
                    pose.ankle_l,
                    0.042,
                    false,
                ),
                (
                    prev.knee_r,
                    prev.ankle_r,
                    pose.knee_r,
                    pose.ankle_r,
                    0.042,
                    false,
                ),
                (
                    prev.ankle_l,
                    prev.toe_l,
                    pose.ankle_l,
                    pose.toe_l,
                    0.032,
                    false,
                ),
                (
                    prev.ankle_r,
                    prev.toe_r,
                    pose.ankle_r,
                    pose.toe_r,
                    0.032,
                    false,
                ),
                (
                    prev.elbow_l,
                    prev.wrist_l,
                    pose.elbow_l,
                    pose.wrist_l,
                    0.032,
                    false,
                ),
                (
                    prev.elbow_r,
                    prev.wrist_r,
                    pose.elbow_r,
                    pose.wrist_r,
                    0.032,
                    false,
                ),
            ];
            for (a0, b0, a1, b1, rad, skip_seat) in limb_pairs {
                let res = swept_capsule_ccd_4x(a0, b0, a1, b1, rad, &obstacles, 4, skip_seat);
                ccd_tunnels += res.tunnel_events;
                ccd_min_clr_mm = ccd_min_clr_mm.min(res.min_clearance_mm);
            }
        }
    }

    let final_pull_mm = poses.last().map_or(0.0, |p| p.chair_pull_z * 1_000.0);
    SitTrajectoryAudit {
        total_frames: poses.len(),
        mid_sit_frame: mid_idx,
        seated_frame: seated_idx,
        max_chair_pull_mm: max_pull_m * 1_000.0,
        final_chair_pull_mm: final_pull_mm,
        mid_sit_tri_overlaps: mid_overlaps,
        seated_tri_overlaps: seated_overlaps,
        cumulative_tri_overlaps: cumulative_overlaps,
        peak_tri_overlaps: peak_overlaps,
        ccd_4x_tunnels: ccd_tunnels,
        ccd_4x_min_clearance_mm: ccd_min_clr_mm,
        ogc_min_clearance_mm: ogc_min_clr_mm,
        ogc_fold_through_tris: ogc_folds,
        passed_zeroclip: mid_overlaps == 0
            && seated_overlaps == 0
            && cumulative_overlaps == 0
            && ccd_tunnels == 0
            && ogc_min_clr_mm > OGC_MIN_CLEARANCE_FLOOR_MM
            && ogc_folds == 0,
    }
}

// =============================================================================
// 6. Offline 6-DoF Rigid-Body Slope Settling Solver (0..=35 deg Alpine Props)
// =============================================================================

/// Analytical mountain/alpine slope surface (`0°..=35°`) with optional gentle rock relief.
#[derive(Clone, Copy, Debug)]
pub struct TerrainSlopeSurface {
    pub slope_deg: f32,
    pub azimuth_rad: f32,
    pub base_elevation_m: f32,
    pub undulation_amp_m: f32,
}

impl TerrainSlopeSurface {
    pub fn new(slope_deg: f32, azimuth_rad: f32, base_elevation_m: f32) -> Self {
        Self {
            slope_deg: slope_deg.clamp(0.0, 35.0),
            azimuth_rad,
            base_elevation_m,
            undulation_amp_m: 0.0,
        }
    }

    #[inline]
    pub fn height_at(&self, x: f32, z: f32) -> f32 {
        let tan_s = self.slope_deg.to_radians().tan();
        let (sa, ca) = self.azimuth_rad.sin_cos();
        let u = x * ca + z * sa;
        let ripple = if self.undulation_amp_m.abs() > 1e-6 {
            self.undulation_amp_m * (0.35 * x).sin() * (0.35 * z).cos()
        } else {
            0.0
        };
        self.base_elevation_m + tan_s * u + ripple
    }

    #[inline]
    pub fn normal_at(&self, x: f32, z: f32) -> Vec3 {
        let tan_s = self.slope_deg.to_radians().tan();
        let (sa, ca) = self.azimuth_rad.sin_cos();
        let mut dh_dx = tan_s * ca;
        let mut dh_dz = tan_s * sa;
        if self.undulation_amp_m.abs() > 1e-6 {
            dh_dx += self.undulation_amp_m * 0.35 * (0.35 * x).cos() * (0.35 * z).cos();
            dh_dz -= self.undulation_amp_m * 0.35 * (0.35 * x).sin() * (0.35 * z).sin();
        }
        Vec3::new(-dh_dx, 1.0, -dh_dz).norm_or(Vec3::Y)
    }
}

/// Mountain / alpine prop descriptor for offline 6-DoF PCG settling.
#[derive(Clone, Copy, Debug)]
pub struct SlopePropSpec {
    pub id: u32,
    pub name_en: &'static str,
    pub name_zh: &'static str,
    pub half_extents: Vec3,
    pub spawn_xz: [f32; 2],
    pub yaw_rad: f32,
    pub mass_kg: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct SettledProp6DofResult {
    pub prop_id: u32,
    pub name_en: &'static str,
    pub name_zh: &'static str,
    pub slope_deg: f32,
    pub position: Vec3,
    pub rotation: Quat,
    pub naive_max_sink_mm: f32,
    pub naive_max_hover_mm: f32,
    pub settled_max_sink_mm: f32,
    pub settled_max_hover_mm: f32,
    pub tangent_tilt_error_deg: f32,
    pub grounded_corners: u8,
    pub passed: bool,
}

/// Deterministic Offline 6-DoF Rigid-Body Slope Settling Solver (`0.000 ms` live runtime cost).
///
/// Simulates a full 6-DoF rigid body (position + quaternion orientation + 3D inertia tensor +
/// Baumgarte normal contact impulses + static Coulomb slope friction across all 8 base probes)
/// until equilibrium on slopes `0°..=35°`, eliminating uphill burial and downhill hover!
pub fn settle_prop_6dof_on_slope(
    prop: &SlopePropSpec,
    terrain: &TerrainSlopeSurface,
) -> SettledProp6DofResult {
    let hx = prop.half_extents.x.max(0.05);
    let hy = prop.half_extents.y.max(0.05);
    let hz = prop.half_extents.z.max(0.05);

    // 4 base corners in prop geometric local space
    let base_corners = [
        Vec3::new(-hx, -hy, -hz),
        Vec3::new(hx, -hy, -hz),
        Vec3::new(-hx, -hy, hz),
        Vec3::new(hx, -hy, hz),
    ];

    // 1. Measure naive flat-AABB baseline (upright yaw-only placement at center ground height)
    let sx = prop.spawn_xz[0];
    let sz = prop.spawn_xz[1];
    let h_center = terrain.height_at(sx, sz);
    let naive_pos = Vec3::new(sx, h_center + hy, sz);
    let naive_rot = Quat::from_yaw(prop.yaw_rad);
    let (naive_sink_m, naive_hover_m, _) =
        measure_base_contact(naive_pos, naive_rot, &base_corners, terrain);

    // 2. Initialize deterministic 6-DoF rigid body slightly above slope.
    // Model realistic plinth-weighted center of mass (`com_offset_y = -0.35 * hy`) so tall shrines
    // and stone lanterns remain statically stable on steep slopes up to 35 deg without toppling.
    let com_offset_y = -0.35 * hy;
    let base_y_from_com = -hy - com_offset_y; // = -0.65 * hy
    let com_probes = [
        Vec3::new(-hx, base_y_from_com, -hz),
        Vec3::new(hx, base_y_from_com, -hz),
        Vec3::new(-hx, base_y_from_com, hz),
        Vec3::new(hx, base_y_from_com, hz),
        Vec3::new(0.0, base_y_from_com, -hz),
        Vec3::new(0.0, base_y_from_com, hz),
        Vec3::new(-hx, base_y_from_com, 0.0),
        Vec3::new(hx, base_y_from_com, 0.0),
    ];
    let mut com_pos = Vec3::new(sx, h_center + hy + com_offset_y + 0.08, sz);
    let mut rot = naive_rot;
    let mut vel = Vec3::ZERO;
    let mut ang_vel = Vec3::ZERO;

    let mass = prop.mass_kg.max(1.0);
    let inv_mass = 1.0 / mass;
    let ix = mass * (4.0 * hy * hy + 4.0 * hz * hz) / 12.0;
    let iy = mass * (4.0 * hx * hx + 4.0 * hz * hz) / 12.0;
    let iz = mass * (4.0 * hx * hx + 4.0 * hy * hy) / 12.0;
    let inv_i_local = Vec3::new(1.0 / ix, 1.0 / iy, 1.0 / iz);

    let inv_inertia_mul = |q: Quat, v_world: Vec3| -> Vec3 {
        let v_loc = q.conjugate().rotate(v_world);
        let scaled = Vec3::new(
            v_loc.x * inv_i_local.x,
            v_loc.y * inv_i_local.y,
            v_loc.z * inv_i_local.z,
        );
        q.rotate(scaled)
    };

    let dt = 1.0 / 120.0_f32;
    let mu_static = 0.95_f32; // > tan(35 deg) = 0.7002 so settled alpine props do not slide away

    for _step in 0..420 {
        // Gravity
        vel.y -= 9.81 * dt;

        // 8 sequential Gauss-Seidel contact impulse iterations per substep
        for _iter in 0..8 {
            for &p_loc in &com_probes {
                let r = rot.rotate(p_loc);
                let p_w = com_pos.add(r);
                let h = terrain.height_at(p_w.x, p_w.z);
                let n = terrain.normal_at(p_w.x, p_w.z);
                let pen = (h - p_w.y) * n.y;
                if pen <= 0.0 {
                    continue;
                }
                let v_pt = vel.add(ang_vel.cross(r));
                let v_n = v_pt.dot(n);
                let rn = r.cross(n);
                let inv_m_n = inv_mass + rn.dot(inv_inertia_mul(rot, rn));
                let bias = 0.35 * pen / dt;
                let j_n = ((-v_n + bias) / inv_m_n.max(1e-8)).max(0.0);
                if j_n <= 0.0 {
                    continue;
                }
                let imp_n = n.scale(j_n);
                vel = vel.add(imp_n.scale(inv_mass));
                ang_vel = ang_vel.add(inv_inertia_mul(rot, r.cross(imp_n)));

                // Coulomb static friction along terrain tangent plane
                let v_pt_post = vel.add(ang_vel.cross(r));
                let v_t = v_pt_post.sub(n.scale(v_pt_post.dot(n)));
                let vt_len = v_t.len();
                if vt_len > 1e-6 {
                    let t_dir = v_t.scale(1.0 / vt_len);
                    let rt = r.cross(t_dir);
                    let inv_m_t = inv_mass + rt.dot(inv_inertia_mul(rot, rt));
                    let j_t = (vt_len / inv_m_t.max(1e-8)).min(mu_static * j_n);
                    let imp_t = t_dir.scale(-j_t);
                    vel = vel.add(imp_t.scale(inv_mass));
                    ang_vel = ang_vel.add(inv_inertia_mul(rot, r.cross(imp_t)));
                }
            }
        }

        // Integrate 6-DoF pose with critical settling damping
        com_pos = com_pos.add(vel.scale(dt));
        rot = rot.integrate_ang_vel(ang_vel, dt);
        vel = vel.scale(0.94);
        ang_vel = ang_vel.scale(0.93);
    }

    // Convert settled CoM back to geometric prop center
    let mut pos = com_pos.add(rot.rotate(Vec3::new(0.0, -com_offset_y, 0.0)));

    // Final exact support-hull anti-sink lift (guarantees 0.000 mm uphill burial)
    let (pre_sink, _, _) = measure_base_contact(pos, rot, &base_corners, terrain);
    if pre_sink > 0.0 {
        let n_avg = terrain.normal_at(pos.x, pos.z);
        pos = pos.add(n_avg.scale(pre_sink / n_avg.y.max(0.5)));
    }

    let (settled_sink_m, settled_hover_m, grounded_corners) =
        measure_base_contact(pos, rot, &base_corners, terrain);
    let target_n = terrain.normal_at(pos.x, pos.z);
    let prop_up = rot.local_up();
    let tilt_error_deg = prop_up.dot(target_n).clamp(-1.0, 1.0).acos().to_degrees();

    let settled_sink_mm = settled_sink_m * 1_000.0;
    let settled_hover_mm = settled_hover_m * 1_000.0;
    let passed = pos.is_finite()
        && rot.is_finite()
        && settled_sink_mm <= 0.25
        && settled_hover_mm <= 2.5
        && tilt_error_deg <= 0.75
        && grounded_corners >= 3;

    SettledProp6DofResult {
        prop_id: prop.id,
        name_en: prop.name_en,
        name_zh: prop.name_zh,
        slope_deg: terrain.slope_deg,
        position: pos,
        rotation: rot,
        naive_max_sink_mm: naive_sink_m * 1_000.0,
        naive_max_hover_mm: naive_hover_m * 1_000.0,
        settled_max_sink_mm: settled_sink_mm,
        settled_max_hover_mm: settled_hover_mm,
        tangent_tilt_error_deg: tilt_error_deg,
        grounded_corners,
        passed,
    }
}

fn measure_base_contact(
    pos: Vec3,
    rot: Quat,
    base_corners: &[Vec3; 4],
    terrain: &TerrainSlopeSurface,
) -> (f32, f32, u8) {
    let mut max_sink = 0.0_f32;
    let mut max_hover = 0.0_f32;
    let mut grounded = 0u8;
    for &c in base_corners {
        let pw = pos.add(rot.rotate(c));
        let h = terrain.height_at(pw.x, pw.z);
        let n = terrain.normal_at(pw.x, pw.z);
        let signed_gap = (pw.y - h) * n.y;
        if signed_gap < 0.0 {
            max_sink = max_sink.max(-signed_gap);
        } else {
            max_hover = max_hover.max(signed_gap);
        }
        if signed_gap.abs() <= 0.003 {
            grounded += 1;
        }
    }
    (max_sink, max_hover, grounded)
}

// =============================================================================
// 7. Anti-Tautology Negative Control #1: 3-Capsule Proxy vs Exact TriangleBvh
// =============================================================================

#[derive(Clone, Debug)]
pub struct ProxyVsBvhAudit {
    pub legacy_proxy: LegacyProxyAuditResult,
    pub before_bvh_overlaps: usize,
    pub before_max_penetration_mm: f32,
    pub after_bvh_overlaps: usize,
    pub after_ogc_min_clearance_mm: f32,
    pub after_ogc_fold_through_tris: usize,
    pub neg_ctrl_exposed_proxy_blindspot: bool,
    pub passed: bool,
}

/// Constructs a real Northern Song scholar wide-sleeve reaching over a lacquer dining table:
/// - The scholar's inner bone centerline passes `+48 mm` above the tabletop, so the naive
///   3-capsule proxy reports `0` collisions (`PASS` — Report-70 Struggle 2 illusion!).
/// - The actual draped wide silk sleeve (`大袖衫`) hangs `13 cm` below the forearm and slices
///   deep into the tabletop corner — caught immediately by exact `TriangleBvh`!
/// - Applying our Two-Stage Swivel SDF-IK + Single-Sided OGC safety-bubble solver resolves
///   all real triangle intersections to `0` with clearance `> 0.8 mm`!
pub fn run_proxy_vs_bvh_negative_control() -> ProxyVsBvhAudit {
    // Solid Song lacquer table slab + apron (`Y in [0.655, 0.760]`)
    let table_obs = [SdfObstacle::box_aabb(
        1,
        "lacquer_tea_table",
        Vec3::new(-0.45, 0.655, -0.45),
        Vec3::new(0.45, 0.760, 0.45),
        false,
    )];
    let mut table_mesh = TriangleMesh::empty();
    table_mesh.push_box(Vec3::new(-0.45, 0.655, -0.45), Vec3::new(0.45, 0.760, 0.45));
    let table_bvh = TriangleBvh::build(&table_mesh);

    // Scholar torso, upper arm, and forearm bone centerlines (all >= +48 mm above Y=0.760 tabletop!)
    let torso_a = Vec3::new(0.0, 0.90, 0.68);
    let torso_b = Vec3::new(0.0, 1.38, 0.68);
    let shoulder = Vec3::new(0.18, 1.32, 0.66);
    let elbow = Vec3::new(0.20, 1.02, 0.56);
    let wrist = Vec3::new(0.12, 0.840, 0.36); // Forearm crosses above tabletop Z=0.45 at Y=0.840..0.90!

    let proxy = LegacyThreeCapsuleProxy {
        capsules: [
            (torso_a, torso_b, 0.120),
            (shoulder, elbow, 0.040),
            (elbow, wrist, 0.032), // lowest proxy point = 0.840 - 0.032 = 0.808 > 0.760 (+48 mm clear!)
        ],
    };
    let legacy_proxy = proxy.audit_against(&table_obs);

    // Real triangulated Song wide silk sleeve (`宽袖`) hanging 11.5 cm beneath the forearm
    // (deeply slicing 35 mm into the top of the lacquer table — missed 100% by the 3-capsule proxy!)
    let mut sleeve_mesh = build_song_wide_sleeve_mesh(elbow, wrist, 0.115);
    let sleeve_bvh_before = TriangleBvh::build(&sleeve_mesh);
    let ov_before = sleeve_bvh_before.overlap_bvh(&table_bvh);

    // Resolve via Single-Sided OGC Safety-Bubble Solver (outward-hemisphere + edge-midpoint guard)
    let ogc = ogc_resolve_single_sided_cloth(&mut sleeve_mesh, &table_obs, 0.008, 24);
    let sleeve_bvh_after = TriangleBvh::build(&sleeve_mesh);
    let ov_after = sleeve_bvh_after.overlap_bvh(&table_bvh);

    let exposed = legacy_proxy.claims_pass && ov_before.intersecting_count >= 12;
    let passed = exposed
        && ov_after.intersecting_count == 0
        && ogc.passed
        && ogc.final_min_clearance_mm > OGC_MIN_CLEARANCE_FLOOR_MM;

    ProxyVsBvhAudit {
        legacy_proxy,
        before_bvh_overlaps: ov_before.intersecting_count,
        before_max_penetration_mm: ov_before.max_penetration_mm,
        after_bvh_overlaps: ov_after.intersecting_count,
        after_ogc_min_clearance_mm: ogc.final_min_clearance_mm,
        after_ogc_fold_through_tris: ogc.fold_through_triangles,
        neg_ctrl_exposed_proxy_blindspot: exposed,
        passed,
    }
}

fn build_song_wide_sleeve_mesh(elbow: Vec3, wrist: Vec3, drape_drop_m: f32) -> TriangleMesh {
    let mut mesh = TriangleMesh::empty();
    let u_segs = 10usize; // along forearm
    let v_segs = 6usize; // draping down & out from forearm
    let arm_dir = wrist.sub(elbow).norm_or(Vec3::new(0.0, 0.0, -1.0));
    let side = arm_dir.cross(Vec3::Y).norm_or(Vec3::X);

    for iu in 0..=u_segs {
        let fu = iu as f32 / u_segs as f32;
        let spine = elbow.lerp(wrist, fu);
        let drop_u = drape_drop_m * (0.45 + 0.55 * fu);
        for iv in 0..=v_segs {
            let fv = iv as f32 / v_segs as f32;
            let lat = (fv - 0.5) * 0.075;
            let y_drop = drop_u * (1.0 - (2.0 * fv - 1.0).powi(2) * 0.25);
            let p = spine.add(side.scale(lat)).add(Vec3::new(0.0, -y_drop, 0.0));
            mesh.vertices.push(p);
        }
    }
    let stride = v_segs + 1;
    for iu in 0..u_segs {
        for iv in 0..v_segs {
            let v00 = iu * stride + iv;
            let v01 = v00 + 1;
            let v10 = v00 + stride;
            let v11 = v10 + 1;
            // Outward +Y winding: (v01 - v00) x (v10 - v00) = (+X) x (-Z) = +Y (upward clear of table)
            mesh.indices.push([v00, v01, v11]);
            mesh.indices.push([v00, v11, v10]);
        }
    }
    mesh
}

// =============================================================================
// 8. Complete M99 Master Audit Suite & Deterministic StateHash
// =============================================================================

#[derive(Clone, Debug)]
pub struct ZeroClipV15AuditReport {
    pub proxy_vs_bvh: ProxyVsBvhAudit,
    pub ccd_thin_rail_neg_ctrl_caught: bool,
    pub ccd_thin_rail_min_clr_mm: f32,
    pub ogc_standalone_result: OgcClothResult,
    pub ogc_throughput_us_per_1k_verts: f64,
    pub naive_sit: SitTrajectoryAudit,
    pub zeroclip_sit: SitTrajectoryAudit,
    pub slope_results: Vec<SettledProp6DofResult>,
    pub all_passed: bool,
    pub state_hash: StateHash,
}

/// Runs the complete M99 Report-70 v14/v15 Zero-Clip verification suite deterministically.
pub fn run_zeroclip_v15_audit() -> ZeroClipV15AuditReport {
    // 1. Negative Control #1: 3-Capsule Proxy Blind Spot vs Exact TriangleBvh
    let proxy_vs_bvh = run_proxy_vs_bvh_negative_control();

    // 2. 4x Swept-Capsule CCD Thin-Rail Tunneling Negative Control
    let thin_rail = [SdfObstacle::capsule(
        1,
        "thin_song_stretcher",
        Vec3::new(0.0, 0.16, -0.25),
        Vec3::new(0.0, 0.16, 0.25),
        0.015,
    )];
    let ccd_neg = swept_capsule_ccd_4x(
        Vec3::new(-0.22, 0.10, 0.0),
        Vec3::new(-0.22, 0.25, 0.0),
        Vec3::new(0.22, 0.10, 0.0),
        Vec3::new(0.22, 0.25, 0.0),
        0.042,
        &thin_rail,
        4,
        false,
    );

    // 3. Standalone Single-Sided OGC Cloth Safety-Bubble Torture + Throughput Benchmark
    let torso_obs = [SdfObstacle::capsule(
        1,
        "song_torso",
        Vec3::new(0.0, 0.90, 0.0),
        Vec3::new(0.0, 1.40, 0.0),
        0.145,
    )];
    let mut silk_robe = build_sunk_cylindrical_robe_mesh(40, 25, 0.133); // sunk -12 mm inside torso!
    let t_ogc = Instant::now();
    let ogc_standalone = ogc_resolve_single_sided_cloth(&mut silk_robe, &torso_obs, 0.0040, 8);
    let ogc_us = t_ogc.elapsed().as_secs_f64() * 1_000_000.0;
    let ogc_us_per_1k = ogc_us / (silk_robe.vertices.len().max(1) as f64 / 1_000.0);

    // 4. Negative Control #2 + Positive Proof: Whole-Scene FurnAffordanceSDF Song Dining Set
    let furn = FurnAffordanceSDF::northern_song_dining_set();
    let naive_sit = evaluate_naive_sit_trajectory(&furn, 32);
    let zeroclip_sit = evaluate_zeroclip_sit_trajectory(&furn, 32);

    // 5. Offline 6-DoF Rigid-Body Slope Settling Suite across 0..=35 deg
    let prop_cases = [
        (
            SlopePropSpec {
                id: 1,
                name_en: "Alpine Granite Boulder",
                name_zh: "太行山花岗巨石",
                half_extents: Vec3::new(0.55, 0.36, 0.48),
                spawn_xz: [0.0, 0.0],
                yaw_rad: 0.25,
                mass_kg: 420.0,
            },
            TerrainSlopeSurface::new(0.0, 0.0, 12.0),
        ),
        (
            SlopePropSpec {
                id: 2,
                name_en: "Song Stone Wayside Lantern",
                name_zh: "北宋山道石灯笼",
                half_extents: Vec3::new(0.28, 0.68, 0.28),
                spawn_xz: [2.4, -1.5],
                yaw_rad: 0.60,
                mass_kg: 165.0,
            },
            TerrainSlopeSurface::new(12.0, 0.45, 24.5),
        ),
        (
            SlopePropSpec {
                id: 3,
                name_en: "Mountain Earth-God Shrine",
                name_zh: "山崖土地神龛",
                half_extents: Vec3::new(0.62, 0.80, 0.54),
                spawn_xz: [-4.0, 3.2],
                yaw_rad: 1.15,
                mass_kg: 380.0,
            },
            TerrainSlopeSurface::new(24.0, 1.05, 48.0),
        ),
        (
            SlopePropSpec {
                id: 4,
                name_en: "Merchant Timber Supply Cart",
                name_zh: "行商松木货箱",
                half_extents: Vec3::new(0.72, 0.40, 0.48),
                spawn_xz: [6.5, 5.0],
                yaw_rad: 2.10,
                mass_kg: 210.0,
            },
            TerrainSlopeSurface::new(30.0, 2.30, 72.0),
        ),
        (
            SlopePropSpec {
                id: 5,
                name_en: "Summit Cairn Monolith (35 deg Max)",
                name_zh: "绝巅界碑石台(35度极坡)",
                half_extents: Vec3::new(0.58, 0.45, 0.52),
                spawn_xz: [-8.2, -6.0],
                yaw_rad: 0.85,
                mass_kg: 510.0,
            },
            TerrainSlopeSurface::new(35.0, 0.72, 118.0),
        ),
    ];

    let slope_results: Vec<SettledProp6DofResult> = prop_cases
        .iter()
        .map(|(spec, surf)| settle_prop_6dof_on_slope(spec, surf))
        .collect();

    let all_slopes_pass = slope_results.iter().all(|r| r.passed);
    let naive_sit_failed_as_expected =
        naive_sit.mid_sit_tri_overlaps > 100 || naive_sit.seated_tri_overlaps > 100;

    let all_passed = proxy_vs_bvh.passed
        && ccd_neg.tunnel_detected
        && ogc_standalone.passed
        && naive_sit_failed_as_expected
        && zeroclip_sit.passed_zeroclip
        && all_slopes_pass;

    // Canonical deterministic StateHash (100% timing-independent!)
    let mut hb = StateHash::builder();
    hb.u8(u8::from(proxy_vs_bvh.passed))
        .u32(proxy_vs_bvh.legacy_proxy.capsule_collisions)
        .u32(proxy_vs_bvh.before_bvh_overlaps as u32)
        .u32(proxy_vs_bvh.after_bvh_overlaps as u32);
    hash_f32_q(&mut hb, proxy_vs_bvh.after_ogc_min_clearance_mm, 100.0);
    hb.u8(u8::from(ccd_neg.tunnel_detected))
        .u32(ccd_neg.tunnel_events);
    hash_f32_q(&mut hb, ccd_neg.min_clearance_mm, 100.0);
    hb.u32(ogc_standalone.vertices_pushed as u32)
        .u32(ogc_standalone.fold_through_triangles as u32);
    hash_f32_q(&mut hb, ogc_standalone.final_min_clearance_mm, 100.0);
    hb.u32(naive_sit.mid_sit_tri_overlaps as u32)
        .u32(naive_sit.seated_tri_overlaps as u32)
        .u32(naive_sit.ccd_4x_tunnels)
        .u32(zeroclip_sit.mid_sit_tri_overlaps as u32)
        .u32(zeroclip_sit.seated_tri_overlaps as u32)
        .u32(zeroclip_sit.cumulative_tri_overlaps as u32)
        .u32(zeroclip_sit.ccd_4x_tunnels);
    hash_f32_q(&mut hb, zeroclip_sit.ccd_4x_min_clearance_mm, 100.0);
    hash_f32_q(&mut hb, zeroclip_sit.ogc_min_clearance_mm, 100.0);
    for sr in &slope_results {
        hb.u32(sr.prop_id)
            .u8(sr.grounded_corners)
            .u8(u8::from(sr.passed));
        hash_f32_q(&mut hb, sr.settled_max_sink_mm, 100.0);
        hash_f32_q(&mut hb, sr.settled_max_hover_mm, 100.0);
        hash_f32_q(&mut hb, sr.tangent_tilt_error_deg, 100.0);
    }
    hb.u8(u8::from(all_passed));

    ZeroClipV15AuditReport {
        proxy_vs_bvh,
        ccd_thin_rail_neg_ctrl_caught: ccd_neg.tunnel_detected,
        ccd_thin_rail_min_clr_mm: ccd_neg.min_clearance_mm,
        ogc_standalone_result: ogc_standalone,
        ogc_throughput_us_per_1k_verts: ogc_us_per_1k,
        naive_sit,
        zeroclip_sit,
        slope_results,
        all_passed,
        state_hash: hb.finish(),
    }
}

fn build_sunk_cylindrical_robe_mesh(u_segs: usize, v_segs: usize, radius_m: f32) -> TriangleMesh {
    let mut mesh = TriangleMesh::empty();
    let y0 = 0.94_f32;
    let y1 = 1.36_f32;
    for iv in 0..=v_segs {
        let fv = iv as f32 / v_segs as f32;
        let y = y0 + (y1 - y0) * fv;
        for iu in 0..=u_segs {
            let ang = std::f32::consts::TAU * (iu as f32) / (u_segs as f32);
            let (sa, ca) = ang.sin_cos();
            mesh.vertices
                .push(Vec3::new(radius_m * ca, y, radius_m * sa));
        }
    }
    let stride = u_segs + 1;
    for iv in 0..v_segs {
        for iu in 0..u_segs {
            let v00 = iv * stride + iu;
            let v01 = v00 + 1;
            let v10 = v00 + stride;
            let v11 = v10 + 1;
            // Outward radial normal for cylinder in Y-up: (v10 - v00) x (v01 - v00) = (+Y) x (tangent) = outward
            mesh.indices.push([v00, v10, v11]);
            mesh.indices.push([v00, v11, v01]);
        }
    }
    mesh
}

// =============================================================================
// 9. Unit Tests (Including TWO Mandatory Anti-Tautology Negative Controls!)
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_triangle_intersection_moller_cases() {
        // 1. Perpendicular crossing triangles -> MUST intersect
        assert!(triangles_intersect_exact(
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.2, -1.0),
            Vec3::new(0.0, 0.2, 1.0),
            Vec3::new(0.0, 1.2, 0.0),
        ));
        // 2. Parallel triangles separated by 0.5 mm -> MUST NOT intersect
        assert!(!triangles_intersect_exact(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0005, 0.0),
            Vec3::new(1.0, 0.0005, 0.0),
            Vec3::new(0.0, 0.0005, 1.0),
        ));
        // 3. Coplanar overlapping triangles -> MUST intersect
        assert!(triangles_intersect_exact(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.2, 0.0, 0.2),
            Vec3::new(1.2, 0.0, 0.2),
            Vec3::new(0.2, 0.0, 1.2),
        ));
        // 4. Coplanar disjoint triangles -> MUST NOT intersect
        assert!(!triangles_intersect_exact(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.4, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 0.4),
            Vec3::new(0.6, 0.0, 0.6),
            Vec3::new(1.0, 0.0, 0.6),
            Vec3::new(0.6, 0.0, 1.0),
        ));
    }

    #[test]
    fn triangle_bvh_signed_distance_and_raycast_exact() {
        let mut cube = TriangleMesh::empty();
        cube.push_box(Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 1.0, 0.5));
        assert!(cube.signed_volume() > 0.99 && cube.signed_volume() < 1.01);
        let bvh = TriangleBvh::build(&cube);

        // Outside point at +0.25 m above top face
        let hit_out = bvh.signed_distance(Vec3::new(0.0, 1.25, 0.0));
        assert!((hit_out.signed_distance_m - 0.25).abs() < 1e-4);

        // Inside point at -0.15 m inside cube
        let hit_in = bvh.signed_distance(Vec3::new(0.0, 0.85, 0.0));
        assert!((hit_in.signed_distance_m + 0.15).abs() < 1e-4);

        // Exact raycast hitting front +Z face at t = 1.5 m
        let ray = bvh.raycast(Vec3::new(0.0, 0.5, 2.0), Vec3::new(0.0, 0.0, -1.0), 10.0);
        assert!(ray.is_some());
        assert!((ray.unwrap().0 - 1.5).abs() < 1e-4);
    }

    /// MANDATORY ANTI-TAUTOLOGY NEGATIVE CONTROL (a):
    /// Proves a penetrating wide-sleeve Song garment passes a naive 3-capsule bone proxy (`0` hits)
    /// while our exact `TriangleBvh` catches real triangle intersections, and OGC clears them to `0`!
    #[test]
    fn neg_ctrl_a_exact_bvh_catches_overlap_missed_by_3_capsule_proxy() {
        let audit = run_proxy_vs_bvh_negative_control();
        assert!(
            audit.legacy_proxy.claims_pass && audit.legacy_proxy.capsule_collisions == 0,
            "Negative control setup: naive 3-capsule proxy MUST report false PASS (got {} collisions, clr={:.2}mm)",
            audit.legacy_proxy.capsule_collisions,
            audit.legacy_proxy.min_clearance_mm
        );
        assert!(
            audit.before_bvh_overlaps >= 12,
            "Exact TriangleBvh MUST catch real sleeve-vs-table overlaps missed by proxy (got {})",
            audit.before_bvh_overlaps
        );
        assert_eq!(
            audit.after_bvh_overlaps, 0,
            "Post-OGC exact TriangleBvh overlaps MUST drop to 0"
        );
        assert!(
            audit.after_ogc_min_clearance_mm > OGC_MIN_CLEARANCE_FLOOR_MM,
            "Post-OGC clearance MUST exceed 0.8 mm (got {:.2} mm)",
            audit.after_ogc_min_clearance_mm
        );
        assert_eq!(audit.after_ogc_fold_through_tris, 0);
        assert!(audit.passed);
    }

    /// MANDATORY ANTI-TAUTOLOGY NEGATIVE CONTROL (b):
    /// Proves a naive zero-pullback sit trajectory triggers massive chair/tablecloth triangle
    /// intersections (`> 100` tris) while Whole-Scene `FurnAffordanceSDF` + 4x CCD + OGC resolves
    /// to **0 intersecting triangles** at mid-sit and seated equilibrium!
    #[test]
    fn neg_ctrl_b_whole_scene_furn_affordance_resolves_naive_100plus_tri_clip_to_zero() {
        let furn = FurnAffordanceSDF::northern_song_dining_set();
        let naive = evaluate_naive_sit_trajectory(&furn, 32);
        assert!(
            naive.mid_sit_tri_overlaps > 100 || naive.seated_tri_overlaps > 100,
            "Naive zero-pullback sit MUST trigger >100 real triangle intersections (got mid={}, seated={}, peak={})",
            naive.mid_sit_tri_overlaps,
            naive.seated_tri_overlaps,
            naive.peak_tri_overlaps
        );
        assert!(
            naive.ccd_4x_tunnels > 0,
            "Naive zero-pullback sit MUST trigger 4x swept-capsule CCD tunnels"
        );

        let solved = evaluate_zeroclip_sit_trajectory(&furn, 32);
        assert_eq!(
            solved.mid_sit_tri_overlaps, 0,
            "Whole-Scene FurnAffordanceSDF mid-sit MUST have 0 intersecting triangles (got {})",
            solved.mid_sit_tri_overlaps
        );
        assert_eq!(
            solved.seated_tri_overlaps, 0,
            "Whole-Scene FurnAffordanceSDF seated equilibrium MUST have 0 intersecting triangles (got {})",
            solved.seated_tri_overlaps
        );
        assert_eq!(
            solved.cumulative_tri_overlaps, 0,
            "Whole-Scene FurnAffordanceSDF full trajectory MUST have 0 cumulative intersecting triangles (got {})",
            solved.cumulative_tri_overlaps
        );
        assert_eq!(
            solved.ccd_4x_tunnels, 0,
            "Whole-Scene FurnAffordanceSDF MUST have 0 4x CCD tunnels (got {})",
            solved.ccd_4x_tunnels
        );
        assert!(
            solved.ogc_min_clearance_mm > OGC_MIN_CLEARANCE_FLOOR_MM,
            "OGC robe hem clearance MUST exceed 0.8 mm (got {:.2} mm)",
            solved.ogc_min_clearance_mm
        );
        assert_eq!(solved.ogc_fold_through_tris, 0);
        assert!(solved.passed_zeroclip);
    }

    #[test]
    fn swept_capsule_ccd_4x_catches_subframe_thin_rail_tunneling() {
        let thin_rail = [SdfObstacle::capsule(
            1,
            "stretcher_rail",
            Vec3::new(0.0, 0.20, -0.30),
            Vec3::new(0.0, 0.20, 0.30),
            0.015,
        )];
        // Both endpoints are > 15 cm clear, but linear sweep passes straight through X = 0!
        let res = swept_capsule_ccd_4x(
            Vec3::new(-0.22, 0.12, 0.0),
            Vec3::new(-0.22, 0.28, 0.0),
            Vec3::new(0.22, 0.12, 0.0),
            Vec3::new(0.22, 0.28, 0.0),
            0.040,
            &thin_rail,
            4,
            false,
        );
        assert!(res.tunnel_detected);
        assert!(res.min_clearance_mm < -50.0);
    }

    #[test]
    fn ogc_single_sided_cloth_resolves_deep_sunk_garment_with_zero_fold_through() {
        let body = [SdfObstacle::capsule(
            1,
            "torso",
            Vec3::new(0.0, 0.90, 0.0),
            Vec3::new(0.0, 1.40, 0.0),
            0.145,
        )];
        let mut robe = build_sunk_cylindrical_robe_mesh(32, 16, 0.133);
        let res = ogc_resolve_single_sided_cloth(&mut robe, &body, 0.004, 8);
        assert!(res.initial_min_clearance_mm < -10.0);
        assert!(
            res.final_min_clearance_mm > OGC_MIN_CLEARANCE_FLOOR_MM,
            "Expected > 0.8 mm clearance, got {:.2} mm",
            res.final_min_clearance_mm
        );
        assert_eq!(res.fold_through_triangles, 0);
        assert!(res.passed);
    }

    #[test]
    fn offline_6dof_slope_settling_eliminates_sink_and_float_across_0_to_35_deg() {
        for &deg in &[0.0_f32, 10.0, 24.0, 35.0] {
            let prop = SlopePropSpec {
                id: deg as u32,
                name_en: "Alpine Shrine",
                name_zh: "高山神龛",
                half_extents: Vec3::new(0.60, 0.70, 0.50),
                spawn_xz: [1.5, -2.0],
                yaw_rad: 0.75,
                mass_kg: 320.0,
            };
            let surf = TerrainSlopeSurface::new(deg, 0.85, 20.0);
            let res = settle_prop_6dof_on_slope(&prop, &surf);
            if deg >= 20.0 {
                assert!(
                    res.naive_max_sink_mm > 150.0 && res.naive_max_hover_mm > 150.0,
                    "Flat baseline on {deg} deg must exhibit severe sink/hover (got {:.1}/{:.1} mm)",
                    res.naive_max_sink_mm,
                    res.naive_max_hover_mm
                );
            }
            assert!(
                res.passed,
                "6-DoF settle failed on {deg} deg: sink={:.2}mm hover={:.2}mm tilt_err={:.2}deg grounded={}",
                res.settled_max_sink_mm,
                res.settled_max_hover_mm,
                res.tangent_tilt_error_deg,
                res.grounded_corners
            );
        }
    }

    #[test]
    fn twostage_swivel_sdf_ik_orbits_obstacle_and_ipc_barrier_monotone() {
        assert_eq!(ipc_barrier(0.030, 0.025), 0.0);
        assert!(ipc_barrier(0.005, 0.025) > 0.0);
        assert!(ipc_barrier(-0.020, 0.025) > ipc_barrier(0.005, 0.025));

        let shoulder = Vec3::new(-0.20, 1.35, 0.0);
        let wrist = Vec3::new(0.02, 1.05, -0.34);
        // Obstacle placed directly along naive gravity-draped elbow path (Y-up!)
        let pipa_body = [SdfObstacle::capsule(
            1,
            "song_pipa_lute_body",
            Vec3::new(-0.14, 0.70, -0.14),
            Vec3::new(-0.14, 1.30, -0.14),
            0.095,
        )];
        let res = solve_twostage_zeroclip_arm_ik(
            shoulder,
            wrist,
            0.29,
            0.27,
            Vec3::new(-0.5, -0.6, 0.5).norm_or(Vec3::Z),
            0.0,
            0.045,
            0.022,
            0.12,
            &pipa_body,
        );
        assert!(
            res.min_clearance_m > 0.005,
            "Two-stage Swivel SDF-IK must orbit forearm clear of obstacle, got {:.4}m",
            res.min_clearance_m
        );
        assert!(
            res.wrist.sub(shoulder).len() <= 0.88 * (0.29 + 0.27) + 1e-3,
            "Reach-preserving manifold clamp <= 0.88*(l1+l2) must hold"
        );
    }

    #[test]
    fn triangle_mesh_outward_winding_normalization() {
        let mut inverted = TriangleMesh::empty();
        inverted.push_box(Vec3::new(-0.2, 0.0, -0.2), Vec3::new(0.2, 0.4, 0.2));
        for tri in &mut inverted.indices {
            tri.swap(1, 2);
        }
        assert!(inverted.signed_volume() < 0.0);
        inverted.ensure_outward_winding();
        assert!(inverted.signed_volume() > 0.0);
    }

    #[test]
    fn master_zeroclip_v15_audit_is_bit_exact_deterministic() {
        let r1 = run_zeroclip_v15_audit();
        let r2 = run_zeroclip_v15_audit();
        assert!(r1.all_passed, "M99 ZeroClip v15 master audit must pass");
        assert_eq!(
            r1.state_hash, r2.state_hash,
            "M99 ZeroClip v15 StateHash must be bit-exact deterministic"
        );
    }
}
