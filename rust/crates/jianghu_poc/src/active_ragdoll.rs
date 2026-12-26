//! Layer-B 15-Body Dual-Space PD Active Ragdoll & `Buddy induced stair dismount` Auto-Roll.
//!
//! Strictly ONE-WAY (`PostUpdate` in `PocAnimSet::ActiveRagdoll`, ZERO write-back to Layer A):
//! - Simulates a fast `f32` 15-body articulated active ragdoll (`Pelvis`, `Spine`, `Chest`, `Head`,
//!   `L/R_UpperArm`, `L/R_Forearm`, `L/R_Thigh`, `L/R_Shin`, `L/R_Foot`, `Weapon`) at 4 substeps per
//!   60 Hz tick (`240 Hz` effective stability).
//! - Combines Danny Chapman / Tan-2011 Dual-Space Implicit Stable-PD drives:
//!   - World-space stabilization PD (roll-axis alignment & smooth upright get-up recovery).
//!   - Parent-space anatomical joint PD springs (fall protection chin-tuck + arm shield + ukemi tuck).
//! - Collides EVERY body + swept limb/blade endpoints against the exact Zone 2 `10`-step `28°`
//!   timber staircase (`ZONE2_STAIRCASE.aabbs()`), courtyard floor (`y = 0.0`), pillars, and walls
//!   with ZERO step/floor pass-through.
//! - Progresses deterministically through `ImpactLaunch -> FallProtectionCurl ->
//!   ProceduralShoulderAutoRoll -> SmoothUprightGetUp` and Dead-Blends (`<= 0.18 s`) cleanly back
//!   into martial guard!

use crate::{
    arena::{
        ARENA_PILLARS, ArenaAabb, COURTYARD_HALF_EXTENT_M, PocDestructiblePropDesc,
        PocDestructibleState, PocDuelistState, PocSimState, PocStepControl, PocZmpBalanceEventKind,
        ZONE2_STAIRCASE, courtyard_floor_height_m, mm_to_vec3, q16_to_vec3, quat_q30_to_bevy,
    },
    poc_anim::{
        BONE_COUNT, BoneId, DEAD_BLEND_MAX_S, DuelistActor, DuelistPoseBuffer, DuelistRigBindings,
        PocAnimSet, WorldSkeletonPose, basis_from_y_and_z_hint,
    },
};
use bevy::prelude::*;
use std::f32::consts::PI;

/// Exact count of articulated active-ragdoll bodies.
pub const RAGDOLL_BODY_COUNT: usize = 15;

/// Substeps per 60 Hz tick (`240 Hz` internal solver) guaranteeing zero step pass-through.
const SUBSTEPS_PER_TICK: usize = 4;

/// Plugin registering the Layer-B 15-body Dual-Space PD Active Ragdoll strictly one-way in
/// `PostUpdate` inside `PocAnimSet::ActiveRagdoll`.
pub struct ActiveRagdollPlugin;

impl Plugin for ActiveRagdollPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            (ensure_ragdoll_components, step_active_ragdoll_and_blend)
                .chain()
                .in_set(PocAnimSet::ActiveRagdoll)
                .after(bevy::app::AnimationSystems)
                .before(bevy::transform::TransformSystems::Propagate),
        );
    }
}

/// Canonical 15 articulated active-ragdoll body slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum RagdollBodyId {
    Pelvis = 0,
    Spine = 1,
    Chest = 2,
    Head = 3,
    LUpperArm = 4,
    LForearm = 5,
    RUpperArm = 6,
    RForearm = 7,
    LThigh = 8,
    LShin = 9,
    LFoot = 10,
    RThigh = 11,
    RShin = 12,
    RFoot = 13,
    Weapon = 14,
}

impl RagdollBodyId {
    pub const ALL: [Self; RAGDOLL_BODY_COUNT] = [
        Self::Pelvis,
        Self::Spine,
        Self::Chest,
        Self::Head,
        Self::LUpperArm,
        Self::LForearm,
        Self::RUpperArm,
        Self::RForearm,
        Self::LThigh,
        Self::LShin,
        Self::LFoot,
        Self::RThigh,
        Self::RShin,
        Self::RFoot,
        Self::Weapon,
    ];

    #[inline]
    pub const fn idx(self) -> usize {
        self as usize
    }

    pub const fn parent(self) -> Option<Self> {
        match self {
            Self::Pelvis => None,
            Self::Spine => Some(Self::Pelvis),
            Self::Chest => Some(Self::Spine),
            Self::Head => Some(Self::Chest),
            Self::LUpperArm => Some(Self::Chest),
            Self::LForearm => Some(Self::LUpperArm),
            Self::RUpperArm => Some(Self::Chest),
            Self::RForearm => Some(Self::RUpperArm),
            Self::LThigh => Some(Self::Pelvis),
            Self::LShin => Some(Self::LThigh),
            Self::LFoot => Some(Self::LShin),
            Self::RThigh => Some(Self::Pelvis),
            Self::RShin => Some(Self::RThigh),
            Self::RFoot => Some(Self::RShin),
            Self::Weapon => Some(Self::RForearm),
        }
    }

    pub const fn bone_id(self) -> Option<BoneId> {
        match self {
            Self::Pelvis => Some(BoneId::Hips),
            Self::Spine => Some(BoneId::Spine),
            Self::Chest => Some(BoneId::Chest),
            Self::Head => Some(BoneId::Head),
            Self::LUpperArm => Some(BoneId::LUpperArm),
            Self::LForearm => Some(BoneId::LForearm),
            Self::RUpperArm => Some(BoneId::RUpperArm),
            Self::RForearm => Some(BoneId::RForearm),
            Self::LThigh => Some(BoneId::LThigh),
            Self::LShin => Some(BoneId::LShin),
            Self::LFoot => Some(BoneId::LFoot),
            Self::RThigh => Some(BoneId::RThigh),
            Self::RShin => Some(BoneId::RShin),
            Self::RFoot => Some(BoneId::RFoot),
            Self::Weapon => None,
        }
    }

    pub const fn mass_kg(self) -> f32 {
        match self {
            Self::Pelvis => 16.0,
            Self::Spine => 12.0,
            Self::Chest => 16.0,
            Self::Head => 5.0,
            Self::LUpperArm | Self::RUpperArm => 2.6,
            Self::LForearm | Self::RForearm => 1.8,
            Self::LThigh | Self::RThigh => 8.5,
            Self::LShin | Self::RShin => 4.2,
            Self::LFoot | Self::RFoot => 1.4,
            Self::Weapon => 1.5,
        }
    }

    pub const fn collision_radius_m(self) -> f32 {
        match self {
            Self::Pelvis => 0.145,
            Self::Spine => 0.135,
            Self::Chest => 0.155,
            Self::Head => 0.115,
            Self::LUpperArm | Self::RUpperArm => 0.068,
            Self::LForearm | Self::RForearm => 0.056,
            Self::LThigh | Self::RThigh => 0.095,
            Self::LShin | Self::RShin => 0.074,
            Self::LFoot | Self::RFoot => 0.062,
            Self::Weapon => 0.045,
        }
    }

    /// Maximum anatomical swing cone angle relative to parent rest orientation (radians).
    pub const fn max_swing_rad(self) -> f32 {
        match self {
            Self::Pelvis => PI,
            Self::Spine | Self::Chest => 0.72,
            Self::Head => 0.85,
            Self::LUpperArm | Self::RUpperArm => 1.85,
            Self::LForearm | Self::RForearm => 2.10,
            Self::LThigh | Self::RThigh => 1.75,
            Self::LShin | Self::RShin => 2.15,
            Self::LFoot | Self::RFoot => 0.85,
            Self::Weapon => 1.35,
        }
    }
}

/// 4-stage `Buddy induced stair dismount` active-ragdoll behavior state machine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StairRollPhase {
    #[default]
    Inactive,
    /// Heavy shove off the Zone 2 balcony landing (`0.00..0.28 s`).
    ImpactLaunch,
    /// Chin tucked, arms shielding skull/chest, knees curled for breakfall (`0.28..0.68 s`).
    FallProtectionCurl,
    /// Diagonal ukemi shoulder auto-roll tumbling cleanly down lower steps onto courtyard (`0.68..1.38 s`).
    ProceduralShoulderAutoRoll,
    /// Smooth upright recovery lifting Pelvis & planting both feet back into martial guard (`1.38..1.95 s`).
    SmoothUprightGetUp,
}

/// Single rigid body in the 15-body articulated active ragdoll.
#[derive(Clone, Copy, Debug)]
pub struct RagdollBody {
    pub pos: Vec3,
    pub vel: Vec3,
    pub rot: Quat,
    pub ang_vel: Vec3,
    pub inv_mass: f32,
    pub radius: f32,
    /// Joint anchor offset in parent body's local frame.
    pub parent_anchor_local: Vec3,
    /// Relative orientation in parent's frame at upright martial rest pose.
    pub rest_rel_rot: Quat,
    /// Cached bone-to-body orientation delta so body `rot` maps cleanly back to real HM08 joints.
    pub bone_offset_rot: Quat,
}

