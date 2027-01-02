//! M57: Deterministic Sacred Mountain Menpai Boss Sparring Trials (`名山掌门论剑试炼`).
//!
//! Two legendary Northern Song grandmasters stand watch atop the two M54 sacred summits:
//! - **Huashan Sword-Saint (`风清玄 · 华山剑圣`)** at `华山绝顶` (`32.0 m`, `-202, 127.5`):
//!   Wind-aware aerial swordsmanship, `1,850 HP`, `520 Poise`, 2 phases (`独孤破剑环` / `苍龙断云斩`).
//! - **Emei Cloud-Sea Abbot (`灭绝静慧 · 峨眉宗师`)** at `峨眉金顶` (`36.0 m`, `+201, 126.5`):
//!   Golden-lotus solar radiance & frost sword arrays, `1,920 HP`, `540 Poise`, 2 phases (`佛光普照印` / `峨眉九阳剑阵`).
//!
//! Pure fixed-point integer/bps simulation — zero floats in state, zero scene-tree dependencies,
//! safe summit arena clamping (zero cheap cliff knock-offs), and `+55%` aerial *Qinggong* counter bonus.

use jianghu_core::{StateHash, StateHasher, atan2_u16, cos_bps, sin_bps};

use crate::sim::BossTelegraphShape;
use crate::wuxia_boss_gauntlet::boss_styles::{
    BossMartialStyleId, BossPhaseDomainState, BossSignatureVfxKind, BossStyleProfile,
    FormaSwatchPalette, NineBreakKind,
};

/// Reserved `SimBossTelegraph::caster_idx` base for Sacred Mountain Grandmasters
/// (distinct from Tier 0 indices and `TOMB_BOSS_CASTER_ID = u32::MAX - 1`).
pub const MOUNTAIN_BOSS_CASTER_BASE: u32 = u32::MAX - 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MountainBossKind {
    HuashanSwordSaint = 0,
    EmeiGoldenAbbot = 1,
    ShaolinVajraAbbot = 2,
}

