//! The west boat is distinct from the eastern parade boat. Boarding walk,
//! retracting plank, one circuit, mooring and return all advance at 60 Hz.
use super::SongFestivalState;
use jianghu_core::{
    StateHasher,
    fixed::{atan2_u16, cos_bps, sin_bps},
    isqrt_u64,
};
use jianghu_world::linan as lake;

/// Hull collision margin (`2.6 m`) keeping the free-steered West Lake pleasure skiff cleanly off
/// banks, Su Causeway, piers, arch-bridge pilings, moored houseboats, and stone lanterns.
const SKIFF_HULL_PAD_MM: i32 = 2_600;
/// Maximum free-helm sculling speed in millimeters per second (`3.6 m/s`).
const SKIFF_MAX_SPEED_MM_S: i32 = 3_600;
/// Safe northern open-water waypoint clear of pier/houseboats used when returning to berth.
const SKIFF_BERTH_APPROACH_Z: i32 = lake::BERTH_Z - 3_510;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum WestPier {
    #[default]
    Ashore,
    Approach,
    Sailing {
        elapsed: u16,
        return_requested: bool,
    },
    Leave {
        sailed: bool,
    },
}

impl WestPier {
    pub fn engaged(self) -> bool {
        self != Self::Ashore
    }
    pub fn walking(self) -> bool {
        matches!(self, Self::Approach | Self::Leave { .. })
    }

    pub fn folded_bps(self) -> u16 {
        match self {
            Self::Sailing { elapsed, .. } => {
                let t = elapsed
                    .min(lake::PASSAGE_TICKS.saturating_sub(elapsed))
                    .min(lake::FOLD_TICKS);
                (10000 * u32::from(t) / u32::from(lake::FOLD_TICKS)) as u16
            }
            _ => 0,
        }
    }

    pub fn prompt(self) -> &'static str {
        match self {
            Self::Ashore => "［V］登船 · 西湖画舫",
            Self::Approach => "［V］取消登船 · 返回苏堤",
            Self::Sailing {
                return_requested: true,
                ..
            } => "已约返渡 · 靠岸后下船",
            Self::Sailing {
                elapsed: lake::PASSAGE_TICKS,
                ..
            } => "［V］下船 · 苏堤西码头",
            Self::Sailing { .. } => "［V］预约返渡 · 游罢下船",
            Self::Leave { .. } => "正在返回苏堤",
        }
    }

    pub(super) fn press(&mut self) -> Option<&'static str> {
        match self {
            Self::Ashore => {
                *self = Self::Approach;
                Some("【苏堤西渡】沿栈桥登船，途中再按 V 可折返。")
            }
            Self::Approach => {
                *self = Self::Leave { sailed: false };
                Some("【苏堤西渡】暂且不游，原路返回。")
            }
            Self::Sailing {
                return_requested, ..
            } if !*return_requested => {
                *return_requested = true;
                Some("【画舫返渡】船家应声，靠岸后沿跳板下船。")
            }
            _ => None,
        }
    }
    pub(super) fn hash_into(self, h: &mut StateHasher) {
        let (stage, ticks, flag) = match self {
            Self::Ashore => (0, 0, false),
            Self::Approach => (1, 0, false),
            Self::Sailing {
                elapsed,
                return_requested,
            } => (2, elapsed, return_requested),
            Self::Leave { sailed } => (3, 0, sailed),
        };
        h.u8(stage).u32(u32::from(ticks)).u8(u8::from(flag));
    }

    /// T4: Pure-integer navigable water clearance test for playable West Lake skiff free-helm
    /// steering (`lake::WATER` inset by hull margin, strictly clear of causeway, pier, forecourt,
    /// terrace, arch-bridge pilings, moored houseboats, and stone lanterns).
    #[inline]
    pub fn is_skiff_water_clear(x_mm: i32, z_mm: i32) -> bool {
        let w = lake::WATER;
        if x_mm < w.left + SKIFF_HULL_PAD_MM
            || x_mm > w.right - SKIFF_HULL_PAD_MM
            || z_mm < w.north + SKIFF_HULL_PAD_MM
            || z_mm > w.south - SKIFF_HULL_PAD_MM
        {
            return false;
        }
        let hits_rect = |r: lake::Rect, pad: i32| -> bool {
            x_mm >= r.left - pad
                && x_mm <= r.right + pad
                && z_mm >= r.north - pad
                && z_mm <= r.south + pad
        };
        if hits_rect(lake::CAUSEWAY.rect, SKIFF_HULL_PAD_MM)
            || hits_rect(lake::PIER.rect, SKIFF_HULL_PAD_MM)
            || hits_rect(lake::FORECOURT.rect, SKIFF_HULL_PAD_MM)
            || hits_rect(lake::TERRACE.rect, SKIFF_HULL_PAD_MM)
            || hits_rect(lake::ARCH, SKIFF_HULL_PAD_MM)
        {
            return false;
        }
        for &(hx, hz) in &lake::HOUSEBOATS {
            let dx = i64::from(x_mm - hx);
            let dz = i64::from(z_mm - hz);
            if dx * dx + dz * dz < 4_200i64 * 4_200i64 {
                return false;
            }
        }
        for &(lx, lz) in &lake::WEST_STONE_LANTERNS {
            let dx = i64::from(x_mm - lx);
            let dz = i64::from(z_mm - lz);
            if dx * dx + dz * dz < 2_200i64 * 2_200i64 {
                return false;
            }
        }
        true
    }
}

