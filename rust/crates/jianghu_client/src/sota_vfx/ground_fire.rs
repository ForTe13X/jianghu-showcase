//! Persistent fire is a footprint with a burning edge. The impact plume and
//! airborne sparks are separate, short-lived effects. All three read the sim.
use super::{
    AsBindGroup, Indices, MaterialPipeline, MaterialPipelineKey, MeshVertexBufferLayoutRef,
    NotShadowCaster, PrimitiveTopology, RenderAssetUsages, RenderPipelineDescriptor, ShaderRef,
    SimRes, SpecializedMeshPipelineError, TAU, m,
};
use crate::vfx::field_floor;
use bevy::prelude::*;
use jianghu_sim::{SimWorld, SkillFieldKind, SubstancePoolKind};

#[derive(Resource)]
pub(super) struct FireNoise(pub(super) Handle<Image>);

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct GroundFire {
    // Local seconds, remaining intensity, stable noise offset, pulse strength.
    #[uniform(0)]
    params: Vec4,
    #[texture(1)]
    #[sampler(2)]
    noise: Handle<Image>,
}

impl Material for GroundFire {
    fn fragment_shader() -> ShaderRef {
        "shaders/ground_fire.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Source {
    Field(u32),
    Pool(u32),
}

pub(super) struct Patch {
    source: Source,
    transform: Transform,
    params: Vec4,
}

impl Patch {
    fn new(
        source: Source,
        center: Vec3,
        radius_mm: i32,
        age: u16,
        duration: u16,
        interval: u8,
        height: f32,
    ) -> Option<Self> {
        if radius_mm <= 0 || age >= duration {
            return None;
        }
        let radius = m(radius_mm);
        let remaining = f32::from(duration - age);
        let intensity = (remaining / 15.).min(1.).min((f32::from(age) + 2.) / 6.);
        let pulse = if interval == 0 {
            0.
        } else {
            let phase = f32::from(age % u16::from(interval)) / f32::from(interval);
            (0.5 + 0.5 * (TAU * phase).cos()).powi(4)
        };
        let id = match source {
            Source::Pool(id) | Source::Field(id) => id,
        };
        let seed = (id.wrapping_mul(0x9e37_79b9) >> 16) as f32 / 65536.;
        let transform = Transform::from_translation(center + Vec3::Y * 0.026)
            .with_rotation(Quat::from_rotation_y(seed * TAU))
            .with_scale(Vec3::new(radius, height * radius.min(1.), radius));
        Some(Self {
            source,
            transform,
            params: Vec4::new(f32::from(age) / 60., intensity, seed, pulse),
        })
    }
}

fn patches(sim: &SimWorld) -> impl Iterator<Item = Patch> + '_ {
    let fields = sim.skill_fields.iter().filter_map(|f| {
        let height = match f.kind {
            SkillFieldKind::FlameCaldera => 0.88,
            SkillFieldKind::MagmaDomainUlt => 1.32,
            _ => return None,
        };
        Patch::new(
            Source::Field(f.id),
            Vec3::new(m(f.x_mm), field_floor(sim, f.x_mm, f.z_mm), m(f.z_mm)),
            f.radius_mm,
            f.age_ticks,
            f.duration_ticks,
            f.pulse_interval,
            height,
        )
    });
    let pools = sim.substance_pools.iter().filter_map(|p| {
        if p.kind != SubstancePoolKind::FireSea {
            return None;
        }
        Patch::new(
            Source::Pool(p.id),
            Vec3::new(m(p.x_mm), m(p.y_mm), m(p.z_mm)),
            p.radius_mm,
            p.age_ticks,
            p.duration_ticks,
            0,
            0.62,
        )
    });
    fields.chain(pools)
}