impl MountainBossKind {
    pub const ALL: [Self; 3] = [
        Self::HuashanSwordSaint,
        Self::EmeiGoldenAbbot,
        Self::ShaolinVajraAbbot,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::HuashanSwordSaint,
            1 => Self::EmeiGoldenAbbot,
            _ => Self::ShaolinVajraAbbot,
        }
    }

    #[inline]
    pub const fn index(self) -> usize {
        self as usize
    }

    #[inline]
    pub const fn caster_id(self) -> u32 {
        MOUNTAIN_BOSS_CASTER_BASE + (self as u32)
    }

    #[inline]
    pub const fn from_caster_id(caster_idx: u32) -> Option<Self> {
        if caster_idx == MOUNTAIN_BOSS_CASTER_BASE {
            Some(Self::HuashanSwordSaint)
        } else if caster_idx == MOUNTAIN_BOSS_CASTER_BASE + 1 {
            Some(Self::EmeiGoldenAbbot)
        } else if caster_idx == MOUNTAIN_BOSS_CASTER_BASE + 2 {
            Some(Self::ShaolinVajraAbbot)
        } else {
            None
        }
    }

    #[inline]
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::HuashanSwordSaint => "风清玄 · 华山剑圣",
            Self::EmeiGoldenAbbot => "灭绝静慧 · 峨眉宗师",
            Self::ShaolinVajraAbbot => "玄慈方丈 · 少林金身",
        }
    }

    #[inline]
    pub const fn role_zh(self) -> &'static str {
        match self {
            Self::HuashanSwordSaint => "华山绝顶论剑 · 弱点：轻功凌空破剑 (+55%)",
            Self::EmeiGoldenAbbot => "峨眉金顶问禅 · 弱点：御风凌空破印 (+55%)",
            Self::ShaolinVajraAbbot => "嵩山少林禅武 · 弱点：腾空破金刚罩 (+55%)",
        }
    }

    #[inline]
    pub const fn relic_name_zh(self) -> &'static str {
        match self {
            Self::HuashanSwordSaint => "独孤无锋剑谱",
            Self::EmeiGoldenAbbot => "倚天青霜剑诀",
            Self::ShaolinVajraAbbot => "易筋洗髓经卷",
        }
    }

    /// Resting summit sanctuary coordinates `(x_mm, z_mm, elevation_mm)`.
    #[inline]
    pub const fn home_mm(self) -> (i32, i32, i32) {
        match self {
            Self::HuashanSwordSaint => (-202_000, 128_200, 32_000),
            Self::EmeiGoldenAbbot => (201_000, 127_000, 36_000),
            Self::ShaolinVajraAbbot => (-208_000, -197_600, 26_000),
        }
    }

    /// Safe flat summit plaza bounds `(min_x, max_x, min_z, max_z)` in mm so grandmasters
    /// never clip into sanctuary halls or fall off cliff edges during intense sparring.
    #[inline]
    pub const fn arena_bounds_mm(self) -> (i32, i32, i32, i32) {
        match self {
            Self::HuashanSwordSaint => (-213_000, -191_000, 121_200, 132_600),
            Self::EmeiGoldenAbbot => (191_000, 211_000, 122_400, 131_200),
            Self::ShaolinVajraAbbot => (-219_500, -196_500, -199_400, -194_800),
        }
    }

    #[inline]
    pub const fn max_hp(self) -> i32 {
        match self {
            Self::HuashanSwordSaint => 1_850,
            Self::EmeiGoldenAbbot => 1_920,
            Self::ShaolinVajraAbbot => 2_100,
        }
    }

    #[inline]
    pub const fn max_poise(self) -> i32 {
        match self {
            Self::HuashanSwordSaint => 520,
            Self::EmeiGoldenAbbot => 540,
            Self::ShaolinVajraAbbot => 620,
        }
    }

    #[inline]
    pub const fn reward_copper(self) -> u32 {
        match self {
            Self::HuashanSwordSaint => 2_400,
            Self::EmeiGoldenAbbot => 2_600,
            Self::ShaolinVajraAbbot => 2_800,
        }
    }

    #[inline]
    pub const fn phase1_cast_zh(self) -> &'static str {
        match self {
            Self::HuashanSwordSaint => "独孤破剑环",
            Self::EmeiGoldenAbbot => "佛光普照印",
            Self::ShaolinVajraAbbot => "金刚伏魔圈",
        }
    }

    #[inline]
    pub const fn phase2_cast_zh(self) -> &'static str {
        match self {
            Self::HuashanSwordSaint => "苍龙断云斩",
            Self::EmeiGoldenAbbot => "峨眉九阳剑阵",
            Self::ShaolinVajraAbbot => "大威天龙佛掌",
        }
    }

    #[inline]
    pub const fn accent_rgb(self) -> [f32; 3] {
        match self {
            Self::HuashanSwordSaint => [0.36, 0.86, 0.98],
            Self::EmeiGoldenAbbot => [1.0, 0.82, 0.34],
            Self::ShaolinVajraAbbot => [1.0, 0.64, 0.16],
        }
    }

    /// Maps each Sacred Mountain Grandmaster onto a distinct Wave-22 Pantheon martial style.
    #[inline]
    pub const fn martial_style(self) -> BossMartialStyleId {
        match self {
            Self::HuashanSwordSaint => BossMartialStyleId::DuguJiujian,
            Self::EmeiGoldenAbbot => BossMartialStyleId::TianmoBayinQin,
            Self::ShaolinVajraAbbot => BossMartialStyleId::XiangmoTiegon,
        }
    }

    #[inline]
    pub const fn style_profile(self) -> &'static BossStyleProfile {
        self.martial_style().profile()
    }

    #[inline]
    pub const fn signature_vfx(self) -> BossSignatureVfxKind {
        self.style_profile().signature_vfx
    }

    #[inline]
    pub const fn forma_palette(self) -> FormaSwatchPalette {
        self.style_profile().palette
    }

    #[inline]
    pub const fn preferred_nine_break(self) -> NineBreakKind {
        self.style_profile().preferred_nine_break
    }
}

