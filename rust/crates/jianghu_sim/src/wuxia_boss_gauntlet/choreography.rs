//! Wave-23 (`M131`, Track `W23-1`) — Anti-Slop Multi-Beat Boss Choreography, 24 Signature
//! Martial Moves & Physical Counter-Clash Recoil Engine (`十二绝学多段连招与拼刀硬直`).
//!
//! 100% pure fixed-point integer/bps simulation state:
//! - ZERO `f32`/`f64`, ZERO `.sqrt()`, ZERO `HashMap`/`HashSet`
//! - ZERO bytes added to the 100k `AgentStore` SoA arrays
//! - Deterministic `StateHash` across every beat transition, strike index, and clash bind
//! - Contract C API consumed directly by Stage-2 `W23-5` (`boss_signature_vfx.rs`, `vfx.rs`,
//!   `actors/battle_motion.rs`), `W23-6` (`showcase.rs`), and `W23-4` (`boss_anti_slop_audit.py`).

use jianghu_core::StateHasher;

use crate::sim::BossTelegraphShape;

use super::{BossMartialStyleId, PerilousKind};

/// Exact count of bespoke multi-beat martial moves across the 12-Style Pantheon (`2` per style).
pub const BOSS_SKILL_MOVE_COUNT: usize = 24;

/// Authoritative Wave-23 (`Contract C`) multi-beat boss choreography phase machine.
/// Drives distinct anticipation feints, weapon-true windup poses, multi-beat active strikes,
/// physical blade-lock `ClashBind -> GuardRecoil` stagger, phase awakenings & punish windows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BossChoreoBeat {
    #[default]
    Idle,
    ApproachFeint,
    WindupPose,
    ActiveStrikeBeat {
        idx: u8,
        total: u8,
    },
    ClashBind {
        ticks_left: u16,
    },
    GuardRecoil {
        ticks_left: u16,
    },
    PhaseShiftStance,
    RecoveryPunish,
}

impl BossChoreoBeat {
    /// Stable integer code (`0..=7`) for deterministic `StateHash`, telemetry JSONL & shader/rig sync.
    #[inline]
    pub const fn code(self) -> u8 {
        match self {
            Self::Idle => 0,
            Self::ApproachFeint => 1,
            Self::WindupPose => 2,
            Self::ActiveStrikeBeat { .. } => 3,
            Self::ClashBind { .. } => 4,
            Self::GuardRecoil { .. } => 5,
            Self::PhaseShiftStance => 6,
            Self::RecoveryPunish => 7,
        }
    }

    #[inline]
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Idle => "蓄势待发",
            Self::ApproachFeint => "身法虚晃",
            Self::WindupPose => "起势蓄锋",
            Self::ActiveStrikeBeat { .. } => "连招发劲",
            Self::ClashBind { .. } => "交锋拼刃",
            Self::GuardRecoil { .. } => "震退硬直",
            Self::PhaseShiftStance => "转境觉醒",
            Self::RecoveryPunish => "收招破绽",
        }
    }

    #[inline]
    pub const fn is_active_strike(self) -> bool {
        matches!(self, Self::ActiveStrikeBeat { .. })
    }

    #[inline]
    pub const fn is_clash_or_recoil(self) -> bool {
        matches!(self, Self::ClashBind { .. } | Self::GuardRecoil { .. })
    }

    #[inline]
    pub const fn is_punishable(self) -> bool {
        matches!(self, Self::GuardRecoil { .. } | Self::RecoveryPunish)
    }
}

/// Physical footwork choreography executed during `ApproachFeint` and `ActiveStrikeBeat`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum BossMoveFootworkKind {
    /// Aggressive forward lunge closing distance toward the hero.
    #[default]
    LungeForward = 0,
    /// Brief tactical backstep during `ApproachFeint` followed by high-velocity piercing lunge.
    BackstepThenLunge = 1,
    /// Lateral shadow-ink flank sidestep circling around the hero's guard line.
    BlinkFlankSide = 2,
    /// Heavy aerial leap / pole-vault slam descending onto target position.
    OverheadLeap = 3,
    /// Rooted sovereign domain stance unleashing ranged waves / 64-sword mandala volleys.
    AnchoredDomain = 4,
}

/// Twenty-four bespoke multi-beat martial moves (`2` per each of the `12` `BossMartialStyleId`
/// styles), guaranteeing ZERO copy-paste boss AI or generic fallback choreography!
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum BossSkillMoveId {
    // 0 — DuguJiujian (`独孤九剑`)
    #[default]
    DuguFeintPoJian = 0,
    DuguZongJueChain = 1,
    // 1 — Jiansheng (`剑庐剑圣`)
    JianshengQingyiCadence = 2,
    JianshengSixtyFourVolley = 3,
    // 2 — BawangKuangdao (`霸王狂刀`)
    BawangDelayedCleave = 4,
    BawangMoltenFissure = 5,
    // 3 — BainiaoChaofengQiang (`百鸟朝凤枪`)
    BainiaoFiveThrustFlurry = 6,
    BainiaoSpiralDrill = 7,
    // 4 — HanshuangTieshan (`寒霜折扇`)
    HanshuangGalePush = 8,
    HanshuangIceLanceFan = 9,
    // 5 — YingmeiShuangbi (`影魅双匕`)
    YingmeiInkBlinkFlank = 10,
    YingmeiTwinCrossCut = 11,
    // 6 — XiangmoTiegon (`降魔伏虎棍`)
    XiangmoPoleVaultSlam = 12,
    XiangmoVajraBellDome = 13,
    // 7 — LeitingChui (`雷霆重锤`)
    LeitingLeapQuake = 14,
    LeitingConcentricShock = 15,
    // 8 — XianglongTaijiZhang (`降龙太极掌`)
    XianglongDragonSpiral = 16,
    XianglongTaijiRepulse = 17,
    // 9 — LuoriChuanyunGong (`落日穿云箭`)
    LuoriBackflipVolley = 18,
    LuoriCloudPiercerShot = 19,
    // 10 — ChilianRuanbian (`赤练软鞭`)
    ChilianSnarePullCrack = 20,
    ChilianCoiledLashArc = 21,
    // 11 — TianmoBayinQin (`天魔八音琴`)
    TianmoThreeChordWall = 22,
    TianmoSoulShatterTide = 23,
}

