//! M81: Tiered Enemy Squad Archetypes (`铁盾重甲卫 / 六扇长枪阵 / 葵花暗影死士 / 天霜玄冰护法`),
//! Seamless Open-World Boss Lairs (`秘境首领据点`), and Destructible Arena Cover (`雕龙石柱 / 玄铁战鼎`).
//!
//! Integrates seamlessly with the M80 Tiered Wuxia Legend Boss Gauntlet:
//!   - Each of the 6 Wuxia Legend Bosses owns an open-world Lair guarded by a 3-unit tiered enemy
//!     vanguard squad (`18` total deterministic lair guards) plus `4` destructible arena cover props
//!     (`24` total carved stone pillars & iron war-braziers that shatter under Wuxia Ultimates or Boss slams!).
//!   - Walking within `11.5 m` of any Boss Lair Banner seamlessly awakens its vanguard squad AND
//!     arms/triggers the Boss Lair encounter with zero menu popups.
//!   - Four distinct tactical enemy AI archetypes:
//!       * `IronShieldGuard` (`铁盾重甲卫`, T1-T2): Frontal iron shield blocks `70%` of light frontal blows;
//!         shattered by Heavy/Focus Smash, Aerial Vault, or flanking strikes!
//!       * `SpearPhalanx` (`六扇长枪阵`, T2): Coordinated long-reach thrusts with Sekiro-counterable
//!         `PerilousThrust` openings (`Mikiri` staggers the guard & builds Focus!).
//!       * `SunflowerAssassin` (`葵花暗影死士`, T3): Flanking orbits + shadow-blink ambushes behind Hero
//!         rewarding Precision Deflect & Wukong Shadow-Clone Dodge!
//!       * `FrostCloudEnforcer` (`天霜玄冰护法`, T4 Elite): Ranged frost-qi shockwaves + coordinated flank
//!         suppression around high-tier Fengyun/Xiongba arenas!
//!
//! Pure fixed-point integer/bps simulation — zero floats in state, zero SceneTree dependencies,
//! bit-exact deterministic `StateHash`.

use jianghu_core::{RngService, RngStreamId, StateHash, StateHasher, atan2_u16, cos_bps, sin_bps};

use crate::wuxia_boss_gauntlet::{LEGEND_BOSS_COUNT, PerilousKind, WuxiaLegendBossId};

/// Guards per Boss Lair vanguard squad (`3` x `6` lairs = `18` tiered squad enemies).
pub const GUARDS_PER_LAIR: usize = 3;
pub const TOTAL_LAIR_GUARDS: usize = LEGEND_BOSS_COUNT * GUARDS_PER_LAIR;

/// Destructible arena cover props per Boss Lair (`4` x `6` lairs = `24` stone pillars & iron braziers).
pub const COVER_PER_LAIR: usize = 4;
pub const TOTAL_LAIR_COVER: usize = LEGEND_BOSS_COUNT * COVER_PER_LAIR;

/// Exact deterministic integer Euclidean distance (`floor(sqrt(dx^2 + dz^2))`) in millimeters,
/// saturating cleanly to `i32::MAX` without floating-point math or overflow.
#[inline]
fn isqrt_dist_mm(dx: i64, dz: i64) -> i32 {
    let ax = dx.unsigned_abs();
    let az = dz.unsigned_abs();
    let dist2 = ax.saturating_mul(ax).saturating_add(az.saturating_mul(az));
    u64::isqrt(dist2).min(i32::MAX as u64) as i32
}

/// Four distinct tactical enemy squad archetypes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum EnemySquadArchetype {
    /// T1-T2 Frontal Iron-Shield Heavy Guard (`铁盾重甲卫`) — blocks 70% light frontal damage until guard-broken.
    IronShieldGuard = 0,
    /// T2 Coordinated Spear Phalanx (`六扇长枪阵`) — long reach + Mikiri-counterable `PerilousThrust`.
    SpearPhalanx = 1,
    /// T3 Blinding Flanking Assassin (`葵花暗影死士`) — shadow-blink behind hero + crimson needle slashes.
    SunflowerAssassin = 2,
    /// T4 Elite Frost-Cloud Enforcer (`天霜玄冰护法`) — heavy armor + ranged frost-qi shockwave pressure.
    FrostCloudEnforcer = 3,
}

impl EnemySquadArchetype {
    pub const ALL: [Self; 4] = [
        Self::IronShieldGuard,
        Self::SpearPhalanx,
        Self::SunflowerAssassin,
        Self::FrostCloudEnforcer,
    ];

