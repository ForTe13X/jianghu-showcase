//! M109 — One-way crowd contact projection for Bevy.
//! Samples procedural body and garment proxies against the active scene.
//!
//! Strictly one-way client visual post-pass operating ONLY on client visual `Transform`s of:
//! - `Wave1RegionalCitizenVis` (regional living citizens across Song cities)
//! - `NpcRoot` (Qinghe Tier-0 walking/dining inhabitants & their child `Hm08NpcRig`s)
//! - Standalone `Hm08NpcRig` (streamed travelers / festival crowds / test actors)
//!
//! Corrections affect the visual root and leave the simulation hash unchanged.
//! Check final footwear, fabric and attachments on the deformed meshes separately.

// Live plugin registered in `main.rs` (`ZeroClipRuntimePlugin`); allow unused public inspection
// helpers & telemetry fields consumed by ECS tests and `[F12]` diagnostic overlays.
#![allow(dead_code)]

use crate::SimRes;
use crate::actors::{Hm08NpcRig, NpcRoot};
use crate::biomech_v11::SongBiomechV11State;
use crate::wave1_render::Wave1RegionalCitizenVis;
use bevy::prelude::*;
use jianghu_core::StateHash;
use jianghu_sim::LiveActivityGoal;
use jianghu_world::{
    CROWD_CLOTH_MIN_CLEARANCE_MM, CROWD_SOLE_MIN_CLEARANCE_MM, CROWD_ZEROCLIP_BUDGET_US,
    CrowdActorInput, CrowdActorPosture, CrowdActorResolution, CrowdZeroClipConfig,
    CrowdZeroClipScene, CrowdZeroClipSolver, SettlementScene, WorldRegionId, ZeroClipVec3,
};
use std::collections::BTreeMap;

mod observation;
mod order;
pub(crate) use observation::Contacts;
use order::PendingRoot;
mod presented;
pub(crate) use presented::Presented;

// =============================================================================
// 1. Plugin, Scene Cache, Solver State & Telemetry Resources
// =============================================================================

/// Apply crowd contact before the feet are planted and the gaze is solved.
pub struct ZeroClipRuntimePlugin;

impl Plugin for ZeroClipRuntimePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ZeroClipRuntimeTelemetry>()
            .init_resource::<ZeroClipSceneCache>()
            .init_resource::<ZeroClipSolverState>()
            .add_systems(
                PostUpdate,
                sync_live_crowd_zeroclip
                    .after(bevy::app::AnimationSystems)
                    .before(crate::actors::footing::plant_lake_feet)
                    .before(bevy::transform::TransformSystems::Propagate),
            );
    }
}

/// Optional per-entity hint overriding inferred locomotion/dining posture & wide-robe drape.
///
/// Live game entities do NOT require this component — posture and robe flags are automatically
/// inferred from `SimRes`, `Wave1RegionalCitizenVis`, `Hm08NpcRig`, and `NpcRoot`.
#[derive(Component, Clone, Copy, Debug)]
pub struct ZeroClipCrowdActorHint {
    pub posture: CrowdActorPosture,
    pub has_wide_robe: bool,
    pub carrying_tray: bool,
    pub ground_y_m: f32,
    pub speed_mps: f32,
}

/// Cached active-region exact `TriangleBvh` + Whole-Scene `FurnAffordanceSDF` scene geometry
/// for streets, market stalls, tea/banquet dining tables, stools/benches, doorways, and pillars.
#[derive(Resource, Clone, Debug)]
pub struct ZeroClipSceneCache {
    pub cached_region: Option<WorldRegionId>,
    pub scene: CrowdZeroClipScene,
    pub build_count: u32,
    locked_custom: bool,
    // Snapshot the actual breakage flags, not the number of broken props.
    // Save restoration may exchange two jars without changing the count.
    destroyed: Vec<bool>,
}

impl Default for ZeroClipSceneCache {
    fn default() -> Self {
        Self {
            cached_region: None,
            scene: CrowdZeroClipScene::empty(),
            destroyed: Vec::new(),
            build_count: 0,
            locked_custom: false,
        }
    }
}

impl ZeroClipSceneCache {
    /// Builds a cache immediately from a `SettlementScene` for `region`.
    pub fn from_settlement_scene(region: WorldRegionId, scene: &SettlementScene) -> Self {
        Self {
            cached_region: Some(region),
            scene: CrowdZeroClipScene::from_settlement_scene(scene),
            destroyed: scene.props.iter().map(|p| p.is_destroyed).collect(),
            build_count: 1,
            locked_custom: false,
        }
    }

    /// Wraps a custom pre-built `CrowdZeroClipScene` (locked against automatic region overwrite).
    pub fn from_custom_scene(scene: CrowdZeroClipScene) -> Self {
        Self {
            cached_region: None,
            scene,
            build_count: 1,
            locked_custom: true,
            destroyed: Vec::new(),
        }
    }

    /// Rebuild when changing districts or restoring a different set of props.
    pub fn ensure_synced(&mut self, region: WorldRegionId, settlement: &SettlementScene) {
        if self.locked_custom {
            return;
        }
        if self.cached_region != Some(region)
            || self.build_count == 0
            || !self
                .destroyed
                .iter()
                .copied()
                .eq(settlement.props.iter().map(|p| p.is_destroyed))
        {
            self.destroyed.clear();
            self.destroyed
                .extend(settlement.props.iter().map(|p| p.is_destroyed));
            self.scene = CrowdZeroClipScene::from_settlement_scene(settlement);
            self.cached_region = Some(region);
            self.build_count = self.build_count.saturating_add(1);
        }
    }
}

// Keep observations separate from the last rendered root. Measuring the
// corrected pose would feed this pass's own lateral correction into gait.
#[derive(Clone, Copy, Debug)]
struct RootSample {
    observed: Vec3,
    projected: ZeroClipVec3,
    frame: u64,
}

impl ZeroClipSolverState {
    fn last_root(&self, entity: Entity, position: Vec3, seconds: f32) -> Option<RootSample> {
        // Match the regional animation's walk/warp threshold. Never sweep a
        // replacement actor from the previous side of a cut or a floor change.
        let limit = 6.0 * seconds;
        self.prev_positions.get(&entity).copied().filter(|p| {
            let jump = position - p.observed;
            jump.x.hypot(jump.z) <= limit + 0.002 && jump.y.abs() <= limit.max(0.30)
        })
    }
}

/// Solver state and reusable frame buffers. Keep only actors present in the last step.
#[derive(Resource, Debug)]
pub struct ZeroClipSolverState {
    pub solver: CrowdZeroClipSolver,
    pending: Vec<PendingRoot>,
    inputs_scratch: Vec<CrowdActorInput>,
    targets_scratch: Vec<ResolvedEntityTarget>,
    resolutions_scratch: Vec<CrowdActorResolution>,
    prev_positions: BTreeMap<Entity, RootSample>,
}

