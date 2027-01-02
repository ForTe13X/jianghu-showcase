//! Companions use the same HM08 characters as their named roles in the world.
//! Their simulation trail drives all root motion. The ring follows the actor.

use crate::{
    SimRes,
    actors::{Hm08AnimLibrary, Hm08Gait, m, sim_yaw_rad},
    textures::ProceduralTextures,
};
use bevy::{light::NotShadowCaster, prelude::*};
use jianghu_sim::{COMPANION_COUNT, CompanionId};
use jianghu_world::SettlementScene;
pub(crate) mod chain;
pub(crate) mod guqin;
mod resonance;

#[derive(Component)]
pub struct CompanionActorVis {
    pub idx: usize,
    pub archetype: usize,
    pub player: Option<Entity>,
    pub umbrella: Option<Entity>,
    chain: Option<chain::Kit>,
    gait: usize,
    pace: f32,
    facing: bool,
    /// Wave-24 (`W24-2`): Live kinematic velocity & heading for Tier-A `LocoSotaController`.
    vel_world: Vec3,
    yaw_rad: f32,
    yaw_omega: f32,
}

/// Zero-alloc per-companion Tier-A `LocoSotaController` slot (fixed `[Option; COMPANION_COUNT]`).
struct CompanionLocoSlot {
    root_entity: Entity,
    bindings: crate::loco_sota::npc_rom::Hm08LocoRigBindings,
    controller: crate::loco_sota::LocoSotaController,
    prev_pos: Option<Vec3>,
    prev_yaw: f32,
    last_sim_tick: u64,
}

/// Wave-24 (`W24-2`): Fixed-slot Tier-A `LocoSotaController` runtime driving all recruited
/// companions (`LinWan`, `SuShusheng`, `ZhanButou`) with zero per-frame heap allocations!
#[derive(Resource, Default)]
pub struct CompanionLocoRuntime {
    slots: [Option<CompanionLocoSlot>; COMPANION_COUNT],
    pub active_companions: u8,
}

struct CompanionGroundSampler<'a> {
    sim: &'a jianghu_sim::SimWorld,
    member: &'a jianghu_sim::CompanionMember,
    bvh: Option<&'a jianghu_world::zeroclip_v15::TriangleBvh>,
}

impl crate::loco_sota::GroundSampler for CompanionGroundSampler<'_> {
    fn sample_ground(&self, x: f32, z: f32, ref_y: f32) -> crate::loco_sota::GroundSample {
        if let Some(floor_mm) = crate::actors::active_subterranean_floor_mm(self.sim) {
            return crate::loco_sota::GroundSample {
                height_y: m(floor_mm),
                normal: Vec3::Y,
                surface: crate::loco_sota::FootSurface::Stone,
                on_stairs: false,
            };
        }
        if self.member.floor_level > 0 || self.member.is_indoors {
            return crate::loco_sota::GroundSample {
                height_y: m(self.member.y_mm),
                normal: Vec3::Y,
                surface: crate::loco_sota::FootSurface::Timber,
                on_stairs: false,
            };
        }
        if let Some(bvh) = self.bvh
            && let Some((hy, nrm)) =
                crate::actors::footing::raycast_bvh_walkable_ground(bvh, x, z, ref_y)
        {
            return crate::loco_sota::GroundSample {
                height_y: hy,
                normal: crate::loco_sota::clamp_surface_normal(nrm),
                surface: crate::loco_sota::FootSurface::Stone,
                on_stairs: false,
            };
        }
        let x_mm = (x * 1_000.0) as i32;
        let z_mm = (z * 1_000.0) as i32;
        let hy = resolve_companion_ground_y_m(self.sim, x_mm, z_mm);
        let dx = resolve_companion_ground_y_m(self.sim, x_mm + 200, z_mm)
            - resolve_companion_ground_y_m(self.sim, x_mm - 200, z_mm);
        let dz = resolve_companion_ground_y_m(self.sim, x_mm, z_mm + 200)
            - resolve_companion_ground_y_m(self.sim, x_mm, z_mm - 200);
        let nrm = crate::loco_sota::clamp_surface_normal(Vec3::new(-dx / 0.4, 1.0, -dz / 0.4));
        crate::loco_sota::GroundSample {
            height_y: hy,
            normal: nrm,
            surface: crate::loco_sota::FootSurface::Stone,
            on_stairs: false,
        }
    }
}

#[inline]
fn resolve_companion_loco_intent(
    speed_mps: f32,
    omega: f32,
    prev_intent: crate::loco_sota::LocoIntent,
) -> crate::loco_sota::LocoIntent {
    use crate::loco_sota::LocoIntent;
    if speed_mps >= 4.2 {
        LocoIntent::Sprint
    } else if speed_mps >= 2.35 {
        LocoIntent::Jog
    } else if speed_mps >= 0.14 {
        if prev_intent == LocoIntent::Idle {
            LocoIntent::Start
        } else {
            LocoIntent::Walk
        }
    } else if omega.abs() > 0.45 {
        if omega > 0.0 {
            LocoIntent::TurnInPlaceLeft
        } else {
            LocoIntent::TurnInPlaceRight
        }
    } else {
        LocoIntent::Idle
    }
}