pub(crate) struct PassengerMotion {
    pub position: (i32, i32, i32),
    pub relative: (i32, i32),
    pub facing: u16,
}

impl SongFestivalState {
    pub(crate) fn leave_region(&mut self) {
        self.west_pier = WestPier::Ashore;
        self.boat_ride.boarded_boat_idx = None;
        self.lantern_boats[0].progress_bps = 0;
    }

    pub(crate) fn advance_west_pier(
        &mut self,
        x: i32,
        z: i32,
        visitors: &crate::life_sim::lake_walkers::Walkers,
    ) -> Option<PassengerMotion> {
        let target = match self.west_pier {
            WestPier::Ashore => return None,
            WestPier::Sailing {
                elapsed,
                return_requested,
            } => {
                let tick = (elapsed + 1).min(lake::PASSAGE_TICKS);
                let progress = lake::lap_progress(tick);
                self.lantern_boats[0].progress_bps = progress;
                self.west_pier = WestPier::Sailing {
                    elapsed: tick,
                    return_requested,
                };
                if tick == lake::PASSAGE_TICKS && return_requested {
                    self.west_pier = WestPier::Leave { sailed: true };
                    self.boat_ride.boarded_boat_idx = None;
                }
                return Some(PassengerMotion {
                    position: super::eval_lantern_boat_deck_mm(&self.lantern_boats[0]),
                    relative: (0, 0),
                    facing: 0u16.wrapping_sub((u32::from(progress) * 65_536 / 10000) as u16),
                });
            }
            WestPier::Approach => lake::BERTH_Z,
            WestPier::Leave { .. } => lake::RETURN_Z,
        };
        // Align on the reserved centre lane before stepping under the arch.
        // The neighbouring resident lanes remain 900 mm either side.
        let (dx, dz) = visitors.pier_step((x, z), target);
        let (nx, nz) = (x + dx, z + dz);
        if nx == lake::PIER_X && nz == target {
            if target == lake::BERTH_Z {
                self.west_pier = WestPier::Sailing {
                    elapsed: 0,
                    return_requested: false,
                };
                self.boat_ride.boarded_boat_idx = Some(0);
            } else {
                if self.west_pier == (WestPier::Leave { sailed: true }) {
                    self.boat_ride.rides_completed =
                        self.boat_ride.rides_completed.saturating_add(1);
                    self.boat_ride.scenic_inspiration_bps =
                        (self.boat_ride.scenic_inspiration_bps + 600).min(3000);
                }
                self.west_pier = WestPier::Ashore;
            }
        }
        Some(PassengerMotion {
            position: (nx, lake::passage_y(nz), nz),
            relative: if self.west_pier.walking() {
                (dx * 60, dz * 60)
            } else {
                (0, 0)
            },
            facing: if (dx, dz) == (0, 0) {
                atan2_u16(target - z, lake::PIER_X - x)
            } else {
                atan2_u16(dz, dx)
            },
        })
    }