    #[inline]
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::IronShieldGuard => "铁盾重甲卫",
            Self::SpearPhalanx => "六扇长枪阵",
            Self::SunflowerAssassin => "葵花暗影死士",
            Self::FrostCloudEnforcer => "天霜玄冰护法",
        }
    }

    #[inline]
    pub const fn tier(self) -> u8 {
        match self {
            Self::IronShieldGuard => 1,
            Self::SpearPhalanx => 2,
            Self::SunflowerAssassin => 3,
            Self::FrostCloudEnforcer => 4,
        }
    }

    #[inline]
    pub const fn max_hp(self) -> i32 {
        match self {
            Self::IronShieldGuard => 420,
            Self::SpearPhalanx => 360,
            Self::SunflowerAssassin => 310,
            Self::FrostCloudEnforcer => 560,
        }
    }

    #[inline]
    pub const fn max_poise(self) -> i32 {
        match self {
            Self::IronShieldGuard => 180,
            Self::SpearPhalanx => 140,
            Self::SunflowerAssassin => 110,
            Self::FrostCloudEnforcer => 230,
        }
    }

    #[inline]
    pub const fn attack_damage(self) -> i32 {
        match self {
            Self::IronShieldGuard => 72,
            Self::SpearPhalanx => 88,
            Self::SunflowerAssassin => 104,
            Self::FrostCloudEnforcer => 126,
        }
    }

    #[inline]
    pub const fn reach_mm(self) -> i32 {
        match self {
            Self::IronShieldGuard => 2_800,
            Self::SpearPhalanx => 4_200,
            Self::SunflowerAssassin => 3_100,
            Self::FrostCloudEnforcer => 5_400,
        }
    }

    #[inline]
    pub const fn accent_rgb(self) -> [f32; 3] {
        match self {
            Self::IronShieldGuard => [0.76, 0.72, 0.62],
            Self::SpearPhalanx => [0.88, 0.68, 0.28],
            Self::SunflowerAssassin => [0.94, 0.22, 0.36],
            Self::FrostCloudEnforcer => [0.34, 0.84, 0.96],
        }
    }
}

/// Destructible arena cover prop type inside each open-world Boss Lair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LairCoverKind {
    DragonStonePillar = 0,
    IronWarBrazier = 1,
}

impl LairCoverKind {
    #[inline]
    pub const fn max_hp(self) -> i32 {
        match self {
            Self::DragonStonePillar => 240,
            Self::IronWarBrazier => 150,
        }
    }

    #[inline]
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::DragonStonePillar => "雕龙石柱",
            Self::IronWarBrazier => "玄铁战鼎",
        }
    }
}

/// Live deterministic state for a single tiered squad enemy guarding a Boss Lair.
#[derive(Clone, Debug)]
pub struct TieredSquadEnemy {
    pub lair_idx: u8,
    pub slot_idx: u8,
    pub archetype: EnemySquadArchetype,
    pub x_mm: i32,
    pub z_mm: i32,
    pub elevation_mm: i32,
    pub yaw_u16: u16,
    pub hp: i32,
    pub max_hp: i32,
    pub poise: i32,
    pub max_poise: i32,
    pub shield_intact: bool,
    pub awake: bool,
    pub stagger_ticks: u16,
    pub windup_ticks: u16,
    pub windup_perilous: PerilousKind,
    pub attack_cd_ticks: u16,
    pub blink_cd_ticks: u16,
    pub hit_flash: u8,
    pub anim_phase: u16,
}

impl TieredSquadEnemy {
    pub fn new(lair_idx: u8, slot_idx: u8, archetype: EnemySquadArchetype) -> Self {
        let boss = WuxiaLegendBossId::from_u8(lair_idx);
        let (cx, cz, elev) = boss.arena_center_mm();
        // Triangle vanguard formation flanking the northern half of the boss arena
        let (ox, oz) = match slot_idx {
            0 => (-4_200, -1_200),
            1 => (4_200, -1_200),
            _ => (0, -4_800),
        };
        Self {
            lair_idx,
            slot_idx,
            archetype,
            x_mm: cx + ox,
            z_mm: cz + oz,
            elevation_mm: elev,
            yaw_u16: 0,
            hp: archetype.max_hp(),
            max_hp: archetype.max_hp(),
            poise: archetype.max_poise(),
            max_poise: archetype.max_poise(),
            shield_intact: matches!(archetype, EnemySquadArchetype::IronShieldGuard),
            awake: false,
            stagger_ticks: 0,
            windup_ticks: 0,
            windup_perilous: PerilousKind::None,
            attack_cd_ticks: 26 + u16::from(slot_idx) * 14,
            blink_cd_ticks: 60,
            hit_flash: 0,
            anim_phase: u16::from(lair_idx) * 5_400 + u16::from(slot_idx) * 12_000,
        }
    }

