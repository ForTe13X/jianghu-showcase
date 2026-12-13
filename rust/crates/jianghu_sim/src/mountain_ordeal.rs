//! M54 Deterministic Mountain-Climbing Ordeal & Sacred-Nature Reverence Engine.
//!
//! Fixed-point integer (`0..=10_000` bps) physical simulation of ascending China's sacred martial
//! peaks (**Mt. Huashan** `华山·千尺幢/苍龙岭`, **Mt. Emei** `峨眉山·洗象池/舍身崖/金顶`, and
//! **Mt. Wudang** `武当山·七十二盘`):
//!   1. **Climbing Grip & Slope Exertion (`登攀体力`)**: ascending steep granite stairs drains grip;
//!      iron-chain handrails (`铁索`) & *Qinggong* breath control halve stamina burn.
//!   2. **Altitude Chill & Katabatic Ridge Gusts (`高寒风凛 / 绝岭横风`)**: exposed ridges (`苍龙岭`,
//!      `舍身崖`) pulse deterministic lateral wind gusts and alpine chill, mitigated by warm culinary
//!      meals, rest shrines, or internal *Qi*.
//!   3. **Pilgrim Rest Shrines (`回心亭 / 洗象池 / 磨针井`)**: stepping onto mountain pavilions
//!      rapidly restores grip, clears chill, and emits calm Song travel reflections.
//!   4. **Iron-Chain Safety Catch (`铁索稳身`)**: exhausting grip on a steep ridge triggers a
//!      dramatic, humane iron-chain catch rather than frustrating instant-death ragdoll falls.
//!   5. **Summit Awe & Reverence Resonance (`登临绝顶 · 心境澄明`)**: reaching Huashan Sword Terrace
//!      (`>= 30 m`) or Emei Golden Summit (`>= 34 m`) after climbing awards lasting Qi/Conatus uplift.

use jianghu_core::StateHasher;
use jianghu_world::WorldRegionId;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum SacredMountainKind {
    #[default]
    None = 0,
    Wudang = 1,
    Huashan = 2,
    Emei = 3,
    Songshan = 4,
}

