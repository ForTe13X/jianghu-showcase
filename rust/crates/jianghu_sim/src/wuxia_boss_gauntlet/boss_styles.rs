//! Wave-22 (`M130`, Track `W22-3`): `Dugu Jiujian` (`独孤九剑`), `Jiansheng` (`剑庐剑圣`) &
//! 12-Style Northern Song Wuxia Boss Martial Pantheon (`十二绝学宗师谱`).
//!
//! Pure fixed-point integer/bps simulation state — ZERO `.sqrt()`, ZERO `HashMap`/`HashSet`,
//! ZERO `AgentStore` bloat (`0` bytes on 100k SoA), bit-exact deterministic `StateHash`.
//!
//! Exposes client-ready read-only descriptors (`BossStyleProfile`, `BossSignatureVfxKind`,
//! `FormaSwatchPalette`, `BossPhaseDomainState`, `MandalaStage`, `NineBreakKind`,
//! `MandalaRingSpec`) shared across `WuxiaLegendBossId`, `MountainBossKind`, `TombBossKind`,
//! and outer frontier bosses (`R22–R31`) so ZERO boss fights share generic boilerplate.

use jianghu_core::{RngService, RngStreamId, StateHash, StateHasher, atan2_u16, cos_bps, sin_bps};
use jianghu_world::{TombBossKind, WorldRegionId};

use crate::combat_style::WeaponFamily;
use crate::sim::BossTelegraphShape;

use super::{
    BossChoreoBeat, BossChoreographySnapshot, BossChoreographyState, BossSkillMoveId, PerilousKind,
    isqrt_dist_mm,
};

/// Total distinct boss martial styles in the Wave-22 Pantheon (`>= 10` required).
pub const BOSS_STYLE_COUNT: usize = 12;

/// Total sculpted Jian blades in `Jiansheng`'s Phase-3 `剑二十三 / 万剑归宗` Bagua Lotus Mandala
/// (`16` Inner + `20` Middle counter-spin + `28` Outer sunburst = `64`, matching `dugu_gen7.rs`).
pub const JIANSHENG_MANDALA_SWORD_TOTAL: u8 = 64;
/// Inner ring count of the 3-tier Bagua Lotus Mandala (`r_x=1.15 m, r_y=0.82 m`).
pub const JIANSHENG_TIER1_INNER_SWORDS: u8 = 16;
/// Middle counter-rotating ring count (`r_x=1.88 m, r_y=1.08 m`).
pub const JIANSHENG_TIER2_MIDDLE_SWORDS: u8 = 20;
/// Outer sovereign sunburst ring count (`r_x=2.68 m, r_y=1.30 m`).
pub const JIANSHENG_TIER3_OUTER_SWORDS: u8 = 28;
/// Iconic `296°` horseshoe-wheel halo arc (`-58°..+238°`) framing duelists without ground clipping.
pub const JIANSHENG_ARC_SPAN_DEG: u16 = 296;
/// Minimum world-space height of any mandala sword (`1.24 m`) keeping blades above waist height.
pub const JIANSHENG_MIN_BLADE_Y_MM: i32 = 1_240;
/// Minimum world-space clearance from the camera eye (`2.80 m`) preventing near-camera occlusion.
pub const JIANSHENG_CAMERA_CLEARANCE_MM: i32 = 2_800;

/// Normal 1.00× time flow in basis points (`10_000` = `1.00x`).
pub const NORMAL_TIME_DILATION_BPS: u16 = 10_000;
/// `识破 · 凌波残影` perfect-dodge temporal focus dilation (`0.35x` punish window).
pub const LINGBO_FOCUS_DILATION_BPS: u16 = 3_500;
/// `三境 · 剑二十三 · 凝时剑域` time-freeze sword domain dilation (`0.10x` near-freeze).
pub const SWORD_DOMAIN_FREEZE_DILATION_BPS: u16 = 1_000;

/// Twelve distinct boss martial styles spanning all 7 `WeaponFamily` classes, unique visual
/// weapon silhouettes, movement tempos, phase mechanics, and FORMA 3-swatch VFX palettes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum BossMartialStyleId {
    /// 1. `独孤九剑` — Lone Nine-Swords Grandmaster (9-Break tactical counter + `剑意` cancel-chain).
    #[default]
    DuguJiujian = 0,
    /// 2. `剑庐剑圣` — 3-Phase Apex Sword Saint (`情意七剑 -> 破剑试锋 -> 剑二十三 · 64剑万剑归宗`).
    Jiansheng = 1,
    /// 3. `霸王狂刀` — Heavy Dadao earth-splitting cleaves, flaming ember fissures & hyper-armor.
    BawangKuangdao = 2,
    /// 4. `百鸟朝凤枪` — Dragon-Phoenix Qiang multi-thrust afterimage cone & spiral drill lunge.
    BainiaoChaofengQiang = 3,
    /// 5. `寒霜折扇` — Iron War-Fan malachite-frost gale arcs, whirlwind knockback & ice needles.
    HanshuangTieshan = 4,
    /// 6. `影魅双匕` — Twin Daggers shadow-ink blink flank, Cross-X bleed slash & mirage decoy.
    YingmeiShuangbi = 5,
    /// 7. `降魔伏虎棍` — Heavy Iron Staff burnished-bronze whirlwind vortex, slam & golden bell dome.
    XiangmoTiegon = 6,
    /// 8. `雷霆重锤` — Heavy War-Hammers storm-amber lightning impact craters & seismic rings.
    LeitingChui = 7,
    /// 9. `降龙太极掌` — Unarmed Grandmaster Palm spiral golden-qi dragon wave & Yin-Yang repulse.
    XianglongTaijiZhang = 8,
    /// 10. `落日穿云箭` — Longbow Commander solar-gold arrow volley rain, leap backshot & tracking qi-arrow.
    LuoriChuanyunGong = 9,
    /// 11. `赤练软鞭` — Crimson Soft-Whip long-radius lash arcs, snare pull-in & whip-snap shock cone.
    ChilianRuanbian = 10,
    /// 12. `天魔八音琴` — Sonic Guqin Scholar concentric ink-gold acoustic blade waves & chord barrier.
    TianmoBayinQin = 11,
}

impl BossMartialStyleId {
    pub const ALL: [Self; BOSS_STYLE_COUNT] = [
        Self::DuguJiujian,
        Self::Jiansheng,
        Self::BawangKuangdao,
        Self::BainiaoChaofengQiang,
        Self::HanshuangTieshan,
        Self::YingmeiShuangbi,
        Self::XiangmoTiegon,
        Self::LeitingChui,
        Self::XianglongTaijiZhang,
        Self::LuoriChuanyunGong,
        Self::ChilianRuanbian,
        Self::TianmoBayinQin,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::DuguJiujian,
            1 => Self::Jiansheng,
            2 => Self::BawangKuangdao,
            3 => Self::BainiaoChaofengQiang,
            4 => Self::HanshuangTieshan,
            5 => Self::YingmeiShuangbi,
            6 => Self::XiangmoTiegon,
            7 => Self::LeitingChui,
            8 => Self::XianglongTaijiZhang,
            9 => Self::LuoriChuanyunGong,
            10 => Self::ChilianRuanbian,
            _ => Self::TianmoBayinQin,
        }
    }

    #[inline]
    pub const fn index(self) -> usize {
        self as usize
    }

    #[inline]
    pub const fn profile(self) -> &'static BossStyleProfile {
        &BOSS_STYLE_PROFILES[self.index()]
    }

    /// Maps every underground `TombBossKind` onto a distinct pantheon martial style.
    #[inline]
    pub const fn for_tomb_boss(kind: TombBossKind) -> Self {
        match kind {
            TombBossKind::XuanjiaGeneral => Self::LeitingChui,
            TombBossKind::FrostWraithMatriarch => Self::HanshuangTieshan,
            TombBossKind::CinderWyrmSovereign => Self::BawangKuangdao,
            TombBossKind::IronPagodaDreadlord => Self::XiangmoTiegon,
        }
    }

    /// Maps all 10 outer Wave 4–5B frontier bosses (`R22–R31`) onto bespoke styles in the
    /// 12-style pantheon so ZERO outer bosses fall back to generic boilerplate.
    #[inline]
    pub const fn for_outer_boss_region(region: WorldRegionId) -> Self {
        match region {
            WorldRegionId::HengshanYuelu => Self::Jiansheng,
            WorldRegionId::JianmenPass => Self::BainiaoChaofengQiang,
            WorldRegionId::BaidiThreeGorges => Self::ChilianRuanbian,
            WorldRegionId::JingdezhenKiln => Self::HanshuangTieshan,
            WorldRegionId::WuchangYellowCrane => Self::TianmoBayinQin,
            WorldRegionId::LushanWhiteDeer => Self::DuguJiujian,
            WorldRegionId::BianheCanalLock => Self::LuoriChuanyunGong,
            WorldRegionId::CangzhouSaltGranary => Self::LeitingChui,
            WorldRegionId::LuzhouTeaPost => Self::YingmeiShuangbi,
            WorldRegionId::ZigongSaltWell => Self::BawangKuangdao,
            _ => Self::XianglongTaijiZhang,
        }
    }
}

/// Visual weapon silhouette archetype for Stage-2 3D boss rigs & prop/VFX binding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum BossWeaponVisualKind {
    #[default]
    Jian = 0,
    /// `Jiansheng` ceremonial longsword accompanied by floating Bagua Jian array.
    SanctumJianArray = 1,
    Dadao = 2,
    Qiang = 3,
    Tieshan = 4,
    Shuangbi = 5,
    Tiegon = 6,
    HeavyHammer = 7,
    UnarmedPalm = 8,
    Longbow = 9,
    SoftWhip = 10,
    Guqin = 11,
}

