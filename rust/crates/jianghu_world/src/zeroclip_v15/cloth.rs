//! Single-sided cloth contact. Topology survives between poses, while
//! the displacement bounds, normals and outcome always come from this call.
use super::{
    Aabb3, OGC_MIN_CLEARANCE_FLOOR_MM, OGC_OUTWARD_HEMISPHERE_DOT, OgcClothResult, SdfObstacle,
    SdfObstacleKind, TriangleMesh, Vec3, min_cloth_clearance_m,
};
use std::ops::{Add, Sub};

#[cfg(test)]
mod tests;

/// Computes SIGGRAPH-2025 OGC per-vertex safety bubble radii: `0.45 * min_incident_edge_length`.
pub fn compute_ogc_safety_bubbles(vertices: &[Vec3], triangles: &[[usize; 3]]) -> Vec<f32> {
    let mut radii = Vec::new();
    write_bubbles(vertices, triangles, &mut radii);
    radii
}

fn write_bubbles(vertices: &[Vec3], triangles: &[[usize; 3]], min_edge: &mut Vec<f32>) {
    min_edge.clear();
    min_edge.resize(vertices.len(), f32::INFINITY);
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
    for e in min_edge {
        *e = if e.is_finite() { 0.45 * *e } else { 0.008 };
    }
}

/// Single-use contact projection. Live panels can reuse an [OgcWorkspace].
pub fn ogc_resolve_single_sided_cloth(
    mesh: &mut TriangleMesh,
    obstacles: &[SdfObstacle],
    target_offset_m: f32,
    iterations: usize,
) -> OgcClothResult {
    OgcWorkspace::default().resolve(mesh, obstacles, target_offset_m, iterations)
}

/// Reusable per-owner scratch for single-sided cloth contact. Indexed
/// connectivity determines adjacency. Positions, normals, obstacle data
/// and per-call flags must never leak across actors or layers.
#[derive(Clone, Debug, Default)]
pub struct OgcWorkspace {
    bounds: Vec<Aabb3>,
    topology: Vec<[usize; 3]>,
    neighbours: Vec<Vec<usize>>,
    normals: Vec<Vec3>,
    faces: Vec<Vec3>,
    bubbles: Vec<f32>,
    pushed: Vec<bool>,
    snapshot: Vec<Vec3>,
}

/// Cull body capsules only. The exact SDF still decides every possible contact,
/// including all non-capsule furniture. Keep a rounding margin at world scale
/// for projecting onto the segment and adding the radius and target offset.
fn contact_bounds(body: &SdfObstacle, offset: f32) -> Aabb3 {
    if !matches!(body.kind, SdfObstacleKind::Capsule { .. }) {
        return Aabb3 {
            min: Aabb3::EMPTY.max,
            max: Aabb3::EMPTY.min,
        };
    }
    let b = body.aabb();
    let m = b.min;
    let n = b.max;
    let scale = [m.x, m.y, m.z, n.x, n.y, n.z, offset]
        .into_iter()
        .map(f32::abs)
        .fold(1., f32::max);
    let pad = offset + 16. * f32::EPSILON * scale;
    let inflate = Vec3::new(pad, pad, pad);
    Aabb3 {
        min: m.sub(inflate),
        max: n.add(inflate),
    }
}

#[inline]
fn outside(p: Vec3, b: &Aabb3) -> bool {
    p.x < b.min.x
        || p.x > b.max.x
        || p.y < b.min.y
        || p.y > b.max.y
        || p.z < b.min.z
        || p.z > b.max.z
}

