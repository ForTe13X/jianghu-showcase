//! Measure the boot meshes loaded for this actor. Do the inverse-bind
//! and weight work once, when the two sole primitives enter the hierarchy.
//! Values in the extracted mesh are already in metres.
use super::*;
use bevy::mesh::{
    VertexAttributeValues,
    skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
};

pub(super) type Skin<'w, 's> =
    Query<'w, 's, (&'static Mesh3d, &'static SkinnedMesh, &'static ChildOf)>;

#[derive(Clone, Copy, Default)]
struct Point {
    // The w components are the weights. Translation must be blended too.
    ankle: Vec4,
    toe: Vec4,
}

impl Point {
    fn at(self, [a, b]: [Mat4; 2]) -> Vec3 {
        (a * self.ankle + b * self.toe).truncate()
    }

    fn read(
        p: Vec3,
        ids: [u16; 4],
        weights: [f32; 4],
        joints: &[Entity],
        inv: &[Mat4],
        bones: [Entity; 2],
    ) -> Option<Self> {
        let mut v = Self::default();
        for (id, w) in ids.into_iter().zip(weights) {
            if w == 0. {
                continue;
            }
            if w < 0. || !w.is_finite() {
                return None;
            }
            let i = usize::from(id);
            let local = *inv.get(i)? * p.extend(1.) * w;
            match *joints.get(i)? {
                e if e == bones[0] => v.ankle += local,
                e if e == bones[1] => v.toe += local,
                _ => return None,
            }
        }
        let total = v.ankle.w + v.toe.w;
        if !(0.999..=1.001).contains(&total) || !v.ankle.is_finite() || !v.toe.is_finite() {
            return None;
        }
        v.ankle /= total;
        v.toe /= total;
        Some(v)
    }
}

/// Extremities of the bottom ring. The order and duplicates in a glTF
/// accessor are immaterial, as are small export errors near ground level.
fn lower_ends(pos: &[[f32; 3]]) -> Option<[usize; 2]> {
    let floor = pos.iter().map(|v| v[1]).reduce(f32::min)?;
    let bottom = || (0..pos.len()).filter(|&i| pos[i][1] <= floor + 0.0005);
    let by_z = |&a: &usize, &b: &usize| pos[a][2].total_cmp(&pos[b][2]);
    let heel = bottom().min_by(by_z)?;
    let toe = bottom().max_by(by_z)?;
    (pos[toe][2] - pos[heel][2] >= 0.10).then_some([heel, toe])
}

#[derive(Clone, Copy)]
pub(super) struct Posed<'a> {
    sole: &'a Sole,
    tf: [Mat4; 2],
}

impl<'a> Posed<'a> {
    pub(super) fn ends(self) -> [Vec3; 2] {
        self.sole.ends.map(|i| self.sole.points[i].at(self.tf))
    }

    pub(super) fn lateral(self) -> Vec3 {
        self.tf[0].transform_vector3(self.sole.across)
    }

    pub(super) fn vertices(self) -> impl Iterator<Item = Vec3> + 'a {
        self.sole.points.iter().map(move |p| p.at(self.tf))
    }
}

pub(super) struct Sole {
    points: Box<[Point]>,
    ends: [usize; 2],
    // HM08's sole is authored in an X-across, Y-up bind pose. Keep
    // the ankle-space direction so an idle boot can shed lateral roll.
    across: Vec3,
}

impl Sole {
    pub(super) fn bind(
        root: Entity,
        legs: [[Entity; 4]; 2],
        kids: &Query<&Children>,
        names: &Query<&Name>,
        skins: &Skin,
        meshes: &Assets<Mesh>,
        poses: &Assets<SkinnedMeshInverseBindposes>,
    ) -> Option<[Self; 2]> {
        let mut soles = [None, None];
        for e in kids.iter_descendants(root) {
            let Ok((mesh, skin, parent)) = skins.get(e) else {
                continue;
            };
            let Ok(name) = names.get(parent.parent()) else {
                continue;
            };
            let Some(side) = ["_BootSole_L", "_BootSole_R"]
                .iter()
                .position(|s| name.as_str().ends_with(s))
            else {
                continue;
            };
            // An ambiguous binding is missing evidence, too.
            if soles[side].is_some() {
                return None;
            }
            let mesh = meshes.get(mesh.id())?;
            let inv = poses.get(skin.inverse_bindposes.id())?;
            let VertexAttributeValues::Float32x3(pos) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?
            else {
                return None;
            };
            let VertexAttributeValues::Uint16x4(ids) =
                mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)?
            else {
                return None;
            };
            let VertexAttributeValues::Float32x4(weight) =
                mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)?
            else {
                return None;
            };
            if !(3..=512).contains(&pos.len())
                || pos.len() != ids.len()
                || pos.len() != weight.len()
            {
                return None;
            }
            let [_, _, foot, toe] = legs[side];
            let points = pos
                .iter()
                .zip(ids)
                .zip(weight)
                .map(|((&p, &i), &w)| {
                    Point::read(Vec3::from_array(p), i, w, &skin.joints, inv, [foot, toe])
                })
                .collect::<Option<Box<[_]>>>()?;
            let i = skin.joints.iter().position(|&bone| bone == foot)?;
            let across = inv.get(i)?.transform_vector3(Vec3::X).try_normalize()?;
            soles[side] = Some(Self {
                points,
                across,
                ends: lower_ends(pos)?,
            });
        }
        let [a, b] = soles;
        Some([a?, b?])
    }

    pub(super) fn posed(&self, tf: [Mat4; 2]) -> Posed<'_> {
        Posed { sole: self, tf }
    }

    #[cfg(test)]
    pub(super) fn fixture(p: &[Vec3]) -> Self {
        Self {
            points: p
                .iter()
                .map(|p| Point {
                    ankle: p.extend(1.),
                    toe: Vec4::ZERO,
                })
                .collect(),
            ends: [0, 1],
            across: Vec3::X,
        }
    }
}

