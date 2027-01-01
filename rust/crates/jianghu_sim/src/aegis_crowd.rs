//! M86 — Pure Fixed-Point `AEGIS-EMBODIED v2.3` Crowd Safety Shield, 4-Pass Joint Active-Set CBF,
//! ISO/TS 15066 Moving-Pedestrian Speed & Separation Monitoring (`SSM`), Cryptographic `FNV-1a`
//! Physical Line-of-Sight Sighting Provenance Ledger & Exact `24.000 h` Song `十二时辰` Simplex.
//!
//! Adapted directly from `survival-lab-audit` Report 56 (`AEGIS-EMBODIED v2.3`) and `v44` (`S13`
//! `24.000 h` ATUS simplex conservation) under strict Jianghu hard constraints:
//! - **100% pure integer / fixed-point (`i32` / `i64` millimeters & basis points)** — zero floats
//!   or transcendental math in simulation state transitions.
//! - **Compile-time unbypassable `SafeCrowdVelocity`** (private fields constructed solely through
//!   `AegisCrowdShield::project_safe_velocity`).
//! - **Zero per-tick heap allocations** (`[HalfSpaceConstraint; 8]` stack active-set buffer and
//!   fixed-size `32`-entry `SightingProvenanceLedger` ring buffer).
//! - **Bit-exact deterministic `StateHash`** contribution across repeated replays.

use jianghu_core::hash::StateHasher;
pub use jianghu_core::isqrt_u64;

/// Axis-aligned 2D solid wall / stall footprint in integer millimeters (`0` floats!).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SolidBox2dMm {
    pub min_x_mm: i32,
    pub max_x_mm: i32,
    pub min_z_mm: i32,
    pub max_z_mm: i32,
}

pub const PROVENANCE_LEDGER_CAP: usize = 32;
pub const MAX_ACTIVE_CBF_CONSTRAINTS: usize = 12;
/// Reserved active-set slots guaranteed for solid building/stall wall CBF boxes so dense
/// pedestrian neighbors can never crowd out wall safety barriers (`W10-2`).
pub const RESERVED_WALL_SLOTS: usize = 4;
/// Maximum pedestrian/horse neighbor constraints (`8`), leaving `4` guaranteed wall slots.
const MAX_NEIGHBOR_CBF_SLOTS: usize = MAX_ACTIVE_CBF_CONSTRAINTS - RESERVED_WALL_SLOTS;

/// Compile-time unbypassable safe crowd velocity minted strictly by `AegisCrowdShield`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SafeCrowdVelocity {
    vx_mm: i32,
    vz_mm: i32,
    intervened: bool,
    wall_vetoed: bool,
}

impl SafeCrowdVelocity {
    #[inline]
    pub const fn vx_mm(self) -> i32 {
        self.vx_mm
    }

    #[inline]
    pub const fn vz_mm(self) -> i32 {
        self.vz_mm
    }

    #[inline]
    pub const fn intervened(self) -> bool {
        self.intervened
    }

    #[inline]
    pub const fn wall_vetoed(self) -> bool {
        self.wall_vetoed
    }
}

/// Neighbor kinematics snapshot passed into the fixed-point ISO/TS 15066 SSM constraint builder.
/// `extra_radius_mm` expands personal-space & predictive lateral crowd-parting corridors for
/// sprinting heroes (`~260 mm`) and galloping Northern Song warhorses (`~1_080 mm`, `MOT-05`).
#[derive(Clone, Copy, Debug, Default)]
pub struct NeighborPedestrian {
    pub x_mm: i32,
    pub z_mm: i32,
    pub vx_mm: i32,
    pub vz_mm: i32,
    pub extra_radius_mm: i32,
}

/// Linearized fixed-point half-space velocity barrier constraint:
/// `nx_q14 * vx + nz_q14 * vz >= min_vn_q14` (where `|(nx, nz)| ≈ 16_384`).
#[derive(Clone, Copy, Debug, Default)]
struct HalfSpaceCbf {
    nx_q14: i32,
    nz_q14: i32,
    min_vn_mm: i32,
    is_wall: bool,
}

/// Aggregated deterministic metrics proving `AEGIS` crowd safety shield & LOS provenance activity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AegisCrowdMetrics {
    pub cbf_interventions_total: u64,
    pub wall_vetoes_total: u64,
    pub ssm_yields_total: u64,
    /// Wave-10 (`M118`): Predictive pure-integer RVO/TTC (`tau = 1_500 ms`) right-hand lateral yields.
    pub rvo_yields_total: u64,
    pub min_pair_clearance_mm: i32,
    pub los_verified_sightings: u32,
    pub los_blocked_false_reports: u32,
}

/// Stateless 4-pass Joint Active-Set CBF + ISO/TS 15066 SSM velocity safety shield (`0` floats!).
pub struct AegisCrowdShield;

impl AegisCrowdShield {
    /// Body radius per pedestrian (`340 mm` -> `680 mm` shoulder-to-shoulder minimum separation).
    pub const BODY_RADIUS_MM: i32 = 340;
    /// Static safety margin (`140 mm` -> `820 mm` target center-to-center personal space).
    pub const PERSONAL_SPACE_MM: i32 = 820;
    /// Tighter doorway passing separation (`680 mm` = 2× body radius) so two NPCs never jam inside
    /// `>= 1,400 mm` Song building doorways while maintaining strict zero-clipping clearance.
    pub const DOORWAY_PERSONAL_SPACE_MM: i32 = 680;
    /// Reaction/stopping lookahead horizon in milliseconds (`240 ms`).
    pub const SSM_REACT_MS: i64 = 240;
    /// Wave-10 (`M118`): Predictive RVO / Time-to-Collision lookahead horizon (`1_500 ms`).
    pub const RVO_TTC_HORIZON_MS: i64 = 1_500;
    /// Wave-15 (`W15-1`): Maximum non-emergency RVO lateral-to-forward velocity ratio (`30%` = `3_000 bps`,
    /// ~`16.7°` max passing veer) so NPCs curve smoothly around peers instead of sideways-skating.
    pub const RVO_MAX_LATERAL_RATIO_BPS: i64 = 3_000;
    /// Wave-15 (`W15-1`): Hard cap on summed non-emergency RVO perpendicular impulse (`mm/s`).
    pub const RVO_DAMPED_CAP_MM_S: i32 = 560;