impl BossSkillMoveId {
    pub const COUNT: usize = BOSS_SKILL_MOVE_COUNT;
    pub const ALL: [Self; Self::COUNT] = [
        Self::DuguFeintPoJian,
        Self::DuguZongJueChain,
        Self::JianshengQingyiCadence,
        Self::JianshengSixtyFourVolley,
        Self::BawangDelayedCleave,
        Self::BawangMoltenFissure,
        Self::BainiaoFiveThrustFlurry,
        Self::BainiaoSpiralDrill,
        Self::HanshuangGalePush,
        Self::HanshuangIceLanceFan,
        Self::YingmeiInkBlinkFlank,
        Self::YingmeiTwinCrossCut,
        Self::XiangmoPoleVaultSlam,
        Self::XiangmoVajraBellDome,
        Self::LeitingLeapQuake,
        Self::LeitingConcentricShock,
        Self::XianglongDragonSpiral,
        Self::XianglongTaijiRepulse,
        Self::LuoriBackflipVolley,
        Self::LuoriCloudPiercerShot,
        Self::ChilianSnarePullCrack,
        Self::ChilianCoiledLashArc,
        Self::TianmoThreeChordWall,
        Self::TianmoSoulShatterTide,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        if (v as usize) < Self::COUNT {
            Self::ALL[v as usize]
        } else {
            Self::DuguFeintPoJian
        }
    }

    #[inline]
    pub const fn index(self) -> usize {
        self as usize
    }

    #[inline]
    pub const fn spec(self) -> &'static BossMoveChoreoSpec {
        &BOSS_MOVE_CHOREO_SPECS[self.index()]
    }

    #[inline]
    pub const fn style(self) -> BossMartialStyleId {
        self.spec().style
    }

    /// Returns the exact pair of signature moves `[primary_move, apex_move]` owned by `style`.
    #[inline]
    pub const fn for_style(style: BossMartialStyleId) -> [Self; 2] {
        let base = style.index() * 2;
        [Self::ALL[base], Self::ALL[base + 1]]
    }

    /// Deterministically selects one of `style`'s two bespoke multi-beat moves for `(phase, pattern_cursor)`.
    #[inline]
    pub const fn select_for_style(
        style: BossMartialStyleId,
        phase: u8,
        pattern_cursor: u8,
    ) -> Self {
        let [m0, m1] = Self::for_style(style);
        let spec1 = m1.spec();
        if phase < spec1.min_phase {
            return m0;
        }
        // In Phase 3, Jiansheng prioritizes his 64-sword volley on alternating/crest beats!
        if matches!(style, BossMartialStyleId::Jiansheng)
            && phase >= 3
            && !pattern_cursor.is_multiple_of(2)
        {
            return m1;
        }
        if pattern_cursor.is_multiple_of(2) {
            m0
        } else {
            m1
        }
    }
}

/// Complete static multi-beat timing, telegraph shape, footwork & clash-recoil specification for one
/// of the 24 signature boss moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BossMoveChoreoSpec {
    pub id: BossSkillMoveId,
    pub style: BossMartialStyleId,
    pub title_zh: &'static str,
    pub min_phase: u8,
    pub telegraph_shape: BossTelegraphShape,
    pub perilous: PerilousKind,
    pub footwork: BossMoveFootworkKind,
    /// Anticipation / feint duration (`ticks` @ 60 Hz) preceding `WindupPose`.
    pub feint_ticks: u16,
    /// Primary telegraphed windup duration (`ticks` @ 60 Hz) before first active strike.
    pub windup_ticks: u16,
    /// Number of sequential active strike beats (`2..=5`) in this multi-beat choreography.
    pub strike_beats_total: u8,
    /// Cadence spacing (`ticks`) between consecutive beats of the sequence.
    pub inter_beat_ticks: u16,
    /// Clean recovery punish window (`ticks`) after the final strike beat completes.
    pub recovery_punish_ticks: u16,
    /// Physical blade-lock `ClashBind` hold (`6..=10` ticks) when countered by Deflect / Mikiri / 9-Break.
    pub clash_bind_ticks: u16,
    /// Subsequent weapon-recoil stagger (`18..=28` ticks) following `ClashBind`.
    pub guard_recoil_ticks: u16,
    pub strike_radius_mm: i32,
    pub lunge_mm: i32,
    pub damage_mult_bps: u16,
    pub triggers_time_freeze: bool,
    pub triggers_arena_shatter: bool,
    /// Number of floating Jian blades launched during sequential Phase-3 mandala volleys (`64` for Jiansheng P3, `0` otherwise).
    pub mandala_volley_swords: u8,
}

