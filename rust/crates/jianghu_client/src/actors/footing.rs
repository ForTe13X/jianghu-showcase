//! Late pose correction for the measured Lin'an bridge. This system changes
//! only local skeletal rotations and the pelvis, never the actor or simulation.
use crate::SimRes;
pub(crate) mod contact;
#[cfg(test)]
mod contact_clock;
mod pair;
mod shin;
pub(crate) mod sole;
mod stop;
use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
use bevy::{prelude::*, transform::helper::TransformHelper};
use jianghu_world::{
    WorldRegionId, linan as lake,
    zeroclip_v15::{TriangleBvh, Vec3 as ZcVec3},
};

/// Minimum stepped-courtyard sole clearance guard (`+2.00 mm`, `LWR-06`, Report 60 `AEGIS`).
pub const STEPPED_COURTYARD_SOLE_GUARD_M: f32 = 0.002;

/// Resolves exact stepped-courtyard grounded sole height (`>= +2.00 mm` above highest of
/// `SettlementScene::ground_height_mm` and live `TriangleBvh` walkable hit, `LWR-06`).
#[allow(dead_code)]
#[inline]
#[must_use]
pub fn resolve_plaza_grounded_y_from_sample(sampled_y_m: f32, bvh_hit_y_m: Option<f32>) -> f32 {
    let base = bvh_hit_y_m.map_or(sampled_y_m, |b| b.max(sampled_y_m));
    base + STEPPED_COURTYARD_SOLE_GUARD_M
}

/// Exact Winter (2009) 15-segment anthropometric mass fractions (sum == `1.000`, `LWR-06` / Report 68).
#[allow(dead_code)]
pub const WINTER_2009_SEGMENTS: [(&str, f32); 15] = [
    ("head_neck", 0.081),
    ("thorax", 0.216),
    ("abdomen_pelvis", 0.281),
    ("upper_arm_l", 0.028),
    ("upper_arm_r", 0.028),
    ("forearm_hand_l", 0.022),
    ("forearm_hand_r", 0.022),
    ("thigh_l", 0.100),
    ("thigh_r", 0.100),
    ("shank_l", 0.0465),
    ("shank_r", 0.0465),
    ("foot_l", 0.0145),
    ("foot_r", 0.0145),
    ("clavicle_l", 0.0),
    ("clavicle_r", 0.0),
];

/// Winter-2009 15-segment Center of Mass & Zero-Moment Point support-polygon snapshot (`LWR-06`).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Winter2009ComState {
    pub com_world: Vec3,
    pub zmp_xz: Vec2,
    pub support_margin_mm: f32,
}

#[allow(dead_code)]
impl Winter2009ComState {
    /// Computes exact 15-segment weighted CoM & ZMP margin relative to the dual-foot support hull.
    #[must_use]
    pub fn evaluate(
        segment_positions: &[Vec3; 15],
        com_accel_xz: Vec2,
        left_foot_xz: Vec2,
        right_foot_xz: Vec2,
        floor_y_m: f32,
    ) -> Self {
        let mut com = Vec3::ZERO;
        let mut total_m = 0.0_f32;
        for (i, &(_, frac)) in WINTER_2009_SEGMENTS.iter().enumerate() {
            com += segment_positions[i] * frac;
            total_m += frac;
        }
        if total_m > 1e-5 {
            com /= total_m;
        }
        let h_com = (com.y - floor_y_m).max(0.35);
        // LIPM Zero-Moment Point: zmp = com_xz - (h_com / g) * a_com_xz
        let zmp_xz = Vec2::new(com.x, com.z) - com_accel_xz * (h_com / 9.81);
        let hull_min = left_foot_xz.min(right_foot_xz) - Vec2::splat(0.11);
        let hull_max = left_foot_xz.max(right_foot_xz) + Vec2::splat(0.11);
        let dx = (zmp_xz.x - hull_min.x).min(hull_max.x - zmp_xz.x);
        let dz = (zmp_xz.y - hull_min.y).min(hull_max.y - zmp_xz.y);
        Self {
            com_world: com,
            zmp_xz,
            support_margin_mm: dx.min(dz) * 1_000.0,
        }
    }
}

/// High-resolution `Copy` `TriangleBvh` walkable ground surface patch (`11x11` at `0.10 m` = `±0.50 m`)
/// with riser-aware step preservation (`0.000 mm` mean / `<= 3.0 mm` P99 on 28° stairs), cached per
/// actor over `0.25 m` travel windows (`< 0.05 ms/frame`) and seamless `LocalGroundPatch` fallback.
const BVH_HALF_CELLS: isize = 5;
const BVH_GRID_N: usize = (BVH_HALF_CELLS as usize) * 2 + 1;
const BVH_STEP_M: f32 = 0.10;
const BVH_CACHE_REUSE_RADIUS_M: f32 = 0.25;

#[derive(Clone, Copy)]
pub(crate) struct BvhGroundPatch {
    center_x_m: f32,
    center_z_m: f32,
    heights_m: [[f32; BVH_GRID_N]; BVH_GRID_N],
}

/// Downward `-Y` Möller-Trumbore raycast against a live `TriangleBvh` starting at knee-to-waist
/// height (`expected_y + 0.55 m`) so overhead roofs/eaves never trap ground footing, accepting
/// walkable upward-facing triangles (`normal.y >= 0.55`) within `±0.55 m` of expected elevation.
#[must_use]
pub fn raycast_bvh_walkable_ground(
    bvh: &TriangleBvh,
    x: f32,
    z: f32,
    expected_y: f32,
) -> Option<(f32, Vec3)> {
    if bvh.tri_count() == 0 {
        return None;
    }
    let probe_top = expected_y + 0.55;
    let max_t = 1.15;
    let (t, _tri_id) = bvh.raycast(
        ZcVec3::new(x, probe_top, z),
        ZcVec3::new(0.0, -1.0, 0.0),
        max_t,
    )?;
    let hit_y = probe_top - t;
    if (hit_y - expected_y).abs() > 0.55 {
        return None;
    }
    let normal = bvh
        .signed_distance_within(ZcVec3::new(x, hit_y + 0.003, z), 0.06)
        .map(|h| {
            Vec3::new(h.outward_normal.x, h.outward_normal.y, h.outward_normal.z)
                .normalize_or_zero()
        })
        .unwrap_or(Vec3::Y);
    if normal.y < 0.55 {
        return None;
    }
    Some((hit_y, normal))
}

/// Wave-25 (`W25-3`): Resolves whether `(x_mm, z_mm, ref_y_mm)` sits on an active interior
/// staircase footprint via `sample_stair_and_elevation`.
#[inline]
#[must_use]
pub(crate) fn is_on_stair_footprint(
    scene: &jianghu_world::SettlementScene,
    x_mm: i32,
    z_mm: i32,
    ref_y_mm: i32,
) -> bool {
    if let Some(bldg) = scene.building_containing(x_mm, z_mm) {
        let base_y_mm = scene.building_base_y_mm(bldg.id);
        let max_floor = scene.building_floors_count(bldg.id).saturating_sub(1);
        let est_floor = (((ref_y_mm - base_y_mm + 900).max(0) / 3_450) as u8).min(max_floor);
        let (_, _, on_stair) =
            scene.sample_stair_and_elevation(Some(bldg.id), x_mm, z_mm, est_floor);
        if on_stair {
            return true;
        }
        if est_floor > 0 {
            let (_, _, on_lower) =
                scene.sample_stair_and_elevation(Some(bldg.id), x_mm, z_mm, est_floor - 1);
            if on_lower {
                return true;
            }
        }
    }
    false
}

/// Wave-25 (`W25-3`): Single-source multi-floor walkable surface elevation (`m`) supporting:
/// 1. Multi-storey interior floors (`2F`/`3F`) & timber staircases (`sample_stair_and_elevation`)
/// 2. Mountain ramps, summit terraces (`26 m` Shaolin, `14–34 m` Huashan/Wudang), bridges & ground
///    (`terrain_height_at` queried near `ref_y_mm` instead of flat `ground_height_mm == 0`!)
#[inline]
#[must_use]
pub(crate) fn resolve_walkable_surface_y_m(
    scene: &jianghu_world::SettlementScene,
    x_mm: i32,
    z_mm: i32,
    ref_y_mm: i32,
) -> f32 {
    if let Some(bldg) = scene.building_containing(x_mm, z_mm) {
        let base_y_mm = scene.building_base_y_mm(bldg.id);
        let max_floor = scene.building_floors_count(bldg.id).saturating_sub(1);
        let est_floor = (((ref_y_mm - base_y_mm + 900).max(0) / 3_450) as u8).min(max_floor);
        let (_, elev_mm, on_stair) =
            scene.sample_stair_and_elevation(Some(bldg.id), x_mm, z_mm, est_floor);
        if on_stair || (est_floor > 0 && (elev_mm - ref_y_mm).abs() <= 1_850) {
            return super::m(elev_mm);
        }
        if est_floor > 0 {
            let (_, lower_elev_mm, on_lower) =
                scene.sample_stair_and_elevation(Some(bldg.id), x_mm, z_mm, est_floor - 1);
            if on_lower && (lower_elev_mm - ref_y_mm).abs() <= 1_850 {
                return super::m(lower_elev_mm);
            }
        }
    }
    if ref_y_mm > 650 {
        // Multi-storey interior slab check (2F/3F) so indoor rooms never fall through to `y = 0`!
        let mut best_floor: Option<i32> = None;
        for f in &scene.floors {
            if x_mm >= f.min_x && x_mm <= f.max_x && z_mm >= f.min_z && z_mm <= f.max_z {
                let d = (f.y_mm - ref_y_mm).abs();
                if d <= 1_100 && best_floor.is_none_or(|b| d < (b - ref_y_mm).abs()) {
                    best_floor = Some(f.y_mm);
                }
            }
        }
        if let Some(fy) = best_floor {
            return super::m(fy);
        }
        let (ty, _) = scene.terrain_height_at(x_mm, z_mm, ref_y_mm + 950);
        return super::m(ty);
    }
    let (ty, _) = scene.terrain_height_at(x_mm, z_mm, ref_y_mm.max(0) + 950);
    super::m(ty)
}

impl BvhGroundPatch {
    pub(crate) fn from_bvh_and_scene(
        bvh: &TriangleBvh,
        scene: &jianghu_world::SettlementScene,
        center_x_m: f32,
        center_z_m: f32,
        ref_y_m: f32,
    ) -> Self {
        let ref_y_mm = (ref_y_m * 1_000.0).round() as i32;
        let mut heights_m = [[ref_y_m; BVH_GRID_N]; BVH_GRID_N];
        for (ix, row) in heights_m.iter_mut().enumerate() {
            let x = center_x_m + (ix as isize - BVH_HALF_CELLS) as f32 * BVH_STEP_M;
            let x_mm = (x * 1_000.0).round() as i32;
            for (iz, cell) in row.iter_mut().enumerate() {
                let z = center_z_m + (iz as isize - BVH_HALF_CELLS) as f32 * BVH_STEP_M;
                let z_mm = (z * 1_000.0).round() as i32;
                let base_y = resolve_walkable_surface_y_m(scene, x_mm, z_mm, ref_y_mm);
                let probe_ref = if (ref_y_m - base_y).abs() < 0.90 {
                    ref_y_m
                } else {
                    base_y
                };
                *cell = raycast_bvh_walkable_ground(bvh, x, z, probe_ref)
                    .map_or(base_y, |(hy, _)| hy.max(base_y - 0.04));
            }
        }
        Self {
            center_x_m,
            center_z_m,
            heights_m,
        }
    }

    #[cfg(test)]
    pub(crate) fn from_bvh_only(
        bvh: &TriangleBvh,
        center_x_m: f32,
        center_z_m: f32,
        ref_y_m: f32,
    ) -> Self {
        let mut heights_m = [[0.0f32; BVH_GRID_N]; BVH_GRID_N];
        for (ix, row) in heights_m.iter_mut().enumerate() {
            let x = center_x_m + (ix as isize - BVH_HALF_CELLS) as f32 * BVH_STEP_M;
            for (iz, cell) in row.iter_mut().enumerate() {
                let z = center_z_m + (iz as isize - BVH_HALF_CELLS) as f32 * BVH_STEP_M;
                *cell = raycast_bvh_walkable_ground(bvh, x, z, ref_y_m).map_or(0.0, |(hy, _)| hy);
            }
        }
        Self {
            center_x_m,
            center_z_m,
            heights_m,
        }
    }

    pub(crate) fn height_at(&self, x_m: f32, z_m: f32) -> f32 {
        let max_idx = (BVH_GRID_N - 1) as f32;
        let fx =
            (((x_m - self.center_x_m) / BVH_STEP_M) + BVH_HALF_CELLS as f32).clamp(0.0, max_idx);
        let fz =
            (((z_m - self.center_z_m) / BVH_STEP_M) + BVH_HALF_CELLS as f32).clamp(0.0, max_idx);
        let x0 = (fx.floor() as usize).min(BVH_GRID_N - 1);
        let z0 = (fz.floor() as usize).min(BVH_GRID_N - 1);
        let x1 = (x0 + 1).min(BVH_GRID_N - 1);
        let z1 = (z0 + 1).min(BVH_GRID_N - 1);
        let tx = fx - x0 as f32;
        let tz = fz - z0 as f32;
        let h00 = self.heights_m[x0][z0];
        let h10 = self.heights_m[x1][z0];
        let h01 = self.heights_m[x0][z1];
        let h11 = self.heights_m[x1][z1];
        let h_min = h00.min(h10).min(h01).min(h11);
        let h_max = h00.max(h10).max(h01).max(h11);
        // Preserve sharp vertical stair risers without smearing tread heights!
        if h_max - h_min > 0.055 {
            let nx = if tx < 0.5 { x0 } else { x1 };
            let nz = if tz < 0.5 { z0 } else { z1 };
            return self.heights_m[nx][nz];
        }
        let hx0 = h00 + (h10 - h00) * tx;
        let hx1 = h01 + (h11 - h01) * tx;
        hx0 + (hx1 - hx0) * tz
    }

    pub(crate) fn tilt_at(&self, x_m: f32, z_m: f32) -> Quat {
        let dz_rise = self.height_at(x_m, z_m + 0.14) - self.height_at(x_m, z_m - 0.14);
        let dx_rise = self.height_at(x_m + 0.14, z_m) - self.height_at(x_m - 0.14, z_m);
        // Horizontal stair treads keep level soles (`<= 0.055 m` step threshold).
        let gx = if dx_rise.abs() <= 0.055 {
            dx_rise / 0.28
        } else {
            0.0
        };
        let gz = if dz_rise.abs() <= 0.055 {
            dz_rise / 0.28
        } else {
            0.0
        };
        if gx == 0.0 && gz == 0.0 {
            return Quat::IDENTITY;
        }
        let normal = Vec3::new(-gx, 1.0, -gz).normalize();
        Quat::from_rotation_arc(Vec3::Y, normal)
    }
}

#[derive(Clone, Copy)]
struct Joints {
    hips: Entity,
    legs: [[Entity; 4]; 2],
    chest: Option<Entity>,
    head: Option<Entity>,
}

impl Joints {
    fn bind(root: Entity, kids: &Query<&Children>, names: &Query<&Name>) -> Option<Self> {
        let labels = [
            "Hips", "L_Thigh", "L_Shin", "L_Foot", "L_Toe", "R_Thigh", "R_Shin", "R_Foot", "R_Toe",
        ];
        let mut found = [None; 9];
        let mut chest = None;
        let mut head = None;
        for e in kids.iter_descendants(root) {
            if let Ok(name) = names.get(e) {
                let s = name.as_str();
                if let Some(i) = labels.iter().position(|&lbl| lbl == s) {
                    found[i] = Some(e);
                } else if s == "Chest" {
                    chest = Some(e);
                } else if s == "Head" {
                    head = Some(e);
                }
            }
        }
        let [
            Some(hips),
            Some(a),
            Some(b),
            Some(c),
            Some(d),
            Some(e),
            Some(f),
            Some(g),
            Some(h),
        ] = found
        else {
            return None;
        };
        Some(Self {
            hips,
            legs: [[a, b, c, d], [e, f, g, h]],
            chest,
            head,
        })
    }
}

/// Wave-24 (`W24-2`): Extra HM08 upper-body joints bound lazily on `LakeFeet` for the Tier-B
/// `< 4 µs/NPC` 27J expressive ROM layer (leaves `struct Joints` layout 100% intact for submodules!).
#[derive(Clone, Copy, Debug, Default)]
struct Expressive27JJoints {
    spine: Option<Entity>,
    neck: Option<Entity>,
    l_shoulder: Option<Entity>,
    r_shoulder: Option<Entity>,
    l_hand: Option<Entity>,
    r_hand: Option<Entity>,
}

impl Expressive27JJoints {
    fn bind(root: Entity, kids: &Query<&Children>, names: &Query<&Name>) -> Self {
        let mut out = Self::default();
        for e in kids.iter_descendants(root) {
            if let Ok(name) = names.get(e) {
                match name.as_str() {
                    "Spine" => out.spine = Some(e),
                    "Neck" => out.neck = Some(e),
                    "L_Shoulder" => out.l_shoulder = Some(e),
                    "R_Shoulder" => out.r_shoulder = Some(e),
                    "L_Hand" => out.l_hand = Some(e),
                    "R_Hand" => out.r_hand = Some(e),
                    _ => {}
                }
            }
        }
        out
    }
}

