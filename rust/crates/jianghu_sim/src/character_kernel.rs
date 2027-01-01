//! Wave-8 Track W8-6A (`PARITY-1..3`): Unified Protagonist == NPC Simulation Kernel.
//!
//! Single pure-integer deterministic foundation shared across all 4 live character classes
//! (Protagonist, Tier-0 Residents + Carriers, Companions, and 132 Outer Macro-City Citizens):
//! - **`PARITY-1`**: `CharacterBody`, `CharacterMoveIntent`, `CharacterStepOutcome`, and
//!   `step_character_body` — unified collision (core + M102 macro interiors + solid civic annexes),
//!   water-plane & canal bank guard, 3D stair/storey/terrain elevation, unified `is_indoors`,
//!   and universal `MOT-01` post-collision `Δs` stride lock (`0` moonwalk when blocked).
//! - **`PARITY-2`**: `CharacterNeeds` (`0..=10_000` bps, uniform directionality), shared
//!   `step_character_needs`, bidirectional `TravelSurvivalState` sync, and shared
//!   `CharacterWeatherGear::should_hold_umbrella`.
//! - **`PARITY-3`**: `CivicActionKind` (mapped 1:1 from `SiteCapability` / `PropKind`),
//!   `CivicActorMut`, `CivicActionOutcome`, and `execute_civic_action` — identical occupancy,
//!   stock consumption, conserved `SectorTreasuries` copper transfer, and `CharacterNeeds` relief
//!   for Protagonist `[V]` and NPCs alike.
//!
//! Strict invariants: `0` floating-point ops, `0` `.sqrt()` calls, `0` `HashMap`/`HashSet`.

use crate::{
    aegis_crowd::isqrt_u64,
    agents::{ANIM_IDLE, ANIM_RUN, ANIM_WALK},
    gastronomy::{GastronomyState, SONG_DISH_COUNT, SONG_MENU},
    kernels::DT_60HZ_Q16,
    life_sim::{AmbientWeather, LiveActivityGoal, turn_towards_u16},
    open_road::TravelSurvivalState,
    supply_chain::{
        BAMBOO_PAPER_CLEANLINESS_BONUS_BPS, CarrierKind, CarrierOrderStatus,
        HERBAL_BATH_FATIGUE_BONUS_BPS, HERBAL_BATH_HYGIENE_BONUS_BPS, SUPPLY_COMMODITY_COUNT,
        SanitationCycleLedger, SectorBomRecipe, SectorKind, SupplyChainState, SupplyCommodity,
        SupplyVenueId,
    },
};
use jianghu_core::hash::StateHasher;
use jianghu_world::{
    BuildingId, PropKind, SettlementScene, SiteCapability, WorldRegionId,
    interior_prop_half_extents_mm, linan, macro_city_water_boxes_mm, prop_kind_capability,
};

// ================================================================================================
// PARITY-1: Shared CharacterBody, CharacterMoveIntent & step_character_body
// ================================================================================================

/// Canonical pure-integer spatial & locomotion state shared by Protagonist, Tier-0 NPCs,
/// Companions, and Outer Macro-City Citizens (`0` floats, `0` heap).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CharacterBody {
    pub x_mm: i32,
    pub z_mm: i32,
    pub elevation_mm: i32,
    pub vx_mm: i32,
    pub vz_mm: i32,
    pub yaw_u16: u16,
    pub floor_level: u8,
    pub active_building: Option<BuildingId>,
    pub is_indoors: bool,
    pub anim_state: u8,
    pub anim_phase: u16,
    pub radius_mm: i32,
}

impl Default for CharacterBody {
    fn default() -> Self {
        Self {
            x_mm: 0,
            z_mm: 0,
            elevation_mm: 0,
            vx_mm: 0,
            vz_mm: 0,
            yaw_u16: 0,
            floor_level: 0,
            active_building: None,
            is_indoors: false,
            anim_state: ANIM_IDLE,
            anim_phase: 0,
            radius_mm: 360,
        }
    }
}

/// Pure-integer single-tick locomotion command fed into [`step_character_body`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CharacterMoveIntent {
    pub desire_vx_mm: i32,
    pub desire_vz_mm: i32,
    pub target_yaw_u16: Option<u16>,
    pub turn_cap_u16: u16,
    pub allow_smooth_door: bool,
    pub enforce_water_guard: bool,
    pub enforce_building_exclusion: bool,
    /// When `true`, `(body.x_mm, body.z_mm)` has already been integrated by the caller
    /// (e.g., AVX2 Tier-0 slice, protagonist velocity pass, or AEGIS crowd step).
    pub position_pre_integrated: bool,
    /// Optional region hint scoping outer-city `MacroCivicAnnex` prop collision.
    pub outer_region: Option<WorldRegionId>,
    /// Post-collision `MOT-01` stride phase advance per millimetre of actual world travel.
    pub stride_phase_per_mm: u16,
    /// Upper clamp on single-tick stride phase advance.
    pub stride_phase_max_inc: u16,
    /// Whether `step_character_body` updates `anim_state` & `anim_phase` from `actual_ds_mm`.
    pub update_locomotion_gait: bool,
    /// Effective speed threshold (`mm/s`) switching `ANIM_WALK` -> `ANIM_RUN`.
    pub run_speed_threshold_mm_s: i32,
}

impl Default for CharacterMoveIntent {
    fn default() -> Self {
        Self {
            desire_vx_mm: 0,
            desire_vz_mm: 0,
            target_yaw_u16: None,
            turn_cap_u16: 920,
            allow_smooth_door: true,
            enforce_water_guard: true,
            enforce_building_exclusion: false,
            position_pre_integrated: false,
            outer_region: None,
            stride_phase_per_mm: 32,
            stride_phase_max_inc: 2_800,
            update_locomotion_gait: true,
            run_speed_threshold_mm_s: 2_800,
        }
    }
}

/// Deterministic post-step spatial & gait telemetry returned by [`step_character_body`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CharacterStepOutcome {
    pub bumped_door: Option<usize>,
    pub water_blocked: bool,
    pub wall_blocked: bool,
    pub on_stair: bool,
    pub stair_floor_changed: bool,
    pub actual_ds_mm: i32,
    pub eff_speed_mm_s: i32,
    pub terrain_label: Option<&'static str>,
}

/// Pure-integer shortest-edge 2D AABB push-out (`0` floats, `0` `.sqrt()`).
#[inline]
pub fn push_out_of_aabb_2d(
    x_mm: &mut i32,
    z_mm: &mut i32,
    min_x: i32,
    max_x: i32,
    min_z: i32,
    max_z: i32,
    margin_mm: i32,
) -> bool {
    let x0 = min_x - margin_mm;
    let x1 = max_x + margin_mm;
    let z0 = min_z - margin_mm;
    let z1 = max_z + margin_mm;
    if *x_mm <= x0 || *x_mm >= x1 || *z_mm <= z0 || *z_mm >= z1 {
        return false;
    }
    let dl = *x_mm - x0;
    let dr = x1 - *x_mm;
    let dn = *z_mm - z0;
    let ds = z1 - *z_mm;
    let best = dl.min(dr).min(dn).min(ds);
    if best == dl {
        *x_mm = x0;
    } else if best == dr {
        *x_mm = x1;
    } else if best == dn {
        *z_mm = z0;
    } else {
        *z_mm = z1;
    }
    true
}

/// Minimum horizontal clearance margin (`mm`) enforced outside outer macro-city water planes.
pub const OUTER_WATER_CLEARANCE_MM: i32 = 600;
/// Wave-15 (`W15-1`): Pure-integer hysteresis half-band (`±300 mm/s`) around
/// `run_speed_threshold_mm_s` so NPCs and the protagonist never flicker between `ANIM_WALK`
/// and `ANIM_RUN` under minor RVO/slope/quantization jitter.
pub const GAIT_RUN_HYSTERESIS_MM_S: i32 = 300;
/// Wave-15 (`W15-1`): Minimum effective displacement speed (`mm/s`) to enter `ANIM_WALK` from
/// `ANIM_IDLE` (`120 mm/s` = `2 mm/tick`), while retaining `ANIM_WALK` down to `60 mm/s` (`1 mm/tick`).
pub const GAIT_WALK_ENTER_MM_S: i32 = 120;

/// Returns `true` if `(x_mm, z_mm)` lies inside any outer macro-city water plane (`+margin_mm`),
/// respecting Lin'an West Lake's walkable causeway/pier support.
#[inline]
pub fn point_in_outer_water(x_mm: i32, z_mm: i32, margin_mm: i32) -> bool {
    if linan::SITE.contains(x_mm, z_mm) {
        return linan::support(x_mm, z_mm).is_none();
    }
    for &(wx0, wx1, wz0, wz1) in &macro_city_water_boxes_mm()[1..] {
        if x_mm >= wx0 - margin_mm
            && x_mm <= wx1 + margin_mm
            && z_mm >= wz0 - margin_mm
            && z_mm <= wz1 + margin_mm
        {
            return true;
        }
    }
    false
}

/// Pure-integer segment check (`12` samples) against all outer macro-city water planes.
pub fn segment_hits_outer_water(x0: i32, z0: i32, x1: i32, z1: i32, margin_mm: i32) -> bool {
    const STEPS: i64 = 12;
    let dx = i64::from(x1) - i64::from(x0);
    let dz = i64::from(z1) - i64::from(z0);
    for k in 0..=STEPS {
        let sx = (i64::from(x0) + (dx * k) / STEPS) as i32;
        let sz = (i64::from(z0) + (dz * k) / STEPS) as i32;
        if point_in_outer_water(sx, sz, margin_mm) {
            return true;
        }
    }
    false
}

#[inline]
fn clamp_post_vel(pre_v: i32, disp_v: i32) -> i32 {
    if pre_v == 0 || (pre_v > 0 && disp_v <= 0) || (pre_v < 0 && disp_v >= 0) {
        0
    } else if pre_v > 0 {
        pre_v.min(disp_v)
    } else {
        pre_v.max(disp_v)
    }
}

impl CharacterBody {
    /// Applies universal `MOT-01` post-collision displacement-locked velocity clamping & gait.
    /// Guarantees `0` stride advance whenever blocked against a wall, furniture prop, or water bank.
    pub fn apply_post_collision_gait(
        &mut self,
        prev_xz: (i32, i32),
        intended_xz: (i32, i32),
        stride_phase_per_mm: u16,
        stride_phase_max_inc: u16,
        run_speed_threshold_mm_s: i32,
        update_locomotion_gait: bool,
    ) -> (i32, i32, bool) {
        let actual_dx = self.x_mm - prev_xz.0;
        let actual_dz = self.z_mm - prev_xz.1;
        let blocked = (self.x_mm, self.z_mm) != intended_xz;
        if blocked {
            self.vx_mm = clamp_post_vel(self.vx_mm, actual_dx * 60);
            self.vz_mm = clamp_post_vel(self.vz_mm, actual_dz * 60);
        }
        let actual_ds_mm = isqrt_u64(
            (i64::from(actual_dx) * i64::from(actual_dx)
                + i64::from(actual_dz) * i64::from(actual_dz)) as u64,
        ) as i32;
        let eff_speed_mm_s = actual_ds_mm * 60;
        if update_locomotion_gait {
            if actual_ds_mm > 0 {
                let hyst = GAIT_RUN_HYSTERESIS_MM_S.min((run_speed_threshold_mm_s / 4).max(0));
                let run_enter = run_speed_threshold_mm_s.saturating_add(hyst);
                let run_exit = run_speed_threshold_mm_s
                    .saturating_sub(hyst)
                    .max(GAIT_WALK_ENTER_MM_S);
                self.anim_state = match self.anim_state {
                    ANIM_RUN => {
                        if eff_speed_mm_s >= run_exit {
                            ANIM_RUN
                        } else {
                            ANIM_WALK
                        }
                    }
                    ANIM_WALK => {
                        if eff_speed_mm_s >= run_enter {
                            ANIM_RUN
                        } else {
                            ANIM_WALK
                        }
                    }
                    _ => {
                        if eff_speed_mm_s >= run_enter {
                            ANIM_RUN
                        } else if eff_speed_mm_s >= GAIT_WALK_ENTER_MM_S {
                            ANIM_WALK
                        } else {
                            ANIM_IDLE
                        }
                    }
                };
                if self.anim_state != ANIM_IDLE {
                    let inc = (i64::from(actual_ds_mm) * i64::from(stride_phase_per_mm))
                        .clamp(1, i64::from(stride_phase_max_inc))
                        as u16;
                    self.anim_phase = self.anim_phase.wrapping_add(inc);
                }
            } else {
                self.anim_state = ANIM_IDLE;
            }
        }
        (actual_ds_mm, eff_speed_mm_s, blocked)
    }
}

