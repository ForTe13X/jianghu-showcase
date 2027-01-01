//! Body proxies and observations of the finished panels. Solver feedback
//! belongs to an earlier stage and cannot describe the published garment.
use super::*;

/// The three panels share an ordered grid. The owner also keeps its
/// contact scratch so switching dimensions or despawning never affects
/// an unrelated character.
#[derive(Clone, Debug)]
pub(super) struct PanelContact {
    grid: (usize, usize),
    mesh: TriangleMesh,
    workspace: OgcWorkspace,
}

impl Default for PanelContact {
    fn default() -> Self {
        Self {
            grid: (0, 0),
            mesh: TriangleMesh::empty(),
            workspace: default(),
        }
    }
}

impl PanelContact {
    pub(super) fn project(
        &mut self,
        panel: &CharacterClothPanel,
        body: &[SdfObstacle],
        clearance: f32,
    ) -> (&TriangleMesh, jianghu_world::OgcClothResult) {
        let (nx, ny) = (panel.nx, panel.ny);
        if self.grid != (nx, ny) {
            self.mesh.indices.clear();
            for y in 0..ny - 1 {
                for x in 0..nx - 1 {
                    let a = y * nx + x;
                    // Preserve the outward winding and triangle order.
                    self.mesh
                        .indices
                        .extend([[a, a + nx + 1, a + nx], [a, a + 1, a + nx + 1]]);
                }
            }
            self.grid = (nx, ny);
        }
        self.mesh.vertices.clear();
        self.mesh
            .vertices
            .extend(panel.positions.iter().copied().map(point));
        let result = self.workspace.resolve(&mut self.mesh, body, clearance, 2);
        (&self.mesh, result)
    }
}

fn point(p: Vec3) -> ZcVec3 {
    ZcVec3::new(p.x, p.y, p.z)
}

/// Split the back at the chest and use the two upper legs under the hem.
/// A shoulder span covers the gap between the spine and the moving arms.
pub(super) fn posed_body(yoke: &Yoke) -> [SdfObstacle; 8] {
    let up = yoke.rotation * Vec3::Y;
    let back = yoke.rotation * Vec3::NEG_Z;
    let [[left, elbow_l], [right, elbow_r]] = yoke.arms;
    let [[hip_l, knee_l], [hip_r, knee_r]] = yoke.legs;
    let shoulder = (left + right) * 0.5 - up * 0.065 - back * 0.038;
    let span = (left - right) * 0.31;
    let chest = yoke.chest - back * 0.045;
    let capsule =
        |id, name, a, b, radius| SdfObstacle::capsule(id, name, point(a), point(b), radius);
    [
        capsule(1, "waist", yoke.pelvis - back * 0.045, chest, 0.123),
        capsule(2, "back", chest, shoulder, 0.123),
        capsule(3, "shoulders", shoulder - span, shoulder + span, 0.120),
        capsule(
            4,
            "head",
            yoke.neck - back * 0.034,
            yoke.head - back * 0.015,
            0.078,
        ),
        capsule(5, "l_arm", left, elbow_l, 0.058),
        capsule(6, "r_arm", right, elbow_r, 0.058),
        capsule(7, "l_thigh", hip_l, knee_l, 0.082),
        capsule(8, "r_thigh", hip_r, knee_r, 0.082),
    ]
}

/// Sample all panel vertices and both sides of the actual 4 mm shell.
/// Negative values deliberately survive. An invalid vertex invalidates
/// the observation rather than disappearing through floating-point min.
fn separation(p: Vec3, body: &[SdfObstacle], audit: Option<&TriangleBvh>) -> f32 {
    if !p.is_finite() {
        return f32::NEG_INFINITY;
    }
    let p = point(p);
    let mut distance = f32::INFINITY;
    for shape in body {
        let d = shape.signed_dist_and_normal(p).0;
        if !d.is_finite() {
            return f32::NEG_INFINITY;
        }
        distance = distance.min(d);
    }
    if let Some(hit) = audit.and_then(|bvh| bvh.signed_distance_within(p, 0.12)) {
        distance = distance.min(hit.signed_distance_m);
    }
    distance
}