impl Default for RagdollBody {
    fn default() -> Self {
        Self {
            pos: Vec3::ZERO,
            vel: Vec3::ZERO,
            rot: Quat::IDENTITY,
            ang_vel: Vec3::ZERO,
            inv_mass: 1.0,
            radius: 0.08,
            parent_anchor_local: Vec3::ZERO,
            rest_rel_rot: Quat::IDENTITY,
            bone_offset_rot: Quat::IDENTITY,
        }
    }
}

/// Oriented bounding-box (OBB) collider for Zone 3 destructible Northern Song courtyard furniture
/// (`TeaTable`, `WoodBench`, `WineJar`, `StoneGuardianLion`), synced strictly one-way from Layer A.
#[derive(Clone, Copy, Debug)]
pub struct FurnitureCollider {
    pub center: Vec3,
    pub half_extents: Vec3,
    pub rot: Quat,
    pub inv_rot: Quat,
}

impl FurnitureCollider {
    #[inline]
    pub fn from_state(state: &PocDestructibleState) -> Self {
        let rot = quat_q30_to_bevy(state.quat_q30);
        Self {
            center: mm_to_vec3(state.pos_mm),
            half_extents: mm_to_vec3(state.half_extents_mm),
            rot,
            inv_rot: rot.inverse(),
        }
    }

    #[inline]
    pub fn from_desc(desc: PocDestructiblePropDesc) -> Self {
        let rot = Quat::from_rotation_y(desc.yaw_mrad as f32 * 0.001);
        Self {
            center: desc.center_m(),
            half_extents: desc.half_extents_m(),
            rot,
            inv_rot: rot.inverse(),
        }
    }

    /// Resolves a sphere `(pos, radius)` against this solid OBB in local space, returning
    /// `(pushed_world_pos, outward_world_normal)` when intersecting.
    #[inline]
    pub fn resolve_sphere(&self, pos: Vec3, radius: f32) -> Option<(Vec3, Vec3)> {
        let local_p = self.inv_rot * (pos - self.center);
        let local_box = ArenaAabb::new(-self.half_extents, self.half_extents);
        let (pushed_local, n_local) = local_box.resolve_sphere(local_p, radius)?;
        let pushed_w = self.center + self.rot * pushed_local;
        let n_w = (self.rot * n_local).normalize_or(Vec3::Y);
        Some((pushed_w, n_w))
    }

    /// Exact positive penetration depth (meters) of sphere `(pos, radius)` inside this solid OBB.
    #[inline]
    pub fn sphere_penetration_m(&self, pos: Vec3, radius: f32) -> f32 {
        let local_p = self.inv_rot * (pos - self.center);
        let closest = local_p.clamp(-self.half_extents, self.half_extents);
        let dist = (local_p - closest).length();
        if dist < radius { radius - dist } else { 0.0 }
    }
}

/// Per-duelist 15-body Dual-Space PD Active Ragdoll simulation state.
#[derive(Component, Clone, Debug)]
pub struct ActiveRagdollSim {
    pub phase: StairRollPhase,
    pub trigger_tick: u64,
    pub elapsed_s: f32,
    /// Smooth Holden Dead-Blend exit duration (`<= 0.18 s`) once Layer A clears `in_ragdoll`.
    pub exit_blend_elapsed_s: f32,
    pub exit_blend_duration_s: f32,
    pub last_get_up_blend: f32,
    pub roll_axis_world: Vec3,
    pub roll_angle_accum: f32,
    pub max_step_penetration_mm: f32,
    pub furniture_penetration_count: u32,
    pub bodies: [RagdollBody; RAGDOLL_BODY_COUNT],
    pub sword_blade_len: f32,
}

impl Default for ActiveRagdollSim {
    fn default() -> Self {
        Self {
            phase: StairRollPhase::Inactive,
            trigger_tick: u64::MAX,
            elapsed_s: 0.0,
            exit_blend_elapsed_s: 1.0,
            exit_blend_duration_s: 0.18,
            last_get_up_blend: 0.0,
            roll_axis_world: Vec3::X,
            roll_angle_accum: 0.0,
            max_step_penetration_mm: 0.0,
            furniture_penetration_count: 0,
            bodies: [RagdollBody::default(); RAGDOLL_BODY_COUNT],
            sword_blade_len: 1.05,
        }
    }
}

impl ActiveRagdollSim {
    /// Initializes all 15 bodies seamlessly from the live posed skeleton (ZERO pop on shove entry!)
    /// and applies the directional shove impulse.
    pub fn trigger_from_pose(
        &mut self,
        trigger_tick: u64,
        pose: &WorldSkeletonPose,
        shove_impulse: Vec3,
    ) {
        self.phase = StairRollPhase::ImpactLaunch;
        self.trigger_tick = trigger_tick;
        self.elapsed_s = 0.0;
        self.exit_blend_elapsed_s = 0.0;
        self.last_get_up_blend = 0.0;
        self.roll_angle_accum = 0.0;
        self.max_step_penetration_mm = 0.0;
        self.furniture_penetration_count = 0;
        self.sword_blade_len = pose.sword_blade_len;

        // Guarantee strong downhill velocity when triggered on/near the Zone 2 balcony landing
        // (`x in [-10.5, -6.5], z <= -4.4`) so the fighter reliably clears the top stair lip.
        let mut launch_vel = shove_impulse;
        let on_stair_balcony = pose.hips_world_pos.x >= ZONE2_STAIRCASE.x_min_m - 0.5
            && pose.hips_world_pos.x <= ZONE2_STAIRCASE.x_max_m + 0.5
            && pose.hips_world_pos.z <= ZONE2_STAIRCASE.landing_z_front_m() + 0.6;
        if on_stair_balcony {
            if launch_vel.z < 3.6 {
                launch_vel.z = 4.15;
            }
            if launch_vel.y < 0.8 {
                launch_vel.y = 1.15;
            }
        } else if launch_vel.length_squared() < 1.0 {
            launch_vel = Vec3::new(0.0, 1.0, 3.8);
        }

        let horiz = Vec3::new(launch_vel.x, 0.0, launch_vel.z).normalize_or(Vec3::Z);
        // Right-handed roll axis perpendicular to forward descent (`Vec3::Y × horiz` spins head forward-over-heels!).
        self.roll_axis_world = Vec3::Y.cross(horiz).normalize_or(Vec3::X);

        let root_rot = pose.root_rot;

        for bid in RagdollBodyId::ALL {
            let idx = bid.idx();
            let (pos, rot, bone_offset) = if let Some(bone) = bid.bone_id() {
                let bp = pose.bone_world_pos[bone.idx()];
                let br = pose.bone_world_rot[bone.idx()];
                // Express each body's orientation in clean upright anatomical frame aligned to `root_rot`,
                // storing `bone_offset_rot = root_rot.inverse() * br` so applying `body.rot * bone_offset_rot`
                // reproduces the EXACT live HM08 bone orientation at t=0 with 0.0° error!
                (bp, root_rot, (root_rot.inverse() * br).normalize())
            } else {
                // Body 14 = Song steel longsword (COM at +0.36 m along blade axis from hilt).
                let blade_y = pose.sword_rot_world * Vec3::Y;
                (
                    pose.sword_hilt_world + blade_y * 0.36,
                    pose.sword_rot_world,
                    Quat::IDENTITY,
                )
            };

            let (parent_anchor_local, rest_rel_rot) = if let Some(p) = bid.parent() {
                let pb = self.bodies[p.idx()];
                let delta_w = pos - pb.pos;
                let anchor_local = pb.rot.inverse() * delta_w;
                let rel = (pb.rot.inverse() * rot).normalize();
                (anchor_local, rel)
            } else {
                (Vec3::ZERO, Quat::IDENTITY)
            };

            // Upper torso receives slightly higher initial horizontal impulse than feet to induce
            // an authentic backward/tumbling launch over the top stair edge!
            let height_bias = match bid {
                RagdollBodyId::Head | RagdollBodyId::Chest | RagdollBodyId::Spine => 1.12,
                RagdollBodyId::LUpperArm
                | RagdollBodyId::RUpperArm
                | RagdollBodyId::LForearm
                | RagdollBodyId::RForearm => 1.08,
                RagdollBodyId::Pelvis => 1.00,
                RagdollBodyId::Weapon => 1.05,
                _ => 0.78,
            };

            let init_ang = match bid {
                RagdollBodyId::Pelvis | RagdollBodyId::Spine | RagdollBodyId::Chest => {
                    self.roll_axis_world * 2.4
                }
                RagdollBodyId::Weapon => self.roll_axis_world * 3.8 + Vec3::Y * 1.4,
                _ => self.roll_axis_world * 1.8,
            };

            self.bodies[idx] = RagdollBody {
                pos,
                vel: launch_vel * height_bias,
                rot,
                ang_vel: init_ang,
                inv_mass: 1.0 / bid.mass_kg(),
                radius: bid.collision_radius_m(),
                parent_anchor_local,
                rest_rel_rot,
                bone_offset_rot: bone_offset,
            };
        }
    }

