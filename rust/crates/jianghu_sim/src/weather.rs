//! M56 Deterministic Northern Song Four-Season & Dynamic Weather Simulation Engine (`jianghu_sim::weather`).
//!
//! Pure integer / fixed-point (`0..=10_000` bps) meteorological simulation driven strictly via
//! `RngStreamId::World` and `day_count` (zero floating-point transcendentals, zero SceneTree deps).
//! Couples dynamically to:
//!   - **Mountain Ordeal (`mountain_ordeal.rs`)**: Rain/Monsoon slickens granite stairs (+25% grip
//!     burn), Alpine Snow deepens chill (+40%), while Golden Afterglow grants +15% awe uplift!
//!   - **Maritime Trade (`ontology_supply.rs` & Region 12 `泉州刺桐港`)**: Seasonal monsoon tailwind
//!     accelerates Song *Fuchuan* sea junks without breaking Base-Stock zero-bullwhip invariants.
//!   - **Autonomous Living (`desiring_living.rs`)**: Exposes authentic *WorldClim* seasonal
//!     temperature (`temp_c_tenths`) & precipitation intensity to `SongWorldContext`.
//!   - **Client Atmosphere & GPU Particles**: Streams deterministic rain, snow, mist density, and
//!     monsoon wind vectors for real-time 3D weather rendering.

use jianghu_core::{RngService, RngStreamId, StateHasher};
use jianghu_world::WorldRegionId;

/// Authentic Northern Song Four Seasons (`四时节候`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SongSeason {
    #[default]
    Spring = 0, // 春霁 · 杏花微雨
    Summer = 1, // 盛夏 · 南风海舶
    Autumn = 2, // 金秋 · 霜枫高爽
    Winter = 3, // 朔冬 · 峻岭飞雪
}

impl SongSeason {
    pub const ALL: [Self; 4] = [Self::Spring, Self::Summer, Self::Autumn, Self::Winter];

    pub const fn from_day(day: u16) -> Self {
        match ((day.saturating_sub(1)) / 7) % 4 {
            0 => Self::Spring,
            1 => Self::Summer,
            2 => Self::Autumn,
            _ => Self::Winter,
        }
    }

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Spring => "春霁",
            Self::Summer => "盛夏",
            Self::Autumn => "金秋",
            Self::Winter => "朔冬",
        }
    }

    pub const fn name_en(self) -> &'static str {
        match self {
            Self::Spring => "Spring",
            Self::Summer => "Summer",
            Self::Autumn => "Autumn",
            Self::Winter => "Winter",
        }
    }

    /// Seasonal baseline lowland temperature in tenths of °C (grounded in Northern Song *WorldClim*).
    pub const fn base_temp_c_tenths(self) -> i16 {
        match self {
            Self::Spring => 165, // 16.5°C
            Self::Summer => 275, // 27.5°C
            Self::Autumn => 155, // 15.5°C
            Self::Winter => 25,  //  2.5°C
        }
    }
}

/// Six dynamic Northern Song weather regimes (`六象天时`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum WeatherRegime {
    #[default]
    ClearSunlit = 0, // 晴日朗照
    MountainMist = 1,    // 山岚云雾
    JiangnanRain = 2,    // 江南烟雨
    AlpineSnow = 3,      // 高山飞雪
    MonsoonSquall = 4,   // 南海季风骤雨
    GoldenAfterglow = 5, // 雨霁晚霞
}

impl WeatherRegime {
    pub const ALL: [Self; 6] = [
        Self::ClearSunlit,
        Self::MountainMist,
        Self::JiangnanRain,
        Self::AlpineSnow,
        Self::MonsoonSquall,
        Self::GoldenAfterglow,
    ];

