//! Wave-22 (`W22-2`) — Hidden Dungeons, Procedural BFS-Solvable Mazes, Underground Cities,
//! Ancient Overgrown Ruins & Multi-Step Concealed Secret Entrances (`隐秘地宫 · 迷宫 · 地下城 · 古遗址`).
//!
//! 100% pure deterministic integer/millimeter worldgen (ZERO `f32`/`f64`, ZERO `.sqrt()`,
//! ZERO `HashMap`/`HashSet`, ZERO SceneTree/Bevy coupling, reproducible from `(world_seed, realm, run_index)`):
//! - **12 distinct hidden subterranean & ruin sites (`SecretRealmId`)** distributed across 12 Song regions:
//!   - `3` **Multi-Level Dungeons** (3 vertical storeys, stair descents, vaulted guard halls, shortcut loop)
//!   - `3` **BFS-Solvable Procedural Labyrinthine Mazes** (`4×4` Growing-Tree carver + controlled cycle,
//!     `>= 3` real branching dead-ends, traps, hidden treasure alcoves, perimeter shortcut lever & farthest Boss Sanctum)
//!   - `3` **Underground Cities** (vaulted lantern plazas, pillars, subterranean canal bridges, hidden merchants & shrines)
//!   - `3` **Ancient Overgrown Ruins** (collapsed Tang cliffside Sword-Stele `剑庐` Temple, Sunken Lotus Pagoda, Pre-Song Observatory)
//! - **6 Concealed Entrance Disguises (`SecretEntranceKind`)** — NEVER plain open front doors:
//!   `WaterfallCavern`, `DisguisedDryWell`, `CliffsideCrevice`, `RotatableBuddhistShrine`,
//!   `HearthstoneCellarTrapdoor`, `SunkenCanalSluiceGrate`.
//! - **4 Multi-Step Interactive Puzzle Mechanisms (`SecretPuzzleKind`)**:
//!   `BaguaTrigramDial`, `WuXingBrazierSequence`, `HarmonicBellChimes`, `WeightedStelePlates`.
//! - **Strict Non-Spoiler Discovery Progression**: `DiscoveryStage::{Hidden, Clued, Revealed, Unsealed}`.

use crate::settlement::{PropKind, WorldRegionId};
use jianghu_core::{RngService, RngStreamId};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Exact count of distinct Wave-22 hidden subterranean & ancient ruin realms.
pub const SECRET_REALM_COUNT: usize = 12;

/// Dedicated unobstructed subterranean Z band (`-520 m`, strictly clear of overworld & `-360 m` tombs).
pub const SECRET_REALM_ORIGIN_Z_MM: i32 = -520_000;
/// Horizontal spacing between realm quadrants (`180 m`) so no two layouts ever overlap.
pub const SECRET_REALM_STRIDE_X_MM: i32 = 180_000;
/// Primary floor elevation for single-level subterranean vaults (`-24.0 m`).
pub const SECRET_REALM_BASE_Y_MM: i32 = -24_000;
/// Vertical storey pitch for multi-level dungeons (`6.0 m` per floor).
pub const SECRET_REALM_FLOOR_STEP_MM: i32 = 6_000;
/// Exact player collision radius (`400 mm`, matching `sim::PLAYER_RADIUS_MM`) enforced by all
/// secret-realm corridor walkability & geometry connectivity proofs.
pub const SECRET_REALM_WALK_RADIUS_MM: i32 = 400;

/// Strict non-spoiled progression state for every hidden dungeon, maze, underground city, or ruin.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[repr(u8)]
pub enum DiscoveryStage {
    /// Invisible on the world map and physically sealed; only subtle environmental tells exist nearby.
    #[default]
    Hidden = 0,
    /// First environmental clue inspected (draft/stele/crack/echo); rumors logged, entrance still sealed.
    Clued = 1,
    /// All environmental clues gathered; the concealed entrance mechanism & multi-step puzzle are exposed.
    Revealed = 2,
    /// Multi-step puzzle solved; secret portal physically opens and realm becomes enterable & mapped.
    Unsealed = 3,
}

impl DiscoveryStage {
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Clued,
            2 => Self::Revealed,
            3 => Self::Unsealed,
            _ => Self::Hidden,
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Hidden => "隐秘未现",
            Self::Clued => "初得端倪",
            Self::Revealed => "机关显露",
            Self::Unsealed => "秘门洞开",
        }
    }

    pub const fn label_en(self) -> &'static str {
        match self {
            Self::Hidden => "Hidden",
            Self::Clued => "Clued",
            Self::Revealed => "Revealed",
            Self::Unsealed => "Unsealed",
        }
    }
}

/// Four distinct architectural archetypes covering all 12 hidden realms (`3` realms per archetype).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SecretRealmArchetype {
    MultiLevelDungeon = 0,
    ProceduralMaze = 1,
    UndergroundCity = 2,
    AncientRuins = 3,
}

impl SecretRealmArchetype {
    pub const ALL: [Self; 4] = [
        Self::MultiLevelDungeon,
        Self::ProceduralMaze,
        Self::UndergroundCity,
        Self::AncientRuins,
    ];

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::MultiLevelDungeon => "多层地宫",
            Self::ProceduralMaze => "奇门迷宫",
            Self::UndergroundCity => "地下暗城",
            Self::AncientRuins => "荒古遗址",
        }
    }

    pub const fn label_en(self) -> &'static str {
        match self {
            Self::MultiLevelDungeon => "Multi-Level Dungeon",
            Self::ProceduralMaze => "Procedural Maze",
            Self::UndergroundCity => "Underground City",
            Self::AncientRuins => "Ancient Ruins",
        }
    }
}

/// Six concealed non-trivial secret entrance mechanisms (never plain open front doors).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SecretEntranceKind {
    /// Hidden cave cleft directly behind a cascading mountain/lake waterfall curtain.
    WaterfallCavern = 0,
    /// Moss-choked village or ruin dry well descending into an underground gallery shaft.
    DisguisedDryWell = 1,
    /// Vine-draped granite fissure wedged inside a cliff face.
    CliffsideCrevice = 2,
    /// Concealed stone pivot door behind a rotatable Song Buddhist shrine statue.
    RotatableBuddhistShrine = 3,
    /// Concealed hearthstone floor slab trapdoor beneath an inn or ruin alcove.
    HearthstoneCellarTrapdoor = 4,
    /// Submerged drained canal sluice grate tucked beneath a stone quay culvert.
    SunkenCanalSluiceGrate = 5,
}

impl SecretEntranceKind {
    pub const ALL: [Self; 6] = [
        Self::WaterfallCavern,
        Self::DisguisedDryWell,
        Self::CliffsideCrevice,
        Self::RotatableBuddhistShrine,
        Self::HearthstoneCellarTrapdoor,
        Self::SunkenCanalSluiceGrate,
    ];

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::WaterfallCavern => "瀑布水帘后洞",
            Self::DisguisedDryWell => "苔封枯井暗道",
            Self::CliffsideCrevice => "藤掩绝壁石罅",
            Self::RotatableBuddhistShrine => "暗枢佛龛石门",
            Self::HearthstoneCellarTrapdoor => "灶台暗板地窖",
            Self::SunkenCanalSluiceGrate => "沉水暗闸石栅",
        }
    }

    pub const fn sealed_hint_zh(self) -> &'static str {
        match self {
            Self::WaterfallCavern => "水帘之后隐有寒风回响，似须先查探四周异象",
            Self::DisguisedDryWell => "苔井深处传出空谷回音，井栏旁似有残缺线索",
            Self::CliffsideCrevice => "藤蔓石罅渗出阴凉古气，岩周刻痕尚未辨明",
            Self::RotatableBuddhistShrine => "佛龛石座似曾转动磨损，须先参详近处残碑",
            Self::HearthstoneCellarTrapdoor => "灶下青砖接缝异常规整，四周尚藏机关线索",
            Self::SunkenCanalSluiceGrate => "沉闸铁栅暗流回旋，岸旁石刻似乎暗指开闸之法",
        }
    }
}

/// Four multi-step interactive puzzle mechanisms gating unsealing of every secret entrance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SecretPuzzleKind {
    /// Align 3 rotating Bagua stone trigrams (`0..=7`) matching the nearby environmental clue steles.
    BaguaTrigramDial = 0,
    /// Light 5 WuXing braziers in exact generating-cycle order: Metal(0)->Water(1)->Wood(2)->Fire(3)->Earth(4).
    WuXingBrazierSequence = 1,
    /// Strike 4 bronze bells in the exact pentatonic stele tone sequence (`0..=4`).
    HarmonicBellChimes = 2,
    /// Activate 3 paired weighted rune plates / sword-key slots in exact order (`0..=2`).
    WeightedStelePlates = 3,
}

impl SecretPuzzleKind {
    pub const ALL: [Self; 4] = [
        Self::BaguaTrigramDial,
        Self::WuXingBrazierSequence,
        Self::HarmonicBellChimes,
        Self::WeightedStelePlates,
    ];

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::BaguaTrigramDial => "八卦转盘石仪",
            Self::WuXingBrazierSequence => "五行相生燃鼎",
            Self::HarmonicBellChimes => "五音古钟共鸣",
            Self::WeightedStelePlates => "镇石铭碑踏阵",
        }
    }

    pub const fn step_label_zh(self, code: u8) -> &'static str {
        match self {
            Self::BaguaTrigramDial => match code & 7 {
                0 => "乾卦",
                1 => "兑卦",
                2 => "离卦",
                3 => "震卦",
                4 => "巽卦",
                5 => "坎卦",
                6 => "艮卦",
                _ => "坤卦",
            },
            Self::WuXingBrazierSequence => match code % 5 {
                0 => "金鼎",
                1 => "水鼎",
                2 => "木鼎",
                3 => "火鼎",
                _ => "土鼎",
            },
            Self::HarmonicBellChimes => match code % 5 {
                0 => "宫音钟",
                1 => "商音钟",
                2 => "角音钟",
                3 => "徵音钟",
                _ => "羽音钟",
            },
            Self::WeightedStelePlates => match code % 3 {
                0 => "玄石镇板",
                1 => "青铜剑槽",
                _ => "太极衡石",
            },
        }
    }
}

/// Subtle non-spoiler environmental tell marking a clue node in overworld chunks & regions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum EnvironmentalTellKind {
    ColdDraftMist = 0,
    CarvedSteleFragment = 1,
    MossySeamCrack = 2,
    EchoingWaterDrip = 3,
    WornPivotScuff = 4,
    RustedSluiceRing = 5,
}

impl EnvironmentalTellKind {
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::ColdDraftMist => "寒雾暗流",
            Self::CarvedSteleFragment => "苔覆残碑",
            Self::MossySeamCrack => "石缝古痕",
            Self::EchoingWaterDrip => "空谷滴水",
            Self::WornPivotScuff => "石座转痕",
            Self::RustedSluiceRing => "锈蚀闸环",
        }
    }
}

/// Canonical identifier for all 12 hidden subterranean & ancient ruin sites across Northern Song.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SecretRealmId {
    // --- 3 Multi-Level Dungeons ---
    SongImperialFloodVault = 0,
    IronForgeCatacombPrison = 1,
    CliffsideAncestralCrypts = 2,
    // --- 3 Procedural BFS-Solvable Mazes ---
    BaguaShiftingLabyrinth = 3,
    MistBambooMirrorMaze = 4,
    QimenEightGateMaze = 5,
    // --- 3 Underground Cities ---
    BianjingLanternCisternCity = 6,
    WestLakeGhostMarketCity = 7,
    CanalGuildUndercity = 8,
    // --- 3 Ancient Overgrown Ruins ---
    TangCliffSwordSteleRuins = 9,
    SunkenLotusPagodaRuins = 10,
    PreSongAstronomicalRuins = 11,
}

impl SecretRealmId {
    pub const ALL: [Self; SECRET_REALM_COUNT] = [
        Self::SongImperialFloodVault,
        Self::IronForgeCatacombPrison,
        Self::CliffsideAncestralCrypts,
        Self::BaguaShiftingLabyrinth,
        Self::MistBambooMirrorMaze,
        Self::QimenEightGateMaze,
        Self::BianjingLanternCisternCity,
        Self::WestLakeGhostMarketCity,
        Self::CanalGuildUndercity,
        Self::TangCliffSwordSteleRuins,
        Self::SunkenLotusPagodaRuins,
        Self::PreSongAstronomicalRuins,
    ];

    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::SongImperialFloodVault),
            1 => Some(Self::IronForgeCatacombPrison),
            2 => Some(Self::CliffsideAncestralCrypts),
            3 => Some(Self::BaguaShiftingLabyrinth),
            4 => Some(Self::MistBambooMirrorMaze),
            5 => Some(Self::QimenEightGateMaze),
            6 => Some(Self::BianjingLanternCisternCity),
            7 => Some(Self::WestLakeGhostMarketCity),
            8 => Some(Self::CanalGuildUndercity),
            9 => Some(Self::TangCliffSwordSteleRuins),
            10 => Some(Self::SunkenLotusPagodaRuins),
            11 => Some(Self::PreSongAstronomicalRuins),
            _ => None,
        }
    }

    #[inline]
    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn spec(self) -> SecretRealmSpec {
        SECRET_REALM_SPECS[self as usize]
    }
}

/// Subtle environmental clue node placed near a hidden entrance (2 per realm).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretClueNodeDef {
    pub clue_idx: u8,
    pub tell: EnvironmentalTellKind,
    pub x_mm: i32,
    pub z_mm: i32,
    pub label_zh: &'static str,
    pub clue_text_zh: &'static str,
}