/// Deterministic live state of a single Sacred Mountain Grandmaster.
#[derive(Clone, Copy, Debug)]
pub struct MountainBossLive {
    pub kind: MountainBossKind,
    pub x_mm: i32,
    pub z_mm: i32,
    pub elevation_mm: i32,
    pub yaw_u16: u16,
    pub hp: i32,
    pub max_hp: i32,
    pub poise: i32,
    pub max_poise: i32,
    pub phase: u8,
    pub sparring_active: bool,
    pub attack_cd_ticks: u16,
    pub stagger_ticks: u16,
    pub hit_flash_ticks: u8,
    pub cast_anim_ticks: u8,
    pub anim_phase_u16: u16,
    pub clears: u32,
    pub aerial_hits_taken: u32,
    /// Wave-22 read-only phase-pip / `剑意` / skill-ID telemetry bound to this grandmaster's style.
    pub domain: BossPhaseDomainState,
}

impl MountainBossLive {
    pub const fn new(kind: MountainBossKind) -> Self {
        let (x_mm, z_mm, elevation_mm) = kind.home_mm();
        Self {
            kind,
            x_mm,
            z_mm,
            elevation_mm,
            yaw_u16: 49_152, // Facing south (`-Z`) toward ascending pilgrims
            hp: kind.max_hp(),
            max_hp: kind.max_hp(),
            poise: kind.max_poise(),
            max_poise: kind.max_poise(),
            phase: 1,
            sparring_active: false,
            attack_cd_ticks: 0,
            stagger_ticks: 0,
            hit_flash_ticks: 0,
            cast_anim_ticks: 0,
            anim_phase_u16: 0,
            clears: 0,
            aerial_hits_taken: 0,
            domain: BossPhaseDomainState::new_for_style(kind.martial_style(), 2),
        }
    }

    pub fn reset_for_spar(&mut self) {
        let (hx, hz, hy) = self.kind.home_mm();
        self.x_mm = hx;
        self.z_mm = hz;
        self.elevation_mm = hy;
        self.yaw_u16 = 49_152;
        self.hp = self.max_hp;
        self.poise = self.max_poise;
        self.phase = 1;
        self.sparring_active = true;
        // Prompt opening telegraph so players & showcases engage immediately
        self.attack_cd_ticks = 14;
        self.stagger_ticks = 0;
        self.hit_flash_ticks = 0;
        self.cast_anim_ticks = 22;
        self.domain.reset_for_duel(self.kind.martial_style(), 2);
    }

    #[inline]
    pub const fn domain_state(&self) -> BossPhaseDomainState {
        self.domain
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.kind as u8)
            .i32(self.x_mm)
            .i32(self.z_mm)
            .i32(self.elevation_mm)
            .u32(u32::from(self.yaw_u16))
            .i32(self.hp)
            .i32(self.poise)
            .u8(self.phase)
            .u8(u8::from(self.sparring_active))
            .u32(self.clears)
            .u32(self.aerial_hits_taken);
        self.domain.hash_into(h);
    }
}

/// Ordered ground/summit telegraph request emitted by a grandmaster during `step_tick`.
#[derive(Clone, Copy, Debug)]
pub struct MountainTelegraphOrder {
    pub caster_idx: u32,
    pub shape: BossTelegraphShape,
    pub x_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
    pub radius_mm: i32,
    pub windup_ticks: u16,
    pub damage: i32,
    pub enraged: bool,
    pub is_palace_frost: bool,
    pub is_fortress_gold: bool,
    pub title_zh: &'static str,
}