/// Wave-24 (`W24-2`): `PostUpdate` Tier-A `LocoSotaController` system driving all recruited
/// companions (`LinWan`, `SuShusheng`, `ZhanButou`) with 25-bone 3-rocker footing, contrapposto
/// idle, 3-axis clavicles, turn banking, and Contract C `NpcRomTelemetryBuffer` emission!
/// Runs `.after(AnimationSystems).before(plant_lake_feet).before(pose_gaze)`.
#[allow(clippy::too_many_arguments)]
pub fn sync_companion_loco_sota_post_anim(
    sim_res: Res<SimRes>,
    dt_step: Res<crate::FrameSimDelta>,
    motion_db: Option<Res<crate::loco_sota::SharedMotionDatabase>>,
    bvh_cache: Option<Res<crate::zeroclip_runtime::ZeroClipSceneCache>>,
    mut runtime: ResMut<CompanionLocoRuntime>,
    mut npc_rom_tel: Option<ResMut<crate::loco_sota::NpcRomTelemetryBuffer>>,
    actors: Query<(Entity, &CompanionActorVis)>,
    mut lake_feet_q: Query<&mut crate::actors::footing::LakeFeet>,
    kids: Query<&Children>,
    names: Query<&Name>,
    mut tfs: Query<&mut Transform>,
) {
    let Some(db) = motion_db.as_deref() else {
        runtime.active_companions = 0;
        return;
    };
    let sim = &sim_res.0;
    let dt = if dt_step.seconds > 0.0 {
        dt_step.seconds.clamp(1.0 / 240.0, 1.0 / 15.0)
    } else {
        crate::loco_sota::LOCO_SOTA_DT
    };
    let held = dt_step.seconds <= 0.0;
    let scene_bvh = bvh_cache
        .as_deref()
        .filter(|c| c.scene.bvh.tri_count() > 0)
        .map(|c| &c.scene.bvh);
    let hero_pos = Vec3::new(
        m(sim.player.x_mm),
        m(sim.player.elevation_mm),
        m(sim.player.z_mm),
    );

    let mut active = 0u8;
    for (root_ent, vis_c) in &actors {
        let idx = vis_c.idx;
        if idx >= COMPANION_COUNT {
            continue;
        }
        let Some(member) = sim.companion_squad.members.get(idx) else {
            continue;
        };
        if !member.recruited {
            if let Some(pe) = vis_c.player
                && let Ok(mut feet) = lake_feet_q.get_mut(pe)
            {
                feet.set_companion_loco_owned(false);
            }
            continue;
        }
        let root_pos = Vec3::new(
            m(member.x_mm),
            resolve_companion_member_y_m(sim, member),
            m(member.z_mm),
        );
        // Tier-A distance culling (`<= 24 m` from hero) keeps distant companions off CPU.
        if (root_pos.x - hero_pos.x).powi(2) + (root_pos.z - hero_pos.z).powi(2) > 24.0 * 24.0 {
            if let Some(pe) = vis_c.player
                && let Ok(mut feet) = lake_feet_q.get_mut(pe)
            {
                feet.set_companion_loco_owned(false);
            }
            continue;
        }

        let slot = runtime.slots[idx].get_or_insert_with(|| CompanionLocoSlot {
            root_entity: root_ent,
            bindings: crate::loco_sota::npc_rom::Hm08LocoRigBindings::default(),
            controller: crate::loco_sota::LocoSotaController::for_companion(1.0),
            prev_pos: None,
            prev_yaw: vis_c.yaw_rad,
            last_sim_tick: u64::MAX,
        });
        if slot.root_entity != root_ent {
            slot.root_entity = root_ent;
            slot.bindings = crate::loco_sota::npc_rom::Hm08LocoRigBindings::default();
            slot.controller = crate::loco_sota::LocoSotaController::for_companion(1.0);
            slot.prev_pos = None;
        }
        if !slot.bindings.bind_if_needed(root_ent, &kids, &names) {
            continue;
        }

        if !held && slot.last_sim_tick != sim.tick {
            let yaw = vis_c.yaw_rad;
            let vel_world = if vis_c.vel_world.length_squared() > 1e-4 {
                vis_c.vel_world
            } else if let Some(prev) = slot.prev_pos {
                let delta = root_pos - prev;
                if delta.length_squared() <= 9.0 {
                    Vec3::new(delta.x / dt, 0.0, delta.z / dt)
                } else {
                    Vec3::ZERO
                }
            } else {
                Vec3::ZERO
            };
            let speed_mps = vel_world.x.hypot(vel_world.z);
            let omega = if vis_c.yaw_omega.abs() > 1e-4 {
                vis_c.yaw_omega
            } else {
                crate::loco_sota::gait_3rocker::wrap_angle(yaw - slot.prev_yaw) / dt
            };
            let intent =
                resolve_companion_loco_intent(speed_mps, omega, slot.controller.last_intent);
            let sampler = CompanionGroundSampler {
                sim,
                member,
                bvh: scene_bvh,
            };
            let input = crate::loco_sota::LocoInput {
                tick: sim.tick,
                dt_s: dt,
                root_pos,
                vel_world,
                accel_world: Vec3::ZERO,
                facing_yaw: yaw,
                desired_facing_yaw: crate::loco_sota::gait_3rocker::wrap_angle(
                    yaw + omega * crate::loco_sota::VOR_EYE_LEAD_S,
                ),
                facing_omega: omega,
                path_omega: omega,
                intent,
                on_stairs: false,
                martial_carry_weight: if member.active_combo_ticks > 0 {
                    1.0
                } else {
                    0.0
                },
                carry_load: 0.0,
                look_target_world: Some(hero_pos + Vec3::Y * 1.55),
            };
            let _ = slot.controller.step(&input, &db.0, &sampler);
            slot.prev_pos = Some(root_pos);
            slot.prev_yaw = yaw;
            slot.last_sim_tick = sim.tick;
        }

        // Preserve umbrella / FrostJian / Guqin / Chain arm poses while `LocoSotaController` drives
        // grounded 3-rocker legs, contrapposto pelvis/spine, 3-axis clavicles & free arms!
        let in_combo = member.active_combo_ticks > 0;
        let arm_mask = crate::loco_sota::npc_rom::Hm08ArmMask {
            skip_left_arm: in_combo && member.id != CompanionId::LinWan,
            skip_right_arm: in_combo || companion_umbrella_visible(sim, idx),
        };
        let hm08 = slot.controller.current_hm08_pose();
        let written = slot.bindings.apply_pose_masked(&hm08, arm_mask, &mut tfs);
        if written >= 15 {
            if let Some(pe) = vis_c.player
                && let Ok(mut feet) = lake_feet_q.get_mut(pe)
            {
                feet.set_companion_loco_owned(true);
            }
            if let Some(ref mut buf) = npc_rom_tel {
                buf.push_sample(crate::loco_sota::npc_rom::sample_from_loco_controller(
                    sim.tick,
                    -(10 + idx as i32),
                    crate::loco_sota::NpcRomRole::Companion,
                    &slot.controller,
                    in_combo,
                ));
            }
            active = active.saturating_add(1);
        }
    }
    runtime.active_companions = active;
}

#[derive(Component)]
pub struct CompanionComboAuraVis {
    pub idx: usize,
}