    pub const fn from_u8(v: u8) -> Self {
        match v % 6 {
            1 => Self::MountainMist,
            2 => Self::JiangnanRain,
            3 => Self::AlpineSnow,
            4 => Self::MonsoonSquall,
            5 => Self::GoldenAfterglow,
            _ => Self::ClearSunlit,
        }
    }

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::ClearSunlit => "晴朗",
            Self::MountainMist => "山岚",
            Self::JiangnanRain => "烟雨",
            Self::AlpineSnow => "飞雪",
            Self::MonsoonSquall => "海风骤雨",
            Self::GoldenAfterglow => "雨霁霞光",
        }
    }

    pub const fn name_en(self) -> &'static str {
        match self {
            Self::ClearSunlit => "Clear",
            Self::MountainMist => "Mist",
            Self::JiangnanRain => "Rain",
            Self::AlpineSnow => "Snow",
            Self::MonsoonSquall => "Monsoon",
            Self::GoldenAfterglow => "Afterglow",
        }
    }

    /// Precipitation intensity in basis points (`0..=10_000`).
    pub const fn precip_bps(self) -> u16 {
        match self {
            Self::ClearSunlit => 0,
            Self::MountainMist => 1_200,
            Self::JiangnanRain => 6_800,
            Self::AlpineSnow => 6_200,
            Self::MonsoonSquall => 9_400,
            Self::GoldenAfterglow => 800,
        }
    }

    /// Atmospheric mist/fog thickness in basis points (`0..=10_000`).
    pub const fn fog_density_bps(self) -> u16 {
        match self {
            Self::ClearSunlit => 1_000,
            Self::MountainMist => 6_800,
            Self::JiangnanRain => 4_800,
            Self::AlpineSnow => 5_200,
            Self::MonsoonSquall => 6_400,
            Self::GoldenAfterglow => 2_400,
        }
    }

    /// Slickness penalty multiplier for Mountain Ordeal climbing grip (`10_000 = 1.00x`).
    pub const fn climb_grip_drain_mult_bps(self) -> u16 {
        match self {
            Self::ClearSunlit | Self::GoldenAfterglow => 10_000,
            Self::MountainMist => 10_800,
            Self::JiangnanRain => 12_400,
            Self::AlpineSnow => 12_800,
            Self::MonsoonSquall => 13_500,
        }
    }

    /// Extra chill accumulation multiplier on high peaks (`10_000 = 1.00x`).
    pub const fn alpine_chill_mult_bps(self) -> u16 {
        match self {
            Self::ClearSunlit => 9_500,
            Self::GoldenAfterglow => 9_000,
            Self::MountainMist => 11_000,
            Self::JiangnanRain => 11_800,
            Self::MonsoonSquall => 12_600,
            Self::AlpineSnow => 14_000,
        }
    }

    /// Maritime sailing tailwind bonus in basis points (`> 10_000` accelerates *Fuchuan* sea junks).
    pub const fn maritime_tailwind_bps(self) -> u16 {
        match self {
            Self::ClearSunlit | Self::GoldenAfterglow => 10_600,
            Self::MountainMist => 9_400,
            Self::JiangnanRain => 10_200,
            Self::AlpineSnow => 9_000,
            Self::MonsoonSquall => 12_500, // Famous Song SE/NE monsoon trade wind push!
        }
    }
}

/// Deterministic 60 Hz meteorological state integrated into `SimWorld`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeatherSeasonState {
    pub season: SongSeason,
    pub regime: WeatherRegime,
    /// Ambient temperature at player location in tenths of °C (includes `-6.5°C/km` lapse rate!).
    pub ambient_temp_c_tenths: i16,
    /// Smoothly interpolated precipitation intensity (`0..=10_000` bps).
    pub precip_bps: u16,
    /// Smoothly interpolated atmospheric mist density (`0..=10_000` bps).
    pub fog_density_bps: u16,
    /// Surface wetness (`0..=10_000` bps) driving wet stone specular sheen & slick mountain steps.
    pub wetness_bps: u16,
    /// Snow cover accumulation (`0..=10_000` bps) during alpine snow regimes.
    pub snow_cover_bps: u16,
    /// Signed prevailing wind vector (`-10_000..=+10_000` bps).
    pub wind_x_bps: i16,
    pub wind_z_bps: i16,
    /// Countdown ticks until next automatic deterministic weather transition.
    pub next_transition_ticks: u32,
    pub transitions_total: u32,
    /// True when player/showcase explicitly pinned a weather regime (`F7` preview).
    pub manual_override_ticks: u32,
}