/// Authoritative 24-move multi-beat choreography table spanning all 12 styles and all 9 bespoke
/// Contract-C `BossTelegraphShape` variants (zero generic `Circle`/`Cone` fallbacks; zero Xiongba
/// `TriElementBurst` on `Jiansheng`!).
pub const BOSS_MOVE_CHOREO_SPECS: [BossMoveChoreoSpec; BOSS_SKILL_MOVE_COUNT] = [
    // 0: DuguJiujian — Move A: Feint-bait + dash-through `破剑式`
    BossMoveChoreoSpec {
        id: BossSkillMoveId::DuguFeintPoJian,
        style: BossMartialStyleId::DuguJiujian,
        title_zh: "破剑式 · 虚晃断锋",
        min_phase: 1,
        telegraph_shape: BossTelegraphShape::CalligraphyArc,
        perilous: PerilousKind::Thrust,
        footwork: BossMoveFootworkKind::BackstepThenLunge,
        feint_ticks: 10,
        windup_ticks: 22,
        strike_beats_total: 2,
        inter_beat_ticks: 11,
        recovery_punish_ticks: 18,
        clash_bind_ticks: 8,
        guard_recoil_ticks: 22,
        strike_radius_mm: 6_200,
        lunge_mm: 2_300,
        damage_mult_bps: 13_200,
        triggers_time_freeze: false,
        triggers_arena_shatter: false,
        mandala_volley_swords: 0,
    },
    // 1: DuguJiujian — Move B: 3-beat accelerating `总诀` counter-chain
    BossMoveChoreoSpec {
        id: BossSkillMoveId::DuguZongJueChain,
        style: BossMartialStyleId::DuguJiujian,
        title_zh: "总诀式 · 无招连破",
        min_phase: 2,
        telegraph_shape: BossTelegraphShape::CalligraphyArc,
        perilous: PerilousKind::Sweep,
        footwork: BossMoveFootworkKind::LungeForward,
        feint_ticks: 8,
        windup_ticks: 20,
        strike_beats_total: 3,
        inter_beat_ticks: 9,
        recovery_punish_ticks: 20,
        clash_bind_ticks: 9,
        guard_recoil_ticks: 24,
        strike_radius_mm: 6_000,
        lunge_mm: 1_800,
        damage_mult_bps: 13_800,
        triggers_time_freeze: false,
        triggers_arena_shatter: false,
        mandala_volley_swords: 0,
    },
    // 2: Jiansheng — Move A: 4-beat `情意七剑` poetic deflect cadence + P2 shock-step
    BossMoveChoreoSpec {
        id: BossSkillMoveId::JianshengQingyiCadence,
        style: BossMartialStyleId::Jiansheng,
        title_zh: "情意七剑 · 四连试锋",
        min_phase: 1,
        telegraph_shape: BossTelegraphShape::CalligraphyArc,
        perilous: PerilousKind::Thrust,
        footwork: BossMoveFootworkKind::LungeForward,
        feint_ticks: 9,
        windup_ticks: 21,
        strike_beats_total: 4,
        inter_beat_ticks: 10,
        recovery_punish_ticks: 20,
        clash_bind_ticks: 9,
        guard_recoil_ticks: 24,
        strike_radius_mm: 6_500,
        lunge_mm: 2_100,
        damage_mult_bps: 12_800,
        triggers_time_freeze: false,
        triggers_arena_shatter: true,
        mandala_volley_swords: 16,
    },
    // 3: Jiansheng — Move B: Phase-3 `剑二十三` 64-Sword sequential volley & convergence (ZERO Xiongba orb!)
    BossMoveChoreoSpec {
        id: BossSkillMoveId::JianshengSixtyFourVolley,
        style: BossMartialStyleId::Jiansheng,
        title_zh: "剑二十三 · 万剑归宗齐发",
        min_phase: 3,
        telegraph_shape: BossTelegraphShape::MandalaVolleyRing,
        perilous: PerilousKind::Sweep,
        footwork: BossMoveFootworkKind::AnchoredDomain,
        feint_ticks: 12,
        windup_ticks: 28,
        strike_beats_total: 3,
        inter_beat_ticks: 13,
        recovery_punish_ticks: 24,
        clash_bind_ticks: 10,
        guard_recoil_ticks: 26,
        strike_radius_mm: 7_600,
        lunge_mm: 950,
        damage_mult_bps: 14_600,
        triggers_time_freeze: true,
        triggers_arena_shatter: true,
        mandala_volley_swords: 64,
    },
    // 4: BawangKuangdao — Move A: Delayed heavy overhead -> ground-drag uppercut
    BossMoveChoreoSpec {
        id: BossSkillMoveId::BawangDelayedCleave,
        style: BossMartialStyleId::BawangKuangdao,
        title_zh: "霸王裂岳 · 蓄势重劈",
        min_phase: 1,
        telegraph_shape: BossTelegraphShape::EarthFissureLine,
        perilous: PerilousKind::Sweep,
        footwork: BossMoveFootworkKind::LungeForward,
        feint_ticks: 14,
        windup_ticks: 31,
        strike_beats_total: 2,
        inter_beat_ticks: 15,
        recovery_punish_ticks: 26,
        clash_bind_ticks: 10,
        guard_recoil_ticks: 28,
        strike_radius_mm: 6_400,
        lunge_mm: 1_900,
        damage_mult_bps: 14_400,
        triggers_time_freeze: false,
        triggers_arena_shatter: true,
        mandala_volley_swords: 0,
    },
    // 5: BawangKuangdao — Move B: Leap molten earth-fissure ridge
    BossMoveChoreoSpec {
        id: BossSkillMoveId::BawangMoltenFissure,
        style: BossMartialStyleId::BawangKuangdao,
        title_zh: "熔岩地裂 · 踏岳狂刀",
        min_phase: 2,
        telegraph_shape: BossTelegraphShape::EarthFissureLine,
        perilous: PerilousKind::Grab,
        footwork: BossMoveFootworkKind::OverheadLeap,
        feint_ticks: 11,
        windup_ticks: 33,
        strike_beats_total: 2,
        inter_beat_ticks: 14,
        recovery_punish_ticks: 28,
        clash_bind_ticks: 10,
        guard_recoil_ticks: 28,
        strike_radius_mm: 6_800,
        lunge_mm: 2_600,
        damage_mult_bps: 14_800,
        triggers_time_freeze: false,
        triggers_arena_shatter: true,
        mandala_volley_swords: 0,
    },
    // 6: BainiaoChaofengQiang — Move A: Backstep -> 5-thrust piercing flurry
    BossMoveChoreoSpec {
        id: BossSkillMoveId::BainiaoFiveThrustFlurry,
        style: BossMartialStyleId::BainiaoChaofengQiang,
        title_zh: "百鸟朝凤 · 退步五连刺",
        min_phase: 1,
        telegraph_shape: BossTelegraphShape::VortexDrillCone,
        perilous: PerilousKind::Thrust,
        footwork: BossMoveFootworkKind::BackstepThenLunge,
        feint_ticks: 10,
        windup_ticks: 23,
        strike_beats_total: 5,
        inter_beat_ticks: 8,
        recovery_punish_ticks: 22,
        clash_bind_ticks: 8,
        guard_recoil_ticks: 24,
        strike_radius_mm: 7_400,
        lunge_mm: 2_500,
        damage_mult_bps: 12_600,
        triggers_time_freeze: false,
        triggers_arena_shatter: false,
        mandala_volley_swords: 0,
    },
    // 7: BainiaoChaofengQiang — Move B: Helical spiral vortex drill lunge
    BossMoveChoreoSpec {
        id: BossSkillMoveId::BainiaoSpiralDrill,
        style: BossMartialStyleId::BainiaoChaofengQiang,
        title_zh: "龙凤螺旋 · 穿阵枪钻",
        min_phase: 2,
        telegraph_shape: BossTelegraphShape::VortexDrillCone,
        perilous: PerilousKind::Sweep,
        footwork: BossMoveFootworkKind::LungeForward,
        feint_ticks: 8,
        windup_ticks: 25,
        strike_beats_total: 2,
        inter_beat_ticks: 12,
        recovery_punish_ticks: 22,
        clash_bind_ticks: 9,
        guard_recoil_ticks: 24,
        strike_radius_mm: 7_600,
        lunge_mm: 2_800,
        damage_mult_bps: 13_800,
        triggers_time_freeze: false,
        triggers_arena_shatter: false,
        mandala_volley_swords: 0,
    },
    // 8: HanshuangTieshan — Move A: Whirlwind gale push sweep
    BossMoveChoreoSpec {
        id: BossSkillMoveId::HanshuangGalePush,
        style: BossMartialStyleId::HanshuangTieshan,
        title_zh: "寒霜铁扇 · 朔风推浪",
        min_phase: 1,
        telegraph_shape: BossTelegraphShape::CrystalFanVolley,
        perilous: PerilousKind::Sweep,
        footwork: BossMoveFootworkKind::BackstepThenLunge,
        feint_ticks: 9,
        windup_ticks: 24,
        strike_beats_total: 2,
        inter_beat_ticks: 11,
        recovery_punish_ticks: 18,
        clash_bind_ticks: 7,
        guard_recoil_ticks: 20,
        strike_radius_mm: 6_400,
        lunge_mm: 1_400,
        damage_mult_bps: 12_800,
        triggers_time_freeze: false,
        triggers_arena_shatter: false,
        mandala_volley_swords: 0,
    },
    // 9: HanshuangTieshan — Move B: 3-beat curved crystal ice-lance curtain volley
    BossMoveChoreoSpec {
        id: BossSkillMoveId::HanshuangIceLanceFan,
        style: BossMartialStyleId::HanshuangTieshan,
        title_zh: "冰凌扇幕 · 寒针齐发",
        min_phase: 2,
        telegraph_shape: BossTelegraphShape::CrystalFanVolley,
        perilous: PerilousKind::Thrust,
        footwork: BossMoveFootworkKind::AnchoredDomain,
        feint_ticks: 8,
        windup_ticks: 25,
        strike_beats_total: 3,
        inter_beat_ticks: 10,
        recovery_punish_ticks: 20,
        clash_bind_ticks: 7,
        guard_recoil_ticks: 22,
        strike_radius_mm: 7_200,
        lunge_mm: 1_100,
        damage_mult_bps: 13_400,
        triggers_time_freeze: false,
        triggers_arena_shatter: false,
        mandala_volley_swords: 0,
    },
    // 10: YingmeiShuangbi — Move A: Ink-vanish flank sidestep -> Cross-X slash
    BossMoveChoreoSpec {
        id: BossSkillMoveId::YingmeiInkBlinkFlank,
        style: BossMartialStyleId::YingmeiShuangbi,
        title_zh: "影魅瞬步 · 墨影十字斩",
        min_phase: 1,
        telegraph_shape: BossTelegraphShape::InkCrossFlank,
        perilous: PerilousKind::Thrust,
        footwork: BossMoveFootworkKind::BlinkFlankSide,
        feint_ticks: 7,
        windup_ticks: 19,
        strike_beats_total: 2,
        inter_beat_ticks: 9,
        recovery_punish_ticks: 16,
        clash_bind_ticks: 6,
        guard_recoil_ticks: 18,
        strike_radius_mm: 5_800,
        lunge_mm: 2_400,
        damage_mult_bps: 13_200,
        triggers_time_freeze: false,
        triggers_arena_shatter: false,
        mandala_volley_swords: 0,
    },
    // 11: YingmeiShuangbi — Move B: 3-beat rapid twin-dagger bleed cross
    BossMoveChoreoSpec {
        id: BossSkillMoveId::YingmeiTwinCrossCut,
        style: BossMartialStyleId::YingmeiShuangbi,
        title_zh: "鬼魅双匕 · 错影连剪",
        min_phase: 2,
        telegraph_shape: BossTelegraphShape::InkCrossFlank,
        perilous: PerilousKind::Sweep,
        footwork: BossMoveFootworkKind::BlinkFlankSide,
        feint_ticks: 6,
        windup_ticks: 18,
        strike_beats_total: 3,
        inter_beat_ticks: 8,
        recovery_punish_ticks: 17,
        clash_bind_ticks: 6,
        guard_recoil_ticks: 20,
        strike_radius_mm: 5_600,
        lunge_mm: 2_100,
        damage_mult_bps: 13_600,
        triggers_time_freeze: false,
        triggers_arena_shatter: false,
        mandala_volley_swords: 0,
    },
    // 12: XiangmoTiegon — Move A: Pole-vault overhead slam
    BossMoveChoreoSpec {
        id: BossSkillMoveId::XiangmoPoleVaultSlam,
        style: BossMartialStyleId::XiangmoTiegon,
        title_zh: "降魔撑棍 · 泰山压顶",
        min_phase: 1,
        telegraph_shape: BossTelegraphShape::VajraDomeWave,
        perilous: PerilousKind::Sweep,
        footwork: BossMoveFootworkKind::OverheadLeap,
        feint_ticks: 11,
        windup_ticks: 27,
        strike_beats_total: 2,
        inter_beat_ticks: 13,
        recovery_punish_ticks: 22,
        clash_bind_ticks: 9,
        guard_recoil_ticks: 24,
        strike_radius_mm: 6_400,
        lunge_mm: 2_200,
        damage_mult_bps: 13_600,
        triggers_time_freeze: false,
        triggers_arena_shatter: true,
        mandala_volley_swords: 0,
    },
    // 13: XiangmoTiegon — Move B: Bronze Vajra bell-dome deflect wave
    BossMoveChoreoSpec {
        id: BossSkillMoveId::XiangmoVajraBellDome,
        style: BossMartialStyleId::XiangmoTiegon,
        title_zh: "金刚伏魔 · 铜钟护震",
        min_phase: 2,
        telegraph_shape: BossTelegraphShape::VajraDomeWave,
        perilous: PerilousKind::Grab,
        footwork: BossMoveFootworkKind::AnchoredDomain,
        feint_ticks: 10,
        windup_ticks: 29,
        strike_beats_total: 2,
        inter_beat_ticks: 14,
        recovery_punish_ticks: 24,
        clash_bind_ticks: 9,
        guard_recoil_ticks: 24,
        strike_radius_mm: 6_800,
        lunge_mm: 1_200,
        damage_mult_bps: 14_000,
        triggers_time_freeze: false,
        triggers_arena_shatter: true,
        mandala_volley_swords: 0,
    },
    // 14: LeitingChui — Move A: Heavy leap seismic hammer crater
    BossMoveChoreoSpec {
        id: BossSkillMoveId::LeitingLeapQuake,
        style: BossMartialStyleId::LeitingChui,
        title_zh: "雷霆重锤 · 跃空裂地",
        min_phase: 1,
        telegraph_shape: BossTelegraphShape::EarthFissureLine,
        perilous: PerilousKind::Grab,
        footwork: BossMoveFootworkKind::OverheadLeap,
        feint_ticks: 13,
        windup_ticks: 32,
        strike_beats_total: 2,
        inter_beat_ticks: 16,
        recovery_punish_ticks: 28,
        clash_bind_ticks: 10,
        guard_recoil_ticks: 28,
        strike_radius_mm: 6_800,
        lunge_mm: 2_300,
        damage_mult_bps: 14_600,
        triggers_time_freeze: false,
        triggers_arena_shatter: true,
        mandala_volley_swords: 0,
    },
    // 15: LeitingChui — Move B: 3-beat concentric thunder shock rings
    BossMoveChoreoSpec {
        id: BossSkillMoveId::LeitingConcentricShock,
        style: BossMartialStyleId::LeitingChui,
        title_zh: "奔雷震岳 · 三叠雷环",
        min_phase: 2,
        telegraph_shape: BossTelegraphShape::VajraDomeWave,
        perilous: PerilousKind::Sweep,
        footwork: BossMoveFootworkKind::AnchoredDomain,
        feint_ticks: 12,
        windup_ticks: 30,
        strike_beats_total: 3,
        inter_beat_ticks: 14,
        recovery_punish_ticks: 26,
        clash_bind_ticks: 10,
        guard_recoil_ticks: 26,
        strike_radius_mm: 7_200,
        lunge_mm: 1_200,
        damage_mult_bps: 14_200,
        triggers_time_freeze: false,
        triggers_arena_shatter: true,
        mandala_volley_swords: 0,
    },
    // 16: XianglongTaijiZhang — Move A: Spiral golden-qi dragon wave palm
    BossMoveChoreoSpec {
        id: BossSkillMoveId::XianglongDragonSpiral,
        style: BossMartialStyleId::XianglongTaijiZhang,
        title_zh: "亢龙有悔 · 螺旋掌澜",
        min_phase: 1,
        telegraph_shape: BossTelegraphShape::CalligraphyArc,
        perilous: PerilousKind::Grab,
        footwork: BossMoveFootworkKind::LungeForward,
        feint_ticks: 10,
        windup_ticks: 26,
        strike_beats_total: 2,
        inter_beat_ticks: 12,
        recovery_punish_ticks: 21,
        clash_bind_ticks: 8,
        guard_recoil_ticks: 22,
        strike_radius_mm: 6_200,
        lunge_mm: 1_850,
        damage_mult_bps: 13_600,
        triggers_time_freeze: false,
        triggers_arena_shatter: false,
        mandala_volley_swords: 0,
    },
    // 17: XianglongTaijiZhang — Move B: Yin-Yang Taiji parry-repulse shock burst
    BossMoveChoreoSpec {
        id: BossSkillMoveId::XianglongTaijiRepulse,
        style: BossMartialStyleId::XianglongTaijiZhang,
        title_zh: "太极化劲 · 阴阳震退",
        min_phase: 2,
        telegraph_shape: BossTelegraphShape::VajraDomeWave,
        perilous: PerilousKind::Sweep,
        footwork: BossMoveFootworkKind::AnchoredDomain,
        feint_ticks: 9,
        windup_ticks: 24,
        strike_beats_total: 2,
        inter_beat_ticks: 12,
        recovery_punish_ticks: 20,
        clash_bind_ticks: 9,
        guard_recoil_ticks: 22,
        strike_radius_mm: 6_600,
        lunge_mm: 1_100,
        damage_mult_bps: 13_800,
        triggers_time_freeze: false,
        triggers_arena_shatter: false,
        mandala_volley_swords: 0,
    },
    // 18: LuoriChuanyunGong — Move A: Acrobatic backflip arrow volley fan
    BossMoveChoreoSpec {
        id: BossSkillMoveId::LuoriBackflipVolley,
        style: BossMartialStyleId::LuoriChuanyunGong,
        title_zh: "翻云回身 · 三连金羽雨",
        min_phase: 1,
        telegraph_shape: BossTelegraphShape::CrystalFanVolley,
        perilous: PerilousKind::Sweep,
        footwork: BossMoveFootworkKind::BackstepThenLunge,
        feint_ticks: 10,
        windup_ticks: 24,
        strike_beats_total: 3,
        inter_beat_ticks: 10,
        recovery_punish_ticks: 19,
        clash_bind_ticks: 7,
        guard_recoil_ticks: 20,
        strike_radius_mm: 8_200,
        lunge_mm: 1_200,
        damage_mult_bps: 12_800,
        triggers_time_freeze: false,
        triggers_arena_shatter: false,
        mandala_volley_swords: 0,
    },
    // 19: LuoriChuanyunGong — Move B: Piercing linear cloud-splitter qi-arrow
    BossMoveChoreoSpec {
        id: BossSkillMoveId::LuoriCloudPiercerShot,
        style: BossMartialStyleId::LuoriChuanyunGong,
        title_zh: "穿云追魂 · 贯日炽矢",
        min_phase: 2,
        telegraph_shape: BossTelegraphShape::EarthFissureLine,
        perilous: PerilousKind::Thrust,
        footwork: BossMoveFootworkKind::AnchoredDomain,
        feint_ticks: 9,
        windup_ticks: 27,
        strike_beats_total: 2,
        inter_beat_ticks: 12,
        recovery_punish_ticks: 21,
        clash_bind_ticks: 7,
        guard_recoil_ticks: 22,
        strike_radius_mm: 8_800,
        lunge_mm: 900,
        damage_mult_bps: 14_000,
        triggers_time_freeze: false,
        triggers_arena_shatter: false,
        mandala_volley_swords: 0,
    },
    // 20: ChilianRuanbian — Move A: Snare pull-in tether -> overhead whip crack
    BossMoveChoreoSpec {
        id: BossSkillMoveId::ChilianSnarePullCrack,
        style: BossMartialStyleId::ChilianRuanbian,
        title_zh: "缠龙绞索 · 拉擒裂鞭",
        min_phase: 1,
        telegraph_shape: BossTelegraphShape::WhipSnareTether,
        perilous: PerilousKind::Grab,
        footwork: BossMoveFootworkKind::BackstepThenLunge,
        feint_ticks: 9,
        windup_ticks: 25,
        strike_beats_total: 2,
        inter_beat_ticks: 12,
        recovery_punish_ticks: 20,
        clash_bind_ticks: 8,
        guard_recoil_ticks: 22,
        strike_radius_mm: 7_400,
        lunge_mm: 1_550,
        damage_mult_bps: 13_400,
        triggers_time_freeze: false,
        triggers_arena_shatter: false,
        mandala_volley_swords: 0,
    },
    // 21: ChilianRuanbian — Move B: 3-beat coiled crimson lash arc barrage
    BossMoveChoreoSpec {
        id: BossSkillMoveId::ChilianCoiledLashArc,
        style: BossMartialStyleId::ChilianRuanbian,
        title_zh: "赤练蛇骨 · 三叠长鞭",
        min_phase: 2,
        telegraph_shape: BossTelegraphShape::WhipSnareTether,
        perilous: PerilousKind::Sweep,
        footwork: BossMoveFootworkKind::LungeForward,
        feint_ticks: 8,
        windup_ticks: 23,
        strike_beats_total: 3,
        inter_beat_ticks: 10,
        recovery_punish_ticks: 20,
        clash_bind_ticks: 8,
        guard_recoil_ticks: 22,
        strike_radius_mm: 7_600,
        lunge_mm: 1_750,
        damage_mult_bps: 13_800,
        triggers_time_freeze: false,
        triggers_arena_shatter: false,
        mandala_volley_swords: 0,
    },
    // 22: TianmoBayinQin — Move A: 3-chord concentric ink-gold acoustic crescent wall
    BossMoveChoreoSpec {
        id: BossSkillMoveId::TianmoThreeChordWall,
        style: BossMartialStyleId::TianmoBayinQin,
        title_zh: "宫商裂帛 · 三弦墨音壁",
        min_phase: 1,
        telegraph_shape: BossTelegraphShape::SonicCrescentWall,
        perilous: PerilousKind::Sweep,
        footwork: BossMoveFootworkKind::AnchoredDomain,
        feint_ticks: 10,
        windup_ticks: 26,
        strike_beats_total: 3,
        inter_beat_ticks: 11,
        recovery_punish_ticks: 22,
        clash_bind_ticks: 8,
        guard_recoil_ticks: 22,
        strike_radius_mm: 7_800,
        lunge_mm: 900,
        damage_mult_bps: 13_400,
        triggers_time_freeze: false,
        triggers_arena_shatter: false,
        mandala_volley_swords: 0,
    },
    // 23: TianmoBayinQin — Move B: Resonant eight-tone soul-shatter tide
    BossMoveChoreoSpec {
        id: BossSkillMoveId::TianmoSoulShatterTide,
        style: BossMartialStyleId::TianmoBayinQin,
        title_zh: "天魔八音 · 共鸣碎魂潮",
        min_phase: 2,
        telegraph_shape: BossTelegraphShape::SonicCrescentWall,
        perilous: PerilousKind::Thrust,
        footwork: BossMoveFootworkKind::AnchoredDomain,
        feint_ticks: 11,
        windup_ticks: 29,
        strike_beats_total: 2,
        inter_beat_ticks: 13,
        recovery_punish_ticks: 24,
        clash_bind_ticks: 8,
        guard_recoil_ticks: 24,
        strike_radius_mm: 8_200,
        lunge_mm: 800,
        damage_mult_bps: 14_200,
        triggers_time_freeze: false,
        triggers_arena_shatter: false,
        mandala_volley_swords: 0,
    },
];

