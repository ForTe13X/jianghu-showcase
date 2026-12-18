//! M60 Deterministic Northern Song Four-Season Living Festival Engine (`大宋四时节庆`).
//!
//! Couples directly to `weather.rs::SongSeason` to bring historic Northern Song seasonal civic life
//! across Qinghe, Bianjing, Suzhou, Quanzhou, and Songshan:
//!   - **Spring (`春霁`)** → `清明踏青 · 曲水流觞` (blossom outings, tea poetry & `+12%` vitality serenity)
//!   - **Summer (`夏霖`)** → `端阳竞渡 · 艾香龙舟` (canal dragon-boat regattas & zongzi demand)
//!   - **Autumn (`秋爽`)** → `中秋拜月 · 桂酒赏灯` (moon-viewing lantern plazas & `+18%` Qi calm)
//!   - **Winter (`冬雪`)** → `元宵鳌山 · 千灯夜游` (Bianjing/Qinghe *Aoshan* sky-lantern ocean, 48 3D floating lanterns!)

use jianghu_core::{RngService, RngStreamId, StateHash, StateHasher, cos_bps, sin_bps};

use crate::weather::SongSeason;
mod west_pier;
pub use west_pier::WestPier;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum SongFestivalId {
    #[default]
    QingmingOuting = 0,
    DuanwuDragonBoat = 1,
    MidAutumnMoon = 2,
    YuanxiaoLanterns = 3,
}

impl SongFestivalId {
    pub const ALL: [Self; 4] = [
        Self::QingmingOuting,
        Self::DuanwuDragonBoat,
        Self::MidAutumnMoon,
        Self::YuanxiaoLanterns,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v % 4 {
            0 => Self::QingmingOuting,
            1 => Self::DuanwuDragonBoat,
            2 => Self::MidAutumnMoon,
            _ => Self::YuanxiaoLanterns,
        }
    }

    #[inline]
    pub const fn from_season(s: SongSeason) -> Self {
        match s {
            SongSeason::Spring => Self::QingmingOuting,
            SongSeason::Summer => Self::DuanwuDragonBoat,
            SongSeason::Autumn => Self::MidAutumnMoon,
            SongSeason::Winter => Self::YuanxiaoLanterns,
        }
    }

    #[inline]
    pub const fn next(self) -> Self {
        Self::from_u8(((self as u8) + 1) % 4)
    }

    #[inline]
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::QingmingOuting => "清明踏青",
            Self::DuanwuDragonBoat => "端阳竞渡",
            Self::MidAutumnMoon => "中秋拜月",
            Self::YuanxiaoLanterns => "元宵鳌山",
        }
    }

    #[inline]
    pub const fn name_en(self) -> &'static str {
        match self {
            Self::QingmingOuting => "Qingming Outing",
            Self::DuanwuDragonBoat => "Dragon Boat Festival",
            Self::MidAutumnMoon => "Mid-Autumn Moon",
            Self::YuanxiaoLanterns => "Yuanxiao Lantern Sea",
        }
    }

    #[inline]
    pub const fn verse_zh(self) -> &'static str {
        match self {
            Self::QingmingOuting => "梨花风起正清明，游子寻春半出城",
            Self::DuanwuDragonBoat => "彩线轻缠红玉臂，小符斜挂绿云鬟",
            Self::MidAutumnMoon => "但愿人长久，千里共婵娟",
            Self::YuanxiaoLanterns => "东风夜放花千树，更吹落、星如雨",
        }
    }

    /// Number of active 3D rising *Kongming* sky-lanterns / blossoms spawned in the client pool (`0..=48`).
    #[inline]
    pub const fn sky_lantern_count(self) -> u8 {
        match self {
            Self::QingmingOuting => 14,
            Self::DuanwuDragonBoat => 20,
            Self::MidAutumnMoon => 34,
            Self::YuanxiaoLanterns => 48,
        }
    }

    /// Emissive tint RGB for floating 3D sky-lanterns / blossoms.
    #[inline]
    pub const fn lantern_rgb(self) -> [f32; 3] {
        match self {
            Self::QingmingOuting => [1.00, 0.72, 0.80], // Soft peach-blossom lanterns
            Self::DuanwuDragonBoat => [1.00, 0.78, 0.34], // Warm reed-gold canal lanterns
            Self::MidAutumnMoon => [1.00, 0.86, 0.44],  // Full-moon honey-gold lanterns
            Self::YuanxiaoLanterns => [1.00, 0.56, 0.18], // Imperial cinnabar-amber Aoshan sea
        }
    }

    /// Cultural dignity uplift in bps granted to living Song townsfolk during this festival.
    #[inline]
    pub const fn cultural_uplift_bps(self) -> u16 {
        match self {
            Self::QingmingOuting => 1_200,
            Self::DuanwuDragonBoat => 1_400,
            Self::MidAutumnMoon => 1_800,
            Self::YuanxiaoLanterns => 2_200,
        }
    }
}