/// Fitted hand props are loaded once with the skeleton. The visible one
/// follows the same weather and action predicates as the finger pose.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompanionProp {
    Umbrella(usize),
    FrostJian,
    Guqin(Entity),
    Chain(Entity),
}

/// Wave-8 (`PARITY-4`): Unified companion umbrella visibility predicate delegating directly to
/// `SimWorld::companion_should_hold_umbrella(idx)` (`CharacterWeatherGear::should_hold_umbrella`).
#[inline]
#[must_use]
pub fn companion_umbrella_visible(sim: &jianghu_sim::SimWorld, idx: usize) -> bool {
    let Some(member) = sim.companion_squad.members.get(idx) else {
        return false;
    };
    member.recruited && member.active_combo_ticks == 0 && sim.companion_should_hold_umbrella(idx)
}

/// Serving-height bottom offset (`y_min` in meters) and trestle footprint for elevated M89/M90
/// tabletop relic GLBs that start above ground (matching `world_render/market.rs` joinery).
pub(crate) const GUQIN_ZITHER_SUPPORT_HEIGHT_M: f32 = 0.74;
pub(crate) const GUQIN_ZITHER_TRESTLE_HALF_XZ: (f32, f32) = (0.70, 0.30);
pub(crate) const CHAIN_HOOK_STAND_SUPPORT_HEIGHT_M: f32 = 0.07;
pub(crate) const CHAIN_HOOK_STAND_HALF_XZ: (f32, f32) = (0.50, 0.50);
pub(crate) const WOK_STAND_SUPPORT_HEIGHT_M: f32 = 0.38;
pub(crate) const WOK_STAND_TRESTLE_HALF_XZ: (f32, f32) = (0.66, 0.48);
pub(crate) const CELADON_TUREEN_SUPPORT_HEIGHT_M: f32 = 0.64;
pub(crate) const CELADON_TUREEN_TRESTLE_HALF_XZ: (f32, f32) = (0.54, 0.54);

/// Builds a grounded Northern Song timber trestle or stepped plinth mesh in local space
/// (`y in [0.0, support_height]`) so elevated serving-height relic GLBs rest flush on real joinery
/// at arbitrary world yaw angles without levitating.
pub(crate) fn build_relic_trestle_mesh(half_w: f32, half_d: f32, support_height: f32) -> Mesh {
    let h = support_height.max(0.02);
    let w = half_w.max(0.14);
    let d = half_d.max(0.14);
    let mut batch = crate::joinery::Batch::default();

    if h <= 0.12 {
        // Low stepped Song display plinth matching `market.rs` stand base (`y = 0.0 .. h`).
        let lower_h = h * 0.48;
        let upper_h = h - lower_h;
        batch.block(
            Vec3::new(0.0, lower_h * 0.5, 0.0),
            Vec3::new(2.0 * (w + 0.03), lower_h, 2.0 * (d + 0.03)),
        );
        batch.block(
            Vec3::new(0.0, lower_h + upper_h * 0.5, 0.0),
            Vec3::new(2.0 * w, upper_h, 2.0 * d),
        );
        return batch.mesh();
    }

    let slab_h = 0.064_f32.min(h * 0.35);
    let leg_top = h - slab_h;
    batch.block(
        Vec3::new(0.0, h - slab_h * 0.5, 0.0),
        Vec3::new(2.0 * w, slab_h, 2.0 * d),
    );

    let lx = (w - 0.078).max(0.08);
    let lz = (d - 0.065).max(0.08);
    let foot_h = 0.034_f32.min(leg_top * 0.20);
    let neck_h = 0.046_f32.min(leg_top * 0.30);
    let capital_h = (leg_top - 0.046).max(neck_h + 0.01).min(leg_top - 0.005);

    for dx in [-lx, lx] {
        for dz in [-lz, lz] {
            batch.post(
                Vec3::new(dx, 0.0, dz),
                &[
                    (0.0, 0.051),
                    (foot_h, 0.051),
                    (neck_h, 0.041),
                    (capital_h, 0.041),
                    (leg_top, 0.050),
                ],
            );
        }
    }

    let stretch_y = (h * 0.18).clamp(0.085, 0.140).min(leg_top - 0.05);
    for dx in [-lx, lx] {
        batch.block(
            Vec3::new(dx, stretch_y, 0.0),
            Vec3::new(0.052, 0.038, lz * 2.0),
        );
    }
    for dz in [-lz, lz] {
        batch.block(
            Vec3::new(0.0, stretch_y, dz),
            Vec3::new(lx * 2.0, 0.038, 0.048),
        );
    }

    let apron_h = (leg_top * 0.24)
        .clamp(0.048, 0.098)
        .min((leg_top - stretch_y - 0.03).max(0.03));
    let apron_y = leg_top - apron_h * 0.5;
    for dz in [-lz, lz] {
        batch.block(
            Vec3::new(0.0, apron_y, dz),
            Vec3::new(lx * 2.0, apron_h, 0.040),
        );
    }
    for dx in [-lx, lx] {
        batch.block(
            Vec3::new(dx, apron_y, 0.0),
            Vec3::new(0.040, apron_h, lz * 2.0),
        );
    }

    batch.mesh()
}

