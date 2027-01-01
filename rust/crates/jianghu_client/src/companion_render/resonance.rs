//! Ground strokes for the three companions. The mesh is made once per actor.
//! Only the pose and its material's opacity change during an action.
use super::{resolve_companion_ground_y_m, resolve_companion_member_y_m};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use jianghu_sim::{CompanionId, CompanionMember, SimWorld, companion_squad::COMBO_GESTURE_TICKS};
use std::f32::consts::{PI, TAU};

pub(super) fn mesh(id: CompanionId) -> Mesh {
    // Each sweep tapers to hairlines at both ends. A thinner tracing follows
    // the broad stroke inside the rim, sharing its phase and footprint.
    let count = match id {
        CompanionId::LinWan => 2,
        CompanionId::SuShusheng => 5,
        CompanionId::ZhanButou => 3,
    };
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    for i in 0..count {
        let step = TAU / count as f32;
        let n = 120 / count;
        for (inset, width, shift, alpha) in [(0., 0.038, 0., 1.), (0.084, 0.012, 0.14, 0.57)] {
            for j in 0..=n {
                let t = j as f32 / n as f32;
                let a = (i as f32 + shift + t * 0.93) * step;
                let (s, c) = a.sin_cos();
                let ink = (t * PI).sin().max(0.).sqrt();
                let spine = 0.93 - inset + 0.038 * t + 0.009 * (3. * a).sin();
                let start = positions.len() as u32;
                for side in [-1., 1.] {
                    let r = spine + side * width * ink * (1.25 - 0.50 * t);
                    positions.push([r * c, 0., r * s]);
                    colors.push([1., 1., 1., alpha * ink]);
                }
                if j < n {
                    indices.extend_from_slice(&[
                        start,
                        start + 2,
                        start + 3,
                        start,
                        start + 3,
                        start + 1,
                    ]);
                }
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 1., 0.]; positions.len()])
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

fn phase(ticks: u16) -> (f32, f32) {
    let t = 1. - f32::from(ticks.min(COMBO_GESTURE_TICKS)) / f32::from(COMBO_GESTURE_TICKS);
    fn ease(s: f32) -> f32 {
        let s = s.clamp(0., 1.);
        s * s * (3. - 2. * s)
    }
    (ease(t), 0.8 * ease(t / 0.18) * ease((1. - t) / 0.42))
}

fn floor_normal(sim: &SimWorld, member: &CompanionMember) -> Vec3 {
    if member.is_indoors
        || member.floor_level > 0
        || crate::actors::active_subterranean_floor_mm(sim).is_some()
    {
        return Vec3::Y;
    }
    let ground = |dx, dz| resolve_companion_ground_y_m(sim, member.x_mm + dx, member.z_mm + dz);
    if resolve_companion_member_y_m(sim, member) - ground(0, 0) > 0.08 {
        return Vec3::Y;
    }
    // Don't pitch across a step, parapet or the edge of a bridge.
    let dx = ground(400, 0) - ground(-400, 0);
    let dz = ground(0, 400) - ground(0, -400);
    if dx.abs().max(dz.abs()) > 0.32 {
        Vec3::Y
    } else {
        Vec3::new(-dx, 0.8, -dz).normalize()
    }
}

pub(super) fn pose(sim: &SimWorld, member: &CompanionMember, parent: Quat) -> (Transform, f32) {
    let (travel, alpha) = phase(member.active_combo_ticks);
    let normal = parent.inverse() * floor_normal(sim, member);
    let rot = Quat::from_rotation_arc(Vec3::Y, normal) * Quat::from_rotation_y(travel * PI * 0.80);
    let r = 0.45 + 0.86 * travel;
    (
        Transform::from_xyz(0., 0.046, 0.)
            .with_rotation(rot)
            .with_scale(Vec3::new(r, 1., r)),
        alpha,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn strokes_are_sparse_tapered_and_end_invisibly() {
        for id in [
            CompanionId::LinWan,
            CompanionId::SuShusheng,
            CompanionId::ZhanButou,
        ] {
            let mesh = mesh(id);
            let Some(VertexAttributeValues::Float32x3(pos)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!()
            };
            let Some(VertexAttributeValues::Float32x4(rgba)) =
                mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!()
            };
            assert_eq!(pos.len(), rgba.len());
            assert_eq!(mesh.indices().unwrap().len(), 1440);
            for &[x, y, z] in pos {
                assert_eq!(y, 0.);
                assert!((0.80..1.02).contains(&x.hypot(z)));
            }
            assert!(rgba.iter().any(|c| c[3] > 0.99));
            assert!(rgba.iter().any(|c| c[3] < 0.001));
        }
        assert_eq!(phase(0), (1., 0.));
        assert_eq!(phase(COMBO_GESTURE_TICKS), (0., 0.));
        assert!(phase(COMBO_GESTURE_TICKS / 2).1 > 0.7);
        for i in 0..COMBO_GESTURE_TICKS {
            let (radius, a) = phase(i);
            let (earlier, b) = phase(i + 1);
            assert!(radius >= earlier && (a - b).abs() < 0.15);
        }
    }
}
