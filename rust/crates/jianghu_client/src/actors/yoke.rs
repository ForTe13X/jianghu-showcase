//! Attach a seven-point seam to the fitted coat. A stitch keeps the joint
//! weights of the triangle it landed on, including the shoulder and sleeve.
use super::HeroBoneJoint;
use bevy::{
    ecs::system::SystemParam,
    mesh::{
        PrimitiveTopology, VertexAttributeValues,
        skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    },
    prelude::*,
};

/// Only the player's fitted OuterGarment primitive receives this tag.
#[derive(Component)]
pub(crate) struct FittedCoat;

pub(crate) const STITCHES: usize = 7;

/// The yoke and its collision proxies share one propagated pose.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Yoke {
    pub seam: [Vec3; STITCHES],
    pub rotation: Quat,
    pub chest: Vec3,
    pub pelvis: Vec3,
    pub neck: Vec3,
    pub head: Vec3,
    pub arms: [[Vec3; 2]; 2],
    pub legs: [[Vec3; 2]; 2],
}

// A homogeneous point per contributing joint, already weighted and in
// that joint's local space. Translation is blended by the w component.
#[derive(Default)]
struct Stitch(Vec<(Entity, Vec4)>);

impl Stitch {
    fn position(&self, global: impl Fn(Entity) -> Option<Mat4>) -> Option<Vec3> {
        let mut p = Vec4::ZERO;
        for &(joint, local) in &self.0 {
            p += global(joint)? * local;
        }
        (p.is_finite() && (0.999..=1.001).contains(&p.w)).then(|| p.truncate() / p.w)
    }
}

struct Binding {
    owner: Entity,
    mesh: AssetId<Mesh>,
    seam: [Stitch; STITCHES],
}

/// Cast along chest-local +Z. Select the back of the coat even when the
/// front is indexed first. Degenerate projections cannot define a pin.
fn cast(xy: Vec2, vertices: &[Vec3], indices: &[usize]) -> Option<([usize; 3], Vec3)> {
    let mut depth = f32::INFINITY;
    let mut hit = None;
    for tri in indices.chunks_exact(3) {
        let ids = [tri[0], tri[1], tri[2]];
        let [a, b, c] = ids.map(|i| vertices[i]);
        if xy.y > a.y.max(b.y).max(c.y) || xy.y < a.y.min(b.y).min(c.y) {
            continue;
        }
        let ab = (b - a).truncate();
        let ac = (c - a).truncate();
        let det = ab.perp_dot(ac);
        if det.abs() < 1e-9 {
            continue;
        }
        let ap = xy - a.truncate();
        let u = ap.perp_dot(ac) / det;
        let v = ab.perp_dot(ap) / det;
        let bary = Vec3::new(1. - u - v, u, v);
        let z = bary.dot(Vec3::new(a.z, b.z, c.z));
        if bary.min_element() >= -1e-5 && z < depth {
            depth = z;
            hit = Some((ids, bary.max(Vec3::ZERO)));
        }
    }
    hit.filter(|_| (-0.20..0.).contains(&depth))
}