/// M82 Number of buoyant carved lotus river lanterns drifting along West Lake, Yangzhou Canal & Qinghe.
pub const RIVER_LANTERN_COUNT: usize = 28;
/// M82 Number of painted Northern Song festival lantern pleasure skiffs (`画舫灯船`).
pub const LANTERN_BOAT_COUNT: usize = 4;
/// M84 Zero-churn pool of player-launched custom gilded Song Wishing Lotus Lanterns (`祈福河灯`).
pub const WISHING_LANTERN_POOL: usize = 8;

/// Four authentic Northern Song wishing lantern blessings (`四愿祈福`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum WishBlessingKind {
    #[default]
    MartialInsight = 0, // 武道精进 (+Qi)
    TradeProsperity = 1,  // 商途亨通 (+Copper)
    CulinaryEpiphany = 2, // 佳肴天成 (+Chabaixi Reputation)
    PeacefulSerenity = 3, // 平安顺遂 (+Full HP Serenity)
}

impl WishBlessingKind {
    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v % 4 {
            0 => Self::MartialInsight,
            1 => Self::TradeProsperity,
            2 => Self::CulinaryEpiphany,
            _ => Self::PeacefulSerenity,
        }
    }

    #[inline]
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::MartialInsight => "武道精进 · 剑心澄明",
            Self::TradeProsperity => "商途亨通 · 利济四海",
            Self::CulinaryEpiphany => "佳肴天成 · 味绝汴临",
            Self::PeacefulSerenity => "平安顺遂 · 岁岁长宁",
        }
    }
}

/// Player-launched custom imperial gilded wishing lotus lantern drifting across waterways (`M84`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WishingLanternLive {
    pub active: bool,
    pub waterway_idx: u8, // 0=Qinghe Qixia, 1=Linan West Lake, 2=Yangzhou Canal
    pub progress_bps: u16,
    pub lateral_mm: i16,
    pub age_ticks: u16,
    pub blessing: WishBlessingKind,
}

/// Interactive Lantern-Boat Passenger Ride state (`画舫登船夜游`, `M84`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LanternBoatRideState {
    pub boarded_boat_idx: Option<u8>,
    pub ride_ticks: u32,
    pub rides_completed: u32,
    pub scenic_inspiration_bps: u16,
}

/// Playable 3-stage Northern Song `茶百戏 · 点茶斗艺` timed whisking session (`M84`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChabaixiPlayerSession {
    /// Current ritual stage: `0=Idle`, `1=一击拂润膏`, `2=二击拂乳雾`, `3=三击拂水丹青`.
    pub whisk_stage: u8,
    /// Player foam-calligraphy quality in `0..=10_000` bps.
    pub foam_quality_bps: u16,
    /// Total tournament rounds won by the player (`点茶状元`).
    pub player_wins: u32,
    /// Cumulative Northern Song culinary & tea-art reputation points.
    pub tea_reputation: u32,
    /// Active foam-art painting pattern index (`0..4`).
    pub pattern_idx: u8,
}

impl ChabaixiPlayerSession {
    pub const PATTERN_NAMES_ZH: [&'static str; 4] =
        ["水墨寒梅", "西湖烟柳", "青龙戏珠", "万里江山"];
}

/// Deterministic event summary returned by `SongFestivalState::apply_interactive_action`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FestivalActionEvents {
    pub boarded_changed: Option<bool>,
    pub deck_teleport_mm: Option<(i32, i32, i32)>,
    pub wish_launched: Option<(u8, WishBlessingKind)>,
    pub chabaixi_stage: Option<u8>,
    pub chabaixi_won: bool,
    pub copper_reward: u32,
    pub qi_bonus_x10: i32,
    pub heal_full: bool,
}