impl BossWeaponVisualKind {
    #[inline]
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Jian => "无锋孤剑",
            Self::SanctumJianArray => "剑庐古剑·万剑阵",
            Self::Dadao => "霸王重刀",
            Self::Qiang => "百鸟龙凤枪",
            Self::Tieshan => "寒霜玄铁扇",
            Self::Shuangbi => "影魅子母双匕",
            Self::Tiegon => "降魔齐眉棍",
            Self::HeavyHammer => "雷霆双瓮锤",
            Self::UnarmedPalm => "降龙太极掌",
            Self::Longbow => "落日穿云长弓",
            Self::SoftWhip => "赤练蛇骨软鞭",
            Self::Guqin => "天魔八音古琴",
        }
    }
}

/// Twelve orthogonal signature VFX archetypes consumed by Stage-2 `boss_signature_vfx.rs`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum BossSignatureVfxKind {
    /// Razor silver-celadon 9-break counter cuts & `剑意` cancel-chain afterimages.
    #[default]
    NineBreakVoidSlash = 0,
    /// 64-sword 3-tier Bagua Lotus Mandala + octagonal altar + `凝时剑域` obsidian-cyan domain.
    BaguaSixtyFourSwordMandala = 1,
    /// Molten forge-ember earth-splitting shock fissures & poise blaze.
    EmberCleaveFissure = 2,
    /// Vermilion-gold phoenix multi-thrust afterimage cone & spiral dragon-drill wake.
    PhoenixMultiThrustCone = 3,
    /// Malachite-frost gale whirlwinds & crystalline ice-needle fan volleys.
    FrostGaleNeedleVolley = 4,
    /// Midnight sumi-ink blink flanks, Cross-X cinnabar bleed slashes & mirage decoys.
    ShadowInkCrossBlink = 5,
    /// Burnished-bronze whirlwind spin vortex, pillar ground-slam & golden-bell deflect dome.
    BronzeWhirlwindBellDome = 6,
    /// Storm-amber & cobalt lightning impact craters with delayed seismic shock rings.
    StormHammerSeismicCrater = 7,
    /// Spiral golden-qi dragon wave palm blasts & Yin-Yang counter-repulse vortex.
    DragonTaijiQiVortex = 8,
    /// Piercing solar-gold arrow volley rain, leap backshot trails & tracking qi-arrow.
    SolarArrowVolleyRain = 9,
    /// Long-radius lacquer-scarlet lash arcs, snare pull-in ribbons & whip-snap shock cones.
    CrimsonWhipSnareArc = 10,
    /// Concentric pine-soot ink & gilded celadon acoustic blade waves & chord barrier.
    SonicGuqinInkWave = 11,
}

/// FORMA 3-swatch physically grounded HDR/albedo VFX palette `[core_hdr, mid_hue, outer_wisp]`
/// enforcing strict Northern Song mineral-pigment harmony and ZERO magenta contamination.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FormaSwatchPalette {
    /// Linear HDR emissive core (e.g. `2.5..=5.5` peak intensity).
    pub core_hdr: [f32; 3],
    /// Mid-body chromatic pigment swatch (`0.0..=1.0` linear sRGB).
    pub mid_hue: [f32; 3],
    /// Outer smoke / ink / dust trail dissipation swatch (`0.0..=1.0` linear sRGB).
    pub outer_wisp: [f32; 3],
}

impl FormaSwatchPalette {
    /// Returns true if an RGB triplet sits inside the forbidden hot-pink / neon-magenta hue band
    /// (simultaneously high Red & high Blue with suppressed Green).
    #[inline]
    pub fn is_magenta_rgb(rgb: [f32; 3]) -> bool {
        let max_c = rgb[0].max(rgb[1]).max(rgb[2]);
        if max_c <= 0.01 {
            return false;
        }
        let r = rgb[0] / max_c;
        let g = rgb[1] / max_c;
        let b = rgb[2] / max_c;
        r > 0.55 && b > 0.42 && g < 0.45 * r.min(b)
    }

    /// Returns true when all three swatches (`core_hdr`, `mid_hue`, `outer_wisp`) are finite,
    /// non-negative, and strictly free of magenta contamination.
    #[inline]
    pub fn is_valid_non_magenta(&self) -> bool {
        let swatches = [self.core_hdr, self.mid_hue, self.outer_wisp];
        for sw in swatches {
            if !sw.iter().all(|c| c.is_finite() && *c >= 0.0) {
                return false;
            }
            if Self::is_magenta_rgb(sw) {
                return false;
            }
        }
        true
    }

    /// Squared perceptual distance across normalized `core_hdr` + `mid_hue` + `outer_wisp`
    /// (pure arithmetic, zero `.sqrt()`).
    #[inline]
    pub fn squared_distance(&self, other: &Self) -> f32 {
        fn norm(rgb: [f32; 3]) -> [f32; 3] {
            let m = rgb[0].max(rgb[1]).max(rgb[2]).max(1e-4);
            [rgb[0] / m, rgb[1] / m, rgb[2] / m]
        }
        fn d2(a: [f32; 3], b: [f32; 3]) -> f32 {
            let dr = a[0] - b[0];
            let dg = a[1] - b[1];
            let db = a[2] - b[2];
            dr * dr + dg * dg + db * db
        }
        d2(norm(self.core_hdr), norm(other.core_hdr))
            + 1.5 * d2(self.mid_hue, other.mid_hue)
            + 0.75 * d2(self.outer_wisp, other.outer_wisp)
    }
}

/// `独孤九剑` 9-Break Tactical Counter Matrix (`破剑/破刀/破枪/破鞭/破掌/破箭/破气/破索/总诀`)
/// rewarding exact physical counter matching over button mashing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum NineBreakKind {
    /// `破剑式 · 断锋` — intercepts straight swords (`Jian` / `SanctumJianArray`).
    #[default]
    PoJian = 0,
    /// `破刀式 · 截刃` — intercepts heavy sabers & hammers (`Dadao` / `HeavyHammer`).
    PoDao = 1,
    /// `破枪式 · 折锋` — intercepts polearms & staves (`Qiang` / `Tiegon`).
    PoQiang = 2,
    /// `破鞭式 · 斩链` — intercepts whips & flexible war-fans (`SoftWhip` / `Tieshan`).
    PoBian = 3,
    /// `破掌式 · 穿心` — intercepts unarmed palm & fist arts (`UnarmedPalm`).
    PoZhang = 4,
    /// `破箭式 · 拨云` — intercepts arrows & thrown twin daggers (`Longbow` / `Shuangbi`).
    PoJianArrow = 5,
    /// `破气式 · 散元` — intercepts qi-domain bursts & sonic guqin waves (`TriElementBurst` / `Guqin`).
    PoQi = 6,
    /// `破索式 · 离影` — intercepts vacuum grapples, sweeps & snare binds (`PerilousKind::Grab`).
    PoSuo = 7,
    /// `总诀式 · 无招胜有招` — transcendent omni-counter peak unlocked at `sword_intent_bps >= 8_000`.
    ZongJue = 8,
}

impl NineBreakKind {
    pub const COUNT: usize = 9;
    pub const ALL: [Self; Self::COUNT] = [
        Self::PoJian,
        Self::PoDao,
        Self::PoQiang,
        Self::PoBian,
        Self::PoZhang,
        Self::PoJianArrow,
        Self::PoQi,
        Self::PoSuo,
        Self::ZongJue,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::PoJian,
            1 => Self::PoDao,
            2 => Self::PoQiang,
            3 => Self::PoBian,
            4 => Self::PoZhang,
            5 => Self::PoJianArrow,
            6 => Self::PoQi,
            7 => Self::PoSuo,
            _ => Self::ZongJue,
        }
    }

    #[inline]
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::PoJian => "破剑式 · 断锋",
            Self::PoDao => "破刀式 · 截刃",
            Self::PoQiang => "破枪式 · 折锋",
            Self::PoBian => "破鞭式 · 斩链",
            Self::PoZhang => "破掌式 · 穿心",
            Self::PoJianArrow => "破箭式 · 拨云",
            Self::PoQi => "破气式 · 散元",
            Self::PoSuo => "破索式 · 离影",
            Self::ZongJue => "总诀式 · 无招",
        }
    }

    /// Resolves the canonical exact 9-Break counter for an incoming weapon/perilous threat.
    #[inline]
    pub const fn exact_counter_for(
        weapon: WeaponFamily,
        visual: BossWeaponVisualKind,
        perilous: PerilousKind,
    ) -> Self {
        if matches!(perilous, PerilousKind::TriElementBurst) {
            return Self::PoQi;
        }
        if matches!(perilous, PerilousKind::Grab) {
            return Self::PoSuo;
        }
        match visual {
            BossWeaponVisualKind::Jian | BossWeaponVisualKind::SanctumJianArray => Self::PoJian,
            BossWeaponVisualKind::Dadao | BossWeaponVisualKind::HeavyHammer => Self::PoDao,
            BossWeaponVisualKind::Qiang | BossWeaponVisualKind::Tiegon => Self::PoQiang,
            BossWeaponVisualKind::SoftWhip | BossWeaponVisualKind::Tieshan => Self::PoBian,
            BossWeaponVisualKind::UnarmedPalm => Self::PoZhang,
            BossWeaponVisualKind::Longbow | BossWeaponVisualKind::Shuangbi => Self::PoJianArrow,
            BossWeaponVisualKind::Guqin => Self::PoQi,
        }
        .fallback_if_unmapped(weapon)
    }

    #[inline]
    const fn fallback_if_unmapped(self, _weapon: WeaponFamily) -> Self {
        self
    }

    /// Returns true if `self` physically breaks the incoming attack under the 9-Break matrix.
    /// `ZongJue` (`总诀 · 无招`) acts as an omni-counter ONLY when `sword_intent_bps >= 8_000`.
    #[inline]
    pub const fn matches_threat(
        self,
        weapon: WeaponFamily,
        visual: BossWeaponVisualKind,
        perilous: PerilousKind,
        sword_intent_bps: u16,
    ) -> bool {
        if matches!(self, Self::ZongJue) {
            return sword_intent_bps >= 8_000;
        }
        let exact = Self::exact_counter_for(weapon, visual, perilous);
        (self as u8) == (exact as u8)
    }
}