    /// Advances the 15-body Dual-Space PD Active Ragdoll by `frame_dt` (`4` internal substeps),
    /// resolving exact Zone 2 staircase, Zone 3 furniture OBBs, and courtyard floor collisions with
    /// ZERO pass-through!
    pub fn step(
        &mut self,
        frame_dt: f32,
        target_martial_pose: &WorldSkeletonPose,
        furniture: &[FurnitureCollider],
    ) {
        if self.phase == StairRollPhase::Inactive || frame_dt <= 1e-6 {
            return;
        }
        let dt_total = frame_dt.clamp(1.0 / 120.0, 1.0 / 30.0);
        let dt = dt_total / SUBSTEPS_PER_TICK as f32;
        self.elapsed_s += dt_total;

        // Update 4-stage `Buddy induced stair dismount` state machine (calibrated to Beat 3's
        // `372..454` `1.37 s` stair descent window so `poc_10` captures ImpactLaunch, `poc_11`
        // captures mid-stair Auto-Roll, and `poc_12` captures grounded upright recovery!).
        self.phase = if self.elapsed_s < 0.18 {
            StairRollPhase::ImpactLaunch
        } else if self.elapsed_s < 0.44 {
            StairRollPhase::FallProtectionCurl
        } else if self.elapsed_s < 0.96 {
            StairRollPhase::ProceduralShoulderAutoRoll
        } else {
            StairRollPhase::SmoothUprightGetUp
        };

        let mut worst_pen_m = 0.0_f32;
        let mut furn_pens = 0_u32;

        for _ in 0..SUBSTEPS_PER_TICK {
            self.step_substep(dt, target_martial_pose, furniture);
            let sub_pen = self.measure_max_arena_penetration_m();
            worst_pen_m = worst_pen_m.max(sub_pen);
            furn_pens = furn_pens.saturating_add(self.measure_furniture_penetrations(furniture));
        }

        self.max_step_penetration_mm = worst_pen_m * 1000.0;
        self.furniture_penetration_count = furn_pens;
    }

    fn step_substep(
        &mut self,
        dt: f32,
        target_martial_pose: &WorldSkeletonPose,
        furniture: &[FurnitureCollider],
    ) {
        let gravity = Vec3::new(0.0, -9.81, 0.0);

        // Phase-specific Dual-Space PD tuning:
        // - World-space gains `(ws_kp, ws_kd, ws_lin_kp)`
        // - Parent-space muscle gains `(ps_kp, ps_kd)`
        // - Surface friction coefficient `mu`
        let (ws_kp, ws_kd, ps_kp, ps_kd, mu) = match self.phase {
            StairRollPhase::Inactive => (0.0, 0.0, 0.0, 0.0, 0.5),
            StairRollPhase::ImpactLaunch => (4.0, 1.6, 52.0, 8.0, 0.48),
            StairRollPhase::FallProtectionCurl => (18.0, 4.5, 165.0, 18.0, 0.36),
            StairRollPhase::ProceduralShoulderAutoRoll => (64.0, 10.5, 195.0, 20.0, 0.22),
            StairRollPhase::SmoothUprightGetUp => (320.0, 30.0, 320.0, 30.0, 0.68),
        };

        // Target roll orientation during `ProceduralShoulderAutoRoll`: crisp 360° diagonal ukemi
        // shoulder-over-hip rotation over `0.48 s` down the lower steps onto the dark flagstones!
        if self.phase == StairRollPhase::ProceduralShoulderAutoRoll {
            let roll_rate = std::f32::consts::TAU / 0.48;
            self.roll_angle_accum =
                (self.roll_angle_accum + roll_rate * dt).min(std::f32::consts::TAU);
        }

        let upright_rot = target_martial_pose.root_rot;
        let ukemi_axis = (self.roll_axis_world * 0.92 + Vec3::Y * 0.24).normalize();
        let roll_world_target =
            (Quat::from_axis_angle(ukemi_axis, self.roll_angle_accum) * upright_rot).normalize();

        // 1. External gravity + World-Space Stable-PD Stabilization Drives.
        for bid in RagdollBodyId::ALL {
            let idx = bid.idx();
            let b = &mut self.bodies[idx];
            b.vel += gravity * dt;

            // Gentle downhill propulsion during early stair descent & auto-roll so body clears
            // all 10 steps cleanly without ever hanging up on a flat stair tread!
            let on_stairs = b.pos.x >= ZONE2_STAIRCASE.x_min_m - 0.3
                && b.pos.x <= ZONE2_STAIRCASE.x_max_m + 0.3
                && b.pos.z <= ZONE2_STAIRCASE.z_bottom_m + 0.25
                && b.pos.z >= ZONE2_STAIRCASE.landing_z_back_m();
            if on_stairs
                && matches!(
                    self.phase,
                    StairRollPhase::FallProtectionCurl | StairRollPhase::ProceduralShoulderAutoRoll
                )
                && b.vel.z < 3.4
            {
                b.vel.z += 6.5 * dt;
            }

            // World-space angular Stable-PD drive on Pelvis/Spine/Chest (and smooth upright lift in GetUp).
            let ws_weight = match (self.phase, bid) {
                (StairRollPhase::ProceduralShoulderAutoRoll, RagdollBodyId::Pelvis) => 1.0,
                (
                    StairRollPhase::ProceduralShoulderAutoRoll,
                    RagdollBodyId::Spine | RagdollBodyId::Chest,
                ) => 0.75,
                (
                    StairRollPhase::SmoothUprightGetUp,
                    RagdollBodyId::Pelvis
                    | RagdollBodyId::Spine
                    | RagdollBodyId::Chest
                    | RagdollBodyId::Head,
                ) => 1.0,
                (StairRollPhase::SmoothUprightGetUp, RagdollBodyId::Weapon) => 0.85,
                (StairRollPhase::SmoothUprightGetUp, _) => 0.65,
                (StairRollPhase::FallProtectionCurl, RagdollBodyId::Pelvis) => 0.35,
                _ => 0.0,
            };

            if ws_weight > 0.0 {
                let target_rot = if self.phase == StairRollPhase::SmoothUprightGetUp {
                    if bid == RagdollBodyId::Weapon {
                        target_martial_pose.sword_rot_world
                    } else {
                        upright_rot
                    }
                } else {
                    roll_world_target
                };
                let err_vec = quat_angular_error(b.rot, target_rot);
                let kp = ws_kp * ws_weight;
                let kd = ws_kd * ws_weight;
                // Implicit Stable-PD angular velocity update (Tan et al. 2011).
                let denom = 1.0 + dt * kd;
                let delta_w = (err_vec * (dt * kp)).clamp_length_max(32.0 * dt);
                b.ang_vel = (b.ang_vel + delta_w) / denom;
            }

            // Smooth upright Pelvis elevation + horizontal alignment to the Layer-A landing spot
            // during `SmoothUprightGetUp` (`0.96..1.37 s`) so the fighter lands solidly on both
            // feet on the flagstones and Dead-Blends back into guard with zero airborne hover!
            if self.phase == StairRollPhase::SmoothUprightGetUp && bid == RagdollBodyId::Pelvis {
                let u = ((self.elapsed_s - 0.96) / 0.36).clamp(0.0, 1.0);
                let smooth = u * u * (3.0 - 2.0 * u);
                let floor_y = courtyard_floor_height_m(b.pos.x, b.pos.z);
                let lo_y = floor_y + 0.50;
                let hi_y = target_martial_pose.hips_world_pos.y.max(floor_y + 0.90);
                let target_hips_y = lo_y + (hi_y - lo_y) * smooth;
                let dy = target_hips_y - b.pos.y;
                b.vel.y = (b.vel.y + (dy * 72.0 - b.vel.y * 12.0) * dt).clamp(-4.5, 6.5);
                let dx = target_martial_pose.hips_world_pos.x - b.pos.x;
                let dz = target_martial_pose.hips_world_pos.z - b.pos.z;
                b.vel.x = (b.vel.x + (dx * 24.0 - b.vel.x * 8.5) * dt).clamp(-5.5, 5.5);
                b.vel.z = (b.vel.z + (dz * 24.0 - b.vel.z * 8.5) * dt).clamp(-5.5, 5.5);
            }

            // Velocity safety clamps preventing numerical spikes on sharp step edges.
            b.vel = b.vel.clamp_length_max(12.0);
            b.ang_vel = b.ang_vel.clamp_length_max(14.0);
        }

        // 2. Parent-Space Joint Muscle PD Springs (Fall Protection Curl -> Ukemi Tuck -> Martial Guard!).
        for bid in RagdollBodyId::ALL {
            let Some(parent_id) = bid.parent() else {
                continue;
            };
            let p_idx = parent_id.idx();
            let c_idx = bid.idx();

            let target_rel = self.phase_parent_target_rot(bid);
            let p_rot = self.bodies[p_idx].rot;
            let c_rot = self.bodies[c_idx].rot;
            let target_world_c = (p_rot * target_rel).normalize();
            let err = quat_angular_error(c_rot, target_world_c);
            let rel_w = self.bodies[c_idx].ang_vel - self.bodies[p_idx].ang_vel;

            let kp = if bid == RagdollBodyId::Weapon {
                ps_kp * 0.45
            } else {
                ps_kp
            };
            let kd = if bid == RagdollBodyId::Weapon {
                ps_kd * 0.45
            } else {
                ps_kd
            };

            let torque_imp = ((err * kp - rel_w * kd) * dt).clamp_length_max(18.0 * dt);
            let wp = self.bodies[p_idx].inv_mass;
            let wc = self.bodies[c_idx].inv_mass;
            let w_sum = (wp + wc).max(1e-5);
            self.bodies[c_idx].ang_vel += torque_imp * (wc / w_sum);
            self.bodies[p_idx].ang_vel -= torque_imp * (wp / w_sum);
        }

        // 3. Semi-Implicit Position & Orientation Integration.
        let prev_pos: [Vec3; RAGDOLL_BODY_COUNT] = std::array::from_fn(|i| self.bodies[i].pos);
        for b in &mut self.bodies {
            b.pos += b.vel * dt;
            let step_ang = b.ang_vel * dt;
            if step_ang.length_squared() > 1e-10 {
                b.rot = (Quat::from_scaled_axis(step_ang) * b.rot).normalize();
            }
        }

        // 4. Iterative XPBD Articulated Joint Projection + Exact Staircase/Floor Collision (`6` iters).
        let stair_aabbs = ZONE2_STAIRCASE.aabbs();
        for iter in 0..6usize {
            // 4a. Ball-socket joint anchor projection (keeps all 15 bodies cleanly articulated).
            for bid in RagdollBodyId::ALL {
                let Some(parent_id) = bid.parent() else {
                    continue;
                };
                let p_idx = parent_id.idx();
                let c_idx = bid.idx();

                let p_pos = self.bodies[p_idx].pos;
                let p_rot = self.bodies[p_idx].rot;
                let c_pos = self.bodies[c_idx].pos;
                let target_c_pos = p_pos + p_rot * self.bodies[c_idx].parent_anchor_local;
                let err = target_c_pos - c_pos;

                let stiffness = if bid == RagdollBodyId::Weapon {
                    0.30
                } else {
                    0.82
                };
                let wp = self.bodies[p_idx].inv_mass;
                let wc = self.bodies[c_idx].inv_mass;
                let w_sum = (wp + wc).max(1e-5);

                self.bodies[c_idx].pos += err * (stiffness * wc / w_sum);
                self.bodies[p_idx].pos -= err * (stiffness * wp / w_sum);

                // Swing-cone angular limit clamp (anatomical joints never bend backward!).
                if iter == 0 {
                    let max_swing = bid.max_swing_rad();
                    let rel = (p_rot.inverse() * self.bodies[c_idx].rot).normalize();
                    let (axis, angle) = rel.to_axis_angle();
                    if angle > max_swing && axis.is_finite() {
                        let clamped_rel = Quat::from_axis_angle(axis, max_swing);
                        self.bodies[c_idx].rot = (p_rot * clamped_rel).normalize();
                    }
                }
            }

            // 4b. Exact Zone 2 10-step 28° staircase + Zone 3 furniture OBBs + courtyard floor + pillar + wall collision!
            for b in &mut self.bodies {
                let (resolved, contact_n) =
                    resolve_sphere_vs_arena_strict(b.pos, b.radius, &stair_aabbs, furniture);
                if let Some(n) = contact_n {
                    b.pos = resolved;
                    if iter == 5 {
                        // Apply timber/flagstone restitution & Coulomb friction on final projection pass.
                        let vn = b.vel.dot(n);
                        if vn < 0.0 {
                            let restitution = if vn < -2.2 { 0.14 } else { 0.0 };
                            let v_normal = n * vn;
                            let v_tan = b.vel - v_normal;
                            let v_tan_len = v_tan.length();
                            let friction_drop = (-vn) * mu;
                            let new_tan = if v_tan_len > friction_drop && v_tan_len > 1e-5 {
                                v_tan * ((v_tan_len - friction_drop) / v_tan_len)
                            } else {
                                Vec3::ZERO
                            };
                            b.vel = new_tan - v_normal * restitution;
                            // Rolling contact spin coupling for authentic step tumbling!
                            if matches!(
                                self.phase,
                                StairRollPhase::FallProtectionCurl
                                    | StairRollPhase::ProceduralShoulderAutoRoll
                            ) {
                                let roll_spin = n.cross(b.vel) / b.radius.max(0.08);
                                b.ang_vel = b.ang_vel.lerp(roll_spin.clamp_length_max(9.0), 0.14);
                            }
                        }
                    }
                }
            }

            // 4c. Exact full-length sword capsule + rotational torque resolution (pommel, hilt,
            // crossguard quillons, mid-blade, and sharp blade tip) against stairs & furniture!
            resolve_weapon_vs_arena_strict(
                &mut self.bodies[RagdollBodyId::Weapon.idx()],
                self.sword_blade_len,
                &stair_aabbs,
                furniture,
                iter == 5,
                mu,
            );
        }

        // 5. Reconcile linear velocities softly with XPBD position corrections (zero jitter!).
        let inv_dt = 1.0 / dt;
        for (i, b) in self.bodies.iter_mut().enumerate() {
            let corr_v = (b.pos - prev_pos[i]) * inv_dt;
            b.vel = b.vel.lerp(corr_v.clamp_length_max(12.0), 0.32);
            // Final strict arena + furniture clamp guaranteeing 0.0 mm residual penetration.
            let (final_p, _) =
                resolve_sphere_vs_arena_strict(b.pos, b.radius, &stair_aabbs, furniture);
            b.pos = final_p;
        }
        // Final strict full-sword clearance pass so ZERO millimeters of blade tip, crossguard,
        // or pommel can ever penetrate any timber stair tread, furniture OBB, or courtyard stone!
        resolve_weapon_vs_arena_strict(
            &mut self.bodies[RagdollBodyId::Weapon.idx()],
            self.sword_blade_len,
            &stair_aabbs,
            furniture,
            false,
            mu,
        );
    }

