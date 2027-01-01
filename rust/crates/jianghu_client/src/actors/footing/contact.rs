//! Local occlusion under the boot halves. Directional shadows remain
//! light-driven. A single graded disc is also shared by distant actors.
use super::{Floor, LakeFeet, ease};
use crate::{SimRes, actors::PlayerRoot};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    transform::helper::TransformHelper,
};
use jianghu_world::WorldRegionId;

const RADIUS: f32 = 0.46;
const STEPS: usize = 16;
const SECTORS: usize = 16;
const RINGS: [(f32, f32); 5] = [(0., 1.), (0.25, 0.89), (0.51, 0.42), (0.78, 0.08), (1., 0.)];

pub(crate) fn disc() -> Mesh {
    let n = 1 + (RINGS.len() - 1) * SECTORS;
    let mut pos = Vec::with_capacity(n);
    let mut color = Vec::with_capacity(n);
    let mut idx = Vec::with_capacity((n - 1) * 6);
    for (ring, (r, alpha)) in RINGS.into_iter().enumerate() {
        let count = if ring == 0 { 1 } else { SECTORS };
        for i in 0..count {
            let a = std::f32::consts::TAU * i as f32 / count as f32;
            pos.push([RADIUS * r * a.cos(), 0., RADIUS * r * a.sin()]);
            color.push([1., 1., 1., alpha]);
            let edge = |k: usize, j: usize| (1 + (k - 1) * SECTORS + j % SECTORS) as u16;
            if ring == 0 {
                continue;
            }
            let (a, b) = (edge(ring, i), edge(ring, i + 1));
            if ring == 1 {
                idx.extend([0, b, a]);
            } else {
                let (c, d) = (edge(ring - 1, i), edge(ring - 1, i + 1));
                idx.extend([c, b, a, c, d, b]);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 1., 0.]; n])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, color)
    .with_inserted_indices(Indices::U16(idx))
}

pub(crate) fn material(alpha: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgba(0.041, 0.029, 0.022, alpha),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    }
}

#[derive(Resource)]
pub(crate) struct Palette([Handle<StandardMaterial>; STEPS]);

impl Palette {
    pub(crate) fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        Self(std::array::from_fn(|i| {
            materials.add(material(0.64 * (i + 1) as f32 / STEPS as f32))
        }))
    }
}

#[derive(Component)]
pub(crate) struct Mark(pub usize);

/// Grounded contact-occlusion shadow disc for a nearby HM08 NPC (`<= 28 m`, `W15-3`).
#[derive(Component)]
pub(crate) struct NpcContactMark {
    pub rig: Entity,
    pub side: usize,
}

const NPC_CONTACT_RADIUS_M: f32 = 28.0;

type Patch = (Transform, usize);

/// normal in world space, fade with height, then return to PlayerRoot.
/// The two ellipses are inset so a toe-off leaves the heel clear.
fn patch(
    root: &GlobalTransform,
    floor: Option<Floor>,
    y: f32,
    ends: [Vec3; 2],
    toe: bool,
) -> Option<Patch> {
    let [heel, front] = ends;
    let world = heel.lerp(front, if toe { 0.75 } else { 0.20 });
    let (height, tilt) = if let Some(deck) = floor {
        (
            deck.gap(world)?,
            deck.tilt(world.x, (world.z * 1000.).round() as i32),
        )
    } else {
        (world.y - y, Quat::IDENTITY)
    };
    if !height.is_finite() || height < -0.12 {
        return None;
    }
    let blur = ease((height - 0.004) / 0.106);
    let opacity = ((1. - blur) * STEPS as f32).round() as usize;
    if opacity == 0 {
        return None;
    }
    let tangent = (tilt.inverse() * (front - heel)).xz().try_normalize()?;
    let angle = tangent.x.atan2(tangent.y);
    let center = world + Vec3::Y * (0.003 - height);
    let local = root.affine().inverse().transform_point3(center);
    let rotation = root.rotation().inverse() * tilt * Quat::from_rotation_y(angle);
    let width = 0.117 + 0.041 * blur;
    let length = 0.158 + 0.044 * blur;
    Some((
        Transform::from_translation(local)
            .with_rotation(rotation)
            .with_scale(Vec3::new(width / RADIUS, 1., length / RADIUS)),
        opacity - 1,
    ))
}