impl Default for WeatherSeasonState {
    fn default() -> Self {
        Self::new()
    }
}

impl WeatherSeasonState {
    pub fn new() -> Self {
        Self {
            season: SongSeason::Spring,
            regime: WeatherRegime::ClearSunlit,
            ambient_temp_c_tenths: 165,
            precip_bps: 0,
            fog_density_bps: 1_000,
            wetness_bps: 0,
            snow_cover_bps: 0,
            wind_x_bps: 1_200,
            wind_z_bps: -600,
            next_transition_ticks: 2_400,
            transitions_total: 0,
            manual_override_ticks: 0,
        }
    }

    /// Manually switches to a target weather regime (used by `F7`, showcases & autonomous testing).
    pub fn set_regime(&mut self, regime: WeatherRegime, hold_ticks: u32) {
        self.regime = regime;
        self.manual_override_ticks = hold_ticks;
        self.transitions_total = self.transitions_total.saturating_add(1);
        // Snap initial intensity halfway immediately so showcase / preview transitions feel crisp
        self.precip_bps = regime.precip_bps();
        self.fog_density_bps = regime.fog_density_bps();
        if matches!(
            regime,
            WeatherRegime::JiangnanRain | WeatherRegime::MonsoonSquall
        ) {
            self.wetness_bps = self.wetness_bps.max(6_500);
        } else if regime == WeatherRegime::AlpineSnow {
            self.snow_cover_bps = self.snow_cover_bps.max(5_500);
        }
    }

    pub fn cycle_regime(&mut self) -> WeatherRegime {
        let next = WeatherRegime::from_u8((self.regime as u8).wrapping_add(1));
        self.set_regime(next, 3_600);
        next
    }