/// Deterministic transition event emitted by `BossChoreographyState::step_tick()`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChoreoTickTransition {
    #[default]
    None,
    FeintToWindup,
    ClashToRecoil,
    RecoilToRecovery,
    BeatCompleted,
}

/// Compact pure-integer choreography runtime state carried inside `BossPhaseDomainState`
/// (`0` bytes on `AgentStore`, bit-exact deterministic `StateHash`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BossChoreographyState {
    pub beat: BossChoreoBeat,
    pub active_move: BossSkillMoveId,
    pub beat_ticks_elapsed: u16,
    pub beat_ticks_total: u16,
    pub current_strike_idx: u8,
    pub total_strike_beats: u8,
    pub telegraph_shape: BossTelegraphShape,
    pub clash_sparks_count: u16,
    pub recoil_pending_ticks: u16,
    /// `Jiansheng` Phase-3 sequential 64-sword launch wave (`0` = inactive, `1` = Inner 16,
    /// `2` = Middle 20, `3` = Outer 28, `4` = All-64 Spiral Convergence!).
    pub volley_wave_index: u8,
    /// Bitmask (`0..24`) of distinct `BossSkillMoveId` moves executed during this duel.
    pub moves_executed_mask: u32,
    pub transitions_total: u32,
}

impl Default for BossChoreographyState {
    fn default() -> Self {
        Self::new_for_style(BossMartialStyleId::DuguJiujian)
    }
}

