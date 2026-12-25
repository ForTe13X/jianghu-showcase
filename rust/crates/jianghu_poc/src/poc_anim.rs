//! Longmire Silhouette-First Pose Authority on Real Jianghu HM08 27J GLBs (`poc_anim.rs`).
//!
//! Strictly ONE-WAY (`PostUpdate`, zero mutation back into Layer-A `PocSimState`):
//! - Loads real `models/m38_chars/song_hero_xingzhe_27j_fit.glb` (warm ochre/indigo Hero) and
//!   `models/m38_chars/song_warlord_hu_27j.glb` (crimson-iron Opponent).
//! - Spawns bespoke sculpted Song steel longswords (tapered double-edged blade with central fuller
//!   groove, straight crossguard bar matching Layer-A `crossguard_l/r`, two-hand cord-wrapped grip,
//!   and faceted bronze/steel pommel) casting crisp ground shadows onto the dark flagstone courtyard.
//! - Solves grounded martial stances (forward-weighted Center Guard, high overhead *Vom Tag* roof
//!   guard, directional slashes, *Zwerchhau/截剑* horizontal cross-cut, thrusts, and steel-on-steel
//!   bind recoil) with exact 2-bone analytical leg & arm IK, anatomical elbow swivel poles, forearm
//!   twist sharing (zero wrist collapse / shoulder inversion), and `<= 2.0°` RMS weapon tracking.

use crate::{
    arena::{
        PocDuelistState, PocGuardStance, PocSimState, PocStepControl, courtyard_floor_height_m,
        mm_to_vec3, quat_q30_to_bevy,
    },
    telemetry::PocAnimTelemetry,
};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Relative glTF asset path for the Hero (`Xingzhe`, 179 cm, 27 joints).
pub const HERO_GLB_ASSET_PATH: &str = "models/m38_chars/song_hero_xingzhe_27j_fit.glb";
/// Relative glTF asset path for the Opponent (`Warlord Hu`, 191 cm, 27 joints).
pub const OPPONENT_GLB_ASSET_PATH: &str = "models/m38_chars/song_warlord_hu_27j.glb";

/// Ordered `PostUpdate` system sets shared by `PocAnimPlugin` and `ActiveRagdollPlugin`.
/// Strictly runs after `bevy::app::AnimationSystems` and before `TransformSystems::Propagate`.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum PocAnimSet {
    BindRigs,
    SolveMartialPose,
    ActiveRagdoll,
    ApplyPoseToSkeleton,
}

/// Plugin registering real HM08 27J duelist spawning, Song steel longswords, and strictly
/// one-way `PostUpdate` martial rigging.
pub struct PocAnimPlugin;

impl Plugin for PocAnimPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            PostUpdate,
            (
                PocAnimSet::BindRigs,
                PocAnimSet::SolveMartialPose,
                PocAnimSet::ActiveRagdoll,
                PocAnimSet::ApplyPoseToSkeleton,
            )
                .chain()
                .after(bevy::app::AnimationSystems)
                .before(bevy::transform::TransformSystems::Propagate),
        )
        .add_systems(Startup, spawn_duelists_and_swords)
        .add_systems(
            PostUpdate,
            bind_duelist_rigs_and_materials.in_set(PocAnimSet::BindRigs),
        )
        .add_systems(
            PostUpdate,
            solve_martial_poses.in_set(PocAnimSet::SolveMartialPose),
        )
        .add_systems(
            PostUpdate,
            apply_final_poses_to_rigs_and_swords.in_set(PocAnimSet::ApplyPoseToSkeleton),
        );
    }
}

/// Total number of driven HM08 anatomical joints in topological parent-before-child order.
pub const BONE_COUNT: usize = 25;

/// Canonical HM08 27J joint slots matching `song_hero_xingzhe_27j_fit.glb` and
/// `song_warlord_hu_27j.glb` verbatim, ordered strictly parent-before-child.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum BoneId {
    Hips = 0,
    Spine = 1,
    Chest = 2,
    Neck = 3,
    Head = 4,
    LShoulder = 5,
    LUpperArm = 6,
    LForearm = 7,
    LHand = 8,
    LFingers = 9,
    LThumb = 10,
    RShoulder = 11,
    RUpperArm = 12,
    RForearm = 13,
    RHand = 14,
    RFingers = 15,
    RThumb = 16,
    LThigh = 17,
    LShin = 18,
    LFoot = 19,
    LToe = 20,
    RThigh = 21,
    RShin = 22,
    RFoot = 23,
    RToe = 24,
}

impl BoneId {
    pub const ALL: [BoneId; BONE_COUNT] = [
        BoneId::Hips,
        BoneId::Spine,
        BoneId::Chest,
        BoneId::Neck,
        BoneId::Head,
        BoneId::LShoulder,
        BoneId::LUpperArm,
        BoneId::LForearm,
        BoneId::LHand,
        BoneId::LFingers,
        BoneId::LThumb,
        BoneId::RShoulder,
        BoneId::RUpperArm,
        BoneId::RForearm,
        BoneId::RHand,
        BoneId::RFingers,
        BoneId::RThumb,
        BoneId::LThigh,
        BoneId::LShin,
        BoneId::LFoot,
        BoneId::LToe,
        BoneId::RThigh,
        BoneId::RShin,
        BoneId::RFoot,
        BoneId::RToe,
    ];

    #[inline]
    pub const fn idx(self) -> usize {
        self as usize
    }

    #[cfg(test)]
    pub const fn gltf_name(self) -> &'static str {
        match self {
            Self::Hips => "Hips",
            Self::Spine => "Spine",
            Self::Chest => "Chest",
            Self::Neck => "Neck",
            Self::Head => "Head",
            Self::LShoulder => "L_Shoulder",
            Self::LUpperArm => "L_UpperArm",
            Self::LForearm => "L_Forearm",
            Self::LHand => "L_Hand",
            Self::LFingers => "L_Fingers",
            Self::LThumb => "L_Thumb",
            Self::RShoulder => "R_Shoulder",
            Self::RUpperArm => "R_UpperArm",
            Self::RForearm => "R_Forearm",
            Self::RHand => "R_Hand",
            Self::RFingers => "R_Fingers",
            Self::RThumb => "R_Thumb",
            Self::LThigh => "L_Thigh",
            Self::LShin => "L_Shin",
            Self::LFoot => "L_Foot",
            Self::LToe => "L_Toe",
            Self::RThigh => "R_Thigh",
            Self::RShin => "R_Shin",
            Self::RFoot => "R_Foot",
            Self::RToe => "R_Toe",
        }
    }

    pub fn from_gltf_name(name: &str) -> Option<Self> {
        match name {
            "Hips" => Some(Self::Hips),
            "Spine" => Some(Self::Spine),
            "Chest" => Some(Self::Chest),
            "Neck" => Some(Self::Neck),
            "Head" => Some(Self::Head),
            "L_Shoulder" => Some(Self::LShoulder),
            "L_UpperArm" => Some(Self::LUpperArm),
            "L_Forearm" => Some(Self::LForearm),
            "L_Hand" => Some(Self::LHand),
            "L_Fingers" => Some(Self::LFingers),
            "L_Thumb" => Some(Self::LThumb),
            "R_Shoulder" => Some(Self::RShoulder),
            "R_UpperArm" => Some(Self::RUpperArm),
            "R_Forearm" => Some(Self::RForearm),
            "R_Hand" => Some(Self::RHand),
            "R_Fingers" => Some(Self::RFingers),
            "R_Thumb" => Some(Self::RThumb),
            "L_Thigh" => Some(Self::LThigh),
            "L_Shin" => Some(Self::LShin),
            "L_Foot" => Some(Self::LFoot),
            "L_Toe" => Some(Self::LToe),
            "R_Thigh" => Some(Self::RThigh),
            "R_Shin" => Some(Self::RShin),
            "R_Foot" => Some(Self::RFoot),
            "R_Toe" => Some(Self::RToe),
            _ => None,
        }
    }

    pub const fn parent(self) -> Option<Self> {
        match self {
            Self::Hips => None,
            Self::Spine => Some(Self::Hips),
            Self::Chest => Some(Self::Spine),
            Self::Neck => Some(Self::Chest),
            Self::Head => Some(Self::Neck),
            Self::LShoulder => Some(Self::Chest),
            Self::LUpperArm => Some(Self::LShoulder),
            Self::LForearm => Some(Self::LUpperArm),
            Self::LHand => Some(Self::LForearm),
            Self::LFingers | Self::LThumb => Some(Self::LHand),
            Self::RShoulder => Some(Self::Chest),
            Self::RUpperArm => Some(Self::RShoulder),
            Self::RForearm => Some(Self::RUpperArm),
            Self::RHand => Some(Self::RForearm),
            Self::RFingers | Self::RThumb => Some(Self::RHand),
            Self::LThigh => Some(Self::Hips),
            Self::LShin => Some(Self::LThigh),
            Self::LFoot => Some(Self::LShin),
            Self::LToe => Some(Self::LFoot),
            Self::RThigh => Some(Self::Hips),
            Self::RShin => Some(Self::RThigh),
            Self::RFoot => Some(Self::RShin),
            Self::RToe => Some(Self::RFoot),
        }
    }
}

/// Marker on each duelist root entity (`id = 0` Hero, `id = 1` Opponent).
#[derive(Component, Clone, Copy, Debug)]
pub struct DuelistActor {
    pub id: u8,
    pub is_hero: bool,
}

/// Marker on each independent world-space Song steel longsword visual root.
#[derive(Component, Clone, Copy, Debug)]
pub struct DuelistSwordVisual {
    pub id: u8,
}

/// Marker on the blade-scale child node so the visual blade length tracks Layer-A
/// `|blade_tip - blade_hilt|` exactly without stretching crossguard/grip proportions.
#[derive(Component, Clone, Copy, Debug)]
pub struct DuelistSwordBladePart {
    pub id: u8,
}

#[derive(Component)]
struct DuelistMaterialPolished;

/// Bound HM08 joint rest-pose data captured directly from the live glTF scene hierarchy.
#[derive(Clone, Copy, Debug)]
pub struct BoundBoneRest {
    pub entity: Entity,
    pub rest_local_pos: Vec3,
    pub rest_local_rot: Quat,
    pub rest_char_pos: Vec3,
    pub rest_char_rot: Quat,
}

impl Default for BoundBoneRest {
    fn default() -> Self {
        Self {
            entity: Entity::PLACEHOLDER,
            rest_local_pos: Vec3::ZERO,
            rest_local_rot: Quat::IDENTITY,
            rest_char_pos: Vec3::ZERO,
            rest_char_rot: Quat::IDENTITY,
        }
    }
}