#[derive(Clone, Debug, Default)]
pub struct MountainTrialStepOut {
    pub spawn_telegraph: Option<MountainTelegraphOrder>,
    pub log: Option<(String, [f32; 3])>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MountainTrialHitOut {
    pub hit_boss: Option<MountainBossKind>,
    pub dealt_damage: i32,
    pub aerial_bonus: bool,
    pub poise_broken: bool,
    pub phase2_triggered: bool,
    pub trial_cleared: bool,
    pub reward_copper: u32,
    pub boss_x_mm: i32,
    pub boss_y_mm: i32,
    pub boss_z_mm: i32,
}

#[derive(Clone, Debug)]
pub struct MountainTrialState {
    pub bosses: [MountainBossLive; 3],
    pub active_trial: Option<MountainBossKind>,
    pub total_clears: u32,
    pub aerial_counters_landed: u32,
    pub parries_landed: u32,
}

impl Default for MountainTrialState {
    fn default() -> Self {
        Self::new()
    }
}

impl MountainTrialState {
    pub const fn new() -> Self {
        Self {
            bosses: [
                MountainBossLive::new(MountainBossKind::HuashanSwordSaint),
                MountainBossLive::new(MountainBossKind::EmeiGoldenAbbot),
                MountainBossLive::new(MountainBossKind::ShaolinVajraAbbot),
            ],
            active_trial: None,
            total_clears: 0,
            aerial_counters_landed: 0,
            parries_landed: 0,
        }
    }

    #[inline]
    pub fn active_boss(&self) -> Option<&MountainBossLive> {
        self.active_trial.map(|k| &self.bosses[k.index()])
    }

    /// Read-only Wave-22 style domain state of the active Sacred Mountain Grandmaster.
    #[inline]
    pub fn active_domain_state(&self) -> Option<BossPhaseDomainState> {
        self.active_boss().map(|b| b.domain)
    }

    /// Initiate (or restart) an honorable martial sparring trial against a sacred mountain grandmaster.
    pub fn start_trial(&mut self, kind: MountainBossKind) -> (String, [f32; 3]) {
        for b in &mut self.bosses {
            b.sparring_active = false;
        }
        let b = &mut self.bosses[kind.index()];
        b.reset_for_spar();
        self.active_trial = Some(kind);
        (
            format!(
                "【名山论剑】向「{}」请教高招！（{}）",
                kind.name_zh(),
                kind.role_zh()
            ),
            kind.accent_rgb(),
        )
    }

    /// Player presses Interact (`KeyV`) near a sacred summit sanctuary grandmaster (`<= 6.5 m`).
    pub fn try_challenge_nearby(
        &mut self,
        px_mm: i32,
        pz_mm: i32,
        p_elev_mm: i32,
    ) -> Option<(MountainBossKind, String, [f32; 3])> {
        let kind = self.challenge_at(px_mm, pz_mm, p_elev_mm)?;
        let (msg, rgb) = self.start_trial(kind);
        Some((kind, msg, rgb))
    }

    pub(crate) fn challenge_at(
        &self,
        px_mm: i32,
        pz_mm: i32,
        p_elev_mm: i32,
    ) -> Option<MountainBossKind> {
        for kind in MountainBossKind::ALL {
            let b = self.bosses[kind.index()];
            if b.sparring_active {
                continue;
            }
            if (p_elev_mm - b.elevation_mm).abs() > 4_500 {
                continue;
            }
            let dx = i64::from(px_mm - b.x_mm);
            let dz = i64::from(pz_mm - b.z_mm);
            if dx * dx + dz * dz <= 6_500i64 * 6_500i64 {
                return Some(kind);
            }
        }
        None
    }

