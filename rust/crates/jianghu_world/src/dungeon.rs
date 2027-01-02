//! Deterministic Elden Ring-style PCG Underground Tomb-City Dungeon Generator (`M34`).
//!
//! Pure integer/fixed-point simulation module (zero SceneTree/Bevy dependencies, deterministic via
//! `RngService` / `RngStreamId::World`). Generates interconnected subterranean tomb-cities across
//! the entire Northern Song world with:
//!   - 5 world-wide secret overworld entrances seamlessly reachable from cities & strongholds
//!   - Branching PCG room graphs that visibly reshuffle on every farm reset (`run_index += 1`)
//!   - Interactive puzzles (Bagua pressure plates, Oil-brazier elemental conduits, breakable secret
//!     illusion walls hiding treasure alcoves, Elden Ring shortcut loop levers & timed flame grates)
//!   - 3 unique multi-phase Boss archetypes with explicit weapon & elemental-substance weaknesses
//!   - Transparent basis-point tiered farmable loot drop tables (zero P2W!)

use crate::settlement::{PropKind, WorldRegionId};
use jianghu_core::{RngService, RngStreamId, WeaponClass};
use serde::{Deserialize, Serialize};

/// Dedicated unobstructed subterranean world quadrant (`z = -360 m`, 82 m beyond the overworld
/// border) so the angled isometric camera NEVER clips through overworld trees, roofs, or terrain!
pub const TOMB_ORIGIN_X_MM: i32 = 0;
pub const TOMB_ORIGIN_Z_MM: i32 = -360_000;
pub const TOMB_FLOOR_Y_MM: i32 = -18_000;
pub const TOMB_WALL_H_MM: i32 = 3_600;

/// 5 world-wide secret Underground Tomb-City sites hidden across the Northern Song open world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum TombSiteId {
    QingheCrypt = 0,
    SuzhouWaterCrypt = 1,
    WudangStarCavern = 2,
    WindcliffCatacombs = 3,
    QilianDragonTomb = 4,
    /// M83 Stormveil-Grade Yanyun Frontier Citadel Secret Basement Crypt (`燕云地宫 · 铁浮屠玄陵`).
    YanyunFortressCrypt = 5,
}