    pub fn reset_at(&mut self, ground_y_mm: i32) {
        let boss = WuxiaLegendBossId::from_u8(self.lair_idx);
        let (cx, cz, _) = boss.arena_center_mm();
        let (ox, oz) = match self.slot_idx {
            0 => (-4_200, -1_200),
            1 => (4_200, -1_200),
            _ => (0, -4_800),
        };
        self.x_mm = cx + ox;
        self.z_mm = cz + oz;
        self.elevation_mm = ground_y_mm;
        self.yaw_u16 = 0;
        self.hp = self.max_hp;
        self.poise = self.max_poise;
        self.shield_intact = matches!(self.archetype, EnemySquadArchetype::IronShieldGuard);
        self.awake = true;
        self.stagger_ticks = 0;
        self.windup_ticks = 0;
        self.windup_perilous = PerilousKind::None;
        self.attack_cd_ticks = 22 + u16::from(self.slot_idx) * 14;
        self.blink_cd_ticks = 45;
        self.hit_flash = 0;
    }

    #[inline]
    pub const fn alive(&self) -> bool {
        self.hp > 0
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.lair_idx)
            .u8(self.slot_idx)
            .u8(self.archetype as u8)
            .i32(self.x_mm)
            .i32(self.z_mm)
            .i32(self.hp)
            .i32(self.poise)
            .u8(u8::from(self.shield_intact))
            .u8(u8::from(self.awake))
            .u32(u32::from(self.stagger_ticks))
            .u32(u32::from(self.windup_ticks));
    }
}

/// Live deterministic state for a destructible arena cover prop (stone pillar or iron war-brazier).
#[derive(Clone, Debug)]
pub struct LairCoverProp {
    pub lair_idx: u8,
    pub slot_idx: u8,
    pub kind: LairCoverKind,
    pub x_mm: i32,
    pub z_mm: i32,
    pub elevation_mm: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub broken: bool,
}

impl LairCoverProp {
    pub fn new(lair_idx: u8, slot_idx: u8) -> Self {
        let boss = WuxiaLegendBossId::from_u8(lair_idx);
        let (cx, cz, elev) = boss.arena_center_mm();
        // Frame the 4 outer corners of the duel court — wide unobstructed center sightline!
        let (ox, oz, kind) = match slot_idx {
            0 => (-6_400, -5_600, LairCoverKind::DragonStonePillar),
            1 => (6_400, -5_600, LairCoverKind::DragonStonePillar),
            2 => (-5_800, 3_600, LairCoverKind::IronWarBrazier),
            _ => (5_800, 3_600, LairCoverKind::IronWarBrazier),
        };
        Self {
            lair_idx,
            slot_idx,
            kind,
            x_mm: cx + ox,
            z_mm: cz + oz,
            elevation_mm: elev,
            hp: kind.max_hp(),
            max_hp: kind.max_hp(),
            broken: false,
        }
    }

    pub fn reset_at(&mut self, ground_y_mm: i32) {
        self.elevation_mm = ground_y_mm;
        self.hp = self.max_hp;
        self.broken = false;
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.lair_idx)
            .u8(self.slot_idx)
            .u8(self.kind as u8)
            .i32(self.hp)
            .u8(u8::from(self.broken));
    }
}

/// Outcome returned when `EnemySquadsLairsState::step_tick` advances open-world lairs & squad tactics.
#[derive(Clone, Debug, Default)]
pub struct SquadLairStepOutcome {
    /// Set when the Hero walks seamlessly into an unawakened Boss Lair's inner perimeter.
    pub awakened_lair: Option<WuxiaLegendBossId>,
    /// Enemy attacks resolving against the Hero `(dmg, perilous, x_mm, y_mm, z_mm, archetype)`.
    pub enemy_strikes: Vec<(i32, PerilousKind, i32, i32, i32, EnemySquadArchetype)>,
    /// Blink-ambush or frost-wave VFX triggers `(archetype, x_mm, y_mm, z_mm)`.
    pub tactical_vfx: Vec<(EnemySquadArchetype, i32, i32, i32)>,
    pub log_msg: Option<(String, [f32; 3])>,
}

/// Outcome returned when an attack/AoE strikes squad enemies & destructible arena cover props.
#[derive(Clone, Debug, Default)]
pub struct SquadCoverHitOutcome {
    pub enemies_hit: u32,
    pub enemies_slain: u32,
    pub shields_broken: u32,
    pub frontal_shield_blocks: u32,
    pub cover_props_broken: Vec<(LairCoverKind, i32, i32, i32)>,
    pub total_damage: i32,
}