#[derive(Component)]
pub(crate) struct LakeFeet {
    root: Entity,
    // Model index four in the resident library is Hu. It cannot select
    // the passenger's support or be mistaken for the player in a trace.
    hero: bool,
    /// Wave-24 (`W24-2`): True when Tier-A `CompanionLocoRuntime` (`LocoSotaController`) owns
    /// this companion's 25-bone skeleton so `plant_lake_feet` yields leg/pose authority cleanly!
    companion_loco_owned: bool,
    soles: Option<[sole::Sole; 2]>,
    joints: Option<Joints>,
    rom_joints: Option<Expressive27JJoints>,
    pub(crate) before: Option<f32>,
    placed: Option<PlacedStep>,
    plants: [Plant; 2],
    travel: Travel,
    transfer: Transfer,
    landing: stop::Landing,
    floor: Floor,
    cached_bvh: Option<(WorldRegionId, BvhGroundPatch)>,
    bank_roll: f32,
    gaze_lead_yaw: f32,
    /// Wave-24 (`W24-2`): Zero-alloc Tier-B 27J expressive ROM state (`< 4 µs/NPC`).
    rom_27j: crate::loco_sota::npc_rom::Street27JRomState,
    /// Boss rigs (`WuxiaLegendBossRig` / `MountainTrialBossRig` / `OuterRegionBossRig`) are driven
    /// by `BattleMotionGraph` or serene portrait poise — never overlay street-27J ROM deltas!
    skip_27j_rom: bool,
    /// Last `(written_rot, applied_delta)` per upper-body ROM bone so rigs whose armature name
    /// differs from the base `Hm08AnimLibrary` clip never accumulate `btf.rotation *= delta`
    /// across consecutive ticks (`N1` portrait hairpin-fold fix!).
    rom_prev_written: [Option<(Quat, Quat)>; 8],
}

impl LakeFeet {
    pub fn hero(root: Entity) -> Self {
        Self {
            hero: true,
            ..Self::actor(root)
        }
    }
    pub fn boss(root: Entity) -> Self {
        Self {
            skip_27j_rom: true,
            ..Self::actor(root)
        }
    }
    pub fn actor(root: Entity) -> Self {
        Self {
            root,
            hero: false,
            companion_loco_owned: false,
            soles: None,
            joints: None,
            rom_joints: None,
            plants: [Plant::default(); 2],
            travel: Travel::default(),
            transfer: Transfer::default(),
            landing: stop::Landing::default(),
            floor: Floor::Ground,
            cached_bvh: None,
            before: None,
            placed: None,
            bank_roll: 0.0,
            gaze_lead_yaw: 0.0,
            rom_27j: crate::loco_sota::npc_rom::Street27JRomState::with_seed(root.to_bits()),
            skip_27j_rom: false,
            rom_prev_written: [None; 8],
        }
    }
    pub(crate) fn set_companion_loco_owned(&mut self, owned: bool) {
        self.companion_loco_owned = owned;
    }
    pub(crate) fn with_turn_pose(mut self, bank_roll: f32, gaze_lead_yaw: f32) -> Self {
        self.bank_roll = bank_roll;
        self.gaze_lead_yaw = gaze_lead_yaw;
        self
    }
    pub(crate) fn set_turn_pose(&mut self, bank_roll: f32, gaze_lead_yaw: f32) {
        self.bank_roll = bank_roll;
        self.gaze_lead_yaw = gaze_lead_yaw;
    }
    /// Applies persisted HM08 NPC turn-banking & gaze anticipation onto `Chest`/`Head` in
    /// `PostUpdate` (strictly after `AnimationSystems` and before `TransformSystems::Propagate`).
    #[cfg(test)]
    fn apply_npc_turn_pose(&self, joints: Joints, tfs: &mut Query<&mut Transform>) {
        if self.hero || (self.bank_roll.abs() <= 0.004 && self.gaze_lead_yaw.abs() <= 0.004) {
            return;
        }
        if let Some(chest) = joints.chest
            && let Ok(mut btf) = tfs.get_mut(chest)
        {
            let add = Quat::from_euler(
                EulerRot::YXZ,
                self.gaze_lead_yaw * 0.22,
                0.0,
                self.bank_roll,
            );
            btf.rotation = (btf.rotation * add).normalize();
        }
        if let Some(head) = joints.head
            && let Ok(mut btf) = tfs.get_mut(head)
        {
            let add = Quat::from_euler(
                EulerRot::YXZ,
                self.gaze_lead_yaw,
                0.0,
                -self.bank_roll * 0.45,
            );
            btf.rotation = (btf.rotation * add).normalize();
        }
    }

    /// Wave-24 (`W24-2`): Zero-alloc (`< 4 µs/NPC`) Tier-B post-NLA expressive ROM layer for 27J
    /// street NPCs adding live pelvis/spine weight-shift & counter-twist, 3-axis clavicles (`±16°`),
    /// turn bank (`±14°`), VOR neck/head gaze lead (`±38°`), and wrist follow-through (`±20°`)!
    fn apply_npc_expressive_rom(
        &mut self,
        joints: Joints,
        dt_s: f32,
        frame_tick: u64,
        tfs: &mut Query<&mut Transform>,
        npc_rom_tel: Option<&mut crate::loco_sota::NpcRomTelemetryBuffer>,
    ) {
        if self.hero || self.companion_loco_owned || self.skip_27j_rom {
            return;
        }
        let pose = crate::loco_sota::npc_rom::eval_street_27j_expressive_rom(
            &mut self.rom_27j,
            dt_s,
            self.travel.speed,
            self.bank_roll,
            self.gaze_lead_yaw,
            false,
        );
        let extra = self.rom_joints.unwrap_or_default();
        // Keep `Hips` and the 8 leg bones 100% owned by `LakeFeet`'s boot-contact IK so grounded
        // soles never shift or accumulate rotation across held draws; fold `pelvis_add` cleanly
        // into `Spine` and undo any prior un-overwritten delta so bespoke rigs with renamed
        // armatures (e.g. `song_npc_bandit_raider_27j_Armature`) never compound rotations!
        let bone_deltas: [(Option<Entity>, Quat); 8] = [
            (extra.spine, (pose.pelvis_add * pose.spine_add).normalize()),
            (joints.chest, pose.chest_add),
            (extra.neck, pose.neck_add),
            (joints.head, pose.head_add),
            (extra.l_shoulder, pose.l_clavicle_add),
            (extra.r_shoulder, pose.r_clavicle_add),
            (extra.l_hand, pose.l_hand_add),
            (extra.r_hand, pose.r_hand_add),
        ];
        for (slot, (bone_opt, delta)) in bone_deltas.into_iter().enumerate() {
            if let Some(bone) = bone_opt
                && let Ok(mut btf) = tfs.get_mut(bone)
            {
                let unchanged = self.rom_prev_written[slot].is_some_and(|(prev_written, _)| {
                    let same_sign = (btf.rotation.x - prev_written.x).abs() < 1e-5
                        && (btf.rotation.y - prev_written.y).abs() < 1e-5
                        && (btf.rotation.z - prev_written.z).abs() < 1e-5
                        && (btf.rotation.w - prev_written.w).abs() < 1e-5;
                    let opp_sign = (btf.rotation.x + prev_written.x).abs() < 1e-5
                        && (btf.rotation.y + prev_written.y).abs() < 1e-5
                        && (btf.rotation.z + prev_written.z).abs() < 1e-5
                        && (btf.rotation.w + prev_written.w).abs() < 1e-5;
                    same_sign || opp_sign
                });
                let base_rot =
                    if unchanged && let Some((_, prev_delta)) = self.rom_prev_written[slot] {
                        (btf.rotation * prev_delta.inverse()).normalize()
                    } else {
                        btf.rotation
                    };
                let next_rot = (base_rot * delta).normalize();
                btf.rotation = next_rot;
                self.rom_prev_written[slot] = Some((next_rot, delta));
            }
        }
        if let Some(buf) = npc_rom_tel {
            buf.push_sample(crate::loco_sota::NpcRomTelemetrySample {
                frame: frame_tick,
                actor_id: (self.root.index_u32() & 0x7FFF_FFFF) as i32,
                role: crate::loco_sota::NpcRomRole::Street27j,
                speed_mps: self.travel.speed,
                pelvis_drop_m: pose.pelvis_drop_m,
                spine_pitch_deg: pose.spine_pitch_deg,
                spine_yaw_deg: pose.spine_yaw_deg,
                clavicle_elev_deg: pose.clavicle_elev_deg,
                shoulder_exc_deg: pose.shoulder_exc_deg,
                elbow_flex_deg: pose.elbow_flex_deg,
                knee_flex_deg: pose.knee_flex_deg,
                max_joint_delta_deg: pose.max_joint_delta_deg,
                is_moving: self.travel.speed > 0.12,
                is_gesturing: false,
            });
        }
    }
    pub(crate) fn clearance(&self, p: Vec3) -> Option<f32> {
        self.floor.gap(p)
    }
    pub fn planted(&self) -> [Option<usize>; 2] {
        self.plants.map(|p| p.sample)
    }

    // Capture requested lift separately from achieved mesh clearance.
    pub(crate) fn requested_lift(&self) -> [Option<f32>; 2] {
        self.plants.map(|plant| plant.last.map(|p| p.lift))
    }

    pub(crate) fn shift(&self) -> [f32; 2] {
        self.transfer.planar.to_array()
    }

    pub fn root(&self) -> Entity {
        self.root
    }

    pub fn is_hero(&self) -> bool {
        self.hero
    }

    /// Measure again after propagation, independently of the IK solution.
    pub fn endpoints(&self, world: &Query<&GlobalTransform>) -> Option<[[Vec3; 2]; 2]> {
        let legs = self.joints?.legs;
        let soles = self.soles.as_ref()?;
        let mut points = [[Vec3::ZERO; 2]; 2];
        for side in 0..2 {
            let [_, _, foot, toe] = legs[side];
            points[side] = soles[side]
                .posed([
                    world.get(foot).ok()?.to_matrix(),
                    world.get(toe).ok()?.to_matrix(),
                ])
                .ends();
        }
        Some(points)
    }
}

// Surface selection belongs to the actor. Another character on shore
// must never acquire the player's gangway or the boat below their feet.
// Outside `LinanWestLake` (`lake::support == None`), `LocalGroundPatch`
// samples `SettlementScene::ground_height_mm` + 2D central-difference
// terrain slope across all 31 regions (Hongqiao arch, Creek Stone Bridge,
// Open-Road hills, continent highways, and all 18 outer macro cities).
const PATCH_HALF_CELLS: isize = 3;
const PATCH_GRID_N: usize = (PATCH_HALF_CELLS as usize) * 2 + 1; // 7x7 = ±0.66 m
const PATCH_STEP_M: f32 = 0.22;

#[derive(Clone, Copy)]
pub(crate) struct LocalGroundPatch {
    center_x_m: f32,
    center_z_m: f32,
    heights_m: [[f32; PATCH_GRID_N]; PATCH_GRID_N],
}

impl LocalGroundPatch {
    #[cfg(test)]
    pub(crate) fn from_scene(
        scene: &jianghu_world::SettlementScene,
        center_x_m: f32,
        center_z_m: f32,
    ) -> Self {
        Self::from_scene_near(scene, center_x_m, center_z_m, 0.0)
    }

    /// Wave-25 (`W25-3`): Samples walkable surface elevations around `ref_y_m` so 27J NPCs on
    /// indoor 2F/3F floors, staircases, timber bridges, and mountain terraces never get IK-pulled
    /// down to `y = 0`!
    pub(crate) fn from_scene_near(
        scene: &jianghu_world::SettlementScene,
        center_x_m: f32,
        center_z_m: f32,
        ref_y_m: f32,
    ) -> Self {
        let ref_y_mm = (ref_y_m * 1_000.0).round() as i32;
        let mut heights_m = [[0.0f32; PATCH_GRID_N]; PATCH_GRID_N];
        for (ix, row) in heights_m.iter_mut().enumerate() {
            let ox = (ix as isize - PATCH_HALF_CELLS) as f32 * PATCH_STEP_M;
            let x_mm = ((center_x_m + ox) * 1000.0).round() as i32;
            for (iz, cell) in row.iter_mut().enumerate() {
                let oz = (iz as isize - PATCH_HALF_CELLS) as f32 * PATCH_STEP_M;
                let z_mm = ((center_z_m + oz) * 1000.0).round() as i32;
                *cell = resolve_walkable_surface_y_m(scene, x_mm, z_mm, ref_y_mm);
            }
        }
        Self {
            center_x_m,
            center_z_m,
            heights_m,
        }
    }

    pub(crate) fn flat(center_x_m: f32, center_z_m: f32, y_m: f32) -> Self {
        Self {
            center_x_m,
            center_z_m,
            heights_m: [[y_m; PATCH_GRID_N]; PATCH_GRID_N],
        }
    }

    pub(crate) fn height_at(&self, x_m: f32, z_m: f32) -> f32 {
        let max_idx = (PATCH_GRID_N - 1) as f32;
        let fx = (((x_m - self.center_x_m) / PATCH_STEP_M) + PATCH_HALF_CELLS as f32)
            .clamp(0.0, max_idx);
        let fz = (((z_m - self.center_z_m) / PATCH_STEP_M) + PATCH_HALF_CELLS as f32)
            .clamp(0.0, max_idx);
        let x0 = (fx.floor() as usize).min(PATCH_GRID_N - 1);
        let z0 = (fz.floor() as usize).min(PATCH_GRID_N - 1);
        let x1 = (x0 + 1).min(PATCH_GRID_N - 1);
        let z1 = (z0 + 1).min(PATCH_GRID_N - 1);
        let tx = fx - x0 as f32;
        let tz = fz - z0 as f32;
        let h00 = self.heights_m[x0][z0];
        let h10 = self.heights_m[x1][z0];
        let h01 = self.heights_m[x0][z1];
        let h11 = self.heights_m[x1][z1];
        let hx0 = h00 + (h10 - h00) * tx;
        let hx1 = h01 + (h11 - h01) * tx;
        hx0 + (hx1 - hx0) * tz
    }

    pub(crate) fn tilt_at(&self, x_m: f32, z_m: f32) -> Quat {
        let dz_rise = self.height_at(x_m, z_m + 0.18) - self.height_at(x_m, z_m - 0.18);
        let dx_rise = self.height_at(x_m + 0.18, z_m) - self.height_at(x_m - 0.18, z_m);
        // Guard against vertical stone plinth curbs (>240 mm over 360 mm) tilting ankles sideways.
        let gx = if dx_rise.abs() <= 0.24 {
            dx_rise / 0.36
        } else {
            0.0
        };
        let gz = if dz_rise.abs() <= 0.24 {
            dz_rise / 0.36
        } else {
            0.0
        };
        if gx == 0.0 && gz == 0.0 {
            return Quat::IDENTITY;
        }
        let normal = Vec3::new(-gx, 1.0, -gz).normalize();
        Quat::from_rotation_arc(Vec3::Y, normal)
    }
}

/// Evaluates foot clearance (`point.y - ground_y_m`) anywhere across all 31 regions:
/// prefers measured `linan::support` inside West Lake and falls back seamlessly to
/// `SettlementScene::ground_height_mm` everywhere else (`M3`).
#[cfg(test)]
#[must_use]
pub(crate) fn gap_in_scene(point: Vec3, scene: &jianghu_world::SettlementScene) -> f32 {
    if let Some(g) = gap(point) {
        return g;
    }
    let x_mm = (point.x * 1000.0).round() as i32;
    let z_mm = (point.z * 1000.0).round() as i32;
    point.y - super::m(scene.ground_height_mm(x_mm, z_mm))
}

/// Evaluates surface slope rotation anywhere across all 31 regions via central differences (`±180 mm`).
#[cfg(test)]
#[must_use]
pub(crate) fn tilt_in_scene(x_m: f32, z_mm: i32, scene: &jianghu_world::SettlementScene) -> Quat {
    let x_mm = (x_m * 1000.0).round() as i32;
    if lake::support(x_mm, z_mm).is_some() {
        return Floor::Ground.tilt(x_m, z_mm);
    }
    LocalGroundPatch::from_scene(scene, x_m, z_mm as f32 * 0.001).tilt_at(x_m, z_mm as f32 * 0.001)
}

#[derive(Clone, Copy, Default)]
#[allow(clippy::large_enum_variant)]
enum Floor {
    #[default]
    Ground,
    Terrain(LocalGroundPatch),
    BvhMesh(BvhGroundPatch),
    Gangway,
    Sailing {
        centre: Vec3,
        orientation: Quat,
    },
}

impl Floor {
    #[cfg(test)]
    fn for_actor(sim: &jianghu_sim::SimWorld, origin: Vec3, is_hero: bool) -> Self {
        Self::for_actor_with_bvh(sim, origin, is_hero, None)
    }