/// Resolves solid `MacroCivicAnnex` exterior fixture AABBs (ignoring lanterns & doors) for any
/// character approaching one of the 54 outer-city civic annexes (`0` cost in Qinghe via AABB skip).
fn resolve_macro_civic_annex_props(
    x_mm: &mut i32,
    z_mm: &mut i32,
    radius_mm: i32,
    region_hint: Option<WorldRegionId>,
    scene: &SettlementScene,
) -> bool {
    if region_hint == Some(WorldRegionId::QingheTown)
        || (x_mm.abs() <= 300_000 && z_mm.abs() <= 300_000)
    {
        return false;
    }
    let mut pushed = false;
    let pad = radius_mm + 1_200;
    for a in &scene.macro_civic_annexes {
        if let Some(reg) = region_hint
            && a.region != reg
        {
            continue;
        }
        if *x_mm < a.center_x_mm - a.half_w_mm - pad
            || *x_mm > a.center_x_mm + a.half_w_mm + pad
            || *z_mm < a.center_z_mm - a.half_d_mm - pad
            || *z_mm > a.center_z_mm + a.half_d_mm + pad
        {
            continue;
        }
        for p in &a.props {
            if matches!(p.kind, PropKind::HangingLantern | PropKind::DoorLeaf) {
                continue;
            }
            let (hw, hd) = interior_prop_half_extents_mm(p.kind);
            if push_out_of_aabb_2d(
                x_mm,
                z_mm,
                p.x_mm - hw,
                p.x_mm + hw,
                p.z_mm - hd,
                p.z_mm + hd,
                radius_mm,
            ) {
                pushed = true;
            }
        }
    }
    pushed
}

/// Canonical boundary (`305 m` outside Qinghe's `±248 m` hero hub) beyond which zero hub
/// `walls`, `props`, `buildings`, `watchtowers`, `rural_farmhouses`, `woodland_creeks`,
/// `terrain_ramps`, or `terrain_platforms` exist — enabling a 100% bit-exact outer-continent
/// fast path inside [`step_character_body`].
pub const HUB_COLLIDER_BOUND_MM: i32 = 305_000;

/// Walkable support at the end of a step or a prospective knockback.
/// Stay on the same storey until a stair or a building change says otherwise.
pub(crate) struct Footing {
    building: Option<BuildingId>,
    level: u8,
    pub(crate) elevation_mm: i32,
    on_stair: bool,
    terrain_label: Option<&'static str>,
}

pub(crate) fn footing_at(
    scene: &SettlementScene,
    [x, z]: [i32; 2],
    height: i32,
    from: Option<BuildingId>,
    level: u8,
) -> Footing {
    let (terrain, terrain_label) = scene.terrain_height_at(x, z, height);
    let building = scene.building_containing(x, z).map(|b| b.id);
    let Some(bid) = building else {
        return Footing {
            building,
            level: 0,
            elevation_mm: terrain,
            on_stair: false,
            terrain_label,
        };
    };
    let start = if from == Some(bid) { level } else { 0 };
    let (level, y, on_stair) = scene.sample_stair_and_elevation(Some(bid), x, z, start);
    let elevation_mm = if level > 0 || on_stair {
        y
    } else {
        scene.building_base_y_mm(bid).max(terrain)
    };
    Footing {
        building,
        level,
        elevation_mm,
        on_stair,
        terrain_label,
    }
}

/// Single pure-integer locomotion, collision, water-guard, 3D storey/elevation, `is_indoors`,
/// and `MOT-01` post-collision stride kernel shared across all 4 live character classes.
pub fn step_character_body(
    body: &mut CharacterBody,
    intent: CharacterMoveIntent,
    scene: &SettlementScene,
    prev_xz: (i32, i32),
) -> CharacterStepOutcome {
    let prev_b = body.active_building;
    let prev_floor = body.floor_level;
    let prev_elev = body.elevation_mm;

    if let Some(target_yaw) = intent.target_yaw_u16
        && intent.turn_cap_u16 > 0
    {
        body.yaw_u16 = turn_towards_u16(body.yaw_u16, target_yaw, intent.turn_cap_u16);
    }

    if !intent.position_pre_integrated {
        body.vx_mm = intent.desire_vx_mm;
        body.vz_mm = intent.desire_vz_mm;
        body.x_mm = prev_xz.0 + ((body.vx_mm * DT_60HZ_Q16) >> 16);
        body.z_mm = prev_xz.1 + ((body.vz_mm * DT_60HZ_Q16) >> 16);
    }

    let intended_xz = (body.x_mm, body.z_mm);

    // Wave `U5` bit-exact outer-continent fast path (`|x| > 305 m || |z| > 305 m`):
    // Skips scanning Qinghe's `~2,100` hub-only walls/props/buildings/ramps/platforms AND avoids
    // a redundant second `ground_height_mm` sample when macro-city collision didn't move `(x, z)`!
    if prev_floor == 0
        && prev_b.is_none()
        && body.radius_mm <= 4_000
        && (intended_xz.0.abs() > HUB_COLLIDER_BOUND_MM
            || intended_xz.1.abs() > HUB_COLLIDER_BOUND_MM)
    {
        let limit = scene.continent_half_extent_mm - body.radius_mm;
        let mut ox = body.x_mm.clamp(-limit, limit);
        let mut oz = body.z_mm.clamp(-limit, limit);
        scene.resolve_continent_overland_collision(&mut ox, &mut oz, body.radius_mm);
        let elev0 = scene.ground_height_mm(ox, oz);
        let pre_macro_xz = (ox, oz);
        scene.resolve_macro_interior_collision(&mut ox, &mut oz, body.radius_mm, elev0);
        let _ = resolve_macro_civic_annex_props(
            &mut ox,
            &mut oz,
            body.radius_mm,
            intent.outer_region,
            scene,
        );
        let mut water_blocked = false;
        if intent.enforce_water_guard && (ox.abs() > 300_000 || oz.abs() > 300_000) {
            if linan::SITE.contains(ox, oz) {
                if linan::support(ox, oz).is_none() {
                    let constrained = linan::constrain_step(prev_xz, (ox, oz), body.radius_mm);
                    if linan::support(constrained.0, constrained.1).is_some() {
                        (ox, oz) = constrained;
                    } else {
                        (ox, oz) = prev_xz;
                    }
                    water_blocked = true;
                }
            } else {
                let water_margin = body.radius_mm.max(OUTER_WATER_CLEARANCE_MM);
                for &(wx0, wx1, wz0, wz1) in &macro_city_water_boxes_mm()[1..] {
                    if push_out_of_aabb_2d(&mut ox, &mut oz, wx0, wx1, wz0, wz1, water_margin) {
                        water_blocked = true;
                    }
                }
            }
        }
        // Only commit fast path if post-collision point remains strictly outside Qinghe hub bounds.
        if ox.abs() > 290_000 || oz.abs() > 290_000 {
            body.x_mm = ox;
            body.z_mm = oz;
            let (terr_y, terrain_label) = if linan::SITE.contains(ox, oz) {
                if let Some(floor) = linan::support(ox, oz) {
                    (floor.y_mm, Some(floor.surface.label()))
                } else {
                    (scene.ground_height_mm(ox, oz), None)
                }
            } else if (ox, oz) == pre_macro_xz {
                (elev0, None)
            } else {
                (scene.ground_height_mm(ox, oz), None)
            };
            body.active_building = None;
            body.floor_level = 0;
            body.elevation_mm = terr_y;
            body.is_indoors = scene.macro_interior_room_at(ox, oz).is_some();
            let (actual_ds_mm, eff_speed_mm_s, wall_blocked) = body.apply_post_collision_gait(
                prev_xz,
                intended_xz,
                intent.stride_phase_per_mm,
                intent.stride_phase_max_inc,
                intent.run_speed_threshold_mm_s,
                intent.update_locomotion_gait,
            );
            return CharacterStepOutcome {
                bumped_door: None,
                water_blocked,
                wall_blocked,
                on_stair: false,
                stair_floor_changed: false,
                actual_ds_mm,
                eff_speed_mm_s,
                terrain_label,
            };
        }
    }

    // Track whether the intended point fell into Qinghe's canal/pond off-bridge so we can report
    // `water_blocked` uniformly alongside outer macro-city water boxes and Lin'an West Lake.
    let intended_in_qinghe_water = if intent.enforce_water_guard
        && prev_floor == 0
        && intended_xz.0.abs() <= SettlementScene::CANAL_HALF_LENGTH_MM
        && intended_xz.1 > scene.canal_min_z - body.radius_mm
        && intended_xz.1 < scene.canal_max_z + body.radius_mm
    {
        let on_bridge = scene.bridges.iter().any(|b| {
            intended_xz.0 >= b.min_x + body.radius_mm && intended_xz.0 <= b.max_x - body.radius_mm
        });
        let on_pier = scene.piers.iter().any(|p| {
            intended_xz.0 >= p.min_x + body.radius_mm
                && intended_xz.0 <= p.max_x - body.radius_mm
                && intended_xz.1 >= p.min_z - body.radius_mm
                && intended_xz.1 <= p.max_z - body.radius_mm
        });
        !on_bridge && !on_pier
    } else {
        false
    };

    // 1. Core Qinghe + continent overland + M102 outer macro-interior wall/prop collision.
    let bumped_door = scene.resolve_circle_collision_at_floor(
        &mut body.x_mm,
        &mut body.z_mm,
        body.radius_mm,
        intent.allow_smooth_door,
        prev_floor,
        prev_b,
    );
    if prev_floor > 0 && prev_b.is_none() {
        scene.resolve_macro_interior_collision(
            &mut body.x_mm,
            &mut body.z_mm,
            body.radius_mm,
            prev_elev,
        );
    }

    // 2. Solid outer `MacroCivicAnnex` fixtures (all classes) + optional building shell exclusion.
    if prev_floor == 0 {
        let _ = resolve_macro_civic_annex_props(
            &mut body.x_mm,
            &mut body.z_mm,
            body.radius_mm,
            intent.outer_region,
            scene,
        );
    }
    if intent.enforce_building_exclusion {
        for b in &scene.buildings {
            if body.x_mm >= b.min_x - body.radius_mm
                && body.x_mm <= b.max_x + body.radius_mm
                && body.z_mm >= b.min_z - body.radius_mm
                && body.z_mm <= b.max_z + body.radius_mm
            {
                let _ = push_out_of_aabb_2d(
                    &mut body.x_mm,
                    &mut body.z_mm,
                    b.min_x,
                    b.max_x,
                    b.min_z,
                    b.max_z,
                    body.radius_mm,
                );
            }
        }
    }

    // 3. Water-plane & canal bank guard (Qinghe canal + Lin'an West Lake + 10 outer-city waters).
    let mut water_blocked = intended_in_qinghe_water && (body.x_mm, body.z_mm) != intended_xz;
    if intent.enforce_water_guard
        && prev_floor == 0
        && (body.x_mm.abs() > 300_000 || body.z_mm.abs() > 300_000)
    {
        if linan::SITE.contains(body.x_mm, body.z_mm) {
            if linan::support(body.x_mm, body.z_mm).is_none() {
                let constrained =
                    linan::constrain_step(prev_xz, (body.x_mm, body.z_mm), body.radius_mm);
                if linan::support(constrained.0, constrained.1).is_some() {
                    (body.x_mm, body.z_mm) = constrained;
                } else {
                    (body.x_mm, body.z_mm) = prev_xz;
                }
                water_blocked = true;
            }
        } else {
            let water_margin = body.radius_mm.max(OUTER_WATER_CLEARANCE_MM);
            for &(wx0, wx1, wz0, wz1) in &macro_city_water_boxes_mm()[1..] {
                if push_out_of_aabb_2d(
                    &mut body.x_mm,
                    &mut body.z_mm,
                    wx0,
                    wx1,
                    wz0,
                    wz1,
                    water_margin,
                ) {
                    water_blocked = true;
                }
            }
        }
    }

    // 4. Unified 3D storey & elevation resolution (identical to PlayerState grounded walk).
    let support = footing_at(
        scene,
        [body.x_mm, body.z_mm],
        prev_elev.max(body.elevation_mm),
        prev_b,
        prev_floor,
    );
    let terrain_label = support.terrain_label;
    let on_stair = support.on_stair;
    let stair_floor_changed = support.building.is_some() && support.level != prev_floor;
    body.active_building = support.building;
    body.floor_level = support.level;
    body.elevation_mm = support.elevation_mm;

    // 5. Unified `is_indoors` across core cutaway buildings and all 18 outer M102 interiors.
    body.is_indoors = body.active_building.is_some()
        || scene.macro_interior_room_at(body.x_mm, body.z_mm).is_some();

    // 6. Universal `MOT-01` post-collision displacement-locked velocity & gait.
    let (actual_ds_mm, eff_speed_mm_s, wall_blocked) = body.apply_post_collision_gait(
        prev_xz,
        intended_xz,
        intent.stride_phase_per_mm,
        intent.stride_phase_max_inc,
        intent.run_speed_threshold_mm_s,
        intent.update_locomotion_gait,
    );

    CharacterStepOutcome {
        bumped_door,
        water_blocked,
        wall_blocked,
        on_stair,
        stair_floor_changed,
        actual_ds_mm,
        eff_speed_mm_s,
        terrain_label,
    }
}