impl BossChoreographyState {
    #[inline]
    pub const fn new_for_style(style: BossMartialStyleId) -> Self {
        let first_move = BossSkillMoveId::for_style(style)[0];
        let spec = first_move.spec();
        Self {
            beat: BossChoreoBeat::Idle,
            active_move: first_move,
            beat_ticks_elapsed: 0,
            beat_ticks_total: 0,
            current_strike_idx: 0,
            total_strike_beats: spec.strike_beats_total,
            telegraph_shape: spec.telegraph_shape,
            clash_sparks_count: 0,
            recoil_pending_ticks: 0,
            volley_wave_index: 0,
            moves_executed_mask: 0,
            transitions_total: 0,
        }
    }

    #[inline]
    pub fn reset_for_style(&mut self, style: BossMartialStyleId) {
        *self = Self::new_for_style(style);
    }

    /// Starts a bespoke multi-beat martial move from `ApproachFeint` (or `WindupPose` if `feint == 0`).
    pub fn begin_move(&mut self, move_id: BossSkillMoveId, jitter_ticks: u16) {
        let spec = move_id.spec();
        self.active_move = move_id;
        self.telegraph_shape = spec.telegraph_shape;
        self.current_strike_idx = 0;
        self.total_strike_beats = spec.strike_beats_total.max(1);
        self.beat_ticks_elapsed = 0;
        self.moves_executed_mask |= 1u32 << (move_id.index() as u32);
        self.transitions_total = self.transitions_total.saturating_add(1);
        if spec.feint_ticks > 0 {
            self.beat = BossChoreoBeat::ApproachFeint;
            self.beat_ticks_total = spec.feint_ticks;
        } else {
            self.beat = BossChoreoBeat::WindupPose;
            self.beat_ticks_total = spec.windup_ticks.saturating_add(jitter_ticks);
        }
        if matches!(move_id, BossSkillMoveId::JianshengSixtyFourVolley) {
            self.volley_wave_index = 1;
        }
    }