/// Pure fixed-point boat deck world coordinates `(x_mm, y_mm, z_mm)` matching `eval_m82_lantern_boat_pose`.
#[must_use]
pub fn eval_lantern_boat_deck_mm(boat: &LanternBoatLive) -> (i32, i32, i32) {
    if boat.route_idx == 0 {
        let (x, y, z) = jianghu_world::linan::passenger_skiff(boat.progress_bps);
        let edge = boat
            .progress_bps
            .min(10000u16.saturating_sub(boat.progress_bps))
            .min(450);
        (
            x,
            y + sin_bps(boat.sway_phase_u16) * 22 * i32::from(edge) / 4_500_000,
            z,
        )
    } else if boat.route_idx == 1 {
        let (x, y, z) = jianghu_world::linan::skiff(boat.progress_bps);
        (x, y + sin_bps(boat.sway_phase_u16) * 22 / 10_000, z)
    } else {
        let ang_u16 = (((u32::from(boat.progress_bps)) * 65_536) / 10_000) as u16;
        let c_bps = cos_bps(ang_u16);
        let s_bps = sin_bps(ang_u16);
        // Yangzhou Grand Canal East Parade Lane (`center = (2104.2, 1.25, 673.0)`, `rx = 1.6 m`, `rz = 7.6 m`)
        let x = 2_104_200 + (c_bps * 1_600) / 10_000;
        let z = 673_000 + (s_bps * 7_600) / 10_000;
        (x, 1_250, z)
    }
}

/// Single drifting Song wooden lotus river-lantern (`西湖放河灯`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RiverLanternLive {
    /// `0` = Qinghe Qixia Pond, `1` = Linan West Lake, `2` = Yangzhou 24-Bridge Canal.
    pub waterway_idx: u8,
    /// Normalized current progress along waterway loop in `0..10_000` bps.
    pub progress_bps: u16,
    /// Lateral current offset in mm (`-3_200..=+3_200`).
    pub lateral_mm: i16,
    /// Vertical wave-bobbing phase (`0..=65_535`).
    pub bob_phase_u16: u16,
}

/// Painted Northern Song festival pleasure skiff hung with crimson-gold lanterns (`画舫灯船`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LanternBoatLive {
    /// `0..=1` = Linan West Lake parade loop, `2..=3` = Yangzhou Canal parade loop.
    pub route_idx: u8,
    /// Progress along parade loop in `0..10_000` bps.
    pub progress_bps: u16,
    /// Gentle hull roll/sway phase (`0..=65_535`).
    pub sway_phase_u16: u16,
}

/// Deterministic Northern Song `茶百戏 · 斗茶盛会` (Diancha Tea-Whisking Art Contest) state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChabaixiContestState {
    /// Current contest round (`0..3`).
    pub round_idx: u8,
    /// Ticks accumulated inside the current whisking round (`0..300`).
    pub round_ticks: u16,
    /// Cumulative `汤花咬盏` (foam calligraphy & cup-clinging) scores for the 3 Song tea masters.
    pub scores: [u16; 3],
    /// Reigning champion master index (`0..3`).
    pub champion_idx: u8,
    /// Total completed tea-contest rounds.
    pub rounds_completed: u32,
    /// Crowd applause/cheer counter.
    pub crowd_cheers_total: u32,
}

impl Default for ChabaixiContestState {
    fn default() -> Self {
        Self::new()
    }
}

impl ChabaixiContestState {
    pub const MASTER_NAMES_ZH: [&'static str; 3] = [
        "建安茶圣 · 蔡襄传人",
        "姑苏点茶女 · 苏云溪",
        "清河茗客 · 陆羽后学",
    ];

    pub const fn new() -> Self {
        Self {
            round_idx: 0,
            round_ticks: 0,
            scores: [86, 88, 84],
            champion_idx: 1,
            rounds_completed: 0,
            crowd_cheers_total: 0,
        }
    }