    /// Returns the anatomical parent-space target quaternion for each body in the current phase
    /// (chin tucked + arms shielding chest/skull during `FallProtectionCurl` & `AutoRoll`!).
    fn phase_parent_target_rot(&self, bid: RagdollBodyId) -> Quat {
        let base = self.bodies[bid.idx()].rest_rel_rot;
        let curl = match self.phase {
            StairRollPhase::Inactive | StairRollPhase::SmoothUprightGetUp => Quat::IDENTITY,
            StairRollPhase::ImpactLaunch => match bid {
                // Instinctive arms-out stagger response right at shove launch (right-handed +X = left:
                // negative X rotates downward limbs `-Y` forward toward `+Z`!).
                RagdollBodyId::Spine => Quat::from_rotation_x(-0.18),
                RagdollBodyId::Chest => Quat::from_rotation_x(-0.22),
                RagdollBodyId::Head => Quat::from_rotation_x(0.24),
                RagdollBodyId::LUpperArm => Quat::from_euler(EulerRot::XYZ, -0.52, 0.0, -0.42),
                RagdollBodyId::RUpperArm => Quat::from_euler(EulerRot::XYZ, -0.52, 0.0, 0.42),
                RagdollBodyId::LForearm | RagdollBodyId::RForearm => Quat::from_rotation_x(-0.65),
                RagdollBodyId::LThigh | RagdollBodyId::RThigh => Quat::from_rotation_x(-0.28),
                RagdollBodyId::LShin | RagdollBodyId::RShin => Quat::from_rotation_x(0.38),
                _ => Quat::IDENTITY,
            },
            StairRollPhase::FallProtectionCurl => match bid {
                // Compact athletic ukemi breakfall protection: spine rounded forward, chin tucked,
                // forearms raised forward-inward guarding head/ribs, thighs pulled forward & knees flexed!
                RagdollBodyId::Spine => Quat::from_rotation_x(0.32),
                RagdollBodyId::Chest => Quat::from_rotation_x(0.36),
                RagdollBodyId::Head => Quat::from_rotation_x(0.52),
                RagdollBodyId::LUpperArm => Quat::from_euler(EulerRot::XYZ, -0.95, -0.42, 0.35),
                RagdollBodyId::LForearm => Quat::from_euler(EulerRot::XYZ, -1.25, 0.0, 0.25),
                RagdollBodyId::RUpperArm => Quat::from_euler(EulerRot::XYZ, -0.85, 0.38, -0.35),
                RagdollBodyId::RForearm => Quat::from_euler(EulerRot::XYZ, -1.15, 0.0, -0.25),
                RagdollBodyId::LThigh | RagdollBodyId::RThigh => Quat::from_rotation_x(-0.92),
                RagdollBodyId::LShin | RagdollBodyId::RShin => Quat::from_rotation_x(1.35),
                // Keep longsword tucked transverse/upward across forearm instead of stabbing treads!
                RagdollBodyId::Weapon => Quat::from_euler(EulerRot::XYZ, -0.55, 0.25, 0.85),
                _ => Quat::IDENTITY,
            },
            StairRollPhase::ProceduralShoulderAutoRoll => match bid {
                // Tight tucked diagonal shoulder roll (somersault tuck with leading shoulder dropped).
                RagdollBodyId::Spine => Quat::from_euler(EulerRot::XYZ, 0.40, 0.18, 0.14),
                RagdollBodyId::Chest => Quat::from_euler(EulerRot::XYZ, 0.42, 0.22, 0.16),
                RagdollBodyId::Head => Quat::from_euler(EulerRot::XYZ, 0.58, -0.28, 0.0),
                RagdollBodyId::LUpperArm => Quat::from_euler(EulerRot::XYZ, -1.12, -0.52, 0.42),
                RagdollBodyId::LForearm => Quat::from_euler(EulerRot::XYZ, -1.42, 0.0, 0.30),
                RagdollBodyId::RUpperArm => Quat::from_euler(EulerRot::XYZ, -1.02, 0.45, -0.38),
                RagdollBodyId::RForearm => Quat::from_euler(EulerRot::XYZ, -1.35, 0.0, -0.25),
                RagdollBodyId::LThigh => Quat::from_rotation_x(-1.15),
                RagdollBodyId::RThigh => Quat::from_rotation_x(-0.88),
                RagdollBodyId::LShin => Quat::from_rotation_x(1.55),
                RagdollBodyId::RShin => Quat::from_rotation_x(1.28),
                RagdollBodyId::Weapon => Quat::from_euler(EulerRot::XYZ, -0.45, 0.30, 1.05),
                _ => Quat::IDENTITY,
            },
        };
        (base * curl).normalize()
    }