/// Re-evaluate the loaded soles with the final propagated matrices. Zero
/// coverage and missing rigs have different meanings, and neither is a pass.
#[derive(Clone, Copy, Debug, Default, serde::Serialize)]
pub(crate) struct FootprintSample {
    vertices: usize,
    supported: usize,
    below: usize,
    min_m: Option<f32>,
    low_m: Option<[f32; 3]>,
}

impl FootprintSample {
    fn measure(points: impl Iterator<Item = Vec3>, floor: impl Fn(Vec3) -> Option<f32>) -> Self {
        let mut sample = Self::default();
        for p in points {
            sample.vertices += 1;
            let Some(h) = floor(p) else { continue };
            sample.supported += 1;
            sample.below += usize::from(h < -0.001);
            if sample.min_m.is_none_or(|prev| h < prev) {
                sample.min_m = Some(h);
                sample.low_m = Some(p.to_array());
            }
        }
        sample
    }
}

impl LakeFeet {
    pub(crate) fn surfaces(
        &self,
        world: &Query<&GlobalTransform>,
        gap: impl Fn(Vec3) -> Option<f32>,
    ) -> Option<[FootprintSample; 2]> {
        let soles = self.soles.as_ref()?;
        let legs = self.joints?.legs;
        let mut out = [FootprintSample::default(); 2];
        for side in 0..2 {
            let [_, _, a, b] = legs[side];
            let tf = [
                world.get(a).ok()?.to_matrix(),
                world.get(b).ok()?.to_matrix(),
            ];
            out[side] = FootprintSample::measure(soles[side].posed(tf).vertices(), &gap);
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn linan_sole_extremes_follow_bottom_ring_on_either_side() {
        for sign in [1., -1.] {
            let x = sign * 0.18;
            let p = [
                [x, 0.018, 0.16],
                [x, 0., 0.124],
                [x, 0.00001, -0.187],
                [x + 0.04, 0., 0.09],
            ];
            assert_eq!(lower_ends(&p), Some([2, 1]));
            assert_eq!(lower_ends(&p[..2]), None);
        }
        assert_eq!(lower_ends(&[]), None);
    }

    #[test]
    fn linan_loaded_sole_keeps_joint_weights_and_rejects_wrong_bones() {
        let mut world = World::new();
        let [a, b, c] = std::array::from_fn(|_| world.spawn_empty().id());
        let inv = [
            Mat4::from_translation(-Vec3::X),
            Mat4::from_translation(-Vec3::Z),
            Mat4::IDENTITY,
        ];
        let read = |j| {
            Point::read(
                Vec3::X + Vec3::Z,
                j,
                [0.75, 0.25, 0., 0.],
                &[a, b, c],
                &inv,
                [a, b],
            )
        };
        let v = read([0, 1, 0, 0]).unwrap();
        let p = v.at([
            Mat4::from_translation(Vec3::Y),
            Mat4::from_translation(-Vec3::Y),
        ]);
        assert!(p.abs_diff_eq(Vec3::new(0.25, 0.5, 0.75), 1e-6), "{p:?}");
        assert!(read([0, 2, 0, 0]).is_none());
        assert!(read([0, 27, 0, 0]).is_none());
    }

    #[test]
    fn linan_sole_probe_finds_a_low_edge_and_reports_no_support_separately() {
        let samples = [
            Vec3::new(0., 0.004, 0.),
            Vec3::new(-0.05, -0.009, 0.2),
            Vec3::new(0., 0.004, 0.28),
        ];
        let boot = FootprintSample::measure(samples.into_iter(), |p| Some(p.y));
        assert_eq!((boot.vertices, boot.supported, boot.below), (3, 3, 1));
        assert_eq!(boot.min_m, Some(-0.009));
        assert_eq!(boot.low_m, Some(samples[1].to_array()));
        let off = FootprintSample::measure(samples.into_iter(), |_| None);
        assert_eq!((off.supported, off.min_m), (0, None));
    }
}