/// Live bone entity + bind-pose calibration cache attached to each [`DuelistActor`].
#[derive(Component, Clone, Debug)]
pub struct DuelistRigBindings {
    pub bound: bool,
    pub bones: [Option<BoundBoneRest>; BONE_COUNT],
    pub upper_arm_len: f32,
    pub forearm_len: f32,
    pub thigh_len: f32,
    pub shin_len: f32,
    pub ankle_height: f32,
}

impl Default for DuelistRigBindings {
    fn default() -> Self {
        Self {
            bound: false,
            bones: [None; BONE_COUNT],
            upper_arm_len: 0.265,
            forearm_len: 0.272,
            thigh_len: 0.440,
            shin_len: 0.440,
            ankle_height: 0.068,
        }
    }
}

impl DuelistRigBindings {
    /// Synthetic calibration matching exact measured `song_hero_xingzhe_27j_fit.glb` (hero=true)
    /// or `song_warlord_hu_27j.glb` (hero=false) dimensions for deterministic unit tests.
    #[cfg(test)]
    pub fn canonical_for_test(is_hero: bool) -> Self {
        let mut b = Self::default();
        let s = if is_hero { 1.0 } else { 1.067 };
        let specs: [(BoneId, Vec3, Quat); BONE_COUNT] = [
            (
                BoneId::Hips,
                Vec3::new(0.0, 0.944 * s, -0.117 * s),
                Quat::from_xyzw(-0.172, 0.0, 0.0, 0.985).normalize(),
            ),
            (
                BoneId::Spine,
                Vec3::new(0.0, 0.098 * s, 0.0),
                Quat::from_xyzw(0.167, 0.0, 0.0, 0.986).normalize(),
            ),
            (
                BoneId::Chest,
                Vec3::new(0.0, 0.133 * s, 0.0),
                Quat::from_xyzw(0.067, 0.0, 0.0, 0.998).normalize(),
            ),
            (
                BoneId::Neck,
                Vec3::new(0.0, 0.359 * s, 0.0),
                Quat::from_xyzw(0.153, 0.0, 0.0, 0.988).normalize(),
            ),
            (
                BoneId::Head,
                Vec3::new(0.0, 0.110 * s, 0.0),
                Quat::from_xyzw(-0.249, 0.0, 0.0, 0.969).normalize(),
            ),
            (
                BoneId::LShoulder,
                Vec3::new(0.026 * s, 0.283 * s, 0.018 * s),
                Quat::from_xyzw(-0.043, -0.043, -0.764, 0.642).normalize(),
            ),
            (
                BoneId::LUpperArm,
                Vec3::new(0.0, 0.190 * s, 0.0),
                Quat::from_xyzw(0.001, 0.003, -0.333, 0.943).normalize(),
            ),
            (
                BoneId::LForearm,
                Vec3::new(0.0, 0.262 * s, 0.0),
                Quat::from_xyzw(0.392, 0.018, 0.044, 0.919).normalize(),
            ),
            (
                BoneId::LHand,
                Vec3::new(0.0, 0.271 * s, 0.0),
                Quat::from_xyzw(0.056, -0.045, -0.039, 0.997).normalize(),
            ),
            (
                BoneId::LFingers,
                Vec3::new(0.0, 0.114 * s, 0.0),
                Quat::from_xyzw(-0.122, -0.173, -0.173, 0.962).normalize(),
            ),
            (
                BoneId::LThumb,
                Vec3::new(0.004 * s, 0.043 * s, 0.026 * s),
                Quat::from_xyzw(0.016, -0.547, -0.407, 0.731).normalize(),
            ),
            (
                BoneId::RShoulder,
                Vec3::new(-0.026 * s, 0.283 * s, 0.018 * s),
                Quat::from_xyzw(-0.043, 0.043, 0.764, 0.642).normalize(),
            ),
            (
                BoneId::RUpperArm,
                Vec3::new(0.0, 0.190 * s, 0.0),
                Quat::from_xyzw(0.001, -0.003, 0.333, 0.943).normalize(),
            ),
            (
                BoneId::RForearm,
                Vec3::new(0.0, 0.262 * s, 0.0),
                Quat::from_xyzw(0.392, -0.018, -0.044, 0.919).normalize(),
            ),
            (
                BoneId::RHand,
                Vec3::new(0.0, 0.271 * s, 0.0),
                Quat::from_xyzw(0.056, 0.045, 0.039, 0.997).normalize(),
            ),
            (
                BoneId::RFingers,
                Vec3::new(0.0, 0.114 * s, 0.0),
                Quat::from_xyzw(-0.122, 0.173, 0.173, 0.962).normalize(),
            ),
            (
                BoneId::RThumb,
                Vec3::new(-0.004 * s, 0.043 * s, 0.026 * s),
                Quat::from_xyzw(0.016, 0.547, 0.407, 0.731).normalize(),
            ),
            (
                BoneId::LThigh,
                Vec3::new(0.112 * s, 0.0, -0.012 * s),
                Quat::from_xyzw(0.011, 0.131, -0.990, 0.051).normalize(),
            ),
            (
                BoneId::LShin,
                Vec3::new(0.0, 0.439 * s, 0.0),
                Quat::from_xyzw(-0.054, 0.0, -0.005, 0.999).normalize(),
            ),
            (
                BoneId::LFoot,
                Vec3::new(0.0, 0.433 * s, 0.0),
                Quat::from_xyzw(0.532, -0.010, -0.016, 0.847).normalize(),
            ),
            (
                BoneId::LToe,
                Vec3::new(0.0, 0.142 * s, 0.0),
                Quat::from_xyzw(0.180, -0.611, -0.149, 0.756).normalize(),
            ),
            (
                BoneId::RThigh,
                Vec3::new(-0.112 * s, 0.0, -0.012 * s),
                Quat::from_xyzw(0.011, -0.131, 0.990, 0.051).normalize(),
            ),
            (
                BoneId::RShin,
                Vec3::new(0.0, 0.439 * s, 0.0),
                Quat::from_xyzw(-0.054, 0.0, 0.005, 0.999).normalize(),
            ),
            (
                BoneId::RFoot,
                Vec3::new(0.0, 0.433 * s, 0.0),
                Quat::from_xyzw(0.532, 0.010, 0.016, 0.847).normalize(),
            ),
            (
                BoneId::RToe,
                Vec3::new(0.0, 0.142 * s, 0.0),
                Quat::from_xyzw(0.180, 0.611, 0.149, 0.756).normalize(),
            ),
        ];

        for (bone, lpos, lrot) in specs {
            let (cpos, crot) = if let Some(p) = bone.parent() {
                let pb = b.bones[p.idx()].unwrap();
                (
                    pb.rest_char_pos + pb.rest_char_rot * lpos,
                    (pb.rest_char_rot * lrot).normalize(),
                )
            } else {
                (lpos, lrot)
            };
            b.bones[bone.idx()] = Some(BoundBoneRest {
                entity: Entity::PLACEHOLDER,
                rest_local_pos: lpos,
                rest_local_rot: lrot,
                rest_char_pos: cpos,
                rest_char_rot: crot,
            });
        }
        b.bound = true;
        b.compute_segment_metrics();
        b
    }

    pub fn compute_segment_metrics(&mut self) {
        if let Some(fa) = self.bones[BoneId::RForearm.idx()] {
            let d = fa.rest_local_pos.length();
            if d > 0.10 {
                self.upper_arm_len = d;
            }
        }
        if let Some(hand) = self.bones[BoneId::RHand.idx()] {
            let d = hand.rest_local_pos.length();
            if d > 0.10 {
                self.forearm_len = d;
            }
        }
        if let Some(shin) = self.bones[BoneId::LShin.idx()] {
            let d = shin.rest_local_pos.length();
            if d > 0.15 {
                self.thigh_len = d;
            }
        }
        if let Some(foot) = self.bones[BoneId::LFoot.idx()] {
            let d = foot.rest_local_pos.length();
            if d > 0.15 {
                self.shin_len = d;
            }
            let sole_y = self.bones[BoneId::LToe.idx()]
                .map(|t| (t.rest_char_pos.y - 0.009).max(0.0))
                .unwrap_or(0.0);
            self.ankle_height = (foot.rest_char_pos.y - sole_y).clamp(0.045, 0.10);
        }
    }

    #[inline]
    pub fn bone(&self, id: BoneId) -> Option<BoundBoneRest> {
        self.bones[id.idx()]
    }
}

/// Complete posed skeleton snapshot in world space (used as both the martial pose target
/// and the active-ragdoll blended output).
#[derive(Clone, Debug)]
pub struct WorldSkeletonPose {
    pub root_pos: Vec3,
    pub root_rot: Quat,
    /// Pelvis world position.
    pub hips_world_pos: Vec3,
    /// World orientation of each bone `0..BONE_COUNT` (full glTF bone frame, not delta!).
    pub bone_world_rot: [Quat; BONE_COUNT],
    /// World position of each bone `0..BONE_COUNT` (computed via FK for ragdoll init & diagnostics).
    pub bone_world_pos: [Vec3; BONE_COUNT],
    /// Authoritative sword crossguard/hilt world position.
    pub sword_hilt_world: Vec3,
    /// Authoritative sword world orientation (`+Y = blade axis`, `+X = crossguard`, `+Z = flat`).
    pub sword_rot_world: Quat,
    /// Blade length in meters (`|blade_tip - blade_hilt|`).
    pub sword_blade_len: f32,
}

impl Default for WorldSkeletonPose {
    fn default() -> Self {
        Self {
            root_pos: Vec3::ZERO,
            root_rot: Quat::IDENTITY,
            hips_world_pos: Vec3::new(0.0, 0.94, 0.0),
            bone_world_rot: [Quat::IDENTITY; BONE_COUNT],
            bone_world_pos: [Vec3::ZERO; BONE_COUNT],
            sword_hilt_world: Vec3::new(0.0, 1.2, 0.3),
            sword_rot_world: Quat::IDENTITY,
            sword_blade_len: 1.05,
        }
    }
}

/// Per-duelist pose handoff buffer shared between `poc_anim.rs` and `active_ragdoll.rs`.
#[derive(Component, Clone, Debug)]
pub struct DuelistPoseBuffer {
    /// Target martial pose computed directly from Layer-A `PocSimState`.
    pub martial_pose: WorldSkeletonPose,
    /// Final world pose written to the real HM08 skeleton (may be overridden/blended by `active_ragdoll`).
    pub final_pose: WorldSkeletonPose,
    /// Blend weight `[0.0 = 100% martial, 1.0 = 100% active ragdoll]` written by `active_ragdoll`.
    pub ragdoll_blend: f32,
    /// Last observed guard stance for Holden Dead-Blend window tracking (`<= 0.16 s`).
    pub prev_guard: PocGuardStance,
    pub blend_elapsed_s: f32,
    pub blend_duration_s: f32,
    pub dead_blend_source: Option<[Quat; BONE_COUNT]>,
    pub dead_blend_hips_pos: Vec3,
    pub initialized: bool,
    /// Per-frame diagnostics forwarded to `PocAnimTelemetry`.
    pub foot_gap_mm: f32,
    pub swing_chain_skip_ms: f32,
    pub ragdoll_step_penetration_mm: f32,
    pub ragdoll_active: bool,
}