// ================================================================================================
// PARITY-2: Shared CharacterNeeds & CharacterWeatherGear
// ================================================================================================

/// Unified 11-axis homeostatic physiology & attire state (`0..=10_000` bps) shared identically
/// between Protagonist (`SimWorld::player_needs`), Qinghe `LivingResident`s, and Outer Citizens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CharacterNeeds {
    /// Deficit (`0` = full/satiated, `10_000` = starving).
    pub hunger_bps: u16,
    /// Deficit (`0` = hydrated, `10_000` = parched).
    pub thirst_bps: u16,
    /// Deficit (`0` = rested, `10_000` = exhausted).
    pub fatigue_bps: u16,
    /// Deficit (`0` = comfortable, `10_000` = urgent toiletry relief).
    pub bladder_bps: u16,
    /// Deficit (`0` = entertained, `10_000` = bored).
    pub leisure_bps: u16,
    /// Deficit (`0` = serene, `10_000` = stressed).
    pub stress_bps: u16,
    /// Reserve (`10_000` = clean, `0` = grimy; restored ONLY by washing/bathing, never sleep!).
    pub hygiene_bps: u16,
    /// Reserve (`10_000` = healthy, `0` = gravely ill).
    pub health_bps: u16,
    /// Comfort band (`5_000` = ideal comfort; cold wind cools, summer heat warms).
    pub warmth_bps: u16,
    /// Reserve (`10_000` = clean/intact attire, `0` = worn/soiled).
    pub apparel_wear_bps: u16,
    /// Reserve (`10_000` = strong social belonging).
    pub social_bps: u16,
    /// Whether wearing a tailored Northern Song winter cloak (`锦绣寒氅`).
    pub has_winter_cloak: bool,
    /// Whether wearing breathable Northern Song summer silk gauze (`蝉翼暑纱衣`).
    pub has_summer_gauze: bool,
    /// Whether owing a post-latrine handwash at a well or washbasin.
    pub needs_handwash: bool,
}

impl Default for CharacterNeeds {
    fn default() -> Self {
        Self::from_travel_survival(&TravelSurvivalState::default())
    }
}

impl CharacterNeeds {
    /// Constructs a protagonist `CharacterNeeds` bidirectionally aligned with `TravelSurvivalState`
    /// (`hunger_deficit = 10_000 - hunger_reserve`, `thirst_deficit = 10_000 - thirst_reserve`).
    #[inline]
    pub const fn from_travel_survival(s: &TravelSurvivalState) -> Self {
        Self {
            hunger_bps: 10_000u16.saturating_sub(if s.hunger_bps > 10_000 {
                10_000
            } else {
                s.hunger_bps
            }),
            thirst_bps: 10_000u16.saturating_sub(if s.thirst_bps > 10_000 {
                10_000
            } else {
                s.thirst_bps
            }),
            fatigue_bps: if s.fatigue_bps > 10_000 {
                10_000
            } else {
                s.fatigue_bps
            },
            bladder_bps: 1_800,
            leisure_bps: 2_200,
            stress_bps: 1_600,
            hygiene_bps: 8_600,
            health_bps: 10_000,
            warmth_bps: 5_200,
            apparel_wear_bps: 9_200,
            social_bps: 7_600,
            has_winter_cloak: false,
            has_summer_gauze: false,
            needs_handwash: false,
        }
    }

    /// Pulls `TravelSurvivalState` reserves (`hunger`, `thirst`) and `fatigue` into `CharacterNeeds`.
    #[inline]
    pub fn sync_from_travel_survival(&mut self, s: &TravelSurvivalState) {
        self.hunger_bps = 10_000u16.saturating_sub(s.hunger_bps.min(10_000));
        self.thirst_bps = 10_000u16.saturating_sub(s.thirst_bps.min(10_000));
        self.fatigue_bps = s.fatigue_bps.min(10_000);
    }

    /// Pushes `CharacterNeeds` deficits (`hunger`, `thirst`, `fatigue`) back into `TravelSurvivalState`.
    #[inline]
    pub fn mirror_to_travel_survival(&self, s: &mut TravelSurvivalState) {
        s.hunger_bps = 10_000u16.saturating_sub(self.hunger_bps.min(10_000));
        s.thirst_bps = 10_000u16.saturating_sub(self.thirst_bps.min(10_000));
        s.fatigue_bps = self.fatigue_bps.min(10_000);
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u32(u32::from(self.hunger_bps))
            .u32(u32::from(self.thirst_bps))
            .u32(u32::from(self.fatigue_bps))
            .u32(u32::from(self.bladder_bps))
            .u32(u32::from(self.leisure_bps))
            .u32(u32::from(self.stress_bps))
            .u32(u32::from(self.hygiene_bps))
            .u32(u32::from(self.health_bps))
            .u32(u32::from(self.warmth_bps))
            .u32(u32::from(self.apparel_wear_bps))
            .u32(u32::from(self.social_bps))
            .u8(u8::from(self.has_winter_cloak))
            .u8(u8::from(self.has_summer_gauze))
            .u8(u8::from(self.needs_handwash));
    }
}

/// Shared deterministic homeostatic need drift step used identically by Protagonist,
/// Qinghe `LivingResident`s, and Outer Macro-City Citizens (`0` floats).
///
/// Enforces the `L1` physiological invariant: sleeping recovers fatigue, stress, and health,
/// NEVER hygiene (only washing/bathing restores `hygiene_bps`).
pub fn step_character_needs(
    needs: &mut CharacterNeeds,
    weather: AmbientWeather,
    sleeping: bool,
    heavy_labor: bool,
    indoor: bool,
    _tick: u64,
) {
    let h_rate = if sleeping {
        1
    } else if heavy_labor {
        4
    } else {
        2
    };
    needs.hunger_bps = needs.hunger_bps.saturating_add(h_rate).min(10_000);
    // Wave-20 (`W20-4`): Calibrated physiological thirst cadence (~5,500–6,500 bps/day in mild
    // weather, rising cleanly in summer sun unless wearing breathable silk gauze).
    let thirst_rate: u16 = if sleeping {
        1
    } else if heavy_labor {
        if weather == AmbientWeather::SummerHeat && !indoor {
            if needs.has_summer_gauze { 4 } else { 5 }
        } else {
            3
        }
    } else if weather == AmbientWeather::SummerHeat && !indoor {
        if needs.has_summer_gauze { 3 } else { 4 }
    } else {
        2
    };
    needs.thirst_bps = needs.thirst_bps.saturating_add(thirst_rate).min(10_000);

    let bladder_rate: u16 = if sleeping { 4 } else { 3 };
    needs.bladder_bps = needs.bladder_bps.saturating_add(bladder_rate).min(10_000);

    if sleeping {
        needs.fatigue_bps = needs.fatigue_bps.saturating_sub(24);
        needs.stress_bps = needs.stress_bps.saturating_sub(18);
        needs.health_bps = needs.health_bps.saturating_add(12).min(10_000);
        needs.hygiene_bps = needs.hygiene_bps.saturating_sub(1);
    } else {
        needs.fatigue_bps = needs.fatigue_bps.saturating_add(4).min(10_000);
        let dirt_rate: u16 = if heavy_labor
            || (!indoor
                && matches!(
                    weather,
                    AmbientWeather::SummerHeat | AmbientWeather::LightRain
                )) {
            3
        } else {
            2
        };
        needs.hygiene_bps = needs.hygiene_bps.saturating_sub(dirt_rate);

        let wear_rate: u16 = if heavy_labor
            || (!indoor
                && matches!(
                    weather,
                    AmbientWeather::LightRain | AmbientWeather::CrispColdWind
                )) {
            3
        } else {
            1
        };
        needs.apparel_wear_bps = needs.apparel_wear_bps.saturating_sub(wear_rate);

        let leisure_gain: u16 = if heavy_labor { 9 } else { 4 };
        needs.leisure_bps = needs.leisure_bps.saturating_add(leisure_gain).min(10_000);

        if weather == AmbientWeather::CrispColdWind && !indoor {
            let chill = if needs.has_winter_cloak { 5 } else { 15 };
            needs.warmth_bps = needs.warmth_bps.saturating_sub(chill);
        } else if weather == AmbientWeather::SummerHeat && !indoor {
            let heat = if needs.has_summer_gauze { 4 } else { 8 };
            needs.warmth_bps = needs.warmth_bps.saturating_add(heat).min(9_500);
        } else {
            needs.warmth_bps = ((u32::from(needs.warmth_bps) * 7 + 5_200) / 8) as u16;
        }

        if needs.fatigue_bps > 7_600 || needs.hunger_bps > 8_200 {
            needs.health_bps = needs.health_bps.saturating_sub(14).max(4_500);
            needs.stress_bps = needs.stress_bps.saturating_add(10).min(10_000);
        }
    }
}

/// Canonical active precipitation threshold (`0..=10_000` bps) activating oiled-paper umbrellas
/// outdoors (`V6`: strictly active rain/snow precipitation, NEVER slow-drying ground wetness in
/// `晴朗` clear skies!).
pub const UMBRELLA_ACTIVE_PRECIP_THRESHOLD_BPS: u16 = 1_500;

/// Legacy surface wetness constant retained for API compatibility; umbrella gating strictly uses
/// [`UMBRELLA_ACTIVE_PRECIP_THRESHOLD_BPS`] (`1_500`).
pub const UMBRELLA_RAIN_WETNESS_THRESHOLD_BPS: u16 = 4_200;