    /// Transitions directly into `WindupPose` for an active strike beat (e.g., follow-up combo beat).
    #[inline]
    pub fn enter_windup_pose(&mut self, windup_ticks: u16, strike_idx: u8) {
        self.beat = BossChoreoBeat::WindupPose;
        self.beat_ticks_elapsed = 0;
        self.beat_ticks_total = windup_ticks.max(1);
        self.current_strike_idx = strike_idx;
        self.transitions_total = self.transitions_total.saturating_add(1);
    }

    /// Fires active strike beat `idx` (`0..total`) and holds the follow-through pose for `hold_ticks`.
    #[inline]
    pub fn enter_active_strike_beat(&mut self, idx: u8, total: u8, hold_ticks: u16) {
        let clamped_total = total.max(1);
        let clamped_idx = idx.min(clamped_total.saturating_sub(1));
        self.beat = BossChoreoBeat::ActiveStrikeBeat {
            idx: clamped_idx,
            total: clamped_total,
        };
        self.current_strike_idx = clamped_idx;
        self.total_strike_beats = clamped_total;
        self.beat_ticks_elapsed = 0;
        self.beat_ticks_total = hold_ticks.max(4);
        self.transitions_total = self.transitions_total.saturating_add(1);
        if matches!(self.active_move, BossSkillMoveId::JianshengSixtyFourVolley) {
            self.volley_wave_index = (clamped_idx.saturating_add(2)).min(4);
        }
    }