    pub fn step_tick(&mut self, festival_u8: u8) -> bool {
        self.round_ticks = self.round_ticks.saturating_add(1);
        if self.round_ticks >= 240 {
            self.round_ticks = 0;
            let r = self.round_idx;
            for m in 0..3usize {
                // Deterministic Northern Song Diancha water-pattern skill score (`80..=99`)
                let bonus =
                    (((r as u16) * 7 + (m as u16) * 11 + u16::from(festival_u8) * 5) % 19) + 81;
                self.scores[m] = bonus;
            }
            let mut best = 0usize;
            for m in 1..3usize {
                if self.scores[m] > self.scores[best] {
                    best = m;
                }
            }
            self.champion_idx = best as u8;
            self.round_idx = (self.round_idx + 1) % 3;
            self.rounds_completed = self.rounds_completed.saturating_add(1);
            self.crowd_cheers_total = self.crowd_cheers_total.saturating_add(1);
            return true;
        }
        false
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.round_idx)
            .u32(u32::from(self.round_ticks))
            .u32(u32::from(self.scores[0]))
            .u32(u32::from(self.scores[1]))
            .u32(u32::from(self.scores[2]))
            .u8(self.champion_idx)
            .u32(self.rounds_completed)
            .u32(self.crowd_cheers_total);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SongFestivalState {
    pub active: SongFestivalId,
    pub lantern_count: u8,
    pub cultural_uplift_bps: u16,
    pub celebrated_mask: u8,
    pub transitions_total: u32,
    pub manual_override_ticks: u32,
    /// M82 Drifting carved Song lotus river-lantern parade (`28` lanterns across Qinghe / West Lake / Yangzhou).
    pub river_lanterns: [RiverLanternLive; RIVER_LANTERN_COUNT],
    /// M82 Painted Northern Song lantern pleasure skiffs (`4` boats across West Lake & Yangzhou Canal).
    pub lantern_boats: [LanternBoatLive; LANTERN_BOAT_COUNT],
    /// M82 Live `茶百戏 · 斗茶盛会` Song tea-art contest pavilion state.
    pub tea_contest: ChabaixiContestState,
    /// M84 Interactive Lantern-Boat Passenger Ride state (`画舫登船夜游`).
    pub boat_ride: LanternBoatRideState,
    pub west_pier: WestPier,
    /// M84 Playable 3-stage `茶百戏` Diancha Tea-Whisking Mini-Game session.
    pub chabaixi_player: ChabaixiPlayerSession,
    /// M84 Custom player-launched gilded Wishing Lotus Lanterns (`8`-slot deterministic pool).
    pub wishing_lanterns: [WishingLanternLive; WISHING_LANTERN_POOL],
    pub next_wish_slot: u8,
    pub selected_blessing: WishBlessingKind,
    pub wishes_launched_total: u32,
}

impl Default for SongFestivalState {
    fn default() -> Self {
        Self::new()
    }
}

impl SongFestivalState {
    pub const fn new() -> Self {
        let f = SongFestivalId::QingmingOuting;
        let mut river_lanterns = [RiverLanternLive {
            waterway_idx: 0,
            progress_bps: 0,
            lateral_mm: 0,
            bob_phase_u16: 0,
        }; RIVER_LANTERN_COUNT];
        let mut i = 0usize;
        while i < RIVER_LANTERN_COUNT {
            // Distribute: 8 Qinghe Qixia Pond, 12 Linan West Lake, 8 Yangzhou 24-Bridge Canal
            let ww = if i < 8 {
                0u8
            } else if i < 20 {
                1u8
            } else {
                2u8
            };
            let local_i = if i < 8 {
                i
            } else if i < 20 {
                i - 8
            } else {
                i - 20
            };
            let cnt = if ww == 1 { 12 } else { 8 };
            let prog = ((local_i * 10_000) / cnt) as u16;
            let lat = (((i as i32 * 1_373) % 4_400) - 2_200) as i16;
            river_lanterns[i] = RiverLanternLive {
                waterway_idx: ww,
                progress_bps: prog,
                lateral_mm: lat,
                bob_phase_u16: ((i * 4_391) & 0xFFFF) as u16,
            };
            i += 1;
        }
        let lantern_boats = [
            LanternBoatLive {
                route_idx: 0,
                progress_bps: 0,
                sway_phase_u16: 0,
            },
            LanternBoatLive {
                route_idx: 1,
                progress_bps: 6_200,
                sway_phase_u16: 22_000,
            },
            LanternBoatLive {
                route_idx: 2,
                progress_bps: 2_400,
                sway_phase_u16: 41_000,
            },
            LanternBoatLive {
                route_idx: 3,
                progress_bps: 7_600,
                sway_phase_u16: 54_000,
            },
        ];
        Self {
            active: f,
            lantern_count: f.sky_lantern_count(),
            cultural_uplift_bps: f.cultural_uplift_bps(),
            celebrated_mask: 1u8 << (f as u8),
            transitions_total: 0,
            manual_override_ticks: 0,
            river_lanterns,
            lantern_boats,
            tea_contest: ChabaixiContestState::new(),
            west_pier: WestPier::Ashore,
            boat_ride: LanternBoatRideState {
                boarded_boat_idx: None,
                ride_ticks: 0,
                rides_completed: 0,
                scenic_inspiration_bps: 0,
            },
            chabaixi_player: ChabaixiPlayerSession {
                whisk_stage: 0,
                foam_quality_bps: 0,
                player_wins: 0,
                tea_reputation: 0,
                pattern_idx: 0,
            },
            wishing_lanterns: [WishingLanternLive {
                active: false,
                waterway_idx: 1,
                progress_bps: 0,
                lateral_mm: 0,
                age_ticks: 0,
                blessing: WishBlessingKind::MartialInsight,
            }; WISHING_LANTERN_POOL],
            next_wish_slot: 0,
            selected_blessing: WishBlessingKind::MartialInsight,
            wishes_launched_total: 0,
        }
    }