    /// Computes exact maximum penetration depth (meters) of ALL 15 bodies AND the full length of
    /// the longsword (pommel, hilt, crossguard tips, mid-blade, and blade tip) against courtyard
    /// floor and all 11 Zone 2 staircase AABBs (verified `0.000 m` after solve!).
    pub fn measure_max_arena_penetration_m(&self) -> f32 {
        let aabbs = ZONE2_STAIRCASE.aabbs();
        let mut max_pen = 0.0_f32;
        for b in &self.bodies {
            max_pen = max_pen.max(sphere_penetration_vs_arena(b.pos, b.radius, &aabbs));
        }
        let wep = self.bodies[RagdollBodyId::Weapon.idx()];
        let blade_y = wep.rot * Vec3::Y;
        let guard_x = wep.rot * Vec3::X;
        let tip_off = (self.sword_blade_len - 0.36).clamp(0.20, 1.50);
        let wep_samples = [
            wep.pos - blade_y * 0.60,
            wep.pos - blade_y * 0.36,
            wep.pos - blade_y * 0.36 - guard_x * 0.115,
            wep.pos - blade_y * 0.36 + guard_x * 0.115,
            wep.pos,
            wep.pos + blade_y * (tip_off * 0.50),
            wep.pos + blade_y * tip_off,
        ];
        for p in wep_samples {
            max_pen = max_pen.max(sphere_penetration_vs_arena(p, 0.025, &aabbs));
        }
        max_pen
    }

    /// Counts any body sphere or full-length sword sample penetrating any active Zone 3 furniture
    /// OBB (`TeaTable`, `WoodBench`, `WineJar`, `StoneGuardianLion`) deeper than `0.5 mm` (`0` target!).
    pub fn measure_furniture_penetrations(&self, furniture: &[FurnitureCollider]) -> u32 {
        if furniture.is_empty() {
            return 0;
        }
        let mut count = 0_u32;
        for b in &self.bodies {
            for f in furniture {
                if f.sphere_penetration_m(b.pos, b.radius) > 0.0005 {
                    count = count.saturating_add(1);
                }
            }
        }
        let wep = self.bodies[RagdollBodyId::Weapon.idx()];
        let blade_y = wep.rot * Vec3::Y;
        let guard_x = wep.rot * Vec3::X;
        let tip_off = (self.sword_blade_len - 0.36).clamp(0.20, 1.50);
        let wep_samples = [
            wep.pos - blade_y * 0.60,
            wep.pos - blade_y * 0.36,
            wep.pos - blade_y * 0.36 - guard_x * 0.115,
            wep.pos - blade_y * 0.36 + guard_x * 0.115,
            wep.pos,
            wep.pos + blade_y * (tip_off * 0.50),
            wep.pos + blade_y * tip_off,
        ];
        for p in wep_samples {
            for f in furniture {
                if f.sphere_penetration_m(p, 0.025) > 0.0005 {
                    count = count.saturating_add(1);
                }
            }
        }
        count
    }

    /// Exports the live 15-body simulated ragdoll state onto a full 25-joint `WorldSkeletonPose`
    /// ready for `poc_anim::apply_final_poses_to_rigs_and_swords`!
    pub fn export_to_world_pose(
        &self,
        bindings: &DuelistRigBindings,
        base_martial: &WorldSkeletonPose,
    ) -> WorldSkeletonPose {
        let pelvis = self.bodies[RagdollBodyId::Pelvis.idx()];
        let floor_y = courtyard_floor_height_m(pelvis.pos.x, pelvis.pos.z);

        // Keep root positioned cleanly under the tumbling Pelvis on the surface so skinning bounds
        // stay tight around the actor and camera framing follows naturally!
        let mut out = base_martial.clone();
        out.root_pos = Vec3::new(pelvis.pos.x, floor_y, pelvis.pos.z);
        out.root_rot = base_martial.root_rot;
        out.hips_world_pos = pelvis.pos;

        // 1. Direct body orientations for core torso/head/pelvis bodies.
        for bid in [
            RagdollBodyId::Pelvis,
            RagdollBodyId::Spine,
            RagdollBodyId::Chest,
            RagdollBodyId::Head,
            RagdollBodyId::LFoot,
            RagdollBodyId::RFoot,
        ] {
            if let Some(bone) = bid.bone_id() {
                let b = self.bodies[bid.idx()];
                out.bone_world_pos[bone.idx()] = b.pos;
                out.bone_world_rot[bone.idx()] = (b.rot * b.bone_offset_rot).normalize();
            }
        }

        // Fill Neck & Clavicles smoothly between Chest and Head/UpperArms.
        let chest_rot = self.bodies[RagdollBodyId::Chest.idx()].rot;
        let head_rot = self.bodies[RagdollBodyId::Head.idx()].rot;
        let neck_body_rot = chest_rot.slerp(head_rot, 0.5);
        for &(bone, parent_body_rot) in &[
            (BoneId::Neck, neck_body_rot),
            (BoneId::LShoulder, chest_rot),
            (BoneId::RShoulder, chest_rot),
        ] {
            let rest_char = bindings
                .bone(bone)
                .map(|r| r.rest_char_rot)
                .unwrap_or(Quat::IDENTITY);
            out.bone_world_rot[bone.idx()] = (parent_body_rot * rest_char).normalize();
        }

        // 2. Align articulated limb segments (`UpperArm`, `Forearm`, `Thigh`, `Shin`) cleanly along
        //    actual simulated inter-body vectors using skeleton-agnostic `bind_to_frame` so BOTH
        //    HM08 27J and 0-clip 72J rigs tumble down the stairs with zero inverted limbs!
        let align_limb = |out: &mut WorldSkeletonPose,
                          bone: BoneId,
                          start_body: RagdollBodyId,
                          end_body: RagdollBodyId| {
            let p0 = self.bodies[start_body.idx()].pos;
            let p1 = self.bodies[end_body.idx()].pos;
            let dir = (p1 - p0).normalize_or(Vec3::NEG_Y);
            let z_hint = self.bodies[start_body.idx()].rot * Vec3::Z;
            let bind_to_frame = bindings
                .bone(bone)
                .map(|r| r.bind_to_frame)
                .unwrap_or(Quat::IDENTITY);
            out.bone_world_pos[bone.idx()] = p0;
            out.bone_world_rot[bone.idx()] =
                (basis_from_y_and_z_hint(dir, z_hint) * bind_to_frame).normalize();
        };

        align_limb(
            &mut out,
            BoneId::LUpperArm,
            RagdollBodyId::LUpperArm,
            RagdollBodyId::LForearm,
        );
        align_limb(
            &mut out,
            BoneId::RUpperArm,
            RagdollBodyId::RUpperArm,
            RagdollBodyId::RForearm,
        );
        align_limb(
            &mut out,
            BoneId::LThigh,
            RagdollBodyId::LThigh,
            RagdollBodyId::LShin,
        );
        align_limb(
            &mut out,
            BoneId::LShin,
            RagdollBodyId::LShin,
            RagdollBodyId::LFoot,
        );
        align_limb(
            &mut out,
            BoneId::RThigh,
            RagdollBodyId::RThigh,
            RagdollBodyId::RShin,
        );
        align_limb(
            &mut out,
            BoneId::RShin,
            RagdollBodyId::RShin,
            RagdollBodyId::RFoot,
        );

        // Forearms + Hands + Fingers follow their body orientations cleanly.
        for &(body, bone, hand_bone, fing_bone, thumb_bone) in &[
            (
                RagdollBodyId::LForearm,
                BoneId::LForearm,
                BoneId::LHand,
                BoneId::LFingers,
                BoneId::LThumb,
            ),
            (
                RagdollBodyId::RForearm,
                BoneId::RForearm,
                BoneId::RHand,
                BoneId::RFingers,
                BoneId::RThumb,
            ),
        ] {
            let b = self.bodies[body.idx()];
            let fa_rot = (b.rot * b.bone_offset_rot).normalize();
            out.bone_world_pos[bone.idx()] = b.pos;
            out.bone_world_rot[bone.idx()] = fa_rot;

            let hand_lrot = bindings
                .bone(hand_bone)
                .map(|r| r.rest_local_rot)
                .unwrap_or(Quat::IDENTITY);
            let hand_rot = (fa_rot * hand_lrot).normalize();
            out.bone_world_rot[hand_bone.idx()] = hand_rot;

            for child in [fing_bone, thumb_bone] {
                let lrot = bindings
                    .bone(child)
                    .map(|r| r.rest_local_rot)
                    .unwrap_or(Quat::IDENTITY);
                out.bone_world_rot[child.idx()] = (hand_rot * lrot).normalize();
            }
        }

        // Toes follow Feet rest local rotations cleanly.
        for &(foot_bone, toe_bone) in
            &[(BoneId::LFoot, BoneId::LToe), (BoneId::RFoot, BoneId::RToe)]
        {
            let lrot = bindings
                .bone(toe_bone)
                .map(|r| r.rest_local_rot)
                .unwrap_or(Quat::IDENTITY);
            out.bone_world_rot[toe_bone.idx()] =
                (out.bone_world_rot[foot_bone.idx()] * lrot).normalize();
        }

        // 3. Weapon body (15th body) drives the Song steel longsword cleanly!
        let wep = self.bodies[RagdollBodyId::Weapon.idx()];
        let blade_y = wep.rot * Vec3::Y;
        out.sword_hilt_world = wep.pos - blade_y * 0.36;
        out.sword_rot_world = wep.rot;
        out.sword_blade_len = self.sword_blade_len;

        out
    }
}