/// Static canonical world specification for one hidden subterranean / ruin realm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretRealmSpec {
    pub id: SecretRealmId,
    pub archetype: SecretRealmArchetype,
    pub entrance_kind: SecretEntranceKind,
    pub puzzle_kind: SecretPuzzleKind,
    pub region: WorldRegionId,
    pub name_zh: &'static str,
    pub name_en: &'static str,
    pub subtitle_zh: &'static str,
    /// Overworld disguised entrance world coordinates (`mm`).
    pub entrance_x_mm: i32,
    pub entrance_z_mm: i32,
    pub surface_elev_mm: i32,
    /// Number of vertical storeys (`1` for maze/city/ruins, `3` for multi-level dungeons).
    pub floor_count: u8,
    /// Exact deterministic puzzle step sequence (`puzzle_sequence[..puzzle_step_count]`).
    pub puzzle_sequence: [u8; 5],
    pub puzzle_step_count: u8,
    /// Two subtle environmental clue nodes near the concealed entrance (`Hidden -> Clued -> Revealed`).
    pub clues: [SecretClueNodeDef; 2],
    /// Boss / guardian title awaiting in the inner sanctum.
    pub sanctum_guardian_zh: &'static str,
    /// Lore relic name yielded in the secret epic alcove / sanctum.
    pub relic_name_zh: &'static str,
}

impl SecretRealmSpec {
    /// Returns the required input code for `step_idx` (`0..puzzle_step_count`), or `None` if solved.
    #[inline]
    pub const fn expected_puzzle_step(&self, step_idx: u8) -> Option<u8> {
        if step_idx < self.puzzle_step_count {
            Some(self.puzzle_sequence[step_idx as usize])
        } else {
            None
        }
    }

    /// Dedicated subterranean quadrant origin `(x_mm, z_mm)` guaranteed disjoint from all other realms.
    #[inline]
    pub const fn subterranean_origin_mm(&self) -> (i32, i32) {
        (
            (self.id as i32) * SECRET_REALM_STRIDE_X_MM,
            SECRET_REALM_ORIGIN_Z_MM,
        )
    }
}

/// All 12 hidden subterranean & ancient ruin sites across Northern Song.
pub const SECRET_REALM_SPECS: [SecretRealmSpec; SECRET_REALM_COUNT] = [
    // =========================================================================
    // A. 3 MULTI-LEVEL DUNGEONS (`0..=2`)
    // =========================================================================
    SecretRealmSpec {
        id: SecretRealmId::SongImperialFloodVault,
        archetype: SecretRealmArchetype::MultiLevelDungeon,
        entrance_kind: SecretEntranceKind::SunkenCanalSluiceGrate,
        puzzle_kind: SecretPuzzleKind::WuXingBrazierSequence,
        region: WorldRegionId::BianjingMetro,
        name_zh: "汴京 · 御河沉库地宫",
        name_en: "Flooded Song Imperial Vault",
        subtitle_zh: "三层浸水金库 · 五行相生暗闸",
        entrance_x_mm: 118_000,
        entrance_z_mm: 92_000,
        surface_elev_mm: 0,
        floor_count: 3,
        puzzle_sequence: [0, 1, 2, 3, 4], // 金->水->木->火->土
        puzzle_step_count: 5,
        clues: [
            SecretClueNodeDef {
                clue_idx: 0,
                tell: EnvironmentalTellKind::RustedSluiceRing,
                x_mm: 109_500,
                z_mm: 86_000,
                label_zh: "御河石岸锈闸环",
                clue_text_zh: "闸环内侧刻有「金生水、水生木、木生火、火生土」五行相生铭文。",
            },
            SecretClueNodeDef {
                clue_idx: 1,
                tell: EnvironmentalTellKind::ColdDraftMist,
                x_mm: 124_500,
                z_mm: 98_000,
                label_zh: "涵洞阴潮水汽",
                clue_text_zh: "石栅暗流下隐现五尊青铜燃鼎，按五行相生次第点燃可泄水开库。",
            },
        ],
        sanctum_guardian_zh: "沉库玄甲督卫",
        relic_name_zh: "宣和镇库玉印",
    },
    SecretRealmSpec {
        id: SecretRealmId::IronForgeCatacombPrison,
        archetype: SecretRealmArchetype::MultiLevelDungeon,
        entrance_kind: SecretEntranceKind::HearthstoneCellarTrapdoor,
        puzzle_kind: SecretPuzzleKind::WeightedStelePlates,
        region: WorldRegionId::YanyunPass,
        name_zh: "燕云 · 铁狱玄牢",
        name_en: "Iron-Forge Sect Catacomb Prison",
        subtitle_zh: "三层铸铁暗狱 · 镇石铭碑机括",
        entrance_x_mm: -626_000,
        entrance_z_mm: -3_922_000,
        surface_elev_mm: 1_200,
        floor_count: 3,
        puzzle_sequence: [1, 0, 2, 0, 0], // 青铜剑槽 -> 玄石镇板 -> 太极衡石
        puzzle_step_count: 3,
        clues: [
            SecretClueNodeDef {
                clue_idx: 0,
                tell: EnvironmentalTellKind::MossySeamCrack,
                x_mm: -635_000,
                z_mm: -3_914_000,
                label_zh: "铸炉灶砖暗缝",
                clue_text_zh: "炉灰下青砖拼缝齐整，砖背镌刻「先插剑槽，次压玄石，终落衡板」。",
            },
            SecretClueNodeDef {
                clue_idx: 1,
                tell: EnvironmentalTellKind::ColdDraftMist,
                x_mm: -618_000,
                z_mm: -3_930_000,
                label_zh: "地窖铁锈寒风",
                clue_text_zh: "暗板之下风声凄厉，三处镇石机关齐鸣方能卸下玄铁地闩。",
            },
        ],
        sanctum_guardian_zh: "玄牢铁链狱主",
        relic_name_zh: "寒铁断枷重剑",
    },
    SecretRealmSpec {
        id: SecretRealmId::CliffsideAncestralCrypts,
        archetype: SecretRealmArchetype::MultiLevelDungeon,
        entrance_kind: SecretEntranceKind::CliffsideCrevice,
        puzzle_kind: SecretPuzzleKind::BaguaTrigramDial,
        region: WorldRegionId::WindcliffCitadel,
        name_zh: "听风悬城 · 绝壁先祖陵",
        name_en: "Cliffside Ancestral Crypts",
        subtitle_zh: "三层绝壁墓室 · 八卦转盘秘锁",
        entrance_x_mm: -126_000,
        entrance_z_mm: -104_000,
        surface_elev_mm: 4_800,
        floor_count: 3,
        puzzle_sequence: [0, 3, 6, 0, 0], // 乾(0) -> 震(3) -> 艮(6)
        puzzle_step_count: 3,
        clues: [
            SecretClueNodeDef {
                clue_idx: 0,
                tell: EnvironmentalTellKind::CarvedSteleFragment,
                x_mm: -116_000,
                z_mm: -98_000,
                label_zh: "悬壁苔覆断碑",
                clue_text_zh: "残碑载听风先祖遗训：「天行乾、雷动震、止于艮山，石门自启」。",
            },
            SecretClueNodeDef {
                clue_idx: 1,
                tell: EnvironmentalTellKind::MossySeamCrack,
                x_mm: -133_000,
                z_mm: -111_000,
                label_zh: "古藤石罅风隙",
                clue_text_zh: "拨开垂藤可见八卦石仪，依乾震艮三卦依次合位即通三层悬陵。",
            },
        ],
        sanctum_guardian_zh: "听风镇陵剑灵",
        relic_name_zh: "听风古玉剑穗",
    },
    // =========================================================================
    // B. 3 PROCEDURAL BFS-SOLVABLE LABYRINTHINE MAZES (`3..=5`)
    // =========================================================================
    SecretRealmSpec {
        id: SecretRealmId::BaguaShiftingLabyrinth,
        archetype: SecretRealmArchetype::ProceduralMaze,
        entrance_kind: SecretEntranceKind::RotatableBuddhistShrine,
        puzzle_kind: SecretPuzzleKind::BaguaTrigramDial,
        region: WorldRegionId::WudangPeak,
        name_zh: "武当 · 八卦移石迷宫",
        name_en: "Bagua Shifting Stone Labyrinth",
        subtitle_zh: "移石八卦石阵 · 奇门循环暗道",
        entrance_x_mm: -108_000,
        entrance_z_mm: 74_000,
        surface_elev_mm: 10_800,
        floor_count: 1,
        puzzle_sequence: [2, 5, 1, 0, 0], // 离(2) -> 坎(5) -> 兑(1)
        puzzle_step_count: 3,
        clues: [
            SecretClueNodeDef {
                clue_idx: 0,
                tell: EnvironmentalTellKind::WornPivotScuff,
                x_mm: -100_000,
                z_mm: 68_000,
                label_zh: "古龛石座转痕",
                clue_text_zh: "石龛底座有半圆磨痕，旁刻道偈「水火既济，离先坎后，终归泽兑」。",
            },
            SecretClueNodeDef {
                clue_idx: 1,
                tell: EnvironmentalTellKind::CarvedSteleFragment,
                x_mm: -115_000,
                z_mm: 82_000,
                label_zh: "松下太极残石",
                clue_text_zh: "残石指明暗枢位于佛龛背面，拨动离、坎、兑三卦石轮可启移石迷宫。",
            },
        ],
        sanctum_guardian_zh: "八卦阵枢玄傀",
        relic_name_zh: "真武八卦星盘",
    },
    SecretRealmSpec {
        id: SecretRealmId::MistBambooMirrorMaze,
        archetype: SecretRealmArchetype::ProceduralMaze,
        entrance_kind: SecretEntranceKind::WaterfallCavern,
        puzzle_kind: SecretPuzzleKind::HarmonicBellChimes,
        region: WorldRegionId::ChengduBrocade,
        name_zh: "成都 · 翠篁迷镜阵",
        name_en: "Mist-Bamboo Mirror-Pillar Labyrinth",
        subtitle_zh: "水帘镜柱迷阵 · 五音铜钟回廊",
        entrance_x_mm: -3_228_000,
        entrance_z_mm: 1_678_000,
        surface_elev_mm: 600,
        floor_count: 1,
        puzzle_sequence: [0, 2, 3, 1, 0], // 宫(0) -> 角(2) -> 徵(3) -> 商(1)
        puzzle_step_count: 4,
        clues: [
            SecretClueNodeDef {
                clue_idx: 0,
                tell: EnvironmentalTellKind::EchoingWaterDrip,
                x_mm: -3_218_000,
                z_mm: 1_671_000,
                label_zh: "竹涧瀑后钟韵",
                clue_text_zh: "飞瀑击石间隐闻古律四音：宫起、角转、徵扬、商落。",
            },
            SecretClueNodeDef {
                clue_idx: 1,
                tell: EnvironmentalTellKind::ColdDraftMist,
                x_mm: -3_237_000,
                z_mm: 1_686_000,
                label_zh: "水帘竹雾寒气",
                clue_text_zh: "水帘后悬有四尊青铜编钟，依宫角徵商之序击响可破竹雾迷镜。",
            },
        ],
        sanctum_guardian_zh: "翠篁镜影剑客",
        relic_name_zh: "锦江寒玉铜镜",
    },
    SecretRealmSpec {
        id: SecretRealmId::QimenEightGateMaze,
        archetype: SecretRealmArchetype::ProceduralMaze,
        entrance_kind: SecretEntranceKind::DisguisedDryWell,
        puzzle_kind: SecretPuzzleKind::WuXingBrazierSequence,
        region: WorldRegionId::HerbValley,
        name_zh: "西山 · 奇门八门地迷宫",
        name_en: "Qimen Eight-Gate Subterranean Maze",
        subtitle_zh: "枯井奇门八阵 · 绝路机关藏珍",
        entrance_x_mm: -34_200,
        entrance_z_mm: -14_600,
        surface_elev_mm: 0,
        floor_count: 1,
        puzzle_sequence: [0, 1, 2, 3, 4], // 金->水->木->火->土
        puzzle_step_count: 5,
        clues: [
            SecretClueNodeDef {
                clue_idx: 0,
                tell: EnvironmentalTellKind::EchoingWaterDrip,
                x_mm: -35_800,
                z_mm: -10_400,
                label_zh: "药谷枯井回声",
                clue_text_zh: "废井无水却有深隧回响，井沿苔下刻着「金水木火土，生生不息」。",
            },
            SecretClueNodeDef {
                clue_idx: 1,
                tell: EnvironmentalTellKind::CarvedSteleFragment,
                x_mm: -40_800,
                z_mm: -12_400,
                label_zh: "翠竹奇门断碑",
                clue_text_zh: "断碑明示枯井下通奇门八门迷宫，依五行相生燃起五鼎方开生门。",
            },
        ],
        sanctum_guardian_zh: "奇门八阵药傀",
        relic_name_zh: "奇门九宫玄符",
    },
    // =========================================================================
    // C. 3 UNDERGROUND CITIES (`6..=8`)
    // =========================================================================
    SecretRealmSpec {
        id: SecretRealmId::BianjingLanternCisternCity,
        archetype: SecretRealmArchetype::UndergroundCity,
        entrance_kind: SecretEntranceKind::SunkenCanalSluiceGrate,
        puzzle_kind: SecretPuzzleKind::HarmonicBellChimes,
        region: WorldRegionId::BianheCanalLock,
        name_zh: "汴河 · 地下幽灯水城",
        name_en: "Sunken Lantern Cistern City",
        subtitle_zh: "穹顶暗河石桥 · 幽灯坊市秘祠",
        entrance_x_mm: 1_476_000,
        entrance_z_mm: -1_578_000,
        surface_elev_mm: 200,
        floor_count: 1,
        puzzle_sequence: [1, 4, 2, 0, 0], // 商(1) -> 羽(4) -> 角(2) -> 宫(0)
        puzzle_step_count: 4,
        clues: [
            SecretClueNodeDef {
                clue_idx: 0,
                tell: EnvironmentalTellKind::RustedSluiceRing,
                x_mm: 1_467_000,
                z_mm: -1_586_000,
                label_zh: "复闸水下铜环",
                clue_text_zh: "大闸暗渠铁环系有铜铃谱：「商羽角宫，暗水退潮，灯城现世」。",
            },
            SecretClueNodeDef {
                clue_idx: 1,
                tell: EnvironmentalTellKind::EchoingWaterDrip,
                x_mm: 1_485_000,
                z_mm: -1_570_000,
                label_zh: "暗渠幽灯水声",
                clue_text_zh: "闸口缝隙透出橘红幽灯，依商羽角宫敲响水闸四钟即可降闸入城。",
            },
        ],
        sanctum_guardian_zh: "幽灯水城守闸尊",
        relic_name_zh: "汴河长明琉璃盏",
    },
    SecretRealmSpec {
        id: SecretRealmId::WestLakeGhostMarketCity,
        archetype: SecretRealmArchetype::UndergroundCity,
        entrance_kind: SecretEntranceKind::WaterfallCavern,
        puzzle_kind: SecretPuzzleKind::WeightedStelePlates,
        region: WorldRegionId::LinanWestLake,
        name_zh: "临安 · 西湖鬼市暗城",
        name_en: "West Lake Ghost-Market Cavern City",
        subtitle_zh: "溶洞画舫暗市 · 鬼市黑商古祠",
        entrance_x_mm: 1_874_000,
        entrance_z_mm: 2_228_000,
        surface_elev_mm: 200,
        floor_count: 1,
        puzzle_sequence: [2, 1, 0, 0, 0], // 太极衡石 -> 青铜剑槽 -> 玄石镇板
        puzzle_step_count: 3,
        clues: [
            SecretClueNodeDef {
                clue_idx: 0,
                tell: EnvironmentalTellKind::ColdDraftMist,
                x_mm: 1_864_000,
                z_mm: 2_220_000,
                label_zh: "孤山飞瀑寒雾",
                clue_text_zh: "水帘后漂出西湖鬼市竹筹，背书「先定衡石，次验剑槽，终镇玄板」。",
            },
            SecretClueNodeDef {
                clue_idx: 1,
                tell: EnvironmentalTellKind::MossySeamCrack,
                x_mm: 1_884_000,
                z_mm: 2_235_000,
                label_zh: "青苔石壁契口",
                clue_text_zh: "瀑后洞口藏有三块承重铭板，依次触发便可潜入西湖地下鬼市。",
            },
        ],
        sanctum_guardian_zh: "鬼市玄面掌柜",
        relic_name_zh: "西湖鬼市通宝佩",
    },
    SecretRealmSpec {
        id: SecretRealmId::CanalGuildUndercity,
        archetype: SecretRealmArchetype::UndergroundCity,
        entrance_kind: SecretEntranceKind::HearthstoneCellarTrapdoor,
        puzzle_kind: SecretPuzzleKind::BaguaTrigramDial,
        region: WorldRegionId::YangzhouCanal,
        name_zh: "扬州 · 漕帮沉城",
        name_en: "Flooded Canal-Guild Under-City",
        subtitle_zh: "沉没盐运秘港 · 暗桥穹廊商库",
        entrance_x_mm: 2_126_000,
        entrance_z_mm: 676_000,
        surface_elev_mm: 150,
        floor_count: 1,
        puzzle_sequence: [4, 7, 2, 0, 0], // 巽(4) -> 坤(7) -> 离(2)
        puzzle_step_count: 3,
        clues: [
            SecretClueNodeDef {
                clue_idx: 0,
                tell: EnvironmentalTellKind::MossySeamCrack,
                x_mm: 2_117_000,
                z_mm: 668_000,
                label_zh: "盐坊灶台暗缝",
                clue_text_zh: "旧盐坊灶下石板留有漕帮密语：「风行巽、地载坤、火明离」。",
            },
            SecretClueNodeDef {
                clue_idx: 1,
                tell: EnvironmentalTellKind::WornPivotScuff,
                x_mm: 2_134_000,
                z_mm: 684_000,
                label_zh: "暗窖转盘磨痕",
                clue_text_zh: "拨齐灶下巽、坤、离三卦暗盘，即可揭开直通扬州漕帮沉城的地门。",
            },
        ],
        sanctum_guardian_zh: "漕帮铁锚大舵主",
        relic_name_zh: "两淮盐引玄铁令",
    },
    // =========================================================================
    // D. 3 ANCIENT OVERGROWN RUINS (`9..=11`)
    // =========================================================================
    SecretRealmSpec {
        id: SecretRealmId::TangCliffSwordSteleRuins,
        archetype: SecretRealmArchetype::AncientRuins,
        entrance_kind: SecretEntranceKind::CliffsideCrevice,
        puzzle_kind: SecretPuzzleKind::WeightedStelePlates,
        region: WorldRegionId::JianmenPass,
        name_zh: "剑门 · 残唐剑庐遗址",
        name_en: "Collapsed Tang Cliffside Sword-Stele Temple",
        subtitle_zh: "断崖剑碑废殿 · 独孤遗刻秘坛",
        entrance_x_mm: -3_572_000,
        entrance_z_mm: -176_000,
        surface_elev_mm: 4_200,
        floor_count: 1,
        puzzle_sequence: [0, 2, 1, 0, 0], // 玄石镇板 -> 太极衡石 -> 青铜剑槽
        puzzle_step_count: 3,
        clues: [
            SecretClueNodeDef {
                clue_idx: 0,
                tell: EnvironmentalTellKind::CarvedSteleFragment,
                x_mm: -3_563_000,
                z_mm: -185_000,
                label_zh: "残唐剑痕断碑",
                clue_text_zh: "残碑剑气犹存，铭曰：「立玄石、定太极、纳剑槽，剑庐残殿自现」。",
            },
            SecretClueNodeDef {
                clue_idx: 1,
                tell: EnvironmentalTellKind::MossySeamCrack,
                x_mm: -3_581_000,
                z_mm: -168_000,
                label_zh: "枯藤悬崖剑罅",
                clue_text_zh: "崖壁藤后深藏唐代剑庐废址，依玄石、衡石、剑槽次序解封石障。",
            },
        ],
        sanctum_guardian_zh: "残唐剑庐守碑尊",
        relic_name_zh: "残唐无锋玄铁剑",
    },
    SecretRealmSpec {
        id: SecretRealmId::SunkenLotusPagodaRuins,
        archetype: SecretRealmArchetype::AncientRuins,
        entrance_kind: SecretEntranceKind::RotatableBuddhistShrine,
        puzzle_kind: SecretPuzzleKind::HarmonicBellChimes,
        region: WorldRegionId::SuzhouPeachTerrace,
        name_zh: "姑苏 · 沉莲古塔遗迹",
        name_en: "Sunken Lotus Pagoda Sanctuary",
        subtitle_zh: "沉水青莲塔林 · 梵钟古殿遗址",
        entrance_x_mm: -24_000,
        entrance_z_mm: 152_000,
        surface_elev_mm: 0,
        floor_count: 1,
        puzzle_sequence: [2, 0, 4, 3, 0], // 角(2) -> 宫(0) -> 羽(4) -> 徵(3)
        puzzle_step_count: 4,
        clues: [
            SecretClueNodeDef {
                clue_idx: 0,
                tell: EnvironmentalTellKind::WornPivotScuff,
                x_mm: -16_000,
                z_mm: 146_000,
                label_zh: "青莲佛龛转枢",
                clue_text_zh: "莲座下刻有古刹梵音序：「角起清莲、宫定禅心、羽化沉水、徵启塔门」。",
            },
            SecretClueNodeDef {
                clue_idx: 1,
                tell: EnvironmentalTellKind::EchoingWaterDrip,
                x_mm: -31_000,
                z_mm: 158_000,
                label_zh: "沉塔古井梵响",
                clue_text_zh: "依角宫羽徵轻扣佛龛四铃，莲座旋开即露沉莲古塔遗迹。",
            },
        ],
        sanctum_guardian_zh: "沉莲古塔金刚傀",
        relic_name_zh: "青莲舍利琉璃珠",
    },
    SecretRealmSpec {
        id: SecretRealmId::PreSongAstronomicalRuins,
        archetype: SecretRealmArchetype::AncientRuins,
        entrance_kind: SecretEntranceKind::DisguisedDryWell,
        puzzle_kind: SecretPuzzleKind::WuXingBrazierSequence,
        region: WorldRegionId::LuoyangLongmen,
        name_zh: "洛阳 · 古观星台废墟",
        name_en: "Vine-Choked Pre-Song Astronomical Ruins",
        subtitle_zh: "藤蔓星仪残垣 · 五行星宿祭坛",
        entrance_x_mm: -1_424_000,
        entrance_z_mm: -1_574_000,
        surface_elev_mm: 400,
        floor_count: 1,
        puzzle_sequence: [0, 1, 2, 3, 4], // 金->水->木->火->土
        puzzle_step_count: 5,
        clues: [
            SecretClueNodeDef {
                clue_idx: 0,
                tell: EnvironmentalTellKind::CarvedSteleFragment,
                x_mm: -1_415_000,
                z_mm: -1_582_000,
                label_zh: "龙门古星图残碑",
                clue_text_zh: "残碑绘五星联珠图，注曰：「太白金、辰星水、岁星木、荧惑火、镇星土」。",
            },
            SecretClueNodeDef {
                clue_idx: 1,
                tell: EnvironmentalTellKind::EchoingWaterDrip,
                x_mm: -1_432_000,
                z_mm: -1_566_000,
                label_zh: "枯井星仪暗阶",
                clue_text_zh: "枯井下藏古观星台地宫，顺五星相生次序点燃五鼎方显星门。",
            },
        ],
        sanctum_guardian_zh: "观星浑天石傀",
        relic_name_zh: "浑天星宿青铜仪",
    },
];