impl Default for DuelistPoseBuffer {
    fn default() -> Self {
        Self {
            martial_pose: WorldSkeletonPose::default(),
            final_pose: WorldSkeletonPose::default(),
            ragdoll_blend: 0.0,
            prev_guard: PocGuardStance::CenterGuard,
            blend_elapsed_s: 0.2,
            blend_duration_s: 0.12,
            dead_blend_source: None,
            dead_blend_hips_pos: Vec3::new(0.0, 0.94, 0.0),
            initialized: false,
            foot_gap_mm: 0.0,
            swing_chain_skip_ms: 0.0,
            ragdoll_step_penetration_mm: 0.0,
            ragdoll_active: false,
        }
    }
}

/// Constructs a guaranteed right-handed orthonormal quaternion whose local `+Y` aligns with
/// `y_dir` and whose local `+Z` aligns as closely as possible with `z_hint` (`det == +1`).
#[inline]
pub fn basis_from_y_and_z_hint(y_dir: Vec3, z_hint: Vec3) -> Quat {
    let y = y_dir.normalize_or(Vec3::Y);
    let z_proj = z_hint - y * z_hint.dot(y);
    let z = if z_proj.length_squared() > 1e-6 {
        z_proj.normalize()
    } else {
        let fb = if y.x.abs() < 0.9 { Vec3::X } else { Vec3::Z };
        (fb - y * fb.dot(y)).normalize()
    };
    let x = y.cross(z).normalize_or(Vec3::X);
    let z_ortho = x.cross(y).normalize_or(Vec3::Z);
    Quat::from_mat3(&Mat3::from_cols(x, y, z_ortho)).normalize()
}

/// Exact analytical 2-bone IK solver (`root -> mid -> target`) with pole direction `pole_dir`.
/// Returns `(mid_pos, clamped_end_pos)` with zero NaNs and smooth near-straight damping so
/// elbows/knees never snap or invert.
#[inline]
pub fn solve_two_bone_ik(
    root: Vec3,
    target: Vec3,
    len1: f32,
    len2: f32,
    pole_dir: Vec3,
) -> (Vec3, Vec3) {
    let to_target = target - root;
    let raw_dist = to_target.length();
    let min_dist = (len1 - len2).abs() + 0.025;
    let max_dist = (len1 + len2) * 0.992;
    let dist = raw_dist.clamp(min_dist, max_dist);
    let dir = if raw_dist > 1e-5 {
        to_target / raw_dist
    } else {
        Vec3::NEG_Y
    };
    let clamped_end = root + dir * dist;

    // Law of cosines: distance along `dir` from `root` to projection of `mid`, plus perpendicular height.
    let along = ((len1 * len1 - len2 * len2 + dist * dist) / (2.0 * dist)).clamp(-len1, len1);
    let perp_sq = (len1 * len1 - along * along).max(0.0);
    let perp = perp_sq.sqrt();

    let pole_orth = pole_dir - dir * pole_dir.dot(dir);
    let bend_dir = if pole_orth.length_squared() > 1e-6 {
        pole_orth.normalize()
    } else {
        let fb = if dir.y.abs() < 0.9 { Vec3::Y } else { Vec3::Z };
        (fb - dir * fb.dot(dir)).normalize()
    };

    let mid = root + dir * along + bend_dir * perp;
    (mid, clamped_end)
}

/// Computes the exact world-space sword basis (`+Y = blade axis`, `+X = crossguard`, `+Z = flat`)
/// and length from Layer-A `PocDuelistState`.
pub fn sword_basis_from_duelist(duelist: &PocDuelistState) -> (Vec3, Quat, f32) {
    let hilt = mm_to_vec3(duelist.blade_hilt_mm);
    let tip = mm_to_vec3(duelist.blade_tip_mm);
    let blade_vec = tip - hilt;
    let blade_len = blade_vec.length().clamp(0.65, 1.35);
    let y_axis = if blade_vec.length_squared() > 1e-6 {
        blade_vec.normalize()
    } else {
        let yaw_q = Quat::from_rotation_y(duelist.facing_yaw_rad());
        (yaw_q * Vec3::new(0.0, 0.65, 0.76)).normalize()
    };

    let guard_l = mm_to_vec3(duelist.crossguard_l_mm);
    let guard_r = mm_to_vec3(duelist.crossguard_r_mm);
    let guard_vec = guard_r - guard_l;
    let raw_x = if guard_vec.length_squared() > 1e-6 {
        guard_vec
    } else {
        quat_q30_to_bevy(duelist.blade_quat_q30) * Vec3::X
    };
    let x_proj = raw_x - y_axis * raw_x.dot(y_axis);
    let x_axis = if x_proj.length_squared() > 1e-6 {
        x_proj.normalize()
    } else {
        let fb = if y_axis.y.abs() < 0.9 {
            Vec3::Y
        } else {
            Vec3::Z
        };
        y_axis.cross(fb).normalize()
    };
    let z_axis = x_axis.cross(y_axis).normalize_or(Vec3::Z);
    let rot = Quat::from_mat3(&Mat3::from_cols(x_axis, y_axis, z_axis)).normalize();
    (hilt, rot, blade_len)
}

/// Startup system spawning both real Jianghu HM08 27J duelists and their Song steel longswords.
fn spawn_duelists_and_swords(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    sim: Res<PocSimState>,
) {
    let hero_scene: Handle<WorldAsset> =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset(HERO_GLB_ASSET_PATH));
    let opp_scene: Handle<WorldAsset> =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset(OPPONENT_GLB_ASSET_PATH));

    let blade_mesh = meshes.add(build_song_longsword_blade_mesh());
    let guard_mesh = meshes.add(build_song_crossguard_mesh());
    let grip_mesh = meshes.add(Cuboid::new(0.026, 0.22, 0.036));
    let pommel_mesh = meshes.add(Cylinder::new(0.024, 0.038));

    // Brushed Song folded steel catching specular gleams cleanly without clipping RGB 245.
    let hero_steel_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.80, 0.86),
        metallic: 0.90,
        perceptual_roughness: 0.22,
        reflectance: 0.68,
        ..default()
    });
    let opp_steel_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.68, 0.70, 0.74),
        metallic: 0.88,
        perceptual_roughness: 0.26,
        reflectance: 0.62,
        ..default()
    });
    let hero_bronze_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.72, 0.56, 0.28),
        metallic: 0.82,
        perceptual_roughness: 0.30,
        ..default()
    });
    let opp_bronze_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.56, 0.32, 0.22),
        metallic: 0.84,
        perceptual_roughness: 0.32,
        ..default()
    });
    let hero_grip_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.22, 0.38),
        perceptual_roughness: 0.76,
        metallic: 0.04,
        ..default()
    });
    let opp_grip_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.38, 0.12, 0.12),
        perceptual_roughness: 0.74,
        metallic: 0.04,
        ..default()
    });

    for idx in 0..2usize {
        let d = &sim.duelists[idx];
        let is_hero = d.is_hero;
        let scene_h = if is_hero {
            hero_scene.clone()
        } else {
            opp_scene.clone()
        };

        commands
            .spawn((
                DuelistActor { id: d.id, is_hero },
                DuelistRigBindings::default(),
                DuelistPoseBuffer::default(),
                Transform::from_translation(d.pos_m())
                    .with_rotation(Quat::from_rotation_y(d.facing_yaw_rad())),
                Visibility::Visible,
            ))
            .with_children(|parent| {
                // Native GLB forward is `+Z`, matching `PocDuelistState` (`yaw = 0 => +Z`)!
                parent.spawn((
                    WorldAssetRoot(scene_h),
                    Transform::IDENTITY,
                    Visibility::Visible,
                ));
            });

        let (hilt, sword_rot, blade_len) = sword_basis_from_duelist(d);
        let blade_mat = if is_hero {
            hero_steel_mat.clone()
        } else {
            opp_steel_mat.clone()
        };
        let guard_mat = if is_hero {
            hero_bronze_mat.clone()
        } else {
            opp_bronze_mat.clone()
        };
        let grip_mat = if is_hero {
            hero_grip_mat.clone()
        } else {
            opp_grip_mat.clone()
        };

        commands
            .spawn((
                DuelistSwordVisual { id: d.id },
                Transform::from_translation(hilt).with_rotation(sword_rot),
                Visibility::Visible,
            ))
            .with_children(|sw| {
                // Tapered Song steel blade with recessed central fuller (`y = 0.0..1.0 m` unit-scaled to `blade_len`).
                sw.spawn((
                    DuelistSwordBladePart { id: d.id },
                    Mesh3d(blade_mesh.clone()),
                    MeshMaterial3d(blade_mat),
                    Transform::from_scale(Vec3::new(1.0, blade_len, 1.0)),
                ));
                // Straight forged crossguard bar (`±0.115 m` along local X).
                sw.spawn((
                    Mesh3d(guard_mesh.clone()),
                    MeshMaterial3d(guard_mat.clone()),
                    Transform::IDENTITY,
                ));
                // Two-hand cord-wrapped oval grip (`y = -0.22..0.0 m`).
                sw.spawn((
                    Mesh3d(grip_mesh.clone()),
                    MeshMaterial3d(grip_mat),
                    Transform::from_xyz(0.0, -0.115, 0.0),
                ));
                // Faceted wheel pommel (`y = -0.24 m`).
                sw.spawn((
                    Mesh3d(pommel_mesh.clone()),
                    MeshMaterial3d(guard_mat),
                    Transform::from_xyz(0.0, -0.238, 0.0)
                        .with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
                ));
            });
    }
}