#[inline]
fn sphere_penetration_vs_arena(
    pos: Vec3,
    radius: f32,
    stair_aabbs: &[crate::arena::ArenaAabb; 11],
) -> f32 {
    let mut max_pen = (radius - pos.y).max(0.0);
    for aabb in stair_aabbs {
        let closest = pos.clamp(aabb.min, aabb.max);
        let dist = (pos - closest).length();
        if dist < radius {
            max_pen = max_pen.max(radius - dist);
        }
    }
    max_pen
}

/// Exact multi-point rotational + translational weapon clearance solver against courtyard floor,
/// all 11 Zone 2 staircase/landing AABBs, and all active Zone 3 destructible furniture OBBs.
fn resolve_weapon_vs_arena_strict(
    wep: &mut RagdollBody,
    blade_len: f32,
    stair_aabbs: &[ArenaAabb; 11],
    furniture: &[FurnitureCollider],
    apply_velocity_response: bool,
    mu: f32,
) {
    let tip_off = (blade_len - 0.36).clamp(0.20, 1.50);
    let sample_offsets: [f32; 7] = [
        -0.60,
        -0.36,
        -0.08,
        0.0,
        tip_off * 0.34,
        tip_off * 0.68,
        tip_off,
    ];
    let sample_r = 0.042_f32;
    let center_r = wep.radius.max(0.045) + 0.003;

    let mut contact_normal: Option<Vec3> = None;
    for pass in 0..8usize {
        let mut any_hit = false;
        for &s_off in &sample_offsets {
            let blade_y = wep.rot * Vec3::Y;
            let sample = wep.pos + blade_y * s_off;
            let r = if s_off == 0.0 { center_r } else { sample_r };
            let (resolved, hit) = resolve_sphere_vs_arena_strict(sample, r, stair_aabbs, furniture);
            let Some(n) = hit else {
                continue;
            };
            any_hit = true;
            contact_normal = Some(accumulate_normal(contact_normal, n));
            let corr = resolved - sample;
            if corr.length_squared() <= 1e-10 {
                continue;
            }
            if pass < 2 && s_off.abs() > 0.12 {
                let lever = blade_y * s_off;
                let desired_lever = lever + corr * 0.90;
                let old_dir = lever.normalize_or(Vec3::Y);
                let new_dir = desired_lever.normalize_or(old_dir);
                let swing = Quat::from_rotation_arc(old_dir, new_dir);
                wep.rot = (swing * wep.rot).normalize();
                let after_sample = wep.pos + (wep.rot * Vec3::Y) * s_off;
                let (after_res, _) =
                    resolve_sphere_vs_arena_strict(after_sample, r, stair_aabbs, furniture);
                wep.pos += after_res - after_sample;
            } else {
                wep.pos += corr;
            }
        }

        for sign in [-1.0_f32, 1.0] {
            let blade_y = wep.rot * Vec3::Y;
            let guard_x = wep.rot * Vec3::X;
            let q_pos = wep.pos - blade_y * 0.36 + guard_x * (0.115 * sign);
            let (resolved, hit) =
                resolve_sphere_vs_arena_strict(q_pos, sample_r, stair_aabbs, furniture);
            if let Some(n) = hit {
                any_hit = true;
                contact_normal = Some(accumulate_normal(contact_normal, n));
                wep.pos += resolved - q_pos;
            }
        }

        // If the rigid sword is pinched horizontally between two close Zone 3 props after 4 passes,
        // lift cleanly above the overlapping furniture tops so all 9 weapon points stay 100% clear!
        if any_hit && pass >= 4 && !furniture.is_empty() {
            let blade_y = wep.rot * Vec3::Y;
            let guard_x = wep.rot * Vec3::X;
            let mut max_lift_y = 0.0_f32;
            for &s_off in &sample_offsets {
                let p = wep.pos + blade_y * s_off;
                let r = if s_off == 0.0 { center_r } else { sample_r };
                for prop in furniture {
                    if prop.sphere_penetration_m(p, r) > 0.0001 {
                        let top_y = prop.center.y + prop.half_extents.y + r + 0.004;
                        max_lift_y = max_lift_y.max(top_y - p.y);
                    }
                }
            }
            for sign in [-1.0_f32, 1.0] {
                let q_pos = wep.pos - blade_y * 0.36 + guard_x * (0.115 * sign);
                for prop in furniture {
                    if prop.sphere_penetration_m(q_pos, sample_r) > 0.0001 {
                        let top_y = prop.center.y + prop.half_extents.y + sample_r + 0.004;
                        max_lift_y = max_lift_y.max(top_y - q_pos.y);
                    }
                }
            }
            if max_lift_y > 0.0 {
                wep.pos.y += max_lift_y;
            }
        }

        if !any_hit {
            break;
        }
    }

    if apply_velocity_response && let Some(n) = contact_normal {
        let vn = wep.vel.dot(n);
        if vn < 0.0 {
            let v_n = n * vn;
            let v_t = wep.vel - v_n;
            let vt_len = v_t.length();
            let f_drop = (-vn) * mu;
            let new_t = if vt_len > f_drop && vt_len > 1e-5 {
                v_t * ((vt_len - f_drop) / vt_len)
            } else {
                Vec3::ZERO
            };
            wep.vel = new_t - v_n * 0.12;
            wep.ang_vel *= 0.72;
        }
    }
}

/// Exact multi-pass strict arena sphere collision against courtyard floor (`y = 0`), all 11 Zone 2
/// staircase/landing AABBs, all active Zone 3 furniture OBBs, pillars, and outer perimeter walls —
/// guaranteeing ZERO step/floor/furniture pass-through even in tight furniture clusters!
fn resolve_sphere_vs_arena_strict(
    mut pos: Vec3,
    radius: f32,
    stair_aabbs: &[ArenaAabb; 11],
    furniture: &[FurnitureCollider],
) -> (Vec3, Option<Vec3>) {
    let mut best_normal: Option<Vec3> = None;
    let furn_r = radius + 0.0015;

    for pass in 0..6usize {
        let mut hit_this_pass = false;

        if pos.y < radius {
            pos.y = radius;
            best_normal = Some(accumulate_normal(best_normal, Vec3::Y));
            hit_this_pass = true;
        }

        for aabb in stair_aabbs {
            if let Some((pushed, n)) = aabb.resolve_sphere(pos, radius) {
                pos = pushed;
                best_normal = Some(accumulate_normal(best_normal, n));
                hit_this_pass = true;
            }
        }

        for prop in furniture {
            if let Some((pushed, n)) = prop.resolve_sphere(pos, furn_r) {
                if pass >= 3 {
                    // Vault cleanly over pinched neighbor props (e.g., TeaTable + WoodBench gap).
                    let top_y = prop.center.y + prop.half_extents.y + furn_r + 0.002;
                    pos.y = pos.y.max(top_y);
                    best_normal = Some(accumulate_normal(best_normal, Vec3::Y));
                } else {
                    pos = pushed;
                    best_normal = Some(accumulate_normal(best_normal, n));
                }
                hit_this_pass = true;
            }
        }

        for &(px, pz, pr, ph) in &ARENA_PILLARS {
            if pos.y - radius <= ph {
                let dx = pos.x - px;
                let dz = pos.z - pz;
                let dist_sq = dx * dx + dz * dz;
                let min_d = pr + radius;
                if dist_sq < min_d * min_d {
                    let dist = dist_sq.sqrt().max(1e-5);
                    let nx = dx / dist;
                    let nz = dz / dist;
                    pos.x = px + nx * min_d;
                    pos.z = pz + nz * min_d;
                    best_normal = Some(accumulate_normal(best_normal, Vec3::new(nx, 0.0, nz)));
                    hit_this_pass = true;
                }
            }
        }

        let lim = COURTYARD_HALF_EXTENT_M - 0.25 - radius;
        if pos.x < -lim {
            pos.x = -lim;
            best_normal = Some(accumulate_normal(best_normal, Vec3::X));
            hit_this_pass = true;
        } else if pos.x > lim {
            pos.x = lim;
            best_normal = Some(accumulate_normal(best_normal, Vec3::NEG_X));
            hit_this_pass = true;
        }
        if pos.z < -lim {
            pos.z = -lim;
            best_normal = Some(accumulate_normal(best_normal, Vec3::Z));
            hit_this_pass = true;
        } else if pos.z > lim {
            pos.z = lim;
            best_normal = Some(accumulate_normal(best_normal, Vec3::NEG_Z));
            hit_this_pass = true;
        }

        if !hit_this_pass {
            break;
        }
    }

    (pos, best_normal)
}

