//! Enforce the live plume budget, then observe the bound materials in captures.
use super::{Elemental6WayKind, PyroAtlas, PyroMaterial, SotaPyro6WayBurst, SotaVfxState};
use super::{MAX_CONCURRENT_PYRO_6WAY, SotaVfxTelemetry};
use super::{MAX_POOLED_FLASH_LIGHTS, PlayView, SimRes, SotaPooledFlashLight};
use bevy::{camera::visibility::VisibleEntities, ecs::system::SystemParam, prelude::*};
use jianghu_vfx::in_view;
use serde::Serialize;

/// Commands from the emitter have now taken effect. Even the first draw
/// uses the camera, the correct clip age and both flashes for this tick.
pub(super) fn animate(
    mut commands: Commands,
    sim: Res<SimRes>,
    view: Res<PlayView>,
    mut materials: ResMut<Assets<PyroMaterial>>,
    flashes: Query<(&SotaPooledFlashLight, &PointLight, &Transform), Without<SotaPyro6WayBurst>>,
    mut bursts: Query<(Entity, &SotaPyro6WayBurst, &mut Transform)>,
) {
    if bursts.is_empty() {
        return;
    }
    let sim_time = sim.0.tick as f32 / 60.;
    let cam_pos = view.camera_position();
    let is_indoors = sim.0.player.is_indoors;
    let mut active_lights: [(Vec3, Vec3, f32); MAX_POOLED_FLASH_LIGHTS] =
        [(Vec3::ZERO, Vec3::ZERO, 0.0); MAX_POOLED_FLASH_LIGHTS];
    for (fl, light, tf) in &flashes {
        if let Some(env) = fl.envelope(sim_time) {
            let lin = light.color.to_linear();
            active_lights[fl.slot_idx % MAX_POOLED_FLASH_LIGHTS] = (
                tf.translation,
                Vec3::new(lin.red, lin.green, lin.blue) * (1.8 * env),
                1.0 / light.range.max(1.0),
            );
        }
    }
    for (ent, burst, mut tf) in &mut bursts {
        let age = sim_time - burst.spawn_time_s;
        if age < 0.0 || age >= burst.lifetime_s {
            commands.entity(ent).try_despawn();
            continue;
        }
        let u = (age / burst.lifetime_s).clamp(0.0, 1.0);
        let s =
            burst.start_scale + (burst.end_scale - burst.start_scale) * (1.0 - (1.0 - u).powi(2));
        tf.translation = burst.origin + Vec3::Y * (age * burst.rise_m_s);
        tf.look_at(cam_pos, Vec3::Y);
        let cam_dist = tf.translation.distance(cam_pos);
        let indoor_now = burst.is_indoors || is_indoors;
        let near_cam_fade = if indoor_now {
            // Indoors: smoothly dissolve `cam_dist < 3.0 m` all the way to `0.0` (zero `NEAR_CAMERA_OCCLUSION`!)
            ((3.00 - cam_dist) / 0.75).clamp(0.0, 1.0)
        } else {
            ((2.25 - cam_dist) / 1.15).clamp(0.0, 1.0) * 0.85
        };
        tf.scale = if indoor_now && cam_dist <= 2.35 {
            Vec3::ZERO
        } else {
            Vec3::splat(s)
        };
        let age_fade = ((u - 0.66) / 0.34)
            .clamp(0.0, 1.0)
            .max(view.hero.smoke_fade(tf.translation, s));
        if let Some(mut mat) = materials.get_mut(&burst.mat_handle) {
            mat.seek(u * (burst.frame_count - 1.), sim_time);
            let look = mat.look_mut();
            look.volume_cfg.z = age_fade.max(near_cam_fade);
            let (l0p, l0c, l0r) = active_lights[0];
            let (l1p, l1c, l1r) = active_lights[1];
            look.local_light_0_pos = l0p.extend(l0r);
            look.local_light_0_col = l0c.extend(1.0);
            look.local_light_1_pos = l1p.extend(l1r);
            look.local_light_1_col = l1c.extend(1.0);
        }
    }
}