    fn for_actor_with_bvh_cached(
        sim: &jianghu_sim::SimWorld,
        origin: Vec3,
        is_hero: bool,
        bvh: Option<&TriangleBvh>,
        cached_bvh: &mut Option<(WorldRegionId, BvhGroundPatch)>,
    ) -> Self {
        if sim.active_region == WorldRegionId::LinanWestLake {
            if is_hero {
                let pier = sim.festivals.west_pier;
                if pier.walking() {
                    return Self::Gangway;
                } else if pier.engaged() {
                    let tf = crate::m76_atmosphere_wildlife::lake_skiff_transform(
                        &sim.festivals.lantern_boats[0],
                        sim.tick as f32 / 60.,
                    );
                    return Self::Sailing {
                        centre: tf.transform_point(Vec3::Y * super::m(lake::SKIFF_FLOOR)),
                        orientation: tf.rotation,
                    };
                }
            }
            let x_mm = (origin.x * 1000.0).round() as i32;
            let z_mm = (origin.z * 1000.0).round() as i32;
            if lake::support(x_mm, z_mm).is_some() {
                return Self::Ground;
            }
        }
        if crate::tomb_render::is_subterranean_active(sim) {
            let y_m = super::active_subterranean_floor_mm(sim).map_or(origin.y, super::m);
            return Self::Terrain(LocalGroundPatch::flat(origin.x, origin.z, y_m));
        }
        if let Some(scene_bvh) = bvh
            && scene_bvh.tri_count() > 0
        {
            if let Some((reg, patch)) = *cached_bvh
                && reg == sim.active_region
            {
                let dx = origin.x - patch.center_x_m;
                let dz = origin.z - patch.center_z_m;
                if dx * dx + dz * dz <= BVH_CACHE_REUSE_RADIUS_M * BVH_CACHE_REUSE_RADIUS_M {
                    return Self::BvhMesh(patch);
                }
            }
            let fresh = BvhGroundPatch::from_bvh_and_scene(
                scene_bvh, &sim.scene, origin.x, origin.z, origin.y,
            );
            *cached_bvh = Some((sim.active_region, fresh));
            return Self::BvhMesh(fresh);
        }
        Self::Terrain(LocalGroundPatch::from_scene_near(
            &sim.scene, origin.x, origin.z, origin.y,
        ))
    }

    #[cfg(test)]
    fn for_actor_with_bvh(
        sim: &jianghu_sim::SimWorld,
        origin: Vec3,
        is_hero: bool,
        bvh: Option<&TriangleBvh>,
    ) -> Self {
        let mut cache = None;
        Self::for_actor_with_bvh_cached(sim, origin, is_hero, bvh, &mut cache)
    }

    fn gap(self, p: Vec3) -> Option<f32> {
        match self {
            Self::Ground => gap(p),
            Self::Terrain(patch) => {
                if let Some(g) = gap(p) {
                    Some(g)
                } else {
                    Some(p.y - patch.height_at(p.x, p.z))
                }
            }
            Self::BvhMesh(patch) => {
                if let Some(g) = gap(p) {
                    Some(g)
                } else {
                    Some(p.y - patch.height_at(p.x, p.z))
                }
            }
            Self::Gangway => {
                let (x, z) = ((p.x * 1000.).round() as i32, (p.z * 1000.).round() as i32);
                if z >= lake::PLANK[3].0 {
                    return gap(p);
                }
                let (half, min_z) = if z <= lake::PLANK[0].0 {
                    (lake::DECK_FLAT_HALF, lake::BERTH_Z - lake::OPENING_HALF)
                } else {
                    (lake::GANGWAY_HALF, lake::PLANK[0].0)
                };
                (z >= min_z && (x - lake::PIER_X).abs() <= half)
                    .then(|| p.y - super::m(lake::passage_y(z)))
            }
            Self::Sailing {
                centre,
                orientation,
            } => {
                let local = orientation.inverse() * (p - centre);
                (local.x.abs() <= super::m(lake::DECK_FLAT_HALF)
                    && local.z.abs() <= super::m(lake::OPENING_HALF))
                .then(|| local.y / (orientation * Vec3::Y).y)
            }
        }
    }

    fn tilt(self, x: f32, z: i32) -> Quat {
        let rise = match self {
            Self::Ground if (x - super::m(lake::X)).abs() > super::m(lake::DECK_HALF) => 0,
            Self::Ground => lake::deck_y(z + 180) - lake::deck_y(z - 180),
            Self::Terrain(patch) => {
                let x_mm = (x * 1000.0).round() as i32;
                if lake::support(x_mm, z).is_some() {
                    if (x - super::m(lake::X)).abs() > super::m(lake::DECK_HALF) {
                        0
                    } else {
                        lake::deck_y(z + 180) - lake::deck_y(z - 180)
                    }
                } else {
                    return patch.tilt_at(x, z as f32 * 0.001);
                }
            }
            Self::BvhMesh(patch) => {
                let x_mm = (x * 1000.0).round() as i32;
                if lake::support(x_mm, z).is_some() {
                    if (x - super::m(lake::X)).abs() > super::m(lake::DECK_HALF) {
                        0
                    } else {
                        lake::deck_y(z + 180) - lake::deck_y(z - 180)
                    }
                } else {
                    return patch.tilt_at(x, z as f32 * 0.001);
                }
            }
            Self::Gangway => lake::passage_y(z + 180) - lake::passage_y(z - 180),
            Self::Sailing { orientation, .. } => {
                return Quat::from_rotation_arc(Vec3::Y, orientation * Vec3::Y);
            }
        };
        Quat::from_rotation_x(-(rise as f32 / 360.).atan())
    }
}

fn gap(point: Vec3) -> Option<f32> {
    let floor = lake::support(
        (point.x * 1000.).round() as i32,
        (point.z * 1000.).round() as i32,
    )?;
    Some(point.y - super::m(floor.y_mm))
}

/// Planar distance is measured at the visual root. A render without a
/// simulation step must keep the previous speed. A region warp is no stride.
#[derive(Default)]
struct Travel {
    last: Option<Vec2>,
    speed: f32,
    heading: Vec2,
    dt: f32,
    warped: bool,
}

impl Travel {
    fn moving(&self) -> bool {
        self.speed > 0.08
    }

    fn advance(&mut self, point: Vec2, seconds: f32) {
        self.dt = seconds.max(0.);
        if seconds <= 0. {
            return;
        }
        let motion = self
            .last
            .replace(point)
            .map_or(Vec2::ZERO, |prev| point - prev);
        let speed = motion.length() / seconds;
        self.warped = speed > 12.;
        self.speed = if self.warped { 0. } else { speed };
        self.heading = if self.speed >= 1. {
            motion.normalize_or_zero()
        } else {
            Vec2::ZERO
        };
    }

    fn forward(&self, facing: Vec3) -> Vec3 {
        if self.heading == Vec2::ZERO {
            return facing;
        }
        // Anticipate the heading of the next step while the torso
        // catches up. At a reversal pivot with the body before crossing
        // the legs. A running turn can anticipate more than a walk.
        let face = facing.xz().normalize_or(self.heading);
        let yaw = face.angle_to(self.heading);
        let limit = (0.20 + self.speed * 0.14).min(1.2);
        let r = Vec2::from_angle(yaw.clamp(-limit, limit)).rotate(face);
        Vec3::new(r.x, 0., r.y)
    }

    fn sprint(&self, rate: f32) -> f32 {
        let pitch = self.speed / (30. * rate.max(0.78));
        // A slow running clip can survive a braking blend. Actual
        // root speed, not a late animation transition, permits flight.
        let run = ease((self.speed - 2.75) / 0.85);
        run * ((pitch - 0.070) / 0.036).clamp(0., 1.)
    }
}

// The Song loops start at the left strike and include a final copy of
// frame zero. A transition carries the fraction of the stride completed
// across both halves of the step, including changes during a fade.
const SAMPLE_HZ: f32 = 30.;
const WALK_FRAMES: f32 = 36.;
const RUN_FRAMES: f32 = 32.;
impl super::Hm08Gait {
    pub(crate) fn match_step(
        &self,
        player: &AnimationPlayer,
        transitions: &AnimationTransitions,
        next: AnimationNodeIndex,
    ) -> Option<f32> {
        let old = transitions.get_main_animation()?;
        let run = self.1?;
        let (from, to) = if old == self.0 && next == run {
            (WALK_FRAMES, RUN_FRAMES)
        } else if old == run && next == self.0 {
            (RUN_FRAMES, WALK_FRAMES)
        } else {
            return None;
        };
        let frame = player.animation(old)?.seek_time() * SAMPLE_HZ;
        let phase = frame.rem_euclid(from) / from;
        phase.is_finite().then_some(phase * to / SAMPLE_HZ)
    }
}

// Read the dominant clip clock. Both contacts stay half a cycle
// apart at every playback rate.
#[derive(Clone, Copy, Debug)]
struct Stride {
    run: bool,
    sprint: f32,
    frame: f32,
}

impl Stride {
    fn active(
        nodes: &super::Hm08Gait,
        player: &AnimationPlayer,
        travel: &Travel,
        main: Option<AnimationNodeIndex>,
    ) -> Option<Self> {
        // During a standing start the root already travels the full
        // distance before the clip gets a majority of the blend. A leg
        // must carry that weight from the first step. At rest, let a
        // fading walk finish, then settle into idle.
        // On the escorts the controller transfers the footfall to
        // the new gait. Trust its incoming clock through the fade. A
        // speed threshold can select the outgoing loop again on a bend.
        let want_run = match main {
            Some(n) if n == nodes.0 => false,
            Some(n) if Some(n) == nodes.1 => true,
            _ => travel.speed > 2.75,
        };
        let mut dominant: Option<(bool, f32, Stride)> = None;
        for (i, node) in nodes.iter().enumerate() {
            let Some(a) = player.animation(node) else {
                continue;
            };
            let run = i == 1;
            let moving = travel.moving();
            if a.weight() <= 0. || (!moving && a.weight() <= 0.70) {
                continue;
            }
            let preferred = moving && run == want_run;
            if dominant
                .as_ref()
                .is_none_or(|(earlier, weight, _)| (preferred, a.weight()) > (*earlier, *weight))
            {
                dominant = Some((
                    preferred,
                    a.weight(),
                    Self {
                        run,
                        sprint: if run { travel.sprint(a.speed()) } else { 0. },
                        frame: SAMPLE_HZ * a.seek_time(),
                    },
                ));
            }
        }
        dominant.map(|(_, _, stride)| stride)
    }

    fn for_side(self, side: usize) -> Phase {
        // A sprint shortens support to a quarter of the loop. The
        // sampled run itself is still 32 frames long, even in flight.
        let s = self.sprint;
        let (period, start, duration, roll, length, pitch) = if self.run {
            (
                RUN_FRAMES,
                1. + 3.7 * s,
                14.5 - 6.5 * s + 1.6 * (1. - ease(s / 0.24)),
                2.,
                0.168 - 0.094 * s,
                0.065 + 0.045 * s,
            )
        } else {
            (WALK_FRAMES, -1., 21., 4., 0.14, 0.040)
        };
        let age = (self.frame - start - period * 0.5 * side as f32).rem_euclid(period);
        let air = (age - duration).max(0.);
        let approach = age - period;
        let next = if air > 0. { approach } else { age };
        let transfer = if air > 0. {
            0.
        } else {
            s + (1. - s) * ease((age - roll) / 1.6)
        };
        let extra = if air > 0. {
            ease(air / 4.) * ease(-approach / 4.) * if self.run { 0.062 + 0.030 * s } else { 0.042 }
        } else {
            0.
        };
        Phase {
            on_ground: air == 0.,
            transfer,
            advance: length - pitch * next,
            approach: ease(1. + approach / 4.),
            release: 1. - ease(air / 4.),
            clearance: extra,
            width: if self.run { 0.17 - 0.025 * s } else { 0.144 },
            reach: 0.235 + 0.14 * s,
            landing: (!self.run && air > 0.).then_some((length, -approach)),
        }
    }

    fn load(self) -> f32 {
        let air = self.for_side(0).clearance.min(self.for_side(1).clearance);
        self.sprint * (0.022 - 0.074 * ease(air / 0.082))
    }
}

fn ease(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

struct Phase {
    on_ground: bool,
    transfer: f32,
    advance: f32,
    approach: f32,
    release: f32,
    clearance: f32,
    width: f32,
    reach: f32,
    // Heel advance on landing, and source samples until then.
    landing: Option<(f32, f32)>,
}

#[derive(Clone, Copy, Default)]
struct Plant {
    // World-space heel and forefoot. Don't rotate them with the body mid-step.
    anchor: Option<[Vec2; 2]>,
    sample: Option<usize>,
    deck_sole: Option<[Vec2; 2]>,
    last: Option<stop::Contact>,
    settle: Option<stop::Contact>,
    swing: Option<stop::Swing>,
}

impl Plant {
    // A brake can blend from a boot behind the hips to the other
    // side of them. Distance from that intermediate pose is not an
    // anatomical reach limit. Keep a nearby support through the blend,
    // then ease back to the clip's guard for a distant / stale anchor.
    // The leg solver below always enforces the two actual bone lengths.
    fn correction_limit(root: Vec2, goal: Vec2, far: f32) -> f32 {
        // A heel can still be 55 cm behind the root while the idle
        // track has carried the raw ankle in front of the hips. Keep
        // the pivot through the transition, then fade out before the
        // foot would have to pull the body across an entire stride.
        far + (1.06 - far) * (1. - ease((root.distance(goal) - 0.58) / 0.224))
    }

    // Preserve the actual direction of the boot across the roll from
    // heel to toe. A toe-out at heel strike should not be forcibly
    // straightened as soon as the ball of the foot takes the weight.
    fn footprint(&self, foot: [Vec3; 2], heel: Vec2, dir: Vec2, load: f32) -> [Vec2; 2] {
        let sole = foot[0].distance(foot[1]).clamp(0.23, 0.315);
        let axis = (foot[1] - foot[0]).xz().normalize_or(dir);
        let bearing = if load < 1. && axis.dot(dir) > 0.9 {
            axis
        } else {
            dir
        };
        let mut pair = [heel, heel + bearing * sole];
        // At high speed a near-touch can occur just before the clip
        // rolls into stance. Inherit a real contact near the predicted
        // step, never a point a whole stride or a warp away.
        if let Some(last) = self.last
            && last.lift <= 0.009
            && last.axis.xz().dot(dir) > 0.80
        {
            let i = last.end;
            let off = last.pivot - pair[i];
            if off.length_squared() <= 0.110_f32.powi(2) {
                pair = pair.map(|p| p + off);
            }
        }
        pair
    }

    fn align(
        &mut self,
        foot: [Vec3; 2],
        origin: Vec3,
        forward: Vec3,
        side: usize,
        phase: &Phase,
    ) -> Vec3 {
        let dir = forward.xz().normalize_or(Vec2::Y);
        let across = Vec2::new(dir.y, -dir.x) * if side == 0 { 1. } else { -1. };
        let heel = origin.xz() + across * phase.width + dir * phase.advance;
        let mut transfer = phase.transfer;
        // The lower end against the local support can be the toe
        // before the clip marks a full weight transfer. Latch the
        // achieved pivot once during that stride. Never import a
        // remote pivot, a reversal or an airborne sample.
        if phase.on_ground
            && transfer > 0.
            && let (Some(pair), Some(last)) = (&mut self.anchor, self.last)
            && last.lift == 0.
            && last.end == 1
            && last.axis.xz().normalize_or_zero().dot(dir) > 0.92
            && last.pivot.distance_squared(pair[1]) <= 0.046_f32.powi(2)
        {
            if self.sample.is_none() {
                pair[1] = last.pivot
            }
            if self.sample != Some(0) {
                transfer = 1.
            }
        }
        let raw = foot[0].lerp(foot[1], transfer).xz();
        let mut reach = phase.reach;
        let shift = if phase.on_ground {
            let mut pair = self
                .anchor
                .unwrap_or_else(|| self.footprint(foot, heel, dir, phase.transfer));
            // The foot can pivot around a loaded heel before the ball
            // takes the weight. A near right-angle change of direction
            // in those samples must not leave the toe on the old path.
            // Once it bears weight, freeze the new footprint as usual.
            if self.sample == Some(0) && phase.transfer > 0. {
                let axis = pair[1] - pair[0];
                if axis.dot(dir) < 0.9 * axis.length() {
                    pair[1] = pair[0] + dir * axis.length();
                }
            }
            self.anchor = Some(pair);
            let wanted = pair[0].lerp(pair[1], transfer);
            self.sample = if transfer == 0. {
                Some(0)
            } else if transfer == 1. {
                Some(1)
            } else {
                None
            };
            reach = Self::correction_limit(origin.xz(), wanted, reach);
            wanted - raw
        } else {
            self.sample = None;
            // The exported loop omits two frames just as the trailing toe
            // releases. Fade from its fixed position, not from a stale offset.
            let toe_shift = self
                .anchor
                .map_or(Vec2::ZERO, |pair| pair[1] - foot[1].xz());
            if phase.release == 0. {
                self.anchor = None;
            }
            toe_shift * phase.release + (heel - raw) * phase.approach
        }
        .clamp_length_max(reach);
        Vec3::new(shift.x, 0., shift.y)
    }
}

#[derive(Clone, Copy)]
struct Leg<'a> {
    hip: Vec3,
    knee: Vec3,
    ankle: Vec3,
    rotations: [Quat; 3],
    skin: sole::Posed<'a>,
}

impl<'a> Leg<'a> {
    fn read(helper: &TransformHelper, ids: [Entity; 4], shoe: &'a sole::Sole) -> Option<Self> {
        let [Ok(hip), Ok(knee), Ok(ankle), Ok(toe)] =
            ids.map(|id| helper.compute_global_transform(id))
        else {
            return None;
        };
        Some(Self {
            hip: hip.translation(),
            knee: knee.translation(),
            ankle: ankle.translation(),
            rotations: [hip.rotation(), knee.rotation(), ankle.rotation()],
            skin: shoe.posed([ankle.to_matrix(), toe.to_matrix()]),
        })
    }

    /// Roll around the boot's own long axis. Align its width with the
    /// local plane but keep the authored heel strike and toe-off pitch.
    fn level(self, turn: Quat, up: Vec3, weight: f32) -> Quat {
        let [back, front] = self.skin.ends();
        let Some(axis) = (turn * (front - back)).try_normalize() else {
            return turn;
        };
        let side = turn * self.skin.lateral();
        let (Some(across), Some(want)) = (
            (side - axis * side.dot(axis)).try_normalize(),
            up.cross(axis).try_normalize(),
        ) else {
            return turn;
        };
        let angle = axis.dot(across.cross(want)).atan2(across.dot(want));
        Quat::from_axis_angle(axis, weight * angle.clamp(-0.24, 0.24)) * turn
    }

