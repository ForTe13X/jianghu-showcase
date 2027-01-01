//! Render active fractures and inspect their material after updates.
//! Visibility indicates render eligibility. Pixel coverage is unknown.
mod slots;
mod window;
use super::{
    DebrisShardArchetype, SotaVfxState, destructible_kind_index, destructible_kind_stem, m,
    motion::Motion, rbd_vat_weathering_tint,
};
use bevy::{camera::visibility::VisibleEntities, ecs::system::SystemParam, prelude::*};
use jianghu_sim::{
    SimWorld,
    sim::{DestructiblePropKind, SimDestructibleBreakEvent},
};
use jianghu_vfx::{
    in_view,
    rbd::{
        Source,
        render::{RbdVatArchetype, RbdVatMaterial, Surface},
    },
};
use serde::Serialize;
use slots::{Admission, Slots};
use window::{Burst, Frame};

#[derive(Component)]
struct Playing {
    scene_prop_idx: i32,
    kind: DestructiblePropKind,
    break_tick: u64,
    frame_count: u32,
    /// Keep camera rejection centred on the hit, independent of the mesh's pivot.
    origin: Vec3,
    base_y_mm: i32,
    is_indoors: bool,
}

type ActiveClip = (
    Entity,
    &'static Playing,
    &'static MeshMaterial3d<RbdVatMaterial>,
);

#[derive(SystemParam)]
pub(super) struct Playback<'w, 's> {
    materials: ResMut<'w, Assets<RbdVatMaterial>>,
    playing: Query<'w, 's, ActiveClip>,
}

impl Playback<'_, '_> {
    pub(super) fn sync(
        &mut self,
        commands: &mut Commands,
        pack: &[RbdVatArchetype; super::ALL_RBD_VAT_KINDS.len()],
        sim: &SimWorld,
        motion: &Motion,
        cam_pos: Vec3,
    ) -> Frame {
        let is_indoors = sim.player.is_indoors;
        // The ECS owns lifetime. Rebuild at most three entries so an entity
        // removed by a room unload cannot reserve a slot indefinitely.
        let mut slots = Slots::new(is_indoors);
        for (entity, clip, material) in &self.playing {
            let elapsed = sim.tick.saturating_sub(clip.break_tick);
            let inside = clip.is_indoors || is_indoors;
            let hold = if inside { 48 } else { 150 };
            let expired = motion.reset
                || elapsed > u64::from(clip.frame_count) + hold
                || (is_indoors && !clip.is_indoors)
                || (inside && clip.origin.distance(cam_pos) < 1.20)
                || !still_broken(&sim.scene, clip.scene_prop_idx);
            if expired || !slots.keep(clip.scene_prop_idx, entity, elapsed, clip.frame_count) {
                commands.entity(entity).try_despawn();
                continue;
            }
            if let Some(mut mat) = self.materials.get_mut(&material.0) {
                mat.seek(elapsed);
            }
        }

        let mut frame = Frame::default();
        for brk in window::pending(sim.destructible_break_history(), sim.tick, motion) {
            if !still_broken(&sim.scene, brk.scene_prop_idx) {
                continue;
            }
            // Food on these tables belongs to the room set.
            if is_indoors
                && matches!(
                    brk.kind,
                    DestructiblePropKind::BanquetTable | DestructiblePropKind::TeaTable
                )
            {
                continue;
            }
            let pos = Vec3::from_array(brk.pos_mm.map(m));
            // Keep close-up combat prop shatters alive (`>= 1.20 m` from camera) so jars &
            // tables near the hero play smooth multi-frame Houdini Voronoi splinters (`#905 V5`).
            if pos.distance(cam_pos) < 1.20 {
                continue;
            }
            let arch = &pack[destructible_kind_index(brk.kind)];
            let delay = sim.tick - brk.tick;
            // Never start an already settled take at the end of a long skip.
            if delay >= u64::from(arch.frames()) {
                continue;
            }
            match slots.admit(brk.scene_prop_idx, delay) {
                Admission::Skip => continue,
                Admission::Replace(entity) => commands.entity(entity).try_despawn(),
                Admission::Start => (),
            }
            let dir = Vec3::new(
                brk.shatter_dir_q16[0] as f32 / 65_536.0,
                brk.shatter_dir_q16[1] as f32 / 65_536.0,
                brk.shatter_dir_q16[2] as f32 / 65_536.0,
            )
            .normalize_or(Vec3::X);
            let yaw = (-dir.z).atan2(dir.x);
            let surface = Surface {
                exterior: rbd_vat_weathering_tint(brk.kind),
                interior: Vec4::new(0.11, 0.068, 0.042, 0.90),
                metallic: if matches!(
                    brk.kind,
                    DestructiblePropKind::BronzeBrazier | DestructiblePropKind::BronzeBellStand
                ) {
                    0.62
                } else {
                    0.04
                },
                wet_wine: matches!(
                    brk.kind,
                    DestructiblePropKind::WineJar | DestructiblePropKind::WineVat
                ),
            };
            let mat_handle = self.materials.add(arch.material(delay, surface));
            commands.spawn((
                arch.instance(mat_handle),
                placement(brk, yaw, is_indoors),
                Visibility::Visible,
                Playing {
                    scene_prop_idx: brk.scene_prop_idx,
                    kind: brk.kind,
                    break_tick: brk.tick,
                    frame_count: arch.frames(),
                    origin: pos,
                    base_y_mm: brk.base_y_mm,
                    is_indoors,
                },
            ));

            let ground_y = m(sim
                .scene
                .terrain_height_at(brk.pos_mm[0], brk.pos_mm[2], brk.pos_mm[1] + 1_200)
                .0);
            frame.push(Burst {
                delay: delay as u32,
                pos,
                dir,
                ground_y,
                kind: brk.kind,
                seed: (brk.tick as u32).wrapping_add((brk.scene_prop_idx as u32).wrapping_mul(53)),
                is_indoors,
            });
        }
        frame.active = slots.len();
        frame
    }
}