    /// Triggers visceral physical blade-lock `ClashBind` on Deflect / Mikiri / Vault / 9-Break,
    /// automatically chaining into `GuardRecoil` stagger -> `RecoveryPunish`!
    #[inline]
    pub fn enter_clash_bind(&mut self, bind_ticks: u16, recoil_ticks: u16) {
        let bt = bind_ticks.clamp(4, 14);
        self.beat = BossChoreoBeat::ClashBind { ticks_left: bt };
        self.beat_ticks_elapsed = 0;
        self.beat_ticks_total = bt;
        self.recoil_pending_ticks = recoil_ticks.max(10);
        self.clash_sparks_count = self.clash_sparks_count.saturating_add(1);
        self.transitions_total = self.transitions_total.saturating_add(1);
    }

    /// Enters ceremonial `PhaseShiftStance` upon crossing a multi-phase HP threshold (`P1 -> P2 -> P3`).
    #[inline]
    pub fn enter_phase_shift(&mut self, duration_ticks: u16) {
        self.beat = BossChoreoBeat::PhaseShiftStance;
        self.beat_ticks_elapsed = 0;
        self.beat_ticks_total = duration_ticks.max(12);
        self.recoil_pending_ticks = 0;
        self.transitions_total = self.transitions_total.saturating_add(1);
    }

    /// Enters `RecoveryPunish` after a full multi-beat sequence finishes cleanly.
    #[inline]
    pub fn enter_recovery_punish(&mut self, duration_ticks: u16) {
        self.beat = BossChoreoBeat::RecoveryPunish;
        self.beat_ticks_elapsed = 0;
        self.beat_ticks_total = duration_ticks.max(8);
        self.transitions_total = self.transitions_total.saturating_add(1);
    }