fn contacts(
    helper: &TransformHelper,
    root: Entity,
    feet: &LakeFeet,
    sim: &jianghu_sim::SimWorld,
) -> Option<[Option<Patch>; 4]> {
    let root = helper.compute_global_transform(root).ok()?;
    let p = &sim.player;
    if p.mounted_horse_idx.is_some() {
        return None;
    }
    let y = if sim.active_tomb.active_inside {
        p.elevation_mm
    } else {
        p.elevation_mm
            .max(sim.scene.ground_height_mm(p.x_mm, p.z_mm))
    };
    let soles = feet.soles.as_ref()?;
    let legs = feet.joints?.legs;
    let floor = if sim.active_region == WorldRegionId::LinanWestLake
        || !matches!(feet.floor, Floor::Ground)
    {
        Some(feet.floor)
    } else {
        None
    };
    let mut out = [None; 4];
    for (i, [_, _, foot, toe]) in legs.into_iter().enumerate() {
        let ends = soles[i]
            .posed([
                helper.compute_global_transform(foot).ok()?.to_matrix(),
                helper.compute_global_transform(toe).ok()?.to_matrix(),
            ])
            .ends();
        for end in 0..2 {
            out[2 * i + end] = patch(&root, floor, super::super::m(y), ends, end == 1);
        }
    }
    Some(out)
}

type MarkPose = (
    &'static Mark,
    &'static mut Transform,
    &'static mut MeshMaterial3d<StandardMaterial>,
    &'static mut Visibility,
);