/// Phase-3 `Jiansheng` (`剑庐剑圣`) 64-Sword Bagua Lotus Mandala lifecycle stage,
/// matching the 3-stage `dugu_gen7.rs` choreography.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum MandalaStage {
    #[default]
    Inactive = 0,
    /// Phase 1 (`一境 · 情意七剑`): 8 ambient floating Jian blades framing the sanctum.
    AmbientFloating = 1,
    /// Phase 2 (`二境 · 破剑试锋`): 16 floating blades + arena shatter + `识破 · 凌波残影` focus.
    ShatterFocus = 2,
    /// Phase 3A (`三境 · 剑莲初升`): 64 Jian blades ascending across 3 counter-rotating rings.
    AwakeningLotusRise = 3,
    /// Phase 3B (`万剑归宗 · 破剑合围`): all 64 blades locking inward + `凝时剑域` time-freeze.
    SpiralConvergencePoJian = 4,
    /// Phase 3C (`绝世剑圣 · 八卦剑轮`): all 64 blades blossoming outward in sovereign sunburst.
    SovereignSunburstMandala = 5,
}

impl MandalaStage {
    #[inline]
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Inactive => "",
            Self::AmbientFloating => "一境 · 情意七剑",
            Self::ShatterFocus => "二境 · 破剑试锋",
            Self::AwakeningLotusRise => "三境 · 剑二十三 · 剑莲初升",
            Self::SpiralConvergencePoJian => "三境 · 万剑归宗 · 凝时剑域",
            Self::SovereignSunburstMandala => "三境 · 绝世剑圣 · 八卦剑轮",
        }
    }

    #[inline]
    pub const fn is_phase3_mandala(self) -> bool {
        matches!(
            self,
            Self::AwakeningLotusRise
                | Self::SpiralConvergencePoJian
                | Self::SovereignSunburstMandala
        )
    }
}

/// Pure-integer ring geometry specification for `Jiansheng`'s 64-Sword Bagua Lotus Mandala,
/// shared verbatim between `jianghu_sim` and Stage-2 `jianghu_client` VFX rendering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MandalaRingSpec {
    pub tier: u8,
    pub sword_count: u8,
    pub radius_x_mm: i32,
    pub radius_y_mm: i32,
    pub z_depth_mm: i32,
    /// `+1` clockwise, `-1` counter-rotating middle tier.
    pub spin_dir: i8,
    pub scale_bps: u16,
}

/// Returns the authoritative 3-tier Bagua Lotus Mandala ring geometry (`16 + 20 + 28 = 64` swords).
#[inline]
pub const fn jiansheng_mandala_ring_specs() -> [MandalaRingSpec; 3] {
    [
        MandalaRingSpec {
            tier: 1,
            sword_count: JIANSHENG_TIER1_INNER_SWORDS,
            radius_x_mm: 1_150,
            radius_y_mm: 820,
            z_depth_mm: 0,
            spin_dir: 1,
            scale_bps: 9_200,
        },
        MandalaRingSpec {
            tier: 2,
            sword_count: JIANSHENG_TIER2_MIDDLE_SWORDS,
            radius_x_mm: 1_880,
            radius_y_mm: 1_080,
            z_depth_mm: 340,
            spin_dir: -1,
            scale_bps: 9_600,
        },
        MandalaRingSpec {
            tier: 3,
            sword_count: JIANSHENG_TIER3_OUTER_SWORDS,
            radius_x_mm: 2_680,
            radius_y_mm: 1_300,
            z_depth_mm: 680,
            spin_dir: 1,
            scale_bps: 10_000,
        },
    ]
}