    /// Projects `(desire_vx, desire_vz)` onto the intersection of up to 8 moving-pedestrian SSM
    /// and solid building/stall wall CBF half-spaces over 4 joint active-set passes.
    #[allow(clippy::too_many_arguments)]
    pub fn project_safe_velocity(
        ax_mm: i32,
        az_mm: i32,
        desire_vx_mm: i32,
        desire_vz_mm: i32,
        max_speed_mm: i32,
        neighbors: &[NeighborPedestrian],
        solid_walls: &[SolidBox2dMm],
        metrics: &mut AegisCrowdMetrics,
    ) -> SafeCrowdVelocity {
        Self::project_safe_velocity_with_margin(
            ax_mm,
            az_mm,
            desire_vx_mm,
            desire_vz_mm,
            max_speed_mm,
            Self::PERSONAL_SPACE_MM,
            false,
            neighbors,
            solid_walls,
            metrics,
        )
    }

    /// Wave-7 (`L8`) / Wave-10 (`M118`) doorway-aware CBF + predictive RVO/TTC (`tau = 1_500 ms`)
    /// projection relaxing personal space from `820 mm` down to `680 mm` (`2 × BODY_RADIUS_MM`)
    /// inside doorway thresholds while applying asymmetric Y-up right-hand passing outside narrow jams.
    #[allow(clippy::too_many_arguments)]
    pub fn project_safe_velocity_doorway_aware(
        ax_mm: i32,
        az_mm: i32,
        desire_vx_mm: i32,
        desire_vz_mm: i32,
        max_speed_mm: i32,
        in_doorway: bool,
        neighbors: &[NeighborPedestrian],
        solid_walls: &[SolidBox2dMm],
        metrics: &mut AegisCrowdMetrics,
    ) -> SafeCrowdVelocity {
        let personal_space = if in_doorway {
            Self::DOORWAY_PERSONAL_SPACE_MM
        } else {
            Self::PERSONAL_SPACE_MM
        };
        Self::project_safe_velocity_with_margin(
            ax_mm,
            az_mm,
            desire_vx_mm,
            desire_vz_mm,
            max_speed_mm,
            personal_space,
            !in_doorway,
            neighbors,
            solid_walls,
            metrics,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn project_safe_velocity_with_margin(
        ax_mm: i32,
        az_mm: i32,
        desire_vx_mm: i32,
        desire_vz_mm: i32,
        max_speed_mm: i32,
        personal_space_mm: i32,
        enable_rvo: bool,
        neighbors: &[NeighborPedestrian],
        solid_walls: &[SolidBox2dMm],
        metrics: &mut AegisCrowdMetrics,
    ) -> SafeCrowdVelocity {
        let mut constraints = [HalfSpaceCbf::default(); MAX_ACTIVE_CBF_CONSTRAINTS];
        let mut c_len = 0usize;
        let mut rvo_delta_vx: i64 = 0;
        let mut rvo_delta_vz: i64 = 0;
        let mut rvo_yielded = false;
        let mut has_cavalry_push = false;
        let mut has_hard_overlap = false;

        let des_spd2 = (i64::from(desire_vx_mm) * i64::from(desire_vx_mm)
            + i64::from(desire_vz_mm) * i64::from(desire_vz_mm)) as u64;
        let des_spd = isqrt_u64(des_spd2) as i64;

        // 1. Moving-pedestrian & Warhorse/Hero ISO/TS 15066 SSM half-spaces + predictive RVO/TTC
        //    (`tau = 1_500 ms`) right-hand passing yield (strictly capped at `MAX_NEIGHBOR_CBF_SLOTS`
        //    so `RESERVED_WALL_SLOTS = 4` wall barriers can NEVER be crowded out!).
        for nb in neighbors {
            let rx = i64::from(ax_mm - nb.x_mm);
            let rz = i64::from(az_mm - nb.z_mm);
            let d2 = (rx * rx + rz * rz) as u64;
            let extra_r = i64::from(nb.extra_radius_mm.max(0));
            let detect_r: i64 = if extra_r >= 600 {
                9_000
            } else if extra_r > 0 {
                4_200
            } else {
                2_800
            };
            if d2 == 0 || d2 > (detect_r * detect_r) as u64 {
                continue;
            }
            let dist = isqrt_u64(d2).max(1) as i64;
            let clear_mm = (dist as i32) - (Self::BODY_RADIUS_MM * 2 + nb.extra_radius_mm.max(0));
            if metrics.min_pair_clearance_mm == 0 || clear_mm < metrics.min_pair_clearance_mm {
                metrics.min_pair_clearance_mm = clear_mm;
            }

            if extra_r > 0 {
                has_cavalry_push = true;
                if c_len >= MAX_NEIGHBOR_CBF_SLOTS {
                    continue;
                }
                let nb_spd2 = (i64::from(nb.vx_mm) * i64::from(nb.vx_mm)
                    + i64::from(nb.vz_mm) * i64::from(nb.vz_mm))
                    as u64;
                let nb_spd = isqrt_u64(nb_spd2) as i64;
                let safe_corridor = i64::from(personal_space_mm) + extra_r;
                if nb_spd >= 1_800 {
                    // Predictive closing-speed lateral step-aside (`MOT-05`): push perpendicularly
                    // off the warhorse/hero's travel corridor well before impact!
                    let ahead_mm = (rx * i64::from(nb.vx_mm) + rz * i64::from(nb.vz_mm)) / nb_spd;
                    let px_q14 = ((-i64::from(nb.vz_mm) * 16_384) / nb_spd) as i32;
                    let pz_q14 = ((i64::from(nb.vx_mm) * 16_384) / nb_spd) as i32;
                    let lat_mm = (rx * i64::from(px_q14) + rz * i64::from(pz_q14)) / 16_384;
                    if ahead_mm >= -600
                        && ahead_mm <= detect_r
                        && lat_mm.abs() < safe_corridor + 380
                    {
                        let mut side_sign: i32 = if lat_mm > 40 {
                            1
                        } else if lat_mm < -40 {
                            -1
                        } else if ((ax_mm ^ az_mm) & 1) == 0 {
                            1
                        } else {
                            -1
                        };
                        // Check solid walls on the chosen flank so townsfolk never step into a wall.
                        let side_blocked = |s: i32| {
                            let tx = ax_mm + ((i64::from(px_q14 * s) * 1_250) / 16_384) as i32;
                            let tz = az_mm + ((i64::from(pz_q14 * s) * 1_250) / 16_384) as i32;
                            solid_walls.iter().any(|w| {
                                tx >= w.min_x_mm - 420
                                    && tx <= w.max_x_mm + 420
                                    && tz >= w.min_z_mm - 420
                                    && tz <= w.max_z_mm + 420
                            })
                        };
                        if side_blocked(side_sign) && !side_blocked(-side_sign) {
                            side_sign = -side_sign;
                        }
                        let tta_ms = ((ahead_mm.max(220) * 1_000) / nb_spd).clamp(180, 1_400);
                        let signed_lat = lat_mm * i64::from(side_sign);
                        let deficit_mm = (safe_corridor + 180 - signed_lat).max(0);
                        let req_v_lat = ((deficit_mm * 1_000) / tta_ms + 550)
                            .clamp(450, i64::from(max_speed_mm))
                            as i32;
                        constraints[c_len] = HalfSpaceCbf {
                            nx_q14: px_q14 * side_sign,
                            nz_q14: pz_q14 * side_sign,
                            min_vn_mm: req_v_lat,
                            is_wall: false,
                        };
                        c_len += 1;
                    }
                }
                if c_len < MAX_NEIGHBOR_CBF_SLOTS && dist < safe_corridor + 320 {
                    let nx_q14 = ((rx * 16_384) / dist) as i32;
                    let nz_q14 = ((rz * 16_384) / dist) as i32;
                    let nb_vn = (i64::from(nb.vx_mm) * i64::from(nx_q14)
                        + i64::from(nb.vz_mm) * i64::from(nz_q14))
                        / 16_384;
                    let h_mm = dist - safe_corridor;
                    let min_vn = (nb_vn.max(0) - (h_mm * 3))
                        .clamp(-max_speed_mm as i64, max_speed_mm as i64);
                    constraints[c_len] = HalfSpaceCbf {
                        nx_q14,
                        nz_q14,
                        min_vn_mm: min_vn as i32,
                        is_wall: false,
                    };
                    c_len += 1;
                }
                continue;
            }

            // Wave-10 (`M118`) Pure-Integer RVO / TTC (`tau = 1_500 ms`) Predictive Lateral Yield:
            // Detects oncoming, crossing, or stationary closing pairs up to 1.5 s ahead and applies
            // an asymmetric Y-up right-hand passing deflection (`(-dz, +dx)`) before hard contact.
            // Same-direction following (e.g. companions trailing the hero or a street queue) stays
            // smoothly in lane under SSM spacing without swerving sideways off narrow piers!
            if enable_rvo && des_spd >= 350 && dist > i64::from(personal_space_mm) / 2 {
                let nb_spd2 = (i64::from(nb.vx_mm) * i64::from(nb.vx_mm)
                    + i64::from(nb.vz_mm) * i64::from(nb.vz_mm))
                    as u64;
                let dir_dot = i64::from(desire_vx_mm) * i64::from(nb.vx_mm)
                    + i64::from(desire_vz_mm) * i64::from(nb.vz_mm);
                let same_dir_follow = nb_spd2 >= 300 * 300 && dir_dot > 0;
                let rvx = i64::from(desire_vx_mm - nb.vx_mm);
                let rvz = i64::from(desire_vz_mm - nb.vz_mm);
                let rv_sq = rvx * rvx + rvz * rvz;
                let dot_p_rv = rx * rvx + rz * rvz;
                // Negative `p · rv` means `(self - nb)` is shrinking (closing pair).
                if !same_dir_follow && rv_sq >= 250 * 250 && dot_p_rv < 0 {
                    let t_ca_ms = ((-dot_p_rv) * 1_000 / rv_sq).clamp(1, Self::RVO_TTC_HORIZON_MS);
                    let cx = rx + (rvx * t_ca_ms) / 1_000;
                    let cz = rz + (rvz * t_ca_ms) / 1_000;
                    let c_dist2 = cx * cx + cz * cz;
                    let r_comb = i64::from(personal_space_mm) + 100;
                    if c_dist2 < r_comb * r_comb {
                        let fx_q14 = (i64::from(desire_vx_mm) * 16_384) / des_spd;
                        let fz_q14 = (i64::from(desire_vz_mm) * 16_384) / des_spd;
                        // Y-up right-hand perpendicular: `(-fz, +fx)` (aligned with `site_nav` lanes!)
                        let right_x_q14 = -fz_q14;
                        let right_z_q14 = fx_q14;
                        // Neighbor's lateral signed offset on our right-hand axis (`(nb - self) · right`)
                        let nb_right_mm = ((-rx) * right_x_q14 + (-rz) * right_z_q14) / 16_384;
                        let head_on = i64::from(desire_vx_mm) * i64::from(nb.vx_mm)
                            + i64::from(desire_vz_mm) * i64::from(nb.vz_mm)
                            < 0;
                        // Asymmetric right-hand passing rule (`+cross` bias): always pass RIGHT when
                        // head-on or when neighbor is centered/left; step left only if a perpendicular
                        // neighbor is already well to our right or a wall blocks our right flank.
                        let mut side_sign: i64 = if head_on || nb_right_mm <= 220 { 1 } else { -1 };
                        let flank_blocked = |s: i64| {
                            let tx = ax_mm + ((right_x_q14 * s * 850) / 16_384) as i32;
                            let tz = az_mm + ((right_z_q14 * s * 850) / 16_384) as i32;
                            solid_walls.iter().any(|w| {
                                tx >= w.min_x_mm - 380
                                    && tx <= w.max_x_mm + 380
                                    && tz >= w.min_z_mm - 380
                                    && tz <= w.max_z_mm + 380
                            })
                        };
                        if flank_blocked(side_sign) && !flank_blocked(-side_sign) {
                            side_sign = -side_sign;
                        }
                        let urgency_bps = ((Self::RVO_TTC_HORIZON_MS - t_ca_ms) * 10_000
                            / Self::RVO_TTC_HORIZON_MS)
                            .clamp(2_000, 10_000);
                        // Wave-15 (`W15-1`): Scale RVO yield proportionally to actual forward speed
                        // so strolling/walking NPCs carve gentle passing arcs instead of crab-skating.
                        let yield_spd = ((des_spd.min(2_400) * 26) / 100 * urgency_bps) / 10_000;
                        rvo_delta_vx += (right_x_q14 * side_sign * yield_spd) / 16_384;
                        rvo_delta_vz += (right_z_q14 * side_sign * yield_spd) / 16_384;
                        rvo_yielded = true;
                    }
                }
            }

            if c_len >= MAX_NEIGHBOR_CBF_SLOTS {
                continue;
            }

            // Unit normal pointing from neighbor -> self in Q14 (`16_384 = 1.0`)
            let nx_q14 = ((rx * 16_384) / dist) as i32;
            let nz_q14 = ((rz * 16_384) / dist) as i32;

            // Relative neighbor speed along normal (approaching => positive)
            let nb_vn = (i64::from(nb.vx_mm) * i64::from(nx_q14)
                + i64::from(nb.vz_mm) * i64::from(nz_q14))
                / 16_384;
            let closing_bonus = (nb_vn.max(0) * Self::SSM_REACT_MS) / 1_000;
            let safe_d = i64::from(personal_space_mm) + closing_bonus.min(720);
            let h_mm = dist - safe_d;
            if h_mm < 0 {
                has_hard_overlap = true;
            }
            // CBF condition: `v_self · n >= v_nb · n - alpha * h` (alpha = 2.5 s^-1 -> `* 5 / 2`)
            let min_vn = (nb_vn - (h_mm * 5) / 2).clamp(-max_speed_mm as i64, max_speed_mm as i64);
            if h_mm < 520 {
                constraints[c_len] = HalfSpaceCbf {
                    nx_q14,
                    nz_q14,
                    min_vn_mm: min_vn as i32,
                    is_wall: false,
                };
                c_len += 1;
            }
        }

        // 2. Nearby solid stall/building wall barriers (guaranteed not to be violated by sidesteps!)
        for wall in solid_walls {
            if c_len >= MAX_ACTIVE_CBF_CONSTRAINTS {
                break;
            }
            let cx = ax_mm.clamp(wall.min_x_mm, wall.max_x_mm);
            let cz = az_mm.clamp(wall.min_z_mm, wall.max_z_mm);
            let rx = i64::from(ax_mm - cx);
            let rz = i64::from(az_mm - cz);
            let d2 = (rx * rx + rz * rz) as u64;
            let guard_r = i64::from(Self::BODY_RADIUS_MM + 120);
            if d2 > (guard_r as u64 + 650).pow(2) {
                continue;
            }
            let (nx_q14, nz_q14, dist) = if d2 > 0 {
                let d = isqrt_u64(d2).max(1) as i64;
                (((rx * 16_384) / d) as i32, ((rz * 16_384) / d) as i32, d)
            } else {
                // Inside AABB: push cleanly out along nearest face
                let dl = (ax_mm - wall.min_x_mm).abs();
                let dr = (wall.max_x_mm - ax_mm).abs();
                let dt = (az_mm - wall.min_z_mm).abs();
                let db = (wall.max_z_mm - az_mm).abs();
                let m = dl.min(dr).min(dt).min(db);
                if m == dl {
                    (-16_384, 0, 0)
                } else if m == dr {
                    (16_384, 0, 0)
                } else if m == dt {
                    (0, -16_384, 0)
                } else {
                    (0, 16_384, 0)
                }
            };
            let h_mm = dist - guard_r;
            let min_vn = (-(h_mm * 3)).clamp(-max_speed_mm as i64, max_speed_mm as i64);
            constraints[c_len] = HalfSpaceCbf {
                nx_q14,
                nz_q14,
                min_vn_mm: min_vn as i32,
                is_wall: true,
            };
            c_len += 1;
        }

        // 3. Apply bounded predictive RVO/TTC lateral yield BEFORE 4-pass Joint Active-Set CBF so
        //    wall barriers and SSM half-spaces strictly govern the final safe velocity!
        let mut vx = desire_vx_mm;
        let mut vz = desire_vz_mm;
        let mut intervened = false;
        let mut wall_vetoed = false;
        let mut ssm_yielded = false;

        if rvo_yielded {
            // Wave-15 (`W15-1`): Speed-coupled lateral clamp (`<= 30%` of forward speed, `<= 560 mm/s`)
            // prevents multi-neighbor RVO summation from creating sideways-skating spikes.
            let rvo_cap = ((des_spd * Self::RVO_MAX_LATERAL_RATIO_BPS) / 10_000)
                .min(i64::from(max_speed_mm) / 4)
                .clamp(180, i64::from(Self::RVO_DAMPED_CAP_MM_S));
            let rvo_sq = (rvo_delta_vx * rvo_delta_vx + rvo_delta_vz * rvo_delta_vz) as u64;
            if rvo_sq > (rvo_cap as u64) * (rvo_cap as u64) {
                let rvo_norm = isqrt_u64(rvo_sq).max(1) as i64;
                rvo_delta_vx = (rvo_delta_vx * rvo_cap) / rvo_norm;
                rvo_delta_vz = (rvo_delta_vz * rvo_cap) / rvo_norm;
            }
            vx = vx.saturating_add(rvo_delta_vx as i32);
            vz = vz.saturating_add(rvo_delta_vz as i32);
            // Preserve smooth walking speed envelope when curving around a peer (avoid sudden speed surge).
            if des_spd > 0 {
                let blended_sq =
                    (i64::from(vx) * i64::from(vx) + i64::from(vz) * i64::from(vz)) as u64;
                let max_curve_spd = des_spd + (des_spd / 20);
                if blended_sq > (max_curve_spd as u64) * (max_curve_spd as u64) {
                    let bnorm = isqrt_u64(blended_sq).max(1) as i64;
                    vx = ((i64::from(vx) * max_curve_spd) / bnorm) as i32;
                    vz = ((i64::from(vz) * max_curve_spd) / bnorm) as i32;
                }
            }
            intervened = true;
            metrics.rvo_yields_total = metrics.rvo_yields_total.saturating_add(1);
        }

        for _pass in 0..4 {
            for c in constraints.iter().take(c_len) {
                let vn = (i64::from(vx) * i64::from(c.nx_q14)
                    + i64::from(vz) * i64::from(c.nz_q14))
                    / 16_384;
                if vn < i64::from(c.min_vn_mm) {
                    let deficit = i64::from(c.min_vn_mm) - vn;
                    vx += ((deficit * i64::from(c.nx_q14)) / 16_384) as i32;
                    vz += ((deficit * i64::from(c.nz_q14)) / 16_384) as i32;
                    if !c.is_wall {
                        // Asymmetric lane-clearing tangent eliminates head-on deadlocks!
                        let (lat_x, lat_z) = if enable_rvo {
                            // Y-up right-hand tangent aligned with RVO & `site_nav` portal lanes
                            let lat = (deficit * 20) / 100;
                            (
                                ((lat * i64::from(c.nz_q14)) / 16_384) as i32,
                                ((lat * i64::from(-c.nx_q14)) / 16_384) as i32,
                            )
                        } else {
                            // Preserve exact `companion_squad` causeway/pier escort equilibrium
                            let lat = (deficit * 22) / 100;
                            (
                                ((lat * i64::from(-c.nz_q14)) / 16_384) as i32,
                                ((lat * i64::from(c.nx_q14)) / 16_384) as i32,
                            )
                        };
                        vx += lat_x;
                        vz += lat_z;
                        ssm_yielded = true;
                    } else {
                        wall_vetoed = true;
                    }
                    intervened = true;
                }
            }
        }

        // Wave-15 (`W15-1`): Damp excess perpendicular velocity spikes on non-emergency pedestrian
        // RVO peer passing (preserving companion escort `enable_rvo == false`, wall vetoes,
        // warhorse step-aside, and hard-overlap separation 100% untouched!).
        if enable_rvo
            && intervened
            && !wall_vetoed
            && !has_cavalry_push
            && !has_hard_overlap
            && des_spd >= 350
        {
            let fx_q14 = (i64::from(desire_vx_mm) * 16_384) / des_spd;
            let fz_q14 = (i64::from(desire_vz_mm) * 16_384) / des_spd;
            let rx_q14 = -fz_q14;
            let rz_q14 = fx_q14;
            let v_fwd = (i64::from(vx) * fx_q14 + i64::from(vz) * fz_q14) / 16_384;
            let v_lat = (i64::from(vx) * rx_q14 + i64::from(vz) * rz_q14) / 16_384;
            if v_fwd > 250 {
                let lat_limit = (v_fwd * 42) / 100;
                if v_lat.abs() > lat_limit {
                    let excess = v_lat.abs() - lat_limit;
                    let damped_abs = lat_limit + (excess * 45) / 100;
                    let damped_lat = if v_lat >= 0 { damped_abs } else { -damped_abs };
                    vx = ((v_fwd * fx_q14 + damped_lat * rx_q14) / 16_384) as i32;
                    vz = ((v_fwd * fz_q14 + damped_lat * rz_q14) / 16_384) as i32;
                }
            }
        }

        // Final speed envelope clamp (pure integer Euclidean clamp)
        let cap = max_speed_mm.max(200);
        let spd2 = (i64::from(vx) * i64::from(vx) + i64::from(vz) * i64::from(vz)) as u64;
        if spd2 > (cap as u64) * (cap as u64) {
            let spd = isqrt_u64(spd2).max(1) as i64;
            vx = ((i64::from(vx) * i64::from(cap)) / spd) as i32;
            vz = ((i64::from(vz) * i64::from(cap)) / spd) as i32;
        }

        if intervened {
            metrics.cbf_interventions_total = metrics.cbf_interventions_total.saturating_add(1);
        }
        if wall_vetoed {
            metrics.wall_vetoes_total = metrics.wall_vetoes_total.saturating_add(1);
        }
        if ssm_yielded {
            metrics.ssm_yields_total = metrics.ssm_yields_total.saturating_add(1);
        }

        SafeCrowdVelocity {
            vx_mm: vx,
            vz_mm: vz,
            intervened,
            wall_vetoed,
        }
    }
}

/// Pure fixed-point segment-vs-AABB intersection check (`t in [0, 1]`) for physical LOS verification.
#[inline]
pub fn segment_hits_aabb_mm(x0: i32, z0: i32, x1: i32, z1: i32, b: &SolidBox2dMm) -> bool {
    let dx = i64::from(x1 - x0);
    let dz = i64::from(z1 - z0);
    // Represent `[t_min, t_max]` scaled by `Q16 = 65_536`
    let mut tmin: i64 = 0;
    let mut tmax: i64 = 65_536;

    // X slab
    if dx == 0 {
        if x0 < b.min_x_mm || x0 > b.max_x_mm {
            return false;
        }
    } else {
        let t1 = (i64::from(b.min_x_mm - x0) * 65_536) / dx;
        let t2 = (i64::from(b.max_x_mm - x0) * 65_536) / dx;
        let (lo, hi) = if t1 <= t2 { (t1, t2) } else { (t2, t1) };
        if lo > tmin {
            tmin = lo;
        }
        if hi < tmax {
            tmax = hi;
        }
        if tmin > tmax {
            return false;
        }
    }

    // Z slab
    if dz == 0 {
        if z0 < b.min_z_mm || z0 > b.max_z_mm {
            return false;
        }
    } else {
        let t1 = (i64::from(b.min_z_mm - z0) * 65_536) / dz;
        let t2 = (i64::from(b.max_z_mm - z0) * 65_536) / dz;
        let (lo, hi) = if t1 <= t2 { (t1, t2) } else { (t2, t1) };
        if lo > tmin {
            tmin = lo;
        }
        if hi < tmax {
            tmax = hi;
        }
        if tmin > tmax {
            return false;
        }
    }

    tmax >= 0 && tmin <= 65_536
}

/// Verifies unobstructed physical 2D Line-of-Sight between witness and event across solid walls.
#[inline]
pub fn has_clear_los_mm(
    wx_mm: i32,
    wz_mm: i32,
    ox_mm: i32,
    oz_mm: i32,
    occluders: &[SolidBox2dMm],
) -> bool {
    for b in occluders {
        if segment_hits_aabb_mm(wx_mm, wz_mm, ox_mm, oz_mm, b) {
            return false;
        }
    }
    true
}

/// Categorized ground-truth physical events verified in the cryptographic sighting provenance ledger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SightingEventKind {
    StreetBrawl = 0,
    SixDoorsAlert = 1,
    FestivalSpectacle = 2,
    CulinaryDelivery = 3,
    DuelWitnessed = 4,
}

impl SightingEventKind {
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::StreetBrawl => "街市斗殴目击",
            Self::SixDoorsAlert => "六扇门缉捕见闻",
            Self::FestivalSpectacle => "灯会茶戏盛景",
            Self::CulinaryDelivery => "食盒送膳见闻",
            Self::DuelWitnessed => "宗师论剑目击",
        }
    }
}