impl CharacterGarmentCloth {
    /// The billow limit and layer lock both run after the first contact
    /// solve. Finish one layer before using its surface for the next.
    pub(super) fn finish_layers(&mut self, body: &[SdfObstacle], yoke: Option<&Yoke>) {
        for layer in 0..self.panels.len() {
            let (inside, rest) = self.panels.split_at_mut(layer);
            let panel = &mut rest[0];
            let inner = inside.last();
            let normals = inner.map(CharacterClothPanel::compute_normals);
            let offset = if self.anchor.is_some() { panel.nx } else { 0 };
            let surface = inner.zip(normals.as_deref());
            if let Some(pose) = yoke {
                super::drape::relax(panel, pose, surface, layer);
            } else if let Some((inner, n)) = surface {
                apply_dqs_jacobian_outer_lock(
                    &inner.positions[offset..],
                    &n[offset..],
                    &mut panel.positions[offset..],
                    OGC_LAYER_GAP_M,
                );
            }
            for i in panel.nx..panel.positions.len() {
                let p = &mut panel.positions[i];
                if self.anchor.is_some() {
                    let support = surface.map(|(inner, n)| (inner.positions[i], n[i]));
                    settle_vertex(p, body, support);
                }
                // Limit Verlet velocity after all projections. A correction
                // on a sharp turn must not become a kick on the next step.
                let step = *p - panel.prev_positions[i];
                if step.length_squared() > 0.04 * 0.04 {
                    panel.prev_positions[i] = *p - step.normalize() * 0.04;
                }
            }
        }
    }

    pub(super) fn measure(
        &mut self,
        body: &[SdfObstacle],
        audit: Option<&TriangleBvh>,
        folds: u32,
    ) {
        let mut distance = f32::INFINITY;
        for panel in &self.panels {
            for &p in &panel.positions {
                distance = distance.min(separation(p, body, audit));
            }
        }
        let mantle = &self.panels[2];
        let mut shell = f32::INFINITY;
        for (&p, n) in mantle.positions.iter().zip(mantle.compute_normals()) {
            for side in [-1., 1.] {
                shell = shell.min(separation(p + n * (HALF_THICKNESS_M * side), body, audit));
            }
        }
        self.last_min_margin_mm = distance.min(shell) * 1000.;
        self.last_shell_margin_mm = shell * 1000.;
        self.last_solver_folds = folds;
        self.last_clip_tris = audit.map_or(0, |body| self.overlaps(body));
    }

    // A separate triangle test against the supplied audit mesh. Runtime
    // vertex clearances cannot establish absence of edge intersections.
    fn overlaps(&self, body: &TriangleBvh) -> u32 {
        let mut mesh = TriangleMesh::empty();
        for panel in &self.panels {
            let base = mesh.vertices.len();
            mesh.vertices
                .extend(panel.positions.iter().copied().map(point));
            for iy in 0..panel.ny - 1 {
                for ix in 0..panel.nx - 1 {
                    let a = base + panel.idx(ix, iy);
                    let b = a + 1;
                    let d = a + panel.nx;
                    let c = d + 1;
                    mesh.indices.extend([[a, d, c], [a, c, b]]);
                }
            }
        }
        TriangleBvh::build(&mesh)
            .overlap_bvh(body)
            .intersecting_pairs
            .len() as u32
    }
}

/// Alternate anatomical and layer constraints on a free vertex only.
/// Four millimetres at the centre also reserves the shell's half thickness.
/// Stop after bounded work in a pinch. The independent measurement keeps
/// any residual penetration visible.
fn settle_vertex(p: &mut Vec3, body: &[SdfObstacle], support: Option<(Vec3, Vec3)>) {
    for _ in 0..4 {
        let mut changed = false;
        for shape in body {
            let (distance, n) = shape.signed_dist_and_normal(point(*p));
            if distance < OGC_LAYER_GAP_M - 1e-6 {
                *p += Vec3::new(n.x, n.y, n.z) * (OGC_LAYER_GAP_M - distance);
                changed = true;
            }
        }
        if !changed {
            break;
        }
        if let Some((base, n)) = support {
            let gap = (*p - base).dot(n);
            if gap < OGC_LAYER_GAP_M {
                *p += n * (OGC_LAYER_GAP_M - gap);
            }
        }
    }
}