/// Complete static martial-arts profile for one of the 12 boss styles.
#[derive(Clone, Copy, Debug)]
pub struct BossStyleProfile {
    pub id: BossMartialStyleId,
    pub code: &'static str,
    pub name_en: &'static str,
    pub name_zh: &'static str,
    pub title_zh: &'static str,
    pub weapon_family: WeaponFamily,
    pub weapon_visual: BossWeaponVisualKind,
    pub signature_vfx: BossSignatureVfxKind,
    pub palette: FormaSwatchPalette,
    pub max_phases: u8,
    pub base_hp: i32,
    pub base_poise: i32,
    pub base_attack_damage: i32,
    pub ideal_range_mm: i32,
    pub strike_reach_mm: i32,
    pub footwork_speed_mm_tick: i32,
    pub cadence_ticks: u16,
    pub deflect_chain_len: u8,
    pub primary_perilous: PerilousKind,
    pub secondary_perilous: PerilousKind,
    pub preferred_nine_break: NineBreakKind,
    pub signature_skills_zh: [&'static str; 3],
    pub has_time_dilation_domain: bool,
    pub mandala_max_swords: u8,
    pub grants_poise_hyper_armor: bool,
}

/// Canonical table of all 12 distinct Wuxia Boss Martial Styles (`BOSS_STYLE_COUNT = 12`).
pub const BOSS_STYLE_PROFILES: [BossStyleProfile; BOSS_STYLE_COUNT] = [
    // 0 — Dugu Jiujian (`独孤九剑`)
    BossStyleProfile {
        id: BossMartialStyleId::DuguJiujian,
        code: "style.dugu_jiujian",
        name_en: "Dugu Jiujian · Lone Nine-Swords",
        name_zh: "独孤九剑",
        title_zh: "剑魔独孤 · 破尽天下武学",
        weapon_family: WeaponFamily::Jian,
        weapon_visual: BossWeaponVisualKind::Jian,
        signature_vfx: BossSignatureVfxKind::NineBreakVoidSlash,
        palette: FormaSwatchPalette {
            core_hdr: [3.90, 4.35, 4.95],
            mid_hue: [0.56, 0.78, 0.96],
            outer_wisp: [0.12, 0.18, 0.30],
        },
        max_phases: 3,
        base_hp: 5_100,
        base_poise: 1_320,
        base_attack_damage: 365,
        ideal_range_mm: 3_050,
        strike_reach_mm: 5_800,
        footwork_speed_mm_tick: 132,
        cadence_ticks: 26,
        deflect_chain_len: 3,
        primary_perilous: PerilousKind::Thrust,
        secondary_perilous: PerilousKind::Sweep,
        preferred_nine_break: NineBreakKind::PoJian,
        signature_skills_zh: ["破剑式 · 断锋", "撩剑式 · 飞虹", "总诀式 · 离剑分影"],
        has_time_dilation_domain: false,
        mandala_max_swords: 0,
        grants_poise_hyper_armor: false,
    },
    // 1 — Jiansheng (`剑庐剑圣`)
    BossStyleProfile {
        id: BossMartialStyleId::Jiansheng,
        code: "style.jiansheng_sword_saint",
        name_en: "Jiansheng · Sovereign Sword Saint",
        name_zh: "剑庐剑圣",
        title_zh: "剑庐绝世宗师 · 剑二十三万剑归宗",
        weapon_family: WeaponFamily::Jian,
        weapon_visual: BossWeaponVisualKind::SanctumJianArray,
        signature_vfx: BossSignatureVfxKind::BaguaSixtyFourSwordMandala,
        palette: FormaSwatchPalette {
            core_hdr: [4.65, 4.15, 2.15],
            mid_hue: [0.20, 0.92, 0.82],
            outer_wisp: [0.05, 0.13, 0.18],
        },
        max_phases: 3,
        base_hp: 5_600,
        base_poise: 1_450,
        base_attack_damage: 390,
        ideal_range_mm: 3_300,
        strike_reach_mm: 7_800,
        footwork_speed_mm_tick: 128,
        cadence_ticks: 25,
        deflect_chain_len: 4,
        primary_perilous: PerilousKind::Thrust,
        secondary_perilous: PerilousKind::TriElementBurst,
        preferred_nine_break: NineBreakKind::PoQi,
        signature_skills_zh: [
            "一境 · 情意七剑连弹",
            "二境 · 破剑试锋·凌波残影",
            "三境 · 剑二十三·六十四剑万剑归宗",
        ],
        has_time_dilation_domain: true,
        mandala_max_swords: JIANSHENG_MANDALA_SWORD_TOTAL,
        grants_poise_hyper_armor: true,
    },
    // 2 — Bawang Kuangdao (`霸王狂刀`)
    BossStyleProfile {
        id: BossMartialStyleId::BawangKuangdao,
        code: "style.bawang_kuangdao",
        name_en: "Bawang Kuangdao · Overlord Heavy Saber",
        name_zh: "霸王狂刀",
        title_zh: "裂地烈焰重刀 · 霸体狂斩",
        weapon_family: WeaponFamily::Dadao,
        weapon_visual: BossWeaponVisualKind::Dadao,
        signature_vfx: BossSignatureVfxKind::EmberCleaveFissure,
        palette: FormaSwatchPalette {
            core_hdr: [5.20, 2.50, 0.60],
            mid_hue: [0.95, 0.36, 0.08],
            outer_wisp: [0.18, 0.08, 0.06],
        },
        max_phases: 3,
        base_hp: 3_850,
        base_poise: 980,
        base_attack_damage: 310,
        ideal_range_mm: 3_200,
        strike_reach_mm: 6_200,
        footwork_speed_mm_tick: 98,
        cadence_ticks: 34,
        deflect_chain_len: 2,
        primary_perilous: PerilousKind::Sweep,
        secondary_perilous: PerilousKind::Grab,
        preferred_nine_break: NineBreakKind::PoDao,
        signature_skills_zh: [
            "霸王扛鼎 · 裂地斩",
            "炙铁焚原 · 狂刀横扫",
            "绝命断岳 · 炎裂八荒",
        ],
        has_time_dilation_domain: false,
        mandala_max_swords: 0,
        grants_poise_hyper_armor: true,
    },
    // 3 — Bainiao Chaofeng Qiang (`百鸟朝凤枪`)
    BossStyleProfile {
        id: BossMartialStyleId::BainiaoChaofengQiang,
        code: "style.bainiao_chaofeng_qiang",
        name_en: "Bainiao Chaofeng · Dragon-Phoenix Spear",
        name_zh: "百鸟朝凤枪",
        title_zh: "红缨百鸟连刺 · 龙翔螺旋枪",
        weapon_family: WeaponFamily::Qiang,
        weapon_visual: BossWeaponVisualKind::Qiang,
        signature_vfx: BossSignatureVfxKind::PhoenixMultiThrustCone,
        palette: FormaSwatchPalette {
            core_hdr: [5.10, 4.10, 1.10],
            mid_hue: [0.96, 0.66, 0.16],
            outer_wisp: [0.46, 0.14, 0.05],
        },
        max_phases: 3,
        base_hp: 4_200,
        base_poise: 1_080,
        base_attack_damage: 325,
        ideal_range_mm: 3_900,
        strike_reach_mm: 7_400,
        footwork_speed_mm_tick: 118,
        cadence_ticks: 29,
        deflect_chain_len: 3,
        primary_perilous: PerilousKind::Thrust,
        secondary_perilous: PerilousKind::Sweep,
        preferred_nine_break: NineBreakKind::PoQiang,
        signature_skills_zh: [
            "百鸟连刺 · 凤羽漫天",
            "螺旋龙钻 · 穿云破甲",
            "朝凤回马 · 烈焰横扫",
        ],
        has_time_dilation_domain: false,
        mandala_max_swords: 0,
        grants_poise_hyper_armor: false,
    },
    // 4 — Hanshuang Tieshan (`寒霜折扇`)
    BossStyleProfile {
        id: BossMartialStyleId::HanshuangTieshan,
        code: "style.hanshuang_tieshan",
        name_en: "Hanshuang Tieshan · Frost Iron War-Fan",
        name_zh: "寒霜折扇",
        title_zh: "孔雀青霜风刃 · 冰针旋岚",
        weapon_family: WeaponFamily::Tieshan,
        weapon_visual: BossWeaponVisualKind::Tieshan,
        signature_vfx: BossSignatureVfxKind::FrostGaleNeedleVolley,
        palette: FormaSwatchPalette {
            core_hdr: [2.70, 4.80, 4.65],
            mid_hue: [0.14, 0.78, 0.68],
            outer_wisp: [0.05, 0.24, 0.28],
        },
        max_phases: 2,
        base_hp: 2_350,
        base_poise: 600,
        base_attack_damage: 215,
        ideal_range_mm: 3_800,
        strike_reach_mm: 6_400,
        footwork_speed_mm_tick: 122,
        cadence_ticks: 32,
        deflect_chain_len: 2,
        primary_perilous: PerilousKind::Sweep,
        secondary_perilous: PerilousKind::Thrust,
        preferred_nine_break: NineBreakKind::PoBian,
        signature_skills_zh: [
            "寒霜拂雪 · 青岚弧斩",
            "玄冰暗针 · 扇影千重",
            "凝霜飓卷 · 寒月归墟",
        ],
        has_time_dilation_domain: false,
        mandala_max_swords: 0,
        grants_poise_hyper_armor: false,
    },
    // 5 — Yingmei Shuangbi (`影魅双匕`)
    BossStyleProfile {
        id: BossMartialStyleId::YingmeiShuangbi,
        code: "style.yingmei_shuangbi",
        name_en: "Yingmei Shuangbi · Phantom Twin Daggers",
        name_zh: "影魅双匕",
        title_zh: "墨影瞬步背袭 · 十字断血刃",
        weapon_family: WeaponFamily::Shuangbi,
        weapon_visual: BossWeaponVisualKind::Shuangbi,
        signature_vfx: BossSignatureVfxKind::ShadowInkCrossBlink,
        palette: FormaSwatchPalette {
            core_hdr: [3.90, 1.65, 1.25],
            mid_hue: [0.42, 0.22, 0.24],
            outer_wisp: [0.06, 0.08, 0.14],
        },
        max_phases: 2,
        base_hp: 2_100,
        base_poise: 510,
        base_attack_damage: 225,
        ideal_range_mm: 2_750,
        strike_reach_mm: 5_200,
        footwork_speed_mm_tick: 142,
        cadence_ticks: 24,
        deflect_chain_len: 3,
        primary_perilous: PerilousKind::Thrust,
        secondary_perilous: PerilousKind::Grab,
        preferred_nine_break: NineBreakKind::PoJianArrow,
        signature_skills_zh: [
            "影魅瞬身 · 绕背刺",
            "十字断喉 · 血墨双刃",
            "幻影分身 · 绝命连环匕",
        ],
        has_time_dilation_domain: false,
        mandala_max_swords: 0,
        grants_poise_hyper_armor: false,
    },
    // 6 — Xiangmo Tiegon (`降魔伏虎棍`)
    BossStyleProfile {
        id: BossMartialStyleId::XiangmoTiegon,
        code: "style.xiangmo_tiegon",
        name_en: "Xiangmo Tiegon · Subduing Iron Staff",
        name_zh: "降魔伏虎棍",
        title_zh: "古铜旋风棍阵 · 金钟震岳",
        weapon_family: WeaponFamily::Tiegon,
        weapon_visual: BossWeaponVisualKind::Tiegon,
        signature_vfx: BossSignatureVfxKind::BronzeWhirlwindBellDome,
        palette: FormaSwatchPalette {
            core_hdr: [4.70, 3.65, 1.00],
            mid_hue: [0.74, 0.60, 0.18],
            outer_wisp: [0.24, 0.22, 0.08],
        },
        max_phases: 2,
        base_hp: 2_850,
        base_poise: 820,
        base_attack_damage: 240,
        ideal_range_mm: 3_400,
        strike_reach_mm: 6_300,
        footwork_speed_mm_tick: 106,
        cadence_ticks: 31,
        deflect_chain_len: 2,
        primary_perilous: PerilousKind::Sweep,
        secondary_perilous: PerilousKind::Grab,
        preferred_nine_break: NineBreakKind::PoQiang,
        signature_skills_zh: [
            "旋风伏虎 · 铜棍绞阵",
            "天柱镇魔 · 震地重砸",
            "金刚梵钟 · 护体反震",
        ],
        has_time_dilation_domain: false,
        mandala_max_swords: 0,
        grants_poise_hyper_armor: true,
    },
    // 7 — Leiting Chui (`雷霆重锤`)
    BossStyleProfile {
        id: BossMartialStyleId::LeitingChui,
        code: "style.leiting_chui",
        name_en: "Leiting Chui · Storm War-Hammers",
        name_zh: "雷霆重锤",
        title_zh: "雷霆破甲瓮锤 · 震地雷环",
        weapon_family: WeaponFamily::Dadao,
        weapon_visual: BossWeaponVisualKind::HeavyHammer,
        signature_vfx: BossSignatureVfxKind::StormHammerSeismicCrater,
        palette: FormaSwatchPalette {
            core_hdr: [5.00, 4.65, 2.85],
            mid_hue: [0.28, 0.56, 0.98],
            outer_wisp: [0.16, 0.18, 0.28],
        },
        max_phases: 3,
        base_hp: 4_100,
        base_poise: 1_160,
        base_attack_damage: 350,
        ideal_range_mm: 3_000,
        strike_reach_mm: 6_800,
        footwork_speed_mm_tick: 88,
        cadence_ticks: 38,
        deflect_chain_len: 1,
        primary_perilous: PerilousKind::Grab,
        secondary_perilous: PerilousKind::Sweep,
        preferred_nine_break: NineBreakKind::PoDao,
        signature_skills_zh: [
            "雷公叩山 · 裂石重锤",
            "奔雷震环 · 延迟地脉爆",
            "九霄天罚 · 双锤撼岳",
        ],
        has_time_dilation_domain: false,
        mandala_max_swords: 0,
        grants_poise_hyper_armor: true,
    },
    // 8 — Xianglong Taiji Zhang (`降龙太极掌`)
    BossStyleProfile {
        id: BossMartialStyleId::XianglongTaijiZhang,
        code: "style.xianglong_taiji_zhang",
        name_en: "Xianglong Taiji · Sovereign Dragon-Taiji Palm",
        name_zh: "降龙太极掌",
        title_zh: "螺旋金气龙掌 · 阴阳卸力涡",
        weapon_family: WeaponFamily::Unarmed,
        weapon_visual: BossWeaponVisualKind::UnarmedPalm,
        signature_vfx: BossSignatureVfxKind::DragonTaijiQiVortex,
        palette: FormaSwatchPalette {
            core_hdr: [5.10, 4.55, 1.85],
            mid_hue: [0.88, 0.84, 0.44],
            outer_wisp: [0.12, 0.34, 0.24],
        },
        max_phases: 2,
        base_hp: 2_950,
        base_poise: 780,
        base_attack_damage: 255,
        ideal_range_mm: 2_900,
        strike_reach_mm: 6_000,
        footwork_speed_mm_tick: 110,
        cadence_ticks: 33,
        deflect_chain_len: 2,
        primary_perilous: PerilousKind::Grab,
        secondary_perilous: PerilousKind::TriElementBurst,
        preferred_nine_break: NineBreakKind::PoZhang,
        signature_skills_zh: [
            "亢龙有悔 · 螺旋龙气掌",
            "太极云手 · 阴阳反震涡",
            "飞龙在天 · 乾坤震岳印",
        ],
        has_time_dilation_domain: false,
        mandala_max_swords: 0,
        grants_poise_hyper_armor: true,
    },
    // 9 — Luori Chuanyun Gong (`落日穿云箭`)
    BossStyleProfile {
        id: BossMartialStyleId::LuoriChuanyunGong,
        code: "style.luori_chuanyun_gong",
        name_en: "Luori Chuanyun · Sunset Cloud-Piercer Longbow",
        name_zh: "落日穿云箭",
        title_zh: "落日金羽箭雨 · 腾跃回身箭",
        weapon_family: WeaponFamily::Qiang,
        weapon_visual: BossWeaponVisualKind::Longbow,
        signature_vfx: BossSignatureVfxKind::SolarArrowVolleyRain,
        palette: FormaSwatchPalette {
            core_hdr: [5.30, 3.40, 1.35],
            mid_hue: [0.92, 0.52, 0.28],
            outer_wisp: [0.28, 0.22, 0.18],
        },
        max_phases: 2,
        base_hp: 2_450,
        base_poise: 580,
        base_attack_damage: 245,
        ideal_range_mm: 5_600,
        strike_reach_mm: 8_800,
        footwork_speed_mm_tick: 126,
        cadence_ticks: 30,
        deflect_chain_len: 2,
        primary_perilous: PerilousKind::Thrust,
        secondary_perilous: PerilousKind::Sweep,
        preferred_nine_break: NineBreakKind::PoJianArrow,
        signature_skills_zh: [
            "落日连珠 · 炽金箭雨",
            "翻云回身 · 凌空反撤箭",
            "穿云追魂 · 破甲真气矢",
        ],
        has_time_dilation_domain: false,
        mandala_max_swords: 0,
        grants_poise_hyper_armor: false,
    },
    // 10 — Chilian Ruanbian (`赤练软鞭`)
    BossStyleProfile {
        id: BossMartialStyleId::ChilianRuanbian,
        code: "style.chilian_ruanbian",
        name_en: "Chilian Ruanbian · Crimson Soft-Whip",
        name_zh: "赤练软鞭",
        title_zh: "朱漆长弧鞭影 · 绞索擒拉",
        weapon_family: WeaponFamily::Tieshan,
        weapon_visual: BossWeaponVisualKind::SoftWhip,
        signature_vfx: BossSignatureVfxKind::CrimsonWhipSnareArc,
        palette: FormaSwatchPalette {
            core_hdr: [4.80, 1.45, 0.45],
            mid_hue: [0.86, 0.20, 0.08],
            outer_wisp: [0.28, 0.06, 0.04],
        },
        max_phases: 3,
        base_hp: 3_150,
        base_poise: 840,
        base_attack_damage: 265,
        ideal_range_mm: 4_500,
        strike_reach_mm: 7_600,
        footwork_speed_mm_tick: 120,
        cadence_ticks: 29,
        deflect_chain_len: 2,
        primary_perilous: PerilousKind::Sweep,
        secondary_perilous: PerilousKind::Grab,
        preferred_nine_break: NineBreakKind::PoBian,
        signature_skills_zh: [
            "赤练抽空 · 长弧裂鞭",
            "缠龙绞索 · 鞭影拉擒",
            "霹雳甩尾 · 音爆震锥",
        ],
        has_time_dilation_domain: false,
        mandala_max_swords: 0,
        grants_poise_hyper_armor: false,
    },
    // 11 — Tianmo Bayin Qin (`天魔八音琴`)
    BossStyleProfile {
        id: BossMartialStyleId::TianmoBayinQin,
        code: "style.tianmo_bayin_qin",
        name_en: "Tianmo Bayin · Eight-Tone Sonic Guqin",
        name_zh: "天魔八音琴",
        title_zh: "松烟金墨音波 · 八音共鸣壁",
        weapon_family: WeaponFamily::Unarmed,
        weapon_visual: BossWeaponVisualKind::Guqin,
        signature_vfx: BossSignatureVfxKind::SonicGuqinInkWave,
        palette: FormaSwatchPalette {
            core_hdr: [4.25, 3.95, 1.95],
            mid_hue: [0.46, 0.66, 0.48],
            outer_wisp: [0.06, 0.07, 0.08],
        },
        max_phases: 3,
        base_hp: 3_350,
        base_poise: 880,
        base_attack_damage: 275,
        ideal_range_mm: 4_800,
        strike_reach_mm: 8_200,
        footwork_speed_mm_tick: 102,
        cadence_ticks: 31,
        deflect_chain_len: 3,
        primary_perilous: PerilousKind::TriElementBurst,
        secondary_perilous: PerilousKind::Sweep,
        preferred_nine_break: NineBreakKind::PoQi,
        signature_skills_zh: [
            "宫商裂帛 · 同心墨音刃",
            "角徵护身 · 古琴弦音壁",
            "天魔八音 · 共鸣碎魂潮",
        ],
        has_time_dilation_domain: false,
        mandala_max_swords: 0,
        grants_poise_hyper_armor: false,
    },
];

/// Authoritative read-only client/HUD/VFX state snapshot carried live by every boss instance.
/// Zero floats, pure integer/bps, deterministic `StateHash`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BossPhaseDomainState {
    pub style_id: BossMartialStyleId,
    pub phase_pips_total: u8,
    pub phase_pips_remaining: u8,
    /// `剑意` (Sword Intent) meter (`0..=10_000` bps), built strictly via Deflect, See-Through & 9-Break!
    pub sword_intent_bps: u16,
    /// `独孤九剑` cancel-chain punish multiplier (`1..=3` for `×1 / ×2 / ×3`).
    pub cancel_chain_mult: u8,
    /// Remaining ticks of the active cancel-chain punish window.
    pub cancel_chain_window_ticks: u8,
    /// `Jiansheng` 64-sword Bagua Lotus Mandala choreography stage.
    pub mandala_stage: MandalaStage,
    /// Live active floating sword count (`0`, `8`, `16`, ramping smoothly to `64`).
    pub mandala_active_swords: u8,
    /// Ticks spent inside Phase 3 driving deterministic Mandala progression (`Rise -> Converge -> Sunburst`).
    pub mandala_phase_ticks: u16,
    /// Remaining ticks of `凝时剑域` time-freeze or `识破 · 凌波残影` focus slow-motion window.
    pub time_freeze_ticks: u16,
    /// Active temporal flow factor in basis points (`10_000 = 1.00x`, `3_500 = 0.35x`, `1_000 = 0.10x`).
    pub dilation_bps: u16,
    /// Current `独孤九剑` active tactical 9-Break stance.
    pub nine_break_active_kind: NineBreakKind,
    /// Compact deterministic active skill ID (`style_id * 16 + phase * 4 + pattern_slot`).
    pub active_skill_id: u16,
    /// Remaining ticks of arena prop-shatter shock pulse (Phase 2 `Jiansheng` / heavy apex bursts).
    pub arena_shatter_pulse_ticks: u8,
    /// Wave-23 (`Contract C`) live multi-beat boss choreography, telegraph shape & clash-recoil state.
    pub choreo: BossChoreographyState,
}