impl Default for ZeroClipSolverState {
    fn default() -> Self {
        Self {
            solver: CrowdZeroClipSolver::new(CrowdZeroClipConfig::default()),
            pending: Vec::with_capacity(96),
            inputs_scratch: Vec::with_capacity(96),
            targets_scratch: Vec::with_capacity(96),
            resolutions_scratch: Vec::with_capacity(96),
            prev_positions: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum ResolvedEntityKind {
    RegionalCitizen,
    NpcRoot { child_hm08: Option<Entity> },
    StandaloneHm08,
}

#[derive(Clone, Copy, Debug)]
struct ResolvedEntityTarget {
    entity: Entity,
    kind: ResolvedEntityKind,
    index: usize,
    base_y: f32,
}

/// Telemetry for the last active simulation sample, excluding readback frames.
#[derive(Resource, Clone, Debug)]
pub struct ZeroClipRuntimeTelemetry {
    pub frames_solved: u64,
    pub active_region_id: u8,
    pub scene_triangles: u32,
    pub scene_obstacles: u32,
    pub scene_dining_sets: u32,
    pub total_crowd_actors: u32,
    pub off_region_roots: u32,
    pub high_priority_actors: u32,
    pub resolved_actors: u32,
    pub deferred_idle_actors: u32,
    pub adjusted_roots: u32,
    pub rejected_roots: u32,
    pub(crate) contacts: Contacts,
    pub max_applied_mm: f32,
    pub vertices_tested: u32,
    pub bvh_hits: u32,
    pub sdf_pushes: u32,
    pub ogc_cloth_lifts: u32,
    pub ccd_tunnels_caught: u32,
    pub clamped_steps: u32,
    pub max_before_penetration_mm: f32,
    pub max_residual_penetration_mm: f32,
    pub min_cloth_clearance_mm: f32,
    pub min_sole_clearance_mm: f32,
    pub frame_budget_us: u32,
    pub last_frame_us: u32,
    pub peak_frame_us: u32,
    pub within_500us_budget: bool,
    pub cumulative_bvh_hits: u64,
    pub cumulative_sdf_pushes: u64,
    pub cumulative_ogc_cloth_lifts: u64,
    pub last_state_hash: StateHash,
}

impl Default for ZeroClipRuntimeTelemetry {
    fn default() -> Self {
        Self {
            frames_solved: 0,
            active_region_id: 0,
            scene_triangles: 0,
            scene_obstacles: 0,
            scene_dining_sets: 0,
            total_crowd_actors: 0,
            off_region_roots: 0,
            high_priority_actors: 0,
            resolved_actors: 0,
            deferred_idle_actors: 0,
            adjusted_roots: 0,
            rejected_roots: 0,
            contacts: Contacts::default(),
            max_applied_mm: 0.0,
            vertices_tested: 0,
            bvh_hits: 0,
            sdf_pushes: 0,
            ogc_cloth_lifts: 0,
            ccd_tunnels_caught: 0,
            clamped_steps: 0,
            max_before_penetration_mm: 0.0,
            max_residual_penetration_mm: 0.0,
            min_cloth_clearance_mm: CROWD_CLOTH_MIN_CLEARANCE_MM,
            min_sole_clearance_mm: CROWD_SOLE_MIN_CLEARANCE_MM,
            frame_budget_us: CROWD_ZEROCLIP_BUDGET_US,
            last_frame_us: 0,
            peak_frame_us: 0,
            within_500us_budget: true,
            cumulative_bvh_hits: 0,
            cumulative_sdf_pushes: 0,
            cumulative_ogc_cloth_lifts: 0,
            last_state_hash: StateHash([0; 32]),
        }
    }
}

impl ZeroClipRuntimeTelemetry {
    /// Crisp Chinese telemetry summary for `[F12]` / HUD overlay integration.
    /// Contains strictly live measured counters — zero hardcoded completion percentages or em-dash tofu.
    pub fn format_zeroclip_telemetry_zh(&self) -> String {
        let budget_tag = if self.within_500us_budget {
            "达标<=500us"
        } else {
            "超限>500us"
        };
        format!(
            "零穿物理60Hz | 人群 {}/{} · 顶点 {} · BVH {} · SDF {} · OGC提摆 {} | 残余 {:.3}mm · 衣隙 +{:.2}mm · 鞋隙 +{:.2}mm | 耗时 {}us ({})",
            self.resolved_actors,
            self.total_crowd_actors,
            self.vertices_tested,
            self.bvh_hits,
            self.sdf_pushes,
            self.ogc_cloth_lifts,
            self.max_residual_penetration_mm,
            self.min_cloth_clearance_mm,
            self.min_sole_clearance_mm,
            self.last_frame_us,
            budget_tag,
        )
    }
}

// =============================================================================
// 2. Live 60 Hz ECS System (`sync_live_crowd_zeroclip`)
// =============================================================================

#[inline]
fn to_zc_vec3(v: Vec3) -> ZeroClipVec3 {
    ZeroClipVec3::new(v.x, v.y, v.z)
}

#[inline]
fn extract_yaw_rad(rot: Quat) -> f32 {
    let fwd = rot * Vec3::Z;
    if fwd.x.is_finite() && fwd.z.is_finite() && (fwd.x * fwd.x + fwd.z * fwd.z) > 1e-8 {
        fwd.x.atan2(fwd.z)
    } else {
        0.0
    }
}

#[inline]
fn posture_from_goal(
    goal: Option<LiveActivityGoal>,
    is_walking: bool,
    actor_seed: usize,
) -> (CrowdActorPosture, bool) {
    if let Some(g) = goal {
        match g {
            LiveActivityGoal::DawnBreakfast
            | LiveActivityGoal::MiddayDining
            | LiveActivityGoal::NightMarketDining
            | LiveActivityGoal::HouseholdSupper
            | LiveActivityGoal::VegetarianRefectory => {
                if is_walking {
                    return (CrowdActorPosture::Walking, false);
                }
                let p = if actor_seed.is_multiple_of(2) {
                    CrowdActorPosture::ReachingTable
                } else {
                    CrowdActorPosture::SeatedDining
                };
                return (p, false);
            }
            LiveActivityGoal::DeliveringTakeout => {
                return (CrowdActorPosture::CarryingTray, true);
            }
            LiveActivityGoal::WhiskingTea | LiveActivityGoal::TeaContestSocial => {
                return (
                    if is_walking {
                        CrowdActorPosture::CarryingTray
                    } else {
                        CrowdActorPosture::ReachingTable
                    },
                    true,
                );
            }
            _ => {}
        }
    }
    if is_walking {
        (CrowdActorPosture::Walking, false)
    } else {
        (CrowdActorPosture::IdleStanding, false)
    }
}

/// Strictly one-way client visual crowd Zero-Clip system (`PostUpdate`).
///
/// The solver derives samples from posture, gait, scale and root motion. It does
/// not read the final skin or move the player. Only world-space roots may be
/// solved here. A nested rig can supply posture data to its owner.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_live_crowd_zeroclip(
    sim_res: Option<Res<SimRes>>,
    scopes: Query<&crate::world_render::RegionEntityScope>,
    step: Option<Res<crate::FrameSimDelta>>,
    mut scene_cache: ResMut<ZeroClipSceneCache>,
    mut solver_state: ResMut<ZeroClipSolverState>,
    mut telemetry: ResMut<ZeroClipRuntimeTelemetry>,
    mut regional_q: Query<
        (
            Entity,
            &Wave1RegionalCitizenVis,
            &mut Transform,
            Option<&mut SongBiomechV11State>,
            Option<&ZeroClipCrowdActorHint>,
        ),
        (Without<NpcRoot>, Without<Hm08NpcRig>, Without<ChildOf>),
    >,
    mut npc_root_q: Query<
        (
            Entity,
            &NpcRoot,
            &mut Transform,
            Option<&Children>,
            Option<&mut SongBiomechV11State>,
            Option<&ZeroClipCrowdActorHint>,
        ),
        (
            Without<Wave1RegionalCitizenVis>,
            Without<Hm08NpcRig>,
            Without<ChildOf>,
        ),
    >,
    mut hm08_q: Query<
        (
            Entity,
            &Hm08NpcRig,
            &mut Transform,
            Option<&ChildOf>,
            Option<&mut SongBiomechV11State>,
            Option<&ZeroClipCrowdActorHint>,
        ),
        (Without<Wave1RegionalCitizenVis>, Without<NpcRoot>),
    >,
) {
    // A GPU readback or an extra present between ticks must not push the
    // same render root a second time. Headless fixtures advance per update.
    let dt = step.as_deref().map_or(1.0 / 60.0, |s| s.seconds);
    if !dt.is_finite() || dt <= 0.0 {
        return;
    }
    // 1. Keep active-region TriangleBvh + FurnAffordanceSDF cache synchronized (read-only on SimRes!)
    let (sim_ref, active_region_id, sim_time_s) = match sim_res.as_deref() {
        Some(sr) => {
            scene_cache.ensure_synced(sr.0.active_region, &sr.0.scene);
            (
                Some(&sr.0),
                sr.0.active_region as u8,
                sr.0.tick as f32 / 60.0,
            )
        }
        None => (None, 0u8, solver_state.solver.frame_index() as f32 / 60.0),
    };

    let state = &mut *solver_state;
    if active_region_id != telemetry.active_region_id {
        state.prev_positions.clear();
    }
    state.pending.clear();

    // The client keeps Qinghe and earlier streamed cities resident.
    // A rig from a separate scene must not consume a solver slot or get
    // a new projected position here. Use the streamer's declared scope
    // first, even if a new scene still has its initial transform.
    let mut outside = 0;
    let mut in_region = |entity, at: Vec3| {
        let Some(world) = sim_ref else {
            return true;
        };
        let region = if let Ok(scope) = scopes.get(entity) {
            scope.0
        } else {
            // Untagged street actors and travelling performers have a
            // world transform. Leave headroom for the atlas' i32 offsets.
            let x = (at.x * 1000.).round();
            let z = (at.z * 1000.).round();
            if x.abs().max(z.abs()) > 2_000_000_000. {
                return false;
            }
            world.scene.region_at(x as i32, z as i32)
        };
        // The original thirteen districts share a continuous scene. A
        // person crossing a street boundary still belongs to its crowd.
        let here = world.active_region == region
            || (!world.active_region.is_continent_macro() && !region.is_continent_macro());
        if !here {
            outside += 1;
        }
        here
    };

    let player_xz = sim_ref.map(|s| Vec2::new(crate::m(s.player.x_mm), crate::m(s.player.z_mm)));
    let far_cull_sq =
        crate::chargen_v2::ACTOR_ACTIVE_CUTOFF_M * crate::chargen_v2::ACTOR_ACTIVE_CUTOFF_M;
    let is_too_far = |at: Vec3| -> bool {
        player_xz.is_some_and(|p| Vec2::new(at.x, at.z).distance_squared(p) > far_cull_sq)
    };

    // 2. Gather Wave1RegionalCitizenVis entities
    for (ent, vis, tf, bio, hint) in &regional_q {
        if !tf.translation.is_finite()
            || !in_region(ent, tf.translation)
            || is_too_far(tf.translation)
        {
            continue;
        }
        let pos = to_zc_vec3(tf.translation);
        let last = state.last_root(ent, tf.translation, dt);
        let prev_pos = last.map_or(pos, |s| s.projected);
        let rig_scale = bio.map_or_else(|| tf.scale.y.clamp(0.75, 1.30), |b| b.rig_scale);
        let sole_hint = bio.map_or(CROWD_SOLE_MIN_CLEARANCE_MM, |b| {
            if b.min_sole_y_mm.is_finite() {
                b.min_sole_y_mm
            } else {
                0.0
            }
        });
        let rc_goal = sim_ref
            .and_then(|s| s.life_sim.regional_citizens.get(vis.citizen_idx))
            .map(|rc| rc.goal);
        let (inferred_posture, inferred_tray) =
            posture_from_goal(rc_goal, vis.last_walking, vis.citizen_idx);
        // Update already stored this frame's x/z in vis.last_*. Use the
        // previous raw sample and the actual elapsed simulation interval.
        let speed_mps = hint.map_or_else(
            || {
                last.map_or(0.0, |s| {
                    let d = tf.translation - s.observed;
                    (d.x.hypot(d.z) / dt).min(3.5)
                })
            },
            |h| h.speed_mps,
        );
        let ground_y_m = hint.map_or(vis.base_y, |h| h.ground_y_m);
        let posture = hint.map_or(inferred_posture, |h| h.posture);
        let has_wide_robe = hint.map_or(vis.archetype <= 1, |h| h.has_wide_robe);
        let carrying_tray = hint.map_or(inferred_tray, |h| h.carrying_tray);
        let phase = (sim_time_s * 3.2 + vis.citizen_idx as f32 * 0.73) % std::f32::consts::TAU;

        state.pending.push(PendingRoot {
            input: CrowdActorInput {
                actor_id: 0,
                position: pos,
                prev_position: prev_pos,
                yaw_rad: extract_yaw_rad(tf.rotation),
                rig_scale,
                ground_y_m,
                sole_clearance_hint_mm: sole_hint,
                speed_mps,
                gait_phase_rad: phase,
                posture,
                has_wide_robe,
                carrying_tray,
            },
            target: ResolvedEntityTarget {
                entity: ent,
                kind: ResolvedEntityKind::RegionalCitizen,
                index: vis.citizen_idx,
                base_y: ground_y_m,
            },
            rig_seed: 0,
        });
    }

    // 3. Gather human NpcRoot entities (incorporating child Hm08NpcRig & SongBiomechV11State if present)
    for (ent, root, tf, children, root_bio, hint) in &npc_root_q {
        if root.is_wildling
            || !tf.translation.is_finite()
            || !in_region(ent, tf.translation)
            || is_too_far(tf.translation)
        {
            continue;
        }
        let mut child_hm08: Option<Entity> = None;
        let mut child_archetype: u8 = 0;
        let mut child_phase: f32 = (root.idx as f32) * 0.61;
        let mut child_scale: Option<f32> = None;
        let mut child_sole: Option<f32> = None;

        if let Some(kids) = children {
            for kid in kids.iter() {
                if let Ok((k_ent, rig, _, _, k_bio, _)) = hm08_q.get(kid) {
                    child_hm08 = Some(k_ent);
                    child_archetype = rig.archetype;
                    child_phase = rig.seed_phase + rig.clip_time * 2.4;
                    if let Some(b) = k_bio {
                        child_scale = Some(b.rig_scale);
                        child_sole = Some(if b.min_sole_y_mm.is_finite() {
                            b.min_sole_y_mm
                        } else {
                            0.0
                        });
                    }
                    break;
                }
            }
        }

        let pos = to_zc_vec3(tf.translation);
        let last = state.last_root(ent, tf.translation, dt);
        let prev_pos = last.map_or(pos, |s| s.projected);
        let rig_scale = child_scale
            .or_else(|| root_bio.map(|b| b.rig_scale))
            .unwrap_or_else(|| root.base_scale.clamp(0.75, 1.30));
        let sole_hint = child_sole
            .or_else(|| {
                root_bio.map(|b| {
                    if b.min_sole_y_mm.is_finite() {
                        b.min_sole_y_mm
                    } else {
                        0.0
                    }
                })
            })
            .unwrap_or(CROWD_SOLE_MIN_CLEARANCE_MM);

        let (sim_speed, sim_goal, sim_ground_y) = if let Some(s) = sim_ref {
            let spd = if root.idx < s.agents.tier0_count {
                let vx = s.agents.vel_x_mm[root.idx] as f32;
                let vz = s.agents.vel_z_mm[root.idx] as f32;
                vx.hypot(vz) * 0.001
            } else {
                0.0
            };
            let goal = s.life_sim.resident_for_agent(root.idx).map(|r| r.goal);
            let gy = s
                .scene
                .terrain_height_at(
                    (tf.translation.x * 1_000.0) as i32,
                    (tf.translation.z * 1_000.0) as i32,
                    (tf.translation.y * 1_000.0) as i32,
                )
                .0 as f32
                * 0.001;
            // Preserve upper-floor elevation for indoor 2nd-storey diners
            let floor_y = if tf.translation.y > gy + 1.5 {
                tf.translation.y
            } else {
                gy
            };
            (spd, goal, floor_y)
        } else {
            (0.0, None, tf.translation.y.min(0.0))
        };

        let speed_mps = hint.map_or(sim_speed, |h| h.speed_mps);
        let (inferred_posture, inferred_tray) =
            posture_from_goal(sim_goal, speed_mps > 0.08, root.idx);
        let posture = hint.map_or(inferred_posture, |h| h.posture);
        let has_wide_robe = hint.map_or(child_archetype <= 1, |h| h.has_wide_robe);
        let carrying_tray = hint.map_or(inferred_tray, |h| h.carrying_tray);
        let ground_y_m = hint.map_or(sim_ground_y, |h| h.ground_y_m);

        state.pending.push(PendingRoot {
            input: CrowdActorInput {
                actor_id: 0,
                position: pos,
                prev_position: prev_pos,
                yaw_rad: extract_yaw_rad(tf.rotation),
                rig_scale,
                ground_y_m,
                sole_clearance_hint_mm: sole_hint,
                speed_mps,
                gait_phase_rad: (sim_time_s * 3.0 + child_phase) % std::f32::consts::TAU,
                posture,
                has_wide_robe,
                carrying_tray,
            },
            target: ResolvedEntityTarget {
                entity: ent,
                kind: ResolvedEntityKind::NpcRoot { child_hm08 },
                index: root.idx,
                base_y: ground_y_m,
            },
            rig_seed: 0,
        });
    }

    // 4. Gather standalone world-space Hm08NpcRig entities (not already handled via parent NpcRoot)
    for (ent, rig, tf, child_of, bio, hint) in &hm08_q {
        if child_of.is_some()
            || !tf.translation.is_finite()
            || !in_region(ent, tf.translation)
            || is_too_far(tf.translation)
        {
            continue;
        }
        let pos = to_zc_vec3(tf.translation);
        let last = state.last_root(ent, tf.translation, dt);
        let prev_pos = last.map_or(pos, |s| s.projected);
        let rig_scale = bio.map_or_else(|| tf.scale.y.clamp(0.75, 1.30), |b| b.rig_scale);
        let sole_hint = bio.map_or(CROWD_SOLE_MIN_CLEARANCE_MM, |b| {
            if b.min_sole_y_mm.is_finite() {
                b.min_sole_y_mm
            } else {
                0.0
            }
        });
        let sim_goal = sim_ref
            .filter(|s| rig.sim_idx < s.agents.tier0_count)
            .and_then(|s| s.life_sim.resident_for_agent(rig.sim_idx))
            .map(|r| r.goal);
        let ground_y_m = hint.map_or_else(
            || {
                sim_ref.map_or(0.0, |s| {
                    let gy = s
                        .scene
                        .terrain_height_at(
                            (tf.translation.x * 1_000.0) as i32,
                            (tf.translation.z * 1_000.0) as i32,
                            (tf.translation.y * 1_000.0) as i32,
                        )
                        .0 as f32
                        * 0.001;
                    if tf.translation.y > gy + 1.5 {
                        tf.translation.y
                    } else {
                        gy
                    }
                })
            },
            |h| h.ground_y_m,
        );
        let is_walking = rig.active_clip == 1;
        let (inferred_posture, inferred_tray) =
            posture_from_goal(sim_goal, is_walking, rig.sim_idx);
        let posture = hint.map_or(inferred_posture, |h| h.posture);
        let has_wide_robe = hint.map_or(rig.archetype <= 1, |h| h.has_wide_robe);
        let carrying_tray = hint.map_or(inferred_tray, |h| h.carrying_tray);
        let speed_mps = hint.map_or(if is_walking { 1.25 } else { 0.0 }, |h| h.speed_mps);

        state.pending.push(PendingRoot {
            input: CrowdActorInput {
                actor_id: 0,
                position: pos,
                prev_position: prev_pos,
                yaw_rad: extract_yaw_rad(tf.rotation),
                rig_scale,
                ground_y_m,
                sole_clearance_hint_mm: sole_hint,
                speed_mps,
                gait_phase_rad: (rig.seed_phase + rig.clip_time * 3.0) % std::f32::consts::TAU,
                posture,
                has_wide_robe,
                carrying_tray,
            },
            target: ResolvedEntityTarget {
                entity: ent,
                kind: ResolvedEntityKind::StandaloneHm08,
                index: rig.sim_idx,
                base_y: ground_y_m,
            },
            rig_seed: rig.seed_phase.to_bits(),
        });
    }

    // 5. Solve once for this set of actor positions.
    state.prepare_roots();
    let metrics = state.solver.solve_frame(
        &scene_cache.scene,
        &state.inputs_scratch,
        &mut state.resolutions_scratch,
    );

    // 6. Apply bounded finite visual Transform corrections & preserve SongBiomechV11State sole clearance.
    //    Wave-11 (`RC-2.3`): Apply visual displacement ONLY on genuine penetrations (`>= 2.5 mm`),
    //    swept CCD catches, significant horizontal pushes (`>= 12 mm`), or true floor sinks (`> 0.5 mm`
    //    below floor / sole `< 0.50 mm`), so `zeroclip_runtime` stops fighting 90% of clear crowd actors
    //    every frame with sub-millimeter flat-ground sole nudges!
    const ZEROCLIP_GENUINE_PEN_THRESHOLD_MM: f32 = 2.5;
    const ZEROCLIP_HORIZ_DEADZONE_MM: f32 = 12.0;
    let max_step = state.solver.config.max_root_step_m + 0.05;
    let mut rejected = 0_u32;
    let mut adjusted = 0_u32;
    let mut max_applied_mm = 0_f32;
    let mut contacts = Contacts::default();
    let player = sim_ref.map(|s| {
        Vec3::new(
            s.player.x_mm as f32,
            s.player.elevation_mm as f32,
            s.player.z_mm as f32,
        ) * 0.001
    });
    for ((target, input), res) in state
        .targets_scratch
        .iter()
        .zip(&state.inputs_scratch)
        .zip(&state.resolutions_scratch)
    {
        let raw_target_pos = Vec3::new(
            res.resolved_position.x,
            res.resolved_position.y.max(target.base_y),
            res.resolved_position.z,
        );
        let observed = Vec3::new(input.position.x, input.position.y, input.position.z);
        let raw_offset = raw_target_pos.distance(observed);
        // Check the final transform, including the base-height adjustment.
        let invalid = input.actor_id != res.actor_id
            || !res.resolved_position.is_finite()
            || !res.root_delta.is_finite()
            || res.root_delta.len() > max_step
            || !raw_offset.is_finite()
            || raw_offset > max_step;
        let horiz_delta_mm =
            (raw_target_pos.x - observed.x).hypot(raw_target_pos.z - observed.z) * 1_000.0;
        let vert_sink_mm = (target.base_y - observed.y) * 1_000.0;
        let sole_needs_lift =
            input.sole_clearance_hint_mm < CROWD_SOLE_MIN_CLEARANCE_MM || vert_sink_mm > 0.5;
        let has_genuine_penetration = res.before_penetration_mm
            >= ZEROCLIP_GENUINE_PEN_THRESHOLD_MM
            || res.ccd_tunnels_caught > 0
            || res.clamped_step
            || horiz_delta_mm >= ZEROCLIP_HORIZ_DEADZONE_MM;
        let target_pos = if invalid {
            raw_target_pos
        } else if has_genuine_penetration || sole_needs_lift {
            Vec3::new(
                if has_genuine_penetration {
                    raw_target_pos.x
                } else {
                    observed.x
                },
                if sole_needs_lift {
                    raw_target_pos.y
                } else {
                    observed.y
                },
                if has_genuine_penetration {
                    raw_target_pos.z
                } else {
                    observed.z
                },
            )
        } else {
            observed
        };
        let offset = target_pos.distance(observed);
        contacts.note(
            target,
            observed,
            target_pos,
            res.residual_penetration_mm,
            invalid,
            player,
        );
        if invalid {
            rejected += 1;
            continue;
        }
        let sample = RootSample {
            observed,
            projected: to_zc_vec3(target_pos),
            frame: metrics.frame_index,
        };
        state.prev_positions.insert(target.entity, sample);
        adjusted += u32::from(offset > 0.000_01);
        max_applied_mm = max_applied_mm.max(offset * 1_000.0);

        match target.kind {
            ResolvedEntityKind::RegionalCitizen => {
                if let Ok((_, _, mut tf, maybe_bio, _)) = regional_q.get_mut(target.entity) {
                    tf.translation = target_pos;
                    if let Some(mut bio) = maybe_bio {
                        sync_biomech_sole_guard(&mut bio, res.min_sole_clearance_mm);
                    }
                }
            }
            ResolvedEntityKind::NpcRoot { child_hm08 } => {
                if let Ok((_, _, mut tf, _, maybe_bio, _)) = npc_root_q.get_mut(target.entity) {
                    tf.translation = target_pos;
                    if let Some(mut bio) = maybe_bio {
                        sync_biomech_sole_guard(&mut bio, res.min_sole_clearance_mm);
                    }
                }
                if let Some(child_e) = child_hm08
                    && let Ok((_, _, _, _, Some(mut child_bio), _)) = hm08_q.get_mut(child_e)
                {
                    sync_biomech_sole_guard(&mut child_bio, res.min_sole_clearance_mm);
                }
            }
            ResolvedEntityKind::StandaloneHm08 => {
                if let Ok((_, _, mut tf, _, maybe_bio, _)) = hm08_q.get_mut(target.entity) {
                    tf.translation = target_pos;
                    if let Some(mut bio) = maybe_bio {
                        sync_biomech_sole_guard(&mut bio, res.min_sole_clearance_mm);
                    }
                }
            }
        }
    }

    state
        .prev_positions
        .retain(|_, sample| sample.frame == metrics.frame_index);

    // 7. Separate accepted transform changes from solver estimates.
    telemetry.adjusted_roots = adjusted;
    telemetry.rejected_roots = rejected;
    telemetry.contacts = contacts;
    telemetry.max_applied_mm = max_applied_mm;
    telemetry.frames_solved = telemetry.frames_solved.saturating_add(1);
    telemetry.active_region_id = active_region_id;
    telemetry.scene_triangles = scene_cache.scene.tri_count() as u32;
    telemetry.scene_obstacles = scene_cache.scene.obstacle_count() as u32;
    telemetry.scene_dining_sets = scene_cache.scene.dining_set_count() as u32;
    telemetry.total_crowd_actors = metrics.total_actors;
    telemetry.off_region_roots = outside;
    telemetry.high_priority_actors = metrics.high_priority_actors;
    telemetry.resolved_actors = metrics.resolved_actors;
    telemetry.deferred_idle_actors = metrics.deferred_idle_actors;
    telemetry.vertices_tested = metrics.vertices_tested;
    telemetry.bvh_hits = metrics.bvh_hits;
    telemetry.sdf_pushes = metrics.sdf_pushes;
    telemetry.ogc_cloth_lifts = metrics.ogc_cloth_lifts;
    telemetry.ccd_tunnels_caught = metrics.ccd_tunnels_caught;
    telemetry.clamped_steps = metrics.clamped_steps;
    telemetry.max_before_penetration_mm = metrics.max_before_penetration_mm;
    telemetry.max_residual_penetration_mm = metrics.max_residual_penetration_mm;
    telemetry.min_cloth_clearance_mm = metrics.min_cloth_clearance_mm;
    telemetry.min_sole_clearance_mm = metrics.min_sole_clearance_mm;
    telemetry.frame_budget_us = metrics.frame_budget_us;
    telemetry.last_frame_us = metrics.frame_time_us;
    telemetry.peak_frame_us = telemetry.peak_frame_us.max(metrics.frame_time_us);
    telemetry.within_500us_budget = metrics.within_500us_budget;
    telemetry.cumulative_bvh_hits = telemetry
        .cumulative_bvh_hits
        .saturating_add(u64::from(metrics.bvh_hits));
    telemetry.cumulative_sdf_pushes = telemetry
        .cumulative_sdf_pushes
        .saturating_add(u64::from(metrics.sdf_pushes));
    telemetry.cumulative_ogc_cloth_lifts = telemetry
        .cumulative_ogc_cloth_lifts
        .saturating_add(u64::from(metrics.ogc_cloth_lifts));
    telemetry.last_state_hash = metrics.state_hash;
}

#[inline]
fn sync_biomech_sole_guard(bio: &mut SongBiomechV11State, resolved_sole_mm: f32) {
    if !bio.min_sole_y_mm.is_finite() || bio.min_sole_y_mm < CROWD_SOLE_MIN_CLEARANCE_MM {
        bio.min_sole_y_mm = resolved_sole_mm.max(CROWD_SOLE_MIN_CLEARANCE_MM);
    }
}

// =============================================================================
// 3. Headless Bevy 0.20.1 ECS Integration & Anti-Tautology Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::ContentRegistry;
    use jianghu_sim::SimWorld;
    use jianghu_world::FurnAffordanceSDF;

    fn moving_region_actor() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(ZeroClipRuntimePlugin);
        app.insert_resource(crate::FrameSimDelta {
            seconds: 1.0 / 30.0,
            move_requested: false,
        });
        let entity = app
            .world_mut()
            .spawn((
                Wave1RegionalCitizenVis {
                    citizen_idx: 7,
                    archetype: 0,
                    base_y: 0.0,
                    last_x: 1.0,
                    last_z: 2.0,
                    anim_bound: true,
                    last_walking: true,
                },
                Transform::from_xyz(1.0, 0.0, 2.0),
            ))
            .id();
        (app, entity)
    }