impl TombSiteId {
    pub const ALL: [Self; 6] = [
        Self::QingheCrypt,
        Self::SuzhouWaterCrypt,
        Self::WudangStarCavern,
        Self::WindcliffCatacombs,
        Self::QilianDragonTomb,
        Self::YanyunFortressCrypt,
    ];

    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::SuzhouWaterCrypt,
            2 => Self::WudangStarCavern,
            3 => Self::WindcliffCatacombs,
            4 => Self::QilianDragonTomb,
            5 => Self::YanyunFortressCrypt,
            _ => Self::QingheCrypt,
        }
    }

    pub const fn meta(self) -> TombSiteMeta {
        match self {
            Self::QingheCrypt => TombSiteMeta {
                site: self,
                region: WorldRegionId::NorthernFrontier,
                name_zh: "清河古墓 · 玄甲地宫",
                subtitle_zh: "黑风外哨暗陵 · 镇陵玄甲将军",
                entrance_x_mm: -34_000,
                entrance_z_mm: -40_800,
                boss_kind: TombBossKind::XuanjiaGeneral,
                theme_rgb: [0.16, 0.24, 0.26],
                accent_rgb: [0.24, 0.88, 0.72],
            },
            Self::SuzhouWaterCrypt => TombSiteMeta {
                site: self,
                region: WorldRegionId::SuzhouPeachTerrace,
                name_zh: "姑苏沉渊 · 冰魄水冢",
                subtitle_zh: "桃花崖下古墓 · 玄冥冰魄圣女",
                entrance_x_mm: -34_500,
                entrance_z_mm: 184_500,
                boss_kind: TombBossKind::FrostWraithMatriarch,
                theme_rgb: [0.14, 0.22, 0.34],
                accent_rgb: [0.42, 0.86, 1.00],
            },
            Self::WudangStarCavern => TombSiteMeta {
                site: self,
                region: WorldRegionId::WudangPeak,
                name_zh: "武当星窟 · 太极玄陵",
                subtitle_zh: "紫霄绝壁秘窟 · 星宿玄冥护法",
                entrance_x_mm: -96_000,
                entrance_z_mm: 62_000,
                boss_kind: TombBossKind::FrostWraithMatriarch,
                theme_rgb: [0.16, 0.18, 0.30],
                accent_rgb: [0.58, 0.72, 1.00],
            },
            Self::WindcliffCatacombs => TombSiteMeta {
                site: self,
                region: WorldRegionId::WindcliffCitadel,
                name_zh: "岚关渊冢 · 镇岳地城",
                subtitle_zh: "听风悬城密道 · 岚关镇岳将",
                entrance_x_mm: -118_000,
                entrance_z_mm: -96_000,
                boss_kind: TombBossKind::XuanjiaGeneral,
                theme_rgb: [0.20, 0.18, 0.18],
                accent_rgb: [0.96, 0.56, 0.22],
            },
            Self::QilianDragonTomb => TombSiteMeta {
                site: self,
                region: WorldRegionId::QilianWilds,
                name_zh: "祁连沙冢 · 赤焰龙陵",
                subtitle_zh: "月牙古峡秘陵 · 赤焰地龙妖王",
                entrance_x_mm: 168_000,
                entrance_z_mm: -104_000,
                boss_kind: TombBossKind::CinderWyrmSovereign,
                theme_rgb: [0.28, 0.16, 0.12],
                accent_rgb: [1.00, 0.46, 0.16],
            },
            Self::YanyunFortressCrypt => TombSiteMeta {
                site: self,
                region: WorldRegionId::YanyunPass,
                name_zh: "燕云地宫 · 铁浮屠玄陵",
                subtitle_zh: "居庸雄关秘道 · 镇岳铁浮屠幽冥战尊",
                entrance_x_mm: -662_500,
                entrance_z_mm: -3_908_200,
                boss_kind: TombBossKind::IronPagodaDreadlord,
                theme_rgb: [0.18, 0.16, 0.22],
                accent_rgb: [1.00, 0.36, 0.18],
            },
        }
    }

    /// Wave-22 (`W22-2`): Maps each legacy Tomb-City site to its concealed surface disguise.
    pub const fn entrance_disguise(self) -> crate::secret_dungeons::SecretEntranceKind {
        use crate::secret_dungeons::SecretEntranceKind;
        match self {
            Self::QingheCrypt => SecretEntranceKind::DisguisedDryWell,
            Self::SuzhouWaterCrypt => SecretEntranceKind::WaterfallCavern,
            Self::WudangStarCavern => SecretEntranceKind::RotatableBuddhistShrine,
            Self::WindcliffCatacombs => SecretEntranceKind::CliffsideCrevice,
            Self::QilianDragonTomb => SecretEntranceKind::SunkenCanalSluiceGrate,
            Self::YanyunFortressCrypt => SecretEntranceKind::HearthstoneCellarTrapdoor,
        }
    }

    /// Wave-22 (`W22-2`): Links a legacy Tomb-City region to its deeper Wave-22 secret realm.
    pub const fn linked_secret_realm(self) -> Option<crate::secret_dungeons::SecretRealmId> {
        use crate::secret_dungeons::SecretRealmId;
        match self {
            Self::QingheCrypt => Some(SecretRealmId::QimenEightGateMaze),
            Self::SuzhouWaterCrypt => Some(SecretRealmId::SunkenLotusPagodaRuins),
            Self::WudangStarCavern => Some(SecretRealmId::BaguaShiftingLabyrinth),
            Self::WindcliffCatacombs => Some(SecretRealmId::CliffsideAncestralCrypts),
            Self::QilianDragonTomb => None,
            Self::YanyunFortressCrypt => Some(SecretRealmId::IronForgeCatacombPrison),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TombSiteMeta {
    pub site: TombSiteId,
    pub region: WorldRegionId,
    pub name_zh: &'static str,
    pub subtitle_zh: &'static str,
    pub entrance_x_mm: i32,
    pub entrance_z_mm: i32,
    pub boss_kind: TombBossKind,
    pub theme_rgb: [f32; 3],
    pub accent_rgb: [f32; 3],
}

/// 3 distinct multi-phase Boss archetypes with unique combat styles & build-counter weaknesses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum TombBossKind {
    /// Heavy ironclad terracotta general: devastating slow earthshatter slams;
    /// Weak to Lightning / ElectrifiedWater (+65% poise), Polearms/Staff (`Qiang`/`Tiegon`), & Parry!
    XuanjiaGeneral = 0,
    /// Swift teleporting frost-hex sorceress: summons IceSheet pools & icicle barrages;
    /// Weak to Fire / FireSea oil-melt (2.0x burst), Twin Daggers / Iron Fan (`Shuangbi`/`Tieshan`)!
    FrostWraithMatriarch = 1,
    /// Mythic subterranean ember dragon: flame breath cones, tail whirl & CharcoalEmbers;
    /// Weak to Water / Frost SteamCloud blind (1.85x crit), Swords/Sabers (`Jian`/`Dadao`) & Aerial Plunge!
    CinderWyrmSovereign = 2,
    /// M83 Apex Song Frontier Citadel-Crypt Warlord (`镇岳铁浮屠 · 幽冥战尊`): 3-phase lamellar dreadnought;
    /// Weak to Citadel 3-Piece Set Synergy (+32% posture break), Polearms/Swords (`Qiang`/`Jian`), & Frost/Xuan Shred!
    IronPagodaDreadlord = 3,
}

#[derive(Clone, Copy, Debug)]
pub struct TombBossProfile {
    pub name_zh: &'static str,
    pub title_zh: &'static str,
    pub weakness_zh: &'static str,
    pub unique_relic_zh: &'static str,
    pub max_hp: i32,
    pub max_poise: i32,
    pub atk_dmg: i32,
    pub preferred_weapons: [WeaponClass; 2],
    /// `0 = Lightning/Electrified`, `1 = Fire/FireSea`, `2 = Water/Frost/Steam`.
    pub weak_element_code: u8,
    pub resistant_element_code: u8,
}

impl TombBossKind {
    pub const fn profile(self) -> TombBossProfile {
        match self {
            Self::XuanjiaGeneral => TombBossProfile {
                name_zh: "镇陵玄甲将军",
                title_zh: "铁衣震岳 · 二阶重甲霸主",
                weakness_zh: "弱点：雷/水导电(+65%破架) · 长枪/盘龙棍破甲 · 弹反立破霸体",
                unique_relic_zh: "玄甲镇陵枪",
                max_hp: 1_280,
                max_poise: 420,
                atk_dmg: 64,
                preferred_weapons: [WeaponClass::Qiang, WeaponClass::Tiegon],
                weak_element_code: 0,
                resistant_element_code: 2,
            },
            Self::FrostWraithMatriarch => TombBossProfile {
                name_zh: "玄冥冰魄圣女",
                title_zh: "寒泉幻影 · 冰盾咒术尊主",
                weakness_zh: "弱点：烈火/桐油火海(2.0x融冰爆发) · 双匕/铁扇连斩打断施法",
                unique_relic_zh: "玄冥冰魄扇",
                max_hp: 1_040,
                max_poise: 320,
                atk_dmg: 58,
                preferred_weapons: [WeaponClass::Shuangbi, WeaponClass::Tieshan],
                weak_element_code: 1,
                resistant_element_code: 2,
            },
            Self::CinderWyrmSovereign => TombBossProfile {
                name_zh: "赤焰地龙妖王",
                title_zh: "九渊应龙 · 灼炎鳞甲妖尊",
                weakness_zh: "弱点：水/寒霜蒸汽(1.85x灼目破核) · 长剑/斩马刀 · 苍龙/轻功斩",
                unique_relic_zh: "赤焰苍龙剑",
                max_hp: 1_460,
                max_poise: 460,
                atk_dmg: 72,
                preferred_weapons: [WeaponClass::Jian, WeaponClass::Dadao],
                weak_element_code: 2,
                resistant_element_code: 1,
            },
            Self::IronPagodaDreadlord => TombBossProfile {
                name_zh: "镇岳铁浮屠 · 幽冥战尊",
                title_zh: "燕云秘陵 · 三阶重甲霸主",
                weakness_zh: "弱点：镇岳玄甲三件套共鸣(+32%破架) · 长枪/长剑 · 寒霜玄雷减抗",
                unique_relic_zh: "镇岳方天画戟",
                max_hp: 1_680,
                max_poise: 520,
                atk_dmg: 78,
                preferred_weapons: [WeaponClass::Qiang, WeaponClass::Jian],
                weak_element_code: 0,
                resistant_element_code: 1,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TombRoomRole {
    EntryShrine,
    GuardHall,
    PuzzleSanctum,
    SecretAlcove,
    ShortcutGallery,
    BossVestibule,
    BossVault,
}

#[derive(Clone, Debug)]
pub struct TombRoomDef {
    pub id: u8,
    pub role: TombRoomRole,
    pub name_zh: &'static str,
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
}

impl TombRoomDef {
    #[inline]
    pub fn contains(&self, x_mm: i32, z_mm: i32) -> bool {
        x_mm >= self.min_x && x_mm <= self.max_x && z_mm >= self.min_z && z_mm <= self.max_z
    }

    #[inline]
    pub fn center(&self) -> (i32, i32) {
        ((self.min_x + self.max_x) / 2, (self.min_z + self.max_z) / 2)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TombPuzzleKind {
    /// Step on glowing Bagua stone floor plate (`八卦踏石`)
    BaguaPlate,
    /// Ignite oil brazier via `KeyF` or Fire/Oil substance chemistry (`引火油鼎`)
    OilBrazier,
    /// Pull Elden Ring shortcut iron winch (`回廊铁掣`) opening loop back to Entry Shrine
    ShortcutWinch,
    /// Attack/smash faintly glowing cracked illusion wall (`裂纹暗壁`) hiding Secret Reliquary
    CrackedSecretWall,
}

#[derive(Clone, Debug)]
pub struct TombPuzzleNode {
    pub id: u8,
    pub kind: TombPuzzleKind,
    pub label_zh: &'static str,
    pub x_mm: i32,
    pub z_mm: i32,
    pub radius_mm: i32,
    pub solved: bool,
}

#[derive(Clone, Debug)]
pub struct TombGateDef {
    pub id: u8,
    pub label_zh: &'static str,
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
    pub is_boss_seal: bool,
    pub opened: bool,
}

#[derive(Clone, Debug)]
pub struct TombTrapGrate {
    pub id: u8,
    pub x_mm: i32,
    pub z_mm: i32,
    pub radius_mm: i32,
    pub period_ticks: u16,
    pub phase_ticks: u16,
}

#[derive(Clone, Debug)]
pub struct TombChestDef {
    pub id: u8,
    pub label_zh: &'static str,
    pub x_mm: i32,
    pub z_mm: i32,
    pub is_secret_epic: bool,
    pub opened: bool,
}

#[derive(Clone, Debug)]
pub struct TombPropPlacement {
    pub kind: PropKind,
    pub x_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
}

#[derive(Clone, Debug)]
pub struct TombPillarDef {
    pub x_mm: i32,
    pub z_mm: i32,
}

#[derive(Clone, Debug)]
pub struct TombMobSpawn {
    pub x_mm: i32,
    pub z_mm: i32,
    pub is_elite: bool,
}

/// M88 — Pure fixed-point rotatable Song bronze mirror stand (`青铜八卦聚光镜`).
/// `yaw_octant` is quantized in `0..=7` (`45°` steps: `0=+X, 1=+X/-Z, 2=-Z, 3=-X/-Z, 4=-X, 5=-X/+Z, 6=+Z, 7=+X/+Z`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TombMirrorRelay {
    pub id: u8,
    pub label_zh: &'static str,
    pub x_mm: i32,
    pub z_mm: i32,
    pub yaw_octant: u8,
    pub target_octant: u8,
    pub lit: bool,
}

/// Pure fixed-point active optical beam segment traced between skylight oculus, mirrors & jade seal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TombLightSegment {
    pub x0_mm: i32,
    pub z0_mm: i32,
    pub x1_mm: i32,
    pub z1_mm: i32,
    pub active: bool,
}

/// M88 — Deterministic multi-mirror optical beam puzzle inside every PCG Underground Tomb-City.
#[derive(Clone, Debug)]
pub struct TombLightBeamPuzzle {
    pub oculus_x_mm: i32,
    pub oculus_z_mm: i32,
    pub seal_x_mm: i32,
    pub seal_z_mm: i32,
    pub mirrors: [TombMirrorRelay; 3],
    pub segments: [TombLightSegment; 4],
    pub lit_mirrors: u8,
    pub seal_unlocked: bool,
    pub relic_vault_claimed: bool,
}

impl TombLightBeamPuzzle {
    /// Deterministically recomputes the 4-segment optical beam chain from integer octant states.
    pub fn evaluate_chain(&mut self) -> (u8, bool) {
        for m in &mut self.mirrors {
            m.yaw_octant &= 7;
            m.lit = false;
        }
        // Mirror 0 always receives the vertical skylight oculus shaft.
        self.mirrors[0].lit = true;
        self.segments[0] = TombLightSegment {
            x0_mm: self.oculus_x_mm,
            z0_mm: self.oculus_z_mm,
            x1_mm: self.mirrors[0].x_mm,
            z1_mm: self.mirrors[0].z_mm,
            active: true,
        };

        let m0_ok = self.mirrors[0].yaw_octant == self.mirrors[0].target_octant;
        self.segments[1] = TombLightSegment {
            x0_mm: self.mirrors[0].x_mm,
            z0_mm: self.mirrors[0].z_mm,
            x1_mm: self.mirrors[1].x_mm,
            z1_mm: self.mirrors[1].z_mm,
            active: m0_ok,
        };
        if m0_ok {
            self.mirrors[1].lit = true;
        }

        let m1_ok = m0_ok && self.mirrors[1].yaw_octant == self.mirrors[1].target_octant;
        self.segments[2] = TombLightSegment {
            x0_mm: self.mirrors[1].x_mm,
            z0_mm: self.mirrors[1].z_mm,
            x1_mm: self.mirrors[2].x_mm,
            z1_mm: self.mirrors[2].z_mm,
            active: m1_ok,
        };
        if m1_ok {
            self.mirrors[2].lit = true;
        }

        let m2_ok = m1_ok && self.mirrors[2].yaw_octant == self.mirrors[2].target_octant;
        self.segments[3] = TombLightSegment {
            x0_mm: self.mirrors[2].x_mm,
            z0_mm: self.mirrors[2].z_mm,
            x1_mm: self.seal_x_mm,
            z1_mm: self.seal_z_mm,
            active: m2_ok,
        };

        self.lit_mirrors = u8::from(self.mirrors[0].lit)
            + u8::from(self.mirrors[1].lit)
            + u8::from(self.mirrors[2].lit);
        self.seal_unlocked = m2_ok;
        (self.lit_mirrors, self.seal_unlocked)
    }

    /// Rotates mirror `idx` (`0..=2`) by `+45°` (1 octant) and re-evaluates the optical chain.
    pub fn rotate_mirror(&mut self, idx: usize) -> (u8, bool) {
        if let Some(m) = self.mirrors.get_mut(idx) {
            m.yaw_octant = (m.yaw_octant + 1) & 7;
        }
        self.evaluate_chain()
    }

    /// Snaps the next misaligned mirror (`0 -> 1 -> 2`) cleanly into alignment and re-evaluates.
    /// Returns `Some(mirror_id)` if a mirror was aligned, or `None` if already fully solved.
    pub fn align_next_mirror(&mut self) -> Option<u8> {
        for m in &mut self.mirrors {
            if m.yaw_octant != m.target_octant {
                m.yaw_octant = m.target_octant;
                let id = m.id;
                self.evaluate_chain();
                return Some(id);
            }
        }
        None
    }
}

/// Complete deterministic PCG Underground Tomb-City layout generated for `(world_seed, site, run_index)`.
#[derive(Clone, Debug)]
pub struct TombDungeonLayout {
    pub site: TombSiteId,
    pub run_index: u32,
    pub pcg_seed: u64,
    pub branch_sign: i32, // -1 or +1 flipping West/East puzzle & shortcut wings across runs!
    pub origin_x_mm: i32,
    pub origin_z_mm: i32,
    pub entry_spawn_x_mm: i32,
    pub entry_spawn_z_mm: i32,
    pub reset_shrine_x_mm: i32,
    pub reset_shrine_z_mm: i32,
    pub rooms: Vec<TombRoomDef>,
    pub pillars: Vec<TombPillarDef>,
    pub puzzles: Vec<TombPuzzleNode>,
    pub gates: Vec<TombGateDef>,
    pub traps: Vec<TombTrapGrate>,
    pub chests: Vec<TombChestDef>,
    pub props: Vec<TombPropPlacement>,
    pub mob_spawns: Vec<TombMobSpawn>,
    /// M88 Interactive 3-mirror skylight optical beam puzzle inside `PuzzleSanctum`.
    pub light_puzzle: TombLightBeamPuzzle,
    pub boss_x_mm: i32,
    pub boss_z_mm: i32,
    pub boss_kind: TombBossKind,
}

impl TombDungeonLayout {
    /// Generates a deterministic, playable, connected 7-room Elden Ring-style Tomb-City layout
    /// using `RngService` (`RngStreamId::World`). Each `run_index` varies branch polarity, room
    /// proportions, secret-wall placement, trap cadence, and tactical substance props!
    pub fn generate(world_seed: u64, site: TombSiteId, run_index: u32) -> Self {
        let meta = site.meta();
        let pcg_seed = world_seed
            ^ ((site as u64)
                .wrapping_add(1)
                .wrapping_mul(0x9E37_79B9_7F4A_7C15))
            ^ (u64::from(run_index).wrapping_mul(0xBF58_476D_1CE4_E5B9));
        let mut rng = RngService::new(pcg_seed);
        let stream = rng.stream(RngStreamId::World);

        // Alternate or roll West/East wing flip so farm run #1 visibly differs from run #0!
        let branch_sign: i32 = if (run_index & 1) == 0 {
            if stream.chance_bps(5_000) { 1 } else { -1 }
        } else if stream.chance_bps(5_000) {
            -1
        } else {
            1
        };
        let hall_w_jitter = stream.range_i32(-600, 900);
        let puzzle_z_jitter = stream.range_i32(-800, 800);
        let secret_on_north = stream.chance_bps(5_000);
        let trap_period = stream.range_i32(96, 132) as u16;

        // Anchor subterranean tomb-city in its unobstructed deep-cavern quadrant (`0, -18 m, -360 m`)
        // strictly clear of all overworld buildings, trees, and terrain!
        let ox = TOMB_ORIGIN_X_MM;
        let oz = TOMB_ORIGIN_Z_MM;

        let mut rooms = Vec::with_capacity(11);
        // Room 0: Entry Antechamber & Reset Shrine (`归墟石龛`)
        rooms.push(TombRoomDef {
            id: 0,
            role: TombRoomRole::EntryShrine,
            name_zh: "地宫玄关 · 归墟石龛",
            min_x: ox - 5_400,
            max_x: ox + 5_400,
            min_z: oz - 10_000,
            max_z: oz - 1_200,
        });
        // Corridor 0->1
        rooms.push(TombRoomDef {
            id: 10,
            role: TombRoomRole::GuardHall,
            name_zh: "玄石甬道",
            min_x: ox - 2_300,
            max_x: ox + 2_300,
            min_z: oz - 15_000,
            max_z: oz - 9_600,
        });
        // Room 1: Catacomb Guard Hall (`殉葬兵俑厅`)
        let r1_hw = 7_000 + hall_w_jitter;
        rooms.push(TombRoomDef {
            id: 1,
            role: TombRoomRole::GuardHall,
            name_zh: "殉葬兵俑厅",
            min_x: ox - r1_hw,
            max_x: ox + r1_hw,
            min_z: oz - 26_000,
            max_z: oz - 14_600,
        });

        // Wing A (Puzzle Sanctum on `branch_sign` side): corridor + chamber
        let p_cx = ox + branch_sign * 15_400;
        let p_cz = oz - 20_400 + puzzle_z_jitter;
        let p_c_min_x = if branch_sign > 0 {
            ox + r1_hw - 600
        } else {
            p_cx + 4_800
        };
        let p_c_max_x = if branch_sign > 0 {
            p_cx - 4_800
        } else {
            ox - r1_hw + 600
        };
        rooms.push(TombRoomDef {
            id: 11,
            role: TombRoomRole::PuzzleSanctum,
            name_zh: "五行暗廊",
            min_x: p_c_min_x.min(p_c_max_x),
            max_x: p_c_min_x.max(p_c_max_x),
            min_z: p_cz - 2_200,
            max_z: p_cz + 2_200,
        });
        rooms.push(TombRoomDef {
            id: 2,
            role: TombRoomRole::PuzzleSanctum,
            name_zh: "五行机关密室",
            min_x: p_cx - 5_600,
            max_x: p_cx + 5_600,
            min_z: p_cz - 5_400,
            max_z: p_cz + 5_400,
        });

        // Wing B (Elden Ring Shortcut Loop + Trap Gauntlet on `-branch_sign` side)
        let s_cx = ox - branch_sign * 13_600;
        let s_c_min_x = if branch_sign > 0 {
            s_cx + 3_400
        } else {
            ox + r1_hw - 600
        };
        let s_c_max_x = if branch_sign > 0 {
            ox - r1_hw + 600
        } else {
            s_cx - 3_400
        };
        rooms.push(TombRoomDef {
            id: 12,
            role: TombRoomRole::ShortcutGallery,
            name_zh: "机关回廊",
            min_x: s_c_min_x.min(s_c_max_x),
            max_x: s_c_min_x.max(s_c_max_x),
            min_z: oz - 22_400,
            max_z: oz - 18_000,
        });
        rooms.push(TombRoomDef {
            id: 4,
            role: TombRoomRole::ShortcutGallery,
            name_zh: "回廊捷径道",
            min_x: s_cx - 4_200,
            max_x: s_cx + 4_200,
            min_z: oz - 22_800,
            max_z: oz - 4_200,
        });
        // Shortcut return bridge joining Room 4 straight back into Room 0!
        let sh_min_x = if branch_sign > 0 {
            s_cx + 3_600
        } else {
            ox + 4_800
        };
        let sh_max_x = if branch_sign > 0 {
            ox - 4_800
        } else {
            s_cx - 3_600
        };
        rooms.push(TombRoomDef {
            id: 13,
            role: TombRoomRole::ShortcutGallery,
            name_zh: "暗门捷径",
            min_x: sh_min_x.min(sh_max_x),
            max_x: sh_min_x.max(sh_max_x),
            min_z: oz - 7_600,
            max_z: oz - 3_800,
        });

        // Secret Treasure Alcove hidden behind Cracked Illusion Wall off Puzzle Sanctum!
        let sec_z_dir = if secret_on_north { -1 } else { 1 };
        let sec_cz = p_cz + sec_z_dir * 8_600;
        rooms.push(TombRoomDef {
            id: 3,
            role: TombRoomRole::SecretAlcove,
            name_zh: "暗壁藏珍窟",
            min_x: p_cx - 3_600,
            max_x: p_cx + 3_600,
            min_z: sec_cz - 3_400,
            max_z: sec_cz + 3_400,
        });

        // Room 5: Boss Vestibule (`陵殿前廊`)
        rooms.push(TombRoomDef {
            id: 5,
            role: TombRoomRole::BossVestibule,
            name_zh: "陵殿前廊",
            min_x: ox - 3_200,
            max_x: ox + 3_200,
            min_z: oz - 33_200,
            max_z: oz - 25_600,
        });

        // Room 6: Grand Imperial Boss Vault (`地宫主陵殿`, 18 m x 16 m pillared arena!)
        let boss_z_center = oz - 41_400;
        rooms.push(TombRoomDef {
            id: 6,
            role: TombRoomRole::BossVault,
            name_zh: "地宫主陵殿",
            min_x: ox - 9_400,
            max_x: ox + 9_400,
            min_z: boss_z_center - 8_200,
            max_z: boss_z_center + 8_600,
        });

        // Interactive Puzzles (Bagua Plate + Oil-Brazier Conduit + Cracked Secret Wall + Shortcut Winch)
        let wall_z = p_cz + sec_z_dir * 5_350;
        let puzzles = vec![
            TombPuzzleNode {
                id: 0,
                kind: TombPuzzleKind::BaguaPlate,
                label_zh: "八卦踏石阵",
                x_mm: p_cx - branch_sign * 2_000,
                z_mm: p_cz - 1_600,
                radius_mm: 1_550,
                solved: false,
            },
            TombPuzzleNode {
                id: 1,
                kind: TombPuzzleKind::OilBrazier,
                label_zh: "镇陵引火油鼎",
                x_mm: p_cx + branch_sign * 2_200,
                z_mm: p_cz + 1_500,
                radius_mm: 2_200,
                solved: false,
            },
            TombPuzzleNode {
                id: 2,
                kind: TombPuzzleKind::CrackedSecretWall,
                label_zh: "裂纹暗壁（击碎现秘藏）",
                x_mm: p_cx,
                z_mm: wall_z,
                radius_mm: 2_300,
                solved: false,
            },
            TombPuzzleNode {
                id: 3,
                kind: TombPuzzleKind::ShortcutWinch,
                label_zh: "回廊铁掣（开捷径）",
                x_mm: s_cx,
                z_mm: oz - 8_800,
                radius_mm: 2_000,
                solved: false,
            },
        ];

        // Gates: Gate 0 = Boss Vault Seal Gate (unlocks when BaguaPlate + OilBrazier solved);
        // Gate 1 = Shortcut Portcullis looping back to Entry Shrine;
        // Gate 2 = Cracked Secret Wall barrier (shatters when Puzzle 2 solved)
        let sh_gate_x = if branch_sign > 0 {
            ox - 5_500
        } else {
            ox + 5_500
        };
        let gates = vec![
            TombGateDef {
                id: 0,
                label_zh: "主陵玄铁封印门",
                min_x: ox - 3_200,
                max_x: ox + 3_200,
                min_z: oz - 33_400,
                max_z: oz - 32_400,
                is_boss_seal: true,
                opened: false,
            },
            TombGateDef {
                id: 1,
                label_zh: "玄关捷径铁闸",
                min_x: sh_gate_x - 500,
                max_x: sh_gate_x + 500,
                min_z: oz - 7_600,
                max_z: oz - 3_800,
                is_boss_seal: false,
                opened: false,
            },
            TombGateDef {
                id: 2,
                label_zh: "裂纹暗壁",
                min_x: p_cx - 3_400,
                max_x: p_cx + 3_400,
                min_z: wall_z - 450,
                max_z: wall_z + 450,
                is_boss_seal: false,
                opened: false,
            },
        ];

        // Timed Floor Flame/Qi Trap Grates along Shortcut Gallery
        let traps = vec![
            TombTrapGrate {
                id: 0,
                x_mm: s_cx,
                z_mm: oz - 16_200,
                radius_mm: 1_750,
                period_ticks: trap_period,
                phase_ticks: 0,
            },
            TombTrapGrate {
                id: 1,
                x_mm: s_cx,
                z_mm: oz - 11_800,
                radius_mm: 1_750,
                period_ticks: trap_period,
                phase_ticks: trap_period / 2,
            },
        ];

        // Treasure Chests (Secret Epic Reliquary + Shortcut Rare Coffer)
        let chests = vec![
            TombChestDef {
                id: 0,
                label_zh: "暗壁秘藏金匣（+2.5%爆率）",
                x_mm: p_cx,
                z_mm: sec_cz + sec_z_dir * 800,
                is_secret_epic: true,
                opened: false,
            },
            TombChestDef {
                id: 1,
                label_zh: "回廊兵备宝匣",
                x_mm: s_cx - branch_sign * 1_600,
                z_mm: oz - 20_400,
                is_secret_epic: false,
                opened: false,
            },
        ];

        // Carved Stone Pillars framing Entry, Guard Hall & Grand Boss Vault
        let pillars = vec![
            TombPillarDef {
                x_mm: ox - 4_200,
                z_mm: oz - 17_200,
            },
            TombPillarDef {
                x_mm: ox + 4_200,
                z_mm: oz - 17_200,
            },
            TombPillarDef {
                x_mm: ox - 4_200,
                z_mm: oz - 23_400,
            },
            TombPillarDef {
                x_mm: ox + 4_200,
                z_mm: oz - 23_400,
            },
            TombPillarDef {
                x_mm: ox - 6_600,
                z_mm: boss_z_center - 5_200,
            },
            TombPillarDef {
                x_mm: ox + 6_600,
                z_mm: boss_z_center - 5_200,
            },
            TombPillarDef {
                x_mm: ox - 6_600,
                z_mm: boss_z_center + 5_200,
            },
            TombPillarDef {
                x_mm: ox + 6_600,
                z_mm: boss_z_center + 5_200,
            },
        ];

        // Tactical Interactive Substance Props inside the Tomb & Boss Arena (Oil Vats, Water Cisterns,
        // Braziers, Incense Censers & Jade Pedestals for exploiting elemental boss weaknesses!)
        let props = vec![
            TombPropPlacement {
                kind: PropKind::OilPressVat,
                x_mm: p_cx + branch_sign * 1_200,
                z_mm: p_cz + 600,
                yaw_u16: 0,
            },
            TombPropPlacement {
                kind: PropKind::BronzeBrazier,
                x_mm: ox - 3_600,
                z_mm: oz - 5_400,
                yaw_u16: 0,
            },
            TombPropPlacement {
                kind: PropKind::BronzeBrazier,
                x_mm: ox + 3_600,
                z_mm: oz - 5_400,
                yaw_u16: 0,
            },
            TombPropPlacement {
                kind: PropKind::WaterCistern,
                x_mm: ox - 5_400,
                z_mm: boss_z_center + 1_400,
                yaw_u16: 0,
            },
            TombPropPlacement {
                kind: PropKind::OilPressVat,
                x_mm: ox + 5_400,
                z_mm: boss_z_center + 1_400,
                yaw_u16: 16_384,
            },
            TombPropPlacement {
                kind: PropKind::IncenseCenser,
                x_mm: ox,
                z_mm: boss_z_center - 6_400,
                yaw_u16: 0,
            },
        ];

        // Tomb Guard Mob Spawns in Guard Hall & Puzzle Wing
        let mob_spawns = vec![
            TombMobSpawn {
                x_mm: ox - 2_600,
                z_mm: oz - 19_800,
                is_elite: false,
            },
            TombMobSpawn {
                x_mm: ox + 2_600,
                z_mm: oz - 20_600,
                is_elite: false,
            },
            TombMobSpawn {
                x_mm: p_cx,
                z_mm: p_cz - 2_200,
                is_elite: true,
            },
        ];

        // M88 Interactive 3-Mirror Skylight Optical Beam Puzzle inside `PuzzleSanctum`
        let m0_target: u8 = if branch_sign > 0 { 0 } else { 4 };
        let m1_target: u8 = 2; // North (-Z)
        let m2_target: u8 = if branch_sign > 0 { 4 } else { 0 };
        let m0_off = (stream.range_i32(1, 3) as u8) & 7;
        let m1_off = (stream.range_i32(2, 5) as u8) & 7;
        let m2_off = (stream.range_i32(1, 4) as u8) & 7;
        let mut light_puzzle = TombLightBeamPuzzle {
            oculus_x_mm: p_cx - branch_sign * 3_400,
            oculus_z_mm: p_cz + 2_600,
            seal_x_mm: p_cx,
            seal_z_mm: p_cz - 3_200,
            mirrors: [
                TombMirrorRelay {
                    id: 0,
                    label_zh: "青铜聚光镜 · 乾",
                    x_mm: p_cx - branch_sign * 3_400,
                    z_mm: p_cz + 2_600,
                    yaw_octant: (m0_target + m0_off) & 7,
                    target_octant: m0_target,
                    lit: true,
                },
                TombMirrorRelay {
                    id: 1,
                    label_zh: "青铜聚光镜 · 离",
                    x_mm: p_cx + branch_sign * 3_400,
                    z_mm: p_cz + 2_600,
                    yaw_octant: (m1_target + m1_off) & 7,
                    target_octant: m1_target,
                    lit: false,
                },
                TombMirrorRelay {
                    id: 2,
                    label_zh: "青铜聚光镜 · 巽",
                    x_mm: p_cx + branch_sign * 3_400,
                    z_mm: p_cz - 3_200,
                    yaw_octant: (m2_target + m2_off) & 7,
                    target_octant: m2_target,
                    lit: false,
                },
            ],
            segments: [TombLightSegment {
                x0_mm: 0,
                z0_mm: 0,
                x1_mm: 0,
                z1_mm: 0,
                active: false,
            }; 4],
            lit_mirrors: 1,
            seal_unlocked: false,
            relic_vault_claimed: false,
        };
        light_puzzle.evaluate_chain();

        Self {
            site,
            run_index,
            pcg_seed,
            branch_sign,
            origin_x_mm: ox,
            origin_z_mm: oz,
            entry_spawn_x_mm: ox,
            entry_spawn_z_mm: oz - 3_800,
            reset_shrine_x_mm: ox + 2_800,
            reset_shrine_z_mm: oz - 4_200,
            rooms,
            pillars,
            puzzles,
            gates,
            traps,
            chests,
            props,
            mob_spawns,
            light_puzzle,
            boss_x_mm: ox,
            boss_z_mm: boss_z_center - 2_400,
            boss_kind: meta.boss_kind,
        }
    }

    /// Returns whether `(x_mm, z_mm)` is walkable inside the subterranean PCG room/corridor union
    /// and not blocked by any closed Tomb Gate / unshattered Secret Wall.
    pub fn is_walkable(&self, x_mm: i32, z_mm: i32) -> bool {
        let in_room = self.rooms.iter().any(|r| r.contains(x_mm, z_mm));
        if !in_room {
            return false;
        }
        for g in &self.gates {
            if !g.opened
                && x_mm >= g.min_x - 320
                && x_mm <= g.max_x + 320
                && z_mm >= g.min_z - 320
                && z_mm <= g.max_z + 320
            {
                return false;
            }
        }
        true
    }

    pub fn room_name_at(&self, x_mm: i32, z_mm: i32) -> &'static str {
        self.rooms
            .iter()
            .find(|r| r.contains(x_mm, z_mm))
            .map_or("幽冥地宫", |r| r.name_zh)
    }

    pub fn boss_seal_unlocked(&self) -> bool {
        self.puzzles
            .iter()
            .filter(|p| {
                matches!(
                    p.kind,
                    TombPuzzleKind::BaguaPlate | TombPuzzleKind::OilBrazier
                )
            })
            .all(|p| p.solved)
    }
}

/// Transparent basis-point tiered Boss Drop Rate Table (100% deterministic via `RngStreamId::Loot`,
/// repeatable farmable, zero P2W!).
#[derive(Clone, Copy, Debug)]
pub struct BossDropTierSpec {
    pub tier: u8,
    pub label_zh: &'static str,
    pub base_rate_bps: u16,
    pub rarity_code: u8, // 0=Common, 1=Uncommon, 2=Rare, 3=Epic, 4=Mythic
}

pub const BOSS_DROP_TIERS: [BossDropTierSpec; 5] = [
    BossDropTierSpec {
        tier: 1,
        label_zh: "秘境锻材（保底）",
        base_rate_bps: 10_000, // 100.0%
        rarity_code: 0,
    },
    BossDropTierSpec {
        tier: 2,
        label_zh: "五行镶嵌灵玉",
        base_rate_bps: 6_800, // 68.0%
        rarity_code: 1,
    },
    BossDropTierSpec {
        tier: 3,
        label_zh: "精良地宫神兵",
        base_rate_bps: 3_600, // 36.0%
        rarity_code: 2,
    },
    BossDropTierSpec {
        tier: 4,
        label_zh: "绝世套装部件",
        base_rate_bps: 1_650, // 16.5%
        rarity_code: 3,
    },
    BossDropTierSpec {
        tier: 5,
        label_zh: "传世神兵遗珍（保底递增）",
        base_rate_bps: 550, // 5.5% base + secret chest luck + pity per clear
        rarity_code: 4,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pcg_tomb_generation_is_deterministic_and_varies_across_farm_runs() {
        let a = TombDungeonLayout::generate(42, TombSiteId::QingheCrypt, 0);
        let b = TombDungeonLayout::generate(42, TombSiteId::QingheCrypt, 0);
        assert_eq!(a.pcg_seed, b.pcg_seed);
        assert_eq!(a.branch_sign, b.branch_sign);
        assert_eq!(a.rooms.len(), b.rooms.len());
        assert!(a.is_walkable(a.entry_spawn_x_mm, a.entry_spawn_z_mm));
        // Boss gate blocks vestibule until puzzle solved
        assert!(!a.is_walkable(a.origin_x_mm, a.origin_z_mm - 32_900));

        // Resetting to run_index = 1 deterministically produces a fresh PCG seed/layout!
        let next = TombDungeonLayout::generate(42, TombSiteId::QingheCrypt, 1);
        assert_ne!(a.pcg_seed, next.pcg_seed);
        assert!(next.rooms.len() >= 10);
        assert_eq!(next.puzzles.len(), 4);
    }

    #[test]
    fn m88_bronze_mirror_beam_chain_solves_deterministically_and_unlocks_jade_seal() {
        for site in TombSiteId::ALL {
            let mut layout = TombDungeonLayout::generate(42, site, 0);
            let mirror = TombDungeonLayout::generate(42, site, 0);
            assert_eq!(layout.light_puzzle.mirrors, mirror.light_puzzle.mirrors);
            assert!(!layout.light_puzzle.seal_unlocked);
            assert_eq!(layout.light_puzzle.lit_mirrors, 1);
            assert!(layout.light_puzzle.segments[0].active);
            assert!(!layout.light_puzzle.segments[3].active);

            // Stepwise manual octant rotation solves Mirror 0 -> 1 -> 2 deterministically!
            for idx in 0..3 {
                let mut spins = 0;
                while layout.light_puzzle.mirrors[idx].yaw_octant
                    != layout.light_puzzle.mirrors[idx].target_octant
                {
                    layout.light_puzzle.rotate_mirror(idx);
                    spins += 1;
                    assert!(spins <= 8, "octant rotation must converge within 8 steps");
                }
            }
            assert_eq!(layout.light_puzzle.lit_mirrors, 3);
            assert!(layout.light_puzzle.seal_unlocked);
            assert!(layout.light_puzzle.segments.iter().all(|s| s.active));
        }
    }
}