impl BossPhaseDomainState {
    /// Const-constructs a fresh domain state for `style_id` & `max_phases`.
    #[inline]
    pub const fn new_for_style(style_id: BossMartialStyleId, max_phases: u8) -> Self {
        let pips = if max_phases == 0 { 1 } else { max_phases };
        let initial_stage = if matches!(style_id, BossMartialStyleId::Jiansheng) {
            MandalaStage::AmbientFloating
        } else {
            MandalaStage::Inactive
        };
        let initial_swords = if matches!(style_id, BossMartialStyleId::Jiansheng) {
            8
        } else {
            0
        };
        Self {
            style_id,
            phase_pips_total: pips,
            phase_pips_remaining: pips,
            sword_intent_bps: 0,
            cancel_chain_mult: 1,
            cancel_chain_window_ticks: 0,
            mandala_stage: initial_stage,
            mandala_active_swords: initial_swords,
            mandala_phase_ticks: 0,
            time_freeze_ticks: 0,
            dilation_bps: NORMAL_TIME_DILATION_BPS,
            nine_break_active_kind: BOSS_STYLE_PROFILES[style_id.index()].preferred_nine_break,
            active_skill_id: (style_id as u16) * 16,
            arena_shatter_pulse_ticks: 0,
            choreo: BossChoreographyState::new_for_style(style_id),
        }
    }

    /// Exports a read-only Wave-23 (`Contract C`) choreography telemetry snapshot for client VFX,
    /// universal `BattleMotionGraph`, and QA anti-slop auditing.
    #[inline]
    pub const fn choreography_snapshot(&self) -> BossChoreographySnapshot {
        let (clash_bind_ticks_left, guard_recoil_ticks_left) = match self.choreo.beat {
            BossChoreoBeat::ClashBind { ticks_left } => {
                (ticks_left, self.choreo.recoil_pending_ticks)
            }
            BossChoreoBeat::GuardRecoil { ticks_left } => (0, ticks_left),
            _ => (0, 0),
        };
        BossChoreographySnapshot {
            style_id: self.style_id,
            beat: self.choreo.beat,
            active_move: self.choreo.active_move,
            telegraph_shape: self.choreo.telegraph_shape,
            beat_progress_bps: self.choreo.beat_progress_bps(),
            strike_idx: self.choreo.current_strike_idx,
            strike_total: self.choreo.total_strike_beats,
            clash_bind_ticks_left,
            guard_recoil_ticks_left,
            volley_wave_index: self.choreo.volley_wave_index,
            mandala_active_swords: self.mandala_active_swords,
            time_freeze_ticks: self.time_freeze_ticks,
            dilation_bps: self.dilation_bps,
            clash_sparks_count: self.choreo.clash_sparks_count,
            moves_executed_mask: self.choreo.moves_executed_mask,
            transitions_total: self.choreo.transitions_total,
            title_zh: self.choreo.active_move.spec().title_zh,
        }
    }

    /// Resets transient duel counters while preserving style identity & full phase pips.
    #[inline]
    pub fn reset_for_duel(&mut self, style_id: BossMartialStyleId, max_phases: u8) {
        *self = Self::new_for_style(style_id, max_phases);
    }

    /// Computes compact deterministic skill ID for Stage-2 VFX/HUD dispatch.
    #[inline]
    pub const fn encode_skill_id(style_id: BossMartialStyleId, phase: u8, slot: u8) -> u16 {
        let p = if phase > 3 { 3 } else { phase };
        (style_id as u16) * 16 + (p as u16) * 4 + ((slot % 4) as u16)
    }

    /// Grants `剑意` (Sword Intent) strictly from skilled reactive counters (Deflect, See-Through, 9-Break).
    #[inline]
    pub fn grant_sword_intent_bps(&mut self, delta: u16) {
        self.sword_intent_bps = self.sword_intent_bps.saturating_add(delta).min(10_000);
    }

    /// Triggers `识破 · 凌波残影` temporal dilation focus punish window (`0.35x`).
    #[inline]
    pub fn trigger_lingbo_focus_dilation(&mut self, duration_ticks: u16) {
        self.time_freeze_ticks = self.time_freeze_ticks.max(duration_ticks);
        if self.dilation_bps > LINGBO_FOCUS_DILATION_BPS {
            self.dilation_bps = LINGBO_FOCUS_DILATION_BPS;
        }
    }