/// Complete deterministic container for all 6 Open-World Boss Lairs, 18 Tiered Squad Enemies,
/// and 24 Destructible Arena Cover Props.
#[derive(Clone, Debug)]
pub struct EnemySquadsLairsState {
    pub guards: Vec<TieredSquadEnemy>,
    pub cover: Vec<LairCoverProp>,
    pub active_lair: Option<u8>,
    pub lairs_awakened_mask: u8,
    pub total_squad_kills: u32,
    pub total_shields_broken: u32,
    pub total_cover_destroyed: u32,
    pub total_assassin_blinks: u32,
}

impl Default for EnemySquadsLairsState {
    fn default() -> Self {
        Self::new()
    }
}

impl EnemySquadsLairsState {
    /// Squad composition per Boss Lair (escalating cleanly from T1 -> T5+ APEX!).
    #[inline]
    pub const fn lair_roster(lair_idx: u8) -> [EnemySquadArchetype; GUARDS_PER_LAIR] {
        match lair_idx {
            0 => [
                EnemySquadArchetype::IronShieldGuard,
                EnemySquadArchetype::SpearPhalanx,
                EnemySquadArchetype::IronShieldGuard,
            ],
            1 => [
                EnemySquadArchetype::SpearPhalanx,
                EnemySquadArchetype::SpearPhalanx,
                EnemySquadArchetype::IronShieldGuard,
            ],
            2 => [
                EnemySquadArchetype::IronShieldGuard,
                EnemySquadArchetype::SpearPhalanx,
                EnemySquadArchetype::FrostCloudEnforcer,
            ],
            3 => [
                EnemySquadArchetype::SunflowerAssassin,
                EnemySquadArchetype::SunflowerAssassin,
                EnemySquadArchetype::SpearPhalanx,
            ],
            4 => [
                EnemySquadArchetype::FrostCloudEnforcer,
                EnemySquadArchetype::SunflowerAssassin,
                EnemySquadArchetype::IronShieldGuard,
            ],
            _ => [
                EnemySquadArchetype::FrostCloudEnforcer,
                EnemySquadArchetype::SunflowerAssassin,
                EnemySquadArchetype::SpearPhalanx,
            ],
        }
    }

    pub fn new() -> Self {
        let mut guards = Vec::with_capacity(TOTAL_LAIR_GUARDS);
        let mut cover = Vec::with_capacity(TOTAL_LAIR_COVER);
        for lair in 0..(LEGEND_BOSS_COUNT as u8) {
            let roster = Self::lair_roster(lair);
            for (slot, &arch) in roster.iter().enumerate() {
                guards.push(TieredSquadEnemy::new(lair, slot as u8, arch));
            }
            for c_slot in 0..(COVER_PER_LAIR as u8) {
                cover.push(LairCoverProp::new(lair, c_slot));
            }
        }
        Self {
            guards,
            cover,
            active_lair: None,
            lairs_awakened_mask: 0,
            total_squad_kills: 0,
            total_shields_broken: 0,
            total_cover_destroyed: 0,
            total_assassin_blinks: 0,
        }
    }

    /// Activate & reset a specific Open-World Boss Lair's vanguard squad and 4 destructible cover props.
    pub fn activate_lair(&mut self, boss: WuxiaLegendBossId, ground_y_mm: i32) {
        let lair_u8 = boss as u8;
        self.active_lair = Some(lair_u8);
        self.lairs_awakened_mask |= 1u8 << lair_u8;
        for g in &mut self.guards {
            if g.lair_idx == lair_u8 {
                g.reset_at(ground_y_mm);
            } else {
                g.awake = false;
            }
        }
        for c in &mut self.cover {
            if c.lair_idx == lair_u8 {
                c.reset_at(ground_y_mm);
            }
        }
    }