type NpcMarkPose = (
    &'static NpcContactMark,
    &'static mut Transform,
    &'static mut MeshMaterial3d<StandardMaterial>,
    &'static mut Visibility,
);

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn place(
    mut commands: Commands,
    sim: Res<SimRes>,
    palette: Option<Res<Palette>>,
    mut disc_mesh: Local<Option<Handle<Mesh>>>,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    player: Query<Entity, With<PlayerRoot>>,
    feet: Query<(Entity, &LakeFeet)>,
    mut params: ParamSet<(
        TransformHelper,
        Query<MarkPose, Without<NpcContactMark>>,
        Query<NpcMarkPose, Without<Mark>>,
    )>,
) {
    let Some(palette) = palette else { return };
    let patches = player.single().ok().and_then(|root| {
        let (_, hero) = feet.iter().find(|(_, f)| f.is_hero())?;
        contacts(&params.p0(), root, hero, &sim.0)
    });
    for (mark, mut tf, mut mat, mut vis) in &mut params.p1() {
        if let Some((pose, level)) = patches.and_then(|p| p[mark.0]) {
            tf.set_if_neq(pose);
            if mat.0 != palette.0[level] {
                mat.0 = palette.0[level].clone();
            }
            vis.set_if_neq(Visibility::Inherited);
        } else {
            vis.set_if_neq(Visibility::Hidden);
        }
    }

    // W15-3: Grounded boot contact occlusion discs for nearby HM08 NPCs (`<= 28 m`).
    let hero_xz = Vec2::new(
        super::super::m(sim.0.player.x_mm),
        super::super::m(sim.0.player.z_mm),
    );
    let mut npc_patches: Vec<(Entity, [Option<(Transform, usize)>; 2])> = Vec::new();
    for (rig_ent, f) in &feet {
        if f.is_hero() {
            continue;
        }
        let Some(legs) = f.joints.map(|j| j.legs) else {
            continue;
        };
        let Some(soles) = f.soles.as_ref() else {
            continue;
        };
        let Ok(root_tf) = params.p0().compute_global_transform(f.root) else {
            continue;
        };
        if root_tf.translation().xz().distance_squared(hero_xz)
            > NPC_CONTACT_RADIUS_M * NPC_CONTACT_RADIUS_M
        {
            continue;
        }
        let mut pair = [None; 2];
        for (side, [_, _, foot, toe]) in legs.into_iter().enumerate() {
            let (Ok(ft), Ok(tt)) = (
                params.p0().compute_global_transform(foot),
                params.p0().compute_global_transform(toe),
            ) else {
                continue;
            };
            let ends = soles[side].posed([ft.to_matrix(), tt.to_matrix()]).ends();
            if let Some((local_tf, level)) = patch(
                &root_tf,
                Some(f.floor),
                root_tf.translation().y,
                ends,
                false,
            ) {
                let world_tf = root_tf.mul_transform(local_tf).compute_transform();
                pair[side] = Some((world_tf, level));
            }
        }
        npc_patches.push((rig_ent, pair));
    }

    let mut existing = std::collections::HashSet::new();
    for (mark, mut tf, mut mat, mut vis) in &mut params.p2() {
        existing.insert((mark.rig, mark.side));
        if let Some((_, pair)) = npc_patches.iter().find(|(e, _)| *e == mark.rig)
            && let Some((world_tf, level)) = pair[mark.side]
        {
            tf.set_if_neq(world_tf);
            if mat.0 != palette.0[level] {
                mat.0 = palette.0[level].clone();
            }
            vis.set_if_neq(Visibility::Inherited);
        } else {
            vis.set_if_neq(Visibility::Hidden);
        }
    }

    if !npc_patches.is_empty()
        && let Some(ref mut mesh_assets) = meshes
    {
        let mesh_h = disc_mesh
            .get_or_insert_with(|| mesh_assets.add(disc()))
            .clone();
        for (rig_ent, pair) in npc_patches {
            for (side, slot) in pair.into_iter().enumerate() {
                if existing.contains(&(rig_ent, side)) {
                    continue;
                }
                let (tf, level, vis) = match slot {
                    Some((t, l)) => (t, l, Visibility::Inherited),
                    None => (Transform::IDENTITY, 0, Visibility::Hidden),
                };
                commands.spawn((
                    NpcContactMark { rig: rig_ent, side },
                    Mesh3d(mesh_h.clone()),
                    MeshMaterial3d(palette.0[level].clone()),
                    bevy::light::NotShadowCaster,
                    tf,
                    vis,
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;
    #[test]
    fn linan_contact_mesh_reaches_zero_without_a_rim_or_a_backface() {
        let mesh = disc();
        let Some(VertexAttributeValues::Float32x4(c)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("no alpha")
        };
        assert_eq!(c[0][3], 1.);
        assert!(c.windows(2).all(|w| w[0][3] >= w[1][3]));
        assert!(c.iter().rev().take(SECTORS).all(|p| p[3] == 0.));
        let Some(VertexAttributeValues::Float32x3(v)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no vertices")
        };
        assert_eq!(v.len(), c.len());
        let Some(Indices::U16(tris)) = mesh.indices() else {
            panic!("no triangles")
        };
        for t in tris.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from_array(v[t[i] as usize]));
            assert!((b - a).cross(c - a).y > 0.);
        }
    }

    #[test]
    fn linan_contact_tracks_the_rolled_deck_and_fades_in_swing() {
        let centre = Vec3::new(1836., 1.8, 2197.82);
        let orientation = Quat::from_rotation_z(0.032) * Quat::from_rotation_y(1.65);
        let floor = Floor::Sailing {
            centre,
            orientation,
        };
        let body = GlobalTransform::from(
            Transform::from_translation(centre).with_rotation(Quat::from_rotation_y(0.4)),
        );
        let boot = |h| {
            [
                centre + orientation * Vec3::new(0., h, -0.1),
                centre + orientation * Vec3::new(0., h, 0.2),
            ]
        };
        let land = |h| patch(&body, Some(floor), 0., boot(h), true);
        let (p, level) = land(0.004).unwrap();
        assert_eq!(level, STEPS - 1);
        let g = body.mul_transform(p);
        let local = orientation.inverse() * (g.translation() - centre);
        assert!(
            local.abs_diff_eq(Vec3::new(0., 0.003, 0.125), 0.0005),
            "{local:?}"
        );
        assert!(g.rotation().angle_between(orientation) < 0.002);
        assert!(land(0.063).unwrap().1 < level);
        assert!(land(0.124).is_none());
        let shoe = [boot(0.16)[0], boot(0.004)[1]];
        assert!(patch(&body, Some(floor), 0., shoe, false).is_none());
        assert!(patch(&body, Some(floor), 0., shoe, true).is_some());
        let off = boot(0.004).map(|p| p + orientation * Vec3::X * 10.);
        assert!(patch(&body, Some(floor), 0., off, true).is_none());
    }
}