impl OgcWorkspace {
    fn prepare(&mut self, mesh: &TriangleMesh) {
        let n = mesh.vertices.len();
        if self.neighbours.len() != n || self.topology != mesh.indices {
            self.topology.clone_from(&mesh.indices);
            self.neighbours.resize_with(n, Vec::new);
            for row in &mut self.neighbours {
                row.clear();
            }
            // Keep first-use order. It fixes the summation order during relaxation.
            for &[i, j, k] in &mesh.indices {
                for (a, b) in [(i, j), (j, k), (k, i)] {
                    if !self.neighbours[a].contains(&b) {
                        self.neighbours[a].push(b);
                    }
                    if !self.neighbours[b].contains(&a) {
                        self.neighbours[b].push(a);
                    }
                }
            }
        }
        mesh.write_vertex_normals(&mut self.normals);
        self.faces.clear();
        self.faces.extend(mesh.indices.iter().map(|&[i, j, k]| {
            let a = mesh.vertices[i];
            mesh.vertices[j]
                .sub(a)
                .cross(mesh.vertices[k].sub(a))
                .norm_or(Vec3::Y)
        }));
        write_bubbles(&mesh.vertices, &mesh.indices, &mut self.bubbles);
        self.snapshot.resize(n, Vec3::ZERO);
        self.pushed.clear();
        self.pushed.resize(n, false);
    }

    /// Project an indexed mesh and return the signed distances before and
    /// after the solve. The one-shot entry point uses this same method.
    pub fn resolve(
        &mut self,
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

        let initial_min_clr = min_cloth_clearance_m(&mesh.vertices, obstacles);
        let effective_offset = target_offset_m.max(0.0022);
        // If both sets of probes are clear, no vertex can be pushed on any
        // iteration. Tangential relaxation only runs on pushed vertices.
        if initial_min_clr.is_finite()
            && initial_min_clr >= effective_offset
            && mesh.indices.iter().all(|&[i, j, k]| {
                [(i, j), (j, k), (k, i)].into_iter().all(|(a, b)| {
                    let p = mesh.vertices[a].lerp(mesh.vertices[b], 0.5);
                    obstacles
                        .iter()
                        .all(|o| o.signed_dist_and_normal(p).0 >= effective_offset)
                })
            })
        {
            let mm = initial_min_clr * 1_000.;
            return OgcClothResult {
                vertices_tested: n,
                vertices_pushed: 0,
                initial_min_clearance_mm: mm,
                final_min_clearance_mm: mm,
                fold_through_triangles: 0,
                guard_activations: 0,
                passed: mm > OGC_MIN_CLEARANCE_FLOOR_MM,
            };
        }

        self.prepare(mesh);
        // Refit for each pose. An earlier push may move a vertex into the
        // next capsule, so test the current point inside the ordered loop.
        self.bounds.clear();
        self.bounds.extend(
            obstacles
                .iter()
                .map(|o| contact_bounds(o, effective_offset)),
        );
        let orig_normals = &self.normals;
        let orig_tri_normals = &self.faces;
        let bubbles = &self.bubbles;
        let adj = &self.neighbours;
        let pushed_flags = &mut self.pushed;
        let snapshot = &mut self.snapshot;
        let mut guard_activations = 0usize;
        let iters = iterations.max(4);
        for iter in 0..iters {
            for i in 0..n {
                let mut p = mesh.vertices[i];
                let r_bub = bubbles[i].max(0.0025);
                let v_norm = orig_normals[i];
                for (obs, bounds) in obstacles.iter().zip(&self.bounds) {
                    if outside(p, bounds) {
                        continue;
                    }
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
                snapshot.copy_from_slice(&mesh.vertices);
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
                for (obs, bounds) in obstacles.iter().zip(&self.bounds) {
                    if outside(p, bounds) {
                        continue;
                    }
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
                    for (obs, bounds) in obstacles.iter().zip(&self.bounds) {
                        if outside(mid, bounds) {
                            continue;
                        }
                        let (sd, mut norm) = obs.signed_dist_and_normal(mid);
                        if sd < effective_offset {
                            let avg_n = orig_normals[ea].add(orig_normals[eb]).norm_or(Vec3::Y);
                            if norm.dot(avg_n) < OGC_OUTWARD_HEMISPHERE_DOT {
                                norm = avg_n;
                            }
                            let push_a =
                                (effective_offset - sd + 0.0008).min(bubbles[ea].max(0.004));
                            let push_b =
                                (effective_offset - sd + 0.0008).min(bubbles[eb].max(0.004));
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
}