    /// Smooth integer progress (`0..=10_000` bps) within the current `BossChoreoBeat`.
    #[inline]
    pub const fn beat_progress_bps(&self) -> u16 {
        if self.beat_ticks_total == 0 {
            return 0;
        }
        let num = (self.beat_ticks_elapsed as u32) * 10_000;
        let pct = num / (self.beat_ticks_total as u32);
        if pct > 10_000 { 10_000 } else { pct as u16 }
    }

    /// Advances the choreography beat clock by 1 deterministic 60 Hz tick.
    pub fn step_tick(&mut self) -> ChoreoTickTransition {
        match self.beat {
            BossChoreoBeat::Idle => ChoreoTickTransition::None,
            BossChoreoBeat::ApproachFeint => {
                self.beat_ticks_elapsed = self.beat_ticks_elapsed.saturating_add(1);
                if self.beat_ticks_elapsed >= self.beat_ticks_total {
                    let spec = self.active_move.spec();
                    self.beat = BossChoreoBeat::WindupPose;
                    self.beat_ticks_elapsed = 0;
                    self.beat_ticks_total = spec.windup_ticks.max(1);
                    self.transitions_total = self.transitions_total.saturating_add(1);
                    return ChoreoTickTransition::FeintToWindup;
                }
                ChoreoTickTransition::None
            }
            BossChoreoBeat::WindupPose => {
                self.beat_ticks_elapsed = self
                    .beat_ticks_elapsed
                    .saturating_add(1)
                    .min(self.beat_ticks_total);
                ChoreoTickTransition::None
            }
            BossChoreoBeat::ClashBind { ticks_left } => {
                self.beat_ticks_elapsed = self.beat_ticks_elapsed.saturating_add(1);
                let next = ticks_left.saturating_sub(1);
                if next == 0 {
                    let rt = self.recoil_pending_ticks.max(12);
                    self.recoil_pending_ticks = 0;
                    self.beat = BossChoreoBeat::GuardRecoil { ticks_left: rt };
                    self.beat_ticks_elapsed = 0;
                    self.beat_ticks_total = rt;
                    self.transitions_total = self.transitions_total.saturating_add(1);
                    return ChoreoTickTransition::ClashToRecoil;
                }
                self.beat = BossChoreoBeat::ClashBind { ticks_left: next };
                ChoreoTickTransition::None
            }
            BossChoreoBeat::GuardRecoil { ticks_left } => {
                self.beat_ticks_elapsed = self.beat_ticks_elapsed.saturating_add(1);
                let next = ticks_left.saturating_sub(1);
                if next == 0 {
                    self.beat = BossChoreoBeat::RecoveryPunish;
                    self.beat_ticks_elapsed = 0;
                    self.beat_ticks_total = 10;
                    self.transitions_total = self.transitions_total.saturating_add(1);
                    return ChoreoTickTransition::RecoilToRecovery;
                }
                self.beat = BossChoreoBeat::GuardRecoil { ticks_left: next };
                ChoreoTickTransition::None
            }
            BossChoreoBeat::ActiveStrikeBeat { idx, total } => {
                self.beat_ticks_elapsed = self.beat_ticks_elapsed.saturating_add(1);
                if self.beat_ticks_elapsed >= self.beat_ticks_total {
                    if idx.saturating_add(1) >= total {
                        let rec = self.active_move.spec().recovery_punish_ticks.max(10);
                        self.beat = BossChoreoBeat::RecoveryPunish;
                        self.beat_ticks_elapsed = 0;
                        self.beat_ticks_total = rec;
                    } else {
                        self.beat = BossChoreoBeat::Idle;
                        self.beat_ticks_elapsed = 0;
                        self.beat_ticks_total = 0;
                    }
                    self.transitions_total = self.transitions_total.saturating_add(1);
                    return ChoreoTickTransition::BeatCompleted;
                }
                ChoreoTickTransition::None
            }
            BossChoreoBeat::PhaseShiftStance | BossChoreoBeat::RecoveryPunish => {
                self.beat_ticks_elapsed = self.beat_ticks_elapsed.saturating_add(1);
                if self.beat_ticks_elapsed >= self.beat_ticks_total {
                    self.beat = BossChoreoBeat::Idle;
                    self.beat_ticks_elapsed = 0;
                    self.beat_ticks_total = 0;
                    self.transitions_total = self.transitions_total.saturating_add(1);
                    return ChoreoTickTransition::BeatCompleted;
                }
                ChoreoTickTransition::None
            }
        }
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.beat.code())
            .u8(self.active_move as u8)
            .u32(u32::from(self.beat_ticks_elapsed))
            .u32(u32::from(self.beat_ticks_total))
            .u8(self.current_strike_idx)
            .u8(self.total_strike_beats)
            .u8(self.telegraph_shape.shape_code())
            .u32(u32::from(self.clash_sparks_count))
            .u8(self.volley_wave_index)
            .u32(self.moves_executed_mask)
            .u32(self.transitions_total);
    }
}

/// Read-only Wave-23 (`Contract C`) client/QA choreography telemetry snapshot exported by
/// `WuxiaBossGauntletState::active_choreography_snapshot()` and
/// `SimWorld::active_boss_choreography_snapshot()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BossChoreographySnapshot {
    pub style_id: BossMartialStyleId,
    pub beat: BossChoreoBeat,
    pub active_move: BossSkillMoveId,
    pub telegraph_shape: BossTelegraphShape,
    /// Normalized integer progress (`0..=10_000` bps) inside `beat`.
    pub beat_progress_bps: u16,
    pub strike_idx: u8,
    pub strike_total: u8,
    pub clash_bind_ticks_left: u16,
    pub guard_recoil_ticks_left: u16,
    /// Sequential `Jiansheng` Phase-3 64-sword volley wave (`0..=4`).
    pub volley_wave_index: u8,
    pub mandala_active_swords: u8,
    pub time_freeze_ticks: u16,
    pub dilation_bps: u16,
    pub clash_sparks_count: u16,
    pub moves_executed_mask: u32,
    pub transitions_total: u32,
    pub title_zh: &'static str,
}