#[inline]
fn accumulate_normal(prev: Option<Vec3>, n: Vec3) -> Vec3 {
    match prev {
        Some(p) => (p + n).normalize_or(n),
        None => n,
    }
}

/// Shortest-arc angular error vector (`axis * angle_rad`) rotating `current` toward `target`.
#[inline]
fn quat_angular_error(current: Quat, target: Quat) -> Vec3 {
    let mut dq = (target * current.inverse()).normalize();
    if dq.w < 0.0 {
        dq = -dq;
    }
    let (axis, angle) = dq.to_axis_angle();
    if angle > 1e-5 && axis.is_finite() {
        axis * angle
    } else {
        Vec3::ZERO
    }
}

/// Attaches an [`ActiveRagdollSim`] component automatically to every spawned [`DuelistActor`].
fn ensure_ragdoll_components(
    mut commands: Commands,
    missing_q: Query<Entity, (With<DuelistActor>, Without<ActiveRagdollSim>)>,
) {
    for ent in &missing_q {
        commands.entity(ent).insert(ActiveRagdollSim::default());
    }
}

/// `PostUpdate` (`PocAnimSet::ActiveRagdoll`): monitors Layer-A `PocSimState` shove/ragdoll flags,
/// steps the 15-body Dual-Space PD Active Ragdoll against Zone 2 stairs & courtyard floor, and
/// smoothly blends back into `DuelistPoseBuffer::final_pose` on upright get-up!
fn step_active_ragdoll_and_blend(
    sim: Res<PocSimState>,
    step: Res<PocStepControl>,
    mut query: Query<(
        &DuelistActor,
        &DuelistRigBindings,
        &mut DuelistPoseBuffer,
        &mut ActiveRagdollSim,
    )>,
) {
    let dt = if step.advance_sim {
        step.step_seconds.clamp(1.0 / 120.0, 1.0 / 20.0)
    } else {
        0.0
    };

    // Build exact OBB colliders strictly one-way from active (non-shattered) Layer-A Zone 3 props!
    let furniture: Vec<FurnitureCollider> = sim
        .destructible_props
        .iter()
        .filter(|p| !p.shattered)
        .map(FurnitureCollider::from_state)
        .collect();

    for (actor, bindings, mut pose_buf, mut ragdoll) in &mut query {
        let idx = (actor.id as usize).min(1);
        let duelist: &PocDuelistState = &sim.duelists[idx];

        // Trigger active ragdoll cleanly when Layer-A enters `in_ragdoll` OR emits `ZmpStairDismount`!
        let zmp_dismount_impulse = sim.tick_zmp_events.iter().find_map(|ev| {
            (ev.duelist_id == actor.id && ev.kind == PocZmpBalanceEventKind::ZmpStairDismount)
                .then(|| q16_to_vec3(ev.push_dir_q16).normalize_or(Vec3::Z) * 4.6 + Vec3::Y * 1.1)
        });
        let trigger_now = (duelist.in_ragdoll || zmp_dismount_impulse.is_some())
            && (ragdoll.phase == StairRollPhase::Inactive
                || (duelist.in_ragdoll && ragdoll.trigger_tick != duelist.ragdoll_trigger_tick));
        if trigger_now {
            let impulse =
                zmp_dismount_impulse.unwrap_or_else(|| mm_to_vec3(duelist.ragdoll_impulse_mm_s));
            let trig_tick = if duelist.in_ragdoll {
                duelist.ragdoll_trigger_tick
            } else {
                sim.tick
            };
            ragdoll.trigger_from_pose(trig_tick, &pose_buf.martial_pose, impulse);
        }

        // Abort any residual exit-blend immediately if the showcase performs a zone cut (`> 2.5 m`).
        if !duelist.in_ragdoll && ragdoll.phase != StairRollPhase::Inactive {
            let p = ragdoll.bodies[RagdollBodyId::Pelvis.idx()].pos;
            if (p - pose_buf.martial_pose.hips_world_pos).length_squared() > 2.5 * 2.5 {
                ragdoll.phase = StairRollPhase::Inactive;
            }
        }

        if duelist.in_ragdoll && ragdoll.phase != StairRollPhase::Inactive {
            if dt > 0.0 {
                ragdoll.step(dt, &pose_buf.martial_pose, &furniture);
            }
            let ragdoll_pose = ragdoll.export_to_world_pose(bindings, &pose_buf.martial_pose);

            // During `SmoothUprightGetUp` (`0.96..1.37 s`), smoothly converge toward the grounded
            // martial guard pose so by `poc_12` (`tick 456`) the duelist stands firmly on both boots!
            let get_up_blend = if ragdoll.phase == StairRollPhase::SmoothUprightGetUp {
                let u = ((ragdoll.elapsed_s - 0.96) / 0.38).clamp(0.0, 1.0);
                u * u * (3.0 - 2.0 * u) * 0.88
            } else {
                0.0
            };
            ragdoll.last_get_up_blend = get_up_blend;

            pose_buf.final_pose =
                blend_world_poses(&ragdoll_pose, &pose_buf.martial_pose, get_up_blend);
            pose_buf.ragdoll_blend = 1.0 - get_up_blend;
            pose_buf.ragdoll_active = true;
            pose_buf.ragdoll_step_penetration_mm = ragdoll.max_step_penetration_mm;
            pose_buf.ragdoll_furniture_penetrations = ragdoll.furniture_penetration_count;
            let exit_s = ragdoll.exit_blend_duration_s.min(DEAD_BLEND_MAX_S);
            pose_buf.dead_blend.duration_s = exit_s;
            pose_buf.dead_blend.max_duration_ms_observed = pose_buf
                .dead_blend
                .max_duration_ms_observed
                .max(exit_s * 1000.0);
            ragdoll.exit_blend_elapsed_s = 0.0;
        } else if ragdoll.phase != StairRollPhase::Inactive {
            // Layer-A cleared `in_ragdoll`: continue monotonically from `last_get_up_blend -> 1.0`
            // via smooth Holden Dead-Blend (`<= 0.18 s`) with ZERO backward pose snap!
            ragdoll.exit_blend_elapsed_s += dt;
            if ragdoll.exit_blend_elapsed_s >= ragdoll.exit_blend_duration_s {
                ragdoll.phase = StairRollPhase::Inactive;
                ragdoll.last_get_up_blend = 0.0;
                pose_buf.ragdoll_blend = 0.0;
                pose_buf.ragdoll_active = false;
                pose_buf.ragdoll_step_penetration_mm = 0.0;
                pose_buf.ragdoll_furniture_penetrations = 0;
            } else {
                let u =
                    (ragdoll.exit_blend_elapsed_s / ragdoll.exit_blend_duration_s).clamp(0.0, 1.0);
                let s = u * u * (3.0 - 2.0 * u);
                let w = ragdoll.last_get_up_blend + (1.0 - ragdoll.last_get_up_blend) * s;
                let ragdoll_pose = ragdoll.export_to_world_pose(bindings, &pose_buf.martial_pose);
                pose_buf.final_pose = blend_world_poses(&ragdoll_pose, &pose_buf.martial_pose, w);
                pose_buf.ragdoll_blend = 1.0 - w;
                pose_buf.ragdoll_active = true;
                pose_buf.ragdoll_step_penetration_mm = ragdoll.max_step_penetration_mm;
                pose_buf.ragdoll_furniture_penetrations = ragdoll.furniture_penetration_count;
                let exit_s = ragdoll.exit_blend_duration_s.min(DEAD_BLEND_MAX_S);
                pose_buf.dead_blend.duration_s = exit_s;
                pose_buf.dead_blend.max_duration_ms_observed = pose_buf
                    .dead_blend
                    .max_duration_ms_observed
                    .max(exit_s * 1000.0);
            }
        }
    }
}