    /// Advance summit grandmasters deterministically by 1 sim tick (60 Hz).
    pub fn step_tick(
        &mut self,
        tick: u64,
        px_mm: i32,
        pz_mm: i32,
        p_elev_mm: i32,
        has_active_telegraph: bool,
        weather_wind_bps: u16,
    ) -> MountainTrialStepOut {
        let mut out = MountainTrialStepOut::default();
        for b in &mut self.bosses {
            b.hit_flash_ticks = b.hit_flash_ticks.saturating_sub(1);
            b.cast_anim_ticks = b.cast_anim_ticks.saturating_sub(1);
            b.anim_phase_u16 =
                b.anim_phase_u16
                    .wrapping_add(if b.sparring_active { 620 } else { 240 });
            if !b.sparring_active {
                // Serene summit meditation posture gently faces approaching visitors within 14 m
                let dx = i64::from(px_mm - b.x_mm);
                let dz = i64::from(pz_mm - b.z_mm);
                if (p_elev_mm - b.elevation_mm).abs() <= 5_000
                    && dx * dx + dz * dz <= 14_000i64 * 14_000i64
                {
                    b.yaw_u16 = atan2_u16(pz_mm - b.z_mm, px_mm - b.x_mm);
                }
                continue;
            }
        }

        let Some(active_kind) = self.active_trial else {
            return out;
        };
        let b = &mut self.bosses[active_kind.index()];
        b.domain.step_tick(b.phase, ((tick / 45) % 4) as u8);
        let dx_p = px_mm - b.x_mm;
        let dz_p = pz_mm - b.z_mm;
        let d2_p = i64::from(dx_p) * i64::from(dx_p) + i64::from(dz_p) * i64::from(dz_p);

        // If hero departs the summit sanctuary (> 28 m or > 6 m altitude tier change), disengage cleanly.
        if d2_p > 28_000i64 * 28_000i64 || (p_elev_mm - b.elevation_mm).abs() > 6_000 {
            b.sparring_active = false;
            let (hx, hz, hy) = active_kind.home_mm();
            b.x_mm = hx;
            b.z_mm = hz;
            b.elevation_mm = hy;
            self.active_trial = None;
            out.log = Some((
                format!(
                    "【名山论剑】暂辞「{}」，改日再续剑约。",
                    active_kind.name_zh()
                ),
                [0.78, 0.84, 0.90],
            ));
            return out;
        }

        if b.stagger_ticks > 0 {
            b.stagger_ticks -= 1;
            if b.stagger_ticks == 0 {
                b.poise = b.max_poise;
            }
            return out;
        }

        b.yaw_u16 = atan2_u16(dz_p, dx_p);

        // Agile dueling footwork inside the safe cliff-guarded plaza bounds (keeps ~3.6 m duel spacing).
        let (min_x, max_x, min_z, max_z) = active_kind.arena_bounds_mm();
        let target_dist_sq = 3_600i64 * 3_600i64;
        let move_angle = if d2_p > 4_800i64 * 4_800i64 {
            b.yaw_u16
        } else if d2_p < 2_200i64 * 2_200i64 {
            b.yaw_u16.wrapping_add(32_768)
        } else if d2_p > target_dist_sq {
            b.yaw_u16.wrapping_add(12_000)
        } else {
            // Graceful circling strafe alternating direction by phase & tick parity
            let dir: u16 = if ((tick / 120) ^ u64::from(b.phase)) & 1 == 0 {
                16_384
            } else {
                49_152
            };
            b.yaw_u16.wrapping_add(dir)
        };
        let speed_mm_tick: i32 = if b.phase >= 2 { 56 } else { 42 };
        let nx = b.x_mm + (cos_bps(move_angle) * speed_mm_tick) / 10_000;
        let nz = b.z_mm + (sin_bps(move_angle) * speed_mm_tick) / 10_000;
        b.x_mm = nx.clamp(min_x, max_x);
        b.z_mm = nz.clamp(min_z, max_z);
        // W25-1: Solid Hero <-> Mountain Boss capsule separation (`>= 980 mm`) inside arena bounds!
        crate::wuxia_boss_gauntlet::separate_boss_from_hero_clamped(
            &mut b.x_mm,
            &mut b.z_mm,
            px_mm,
            pz_mm,
            980,
            (min_x, max_x, min_z, max_z),
        );

        // Telegraph attack cadence (mildly brisker in Phase 2 or mountain gusts)
        b.attack_cd_ticks = b.attack_cd_ticks.saturating_sub(1);
        if b.attack_cd_ticks == 0 && !has_active_telegraph {
            let phase2 = b.phase >= 2;
            let wind_fast = u16::from(weather_wind_bps >= 5_000) * 6;
            b.attack_cd_ticks = (if phase2 { 92u16 } else { 118u16 }).saturating_sub(wind_fast);
            b.cast_anim_ticks = 42;
            b.domain.active_skill_id = BossPhaseDomainState::encode_skill_id(
                active_kind.martial_style(),
                b.phase,
                u8::from(phase2),
            );
            let (shape, radius_mm, windup_ticks, damage, title_zh) = match (active_kind, phase2) {
                (MountainBossKind::HuashanSwordSaint, false) => (
                    BossTelegraphShape::Circle,
                    4_400,
                    54,
                    42,
                    active_kind.phase1_cast_zh(),
                ),
                (MountainBossKind::HuashanSwordSaint, true) => (
                    BossTelegraphShape::Cone {
                        half_arc_u16: 10_800,
                    },
                    6_200,
                    48,
                    56,
                    active_kind.phase2_cast_zh(),
                ),
                (MountainBossKind::EmeiGoldenAbbot, false) => (
                    BossTelegraphShape::Circle,
                    4_800,
                    56,
                    44,
                    active_kind.phase1_cast_zh(),
                ),
                (MountainBossKind::EmeiGoldenAbbot, true) => (
                    BossTelegraphShape::Circle,
                    5_800,
                    50,
                    58,
                    active_kind.phase2_cast_zh(),
                ),
                (MountainBossKind::ShaolinVajraAbbot, false) => (
                    BossTelegraphShape::Circle,
                    5_200,
                    56,
                    48,
                    active_kind.phase1_cast_zh(),
                ),
                (MountainBossKind::ShaolinVajraAbbot, true) => (
                    BossTelegraphShape::Cone {
                        half_arc_u16: 12_500,
                    },
                    6_600,
                    50,
                    64,
                    active_kind.phase2_cast_zh(),
                ),
            };
            out.spawn_telegraph = Some(MountainTelegraphOrder {
                caster_idx: active_kind.caster_id(),
                shape,
                x_mm: b.x_mm,
                z_mm: b.z_mm,
                yaw_u16: b.yaw_u16,
                radius_mm,
                windup_ticks,
                damage,
                enraged: phase2,
                is_palace_frost: active_kind == MountainBossKind::HuashanSwordSaint,
                is_fortress_gold: matches!(
                    active_kind,
                    MountainBossKind::EmeiGoldenAbbot | MountainBossKind::ShaolinVajraAbbot
                ),
                title_zh,
            });
        }
        out
    }