/// A single shared mesh. Lay curved strips along the perimeter and scatter
/// shorter ones inside it. Local UVs identify the bed (u >= 2) and strips,
/// with a continuous phase per strip in the red vertex channel.
fn fire_mesh() -> Mesh {
    let mut positions = vec![[-1., 0., -1.], [1., 0., -1.], [1., 0., 1.], [-1., 0., 1.]];
    let mut uvs = vec![[2., 0.], [3., 0.], [3., 1.], [2., 1.]];
    let mut colors = vec![[0., 0., 0., 1.]; 4];
    let mut indices = vec![0, 2, 1, 0, 3, 2];
    for i in 0..64 {
        let phase = (i as f32 * 0.618_034).fract();
        let angle = if i < 36 {
            (i as f32 + 0.3 * phase) * TAU / 36.
        } else {
            phase * TAU
        };
        let radius = if i < 36 {
            0.85 + 0.065 * (phase * TAU).sin()
        } else {
            0.74 * ((i - 35) as f32 / 28.).sqrt()
        };
        let height = (0.55 + 0.42 * (phase * 7.13).fract()) * if i < 36 { 1. } else { 0.65 };
        let start = positions.len() as u32;
        for row in 0..=4 {
            let v = row as f32 / 4.;
            let bend = 0.09 * v * (v * 4.3 + phase * TAU).sin();
            for u in [0., 1.] {
                let a = angle + ((u - 0.5) * (0.29 - 0.10 * v) + bend) / radius.max(0.35);
                let r = radius - v * v * 0.10;
                positions.push([a.cos() * r, height * v, a.sin() * r]);
                uvs.push([u, v]);
                colors.push([phase, 0., 0., 1.]);
            }
            if row > 0 {
                let a = start + 2 * (row - 1);
                indices.extend_from_slice(&[a, a + 1, a + 2, a + 2, a + 1, a + 3]);
            }
        }
    }
    let normals = vec![[0., 1., 0.]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

/// Reconcile by source identity, including pool reactions that retain the ID.
/// No entity or mesh churn on sustained fire or zero-step render frames.
#[allow(clippy::too_many_arguments)]
pub(super) fn sync(
    mut commands: Commands,
    sim: Res<SimRes>,
    noise: Res<FireNoise>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<GroundFire>>,
    mut mesh: Local<Option<Handle<Mesh>>>,
    mut pending: Local<Vec<Patch>>,
    mut active: Query<(Entity, &Source, &mut Transform, &MeshMaterial3d<GroundFire>)>,
) {
    if sim.0.combat_physics_v2_enabled {
        pending.extend(patches(&sim.0));
    }
    for (entity, source, mut tf, material) in &mut active {
        let Some(i) = pending.iter().position(|p| p.source == *source) else {
            commands.entity(entity).despawn();
            continue;
        };
        let patch = pending.swap_remove(i);
        tf.set_if_neq(patch.transform);
        if materials
            .get(material.id())
            .is_some_and(|m| m.params != patch.params)
            && let Some(mut mat) = materials.get_mut(material.id())
        {
            mat.params = patch.params;
        }
    }
    for patch in pending.drain(..) {
        let mesh = mesh.get_or_insert_with(|| meshes.add(fire_mesh()));
        commands.spawn((
            patch.source,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(materials.add(GroundFire {
                params: patch.params,
                noise: noise.0.clone(),
            })),
            patch.transform,
            NotShadowCaster,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_sim::{SimSkillField, SimSubstancePool};

    fn fixture() -> SimWorld {
        let mut sim = SimWorld::new(42, 256, 32, &jianghu_core::ContentRegistry::default());
        sim.set_combat_physics_v2_enabled(true);
        sim.skill_fields = vec![SimSkillField {
            id: 7,
            kind: SkillFieldKind::FlameCaldera,
            x_mm: -250,
            z_mm: 510,
            radius_mm: 2150,
            damage_per_pulse: 40,
            pulse_interval: 28,
            age_ticks: 14,
            duration_ticks: 148,
            yaw_u16: 0,
            color_rgb: [1., 0., 0.],
        }];
        sim.substance_pools = vec![SimSubstancePool {
            id: 7,
            kind: SubstancePoolKind::FireSea,
            x_mm: 100,
            y_mm: -5000,
            z_mm: 550,
            radius_mm: 780,
            age_ticks: 8,
            duration_ticks: 92,
        }];
        sim
    }

    #[test]
    fn fire_follows_radius_floor_and_pulse_without_spending_a_sim_tick() {
        let mut sim = fixture();
        let before = sim.state_hash();
        let fields: Vec<_> = patches(&sim).collect();
        assert_eq!(before, sim.state_hash());
        assert_eq!(fields.len(), 2);
        assert_ne!(fields[0].source, fields[1].source);
        assert_eq!(fields[0].transform.translation.x, -0.25);
        assert_eq!(fields[0].transform.scale.x, m(2150));
        assert_eq!(fields[0].params.w, 0.);
        assert_eq!(fields[1].transform.translation.y, -5. + 0.026);
        assert_eq!(fields[1].transform.scale.z, m(780));
        sim.skill_fields[0].age_ticks = 28;
        let crest = patches(&sim).next().unwrap();
        assert_eq!(crest.params.w, 1.);
        assert_eq!(crest.transform, fields[0].transform);
        sim.skill_fields[0].age_ticks = 147;
        let last = patches(&sim).next().unwrap();
        assert!(last.params.y > 0. && last.params.y < 0.1);
        assert_eq!(last.transform.scale.x, crest.transform.scale.x);
        sim.skill_fields[0].age_ticks = 148;
        sim.substance_pools[0].kind = SubstancePoolKind::CharcoalEmbers;
        assert_eq!(patches(&sim).count(), 0);
    }

    #[test]
    fn shared_fire_mesh_keeps_every_strip_inside_the_hazard() {
        use bevy::mesh::VertexAttributeValues;
        let mesh = fire_mesh();
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("positions")
        };
        assert_eq!(positions.len(), 4 + 64 * 10);
        for strip in positions[4..].chunks_exact(10) {
            assert_eq!(strip[0][1], 0.);
            assert_eq!(strip[1][1], 0.);
            assert!(strip[9][1] > 0.);
            for [x, y, z] in strip {
                assert!((0.0..=1.0).contains(y) && x * x + z * z <= 1.);
            }
        }
        assert!(mesh.indices().unwrap().iter().all(|i| i < positions.len()));
    }

    #[test]
    fn fire_survives_pool_merge_then_retires_on_reaction_and_mode_exit() {
        let mut app = App::new();
        app.insert_resource(SimRes(fixture()))
            .insert_resource(FireNoise(Handle::default()))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<GroundFire>>()
            .add_systems(Update, sync);
        fn live(app: &mut App) -> Vec<(Entity, Source, Transform)> {
            app.update();
            let world = app.world_mut();
            world
                .query::<(Entity, &Source, &Transform)>()
                .iter(world)
                .map(|(e, s, tf)| (e, *s, *tf))
                .collect()
        }
        let before = live(&mut app);
        assert_eq!(before.len(), 2);
        assert_eq!(before, live(&mut app));
        let pool = before
            .iter()
            .find(|row| row.1 == Source::Pool(7))
            .unwrap()
            .0;
        app.world_mut().resource_mut::<SimRes>().0.substance_pools[0].radius_mm = 3150;
        let merged = live(&mut app);
        assert!(
            merged
                .iter()
                .any(|row| row.0 == pool && row.2.scale.z == m(3150))
        );
        assert_eq!(app.world().resource::<Assets<Mesh>>().len(), 1);
        assert_eq!(app.world().resource::<Assets<GroundFire>>().len(), 2);
        app.world_mut().resource_mut::<SimRes>().0.substance_pools[0].kind =
            SubstancePoolKind::Water;
        let remaining = live(&mut app);
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].1, Source::Field(7));
        app.world_mut()
            .resource_mut::<SimRes>()
            .0
            .set_combat_physics_v2_enabled(false);
        assert!(live(&mut app).is_empty());
    }
}