/// Room semantic role across multi-level dungeons, procedural mazes, underground cities & ruins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SecretRoomRole {
    EntryVestibule = 0,
    CorridorJunction = 1,
    GuardBarracks = 2,
    StairDescent = 3,
    PuzzleChamber = 4,
    DeadEndAlcove = 5,
    HiddenTreasureAlcove = 6,
    ShortcutGateRoom = 7,
    VaultedPlaza = 8,
    SubterraneanCanal = 9,
    GhostMarketArcade = 10,
    RuinedColonnade = 11,
    BossSanctum = 12,
}

impl SecretRoomRole {
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::EntryVestibule => "秘门玄关",
            Self::CorridorJunction => "石廊岔口",
            Self::GuardBarracks => "守卫兵室",
            Self::StairDescent => "深阶梯井",
            Self::PuzzleChamber => "机关密室",
            Self::DeadEndAlcove => "断壁盲室",
            Self::HiddenTreasureAlcove => "藏珍秘窟",
            Self::ShortcutGateRoom => "捷径铁闸室",
            Self::VaultedPlaza => "穹顶幽灯广场",
            Self::SubterraneanCanal => "暗河石桥段",
            Self::GhostMarketArcade => "鬼市暗廊",
            Self::RuinedColonnade => "古殿残柱廊",
            Self::BossSanctum => "深处秘殿",
        }
    }
}

/// Walkable rectangular chamber inside a generated `SecretRealmLayout` (pure integer `mm`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretRoomDef {
    pub id: u8,
    pub role: SecretRoomRole,
    pub floor_level: u8,
    pub y_mm: i32,
    pub min_x_mm: i32,
    pub max_x_mm: i32,
    pub min_z_mm: i32,
    pub max_z_mm: i32,
    pub is_dead_end: bool,
    pub grid_col: u8,
    pub grid_row: u8,
}

impl SecretRoomDef {
    #[inline]
    pub const fn center_mm(&self) -> (i32, i32, i32) {
        (
            (self.min_x_mm + self.max_x_mm) / 2,
            self.y_mm,
            (self.min_z_mm + self.max_z_mm) / 2,
        )
    }

    #[inline]
    pub const fn contains_with_pad(&self, x_mm: i32, z_mm: i32, pad_mm: i32) -> bool {
        x_mm >= self.min_x_mm + pad_mm
            && x_mm <= self.max_x_mm - pad_mm
            && z_mm >= self.min_z_mm + pad_mm
            && z_mm <= self.max_z_mm - pad_mm
    }
}

/// Walkable connecting passage between two rooms (optionally gated behind a shortcut lever).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretCorridorDef {
    pub id: u8,
    pub room_a: u8,
    pub room_b: u8,
    pub min_x_mm: i32,
    pub max_x_mm: i32,
    pub min_z_mm: i32,
    pub max_z_mm: i32,
    pub y_mm: i32,
    pub requires_shortcut_lever: Option<u8>,
    pub is_stair_transition: bool,
}