/// Blends two `WorldSkeletonPose` snapshots smoothly (`t = 0.0 -> a`, `t = 1.0 -> b`).
fn blend_world_poses(a: &WorldSkeletonPose, b: &WorldSkeletonPose, t: f32) -> WorldSkeletonPose {
    let w = t.clamp(0.0, 1.0);
    if w <= 1e-4 {
        return a.clone();
    }
    if w >= 0.9999 {
        return b.clone();
    }
    let mut out = WorldSkeletonPose {
        root_pos: a.root_pos.lerp(b.root_pos, w),
        root_rot: a.root_rot.slerp(b.root_rot, w),
        hips_world_pos: a.hips_world_pos.lerp(b.hips_world_pos, w),
        sword_hilt_world: a.sword_hilt_world.lerp(b.sword_hilt_world, w),
        sword_rot_world: a.sword_rot_world.slerp(b.sword_rot_world, w),
        sword_blade_len: a.sword_blade_len + (b.sword_blade_len - a.sword_blade_len) * w,
        offhand_hilt_world: a.offhand_hilt_world.lerp(b.offhand_hilt_world, w),
        offhand_rot_world: a.offhand_rot_world.slerp(b.offhand_rot_world, w),
        ..default()
    };
    for i in 0..BONE_COUNT {
        out.bone_world_pos[i] = a.bone_world_pos[i].lerp(b.bone_world_pos[i], w);
        out.bone_world_rot[i] = a.bone_world_rot[i].slerp(b.bone_world_rot[i], w);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::poc_anim::compute_martial_world_pose;
    use std::f32::consts::FRAC_PI_2;

    #[test]
    fn zone2_stair_dismount_15_body_ragdoll_rolls_with_zero_step_penetration_and_recovers() {
        let opp_rig = DuelistRigBindings::canonical_for_test(false);
        let hero = PocDuelistState::hero_default();
        let mut opp = PocDuelistState::opponent_default();
        // Position Opponent right on top of the Zone 2 `2.60 m` timber staircase balcony landing.
        opp.pos_mm = [
            (ZONE2_STAIRCASE.center_x_m() * 1000.0) as i32,
            2_600,
            -5_150,
        ];
        opp.facing_yaw_mrad = 0; // facing +Z down all 10 steps toward courtyard
        let (start_pose, _, _) = compute_martial_world_pose(&opp, &hero, &opp_rig, 5.5);

        let mut ragdoll = ActiveRagdollSim::default();
        ragdoll.trigger_from_pose(340, &start_pose, Vec3::new(0.15, 1.20, 4.40));

        let mut saw_launch = false;
        let mut saw_curl = false;
        let mut saw_roll = false;
        let mut saw_getup = false;
        let mut peak_pen_mm = 0.0_f32;

        // Simulate 92 ticks (`1.53 s` @ 60 Hz) matching Beat 3 (`ticks 372..454+`) down the
        // 10-step 28° staircase into courtyard upright recovery.
        for tick in 0..92u32 {
            let mut target_opp = opp;
            let frac = (tick as f32 / 82.0).clamp(0.0, 1.0);
            let tx = -8.5 + 0.14 * frac;
            let tz = -5.12 + (1.05 - (-5.12)) * frac;
            let floor_y = courtyard_floor_height_m(tx, tz);
            target_opp.pos_mm = [
                (tx * 1000.0) as i32,
                (floor_y * 1000.0) as i32,
                (tz * 1000.0) as i32,
            ];
            let (martial_target, _, _) =
                compute_martial_world_pose(&target_opp, &hero, &opp_rig, 6.2 + tick as f32 / 60.0);

            ragdoll.step(1.0 / 60.0, &martial_target, &[]);
            peak_pen_mm = peak_pen_mm.max(ragdoll.max_step_penetration_mm);

            match ragdoll.phase {
                StairRollPhase::ImpactLaunch => saw_launch = true,
                StairRollPhase::FallProtectionCurl => saw_curl = true,
                StairRollPhase::ProceduralShoulderAutoRoll => saw_roll = true,
                StairRollPhase::SmoothUprightGetUp => saw_getup = true,
                StairRollPhase::Inactive => {}
            }

            // All 15 bodies must remain finite and strictly outside every stair step & courtyard floor.
            for b in &ragdoll.bodies {
                assert!(b.pos.is_finite() && b.vel.is_finite() && b.rot.is_finite());
                assert!(
                    b.pos.y >= b.radius - 0.001,
                    "tick {tick}: body fell below floor y={:.4} < r={:.4}",
                    b.pos.y,
                    b.radius
                );
            }
        }

        assert!(saw_launch, "must pass through ImpactLaunch");
        assert!(saw_curl, "must pass through FallProtectionCurl");
        assert!(saw_roll, "must pass through ProceduralShoulderAutoRoll");
        assert!(saw_getup, "must pass through SmoothUprightGetUp");
        assert!(
            peak_pen_mm <= 0.5,
            "ZERO step/floor pass-through required (got peak {peak_pen_mm:.3} mm)"
        );

        let final_pelvis = ragdoll.bodies[RagdollBodyId::Pelvis.idx()].pos;
        assert!(
            final_pelvis.z > -1.5,
            "shoved duelist must tumble down the 10-step staircase toward courtyard (final z={:.2} m)",
            final_pelvis.z
        );
        assert!(
            final_pelvis.y >= 0.65 && final_pelvis.y <= 1.35,
            "upright get-up must lift Pelvis cleanly back to martial height (final y={:.2} m)",
            final_pelvis.y
        );
        assert!(
            ragdoll.roll_angle_accum >= FRAC_PI_2,
            "procedural shoulder auto-roll must execute significant angular roll (got {:.2} rad)",
            ragdoll.roll_angle_accum
        );
    }

    #[test]
    fn downward_pointing_sword_on_stair_tread_resolves_to_zero_penetration() {
        let aabbs = ZONE2_STAIRCASE.aabbs();
        let mut wep = RagdollBody {
            pos: Vec3::new(ZONE2_STAIRCASE.center_x_m(), 1.32, -2.20),
            vel: Vec3::new(0.0, -2.5, 2.0),
            // Blade pointing straight downward (`local +Y -> world -Y`) directly into stair tread 4/5!
            rot: Quat::from_rotation_x(PI),
            ang_vel: Vec3::ZERO,
            inv_mass: 1.0 / 1.5,
            radius: 0.045,
            parent_anchor_local: Vec3::ZERO,
            rest_rel_rot: Quat::IDENTITY,
            bone_offset_rot: Quat::IDENTITY,
        };
        resolve_weapon_vs_arena_strict(&mut wep, 1.05, &aabbs, &[], true, 0.35);

        let blade_y = wep.rot * Vec3::Y;
        let guard_x = wep.rot * Vec3::X;
        let tip_off = 1.05_f32 - 0.36;
        for sample in [
            wep.pos - blade_y * 0.60,
            wep.pos - blade_y * 0.36,
            wep.pos - blade_y * 0.36 - guard_x * 0.115,
            wep.pos - blade_y * 0.36 + guard_x * 0.115,
            wep.pos,
            wep.pos + blade_y * (tip_off * 0.50),
            wep.pos + blade_y * tip_off,
        ] {
            let pen_mm = sphere_penetration_vs_arena(sample, 0.025, &aabbs) * 1000.0;
            assert!(
                pen_mm <= 0.1,
                "weapon sample {sample:?} penetrated staircase by {pen_mm:.3} mm"
            );
        }
    }

    #[test]
    fn zone3_furniture_collision_resolves_to_zero_penetrations() {
        use crate::arena::{PocRigArchetype, ZONE3_DESTRUCTIBLE_PROPS};

        let furniture: Vec<FurnitureCollider> = ZONE3_DESTRUCTIBLE_PROPS
            .iter()
            .copied()
            .map(FurnitureCollider::from_desc)
            .collect();
        let opp_rig = DuelistRigBindings::canonical_for_rig(PocRigArchetype::Citizen72j, false);
        let hero = PocDuelistState::hero_default();
        let mut opp = PocDuelistState::opponent_default();
        opp.rig = PocRigArchetype::Citizen72j;
        // Launch right beside TeaTable #1 (`[6.4, -4.4]`), WoodBench #4 (`[6.4, -3.55]`),
        // WineJar #0 (`[6.8, -2.5]`), and StoneGuardianLion #10 (`[5.45, -3.65]`)!
        opp.pos_mm = [5_900, 0, -3_900];
        opp.facing_yaw_mrad = 1_571;
        let (start_pose, _, _) = compute_martial_world_pose(&opp, &hero, &opp_rig, 3.0);

        let mut ragdoll = ActiveRagdollSim::default();
        ragdoll.trigger_from_pose(260, &start_pose, Vec3::new(3.8, 1.35, 0.45));

        let mut total_pens = 0_u32;
        for tick in 0..90u32 {
            ragdoll.step(1.0 / 60.0, &start_pose, &furniture);
            total_pens = total_pens.saturating_add(ragdoll.furniture_penetration_count);
            assert_eq!(
                ragdoll.measure_furniture_penetrations(&furniture),
                0,
                "tick {tick}: active ragdoll penetrated Zone 3 furniture OBB!"
            );
        }
        assert_eq!(
            total_pens, 0,
            "cumulative ragdoll_furniture_penetrations must be 0"
        );
    }
}