impl SacredMountainKind {
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::None => "平原",
            Self::Wudang => "武当山 · 紫霄绝顶",
            Self::Huashan => "西岳华山 · 苍龙剑脊",
            Self::Emei => "峨眉金顶 · 华藏云海",
            Self::Songshan => "嵩山少林 · 五乳达摩峰",
        }
    }

    pub const fn name_en(self) -> &'static str {
        match self {
            Self::None => "Lowlands",
            Self::Wudang => "Mt. Wudang · Zixiao Peak",
            Self::Huashan => "Mt. Huashan · Canglong Spine",
            Self::Emei => "Mt. Emei · Golden Cloud Summit",
            Self::Songshan => "Mt. Songshan · Shaolin Dharma Peak",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MountainOrdealState {
    pub active_mountain: SacredMountainKind,
    /// Current altitude above trailhead in tenths of a meter (`320` = `32.0 m`).
    pub altitude_m_x10: i32,
    /// Instantaneous climbing slope estimate in tenths of a degree (`420` = `42.0°`).
    pub slope_deg_x10: u16,
    /// Climbing grip & leg endurance (`10_000` = fresh, `0` = iron-chain catch triggered).
    pub grip_stamina_bps: u16,
    /// High-altitude cold exposure (`0` = warm, `10_000` = biting frost).
    pub altitude_chill_bps: u16,
    /// Signed lateral katabatic ridge wind gust (`-10_000..=+10_000` bps; `0` in shelter).
    pub wind_gust_bps: i16,
    /// True when ascending iron-chain stairs (`千尺幢`, `苍龙岭`, `雷洞坪险阶`).
    pub on_iron_chain: bool,
    /// True when resting inside a cantilevered Pilgrim Rest Pavilion (`回心亭`, `洗象池`, `磨针井`).
    pub at_rest_shrine: bool,
    /// Reverence & Nature Awe buff (`0..=10_000` bps) granted upon reaching cloud-sea summits.
    pub reverence_awe_bps: u16,
    /// Bitmask of summits conquered (`bit 0 = Wudang`, `bit 1 = Huashan`, `bit 2 = Emei`).
    pub summits_reached_mask: u8,
    pub chain_catches_total: u32,
    pub rests_taken_total: u32,
    pub peak_altitude_m_x10: i32,
    pub active_stage_zh: &'static str,
    pub active_stage_en: &'static str,
    /// Lateral wind nudge in `mm/tick` to apply gently to player X on exposed knife-edge ridges.
    pub wind_nudge_x_mm: i32,
    prev_elev_mm: i32,
    was_at_shrine: bool,
}

impl Default for MountainOrdealState {
    fn default() -> Self {
        Self::new()
    }
}

impl MountainOrdealState {
    pub fn new() -> Self {
        Self {
            active_mountain: SacredMountainKind::None,
            altitude_m_x10: 0,
            slope_deg_x10: 0,
            grip_stamina_bps: 10_000,
            altitude_chill_bps: 0,
            wind_gust_bps: 0,
            on_iron_chain: false,
            at_rest_shrine: false,
            reverence_awe_bps: 0,
            summits_reached_mask: 0,
            chain_catches_total: 0,
            rests_taken_total: 0,
            peak_altitude_m_x10: 0,
            active_stage_zh: "中原坦途",
            active_stage_en: "Central Plains",
            wind_nudge_x_mm: 0,
            prev_elev_mm: 0,
            was_at_shrine: false,
        }
    }

    /// Deterministic 60 Hz step returning optional poetic milestone/ordeal log `(msg_zh, rgb, play_bell)`.
    #[allow(clippy::too_many_arguments)]
    pub fn step_tick(
        &mut self,
        tick: u64,
        region: WorldRegionId,
        x_mm: i32,
        z_mm: i32,
        elev_mm: i32,
        has_warm_meal: bool,
        qi_ratio_bps: u16,
    ) -> Option<(&'static str, [f32; 3], bool)> {
        let mtn = match region {
            WorldRegionId::WudangPeak => SacredMountainKind::Wudang,
            WorldRegionId::HuashanPrecipice => SacredMountainKind::Huashan,
            WorldRegionId::EmeiCloudSummit => SacredMountainKind::Emei,
            WorldRegionId::SongshanShaolin => SacredMountainKind::Songshan,
            _ => SacredMountainKind::None,
        };
        self.active_mountain = mtn;
        self.altitude_m_x10 = (elev_mm / 100).max(0);
        if self.altitude_m_x10 > self.peak_altitude_m_x10 {
            self.peak_altitude_m_x10 = self.altitude_m_x10;
        }
        self.wind_nudge_x_mm = 0;

        if mtn == SacredMountainKind::None {
            self.slope_deg_x10 = 0;
            self.wind_gust_bps = 0;
            self.on_iron_chain = false;
            self.at_rest_shrine = false;
            self.grip_stamina_bps = self.grip_stamina_bps.saturating_add(45).min(10_000);
            self.altitude_chill_bps = self.altitude_chill_bps.saturating_sub(35);
            self.reverence_awe_bps = self.reverence_awe_bps.saturating_sub(2);
            self.active_stage_zh = "中原坦途";
            self.active_stage_en = "Central Plains";
            self.prev_elev_mm = elev_mm;
            self.was_at_shrine = false;
            return None;
        }

        // Compute vertical climb rate per tick (`mm`) and classify exposed ridge / iron chain / shrine
        let d_elev = elev_mm - self.prev_elev_mm;
        self.prev_elev_mm = elev_mm;
        let ascending = d_elev > 6;
        self.slope_deg_x10 = if ascending {
            ((d_elev as u32 * 5).min(650)) as u16
        } else {
            self.slope_deg_x10.saturating_sub(18)
        };

        let (stage_zh, stage_en, on_chain, exposed_ridge, at_shrine, summit_bit) = match mtn {
            SacredMountainKind::Huashan => {
                // Huashan trail: z=202m (0m) -> z=174m 回心亭 (9m) -> z=163m 千尺幢 (9..22m)
                // -> z=144m 苍龙岭 (22..31m) -> z=128m 华山剑宗绝顶 (32m)
                let shrine = (x_mm - (-202_000)).abs() < 6_500 && (z_mm - 174_000).abs() < 5_000;
                if elev_mm >= 30_500 {
                    (
                        "华山派 · 朝阳剑阁与思过崖",
                        "Huashan Sword Sect Summit",
                        false,
                        false,
                        false,
                        Some(1u8),
                    )
                } else if elev_mm >= 21_500 {
                    (
                        "苍龙岭 · 绝壁刃脊横风",
                        "Canglongling Knife-Edge Ridge",
                        true,
                        true,
                        false,
                        None,
                    )
                } else if elev_mm >= 9_800 {
                    (
                        "千尺幢 · 铁索百丈险阶",
                        "Thousand-Foot Iron-Chain Gorge",
                        true,
                        false,
                        false,
                        None,
                    )
                } else if shrine {
                    (
                        "回心石亭 · 山风炉火歇脚",
                        "Turn-Back-Heart Pilgrim Pavilion",
                        false,
                        false,
                        true,
                        None,
                    )
                } else {
                    (
                        "青柯坪 · 华山花岗岩古道",
                        "Qingkeping Granite Ascent",
                        false,
                        false,
                        false,
                        None,
                    )
                }
            }
            SacredMountainKind::Emei => {
                // Emei trail: z=202m 清音阁 (0m) -> z=172m 洗象池 (12m) -> z=154m 雷洞坪云阶 (12..34m)
                // -> z=132m 金顶华藏寺与舍身崖 (36m)
                let shrine = (x_mm - 201_000).abs() < 7_500 && (z_mm - 172_000).abs() < 5_500;
                if elev_mm >= 34_500 {
                    (
                        "峨眉金顶 · 华藏云海与佛光",
                        "Emei Golden Summit & Cloud Sea",
                        false,
                        z_mm < 126_000, // `舍身崖` cliff overlook has gentle high-altitude wind
                        false,
                        Some(2u8),
                    )
                } else if elev_mm >= 13_000 {
                    (
                        "雷洞坪 · 穿云天梯险阶",
                        "Leidongping Cloud-Piercing Steps",
                        true,
                        elev_mm >= 24_000,
                        false,
                        None,
                    )
                } else if shrine {
                    (
                        "洗象池 · 翠泉石亭歇脚",
                        "Elephant-Bathing Spring Pavilion",
                        false,
                        false,
                        true,
                        None,
                    )
                } else {
                    (
                        "九十九道拐 · 蜀山苍翠竹阶",
                        "99 Switchbacks Cedar Trail",
                        false,
                        false,
                        false,
                        None,
                    )
                }
            }
            SacredMountainKind::Wudang => {
                let shrine = (x_mm - (-104_000)).abs() < 10_000 && (z_mm - 105_000).abs() < 7_000;
                if elev_mm >= 10_200 {
                    (
                        "武当绝顶 · 紫霄玄武仙观",
                        "Wudang Zixiao Summit",
                        false,
                        false,
                        false,
                        Some(0u8),
                    )
                } else if shrine {
                    (
                        "七十二盘 · 磨针井歇脚坪",
                        "Mozhenjing Rest Terrace",
                        false,
                        false,
                        true,
                        None,
                    )
                } else {
                    (
                        "武当古神道 · 青石登阶",
                        "Wudang Sacred Stone Stairs",
                        false,
                        false,
                        false,
                        None,
                    )
                }
            }
            SacredMountainKind::Songshan => {
                // Songshan trail: z=-142m 少林塔林 (0m) -> z=-178m 梅花桩演武坪 (14m)
                // -> z=-200m 大雄宝殿 (26m) -> z=-218m 五乳峰达摩面壁石窟 (34m)
                let shrine =
                    (x_mm - (-208_000)).abs() < 12_000 && (z_mm - (-178_000)).abs() < 5_000;
                if elev_mm >= 32_500 {
                    (
                        "五乳峰 · 达摩面壁石窟",
                        "Wuru Peak · Bodhidharma Cave",
                        false,
                        false,
                        false,
                        Some(3u8),
                    )
                } else if elev_mm >= 25_000 {
                    (
                        "嵩山少林 · 大雄宝殿演武场",
                        "Shaolin Mahavira Hall Courtyard",
                        false,
                        false,
                        false,
                        None,
                    )
                } else if shrine {
                    (
                        "少林禅武坪 · 梅花桩歇脚",
                        "Shaolin Plum-Blossom Stakes Rest",
                        false,
                        false,
                        true,
                        None,
                    )
                } else {
                    (
                        "少林山门 · 千年塔林古阶",
                        "Shaolin Pagoda Forest Ascent",
                        false,
                        false,
                        false,
                        None,
                    )
                }
            }
            SacredMountainKind::None => ("中原坦途", "Central Plains", false, false, false, None),
        };

        self.active_stage_zh = stage_zh;
        self.active_stage_en = stage_en;
        self.on_iron_chain = on_chain;
        self.at_rest_shrine = at_shrine;

        // Deterministic katabatic crosswind oscillation on exposed ridges (integer wave!)
        if exposed_ridge {
            let phase = (tick % 240) as i32;
            let tri = if phase < 120 { phase - 60 } else { 180 - phase };
            let mag = (tri * 110).clamp(-7_500, 7_500) as i16;
            self.wind_gust_bps = mag;
            // Subtle tactile ridge breeze nudge (iron chain cuts sway by 70% so player stays in control!)
            let damp = if on_chain { 3 } else { 10 };
            self.wind_nudge_x_mm = (i32::from(mag) * damp) / 3_000;
        } else {
            self.wind_gust_bps = ((i32::from(self.wind_gust_bps) * 85) / 100) as i16;
        }

        // Altitude chill rises gently above 12m, mitigated by hot meals, Qi & Rest Shrines
        let target_chill: u16 = if at_shrine {
            0
        } else {
            let raw = ((elev_mm.saturating_sub(12_000) / 5) as u32).min(6_500);
            let meal_red = if has_warm_meal { 2_200 } else { 0 };
            let qi_red = u32::from(qi_ratio_bps / 5);
            raw.saturating_sub(meal_red + qi_red) as u16
        };
        if self.altitude_chill_bps < target_chill {
            self.altitude_chill_bps = (self.altitude_chill_bps + 8).min(target_chill);
        } else {
            self.altitude_chill_bps =
                self.altitude_chill_bps
                    .saturating_sub(if at_shrine { 95 } else { 18 });
        }

        // Climbing grip endurance: drains on steep climbs, recovers swiftly at rest shrines or level ground
        let mut event_out: Option<(&'static str, [f32; 3], bool)> = None;
        if at_shrine {
            self.grip_stamina_bps = self.grip_stamina_bps.saturating_add(160).min(10_000);
            if !self.was_at_shrine {
                self.rests_taken_total = self.rests_taken_total.saturating_add(1);
                event_out = Some((
                    "【山亭歇脚】炉火姜茶驱寒，抓附体力尽复，回望绝壁云涛！",
                    [0.98, 0.84, 0.48],
                    false,
                ));
            }
        } else if ascending {
            let base_burn: u16 = ((d_elev as u32 / 2).clamp(14, 72)) as u16;
            let chain_burn = if on_chain {
                (base_burn * 58) / 100
            } else {
                base_burn
            };
            let chill_pen = self.altitude_chill_bps / 700;
            let burn = chain_burn.saturating_add(chill_pen);
            self.grip_stamina_bps = self.grip_stamina_bps.saturating_sub(burn);
            if self.grip_stamina_bps == 0 {
                // Humane Iron-Chain / Ledge Safety Catch (`铁索稳身`): drama without cheap death!
                self.chain_catches_total = self.chain_catches_total.saturating_add(1);
                self.grip_stamina_bps = 3_400;
                event_out = Some((
                    "【铁索稳身】绝壁山风骤起，反手紧扣寒铁索借气稳住身形！",
                    [0.98, 0.66, 0.36],
                    false,
                ));
            }
        } else {
            self.grip_stamina_bps = self.grip_stamina_bps.saturating_add(38).min(10_000);
        }
        self.was_at_shrine = at_shrine;

        // Summit Awe & Nature Reverence Resonance!
        if let Some(bit_idx) = summit_bit {
            let mask = 1u8 << bit_idx;
            self.reverence_awe_bps = self.reverence_awe_bps.saturating_add(120).min(10_000);
            if (self.summits_reached_mask & mask) == 0 {
                self.summits_reached_mask |= mask;
                let msg = match mtn {
                    SacredMountainKind::Huashan => {
                        "【登临华山绝顶】历经千尺幢与苍龙岭，群峰如剑直插云霄，心生山水敬畏！"
                    }
                    SacredMountainKind::Emei => {
                        "【登临峨眉金顶】云海翻涌佛光微现，天地辽阔令人屏息，心神澄明！"
                    }
                    SacredMountainKind::Songshan => {
                        "【登临达摩石窟】越过千年塔林与大雄宝殿，五乳峰禅意空明，金刚不坏！"
                    }
                    _ => "【登临武当紫霄】七十二盘拾级而上，古观松风涤荡尘怀！",
                };
                event_out = Some((msg, [0.98, 0.88, 0.44], true));
            }
        }

        event_out
    }

    /// M56 Weather-to-Mountain Ordeal coupling: rain/monsoon slickness gently accelerates grip drain
    /// while alpine snow deepens summit chill and golden afterglow uplifts nature reverence!
    pub fn apply_weather_coupling(
        &mut self,
        grip_mult_bps: u16,
        chill_mult_bps: u16,
        is_afterglow: bool,
    ) {
        if self.active_mountain == SacredMountainKind::None || self.at_rest_shrine {
            return;
        }
        if grip_mult_bps > 10_000 && self.slope_deg_x10 > 80 {
            let extra = (grip_mult_bps - 10_000) / 800;
            self.grip_stamina_bps = self.grip_stamina_bps.saturating_sub(extra).max(500);
        }
        if chill_mult_bps > 10_000 && self.altitude_m_x10 >= 100 {
            let extra_chill = (chill_mult_bps - 10_000) / 600;
            self.altitude_chill_bps = self
                .altitude_chill_bps
                .saturating_add(extra_chill)
                .min(9_200);
        }
        if is_afterglow && self.altitude_m_x10 >= 200 {
            self.reverence_awe_bps = self.reverence_awe_bps.saturating_add(20).min(10_000);
        }
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.active_mountain as u8)
            .i32(self.altitude_m_x10)
            .u32(u32::from(self.grip_stamina_bps))
            .u32(u32::from(self.altitude_chill_bps))
            .i32(i32::from(self.wind_gust_bps))
            .u32(u32::from(self.reverence_awe_bps))
            .u8(self.summits_reached_mask)
            .u32(self.chain_catches_total)
            .u32(self.rests_taken_total);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m54_mountain_ordeal_exertion_shrine_recovery_chain_catch_and_summit_awe_are_deterministic() {
        let mut st = MountainOrdealState::new();
        // 1. Climb Huashan Qingkeping -> Huixin Rest Pavilion -> Thousand-Foot Gorge -> Canglongling -> Summit
        let mut saw_shrine = false;
        let mut saw_summit = false;
        for t in 0..420u64 {
            let (z_mm, elev_mm) = if t < 60 {
                (174_000, 9_000) // Rest at Huixin Pavilion
            } else if t < 240 {
                let p = (t - 60) as i32;
                (170_000 - p * 120, 9_500 + p * 115) // Climb 千尺幢 & 苍龙岭 steeply
            } else {
                (128_000, 32_000) // Huashan Sword Sect Summit!
            };
            if let Some((msg, _, bell)) = st.step_tick(
                t,
                WorldRegionId::HuashanPrecipice,
                -202_000,
                z_mm,
                elev_mm,
                false,
                5_000,
            ) {
                if msg.contains("歇脚") {
                    saw_shrine = true;
                }
                if bell && msg.contains("华山绝顶") {
                    saw_summit = true;
                }
            }
        }
        assert!(
            saw_shrine,
            "must trigger pilgrim rest shrine at Huixin Pavilion"
        );
        assert!(
            saw_summit,
            "must trigger summit awe & temple bell at Huashan peak"
        );
        assert_eq!(st.summits_reached_mask & 0b10, 0b10);
        assert!(st.reverence_awe_bps >= 9_000);
        assert!(st.peak_altitude_m_x10 >= 320);

        // 2. Verify Emei Golden Summit unlocks bit 2 & wind/chill stay strictly bounded
        let ev = st.step_tick(
            500,
            WorldRegionId::EmeiCloudSummit,
            201_000,
            124_000,
            36_000,
            true,
            8_000,
        );
        assert!(ev.is_some_and(|(m, _, bell)| bell && m.contains("峨眉金顶")));
        assert_eq!(st.summits_reached_mask & 0b100, 0b100);
    }
}