/// Emission and expiry both use deferred Commands. The
/// schedule flushes them before this query, so the cap holds on the first
/// visible frame too. Most steps require only the archetype counts.
pub(super) fn limit_active(
    mut commands: Commands,
    bursts: Query<(Entity, &SotaPyro6WayBurst)>,
    mut telemetry: ResMut<SotaVfxTelemetry>,
) {
    let live = bursts.iter().len();
    let excess = live.saturating_sub(MAX_CONCURRENT_PYRO_6WAY);
    if excess > 0 {
        let mut by_time: Vec<_> = bursts
            .iter()
            .map(|(entity, burst)| (burst.spawn_time_s, entity))
            .collect();
        // Break ties explicitly so the result does not depend on query order.
        by_time.select_nth_unstable_by(excess, |a, b| {
            a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1))
        });
        for &(_, entity) in &by_time[..excess] {
            commands.entity(entity).try_despawn();
        }
    }
    telemetry.pyro_6way_active = (live - excess) as u32;
}

const COUNT: usize = Elemental6WayKind::ALL.len();

#[derive(Serialize)]
pub(crate) struct PlumeSample {
    loaded: u32,
    /// Fire, ink dust, water mist, frost vapor, in Element::ALL order.
    flow_scale_cell: [f32; COUNT],
    active: [u32; COUNT],
    in_view: [u32; COUNT],
    mismatched: u32,
}

#[derive(SystemParam)]
pub(crate) struct PlumeView<'w, 's> {
    state: Option<Res<'w, SotaVfxState>>,
    materials: Option<Res<'w, Assets<PyroMaterial>>>,
    cameras: Query<'w, 's, (&'static Camera, &'static VisibleEntities), crate::PlayCamera>,
    plumes: Query<
        'w,
        's,
        (
            Entity,
            &'static SotaPyro6WayBurst,
            Option<&'static MeshMaterial3d<PyroMaterial>>,
        ),
    >,
}

