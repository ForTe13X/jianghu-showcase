//! Sculpted Song Dynasty hero (*Xingzhe* wearing Blender-baked `gourd_douli.glb`), authentic
//! multi-role citizens/scholars/monks/winged-`futou` Six Doors constables/armored Bandit Captains
//! (18 Song mineral dyes, zero per-NPC mesh allocation!), quadruped wildlings (`梅花鹿` sika deer,
//! `苍狼` mountain wolves, `山猪` wild boars), focus aim telegraph, and airborne projectiles.

pub mod battle_motion;
mod courser;
#[cfg(test)]
use courser::eval_coach_draft_horse_limb_delta;
use courser::eval_seated_cavalry_kinematics;
pub(crate) use courser::sync_horse_mounts;
pub(crate) mod carried;
pub mod combat_pose;
pub mod dead_blend;
mod equipment;
pub(crate) mod fabric;
mod fitted;
pub(crate) mod footing;
mod grip;
pub(crate) mod headwear;
pub mod npc_kit;
mod opponents;
#[cfg(test)]
mod pose_clock;
pub(crate) mod presence;
#[cfg(test)]
pub(crate) mod rig_test;
pub(crate) mod skin;
pub(crate) mod sleeves;
mod wardrobe;
#[cfg(test)]
mod wardrobe_tests;
pub(crate) mod wicker;
pub(crate) mod yoke;

pub use dead_blend::{SotaAnimClothPlugin, SotaAnimClothTelemetry};
pub(crate) use equipment::{BladeObservation, DrawnBlade, HeroWeaponVisual};

#[cfg(test)]
use crate::chargen_v2::near_camera_actor_visibility_range;
use crate::{
    chargen_v2::{
        LiveSong72JRigSpawned, NearCameraActorCulled, SONG_CITIZEN_72J_RIG_REL_PATH,
        should_hide_near_perspective_actor, verify_song_citizen_72j_rig_glb,
    },
    textures::{ProceduralTextures, SongMaterialFactory},
};
use bevy::{
    animation::{AnimationTargetId, graph::AnimationMask},
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use jianghu_core::{ActivityKind, Faction, WeaponClass, resident_dna::APoseCalibration45};
use jianghu_sim::{
    AI_DEAD, ANIM_ATTACK, ANIM_DASH, ANIM_DEAD, ANIM_GUARD, ANIM_IDLE, ANIM_RUN, ANIM_WALK,
    ProjectileKind, SimWorld, deck::DeliveryKind,
};
use rustc_hash::FxHashMap;

#[inline]
pub fn m(mm: i32) -> f32 {
    mm as f32 * 0.001
}

#[inline]
pub fn sim_yaw_rad(yaw_u16: u16) -> f32 {
    -(f32::from(yaw_u16) / 65_536.0) * std::f32::consts::TAU
}

#[inline]
pub fn sim_yaw_quat(yaw_u16: u16) -> Quat {
    Quat::from_rotation_y(sim_yaw_rad(yaw_u16))
}

// A Legend measures its lunge yaw from +Z. The HM08 root and its
// quarter-turn child expect a world heading from +X.
fn legend_root_rotation(sim: &SimWorld, yaw: u16) -> Quat {
    let heading = if sim.combat_physics_v2_enabled {
        jianghu_core::fixed::swap_yaw_axes(yaw)
    } else {
        yaw
    };
    sim_yaw_quat(heading)
}

fn whirlwind_angle(sim: &jianghu_sim::SimWorld) -> f32 {
    if sim.combat_physics_v2_enabled {
        // Positive local Y, the same turn as the contact sweep.
        -sim_yaw_rad(sim.combat_turn_u16())
    } else {
        let p = &sim.player;
        let prog = 1.0 - (f32::from(p.action_ticks) / f32::from(p.action_total));
        prog * std::f32::consts::TAU * 1.5
    }
}

#[inline]
fn wrap_angle_diff(target: f32, current: f32) -> f32 {
    let mut d = (target - current) % std::f32::consts::TAU;
    if d > std::f32::consts::PI {
        d -= std::f32::consts::TAU;
    } else if d < -std::f32::consts::PI {
        d += std::f32::consts::TAU;
    }
    d
}

/// M39/Wave-6 Critically-damped visual motion & posture smoother for the Hero (`PlayerRoot` + `PlayerSkinnedRig`):
/// eliminates 1-frame yaw snapping, rigid pogo-stick bobbing, clip chatter, and wall-blocked foot-sliding (`MOT-01`)!
#[derive(Resource, Default)]
pub struct HeroMotionSmoother {
    pub initialized: bool,
    pub smoothed_yaw: f32,
    pub yaw_rate: f32,
    pub smoothed_speed_mps: f32,
    pub smoothed_pitch: f32,
    pub smoothed_bank: f32,
    /// Hysteresis locomotion state (`0=Idle, 1=Walk, 2=Run`) preventing start/stop animation flicker.
    pub loco_tier: u8,
    /// Last sampled post-collision world `(x_mm, z_mm)` used to measure actual ground displacement (`MOT-01`).
    pub prev_pos_mm: Option<(i32, i32)>,
    last_facing: Option<f32>,
    /// Actual post-collision horizontal speed (`m/s`); `0.0` when blocked against a wall.
    pub post_collision_speed_mps: f32,
}

impl HeroMotionSmoother {
    /// A runner covers almost a metre in a single loaded step. During
    /// a reversal, waiting for the torso's low pass to finish turning
    /// can take the next boot across both legs. Anticipate the turn by
    /// up to one support interval, following measured ground motion.
    fn running_turn(&self, facing: f32, travel: Vec2, dt: f32) -> Option<f32> {
        let turn = wrap_angle_diff(facing, self.last_facing?);
        if dt <= 0. || turn.abs() < 0.0001 || travel == Vec2::ZERO {
            return None;
        }
        // The simulation's yaw runs clockwise from +X. Do not tug at
        // steady aim, or anticipate a turn away from the direction of travel.
        let lead = wrap_angle_diff((-travel.y).atan2(travel.x), facing);
        if lead * turn < 0. {
            return None;
        }
        let advance = (0.18 * turn.abs() / dt).min(1.35);
        let limit = dt * (2. * std::f32::consts::TAU);
        let delta = wrap_angle_diff(facing, self.smoothed_yaw) + lead.clamp(-advance, advance);
        Some(delta.clamp(-limit, limit))
    }
}

#[test]
fn linan_turn_follows_ground_progress_without_dragging_steady_aim() {
    for direction in [-1., 1.] {
        for fps in [30., 60., 120.] {
            let dt = 1. / fps;
            // At the lake the next shoe takes the load about 1/6 s
            // after a reversal. Cross zero in both directions.
            let start = std::f32::consts::TAU - 0.11;
            let radians =
                |d: f32| (start + direction * d.to_radians()).rem_euclid(std::f32::consts::TAU);
            let travel = Vec2::from_angle(-radians(180.));
            let mut s = HeroMotionSmoother {
                smoothed_yaw: start,
                last_facing: Some(start),
                ..default()
            };
            let mut earlier = std::f32::consts::PI;
            for i in 1..=(fps as i32 / 3) {
                let face = radians(i as f32 * dt * 360.);
                assert_eq!(s.running_turn(face, travel, 0.), None);
                assert_eq!(s.running_turn(face, Vec2::ZERO, dt), None);
                let delta = s.running_turn(face, travel, dt).unwrap();
                assert!(delta.abs() <= dt * 12.57);
                s.smoothed_yaw += delta;
                s.last_facing = Some(face);
                let gap = wrap_angle_diff(radians(180.), s.smoothed_yaw).abs();
                assert!(gap <= earlier + 1.0e-5);
                if i == fps as i32 / 6 {
                    assert!(gap <= 61_f32.to_radians());
                }
                earlier = gap;
                assert_eq!(s.running_turn(face, travel, dt), None);
            }
            assert!(earlier < 0.001);
            assert_eq!(s.running_turn(radians(110.), travel, dt), None);
        }
    }
}

/// M39 Per-NPC smooth visual kinematics + HM08 foot-pinning flag (strips all legacy rigid puppet
/// bobbing/sway/foot-twisting on 27-joint skeletal HM08 Song townsfolk!).
#[derive(Component)]
pub struct NpcMotionSmoother {
    pub initialized: bool,
    pub smoothed_yaw: f32,
    pub smoothed_speed_mps: f32,
    pub has_hm08_rig: bool,
}

impl NpcMotionSmoother {
    fn response(seconds: f32) -> f32 {
        // A held render has no elapsed simulation time. Inventing even
        // four milliseconds here makes a turn depend on GPU readback.
        let dt = seconds.clamp(0.0, 0.05);
        1.0 - (-10.5 * dt).exp()
    }

    fn sample(&mut self, yaw: f32, speed: f32, alpha: f32) {
        if !self.initialized {
            self.initialized = true;
            self.smoothed_yaw = yaw;
            self.smoothed_speed_mps = speed;
        } else if alpha > 0.0 {
            self.smoothed_yaw += wrap_angle_diff(yaw, self.smoothed_yaw) * alpha;
            self.smoothed_speed_mps += (speed - self.smoothed_speed_mps) * alpha;
        }
    }
}

#[test]
fn qinghe_readback_waits_cannot_relax_an_actor_between_ticks() {
    let walk = |holds: usize| {
        let mut sm = NpcMotionSmoother {
            initialized: false,
            smoothed_yaw: 0.,
            smoothed_speed_mps: 0.,
            has_hm08_rig: true,
        };
        sm.sample(3.12, 0., NpcMotionSmoother::response(0.));
        assert_eq!(sm.smoothed_yaw, 3.12);
        let mut poses = vec![];
        for i in 0..40 {
            let yaw = if i < 18 { -3.0 } else { 0.8 };
            sm.sample(yaw, 1.25, NpcMotionSmoother::response(1. / 60.));
            for _ in 0..holds {
                sm.sample(yaw, 1.25, NpcMotionSmoother::response(0.));
            }
            poses.push((sm.smoothed_yaw, sm.smoothed_speed_mps));
        }
        poses
    };
    let timed = walk(0);
    assert!(timed[0].0 > 3.12 && timed[0].0 < 3.16);
    assert!(timed[0].1 > 0. && timed[0].1 < 0.4);
    for holds in [1, 5, 13] {
        for (step, (a, b)) in timed.iter().zip(walk(holds)).enumerate() {
            assert_eq!(*a, b, "{holds} extra redraws at step {step}");
        }
    }
}

#[cfg(test)]
/// All 16 non-empty Northern Song carried 3D props (`N3` + Wave-7 `W4` + Wave-9 `VAR-3` living craft & market).
pub const ALL_CARRIED_PROP_KINDS: [jianghu_sim::CarriedPropKind; 16] = [
    jianghu_sim::CarriedPropKind::LacquerFoodBox,
    jianghu_sim::CarriedPropKind::MarketBasket,
    jianghu_sim::CarriedPropKind::TeaTray,
    jianghu_sim::CarriedPropKind::WineFlagon,
    jianghu_sim::CarriedPropKind::HerbSatchel,
    jianghu_sim::CarriedPropKind::WaterBucketYoke,
    jianghu_sim::CarriedPropKind::GrainFlourSack,
    jianghu_sim::CarriedPropKind::ClothBoltRoll,
    jianghu_sim::CarriedPropKind::WatchmanLanternGong,
    jianghu_sim::CarriedPropKind::PeddlerPoleRack,
    jianghu_sim::CarriedPropKind::PipaGuqinCase,
    jianghu_sim::CarriedPropKind::CalligraphyScrollTube,
    jianghu_sim::CarriedPropKind::PorcelainVaseCrate,
    jianghu_sim::CarriedPropKind::IncenseBrazierTray,
    jianghu_sim::CarriedPropKind::LaundryTubBasket,
    jianghu_sim::CarriedPropKind::ScholarFoldingFan,
];

/// M39/Wave-6/Wave-7/Wave-9 Live carried 3D Northern Song prop (`朱漆食盒`..`折扇`, all 16 non-empty variants)
/// socketed to a living resident's or physical logistics carrier's hands/shoulders.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct NpcCarriedFoodBox {
    pub idx: usize,
    pub kind: jianghu_sim::CarriedPropKind,
}

/// Shared GPU mesh & material handles for spawning all 16 `CarriedPropKind` assemblies with zero per-NPC allocation.
#[derive(Clone)]
#[cfg_attr(test, derive(Default))]
pub struct CarriedPropPalette {
    fittings: crate::open_road_render::pannier::Fittings,
    pub cube: Handle<Mesh>,
    pub cyl: Handle<Mesh>,
    pub sphere: Handle<Mesh>,
    pub torus_rim: Handle<Mesh>,
    pub torus_arch: Handle<Mesh>,
    pub bamboo_mat: Handle<StandardMaterial>,
    pub dark_wood_mat: Handle<StandardMaterial>,
    pub lacquer_mat: Handle<StandardMaterial>,
    pub celadon_mat: Handle<StandardMaterial>,
    pub stoneware_mat: Handle<StandardMaterial>,
    pub herb_green_mat: Handle<StandardMaterial>,
    pub peach_mat: Handle<StandardMaterial>,
    pub gold_mat: Handle<StandardMaterial>,
    pub burlap_mat: Handle<StandardMaterial>,
    pub silk_indigo_mat: Handle<StandardMaterial>,
    pub lantern_glow_mat: Handle<StandardMaterial>,
    pub bronze_mat: Handle<StandardMaterial>,
    pub paper_ivory_mat: Handle<StandardMaterial>,
}

#[cfg(test)]
impl ActorMaterials {
    /// The headless world needs valid primitive buffers without texture files.
    pub(crate) fn for_goods(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        use crate::foliage_arch::with_tangents;
        let surface = materials.add(StandardMaterial::default());
        Self {
            carried: CarriedPropPalette {
                fittings: crate::open_road_render::pannier::Fittings::new(meshes, surface.clone()),
                cube: meshes.add(with_tangents(Cuboid::from_length(1.0).into())),
                cyl: meshes.add(with_tangents(Cylinder::new(0.5, 1.0).into())),
                sphere: meshes.add(with_tangents(Sphere::new(0.5).into())),
                torus_rim: meshes.add(with_tangents(Torus::new(0.115, 0.132).into())),
                torus_arch: meshes.add(with_tangents(Torus::new(0.105, 0.120).into())),
                bamboo_mat: surface.clone(),
                dark_wood_mat: surface.clone(),
                lacquer_mat: surface.clone(),
                celadon_mat: surface.clone(),
                stoneware_mat: surface.clone(),
                herb_green_mat: surface.clone(),
                peach_mat: surface.clone(),
                gold_mat: surface.clone(),
                burlap_mat: surface.clone(),
                silk_indigo_mat: surface.clone(),
                lantern_glow_mat: surface.clone(),
                bronze_mat: surface.clone(),
                paper_ivory_mat: surface,
            },
            ..default()
        }
    }
}

/// Wave-7 (`W4`): Resolves a Tier-0 NPC's true 3D render elevation (`m`) by consuming
/// `sim.agents.agent_elevation_mm(agent_idx)` when indoors (`active_building.is_some()` or
/// `floor_level > 0`, cleanly climbing `StairDef` ramps & `清河酒楼` 2F inn floors `>= 3.45 m`)
/// while staying grounded on streets, Hongqiao bridge camber, and outdoor mountain terraces.
#[must_use]
pub fn resolve_npc_render_y_m(sim: &SimWorld, agent_idx: usize) -> f32 {
    if agent_idx >= sim.agents.rel_x_mm.len() {
        return 0.0;
    }
    let sim_elev_mm = sim.agents.agent_elevation_mm(agent_idx);
    let floor_level = sim.agents.agent_floor_level(agent_idx);
    let active_bldg = sim.agents.agent_active_building(agent_idx);
    if floor_level > 0 || active_bldg.is_some() {
        return m(sim_elev_mm);
    }
    let terrain_mm = sim
        .scene
        .terrain_height_at(
            sim.agents.rel_x_mm[agent_idx],
            sim.agents.rel_z_mm[agent_idx],
            20_000,
        )
        .0;
    m(sim_elev_mm.max(terrain_mm))
}

/// Wave-7 (`W4`): Returns true when an activity goal (`SleepingIndoors`, `InnLodging`,
/// `ToiletryRelief`, `BathingWashing`) requires suppressing carried cargo/watchman props so they
/// never clip into beds, cedar steam tubs, or latrine stalls.
#[inline]
#[must_use]
pub const fn suppresses_carried_prop(goal: jianghu_sim::LiveActivityGoal) -> bool {
    matches!(
        goal,
        jianghu_sim::LiveActivityGoal::SleepingIndoors
            | jianghu_sim::LiveActivityGoal::InnLodging
            | jianghu_sim::LiveActivityGoal::ToiletryRelief
            | jianghu_sim::LiveActivityGoal::BathingWashing
    )
}

/// Wave-7 (`W4`): Computes a body-centered supine `NpcRoot` pose for HM08 indoor sleepers whose
/// rig origin sits at the soles (`y = 0`, `+X` forward). Offsetting `+0.78 m` forward along yaw
/// before pitching `+1.46 rad` around Z centers the horizontal torso directly over `(nx, nz)` so
/// heads never swing `1.65 m` backward through bedroom walls.
#[inline]
#[must_use]
pub fn compute_indoor_hm08_supine_pose(
    nx: f32,
    ground_y: f32,
    nz: f32,
    smoothed_yaw: f32,
) -> (Vec3, Quat) {
    let yaw_q = Quat::from_rotation_y(smoothed_yaw);
    let fwd = yaw_q * Vec3::X;
    let pos = Vec3::new(nx + fwd.x * 0.78, ground_y + 0.48, nz + fwd.z * 0.78);
    let rot = yaw_q * Quat::from_rotation_z(1.46);
    (pos, rot)
}

/// Wave-11 (`P2.1`): Idempotently resolves the base floor Y (`m`) beneath an indoor HM08 sleeping
/// resident so `compute_indoor_hm08_supine_pose` never double-offsets `+0.48 m` if `sim.agents`
/// has already elevated the sleeper onto a bed mattress (`+0.57 m` above local floor).
#[inline]
#[must_use]
pub fn resolve_indoor_sleeper_floor_y_m(sim: &SimWorld, agent_idx: usize) -> f32 {
    let raw_y = resolve_npc_render_y_m(sim, agent_idx);
    if agent_idx >= sim.agents.rel_x_mm.len() {
        return raw_y;
    }
    let ground_y = m(sim.scene.ground_height_mm(
        sim.agents.rel_x_mm[agent_idx],
        sim.agents.rel_z_mm[agent_idx],
    ));
    let floor_level = sim.agents.agent_floor_level(agent_idx);
    if floor_level > 0 {
        // 2F inn floor sits ~3.45..3.60 m above ground; if `raw_y` was already lifted onto a
        // mattress (`~+0.57 m` above 2F floor), normalize back to the 2F slab height.
        if raw_y > ground_y + 3.90 && raw_y <= ground_y + 4.45 {
            raw_y - 0.48
        } else {
            raw_y
        }
    } else if raw_y > ground_y + 0.35 && raw_y <= ground_y + 0.85 {
        ground_y + 0.10
    } else {
        raw_y
    }
}

/// Wave-11 (`V3`): Single mutually-exclusive Hero right-hand item arbiter shared by BOTH
/// `sync_hero_activity_bones_and_weapons` (weapons) and `sync_m85_biomech_v11_and_hand_props`
/// (lantern/umbrella/whisk/fan/gourd), guaranteeing zero sword+lantern/prop overlap, zero indoor
/// lantern spawns, and clean auto-sheathing indoors and in peaceful Northern Song settlements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeroRightHandItem {
    None,
    Weapon,
    HandProp(crate::biomech_v11::SongHandPropKind),
}

/// Wave-11 (`V3`): Returns `true` when the hero stands indoors or inside a peaceful Song town/city
/// plaza (Qinghe town proper, Lin'an West Lake, or any of the 18 outer macro-city plazas) where
/// weapons auto-sheathe outside combat/hostile/lair encounters.
#[must_use]
pub fn is_hero_in_peaceful_settlement(sim: &SimWorld) -> bool {
    let p = &sim.player;
    if p.is_indoors || on_long_street(sim) || jianghu_world::linan::SITE.contains(p.x_mm, p.z_mm) {
        return true;
    }
    if sim.scene.building_containing(p.x_mm, p.z_mm).is_some() {
        return true;
    }
    if sim.active_region == jianghu_world::WorldRegionId::QingheTown {
        return p.x_mm.abs() <= 56_000 && p.z_mm.abs() <= 52_000;
    }
    if crate::tomb_render::is_subterranean_active(sim) {
        return false;
    }
    jianghu_world::EXPANSION_MACRO_DESCRIPTORS.iter().any(|d| {
        d.world_region == Some(sim.active_region)
            && (p.x_mm - d.anchor_mm.0).abs() <= d.bounds_half_mm.0
            && (p.z_mm - d.anchor_mm.1).abs() <= d.bounds_half_mm.1
    })
}

/// Wave-13 (`D4`): Reserves horned black Shanwenjia Warlord armor (`glb_m38_warlord_hu`)
/// strictly for outer-fortress/palace bosses and distant boss lairs (`|x| > 42 m || z < -38 m`
/// or `is_outer_lair`); peaceful Qinghe town-adjacent guards & market captains wear authentic
/// Song town constable/guard attire (`glb_m38_constable_zhan`).
#[inline]
#[must_use]
pub(crate) fn should_use_horned_warlord_armor(x_mm: i32, z_mm: i32, is_outer_lair: bool) -> bool {
    is_outer_lair || x_mm.abs() > 42_000 || z_mm < -38_000
}

/// Wave-13 (`D5`): Scales Hero's open rain umbrella `-18%` sleeker and pitches it gently forward
/// and outward during `CameraMode::ArchVizPerspective` (Horizon Chase) so the oiled-paper canopy
/// never blocks hero head/center readability (`living_15/16/17.png`).
#[inline]
#[must_use]
pub fn hero_umbrella_transform_for_camera(
    base_tf: Transform,
    base_rot: Quat,
    is_perspective_chase: bool,
) -> Transform {
    if is_perspective_chase {
        Transform {
            translation: base_tf.translation + Vec3::new(0.045, 0.025, 0.055),
            rotation: base_rot * Quat::from_euler(EulerRot::XYZ, -0.22, 0.0, -0.10),
            scale: base_tf.scale * 0.82,
        }
    } else {
        Transform {
            rotation: base_rot,
            ..base_tf
        }
    }
}

const ENCOUNTER_RANGE_MM: i32 = 18_500;

/// The active lair remembers the last awakened squad even across travel.
/// Only a local encounter should occupy the hero's hand and the buff tray.
pub(crate) fn near_active_lair(sim: &SimWorld) -> bool {
    let Some(id) = sim.squads_lairs.active_lair else {
        return false;
    };
    if crate::tomb_render::is_subterranean_active(sim) {
        return false;
    }
    let (x, z, _) = jianghu_sim::WuxiaLegendBossId::from_u8(id).arena_center_mm();
    let dx = i64::from(sim.player.x_mm) - i64::from(x);
    let dz = i64::from(sim.player.z_mm) - i64::from(z);
    dx * dx + dz * dz <= i64::from(ENCOUNTER_RANGE_MM).pow(2)
}

/// Wave-11 (`V3`): Single source of truth for the Hero's right-hand item.
#[must_use]
pub fn resolve_hero_right_hand_item(
    sim: &SimWorld,
    tod_phase: f32,
    p_speed_mps: f32,
    hero_has_sku_cgi: bool,
) -> HeroRightHandItem {
    use crate::biomech_v11::SongHandPropKind;

    let p = &sim.player;
    let act = p.active_activity;
    if courser::holding_reins(sim) {
        return HeroRightHandItem::None;
    }
    let in_combat = p.action_ticks > 0
        || p.combo_timer > 0
        || matches!(act, ActivityKind::Hostile | ActivityKind::Robbery)
        || near_active_lair(sim)
        || sim.nearest_awake_boss(ENCOUNTER_RANGE_MM).is_some();

    if in_combat {
        return if matches!(
            act,
            ActivityKind::None | ActivityKind::Hostile | ActivityKind::Robbery
        ) {
            HeroRightHandItem::Weapon
        } else {
            HeroRightHandItem::None
        };
    }

    // Transient SKU CGI prop (`CeladonTeaBowlPour`, `LitIncenseSticks`, etc.) exclusively owns R_Hand.
    if hero_has_sku_cgi {
        return HeroRightHandItem::None;
    }

    // Special festival / weather / civic activity right-hand props (strictly mutually exclusive with Weapon).
    if sim.festivals.chabaixi_player.whisk_stage > 0 {
        return HeroRightHandItem::HandProp(SongHandPropKind::BambooTeaWhisk);
    }
    if sim.festivals.boat_ride.boarded_boat_idx.is_some() {
        return HeroRightHandItem::HandProp(SongHandPropKind::SilkLotusLantern);
    }
    if !p.is_indoors && resolve_hero_umbrella_allowed(sim) {
        return HeroRightHandItem::HandProp(SongHandPropKind::OiledPaperUmbrella);
    }
    match act {
        ActivityKind::Drink => HeroRightHandItem::HandProp(SongHandPropKind::LacquerWineGourd),
        ActivityKind::Eat => HeroRightHandItem::HandProp(SongHandPropKind::SongIronCleaver),
        ActivityKind::Entertainment => HeroRightHandItem::HandProp(SongHandPropKind::SongPipaLute),
        ActivityKind::Greeting | ActivityKind::Chatting | ActivityKind::Humor => {
            HeroRightHandItem::HandProp(SongHandPropKind::FoldingSilkFan)
        }
        ActivityKind::Relax => HeroRightHandItem::HandProp(SongHandPropKind::CalligraphyScroll),
        ActivityKind::None => {
            // Night lantern strictly outdoors when stationary/strolling off main shopping lanes (NEVER indoors!).
            let is_night_or_fest = tod_phase >= 0.79 || sim.festivals.manual_override_ticks > 0;
            if !p.is_indoors
                && is_night_or_fest
                && !sim.festivals.west_pier.engaged()
                && !sim.in_shop_front()
                && !on_long_street(sim)
                && (sim.active_region != jianghu_world::WorldRegionId::LinanWestLake
                    || p_speed_mps < 0.10)
            {
                return HeroRightHandItem::HandProp(SongHandPropKind::SilkLotusLantern);
            }
            if is_hero_in_peaceful_settlement(sim) {
                HeroRightHandItem::None
            } else {
                HeroRightHandItem::Weapon
            }
        }
        _ => HeroRightHandItem::None,
    }
}

/// Wave-7 (`W4`): Unified carried-prop lookup reading `sim.agents.agent_carried_prop(agent_idx)`
/// so BOTH Qinghe's 32 living residents AND all 6 physical `porter_carriers` visibly carry cargo,
/// while uniformly hiding props during sleep, inn rest, toiletry, and bathing.
#[must_use]
pub fn resolve_agent_carried_prop(
    sim: &SimWorld,
    agent_idx: usize,
) -> jianghu_sim::CarriedPropKind {
    if agent_idx >= sim.agents.tier0_count || sim.agents.ai_state[agent_idx] == AI_DEAD {
        return jianghu_sim::CarriedPropKind::None;
    }
    if suppresses_carried_prop(sim.agents.agent_activity_goal(agent_idx)) {
        return jianghu_sim::CarriedPropKind::None;
    }
    let from_agents = sim.agents.agent_carried_prop(agent_idx);
    if from_agents != jianghu_sim::CarriedPropKind::None {
        return from_agents;
    }
    sim.life_sim
        .resident_for_agent(agent_idx)
        .filter(|r| !suppresses_carried_prop(r.goal))
        .map_or(jianghu_sim::CarriedPropKind::None, |r| r.carried_prop)
}

#[derive(Component)]
pub struct PlayerRoot;
#[derive(Component)]
pub struct PlayerTorso;
#[derive(Component)]
pub struct PlayerDefaultCoat;
#[derive(Component)]
pub struct PlayerUniformCoatMesh;
#[derive(Component)]
pub struct PlayerUniformPauldron;
#[derive(Component)]
pub struct PlayerDefaultDouli;
#[derive(Component)]
pub struct PlayerCrestCrown;
#[derive(Component)]
pub struct PlayerSuperArmorHalo;
#[derive(Component)]
pub struct PlayerSkinnedRig;

/// Roles may be split across ancestors (a rig inside a preview, for example).
/// Read on import, without adding another marker or copying a role to each bone.
#[derive(bevy::ecs::query::QueryData)]
pub(crate) struct ActorRole {
    player: Has<PlayerSkinnedRig>,
    preview: Has<crate::character_ui::preview::Turntable>,
    companion: Has<crate::companion_render::CompanionActorVis>,
    performer: Has<crate::confectionery::performance::Performer>,
    npc: Has<Hm08NpcRig>,
    resident: Option<&'static crate::wave1_render::LakeResident>,
}

#[derive(Component)]
pub struct PlayerStaticHead;
#[derive(Component)]
pub struct HeroRigMatBound;
#[derive(Component)]
pub struct WeaponSocketBound;
#[derive(Component)]
pub struct OffhandSocketBound;
#[derive(Component)]
pub struct HeroActivityProp {
    pub kind: u8,
}
/// Post-`AnimationPlayer` bone authority mode for `HeroBoneJoint` (`M1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum HeroBonePoseMode {
    /// Leave `Hips`, `Thigh`, `Shin`, and ground arms 100% owned by `AnimationPlayer` + `footing`.
    #[default]
    AnimationOwned,
    /// Apply strictly additive upper-body slope-lean, turn-lean banking & landmark/target head-gaze
    /// on `Spine`, `Chest`, `Neck`, and `Head` after `AnimationPlayer` samples the locomotion clip.
    AdditiveUpperBody,
    /// Full procedural pose authority (mounted seated cavalry saddle pose, martial weapon strikes,
    /// guard horse-stance, Qi-charge coil, `Qinggong` swallow-glide, and all 13 held-prop activities).
    FullOverride,
}

/// Body joints plus ankle and thumb pivots that maintain contact while riding.
#[cfg(test)]
pub const HERO_CANONICAL_BONE_SLOTS: [&str; 17] = [
    "pelvis",
    "spine",
    "chest",
    "neck",
    "head",
    "upper_arm_l",
    "forearm_l",
    "upper_arm_r",
    "forearm_r",
    "thigh_l",
    "shin_l",
    "thigh_r",
    "shin_r",
    "foot_l",
    "foot_r",
    "thumb_l",
    "thumb_r",
];

/// In canonical slot order, checked against the shipped skin.
#[cfg(test)]
pub const HERO_HM08_GLTF_BONE_NAMES: [&str; 17] = [
    "Hips",
    "Spine",
    "Chest",
    "Neck",
    "Head",
    "L_UpperArm",
    "L_Forearm",
    "R_UpperArm",
    "R_Forearm",
    "L_Thigh",
    "L_Shin",
    "R_Thigh",
    "R_Shin",
    "L_Foot",
    "R_Foot",
    "L_Thumb",
    "R_Thumb",
];

/// Maps real HM08 glTF joint names (`Hips`, `L_Thigh`, ...) and legacy lowercase aliases onto
/// canonical `HeroBoneJoint::bone` slot identifiers.
#[must_use]
pub fn map_hero_bone_joint_name(bname: &str) -> Option<&'static str> {
    match bname {
        "Hips" | "pelvis" => Some("pelvis"),
        "Spine" | "spine" => Some("spine"),
        "Chest" | "chest" => Some("chest"),
        "Neck" | "neck" => Some("neck"),
        "Head" | "head" => Some("head"),
        "L_UpperArm" | "upper_arm_l" => Some("upper_arm_l"),
        "L_Forearm" | "forearm_l" => Some("forearm_l"),
        "R_UpperArm" | "upper_arm_r" => Some("upper_arm_r"),
        "R_Forearm" | "forearm_r" => Some("forearm_r"),
        "L_Thigh" | "thigh_l" => Some("thigh_l"),
        "L_Shin" | "shin_l" => Some("shin_l"),
        "R_Thigh" | "thigh_r" => Some("thigh_r"),
        "R_Shin" | "shin_r" => Some("shin_r"),
        "L_Foot" | "foot_l" => Some("foot_l"),
        "R_Foot" | "foot_r" => Some("foot_r"),
        "L_Thumb" | "thumb_l" => Some("thumb_l"),
        "R_Thumb" | "thumb_r" => Some("thumb_r"),
        _ => None,
    }
}

/// Maps real HM08 glTF joint names (`Chest`, `L_UpperArm`, `R_UpperArm`, `Hips`, `Head`) and legacy
/// lowercase aliases onto modular Song armor/coiffure socket indices (`0..=4`).
#[must_use]
pub fn map_hero_armor_slot(bname: &str) -> Option<usize> {
    match bname {
        "Chest" | "chest" => Some(0usize),
        "L_UpperArm" | "upper_arm_l" => Some(1usize),
        "R_UpperArm" | "upper_arm_r" => Some(2usize),
        "Hips" | "pelvis" => Some(3usize),
        "Head" | "head" => Some(4usize),
        _ => None,
    }
}

#[derive(Component)]
pub struct HeroBoneJoint {
    pub bone: &'static str,
    pub rest_pos: Vec3,
    pub rest_rot: Quat,
    pub cur_pos: Vec3,
    // Filtered presentation and the pose spring have different histories.
    // Release into the clip from cur_rot, advance the spring from drive_rot.
    drive_rot: Quat,
    pub cur_rot: Quat,
    pub additive_rot: Quat,
    pub override_weight: f32,
    pub pose_mode: HeroBonePoseMode,
}

impl HeroBoneJoint {
    #[must_use]
    pub fn new(bone: &'static str, rest_pos: Vec3, rest_rot: Quat) -> Self {
        Self {
            bone,
            rest_pos,
            rest_rot,
            cur_pos: rest_pos,
            drive_rot: rest_rot,
            cur_rot: rest_rot,
            additive_rot: Quat::IDENTITY,
            override_weight: 0.0,
            pose_mode: HeroBonePoseMode::AnimationOwned,
        }
    }
}

/// Wave-18 (`W18-3`, `#1045 §2`): True ONLY when Hero is guarding with an actual visible weapon
/// in hand (`hand_item == HeroRightHandItem::Weapon`). Unarmed peaceful guard-strafe yields cleanly
/// to `loco_sota` instead of forcing static `Pflug` T-Rex sword-guard arms over empty hands!
#[inline]
#[must_use]
pub(crate) fn hero_armed_guard_active(sim: &SimWorld, hand_item: HeroRightHandItem) -> bool {
    sim.player.guard_ticks > 0 && hand_item == HeroRightHandItem::Weapon
}

/// Returns `true` when the hero's legs are under full procedural override (`mounted`, `airborne`,
/// `dash`, `ultimate`, `strike`, `guard`, `charging`, or active `ActivityKind`) so ground 2-bone
/// foot-pinning (`footing::plant_lake_feet`) must yield cleanly (`M1` / `M3`).
#[must_use]
pub fn hero_footing_disabled(sim: &SimWorld) -> bool {
    let p = &sim.player;
    p.mounted_horse_idx.is_some()
        || p.active_activity != ActivityKind::None
        || p.ultimate_iframe_ticks > 0
        || (p.action_ticks > 0 && p.action_total > 0)
        || p.guard_ticks > 0
        || sim.deck.charging
        || p.vel_y_mm.abs() > 240
        || p.dash_ticks > 0
}

/// Post-`AnimationPlayer` authority pass invoked in `PostUpdate` right after `AnimationSystems`
/// and before `TransformSystems::Propagate` (`actors::footing::plant_lake_feet`):
/// prevents `AnimationPlayer` from overwriting seated cavalry / martial / activity poses while
/// keeping ordinary ground `Hips` + legs 100% animation- and footing-driven (`M1`).
pub(crate) fn apply_post_anim_hero_bone_poses(
    hero_bones: &Query<(Entity, &HeroBoneJoint)>,
    transforms: &mut Query<&mut Transform>,
) {
    for (ent, jb) in hero_bones {
        let Ok(mut tf) = transforms.get_mut(ent) else {
            continue;
        };
        match jb.pose_mode {
            HeroBonePoseMode::FullOverride => {
                let w = jb.override_weight.clamp(0.0, 1.0);
                if w >= 0.999 {
                    tf.translation = jb.cur_pos;
                    tf.rotation = jb.cur_rot;
                } else if w > 0.001 {
                    tf.translation = tf.translation.lerp(jb.cur_pos, w);
                    tf.rotation = tf.rotation.slerp(jb.cur_rot, w);
                }
            }
            HeroBonePoseMode::AdditiveUpperBody => {
                let w = jb.override_weight.clamp(0.0, 1.0);
                if w > 0.001 {
                    tf.translation = tf.translation.lerp(jb.cur_pos, w);
                    tf.rotation = tf.rotation.slerp(jb.cur_rot, w);
                }
                tf.rotation = (tf.rotation * jb.additive_rot).normalize();
            }
            HeroBonePoseMode::AnimationOwned => {
                let w = jb.override_weight.clamp(0.0, 1.0);
                if w > 0.001 {
                    tf.translation = tf.translation.lerp(jb.cur_pos, w);
                    tf.rotation = tf.rotation.slerp(jb.cur_rot, w);
                }
            }
        }
    }
}

/// Post-`AnimationPlayer` pass applying ONLY `FullOverride` joints (used when `loco_sota` already
/// owns the grounded 25-bone Hero skeleton so legacy `AdditiveUpperBody` never double-applies!).
pub(crate) fn apply_post_anim_hero_full_overrides_only(
    hero_bones: &Query<(Entity, &HeroBoneJoint)>,
    transforms: &mut Query<&mut Transform>,
    preserve_loco_lower_body: bool,
) {
    for (ent, jb) in hero_bones {
        if jb.pose_mode != HeroBonePoseMode::FullOverride {
            continue;
        }
        if preserve_loco_lower_body
            && matches!(
                jb.bone,
                "pelvis" | "thigh_l" | "thigh_r" | "shin_l" | "shin_r" | "foot_l" | "foot_r"
            )
        {
            continue;
        }
        let Ok(mut tf) = transforms.get_mut(ent) else {
            continue;
        };
        let w = jb.override_weight.clamp(0.0, 1.0);
        if w >= 0.999 {
            tf.translation = jb.cur_pos;
            tf.rotation = jb.cur_rot;
        } else if w > 0.001 {
            tf.translation = tf.translation.lerp(jb.cur_pos, w);
            tf.rotation = tf.rotation.slerp(jb.cur_rot, w);
        }
    }
}

/// M34 — Articulated sleeved left/right arm attached to Tier-0 Song townsfolk & combatants
/// (replaces armless bowling-pin silhouettes with counter-rotating stride & gesture arms).
#[derive(Component)]
pub struct NpcLimbArm {
    pub idx: usize,
    pub side: f32, // -1.0 = left, +1.0 = right
}

/// M34 — Marker tagging an articulated creature entity (`HorseMountVisual` or wildling `NpcRoot`)
/// whose Blender child limb pivots have been bound.
#[derive(Component)]
pub struct CreatureRigBound;

/// Owner of a bound articulated quadruped `CreatureLimbPivot`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreatureLimbOwner {
    HorseMount(usize),
    CoachHorse(u8),
    Wildling(usize),
}

/// Parts 0..3 are the limb roots, 4 the neck and 5 the tail.
/// Horses also bind the forearm, cannon and pastern for each foot.
#[derive(Component)]
pub struct CreatureLimbPivot {
    pub owner: CreatureLimbOwner,
    pub part: u8,
    pub rest_rot: Quat,
}

/// M34 — Marker tagging boss `head` joints that received `tomb_boss_crest.glb`.
#[derive(Component)]
pub struct BossCrestBound;

/// Named captains share the same skinned animation graph as the other
/// characters. The encounter system only owns the extra prop.
#[derive(Component)]
pub struct BossSkinnedRig {
    pub idx: usize,
    pub style: u8,
    hand: Option<Entity>,
}

#[derive(Component)]
pub(crate) struct EncounterProp(usize);

const RIG_CLIP_IDLE: usize = 0;
const RIG_CLIP_WALK: usize = 1;
const RIG_CLIP_RUN: usize = 2;
const RIG_CLIP_SLASH: usize = 3;
const RIG_CLIP_BOW: usize = 4;
const RIG_CLIP_ULT: usize = 5;

/// Native Bevy `0.20.1` `AnimationGraph` mask group for lower-body locomotion (`Hips` + legs).
pub const HERO_LOWER_MASK_GROUP: u32 = 0;
/// Native Bevy `0.20.1` `AnimationGraph` mask group for upper-body martial combat (`Spine..Hands`).
pub const HERO_UPPER_MASK_GROUP: u32 = 1;
/// 64-bit `AnimationMask` excluding lower-body bones (used on upper-body combat clip layers).
pub const HERO_LOWER_MASK_BIT: AnimationMask = 1_u64 << HERO_LOWER_MASK_GROUP;
/// 64-bit `AnimationMask` excluding upper-body bones (used on lower-body locomotion mask splits).
#[allow(dead_code)]
pub const HERO_UPPER_MASK_BIT: AnimationMask = 1_u64 << HERO_UPPER_MASK_GROUP;

/// Maps an HM08 27J bone name onto `HERO_LOWER_MASK_GROUP` (`0`) vs `HERO_UPPER_MASK_GROUP` (`1`).
#[inline]
#[must_use]
pub fn hm08_bone_mask_group(name: &str) -> Option<u32> {
    match name {
        "Hips" | "L_Thigh" | "L_Shin" | "L_Foot" | "L_Toe" | "R_Thigh" | "R_Shin" | "R_Foot"
        | "R_Toe" => Some(HERO_LOWER_MASK_GROUP),
        "Spine" | "Chest" | "Neck" | "Head" | "L_Shoulder" | "L_UpperArm" | "L_Forearm"
        | "L_Hand" | "L_Fingers" | "L_Thumb" | "R_Shoulder" | "R_UpperArm" | "R_Forearm"
        | "R_Hand" | "R_Fingers" | "R_Thumb" | "Eye.L" | "Eye.R" => Some(HERO_UPPER_MASK_GROUP),
        _ => None,
    }
}

/// Builds the Hero's native Bevy `0.20.1` `AnimationMask (u64)` upper/lower body split graph:
/// preserves all 6 primary full-body nodes (`nodes[0..6]`) for `AnimationTransitions`, `Hm08Gait`,
/// and `trim_hm08_gait`, AND adds an upper-body masked combat blend branch (`upper_combat_node`,
/// masking OUT `HERO_LOWER_MASK_BIT`) so the Hero can strafe/walk while charging/guarding/cutting!
#[must_use]
pub fn build_hero_masked_animation_graph(
    clips: &[Handle<AnimationClip>; 6],
) -> (AnimationGraph, [AnimationNodeIndex; 6], AnimationNodeIndex) {
    let mut graph = AnimationGraph::new();
    let mut nodes = [AnimationNodeIndex::default(); 6];
    for (i, clip) in clips.iter().enumerate() {
        nodes[i] = graph.add_clip(clip.clone(), 1.0, graph.root);
    }
    let upper_blend = graph.add_blend_with_mask(HERO_LOWER_MASK_BIT, 1.0, graph.root);
    let upper_combat_node = graph.add_clip_with_mask(
        clips[RIG_CLIP_SLASH].clone(),
        HERO_LOWER_MASK_BIT,
        0.0,
        upper_blend,
    );
    (graph, nodes, upper_combat_node)
}

/// M38 + Wave `U3` Runtime Bevy `0.20.1` `AnimationMask (u64)` Graph state machine binding
/// `song_hero_xingzhe_27j.glb` (`27` joints, `10` CC0 FACS morphs, `6` C² minimum-jerk
/// foot-pinned NLA clips + masked upper-body martial split) to deterministic `SimWorld::player`
/// locomotion, martial combat, greeting, and ultimate states.
#[derive(Resource)]
pub struct HeroRigController {
    pub graph: Handle<AnimationGraph>,
    pub nodes: [AnimationNodeIndex; 6],
    pub upper_combat_node: AnimationNodeIndex,
    pub mask_targets_registered: bool,
    pub linked: bool,
    pub active_clip: usize,
    pub clip_time: f32,
}

/// M38 Shared `AnimationGraph` library for all 5 CC0 MakeHuman HM08 Northern Song NPC archetypes:
/// `0 = LinWan (162.5cm)`, `1 = ScholarSu (176cm)`, `2 = MerchantZhang (171.5cm)`,
/// `3 = ConstableZhan (183cm)`, `4 = WarlordHu (191cm)`.
#[derive(Resource)]
pub struct Hm08AnimLibrary {
    pub graphs: [Handle<AnimationGraph>; 5],
    pub nodes: [[AnimationNodeIndex; 6]; 5],
    // Lin and Su export conversation in slot 2. Their graph includes a
    // separate, retargeted run. Zhang only has a walking gait.
    pub runs: [Option<AnimationNodeIndex>; 5],
}

/// Walk and optional run on an HM08 graph. The current Song clips
/// are periodic from zero. Imported clips may have a setup interval.
#[derive(Component, Clone, Copy)]
pub(crate) struct Hm08Gait(AnimationNodeIndex, Option<AnimationNodeIndex>);

impl Hm08Gait {
    pub fn new(nodes: &[AnimationNodeIndex; 6]) -> Self {
        Self(nodes[RIG_CLIP_WALK], Some(nodes[RIG_CLIP_RUN]))
    }
    pub fn for_actor(lib: &Hm08AnimLibrary, index: usize) -> Self {
        Self(lib.nodes[index][RIG_CLIP_WALK], lib.runs[index])
    }
    fn iter(&self) -> impl Iterator<Item = AnimationNodeIndex> {
        std::iter::once(self.0).chain(self.1)
    }
}

/// The earliest finite curve start identifies a zero-based clip.
/// Stop on the first such curve rather than scanning the full skeleton.
#[must_use]
pub(crate) fn hm08_clip_starts_at_zero(clip: &AnimationClip) -> bool {
    clip.curves().values().flatten().any(|curve| {
        let start = curve.0.domain().start();
        start.is_finite() && start <= 0.01
    })
}

pub(crate) fn trim_hm08_gait(
    graphs: Option<Res<Assets<AnimationGraph>>>,
    clips: Option<Res<Assets<AnimationClip>>>,
    mut actors: Query<(
        &Hm08Gait,
        Option<&AnimationGraphHandle>,
        &mut AnimationPlayer,
    )>,
) {
    for (gait, graph_h, mut player) in &mut actors {
        for node in gait.iter() {
            let Some(active) = player.animation(node) else {
                continue;
            };
            let t = active.seek_time();
            if t >= 0.10 && !active.just_completed() {
                continue;
            }
            if let Some(g) = graph_h
                .zip(graphs.as_deref())
                .and_then(|(h, gs)| gs.get(&h.0))
                && let Some(gn) = g.get(node)
                && let bevy::animation::graph::AnimationNodeType::Clip(ref clip_h) = gn.node_type
                && let Some(clip) = clips.as_deref().and_then(|cs| cs.get(clip_h))
                && hm08_clip_starts_at_zero(clip)
            {
                continue;
            }
            if let Some(a) = player.animation_mut(node) {
                a.set_seek_time(t + 0.10);
            }
        }
    }
}

/// Wave-15 (`W15-3`): Replaces legacy `elevation_mm % 3_450` hack with W15-1 authoritative
/// `player.on_stairs` stair contact flag!
#[inline]
const fn use_stair_gait(on_stairs: bool) -> bool {
    on_stairs
}

/// M38 Marker tagging any live 27-joint + 10-FACS MakeHuman HM08 Northern Song NPC/Boss/Traveler.
/// `sim_idx == usize::MAX` indicates a streamed regional continent traveler.
#[derive(Component)]
pub struct Hm08NpcRig {
    pub sim_idx: usize,
    pub archetype: u8,
    pub mood: u8, // 0=serene, 1=joyful, 2=focused, 3=irritated/fierce, 4=melancholy
    pub active_clip: usize,
    pub clip_time: f32,
    pub seed_phase: f32,
}

impl Hm08NpcRig {
    /// The fitted GLBs have different physical statures. Normalize to
    /// the imported body, keeping the shoulder and waist proportions.
    /// Named captains and Hu already have an authored combat silhouette.
    pub(crate) fn fit_stature(&self, shape: Vec3, height_mm: u16, boss: bool) -> Vec3 {
        use fitted::Model;
        let model = match self.archetype {
            0 => Model::Lin,
            1 => Model::Su,
            2 => Model::Zhang,
            3 => Model::Zhan,
            4 => Model::Hu,
            _ => return shape,
        };
        let target = if boss {
            1.
        } else {
            f32::from(height_mm) * 0.001 / model.height()
        };
        shape * (target / shape.y)
    }
}

/// Per-HM08-NPC locomotion hysteresis, turn-banking & footstep event state (`W15-3`).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Hm08NpcLocoState {
    loco_tier: u8,
    smoothed_yaw: f32,
    yaw_rate: f32,
    step_cycle_phase: f32,
    last_step_half: u8,
    yaw_initialized: bool,
}
#[derive(Component)]
pub struct PlayerCloak {
    pub segment: usize,
}
#[derive(Component)]
pub struct PlayerWeaponPivot;
#[derive(Component)]
pub struct PlayerLeg {
    pub side: f32,
}
#[derive(Component)]
pub struct PlayerGuardBubble;
#[derive(Component)]
pub struct PlayerEmpowerOrb {
    pub index: usize,
}
#[derive(Component)]
pub struct FocusTelegraphRoot;
#[derive(Component)]
pub struct FocusTelegraphFill;
#[derive(Component)]
pub struct FocusTelegraphChargeRing;

#[derive(Component)]
pub struct NpcRoot {
    pub idx: usize,
    pub is_wildling: bool,
    pub base_scale: f32,
}
/// Wave-12 (`M120`): Hysteretic distance cull marker (`> 140 m` hide / `< 132 m` restore) so
/// distant off-horizon Qinghe/Suzhou `NpcRoot`s stay `Visibility::Hidden` and skip per-frame
/// transform/smoother work during `Horizon Odyssey` overland travel.
#[derive(Component)]
pub struct FarDistanceActorCulled;
pub const NPC_FAR_CULL_HIDE_DIST_M: f32 = crate::chargen_v2::ACTOR_ACTIVE_CUTOFF_M;
pub const NPC_FAR_CULL_RESTORE_DIST_M: f32 = 132.0;
#[derive(Component)]
pub struct NpcVisualBody {
    pub idx: usize,
    pub base_mat: Handle<StandardMaterial>,
}
#[derive(Component)]
pub struct NpcLodDetail {
    pub idx: usize,
}
#[derive(Component)]
pub struct NpcArmSwing {
    pub idx: usize,
}
#[derive(Component)]
pub struct NpcWindupRing {
    pub idx: usize,
}
#[derive(Component)]
pub struct NpcStunHalo {
    pub idx: usize,
}
#[derive(Component)]
pub struct WildlingNeck {
    pub idx: usize,
}

#[derive(Component)]
pub struct ProjectileVisual;

/// M33 marker tagging skeleton joints that have received their sculpted Fab-grade armor socket.
#[derive(Component)]
pub struct ArmorSocketBound;

/// M33 bone-socketed layered Northern Song armor/coiffure module (`0=cuirass, 1=pauldron_l, 2=pauldron_r, 3=tassets, 4=jade_crown`).
#[derive(Component)]
pub struct HeroArmorModule {
    pub slot: u8,
}

/// M33 live ridable Northern Song Warhorse entity synced to `SimWorld::horse_mounts[idx]`.
#[derive(Component)]
pub struct HorseMountVisual {
    pub idx: usize,
}

/// M57 AgX-calibrated Filmic 3-Point Rim-Accent Light tracking slightly behind the hero so
/// the hero's silhouette pops cleanly against bright flagstones and mountain mist.
#[derive(Component)]
pub struct HeroRimLight;

/// M57 Sacred Mountain Menpai Grandmaster root (`0 = Huashan Sword-Saint`, `1 = Emei Abbot`).
#[derive(Component)]
pub struct MountainTrialBossRoot {
    pub idx: usize,
}

/// Wave-23 (`W23-5`): Links a Sacred Mountain Grandmaster's child `Hm08NpcRig` (`0..=2`) to its
/// boss slot so all 3 Mountain Bosses run full 25-bone `BattleMotionGraph` poses!
#[derive(Component, Clone, Copy, Debug)]
pub struct MountainTrialBossRig {
    pub idx: usize,
}

// A transform-only pivot breaks inherited visibility between the actor
// and its scene or mesh children, even when the actor starts hidden.
#[derive(Component)]
#[require(Visibility)]
pub struct MountainTrialBossWeapon {
    pub idx: usize,
}

/// Relative asset path for Houdini 22 bespoke `Jiansheng` (`剑庐绝世宗师 · 剑圣`) 27-joint rig.
pub const SONG_BOSS_JIANSHENG_RIG_REL_PATH: &str =
    "models/m38_chars/song_boss_jiansheng_27j_fit.glb";
/// Relative asset path for Houdini 22 bespoke `Dugu Jiujian` (`独孤求败`) 27-joint rig.
pub const SONG_BOSS_DUGU_RIG_REL_PATH: &str = "models/m38_chars/song_boss_dugu_27j_fit.glb";
/// Relative asset path for Wave-24 Contract B `Xiongba` (`天下会主 · 雄镇山河`, `Hu` skeleton).
pub const SONG_BOSS_XIONGBA_RIG_REL_PATH: &str = "models/m38_chars/song_boss_xiongba_27j_fit.glb";
/// Relative asset path for Wave-24 Contract B `ShaolinAbbot` (`玄慈方丈`, `Su` skeleton, zero helmet).
pub const SONG_BOSS_SHAOLIN_ABBOT_RIG_REL_PATH: &str =
    "models/m38_chars/song_boss_shaolin_abbot_27j_fit.glb";
/// Relative asset path for Wave-24 Contract B `CrimsonLady` (`慕容青莲` / `灭绝静慧`, `Linwan` skeleton).
pub const SONG_BOSS_CRIMSON_LADY_RIG_REL_PATH: &str =
    "models/m38_chars/song_boss_crimson_lady_27j_fit.glb";
/// Relative asset path for Wave-24 Contract B `BanditRaider` (`绿林悍匪` / `聂步双绝`, `Zhan` skeleton).
pub const SONG_NPC_BANDIT_RAIDER_RIG_REL_PATH: &str =
    "models/m38_chars/song_npc_bandit_raider_27j_fit.glb";

/// Wave-23 + Wave-24 Contract B bespoke Houdini 22 `27j` Boss & Hostile Archetype rigs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum BespokeRigKind {
    Jiansheng = 0,
    Dugu = 1,
    Xiongba = 2,
    ShaolinAbbot = 3,
    CrimsonLady = 4,
    BanditRaider = 5,
}

impl BespokeRigKind {
    pub const COUNT: usize = 6;
    pub const ALL: [Self; Self::COUNT] = [
        Self::Jiansheng,
        Self::Dugu,
        Self::Xiongba,
        Self::ShaolinAbbot,
        Self::CrimsonLady,
        Self::BanditRaider,
    ];

    #[inline]
    pub const fn index(self) -> usize {
        self as usize
    }

    #[inline]
    pub const fn rel_path(self) -> &'static str {
        match self {
            Self::Jiansheng => SONG_BOSS_JIANSHENG_RIG_REL_PATH,
            Self::Dugu => SONG_BOSS_DUGU_RIG_REL_PATH,
            Self::Xiongba => SONG_BOSS_XIONGBA_RIG_REL_PATH,
            Self::ShaolinAbbot => SONG_BOSS_SHAOLIN_ABBOT_RIG_REL_PATH,
            Self::CrimsonLady => SONG_BOSS_CRIMSON_LADY_RIG_REL_PATH,
            Self::BanditRaider => SONG_NPC_BANDIT_RAIDER_RIG_REL_PATH,
        }
    }
}

/// Clean-clone-safe `WorldAssetRoot` hot-swap marker upgrading an HM08 boss or hostile NPC onto
/// its bespoke Houdini 22 GLB once confirmed present on disk (`0` `AssetLoadError`s!).
#[derive(Component, Clone, Copy, Debug)]
pub struct BespokeBossRigUpgrade {
    pub kind: BespokeRigKind,
    pub applied: bool,
    pub settle_frames: u8,
}

impl BespokeBossRigUpgrade {
    #[inline]
    pub const fn new(kind: BespokeRigKind) -> Self {
        Self {
            kind,
            applied: false,
            settle_frames: 0,
        }
    }
}

/// M80 + W22-5 + W23-5 Tiered Wuxia Legend Boss (`0..=7`: ShenTanhua, LiuGuyun, XiaoBeifeng,
/// MurongQinglian, NieBuTwinTempest, XiongZhenShanhe, DuguJiujian, Jiansheng).
#[derive(Component)]
pub struct WuxiaLegendBossRoot {
    pub idx: usize,
}

/// Wave-16 (`W16-5`) + Wave-22 (`W22-5`): Links a Wuxia Legend Boss's child `Hm08NpcRig`
/// to its boss slot `0..=7` without altering `pub struct Hm08NpcRig`, enabling full
/// `BattleMotionGraph` 25-bone poses!
#[derive(Component, Clone, Copy, Debug)]
pub struct WuxiaLegendBossRig {
    pub idx: usize,
}

#[derive(Component)]
#[require(Visibility)]
pub struct WuxiaLegendBossWeapon {
    pub idx: usize,
}

/// Wave-22 (`W22-5`) + Wave-23 (`W23-5`): Live 3D rig root for an M106 Outer Regional Frontier
/// Boss (`R22–R31`, `0..10`) driven through `BattleMotionGraph` with bespoke forged weapons
/// (zero cloned floating back-halo wheels!).
#[derive(Component)]
pub struct OuterRegionBossRoot {
    pub idx: usize,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct OuterRegionBossRig {
    pub idx: usize,
}

#[derive(Component)]
#[require(Visibility)]
pub struct OuterRegionBossWeapon {
    pub idx: usize,
}

/// Wave-25 (`W25-2`): Tracks a boss weapon entity reparented directly onto its boss rig's live
/// `R_Hand` bone (`ChildOf(hand_entity)`) with exact `grip::socket` transform so weapons follow
/// `BattleMotionGraph` strikes millimeter-exact and NEVER float or skewer boss bodies!
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BossWeaponHandBound {
    pub rig_entity: Entity,
    pub hand_entity: Entity,
}

/// Breadth-first lookup for the live right-hand bone (`R_Hand` / `HandR`) inside a boss rig subtree.
fn find_right_hand_bone(
    rig_root: Entity,
    children_q: &Query<&Children>,
    names_q: &Query<&Name>,
) -> Option<Entity> {
    let mut stack = vec![rig_root];
    while let Some(e) = stack.pop() {
        if let Ok(name) = names_q.get(e) {
            let s = name.as_str();
            if s == "R_Hand" || s == "HandR" || s == "hand_r" || s == "hand.R" {
                return Some(e);
            }
        }
        if let Ok(kids) = children_q.get(e) {
            stack.extend(kids.iter());
        }
    }
    None
}

/// Maps any boss `WeaponFamily` to its authored `WeaponClass` socket profile (`grip::socket`).
#[inline]
#[must_use]
pub(crate) const fn boss_weapon_class_from_family(
    wf: jianghu_sim::WeaponFamily,
) -> jianghu_core::WeaponClass {
    match wf {
        jianghu_sim::WeaponFamily::Jian => jianghu_core::WeaponClass::Jian,
        jianghu_sim::WeaponFamily::Dadao => jianghu_core::WeaponClass::Dadao,
        jianghu_sim::WeaponFamily::Qiang => jianghu_core::WeaponClass::Qiang,
        jianghu_sim::WeaponFamily::Tiegon => jianghu_core::WeaponClass::Tiegon,
        jianghu_sim::WeaponFamily::Shuangbi => jianghu_core::WeaponClass::Shuangbi,
        jianghu_sim::WeaponFamily::Tieshan => jianghu_core::WeaponClass::Tieshan,
        jianghu_sim::WeaponFamily::Unarmed => jianghu_core::WeaponClass::Jian,
    }
}

/// Computes the `R_Hand`-local socket transform for a boss weapon using the shared authored
/// `grip::socket(wc, false)` palm placement, compensating for midpoint-centered boss weapon GLBs
/// (`weapon_qiang.glb` `[-1.02, +1.02]`, `weapon_tiegon.glb` `[-1.00, +1.00]`,
/// `weapon_dadao.glb` `[-0.45, +0.45]`, `weapon_jian.glb` `[-0.53, +0.53]`) so the rear shaft
/// rides cleanly at the hilt/rear-third instead of jabbing `-1.02 m` back through Xiongba's
/// golden chest or Shaolin Abbot's belly (`W25-P2`, `P2-8`).
#[must_use]
pub(crate) fn boss_weapon_hand_socket_transform(
    wc: jianghu_core::WeaponClass,
    rig_scale: f32,
) -> Transform {
    let mut tf = grip::socket(wc, false);
    let comp = (1.0 / rig_scale.max(0.5)).clamp(0.80, 1.06);
    let (wc_scale, forward_grip_shift_m) = match wc {
        jianghu_core::WeaponClass::Qiang => (0.94, 0.56),
        jianghu_core::WeaponClass::Tiegon => (0.94, 0.56),
        jianghu_core::WeaponClass::Dadao => (0.90, 0.28),
        jianghu_core::WeaponClass::Jian => (1.00, 0.34),
        jianghu_core::WeaponClass::Shuangbi => (0.94, 0.14),
        jianghu_core::WeaponClass::Tieshan => (1.00, 0.08),
    };
    let eff_scale = comp * wc_scale;
    let blade_axis_local = (tf.rotation * Vec3::Y).normalize_or(Vec3::Y);
    tf.translation += blade_axis_local * (forward_grip_shift_m * eff_scale);
    tf.scale = Vec3::splat(eff_scale);
    tf
}

/// M81 Tiered Enemy Squad Guard (`0..18`) flanking open-world Boss Lairs.
#[derive(Component)]
pub struct SquadEnemyRoot {
    pub idx: usize,
}

/// M81 Destructible Boss-Lair Arena Cover Prop (`0..24` dragon stone pillars & iron war-braziers).
#[derive(Component)]
pub struct LairCoverRoot {
    pub idx: usize,
}

/// M81 Open-World Boss-Lair Martial War Banner (`0..6`).
#[derive(Component)]
pub struct LairBannerRoot {
    pub lair_idx: u8,
}

/// Relative hysteresis band (`12% >= 10%`) preventing LOD & detail-cutoff thrashing when an NPC
/// oscillates across a distance threshold (`ADV-05`).
pub const NPC_LOD_HYSTERESIS_FRAC: f32 = 0.12;
/// Base effective distance (metres) for Tier-0 NPC LOD `0 <-> 1` transition.
pub const NPC_LOD0_TO_LOD1_DIST_M: f32 = 30.0;
/// Base effective distance (metres) for Tier-0 NPC LOD `1 <-> 2` transition.
pub const NPC_LOD1_TO_LOD2_DIST_M: f32 = 68.0;
/// Base horizontal distance (metres) for `NpcLodDetail` visibility cutoff (`36 / zoom.max(0.8)`).
pub const NPC_DETAIL_BASE_DIST_M: f32 = 36.0;

/// Selects Tier-0 NPC LOD tier (`0`, `1`, `2`) with a `12%` (`±6%`) hysteresis band around both
/// `30 m` and `68 m` thresholds so boundary oscillation causes zero LOD flicker (`ADV-05`).
#[inline]
pub fn select_npc_lod_tier_hysteresis(eff_dist_m: f32, prev_tier: Option<u8>) -> u8 {
    let half_band = NPC_LOD_HYSTERESIS_FRAC * 0.5;
    let t01_up = NPC_LOD0_TO_LOD1_DIST_M * (1.0 + half_band);
    let t01_down = NPC_LOD0_TO_LOD1_DIST_M * (1.0 - half_band);
    let t12_up = NPC_LOD1_TO_LOD2_DIST_M * (1.0 + half_band);
    let t12_down = NPC_LOD1_TO_LOD2_DIST_M * (1.0 - half_band);
    match prev_tier {
        Some(0) => {
            if eff_dist_m >= t12_up {
                2
            } else if eff_dist_m >= t01_up {
                1
            } else {
                0
            }
        }
        Some(1) => {
            if eff_dist_m < t01_down {
                0
            } else if eff_dist_m >= t12_up {
                2
            } else {
                1
            }
        }
        Some(2) => {
            if eff_dist_m < t01_down {
                0
            } else if eff_dist_m < t12_down {
                1
            } else {
                2
            }
        }
        _ => {
            if eff_dist_m < NPC_LOD0_TO_LOD1_DIST_M {
                0
            } else if eff_dist_m < NPC_LOD1_TO_LOD2_DIST_M {
                1
            } else {
                2
            }
        }
    }
}

/// Selects `NpcLodDetail` visibility with a `12%` (`±6%`) hysteresis band around `cutoff_m`
/// so attached hats/props never flicker when an NPC hovers near the detail cutoff (`ADV-05`).
#[inline]
pub fn select_npc_detail_visible_hysteresis(dist_m: f32, cutoff_m: f32, was_visible: bool) -> bool {
    let half_band = NPC_LOD_HYSTERESIS_FRAC * 0.5;
    let hide_at = cutoff_m * (1.0 + half_band);
    let show_at = cutoff_m * (1.0 - half_band);
    if was_visible {
        dist_m <= hide_at
    } else {
        dist_m <= show_at
    }
}

#[derive(Resource)]
#[cfg_attr(test, derive(Default))]
pub struct ActorMaterials {
    pub(crate) carried: CarriedPropPalette,
    foodbox: Option<Handle<WorldAsset>>,
    pub hero_coat_mat: Handle<StandardMaterial>,
    pub hero_cloak_mat: Handle<StandardMaterial>,
    pub hero_sash_mat: Handle<StandardMaterial>,
    pub hero_trim_mat: Handle<StandardMaterial>,
    outfit: Option<wardrobe::Outfit>,
    lake_robe: Option<Handle<StandardMaterial>>,
    feiyu: Option<FeiyuPbrMaterials>,
    pub blade_glow: Handle<StandardMaterial>,
    pub weapon_cube: Handle<Mesh>,
    pub weapon_cyl: Handle<Mesh>,
    pub weapon_sphere: Handle<Mesh>,
    pub weapon_glbs: [Handle<WorldAsset>; 6],
    pub armor_glbs: [Handle<WorldAsset>; 5],
    pub tomb_boss_crest_glb: Handle<WorldAsset>,
    pub prop_celadon_mat: Handle<StandardMaterial>,
    pub prop_lacquer_mat: Handle<StandardMaterial>,
    pub prop_peach_mat: Handle<StandardMaterial>,
    pub prop_gold_mat: Handle<StandardMaterial>,
    pub prop_shadow_mat: Handle<StandardMaterial>,
    pub steel_mat: Handle<StandardMaterial>,
    pub brass_mat: Handle<StandardMaterial>,
    #[allow(dead_code)]
    pub boss_fire_edge: Handle<StandardMaterial>,
    pub boss_jade_edge: Handle<StandardMaterial>,
    /// Per-boss-archetype `[coat, cloak, sash, trim]` PBR materials (`0=Fortress, 1=Palace, 2=Captain`).
    pub telegraph_fill: Handle<StandardMaterial>,
    pub telegraph_ring: Handle<StandardMaterial>,
    pub telegraph_arrow: Handle<StandardMaterial>,
    pub hit_flash: Handle<StandardMaterial>,
    pub chilled: Handle<StandardMaterial>,
    pub burning: Handle<StandardMaterial>,
    pub knife_mesh: Handle<Mesh>,
    pub knife_trail_mesh: Handle<Mesh>,
    pub knife_mat: Handle<StandardMaterial>,
    pub net_mesh: Handle<Mesh>,
    pub net_mat: Handle<StandardMaterial>,
    pub liumai_wave_mesh: Handle<Mesh>,
    pub liumai_wave_mat: Handle<StandardMaterial>,
    pub liumai_core_mat: Handle<StandardMaterial>,
    pub active_projectiles: FxHashMap<u32, Entity>,
    pub lod_counts: [usize; 3],
    /// Per-Tier-0-NPC hysteresis LOD tier cache (`0..=2`, `u8::MAX` = uninitialized).
    pub npc_lod_tiers: Vec<u8>,
    pub rig_72j_scene: Option<Handle<WorldAsset>>,
    pub rig_72j_checked: bool,
}

/// Container marking primitive cylinder/robe fallback meshes on non-HM08 human Tier-0 NPCs so they
/// can be cleanly swapped out for the unified 72-joint `song_citizen_72j_base.glb` rig once loaded.
#[derive(Component, Clone, Copy, Debug)]
pub struct NpcPrimitiveFallbackRoot;

pub fn build_sector_mesh(radius: f32, half_angle_rad: f32, segments: usize) -> Mesh {
    let mut positions = Vec::with_capacity(segments + 2);
    let mut normals = Vec::with_capacity(segments + 2);
    let mut uvs = Vec::with_capacity(segments + 2);
    let mut indices = Vec::with_capacity(segments * 3);
    positions.push([0.0, 0.0, 0.0]);
    normals.push([0.0, 1.0, 0.0]);
    uvs.push([0.5, 0.0]);
    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let a = -half_angle_rad + t * half_angle_rad * 2.0;
        positions.push([a.cos() * radius, 0.0, a.sin() * radius]);
        normals.push([0.0, 1.0, 0.0]);
        uvs.push([t, 1.0]);
    }
    for i in 0..segments as u32 {
        indices.extend_from_slice(&[0, i + 2, i + 1]);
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

pub fn build_ring_mesh(inner_r: f32, outer_r: f32, segments: usize) -> Mesh {
    let mut positions = Vec::with_capacity((segments + 1) * 2);
    let mut normals = Vec::with_capacity((segments + 1) * 2);
    let mut uvs = Vec::with_capacity((segments + 1) * 2);
    let mut indices = Vec::with_capacity(segments * 6);
    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let a = t * std::f32::consts::TAU;
        let (c, s) = (a.cos(), a.sin());
        positions.push([c * inner_r, 0.0, s * inner_r]);
        positions.push([c * outer_r, 0.0, s * outer_r]);
        normals.push([0.0, 1.0, 0.0]);
        normals.push([0.0, 1.0, 0.0]);
        uvs.push([t, 0.0]);
        uvs.push([t, 1.0]);
    }
    for i in 0..segments as u32 {
        let b = i * 2;
        indices.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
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

#[allow(clippy::too_many_lines)]
pub fn spawn_actors(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    graphs: &mut Assets<AnimationGraph>,
    tex: &ProceduralTextures,
    sim: &SimWorld,
    fittings: crate::open_road_render::pannier::Fittings,
) {
    let (rig_graph, rig_nodes, upper_combat_node) =
        build_hero_masked_animation_graph(&tex.m38_hero_anims);
    commands.insert_resource(HeroRigController {
        graph: graphs.add(rig_graph),
        nodes: rig_nodes,
        upper_combat_node,
        mask_targets_registered: false,
        linked: false,
        active_clip: RIG_CLIP_IDLE,
        clip_time: 0.0,
    });
    commands.insert_resource(HeroMotionSmoother::default());
    let npc_clip_sets: [&[Handle<AnimationClip>; 6]; 5] = [
        &tex.m38_heroine_anims,
        &tex.m38_scholar_anims,
        &tex.m38_merchant_anims,
        &tex.m38_constable_anims,
        &tex.m38_warlord_anims,
    ];
    let mut npc_graphs_vec = Vec::with_capacity(5);
    let mut npc_nodes_arr = [[AnimationNodeIndex::default(); 6]; 5];
    let mut runs = [None; 5];
    for (ai, clips) in npc_clip_sets.iter().enumerate() {
        let (g, nv) =
            AnimationGraph::from_clips(clips.iter().chain(tex.m38_companion_runs.get(ai)).cloned());
        runs[ai] = match ai {
            0 | 1 => Some(nv[6]),
            3 | 4 => Some(nv[RIG_CLIP_RUN]),
            _ => None,
        };
        npc_graphs_vec.push(graphs.add(g));
        npc_nodes_arr[ai] = [nv[0], nv[1], nv[2], nv[3], nv[4], nv[5]];
    }
    commands.insert_resource(Hm08AnimLibrary {
        graphs: [
            npc_graphs_vec[0].clone(),
            npc_graphs_vec[1].clone(),
            npc_graphs_vec[2].clone(),
            npc_graphs_vec[3].clone(),
            npc_graphs_vec[4].clone(),
        ],
        nodes: npc_nodes_arr,
        runs,
    });
    let cube = meshes.add(Cuboid::from_length(1.0));
    let cyl = meshes.add(Cylinder::new(1.0, 1.0));
    let sphere = meshes.add(Sphere::new(1.0).mesh().ico(2).unwrap());
    let cone = meshes.add(Cone::new(1.0, 1.0));
    let shadow_disc = meshes.add(footing::contact::disc());
    let shadow_mat = materials.add(footing::contact::material(0.38));
    commands.insert_resource(footing::contact::Palette::new(materials));
    let song_mats = SongMaterialFactory::from_textures(tex, materials);
    let skin_mat = SongMaterialFactory::tinted(
        &tex.plaster_wall,
        materials,
        Color::srgb(0.87, 0.71, 0.57),
        0.76,
        0.0,
    );
    let hair_mat = SongMaterialFactory::tinted(
        &tex.linen_fabric,
        materials,
        Color::srgb(0.11, 0.11, 0.13),
        0.68,
        0.0,
    );
    let bamboo_hat_mat = SongMaterialFactory::tinted(
        &tex.aged_wood,
        materials,
        Color::srgb(0.76, 0.61, 0.34),
        0.78,
        0.0,
    );
    let dark_hat_mat = SongMaterialFactory::tinted(
        &tex.linen_fabric,
        materials,
        Color::srgb(0.14, 0.15, 0.19),
        0.58,
        0.0,
    );
    let hero_robe =
        tex.char_song_brocade
            .to_material(materials, Color::srgb(0.88, 0.86, 0.80), 0.64, 0.08);
    let hero_mantle =
        tex.char_song_brocade
            .to_material(materials, Color::srgb(0.14, 0.28, 0.36), 0.66, 0.06);
    let hero_sash =
        tex.char_song_brocade
            .to_material(materials, Color::srgb(0.68, 0.15, 0.11), 0.60, 0.10);
    let brass_mat = tex
        .brass
        .to_material(materials, Color::srgb(0.86, 0.70, 0.36), 0.30, 0.88);
    let hero_trim_mat =
        tex.char_shanwen_armor
            .to_material(materials, Color::srgb(0.88, 0.76, 0.48), 0.28, 0.88);
    let steel_mat = song_mats.brushed_steel.clone();
    let iron_armor =
        tex.char_shanwen_armor
            .to_material(materials, Color::srgb(0.32, 0.34, 0.38), 0.34, 0.86);
    let antler_mat = tex
        .aged_wood
        .to_material(materials, Color::srgb(0.38, 0.28, 0.19), 0.82, 0.0);

    let blade_glow = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(0.65, 3.25, 2.75, 1.0),
        unlit: true,
        ..default()
    });
    let guard_mat = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(2.2, 1.72, 0.44, 0.28),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let orb_mat = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(3.8, 2.85, 0.62, 1.0),
        unlit: true,
        ..default()
    });
    let telegraph_fill = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(0.28, 1.35, 1.18, 0.16),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let telegraph_ring = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(0.32, 0.78, 0.72, 0.22),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let telegraph_arrow = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(1.1, 3.1, 2.7, 0.85),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });

    // --- Hero Wanderer (*Xingzhe* 行者) — sculpted robes + Blender curved `gourd_douli.glb` ---
    commands
        .spawn((
            PlayerRoot,
            Transform::from_xyz(m(sim.player.x_mm), 0.04, m(sim.player.z_mm))
                .with_rotation(sim_yaw_quat(sim.player.yaw_u16)),
            Visibility::Visible,
        ))
        .with_children(|p| {
            for part in 0..4 {
                p.spawn((
                    footing::contact::Mark(part),
                    Mesh3d(shadow_disc.clone()),
                    MeshMaterial3d(shadow_mat.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                    NotShadowCaster,
                ));
            }
            // M38 CC0 MakeHuman HM08 27-joint + 10-FACS Northern Song Hero (*Xingzhe*, 179 cm, 6 C2 clips)
            p.spawn((
                PlayerSkinnedRig,
                presence::Presence::default(),
                crate::confectionery::performance::Performer::new(false),
                WorldAssetRoot(tex.glb_m38_hero_xingzhe.clone()),
                Transform::from_xyz(0.0, 0.0, 0.0)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::splat(1.0)),
                Visibility::Visible,
            ));
            for side in [-1.0f32, 1.0] {
                p.spawn((
                    PlayerLeg { side },
                    Mesh3d(cyl.clone()),
                    MeshMaterial3d(hair_mat.clone()),
                    Transform::from_xyz(0.0, 0.34, side * 0.14)
                        .with_scale(Vec3::new(0.095, 0.64, 0.095)),
                ));
            }
            p.spawn((PlayerTorso, Transform::IDENTITY, Visibility::Visible))
                .with_children(|t| {
                    // Sculpted PBR-textured *Xingzhe* wandering swordsman coat (default uniform)
                    t.spawn((
                        PlayerDefaultCoat,
                        WorldAssetRoot(tex.glb_song_hero_coat.clone()),
                        Transform::from_xyz(0.0, 0.34, 0.0),
                        Visibility::Visible,
                    ));
                    // Modular alternate sect uniform robe mesh (明火法袍 / 飞鱼官服 / 栖霞青衫)
                    t.spawn((
                        PlayerUniformCoatMesh,
                        Mesh3d(tex.mesh_song_robe.clone()),
                        MeshMaterial3d(hero_robe.clone()),
                        Transform::from_xyz(0.0, 0.04, 0.0).with_scale(Vec3::new(1.06, 1.01, 1.08)),
                        Visibility::Hidden,
                    ));
                    // Broad sculpted shoulder pauldrons & gilded gorget for MingFlame / SixDoors uniforms
                    t.spawn((
                        PlayerUniformPauldron,
                        Mesh3d(sphere.clone()),
                        MeshMaterial3d(hero_trim_mat.clone()),
                        Transform::from_xyz(0.0, 1.27, 0.0).with_scale(Vec3::new(0.24, 0.13, 0.39)),
                        Visibility::Hidden,
                    ));
                    t.spawn((
                        PlayerUniformPauldron,
                        Mesh3d(cyl.clone()),
                        MeshMaterial3d(hero_sash.clone()),
                        Transform::from_xyz(0.0, 0.87, 0.0)
                            .with_scale(Vec3::new(0.245, 0.125, 0.285)),
                        Visibility::Hidden,
                    ));
                    // 3-segment articulated indigo-linen hero cloak panels rippling with travelling cloth wave
                    for seg in 0..3usize {
                        let w_z = 0.42 + seg as f32 * 0.05;
                        t.spawn((
                            PlayerCloak { segment: seg },
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(hero_mantle.clone()),
                            Transform::from_xyz(
                                -0.22 - seg as f32 * 0.09,
                                1.12 - seg as f32 * 0.28,
                                0.0,
                            )
                            .with_rotation(Quat::from_rotation_z(-0.22 - seg as f32 * 0.11))
                            .with_scale(Vec3::new(0.045, 0.34, w_z)),
                        ));
                    }
                    // Sculpted head facing +X + curved Blender-baked woven bamboo *douli* hat
                    t.spawn((
                        PlayerStaticHead,
                        Mesh3d(tex.mesh_song_head.clone()),
                        MeshMaterial3d(skin_mat.clone()),
                        Transform::from_xyz(0.0, 1.33, 0.0),
                    ));
                    t.spawn((
                        PlayerDefaultDouli,
                        WorldAssetRoot(tex.glb_gourd_douli.clone()),
                        Transform::from_xyz(0.0, 1.64, 0.0).with_scale(Vec3::splat(1.04)),
                        Visibility::Visible,
                    ));
                    // High Song scholar/sect dark crest crown with gilded hairpin (SixDoors / QixiaJade)
                    t.spawn((
                        PlayerCrestCrown,
                        Transform::from_xyz(0.0, 1.66, 0.0),
                        Visibility::Hidden,
                    ))
                    .with_children(|cr| {
                        cr.spawn((
                            Mesh3d(cyl.clone()),
                            MeshMaterial3d(dark_hat_mat.clone()),
                            Transform::from_scale(Vec3::new(0.15, 0.19, 0.15)),
                        ));
                        cr.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(brass_mat.clone()),
                            Transform::from_xyz(-0.02, 0.04, 0.0)
                                .with_scale(Vec3::new(0.04, 0.04, 0.44)),
                        ));
                    });
                    // Twin flowing crimson hat cord ribbons (tagged `PlayerDefaultCoat` so they hide cleanly when HM08 rig links!)
                    for rz in [-0.07f32, 0.09] {
                        t.spawn((
                            PlayerDefaultCoat,
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(hero_sash.clone()),
                            Transform::from_xyz(-0.35, 1.48, rz)
                                .with_rotation(Quat::from_rotation_z(-0.56))
                                .with_scale(Vec3::new(0.05, 0.56, 0.07)),
                        ));
                    }
                    // Weapon arm wielding Jianghu Dao with brass handguard & HDR elemental aura edge
                    t.spawn((
                        PlayerWeaponPivot,
                        Transform::from_xyz(0.10, 1.12, 0.31),
                        Visibility::Visible,
                    ))
                    .with_children(|w| {
                        w.spawn((
                            Mesh3d(cone.clone()),
                            MeshMaterial3d(hero_robe.clone()),
                            Transform::from_xyz(0.16, 0.0, 0.0)
                                .with_rotation(Quat::from_rotation_z(-1.57))
                                .with_scale(Vec3::new(0.12, 0.44, 0.12)),
                        ));
                        w.spawn((
                            Mesh3d(cyl.clone()),
                            MeshMaterial3d(brass_mat.clone()),
                            Transform::from_xyz(0.37, 0.0, 0.0)
                                .with_rotation(Quat::from_rotation_z(1.57))
                                .with_scale(Vec3::new(0.11, 0.04, 0.11)),
                        ));
                        w.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(steel_mat.clone()),
                            Transform::from_xyz(0.92, 0.05, 0.0)
                                .with_rotation(Quat::from_rotation_z(0.04))
                                .with_scale(Vec3::new(1.14, 0.10, 0.032)),
                        ));
                        w.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(blade_glow.clone()),
                            bevy::light::NotShadowCaster,
                            Transform::from_xyz(0.96, 0.10, 0.0)
                                .with_rotation(Quat::from_rotation_z(0.04))
                                .with_scale(Vec3::new(1.22, 0.062, 0.056)),
                        ));
                        // Outer elemental shimmer edge wrapping the Jianghu Dao (TLBB blazing-weapon readability)
                        w.spawn((
                            Mesh3d(cube.clone()),
                            MeshMaterial3d(telegraph_ring.clone()),
                            bevy::light::NotShadowCaster,
                            Transform::from_xyz(0.98, 0.07, 0.0)
                                .with_rotation(Quat::from_rotation_z(0.04))
                                .with_scale(Vec3::new(1.30, 0.145, 0.095)),
                        ));
                    });
                });
            p.spawn((
                PlayerGuardBubble,
                Mesh3d(sphere.clone()),
                MeshMaterial3d(guard_mat),
                Transform::from_xyz(0.0, 1.05, 0.0).with_scale(Vec3::splat(1.38)),
                Visibility::Hidden,
            ));
            let armor_ring_mat = materials.add(StandardMaterial {
                base_color: Color::linear_rgba(2.8, 1.95, 0.36, 0.82),
                alpha_mode: AlphaMode::Add,
                unlit: true,
                cull_mode: None,
                ..default()
            });
            let armor_ring_mesh = meshes.add(build_ring_mesh(0.68, 0.80, 32));
            p.spawn((
                PlayerSuperArmorHalo,
                Mesh3d(armor_ring_mesh),
                MeshMaterial3d(armor_ring_mat),
                bevy::light::NotShadowCaster,
                Transform::from_xyz(0.0, 0.96, 0.0),
                Visibility::Hidden,
            ));
            for idx in 0..3 {
                p.spawn((
                    PlayerEmpowerOrb { index: idx },
                    Mesh3d(sphere.clone()),
                    MeshMaterial3d(orb_mat.clone()),
                    Transform::from_xyz(0.8, 1.35, 0.0).with_scale(Vec3::splat(0.13)),
                    Visibility::Hidden,
                ));
            }
            // M32 Brocade Cushion / Sleeping Mat revealed under hero during `Sleep` & `Relax`
            let leisure_mat_m = SongMaterialFactory::tinted(
                &tex.char_song_brocade,
                materials,
                Color::srgb(0.62, 0.19, 0.16),
                0.72,
                0.0,
            );
            let pillow_mat_m = SongMaterialFactory::tinted(
                &tex.char_song_brocade,
                materials,
                Color::srgb(0.88, 0.76, 0.44),
                0.64,
                0.0,
            );
            p.spawn((
                HeroActivityProp { kind: 8 },
                Transform::from_xyz(0.0, 0.04, 0.0),
                Visibility::Hidden,
            ))
            .with_children(|mat_e| {
                mat_e.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(leisure_mat_m),
                    Transform::from_xyz(0.0, 0.02, 0.0).with_scale(Vec3::new(1.85, 0.06, 1.10)),
                ));
                mat_e.spawn((
                    Mesh3d(cyl.clone()),
                    MeshMaterial3d(pillow_mat_m),
                    Transform::from_xyz(0.0, 0.11, -0.68)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(0.12, 0.62, 0.12)),
                ));
            });
        });

    // --- Live Ground Joystick Focus Aim Telegraph ---
    let sector_mesh = meshes.add(build_sector_mesh(1.0, 0.62, 22));
    let ring_mesh = meshes.add(build_ring_mesh(0.88, 1.0, 36));
    commands
        .spawn((
            FocusTelegraphRoot,
            Transform::from_xyz(m(sim.player.x_mm), 0.11, m(sim.player.z_mm)),
            Visibility::Visible,
        ))
        .with_children(|t| {
            t.spawn((
                FocusTelegraphFill,
                Mesh3d(sector_mesh),
                MeshMaterial3d(telegraph_fill.clone()),
                Transform::from_xyz(0.0, 0.01, 0.0),
            ));
            t.spawn((
                FocusTelegraphChargeRing,
                Mesh3d(ring_mesh.clone()),
                MeshMaterial3d(telegraph_ring.clone()),
                Transform::from_xyz(0.0, 0.025, 0.0),
            ));
            t.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(telegraph_arrow.clone()),
                Transform::from_xyz(1.45, 0.03, 0.0).with_scale(Vec3::new(1.2, 0.025, 0.14)),
            ));
        });

    // --- 18 Desaturated Authentic Song Mineral-Dyed Linen PBR Materials (AgX-Punchy tuned) ---
    let palette_rgbs: [[f32; 3]; 18] = [
        [0.42, 0.46, 0.49], // 0: slate hemp
        [0.52, 0.44, 0.34], // 1: warm tea linen
        [0.29, 0.42, 0.40], // 2: river teal
        [0.44, 0.35, 0.28], // 3: chestnut brown
        [0.64, 0.60, 0.52], // 4: unbleached subai
        [0.34, 0.41, 0.31], // 5: willow moss
        [0.54, 0.34, 0.22], // 6: merchant russet
        [0.60, 0.47, 0.26], // 7: merchant ochre
        [0.74, 0.76, 0.72], // 8: scholar celadon-white
        [0.26, 0.37, 0.52], // 9: scholar indigo
        [0.43, 0.54, 0.49], // 10: scholar bamboo-jade
        [0.20, 0.14, 0.15], // 11: Blackwind bandit charcoal-crimson
        [0.44, 0.12, 0.11], // 12: Bandit Captain lamellar crimson
        [0.14, 0.23, 0.40], // 13: Six Doors constable imperial navy
        [0.66, 0.45, 0.18], // 14: Shrine monk saffron-ochre kasaya
        [0.62, 0.42, 0.24], // 15: sika deer chestnut fallback
        [0.38, 0.40, 0.42], // 16: mountain wolf slate fallback
        [0.28, 0.21, 0.16], // 17: wild boar hide fallback
    ];
    let palette_mats: Vec<Handle<StandardMaterial>> = palette_rgbs
        .iter()
        .map(|c| {
            tex.linen_fabric
                .to_material(materials, Color::srgb(c[0], c[1], c[2]), 0.86, 0.0)
        })
        .collect();
    let bandit_trim =
        tex.linen_fabric
            .to_material(materials, Color::srgb(0.68, 0.17, 0.12), 0.72, 0.0);
    let constable_trim = brass_mat.clone();
    let hit_flash = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        emissive: LinearRgba::new(16.0, 14.2, 11.0, 1.0),
        unlit: true,
        ..default()
    });
    let chilled = materials.add(StandardMaterial {
        base_color: Color::srgb(0.46, 0.88, 1.0),
        emissive: LinearRgba::new(0.45, 1.45, 2.2, 1.0),
        perceptual_roughness: 0.28,
        ..default()
    });
    let burning = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.44, 0.16),
        emissive: LinearRgba::new(3.2, 1.1, 0.2, 1.0),
        perceptual_roughness: 0.55,
        ..default()
    });
    let windup_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.22, 0.14, 0.78),
        emissive: LinearRgba::new(5.5, 0.9, 0.4, 1.0),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let stun_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.82, 0.70, 1.0, 0.92),
        emissive: LinearRgba::new(4.8, 3.8, 9.2, 1.0),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        ..default()
    });

    let prop_celadon_mat = song_mats.celadon_ceramic.clone();
    let prop_lacquer_mat = song_mats.lacquer_wood.clone();
    let prop_peach_mat = SongMaterialFactory::tinted(
        &tex.plaster_wall,
        materials,
        Color::srgb(0.96, 0.48, 0.38),
        0.36,
        0.0,
    );
    let prop_gold_mat = SongMaterialFactory::tinted(
        &tex.brass,
        materials,
        Color::srgb(0.92, 0.74, 0.24),
        0.28,
        0.88,
    );
    let prop_shadow_mat = SongMaterialFactory::tinted(
        &tex.linen_fabric,
        materials,
        Color::srgb(0.22, 0.18, 0.34),
        0.65,
        0.0,
    );
    let prop_stoneware_mat = SongMaterialFactory::tinted(
        &tex.fortress_ashlar,
        materials,
        Color::srgb(0.42, 0.33, 0.25),
        0.56,
        0.0,
    );
    let prop_herb_green_mat = SongMaterialFactory::tinted(
        &tex.linen_fabric,
        materials,
        Color::srgb(0.32, 0.56, 0.28),
        0.78,
        0.0,
    );
    let prop_burlap_mat = SongMaterialFactory::tinted(
        &tex.linen_fabric,
        materials,
        Color::srgb(0.76, 0.65, 0.46),
        0.90,
        0.0,
    );
    let prop_silk_indigo_mat = SongMaterialFactory::tinted(
        &tex.char_song_brocade,
        materials,
        Color::srgb(0.20, 0.34, 0.56),
        0.56,
        0.04,
    );
    let prop_lantern_glow_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.86, 0.52),
        emissive: LinearRgba::new(2.8, 1.55, 0.38, 1.0),
        perceptual_roughness: 0.45,
        ..default()
    });
    let prop_bronze_mat = song_mats.aged_bronze_iron.clone();
    let prop_paper_ivory_mat = SongMaterialFactory::tinted(
        &tex.plaster_wall,
        materials,
        Color::srgb(0.90, 0.87, 0.79),
        0.84,
        0.0,
    );
    let carried_prop_pal = CarriedPropPalette {
        fittings,
        cube: meshes.add(crate::foliage_arch::with_tangents(
            Cuboid::from_length(1.0).into(),
        )),
        cyl: meshes.add(crate::foliage_arch::with_tangents(
            Cylinder::new(0.5, 1.0).into(),
        )),
        sphere: meshes.add(crate::foliage_arch::with_tangents(Sphere::new(0.5).into())),
        torus_rim: meshes.add(crate::foliage_arch::with_tangents(
            Torus::new(0.115, 0.132).into(),
        )),
        torus_arch: meshes.add(crate::foliage_arch::with_tangents(
            Torus::new(0.105, 0.120).into(),
        )),
        bamboo_mat: bamboo_hat_mat.clone(),
        dark_wood_mat: antler_mat.clone(),
        lacquer_mat: prop_lacquer_mat.clone(),
        celadon_mat: prop_celadon_mat.clone(),
        stoneware_mat: prop_stoneware_mat,
        herb_green_mat: prop_herb_green_mat,
        peach_mat: prop_peach_mat.clone(),
        gold_mat: prop_gold_mat.clone(),
        burlap_mat: prop_burlap_mat,
        silk_indigo_mat: prop_silk_indigo_mat,
        lantern_glow_mat: prop_lantern_glow_mat,
        bronze_mat: prop_bronze_mat,
        paper_ivory_mat: prop_paper_ivory_mat,
    };

    let dense_crowd = sim.agents.tier0_count > 300;
    for i in 0..sim.agents.tier0_count {
        let pal = (sim.agents.palette_idx[i] as usize).min(palette_mats.len() - 1);
        let body_mat = palette_mats[pal].clone();
        let fac = Faction::from_u8(sim.agents.faction[i]);
        let is_boss = sim.agents.cold.get(&(i as u32)).is_some_and(|c| c.is_boss);
        let is_wildling = fac.is_wildling();
        let bound_resident = sim.life_sim.resident_for_agent(i);
        let seller = bound_resident.is_some_and(|r| r.is_confectioner());
        // A patrol assigned to the arcade can share a close shot with
        // the customer, even when its simulation slot follows the crowd.
        let stationed =
            jianghu_world::qinghe::on_market(sim.agents.home_x_mm[i], sim.agents.home_z_mm[i]);
        let has_hat = sim.agents.has_hat[i] != 0;
        let use_hm08_boss = is_boss && !dense_crowd;
        let use_hm08_citizen = !is_boss
            && (seller
                || (!dense_crowd
                    && (i < 64 || bound_resident.is_some() || stationed)
                    && fac != Faction::Monk));
        let has_hm08_rig = !is_wildling && (use_hm08_boss || use_hm08_citizen);
        // Fitted actors get one stature adjustment, on the imported rig.
        // Leave the proxy fallback and animal silhouettes unchanged.
        let scale = if has_hm08_rig || seller || (is_boss && stationed) {
            1.
        } else if is_boss {
            1.28
        } else {
            0.94 + ((sim.agents.seed_id[i] & 0xF) as f32 * 0.008)
        };

        let npc_ent = commands
            .spawn((
                NpcRoot {
                    idx: i,
                    is_wildling,
                    base_scale: scale,
                },
                NpcMotionSmoother {
                    initialized: false,
                    smoothed_yaw: sim_yaw_rad(sim.agents.yaw_u16[i]),
                    smoothed_speed_mps: 0.0,
                    has_hm08_rig,
                },
                Transform::from_xyz(
                    m(sim.agents.rel_x_mm[i]),
                    resolve_npc_render_y_m(sim, i),
                    m(sim.agents.rel_z_mm[i]),
                )
                .with_rotation(sim_yaw_quat(sim.agents.yaw_u16[i]))
                .with_scale(Vec3::splat(scale)),
                Visibility::Visible,
            ))
            .with_children(|p| {
                if is_wildling {
                    p.spawn((
                        Mesh3d(shadow_disc.clone()),
                        MeshMaterial3d(shadow_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.013, 0.0).with_scale(Vec3::new(1.38, 1.0, 0.94)),
                    ));
                    match fac {
                        Faction::WildlingDeer => {
                            p.spawn((
                                WorldAssetRoot(tex.glb_sika_deer.clone()),
                                Transform::from_scale(Vec3::splat(1.06)),
                            ));
                        }
                        Faction::WildlingWolf => {
                            p.spawn((
                                WorldAssetRoot(tex.glb_mountain_wolf.clone()),
                                Transform::from_scale(Vec3::splat(1.08)),
                            ));
                            p.spawn((
                                NpcWindupRing { idx: i },
                                Mesh3d(ring_mesh.clone()),
                                MeshMaterial3d(windup_mat.clone()),
                                Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::splat(0.95)),
                                Visibility::Hidden,
                            ));
                        }
                        Faction::WildlingTiger => {
                            p.spawn((
                                WorldAssetRoot(tex.glb_mountain_tiger.clone()),
                                Transform::from_scale(Vec3::splat(1.16)),
                            ));
                            p.spawn((
                                NpcWindupRing { idx: i },
                                Mesh3d(ring_mesh.clone()),
                                MeshMaterial3d(windup_mat.clone()),
                                Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::splat(1.22)),
                                Visibility::Hidden,
                            ));
                        }
                        Faction::WildlingCrane => {
                            p.spawn((
                                WorldAssetRoot(tex.glb_red_crowned_crane.clone()),
                                Transform::from_scale(Vec3::splat(1.06)),
                            ));
                        }
                        _ => {
                            p.spawn((
                                WorldAssetRoot(tex.glb_wild_boar.clone()),
                                Transform::from_scale(Vec3::splat(1.05)),
                            ));
                        }
                    }
                    return;
                }

                // M38 Massive Character Overhaul:
                // - Named commanders keep the authored stature of Hu (191 cm) or Zhan (183 cm).
                // - Front-row Tier-0 Qinghe townsfolk/scholars/merchants/constables/bandits (`<= 48`) spawn
                //   all 5 distinct anatomical MakeHuman HM08 Northern Song archetypes (`162.5 cm -> 191 cm`,
                //   authentic Song coiffures, *dongpojin*, *zhanjiao futou*, live C2 animations + 10-FACS)!
                let is_combatant =
                    matches!(fac, Faction::BlackwindBandit | Faction::SixDoorsConstable);
                if use_hm08_boss {
                    let hx = sim.agents.home_x_mm[i];
                    let hz = sim.agents.home_z_mm[i];
                    let style = if hx > 46_000 && hz < -42_000 {
                        0u8 // Fortress Warlord (`伏牛堡主·镇山虎`)
                    } else if hx < -44_000 && hz < -42_000 {
                        1u8 // Palace Sentinel (`玄宫镇陵·玄甲煞`)
                    } else {
                        2u8 // Bandit Captain (`黑风哨长·独眼狼` / `黑风铁面头目`)
                    };
                    let (boss_arch, boss_glb, boss_bespoke) = if style == 2 {
                        // Wave-24 Contract B: Bandit Captains wear bespoke Houdini 22 `BanditRaider` (`Zhan` skeleton)!
                        (
                            3u8,
                            tex.glb_m38_constable_zhan.clone(),
                            Some(BespokeRigKind::BanditRaider),
                        )
                    } else if should_use_horned_warlord_armor(hx, hz, false) {
                        (4u8, tex.glb_m38_warlord_hu.clone(), None)
                    } else {
                        (
                            3u8,
                            tex.glb_m38_constable_zhan.clone(),
                            Some(BespokeRigKind::BanditRaider),
                        )
                    };
                    let mut b_cmd = p.spawn((
                        BossSkinnedRig {
                            idx: i,
                            style,
                            hand: None,
                        },
                        Hm08NpcRig {
                            sim_idx: i,
                            archetype: boss_arch,
                            mood: 3, // fierce / irritated warlord FACS
                            active_clip: 0,
                            clip_time: (i as f32) * 0.43,
                            seed_phase: (i as f32) * 1.17,
                        },
                        WorldAssetRoot(boss_glb),
                        Transform::from_xyz(0.0, 0.0, 0.0)
                            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::splat(1.0)),
                        Visibility::Inherited,
                    ));
                    if let Some(bk) = boss_bespoke {
                        b_cmd.insert(BespokeBossRigUpgrade::new(bk));
                    }
                } else if use_hm08_citizen {
                    let (archetype, glb_handle, mood, bespoke_hostile) = if seller {
                        (2u8, tex.glb_m38_merchant_zhang.clone(), 1u8, None)
                    } else {
                        match fac {
                            Faction::Scholar => (1u8, tex.glb_m38_scholar_su.clone(), 0u8, None),
                            Faction::SixDoorsConstable => {
                                (3u8, tex.glb_m38_constable_zhan.clone(), 2u8, None)
                            }
                            Faction::BlackwindBandit => {
                                // Wave-24 Contract B: Equip Blackwind Bandits & marauders with the
                                // bespoke Houdini 22 `song_npc_bandit_raider_27j_fit.glb` (`Zhan` skeleton:
                                // brigandine vest, iron bracers, outlaw headwrap & cheek scar)!
                                (
                                    3u8,
                                    tex.glb_m38_constable_zhan.clone(),
                                    3u8,
                                    Some(BespokeRigKind::BanditRaider),
                                )
                            }
                            _ => {
                                // Alternate authentic Song maiden (`Lin Wan`, 162.5cm) & merchant (`Zhang`, 171.5cm)
                                if (i % 2) == 0 {
                                    (0u8, tex.glb_m38_heroine_linwan.clone(), 0u8, None)
                                } else {
                                    (2u8, tex.glb_m38_merchant_zhang.clone(), 1u8, None)
                                }
                            }
                        }
                    };
                    let mut model = p.spawn((
                        Hm08NpcRig {
                            sim_idx: i,
                            archetype,
                            mood,
                            active_clip: 0,
                            clip_time: (i as f32) * 0.51,
                            seed_phase: (i as f32) * 1.31,
                        },
                        WorldAssetRoot(glb_handle),
                        Transform::from_rotation(Quat::from_rotation_y(
                            std::f32::consts::FRAC_PI_2,
                        )),
                        Visibility::Inherited,
                    ));
                    if let Some(bk) = bespoke_hostile {
                        model.insert(BespokeBossRigUpgrade::new(bk));
                    }
                    if seller {
                        model.insert(crate::confectionery::performance::Performer::new(true));
                    }
                } else {
                    let fallback_apose = APoseCalibration45::canonical();
                    let arm_abduct_z =
                        (f32::from(fallback_apose.elbow_bend_mrad) * 0.001).clamp(0.08, 0.22);
                    p.spawn((
                        NpcPrimitiveFallbackRoot,
                        Transform::IDENTITY,
                        Visibility::Inherited,
                    ))
                    .with_children(|fb| {
                        fb.spawn((
                            NpcVisualBody {
                                idx: i,
                                base_mat: body_mat.clone(),
                            },
                            Mesh3d(tex.mesh_song_robe.clone()),
                            MeshMaterial3d(body_mat.clone()),
                            Transform::IDENTITY,
                        ));
                        // M34 root-cause fix: articulated Song shoulders, swinging sleeved arms & waist sash
                        // calibrated with `APoseCalibration45` rest flexion so townsfolk never read as rigid pins!
                        if !dense_crowd || i < 220 {
                            let sash_mat = if fac == Faction::Monk {
                                bandit_trim.clone()
                            } else if fac == Faction::SixDoorsConstable {
                                constable_trim.clone()
                            } else {
                                dark_hat_mat.clone()
                            };
                            fb.spawn((
                                NpcLodDetail { idx: i },
                                Mesh3d(cyl.clone()),
                                MeshMaterial3d(sash_mat),
                                Transform::from_xyz(0.0, 0.86, 0.0)
                                    .with_scale(Vec3::new(0.205, 0.095, 0.235)),
                            ));
                            for side in [-1.0f32, 1.0f32] {
                                fb.spawn((
                                    NpcLodDetail { idx: i },
                                    NpcLimbArm { idx: i, side },
                                    Transform::from_xyz(0.0, 1.24, side * 0.245),
                                    Visibility::Inherited,
                                ))
                                .with_children(|arm| {
                                    arm.spawn((
                                        Mesh3d(sphere.clone()),
                                        MeshMaterial3d(body_mat.clone()),
                                        Transform::from_xyz(0.0, -0.02, 0.0)
                                            .with_scale(Vec3::new(0.095, 0.09, 0.088)),
                                    ));
                                    arm.spawn((
                                        Mesh3d(cyl.clone()),
                                        MeshMaterial3d(body_mat.clone()),
                                        Transform::from_xyz(0.02, -0.22, 0.0)
                                            .with_rotation(Quat::from_rotation_z(arm_abduct_z))
                                            .with_scale(Vec3::new(0.072, 0.36, 0.082)),
                                    ));
                                    arm.spawn((
                                        Mesh3d(sphere.clone()),
                                        MeshMaterial3d(skin_mat.clone()),
                                        Transform::from_xyz(0.04, -0.42, 0.0)
                                            .with_scale(Vec3::splat(0.056)),
                                    ));
                                });
                            }
                        }
                        if !dense_crowd || i < 200 {
                            if fac == Faction::Monk {
                                fb.spawn((
                                    Mesh3d(sphere.clone()),
                                    MeshMaterial3d(bandit_trim.clone()),
                                    Transform::from_xyz(0.0, 1.24, 0.0)
                                        .with_scale(Vec3::new(0.21, 0.12, 0.28)),
                                ));
                            } else if is_boss {
                                fb.spawn((
                                    Mesh3d(sphere.clone()),
                                    MeshMaterial3d(iron_armor.clone()),
                                    Transform::from_xyz(0.0, 1.30, 0.0)
                                        .with_scale(Vec3::new(0.27, 0.18, 0.38)),
                                ));
                                fb.spawn((
                                    Mesh3d(cube.clone()),
                                    MeshMaterial3d(bandit_trim.clone()),
                                    Transform::from_xyz(-0.26, 0.86, 0.0)
                                        .with_rotation(Quat::from_rotation_z(-0.22))
                                        .with_scale(Vec3::new(0.06, 0.92, 0.46)),
                                ));
                            }
                        }

                        // Sculpted instanced head facing +X & authentic Northern Song headgear
                        fb.spawn((
                            Mesh3d(tex.mesh_song_head.clone()),
                            MeshMaterial3d(skin_mat.clone()),
                            Transform::from_xyz(0.0, 1.32, 0.0),
                        ));
                        match fac {
                            Faction::SixDoorsConstable => {
                                fb.spawn((
                                    Mesh3d(cyl.clone()),
                                    MeshMaterial3d(dark_hat_mat.clone()),
                                    Transform::from_xyz(0.0, 1.66, 0.0)
                                        .with_scale(Vec3::new(0.20, 0.18, 0.20)),
                                ));
                                // Iconic Song dynasty twin stiff horizontal official hat wings (*zhanjiao futou*)
                                fb.spawn((
                                    Mesh3d(cube.clone()),
                                    MeshMaterial3d(dark_hat_mat.clone()),
                                    Transform::from_xyz(-0.04, 1.65, 0.0)
                                        .with_scale(Vec3::new(0.07, 0.055, 0.82)),
                                ));
                            }
                            Faction::BlackwindBandit if is_boss => {
                                fb.spawn((
                                    Mesh3d(cone.clone()),
                                    MeshMaterial3d(bandit_trim.clone()),
                                    Transform::from_xyz(0.0, 1.72, 0.0)
                                        .with_scale(Vec3::new(0.50, 0.28, 0.50)),
                                ));
                                fb.spawn((
                                    Mesh3d(cube.clone()),
                                    MeshMaterial3d(iron_armor.clone()),
                                    Transform::from_xyz(0.15, 1.50, 0.0)
                                        .with_scale(Vec3::new(0.09, 0.20, 0.24)),
                                ));
                            }
                            Faction::BlackwindBandit => {
                                fb.spawn((
                                    Mesh3d(cone.clone()),
                                    MeshMaterial3d(dark_hat_mat.clone()),
                                    Transform::from_xyz(0.0, 1.71, 0.0)
                                        .with_scale(Vec3::new(0.46, 0.24, 0.46)),
                                ));
                            }
                            Faction::Monk => {} // cleanly shaved serene head
                            _ if has_hat => {
                                fb.spawn((
                                    Mesh3d(cone.clone()),
                                    MeshMaterial3d(bamboo_hat_mat.clone()),
                                    Transform::from_xyz(0.0, 1.70, 0.0)
                                        .with_scale(Vec3::new(0.46, 0.24, 0.46)),
                                ));
                            }
                            _ if !dense_crowd || i < 200 => {
                                // Sculpted dark topknot hair bun (*faji*) for bare-headed Song civilians & scholars
                                fb.spawn((
                                    Mesh3d(sphere.clone()),
                                    MeshMaterial3d(hair_mat.clone()),
                                    Transform::from_xyz(-0.02, 1.67, 0.0)
                                        .with_scale(Vec3::splat(0.085)),
                                ));
                                if fac == Faction::Scholar {
                                    fb.spawn((
                                        Mesh3d(cube.clone()),
                                        MeshMaterial3d(dark_hat_mat.clone()),
                                        Transform::from_xyz(0.0, 1.69, 0.0)
                                            .with_scale(Vec3::new(0.22, 0.16, 0.22)),
                                    ));
                                }
                            }
                            _ => {}
                        }
                    });
                }

                if !dense_crowd || i < 180 {
                    p.spawn((
                        NpcLodDetail { idx: i },
                        Mesh3d(shadow_disc.clone()),
                        MeshMaterial3d(shadow_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.013, 0.0),
                    ));
                    if is_combatant {
                        let sash_m = if fac == Faction::SixDoorsConstable {
                            constable_trim.clone()
                        } else {
                            bandit_trim.clone()
                        };
                        if !use_hm08_boss && !use_hm08_citizen {
                            p.spawn((
                                NpcLodDetail { idx: i },
                                Mesh3d(cyl.clone()),
                                MeshMaterial3d(sash_m),
                                Transform::from_xyz(0.0, 0.88, 0.0)
                                    .with_scale(Vec3::new(0.22, 0.12, 0.27)),
                            ));
                            p.spawn((
                                NpcArmSwing { idx: i },
                                Transform::from_xyz(0.08, 1.06, 0.28),
                                Visibility::Inherited,
                            ))
                            .with_children(|arm| {
                                let blade_w = if is_boss { 0.042 } else { 0.026 };
                                let blade_l = if is_boss { 0.96 } else { 0.78 };
                                let blade_t = if is_boss { 0.012 } else { 0.010 };
                                arm.spawn((
                                    Mesh3d(cube.clone()),
                                    MeshMaterial3d(steel_mat.clone()),
                                    Transform::from_xyz(blade_l * 0.55, 0.0, 0.0)
                                        .with_scale(Vec3::new(blade_l, blade_w, blade_t)),
                                ));
                            });
                        }
                        p.spawn((
                            NpcWindupRing { idx: i },
                            Mesh3d(ring_mesh.clone()),
                            MeshMaterial3d(windup_mat.clone()),
                            Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::splat(1.05)),
                            Visibility::Hidden,
                        ));
                        p.spawn((
                            NpcStunHalo { idx: i },
                            Mesh3d(ring_mesh.clone()),
                            MeshMaterial3d(stun_mat.clone()),
                            Transform::from_xyz(0.0, 2.04, 0.0).with_scale(Vec3::splat(0.48)),
                            Visibility::Hidden,
                        ));
                    } else if fac == Faction::Monk {
                        p.spawn((
                            Mesh3d(cyl.clone()),
                            MeshMaterial3d(antler_mat.clone()),
                            Transform::from_xyz(0.10, 0.98, 0.28)
                                .with_scale(Vec3::new(0.032, 1.92, 0.032)),
                        ));
                    }
                }
            })
            .id();
        let is_logistics_carrier =
            sim.is_porter(i) || sim.porter_carriers.iter().any(|c| c.agent_idx == i);
        if !is_wildling && (bound_resident.is_some() || is_logistics_carrier) {
            commands
                .entity(npc_ent)
                .insert(carried::CarrySlot::default());
        }
    }

    let knife_mesh = meshes.add(Cuboid::new(0.22, 0.008, 0.018));
    let knife_trail_mesh = meshes.add(Cuboid::new(0.32, 0.004, 0.008));
    let knife_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.68, 0.78, 0.88, 0.24),
        emissive: LinearRgba::new(0.22, 0.34, 0.48, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let net_mesh = meshes.add(build_ring_mesh(0.18, 1.15, 10));
    let net_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.94, 0.74, 0.30, 0.86),
        emissive: LinearRgba::new(4.4, 3.2, 1.1, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });

    let boss_fire_edge = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(3.4, 1.15, 0.22, 1.0),
        unlit: true,
        ..default()
    });
    let boss_jade_edge = materials.add(StandardMaterial {
        base_color: Color::linear_rgba(0.38, 2.85, 2.35, 1.0),
        unlit: true,
        ..default()
    });

    let liumai_wave_mesh = meshes.add(build_sector_mesh(1.38, 0.72, 16));
    let liumai_wave_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.18, 0.88, 1.0, 0.92),
        emissive: LinearRgba::new(0.85, 4.6, 6.8, 1.0),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let liumai_core_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.92, 0.98, 1.0, 0.96),
        emissive: LinearRgba::new(5.8, 6.4, 7.6, 1.0),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let weapon_glbs = [
        tex.glb_weapon_jian.clone(),
        tex.glb_weapon_dadao.clone(),
        tex.glb_weapon_qiang.clone(),
        tex.glb_weapon_tiegon.clone(),
        tex.glb_weapon_tieshan.clone(),
        tex.glb_weapon_shuangbi.clone(),
    ];
    let armor_glbs = [
        tex.glb_hero_cuirass.clone(),
        tex.glb_hero_pauldron_l.clone(),
        tex.glb_hero_pauldron_r.clone(),
        tex.glb_hero_tassets.clone(),
        tex.glb_hero_jade_crown.clone(),
    ];

    // M33 — Spawn all curated ridable Northern Song Warhorses (`照夜玉狮子`, `乌骓`, `枣红`, `汗血`)
    for (idx, h) in sim.horse_mounts.iter().enumerate() {
        let hy = m(sim.scene.terrain_height_at(h.x_mm, h.z_mm, 0).0);
        commands
            .spawn((
                HorseMountVisual { idx },
                Transform::from_xyz(m(h.x_mm), hy, m(h.z_mm))
                    .with_rotation(sim_yaw_quat(h.yaw_u16)),
                Visibility::Visible,
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(shadow_disc.clone()),
                    MeshMaterial3d(shadow_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.013, 0.0).with_scale(Vec3::new(2.35, 1.0, 1.25)),
                ));
                p.spawn((
                    courser::MountedBody,
                    WorldAssetRoot(tex.glb_song_warhorse.clone()),
                    Transform::from_scale(Vec3::splat(courser::SCALE)),
                ));
            });
    }

    // M57 — Filmic 3-Point Hero Rim-Accent Light (crisp AgX figure-ground silhouette lift!)
    commands.spawn((
        HeroRimLight,
        PointLight {
            color: Color::srgb(1.0, 0.94, 0.82),
            intensity: 4_800.0,
            range: 2.45,
            radius: 0.35,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(
            m(sim.player.x_mm) + 1.55,
            m(sim.player.elevation_mm) + 2.75,
            m(sim.player.z_mm) - 1.75,
        ),
    ));

    // M57/M59 + W23-5 + W24-4 — Permanent 27-Joint HM08 Articulated Sacred-Mountain Grandmasters
    // (Huashan 32m, Emei 36m & Shaolin 26m; bespoke Houdini 22 `CrimsonLady` on Emei Abbess &
    // clean-shaven saffron-kasaya `ShaolinAbbot` on 玄慈方丈 — ZERO horned Warlord helmet!).
    let mountain_boss_specs = [
        (
            0usize, // 风清玄 · 华山剑圣 (27-joint HM08 Song Taoist Sword-Saint)
            1u8,
            tex.glb_m38_scholar_su.clone(),
            tex.glb_weapon_jian.clone(),
            1.10f32,
            Color::srgb(0.56, 0.86, 0.96),
            None,
        ),
        (
            1, // 灭绝静慧 · 峨眉宗师 (bespoke Houdini 22 `CrimsonLady`, `Linwan` skeleton)
            0,
            tex.glb_m38_heroine_linwan.clone(),
            tex.glb_weapon_jian.clone(),
            1.14,
            Color::srgb(0.98, 0.84, 0.40),
            Some(BespokeRigKind::CrimsonLady),
        ),
        (
            2, // 玄慈方丈 · 少林金身 (bespoke Houdini 22 `ShaolinAbbot`, `Su` skeleton — ZERO horned helmet!)
            1,
            tex.glb_m38_scholar_su.clone(),
            tex.glb_weapon_tiegon.clone(),
            1.06,
            Color::srgb(1.00, 0.68, 0.20),
            Some(BespokeRigKind::ShaolinAbbot),
        ),
    ];
    for (idx, archetype, hm08_glb, weapon_glb, hm08_scale, sash_col, bespoke_kind) in
        mountain_boss_specs
    {
        let b = &sim.mountain_trials.bosses[idx];
        commands
            .spawn((
                MountainTrialBossRoot { idx },
                Transform::from_xyz(m(b.x_mm), m(b.elevation_mm), m(b.z_mm))
                    .with_rotation(sim_yaw_quat(b.yaw_u16)),
                Visibility::Visible,
            ))
            .with_children(|boss| {
                // Ground contact shadow disc
                boss.spawn((
                    Mesh3d(shadow_disc.clone()),
                    MeshMaterial3d(shadow_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.013, 0.0).with_scale(Vec3::new(1.55, 1.0, 1.55)),
                ));
                // Subtle dramatic summit rim PointLight on the grandmaster
                boss.spawn((
                    PointLight {
                        color: sash_col,
                        intensity: 4_400.0,
                        range: 7.2,
                        radius: 0.28,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 2.35, 0.0),
                ));
                // Full 27-joint + 10-FACS MakeHuman HM08 Northern Song Grandmaster character GLB
                // bound directly to `BattleMotionGraph` via `MountainTrialBossRig`!
                let mut m_rig = boss.spawn((
                    MountainTrialBossRig { idx },
                    Hm08NpcRig {
                        sim_idx: usize::MAX,
                        archetype,
                        mood: 2, // Focused martial grandmaster gaze
                        active_clip: 0,
                        clip_time: idx as f32 * 0.9,
                        seed_phase: idx as f32 * 1.7,
                    },
                    WorldAssetRoot(hm08_glb),
                    Transform::from_xyz(0.0, 0.0, 0.0)
                        .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::splat(hm08_scale)),
                    Visibility::Inherited,
                ));
                if let Some(bk) = bespoke_kind {
                    m_rig.insert(BespokeBossRigUpgrade::new(bk));
                }
                // Bespoke Houdini 22 `ShaolinAbbot` (clean-shaven + 六点戒疤) & `CrimsonLady`
                // (twin silver pins + Groom locks) carry their own sculpted heads — zero pasted crowns!
                if bespoke_kind.is_none() {
                    boss.spawn((
                        WorldAssetRoot(tex.glb_hero_jade_crown.clone()),
                        Transform::from_xyz(0.0, 1.94, 0.0).with_scale(Vec3::splat(1.10)),
                    ));
                }
                // Right-hand Grandmaster Legend Weapon (`独孤无锋剑` / `倚天青霜剑` / `少林降魔禅杖`):
                // authored at grip-origin `Transform::IDENTITY` so `sync_mountain_trial_bosses`
                // parents it directly onto the live `R_Hand` bone via `grip::socket` (`W25-2`)!
                boss.spawn((
                    MountainTrialBossWeapon { idx },
                    Transform::IDENTITY,
                    Visibility::Hidden,
                ))
                .with_children(|wp| {
                    wp.spawn((WorldAssetRoot(weapon_glb), Transform::IDENTITY));
                });
            });
    }

    // M80 + W22-5 + W23-5 + W24-4: Spawn ALL 8 Tiered Wuxia Legend Bosses (`T1` Gu Long -> `T5+ APEX`
    // Xiongba, Dugu Jiujian & `T6 SOVEREIGN` Jiansheng) with bespoke Houdini 22 27-joint silhouettes!
    let legend_boss_specs = [
        (
            0usize, // T1 飞刀浪子 · 沈探花 (Gu Long — scholar duelist with twin daggers)
            1u8,
            tex.glb_m38_scholar_su.clone(),
            tex.glb_weapon_shuangbi.clone(),
            1.08f32,
            Color::srgb(0.92, 0.78, 0.42),
            None,
        ),
        (
            1, // T2 踏雪剑神 · 柳孤云 (Gu Long — snow-white frost fan / sword saint)
            1u8,
            tex.glb_m38_scholar_su.clone(),
            tex.glb_weapon_tieshan.clone(),
            1.14,
            Color::srgb(0.76, 0.92, 1.00),
            None,
        ),
        (
            2, // T3 降龙豪侠 · 萧北峰 (bespoke Houdini 22 `Xiongba` sovereign mantle, `Hu` skeleton)
            4u8,
            tex.glb_m38_warlord_hu.clone(),
            tex.glb_weapon_tiegon.clone(),
            1.16,
            Color::srgb(0.98, 0.62, 0.16),
            Some(BespokeRigKind::Xiongba),
        ),
        (
            3, // T4 绣花红魅 · 慕容青莲 (bespoke Houdini 22 `CrimsonLady` phoenix silk, `Linwan` skeleton)
            0u8,
            tex.glb_m38_heroine_linwan.clone(),
            tex.glb_weapon_tieshan.clone(),
            1.12,
            Color::srgb(0.94, 0.28, 0.14),
            Some(BespokeRigKind::CrimsonLady),
        ),
        (
            4, // T5 天霜风神 · 聂步双绝 (bespoke Houdini 22 `BanditRaider` brigandine/scar, `Zhan` skeleton)
            3u8,
            tex.glb_m38_constable_zhan.clone(),
            tex.glb_weapon_dadao.clone(),
            1.18,
            Color::srgb(0.24, 0.86, 0.88),
            Some(BespokeRigKind::BanditRaider),
        ),
        (
            5, // T5+ APEX 天下会主 · 雄镇山河 (bespoke Houdini 22 `Xiongba` dragon-cloud sovereign!)
            4u8,
            tex.glb_m38_warlord_hu.clone(),
            tex.glb_weapon_qiang.clone(),
            1.24,
            Color::srgb(0.98, 0.72, 0.22),
            Some(BespokeRigKind::Xiongba),
        ),
        (
            6, // T5+ APEX 独孤剑传人 · 独孤求败 (bespoke Houdini 22 `Dugu` rig!)
            2u8,
            tex.glb_m38_hero_xingzhe.clone(),
            tex.glb_weapon_jian.clone(),
            1.16,
            Color::srgb(0.56, 0.78, 0.96),
            Some(BespokeRigKind::Dugu),
        ),
        (
            7, // T6 SOVEREIGN 剑庐绝世宗师 · 剑圣 (bespoke Houdini 22 `Jiansheng` rig!)
            1u8,
            tex.glb_m38_scholar_su.clone(),
            tex.glb_weapon_jian.clone(),
            1.22,
            Color::srgb(0.20, 0.92, 0.82),
            Some(BespokeRigKind::Jiansheng),
        ),
    ];
    for (idx, archetype, hm08_glb, weapon_glb, hm08_scale, rim_col, bespoke_kind) in
        legend_boss_specs
    {
        let Some(b) = sim.wuxia_gauntlet.bosses.get(idx) else {
            continue;
        };
        commands
            .spawn((
                WuxiaLegendBossRoot { idx },
                Transform::from_xyz(m(b.x_mm), m(b.elevation_mm), m(b.z_mm))
                    .with_rotation(legend_root_rotation(sim, b.yaw_u16)),
                Visibility::Hidden,
            ))
            .with_children(|boss| {
                boss.spawn((
                    Mesh3d(shadow_disc.clone()),
                    MeshMaterial3d(shadow_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.013, 0.0).with_scale(Vec3::new(1.65, 1.0, 1.65)),
                ));
                boss.spawn((
                    PointLight {
                        color: rim_col,
                        intensity: 5_200.0,
                        range: 8.2,
                        radius: 0.30,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 2.45, 0.45),
                ));
                let mut l_rig = boss.spawn((
                    WuxiaLegendBossRig { idx },
                    Hm08NpcRig {
                        sim_idx: usize::MAX,
                        archetype,
                        mood: 3, // Intense martial duel focus
                        active_clip: 0,
                        clip_time: idx as f32 * 0.7,
                        seed_phase: 10.0 + idx as f32 * 1.9,
                    },
                    WorldAssetRoot(hm08_glb),
                    Transform::from_xyz(0.0, 0.0, 0.0)
                        .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::splat(hm08_scale)),
                    Visibility::Inherited,
                ));
                if let Some(bk) = bespoke_kind {
                    l_rig.insert(BespokeBossRigUpgrade::new(bk));
                }
                // Bespoke Houdini 22 boss rigs carry their own sculpted bronze crowns, silver pins,
                // outlaw headwraps, Dao-guan & Groom hair — NEVER paste redundant crowns on top!
                if bespoke_kind.is_none() {
                    boss.spawn((
                        WorldAssetRoot(tex.glb_hero_jade_crown.clone()),
                        Transform::from_xyz(0.0, 1.98 * (hm08_scale / 1.10), 0.0)
                            .with_scale(Vec3::splat(1.12)),
                    ));
                }
                boss.spawn((
                    WuxiaLegendBossWeapon { idx },
                    Transform::IDENTITY,
                    Visibility::Hidden,
                ))
                .with_children(|wp| {
                    wp.spawn((WorldAssetRoot(weapon_glb), Transform::IDENTITY));
                });
            });
    }

    // Wave-22/23 (`W22-5` / `W23-5`): Spawn live 3D rigs & forged martial weapons for all 10
    // M106 Outer Wave 4–5B Frontier Bosses (`R22–R31`), wired into `BattleMotionGraph` with
    // zero cloned back-halo wheels!
    for (idx, ob) in sim.outer_bosses_crypts.bosses.iter().enumerate() {
        let style =
            jianghu_sim::wuxia_boss_gauntlet::BossMartialStyleId::for_outer_boss_region(ob.region);
        let prof = style.profile();
        let (arch, hm08_glb, wep_glb, body_scale, bespoke_kind) =
            outer_boss_visual_handles(prof.weapon_visual, tex);
        let rim = prof.palette.mid_hue;
        commands
            .spawn((
                OuterRegionBossRoot { idx },
                Transform::from_xyz(m(ob.x_mm), m(ob.elev_mm), m(ob.z_mm)),
                Visibility::Hidden,
            ))
            .with_children(|boss| {
                boss.spawn((
                    Mesh3d(shadow_disc.clone()),
                    MeshMaterial3d(shadow_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.013, 0.0).with_scale(Vec3::new(1.55, 1.0, 1.55)),
                ));
                boss.spawn((
                    PointLight {
                        color: Color::srgb(rim[0], rim[1], rim[2]),
                        intensity: 4_800.0,
                        range: 7.8,
                        radius: 0.28,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 2.35, 0.42),
                ));
                let mut o_rig = boss.spawn((
                    OuterRegionBossRig { idx },
                    Hm08NpcRig {
                        sim_idx: usize::MAX,
                        archetype: arch,
                        mood: 3,
                        active_clip: 0,
                        clip_time: idx as f32 * 0.65,
                        seed_phase: 34.0 + idx as f32 * 1.7,
                    },
                    WorldAssetRoot(hm08_glb),
                    Transform::from_xyz(0.0, 0.0, 0.0)
                        .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::splat(body_scale)),
                    Visibility::Inherited,
                ));
                if let Some(bk) = bespoke_kind {
                    o_rig.insert(BespokeBossRigUpgrade::new(bk));
                }
                if bespoke_kind.is_none() {
                    boss.spawn((
                        WorldAssetRoot(if prof.grants_poise_hyper_armor {
                            tex.glb_tomb_boss_crest.clone()
                        } else {
                            tex.glb_hero_jade_crown.clone()
                        }),
                        Transform::from_xyz(0.0, 1.96 * (body_scale / 1.10), 0.0).with_scale(
                            Vec3::splat(if prof.grants_poise_hyper_armor {
                                0.40
                            } else {
                                1.08
                            }),
                        ),
                    ));
                }
                boss.spawn((
                    OuterRegionBossWeapon { idx },
                    Transform::IDENTITY,
                    Visibility::Hidden,
                ))
                .with_children(|wp| {
                    wp.spawn((WorldAssetRoot(wep_glb), Transform::IDENTITY));
                });
            });
    }

    // M81: Spawn 18 Tiered Enemy Squad Vanguard Guards, 24 Destructible Arena Cover Props
    // (`雕龙石柱` & `玄铁战鼎`), and 6 Sculpted Boss-Lair Martial War Banners!
    let shield_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.30, 0.28),
        metallic: 0.84,
        perceptual_roughness: 0.36,
        ..default()
    });
    for (idx, g) in sim.squads_lairs.guards.iter().enumerate() {
        let is_outer_lair = g.lair_idx != 0;
        let (arch_u8, hm08_glb, wep_glb, has_shield, sq_bespoke) = match g.archetype {
            jianghu_sim::EnemySquadArchetype::IronShieldGuard => {
                if should_use_horned_warlord_armor(g.x_mm, g.z_mm, is_outer_lair) {
                    (
                        3u8,
                        tex.glb_m38_constable_zhan.clone(),
                        tex.glb_weapon_dadao.clone(),
                        true,
                        Some(BespokeRigKind::BanditRaider),
                    )
                } else {
                    // Wave-13 (`D4`): Keep peaceful Qinghe market-adjacent `IronShieldGuard`
                    // in clean Song town guard attire instead of horned Warlord Hu armor.
                    (
                        3u8,
                        tex.glb_m38_constable_zhan.clone(),
                        tex.glb_weapon_dadao.clone(),
                        true,
                        None,
                    )
                }
            }
            jianghu_sim::EnemySquadArchetype::SpearPhalanx => (
                1u8,
                tex.glb_m38_scholar_su.clone(),
                tex.glb_weapon_qiang.clone(),
                false,
                None,
            ),
            jianghu_sim::EnemySquadArchetype::SunflowerAssassin => (
                0u8,
                tex.glb_m38_heroine_linwan.clone(),
                tex.glb_weapon_shuangbi.clone(),
                false,
                Some(BespokeRigKind::CrimsonLady),
            ),
            jianghu_sim::EnemySquadArchetype::FrostCloudEnforcer => (
                3u8,
                tex.glb_m38_constable_zhan.clone(),
                tex.glb_weapon_tiegon.clone(),
                false,
                Some(BespokeRigKind::BanditRaider),
            ),
        };
        commands
            .spawn((
                SquadEnemyRoot { idx },
                Transform::from_xyz(m(g.x_mm), m(g.elevation_mm), m(g.z_mm))
                    .with_rotation(sim_yaw_quat(g.yaw_u16)),
                Visibility::Hidden,
            ))
            .with_children(|sq| {
                sq.spawn((
                    Mesh3d(shadow_disc.clone()),
                    MeshMaterial3d(shadow_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.013, 0.0).with_scale(Vec3::new(1.25, 1.0, 1.25)),
                ));
                let mut s_rig = sq.spawn((
                    Hm08NpcRig {
                        sim_idx: usize::MAX,
                        archetype: arch_u8,
                        mood: 3,
                        active_clip: 0,
                        clip_time: idx as f32 * 0.45,
                        seed_phase: 22.0 + idx as f32 * 1.3,
                    },
                    WorldAssetRoot(hm08_glb),
                    Transform::from_xyz(0.0, 0.0, 0.0)
                        .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::splat(1.02)),
                    Visibility::Inherited,
                ));
                if let Some(bk) = sq_bespoke {
                    s_rig.insert(BespokeBossRigUpgrade::new(bk));
                }
                sq.spawn((
                    WorldAssetRoot(wep_glb),
                    Transform::from_xyz(0.32, 1.04, 0.24)
                        .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.0, 0.0, -0.45))
                        .with_scale(Vec3::splat(1.12)),
                ));
                if has_shield {
                    sq.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(shield_mat.clone()),
                        Transform::from_xyz(-0.34, 1.05, 0.26)
                            .with_rotation(Quat::from_rotation_y(0.28))
                            .with_scale(Vec3::new(0.10, 0.92, 0.56)),
                    ));
                }
            });
    }

    for (idx, c) in sim.squads_lairs.cover.iter().enumerate() {
        let glb_h = match c.kind {
            jianghu_sim::LairCoverKind::DragonStonePillar => tex.glb_m81_song_dragon_pillar.clone(),
            jianghu_sim::LairCoverKind::IronWarBrazier => tex.glb_m81_iron_war_brazier.clone(),
        };
        let is_brazier = matches!(c.kind, jianghu_sim::LairCoverKind::IronWarBrazier);
        commands
            .spawn((
                LairCoverRoot { idx },
                Transform::from_xyz(m(c.x_mm), m(c.elevation_mm), m(c.z_mm)),
                Visibility::Hidden,
            ))
            .with_children(|cp| {
                cp.spawn((WorldAssetRoot(glb_h), Transform::IDENTITY));
                if is_brazier {
                    cp.spawn((
                        PointLight {
                            color: Color::srgb(1.0, 0.56, 0.16),
                            intensity: 5_200.0,
                            range: 9.0,
                            radius: 0.26,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(0.0, 1.65, 0.0),
                    ));
                }
            });
    }

    for boss in jianghu_sim::WuxiaLegendBossId::ALL {
        let (cx, cz, cy) = boss.arena_center_mm();
        commands
            .spawn((
                LairBannerRoot {
                    lair_idx: boss as u8,
                },
                Transform::from_xyz(m(cx), m(cy), m(cz - 6_600)),
                Visibility::Hidden,
            ))
            .with_children(|bn| {
                bn.spawn((
                    WorldAssetRoot(tex.glb_m81_lair_war_banner.clone()),
                    Transform::IDENTITY,
                ));
            });
    }

    commands.insert_resource(ActorMaterials {
        carried: carried_prop_pal,
        foodbox: Some(tex.glb_m39_lacquer_foodbox.clone()),
        hero_coat_mat: hero_robe,
        hero_cloak_mat: hero_mantle,
        hero_sash_mat: hero_sash,
        hero_trim_mat,
        outfit: None,
        lake_robe: None,
        feiyu: None,
        blade_glow,
        weapon_cube: cube,
        weapon_cyl: cyl,
        weapon_sphere: sphere,
        weapon_glbs,
        armor_glbs,
        tomb_boss_crest_glb: tex.glb_tomb_boss_crest.clone(),
        prop_celadon_mat,
        prop_lacquer_mat,
        prop_peach_mat,
        prop_gold_mat,
        prop_shadow_mat,
        steel_mat,
        brass_mat,
        boss_fire_edge,
        boss_jade_edge,

        telegraph_fill,
        telegraph_ring,
        telegraph_arrow,
        hit_flash,
        chilled,
        burning,
        knife_mesh,
        knife_trail_mesh,
        knife_mat,
        net_mesh,
        net_mat,
        liumai_wave_mesh,
        liumai_wave_mat,
        liumai_core_mat,
        active_projectiles: FxHashMap::default(),
        lod_counts: [sim.agents.tier0_count, 0, 0],
        npc_lod_tiers: vec![u8::MAX; sim.agents.tier0_count],
        rig_72j_scene: None,
        rig_72j_checked: false,
    });
}

/// Maps each of the 12 Pantheon `BossWeaponVisualKind` silhouettes onto its authentic HM08
/// fallback archetype, sculpted weapon GLB, heroic scale, and optional Wave-23/24 bespoke
/// Houdini 22 `27j` rig (`Xiongba`/`ShaolinAbbot`/`CrimsonLady`/`BanditRaider`/`Jiansheng`/`Dugu`).
fn outer_boss_visual_handles(
    visual: jianghu_sim::wuxia_boss_gauntlet::BossWeaponVisualKind,
    tex: &ProceduralTextures,
) -> (
    u8,
    Handle<WorldAsset>,
    Handle<WorldAsset>,
    f32,
    Option<BespokeRigKind>,
) {
    use jianghu_sim::wuxia_boss_gauntlet::BossWeaponVisualKind as W;
    match visual {
        W::Jian => (
            2,
            tex.glb_m38_hero_xingzhe.clone(),
            tex.glb_weapon_jian.clone(),
            1.14,
            Some(BespokeRigKind::Dugu),
        ),
        W::SanctumJianArray => (
            1,
            tex.glb_m38_scholar_su.clone(),
            tex.glb_weapon_jian.clone(),
            1.18,
            Some(BespokeRigKind::Jiansheng),
        ),
        W::Dadao => (
            3,
            tex.glb_m38_constable_zhan.clone(),
            tex.glb_weapon_dadao.clone(),
            1.18,
            Some(BespokeRigKind::BanditRaider),
        ),
        W::Qiang => (
            3,
            tex.glb_m38_constable_zhan.clone(),
            tex.glb_weapon_qiang.clone(),
            1.16,
            Some(BespokeRigKind::BanditRaider),
        ),
        W::Tieshan => (
            1,
            tex.glb_m38_scholar_su.clone(),
            tex.glb_weapon_tieshan.clone(),
            1.12,
            None,
        ),
        W::Shuangbi => (
            0,
            tex.glb_m38_heroine_linwan.clone(),
            tex.glb_weapon_shuangbi.clone(),
            1.10,
            Some(BespokeRigKind::CrimsonLady),
        ),
        W::Tiegon => (
            1,
            tex.glb_m38_scholar_su.clone(),
            tex.glb_weapon_tiegon.clone(),
            1.14,
            Some(BespokeRigKind::ShaolinAbbot),
        ),
        W::HeavyHammer => (
            4,
            tex.glb_m38_warlord_hu.clone(),
            tex.glb_weapon_dadao.clone(),
            1.22,
            Some(BespokeRigKind::Xiongba),
        ),
        W::UnarmedPalm => (
            4,
            tex.glb_m38_warlord_hu.clone(),
            tex.glb_weapon_tiegon.clone(),
            1.16,
            Some(BespokeRigKind::Xiongba),
        ),
        W::Longbow => (
            3,
            tex.glb_m38_constable_zhan.clone(),
            tex.glb_weapon_qiang.clone(),
            1.14,
            None,
        ),
        W::SoftWhip => (
            0,
            tex.glb_m38_heroine_linwan.clone(),
            tex.glb_weapon_tieshan.clone(),
            1.12,
            Some(BespokeRigKind::CrimsonLady),
        ),
        W::Guqin => (
            1,
            tex.glb_m38_scholar_su.clone(),
            tex.glb_weapon_jian.clone(),
            1.12,
            None,
        ),
    }
}

/// Wave-22 (`W22-5`): Crisp single `0.38s` (`360°`) aerial Qinggong tuck-twist strictly on
/// `air_jumps_used >= 2`, killing the legacy continuous `t * 12.6` helicopter spin while preserving
/// clean `PostUpdate` pose handoff for `W22-Q`.
#[inline]
#[must_use]
pub fn compute_qinggong_tuck_twist_rad(
    airborne: bool,
    air_jumps_used: u8,
    tuck_elapsed_s: f32,
) -> f32 {
    const TUCK_DURATION_S: f32 = 0.38;
    if !airborne || air_jumps_used < 2 || !(0.0..TUCK_DURATION_S).contains(&tuck_elapsed_s) {
        return 0.0;
    }
    let u = (tuck_elapsed_s / TUCK_DURATION_S).clamp(0.0, 1.0);
    let smooth = u * u * (3.0 - 2.0 * u);
    smooth * std::f32::consts::TAU
}

/// Permanently retires the legacy translucent yellow 14-sided `PlayerGuardBubble` debug dome
/// across live play and ALL showcases (`W16 R2-2 P0-1`), keeping `guard_ticks` physics,
/// martial guard stances, and parry refraction/sparks 100% readable without polygon clutter.
#[inline]
pub(crate) fn should_hide_player_guard_bubble(
    _director: Option<&crate::showcase::ShowcaseDirector>,
) -> bool {
    true
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct PlayerTelegraphContext<'w> {
    sim: Res<'w, crate::SimRes>,
    dt_step: Res<'w, crate::FrameSimDelta>,
    rig_ctrl: Res<'w, HeroRigController>,
    actor_res: Res<'w, ActorMaterials>,
    director: Option<Res<'w, crate::showcase::ShowcaseDirector>>,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_player_and_telegraph(
    ctx: PlayerTelegraphContext,
    mut smoother: ResMut<HeroMotionSmoother>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut player_q: Query<&mut Transform, With<PlayerRoot>>,
    mut torso_q: Query<&mut Transform, (With<PlayerTorso>, Without<PlayerRoot>)>,
    mut cloak_q: Query<(&PlayerCloak, &mut Transform), (Without<PlayerRoot>, Without<PlayerTorso>)>,
    mut wep_q: Query<
        &mut Transform,
        (
            With<PlayerWeaponPivot>,
            Without<PlayerRoot>,
            Without<PlayerTorso>,
            Without<PlayerCloak>,
        ),
    >,
    mut legs_q: Query<
        (&PlayerLeg, &mut Transform),
        (
            Without<PlayerRoot>,
            Without<PlayerTorso>,
            Without<PlayerCloak>,
            Without<PlayerWeaponPivot>,
        ),
    >,
    mut guard_q: Query<&mut Visibility, (With<PlayerGuardBubble>, Without<PlayerEmpowerOrb>)>,
    mut orbs_q: Query<
        (&PlayerEmpowerOrb, &mut Transform, &mut Visibility),
        (
            Without<PlayerRoot>,
            Without<PlayerTorso>,
            Without<PlayerCloak>,
            Without<PlayerWeaponPivot>,
            Without<PlayerLeg>,
            Without<PlayerGuardBubble>,
        ),
    >,
    mut tele_root_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<FocusTelegraphRoot>,
            Without<PlayerRoot>,
            Without<PlayerTorso>,
            Without<PlayerCloak>,
            Without<PlayerWeaponPivot>,
            Without<PlayerLeg>,
            Without<PlayerEmpowerOrb>,
            Without<PlayerGuardBubble>,
        ),
    >,
    mut tele_fill_q: Query<
        &mut Transform,
        (
            With<FocusTelegraphFill>,
            Without<FocusTelegraphRoot>,
            Without<PlayerRoot>,
            Without<PlayerTorso>,
            Without<PlayerCloak>,
            Without<PlayerWeaponPivot>,
            Without<PlayerLeg>,
            Without<PlayerEmpowerOrb>,
        ),
    >,
    mut tele_ring_q: Query<
        &mut Transform,
        (
            With<FocusTelegraphChargeRing>,
            Without<FocusTelegraphFill>,
            Without<FocusTelegraphRoot>,
            Without<PlayerRoot>,
            Without<PlayerTorso>,
            Without<PlayerCloak>,
            Without<PlayerWeaponPivot>,
            Without<PlayerLeg>,
            Without<PlayerEmpowerOrb>,
        ),
    >,
) {
    let sim = &ctx.sim.0;
    let dt_step = &ctx.dt_step;
    let rig_ctrl = &ctx.rig_ctrl;
    let actor_res = &ctx.actor_res;
    let t = sim.tick as f32 / 60.0;
    let p = &sim.player;
    let px = m(p.x_mm);
    let pz = m(p.z_mm);
    let phase = (f32::from(p.anim_phase) / 65_536.0) * std::f32::consts::TAU;
    let active_skill = sim.deck.active_skill();
    let charge = sim.deck.charge_ratio();
    let stage = sim.deck.charge_stage();

    let c = active_skill.color_rgb;
    let h = active_skill.hdr_rgb;
    let in_deflect_glint = p.guard_ticks > 0
        || matches!(
            p.combat_style_state.parry_phase,
            jianghu_sim::ParryPhase::ActiveDeflect | jianghu_sim::ParryPhase::ParryRecoil
        );
    let boost = (0.72 + charge * 0.78 + if stage >= 2 { 0.45 } else { 0.0 }).min(2.1);
    if let Some(mut bm) = mats.get_mut(&actor_res.blade_glow) {
        if in_deflect_glint {
            // Diegetic forged-steel parry glint directly along the weapon edge (`#1308` replacement
            // for flat white concentric ground parry-window indicator rings!).
            let glint = 1.15 + (t * 18.0).sin().abs() * 0.42;
            bm.base_color = Color::linear_rgba(1.62 * glint, 1.48 * glint, 1.12 * glint, 1.0);
        } else {
            bm.base_color = Color::linear_rgba(h[0] * boost, h[1] * boost, h[2] * boost, 1.0);
        }
    }
    if let Some(mut fm) = mats.get_mut(&actor_res.telegraph_fill) {
        let a = if sim.deck.charging {
            0.12 + charge * 0.14
        } else {
            0.0
        };
        fm.base_color = Color::linear_rgba(c[0] * 0.85, c[1] * 0.85, c[2] * 0.85, a);
    }
    if let Some(mut rm) = mats.get_mut(&actor_res.telegraph_ring) {
        let a = if sim.deck.charging && charge > 0.18 {
            (0.14 + charge * 0.14).min(0.26)
        } else {
            0.0
        };
        let rf = (0.38 + charge * 0.36).min(0.76);
        rm.base_color = Color::linear_rgba(
            (h[0] * rf).min(0.85),
            (h[1] * rf).min(0.85),
            (h[2] * rf).min(0.85),
            a,
        );
    }
    if let Some(mut am) = mats.get_mut(&actor_res.telegraph_arrow) {
        am.base_color = Color::srgba(c[0], c[1], c[2], 0.85);
        am.emissive = LinearRgba::new(h[0] * 0.75, h[1] * 0.75, h[2] * 0.75, 1.0);
    }

    if let Ok(mut ptf) = player_q.single_mut() {
        let dt = dt_step.seconds.clamp(0.0, 0.05);
        let horse = p
            .mounted_horse_idx
            .and_then(|i| sim.horse_mounts.get(usize::from(i)));
        let raw_yaw = sim_yaw_rad(horse.map_or(p.yaw_u16, |h| h.yaw_u16));
        let vel_mps = m(p.vel_x_mm).hypot(m(p.vel_z_mm));
        let mut travel = Vec2::ZERO;
        let speed_mps = match smoother.prev_pos_mm {
            None => {
                smoother.prev_pos_mm = Some((p.x_mm, p.z_mm));
                smoother.post_collision_speed_mps = vel_mps;
                vel_mps
            }
            Some((prev_x, prev_z)) if dt_step.seconds > 0.0 => {
                travel = Vec2::new(m(p.x_mm - prev_x), m(p.z_mm - prev_z));
                let disp_m = travel.x.hypot(travel.y);
                smoother.prev_pos_mm = Some((p.x_mm, p.z_mm));
                let raw_disp = disp_m / dt_step.seconds;
                let clean = if disp_m > 4.5 || raw_disp > 22.0 {
                    0.0
                } else {
                    raw_disp
                };
                smoother.post_collision_speed_mps = clean;
                clean
            }
            Some(_) => smoother.post_collision_speed_mps,
        };
        if !smoother.initialized {
            smoother.initialized = true;
            smoother.smoothed_yaw = raw_yaw;
            smoother.smoothed_speed_mps = speed_mps;
        }
        let yaw_alpha = 1.0 - (-13.5 * dt).exp();
        let yaw_err = wrap_angle_diff(raw_yaw, smoother.smoothed_yaw);
        // The combat facing already advances on a bounded turn. A second
        // low-pass here can leave the shoulders 35 degrees behind the blade.
        let fighting = sim.combat_physics_snapshot().hero().is_some_and(|d| {
            d.in_bind
                || p.action_ticks > 0
                || p.guard_ticks > 0
                || p.combo_timer > 0
                || sim.deck.charging
        });
        let on_foot = p.mounted_horse_idx.is_none();
        // The horse already has a turn limit. A second filter would
        // rotate the boots away from their stirrups on every bend.
        let yaw_delta = if horse.is_some() || (fighting && dt > 0. && on_foot) {
            yaw_err
        } else if on_foot
            && matches!(p.anim_state, ANIM_RUN | ANIM_WALK)
            && p.action_ticks == 0
            && p.guard_ticks == 0
            && p.combo_timer == 0
            && !sim.deck.charging
            && p.vel_y_mm.abs() <= 180
            && speed_mps > 3.5
            && let Some(stride) = smoother.running_turn(raw_yaw, travel, dt)
        {
            let weight = ((speed_mps - 3.5) / 1.5).min(1.);
            (1. - weight) * (yaw_err * yaw_alpha) + weight * stride
        } else {
            yaw_err * yaw_alpha
        };
        smoother.smoothed_yaw += yaw_delta;
        if dt > 0.0 {
            smoother.last_facing = Some(raw_yaw);
            smoother.yaw_rate = (yaw_delta / dt).clamp(-8.0, 8.0);
        }
        let spd_rate = if speed_mps < 0.02 { 28.0 } else { 11.0 };
        let spd_alpha = 1.0 - (-spd_rate * dt).exp();
        smoother.smoothed_speed_mps += (speed_mps - smoother.smoothed_speed_mps) * spd_alpha;
        if speed_mps < 0.02 && smoother.smoothed_speed_mps < 0.08 {
            smoother.smoothed_speed_mps = 0.0;
        }

        let interact_u = if p.interact_anim_ticks > 0 {
            let u = 1.0 - (f32::from(p.interact_anim_ticks) / 22.0).clamp(0.0, 1.0);
            (u * std::f32::consts::PI).sin()
        } else {
            0.0
        };
        let on_stair_slope = use_stair_gait(p.on_stairs);
        // M39 ROOT-CAUSE FIX: When the 27-joint foot-pinned HM08 skeleton is linked, ZERO rigid
        // pogo-stick vertical `bob` or `crouch` offset on `PlayerRoot`! Feet stay glued to the ground.
        let (bob, crouch, ground_pad) = if rig_ctrl.linked {
            (0.0, 0.0, 0.0)
        } else {
            let b = match p.anim_state {
                ANIM_RUN => phase.sin().abs() * if on_stair_slope { 0.16 } else { 0.12 },
                ANIM_WALK => phase.sin().abs() * if on_stair_slope { 0.09 } else { 0.06 },
                _ => (t * 2.6).sin() * 0.025,
            };
            let c = if sim.deck.charging {
                -0.10 * charge
            } else {
                -0.16 * interact_u
            };
            (b, c, if p.is_indoors { 0.06 } else { 0.03 })
        };
        let ult_lift = if p.ultimate_iframe_ticks > 0 {
            let u = 1.0 - (f32::from(p.ultimate_iframe_ticks) / 42.0).clamp(0.0, 1.0);
            (u * std::f32::consts::PI).sin() * ULTIMATE_LIFT_M
        } else {
            0.0
        };
        let base_y = resolve_player_render_base_y_m(sim);
        ptf.translation = Vec3::new(px, base_y + ground_pad + bob + crouch + ult_lift, pz);
        ptf.rotation = Quat::from_rotation_y(smoother.smoothed_yaw);
    }
    if let Ok(mut ttf) = torso_q.single_mut() {
        let pitch_lean = if p.anim_state == ANIM_DASH {
            -0.44
        } else if sim.deck.charging {
            -0.17 * charge
        } else if p.anim_state == ANIM_RUN {
            -0.14
        } else {
            0.0
        };
        let yaw_twist = if p.action_ticks > 0 && p.action_total > 0 {
            let prog = 1.0 - (f32::from(p.action_ticks) / f32::from(p.action_total));
            match p.last_delivery {
                DeliveryKind::Whirlwind => whirlwind_angle(sim),
                _ => -1.15 + prog * 2.55,
            }
        } else if sim.deck.charging {
            -0.55 - charge * 0.58
        } else {
            0.0
        };
        ttf.rotation = Quat::from_euler(EulerRot::YXZ, yaw_twist, 0.0, pitch_lean);
    }
    let moving = matches!(p.anim_state, ANIM_RUN | ANIM_DASH);
    for (cl, mut ctf) in &mut cloak_q {
        let s = cl.segment as f32;
        let freq = if moving { 9.5 } else { 3.6 };
        let wave = (t * freq - s * 1.05).sin();
        // W15-3: Gravity-weighted natural drape (never horizontal ironing-board hinging!).
        let base_tilt = match p.anim_state {
            ANIM_DASH => -0.30 - s * 0.07,
            ANIM_RUN => -0.22 - s * 0.06,
            _ => -0.10 - s * 0.04 - charge * 0.08,
        };
        let amp = if moving {
            0.07 + s * 0.03
        } else {
            0.03 + s * 0.02
        };
        let tilt = (base_tilt + wave * amp).clamp(-0.56, -0.04);
        ctf.translation.x = -0.20 - s * (0.06 + (-base_tilt) * 0.10) + wave * s * 0.016;
        ctf.translation.y = 1.12 - s * (0.29 - (-base_tilt) * 0.025);
        ctf.rotation = Quat::from_rotation_z(tilt);
    }
    if let Ok(mut wtf) = wep_q.single_mut() {
        wtf.rotation = if p.ultimate_iframe_ticks > 0 {
            Quat::from_euler(EulerRot::YXZ, 0.25, 0.0, 1.28)
        } else if p.action_ticks > 0 && p.action_total > 0 {
            let prog = 1.0 - (f32::from(p.action_ticks) / f32::from(p.action_total));
            Quat::from_rotation_y(-1.2 + prog * 2.8)
        } else if sim.deck.charging {
            Quat::from_rotation_y(-1.05 - charge * 0.52)
        } else if p.anim_state == ANIM_GUARD {
            Quat::from_euler(EulerRot::YXZ, 0.85, 0.0, 0.55)
        } else {
            Quat::from_rotation_y((t * 2.4).sin() * 0.08)
        };
    }
    for (leg, mut ltf) in &mut legs_q {
        ltf.translation.x = if matches!(p.anim_state, ANIM_RUN | ANIM_WALK) {
            phase.sin() * leg.side * 0.24
        } else {
            0.0
        };
    }
    if let Ok(mut gvis) = guard_q.single_mut() {
        *gvis = if p.guard_ticks > 0 && !should_hide_player_guard_bubble(ctx.director.as_deref()) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (orb, mut otf, mut ovis) in &mut orbs_q {
        if sim.deck.empowered {
            *ovis = Visibility::Visible;
            let a = t * 5.2 + orb.index as f32 * (std::f32::consts::TAU / 3.0);
            otf.translation = Vec3::new(
                a.cos() * 0.88,
                1.32 + (a * 2.0).sin() * 0.14,
                a.sin() * 0.88,
            );
        } else {
            *ovis = Visibility::Hidden;
        }
    }
    if let Ok((mut tr, mut tvis)) = tele_root_q.single_mut() {
        let base_y = resolve_player_render_base_y_m(sim);
        tr.translation = Vec3::new(px, base_y + if p.is_indoors { 0.12 } else { 0.09 }, pz);
        tr.rotation = sim_yaw_quat(p.yaw_u16);
        // Wave-22 (`#1308`): Retire flat white concentric ground parry/combo indicator rings under
        // hero feet (`guard_ticks`, `action_ticks`, `combo_timer`)! Keep ground focus aim telegraph
        // strictly for intentional sustained skill charges (`charging && charge > 0.18`).
        let show_charge_telegraph = sim.deck.charging && charge > 0.18;
        *tvis = if p.active_activity == jianghu_core::ActivityKind::None && show_charge_telegraph {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    let rad_scale = m(active_skill.range_mm).min(6.4)
        * (0.62 + charge * 0.46 + if sim.deck.empowered { 0.20 } else { 0.0 });
    if let Ok(mut tf) = tele_fill_q.single_mut() {
        let s = if active_skill.arc_half_u16 > 24_000 {
            rad_scale * 0.72
        } else {
            rad_scale
        };
        tf.scale = Vec3::new(
            s,
            1.0,
            s * if active_skill.arc_half_u16 > 24_000 {
                1.0
            } else {
                0.92
            },
        );
    }
    if let Ok(mut rr) = tele_ring_q.single_mut() {
        let pulse = if stage >= 2 {
            1.0 + (t * 22.0).sin() * 0.07
        } else {
            1.0
        };
        rr.scale = Vec3::splat(if sim.deck.charging {
            (0.85 + charge * 1.15) * pulse
        } else if sim.deck.empowered {
            1.14 + (t * 7.5).sin() * 0.06
        } else {
            0.84
        });
        rr.rotation = Quat::from_rotation_y(t * if sim.deck.charging { 4.8 } else { 1.8 });
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn sync_hero_uniform_and_aura(
    sim_res: Res<crate::SimRes>,
    rig_ctrl: Res<HeroRigController>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut actor_res: ResMut<ActorMaterials>,
    mut def_coat_q: Query<
        &mut Visibility,
        (
            With<PlayerDefaultCoat>,
            Without<PlayerUniformCoatMesh>,
            Without<PlayerUniformPauldron>,
            Without<PlayerDefaultDouli>,
            Without<PlayerCrestCrown>,
            Without<PlayerSuperArmorHalo>,
        ),
    >,
    mut alt_coat_q: Query<
        &mut Visibility,
        (
            With<PlayerUniformCoatMesh>,
            Without<PlayerDefaultCoat>,
            Without<PlayerUniformPauldron>,
            Without<PlayerDefaultDouli>,
            Without<PlayerCrestCrown>,
            Without<PlayerSuperArmorHalo>,
        ),
    >,
    mut pauldron_q: Query<
        &mut Visibility,
        (
            With<PlayerUniformPauldron>,
            Without<PlayerDefaultCoat>,
            Without<PlayerUniformCoatMesh>,
            Without<PlayerDefaultDouli>,
            Without<PlayerCrestCrown>,
            Without<PlayerSuperArmorHalo>,
        ),
    >,
    mut douli_q: Query<
        &mut Visibility,
        (
            With<PlayerDefaultDouli>,
            Without<PlayerDefaultCoat>,
            Without<PlayerUniformCoatMesh>,
            Without<PlayerUniformPauldron>,
            Without<PlayerCrestCrown>,
            Without<PlayerSuperArmorHalo>,
        ),
    >,
    mut crown_q: Query<
        &mut Visibility,
        (
            With<PlayerCrestCrown>,
            Without<PlayerDefaultCoat>,
            Without<PlayerUniformCoatMesh>,
            Without<PlayerUniformPauldron>,
            Without<PlayerDefaultDouli>,
            Without<PlayerSuperArmorHalo>,
        ),
    >,
    mut armor_q: Query<(&mut Transform, &mut Visibility), With<PlayerSuperArmorHalo>>,
) {
    let sim = &sim_res.0;
    let u = sim.hero_build.uniform;
    let hero_attire = crate::chargen_v2::resolve_seasonal_attire_mode(
        sim.player_needs.has_winter_cloak,
        sim.player_needs.has_summer_gauze,
        sim.life_sim.weather,
        jianghu_sim::LiveActivityGoal::Commuting,
    );
    let outfit = wardrobe::Outfit {
        uniform: u,
        season: hero_attire,
        region: sim.active_region,
    };
    if actor_res.outfit != Some(outfit) {
        actor_res.outfit = Some(outfit);
        let (coat, cloak, sash, trim, rough) =
            compute_hero_seasonal_palette(u, hero_attire, sim.active_region as u8);
        let is_feiyu = u == jianghu_core::HeroUniformId::SixDoorsFeiyu;
        let coat_uv = if is_feiyu {
            bevy::math::Affine2::from_scale(Vec2::splat(3.5))
        } else {
            bevy::math::Affine2::IDENTITY
        };
        let accent_uv = if is_feiyu {
            bevy::math::Affine2::from_scale(Vec2::splat(3.0))
        } else {
            bevy::math::Affine2::IDENTITY
        };
        if let Some(mut m) = mats.get_mut(&actor_res.hero_coat_mat) {
            m.base_color = Color::srgb(coat[0], coat[1], coat[2]);
            m.perceptual_roughness = rough;
            m.uv_transform = coat_uv;
        }
        if let Some(mut m) = mats.get_mut(&actor_res.hero_cloak_mat) {
            m.base_color = Color::srgb(cloak[0], cloak[1], cloak[2]);
            m.perceptual_roughness = if is_feiyu {
                0.72
            } else {
                (rough * 0.94).clamp(0.24, 0.94)
            };
            m.uv_transform = accent_uv;
        }
        if let Some(mut m) = mats.get_mut(&actor_res.hero_sash_mat) {
            m.base_color = Color::srgb(sash[0], sash[1], sash[2]);
            m.perceptual_roughness = if is_feiyu { 0.70 } else { 0.60 };
            m.uv_transform = accent_uv;
        }
        if let Some(mut m) = mats.get_mut(&actor_res.hero_trim_mat) {
            m.base_color = Color::srgb(trim[0], trim[1], trim[2]);
        }
    }
    let is_default = u == jianghu_core::HeroUniformId::XingzheCloth;
    for mut v in &mut def_coat_q {
        *v = if is_default && !rig_ctrl.linked {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for mut v in &mut alt_coat_q {
        *v = if !is_default && !rig_ctrl.linked {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for mut v in &mut pauldron_q {
        *v = if u.shows_pauldrons() && !rig_ctrl.linked {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    let sleeping = sim.player.active_activity == jianghu_core::ActivityKind::Sleep;
    let mounted = sim.player.mounted_horse_idx.is_some();
    for mut v in &mut douli_q {
        // M38: Hide legacy un-parented douli once 27-joint HM08 Song hero (with sculpted topknot & jade hairpin) links!
        *v = if rig_ctrl.linked || sleeping || mounted || u.uses_crest_crown() {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
    // Replaced rigid un-parented `PlayerCrestCrown` with bone-socketed `hero_jade_crown_coiffure.glb`
    for mut v in &mut crown_q {
        *v = Visibility::Hidden;
    }
    let t = sim.tick as f32 / 60.0;
    for (mut tf, mut vis) in &mut armor_q {
        if sim.player.super_armor_ticks > 0 {
            *vis = Visibility::Visible;
            let pulse = 1.0 + (t * 14.0).sin() * 0.08;
            tf.scale = Vec3::splat(pulse);
            tf.rotation = Quat::from_rotation_y(t * 4.5);
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

/// Bind the fitted player's animation graph, hide the rigid fallback body
/// and attach the sword and its live ribbon markers to the right forearm.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_hero_skinned_animation(
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    dt_step: Res<crate::FrameSimDelta>,
    actor_res: Res<ActorMaterials>,
    mut rig_ctrl: ResMut<HeroRigController>,
    mut smoother: ResMut<HeroMotionSmoother>,
    mut graphs: Option<ResMut<Assets<AnimationGraph>>>,
    (children_q, name_q, target_id_q): (Query<&Children>, Query<&Name>, Query<&AnimationTargetId>),
    sock_q: Query<(
        Has<WeaponSocketBound>,
        Has<OffhandSocketBound>,
        Has<ArmorSocketBound>,
        Has<HeroBoneJoint>,
    )>,
    bone_tf_q: Query<&Transform, Without<PlayerSkinnedRig>>,
    mut rig_root_q: Query<(Entity, &mut Transform), With<PlayerSkinnedRig>>,
    mut anim_q: Query<(
        Entity,
        &mut AnimationPlayer,
        Option<&mut AnimationTransitions>,
    )>,
    unbound: Query<
        (),
        (
            With<MeshMaterial3d<StandardMaterial>>,
            Without<HeroRigMatBound>,
        ),
    >,
    mut legacy_vis_q: Query<
        &mut Visibility,
        Or<(
            With<PlayerLeg>,
            With<PlayerCloak>,
            With<PlayerDefaultCoat>,
            With<PlayerUniformCoatMesh>,
            With<PlayerStaticHead>,
            With<PlayerWeaponPivot>,
        )>,
    >,
    mut qinggong_tuck: Local<(u8, f32)>,
) {
    let Ok((rig_root, mut rig_tf)) = rig_root_q.single_mut() else {
        return;
    };
    let p = &sim_res.0.player;
    let t = sim_res.0.tick as f32 / 60.0;
    let interact_bow = if p.interact_anim_ticks > 0 {
        let u = 1.0 - (f32::from(p.interact_anim_ticks) / 22.0).clamp(0.0, 1.0);
        (u * std::f32::consts::PI).sin() * 0.28
    } else {
        0.0
    };
    let on_stair_slope = use_stair_gait(p.on_stairs);
    let airborne = p.vel_y_mm.abs() > 180;
    if !airborne || p.air_jumps_used < 2 {
        *qinggong_tuck = (p.air_jumps_used, 1.0);
    } else {
        if p.air_jumps_used != qinggong_tuck.0 {
            *qinggong_tuck = (p.air_jumps_used, 0.0);
        } else {
            qinggong_tuck.1 = (qinggong_tuck.1 + dt_step.seconds.clamp(0.0, 0.05)).min(1.0);
        }
    }
    let extra_spin =
        if p.action_ticks > 0 && p.action_total > 0 && p.last_delivery == DeliveryKind::Whirlwind {
            whirlwind_angle(&sim_res.0)
        } else {
            compute_qinggong_tuck_twist_rad(airborne, p.air_jumps_used, qinggong_tuck.1)
        };
    let target_pitch = if p.guard_ticks > 0 {
        -0.06
    } else if airborne {
        if p.vel_y_mm > 0 { -0.16 } else { 0.18 }
    } else if p.on_rooftop {
        0.09
    } else if on_stair_slope {
        0.07
    } else if smoother.smoothed_speed_mps > 2.6 {
        0.055
    } else {
        interact_bow * 0.35
    };
    // Subtle natural inertial turn banking (body leans gently into curved turns, never rigid-rocking!)
    let target_bank = if airborne {
        (t * 6.5).sin() * 0.08
    } else if p.guard_ticks > 0 {
        -0.06
    } else {
        (-smoother.yaw_rate * 0.032 * (smoother.smoothed_speed_mps / 2.2).clamp(0.0, 1.0))
            .clamp(-0.11, 0.11)
    };
    let lean_alpha = 1.0 - (-9.5 * dt_step.seconds.clamp(0.0, 0.05)).exp();
    smoother.smoothed_pitch += (target_pitch - smoother.smoothed_pitch) * lean_alpha;
    smoother.smoothed_bank += (target_bank - smoother.smoothed_bank) * lean_alpha;
    let forward_pitch = smoother.smoothed_pitch;
    let bank_roll = smoother.smoothed_bank;
    let activity = p.active_activity;
    let sleeping = activity == ActivityKind::Sleep;
    let relaxing = activity == ActivityKind::Relax;
    let mounted = p.mounted_horse_idx.is_some();
    if let Some(h) = p
        .mounted_horse_idx
        .and_then(|i| sim_res.0.horse_mounts.get(usize::from(i)))
    {
        *rig_tf = courser::seat(&sim_res.0, h);
    } else {
        let y = if sleeping {
            0.26
        } else if relaxing {
            -0.36
        } else {
            0.
        };
        rig_tf.translation = Vec3::Y * y;
        rig_tf.rotation = if sleeping {
            Quat::from_euler(EulerRot::YXZ, std::f32::consts::FRAC_PI_2, -1.46, 0.16)
        } else if airborne {
            Quat::from_euler(
                EulerRot::YXZ,
                std::f32::consts::FRAC_PI_2 + extra_spin,
                forward_pitch,
                bank_roll,
            )
        } else {
            // W15-3: Remove legacy root double-tilt on ground! Slope/speed lean & centripetal
            // banking live anatomically on skeletal pelvis/spine/chest inside `loco_sota`,
            // keeping boots planted flush on flagstones and sloped bridges.
            Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 + extra_spin)
        };
        rig_tf.scale = Vec3::ONE;
    }

    // Velocity-hysteresis locomotion tier driven strictly by post-collision displacement speed
    // (`MOT-01`: `0.0` stride advance when blocked against walls; standing starts in Lin'an retain
    // first-step responsiveness only when actually advancing).
    let v_mps = if smoother.post_collision_speed_mps < 0.02 {
        0.0
    } else if jianghu_world::linan::SITE.contains(p.x_mm, p.z_mm) {
        smoother
            .smoothed_speed_mps
            .max(smoother.post_collision_speed_mps)
    } else {
        smoother.smoothed_speed_mps
    };
    smoother.loco_tier = if mounted || v_mps < 0.02 {
        0
    } else {
        match smoother.loco_tier {
            0 => {
                if v_mps > 2.95 {
                    2
                } else if v_mps > 0.34 {
                    1
                } else {
                    0
                }
            }
            1 => {
                if v_mps > 2.95 {
                    2
                } else if v_mps < 0.16 {
                    0
                } else {
                    1
                }
            }
            _ => {
                if v_mps < 0.16 {
                    0
                } else if v_mps < 2.35 {
                    1
                } else {
                    2
                }
            }
        }
    };
    let (target_clip, speed, blend_s, looping) = select_hero_rig_clip(
        mounted,
        p.ultimate_iframe_ticks,
        p.interact_anim_ticks,
        activity,
        p.action_ticks,
        on_stair_slope,
        airborne,
        p.dash_ticks,
        smoother.loco_tier,
        v_mps,
    );
    let clip_changed = rig_ctrl.active_clip != target_clip;
    if clip_changed {
        rig_ctrl.active_clip = target_clip;
        rig_ctrl.clip_time = 0.0;
    } else {
        rig_ctrl.clip_time += dt_step.seconds * speed;
    }

    let mut stack = vec![rig_root];
    let mut found_player = false;
    let mut registered_mask_count = 0usize;
    let hero_snap = sim_res.0.combat_physics_snapshot().hero().copied();
    let simultaneous_strafe_combat = !mounted
        && v_mps > 0.35
        && (p.guard_ticks > 0 || sim_res.0.deck.charging || p.action_ticks > 0);
    while let Some(ent) = stack.pop() {
        if let Ok(name) = name_q.get(ent) {
            let bname = name.as_str();
            if !rig_ctrl.mask_targets_registered
                && let Some(group) = hm08_bone_mask_group(bname)
                && let Ok(&tid) = target_id_q.get(ent)
                && let Some(ref mut gs) = graphs
                && let Some(mut g) = gs.get_mut(&rig_ctrl.graph)
            {
                g.add_target_to_mask_group(tid, group);
                registered_mask_count += 1;
            }
            let (has_wep, has_off, has_armor, has_joint) =
                sock_q.get(ent).unwrap_or((false, false, false, false));
            // Keep the skin's actual bind rotation, including the angled foot pivots.
            if !has_joint
                && let Some(static_name) = map_hero_bone_joint_name(bname)
                && let Ok(btf) = bone_tf_q.get(ent)
            {
                commands.entity(ent).insert(HeroBoneJoint::new(
                    static_name,
                    btf.translation,
                    btf.rotation,
                ));
            }
            // M33/M1: Socket Fab-grade layered Northern Song armor & jade coiffure modules onto real HM08 bones!
            if !has_armor && let Some(slot) = map_hero_armor_slot(bname) {
                commands
                    .entity(ent)
                    .insert(ArmorSocketBound)
                    .with_children(|bn| {
                        bn.spawn((
                            HeroArmorModule { slot: slot as u8 },
                            WorldAssetRoot(actor_res.armor_glbs[slot].clone()),
                            Transform::IDENTITY,
                            Visibility::Hidden,
                        ));
                    });
            }
            // M38: Socket sculpted martial weapons & activity props directly onto HM08 `R_Hand` / `L_Hand`!
            if (bname == "R_Hand" || bname == "forearm_r") && !has_wep {
                let hand_pos = if bname == "R_Hand" {
                    Vec3::new(0.032, 0.088, 0.042)
                } else {
                    Vec3::new(0.032, 0.30, 0.035)
                };
                if bname == "R_Hand" {
                    commands.entity(ent).insert(grip::Hand::default());
                }
                commands
                    .entity(ent)
                    .insert(WeaponSocketBound)
                    .with_children(|hand| {
                        // Keep the imported grip and the fitted grip in the
                        // same hand frame when an async model arrives.
                        // W16-5 (`#905 B5`): Calibrate legacy per-weapon scale so `Dadao` &
                        // `Shuangbi` match anatomical Northern Song proportions cleanly.
                        let base_socket = Transform::from_translation(hand_pos)
                            .with_rotation(Quat::from_euler(EulerRot::XYZ, 1.22, 0.12, -0.18));
                        for wc in WeaponClass::ALL {
                            let wc_scale = match wc {
                                WeaponClass::Dadao => 0.86,
                                WeaponClass::Qiang => 0.96,
                                WeaponClass::Tiegon => 0.94,
                                WeaponClass::Shuangbi => 0.92,
                                WeaponClass::Jian | WeaponClass::Tieshan => 1.00,
                            };
                            hand.spawn((
                                HeroWeaponVisual::new(wc, false).on_hand(bname == "R_Hand"),
                                WorldAssetRoot(actor_res.weapon_glbs[wc as usize].clone()),
                                base_socket.with_scale(Vec3::splat(wc_scale)),
                                if wc == WeaponClass::Jian {
                                    Visibility::Visible
                                } else {
                                    Visibility::Hidden
                                },
                            ));
                        }
                        // 2. Sculpted Right-Hand Activity Props (Chopsticks, Wine Gourd, Coin String, Fruit, Shadow Purse)
                        // kind 2: Bamboo Chopsticks (`Eat`)
                        hand.spawn((
                            HeroActivityProp { kind: 2 },
                            Mesh3d(actor_res.weapon_cyl.clone()),
                            MeshMaterial3d(actor_res.brass_mat.clone()),
                            Transform::from_xyz(0.02, 0.34, 0.08)
                                .with_rotation(Quat::from_rotation_x(0.85))
                                .with_scale(Vec3::new(0.018, 0.34, 0.018)),
                            Visibility::Hidden,
                        ));
                        // kind 3: Crimson Lacquer Wine Gourd (`Drink`)
                        hand.spawn((
                            HeroActivityProp { kind: 3 },
                            Transform::from_xyz(0.0, 0.30, 0.06),
                            Visibility::Hidden,
                        ))
                        .with_children(|gd| {
                            gd.spawn((
                                Mesh3d(actor_res.weapon_sphere.clone()),
                                MeshMaterial3d(actor_res.prop_lacquer_mat.clone()),
                                Transform::from_xyz(0.0, -0.04, 0.0).with_scale(Vec3::splat(0.11)),
                            ));
                            gd.spawn((
                                Mesh3d(actor_res.weapon_sphere.clone()),
                                MeshMaterial3d(actor_res.prop_lacquer_mat.clone()),
                                Transform::from_xyz(0.0, 0.11, 0.0).with_scale(Vec3::splat(0.075)),
                            ));
                            gd.spawn((
                                Mesh3d(actor_res.weapon_cyl.clone()),
                                MeshMaterial3d(actor_res.prop_gold_mat.clone()),
                                Transform::from_xyz(0.0, 0.04, 0.0)
                                    .with_scale(Vec3::new(0.06, 0.03, 0.06)),
                            ));
                        });
                        // kind 4: Golden Copper Coin String (`Purchased`)
                        hand.spawn((
                            HeroActivityProp { kind: 4 },
                            Mesh3d(actor_res.weapon_cyl.clone()),
                            MeshMaterial3d(actor_res.prop_gold_mat.clone()),
                            Transform::from_xyz(0.0, 0.30, 0.06)
                                .with_scale(Vec3::new(0.08, 0.14, 0.08)),
                            Visibility::Hidden,
                        ));
                        // kind 5: Ripe Blushing Peach (`PickFruit`)
                        hand.spawn((
                            HeroActivityProp { kind: 5 },
                            Mesh3d(actor_res.weapon_sphere.clone()),
                            MeshMaterial3d(actor_res.prop_peach_mat.clone()),
                            Transform::from_xyz(0.0, 0.32, 0.05).with_scale(Vec3::splat(0.095)),
                            Visibility::Hidden,
                        ));
                        // kind 7: Shadow Stolen Purse (`Steal`)
                        hand.spawn((
                            HeroActivityProp { kind: 7 },
                            Mesh3d(actor_res.weapon_sphere.clone()),
                            MeshMaterial3d(actor_res.prop_shadow_mat.clone()),
                            Transform::from_xyz(0.0, 0.30, 0.04)
                                .with_scale(Vec3::new(0.09, 0.12, 0.09)),
                            Visibility::Hidden,
                        ));
                    });
            }
            if (bname == "L_Hand" || bname == "forearm_l") && !has_off {
                let offhand_pos = if bname == "L_Hand" {
                    Vec3::new(-0.032, 0.088, 0.042)
                } else {
                    Vec3::new(0.0, 0.28, 0.0)
                };
                let offhand_rot = if bname == "L_Hand" {
                    Quat::from_euler(EulerRot::XYZ, 1.22, -0.12, 0.18)
                } else {
                    Quat::from_euler(EulerRot::XYZ, 0.72, 0.0, 0.12)
                };
                commands
                    .entity(ent)
                    .insert(OffhandSocketBound)
                    .with_children(|hand_l| {
                        // Off-hand Twin Assassin Dagger (`WeaponClass::Shuangbi`, mirrored palm grip!)
                        hand_l.spawn((
                            HeroWeaponVisual::new(WeaponClass::Shuangbi, true)
                                .on_hand(bname == "L_Hand"),
                            WorldAssetRoot(
                                actor_res.weapon_glbs[WeaponClass::Shuangbi as usize].clone(),
                            ),
                            Transform::from_translation(offhand_pos)
                                .with_rotation(offhand_rot)
                                .with_scale(Vec3::splat(0.92)),
                            Visibility::Hidden,
                        ));
                        // kind 1: Celadon Song Rice Bowl (`Eat`)
                        hand_l.spawn((
                            HeroActivityProp { kind: 1 },
                            Mesh3d(actor_res.weapon_sphere.clone()),
                            MeshMaterial3d(actor_res.prop_celadon_mat.clone()),
                            Transform::from_xyz(0.0, 0.30, 0.06)
                                .with_scale(Vec3::new(0.13, 0.085, 0.13)),
                            Visibility::Hidden,
                        ));
                        // kind 6: Second Plucked Peach/Mandarin (`PickFruit`)
                        hand_l.spawn((
                            HeroActivityProp { kind: 6 },
                            Mesh3d(actor_res.weapon_sphere.clone()),
                            MeshMaterial3d(actor_res.prop_peach_mat.clone()),
                            Transform::from_xyz(0.0, 0.32, 0.05).with_scale(Vec3::splat(0.09)),
                            Visibility::Hidden,
                        ));
                    });
            }
        }
        // Keep the style pass scoped to the player. Clothing changes
        // use the fitted material system independently of animation.
        if sim_res.0.hero_build.uniform != jianghu_core::HeroUniformId::SixDoorsFeiyu
            && unbound.contains(ent)
        {
            commands.entity(ent).insert(HeroRigMatBound);
        }
        if let Ok((pe, mut player, maybe_tr)) = anim_q.get_mut(ent) {
            found_player = true;
            let node = rig_ctrl.nodes[target_clip];
            match maybe_tr {
                None => {
                    let mut tr = AnimationTransitions::new();
                    let active = tr.play(&mut player, node, std::time::Duration::ZERO);
                    if looping {
                        active.repeat();
                    }
                    active.set_speed(speed);
                    active.seek_to(rig_ctrl.clip_time);
                    commands.entity(pe).insert((
                        AnimationGraphHandle(rig_ctrl.graph.clone()),
                        tr,
                        Hm08Gait::new(&rig_ctrl.nodes),
                        footing::LakeFeet::hero(rig_root),
                    ));
                }
                Some(mut tr) => {
                    if clip_changed
                        || tr.get_main_animation() != Some(node)
                        || !player.is_playing_animation(node)
                    {
                        let seek = Hm08Gait::new(&rig_ctrl.nodes).match_step(&player, &tr, node);
                        let active = tr.play(
                            &mut player,
                            node,
                            std::time::Duration::from_secs_f32(blend_s),
                        );
                        if looping {
                            active.repeat();
                        }
                        if let Some(t) = seek {
                            active.set_seek_time(t);
                            rig_ctrl.clip_time = t;
                        }
                        active.set_speed(speed);
                    } else if let Some(active) = player.animation_mut(node) {
                        active.resume();
                        active.set_speed(speed);
                    }
                }
            }
            // Wave `U3` Native `AnimationMask (u64)` upper-body combat split + phase-matched seek!
            let upper_node = rig_ctrl.upper_combat_node;
            if simultaneous_strafe_combat {
                if !player.is_playing_animation(upper_node) {
                    player.play(upper_node).repeat();
                }
                if let Some(upper_anim) = player.animation_mut(upper_node) {
                    upper_anim.set_weight(1.0);
                    if let Some(hs) = hero_snap {
                        let (seek_s, _) = dead_blend::compute_phase_matched_seek_s(
                            hs.swing_entry_tick_skip,
                            hs.swing_base_windup_ticks,
                            hs.attack_phase_bps,
                        );
                        upper_anim.set_seek_time(seek_s);
                    }
                }
            } else if let Some(upper_anim) = player.animation_mut(upper_node) {
                upper_anim.set_weight(0.0);
            }
        }
        if let Ok(kids) = children_q.get(ent) {
            stack.extend(kids.iter());
        }
    }

    if registered_mask_count >= 12 {
        rig_ctrl.mask_targets_registered = true;
    }

    if found_player && !rig_ctrl.linked {
        rig_ctrl.linked = true;
        for mut v in &mut legacy_vis_q {
            *v = Visibility::Hidden;
        }
    }
}

/// The three-act edition carries its own physical brocade and leather.
pub(crate) struct FeiyuPbrMaterials {
    thread: Handle<StandardMaterial>,
    robe: Handle<StandardMaterial>,
    lapel: Handle<StandardMaterial>,
    trousers: Handle<StandardMaterial>,
    boots: Handle<StandardMaterial>,
}

/// Prepare the fitted finishes once. The wardrobe owns dye selection
/// and restoration, independently of the weapon sockets.
fn prepare_fitted_finishes(
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    actor: Option<ResMut<ActorMaterials>>,
    mut std_mats: Option<ResMut<Assets<StandardMaterial>>>,
    pbr: Option<Res<crate::textures::ProceduralTextures>>,
    bound: Query<Entity, With<HeroRigMatBound>>,
    server: Option<Res<AssetServer>>,
) {
    let uniform = sim_res.0.hero_build.uniform;
    if uniform == jianghu_core::HeroUniformId::XingzheCloth {
        if let (Some(mut actor), Some(assets), Some(server)) =
            (actor, std_mats.as_deref_mut(), server.as_deref())
            && actor.lake_robe.is_none()
        {
            actor.lake_robe = Some(assets.add(wardrobe::lake_robe(server, pbr.as_deref())));
        }
        return;
    }
    if uniform != jianghu_core::HeroUniformId::SixDoorsFeiyu {
        return;
    }
    for entity in &bound {
        commands.entity(entity).remove::<HeroRigMatBound>();
    }
    if let Some(mut actor) = actor
        && actor.feiyu.is_none()
        && let Some(mat_assets) = std_mats.as_deref_mut()
    {
        let brocade_diff = pbr.as_deref().map(|t| t.char_song_brocade.diffuse.clone());
        let brocade_norm = pbr.as_deref().map(|t| t.char_song_brocade.normal.clone());
        let brocade_arm = pbr.as_deref().map(|t| t.char_song_brocade.arm.clone());
        let leather_diff = pbr.as_deref().map(|t| t.char_worn_leather.diffuse.clone());
        let leather_norm = pbr.as_deref().map(|t| t.char_worn_leather.normal.clone());
        let leather_arm = pbr.as_deref().map(|t| t.char_worn_leather.arm.clone());

        // The weave still tiles on UV0. The second set follows each
        // arm and both points of the skirt across all fitted poses.
        let robe = mat_assets.add(wardrobe::court_robe(server.as_deref(), pbr.as_deref()));
        let lapel = mat_assets.add(StandardMaterial {
            // Burnished Imperial Gold brocade collar lapel & cuffs framing the satin crimson robe.
            base_color: Color::srgb(0.86, 0.64, 0.30),
            emissive: LinearRgba::BLACK,
            base_color_texture: brocade_diff.clone(),
            normal_map_texture: brocade_norm.clone(),
            metallic_roughness_texture: brocade_arm.clone(),
            occlusion_texture: brocade_arm.clone(),
            perceptual_roughness: 0.38,
            metallic: 0.22,
            reflectance: 0.48,
            uv_transform: bevy::math::Affine2::from_scale(Vec2::splat(4.0)),
            ..default()
        });
        let trousers = mat_assets.add(StandardMaterial {
            // Deep Obsidian-Ink crisp matte woven trousers, martial xingteng leg-wraps & inner collar.
            base_color: Color::srgb(0.08, 0.10, 0.16),
            emissive: LinearRgba::BLACK,
            base_color_texture: brocade_diff,
            normal_map_texture: brocade_norm,
            occlusion_texture: brocade_arm,
            perceptual_roughness: 0.86,
            metallic: 0.0,
            reflectance: 0.16,
            uv_transform: bevy::math::Affine2::from_scale(Vec2::splat(3.5)),
            ..default()
        });
        let boots = mat_assets.add(StandardMaterial {
            base_color: Color::srgb(0.09, 0.07, 0.06),
            emissive: LinearRgba::BLACK,
            base_color_texture: leather_diff,
            normal_map_texture: leather_norm,
            metallic_roughness_texture: leather_arm.clone(),
            occlusion_texture: leather_arm,
            perceptual_roughness: 0.48,
            metallic: 0.02,
            reflectance: 0.38,
            ..default()
        });
        actor.feiyu = Some(FeiyuPbrMaterials {
            thread: mat_assets.add(wardrobe::stitches(server.as_deref(), pbr.as_deref())),
            robe,
            lapel,
            trousers,
            boots,
        });
    }
}

/// One-shot marker placed after `calibrate_hm08_character_pbr_quality` refines a skinned
/// character primitive's PBR material in-place (zero per-frame overhead, zero new untextured mats).
#[derive(Component)]
struct CharPbrCalibrated;

/// Wave-17 (`W17-3`): Pure in-place PBR quality calibration for HM08 character surfaces
/// (warm Northern Song skin specular balance, wet cornea catchlights, dark-silk hair sheen)
/// strictly preserving dielectric `metallic == 0.0` and textured ORM roughness maps.
pub(crate) fn apply_hm08_surface_pbr_calibration(
    node_name: &str,
    mat: &mut StandardMaterial,
) -> bool {
    let Some((_, part)) = node_name.rsplit_once("_27j_") else {
        return false;
    };
    match part {
        "BodyMesh" => {
            mat.reflectance = 0.34;
            mat.metallic = 0.0;
            if mat.metallic_roughness_texture.is_none() {
                mat.perceptual_roughness = mat.perceptual_roughness.clamp(0.58, 0.66);
            } else {
                // Wave-18 (`W18-3`, `#1045 §6`): Preserve ORM median `0.635` natural matte-soft
                // skin by keeping multiplier at `1.0` with restrained `reflectance = 0.34`
                // (eliminating waxy plastic sun glare on face/cheeks).
                mat.perceptual_roughness = 1.0;
            }
            true
        }
        "Eyes" | "Cornea" => {
            // Wave-18 (`W18-3`, `#1045 §6`): Crisp natural corneal specular without harsh double
            // catchlight fighting the iris texture.
            mat.perceptual_roughness = 0.14;
            mat.reflectance = 0.56;
            mat.metallic = 0.0;
            true
        }
        "SongHairCap" | "Topknot" | "MaidenBackHair" => {
            mat.perceptual_roughness = 0.48;
            mat.reflectance = 0.44;
            mat.metallic = 0.0;
            true
        }
        _ => false,
    }
}

#[allow(clippy::type_complexity)]
fn calibrate_hm08_character_pbr_quality(
    mut commands: Commands,
    loaded: Query<
        (Entity, &MeshMaterial3d<StandardMaterial>, &ChildOf),
        (
            With<bevy::mesh::skinning::SkinnedMesh>,
            Without<CharPbrCalibrated>,
        ),
    >,
    names: Query<&Name>,
    mats: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let Some(mut mats) = mats else {
        return;
    };
    for (ent, mat_h, parent) in &loaded {
        let Ok(name) = names.get(parent.parent()) else {
            continue;
        };
        if let Some(mut mat) = mats.get_mut(&mat_h.0) {
            let _ = apply_hm08_surface_pbr_calibration(name.as_str(), &mut mat);
            commands.entity(ent).insert(CharPbrCalibrated);
        }
    }
}

/// Fit the garment after the rig and simulated cloth are ready. Refresh
/// its selected material before visibility propagates to the render world.
pub(crate) fn install_fitted_materials(app: &mut App) {
    app.add_systems(
        Update,
        (
            calibrate_hm08_character_pbr_quality.before(skin::attach),
            skin::attach.after(headwear::fit_headwear),
            courser::paint_mounts.after(crate::ktx2_runtime::bind_wave5_ktx2_materials),
        ),
    );
    // WorldAssetRoot changes must precede SpawnScene, including new hand sockets.
    app.add_systems(
        Update,
        equipment::switch_models.after(sync_hero_skinned_animation),
    );
    // Bind the coat before the first dynamic mantle is published.
    app.add_systems(
        PostUpdate,
        wardrobe::fit.before(crate::song_cloth::sync_character_garment_cloth),
    );
    app.add_systems(
        PostUpdate,
        (
            prepare_fitted_finishes,
            wardrobe::damp_mantle_drape_and_flare_skirt,
            wardrobe::dress,
            wardrobe::embroider,
            skin::refresh,
        )
            .chain()
            .after(wardrobe::fit)
            .after(crate::song_cloth::sync_character_garment_cloth)
            .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
    );
}

/// Pure, deterministic Hero HM08 clip & cadence selector (`M1` / `MOT-01` / `MOT-04`):
/// - When `mounted == true`: ALWAYS selects `RIG_CLIP_IDLE` at rate `0.35` (NEVER `RIG_CLIP_RUN`!).
/// - On ground Walk (`1.262 m/s` natural clip speed) and Run (`2.060 m/s` natural clip speed):
///   locks playback speed directly to post-collision displacement `v_mps` (`0.0` when wall-blocked,
///   `0.0%` steady-state foot-slip across all 31 regions!).
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn select_hero_rig_clip(
    mounted: bool,
    ultimate_iframe_ticks: u8,
    interact_anim_ticks: u8,
    activity: ActivityKind,
    action_ticks: u8,
    on_stair_slope: bool,
    airborne: bool,
    dash_ticks: u8,
    loco_tier: u8,
    v_mps: f32,
) -> (usize, f32, f32, bool) {
    if mounted {
        return (RIG_CLIP_IDLE, 0.35, 0.24, true);
    }
    if ultimate_iframe_ticks > 0 {
        (RIG_CLIP_SLASH, 1.15, 0.14, true)
    } else if interact_anim_ticks > 0
        || matches!(
            activity,
            ActivityKind::Greeting | ActivityKind::Chatting | ActivityKind::Purchased
        )
    {
        (RIG_CLIP_BOW, 0.96, 0.24, true)
    } else if action_ticks > 0 {
        (RIG_CLIP_SLASH, 1.42, 0.12, true)
    } else if on_stair_slope && loco_tier >= 1 && !airborne && v_mps > 0.02 {
        let climb_spd = (v_mps / 0.92).clamp(0.0, 1.65);
        (RIG_CLIP_ULT, climb_spd, 0.24, true)
    } else if dash_ticks > 0 || airborne {
        let run_spd = (v_mps.max(2.06) / 2.06).clamp(0.78, 2.20);
        (RIG_CLIP_RUN, run_spd, 0.20, true)
    } else if loco_tier == 2 && v_mps > 0.02 {
        // W15-3: Eliminate the legacy `3.45x` Benny-Hill playback speed hack (`<= 2.65x`).
        let run_spd = (v_mps / 2.06).clamp(0.0, 2.65);
        (RIG_CLIP_RUN, run_spd, 0.24, true)
    } else if loco_tier == 1 && v_mps > 0.02 {
        // Measured HM08 `Walk_Natural` ground speed = 1.43 m / (34 / 30 s) = 1.262 m/s (`MOT-01`).
        let walk_spd = (v_mps / 1.262).clamp(0.0, 1.95);
        (RIG_CLIP_WALK, walk_spd, 0.28, true)
    } else {
        (RIG_CLIP_IDLE, 0.96, 0.34, true)
    }
}

/// Evaluates smooth additive upper-body `(pitch_x, yaw_y, roll_z)` for ordinary ground `idle`/`walk`/`run`
/// on `Spine`, `Chest`, `Neck`, and `Head` (`M1` state-scoped authority — leaving `Hips` + legs untouched!).
#[must_use]
fn eval_ground_additive_upper_body(
    sim: &SimWorld,
    yaw_rate_rad_s: f32,
    speed_mps: f32,
) -> (f32, f32, f32, f32) {
    let p = &sim.player;
    let yaw_rad = sim_yaw_rad(p.yaw_u16);
    // In `PlayerRoot` space (`yaw = 0` -> `+X`), forward in world XZ is `(cos(-yaw_rad), sin(-yaw_rad))`
    // because `Quat::from_rotation_y(yaw_rad) * Vec3::X = (cos(yaw_rad), 0, -sin(yaw_rad))`.
    let fwd_x = yaw_rad.cos();
    let fwd_z = -yaw_rad.sin();
    let slope_pitch = if crate::tomb_render::is_subterranean_active(sim) || p.is_indoors {
        0.0
    } else {
        let step_mm = 350.0;
        let ax = p.x_mm + (fwd_x * step_mm).round() as i32;
        let az = p.z_mm + (fwd_z * step_mm).round() as i32;
        let bx = p.x_mm - (fwd_x * step_mm).round() as i32;
        let bz = p.z_mm - (fwd_z * step_mm).round() as i32;
        let dh_mm = sim.scene.ground_height_mm(ax, az) - sim.scene.ground_height_mm(bx, bz);
        if dh_mm.abs() <= 460 {
            ((dh_mm as f32 / 700.0).atan() * 0.42).clamp(-0.14, 0.18)
        } else {
            0.0
        }
    };
    let speed_env = (speed_mps / 2.4).clamp(0.0, 1.0);
    let bank_roll = (-yaw_rate_rad_s * 0.030 * speed_env).clamp(-0.12, 0.12);

    // Subtle landmark / social target head-gaze (skipped in Lin'an West Lake where `presence::lake_hero`
    // already drives `Neck` & `Head` gaze so rotations never double up!).
    let (mut gaze_yaw, mut gaze_pitch) = (0.0f32, 0.0f32);
    if sim.active_region != jianghu_world::WorldRegionId::LinanWestLake {
        let hero_eye = Vec3::new(
            m(p.x_mm),
            resolve_player_render_base_y_m(sim) + 1.62,
            m(p.z_mm),
        );
        let right_x = fwd_z;
        let right_z = -fwd_x;
        let mut best_target: Option<(f32, Vec3)> = None;
        if let Some(ti) = p.activity_target_npc.map(|u| u as usize)
            && ti < sim.agents.tier0_count
            && sim.agents.ai_state[ti] != AI_DEAD
        {
            let ty = m(sim
                .scene
                .ground_height_mm(sim.agents.rel_x_mm[ti], sim.agents.rel_z_mm[ti]))
                + 1.56;
            best_target = Some((
                0.0,
                Vec3::new(m(sim.agents.rel_x_mm[ti]), ty, m(sim.agents.rel_z_mm[ti])),
            ));
        } else {
            for b in &sim.mountain_trials.bosses {
                if b.hp > 0 {
                    let bp = Vec3::new(m(b.x_mm), m(b.elevation_mm) + 1.72, m(b.z_mm));
                    let d2 = hero_eye.distance_squared(bp);
                    if d2 <= 20.0 * 20.0 && best_target.is_none_or(|(prev, _)| d2 < prev) {
                        best_target = Some((d2, bp));
                    }
                }
            }
            if best_target.is_none() {
                for rc in &sim.life_sim.regional_citizens {
                    if rc.region == sim.active_region {
                        let rp = Vec3::new(m(rc.x_mm), m(rc.y_mm) + 1.58, m(rc.z_mm));
                        let d2 = hero_eye.distance_squared(rp);
                        if (1.0..42.0).contains(&d2)
                            && best_target.is_none_or(|(prev, _)| d2 < prev)
                        {
                            best_target = Some((d2, rp));
                        }
                    }
                }
            }
        }
        if let Some((_, tgt)) = best_target {
            let rel = tgt - hero_eye;
            let along = rel.x * fwd_x + rel.z * fwd_z;
            let side_r = rel.x * right_x + rel.z * right_z;
            if along > 0.45 {
                // In HM08 Head space (+X = Left, +Z = Forward), turning left (+yaw_y) looks toward `-side_r`!
                gaze_yaw = (-side_r).atan2(along).clamp(-0.44, 0.44) * 0.68;
                gaze_pitch = (-rel.y)
                    .atan2(along.hypot(side_r).max(0.5))
                    .clamp(-0.20, 0.20)
                    * 0.62;
            }
        } else {
            // Subtle lead-into-turn gaze anticipation while cornering
            gaze_yaw = (yaw_rate_rad_s * 0.055 * speed_env).clamp(-0.24, 0.24);
        }
    }
    (slope_pitch, bank_roll, gaze_yaw, gaze_pitch)
}

/// M34/Wave-6 — Complete 13-Bone Spring-Damped Martial & Cavalry Pose Synthesizer + Weapon/Armor/Prop Controller (`M1`).
/// Wave-18 (`W18-P2B`, `#1080 P0-4`): Base HM08 relaxed hanging-arm Euler offset from the GLB's
/// `+41.2°` A-pose shoulder rest & `+46.5°` pre-bent forearm rest. Blending indoor `ActivityKind`
/// and `SkuAnimClass` gestures from this relaxed hang (instead of `Vec3::ZERO`) guarantees smooth,
/// Song-dignified entry/exit without flashing wide `+41°` chicken-wing arms!
#[inline]
#[must_use]
pub(crate) fn hm08_relaxed_arm_base_euler(bone: &str) -> Vec3 {
    match bone {
        "upper_arm_l" => Vec3::new(0.06, 0.0, -0.52),
        "upper_arm_r" => Vec3::new(0.06, 0.0, 0.52),
        "forearm_l" | "forearm_r" => Vec3::new(-0.32, 0.0, 0.0),
        _ => Vec3::ZERO,
    }
}

/// Wave-18 (`W18-P2B`, `#1080 P0-4`): Refines raw `eval_sku_hm08_bone_euler` outputs for HM08
/// indoor civic/work/eat/weave/millstone interactions so elbows stay neatly tucked (`~8°..18°`
/// lateral abduction rather than `+45°..60°` flared chicken-wings) and forearms stay naturally
/// poised at waist-to-chest height across the entire `env in [0.0, 1.0]` envelope.
#[inline]
#[must_use]
pub(crate) fn refine_hm08_indoor_sku_euler(bone: &str, raw: Vec3, env: f32) -> Vec3 {
    let e = env.clamp(0.0, 1.0);
    let base = hm08_relaxed_arm_base_euler(bone);
    let target = match bone {
        // HM08 `L_UpperArm` rest is `+41.2°` abducted; `-Z` adducts inward toward the ribs.
        "upper_arm_l" => Vec3::new(
            (raw.x * 0.62).clamp(-0.16, 0.60),
            (raw.y * 0.55).clamp(-0.24, 0.24),
            (raw.z - 0.34).clamp(-0.62, -0.46),
        ),
        // HM08 `R_UpperArm` rest is `+41.2°` abducted; `+Z` adducts inward toward the ribs.
        "upper_arm_r" => Vec3::new(
            (raw.x * 0.62).clamp(-0.16, 0.62),
            (raw.y * 0.55).clamp(-0.24, 0.24),
            (raw.z + 0.34).clamp(0.46, 0.62),
        ),
        // HM08 forearms already have `+46.5°` rest flexion; calm `+0.10..0.46 rad` yields ~52°..73° bend.
        "forearm_l" | "forearm_r" => Vec3::new(
            (raw.x * 0.42 - 0.14).clamp(-0.24, 0.46),
            (raw.y * 0.48).clamp(-0.20, 0.20),
            (raw.z * 0.38).clamp(-0.16, 0.16),
        ),
        "spine" | "chest" | "neck" | "head" => raw * 0.78,
        _ => raw,
    };
    base.lerp(target, e)
}

#[allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::type_complexity
)]
pub fn sync_hero_activity_bones_and_weapons(
    sim_res: Res<crate::SimRes>,
    dt_step: Res<crate::FrameSimDelta>,
    tod: Option<Res<crate::TimeOfDay>>,
    smoother: Option<Res<HeroMotionSmoother>>,
    sku_anim: Option<Res<crate::sku_anim_sfx::SkuAnimStateCache>>,
    loco_sota_rt: Option<Res<dead_blend::HeroLocoSotaRuntime>>,
    mut clock: Local<combat_pose::HeroPoseClock>,
    mut hands: Query<&mut grip::Hand>,
    mut bone_q: Query<(&mut HeroBoneJoint, &mut Transform)>,
    mut weapon_q: Query<
        (&HeroWeaponVisual, &mut Visibility),
        (Without<HeroActivityProp>, Without<HeroArmorModule>),
    >,
    mut prop_q: Query<
        (&HeroActivityProp, &mut Visibility),
        (Without<HeroWeaponVisual>, Without<HeroArmorModule>),
    >,
    mut armor_q: Query<
        (&HeroArmorModule, &mut Visibility),
        (Without<HeroWeaponVisual>, Without<HeroActivityProp>),
    >,
) {
    let sim = &sim_res.0;
    let p = &sim.player;
    let act = p.active_activity;
    let snap = sim.combat_physics_snapshot();
    let hero = snap.hero();
    let wc = hero.map_or(sim.hero_build.weapon_class, |d| d.weapon);
    let mounted = p.mounted_horse_idx.is_some();
    let sleeping = act == ActivityKind::Sleep;
    let use_crown = sim.hero_build.uniform.uses_crest_crown();
    let use_armor = sim.hero_build.uniform.shows_pauldrons();

    // 0. Toggle Fab-grade bone-socketed Song armor & jade topknot crown cleanly according to uniform
    for (am, mut vis) in &mut armor_q {
        let show = if sleeping {
            false
        } else if am.slot == 4 {
            use_crown
        } else {
            use_armor
        };
        *vis = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    // 1. Toggle 6 swappable 3D Blender weapons through the single mutually-exclusive `HeroRightHandItem`
    //    arbiter (`V3`), cleanly auto-sheathing indoors/peaceful towns & yielding to SKU/M85 hand props!
    let active_hero_sku = sku_anim
        .as_deref()
        .and_then(|c| c.active_for_protagonist(sim.tick));
    let hero_has_sku_cgi = sku_anim
        .as_deref()
        .is_some_and(|c| c.has_active_cgi_prop_for_protagonist(sim.tick));
    let p_speed_mps =
        ((p.vel_x_mm as f32 * p.vel_x_mm as f32 + p.vel_z_mm as f32 * p.vel_z_mm as f32).sqrt())
            * 0.001;
    let tod_phase = tod.as_deref().map_or(0.35, |t| t.phase);
    let hand_item = resolve_hero_right_hand_item(sim, tod_phase, p_speed_mps, hero_has_sku_cgi);
    let show_weapon = hand_item == HeroRightHandItem::Weapon;

    // 2. Toggle 3D held activity props (Rice Bowl, Chopsticks, Wine Gourd, Coin String, Fruit, Purse, Mat)
    for (ap, mut vis) in &mut prop_q {
        let show = match ap.kind {
            1 | 2 => act == ActivityKind::Eat,
            3 => act == ActivityKind::Drink,
            4 => act == ActivityKind::Purchased,
            5 | 6 => act == ActivityKind::PickFruit,
            7 => act == ActivityKind::Steal,
            8 => matches!(act, ActivityKind::Sleep | ActivityKind::Relax),
            _ => false,
        };
        *vis = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    let dt = dt_step.seconds.clamp(0.0, 0.08);
    let airborne = p.vel_y_mm.abs() > 240;
    let held = clock.begin(sim, wc, dt);
    let (yaw_rate, ground_spd_mps) = smoother
        .as_ref()
        .map(|s| (s.yaw_rate, s.smoothed_speed_mps))
        .unwrap_or((0.0, m(p.vel_x_mm).hypot(m(p.vel_z_mm))));

    // Smooth responsive blend speed (faster snap on martial strikes, cavalry mount & dashes)
    let spring_hz =
        if mounted || p.action_ticks > 0 || p.dash_ticks > 0 || p.ultimate_iframe_ticks > 0 {
            26.0f32
        } else if p.guard_ticks > 0 {
            22.0
        } else {
            14.0
        };
    let alpha = if dt > 0.0 {
        1.0 - (-dt * spring_hz).exp()
    } else {
        1.0
    };

    // Solve once per actor. No clock or history on individual bones.
    let seat = p
        .mounted_horse_idx
        .and_then(|i| sim.horse_mounts.get(usize::from(i)))
        .map(|h| eval_seated_cavalry_kinematics(h.gallop_phase_u16, h.speed_mm_s, yaw_rate));

    let guard_needs_override = if loco_sota_rt.is_some() {
        hero_armed_guard_active(sim, hand_item)
    } else {
        p.guard_ticks > 0
    };
    let martial_active =
        (p.action_ticks > 0 && p.action_total > 0) || guard_needs_override || sim.deck.charging;
    let battle_graph_owns_hero = battle_motion::hero_battle_motion_active(sim)
        && (p.combat_style_state.strike_phase.is_active()
            || p.combat_style_state.evade_phase.is_active()
            || p.combat_style_state.hit_react.is_active()
            || p.combat_style_state.hit_react.is_collapse_fall()
            || !matches!(
                p.combat_style_state.parry_phase,
                jianghu_sim::combat_style::ParryPhase::None
            ));
    let busy = mounted || act != ActivityKind::None || p.ultimate_iframe_ticks > 0;
    let full_override_active =
        busy || (!battle_graph_owns_hero && (martial_active || airborne || p.dash_ticks > 0));
    let martial = (!busy && !battle_graph_owns_hero && martial_active && !bone_q.is_empty())
        .then(|| clock.martial(sim, wc, hero));
    for (wv, mut vis) in &mut weapon_q {
        let active_match = wv.class == wc && (!wv.offhand || wc.dual_wield());
        *vis = if show_weapon && active_match {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    // Yield the ordinary draw while the battle graph owns the swing.
    // The visible model still needs its wrist history through a handoff.
    let battle_graph_owns_arms = battle_graph_owns_hero
        && (p.combat_style_state.strike_phase.is_active()
            || p.combat_style_state.evade_phase.is_active()
            || p.combat_style_state.hit_react.is_active()
            || p.combat_style_state.hit_react.is_collapse_fall());
    let draw = if busy || battle_graph_owns_arms || hero_has_sku_cgi || active_hero_sku.is_some() {
        None
    } else {
        grip::Draw::new(
            (sim.world_loads(), sim.tick),
            dt,
            hand_item,
            wc,
            martial.map(|m| m.guide()),
        )
    };
    let wield = (show_weapon && !busy && !hero_has_sku_cgi && active_hero_sku.is_none()).then_some(
        grip::Wield {
            class: wc,
            stamp: (sim.world_loads(), sim.tick),
            dt,
        },
    );
    // A single blade can catch only one crossing at a time. Follow the
    // earliest actual sweep. Keep roster order for a simultaneous pair.
    let point = if wield.is_some() && snap.bind_active {
        sim.weapon_contacts()
            .min_by_key(|c| c.toi_q16)
            .map(|c| c.point_mm)
    } else {
        None
    };
    let blade = grip::WorldBlade::measured(wield, hero, point);
    for mut hand in &mut hands {
        *hand = grip::Hand { draw, blade, wield };
    }
    let (slope_pitch, bank_roll, gaze_yaw, gaze_pitch) = if !full_override_active {
        eval_ground_additive_upper_body(sim, yaw_rate, ground_spd_mps)
    } else {
        (0.0, 0.0, 0.0, 0.0)
    };

    let act_total = f32::from(p.activity_total.max(1));
    let act_elapsed = (act_total - f32::from(p.activity_ticks)).max(0.0);
    let prog = (act_elapsed / act_total).clamp(0.0, 1.0);
    let t = act_elapsed / 60.0;
    let env = if act != ActivityKind::None {
        (prog * 7.0).min(1.0) * ((1.0 - prog) * 7.0).min(1.0)
    } else {
        1.0
    };

    // Late joints read the same sample on a held draw. Bound joints keep
    // their blend until time advances or the world is replaced.
    for (mut jb, mut tf) in &mut bone_q {
        if held && !jb.is_added() {
            continue;
        }
        // The idle clip curls both thumbs another 20 degrees through the
        // leather. The rein solve fits the bent fingers against the thumb
        // at bind. Release the pivots as soon as their contact ends.
        let release = match jb.bone {
            "foot_l" | "foot_r" => !mounted,
            "thumb_l" | "thumb_r" => !courser::holding_reins(sim),
            _ => false,
        };
        if release {
            jb.pose_mode = HeroBonePoseMode::AnimationOwned;
            jb.override_weight = 0.;
            continue;
        }
        let mut d_pos = Vec3::ZERO;
        let mut d_euler = Vec3::ZERO; // (pitch_x, yaw_y, roll_z)

        if act != ActivityKind::None {
            match act {
                ActivityKind::Eat => match jb.bone {
                    // W18-P2B (`#1080 P0-4`): Calm Song dining posture with elbows tucked neatly
                    // against the torso (`-0.54/+0.54 Z`) instead of flared chicken-wing arms.
                    "spine" => d_euler = Vec3::new(0.08, 0.0, 0.0),
                    "head" => d_euler = Vec3::new(0.14 + (t * 8.4).sin() * 0.06, 0.0, 0.0),
                    "upper_arm_l" => d_euler = Vec3::new(0.54, 0.10, -0.54),
                    "forearm_l" => d_euler = Vec3::new(0.34, 0.0, -0.14),
                    "upper_arm_r" => {
                        let scoop = (t * 4.4).sin() * 0.5 + 0.5;
                        d_euler = Vec3::new(0.52 + scoop * 0.24, -0.10, 0.54);
                    }
                    "forearm_r" => {
                        let scoop = (t * 4.4).sin() * 0.5 + 0.5;
                        d_euler = Vec3::new(0.24 + scoop * 0.32, 0.0, 0.16);
                    }
                    _ => {}
                },
                ActivityKind::Drink => match jb.bone {
                    "spine" => d_euler = Vec3::new(-0.14, 0.0, 0.0),
                    "head" => d_euler = Vec3::new(-0.34 + (t * 3.0).sin() * 0.05, 0.0, 0.0),
                    "upper_arm_r" => {
                        d_euler = Vec3::new(0.86 + (t * 2.6).sin() * 0.10, -0.12, 0.52)
                    }
                    "forearm_r" => d_euler = Vec3::new(0.52, 0.0, 0.20),
                    "upper_arm_l" => d_euler = Vec3::new(0.20, 0.06, -0.54),
                    "forearm_l" => d_euler = Vec3::new(0.22, 0.0, 0.10),
                    _ => {}
                },
                ActivityKind::Sleep => match jb.bone {
                    "spine" => d_euler = Vec3::new(0.10, 0.0, 0.06),
                    "chest" => d_euler = Vec3::new((t * 1.4).sin() * 0.04, 0.0, 0.0),
                    "head" => d_euler = Vec3::new(0.14, 0.18, 0.16),
                    "upper_arm_l" => d_euler = Vec3::new(0.42, 0.08, -0.52),
                    "forearm_l" => d_euler = Vec3::new(0.36, 0.0, 0.14),
                    "upper_arm_r" => d_euler = Vec3::new(0.46, -0.08, 0.52),
                    "forearm_r" => d_euler = Vec3::new(0.40, 0.0, -0.14),
                    "thigh_l" => d_euler = Vec3::new(-0.36, 0.0, -0.08),
                    "shin_l" => d_euler = Vec3::new(0.46, 0.0, 0.0),
                    "thigh_r" => d_euler = Vec3::new(-0.32, 0.0, 0.08),
                    "shin_r" => d_euler = Vec3::new(0.42, 0.0, 0.0),
                    _ => {}
                },
                ActivityKind::Purchased => {
                    let hand_out = (prog * std::f32::consts::PI).sin();
                    match jb.bone {
                        "spine" => d_euler = Vec3::new(0.14 * hand_out, 0.0, 0.0),
                        "head" => d_euler = Vec3::new(0.14 * hand_out, 0.0, 0.0),
                        "upper_arm_r" => d_euler = Vec3::new(0.68 * hand_out, -0.08, 0.52),
                        "forearm_r" => d_euler = Vec3::new(0.20 * hand_out, 0.0, 0.0),
                        "upper_arm_l" => d_euler = Vec3::new(0.48 * hand_out, 0.08, -0.52),
                        "forearm_l" => d_euler = Vec3::new(0.24 * hand_out, 0.0, 0.0),
                        _ => {}
                    }
                }
                ActivityKind::Greeting => {
                    // W16-5 (`#905 L4`) + W18-P2B: Dignified chest-level Song `抱拳作揖` salute —
                    // subtle bow with elbows neatly tucked (`-0.52/+0.52 Z`) and palms cupped at sternum!
                    let bow = (prog * std::f32::consts::PI).sin().max(0.0).powf(0.65);
                    match jb.bone {
                        "spine" => d_euler = Vec3::new(0.20 * bow, 0.0, 0.0),
                        "chest" => d_euler = Vec3::new(0.12 * bow, 0.0, 0.0),
                        "head" => d_euler = Vec3::new(0.14 * bow, 0.0, 0.0),
                        "upper_arm_l" => d_euler = Vec3::new(0.48 * bow, 0.14 * bow, -0.52),
                        "forearm_l" => d_euler = Vec3::new(0.44 * bow, 0.16 * bow, -0.24 * bow),
                        "upper_arm_r" => d_euler = Vec3::new(0.48 * bow, -0.14 * bow, 0.52),
                        "forearm_r" => d_euler = Vec3::new(0.44 * bow, -0.16 * bow, 0.24 * bow),
                        _ => {}
                    }
                }
                ActivityKind::Chatting => match jb.bone {
                    "spine" => d_euler = Vec3::new(0.05, (t * 1.8).sin() * 0.10, 0.0),
                    "head" => {
                        d_euler = Vec3::new((t * 4.2).sin() * 0.10, (t * 2.1).cos() * 0.12, 0.0)
                    }
                    "upper_arm_r" => {
                        d_euler = Vec3::new(0.46 + (t * 3.6).sin() * 0.18, -0.08, 0.52)
                    }
                    "forearm_r" => d_euler = Vec3::new(0.30 + (t * 3.6).cos() * 0.16, 0.0, 0.10),
                    "upper_arm_l" => {
                        d_euler = Vec3::new(0.34 + (t * 2.8).cos() * 0.16, 0.08, -0.52)
                    }
                    "forearm_l" => d_euler = Vec3::new(0.26 + (t * 2.8).sin() * 0.14, 0.0, -0.08),
                    _ => {}
                },
                ActivityKind::Hostile => match jb.bone {
                    "pelvis" => d_pos = Vec3::new(0.0, -0.08, 0.0),
                    "spine" => d_euler = Vec3::new(0.14, -0.20, 0.0),
                    "head" => d_euler = Vec3::new(0.16, 0.14, 0.0),
                    "upper_arm_r" => d_euler = Vec3::new(1.18 + (t * 6.0).sin() * 0.12, 0.0, 0.44),
                    "forearm_r" => d_euler = Vec3::new(0.20, 0.0, 0.0),
                    "upper_arm_l" => d_euler = Vec3::new(-0.18, 0.0, -0.50),
                    "thigh_l" => d_euler = Vec3::new(-0.22, 0.0, -0.18),
                    "thigh_r" => d_euler = Vec3::new(-0.22, 0.0, 0.18),
                    "shin_l" | "shin_r" => d_euler = Vec3::new(0.28, 0.0, 0.0),
                    _ => {}
                },
                ActivityKind::Humor => match jb.bone {
                    "spine" => {
                        d_euler =
                            Vec3::new(-0.16 + (t * 10.0).sin() * 0.06, 0.0, (t * 5.0).sin() * 0.04)
                    }
                    "chest" => d_euler = Vec3::new((t * 11.0).sin() * 0.07, 0.0, 0.0),
                    "head" => d_euler = Vec3::new(-0.22 + (t * 11.0).sin() * 0.08, 0.0, 0.0),
                    "upper_arm_r" => {
                        d_euler = Vec3::new(0.72 + (t * 6.8).sin() * 0.18, -0.08, 0.50)
                    }
                    "forearm_r" => d_euler = Vec3::new(0.32 + (t * 6.8).cos() * 0.16, 0.0, 0.12),
                    "upper_arm_l" => d_euler = Vec3::new(0.44, 0.08, -0.52),
                    "forearm_l" => d_euler = Vec3::new(0.38, 0.0, -0.14),
                    _ => {}
                },
                ActivityKind::Steal => {
                    let swipe = ((t * 3.8).sin()).max(0.0);
                    match jb.bone {
                        // W18-P2B (`#1080 P0-4`): Calm subtle indoor stealth crouch (`-0.11 m`,
                        // knee `0.48 rad`) with tucked elbows instead of deep squatting chicken-wing.
                        "pelvis" => d_pos = Vec3::new(0.0, -0.11, 0.0),
                        "spine" => d_euler = Vec3::new(0.28, 0.0, 0.0),
                        "head" => d_euler = Vec3::new(-0.14, (t * 4.8).sin() * 0.36, 0.0),
                        "upper_arm_r" => d_euler = Vec3::new(0.48 + swipe * 0.44, -0.08, 0.50),
                        "forearm_r" => d_euler = Vec3::new(0.28 - swipe * 0.16, 0.0, 0.0),
                        "upper_arm_l" => d_euler = Vec3::new(-0.18, 0.06, -0.52),
                        "thigh_l" | "thigh_r" => d_euler = Vec3::new(-0.36, 0.0, 0.0),
                        "shin_l" | "shin_r" => d_euler = Vec3::new(0.48, 0.0, 0.0),
                        _ => {}
                    }
                }
                ActivityKind::PickFruit => {
                    let pluck_r = (t * 4.2).sin() * 0.24;
                    let pluck_l = (t * 4.2).cos() * 0.24;
                    match jb.bone {
                        "pelvis" => d_pos = Vec3::new(0.0, 0.06, 0.0),
                        "spine" => d_euler = Vec3::new(-0.14, 0.0, 0.0),
                        "head" => d_euler = Vec3::new(-0.46, (t * 2.4).sin() * 0.14, 0.0),
                        "upper_arm_r" => d_euler = Vec3::new(2.15 + pluck_r, 0.0, 0.38),
                        "forearm_r" => d_euler = Vec3::new(0.16 - pluck_r * 0.4, 0.0, 0.0),
                        "upper_arm_l" => d_euler = Vec3::new(1.98 + pluck_l, 0.0, -0.38),
                        "forearm_l" => d_euler = Vec3::new(0.20 - pluck_l * 0.4, 0.0, 0.0),
                        _ => {}
                    }
                }
                ActivityKind::Robbery => {
                    let thrust = (t * 4.6).sin() * 0.5 + 0.5;
                    match jb.bone {
                        "pelvis" => d_pos = Vec3::new(0.0, -0.09, 0.06),
                        "spine" => d_euler = Vec3::new(0.20, -0.26 + thrust * 0.14, 0.0),
                        "head" => d_euler = Vec3::new(0.10, 0.22, 0.0),
                        "upper_arm_r" => d_euler = Vec3::new(1.12 + thrust * 0.20, 0.0, 0.42),
                        "forearm_r" => d_euler = Vec3::new(0.36, 0.0, -0.18),
                        "upper_arm_l" => d_euler = Vec3::new(0.86, 0.0, -0.46),
                        "thigh_l" => d_euler = Vec3::new(-0.32, 0.0, -0.14),
                        "thigh_r" => d_euler = Vec3::new(0.18, 0.0, 0.14),
                        "shin_l" => d_euler = Vec3::new(0.38, 0.0, 0.0),
                        _ => {}
                    }
                }
                ActivityKind::Relax => match jb.bone {
                    // W18-P2B (`#1080 P0-4`): Calm Song leisure poise — softened knee bend
                    // (`-0.44/+0.54` instead of `-1.28/+1.62` deep squat) and tucked elbows!
                    "spine" => d_euler = Vec3::new(-0.08, (t * 0.9).sin() * 0.08, 0.0),
                    "head" => d_euler = Vec3::new(-0.08, (t * 1.1).sin() * 0.24, 0.0),
                    "upper_arm_l" => d_euler = Vec3::new(0.36, 0.08, -0.54),
                    "forearm_l" => d_euler = Vec3::new(0.24, 0.0, -0.10),
                    "upper_arm_r" => d_euler = Vec3::new(0.36, -0.08, 0.54),
                    "forearm_r" => d_euler = Vec3::new(0.24, 0.0, 0.10),
                    "thigh_l" => d_euler = Vec3::new(-0.44, 0.16, -0.20),
                    "shin_l" => d_euler = Vec3::new(0.54, 0.0, 0.10),
                    "thigh_r" => d_euler = Vec3::new(-0.44, -0.16, 0.20),
                    "shin_r" => d_euler = Vec3::new(0.54, 0.0, -0.10),
                    _ => {}
                },
                ActivityKind::Entertainment => match jb.bone {
                    "spine" => {
                        d_euler = Vec3::new(0.12, (t * 2.2).sin() * 0.09, (t * 2.2).cos() * 0.04)
                    }
                    "head" => {
                        d_euler =
                            Vec3::new(0.16 + (t * 4.4).sin() * 0.07, (t * 2.2).sin() * 0.12, 0.0)
                    }
                    "upper_arm_l" => {
                        d_euler = Vec3::new(0.56, 0.10, -0.52 + (t * 4.6).sin() * 0.08)
                    }
                    "forearm_l" => d_euler = Vec3::new(0.36 + (t * 5.8).sin() * 0.14, 0.0, 0.08),
                    "upper_arm_r" => {
                        d_euler = Vec3::new(0.56, -0.10, 0.52 + (t * 5.2).cos() * 0.08)
                    }
                    "forearm_r" => d_euler = Vec3::new(0.36 + (t * 6.4).cos() * 0.16, 0.0, -0.08),
                    _ => {}
                },
                ActivityKind::None => {}
            }
            d_pos *= env;
            let arm_base = hm08_relaxed_arm_base_euler(jb.bone);
            d_euler = arm_base.lerp(d_euler, env);
        } else if let Some(k) = seat {
            (d_pos, d_euler) = k.bone(jb.bone);
        } else if p.ultimate_iframe_ticks > 0 {
            // M35 Dramatic Mythic Ascension Choreography (`九霄御龙绝学降世`):
            // Deep coiled draw -> soaring mid-air 360° imperial flourish -> slamming descent!
            let u = 1.0 - (f32::from(p.ultimate_iframe_ticks) / 42.0).clamp(0.0, 1.0);
            let arch = (u * std::f32::consts::PI).sin();
            match jb.bone {
                "pelvis" => d_pos = Vec3::new(0.0, 0.26 * arch - 0.14 * (1.0 - arch), 0.12 * arch),
                "spine" => {
                    d_euler = Vec3::new(-0.42 * arch + 0.18 * (1.0 - arch), u * 1.85, 0.16 * arch)
                }
                "chest" => d_euler = Vec3::new(-0.32 * arch, 0.62 * arch, 0.0),
                "head" => d_euler = Vec3::new(-0.38 * arch, -0.35 * arch, 0.0),
                "upper_arm_r" => d_euler = Vec3::new(2.75 * arch + 0.55, 0.45 * arch, 0.85 * arch),
                "forearm_r" => d_euler = Vec3::new(0.45, 0.0, 0.26),
                "upper_arm_l" => {
                    d_euler = Vec3::new(2.15 * arch + 0.35, -0.35 * arch, -1.05 * arch)
                }
                "forearm_l" => d_euler = Vec3::new(0.65, 0.0, -0.32),
                "thigh_l" => d_euler = Vec3::new(-0.98 * arch, 0.0, -0.24),
                "shin_l" => d_euler = Vec3::new(1.48 * arch, 0.0, 0.0),
                "thigh_r" => d_euler = Vec3::new(0.42 * arch, 0.0, 0.24),
                "shin_r" => d_euler = Vec3::new(0.76 * arch, 0.0, 0.0),
                _ => {}
            }
        } else if battle_graph_owns_hero {
            // W16-5: Universal `BattleMotionGraph` drives the full 25-bone pose in `PostUpdate`
            // directly after `sync_hero_loco_sota_post_anim` — keep `HeroBoneJoint` cleanly
            // yielded so `plant_lake_feet` never overwrites `BattleMotionGraph`!
            jb.override_weight = 0.0;
            jb.additive_rot = Quat::IDENTITY;
            jb.pose_mode = HeroBonePoseMode::AnimationOwned;
            continue;
        } else if let Some(sample) = martial {
            (d_pos, d_euler) = sample.delta(jb.bone);
        } else if airborne || p.dash_ticks > 0 {
            // W16-5 (`#905 B4`): Dynamic directional Qinggong leap/glide (zero static scissor lock!).
            let rising = p.vel_y_mm >= 0;
            let k = battle_motion::eval_evade_kinematics(&p.combat_style_state);
            let air_pitch = if p.combat_style_state.evade_phase.is_active() {
                k.chest_euler.x
            } else if rising {
                0.20
            } else {
                0.30
            };
            let air_roll = if p.combat_style_state.evade_phase.is_active() {
                k.chest_euler.z
            } else {
                0.0
            };
            let air_yaw = if p.combat_style_state.evade_phase.is_active() {
                k.chest_euler.y
            } else {
                0.0
            };
            let stride = if rising { 0.42 } else { -0.26 };
            match jb.bone {
                "pelvis" => {
                    d_pos = if p.combat_style_state.evade_phase.is_active() {
                        k.pelvis_offset_char
                    } else {
                        Vec3::new(0.0, if rising { 0.04 } else { -0.06 }, 0.0)
                    }
                }
                "spine" => d_euler = Vec3::new(air_pitch * 0.72, air_yaw * 0.65, air_roll * 0.72),
                "chest" => d_euler = Vec3::new(air_pitch * 0.55, air_yaw * 0.55, air_roll * 0.65),
                "head" => d_euler = Vec3::new(-air_pitch * 0.50, -air_yaw * 0.50, -air_roll * 0.50),
                "upper_arm_l" => {
                    d_euler = Vec3::new(-0.32 + stride * 0.4, 0.0, -0.36 + air_roll * 0.4)
                }
                "forearm_l" => d_euler = Vec3::new(0.55, 0.0, -0.14),
                "upper_arm_r" => {
                    d_euler = Vec3::new(-0.28 - stride * 0.4, 0.0, 0.34 + air_roll * 0.4)
                }
                "forearm_r" => d_euler = Vec3::new(0.60, 0.0, 0.14),
                "thigh_l" => d_euler = Vec3::new(-0.56 - stride * 0.35, 0.0, -0.08),
                "shin_l" => d_euler = Vec3::new(0.86 + stride * 0.30, 0.0, 0.0),
                "thigh_r" => d_euler = Vec3::new(0.22 + stride * 0.28, 0.0, 0.08),
                "shin_r" => d_euler = Vec3::new(0.54 - stride * 0.20, 0.0, 0.0),
                _ => {}
            }
        } else if p_speed_mps < 0.85
            && let Some((sku_act, sku_prog, sku_env)) = active_hero_sku
            && let Some(sku_euler) =
                crate::sku_anim_sfx::eval_sku_hm08_bone_euler(sku_act.anim, jb.bone, sku_prog)
        {
            // Wave-10 (`M118`) + Wave-17 (`W17-3`) + Wave-18 (`W18-P2B`, `#1080 P0-4`):
            // Per-SKU HM08 upper-body interaction pose ONLY while Hero is calmly settled
            // (`p_speed_mps < 0.85`), refined from HM08's `+41°` A-pose rest into a tucked,
            // Song-dignified indoor posture with elbows close to the ribs!
            d_euler = refine_hm08_indoor_sku_euler(jb.bone, sku_euler, sku_env);
        } else {
            // M1 State-Scoped Authority for Ordinary Ground `idle` / `walk` / `run`:
            // Strictly additive upper-body slope-lean, turn-lean banking & landmark/target head-gaze
            // on `Spine`, `Chest`, `Neck`, and `Head` ONLY — leaving `Hips`, `L/R_Thigh`, `L/R_Shin`,
            // and arms 100% owned by `AnimationPlayer` + 31-region `footing`!
            let add_euler = match jb.bone {
                "spine" => Some(Vec3::new(
                    slope_pitch * 0.55,
                    bank_roll * 0.18,
                    bank_roll * 0.50,
                )),
                "chest" => Some(Vec3::new(
                    slope_pitch * 0.45,
                    gaze_yaw * 0.15,
                    bank_roll * 0.40,
                )),
                "neck" => Some(Vec3::new(
                    -slope_pitch * 0.40 + gaze_pitch * 0.35,
                    gaze_yaw * 0.35,
                    -bank_roll * 0.30,
                )),
                "head" => Some(Vec3::new(
                    -slope_pitch * 0.45 + gaze_pitch * 0.65,
                    gaze_yaw * 0.65,
                    -bank_roll * 0.35,
                )),
                _ => None,
            };
            let decay = if dt > 0.0 { (-dt * 12.0).exp() } else { 0.0 };
            jb.override_weight *= decay;
            if jb.override_weight < 0.002 {
                jb.override_weight = 0.0;
            }
            if let Some(ae) = add_euler {
                let target_add = Quat::from_euler(EulerRot::XYZ, ae.x, ae.y, ae.z);
                jb.additive_rot = jb.additive_rot.slerp(target_add, alpha);
                jb.pose_mode = HeroBonePoseMode::AdditiveUpperBody;
                tf.rotation = (jb.rest_rot * jb.additive_rot).normalize();
            } else {
                jb.additive_rot = Quat::IDENTITY;
                jb.pose_mode = HeroBonePoseMode::AnimationOwned;
            }
            continue;
        }

        // Convert legacy M34 procedural leg Euler sign convention (`+X = +X_world`) to real HM08 leg
        // bone local frame (`local +X = -X_world`, `local +Y = -Y_world`, `local +Z = +Z_world`)
        // for non-mounted procedural overrides (`mounted` already emits native HM08 local Eulers!).
        if !mounted && matches!(jb.bone, "thigh_l" | "thigh_r" | "shin_l" | "shin_r") {
            d_euler = -d_euler;
        }

        let target_pos = jb.rest_pos + d_pos;
        let target_rot =
            jb.rest_rot * Quat::from_euler(EulerRot::XYZ, d_euler.x, d_euler.y, d_euler.z);
        // An extra pose spring between the shared phase and the ankle
        // would leave the boot behind its moving iron.
        if mounted {
            jb.cur_pos = target_pos;
            jb.drive_rot = target_rot;
        } else if alpha > 0.0 {
            jb.cur_pos = jb.cur_pos.lerp(target_pos, alpha);
            jb.drive_rot = jb.drive_rot.slerp(target_rot, alpha);
        }
        jb.cur_rot = jb.drive_rot;
        jb.additive_rot = Quat::IDENTITY;
        jb.override_weight = if dt > 0.0 {
            (jb.override_weight + (1.0 - jb.override_weight) * alpha).clamp(0.0, 1.0)
        } else {
            1.0
        };
        if mounted {
            jb.override_weight = 1.0;
        }
        jb.pose_mode = HeroBonePoseMode::FullOverride;
        tf.translation = jb.cur_pos;
        tf.rotation = jb.cur_rot;
    }
}

/// HM08 owns playback. Bind the encounter prop once per loaded hierarchy
/// and keep its visibility independent of how often this rig is streamed.
#[allow(clippy::too_many_arguments)]
pub fn sync_boss_skinned_animations(
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    actor_res: Res<ActorMaterials>,
    asset_server: Option<Res<AssetServer>>,
    mut sota_dadao: Local<Option<Handle<WorldAsset>>>,
    hierarchy: (Query<&Children>, Query<&Name>),
    socketed_q: Query<(Has<WeaponSocketBound>, Has<BossCrestBound>)>,
    mut boss_q: Query<(Entity, &mut BossSkinnedRig)>,
    mut prop_q: Query<(&EncounterProp, &mut Visibility)>,
) {
    let (children_q, name_q) = hierarchy;
    let sim = &sim_res.0;
    let dadao_glb = if let Some(server) = asset_server.as_deref() {
        sota_dadao
            .get_or_insert_with(|| equipment::load_forged(server, WeaponClass::Dadao, false))
            .clone()
    } else {
        actor_res.weapon_glbs[WeaponClass::Dadao as usize].clone()
    };
    let gear = |i: usize| {
        let a = &sim.agents;
        let trading = jianghu_world::qinghe::on_market(a.rel_x_mm[i], a.rel_z_mm[i]);
        if a.ai_state[i] != AI_DEAD
            && opponents::fighter(sim, i).is_none()
            && (!trading
                || a.anim_state[i] == ANIM_ATTACK
                || matches!(
                    a.ai_state[i],
                    jianghu_sim::AI_ATTACK | jianghu_sim::AI_CHASE
                )
                || sim.boss_telegraphs.iter().any(|t| t.caster_idx == i as u32))
        {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    for (prop, mut visibility) in &mut prop_q {
        visibility.set_if_neq(gear(prop.0));
    }
    for (root_ent, mut boss) in &mut boss_q {
        let idx = boss.idx;
        if idx >= sim.agents.tier0_count
            || boss
                .hand
                .is_some_and(|hand| socketed_q.get(hand).is_ok_and(|(ready, _)| ready))
        {
            continue;
        }
        let style = boss.style;
        let mut stack = vec![root_ent];
        while let Some(ent) = stack.pop() {
            if let Ok(name) = name_q.get(ent) {
                let (has_wep, has_crest) = socketed_q.get(ent).unwrap_or((false, false));
                if name.as_str() == "head" && !has_crest && style <= 1 {
                    commands
                        .entity(ent)
                        .insert(BossCrestBound)
                        .with_children(|hd| {
                            hd.spawn((
                                WorldAssetRoot(actor_res.tomb_boss_crest_glb.clone()),
                                Transform::from_scale(Vec3::splat(1.06)),
                            ));
                        });
                }
                if (name.as_str() == "R_Hand" || name.as_str() == "forearm_r") && !has_wep {
                    boss.hand = Some(ent);
                    let wep_off = if name.as_str() == "R_Hand" {
                        Vec3::new(0.0, 0.06, 0.02)
                    } else {
                        Vec3::new(0.0, 0.28, 0.0)
                    };
                    commands
                        .entity(ent)
                        .insert(WeaponSocketBound)
                        .with_children(|hand| {
                            hand.spawn((
                                Transform::from_translation(wep_off).with_rotation(
                                    Quat::from_euler(EulerRot::XYZ, 0.78, 0.0, -0.08),
                                ),
                                EncounterProp(idx),
                                gear(idx),
                            ))
                            .with_children(|w| {
                                if style == 1 {
                                    // Palace Sentinel (`玄甲煞`): long cursed jade-crescent tomb halberd (`方天戟`)
                                    w.spawn((
                                        Mesh3d(actor_res.weapon_cyl.clone()),
                                        MeshMaterial3d(actor_res.steel_mat.clone()),
                                        Transform::from_xyz(0.0, 0.72, 0.0)
                                            .with_scale(Vec3::new(0.048, 2.05, 0.048)),
                                    ));
                                    w.spawn((
                                        Mesh3d(actor_res.weapon_cube.clone()),
                                        MeshMaterial3d(actor_res.boss_jade_edge.clone()),
                                        bevy::light::NotShadowCaster,
                                        Transform::from_xyz(0.0, 1.58, 0.0)
                                            .with_scale(Vec3::new(0.11, 0.56, 0.045)),
                                    ));
                                    w.spawn((
                                        Mesh3d(actor_res.weapon_cube.clone()),
                                        MeshMaterial3d(actor_res.boss_jade_edge.clone()),
                                        bevy::light::NotShadowCaster,
                                        Transform::from_xyz(0.16, 1.38, 0.0)
                                            .with_rotation(Quat::from_rotation_z(-0.34))
                                            .with_scale(Vec3::new(0.32, 0.16, 0.036)),
                                    ));
                                } else {
                                    // Fortress Warlord (`镇山虎`) / Captain: sculpted metallic Song
                                    // `dadao.glb` war-saber (`Vec3::ONE` real-world meters, zero
                                    // giant primitive cuboid occlusion blocks!).
                                    w.spawn((
                                        WorldAssetRoot(dadao_glb.clone()),
                                        Transform::IDENTITY,
                                    ));
                                }
                            });
                        });
                }
            }

            if let Ok(kids) = children_q.get(ent) {
                stack.extend(kids.iter());
            }
        }
    }
}

/// Per-bespoke-rig `AnimationGraph` cache (`W25-P2`, `P2-3`/`P2-7`): all 6 Houdini 22 bespoke
/// 27J rigs carry their own armature names (`song_npc_bandit_raider_27j_Armature`,
/// `song_boss_xiongba_27j_Armature`, etc.), so binding clips loaded directly from each bespoke
/// GLB ensures 100% `AnimationTargetId` match (zero frozen bind pose & zero stale kneeling lock!).
#[derive(Default)]
pub(crate) struct BespokeHm08AnimCache {
    checked: bool,
    graphs: [Option<(Handle<AnimationGraph>, [AnimationNodeIndex; 6])>; BespokeRigKind::COUNT],
}

/// Pure helper (`W25-P2`, `P2-7`): suppresses wide theatrical arm-flinging idle/craft clips
/// (`clip = 2` / `3`) on street bystanders during active combat, `AI_FLEE`, or tight market-stall
/// proximity so blue `ScholarSu` citizens never freeze or bisect stall pillars with 90° arms!
#[inline]
#[must_use]
pub(crate) fn clamp_street_hm08_clip_for_safety(
    raw_clip: usize,
    arch: usize,
    in_active_combat_v2: bool,
    is_fleeing: bool,
    on_market_lane: bool,
) -> usize {
    if is_fleeing {
        return 1; // Calm natural flee/walk instead of wide panic scarecrow gesture
    }
    if matches!(raw_clip, 2 | 3) && (in_active_combat_v2 || (arch == 1 && on_market_lane)) {
        return 0; // Calm `Idle_Relaxed` inside combat / tight market stall lanes
    }
    raw_clip.min(5)
}

/// Drive the active HM08 residents' expressions and gestures. The hero
/// resolves after animation in presence::expression::hero.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn sync_hm08_facs_and_npc_clips(
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    dt_step: Res<crate::FrameSimDelta>,
    hm08_lib: Res<Hm08AnimLibrary>,
    bespoke_env: (
        Option<Res<AssetServer>>,
        Option<ResMut<Assets<AnimationGraph>>>,
        Local<BespokeHm08AnimCache>,
    ),
    sku_anim: Option<Res<crate::sku_anim_sfx::SkuAnimStateCache>>,
    mut step_bus: Option<ResMut<crate::loco_sota::LocoStepEventBus>>,
    children_q: Query<&Children>,
    mut npc_rig_q: Query<(
        Entity,
        &mut Hm08NpcRig,
        Has<WuxiaLegendBossRig>,
        Has<MountainTrialBossRig>,
        Has<OuterRegionBossRig>,
        Option<&BespokeBossRigUpgrade>,
    )>,
    mut anim_q: Query<(
        Entity,
        &mut AnimationPlayer,
        Option<&mut AnimationTransitions>,
        Option<&mut footing::LakeFeet>,
    )>,
    mut morph_q: Query<&mut MorphWeights>,
    names: Query<&Name>,
    (mut family, mut npc_disp_cache, mut npc_loco_map, mut bound_players): (
        Local<Vec<Entity>>,
        Local<Vec<(Option<(i32, i32)>, f32)>>,
        Local<std::collections::HashMap<Entity, Hm08NpcLocoState>>,
        Local<std::collections::HashSet<Entity>>,
    ),
    mut actors: Query<&mut crate::confectionery::performance::Performer>,
) {
    let (asset_server, mut graphs_res, mut bespoke_anims) = bespoke_env;
    if !bespoke_anims.checked
        && let (Some(server), Some(graphs)) = (asset_server.as_deref(), graphs_res.as_deref_mut())
    {
        bespoke_anims.checked = true;
        let root = crate::ktx2_runtime::active_asset_root();
        for kind in BespokeRigKind::ALL {
            if root.join(kind.rel_path()).is_file() {
                let clips: [Handle<AnimationClip>; 6] = std::array::from_fn(|i| {
                    server.load(GltfAssetLabel::Animation(i).from_asset(kind.rel_path()))
                });
                let (g, nv) = AnimationGraph::from_clips(clips);
                bespoke_anims.graphs[kind.index()] =
                    Some((graphs.add(g), [nv[0], nv[1], nv[2], nv[3], nv[4], nv[5]]));
            }
        }
    }
    let sim = &sim_res.0;
    let t = sim.tick as f32 / 60.0;
    if npc_disp_cache.len() < sim.agents.tier0_count {
        npc_disp_cache.resize(sim.agents.tier0_count, (None, 0.0));
    }

    // Scenes load incrementally. Walk each current tree once, reusing
    // the same storage across actors and frames. The animation player
    // and the morph targets need not be siblings.
    let mut apply_facs_tree =
        |root: Entity, weights: [f32; 10], grip: f32, nodes: &mut Vec<Entity>| {
            nodes.clear();
            nodes.push(root);
            let mut i = 0;
            while i < nodes.len() {
                let e = nodes[i];
                i += 1;
                if let Ok(mut mw) = morph_q.get_mut(e) {
                    let node = names.get(e).ok().map(Name::as_str);
                    presence::apply_face(&mut mw, node, weights, grip, false);
                }
                if let Ok(kids) = children_q.get(e) {
                    nodes.extend(kids.iter());
                }
            }
        };

    let seller = sim
        .counter_server()
        .filter(|_| sim.active_region == jianghu_world::WorldRegionId::QingheTown);
    let baker = sim.confectioner().map(|r| r.agent_idx);
    let player_x_mm = sim.player.x_mm;
    let player_z_mm = sim.player.z_mm;
    let active_cutoff_sq =
        crate::chargen_v2::ACTOR_ACTIVE_CUTOFF_M * crate::chargen_v2::ACTOR_ACTIVE_CUTOFF_M;
    for (root_ent, mut rig, is_legend_boss, is_mt_boss, is_outer_boss, maybe_bespoke) in
        &mut npc_rig_q
    {
        let is_boss_rig = is_legend_boss || is_mt_boss || is_outer_boss;
        let bespoke_graph = maybe_bespoke
            .filter(|u| u.applied)
            .and_then(|u| bespoke_anims.graphs[u.kind.index()].as_ref());
        let beyond_cutoff = if rig.sim_idx < sim.agents.tier0_count {
            let dx = m(sim.agents.rel_x_mm[rig.sim_idx] - player_x_mm);
            let dz = m(sim.agents.rel_z_mm[rig.sim_idx] - player_z_mm);
            dx * dx + dz * dz > active_cutoff_sq
        } else {
            false
        };
        // Wave-25 (`W25-2`/`P2-7`): Never leave any HM08 or bespoke-swapped NPC standing beyond
        // `ACTOR_ACTIVE_CUTOFF_M` stuck in raw glTF 90° bind T-pose! Key binding state strictly on
        // the live `AnimationPlayer` entity `pe` (never stale `root_ent` across scene hot-swaps!).
        if beyond_cutoff {
            let arch = (rig.archetype as usize).min(4);
            let (graph_h, idle_node, gait_nodes) = if let Some((bg, bn)) = bespoke_graph {
                (bg, bn[0], Hm08Gait::new(bn))
            } else {
                (
                    &hm08_lib.graphs[arch],
                    hm08_lib.nodes[arch][0],
                    Hm08Gait::for_actor(&hm08_lib, arch),
                )
            };
            family.clear();
            family.push(root_ent);
            let mut fi = 0;
            while fi < family.len() {
                let e = family[fi];
                fi += 1;
                if let Ok((pe, mut player, maybe_tr, _)) = anim_q.get_mut(e)
                    && (maybe_tr.is_none() || !bound_players.contains(&pe))
                {
                    let mut tr = AnimationTransitions::new();
                    let active = tr.play(&mut player, idle_node, std::time::Duration::ZERO);
                    active.repeat();
                    active.set_speed(0.92);
                    active.seek_to(rig.seed_phase);
                    commands.entity(pe).insert((
                        AnimationGraphHandle(graph_h.clone()),
                        tr,
                        gait_nodes,
                        footing::LakeFeet::actor(root_ent),
                    ));
                    bound_players.insert(pe);
                }
                if let Ok(kids) = children_q.get(e) {
                    family.extend(kids.iter());
                }
            }
            continue;
        }
        let arch = (rig.archetype as usize).min(4);
        let npc_state = npc_loco_map.entry(root_ent).or_default();
        let (target_clip, use_run_node, speed, alive, attacking, moving) = if rig.sim_idx
            < sim.agents.tier0_count
        {
            let i = rig.sim_idx;
            let alive = sim.agents.ai_state[i] != AI_DEAD;
            let anim = sim.agents.anim_state[i];
            let vel_mps = ((i64::from(sim.agents.vel_x_mm[i]).pow(2)
                + i64::from(sim.agents.vel_z_mm[i]).pow(2)) as f32)
                .sqrt()
                * 0.001;
            let rx = sim.agents.rel_x_mm[i];
            let rz = sim.agents.rel_z_mm[i];
            let spd_mps = match npc_disp_cache[i].0 {
                None => {
                    npc_disp_cache[i] = (Some((rx, rz)), vel_mps);
                    vel_mps
                }
                Some((px_mm, pz_mm)) if dt_step.seconds > 0.0 => {
                    let d_m = m(rx - px_mm).hypot(m(rz - pz_mm));
                    let raw_d = d_m / dt_step.seconds;
                    let clean = if d_m > 4.0 || raw_d > 16.0 {
                        0.0
                    } else {
                        raw_d
                    };
                    npc_disp_cache[i] = (Some((rx, rz)), clean);
                    clean
                }
                Some(_) => npc_disp_cache[i].1,
            };
            let attacking = anim == ANIM_ATTACK;
            // W15-3: Walk/Run/Idle hysteresis bands (zero walk<->run boundary flicker!) +
            // strict post-collision displacement lock (zero wall-blocked moonwalking!).
            let has_run = hm08_lib.runs[arch].is_some();
            npc_state.loco_tier = if !alive || attacking || spd_mps < 0.02 {
                0
            } else {
                match npc_state.loco_tier {
                    0 => {
                        if has_run && spd_mps > 2.65 {
                            2
                        } else if spd_mps > 0.28 {
                            1
                        } else {
                            0
                        }
                    }
                    1 => {
                        if has_run && spd_mps > 2.65 {
                            2
                        } else if spd_mps < 0.14 {
                            0
                        } else {
                            1
                        }
                    }
                    _ => {
                        if spd_mps < 0.14 {
                            0
                        } else if !has_run || spd_mps < 2.10 {
                            1
                        } else {
                            2
                        }
                    }
                }
            };
            let moving = npc_state.loco_tier >= 1;
            let want_run = npc_state.loco_tier == 2 && has_run;

            // Track smooth yaw & angular velocity for turn banking & gaze anticipation!
            let raw_yaw = sim_yaw_rad(sim.agents.yaw_u16[i]);
            if !npc_state.yaw_initialized {
                npc_state.smoothed_yaw = raw_yaw;
                npc_state.yaw_initialized = true;
            } else if dt_step.seconds > 1e-5 {
                let mut dy = raw_yaw - npc_state.smoothed_yaw;
                while dy > std::f32::consts::PI {
                    dy -= std::f32::consts::TAU;
                }
                while dy < -std::f32::consts::PI {
                    dy += std::f32::consts::TAU;
                }
                let alpha = 1.0 - (-12.0 * dt_step.seconds).exp();
                let step_dy = dy * alpha;
                npc_state.smoothed_yaw += step_dy;
                let inst_omega = (step_dy / dt_step.seconds).clamp(-4.5, 4.5);
                npc_state.yaw_rate +=
                    (inst_omega - npc_state.yaw_rate) * (1.0 - (-10.0 * dt_step.seconds).exp());
            }

            // Emit nearby HM08 NPC `LocomotionStepEvent`s (`<= 18 m` from hero) cleanly into `LocoStepEventBus`!
            if moving && dt_step.seconds > 1e-5 {
                let stride_m = if want_run { 1.48 } else { 0.88 };
                let d_phase = (spd_mps * dt_step.seconds) / stride_m;
                npc_state.step_cycle_phase = (npc_state.step_cycle_phase + d_phase).fract();
                let half = u8::from(npc_state.step_cycle_phase >= 0.5);
                if half != npc_state.last_step_half {
                    npc_state.last_step_half = half;
                    let dx_h = m(rx - player_x_mm);
                    let dz_h = m(rz - player_z_mm);
                    if dx_h * dx_h + dz_h * dz_h <= 18.0 * 18.0
                        && let Some(ref mut bus) = step_bus
                    {
                        let wx = m(rx);
                        let wz = m(rz);
                        let wy = m(sim.scene.ground_height_mm(rx, rz));
                        let surface = if sim.agents.agent_is_indoors(i)
                            || (sim.active_region == jianghu_world::WorldRegionId::QingheTown
                                && (-8.5..=0.5).contains(&wx)
                                && (11.0..=20.0).contains(&wz)
                                && wy > 0.12)
                        {
                            crate::loco_sota::FootSurface::Timber
                        } else {
                            crate::loco_sota::FootSurface::Stone
                        };
                        bus.push_step(crate::loco_sota::LocomotionStepEvent {
                            tick: sim.tick,
                            kind: crate::loco_sota::StepEventKind::HeelStrike,
                            foot: if half == 0 {
                                crate::loco_sota::FootSide::Left
                            } else {
                                crate::loco_sota::FootSide::Right
                            },
                            world_pos: Vec3::new(wx, wy, wz),
                            impact_speed_mps: spd_mps.clamp(0.4, 6.0),
                            surface,
                            on_stairs: false,
                        });
                    }
                }
            }
            let live_res = sim.life_sim.resident_for_agent(i);
            let clip = if !alive {
                0usize
            } else if attacking {
                match arch {
                    3 => 3, // Constable Martial_TaiChi_Flow
                    4 => 2, // Warlord Martial_TaiChi_Flow
                    _ => 2,
                }
            } else if moving {
                1usize // Walk_Personality / retargeted Run node (post-collision displacement-locked!)
            } else if seller == Some(i) {
                use jianghu_sim::sim::confection::Sale;
                match sim.counter.phase {
                    Sale::Ready => 0,
                    Sale::Quote | Sale::SoldOut | Sale::Unable | Sale::ShortOfCash => 2,
                    _ => 0,
                }
            } else if let Some(res) = live_res {
                // M39 Drive expressive HM08 life-routine animations directly from `LivingResident::goal`!
                use jianghu_sim::LiveActivityGoal as G;
                match res.goal {
                    G::CookingWok
                    | G::WhiskingTea
                    | G::WorkingCraft
                    | G::DocksideStevedore
                    | G::ApparelPurchase
                    | G::BathingWashing
                    | G::LaundryAtWell
                    | G::PeddlingWares
                    | G::CalligraphyPainting => {
                        if arch == 1 { 2 } else { 3 } // Inspect / Talk & Craft gesture
                    }
                    G::DawnBreakfast
                    | G::MiddayDining
                    | G::NightMarketDining
                    | G::TeaContestSocial
                    | G::GreetingNeighbor
                    | G::HouseholdSupper
                    | G::KinSickCare
                    | G::GranaryRelief
                    | G::ForeignMerchantTrade
                    | G::MonasticSutra
                    | G::VegetarianRefectory
                    | G::WatchingTheater
                    | G::PerformingStage
                    | G::TempleWorship
                    | G::PlayingGoChess
                    | G::PlayingMusic
                    | G::BrowsingNightMarket
                    | G::SummerCoolDrink
                    | G::WinterHearthWarm => {
                        if arch == 0 || arch == 1 { 2 } else { 3 } // Polite Song greeting / ritual / cheering
                    }
                    _ => 0usize,
                }
            } else {
                // No reason to throw a full-arm greeting into the next stall.
                0usize
            };
            // Match natural walk/run ground speed by rig stature (`MOT-01` zero foot-slip!).
            let nat_walk_mps = match arch {
                0 => 1.19f32, // Lin Wan (162.5cm)
                1 => 1.27,    // Scholar Su (176cm)
                2 => 1.24,    // Merchant Zhang (171.5cm)
                3 => 1.33,    // Constable Zhan (183cm)
                _ => 1.38,    // Warlord Hu (191cm)
            };
            let nat_run_mps = match arch {
                0 => 1.84f32,
                1 => 2.04,
                2 => 2.00,
                3 => 2.10,
                _ => 2.18,
            };
            let spd = if !alive {
                0.0
            } else if attacking {
                1.24
            } else if want_run {
                (spd_mps / nat_run_mps).clamp(0.0, 2.25)
            } else if moving {
                (spd_mps / nat_walk_mps).clamp(0.0, 1.75)
            } else {
                0.92 + ((i * 13) % 9) as f32 * 0.01
            };
            let on_market_lane = jianghu_world::qinghe::on_market(rx, rz);
            let is_fleeing = sim.agents.ai_state[i] == jianghu_sim::AI_FLEE;
            let safe_clip = clamp_street_hm08_clip_for_safety(
                clip,
                arch,
                sim.combat_physics_v2_enabled && !attacking,
                is_fleeing,
                on_market_lane,
            );
            (safe_clip, want_run, spd, alive, attacking, moving)
        } else {
            // Streamed regional continent traveler (tea-sheds, villages, post-roads)
            let cycle = ((t + rig.seed_phase) * 0.14) as usize % 3;
            let clip = match cycle {
                0 => 0, // Idle_Breathing_LookAround
                1 => 3, // Talk_And_Wave / Bow / Celebrate
                _ => 2, // Thoughtful_Inspect / Warm_Bow / Strut
            };
            (clip, false, 0.92, true, false, false)
        };

        let effective_clip_key = if use_run_node { 6 } else { target_clip };
        let clip_changed = rig.active_clip != effective_clip_key;
        if clip_changed {
            rig.active_clip = effective_clip_key;
            rig.clip_time = 0.0;
        } else if speed > 0.0 {
            rig.clip_time += dt_step.seconds * speed;
        }

        use presence::expression::Demeanour;
        let state = if !alive {
            Demeanour::Fallen
        } else if attacking {
            let snap = sim.combat_physics_snapshot();
            let phase = snap
                .duelists
                .iter()
                .take(usize::from(snap.active_duelist_count))
                .find(|d| d.active && d.agent_idx == rig.sim_idx as i32)
                .map_or(rig.clip_time * 2.5, |d| {
                    f32::from(d.attack_phase_bps) / 10_000.
                });
            Demeanour::Attacking(phase)
        } else if baker == Some(rig.sim_idx) {
            Demeanour::Working {
                alarmed: sim.agents.ai_state[rig.sim_idx] == jianghu_sim::agents::AI_FLEE
                    || sim.agents.hit_flash[rig.sim_idx] > 0,
            }
        } else if !moving
            && rig.sim_idx < sim.agents.tier0_count
            && sim
                .life_sim
                .resident_for_agent(rig.sim_idx)
                .is_some_and(|r| {
                    use jianghu_sim::LiveActivityGoal as G;
                    matches!(
                        r.goal,
                        G::GreetingNeighbor
                            | G::TeaContestSocial
                            | G::PeddlingWares
                            | G::ForeignMerchantTrade
                            | G::PerformingStage
                    )
                })
        {
            Demeanour::Speaking
        } else {
            Demeanour::Rest
        };
        let mut fw = presence::expression::resident(sim.tick, &rig, state);
        let mut grip = 0.;
        if seller == Some(rig.sim_idx)
            && let Ok(mut actor) = actors.get_mut(root_ent)
        {
            (fw, grip) = actor.face(sim);
        } else if alive
            && !attacking
            && baker != Some(rig.sim_idx)
            && let Some((sku_act, sku_prog, sku_env)) = sku_anim
                .as_deref()
                .and_then(|c| c.active_for_agent(rig.sim_idx, sim.tick))
        {
            let ov = crate::sku_anim_sfx::eval_sku_facs10_overlay(sku_act.anim, sku_prog, sku_env);
            for k in 0..10 {
                fw[k] = fw[k].max(ov[k]).clamp(0.0, 1.0);
            }
        }
        apply_facs_tree(root_ent, fw, grip, &mut family);

        // Bind & drive C2 foot-pinned NLA `AnimationPlayer` + 31-region `LakeFeet` + `Hm08Gait::match_step` (`M3`).
        // Bespoke 27J rigs (`BanditRaider`, `Xiongba`, `ShaolinAbbot`, `CrimsonLady`, `Dugu`, `Jiansheng`)
        // bind their own matching embedded `AnimationGraph` so every bone channel targets the bespoke armature!
        let (graph_h, node, gait_for_rig) = if let Some((bg, bn)) = bespoke_graph {
            let n = if use_run_node && matches!(arch, 3 | 4) {
                bn[RIG_CLIP_RUN]
            } else {
                bn[target_clip.min(5)]
            };
            (bg, n, Hm08Gait::new(bn))
        } else {
            let n = if use_run_node {
                hm08_lib.runs[arch].unwrap_or(hm08_lib.nodes[arch][target_clip])
            } else {
                hm08_lib.nodes[arch][target_clip]
            };
            (
                &hm08_lib.graphs[arch],
                n,
                Hm08Gait::for_actor(&hm08_lib, arch),
            )
        };
        let npc_yaw_rate = npc_state.yaw_rate;
        let bank_roll = if moving && alive {
            (-npc_yaw_rate * 0.028 * (speed.min(1.6))).clamp(-0.10, 0.10)
        } else {
            0.0
        };
        let gaze_lead_yaw = if alive {
            (npc_yaw_rate * 0.065).clamp(-0.22, 0.22)
        } else {
            0.0
        };
        for &ent in family.iter() {
            if let Ok((pe, mut player, maybe_tr, maybe_feet)) = anim_q.get_mut(ent) {
                match maybe_tr {
                    None => {
                        let mut tr = AnimationTransitions::new();
                        let active = tr.play(&mut player, node, std::time::Duration::ZERO);
                        if alive {
                            active.repeat();
                        }
                        active.set_speed(speed);
                        active.seek_to(rig.clip_time);
                        // Persist HM08 NPC turn-banking & gaze anticipation onto `LakeFeet` so
                        // `PostUpdate::plant_lake_feet` applies them AFTER `AnimationSystems`
                        // (never overwritten by `bevy::animation::animate_targets`!).
                        let feet = if is_boss_rig {
                            footing::LakeFeet::boss(root_ent)
                        } else {
                            footing::LakeFeet::actor(root_ent)
                                .with_turn_pose(bank_roll, gaze_lead_yaw)
                        };
                        commands.entity(pe).insert((
                            AnimationGraphHandle(graph_h.clone()),
                            tr,
                            gait_for_rig,
                            feet,
                        ));
                        bound_players.insert(pe);
                    }
                    Some(mut tr) => {
                        bound_players.insert(pe);
                        if let Some(mut feet) = maybe_feet {
                            feet.set_turn_pose(bank_roll, gaze_lead_yaw);
                        }
                        if clip_changed
                            || tr.get_main_animation() != Some(node)
                            || !player.is_playing_animation(node)
                        {
                            let seek = gait_for_rig.match_step(&player, &tr, node);
                            // C1-paced smooth crossfade: crisp 0.22s for run/attack, 0.30s for walk/idle.
                            let blend_dur = if use_run_node || attacking {
                                0.22
                            } else {
                                0.30
                            };
                            let active = tr.play(
                                &mut player,
                                node,
                                std::time::Duration::from_secs_f32(blend_dur),
                            );
                            if alive {
                                active.repeat();
                            }
                            if let Some(t) = seek {
                                active.set_seek_time(t);
                                rig.clip_time = t;
                            }
                            active.set_speed(speed);
                        } else if let Some(active) = player.animation_mut(node) {
                            active.set_speed(speed);
                        }
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_npcs_and_projectiles(
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    dt_step: Res<crate::FrameSimDelta>,
    mut actor_res: ResMut<ActorMaterials>,
    cam_q: Query<(&GlobalTransform, &Projection), (With<Camera3d>, With<IsDefaultUiCamera>)>,
    mut npc_q: Query<
        (
            Entity,
            &NpcRoot,
            &mut NpcMotionSmoother,
            &mut Transform,
            &mut Visibility,
            Has<NearCameraActorCulled>,
            Has<FarDistanceActorCulled>,
            Has<LiveSong72JRigSpawned>,
            Option<&crate::chargen_v2::ResidentDnaComponent>,
            Option<&mut carried::CarrySlot>,
        ),
        (
            Without<NpcArmSwing>,
            Without<WildlingNeck>,
            Without<ProjectileVisual>,
            Without<NpcCarriedFoodBox>,
            Without<NpcLodDetail>,
            Without<NpcWindupRing>,
            Without<NpcStunHalo>,
        ),
    >,
    mut cargo_q: Query<
        &mut Transform,
        (
            With<NpcCarriedFoodBox>,
            Without<NpcRoot>,
            Without<NpcArmSwing>,
            Without<WildlingNeck>,
            Without<ProjectileVisual>,
            Without<NpcLodDetail>,
            Without<NpcWindupRing>,
            Without<NpcStunHalo>,
        ),
    >,
    mut npc_body_q: Query<(&NpcVisualBody, &mut MeshMaterial3d<StandardMaterial>)>,
    mut npc_lod_q: Query<
        (&NpcLodDetail, &mut Visibility),
        (
            Without<NpcRoot>,
            Without<NpcWindupRing>,
            Without<NpcStunHalo>,
            Without<NpcCarriedFoodBox>,
        ),
    >,
    mut npc_arm_q: Query<
        (&NpcArmSwing, &mut Transform),
        (
            Without<NpcRoot>,
            Without<WildlingNeck>,
            Without<ProjectileVisual>,
            Without<NpcCarriedFoodBox>,
        ),
    >,
    mut npc_neck_q: Query<
        (&WildlingNeck, &mut Transform),
        (
            Without<NpcRoot>,
            Without<NpcArmSwing>,
            Without<ProjectileVisual>,
            Without<NpcCarriedFoodBox>,
        ),
    >,
    mut npc_wind_q: Query<
        (&NpcWindupRing, &mut Visibility),
        (
            Without<NpcRoot>,
            Without<NpcLodDetail>,
            Without<NpcStunHalo>,
            Without<NpcCarriedFoodBox>,
        ),
    >,
    mut npc_stun_q: Query<
        (&NpcStunHalo, &mut Visibility),
        (
            Without<NpcRoot>,
            Without<NpcLodDetail>,
            Without<NpcWindupRing>,
            Without<NpcCarriedFoodBox>,
        ),
    >,
    mut proj_q: Query<
        &mut Transform,
        (
            With<ProjectileVisual>,
            Without<NpcRoot>,
            Without<NpcArmSwing>,
            Without<WildlingNeck>,
            Without<NpcCarriedFoodBox>,
        ),
    >,
    rig_72j_env: (
        Option<Res<AssetServer>>,
        Option<Res<crate::zeroclip_runtime::ZeroClipSceneCache>>,
        Query<&Children>,
        Query<(), With<NpcPrimitiveFallbackRoot>>,
    ),
    mut collapse_tracker: Local<battle_motion::CollapseTracker>,
) {
    let (asset_server, bvh_cache, children_q, fallback_root_q) = rig_72j_env;
    let sim = &sim_res.0;
    if !actor_res.rig_72j_checked
        && let Some(ref server) = asset_server
    {
        actor_res.rig_72j_checked = true;
        if verify_song_citizen_72j_rig_glb() {
            actor_res.rig_72j_scene = Some(
                server.load(GltfAssetLabel::Scene(0).from_asset(SONG_CITIZEN_72J_RIG_REL_PATH)),
            );
        }
    }
    let rig_72j_scene = actor_res.rig_72j_scene.clone();
    let allow_live_72j_tier0 = sim.agents.tier0_count <= 300;
    let t = sim.tick as f32 / 60.0;
    let (px, pz) = (m(sim.player.x_mm), m(sim.player.z_mm));
    let (zoom, cam_perspective_pos) = cam_q
        .iter()
        .next()
        .map(|(gtf, proj)| match proj {
            Projection::Orthographic(o) => (o.scale, None),
            Projection::Perspective(_) => (1.0, Some(gtf.translation())),
            _ => (1.0, None),
        })
        .unwrap_or((1.0, None));

    let yaw_alpha = NpcMotionSmoother::response(dt_step.seconds);
    if actor_res.npc_lod_tiers.len() < sim.agents.tier0_count {
        actor_res
            .npc_lod_tiers
            .resize(sim.agents.tier0_count, u8::MAX);
    }
    let mut lod_counts = [0usize; 3];
    for (
        npc_ent,
        tag,
        mut sm,
        mut tf,
        mut vis,
        is_near_culled,
        is_far_culled,
        is_live_72j,
        body,
        slot,
    ) in &mut npc_q
    {
        if allow_live_72j_tier0
            && !tag.is_wildling
            && !sm.has_hm08_rig
            && !is_live_72j
            && let Some(ref scene_h) = rig_72j_scene
        {
            if let Ok(kids) = children_q.get(npc_ent) {
                for kid in kids.iter() {
                    if fallback_root_q.contains(kid) {
                        commands.entity(kid).try_despawn();
                    }
                }
            }
            commands
                .entity(npc_ent)
                .insert((
                    LiveSong72JRigSpawned,
                    crate::chargen_v2::Live72JGaitState::with_seed_and_load(
                        sim.agents.seed_id[tag.idx],
                        0.0,
                    ),
                ))
                .with_children(|p| {
                    p.spawn((
                        WorldAssetRoot(scene_h.clone()),
                        Transform::from_rotation(Quat::from_rotation_y(
                            std::f32::consts::FRAC_PI_2,
                        )),
                        Visibility::Inherited,
                    ));
                });
            sm.has_hm08_rig = true;
        }
        let i = tag.idx;
        let (nx, nz) = (m(sim.agents.rel_x_mm[i]), m(sim.agents.rel_z_mm[i]));
        let eff_dist = ((nx - px).powi(2) + (nz - pz).powi(2)).sqrt() * zoom.max(0.9);
        // Wave-12 (`M120`): Hide distant off-horizon `NpcRoot`s (`eff_dist > 140 m`, restore
        // `< 132 m`) and skip per-frame transform/smoother updates while travelling overland.
        let hide_far = if is_far_culled {
            eff_dist > NPC_FAR_CULL_RESTORE_DIST_M
        } else {
            eff_dist > NPC_FAR_CULL_HIDE_DIST_M
        };
        if hide_far {
            if !is_far_culled {
                vis.set_if_neq(Visibility::Hidden);
                commands.entity(npc_ent).insert(FarDistanceActorCulled);
            }
            lod_counts[2] += 1;
            continue;
        } else if is_far_culled {
            commands.entity(npc_ent).remove::<FarDistanceActorCulled>();
            if !is_near_culled {
                vis.set_if_neq(Visibility::Visible);
            }
        }
        if let Some(mut slot) = slot {
            let kind = rendered_agent_prop(sim, i);
            let target = (kind != jianghu_sim::CarriedPropKind::None).then(|| {
                let moving = matches!(sim.agents.anim_state[i], ANIM_WALK | ANIM_RUN)
                    && (sim.agents.vel_x_mm[i] != 0 || sim.agents.vel_z_mm[i] != 0);
                (
                    carried::Article::Goods(kind),
                    compute_carried_prop_transform(kind, sim.agents.anim_phase[i], moving),
                )
            });
            slot.present(&mut commands, npc_ent, target, &mut cargo_q, |root, _| {
                attach_agent_prop(
                    root,
                    i,
                    kind,
                    &actor_res.carried,
                    actor_res.foodbox.as_ref(),
                );
            });
        }
        let prev_tier = actor_res
            .npc_lod_tiers
            .get(i)
            .copied()
            .filter(|&tier| tier <= 2);
        let lod_u8 = select_npc_lod_tier_hysteresis(eff_dist, prev_tier);
        if let Some(slot) = actor_res.npc_lod_tiers.get_mut(i) {
            *slot = lod_u8;
        }
        let lod = usize::from(lod_u8);
        lod_counts[lod] += 1;

        let raw_yaw = sim_yaw_rad(sim.agents.yaw_u16[i]);
        let raw_spd = ((i64::from(sim.agents.vel_x_mm[i]).pow(2)
            + i64::from(sim.agents.vel_z_mm[i]).pow(2)) as f32)
            .sqrt()
            * 0.001;
        sm.sample(raw_yaw, raw_spd, yaw_alpha);

        let phase_n = (f32::from(sim.agents.anim_phase[i]) / 65_536.0) * std::f32::consts::TAU;
        let ground_y = resolve_npc_render_y_m(sim, i);
        // Wave-12 (`M120`): Align HM08 supine sleeping strictly to `resident_is_sleeping_on_bed(i)`
        // so mid-transit or outdoor `SleepingIndoors` residents never lie flat off a real `InnBed`.
        let indoor_hm08_sleeping = sm.has_hm08_rig
            && !is_live_72j
            && sim.agents.anim_state[i] == ANIM_IDLE
            && sim.agents.vel_x_mm[i] == 0
            && sim.agents.vel_z_mm[i] == 0
            && sim.life_sim.resident_is_sleeping_on_bed(i);
        if sim.agents.ai_state[i] == AI_DEAD || sim.agents.anim_state[i] == ANIM_DEAD {
            // W16-5 (`#905 B3`): Smooth `>= 22`-tick biomechanical `CollapseFall` trajectory
            // (eliminates 1-frame instant A-pose-to-flat corpse teleport!).
            let cleared = dead_blend::resolve_fallen_npc_clear_xz(
                Vec3::new(nx, ground_y, nz),
                sm.smoothed_yaw,
                bvh_cache.as_deref(),
                &sim.scene,
            );
            let fall = collapse_tracker.sample_collapse_pose(
                i as i32,
                sim.tick,
                sim.combat_style_for_agent(i).map(|s| s.hit_react),
                sm.smoothed_yaw,
            );
            let settled_xz = Vec2::new(nx, nz)
                .lerp(Vec2::new(cleared.x, cleared.z), fall.progress_01)
                + fall.knock_xz_m * (1.0 - 0.5 * fall.progress_01);
            tf.translation = Vec3::new(
                settled_xz.x,
                (ground_y + fall.y_offset_m).max(ground_y - 0.04),
                settled_xz.y,
            );
            tf.rotation = Quat::from_rotation_y(sm.smoothed_yaw)
                * Quat::from_rotation_x(fall.pitch_rad)
                * Quat::from_rotation_z(fall.roll_rad);
        } else {
            collapse_tracker.clear(i as i32);
            if indoor_hm08_sleeping {
                // Wave-7 (`W4`) + Wave-11 (`P2.1`): Indoor HM08 residents resting on `InnBed`s recline
                // supine centered over `(nx, nz)` at idempotent mattress height (zero double-offset!).
                let floor_y = resolve_indoor_sleeper_floor_y_m(sim, i);
                let (supine_pos, supine_rot) =
                    compute_indoor_hm08_supine_pose(nx, floor_y, nz, sm.smoothed_yaw);
                tf.translation = supine_pos;
                tf.rotation = supine_rot;
            } else if sm.has_hm08_rig {
                // M39 ROOT-CAUSE FIX: Foot-pinned 27-joint HM08 Song NPCs NEVER receive artificial
                // rigid-body `bob`, `sway`, or `stride_twist`! Active combat hit-reacts are driven
                // skeletally in `PostUpdate` by `BattleMotionGraph`.
                tf.translation = Vec3::new(nx, ground_y, nz);
                tf.rotation = Quat::from_rotation_y(sm.smoothed_yaw);
            } else {
                let bob = match sim.agents.anim_state[i] {
                    ANIM_RUN if lod < 2 => {
                        phase_n.sin().abs() * if tag.is_wildling { 0.14 } else { 0.08 }
                    }
                    ANIM_WALK if lod == 0 => phase_n.sin().abs() * 0.04,
                    _ => 0.0,
                };
                let sway = if !tag.is_wildling && lod < 2 && sim.agents.anim_state[i] == ANIM_WALK {
                    phase_n.cos() * 0.032
                } else {
                    0.0
                };
                tf.translation = Vec3::new(nx, ground_y + 0.02 + bob, nz);
                if tag.is_wildling {
                    let graze_pitch = if sim.agents.anim_state[i] == ANIM_RUN {
                        phase_n.sin() * 0.08
                    } else {
                        ((t * 1.15 + i as f32 * 0.93).sin().max(0.0)) * -0.16
                    };
                    tf.rotation =
                        Quat::from_rotation_y(sm.smoothed_yaw) * Quat::from_rotation_z(graze_pitch);
                } else {
                    let stride_twist =
                        if matches!(sim.agents.anim_state[i], ANIM_WALK | ANIM_RUN) && lod == 0 {
                            phase_n.sin() * 0.06
                        } else {
                            0.0
                        };
                    let hit_recoil = sim
                        .combat_style_for_agent(i)
                        .filter(|s| s.hit_react.is_active())
                        .map(|s| {
                            let kf = battle_motion::eval_hit_react_kinematics(
                                &s.hit_react,
                                sm.smoothed_yaw,
                            );
                            (kf.chest_euler.x * 0.55, kf.chest_euler.z * 0.55)
                        })
                        .unwrap_or((0.0, 0.0));
                    let (react_pitch, react_roll, react_bob) = if sim.player.activity_target_npc
                        == Some(i as u32)
                        && sim.player.active_activity != ActivityKind::None
                    {
                        match sim.player.active_activity {
                            ActivityKind::Greeting | ActivityKind::Purchased => {
                                (0.24 * (t * 2.8).sin().abs(), 0.0, 0.0)
                            }
                            ActivityKind::Chatting => {
                                ((t * 3.8).sin() * 0.07, (t * 2.4).cos() * 0.05, 0.0)
                            }
                            ActivityKind::Humor => (
                                -0.12 + (t * 8.0).sin() * 0.06,
                                (t * 4.5).sin() * 0.05,
                                (t * 8.0).sin().abs() * 0.04,
                            ),
                            ActivityKind::Hostile | ActivityKind::Robbery => {
                                (-0.18, (t * 12.0).sin() * 0.06, 0.0)
                            }
                            ActivityKind::Entertainment => (
                                (t * 4.2).sin() * 0.06,
                                (t * 2.1).cos() * 0.06,
                                (t * 4.2).sin().abs() * 0.03,
                            ),
                            _ => (0.0, 0.0, 0.0),
                        }
                    } else {
                        (hit_recoil.0, hit_recoil.1, 0.0)
                    };
                    tf.translation.y += react_bob;
                    tf.rotation = Quat::from_rotation_y(sm.smoothed_yaw)
                        * Quat::from_euler(
                            EulerRot::YXZ,
                            stride_twist,
                            react_pitch,
                            sway + react_roll,
                        );
                }
            }
        }
        // A promoted citizen keeps its DNA fit on every update. Only
        // proxy geometry uses the original random size, including while
        // the new skin is still waiting to bind.
        tf.scale = if is_live_72j && let Some(body) = body {
            body.applied_scale
        } else {
            Vec3::splat(tag.base_scale)
        };
        // [F10] ArchViz perspective near-camera actor occlusion guard (`VIS-10`):
        // hides any Tier-0 NPC stepping within `0.15..0.90 m` of the lens so back-of-head never blocks >52% of frame.
        let hide_near = cam_perspective_pos.is_some_and(|cam_p| {
            should_hide_near_perspective_actor(cam_p, tf.translation, true, is_near_culled)
        });
        if hide_near && !is_near_culled {
            *vis = Visibility::Hidden;
            commands.entity(npc_ent).insert(NearCameraActorCulled);
        } else if !hide_near && is_near_culled {
            *vis = Visibility::Visible;
            commands.entity(npc_ent).remove::<NearCameraActorCulled>();
        }
    }
    actor_res.lod_counts = lod_counts;

    for (neck, mut tf) in &mut npc_neck_q {
        let i = neck.idx;
        let graze = if sim.agents.anim_state[i] == ANIM_RUN {
            0.12
        } else {
            ((t * 1.4 + i as f32 * 0.9).sin().max(0.0)) * -0.92
        };
        tf.rotation = Quat::from_rotation_z(graze);
    }
    for (body, mut mat_h) in &mut npc_body_q {
        let i = body.idx;
        let dead = sim.agents.ai_state[i] == AI_DEAD || sim.agents.anim_state[i] == ANIM_DEAD;
        let desired = if dead {
            &body.base_mat
        } else if sim.agents.hit_flash[i] > 0 {
            &actor_res.hit_flash
        } else if sim.agents.burn_ticks[i] > 0 && (sim.tick / 6).is_multiple_of(2) {
            &actor_res.burning
        } else if sim.agents.chill_ticks[i] > 0 {
            &actor_res.chilled
        } else {
            &body.base_mat
        };
        if mat_h.0 != *desired {
            mat_h.0 = desired.clone();
        }
    }
    let detail_cutoff_m = NPC_DETAIL_BASE_DIST_M / zoom.max(0.8);
    for (det, mut vis) in &mut npc_lod_q {
        let i = det.idx;
        let dist_m = ((m(sim.agents.rel_x_mm[i]) - px).powi(2)
            + (m(sim.agents.rel_z_mm[i]) - pz).powi(2))
        .sqrt();
        let was_visible = *vis != Visibility::Hidden;
        let show = sim.agents.ai_state[i] != AI_DEAD
            && select_npc_detail_visible_hysteresis(dist_m, detail_cutoff_m, was_visible);
        *vis = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    for (arm, mut tf) in &mut npc_arm_q {
        let w = sim.agents.attack_windup[arm.idx];
        tf.rotation = if w > 0 {
            Quat::from_rotation_y(-1.0 + (1.0 - f32::from(w) / 16.0) * 2.1)
        } else {
            Quat::IDENTITY
        };
    }
    for (ring, mut vis) in &mut npc_wind_q {
        let i = ring.idx;
        *vis = if sim.agents.ai_state[i] != AI_DEAD
            && sim.agents.attack_windup[i] > 0
            && !sim.combat_physics_snapshot().enabled
        {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    for (halo, mut vis) in &mut npc_stun_q {
        let i = halo.idx;
        *vis = if sim.agents.ai_state[i] != AI_DEAD
            && sim.agents.stun_ticks[i] > 0
            && !sim.combat_physics_snapshot().enabled
        {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }

    let mut alive_ids = Vec::with_capacity(sim.projectiles.len());
    for proj in &sim.projectiles {
        alive_ids.push(proj.id);
        let pos = Vec3::new(m(proj.x_mm), m(proj.y_mm), m(proj.z_mm));
        let rot = sim_yaw_quat(proj.yaw_u16);
        if let Some(&ent) = actor_res.active_projectiles.get(&proj.id) {
            if let Ok(mut tf) = proj_q.get_mut(ent) {
                tf.translation = pos;
                tf.rotation = if proj.kind == ProjectileKind::SnareNet {
                    let spread = 1.0 + (26.0 - f32::from(proj.ttl_ticks)) * 0.085;
                    tf.scale = Vec3::new(spread, 1.0, spread);
                    Quat::from_rotation_y(t * 9.0)
                } else {
                    rot
                };
            }
        } else {
            let ent = match proj.kind {
                ProjectileKind::ThrowingKnife => commands
                    .spawn((
                        ProjectileVisual,
                        Mesh3d(actor_res.knife_mesh.clone()),
                        MeshMaterial3d(actor_res.steel_mat.clone()),
                        Transform::from_translation(pos).with_rotation(rot),
                    ))
                    .with_children(|c| {
                        c.spawn((
                            Mesh3d(actor_res.knife_trail_mesh.clone()),
                            MeshMaterial3d(actor_res.knife_mat.clone()),
                            Transform::from_xyz(-0.24, 0.0, 0.0),
                        ));
                    })
                    .id(),
                ProjectileKind::SnareNet => commands
                    .spawn((
                        ProjectileVisual,
                        Mesh3d(actor_res.net_mesh.clone()),
                        MeshMaterial3d(actor_res.net_mat.clone()),
                        Transform::from_translation(pos).with_rotation(rot),
                    ))
                    .id(),
                ProjectileKind::LiumaiWave => commands
                    .spawn((
                        ProjectileVisual,
                        Transform::from_translation(pos).with_rotation(rot),
                        Visibility::Visible,
                    ))
                    .with_children(|w| {
                        // Crisp tilted meridian crescent energy wave (`六脉神剑 · 游龙剑气`)
                        w.spawn((
                            Mesh3d(actor_res.liumai_wave_mesh.clone()),
                            MeshMaterial3d(actor_res.liumai_wave_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(-0.22, 0.0, 0.0)
                                .with_rotation(Quat::from_rotation_x(0.28))
                                .with_scale(Vec3::new(1.18, 1.0, 1.24)),
                        ));
                        w.spawn((
                            Mesh3d(actor_res.liumai_wave_mesh.clone()),
                            MeshMaterial3d(actor_res.liumai_core_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(-0.08, 0.04, 0.0)
                                .with_rotation(Quat::from_rotation_x(-0.22))
                                .with_scale(Vec3::new(0.92, 1.0, 0.88)),
                        ));
                        w.spawn((
                            Mesh3d(actor_res.knife_trail_mesh.clone()),
                            MeshMaterial3d(actor_res.liumai_wave_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(-1.15, 0.0, 0.0)
                                .with_scale(Vec3::new(1.85, 1.4, 2.2)),
                        ));
                    })
                    .id(),
            };
            actor_res.active_projectiles.insert(proj.id, ent);
        }
    }
    actor_res.active_projectiles.retain(|id, ent| {
        if alive_ids.contains(id) {
            true
        } else {
            commands.entity(*ent).try_despawn();
            false
        }
    });
}

/// Evaluates terrain-slope forward pitch (radians) for a Northern Song warhorse by sampling
/// `SettlementScene::ground_height_mm` fore and aft (`±0.90 m`) along its heading so hooves track
/// arched bridges (Hongqiao, West Lake, creek stone bridge) smoothly without clipping or floating.
#[inline]
pub fn compute_horse_slope_pitch_rad(
    scene: &jianghu_world::SettlementScene,
    x_mm: i32,
    z_mm: i32,
    yaw_u16: u16,
) -> f32 {
    let heading_rad = (f32::from(yaw_u16) / 65_536.0) * std::f32::consts::TAU;
    let dx = (heading_rad.cos() * 900.0).round() as i32;
    let dz = (heading_rad.sin() * 900.0).round() as i32;
    let h_front = m(scene.ground_height_mm(x_mm + dx, z_mm + dz));
    let h_back = m(scene.ground_height_mm(x_mm - dx, z_mm - dz));
    ((h_front - h_back) / 1.8).atan().clamp(-0.34, 0.34)
}

/// Bind a streamed quadruped once, then apply its joint offsets and
/// drive the separate sleeved arms on human NPCs.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn sync_articulated_npc_and_creature_limbs(
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    children_q: Query<&Children>,
    name_q: Query<&Name>,
    unbound_horses: Query<(Entity, &HorseMountVisual), Without<CreatureRigBound>>,
    unbound_coach_horses: Query<
        (Entity, &crate::open_road_render::CoachDraftHorseVis),
        Without<CreatureRigBound>,
    >,
    unbound_wilds: Query<(Entity, &NpcRoot), Without<CreatureRigBound>>,
    pivot_tf_q: Query<&Transform, (Without<CreatureLimbPivot>, Without<NpcLimbArm>)>,
    mut limb_q: Query<(&CreatureLimbPivot, &mut Transform), Without<NpcLimbArm>>,
    mut npc_arm_q: Query<(&NpcLimbArm, &mut Transform), Without<CreatureLimbPivot>>,
    mut horses: Local<courser::Herd>,
) {
    let sim = &sim_res.0;
    let t = sim.tick as f32 / 60.0;

    let bind = |commands: &mut Commands, root_e, owner| {
        let mut found = false;
        for e in children_q.iter_descendants(root_e) {
            if let Ok(nm) = name_q.get(e)
                && let Some(part) = courser::joint_index(nm.as_str())
                && (part < 6 || !matches!(owner, CreatureLimbOwner::Wildling(_)))
                && let Ok(ptf) = pivot_tf_q.get(e)
            {
                commands.entity(e).insert(CreatureLimbPivot {
                    owner,
                    part,
                    rest_rot: ptf.rotation,
                });
                found = true;
            }
        }
        if found {
            commands.entity(root_e).insert(CreatureRigBound);
        }
    };
    for (root, hv) in &unbound_horses {
        bind(&mut commands, root, CreatureLimbOwner::HorseMount(hv.idx));
    }
    for (root, ch) in &unbound_coach_horses {
        bind(
            &mut commands,
            root,
            CreatureLimbOwner::CoachHorse(ch.coach_id),
        );
    }
    for (root, nr) in &unbound_wilds {
        if nr.is_wildling {
            bind(&mut commands, root, CreatureLimbOwner::Wildling(nr.idx));
        } else {
            commands.entity(root).insert(CreatureRigBound);
        }
    }
    horses.sample(sim, t);
    const STALK_OFFSETS: [f32; 4] = [0.0, std::f32::consts::PI, std::f32::consts::PI, 0.0];
    for (piv, mut tf) in &mut limb_q {
        let delta = match piv.owner {
            CreatureLimbOwner::HorseMount(id) => {
                let Some(delta) = horses.ridden(id, piv.part) else {
                    continue;
                };
                delta
            }
            CreatureLimbOwner::CoachHorse(id) => {
                let Some(delta) = horses.draft(id, piv.part) else {
                    continue;
                };
                delta
            }
            CreatureLimbOwner::Wildling(i) => {
                if i >= sim.agents.tier0_count || sim.agents.ai_state[i] == AI_DEAD {
                    continue;
                }
                let st = sim.agents.anim_state[i];
                let ph = (f32::from(sim.agents.anim_phase[i]) / 65_536.0) * std::f32::consts::TAU;
                let moving = matches!(st, ANIM_WALK | ANIM_RUN);
                let amp = if st == ANIM_RUN {
                    0.60
                } else if st == ANIM_WALK {
                    0.34
                } else {
                    0.0
                };
                let wind = f32::from(sim.agents.attack_windup[i]) / 16.0;
                match piv.part {
                    0..=3 => {
                        if wind > 0.0 {
                            let pounce = if piv.part < 2 {
                                0.58 * wind
                            } else {
                                -0.42 * wind
                            };
                            Quat::from_rotation_z(pounce)
                        } else if moving {
                            Quat::from_rotation_z(
                                (ph + STALK_OFFSETS[piv.part as usize]).sin() * amp,
                            )
                        } else {
                            Quat::IDENTITY
                        }
                    }
                    4 => {
                        let nod = if wind > 0.0 {
                            -0.24 * wind
                        } else {
                            (t * 1.6 + i as f32).sin() * 0.10
                        };
                        let look = (t * 0.9 + i as f32 * 1.7).sin() * 0.22;
                        Quat::from_euler(EulerRot::XYZ, 0.0, look, nod)
                    }
                    _ => {
                        let whip = (t * if moving { 6.5 } else { 2.8 } + i as f32).sin() * 0.36;
                        Quat::from_euler(EulerRot::XYZ, 0.0, whip, 0.15)
                    }
                }
            }
        };
        tf.rotation = piv.rest_rot * delta;
    }

    // 3. Drive smooth counter-rotating sleeved arms & social gestures on all Tier-0 Song NPCs
    for (arm, mut tf) in &mut npc_arm_q {
        let i = arm.idx;
        if i >= sim.agents.tier0_count {
            continue;
        }
        let st = sim.agents.anim_state[i];
        let ph = (f32::from(sim.agents.anim_phase[i]) / 65_536.0) * std::f32::consts::TAU;
        let wind = sim.agents.attack_windup[i];
        let reacting = sim.player.activity_target_npc == Some(i as u32)
            && sim.player.active_activity != ActivityKind::None;
        let rot = if wind > 0 && arm.side > 0.0 {
            let u = 1.0 - f32::from(wind) / 16.0;
            Quat::from_rotation_z(-0.9 + u * 2.15)
        } else if reacting {
            match sim.player.active_activity {
                ActivityKind::Greeting | ActivityKind::Purchased => {
                    // Cupped-fist bow response
                    Quat::from_euler(EulerRot::XYZ, arm.side * -0.42, 0.0, 0.82)
                }
                ActivityKind::Humor | ActivityKind::Entertainment => {
                    let clap = (t * 8.5 + arm.side).sin() * 0.35;
                    Quat::from_euler(EulerRot::XYZ, arm.side * -0.35, 0.0, 0.65 + clap)
                }
                ActivityKind::Hostile | ActivityKind::Robbery => {
                    // Raised hands defensive flinch!
                    Quat::from_euler(EulerRot::XYZ, arm.side * 0.28, 0.0, 1.42)
                }
                _ => {
                    let g = (t * 4.2 + arm.side * 1.4).sin() * 0.28;
                    Quat::from_rotation_z(0.32 + g)
                }
            }
        } else if matches!(st, ANIM_WALK | ANIM_RUN) {
            let amp = if st == ANIM_RUN { 0.68 } else { 0.36 };
            Quat::from_rotation_z(ph.sin() * arm.side * amp)
        } else {
            let sway = (t * 1.9 + i as f32 * 0.7 + arm.side).sin() * 0.07;
            Quat::from_euler(EulerRot::XYZ, arm.side * 0.06, 0.0, sway)
        };
        tf.rotation = rot;
    }
}

/// Elevated height (meters above sole `base_y`) for `HeroRimLight` (`ODY-V5`) so rim fill
/// sculpts upper shoulders/crown without scorching a bright white spot on flagstones underfoot.
pub(crate) const HERO_RIM_LIGHT_HEIGHT_M: f32 = 1.95;

/// Place the accent just past one shoulder as seen by the playing camera.
/// Turning during a slash must not swing the light across the actor's face.
fn hero_rim_position(sole: Vec3, eye: Option<Vec3>, forward: Vec3) -> Vec3 {
    let behind = eye
        .and_then(|cam| (sole - cam).with_y(0.).try_normalize())
        .unwrap_or(-forward);
    sole + Vec3::Y * HERO_RIM_LIGHT_HEIGHT_M + behind * 0.56 + behind.cross(Vec3::Y) * 0.46
}

/// Strict gate (`ODY-V6` / `PARITY-4`) delegating to W8-6A's unified
/// `CharacterWeatherGear::should_hold_umbrella` so Hero rain-umbrella visibility matches NPCs,
/// Companions, and Outer Citizens bit-for-bit (never indoors, underground, or on horseback!).
#[cfg(test)]
#[inline]
pub(crate) fn hero_can_hold_rain_umbrella(
    rain_wet: f32,
    is_indoors: bool,
    is_mounted: bool,
    in_subterranean: bool,
) -> bool {
    let rain_wetness_bps = (rain_wet.clamp(0.0, 1.0) * 10_000.0).round() as u16;
    jianghu_sim::CharacterWeatherGear::should_hold_umbrella(
        is_indoors,
        in_subterranean,
        is_mounted,
        rain_wetness_bps,
        None,
    )
}

/// Wave-8 (`PARITY-4`): Unified Hero umbrella visibility wired directly to
/// `SimWorld::player_should_hold_umbrella()` + subterranean crypt/tomb check.
#[inline]
#[must_use]
pub fn resolve_hero_umbrella_allowed(sim: &SimWorld) -> bool {
    sim.player_should_hold_umbrella() && !crate::tomb_render::is_subterranean_active(sim)
}

/// Wave-8 (`PARITY-4`): Unified Tier-0 NPC umbrella gate reading W8-6A's
/// `SimWorld::agent_should_hold_umbrella(idx)` and `AgentStore::agent_is_indoors(idx)`.
#[inline]
#[must_use]
pub fn resolve_tier0_npc_umbrella_allowed(sim: &SimWorld, agent_idx: usize) -> bool {
    if agent_idx >= sim.agents.tier0_count || sim.agents.ai_state[agent_idx] == AI_DEAD {
        return false;
    }
    if sim.life_sim.resident_for_agent(agent_idx).is_some()
        || sim.porter_carriers.iter().any(|c| c.agent_idx == agent_idx)
    {
        return sim.agent_should_hold_umbrella(agent_idx);
    }
    let is_indoors = sim.agents.agent_is_indoors(agent_idx);
    let raw_goal = sim.agents.agent_activity_goal(agent_idx);
    let effective_goal =
        if raw_goal == jianghu_sim::LiveActivityGoal::SleepingIndoors && !is_indoors {
            // Generic outdoor Tier-0 slots leave `activity_goal[i]` at default `0`.
            None
        } else {
            Some(raw_goal)
        };
    jianghu_sim::CharacterWeatherGear::should_hold_umbrella(
        is_indoors,
        false,
        false,
        sim.weather.precip_bps,
        effective_goal,
    )
}

/// Track the shoulder in the resolved shot. The art style sets light output.
pub(crate) fn sync_hero_rim_light(
    sim_res: Res<crate::SimRes>,
    view: Res<crate::framing::PlayView>,
    director: Option<Res<crate::showcase::ShowcaseDirector>>,
    mut rim_q: Query<&mut Transform, With<HeroRimLight>>,
) {
    if let Ok(mut rtf) = rim_q.single_mut() {
        let hero_fwd = sim_yaw_quat(sim_res.0.player.yaw_u16) * Vec3::X;
        rtf.translation = director
            .as_ref()
            .and_then(|d| d.shot_anchor.road_fill(&sim_res.0, view.hero.eye))
            .unwrap_or_else(|| hero_rim_position(view.hero.sole, view.hero.eye, hero_fwd));
    }
}

/// M57 + W23-5 + W25-2: Sync the three Sacred Mountain Grandmasters and parent their weapons
/// directly onto each rig's live `R_Hand` bone socket (with automatic hot-swap rebind & clean
/// portrait holstering!).
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn sync_mountain_trial_bosses(
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    mut boss_q: Query<
        (&MountainTrialBossRoot, &mut Transform, &mut Visibility),
        (
            Without<MountainTrialBossWeapon>,
            Without<MountainTrialBossRig>,
        ),
    >,
    mut weapon_q: Query<
        (
            Entity,
            &MountainTrialBossWeapon,
            &mut Transform,
            Option<&mut Visibility>,
            Option<&BossWeaponHandBound>,
        ),
        (
            Without<MountainTrialBossRoot>,
            Without<MountainTrialBossRig>,
        ),
    >,
    rig_env: (
        Query<&Children>,
        Query<&Name>,
        Query<
            (
                Entity,
                &MountainTrialBossRig,
                &Transform,
                Option<&BespokeBossRigUpgrade>,
            ),
            (
                Without<MountainTrialBossRoot>,
                Without<MountainTrialBossWeapon>,
            ),
        >,
    ),
) {
    let (children_q, names_q, rig_q) = rig_env;
    let sim = &sim_res.0;
    let t = sim.tick as f32 / 60.0;
    let hide_overworld = crate::tomb_render::is_subterranean_active(sim);
    for (root, mut btf, mut bvis) in &mut boss_q {
        if hide_overworld {
            *bvis = Visibility::Hidden;
            continue;
        }
        *bvis = Visibility::Visible;
        let b = &sim.mountain_trials.bosses[root.idx];
        if b.attack_cd_ticks >= crate::showcase::BOSS_PORTRAIT_POSE_CD_THRESHOLD {
            btf.translation = Vec3::new(m(b.x_mm), m(b.elevation_mm), m(b.z_mm));
            btf.rotation = sim_yaw_quat(b.yaw_u16);
            btf.scale = Vec3::ONE;
            continue;
        }
        let boss_style = battle_motion::resolve_mountain_boss_combat_style(sim, root.idx);
        let kf = battle_motion::evaluate_combatant_kinematics(
            &boss_style,
            sim_yaw_rad(b.yaw_u16) + std::f32::consts::FRAC_PI_2,
            t * 24.0,
        );
        let choreo_pitch = match b.domain.choreo.beat {
            jianghu_sim::wuxia_boss_gauntlet::BossChoreoBeat::GuardRecoil { .. } => 0.24,
            jianghu_sim::wuxia_boss_gauntlet::BossChoreoBeat::ClashBind { .. } => -0.08,
            _ if b.stagger_ticks > 0 => 0.22,
            _ => kf.pelvis_euler.x * 0.42,
        };
        let float_bob = if b.sparring_active {
            kf.pelvis_offset_char.y * 0.30
        } else {
            (t * 2.1 + root.idx as f32).sin() * 0.02
        };
        btf.translation = Vec3::new(m(b.x_mm), m(b.elevation_mm) + float_bob, m(b.z_mm));
        btf.rotation = sim_yaw_quat(b.yaw_u16)
            * Quat::from_euler(
                EulerRot::YXZ,
                kf.pelvis_euler.y * 0.38,
                choreo_pitch,
                kf.pelvis_euler.z * 0.42,
            );
        let scale_pulse = if b.hit_flash_ticks > 0 {
            1.10
        } else if b.phase >= 2 && b.sparring_active {
            1.12
        } else {
            1.06
        };
        btf.scale = Vec3::splat(scale_pulse);
    }

    for (w_ent, wep, mut wtf, mut wvis, bound) in &mut weapon_q {
        let b = &sim.mountain_trials.bosses[wep.idx];
        let wc = boss_weapon_class_from_family(b.kind.martial_style().profile().weapon_family);

        // Bind (or automatically re-bind after `BespokeBossRigUpgrade` GLB hot-swap!) onto live `R_Hand`.
        // Wait until any pending bespoke GLB hot-swap has applied so we never parent onto a
        // placeholder rig subtree that `WorldAssetRoot` replacement is about to despawn!
        let mut is_hand_bound = bound.is_some_and(|bnd| names_q.contains(bnd.hand_entity));
        if !is_hand_bound
            && let Some((rig_ent, _, rig_tf, maybe_upg)) =
                rig_q.iter().find(|(_, r, _, _)| r.idx == wep.idx)
            && maybe_upg.is_none_or(|u| u.applied && u.settle_frames == 0)
            && let Some(r_hand) = find_right_hand_bone(rig_ent, &children_q, &names_q)
        {
            *wtf = boss_weapon_hand_socket_transform(wc, rig_tf.scale.y);
            commands.entity(w_ent).insert((
                ChildOf(r_hand),
                BossWeaponHandBound {
                    rig_entity: rig_ent,
                    hand_entity: r_hand,
                },
            ));
            is_hand_bound = true;
        }

        if hide_overworld
            || b.hp <= 0
            || b.attack_cd_ticks >= crate::showcase::BOSS_PORTRAIT_POSE_CD_THRESHOLD
        {
            if let Some(vis) = wvis.as_deref_mut() {
                *vis = Visibility::Hidden;
            }
            continue;
        }
        if let Some(vis) = wvis.as_deref_mut() {
            *vis = Visibility::Inherited;
        }
        if is_hand_bound {
            continue;
        }
        let boss_style = battle_motion::resolve_mountain_boss_combat_style(sim, wep.idx);
        if boss_style.strike_phase.is_active() || b.sparring_active {
            let kf = battle_motion::evaluate_combatant_kinematics(
                &boss_style,
                sim_yaw_rad(b.yaw_u16) + std::f32::consts::FRAC_PI_2,
                t * 26.0,
            );
            let dir = kf.blade_dir_char.normalize_or(Vec3::Z);
            wtf.rotation = Quat::from_rotation_arc(Vec3::Y, dir);
        } else {
            wtf.rotation = Quat::from_rotation_y((t * 1.4 + wep.idx as f32).sin() * 0.08);
        }
    }
}

/// One-time clean-clone-safe upgrade state binding all 6 Houdini 22 bespoke boss & bandit rigs
/// (`Jiansheng`, `Dugu`, `Xiongba`, `ShaolinAbbot`, `CrimsonLady`, `BanditRaider`) when present on disk.
#[derive(Default)]
pub struct ApexBossRigUpgradeState {
    checked: bool,
    scenes: [Option<Handle<WorldAsset>>; BespokeRigKind::COUNT],
}

/// M80 + W16-5 + W22-5 + W23-5 + W24-4 + W25-2: Synchronizes ALL 8 Tiered Wuxia Legend Bosses,
/// all 10 `OuterBossCryptState` regional frontier bosses (`R22–R31`), performs one-time disk-checked
/// `WorldAssetRoot` hot-swaps for all 6 bespoke Houdini 22 boss/bandit rigs, and parents all 18
/// Legend + Outer boss weapons directly onto their boss rigs' live `R_Hand` bones!
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn sync_wuxia_legend_bosses(
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    asset_server: Option<Res<AssetServer>>,
    mut apex_rigs: Local<ApexBossRigUpgradeState>,
    mut collapse_tracker: Local<battle_motion::CollapseTracker>,
    mut pending_bespoke_rigs: Local<Vec<Entity>>,
    mut bespoke_rigs_q: Query<(Entity, &mut BespokeBossRigUpgrade, &mut WorldAssetRoot)>,
    mut root_q: Query<
        (&WuxiaLegendBossRoot, &mut Transform, &mut Visibility),
        (
            Without<OuterRegionBossRoot>,
            Without<WuxiaLegendBossWeapon>,
            Without<OuterRegionBossWeapon>,
            Without<WuxiaLegendBossRig>,
            Without<OuterRegionBossRig>,
        ),
    >,
    mut weapon_q: Query<
        (
            Entity,
            &WuxiaLegendBossWeapon,
            &mut Transform,
            &mut Visibility,
            Option<&BossWeaponHandBound>,
        ),
        (
            Without<WuxiaLegendBossRoot>,
            Without<OuterRegionBossRoot>,
            Without<OuterRegionBossWeapon>,
            Without<WuxiaLegendBossRig>,
            Without<OuterRegionBossRig>,
        ),
    >,
    mut outer_root_q: Query<
        (&OuterRegionBossRoot, &mut Transform, &mut Visibility),
        (
            Without<WuxiaLegendBossRoot>,
            Without<WuxiaLegendBossWeapon>,
            Without<OuterRegionBossWeapon>,
            Without<WuxiaLegendBossRig>,
            Without<OuterRegionBossRig>,
        ),
    >,
    mut outer_weapon_q: Query<
        (
            Entity,
            &OuterRegionBossWeapon,
            &mut Transform,
            &mut Visibility,
            Option<&BossWeaponHandBound>,
        ),
        (
            Without<WuxiaLegendBossRoot>,
            Without<WuxiaLegendBossWeapon>,
            Without<OuterRegionBossRoot>,
            Without<WuxiaLegendBossRig>,
            Without<OuterRegionBossRig>,
        ),
    >,
    rig_env: (
        Query<&Children>,
        Query<&Name>,
        Query<
            (Entity, &WuxiaLegendBossRig, &Transform),
            (
                Without<WuxiaLegendBossRoot>,
                Without<OuterRegionBossRoot>,
                Without<WuxiaLegendBossWeapon>,
                Without<OuterRegionBossWeapon>,
                Without<OuterRegionBossRig>,
            ),
        >,
        Query<
            (Entity, &OuterRegionBossRig, &Transform),
            (
                Without<WuxiaLegendBossRoot>,
                Without<OuterRegionBossRoot>,
                Without<WuxiaLegendBossWeapon>,
                Without<OuterRegionBossWeapon>,
                Without<WuxiaLegendBossRig>,
            ),
        >,
    ),
) {
    let (children_q, names_q, legend_rig_q, outer_rig_q) = rig_env;
    // Graceful disk-checked binding for all 6 Houdini 22 bespoke boss & bandit character GLBs!
    if !apex_rigs.checked
        && let Some(server) = asset_server.as_deref()
    {
        apex_rigs.checked = true;
        let root = crate::ktx2_runtime::active_asset_root();
        for kind in BespokeRigKind::ALL {
            if root.join(kind.rel_path()).is_file() {
                apex_rigs.scenes[kind.index()] =
                    Some(server.load(GltfAssetLabel::Scene(0).from_asset(kind.rel_path())));
            }
        }
    }
    pending_bespoke_rigs.clear();
    if apex_rigs.checked {
        for (rig_ent, mut upg, mut scene_root) in &mut bespoke_rigs_q {
            if !upg.applied {
                if let Some(ref h) = apex_rigs.scenes[upg.kind.index()] {
                    scene_root.0 = h.clone();
                    upg.settle_frames = 3;
                }
                // Mark applied whether swapped or clean-clone fallback so boss weapons bind cleanly.
                upg.applied = true;
            } else if upg.settle_frames > 0 {
                upg.settle_frames = upg.settle_frames.saturating_sub(1);
            }
            if !upg.applied || upg.settle_frames > 0 {
                pending_bespoke_rigs.push(rig_ent);
            }
        }
    }

    let sim = &sim_res.0;
    let t = sim.tick as f32 / 60.0;
    let hide_overworld = crate::tomb_render::is_subterranean_active(sim);
    for (root, mut btf, mut bvis) in &mut root_q {
        let Some(b) = sim.wuxia_gauntlet.bosses.get(root.idx) else {
            *bvis = Visibility::Hidden;
            continue;
        };
        let boss_actor_id = jianghu_sim::combat_style::BOSS_ACTOR_LEGEND - root.idx as i32;
        let sim_boss_hit = sim
            .combat_style_for_boss(jianghu_sim::combat_style::BOSS_ACTOR_LEGEND)
            .map(|s| s.hit_react);

        if hide_overworld || !b.engaged {
            *bvis = Visibility::Hidden;
            collapse_tracker.clear(boss_actor_id);
            continue;
        }
        if b.hp <= 0 {
            // W16-5 (`#905 B3`): Keep defeated Legend Boss visible through full `>= 22`-tick
            // `CollapseFall` + 12-tick ground settle instead of vanishing in 1 frame!
            let fall = collapse_tracker.sample_collapse_pose(
                boss_actor_id,
                sim.tick,
                sim_boss_hit,
                sim_yaw_rad(b.yaw_u16),
            );
            if collapse_tracker.is_animating(boss_actor_id, 12)
                || sim_boss_hit.is_some_and(|h| h.is_collapse_fall() && h.ticks_remaining > 0)
            {
                *bvis = Visibility::Visible;
                btf.translation = Vec3::new(
                    m(b.x_mm) + fall.knock_xz_m.x,
                    m(b.elevation_mm) + fall.y_offset_m,
                    m(b.z_mm) + fall.knock_xz_m.y,
                );
                btf.rotation = legend_root_rotation(sim, b.yaw_u16)
                    * Quat::from_rotation_x(fall.pitch_rad)
                    * Quat::from_rotation_z(fall.roll_rad);
                btf.scale = Vec3::splat(1.02);
            } else {
                *bvis = Visibility::Hidden;
            }
            continue;
        }
        collapse_tracker.clear(boss_actor_id);
        *bvis = Visibility::Visible;
        if b.attack_cd_ticks >= crate::showcase::BOSS_PORTRAIT_POSE_CD_THRESHOLD {
            btf.translation = Vec3::new(m(b.x_mm), m(b.elevation_mm), m(b.z_mm));
            btf.rotation = legend_root_rotation(sim, b.yaw_u16);
            btf.scale = Vec3::ONE;
            continue;
        }
        let boss_style = battle_motion::resolve_legend_boss_combat_style(sim, root.idx);
        let kf = battle_motion::evaluate_combatant_kinematics(
            &boss_style,
            sim_yaw_rad(b.yaw_u16) + std::f32::consts::FRAC_PI_2,
            t * 24.0,
        );
        let stagger_pitch = if b.deathblow_window_ticks > 0 {
            0.34 // Dramatic knee-drop execution posture!
        } else {
            match b.domain.choreo.beat {
                jianghu_sim::wuxia_boss_gauntlet::BossChoreoBeat::GuardRecoil { .. } => 0.26,
                jianghu_sim::wuxia_boss_gauntlet::BossChoreoBeat::ClashBind { .. } => -0.10,
                jianghu_sim::wuxia_boss_gauntlet::BossChoreoBeat::PhaseShiftStance => -0.06,
                _ if b.stagger_ticks > 0 => 0.22,
                _ => kf.pelvis_euler.x * 0.45,
            }
        };
        let mandala_hover = if b.kind == jianghu_sim::WuxiaLegendBossId::Jiansheng
            && b.domain.mandala_stage.is_phase3_mandala()
        {
            0.16 + (t * 2.4).sin() * 0.05
        } else {
            0.0
        };
        let sink_y = if b.deathblow_window_ticks > 0 {
            -0.22
        } else {
            kf.pelvis_offset_char.y * 0.35 + mandala_hover
        };
        btf.translation = Vec3::new(m(b.x_mm), m(b.elevation_mm) + sink_y, m(b.z_mm));
        btf.rotation = legend_root_rotation(sim, b.yaw_u16)
            * Quat::from_euler(
                EulerRot::YXZ,
                kf.pelvis_euler.y * 0.4,
                stagger_pitch,
                kf.pelvis_euler.z * 0.5,
            );
        let scale_pulse = if b.hit_flash > 0 {
            1.05
        } else if b.phase >= 3 {
            1.08
        } else {
            1.02
        };
        btf.scale = Vec3::splat(scale_pulse);
    }

    for (w_ent, wep, mut wtf, mut wvis, bound) in &mut weapon_q {
        let Some(b) = sim.wuxia_gauntlet.bosses.get(wep.idx) else {
            *wvis = Visibility::Hidden;
            continue;
        };
        let wc = boss_weapon_class_from_family(b.kind.martial_style().profile().weapon_family);

        let mut is_hand_bound = bound.is_some_and(|bnd| names_q.contains(bnd.hand_entity));
        if !is_hand_bound
            && let Some((rig_ent, _, rig_tf)) =
                legend_rig_q.iter().find(|(_, r, _)| r.idx == wep.idx)
            && !pending_bespoke_rigs.contains(&rig_ent)
            && let Some(r_hand) = find_right_hand_bone(rig_ent, &children_q, &names_q)
        {
            *wtf = boss_weapon_hand_socket_transform(wc, rig_tf.scale.y);
            commands.entity(w_ent).insert((
                ChildOf(r_hand),
                BossWeaponHandBound {
                    rig_entity: rig_ent,
                    hand_entity: r_hand,
                },
            ));
            is_hand_bound = true;
        }

        if hide_overworld
            || !b.engaged
            || b.hp <= 0
            || b.attack_cd_ticks >= crate::showcase::BOSS_PORTRAIT_POSE_CD_THRESHOLD
        {
            *wvis = Visibility::Hidden;
            continue;
        }
        *wvis = Visibility::Inherited;
        if is_hand_bound {
            continue;
        }
        let boss_style = battle_motion::resolve_legend_boss_combat_style(sim, wep.idx);
        if boss_style.strike_phase.is_active()
            || !matches!(boss_style.parry_phase, jianghu_sim::ParryPhase::None)
        {
            let kf = battle_motion::evaluate_combatant_kinematics(
                &boss_style,
                sim_yaw_rad(b.yaw_u16) + std::f32::consts::FRAC_PI_2,
                t * 28.0,
            );
            let dir = kf.blade_dir_char.normalize_or(Vec3::Z);
            wtf.rotation = Quat::from_rotation_arc(Vec3::Y, dir);
        } else {
            wtf.rotation = Quat::from_euler(
                EulerRot::YXZ,
                (t * 2.8 + wep.idx as f32).sin() * 0.24,
                0.18,
                0.30,
            );
        }
    }

    // Wave-22/23 (`W22-5`/`W23-5`): Synchronize all 10 Outer Wave 4–5B Frontier Bosses (`R22–R31`)
    // using live `BattleMotionGraph` kinematics & `ob.domain.choreo` (zero canned pivots!).
    let hero_x = m(sim.player.x_mm);
    let hero_z = m(sim.player.z_mm);
    for (root, mut btf, mut bvis) in &mut outer_root_q {
        let Some(ob) = sim.outer_bosses_crypts.bosses.get(root.idx) else {
            *bvis = Visibility::Hidden;
            continue;
        };
        let is_active = sim.outer_bosses_crypts.active_boss_idx == Some(ob.idx);
        let in_region = sim.active_region == ob.region;
        if hide_overworld || ob.defeated || ob.hp <= 0 || (!ob.engaged && !is_active && !in_region)
        {
            *bvis = Visibility::Hidden;
            continue;
        }
        *bvis = Visibility::Visible;
        let bx = m(ob.x_mm);
        let bz = m(ob.z_mm);
        let yaw = (hero_x - bx).atan2(hero_z - bz);
        let boss_style = battle_motion::resolve_outer_boss_combat_style(sim, root.idx);
        let kf = battle_motion::evaluate_combatant_kinematics(
            &boss_style,
            yaw + std::f32::consts::FRAC_PI_2,
            t * 24.0,
        );
        let choreo_pitch = match ob.domain.choreo.beat {
            jianghu_sim::wuxia_boss_gauntlet::BossChoreoBeat::GuardRecoil { .. } => 0.24,
            jianghu_sim::wuxia_boss_gauntlet::BossChoreoBeat::ClashBind { .. } => -0.09,
            _ => kf.pelvis_euler.x * 0.40,
        };
        let phase_scale = 1.02 + f32::from(ob.phase.saturating_sub(1)) * 0.05;
        let breath_y =
            kf.pelvis_offset_char.y * 0.30 + (t * 2.6 + root.idx as f32 * 0.9).sin() * 0.02;
        btf.translation = Vec3::new(bx, m(ob.elev_mm) + breath_y, bz);
        btf.rotation = Quat::from_rotation_y(yaw)
            * Quat::from_euler(
                EulerRot::YXZ,
                kf.pelvis_euler.y * 0.38,
                choreo_pitch,
                kf.pelvis_euler.z * 0.44,
            );
        btf.scale = Vec3::splat(phase_scale);
    }
    for (w_ent, wep, mut wtf, mut wvis, bound) in &mut outer_weapon_q {
        let Some(ob) = sim.outer_bosses_crypts.bosses.get(wep.idx) else {
            *wvis = Visibility::Hidden;
            continue;
        };
        let style =
            jianghu_sim::wuxia_boss_gauntlet::BossMartialStyleId::for_outer_boss_region(ob.region);
        let wc = boss_weapon_class_from_family(style.profile().weapon_family);

        let mut is_hand_bound = bound.is_some_and(|bnd| names_q.contains(bnd.hand_entity));
        if !is_hand_bound
            && let Some((rig_ent, _, rig_tf)) =
                outer_rig_q.iter().find(|(_, r, _)| r.idx == wep.idx)
            && !pending_bespoke_rigs.contains(&rig_ent)
            && let Some(r_hand) = find_right_hand_bone(rig_ent, &children_q, &names_q)
        {
            *wtf = boss_weapon_hand_socket_transform(wc, rig_tf.scale.y);
            commands.entity(w_ent).insert((
                ChildOf(r_hand),
                BossWeaponHandBound {
                    rig_entity: rig_ent,
                    hand_entity: r_hand,
                },
            ));
            is_hand_bound = true;
        }

        let is_active = sim.outer_bosses_crypts.active_boss_idx == Some(ob.idx);
        let in_region = sim.active_region == ob.region;
        if hide_overworld || ob.defeated || ob.hp <= 0 || (!ob.engaged && !is_active && !in_region)
        {
            *wvis = Visibility::Hidden;
            continue;
        }
        *wvis = Visibility::Inherited;
        if is_hand_bound {
            continue;
        }
        let bx = m(ob.x_mm);
        let bz = m(ob.z_mm);
        let yaw = (hero_x - bx).atan2(hero_z - bz);
        let boss_style = battle_motion::resolve_outer_boss_combat_style(sim, wep.idx);
        if boss_style.strike_phase.is_active()
            || !matches!(boss_style.parry_phase, jianghu_sim::ParryPhase::None)
        {
            let kf = battle_motion::evaluate_combatant_kinematics(
                &boss_style,
                yaw + std::f32::consts::FRAC_PI_2,
                t * 26.0,
            );
            let dir = kf.blade_dir_char.normalize_or(Vec3::Z);
            wtf.rotation = Quat::from_rotation_arc(Vec3::Y, dir);
        } else {
            wtf.rotation = Quat::from_euler(
                EulerRot::YXZ,
                (t * 2.4 + wep.idx as f32).sin() * 0.22,
                0.16,
                0.28,
            );
        }
    }
}

/// M81 Synchronizes active Boss-Lair Tiered Enemy Squads, Destructible Arena Cover, and Martial War Banners.
#[allow(clippy::type_complexity)]
pub fn sync_m81_squads_and_lair_props(
    sim_res: Res<crate::SimRes>,
    mut sq_q: Query<(&SquadEnemyRoot, &mut Transform, &mut Visibility)>,
    mut cov_q: Query<(&LairCoverRoot, &mut Transform, &mut Visibility), Without<SquadEnemyRoot>>,
    mut bn_q: Query<
        (&LairBannerRoot, &mut Transform, &mut Visibility),
        (Without<SquadEnemyRoot>, Without<LairCoverRoot>),
    >,
) {
    let sim = &sim_res.0;
    let hide_overworld = crate::tomb_render::is_subterranean_active(sim);
    let active_lair = sim.squads_lairs.active_lair;
    let t = sim.tick as f32 / 60.0;

    for (sq, mut tf, mut vis) in &mut sq_q {
        let g = &sim.squads_lairs.guards[sq.idx];
        if hide_overworld || active_lair != Some(g.lair_idx) || !g.awake || !g.alive() {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let tilt = if g.stagger_ticks > 0 { 0.22 } else { 0.0 };
        tf.translation = Vec3::new(m(g.x_mm), m(g.elevation_mm), m(g.z_mm));
        tf.rotation = sim_yaw_quat(g.yaw_u16) * Quat::from_rotation_x(tilt);
        tf.scale = Vec3::splat(if g.hit_flash > 0 { 1.07 } else { 1.0 });
    }

    for (cov, mut tf, mut vis) in &mut cov_q {
        let c = &sim.squads_lairs.cover[cov.idx];
        if hide_overworld || active_lair != Some(c.lair_idx) || c.broken {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        tf.translation = Vec3::new(m(c.x_mm), m(c.elevation_mm), m(c.z_mm));
    }

    for (bn, mut tf, mut vis) in &mut bn_q {
        if hide_overworld || active_lair != Some(bn.lair_idx) {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let ground_y = sim
            .squads_lairs
            .cover
            .iter()
            .find(|c| c.lair_idx == bn.lair_idx)
            .map_or(0.0, |c| m(c.elevation_mm));
        let (cx, cz, _) = jianghu_sim::WuxiaLegendBossId::from_u8(bn.lair_idx).arena_center_mm();
        tf.translation = Vec3::new(m(cx), ground_y, m(cz - 6_600));
        tf.rotation = Quat::from_rotation_y((t * 0.6).sin() * 0.04);
    }
}

fn on_long_street(s: &jianghu_sim::SimWorld) -> bool {
    s.active_region == jianghu_world::WorldRegionId::QingheTown
        && s.player.floor_level == 0
        && !s.player.on_rooftop
        && s.player.active_building.is_none()
        && jianghu_world::qinghe::long_street(s.player.x_mm, s.player.z_mm)
}

// A loaded hand is stable. Revisit the hierarchy only if a streamed
// scene has replaced it. Do not walk every child of every actor every tick.
#[derive(Component)]
pub(crate) struct BoundHand(
    Entity,
    Option<(crate::biomech_v11::SongHandPropKind, Entity)>,
);

// A scheduled meal is a destination. Only use a work pose on arrival.
// Give a carried delivery precedence over an entertainment prop. No
// substitute for a basket, tray or group of medicines at the hand socket.
fn resident_item(
    goal: jianghu_sim::LiveActivityGoal,
    carried: jianghu_sim::CarriedPropKind,
    working: bool,
    arch: u8,
) -> Option<crate::biomech_v11::SongHandPropKind> {
    use crate::biomech_v11::SongHandPropKind as Item;
    use jianghu_sim::{CarriedPropKind as Carry, LiveActivityGoal as Goal};
    if !working {
        return None;
    }
    match (goal, carried) {
        (
            _,
            Carry::LacquerFoodBox
            | Carry::HerbSatchel
            | Carry::MarketBasket
            | Carry::WaterBucketYoke
            | Carry::GrainFlourSack
            | Carry::ClothBoltRoll
            | Carry::WatchmanLanternGong
            | Carry::PeddlerPoleRack
            | Carry::PipaGuqinCase
            | Carry::CalligraphyScrollTube
            | Carry::PorcelainVaseCrate
            | Carry::IncenseBrazierTray
            | Carry::LaundryTubBasket,
        ) => None,
        (_, Carry::WineFlagon) => Some(Item::LacquerWineGourd),
        (_, Carry::ScholarFoldingFan) => Some(Item::FoldingSilkFan),
        (Goal::WhiskingTea | Goal::TeaContestSocial | Goal::SummerCoolDrink, _) => {
            Some(Item::BambooTeaWhisk)
        }
        (Goal::MonasticSutra | Goal::CalligraphyPainting, _) => Some(Item::CalligraphyScroll),
        (Goal::PerformingStage | Goal::PlayingMusic, Carry::None) => Some(Item::SongPipaLute),
        (Goal::GreetingNeighbor | Goal::PlayingGoChess, Carry::None) if arch == 1 => {
            Some(Item::FoldingSilkFan)
        }
        (Goal::CookingWok, Carry::None) => Some(Item::SongIronCleaver),
        _ => None,
    }
}

#[test]
fn qinghe_hands_agree_with_work_and_release_props_in_transit() {
    use crate::biomech_v11::SongHandPropKind as Item;
    use jianghu_sim::{CarriedPropKind as Carry, LiveActivityGoal as Goal};
    assert_eq!(
        resident_item(Goal::WhiskingTea, Carry::TeaTray, true, 2),
        Some(Item::BambooTeaWhisk)
    );
    assert_eq!(
        resident_item(Goal::WhiskingTea, Carry::TeaTray, false, 2),
        None
    );
    assert_eq!(
        resident_item(Goal::WhiskingTea, Carry::LacquerFoodBox, true, 2),
        None
    );
    assert_eq!(
        resident_item(Goal::MiddayDining, Carry::None, true, 2),
        None
    );
    assert_eq!(
        resident_item(Goal::MiddayDining, Carry::WineFlagon, true, 2),
        Some(Item::LacquerWineGourd)
    );
    assert_eq!(
        resident_item(Goal::MarketShopping, Carry::MarketBasket, true, 3),
        None
    );
}

/// M85 — Live `v11 / v12` Song Character Biomechanics, 1-DOF Gravity Prop Pendulum, `0.24 Hz`
/// Thoracic Breathing & 8 Action-Grounded Sculpted Song Hand-Prop Sockets (`AR7 64/64`).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_m85_biomech_v11_and_hand_props(
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    dt_step: Res<crate::FrameSimDelta>,
    tod: Res<crate::TimeOfDay>,
    tex: Res<crate::textures::ProceduralTextures>,
    sku_anim: Option<Res<crate::sku_anim_sfx::SkuAnimStateCache>>,
    cam_mode: Option<Res<crate::CameraMode>>,
    mut telemetry: ResMut<crate::biomech_v11::SongBiomechV11Telemetry>,
    mut npc_pendulum_by_idx: Local<Vec<(f32, Option<crate::biomech_v11::SongHandPropKind>)>>,
    mut hero_q: Query<
        (Entity, Option<&mut crate::biomech_v11::SongBiomechV11State>),
        With<PlayerSkinnedRig>,
    >,
    mut npc_q: Query<
        (
            Entity,
            &Hm08NpcRig,
            Option<&mut crate::biomech_v11::SongBiomechV11State>,
            Has<WuxiaLegendBossRig>,
            Has<OuterRegionBossRig>,
            Has<MountainTrialBossRig>,
        ),
        Without<PlayerSkinnedRig>,
    >,
    children_q: Query<&Children>,
    name_q: Query<&Name>,
    bound_q: Query<(
        Has<crate::biomech_v11::NpcHandPropsBound>,
        Option<&BoundHand>,
    )>,
    mut prop_q: Query<(
        &crate::biomech_v11::SongHandPropVisual,
        Option<&mut sleeves::lamp::HandLamp>,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    use crate::biomech_v11::{
        NpcHandPropsBound, SongBiomechV11State, SongHandPropKind, SongHandPropVisual,
        resolve_npc_hand_prop,
    };
    use jianghu_sim::{AI_DEAD, ANIM_ATTACK};

    let sim = &sim_res.0;
    let dt = dt_step.seconds.clamp(0.0, 0.05);
    let t = sim.tick as f32 / 60.0;
    let rain_wet = sim.weather.precip_bps as f32 / 10_000.0;
    let wind_gust = (sim.weather.wind_x_bps as f32 / 10_000.0) * (t * 1.4).sin() * 0.45;
    let is_night_or_fest = tod.phase >= 0.44 || sim.festivals.manual_override_ticks > 0;

    let mut solved_rigs = 0u32;
    let mut min_sole = f32::MAX;
    let mut max_pen = 0.0f32;
    let mut peak_crease = 0.0f32;
    let mut peak_codman = -1.8f32;
    let mut hero_breath_deg = 0.0f32;
    let mut mcp_splay_deg = 0.0f32;
    let mut hero_pend_rad = 0.0f32;

    // 1. Player Hero `v11/v12` biomechanics + 8-prop socketed R_Hand kit
    let p = &sim.player;
    let p_speed_mps =
        ((p.vel_x_mm as f32 * p.vel_x_mm as f32 + p.vel_z_mm as f32 * p.vel_z_mm as f32).sqrt())
            * 0.001;
    let bound = |e| bound_q.get(e).is_ok_and(|(b, _)| b);
    let attached = |root| {
        bound_q
            .get(root)
            .is_ok_and(|(_, q)| q.is_some_and(|hand| bound(hand.0)))
    };
    let merchant = sim.confectioner().map(|r| r.agent_idx);
    let hero_has_sku_cgi = sku_anim
        .as_deref()
        .is_some_and(|c| c.has_active_cgi_prop_for_protagonist(sim.tick));
    let hero_active_prop: Option<SongHandPropKind> =
        match resolve_hero_right_hand_item(sim, tod.phase, p_speed_mps, hero_has_sku_cgi) {
            HeroRightHandItem::HandProp(kind) => Some(kind),
            HeroRightHandItem::None | HeroRightHandItem::Weapon => None,
        };

    for (hero_root, maybe_bio) in &mut hero_q {
        match maybe_bio {
            Some(mut bio) => {
                hero_pend_rad = bio.step_full_body(dt, t, p_speed_mps, wind_gust);
                solved_rigs += 1;
                min_sole = min_sole.min(bio.min_sole_y_mm);
                max_pen = max_pen.max(bio.max_capsule_pen_mm);
                peak_crease = peak_crease.max(bio.last_morphs.peak_cloth_crease());
                peak_codman = peak_codman.max(bio.last_codman_deg);
                hero_breath_deg = bio.last_morphs.thoracic_breath_deg;
                mcp_splay_deg = bio.last_morphs.mean_mcp_splay_deg();
            }
            None => {
                commands
                    .entity(hero_root)
                    .insert(SongBiomechV11State::for_archetype(1, 0.0));
            }
        }

        // Socket all 8 sculpted M85 hand props onto Hero's `R_Hand` bone once
        if !attached(hero_root) {
            let mut stack = vec![hero_root];
            while let Some(ent) = stack.pop() {
                if let Ok(name) = name_q.get(ent)
                    && name.as_str() == "R_Hand"
                    && !bound(ent)
                {
                    commands.entity(hero_root).insert(BoundHand(ent, None));
                    commands
                        .entity(ent)
                        .insert(NpcHandPropsBound)
                        .with_children(|hand| {
                            for kind in SongHandPropKind::ALL {
                                let tf = kind.hand_socket_transform();
                                let lamp = kind == SongHandPropKind::SilkLotusLantern;
                                let model = if lamp {
                                    &tex.glb_hero_lantern
                                } else {
                                    &tex.glb_m85_hand_props[kind as usize]
                                };
                                let mut item = hand.spawn((
                                    SongHandPropVisual {
                                        kind,
                                        is_hero: true,
                                        owner_sim_idx: usize::MAX,
                                        base_rot: tf.rotation,
                                    },
                                    WorldAssetRoot(model.clone()),
                                    tf,
                                    Visibility::Hidden,
                                ));
                                if lamp {
                                    item.insert(sleeves::lamp::HandLamp::default());
                                }
                            }
                        });
                    break;
                }
                if let Ok(kids) = children_q.get(ent) {
                    stack.extend(kids.iter());
                }
            }
        }
    }

    // 2. All live HM08 Northern Song NPCs (`v11/v12` solver + action-grounded single hand prop)
    npc_pendulum_by_idx.clear();
    npc_pendulum_by_idx.resize(sim.agents.tier0_count, (0.0, None));
    for (root_ent, rig, maybe_bio, is_legend_boss, is_outer_boss, is_mt_boss) in &mut npc_q {
        let (alive, attacking, spd_mps, resident) = if rig.sim_idx < sim.agents.tier0_count {
            let i = rig.sim_idx;
            let alive = sim.agents.ai_state[i] != AI_DEAD;
            let attacking = sim.agents.anim_state[i] == ANIM_ATTACK;
            let spd_sq =
                i64::from(sim.agents.vel_x_mm[i]).pow(2) + i64::from(sim.agents.vel_z_mm[i]).pow(2);
            let spd_mps = (spd_sq as f32).sqrt() * 0.001;
            (
                alive,
                attacking,
                spd_mps,
                sim.life_sim.resident_for_agent(i),
            )
        } else {
            (true, false, 0.0, None)
        };

        let pend = match maybe_bio {
            Some(mut bio) => {
                let pr = bio.step_full_body(dt, t, if alive { spd_mps } else { 0.0 }, wind_gust);
                solved_rigs += 1;
                min_sole = min_sole.min(bio.min_sole_y_mm);
                max_pen = max_pen.max(bio.max_capsule_pen_mm);
                peak_crease = peak_crease.max(bio.last_morphs.peak_cloth_crease());
                peak_codman = peak_codman.max(bio.last_codman_deg);
                pr
            }
            None => {
                commands
                    .entity(root_ent)
                    .insert(SongBiomechV11State::for_archetype(
                        rig.archetype,
                        rig.seed_phase,
                    ));
                0.0
            }
        };
        let current = bound_q
            .get(root_ent)
            .ok()
            .and_then(|(_, hand)| hand)
            .filter(|hand| bound(hand.0));
        // Hide loose hand props (e.g. `LacquerWineGourd`) on indoor tavern witnesses or fleeing
        // bystanders during active Layer-A combat so startled witnesses never have gourds hover
        // detached off their open hands (`sota_vfx_10/15.png`), preserving peaceful tours 100%!
        let drop_witness_prop = sim.combat_physics_v2_enabled
            && rig.sim_idx < sim.agents.tier0_count
            && (sim.agents.ai_state[rig.sim_idx] == jianghu_sim::AI_FLEE
                || sim.agents.agent_is_indoors(rig.sim_idx));
        // Live residents own their carried item. Streamed festival extras
        // have no simulation goal and use the authored regional fallback.
        let desired = if is_legend_boss
            || is_outer_boss
            || is_mt_boss
            || merchant == Some(rig.sim_idx)
            || sim
                .agents
                .cold
                .get(&(rig.sim_idx as u32))
                .is_some_and(|a| a.is_boss)
            || !alive
            || attacking
            || opponents::fighter(sim, rig.sim_idx).is_some()
            || drop_witness_prop
        {
            None
        } else if let Some(r) = resident {
            let work_prop = resident_item(
                r.goal,
                r.carried_prop,
                r.wp_idx >= r.wp_len && r.dwell_ticks > 0,
                rig.archetype,
            );
            if work_prop.is_some() {
                work_prop
            } else if r.carried_prop == jianghu_sim::CarriedPropKind::None
                && rig.sim_idx < sim.agents.tier0_count
                && !jianghu_world::qinghe::on_market(
                    sim.agents.rel_x_mm[rig.sim_idx],
                    sim.agents.rel_z_mm[rig.sim_idx],
                )
                && resolve_tier0_npc_umbrella_allowed(sim, rig.sim_idx)
                && (rig.sim_idx.is_multiple_of(3) || rig.archetype == 0 || rig.archetype == 1)
            {
                Some(SongHandPropKind::OiledPaperUmbrella)
            } else {
                None
            }
        } else if rig.sim_idx < sim.agents.tier0_count
            && jianghu_world::qinghe::on_market(
                sim.agents.rel_x_mm[rig.sim_idx],
                sim.agents.rel_z_mm[rig.sim_idx],
            )
        {
            // No role or weather prop has a carry animation in this lane.
            None
        } else {
            let index = if rig.sim_idx == usize::MAX {
                (rig.seed_phase * 100.) as usize
            } else {
                rig.sim_idx
            };
            let (npc_is_indoors, allow_umbrella) = if rig.sim_idx < sim.agents.tier0_count {
                let i = rig.sim_idx;
                (
                    sim.agents.agent_is_indoors(i),
                    resolve_tier0_npc_umbrella_allowed(sim, i),
                )
            } else {
                (
                    false,
                    jianghu_sim::CharacterWeatherGear::should_hold_umbrella(
                        false,
                        false,
                        false,
                        sim.weather.precip_bps,
                        None,
                    ),
                )
            };
            resolve_npc_hand_prop(
                None,
                rig.archetype,
                index,
                is_night_or_fest,
                if allow_umbrella { rain_wet } else { 0.0 },
                false,
                npc_is_indoors,
            )
        };
        let npc_has_sku_cgi = sku_anim
            .as_deref()
            .is_some_and(|c| c.has_active_cgi_prop_for_agent(rig.sim_idx, sim.tick));
        let desired =
            crate::biomech_v11::yield_idle_hand_prop_during_sku_cgi(desired, npc_has_sku_cgi);
        if let Some(slot) = npc_pendulum_by_idx.get_mut(rig.sim_idx) {
            *slot = (pend, desired);
        }
        if current.and_then(|h| h.1.map(|(kind, _)| kind)) == desired {
            continue;
        }
        let hand = if let Some(old) = current {
            if let Some((_, child)) = old.1 {
                commands.entity(child).try_despawn();
            }
            old.0
        } else {
            let mut stack = vec![root_ent];
            let mut found = None;
            while let Some(ent) = stack.pop() {
                if name_q.get(ent).is_ok_and(|name| name.as_str() == "R_Hand") && !bound(ent) {
                    found = Some(ent);
                    break;
                }
                if let Ok(kids) = children_q.get(ent) {
                    stack.extend(kids.iter());
                }
            }
            let Some(ent) = found else {
                continue;
            };
            commands.entity(ent).insert(NpcHandPropsBound);
            ent
        };
        let item = desired.map(|kind| {
            let tf = kind.hand_socket_transform();
            let child = commands
                .spawn((
                    SongHandPropVisual {
                        kind,
                        is_hero: false,
                        owner_sim_idx: rig.sim_idx,
                        base_rot: tf.rotation,
                    },
                    WorldAssetRoot(tex.glb_m85_hand_props[kind as usize].clone()),
                    tf,
                    Visibility::Inherited,
                    ChildOf(hand),
                ))
                .id();
            (kind, child)
        });
        commands.entity(root_ent).insert(BoundHand(hand, item));
    }

    // 3. Drive live visibility & 1-DOF damped gravity pendulum sway on all M85 bone-socketed props
    let mut active_hand_props = 0u32;
    for (hp, lamp, mut tf, mut vis) in &mut prop_q {
        if hp.is_hero {
            let show = hero_active_prop == Some(hp.kind);
            *vis = if show {
                active_hand_props += 1;
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if let Some(mut lamp) = lamp {
                // The fitted handle stays in the palm. Only the shade
                // inherits the existing wind and acceleration signal.
                lamp.swing = hero_pend_rad;
            } else if hp.kind == SongHandPropKind::OiledPaperUmbrella {
                let is_chase = cam_mode
                    .as_deref()
                    .is_some_and(|m| *m == crate::CameraMode::ArchVizPerspective);
                *tf = hero_umbrella_transform_for_camera(
                    hp.kind.hand_socket_transform(),
                    hp.base_rot,
                    is_chase,
                );
            } else if show && hp.kind.uses_gravity_pendulum() {
                tf.rotation = hp.base_rot * Quat::from_rotation_x(hero_pend_rad);
            } else {
                tf.rotation = hp.base_rot;
            }
        } else if hp.owner_sim_idx != usize::MAX {
            if let Some(&(pend, desired)) = npc_pendulum_by_idx.get(hp.owner_sim_idx) {
                let show = desired == Some(hp.kind);
                *vis = if show {
                    active_hand_props += 1;
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                if show && hp.kind.uses_gravity_pendulum() {
                    tf.rotation = hp.base_rot * Quat::from_rotation_x(pend);
                } else {
                    tf.rotation = hp.base_rot;
                }
            }
        } else {
            // Streamed regional / festival HM08 Song citizen prop (`is_hero == false, sim_idx == usize::MAX`)
            active_hand_props += 1;
            *vis = Visibility::Inherited;
            if hp.kind.uses_gravity_pendulum() {
                let sway = (t * 1.9 + (hp.kind as u8 as f32) * 0.7).sin() * 0.11;
                tf.rotation = hp.base_rot * Quat::from_rotation_x(sway);
            }
        }
    }

    telemetry.solved_rigs = solved_rigs;
    telemetry.min_sole_y_mm = if solved_rigs > 0 { min_sole } else { 0.5 };
    telemetry.max_capsule_pen_mm = max_pen;
    telemetry.peak_cloth_crease = peak_crease;
    telemetry.mean_mcp_splay_deg = mcp_splay_deg;
    telemetry.peak_codman_deg = peak_codman;
    telemetry.hero_breath_deg = hero_breath_deg;
    telemetry.active_hand_props = active_hand_props;
}

#[cfg(test)]
#[test]
fn attachment_visibility_tracks_the_actor_across_hide_and_show() {
    use bevy::{app::TaskPoolPlugin, camera::visibility::VisibilityPlugin, mesh::MeshPlugin};

    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        AssetPlugin::default(),
        MeshPlugin,
        TransformPlugin,
        VisibilityPlugin,
    ));
    let world = app.world_mut();
    let actor = world.spawn((Transform::default(), Visibility::Hidden)).id();
    let mut children = Vec::new();
    for pivot in [
        world.spawn(MountainTrialBossWeapon { idx: 0 }).id(),
        world.spawn(WuxiaLegendBossWeapon { idx: 0 }).id(),
    ] {
        world
            .entity_mut(pivot)
            .insert((Transform::default(), ChildOf(actor)));
        assert_eq!(world.get::<Visibility>(pivot), Some(&Visibility::Inherited));
        children.push(pivot);
        children.push(
            world
                .spawn((WorldAssetRoot(default()), ChildOf(pivot)))
                .id(),
        );
        children.push(world.spawn((Mesh3d::default(), ChildOf(pivot))).id());
    }
    for visible in [false, true, false] {
        *app.world_mut().get_mut::<Visibility>(actor).unwrap() = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        app.update();
        for &entity in &children {
            assert_eq!(
                app.world()
                    .get::<InheritedVisibility>(entity)
                    .unwrap()
                    .get(),
                visible
            );
        }
    }
}

#[cfg(test)]
#[test]
fn vis10_actors_apose45_and_near_camera_visibility_range_guard() {
    let apose = APoseCalibration45::canonical();
    assert!(apose.is_valid_45deg_calibration());
    let vr = near_camera_actor_visibility_range();
    assert!(vr.start_margin.start >= 0.5 && vr.start_margin.end <= 1.1);
    assert!(vr.use_aabb);

    let cam = Vec3::new(0.0, 1.55, 0.0);
    // NPC stepping 0.30 m from [F10] lens must be hidden in perspective, never in isometric
    assert!(should_hide_near_perspective_actor(
        cam,
        Vec3::new(0.0, 0.0, -0.30),
        true,
        false
    ));
    assert!(!should_hide_near_perspective_actor(
        cam,
        Vec3::new(0.0, 0.0, -0.30),
        false,
        false
    ));
    // Actor 1.35 m away stays visible in perspective
    assert!(!should_hide_near_perspective_actor(
        cam,
        Vec3::new(0.0, 0.0, -1.35),
        true,
        false
    ));
}

#[cfg(test)]
#[test]
fn adv05_npc_lod_hysteresis_zero_flicker_on_20_threshold_crossings() {
    const {
        assert!(NPC_LOD_HYSTERESIS_FRAC >= 0.10);
    }

    // 1. 20 crossings oscillating ±4.5% across the 30 m LOD 0<->1 threshold -> 0 flicker switches
    let mut tier01 = select_npc_lod_tier_hysteresis(29.0, None);
    assert_eq!(tier01, 0);
    let mut switches_01 = 0usize;
    for step in 0..20 {
        let d = if step % 2 == 0 { 31.3 } else { 28.7 };
        let next = select_npc_lod_tier_hysteresis(d, Some(tier01));
        if next != tier01 {
            switches_01 += 1;
            tier01 = next;
        }
    }
    assert_eq!(
        switches_01, 0,
        "LOD 0<->1 oscillation inside 12% hysteresis band must have 0 flicker switches"
    );

    // Clear move past upper band transitions cleanly to LOD 1, and back below lower band to LOD 0
    assert_eq!(select_npc_lod_tier_hysteresis(33.0, Some(0)), 1);
    assert_eq!(select_npc_lod_tier_hysteresis(27.0, Some(1)), 0);

    // 2. 20 crossings oscillating ±4.5% across the 68 m LOD 1<->2 threshold -> 0 flicker switches
    let mut tier12 = select_npc_lod_tier_hysteresis(66.5, Some(1));
    assert_eq!(tier12, 1);
    let mut switches_12 = 0usize;
    for step in 0..20 {
        let d = if step % 2 == 0 { 71.0 } else { 65.0 };
        let next = select_npc_lod_tier_hysteresis(d, Some(tier12));
        if next != tier12 {
            switches_12 += 1;
            tier12 = next;
        }
    }
    assert_eq!(
        switches_12, 0,
        "LOD 1<->2 oscillation inside 12% hysteresis band must have 0 flicker switches"
    );
    assert_eq!(select_npc_lod_tier_hysteresis(74.0, Some(1)), 2);
    assert_eq!(select_npc_lod_tier_hysteresis(62.0, Some(2)), 1);

    // 3. 20 crossings oscillating ±4.5% across the 36 m NpcLodDetail cutoff -> 0 visibility flips
    let cutoff = NPC_DETAIL_BASE_DIST_M;
    let mut visible = select_npc_detail_visible_hysteresis(35.0, cutoff, true);
    assert!(visible);
    let mut detail_flips = 0usize;
    for step in 0..20 {
        let d = if step % 2 == 0 { 37.5 } else { 34.5 };
        let next = select_npc_detail_visible_hysteresis(d, cutoff, visible);
        if next != visible {
            detail_flips += 1;
            visible = next;
        }
    }
    assert_eq!(
        detail_flips, 0,
        "NpcLodDetail oscillation inside 12% hysteresis band must have 0 visibility flips"
    );
    assert!(!select_npc_detail_visible_hysteresis(39.0, cutoff, true));
    assert!(select_npc_detail_visible_hysteresis(33.0, cutoff, false));
}

#[cfg(test)]
#[test]
fn t4_warhorse_slope_pitch_climbs_hongqiao_and_west_lake_arch_bridges() {
    let mut rng = jianghu_core::RngService::new(42);
    let scene = jianghu_world::SettlementScene::build_qinghe(&mut rng);
    // Hongqiao arched stone bridge spans x in [-7_000, -1_800], z in [11_250, 20_150] (apex z = 15_700)
    let bx = -4_400;
    let bz_south_ramp = 18_200;
    let bz_north_ramp = 13_200;

    // Heading north (-Z) up the Hongqiao southern ramp pitches nose UP (> 0)
    let yaw_north = jianghu_core::fixed::atan2_u16(-1_000, 0);
    let pitch_up = compute_horse_slope_pitch_rad(&scene, bx, bz_south_ramp, yaw_north);
    assert!(
        pitch_up > 0.08 && pitch_up <= 0.34,
        "warhorse climbing Hongqiao south ramp northward must pitch nose up, got {pitch_up:.4}"
    );
    // Heading north down the Hongqiao northern ramp pitches nose DOWN (< 0)
    let pitch_down = compute_horse_slope_pitch_rad(&scene, bx, bz_north_ramp, yaw_north);
    assert!(
        (-0.34..-0.08).contains(&pitch_down),
        "warhorse descending Hongqiao north ramp must pitch nose down, got {pitch_down:.4}"
    );
    // West Lake 20.9 m Su Causeway arched bridge also pitches cleanly on approach and descent
    let lake_x = jianghu_world::linan::X;
    let lake_south = jianghu_world::linan::ARCH.south - 2_000;
    let lake_north = jianghu_world::linan::ARCH.north + 2_000;
    let lake_up = compute_horse_slope_pitch_rad(&scene, lake_x, lake_south, yaw_north);
    let lake_down = compute_horse_slope_pitch_rad(&scene, lake_x, lake_north, yaw_north);
    assert!(
        lake_up > 0.04 && lake_down < -0.04,
        "West Lake arch bridge must pitch up/down smoothly (up={lake_up:.4}, down={lake_down:.4})"
    );
    // Flat street yields near-zero slope pitch
    let pitch_flat = compute_horse_slope_pitch_rad(&scene, 0, -20_000, yaw_north);
    assert!(
        pitch_flat.abs() < 0.02,
        "flat Qinghe street must keep warhorse level, got {pitch_flat:.4}"
    );
}

#[cfg(test)]
#[test]
fn t3_coach_draft_horse_trots_with_wheel_phase_and_binds_limbs() {
    // At this phase FL and BR swing opposite FR and BL.
    let phase = 10_922u16; // One sixth of the continuous wheel cycle.
    let fl = eval_coach_draft_horse_limb_delta(phase, 0, 0);
    let fr = eval_coach_draft_horse_limb_delta(phase, 1, 0);
    let bl = eval_coach_draft_horse_limb_delta(phase, 2, 0);
    let br = eval_coach_draft_horse_limb_delta(phase, 3, 0);
    let neck = eval_coach_draft_horse_limb_delta(phase, 4, 0);
    let tail = eval_coach_draft_horse_limb_delta(phase, 5, 0);

    assert!(fl.angle_between(Quat::IDENTITY) > 0.25);
    assert!(
        fl.abs_diff_eq(br, 1e-4),
        "FL and BR must move in diagonal sync (fl={fl:?}, br={br:?})"
    );
    assert!(
        fr.abs_diff_eq(bl, 1e-4),
        "FR and BL must move in diagonal sync (fr={fr:?}, bl={bl:?})"
    );
    assert!(
        fl.angle_between(fr) > 0.50,
        "left and right forelegs must swing in opposite trot phase"
    );
    assert!(neck.is_finite() && tail.is_finite());

    // Headless ECS check: CoachDraftHorseVis binds CreatureLimbPivot::owner = CoachHorse(id)
    let mut world = World::new();
    let sim = jianghu_sim::SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
    world.insert_resource(crate::SimRes(sim));
    let root = world
        .spawn((
            crate::open_road_render::CoachDraftHorseVis { coach_id: 0 },
            Transform::IDENTITY,
        ))
        .with_children(|p| {
            p.spawn((Name::new("leg_fl"), Transform::IDENTITY));
            p.spawn((Name::new("leg_fr"), Transform::IDENTITY));
            p.spawn((Name::new("neck_head"), Transform::IDENTITY));
        })
        .id();
    world
        .run_system_cached(sync_articulated_npc_and_creature_limbs)
        .expect("bind coach draft horse limbs");
    assert!(world.entity(root).contains::<CreatureRigBound>());
    let bound_count = world
        .query::<&CreatureLimbPivot>()
        .iter(&world)
        .filter(|p| p.owner == CreatureLimbOwner::CoachHorse(0))
        .count();
    assert_eq!(bound_count, 3, "all 3 named coach-horse joints must bind");
}

/// Returns the active subterranean floor elevation (`mm`) whenever the player is inside
/// either an M88 Underground Tomb (`TOMB_FLOOR_Y_MM = -18.0 m`) or an M106 Outer Secret
/// Crypt (`crypt.floor_elev_mm`, e.g. `-5.0 m` beneath Jingdezhen Kiln).
#[inline]
pub(crate) fn active_subterranean_floor_mm(sim: &jianghu_sim::SimWorld) -> Option<i32> {
    if sim.active_tomb.active_inside {
        Some(jianghu_world::TOMB_FLOOR_Y_MM)
    } else {
        sim.outer_bosses_crypts.active_crypt_idx.map(|idx| {
            sim.outer_bosses_crypts
                .crypts
                .get(usize::from(idx))
                .map_or(jianghu_world::TOMB_FLOOR_Y_MM, |c| c.floor_elev_mm)
        })
    }
}

/// The visual root rises this far at the apex. Camera blocking needs
/// the same envelope from take-off to landing.
pub(crate) const ULTIMATE_LIFT_M: f32 = 1.18;

/// Resolves the hero's rendered base elevation (`m`): uses `player.elevation_mm` directly while
/// inside any subterranean space (M88 Tomb or M106 Outer Secret Crypt) so surface terrain
/// height never clamps the subterranean hero upward through the ceiling.
#[inline]
pub(crate) fn resolve_player_render_base_y_m(sim: &jianghu_sim::SimWorld) -> f32 {
    let p = &sim.player;
    if crate::tomb_render::is_subterranean_active(sim) {
        m(p.elevation_mm)
    } else {
        m(p.elevation_mm
            .max(sim.scene.ground_height_mm(p.x_mm, p.z_mm)))
    }
}

#[cfg(test)]
#[test]
fn t4_subterranean_outer_crypt_unifies_player_y_and_floor_elevation() {
    use jianghu_sim::{PlayerIntent, sim::OuterBossCryptIntent};
    use jianghu_world::{TOMB_FLOOR_Y_MM, WorldRegionId};

    let mut sim = jianghu_sim::SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
    assert_eq!(active_subterranean_floor_mm(&sim), None);

    // Travel to JingdezhenKiln (+4.6 m surface), discover & enter its M106 secret crypt (-5.0 m floor)
    sim.travel_to_region(WorldRegionId::JingdezhenKiln);
    let crypt_idx = sim
        .outer_bosses_crypts
        .index_for_region(WorldRegionId::JingdezhenKiln)
        .expect("JingdezhenKiln M106 crypt entry");
    sim.step(PlayerIntent {
        outer_boss_crypt_action: Some(OuterBossCryptIntent::DiscoverCrypt(crypt_idx)),
        ..Default::default()
    });
    sim.step(PlayerIntent {
        outer_boss_crypt_action: Some(OuterBossCryptIntent::EnterCrypt(crypt_idx)),
        ..Default::default()
    });

    let crypt = &sim.outer_bosses_crypts.crypts[usize::from(crypt_idx)];
    assert!(crate::tomb_render::is_subterranean_active(&sim));
    assert!(!sim.active_tomb.active_inside);
    assert_eq!(
        active_subterranean_floor_mm(&sim),
        Some(crypt.floor_elev_mm),
        "M106 outer crypt must report its own subterranean floor_elev_mm"
    );
    assert!(
        crypt.floor_elev_mm < 0,
        "Jingdezhen M106 crypt floor must be subterranean (got {} mm)",
        crypt.floor_elev_mm
    );
    let base_y_m = resolve_player_render_base_y_m(&sim);
    let expected_y_m = m(crypt.floor_elev_mm);
    assert!(
        (base_y_m - expected_y_m).abs() < 1e-4,
        "Hero Y inside M106 crypt must stay at crypt floor {expected_y_m:.3} m instead of clamping to surface terrain, got {base_y_m:.3} m"
    );

    // Exiting crypt restores overworld grounding; M88 tomb uses TOMB_FLOOR_Y_MM (-18.0 m)
    sim.step(PlayerIntent {
        outer_boss_crypt_action: Some(OuterBossCryptIntent::ExitCrypt),
        ..Default::default()
    });
    assert_eq!(active_subterranean_floor_mm(&sim), None);
    sim.active_tomb.active_inside = true;
    assert_eq!(active_subterranean_floor_mm(&sim), Some(TOMB_FLOOR_Y_MM));
}

/// Computes socketed `NpcRoot`-local transform (`+X` forward, `+Y` up, `+Z` right) for all 9
/// `CarriedPropKind` variants (`N3` + Wave-7 `W4`), preserving steady tray/yoke balance & stride sway.
#[must_use]
pub fn compute_carried_prop_transform(
    kind: jianghu_sim::CarriedPropKind,
    anim_phase_u16: u16,
    moving: bool,
) -> Transform {
    use jianghu_sim::CarriedPropKind as K;
    let phase_n = (f32::from(anim_phase_u16) / 65_536.0) * std::f32::consts::TAU;
    let swing = if moving { phase_n.sin() * 0.14 } else { 0.0 };
    let bob2 = if moving {
        (phase_n * 2.0).cos().abs()
    } else {
        0.0
    };
    match kind {
        K::LacquerFoodBox => {
            Transform::from_xyz(0.22 + swing * 0.16, 0.58 + swing.abs() * 0.04, 0.36)
                .with_rotation(Quat::from_rotation_z(-swing * 0.45))
                .with_scale(Vec3::splat(1.06))
        }
        K::MarketBasket => {
            Transform::from_xyz(0.20 + swing * 0.14, 0.62 + swing.abs() * 0.03, 0.35)
                .with_rotation(Quat::from_rotation_z(-swing * 0.38))
        }
        K::TeaTray => Transform::from_xyz(0.38, 0.96 + bob2 * 0.014, 0.0)
            .with_rotation(Quat::from_rotation_x(swing * 0.04)),
        K::WineFlagon => {
            Transform::from_xyz(0.20 - swing * 0.12, 0.74 + swing.abs() * 0.025, -0.34)
                .with_rotation(Quat::from_euler(
                    EulerRot::XYZ,
                    0.08,
                    0.0,
                    0.12 + swing * 0.24,
                ))
        }
        K::HerbSatchel => Transform::from_xyz(-0.26, 1.06 + bob2 * 0.020, 0.0)
            .with_rotation(Quat::from_euler(EulerRot::XYZ, swing * 0.05, 0.0, -0.08)),
        K::WaterBucketYoke | K::PeddlerPoleRack => crate::open_road_render::pannier::mount(),
        K::GrainFlourSack => Transform::from_xyz(-0.18, 1.42 + bob2 * 0.018, -0.22).with_rotation(
            Quat::from_euler(EulerRot::XYZ, 0.12, 0.10, -0.26 + swing * 0.08),
        ),
        K::ClothBoltRoll => {
            // ODY-V15 + W25-2: Tucked fore-and-aft (`+X` forward) cleanly outside right forearm (`+Z = 0.23`).
            Transform::from_xyz(0.08 + swing * 0.04, 1.00 + bob2 * 0.015, 0.23).with_rotation(
                Quat::from_euler(EulerRot::XYZ, 0.06, 0.06, -1.48 + swing * 0.08),
            )
        }
        K::WatchmanLanternGong => Transform::from_xyz(0.30, 0.98 + bob2 * 0.014, 0.0)
            .with_rotation(Quat::from_euler(
                EulerRot::XYZ,
                swing * 0.06,
                0.0,
                -swing * 0.20,
            )),
        K::PipaGuqinCase => Transform::from_xyz(-0.24, 1.08 + bob2 * 0.016, -0.02).with_rotation(
            Quat::from_euler(EulerRot::XYZ, 0.42 + swing * 0.05, 0.06, -0.10),
        ),
        K::CalligraphyScrollTube => {
            Transform::from_xyz(0.10 + swing * 0.04, 1.00 + bob2 * 0.014, -0.28).with_rotation(
                Quat::from_euler(EulerRot::XYZ, -0.08, -0.06, -1.42 + swing * 0.08),
            )
        }
        K::PorcelainVaseCrate => Transform::from_xyz(0.38, 0.92 + bob2 * 0.014, 0.0).with_rotation(
            Quat::from_euler(EulerRot::XYZ, swing * 0.03, 0.0, -swing * 0.06),
        ),
        K::IncenseBrazierTray => Transform::from_xyz(0.38, 0.96 + bob2 * 0.014, 0.0)
            .with_rotation(Quat::from_rotation_x(swing * 0.03)),
        K::LaundryTubBasket => {
            Transform::from_xyz(0.16 + swing * 0.04, 0.90 + bob2 * 0.014, -0.32).with_rotation(
                Quat::from_euler(EulerRot::XYZ, 0.14, 0.0, -0.10 + swing * 0.08),
            )
        }
        K::ScholarFoldingFan => {
            Transform::from_xyz(0.28 + swing * 0.08, 1.06 + swing.abs() * 0.025, 0.29)
                .with_rotation(Quat::from_euler(
                    EulerRot::XYZ,
                    -0.32 + swing * 0.16,
                    0.35,
                    -0.25 + swing * 0.26,
                ))
        }
        K::None => Transform::IDENTITY,
    }
}

/// Computes the Protagonist's seasonal & regional Northern Song uniform PBR palette (`VAR-4`),
/// blending `HeroUniformId::palette()` with calibrated `SeasonalAttirePalette` natural Song dyes.
#[must_use]
pub fn compute_hero_seasonal_palette(
    uniform: jianghu_core::HeroUniformId,
    attire: crate::chargen_v2::SeasonalAttireMode,
    region_id: u8,
) -> ([f32; 3], [f32; 3], [f32; 3], [f32; 3], f32) {
    let (coat, cloak, sash, trim) = if uniform == jianghu_core::HeroUniformId::SixDoorsFeiyu {
        // The fitted tunic and the fallback share the current Feiyu
        // vermilion brocade, darker mantle and burnished gold accents.
        (
            [0.73, 0.145, 0.108],
            [0.52, 0.086, 0.108],
            [0.85, 0.63, 0.29],
            [0.85, 0.63, 0.29],
        )
    } else {
        uniform.palette()
    };
    if attire == crate::chargen_v2::SeasonalAttireMode::Standard {
        let base_rough = if uniform == jianghu_core::HeroUniformId::SixDoorsFeiyu {
            0.58
        } else {
            0.68
        };
        return (coat, cloak, sash, trim, base_rough);
    }
    let hero_dna = jianghu_core::ResidentDNA::from_seed_with_options(
        0x504E_4748_u64,
        0,
        region_id,
        jianghu_core::SongSocialClass::Scholar,
        jianghu_core::GenderPresentation::Masculine,
        24,
        jianghu_core::resident_dna::SynthesisOptions::historical_song_strict(),
    );
    let pal = match attire {
        crate::chargen_v2::SeasonalAttireMode::WinterCloak => {
            jianghu_core::resident_dna::winter_cloak_palette(&hero_dna)
        }
        crate::chargen_v2::SeasonalAttireMode::SummerGauze => {
            jianghu_core::resident_dna::summer_gauze_palette(&hero_dna)
        }
        crate::chargen_v2::SeasonalAttireMode::WorkTunic => {
            jianghu_core::resident_dna::work_tunic_palette(&hero_dna)
        }
        crate::chargen_v2::SeasonalAttireMode::Standard => unreachable!(),
    };
    let mix_rgb = |base: [f32; 3], srgb: [u8; 3], w: f32| -> [f32; 3] {
        [
            (base[0] * (1.0 - w) + (f32::from(srgb[0]) / 255.0) * w).clamp(0.06, 0.92),
            (base[1] * (1.0 - w) + (f32::from(srgb[1]) / 255.0) * w).clamp(0.06, 0.92),
            (base[2] * (1.0 - w) + (f32::from(srgb[2]) / 255.0) * w).clamp(0.06, 0.92),
        ]
    };
    let out_coat = mix_rgb(coat, pal.primary_pigment.srgb, 0.36);
    let out_cloak = mix_rgb(cloak, pal.primary_pigment.srgb, 0.62);
    let out_sash = mix_rgb(sash, pal.regional_accent.srgb, 0.45);
    let out_trim = mix_rgb(trim, pal.trim_pigment.srgb, 0.48);
    let rough = (f32::from(pal.roughness_bps) / 10_000.0).clamp(0.24, 0.94);
    (out_coat, out_cloak, out_sash, out_trim, rough)
}

/// Attaches the sculpted multi-part Northern Song mesh hierarchy for a single `CarriedPropKind`
/// onto `root` (reused across Qinghe `NpcRoot`s and all 18 outer macro-cities in `wave1_render`).
pub fn spawn_carried_prop_geometry(
    root: &mut EntityCommands,
    kind: jianghu_sim::CarriedPropKind,
    pal: &CarriedPropPalette,
    foodbox_glb: Option<Handle<WorldAsset>>,
) {
    use jianghu_sim::CarriedPropKind as K;
    match kind {
        K::LacquerFoodBox => {
            // 1. `朱漆食盒` — 3-tier cinnabar-and-gold takeout delivery box at right hand
            if let Some(glb) = foodbox_glb {
                root.insert(WorldAssetRoot(glb));
            } else {
                root.with_children(|fb| {
                    for tier in 0..3usize {
                        fb.spawn((
                            Mesh3d(pal.cyl.clone()),
                            MeshMaterial3d(pal.lacquer_mat.clone()),
                            Transform::from_xyz(0.0, -0.08 + tier as f32 * 0.075, 0.0)
                                .with_scale(Vec3::new(0.115, 0.068, 0.115)),
                        ));
                    }
                    fb.spawn((
                        Mesh3d(pal.torus_arch.clone()),
                        MeshMaterial3d(pal.gold_mat.clone()),
                        Transform::from_xyz(0.0, 0.11, 0.0)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                    ));
                });
            }
        }
        K::MarketBasket => {
            // 2. `竹编菜篮` — woven bamboo basket with arched bail & fresh produce
            root.with_children(|bk| {
                bk.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.bamboo_mat.clone()),
                    Transform::from_xyz(0.0, -0.05, 0.0).with_scale(Vec3::new(0.135, 0.14, 0.115)),
                ));
                bk.spawn((
                    Mesh3d(pal.torus_rim.clone()),
                    MeshMaterial3d(pal.dark_wood_mat.clone()),
                    Transform::from_xyz(0.0, 0.02, 0.0).with_scale(Vec3::new(1.0, 1.0, 0.86)),
                ));
                bk.spawn((
                    Mesh3d(pal.torus_arch.clone()),
                    MeshMaterial3d(pal.bamboo_mat.clone()),
                    Transform::from_xyz(0.0, 0.03, 0.0)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(1.0, 1.05, 1.0)),
                ));
                for dx in [-0.042f32, 0.044] {
                    bk.spawn((
                        Mesh3d(pal.sphere.clone()),
                        MeshMaterial3d(pal.peach_mat.clone()),
                        Transform::from_xyz(dx, 0.025, 0.022).with_scale(Vec3::splat(0.040)),
                    ));
                }
                bk.spawn((
                    Mesh3d(pal.sphere.clone()),
                    MeshMaterial3d(pal.herb_green_mat.clone()),
                    Transform::from_xyz(-0.015, 0.030, -0.028)
                        .with_scale(Vec3::new(0.060, 0.042, 0.050)),
                ));
            });
        }
        K::TeaTray => {
            // 3. `建盏茶盘` — dark-lacquer serving tray with celadon teapot & 2 Jianzhan cups
            root.with_children(|tr| {
                tr.spawn((
                    Mesh3d(pal.cube.clone()),
                    MeshMaterial3d(pal.dark_wood_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(0.25, 0.020, 0.35)),
                ));
                tr.spawn((
                    Mesh3d(pal.cube.clone()),
                    MeshMaterial3d(pal.lacquer_mat.clone()),
                    Transform::from_xyz(0.0, 0.008, 0.0).with_scale(Vec3::new(0.264, 0.015, 0.364)),
                ));
                tr.spawn((
                    Mesh3d(pal.sphere.clone()),
                    MeshMaterial3d(pal.celadon_mat.clone()),
                    Transform::from_xyz(0.02, 0.068, -0.07)
                        .with_scale(Vec3::new(0.058, 0.070, 0.058)),
                ));
                tr.spawn((
                    Mesh3d(pal.sphere.clone()),
                    MeshMaterial3d(pal.gold_mat.clone()),
                    Transform::from_xyz(0.02, 0.136, -0.07).with_scale(Vec3::splat(0.016)),
                ));
                tr.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.celadon_mat.clone()),
                    Transform::from_xyz(0.074, 0.084, -0.07)
                        .with_rotation(Quat::from_rotation_z(-0.72))
                        .with_scale(Vec3::new(0.011, 0.065, 0.011)),
                ));
                for &(cx, cz) in &[(-0.032f32, 0.055f32), (0.038, 0.115)] {
                    tr.spawn((
                        Mesh3d(pal.cyl.clone()),
                        MeshMaterial3d(pal.celadon_mat.clone()),
                        Transform::from_xyz(cx, 0.035, cz)
                            .with_scale(Vec3::new(0.030, 0.044, 0.030)),
                    ));
                }
            });
        }
        K::WineFlagon => {
            // 4. `泥封酒坛` — glazed stoneware jar with crimson clay-seal cloth cap & cord
            root.with_children(|wf| {
                wf.spawn((
                    Mesh3d(pal.sphere.clone()),
                    MeshMaterial3d(pal.stoneware_mat.clone()),
                    Transform::from_xyz(0.0, -0.03, 0.0).with_scale(Vec3::new(0.118, 0.148, 0.118)),
                ));
                wf.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.stoneware_mat.clone()),
                    Transform::from_xyz(0.0, 0.102, 0.0).with_scale(Vec3::new(0.054, 0.052, 0.054)),
                ));
                wf.spawn((
                    Mesh3d(pal.sphere.clone()),
                    MeshMaterial3d(pal.lacquer_mat.clone()),
                    Transform::from_xyz(0.0, 0.135, 0.0).with_scale(Vec3::new(0.072, 0.030, 0.072)),
                ));
                wf.spawn((
                    Mesh3d(pal.torus_rim.clone()),
                    MeshMaterial3d(pal.gold_mat.clone()),
                    Transform::from_xyz(0.0, 0.105, 0.0).with_scale(Vec3::splat(0.50)),
                ));
            });
        }
        K::HerbSatchel => {
            // 5. `采药竹篓` — woven bamboo back-pannier with shoulder straps & herbs
            root.with_children(|hs| {
                hs.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.bamboo_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(0.132, 0.33, 0.152)),
                ));
                hs.spawn((
                    Mesh3d(pal.torus_rim.clone()),
                    MeshMaterial3d(pal.dark_wood_mat.clone()),
                    Transform::from_xyz(0.0, 0.165, 0.0).with_scale(Vec3::new(1.04, 1.0, 1.16)),
                ));
                for sz in [-0.105f32, 0.105] {
                    hs.spawn((
                        Mesh3d(pal.cube.clone()),
                        MeshMaterial3d(pal.dark_wood_mat.clone()),
                        Transform::from_xyz(0.108, 0.035, sz)
                            .with_rotation(Quat::from_rotation_z(0.26))
                            .with_scale(Vec3::new(0.17, 0.27, 0.024)),
                    ));
                }
                hs.spawn((
                    Mesh3d(pal.sphere.clone()),
                    MeshMaterial3d(pal.herb_green_mat.clone()),
                    Transform::from_xyz(-0.01, 0.195, -0.025)
                        .with_scale(Vec3::new(0.086, 0.066, 0.092)),
                ));
                hs.spawn((
                    Mesh3d(pal.sphere.clone()),
                    MeshMaterial3d(pal.bamboo_mat.clone()),
                    Transform::from_xyz(0.02, 0.205, 0.058).with_scale(Vec3::splat(0.044)),
                ));
            });
        }
        K::WaterBucketYoke | K::PeddlerPoleRack => {
            pal.fittings.attach(root, kind == K::PeddlerPoleRack)
        }
        K::GrainFlourSack => {
            // 7. `粮袋面囊` — hoisted plump burlap grain/flour sack slung over shoulder with red granary seal
            root.with_children(|sk| {
                sk.spawn((
                    Mesh3d(pal.sphere.clone()),
                    MeshMaterial3d(pal.burlap_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(0.42, 0.28, 0.30)),
                ));
                sk.spawn((
                    Mesh3d(pal.sphere.clone()),
                    MeshMaterial3d(pal.burlap_mat.clone()),
                    Transform::from_xyz(-0.14, -0.05, -0.02)
                        .with_scale(Vec3::new(0.32, 0.24, 0.26)),
                ));
                // Hemp cinch cord around sack neck
                sk.spawn((
                    Mesh3d(pal.torus_rim.clone()),
                    MeshMaterial3d(pal.dark_wood_mat.clone()),
                    Transform::from_xyz(0.18, 0.04, 0.0)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::splat(0.54)),
                ));
                // Tied burlap top-ear ruffle
                sk.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.burlap_mat.clone()),
                    Transform::from_xyz(0.23, 0.05, 0.0)
                        .with_rotation(Quat::from_rotation_z(-1.32))
                        .with_scale(Vec3::new(0.09, 0.08, 0.09)),
                ));
                // Crimson Song granary inspection seal strip
                sk.spawn((
                    Mesh3d(pal.cube.clone()),
                    MeshMaterial3d(pal.lacquer_mat.clone()),
                    Transform::from_xyz(0.02, 0.135, 0.04)
                        .with_scale(Vec3::new(0.14, 0.018, 0.055)),
                ));
            });
        }
        K::ClothBoltRoll => {
            // 8. `宋锦布卷` — compact rolled Northern Song indigo silk bolt tucked cleanly under forearm (`ODY-V15`)
            root.with_children(|cb| {
                // Main wound silk brocade bolt (`r = 0.095` scale)
                cb.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.silk_indigo_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(0.095, 0.44, 0.095)),
                ));
                // Protruding turned dark-wood winding spindle core
                cb.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.dark_wood_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(0.032, 0.50, 0.032)),
                ));
                // Twin gilded silk-guild binding ribbons
                for ry in [-0.11f32, 0.11] {
                    cb.spawn((
                        Mesh3d(pal.torus_rim.clone()),
                        MeshMaterial3d(pal.gold_mat.clone()),
                        Transform::from_xyz(0.0, ry, 0.0).with_scale(Vec3::splat(0.41)),
                    ));
                }
                // Folded crimson-trimmed silk brocade edge flap
                cb.spawn((
                    Mesh3d(pal.cube.clone()),
                    MeshMaterial3d(pal.lacquer_mat.clone()),
                    Transform::from_xyz(0.048, 0.0, 0.010)
                        .with_scale(Vec3::new(0.014, 0.34, 0.046)),
                ));
            });
        }
        K::WatchmanLanternGong => {
            // 9. `更夫灯锣` — Northern Song night-watchman glowing oiled-paper lantern + burnished brass gong
            root.with_children(|wg| {
                // Right-side lantern bamboo suspension handle
                wg.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.bamboo_mat.clone()),
                    Transform::from_xyz(0.08, 0.24, 0.24)
                        .with_rotation(Quat::from_rotation_z(-1.18))
                        .with_scale(Vec3::new(0.022, 0.34, 0.022)),
                ));
                // Warm emissive oiled-paper watchman lantern globe (`NotShadowCaster` prevents shadow blob!)
                wg.spawn((
                    Mesh3d(pal.sphere.clone()),
                    MeshMaterial3d(pal.lantern_glow_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.20, 0.08, 0.24).with_scale(Vec3::new(0.16, 0.22, 0.16)),
                ));
                // Dark-wood lantern crown & base caps
                for ly in [0.19f32, -0.03] {
                    wg.spawn((
                        Mesh3d(pal.cyl.clone()),
                        MeshMaterial3d(pal.dark_wood_mat.clone()),
                        Transform::from_xyz(0.20, ly, 0.24)
                            .with_scale(Vec3::new(0.11, 0.024, 0.11)),
                    ));
                }
                // Crimson bottom tassel
                wg.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.lacquer_mat.clone()),
                    Transform::from_xyz(0.20, -0.09, 0.24)
                        .with_scale(Vec3::new(0.024, 0.10, 0.024)),
                ));
                // Left-side burnished brass watchman gong (`铜锣`)
                wg.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.gold_mat.clone()),
                    Transform::from_xyz(0.04, 0.02, -0.26)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(0.26, 0.026, 0.26)),
                ));
                // Raised central brass boss
                wg.spawn((
                    Mesh3d(pal.sphere.clone()),
                    MeshMaterial3d(pal.gold_mat.clone()),
                    Transform::from_xyz(0.06, 0.02, -0.26)
                        .with_scale(Vec3::new(0.048, 0.085, 0.085)),
                ));
                // Dark-wood gong striker mallet
                wg.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.dark_wood_mat.clone()),
                    Transform::from_xyz(0.08, -0.06, -0.14)
                        .with_rotation(Quat::from_rotation_x(0.45))
                        .with_scale(Vec3::new(0.024, 0.24, 0.024)),
                ));
            });
        }
        K::PipaGuqinCase => {
            // 11. `琵琶琴囊` — Sculpted Northern Song 4-string *pipa* lute & brocade carry strap
            root.with_children(|pg| {
                // Rosewood pear-shaped resonant soundbox
                pg.spawn((
                    Mesh3d(pal.sphere.clone()),
                    MeshMaterial3d(pal.dark_wood_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, -0.08, 0.0).with_scale(Vec3::new(0.085, 0.34, 0.24)),
                ));
                // Pale paulownia wood soundboard front face
                pg.spawn((
                    Mesh3d(pal.sphere.clone()),
                    MeshMaterial3d(pal.paper_ivory_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(-0.022, -0.08, 0.0)
                        .with_scale(Vec3::new(0.055, 0.30, 0.20)),
                ));
                // Tapered ebony fretted neck (`琴颈`)
                pg.spawn((
                    Mesh3d(pal.cube.clone()),
                    MeshMaterial3d(pal.dark_wood_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.21, 0.0).with_scale(Vec3::new(0.036, 0.30, 0.054)),
                ));
                // Curved Song scroll pegbox (`琴头`)
                pg.spawn((
                    Mesh3d(pal.sphere.clone()),
                    MeshMaterial3d(pal.gold_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(-0.025, 0.38, 0.0)
                        .with_scale(Vec3::new(0.055, 0.070, 0.048)),
                ));
                // Indigo brocade sling band around waist of lute
                pg.spawn((
                    Mesh3d(pal.torus_rim.clone()),
                    MeshMaterial3d(pal.silk_indigo_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, -0.04, 0.0).with_scale(Vec3::new(0.55, 1.0, 1.0)),
                ));
                // Crimson silk pegbox pendant tassel
                pg.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.lacquer_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(-0.04, 0.30, 0.03)
                        .with_scale(Vec3::new(0.018, 0.11, 0.018)),
                ));
            });
        }
        K::CalligraphyScrollTube => {
            // 12. `书画卷筒` — Carved scholar's scroll tube with protruding Xuan-paper rolls & jade rollers
            root.with_children(|cs| {
                // Dark-wood cylindrical scroll carrier tube
                cs.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.dark_wood_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(0.095, 0.42, 0.095)),
                ));
                // Cinnabar lacquer lower base cap & collar rim
                cs.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.lacquer_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, -0.19, 0.0).with_scale(Vec3::new(0.104, 0.06, 0.104)),
                ));
                // Gilded brass binding ferrule around center
                cs.spawn((
                    Mesh3d(pal.torus_rim.clone()),
                    MeshMaterial3d(pal.gold_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.04, 0.0).with_scale(Vec3::splat(0.42)),
                ));
                // Twin protruding Xuan-paper calligraphy scrolls
                for &(sx, sz, dy) in &[(-0.018f32, 0.014f32, 0.24f32), (0.018, -0.014, 0.21)] {
                    cs.spawn((
                        Mesh3d(pal.cyl.clone()),
                        MeshMaterial3d(pal.paper_ivory_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(sx, dy, sz).with_scale(Vec3::new(0.036, 0.14, 0.036)),
                    ));
                    // Celadon jade scroll-roller end knob (`玉轴`)
                    cs.spawn((
                        Mesh3d(pal.sphere.clone()),
                        MeshMaterial3d(pal.celadon_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(sx, dy + 0.075, sz).with_scale(Vec3::splat(0.026)),
                    ));
                }
            });
        }
        K::PorcelainVaseCrate => {
            // 13. `瓷器木箱` — Slatted Song cedar crate cushioned with straw & Ru celadon plum vases
            root.with_children(|vc| {
                // Crate bottom & slatted walls
                vc.spawn((
                    Mesh3d(pal.cube.clone()),
                    MeshMaterial3d(pal.dark_wood_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, -0.06, 0.0).with_scale(Vec3::new(0.28, 0.16, 0.34)),
                ));
                // Upper cedar frame rail
                vc.spawn((
                    Mesh3d(pal.cube.clone()),
                    MeshMaterial3d(pal.bamboo_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.03, 0.0).with_scale(Vec3::new(0.295, 0.025, 0.355)),
                ));
                // Straw packing cushion bed
                vc.spawn((
                    Mesh3d(pal.cube.clone()),
                    MeshMaterial3d(pal.burlap_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.015, 0.0).with_scale(Vec3::new(0.25, 0.04, 0.31)),
                ));
                // Twin Ru celadon *meiping* plum vases nestled cleanly in the crate
                for vz in [-0.075f32, 0.075] {
                    vc.spawn((
                        Mesh3d(pal.sphere.clone()),
                        MeshMaterial3d(pal.celadon_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.085, vz)
                            .with_scale(Vec3::new(0.105, 0.145, 0.105)),
                    ));
                    vc.spawn((
                        Mesh3d(pal.cyl.clone()),
                        MeshMaterial3d(pal.celadon_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.168, vz)
                            .with_scale(Vec3::new(0.042, 0.055, 0.042)),
                    ));
                }
                // Crimson imperial kiln guild seal tag
                vc.spawn((
                    Mesh3d(pal.cube.clone()),
                    MeshMaterial3d(pal.lacquer_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.142, -0.03, 0.0).with_scale(Vec3::new(0.012, 0.07, 0.09)),
                ));
            });
        }
        K::IncenseBrazierTray => {
            // 14. `铜炉香盘` — Cinnabar offering tray with Song tripod bronze censer & incense stick cylinder
            root.with_children(|ib| {
                // Dark-wood & cinnabar-lacquer offering tray base
                ib.spawn((
                    Mesh3d(pal.cube.clone()),
                    MeshMaterial3d(pal.dark_wood_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(0.25, 0.022, 0.34)),
                ));
                ib.spawn((
                    Mesh3d(pal.cube.clone()),
                    MeshMaterial3d(pal.lacquer_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.010, 0.0).with_scale(Vec3::new(0.264, 0.014, 0.354)),
                ));
                // Patinated bronze tripod censer bowl (`三足铜炉`)
                ib.spawn((
                    Mesh3d(pal.sphere.clone()),
                    MeshMaterial3d(pal.bronze_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.078, -0.03)
                        .with_scale(Vec3::new(0.125, 0.095, 0.125)),
                ));
                // Pierced gilt bronze censer crown & ring finial
                ib.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.bronze_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.132, -0.03)
                        .with_scale(Vec3::new(0.088, 0.038, 0.088)),
                ));
                ib.spawn((
                    Mesh3d(pal.torus_rim.clone()),
                    MeshMaterial3d(pal.gold_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.162, -0.03).with_scale(Vec3::splat(0.24)),
                ));
                // Warm sandalwood ember glow dot inside lid
                ib.spawn((
                    Mesh3d(pal.sphere.clone()),
                    MeshMaterial3d(pal.lantern_glow_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.118, -0.03).with_scale(Vec3::splat(0.032)),
                ));
                // Bamboo sandalwood incense tube (`香筒`) beside censer
                ib.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.bamboo_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.01, 0.072, 0.105)
                        .with_scale(Vec3::new(0.042, 0.125, 0.042)),
                ));
            });
        }
        K::LaundryTubBasket => {
            // 15. `浣衣木盆` — Stave cedar washing tub with bronze hoops, folded linens & washing beater
            root.with_children(|lt| {
                // Wide low stave cedar washing tub
                lt.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.dark_wood_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, -0.03, 0.0).with_scale(Vec3::new(0.32, 0.145, 0.32)),
                ));
                // Twin bronze tub binding hoops
                for hy in [-0.065f32, 0.015] {
                    lt.spawn((
                        Mesh3d(pal.torus_rim.clone()),
                        MeshMaterial3d(pal.bronze_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, hy, 0.0).with_scale(Vec3::splat(1.30)),
                    ));
                }
                // Folded damp indigo & ivory linen bundles heaped inside tub
                lt.spawn((
                    Mesh3d(pal.sphere.clone()),
                    MeshMaterial3d(pal.silk_indigo_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(-0.04, 0.055, 0.02)
                        .with_scale(Vec3::new(0.18, 0.095, 0.16)),
                ));
                lt.spawn((
                    Mesh3d(pal.sphere.clone()),
                    MeshMaterial3d(pal.paper_ivory_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.055, 0.068, -0.035)
                        .with_scale(Vec3::new(0.16, 0.088, 0.15)),
                ));
                // Carved wooden laundry beater (`捣衣杵`) resting across rim
                lt.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.bamboo_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.02, 0.105, 0.04)
                        .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.35, 0.20, 1.18))
                        .with_scale(Vec3::new(0.038, 0.28, 0.038)),
                ));
            });
        }
        K::ScholarFoldingFan => {
            // 16. `折扇` — Open pleated Song scholar's folding fan with bamboo guards, ink-jade leaf & tassel
            root.with_children(|sf| {
                // Pivot rivet & lower bamboo handle grip
                sf.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.bamboo_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, -0.03, 0.0).with_scale(Vec3::new(0.020, 0.08, 0.020)),
                ));
                // Left & right sculpted bamboo outer guard ribs (`扇骨`)
                for angle in [-0.62f32, 0.62] {
                    sf.spawn((
                        Mesh3d(pal.cube.clone()),
                        MeshMaterial3d(pal.bamboo_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(angle.sin() * 0.105, 0.01 + angle.cos() * 0.095, 0.0)
                            .with_rotation(Quat::from_rotation_z(-angle))
                            .with_scale(Vec3::new(0.014, 0.22, 0.008)),
                    ));
                }
                // Three fanned pleated ivory Xuan-paper leaf panels (`扇面`)
                for angle in [-0.36f32, 0.0, 0.36] {
                    sf.spawn((
                        Mesh3d(pal.cube.clone()),
                        MeshMaterial3d(pal.paper_ivory_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(angle.sin() * 0.135, 0.02 + angle.cos() * 0.125, 0.0)
                            .with_rotation(Quat::from_rotation_z(-angle))
                            .with_scale(Vec3::new(0.095, 0.135, 0.006)),
                    ));
                }
                // Painted celadon-jade ink landscape band across fan arch
                sf.spawn((
                    Mesh3d(pal.cube.clone()),
                    MeshMaterial3d(pal.celadon_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.155, 0.004)
                        .with_scale(Vec3::new(0.18, 0.042, 0.004)),
                ));
                // Crimson silk scholar's pendant tassel (`扇坠`)
                sf.spawn((
                    Mesh3d(pal.cyl.clone()),
                    MeshMaterial3d(pal.lacquer_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, -0.105, 0.0)
                        .with_scale(Vec3::new(0.016, 0.085, 0.016)),
                ));
            });
        }
        K::None => {}
    }
}

/// Reduction and settlement still own the carried item. Combat only
/// suppresses its presentation for the duration of the drop.
pub(crate) fn rendered_agent_prop(sim: &SimWorld, idx: usize) -> jianghu_sim::CarriedPropKind {
    let kind = resolve_agent_carried_prop(sim, idx);
    if kind == jianghu_sim::CarriedPropKind::None
        || opponents::fighter(sim, idx).is_some()
        || (sim.combat_physics_v2_enabled
            && (sim.agents.ai_state[idx] == jianghu_sim::AI_FLEE
                || sim.agents.agent_is_indoors(idx)))
    {
        jianghu_sim::CarriedPropKind::None
    } else {
        kind
    }
}

fn attach_agent_prop(
    root: &mut EntityCommands,
    idx: usize,
    kind: jianghu_sim::CarriedPropKind,
    palette: &CarriedPropPalette,
    foodbox: Option<&Handle<WorldAsset>>,
) {
    root.insert(NpcCarriedFoodBox { idx, kind });
    spawn_carried_prop_geometry(root, kind, palette, foodbox.cloned());
}

#[cfg(test)]
mod w6_hero_biomech_tests {
    use super::*;

    #[test]
    fn mot04_hm08_binds_body_saddle_contacts_and_armor_sockets() {
        for (gltf_name, slot) in HERO_HM08_GLTF_BONE_NAMES
            .into_iter()
            .zip(HERO_CANONICAL_BONE_SLOTS)
        {
            assert_eq!(
                map_hero_bone_joint_name(gltf_name),
                Some(slot),
                "{gltf_name}"
            );
        }
        // Legacy lowercase aliases must continue binding identically.
        for &legacy in &HERO_CANONICAL_BONE_SLOTS {
            assert_eq!(map_hero_bone_joint_name(legacy), Some(legacy));
        }
        // All 5 modular armor sockets must bind on real HM08 names (`Chest`, `L/R_UpperArm`, `Hips`, `Head`).
        assert_eq!(map_hero_armor_slot("Chest"), Some(0));
        assert_eq!(map_hero_armor_slot("L_UpperArm"), Some(1));
        assert_eq!(map_hero_armor_slot("R_UpperArm"), Some(2));
        assert_eq!(map_hero_armor_slot("Hips"), Some(3));
        assert_eq!(map_hero_armor_slot("Head"), Some(4));

        // An unrelated node with the same name cannot substitute for a skin joint.
        let glb_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/models/m38_chars/song_hero_xingzhe_27j.glb");
        let bytes = std::fs::read(&glb_path).expect("song_hero_xingzhe_27j.glb must exist");
        let json_len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
        let gltf_json: serde_json::Value =
            serde_json::from_slice(&bytes[20..20 + json_len]).expect("valid glTF JSON chunk");
        let nodes = gltf_json["nodes"].as_array().expect("glTF nodes array");
        let joints = gltf_json["skins"][0]["joints"].as_array().unwrap();
        for name in HERO_HM08_GLTF_BONE_NAMES {
            assert_eq!(
                joints
                    .iter()
                    .filter(|i| nodes[i.as_u64().unwrap() as usize]["name"] == name)
                    .count(),
                1,
                "expected exactly one {name} in the HM08 skin"
            );
        }
    }

    #[test]
    fn mot04_mounted_cavalry_selects_idle_clip_abducts_thighs_flexes_knees_and_survives_post_anim()
    {
        // 1. Mounted clip gate: NEVER selects `RIG_CLIP_RUN` even at 12.5 m/s gallop (`loco_tier = 2`)!
        for spd in [0.0f32, 3.5, 11.7, 16.5] {
            let (clip, rate, _, looping) =
                select_hero_rig_clip(true, 0, 0, ActivityKind::None, 0, false, false, 0, 2, spd);
            assert_eq!(
                clip, RIG_CLIP_IDLE,
                "mounted hero at {spd} m/s must select RIG_CLIP_IDLE, never RIG_CLIP_RUN"
            );
            assert!((rate - 0.35).abs() < 1e-4 && looping);
        }

        // 2. Kinematic gate: thigh abduction >= 0.45 rad, knee flexion >= 0.65 rad, and pelvis
        //    oscillates in phase with `horse.gallop_phase_u16` across the full 4-beat gallop cycle!
        let mut min_y = f32::INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for step in 0..16u16 {
            let phase = step.wrapping_mul(4_096);
            let k = eval_seated_cavalry_kinematics(phase, 11_700, 1.2);
            assert!(
                k.thigh_abduction_rad >= 0.45,
                "cavalry thigh abduction {:.3} rad < 0.45 rad",
                k.thigh_abduction_rad
            );
            assert!(
                k.knee_flexion_rad >= 0.65,
                "cavalry knee flexion {:.3} rad < 0.65 rad",
                k.knee_flexion_rad
            );
            assert!(
                k.turn_bank_rad.abs() > 0.01,
                "turning warhorse must induce rider turn-lean banking"
            );
            min_y = min_y.min(k.pelvis_y_offset_m);
            max_y = max_y.max(k.pelvis_y_offset_m);
        }
        assert!(
            max_y - min_y >= 0.05,
            "mounted pelvis must oscillate vertically with horse gallop_phase_u16 (range {:.4} m)",
            max_y - min_y
        );

        // Exercise the very first mounted frame through the same transition
        // filter used after animation, with a ground pose still in flight.
        let mut app = pose_clock::rig();
        let bone_entities = HERO_CANONICAL_BONE_SLOTS.map(|b| (b, pose_clock::bind(&mut app, b)));
        let sim = &mut app.world_mut().resource_mut::<crate::SimRes>().0;
        assert!(
            !sim.horse_mounts.is_empty(),
            "SimWorld must spawn warhorses"
        );
        sim.player.mounted_horse_idx = Some(0);
        sim.horse_mounts[0].speed_mm_s = 11_700;
        sim.horse_mounts[0].gallop_phase_u16 = 16_384;
        let blend = &mut app
            .world_mut()
            .resource_mut::<dead_blend::HeroDeadBlendController>()
            .dead_blend;
        blend.reset(&[Quat::from_rotation_x(-0.86); dead_blend::DEAD_BLEND_BONE_SLOTS]);
        blend.trigger_transition(0.18);
        app.world_mut()
            .resource_mut::<crate::FrameSimDelta>()
            .seconds = 1. / 30.;
        app.update();

        // Simulate the idle clip rotating ankles and thumbs before the final pose pass.
        for &(_, e) in &bone_entities {
            let mut tf = app.world_mut().get_mut::<Transform>(e).unwrap();
            *tf = Transform::from_xyz(0., 0.9, 0.).with_rotation(Quat::from_rotation_x(0.23));
        }
        let mut sys = bevy::ecs::system::SystemState::<(
            Query<(Entity, &HeroBoneJoint)>,
            Query<&mut Transform>,
        )>::new(app.world_mut());
        {
            let (hb, mut tfs) = sys.get_mut(app.world_mut()).expect("valid system state");
            apply_post_anim_hero_bone_poses(&hb, &mut tfs);
        }

        let seat = eval_seated_cavalry_kinematics(16_384, 11_700, 0.);
        for &(b, e) in &bone_entities {
            let actual = app.world().get::<Transform>(e).unwrap();
            let (offset, angle) = seat.bone(b);
            let expected = Quat::from_euler(EulerRot::XYZ, angle.x, angle.y, angle.z);
            assert!(
                actual.rotation.angle_between(expected) < 0.001,
                "first mounted draw, {b}"
            );
            assert!(
                actual.translation.distance(Vec3::Y * 0.9 + offset) < 1e-6,
                "seat height, {b}"
            );
        }
        let thigh_l_e = bone_entities
            .iter()
            .find(|(b, _)| *b == "thigh_l")
            .unwrap()
            .1;
        let shin_l_e = bone_entities
            .iter()
            .find(|(b, _)| *b == "shin_l")
            .unwrap()
            .1;
        let thigh_rot = app.world().get::<Transform>(thigh_l_e).unwrap().rotation;
        let shin_rot = app.world().get::<Transform>(shin_l_e).unwrap().rotation;
        assert!(
            thigh_rot.angle_between(Quat::IDENTITY) >= 0.80,
            "Post-AnimationPlayer pass must preserve seated cavalry thigh rotation"
        );
        assert!(
            shin_rot.angle_between(Quat::IDENTITY) >= 0.70,
            "Post-AnimationPlayer pass must preserve seated cavalry knee flexion"
        );
        assert!(hero_footing_disabled(
            &app.world().resource::<crate::SimRes>().0
        ));

        // Dismount onto ordinary ground run -> `thigh_l` / `shin_l` / `pelvis` switch to
        // `AnimationOwned`, while `spine` / `chest` / `neck` / `head` switch to `AdditiveUpperBody`!
        {
            let mut sim_res = app.world_mut().resource_mut::<crate::SimRes>();
            sim_res.0.player.mounted_horse_idx = None;
            sim_res.0.player.vel_x_mm = 4_200;
        }
        app.update();
        for &(b, e) in &bone_entities {
            if matches!(b, "foot_l" | "foot_r" | "thumb_l" | "thumb_r") {
                let j = app.world().get::<HeroBoneJoint>(e).unwrap();
                assert_eq!(j.pose_mode, HeroBonePoseMode::AnimationOwned);
                assert_eq!(j.override_weight, 0.);
            }
        }
        for _ in 1..30 {
            app.update();
        }
        for &(b, e) in &bone_entities {
            let jb = app.world().get::<HeroBoneJoint>(e).unwrap();
            if matches!(b, "spine" | "chest" | "neck" | "head") {
                assert_eq!(jb.pose_mode, HeroBonePoseMode::AdditiveUpperBody);
            } else {
                assert_eq!(jb.pose_mode, HeroBonePoseMode::AnimationOwned);
                assert!(
                    jb.override_weight < 0.01,
                    "ground locomotion must decay leg/pelvis override_weight to 0 (got {} on {b})",
                    jb.override_weight
                );
            }
        }
    }

    #[test]
    fn mot01_wall_blocked_zero_stride_advance_and_steady_foot_slip_ratio_within_budget() {
        // 1. Blocked against wall (`post_collision v_mps == 0.0`): selects IDLE with 0 walk/run stride!
        let (clip_blocked, _, _, _) =
            select_hero_rig_clip(false, 0, 0, ActivityKind::None, 0, false, false, 0, 0, 0.0);
        assert_eq!(clip_blocked, RIG_CLIP_IDLE);

        // 2. Steady walk (`1.35 m/s`) & run (`5.40 m/s`) across 60 frames: verify foot-slip ratio <= 0.08!
        for (tier, v_mps, nat_clip_mps, expected_clip) in [
            (1u8, 1.35f32, 1.262f32, RIG_CLIP_WALK),
            (2u8, 5.40f32, 2.060f32, RIG_CLIP_RUN),
        ] {
            let dt = 1.0f32 / 60.0;
            let mut clip_dist = 0.0f32;
            let mut world_dist = 0.0f32;
            for _ in 0..60 {
                let (clip, rate, _, _) = select_hero_rig_clip(
                    false,
                    0,
                    0,
                    ActivityKind::None,
                    0,
                    false,
                    false,
                    0,
                    tier,
                    v_mps,
                );
                assert_eq!(clip, expected_clip);
                clip_dist += rate * nat_clip_mps * dt;
                world_dist += v_mps * dt;
            }
            let slip_ratio = (clip_dist - world_dist).abs() / world_dist.max(0.01);
            assert!(
                slip_ratio <= 0.08,
                "MOT-01 foot-slip ratio {:.4} exceeded 0.08 at {v_mps} m/s",
                slip_ratio
            );
        }
    }

    #[test]
    fn n3_all_nine_carried_prop_kinds_spawn_distinct_meshes_and_socket_offsets() {
        use jianghu_sim::CarriedPropKind as K;

        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::<StandardMaterial>::default();
        let pal = ActorMaterials::for_goods(&mut meshes, &mut materials).carried;
        // Verify all shared carried-prop primitives carry generated MikkTSpace tangents!
        for mesh_h in [
            &pal.cube,
            &pal.cyl,
            &pal.sphere,
            &pal.torus_rim,
            &pal.torus_arch,
        ] {
            let mesh = meshes.get(mesh_h).expect("palette mesh exists");
            assert!(
                mesh.attribute(Mesh::ATTRIBUTE_TANGENT).is_some(),
                "CarriedPropPalette primitive must carry MikkTSpace tangents"
            );
        }
        let npc_ent = world.spawn((Transform::IDENTITY, Visibility::Visible)).id();
        {
            let mut queue = bevy::ecs::world::CommandQueue::default();
            let mut commands = Commands::new(&mut queue, &world);
            for kind in ALL_CARRIED_PROP_KINDS {
                let mut root = commands.spawn((
                    ChildOf(npc_ent),
                    compute_carried_prop_transform(kind, 0, false),
                    Visibility::Inherited,
                ));
                attach_agent_prop(&mut root, 7, kind, &pal, None);
            }
            queue.apply(&mut world);
        }

        let mut q = world.query::<(Entity, &NpcCarriedFoodBox, &Transform, &Children)>();
        let spawned: Vec<_> = q
            .iter(&world)
            .map(|(e, p, tf, kids)| (e, p.idx, p.kind, *tf, kids.len()))
            .collect();
        assert_eq!(
            ALL_CARRIED_PROP_KINDS.len() + 1,
            K::COUNT,
            "ALL_CARRIED_PROP_KINDS must cover all 16 non-empty CarriedPropKind variants"
        );
        assert_eq!(
            spawned.len(),
            ALL_CARRIED_PROP_KINDS.len(),
            "All 16 non-empty CarriedPropKind variants must spawn distinct visual roots"
        );
        for expected in ALL_CARRIED_PROP_KINDS {
            let entry = spawned
                .iter()
                .find(|(_, idx, k, _, _)| *idx == 7 && *k == expected)
                .unwrap_or_else(|| panic!("missing visual assembly for {expected:?}"));
            assert!(
                entry.4 >= 4,
                "{expected:?} must assemble multi-part Northern Song geometry (got {} children)",
                entry.4
            );
            let moving_tf = compute_carried_prop_transform(expected, 16_384, true);
            assert!(
                moving_tf.translation.is_finite()
                    && moving_tf.rotation.is_finite()
                    && moving_tf.scale.is_finite(),
                "{expected:?} transform must remain strictly finite"
            );
        }

        // Verify socket ergonomics across original 5 + 4 Wave-7 + 7 Wave-9 carried props:
        let tray_tf = compute_carried_prop_transform(K::TeaTray, 16_384, true);
        let herb_tf = compute_carried_prop_transform(K::HerbSatchel, 16_384, true);
        let wine_tf = compute_carried_prop_transform(K::WineFlagon, 16_384, true);
        let basket_tf = compute_carried_prop_transform(K::MarketBasket, 16_384, true);
        let yoke_tf = compute_carried_prop_transform(K::WaterBucketYoke, 16_384, true);
        let sack_tf = compute_carried_prop_transform(K::GrainFlourSack, 16_384, true);
        let bolt_tf = compute_carried_prop_transform(K::ClothBoltRoll, 16_384, true);
        let gong_tf = compute_carried_prop_transform(K::WatchmanLanternGong, 16_384, true);
        let peddler_tf = compute_carried_prop_transform(K::PeddlerPoleRack, 16_384, true);
        let pipa_tf = compute_carried_prop_transform(K::PipaGuqinCase, 16_384, true);
        let scroll_tf = compute_carried_prop_transform(K::CalligraphyScrollTube, 16_384, true);
        let crate_tf = compute_carried_prop_transform(K::PorcelainVaseCrate, 16_384, true);
        let brazier_tf = compute_carried_prop_transform(K::IncenseBrazierTray, 16_384, true);
        let tub_tf = compute_carried_prop_transform(K::LaundryTubBasket, 16_384, true);
        let fan_tf = compute_carried_prop_transform(K::ScholarFoldingFan, 16_384, true);
        assert!(tray_tf.translation.x > 0.25 && tray_tf.translation.z.abs() < 0.02);
        assert!(herb_tf.translation.x < -0.15 && herb_tf.translation.y > 0.95);
        assert!(wine_tf.translation.z < -0.20 && basket_tf.translation.z > 0.20);
        assert!(
            yoke_tf.translation.y >= 1.38 && yoke_tf.translation.z > 0.15,
            "WaterBucketYoke must sit atop shoulder"
        );
        assert!(
            sack_tf.translation.y >= 1.35 && sack_tf.translation.x < -0.10,
            "GrainFlourSack must hoist over rear-left shoulder"
        );
        assert!(
            bolt_tf.translation.y >= 0.95 && bolt_tf.translation.z > 0.20,
            "ClothBoltRoll must cradle under right arm"
        );
        assert!(
            gong_tf.translation.x > 0.18 && gong_tf.translation.z.abs() < 0.02,
            "WatchmanLanternGong twin kit must center cleanly in front"
        );
        assert!(
            peddler_tf.translation.y >= 1.40 && peddler_tf.translation.z > 0.18,
            "PeddlerPoleRack must rest atop right shoulder"
        );
        assert!(
            pipa_tf.translation.x < -0.15 && pipa_tf.translation.y >= 1.00,
            "PipaGuqinCase must sling cleanly across upper back"
        );
        assert!(
            scroll_tf.translation.z < -0.18 && scroll_tf.translation.y >= 0.95,
            "CalligraphyScrollTube must tuck cleanly under left arm"
        );
        assert!(
            crate_tf.translation.x > 0.25 && brazier_tf.translation.x > 0.25,
            "PorcelainVaseCrate & IncenseBrazierTray must carry forward of torso"
        );
        assert!(
            tub_tf.translation.z < -0.20 && fan_tf.translation.z > 0.20,
            "LaundryTubBasket (left hip) and ScholarFoldingFan (right hand) must clear torso"
        );
        // Emissive paper lantern globe and all 7 Wave-9 prop assemblies must carry `NotShadowCaster`.
        let unshadowed_parts = world
            .query_filtered::<Entity, With<NotShadowCaster>>()
            .iter(&world)
            .count();
        assert!(
            unshadowed_parts >= 40,
            "Lantern globe + all 7 Wave-9 carried props must carry NotShadowCaster (got {unshadowed_parts})"
        );
    }

    #[test]
    fn w9_hero_seasonal_attire_palette_distinct_and_calibrated() {
        use crate::chargen_v2::SeasonalAttireMode as M;
        let u = jianghu_core::HeroUniformId::XingzheCloth;
        let std_p = compute_hero_seasonal_palette(u, M::Standard, 0);
        let win_p = compute_hero_seasonal_palette(u, M::WinterCloak, 0);
        let sum_p = compute_hero_seasonal_palette(u, M::SummerGauze, 5);
        let wrk_p = compute_hero_seasonal_palette(u, M::WorkTunic, 7);
        assert_ne!(
            win_p.1, sum_p.1,
            "Winter cloak & summer gauze mantles must differ visibly"
        );
        assert_ne!(
            std_p.1, win_p.1,
            "Winter cloak must visibly tint hero cloak"
        );
        for (coat, cloak, sash, trim, rough) in [std_p, win_p, sum_p, wrk_p] {
            assert!((0.24..=0.94).contains(&rough));
            for rgb in [coat, cloak, sash, trim] {
                for ch in rgb {
                    assert!(ch.is_finite() && (0.04..=0.96).contains(&ch));
                }
            }
        }
    }

    #[test]
    fn w7_tier0_npc_3d_elevation_honors_2f_inn_stairs_and_porter_carriers_show_live_props() {
        use jianghu_sim::{CarriedPropKind as K, LiveActivityGoal as G};

        let mut sim =
            jianghu_sim::SimWorld::new(42, 160, 16, &jianghu_core::ContentRegistry::default());
        assert!(
            !sim.porter_carriers.is_empty(),
            "SimWorld must spawn physical logistics porter_carriers"
        );

        // 1. 2F Winehouse Inn (`清河酒楼` id=0, floor_level=1, elev >= 3.45 m):
        //    `resolve_npc_render_y_m` must honor true 3D `agent_elevation_mm` instead of flattening to 0 m!
        let guest_idx = sim.life_sim.residents[0].agent_idx;
        let (inn_x, inn_z) = jianghu_sim::life_sim::TownVenue::WinehouseInn2F.pos_mm();
        sim.agents.rel_x_mm[guest_idx] = inn_x;
        sim.agents.rel_z_mm[guest_idx] = inn_z;
        sim.agents.active_building[guest_idx] = Some(0);
        sim.agents.floor_level[guest_idx] = 1;
        sim.agents.elevation_mm[guest_idx] = 3_520;
        let y_2f = resolve_npc_render_y_m(&sim, guest_idx);
        assert!(
            y_2f >= 3.45,
            "2F inn resident must render at true 3D elevation >= 3.45 m, never flattened to ground (got {y_2f:.3} m)"
        );

        // 2. Outdoor Hongqiao rainbow bridge camber (`floor_level = 0`, `active_building = None`):
        let bridge_idx = sim.life_sim.residents[1].agent_idx;
        sim.agents.rel_x_mm[bridge_idx] = -4_400;
        sim.agents.rel_z_mm[bridge_idx] = 15_700;
        sim.agents.active_building[bridge_idx] = None;
        sim.agents.floor_level[bridge_idx] = 0;
        sim.agents.sync_agent_3d_pose(bridge_idx, &sim.scene);
        let y_bridge = resolve_npc_render_y_m(&sim, bridge_idx);
        assert!(
            y_bridge > 1.20,
            "Hongqiao bridge pedestrian must honor arched bridge camber (> 1.20 m, got {y_bridge:.3} m)"
        );

        // 3. Unified `agent_carried_prop` works for BOTH living residents AND physical `porter_carriers`:
        let porter_idx = sim.porter_carriers[0].agent_idx;
        assert!(sim.life_sim.resident_for_agent(porter_idx).is_none());
        sim.agents
            .set_agent_activity(porter_idx, G::HaulingLogistics, K::GrainFlourSack);
        assert_eq!(
            resolve_agent_carried_prop(&sim, porter_idx),
            K::GrainFlourSack
        );

        sim.agents
            .set_agent_activity(porter_idx, G::NightsoilSanitation, K::WaterBucketYoke);
        assert_eq!(
            resolve_agent_carried_prop(&sim, porter_idx),
            K::WaterBucketYoke
        );

        sim.agents
            .set_agent_activity(guest_idx, G::StreetPatrol, K::WatchmanLanternGong);
        assert_eq!(
            resolve_agent_carried_prop(&sim, guest_idx),
            K::WatchmanLanternGong
        );

        // 4. Carried props must be uniformly suppressed during sleep, inn rest, toiletry & bathing!
        for suppress_goal in [
            G::SleepingIndoors,
            G::InnLodging,
            G::ToiletryRelief,
            G::BathingWashing,
        ] {
            sim.agents
                .set_agent_activity(guest_idx, suppress_goal, K::WaterBucketYoke);
            assert_eq!(
                resolve_agent_carried_prop(&sim, guest_idx),
                K::None,
                "Carried prop must be suppressed during {suppress_goal:?}"
            );
        }

        // 5. Indoor HM08 supine sleeper pose must center torso midpoint directly over `(nx, nz)`!
        for yaw in [0.0f32, 0.75, std::f32::consts::FRAC_PI_2, -2.1] {
            let (pos, rot) = compute_indoor_hm08_supine_pose(2.6, 3.52, -7.4, yaw);
            let torso_mid = pos + rot * Vec3::new(0.0, 0.82, 0.0);
            let horiz_err = (torso_mid.x - 2.6).hypot(torso_mid.z + 7.4);
            assert!(
                horiz_err <= 0.06,
                "Supine HM08 torso midpoint drifted {horiz_err:.3} m from bed slot at yaw={yaw:.2}"
            );
            assert!(
                (torso_mid.y - (3.52 + 0.48)).abs() <= 0.12,
                "Supine HM08 torso must rest cleanly at mattress height (y={:.3})",
                torso_mid.y
            );
        }
    }

    #[test]
    fn hero_rim_tracks_camera_across_aim_reversals_and_vertical_views() {
        let sole = Vec3::new(2., -5., 1.);
        for dir in [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z] {
            let eye = Some(sole + dir * 4. + Vec3::Y);
            let rim = hero_rim_position(sole, eye, Vec3::X);
            assert_eq!(rim, hero_rim_position(sole, eye, -Vec3::X));
            assert!((rim - sole).dot(dir) < -0.5);
            assert_eq!(rim.y, sole.y + HERO_RIM_LIGHT_HEIGHT_M);
        }
        assert_eq!(
            hero_rim_position(sole, Some(sole + Vec3::Y), Vec3::Z),
            hero_rim_position(sole, None, Vec3::Z),
        );
    }

    #[test]
    fn w8_ody_v5_v6_v15_hero_umbrella_gate_rim_height_and_tucked_cloth_bolt() {
        // ODY-V5: Elevated rim light height avoids underfoot flagstone scorch.
        const { assert!(HERO_RIM_LIGHT_HEIGHT_M >= 1.90) };

        // ODY-V6: Rain umbrella opens strictly outdoors on foot during rain — never indoors,
        // never mounted on a warhorse, never underground in a subterranean crypt, and never dry!
        assert!(hero_can_hold_rain_umbrella(0.65, false, false, false));
        assert!(!hero_can_hold_rain_umbrella(0.65, true, false, false));
        assert!(!hero_can_hold_rain_umbrella(0.65, false, true, false));
        assert!(!hero_can_hold_rain_umbrella(0.65, false, false, true));
        assert!(!hero_can_hold_rain_umbrella(0.10, false, false, false));

        // ODY-V15: `ClothBoltRoll` tucked tightly under right forearm (`+X` forward, `+Z` right, compact radius `0.095`).
        let bolt_tf =
            compute_carried_prop_transform(jianghu_sim::CarriedPropKind::ClothBoltRoll, 0, false);
        assert!(
            bolt_tf.translation.z > 0.16 && bolt_tf.translation.z <= 0.24,
            "ClothBoltRoll must hug right side under forearm (z={:.3})",
            bolt_tf.translation.z
        );
        let bolt_axis_x = (bolt_tf.rotation * Vec3::Y).x.abs();
        assert!(
            bolt_axis_x >= 0.90,
            "ClothBoltRoll axis must point fore-and-aft (`+X`) along forearm, not sideways (axis_x={bolt_axis_x:.3})"
        );
    }

    #[test]
    fn w8_parity4_hero_and_tier0_npc_umbrella_gates_match_sim_weather_gear() {
        use jianghu_sim::{CarriedPropKind as K, LiveActivityGoal as G, SimWorld};

        let mut sim = SimWorld::new(42, 160, 16, &jianghu_core::ContentRegistry::default());
        let res_idx = sim.life_sim.residents[0].agent_idx;

        // Dry weather: neither Hero nor Tier-0 NPC opens an umbrella
        sim.weather.wetness_bps = 1_500;
        sim.weather.precip_bps = 0;
        sim.player.is_indoors = false;
        sim.player.mounted_horse_idx = None;
        sim.agents.is_indoors[res_idx] = false;
        sim.life_sim.residents[0].goal = G::Commuting;
        sim.agents
            .set_agent_activity(res_idx, G::Commuting, K::None);
        assert!(!resolve_hero_umbrella_allowed(&sim));
        assert!(!resolve_tier0_npc_umbrella_allowed(&sim, res_idx));

        // Rain outdoors on foot: BOTH Hero and Tier-0 resident open umbrella identically!
        sim.weather.wetness_bps = 6_800;
        sim.weather.precip_bps = 4_000;
        assert!(resolve_hero_umbrella_allowed(&sim));
        assert!(resolve_tier0_npc_umbrella_allowed(&sim, res_idx));

        // Indoors (`player.is_indoors` / `agents.agent_is_indoors`): BOTH suppress identically!
        sim.player.is_indoors = true;
        sim.agents.is_indoors[res_idx] = true;
        assert!(!resolve_hero_umbrella_allowed(&sim));
        assert!(!resolve_tier0_npc_umbrella_allowed(&sim, res_idx));

        // Outdoors again, but Hero mounted/subterranean and NPC bathing -> BOTH suppress!
        sim.player.is_indoors = false;
        sim.player.mounted_horse_idx = Some(0);
        assert!(!resolve_hero_umbrella_allowed(&sim));
        sim.player.mounted_horse_idx = None;
        sim.active_tomb.active_inside = true;
        assert!(!resolve_hero_umbrella_allowed(&sim));
        sim.active_tomb.active_inside = false;
        assert!(resolve_hero_umbrella_allowed(&sim));

        sim.agents.is_indoors[res_idx] = false;
        sim.life_sim.residents[0].goal = G::BathingWashing;
        sim.agents
            .set_agent_activity(res_idx, G::BathingWashing, K::None);
        assert!(!resolve_tier0_npc_umbrella_allowed(&sim, res_idx));
    }

    #[test]
    fn w11_hero_right_hand_item_is_mutually_exclusive_and_sheathed_indoors_and_in_town() {
        use crate::biomech_v11::SongHandPropKind;
        use jianghu_sim::SimWorld;

        let mut sim = SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        sim.weather.wetness_bps = 0;
        sim.weather.precip_bps = 0;
        sim.player.action_ticks = 0;
        sim.player.combo_timer = 0;
        sim.squads_lairs.active_lair = None;

        // 1. Peaceful Qinghe town center auto-sheathes sword cleanly.
        sim.player.x_mm = 0;
        sim.player.z_mm = 6_000;
        sim.player.is_indoors = false;
        assert_eq!(
            resolve_hero_right_hand_item(&sim, 0.35, 0.0, false),
            HeroRightHandItem::None
        );

        // 2. Indoors at midnight: NEVER spawns SilkLotusLantern, and sword stays sheathed!
        sim.player.is_indoors = true;
        assert_eq!(
            resolve_hero_right_hand_item(&sim, 0.90, 0.0, false),
            HeroRightHandItem::None,
            "indoor hero must NEVER hold SilkLotusLantern or drawn sword at night"
        );

        // 3. Active combat indoors or in town immediately draws Weapon (never overlaps lantern/prop).
        sim.player.action_ticks = 15;
        assert_eq!(
            resolve_hero_right_hand_item(&sim, 0.90, 0.0, false),
            HeroRightHandItem::Weapon
        );
        sim.player.action_ticks = 0;

        // 4. Active SKU CGI prop yields right hand cleanly (`None`), even during active precipitation.
        sim.player.is_indoors = false;
        sim.weather.wetness_bps = 7_500;
        sim.weather.precip_bps = 4_000;
        assert_eq!(
            resolve_hero_right_hand_item(&sim, 0.35, 0.0, true),
            HeroRightHandItem::None
        );
        // Without SKU CGI in active rain outdoors -> OiledPaperUmbrella exclusively.
        assert_eq!(
            resolve_hero_right_hand_item(&sim, 0.35, 0.0, false),
            HeroRightHandItem::HandProp(SongHandPropKind::OiledPaperUmbrella)
        );

        // 5. Dry wilderness outside peaceful town bounds -> Weapon drawn cleanly.
        sim.weather.wetness_bps = 0;
        sim.weather.precip_bps = 0;
        sim.player.x_mm = 95_000;
        sim.player.z_mm = -85_000;
        assert_eq!(
            resolve_hero_right_hand_item(&sim, 0.35, 1.5, false),
            HeroRightHandItem::Weapon
        );
    }

    #[test]
    fn travel_leaves_the_lair_awake_but_releases_the_sword_and_indoor_tray() {
        use jianghu_sim::{PlayerIntent, WuxiaLegendBossId};
        use jianghu_world::WorldRegionId::{LinanWestLake, LuoyangLongmen};
        let mut sim = SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        let hand = |sim: &SimWorld| resolve_hero_right_hand_item(sim, 0.35, 0.0, false);
        sim.travel_to_region(LuoyangLongmen);
        sim.step(PlayerIntent::default());
        let lair = Some(WuxiaLegendBossId::LiuGuyun as u8);
        assert_eq!(sim.squads_lairs.active_lair, lair);
        assert!(near_active_lair(&sim));
        assert_eq!(hand(&sim), HeroRightHandItem::Weapon);
        sim.travel_to_region(LinanWestLake);
        sim.weather.wetness_bps = 0;
        sim.weather.precip_bps = 0;
        let before = sim.state_hash();
        assert_eq!(sim.squads_lairs.active_lair, lair);
        assert!(!near_active_lair(&sim));
        assert_eq!(hand(&sim), HeroRightHandItem::None);
        assert_eq!(sim.state_hash(), before);
        sim.player.is_indoors = true;
        assert!(crate::wuxia_overlay::should_hide_buff_tray(true, &sim));
        sim.player.action_ticks = 1;
        assert!(!crate::wuxia_overlay::should_hide_buff_tray(true, &sim));
        assert_eq!(hand(&sim), HeroRightHandItem::Weapon);
    }

    #[test]
    fn hero_masked_animation_graph_splits_lower_locomotion_and_upper_combat_u64() {
        let clips = std::array::from_fn(|_| Handle::<AnimationClip>::default());
        let (mut graph, nodes, upper_combat_node) = build_hero_masked_animation_graph(&clips);
        assert_eq!(nodes.len(), 6);
        assert_eq!(graph[upper_combat_node].mask, HERO_LOWER_MASK_BIT);
        assert_ne!(HERO_LOWER_MASK_BIT, HERO_UPPER_MASK_BIT);
        assert_eq!(hm08_bone_mask_group("Hips"), Some(HERO_LOWER_MASK_GROUP));
        assert_eq!(hm08_bone_mask_group("L_Thigh"), Some(HERO_LOWER_MASK_GROUP));
        assert_eq!(hm08_bone_mask_group("Chest"), Some(HERO_UPPER_MASK_GROUP));
        assert_eq!(hm08_bone_mask_group("R_Hand"), Some(HERO_UPPER_MASK_GROUP));
        let hips_id = AnimationTargetId::from_names([Name::new("Hips")].iter());
        let chest_id = AnimationTargetId::from_names([Name::new("Chest")].iter());
        graph.add_target_to_mask_group(hips_id, HERO_LOWER_MASK_GROUP);
        graph.add_target_to_mask_group(chest_id, HERO_UPPER_MASK_GROUP);
    }

    #[test]
    fn w12_distant_npc_cull_hides_beyond_140m_and_hm08_supine_requires_bed() {
        use jianghu_sim::{LiveActivityGoal, SimWorld};

        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>();
        app.init_resource::<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>();
        app.add_plugins((
            bevy::transform::TransformPlugin,
            bevy::camera::visibility::VisibilityPlugin,
        ));
        app.add_systems(Update, sync_npcs_and_projectiles);

        let mut sim = SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        let res_idx = sim.life_sim.residents[0].agent_idx;
        let carrier_idx = sim.life_sim.residents[1].agent_idx;
        sim.life_sim.residents[0].goal = LiveActivityGoal::SleepingIndoors;
        sim.life_sim.residents[0].target_venue = jianghu_sim::life_sim::TownVenue::HousingEast;
        sim.life_sim.residents[0].wp_idx = 0;
        sim.life_sim.residents[0].wp_len = 2; // mid-commute -> NOT on bed!
        sim.agents.rel_x_mm[res_idx] = 18_600;
        sim.agents.rel_z_mm[res_idx] = -14_200;
        sim.agents.vel_x_mm[res_idx] = 0;
        sim.agents.vel_z_mm[res_idx] = 0;
        sim.agents.anim_state[res_idx] = ANIM_IDLE;
        sim.agents.active_building[res_idx] = Some(1);
        sim.agents.set_agent_activity(
            res_idx,
            LiveActivityGoal::SleepingIndoors,
            jianghu_sim::CarriedPropKind::None,
        );
        // Second nearby resident actively carrying a TeaTray (non-suppressed goal)
        sim.life_sim.residents[1].goal = LiveActivityGoal::WhiskingTea;
        sim.agents.rel_x_mm[carrier_idx] = 19_200;
        sim.agents.rel_z_mm[carrier_idx] = -13_800;
        sim.agents.set_agent_activity(
            carrier_idx,
            LiveActivityGoal::WhiskingTea,
            jianghu_sim::CarriedPropKind::TeaTray,
        );
        sim.player.x_mm = 20_490;
        sim.player.z_mm = -11_550;

        app.insert_resource(crate::SimRes(sim));
        app.insert_resource(crate::FrameSimDelta {
            seconds: 1.0 / 60.0,
            move_requested: false,
        });
        app.insert_resource(ActorMaterials {
            hero_coat_mat: Handle::default(),
            hero_cloak_mat: Handle::default(),
            hero_sash_mat: Handle::default(),
            hero_trim_mat: Handle::default(),
            outfit: None,
            lake_robe: None,
            feiyu: None,
            carried: default(),
            foodbox: None,
            blade_glow: Handle::default(),
            weapon_cube: Handle::default(),
            weapon_cyl: Handle::default(),
            weapon_sphere: Handle::default(),
            weapon_glbs: std::array::from_fn(|_| Handle::default()),
            armor_glbs: std::array::from_fn(|_| Handle::default()),
            tomb_boss_crest_glb: Handle::default(),
            prop_celadon_mat: Handle::default(),
            prop_lacquer_mat: Handle::default(),
            prop_peach_mat: Handle::default(),
            prop_gold_mat: Handle::default(),
            prop_shadow_mat: Handle::default(),
            steel_mat: Handle::default(),
            brass_mat: Handle::default(),
            boss_fire_edge: Handle::default(),
            boss_jade_edge: Handle::default(),
            telegraph_fill: Handle::default(),
            telegraph_ring: Handle::default(),
            telegraph_arrow: Handle::default(),
            hit_flash: Handle::default(),
            chilled: Handle::default(),
            burning: Handle::default(),
            knife_mesh: Handle::default(),
            knife_trail_mesh: Handle::default(),
            knife_mat: Handle::default(),
            net_mesh: Handle::default(),
            net_mat: Handle::default(),
            liumai_wave_mesh: Handle::default(),
            liumai_wave_mat: Handle::default(),
            liumai_core_mat: Handle::default(),
            active_projectiles: FxHashMap::default(),
            lod_counts: [0; 3],
            npc_lod_tiers: Vec::new(),
            rig_72j_scene: None,
            rig_72j_checked: true,
        });
        app.world_mut().spawn((
            Camera3d::default(),
            IsDefaultUiCamera,
            Transform::from_xyz(20.85, 3.25, -7.25),
            Projection::Perspective(PerspectiveProjection::default()),
        ));
        let npc_ent = app
            .world_mut()
            .spawn((
                NpcRoot {
                    idx: res_idx,
                    is_wildling: false,
                    base_scale: 1.0,
                },
                NpcMotionSmoother {
                    initialized: true,
                    smoothed_yaw: 0.0,
                    smoothed_speed_mps: 0.0,
                    has_hm08_rig: true,
                },
                Transform::from_xyz(18.6, 0.0, -14.2),
                Visibility::Visible,
            ))
            .id();
        // Child skinned rig, carried prop, and modular headgear MUST use `Visibility::Inherited`
        // so Bevy's `visibility_propagate_system` hides the entire subtree when `NpcRoot` hides!
        let child_rig = app
            .world_mut()
            .spawn((
                ChildOf(npc_ent),
                WorldAssetRoot(Handle::default()),
                Transform::IDENTITY,
                Visibility::Inherited,
            ))
            .id();
        let carrier_ent = app
            .world_mut()
            .spawn((
                NpcRoot {
                    idx: carrier_idx,
                    is_wildling: false,
                    base_scale: 1.0,
                },
                NpcMotionSmoother {
                    initialized: true,
                    smoothed_yaw: 0.0,
                    smoothed_speed_mps: 0.0,
                    has_hm08_rig: true,
                },
                Transform::from_xyz(19.2, 0.0, -13.8),
                Visibility::Visible,
            ))
            .id();
        app.world_mut()
            .entity_mut(carrier_ent)
            .insert(carried::CarrySlot::default());
        let child_headgear = app
            .world_mut()
            .spawn((
                ChildOf(child_rig),
                crate::chargen_v2::CharGenHeadgearAccent { headgear_id: 2 },
                Transform::IDENTITY,
                Visibility::Inherited,
            ))
            .id();

        app.update();

        let child_prop = {
            let w = app.world_mut();
            let mut q = w.query::<(Entity, &NpcCarriedFoodBox, &ChildOf)>();
            let (id, prop, parent) = q.single(w).unwrap();
            assert_eq!(
                (prop.idx, prop.kind, parent.parent()),
                (
                    carrier_idx,
                    jianghu_sim::CarriedPropKind::TeaTray,
                    carrier_ent
                )
            );
            id
        };

        // 1. Mid-commute HM08 resident must stay upright (NOT supine) and visible near hero!
        let tf_near = app.world().get::<Transform>(npc_ent).unwrap();
        let (rx, _, rz) = tf_near.rotation.to_euler(EulerRot::XYZ);
        assert!(
            rx.abs() < 0.25 && rz.abs() < 0.25,
            "mid-commute SleepingIndoors HM08 resident must stay upright, got ({rx:.3}, {rz:.3})"
        );
        assert_eq!(
            *app.world().get::<Visibility>(npc_ent).unwrap(),
            Visibility::Visible
        );
        assert_eq!(
            *app.world().get::<InheritedVisibility>(child_rig).unwrap(),
            InheritedVisibility::VISIBLE
        );
        assert_eq!(
            *app.world().get::<InheritedVisibility>(child_prop).unwrap(),
            InheritedVisibility::VISIBLE
        );
        assert_eq!(
            *app.world()
                .get::<InheritedVisibility>(child_headgear)
                .unwrap(),
            InheritedVisibility::VISIBLE
        );

        // 2. Move hero 250 m away down the highway -> NpcRoot hides & Bevy propagates
        //    `InheritedVisibility::HIDDEN` to child rig, carried prop, AND headgear!
        app.world_mut()
            .resource_mut::<crate::SimRes>()
            .0
            .player
            .z_mm = 250_000;
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(npc_ent).unwrap(),
            Visibility::Hidden
        );
        assert!(
            app.world()
                .entity(npc_ent)
                .contains::<FarDistanceActorCulled>()
        );
        assert_eq!(
            *app.world().get::<InheritedVisibility>(child_rig).unwrap(),
            InheritedVisibility::HIDDEN,
            "child WorldAssetRoot must inherit HIDDEN when parent NpcRoot is far-culled"
        );
        assert_eq!(
            *app.world().get::<InheritedVisibility>(child_prop).unwrap(),
            InheritedVisibility::HIDDEN,
            "child carried prop must inherit HIDDEN when parent NpcRoot is far-culled"
        );
        assert_eq!(
            *app.world()
                .get::<InheritedVisibility>(child_headgear)
                .unwrap(),
            InheritedVisibility::HIDDEN,
            "child headgear accent must inherit HIDDEN when parent NpcRoot is far-culled"
        );

        // 3. Return within restore band (< 132 m) -> NpcRoot & entire subtree restore cleanly!
        app.world_mut()
            .resource_mut::<crate::SimRes>()
            .0
            .player
            .z_mm = 0;
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(npc_ent).unwrap(),
            Visibility::Visible
        );
        assert!(
            !app.world()
                .entity(npc_ent)
                .contains::<FarDistanceActorCulled>()
        );
        assert_eq!(
            *app.world().get::<InheritedVisibility>(child_rig).unwrap(),
            InheritedVisibility::VISIBLE
        );
        assert_eq!(
            *app.world()
                .get::<InheritedVisibility>(child_headgear)
                .unwrap(),
            InheritedVisibility::VISIBLE
        );
        assert_eq!(
            *app.world().get::<InheritedVisibility>(child_prop).unwrap(),
            InheritedVisibility::VISIBLE
        );

        // A change of goods removes only the equipped subtree. Its
        // descendants must not survive a replacement or a combat drop.
        let cargo_mesh = app.world().get::<Children>(child_prop).unwrap()[0];
        app.world_mut()
            .resource_mut::<crate::SimRes>()
            .0
            .agents
            .set_agent_activity(
                carrier_idx,
                LiveActivityGoal::HaulingLogistics,
                jianghu_sim::CarriedPropKind::GrainFlourSack,
            );
        app.update();
        let new_prop = {
            let w = app.world_mut();
            assert!(w.get_entity(child_prop).is_err() && w.get_entity(cargo_mesh).is_err());
            let (id, prop) = w.query::<(Entity, &NpcCarriedFoodBox)>().single(w).unwrap();
            assert_eq!(prop.kind, jianghu_sim::CarriedPropKind::GrainFlourSack);
            id
        };
        let saved = {
            let sim = &mut app.world_mut().resource_mut::<crate::SimRes>().0;
            let before = (
                sim.combat_physics_v2_enabled,
                sim.agents.ai_state[carrier_idx],
            );
            sim.combat_physics_v2_enabled = true;
            sim.agents.ai_state[carrier_idx] = jianghu_sim::AI_FLEE;
            before
        };
        app.update();
        assert!(app.world().get_entity(new_prop).is_err());
        assert_eq!(
            app.world()
                .resource::<crate::SimRes>()
                .0
                .agents
                .agent_carried_prop(carrier_idx),
            jianghu_sim::CarriedPropKind::GrainFlourSack
        );

        {
            let sim = &mut app.world_mut().resource_mut::<crate::SimRes>().0;
            (
                sim.combat_physics_v2_enabled,
                sim.agents.ai_state[carrier_idx],
            ) = saved;
        }
        app.update();
        let w = app.world_mut();
        assert_eq!(
            w.query::<&NpcCarriedFoodBox>().single(w).unwrap().kind,
            jianghu_sim::CarriedPropKind::GrainFlourSack
        );

        // Reuse the carrier after it returns to the camera. A delayed
        // promotion should survive two ordinary NPC updates.
        let dna = crate::chargen_v2::derive_dna_for_road_traveler(
            42,
            3,
            jianghu_sim::open_road::RoadRole::Peddler,
        );
        let body = crate::chargen_v2::ResidentDnaComponent::from_dna(dna, Vec3::ONE);
        let size = body.applied_scale;
        assert_ne!(size, Vec3::ONE);
        app.world_mut()
            .entity_mut(carrier_ent)
            .insert((body, LiveSong72JRigSpawned));
        for _ in 0..2 {
            app.update();
            assert_eq!(
                app.world().get::<Transform>(carrier_ent).unwrap().scale,
                size
            );
            assert_eq!(
                app.world().get::<Transform>(npc_ent).unwrap().scale,
                Vec3::ONE
            );
        }
    }

    #[test]
    fn w13_iron_shield_guard_town_attire_and_horizon_chase_umbrella_clearance() {
        use crate::biomech_v11::SongHandPropKind;

        // 1. D4: Peaceful Qinghe town-adjacent guards & market captains NEVER wear horned Warlord Hu;
        //    outer bandit fortresses & distant boss lairs keep heavy Shanwenjia Warlord armor.
        assert!(
            !should_use_horned_warlord_armor(12_000, 42_500, false),
            "Qinghe South Promenade Lair-0 IronShieldGuard must use clean Song town guard attire"
        );
        assert!(
            !should_use_horned_warlord_armor(8_000, 6_000, false),
            "Qinghe market-adjacent captain must NOT wear horned Warlord Hu armor"
        );
        assert!(
            should_use_horned_warlord_armor(54_000, -48_000, false),
            "outer Blackwind Fortress warlord must keep horned Shanwenjia armor"
        );
        assert!(
            should_use_horned_warlord_armor(12_000, 42_500, true),
            "outer-lair IronShieldGuard must keep heavy armored silhouette"
        );

        // 2. D5: Hero rain umbrella scales -18% sleeker and pitches forward in Horizon Chase
        //    (`CameraMode::ArchVizPerspective`) while preserving canonical transform in IsometricOrtho.
        let base_tf = SongHandPropKind::OiledPaperUmbrella.hand_socket_transform();
        let iso_tf = hero_umbrella_transform_for_camera(base_tf, base_tf.rotation, false);
        let chase_tf = hero_umbrella_transform_for_camera(base_tf, base_tf.rotation, true);

        assert!((iso_tf.scale.x - base_tf.scale.x).abs() < 1e-5);
        assert_eq!(iso_tf.rotation, base_tf.rotation);
        let scale_ratio = chase_tf.scale.x / base_tf.scale.x;
        assert!(
            (scale_ratio - 0.82).abs() < 1e-4,
            "Horizon Chase hero umbrella must scale -18% (0.82x), got {scale_ratio:.4}"
        );
        assert_ne!(
            chase_tf.rotation, base_tf.rotation,
            "Horizon Chase hero umbrella must pitch slightly forward away from the camera lens"
        );
        assert!(
            chase_tf.translation.x > base_tf.translation.x
                && chase_tf.translation.z > base_tf.translation.z,
            "Horizon Chase hero umbrella must offset slightly outward/forward for hero head readability"
        );
    }

    #[test]
    fn w15_legacy_hacks_retired_clean_clip_trim_skip_stair_flag_and_no_3_45x_benny_hill() {
        // 1. Authoritative `player.on_stairs` replaces `elevation_mm % 3_450` hack!
        assert!(!use_stair_gait(false));
        assert!(use_stair_gait(true));

        // 2. Zero `3.45x` Benny-Hill run playback speed hack (even at 10 m/s!).
        let (clip, rate, _, _) =
            select_hero_rig_clip(false, 0, 0, ActivityKind::None, 0, false, false, 0, 2, 10.0);
        assert_eq!(clip, RIG_CLIP_RUN);
        assert!(
            rate <= 2.66,
            "run playback speed must stay <= 2.65x (no 3.45x Benny-Hill!), got {rate:.3}"
        );

        // 3. `hm08_clip_starts_at_zero` skips `trim_hm08_gait` for W15-4 zero-seam clips (`t[0] = 0.0`)
        //    while retaining fallback trim for legacy `t[0] = 0.0333s` clips!
        let mut clean_clip = AnimationClip::default();
        let target = AnimationTargetId::from_name(&Name::new("Hips"));
        let curve_zero = bevy::animation::animated_field!(Transform::translation);
        let samples_zero =
            UnevenSampleAutoCurve::new([(0.0_f32, Vec3::ZERO), (1.0_f32, Vec3::Y)]).unwrap();
        clean_clip.add_curve_to_target(
            target,
            bevy::animation::animation_curves::AnimatableCurve::new(curve_zero, samples_zero),
        );
        assert!(
            hm08_clip_starts_at_zero(&clean_clip),
            "W15-4 periodic clip starting at t[0]=0.0 must skip trim_hm08_gait"
        );

        let mut legacy_clip = AnimationClip::default();
        let curve_legacy = bevy::animation::animated_field!(Transform::translation);
        let samples_legacy =
            UnevenSampleAutoCurve::new([(0.0333_f32, Vec3::ZERO), (1.0333_f32, Vec3::Y)]).unwrap();
        legacy_clip.add_curve_to_target(
            target,
            bevy::animation::animation_curves::AnimatableCurve::new(curve_legacy, samples_legacy),
        );
        assert!(
            !hm08_clip_starts_at_zero(&legacy_clip),
            "legacy clip starting at t[0]=0.0333s must remain eligible for trim_hm08_gait"
        );
    }

    #[test]
    fn w15_player_guard_bubble_retired_across_live_play_and_all_showcases() {
        use crate::showcase::{ShowcaseDirector, ShowcaseKind};

        assert!(should_hide_player_guard_bubble(None));
        let other = ShowcaseDirector::new(ShowcaseKind::DualViewGapEvalM97);
        assert!(should_hide_player_guard_bubble(Some(&other)));
        let battle = ShowcaseDirector::new(ShowcaseKind::BattleStyleStress);
        assert!(should_hide_player_guard_bubble(Some(&battle)));
        let loco = ShowcaseDirector::new(ShowcaseKind::LocomotionStress);
        assert!(should_hide_player_guard_bubble(Some(&loco)));

        let content = jianghu_core::ContentRegistry::default();
        let mut sim = SimWorld::new(42, 256, 32, &content);
        sim.player.guard_ticks = 14;

        let mut app = App::new();
        app.init_resource::<Assets<StandardMaterial>>();
        let dummy_mat = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        app.insert_resource(crate::SimRes(sim));
        app.insert_resource(crate::FrameSimDelta {
            seconds: 1.0 / 60.0,
            move_requested: false,
        });
        app.insert_resource(HeroRigController {
            graph: Handle::default(),
            nodes: [AnimationNodeIndex::default(); 6],
            upper_combat_node: AnimationNodeIndex::default(),
            mask_targets_registered: false,
            linked: false,
            active_clip: RIG_CLIP_IDLE,
            clip_time: 0.0,
        });
        app.insert_resource(HeroMotionSmoother::default());
        app.insert_resource(ActorMaterials {
            hero_coat_mat: Handle::default(),
            hero_cloak_mat: Handle::default(),
            hero_sash_mat: Handle::default(),
            hero_trim_mat: Handle::default(),
            outfit: None,
            lake_robe: None,
            feiyu: None,
            carried: default(),
            foodbox: None,
            blade_glow: dummy_mat.clone(),
            weapon_cube: Handle::default(),
            weapon_cyl: Handle::default(),
            weapon_sphere: Handle::default(),
            weapon_glbs: std::array::from_fn(|_| Handle::default()),
            armor_glbs: std::array::from_fn(|_| Handle::default()),
            tomb_boss_crest_glb: Handle::default(),
            prop_celadon_mat: Handle::default(),
            prop_lacquer_mat: Handle::default(),
            prop_peach_mat: Handle::default(),
            prop_gold_mat: Handle::default(),
            prop_shadow_mat: Handle::default(),
            steel_mat: Handle::default(),
            brass_mat: Handle::default(),
            boss_fire_edge: Handle::default(),
            boss_jade_edge: Handle::default(),
            telegraph_fill: dummy_mat.clone(),
            telegraph_ring: dummy_mat.clone(),
            telegraph_arrow: dummy_mat,
            hit_flash: Handle::default(),
            chilled: Handle::default(),
            burning: Handle::default(),
            knife_mesh: Handle::default(),
            knife_trail_mesh: Handle::default(),
            knife_mat: Handle::default(),
            net_mesh: Handle::default(),
            net_mat: Handle::default(),
            liumai_wave_mesh: Handle::default(),
            liumai_wave_mat: Handle::default(),
            liumai_core_mat: Handle::default(),
            active_projectiles: FxHashMap::default(),
            lod_counts: [0; 3],
            npc_lod_tiers: Vec::new(),
            rig_72j_scene: None,
            rig_72j_checked: true,
        });
        let bubble = app
            .world_mut()
            .spawn((PlayerGuardBubble, Visibility::Visible))
            .id();
        app.add_systems(Update, sync_player_and_telegraph);

        // 1. Ordinary live play (`guard_ticks > 0`): legacy debug sphere stays permanently hidden
        //    while guard physics (`guard_ticks == 14`) stay completely intact.
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(bubble).unwrap(),
            Visibility::Hidden
        );
        assert_eq!(
            app.world().resource::<crate::SimRes>().0.player.guard_ticks,
            14
        );

        // 2. BattleStyleStress & LocomotionStress (`guard_ticks > 0`): permanently hidden.
        app.insert_resource(ShowcaseDirector::new(ShowcaseKind::BattleStyleStress));
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(bubble).unwrap(),
            Visibility::Hidden
        );
        app.insert_resource(ShowcaseDirector::new(ShowcaseKind::LocomotionStress));
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(bubble).unwrap(),
            Visibility::Hidden
        );
        assert_eq!(
            app.world().resource::<crate::SimRes>().0.player.guard_ticks,
            14
        );
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn w17_hm08_character_pbr_calibration_refines_skin_cornea_hair_and_feiyu_contrast() {
        // 1. Untextured skin (e.g. LinWan) clamps into natural matte-soft `0.58..=0.66`, `reflectance = 0.34`.
        let mut skin_plain = StandardMaterial::default();
        skin_plain.perceptual_roughness = 0.44;
        assert!(apply_hm08_surface_pbr_calibration(
            "song_heroine_linwan_27j_BodyMesh",
            &mut skin_plain
        ));
        assert!((0.58..=0.66).contains(&skin_plain.perceptual_roughness));
        assert!((skin_plain.reflectance - 0.34).abs() < 1e-4 && skin_plain.metallic == 0.0);

        // 2. ORM-textured skin (Hero/Zhan/Su) preserves `1.0` ORM multiplier (`0.635` median matte-soft skin,
        //    `reflectance = 0.34`, killing waxy plastic sun glare!).
        let mut skin_orm = StandardMaterial::default();
        skin_orm.perceptual_roughness = 0.90;
        skin_orm.metallic_roughness_texture = Some(Handle::default());
        assert!(apply_hm08_surface_pbr_calibration(
            "song_hero_xingzhe_27j_BodyMesh",
            &mut skin_orm
        ));
        assert!((skin_orm.perceptual_roughness - 1.0).abs() < 1e-4);
        assert!((skin_orm.reflectance - 0.34).abs() < 1e-4 && skin_orm.metallic == 0.0);

        // 3. Cornea/Eyes receive natural glint (`0.14`, `reflectance = 0.56`, `metallic = 0.0`).
        let mut eye = StandardMaterial::default();
        eye.perceptual_roughness = 0.35;
        assert!(apply_hm08_surface_pbr_calibration(
            "song_hero_xingzhe_27j_Eyes",
            &mut eye
        ));
        assert!(
            (eye.perceptual_roughness - 0.14).abs() < 1e-4
                && (eye.reflectance - 0.56).abs() < 1e-4
                && eye.metallic == 0.0
        );

        // 4. Hair cap/topknot gets natural dark-silk sheen (`0.48`, `reflectance = 0.44`, `metallic = 0.0`).
        let mut hair = StandardMaterial::default();
        hair.perceptual_roughness = 0.68;
        assert!(apply_hm08_surface_pbr_calibration(
            "song_hero_xingzhe_27j_SongHairCap",
            &mut hair
        ));
        assert!((hair.perceptual_roughness - 0.48).abs() < 1e-4 && hair.metallic == 0.0);

        // 5. Garment contrast: Six Doors crimson silk brocade (`0.52`) vs matte obsidian cotton (`0.86`).
        let court = wardrobe::court_robe(None, None);
        assert!(
            (0.42..=0.56).contains(&court.perceptual_roughness) && court.reflectance >= 0.30,
            "Six Doors court robe must carry silk-brocade sheen contrast, got r={} rf={}",
            court.perceptual_roughness,
            court.reflectance
        );
    }

    #[test]
    fn w18_unarmed_peaceful_guard_yields_pflug_full_override_while_armed_guard_keeps_stance() {
        let mut sim =
            jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());
        sim.player.guard_ticks = 14;
        sim.player.loco_intent = jianghu_sim::LocomotionIntentState::Strafe;
        // Peaceful street (`hand_item == None`): `hero_armed_guard_active` MUST be false!
        let peaceful_item = resolve_hero_right_hand_item(&sim, 0.35, 1.8, false);
        assert_eq!(peaceful_item, HeroRightHandItem::None);
        assert!(!hero_armed_guard_active(&sim, peaceful_item));

        let mut app = App::new();
        app.insert_resource(crate::SimRes(sim));
        app.init_resource::<dead_blend::HeroLocoSotaRuntime>();
        app.insert_resource(crate::FrameSimDelta {
            seconds: 1.0 / 60.0,
            move_requested: true,
        });
        let arm_r = app
            .world_mut()
            .spawn((
                HeroBoneJoint {
                    bone: "upper_arm_r",
                    rest_pos: Vec3::ZERO,
                    rest_rot: Quat::IDENTITY,
                    cur_pos: Vec3::ZERO,
                    cur_rot: Quat::IDENTITY,
                    drive_rot: Quat::IDENTITY,
                    additive_rot: Quat::IDENTITY,
                    override_weight: 0.0,
                    pose_mode: HeroBonePoseMode::AnimationOwned,
                },
                Transform::IDENTITY,
            ))
            .id();
        app.add_systems(Update, sync_hero_activity_bones_and_weapons);
        app.update();
        assert_ne!(
            app.world().get::<HeroBoneJoint>(arm_r).unwrap().pose_mode,
            HeroBonePoseMode::FullOverride,
            "unarmed peaceful guard-strafe must NEVER enter Pflug FullOverride T-Rex arms!"
        );

        // Engage combat (`combo_timer > 0` -> `HeroRightHandItem::Weapon`): armed guard enters FullOverride!
        app.world_mut()
            .resource_mut::<crate::SimRes>()
            .0
            .player
            .combo_timer = 18;
        let armed_item = resolve_hero_right_hand_item(
            &app.world().resource::<crate::SimRes>().0,
            0.35,
            1.8,
            false,
        );
        assert_eq!(armed_item, HeroRightHandItem::Weapon);
        assert!(hero_armed_guard_active(
            &app.world().resource::<crate::SimRes>().0,
            armed_item
        ));
        app.update();
        assert_eq!(
            app.world().get::<HeroBoneJoint>(arm_r).unwrap().pose_mode,
            HeroBonePoseMode::FullOverride,
            "armed combat guard with visible weapon must retain Pflug guard FullOverride"
        );
    }

    #[test]
    fn w18_indoor_sku_and_activity_poses_tuck_elbows_and_soften_squat() {
        // Real HM08 GLB rest quaternions (`song_hero_xingzhe_27j.glb`, `+41.2°` A-pose rest).
        let hips = Quat::from_xyzw(-0.172, 0.0, 0.0, 0.985).normalize();
        let spine = hips * Quat::from_xyzw(0.167, 0.0, 0.0, 0.986).normalize();
        let chest = spine * Quat::from_xyzw(0.067, 0.0, 0.0, 0.998).normalize();
        let l_sh = chest * Quat::from_xyzw(-0.043, -0.043, -0.764, 0.642).normalize();
        let r_sh = chest * Quat::from_xyzw(-0.043, 0.043, 0.764, 0.642).normalize();
        let l_ua_rest = Quat::from_xyzw(0.001, 0.003, -0.333, 0.943).normalize();
        let r_ua_rest = Quat::from_xyzw(0.001, -0.003, 0.333, 0.943).normalize();
        let l_fa_rest = Quat::from_xyzw(0.392, 0.018, 0.044, 0.919).normalize();
        let r_fa_rest = Quat::from_xyzw(0.392, -0.018, -0.044, 0.919).normalize();

        let eval_abd_and_bend = |left: bool, ua_e: Vec3, fa_e: Vec3| -> (f32, f32) {
            let (sh, ua_r, fa_r) = if left {
                (l_sh, l_ua_rest, l_fa_rest)
            } else {
                (r_sh, r_ua_rest, r_fa_rest)
            };
            let ua_q = sh * ua_r * Quat::from_euler(EulerRot::XYZ, ua_e.x, ua_e.y, ua_e.z);
            let fa_q = ua_q * fa_r * Quat::from_euler(EulerRot::XYZ, fa_e.x, fa_e.y, fa_e.z);
            let ua_dir = ua_q * Vec3::Y;
            let fa_dir = fa_q * Vec3::Y;
            let lat = if left { ua_dir.x } else { -ua_dir.x };
            let abd_deg = lat.atan2(-ua_dir.y).to_degrees();
            let bend_deg = ua_dir.dot(fa_dir).clamp(-1.0, 1.0).acos().to_degrees();
            (abd_deg, bend_deg)
        };

        // 1. All 12 indoor SKU interaction classes across entry/peak/exit (`env` & `prog`) must
        //    keep HM08 elbows neatly tucked (`abd <= 24°`, never 45°–60° chicken-wing) & bend <= 85°!
        for &anim in &jianghu_core::sku_fx::SkuAnimClass::ALL {
            for &prog in &[0.15_f32, 0.50, 0.85] {
                for &env in &[0.0_f32, 0.35, 1.0] {
                    let l_ua_raw =
                        crate::sku_anim_sfx::eval_sku_hm08_bone_euler(anim, "upper_arm_l", prog)
                            .unwrap();
                    let l_fa_raw =
                        crate::sku_anim_sfx::eval_sku_hm08_bone_euler(anim, "forearm_l", prog)
                            .unwrap();
                    let r_ua_raw =
                        crate::sku_anim_sfx::eval_sku_hm08_bone_euler(anim, "upper_arm_r", prog)
                            .unwrap();
                    let r_fa_raw =
                        crate::sku_anim_sfx::eval_sku_hm08_bone_euler(anim, "forearm_r", prog)
                            .unwrap();

                    let l_ua = refine_hm08_indoor_sku_euler("upper_arm_l", l_ua_raw, env);
                    let l_fa = refine_hm08_indoor_sku_euler("forearm_l", l_fa_raw, env);
                    let r_ua = refine_hm08_indoor_sku_euler("upper_arm_r", r_ua_raw, env);
                    let r_fa = refine_hm08_indoor_sku_euler("forearm_r", r_fa_raw, env);

                    let (l_abd, l_bend) = eval_abd_and_bend(true, l_ua, l_fa);
                    let (r_abd, r_bend) = eval_abd_and_bend(false, r_ua, r_fa);
                    assert!(
                        l_abd <= 24.0 && r_abd <= 24.0,
                        "{anim:?} prog={prog} env={env} elbow abduction too wide: L={l_abd:.1}° R={r_abd:.1}°"
                    );
                    assert!(
                        l_bend <= 85.0 && r_bend <= 85.0,
                        "{anim:?} prog={prog} env={env} elbow bend too pinched: L={l_bend:.1}° R={r_bend:.1}°"
                    );
                }
            }
        }

        // 2. Indoor `ActivityKind::Relax` softens deep squat (shin <= 0.65 rad) & tucks elbows cleanly!
        let mut sim =
            jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());
        sim.player.active_activity = ActivityKind::Relax;
        sim.player.activity_total = 120;
        sim.player.activity_ticks = 60;
        let mut app = App::new();
        app.insert_resource(crate::SimRes(sim));
        app.insert_resource(crate::FrameSimDelta {
            seconds: 0.0,
            move_requested: false,
        });
        let l_ua_e = app
            .world_mut()
            .spawn((
                HeroBoneJoint::new("upper_arm_l", Vec3::ZERO, l_ua_rest),
                Transform::IDENTITY,
            ))
            .id();
        let shin_l_e = app
            .world_mut()
            .spawn((
                HeroBoneJoint::new("shin_l", Vec3::ZERO, Quat::IDENTITY),
                Transform::IDENTITY,
            ))
            .id();
        app.add_systems(Update, sync_hero_activity_bones_and_weapons);
        app.update();
        let ua_rot = app.world().get::<HeroBoneJoint>(l_ua_e).unwrap().cur_rot;
        let ua_dir = (l_sh * ua_rot) * Vec3::Y;
        let relax_abd = ua_dir.x.atan2(-ua_dir.y).to_degrees();
        assert!(
            relax_abd <= 22.0,
            "ActivityKind::Relax must keep elbows tucked (got {relax_abd:.1}°)"
        );
        let shin_rot = app.world().get::<HeroBoneJoint>(shin_l_e).unwrap().cur_rot;
        let shin_angle = shin_rot.angle_between(Quat::IDENTITY);
        assert!(
            shin_angle <= 0.65,
            "ActivityKind::Relax knee bend must stay softened <= 0.65 rad (not 1.62 rad deep squat!), got {shin_angle:.2} rad"
        );
    }

    #[test]
    fn w22_boss_vfx_all_8_legend_and_10_outer_boss_rigs_sync_with_zero_b0001_and_no_heli_spin() {
        use jianghu_sim::{LEGEND_BOSS_COUNT, WuxiaLegendBossId};

        // 1. Verify Qinggong tuck-twist kills continuous `t * 12.6` helicopter spin.
        assert_eq!(compute_qinggong_tuck_twist_rad(false, 2, 0.10), 0.0);
        assert_eq!(compute_qinggong_tuck_twist_rad(true, 1, 0.10), 0.0);
        let mid = compute_qinggong_tuck_twist_rad(true, 2, 0.19);
        assert!(
            (mid - std::f32::consts::PI).abs() < 0.05,
            "tuck-twist midpoint must be half revolution (~PI), got {mid:.3}"
        );
        assert_eq!(
            compute_qinggong_tuck_twist_rad(true, 2, 0.40),
            0.0,
            "tuck-twist must finish cleanly after 0.38s (zero continuous helicopter spin)"
        );

        // 2. Verify all 8 Legend Bosses (incl. DuguJiujian & Jiansheng) + all 10 Outer Bosses
        //    initialize and sync cleanly in Bevy ECS with 0 B0001 conflicts.
        let content = jianghu_core::ContentRegistry::default();
        let mut sim = SimWorld::new(42, 64, 8, &content);
        assert_eq!(sim.wuxia_gauntlet.bosses.len(), LEGEND_BOSS_COUNT);
        assert_eq!(sim.outer_bosses_crypts.bosses.len(), 10);
        sim.step(jianghu_sim::PlayerIntent {
            start_legend_duel: Some(WuxiaLegendBossId::Jiansheng as u8),
            ..Default::default()
        });
        sim.outer_bosses_crypts.active_boss_idx = Some(4);
        sim.outer_bosses_crypts.bosses[4].engaged = true;

        let mut app = App::new();
        app.insert_resource(crate::SimRes(sim));
        let mut legend_ents = Vec::new();
        for idx in 0..LEGEND_BOSS_COUNT {
            legend_ents.push(
                app.world_mut()
                    .spawn((
                        WuxiaLegendBossRoot { idx },
                        Transform::default(),
                        Visibility::Hidden,
                    ))
                    .id(),
            );
            app.world_mut()
                .spawn((WuxiaLegendBossWeapon { idx }, Transform::default()));
        }
        let mut outer_ents = Vec::new();
        for idx in 0..10 {
            outer_ents.push(
                app.world_mut()
                    .spawn((
                        OuterRegionBossRoot { idx },
                        Transform::default(),
                        Visibility::Hidden,
                    ))
                    .id(),
            );
            app.world_mut()
                .spawn((OuterRegionBossWeapon { idx }, Transform::default()));
        }
        app.add_systems(Update, sync_wuxia_legend_bosses);
        app.update();

        assert_eq!(
            *app.world()
                .get::<Visibility>(legend_ents[WuxiaLegendBossId::Jiansheng.index()])
                .unwrap(),
            Visibility::Visible,
            "Engaged Jiansheng 3D rig must become Visible"
        );
        assert_eq!(
            *app.world().get::<Visibility>(outer_ents[4]).unwrap(),
            Visibility::Visible,
            "Engaged Outer Frontier Boss #4 3D rig must become Visible"
        );
        assert_eq!(
            *app.world().get::<Visibility>(outer_ents[0]).unwrap(),
            Visibility::Hidden,
            "Unengaged distant Outer Frontier Boss #0 stays Hidden"
        );

        // 3. Wave-23 + Wave-24 (`W24-4`): Verify ALL 6 Houdini 22 bespoke boss/bandit GLBs exist
        //    on disk cleanly (`Jiansheng`, `Dugu`, `Xiongba`, `ShaolinAbbot`, `CrimsonLady`,
        //    `BanditRaider`) and all 3 Sacred Mountain Grandmasters sync with zero `B0001` conflicts!
        let asset_root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        for kind in BespokeRigKind::ALL {
            assert!(
                asset_root.join(kind.rel_path()).is_file(),
                "Houdini 22 bespoke {:?} GLB must exist on disk at {}",
                kind,
                kind.rel_path()
            );
        }
        let mut mt_app = App::new();
        mt_app.insert_resource(crate::SimRes(SimWorld::new(42, 64, 8, &content)));
        for idx in 0..3 {
            mt_app.world_mut().spawn((
                MountainTrialBossRoot { idx },
                Transform::default(),
                Visibility::Hidden,
            ));
            mt_app
                .world_mut()
                .spawn((MountainTrialBossWeapon { idx }, Transform::default()));
        }
        mt_app.add_systems(Update, sync_mountain_trial_bosses);
        mt_app.update();
    }

    #[test]
    fn w22_boss_vfx_parry_window_hides_flat_white_ground_ring_under_hero_feet() {
        let content = jianghu_core::ContentRegistry::default();
        let mut sim = SimWorld::new(42, 64, 8, &content);
        sim.player.guard_ticks = 12;
        sim.player.combo_timer = 18;
        sim.player.combat_style_state.parry_phase = jianghu_sim::ParryPhase::ActiveDeflect;
        sim.deck.charging = false;

        let mut app = App::new();
        app.init_resource::<Assets<StandardMaterial>>();
        let dummy_mat = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        app.insert_resource(crate::SimRes(sim));
        app.insert_resource(crate::FrameSimDelta {
            seconds: 1.0 / 60.0,
            move_requested: false,
        });
        app.insert_resource(HeroRigController {
            graph: Handle::default(),
            nodes: [AnimationNodeIndex::default(); 6],
            upper_combat_node: AnimationNodeIndex::default(),
            mask_targets_registered: false,
            linked: false,
            active_clip: RIG_CLIP_IDLE,
            clip_time: 0.0,
        });
        app.insert_resource(HeroMotionSmoother::default());
        app.insert_resource(ActorMaterials {
            hero_coat_mat: Handle::default(),
            hero_cloak_mat: Handle::default(),
            hero_sash_mat: Handle::default(),
            hero_trim_mat: Handle::default(),
            outfit: None,
            lake_robe: None,
            feiyu: None,
            carried: default(),
            foodbox: None,
            blade_glow: dummy_mat.clone(),
            weapon_cube: Handle::default(),
            weapon_cyl: Handle::default(),
            weapon_sphere: Handle::default(),
            weapon_glbs: std::array::from_fn(|_| Handle::default()),
            armor_glbs: std::array::from_fn(|_| Handle::default()),
            tomb_boss_crest_glb: Handle::default(),
            prop_celadon_mat: Handle::default(),
            prop_lacquer_mat: Handle::default(),
            prop_peach_mat: Handle::default(),
            prop_gold_mat: Handle::default(),
            prop_shadow_mat: Handle::default(),
            steel_mat: Handle::default(),
            brass_mat: Handle::default(),
            boss_fire_edge: Handle::default(),
            boss_jade_edge: Handle::default(),
            telegraph_fill: dummy_mat.clone(),
            telegraph_ring: dummy_mat.clone(),
            telegraph_arrow: dummy_mat,
            hit_flash: Handle::default(),
            chilled: Handle::default(),
            burning: Handle::default(),
            knife_mesh: Handle::default(),
            knife_trail_mesh: Handle::default(),
            knife_mat: Handle::default(),
            net_mesh: Handle::default(),
            net_mat: Handle::default(),
            liumai_wave_mesh: Handle::default(),
            liumai_wave_mat: Handle::default(),
            liumai_core_mat: Handle::default(),
            active_projectiles: FxHashMap::default(),
            lod_counts: [0; 3],
            npc_lod_tiers: Vec::new(),
            rig_72j_scene: None,
            rig_72j_checked: true,
        });
        let tele = app
            .world_mut()
            .spawn((
                FocusTelegraphRoot,
                Transform::default(),
                Visibility::Visible,
            ))
            .id();
        app.add_systems(Update, sync_player_and_telegraph);
        app.update();

        assert_eq!(
            *app.world().get::<Visibility>(tele).unwrap(),
            Visibility::Hidden,
            "Flat ground focus/parry ring under hero feet must stay Hidden during guard/parry/combo (#1308)"
        );
    }

    #[test]
    fn w25_boss_r_hand_weapon_parenting_hotswap_rebind_and_portrait_hide() {
        use jianghu_sim::{SimWorld, WuxiaLegendBossId};
        let content = jianghu_core::ContentRegistry::default();
        let mut sim = SimWorld::new(42, 64, 8, &content);
        let js_idx = WuxiaLegendBossId::Jiansheng.index();
        sim.wuxia_gauntlet.bosses[js_idx].engaged = true;
        sim.wuxia_gauntlet.bosses[js_idx].hp = 1_500;
        sim.wuxia_gauntlet.bosses[js_idx].attack_cd_ticks = 20;
        sim.outer_bosses_crypts.bosses[3].engaged = true;
        sim.outer_bosses_crypts.bosses[3].hp = 1_200;
        sim.mountain_trials.bosses[2].sparring_active = true;
        sim.mountain_trials.bosses[2].hp = 1_400;
        sim.mountain_trials.bosses[2].attack_cd_ticks = 10;

        let mut app = App::new();
        app.insert_resource(crate::SimRes(sim));

        // Spawn Legend Boss rig + R_Hand bone + sibling weapon
        let mut legend_hand_1 = Entity::PLACEHOLDER;
        let legend_rig = app
            .world_mut()
            .spawn((
                WuxiaLegendBossRig { idx: js_idx },
                Transform::from_scale(Vec3::splat(1.12)),
            ))
            .with_children(|p| {
                legend_hand_1 = p.spawn((Name::new("R_Hand"), Transform::default())).id();
            })
            .id();
        let legend_wep = app
            .world_mut()
            .spawn((WuxiaLegendBossWeapon { idx: js_idx }, Transform::default()))
            .id();

        // Spawn Outer Boss rig + R_Hand bone + sibling weapon
        let mut outer_hand = Entity::PLACEHOLDER;
        app.world_mut()
            .spawn((
                OuterRegionBossRig { idx: 3 },
                Transform::from_scale(Vec3::splat(1.10)),
            ))
            .with_children(|p| {
                outer_hand = p.spawn((Name::new("R_Hand"), Transform::default())).id();
            });
        let outer_wep = app
            .world_mut()
            .spawn((OuterRegionBossWeapon { idx: 3 }, Transform::default()))
            .id();

        // Spawn Mountain Trial Boss rig + R_Hand bone + sibling weapon
        let mut mt_hand = Entity::PLACEHOLDER;
        app.world_mut()
            .spawn((
                MountainTrialBossRig { idx: 2 },
                Transform::from_scale(Vec3::splat(1.08)),
            ))
            .with_children(|p| {
                mt_hand = p.spawn((Name::new("R_Hand"), Transform::default())).id();
            });
        let mt_wep = app
            .world_mut()
            .spawn((
                MountainTrialBossWeapon { idx: 2 },
                Transform::default(),
                Visibility::Inherited,
            ))
            .id();

        app.add_systems(
            Update,
            (sync_wuxia_legend_bosses, sync_mountain_trial_bosses),
        );
        app.update();

        // 1. All 3 boss weapon families parent cleanly onto their rig's live R_Hand bone!
        assert_eq!(
            app.world().get::<ChildOf>(legend_wep).map(|c| c.parent()),
            Some(legend_hand_1)
        );
        assert_eq!(
            app.world().get::<ChildOf>(outer_wep).map(|c| c.parent()),
            Some(outer_hand)
        );
        assert_eq!(
            app.world().get::<ChildOf>(mt_wep).map(|c| c.parent()),
            Some(mt_hand)
        );
        assert_eq!(
            *app.world().get::<Visibility>(legend_wep).unwrap(),
            Visibility::Inherited
        );

        // 2. Simulate `BespokeBossRigUpgrade` GLB hot-swap: despawn old hand & spawn fresh R_Hand!
        //    Detach weapon first (mirroring scene swap) and despawn stale hand.
        app.world_mut().entity_mut(legend_wep).remove::<ChildOf>();
        app.world_mut().entity_mut(legend_hand_1).despawn();
        let mut legend_hand_2 = Entity::PLACEHOLDER;
        app.world_mut().entity_mut(legend_rig).with_children(|p| {
            legend_hand_2 = p.spawn((Name::new("R_Hand"), Transform::default())).id();
        });
        app.update();
        assert_eq!(
            app.world().get::<ChildOf>(legend_wep).map(|c| c.parent()),
            Some(legend_hand_2),
            "Boss weapon must automatically rebind onto new R_Hand after bespoke GLB hot-swap"
        );

        // 3. Portrait beat hides boss weapons cleanly (killing half-buried sword beside Jiansheng!).
        {
            let mut sim_res = app.world_mut().resource_mut::<crate::SimRes>();
            sim_res.0.wuxia_gauntlet.bosses[js_idx].attack_cd_ticks =
                crate::showcase::BOSS_PORTRAIT_POSE_CD_THRESHOLD;
            sim_res.0.mountain_trials.bosses[2].attack_cd_ticks =
                crate::showcase::BOSS_PORTRAIT_POSE_CD_THRESHOLD;
        }
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(legend_wep).unwrap(),
            Visibility::Hidden
        );
        assert_eq!(
            *app.world().get::<Visibility>(mt_wep).unwrap(),
            Visibility::Hidden
        );
    }

    #[test]
    fn w25p2_outer_bosses_cangzhou_and_wuchang_visible_and_polearm_socket_clears_torso() {
        use bevy::prelude::*;
        let mut app = App::new();
        let mut sim = SimWorld::new(2027, 64, 8, &jianghu_core::ContentRegistry::default());

        // 1. Place Outer Bosses [7] (Cangzhou Shi Canghai) & [4] (Wuchang Yellow Crane) on Beat-6 arenas.
        sim.active_region = jianghu_world::WorldRegionId::CangzhouSaltGranary;
        sim.player.x_mm = 1_550_000;
        sim.player.z_mm = -3_736_000;
        sim.player.elevation_mm = 3_200;
        let cz = &mut sim.outer_bosses_crypts.bosses[7];
        cz.x_mm = 1_550_000;
        cz.z_mm = -3_740_000;
        cz.elev_mm = 3_200;
        cz.engaged = true;
        cz.defeated = false;
        cz.hp = cz.max_hp;
        sim.outer_bosses_crypts.active_boss_idx = Some(7);

        let wc = &mut sim.outer_bosses_crypts.bosses[4];
        wc.x_mm = -398_000;
        wc.z_mm = 1_755_000;
        wc.elev_mm = 8_400;
        wc.engaged = true;
        wc.defeated = false;
        wc.hp = wc.max_hp;

        app.insert_resource(crate::SimRes(sim));
        let cz_ent = app
            .world_mut()
            .spawn((
                OuterRegionBossRoot { idx: 7 },
                Transform::default(),
                Visibility::Hidden,
            ))
            .id();
        let wc_ent = app
            .world_mut()
            .spawn((
                OuterRegionBossRoot { idx: 4 },
                Transform::default(),
                Visibility::Hidden,
            ))
            .id();
        app.add_systems(Update, sync_wuxia_legend_bosses);
        app.update();

        assert_eq!(
            *app.world().get::<Visibility>(cz_ent).unwrap(),
            Visibility::Visible,
            "Shi Canghai (Cangzhou idx=7) must be Visible on Beat-6 arena"
        );
        let cz_tf = app.world().get::<Transform>(cz_ent).unwrap();
        assert!(
            (cz_tf.translation.x - 1_550.0).abs() < 0.25
                && (cz_tf.translation.y - 3.2).abs() < 0.25
                && (cz_tf.translation.z + 3_740.0).abs() < 0.25,
            "Shi Canghai root transform drifted from Beat-6 arena: {:?}",
            cz_tf.translation
        );
        assert_eq!(
            *app.world().get::<Visibility>(wc_ent).unwrap(),
            Visibility::Visible,
            "Wuchang outer boss (idx=4) must be Visible when engaged at Beat-6 arena"
        );
        let wc_tf = app.world().get::<Transform>(wc_ent).unwrap();
        assert!(
            (wc_tf.translation.x + 398.0).abs() < 0.25
                && (wc_tf.translation.y - 8.4).abs() < 0.25
                && (wc_tf.translation.z - 1_755.0).abs() < 0.25,
            "Wuchang outer boss root transform drifted from Beat-6 arena: {:?}",
            wc_tf.translation
        );

        // 2. Polearm boss socket shifts midpoint-centered weapon_qiang/tiegon GLBs cleanly forward
        //    so the rear butt stays <= 0.55 m behind R_Hand instead of -1.02 m stabbing boss chest!
        for wclass in [
            jianghu_core::WeaponClass::Qiang,
            jianghu_core::WeaponClass::Tiegon,
        ] {
            let base = grip::socket(wclass, false);
            let shifted = boss_weapon_hand_socket_transform(wclass, 1.20);
            let blade_axis = (shifted.rotation * Vec3::Y).normalize();
            let along = (shifted.translation - base.translation).dot(blade_axis);
            assert!(
                along >= 0.42,
                "{wclass:?} boss socket must shift midpoint-centered polearm >= 0.42 m forward (got {along:.3} m)"
            );
        }

        // 3. Street HM08 clip safety suppresses wide arms-out gestures during combat / market lanes.
        assert_eq!(
            clamp_street_hm08_clip_for_safety(2, 1, true, false, false),
            0
        );
        assert_eq!(
            clamp_street_hm08_clip_for_safety(3, 1, false, false, true),
            0
        );
        assert_eq!(
            clamp_street_hm08_clip_for_safety(2, 1, false, true, false),
            1
        );
        assert_eq!(
            clamp_street_hm08_clip_for_safety(2, 0, false, false, false),
            2
        );
    }
}