/// The game mesh was fractured on the XZ plane. Scale and turn it about that plane.
pub(super) fn placement(event: &SimDestructibleBreakEvent, yaw: f32, indoors: bool) -> Transform {
    let [x, _, z] = event.pos_mm;
    let scale = if indoors { 0.58 } else { 0.74 };
    Transform::from_xyz(super::m(x), super::m(event.base_y_mm), super::m(z))
        .with_rotation(Quat::from_rotation_y(yaw))
        .with_scale(Vec3::splat(scale))
}

#[derive(Serialize)]
pub(crate) struct FractureSample {
    tick: Option<u64>,
    camera_active: bool,
    float_clips: usize,
    meshes_ready: usize,
    instances: Vec<Instance>,
}

#[derive(Serialize)]
struct Instance {
    prop: i32,
    kind: &'static str,
    break_tick: u64,
    base_y_mm: i32,
    mesh_y_m: f32,
    visible: bool,
    /// Current and previous local frame numbers in the submitted uniform.
    frames: Option<[u32; 2]>,
    wine_progress: Option<f32>,
}

#[derive(SystemParam)]
pub(crate) struct FractureView<'w, 's> {
    state: Option<Res<'w, SotaVfxState>>,
    materials: Option<Res<'w, Assets<RbdVatMaterial>>>,
    cameras: Query<'w, 's, (&'static Camera, &'static VisibleEntities), crate::PlayCamera>,
    props: Query<
        'w,
        's,
        (
            &'static Playing,
            &'static MeshMaterial3d<RbdVatMaterial>,
            &'static Transform,
            Entity,
        ),
    >,
}

impl FractureView<'_, '_> {
    pub(crate) fn sample(&self, meshes: Option<&Assets<Mesh>>) -> Option<FractureSample> {
        let state = self.state.as_ref()?;
        let mut instances: Vec<_> = self
            .props
            .iter()
            .map(|(prop, handle, transform, entity)| {
                let material = self
                    .materials
                    .as_ref()
                    .and_then(|store| store.get(&handle.0));
                Instance {
                    prop: prop.scene_prop_idx,
                    kind: destructible_kind_stem(prop.kind),
                    break_tick: prop.break_tick,
                    base_y_mm: prop.base_y_mm,
                    mesh_y_m: transform.translation.y,
                    visible: self
                        .cameras
                        .iter()
                        .any(|(camera, visible)| in_view(camera, visible, entity)),
                    frames: material.map(RbdVatMaterial::frame_pair),
                    wine_progress: material.map(RbdVatMaterial::wine_progress),
                }
            })
            .collect();
        instances.sort_unstable_by_key(|i| i.prop);
        let pack = &state.rbd_archetypes;
        Some(FractureSample {
            tick: state.clock.tick,
            camera_active: self.cameras.iter().any(|(camera, _)| camera.is_active),
            float_clips: pack
                .iter()
                .filter(|a| a.source == Some(Source::HoudiniF32))
                .count(),
            meshes_ready: pack
                .iter()
                .filter(|a| meshes.is_some_and(|store| store.contains(&a.mesh)))
                .count(),
            instances,
        })
    }
}

/// The 192 solver slots are transient. A raid reset can restore the source
/// prop while a clip is still playing and a different prop can reuse a slot.
pub(super) fn still_broken(scene: &jianghu_world::SettlementScene, index: i32) -> bool {
    scene
        .props
        .get(index as usize)
        .is_some_and(|p| p.is_destroyed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restored_keg_retires_its_fracture_without_hiding_nearby_breaks() {
        let mut rng = jianghu_core::RngService::new(42);
        let mut scene = jianghu_world::SettlementScene::build_qinghe(&mut rng);
        scene.props[0].is_destroyed = true;
        scene.props[1].is_destroyed = true;
        assert!(still_broken(&scene, 0));
        scene.props[0].is_destroyed = false;
        assert!(!still_broken(&scene, 0));
        assert!(still_broken(&scene, 1));
        assert!(!still_broken(&scene, -1));
        assert!(!still_broken(&scene, scene.props.len() as i32));
    }

    #[test]
    fn fracture_placement_uses_the_base_at_both_scales_and_below_street_level() {
        let mut event = SimDestructibleBreakEvent {
            tick: 5,
            prop_id: 0,
            scene_prop_idx: 0,
            kind: jianghu_sim::sim::DestructiblePropKind::WineJar,
            pos_mm: [1400, 990, -2700],
            base_y_mm: 700,
            shatter_dir_q16: [0, 0, 65536],
            surface_normal_q16: [0, 65536, 0],
            impulse_mm_s: 3000,
            fiery: false,
        };
        for (indoors, scale) in [(true, 0.58), (false, 0.74)] {
            for y in [700, 0, -4200] {
                event.base_y_mm = y;
                event.pos_mm[1] = y + 290;
                let tx = placement(&event, 1.25, indoors);
                let base = tx.transform_point(Vec3::ZERO);
                assert!(base.abs_diff_eq(Vec3::new(1.4, y as f32 / 1000., -2.7), 1e-6));
                assert!((tx.transform_point(Vec3::Y) - base).abs_diff_eq(Vec3::Y * scale, 1e-6));
            }
        }
    }
}