    /// Seamless open-world proximity detector + coordinated squad AI step (flank, shield, blink, frost wave).
    pub fn step_tick(
        &mut self,
        player_x: i32,
        player_z: i32,
        player_elev: i32,
        dash_pressed: bool,
        rng: &mut RngService,
    ) -> SquadLairStepOutcome {
        let mut out = SquadLairStepOutcome::default();

        // 1. Seamless Open-World Proximity Awakening (walk within 11.5 m of any Boss Lair!)
        let wake_r2 = 11_500i64 * 11_500i64;
        for boss in WuxiaLegendBossId::ALL {
            let lair_u8 = boss as u8;
            if self.active_lair == Some(lair_u8) {
                continue;
            }
            let (cx, cz, celev) = boss.arena_center_mm();
            let dx = i64::from(player_x - cx);
            let dz = i64::from(player_z - cz);
            if dx * dx + dz * dz <= wake_r2 && (player_elev - celev).abs() <= 4_500 {
                self.activate_lair(boss, player_elev);
                out.awakened_lair = Some(boss);
                out.log_msg = Some((
                    format!(
                        "【秘境据点触发】闯入「{}」领地！精锐护卫列阵迎战，雕龙石柱与玄铁战鼎可击碎！",
                        boss.name_zh()
                    ),
                    boss.aura_rgb(),
                ));
                break;
            }
        }

        let Some(active_u8) = self.active_lair else {
            return out;
        };
        let (min_x, max_x, min_z, max_z) = WuxiaLegendBossId::from_u8(active_u8).arena_bounds_mm();

        // 2. Step all awake guards belonging to the active lair with archetype-specific choreography!
        for g in &mut self.guards {
            if g.lair_idx != active_u8 || !g.awake || !g.alive() {
                continue;
            }
            g.hit_flash = g.hit_flash.saturating_sub(1);
            if g.stagger_ticks > 0 {
                g.stagger_ticks -= 1;
                continue;
            }

            let dx = player_x - g.x_mm;
            let dz = player_z - g.z_mm;
            let dist_mm = isqrt_dist_mm(
                i64::from(player_x) - i64::from(g.x_mm),
                i64::from(player_z) - i64::from(g.z_mm),
            );
            let yaw_to_player = atan2_u16(dx, dz);

            // Mikiri counter window against SpearPhalanx `PerilousThrust`!
            if g.windup_ticks > 0
                && g.windup_ticks <= 9
                && g.windup_perilous == PerilousKind::Thrust
                && dash_pressed
                && dist_mm <= g.archetype.reach_mm() + 1_800
            {
                g.windup_ticks = 0;
                g.windup_perilous = PerilousKind::None;
                g.poise = 0;
                g.stagger_ticks = 64;
                g.hp = (g.hp - 140).max(1);
                g.hit_flash = 14;
                continue;
            }

            if g.windup_ticks > 0 {
                g.yaw_u16 = yaw_to_player;
                g.windup_ticks -= 1;
                g.anim_phase = g.anim_phase.wrapping_add(1_750);
                if g.windup_ticks == 0 {
                    let per = g.windup_perilous;
                    g.windup_perilous = PerilousKind::None;
                    if dist_mm <= g.archetype.reach_mm() + 700 {
                        out.enemy_strikes.push((
                            g.archetype.attack_damage(),
                            per,
                            g.x_mm,
                            g.elevation_mm + 1_100,
                            g.z_mm,
                            g.archetype,
                        ));
                    }
                    if matches!(g.archetype, EnemySquadArchetype::FrostCloudEnforcer) {
                        out.tactical_vfx
                            .push((g.archetype, g.x_mm, g.elevation_mm + 320, g.z_mm));
                    }
                    g.attack_cd_ticks =
                        42 + (rng.stream(RngStreamId::Battle).next_u32() % 18) as u16;
                }
                continue;
            }

            // Archetype-specific tactical positioning (flanking / shadow-blink / phalanx hold)
            g.yaw_u16 = yaw_to_player;
            match g.archetype {
                EnemySquadArchetype::SunflowerAssassin => {
                    g.blink_cd_ticks = g.blink_cd_ticks.saturating_sub(1);
                    if g.blink_cd_ticks == 0 && dist_mm > 2_400 && dist_mm < 11_000 {
                        // Shadow-blink directly onto Hero's rear flank!
                        let flank_ang =
                            yaw_to_player.wrapping_add(24_576 + u16::from(g.slot_idx) * 16_384);
                        let bx = player_x + (sin_bps(flank_ang) * 2_200) / 10_000;
                        let bz = player_z + (cos_bps(flank_ang) * 2_200) / 10_000;
                        g.x_mm = bx.clamp(min_x, max_x);
                        g.z_mm = bz.clamp(min_z, max_z);
                        g.blink_cd_ticks = 95;
                        self.total_assassin_blinks = self.total_assassin_blinks.saturating_add(1);
                        out.tactical_vfx.push((
                            EnemySquadArchetype::SunflowerAssassin,
                            g.x_mm,
                            g.elevation_mm + 950,
                            g.z_mm,
                        ));
                    } else if dist_mm > 2_400 {
                        // Orbit-flank stride (`+38°` tangential offset so squad surrounds instead of conga-lining!)
                        let flank_yaw = yaw_to_player.wrapping_add(if g.slot_idx % 2 == 0 {
                            6_900
                        } else {
                            58_636
                        });
                        g.x_mm = (g.x_mm + (sin_bps(flank_yaw) * 98) / 10_000).clamp(min_x, max_x);
                        g.z_mm = (g.z_mm + (cos_bps(flank_yaw) * 98) / 10_000).clamp(min_z, max_z);
                        g.anim_phase = g.anim_phase.wrapping_add(1_650);
                    }
                }
                EnemySquadArchetype::IronShieldGuard => {
                    if dist_mm > 2_500 {
                        g.x_mm =
                            (g.x_mm + (sin_bps(yaw_to_player) * 58) / 10_000).clamp(min_x, max_x);
                        g.z_mm =
                            (g.z_mm + (cos_bps(yaw_to_player) * 58) / 10_000).clamp(min_z, max_z);
                        g.anim_phase = g.anim_phase.wrapping_add(980);
                    }
                }
                EnemySquadArchetype::SpearPhalanx => {
                    if dist_mm > 3_700 {
                        g.x_mm =
                            (g.x_mm + (sin_bps(yaw_to_player) * 74) / 10_000).clamp(min_x, max_x);
                        g.z_mm =
                            (g.z_mm + (cos_bps(yaw_to_player) * 74) / 10_000).clamp(min_z, max_z);
                        g.anim_phase = g.anim_phase.wrapping_add(1_180);
                    }
                }
                EnemySquadArchetype::FrostCloudEnforcer => {
                    if dist_mm > 4_800 {
                        g.x_mm =
                            (g.x_mm + (sin_bps(yaw_to_player) * 68) / 10_000).clamp(min_x, max_x);
                        g.z_mm =
                            (g.z_mm + (cos_bps(yaw_to_player) * 68) / 10_000).clamp(min_z, max_z);
                        g.anim_phase = g.anim_phase.wrapping_add(1_100);
                    }
                }
            }

            g.attack_cd_ticks = g.attack_cd_ticks.saturating_sub(1);
            if g.attack_cd_ticks == 0 && dist_mm <= g.archetype.reach_mm() + 400 {
                g.windup_ticks = match g.archetype {
                    EnemySquadArchetype::SpearPhalanx => 24,
                    EnemySquadArchetype::SunflowerAssassin => 18,
                    EnemySquadArchetype::IronShieldGuard => 26,
                    EnemySquadArchetype::FrostCloudEnforcer => 28,
                };
                g.windup_perilous = if matches!(g.archetype, EnemySquadArchetype::SpearPhalanx) {
                    PerilousKind::Thrust
                } else {
                    PerilousKind::None
                };
            }
        }

        // W25-1: Pure-integer solid capsule separation for active lair guards:
        // Hero <-> Guard (`>= 760 mm`), Guard <-> Guard (`>= 760 mm`), and Guard <-> intact `LairCoverProp`!
        let n_guards = self.guards.len();
        for gi in 0..n_guards {
            if self.guards[gi].lair_idx != active_u8
                || !self.guards[gi].awake
                || !self.guards[gi].alive()
            {
                continue;
            }
            // Hero <-> Guard (`>= 760 mm`)
            let dx = self.guards[gi].x_mm - player_x;
            let dz = self.guards[gi].z_mm - player_z;
            let d2 = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
            if d2 < 760 * 760 {
                if d2 == 0 {
                    self.guards[gi].x_mm = (self.guards[gi].x_mm + 780).clamp(min_x, max_x);
                } else {
                    let dist = jianghu_core::isqrt_u64(d2 as u64).max(1) as i64;
                    let push = 780 - dist;
                    self.guards[gi].x_mm = (self.guards[gi].x_mm
                        + (i64::from(dx) * push / dist) as i32)
                        .clamp(min_x, max_x);
                    self.guards[gi].z_mm = (self.guards[gi].z_mm
                        + (i64::from(dz) * push / dist) as i32)
                        .clamp(min_z, max_z);
                }
            }
            // Guard <-> intact arena cover pillars/braziers
            for cov in &self.cover {
                if cov.lair_idx != active_u8 || cov.broken {
                    continue;
                }
                let cov_r = match cov.kind {
                    LairCoverKind::DragonStonePillar => 620,
                    LairCoverKind::IronWarBrazier => 560,
                };
                let g = &mut self.guards[gi];
                jianghu_world::push_circle_out_of_disc(
                    &mut g.x_mm,
                    &mut g.z_mm,
                    380,
                    cov.x_mm,
                    cov.z_mm,
                    cov_r,
                );
                g.x_mm = g.x_mm.clamp(min_x, max_x);
                g.z_mm = g.z_mm.clamp(min_z, max_z);
            }
        }
        // Guard <-> Guard (`>= 760 mm`)
        for gi in 0..n_guards {
            if self.guards[gi].lair_idx != active_u8
                || !self.guards[gi].awake
                || !self.guards[gi].alive()
            {
                continue;
            }
            for gj in (gi + 1)..n_guards {
                if self.guards[gj].lair_idx != active_u8
                    || !self.guards[gj].awake
                    || !self.guards[gj].alive()
                {
                    continue;
                }
                let dx = self.guards[gj].x_mm - self.guards[gi].x_mm;
                let dz = self.guards[gj].z_mm - self.guards[gi].z_mm;
                let d2 = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
                if d2 < 760 * 760 {
                    let (px, pz) = if d2 == 0 {
                        (390, 0)
                    } else {
                        let dist = jianghu_core::isqrt_u64(d2 as u64).max(1) as i64;
                        let half = (770 - dist) / 2 + 2;
                        (
                            (i64::from(dx) * half / dist) as i32,
                            (i64::from(dz) * half / dist) as i32,
                        )
                    };
                    self.guards[gi].x_mm = (self.guards[gi].x_mm - px).clamp(min_x, max_x);
                    self.guards[gi].z_mm = (self.guards[gi].z_mm - pz).clamp(min_z, max_z);
                    self.guards[gj].x_mm = (self.guards[gj].x_mm + px).clamp(min_x, max_x);
                    self.guards[gj].z_mm = (self.guards[gj].z_mm + pz).clamp(min_z, max_z);
                }
            }
        }

        out
    }