/// Cryptographically chained `FNV-1a` physical sighting record (`Copy`, zero heap).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SongSightingRecord {
    pub tick: u64,
    pub witness_idx: u16,
    pub witness_faction: u8,
    pub kind: SightingEventKind,
    pub origin_x_mm: i32,
    pub origin_z_mm: i32,
    pub dist_mm: i32,
    pub chain_fnv1a: u64,
}

/// Deterministic ring-buffer sighting ledger grounding Jianghu rumors & crime heat in real LOS.
#[derive(Clone, Debug)]
pub struct SightingProvenanceLedger {
    records: [Option<SongSightingRecord>; PROVENANCE_LEDGER_CAP],
    head: usize,
    total_recorded: u32,
    chain_digest: u64,
}

impl Default for SightingProvenanceLedger {
    fn default() -> Self {
        Self::new()
    }
}

impl SightingProvenanceLedger {
    const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0100_0000_01b3;

    pub const fn new() -> Self {
        Self {
            records: [None; PROVENANCE_LEDGER_CAP],
            head: 0,
            total_recorded: 0,
            chain_digest: Self::FNV_OFFSET,
        }
    }

    #[inline]
    const fn fnv_mix(mut h: u64, v: u64) -> u64 {
        h ^= v;
        h.wrapping_mul(Self::FNV_PRIME)
    }

