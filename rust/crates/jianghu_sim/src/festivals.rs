//! M60 Deterministic Northern Song Four-Season Living Festival Engine (`大宋四时节庆`).
//!
//! Couples directly to `weather.rs::SongSeason` to bring historic Northern Song seasonal civic life
//! across Qinghe, Bianjing, Suzhou, Quanzhou, and Songshan:
//!   - **Spring (`春霁`)** → `清明踏青 · 曲水流觞` (blossom outings, tea poetry & `+12%` vitality serenity)
//!   - **Summer (`夏霖`)** → `端阳竞渡 · 艾香龙舟` (canal dragon-boat regattas & zongzi demand)
//!   - **Autumn (`秋爽`)** → `中秋拜月 · 桂酒赏灯` (moon-viewing lantern plazas & `+18%` Qi calm)
//!   - **Winter (`冬雪`)** → `元宵鳌山 · 千灯夜游` (Bianjing/Qinghe *Aoshan* sky-lantern ocean, 48 3D floating lanterns!)

use jianghu_core::{StateHash, StateHasher};

use crate::weather::SongSeason;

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SongFestivalState {
    pub active: SongFestivalId,
    pub lantern_count: u8,
    pub cultural_uplift_bps: u16,
    pub celebrated_mask: u8,
    pub transitions_total: u32,
    pub manual_override_ticks: u32,
}

impl Default for SongFestivalState {
    fn default() -> Self {
        Self::new()
    }
}

impl SongFestivalState {
    pub const fn new() -> Self {
        let f = SongFestivalId::QingmingOuting;
        Self {
            active: f,
            lantern_count: f.sky_lantern_count(),
            cultural_uplift_bps: f.cultural_uplift_bps(),
            celebrated_mask: 1u8 << (f as u8),
            transitions_total: 0,
            manual_override_ticks: 0,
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

    /// Synchronize festival organically with `SongSeason` unless manually held for preview/showcase.
    pub fn step_tick(&mut self, season: SongSeason) -> Option<(String, [f32; 3])> {
        if self.manual_override_ticks > 0 {
            self.manual_override_ticks -= 1;
            return None;
        }
        let target = SongFestivalId::from_season(season);
        if target != self.active {
            Some(self.set_festival(target, 0))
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
}