    /// M84 Interactive Festival Action Reducer:
    ///   - `1`: Board / Disembark cruising Festival Lantern Boat (West Lake `0` / Yangzhou `2`)
    ///   - `2`: Release a Custom Imperial Gilded Wishing Lotus Lantern (`放河灯祈福`)
    ///   - `3`: Execute a Timed `茶百戏` Diancha Tea-Whisking Stroke (`1 -> 2 -> 3` -> Championship Trophy!)
    ///   - `4`: Cycle active Wishing Blessing (`武道 / 商途 / 佳肴 / 平安`)
    pub fn apply_interactive_action(
        &mut self,
        action: u8,
        waterway_idx: u8,
        rng: &mut RngService,
    ) -> (FestivalActionEvents, Option<(String, [f32; 3])>) {
        let mut ev = FestivalActionEvents::default();
        match action {
            1 if waterway_idx == 1 => {
                let line = self
                    .west_pier
                    .press()
                    .map(|s| (s.to_owned(), [1.0, 0.80, 0.42]));
                (ev, line)
            }
            1 => {
                // Yangzhou still uses the canal transfer.
                if waterway_idx != 2 || self.west_pier.engaged() {
                    return (ev, None);
                }
                if self.boat_ride.boarded_boat_idx == Some(2) {
                    self.boat_ride.boarded_boat_idx = None;
                    self.boat_ride.rides_completed =
                        self.boat_ride.rides_completed.saturating_add(1);
                    ev.boarded_changed = Some(false);
                    ev.deck_teleport_mm = Some((2_089_500, 668_000, 1_200));
                    return (
                        ev,
                        Some((
                            format!(
                                "【画舫登岸】夜游雅兴大增（共乘画舫 {} 次 · 诗意灵感 +{}%）",
                                self.boat_ride.rides_completed,
                                self.boat_ride.scenic_inspiration_bps / 100
                            ),
                            [0.98, 0.80, 0.36],
                        )),
                    );
                }
                self.boat_ride.boarded_boat_idx = Some(2);
                self.boat_ride.scenic_inspiration_bps =
                    (self.boat_ride.scenic_inspiration_bps + 600).min(3_000);
                let (dx, dy, dz) = eval_lantern_boat_deck_mm(&self.lantern_boats[2]);
                ev.boarded_changed = Some(true);
                ev.deck_teleport_mm = Some((dx, dz, dy));
                (
                    ev,
                    Some((
                        "【扬州灯船夜游】登临二十四桥画舫，管弦灯影共浮运河！".to_owned(),
                        [1., 0.78, 0.34],
                    )),
                )
            }
            2 => {
                // Launch custom gilded Wishing Lotus Lantern onto active waterway (`Qinghe / West Lake / Yangzhou`)
                let slot = (self.next_wish_slot as usize) % WISHING_LANTERN_POOL;
                self.next_wish_slot = self.next_wish_slot.wrapping_add(1);
                let blessing = self.selected_blessing;
                let base_prog = if let Some(b_idx) = self.boat_ride.boarded_boat_idx {
                    (self.lantern_boats[b_idx as usize].progress_bps + 240) % 10_000
                } else {
                    ((slot as u16) * 1_150 + 1_400) % 10_000
                };
                let lat = rng.stream(RngStreamId::World).range_i32(-1_400, 1_400) as i16;
                self.wishing_lanterns[slot] = WishingLanternLive {
                    active: true,
                    waterway_idx: waterway_idx.min(2),
                    progress_bps: base_prog,
                    lateral_mm: lat,
                    age_ticks: 0,
                    blessing,
                };
                self.wishes_launched_total = self.wishes_launched_total.saturating_add(1);
                self.selected_blessing = WishBlessingKind::from_u8((blessing as u8) + 1);
                ev.wish_launched = Some((slot as u8, blessing));
                match blessing {
                    WishBlessingKind::MartialInsight => ev.qi_bonus_x10 = 450,
                    WishBlessingKind::TradeProsperity => {
                        ev.copper_reward = rng.stream(RngStreamId::Loot).range_i32(180, 360) as u32;
                    }
                    WishBlessingKind::CulinaryEpiphany => {
                        self.chabaixi_player.tea_reputation =
                            self.chabaixi_player.tea_reputation.saturating_add(35);
                    }
                    WishBlessingKind::PeacefulSerenity => ev.heal_full = true,
                }
                (
                    ev,
                    Some((
                        format!(
                            "【放灯祈福】燃放皇家鎏金莲灯 · 「{}」（累计祈福 {} 盏）",
                            blessing.label_zh(),
                            self.wishes_launched_total
                        ),
                        [1.0, 0.84, 0.36],
                    )),
                )
            }
            3 => {
                // Playable 3-stage `茶百戏 · 点茶斗艺` Timed Whisking Contest (`1 -> 2 -> 3`!)
                let next_stage = if self.chabaixi_player.whisk_stage >= 3 {
                    1
                } else {
                    self.chabaixi_player.whisk_stage + 1
                };
                self.chabaixi_player.whisk_stage = next_stage;
                let gain = rng.stream(RngStreamId::Loot).range_i32(2_900, 3_600) as u16;
                if next_stage == 1 {
                    self.chabaixi_player.foam_quality_bps = gain;
                } else {
                    self.chabaixi_player.foam_quality_bps = self
                        .chabaixi_player
                        .foam_quality_bps
                        .saturating_add(gain)
                        .min(10_000);
                }
                ev.chabaixi_stage = Some(next_stage);
                if next_stage == 3 {
                    let pat = ChabaixiPlayerSession::PATTERN_NAMES_ZH
                        [(self.chabaixi_player.pattern_idx as usize) % 4];
                    self.chabaixi_player.pattern_idx = (self.chabaixi_player.pattern_idx + 1) % 4;
                    let score = 88 + (self.chabaixi_player.foam_quality_bps / 900).min(12);
                    let won = score >= 94;
                    ev.chabaixi_won = won;
                    self.tea_contest.crowd_cheers_total =
                        self.tea_contest.crowd_cheers_total.saturating_add(1);
                    let reward = rng.stream(RngStreamId::Loot).range_i32(260, 480) as u32;
                    ev.copper_reward = if won { reward + 220 } else { reward };
                    self.chabaixi_player.tea_reputation = self
                        .chabaixi_player
                        .tea_reputation
                        .saturating_add(if won { 65 } else { 30 });
                    if won {
                        self.chabaixi_player.player_wins =
                            self.chabaixi_player.player_wins.saturating_add(1);
                    }
                    return (
                        ev,
                        Some((
                            format!(
                                "【茶百戏 · 水丹青成】三击拂绘「{}」得 {} 分！{} +{}文（茶艺声望 {}）",
                                pat,
                                score,
                                if won {
                                    "力压群雄折桂！"
                                } else {
                                    "满座称妙！"
                                },
                                ev.copper_reward,
                                self.chabaixi_player.tea_reputation
                            ),
                            [0.42, 0.96, 0.78],
                        )),
                    );
                }
                let stage_zh = if next_stage == 1 {
                    "一击拂 · 建盏润膏"
                } else {
                    "二击拂 · 汤花乳雾"
                };
                (
                    ev,
                    Some((
                        format!(
                            "【点茶斗艺】{}（汤花品质 {}%）",
                            stage_zh,
                            self.chabaixi_player.foam_quality_bps / 100
                        ),
                        [0.86, 0.94, 0.72],
                    )),
                )
            }
            4 => {
                self.selected_blessing =
                    WishBlessingKind::from_u8((self.selected_blessing as u8) + 1);
                (
                    ev,
                    Some((
                        format!("【切换祈福愿】{}", self.selected_blessing.label_zh()),
                        [1.0, 0.86, 0.44],
                    )),
                )
            }
            _ => (ev, None),
        }
    }