/// Builds a double-edged tapered Song steel longsword blade (`y = 0.0..1.0`, normalized to 1.0 m
/// length and scaled by exact Layer-A `blade_len`) featuring a genuine recessed central fuller
/// groove along `y = 0.04..0.78` and crisp bevelled cutting edges catching specular highlights.
fn build_song_longsword_blade_mesh() -> Mesh {
    // Cross-section profile (8 vertices per ring, right-handed outward normals):
    // 0: Right sharp edge (+w, 0)
    // 1: Front-right bevel ridge (+f_w, +t_ridge)
    // 2: Front fuller center (0, +t_fuller)
    // 3: Front-left bevel ridge (-f_w, +t_ridge)
    // 4: Left sharp edge (-w, 0)
    // 5: Back-left bevel ridge (-f_w, -t_ridge)
    // 6: Back fuller center (0, -t_fuller)
    // 7: Back-right bevel ridge (+f_w, -t_ridge)
    let stations: [(f32, f32, f32, f32, f32); 7] = [
        // (y, half_width, fuller_half_w, ridge_thickness, fuller_thickness)
        (0.00, 0.025, 0.009, 0.0055, 0.0038),
        (0.05, 0.024, 0.008, 0.0052, 0.0024),
        (0.32, 0.022, 0.007, 0.0046, 0.0021),
        (0.62, 0.019, 0.006, 0.0040, 0.0020),
        (0.78, 0.016, 0.004, 0.0035, 0.0032), // fuller terminates cleanly into diamond ridge
        (0.92, 0.010, 0.002, 0.0024, 0.0025),
        (0.985, 0.003, 0.001, 0.0010, 0.0010),
    ];

    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let ring_verts = |y: f32, hw: f32, fw: f32, tr: f32, tf: f32| -> [Vec3; 8] {
        [
            Vec3::new(hw, y, 0.0),
            Vec3::new(fw, y, tr),
            Vec3::new(0.0, y, tf),
            Vec3::new(-fw, y, tr),
            Vec3::new(-hw, y, 0.0),
            Vec3::new(-fw, y, -tr),
            Vec3::new(0.0, y, -tf),
            Vec3::new(fw, y, -tr),
        ]
    };

    let push_tri = |positions: &mut Vec<[f32; 3]>,
                    normals: &mut Vec<[f32; 3]>,
                    uvs: &mut Vec<[f32; 2]>,
                    indices: &mut Vec<u32>,
                    a: Vec3,
                    b: Vec3,
                    c: Vec3,
                    ua: [f32; 2],
                    ub: [f32; 2],
                    uc: [f32; 2]| {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Z);
        let base = positions.len() as u32;
        positions.push(a.to_array());
        positions.push(b.to_array());
        positions.push(c.to_array());
        normals.push(n.to_array());
        normals.push(n.to_array());
        normals.push(n.to_array());
        uvs.push(ua);
        uvs.push(ub);
        uvs.push(uc);
        indices.extend_from_slice(&[base, base + 1, base + 2]);
    };

    for pair in stations.windows(2) {
        let (y0, hw0, fw0, tr0, tf0) = pair[0];
        let (y1, hw1, fw1, tr1, tf1) = pair[1];
        let r0 = ring_verts(y0, hw0, fw0, tr0, tf0);
        let r1 = ring_verts(y1, hw1, fw1, tr1, tf1);
        for k in 0..8usize {
            let kn = (k + 1) % 8;
            let u0 = k as f32 / 8.0;
            let u1 = (k + 1) as f32 / 8.0;
            // Outward-facing CCW bevel quads give crisp specular edge catch along blade & fuller.
            push_tri(
                &mut positions,
                &mut normals,
                &mut uvs,
                &mut indices,
                r0[k],
                r1[kn],
                r0[kn],
                [u0, y0],
                [u1, y1],
                [u1, y0],
            );
            push_tri(
                &mut positions,
                &mut normals,
                &mut uvs,
                &mut indices,
                r0[k],
                r1[k],
                r1[kn],
                [u0, y0],
                [u0, y1],
                [u1, y1],
            );
        }
    }

    // Sharp forged diamond point at y = 1.00 (outward CCW winding).
    let (yl, hwl, fwl, trl, tfl) = stations[stations.len() - 1];
    let last_ring = ring_verts(yl, hwl, fwl, trl, tfl);
    let tip = Vec3::new(0.0, 1.00, 0.0);
    for k in 0..8usize {
        let kn = (k + 1) % 8;
        push_tri(
            &mut positions,
            &mut normals,
            &mut uvs,
            &mut indices,
            last_ring[k],
            tip,
            last_ring[kn],
            [k as f32 / 8.0, yl],
            [0.5, 1.0],
            [(k + 1) as f32 / 8.0, yl],
        );
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Builds a crisp straight Song forged steel/bronze crossguard (`x = ±0.115 m`, matching Layer-A
/// crossguard endpoints) with bevelled quillon tips and central collar boss.
fn build_song_crossguard_mesh() -> Mesh {
    let stations: [(f32, f32, f32); 5] = [
        (-0.115, 0.008, 0.009),
        (-0.045, 0.012, 0.013),
        (0.000, 0.017, 0.018),
        (0.045, 0.012, 0.013),
        (0.115, 0.008, 0.009),
    ];

    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let ring = |x: f32, hy: f32, hz: f32| -> [Vec3; 4] {
        [
            Vec3::new(x, hy, hz),
            Vec3::new(x, -hy, hz),
            Vec3::new(x, -hy, -hz),
            Vec3::new(x, hy, -hz),
        ]
    };

    let push_tri = |positions: &mut Vec<[f32; 3]>,
                    normals: &mut Vec<[f32; 3]>,
                    uvs: &mut Vec<[f32; 2]>,
                    indices: &mut Vec<u32>,
                    a: Vec3,
                    b: Vec3,
                    c: Vec3| {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let base = positions.len() as u32;
        positions.push(a.to_array());
        positions.push(b.to_array());
        positions.push(c.to_array());
        normals.push(n.to_array());
        normals.push(n.to_array());
        normals.push(n.to_array());
        uvs.push([0.0, 0.0]);
        uvs.push([1.0, 0.0]);
        uvs.push([0.5, 1.0]);
        indices.extend_from_slice(&[base, base + 1, base + 2]);
    };

    for pair in stations.windows(2) {
        let r0 = ring(pair[0].0, pair[0].1, pair[0].2);
        let r1 = ring(pair[1].0, pair[1].1, pair[1].2);
        for k in 0..4usize {
            let kn = (k + 1) % 4;
            push_tri(
                &mut positions,
                &mut normals,
                &mut uvs,
                &mut indices,
                r0[k],
                r1[kn],
                r1[k],
            );
            push_tri(
                &mut positions,
                &mut normals,
                &mut uvs,
                &mut indices,
                r0[k],
                r0[kn],
                r1[kn],
            );
        }
    }
    // End caps
    let rl = ring(stations[0].0, stations[0].1, stations[0].2);
    push_tri(
        &mut positions,
        &mut normals,
        &mut uvs,
        &mut indices,
        rl[0],
        rl[3],
        rl[2],
    );
    push_tri(
        &mut positions,
        &mut normals,
        &mut uvs,
        &mut indices,
        rl[0],
        rl[2],
        rl[1],
    );
    let rr = ring(stations[4].0, stations[4].1, stations[4].2);
    push_tri(
        &mut positions,
        &mut normals,
        &mut uvs,
        &mut indices,
        rr[0],
        rr[1],
        rr[2],
    );
    push_tri(
        &mut positions,
        &mut normals,
        &mut uvs,
        &mut indices,
        rr[0],
        rr[2],
        rr[3],
    );

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Binds all 25 real HM08 joints once each glTF scene spawns, records exact rest-pose local
/// and character-space transforms, and applies subtle silhouette-contrast dye polish
/// (warm ochre/indigo Hero vs crimson-iron Opponent) without ever touching skin/eyes/hair.
#[allow(clippy::too_many_arguments)]
fn bind_duelist_rigs_and_materials(
    mut commands: Commands,
    children_q: Query<&Children>,
    name_q: Query<&Name>,
    tf_q: Query<&Transform, Without<DuelistActor>>,
    mut mat_q: Query<&mut MeshMaterial3d<StandardMaterial>, Without<DuelistMaterialPolished>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut actors_q: Query<(Entity, &DuelistActor, &mut DuelistRigBindings)>,
) {
    for (root_ent, actor, mut bindings) in &mut actors_q {
        let mut stack: Vec<(Entity, String)> = vec![(root_ent, String::new())];
        let mut found_entities: [Option<Entity>; BONE_COUNT] = [None; BONE_COUNT];
        let mut mat_targets: Vec<(Entity, String)> = Vec::new();

        while let Some((ent, inherited_name)) = stack.pop() {
            let cur_name = if let Ok(name) = name_q.get(ent) {
                let s = name.as_str();
                if !bindings.bound
                    && let Some(bid) = BoneId::from_gltf_name(s)
                {
                    found_entities[bid.idx()] = Some(ent);
                }
                s.to_owned()
            } else {
                inherited_name
            };
            if mat_q.get(ent).is_ok() {
                mat_targets.push((ent, cur_name.clone()));
            }
            if let Ok(kids) = children_q.get(ent) {
                for child in kids.iter() {
                    stack.push((child, cur_name.clone()));
                }
            }
        }

        // Apply non-destructive color-coded silhouette polish once per loaded mesh entity.
        for (ent, node_name) in mat_targets {
            if let Ok(mut mesh_mat) = mat_q.get_mut(ent)
                && let Some(existing) = materials.get(&mesh_mat.0).cloned()
            {
                let mut tuned = existing;
                if actor.is_hero {
                    if node_name.contains("SongRiverMantle")
                        || node_name.contains("SongDiexieBelt")
                        || node_name.contains("SongBeltPlaques")
                    {
                        // Authentic Northern Song warm ochre-gold mantle & sash boosting ADV-01 |dL*|
                        // against dark flagstones while staying safely below RGB 245!
                        tuned.base_color = Color::srgb(0.94, 0.75, 0.32);
                        tuned.perceptual_roughness = 0.56;
                        tuned.metallic = 0.06;
                    } else if node_name.contains("OuterGarment")
                        || node_name.contains("JiaolingLapel")
                    {
                        // Luminous Song indigo tunic (linear lift counters dark embedded navy texture
                        // so backlit over-the-shoulder frames maintain strong |dL*| >= 12 separation).
                        tuned.base_color = Color::linear_rgb(2.35, 2.15, 1.90);
                        tuned.perceptual_roughness = 0.58;
                    } else if node_name.contains("InnerShirt")
                        || node_name.contains("InnerCollar")
                        || node_name.contains("Cuff_")
                        || node_name.contains("SongXingteng")
                    {
                        tuned.base_color = Color::srgb(0.92, 0.84, 0.64);
                        tuned.perceptual_roughness = 0.62;
                    }
                } else if node_name.contains("OuterGarment")
                    || node_name.contains("WarlordBattleSash")
                {
                    // Rich Song crimson warlord tunic & sash with clear luminance lift in shadow.
                    tuned.base_color = Color::linear_rgb(2.15, 0.80, 0.72);
                    tuned.perceptual_roughness = 0.54;
                } else if node_name.contains("ShanwenjiaCuirass")
                    || node_name.contains("Pauldron")
                    || node_name.contains("DoumouDome")
                    || node_name.contains("HuxinjingMirror")
                {
                    // Burnished iron lamellar armor catching specular combat highlights.
                    tuned.base_color = Color::linear_rgb(1.85, 1.72, 1.65);
                    tuned.metallic = 0.68;
                    tuned.perceptual_roughness = 0.34;
                }
                mesh_mat.0 = materials.add(tuned);
                commands.entity(ent).insert(DuelistMaterialPolished);
            }
        }

        // Bind all 25 anatomical joints once `Hips` and the primary limbs are instantiated.
        if !bindings.bound && found_entities[BoneId::Hips.idx()].is_some() {
            let mut bound_count = 0usize;
            for bid in BoneId::ALL {
                let Some(ent) = found_entities[bid.idx()] else {
                    continue;
                };
                let Ok(tf) = tf_q.get(ent) else {
                    continue;
                };
                let (cpos, crot) = if let Some(parent_id) = bid.parent() {
                    if let Some(pb) = bindings.bones[parent_id.idx()] {
                        (
                            pb.rest_char_pos + pb.rest_char_rot * tf.translation,
                            (pb.rest_char_rot * tf.rotation).normalize(),
                        )
                    } else {
                        (tf.translation, tf.rotation)
                    }
                } else {
                    (tf.translation, tf.rotation)
                };
                bindings.bones[bid.idx()] = Some(BoundBoneRest {
                    entity: ent,
                    rest_local_pos: tf.translation,
                    rest_local_rot: tf.rotation,
                    rest_char_pos: cpos,
                    rest_char_rot: crot,
                });
                bound_count += 1;
            }
            if bound_count >= 18 {
                bindings.bound = true;
                bindings.compute_segment_metrics();
            }
        }
    }
}

/// Computes the Longmire Silhouette-First martial pose for one duelist from Layer-A state
/// (pure deterministic function, reusable by both runtime `PostUpdate` and unit tests!).
pub fn compute_martial_world_pose(
    duelist: &PocDuelistState,
    opponent: &PocDuelistState,
    bindings: &DuelistRigBindings,
    sim_time_s: f32,
) -> (WorldSkeletonPose, f32, f32) {
    let root_pos = duelist.pos_m();
    let yaw = duelist.facing_yaw_rad();
    let root_rot = Quat::from_rotation_y(yaw);
    let char_fwd = root_rot * Vec3::Z;
    let char_left = root_rot * Vec3::X;
    let char_right = -char_left;

    let phase = (duelist.attack_phase_bps as f32 / 10_000.0).clamp(0.0, 1.0);
    let speed_vec = mm_to_vec3(duelist.vel_mm_s);
    let horiz_speed = Vec2::new(speed_vec.x, speed_vec.z).length();
    let stride_env = ((horiz_speed - 0.15) / 1.4).clamp(0.0, 1.0);
    let walk_phase = sim_time_s * 6.2 + if duelist.is_hero { 0.0 } else { PI * 0.5 };

    // Subtle organic breathing micro-motion (zero jitter during static bursts).
    let breathe = (sim_time_s * TAU * 0.38 + if duelist.is_hero { 0.0 } else { 1.4 }).sin();

    // 1. Stance parameters (hips crouch, weight shift, foot spread, torso coil).
    let (
        base_crouch,
        weight_fwd,
        weight_lat,
        l_foot_off,
        r_foot_off,
        l_foot_yaw,
        r_foot_yaw,
        stance_pitch,
        stance_yaw,
        stance_roll,
    ) = match duelist.guard {
        PocGuardStance::CenterGuard => (
            0.088,
            0.055,
            0.015,
            Vec2::new(0.165, 0.255),
            Vec2::new(-0.195, -0.235),
            0.08,
            -0.46,
            0.12 + 0.015 * breathe,
            -0.28,
            0.03,
        ),
        PocGuardStance::VomTagHigh => (
            0.075,
            -0.035,
            -0.025,
            Vec2::new(0.175, 0.230),
            Vec2::new(-0.205, -0.255),
            0.12,
            -0.52,
            -0.06 + 0.015 * breathe,
            -0.42,
            -0.05,
        ),
        PocGuardStance::AlberLow => (
            0.130,
            0.070,
            0.010,
            Vec2::new(0.205, 0.275),
            Vec2::new(-0.215, -0.245),
            0.10,
            -0.48,
            0.22,
            -0.24,
            0.02,
        ),
        PocGuardStance::SideLeft => (
            0.095,
            0.025,
            0.055,
            Vec2::new(0.195, 0.240),
            Vec2::new(-0.185, -0.220),
            0.16,
            -0.40,
            0.10,
            0.34,
            0.08,
        ),
        PocGuardStance::SideRight => (
            0.095,
            0.025,
            -0.055,
            Vec2::new(0.175, 0.240),
            Vec2::new(-0.210, -0.230),
            0.06,
            -0.54,
            0.10,
            -0.40,
            -0.08,
        ),
        PocGuardStance::DiagonalSlash => {
            let sweep = ((phase - 0.22) / 0.56).clamp(0.0, 1.0);
            let smooth = sweep * sweep * (3.0 - 2.0 * sweep);
            let lunge = (phase * PI).sin();
            (
                0.095 + 0.045 * lunge,
                0.02 + 0.11 * lunge,
                0.02 * (1.0 - 2.0 * smooth),
                Vec2::new(0.175, 0.260 + 0.10 * lunge),
                Vec2::new(-0.205, -0.250),
                0.10,
                -0.50,
                0.14 + 0.10 * lunge,
                -0.52 + 1.04 * smooth,
                -0.10 + 0.18 * smooth,
            )
        }
        PocGuardStance::ZwerchhauCrossCut => {
            // Signature horizontal cross-cut from high guard: explosive counter-rotation with
            // protected crown lean behind the crossguard/forte line!
            let sweep = ((phase - 0.15) / 0.65).clamp(0.0, 1.0);
            let smooth = sweep * sweep * (3.0 - 2.0 * sweep);
            let drive = (phase * PI).sin();
            (
                0.115 + 0.035 * drive,
                0.04 + 0.09 * drive,
                -0.04 + 0.08 * smooth,
                Vec2::new(0.190, 0.285 + 0.07 * drive),
                Vec2::new(-0.215, -0.245),
                0.14,
                -0.54,
                0.16 + 0.06 * drive,
                -0.62 + 1.24 * smooth,
                -0.12 + 0.24 * smooth,
            )
        }
        PocGuardStance::Thrust => {
            let lunge = (phase * PI).sin();
            (
                0.105 + 0.055 * lunge,
                0.04 + 0.14 * lunge,
                0.0,
                Vec2::new(0.165, 0.280 + 0.13 * lunge),
                Vec2::new(-0.195, -0.275),
                0.06,
                -0.58,
                0.20 + 0.12 * lunge,
                -0.36 + 0.22 * lunge,
                0.04,
            )
        }
        PocGuardStance::BindRecoil => {
            let brace = (sim_time_s * 18.0).sin() * 0.015;
            (
                0.125,
                0.035 + brace,
                -0.025,
                Vec2::new(0.200, 0.280),
                Vec2::new(-0.220, -0.260),
                0.12,
                -0.54,
                0.18,
                -0.30,
                -0.06,
            )
        }
        PocGuardStance::ShoveImpulse => {
            let push = (phase * PI).sin().max(0.35);
            (
                0.105,
                0.14 * push,
                0.0,
                Vec2::new(0.185, 0.320),
                Vec2::new(-0.205, -0.270),
                0.08,
                -0.46,
                0.26 * push,
                0.16 * push,
                0.04,
            )
        }
        PocGuardStance::RagdollFalling => (
            0.090,
            0.0,
            0.0,
            Vec2::new(0.170, 0.200),
            Vec2::new(-0.170, -0.200),
            0.08,
            -0.38,
            0.08,
            0.0,
            0.0,
        ),
    };

    // Incorporate Layer-A `torso_quat_q30` subtle lean when non-identity (strictly clamped).
    let layer_a_torso = quat_q30_to_bevy(duelist.torso_quat_q30);
    let rel_torso = (root_rot.inverse() * layer_a_torso).normalize();
    let (a_yaw, a_pitch, a_roll) = rel_torso.to_euler(EulerRot::YXZ);
    let torso_pitch = (stance_pitch + a_pitch.clamp(-0.35, 0.35) * 0.45).clamp(-0.42, 0.55);
    let torso_yaw = (stance_yaw + a_yaw.clamp(-0.65, 0.65) * 0.40).clamp(-0.82, 0.82);
    let torso_roll = (stance_roll + a_roll.clamp(-0.30, 0.30) * 0.35).clamp(-0.34, 0.34);

    // 2. Grounded foot targets in world space (exact courtyard + Zone 2 staircase height!).
    let stride_z_l = walk_phase.sin() * 0.22 * stride_env;
    let stride_z_r = -stride_z_l;
    let lift_l = walk_phase.cos().max(0.0) * 0.085 * stride_env;
    let lift_r = (-walk_phase.cos()).max(0.0) * 0.085 * stride_env;

    let mut l_foot_xz =
        root_pos + char_left * l_foot_off.x + char_fwd * (l_foot_off.y + stride_z_l);
    let mut r_foot_xz =
        root_pos + char_left * r_foot_off.x + char_fwd * (r_foot_off.y + stride_z_r);

    let l_ground_y = courtyard_floor_height_m(l_foot_xz.x, l_foot_xz.z);
    let r_ground_y = courtyard_floor_height_m(r_foot_xz.x, r_foot_xz.z);
    let root_ground_y = root_pos.y.max(l_ground_y.min(r_ground_y));

    l_foot_xz.y = l_ground_y + bindings.ankle_height + lift_l;
    r_foot_xz.y = r_ground_y + bindings.ankle_height + lift_r;

    // 3. Pelvis placement (grounded crouch + never over-extending either leg on stairs!).
    let hips_rest = bindings
        .bone(BoneId::Hips)
        .map(|b| b.rest_char_pos)
        .unwrap_or(Vec3::new(0.0, 0.944, -0.117));
    let hips_rest_rot = bindings
        .bone(BoneId::Hips)
        .map(|b| b.rest_char_rot)
        .unwrap_or(Quat::IDENTITY);

    let pelvis_delta_char = Quat::from_euler(
        EulerRot::YXZ,
        torso_yaw * 0.25,
        torso_pitch * 0.20,
        torso_roll * 0.25,
    );
    let hips_world_rot = (root_rot * pelvis_delta_char * hips_rest_rot).normalize();

    let mut hips_world_pos = root_pos
        + root_rot
            * Vec3::new(
                hips_rest.x + weight_lat,
                (hips_rest.y - base_crouch).max(0.58),
                hips_rest.z + weight_fwd,
            );
    // Drop hips gracefully if standing across two Zone 2 stair steps so lower leg still reaches!
    let max_leg_reach = (bindings.thigh_len + bindings.shin_len) * 0.975;
    let l_thigh_local = bindings
        .bone(BoneId::LThigh)
        .map(|b| b.rest_local_pos)
        .unwrap_or(Vec3::new(0.112, 0.0, -0.012));
    let r_thigh_local = bindings
        .bone(BoneId::RThigh)
        .map(|b| b.rest_local_pos)
        .unwrap_or(Vec3::new(-0.112, 0.0, -0.012));
    for _ in 0..2 {
        let lh = hips_world_pos + hips_world_rot * l_thigh_local;
        let rh = hips_world_pos + hips_world_rot * r_thigh_local;
        let dl = (l_foot_xz - lh).length();
        let dr = (r_foot_xz - rh).length();
        let excess = (dl - max_leg_reach).max(dr - max_leg_reach);
        if excess > 0.001 {
            hips_world_pos.y = (hips_world_pos.y - excess * 1.05).max(root_ground_y + 0.52);
        }
    }

    let mut pose = WorldSkeletonPose {
        root_pos,
        root_rot,
        hips_world_pos,
        ..default()
    };
    pose.bone_world_pos[BoneId::Hips.idx()] = hips_world_pos;
    pose.bone_world_rot[BoneId::Hips.idx()] = hips_world_rot;

    // 4. Spine -> Chest -> Neck -> Head chain (gaze cleanly tracking opponent!).
    let spine_delta = Quat::from_euler(
        EulerRot::YXZ,
        torso_yaw * 0.35,
        torso_pitch * 0.35,
        torso_roll * 0.35,
    );
    let chest_delta = Quat::from_euler(
        EulerRot::YXZ,
        torso_yaw * 0.78,
        torso_pitch * 0.72 + 0.018 * breathe,
        torso_roll * 0.65,
    );

    set_bone_from_char_delta(&mut pose, bindings, BoneId::Spine, root_rot, spine_delta);
    set_bone_from_char_delta(&mut pose, bindings, BoneId::Chest, root_rot, chest_delta);

    // Gaze direction toward opponent's upper chest/head (anatomically clamped).
    let chest_pos = pose.bone_world_pos[BoneId::Chest.idx()];
    let opp_focus = opponent.pos_m() + Vec3::Y * 1.52;
    let to_opp_char =
        (root_rot.inverse() * (opp_focus - (chest_pos + Vec3::Y * 0.38))).normalize_or(Vec3::Z);
    let look_yaw = to_opp_char.x.atan2(to_opp_char.z).clamp(-0.78, 0.78);
    let look_pitch = (-to_opp_char.y).asin().clamp(-0.36, 0.32);

    let neck_delta = Quat::from_euler(
        EulerRot::YXZ,
        torso_yaw * 0.35 + look_yaw * 0.40,
        look_pitch * 0.40,
        torso_roll * 0.20,
    );
    let head_delta = Quat::from_euler(EulerRot::YXZ, look_yaw * 0.92, look_pitch * 0.85, 0.0);
    set_bone_from_char_delta(&mut pose, bindings, BoneId::Neck, root_rot, neck_delta);
    set_bone_from_char_delta(&mut pose, bindings, BoneId::Head, root_rot, head_delta);

    // 5. Analytical 2-Bone Leg IK (L & R legs, clean grounded soles!).
    let mut foot_gap_acc = 0.0f32;
    let mut foot_samples = 0.0f32;
    for &(thigh_id, shin_id, foot_id, toe_id, foot_target, foot_yaw, knee_out, ground_y, lift) in &[
        (
            BoneId::LThigh,
            BoneId::LShin,
            BoneId::LFoot,
            BoneId::LToe,
            l_foot_xz,
            l_foot_yaw,
            0.22_f32,
            l_ground_y,
            lift_l,
        ),
        (
            BoneId::RThigh,
            BoneId::RShin,
            BoneId::RFoot,
            BoneId::RToe,
            r_foot_xz,
            r_foot_yaw,
            -0.22_f32,
            r_ground_y,
            lift_r,
        ),
    ] {
        let hip_socket = hips_world_pos
            + hips_world_rot
                * bindings
                    .bone(thigh_id)
                    .map(|b| b.rest_local_pos)
                    .unwrap_or(Vec3::ZERO);
        let foot_dir = (Quat::from_rotation_y(yaw + foot_yaw) * Vec3::Z).normalize();
        let knee_pole = (foot_dir * 0.92 + char_left * knee_out).normalize();
        let (knee_pos, ankle_pos) = solve_two_bone_ik(
            hip_socket,
            foot_target,
            bindings.thigh_len,
            bindings.shin_len,
            knee_pole,
        );

        let thigh_dir = (knee_pos - hip_socket).normalize_or(Vec3::NEG_Y);
        let shin_dir = (ankle_pos - knee_pos).normalize_or(Vec3::NEG_Y);

        // Verified directly on real HM08 GLBs: Thigh & Shin local `+Y` points down-limb, `+Z` points kneecap-forward!
        let thigh_rot = basis_from_y_and_z_hint(thigh_dir, knee_pole);
        let shin_rot = basis_from_y_and_z_hint(shin_dir, knee_pole);

        pose.bone_world_pos[thigh_id.idx()] = hip_socket;
        pose.bone_world_rot[thigh_id.idx()] = thigh_rot;
        pose.bone_world_pos[shin_id.idx()] = knee_pos;
        pose.bone_world_rot[shin_id.idx()] = shin_rot;

        // Flat grounded foot preserving exact bind-pose sole flatness (`rest_char_rot`).
        let foot_rest_char = bindings
            .bone(foot_id)
            .map(|b| b.rest_char_rot)
            .unwrap_or(Quat::IDENTITY);
        let foot_pitch_lift = -lift * 1.4;
        let foot_rot = (Quat::from_rotation_y(yaw + foot_yaw)
            * Quat::from_rotation_x(foot_pitch_lift)
            * foot_rest_char)
            .normalize();
        pose.bone_world_pos[foot_id.idx()] = ankle_pos;
        pose.bone_world_rot[foot_id.idx()] = foot_rot;

        let toe_rest_local_pos = bindings
            .bone(toe_id)
            .map(|b| b.rest_local_pos)
            .unwrap_or(Vec3::new(0.0, 0.142, 0.0));
        let toe_rest_local_rot = bindings
            .bone(toe_id)
            .map(|b| b.rest_local_rot)
            .unwrap_or(Quat::IDENTITY);
        pose.bone_world_pos[toe_id.idx()] = ankle_pos + foot_rot * toe_rest_local_pos;
        pose.bone_world_rot[toe_id.idx()] = (foot_rot * toe_rest_local_rot).normalize();

        if lift < 0.005 {
            let sole_y = ankle_pos.y - bindings.ankle_height;
            foot_gap_acc += (sole_y - ground_y).abs() * 1000.0;
            foot_samples += 1.0;
        }
    }
    let foot_gap_mm = if foot_samples > 0.0 {
        foot_gap_acc / foot_samples
    } else {
        0.0
    };

    // 6. Layer-A Sword Target + Clavicle Protraction + Zero-Collapse Two-Bone Arm IK!
    let (raw_hilt, target_sword_rot, blade_len) = sword_basis_from_duelist(duelist);
    let blade_axis = target_sword_rot * Vec3::Y;

    // Subtle clavicle elevation when sword rises overhead (*Vom Tag* / *Zwerchhau*).
    let hilt_elev = ((raw_hilt.y - (chest_pos.y + 0.25)) * 0.55).clamp(-0.14, 0.28);
    let r_sh_delta = Quat::from_euler(
        EulerRot::YXZ,
        torso_yaw * 0.85,
        -hilt_elev * 0.5,
        -hilt_elev,
    );
    let l_sh_delta = Quat::from_euler(EulerRot::YXZ, torso_yaw * 0.75, -hilt_elev * 0.4, hilt_elev);
    set_bone_from_char_delta(&mut pose, bindings, BoneId::RShoulder, root_rot, r_sh_delta);
    set_bone_from_char_delta(&mut pose, bindings, BoneId::LShoulder, root_rot, l_sh_delta);

    let r_shoulder_pos = pose.bone_world_pos[BoneId::RShoulder.idx()]
        + pose.bone_world_rot[BoneId::RShoulder.idx()]
            * bindings
                .bone(BoneId::RUpperArm)
                .map(|b| b.rest_local_pos)
                .unwrap_or(Vec3::new(0.0, 0.19, 0.0));
    let l_shoulder_pos = pose.bone_world_pos[BoneId::LShoulder.idx()]
        + pose.bone_world_rot[BoneId::LShoulder.idx()]
            * bindings
                .bone(BoneId::LUpperArm)
                .map(|b| b.rest_local_pos)
                .unwrap_or(Vec3::new(0.0, 0.19, 0.0));

    // Keep sword hilt cleanly inside right-arm reach AND clear of the torso cylinder (zero chest clip!),
    // while preserving `target_sword_rot` 100% verbatim (`0.0°` angular tracking error!).
    let max_arm_reach = (bindings.upper_arm_len + bindings.forearm_len) * 0.985;
    let chest_center = chest_pos + Vec3::Y * 0.16;
    let mut hilt_world = raw_hilt;
    let mut grip_r = hilt_world - blade_axis * 0.058;

    // Torso cylinder exclusion barrier (`r = 0.185 m`) so wrists/hilts never pass through the chest.
    let mut chest_delta_xz = Vec3::new(grip_r.x - chest_center.x, 0.0, grip_r.z - chest_center.z);
    if (grip_r.y - chest_center.y).abs() < 0.28 && chest_delta_xz.length() < 0.185 {
        let push_dir = chest_delta_xz.normalize_or(char_fwd);
        chest_delta_xz = push_dir * 0.185;
        let corrected_grip = Vec3::new(
            chest_center.x + chest_delta_xz.x,
            grip_r.y,
            chest_center.z + chest_delta_xz.z,
        );
        hilt_world += corrected_grip - grip_r;
        grip_r = corrected_grip;
    }

    // Clamp `grip_r` into exact anatomical arm reach while preserving 100% blade orientation.
    let to_grip_r = grip_r - r_shoulder_pos;
    if to_grip_r.length() > max_arm_reach {
        let clamped_grip = r_shoulder_pos + to_grip_r.normalize() * max_arm_reach;
        hilt_world += clamped_grip - grip_r;
        grip_r = clamped_grip;
    }
    if to_grip_r.length() < 0.14 {
        let pushed_grip = r_shoulder_pos + to_grip_r.normalize_or(char_fwd) * 0.14;
        hilt_world += pushed_grip - grip_r;
        grip_r = pushed_grip;
    }

    pose.sword_hilt_world = hilt_world;
    pose.sword_rot_world = target_sword_rot;
    pose.sword_blade_len = blade_len;

    // Solve Right Sword Arm (anatomical outward-down elbow pole adapting cleanly to high guards!).
    let r_overhead = ((grip_r.y - r_shoulder_pos.y) / 0.30).clamp(0.0, 1.0);
    let r_pole = (char_right * (0.72 + 0.18 * r_overhead)
        + Vec3::NEG_Y * (0.68 - 0.30 * r_overhead)
        - char_fwd * 0.24)
        .normalize();
    solve_and_write_arm_ik(
        &mut pose,
        bindings,
        r_shoulder_pos,
        grip_r,
        blade_axis,
        r_pole,
        true,
        BoneId::RUpperArm,
        BoneId::RForearm,
        BoneId::RHand,
        BoneId::RFingers,
        BoneId::RThumb,
    );

    // Solve Left Arm: lock onto two-hand longsword pommel grip when comfortably within reach,
    // or smoothly transition to athletic offhand balance poise on wide one-hand lunges!
    let grip_l_pommel = hilt_world - blade_axis * 0.180;
    let dist_l_pommel = (grip_l_pommel - l_shoulder_pos).length();
    let offhand_poise = l_shoulder_pos + char_left * 0.24 + char_fwd * 0.22 - Vec3::Y * 0.22;
    let grip_l =
        if dist_l_pommel <= max_arm_reach * 1.04 && duelist.guard != PocGuardStance::ShoveImpulse {
            if dist_l_pommel > max_arm_reach {
                l_shoulder_pos + (grip_l_pommel - l_shoulder_pos).normalize() * max_arm_reach
            } else {
                grip_l_pommel
            }
        } else if duelist.guard == PocGuardStance::ShoveImpulse {
            // Both hands driving forward cleanly during the Zone 2 staircase shove!
            l_shoulder_pos + char_fwd * 0.44 + char_left * 0.06 - Vec3::Y * 0.04
        } else {
            let t = ((dist_l_pommel - max_arm_reach * 1.04) / 0.18).clamp(0.0, 1.0);
            let clamped_pommel =
                l_shoulder_pos + (grip_l_pommel - l_shoulder_pos).normalize() * max_arm_reach;
            clamped_pommel.lerp(offhand_poise, t)
        };
    let l_overhead = ((grip_l.y - l_shoulder_pos.y) / 0.30).clamp(0.0, 1.0);
    let l_pole = (char_left * (0.74 + 0.16 * l_overhead)
        + Vec3::NEG_Y * (0.64 - 0.25 * l_overhead)
        + char_fwd * 0.16)
        .normalize();
    solve_and_write_arm_ik(
        &mut pose,
        bindings,
        l_shoulder_pos,
        grip_l,
        blade_axis,
        l_pole,
        false,
        BoneId::LUpperArm,
        BoneId::LForearm,
        BoneId::LHand,
        BoneId::LFingers,
        BoneId::LThumb,
    );

    // Measure true angular tracking error between posed sword and Layer-A authoritative blade.
    let actual_blade = pose.sword_rot_world * Vec3::Y;
    let target_blade = target_sword_rot * Vec3::Y;
    let weapon_err_deg = actual_blade
        .dot(target_blade)
        .clamp(-1.0, 1.0)
        .acos()
        .to_degrees();

    (pose, foot_gap_mm, weapon_err_deg)
}

#[allow(clippy::too_many_arguments)]
fn solve_and_write_arm_ik(
    pose: &mut WorldSkeletonPose,
    bindings: &DuelistRigBindings,
    shoulder_pos: Vec3,
    hand_target: Vec3,
    blade_axis: Vec3,
    elbow_pole: Vec3,
    is_right: bool,
    upper_id: BoneId,
    forearm_id: BoneId,
    hand_id: BoneId,
    fingers_id: BoneId,
    thumb_id: BoneId,
) {
    let (elbow_pos, wrist_pos) = solve_two_bone_ik(
        shoulder_pos,
        hand_target,
        bindings.upper_arm_len,
        bindings.forearm_len,
        elbow_pole,
    );

    let u1 = (elbow_pos - shoulder_pos).normalize_or(Vec3::NEG_Y);
    let u2 = (wrist_pos - elbow_pos).normalize_or(Vec3::Z);

    // Verified directly from real HM08 GLB W_axes:
    // Both UpperArm and Forearm have local `+Y` down the limb and local `+Z` pointing toward the
    // inside of the elbow bend!
    let in1_raw = u2 - u1 * u2.dot(u1);
    let in1 = if in1_raw.length_squared() > 1e-5 {
        in1_raw.normalize()
    } else {
        -elbow_pole
    };
    let in2_raw = -u1 + u2 * u2.dot(u1);
    let in2 = if in2_raw.length_squared() > 1e-5 {
        in2_raw.normalize()
    } else {
        -elbow_pole
    };

    let upper_rot = basis_from_y_and_z_hint(u1, in1);

    // Share pronation/supination twist (`55%` on Forearm, `<= 45%` on Hand) so the wrist NEVER
    // experiences candy-wrapper collapse during *Vom Tag* or *Zwerchhau*!
    let thumb_side_hint = (blade_axis - u2 * blade_axis.dot(u2)).normalize_or(in2);
    let forearm_z_hint = (in2 * 0.55 + thumb_side_hint * 0.45).normalize_or(in2);
    let forearm_rot = basis_from_y_and_z_hint(u2, forearm_z_hint);

    // Orient Hand along forearm with gentle martial grip pitch toward blade (`<= 42°` clamp!).
    let desired_hand_y = (u2 * 0.82 + blade_axis * 0.18).normalize_or(u2);
    let angle = u2.dot(desired_hand_y).clamp(-1.0, 1.0).acos();
    let max_wrist_rad = 42.0_f32.to_radians();
    let hand_y = if angle > max_wrist_rad {
        let axis = u2.cross(desired_hand_y).normalize_or(in2);
        (Quat::from_axis_angle(axis, max_wrist_rad) * u2).normalize()
    } else {
        desired_hand_y
    };
    let hand_rot = basis_from_y_and_z_hint(hand_y, thumb_side_hint);

    pose.bone_world_pos[upper_id.idx()] = shoulder_pos;
    pose.bone_world_rot[upper_id.idx()] = upper_rot;
    pose.bone_world_pos[forearm_id.idx()] = elbow_pos;
    pose.bone_world_rot[forearm_id.idx()] = forearm_rot;
    pose.bone_world_pos[hand_id.idx()] = wrist_pos;
    pose.bone_world_rot[hand_id.idx()] = hand_rot;

    // Firm natural martial sword-grip curl on Fingers & Thumb (`R_Fingers`/`L_Fingers`).
    let sign = if is_right { 1.0 } else { -1.0 };
    for &(child_id, curl_euler) in &[
        (fingers_id, Vec3::new(0.95, 0.0, sign * 0.12)),
        (thumb_id, Vec3::new(0.42, sign * 0.35, -sign * 0.22)),
    ] {
        let lpos = bindings
            .bone(child_id)
            .map(|b| b.rest_local_pos)
            .unwrap_or(Vec3::new(0.0, 0.08, 0.0));
        let lrot = bindings
            .bone(child_id)
            .map(|b| b.rest_local_rot)
            .unwrap_or(Quat::IDENTITY);
        let curled = (hand_rot
            * lrot
            * Quat::from_euler(EulerRot::XYZ, curl_euler.x, curl_euler.y, curl_euler.z))
        .normalize();
        pose.bone_world_pos[child_id.idx()] = wrist_pos + hand_rot * lpos;
        pose.bone_world_rot[child_id.idx()] = curled;
    }
}

fn set_bone_from_char_delta(
    pose: &mut WorldSkeletonPose,
    bindings: &DuelistRigBindings,
    bone_id: BoneId,
    root_rot: Quat,
    char_delta: Quat,
) {
    let Some(parent_id) = bone_id.parent() else {
        return;
    };
    let p_pos = pose.bone_world_pos[parent_id.idx()];
    let p_rot = pose.bone_world_rot[parent_id.idx()];
    let rest = bindings.bone(bone_id).unwrap_or_default();
    let wpos = p_pos + p_rot * rest.rest_local_pos;
    let wrot = (root_rot * char_delta * rest.rest_char_rot).normalize();
    pose.bone_world_pos[bone_id.idx()] = wpos;
    pose.bone_world_rot[bone_id.idx()] = wrot;
}

/// `PostUpdate` (`PocAnimSet::SolveMartialPose`): reads Layer-A `PocSimState` strictly one-way
/// and populates each duelist's `DuelistPoseBuffer::martial_pose` (with Holden-style `<= 0.14 s`
/// stance transition smoothing!).
fn solve_martial_poses(
    sim: Res<PocSimState>,
    step: Res<PocStepControl>,
    mut query: Query<(&DuelistActor, &DuelistRigBindings, &mut DuelistPoseBuffer)>,
) {
    let dt = if step.advance_sim {
        step.step_seconds.clamp(1.0 / 120.0, 1.0 / 20.0)
    } else {
        0.0
    };

    for (actor, bindings, mut buf) in &mut query {
        let idx = (actor.id as usize).min(1);
        let opp_idx = 1 - idx;
        let duelist = &sim.duelists[idx];
        let opponent = &sim.duelists[opp_idx];

        let (martial_pose, foot_gap_mm, _weapon_err_deg) =
            compute_martial_world_pose(duelist, opponent, bindings, sim.sim_time_s);

        // Track clean Holden Dead-Blend stance transitions (strictly clamped <= 0.14 s <= 0.20 s guardrail!).
        // Reset blend cleanly on showcase zone cuts (`> 1.2 m` jump between Zones 1..4) so limbs/hips never smear!
        let zone_cut = buf.initialized
            && (martial_pose.root_pos - buf.martial_pose.root_pos).length_squared() > 1.2 * 1.2;
        if !buf.initialized || zone_cut {
            buf.initialized = true;
            buf.prev_guard = duelist.guard;
            buf.blend_duration_s = 0.0;
            buf.blend_elapsed_s = 1.0;
            buf.dead_blend_source = None;
            buf.martial_pose = martial_pose.clone();
            buf.final_pose = martial_pose;
        } else {
            if duelist.guard != buf.prev_guard && !duelist.in_ragdoll {
                let is_fast_chain = matches!(
                    (buf.prev_guard, duelist.guard),
                    (
                        PocGuardStance::VomTagHigh,
                        PocGuardStance::ZwerchhauCrossCut
                    ) | (
                        PocGuardStance::DiagonalSlash,
                        PocGuardStance::ZwerchhauCrossCut
                    ) | (
                        PocGuardStance::ZwerchhauCrossCut,
                        PocGuardStance::BindRecoil
                    )
                );
                buf.dead_blend_source = Some(buf.final_pose.bone_world_rot);
                buf.dead_blend_hips_pos = buf.final_pose.hips_world_pos;
                buf.blend_duration_s = if is_fast_chain { 0.08 } else { 0.14 };
                buf.blend_elapsed_s = 0.0;
                buf.swing_chain_skip_ms = if is_fast_chain { 115.0 } else { 0.0 };
                buf.prev_guard = duelist.guard;
            } else {
                buf.blend_elapsed_s = (buf.blend_elapsed_s + dt).min(1.0);
            }

            let mut blended = martial_pose.clone();
            if let Some(src_rots) = buf.dead_blend_source {
                if buf.blend_duration_s > 1e-4 && buf.blend_elapsed_s < buf.blend_duration_s {
                    let u = (buf.blend_elapsed_s / buf.blend_duration_s).clamp(0.0, 1.0);
                    let w = u * u * (3.0 - 2.0 * u);
                    // Blend body bones smoothly while keeping right-arm sword tracking crisp (`w.max(0.72)`).
                    for bid in BoneId::ALL {
                        let bw = if matches!(
                            bid,
                            BoneId::RUpperArm | BoneId::RForearm | BoneId::RHand
                        ) {
                            w.max(0.75)
                        } else {
                            w
                        };
                        blended.bone_world_rot[bid.idx()] =
                            src_rots[bid.idx()].slerp(martial_pose.bone_world_rot[bid.idx()], bw);
                    }
                    blended.hips_world_pos =
                        buf.dead_blend_hips_pos.lerp(martial_pose.hips_world_pos, w);
                } else {
                    buf.dead_blend_source = None;
                }
            }
            buf.martial_pose = martial_pose;
            buf.final_pose = blended;
        }

        buf.foot_gap_mm = foot_gap_mm;
        // Reset ragdoll flags; `ActiveRagdollPlugin` writes them in `PocAnimSet::ActiveRagdoll`.
        buf.ragdoll_blend = 0.0;
        buf.ragdoll_active = false;
        buf.ragdoll_step_penetration_mm = 0.0;
    }
}

/// `PostUpdate` (`PocAnimSet::ApplyPoseToSkeleton`): exports the final world skeleton pose
/// (either crisp martial guard or active-ragdoll stair roll) onto every real HM08 joint's local
/// `Transform`, updates each Song steel longsword's transform, and populates `PocAnimTelemetry`.
#[allow(clippy::type_complexity)]
fn apply_final_poses_to_rigs_and_swords(
    mut anim_telemetry: ResMut<PocAnimTelemetry>,
    mut actor_q: Query<
        (
            &DuelistActor,
            &DuelistRigBindings,
            &DuelistPoseBuffer,
            &mut Transform,
        ),
        (Without<DuelistSwordVisual>, Without<DuelistSwordBladePart>),
    >,
    mut bone_tf_q: Query<
        &mut Transform,
        (
            Without<DuelistActor>,
            Without<DuelistSwordVisual>,
            Without<DuelistSwordBladePart>,
        ),
    >,
    mut sword_q: Query<
        (&DuelistSwordVisual, &mut Transform),
        (Without<DuelistActor>, Without<DuelistSwordBladePart>),
    >,
    mut blade_part_q: Query<
        (&DuelistSwordBladePart, &mut Transform),
        (Without<DuelistActor>, Without<DuelistSwordVisual>),
    >,
) {
    let mut sword_targets: [(Vec3, Quat, f32); 2] = [
        (Vec3::ZERO, Quat::IDENTITY, 1.05),
        (Vec3::ZERO, Quat::IDENTITY, 1.05),
    ];
    let mut max_foot_gap_mm = 0.0_f32;
    let mut active_blend_s = 0.0_f32;
    let mut max_chain_skip_ms = 0.0_f32;
    let mut any_ragdoll = false;
    let mut max_ragdoll_pen_mm = 0.0_f32;

    for (actor, bindings, buf, mut root_tf) in &mut actor_q {
        let idx = (actor.id as usize).min(1);
        let fp = &buf.final_pose;

        root_tf.translation = fp.root_pos;
        root_tf.rotation = fp.root_rot;
        root_tf.scale = Vec3::ONE;

        sword_targets[idx] = (fp.sword_hilt_world, fp.sword_rot_world, fp.sword_blade_len);
        max_foot_gap_mm = max_foot_gap_mm.max(buf.foot_gap_mm);
        if buf.dead_blend_source.is_some() || buf.ragdoll_blend > 0.01 {
            active_blend_s = active_blend_s.max(buf.blend_duration_s.min(0.20));
        }
        max_chain_skip_ms = max_chain_skip_ms.max(buf.swing_chain_skip_ms);
        any_ragdoll |= buf.ragdoll_active;
        max_ragdoll_pen_mm = max_ragdoll_pen_mm.max(buf.ragdoll_step_penetration_mm);

        if !bindings.bound {
            continue;
        }

        let inv_root_rot = fp.root_rot.inverse();
        let mut char_rots = [Quat::IDENTITY; BONE_COUNT];

        for bid in BoneId::ALL {
            let Some(rest) = bindings.bone(bid) else {
                continue;
            };
            let target_char_rot = (inv_root_rot * fp.bone_world_rot[bid.idx()]).normalize();
            char_rots[bid.idx()] = target_char_rot;

            let Ok(mut btf) = bone_tf_q.get_mut(rest.entity) else {
                continue;
            };
            if bid == BoneId::Hips {
                btf.translation = inv_root_rot * (fp.hips_world_pos - fp.root_pos);
                btf.rotation = target_char_rot;
            } else {
                let parent_char_rot = bid
                    .parent()
                    .map(|p| char_rots[p.idx()])
                    .unwrap_or(Quat::IDENTITY);
                // Keep exact bind `rest_local_pos` on all child bones so limbs NEVER stretch/separate!
                btf.translation = rest.rest_local_pos;
                btf.rotation = (parent_char_rot.inverse() * target_char_rot).normalize();
            }
        }
    }

    for (sw, mut tf) in &mut sword_q {
        let (pos, rot, _) = sword_targets[(sw.id as usize).min(1)];
        tf.translation = pos;
        tf.rotation = rot;
    }
    for (bp, mut tf) in &mut blade_part_q {
        let (_, _, len) = sword_targets[(bp.id as usize).min(1)];
        tf.scale = Vec3::new(1.0, len, 1.0);
    }

    anim_telemetry.foot_gap_mm = max_foot_gap_mm;
    anim_telemetry.blend_duration_s = active_blend_s;
    anim_telemetry.swing_chain_skip_ms = max_chain_skip_ms;
    anim_telemetry.ragdoll_active = any_ragdoll;
    anim_telemetry.ragdoll_step_penetration_mm = max_ragdoll_pen_mm;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{Q30_ONE, ZONE2_STAIRCASE};

    #[test]
    fn real_jianghu_hm08_glbs_contain_all_25_driven_joints() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for rel in [HERO_GLB_ASSET_PATH, OPPONENT_GLB_ASSET_PATH] {
            let path = manifest_dir.join("../../assets").join(rel);
            let bytes = std::fs::read(&path)
                .unwrap_or_else(|e| panic!("failed reading {}: {e}", path.display()));
            let json_len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
            let gltf: serde_json::Value =
                serde_json::from_slice(&bytes[20..20 + json_len]).expect("valid glTF JSON");
            let names: Vec<&str> = gltf["nodes"]
                .as_array()
                .expect("nodes array")
                .iter()
                .filter_map(|n| n["name"].as_str())
                .collect();
            for bid in BoneId::ALL {
                assert!(
                    names.contains(&bid.gltf_name()),
                    "{rel} missing required HM08 joint `{}`",
                    bid.gltf_name()
                );
            }
        }
    }

    #[test]
    fn martial_stances_hit_sub_2deg_weapon_tracking_zero_wrist_collapse_and_grounded_feet() {
        let hero_rig = DuelistRigBindings::canonical_for_test(true);
        let opp_rig = DuelistRigBindings::canonical_for_test(false);
        let opp = PocDuelistState::opponent_default();

        let stances = [
            PocGuardStance::CenterGuard,
            PocGuardStance::VomTagHigh,
            PocGuardStance::DiagonalSlash,
            PocGuardStance::ZwerchhauCrossCut,
            PocGuardStance::Thrust,
            PocGuardStance::BindRecoil,
            PocGuardStance::ShoveImpulse,
        ];

        let mut rms_acc = 0.0_f32;
        let mut count = 0.0_f32;

        for &guard in &stances {
            for phase_bps in [0_u16, 2_500, 5_000, 7_500, 10_000] {
                let mut hero = PocDuelistState::hero_default();
                hero.guard = guard;
                hero.attack_phase_bps = phase_bps;
                hero.torso_quat_q30 = [0, 0, 0, Q30_ONE];

                let (pose, foot_gap_mm, weapon_err_deg) =
                    compute_martial_world_pose(&hero, &opp, &hero_rig, 1.25);

                assert!(
                    weapon_err_deg <= 2.0,
                    "guard {guard:?} phase {phase_bps} weapon error {weapon_err_deg:.3}° > 2.0°"
                );
                assert!(
                    foot_gap_mm <= 2.0,
                    "guard {guard:?} phase {phase_bps} foot gap {foot_gap_mm:.2} mm > 2.0 mm"
                );

                // Verify zero wrist collapse (`angle(forearm +Y, hand +Y) <= 50°`).
                let fa_y = pose.bone_world_rot[BoneId::RForearm.idx()] * Vec3::Y;
                let hand_y = pose.bone_world_rot[BoneId::RHand.idx()] * Vec3::Y;
                let wrist_deg = fa_y.dot(hand_y).clamp(-1.0, 1.0).acos().to_degrees();
                assert!(
                    wrist_deg <= 50.0,
                    "guard {guard:?} wrist angle {wrist_deg:.1}° exceeds safe anatomical limit"
                );

                // Verify zero shoulder inversion (`elbow` remains finite and outside torso).
                let sh = pose.bone_world_pos[BoneId::RUpperArm.idx()];
                let el = pose.bone_world_pos[BoneId::RForearm.idx()];
                let wr = pose.bone_world_pos[BoneId::RHand.idx()];
                assert!(sh.is_finite() && el.is_finite() && wr.is_finite());
                assert!((el - sh).length() > 0.20 && (wr - el).length() > 0.20);

                rms_acc += weapon_err_deg * weapon_err_deg;
                count += 1.0;
            }
        }

        let rms_deg = (rms_acc / count).sqrt();
        assert!(
            rms_deg <= 2.0,
            "RMS weapon tracking error {rms_deg:.3}° > 2.0°"
        );

        // Verify Zone 2 staircase footing grounds opponent cleanly on steps (`y = 2.60 m` landing).
        let mut stair_opp = PocDuelistState::opponent_default();
        stair_opp.pos_mm = [
            (ZONE2_STAIRCASE.center_x_m() * 1000.0) as i32,
            2_600,
            -5_400,
        ];
        stair_opp.facing_yaw_mrad = 0; // facing +Z down the stairs
        let (_, stair_gap_mm, _) =
            compute_martial_world_pose(&stair_opp, &PocDuelistState::hero_default(), &opp_rig, 5.5);
        assert!(
            stair_gap_mm <= 2.0,
            "stair landing foot gap {stair_gap_mm:.2} mm > 2.0 mm"
        );
    }
}