/// Single weather-gear gating rule shared identically by Protagonist, Tier-0 NPCs, Companions,
/// and 132 Outer Citizens (`PARITY-2` / `ODY-V6` / Wave-11 `V6`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CharacterWeatherGear;

impl CharacterWeatherGear {
    /// Returns `true` strictly when outdoors on foot during active precipitation
    /// (`precip_bps >= 1_500`), and strictly `false` in dry/clear skies (even with wet ground),
    /// indoors, in subterranean tombs/crypts, on horseback, or during sleeping/bathing/toiletry.
    #[inline]
    pub const fn should_hold_umbrella(
        is_indoors: bool,
        is_subterranean: bool,
        is_mounted: bool,
        precip_bps: u16,
        active_goal: Option<LiveActivityGoal>,
    ) -> bool {
        precip_bps >= UMBRELLA_ACTIVE_PRECIP_THRESHOLD_BPS
            && !is_indoors
            && !is_subterranean
            && !is_mounted
            && !matches!(
                active_goal,
                Some(
                    LiveActivityGoal::SleepingIndoors
                        | LiveActivityGoal::InnLodging
                        | LiveActivityGoal::BathingWashing
                        | LiveActivityGoal::ToiletryRelief
                )
            )
    }
}

/// Wave-11 (`P3.2`): Distinguishes indoor copper washbasins (`盥洗铜盆 · 清水净手`) from outdoor
/// village wells (`井台清泉 · 汲水浣洗` / `井台清泉 · 清水净手`) so indoor bathhouses, latrines,
/// and bedrooms never mislabel their entrance washbasin as an outdoor well.
#[inline]
pub const fn wash_fixture_prompt_zh(
    prop_kind: Option<PropKind>,
    needs_handwash: bool,
) -> &'static str {
    match prop_kind {
        Some(PropKind::WashBasinStand) => "盥洗铜盆 · 清水净手",
        _ if needs_handwash => "井台清泉 · 清水净手",
        _ => "井台清泉 · 汲水浣洗",
    }
}

// ================================================================================================
// PARITY-3: Shared CivicActionKind & execute_civic_action
// ================================================================================================

/// Unified world-civic verb set shared 1-to-1 between Protagonist `[V]` fixtures and NPCs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum CivicActionKind {
    SleepOnBed = 0,
    UseLatrine = 1,
    WashAtWell = 2,
    BatheInTub = 3,
    EatMeal = 4,
    CraftAtStation = 5,
    TradeAtCounter = 6,
    WatchPerformance = 7,
    BuyApparel = 8,
    ClinicTreatment = 9,
    HaulCargo = 10,
    /// Wave-9 (`SKU-5`): Offer real `TempleIncense` (`线香檀炷`) at shrine/censer with conserved 2% tax.
    OfferIncense = 11,
    /// Wave-9 (`SKU-5`): Purchase any stocked household/daily/regional SKU at stalls or counters.
    BuyHouseholdSku = 12,
}

impl CivicActionKind {
    pub const ALL: [Self; 13] = [
        Self::SleepOnBed,
        Self::UseLatrine,
        Self::WashAtWell,
        Self::BatheInTub,
        Self::EatMeal,
        Self::CraftAtStation,
        Self::TradeAtCounter,
        Self::WatchPerformance,
        Self::BuyApparel,
        Self::ClinicTreatment,
        Self::HaulCargo,
        Self::OfferIncense,
        Self::BuyHouseholdSku,
    ];

    pub const fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::SleepOnBed,
            1 => Self::UseLatrine,
            2 => Self::WashAtWell,
            3 => Self::BatheInTub,
            4 => Self::EatMeal,
            5 => Self::CraftAtStation,
            6 => Self::TradeAtCounter,
            7 => Self::WatchPerformance,
            8 => Self::BuyApparel,
            9 => Self::ClinicTreatment,
            10 => Self::HaulCargo,
            11 => Self::OfferIncense,
            _ => Self::BuyHouseholdSku,
        }
    }

    /// Maps a world `SiteCapability` 1-to-1 to its unified `CivicActionKind`.
    #[inline]
    pub const fn from_site_capability(cap: SiteCapability) -> Option<Self> {
        match cap {
            SiteCapability::SleepHousing => Some(Self::SleepOnBed),
            SiteCapability::ToiletryLatrine => Some(Self::UseLatrine),
            SiteCapability::WashWellWater => Some(Self::WashAtWell),
            SiteCapability::BathingHygiene => Some(Self::BatheInTub),
            SiteCapability::FoodDining => Some(Self::EatMeal),
            SiteCapability::GrainMillGranary | SiteCapability::SmithyCraft => {
                Some(Self::CraftAtStation)
            }
            SiteCapability::MarketWharf => Some(Self::TradeAtCounter),
            SiteCapability::TheaterLeisure => Some(Self::WatchPerformance),
            SiteCapability::TextileTailor => Some(Self::BuyApparel),
            SiteCapability::ClinicApothecary => Some(Self::ClinicTreatment),
            SiteCapability::SanitationDepot => Some(Self::HaulCargo),
            SiteCapability::PatrolYamen | SiteCapability::AcademyStudy => None,
        }
    }

    /// Maps an interactive scene `PropKind` via `jianghu_world::prop_kind_capability` to its
    /// primary civic verb (differentiating `SilkLoom` craft vs `ClothBoltRack` apparel purchase).
    #[inline]
    pub const fn from_prop_kind(kind: PropKind) -> Option<Self> {
        match kind {
            PropKind::SilkLoom => Some(Self::CraftAtStation),
            PropKind::IncenseCenser => Some(Self::OfferIncense),
            PropKind::StallTable => Some(Self::BuyHouseholdSku),
            _ => match prop_kind_capability(kind) {
                Some(cap) => Self::from_site_capability(cap),
                None => None,
            },
        }
    }

    /// Default Qinghe `SupplyVenueId` associated with a fixture `PropKind`.
    #[inline]
    pub const fn default_venue_for_prop(kind: PropKind) -> Option<SupplyVenueId> {
        match kind {
            PropKind::BathSteamTub => Some(SupplyVenueId::PublicBathhouse),
            PropKind::TimberLatrineStall | PropKind::NightsoilWaterYoke => {
                Some(SupplyVenueId::LatrineSanitation)
            }
            PropKind::WatermillStone | PropKind::GranarySackStack => {
                Some(SupplyVenueId::WatermillGranary)
            }
            PropKind::SilkLoom | PropKind::ClothBoltRack => Some(SupplyVenueId::TextileWorkshop),
            PropKind::ForgeAnvil => Some(SupplyVenueId::IronSmithy),
            PropKind::ApothecaryCabinet | PropKind::HerbDryingRack | PropKind::IncenseCenser => {
                Some(SupplyVenueId::ApothecaryHall)
            }
            PropKind::StorytellerStage | PropKind::TheaterBenchRow | PropKind::GuqinStand => {
                Some(SupplyVenueId::WaziTheater)
            }
            PropKind::TeaTable | PropKind::BanquetTable | PropKind::ServingCounter => {
                Some(SupplyVenueId::TavernKitchen)
            }
            PropKind::StallTable => Some(SupplyVenueId::MarketStalls),
            PropKind::InnBed => Some(SupplyVenueId::HouseholdQuarter),
            PropKind::StoneWell | PropKind::WashBasinStand | PropKind::WaterCistern => None,
            _ => None,
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::SleepOnBed => "卧榻安枕",
            Self::UseLatrine => "净房如厕",
            Self::WashAtWell => "井台净手浣洗",
            Self::BatheInTub => "混堂热水沐浴",
            Self::EatMeal => "食肆品肴",
            Self::CraftAtStation => "作坊工台营生",
            Self::TradeAtCounter => "市集柜台采买",
            Self::WatchPerformance => "勾栏瓦舍听戏",
            Self::BuyApparel => "布庄置办时衣",
            Self::ClinicTreatment => "回春堂诊脉服药",
            Self::HaulCargo => "脚行运货",
            Self::OfferIncense => "古刹焚香祈福",
            Self::BuyHouseholdSku => "坊市采买百货",
        }
    }
}

/// Mutable actor handle passed into [`execute_civic_action`] identically for Protagonist or NPC.
pub struct CivicActorMut<'a> {
    pub needs: &'a mut CharacterNeeds,
    pub purse_wen: &'a mut u32,
    pub reserved_latrine_stall: &'a mut Option<u8>,
    pub is_protagonist: bool,
}

/// Deterministic completion or refusal status returned by [`execute_civic_action`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CivicActionStatus {
    Succeeded,
    InsufficientCopper { required_wen: u32 },
    StockoutRefused,
    AllStallsOccupied,
    NoAvailableOrder,
}

/// Structured transaction receipt returned by [`execute_civic_action`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CivicActionOutcome {
    pub action: CivicActionKind,
    pub status: CivicActionStatus,
    pub copper_paid_wen: u32,
    pub copper_earned_wen: u32,
    pub tax_remitted_wen: u32,
    pub dish_served: Option<u8>,
    pub stall_used: Option<u8>,
    /// Wave-10 (`M118`): Exact supply commodity consumed/purchased/produced for per-SKU FX parity.
    pub commodity_used: Option<SupplyCommodity>,
    /// Wave-10 (`M118`): True when `BatheInTub` infused real `MugwortHerbs` (`艾草药浴`).
    pub used_herbs: bool,
    /// Wave-10 (`M118`): True when `UseLatrine` consumed real `BambooPaper` (`竹纸洁净`).
    pub used_bamboo_paper: bool,
    /// Wave-10 (`M118`): Exact `SectorBomRecipe` executed during `CraftAtStation`.
    pub crafted_recipe: Option<SectorBomRecipe>,
    pub summary_zh: &'static str,
}

impl CivicActionOutcome {
    #[inline]
    pub const fn succeeded(&self) -> bool {
        matches!(self.status, CivicActionStatus::Succeeded)
    }
}

/// Attempts to reserve one unoccupied privacy-screened latrine stall in `[base_stall, base_stall + span)`.
pub fn reserve_latrine_stall(
    sanitation: &mut SanitationCycleLedger,
    base_stall: u8,
    span: u8,
    start_off: u8,
) -> Option<u8> {
    let count = span.max(1);
    for off in 0..count {
        let s = base_stall + ((start_off.wrapping_add(off)) % count);
        if sanitation.try_reserve_stall(s) {
            return Some(s);
        }
    }
    None
}

/// Completes a reserved latrine visit, releasing the privacy stall, logging waste into the circular
/// sanitation ledger, relieving `bladder_bps`, applying the W9-2 `BambooPaper` cleanliness bonus
/// when paper is stocked, and setting `needs_handwash = true`.
pub fn complete_reserved_latrine_stall(
    stall: u8,
    needs: &mut CharacterNeeds,
    supply_chain: &mut SupplyChainState,
) {
    let paper_before = supply_chain.sanitation.paper_assisted_uses_total;
    supply_chain
        .sanitation
        .complete_latrine_use(stall, &mut supply_chain.venues);
    needs.bladder_bps = 350;
    needs.needs_handwash = true;
    if supply_chain.sanitation.paper_assisted_uses_total > paper_before {
        needs.hygiene_bps = needs
            .hygiene_bps
            .saturating_add(BAMBOO_PAPER_CLEANLINESS_BONUS_BPS)
            .min(10_000);
    }
}

/// Canonical civic fee constants (`文`) shared across Protagonist `[V]` captions and NPC routines.
pub const CIVIC_THEATER_TICKET_WEN: u32 = 14;
pub const CIVIC_WINTER_CLOAK_WEN: u32 = 55;
pub const CIVIC_SUMMER_GAUZE_WEN: u32 = 48;
pub const CIVIC_WORK_TUNIC_WEN: u32 = 32;
pub const CIVIC_CLINIC_FEE_WEN: u32 = 24;
pub const CIVIC_INN_BED_FEE_WEN: u32 = 28;
pub const CIVIC_PROVISION_BUNDLE_WEN: u32 = 16;
pub const CIVIC_INCENSE_FEE_WEN: u32 = 16;
pub const CIVIC_HOUSEHOLD_SKU_DEFAULT_WEN: u32 = 22;