    pub fn set_festival(&mut self, fest: SongFestivalId, hold_ticks: u32) -> (String, [f32; 3]) {
        if self.active != fest {
            self.transitions_total = self.transitions_total.saturating_add(1);
        }
        self.active = fest;
        self.lantern_count = fest.sky_lantern_count();
        self.cultural_uplift_bps = fest.cultural_uplift_bps();
        self.celebrated_mask |= 1u8 << (fest as u8);
        self.manual_override_ticks = hold_ticks;
        (
            format!("【大宋节庆】{} · 「{}」", fest.name_zh(), fest.verse_zh()),
            fest.lantern_rgb(),
        )
    }

    pub fn cycle_next(&mut self) -> (String, [f32; 3]) {
        let next = self.active.next();
        self.set_festival(next, 2_400)
    }

    /// Synchronize festival organically with `SongSeason` unless manually held for preview/showcase,
    /// advancing drifting river-lantern currents, painted lantern skiffs, and `茶百戏` tea-contest rounds!
    pub fn step_tick(&mut self, season: SongSeason) -> Option<(String, [f32; 3])> {
        for rl in &mut self.river_lanterns {
            let speed = if rl.waterway_idx == 1 { 6u16 } else { 8u16 };
            rl.progress_bps = (rl.progress_bps + speed) % 10_000;
            rl.bob_phase_u16 = rl.bob_phase_u16.wrapping_add(480);
        }
        for lb in &mut self.lantern_boats {
            if lb.route_idx != 0 {
                lb.progress_bps = (lb.progress_bps + 5) % 10_000;
            }
            lb.sway_phase_u16 = lb.sway_phase_u16.wrapping_add(340);
        }
        if self.boat_ride.boarded_boat_idx.is_some() {
            self.boat_ride.ride_ticks = self.boat_ride.ride_ticks.saturating_add(1);
        }
        for wl in &mut self.wishing_lanterns {
            if wl.active {
                let spd = if wl.waterway_idx == 1 { 5u16 } else { 7u16 };
                wl.progress_bps = (wl.progress_bps + spd) % 10_000;
                wl.age_ticks = wl.age_ticks.saturating_add(1);
            }
        }
        let contest_finished = self.tea_contest.step_tick(self.active as u8);

        if self.manual_override_ticks > 0 {
            self.manual_override_ticks -= 1;
            if contest_finished {
                let champ =
                    ChabaixiContestState::MASTER_NAMES_ZH[self.tea_contest.champion_idx as usize];
                return Some((
                    format!(
                        "【茶百戏 · 斗茶夺魁】{} 汤花咬盏 {} 分折桂！满座饮茶喝彩",
                        champ, self.tea_contest.scores[self.tea_contest.champion_idx as usize]
                    ),
                    [0.98, 0.84, 0.42],
                ));
            }
            return None;
        }
        let target = SongFestivalId::from_season(season);
        if target != self.active {
            Some(self.set_festival(target, 0))
        } else if contest_finished {
            let champ =
                ChabaixiContestState::MASTER_NAMES_ZH[self.tea_contest.champion_idx as usize];
            Some((
                format!(
                    "【茶百戏 · 斗茶夺魁】{} 汤花咬盏 {} 分折桂！",
                    champ, self.tea_contest.scores[self.tea_contest.champion_idx as usize]
                ),
                [0.98, 0.84, 0.42],
            ))
        } else {
            None
        }
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.active as u8)
            .u8(self.lantern_count)
            .u32(u32::from(self.cultural_uplift_bps))
            .u8(self.celebrated_mask)
            .u32(self.transitions_total)
            .u32(self.manual_override_ticks);
        for rl in &self.river_lanterns {
            h.u8(rl.waterway_idx)
                .u32(u32::from(rl.progress_bps))
                .i16(rl.lateral_mm)
                .u32(u32::from(rl.bob_phase_u16));
        }
        for lb in &self.lantern_boats {
            h.u8(lb.route_idx)
                .u32(u32::from(lb.progress_bps))
                .u32(u32::from(lb.sway_phase_u16));
        }
        self.tea_contest.hash_into(h);
        self.west_pier.hash_into(h);
        h.u8(self.boat_ride.boarded_boat_idx.unwrap_or(255))
            .u32(self.boat_ride.ride_ticks)
            .u32(self.boat_ride.rides_completed)
            .u32(u32::from(self.boat_ride.scenic_inspiration_bps))
            .u8(self.chabaixi_player.whisk_stage)
            .u32(u32::from(self.chabaixi_player.foam_quality_bps))
            .u32(self.chabaixi_player.player_wins)
            .u32(self.chabaixi_player.tea_reputation)
            .u8(self.next_wish_slot)
            .u8(self.selected_blessing as u8)
            .u32(self.wishes_launched_total);
        for wl in &self.wishing_lanterns {
            h.u8(u8::from(wl.active))
                .u8(wl.waterway_idx)
                .u32(u32::from(wl.progress_bps))
                .i16(wl.lateral_mm)
                .u8(wl.blessing as u8);
        }
    }