    fn move_visual(app: &mut App, entity: Entity, x: f32) {
        // The Update projection has already advanced both of these before PostUpdate.
        app.world_mut()
            .get_mut::<Wave1RegionalCitizenVis>(entity)
            .unwrap()
            .last_x = x;
        app.world_mut()
            .get_mut::<Transform>(entity)
            .unwrap()
            .translation = Vec3::new(x, 0.0, 2.0);
    }

    #[test]
    fn qinghe_storefront_projections_report_penetration_after_the_shared_limit() {
        let (mut app, entity) = moving_region_actor();
        let mut builder = CrowdZeroClipScene::builder();
        builder.add_box_aabb(
            "jamb",
            ZeroClipVec3::new(1.0, -0.3, 1.),
            ZeroClipVec3::new(1.57, 2.20, 3.),
            false,
        );
        app.insert_resource(ZeroClipSceneCache::from_custom_scene(builder.build()));
        let mut clamped = 0;
        let mut swept = 0;
        let mut contact = false;
        for j in 0..=17 {
            let x = 0.71 + 0.024 * j as f32;
            move_visual(&mut app, entity, x);
            app.update();
            let stats = app.world().resource::<ZeroClipRuntimeTelemetry>();
            let offset =
                app.world().get::<Transform>(entity).unwrap().translation - Vec3::new(x, 0., 2.);
            assert!(offset.xz().length() <= 0.220_01, "step {j}, {offset:?}");
            assert_eq!(stats.rejected_roots, 0);
            clamped += stats.clamped_steps;
            swept += stats.ccd_tunnels_caught;
            contact |= stats.max_residual_penetration_mm > 0. && !stats.contacts.empty();
        }
        assert!(
            clamped > 0 && swept > 0 && contact,
            "clamped {clamped}, swept {swept}, trouble {contact}"
        );
        // A real floor mismatch must still be rejected. Losing the
        // visual correction should not leave a stale starting point.
        move_visual(&mut app, entity, -5.);
        app.world_mut()
            .get_mut::<Wave1RegionalCitizenVis>(entity)
            .unwrap()
            .base_y = 0.6;
        app.update();
        let stats = app.world().resource::<ZeroClipRuntimeTelemetry>();
        assert_eq!(stats.rejected_roots, 1);
        assert!(!stats.contacts.empty());
        assert_eq!(
            app.world().get::<Transform>(entity).unwrap().translation.y,
            0.
        );
        assert!(
            app.world()
                .resource::<ZeroClipSolverState>()
                .prev_positions
                .is_empty()
        );
        app.world_mut()
            .get_mut::<Wave1RegionalCitizenVis>(entity)
            .unwrap()
            .base_y = 0.;
        app.update();
        assert!(
            app.world()
                .resource::<ZeroClipRuntimeTelemetry>()
                .contacts
                .empty()
        );
    }