impl SecretCorridorDef {
    #[inline]
    pub const fn contains_with_pad(&self, x_mm: i32, z_mm: i32, pad_mm: i32) -> bool {
        let min_x = if self.max_x_mm - self.min_x_mm > pad_mm * 2 {
            self.min_x_mm + pad_mm
        } else {
            self.min_x_mm
        };
        let max_x = if self.max_x_mm - self.min_x_mm > pad_mm * 2 {
            self.max_x_mm - pad_mm
        } else {
            self.max_x_mm
        };
        let min_z = if self.max_z_mm - self.min_z_mm > pad_mm * 2 {
            self.min_z_mm + pad_mm
        } else {
            self.min_z_mm
        };
        let max_z = if self.max_z_mm - self.min_z_mm > pad_mm * 2 {
            self.max_z_mm - pad_mm
        } else {
            self.max_z_mm
        };
        x_mm >= min_x && x_mm <= max_x && z_mm >= min_z && z_mm <= max_z
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum SecretTrapKind {
    FlameGrate = 0,
    PoisonDartPlate = 1,
    FallingSlate = 2,
    FloodCurrent = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretTrapDef {
    pub id: u8,
    pub room_idx: u8,
    pub kind: SecretTrapKind,
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub radius_mm: i32,
    pub period_ticks: u16,
    pub phase_ticks: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretShortcutLever {
    pub id: u8,
    pub room_idx: u8,
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub unlocks_corridor_idx: u8,
    pub label_zh: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretTreasureAlcove {
    pub id: u8,
    pub room_idx: u8,
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub is_epic_reliquary: bool,
    pub label_zh: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretPillarDef {
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub radius_mm: i32,
    pub toppled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretBridgeDef {
    pub min_x_mm: i32,
    pub max_x_mm: i32,
    pub min_z_mm: i32,
    pub max_z_mm: i32,
    pub deck_y_mm: i32,
    pub label_zh: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum SecretCityServiceKind {
    GhostMerchant = 0,
    AncientShrine = 1,
    SwordSteleAltar = 2,
    ObservatoryArmillary = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretCityServiceNode {
    pub id: u8,
    pub kind: SecretCityServiceKind,
    pub room_idx: u8,
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub label_zh: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretPropDef {
    pub kind: PropKind,
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub yaw_u16: u16,
}

/// Deterministic BFS solvability & walkability certificate for any generated `SecretRealmLayout`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretRealmBfsProof {
    pub total_rooms: usize,
    pub reachable_rooms: usize,
    pub entry_to_puzzle_hops: Option<u16>,
    pub entry_to_sanctum_hops: Option<u16>,
    pub shortcut_entry_to_sanctum_hops: Option<u16>,
    pub dead_end_count: usize,
    pub all_corridors_walkable: bool,
    pub solvable: bool,
}

/// Complete deterministic procedural layout for one Wave-22 hidden realm `(world_seed, realm, run_index)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretRealmLayout {
    pub realm: SecretRealmId,
    pub archetype: SecretRealmArchetype,
    pub run_index: u32,
    pub pcg_seed: u64,
    pub origin_x_mm: i32,
    pub origin_z_mm: i32,
    pub entry_room_idx: u8,
    pub puzzle_room_idx: u8,
    pub boss_sanctum_idx: u8,
    pub rooms: Vec<SecretRoomDef>,
    pub corridors: Vec<SecretCorridorDef>,
    pub pillars: Vec<SecretPillarDef>,
    pub traps: Vec<SecretTrapDef>,
    pub shortcut_levers: Vec<SecretShortcutLever>,
    pub alcoves: Vec<SecretTreasureAlcove>,
    pub canal_bridges: Vec<SecretBridgeDef>,
    pub city_services: Vec<SecretCityServiceNode>,
    pub props: Vec<SecretPropDef>,
}

impl SecretRealmLayout {
    /// Deterministically synthesizes a rich, BFS-solvable layout tailored to the realm's archetype.
    pub fn generate(world_seed: u64, realm: SecretRealmId, run_index: u32) -> Self {
        let spec = realm.spec();
        let pcg_seed = world_seed
            ^ ((realm as u64)
                .wrapping_add(1)
                .wrapping_mul(0x9E37_79B9_7F4A_7C15))
            ^ (u64::from(run_index)
                .wrapping_add(17)
                .wrapping_mul(0xBF58_476D_1CE4_E5B9));
        let mut rng = RngService::new(pcg_seed);
        match spec.archetype {
            SecretRealmArchetype::MultiLevelDungeon => {
                Self::generate_multi_level_dungeon(realm, run_index, pcg_seed, &mut rng)
            }
            SecretRealmArchetype::ProceduralMaze => {
                Self::generate_procedural_maze(realm, run_index, pcg_seed, &mut rng)
            }
            SecretRealmArchetype::UndergroundCity => {
                Self::generate_underground_city(realm, run_index, pcg_seed, &mut rng)
            }
            SecretRealmArchetype::AncientRuins => {
                Self::generate_ancient_ruins(realm, run_index, pcg_seed, &mut rng)
            }
        }
    }

    fn make_corridor(
        id: u8,
        a: &SecretRoomDef,
        b: &SecretRoomDef,
        half_width_mm: i32,
        requires_shortcut_lever: Option<u8>,
    ) -> SecretCorridorDef {
        let (ax, ay, az) = a.center_mm();
        let (bx, by, bz) = b.center_mm();
        let dx = (bx - ax).abs();
        let dz = (bz - az).abs();
        let (min_x_mm, max_x_mm, min_z_mm, max_z_mm) = if dx >= dz {
            let cz = (az + bz) / 2;
            (
                ax.min(bx) - half_width_mm,
                ax.max(bx) + half_width_mm,
                cz - half_width_mm,
                cz + half_width_mm,
            )
        } else {
            let cx = (ax + bx) / 2;
            (
                cx - half_width_mm,
                cx + half_width_mm,
                az.min(bz) - half_width_mm,
                az.max(bz) + half_width_mm,
            )
        };
        SecretCorridorDef {
            id,
            room_a: a.id,
            room_b: b.id,
            min_x_mm,
            max_x_mm,
            min_z_mm,
            max_z_mm,
            y_mm: (ay + by) / 2,
            requires_shortcut_lever,
            is_stair_transition: a.floor_level != b.floor_level,
        }
    }

    /// Emits a connected orthogonal polyline of corridor segments sharing `(a.id, b.id)` and
    /// `requires_shortcut_lever`, with full `(2 * half_width_mm)` overlapping elbows so both
    /// `PLAYER_RADIUS_MM = 400` walking and Stage-2 3D meshes stay 100% physically continuous!
    fn push_polyline_corridors(
        corridors: &mut Vec<SecretCorridorDef>,
        a: &SecretRoomDef,
        b: &SecretRoomDef,
        waypoints: &[(i32, i32)],
        half_width_mm: i32,
        requires_shortcut_lever: Option<u8>,
    ) {
        let seg_count = waypoints.len().saturating_sub(1);
        if seg_count == 0 {
            return;
        }
        let (_, ay, _) = a.center_mm();
        let (_, by, _) = b.center_mm();
        for (si, pair) in waypoints.windows(2).enumerate() {
            let (x0, z0) = pair[0];
            let (x1, z1) = pair[1];
            let y_seg = ay + ((by - ay) * (2 * si as i32 + 1)) / (2 * seg_count as i32);
            corridors.push(SecretCorridorDef {
                id: corridors.len() as u8,
                room_a: a.id,
                room_b: b.id,
                min_x_mm: x0.min(x1) - half_width_mm,
                max_x_mm: x0.max(x1) + half_width_mm,
                min_z_mm: z0.min(z1) - half_width_mm,
                max_z_mm: z0.max(z1) + half_width_mm,
                y_mm: y_seg,
                requires_shortcut_lever,
                is_stair_transition: a.floor_level != b.floor_level,
            });
        }
    }

    /// Generates a 3-storey vertical dungeon (`floor 0 -> 1 -> 2`) with descent stairwells,
    /// guard barracks, sub-level puzzle chamber, hidden treasure alcove, shortcut lift/loop & Boss Sanctum.
    fn generate_multi_level_dungeon(
        realm: SecretRealmId,
        run_index: u32,
        pcg_seed: u64,
        rng: &mut RngService,
    ) -> Self {
        let spec = realm.spec();
        let (ox, oz) = spec.subterranean_origin_mm();
        let stream = rng.stream(RngStreamId::World);
        let wing_sign: i32 = if stream.chance_bps(5_000) { 1 } else { -1 };
        let trap_period = stream.range_i32(84, 126) as u16;
        let y0 = SECRET_REALM_BASE_Y_MM + SECRET_REALM_FLOOR_STEP_MM; // -18 m
        let y1 = SECRET_REALM_BASE_Y_MM; // -24 m
        let y2 = SECRET_REALM_BASE_Y_MM - SECRET_REALM_FLOOR_STEP_MM; // -30 m

        let rooms = vec![
            // 0: B1 Entry Vestibule
            SecretRoomDef {
                id: 0,
                role: SecretRoomRole::EntryVestibule,
                floor_level: 0,
                y_mm: y0,
                min_x_mm: ox - 5_000,
                max_x_mm: ox + 5_000,
                min_z_mm: oz - 5_000,
                max_z_mm: oz + 5_000,
                is_dead_end: false,
                grid_col: 1,
                grid_row: 0,
            },
            // 1: B1 Guard Barracks
            SecretRoomDef {
                id: 1,
                role: SecretRoomRole::GuardBarracks,
                floor_level: 0,
                y_mm: y0,
                min_x_mm: ox - 6_400,
                max_x_mm: ox + 6_400,
                min_z_mm: oz - 20_000,
                max_z_mm: oz - 10_000,
                is_dead_end: false,
                grid_col: 1,
                grid_row: 1,
            },
            // 2: B1 -> B2 Stair Descent
            SecretRoomDef {
                id: 2,
                role: SecretRoomRole::StairDescent,
                floor_level: 1,
                y_mm: y1,
                min_x_mm: ox + wing_sign * 14_000 - 4_200,
                max_x_mm: ox + wing_sign * 14_000 + 4_200,
                min_z_mm: oz - 19_000,
                max_z_mm: oz - 11_000,
                is_dead_end: false,
                grid_col: 2,
                grid_row: 1,
            },
            // 3: B2 Sub-Level Puzzle Chamber
            SecretRoomDef {
                id: 3,
                role: SecretRoomRole::PuzzleChamber,
                floor_level: 1,
                y_mm: y1,
                min_x_mm: ox + wing_sign * 14_000 - 5_400,
                max_x_mm: ox + wing_sign * 14_000 + 5_400,
                min_z_mm: oz - 35_000,
                max_z_mm: oz - 25_000,
                is_dead_end: false,
                grid_col: 2,
                grid_row: 2,
            },
            // 4: B2 Hidden Treasure Alcove (branching off Puzzle Chamber)
            SecretRoomDef {
                id: 4,
                role: SecretRoomRole::HiddenTreasureAlcove,
                floor_level: 1,
                y_mm: y1,
                min_x_mm: ox + wing_sign * 27_000 - 3_800,
                max_x_mm: ox + wing_sign * 27_000 + 3_800,
                min_z_mm: oz - 33_600,
                max_z_mm: oz - 26_400,
                is_dead_end: true,
                grid_col: 3,
                grid_row: 2,
            },
            // 5: B2 -> B3 Deep Stairwell
            SecretRoomDef {
                id: 5,
                role: SecretRoomRole::StairDescent,
                floor_level: 2,
                y_mm: y2,
                min_x_mm: ox - 4_400,
                max_x_mm: ox + 4_400,
                min_z_mm: oz - 34_400,
                max_z_mm: oz - 25_600,
                is_dead_end: false,
                grid_col: 1,
                grid_row: 2,
            },
            // 6: B3 Shortcut Gate Room (loops back directly to Entry Vestibule via lever 0!)
            SecretRoomDef {
                id: 6,
                role: SecretRoomRole::ShortcutGateRoom,
                floor_level: 2,
                y_mm: y2,
                min_x_mm: ox - wing_sign * 14_000 - 4_200,
                max_x_mm: ox - wing_sign * 14_000 + 4_200,
                min_z_mm: oz - 34_000,
                max_z_mm: oz - 26_000,
                is_dead_end: false,
                grid_col: 0,
                grid_row: 2,
            },
            // 7: B3 Deep Boss Sanctum (`18 m × 16 m`)
            SecretRoomDef {
                id: 7,
                role: SecretRoomRole::BossSanctum,
                floor_level: 2,
                y_mm: y2,
                min_x_mm: ox - 9_000,
                max_x_mm: ox + 9_000,
                min_z_mm: oz - 56_000,
                max_z_mm: oz - 40_000,
                is_dead_end: false,
                grid_col: 1,
                grid_row: 3,
            },
        ];

        let links: &[(usize, usize)] = &[(0, 1), (1, 2), (2, 3), (3, 4), (3, 5), (5, 6), (5, 7)];
        let mut corridors: Vec<SecretCorridorDef> = links
            .iter()
            .enumerate()
            .map(|(i, &(a, b))| Self::make_corridor(i as u8, &rooms[a], &rooms[b], 2_000, None))
            .collect();

        let (scx, scy, scz) = rooms[6].center_mm();
        let (acx, acy, acz) = rooms[4].center_mm();
        let (pcx, pcy, pcz) = rooms[3].center_mm();
        let (bcx, bcy, bcz) = rooms[7].center_mm();

        // Elden Ring 2-segment orthogonal L-shortcut shaft connecting Entry(0) <-> ShortcutGateRoom(6)
        // around the open flank `(ox, oz) -> (scx, oz) -> (scx, scz)` (zero void gap, zero clipping!).
        let shortcut_corr_idx = corridors.len() as u8;
        Self::push_polyline_corridors(
            &mut corridors,
            &rooms[0],
            &rooms[6],
            &[(ox, oz), (scx, oz), (scx, scz)],
            2_000,
            Some(0),
        );

        let shortcut_levers = vec![SecretShortcutLever {
            id: 0,
            room_idx: 6,
            x_mm: scx,
            z_mm: scz + 1_800,
            y_mm: scy,
            unlocks_corridor_idx: shortcut_corr_idx,
            label_zh: "三层直通绞盘铁掣",
        }];
        let alcoves = vec![
            SecretTreasureAlcove {
                id: 0,
                room_idx: 4,
                x_mm: acx,
                z_mm: acz,
                y_mm: acy,
                is_epic_reliquary: true,
                label_zh: "沉库暗室玄铁宝箱",
            },
            SecretTreasureAlcove {
                id: 1,
                room_idx: 7,
                x_mm: bcx,
                z_mm: bcz - 5_200,
                y_mm: bcy,
                is_epic_reliquary: true,
                label_zh: "地宫主殿遗珍石匣",
            },
        ];
        let traps = vec![
            SecretTrapDef {
                id: 0,
                room_idx: 1,
                kind: SecretTrapKind::FloodCurrent,
                x_mm: ox,
                z_mm: oz - 15_000,
                y_mm: y0,
                radius_mm: 1_800,
                period_ticks: trap_period,
                phase_ticks: 0,
            },
            SecretTrapDef {
                id: 1,
                room_idx: 3,
                kind: SecretTrapKind::FlameGrate,
                x_mm: pcx,
                z_mm: pcz,
                y_mm: pcy,
                radius_mm: 1_700,
                period_ticks: trap_period,
                phase_ticks: trap_period / 2,
            },
        ];
        let pillars = vec![
            SecretPillarDef {
                x_mm: bcx - 5_600,
                z_mm: bcz - 4_400,
                y_mm: bcy,
                radius_mm: 550,
                toppled: false,
            },
            SecretPillarDef {
                x_mm: bcx + 5_600,
                z_mm: bcz - 4_400,
                y_mm: bcy,
                radius_mm: 550,
                toppled: false,
            },
            SecretPillarDef {
                x_mm: bcx - 5_600,
                z_mm: bcz + 4_400,
                y_mm: bcy,
                radius_mm: 550,
                toppled: false,
            },
            SecretPillarDef {
                x_mm: bcx + 5_600,
                z_mm: bcz + 4_400,
                y_mm: bcy,
                radius_mm: 550,
                toppled: false,
            },
        ];
        let props = vec![
            SecretPropDef {
                kind: PropKind::BronzeBrazier,
                x_mm: ox - 3_000,
                z_mm: oz - 2_000,
                y_mm: y0,
                yaw_u16: 0,
            },
            SecretPropDef {
                kind: PropKind::BronzeBrazier,
                x_mm: ox + 3_000,
                z_mm: oz - 2_000,
                y_mm: y0,
                yaw_u16: 0,
            },
            SecretPropDef {
                kind: PropKind::OilPressVat,
                x_mm: pcx - 2_600,
                z_mm: pcz + 1_600,
                y_mm: pcy,
                yaw_u16: 0,
            },
            SecretPropDef {
                kind: PropKind::WaterCistern,
                x_mm: bcx - 4_200,
                z_mm: bcz,
                y_mm: bcy,
                yaw_u16: 0,
            },
            SecretPropDef {
                kind: PropKind::IncenseCenser,
                x_mm: bcx,
                z_mm: bcz - 6_200,
                y_mm: bcy,
                yaw_u16: 0,
            },
        ];

        Self {
            realm,
            archetype: SecretRealmArchetype::MultiLevelDungeon,
            run_index,
            pcg_seed,
            origin_x_mm: ox,
            origin_z_mm: oz,
            entry_room_idx: 0,
            puzzle_room_idx: 3,
            boss_sanctum_idx: 7,
            rooms,
            corridors,
            pillars,
            traps,
            shortcut_levers,
            alcoves,
            canal_bridges: Vec::new(),
            city_services: Vec::new(),
            props,
        }
    }

    /// Generates a genuine deterministic `4×4` (`16`-chamber) procedural labyrinthine maze via
    /// randomized iterative DFS backtracker (`RngStreamId::World`):
    /// - Guaranteed single connected spanning tree + `1` deliberate non-dead-end cycle corridor
    /// - Farthest BFS cell from `(0, 0)` becomes the `BossSanctum`
    /// - Mid-path cell becomes the `PuzzleChamber`
    /// - `>= 3` genuine branching dead-ends host traps & `HiddenTreasureAlcove` chests
    /// - Shortcut lever room opens a direct bypass corridor straight back to Entry (`room 0`)!
    fn generate_procedural_maze(
        realm: SecretRealmId,
        run_index: u32,
        pcg_seed: u64,
        rng: &mut RngService,
    ) -> Self {
        const COLS: usize = 4;
        const ROWS: usize = 4;
        const N: usize = COLS * ROWS;
        const CELL_PITCH_MM: i32 = 12_000;
        const ROOM_HALF_MM: i32 = 3_800;

        let spec = realm.spec();
        let (ox, oz) = spec.subterranean_origin_mm();
        let y = SECRET_REALM_BASE_Y_MM;
        let stream = rng.stream(RngStreamId::World);

        // 1. Growing-Tree maze carver (50% newest / 50% random active cell) guaranteeing lush
        //    branching dead-ends (`>= 3`) AND deep Entry -> Boss Sanctum separation (`>= 4` hops)!
        let mut adj: [Vec<usize>; N] = std::array::from_fn(|_| Vec::new());
        let mut dist = [u16::MAX; N];
        let mut parent = [usize::MAX; N];
        let mut boss_idx = 1usize;
        let mut puzzle_idx = 1usize;
        let mut shortcut_room_idx = 1usize;
        let mut dead_ends: Vec<usize> = Vec::new();

        for _attempt in 0..48 {
            let mut visited = [false; N];
            let mut cand_adj: [Vec<usize>; N] = std::array::from_fn(|_| Vec::new());
            let mut frontier: Vec<usize> = Vec::with_capacity(N);
            visited[0] = true;
            frontier.push(0);

            while !frontier.is_empty() {
                let slot = if frontier.len() > 1 && stream.chance_bps(5_000) {
                    stream.range_i32(0, (frontier.len() - 1) as i32) as usize
                } else {
                    frontier.len() - 1
                };
                let curr = frontier[slot];
                let cx = curr % COLS;
                let cz = curr / COLS;
                let mut candidates = [usize::MAX; 4];
                let mut cand_len = 0usize;
                if cx > 0 && !visited[curr - 1] {
                    candidates[cand_len] = curr - 1;
                    cand_len += 1;
                }
                if cx + 1 < COLS && !visited[curr + 1] {
                    candidates[cand_len] = curr + 1;
                    cand_len += 1;
                }
                if cz > 0 && !visited[curr - COLS] {
                    candidates[cand_len] = curr - COLS;
                    cand_len += 1;
                }
                if cz + 1 < ROWS && !visited[curr + COLS] {
                    candidates[cand_len] = curr + COLS;
                    cand_len += 1;
                }
                if cand_len == 0 {
                    frontier.swap_remove(slot);
                } else {
                    let pick = stream.range_i32(0, (cand_len - 1) as i32) as usize;
                    let next = candidates[pick];
                    visited[next] = true;
                    cand_adj[curr].push(next);
                    cand_adj[next].push(curr);
                    frontier.push(next);
                }
            }

            // 2. Compute exact BFS distances & parent pointers from Entry (0) on the spanning tree.
            let mut cand_dist = [u16::MAX; N];
            let mut cand_parent = [usize::MAX; N];
            let mut q = VecDeque::new();
            cand_dist[0] = 0;
            q.push_back(0usize);
            while let Some(u) = q.pop_front() {
                for &v in &cand_adj[u] {
                    if cand_dist[v] == u16::MAX {
                        cand_dist[v] = cand_dist[u] + 1;
                        cand_parent[v] = u;
                        q.push_back(v);
                    }
                }
            }

            let mut cand_boss = 1usize;
            for i in 1..N {
                if cand_dist[i] > cand_dist[cand_boss] {
                    cand_boss = i;
                }
            }
            let mut main_path = Vec::new();
            let mut cur = cand_boss;
            while cur != usize::MAX {
                main_path.push(cur);
                cur = cand_parent[cur];
            }
            main_path.reverse();
            let cand_puzzle = main_path[main_path.len() / 2];
            let is_perimeter = |cell: usize| -> bool {
                let c = cell % COLS;
                let r = cell / COLS;
                c == 0 || c + 1 == COLS || r == 0 || r + 1 == ROWS
            };
            // Pick a perimeter cell (preferring one deep along `main_path` before `cand_boss`)
            // so the secret shortcut gallery wraps cleanly around the outside of the 4x4 grid!
            let cand_shortcut_opt = main_path
                .iter()
                .rev()
                .copied()
                .find(|&cell| {
                    cell != 0 && cell != cand_boss && cand_dist[cell] >= 2 && is_perimeter(cell)
                })
                .or_else(|| {
                    (1..N)
                        .filter(|&cell| {
                            cell != cand_boss
                                && cell != cand_puzzle
                                && cand_dist[cell] >= 2
                                && is_perimeter(cell)
                        })
                        .max_by_key(|&cell| cand_dist[cell])
                });
            let cand_shortcut = cand_shortcut_opt.unwrap_or(cand_boss);
            let cand_dead_ends: Vec<usize> = (1..N)
                .filter(|&i| i != cand_boss && i != cand_puzzle && cand_adj[i].len() == 1)
                .collect();

            adj = cand_adj;
            dist = cand_dist;
            parent = cand_parent;
            boss_idx = cand_boss;
            puzzle_idx = cand_puzzle;
            shortcut_room_idx = cand_shortcut;
            dead_ends = cand_dead_ends;
            if dead_ends.len() >= 3 && dist[boss_idx] >= 4 && cand_shortcut_opt.is_some() {
                break;
            }
        }
        let _ = (dist, parent);

        // 3. Add 1 optional flanking loop ONLY between two interior degree>=2 cells so dead-end count never drops!
        let mut extra_loop: Option<(usize, usize)> = None;
        for u in 1..N {
            if extra_loop.is_some() {
                break;
            }
            if adj[u].len() < 2 || u == boss_idx {
                continue;
            }
            let ux = u % COLS;
            let uz = u / COLS;
            for &(nx, nz) in &[(ux + 1, uz), (ux, uz + 1)] {
                if nx < COLS && nz < ROWS {
                    let v = nz * COLS + nx;
                    if v != boss_idx && adj[v].len() >= 2 && !adj[u].contains(&v) {
                        extra_loop = Some((u, v));
                        adj[u].push(v);
                        adj[v].push(u);
                        break;
                    }
                }
            }
        }
        dead_ends.sort_unstable();

        // 4. Emit walkable chamber AABBs centered on the 4x4 subterranean grid.
        let mut rooms = Vec::with_capacity(N);
        for (i, nbrs) in adj.iter().enumerate() {
            let col = i % COLS;
            let row = i / COLS;
            let cx = ox + (col as i32) * CELL_PITCH_MM;
            let cz = oz - (row as i32) * CELL_PITCH_MM;
            let is_dead_end = nbrs.len() == 1 && i != 0 && i != boss_idx;
            let role = if i == 0 {
                SecretRoomRole::EntryVestibule
            } else if i == boss_idx {
                SecretRoomRole::BossSanctum
            } else if i == puzzle_idx {
                SecretRoomRole::PuzzleChamber
            } else if i == shortcut_room_idx {
                SecretRoomRole::ShortcutGateRoom
            } else if is_dead_end
                && dead_ends
                    .iter()
                    .position(|&d| d == i)
                    .is_some_and(|p| p < 2)
            {
                SecretRoomRole::HiddenTreasureAlcove
            } else if is_dead_end {
                SecretRoomRole::DeadEndAlcove
            } else {
                SecretRoomRole::CorridorJunction
            };
            let hw = if i == boss_idx { 4_600 } else { ROOM_HALF_MM };
            rooms.push(SecretRoomDef {
                id: i as u8,
                role,
                floor_level: 0,
                y_mm: y,
                min_x_mm: cx - hw,
                max_x_mm: cx + hw,
                min_z_mm: cz - hw,
                max_z_mm: cz + hw,
                is_dead_end,
                grid_col: col as u8,
                grid_row: row as u8,
            });
        }

        // 5. Emit walkable corridors for every undirected graph edge + 1 lever-gated shortcut loop!
        let mut corridors = Vec::new();
        for (u, nbrs) in adj.iter().enumerate() {
            for &v in nbrs {
                if u < v {
                    corridors.push(Self::make_corridor(
                        corridors.len() as u8,
                        &rooms[u],
                        &rooms[v],
                        1_750,
                        None,
                    ));
                }
            }
        }
        let shortcut_corr_idx = corridors.len() as u8;
        let (sx, sy, sz) = rooms[shortcut_room_idx].center_mm();
        let scol = shortcut_room_idx % COLS;
        let srow = shortcut_room_idx / COLS;
        let west_x = ox - 8_600;
        let east_x = ox + ((COLS - 1) as i32) * CELL_PITCH_MM + 8_600;
        let south_z = oz + 8_600;
        let north_z = oz - ((ROWS - 1) as i32) * CELL_PITCH_MM - 8_600;
        // Route orthogonal secret passage strictly outside the 4x4 maze perimeter so it never
        // slices through any intermediate maze room and stays 100% walkable at radius 400 mm!
        let shortcut_pts: Vec<(i32, i32)> = if scol == 0 {
            vec![(ox, oz), (west_x, oz), (west_x, sz), (sx, sz)]
        } else if srow == 0 {
            vec![(ox, oz), (ox, south_z), (sx, south_z), (sx, sz)]
        } else if srow + 1 == ROWS {
            vec![
                (ox, oz),
                (west_x, oz),
                (west_x, north_z),
                (sx, north_z),
                (sx, sz),
            ]
        } else {
            vec![
                (ox, oz),
                (ox, south_z),
                (east_x, south_z),
                (east_x, sz),
                (sx, sz),
            ]
        };
        Self::push_polyline_corridors(
            &mut corridors,
            &rooms[0],
            &rooms[shortcut_room_idx],
            &shortcut_pts,
            1_750,
            Some(0),
        );

        let shortcut_levers = vec![SecretShortcutLever {
            id: 0,
            room_idx: shortcut_room_idx as u8,
            x_mm: sx,
            z_mm: sz,
            y_mm: sy,
            unlocks_corridor_idx: shortcut_corr_idx,
            label_zh: "奇门暗墙捷径铁掣",
        }];

        // Hidden treasure alcoves in branching dead-ends + sanctum chest.
        let mut alcoves = Vec::new();
        for (idx, &de) in dead_ends.iter().take(2).enumerate() {
            let (ax, ay, az) = rooms[de].center_mm();
            alcoves.push(SecretTreasureAlcove {
                id: idx as u8,
                room_idx: de as u8,
                x_mm: ax,
                z_mm: az,
                y_mm: ay,
                is_epic_reliquary: idx == 0,
                label_zh: if idx == 0 {
                    "迷宫绝壁秘藏金匣"
                } else {
                    "岔道暗室古锦箱"
                },
            });
        }
        let (bx, by, bz) = rooms[boss_idx].center_mm();
        alcoves.push(SecretTreasureAlcove {
            id: alcoves.len() as u8,
            room_idx: boss_idx as u8,
            x_mm: bx,
            z_mm: bz - 2_000,
            y_mm: by,
            is_epic_reliquary: true,
            label_zh: "迷宫中枢镇殿宝匣",
        });

        let trap_period = stream.range_i32(88, 128) as u16;
        let mut traps = Vec::new();
        for (ti, &de) in dead_ends.iter().enumerate() {
            let (tx, ty, tz) = rooms[de].center_mm();
            traps.push(SecretTrapDef {
                id: ti as u8,
                room_idx: de as u8,
                kind: if ti % 2 == 0 {
                    SecretTrapKind::PoisonDartPlate
                } else {
                    SecretTrapKind::FlameGrate
                },
                x_mm: tx,
                z_mm: tz + 900,
                y_mm: ty,
                radius_mm: 1_500,
                period_ticks: trap_period,
                phase_ticks: ((ti as u16) * 29) % trap_period,
            });
        }
        let (px, py, pz) = rooms[puzzle_idx].center_mm();
        let pillars = vec![
            SecretPillarDef {
                x_mm: bx - 3_000,
                z_mm: bz - 3_000,
                y_mm: by,
                radius_mm: 480,
                toppled: false,
            },
            SecretPillarDef {
                x_mm: bx + 3_000,
                z_mm: bz - 3_000,
                y_mm: by,
                radius_mm: 480,
                toppled: false,
            },
            SecretPillarDef {
                x_mm: px - 2_400,
                z_mm: pz - 2_400,
                y_mm: py,
                radius_mm: 450,
                toppled: false,
            },
            SecretPillarDef {
                x_mm: px + 2_400,
                z_mm: pz + 2_400,
                y_mm: py,
                radius_mm: 450,
                toppled: false,
            },
        ];
        let props = vec![
            SecretPropDef {
                kind: PropKind::BronzeBrazier,
                x_mm: ox - 2_200,
                z_mm: oz - 1_800,
                y_mm: y,
                yaw_u16: 0,
            },
            SecretPropDef {
                kind: PropKind::BronzeBrazier,
                x_mm: px + 2_000,
                z_mm: pz - 1_800,
                y_mm: y,
                yaw_u16: 0,
            },
            SecretPropDef {
                kind: PropKind::IncenseCenser,
                x_mm: bx,
                z_mm: bz - 3_200,
                y_mm: y,
                yaw_u16: 0,
            },
        ];

        Self {
            realm,
            archetype: SecretRealmArchetype::ProceduralMaze,
            run_index,
            pcg_seed,
            origin_x_mm: ox,
            origin_z_mm: oz,
            entry_room_idx: 0,
            puzzle_room_idx: puzzle_idx as u8,
            boss_sanctum_idx: boss_idx as u8,
            rooms,
            corridors,
            pillars,
            traps,
            shortcut_levers,
            alcoves,
            canal_bridges: Vec::new(),
            city_services: Vec::new(),
            props,
        }
    }

    /// Generates a monumental multi-room subterranean Song Underground City (`8` chambers):
    /// vaulted lantern plaza with 6 stone columns, twin subterranean canal bridges, ghost-market
    /// merchant arcade, ancient underground shrine, hidden guild reliquary, shortcut sluice & Sanctum.
    fn generate_underground_city(
        realm: SecretRealmId,
        run_index: u32,
        pcg_seed: u64,
        rng: &mut RngService,
    ) -> Self {
        let spec = realm.spec();
        let (ox, oz) = spec.subterranean_origin_mm();
        let stream = rng.stream(RngStreamId::World);
        let flip: i32 = if stream.chance_bps(5_000) { 1 } else { -1 };
        let y = SECRET_REALM_BASE_Y_MM;

        let rooms = vec![
            // 0: Entry Cistern Gate
            SecretRoomDef {
                id: 0,
                role: SecretRoomRole::EntryVestibule,
                floor_level: 0,
                y_mm: y,
                min_x_mm: ox - 5_400,
                max_x_mm: ox + 5_400,
                min_z_mm: oz - 4_800,
                max_z_mm: oz + 4_800,
                is_dead_end: false,
                grid_col: 1,
                grid_row: 0,
            },
            // 1: Vaulted Lantern Plaza (18 m x 14 m grand columned cavern square!)
            SecretRoomDef {
                id: 1,
                role: SecretRoomRole::VaultedPlaza,
                floor_level: 0,
                y_mm: y,
                min_x_mm: ox - 9_000,
                max_x_mm: ox + 9_000,
                min_z_mm: oz - 24_000,
                max_z_mm: oz - 10_000,
                is_dead_end: false,
                grid_col: 1,
                grid_row: 1,
            },
            // 2: Subterranean Canal Bridge Crossing
            SecretRoomDef {
                id: 2,
                role: SecretRoomRole::SubterraneanCanal,
                floor_level: 0,
                y_mm: y,
                min_x_mm: ox - 6_200,
                max_x_mm: ox + 6_200,
                min_z_mm: oz - 38_000,
                max_z_mm: oz - 28_000,
                is_dead_end: false,
                grid_col: 1,
                grid_row: 2,
            },
            // 3: Ghost-Market Arcade (hidden merchant stalls & lantern awnings)
            SecretRoomDef {
                id: 3,
                role: SecretRoomRole::GhostMarketArcade,
                floor_level: 0,
                y_mm: y,
                min_x_mm: ox + flip * 16_000 - 6_000,
                max_x_mm: ox + flip * 16_000 + 6_000,
                min_z_mm: oz - 23_000,
                max_z_mm: oz - 11_000,
                is_dead_end: false,
                grid_col: 2,
                grid_row: 1,
            },
            // 4: Subterranean Shrine & Acoustic Puzzle Altar
            SecretRoomDef {
                id: 4,
                role: SecretRoomRole::PuzzleChamber,
                floor_level: 0,
                y_mm: y,
                min_x_mm: ox - flip * 16_000 - 5_600,
                max_x_mm: ox - flip * 16_000 + 5_600,
                min_z_mm: oz - 23_000,
                max_z_mm: oz - 11_000,
                is_dead_end: false,
                grid_col: 0,
                grid_row: 1,
            },
            // 5: Hidden Guild Vault Alcove off Ghost-Market Arcade
            SecretRoomDef {
                id: 5,
                role: SecretRoomRole::HiddenTreasureAlcove,
                floor_level: 0,
                y_mm: y,
                min_x_mm: ox + flip * 16_000 - 4_200,
                max_x_mm: ox + flip * 16_000 + 4_200,
                min_z_mm: oz - 36_500,
                max_z_mm: oz - 28_500,
                is_dead_end: true,
                grid_col: 2,
                grid_row: 2,
            },
            // 6: Shortcut Sluice Gallery
            SecretRoomDef {
                id: 6,
                role: SecretRoomRole::ShortcutGateRoom,
                floor_level: 0,
                y_mm: y,
                min_x_mm: ox - flip * 16_000 - 4_400,
                max_x_mm: ox - flip * 16_000 + 4_400,
                min_z_mm: oz - 36_500,
                max_z_mm: oz - 28_500,
                is_dead_end: false,
                grid_col: 0,
                grid_row: 2,
            },
            // 7: Sunken Sanctum Hall
            SecretRoomDef {
                id: 7,
                role: SecretRoomRole::BossSanctum,
                floor_level: 0,
                y_mm: y,
                min_x_mm: ox - 9_200,
                max_x_mm: ox + 9_200,
                min_z_mm: oz - 58_000,
                max_z_mm: oz - 42_000,
                is_dead_end: false,
                grid_col: 1,
                grid_row: 3,
            },
        ];

        let links: &[(usize, usize)] = &[(0, 1), (1, 2), (1, 3), (1, 4), (3, 5), (2, 6), (2, 7)];
        let mut corridors: Vec<SecretCorridorDef> = links
            .iter()
            .enumerate()
            .map(|(i, &(a, b))| Self::make_corridor(i as u8, &rooms[a], &rooms[b], 2_200, None))
            .collect();

        let (mx, my, mz) = rooms[3].center_mm();
        let (shx, shy, shz) = rooms[4].center_mm();
        let (ax, ay, az) = rooms[5].center_mm();
        let (scx, scy, scz) = rooms[6].center_mm();
        let (bx, by, bz) = rooms[7].center_mm();

        // 3-segment U-shaped outer sluice gallery routing outside Room 4 (Shrine) with 3.2 m wall
        // clearance: `(ox, oz) -> (peri_x, oz) -> (peri_x, scz) -> (scx, scz)`.
        let peri_x = ox - flip * 27_000;
        let shortcut_corr_idx = corridors.len() as u8;
        Self::push_polyline_corridors(
            &mut corridors,
            &rooms[0],
            &rooms[6],
            &[(ox, oz), (peri_x, oz), (peri_x, scz), (scx, scz)],
            2_200,
            Some(0),
        );

        let canal_bridges = vec![
            SecretBridgeDef {
                min_x_mm: ox - 2_400,
                max_x_mm: ox + 2_400,
                min_z_mm: oz - 38_000,
                max_z_mm: oz - 28_000,
                deck_y_mm: y + 480,
                label_zh: "幽灯暗河石拱桥",
            },
            SecretBridgeDef {
                min_x_mm: ox - 2_200,
                max_x_mm: ox + 2_200,
                min_z_mm: oz - 28_000,
                max_z_mm: oz - 24_000,
                deck_y_mm: y + 360,
                label_zh: "水城北津引桥",
            },
        ];
        let city_services = vec![
            SecretCityServiceNode {
                id: 0,
                kind: SecretCityServiceKind::GhostMerchant,
                room_idx: 3,
                x_mm: mx,
                z_mm: mz,
                y_mm: my,
                label_zh: "地下鬼市奇货商",
            },
            SecretCityServiceNode {
                id: 1,
                kind: SecretCityServiceKind::AncientShrine,
                room_idx: 4,
                x_mm: shx,
                z_mm: shz,
                y_mm: shy,
                label_zh: "水城古石神龛",
            },
        ];
        let shortcut_levers = vec![SecretShortcutLever {
            id: 0,
            room_idx: 6,
            x_mm: scx,
            z_mm: scz,
            y_mm: scy,
            unlocks_corridor_idx: shortcut_corr_idx,
            label_zh: "暗渠闸道捷径铁掣",
        }];
        let alcoves = vec![
            SecretTreasureAlcove {
                id: 0,
                room_idx: 5,
                x_mm: ax,
                z_mm: az,
                y_mm: ay,
                is_epic_reliquary: true,
                label_zh: "暗城行会沉金库",
            },
            SecretTreasureAlcove {
                id: 1,
                room_idx: 7,
                x_mm: bx,
                z_mm: bz - 5_400,
                y_mm: by,
                is_epic_reliquary: true,
                label_zh: "地下城主秘藏匣",
            },
        ];
        let pillars = vec![
            SecretPillarDef {
                x_mm: ox - 6_000,
                z_mm: oz - 13_000,
                y_mm: y,
                radius_mm: 560,
                toppled: false,
            },
            SecretPillarDef {
                x_mm: ox + 6_000,
                z_mm: oz - 13_000,
                y_mm: y,
                radius_mm: 560,
                toppled: false,
            },
            SecretPillarDef {
                x_mm: ox - 6_000,
                z_mm: oz - 21_000,
                y_mm: y,
                radius_mm: 560,
                toppled: false,
            },
            SecretPillarDef {
                x_mm: ox + 6_000,
                z_mm: oz - 21_000,
                y_mm: y,
                radius_mm: 560,
                toppled: false,
            },
            SecretPillarDef {
                x_mm: bx - 6_000,
                z_mm: bz - 4_600,
                y_mm: by,
                radius_mm: 580,
                toppled: false,
            },
            SecretPillarDef {
                x_mm: bx + 6_000,
                z_mm: bz - 4_600,
                y_mm: by,
                radius_mm: 580,
                toppled: false,
            },
        ];
        let traps = vec![SecretTrapDef {
            id: 0,
            room_idx: 2,
            kind: SecretTrapKind::FloodCurrent,
            x_mm: ox,
            z_mm: oz - 33_000,
            y_mm: y,
            radius_mm: 1_900,
            period_ticks: 108,
            phase_ticks: 18,
        }];
        let props = vec![
            SecretPropDef {
                kind: PropKind::StoneLantern,
                x_mm: ox - 4_200,
                z_mm: oz - 17_000,
                y_mm: y,
                yaw_u16: 0,
            },
            SecretPropDef {
                kind: PropKind::StoneLantern,
                x_mm: ox + 4_200,
                z_mm: oz - 17_000,
                y_mm: y,
                yaw_u16: 0,
            },
            SecretPropDef {
                kind: PropKind::BronzeBrazier,
                x_mm: mx - 2_800,
                z_mm: mz + 2_200,
                y_mm: y,
                yaw_u16: 0,
            },
            SecretPropDef {
                kind: PropKind::BronzeBrazier,
                x_mm: shx + 2_400,
                z_mm: shz - 2_000,
                y_mm: y,
                yaw_u16: 0,
            },
            SecretPropDef {
                kind: PropKind::IncenseCenser,
                x_mm: bx,
                z_mm: bz - 6_000,
                y_mm: y,
                yaw_u16: 0,
            },
        ];

        Self {
            realm,
            archetype: SecretRealmArchetype::UndergroundCity,
            run_index,
            pcg_seed,
            origin_x_mm: ox,
            origin_z_mm: oz,
            entry_room_idx: 0,
            puzzle_room_idx: 4,
            boss_sanctum_idx: 7,
            rooms,
            corridors,
            pillars,
            traps,
            shortcut_levers,
            alcoves,
            canal_bridges,
            city_services,
            props,
        }
    }

    /// Generates an atmospheric overgrown Ancient Ruin complex (`7` chambers):
    /// collapsed outer court, mossy colonnade with toppled columns, Sword-Stele / Observatory altar,
    /// vine-choked reliquary alcove, shortcut arch & Ancient Guardian Sanctum.
    fn generate_ancient_ruins(
        realm: SecretRealmId,
        run_index: u32,
        pcg_seed: u64,
        rng: &mut RngService,
    ) -> Self {
        let spec = realm.spec();
        let (ox, oz) = spec.subterranean_origin_mm();
        let stream = rng.stream(RngStreamId::World);
        let flip: i32 = if stream.chance_bps(5_000) { 1 } else { -1 };
        let y = SECRET_REALM_BASE_Y_MM + 4_000; // -20 m shallow sunken sanctuary

        let rooms = vec![
            // 0: Overgrown Entry Court
            SecretRoomDef {
                id: 0,
                role: SecretRoomRole::EntryVestibule,
                floor_level: 0,
                y_mm: y,
                min_x_mm: ox - 5_800,
                max_x_mm: ox + 5_800,
                min_z_mm: oz - 5_000,
                max_z_mm: oz + 5_000,
                is_dead_end: false,
                grid_col: 1,
                grid_row: 0,
            },
            // 1: Mossy Ruined Colonnade
            SecretRoomDef {
                id: 1,
                role: SecretRoomRole::RuinedColonnade,
                floor_level: 0,
                y_mm: y,
                min_x_mm: ox - 7_200,
                max_x_mm: ox + 7_200,
                min_z_mm: oz - 22_000,
                max_z_mm: oz - 10_000,
                is_dead_end: false,
                grid_col: 1,
                grid_row: 1,
            },
            // 2: Stele / Astronomical Puzzle Hall
            SecretRoomDef {
                id: 2,
                role: SecretRoomRole::PuzzleChamber,
                floor_level: 0,
                y_mm: y,
                min_x_mm: ox + flip * 15_000 - 5_800,
                max_x_mm: ox + flip * 15_000 + 5_800,
                min_z_mm: oz - 22_000,
                max_z_mm: oz - 10_000,
                is_dead_end: false,
                grid_col: 2,
                grid_row: 1,
            },
            // 3: Vine-Choked Hidden Reliquary Alcove
            SecretRoomDef {
                id: 3,
                role: SecretRoomRole::HiddenTreasureAlcove,
                floor_level: 0,
                y_mm: y,
                min_x_mm: ox + flip * 15_000 - 4_200,
                max_x_mm: ox + flip * 15_000 + 4_200,
                min_z_mm: oz - 35_000,
                max_z_mm: oz - 27_000,
                is_dead_end: true,
                grid_col: 2,
                grid_row: 2,
            },
            // 4: Collapsed Shortcut Archway
            SecretRoomDef {
                id: 4,
                role: SecretRoomRole::ShortcutGateRoom,
                floor_level: 0,
                y_mm: y,
                min_x_mm: ox - flip * 14_000 - 4_400,
                max_x_mm: ox - flip * 14_000 + 4_400,
                min_z_mm: oz - 22_000,
                max_z_mm: oz - 12_000,
                is_dead_end: false,
                grid_col: 0,
                grid_row: 1,
            },
            // 5: Inner Ruin Forecourt
            SecretRoomDef {
                id: 5,
                role: SecretRoomRole::CorridorJunction,
                floor_level: 0,
                y_mm: y,
                min_x_mm: ox - 5_200,
                max_x_mm: ox + 5_200,
                min_z_mm: oz - 34_000,
                max_z_mm: oz - 26_000,
                is_dead_end: false,
                grid_col: 1,
                grid_row: 2,
            },
            // 6: Ancient Guardian Altar Sanctum (`18 m × 16 m`)
            SecretRoomDef {
                id: 6,
                role: SecretRoomRole::BossSanctum,
                floor_level: 0,
                y_mm: y,
                min_x_mm: ox - 9_000,
                max_x_mm: ox + 9_000,
                min_z_mm: oz - 54_000,
                max_z_mm: oz - 38_000,
                is_dead_end: false,
                grid_col: 1,
                grid_row: 3,
            },
        ];

        let links: &[(usize, usize)] = &[(0, 1), (1, 2), (2, 3), (1, 4), (1, 5), (5, 6)];
        let mut corridors: Vec<SecretCorridorDef> = links
            .iter()
            .enumerate()
            .map(|(i, &(a, b))| Self::make_corridor(i as u8, &rooms[a], &rooms[b], 2_100, None))
            .collect();

        let (px, py, pz) = rooms[2].center_mm();
        let (ax, ay, az) = rooms[3].center_mm();
        let (scx, scy, scz) = rooms[4].center_mm();
        let (bx, by, bz) = rooms[6].center_mm();

        // 2-segment orthogonal L-shortcut gallery `(ox, oz) -> (scx, oz) -> (scx, scz)` clearing Room 1!
        let shortcut_corr_idx = corridors.len() as u8;
        Self::push_polyline_corridors(
            &mut corridors,
            &rooms[0],
            &rooms[4],
            &[(ox, oz), (scx, oz), (scx, scz)],
            2_100,
            Some(0),
        );

        let service_kind = match realm {
            SecretRealmId::TangCliffSwordSteleRuins => SecretCityServiceKind::SwordSteleAltar,
            SecretRealmId::PreSongAstronomicalRuins => SecretCityServiceKind::ObservatoryArmillary,
            _ => SecretCityServiceKind::AncientShrine,
        };
        let service_label = match realm {
            SecretRealmId::TangCliffSwordSteleRuins => "残唐无锋剑碑祭坛",
            SecretRealmId::PreSongAstronomicalRuins => "古观星台浑天仪座",
            _ => "沉莲青石古佛坛",
        };
        let city_services = vec![SecretCityServiceNode {
            id: 0,
            kind: service_kind,
            room_idx: 2,
            x_mm: px,
            z_mm: pz,
            y_mm: py,
            label_zh: service_label,
        }];
        let shortcut_levers = vec![SecretShortcutLever {
            id: 0,
            room_idx: 4,
            x_mm: scx,
            z_mm: scz,
            y_mm: scy,
            unlocks_corridor_idx: shortcut_corr_idx,
            label_zh: "残垣暗门捷径石掣",
        }];
        let alcoves = vec![
            SecretTreasureAlcove {
                id: 0,
                room_idx: 3,
                x_mm: ax,
                z_mm: az,
                y_mm: ay,
                is_epic_reliquary: true,
                label_zh: "古藤秘窟遗珍匣",
            },
            SecretTreasureAlcove {
                id: 1,
                room_idx: 6,
                x_mm: bx,
                z_mm: bz - 5_200,
                y_mm: by,
                is_epic_reliquary: true,
                label_zh: "古殿神坛剑匣",
            },
        ];
        let pillars = vec![
            SecretPillarDef {
                x_mm: ox - 4_800,
                z_mm: oz - 13_000,
                y_mm: y,
                radius_mm: 520,
                toppled: true,
            },
            SecretPillarDef {
                x_mm: ox + 4_800,
                z_mm: oz - 13_000,
                y_mm: y,
                radius_mm: 520,
                toppled: false,
            },
            SecretPillarDef {
                x_mm: ox - 4_800,
                z_mm: oz - 19_000,
                y_mm: y,
                radius_mm: 520,
                toppled: false,
            },
            SecretPillarDef {
                x_mm: ox + 4_800,
                z_mm: oz - 19_000,
                y_mm: y,
                radius_mm: 520,
                toppled: true,
            },
            SecretPillarDef {
                x_mm: bx - 5_800,
                z_mm: bz - 4_200,
                y_mm: by,
                radius_mm: 560,
                toppled: false,
            },
            SecretPillarDef {
                x_mm: bx + 5_800,
                z_mm: bz - 4_200,
                y_mm: by,
                radius_mm: 560,
                toppled: false,
            },
        ];
        let traps = vec![SecretTrapDef {
            id: 0,
            room_idx: 5,
            kind: SecretTrapKind::FallingSlate,
            x_mm: ox,
            z_mm: oz - 30_000,
            y_mm: y,
            radius_mm: 1_750,
            period_ticks: 114,
            phase_ticks: 24,
        }];
        let props = vec![
            SecretPropDef {
                kind: PropKind::StoneLantern,
                x_mm: ox - 3_400,
                z_mm: oz - 2_600,
                y_mm: y,
                yaw_u16: 0,
            },
            SecretPropDef {
                kind: PropKind::StoneLantern,
                x_mm: ox + 3_400,
                z_mm: oz - 2_600,
                y_mm: y,
                yaw_u16: 0,
            },
            SecretPropDef {
                kind: PropKind::IncenseCenser,
                x_mm: px,
                z_mm: pz - 2_400,
                y_mm: y,
                yaw_u16: 0,
            },
            SecretPropDef {
                kind: PropKind::BronzeBrazier,
                x_mm: bx - 4_200,
                z_mm: bz + 3_200,
                y_mm: y,
                yaw_u16: 0,
            },
            SecretPropDef {
                kind: PropKind::BronzeBrazier,
                x_mm: bx + 4_200,
                z_mm: bz + 3_200,
                y_mm: y,
                yaw_u16: 0,
            },
        ];

        Self {
            realm,
            archetype: SecretRealmArchetype::AncientRuins,
            run_index,
            pcg_seed,
            origin_x_mm: ox,
            origin_z_mm: oz,
            entry_room_idx: 0,
            puzzle_room_idx: 2,
            boss_sanctum_idx: 6,
            rooms,
            corridors,
            pillars,
            traps,
            shortcut_levers,
            alcoves,
            canal_bridges: Vec::new(),
            city_services,
            props,
        }
    }

    /// Entry room spawn coordinates `(x_mm, y_mm, z_mm)`.
    #[inline]
    pub fn entry_spawn_mm(&self) -> (i32, i32, i32) {
        self.rooms[usize::from(self.entry_room_idx)].center_mm()
    }

    /// Center coordinates `(x_mm, y_mm, z_mm)` for `room_idx`.
    #[inline]
    pub fn room_center_mm(&self, room_idx: usize) -> Option<(i32, i32, i32)> {
        self.rooms.get(room_idx).map(SecretRoomDef::center_mm)
    }

    /// Returns true if `(x_mm, z_mm)` with `radius_mm` is walkable inside any chamber or open corridor.
    pub fn is_walkable(
        &self,
        x_mm: i32,
        z_mm: i32,
        radius_mm: i32,
        unlocked_shortcut_mask: u8,
    ) -> bool {
        if self
            .rooms
            .iter()
            .any(|r| r.contains_with_pad(x_mm, z_mm, radius_mm))
        {
            return true;
        }
        self.corridors.iter().any(|c| {
            let open = c
                .requires_shortcut_lever
                .is_none_or(|lid| (unlocked_shortcut_mask & (1u8 << (lid & 7))) != 0);
            open && c.contains_with_pad(x_mm, z_mm, radius_mm)
        })
    }

    /// Resolves which room index contains `(x_mm, z_mm)`, or `None` if standing in a connecting corridor.
    pub fn room_index_at(&self, x_mm: i32, z_mm: i32) -> Option<u8> {
        self.rooms
            .iter()
            .find(|r| r.contains_with_pad(x_mm, z_mm, 0))
            .map(|r| r.id)
    }

    /// Clamps `(x_mm, z_mm)` safely inside `room_idx` with `radius_mm` wall margin.
    pub fn clamp_to_room(
        &self,
        room_idx: usize,
        x_mm: i32,
        z_mm: i32,
        radius_mm: i32,
    ) -> (i32, i32) {
        let Some(r) = self.rooms.get(room_idx) else {
            let (sx, _, sz) = self.entry_spawn_mm();
            return (sx, sz);
        };
        let min_x = r.min_x_mm + radius_mm;
        let max_x = (r.max_x_mm - radius_mm).max(min_x);
        let min_z = r.min_z_mm + radius_mm;
        let max_z = (r.max_z_mm - radius_mm).max(min_z);
        (x_mm.clamp(min_x, max_x), z_mm.clamp(min_z, max_z))
    }

    /// Lists all rooms directly reachable in 1 step from `room_idx` given `unlocked_shortcut_mask`.
    pub fn adjacent_rooms(&self, room_idx: u8, unlocked_shortcut_mask: u8) -> Vec<u8> {
        let mut out = Vec::new();
        for c in &self.corridors {
            let open = c
                .requires_shortcut_lever
                .is_none_or(|lid| (unlocked_shortcut_mask & (1u8 << (lid & 7))) != 0);
            if !open {
                continue;
            }
            if c.room_a == room_idx && !out.contains(&c.room_b) {
                out.push(c.room_b);
            } else if c.room_b == room_idx && !out.contains(&c.room_a) {
                out.push(c.room_a);
            }
        }
        out.sort_unstable();
        out
    }

    /// Resolves smooth walkable floor elevation (`mm`), storey level, and room/stair label at
    /// `(x_mm, z_mm)`, linearly interpolating height along `is_stair_transition` corridors so
    /// multi-level dungeon descents ramp smoothly instead of dropping abruptly at room boundaries.
    pub fn floor_y_at(
        &self,
        x_mm: i32,
        z_mm: i32,
        fallback_room_idx: u8,
        unlocked_shortcut_mask: u8,
    ) -> (i32, u8, &'static str) {
        if let Some(rm_idx) = self.room_index_at(x_mm, z_mm)
            && let Some(rm) = self.rooms.get(usize::from(rm_idx))
        {
            return (rm.y_mm, rm.floor_level, rm.role.label_zh());
        }
        for c in &self.corridors {
            let open = c
                .requires_shortcut_lever
                .is_none_or(|lid| (unlocked_shortcut_mask & (1u8 << (lid & 7))) != 0);
            if !open
                || x_mm < c.min_x_mm
                || x_mm > c.max_x_mm
                || z_mm < c.min_z_mm
                || z_mm > c.max_z_mm
            {
                continue;
            }
            if c.is_stair_transition
                && let (Some(ra), Some(rb)) = (
                    self.rooms.get(usize::from(c.room_a)),
                    self.rooms.get(usize::from(c.room_b)),
                )
            {
                let (ax, ay, az) = ra.center_mm();
                let (bx, by, bz) = rb.center_mm();
                let span_x = c.max_x_mm - c.min_x_mm;
                let span_z = c.max_z_mm - c.min_z_mm;
                let (t_num, t_den) = if span_x >= span_z && bx != ax {
                    (i64::from(x_mm - ax), i64::from(bx - ax))
                } else if bz != az {
                    (i64::from(z_mm - az), i64::from(bz - az))
                } else {
                    (1, 2)
                };
                let t_bps = ((t_num * 10_000) / t_den).clamp(0, 10_000);
                let y = ay + (((i64::from(by - ay)) * t_bps) / 10_000) as i32;
                let fl = if t_bps < 5_000 {
                    ra.floor_level
                } else {
                    rb.floor_level
                };
                return (y, fl, "秘境深阶");
            }
            let fl = self
                .rooms
                .get(usize::from(c.room_a))
                .map_or(0, |r| r.floor_level);
            return (c.y_mm, fl, "秘境石廊");
        }
        self.rooms
            .get(usize::from(fallback_room_idx))
            .map_or((SECRET_REALM_BASE_Y_MM, 0, "隐秘地宫"), |r| {
                (r.y_mm, r.floor_level, r.role.label_zh())
            })
    }

    /// Deterministic integer BFS solvability & continuous `PLAYER_RADIUS_MM = 400` physical
    /// walkability verification across every room, primary corridor, and unlocked shortcut corridor!
    pub fn verify_bfs_solvable(&self) -> SecretRealmBfsProof {
        let n = self.rooms.len();
        let bfs_with_mask = |mask: u8| -> Vec<u16> {
            let mut dist = vec![u16::MAX; n];
            let mut q = VecDeque::new();
            let start = usize::from(self.entry_room_idx);
            if start < n {
                dist[start] = 0;
                q.push_back(start);
            }
            while let Some(u) = q.pop_front() {
                for nxt in self.adjacent_rooms(u as u8, mask) {
                    let v = usize::from(nxt);
                    if v < n && dist[v] == u16::MAX {
                        dist[v] = dist[u] + 1;
                        q.push_back(v);
                    }
                }
            }
            dist
        };

        let dist_base = bfs_with_mask(0);
        let dist_shortcut = bfs_with_mask(0xFF);
        let reachable_rooms = dist_base.iter().filter(|&&d| d != u16::MAX).count();
        let p_hops = dist_base
            .get(usize::from(self.puzzle_room_idx))
            .copied()
            .filter(|&d| d != u16::MAX);
        let s_hops = dist_base
            .get(usize::from(self.boss_sanctum_idx))
            .copied()
            .filter(|&d| d != u16::MAX);
        let s_short_hops = dist_shortcut
            .get(usize::from(self.boss_sanctum_idx))
            .copied()
            .filter(|&d| d != u16::MAX);
        let dead_end_count = self.rooms.iter().filter(|r| r.is_dead_end).count();

        // Exact continuous disc-walkability proof at `SECRET_REALM_WALK_RADIUS_MM = 400`:
        // 1. Every corridor segment centerline sampled every 200 mm must satisfy `is_walkable(..., 400, mask)`.
        // 2. For every logical edge `(room_a, room_b, is_shortcut)`, the union of
        //    `{room_a, room_b} ∪ segments(room_a, room_b)` must form ONE single connected component
        //    under the exact disc-overlap relation (`overlap_x >= 2*R && overlap_z >= 2*R`), proving
        //    a `400 mm` player circle walks continuously from `room_a` to `room_b` with zero void gaps!
        // 3. No shortcut corridor segment may slice into any unrelated room (`id != room_a && id != room_b`).
        let r = SECRET_REALM_WALK_RADIUS_MM;
        let boxes_allow_disc = |a: [i32; 4], b: [i32; 4]| -> bool {
            let ox = a[1].min(b[1]) - a[0].max(b[0]);
            let oz = a[3].min(b[3]) - a[2].max(b[2]);
            ox >= 2 * r && oz >= 2 * r
        };
        let boxes_overlap_strict = |a: [i32; 4], b: [i32; 4]| -> bool {
            a[1].min(b[1]) > a[0].max(b[0]) && a[3].min(b[3]) > a[2].max(b[2])
        };

        let mut all_corridors_walkable = !self.corridors.is_empty();
        // Collect unique logical `(room_a, room_b, is_shortcut)` edges
        let mut unique_edges: Vec<(u8, u8, bool)> = Vec::new();
        for c in &self.corridors {
            let key = (c.room_a, c.room_b, c.requires_shortcut_lever.is_some());
            if !unique_edges.contains(&key) {
                unique_edges.push(key);
            }
            let mask = if c.requires_shortcut_lever.is_some() {
                0xFF
            } else {
                0
            };
            // Verify every 200 mm point along the corridor's long-axis centerline is walkable at radius 400.
            let span_x = c.max_x_mm - c.min_x_mm;
            let span_z = c.max_z_mm - c.min_z_mm;
            if span_x < 2 * r || span_z < 2 * r {
                all_corridors_walkable = false;
                break;
            }
            let cx = (c.min_x_mm + c.max_x_mm) / 2;
            let cz = (c.min_z_mm + c.max_z_mm) / 2;
            if span_x >= span_z {
                let mut x = c.min_x_mm + r;
                while x <= c.max_x_mm - r {
                    if !self.is_walkable(x, cz, r, mask) {
                        all_corridors_walkable = false;
                        break;
                    }
                    x += 200;
                }
                if !self.is_walkable(c.max_x_mm - r, cz, r, mask) {
                    all_corridors_walkable = false;
                }
            } else {
                let mut z = c.min_z_mm + r;
                while z <= c.max_z_mm - r {
                    if !self.is_walkable(cx, z, r, mask) {
                        all_corridors_walkable = false;
                        break;
                    }
                    z += 200;
                }
                if !self.is_walkable(cx, c.max_z_mm - r, r, mask) {
                    all_corridors_walkable = false;
                }
            }
            // Shortcut corridors must NEVER slice through unrelated rooms!
            if c.requires_shortcut_lever.is_some() {
                let cbox = [c.min_x_mm, c.max_x_mm, c.min_z_mm, c.max_z_mm];
                for rm in &self.rooms {
                    if rm.id != c.room_a && rm.id != c.room_b {
                        let rbox = [rm.min_x_mm, rm.max_x_mm, rm.min_z_mm, rm.max_z_mm];
                        if boxes_overlap_strict(cbox, rbox) {
                            all_corridors_walkable = false;
                        }
                    }
                }
            }
        }

        if all_corridors_walkable {
            for &(ra_id, rb_id, is_short) in &unique_edges {
                let (Some(ra), Some(rb)) = (
                    self.rooms.get(usize::from(ra_id)),
                    self.rooms.get(usize::from(rb_id)),
                ) else {
                    all_corridors_walkable = false;
                    break;
                };
                let mut nodes: Vec<[i32; 4]> = Vec::new();
                nodes.push([ra.min_x_mm, ra.max_x_mm, ra.min_z_mm, ra.max_z_mm]);
                nodes.push([rb.min_x_mm, rb.max_x_mm, rb.min_z_mm, rb.max_z_mm]);
                for c in &self.corridors {
                    if c.room_a == ra_id
                        && c.room_b == rb_id
                        && c.requires_shortcut_lever.is_some() == is_short
                    {
                        nodes.push([c.min_x_mm, c.max_x_mm, c.min_z_mm, c.max_z_mm]);
                    }
                }
                let mut seen = vec![false; nodes.len()];
                let mut q = VecDeque::new();
                seen[0] = true;
                q.push_back(0usize);
                while let Some(u) = q.pop_front() {
                    for v in 0..nodes.len() {
                        if !seen[v] && boxes_allow_disc(nodes[u], nodes[v]) {
                            seen[v] = true;
                            q.push_back(v);
                        }
                    }
                }
                // Room A (0) MUST reach Room B (1) and every segment in the polyline!
                if !seen.into_iter().all(|ok| ok) {
                    all_corridors_walkable = false;
                    break;
                }
            }
        }

        let solvable = reachable_rooms == n
            && p_hops.is_some_and(|h| h >= 1)
            && s_hops.is_some_and(|h| h >= 2)
            && all_corridors_walkable;

        SecretRealmBfsProof {
            total_rooms: n,
            reachable_rooms,
            entry_to_puzzle_hops: p_hops,
            entry_to_sanctum_hops: s_hops,
            shortcut_entry_to_sanctum_hops: s_short_hops,
            dead_end_count,
            all_corridors_walkable,
            solvable,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn w22_secret_dungeons_cover_all_12_realms_4_archetypes_6_entrances_4_puzzles_and_bfs_solvability()
     {
        assert_eq!(SECRET_REALM_SPECS.len(), SECRET_REALM_COUNT);
        let mut arch_counts = [0usize; 4];
        let mut ent_counts = [0usize; 6];
        let mut puz_counts = [0usize; 4];
        let mut seen_regions = Vec::new();

        for (idx, &realm) in SecretRealmId::ALL.iter().enumerate() {
            assert_eq!(realm.index(), idx);
            assert_eq!(SecretRealmId::from_u8(idx as u8), Some(realm));
            let spec = realm.spec();
            assert_eq!(spec.id, realm);
            assert!(
                !seen_regions.contains(&spec.region),
                "duplicate region {:?}",
                spec.region
            );
            seen_regions.push(spec.region);
            arch_counts[spec.archetype as usize] += 1;
            ent_counts[spec.entrance_kind as usize] += 1;
            puz_counts[spec.puzzle_kind as usize] += 1;
            assert!((3..=5).contains(&spec.puzzle_step_count));
            assert_eq!(spec.clues.len(), 2);

            // Deterministic generation & continuous 400mm BFS walkability across 4 seeds and 2 farm runs!
            for &seed in &[42u64, 2026_0519u64, 1_080u64, 9_999u64] {
                let l0a = SecretRealmLayout::generate(seed, realm, 0);
                let l0b = SecretRealmLayout::generate(seed, realm, 0);
                assert_eq!(
                    l0a, l0b,
                    "layout must be bit-exact deterministic for {:?}",
                    realm
                );
                let proof0 = l0a.verify_bfs_solvable();
                assert!(
                    proof0.solvable,
                    "realm {:?} seed={seed} must be BFS solvable: {:?}",
                    realm, proof0
                );
                assert_eq!(proof0.reachable_rooms, proof0.total_rooms);
                assert!(proof0.all_corridors_walkable);
                let (sx, _, sz) = l0a.entry_spawn_mm();
                assert!(l0a.is_walkable(sx, sz, SECRET_REALM_WALK_RADIUS_MM, 0));
                assert_eq!(l0a.room_index_at(sx, sz), Some(l0a.entry_room_idx));
                assert!(!l0a.shortcut_levers.is_empty());
                assert!(!l0a.alcoves.is_empty());

                match spec.archetype {
                    SecretRealmArchetype::MultiLevelDungeon => {
                        assert_eq!(spec.floor_count, 3);
                        assert!(l0a.rooms.iter().any(|r| r.floor_level == 0));
                        assert!(l0a.rooms.iter().any(|r| r.floor_level == 1));
                        assert!(l0a.rooms.iter().any(|r| r.floor_level == 2));
                        let stair = l0a
                            .corridors
                            .iter()
                            .find(|c| c.is_stair_transition && c.requires_shortcut_lever.is_none())
                            .expect("primary stair transition corridor");
                        let mx = (stair.min_x_mm + stair.max_x_mm) / 2;
                        let mz = (stair.min_z_mm + stair.max_z_mm) / 2;
                        let (sy, _, slbl) = l0a.floor_y_at(mx, mz, 0, 0);
                        let ya = l0a.rooms[usize::from(stair.room_a)].y_mm;
                        let yb = l0a.rooms[usize::from(stair.room_b)].y_mm;
                        assert!(
                            sy >= ya.min(yb) && sy <= ya.max(yb),
                            "stair ramp elevation {sy} must interpolate between {ya} and {yb}"
                        );
                        assert!(slbl == "秘境深阶" || !slbl.is_empty());
                    }
                    SecretRealmArchetype::ProceduralMaze => {
                        assert_eq!(l0a.rooms.len(), 16);
                        assert!(
                            proof0.dead_end_count >= 3,
                            "maze {:?} must have >= 3 branching dead-ends, got {}",
                            realm,
                            proof0.dead_end_count
                        );
                        assert!(!l0a.traps.is_empty());
                    }
                    SecretRealmArchetype::UndergroundCity => {
                        assert!(!l0a.canal_bridges.is_empty());
                        assert!(l0a.city_services.len() >= 2);
                        assert!(l0a.pillars.len() >= 6);
                    }
                    SecretRealmArchetype::AncientRuins => {
                        assert!(!l0a.city_services.is_empty());
                        assert!(l0a.pillars.iter().any(|p| p.toppled));
                    }
                }

                let l1 = SecretRealmLayout::generate(seed, realm, 1);
                assert_ne!(l0a.pcg_seed, l1.pcg_seed);
                assert!(l1.verify_bfs_solvable().solvable);
            }
        }
        assert_eq!(arch_counts, [3, 3, 3, 3]);
        assert_eq!(ent_counts, [2, 2, 2, 2, 2, 2]);
        assert_eq!(puz_counts, [3, 3, 3, 3]);

        // Anti-tautology negative control: a detached/floating shortcut slab (old diagonal defect)
        // MUST be caught and rejected by `verify_bfs_solvable()` at `PLAYER_RADIUS_MM = 400`!
        let mut detached =
            SecretRealmLayout::generate(42, SecretRealmId::BianjingLanternCisternCity, 0);
        assert!(detached.verify_bfs_solvable().solvable);
        for c in &mut detached.corridors {
            if c.requires_shortcut_lever.is_some() {
                c.min_x_mm += 5_000;
                c.max_x_mm += 5_000;
            }
        }
        let bad_proof = detached.verify_bfs_solvable();
        assert!(
            !bad_proof.all_corridors_walkable && !bad_proof.solvable,
            "detached floating shortcut corridor MUST fail 400mm walkability proof: {:?}",
            bad_proof
        );
    }
}