/// Retail copper price (`文`) for purchasing 1 unit of a stocked `SupplyCommodity` via `BuyHouseholdSku`.
#[inline]
pub const fn civic_household_sku_price_wen(commodity: SupplyCommodity) -> u32 {
    match commodity {
        SupplyCommodity::BambooPaper | SupplyCommodity::Soapberry => 12,
        SupplyCommodity::LampOil | SupplyCommodity::TempleIncense => CIVIC_INCENSE_FEE_WEN,
        SupplyCommodity::MugwortHerbs => 18,
        SupplyCommodity::SpicesSalt => 20,
        SupplyCommodity::TeaCakes => 24,
        SupplyCommodity::AgedWine => 26,
        SupplyCommodity::StationeryScrolls => 28,
        SupplyCommodity::WorkTunics => CIVIC_WORK_TUNIC_WEN,
        SupplyCommodity::WovenCloth => 34,
        SupplyCommodity::CeladonWare => 38,
        SupplyCommodity::SummerGauze => CIVIC_SUMMER_GAUZE_WEN,
        SupplyCommodity::WinterCloaks => CIVIC_WINTER_CLOAK_WEN,
        SupplyCommodity::MusicalLutes => 64,
        _ => CIVIC_HOUSEHOLD_SKU_DEFAULT_WEN,
    }
}

/// Primary Qinghe retail venue stocking a given `SupplyCommodity` for `BuyHouseholdSku` parity.
#[inline]
pub const fn civic_household_sku_venue(commodity: SupplyCommodity) -> SupplyVenueId {
    match commodity {
        SupplyCommodity::WinterCloaks
        | SupplyCommodity::SummerGauze
        | SupplyCommodity::WorkTunics
        | SupplyCommodity::WovenCloth
        | SupplyCommodity::RawSilk => SupplyVenueId::TextileWorkshop,
        SupplyCommodity::TempleIncense
        | SupplyCommodity::MugwortHerbs
        | SupplyCommodity::HealingElixirs
        | SupplyCommodity::WildHerbs => SupplyVenueId::ApothecaryHall,
        SupplyCommodity::MusicalLutes => SupplyVenueId::WaziTheater,
        SupplyCommodity::AgedWine
        | SupplyCommodity::TeaCakes
        | SupplyCommodity::SpicesSalt
        | SupplyCommodity::CookedMeals
        | SupplyCommodity::FreshCarp => SupplyVenueId::TavernKitchen,
        SupplyCommodity::ForgedBlades
        | SupplyCommodity::WroughtSteel
        | SupplyCommodity::IronOre => SupplyVenueId::IronSmithy,
        SupplyCommodity::Soapberry => SupplyVenueId::PublicBathhouse,
        SupplyCommodity::RawGrain | SupplyCommodity::MilledFlour => SupplyVenueId::WatermillGranary,
        SupplyCommodity::BambooPaper
        | SupplyCommodity::LampOil
        | SupplyCommodity::CeladonWare
        | SupplyCommodity::StationeryScrolls
        | SupplyCommodity::CharcoalFuel
        | SupplyCommodity::CleanWater
        | SupplyCommodity::NightsoilCompost => SupplyVenueId::MarketStalls,
    }
}