    /// Resolve a player melee / offering / menpai hit against the active sacred summit grandmaster.
    pub fn apply_hit(
        &mut self,
        ox_mm: i32,
        oz_mm: i32,
        p_elev_mm: i32,
        radius_mm: i32,
        base_damage: i32,
        player_airborne: bool,
    ) -> MountainTrialHitOut {
        let mut res = MountainTrialHitOut::default();
        let Some(kind) = self.active_trial else {
            return res;
        };
        let b = &mut self.bosses[kind.index()];
        if !b.sparring_active {
            return res;
        }
        if (p_elev_mm - b.elevation_mm).abs() > 5_200 {
            return res;
        }
        let dx = i64::from(b.x_mm - ox_mm);
        let dz = i64::from(b.z_mm - oz_mm);
        let reach = i64::from(radius_mm.max(1_800) + 1_100);
        if dx * dx + dz * dz > reach * reach {
            return res;
        }

        let aerial_bonus = player_airborne || p_elev_mm > b.elevation_mm + 450;
        let stagger_mult = if b.stagger_ticks > 0 { 135 } else { 100 };
        let aerial_mult = if aerial_bonus { 155 } else { 100 };
        let dmg =
            ((i64::from(base_damage.max(12)) * i64::from(aerial_mult) * i64::from(stagger_mult))
                / 10_000) as i32;
        let poise_dmg = if aerial_bonus {
            (dmg * 62) / 100
        } else {
            (dmg * 36) / 100
        };

        b.hp = (b.hp - dmg).max(0);
        b.poise = (b.poise - poise_dmg.max(10)).max(0);
        b.hit_flash_ticks = 9;
        if aerial_bonus {
            b.aerial_hits_taken = b.aerial_hits_taken.saturating_add(1);
            self.aerial_counters_landed = self.aerial_counters_landed.saturating_add(1);
        }

        res.hit_boss = Some(kind);
        res.dealt_damage = dmg;
        res.aerial_bonus = aerial_bonus;
        res.boss_x_mm = b.x_mm;
        res.boss_y_mm = b.elevation_mm;
        res.boss_z_mm = b.z_mm;

        if b.poise == 0 && b.stagger_ticks == 0 && b.hp > 0 {
            b.stagger_ticks = 105;
            res.poise_broken = true;
        }
        if b.phase == 1 && b.hp > 0 && b.hp * 2 <= b.max_hp {
            b.phase = 2;
            b.attack_cd_ticks = 16;
            b.cast_anim_ticks = 36;
            b.domain.on_phase_shift(2);
            res.phase2_triggered = true;
        }
        if b.hp == 0 {
            b.sparring_active = false;
            b.clears = b.clears.saturating_add(1);
            self.total_clears = self.total_clears.saturating_add(1);
            self.active_trial = None;
            // Honorable concession: return grandmaster to serene full posture for repeatable sparring
            let (hx, hz, hy) = kind.home_mm();
            b.x_mm = hx;
            b.z_mm = hz;
            b.elevation_mm = hy;
            b.hp = b.max_hp;
            b.poise = b.max_poise;
            b.phase = 1;
            b.stagger_ticks = 0;
            b.domain.reset_for_duel(kind.martial_style(), 2);
            res.trial_cleared = true;
            res.reward_copper = kind.reward_copper();
        }
        res
    }