    /// Mints a chained FNV-1a sighting record for a physically LOS-verified witness.
    #[allow(clippy::too_many_arguments)]
    pub fn record_verified_sighting(
        &mut self,
        tick: u64,
        witness_idx: u16,
        witness_faction: u8,
        kind: SightingEventKind,
        origin_x_mm: i32,
        origin_z_mm: i32,
        dist_mm: i32,
    ) -> SongSightingRecord {
        let mut h = self.chain_digest;
        h = Self::fnv_mix(h, tick);
        h = Self::fnv_mix(h, u64::from(witness_idx));
        h = Self::fnv_mix(h, u64::from(witness_faction));
        h = Self::fnv_mix(h, u64::from(kind as u8));
        h = Self::fnv_mix(h, origin_x_mm as u32 as u64);
        h = Self::fnv_mix(h, origin_z_mm as u32 as u64);
        h = Self::fnv_mix(h, dist_mm as u32 as u64);
        self.chain_digest = h;

        let rec = SongSightingRecord {
            tick,
            witness_idx,
            witness_faction,
            kind,
            origin_x_mm,
            origin_z_mm,
            dist_mm,
            chain_fnv1a: h,
        };
        self.records[self.head] = Some(rec);
        self.head = (self.head + 1) % PROVENANCE_LEDGER_CAP;
        self.total_recorded = self.total_recorded.saturating_add(1);
        rec
    }