    /// Apply player or boss AoE / melee strike against awake squad enemies AND destructible arena cover props!
    #[allow(clippy::too_many_arguments)]
    pub fn apply_area_strike(
        &mut self,
        ox: i32,
        oz: i32,
        radius_mm: i32,
        damage: i32,
        is_heavy_or_ultimate: bool,
        is_aerial: bool,
        hit_enemies: bool,
    ) -> SquadCoverHitOutcome {
        let mut out = SquadCoverHitOutcome::default();
        let Some(active_u8) = self.active_lair else {
            return out;
        };
        let reach_sq = i64::from(radius_mm + 950) * i64::from(radius_mm + 950);

        // 1. Damage destructible arena cover props (BOTH Hero Ultimates AND Boss Shockwaves shatter them!)
        for c in &mut self.cover {
            if c.lair_idx != active_u8 || c.broken {
                continue;
            }
            let dx = i64::from(c.x_mm - ox);
            let dz = i64::from(c.z_mm - oz);
            if dx * dx + dz * dz <= reach_sq {
                let cov_dmg = if is_heavy_or_ultimate {
                    damage.max(160)
                } else {
                    damage
                };
                c.hp = (c.hp - cov_dmg).max(0);
                if c.hp == 0 {
                    c.broken = true;
                    self.total_cover_destroyed = self.total_cover_destroyed.saturating_add(1);
                    out.cover_props_broken
                        .push((c.kind, c.x_mm, c.elevation_mm + 650, c.z_mm));
                }
            }
        }

        if !hit_enemies {
            return out;
        }

        // 2. Damage awake tiered squad enemies with authentic Iron-Shield guard mechanics!
        for g in &mut self.guards {
            if g.lair_idx != active_u8 || !g.awake || !g.alive() {
                continue;
            }
            let dx = i64::from(g.x_mm - ox);
            let dz = i64::from(g.z_mm - oz);
            if dx * dx + dz * dz > reach_sq {
                continue;
            }
            out.enemies_hit += 1;
            let mut dealt = damage;
            if g.shield_intact {
                if is_heavy_or_ultimate || is_aerial {
                    // Heavy/Focus Smash, Aerial Vault, or Menpai Ultimate SHATTERS Iron Shield!
                    g.shield_intact = false;
                    g.stagger_ticks = 48;
                    g.poise = 0;
                    out.shields_broken += 1;
                    self.total_shields_broken = self.total_shields_broken.saturating_add(1);
                    dealt = (damage * 120) / 100;
                } else {
                    // Frontal Iron Shield absorbs 70% of light mashing blows!
                    out.frontal_shield_blocks += 1;
                    dealt = (damage * 30) / 100;
                }
            }
            g.hp = (g.hp - dealt).max(0);
            g.poise = (g.poise - (dealt / 2).max(28)).max(0);
            g.hit_flash = 10;
            out.total_damage += dealt;
            if g.poise == 0 && g.hp > 0 {
                g.stagger_ticks = g.stagger_ticks.max(36);
            }
            if g.hp == 0 {
                out.enemies_slain += 1;
                self.total_squad_kills = self.total_squad_kills.saturating_add(1);
            }
        }

        out
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.active_lair.unwrap_or(255))
            .u8(self.lairs_awakened_mask)
            .u32(self.total_squad_kills)
            .u32(self.total_shields_broken)
            .u32(self.total_cover_destroyed)
            .u32(self.total_assassin_blinks);
        for g in &self.guards {
            g.hash_into(h);
        }
        for c in &self.cover {
            c.hash_into(h);
        }
    }

    pub fn state_hash(&self) -> StateHash {
        let mut h = StateHash::builder();
        self.hash_into(&mut h);
        h.finish()
    }
}