    /// Deterministic 60 Hz meteorological step coupled to `day_count`, `region`, `elevation_mm`, and `RngService`.
    pub fn step_tick(
        &mut self,
        day_count: u16,
        region: WorldRegionId,
        elevation_mm: i32,
        rng: &mut RngService,
    ) -> Option<(&'static str, [f32; 3])> {
        self.season = SongSeason::from_day(day_count);
        let mut announcement: Option<(&'static str, [f32; 3])> = None;

        if self.manual_override_ticks > 0 {
            self.manual_override_ticks -= 1;
        } else if self.next_transition_ticks > 0 {
            self.next_transition_ticks -= 1;
        } else {
            // Deterministic region- & season-weighted Markov weather roll via `RngStreamId::World`
            let roll = rng.stream(RngStreamId::World).range_i32(0, 99);
            let next_regime = match region {
                WorldRegionId::HuashanPrecipice
                | WorldRegionId::EmeiCloudSummit
                | WorldRegionId::WudangPeak => {
                    if self.season == SongSeason::Winter || elevation_mm >= 26_000 && roll < 28 {
                        WeatherRegime::AlpineSnow
                    } else if roll < 52 {
                        WeatherRegime::MountainMist
                    } else if roll < 72 {
                        WeatherRegime::GoldenAfterglow
                    } else {
                        WeatherRegime::ClearSunlit
                    }
                }
                WorldRegionId::QuanzhouPort => {
                    if roll < 32 {
                        WeatherRegime::MonsoonSquall
                    } else if roll < 54 {
                        WeatherRegime::GoldenAfterglow
                    } else if roll < 70 {
                        WeatherRegime::MountainMist
                    } else {
                        WeatherRegime::ClearSunlit
                    }
                }
                WorldRegionId::SuzhouPeachTerrace
                | WorldRegionId::SouthFishery
                | WorldRegionId::LinanWestLake
                | WorldRegionId::YangzhouCanal => {
                    if roll < 34 {
                        WeatherRegime::JiangnanRain
                    } else if roll < 55 {
                        WeatherRegime::MountainMist
                    } else if roll < 72 {
                        WeatherRegime::GoldenAfterglow
                    } else {
                        WeatherRegime::ClearSunlit
                    }
                }
                WorldRegionId::ChengduBrocade => {
                    if roll < 42 {
                        WeatherRegime::MountainMist
                    } else if roll < 64 {
                        WeatherRegime::JiangnanRain
                    } else if roll < 80 {
                        WeatherRegime::GoldenAfterglow
                    } else {
                        WeatherRegime::ClearSunlit
                    }
                }
                WorldRegionId::DunhuangMogao => {
                    if roll < 64 {
                        WeatherRegime::ClearSunlit
                    } else if roll < 92 {
                        WeatherRegime::GoldenAfterglow
                    } else {
                        WeatherRegime::MountainMist
                    }
                }
                WorldRegionId::YanyunPass => {
                    if self.season == SongSeason::Winter || roll < 32 {
                        WeatherRegime::AlpineSnow
                    } else if roll < 54 {
                        WeatherRegime::MountainMist
                    } else if roll < 74 {
                        WeatherRegime::GoldenAfterglow
                    } else {
                        WeatherRegime::ClearSunlit
                    }
                }
                WorldRegionId::LuoyangLongmen => {
                    if roll < 22 {
                        WeatherRegime::JiangnanRain
                    } else if roll < 48 {
                        WeatherRegime::GoldenAfterglow
                    } else {
                        WeatherRegime::ClearSunlit
                    }
                }
                WorldRegionId::GuangzhouFanfang => {
                    if roll < 24 {
                        WeatherRegime::MonsoonSquall
                    } else if roll < 44 {
                        WeatherRegime::JiangnanRain
                    } else if roll < 68 {
                        WeatherRegime::GoldenAfterglow
                    } else {
                        WeatherRegime::ClearSunlit
                    }
                }
                WorldRegionId::TaishanAscent | WorldRegionId::JianmenPass => {
                    if self.season == SongSeason::Winter || roll < 24 {
                        WeatherRegime::AlpineSnow
                    } else if roll < 54 {
                        WeatherRegime::MountainMist
                    } else if roll < 76 {
                        WeatherRegime::GoldenAfterglow
                    } else {
                        WeatherRegime::ClearSunlit
                    }
                }
                WorldRegionId::HengshanYuelu
                | WorldRegionId::BaidiThreeGorges
                | WorldRegionId::JingdezhenKiln
                | WorldRegionId::WuchangYellowCrane
                | WorldRegionId::LushanWhiteDeer
                | WorldRegionId::LuzhouTeaPost
                | WorldRegionId::ZigongSaltWell => {
                    if roll < 32 {
                        WeatherRegime::MountainMist
                    } else if roll < 54 {
                        WeatherRegime::JiangnanRain
                    } else if roll < 78 {
                        WeatherRegime::GoldenAfterglow
                    } else {
                        WeatherRegime::ClearSunlit
                    }
                }
                _ => {
                    if self.season == SongSeason::Winter && roll < 30 {
                        WeatherRegime::AlpineSnow
                    } else if roll < 22 {
                        WeatherRegime::JiangnanRain
                    } else if roll < 42 {
                        WeatherRegime::GoldenAfterglow
                    } else {
                        WeatherRegime::ClearSunlit
                    }
                }
            };
            self.next_transition_ticks =
                rng.stream(RngStreamId::World).range_i32(2_000, 3_800) as u32;
            if next_regime != self.regime {
                self.regime = next_regime;
                self.transitions_total = self.transitions_total.saturating_add(1);
                announcement = Some(match next_regime {
                    WeatherRegime::JiangnanRain => (
                        "【天时变幻】江南烟雨细密飘洒，青石微润，山阶渐滑。",
                        [0.56, 0.78, 0.96],
                    ),
                    WeatherRegime::AlpineSnow => (
                        "【天时变幻】高岭朔风卷雪，寒气渐盛，宜备热食驱寒。",
                        [0.86, 0.94, 1.00],
                    ),
                    WeatherRegime::MonsoonSquall => (
                        "【天时变幻】南海季风骤起，刺桐港福船乘风破浪！",
                        [0.44, 0.82, 0.92],
                    ),
                    WeatherRegime::MountainMist => {
                        ("【天时变幻】山岚雾起，云海漫卷千峰。", [0.78, 0.86, 0.94])
                    }
                    WeatherRegime::GoldenAfterglow => (
                        "【天时变幻】雨霁云开，万道金色晚霞铺洒大宋山河！",
                        [0.98, 0.78, 0.42],
                    ),
                    WeatherRegime::ClearSunlit => (
                        "【天时变幻】天清日朗，山川万里一览无余。",
                        [0.94, 0.90, 0.74],
                    ),
                });
            }
        }

        // Smooth fixed-point convergence toward target regime parameters
        let target_p = self.regime.precip_bps();
        self.precip_bps = approach_u16(self.precip_bps, target_p, 85);
        let target_f = self.regime.fog_density_bps();
        self.fog_density_bps = approach_u16(self.fog_density_bps, target_f, 65);

        // Wetness & snow cover accumulation/evaporation
        match self.regime {
            WeatherRegime::JiangnanRain | WeatherRegime::MonsoonSquall => {
                self.wetness_bps = self.wetness_bps.saturating_add(36).min(10_000);
                self.snow_cover_bps = self.snow_cover_bps.saturating_sub(28);
            }
            WeatherRegime::AlpineSnow => {
                self.snow_cover_bps = self.snow_cover_bps.saturating_add(28).min(10_000);
                self.wetness_bps = self.wetness_bps.saturating_sub(10);
            }
            _ => {
                self.wetness_bps = self.wetness_bps.saturating_sub(18);
                self.snow_cover_bps = self.snow_cover_bps.saturating_sub(14);
            }
        }

        // Prevailing seasonal + monsoon wind vector
        let (twx, twz): (i16, i16) = match self.regime {
            WeatherRegime::MonsoonSquall => (-6_800, -4_200), // Strong SE sea monsoon driving into Quanzhou harbor
            WeatherRegime::AlpineSnow => (4_600, 2_800),      // Biting NW winter gale
            WeatherRegime::JiangnanRain => (-2_400, 1_600),
            WeatherRegime::MountainMist => (1_100, -900),
            _ => (1_400, -700),
        };
        self.wind_x_bps = approach_i16(self.wind_x_bps, twx, 90);
        self.wind_z_bps = approach_i16(self.wind_z_bps, twz, 90);

        // Compute realistic ambient temperature (season base + region climate + altitude lapse + weather delta)
        let reg_offset: i16 = match region {
            WorldRegionId::QuanzhouPort => 55, // Subtropical Fujian maritime warmth (+5.5°C)
            WorldRegionId::GuangzhouFanfang => 65, // Subtropical Lingnan Pearl River warmth (+6.5°C)
            WorldRegionId::SuzhouPeachTerrace
            | WorldRegionId::SouthFishery
            | WorldRegionId::LinanWestLake => 20, // Humid Jiangnan West Lake warmth (+2.0°C)
            WorldRegionId::YangzhouCanal => 15,    // Humid Grand Canal Huainan breeze (+1.5°C)
            WorldRegionId::ChengduBrocade => 15,   // Sheltered misty Sichuan Basin (+1.5°C)
            WorldRegionId::DunhuangMogao => 25,    // Arid Hexi Oasis sunlit desert (+2.5°C)
            WorldRegionId::LuoyangLongmen => 5,    // Mild Central Plains Yi River valley (+0.5°C)
            WorldRegionId::YanyunPass => -55,      // Crisp Northern Song steppe frontier (-5.5°C)
            WorldRegionId::TaishanAscent => -45,   // Sacred Mount Tai alpine summit (-4.5°C)
            WorldRegionId::HengshanYuelu => 10,    // Misty Mount Heng & Yuelu Academy (+1.0°C)
            WorldRegionId::JianmenPass => -25,     // Crisp Qin-Shu mountain fortress pass (-2.5°C)
            WorldRegionId::BaidiThreeGorges => 20, // Yangtze Qutang Gorge canyon mist (+2.0°C)
            WorldRegionId::JingdezhenKiln => 15,   // Warm Jiangnan Chang River kiln basin (+1.5°C)
            WorldRegionId::WuchangYellowCrane => 22, // Humid Yangtze-Han confluence bluff (+2.2°C)
            WorldRegionId::LushanWhiteDeer => -15, // Cool Lushan mountain academy breeze (-1.5°C)
            WorldRegionId::BianheCanalLock => 5,   // Mild Bianhe Central Plains canal (+0.5°C)
            WorldRegionId::CangzhouSaltGranary => -10, // Crisp Bohai coastal salt breeze (-1.0°C)
            WorldRegionId::LuzhouTeaPost => 12,    // Gentle Huainan tea-hills warmth (+1.2°C)
            WorldRegionId::ZigongSaltWell => 18, // Warm misty southern Sichuan salt valley (+1.8°C)
            WorldRegionId::QilianWilds => -45,
            WorldRegionId::HuashanPrecipice
            | WorldRegionId::EmeiCloudSummit
            | WorldRegionId::SongshanShaolin => -30,
            _ => 0,
        };
        let weather_offset: i16 = match self.regime {
            WeatherRegime::AlpineSnow => -65,
            WeatherRegime::MonsoonSquall => -25,
            WeatherRegime::JiangnanRain => -20,
            WeatherRegime::MountainMist => -15,
            WeatherRegime::GoldenAfterglow => 5,
            WeatherRegime::ClearSunlit => 10,
        };
        // Exaggerated sacred-mountain altitude lapse (`-2.5°C` per 10 m vertical ascent in playable scale)
        let elev_drop = ((elevation_mm.max(0) / 400).min(120)) as i16;
        self.ambient_temp_c_tenths =
            (self.season.base_temp_c_tenths() + reg_offset + weather_offset - elev_drop)
                .clamp(-220, 420);

        announcement
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.season as u8);
        h.u8(self.regime as u8);
        h.i32(i32::from(self.ambient_temp_c_tenths));
        h.u32(u32::from(self.precip_bps));
        h.u32(u32::from(self.fog_density_bps));
        h.u32(u32::from(self.wetness_bps));
        h.u32(u32::from(self.snow_cover_bps));
        h.i32(i32::from(self.wind_x_bps));
        h.i32(i32::from(self.wind_z_bps));
        h.u32(self.transitions_total);
    }
}