/// Spawns the 3 named Song companion actors and the 2 sculpted M89 companion relic props at iconic sites.
pub fn spawn_m89_companions_and_relics(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
    scene: &SettlementScene,
) {
    let trestle_mat =
        tex.aged_wood
            .to_material(materials, Color::srgb(0.46, 0.30, 0.18), 0.72, 0.0);
    // The Qinghe market display is part of the shared street plan; outer relic sites receive
    // matching Northern Song timber trestles/plinths under their serving-height GLB origins.
    for (asset, x, z, yaw, altitude, half_xz, support_h) in [
        (
            &tex.glb_m89_guqin_zither_prop,
            19.8,
            31.6,
            -0.45,
            30_000,
            GUQIN_ZITHER_TRESTLE_HALF_XZ,
            GUQIN_ZITHER_SUPPORT_HEIGHT_M,
        ),
        (
            &tex.glb_m89_iron_chain_hook_weapon,
            -647.2,
            -3_902.5,
            0.25,
            45_000,
            CHAIN_HOOK_STAND_HALF_XZ,
            CHAIN_HOOK_STAND_SUPPORT_HEIGHT_M,
        ),
    ] {
        let y = m(scene
            .terrain_height_at((x * 1000.) as i32, (z * 1000.) as i32, altitude)
            .0);
        let xf = Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(yaw));
        commands.spawn((WorldAssetRoot(asset.clone()), xf, Visibility::Visible));
        let trestle_mesh = meshes.add(build_relic_trestle_mesh(half_xz.0, half_xz.1, support_h));
        commands.spawn((
            Mesh3d(trestle_mesh),
            MeshMaterial3d(trestle_mat.clone()),
            xf,
            Visibility::Visible,
        ));
    }
    let aura_colors = [
        Color::linear_rgba(0.27, 1.65, 1.16, 0.),
        Color::linear_rgba(1.85, 1.32, 0.23, 0.),
        Color::linear_rgba(1.96, 0.55, 0.18, 0.),
    ];
    for (idx, tint) in aura_colors.into_iter().enumerate() {
        let id = CompanionId::from_u8(idx as u8);
        let ring_mesh = meshes.add(resonance::mesh(id));
        let aura_mat = materials.add(StandardMaterial {
            base_color: tint,
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        });
        let (asset, archetype) = match id {
            CompanionId::LinWan => (&tex.glb_m38_heroine_linwan, 0),
            CompanionId::SuShusheng => (&tex.glb_m38_scholar_su, 1),
            CompanionId::ZhanButou => (&tex.glb_m38_constable_zhan, 3),
        };
        commands
            .spawn((
                crate::actors::presence::Presence::default(),
                CompanionActorVis {
                    idx,
                    archetype,
                    player: None,
                    umbrella: None,
                    chain: (id == CompanionId::ZhanButou)
                        .then(|| chain::Kit::new(meshes, materials, tex)),
                    gait: 0,
                    pace: 0.,
                    facing: false,
                    vel_world: Vec3::ZERO,
                    yaw_rad: 0.,
                    yaw_omega: 0.,
                },
                WorldAssetRoot(asset.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .with_children(|p| {
                // Luminous Co-op Combo Martial Resonance Ring at companion feet
                p.spawn((
                    CompanionComboAuraVis { idx },
                    Mesh3d(ring_mesh),
                    MeshMaterial3d(aura_mat),
                    NotShadowCaster,
                    Transform::default(),
                    Visibility::Hidden,
                ));
            });
    }
}

// At 30 Hz a frame includes two accepted moves. The final 60 Hz
// velocity alone may describe only the second half of a sharp turn or
// a slide. Use the same displacement as the feet, even on a duplicate
// frame. First sight and a region jump start from the new velocity.
fn pace(motion: Option<Vec2>, dt: f32, previous: f32, latest: f32) -> f32 {
    let Some(delta) = motion else { return latest };
    if dt <= 0. {
        return previous;
    }
    let mean = delta.length() / dt;
    if mean > 12. { latest } else { mean }
}

/// Synchronizes the 3 companion visual transforms, 3D elevation (`CompanionMember::y_mm`),
/// rain-umbrella hand-prop parity, & co-op combo resonance auras with `SimWorld::companion_squad`.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_m89_companions_and_auras(
    sim_res: Res<SimRes>,
    mut commands: Commands,
    dt: Res<crate::FrameSimDelta>,
    library: Res<Hm08AnimLibrary>,
    tex: Option<Res<ProceduralTextures>>,
    server: Option<Res<AssetServer>>,
    (names, children): (Query<&Name>, Query<&Children>),
    mut players: Query<(&mut AnimationPlayer, Option<&mut AnimationTransitions>)>,
    mut actor_q: Query<(
        Entity,
        &mut CompanionActorVis,
        &mut Transform,
        &mut Visibility,
    )>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut aura_q: Query<
        (
            &CompanionComboAuraVis,
            &MeshMaterial3d<StandardMaterial>,
            &mut Transform,
            &mut Visibility,
        ),
        (Without<CompanionActorVis>, Without<CompanionProp>),
    >,
    mut prop_q: Query<
        (&CompanionProp, &mut Visibility, &mut Transform),
        (Without<CompanionActorVis>, Without<CompanionComboAuraVis>),
    >,
) {
    let sim = &sim_res.0;
    let squad = &sim.companion_squad;
    let mut parents = [Quat::IDENTITY; COMPANION_COUNT];

    for (root, mut vis_c, mut tf, mut vis) in &mut actor_q {
        let Some(member) = squad.members.get(vis_c.idx) else {
            continue;
        };
        if !member.recruited {
            *vis = Visibility::Hidden;
            vis_c.facing = false;
            continue;
        }
        *vis = Visibility::Inherited;
        let wx = m(member.x_mm);
        let wz = m(member.z_mm);
        let ground_y = resolve_companion_member_y_m(sim, member);
        let motion = vis_c
            .facing
            .then(|| Vec2::new(wx, wz) - tf.translation.xz());
        let speed = pace(
            motion,
            dt.seconds,
            vis_c.pace,
            m(member.vx_mm).hypot(m(member.vz_mm)),
        );
        vis_c.pace = speed;
        let prev_pos_xz = tf.translation.xz();
        tf.translation = Vec3::new(wx, ground_y, wz);
        let new_yaw = std::f32::consts::FRAC_PI_2 + sim_yaw_rad(member.yaw_u16);
        if vis_c.facing && dt.seconds > 1e-4 {
            let d_xz = Vec2::new(wx, wz) - prev_pos_xz;
            vis_c.vel_world = if d_xz.length_squared() <= 9.0 {
                Vec3::new(d_xz.x / dt.seconds, 0.0, d_xz.y / dt.seconds)
            } else {
                Vec3::new(m(member.vx_mm), 0.0, m(member.vz_mm))
            };
            vis_c.yaw_omega = (crate::loco_sota::gait_3rocker::wrap_angle(new_yaw - vis_c.yaw_rad)
                / dt.seconds)
                .clamp(-6.0, 6.0);
        } else {
            vis_c.vel_world = Vec3::new(m(member.vx_mm), 0.0, m(member.vz_mm));
            vis_c.yaw_omega = 0.0;
        }
        vis_c.yaw_rad = new_yaw;
        let facing = Quat::from_rotation_y(new_yaw);
        tf.rotation = if vis_c.facing {
            tf.rotation
                .slerp(facing, 1.0 - (-14.0 * dt.seconds.max(0.0)).exp())
        } else {
            facing
        };
        vis_c.facing = true;
        parents[vis_c.idx] = tf.rotation;

        // The umbrella also marks the lifetime of this hand's scene.
        if vis_c.umbrella.is_none_or(|ue| !prop_q.contains(ue))
            && let Some(ref tex_res) = tex
            && let Some(hand_e) = children
                .iter_descendants(root)
                .find(|&e| names.get(e).is_ok_and(|n| n.as_str() == "R_Hand"))
        {
            let umb_kind = crate::biomech_v11::SongHandPropKind::OiledPaperUmbrella;
            let umb_vis = if companion_umbrella_visible(sim, vis_c.idx) {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
            let ue = commands
                .spawn((
                    ChildOf(hand_e),
                    CompanionProp::Umbrella(vis_c.idx),
                    WorldAssetRoot(tex_res.glb_m85_hand_props[umb_kind as usize].clone()),
                    umb_kind.hand_socket_transform(),
                    umb_vis,
                ))
                .id();
            vis_c.umbrella = Some(ue);
            if member.id == CompanionId::LinWan
                && let Some(server) = server.as_deref()
            {
                let mount = crate::actors::presence::combo::mount(member.active_combo_ticks);
                commands.spawn((
                    ChildOf(hand_e),
                    CompanionProp::FrostJian,
                    WorldAssetRoot(crate::actors::presence::combo::jian(server)),
                    mount.unwrap_or_default(),
                    if mount.is_some() {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    },
                ));
            } else if let Some(chest) = children
                .iter_descendants(root)
                .find(|&e| names.get(e).is_ok_and(|n| n.as_str() == "Chest"))
            {
                if member.id == CompanionId::SuShusheng {
                    commands.spawn((
                        ChildOf(chest),
                        CompanionProp::Guqin(root),
                        Transform::IDENTITY,
                        Visibility::Hidden,
                    ));
                } else if let Some(kit) = &vis_c.chain {
                    kit.attach(&mut commands, root, chest);
                }
            }
        }

        // Resolve the animation controller once. A scene reload invalidates the
        // cached generational entity and triggers a new lookup.
        let Some(pe) = vis_c.player.filter(|&e| players.contains(e)).or_else(|| {
            children
                .iter_descendants(root)
                .find(|&e| players.contains(e))
        }) else {
            continue;
        };
        vis_c.player = Some(pe);
        let Ok((mut player, transitions)) = players.get_mut(pe) else {
            continue;
        };
        let ai = vis_c.archetype;
        let (gait, rate) =
            if library.runs[ai].is_some() && speed > if vis_c.gait == 2 { 2.05 } else { 2.45 } {
                (2, (speed / [1.84, 2.04, 2.0, 2.10][ai]).clamp(0.76, 2.20))
            } else if speed > 0.09 {
                (1, (speed / [1.19, 1.27, 1.24, 1.33][ai]).clamp(0.32, 1.65))
            } else {
                (0, 0.93 + 0.035 * vis_c.idx as f32)
            };
        vis_c.gait = gait;
        let node = if gait == 2 {
            library.runs[ai].unwrap_or(library.nodes[ai][1])
        } else {
            library.nodes[ai][gait]
        };
        if let Some(mut tr) = transitions {
            if tr.get_main_animation() != Some(node) || !player.is_playing_animation(node) {
                let seek = Hm08Gait::for_actor(&library, ai).match_step(&player, &tr, node);
                let next = tr.play(&mut player, node, std::time::Duration::from_millis(200));
                next.repeat();
                if let Some(t) = seek {
                    next.set_seek_time(t);
                }
            }
            if let Some(active) = player.animation_mut(node) {
                active.set_speed(rate);
            }
        } else {
            let mut tr = AnimationTransitions::new();
            tr.play(&mut player, node, std::time::Duration::ZERO)
                .repeat()
                .set_speed(rate)
                .set_seek_time(0.3 * vis_c.idx as f32);
            commands.entity(pe).insert((
                AnimationGraphHandle(library.graphs[ai].clone()),
                tr,
                Hm08Gait::for_actor(&library, ai),
                crate::actors::footing::LakeFeet::actor(root),
            ));
        }
    }

    for (aura_c, material, mut tf, mut vis) in &mut aura_q {
        let Some(member) = squad.members.get(aura_c.idx) else {
            continue;
        };
        if !member.recruited || member.active_combo_ticks == 0 {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Inherited;
        let (pose, opacity) = resonance::pose(sim, member, parents[aura_c.idx]);
        *tf = pose;
        if let Some(mut mat) = materials.get_mut(&material.0) {
            mat.base_color.set_alpha(opacity);
        }
    }

    for (prop, mut vis, mut tf) in &mut prop_q {
        let active = match *prop {
            CompanionProp::Umbrella(idx) => companion_umbrella_visible(sim, idx),
            // Two-hand bindings run after sleeve clearance.
            CompanionProp::Guqin(_) | CompanionProp::Chain(_) => continue,
            CompanionProp::FrostJian => {
                let lin = &squad.members[CompanionId::LinWan as usize];
                if lin.recruited
                    && let Some(mount) =
                        crate::actors::presence::combo::mount(lin.active_combo_ticks)
                {
                    *tf = mount;
                    true
                } else {
                    false
                }
            }
        };
        *vis = if active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

/// Wave-8 (`PARITY-4`): Resolves a `CompanionMember`'s true 3D standing elevation (`m`),
/// honoring subterranean M88 tomb / M106 outer crypt floors, indoor storeys & `清河酒楼` 2F stairs
/// (`member.floor_level > 0 || member.is_indoors` -> exact `member.y_mm`), and outdoor bridges/terraces!
#[inline]
pub(crate) fn resolve_companion_member_y_m(
    sim: &jianghu_sim::SimWorld,
    member: &jianghu_sim::CompanionMember,
) -> f32 {
    if let Some(floor_mm) = crate::actors::active_subterranean_floor_mm(sim) {
        return m(floor_mm);
    }
    if member.floor_level > 0 || member.is_indoors {
        return m(member.y_mm);
    }
    resolve_companion_ground_y_m(sim, member.x_mm, member.z_mm).max(m(member.y_mm))
}

/// Resolves companion standing floor elevation (`m`), tracking active M88 tomb (`-18.0 m`),
/// active M106 outer secret crypt (`crypt.floor_elev_mm`, e.g. `-5.0 m` in Jingdezhen), or
/// overworld terrain elevation.
#[inline]
pub(crate) fn resolve_companion_ground_y_m(
    sim: &jianghu_sim::SimWorld,
    x_mm: i32,
    z_mm: i32,
) -> f32 {
    if let Some(floor_mm) = crate::actors::active_subterranean_floor_mm(sim) {
        m(floor_mm)
    } else {
        m(sim.scene.terrain_height_at(x_mm, z_mm, 45_000).0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    fn mesh_y_bounds(mesh: &Mesh) -> (f32, f32) {
        let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("trestle mesh missing Float32x3 positions");
        };
        let mut min_y = f32::INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for &[x, y, z] in pos {
            assert!(x.is_finite() && y.is_finite() && z.is_finite());
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        (min_y, max_y)
    }

    #[test]
    fn fitted_party_tracks_recruitment_rain_combo_and_dismissal() {
        use crate::{
            FrameSimDelta,
            actors::{
                presence::{Presence, companions, pose_gaze},
                rig_test::Rig,
            },
        };
        use bevy::ecs::system::RunSystemOnce;

        // Exercise the actual per-model surface layouts, including Su's beard.
        // The flat hierarchy tests local poses, not final skinned positions.
        let mut app = App::new();
        let mut sim =
            jianghu_sim::SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        sim.player.x_mm = 1_100;
        sim.player.z_mm = 2_200;
        sim.player.elevation_mm = 0;
        sim.weather.wetness_bps = 7_200;
        sim.weather.precip_bps = 4_000;
        app.insert_resource(FrameSimDelta {
            seconds: 1. / 60.,
            ..default()
        })
        .add_systems(Update, (companions, pose_gaze).chain());

        let mut actors = Vec::new();
        for (idx, role) in ["heroine_linwan", "scholar_su", "constable_zhan"]
            .iter()
            .enumerate()
        {
            let rig = Rig::open(&format!("song_{role}_27j"));
            let root = app
                .world_mut()
                .spawn((
                    CompanionActorVis {
                        idx,
                        archetype: [0, 1, 3][idx],
                        player: None,
                        umbrella: None,
                        chain: None,
                        gait: 0,
                        pace: 0.,
                        facing: false,
                        vel_world: Vec3::ZERO,
                        yaw_rad: 0.,
                        yaw_omega: 0.,
                    },
                    Presence::default(),
                    Transform::IDENTITY,
                ))
                .id();
            let mut nodes = std::collections::HashMap::new();
            for node in rig.doc["nodes"].as_array().unwrap() {
                let Some(name) = node["name"].as_str() else {
                    continue;
                };
                let local = if matches!(name, "L_Forearm" | "R_Forearm" | "L_Hand" | "R_Hand") {
                    let offset: [f32; 3] =
                        serde_json::from_value(node["translation"].clone()).unwrap();
                    Transform::from_translation(Vec3::from_array(offset))
                } else {
                    Transform::IDENTITY
                };
                let mut child =
                    app.world_mut()
                        .spawn((Name::new(name.to_owned()), ChildOf(root), local));
                if let Some(mesh) = node["mesh"].as_u64()
                    && let Some(weights) = rig.doc["meshes"][mesh as usize]["weights"].as_array()
                {
                    let mut values = vec![0.; weights.len()];
                    if values.len() >= 18 {
                        values[weights.len() - 8..].fill(0.235);
                    }
                    child.insert(MorphWeights::new(values, None).unwrap());
                }
                nodes.insert(name.rsplit("_27j_").next().unwrap().to_owned(), child.id());
            }
            let umbrella = app
                .world_mut()
                .spawn((
                    ChildOf(nodes["R_Hand"]),
                    CompanionProp::Umbrella(idx),
                    Visibility::Visible,
                ))
                .id();
            app.world_mut()
                .get_mut::<CompanionActorVis>(root)
                .unwrap()
                .umbrella = Some(umbrella);
            actors.push((root, nodes));
        }
        // A new game starts with all three companions. Start this check
        // with the persistent scene roots dismissed before first use.
        for member in &mut sim.companion_squad.members {
            member.recruited = false;
        }
        sim.tick = 338;
        app.insert_resource(SimRes(sim));
        app.update();
        let sample = |app: &mut App, root| {
            app.world_mut()
                .run_system_once(
                    move |faces: Query<&Presence>, shapes: Query<&MorphWeights>| {
                        faces
                            .get(root)
                            .unwrap()
                            .displayed_companion(&shapes)
                            .map(<[f32]>::to_vec)
                    },
                )
                .unwrap()
        };
        let rot = |app: &App, id| app.world().get::<Transform>(id).unwrap().rotation;
        for (root, _) in &actors {
            assert!(sample(&mut app, *root).is_none());
        }
        for member in &mut app
            .world_mut()
            .resource_mut::<SimRes>()
            .0
            .companion_squad
            .members
        {
            member.recruited = true;
            member.is_indoors = false;
        }
        app.update();
        for (slot, (root, nodes)) in actors.iter().enumerate() {
            let pose = sample(&mut app, *root).unwrap();
            assert_eq!(pose[0], if slot == 0 { 1. } else { 0. });
            assert!(pose[[1, 8, 4][slot]] > 0.);
            assert_eq!(&pose[10..12], &[0.45, 0.84]);
            assert_eq!(&pose[12..], &[0.235; 8]);
            assert_ne!(rot(&app, nodes["R_Fingers"]), Quat::IDENTITY);
            assert_ne!(rot(&app, nodes["Eye.L"]), Quat::IDENTITY);
        }
        let (lin, nodes) = &actors[0];
        let head = rot(&app, nodes["Head"]);
        app.world_mut().resource_mut::<FrameSimDelta>().seconds = 0.;
        app.update();
        assert!(rot(&app, nodes["Head"]).abs_diff_eq(head, 1e-6));
        app.world_mut()
            .get_mut::<MorphWeights>(nodes["LashesAndBrowsMesh"])
            .unwrap()
            .weights_mut()[0] = 0.;
        assert!(sample(&mut app, *lin).is_none());

        app.world_mut().resource_mut::<FrameSimDelta>().seconds = 1. / 60.;
        {
            let mut sim = app.world_mut().resource_mut::<SimRes>();
            sim.0.tick += 12;
            for member in &mut sim.0.companion_squad.members {
                member.active_combo_ticks = 20;
            }
        }
        app.update();
        let engaged = sample(&mut app, *lin).unwrap();
        assert_eq!(engaged[0], 0.);
        assert!(engaged[4] > 0.);
        assert_eq!(&engaged[10..12], &[0.65, 1.0]);
        let su = sample(&mut app, actors[1].0).unwrap();
        let zhan = sample(&mut app, actors[2].0).unwrap();
        assert_eq!(&su[10..12], &[0., 0.]);
        assert_eq!(&zhan[10..12], &[0.87; 2]);
        assert_eq!(&su[12..], &[0.235; 8]);
        assert_eq!(&zhan[12..], &[0.235; 8]);
        let keys = [
            "Chest",
            "L_UpperArm",
            "R_UpperArm",
            "R_Forearm",
            "R_Hand",
            "R_Thumb",
        ];
        let pose = keys.map(|k| rot(&app, nodes[k]));
        assert!(
            pose.iter()
                .all(|q| q.is_normalized() && q.angle_between(Quat::IDENTITY) > 0.05)
        );
        app.world_mut().resource_mut::<FrameSimDelta>().seconds = 0.;
        app.update();
        assert_eq!(pose, keys.map(|k| rot(&app, nodes[k])));
        // When a clip writes the forearm again it must supersede our stored rotation.
        let sampled = Quat::from_rotation_x(0.72);
        app.world_mut()
            .get_mut::<Transform>(nodes["L_Forearm"])
            .unwrap()
            .rotation = sampled;
        app.world_mut().resource_mut::<FrameSimDelta>().seconds = 1. / 60.;
        app.world_mut()
            .resource_mut::<SimRes>()
            .0
            .companion_squad
            .members[0]
            .recruited = false;
        app.update();
        assert_eq!(rot(&app, nodes["L_Forearm"]), sampled);
        for key in [
            "Head",
            "Eye.L",
            "L_Fingers",
            "R_Hand",
            "R_Thumb",
            "Chest",
            "L_UpperArm",
            "R_UpperArm",
            "R_Forearm",
        ] {
            assert_eq!(rot(&app, nodes[key]), Quat::IDENTITY);
        }
        assert_eq!(&sample(&mut app, *lin).unwrap()[10..12], &[0.; 2]);
        assert_eq!(app.world().resource::<SimRes>().0.tick, 350);
        app.world_mut()
            .resource_mut::<SimRes>()
            .0
            .companion_squad
            .members[0]
            .recruited = true;
        app.update();
        assert_eq!(sample(&mut app, *lin).unwrap(), engaged);
    }

    #[test]
    fn linan_cadence_uses_the_complete_render_step_through_a_deflection() {
        let dt = 1. / 30.;
        // A 40 mm two-tick advance with a 2.5 m/s final tick is a walk.
        let speed = pace(Some(Vec2::new(0.024, 0.032)), dt, 0., 2.5);
        assert!((speed - 1.2).abs() < 0.0001);
        assert_eq!(pace(Some(Vec2::ZERO), 0., speed, 0.), speed);
        assert_eq!(pace(Some(Vec2::ZERO), dt, speed, 2.5), 0.);
        assert_eq!(pace(None, dt, 0., 1.5), 1.5);
        assert_eq!(pace(Some(Vec2::X * 50.), dt, speed, 0.), 0.);
    }

    #[test]
    fn companion_relic_trestles_ground_at_zero_and_reach_exact_relic_bottom() {
        for (name, (hw, hd), h) in [
            (
                "guqin_zither",
                GUQIN_ZITHER_TRESTLE_HALF_XZ,
                GUQIN_ZITHER_SUPPORT_HEIGHT_M,
            ),
            (
                "chain_hook_stand",
                CHAIN_HOOK_STAND_HALF_XZ,
                CHAIN_HOOK_STAND_SUPPORT_HEIGHT_M,
            ),
        ] {
            let mesh = build_relic_trestle_mesh(hw, hd, h);
            let (min_y, max_y) = mesh_y_bounds(&mesh);
            assert!(
                min_y.abs() < 1e-4,
                "{name} trestle must rest flush on ground y=0, got min_y={min_y}"
            );
            assert!(
                (max_y - h).abs() < 1e-4,
                "{name} trestle top must reach {h} m, got max_y={max_y}"
            );
            assert!(
                mesh.attribute(Mesh::ATTRIBUTE_NORMAL).is_some(),
                "{name} missing normals"
            );
            assert!(
                mesh.attribute(Mesh::ATTRIBUTE_UV_0).is_some(),
                "{name} missing UVs"
            );
            assert!(
                mesh.attribute(Mesh::ATTRIBUTE_TANGENT).is_some(),
                "{name} missing tangents"
            );
        }
    }

    #[test]
    fn companion_ground_y_tracks_m106_outer_crypt_and_m88_tomb_floors() {
        use jianghu_sim::{PlayerIntent, SimWorld, sim::OuterBossCryptIntent};
        use jianghu_world::{TOMB_FLOOR_Y_MM, WorldRegionId};

        let mut sim = SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        sim.travel_to_region(WorldRegionId::JingdezhenKiln);
        let crypt_idx = sim
            .outer_bosses_crypts
            .index_for_region(WorldRegionId::JingdezhenKiln)
            .expect("JingdezhenKiln M106 crypt");
        sim.step(PlayerIntent {
            outer_boss_crypt_action: Some(OuterBossCryptIntent::DiscoverCrypt(crypt_idx)),
            ..Default::default()
        });
        sim.step(PlayerIntent {
            outer_boss_crypt_action: Some(OuterBossCryptIntent::EnterCrypt(crypt_idx)),
            ..Default::default()
        });

        let crypt = &sim.outer_bosses_crypts.crypts[usize::from(crypt_idx)];
        let y_crypt = resolve_companion_ground_y_m(&sim, sim.player.x_mm, sim.player.z_mm);
        let expected_crypt_y = m(crypt.floor_elev_mm);
        assert!(
            (y_crypt - expected_crypt_y).abs() < 1e-4,
            "Companion inside M106 outer crypt must stand on crypt floor {expected_crypt_y:.3} m, got {y_crypt:.3} m"
        );

        sim.step(PlayerIntent {
            outer_boss_crypt_action: Some(OuterBossCryptIntent::ExitCrypt),
            ..Default::default()
        });
        sim.active_tomb.active_inside = true;
        let y_tomb = resolve_companion_ground_y_m(&sim, sim.player.x_mm, sim.player.z_mm);
        assert!(
            (y_tomb - m(TOMB_FLOOR_Y_MM)).abs() < 1e-4,
            "Companion inside M88 tomb must stand on TOMB_FLOOR_Y_MM ({:.3} m), got {y_tomb:.3} m",
            m(TOMB_FLOOR_Y_MM)
        );
    }

    #[test]
    fn w8_parity4_companion_2f_stair_elevation_and_rain_umbrella_match_sim() {
        use jianghu_sim::SimWorld;

        let mut sim = SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        let (inn_x, inn_z) = jianghu_sim::life_sim::TownVenue::WinehouseInn2F.pos_mm();
        sim.companion_squad.members[0].recruited = true;
        sim.companion_squad.members[0].x_mm = inn_x;
        sim.companion_squad.members[0].z_mm = inn_z;
        sim.companion_squad.members[0].y_mm = 3_520;
        sim.companion_squad.members[0].floor_level = 1;
        sim.companion_squad.members[0].is_indoors = true;

        // 2F Winehouse Inn companion renders at exact 3.52 m (never flattened to 0.0 m!)
        let y_2f = resolve_companion_member_y_m(&sim, &sim.companion_squad.members[0]);
        assert!(
            (y_2f - 3.52).abs() < 1e-4,
            "Companion on 2F inn floor must render at member.y_mm = 3.52 m (got {y_2f:.3} m)"
        );

        // Rain outdoors vs indoors vs tomb vs combo: strictly matches `companion_should_hold_umbrella`!
        sim.weather.wetness_bps = 7_200;
        sim.weather.precip_bps = 4_000;
        assert!(
            !companion_umbrella_visible(&sim, 0),
            "Indoor companion on 2F inn floor must never open rain umbrella"
        );
        sim.companion_squad.members[0].floor_level = 0;
        sim.companion_squad.members[0].is_indoors = false;
        assert!(
            companion_umbrella_visible(&sim, 0),
            "Recruited outdoor companion in rain must open oiled-paper umbrella"
        );
        sim.active_tomb.active_inside = true;
        assert!(
            !companion_umbrella_visible(&sim, 0),
            "Companion inside subterranean M88 tomb must never open umbrella"
        );
        sim.active_tomb.active_inside = false;
        sim.companion_squad.members[0].active_combo_ticks = 20;
        assert!(
            !companion_umbrella_visible(&sim, 0),
            "Companion executing martial co-op combo hides umbrella"
        );
        sim.companion_squad.members[0].active_combo_ticks = 0;
        sim.weather.wetness_bps = 1_000;
        sim.weather.precip_bps = 0;
        assert!(
            !companion_umbrella_visible(&sim, 0),
            "Sunny-day companion must never open umbrella"
        );
    }

    #[test]
    fn w24_companion_tier_a_loco_sota_drives_25_bones_and_emits_telemetry() {
        use crate::FrameSimDelta;
        use crate::loco_sota::{
            LocoBoneId, NpcRomRole, NpcRomTelemetryBuffer, SharedMotionDatabase,
        };

        let mut app = App::new();
        let mut sim =
            jianghu_sim::SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        sim.companion_squad.members[0].recruited = true;
        sim.companion_squad.members[0].x_mm = sim.player.x_mm + 2_000;
        sim.companion_squad.members[0].z_mm = sim.player.z_mm + 1_500;
        sim.companion_squad.members[0].y_mm = sim.player.elevation_mm;

        app.insert_resource(SimRes(sim))
            .insert_resource(FrameSimDelta {
                seconds: 1.0 / 60.0,
                ..default()
            })
            .insert_resource(SharedMotionDatabase::default())
            .insert_resource(CompanionLocoRuntime::default())
            .insert_resource(NpcRomTelemetryBuffer::default())
            .add_systems(PostUpdate, sync_companion_loco_sota_post_anim);

        let root = app
            .world_mut()
            .spawn((
                CompanionActorVis {
                    idx: 0,
                    archetype: 0,
                    player: None,
                    umbrella: None,
                    chain: None,
                    gait: 1,
                    pace: 2.8,
                    facing: true,
                    vel_world: Vec3::new(0.0, 0.0, 2.8),
                    yaw_rad: 0.0,
                    yaw_omega: 0.4,
                },
                Transform::IDENTITY,
            ))
            .id();
        let mut bone_ents = std::collections::HashMap::new();
        for bid in LocoBoneId::ALL {
            let e = app
                .world_mut()
                .spawn((
                    Name::new(bid.hm08_name()),
                    Transform::IDENTITY,
                    ChildOf(root),
                ))
                .id();
            bone_ents.insert(bid, e);
        }

        for tick in 1..=20u64 {
            {
                let mut sr = app.world_mut().resource_mut::<SimRes>();
                sr.0.tick = tick;
                sr.0.companion_squad.members[0].z_mm += 47;
            }
            app.update();
        }

        let rt = app.world().resource::<CompanionLocoRuntime>();
        assert_eq!(
            rt.active_companions, 1,
            "Recruited companion must run Tier-A LocoSota"
        );
        let l_sh_rot = app
            .world()
            .get::<Transform>(bone_ents[&LocoBoneId::LShoulder])
            .unwrap()
            .rotation;
        assert!(
            l_sh_rot.angle_between(Quat::IDENTITY) > 0.05,
            "Tier-A Companion must drive live 3-axis L_Shoulder clavicle"
        );
        let tel = app.world().resource::<NpcRomTelemetryBuffer>();
        assert!(
            tel.iter_ordered().any(|s| s.role == NpcRomRole::Companion
                && s.is_moving
                && s.max_joint_delta_deg <= 45.0),
            "Tier-A Companion must emit Contract C NpcRomRole::Companion telemetry"
        );
    }
}
