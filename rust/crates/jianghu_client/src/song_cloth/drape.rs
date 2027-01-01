//! Finish a fitted garment in the animated chest frame. The free solver
//! still supplies the pose and velocity. These last projections prevent a
//! row from rolling under its neighbour on a pivot or cutting across the
//! lining near the neck. Units are metres.
use super::*;

/// Chest transform at the last advancing step or attachment. None means
/// the solver is using its standing, root-relative body instead.
#[derive(Clone, Copy, Debug)]
pub(super) struct Anchor {
    chest: Vec3,
    rotation: Quat,
}

impl From<&Yoke> for Anchor {
    fn from(yoke: &Yoke) -> Self {
        Self {
            chest: yoke.chest,
            rotation: yoke.rotation,
        }
    }
}

impl Anchor {
    /// Advect both Verlet samples in one rigid frame. Leave a bounded
    /// amount of lag for gravity and wind, increasing toward the hem.
    pub(super) fn carry(self, panels: &mut [CharacterClothPanel], next: Self, dt: f32) {
        if dt <= 1e-6 || (self.chest == next.chest && self.rotation == next.rotation) {
            return;
        }
        let turn = next.rotation * self.rotation.inverse();
        for panel in panels {
            for row in 1..panel.ny {
                let fraction = row as f32 / (panel.ny - 1) as f32;
                let max_lag = dt.min(1. / 30.) * (0.48 + 1.74 * fraction);
                for i in row * panel.nx..(row + 1) * panel.nx {
                    let current = panel.positions[i];
                    let advected = next.chest + turn * (current - self.chest);
                    let free = advected + (current - advected).clamp_length_max(max_lag);
                    panel.prev_positions[i] = free + turn * (panel.prev_positions[i] - current);
                    panel.positions[i] = free;
                }
            }
        }
    }
}

// The shortest usable interval on the fitted seven-column pattern.
// A compressed edge keeps this much advance along its original axis.
const MIN_SPAN: f32 = 0.044;
const SHEAR: f32 = 0.42;

/// In the chest plane the forward component of each edge must be
/// positive, with at most SHEAR times that distance on the other axis.
/// Project a sheared edge orthogonally onto the nearer limiting ray.
fn edge(p: &mut [Vec3], j: usize, i: usize, axis: usize, pinned: bool) {
    let d = p[i] - p[j];
    let span = d[axis];
    let slip = d[1 - axis];
    let fitted = if slip.abs() > SHEAR * span {
        (span + SHEAR * slip.abs()) / (1. + SHEAR * SHEAR)
    } else {
        span
    }
    .max(MIN_SPAN);
    let bound = if pinned { 0.103 } else { 0.70 * fitted };
    let mut target = d;
    target[axis] = fitted;
    target[1 - axis] = slip.clamp(-fitted * SHEAR, fitted * SHEAR);
    target.z = target.z.clamp(-bound, bound);
    let correction = target - d;
    if pinned {
        p[i] += correction;
    } else {
        p[i] += 0.5 * correction;
        p[j] -= 0.5 * correction;
    }
}

/// Linearly blend the collar and shoulder clearance into the support
/// from the pelvis and the further back of the two thighs. Positive y
/// is down the back. Positive z is outward.
struct Back {
    pelvis_z: f32,
    legs: [(Vec3, Vec3); 2],
}

impl Back {
    fn depth(&self, y: f32) -> f32 {
        let mut support = self.pelvis_z;
        for (hip, knee) in self.legs {
            let t = ((y - hip.y) / (knee.y - hip.y).max(0.1)).clamp(0., 1.);
            support = support.max(hip.z + (knee.z - hip.z) * t);
        }
        let shoulder = ((-y - 0.02) / 0.16).clamp(0., 1.);
        let waist = ((y + 0.02) / 0.24).clamp(0., 1.);
        let depth = 0.094 + 0.047 * shoulder;
        let hip = (support + 0.162).max(0.094);
        depth + (hip - depth) * waist
    }
}

pub(super) fn relax(
    panel: &mut CharacterClothPanel,
    pose: &Yoke,
    surface: Option<(&CharacterClothPanel, &[Vec3])>,
    layer: usize,
) {
    let nx = panel.nx;
    let frame = pose.rotation * Quat::from_xyzw(1., 0., 0., 0.);
    let inverse = frame.inverse();
    let local = |p: Vec3| inverse * (p - pose.chest);
    let back = Back {
        legs: pose.legs.map(|[hip, knee]| (local(hip), local(knee))),
        pelvis_z: local(pose.pelvis).z,
    };
    let spacing = layer as f32 * 0.006;
    let collar = (panel.rest_dy * 0.58).max(MIN_SPAN);
    let p = &mut panel.positions;
    let n = p.len();
    debug_assert_eq!(nx, STITCHES);
    let pins: [Vec3; STITCHES] = std::array::from_fn(|i| p[i]);
    for (i, v) in p.iter_mut().enumerate() {
        *v = local(*v);
        if i >= nx
            && let Some((body, _)) = surface
        {
            let base = local(body.positions[i]);
            let slip = (*v - base).truncate().clamp_length_max(0.012);
            v.x = base.x + slip.x;
            v.y = base.y + slip.y;
        }
    }
    // Alternate sweep direction. The first row turns outward over the
    // neck before descending. A straight chord can cut the collar even
    // when both endpoints clear it.
    for pass in 0..6 {
        for k in nx..n {
            let i = if pass % 2 == 0 { k } else { n - 1 - (k - nx) };
            if i % nx != 0 {
                edge(p, i - 1, i, 0, false);
            }
            edge(p, i - nx, i, 1, i < 2 * nx);
        }
        for i in nx..n {
            if i < 2 * nx {
                p[i].y = p[i].y.min(p[i - nx].y + collar);
            }
            let mut z = back.depth(p[i].y) + spacing;
            if let Some((inner, normals)) = surface {
                let base = local(inner.positions[i]);
                let normal = inverse * normals[i];
                let dot = (p[i] - base).truncate().dot(normal.truncate());
                // Bound the denominator on a grazing slope. The caller
                // enforces the actual signed gap after the planar solve.
                z = z.max(base.z + (OGC_LAYER_GAP_M + 0.00001 - dot) / normal.z.max(0.5));
            }
            p[i].z = p[i].z.max(z);
        }
    }
    p[..nx].copy_from_slice(&pins);
    for v in &mut p[nx..] {
        *v = pose.chest + frame * (*v);
    }
}

#[cfg(test)]
mod tests;