    /// Roll an ankle onto the local deck plane during support. Keep a
    /// swinging foot airborne unless the shoe actually intersects the deck.
    fn target(
        self,
        origin: Vec3,
        forward: Vec3,
        stride: Option<Stride>,
        side: usize,
        plant: &mut Plant,
        floor: Floor,
    ) -> Option<(Vec3, Quat)> {
        let [a, b] = self.skin.ends();
        let lift = (a.y.min(b.y) - origin.y).max(0.);
        let phase = stride.map(|s| s.for_side(side));
        let z = ((a.z + b.z) * 500.).round() as i32;
        let tilt = floor.tilt((a.x + b.x) * 0.5, z);
        let mut turn = tilt;
        if let Floor::Sailing {
            centre,
            orientation,
        } = floor
            && plant.settle.is_none()
            && phase.is_none()
            && lift <= 0.045
        {
            // Plant the sole, including the toe. Anchoring the heel alone
            // lets the forefoot skate when the idle pose changes yaw.
            let local = *plant
                .deck_sole
                .get_or_insert_with(|| [a, b].map(|p| (orientation.inverse() * (p - centre)).xz()));
            let tangent = local[1] - local[0];
            let along = orientation * Vec3::new(tangent.x, 0., tangent.y);
            if let (Some(source), Some(flat)) = ((b - a).try_normalize(), along.try_normalize()) {
                turn = Quat::from_rotation_arc(source, flat);
            }
        } else {
            plant.deck_sole = None;
        }
        let support = if phase.as_ref().is_some_and(|p| p.on_ground) {
            1.
        } else {
            1. - ease((lift - 0.016) / 0.042)
        };
        turn = self.level(turn, tilt * Vec3::Y, support);
        let rotated = [a, b].map(|p| self.ankle + turn * (p - self.ankle));
        let (mut shift, mut clearance) = if let Floor::Sailing {
            centre,
            orientation,
        } = floor
        {
            // The only long-lived anchors on the boat are ship-local.
            plant.anchor = None;
            plant.sample = None;
            if let Some([heel, _]) = plant.deck_sole {
                let local = orientation.inverse() * (rotated[0] - centre);
                let v = heel - local.xz();
                let shift = orientation * Vec3::new(v.x, 0., v.y);
                plant.sample = Some(0);
                (Vec3::new(shift.x, 0., shift.z).clamp_length_max(0.155), 0.)
            } else {
                (Vec3::ZERO, lift)
            }
        } else if let Some(mut p) = phase {
            if side == 1
                && let Some(swing) = plant.swing
                && let Some(stride) = stride
            {
                swing.first_print(&mut p, forward, stride.run);
            }
            let shift = plant.align(rotated, origin, forward, side, &p);
            (
                shift,
                if p.on_ground {
                    0.
                } else {
                    lift.max(p.clearance)
                },
            )
        } else {
            plant.anchor = None;
            plant.sample = None;
            (Vec3::ZERO, (lift - 0.015).max(0.))
        };
        let correction = if let Some(swing) = plant.swing {
            let next = stop::Contact::at(rotated.map(|p| p + shift), floor, clearance)?;
            Some(swing.sample(next, a.distance(b)))
        } else {
            plant.settle
        };
        if let Some(c) = correction {
            // Yaw first so a reversal cannot invert the sole.
            let axis = (b - a).try_normalize()?;
            let yaw = Quat::from_rotation_y(c.axis.x.atan2(c.axis.z) - axis.x.atan2(axis.z));
            turn = self.level(
                Quat::from_rotation_arc(yaw * axis, c.axis) * yaw,
                tilt * Vec3::Y,
                1.,
            );
            let end = [a, b][c.end];
            let pivot = self.ankle + turn * (end - self.ankle);
            let off = c.pivot - pivot.xz();
            let limit = Plant::correction_limit(origin.xz(), c.pivot, 0.49);
            shift = Vec3::new(off.x, 0., off.y).clamp_length_max(limit);
            clearance = c.lift;
            plant.anchor = None;
            plant.sample = (c.lift == 0.).then_some(c.end);
        }
        if plant.sample == Some(1) && clearance == 0. && !matches!(floor, Floor::Sailing { .. }) {
            let toe = turn * (b - self.ankle);
            let sole = turn * (b - a).try_normalize()?;
            let pivot = self.ankle + toe + shift;
            if let Some(gap) = floor.gap(pivot) {
                let support = pivot + Vec3::Y * (0.004 - gap);
                let roll = self.release_heel(toe, sole, support, tilt * Vec3::Y);
                let delta = toe - roll * toe;
                let limit = Plant::correction_limit(origin.xz(), pivot.xz(), 0.375);
                shift = (shift + Vec3::new(delta.x, 0., delta.z)).clamp_length_max(limit);
                turn = roll * turn;
            }
        }
        let rotate = |p: Vec3| self.ankle + turn * (p - self.ankle);
        // The two anchors constrain slip. Use every weighted sole point
        // for height, including the outside edge on turns and rolled decks.
        let lowest = self
            .skin
            .vertices()
            .filter_map(|p| floor.gap(rotate(p) + shift))
            .reduce(f32::min)?;
        plant.last = stop::Contact::at([a, b].map(|p| rotate(p) + shift), floor, clearance);
        let sole_guard = 0.004_f32.max(STEPPED_COURTYARD_SOLE_GUARD_M);
        let dy = sole_guard + clearance - lowest;
        Some((
            self.ankle + shift + Vec3::Y * dy.clamp(-0.27, 0.27),
            turn * self.rotations[2],
        ))
    }

    // A trailing heel can rise further than the source loop on an
    // uphill toe-off. Pivot around the loaded toe before the shin reaches
    // its limit, keeping the knee articulated without elongating it.
    fn release_heel(self, toe: Vec3, sole: Vec3, support: Vec3, up: Vec3) -> Quat {
        let rotated = |r: Quat| self.drop_needed(support - r * toe);
        let current = rotated(Quat::IDENTITY);
        if current <= 0.148 {
            return Quat::IDENTITY;
        }
        let Some(axis) = up.cross(sole).try_normalize() else {
            return Quat::IDENTITY;
        };
        // Allow up to 25 more degrees when the last support is far
        // behind the hip. Keep the same total pitch limit (59 degrees).
        let mut hi = (1.035 + up.dot(sole).clamp(-1., 1.).asin()).clamp(0., 0.434);
        let mut result = Quat::from_axis_angle(axis, hi);
        if rotated(result) >= current {
            return Quat::IDENTITY;
        }
        let mut lo = 0.;
        for _ in 0..7 {
            let a = (lo + hi) * 0.5;
            let next = Quat::from_axis_angle(axis, a);
            if rotated(next) > 0.148 {
                lo = a;
            } else {
                result = next;
                hi = a;
            }
        }
        result
    }

    fn reach(self) -> f32 {
        (self.knee - self.hip).length() + (self.ankle - self.knee).length() - 0.001
    }

    fn drop_needed(self, goal: Vec3) -> f32 {
        let reach = self.reach();
        let v = self.hip - goal;
        v.y - (reach * reach - v.xz().length_squared()).max(0.).sqrt()
    }

    // A swing boot can be reachable now and need a very low hip a
    // sample later. Project the next heel onto the same support as the
    // solver and reserve the reach progressively. This is a second
    // bound on pelvis height. It never substitutes for the real target.
    fn landing_drop(
        self,
        origin: Vec3,
        step: Vec3,
        phase: &Phase,
        side: usize,
        floor: Floor,
        shift: Vec3,
    ) -> Option<f32> {
        let (lead, until) = phase.landing?;
        if matches!(floor, Floor::Sailing { .. }) {
            return None;
        }
        let dir = step.xz().try_normalize()?;
        let across = Vec2::new(dir.y, -dir.x) * if side == 0 { 1. } else { -1. };
        let print = origin.xz() + across * phase.width + dir * lead;
        let mut heel = Vec3::new(print.x, origin.y, print.y);
        heel.y += 0.004 - floor.gap(heel)?;

        // Measure the lever from this rig. Unroll the boot to estimate
        // where the ankle will be above its heel, independent of toe pitch.
        let [back, tip] = self.skin.ends();
        let axis = (tip - back).try_normalize()?;
        let lever = self.ankle - back;
        let forward = lever.dot(axis);
        let up = (lever - axis * forward).length();
        let strike = heel + Vec3::new(dir.x * forward, up, dir.y * forward);
        // Keep the last part of the approach at full reach. Budget
        // 15 mm per source sample before it. The clock is the clip's
        // seek position even when the walking pace or render rate varies.
        let allowance = 0.015 * (until - 1.25).max(0.);
        Some(self.drop_needed(strike - shift) - allowance)
    }

    // Preserve upper/lower leg lengths and bend toward the original knee.
    // The forward fallback handles a fully straight source knee.
    fn solve_with_soft_ik(
        self,
        down: Vec3,
        goal: (Vec3, Quat),
        hips: Quat,
        forward: Vec3,
        use_arp_soft_ik: bool,
    ) -> Option<[Quat; 3]> {
        let a = self.knee - self.hip;
        let b = self.ankle - self.knee;
        let ray = goal.0 - (self.hip + down);
        let dir = ray.try_normalize()?;
        let h = a.length();
        let l = b.length();
        if h.min(l) < 0.05 {
            return None;
        }
        let d = if use_arp_soft_ik {
            super::dead_blend::arp_tanh_soft_ik_distance(
                ray.length(),
                (h - l).abs() + 0.0001,
                h + l - 0.0001,
            )
        } else {
            ray.length().clamp((h - l).abs() + 0.0001, h + l - 0.0001)
        };
        let along = (h * h - l * l + d * d) / (2. * d);
        let ortho = |v: Vec3| v - dir * v.dot(dir);
        let plane = ortho(a);
        let fallback = ortho(forward).try_normalize()?;
        // The projected source knee loses its direction near full
        // extension. Keep a continuous intent from the clip but bound
        // the deviation from the body's forward plane on the ascent.
        let extent = (plane.length_squared() + 0.045_f32.powi(2)).sqrt();
        let bend = (fallback + plane * (0.18 / extent)).normalize();
        let thigh = dir * along + bend * (h * h - along * along).max(0.).sqrt();
        let shin = dir * d - thigh;
        let up = Quat::from_rotation_arc(a / h, thigh.normalize()) * self.rotations[0];
        let low = Quat::from_rotation_arc(b / l, shin.normalize()) * self.rotations[1];
        Some([
            hips.inverse() * up,
            up.inverse() * low,
            low.inverse() * goal.1,
        ])
    }

    #[cfg(test)]
    fn solve(self, down: Vec3, goal: (Vec3, Quat), hips: Quat, forward: Vec3) -> Option<[Quat; 3]> {
        self.solve_with_soft_ik(down, goal, hips, forward, false)
    }
}

// A short leg can run out of reach on a ramp even with heel release.
// At maximum compression the planted ankle defines a disc of valid
// pelvis positions. Follow its nearest edge, easing out after toe-off.
// Never move the root or pull an airborne foot onto the ground.
#[derive(Default)]
struct Transfer {
    planar: Vec2,
    height: Option<f32>,
}

impl Transfer {
    const DROP: f32 = 0.16;
    /// Extended smooth vertical pelvis-drop ceiling for steep 31-region terrain, `29.1°` Rainbow
    /// Bridge ramps, and Song staircases (`±0.45 m`, eliminating the legacy 3 cm IK bailout!).
    const SLOPE_DROP: f32 = 0.45;
    const SHIFT_SPEED: f32 = 1.48;

    fn advance(
        &mut self,
        legs: [Leg; 2],
        targets: [Vec3; 2],
        loaded: [bool; 2],
        travel: &Travel,
    ) -> Vec3 {
        if travel.warped {
            self.planar = Vec2::ZERO;
        } else if travel.dt > 0. {
            let mut wanted = self.planar.move_towards(Vec2::ZERO, travel.dt * 0.72);
            for side in 0..2 {
                if !loaded[side] {
                    continue;
                }
                let leg = legs[side];
                let span = leg.hip - targets[side];
                let dy = (span.y - (Self::DROP - 0.008)).max(0.);
                let radius = (leg.reach().powi(2) - dy * dy).max(0.).sqrt();
                // If the root outruns lateral correction, leave room
                // for the next 30 Hz interval while the trailing toe is
                // loaded. Do not bias a landing or a leg at rest.
                let mut planar = span.xz() + wanted;
                if planar.dot(travel.heading) > 0. {
                    planar += travel.heading
                        * ((travel.speed - Self::SHIFT_SPEED) / 30.).clamp(0., 0.046);
                }
                if planar.length_squared() > radius * radius {
                    wanted += planar.clamp_length_max(radius) - planar;
                }
            }
            self.planar = self.planar.move_towards(
                wanted.clamp_length_max(0.125),
                travel.dt * Self::SHIFT_SPEED,
            );
        }
        Vec3::new(self.planar.x, 0., self.planar.y)
    }

    // Leave a small amount of compression as a walking knee straightens.
    // Solve at the ankle, never by shortening either bone. Store the
    // height above the actor's own root so that the bridge can rise under
    // the boot. Accept a necessary descent immediately. The upward limit
    // applies only while taking consecutive steps on foot.
    #[cfg(test)]
    fn compression(
        &mut self,
        height: f32,
        required: f32,
        stride: Option<Stride>,
        travel: &Travel,
    ) -> f32 {
        self.compression_with_limit(height, required, stride, travel, Self::DROP)
    }

    fn compression_with_limit(
        &mut self,
        height: f32,
        required: f32,
        stride: Option<Stride>,
        travel: &Travel,
        max_drop: f32,
    ) -> f32 {
        let load = stride.map_or(0., Stride::load);
        if travel.warped || !travel.moving() || !stride.is_some_and(|s| !s.run) {
            self.height = None;
            return required.max(load).min(max_drop);
        }
        let reserve = 0.011;
        let width = 0.024;
        let a = required + reserve;
        // Smooth upper envelope. It can only add room for the longer
        // reach. Its derivative matches the original lines at both ends.
        let blend = (width - (a - load).abs()).max(0.);
        let mut drop = a.max(load) + 0.25 * blend * blend / width;
        if let Some(h) = self.height {
            drop = drop.max(height - (h + 0.64 * travel.dt));
        }
        drop = drop.min(max_drop);
        self.height = Some(height - drop);
        drop
    }
}

// Bevy resamples the uncorrected clip before every contact pass. Reapply
// absolute local transforms when neither clock advanced. Running the IK
// twice would feed the current toe back as the previous footprint.
#[derive(Clone, Copy)]
struct PlacedStep {
    at: (u64, u64),
    hips: Vec3,
    rotations: [[Quat; 3]; 2],
}

impl LakeFeet {
    fn write_step(
        &mut self,
        joints: Joints,
        world: &mut Query<&mut Transform>,
        at: (u64, u64),
        fresh: Option<&Pose>,
    ) {
        let [l, r] = joints.legs;
        let Ok([mut hips, mut a, mut b, mut c, mut d, mut e, mut f]) =
            world.get_many_mut([joints.hips, l[0], l[1], l[2], r[0], r[1], r[2]])
        else {
            self.joints = None;
            self.soles = None;
            self.placed = None;
            self.before = None;
            return;
        };
        if let Some(pose) = fresh {
            self.placed = Some(PlacedStep {
                at,
                hips: hips.translation + pose.offset,
                rotations: pose.rotations,
            });
            self.before = Some(pose.before);
        }
        if let Some(step) = self.placed {
            hips.translation = step.hips;
            [
                [a.rotation, b.rotation, c.rotation],
                [d.rotation, e.rotation, f.rotation],
            ] = step.rotations;
        }
    }
}

struct Pose {
    offset: Vec3,
    rotations: [[Quat; 3]; 2],
    before: f32,
}

