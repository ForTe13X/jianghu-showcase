//! The west boat is distinct from the eastern parade boat. Boarding walk,
//! retracting plank, one circuit, mooring and return all advance at 60 Hz.
use super::SongFestivalState;
use jianghu_core::{StateHasher, fixed::atan2_u16};
use jianghu_world::linan as lake;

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
}