    #[test]
    fn no_second_crowd_correction_during_a_readback() {
        let (mut app, entity) = moving_region_actor();
        app.update();
        let position = app.world().get::<Transform>(entity).unwrap().translation;
        let hash = app
            .world()
            .resource::<ZeroClipRuntimeTelemetry>()
            .last_state_hash;
        for dt in [0.0, 0.0, f32::NAN, -0.01] {
            app.world_mut()
                .resource_mut::<crate::FrameSimDelta>()
                .seconds = dt;
            app.update();
            let report = app.world().resource::<ZeroClipRuntimeTelemetry>();
            assert_eq!(report.frames_solved, 1);
            assert_eq!(report.last_state_hash, hash);
            assert_eq!(
                app.world().get::<Transform>(entity).unwrap().translation,
                position
            );
        }
    }

    #[test]
    fn gait_uses_unadjusted_positions_and_forgets_warps_and_departures() {
        let (mut app, entity) = moving_region_actor();
        app.update();
        let prior = app.world().get::<Transform>(entity).unwrap().translation;
        move_visual(&mut app, entity, 1.075);
        app.update();
        let state = app.world().resource::<ZeroClipSolverState>();
        let input = &state.inputs_scratch[0];
        assert!((input.speed_mps - 2.25).abs() < 1e-4);
        assert_eq!(input.prev_position.y, prior.y);
        move_visual(&mut app, entity, 1.075);
        app.update();
        let state = app.world().resource::<ZeroClipSolverState>();
        assert_eq!(state.inputs_scratch[0].speed_mps, 0.0);
        move_visual(&mut app, entity, 42.0);
        app.update();
        let state = app.world().resource::<ZeroClipSolverState>();
        let input = &state.inputs_scratch[0];
        assert_eq!(input.prev_position.x, 42.0);
        assert_eq!(input.speed_mps, 0.0);
        assert_eq!(state.prev_positions.len(), 1);
        let _ = app.world_mut().despawn(entity);
        app.update();
        assert!(
            app.world()
                .resource::<ZeroClipSolverState>()
                .prev_positions
                .is_empty()
        );
    }