impl PlumeView<'_, '_> {
    pub(crate) fn sample(&self) -> Option<PlumeSample> {
        let state = self.state.as_ref()?;
        let mut sample = PlumeSample {
            loaded: state.pyro_atlases_loaded,
            flow_scale_cell: state
                .pyro_atlases
                .each_ref()
                .map(PyroAtlas::flow_scale_cell),
            active: [0; COUNT],
            in_view: [0; COUNT],
            mismatched: 0,
        };
        for (entity, burst, binding) in &self.plumes {
            let index = burst.element as usize;
            sample.active[index] += 1;
            let bound = binding
                .filter(|h| h.0 == burst.mat_handle)
                .and_then(|h| self.materials.as_ref()?.get(&h.0));
            if !bound.is_some_and(|mat| state.pyro_atlases[index].matches(mat)) {
                sample.mismatched += 1;
            }
            if self
                .cameras
                .iter()
                .any(|(cam, visible)| in_view(cam, visible, entity))
            {
                sample.in_view[index] += 1;
            }
        }
        Some(sample)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn burst(t: f32) -> SotaPyro6WayBurst {
        SotaPyro6WayBurst {
            element: Elemental6WayKind::Pyro,
            spawn_time_s: t,
            lifetime_s: 1.,
            origin: Vec3::ZERO,
            start_scale: 1.,
            end_scale: 1.,
            rise_m_s: 0.,
            frame_count: 64.,
            is_indoors: false,
            mat_handle: default(),
        }
    }

    #[test]
    fn the_first_draw_of_a_late_plume_uses_the_live_lens_age_and_flash() {
        fn emit(
            mut commands: Commands,
            mut materials: ResMut<Assets<PyroMaterial>>,
            mut sent: Local<bool>,
        ) {
            if std::mem::replace(&mut *sent, true) {
                return;
            }
            let path =
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/pbr/vfx");
            let catalog = super::super::PyroCatalog::open(&path);
            let mut images = Assets::default();
            let atlas = PyroAtlas::load(&catalog, Elemental6WayKind::Pyro, &mut images).unwrap();
            let mut plume = burst(0.75);
            plume.mat_handle = materials.add(atlas.material(0., 0.75, default()));
            plume.start_scale = 0.5;
            plume.rise_m_s = 2.;
            commands.spawn((plume, Transform::default()));
            commands.spawn((burst(0.), Transform::default()));
            commands.spawn((burst(2.), Transform::default()));
        }
        let mut sim = jianghu_sim::SimWorld::new(42, 128, 32, &default());
        sim.tick = 60;
        let eye = Vec3::new(-4., 1.5, 0.);
        let mut view = PlayView::default();
        view.hero.eye = Some(eye);
        let mut app = App::new();
        app.insert_resource(SimRes(sim))
            .insert_resource(view)
            .init_resource::<Assets<PyroMaterial>>()
            .init_resource::<SotaVfxTelemetry>()
            .add_systems(Update, (emit, animate, limit_active).chain());
        app.world_mut().spawn((
            SotaPooledFlashLight {
                slot_idx: 1,
                spawn_time_s: 0.5,
                lifetime_s: 1.,
                peak_intensity: 100.,
                active: true,
            },
            PointLight {
                range: 8.,
                ..default()
            },
            Transform::from_xyz(4., 3., 2.),
        ));
        for _ in 0..2 {
            app.update();
            let world = app.world_mut();
            assert_eq!(world.resource::<SotaVfxTelemetry>().pyro_6way_active, 1);
            let (plume, tf) = world
                .query::<(&SotaPyro6WayBurst, &Transform)>()
                .single(world)
                .unwrap();
            assert_eq!(tf.translation, Vec3::Y * 0.5);
            assert_eq!(tf.scale, Vec3::splat(0.71875));
            assert!(tf.forward().dot((eye - tf.translation).normalize()) > 0.99999);
            let id = plume.mat_handle.id();
            let mut materials = world.resource_mut::<Assets<PyroMaterial>>();
            let mut material = materials.get_mut(id).unwrap();
            let look = material.look_mut();
            assert_eq!(look.local_light_1_pos, Vec4::new(4., 3., 2., 0.125));
            assert!(look.local_light_1_col.x > 0.);
        }
        app.world_mut().resource_mut::<SimRes>().0.tick = 105;
        app.update();
        assert_eq!(
            app.world().resource::<SotaVfxTelemetry>().pyro_6way_active,
            0
        );
    }

    #[test]
    fn the_first_render_after_a_burst_obeys_the_cap_and_reports_the_survivors() {
        fn emit(mut commands: Commands, old: Query<Entity, With<SotaPyro6WayBurst>>) {
            for entity in &old {
                commands.entity(entity).despawn();
            }
            for i in 0..MAX_CONCURRENT_PYRO_6WAY + 3 {
                commands.spawn(burst(i as f32));
            }
            // The old, in-emitter count observes only the expiring entity.
            assert_eq!(old.iter().len(), 1);
        }
        let mut app = App::new();
        app.init_resource::<SotaVfxTelemetry>()
            .add_systems(Update, (emit, limit_active).chain());
        app.world_mut().spawn(burst(90.));
        app.update();
        let world = app.world_mut();
        let mut remaining: Vec<_> = world
            .query::<&SotaPyro6WayBurst>()
            .iter(world)
            .map(|b| b.spawn_time_s as usize)
            .collect();
        remaining.sort_unstable();
        assert_eq!(
            remaining,
            (3..MAX_CONCURRENT_PYRO_6WAY + 3).collect::<Vec<_>>()
        );
        assert_eq!(
            world.resource::<SotaVfxTelemetry>().pyro_6way_active as usize,
            remaining.len()
        );
    }
}