#[inline]
fn approach_u16(cur: u16, target: u16, step: u16) -> u16 {
    if cur < target {
        cur.saturating_add(step).min(target)
    } else {
        cur.saturating_sub(step).max(target)
    }
}

#[inline]
fn approach_i16(cur: i16, target: i16, step: i16) -> i16 {
    if cur < target {
        cur.saturating_add(step).min(target)
    } else {
        cur.saturating_sub(step).max(target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m56_weather_seasons_and_maritime_coupling_are_deterministic() {
        let run = || {
            let mut rng = RngService::new(5600);
            let mut ws = WeatherSeasonState::new();
            ws.next_transition_ticks = 40;
            for tick in 0..360u32 {
                let day = 1 + (tick / 90) as u16 * 7; // sweeps all 4 seasons
                let reg = if tick < 180 {
                    WorldRegionId::QuanzhouPort
                } else {
                    WorldRegionId::HuashanPrecipice
                };
                let elev = if tick < 180 { 0 } else { 32_000 };
                let _ = ws.step_tick(day, reg, elev, &mut rng);
                assert!(ws.precip_bps <= 10_000);
                assert!(ws.fog_density_bps <= 10_000);
                assert!(ws.wetness_bps <= 10_000);
                assert!(ws.snow_cover_bps <= 10_000);
            }
            // Test manual snow override + alpine lapse drop
            ws.set_regime(WeatherRegime::AlpineSnow, 600);
            let _ = ws.step_tick(22, WorldRegionId::EmeiCloudSummit, 36_000, &mut rng);
            assert!(
                ws.ambient_temp_c_tenths < 0,
                "Winter snow atop 36 m Emei summit must be sub-zero, got {}",
                ws.ambient_temp_c_tenths
            );
            assert!(ws.regime.alpine_chill_mult_bps() > 10_000);
            assert!(WeatherRegime::MonsoonSquall.maritime_tailwind_bps() > 10_000);
            let mut h = jianghu_core::StateHash::builder();
            ws.hash_into(&mut h);
            h.finish()
        };
        assert_eq!(
            run(),
            run(),
            "WeatherSeasonState must be bit-exact deterministic"
        );
    }
}