/// Single conserved civic transaction executor shared identically by Protagonist `[V]` fixtures
/// and living NPCs (`PARITY-3`).
///
/// Conserves total copper bit-for-bit across `supply_chain.treasuries + gastronomy.guild_kitchen_copper + purses`,
/// consumes real physical stock, enforces privacy-screened latrine stall capacity, and refuses
/// phantom goods/services whenever stock or stalls are depleted.
pub fn execute_civic_action(
    action: CivicActionKind,
    actor: CivicActorMut<'_>,
    venue_id: Option<SupplyVenueId>,
    supply_chain: &mut SupplyChainState,
    gastronomy: &mut GastronomyState,
    dish_id: u8,
) -> CivicActionOutcome {
    let mut out = CivicActionOutcome {
        action,
        status: CivicActionStatus::Succeeded,
        copper_paid_wen: 0,
        copper_earned_wen: 0,
        tax_remitted_wen: 0,
        dish_served: None,
        stall_used: None,
        commodity_used: None,
        used_herbs: false,
        used_bamboo_paper: false,
        crafted_recipe: None,
        summary_zh: action.label_zh(),
    };

    match action {
        CivicActionKind::BatheInTub => {
            let fee = supply_chain.bathhouse.bath_fee_wen;
            let has_stock = supply_chain.bathhouse.charcoal_units >= 1
                && supply_chain.bathhouse.water_units >= 2
                && supply_chain.bathhouse.soapberry_units >= 1;
            if !has_stock {
                let _ = supply_chain
                    .bathhouse
                    .serve_bather(actor.purse_wen, &mut supply_chain.treasuries);
                out.status = CivicActionStatus::StockoutRefused;
                out.summary_zh = "混堂炭水皂角暂罄，无法热水沐浴";
                return out;
            }
            if *actor.purse_wen < fee {
                out.status = CivicActionStatus::InsufficientCopper { required_wen: fee };
                out.summary_zh = "盘缠不足，暂无法入浴";
                return out;
            }
            let tax_before = supply_chain.treasuries.total_tax_collected_wen;
            let (served, used_herbs) = supply_chain
                .bathhouse
                .serve_bather_with_herbs(actor.purse_wen, &mut supply_chain.treasuries);
            if served {
                let mut hygiene_gain = 4_400u16;
                let mut fatigue_relief = 650u16;
                let mut stress_relief = 950u16;
                if used_herbs {
                    hygiene_gain = hygiene_gain.saturating_add(HERBAL_BATH_HYGIENE_BONUS_BPS);
                    fatigue_relief = fatigue_relief.saturating_add(HERBAL_BATH_FATIGUE_BONUS_BPS);
                    stress_relief = stress_relief.saturating_add(300);
                }
                actor.needs.hygiene_bps = actor
                    .needs
                    .hygiene_bps
                    .saturating_add(hygiene_gain)
                    .min(10_000);
                actor.needs.warmth_bps = 5_600;
                actor.needs.stress_bps = actor.needs.stress_bps.saturating_sub(stress_relief);
                actor.needs.fatigue_bps = actor.needs.fatigue_bps.saturating_sub(fatigue_relief);
                actor.needs.needs_handwash = false;
                out.copper_paid_wen = fee;
                out.tax_remitted_wen = supply_chain
                    .treasuries
                    .total_tax_collected_wen
                    .saturating_sub(tax_before) as u32;
                out.used_herbs = used_herbs;
                out.commodity_used = Some(if used_herbs {
                    SupplyCommodity::MugwortHerbs
                } else {
                    SupplyCommodity::Soapberry
                });
                out.summary_zh = if used_herbs {
                    "清泉混堂艾草药浴·舒筋解乏"
                } else {
                    "清泉混堂热水沐浴·神清气爽"
                };
            } else {
                out.status = CivicActionStatus::StockoutRefused;
                out.summary_zh = "混堂炭水皂角暂罄，无法热水沐浴";
            }
        }
        CivicActionKind::UseLatrine => {
            let stall_opt = if let Some(held) = actor.reserved_latrine_stall.take() {
                Some(held)
            } else {
                let (base, span) = if dish_id == 1 { (3u8, 3u8) } else { (0u8, 6u8) };
                reserve_latrine_stall(&mut supply_chain.sanitation, base, span, 0)
            };
            let Some(stall) = stall_opt else {
                out.status = CivicActionStatus::AllStallsOccupied;
                out.summary_zh = "净房隔间暂满，请于影壁外候位";
                return out;
            };
            let paper_before = supply_chain.sanitation.paper_assisted_uses_total;
            complete_reserved_latrine_stall(stall, actor.needs, supply_chain);
            let used_paper = supply_chain.sanitation.paper_assisted_uses_total > paper_before;
            out.stall_used = Some(stall);
            out.used_bamboo_paper = used_paper;
            out.commodity_used = Some(if used_paper {
                SupplyCommodity::BambooPaper
            } else {
                SupplyCommodity::CleanWater
            });
            out.summary_zh = if used_paper {
                "净房竹纸如厕毕·待井台净手"
            } else {
                "净房隔间如厕毕·待井台净手"
            };
        }
        CivicActionKind::WashAtWell => {
            out.commodity_used = Some(SupplyCommodity::CleanWater);
            let is_indoor_basin = dish_id == 1;
            if actor.needs.needs_handwash {
                actor.needs.needs_handwash = false;
                actor.needs.hygiene_bps = actor.needs.hygiene_bps.saturating_add(550).min(10_000);
                actor.needs.thirst_bps = actor.needs.thirst_bps.saturating_sub(600);
                out.summary_zh = if is_indoor_basin {
                    "盥洗铜盆 · 清水净手"
                } else {
                    "井台清水净手清润"
                };
            } else {
                actor.needs.hygiene_bps = actor.needs.hygiene_bps.saturating_add(2_400).min(10_000);
                actor.needs.thirst_bps = actor.needs.thirst_bps.saturating_sub(3_800);
                out.summary_zh = if is_indoor_basin {
                    "盥洗铜盆 · 清水净手"
                } else {
                    "井台汲取清泉浣洗解渴"
                };
            }
        }
        CivicActionKind::WatchPerformance => {
            if *actor.purse_wen < CIVIC_THEATER_TICKET_WEN {
                out.status = CivicActionStatus::InsufficientCopper {
                    required_wen: CIVIC_THEATER_TICKET_WEN,
                };
                out.summary_zh = "盘缠不足，瓦舍门外驻足听曲";
                return out;
            }
            let tax_before = supply_chain.treasuries.total_tax_collected_wen;
            if supply_chain.sell_theater_ticket(actor.purse_wen, CIVIC_THEATER_TICKET_WEN) {
                actor.needs.leisure_bps = actor.needs.leisure_bps.saturating_sub(4_400);
                actor.needs.stress_bps = actor.needs.stress_bps.saturating_sub(950);
                actor.needs.social_bps = actor.needs.social_bps.saturating_add(520).min(10_000);
                out.copper_paid_wen = CIVIC_THEATER_TICKET_WEN;
                out.tax_remitted_wen = supply_chain
                    .treasuries
                    .total_tax_collected_wen
                    .saturating_sub(tax_before) as u32;
                out.commodity_used = Some(SupplyCommodity::MusicalLutes);
                out.summary_zh = "清河瓦舍购票听戏·怡情解乏";
            } else {
                out.status = CivicActionStatus::InsufficientCopper {
                    required_wen: CIVIC_THEATER_TICKET_WEN,
                };
            }
        }
        CivicActionKind::BuyApparel => {
            // `dish_id` selects seasonal/work apparel mode:
            // `0 = WinterCloaks`, `1 = SummerGauze`, `2 = WorkTunics`.
            let (commodity, price, stockout_msg, ok_msg) = match dish_id {
                1 => (
                    SupplyCommodity::SummerGauze,
                    CIVIC_SUMMER_GAUZE_WEN,
                    "锦绣布庄暑纱衣暂罄，待织造补货",
                    "锦绣布庄置办蝉翼暑纱衣",
                ),
                2 => (
                    SupplyCommodity::WorkTunics,
                    CIVIC_WORK_TUNIC_WEN,
                    "锦绣布庄青布工衣暂罄，待缝制补货",
                    "锦绣布庄置办青布工衣",
                ),
                _ => (
                    SupplyCommodity::WinterCloaks,
                    CIVIC_WINTER_CLOAK_WEN,
                    "锦绣布庄寒氅暂罄，待织造补货",
                    "锦绣布庄置办宋锦寒氅",
                ),
            };
            if supply_chain
                .venues
                .venue_qty(SupplyVenueId::TextileWorkshop, commodity)
                == 0
            {
                out.status = CivicActionStatus::StockoutRefused;
                out.summary_zh = stockout_msg;
                return out;
            }
            if *actor.purse_wen < price {
                out.status = CivicActionStatus::InsufficientCopper {
                    required_wen: price,
                };
                out.summary_zh = "盘缠不足，布庄询价未购";
                return out;
            }
            let tax_before = supply_chain.treasuries.total_tax_collected_wen;
            let bought = match commodity {
                SupplyCommodity::SummerGauze => {
                    supply_chain.sell_summer_gauze(actor.purse_wen, price)
                }
                SupplyCommodity::WorkTunics => supply_chain.sell_work_tunic(actor.purse_wen, price),
                _ => supply_chain.sell_winter_cloak(actor.purse_wen, price),
            };
            if bought {
                match commodity {
                    SupplyCommodity::SummerGauze => {
                        actor.needs.has_summer_gauze = true;
                        actor.needs.apparel_wear_bps = 9_600;
                        actor.needs.warmth_bps = actor.needs.warmth_bps.min(5_200);
                        actor.needs.stress_bps = actor.needs.stress_bps.saturating_sub(250);
                    }
                    SupplyCommodity::WorkTunics => {
                        actor.needs.apparel_wear_bps = 9_800;
                    }
                    _ => {
                        actor.needs.has_winter_cloak = true;
                        actor.needs.apparel_wear_bps = 9_600;
                        actor.needs.warmth_bps = actor.needs.warmth_bps.max(5_400);
                    }
                }
                out.copper_paid_wen = price;
                out.tax_remitted_wen = supply_chain
                    .treasuries
                    .total_tax_collected_wen
                    .saturating_sub(tax_before) as u32;
                out.dish_served = Some(commodity as u8);
                out.commodity_used = Some(commodity);
                out.summary_zh = ok_msg;
            } else {
                out.status = CivicActionStatus::StockoutRefused;
                out.summary_zh = stockout_msg;
            }
        }
        CivicActionKind::ClinicTreatment => {
            if supply_chain.venues.venue_qty(
                SupplyVenueId::ApothecaryHall,
                SupplyCommodity::HealingElixirs,
            ) == 0
            {
                out.status = CivicActionStatus::StockoutRefused;
                out.summary_zh = "回春堂汤药暂罄，待炮制补货";
                return out;
            }
            if *actor.purse_wen < CIVIC_CLINIC_FEE_WEN {
                out.status = CivicActionStatus::InsufficientCopper {
                    required_wen: CIVIC_CLINIC_FEE_WEN,
                };
                out.summary_zh = "盘缠不足，暂未抓药";
                return out;
            }
            let tax_before = supply_chain.treasuries.total_tax_collected_wen;
            if supply_chain.dispense_clinic_elixir(actor.purse_wen, CIVIC_CLINIC_FEE_WEN) {
                actor.needs.health_bps = actor.needs.health_bps.saturating_add(2_600).min(10_000);
                actor.needs.stress_bps = actor.needs.stress_bps.saturating_sub(1_200);
                out.copper_paid_wen = CIVIC_CLINIC_FEE_WEN;
                out.tax_remitted_wen = supply_chain
                    .treasuries
                    .total_tax_collected_wen
                    .saturating_sub(tax_before) as u32;
                out.commodity_used = Some(SupplyCommodity::HealingElixirs);
                out.summary_zh = "回春堂诊脉服药·回春安康";
            } else {
                out.status = CivicActionStatus::StockoutRefused;
            }
        }
        CivicActionKind::EatMeal => {
            let idx = (dish_id as usize).min(SONG_DISH_COUNT - 1);
            // Wave-11 (`P3.1` / `RC-6.1`): Dining tables inside residential `民居` dwellings serve
            // a free (`0文`) home family meal backed by real household grain+fuel pantry stock —
            // NEVER charging street-restaurant fees!
            if venue_id == Some(SupplyVenueId::HouseholdQuarter) {
                let n = supply_chain.pantries.slots.len();
                let start = idx % n.max(1);
                let stocked_slot = (0..n).map(|off| (start + off) % n).find(|&s| {
                    let slot = &supply_chain.pantries.slots[s];
                    slot.grain_units > 0 && slot.fuel_units > 0
                });
                let Some(slot_idx) = stocked_slot else {
                    out.status = CivicActionStatus::StockoutRefused;
                    out.summary_zh = "安居私厨粮薪暂罄，请先赴市集采买";
                    return out;
                };
                if supply_chain.pantries.consume_household_supper(slot_idx) {
                    actor.needs.hunger_bps = actor.needs.hunger_bps.saturating_sub(3_800);
                    actor.needs.thirst_bps = actor.needs.thirst_bps.saturating_sub(1_200);
                    actor.needs.bladder_bps =
                        actor.needs.bladder_bps.saturating_add(450).min(10_000);
                    actor.needs.social_bps = actor.needs.social_bps.saturating_add(550).min(10_000);
                    actor.needs.stress_bps = actor.needs.stress_bps.saturating_sub(520);
                    actor.needs.warmth_bps = actor.needs.warmth_bps.max(5_400);
                    out.copper_paid_wen = 0;
                    out.dish_served = Some(idx as u8);
                    out.commodity_used = Some(SupplyCommodity::CookedMeals);
                    out.summary_zh = "安居私厨 · 家常便饭";
                } else {
                    out.status = CivicActionStatus::StockoutRefused;
                    out.summary_zh = "安居私厨粮薪暂罄，请先赴市集采买";
                }
                return out;
            }
            if gastronomy.dish_stock[idx] == 0 {
                out.status = CivicActionStatus::StockoutRefused;
                out.summary_zh = "食肆此肴暂罄，待灶台补烹";
                return out;
            }
            let price = u32::from(SONG_MENU[idx].base_price_wen);
            if *actor.purse_wen < price {
                out.status = CivicActionStatus::InsufficientCopper {
                    required_wen: price,
                };
                out.summary_zh = "盘缠不足，暂未点菜";
                return out;
            }
            if let Some((paid, spec)) = gastronomy.serve_patron_dish(idx as u8, actor.purse_wen) {
                actor.needs.hunger_bps = actor.needs.hunger_bps.saturating_sub(spec.satiety_bps);
                actor.needs.thirst_bps = actor.needs.thirst_bps.saturating_sub(spec.hydration_bps);
                actor.needs.bladder_bps = actor
                    .needs
                    .bladder_bps
                    .saturating_add((spec.hydration_bps / 4).max(350))
                    .min(10_000);
                actor.needs.social_bps = actor.needs.social_bps.saturating_add(450).min(10_000);
                actor.needs.stress_bps = actor.needs.stress_bps.saturating_sub(420);
                out.copper_paid_wen = paid;
                out.dish_served = Some(idx as u8);
                out.commodity_used = Some(SupplyCommodity::CookedMeals);
                out.summary_zh = spec.name_zh;
            } else {
                out.status = CivicActionStatus::StockoutRefused;
                out.summary_zh = "食肆此肴暂罄，待灶台补烹";
            }
        }
        CivicActionKind::SleepOnBed => {
            let fee = if venue_id == Some(SupplyVenueId::HouseholdQuarter) {
                0
            } else {
                CIVIC_INN_BED_FEE_WEN
            };
            if fee > 0 {
                if *actor.purse_wen < fee {
                    out.status = CivicActionStatus::InsufficientCopper { required_wen: fee };
                    out.summary_zh = "盘缠不足，暂无法投宿";
                    return out;
                }
                let tax_before = supply_chain.treasuries.total_tax_collected_wen;
                let _ = supply_chain.treasuries.collect_revenue(
                    actor.purse_wen,
                    SectorKind::Kitchen,
                    fee,
                    200,
                );
                out.copper_paid_wen = fee;
                out.tax_remitted_wen = supply_chain
                    .treasuries
                    .total_tax_collected_wen
                    .saturating_sub(tax_before) as u32;
            }
            // Strictly NO magic hygiene recovery during sleep (`L1` invariant)!
            actor.needs.fatigue_bps = actor.needs.fatigue_bps.saturating_sub(2_600);
            actor.needs.stress_bps = actor.needs.stress_bps.saturating_sub(800);
            out.commodity_used = Some(SupplyCommodity::LampOil);
            out.summary_zh = if fee == 0 {
                "归安居坊民居安寝·养足精神"
            } else {
                "清河酒楼客栈投宿安寝"
            };
        }
        CivicActionKind::CraftAtStation => {
            let recipes: &[SectorBomRecipe] = match venue_id {
                Some(SupplyVenueId::WatermillGranary) => &[
                    SectorBomRecipe::MillGrainToFlour,
                    SectorBomRecipe::PressBambooPaper,
                ],
                Some(SupplyVenueId::IronSmithy) => &[
                    SectorBomRecipe::ForgeMartialBlade,
                    SectorBomRecipe::SmeltWroughtSteel,
                ],
                Some(SupplyVenueId::TextileWorkshop) => &[
                    SectorBomRecipe::WeaveSummerGauze,
                    SectorBomRecipe::TailorWorkTunic,
                    SectorBomRecipe::TailorWinterCloak,
                    SectorBomRecipe::WeaveSongCloth,
                ],
                Some(SupplyVenueId::ApothecaryHall) => &[
                    SectorBomRecipe::BrewHealingElixir,
                    SectorBomRecipe::BlendMugwortBathHerbs,
                    SectorBomRecipe::RollTempleIncense,
                ],
                Some(SupplyVenueId::WaziTheater) => &[SectorBomRecipe::CraftMusicalLute],
                Some(SupplyVenueId::TavernKitchen) => &[
                    SectorBomRecipe::CookFlourMeals,
                    SectorBomRecipe::RoastTeaCakes,
                    SectorBomRecipe::BrewAgedWine,
                ],
                _ => &[
                    SectorBomRecipe::CookFlourMeals,
                    SectorBomRecipe::MillGrainToFlour,
                    SectorBomRecipe::PressBambooPaper,
                ],
            };
            let purse_before = *actor.purse_wen;
            let mut crafted_recipe = None;
            if let Some(best_recipe) = supply_chain.venues.select_adaptive_bom_recipe(recipes) {
                let wbps = supply_chain.wage_bps[best_recipe.sector() as usize];
                if supply_chain.venues.execute_bom_step_with_wage_bps(
                    best_recipe,
                    &mut supply_chain.treasuries,
                    actor.purse_wen,
                    wbps,
                ) {
                    crafted_recipe = Some(best_recipe);
                }
            }
            if crafted_recipe.is_none() {
                for &recipe in recipes {
                    let wbps = supply_chain.wage_bps[recipe.sector() as usize];
                    if supply_chain.venues.execute_bom_step_with_wage_bps(
                        recipe,
                        &mut supply_chain.treasuries,
                        actor.purse_wen,
                        wbps,
                    ) {
                        crafted_recipe = Some(recipe);
                        break;
                    }
                }
            }
            if let Some(recipe) = crafted_recipe {
                out.copper_earned_wen = actor.purse_wen.saturating_sub(purse_before);
                out.crafted_recipe = Some(recipe);
                out.commodity_used = Some(recipe.output().0);
                actor.needs.fatigue_bps = actor.needs.fatigue_bps.saturating_add(120).min(10_000);
                actor.needs.hygiene_bps = actor.needs.hygiene_bps.saturating_sub(80);
                out.summary_zh = "作坊工台完成一道实料工艺";
            } else {
                out.status = CivicActionStatus::StockoutRefused;
                out.summary_zh = "作坊原料暂缺，无法空手造物";
            }
        }
        CivicActionKind::TradeAtCounter => {
            if *actor.purse_wen < CIVIC_PROVISION_BUNDLE_WEN {
                out.status = CivicActionStatus::InsufficientCopper {
                    required_wen: CIVIC_PROVISION_BUNDLE_WEN,
                };
                out.summary_zh = "盘缠不足，暂未采买粮面薪炭";
                return out;
            }
            let tax_before = supply_chain.treasuries.total_tax_collected_wen;
            if supply_chain.pantries.buy_pantry_provisions(
                0,
                actor.purse_wen,
                &mut supply_chain.venues,
                &mut supply_chain.treasuries,
            ) {
                out.copper_paid_wen = CIVIC_PROVISION_BUNDLE_WEN;
                out.tax_remitted_wen = supply_chain
                    .treasuries
                    .total_tax_collected_wen
                    .saturating_sub(tax_before) as u32;
                out.commodity_used = Some(SupplyCommodity::MilledFlour);
                out.summary_zh = "市集采买粮面薪炭入厨";
            } else {
                out.status = CivicActionStatus::StockoutRefused;
                out.summary_zh = "市集麦面或薪炭暂罄";
            }
        }
        CivicActionKind::HaulCargo => {
            let prefer_kind = if venue_id == Some(SupplyVenueId::LatrineSanitation) {
                CarrierKind::SanitationCarrier
            } else {
                CarrierKind::FootPorter
            };
            let carrier_id = if actor.is_protagonist { 9_001 } else { 9_002 };
            let order_id = supply_chain
                .jobs
                .orders
                .iter()
                .find(|o| o.status == CarrierOrderStatus::Open && o.carrier_kind == prefer_kind)
                .or_else(|| {
                    supply_chain
                        .jobs
                        .orders
                        .iter()
                        .find(|o| o.status == CarrierOrderStatus::Open)
                })
                .map(|o| (o.id, o.carrier_kind, o.commodity));
            let Some((oid, okind, ocomm)) = order_id else {
                out.status = CivicActionStatus::NoAvailableOrder;
                out.summary_zh = "脚行暂无待运货单";
                return out;
            };
            if !supply_chain.jobs.claim_order(oid, carrier_id, okind) {
                out.status = CivicActionStatus::NoAvailableOrder;
                return out;
            }
            let picked = supply_chain.jobs.pickup_order(
                oid,
                carrier_id,
                &mut supply_chain.venues,
                &mut supply_chain.sanitation,
            );
            if picked == 0 {
                out.status = CivicActionStatus::StockoutRefused;
                out.summary_zh = "货栈实存不足，货单已退";
                return out;
            }
            let purse_before = *actor.purse_wen;
            let delivered = supply_chain.jobs.deliver_order(
                oid,
                carrier_id,
                &mut supply_chain.venues,
                &mut supply_chain.sanitation,
                &mut supply_chain.bathhouse,
                &mut supply_chain.treasuries,
                actor.purse_wen,
            );
            if delivered > 0 {
                out.copper_earned_wen = actor.purse_wen.saturating_sub(purse_before);
                out.commodity_used = Some(ocomm);
                actor.needs.fatigue_bps = actor.needs.fatigue_bps.saturating_add(160).min(10_000);
                actor.needs.hygiene_bps = actor.needs.hygiene_bps.saturating_sub(110);
                out.summary_zh = "脚行搬运实货送达领工钱";
            } else {
                out.status = CivicActionStatus::StockoutRefused;
            }
        }
        CivicActionKind::OfferIncense => {
            let has_incense = supply_chain.venues.venue_qty(
                SupplyVenueId::ApothecaryHall,
                SupplyCommodity::TempleIncense,
            ) > 0
                || supply_chain
                    .venues
                    .venue_qty(SupplyVenueId::MarketStalls, SupplyCommodity::TempleIncense)
                    > 0;
            if !has_incense {
                out.status = CivicActionStatus::StockoutRefused;
                out.summary_zh = "古刹线香檀炷暂罄，待药坊制香补货";
                return out;
            }
            if *actor.purse_wen < CIVIC_INCENSE_FEE_WEN {
                out.status = CivicActionStatus::InsufficientCopper {
                    required_wen: CIVIC_INCENSE_FEE_WEN,
                };
                out.summary_zh = "盘缠不足，暂以清心默礼";
                return out;
            }
            let tax_before = supply_chain.treasuries.total_tax_collected_wen;
            if supply_chain.offer_shrine_incense(actor.purse_wen, CIVIC_INCENSE_FEE_WEN) {
                actor.needs.stress_bps = actor.needs.stress_bps.saturating_sub(1_100);
                actor.needs.leisure_bps = actor.needs.leisure_bps.saturating_sub(2_400);
                actor.needs.social_bps = actor.needs.social_bps.saturating_add(320).min(10_000);
                out.copper_paid_wen = CIVIC_INCENSE_FEE_WEN;
                out.tax_remitted_wen = supply_chain
                    .treasuries
                    .total_tax_collected_wen
                    .saturating_sub(tax_before) as u32;
                out.dish_served = Some(SupplyCommodity::TempleIncense as u8);
                out.commodity_used = Some(SupplyCommodity::TempleIncense);
                out.summary_zh = "西竹古刹焚香祈福·心境澄明";
            } else {
                out.status = CivicActionStatus::StockoutRefused;
                out.summary_zh = "古刹线香檀炷暂罄，待药坊制香补货";
            }
        }
        CivicActionKind::BuyHouseholdSku => {
            // `dish_id` encodes `SupplyCommodity as u8`; `0` defaults to `LampOil` (daily staple).
            let commodity = if dish_id == 0 || usize::from(dish_id) >= SUPPLY_COMMODITY_COUNT {
                SupplyCommodity::LampOil
            } else {
                SupplyCommodity::ALL[usize::from(dish_id)]
            };
            let candidates = [
                venue_id.unwrap_or(SupplyVenueId::MarketStalls),
                civic_household_sku_venue(commodity),
                SupplyVenueId::MarketStalls,
            ];
            let actual_venue = candidates
                .into_iter()
                .find(|&v| supply_chain.venues.venue_qty(v, commodity) > 0);
            let Some(stock_venue) = actual_venue else {
                out.status = CivicActionStatus::StockoutRefused;
                out.summary_zh = "坊市此货暂罄，待作坊脚行补货";
                return out;
            };
            let price = civic_household_sku_price_wen(commodity);
            if *actor.purse_wen < price {
                out.status = CivicActionStatus::InsufficientCopper {
                    required_wen: price,
                };
                out.summary_zh = "盘缠不足，暂未购置百货";
                return out;
            }
            let tax_before = supply_chain.treasuries.total_tax_collected_wen;
            if supply_chain.sell_venue_commodity(stock_venue, commodity, actor.purse_wen, price) {
                match commodity {
                    SupplyCommodity::LampOil
                    | SupplyCommodity::TempleIncense
                    | SupplyCommodity::BambooPaper
                    | SupplyCommodity::Soapberry
                    | SupplyCommodity::MugwortHerbs => {
                        actor.needs.stress_bps = actor.needs.stress_bps.saturating_sub(380);
                        actor.needs.hygiene_bps =
                            actor.needs.hygiene_bps.saturating_add(240).min(10_000);
                        actor.needs.leisure_bps = actor.needs.leisure_bps.saturating_sub(450);
                    }
                    SupplyCommodity::CeladonWare
                    | SupplyCommodity::StationeryScrolls
                    | SupplyCommodity::MusicalLutes => {
                        actor.needs.leisure_bps = actor.needs.leisure_bps.saturating_sub(1_400);
                        actor.needs.stress_bps = actor.needs.stress_bps.saturating_sub(620);
                        actor.needs.social_bps =
                            actor.needs.social_bps.saturating_add(360).min(10_000);
                    }
                    SupplyCommodity::SummerGauze => {
                        actor.needs.has_summer_gauze = true;
                        actor.needs.apparel_wear_bps = 9_600;
                        actor.needs.warmth_bps = actor.needs.warmth_bps.min(5_200);
                    }
                    SupplyCommodity::WorkTunics => {
                        actor.needs.apparel_wear_bps = 9_800;
                    }
                    SupplyCommodity::WinterCloaks => {
                        actor.needs.has_winter_cloak = true;
                        actor.needs.apparel_wear_bps = 9_600;
                        actor.needs.warmth_bps = actor.needs.warmth_bps.max(5_400);
                    }
                    _ => {
                        actor.needs.thirst_bps = actor.needs.thirst_bps.saturating_sub(600);
                        actor.needs.leisure_bps = actor.needs.leisure_bps.saturating_sub(850);
                        actor.needs.stress_bps = actor.needs.stress_bps.saturating_sub(420);
                    }
                }
                out.copper_paid_wen = price;
                out.tax_remitted_wen = supply_chain
                    .treasuries
                    .total_tax_collected_wen
                    .saturating_sub(tax_before) as u32;
                out.dish_served = Some(commodity as u8);
                out.commodity_used = Some(commodity);
                out.summary_zh = commodity.name_zh();
            } else {
                out.status = CivicActionStatus::StockoutRefused;
                out.summary_zh = "坊市此货暂罄，待作坊脚行补货";
            }
        }
    }

    out
}