    #[test]
    fn an_offset_child_rig_is_never_a_world_root() {
        let (mut app, parent) = moving_region_actor();
        let local = Vec3::new(0.03, -0.012, -0.15);
        let child = app
            .world_mut()
            .spawn((
                ChildOf(parent),
                Hm08NpcRig {
                    sim_idx: 1,
                    archetype: 1,
                    mood: 0,
                    active_clip: 1,
                    clip_time: 0.25,
                    seed_phase: 0.4,
                },
                Transform::from_translation(local),
            ))
            .id();
        app.update();
        let report = app.world().resource::<ZeroClipRuntimeTelemetry>();
        assert_eq!(report.total_crowd_actors, 1);
        assert_eq!(report.rejected_roots, 0);
        assert_eq!(
            app.world().get::<Transform>(child).unwrap().translation,
            local
        );
    }

    #[test]
    fn qinghe_crowd_scene_refreshes_on_break_and_restore_only() {
        let mut town = SettlementScene::build_qinghe(&mut jianghu_core::RngService::new(42));
        let slot = town
            .props
            .iter()
            .position(|p| (p.x_mm, p.z_mm) == (2405, 5390))
            .unwrap();
        let region = WorldRegionId::QingheTown;
        let mut cache = ZeroClipSceneCache::from_settlement_scene(region, &town);
        let n = cache.scene.obstacle_count();
        for (broken, builds) in [(false, 1), (true, 2), (true, 2), (false, 3), (false, 3)] {
            town.props[slot].is_destroyed = broken;
            cache.ensure_synced(region, &town);
            assert_eq!(cache.build_count, builds);
            assert_eq!(cache.scene.obstacle_count() + usize::from(broken), n);
        }
        let mut custom = ZeroClipSceneCache::from_custom_scene(CrowdZeroClipScene::empty());
        custom.ensure_synced(region, &town);
        assert_eq!(custom.scene.obstacle_count(), 0);
        assert_eq!(custom.build_count, 1);
    }