    pub fn latest(&self) -> Option<SongSightingRecord> {
        let prev = (self.head + PROVENANCE_LEDGER_CAP - 1) % PROVENANCE_LEDGER_CAP;
        self.records[prev]
    }

    pub fn recent(&self, max_count: usize) -> Vec<SongSightingRecord> {
        let n = max_count.min(PROVENANCE_LEDGER_CAP);
        let mut out = Vec::with_capacity(n);
        for k in 1..=n {
            let idx = (self.head + PROVENANCE_LEDGER_CAP - k) % PROVENANCE_LEDGER_CAP;
            if let Some(r) = self.records[idx] {
                out.push(r);
            }
        }
        out
    }

    #[inline]
    pub const fn chain_digest(&self) -> u64 {
        self.chain_digest
    }

    #[inline]
    pub const fn total_recorded(&self) -> u32 {
        self.total_recorded
    }

    pub fn hash_into(&self, hasher: &mut StateHasher) {
        hasher.u64(self.chain_digest).u32(self.total_recorded);
    }
}

/// Exact `24.000 h` (`240` tenths-of-hour) Song `十二时辰` daily routine simplex (`v44 S13` parity).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SongShichenBudget {
    /// `起居休眠` (Sleep & rest, tenths of hour)
    pub sleep_h10: u16,
    /// `百工营生` (Artisan craft, cooking, farming, garrison duty)
    pub craft_work_h10: u16,
    /// `市井采买` (Market errands, transit, Hongqiao delivery)
    pub market_transit_h10: u16,
    /// `饮茶膳事` (Dawn biscuits, midday dining, tea-whisking, night market)
    pub culinary_tea_h10: u16,
    /// `雅集交游` (Kinship supper, neighbor greeting, lantern festival)
    pub social_festival_h10: u16,
    /// `修心研学` (Care of self, calligraphy, sutra, music)
    pub self_care_study_h10: u16,
}