fn bind(
    mesh: &Mesh,
    joints: &[Entity],
    inverse: &[Mat4],
    chest: usize,
) -> Option<[Stitch; STITCHES]> {
    if mesh.primitive_topology() != PrimitiveTopology::TriangleList {
        return None;
    }
    let VertexAttributeValues::Float32x3(pos) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)? else {
        return None;
    };
    let VertexAttributeValues::Uint16x4(ids) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)? else {
        return None;
    };
    let VertexAttributeValues::Float32x4(weights) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)?
    else {
        return None;
    };
    let indices = mesh.indices()?.iter().collect::<Vec<_>>();
    if pos.len() != weights.len()
        || pos.len() != ids.len()
        || joints.len() != inverse.len()
        || !indices.len().is_multiple_of(3)
        || indices.iter().any(|&i| i >= pos.len())
    {
        return None;
    }
    let to_chest = *inverse.get(chest)?;
    let vertices = pos
        .iter()
        .map(|&p| to_chest.transform_point3(p.into()))
        .collect::<Vec<_>>();
    let mut seam: [Stitch; STITCHES] = default();
    for (i, stitch) in seam.iter_mut().enumerate() {
        let t = 2. * i as f32 / (STITCHES - 1) as f32 - 1.;
        // Keep both ends inside the sleeve crease as the arms swing back.
        // Depth and all skin influences come from the actual triangle.
        let (tri, bary) = cast(
            Vec2::new(0.165 * t, 0.320 - 0.030 * t * t),
            &vertices,
            &indices,
        )?;
        for (k, vertex) in tri.into_iter().enumerate() {
            let p = Vec3::from_array(pos[vertex]).extend(1.);
            let w = Vec4::from_array(weights[vertex]);
            if !w.is_finite() || w.min_element() < 0. || !(0.999..=1.001).contains(&w.element_sum())
            {
                return None;
            }
            for (id, weight) in ids[vertex].into_iter().zip(weights[vertex]) {
                if weight == 0. || bary[k] == 0. {
                    continue;
                }
                let idx = usize::from(id);
                let joint = *joints.get(idx)?;
                let point = *inverse.get(idx)? * p * (weight * bary[k] / w.element_sum());
                if let Some((_, local)) = stitch.0.iter_mut().find(|(j, _)| *j == joint) {
                    *local += point;
                } else {
                    stitch.0.push((joint, point));
                }
            }
        }
    }
    Some(seam)
}

#[derive(SystemParam)]
pub(crate) struct CoatPose<'w, 's> {
    coats: Query<'w, 's, (Entity, &'static Mesh3d, Ref<'static, SkinnedMesh>), With<FittedCoat>>,
    inverse: Option<Res<'w, Assets<SkinnedMeshInverseBindposes>>>,
    bones: Query<'w, 's, &'static HeroBoneJoint>,
    globals: Query<'w, 's, &'static GlobalTransform>,
    cache: Local<'s, Option<Binding>>,
}

impl CoatPose<'_, '_> {
    pub(crate) fn sample(&mut self, meshes: &Assets<Mesh>, root: Vec3) -> Option<Yoke> {
        let Ok((owner, mesh, skin)) = self.coats.single() else {
            *self.cache = None;
            return None;
        };
        let joint = |bone| {
            let mut matches = skin
                .joints
                .iter()
                .enumerate()
                .filter(|&(_, &e)| self.bones.get(e).is_ok_and(|j| j.bone == bone));
            let (i, &entity) = matches.next()?;
            matches.next().is_none().then_some((i, entity))
        };
        let (slot, chest_id) = joint("chest")?;
        let chest = self.globals.get(chest_id).ok()?;
        if skin.is_changed()
            || self
                .cache
                .as_ref()
                .is_none_or(|b| b.owner != owner || b.mesh != mesh.id())
        {
            *self.cache = None;
            let inverse = self.inverse.as_deref()?.get(skin.inverse_bindposes.id())?;
            let seam = bind(meshes.get(mesh.id())?, &skin.joints, inverse, slot)?;
            *self.cache = Some(Binding {
                owner,
                mesh: mesh.id(),
                seam,
            });
        }
        let mut seam = [Vec3::ZERO; STITCHES];
        for (p, stitch) in seam.iter_mut().zip(&self.cache.as_ref()?.seam) {
            *p = stitch.position(|e| self.globals.get(e).ok().map(GlobalTransform::to_matrix))?;
            if p.distance_squared(root) > 9. {
                return None;
            }
        }
        let position = |name| {
            let p = self.globals.get(joint(name)?.1).ok()?.translation();
            (p.is_finite() && p.distance_squared(root) < 9.).then_some(p)
        };
        let rotation = chest.rotation();
        if !rotation.is_finite()
            || !chest.translation().is_finite()
            || !(0.20..0.65).contains(&seam[0].distance(seam[STITCHES - 1]))
        {
            return None;
        }
        Some(Yoke {
            seam,
            rotation,
            chest: chest.translation(),
            pelvis: position("pelvis")?,
            neck: position("neck")?,
            head: position("head")?,
            arms: [
                [position("upper_arm_l")?, position("forearm_l")?],
                [position("upper_arm_r")?, position("forearm_r")?],
            ],
            legs: [
                [position("thigh_l")?, position("shin_l")?],
                [position("thigh_r")?, position("shin_r")?],
            ],
        })
    }
}

#[cfg(test)]
mod tests;