    /// T4: Advances the West Lake pleasure skiff with optional playable free-helm WASD steering.
    /// When `move_x == 0 && move_z == 0` and `helm.active == false`, delegates bit-identically to
    /// `advance_west_pier` so existing automated cruises, showcases, and `StateHash`es stay intact.
    pub(crate) fn advance_west_pier_with_helm(
        &mut self,
        x: i32,
        z: i32,
        helm: &mut crate::sim::WestLakeSkiffHelm,
        move_x: i16,
        move_z: i16,
        visitors: &crate::life_sim::lake_walkers::Walkers,
    ) -> Option<PassengerMotion> {
        let WestPier::Sailing {
            elapsed,
            return_requested,
        } = self.west_pier
        else {
            helm.reset();
            return self.advance_west_pier(x, z, visitors);
        };

        let helm_requested = move_x.abs() > 120 || move_z.abs() > 120;
        if !helm.active {
            // Require a neutral-stick tick after gangplank fold before engaging free-helm so a
            // key held continuously from shore during pier approach never hijacks the automated ride.
            if !helm_requested && elapsed.saturating_add(1) >= lake::FOLD_TICKS && !return_requested
            {
                helm.armed = true;
            }
            if !helm.armed || !helm_requested || elapsed < lake::FOLD_TICKS || return_requested {
                return self.advance_west_pier(x, z, visitors);
            }
            let (bx, _, bz) = super::eval_lantern_boat_deck_mm(&self.lantern_boats[0]);
            let prog = self.lantern_boats[0].progress_bps;
            let yaw = 0u16.wrapping_sub((u32::from(prog) * 65_536 / 10_000) as u16);
            helm.active = true;
            helm.x_mm = bx;
            helm.z_mm = bz;
            helm.yaw_u16 = yaw;
            helm.speed_mm_s = 1_200;
            helm.returning_to_berth = false;
        }

        if return_requested {
            helm.returning_to_berth = true;
        }

        let sway_y = lake::SKIFF_KEEL
            + lake::SKIFF_FLOOR
            + (sin_bps(self.lantern_boats[0].sway_phase_u16) * 20) / 10_000;

        if helm.returning_to_berth {
            // Smooth autopilot back to West Pier berth `(PIER_X, BERTH_Z)` with obstacle avoidance.
            let direct_dx = lake::PIER_X - helm.x_mm;
            let direct_dz = lake::BERTH_Z - helm.z_mm;
            let direct_dist = isqrt_u64(
                (i64::from(direct_dx) * i64::from(direct_dx)
                    + i64::from(direct_dz) * i64::from(direct_dz)) as u64,
            ) as i32;
            if direct_dist <= 260 {
                helm.reset();
                self.lantern_boats[0].progress_bps = 0;
                // Hand back to the final unfold window so the gangplank lowers cleanly and disembarks.
                self.west_pier = WestPier::Sailing {
                    elapsed: lake::PASSAGE_TICKS.saturating_sub(lake::FOLD_TICKS),
                    return_requested: true,
                };
                return Some(PassengerMotion {
                    position: super::eval_lantern_boat_deck_mm(&self.lantern_boats[0]),
                    relative: (0, 0),
                    facing: 0,
                });
            }
            // If south of the pier tip or blocked by a houseboat/pier, route via open water north of berth.
            let (tx, tz) =
                if helm.z_mm > lake::BERTH_Z - 400 && (helm.x_mm - lake::PIER_X).abs() > 2_200 {
                    (lake::PIER_X, SKIFF_BERTH_APPROACH_Z)
                } else {
                    (lake::PIER_X, lake::BERTH_Z)
                };
            let dx = tx - helm.x_mm;
            let dz = tz - helm.z_mm;
            let desired_yaw = atan2_u16(dz, dx);
            helm.yaw_u16 = step_yaw_toward(helm.yaw_u16, desired_yaw, 1_800);
            let step_mm = 54.min(direct_dist.max(1));
            let vx = (cos_bps(desired_yaw) * step_mm) / 10_000;
            let vz = (sin_bps(desired_yaw) * step_mm) / 10_000;
            let (nx, nz) = slide_skiff_water(helm.x_mm, helm.z_mm, helm.x_mm + vx, helm.z_mm + vz);
            if nx == helm.x_mm && nz == helm.z_mm {
                // Step nudged gently toward open north-west water if grazing a houseboat/lantern.
                let (wx, wz) = slide_skiff_water(
                    helm.x_mm,
                    helm.z_mm,
                    helm.x_mm + if helm.x_mm < lake::PIER_X { 32 } else { -32 },
                    helm.z_mm - 32,
                );
                helm.x_mm = wx;
                helm.z_mm = wz;
            } else {
                helm.x_mm = nx;
                helm.z_mm = nz;
            }
            helm.speed_mm_s = (step_mm * 60) as i16;
        } else {
            // Live player WASD free-helm sculling within navigable West Lake water bounds.
            if helm_requested {
                let desired_yaw = atan2_u16(i32::from(move_z), i32::from(move_x));
                helm.yaw_u16 = step_yaw_toward(helm.yaw_u16, desired_yaw, 1_450);
                let mag = isqrt_u64(
                    (i64::from(move_x) * i64::from(move_x) + i64::from(move_z) * i64::from(move_z))
                        as u64,
                )
                .min(1_000) as i32;
                let target_spd = (SKIFF_MAX_SPEED_MM_S * mag) / 1_000;
                let cur = i32::from(helm.speed_mm_s);
                let next = if cur < target_spd {
                    (cur + 140).min(target_spd)
                } else {
                    (cur - 90).max(target_spd)
                };
                helm.speed_mm_s = next as i16;
            } else {
                // Smooth hydrodynamic drag when releasing WASD
                helm.speed_mm_s = ((i32::from(helm.speed_mm_s) * 92) / 100) as i16;
                if helm.speed_mm_s.abs() < 40 {
                    helm.speed_mm_s = 0;
                }
            }
            let step_mm = i32::from(helm.speed_mm_s) / 60;
            if step_mm > 0 {
                let dx = (cos_bps(helm.yaw_u16) * step_mm) / 10_000;
                let dz = (sin_bps(helm.yaw_u16) * step_mm) / 10_000;
                let (nx, nz) =
                    slide_skiff_water(helm.x_mm, helm.z_mm, helm.x_mm + dx, helm.z_mm + dz);
                helm.x_mm = nx;
                helm.z_mm = nz;
            }
        }

        // Keep gangplank folded while out on open water and sync boat loop progress cleanly.
        let held_elapsed = elapsed.clamp(
            lake::FOLD_TICKS,
            lake::PASSAGE_TICKS.saturating_sub(lake::FOLD_TICKS + 1),
        );
        self.west_pier = WestPier::Sailing {
            elapsed: held_elapsed,
            return_requested: helm.returning_to_berth,
        };
        let loop_angle = atan2_u16(helm.x_mm - lake::PIER_X, helm.z_mm - SKIFF_BERTH_APPROACH_Z);
        let prog = ((u32::from(loop_angle) * 10_000) / 65_536) as u16;
        self.lantern_boats[0].progress_bps = prog.clamp(450, 9_550);

        Some(PassengerMotion {
            position: (helm.x_mm, sway_y, helm.z_mm),
            relative: (0, 0),
            facing: helm.yaw_u16,
        })
    }
}

#[inline]
fn step_yaw_toward(cur: u16, target: u16, max_step: u16) -> u16 {
    let diff = target.wrapping_sub(cur) as i16;
    let step = i32::from(max_step);
    let clamped = i32::from(diff).clamp(-step, step) as i16;
    cur.wrapping_add(clamped as u16)
}

#[inline]
fn slide_skiff_water(ox: i32, oz: i32, nx: i32, nz: i32) -> (i32, i32) {
    if WestPier::is_skiff_water_clear(nx, nz) {
        (nx, nz)
    } else if WestPier::is_skiff_water_clear(nx, oz) {
        (nx, oz)
    } else if WestPier::is_skiff_water_clear(ox, nz) {
        (ox, nz)
    } else {
        (ox, oz)
    }
}