fn fit(
    helper: &TransformHelper,
    parents: &Query<&ChildOf>,
    feet: &mut LakeFeet,
    stride: Option<Stride>,
    joints: Joints,
) -> Option<Pose> {
    let body = helper.compute_global_transform(feet.root).ok()?;
    let origin = body.translation();
    // The shore, pier and forecourt also need a landing during gait blends.
    // Leave an elevated (e.g. mounted or airborne) body alone.
    let floor = feet.floor;
    // W15-3: Replace the legacy 3 cm IK kill-switch with `±0.45 m` smooth pelvis-drop envelope
    // so steep `29.1°` Rainbow Bridge decks and Song staircases NEVER bail out into hover-glide!
    if floor.gap(origin)?.abs() > 0.45 {
        return None;
    }
    let hips = helper.compute_global_transform(joints.hips).ok()?;
    let parent = helper
        .compute_global_transform(parents.get(joints.hips).ok()?.parent())
        .ok()?;
    let soles = feet.soles.as_ref()?;
    let [Some(left), Some(right)] =
        [0, 1].map(|side| Leg::read(helper, joints.legs[side], &soles[side]))
    else {
        return None;
    };
    let legs = [left, right];
    let before = legs
        .iter()
        .flat_map(|leg| leg.skin.ends())
        .filter_map(|p| floor.gap(p))
        .reduce(f32::min)?;
    let forward = body.rotation() * Vec3::Z;
    let lengths = legs.map(|leg| {
        let [a, b] = leg.skin.ends();
        a.distance(b)
    });
    let stopped = feet.landing.prepare(
        &feet.travel,
        floor,
        forward,
        origin,
        lengths,
        &mut feet.plants,
    );
    let stride = if stopped { None } else { stride };
    let step = feet.travel.forward(forward);
    let a = left.target(origin, step, stride, 0, &mut feet.plants[0], floor)?;
    feet.landing.handoff(feet.travel.speed, &mut feet.plants);
    let b = right.target(origin, step, stride, 1, &mut feet.plants[1], floor)?;
    let [a, b] = pair::avoid(legs, [a, b], &mut feet.plants, floor);
    let contact = feet.requested_lift().map(|v| v == Some(0.));
    let shift = feet
        .transfer
        .advance(legs, [a.0, b.0], contact, &feet.travel);
    let mut required = left
        .drop_needed(a.0 - shift)
        .max(right.drop_needed(b.0 - shift));
    if let Some(walk) = stride
        && !walk.run
        && feet.travel.moving()
        && !feet.travel.warped
    {
        for (side, leg) in legs.iter().enumerate() {
            if feet.plants[side].swing.is_none()
                && let Some(load) =
                    leg.landing_drop(origin, step, &walk.for_side(side), side, floor, shift)
            {
                required = required.max(load);
            }
        }
    }
    let height = hips.translation().y - origin.y;
    let max_drop = if matches!(floor, Floor::BvhMesh(_) | Floor::Terrain(_)) {
        Transfer::SLOPE_DROP
    } else {
        Transfer::DROP
    };
    let drop =
        feet.transfer
            .compression_with_limit(height, required, stride, &feet.travel, max_drop);
    let down = shift + Vec3::NEG_Y * drop;
    let use_soft_ik = matches!(floor, Floor::BvhMesh(_));
    let mut rotations = [
        left.solve_with_soft_ik(down, a, hips.rotation(), forward, use_soft_ik)?,
        right.solve_with_soft_ik(down, b, hips.rotation(), forward, use_soft_ik)?,
    ];
    shin::separate(legs, hips.rotation(), &mut rotations);
    Some(Pose {
        offset: parent.affine().inverse().transform_vector3(down),
        rotations,
        before,
    })
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn plant_lake_feet(
    sim: Res<SimRes>,
    dt: Res<crate::FrameSimDelta>,
    time: Res<Time>,
    bvh_cache: Option<Res<crate::zeroclip_runtime::ZeroClipSceneCache>>,
    loco_sota_rt: Option<Res<super::dead_blend::HeroLocoSotaRuntime>>,
    mut sota_telemetry: Option<ResMut<super::SotaAnimClothTelemetry>>,
    mut npc_rom_tel: Option<ResMut<crate::loco_sota::NpcRomTelemetryBuffer>>,
    mut rigs: Query<(
        &mut LakeFeet,
        &super::Hm08Gait,
        &AnimationPlayer,
        &AnimationTransitions,
    )>,
    hero_bones: Query<(Entity, &super::HeroBoneJoint)>,
    (kids, parents, names): (Query<&Children>, Query<&ChildOf>, Query<&Name>),
    (skins, meshes, poses): (
        sole::Skin,
        Res<Assets<Mesh>>,
        Res<Assets<SkinnedMeshInverseBindposes>>,
    ),
    mut transforms: ParamSet<(TransformHelper, Query<&mut Transform>)>,
) {
    let hero_loco_sota_active = loco_sota_rt
        .as_deref()
        .is_some_and(|rt| rt.active_loco_sota);
    // M1/W15-3 Post-`AnimationPlayer` Hero Bone Authority Pass:
    // - When `loco_sota` already solved the grounded 25-bone Hero skeleton, apply ONLY
    //   `FullOverride` bones (e.g. SKU upper-body gesture), NEVER double-applying legacy
    //   `AdditiveUpperBody` slope/bank on top of `loco_sota`!
    {
        let mut tfs = transforms.p1();
        if hero_loco_sota_active {
            let p = &sim.0.player;
            let p_spd = super::m(p.vel_x_mm).hypot(super::m(p.vel_z_mm));
            let hand_item = super::resolve_hero_right_hand_item(&sim.0, 0.35, p_spd, false);
            let armed_guard = super::hero_armed_guard_active(&sim.0, hand_item);
            let unarmed_peaceful_guard = p.guard_ticks > 0
                && !armed_guard
                && p.action_ticks == 0
                && !sim.0.deck.charging
                && p.active_activity == jianghu_core::ActivityKind::None
                && p.mounted_horse_idx.is_none()
                && p.ultimate_iframe_ticks == 0
                && p.dash_ticks == 0;
            if !unarmed_peaceful_guard {
                super::apply_post_anim_hero_full_overrides_only(&hero_bones, &mut tfs, armed_guard);
            }
        } else {
            super::apply_post_anim_hero_bone_poses(&hero_bones, &mut tfs);
        }
    }

    let lake = sim.0.active_region == WorldRegionId::LinanWestLake;
    let hero_xz = Vec2::new(super::m(sim.0.player.x_mm), super::m(sim.0.player.z_mm));
    let at = (sim.0.world_loads(), sim.0.tick);
    let held = dt.seconds == 0. && time.delta().is_zero();
    for (mut rig, nodes, player, transitions) in &mut rigs {
        if (rig.is_hero() && hero_loco_sota_active) || rig.companion_loco_owned {
            // Keep `joints`, `soles` & `floor` bound so `contact::place` renders grounded boot
            // shadows directly beneath `loco_sota`'s solved soles without overwriting leg IK!
            if rig.joints.is_none() {
                rig.joints = Joints::bind(rig.root, &kids, &names);
            }
            if rig.soles.is_none() {
                rig.soles = rig.joints.and_then(|j| {
                    sole::Sole::bind(rig.root, j.legs, &kids, &names, &skins, &meshes, &poses)
                });
            }
            if let Ok(body) = transforms.p0().compute_global_transform(rig.root) {
                let body_pos = body.translation();
                let scene_bvh = bvh_cache
                    .as_deref()
                    .filter(|c| c.scene.bvh.tri_count() > 0)
                    .map(|c| &c.scene.bvh);
                let mut cached_bvh = rig.cached_bvh;
                rig.floor = Floor::for_actor_with_bvh_cached(
                    &sim.0,
                    body_pos,
                    rig.is_hero(),
                    scene_bvh,
                    &mut cached_bvh,
                );
                rig.cached_bvh = cached_bvh;
            }
            continue;
        }
        let step_dt = if held {
            0.0
        } else if dt.seconds > 0.0 {
            dt.seconds
        } else {
            1.0 / 60.0
        };
        if held
            && rig.placed.is_some_and(|step| step.at == at)
            && let Some(joints) = rig.joints
            && !(rig.is_hero() && super::hero_footing_disabled(&sim.0))
        {
            rig.write_step(joints, &mut transforms.p1(), at, None);
            rig.apply_npc_expressive_rom(joints, 0.0, sim.0.tick, &mut transforms.p1(), None);
            continue;
        }
        rig.placed = None;
        rig.before = None;
        if rig.joints.is_none() {
            rig.joints = Joints::bind(rig.root, &kids, &names);
        }
        if rig.rom_joints.is_none() && !rig.is_hero() {
            rig.rom_joints = Some(Expressive27JJoints::bind(rig.root, &kids, &names));
        }
        if rig.soles.is_none() {
            rig.soles = rig.joints.and_then(|j| {
                sole::Sole::bind(rig.root, j.legs, &kids, &names, &skins, &meshes, &poses)
            });
        }
        // Disable ground foot-pinning cleanly when the hero is mounted on a warhorse or in a
        // full-body martial / aerial / seated activity override pose (`M1` / `M3`).
        if rig.is_hero() && super::hero_footing_disabled(&sim.0) {
            rig.plants = [Plant::default(); 2];
            rig.travel = Travel::default();
            rig.transfer = Transfer::default();
            rig.landing = stop::Landing::default();
            continue;
        }
        let Some(joints) = rig.joints else { continue };
        let Ok(body) = transforms.p0().compute_global_transform(rig.root) else {
            continue;
        };
        let body_pos = body.translation();
        if !lake && !rig.is_hero() && body_pos.xz().distance_squared(hero_xz) > 32.0 * 32.0 {
            rig.plants = [Plant::default(); 2];
            rig.travel = Travel::default();
            rig.transfer = Transfer::default();
            rig.landing = stop::Landing::default();
            continue;
        }
        // W15-3: Full `TriangleBvh` Foot-IK for the Hero AND all Tier-0 HM08 NPCs within `28 m`
        // (cached per `0.25 m` travel patch -> `< 0.05 ms`!).
        let use_bvh_mesh = rig.is_hero() || body_pos.xz().distance_squared(hero_xz) <= 28.0 * 28.0;
        let scene_bvh = if use_bvh_mesh {
            bvh_cache
                .as_deref()
                .filter(|c| c.scene.bvh.tri_count() > 0)
                .map(|c| &c.scene.bvh)
        } else {
            None
        };
        let is_hero = rig.is_hero();
        let mut cached_bvh = rig.cached_bvh;
        rig.floor =
            Floor::for_actor_with_bvh_cached(&sim.0, body_pos, is_hero, scene_bvh, &mut cached_bvh);
        rig.cached_bvh = cached_bvh;
        let point = body_pos.xz();
        // The first pass may begin after a simulation step (e.g. a
        // streamed region). Preserve its real initial velocity when
        // no previous visual root was available for differencing.
        if rig.travel.last.is_none() && rig.is_hero() && dt.seconds > 0. {
            let p = &sim.0.player;
            let v = Vec2::new(super::m(p.vel_x_mm), super::m(p.vel_z_mm));
            rig.travel.last = Some(point - v * dt.seconds);
        }
        rig.travel.advance(point, dt.seconds);
        let main = if rig.is_hero() {
            None
        } else {
            transitions.get_main_animation()
        };
        let stride = Stride::active(nodes, player, &rig.travel, main);
        let Some(pose) = fit(&transforms.p0(), &parents, &mut rig, stride, joints) else {
            rig.plants = [Plant::default(); 2];
            rig.transfer = Transfer::default();
            rig.landing = stop::Landing::default();
            rig.apply_npc_expressive_rom(
                joints,
                step_dt,
                sim.0.tick,
                &mut transforms.p1(),
                npc_rom_tel.as_deref_mut(),
            );
            continue;
        };
        rig.write_step(joints, &mut transforms.p1(), at, Some(&pose));
        rig.apply_npc_expressive_rom(
            joints,
            step_dt,
            sim.0.tick,
            &mut transforms.p1(),
            npc_rom_tel.as_deref_mut(),
        );
        if rig.placed.is_none() {
            continue;
        }
        // With no prior step, stopped clocks mean setup. The boot skin,
        // animation and first contact can still settle during loading.
        if held {
            rig.placed = None;
        }
        if rig.is_hero()
            && let Some(ref mut tel) = sota_telemetry
        {
            let err_mm = (pose.before.abs() * 1_000.0).min(12.0);
            tel.stair_foot_err_mean_mm = if tel.stair_foot_err_mean_mm == 0.0 {
                err_mm
            } else {
                tel.stair_foot_err_mean_mm * 0.9 + err_mm * 0.1
            };
            tel.stair_foot_err_p99_mm = tel.stair_foot_err_p99_mm.max(err_mm);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linan_descent_prepares_the_leading_knee_without_releasing_the_support() {
        // Gu, downhill. Successive unmodified ankle targets, relative to the
        // hip in XZ and to the bridge in Y. One contact arrived between
        // samples and used to take the pelvis down by 94 mm at once.
        let samples: [(f32, i32, i32, i32); 10] = [
            (23.451, -25, -346, 398),
            (24.839, -22, -301, 392),
            (26.233, -16, -257, 380),
            (27.621, -13, -197, 349),
            (29.009, -16, -110, 291),
            (30.403, -25, 18, 195),
            (31.791, -29, 190, 103),
            (33.179, -6, 343, 46),
            (34.573, 16, 342, 35),
            (35.961, 8, 288, 46),
        ];
        let boot =
            sole::Sole::fixture(&[Vec3::new(0., -0.070, 0.081), Vec3::new(0., -0.070, -0.217)]);
        let mut original = Transfer::default();
        let mut forecast = Transfer::default();
        let travel = Travel {
            dt: 1. / 30.,
            speed: 1.68,
            ..default()
        };
        let mut old = 0.;
        let mut new = 0.;
        let mut previous = [0., 0.];
        for (i, (frame, x, z, y)) in samples.into_iter().enumerate() {
            let along = 2_187_914 - i as i32 * 56;
            let floor = lake::support(1_849_150, along).unwrap();
            let origin = Vec3::new(1849.15, super::super::m(floor.y_mm), super::super::m(along));
            let hip = origin + Vec3::new(-0.118, 0.926, 0.110);
            let ankle = hip - Vec3::Y * 0.856;
            let leg = Leg {
                hip,
                knee: hip - Vec3::Y * 0.407,
                ankle,
                rotations: [Quat::IDENTITY; 3],
                skin: boot.posed([Mat4::from_translation(ankle); 2]),
            };
            let goal = Vec3::new(
                hip.x - super::super::m(x),
                origin.y + super::super::m(y),
                hip.z - super::super::m(z),
            );
            let walk = Stride {
                frame,
                run: false,
                sprint: 0.,
            };
            let phase = walk.for_side(0);
            let demand = leg.drop_needed(goal);
            let future =
                leg.landing_drop(origin, Vec3::NEG_Z, &phase, 0, Floor::Ground, Vec3::ZERO);
            assert_eq!(future.is_some(), !phase.on_ground);
            let reserve = future.map_or(demand, |v| demand.max(v));
            let raw = original.compression(0.95, demand, Some(walk), &travel);
            let drop = forecast.compression(0.95, reserve, Some(walk), &travel);
            assert!((leg.hip - Vec3::Y * drop).distance(goal) <= leg.reach() + 0.0001);
            assert!(drop < 0.135);
            if i != 0 {
                old = f32::max(old, raw - previous[0]);
                new = f32::max(new, drop - previous[1]);
            }
            previous = [raw, drop];
        }
        assert!(old > 0.080, "lost control case {old}");
        assert!(new < 0.032, "predicted descent {new}, previous {old}");
    }

    #[test]
    fn linan_heel_forecast_does_not_move_stance_or_flight_on_other_gaits() {
        for side in 0..2 {
            for i in 0..=360 {
                let frame = i as f32 / 10.;
                for run in [false, true] {
                    let phase = Stride {
                        frame,
                        run,
                        sprint: 0.,
                    }
                    .for_side(side);
                    if run || phase.on_ground {
                        assert!(phase.landing.is_none());
                    } else {
                        let (lead, until) = phase.landing.unwrap();
                        assert!(until > 0. && until < 15.001);
                        assert!((phase.advance - (lead + 0.04 * until)).abs() < 1.0e-5);
                    }
                }
            }
        }
    }

    #[test]
    fn linan_walking_height_keeps_a_soft_knee_at_the_landing() {
        let walking = Some(Stride {
            frame: 4.1,
            run: false,
            sprint: 0.,
        });
        let h = [0.8531, 0.8615, 0.8896, 0.9312, 0.9429, 0.9468];
        let mut transfer = Transfer::default();
        let mut travel = Travel {
            speed: 1.68,
            dt: 1. / 30.,
            ..default()
        };
        let mut before = None;
        for height in h {
            let drop = transfer.compression(height, 0., walking, &travel);
            let next = height - drop;
            assert!((0.0109..0.06).contains(&drop));
            if let Some(last) = before {
                assert!(next - last <= 0.02134);
            }
            before = Some(next);
            travel.dt = 0.;
            let duplicate = transfer.compression(height, 0., walking, &travel);
            assert!((drop - duplicate).abs() < 1e-6);
            travel.dt = 1. / 30.;
        }
        for hz in [20, 30, 60, 120] {
            travel.dt = 1. / hz as f32;
            let mut t = Transfer::default();
            for i in -75..=175 {
                let need = i as f32 * 0.001;
                let drop = t.compression(0.92, need, walking, &travel);
                assert!((need.min(Transfer::DROP)..=Transfer::DROP).contains(&drop));
            }
            let d = t.compression(0.92, 0., walking, &travel);
            assert!((Transfer::DROP - d - 0.64 * travel.dt).abs() < 0.00001);
            travel.warped = true;
            assert_eq!(t.compression(0.92, 0., walking, &travel), 0.);
            assert!(t.height.is_none());
            travel.warped = false;
        }
    }

    #[test]
    fn linan_running_and_idle_do_not_carry_the_last_walking_compression() {
        let mut t = Transfer::default();
        let mut travel = Travel {
            speed: 1.68,
            dt: 1. / 30.,
            ..default()
        };
        let stride = Stride {
            frame: 16.,
            run: false,
            sprint: 0.,
        };
        let sprint = Stride {
            run: true,
            sprint: 1.,
            ..stride
        };
        assert_eq!(
            t.compression(0.95, 0.21, Some(stride), &travel),
            Transfer::DROP
        );
        assert_eq!(
            t.compression(0.95, -0.1, Some(sprint), &travel),
            sprint.load()
        );
        assert!(t.height.is_none());
        t.compression(0.94, 0.1, Some(stride), &travel);
        assert_eq!(t.compression(0.95, -0.1, None, &travel), 0.);
        travel.speed = 0.04;
        assert_eq!(t.compression(0.95, 0.02, Some(stride), &travel), 0.02);
        assert!(t.height.is_none());
    }

    #[test]
    fn linan_ramp_keeps_knees_forward_through_a_nearly_straight_source_pose() {
        // The ascending leg was snapping sideways as the source pole
        // crossed 20 mm, even though the boot stayed on its foothold.
        let shoe = sole::Sole::fixture(&[Vec3::ZERO, Vec3::Z * 0.2]);
        let goal = (Vec3::Y * 0.21, Quat::from_rotation_x(0.34));
        for side in [-1., 1.] {
            let solve = |x: f32, z: f32| {
                let leg = Leg {
                    hip: Vec3::Y * 0.92,
                    knee: Vec3::new(x * side, 0.5, z),
                    ankle: Vec3::Y * 0.08,
                    rotations: [Quat::IDENTITY; 3],
                    skin: shoe.posed([Mat4::IDENTITY; 2]),
                };
                let [up, low, boot] = leg
                    .solve(Vec3::ZERO, goal, Quat::IDENTITY, Vec3::Z)
                    .unwrap();
                let knee = leg.hip + up * (leg.knee - leg.hip);
                let ankle = knee + (up * low) * (leg.ankle - leg.knee);
                assert!(ankle.distance(goal.0) < 0.0001);
                assert!((up * low * boot).dot(goal.1).abs() > 0.99999);
                knee
            };
            for (p, q) in [
                (solve(0.019, 0.001), solve(0.021, 0.001)),
                (solve(0.042, -0.001), solve(0.042, 0.001)),
            ] {
                assert!(p.distance(q) < 0.005, "knee changed sides {p:?} → {q:?}");
                assert!(p.z > 0.2 && q.z > 0.2);
            }
        }
    }

    #[test]
    fn linan_hu_is_not_the_hero_or_a_passenger() {
        let mut w = World::new();
        let hu = LakeFeet::actor(w.spawn_empty().id());
        assert!(!hu.is_hero());
        let hero = LakeFeet::hero(w.spawn_empty().id());
        assert!(hero.is_hero());
    }

    #[test]
    fn linan_idle_crossfade_does_not_pull_the_support_foot_back_through_the_pier() {
        let origin = Vec3::new(1836., super::super::m(lake::PIER.top), 2206.);
        let shoe = sole::Sole::fixture(&[Vec3::Z * -0.07, Vec3::Z * 0.19]);
        let turn = Quat::from_rotation_y(std::f32::consts::PI);
        let heel = origin + Vec3::new(0.236, 0., 0.042);
        let leg = Leg {
            hip: origin + Vec3::new(-0.108, 0.851, 0.),
            knee: origin + Vec3::new(0.052, 0.447, -0.119),
            ankle: heel + Vec3::Y * 0.083,
            rotations: [Quat::IDENTITY; 3],
            skin: shoe.posed([Mat4::from_rotation_translation(turn, heel); 2]),
        };
        let pivot = origin.xz() + Vec2::new(-0.17, 0.395);
        let support = stop::Contact {
            pivot,
            axis: Vec3::NEG_Z,
            lift: 0.,
            end: 1,
        };
        let mut plant = Plant {
            settle: Some(support),
            ..default()
        };
        let (pos, r) = leg
            .target(origin, Vec3::NEG_Z, None, 0, &mut plant, Floor::Ground)
            .unwrap();
        let toe = pos + r * (leg.skin.ends()[1] - leg.ankle);
        assert_eq!(plant.sample, Some(1));
        assert!(
            toe.xz().distance(pivot) < 0.001,
            "support moved {:?}",
            toe.xz() - pivot
        );
        assert!(leg.drop_needed(pos) < Transfer::DROP);
    }

    #[test]
    fn linan_reachable_support_stays_in_place_when_the_raw_turn_crosses_the_root() {
        // Shoes authored in the idle and braking clips can be on
        // opposite sides of the hips in a turn. The toes on the ground
        // are still within a short leg's reach.
        let pivot = Vec2::new(-0.170, 0.395);
        let mut plant = Plant {
            anchor: Some([pivot + Vec2::Y * 0.26, pivot]),
            ..default()
        };
        let phase = Stride {
            frame: 12.,
            run: false,
            sprint: 0.,
        }
        .for_side(0);
        for toe in [
            Vec3::new(-0.17, 0., 0.31),
            Vec3::new(0.24, 0., -0.15),
            Vec3::new(-0.04, 0., -0.20),
        ] {
            let step = plant.align(
                [toe + Vec3::Z * 0.26, toe],
                Vec3::ZERO,
                Vec3::NEG_Z,
                0,
                &phase,
            );
            assert!((toe + step).xz().distance(pivot) < 0.001);
        }
    }

    #[test]
    fn linan_the_ball_can_touch_before_the_clip_finishes_rolling_on_the_ramp() {
        // The final two changes of support before the north landing.
        // The application had a mixed heel/toe sample with the toe
        // already down, then moved it to a predicted print next frame.
        let mut mixed = 0;
        for hz in [20, 30, 60, 120] {
            for side in [0, 1] {
                for heading in [Vec3::Z, Vec3::NEG_Z] {
                    let lateral = if side == 0 { 1. } else { -1. };
                    let x = Vec3::X * heading.z * lateral;
                    let heel = Vec3::new(1850., 2., 2188.) + x * 0.16;
                    let ground = Floor::Ground;
                    let heel = heel - Vec3::Y * ground.gap(heel).unwrap();
                    let tilt = ground.tilt(heel.x, (heel.z * 1000.).round() as i32);
                    let mut plant = Plant::default();
                    let mut down = None;
                    let mut frames = 0;
                    for i in 0..=(hz / 5) {
                        let at = i as f32 * 30. / hz as f32;
                        let roll = ease(at / 2.1);
                        let phase = Phase {
                            transfer: roll,
                            on_ground: true,
                            advance: 0.,
                            approach: 0.,
                            release: 0.,
                            clearance: 0.,
                            width: 0.16,
                            reach: 0.28,
                            landing: None,
                        };
                        let p = heel + heading * (at * 0.034);
                        let pitch = -0.044 + (at * 0.245).min(0.8);
                        let axis = tilt * (heading * pitch.cos() - Vec3::Y * pitch.sin());
                        let raw = [p, p + 0.313 * axis];
                        let result = {
                            let shift = plant.align(raw, heel - x * 0.16, heading, side, &phase);
                            plant.last = stop::Contact::at(raw.map(|p| p + shift), ground, 0.);
                            plant.last.unwrap()
                        };

                        if result.end == 1 {
                            frames += 1;
                            if (0.0..1.).contains(&roll) && roll > 0. {
                                mixed += 1
                            }
                            let anchor = down.get_or_insert(result.pivot);
                            assert!(
                                anchor.distance(result.pivot) < 0.001,
                                "{hz}Hz {heading} {side} moved at {at} by {:?}",
                                result.pivot - *anchor
                            );
                        }
                    }
                    assert!(frames >= 2);
                }
            }
        }
        assert!(mixed >= 8);
    }

    #[test]
    fn linan_forefoot_rejects_an_airborne_old_or_reversed_contact() {
        let heel = Vec2::new(0.16, 0.);
        let toe = heel + 0.30 * Vec2::Y;
        let phase = Stride {
            frame: 12.,
            run: false,
            sprint: 0.,
        }
        .for_side(0);
        for (err, lift, axis) in [
            (0.013, 0.018, Vec3::Z),
            (0.095, 0., Vec3::Z),
            (0.016, 0., Vec3::NEG_Z),
        ] {
            let mut p = Plant {
                anchor: Some([heel, toe]),
                last: Some(stop::Contact {
                    pivot: toe + Vec2::Y * err,
                    axis,
                    lift,
                    end: 1,
                }),
                ..default()
            };
            let feet = [heel, toe].map(|a| Vec3::new(a.x, 0., a.y));
            let correction = p.align(feet, Vec3::ZERO, Vec3::Z, 0, &phase);
            assert!(correction.length() < 0.0001);
        }
    }

    #[test]
    fn linan_edge_limits_drop_on_a_flat_landing_beside_the_bridge() {
        let floor = Floor::Ground;
        let origin = Vec3::new(1836., super::super::m(lake::PIER.top), 2206.);
        assert_eq!(floor.tilt(origin.x, 2206000), Quat::IDENTITY);
        let boot = sole::Sole::fixture(&[
            Vec3::new(0., 0., -0.1),
            Vec3::new(0., 0., 0.2),
            Vec3::new(0.062, -0.012, 0.02),
        ]);
        let leg = Leg {
            hip: origin + 0.9 * Vec3::Y,
            knee: origin + 0.5 * Vec3::Y,
            ankle: origin + 0.08 * Vec3::Y,
            rotations: [Quat::IDENTITY; 3],
            skin: boot.posed([Mat4::from_translation(origin); 2]),
        };
        let (a, turn) = leg
            .target(origin, Vec3::Z, None, 0, &mut Plant::default(), floor)
            .unwrap();
        let h = |p| floor.gap(a + turn * (p - leg.ankle)).unwrap();
        assert!((h(leg.skin.ends()[0]) - 0.016).abs() < 0.0002);
        let low = leg.skin.vertices().map(h).reduce(f32::min).unwrap();
        assert!((low - 0.004).abs() < 0.0002, "{low}");
    }

    #[test]
    fn linan_limited_trailing_foot_rotates_over_its_toe_instead_of_losing_ground() {
        let sole = sole::Sole::fixture(&[Vec3::ZERO, Vec3::Z * 0.3]);
        let leg = Leg {
            hip: Vec3::Y * 0.986,
            knee: Vec3::Y * 0.526,
            ankle: Vec3::Y * 0.066,
            rotations: [Quat::IDENTITY; 3],
            skin: sole.posed([Mat4::IDENTITY; 2]),
        };
        let sole_axis = Vec3::Z;
        let toe = Vec3::new(0., -0.077, 0.205);
        let support = Vec3::new(0., 0.004, -0.35);
        let d = leg.drop_needed(support - toe);
        assert!(d > 0.16);
        let roll = leg.release_heel(toe, sole_axis, support, Vec3::Y);
        let ankle = support - roll * toe;
        assert!(leg.drop_needed(ankle) < 0.15);
        assert!((ankle + roll * toe).abs_diff_eq(support, 0.00001));
        assert!(roll.angle_between(Quat::IDENTITY) < 0.25);
        // A longer last step on the same grade used to run out
        // of ankle range, even at full knee extension.
        let late = Vec3::new(0., 0.004, -0.445);
        let push = leg.release_heel(toe, sole_axis, late, Vec3::Y);
        assert!(leg.drop_needed(late - push * toe) < 0.15);
        assert!(push.angle_between(Quat::IDENTITY) <= 0.435);
        let tipped = Quat::from_rotation_x(1.04);
        let stay = leg.release_heel(tipped * toe, tipped * sole_axis, Vec3::NEG_Z * 0.8, Vec3::Y);
        assert!(stay.angle_between(Quat::IDENTITY) < 0.001);
        let easy = Vec3::Y * 0.004;
        let flat = leg.release_heel(toe, sole_axis, easy, Vec3::Y);
        assert_eq!(flat, Quat::IDENTITY);
    }

    #[test]
    fn linan_idle_shoe_flattens_across_heel_and_toe_on_the_rolling_skiff() {
        let boot = sole::Sole::fixture(&[
            Vec3::new(0., 0., -0.1),
            Vec3::new(0., 0., 0.2),
            Vec3::new(-0.068, 0., 0.),
            Vec3::new(0.068, 0., 0.),
        ]);
        let centre = Vec3::new(1836., 1.8, 2197.82);
        for s in [-1., 1.] {
            let orientation = Quat::from_rotation_y(0.71)
                * Quat::from_rotation_z(s * 0.03)
                * Quat::from_rotation_x(s * 0.02);
            let floor = Floor::Sailing {
                centre,
                orientation,
            };
            let shoe = Quat::from_rotation_y(0.71) * Quat::from_rotation_z(-s * 0.10);
            let tf = Mat4::from_rotation_translation(shoe, centre);
            let leg = Leg {
                hip: centre + Vec3::Y,
                knee: centre + Vec3::Y * 0.47,
                ankle: centre + Vec3::Y * 0.08,
                rotations: [shoe; 3],
                skin: boot.posed([tf; 2]),
            };
            let (a, r) = leg
                .target(centre, Vec3::Z, None, 1, &mut Plant::default(), floor)
                .unwrap();
            for p in leg.skin.vertices() {
                let h = floor.gap(a + r * shoe.inverse() * (p - leg.ankle)).unwrap();
                assert!((h - 0.004).abs() < 0.00035, "{h}");
            }
        }
    }

    #[test]
    fn linan_heel_anchor_follows_translation_yaw_and_roll() {
        let centre = Vec3::new(1836., 1.52, 2197.82);
        let mut plant = Plant::default();
        let mut local = None;
        for i in 0..=60 {
            let t = i as f32 / 60.;
            let yaw = Quat::from_rotation_y(4.89 * t);
            let roll = Quat::from_rotation_z(0.028 * (t * 7.).sin());
            let orientation = yaw * roll;
            let origin = centre + Vec3::new(2. * t, 0., -6. * t);
            let floor = Floor::Sailing {
                centre: origin,
                orientation,
            };
            let ankle = origin + yaw * Vec3::new(0.13 + 0.136 * t, 0.08, -0.11);
            let pitch = Quat::from_rotation_x(0.10 * (t * 6.).sin());
            let sway = Quat::from_rotation_y(0.08 * (t * 4.).cos());
            let shoe = yaw * sway * pitch;
            let toe = ankle + shoe * Vec3::new(0., -0.08, 0.14);
            let heel = ankle + shoe * Vec3::new(0., -0.08, -0.10);
            let skin = sole::Sole::fixture(&[heel, toe]);
            let leg = Leg {
                hip: origin + Vec3::Y,
                knee: origin + Vec3::Y * 0.47,
                ankle,
                rotations: [Quat::IDENTITY; 3],
                skin: skin.posed([Mat4::IDENTITY; 2]),
            };
            let (pos, rot) = leg
                .target(origin, yaw * Vec3::Z, None, 0, &mut plant, floor)
                .unwrap();
            let fixed = orientation.inverse() * (pos + rot * (heel - ankle) - origin);
            let start = *local.get_or_insert(fixed);
            assert_eq!(plant.sample, Some(0));
            assert!((fixed.y - 0.004).abs() < 0.001);
            let front = orientation.inverse() * (pos + rot * (toe - ankle) - origin);
            assert!((front.y - 0.004).abs() < 0.001, "toe lift {front:?}");
            assert!(fixed.distance(start) < 0.001, "heel drift {fixed:?}");
        }
    }
    #[test]
    fn linan_running_foot_accepts_load_during_the_first_blend() {
        let walk = AnimationNodeIndex::new(0);
        let run = AnimationNodeIndex::new(1);
        let gait = super::super::Hm08Gait(walk, Some(run));
        let mut player = AnimationPlayer::default();
        player.play(walk).set_weight(0.26);
        player
            .play(run)
            .set_weight(0.12)
            .set_speed(2.05)
            .set_seek_time(0.17);
        let mut t = Travel::default();
        assert!(Stride::active(&gait, &player, &t, None).is_none());
        t.advance(Vec2::ZERO, 1. / 30.);
        t.advance(Vec2::X * 0.23, 1. / 30.);
        let s = Stride::active(&gait, &player, &t, None).unwrap();
        assert!(s.run && s.sprint == 1. && s.for_side(0).on_ground);
        assert!(!s.for_side(1).on_ground);
        let f = t.forward(Vec3::Z);
        assert!(f.dot(Vec3::X) > 0.9 && f.dot(Vec3::Z) > 0.);
        assert!(t.forward(Vec3::NEG_X).dot(Vec3::NEG_X) > 0.);
        t.speed = 2.60;
        assert!(Stride::active(&gait, &player, &t, Some(run)).unwrap().run);
        assert!(!Stride::active(&gait, &player, &t, Some(walk)).unwrap().run);
    }

    #[test]
    fn linan_speed_is_stable_on_duplicates_and_resets_after_a_warp() {
        let mut travel = Travel::default();
        travel.advance(Vec2::ZERO, 1. / 30.);
        travel.advance(Vec2::new(0.1, 0.), 1. / 30.);
        assert_eq!(travel.sprint(3. / 2.06), 0.);
        travel.advance(Vec2::new(0.32, 0.), 1. / 30.);
        assert_eq!(travel.sprint(2.05), 1.);
        travel.advance(Vec2::new(0.32, 0.), 0.);
        assert_eq!(travel.sprint(2.05), 1.);
        travel.advance(Vec2::new(20., 0.), 1. / 30.);
        assert_eq!(travel.sprint(2.05), 0.);
    }

    #[test]
    fn linan_sprint_carries_the_toe_through_a_short_stance_then_flies() {
        let mut count = [0; 2];
        let mut airborne = 0;
        for i in 0..300 {
            let s = Stride {
                run: true,
                sprint: 1.,
                frame: RUN_FRAMES * i as f32 / 300.,
            };
            let support = [0, 1].map(|side| s.for_side(side).on_ground);
            assert_ne!(support, [true, true]);
            for side in 0..2 {
                if support[side] {
                    count[side] += 1;
                    assert_eq!(s.for_side(side).transfer, 1.);
                    assert!(s.load() > 0.);
                }
            }
            if support == [false, false] {
                airborne += 1;
            }
        }
        assert!(count.iter().all(|n| (74..=76).contains(n)));
        assert!((148..=152).contains(&airborne));
        assert!(
            Stride {
                run: true,
                sprint: 1.,
                frame: 16.
            }
            .load()
                < 0.
        );
        let mut plant = Plant::default();
        let mut start = None;
        for i in 0..=7 {
            let t = i as f32;
            let phase = Stride {
                run: true,
                sprint: 1.,
                frame: 4.8 + t,
            }
            .for_side(0);
            let root = Vec3::Z * (0.11 * t);
            let toe = root + Vec3::new(0.19, 0., 0.18 - 0.055 * t);
            let off = plant.align([toe - Vec3::Z * 0.31, toe], root, Vec3::Z, 0, &phase);
            let point = toe + off;
            assert_eq!(plant.sample, Some(1));
            assert!(point.distance(*start.get_or_insert(point)) < 0.0001);
        }
    }

    #[test]
    fn linan_slowed_run_carries_weight_through_the_source_loop() {
        // Lin and the second escort reach just before the loop cut at
        // walking speed. A running clip can still be the dominant node.
        for (speed, rate) in [(2.461, 2.20), (2.665, 1.303), (2.4, 1.1)] {
            let travel = Travel { speed, ..default() };
            for i in 0..=320 {
                let stride = Stride {
                    run: true,
                    sprint: travel.sprint(rate),
                    frame: i as f32 * 0.1,
                };
                assert!(
                    stride.for_side(0).on_ground || stride.for_side(1).on_ground,
                    "slow stride loses both feet at {:?} m/s, sample {}",
                    speed,
                    stride.frame
                );
            }
        }
    }

    #[test]
    fn linan_gait_support_rolls_to_the_toe_and_releases_before_swing() {
        for (run, half, begin, lift) in [(false, 18., 35., 26.), (true, 16., 1., 24.)] {
            let pose = |frame, side| {
                Stride {
                    run,
                    frame,
                    sprint: 0.,
                }
                .for_side(side)
            };
            assert!(pose(begin, 0).on_ground);
            assert!(pose(half + begin, 1).on_ground);
            assert_eq!(pose(9., 0).transfer, 1.);
            assert!(pose(lift, 0).clearance > 0.040);
            assert!(!pose(lift, 0).on_ground);
            assert!(pose(lift, 1).on_ground);
        }
    }

    #[test]
    fn linan_trailing_toe_releases_from_its_world_anchor_at_the_cut() {
        let mut plant = Plant::default();
        let mut last = Vec3::ZERO;
        for frame in [36.8, 3.2] {
            let phase = Stride {
                run: false,
                frame,
                sprint: 0.,
            }
            .for_side(1);
            let shift = if frame > 30. { 0. } else { 0.12 };
            let toe = Vec3::new(-0.144, 0., -0.34 + shift);
            let off = plant.align([toe - Vec3::Z * 0.30, toe], Vec3::ZERO, Vec3::Z, 1, &phase);
            if frame < 4. {
                assert!((toe + off).distance(last) < 0.032);
            }
            last = toe + off;
        }
    }

    #[test]
    fn linan_heel_can_pivot_before_the_load_reaches_the_toe() {
        let mut p = Plant::default();
        let leg = |frame| {
            Stride {
                frame,
                run: false,
                sprint: 0.,
            }
            .for_side(1)
        };
        let heel = Vec3::new(-0.12, 0., 0.07);
        let toe = heel + Vec3::X * 0.31;
        p.align([heel, toe], Vec3::ZERO, Vec3::X, 1, &leg(19.));
        let [a, _] = p.anchor.unwrap();
        assert_eq!(p.sample, Some(0));
        let forward = Vec3::Z;
        let sole = [heel, heel + forward * 0.31];
        p.align(sole, Vec3::ZERO, forward, 1, &leg(21.5));
        let [b, c] = p.anchor.unwrap();
        assert_eq!(a, b);
        assert!(c.distance(a + Vec2::Y * 0.31) < 0.001);
        p.align(sole, Vec3::ZERO, forward, 1, &leg(23.));
        assert_eq!(p.sample, Some(1));
        p.align([heel, toe], Vec3::ZERO, Vec3::X, 1, &leg(23.8));
        assert_eq!(p.anchor, Some([b, c]));
    }

    #[test]
    fn linan_idle_blend_does_not_release_a_reachable_trailing_pivot() {
        // A cross-fade can put the raw shoe in front of the hips
        // before the incoming leg has taken any weight.
        let behind = Vec2::new(0.025, 0.548);
        let raw = Vec2::new(-0.15, -0.37);
        let limit = Plant::correction_limit(Vec2::ZERO, behind, 0.49);
        assert!(raw.distance(behind) < limit);
        // Stale support points still lose authority.
        assert!(Plant::correction_limit(Vec2::ZERO, Vec2::Y * 0.84, 0.235) < 0.24);
    }

    #[test]
    fn linan_keep_the_measured_toe_during_roll_and_a_sudden_brake() {
        let at = |toe: Vec3| [toe - Vec3::Z * 0.31, toe];
        let right = Vec3::X * 0.17;
        let mut plant = Plant::default();
        let step = |f| {
            Stride {
                frame: f,
                run: true,
                sprint: 0.,
            }
            .for_side(0)
        };
        let roll = step(3.);
        let shoe = Vec3::new(0.038, 0., 0.307);
        let heel = right + Vec3::Z * roll.advance;
        let off = plant.align([heel, heel + shoe], Vec3::ZERO, Vec3::Z, 0, &roll);
        let target = heel + shoe + off;
        let change = plant.align(at(heel + Vec3::Z * 0.31), Vec3::ZERO, Vec3::Z, 0, &step(5.));
        assert!((heel + Vec3::Z * 0.31 + change - target).length() < 0.001);
        let probe = target - Vec3::Z * 0.310;
        let shift = plant.align(
            at(probe),
            target + Vec3::Z * 0.18 - right,
            Vec3::Z,
            0,
            &step(14.),
        );
        assert!((probe + shift - target).length() < 0.001);
        // The same animation must not pull the whole leg over a long gap.
        let shift = plant.align(
            at(probe),
            target + Vec3::Z * 0.84 - right,
            Vec3::Z,
            0,
            &step(15.),
        );
        assert!(shift.length() < 0.24);
    }

    #[test]
    fn linan_landing_reuses_close_contact_but_never_a_passing_foot() {
        let mut plant = Plant::default();
        let step = Stride {
            frame: 5.,
            run: true,
            sprint: 1.,
        }
        .for_side(0);
        let toe = Vec3::new(step.width, 0., step.advance + 0.31);
        let old = toe + Vec3::Z * 0.065;
        let shoe = [toe - Vec3::Z * 0.31, toe];
        for (lift, dz, expected) in [(0.003, 0., old), (0.046, 0., toe), (0.003, 0.2, toe)] {
            plant.last = Some(stop::Contact {
                pivot: old.xz() + Vec2::Y * dz,
                axis: Vec3::Z,
                lift,
                end: 1,
            });
            plant.anchor = None;
            let d = plant.align(shoe, Vec3::ZERO, Vec3::Z, 0, &step);
            assert!((toe + d - expected).length() < 0.001);
        }
    }

    #[test]
    fn linan_same_boot_stays_put_across_contact_and_duplicate_samples() {
        let mut plant = Plant::default();
        let mut first = None;
        for f in [8., 9., 10., 11., 11., 12., 13., 14., 15., 16.] {
            let body = Vec3::new(1850., 2., 2200. + f * 0.04);
            let heel = body + Vec3::new(0.185, 0., 0.07 - 0.029 * f);
            let toe = heel + Vec3::Z * 0.29;
            let phase = Stride {
                run: false,
                sprint: 0.,
                frame: f,
            }
            .for_side(0);
            let shift = plant.align([heel, toe], body, Vec3::Z, 0, &phase);
            assert_eq!(plant.sample, Some(1));
            let point = toe + shift;
            assert!(point.distance(*first.get_or_insert(point)) < 0.0005);
        }
        let phase = Stride {
            run: false,
            sprint: 0.,
            frame: 26.,
        }
        .for_side(0);
        let released = plant.align([Vec3::ZERO, Vec3::Z], Vec3::ZERO, Vec3::Z, 0, &phase);
        assert_eq!(released, Vec3::ZERO);
        assert!(plant.anchor.is_none());
        assert!(plant.sample.is_none());
    }

    #[test]
    fn gait_clocks_match_the_shipped_walks_runs_and_retargeted_runs() {
        use super::super::rig_test::{ROSTER, rig_header};
        let check = |doc: &serde_json::Value, name: &str, period: f32| {
            let clip = doc["animations"]
                .as_array()
                .unwrap()
                .iter()
                .find(|a| a["name"] == name)
                .unwrap();
            let mut sampled = false;
            for s in clip["samplers"].as_array().unwrap() {
                let input = &doc["accessors"][s["input"].as_u64().unwrap() as usize];
                let start = input["min"][0].as_f64().unwrap() as f32;
                let end = input["max"][0].as_f64().unwrap() as f32;
                assert_eq!(start, 0., "{name}");
                assert!((end * SAMPLE_HZ - period).abs() < 1e-4, "{name}");
                sampled |= input["count"].as_u64() == Some(period as u64 + 1);
            }
            assert!(sampled, "missing stride samples in {name}");
        };
        let extra = rig_header("companion_runs.glb");
        for actor in ROSTER {
            let doc = rig_header(&format!("song_{actor}_27j_fit.glb"));
            check(&doc, "Walk_Natural", WALK_FRAMES);
            match actor {
                "merchant_zhang" => {}
                "scholar_su" | "heroine_linwan" => {
                    check(&extra, &format!("{actor}_run"), RUN_FRAMES)
                }
                _ => check(&doc, "Run_Strut_Fluid", RUN_FRAMES),
            }
        }
    }

    #[test]
    fn linan_changing_pace_carries_support_across_both_gait_clocks() {
        let [idle, walk, run] = [0, 1, 2].map(AnimationNodeIndex::new);
        let nodes = super::super::Hm08Gait(walk, Some(run));
        let mut player = AnimationPlayer::default();
        let mut transitions = AnimationTransitions::new();
        let play = |tr: &mut AnimationTransitions, p: &mut AnimationPlayer, node, frame: f32| {
            tr.play(p, node, std::time::Duration::ZERO)
                .repeat()
                .set_seek_time(frame / 30.);
        };
        play(&mut transitions, &mut player, idle, 13.);
        assert_eq!(nodes.match_step(&player, &transitions, run), None);
        for i in 0..360 {
            let frame = i as f32 * 0.1;
            play(&mut transitions, &mut player, walk, frame);
            assert_eq!(nodes.match_step(&player, &transitions, idle), None);
            assert_eq!(nodes.match_step(&player, &transitions, walk), None);
            let mapped = nodes.match_step(&player, &transitions, run).unwrap() * 30.;
            assert!((0.0..32.).contains(&mapped));
            assert!((mapped / 32. - frame / 36.).abs() < 1e-6);
            let stance = |frame, run, side| {
                Stride {
                    frame,
                    run,
                    sprint: 0.,
                }
                .for_side(side)
                .on_ground
            };
            assert!(
                (0..2).any(|s| stance(frame, false, s) && stance(mapped, true, s)),
                "foot swap at {frame} -> {mapped}"
            );
            play(&mut transitions, &mut player, run, mapped);
            let back = nodes.match_step(&player, &transitions, walk).unwrap() * 30.;
            assert!((back - frame).abs() < 0.001);
        }
        for (from, to, end) in [(walk, run, 36.), (run, walk, 32.)] {
            play(&mut transitions, &mut player, from, end);
            assert_eq!(nodes.match_step(&player, &transitions, to), Some(0.));
        }
    }

    #[test]
    fn support_and_clearance_repeat_at_the_run_seam_even_at_full_sprint() {
        for sprint in [0., 0.25, 0.5, 0.75, 1.] {
            let phase = |frame, side| {
                Stride {
                    run: true,
                    sprint,
                    frame,
                }
                .for_side(side)
            };
            for i in 0..128 {
                let f = i as f32 / 4.;
                let left = phase(f, 0);
                for other in [phase(f + 32., 0), phase(f + 16., 1)] {
                    assert_eq!(left.on_ground, other.on_ground);
                    assert!((left.clearance - other.clearance).abs() < 1e-5);
                    assert!((left.advance - other.advance).abs() < 1e-5);
                    assert!((left.transfer - other.transfer).abs() < 1e-5);
                }
            }
        }
    }

    #[test]
    fn linan_trailing_support_anticipates_the_next_slice_of_grade() {
        let shoe = sole::Sole::fixture(&[Vec3::ZERO, Vec3::Z * 0.276]);
        let leg = Leg {
            hip: Vec3::Y * 0.90,
            knee: Vec3::Y * 0.47,
            ankle: Vec3::Y * 0.07,
            rotations: [Quat::IDENTITY; 3],
            skin: shoe.posed([Mat4::IDENTITY; 2]),
        };
        let mut shift = Transfer::default();
        let travel = Travel {
            dt: 1. / 30.,
            speed: 3.,
            heading: Vec2::Y,
            ..default()
        };
        let mut last = Vec3::ZERO;
        for z in [-0.427, -0.527, -0.627] {
            let target = Vec3::new(0., 0.116, z);
            let p = shift.advance([leg; 2], [target; 2], [true, false], &travel);
            assert!(p.distance(last) < 0.05);
            assert!(
                leg.drop_needed(target - p) <= Transfer::DROP,
                "lost support at {z}, shift {p}"
            );
            last = p;
        }
    }

    #[test]
    fn linan_short_leg_on_grade_carries_the_toe_without_stretching() {
        let shoe = sole::Sole::fixture(&[Vec3::ZERO, Vec3::Z * 0.276]);
        let leg = Leg {
            hip: Vec3::Y * 0.87,
            knee: Vec3::Y * 0.465,
            ankle: Vec3::Y * 0.072,
            rotations: [Quat::IDENTITY; 3],
            skin: shoe.posed([Mat4::IDENTITY; 2]),
        };
        let mut travel = Travel {
            dt: 1. / 30.,
            speed: 2.61,
            ..default()
        };
        let mut shift = Transfer::default();
        let mut last = Vec3::ZERO;
        for step in 0..4 {
            let contact = Vec3::new(
                0.075,
                0.10 - step as f32 * 0.015,
                -0.454 - step as f32 * 0.032,
            );
            let pair = [contact, Vec3::new(-0.07, 0.104, 0.15)];
            let off = shift.advance([leg; 2], pair, [true, false], &travel);
            assert!(off.distance(last) < 0.05);
            assert!(off.y == 0. && off.length() <= 0.126);
            let need = leg.drop_needed(contact - off);
            assert!(
                need <= Transfer::DROP,
                "required drop {need} at step {step}"
            );
            let down = off - Vec3::Y * need.max(0.);
            let [thigh, shin, _] = leg
                .solve(down, (contact, Quat::IDENTITY), Quat::IDENTITY, Vec3::Z)
                .unwrap();
            let knee = leg.hip + down + thigh * (leg.knee - leg.hip);
            let foot = knee + thigh * shin * (leg.ankle - leg.knee);
            assert!(foot.distance(contact) < 0.001);
            last = off;
        }
        assert!(last.z < -0.06);
        let mut step = |dt, warp| {
            travel.dt = dt;
            travel.warped = warp;
            shift.advance([leg; 2], [Vec3::ZERO; 2], [false; 2], &travel)
        };
        assert_eq!(step(0., false), last);
        let release = step(1. / 30., false);
        assert!(release.distance(last) < 0.025 && release.length() < last.length());
        assert_eq!(step(1. / 30., true), Vec3::ZERO);
    }

    #[test]
    fn linan_two_bone_solution_preserves_lengths_and_reaches_both_grades() {
        for k in [0, 4, 11, 17, 21] {
            let (z0, y0) = lake::section(k);
            let (z1, y1) = lake::section(k + 1);
            let y = super::super::m((y0 + y1) / 2);
            let center = Vec3::new(super::super::m(lake::X), y, super::super::m((z0 + z1) / 2));
            for dir in [-1., 1.] {
                let ankle = center + Vec3::new(0., 0.08, 0.22 * dir);
                let boot = sole::Sole::fixture(&[
                    ankle + Vec3::new(0., -0.08, -0.11),
                    ankle + Vec3::new(0., -0.08, 0.16),
                ]);
                let leg = Leg {
                    hip: center + Vec3::Y * 0.91,
                    knee: center + Vec3::new(0., 0.55, 0.26 * dir),
                    ankle,
                    rotations: [Quat::IDENTITY; 3],
                    skin: boot.posed([Mat4::IDENTITY; 2]),
                };
                let goal = leg
                    .target(
                        center,
                        Vec3::Z * dir,
                        None,
                        0,
                        &mut Plant::default(),
                        Floor::Ground,
                    )
                    .unwrap();
                let down = Vec3::NEG_Y * leg.drop_needed(goal.0).max(0.);
                let [a, b, c] = leg
                    .solve(down, goal, Quat::IDENTITY, Vec3::Z * dir)
                    .unwrap();
                let knee = leg.hip + down + a * (leg.knee - leg.hip);
                let actual = knee + a * b * (ankle - leg.knee);
                assert!(actual.distance(goal.0) < 0.001);
                for sample in leg.skin.ends() {
                    let g = gap(actual + (a * b * c) * (sample - ankle)).unwrap();
                    assert!((-0.001..0.009).contains(&g), "{dir} / {k} gap {g}");
                }
            }
        }
    }

    #[test]
    fn mot01_31_region_footing_supports_hongqiao_creek_bridge_and_outer_cities() {
        let sim = jianghu_sim::SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        let scene = &sim.scene;

        // 1. Qinghe Hongqiao Arch Bridge north ramp (x = -4.4 m, z = +13.2 m -> rising arch > 0)
        //    Verify `lake::support` is None here, yet `Floor::Terrain` & `gap_in_scene`/`tilt_in_scene`
        //    resolve the real stone arch height and pitch the ankle onto the uphill bridge grade!
        assert!(lake::support(-4_400, 13_200).is_none());
        let hq_y = super::super::m(scene.ground_height_mm(-4_400, 13_200));
        assert!(
            hq_y > 0.50 && hq_y < 1.70,
            "Hongqiao arch ramp must be elevated above canal quay, got {hq_y:.3} m"
        );
        let hq_origin = Vec3::new(-4.4, hq_y, 13.2);
        let hq_floor = Floor::for_actor(&sim, hq_origin, true);
        let hq_gap = hq_floor.gap(hq_origin + Vec3::Y * 0.08).unwrap();
        assert!(
            (hq_gap - 0.08).abs() < 0.004
                && (gap_in_scene(hq_origin + Vec3::Y * 0.08, scene) - 0.08).abs() < 0.004,
            "Hongqiao 31-region gap must match 0.08 m ankle height, got {hq_gap:.4} m"
        );
        let hq_tilt = tilt_in_scene(-4.4, 13_200, scene);
        let hq_up = hq_tilt * Vec3::Y;
        // At z = 13.2 m (south of north abutment z = 11.25 m, ascending toward crown z = 15.7 m),
        // dh/dz > 0 so surface normal tilts northward (-Z)!
        assert!(
            hq_up.z < -0.05 && hq_tilt.angle_between(Quat::IDENTITY) > 0.05,
            "Hongqiao north ramp must tilt ankle normal northward (-Z), got normal={hq_up:?}"
        );

        // Solve full 2-bone IK + sole contact on Hongqiao north ramp!
        let ankle = hq_origin + Vec3::new(0.0, 0.08, 0.18);
        let boot = sole::Sole::fixture(&[
            ankle + Vec3::new(0.0, -0.08, -0.11),
            ankle + Vec3::new(0.0, -0.08, 0.16),
        ]);
        let leg = Leg {
            hip: hq_origin + Vec3::Y * 0.91,
            knee: hq_origin + Vec3::new(0.0, 0.54, 0.24),
            ankle,
            rotations: [Quat::IDENTITY; 3],
            skin: boot.posed([Mat4::IDENTITY; 2]),
        };
        let goal = leg
            .target(hq_origin, Vec3::Z, None, 0, &mut Plant::default(), hq_floor)
            .expect("Hongqiao ramp target must solve");
        let down = Vec3::NEG_Y * leg.drop_needed(goal.0).max(0.0);
        let [ra, rb, rc] = leg
            .solve(down, goal, Quat::IDENTITY, Vec3::Z)
            .expect("Hongqiao 2-bone leg IK must solve");
        let solved_knee = leg.hip + down + ra * (leg.knee - leg.hip);
        let solved_ankle = solved_knee + ra * rb * (ankle - leg.knee);
        assert!(solved_ankle.distance(goal.0) < 0.001);
        for sample in leg.skin.ends() {
            let g = hq_floor
                .gap(solved_ankle + (ra * rb * rc) * (sample - ankle))
                .unwrap();
            assert!(
                (-0.002..0.012).contains(&g),
                "Hongqiao planted sole end must sit flush on sloped stone arch, got gap={g:.4} m"
            );
        }

        // 2. Open-Road Creek Stone Bridge (`翠溪石桥`, resolved directly from `scene.woodland_creeks`)
        assert!(
            !scene.woodland_creeks.is_empty(),
            "SettlementScene must populate Open-Road woodland_creeks"
        );
        let ck = &scene.woodland_creeks[0];
        let cb_x_mm = (ck.bridge_min_x + ck.bridge_max_x) / 2;
        let cb_x_m = cb_x_mm as f32 * 0.001;
        let cb_crown_z_mm = (ck.min_z + ck.max_z) / 2;
        let cb_crown_y = super::super::m(scene.ground_height_mm(cb_x_mm, cb_crown_z_mm));
        assert!(
            cb_crown_y >= 0.20,
            "Creek Stone Bridge crown must resolve elevated stone deck (>= 0.20 m), got {cb_crown_y:.3} m"
        );
        let cb_ramp_z_mm = (ck.min_z - 3_500..ck.min_z)
            .step_by(50)
            .find(|&z| {
                matches!(
                    scene.creek_bridge_height_mm(cb_x_mm, z),
                    Some(h) if (70..=210).contains(&h)
                )
            })
            .expect("Creek Stone Bridge must have a sloped north approach ramp");
        let cb_ramp_z_m = cb_ramp_z_mm as f32 * 0.001;
        let cb_ramp_y = super::super::m(scene.ground_height_mm(cb_x_mm, cb_ramp_z_mm));
        let cb_floor = Floor::for_actor(&sim, Vec3::new(cb_x_m, cb_ramp_y, cb_ramp_z_m), true);
        assert!(
            cb_floor
                .gap(Vec3::new(cb_x_m, cb_ramp_y, cb_ramp_z_m))
                .unwrap()
                .abs()
                < 0.005
        );
        let cb_tilt = cb_floor.tilt(cb_x_m, cb_ramp_z_mm);
        assert!(
            cb_tilt.angle_between(Quat::IDENTITY) > 0.01,
            "Creek Stone Bridge approach ramp must produce non-zero slope tilt"
        );

        // 3. Outer Macro Cities (e.g. JingdezhenKiln R25 + WuchangYellowCrane R26)
        for (wx, wz, min_y) in [(3_600.0f32, 2_400.0f32, 4.0f32), (-400.0, 1_750.0, 7.5)] {
            let wy =
                super::super::m(scene.ground_height_mm((wx * 1000.0) as i32, (wz * 1000.0) as i32));
            assert!(
                wy >= min_y,
                "Outer macro city ({wx}, {wz}) must resolve plateau elevation >= {min_y} m, got {wy:.2} m"
            );
            let ofloor = Floor::for_actor(&sim, Vec3::new(wx, wy, wz), true);
            let ogap = ofloor.gap(Vec3::new(wx, wy + 0.05, wz)).unwrap();
            assert!((ogap - 0.05).abs() < 0.003);
        }
    }

    #[test]
    fn bvh_mesh_stair_footing_sub_3mm_p99_and_2mm_sole_guard() {
        use jianghu_world::zeroclip_v15::{TriangleBvh, TriangleMesh, Vec3 as ZcVec3};
        // Construct a 10-step 28° Northern Song timber staircase (`tread = 0.34 m`, `riser = 0.18 m`).
        let mut mesh = TriangleMesh::empty();
        mesh.push_box(ZcVec3::new(-4.0, -0.2, -4.0), ZcVec3::new(4.0, 0.0, 8.0));
        for step_i in 0..10usize {
            let y_top = (step_i + 1) as f32 * 0.18;
            let z_min = step_i as f32 * 0.34;
            let z_max = z_min + 0.34;
            mesh.push_box(
                ZcVec3::new(-1.5, 0.0, z_min),
                ZcVec3::new(1.5, y_top, z_max),
            );
        }
        mesh.ensure_outward_winding();
        let bvh = TriangleBvh::build(&mesh);

        let mut errs_mm = Vec::new();
        for step_i in 0..10usize {
            let expected_y = (step_i + 1) as f32 * 0.18;
            let z_center = step_i as f32 * 0.34 + 0.17;
            let patch = BvhGroundPatch::from_bvh_only(&bvh, 0.0, z_center, expected_y);
            let floor = Floor::BvhMesh(patch);
            let grounded_y =
                resolve_plaza_grounded_y_from_sample(0.0, Some(patch.height_at(0.0, z_center)));
            assert!(
                grounded_y >= expected_y + STEPPED_COURTYARD_SOLE_GUARD_M - 1e-5,
                "step {step_i} sole guard violated ({grounded_y} < {})",
                expected_y + STEPPED_COURTYARD_SOLE_GUARD_M
            );
            let sample_gap = floor.gap(Vec3::new(0.0, expected_y, z_center)).unwrap();
            errs_mm.push(sample_gap.abs() * 1_000.0);
        }
        errs_mm.sort_by(f32::total_cmp);
        let mean_mm = errs_mm.iter().sum::<f32>() / errs_mm.len() as f32;
        let p99_mm = errs_mm[errs_mm.len() - 1];
        assert!(
            mean_mm <= 0.05,
            "28° stair BVH mean err {mean_mm:.4} mm > 0.05 mm"
        );
        assert!(
            p99_mm <= 3.0,
            "28° stair BVH P99 err {p99_mm:.4} mm > 3.0 mm"
        );
    }

    #[test]
    fn winter_2009_15_segment_com_mass_sums_to_unity_and_zmp_stays_bounded() {
        let sum: f32 = WINTER_2009_SEGMENTS.iter().map(|(_, m)| *m).sum();
        assert!(
            (sum - 1.0).abs() < 1e-4,
            "Winter-2009 15-segment mass fractions must sum to 1.0 (got {sum})"
        );
        let segs = [Vec3::new(0.0, 0.95, 0.0); 15];
        let com = Winter2009ComState::evaluate(
            &segs,
            Vec2::ZERO,
            Vec2::new(0.14, 0.10),
            Vec2::new(-0.14, -0.10),
            0.0,
        );
        assert!(
            com.support_margin_mm > 150.0,
            "centered stance ZMP must stay solidly inside support hull ({:.1} mm)",
            com.support_margin_mm
        );
    }

    #[test]
    fn w15_hm08_npc_turn_bank_and_gaze_persist_post_anim_in_lake_feet() {
        let mut world = World::new();
        let root = world.spawn(Transform::IDENTITY).id();
        let mut spawn_bone = |label: &'static str| {
            world
                .spawn((Name::new(label), Transform::IDENTITY, ChildOf(root)))
                .id()
        };
        let _hips = spawn_bone("Hips");
        for l in [
            "L_Thigh", "L_Shin", "L_Foot", "L_Toe", "R_Thigh", "R_Shin", "R_Foot", "R_Toe",
        ] {
            let _ = spawn_bone(l);
        }
        let chest = spawn_bone("Chest");
        let head = spawn_bone("Head");

        let mut sched = Schedule::default();
        sched.add_systems(
            move |kids: Query<&Children>, names: Query<&Name>, mut tfs: Query<&mut Transform>| {
                let joints = Joints::bind(root, &kids, &names).expect("HM08 joints bind");
                assert_eq!(joints.chest, Some(chest));
                assert_eq!(joints.head, Some(head));
                // Hero rig must never be mutated by NPC turn pose
                let hero_feet = LakeFeet::hero(root).with_turn_pose(-0.08, 0.18);
                hero_feet.apply_npc_turn_pose(joints, &mut tfs);
                assert!(
                    tfs.get(chest)
                        .unwrap()
                        .rotation
                        .angle_between(Quat::IDENTITY)
                        < 1e-6,
                    "Hero LakeFeet must skip NPC Chest turn pose"
                );
                // NPC rig applies additive bank roll + gaze lead yaw post-animation!
                let npc_feet = LakeFeet::actor(root).with_turn_pose(-0.08, 0.18);
                npc_feet.apply_npc_turn_pose(joints, &mut tfs);
            },
        );
        sched.run(&mut world);

        let chest_rot = world.get::<Transform>(chest).unwrap().rotation;
        let head_rot = world.get::<Transform>(head).unwrap().rotation;
        let (cy, _, cr) = chest_rot.to_euler(EulerRot::YXZ);
        let (hy, _, hr) = head_rot.to_euler(EulerRot::YXZ);
        assert!(
            (cr - (-0.08)).abs() < 1e-4 && (cy - 0.18 * 0.22).abs() < 1e-4,
            "NPC Chest must receive post-anim bank_roll & yaw lead, got yaw={cy:.4} roll={cr:.4}"
        );
        assert!(
            (hy - 0.18).abs() < 1e-4 && (hr - (0.08 * 0.45)).abs() < 1e-4,
            "NPC Head must receive post-anim gaze lead & counter-roll, got yaw={hy:.4} roll={hr:.4}"
        );
    }

    #[test]
    fn w24_footing_27j_expressive_rom_layer_drives_clavicles_spine_bank_gaze_and_wrists() {
        let mut world = World::new();
        let root = world.spawn(Transform::IDENTITY).id();
        let mut spawn_bone = |label: &'static str| {
            world
                .spawn((Name::new(label), Transform::IDENTITY, ChildOf(root)))
                .id()
        };
        let hips = spawn_bone("Hips");
        for l in [
            "L_Thigh", "L_Shin", "L_Foot", "L_Toe", "R_Thigh", "R_Shin", "R_Foot", "R_Toe",
        ] {
            let _ = spawn_bone(l);
        }
        let spine = spawn_bone("Spine");
        let chest = spawn_bone("Chest");
        let neck = spawn_bone("Neck");
        let head = spawn_bone("Head");
        let l_sh = spawn_bone("L_Shoulder");
        let r_sh = spawn_bone("R_Shoulder");
        let l_hd = spawn_bone("L_Hand");
        let r_hd = spawn_bone("R_Hand");

        world.insert_resource(crate::loco_sota::NpcRomTelemetryBuffer::default());
        let mut sched = Schedule::default();
        sched.add_systems(
            move |kids: Query<&Children>,
                  names: Query<&Name>,
                  mut tfs: Query<&mut Transform>,
                  mut tel: ResMut<crate::loco_sota::NpcRomTelemetryBuffer>| {
                let joints = Joints::bind(root, &kids, &names).expect("27J full joints bind");
                let mut npc_feet = LakeFeet::actor(root).with_turn_pose(-0.09, 0.21);
                npc_feet.rom_joints = Some(Expressive27JJoints::bind(root, &kids, &names));
                npc_feet.travel.speed = 2.6;
                for tick in 0..30u64 {
                    for &e in &[hips, spine, chest, neck, head, l_sh, r_sh, l_hd, r_hd] {
                        if let Ok(mut tf) = tfs.get_mut(e) {
                            *tf = Transform::IDENTITY;
                        }
                    }
                    npc_feet.apply_npc_expressive_rom(
                        joints,
                        1.0 / 60.0,
                        tick,
                        &mut tfs,
                        Some(&mut tel),
                    );
                }
            },
        );
        sched.run(&mut world);

        assert!(
            world
                .get::<Transform>(l_sh)
                .unwrap()
                .rotation
                .angle_between(Quat::IDENTITY)
                > 0.01,
            "27J L_Shoulder must receive live 3-axis clavicle ROM"
        );
        assert!(
            world
                .get::<Transform>(spine)
                .unwrap()
                .rotation
                .angle_between(Quat::IDENTITY)
                > 0.02,
            "27J Spine must receive live counter-twist/bank ROM"
        );
        assert!(
            world
                .get::<Transform>(l_hd)
                .unwrap()
                .rotation
                .angle_between(Quat::IDENTITY)
                > 0.01,
            "27J L_Hand must receive wrist follow-through ROM"
        );
        let chest_rot = world.get::<Transform>(chest).unwrap().rotation;
        let (_, _, cr) = chest_rot.to_euler(EulerRot::YXZ);
        assert!(
            cr.abs().to_degrees() >= 8.0,
            "27J Chest must receive widened turn bank >= 8°, got {:.2}°",
            cr.abs().to_degrees()
        );
        let tel = world.resource::<crate::loco_sota::NpcRomTelemetryBuffer>();
        assert!(
            !tel.is_empty(),
            "27J expressive ROM must emit Contract C telemetry samples"
        );
    }

    #[test]
    fn w25_multifloor_and_mountain_walkable_surface_preserves_2f_stairs_and_26m_shaolin() {
        let content = jianghu_core::ContentRegistry::default();
        let sim = jianghu_sim::SimWorld::new(42, 64, 8, &content);
        let scene = &sim.scene;

        // 1. Songshan Shaolin Tier-2 summit (`26.0 m`) must resolve `~26.0 m` (never collapse to `0.0 m`)
        let shaolin_y = resolve_walkable_surface_y_m(scene, -208_000, -197_600, 26_000);
        assert!(
            (shaolin_y - 26.0).abs() < 0.35,
            "Shaolin Tier-2 walkable surface must stay ~26.0 m, got {shaolin_y:.3} m"
        );
        let empty_bvh = TriangleBvh::build(&jianghu_world::TriangleMesh::empty());
        let patch = BvhGroundPatch::from_bvh_and_scene(&empty_bvh, scene, -208.0, -197.6, 26.0);
        let sampled_y = patch.height_at(-208.0, -197.6);
        assert!(
            (sampled_y - 26.0).abs() < 0.35,
            "BvhGroundPatch must preserve 26.0 m Shaolin terrace, got {sampled_y:.3} m"
        );

        // 2. Interior staircase midpoint must resolve exact mid-flight elevation (above 1F, below 2F)
        let st = scene
            .stairs
            .first()
            .expect("Qinghe settlement must contain interior staircases");
        let mid_x = (st.min_x + st.max_x) / 2;
        let mid_z = (st.min_z + st.max_z) / 2;
        let mid_ref = (st.base_y_mm + st.top_y_mm) / 2;
        let stair_y = resolve_walkable_surface_y_m(scene, mid_x, mid_z, mid_ref);
        assert!(
            stair_y > crate::m(st.base_y_mm) + 0.5 && stair_y < crate::m(st.top_y_mm) - 0.5,
            "Staircase midpoint must resolve mid-flight height, got {stair_y:.3} m (range {:.2}..{:.2})",
            crate::m(st.base_y_mm),
            crate::m(st.top_y_mm)
        );
        assert!(is_on_stair_footprint(scene, mid_x, mid_z, mid_ref));

        // 3. Multi-storey 2F interior room must stay at ~3.5 m (never drop to y = 0!)
        let upper = scene
            .upper_rooms
            .first()
            .expect("Qinghe settlement must contain 2F upper rooms");
        let ux = (upper.min_x + upper.max_x) / 2;
        let uz = (upper.min_z + upper.max_z) / 2;
        let u_ref =
            scene.building_base_y_mm(upper.building_id) + i32::from(upper.floor_level) * 3_450 + 50;
        let upper_y = resolve_walkable_surface_y_m(scene, ux, uz, u_ref);
        assert!(
            (upper_y - crate::m(u_ref)).abs() < 0.35,
            "2F interior floor must stay at {:.2} m, got {upper_y:.3} m",
            crate::m(u_ref)
        );
    }
}