#[cfg(test)]
mod u5_outer_fast_path_tests {
    use super::*;
    use jianghu_core::RngService;

    #[test]
    fn u5_qinghe_hub_colliders_stay_strictly_inside_outer_fast_path_bound() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        const MAX_HUB: i32 = 285_000;
        for w in &scene.walls {
            assert!(
                w.min_x.abs() <= MAX_HUB
                    && w.max_x.abs() <= MAX_HUB
                    && w.min_z.abs() <= MAX_HUB
                    && w.max_z.abs() <= MAX_HUB,
                "wall exceeded outer fast-path bound: {w:?}"
            );
        }
        for p in &scene.props {
            assert!(
                p.x_mm.abs() <= MAX_HUB && p.z_mm.abs() <= MAX_HUB,
                "prop exceeded outer fast-path bound: ({}, {})",
                p.x_mm,
                p.z_mm
            );
        }
        for b in &scene.buildings {
            assert!(
                b.min_x.abs() <= MAX_HUB
                    && b.max_x.abs() <= MAX_HUB
                    && b.min_z.abs() <= MAX_HUB
                    && b.max_z.abs() <= MAX_HUB,
                "building exceeded outer fast-path bound"
            );
        }
        for r in &scene.terrain_ramps {
            assert!(
                r.min_x.abs() <= MAX_HUB
                    && r.max_x.abs() <= MAX_HUB
                    && r.min_z.abs() <= MAX_HUB
                    && r.max_z.abs() <= MAX_HUB
            );
        }
        for pl in &scene.terrain_platforms {
            assert!(
                pl.min_x.abs() <= MAX_HUB
                    && pl.max_x.abs() <= MAX_HUB
                    && pl.min_z.abs() <= MAX_HUB
                    && pl.max_z.abs() <= MAX_HUB
            );
        }
        for wt in &scene.watchtowers {
            assert!(wt.x_mm.abs() <= MAX_HUB && wt.z_mm.abs() <= MAX_HUB);
        }
        for fh in &scene.rural_farmhouses {
            assert!(fh.x_mm.abs() <= MAX_HUB && fh.z_mm.abs() <= MAX_HUB);
        }
        for ck in &scene.woodland_creeks {
            assert!(
                ck.min_x.abs() <= MAX_HUB
                    && ck.max_x.abs() <= MAX_HUB
                    && ck.min_z.abs() <= MAX_HUB
                    && ck.max_z.abs() <= MAX_HUB
            );
        }
    }

    fn step_character_body_full_ref(
        body: &mut CharacterBody,
        intent: CharacterMoveIntent,
        scene: &SettlementScene,
        prev_xz: (i32, i32),
    ) -> CharacterStepOutcome {
        let prev_b = body.active_building;
        let prev_floor = body.floor_level;
        let prev_elev = body.elevation_mm;

        if let Some(target_yaw) = intent.target_yaw_u16
            && intent.turn_cap_u16 > 0
        {
            body.yaw_u16 = turn_towards_u16(body.yaw_u16, target_yaw, intent.turn_cap_u16);
        }
        if !intent.position_pre_integrated {
            body.vx_mm = intent.desire_vx_mm;
            body.vz_mm = intent.desire_vz_mm;
            body.x_mm = prev_xz.0 + ((body.vx_mm * DT_60HZ_Q16) >> 16);
            body.z_mm = prev_xz.1 + ((body.vz_mm * DT_60HZ_Q16) >> 16);
        }
        let intended_xz = (body.x_mm, body.z_mm);
        let intended_in_qinghe_water = if intent.enforce_water_guard
            && prev_floor == 0
            && intended_xz.0.abs() <= SettlementScene::CANAL_HALF_LENGTH_MM
            && intended_xz.1 > scene.canal_min_z - body.radius_mm
            && intended_xz.1 < scene.canal_max_z + body.radius_mm
        {
            let on_bridge = scene.bridges.iter().any(|b| {
                intended_xz.0 >= b.min_x + body.radius_mm
                    && intended_xz.0 <= b.max_x - body.radius_mm
            });
            let on_pier = scene.piers.iter().any(|p| {
                intended_xz.0 >= p.min_x + body.radius_mm
                    && intended_xz.0 <= p.max_x - body.radius_mm
                    && intended_xz.1 >= p.min_z - body.radius_mm
                    && intended_xz.1 <= p.max_z - body.radius_mm
            });
            !on_bridge && !on_pier
        } else {
            false
        };
        let bumped_door = scene.resolve_circle_collision_at_floor(
            &mut body.x_mm,
            &mut body.z_mm,
            body.radius_mm,
            intent.allow_smooth_door,
            prev_floor,
            prev_b,
        );
        if prev_floor > 0 && prev_b.is_none() {
            scene.resolve_macro_interior_collision(
                &mut body.x_mm,
                &mut body.z_mm,
                body.radius_mm,
                prev_elev,
            );
        }
        if prev_floor == 0 {
            let _ = resolve_macro_civic_annex_props(
                &mut body.x_mm,
                &mut body.z_mm,
                body.radius_mm,
                intent.outer_region,
                scene,
            );
        }
        if intent.enforce_building_exclusion {
            for b in &scene.buildings {
                if body.x_mm >= b.min_x - body.radius_mm
                    && body.x_mm <= b.max_x + body.radius_mm
                    && body.z_mm >= b.min_z - body.radius_mm
                    && body.z_mm <= b.max_z + body.radius_mm
                {
                    let _ = push_out_of_aabb_2d(
                        &mut body.x_mm,
                        &mut body.z_mm,
                        b.min_x,
                        b.max_x,
                        b.min_z,
                        b.max_z,
                        body.radius_mm,
                    );
                }
            }
        }
        let mut water_blocked = intended_in_qinghe_water && (body.x_mm, body.z_mm) != intended_xz;
        if intent.enforce_water_guard
            && prev_floor == 0
            && (body.x_mm.abs() > 300_000 || body.z_mm.abs() > 300_000)
        {
            if linan::SITE.contains(body.x_mm, body.z_mm) {
                if linan::support(body.x_mm, body.z_mm).is_none() {
                    let constrained =
                        linan::constrain_step(prev_xz, (body.x_mm, body.z_mm), body.radius_mm);
                    if linan::support(constrained.0, constrained.1).is_some() {
                        (body.x_mm, body.z_mm) = constrained;
                    } else {
                        (body.x_mm, body.z_mm) = prev_xz;
                    }
                    water_blocked = true;
                }
            } else {
                let water_margin = body.radius_mm.max(OUTER_WATER_CLEARANCE_MM);
                for &(wx0, wx1, wz0, wz1) in &macro_city_water_boxes_mm()[1..] {
                    if push_out_of_aabb_2d(
                        &mut body.x_mm,
                        &mut body.z_mm,
                        wx0,
                        wx1,
                        wz0,
                        wz1,
                        water_margin,
                    ) {
                        water_blocked = true;
                    }
                }
            }
        }
        let (terr_y, terrain_label) =
            scene.terrain_height_at(body.x_mm, body.z_mm, prev_elev.max(body.elevation_mm));
        let cur_b = scene
            .building_containing(body.x_mm, body.z_mm)
            .map(|b| b.id);
        body.active_building = cur_b;
        let mut on_stair = false;
        let mut stair_floor_changed = false;
        if let Some(bid) = cur_b {
            let start_floor = if prev_b == Some(bid) { prev_floor } else { 0 };
            let (new_floor, stair_elev_mm, st_flag) =
                scene.sample_stair_and_elevation(Some(bid), body.x_mm, body.z_mm, start_floor);
            on_stair = st_flag;
            stair_floor_changed = new_floor != prev_floor;
            body.floor_level = new_floor;
            body.elevation_mm = if new_floor > 0 || st_flag {
                stair_elev_mm
            } else {
                scene.building_base_y_mm(bid).max(terr_y)
            };
        } else {
            body.floor_level = 0;
            body.elevation_mm = terr_y;
        }
        body.is_indoors = body.active_building.is_some()
            || scene.macro_interior_room_at(body.x_mm, body.z_mm).is_some();
        let (actual_ds_mm, eff_speed_mm_s, wall_blocked) = body.apply_post_collision_gait(
            prev_xz,
            intended_xz,
            intent.stride_phase_per_mm,
            intent.stride_phase_max_inc,
            intent.run_speed_threshold_mm_s,
            intent.update_locomotion_gait,
        );
        CharacterStepOutcome {
            bumped_door,
            water_blocked,
            wall_blocked,
            on_stair,
            stair_floor_changed,
            actual_ds_mm,
            eff_speed_mm_s,
            terrain_label,
        }
    }

    #[test]
    fn u5_outer_fast_path_matches_full_step_across_outer_cities_and_boundary() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let mut probes: Vec<(i32, i32, Option<WorldRegionId>)> = Vec::new();
        for m in &scene.macro_interiors {
            for dx in [-18_000, -4_000, 0, 4_000, 18_000] {
                for dz in [-18_000, -4_000, 0, 4_000, 18_000] {
                    probes.push((m.anchor_x_mm + dx, m.anchor_z_mm + dz, Some(m.region)));
                }
            }
        }
        for a in &scene.macro_civic_annexes {
            probes.push((a.entry_x_mm, a.entry_z_mm, Some(a.region)));
            probes.push((a.center_x_mm, a.center_z_mm, Some(a.region)));
        }
        for &(wx0, wx1, wz0, wz1) in macro_city_water_boxes_mm() {
            probes.push(((wx0 + wx1) / 2, (wz0 + wz1) / 2, None));
            probes.push((wx0 - 200, (wz0 + wz1) / 2, None));
        }
        for d in [285_000, 295_000, 305_001, 315_000, 350_000] {
            probes.push((d, 0, None));
            probes.push((-d, 15_000, None));
            probes.push((0, d, None));
            probes.push((15_000, -d, None));
        }

        for &(px, pz, reg) in &probes {
            let base = CharacterBody {
                x_mm: px + 28,
                z_mm: pz - 19,
                elevation_mm: scene.ground_height_mm(px, pz),
                vx_mm: 1_680,
                vz_mm: -1_140,
                yaw_u16: 1_024,
                floor_level: 0,
                active_building: None,
                is_indoors: false,
                anim_state: ANIM_WALK,
                anim_phase: 512,
                radius_mm: 360,
            };
            let intent = CharacterMoveIntent {
                desire_vx_mm: 1_680,
                desire_vz_mm: -1_140,
                target_yaw_u16: None,
                turn_cap_u16: 0,
                allow_smooth_door: true,
                enforce_water_guard: true,
                enforce_building_exclusion: true,
                position_pre_integrated: true,
                outer_region: reg,
                stride_phase_per_mm: 46,
                stride_phase_max_inc: 2_400,
                update_locomotion_gait: true,
                run_speed_threshold_mm_s: 2_800,
            };
            let mut b_fast = base;
            let mut b_ref = base;
            let o_fast = step_character_body(&mut b_fast, intent, &scene, (px, pz));
            let o_ref = step_character_body_full_ref(&mut b_ref, intent, &scene, (px, pz));
            assert_eq!(
                b_fast, b_ref,
                "outer fast-path body mismatch at ({px}, {pz}) reg={reg:?}"
            );
            assert_eq!(
                o_fast, o_ref,
                "outer fast-path outcome mismatch at ({px}, {pz}) reg={reg:?}"
            );
        }
    }

    #[test]
    fn w15_gait_hysteresis_eliminates_walk_run_boundary_flicker() {
        let mut body = CharacterBody {
            x_mm: 0,
            z_mm: 0,
            anim_state: ANIM_WALK,
            anim_phase: 0,
            ..Default::default()
        };
        let threshold = 2_800; // enter run >= 3_100 (52 mm/tick), exit run < 2_500 (41 mm/tick)

        // 1. Oscillating around bare 2_800 mm/s (`2_640..3_000 mm/s` = `44..50 mm/tick`) stays cleanly ANIM_WALK.
        for &step_mm in &[44, 48, 50, 46, 49, 45, 50] {
            let prev = (body.x_mm, body.z_mm);
            body.x_mm += step_mm;
            let _ = body.apply_post_collision_gait(
                prev,
                (body.x_mm, body.z_mm),
                32,
                2_800,
                threshold,
                true,
            );
            assert_eq!(
                body.anim_state,
                ANIM_WALK,
                "speed {} mm/s must not flicker into ANIM_RUN inside hysteresis band",
                step_mm * 60
            );
        }

        // 2. Crossing >= 3_100 mm/s (`52 mm/tick = 3_120 mm/s`) promotes cleanly to ANIM_RUN.
        let prev = (body.x_mm, body.z_mm);
        body.x_mm += 52;
        let _ = body.apply_post_collision_gait(
            prev,
            (body.x_mm, body.z_mm),
            32,
            2_800,
            threshold,
            true,
        );
        assert_eq!(body.anim_state, ANIM_RUN);

        // 3. Oscillating across `2_520..3_000 mm/s` (`42..50 mm/tick`) stays cleanly ANIM_RUN (zero flicker!).
        for &step_mm in &[48, 43, 45, 42, 49, 44] {
            let prev = (body.x_mm, body.z_mm);
            body.x_mm += step_mm;
            let _ = body.apply_post_collision_gait(
                prev,
                (body.x_mm, body.z_mm),
                32,
                2_800,
                threshold,
                true,
            );
            assert_eq!(
                body.anim_state,
                ANIM_RUN,
                "speed {} mm/s must remain ANIM_RUN inside hysteresis band",
                step_mm * 60
            );
        }

        // 4. Dropping below `2_500 mm/s` (`41 mm/tick = 2_460 mm/s`) drops cleanly back to ANIM_WALK.
        let prev = (body.x_mm, body.z_mm);
        body.x_mm += 41;
        let _ = body.apply_post_collision_gait(
            prev,
            (body.x_mm, body.z_mm),
            32,
            2_800,
            threshold,
            true,
        );
        assert_eq!(body.anim_state, ANIM_WALK);

        // 5. Complete stop (`ds == 0`) enters ANIM_IDLE with zero phase advance (`MOT-01`).
        let phase_before = body.anim_phase;
        let prev = (body.x_mm, body.z_mm);
        let _ = body.apply_post_collision_gait(prev, prev, 32, 2_800, threshold, true);
        assert_eq!(body.anim_state, ANIM_IDLE);
        assert_eq!(body.anim_phase, phase_before);
    }
}