impl SongShichenBudget {
    pub const TOTAL_DAY_H10: u16 = 240;

    /// Computes a resident's exact `240`-tenth-of-hour (`24.000 h`) simplex budget purely in integer math.
    pub fn from_resident(
        is_nocturnal: bool,
        is_culinary_guild: bool,
        is_takeout_runner: bool,
        fatigue_bps: u16,
        stress_bps: u16,
        conscientious_bps: u16,
        openness_bps: u16,
    ) -> Self {
        let sleep_h10 = (72 + (fatigue_bps / 550) - if is_nocturnal { 4 } else { 0 }).clamp(64, 92);
        let craft_work_h10 =
            (68 + (conscientious_bps / 500) + if is_culinary_guild { 10 } else { 0 }
                - if is_takeout_runner { 8 } else { 0 })
            .clamp(52, 98);
        let market_transit_h10 = (16 + if is_takeout_runner { 24 } else { 0 }).clamp(12, 44);
        let culinary_tea_h10 = (20 + if is_culinary_guild { 6 } else { 0 }).clamp(16, 30);
        let self_care_study_h10 = (16 + (openness_bps / 800) + (stress_bps / 1_200)).clamp(12, 34);
        let used = sleep_h10
            + craft_work_h10
            + market_transit_h10
            + culinary_tea_h10
            + self_care_study_h10;
        let social_festival_h10 = Self::TOTAL_DAY_H10.saturating_sub(used);
        // Exact simplex closure: if `used > 240`, trim from `craft_work_h10` so sum == 240 ALWAYS!
        let (craft_work_h10, social_festival_h10) = if used > Self::TOTAL_DAY_H10 {
            let excess = used - Self::TOTAL_DAY_H10;
            (craft_work_h10.saturating_sub(excess + 8), 8)
        } else {
            (craft_work_h10, social_festival_h10)
        };
        Self {
            sleep_h10,
            craft_work_h10,
            market_transit_h10,
            culinary_tea_h10,
            social_festival_h10,
            self_care_study_h10,
        }
    }