    /// Triggered when the player perfectly deflects a grandmaster's summit telegraph.
    pub fn on_telegraph_deflected(&mut self, caster_idx: u32) -> Option<(i32, i32, i32)> {
        let kind = MountainBossKind::from_caster_id(caster_idx)?;
        let b = &mut self.bosses[kind.index()];
        if !b.sparring_active {
            return None;
        }
        b.poise = (b.poise - 185).max(0);
        b.stagger_ticks = 95;
        b.hit_flash_ticks = 12;
        b.domain.grant_sword_intent_bps(1_800);
        self.parries_landed = self.parries_landed.saturating_add(1);
        Some((b.x_mm, b.elevation_mm, b.z_mm))
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.active_trial.map_or(255, |k| k as u8))
            .u32(self.total_clears)
            .u32(self.aerial_counters_landed)
            .u32(self.parries_landed);
        for b in &self.bosses {
            b.hash_into(h);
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
    fn m57_sacred_mountain_boss_trials_duel_aerial_bonus_and_clear_are_deterministic() {
        let run_once = || {
            let mut st = MountainTrialState::new();
            let (msg, _) = st.start_trial(MountainBossKind::HuashanSwordSaint);
            assert!(msg.contains("风清玄"));
            let mut telegraphs = 0u32;
            let mut phase2_seen = false;
            let mut cleared = false;
            let mut aerial_dmg = 0i32;
            let mut ground_dmg = 0i32;

            let (hx, hz, hy) = MountainBossKind::HuashanSwordSaint.home_mm();
            for tick in 0..400u64 {
                let out = st.step_tick(tick, hx, hz - 2_800, hy, false, 5_600);
                if out.spawn_telegraph.is_some() {
                    telegraphs += 1;
                }
                if tick == 20 {
                    let g = st.apply_hit(hx, hz - 1_200, hy, 4_500, 120, false);
                    ground_dmg = g.dealt_damage;
                } else if tick == 25 {
                    let a = st.apply_hit(hx, hz - 1_200, hy + 1_100, 4_500, 120, true);
                    aerial_dmg = a.dealt_damage;
                } else if tick > 30 && tick.is_multiple_of(8) && st.active_trial.is_some() {
                    let bx = st.bosses[0].x_mm;
                    let bz = st.bosses[0].z_mm;
                    let h = st.apply_hit(bx, bz, hy + 900, 4_000, 180, true);
                    phase2_seen |= h.phase2_triggered;
                    if h.trial_cleared {
                        cleared = true;
                        assert_eq!(h.reward_copper, 2_400);
                        break;
                    }
                }
            }
            assert!(telegraphs >= 1, "summit boss must broadcast telegraphs");
            assert!(
                aerial_dmg > ground_dmg + 50,
                "aerial Qinggong strike ({aerial_dmg}) must beat grounded hit ({ground_dmg})"
            );
            assert!(phase2_seen, "Phase 2 must trigger at <=50% HP");
            assert!(cleared, "sparring trial must conclude honorably");
            assert_eq!(st.total_clears, 1);
            assert!(st.aerial_counters_landed >= 5);
            st.state_hash()
        };
        assert_eq!(run_once(), run_once());
    }

    #[test]
    fn m59_shaolin_vajra_abbot_trial_is_deterministic() {
        let run = || {
            let mut st = MountainTrialState::new();
            let (msg, _) = st.start_trial(MountainBossKind::ShaolinVajraAbbot);
            assert!(msg.contains("玄慈方丈"));
            let (hx, hz, hy) = MountainBossKind::ShaolinVajraAbbot.home_mm();
            let mut cleared = false;
            let mut telegraphs = 0u32;
            for tick in 0..420u64 {
                let out = st.step_tick(tick, hx, hz + 2_200, hy, false, 3_000);
                if let Some(tg) = out.spawn_telegraph {
                    assert_eq!(tg.caster_idx, MOUNTAIN_BOSS_CASTER_BASE + 2);
                    telegraphs += 1;
                }
                if tick >= 12 && tick.is_multiple_of(8) && st.active_trial.is_some() {
                    let b = st.bosses[2];
                    let h = st.apply_hit(b.x_mm, b.z_mm, hy + 800, 4_200, 210, true);
                    if h.trial_cleared {
                        assert_eq!(h.reward_copper, 2_800);
                        cleared = true;
                        break;
                    }
                }
            }
            assert!(telegraphs >= 1);
            assert!(cleared);
            assert_eq!(st.bosses[2].clears, 1);
            st.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn w22_mountain_trials_bind_distinct_pantheon_styles_and_domain_telemetry() {
        let mut st = MountainTrialState::new();
        assert_eq!(
            MountainBossKind::HuashanSwordSaint.martial_style(),
            BossMartialStyleId::DuguJiujian
        );
        assert_eq!(
            MountainBossKind::EmeiGoldenAbbot.martial_style(),
            BossMartialStyleId::TianmoBayinQin
        );
        assert_eq!(
            MountainBossKind::ShaolinVajraAbbot.martial_style(),
            BossMartialStyleId::XiangmoTiegon
        );
        for kind in MountainBossKind::ALL {
            assert!(kind.forma_palette().is_valid_non_magenta());
        }

        let _ = st.start_trial(MountainBossKind::HuashanSwordSaint);
        let d1 = st.active_domain_state().expect("Huashan active");
        assert_eq!(d1.style_id, BossMartialStyleId::DuguJiujian);
        assert_eq!(d1.phase_pips_total, 2);
        assert_eq!(d1.phase_pips_remaining, 2);

        // Deflecting summit telegraph grants Sword Intent cleanly.
        assert!(
            st.on_telegraph_deflected(MountainBossKind::HuashanSwordSaint.caster_id())
                .is_some()
        );
        assert_eq!(st.active_domain_state().unwrap().sword_intent_bps, 1_800);

        // Crossing 50% HP decrements phase pips (`2 -> 1`).
        let (hx, hz, hy) = MountainBossKind::HuashanSwordSaint.home_mm();
        let hit = st.apply_hit(hx, hz, hy + 800, 4_500, 680, true);
        assert!(hit.phase2_triggered);
        assert_eq!(st.active_domain_state().unwrap().phase_pips_remaining, 1);
    }
}