    fn build_qinghe_test_app() -> App {
        let mut app = App::new();
        let content = ContentRegistry::load_or_empty(std::path::Path::new(".."));
        let sim = SimWorld::new(42, 400, 64, &content);
        app.insert_resource(SimRes(sim));
        app.add_plugins(ZeroClipRuntimePlugin);
        app
    }

    #[test]
    fn travel_leaves_the_distant_street_out_of_the_lake_solve() {
        use crate::world_render::RegionEntityScope;
        use jianghu_world::linan;
        let mut app = build_qinghe_test_app();
        let shore = Vec3::new(
            linan::X as f32 * 0.001,
            linan::SHORE_Y as f32 * 0.001,
            linan::Z as f32 * 0.001 + 12.,
        );
        let street = Vec3::new(1.25, 0., 6.);
        let npc = app
            .world_mut()
            .spawn((
                NpcRoot {
                    idx: 1,
                    is_wildling: false,
                    base_scale: 1.,
                },
                Transform::from_translation(street),
            ))
            .id();
        let actor = |i| Wave1RegionalCitizenVis {
            citizen_idx: i,
            archetype: 0,
            base_y: shore.y,
            last_x: shore.x,
            last_z: shore.z,
            anim_bound: true,
            last_walking: false,
        };
        let citizen = app
            .world_mut()
            .spawn((
                actor(1),
                RegionEntityScope(WorldRegionId::LinanWestLake),
                Transform::from_translation(shore),
            ))
            .id();
        // A resident of a cached region need not have received an initial
        // world transform when its neighbours are first displayed.
        let pending = app
            .world_mut()
            .spawn((
                actor(2),
                RegionEntityScope(WorldRegionId::DunhuangMogao),
                Transform::from_translation(street),
            ))
            .id();
        let guest = app
            .world_mut()
            .spawn((
                Hm08NpcRig {
                    sim_idx: usize::MAX,
                    archetype: 2,
                    mood: 0,
                    active_clip: 0,
                    clip_time: 0.,
                    seed_phase: 0.,
                },
                Transform::from_translation(shore + Vec3::X * 2.),
            ))
            .id();
        let check = |app: &mut App, here: &[Entity], away: &[Entity]| {
            let snap = |app: &App| {
                away.iter()
                    .map(|&id| *app.world().get::<Transform>(id).unwrap())
                    .collect::<Vec<_>>()
            };
            let untouched = snap(app);
            let before = app.world().resource::<SimRes>().0.state_hash();
            app.update();
            let world = app.world();
            let report = world.resource::<ZeroClipRuntimeTelemetry>();
            assert_eq!(report.total_crowd_actors as usize, here.len());
            assert_eq!(report.off_region_roots as usize, away.len());
            assert_eq!(snap(app), untouched);
            let solver = world.resource::<ZeroClipSolverState>();
            for e in here {
                assert!(solver.targets_scratch.iter().any(|a| a.entity == *e));
            }
            for e in away {
                assert!(!solver.prev_positions.contains_key(e));
            }
            assert_eq!(before, world.resource::<SimRes>().0.state_hash());
        };
        let travel = |app: &mut App, region: WorldRegionId| {
            let mut sim = app.world_mut().resource_mut::<SimRes>();
            sim.0.step(jianghu_sim::PlayerIntent {
                travel_region: Some(region as u8),
                ..default()
            });
            assert_eq!(sim.0.active_region, region);
        };
        check(&mut app, &[npc], &[pending, citizen, guest]);
        travel(&mut app, WorldRegionId::LinanWestLake);
        check(&mut app, &[citizen, guest], &[pending, npc]);
        travel(&mut app, WorldRegionId::QingheTown);
        check(&mut app, &[npc], &[pending, citizen, guest]);
    }