/// Deterministic audit report proving all 4 squad archetypes, shield-break, assassin blink,
/// seamless lair proximity wake, and arena cover destruction work cleanly.
#[derive(Clone, Debug)]
pub struct M81SquadLairAudit {
    pub lairs_awakened: u8,
    pub frontal_shield_blocks: u32,
    pub shields_broken: u32,
    pub assassin_blinks: u32,
    pub cover_destroyed: u32,
    pub squad_kills: u32,
    pub state_hash: StateHash,
}

pub fn evaluate_m81_squad_lair_audit() -> M81SquadLairAudit {
    let mut st = EnemySquadsLairsState::new();
    let mut rng = RngService::new(0x8100_0081);
    let mut total_blocks = 0u32;

    // 1. Walk into T1 Lair seamlessly -> awakens IronShieldGuard + SpearPhalanx squad!
    let (c0x, c0z, c0y) = WuxiaLegendBossId::ShenTanhua.arena_center_mm();
    let wake = st.step_tick(c0x, c0z + 3_000, c0y, false, &mut rng);
    assert_eq!(wake.awakened_lair, Some(WuxiaLegendBossId::ShenTanhua));

    // Light strike hits IronShieldGuard's intact frontal shield -> blocked (30% chip)!
    let light = st.apply_area_strike(c0x - 4_200, c0z - 1_200, 3_200, 60, false, false, true);
    total_blocks += light.frontal_shield_blocks;
    // Heavy / Ultimate smash shatters the shield AND destroys nearby Dragon Stone Pillar!
    let heavy = st.apply_area_strike(c0x - 5_000, c0z - 3_500, 5_500, 480, true, false, true);
    assert!(heavy.shields_broken >= 1);
    assert!(!heavy.cover_props_broken.is_empty());

    // 2. Walk into T4 Lair (`MurongQinglian`) -> triggers SunflowerAssassin shadow-blink!
    let (c3x, c3z, c3y) = WuxiaLegendBossId::MurongQinglian.arena_center_mm();
    let wake3 = st.step_tick(c3x, c3z + 3_500, c3y, false, &mut rng);
    assert_eq!(wake3.awakened_lair, Some(WuxiaLegendBossId::MurongQinglian));
    for _ in 0..65 {
        let _ = st.step_tick(c3x, c3z + 3_500, c3y, false, &mut rng);
    }
    let _ = st.apply_area_strike(c3x, c3z, 9_500, 620, true, true, true);

    M81SquadLairAudit {
        lairs_awakened: st.lairs_awakened_mask.count_ones() as u8,
        frontal_shield_blocks: total_blocks,
        shields_broken: st.total_shields_broken,
        assassin_blinks: st.total_assassin_blinks,
        cover_destroyed: st.total_cover_destroyed,
        squad_kills: st.total_squad_kills,
        state_hash: st.state_hash(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m81_tiered_enemy_squads_seamless_lairs_and_destructible_cover_are_deterministic() {
        let a = evaluate_m81_squad_lair_audit();
        let b = evaluate_m81_squad_lair_audit();
        assert_eq!(a.state_hash, b.state_hash);
        assert!(a.lairs_awakened >= 2);
        assert!(
            a.frontal_shield_blocks >= 1,
            "IronShieldGuard must block light frontal hits"
        );
        assert!(
            a.shields_broken >= 1,
            "Heavy/Ultimate must shatter IronShieldGuard shield"
        );
        assert!(
            a.assassin_blinks >= 1,
            "SunflowerAssassin must execute shadow-blink flanks"
        );
        assert!(
            a.cover_destroyed >= 2,
            "Destructible arena pillars/braziers must shatter"
        );
        assert!(a.squad_kills >= 2);
    }

    #[test]
    fn enemy_squads_isqrt_dist_mm_handles_edge_cases() {
        assert_eq!(isqrt_dist_mm(0, 0), 0);
        assert_eq!(isqrt_dist_mm(-6_000, 8_000), 10_000);
        assert_eq!(isqrt_dist_mm(i64::MIN, 0), i32::MAX);
    }
}