    pub fn state_hash(&self) -> StateHash {
        let mut h = StateHash::builder();
        self.hash_into(&mut h);
        h.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m60_song_four_season_festivals_couple_to_seasons_and_sky_lanterns_deterministically() {
        let run = || {
            let mut st = SongFestivalState::new();
            for s in SongSeason::ALL {
                let _ = st.step_tick(s);
            }
            assert_eq!(st.celebrated_mask, 0b1111);
            assert_eq!(st.active, SongFestivalId::YuanxiaoLanterns);
            assert_eq!(st.lantern_count, 48);
            assert_eq!(st.cultural_uplift_bps, 2_200);
            st.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn m82_river_lantern_parade_boats_and_chabaixi_tea_contest_are_deterministic() {
        let run = || {
            let mut st = SongFestivalState::new();
            let _ = st.set_festival(SongFestivalId::YuanxiaoLanterns, 600);
            let p0 = st.river_lanterns[0].progress_bps;
            let positions = st.lantern_boats.map(|b| b.progress_bps);
            let mut cheers = 0u32;
            for _ in 0..520 {
                if st.step_tick(SongSeason::Winter).is_some() {
                    cheers += 1;
                }
            }
            assert_ne!(st.river_lanterns[0].progress_bps, p0);
            assert_eq!(st.lantern_boats[0].progress_bps, positions[0]);
            for (boat, start) in st.lantern_boats[1..].iter().zip(&positions[1..]) {
                assert_eq!(boat.progress_bps, (start + 520 * 5) % 10_000);
            }
            assert!(st.tea_contest.rounds_completed >= 2);
            assert!(cheers >= 2);
            st.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn m84_interactive_boat_boarding_chabaixi_whisk_and_wishing_lanterns_are_deterministic() {
        let run = || {
            let mut st = SongFestivalState::new();
            let mut rng = RngService::new(8401);

            use jianghu_world::linan;
            // Begin on the pier. The button reserves a walkway. Only a
            // completed walk may put the player on deck.
            let (e_board, _) = st.apply_interactive_action(1, 1, &mut rng);
            assert_eq!(e_board.deck_teleport_mm, None);
            assert_eq!(st.west_pier, WestPier::Approach);
            let mut p = (linan::PIER_X, linan::PIER.top, linan::RETURN_Z);
            let advance = |st: &mut SongFestivalState, p: &mut (i32, i32, i32)| {
                let _ = st.step_tick(SongSeason::Autumn);
                *p = st
                    .advance_west_pier(p.0, p.2, &Default::default())
                    .unwrap()
                    .position;
            };
            let approach = linan::RETURN_Z
                .abs_diff(linan::BERTH_Z)
                .div_ceil(linan::PIER_STEP_MM as u32);
            for _ in 0..approach {
                assert_eq!(st.boat_ride.boarded_boat_idx, None);
                advance(&mut st, &mut p);
            }
            assert_eq!(st.boat_ride.boarded_boat_idx, Some(0));
            let d0 = eval_lantern_boat_deck_mm(&st.lantern_boats[0]);
            for _ in 0..60 {
                advance(&mut st, &mut p);
            }
            let d1 = eval_lantern_boat_deck_mm(&st.lantern_boats[0]);
            assert_ne!(d0, d1);
            assert_eq!(st.boat_ride.ride_ticks, 60);

            // 2. Launch 2 custom gilded Wishing Lotus Lanterns while aboard & on shore
            let (w0, _) = st.apply_interactive_action(2, 1, &mut rng);
            assert!(w0.wish_launched.is_some());
            assert!(st.wishing_lanterns[0].active);
            let (e_off, _) = st.apply_interactive_action(1, 1, &mut rng);
            assert_eq!(e_off.deck_teleport_mm, None);
            assert_eq!(st.boat_ride.boarded_boat_idx, Some(0));
            for _ in 0..(u32::from(linan::PASSAGE_TICKS) - 60 + approach) {
                assert!(st.west_pier.engaged());
                advance(&mut st, &mut p);
            }
            assert!(!st.west_pier.engaged());
            assert_eq!(p, (linan::PIER_X, linan::PIER.top, linan::RETURN_Z));
            assert_eq!(st.boat_ride.rides_completed, 1);
            let (w1, _) = st.apply_interactive_action(2, 2, &mut rng);
            assert!(w1.wish_launched.is_some());
            assert_eq!(st.wishes_launched_total, 2);

            // 3. Complete a full 3-stage `茶百戏` Diancha whisking tournament round
            let (s1, _) = st.apply_interactive_action(3, 1, &mut rng);
            let (s2, _) = st.apply_interactive_action(3, 1, &mut rng);
            let (s3, _) = st.apply_interactive_action(3, 1, &mut rng);
            assert_eq!(s1.chabaixi_stage, Some(1));
            assert_eq!(s2.chabaixi_stage, Some(2));
            assert_eq!(s3.chabaixi_stage, Some(3));
            assert!(s3.copper_reward > 0);
            assert!(st.chabaixi_player.tea_reputation >= 30);
            st.state_hash()
        };
        assert_eq!(run(), run());
    }
}