    #[test]
    fn m109_bevy_ecs_live_crowd_walking_and_dining_resolves_zero_clip_and_preserves_sim_hash() {
        let mut app = build_qinghe_test_app();

        // Snapshot headless SimWorld StateHash BEFORE running client visual ZeroClip pass
        let sim_hash_before = app.world().resource::<SimRes>().0.state_hash();

        // Pre-warm cache from Qinghe so we can place crowd entities right into real Qinghe furniture
        let (ds_origin, ds_yaw, ds_tablecloth_ext) = {
            let sim = &app.world().resource::<SimRes>().0;
            let cache = ZeroClipSceneCache::from_settlement_scene(sim.active_region, &sim.scene);
            assert!(
                cache.scene.tri_count() > 500 && cache.scene.dining_set_count() > 0,
                "Qinghe ZeroClipSceneCache must populate real TriangleBvh & dining sets"
            );
            let ds = &cache.scene.dining_sets[0];
            (ds.origin, ds.yaw_rad, ds.furn.tablecloth_half_extent)
        };

        // 1. Seated/Reaching diner (`Wave1RegionalCitizenVis` + `SongBiomechV11State`) clipping table edge
        let (sy, cy) = ds_yaw.sin_cos();
        let diner_dist = ds_tablecloth_ext + 0.27;
        let diner_pos = Vec3::new(
            ds_origin.x + diner_dist * sy,
            ds_origin.y,
            ds_origin.z + diner_dist * cy,
        );
        let diner_e = app
            .world_mut()
            .spawn((
                Wave1RegionalCitizenVis {
                    citizen_idx: 0,
                    archetype: 0,
                    base_y: ds_origin.y,
                    last_x: diner_pos.x,
                    last_z: diner_pos.z,
                    anim_bound: true,
                    last_walking: false,
                },
                Transform::from_translation(diner_pos)
                    .with_rotation(Quat::from_rotation_y(ds_yaw + std::f32::consts::PI)),
                SongBiomechV11State::for_archetype(0, 0.0),
                ZeroClipCrowdActorHint {
                    posture: CrowdActorPosture::ReachingTable,
                    has_wide_robe: true,
                    carrying_tray: false,
                    ground_y_m: ds_origin.y,
                    speed_mps: 0.0,
                },
            ))
            .id();

        // 2. Walking Tier-0 `NpcRoot` with child `Hm08NpcRig` + `SongBiomechV11State` clipping table side
        let side_dist = ds_tablecloth_ext + 0.16;
        let walker_pos = Vec3::new(
            ds_origin.x + side_dist * cy,
            ds_origin.y - 0.004, // deliberate -4 mm floor sink to verify sole floor guard!
            ds_origin.z - side_dist * sy,
        );
        let mut walker_bio = SongBiomechV11State::for_archetype(1, 0.4);
        walker_bio.min_sole_y_mm = -1.5; // deliberate sole sink to verify >= +0.50 mm restoration!
        let npc_root_e = app
            .world_mut()
            .spawn((
                NpcRoot {
                    idx: 1,
                    is_wildling: false,
                    base_scale: 1.0,
                },
                Transform::from_translation(walker_pos)
                    .with_rotation(Quat::from_rotation_y(ds_yaw)),
                ZeroClipCrowdActorHint {
                    posture: CrowdActorPosture::Walking,
                    has_wide_robe: true,
                    carrying_tray: true,
                    ground_y_m: ds_origin.y,
                    speed_mps: 1.35,
                },
            ))
            .id();
        let child_hm08_e = app
            .world_mut()
            .spawn((
                ChildOf(npc_root_e),
                Hm08NpcRig {
                    sim_idx: 1,
                    archetype: 1,
                    mood: 0,
                    active_clip: 1,
                    clip_time: 0.25,
                    seed_phase: 0.4,
                },
                Transform::IDENTITY,
                walker_bio,
            ))
            .id();

        // 3. Standalone `Hm08NpcRig` carrying a lacquer dining tray clipping the Qinghe counter
        let standalone_pos = Vec3::new(18.6, 0.0, 5.90);
        let standalone_e = app
            .world_mut()
            .spawn((
                Hm08NpcRig {
                    sim_idx: usize::MAX,
                    archetype: 2,
                    mood: 1,
                    active_clip: 1,
                    clip_time: 0.5,
                    seed_phase: 1.1,
                },
                Transform::from_translation(standalone_pos)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                SongBiomechV11State::for_archetype(2, 1.1),
                ZeroClipCrowdActorHint {
                    posture: CrowdActorPosture::CarryingTray,
                    has_wide_robe: true,
                    carrying_tray: true,
                    ground_y_m: 0.0,
                    speed_mps: 1.2,
                },
            ))
            .id();

        // Step headless Bevy App -> executes `sync_live_crowd_zeroclip` in `PostUpdate`
        app.update();

        // 1. Verify ZERO feedback into headless jianghu_sim StateHash!
        let sim_hash_after = app.world().resource::<SimRes>().0.state_hash();
        assert_eq!(
            sim_hash_before, sim_hash_after,
            "ZeroClipRuntimePlugin MUST be strictly one-way with ZERO SimWorld StateHash mutation"
        );

        // 2. Verify telemetry counters & zero residual clipping
        let tel = app.world().resource::<ZeroClipRuntimeTelemetry>().clone();
        assert_eq!(tel.frames_solved, 1);
        assert_eq!(tel.total_crowd_actors, 3);
        assert_eq!(tel.resolved_actors, 3);
        assert!(tel.scene_triangles > 500);
        assert!(tel.vertices_tested >= 54);
        assert!(
            tel.bvh_hits > 0,
            "Expected live BVH hits > 0, got {}",
            tel.bvh_hits
        );
        assert!(
            tel.sdf_pushes > 0,
            "Expected live SDF pushes > 0, got {}",
            tel.sdf_pushes
        );
        assert!(
            tel.ogc_cloth_lifts > 0,
            "Expected live OGC cloth lifts > 0, got {}",
            tel.ogc_cloth_lifts
        );
        assert!(
            tel.max_before_penetration_mm > 15.0,
            "Expected real pre-solve penetration > 15 mm, got {:.2} mm",
            tel.max_before_penetration_mm
        );
        assert!(
            tel.max_residual_penetration_mm <= 0.001,
            "Residual penetration MUST be 0.000 mm, got {:.4} mm",
            tel.max_residual_penetration_mm
        );
        assert!(
            tel.min_cloth_clearance_mm >= CROWD_CLOTH_MIN_CLEARANCE_MM,
            "Cloth clearance must be >= +3.0 mm, got {:.2} mm",
            tel.min_cloth_clearance_mm
        );
        assert!(
            tel.min_sole_clearance_mm >= CROWD_SOLE_MIN_CLEARANCE_MM,
            "Sole clearance must be >= +0.50 mm, got {:.2} mm",
            tel.min_sole_clearance_mm
        );

        // 3. Verify finite bounded transforms & restored SongBiomechV11State sole clearance
        for e in [diner_e, npc_root_e, standalone_e] {
            let tf = app.world().entity(e).get::<Transform>().unwrap();
            assert!(
                tf.translation.is_finite() && tf.rotation.is_normalized(),
                "Entity transform must remain strictly finite"
            );
        }
        let child_bio = app
            .world()
            .entity(child_hm08_e)
            .get::<SongBiomechV11State>()
            .unwrap();
        assert!(
            child_bio.min_sole_y_mm >= CROWD_SOLE_MIN_CLEARANCE_MM,
            "Child Hm08NpcRig sole clearance must be preserved >= +0.50 mm, got {:.2} mm",
            child_bio.min_sole_y_mm
        );
        // Child Hm08NpcRig local transform must remain untouched (no double-application!)
        let child_tf = app.world().entity(child_hm08_e).get::<Transform>().unwrap();
        assert_eq!(child_tf.translation, Vec3::ZERO);

        // 4. Verify Chinese UI telemetry string (zero '%' completion claims, zero em-dash tofu)
        let zh = tel.format_zeroclip_telemetry_zh();
        assert!(zh.contains("零穿物理60Hz"));
        assert!(zh.contains("OGC提摆"));
        assert!(
            !zh.contains('%'),
            "Telemetry must not contain hardcoded '%' claims: {zh}"
        );
        assert!(
            !zh.contains('\u{2014}'),
            "Telemetry must not contain em-dash tofu: {zh}"
        );
    }

    #[test]
    fn m109_bevy_ecs_neg_ctrl_catches_3capsule_blindspot_and_resolves_to_zero() {
        let furn = FurnAffordanceSDF::northern_song_dining_set();
        let mut builder = CrowdZeroClipScene::builder();
        builder.add_dining_set_world(ZeroClipVec3::ZERO, 0.0, 0.16, furn);
        let scene = builder.build();

        // Confirm coarse 3-capsule proxy misses this seated reaching pose (0 collisions)
        let probe_input = CrowdActorInput {
            actor_id: 1,
            position: ZeroClipVec3::new(0.0, 0.0, 0.74),
            prev_position: ZeroClipVec3::new(0.0, 0.0, 0.74),
            yaw_rad: std::f32::consts::PI,
            rig_scale: 1.0,
            ground_y_m: 0.0,
            sole_clearance_hint_mm: 0.55,
            speed_mps: 0.0,
            gait_phase_rad: 0.0,
            posture: CrowdActorPosture::ReachingTable,
            has_wide_robe: true,
            carrying_tray: false,
        };
        let proxy_audit = probe_input
            .build_legacy_three_capsule_proxy()
            .audit_against(&scene.obstacles);
        assert!(
            proxy_audit.claims_pass && proxy_audit.capsule_collisions == 0,
            "Negative control precondition: 3-capsule proxy MUST report 0 collisions"
        );

        let mut app = App::new();
        app.add_plugins(ZeroClipRuntimePlugin);
        app.insert_resource(ZeroClipSceneCache::from_custom_scene(scene));

        let diner_e = app
            .world_mut()
            .spawn((
                Hm08NpcRig {
                    sim_idx: usize::MAX,
                    archetype: 1,
                    mood: 0,
                    active_clip: 0,
                    clip_time: 0.0,
                    seed_phase: 0.0,
                },
                Transform::from_xyz(0.0, 0.0, 0.74)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                SongBiomechV11State::for_archetype(1, 0.0),
                ZeroClipCrowdActorHint {
                    posture: CrowdActorPosture::ReachingTable,
                    has_wide_robe: true,
                    carrying_tray: false,
                    ground_y_m: 0.0,
                    speed_mps: 0.0,
                },
            ))
            .id();

        app.update();

        let tel = app.world().resource::<ZeroClipRuntimeTelemetry>().clone();
        assert!(
            tel.max_before_penetration_mm > 20.0 && tel.bvh_hits > 0 && tel.ogc_cloth_lifts > 0,
            "ECS runtime MUST catch real dining penetration missed by 3-capsule proxy (tel={tel:?})"
        );
        assert!(tel.max_residual_penetration_mm <= 0.001);
        assert!(tel.min_cloth_clearance_mm >= CROWD_CLOTH_MIN_CLEARANCE_MM);
        assert!(tel.min_sole_clearance_mm >= CROWD_SOLE_MIN_CLEARANCE_MM);
        let tf = app.world().entity(diner_e).get::<Transform>().unwrap();
        assert!(
            tf.translation.z > 0.74 && tf.translation.z < 0.96,
            "Seated diner must slide smoothly clear of table edge without teleporting: {:?}",
            tf.translation
        );
    }