    /// Triggers `三境 · 剑二十三 · 凝时剑域` time-freeze sword domain (`0.10x` + 64-sword lock).
    #[inline]
    pub fn trigger_sword_domain_freeze(&mut self, duration_ticks: u16) {
        self.time_freeze_ticks = self.time_freeze_ticks.max(duration_ticks);
        self.dilation_bps = SWORD_DOMAIN_FREEZE_DILATION_BPS;
        if self.style_id == BossMartialStyleId::Jiansheng {
            self.mandala_stage = MandalaStage::SpiralConvergencePoJian;
            self.mandala_active_swords = JIANSHENG_MANDALA_SWORD_TOTAL;
        }
    }

    /// Synchronizes phase pips, mandala ascension, and arena shatter when transitioning into `new_phase`.
    pub fn on_phase_shift(&mut self, new_phase: u8) {
        let consumed = new_phase.saturating_sub(1);
        self.phase_pips_remaining = self.phase_pips_total.saturating_sub(consumed).max(1);
        self.active_skill_id = Self::encode_skill_id(self.style_id, new_phase, 0);
        self.choreo.enter_phase_shift(18);

        match self.style_id {
            BossMartialStyleId::Jiansheng => {
                if new_phase == 2 {
                    self.mandala_stage = MandalaStage::ShatterFocus;
                    self.mandala_active_swords = 16;
                    self.arena_shatter_pulse_ticks = 36;
                    self.trigger_lingbo_focus_dilation(28);
                } else if new_phase >= 3 {
                    self.mandala_stage = MandalaStage::AwakeningLotusRise;
                    self.mandala_phase_ticks = 0;
                    self.mandala_active_swords = 16;
                    self.arena_shatter_pulse_ticks = 48;
                    self.trigger_sword_domain_freeze(72);
                }
            }
            BossMartialStyleId::DuguJiujian => {
                self.nine_break_active_kind = match new_phase {
                    2 => NineBreakKind::PoQiang,
                    3 => NineBreakKind::ZongJue,
                    _ => NineBreakKind::PoJian,
                };
                self.grant_sword_intent_bps(1_500);
            }
            BossMartialStyleId::LeitingChui | BossMartialStyleId::BawangKuangdao
                if new_phase >= 2 =>
            {
                self.arena_shatter_pulse_ticks = 30;
            }
            _ => {}
        }
    }

    /// Marks the boss cleanly defeated (`0` phase pips remaining, mandala & freeze cleared).
    #[inline]
    pub fn on_defeated(&mut self) {
        self.phase_pips_remaining = 0;
        self.mandala_stage = MandalaStage::Inactive;
        self.mandala_active_swords = 0;
        self.time_freeze_ticks = 0;
        self.dilation_bps = NORMAL_TIME_DILATION_BPS;
        self.cancel_chain_mult = 1;
        self.cancel_chain_window_ticks = 0;
        self.arena_shatter_pulse_ticks = 0;
        self.choreo.beat = BossChoreoBeat::Idle;
        self.choreo.volley_wave_index = 0;
    }

    /// Advances domain clocks, `Jiansheng` 64-sword Bagua Lotus Mandala choreography,
    /// `凝时剑域` time-freeze decay, and cancel-chain windows by 1 deterministic 60 Hz tick.
    pub fn step_tick(&mut self, current_phase: u8, active_pattern_cursor: u8) {
        self.arena_shatter_pulse_ticks = self.arena_shatter_pulse_ticks.saturating_sub(1);

        if self.cancel_chain_window_ticks > 0 {
            self.cancel_chain_window_ticks -= 1;
            if self.cancel_chain_window_ticks == 0 {
                self.cancel_chain_mult = 1;
            }
        }

        if self.time_freeze_ticks > 0 {
            self.time_freeze_ticks -= 1;
            if self.time_freeze_ticks == 0 {
                self.dilation_bps = NORMAL_TIME_DILATION_BPS;
            }
        } else {
            self.dilation_bps = NORMAL_TIME_DILATION_BPS;
        }

        if self.style_id == BossMartialStyleId::Jiansheng {
            if current_phase >= 3 {
                self.mandala_phase_ticks = self.mandala_phase_ticks.saturating_add(1);
                // Smooth 3-stage Phase-3 progression matching `dugu_gen7.rs` + sequential volley wave:
                // 0..36 ticks: Awakening Lotus Rise (`16 -> 64` swords)
                // 36..96 ticks: Spiral Convergence & *Po Jian Shi* inward lock (`64` swords + freeze)
                // 96+ ticks: Sovereign Sunburst Mandala (`64` swords, cycling back into convergence)
                let cycle = self.mandala_phase_ticks % 160;
                if self.mandala_phase_ticks < 36 {
                    self.mandala_stage = MandalaStage::AwakeningLotusRise;
                    let added = ((u32::from(self.mandala_phase_ticks) * 48) / 35).min(48) as u8;
                    self.mandala_active_swords = (16 + added).min(JIANSHENG_MANDALA_SWORD_TOTAL);
                    self.choreo.volley_wave_index = if self.mandala_active_swords >= 48 {
                        3
                    } else if self.mandala_active_swords >= 32 {
                        2
                    } else {
                        1
                    };
                } else if cycle < 96 {
                    self.mandala_stage = MandalaStage::SpiralConvergencePoJian;
                    self.mandala_active_swords = JIANSHENG_MANDALA_SWORD_TOTAL;
                    self.choreo.volley_wave_index = 4;
                    if cycle == 36 {
                        self.trigger_sword_domain_freeze(48);
                    }
                } else {
                    self.mandala_stage = MandalaStage::SovereignSunburstMandala;
                    self.mandala_active_swords = JIANSHENG_MANDALA_SWORD_TOTAL;
                    self.choreo.volley_wave_index = 3;
                }
            } else if current_phase == 2 {
                self.mandala_stage = MandalaStage::ShatterFocus;
                self.mandala_active_swords = 16;
                self.choreo.volley_wave_index = 1;
            } else {
                self.mandala_stage = MandalaStage::AmbientFloating;
                self.mandala_active_swords = 8;
                self.choreo.volley_wave_index = 0;
            }
        } else if self.style_id == BossMartialStyleId::DuguJiujian {
            // Rotate active tactical break posture deterministically with phase & pattern cursor.
            let cycle_idx = (current_phase.saturating_sub(1) * 3 + (active_pattern_cursor % 3)) % 8;
            self.nine_break_active_kind = if current_phase >= 3 && self.sword_intent_bps >= 6_000 {
                NineBreakKind::ZongJue
            } else {
                NineBreakKind::from_u8(cycle_idx)
            };
        }
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.style_id as u8)
            .u8(self.phase_pips_total)
            .u8(self.phase_pips_remaining)
            .u32(u32::from(self.sword_intent_bps))
            .u8(self.cancel_chain_mult)
            .u8(self.mandala_stage as u8)
            .u8(self.mandala_active_swords)
            .u32(u32::from(self.time_freeze_ticks))
            .u32(u32::from(self.dilation_bps))
            .u8(self.nine_break_active_kind as u8)
            .u32(u32::from(self.active_skill_id))
            .u8(self.arena_shatter_pulse_ticks);
        self.choreo.hash_into(h);
    }
}

/// Deterministic result of evaluating a `独孤九剑` 9-Break tactical counter exchange.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NineBreakCounterOutcome {
    pub matched: bool,
    pub chosen_break: NineBreakKind,
    pub expected_break: NineBreakKind,
    pub sword_intent_gained_bps: u16,
    pub sword_intent_after_bps: u16,
    pub cancel_chain_mult: u8,
    pub hp_counter_damage: i32,
    pub poise_break_damage: i32,
    pub technique_zh: &'static str,
}

/// Resolves a single `独孤九剑` 9-Break tactical counter + cancel-chain punish (`×1/×2/×3`),
/// rewarding exact physical counter matching while rejecting button-mashing mismatches.
pub fn resolve_dugu_nine_break_exchange(
    domain: &mut BossPhaseDomainState,
    chosen_break: NineBreakKind,
    opponent_weapon: WeaponFamily,
    opponent_visual: BossWeaponVisualKind,
    opponent_perilous: PerilousKind,
) -> NineBreakCounterOutcome {
    let expected =
        NineBreakKind::exact_counter_for(opponent_weapon, opponent_visual, opponent_perilous);
    let matched = chosen_break.matches_threat(
        opponent_weapon,
        opponent_visual,
        opponent_perilous,
        domain.sword_intent_bps,
    );
    if !matched {
        domain.cancel_chain_mult = 1;
        domain.cancel_chain_window_ticks = 0;
        return NineBreakCounterOutcome {
            matched: false,
            chosen_break,
            expected_break: expected,
            sword_intent_gained_bps: 0,
            sword_intent_after_bps: domain.sword_intent_bps,
            cancel_chain_mult: 1,
            hp_counter_damage: 0,
            poise_break_damage: 0,
            technique_zh: "",
        };
    }

    let prev_mult = if domain.cancel_chain_window_ticks > 0 {
        domain.cancel_chain_mult
    } else {
        0
    };
    let next_mult = prev_mult.saturating_add(1).clamp(1, 3);
    domain.cancel_chain_mult = next_mult;
    domain.cancel_chain_window_ticks = 90;
    domain.nine_break_active_kind = chosen_break;

    let intent_gain = if matches!(chosen_break, NineBreakKind::ZongJue) {
        3_200
    } else {
        2_800
    };
    domain.grant_sword_intent_bps(intent_gain);

    // Map cancel-chain tier onto iconic Dugu Jiujian finisher grammar from `dugu.webp`:
    // `[1] 破剑式 · 断锋` -> `[2] 撩剑式 · 飞虹` -> `[3] 离剑式 · 分影` (or `总诀 · 无招`).
    let technique_zh = if matches!(chosen_break, NineBreakKind::ZongJue) {
        "总诀式 · 无招胜有招"
    } else {
        match next_mult {
            1 => chosen_break.label_zh(),
            2 => "撩剑式 · 飞虹 ×2",
            _ => "离剑式 · 分影 ×3",
        }
    };

    let mult_i32 = i32::from(next_mult);
    NineBreakCounterOutcome {
        matched: true,
        chosen_break,
        expected_break: expected,
        sword_intent_gained_bps: intent_gain,
        sword_intent_after_bps: domain.sword_intent_bps,
        cancel_chain_mult: next_mult,
        hp_counter_damage: 145 * mult_i32,
        poise_break_damage: 180 * mult_i32,
        technique_zh,
    }
}