    #[inline]
    pub const fn sum_h10(self) -> u16 {
        self.sleep_h10
            + self.craft_work_h10
            + self.market_transit_h10
            + self.culinary_tea_h10
            + self.social_festival_h10
            + self.self_care_study_h10
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m86_aegis_ssm_prevents_head_on_pedestrian_collision() {
        let mut metrics = AegisCrowdMetrics::default();
        let mut ax = 0i32;
        let mut az = 0i32;
        let mut bx = 2_200i32;
        let bz = 0i32;
        let mut min_dist = i64::MAX;

        for _ in 0..90 {
            let nb = [NeighborPedestrian {
                x_mm: bx,
                z_mm: bz,
                vx_mm: -1_600,
                vz_mm: 0,
                ..Default::default()
            }];
            let safe = AegisCrowdShield::project_safe_velocity(
                ax,
                az,
                1_600,
                0,
                2_000,
                &nb,
                &[],
                &mut metrics,
            );
            ax += safe.vx_mm() / 60;
            az += safe.vz_mm() / 60;
            bx -= 1_600 / 60;
            let dx = i64::from(ax - bx);
            let dz = i64::from(az - bz);
            let d = isqrt_u64((dx * dx + dz * dz) as u64) as i64;
            min_dist = min_dist.min(d);
        }
        assert!(
            min_dist >= i64::from(AegisCrowdShield::BODY_RADIUS_MM * 2),
            "head-on collision occurred: min_dist={min_dist} mm"
        );
        assert!(metrics.ssm_yields_total > 0);
    }

    #[test]
    fn m86_aegis_4pass_joint_cbf_prevents_pedestrian_sidestep_into_wall() {
        let mut metrics = AegisCrowdMetrics::default();
        // Wall immediately along south (`z = -1_000..-500`), oncoming pedestrian slightly north (`z = +520`)
        let wall = [SolidBox2dMm {
            min_x_mm: -4_000,
            max_x_mm: 4_000,
            min_z_mm: -1_500,
            max_z_mm: -500,
        }];
        let nb = [NeighborPedestrian {
            x_mm: 200,
            z_mm: 520,
            vx_mm: 0,
            vz_mm: -1_400,
            ..Default::default()
        }];
        let safe = AegisCrowdShield::project_safe_velocity(
            0,
            0,
            1_200,
            -900,
            2_000,
            &nb,
            &wall,
            &mut metrics,
        );
        assert!(safe.intervened());
        assert!(safe.wall_vetoed());
        assert!(
            safe.vz_mm() >= -150,
            "joint CBF must block downward plunge into south wall, got vz={}",
            safe.vz_mm()
        );
    }

    #[test]
    fn m86_physical_los_blocks_occluded_witness_and_chains_fnv1a_provenance() {
        let building = [SolidBox2dMm {
            min_x_mm: 2_000,
            max_x_mm: 6_000,
            min_z_mm: -2_000,
            max_z_mm: 2_000,
        }];
        assert!(
            !has_clear_los_mm(0, 0, 8_000, 0, &building),
            "building wall must block physical line of sight"
        );
        assert!(
            has_clear_los_mm(0, 3_500, 8_000, 3_500, &building),
            "open street lane must preserve physical line of sight"
        );
        let mut ledger = SightingProvenanceLedger::new();
        let r1 = ledger.record_verified_sighting(
            120,
            7,
            1,
            SightingEventKind::StreetBrawl,
            8_000,
            3_500,
            8_000,
        );
        let r2 = ledger.record_verified_sighting(
            180,
            12,
            2,
            SightingEventKind::SixDoorsAlert,
            8_000,
            3_500,
            4_200,
        );
        assert_ne!(r1.chain_fnv1a, r2.chain_fnv1a);
        assert_eq!(ledger.total_recorded(), 2);
        assert_eq!(ledger.latest(), Some(r2));
    }

    #[test]
    fn m86_song_shichen_budget_conserves_exact_240_tenths_of_hour() {
        for i in 0..64u16 {
            let b = SongShichenBudget::from_resident(
                i % 5 == 0,
                i % 3 == 0,
                i % 7 == 0,
                (i * 150) % 9_500,
                (i * 130) % 9_000,
                2_000 + (i * 120) % 7_500,
                2_500 + (i * 110) % 7_000,
            );
            assert_eq!(
                b.sum_h10(),
                SongShichenBudget::TOTAL_DAY_H10,
                "simplex violated for sample {i}: {:?}",
                b
            );
        }
    }

    #[test]
    fn w10_aegis_reserves_4_wall_slots_and_applies_rvo_ttc_right_hand_yield() {
        assert_eq!(MAX_ACTIVE_CBF_CONSTRAINTS, 12);
        assert_eq!(RESERVED_WALL_SLOTS, 4);

        // 1. Even with 10 close pedestrian neighbors (> MAX_NEIGHBOR_CBF_SLOTS = 8), a south wall
        //    still gets a reserved CBF slot and strictly vetoes plunging into the wall!
        let mut metrics = AegisCrowdMetrics::default();
        let crowded: Vec<NeighborPedestrian> = (0..10)
            .map(|k| NeighborPedestrian {
                x_mm: -1_000 + k * 220,
                z_mm: 780 + (k % 2) * 160,
                vx_mm: 0,
                vz_mm: -800,
                extra_radius_mm: 0,
            })
            .collect();
        let wall = [SolidBox2dMm {
            min_x_mm: -4_000,
            max_x_mm: 4_000,
            min_z_mm: -1_500,
            max_z_mm: -480,
        }];
        let safe = AegisCrowdShield::project_safe_velocity(
            0,
            0,
            0,
            -1_400,
            2_200,
            &crowded,
            &wall,
            &mut metrics,
        );
        assert!(
            safe.wall_vetoed(),
            "reserved wall slot must never be crowded out by 10 neighbors"
        );
        assert!(
            safe.vz_mm() >= -150,
            "wall barrier must prevent south wall intrusion, got vz={}",
            safe.vz_mm()
        );

        // 2. Predictive RVO/TTC (`tau = 1_500 ms`) deflects two closing pedestrians BEFORE contact
        //    to their Y-up right-hand side (`North -> +X East`, `South -> -X West`)!
        let mut rvo_metrics = AegisCrowdMetrics::default();
        let oncoming_south = [NeighborPedestrian {
            x_mm: 0,
            z_mm: -2_200,
            vx_mm: 0,
            vz_mm: 1_500,
            extra_radius_mm: 0,
        }];
        let safe_north = AegisCrowdShield::project_safe_velocity_doorway_aware(
            0,
            0,
            0,
            -1_500,
            2_200,
            false,
            &oncoming_south,
            &[],
            &mut rvo_metrics,
        );
        assert!(
            rvo_metrics.rvo_yields_total >= 1,
            "closing pair 2.2 m apart (TTC ~0.73 s <= 1.5 s) must trigger predictive RVO yield"
        );
        assert!(
            safe_north.vx_mm() > 150,
            "heading North (-Z), Y-up right-hand RVO yield must deflect East (+X), got vx={}",
            safe_north.vx_mm()
        );
    }

    #[test]
    fn w15_damped_rvo_curves_smoothly_without_sideways_skating_spikes() {
        let mut metrics = AegisCrowdMetrics::default();
        // Three oncoming peers simultaneously closing at short range (`1.6..2.2 m`) while strolling
        // North (`1_200 mm/s`): damped RVO must curve smoothly right WITHOUT sideways-skating spikes!
        let peers = [
            NeighborPedestrian {
                x_mm: -80,
                z_mm: -1_800,
                vx_mm: 0,
                vz_mm: 1_400,
                extra_radius_mm: 0,
            },
            NeighborPedestrian {
                x_mm: 120,
                z_mm: -2_050,
                vx_mm: 0,
                vz_mm: 1_300,
                extra_radius_mm: 0,
            },
            NeighborPedestrian {
                x_mm: -200,
                z_mm: -2_250,
                vx_mm: 0,
                vz_mm: 1_200,
                extra_radius_mm: 0,
            },
        ];
        let safe = AegisCrowdShield::project_safe_velocity_doorway_aware(
            0,
            0,
            0,
            -1_200,
            2_400,
            false,
            &peers,
            &[],
            &mut metrics,
        );
        assert!(metrics.rvo_yields_total >= 1);
        assert!(
            safe.vx_mm() > 120 && safe.vx_mm() <= 400,
            "strolling RVO deflection must curve smoothly without >35% crab-skating spike: got vx={} vz={}",
            safe.vx_mm(),
            safe.vz_mm()
        );
        assert!(
            safe.vz_mm() <= -1_000,
            "forward stride momentum must remain dominant during gentle passing curve: got vz={}",
            safe.vz_mm()
        );
    }
}