    #[test]
    fn m109_bevy_ecs_56_actor_crowd_60hz_budget_and_finite_guards() {
        let mut app = build_qinghe_test_app();
        let (ds_list, open_spots): (Vec<(ZeroClipVec3, f32, f32)>, Vec<Vec3>) = {
            let sim = &app.world().resource::<SimRes>().0;
            let cache = ZeroClipSceneCache::from_settlement_scene(sim.active_region, &sim.scene);
            let ds = cache
                .scene
                .dining_sets
                .iter()
                .map(|d| (d.origin, d.yaw_rad, d.furn.tablecloth_half_extent))
                .collect();
            let mut spots = Vec::with_capacity(16);
            for k in 0..64usize {
                let x = -36.0 + (k as f32) * 2.4;
                let z = 86.0 + ((k % 4) as f32) * 3.5;
                if !cache
                    .scene
                    .has_nearby_obstacles(ZeroClipVec3::new(x, 0.0, z), 1.0)
                {
                    spots.push(Vec3::new(x, 0.0, z));
                    if spots.len() == 16 {
                        break;
                    }
                }
            }
            (ds, spots)
        };

        // Spawn 56 live crowd actors: 16 seated diners + 24 walking citizens + 16 open-plaza idle
        for i in 0..56usize {
            if i < 16 {
                let (orig, yaw, cloth_ext) = ds_list[i % ds_list.len()];
                let (sy, cy) = yaw.sin_cos();
                let dist = cloth_ext + 0.27;
                let p = Vec3::new(orig.x + dist * sy, orig.y, orig.z + dist * cy);
                app.world_mut().spawn((
                    Wave1RegionalCitizenVis {
                        citizen_idx: i,
                        archetype: i % 4,
                        base_y: orig.y,
                        last_x: p.x,
                        last_z: p.z,
                        anim_bound: true,
                        last_walking: false,
                    },
                    Transform::from_translation(p)
                        .with_rotation(Quat::from_rotation_y(yaw + std::f32::consts::PI)),
                    SongBiomechV11State::for_archetype((i % 5) as u8, i as f32 * 0.3),
                    ZeroClipCrowdActorHint {
                        posture: CrowdActorPosture::SeatedDining,
                        has_wide_robe: true,
                        carrying_tray: false,
                        ground_y_m: orig.y,
                        speed_mps: 0.0,
                    },
                ));
            } else if i < 40 {
                let x = -9.5 + (i - 16) as f32 * 1.15;
                let z = 7.35 + ((i % 3) as f32 - 1.0) * 0.45;
                app.world_mut().spawn((
                    NpcRoot {
                        idx: i,
                        is_wildling: false,
                        base_scale: 1.0,
                    },
                    Transform::from_xyz(x, 0.0, z),
                    SongBiomechV11State::for_archetype((i % 5) as u8, i as f32 * 0.2),
                    ZeroClipCrowdActorHint {
                        posture: CrowdActorPosture::Walking,
                        has_wide_robe: i % 2 == 0,
                        carrying_tray: i % 4 == 0,
                        ground_y_m: 0.0,
                        speed_mps: 1.3,
                    },
                ));
            } else {
                let p = open_spots[(i - 40) % open_spots.len()];
                app.world_mut().spawn((
                    Hm08NpcRig {
                        sim_idx: usize::MAX,
                        archetype: (i % 5) as u8,
                        mood: 0,
                        active_clip: 0,
                        clip_time: 0.0,
                        seed_phase: i as f32 * 0.5,
                    },
                    Transform::from_translation(p),
                    SongBiomechV11State::for_archetype((i % 5) as u8, i as f32 * 0.5),
                ));
            }
        }

        // Frame 1 builds Qinghe cache & resolves initial intersections; frames 2..6 verify steady 60 Hz!
        for _ in 0..6 {
            app.update();
        }

        let tel = app.world().resource::<ZeroClipRuntimeTelemetry>().clone();
        assert_eq!(tel.frames_solved, 6);
        assert_eq!(tel.total_crowd_actors, 56);
        assert!(tel.high_priority_actors >= 40);
        assert!(tel.resolved_actors >= tel.high_priority_actors);
        assert!(tel.max_residual_penetration_mm <= 0.001);
        assert!(tel.min_cloth_clearance_mm >= CROWD_CLOTH_MIN_CLEARANCE_MM);
        assert!(tel.min_sole_clearance_mm >= CROWD_SOLE_MIN_CLEARANCE_MM);
        assert!(tel.cumulative_bvh_hits > 0 && tel.cumulative_ogc_cloth_lifts > 0);
        eprintln!(
            "[M109 Bevy ECS 56-Actor Qinghe] {} | peak_us={} | cum_bvh={} cum_sdf={} cum_ogc={}",
            tel.format_zeroclip_telemetry_zh(),
            tel.peak_frame_us,
            tel.cumulative_bvh_hits,
            tel.cumulative_sdf_pushes,
            tel.cumulative_ogc_cloth_lifts,
        );
        let cap_us = if cfg!(debug_assertions) {
            5_000
        } else {
            CROWD_ZEROCLIP_BUDGET_US
        };
        assert!(
            tel.last_frame_us <= cap_us,
            "Steady-state 56-actor ECS frame exceeded budget: {} us (cap {} us)",
            tel.last_frame_us,
            cap_us
        );
    }

    #[test]
    fn w11_zeroclip_does_not_displace_clear_open_street_crowd_actors() {
        let mut app = App::new();
        app.add_plugins(ZeroClipRuntimePlugin);
        app.insert_resource(ZeroClipSceneCache::from_custom_scene(
            CrowdZeroClipScene::empty(),
        ));
        let mut ents = Vec::new();
        for i in 0..24usize {
            let p = Vec3::new(i as f32 * 2.0, 0.0, 4.0);
            let e = app
                .world_mut()
                .spawn((
                    Wave1RegionalCitizenVis {
                        citizen_idx: i,
                        archetype: i % 4,
                        base_y: 0.0,
                        last_x: p.x,
                        last_z: p.z,
                        anim_bound: true,
                        last_walking: true,
                    },
                    Transform::from_translation(p),
                    SongBiomechV11State::for_archetype(0, 0.0),
                ))
                .id();
            ents.push((e, p));
        }
        app.update();
        let tel = app.world().resource::<ZeroClipRuntimeTelemetry>();
        assert_eq!(tel.total_crowd_actors, 24);
        assert_eq!(
            tel.adjusted_roots, 0,
            "clear open-street actors on valid ground must receive 0 spurious ZeroClip adjustments"
        );
        for (e, p) in ents {
            assert_eq!(app.world().get::<Transform>(e).unwrap().translation, p);
        }
    }

    #[test]
    fn w12_zeroclip_skips_far_highway_actors_without_inflating_off_region_roots() {
        let mut app = build_qinghe_test_app();
        // Move hero out onto the Horizon Odyssey highway (~950 m away) while staying in QingheTown
        {
            let mut sim = app.world_mut().resource_mut::<SimRes>();
            sim.0.player.x_mm = -140_000;
            sim.0.player.z_mm = 950_000;
            sim.0.player.elevation_mm = 5_000;
        }
        // Far town-square actor (> 140 m away) must be skipped cleanly without inflating off_region_roots
        let far_pos = Vec3::new(0.0, 0.0, 0.0);
        let far_npc = app
            .world_mut()
            .spawn((
                NpcRoot {
                    idx: 1,
                    is_wildling: false,
                    base_scale: 1.0,
                },
                Transform::from_translation(far_pos),
            ))
            .id();
        // Nearby highway actor (within 140 m) must still be evaluated normally
        let near_pos = Vec3::new(-135.0, 5.0, 945.0);
        let near_npc = app
            .world_mut()
            .spawn((
                NpcRoot {
                    idx: 2,
                    is_wildling: false,
                    base_scale: 1.0,
                },
                Transform::from_translation(near_pos),
            ))
            .id();

        app.update();
        let tel = app.world().resource::<ZeroClipRuntimeTelemetry>();
        assert_eq!(
            tel.total_crowd_actors, 1,
            "only the nearby actor within 140 m should enter the ZeroClip solver"
        );
        assert_eq!(
            tel.off_region_roots, 0,
            "same-region far-culled actors must not inflate off_region_roots"
        );
        assert_eq!(
            app.world().get::<Transform>(far_npc).unwrap().translation,
            far_pos
        );
        let solver = app.world().resource::<ZeroClipSolverState>();
        assert!(solver.targets_scratch.iter().any(|t| t.entity == near_npc));
        assert!(!solver.targets_scratch.iter().any(|t| t.entity == far_npc));
    }
}