/// Attack pattern parameters selected deterministically for any of the 12 boss martial styles.
#[derive(Clone, Copy, Debug)]
pub struct StyleAttackSpec {
    pub move_id: BossSkillMoveId,
    pub perilous: PerilousKind,
    pub windup_ticks: u16,
    pub radius_mm: i32,
    pub shape: BossTelegraphShape,
    pub combo_chain_add: u8,
    pub damage_mult_bps: u16,
    pub skill_slot: u8,
    pub skill_title_zh: &'static str,
    pub triggers_time_freeze: bool,
    pub triggers_arena_shatter: bool,
}

/// Selects a distinct, style-authentic multi-beat attack pattern for ANY of the 12 pantheon styles,
/// strictly routed through the 24-move `BOSS_MOVE_CHOREO_SPECS` Contract-C table (ZERO generic
/// `Circle`/`Cone` boilerplate and ZERO Xiongba `TriElementBurst` on `Jiansheng` P3!).
pub fn select_style_attack_spec(
    style: BossMartialStyleId,
    phase: u8,
    pattern_cursor: u8,
    jitter_ticks: u16,
) -> StyleAttackSpec {
    let slot = pattern_cursor % 4;
    let move_id = BossSkillMoveId::select_for_style(style, phase, pattern_cursor);
    let ms = move_id.spec();
    // Alternate crisp non-perilous deflect chains on slot 0/2 vs signature perilous moves on slot 1/3
    // so skilled Sekiro deflect cadence & perilous counter opportunities both stay richly paced!
    let is_perilous_slot = matches!(slot, 1 | 3);
    let perilous = if is_perilous_slot {
        ms.perilous
    } else {
        PerilousKind::None
    };
    let windup_ticks = if is_perilous_slot {
        ms.windup_ticks.saturating_add(jitter_ticks)
    } else {
        ms.windup_ticks
            .saturating_sub(3)
            .max(16)
            .saturating_add(jitter_ticks)
    };
    let combo_chain_add = ms.strike_beats_total.saturating_sub(1).min(4);
    let damage_mult_bps = if is_perilous_slot {
        ms.damage_mult_bps
    } else {
        10_500
    };
    StyleAttackSpec {
        move_id,
        perilous,
        windup_ticks,
        radius_mm: ms.strike_radius_mm,
        shape: ms.telegraph_shape,
        combo_chain_add,
        damage_mult_bps,
        skill_slot: slot,
        skill_title_zh: ms.title_zh,
        triggers_time_freeze: ms.triggers_time_freeze && phase >= 3,
        triggers_arena_shatter: ms.triggers_arena_shatter && phase >= 2,
    }
}

/// Deterministic per-style combat duel summary produced by `evaluate_w22_boss_pantheon_critic`.
#[derive(Clone, Debug)]
pub struct StyleDuelTelemetry {
    pub style: BossMartialStyleId,
    pub novice_won: bool,
    pub novice_ticks: u32,
    pub skilled_won: bool,
    pub skilled_ticks: u32,
    pub skilled_hp_left: i32,
    pub skilled_deflects: u32,
    pub skilled_perilous_counters: u32,
    pub skilled_nine_breaks: u32,
    pub peak_sword_intent_bps: u16,
    pub peak_cancel_chain_mult: u8,
    pub peak_mandala_swords: u8,
    pub time_freeze_triggered: bool,
    pub dilation_triggered: bool,
    pub phases_reached: u8,
    pub unique_skills_seen: u8,
    pub state_hash: StateHash,
}

/// Full Wave-22 12-Style Boss Pantheon Critic Summary verifying all 12 styles deterministically.
#[derive(Clone, Debug)]
pub struct W22BossPantheonCriticReport {
    pub style_duels: Vec<StyleDuelTelemetry>,
    pub skilled_clears: usize,
    pub novice_clears: usize,
    pub all_12_styles_skilled_cleared: bool,
    pub novice_punished_on_apex_styles: bool,
    pub dugu_nine_break_verified: bool,
    pub jiansheng_64_sword_mandala_verified: bool,
    pub combined_hash: StateHash,
}

/// Deterministic standalone combat harness simulating ANY of the 12 `BossMartialStyleId` styles
/// under either a Skilled ACT duelist (Deflect / Mikiri / Vault / Dodge / 9-Break / See-Through)
/// or a Novice button-masher. Pure integer/bps, zero `.sqrt()`.
pub fn simulate_boss_style_duel(
    style: BossMartialStyleId,
    skilled_act_bot: bool,
    seed: u64,
) -> StyleDuelTelemetry {
    let prof = style.profile();
    let mut rng = RngService::new(seed ^ ((style as u64 + 1) * 0x9E37_79B9));
    let mut domain = BossPhaseDomainState::new_for_style(style, prof.max_phases);

    let mut bx: i32 = 0;
    let mut bz: i32 = -2_600;
    let mut bhp: i32 = prof.base_hp;
    let mut bpoise: i32 = prof.base_poise;
    let mut bphase: u8 = 1;
    let mut bcd: u16 = 16;
    let mut bwindup: u16 = 0;
    let mut bperilous = PerilousKind::None;
    let mut bdmg: i32 = 0;
    let mut brad: i32 = prof.strike_reach_mm;
    let mut bchain: u8 = 0;
    let mut bpat: u8 = 0;
    let mut bstagger: u16 = 0;
    let mut bdeathblow: u16 = 0;
    let mut bsuper: u8 = 0;

    let mut px: i32 = 0;
    let mut pz: i32 = 2_800;
    let mut hero_hp: i32 = 1_250;
    let mut focus_bps: u16 = 0;
    let mut hit_cd: u16 = 0;
    let mut ticks: u32 = 0;

    let mut deflects: u32 = 0;
    let mut perilous_counters: u32 = 0;
    let mut nine_breaks: u32 = 0;
    let mut peak_intent: u16 = 0;
    let mut peak_mult: u8 = 1;
    let mut peak_swords: u8 = domain.mandala_active_swords;
    let mut freeze_seen = false;
    let mut dilation_seen = false;
    let mut phases_reached: u8 = 1;
    let mut skill_slots_mask: u8 = 0;

    while ticks < 2_600 && hero_hp > 0 && bhp > 0 {
        ticks += 1;
        hit_cd = hit_cd.saturating_sub(1);
        bsuper = bsuper.saturating_sub(1);
        domain.step_tick(bphase, bpat);
        let _ = domain.choreo.step_tick();
        peak_swords = peak_swords.max(domain.mandala_active_swords);
        peak_intent = peak_intent.max(domain.sword_intent_bps);
        peak_mult = peak_mult.max(domain.cancel_chain_mult);
        if domain.time_freeze_ticks > 0 {
            freeze_seen = true;
        }
        if domain.dilation_bps < NORMAL_TIME_DILATION_BPS {
            dilation_seen = true;
        }

        // Player closes to melee range cleanly
        let dist_mm = isqrt_dist_mm(i64::from(bx) - i64::from(px), i64::from(bz) - i64::from(pz));
        if dist_mm > 3_100 {
            let yaw = atan2_u16(bx - px, bz - pz);
            px = (px + (sin_bps(yaw) * 125) / 10_000).clamp(-10_500, 10_500);
            pz = (pz + (cos_bps(yaw) * 125) / 10_000).clamp(-9_000, 9_000);
        }

        // Skilled reactive counters inside windup window (`1..=6` ticks)
        let mut countered_this_tick = false;
        if skilled_act_bot && bwindup > 0 && bwindup <= 6 {
            if bperilous.is_perilous() {
                perilous_counters += 1;
                countered_this_tick = true;
                focus_bps = focus_bps.saturating_add(9_500).min(30_000);
                // Exact 9-Break tactical counter against this boss's weapon/perilous threat!
                let exact = NineBreakKind::exact_counter_for(
                    prof.weapon_family,
                    prof.weapon_visual,
                    bperilous,
                );
                let chosen = if style == BossMartialStyleId::DuguJiujian
                    && domain.sword_intent_bps >= 8_000
                {
                    NineBreakKind::ZongJue
                } else {
                    exact
                };
                let nb = resolve_dugu_nine_break_exchange(
                    &mut domain,
                    chosen,
                    prof.weapon_family,
                    prof.weapon_visual,
                    bperilous,
                );
                if nb.matched {
                    nine_breaks += 1;
                    bhp = (bhp - nb.hp_counter_damage).max(1);
                    bpoise = (bpoise - nb.poise_break_damage).max(0);
                }
                if style == BossMartialStyleId::Jiansheng && bphase >= 2 {
                    domain.trigger_lingbo_focus_dilation(32);
                    dilation_seen = true;
                }
                let ms = domain.choreo.active_move.spec();
                domain
                    .choreo
                    .enter_clash_bind(ms.clash_bind_ticks, ms.guard_recoil_ticks);
                bwindup = 0;
                bperilous = PerilousKind::None;
                bstagger = 38;
                if bpoise == 0 && bdeathblow == 0 {
                    bdeathblow = 120;
                    bstagger = 120;
                }
            } else {
                // Precision Sekiro Deflect (`弹反`) -> crisp blade lock `ClashBind -> GuardRecoil`!
                deflects += 1;
                countered_this_tick = true;
                focus_bps = focus_bps.saturating_add(4_500).min(30_000);
                domain.grant_sword_intent_bps(1_800);
                let ms = domain.choreo.active_move.spec();
                domain
                    .choreo
                    .enter_clash_bind(ms.clash_bind_ticks.min(7), 12);
                bpoise = (bpoise - 165).max(0);
                bwindup = 0;
                if bpoise == 0 && bdeathblow == 0 {
                    bdeathblow = 120;
                    bstagger = 120;
                }
            }
        }

        // Advance boss state machine
        if bdeathblow > 0 {
            bdeathblow -= 1;
            bstagger = bstagger.saturating_sub(1);
            if bdeathblow == 0 {
                bpoise = (prof.base_poise * 65) / 100;
            }
        } else if bstagger > 0 {
            bstagger -= 1;
        } else if bwindup > 0 {
            bwindup -= 1;
            if bwindup == 0 {
                let d_now =
                    isqrt_dist_mm(i64::from(bx) - i64::from(px), i64::from(bz) - i64::from(pz));
                if d_now <= brad && !countered_this_tick {
                    hero_hp = (hero_hp - bdmg).max(0);
                }
                bperilous = PerilousKind::None;
                if bchain > 0 {
                    bchain -= 1;
                    bcd = 12;
                } else {
                    bcd = prof
                        .cadence_ticks
                        .saturating_sub(u16::from(bphase.saturating_sub(1)) * 3)
                        .max(16);
                }
            }
        } else {
            // Boss footwork toward ideal style range
            let byaw = atan2_u16(px - bx, pz - bz);
            if dist_mm > prof.ideal_range_mm + 450 {
                let spd = prof.footwork_speed_mm_tick + i32::from(bphase) * 8;
                bx = (bx + (sin_bps(byaw) * spd) / 10_000).clamp(-10_500, 10_500);
                bz = (bz + (cos_bps(byaw) * spd) / 10_000).clamp(-9_000, 9_000);
            }
            bcd = bcd.saturating_sub(1);
            if bcd == 0 && dist_mm <= prof.strike_reach_mm + 1_600 {
                let pat = bpat;
                bpat = bpat.wrapping_add(1);
                let jitter = (rng.stream(RngStreamId::Battle).next_u32() % 4) as u16;
                let spec = select_style_attack_spec(style, bphase, pat, jitter);
                domain.choreo.begin_move(spec.move_id, jitter);
                bperilous = spec.perilous;
                bwindup = spec.windup_ticks;
                brad = spec.radius_mm;
                let scaled = prof.base_attack_damage + i32::from(bphase - 1) * 35;
                bdmg = (scaled * i32::from(spec.damage_mult_bps)) / 10_000;
                if bchain == 0 {
                    bchain = spec.combo_chain_add;
                }
                if prof.grants_poise_hyper_armor && bphase >= 2 {
                    bsuper = 22;
                }
                domain.active_skill_id =
                    BossPhaseDomainState::encode_skill_id(style, bphase, spec.skill_slot);
                skill_slots_mask |= 1u8 << (spec.skill_slot % 4);
                if spec.triggers_time_freeze {
                    domain.trigger_sword_domain_freeze(64);
                }
                if spec.triggers_arena_shatter {
                    domain.arena_shatter_pulse_ticks = domain.arena_shatter_pulse_ticks.max(24);
                }
            }
        }

        // Player offense
        if hero_hp > 0 && bhp > 0 && dist_mm <= 4_600 && hit_cd == 0 {
            if bdeathblow > 0 {
                let phase_floor = if bphase < prof.max_phases {
                    if prof.max_phases == 3 {
                        if bphase == 1 {
                            (prof.base_hp * 2) / 3
                        } else {
                            prof.base_hp / 3
                        }
                    } else {
                        prof.base_hp / 2
                    }
                } else {
                    0
                };
                bhp = (bhp - 980).max(phase_floor);
                bpoise = prof.base_poise;
                bdeathblow = 0;
                bstagger = 22;
                hit_cd = 18;
            } else if skilled_act_bot && focus_bps >= 30_000 {
                focus_bps = 0;
                let smash = 420
                    + if domain.dilation_bps < NORMAL_TIME_DILATION_BPS {
                        140
                    } else {
                        0
                    };
                bhp = (bhp - smash).max(0);
                bpoise = (bpoise - 340).max(0);
                bsuper = 0;
                bwindup = 0;
                hit_cd = 20;
            } else if !skilled_act_bot || bwindup == 0 {
                let mut dmg = if skilled_act_bot { 96 } else { 62 };
                if bsuper > 0 {
                    dmg = (dmg * 75) / 100;
                }
                if skilled_act_bot && domain.dilation_bps < NORMAL_TIME_DILATION_BPS {
                    dmg = (dmg * 135) / 100;
                }
                bhp = (bhp - dmg).max(0);
                bpoise = (bpoise - (dmg / 2)).max(0);
                focus_bps = focus_bps.saturating_add(2_000).min(30_000);
                hit_cd = if skilled_act_bot { 14 } else { 19 };
            }

            if bpoise == 0 && bhp > 0 && bdeathblow == 0 {
                bdeathblow = 120;
                bstagger = 120;
                bwindup = 0;
                bperilous = PerilousKind::None;
            }

            // Phase escalation
            let target_phase = if prof.max_phases == 3 {
                if bhp * 3 <= prof.base_hp {
                    3
                } else if bhp * 3 <= prof.base_hp * 2 {
                    2
                } else {
                    1
                }
            } else if bhp * 2 <= prof.base_hp {
                2
            } else {
                1
            };
            if bhp > 0 && target_phase > bphase {
                bphase = target_phase;
                phases_reached = phases_reached.max(bphase);
                bpoise = prof.base_poise;
                bdeathblow = 0;
                bstagger = 16;
                domain.on_phase_shift(bphase);
            } else if bhp == 0 {
                domain.on_defeated();
            }
        }
    }

    let won = bhp == 0 && hero_hp > 0;
    let mut hb = StateHash::builder();
    hb.u8(style as u8)
        .u8(u8::from(skilled_act_bot))
        .u8(u8::from(won))
        .u32(ticks)
        .i32(bhp)
        .i32(hero_hp)
        .u32(deflects)
        .u32(perilous_counters)
        .u32(nine_breaks)
        .u8(phases_reached)
        .u8(peak_swords);
    domain.hash_into(&mut hb);

    StyleDuelTelemetry {
        style,
        novice_won: !skilled_act_bot && won,
        novice_ticks: if skilled_act_bot { 0 } else { ticks },
        skilled_won: skilled_act_bot && won,
        skilled_ticks: if skilled_act_bot { ticks } else { 0 },
        skilled_hp_left: hero_hp,
        skilled_deflects: deflects,
        skilled_perilous_counters: perilous_counters,
        skilled_nine_breaks: nine_breaks,
        peak_sword_intent_bps: peak_intent,
        peak_cancel_chain_mult: peak_mult,
        peak_mandala_swords: peak_swords,
        time_freeze_triggered: freeze_seen,
        dilation_triggered: dilation_seen,
        phases_reached,
        unique_skills_seen: skill_slots_mask.count_ones() as u8,
        state_hash: hb.finish(),
    }
}

/// Evaluates ALL 12 boss martial styles deterministically under Novice vs Skilled ACT bots.
pub fn evaluate_w22_boss_pantheon_critic() -> W22BossPantheonCriticReport {
    let mut style_duels = Vec::with_capacity(BOSS_STYLE_COUNT);
    let mut hb = StateHash::builder();
    let mut skilled_clears = 0usize;
    let mut novice_clears = 0usize;
    let mut dugu_ok = false;
    let mut jiansheng_ok = false;
    let mut novice_punished_apex = true;

    for style in BossMartialStyleId::ALL {
        let nov = simulate_boss_style_duel(style, false, 0x2200_1300);
        let sk = simulate_boss_style_duel(style, true, 0x2200_1300);
        let merged = StyleDuelTelemetry {
            style,
            novice_won: nov.novice_won,
            novice_ticks: nov.novice_ticks,
            skilled_won: sk.skilled_won,
            skilled_ticks: sk.skilled_ticks,
            skilled_hp_left: sk.skilled_hp_left,
            skilled_deflects: sk.skilled_deflects,
            skilled_perilous_counters: sk.skilled_perilous_counters,
            skilled_nine_breaks: sk.skilled_nine_breaks,
            peak_sword_intent_bps: sk.peak_sword_intent_bps,
            peak_cancel_chain_mult: sk.peak_cancel_chain_mult,
            peak_mandala_swords: sk.peak_mandala_swords,
            time_freeze_triggered: sk.time_freeze_triggered,
            dilation_triggered: sk.dilation_triggered,
            phases_reached: sk.phases_reached,
            unique_skills_seen: sk.unique_skills_seen,
            state_hash: sk.state_hash,
        };
        if merged.skilled_won {
            skilled_clears += 1;
        }
        if merged.novice_won {
            novice_clears += 1;
        }
        if matches!(
            style,
            BossMartialStyleId::DuguJiujian
                | BossMartialStyleId::Jiansheng
                | BossMartialStyleId::BawangKuangdao
                | BossMartialStyleId::BainiaoChaofengQiang
                | BossMartialStyleId::LeitingChui
        ) && merged.novice_won
        {
            novice_punished_apex = false;
        }
        if style == BossMartialStyleId::DuguJiujian {
            dugu_ok = merged.skilled_won
                && merged.skilled_nine_breaks >= 2
                && merged.peak_sword_intent_bps >= 5_000
                && merged.phases_reached >= 3;
        }
        if style == BossMartialStyleId::Jiansheng {
            jiansheng_ok = merged.skilled_won
                && merged.phases_reached >= 3
                && merged.peak_mandala_swords == JIANSHENG_MANDALA_SWORD_TOTAL
                && merged.time_freeze_triggered
                && merged.dilation_triggered;
        }
        hb.bytes(&merged.state_hash.0);
        style_duels.push(merged);
    }

    W22BossPantheonCriticReport {
        style_duels,
        skilled_clears,
        novice_clears,
        all_12_styles_skilled_cleared: skilled_clears == BOSS_STYLE_COUNT,
        novice_punished_on_apex_styles: novice_punished_apex,
        dugu_nine_break_verified: dugu_ok,
        jiansheng_64_sword_mandala_verified: jiansheng_ok,
        combined_hash: hb.finish(),
    }
}
