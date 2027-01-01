//! Deterministic gameplay input choreography driving the 30-second M7 showcase video &
//! 16 keyframe visual-QA captures through `SimWorld::step(PlayerIntent)`.

use std::sync::OnceLock;

pub(crate) mod capture_schedule;
pub(crate) mod review;
pub(crate) mod shot;
use shot::ShotAnchor;

use bevy::prelude::Resource;
use jianghu_core::UnifiedProgressSnapshot;
use jianghu_sim::{AutonomousPlayerBot, PlayerIntent, PlaytestPersona, SimWorld};
use jianghu_world::qinghe::layout::{Furnishing, PITCHES};

use crate::{
    world_render::{ArchVizPose, CinemaScopeState},
    wuxia_mythos::MythicCgPlate,
};

/// Wave-14 (`M122`, `sota_vfx_16`): Restrained Act II tavern horizontal pan (m) keeping the brick
/// hearth, crane rug, brocade aisle runner & dressed east lattice partition balanced (`center_flat < 28%`).
pub(crate) const SOTA_ACT2_EYE_PAN_X_M: f32 = 0.14;
/// Wave-14 (`M122`, `sota_vfx_16`): Act II tavern interior camera vertical FOV (degrees).
pub(crate) const SOTA_ACT2_FOV_DEG: f32 = 53.0;

// The older art reels can still be used to inspect the individual pieces.
// Resolve the focus from the same survey as the props and body checks.
fn stall_portrait(
    piece: Furnishing,
    eye: [f32; 3],
    aim: [f32; 2],
    fov_deg: f32,
) -> Option<ArchVizPose> {
    let (x, z) = PITCHES.iter().find(|p| p.piece == piece)?.feet.centre;
    let (x, z) = (x as f32 * 0.001, z as f32 * 0.001);
    Some(ArchVizPose {
        eye_pos: [x + eye[0], eye[1], z + eye[2]],
        look_target: [x + aim[0], aim[1], z],
        fov_deg,
    })
}

fn m97_finale_subtitle() -> &'static str {
    static CACHE: OnceLock<String> = OnceLock::new();
    CACHE
        .get_or_init(|| UnifiedProgressSnapshot::canonical().format_showcase_finale_subtitle())
        .as_str()
}

fn m97_beat3_caption() -> &'static str {
    static CACHE: OnceLock<String> = OnceLock::new();
    CACHE
        .get_or_init(|| UnifiedProgressSnapshot::canonical().format_showcase_beat3_caption())
        .as_str()
}

fn m97_beat4_caption() -> &'static str {
    static CACHE: OnceLock<String> = OnceLock::new();
    CACHE
        .get_or_init(|| UnifiedProgressSnapshot::canonical().format_showcase_beat4_caption())
        .as_str()
}

fn m97_beat14_badge() -> &'static str {
    static CACHE: OnceLock<String> = OnceLock::new();
    CACHE
        .get_or_init(|| UnifiedProgressSnapshot::canonical().format_showcase_beat14_badge())
        .as_str()
}

fn world_map_shot_caption() -> &'static str {
    static CACHE: OnceLock<String> = OnceLock::new();
    CACHE
        .get_or_init(|| UnifiedProgressSnapshot::canonical().format_world_map_shot_caption())
        .as_str()
}

// M84 and the M88–M97 tours share one edit. Inherited layers use the
// active director's cuts, including the HUD hold through frame 855.
fn tour_shot(frame: u32) -> (usize, f32) {
    const CUTS: [u32; 17] = [
        0, 38, 94, 152, 210, 268, 326, 384, 442, 500, 558, 616, 674, 732, 790, 856, 900,
    ];
    let f = frame.min(CUTS[CUTS.len() - 1] - 1);
    let beat = CUTS.partition_point(|&cut| cut <= f) - 1;
    let start = CUTS[beat];
    let last = CUTS[beat + 1] - 1;
    (beat, (f - start) as f32 / (last - start) as f32)
}

// Activity, travel and solar clock inputs keep their authored 56-frame timing.
// Their titles and closing camera follow the active edit.
fn legacy_shot(frame: u32) -> (usize, f32) {
    let beat = ((frame / 56) as usize).min(15);
    let offset = frame - beat as u32 * 56;
    (beat, (offset as f32 / 56.0).min(1.0))
}

fn overlay_shot(kind: ShowcaseKind, frame: u32) -> (usize, f32) {
    if matches!(
        kind,
        ShowcaseKind::BiomechPropsFoliageM85
            | ShowcaseKind::AnatomyAegisHudM86
            | ShowcaseKind::InteriorGiShaftsM87
    ) {
        legacy_shot(frame)
    } else {
        tour_shot(frame)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShowcaseKind {
    CombatAndWorld,
    CrowdLodOverview,
    WeekLifeChronicle,
    QinggongAndMenpai,
    MenpaiAndCitadel,
    RealismGeology,
    PeakFortressUltra,
    SuzhouLivingWorld,
    HighFidelityWorld,
    SeamlessDungeonCrawl,
    ContinuousControllerOdyssey,
    SongOpenRoadOdyssey,
    WorldEngineM37,
    ContinentCharactersM38,
    LivingGastronomyM39,
    UnifiedSurveysM40,
    CulinaryBiopicM41,
    MultiCohortQaM42,
    MmorpgHudM43,
    AssetRefinementM44,
    AutonomousLivingM45,
    GuofengCoutureM47,
    OntologyPipelineM48,
    LivingOdysseyM49,
    AutonomousVisualPatrolM51,
    FullIntegrationM52,
    SacredMountainsM55,
    MaritimeWeatherBossM58,
    ShaolinVoyageFestivalM61,
    CinematicUpgradeV2M64,
    PropsFurnishingOverhaulM66,
    CityArchExpansionM68,
    Wave1ContinentExpansionM69,
    Wave2ContinentExpansionM70,
    Wave3CapstoneM71,
    EmpireTransitChiaroscuroM72,
    BotaniqEcosystemConvoyM73,
    WindTerrainAmbushM74,
    SeamlessHorizonBiomechM75,
    CelestialWildlifeM76,
    WuxiaUltimatesLotusM77,
    ReactiveWildlifeSoundscapeM78,
    WuxiaWave2M79,
    BossLegendsM80,
    SquadsLairsM81,
    SongFestivalsM82,
    CitadelRaidM83,
    InteractiveFestivalsM84,
    BiomechPropsFoliageM85,
    AnatomyAegisHudM86,
    InteriorGiShaftsM87,
    TombGiMirrorPuzzleM88,
    CompanionSquadM89,
    CulinaryMasteryM90,
    Wave4FrontiersM91,
    BanquetTournamentM92,
    WorldMapQuestM93,
    Wave5ACitiesM94,
    BountyBoardM95,
    Wave5BEmpire100M96,
    DualViewGapEvalM97,
    WestLakePassage,
    WestLakeResident,
    QinghePlay,
    QingheReview,
    QingheStudy,
    QingheReturn,
    WorldMapCoverageAtlas,
    LongExplorationOdyssey,
    HorizonOdyssey,
    LivingDayEcosystem,
    SotaCombatVfx,
    LocomotionStress,
    BattleStyleStress,
}

impl ShowcaseKind {
    pub(crate) fn at_counter(self) -> bool {
        matches!(self, Self::QinghePlay | Self::QingheReview) || self.tick_by_tick()
    }

    pub(crate) fn tick_by_tick(self) -> bool {
        matches!(self, Self::QingheStudy | Self::QingheReturn)
    }
}

#[derive(Clone, Debug)]
pub struct ShowcaseStep {
    pub intent: PlayerIntent,
    pub caption: &'static str,
    pub target_zoom: f32,
    pub target_orbit_rad: f32,
    pub time_of_day: f32,
    pub day_number: u16,
    pub camera_focus_override: Option<[f32; 2]>,
    pub teleport_mm: Option<(i32, i32)>,
    pub teleport_floor: Option<u8>,
    pub drawer_open: bool,
    pub drawer_tab: Option<u8>,
    pub ensure_full_rage: bool,
    /// Optional artistic Song worldview map override: `(zoom, pan_m, selected_pin_idx)`.
    pub world_map_view: Option<(f32, [f32; 2], usize)>,
    pub keyframe_name: Option<String>,
    /// M35 time-lapse multiplier (`1` = real-time, `2..=4` = uncut speed-up during long travel).
    pub sim_speed_mult: u8,
    /// M35 Housing-Agency Archviz inspection HUD mode.
    pub archviz_mode: bool,
    /// M35 Dual-Stick `R3` combat target lock-on.
    pub lock_on_target: bool,
    /// M35 Museum-grade Wuxia CG scroll cut-in plate & alpha.
    pub cg_plate: Option<(MythicCgPlate, f32)>,
    /// M35 Bottom-center emulated controller & time-lapse telemetry pill.
    pub controller_badge: Option<&'static str>,
    /// M37 Real-Estate Eye-Level Two-Point ArchViz Perspective camera override (`Some` switches to `ArchVizPerspective`).
    pub archviz_pose: Option<ArchVizPose>,
}

#[derive(Resource)]
pub struct ShowcaseDirector {
    pub kind: ShowcaseKind,
    pub total_frames: u32,
    shop_hold: PlayerIntent,
    pub current_caption: &'static str,
    pub target_zoom: f32,
    pub target_orbit_rad: f32,
    pub m35_stage: u8,
    pub m35_stage_frames: u32,
    pub m35_wp_idx: usize,
    pub m35_wp_frames: u32,
    pub m35_key_emitted: [bool; 16],
    pub locale_override: Option<jianghu_core::UiLocale>,
    /// M62 Optional `2.39:1` CinemaScope Director Mode override (letterbox, clean HUD, optical DOF, intertitles).
    pub cinema_override: Option<CinemaScopeState>,
    /// M86 Optional `F12` Song Resident Anatomy Editorial HUD override `(tab 0..4, resident_idx 0..32)`.
    pub anatomy_hud_override: Option<(usize, usize)>,
    /// M93 Optional `[M]` Worldview Map interactive filter & quest pin override `(tier_filter_u8, show_quests, selected_quest_idx)`.
    pub world_map_extras: Option<(u8, bool, Option<usize>)>,
    /// M114 Wave-6 Over-Shoulder Horizon Chase Perspective override (`0` hard camera cuts).
    pub horizon_chase_override: bool,
    /// Coordinate space of the requested camera. The presented pose is
    /// resolved once, after every substep for the frame has completed.
    pub(crate) shot_anchor: ShotAnchor,
    /// M114 Wave-6 Pinned Horizon Landmark override (`Some(Some(region))` locks compass chevron without opening `[M]`).
    pub pinned_horizon_override: Option<Option<jianghu_world::WorldRegionId>>,
    /// M114 Wave-6 Exact per-frame substep ceiling & maximum horizontal displacement cap (`mm`) for zero-teleport continent rides.
    pub exact_substeps_override: Option<u8>,
    pub max_frame_disp_mm_override: Option<i32>,
    /// M114 Wave-6 Glue 4 cached `ContinentWaygraph` spur-highway & stone-arch bridge route for `HorizonOdyssey`.
    horizon_odyssey_route: Vec<(i32, i32)>,
    horizon_odyssey_vaults: Vec<usize>,
    horizon_odyssey_cursor: usize,
    horizon_odyssey_in_act4: bool,
    /// M115 Wave-7 (`W6`) cached `SettlementNavGraph` state for zero-cut `--living-day-tour`.
    living_day_stage: usize,
    living_day_route: Vec<(i32, i32, bool)>,
    living_day_cursor: usize,
    living_day_dwell_frames: u32,
    living_day_last_pos: (i32, i32),
    living_day_stuck_frames: u8,
    living_day_detour_frames: u8,
    living_day_detour_sign: i8,
    living_day_visited_venues: Vec<&'static str>,
    living_day_kf_next: usize,
    /// Wave-15 (`M123`, `W15-6B`) continuous close-up locomotion stress tour state machine.
    loco_stress_phase: u8,
    loco_stress_indoor_dwell: u16,
    loco_stress_kf_next: usize,
    loco_stress_cam_off: [f32; 3],
    loco_stress_look_y: f32,
    loco_stress_fov_deg: f32,
    /// Wave-16 (`M124`, `W16-7`) continuous 60fps close-up battle style & Houdini VFX stress tour state.
    battle_stress_kf_next: usize,
    battle_stress_cam_off: [f32; 3],
    battle_stress_look_y: f32,
    battle_stress_fov_deg: f32,
    /// Track 2 optional `qa/burst_*/*.png` frame relative path emitted by showcases (e.g. `SotaCombatVfx`).
    pub pending_burst_relpath: Option<String>,
    /// M51 Tier 2 Live GPU-Rendered Autonomous Visual Patrol bot cohort (5 personas).
    pub m51_bots: [AutonomousPlayerBot; 5],
    /// M55 Live Mountain Pilgrim Climber bot driving authentic Huashan & Emei stair ascents.
    pub m55_climber: AutonomousPlayerBot,
}

impl ShowcaseDirector {
    pub fn new(kind: ShowcaseKind) -> Self {
        let total_frames = match kind {
            ShowcaseKind::CombatAndWorld => 900,        // 30.0 s @ 30 fps
            ShowcaseKind::CrowdLodOverview => 150,      // 5.0 s @ 30 fps
            ShowcaseKind::WeekLifeChronicle => 1080, // 36.0 s @ 30 fps (cohesive 7-day 4-region Song odyssey)
            ShowcaseKind::QinggongAndMenpai => 720, // 24.0 s @ 30 fps (轻功屋脊破窗 + 武当仙山 + 汴京樊楼 + 丐帮天下无狗)
            ShowcaseKind::MenpaiAndCitadel => 900, // 30.0 s @ 30 fps (听风悬城立体雄关 + 飞龙在天/六脉/中冲/少商/北斗神兽/天下无狗)
            ShowcaseKind::RealismGeology => 900, // 30.0 s @ 30 fps (M24-M26 祁连大漠·沧浪雪峰真实地质生态 + 写实材质光影对比)
            ShowcaseKind::PeakFortressUltra => 900, // 30.0 s @ 30 fps 1080p (M28-M31 凌霄铁关城多室峰堡 + 1K/2K PBR + Blender 家具 + 宋刻矢量字)
            ShowcaseKind::SuzhouLivingWorld => 1080, // 36.0 s @ 30 fps 1080p (M32 姑苏桃花坞醉仙楼坊 + 六大兵刃套装 + 四大新绝学 + 十三项精致动作生活交互)
            ShowcaseKind::HighFidelityWorld => 1080, // 36.0 s @ 30 fps 1080p (M33 山文甲胄锦袍 + 战马骑乘 + 猛虎仙鹤神鹿 + 十大器物物质反应 + 苍龙破九霄体积特效)
            ShowcaseKind::SeamlessDungeonCrawl => 1080, // 36.0 s @ 30 fps 1080p (M34 根因画质修复 + 流畅武学/骑乘动画 + 城野无缝穿行 + PCG地下古墓解谜/破壁/Boss弱点/分级刷宝重置)
            ShowcaseKind::ContinuousControllerOdyssey => 1080, // 36.0 s @ 30 fps 1080p (M35 零瞬移一镜到底手柄实机 + 稳态定轴镜头 + 房产验房/城规/北宋百业 + 史诗神话特效CG)
            ShowcaseKind::SongOpenRoadOdyssey => 1080, // 36.0 s @ 30 fps 1080p (M36 北宋开放世界官道漫游 + 杏花村/十里茶棚/商车游客/翠溪生态/劫镖奇遇/姑苏/隐秘地宫 + Stoneshard 生存探索)
            ShowcaseKind::WorldEngineM37 => 1080, // 36.0 s @ 30 fps 1080p (M37 全世界引擎升级: 物理水深折射/Hex-POM地质/北宋视差窗/瑞利云穹/两点透视ArchViz/异步Ring2-3远景/4096 GPU VAT人群/多群体+立体图审计)
            ShowcaseKind::ContinentCharactersM38 => 1080, // 36.0 s @ 30 fps 1080p (M38 24公里流式大陆 + HM08 27关节10-FACS宋代全群像 + 实时HM08 VAT人群 + 定时轮/Lisp-AOT/AVX-512内核)
            ShowcaseKind::LivingGastronomyM39 => 1080, // 36.0 s @ 30 fps 1080p (M39 真实民生机制 + 丝滑去木偶步态 + 6700万图谱与进出口供应链 + 宋代神级庖厨珍馐与室内外书画题匾)
            ShowcaseKind::UnifiedSurveysM40 => 1080, // 36.0 s @ 30 fps 1080p (M40 六维现实世界实测数据融合: 真实SRTM中国DEM与D8水文 + 元丰九域志23路户籍商税 + WorldClim农候 + 熙宁物价生命表 + 平江图/营造法式 + USGS光谱植被带)
            ShowcaseKind::CulinaryBiopicM41 => 1080, // 36.0 s @ 30 fps 1080p (M41 根因穿模与排版修复 + 双层字体/中英双语国际化 + 《味圣行纪》七幕传奇与柏格森×斯宾诺莎原子本体论引擎)
            ShowcaseKind::MultiCohortQaM42 => 960, // 32.0 s @ 30 fps 1080p (M42 十六队列多维度实机逐帧视觉质检 + 根因铺装/灰泥/远山法线/室内光柱/HUD零重叠全量复核)
            ShowcaseKind::MmorpgHudM43 => 720, // 24.0 s @ 30 fps 1080p (M43 MMORPG 标杆界面重塑: 图绘供物冷却帘/残血缓降条/首领目标框/增益托盘/千里江山3D肖像背景/全中英国际化)
            ShowcaseKind::AssetRefinementM44 => 960, // 32.0 s @ 30 fps 1080p (M44 Blender 5.3 六大北宋精雕PBR英雄资产全境实装 + 十六队列最终复核对比)
            ShowcaseKind::AutonomousLivingM45 => 720, // 24.0 s @ 30 fps 1080p (M45 适配 survival-lab 十三哲自驱民生内核 + 32活态市民实时决策与全境巡检)
            ShowcaseKind::GuofengCoutureM47 => 720, // 24.0 s @ 30 fps 1080p (M47 国风雅韵华服与市井器物美学增丰：六大流光锦绣/香粉/古筝/油纸伞/彩幡/花朝彩楼巡检)
            ShowcaseKind::OntologyPipelineM48 => 720, // 24.0 s @ 30 fps 1080p (M48 北宋六层物产本体网络与并行管线六大工坊实景巡检)
            ShowcaseKind::LivingOdysseyM49 => 720, // 24.0 s @ 30 fps 1080p (M49 编年史叙事与味圣行纪全栈融合终验：自驱民生×国风华服×百工本体×终极行纪)
            ShowcaseKind::AutonomousVisualPatrolM51 => 720, // 24.0 s @ 30 fps 1080p (M51 零帧灰模根因消除 + 玄墨宋锦侠客行卷 + Tier2实机自驱巡检)
            ShowcaseKind::FullIntegrationM52 => 720, // 24.0 s @ 30 fps 1080p (M52 自驱民生×六层物产本体中英双语界面全栈终验)
            ShowcaseKind::SacredMountainsM55 => 720, // 24.0 s @ 30 fps 1080p (M55 西岳华山×峨眉金顶云海佛光×武当仙山×听风修缮×SOTA视觉评审)
            ShowcaseKind::MaritimeWeatherBossM58 => 720, // 24.0 s @ 30 fps 1080p (M58 泉州刺桐港海丝×四季六态动态气象×华山/峨眉双宗师论剑×逆光轮廓光影终验)
            ShowcaseKind::ShaolinVoyageFestivalM61 => 720, // 24.0 s @ 30 fps 1080p (M61 嵩山少林塔林×玄慈方丈论剑×泉州海丝远航×北宋四季孔明灯会终验)
            ShowcaseKind::CinematicUpgradeV2M64 => 900, // 30.0 s @ 30 fps 1080p (M64 2.39:1 CinemaScope 电影版终验: 双态积水雨纹/体积雾/1K Scharr PBR/景深散景/三山海丝)
            ShowcaseKind::PropsFurnishingOverhaulM66 => 900, // 30.0 s @ 30 fps 1080p (M66 雕塑石狮/福船吊机/十六骨油纸伞/彩楼石牌坊/御街陈设/室内陈设/[F9] HUD 安全框终验)
            ShowcaseKind::CityArchExpansionM68 => 900, // 30.0 s @ 30 fps 1080p (M68 城规建筑双评审 + XPBD 随风酒旗茶幌帆旗 + 福船四浮筒浮力 + 跨州府民生扩容终验)
            ShowcaseKind::Wave1ContinentExpansionM69 => 900, // 30.0 s @ 30 fps 1080p (M69 大宋九州扩容第一波: 临安西湖/成都锦官/河西敦煌 16可游地域全景终验)
            ShowcaseKind::Wave2ContinentExpansionM70 => 900, // 30.0 s @ 30 fps 1080p (M70 大宋九州扩容第二波: 洛阳龙门/扬州二十四桥/燕云雄关 19可游地域全景终验)
            ShowcaseKind::Wave3CapstoneM71 => 900, // 30.0 s @ 30 fps 1080p (M71 终章: 广州番坊/东岳泰山 21/21全境贯通 + 动态<=3宏区GPU流式驻留终验)
            ShowcaseKind::EmpireTransitChiaroscuroM72 => 900, // 30.0 s @ 30 fps 1080p (M72 万里水陆漕运商旅网 + 瑞利天光补光电影级明暗 V3)
            ShowcaseKind::BotaniqEcosystemConvoyM73 => 900, // 30.0 s @ 30 fps 1080p (M73 Botaniq 高密度五层生态植被扩容 + 押镖护漕跨州行商终验)
            ShowcaseKind::WindTerrainAmbushM74 => 900, // 30.0 s @ 30 fps 1080p (M74 风拂万木GPU风摇着色器 + 无条纹远黛重峦 + 四季植被 + 押镖伏击实战)
            ShowcaseKind::SeamlessHorizonBiomechM75 => 900, // 30.0 s @ 30 fps 1080p (M75 v39 6.14km 无缝视界 + v38/ChargenV2 三摇杆灵步生风 + 零冻结缓动终验)
            ShowcaseKind::CelestialWildlifeM76 => 900, // 30.0 s @ 30 fps 1080p (M76 雕琢青龙飞龙在天 + 四季落英流萤红叶瑞雪 + 丹顶鹤锦鲤生息终验)
            ShowcaseKind::WuxiaUltimatesLotusM77 => 900, // 30.0 s @ 30 fps 1080p (M77 天下无狗真龙破土 + 北斗神兽天象阵 + 栖霞并蒂红莲全雕琢终验)
            ShowcaseKind::ReactiveWildlifeSoundscapeM78 => 900, // 30.0 s @ 30 fps 1080p (M78 惊鹤起汀锦鲤跃波 + 四季多生态空间声场终验)
            ShowcaseKind::WuxiaWave2M79 => 900, // 30.0 s @ 30 fps 1080p (M79 达摩金钟掌 + 冰魄广寒莲 + 万剑归宗全雕琢绝学终验)
            ShowcaseKind::BossLegendsM80 => 900, // 30.0 s @ 30 fps 1080p (M80 江湖群雄谱六阶首领死斗 + 只狼悟空弹反识破绝杀 + 十二维度评审)
            ShowcaseKind::SquadsLairsM81 => 900, // 30.0 s @ 30 fps 1080p (M81 铁盾枪阵死士护法精锐小队 + 无缝秘境战旗 + 可摧毁雕龙石柱战鼎终验)
            ShowcaseKind::SongFestivalsM82 => 900, // 30.0 s @ 30 fps 1080p (M82 大宋灯节奇观 · 西湖放河灯画舫灯船巡游 + 茶百戏斗茶盛会 + 50/50 尺度终验)
            ShowcaseKind::CitadelRaidM83 => 900, // 30.0 s @ 30 fps 1080p (M83 镇岳天堡飞檐破关 · 多层可摧毁敌楼木栈 + 轻功捷径 + 镇岳套装秘库 + 铁浮屠战尊 + 53/53)
            ShowcaseKind::InteractiveFestivalsM84 => 900, // 30.0 s @ 30 fps 1080p (M84 画舫登船放灯点茶 · 西湖扬州灯船登舟 + 皇家祈福莲灯 + 可玩茶百戏斗茶 + 56/56)
            ShowcaseKind::BiomechPropsFoliageM85 => 900, // 30.0 s @ 30 fps 1080p (M85 v11/v12 宋人仿生步态与衣褶 + 八大宋制手执器物 + 0.42 逆光透叶 + u32 PCG 跨卡一致 + 64/64)
            ShowcaseKind::AnatomyAegisHudM86 => 900, // 30.0 s @ 30 fps 1080p (M86 F12 四页宋民剖析HUD + AEGIS四趟联合主动集CBF防穿盾 + FNV-1a视线实证溯源)
            ShowcaseKind::InteriorGiShaftsM87 => 900, // 30.0 s @ 30 fps 1080p (M87 AFTERLIGHT 五弹六瓣室内GI + Jimenez IGN 丁达尔光柱 + 2K风化微粒与接地AO + 博山香炉火盆 66/66)
            ShowcaseKind::TombGiMirrorPuzzleM88 => 900, // 30.0 s @ 30 fps 1080p (M88 地下古墓地宫 AFTERLIGHT 六瓣天窗火盆GI + IGN幽冥光柱 + 三铜镜引光解玄玉印机关 68/68)
            ShowcaseKind::CompanionSquadM89 => 900, // 30.0 s @ 30 fps 1080p (M89 侠侣门徒同行 · 林晚/苏书生/展捕头 AEGIS编队 + 三大合击绝技 + 21域跨州同行 70/70)
            ShowcaseKind::CulinaryMasteryM90 => 900, // 30.0 s @ 30 fps 1080p (M90 神级庖厨 · 四阶交互掌勺翻炒点茶 + 汝窑天青御膳盅 + 铁锅灶台 + F12 宋宴供应实测 72/72)
            ShowcaseKind::Wave4FrontiersM91 => 900, // 30.0 s @ 30 fps 1080p (M91 Wave 4 三路实装 · 荆湖南岳麓书院 + 利州剑门雄关 + 夔州白帝瞿塘 · 24/24域 89.3%覆盖 75/75)
            ShowcaseKind::BanquetTournamentM92 => 900, // 30.0 s @ 30 fps 1080p (M92 御宴食神大会 · 侠侣协同三道斗味 + 御宴品评主案 + 奇香宝匣 + F12 御宴实测 77/77)
            ShowcaseKind::WorldMapQuestM93 => 900, // 30.0 s @ 30 fps 1080p (M93 舆图大观交互筛查 + 12九州活动标信 + 动态君印 + 24域驿马直达)
            ShowcaseKind::Wave5ACitiesM94 => 900, // 30.0 s @ 30 fps 1080p (M94 Wave 5A · Jingdezhen/Wuchang/Lushan + EN-first/ZH-aux + 93.9% Atlas + AR7 80/80)
            ShowcaseKind::BountyBoardM95 => 900, // 30.0 s @ 30 fps 1080p (M95 Dynamic Imperial Bounty & Merchant Guild Commission Board + F12 Telemetry + AR7 82/82)
            ShowcaseKind::Wave5BEmpire100M96 => 900, // 30.0 s @ 30 fps 1080p (M96 Wave 5B Final Graduation · Bianhe/Cangzhou/Luzhou/Zigong · 100.0% 23/23 Full 3D · 31/31 Regions · AR7 86/86)
            ShowcaseKind::DualViewGapEvalM97 => 900, // 30.0 s @ 30 fps 1080p (M97 Dual View-Mode: Default Project Zomboid Isometric Cutaway vs ArchViz Dev/Maintenance + Report-70 Gap-Aware Ledger)
            ShowcaseKind::WestLakePassage => review::WEST_FRAMES,
            ShowcaseKind::WestLakeResident => review::RESIDENT_FRAMES,
            ShowcaseKind::QinghePlay | ShowcaseKind::QingheReview => review::SHOP_FRAMES,
            ShowcaseKind::QingheStudy | ShowcaseKind::QingheReturn => 2 * review::SHOP_FRAMES,
            ShowcaseKind::WorldMapCoverageAtlas => 10, // Quick 1080p `[M]` Song Empire Atlas Coverage Snapshot (23 circuits marked on map)
            ShowcaseKind::LongExplorationOdyssey => 1_800, // 60.0 s @ 30 fps continuous real-PlayerIntent 6-segment exploration tour
            ShowcaseKind::HorizonOdyssey => 1_800, // 60.0 s @ 30 fps 100% zero-cut, zero-teleport Qinghe -> Wuchang Yellow Crane Horizon Odyssey
            ShowcaseKind::LivingDayEcosystem => 1_800, // 60.0 s @ 30 fps 100% zero-cut, zero-teleport Qinghe Living-Day Civic Ecosystem Tour (`M115`)
            ShowcaseKind::SotaCombatVfx => 1_800, // 30.0 s @ 60 fps 3-Act SOTA physics combat & real-time VFX showcase
            ShowcaseKind::LocomotionStress => 1_800, // 30.0 s @ 60 fps unbroken 6-beat close-up locomotion stress showcase (`M123` `W15-6B`)
            ShowcaseKind::BattleStyleStress => 1_800, // 30.0 s @ 60 fps unbroken 6-beat close-up battle style & Houdini VFX stress showcase (`M124` `W16-7`)
        };
        let initial_caption = match kind {
            ShowcaseKind::WeekLifeChronicle => "第一日 · 清河早市 · 虹桥晨烟",
            ShowcaseKind::CrowdLodOverview => "人群远景 · 千六同屏 · 十万宋民",
            ShowcaseKind::CombatAndWorld => "一 · 清河晴昼 · 虹桥漕影",
            ShowcaseKind::QinggongAndMenpai => "一 · 轻功踏雪 · 飞檐走壁",
            ShowcaseKind::MenpaiAndCitadel => "一 · 听风悬城 · 瓮城玄铁关",
            ShowcaseKind::RealismGeology => "一 · 祁连大漠 · 风蚀沙丘与雅丹",
            ShowcaseKind::PeakFortressUltra => "一 · 听风悬城 · 玄石瓮城雄关",
            ShowcaseKind::SuzhouLivingWorld => "一 · 姑苏桃花坞 · 醉仙楼坊石狮彩灯",
            ShowcaseKind::HighFidelityWorld => "一 · 山文甲胄锦袍 · 昆仑灵玉博山香炉",
            ShowcaseKind::SeamlessDungeonCrawl => "一 · 姑苏晴光 · 根因画质与群像修缮",
            ShowcaseKind::ContinuousControllerOdyssey => "一 · 清明清河 · 零旋转稳态镜头与北宋百业",
            ShowcaseKind::SongOpenRoadOdyssey => "一 · 清河启程 · 渡虹桥出关厢踏青州官道",
            ShowcaseKind::WorldEngineM37 => "一 · 清河水韵 · 物理水深折射与四千宋民 GPU 群像",
            ShowcaseKind::ContinentCharactersM38 => {
                "一 · 宋韵群像 · 27关节 10-FACS 活态面容与行者近影"
            }
            ShowcaseKind::LivingGastronomyM39 => {
                "一 · 清明文韵 · 清河酒楼匾额楹联、晓市炊饼与丝滑步态"
            }
            ShowcaseKind::UnifiedSurveysM40 => {
                "一 · 实测山河 · SRTM 卫星高程中国总图与《元丰九域志》23路"
            }
            ShowcaseKind::CulinaryBiopicM41 => {
                "一 · 根因修缮 · 零穿模侠背、双层清晰字体与清河酒楼无瑕珍馐"
            }
            ShowcaseKind::MultiCohortQaM42 => {
                "队列 1A · 行者近影 · 零穿模侠背、佩剑间隙与零重叠双层HUD"
            }
            ShowcaseKind::MmorpgHudM43 => {
                "一 · MMORPG 标杆界面 · 门派徽章、图绘供物槽与右上增益托盘"
            }
            ShowcaseKind::AssetRefinementM44 => {
                "M44 队列 1A · 精雕英雄资产全境实装 · 翘檐宫灯柱与青石古街"
            }
            ShowcaseKind::AutonomousLivingM45 => {
                "M45 十三哲自驱民生 · 清河三十二活民实时欲望函数与雅韵市井"
            }
            ShowcaseKind::GuofengCoutureM47 => {
                "M47 国风雅韵华服 · 流霞披帛 · 幽兰香粉阁 · 雅乐古筝 · 西湖油纸伞 · 花朝彩楼"
            }
            ShowcaseKind::OntologyPipelineM48 => {
                "M48 北宋物产本体网络 · 12道24原材10工坊48品类 · 零牛鞭供需与并行管线"
            }
            ShowcaseKind::LivingOdysseyM49 => {
                "M49 清河编年与味圣行纪 · M45–M49 全栈融合终极实机巡检"
            }
            ShowcaseKind::AutonomousVisualPatrolM51 => {
                "M51 实机自驱巡检 · 零帧灰模消除 · 玄墨宋锦行卷与五人格真机自治"
            }
            ShowcaseKind::FullIntegrationM52 => {
                "M52 全栈融合终验 · 零灰模 · 自驱民生×六层物产本体中英双语界面"
            }
            ShowcaseKind::SacredMountainsM55 => {
                "M55 西岳华山 · 峨眉金顶云海佛光 · 登峰苦旅与SOTA视觉品鉴"
            }
            ShowcaseKind::MaritimeWeatherBossM58 => {
                "M58 泉州刺桐港 · 四季动态气象 · 华山峨眉双宗师论剑终验"
            }
            ShowcaseKind::ShaolinVoyageFestivalM61 => {
                "M61 嵩山少林禅武 · 泉州海丝远航 · 北宋四季孔明灯会终验"
            }
            ShowcaseKind::CinematicUpgradeV2M64 => {
                "M64 电影版 2.39:1 · 江南烟雨积水、体积雾光柱、1K Scharr PBR 与光学景深"
            }
            ShowcaseKind::PropsFurnishingOverhaulM66 => {
                "M66 匠心器物重塑 · 精雕石狮、福船吊机、彩楼石牌坊、街坊布景与室内陈设"
            }
            ShowcaseKind::CityArchExpansionM68 => {
                "M68 城规建筑双评审 · XPBD 宋韵酒旗帆旗、福船浮力与九州扩容底座"
            }
            ShowcaseKind::Wave1ContinentExpansionM69 => {
                "M69 大宋九州扩容第一波 · 临安西湖、成都锦官与河西敦煌万里山河"
            }
            ShowcaseKind::Wave2ContinentExpansionM70 => {
                "M70 大宋九州扩容第二波 · 洛阳龙门石窟、扬州二十四桥与燕云居庸雄关"
            }
            ShowcaseKind::Wave3CapstoneM71 => {
                "M71 万里山河全境贯通 · 广州番坊、东岳泰山与动态 GPU 宏区流式驻留（<=3）"
            }
            ShowcaseKind::EmpireTransitChiaroscuroM72 => {
                "M72 大宋万里水陆漕运商旅网 · 十二支漕船驼队官驿车与瑞利天光明暗升级 V3"
            }
            ShowcaseKind::BotaniqEcosystemConvoyM73 => {
                "M73 Botaniq 五层高密度生态植被大扩容 · 垂柳迎客松古榕翠竹牡丹荷莲与押镖护漕"
            }
            ShowcaseKind::WindTerrainAmbushM74 => {
                "M74 风拂万木 GPU 风摇与四季远黛重峦 · 无等高条纹青绿山水与押镖伏击实战"
            }
            ShowcaseKind::SeamlessHorizonBiomechM75 => {
                "M75 万里无垠 6.14km 无缝天际线 · 三摇杆仿生步态与大宋六骏全量升级"
            }
            ShowcaseKind::CelestialWildlifeM76 => {
                "M76 游龙戏水落英飞雪 · 雕琢青龙飞龙在天、四季灵氛与大宋丹顶鹤锦鲤"
            }
            ShowcaseKind::WuxiaUltimatesLotusM77 => {
                "M77 真龙破土碧水红莲 · 天下无狗苍龙、北斗七星瑞兽与栖霞多瓣红莲"
            }
            ShowcaseKind::ReactiveWildlifeSoundscapeM78 => {
                "M78 惊鹤起汀万籁和鸣 · 锦鲤惊跃涟漪、丹顶鹤警鸣与大宋四季空间声景"
            }
            ShowcaseKind::WuxiaWave2M79 => {
                "M79 金刚梵钟冰魄剑阵 · 达摩金钟掌、冰魄广寒莲与万剑归宗全雕琢绝学"
            }
            ShowcaseKind::BossLegendsM80 => {
                "M80 江湖绝巅宗师死斗 · 六阶金庸古龙风云首领 × 只狼悟空弹反识破绝杀"
            }
            ShowcaseKind::SquadsLairsM81 => {
                "M81 秘境破阵铁甲伏兵 · 四类精锐护卫协同战术、无缝首领据点与可摧毁石柱战鼎"
            }
            ShowcaseKind::SongFestivalsM82 => {
                "M82 西湖放河灯茶百戏 · 廿八莲灯四画舫灯船夜游、三地斗茶盛会与 50/50 尺度里程碑"
            }
            ShowcaseKind::CitadelRaidM83 => {
                "M83 镇岳天堡飞檐破关 · 多层敌楼木栈摧毁、屋脊轻功捷径、镇岳套秘库与铁浮屠地宫首领"
            }
            ShowcaseKind::InteractiveFestivalsM84 => {
                "M84 画舫登船点茶放灯 · 亲乘西湖扬州灯船、燃放皇家祈福莲灯与可玩三阶茶百戏斗茶"
            }
            ShowcaseKind::BiomechPropsFoliageM85 => {
                "M85 宋人仿生步态器物 · 八大宋制骨绑手执器物、单摆提灯、逆光透叶与跨卡 PCG 着色"
            }
            ShowcaseKind::AnatomyAegisHudM86 => {
                "M86 宋民剖析与盾卫溯源 · F12 四页民生面板、AEGIS 联合主动集防穿与视线实证账本"
            }
            ShowcaseKind::InteriorGiShaftsM87 => {
                "M87 光影宋韵五弹间光 · AFTERLIGHT 六瓣室内GI、IGN 丁达尔光柱、2K风化微粒与铜炉火盆"
            }
            ShowcaseKind::TombGiMirrorPuzzleM88 => {
                "M88 地宫秘窟铜镜引光 · AFTERLIGHT 幽冥天窗六瓣GI、IGN光柱、青铜聚光镜解谜与玄甲地宫"
            }
            ShowcaseKind::CompanionSquadM89 => {
                "M89 侠侣门徒同行合击 · 林晚青霜剑、苏书生焦尾琴、展捕头铁锁链 AEGIS 编队与 21 域江湖同游"
            }
            ShowcaseKind::CulinaryMasteryM90 => {
                "M90 神级庖厨四阶烹调 · 备料控火勾芡品鉴、汝窑天青御膳盅、青砖大锅灶与 F12 宋宴冷链实测"
            }
            ShowcaseKind::Wave4FrontiersM91 => {
                "M91 第四波边疆三路实装 · 南岳岳麓书院、剑门蜀道雄关、白帝瞿塘夔门与 24/24 域全境覆盖跃升 89.3%"
            }
            ShowcaseKind::BanquetTournamentM92 => {
                "M92 宋宴食神大会 · 侠侣三杰协同斗味、御宴品评主案、奇香宝匣赐珍与汴京樊楼中秋御宴"
            }
            ShowcaseKind::WorldMapQuestM93 => {
                "M93 舆图大观交互筛查 · 覆盖等级一键筛选、12九州活动标信、动态君印与24域驿马直达"
            }
            ShowcaseKind::Wave5ACitiesM94 => {
                "M94 Wave 5A Corridor Cities · Jingdezhen Kilns, Wuchang Yellow Crane & Lushan White Deer · 93.9% Empire · 景德御窑·黄鹤楼·白鹿洞"
            }
            ShowcaseKind::BountyBoardM95 => {
                "M95 Imperial Bounty & Merchant Guild Commission Board · 4 Contract Archetypes, Live Purse & Guild Rep · AR7 82/82 · 御榜悬赏"
            }
            ShowcaseKind::Wave5BEmpire100M96 => {
                "M96 Wave 5B Final Graduation · 100.0% 23/23 Circuits Full 3D · 31/31 Regions · Bianhe, Cangzhou, Luzhou & Zigong · AR7 86/86 · 万里大宋全境实装"
            }
            ShowcaseKind::DualViewGapEvalM97 => {
                "M97 Dual View-Mode (Default Isometric Play vs ArchViz Dev [F10]) + Report-70 Gap-Aware Progress Ledger · 双视角模式与缺口评估总账"
            }
            ShowcaseKind::WestLakePassage => "临安西湖 · 苏堤过桥",
            ShowcaseKind::WestLakeResident => "苏堤 · 顾画舫",
            ShowcaseKind::QinghePlay
            | ShowcaseKind::QingheReview
            | ShowcaseKind::QingheStudy
            | ShowcaseKind::QingheReturn => "清河 · 张掌柜的荷花酥",
            ShowcaseKind::WorldMapCoverageAtlas => world_map_shot_caption(),
            ShowcaseKind::LongExplorationOdyssey => "一 · 清河长街 · 步入酒楼跨虹桥",
            ShowcaseKind::HorizonOdyssey => "一 · 清河虹桥远眺 · 锁定天际武昌黄鹤楼",
            ShowcaseKind::LivingDayEcosystem => "一 · 卯时晨起 · 安居坊民居甲与清河民生百态",
            ShowcaseKind::SotaCombatVfx => {
                "SOTA 物理剑术与实时特效演武 · Physics Combat & Real-Time VFX"
            }
            ShowcaseKind::LocomotionStress => {
                "第一幕 · 清河长街立姿微息与原地旋步 · Idle & Turn-in-Place"
            }
            ShowcaseKind::BattleStyleStress => {
                "第一幕 · 演武定势与青霜三连 · Grounded Stance & 4-Phase Jian Combo"
            }
        };
        Self {
            kind,
            total_frames,
            shop_hold: PlayerIntent::default(),
            current_caption: initial_caption,
            target_zoom: 1.24,
            target_orbit_rad: 0.0,
            m35_stage: 0,
            m35_stage_frames: 0,
            m35_wp_idx: 0,
            m35_wp_frames: 0,
            m35_key_emitted: [false; 16],
            locale_override: None,
            cinema_override: None,
            anatomy_hud_override: None,
            world_map_extras: None,
            horizon_chase_override: false,
            shot_anchor: ShotAnchor::World,
            pinned_horizon_override: None,
            exact_substeps_override: None,
            max_frame_disp_mm_override: None,
            horizon_odyssey_route: Vec::new(),
            horizon_odyssey_vaults: Vec::new(),
            horizon_odyssey_cursor: 0,
            horizon_odyssey_in_act4: false,
            living_day_stage: 0,
            living_day_route: Vec::new(),
            living_day_cursor: 0,
            living_day_dwell_frames: 0,
            living_day_last_pos: (0, 0),
            living_day_stuck_frames: 0,
            living_day_detour_frames: 0,
            living_day_detour_sign: 1,
            living_day_visited_venues: Vec::new(),
            living_day_kf_next: 0,
            loco_stress_phase: 0,
            loco_stress_indoor_dwell: 0,
            loco_stress_kf_next: 0,
            loco_stress_cam_off: [0.85, 2.22, 2.02],
            loco_stress_look_y: 0.94,
            loco_stress_fov_deg: 46.0,
            battle_stress_kf_next: 0,
            battle_stress_cam_off: [-3.15, 2.38, 2.05],
            battle_stress_look_y: 1.02,
            battle_stress_fov_deg: 46.0,
            pending_burst_relpath: None,
            m51_bots: [
                AutonomousPlayerBot::new(PlaytestPersona::ExplorerParkourist, 5101),
                AutonomousPlayerBot::new(PlaytestPersona::CombatMenpaiFuzzer, 5102),
                AutonomousPlayerBot::new(PlaytestPersona::ArtisanGastronomeBiopic, 5103),
                AutonomousPlayerBot::new(PlaytestPersona::SocialOutlawChaosMonkey, 5104),
                AutonomousPlayerBot::new(PlaytestPersona::LongHorizonSoakBot, 5105),
            ],
            m55_climber: AutonomousPlayerBot::new(PlaytestPersona::MountainPilgrimClimber, 5501),
        }
    }

    pub fn evaluate(&mut self, frame: u32, world: &SimWorld) -> ShowcaseStep {
        self.locale_override = None;
        self.cinema_override = None;
        self.world_map_extras = None;
        self.horizon_chase_override = false;
        self.shot_anchor = ShotAnchor::World;
        self.pinned_horizon_override = None;
        self.exact_substeps_override = None;
        self.max_frame_disp_mm_override = None;
        self.pending_burst_relpath = None;
        let step = match self.kind {
            ShowcaseKind::CombatAndWorld => eval_combat_showcase(frame, world),
            ShowcaseKind::CrowdLodOverview => eval_crowd_showcase(frame),
            ShowcaseKind::WeekLifeChronicle => eval_week_life_showcase(frame, world),
            ShowcaseKind::QinggongAndMenpai => eval_qinggong_showcase(frame, world),
            ShowcaseKind::MenpaiAndCitadel => eval_citadel_menpai_showcase(frame, world),
            ShowcaseKind::RealismGeology => eval_realism_geology_showcase(frame, world),
            ShowcaseKind::PeakFortressUltra => eval_peak_fortress_ultra_showcase(frame, world),
            ShowcaseKind::SuzhouLivingWorld => eval_suzhou_living_world_showcase(frame, world),
            ShowcaseKind::HighFidelityWorld => eval_high_fidelity_world_showcase(frame, world),
            ShowcaseKind::SeamlessDungeonCrawl => {
                eval_seamless_dungeon_crawl_showcase(frame, world)
            }
            ShowcaseKind::ContinuousControllerOdyssey => {
                self.eval_continuous_controller_odyssey(frame, world)
            }
            ShowcaseKind::SongOpenRoadOdyssey => self.eval_song_open_road_odyssey(frame, world),
            ShowcaseKind::WorldEngineM37 => eval_world_engine_m37_showcase(frame, world),
            ShowcaseKind::ContinentCharactersM38 => {
                eval_continent_characters_m38_showcase(frame, world)
            }
            ShowcaseKind::LivingGastronomyM39 => eval_living_gastronomy_m39_showcase(frame, world),
            ShowcaseKind::UnifiedSurveysM40 => eval_unified_surveys_m40_showcase(frame, world),
            ShowcaseKind::CulinaryBiopicM41 => self.eval_culinary_biopic_m41_showcase(frame, world),
            ShowcaseKind::MultiCohortQaM42 => self.eval_multi_cohort_qa_m42_showcase(frame, world),
            ShowcaseKind::MmorpgHudM43 => self.eval_mmorpg_hud_m43_showcase(frame, world),
            ShowcaseKind::AssetRefinementM44 => {
                self.eval_asset_refinement_m44_showcase(frame, world)
            }
            ShowcaseKind::AutonomousLivingM45 => {
                self.eval_autonomous_living_m45_showcase(frame, world)
            }
            ShowcaseKind::GuofengCoutureM47 => self.eval_guofeng_couture_m47_showcase(frame, world),
            ShowcaseKind::OntologyPipelineM48 => {
                self.eval_ontology_pipeline_m48_showcase(frame, world)
            }
            ShowcaseKind::LivingOdysseyM49 => self.eval_living_odyssey_m49_showcase(frame, world),
            ShowcaseKind::AutonomousVisualPatrolM51 => {
                self.eval_autonomous_visual_patrol_m51_showcase(frame, world)
            }
            ShowcaseKind::FullIntegrationM52 => {
                self.eval_full_integration_m52_showcase(frame, world)
            }
            ShowcaseKind::SacredMountainsM55 => {
                self.eval_sacred_mountains_m55_showcase(frame, world)
            }
            ShowcaseKind::MaritimeWeatherBossM58 => {
                self.eval_maritime_weather_boss_m58_showcase(frame, world)
            }
            ShowcaseKind::ShaolinVoyageFestivalM61 => {
                self.eval_shaolin_voyage_festival_m61_showcase(frame, world)
            }
            ShowcaseKind::CinematicUpgradeV2M64 => {
                self.eval_cinematic_v2_m64_showcase(frame, world)
            }
            ShowcaseKind::PropsFurnishingOverhaulM66 => {
                self.eval_props_furnishing_m66_showcase(frame, world)
            }
            ShowcaseKind::CityArchExpansionM68 => {
                self.eval_city_arch_expansion_m68_showcase(frame, world)
            }
            ShowcaseKind::Wave1ContinentExpansionM69 => {
                self.eval_wave1_continent_expansion_m69_showcase(frame, world)
            }
            ShowcaseKind::Wave2ContinentExpansionM70 => {
                self.eval_wave2_continent_expansion_m70_showcase(frame, world)
            }
            ShowcaseKind::Wave3CapstoneM71 => self.eval_wave3_capstone_m71_showcase(frame, world),
            ShowcaseKind::EmpireTransitChiaroscuroM72 => {
                self.eval_empire_transit_chiaroscuro_m72_showcase(frame, world)
            }
            ShowcaseKind::BotaniqEcosystemConvoyM73 => {
                self.eval_botaniq_ecosystem_convoy_m73_showcase(frame, world)
            }
            ShowcaseKind::WindTerrainAmbushM74 => {
                self.eval_wind_terrain_ambush_m74_showcase(frame, world)
            }
            ShowcaseKind::SeamlessHorizonBiomechM75 => {
                self.eval_seamless_horizon_biomech_m75_showcase(frame, world)
            }
            ShowcaseKind::CelestialWildlifeM76 => {
                self.eval_celestial_wildlife_m76_showcase(frame, world)
            }
            ShowcaseKind::WuxiaUltimatesLotusM77 => {
                self.eval_wuxia_ultimates_lotus_m77_showcase(frame, world)
            }
            ShowcaseKind::ReactiveWildlifeSoundscapeM78 => {
                self.eval_reactive_wildlife_soundscape_m78_showcase(frame, world)
            }
            ShowcaseKind::WuxiaWave2M79 => self.eval_wuxia_wave2_m79_showcase(frame, world),
            ShowcaseKind::BossLegendsM80 => self.eval_boss_legends_m80_showcase(frame, world),
            ShowcaseKind::SquadsLairsM81 => self.eval_squads_lairs_m81_showcase(frame, world),
            ShowcaseKind::SongFestivalsM82 => self.eval_song_festivals_m82_showcase(frame, world),
            ShowcaseKind::CitadelRaidM83 => self.eval_citadel_raid_m83_showcase(frame, world),
            ShowcaseKind::InteractiveFestivalsM84 => {
                self.eval_interactive_festivals_m84_showcase(frame, world)
            }
            ShowcaseKind::BiomechPropsFoliageM85 => {
                self.eval_biomech_props_foliage_m85_showcase(frame, world)
            }
            ShowcaseKind::AnatomyAegisHudM86 => {
                self.eval_anatomy_aegis_hud_m86_showcase(frame, world)
            }
            ShowcaseKind::InteriorGiShaftsM87 => {
                self.eval_interior_gi_shafts_m87_showcase(frame, world)
            }
            ShowcaseKind::TombGiMirrorPuzzleM88 => {
                self.eval_tomb_gi_mirror_puzzle_m88_showcase(frame, world)
            }
            ShowcaseKind::CompanionSquadM89 => self.eval_companion_squad_m89_showcase(frame, world),
            ShowcaseKind::CulinaryMasteryM90 => {
                self.eval_culinary_mastery_m90_showcase(frame, world)
            }
            ShowcaseKind::Wave4FrontiersM91 => self.eval_wave4_frontiers_m91_showcase(frame, world),
            ShowcaseKind::BanquetTournamentM92 => {
                self.eval_banquet_tournament_m92_showcase(frame, world)
            }
            ShowcaseKind::WorldMapQuestM93 => self.eval_world_map_quest_m93_showcase(frame, world),
            ShowcaseKind::Wave5ACitiesM94 => self.eval_wave5a_cities_m94_showcase(frame, world),
            ShowcaseKind::BountyBoardM95 => self.eval_bounty_board_m95_showcase(frame, world),
            ShowcaseKind::Wave5BEmpire100M96 => self.eval_wave5b_empire_m96_showcase(frame, world),
            ShowcaseKind::DualViewGapEvalM97 => {
                self.eval_dual_view_gap_eval_m97_showcase(frame, world)
            }
            ShowcaseKind::WestLakePassage => self.west_lake(frame, world),
            ShowcaseKind::WestLakeResident => self.lake_resident(frame, world),
            ShowcaseKind::QinghePlay => self.qinghe_shop(frame, world, false),
            ShowcaseKind::QingheReview => self.qinghe_shop(frame, world, true),
            ShowcaseKind::QingheStudy => self.qinghe_study(frame, world),
            ShowcaseKind::QingheReturn => self.qinghe_return(frame, world),
            ShowcaseKind::WorldMapCoverageAtlas => self.eval_world_map_coverage_shot(frame),
            ShowcaseKind::LongExplorationOdyssey => {
                self.eval_long_exploration_odyssey(frame, world)
            }
            ShowcaseKind::HorizonOdyssey => self.eval_horizon_odyssey(frame, world),
            ShowcaseKind::LivingDayEcosystem => self.eval_living_day_ecosystem(frame, world),
            ShowcaseKind::SotaCombatVfx => self.eval_sota_combat_vfx(frame, world),
            ShowcaseKind::LocomotionStress => self.eval_locomotion_stress(frame, world),
            ShowcaseKind::BattleStyleStress => self.eval_battle_style_stress(frame, world),
        };
        self.current_caption = step.caption;
        self.target_zoom = step.target_zoom;
        self.target_orbit_rad = step.target_orbit_rad;
        step
    }
}

fn steer_to(world: &SimWorld, tx: i32, tz: i32) -> (i16, i16) {
    let dx = tx - world.player.x_mm;
    let dz = tz - world.player.z_mm;
    let dist = ((f64::from(dx) * f64::from(dx) + f64::from(dz) * f64::from(dz)).sqrt()).max(1.0);
    if dist < 280.0 {
        return (0, 0);
    }
    let scale = (dist / 900.0).min(1.0) * 1000.0;
    (
        ((f64::from(dx) / dist) * scale) as i16,
        ((f64::from(dz) / dist) * scale) as i16,
    )
}

fn aim_at(world: &SimWorld, tx: i32, tz: i32) -> (i16, i16) {
    let dx = tx - world.player.x_mm;
    let dz = tz - world.player.z_mm;
    let dist = ((f64::from(dx) * f64::from(dx) + f64::from(dz) * f64::from(dz)).sqrt()).max(1.0);
    (
        ((f64::from(dx) / dist) * 1000.0) as i16,
        ((f64::from(dz) / dist) * 1000.0) as i16,
    )
}

#[allow(clippy::too_many_lines)]
fn eval_combat_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let zoom: f32;
    let mut orbit = 0.0;
    let mut time_of_day = 0.0;
    let mut camera_focus_override = None;
    let mut teleport_mm = None;
    let mut drawer_open = false;
    let mut drawer_tab = None;
    let mut ensure_full_rage = false;
    let caption: &'static str;

    if f < 46 {
        caption = "一 · 清河晴昼 · 虹桥漕影";
        zoom = 1.28 - (f as f32 / 46.0) * 0.28;
        let (mx, mz) = steer_to(w, -1_600, 6_200);
        let (ax, az) = aim_at(w, 2_200, 5_600);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
    } else if f < 86 {
        caption = "二 · 破风刀 · 墨烟飞星";
        zoom = 0.88 - ((f - 46) as f32 / 40.0) * 0.06;
        let (mx, mz) = steer_to(w, -150, 5_850);
        let (ax, az) = aim_at(w, 2_400, 5_400);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.select_page_and_slot = Some((0, 0));
        intent.trigger_held = (50..74).contains(&f);
    } else if f < 146 {
        caption = "三 · 横扫千军 · 碧涡流萤";
        zoom = 0.88;
        let (mx, mz) = steer_to(w, 3_350, 5_850);
        let (ax, az) = aim_at(w, 4_600, 5_400);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.select_slot = Some(1);
        intent.trigger_held = (100..114).contains(&f);
    } else if f < 236 {
        caption = if f < 214 {
            "四 · 烈火拳 · 卷焰焚阵"
        } else {
            "五 · 断招寒霜 · 冰晶霜岚"
        };
        zoom = 0.88;
        let (mx, mz) = steer_to(w, -4_600, 6_100);
        let (ax, az) = aim_at(w, -8_800, 5_200);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        if f < 212 {
            intent.select_page_and_slot = Some((1, 0));
            intent.trigger_held = (186..206).contains(&f);
        } else {
            intent.select_page_and_slot = Some((1, 1));
            intent.trigger_held = (212..217).contains(&f);
        }
    } else if f < 296 {
        caption = "六 · 易装明火 · 竹海碎霜";
        zoom = 0.92;
        if f == 238 {
            intent.cycle_uniform = true;
        }
        let (mx, mz) = steer_to(w, -15_400, -3_200);
        let (ax, az) = aim_at(w, -19_800, -6_200);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.select_page_and_slot = Some((1, 1));
        intent.dash_pressed = f == 240 || f == 256;
        intent.trigger_held = (264..280).contains(&f);
    } else if f < 366 {
        caption = "七 · 无缝剖切 · 听竹暗匣";
        zoom = 0.90;
        let target = if f < 332 {
            (-4_400, 2_200)
        } else {
            (-4_400, -2_800)
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        let (ax, az) = aim_at(w, 2_400, -7_200);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.select_page_and_slot = Some((0, 0));
        intent.dash_pressed = f == 302 || f == 318 || f == 334;
    } else if f < 424 {
        caption = "八 · 堂内破器 · 尘雾四散";
        zoom = 0.84;
        let (mx, mz) = steer_to(w, -5_600, -5_400);
        let (ax, az) = aim_at(w, -7_800, -6_400);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        if f < 390 {
            intent.select_page_and_slot = Some((0, 0));
            intent.trigger_held = (368..380).contains(&f);
        } else {
            intent.select_page_and_slot = Some((0, 1));
            intent.trigger_held = (392..403).contains(&f);
        }
    } else if f < 524 {
        caption = "九 · 绝学 · 八卦万剑归宗";
        zoom = 0.98;
        if f == 462 {
            ensure_full_rage = true;
        }
        let target = if f < 454 {
            (-4_400, -1_000)
        } else {
            (-3_200, 5_400)
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        let (ax, az) = aim_at(w, 2_200, 5_400);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.select_page_and_slot = Some((0, 0));
        intent.dash_pressed = f == 428 || f == 448;
        intent.trigger_ultimate = f == 490;
    } else if f < 580 {
        caption = "十 · 飞鱼官服 · 天雷枝裂";
        zoom = 0.96;
        if f == 526 {
            intent.cycle_uniform = true;
            intent.cycle_meridian = true;
        }
        let (ax, az) = aim_at(w, 5_600, 4_600);
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.select_page_and_slot = Some((1, 2));
        intent.trigger_held = (536..554).contains(&f);
    } else if f < 626 {
        // Raid 1: Northeast Walled Stone Fortress (`伏牛山寨 · 黑风堡`)
        caption = "十一 · 孤堡秘境 · 伏牛黑风堡";
        if f == 580 {
            teleport_mm = Some((64_000, -56_200));
        }
        let (mx, mz) = steer_to(w, 64_000, -59_600);
        let (ax, az) = aim_at(w, 64_000, -63_500);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.select_page_and_slot = Some((1, 0));
        intent.trigger_held = (596..613).contains(&f);
        zoom = 1.44;
        camera_focus_override = Some([64.0, -59.5]);
        time_of_day = 0.22;
    } else if f < 678 {
        // Raid 1b (M11): Walkable Cutaway Fortress Armory & War-Room (`黑风堡 · 军械议事厅`)
        // Cross east breach -> roof & south/east facades peel away -> blast `火药桶` powder keg
        // chain across `军械库 · 火药棚` against GPU-skinned `黑风铁匠 · 爆炎校尉`!
        caption = "十二 · 军械火棚 · 连爆校尉";
        if f == 626 {
            teleport_mm = Some((78_600, -59_500));
        }
        let (mx, mz) = steer_to(w, 82_200, -59_500);
        let (ax, az) = aim_at(w, 86_600, -59_600);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.select_page_and_slot = Some((1, 0));
        intent.trigger_held = (636..647).contains(&f);
        zoom = 1.44;
        orbit = 0.04;
        camera_focus_override = Some([90.4, -59.5]);
        time_of_day = 0.34;
    } else if f < 748 {
        // Raid 2b (M10+M11): Seamless cutaway subterranean tomb wing (`昭陵地宫 · 秘藏偏殿`)
        // Walk west through carved stone archway -> ignite `玄宫火阵` ritual braziers with fire
        // strikes while clashing against GPU-skinned `石甲傀`, framed by 8 terracotta stone warriors.
        caption = "十三 · 玄宫火阵 · 燃灯破甲";
        if f == 678 {
            teleport_mm = Some((-78_600, -59_500));
        }
        if f < 712 {
            let (mx, mz) = steer_to(w, -84_600, -61_000);
            let (ax, az) = aim_at(w, -84_000, -63_600);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = ax;
            intent.aim_z = az;
            intent.select_page_and_slot = Some((1, 0));
            intent.trigger_held = (690..702).contains(&f);
        } else {
            let (mx, mz) = steer_to(w, -86_000, -57_600);
            let (ax, az) = aim_at(w, -88_000, -59_500);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = ax;
            intent.aim_z = az;
            intent.select_page_and_slot = Some((0, 1));
            intent.trigger_held = (714..725).contains(&f);
        }
        zoom = 1.44;
        orbit = 0.04;
        camera_focus_override = Some([-90.6, -59.5]);
        time_of_day = 0.62;
    } else if f < 792 {
        // Interactive `KeyC` Workbench — `战利藏器` (Tab 1): multi-stat inline compare + 3-slot save header
        caption = "十四 · 战利对比 · 多档归鞘";
        if f == 748 {
            intent.fuse_jades = true;
        }
        drawer_open = true;
        drawer_tab = Some(1);
        zoom = 1.44;
        camera_focus_override = Some([-90.6, -59.5]);
        time_of_day = 0.62;
    } else if f < 840 {
        caption = "十五 · 暮晖金影 · 栖霞荷池";
        if f == 792 {
            teleport_mm = Some((19_500, 29_800));
            intent.cycle_uniform = true;
        }
        let t = (f - 792) as f32 / 48.0;
        time_of_day = 0.40 + t * 0.28;
        let (mx, mz) = steer_to(w, 19_500, 32_600);
        intent.move_x = mx;
        intent.move_z = mz;
        zoom = 1.32;
        orbit = 0.08 + t * 0.12;
        camera_focus_override = Some([19.2, 32.8]);
    } else {
        caption = "十六 · 华灯夜市 · 虹桥泛舟";
        if f == 840 {
            teleport_mm = Some((-4_400, 17_800));
        }
        let t = (f - 840) as f32 / 59.0;
        time_of_day = 0.80 + t * 0.14;
        let (mx, mz) = steer_to(w, -4_400, 14_200);
        intent.move_x = mx;
        intent.move_z = mz;
        zoom = 1.18 + t * 0.72;
        orbit = 0.08 + t * 0.20;
        camera_focus_override = Some([-1.5 + t * 3.5, 13.5 - t * 2.5]);
    }

    const KEY_FRAMES: [u32; 16] = [
        10,  // key_00: Daylight establishing with minimalist Song-ink HUD & blossoms
        77,  // key_01: 破风刀 cleave + stretched slash sparks & ink smoke puffs
        117, // key_02: 横扫千军 emerald vortex + orbiting sparks, petals & ink smoke
        209, // key_03: 烈火拳 organic curl-warped roaring flame plumes + Bagua fire seal + ember storm
        220, // key_04: Delay-cancel 寒霜掌 fractured glacier crystal crests + creeping mist over caldera
        283, // key_05: 明火法袍 uniform + bamboo sea frost fracture
        358, // key_06: Cutaway 酒楼大堂 + glowing cobalt 听竹暗匣 chest
        406, // key_07: Indoor emerald-jade whirlwind + exploding dust smoke plumes
        503, // key_08: 绝学 · 万剑归宗 dual 512×512 Bagua runes + 18 sculpted diamond jian blades + sky streaks
        557, // key_09: 飞鱼官服 + 雷神印 Bagua thunder rune + branched dielectric forks
        595, // key_10: Raid 1 — 伏牛山寨 · 黑风堡 GPU-skinned boss `镇山虎` cone + vault seal + `火药桶` + east armory roof
        654, // key_11: Raid 1b (M11) — Cutaway `黑风堡 · 军械议事厅` chain-detonating powder keg inferno vs `爆炎校尉` + 6★ spire
        724, // key_12: Raid 2b (M11) — Cutaway `昭陵地宫 · 秘藏偏殿` `玄宫火阵` lit ritual brazier seals + `石甲傀` + HUD status chip
        772, // key_13: KeyC Workbench — `战利藏器` multi-stat inline compare + `档一/F5/F9` multi-slot save header
        814, // key_14: Golden sunset 栖霞园林 lotus pond & octagonal gazebo
        874, // key_15: Lantern-lit Song dusk panorama over arched Hongqiao bridge & cruising barge
    ];
    let keyframe_name = KEY_FRAMES
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("key_{idx:02}.png"));

    ShowcaseStep {
        intent,
        caption,
        target_zoom: zoom,
        target_orbit_rad: orbit,
        time_of_day,
        day_number: 1,
        camera_focus_override,
        teleport_mm,
        teleport_floor: None,
        drawer_open,
        drawer_tab,
        ensure_full_rage,
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
    }
}

fn eval_crowd_showcase(f: u32) -> ShowcaseStep {
    let t = (f as f32 / 149.0).clamp(0.0, 1.0);
    let zoom = 1.05 + t * 3.25;
    let orbit = t * 0.55;
    let caption = "人群远景 · 千六同屏 · 十万宋民";
    const KEYS: [u32; 4] = [10, 55, 105, 145];
    let keyframe_name = KEYS
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("crowd_{idx:02}.png"));
    ShowcaseStep {
        intent: PlayerIntent::default(),
        caption,
        target_zoom: zoom,
        target_orbit_rad: orbit,
        time_of_day: 0.0,
        day_number: 1,
        camera_focus_override: None,
        teleport_mm: None,
        teleport_floor: None,
        drawer_open: false,
        drawer_tab: None,
        ensure_full_rage: false,
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
    }
}

/// M12 7-Day Northern Song Character Life, Travel, Roaming & Micro-Zoned Architecture Chronicle
/// (`720` frames = `24.0 s @ 30 fps`, 12 keyframes `life_00.png`..`life_11.png`).
#[allow(clippy::too_many_lines)]
fn eval_week_life_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let zoom: f32;
    let mut orbit = 0.0;
    let time_of_day: f32;
    let day_number: u16;
    let mut camera_focus_override = None;
    let mut teleport_mm = None;
    let mut teleport_floor = None;
    let mut drawer_open = false;
    let mut drawer_tab = None;
    let ensure_full_rage = false;
    let caption: &'static str;

    if f < 55 {
        // Day 1 Dawn: Market street stroll past Hongqiao canal, barges with wakes & Song stalls
        caption = "第一日 · 清河早市 · 虹桥晨烟";
        day_number = 1;
        time_of_day = 0.04 + (f as f32 / 55.0) * 0.04;
        zoom = 1.24 - (f as f32 / 55.0) * 0.22;
        let (mx, mz) = steer_to(w, -4_400, 2_200);
        let (ax, az) = aim_at(w, -4_400, -2_000);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
    } else if f < 118 {
        // Day 1 Morning: Climb real timber stairs inside 2-storey `清河酒楼` (1F -> 2F `临江雅阁`)
        // & inspect Clue 0 (`泛黄漕运账簿` -> `清河漕运奇案 1/3`)!
        caption = "第一日 · 酒楼登阁 · 勘察账簿";
        day_number = 1;
        time_of_day = 0.09;
        zoom = 0.94;
        if f == 55 {
            teleport_mm = Some((-6_000, -11_150));
            teleport_floor = Some(0);
        } else if f == 86 {
            teleport_mm = Some((-6_400, -8_600));
            teleport_floor = Some(1);
        }
        let target = if f < 86 {
            (-1_800, -11_150) // climb timber stairs (+X) onto 2F
        } else {
            (-7_000, -8_800) // walk cleanly to Clue 0 lectern
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        let (ax, az) = aim_at(w, -7_200, -8_800);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.interact_pressed = f == 95; // Inspect Clue 0 (`清河漕运奇案 1/3`)!
        camera_focus_override = Some([-4.0, -6.4]);
    } else if f < 160 {
        // Day 1 Dusk Lodging: Walk into `二楼 · 客栈卧房` beside carved canopy `InnBed`s -> lodge overnight (`安枕养神`)!
        caption = "第一日 · 二楼客舍 · 安枕养神";
        day_number = 1;
        time_of_day = 0.12;
        zoom = 0.92;
        if f == 124 {
            teleport_mm = Some((1_200, -7_600));
            teleport_floor = Some(1);
        }
        let (mx, mz) = steer_to(w, 1_400, -8_400);
        let (ax, az) = aim_at(w, 1_400, -9_800);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.interact_pressed = f == 155; // Lodge overnight at 2F InnBed -> +1 night, rest buff!
        camera_focus_override = Some([1.2, -7.2]);
    } else if f < 248 {
        // Day 2 Morning (Region 2): Post-station travel to `西山药谷` -> forage `野山参`/`紫云灵芝`
        // & inspect ancient temple Clue 3 (`幽篁断碑残铭` -> `昭陵秘钥考据 1/3`)!
        caption = "第二日 · 西山药谷 · 采药寻铭";
        day_number = 2;
        time_of_day = 0.14;
        zoom = 1.16;
        orbit = -0.10;
        if f == 160 {
            intent.travel_region = Some(1); // WorldRegionId::HerbValley (`西山采药驿`)
        } else if f == 220 {
            teleport_mm = Some((-29_400, -14_200));
            teleport_floor = Some(0);
        }
        let target = if f < 200 {
            (-29_200, -8_600) // Forage `野山参`
        } else if f < 220 {
            (-27_800, -8_800) // Forage `紫云灵芝`
        } else {
            (-29_500, -15_500) // Inspect Clue 3 (`幽篁断碑残铭`) beside shrine brazier
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        let (ax, az) = aim_at(w, target.0, target.1 - 600);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.interact_pressed = f == 194 || f == 213 || f == 238;
        camera_focus_override = if f < 220 {
            Some([-28.6, -8.4])
        } else {
            Some([-29.5, -16.8])
        };
    } else if f < 320 {
        // Day 2 Afternoon: *Never Too Small* 3-zone cutaway `回春堂药坊` — regional arbitrage herb sale + brew `灵芝回春散`!
        caption = "第二日 · 回春药坊 · 售药炼丹";
        day_number = 2;
        time_of_day = 0.18;
        zoom = 0.88;
        orbit = -0.44;
        if f == 248 {
            teleport_mm = Some((28_500, -1_400));
            teleport_floor = Some(0);
        }
        let (mx, mz) = steer_to(w, 27_200, -5_600);
        let (ax, az) = aim_at(w, 27_500, -9_500);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        if f == 290 {
            intent.sell_material = Some(2); // Sell freshly gathered PurpleReishi at Qinghe premium!
        }
        if f == 298 {
            intent.cook_recipe = Some(2); // Brew `灵芝回春散` -> +meal buff & golden steam!
        }
        camera_focus_override = Some([28.5, -6.8]);
    } else if f < 460 {
        // Day 3 Noon (Region 3): Post-station ferry to `南岸渔港 · 碧波苇荡` -> gather `汴河青鲤` on pier,
        // inspect wharf Clue 1 (`沉船焦木货单` -> `清河漕运奇案 2/3`), & cook `清蒸汴河鲤`!
        caption = "第三日 · 碧波渔港 · 捕鲤勘证";
        day_number = 3;
        let t = (f - 320) as f32 / 140.0;
        time_of_day = 0.24 + t * 0.10;
        zoom = 1.22;
        orbit = 0.02 + t * 0.06;
        if f == 320 {
            intent.travel_region = Some(2); // WorldRegionId::SouthFishery (`碧波渔港渡口`)
        } else if f == 356 {
            teleport_mm = Some((50_400, 18_800));
            teleport_floor = Some(0);
        }
        let target = if f < 382 {
            (50_200, 18_400) // Gather `汴河青鲤` on timber jetty
        } else {
            (52_000, 21_200) // Inspect Clue 1 (`沉船焦木货单`) on flagstone quay
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        let (ax, az) = aim_at(w, target.0, target.1 - 500);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.interact_pressed = f == 370 || f == 428; // Gather carp -> inspect wharf clue!
        if f == 444 {
            intent.cook_recipe = Some(0); // Cook `清蒸汴河鲤`!
        }
        camera_focus_override = Some([54.8, 21.6]);
    } else if f < 515 {
        // Day 4 Morning: *Never Too Small* 3-zone cutaway `六扇门巡亭` (switch uniform to `明火法袍`)
        caption = "第四日 · 六扇巡亭 · 审讯暗库";
        day_number = 4;
        time_of_day = 0.28;
        zoom = 0.86;
        orbit = -0.22;
        if f == 460 {
            teleport_mm = Some((15_000, -1_400));
            teleport_floor = Some(0);
            intent.cycle_uniform = true; // 行者布衣 -> 明火法袍
        }
        let target = if f < 484 {
            (13_300, -4_800)
        } else {
            (13_200, -7_500)
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        let (ax, az) = aim_at(w, 12_900, -9_500);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        camera_focus_override = Some([15.0, -6.5]);
    } else if f < 590 {
        // Day 4 Afternoon: 2-zone cutaway `玄铁打铁铺` (chimney smoke!) — Ore-Enhanced `4★–6★` Forging & `X 熔炼`
        caption = "第四日 · 玄铁打铁铺 · 精矿锻兵";
        day_number = 4;
        time_of_day = 0.34;
        zoom = 0.86;
        if f == 515 {
            teleport_mm = Some((38_100, -1_200));
            teleport_floor = Some(0);
        }
        let target = if f < 550 {
            (37_600, -6_000)
        } else {
            (40_100, -6_000)
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        let (ax, az) = aim_at(w, 36_400, -8_800);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        if f == 554 {
            intent.ore_forge_slot = Some(0); // M15 Ore-Enhanced 4★–6★ Master Forging!
        }
        if f == 566 {
            intent.salvage_stash_idx = Some(0); // Smelt spare stash gear!
        }
        camera_focus_override = Some([38.1, -6.6]);
    } else if f < 710 {
        // Day 5 Sunset: 3-Storey *Heyuan* Scholar Compound `栖霞书院 · 藏经合院` (1F -> 2F -> 3F `栖霞观星台`)
        // Inspect Clue 2 (`旧志河道暗图`) -> `【悬案告破 · 清河漕运奇案】` (3/3 + 1200文 + 传世玉玺)!
        caption = "第五日 · 栖霞合院 · 登阁破案";
        day_number = 5;
        let t = (f - 590) as f32 / 120.0;
        time_of_day = 0.42 + t * 0.14;
        zoom = 1.22;
        orbit = 0.04 + t * 0.08;
        if f == 590 {
            teleport_mm = Some((22_200, 56_100));
            teleport_floor = Some(0);
            intent.cycle_uniform = true; // 明火法袍 -> 飞鱼官服
        } else if f == 622 {
            teleport_mm = Some((17_200, 56_300));
            teleport_floor = Some(1);
        } else if f == 656 {
            teleport_mm = Some((14_200, 58_600));
            teleport_floor = Some(2);
        }
        let target = if f < 622 {
            (26_200, 56_100) // climb Stair 1 (1F -> 2F)
        } else if f < 656 {
            (13_000, 56_300) // climb Stair 2 (2F -> 3F)
        } else if f < 686 {
            (15_800, 59_800) // inspect Clue 2 (`旧志河道暗图`) -> solves Case 0 (3/3)!
        } else {
            (18_400, 59_800) // overlook sunset lotus garden from 3F tea terrace
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        let (ax, az) = aim_at(w, 19_500, 52_000);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.interact_pressed = f == 678; // 【悬案告破 · 清河漕运奇案】!
        camera_focus_override = Some([19.5, 58.6]);
    } else if f < 792 {
        // Day 6 Dusk (Region 4 Megaproject): `黑风暗窟 · 连环迷宫` — zigzag powder-keg trap blast,
        // then pull BOTH mechanical bronze levers (`北廊青龙掣` + `南轩白虎掣`) to retract iron portcullis!
        caption = "第六日 · 五折迷宫 · 破掣开闸";
        day_number = 6;
        time_of_day = 0.56;
        zoom = 1.54;
        orbit = 0.04;
        if f == 710 {
            teleport_mm = Some((-44_600, -31_000));
            teleport_floor = Some(0);
            intent.cycle_uniform = true; // 飞鱼官服 -> 栖霞青衫
        } else if f == 768 {
            teleport_mm = Some((-59_200, -35_800));
        } else if f == 780 {
            teleport_mm = Some((-58_400, -22_000));
        }
        let target = if f < 728 {
            (-47_200, -35_200)
        } else if f < 768 {
            (-51_200, -35_500)
        } else if f < 780 {
            (-59_400, -35_800)
        } else {
            (-58_500, -22_000)
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        let (ax, az) = aim_at(w, -52_400, -37_400);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.select_page_and_slot = Some((1, 0));
        intent.trigger_held = (740..754).contains(&f);
        intent.interact_pressed = f == 774 || f == 786; // Pull both levers (`机关 2/2`) -> unlock iron portcullis!
        camera_focus_override = Some([-56.0, -30.0]);
    } else if f < 860 {
        // Day 6 Vault Duel: Cross unlocked iron portcullis into `绝壁密室 · 暗窟金库` vs `黑风密探·鬼影校尉`
        caption = "第六日 · 暗窟金库 · 雷破鬼影";
        day_number = 6;
        time_of_day = 0.62;
        zoom = 1.54;
        orbit = 0.04;
        if f == 792 {
            teleport_mm = Some((-62_200, -30_000));
        }
        let (mx, mz) = steer_to(w, -63_400, -30_000);
        let (ax, az) = aim_at(w, -65_000, -30_000);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        if f < 808 {
            intent.select_page_and_slot = Some((0, 1));
            intent.trigger_held = (796..806).contains(&f);
        } else {
            intent.select_page_and_slot = Some((1, 2)); // 雷神印 sky lightning strike!
            intent.trigger_held = (810..822).contains(&f);
        }
        camera_focus_override = Some([-56.0, -30.0]);
    } else if f < 910 {
        // Day 6 Triumph: Claim 9th `6★ 传世` chest `绝壁密藏金匣` inside unlocked inner vault!
        caption = "第六日 · 密室夺珍 · 绝壁金匣";
        day_number = 6;
        time_of_day = 0.66;
        zoom = 1.24;
        orbit = 0.04;
        let (mx, mz) = steer_to(w, -65_000, -30_000);
        let (ax, az) = aim_at(w, -66_200, -30_000);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = ax;
        intent.aim_z = az;
        intent.interact_pressed = f == 890;
        camera_focus_override = Some([-60.5, -30.0]);
    } else if f < 1005 {
        // Day 7 Evening: Return to lantern-lit Hongqiao -> open 5-Tab `KeyC` Workbench (`行旅市井`)
        // displaying the unbroken 7-day ledger: solved case 3/3, trade profit, cooked dishes & lodging!
        caption = "第七日 · 行旅市井 · 满载归鞘";
        day_number = 7;
        time_of_day = 0.84;
        zoom = 1.20;
        if f == 910 {
            teleport_mm = Some((-4_400, 21_400));
            teleport_floor = Some(0);
        }
        let (mx, mz) = steer_to(w, -4_400, 20_600);
        intent.move_x = mx;
        intent.move_z = mz;
        drawer_open = f >= 934;
        drawer_tab = Some(4); // 5th tab: `行旅市井`
        camera_focus_override = Some([-2.0, 14.5]);
    } else {
        // Day 7 Night Finale: Sweeping lantern-lit Song night-market panorama over Hongqiao canal
        caption = "第七日 · 华灯夜市 · 烟火清河";
        day_number = 7;
        let t = (f - 1005) as f32 / 74.0;
        time_of_day = 0.86 + t * 0.11;
        let (mx, mz) = steer_to(w, -4_400, 21_200);
        intent.move_x = mx;
        intent.move_z = mz;
        zoom = 1.18 + t * 0.72;
        orbit = 0.08 + t * 0.22;
        camera_focus_override = Some([-1.5 + t * 3.8, 13.5 - t * 2.6]);
    }

    const LIFE_KEYS: [u32; 16] = [
        20,   // life_00: Day 1 — Dawning Qinghe market & Hongqiao canal barges
        97,   // life_01: Day 1 — 2F `清河酒楼 · 临江雅阁` inspecting Clue 0 (`清河漕运奇案 1/3`)
        152,  // life_02: Day 1 — 2F `客栈卧房` beside canopy `InnBed` (`安枕养神` prompt)
        197,  // life_03: Day 2 — Region 2 `西山药谷` foraging `野山参` herb terrace
        240,  // life_04: Day 2 — `西山药谷 · 幽篁古刹` inspecting Clue 3 (`昭陵秘钥考据 1/3`)
        304, // life_05: Day 2 — 3-zone cutaway `回春堂药坊` regional herb sale + brewing `灵芝回春散`
        373, // life_06: Day 3 — Region 3 `南岸渔港 · 碧波苇荡` gathering `汴河青鲤` + barge wakes
        432, // life_07: Day 3 — `南岸渔港` wharf Clue 1 (`清河漕运奇案 2/3`) + cooking `清蒸汴河鲤`
        496, // life_08: Day 4 — 3-zone cutaway `六扇门巡亭` duty hall & weapons archive
        572, // life_09: Day 4 — 2-zone cutaway `玄铁打铁铺` chimney smoke + Ore-Enhanced 4★–6★ forge
        681, // life_10: Day 5 — 3-storey `栖霞书院 · 观星台` Clue 2 -> `【悬案告破 · 清河漕运奇案】`!
        758, // life_11: Day 6 — `黑风暗窟 · 连环迷宫` locked iron portcullis + crimson levers + keg blast
        825, // life_12: Day 6 — Unlocked portcullis (`闸门已启` jade orbs) vault lightning duel vs `鬼影校尉`
        894, // life_13: Day 6 — Claiming 9th `6★ 传世` chest `绝壁密藏金匣` golden burst
        972, // life_14: Day 7 — 5-Tab `KeyC` Workbench (`行旅市井`) full unbroken 7-day ledger
        1056, // life_15: Day 7 — Lantern-lit Hongqiao night-market & illuminated Song dusk panorama
    ];
    let keyframe_name = LIFE_KEYS
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("life_{idx:02}.png"));

    ShowcaseStep {
        intent,
        caption,
        target_zoom: zoom,
        target_orbit_rad: orbit,
        time_of_day,
        day_number,
        camera_focus_override,
        teleport_mm,
        teleport_floor,
        drawer_open,
        drawer_tab,
        ensure_full_rage,
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
    }
}

/// M20 24-second (720-frame @ 30 fps) showcase:
/// 1. `轻功 · 踏雪无痕` rooftop leaping & ridge sprinting over `清河酒楼`
/// 2. Mid-air `轻功破窗` shattering glowing 2F carved lattice windows into interior cutaways
/// 3. Region 5 `武当山 · 紫霄仙观` multi-tier mountain sect ascent with `栖霞青衫 · 梯云纵`, waterfalls & `10.8 m` summit
/// 4. Region 6 `汴京御街 · 樊楼坊市` imperial metropolis sky-bridge parkour & 3F high-rise window breach
/// 5. Iconic `丐帮绝学 · 天下无狗` 3D ground-roaring Spirit Dragons AoE in sunset Bianjing & lantern-lit dusk Qinghe!
#[allow(clippy::too_many_lines)]
fn eval_qinggong_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let caption: &'static str;
    let zoom: f32;
    let orbit: f32;
    let time_of_day: f32;
    let mut day_number = 1u16;
    let mut camera_focus_override = None;
    let mut teleport_mm = None;
    let mut teleport_floor = None;
    let ensure_full_rage = false;

    if f < 108 {
        // Beat 1: `清河镇 · 踏雪无痕` multi-jump onto `清河酒楼` sweeping barrel-tile rooftop & ridge sprint!
        // Approach west eaves (`x = -11.4 m`, clear of 2F breach window at `x = -4.4 m`), rise above `6.6 m`, then sprint east along ridge!
        caption = "一 · 轻功踏雪 · 飞檐走壁";
        time_of_day = 0.06;
        zoom = 1.24;
        orbit = -0.08 + (f as f32 / 108.0) * 0.14;
        if f == 0 {
            teleport_mm = Some((-11_400, 2_800));
            teleport_floor = Some(0);
        }
        let target = if f < 46 {
            (-11_400, -5_600)
        } else {
            (2_400, -5_600)
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = mx;
        intent.aim_z = mz;
        intent.jump_pressed = matches!(f, 4 | 14 | 25);
    } else if f < 198 {
        // Beat 2: Mid-air `轻功破窗` smashing straight through `清河酒楼` 2F glowing carved lattice window (`id=0`, `-4.4, 0.5, y=3.5 m`)!
        caption = "二 · 轻功破窗 · 飞入二楼雅阁";
        time_of_day = 0.12;
        zoom = 1.06;
        orbit = 0.06;
        if f == 108 {
            teleport_mm = Some((-4_400, 3_300));
            teleport_floor = Some(0);
        }
        let target = if f < 156 {
            (-4_400, -3_200)
        } else {
            (-7_600, -5_200)
        };
        let (mx, mz) = steer_to(w, target.0, target.1);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 0;
        intent.aim_z = -1000;
        intent.jump_pressed = f == 116;
    } else if f < 390 {
        // Beat 3: Region 5 `武当山 · 紫霄仙观` mountain sect climb (`栖霞青衫 · 梯云纵` 3-step cloud ladder!)
        day_number = 2;
        time_of_day = 0.10;
        if f == 198 {
            intent.cycle_uniform = true; // 0 -> 1 (`明火法袍`)
            intent.travel_region = Some(4); // Region 5: `武当山`
        } else if f == 200 {
            intent.cycle_uniform = true; // 1 -> 2 (`栖霞青衫` -> `梯云纵` 3-step cloud ladder!)
        }
        if f < 268 {
            caption = "三 · 武当山门 · 梯云纵凌崖飞瀑";
            zoom = 1.38;
            orbit = -0.10;
            if f == 202 {
                teleport_mm = Some((-104_000, 121_000));
                teleport_floor = Some(0);
            }
            let (mx, mz) = steer_to(w, -106_000, 102_000);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = mx;
            intent.aim_z = mz;
            intent.jump_pressed = matches!(f, 218 | 228 | 238);
            camera_focus_override = Some([-105.5, 104.0]);
        } else if f < 332 {
            caption = "四 · 武当紫霄 · 太极演武云台";
            zoom = 1.32;
            orbit = 0.04;
            if f == 268 {
                teleport_mm = Some((-114_000, 96_000));
                teleport_floor = Some(0);
            }
            let (mx, mz) = steer_to(w, -115_000, 82_000);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = mx;
            intent.aim_z = mz;
            intent.jump_pressed = matches!(f, 276 | 286);
        } else {
            caption = "五 · 武当金顶 · 紫霄真武大殿";
            zoom = 1.24;
            orbit = 0.10;
            if f == 332 {
                teleport_mm = Some((-116_000, 74_000));
                teleport_floor = Some(0);
            }
            let (mx, mz) = steer_to(w, -116_000, 62_200);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = mx;
            intent.aim_z = mz;
        }
    } else if f < 570 {
        // Beat 4: Region 6 `汴京御街 · 樊楼坊市` Imperial Metropolis (`飞鱼官服 · 飞鱼掠影` + 3F high-rise breach!)
        day_number = 3;
        time_of_day = 0.24;
        if f == 390 {
            intent.travel_region = Some(5); // Region 6: `汴京御街`
            intent.cycle_uniform = true; // 2 -> 3 (`飞鱼官服` -> `飞鱼掠影` +44% rooftop sprint!)
        }
        if f < 458 {
            caption = "六 · 汴京御街 · 飞桥天街大都";
            zoom = 1.44;
            orbit = -0.10;
            if f == 394 {
                teleport_mm = Some((111_000, 114_000));
                teleport_floor = Some(0);
            }
            let (mx, mz) = steer_to(w, 111_000, 93_500);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = mx;
            intent.aim_z = mz;
            intent.jump_pressed = matches!(f, 418 | 428);
        } else if f < 504 {
            caption = "七 · 飞鱼掠影 · 汴京高楼跃檐";
            zoom = 1.38;
            orbit = 0.08;
            if f == 458 {
                teleport_mm = Some((115_500, 93_500));
                teleport_floor = Some(0);
            }
            let (mx, mz) = steer_to(w, 126_000, 81_000);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = mx;
            intent.aim_z = mz;
            intent.jump_pressed = matches!(f, 464 | 474);
        } else {
            // High-rise 3F Window Breach straight into `汴京 · 樊楼 · 三层 · 摘星御宴台` (East window `id=3` @ `100_800, 81_000, y=6_950`)!
            caption = "八 · 樊楼三层 · 凌空破窗入阁";
            zoom = 1.12;
            orbit = 0.06;
            if f == 504 {
                teleport_mm = Some((103_400, 91_800));
                teleport_floor = Some(0);
            }
            let target = if f < 524 {
                (102_800, 81_000)
            } else {
                (94_500, 81_000)
            };
            let (mx, mz) = steer_to(w, target.0, target.1);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = -1000;
            intent.aim_z = 0;
            intent.jump_pressed = matches!(f, 524 | 532);
        }
    } else if f < 648 {
        // Beat 5a: ASTONISHING `丐帮绝学 · 天下无狗` in Golden-Sunset `汴京御街` Imperial Plaza!!
        caption = "九 · 丐帮绝学 · 天下无狗 · 苍龙破地";
        day_number = 3;
        time_of_day = 0.44;
        zoom = 1.32;
        orbit = -0.10 + ((f - 570) as f32 / 78.0) * 0.24;
        if f == 570 {
            teleport_mm = Some((111_000, 99_500));
            teleport_floor = Some(0);
        }
        intent.aim_x = 0;
        intent.aim_z = -1000;
        if f == 576 {
            intent.cast_menpai_skill = Some(0); // Unleash `丐帮 · 天下无狗`!
        }
        camera_focus_override = Some([111.0, 99.5]);
    } else {
        // Beat 5b: Dramatic Song Lantern-Dusk `丐帮 · 天下无狗` Finale at `清河 · 虹桥长街`!!
        caption = "十 · 华灯暮色 · 苍龙啸地 · 天下无狗";
        day_number = 3;
        time_of_day = 0.88;
        zoom = 1.28;
        orbit = 0.06 + ((f - 648) as f32 / 72.0) * 0.20;
        if f == 648 {
            teleport_mm = Some((-4_400, 7_600));
            teleport_floor = Some(0);
        }
        let (mx, mz) = steer_to(w, -4_400, 7_200);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 0;
        intent.aim_z = -1000;
        if f == 670 {
            intent.cast_menpai_skill = Some(0); // Cooldown ready (188 ticks > 150) -> Second Dragon AoE in lantern dusk!
        }
        camera_focus_override = Some([-4.4, 7.2]);
    }

    const QG_KEYS: [u32; 12] = [
        28,  // qg_00: Mid-air `轻功 · 踏雪无痕` cloud-leap soaring above `清河酒楼` eaves
        78,  // qg_01: Sprinting across `清河酒楼` barrel-tile rooftop ridge (`飞檐屋脊`)
        127, // qg_02: Instant of `轻功破窗` shattering 2F glowing lattice window with flying splinters
        172, // qg_03: Cutaway inside `清河酒楼 · 二楼 · 临江雅阁` after breaching window
        244, // qg_04: `武当山` cliff climb with `栖霞青衫 · 梯云纵`, stone stairways & gleaming waterfall
        310, // qg_05: `武当 · 紫霄演武台` (`7.4 m` Taiji cliff terrace + Taoist sword disciples)
        374, // qg_06: `金顶 · 紫霄大殿` (`10.8 m` mountain sect summit sanctuary interior!)
        432, // qg_07: `汴京御街` grand imperial avenue & `御街飞桥檐廊` sky-bridge leap
        482, // qg_08: `飞鱼掠影` high-altitude parkour atop `金明绸缎阁` metropolitan skyline roof
        554, // qg_09: High-rise 3F window breach inside `汴京 · 樊楼 · 三层 · 摘星御宴台` cutaway!
        594, // qg_10: Sunset `丐帮 · 天下无狗` in `汴京御街` — 5 colossal 3D dragons roaring through ground!
        688, // qg_11: Lantern-dusk `丐帮 · 天下无狗` finale at `清河虹桥` — blazing emerald-gold 3D dragons!
    ];
    let keyframe_name = QG_KEYS
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("qg_{idx:02}.png"));

    ShowcaseStep {
        intent,
        caption,
        target_zoom: zoom,
        target_orbit_rad: orbit,
        time_of_day,
        day_number,
        camera_focus_override,
        teleport_mm,
        teleport_floor,
        drawer_open: false,
        drawer_tab: None,
        ensure_full_rage,
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
    }
}

/// M21–M23 dedicated 30-second (`900` frames @ 30 fps, `4×4` 16 keyframes `mc_00..mc_15`)
/// showcase highlighting:
/// - **Stormveil-Inspired Vertical Interconnected Northern Song Citadel (`听风悬城 · 绝壁雄关`)**:
///   sealed barbican main gate -> Route B west cliff flank (`2.4 m`) -> crenellated `4.6 m` curtain-wall
///   battlements -> overhead `瓮城飞桥箭道` sky-rampart overlooking barbican kill-box -> pulling one-way
///   shortcut winch lever (`瓮城绞盘掣`) -> `轻功破窗` into elevated 3-storey cutaway inner keep (`听风主堡`) ->
///   `8.4 m` Citadel Summit Boss Arena (`听风绝顶 · 啸天校场`) vs `镇关铁帅 · 独孤啸天`!
/// - **All 6 Classic Retro Wuxia MMORPG + Action-Shooter Menpai Skills**:
///   `丐帮 · 飞龙在天` (twin orbiting 3D dragon sentries), `大理天龙 · 六脉神剑` (continuous move-and-fire
///   meridian wave shooter), `中冲剑` (16 m piercing Qi bazooka cannon), `少商剑` (sleek low-profile control
///   pulse), `武当星宿 · 北斗神兽天象阵` (Big Dipper astrology chart + 3D translucent mythic guardian + sky
///   swords), & `丐帮 · 天下无狗` twilight summit finale!
#[allow(clippy::too_many_lines)]
fn eval_citadel_menpai_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let zoom: f32;
    let orbit: f32;
    let time_of_day: f32;
    let day_number: u16;
    let mut camera_focus_override = None;
    let mut teleport_mm = None;
    let mut teleport_floor = None;
    let caption: &'static str;

    if f < 110 {
        // Act 1: Stormveil Arrival at `听风关驿` -> Sealed Gatehouse -> Route B West Cliff Flank
        day_number = 1;
        time_of_day = 0.14;
        if f == 0 {
            intent.travel_region = Some(6); // Region 7: `听风悬城`
            intent.cycle_uniform = true; // Switch to `栖霞青衫` (`梯云纵` 3 mid-air leaps)
        }
        if f < 56 {
            caption = "一 · 听风悬城 · 瓮城玄铁正门";
            zoom = 1.48 - (f as f32 / 56.0) * 0.18;
            orbit = -0.10 + (f as f32 / 56.0) * 0.14;
            let (mx, mz) = steer_to(w, -124_000, -83_600);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = 0;
            intent.aim_z = -1000;
            camera_focus_override = Some([-124.0, -90.0]);
        } else {
            caption = "二 · 绕道西崖 · 绝壁暗道潜行";
            zoom = 1.24;
            orbit = 0.08;
            if f == 56 {
                teleport_mm = Some((-146_000, -73_600));
                teleport_floor = Some(0);
            }
            let (mx, mz) = steer_to(w, -146_000, -85_000);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = mx;
            intent.aim_z = mz;
        }
    } else if f < 244 {
        // Act 2: `4.6 m` Crenellated Curtain-Wall Battlements -> Overhead Sky-Rampart Bridge -> One-Way Shortcut Winch!
        day_number = 1;
        time_of_day = 0.19;
        if f < 166 {
            caption = "三 · 西城马道 · 悬崖雉堞巡城";
            zoom = 1.22;
            orbit = 0.04;
            let (mx, mz) = steer_to(w, -146_000, -96_000);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = mx;
            intent.aim_z = mz;
        } else if f < 204 {
            caption = "四 · 瓮城飞桥 · 俯瞰铁关火药阵";
            zoom = 1.36;
            orbit = -0.06;
            if f == 166 {
                teleport_mm = Some((-137_000, -88_700));
                teleport_floor = Some(0);
            }
            let (mx, mz) = steer_to(w, -124_200, -88_700);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = 1000;
            intent.aim_z = 0;
            camera_focus_override = Some([-125.0, -90.0]);
        } else {
            caption = "五 · 雄关捷径 · 扳动瓮城绞盘掣";
            zoom = 1.34;
            orbit = 0.06;
            let (mx, mz) = steer_to(w, -124_000, -88_700);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = 0;
            intent.aim_z = 1000;
            intent.interact_pressed = f == 206 || f == 210;
            camera_focus_override = Some([-124.0, -87.8]);
        }
    } else if f < 362 {
        // Act 3: `丐帮绝学 · 飞龙在天` Twin Orbiting 3D Dragon Illusion Sentries across Sky-Rampart & East Battlement!
        day_number = 1;
        time_of_day = 0.25;
        if f < 304 {
            caption = "六 · 丐帮绝学 · 飞龙在天 · 双龙护体";
            zoom = 1.18;
            orbit = -0.08 + ((f - 244) as f32 / 60.0) * 0.22;
            if f == 244 {
                intent.cast_menpai_skill = Some(1); // `飞龙在天` (360 ticks = 180 frames -> fades cleanly by f=424!)
            }
            let (mx, mz) = steer_to(w, -104_000, -88_700);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = 1000;
            intent.aim_z = 0;
        } else {
            caption = "七 · 东城箭楼 · 双龙盘旋噬敌";
            zoom = 1.16;
            orbit = 0.12;
            if f == 304 {
                teleport_mm = Some((-102_000, -93_000));
                teleport_floor = Some(0);
            }
            let (mx, mz) = steer_to(w, -102_000, -104_000);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = 0;
            intent.aim_z = -1000;
        }
    } else if f < 462 {
        // Act 4: `轻功破窗` Leap from East Battlement (`4.6 m`) straight into `听风主堡` 2F (`8.05 m`) & 3F (`11.55 m`)!
        day_number = 1;
        time_of_day = 0.32;
        if f < 412 {
            caption = "八 · 梯云纵 · 凌空破窗入主堡二层";
            zoom = 1.14;
            orbit = 0.08;
            if f == 362 {
                teleport_mm = Some((-106_000, -114_000));
                teleport_floor = Some(0);
            }
            let target = if f < 378 {
                (-109_200, -114_000)
            } else {
                (-118_500, -114_000)
            };
            let (mx, mz) = steer_to(w, target.0, target.1);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = -1000;
            intent.aim_z = 0;
            intent.jump_pressed = matches!(f, 378 | 386);
        } else {
            caption = "九 · 听风主堡 · 虎符军机阁剖切";
            zoom = 1.06;
            orbit = -0.06;
            if f == 416 {
                teleport_mm = Some((-122_000, -114_000));
                teleport_floor = Some(1);
            }
            let (mx, mz) = steer_to(w, -124_500, -116_000);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = -1000;
            intent.aim_z = 0;
        }
    } else if f < 596 {
        // Act 5: Switch to `大理天龙` -> Move-and-Fire `六脉神剑 · 游龙剑气` Wave Shooter in Open Unobstructed Barbican!
        day_number = 1;
        time_of_day = 0.44;
        if f == 462 {
            intent.cycle_menpai = true; // 丐帮 -> 大理天龙 (single-shot fixed!)
            teleport_mm = Some((-131_000, -93_800)); // Strictly north of `4.6 m` sky-bridge -> 100% unobstructed view!
            teleport_floor = Some(0);
        }
        if f < 530 {
            caption = "十 · 大理天龙 · 六脉神剑 · 移步连发";
            zoom = 1.18;
            orbit = -0.08;
            if f == 468 {
                intent.cast_menpai_skill = Some(2); // `六脉神剑` continuous move-and-fire shooter!
            }
            // Strafe smoothly east-west across sunlit open barbican courtyard while shooting crescent waves!
            let target = if f < 500 {
                (-117_000, -94_200)
            } else {
                (-130_500, -95_500)
            };
            let (mx, mz) = steer_to(w, target.0, target.1);
            let (ax, az) = aim_at(w, -124_000, -98_200);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = ax;
            intent.aim_z = az;
            camera_focus_override = Some([-124.0, -95.8]);
        } else {
            caption = "十一 · 游龙剑气 · 破瓮连爆清敌";
            zoom = 1.22;
            orbit = 0.08;
            let (mx, mz) = steer_to(w, -120_500, -93_800);
            let (ax, az) = aim_at(w, -124_000, -98_500);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = ax;
            intent.aim_z = az;
            camera_focus_override = Some([-124.0, -95.8]);
        }
    } else if f < 694 {
        // Act 6: Summit Arena (`8.4 m` `听风绝顶 · 啸天校场`) — `中冲剑` 16m Qi Bazooka + `少商剑` Low-Profile Control Pulse!
        day_number = 1;
        time_of_day = 0.58;
        if f == 596 {
            teleport_mm = Some((-124_000, -131_500));
            teleport_floor = Some(0);
        }
        if f < 656 {
            caption = "十二 · 中冲剑 · 破军重炮贯绝顶";
            zoom = 1.32;
            orbit = -0.10;
            intent.aim_x = 0;
            intent.aim_z = -1000;
            if f == 610 {
                intent.cast_menpai_skill = Some(3); // `中冲剑` 16 m Bazooka Beam!
            }
            camera_focus_override = Some([-124.0, -138.0]);
        } else {
            caption = "十三 · 少商剑 · 绝脉寒波轻控破防";
            zoom = 1.24;
            orbit = 0.06;
            let (mx, mz) = steer_to(w, -124_000, -135_200);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = 0;
            intent.aim_z = -1000;
            if f == 666 {
                intent.cast_menpai_skill = Some(4); // `少商剑` sleek low-profile control pulse!
            }
            camera_focus_override = Some([-124.0, -137.5]);
        }
    } else if f < 808 {
        // Act 7: `武当星宿 · 北斗神兽天象阵` — Big Dipper Constellation Chart + 3D Translucent Mythic Guardian + Sky Swords!
        day_number = 1;
        time_of_day = 0.78;
        if f == 694 {
            intent.cycle_menpai = true; // 大理天龙 -> 武当派
        }
        caption = if f < 764 {
            "十四 · 北斗神兽天象阵 · 星图天兽降世"
        } else {
            "十五 · 听风绝顶 · 星剑如雨锁铁帅"
        };
        zoom = if f < 764 { 1.38 } else { 1.54 };
        orbit = -0.12 + ((f - 694) as f32 / 114.0) * 0.28;
        intent.aim_x = 0;
        intent.aim_z = -1000;
        if f == 708 {
            intent.cast_menpai_skill = Some(5); // `北斗神兽天象阵`!
        }
        camera_focus_override = Some([-124.0, -138.5]);
    } else {
        // Act 8: Twilight Lantern-Dusk `听风绝顶` Finale — `丐帮 · 天下无狗` Ground-Roaring Dragons vs `独孤啸天`!
        day_number = 1;
        time_of_day = 0.88;
        if f == 808 || f == 810 {
            intent.cycle_menpai = true; // 武当派 -> 逍遥派 -> 丐帮
        }
        caption = "十六 · 暮色绝壁 · 苍龙啸天定雄关";
        zoom = 1.36;
        orbit = 0.14 - ((f - 808) as f32 / 92.0) * 0.24;
        intent.aim_x = 0;
        intent.aim_z = -1000;
        if f == 816 {
            intent.cast_menpai_skill = Some(0); // `丐帮 · 天下无狗`!
        }
        camera_focus_override = Some([-124.0, -138.5]);
    }

    const MC_KEYS: [u32; 16] = [
        34,  // mc_00: Stormveil Citadel arrival — sealed `玄铁城门` portcullis & barbican kill-box
        92,  // mc_01: Route B western cliff flank (`2.4 m` `西崖暗道` stone stairway)
        146, // mc_02: Crenellated `4.6 m` `西城马道` fortress battlements high above the cliff
        190, // mc_03: Overhead `瓮城飞桥箭道` sky-rampart looking down into barbican kill-box & powder kegs
        224, // mc_04: Pulling one-way shortcut winch lever (`瓮城绞盘掣`) — iron portcullis rising below!
        268, // mc_05: `丐帮 · 飞龙在天` — twin 3D golden-crimson Chinese dragon illusions orbiting hero on sky-rampart!
        336, // mc_06: Twin orbiting dragons auto-searing East Battlement garrison beside Keep
        392, // mc_07: Mid-air `轻功破窗` smashing `听风主堡` 2F East window (`8.05 m`)!
        442, // mc_08: Cutaway interior of elevated 3-storey `听风主堡 · 二层 · 虎符军机阁`
        494, // mc_09: `大理天龙 · 六脉神剑` move-and-fire meridian crescent wave shooter in barbican
        552, // mc_10: Continuous `六脉神剑` barrage + powder keg explosion clearing barbican
        620, // mc_11: `大理天龙 · 中冲剑` colossal 16 m Qi bazooka railgun corridor across `8.4 m` Summit Arena!
        674, // mc_12: `大理天龙 · 少商剑` sleek low-profile indigo-cyan control pulse on Summit Arena
        736, // mc_13: `武当星宿 · 北斗神兽天象阵` — Big Dipper chart + towering 3D Mythic Guardian + falling sky swords!
        780, // mc_14: Wide twilight vista of `听风绝顶` Summit Boss Arena, 3-storey Keep & 10th `6★` Imperial Chest
        838, // mc_15: Twilight finale `丐帮 · 天下无狗` 3 colossal emerald-gold Spirit Dragons roaring across Summit!
    ];
    let keyframe_name = MC_KEYS
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("mc_{idx:02}.png"));

    ShowcaseStep {
        intent,
        caption,
        target_zoom: zoom,
        target_orbit_rad: orbit,
        time_of_day,
        day_number,
        camera_focus_override,
        teleport_mm,
        teleport_floor,
        drawer_open: false,
        drawer_tab: None,
        ensure_full_rage: false,
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
    }
}

/// M24-M26 30-second Photorealism, Real Geomorphology & Biome Ecology Lifetime Track Showcase
/// (`900` frames @ 30 fps, `4×4` = 16 keyframes `geo_00..geo_15`).
#[allow(clippy::too_many_lines)]
fn eval_realism_geology_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let zoom: f32;
    let orbit: f32;
    let time_of_day: f32;
    let day_number: u16;
    let mut camera_focus_override = None;
    let mut teleport_mm = None;
    let mut world_map_view = None;
    let caption: &'static str;

    if f < 115 {
        // Act 1: Region 8 Arrival -> Aeolian Asymmetric Dunes & Fluted Red-Sandstone Yardangs
        day_number = 1;
        time_of_day = 0.06;
        if f == 0 {
            intent.travel_region = Some(7); // WorldRegionId::QilianWilds (`月牙关驿`)
        }
        caption = if f < 58 {
            "一 · 月牙关驿 · 鸣沙风蚀沙丘"
        } else {
            "二 · 赤岩雅丹 · 沉积岩层风蚀崖"
        };
        zoom = if f < 58 { 1.18 } else { 1.24 };
        orbit = -0.22 + (f as f32 / 115.0) * 0.42;
        let (mx, mz) = if f < 58 {
            steer_to(w, 144_000, -64_000)
        } else {
            steer_to(w, 160_000, -56_000)
        };
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 900;
        intent.aim_z = 350;
    } else if f < 235 {
        // Act 2: Desert Crescent Oasis (`月牙泉`) — spring reflection, golden poplars, caravan camp & wide vista
        day_number = 1;
        time_of_day = 0.12;
        if f == 115 {
            teleport_mm = Some((178_000, -58_000));
        }
        caption = if f < 178 {
            "三 · 瀚海月牙泉 · 绿洲胡杨驼营"
        } else {
            "四 · 大漠绿洲全景 · 沙山映碧泉"
        };
        zoom = if f < 178 { 1.12 } else { 1.56 };
        orbit = 0.18 - ((f - 115) as f32 / 120.0) * 0.36;
        let (mx, mz) = steer_to(w, 184_500, -56_000);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 1000;
        intent.aim_z = -200;
        if f == 165 {
            intent.interact_pressed = true; // Open 11th Mythic Oasis Reliquary Chest
        }
        if f >= 182 {
            camera_focus_override = Some([192.0, -58.5]);
        }
    } else if f < 390 {
        // Act 3: Incised Meandering Canglang River Gorge (`沧浪激流河道` & `河滩鹅卵石岸`)
        day_number = 2;
        time_of_day = 0.08;
        if f == 235 {
            teleport_mm = Some((162_000, -86_000));
        }
        caption = if f < 305 {
            "五 · 沧浪峡谷 · 曲流侵蚀河道"
        } else if f < 350 {
            "六 · 鹅卵石点坝 · 湿地岩岸水色"
        } else {
            "七 · 峡谷踏浪 · 飞龙掠水"
        };
        zoom = if f < 305 { 1.24 } else { 1.12 };
        orbit = -0.18 + ((f - 235) as f32 / 155.0) * 0.34;
        let (mx, mz) = if f < 310 {
            steer_to(w, 174_000, -96_000)
        } else {
            steer_to(w, 186_000, -104_000)
        };
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 800;
        intent.aim_z = -600;
        if f == 356 {
            intent.cast_menpai_skill = Some(1); // `丐帮 · 飞龙在天` golden dragon aura over canyon river
        }
    } else if f < 510 {
        // Act 4: Elevational Ecology Ascent — Temperate Broadleaf -> Montane Conifer Pine Forest
        day_number = 2;
        time_of_day = 0.16;
        if f == 390 {
            teleport_mm = Some((170_000, -108_000));
        }
        caption = if f < 452 {
            "八 · 秦巴阔叶林带 · 高山针叶生态"
        } else {
            "九 · 寒岩砾石碎屑带 · 岩层绝壁"
        };
        zoom = 1.18 + ((f - 390) as f32 / 120.0) * 0.16;
        orbit = 0.14 - ((f - 390) as f32 / 120.0) * 0.30;
        let (mx, mz) = if f < 455 {
            steer_to(w, 184_000, -121_000)
        } else {
            steer_to(w, 198_000, -130_000)
        };
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 600;
        intent.aim_z = -800;
    } else if f < 645 {
        // Act 5: `23 m` Snow-Capped Qilian Alpine Peak + Full-Biome Panorama!
        day_number = 2;
        time_of_day = if f < 595 { 0.14 } else { 0.28 };
        if f == 510 {
            teleport_mm = Some((204_000, -134_000)); // East Qilian Snow Summit!
        }
        caption = if f < 595 {
            "十 · 祁连积雪岩峰 · 绝顶览苍茫"
        } else {
            "十一 · 山河大观 · 雪峰峡谷大漠同框"
        };
        zoom = if f < 595 { 1.32 } else { 1.78 };
        orbit = -0.20 + ((f - 510) as f32 / 135.0) * 0.48;
        intent.aim_x = -650;
        intent.aim_z = 750;
        if f == 522 {
            intent.jump_pressed = true; // Qinggong summit leap
        }
        if f >= 595 {
            camera_focus_override = Some([182.0, -98.0]);
        }
    } else if f < 720 {
        // Act 5b: Artistic Song Cartographic Worldview Interface (`KeyM`) — Regional Relief + Empire Atlas!
        day_number = 2;
        time_of_day = 0.28;
        zoom = 1.65;
        orbit = 0.22;
        if f < 684 {
            caption = "十二 · 青绿山水舆图 · 实时地形与驿路导航";
            world_map_view = Some((1.06, [48.0, -48.0], 11)); // Regional shan-shui scroll routing summit -> `瀚海月牙泉`!
        } else {
            caption = "十三 · 大宋二十三路总图 · 282万km²十万宋民";
            world_map_view = Some((0.54, [0.0, 0.0], 1)); // Full 2.82M km² Song Empire Atlas targeting `开封府界`
        }
    } else if f < 808 {
        // Act 6a: Photorealism Architectural Upgrade — `听风悬城` weathered limestone, park-setts merlons & raking sun
        day_number = 3;
        time_of_day = 0.26;
        if f == 720 {
            intent.travel_region = Some(6); // WorldRegionId::WindcliffCitadel
        } else if f == 728 {
            teleport_mm = Some((-141_000, -104_000)); // Outdoor `4.6 m` West Stone Battlement & Merlons!
        }
        caption = "十四 · 听风悬城写实重制 · 石砌垛口光影";
        zoom = 1.24;
        orbit = -0.16 + ((f - 720) as f32 / 88.0) * 0.30;
        let (mx, mz) = steer_to(w, -141_000, -122_000);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 1000;
        intent.aim_z = -200;
    } else {
        // Act 6b: Photorealism Architectural Upgrade — `清河镇 · 虹桥漕市` afternoon -> golden sunset
        day_number = 3;
        time_of_day = if f < 854 { 0.20 } else { 0.54 };
        if f == 808 {
            intent.travel_region = Some(0); // WorldRegionId::QingheTown
        } else if f == 816 {
            teleport_mm = Some((-4_400, 12_200)); // Approaching Rainbow Bridge
        }
        caption = if f < 854 {
            "十五 · 清河虹桥写实光影 · 古木青石"
        } else {
            "十六 · 落日漕市 · 宋韵晚照"
        };
        zoom = if f < 854 { 1.12 } else { 1.26 };
        orbit = 0.14 - ((f - 808) as f32 / 92.0) * 0.28;
        let (mx, mz) = steer_to(w, -4_400, 18_500);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 200;
        intent.aim_z = 950;
    }

    const GEO_KEYS: [u32; 16] = [
        24,  // geo_00: Silk Road Waypost & wind-rippled Aeolian dunes
        88,  // geo_01: Fluted red-sandstone Yardang mesa strata
        148, // geo_02: Desert Crescent Oasis (`月牙泉`) camp & golden poplars
        212, // geo_03: Wide oasis + dunes + yardang desert panorama
        266, // geo_04: Incised meandering Canglang river gorge entry
        324, // geo_05: River cobble point-bar, wet shoreline & fractured boulders
        374, // geo_06: River gorge rapids + golden dragon aura reflection
        430, // geo_07: Broadleaf -> Montane Conifer vertical forest ecology ascent
        486, // geo_08: Alpine scree & triplanar stratified limestone cliff
        552, // geo_09: 23 m Qilian snow-capped summit peak
        620, // geo_10: High multi-biome panorama (snow peak + conifer + river + dunes + oasis!)
        668, // geo_11: Artistic Worldview Map (`KeyM`) — `青绿山水` Regional Topographic Scroll + Route
        702, // geo_12: Artistic Worldview Map (`KeyM`) — `2.82M km²` Song 23-Circuit Empire Atlas
        766, // geo_13: Photorealism-upgraded Windcliff Citadel battlements & merlons
        836, // geo_14: Photorealism-upgraded Qinghe Rainbow Bridge (raking afternoon)
        882, // geo_15: Photorealism-upgraded Qinghe Canal & Market (amber Song sunset)
    ];
    let keyframe_name = GEO_KEYS
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("geo_{idx:02}.png"));

    ShowcaseStep {
        intent,
        caption,
        target_zoom: zoom,
        target_orbit_rad: orbit,
        time_of_day,
        day_number,
        camera_focus_override,
        teleport_mm,
        teleport_floor: None,
        drawer_open: false,
        drawer_tab: None,
        ensure_full_rage: false,
        world_map_view,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
    }
}

/// M28–M31 30-second Full HD `1920×1080` Showcase touring the unlocked ultra-res PBR/shadow/font
/// pipeline, Stormveil-grade multi-room Windcliff Keep & tiered Peak Castle Acropolis
/// (`听风悬城 · 凌霄铁关城`), interactive mechanisms, 8 sculpted Blender GLBs, Silk Road Oasis
/// Caravanserai, and `1024×1024` Song Worldview Scroll (`900` frames @ 30 fps, `ultra_00..ultra_15`).
#[allow(clippy::too_many_lines)]
fn eval_peak_fortress_ultra_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let zoom: f32;
    let orbit: f32;
    let time_of_day: f32;
    let day_number: u16;
    let mut camera_focus_override = None;
    let mut teleport_mm = None;
    let mut teleport_floor = None;
    let mut world_map_view = None;
    let caption: &'static str;

    if f < 64 {
        // Act 1: Windcliff Outer Gatehouse & Ashlar Barbican (`0.0 m`) + `WindcliffIronGuard` uniform
        day_number = 1;
        time_of_day = 0.08;
        if f == 0 {
            intent.travel_region = Some(6); // WorldRegionId::WindcliffCitadel
        }
        if f == 4 || f == 5 || f == 6 || f == 7 {
            intent.cycle_uniform = true; // Cycle XingzheCloth -> WindcliffIronGuard (`镇关玄甲`)
        }
        caption = "一 · 听风悬城 · 瓮城玄石重关";
        zoom = 1.24;
        orbit = -0.18 + (f as f32 / 64.0) * 0.24;
        let (mx, mz) = steer_to(w, -124_000, -82_000);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 0;
        intent.aim_z = -1000;
    } else if f < 118 {
        // Act 2: West Abyssal Cliff Flank & Cyclical Repeating Crossbow Wall Turret
        day_number = 1;
        time_of_day = 0.10;
        if f == 64 {
            teleport_mm = Some((-146_000, -104_000));
        }
        caption = "二 · 西城马道 · 连弩火机暗哨";
        zoom = 1.18;
        orbit = 0.14 - ((f - 64) as f32 / 54.0) * 0.22;
        let (mx, mz) = steer_to(w, -145_500, -112_000);
        intent.move_x = mx;
        intent.move_z = mz;
    } else if f < 178 {
        // Act 3: 1F Windcliff Inner Keep — Partitioned Multi-Room Armory, Kitchen & Pressure Plate `id=0`
        day_number = 1;
        time_of_day = 0.12;
        if f == 118 {
            teleport_mm = Some((-124_000, -115_000));
            teleport_floor = Some(0);
        }
        caption = "三 · 听风主堡一层 · 军械库与偏殿膳房";
        zoom = 1.06;
        orbit = -0.12 + ((f - 118) as f32 / 60.0) * 0.24;
        let (mx, mz) = if f < 146 {
            steer_to(w, -118_000, -114_000)
        } else {
            steer_to(w, -124_000, -121_400) // Step onto 1F Counterweight Pressure Plate `id=0`!
        };
        intent.move_x = mx;
        intent.move_z = mz;
    } else if f < 236 {
        // Act 4: 2F Windcliff Inner Keep — Partitioned War Council, Scroll Library & Guqin Chamber
        day_number = 1;
        time_of_day = 0.14;
        if f == 178 {
            teleport_mm = Some((-125_000, -113_500));
            teleport_floor = Some(1);
        }
        caption = "四 · 主堡二层 · 藏经密阁与军机沙盘";
        zoom = 1.08;
        orbit = 0.12 - ((f - 178) as f32 / 58.0) * 0.24;
        let (mx, mz) = steer_to(w, -130_200, -112_500);
        intent.move_x = mx;
        intent.move_z = mz;
    } else if f < 294 {
        // Act 5: 3F Keep Alchemical Observatory & Resonant Bronze Bell Strike (`洪钟震关`)
        day_number = 1;
        time_of_day = 0.15;
        if f == 236 {
            teleport_mm = Some((-122_000, -115_000));
            teleport_floor = Some(2);
        }
        caption = "五 · 摘云观澜顶 · 炼丹炉与镇关古钟";
        zoom = 1.12;
        orbit = -0.16 + ((f - 236) as f32 / 58.0) * 0.30;
        let (mx, mz) = steer_to(w, -118_500, -115_000);
        intent.move_x = mx;
        intent.move_z = mz;
        if f == 256 {
            intent.interact_pressed = true; // Strike `摘云镇关古钟` (`id=0`)!
        }
    } else if f < 352 {
        // Act 6: Stormveil Route D — Flying Sky-Bridge (`凌霄飞虹桥`) Linking Keep 2F to Summit Arena
        day_number = 1;
        time_of_day = 0.16;
        if f == 294 {
            teleport_mm = Some((-124_000, -125_800));
            teleport_floor = Some(0);
        }
        caption = "六 · 凌霄飞虹桥 · 凌空飞渡雄关";
        zoom = 1.32;
        orbit = 0.18 - ((f - 294) as f32 / 58.0) * 0.32;
        let (mx, mz) = steer_to(w, -124_000, -135_000);
        intent.move_x = mx;
        intent.move_z = mz;
    } else if f < 414 {
        // Act 7: Summit Boss Arena (`8.4 m`) Framed Against Twin Grand Stairs & `12.2–22.4 m` Peak Castle!
        day_number = 1;
        time_of_day = 0.18;
        if f == 352 {
            teleport_mm = Some((-124_000, -142_000));
            teleport_floor = Some(0);
        }
        caption = "七 · 啸天校场 · 仰望凌霄绝顶天堡";
        zoom = 1.56;
        orbit = -0.22 + ((f - 352) as f32 / 62.0) * 0.38;
        camera_focus_override = Some([-124.0, -154.0]);
    } else if f < 474 {
        // Act 8: Peak Castle Acropolis Rampart (`12.2 m`) — Corner Bastion Pavilions, Siege Ballistas & Wolf-Smoke Beacon!
        day_number = 1;
        time_of_day = 0.22;
        if f == 414 {
            teleport_mm = Some((-104_500, -163_500));
            teleport_floor = Some(0);
        }
        caption = "八 · 飞檐角楼 · 床子弩与烽火狼烟";
        zoom = 1.34;
        orbit = 0.22 - ((f - 414) as f32 / 60.0) * 0.36;
        let (mx, mz) = steer_to(w, -103_200, -165_500);
        intent.move_x = mx;
        intent.move_z = mz;
        if f == 432 {
            intent.interact_pressed = true; // Ignite `凌霄烽火狼烟台` (`id=1`)!
        }
    } else if f < 534 {
        // Act 9: Peak Castle 1F Imperial Throne Hall (`凌霄王座大殿`) — `ImperialThrone` & Pressure Plate `id=1`
        day_number = 1;
        time_of_day = 0.22;
        if f == 474 {
            teleport_mm = Some((-124_000, -165_000));
            teleport_floor = Some(0);
        }
        caption = "九 · 凌霄宝殿 · 龙座王庭与玉阶机关";
        zoom = 1.08;
        orbit = -0.14 + ((f - 474) as f32 / 60.0) * 0.28;
        let (mx, mz) = steer_to(w, -124_000, -166_800); // Triggers Throne Pressure Plate `id=1` -> raises West Vault Gate `id=3`!
        intent.move_x = mx;
        intent.move_z = mz;
    } else if f < 590 {
        // Act 10: Peak Castle West Treasure Vault + East Alchemy Study (12th Imperial Chest + Alchemy Furnace!)
        day_number = 1;
        time_of_day = 0.24;
        if f == 534 {
            teleport_mm = Some((-134_800, -168_000));
            teleport_floor = Some(0);
        }
        caption = "十 · 镇关秘宝库 · 龙玺秘匣与紫微丹阁";
        zoom = 1.12;
        orbit = 0.16 - ((f - 534) as f32 / 56.0) * 0.26;
        if f == 548 {
            intent.interact_pressed = true; // Open 12th Imperial Chest (`凌霄天堡龙玺匣`)!
        }
        if f >= 554 {
            camera_focus_override = Some([-123.0, -168.0]);
        }
    } else if f < 646 {
        // Act 11: Peak Castle 2F Sky Observatory (`摘星望岳楼`, `y = 15.7 m`)
        day_number = 1;
        time_of_day = 0.26;
        if f == 590 {
            teleport_mm = Some((-124_000, -168_500));
            teleport_floor = Some(1);
        }
        caption = "十一 · 摘星望岳楼 · 云巅览群峰";
        zoom = 1.16;
        orbit = -0.16 + ((f - 590) as f32 / 56.0) * 0.30;
        let (mx, mz) = steer_to(w, -122_000, -166_000);
        intent.move_x = mx;
        intent.move_z = mz;
    } else if f < 706 {
        // Act 12: Monumental Wide Panorama of the Complete Stormveil Peak Fortress Compound!
        day_number = 1;
        time_of_day = 0.28;
        if f == 646 {
            teleport_mm = Some((-124_000, -138_000));
            teleport_floor = Some(0);
        }
        caption = "十二 · 天险绝顶 · 凌霄铁关城全貌";
        zoom = 2.08;
        orbit = -0.26 + ((f - 646) as f32 / 60.0) * 0.52;
        camera_focus_override = Some([-124.0, -146.0]);
    } else if f < 764 {
        // Act 13: Region 8 Silk Road Oasis Caravanserai (`月牙泉 · 驼帮客栈`) overlooking Emerald Oasis + Golden `HuYangPoplar`
        day_number = 2;
        time_of_day = 0.10;
        if f == 706 {
            intent.travel_region = Some(7);
            teleport_mm = Some((167_600, -54_800));
            teleport_floor = Some(0);
        }
        caption = "十三 · 祁连月牙泉 · 驼帮客栈与胡杨";
        zoom = 1.32;
        orbit = -0.16 + ((f - 706) as f32 / 58.0) * 0.30;
        let (mx, mz) = steer_to(w, 169_500, -56_200);
        intent.move_x = mx;
        intent.move_z = mz;
        camera_focus_override = Some([175.0, -59.5]);
    } else if f < 814 {
        // Act 14: Region 8 `2048px` Stratified Granite Snowpeak & `2048px` Alluvial Gorge!
        day_number = 2;
        time_of_day = 0.14;
        if f == 764 {
            teleport_mm = Some((192_000, -126_000));
            teleport_floor = Some(0);
        }
        caption = "十四 · 沧浪雪峰 · 2K沉积岩层绝壁";
        zoom = 1.48;
        orbit = 0.18 - ((f - 764) as f32 / 50.0) * 0.36;
        camera_focus_override = Some([198.0, -130.0]);
    } else if f < 856 {
        // Act 15: `1024×1024` Song Dynasty Cartographic Worldview Scroll (`KeyM`) + `NotoSerifSC` Songti Typography
        day_number = 2;
        time_of_day = 0.16;
        caption = "十五 · 舆图大观 · 1K青绿山水宋境志";
        zoom = 1.48;
        orbit = 0.0;
        world_map_view = Some((1.16, [-30.0, -110.0], 9)); // Focused on `凌霄镇岳天堡` Peak Fortress & Qilian!
    } else {
        // Act 16: 1080p Golden-Hour Qinghe Winehouse, Banquet Table, Peach Blossoms & Rainbow Bridge
        day_number = 2;
        time_of_day = 0.34;
        if f == 856 {
            intent.travel_region = Some(0);
            teleport_mm = Some((-2_800, 12_800));
            teleport_floor = Some(0);
        }
        caption = "十六 · 清河暮色 · 1080p宋刻画质大观";
        zoom = 1.24;
        orbit = -0.18 + ((f - 856) as f32 / 44.0) * 0.30;
        camera_focus_override = Some([-2.5, 11.5]);
    }

    const ULTRA_KEYS: [u32; 16] = [
        26,  // ultra_00: Windcliff Outer Gatehouse & Ashlar Barbican (`镇关玄甲`)
        86,  // ultra_01: West Cliff Rampart & Repeating Wall Turret
        142, // ultra_02: 1F Windcliff Keep Multi-Room Partitioned Interior (Armory + Kitchen + Plate)
        204, // ultra_03: 2F Windcliff War Council, Scroll Library & Guqin Chamber
        262, // ultra_04: 3F Keep Alchemical Observatory & Resonant Bronze Bell Strike
        322, // ultra_05: Flying Sky-Bridge (`凌霄飞虹桥`) Linking Keep 2F to Summit Arena
        382, // ultra_06: Summit Boss Arena Looking Up Twin Stairs toward Peak Castle Acropolis
        442, // ultra_07: Peak Castle Corner Watch-Bastion Pavilions, Siege Ballistas & Wolf-Smoke Beacon
        502, // ultra_08: Peak Castle 1F Imperial Throne Hall (`ImperialThrone` + Pressure Plate)
        560, // ultra_09: Peak Castle West Vault (12th Chest) & East Alchemy Study
        618, // ultra_10: Peak Castle 2F Sky Observatory (`摘星望岳楼`, y=15.7 m)
        678, // ultra_11: Wide Panorama of Complete Multi-Tier Stormveil Peak Fortress Compound
        734, // ultra_12: Region 8 Silk Road Oasis Caravanserai (`月牙泉 · 驼帮客栈`) + Golden Poplars
        790, // ultra_13: Region 8 2K Stratified Granite Snowpeak & Cliff Cypresses
        836, // ultra_14: 1024×1024 Artistic Song Worldview Scroll (`NotoSerifSC` Vector Typography)
        884, // ultra_15: 1080p Golden-Hour Qinghe Rainbow Bridge & Market
    ];
    let keyframe_name = ULTRA_KEYS
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("ultra_{idx:02}.png"));

    ShowcaseStep {
        intent,
        caption,
        target_zoom: zoom,
        target_orbit_rad: orbit,
        time_of_day,
        day_number,
        camera_focus_override,
        teleport_mm,
        teleport_floor,
        drawer_open: false,
        drawer_tab: None,
        ensure_full_rage: false,
        world_map_view,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
    }
}

/// M32 — Full HD `1920×1080` Epic Fab-Inspired Suzhou Peach-Blossom Terrace (`姑苏桃花坞 · 醉仙楼坊`),
/// 6 Martial Weapons, 6-Piece Equipment Suit Synergy, 4 New Menpai Skills & All 13 Detailed Animated Activities!
#[allow(clippy::too_many_lines)]
fn eval_suzhou_living_world_showcase(f: u32, _w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let mut teleport_mm: Option<(i32, i32)> = None;
    let mut teleport_floor: Option<u8> = None;
    let mut camera_focus_override: Option<[f32; 2]> = None;
    let mut drawer_open = false;
    let mut drawer_tab: Option<u8> = None;
    let mut world_map_view: Option<(f32, [f32; 2], usize)> = None;
    let mut day_number: u16 = 1;
    let time_of_day: f32;
    let caption: &'static str;
    let zoom: f32;
    let orbit: f32;

    if f < 72 {
        time_of_day = 0.14;
        if f == 0 {
            intent.travel_region = Some(8);
            intent.attune_suit = Some(6);
            teleport_mm = Some((0, 169_500));
            teleport_floor = Some(0);
        }
        if f == 2 || f == 4 || f == 6 || f == 8 || f == 10 || f == 12 {
            intent.cycle_uniform = true;
        }
        caption = "一 · 姑苏桃花坞 · 醉仙楼坊石狮彩灯";
        zoom = 1.58;
        orbit = -0.22 + (f as f32 / 72.0) * 0.42;
        camera_focus_override = Some([0.0, 151.0]);
    } else if f < 136 {
        time_of_day = 0.15;
        if f == 72 {
            teleport_mm = Some((0, 164_800));
            teleport_floor = Some(0);
            intent.trigger_activity = Some(5); // Greeting
        }
        caption = "二 · 抱拳作揖 · 江湖古礼相见";
        zoom = 0.68;
        orbit = -0.18 + ((f - 72) as f32 / 64.0) * 0.28;
    } else if f < 200 {
        time_of_day = 0.16;
        if f == 136 {
            teleport_mm = Some((-12_000, 163_800));
            teleport_floor = Some(0);
            intent.trigger_activity = Some(4); // Purchased
        }
        caption = "三 · 市集购置 · 蜜果摊银货两讫";
        zoom = 0.72;
        orbit = 0.16 - ((f - 136) as f32 / 64.0) * 0.26;
    } else if f < 264 {
        time_of_day = 0.17;
        if f == 200 {
            teleport_mm = Some((-26_800, 167_800));
            teleport_floor = Some(0);
            intent.trigger_activity = Some(10); // PickFruit
        }
        caption = "四 · 百果桃林 · 抬手采摘水蜜桃";
        zoom = 0.74;
        orbit = -0.16 + ((f - 200) as f32 / 64.0) * 0.30;
    } else if f < 328 {
        time_of_day = 0.18;
        if f == 264 {
            teleport_mm = Some((-4_200, 142_600));
            teleport_floor = Some(0);
            intent.trigger_activity = Some(1); // Eat
        }
        caption = "五 · 醉仙楼大堂 · 执箸品尝宋味佳肴";
        zoom = 0.70;
        orbit = -0.14 + ((f - 264) as f32 / 64.0) * 0.26;
    } else if f < 392 {
        time_of_day = 0.19;
        if f == 328 {
            teleport_mm = Some((-3_200, 158_600));
            teleport_floor = Some(0);
            intent.trigger_activity = Some(2); // Drink
        }
        caption = "六 · 仰首举瓢 · 痛饮姑苏桃花酿";
        zoom = 0.66;
        orbit = 0.16 - ((f - 328) as f32 / 64.0) * 0.28;
    } else if f < 464 {
        time_of_day = 0.20;
        if f == 392 {
            teleport_mm = Some((-2_400, 160_800));
            teleport_floor = Some(0);
            intent.trigger_activity = Some(6); // Chatting
        }
        if f == 426 {
            intent.trigger_activity = Some(8); // Humor
        }
        caption = if f < 426 {
            "七 · 寒暄畅谈 · 市井雅士论武"
        } else {
            "七 · 开怀谐谑 · 捧腹大笑满座欢"
        };
        zoom = 0.68;
        orbit = -0.14 + ((f - 392) as f32 / 72.0) * 0.28;
    } else if f < 532 {
        time_of_day = 0.22;
        if f == 464 {
            teleport_mm = Some((19_200, 169_500));
            teleport_floor = Some(0);
            intent.trigger_activity = Some(13); // Entertainment
        }
        caption = "八 · 雅集戏台 · 抚七弦古琴和说书";
        zoom = 0.88;
        orbit = 0.22 - ((f - 464) as f32 / 68.0) * 0.34;
        camera_focus_override = Some([21.5, 167.5]);
    } else if f < 604 {
        time_of_day = 0.24;
        if f == 532 {
            teleport_mm = Some((-2_800, 143_200));
            teleport_floor = Some(1);
            intent.trigger_activity = Some(12); // Relax
        }
        if f == 566 {
            intent.trigger_activity = Some(3); // Sleep
        }
        caption = if f < 566 {
            "九 · 赏花雅阁 · 闲坐听风赏桃李"
        } else {
            "九 · 醉仙雅宿 · 卧榻安枕酣然入梦"
        };
        zoom = 0.74;
        orbit = -0.16 + ((f - 532) as f32 / 72.0) * 0.28;
    } else if f < 672 {
        time_of_day = 0.26;
        if f == 604 {
            teleport_mm = Some((-13_000, 170_800));
            teleport_floor = Some(0);
        }
        if f == 605 || f == 607 || f == 609 || f == 611 || f == 613 {
            intent.cycle_weapon = true; // -> Shuangbi
        }
        if f == 616 {
            intent.trigger_activity = Some(9); // Steal
        }
        caption = "十 · 幽影双匕 · 潜行探囊妙手空空";
        zoom = 0.68;
        orbit = 0.14 - ((f - 604) as f32 / 68.0) * 0.24;
    } else if f < 744 {
        time_of_day = 0.28;
        if f == 672 {
            teleport_mm = Some((12_200, 163_200));
            teleport_floor = Some(0);
        }
        if f == 673 || f == 675 {
            intent.cycle_weapon = true; // -> Dadao
        }
        if f == 678 {
            intent.trigger_activity = Some(7); // Hostile
        }
        if f == 708 {
            intent.trigger_activity = Some(11); // Robbery
        }
        caption = if f < 708 {
            "十一 · 斩马大刀 · 怒目立威挑衅四座"
        } else {
            "十一 · 拔刃拦路 · 绿林劫掠震市井"
        };
        zoom = 0.72;
        orbit = -0.18 + ((f - 672) as f32 / 72.0) * 0.30;
    } else if f < 810 {
        time_of_day = 0.30;
        if f == 744 {
            teleport_mm = Some((4_200, 180_000));
            teleport_floor = Some(0);
            intent.attune_suit = Some(2);
        }
        if f == 745 || f == 747 || f == 749 {
            intent.cycle_weapon = true; // -> Tieshan
        }
        if f == 756 {
            intent.cast_menpai_skill = Some(6); // LingboMirage
        }
        caption = "十二 · 逍遥铁扇 · 凌波洛神五影阵";
        zoom = 1.12;
        orbit = -0.16 + ((f - 744) as f32 / 66.0) * 0.32;
    } else if f < 878 {
        time_of_day = 0.32;
        if f == 810 {
            teleport_mm = Some((-3_400, 180_600));
            teleport_floor = Some(0);
            intent.attune_suit = Some(1);
        }
        if f == 811 || f == 813 || f == 815 || f == 817 || f == 819 {
            intent.cycle_weapon = true; // -> Tiegon
        }
        if f == 824 {
            intent.cast_menpai_skill = Some(7); // GoldenPalmBell
        }
        caption = "十三 · 盘龙神棍 · 少林达摩金钟掌";
        zoom = 1.18;
        orbit = 0.18 - ((f - 810) as f32 / 68.0) * 0.34;
    } else if f < 946 {
        time_of_day = 0.34;
        if f == 878 {
            teleport_mm = Some((0, 168_000));
            teleport_floor = Some(0);
            intent.attune_suit = Some(5);
        }
        if f == 879 || f == 881 || f == 883 || f == 885 || f == 887 {
            intent.cycle_weapon = true; // -> Qiang
        }
        if f == 892 {
            intent.cast_menpai_skill = Some(8); // FrostLotusBloom
        }
        caption = "十四 · 银龙长枪 · 峨眉冰魄广寒莲";
        zoom = 1.16;
        orbit = -0.18 + ((f - 878) as f32 / 68.0) * 0.34;
    } else if f < 1014 {
        time_of_day = 0.36;
        if f == 946 {
            teleport_mm = Some((0, 160_200));
            teleport_floor = Some(0);
            intent.attune_suit = Some(6);
        }
        if f == 947 || f == 949 || f == 951 || f == 953 {
            intent.cycle_weapon = true; // -> Jian
        }
        if f == 960 {
            intent.cast_menpai_skill = Some(9); // PeachBlossomTempest
        }
        caption = "十五 · 青霜长剑 · 姑苏落英醉仙舞";
        zoom = 1.18;
        orbit = 0.20 - ((f - 946) as f32 / 68.0) * 0.36;
    } else {
        day_number = 2;
        time_of_day = 0.40;
        if f == 1014 {
            teleport_mm = Some((0, 173_500));
            teleport_floor = Some(0);
        }
        if (1044..1068).contains(&f) {
            drawer_open = true;
            drawer_tab = Some(0);
        }
        if f >= 1068 {
            world_map_view = Some((1.12, [0.0, 155.0], 18));
        }
        caption = "十六 · 醉仙暮色 · 套装共鸣与姑苏舆图";
        zoom = 1.62;
        orbit = -0.22 + ((f - 1014) as f32 / 66.0) * 0.44;
        camera_focus_override = Some([0.0, 156.0]);
    }

    const LIVING_KEYS: [u32; 16] = [
        34,   // living_00: Fab-grade Suzhou Peach-Blossom Terrace Hero Vista
        100,  // living_01: Activity Greeting (`抱拳作揖`)
        166,  // living_02: Activity Purchased (`市集购置`)
        232,  // living_03: Activity PickFruit (`采摘鲜果`)
        296,  // living_04: Activity Eat (`进食`)
        358,  // living_05: Activity Drink (`饮酒`)
        444,  // living_06: Activity Humor (`开怀谐谑`)
        498,  // living_07: Activity Entertainment (`抚琴观戏`)
        584,  // living_08: Activity Sleep (`安枕入梦`)
        640,  // living_09: Dual-Wield Twin Daggers + Steal (`妙手空空`)
        724,  // living_10: Heavy Sabre + Robbery (`拔刃拦路`)
        768,  // living_11: Folding Iron Fan + Skill `凌波洛神阵`
        838,  // living_12: Dragon Staff + Skill `少林达摩金钟掌`
        906,  // living_13: Silver Spear + Skill `峨眉冰魄广寒莲`
        974,  // living_14: Straight Sword + Skill `姑苏落英醉仙舞`
        1030, // living_15: Golden-Hour Dusk Lantern Panorama of Suzhou Terrace
    ];
    let keyframe_name = LIVING_KEYS
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("living_{idx:02}.png"));

    ShowcaseStep {
        intent,
        caption,
        target_zoom: zoom,
        target_orbit_rad: orbit,
        time_of_day,
        day_number,
        camera_focus_override,
        teleport_mm,
        teleport_floor,
        drawer_open,
        drawer_tab,
        ensure_full_rage: false,
        world_map_view,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
    }
}

/// M33 — Full HD `1920×1080` High-Fidelity Characters & Layered *Shanwenjia* Armor,
/// MalberS-Inspired Northern Song Warhorse Riding, Mountain Tiger / Crane / Deer Wildlife,
/// 10 Interactive Substance-Bearing Objects + Live Elemental Chemistry Pools, and
/// Naked-Singularity-Inspired Sculpted Mythic Azure Dragon Volumetric Storm Climax!
#[allow(clippy::too_many_lines)]
fn eval_high_fidelity_world_showcase(f: u32, _w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let mut teleport_mm: Option<(i32, i32)> = None;
    let mut teleport_floor: Option<u8> = None;
    let mut camera_focus_override: Option<[f32; 2]> = None;
    let mut day_number: u16 = 1;
    let time_of_day: f32;
    let caption: &'static str;
    let zoom: f32;
    let orbit: f32;

    if f < 68 {
        time_of_day = 0.14;
        if f == 0 {
            intent.travel_region = Some(8);
            intent.attune_suit = Some(6);
        }
        if f == 1 {
            teleport_mm = Some((0, 157_200));
            teleport_floor = Some(0);
        }
        if f == 2 || f == 4 || f == 6 || f == 8 {
            intent.cycle_uniform = true;
        }
        caption = "一 · 山文甲胄锦袍 · 昆仑灵玉博山香炉";
        zoom = 0.56;
        orbit = -0.24 + (f as f32 / 68.0) * 0.48;
        camera_focus_override = Some([0.0, 156.6]);
    } else if f < 148 {
        time_of_day = 0.16;
        if f == 68 {
            teleport_mm = Some((-10_200, 174_600));
            teleport_floor = Some(0);
        }
        if f == 78 {
            intent.toggle_mount = true;
        }
        if (86..146).contains(&f) {
            intent.move_x = 960;
            intent.move_z = -380;
        }
        caption = if f < 86 {
            "二 · 拴马青石桩 · 翻身跨上照夜玉狮子"
        } else {
            "三 · 策马扬鞭 · 铁骑疾驰醉仙广场"
        };
        zoom = if f < 86 { 0.68 } else { 0.88 };
        orbit = -0.22 + ((f - 68) as f32 / 80.0) * 0.36;
    } else if f < 216 {
        time_of_day = 0.18;
        if f == 148 {
            intent.toggle_mount = true;
            teleport_mm = Some((22_200, 173_200));
            teleport_floor = Some(0);
        }
        caption = "四 · 丹顶仙鹤 · 古井织机百物生辉";
        zoom = 0.82;
        orbit = 0.24 - ((f - 148) as f32 / 68.0) * 0.40;
        camera_focus_override = Some([24.2, 173.4]);
    } else if f < 288 {
        time_of_day = 0.19;
        if f == 216 {
            teleport_mm = Some((-18_200, 163_200));
            teleport_floor = Some(0);
        }
        caption = "五 · 百草晾药架 · 苏绣织机与药坊器物";
        zoom = 0.84;
        orbit = -0.18 + ((f - 216) as f32 / 72.0) * 0.34;
        camera_focus_override = Some([-19.2, 163.8]);
    } else if f < 372 {
        time_of_day = 0.21;
        if f == 288 {
            teleport_mm = Some((-7_400, 178_800));
            teleport_floor = Some(0);
            intent.select_page_and_slot = Some((0, 1));
        }
        if (296..304).contains(&f) {
            intent.trigger_held = true;
        }
        if f == 324 {
            intent.select_page_and_slot = Some((1, 0));
        }
        if (330..340).contains(&f) {
            intent.trigger_held = true;
        }
        caption = if f < 334 {
            "六 · 桐油榨坊 · 击碎油缸黑油漫地"
        } else {
            "七 · 物质反应 · 烈火引燃桐油成火海"
        };
        zoom = 0.94;
        orbit = -0.18 + ((f - 288) as f32 / 84.0) * 0.34;
        camera_focus_override = Some([-7.6, 179.0]);
    } else if f < 456 {
        time_of_day = 0.23;
        if f == 372 {
            teleport_mm = Some((6_200, 177_800));
            teleport_floor = Some(0);
            intent.select_page_and_slot = Some((0, 1));
        }
        if (380..388).contains(&f) {
            intent.trigger_held = true;
        }
        if f == 412 {
            intent.cast_menpai_skill = Some(8);
        }
        caption = if f < 412 {
            "八 · 太平青铜水缸 · 破缸清泉四溅"
        } else {
            "九 · 物质反应 · 寒莲凝水成玄冰冻面"
        };
        zoom = 0.96;
        orbit = 0.20 - ((f - 372) as f32 / 84.0) * 0.36;
        camera_focus_override = Some([6.4, 177.8]);
    } else if f < 540 {
        time_of_day = 0.25;
        if f == 456 {
            teleport_mm = Some((7_600, 179_000));
            teleport_floor = Some(0);
            intent.select_page_and_slot = Some((0, 1));
        }
        if (462..470).contains(&f) {
            intent.trigger_held = true;
        }
        if f == 490 {
            intent.select_page_and_slot = Some((1, 2));
        }
        if (496..506).contains(&f) {
            intent.trigger_held = true;
        }
        caption = "十 · 物质反应 · 落雷引水成雷水传导";
        zoom = 0.96;
        orbit = -0.16 + ((f - 456) as f32 / 84.0) * 0.32;
        camera_focus_override = Some([7.6, 178.8]);
    } else if f < 616 {
        time_of_day = 0.26;
        if f == 540 {
            teleport_mm = Some((9_400, 166_800));
            teleport_floor = Some(0);
            intent.select_page_and_slot = Some((0, 1));
        }
        if (548..556).contains(&f) {
            intent.trigger_held = true;
        }
        if f == 576 {
            teleport_mm = Some((-17_600, 165_000));
            teleport_floor = Some(0);
        }
        if (584..592).contains(&f) {
            intent.trigger_held = true;
        }
        caption = if f < 576 {
            "十一 · 昆仑灵玉展台 · 玉碎灵气奔涌"
        } else {
            "十一 · 破架药雾 · 百草丹香疗伤回气"
        };
        zoom = 0.88;
        orbit = 0.16 - ((f - 540) as f32 / 76.0) * 0.30;
    } else if f < 716 {
        time_of_day = 0.28;
        if f == 616 {
            teleport_mm = Some((-25_600, 176_800));
            teleport_floor = Some(0);
            intent.toggle_mount = true;
        }
        if f == 668 {
            intent.travel_region = Some(0);
        }
        if f == 669 {
            teleport_mm = Some((-13_200, 34_800));
            teleport_floor = Some(0);
        }
        caption = if f < 668 {
            "十二 · 林间百兽 · 吊睛白额猛虎巡山"
        } else {
            "十三 · 梅花神鹿 · 鹿角分枝林畔栖息"
        };
        zoom = 0.74;
        orbit = -0.22 + ((f - 616) as f32 / 100.0) * 0.44;
        if f < 668 {
            camera_focus_override = Some([-27.6, 177.0]);
        } else {
            camera_focus_override = Some([-13.8, 34.8]);
        }
    } else if f < 824 {
        time_of_day = 0.31;
        if f == 716 {
            teleport_mm = Some((-10_400, 24_200));
            teleport_floor = Some(0);
        }
        if (724..820).contains(&f) {
            intent.move_x = 920;
            intent.move_z = -420;
        }
        caption = "十四 · 纵马清河 · 乌骓疾驰虹桥古井";
        zoom = 0.96;
        orbit = 0.20 - ((f - 716) as f32 / 108.0) * 0.38;
    } else if f < 952 {
        time_of_day = 0.34;
        if f == 824 {
            intent.toggle_mount = true;
            intent.travel_region = Some(8);
        }
        if f == 825 {
            teleport_mm = Some((0, 162_800));
            teleport_floor = Some(0);
        }
        if f == 838 {
            intent.cast_menpai_skill = Some(10);
        }
        caption = "十五 · 苍龙破九霄 · 应龙携体积风暴降世";
        zoom = 1.24;
        orbit = -0.28 + ((f - 824) as f32 / 128.0) * 0.56;
        camera_focus_override = Some([0.0, 162.4]);
    } else {
        day_number = 2;
        time_of_day = 0.39;
        if f == 952 {
            teleport_mm = Some((0, 171_000));
            teleport_floor = Some(0);
            intent.toggle_mount = true;
        }
        caption = "十六 · 醉仙暮色 · 铁甲策马俯瞰姑苏名坊";
        zoom = 1.46;
        orbit = -0.24 + ((f - 952) as f32 / 128.0) * 0.48;
        camera_focus_override = Some([0.0, 155.0]);
    }

    const FID_KEYS: [u32; 16] = [
        34,   // fid_00: Hero Layered Shanwenjia Armor, Brocade & Jade Pedestal + Incense Censers
        80,   // fid_01: Northern Song Warhorse `照夜玉狮子` & Hitching Post Mount
        124,  // fid_02: Full Warhorse Gallop across Suzhou Mossy Flagstone Plaza
        182,  // fid_03: Red-Crowned Cranes (`丹顶仙鹤`) & East Courtyard Craft Props
        252,  // fid_04: Herb Drying Racks, Silk Loom & Artisan Alley
        314,  // fid_05: OilPressVat Shatter -> Spilled Iridescent `LampOil` Pool
        352,  // fid_06: Substance Reaction -> Volumetric Roaring `烈焰火海` (`FireSea`)
        396,  // fid_07: WaterCistern Shatter -> Shimmering `Water` Pool
        432,  // fid_08: Substance Reaction -> Crystallized `玄冰冻面` (`IceSheet`)
        518,  // fid_09: Substance Reaction -> Crackling `雷水传导` (`ElectrifiedWater`)
        598,  // fid_10: Substance Reaction -> Healing `百草药雾` (`HerbalMist`)
        646,  // fid_11: Fab-Grade Mountain Tiger (`吊睛白额猛虎`) Wildlife Encounter
        694,  // fid_12: Upgraded Branching-Antler Sika Deer (`梅花神鹿`) Herd
        772,  // fid_13: Mounted Gallop on `乌骓战马` beside Qinghe Well & Rainbow Bridge
        866, // fid_14: Climax — Sculpted Mythic Azure Dragon `苍龙破九霄` + Mode-6 Volumetric Tornado!
        1026, // fid_15: Golden-Hour Dusk Mounted Panoramic Finale over Suzhou Terrace
    ];
    let keyframe_name = FID_KEYS
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("fid_{idx:02}.png"));

    ShowcaseStep {
        intent,
        caption,
        target_zoom: zoom,
        target_orbit_rad: orbit,
        time_of_day,
        day_number,
        camera_focus_override,
        teleport_mm,
        teleport_floor,
        drawer_open: false,
        drawer_tab: None,
        ensure_full_rage: false,
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
    }
}

/// M34 — Full HD `1920×1080` Root-Cause Visual Polish, Articulated Martial & Creature Animations,
/// Seamless City->Wilderness->Outpost->Secret Tomb Entrance Journey, PCG Underground Tomb-City
/// Puzzles/Secret Wall/Shortcut Loop, Unique Weakness Boss Fight (`镇陵玄甲将军`), Tiered Loot
/// Pillars, and Repeatable PCG Farm Reset (`run_index 0 -> 1`)!
#[allow(clippy::too_many_lines)]
fn eval_seamless_dungeon_crawl_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let mut teleport_mm: Option<(i32, i32)> = None;
    let mut teleport_floor: Option<u8> = None;
    let mut camera_focus_override: Option<[f32; 2]> = None;
    let mut drawer_open = false;
    let mut drawer_tab: Option<u8> = None;
    let day_number: u16 = if f < 880 { 1 } else { 2 };
    let mut time_of_day: f32 = 0.16;
    let caption: &'static str;
    let zoom: f32;
    let orbit: f32;

    if f < 66 {
        // Act 1: Root-Cause Visual Polish in Suzhou Plaza (lifted cool-blue shadows, articulated NPCs,
        // weathered granite lions, refined jade coiffure & pedestal, de-overlapped parasols, no aim cone!)
        if f == 0 {
            intent.travel_region = Some(8);
            intent.attune_suit = Some(6);
        }
        if f == 1 {
            teleport_mm = Some((-6_000, 160_800));
            teleport_floor = Some(0);
        }
        if f == 2 || f == 4 || f == 6 || f == 8 {
            intent.cycle_uniform = true;
        }
        if (14..58).contains(&f) {
            intent.move_x = 580;
            intent.move_z = -240;
        }
        caption = "一 · 根因画质修缮 · 柔光蓝影与双臂摆动群像";
        zoom = 0.62;
        orbit = -0.22 + (f as f32 / 66.0) * 0.40;
    } else if f < 134 {
        // Act 2: Woven Orchard Fruit Baskets + Calibrated Saddle Mount & 4-Beat Articulated Gallop!
        if f == 66 {
            teleport_mm = Some((-22_600, 174_000));
            teleport_floor = Some(0);
        }
        if f == 76 {
            intent.toggle_mount = true;
        }
        if (82..132).contains(&f) {
            intent.move_x = 920;
            intent.move_z = 160;
        }
        caption = if f < 84 {
            "二 · 果园竹筐与马鞍校准 · 翻身跨上战马"
        } else {
            "二 · 四蹄分节疾驰 · 策马掠过百果桃林"
        };
        zoom = 0.72;
        orbit = -0.18 + ((f - 66) as f32 / 68.0) * 0.34;
    } else if f < 214 {
        // Act 3: Seamless Overland Ride from Qinghe Town North Gate -> Stitched Bamboo Post-Road!
        time_of_day = 0.20;
        if f == 134 {
            intent.travel_region = Some(0);
        }
        if f == 135 {
            teleport_mm = Some((-6_000, -19_800));
            teleport_floor = Some(0);
        }
        if f == 138 {
            intent.toggle_mount = true;
        }
        if (142..212).contains(&f) {
            intent.move_x = -960;
            intent.move_z = -260;
        }
        caption = "三 · 无缝大世界穿行 · 策马出清河城入翠篁古道";
        zoom = 0.94;
        orbit = -0.14 + ((f - 134) as f32 / 80.0) * 0.26;
    } else if f < 284 {
        // Act 4: Blackwind Outpost Skirmish — Fluid 4-Phase Martial Strikes + Translucent Oil/FireSea!
        time_of_day = 0.23;
        if f == 214 {
            if w.player.mounted_horse_idx.is_some() {
                intent.toggle_mount = true;
            }
            teleport_mm = Some((-28_800, -28_000));
            teleport_floor = Some(0);
            intent.select_page_and_slot = Some((0, 1));
        }
        if (222..230).contains(&f) {
            intent.trigger_held = true;
        }
        if f == 240 {
            intent.select_page_and_slot = Some((1, 0));
        }
        if (246..256).contains(&f) {
            intent.trigger_held = true;
        }
        if (264..280).contains(&f) {
            intent.move_x = -820;
            intent.move_z = -740;
        }
        caption = "四 · 黑风外哨激战 · 四相刀剑连招与通透桐油火海";
        zoom = 0.86;
        orbit = 0.16 - ((f - 214) as f32 / 70.0) * 0.30;
    } else if f < 356 {
        // Act 5: Discover Hidden Rune Crypt Archway behind Outpost & Seamlessly Descend Underground!
        time_of_day = 0.26;
        if f == 284 {
            teleport_mm = Some((-34_000, -37_800));
            teleport_floor = Some(0);
        }
        if (286..316).contains(&f) {
            intent.move_z = -900;
        }
        if f == 324 {
            intent.interact_pressed = true;
        }
        caption = if f < 324 {
            "五 · 寻秘探幽 · 发现黑风崖后隐秘古墓石门"
        } else {
            "六 · 无缝潜入地下墓城 · 清河古墓玄甲地宫"
        };
        zoom = if f < 324 { 0.86 } else { 1.04 };
        orbit = -0.18 + ((f - 284) as f32 / 72.0) * 0.34;
    } else if f < 492 {
        // Act 6 & 7: Explore Subterranean Entry Shrine -> Fight Terracotta Guards in Catacomb Hall!
        if (356..420).contains(&f) {
            intent.move_z = -920;
        }
        if f == 426 || f == 450 {
            intent.select_page_and_slot = Some((0, 0));
        }
        if (428..438).contains(&f) || (452..462).contains(&f) {
            intent.trigger_held = true;
            intent.aim_z = -1_000;
        }
        caption = if f < 424 {
            "六 · 归墟石龛与玄石甬道 · 烛火幽冥地宫"
        } else {
            "七 · 殉葬兵俑厅 · 迎战古墓重甲守卫"
        };
        zoom = 1.04;
        orbit = -0.16 + ((f - 356) as f32 / 136.0) * 0.32;
    } else if f < 568 {
        // Act 8: PCG Puzzle Sanctum — Step on Bagua Plate + Ignite Oil Brazier -> Unseal Boss Vault!
        let p0 = (
            w.active_tomb.layout.puzzles[0].x_mm,
            w.active_tomb.layout.puzzles[0].z_mm,
        );
        let p1 = (
            w.active_tomb.layout.puzzles[1].x_mm,
            w.active_tomb.layout.puzzles[1].z_mm,
        );
        if f == 492 {
            teleport_mm = Some((p0.0, p0.1));
        }
        if f == 526 {
            teleport_mm = Some((p1.0, p1.1));
        }
        if f == 534 {
            intent.interact_pressed = true;
        }
        caption = "八 · 五行机关解谜 · 踏亮八卦阵引火破主陵封印";
        zoom = 1.06;
        orbit = 0.18 - ((f - 492) as f32 / 76.0) * 0.36;
    } else if f < 640 {
        // Act 9: Smash Cracked Secret Illusion Wall -> Loot Hidden Secret Epic Reliquary Chest!
        let sw = (
            w.active_tomb.layout.puzzles[2].x_mm,
            w.active_tomb.layout.puzzles[2].z_mm,
        );
        let ch0 = (
            w.active_tomb.layout.chests[0].x_mm,
            w.active_tomb.layout.chests[0].z_mm,
        );
        if f == 568 {
            let dz = if ch0.1 < sw.1 { 1_300 } else { -1_300 };
            teleport_mm = Some((sw.0, sw.1 + dz));
            intent.select_page_and_slot = Some((0, 1));
        }
        if (576..584).contains(&f) {
            intent.trigger_held = true;
        }
        if f == 604 {
            teleport_mm = Some((ch0.0, ch0.1));
        }
        if f == 614 {
            intent.interact_pressed = true;
        }
        caption = "九 · 击碎裂纹暗壁 · 密室金匣提升传说爆率";
        zoom = 0.98;
        orbit = -0.18 + ((f - 568) as f32 / 72.0) * 0.34;
    } else if f < 704 {
        // Act 10: Elden Ring Shortcut Loop Gallery -> Pull Winch Opening Gate Back to Entry Shrine!
        let win = (
            w.active_tomb.layout.puzzles[3].x_mm,
            w.active_tomb.layout.puzzles[3].z_mm,
        );
        if f == 640 {
            teleport_mm = Some((win.0, win.1 - 1_800));
        }
        if (642..668).contains(&f) {
            intent.move_z = 820;
        }
        if f == 674 {
            intent.interact_pressed = true;
        }
        caption = "十 · 回廊捷径机关 · 拉动铁掣贯通地宫近路";
        zoom = 1.06;
        orbit = 0.16 - ((f - 640) as f32 / 64.0) * 0.32;
    } else if f < 904 {
        // Act 11, 12, 13: Grand Imperial Boss Vault -> Exploit `镇陵玄甲将军` Weaknesses
        let bx = w.active_tomb.boss.x_mm;
        let bz = w.active_tomb.boss.z_mm;
        if f == 704 {
            teleport_mm = Some((bx, bz + 5_200));
        }
        if f == 714 || f == 718 {
            intent.cycle_weapon = true;
        }
        if (724..756).contains(&f) {
            intent.move_z = -780;
            intent.aim_z = -1_000;
        }
        if f == 768 {
            teleport_mm = Some((bx - 3_600, bz + 2_200));
            intent.select_page_and_slot = Some((0, 1));
        }
        if (772..780).contains(&f) {
            intent.trigger_held = true;
            intent.aim_x = -800;
        }
        if f == 790 {
            teleport_mm = Some((bx - 1_200, bz + 1_600));
            intent.select_page_and_slot = Some((1, 2));
        }
        if (794..806).contains(&f) || (818..830).contains(&f) {
            intent.trigger_held = true;
            intent.aim_x = 600;
            intent.aim_z = -800;
        }
        if f == 846 {
            teleport_mm = Some((bx, bz + 1_800));
            intent.cast_menpai_skill = Some(10);
        }
        if (864..874).contains(&f) || (880..890).contains(&f) || (892..900).contains(&f) {
            intent.select_page_and_slot = Some((1, 2));
            intent.trigger_held = true;
            intent.aim_z = -1_000;
        }
        caption = if f < 768 {
            "十一 · 主陵殿首领现身 · 镇陵玄甲将军与弱点剖析"
        } else if f < 840 {
            "十二 · 流派克制 · 换装银龙枪引水导电破甲"
        } else {
            "十三 · 绝学决胜 · 苍龙破九霄斩落玄甲霸主"
        };
        zoom = if f < 840 { 1.06 } else { 1.18 };
        orbit = -0.22 + ((f - 704) as f32 / 200.0) * 0.44;
        camera_focus_override = Some([bx as f32 * 0.001, (bz + 1_000) as f32 * 0.001]);
    } else if f < 1020 {
        // Act 14 & 15: Beaming Tiered Boss Loot Pillars (T1..T5) -> Collect Drops & Inspect Stash!
        let bx = w.active_tomb.boss.x_mm;
        let bz = w.active_tomb.boss.z_mm;
        if f == 904 {
            teleport_mm = Some((bx, bz + 2_600));
        }
        if (942..986).contains(&f) {
            intent.move_z = -740;
        }
        if f == 958 || f == 970 || f == 982 {
            intent.interact_pressed = true;
        }
        if (998..1018).contains(&f) {
            drawer_open = true;
            drawer_tab = Some(0);
        }
        caption = if f < 964 {
            "十四 · 阶梯爆率光柱 · 珍材灵玉绝世遗珍满地"
        } else {
            "十五 · 战利品收囊 · 查看新获传世神兵装备"
        };
        zoom = 0.96;
        orbit = -0.20 + ((f - 904) as f32 / 116.0) * 0.38;
        camera_focus_override = Some([bx as f32 * 0.001, (bz - 600) as f32 * 0.001]);
    } else {
        // Act 16: Repeatable PCG Farm Reset (`归墟重铸 · 第 2 轮随机迷宫`) -> Fresh PCG Layout!
        if f == 1020 {
            intent.reset_tomb_dungeon = true;
        }
        if (1034..1074).contains(&f) {
            intent.move_z = -720;
        }
        caption = "十六 · 归墟重铸 · 第2轮PCG随机迷宫无限刷宝";
        zoom = 1.14;
        orbit = -0.24 + ((f - 1020) as f32 / 60.0) * 0.46;
    }

    const DUNG_KEYS: [u32; 16] = [
        34,   // dung_00: Suzhou Visual Polish (lifted shadows, articulated NPCs, de-overlapped stalls)
        104,  // dung_01: Woven Orchard Fruit Baskets & Articulated 4-Beat Warhorse Gallop
        178,  // dung_02: Seamless Overland Ride from Qinghe Gate along Stitched Bamboo Post-Road
        252,  // dung_03: Blackwind Outpost Fluid 4-Phase Martial Strikes + Translucent FireSea
        310,  // dung_04: Overworld Secret Rune Tomb Entrance Discovery (`tomb_portal_arch.glb`)
        384,  // dung_05: Seamless Subterranean Entry Shrine & Corridor (`清河古墓 · 玄甲地宫`)
        444,  // dung_06: Catacomb Guard Hall Combat vs Terracotta Guardians
        544,  // dung_07: PCG Puzzle Sanctum — Bagua Plate + Ignited Oil Brazier Opening Boss Seal
        594,  // dung_08: Shattered Cracked Secret Illusion Wall & Hidden Epic Reliquary
        680,  // dung_09: Elden Ring Shortcut Winch & Flame-Grate Gallery
        738,  // dung_10: Grand Imperial Boss Vault — `镇陵玄甲将军` Reveal + Weakness HUD
        808, // dung_11: Build Counter — Silver Spear + WaterCistern ElectrifiedWater Weakness Burst
        862, // dung_12: Sculpted Continuous Serpentine Azure Dragon `苍龙破九霄` Climax
        926, // dung_13: Boss Defeated — Beaming Tier 1..5 Vertical Silk-Shimmer Loot Pillars!
        978, // dung_14: Hero Collecting Mythic/Epic Boss Drops beside Sarcophagus Altar!
        1056, // dung_15: Repeatable PCG Farm Reset (`归墟重铸 · 第 2 轮随机迷宫`)
    ];
    let keyframe_name = DUNG_KEYS
        .iter()
        .position(|&kf| kf == f)
        .map(|idx| format!("dung_{idx:02}.png"));

    ShowcaseStep {
        intent,
        caption,
        target_zoom: zoom,
        target_orbit_rad: orbit,
        time_of_day,
        day_number,
        camera_focus_override,
        teleport_mm,
        teleport_floor,
        drawer_open,
        drawer_tab,
        ensure_full_rage: false,
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
    }
}

fn dist_mm(w: &SimWorld, tx: i32, tz: i32) -> i32 {
    let dx = f64::from(tx - w.player.x_mm);
    let dz = f64::from(tz - w.player.z_mm);
    dx.hypot(dz) as i32
}

fn steer_full(w: &SimWorld, tx: i32, tz: i32) -> (i16, i16) {
    let dx = f64::from(tx - w.player.x_mm);
    let dz = f64::from(tz - w.player.z_mm);
    let dist = dx.hypot(dz);
    if dist < 240.0 {
        return (0, 0);
    }
    (
        ((dx / dist) * 1000.0).clamp(-1000.0, 1000.0) as i16,
        ((dz / dist) * 1000.0).clamp(-1000.0, 1000.0) as i16,
    )
}

impl ShowcaseDirector {
    fn claim_m35_key(&mut self, slot: usize) -> Option<String> {
        if slot < 16 && !self.m35_key_emitted[slot] {
            self.m35_key_emitted[slot] = true;
            Some(format!("m35_{slot:02}.png"))
        } else {
            None
        }
    }

    fn advance_m35_stage(&mut self, next: u8) {
        self.m35_stage = next;
        self.m35_stage_frames = 0;
        self.m35_wp_idx = 0;
        self.m35_wp_frames = 0;
    }

    /// M35 — 100% Uncut, Zero-Teleport, Zero-Spin Controller Odyssey (`1,080` frames = `36.0 s @ 30 fps`).
    /// Uses genuine dual-stick steering, `R3` lock-on, `2×–3×` continuous time-lapse during long travel
    /// (never skipping or teleporting!), real stair climbs, real horseback transit, real tomb entry,
    /// real corridor & puzzle crawl, radiant hyperbolic mythic VFX, Housing-Agency Archviz HUD, and
    /// museum-grade CG cut-in scrolls.
    #[allow(clippy::too_many_lines)]
    fn eval_continuous_controller_odyssey(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let mut intent = PlayerIntent::default();
        let mut sim_speed_mult: u8 = 1;
        let mut archviz_mode = false;
        let mut lock_on_target = false;
        let mut cg_plate: Option<(MythicCgPlate, f32)> = None;
        let controller_badge: Option<&'static str>;
        let mut keyframe_name: Option<String> = None;
        let caption: &'static str;
        let zoom: f32;
        let time_of_day: f32 = (0.10 + (f as f32 / 1080.0) * 0.24).clamp(0.10, 0.36);
        let day_number: u16 = if f < 900 { 1 } else { 2 };

        let sf = self.m35_stage_frames;
        self.m35_stage_frames += 1;
        self.m35_wp_frames += 1;

        // Hard safety pace guards so all 12 acts always land inside the 1,080-frame cut without ever teleporting!
        if self.m35_stage < 11 && f >= 1010 {
            self.advance_m35_stage(11);
        }

        match self.m35_stage {
            // Stage 0: Dawn Street Opening + CG Plate 0 (`清明清河 · 漕市百业图`) -> walk smoothly to 清河酒楼 south gate
            0 => {
                caption = "一 · 清明清河 · 零旋转稳态镜头与北宋百业";
                zoom = 1.18 - (sf.min(38) as f32 / 38.0) * 0.22;
                controller_badge = Some("手柄稳态镜头 [0°不旋转] · 1× 实机漫步 · 清明清河百业");
                if (4..36).contains(&sf) {
                    cg_plate = Some((MythicCgPlate::QingheDawnPanorama, 0.96));
                }
                let (mx, mz) = steer_full(w, -4_400, 2_200);
                intent.move_x = mx;
                intent.move_z = mz;
                if sf == 20 {
                    keyframe_name = self.claim_m35_key(0);
                }
                if sf >= 38 {
                    self.advance_m35_stage(1);
                }
            }

            // Stage 1: Uncut walk through 清河酒楼 South Door -> 1F 酒楼大堂 Archviz inspection (`评级 S 100/100`) -> Stair foot
            1 => {
                caption = "二 · 房产验房实步巡检 · 清河酒楼 1F 评级 S (100/100)";
                archviz_mode = true;
                zoom = 0.88;
                controller_badge = Some("房产验房模式 [F7] · 1F 实步巡检 · 零瞬移连续推进");
                const WPS: [(i32, i32, u8, u32); 4] = [
                    (-4_800, -1_400, 2, 22),
                    (-5_400, -5_600, 1, 22), // 1× Archviz showcase beat in wide-open central lobby aisle
                    (-6_200, -9_400, 2, 22),
                    (-6_800, -11_150, 2, 22), // Clear 2.0 m stair-base foyer!
                ];
                let wp = WPS[self.m35_wp_idx.min(WPS.len() - 1)];
                sim_speed_mult = wp.2;
                let (mx, mz) = steer_full(w, wp.0, wp.1);
                intent.move_x = mx;
                intent.move_z = mz;
                if self.m35_wp_idx == 1 && self.m35_wp_frames >= 8 {
                    keyframe_name = self.claim_m35_key(1);
                }
                let arrived = dist_mm(w, wp.0, wp.1) <= 520;
                let pause_done = self.m35_wp_idx != 1 || self.m35_wp_frames >= 16;
                if (arrived && pause_done) || self.m35_wp_frames >= wp.3 {
                    self.m35_wp_idx += 1;
                    self.m35_wp_frames = 0;
                    if self.m35_wp_idx >= WPS.len() {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_m35_key(1);
                        }
                        self.advance_m35_stage(2);
                    }
                }
            }

            // Stage 2: Uncut real wooden staircase ascent `1F -> 2F` & `2F 临江雅阁` Archviz inspection
            2 => {
                caption = "三 · 实步登梯入 2F 临江雅阁 · 零穿墙零重叠验房认证";
                archviz_mode = true;
                zoom = 0.88;
                controller_badge = Some("房产验房模式 [F7] · 实走木梯登 2F 临江雅阁 · 评级 S");
                const WPS: [(i32, i32, u8, u32); 3] = [
                    (-4_400, -11_150, 2, 22), // Mid-staircase climb
                    (-2_050, -11_150, 2, 22), // Step cleanly onto 2F east landing (0.7m clear of partition!)
                    (-2_250, -6_200, 1, 22),  // 1× pause in 2F 临江雅阁
                ];
                let wp = WPS[self.m35_wp_idx.min(WPS.len() - 1)];
                sim_speed_mult = wp.2;
                let (mx, mz) = steer_full(w, wp.0, wp.1);
                intent.move_x = mx;
                intent.move_z = mz;
                if self.m35_wp_idx == 2 && self.m35_wp_frames >= 8 {
                    keyframe_name = self.claim_m35_key(2);
                }
                let arrived = dist_mm(w, wp.0, wp.1) <= 560;
                let pause_done = self.m35_wp_idx != 2 || self.m35_wp_frames >= 16;
                if (arrived && pause_done) || self.m35_wp_frames >= wp.3 {
                    self.m35_wp_idx += 1;
                    self.m35_wp_frames = 0;
                    if self.m35_wp_idx >= WPS.len() {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_m35_key(2);
                        }
                        self.advance_m35_stage(3);
                    }
                }
            }

            // Stage 3: Uncut descent `2F -> 1F`, exit 清河酒楼, cross Hongqiao Bridge (CS2 urban & Song Society overview) -> Mount 乌骓战马 (`KeyR`)
            3 => {
                caption = "四 · 虹桥城规与北宋百业闭环 · R 键上马（彻底修复旋镜冲突）";
                let on_bridge = w.player.z_mm >= 10_500 && w.player.z_mm <= 21_500;
                archviz_mode = on_bridge;
                zoom = if on_bridge { 1.24 } else { 1.02 };
                controller_badge = Some("3× 连续快进（零跳过）· 虹桥城规与北宋百业 · R 键上马");
                const WPS: [(i32, i32, u8, u32); 8] = [
                    (-2_050, -11_150, 3, 20), // Top of 2F stair
                    (-6_800, -11_150, 3, 24), // Descend to 1F landing
                    (-5_400, -5_600, 3, 18),  // Down wide central lobby aisle
                    (-4_400, -1_400, 3, 16),  // Approach south doorway
                    (-4_400, 3_600, 3, 18),   // Exit south door to 清河长街
                    (-4_400, 15_500, 2, 30),  // Cross Hongqiao Bridge center (CS2 overview!)
                    (-4_400, 23_800, 3, 20),  // South bank plaza
                    (-9_600, 24_200, 3, 22),  // Approach 乌骓战马 at (-10.4, 24.2)
                ];
                if self.m35_wp_idx < WPS.len() {
                    let wp = WPS[self.m35_wp_idx];
                    sim_speed_mult = if self.m35_wp_idx == 5 && on_bridge {
                        1
                    } else {
                        wp.2
                    };
                    let (mx, mz) = steer_full(w, wp.0, wp.1);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if on_bridge && w.player.z_mm >= 13_800 {
                        keyframe_name = self.claim_m35_key(3);
                    }
                    let arrived = dist_mm(w, wp.0, wp.1) <= 680;
                    if arrived || self.m35_wp_frames >= wp.3 {
                        self.m35_wp_idx += 1;
                        self.m35_wp_frames = 0;
                    }
                } else {
                    // Mount 乌骓战马 (`KeyR`) — wait cleanly for mount state, then ride!
                    sim_speed_mult = 1;
                    if w.player.mounted_horse_idx.is_none() && self.m35_wp_frames.is_multiple_of(3)
                    {
                        intent.toggle_mount = true;
                    }
                    if w.player.mounted_horse_idx.is_some() || self.m35_wp_frames >= 10 {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_m35_key(3);
                        }
                        self.advance_m35_stage(4);
                    }
                }
            }

            // Stage 4: Uncut 3× horseback gallop back across Hongqiao -> cleared 3.4 m Qinghe Arterial -> stitched NW Bamboo Post-Road -> 黑风外哨
            4 => {
                caption = "五 · 3× 策马连续奔袭 · 清河 3.4m 车马主道贯通翠篁古道";
                zoom = 1.04;
                sim_speed_mult = 3;
                controller_badge =
                    Some("3× 策马连续快进 · 虹桥 → 3.4m 中央车马道 → 翠篁古道 → 黑风外哨");
                const WPS: [(i32, i32, u32); 6] = [
                    (-4_400, 23_400, 14),
                    (-4_400, 8_200, 20),
                    (-17_500, 8_200, 20),
                    (-17_500, -21_600, 34),
                    (-28_400, -21_800, 18),
                    (-28_800, -27_400, 14),
                ];
                let wp = WPS[self.m35_wp_idx.min(WPS.len() - 1)];
                let (mx, mz) = steer_full(w, wp.0, wp.1);
                intent.move_x = mx;
                intent.move_z = mz;
                if w.player.x_mm < -8_800 && w.player.z_mm > 5_000 {
                    keyframe_name = self.claim_m35_key(4);
                }
                if w.player.z_mm < -19_200 && w.player.x_mm < -21_000 {
                    keyframe_name = self.claim_m35_key(5);
                }
                if dist_mm(w, wp.0, wp.1) <= 950 || self.m35_wp_frames >= wp.2 {
                    self.m35_wp_idx += 1;
                    self.m35_wp_frames = 0;
                    if self.m35_wp_idx >= WPS.len() {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_m35_key(5);
                        }
                        self.advance_m35_stage(5);
                    }
                }
            }

            // Stage 5: Dismount at 黑风外哨 -> 1× R3-locked dual-stick combat + Radiant `焚天业火燎原斩` & `天下无狗`!
            5 => {
                caption = "六 · 手柄 R3 锁敌实操 · 焚天业火燎原斩与千级精细弹跳火星";
                zoom = 0.86;
                sim_speed_mult = 1;
                lock_on_target = true;
                controller_badge =
                    Some("1× 手柄实操 [R3 锁敌] · RB+X 切页 → RT 蓄力释放【焚天业火燎原斩】");
                if sf == 0 && w.player.mounted_horse_idx.is_some() {
                    intent.toggle_mount = true;
                }
                if let Some((tx, tz, _)) = w.nearest_combat_target_mm(16_000)
                    && dist_mm(w, tx, tz) > 3_400
                {
                    let (mx, mz) = steer_full(w, tx, tz);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                if sf == 4 {
                    intent.select_page_and_slot = Some((0, 1));
                }
                if (6..16).contains(&sf) {
                    intent.trigger_held = true;
                }
                if sf == 22 {
                    intent.select_page_and_slot = Some((1, 0));
                }
                if (24..40).contains(&sf) {
                    intent.trigger_held = true;
                }
                if sf == 42 {
                    keyframe_name = self.claim_m35_key(6);
                }
                if sf == 48 {
                    intent.cast_menpai_skill = Some(0); // 丐帮 · 天下无狗
                }
                if sf >= 66 {
                    if keyframe_name.is_none() {
                        keyframe_name = self.claim_m35_key(6);
                    }
                    self.advance_m35_stage(6);
                }
            }

            // Stage 6: Uncut walk behind Blackwind Outpost -> discover `tomb_portal_arch.glb` -> seamlessly descend into 清河古墓!
            6 => {
                caption = "七 · 连续寻秘 · 黑风崖后古墓石门无缝潜入地下墓城";
                zoom = 0.90;
                controller_badge = Some("2× 连续潜行 · 寻秘黑风崖后古墓石门 · V 键无缝潜入地宫");
                if w.active_tomb.active_inside {
                    self.advance_m35_stage(7);
                } else {
                    const WPS: [(i32, i32, u8, u32); 3] = [
                        (-32_400, -32_200, 2, 20),
                        (-33_800, -36_400, 2, 18),
                        (-34_000, -39_200, 2, 22),
                    ];
                    let wp = WPS[self.m35_wp_idx.min(WPS.len() - 1)];
                    sim_speed_mult = if self.m35_wp_idx == 2 && dist_mm(w, wp.0, wp.1) < 2_200 {
                        1
                    } else {
                        wp.2
                    };
                    let (mx, mz) = steer_full(w, wp.0, wp.1);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if w.player.z_mm < -37_200 {
                        keyframe_name = self.claim_m35_key(7);
                    }
                    if self.m35_wp_idx < 2 {
                        if dist_mm(w, wp.0, wp.1) <= 780 || self.m35_wp_frames >= wp.3 {
                            self.m35_wp_idx += 1;
                            self.m35_wp_frames = 0;
                        }
                    } else if dist_mm(w, -34_000, -40_800) <= 3_400 {
                        if self.m35_wp_frames >= 6 && self.m35_wp_frames.is_multiple_of(3) {
                            intent.interact_pressed = true;
                        }
                    } else if self.m35_wp_frames >= 32 {
                        intent.interact_pressed = true;
                    }
                }
            }

            // Stage 7: Uncut underground Entry Shrine -> Guard Hall combat beneath Meshingun cool top-down shaft + subterranean bouncing sparks!
            7 => {
                caption = "八 · 殉葬兵俑厅 · 冷光穹顶束对比烛龛与地宫弹跳火星";
                zoom = 0.98;
                controller_badge =
                    Some("1× 地下墓城实操 [R3 锁敌] · 冷光穹顶束对比烛龛 · 地宫弹跳微粒");
                let oz = w.active_tomb.layout.origin_z_mm;
                if self.m35_wp_idx == 0 {
                    sim_speed_mult = 2;
                    let (mx, mz) = steer_full(w, 0, oz - 18_200);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if w.player.z_mm <= oz - 17_200 || self.m35_wp_frames >= 34 {
                        self.m35_wp_idx = 1;
                        self.m35_wp_frames = 0;
                    }
                } else {
                    sim_speed_mult = 1;
                    lock_on_target = true;
                    let cf = self.m35_wp_frames;
                    if let Some((tx, tz, _)) = w.nearest_combat_target_mm(10_000)
                        && dist_mm(w, tx, tz) > 3_200
                    {
                        let (mx, mz) = steer_full(w, tx, tz);
                        intent.move_x = mx;
                        intent.move_z = mz;
                    }
                    if cf == 2 {
                        intent.select_page_and_slot = Some((0, 0));
                    }
                    if (4..12).contains(&cf) {
                        intent.trigger_held = true;
                    }
                    if cf == 18 {
                        intent.select_page_and_slot = Some((1, 2)); // 紫霄天雷九重劫!
                    }
                    if (20..30).contains(&cf) {
                        intent.trigger_held = true;
                    }
                    if cf == 31 {
                        keyframe_name = self.claim_m35_key(8);
                    }
                    if cf >= 44 {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_m35_key(8);
                        }
                        self.advance_m35_stage(8);
                    }
                }
            }

            // Stage 8: Uncut walk into PCG Puzzle Sanctum -> BaguaPlate -> OilBrazier -> Smash CrackedSecretWall -> Loot SecretAlcove Epic Chest!
            8 => {
                caption = "九 · 五行机关密室 · 连续解谜破壁取暗室传说金匣";
                zoom = 1.00;
                controller_badge =
                    Some("2× 连续解谜 · 踏亮八卦阵 → 点燃引火油鼎 → 击碎暗壁开密室金匣");
                let layout = &w.active_tomb.layout;
                let p_room = layout.rooms.iter().find(|r| r.id == 2);
                let (p_cx, p_cz) = p_room.map_or(
                    (layout.branch_sign * 15_400, layout.origin_z_mm - 20_400),
                    |r| r.center(),
                );
                let p0 = (layout.puzzles[0].x_mm, layout.puzzles[0].z_mm);
                let p1 = (layout.puzzles[1].x_mm, layout.puzzles[1].z_mm);
                let sw = (layout.puzzles[2].x_mm, layout.puzzles[2].z_mm);
                let ch0 = (layout.chests[0].x_mm, layout.chests[0].z_mm);
                let sw_approach_z = if ch0.1 < sw.1 {
                    sw.1 + 1_350
                } else {
                    sw.1 - 1_350
                };

                match self.m35_wp_idx {
                    0 => {
                        sim_speed_mult = 3;
                        let (mx, mz) = steer_full(w, 0, p_cz);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if dist_mm(w, 0, p_cz) <= 700 || self.m35_wp_frames >= 16 {
                            self.m35_wp_idx = 1;
                            self.m35_wp_frames = 0;
                        }
                    }
                    1 => {
                        sim_speed_mult = 3;
                        let (mx, mz) = steer_full(w, p_cx, p_cz);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if dist_mm(w, p_cx, p_cz) <= 900 || self.m35_wp_frames >= 32 {
                            self.m35_wp_idx = 2;
                            self.m35_wp_frames = 0;
                        }
                    }
                    2 => {
                        // Step onto BaguaPlate
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, p0.0, p0.1);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if layout.puzzles[0].solved
                            || dist_mm(w, p0.0, p0.1) <= 550
                            || self.m35_wp_frames >= 22
                        {
                            self.m35_wp_idx = 3;
                            self.m35_wp_frames = 0;
                        }
                    }
                    3 => {
                        // Ignite OilBrazier -> unlocks Boss Seal Gate!
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, p1.0, p1.1);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if dist_mm(w, p1.0, p1.1) <= 1_800 && self.m35_wp_frames.is_multiple_of(3) {
                            intent.interact_pressed = true;
                        }
                        if layout.puzzles[1].solved || self.m35_wp_frames >= 24 {
                            keyframe_name = self.claim_m35_key(9);
                            self.m35_wp_idx = 4;
                            self.m35_wp_frames = 0;
                        }
                    }
                    4 => {
                        // Approach & shatter CrackedSecretWall
                        sim_speed_mult = if dist_mm(w, sw.0, sw_approach_z) > 1_400 {
                            2
                        } else {
                            1
                        };
                        let (mx, mz) = steer_full(w, sw.0, sw_approach_z);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        let (ax, az) = aim_at(w, sw.0, sw.1);
                        intent.aim_x = ax;
                        intent.aim_z = az;
                        if dist_mm(w, sw.0, sw_approach_z) <= 1_500 {
                            intent.select_page_and_slot = Some((0, 1));
                            intent.trigger_held = self.m35_wp_frames % 10 < 6;
                        }
                        if layout.puzzles[2].solved || self.m35_wp_frames >= 32 {
                            self.m35_wp_idx = 5;
                            self.m35_wp_frames = 0;
                        }
                    }
                    _ => {
                        // Walk into SecretAlcove & open Hidden Epic Reliquary Chest!
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, ch0.0, ch0.1);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if dist_mm(w, ch0.0, ch0.1) <= 1_650 {
                            sim_speed_mult = 1;
                            if self.m35_wp_frames.is_multiple_of(3) {
                                intent.interact_pressed = true;
                            }
                        }
                        if layout.chests[0].opened || self.m35_wp_frames >= 26 {
                            keyframe_name = self.claim_m35_key(10);
                            self.advance_m35_stage(9);
                        }
                    }
                }
            }

            // Stage 9: Uncut corridor trek back through Guard Hall -> Unsealed BossVestibule -> Grand Imperial Boss Vault + CG Plate 1 (`玄甲镇陵`)!
            9 => {
                caption = "十 · 主陵殿首领苏醒 · 镇陵玄甲将军与镇墓武士石像阵";
                let layout = &w.active_tomb.layout;
                let oz = layout.origin_z_mm;
                let p_room = layout.rooms.iter().find(|r| r.id == 2);
                let (p_cx, p_cz) =
                    p_room.map_or((layout.branch_sign * 15_400, oz - 20_400), |r| r.center());
                let wps = [
                    (p_cx, p_cz, 24u32),
                    (0, p_cz, 32),
                    (0, oz - 28_500, 20),
                    (0, oz - 35_400, 22),
                ];
                if self.m35_wp_idx < wps.len() {
                    sim_speed_mult = 3;
                    zoom = 1.02;
                    controller_badge =
                        Some("3× 连续穿过主陵封印门 · 镇墓武士石像夹道 → 地宫主陵殿");
                    let wp = wps[self.m35_wp_idx];
                    let (mx, mz) = steer_full(w, wp.0, wp.1);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if dist_mm(w, wp.0, wp.1) <= 900 || self.m35_wp_frames >= wp.2 {
                        self.m35_wp_idx += 1;
                        self.m35_wp_frames = 0;
                    }
                } else {
                    // 1× Dramatic Boss Vault Reveal with CG Plate 1 (`玄甲镇陵`)
                    sim_speed_mult = 1;
                    zoom = 1.08;
                    lock_on_target = true;
                    controller_badge = Some("1× 首领苏醒 · 绘卷【玄甲镇陵】· 识破银枪与雷水弱点");
                    let rf = self.m35_wp_frames;
                    if (2..30).contains(&rf) {
                        cg_plate = Some((MythicCgPlate::TombBossXuanjia, 0.96));
                    }
                    let (mx, mz) = steer_full(w, 0, oz - 38_400);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if rf == 16 {
                        keyframe_name = self.claim_m35_key(11);
                    }
                    if rf >= 32 {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_m35_key(11);
                        }
                        self.advance_m35_stage(10);
                    }
                }
            }

            // Stage 10: 1× R3-Locked Boss Weakness Counter Duel (`银龙枪` + `WaterCistern` `雷水传导`) & Mythic Climax (CG Plate 2 `苍龙破九霄`!)
            10 => {
                sim_speed_mult = 1;
                lock_on_target = true;
                let oz = w.active_tomb.layout.origin_z_mm;
                let bx = w.active_tomb.boss.x_mm;
                let bz = w.active_tomb.boss.z_mm;
                if sf == 2 || sf == 6 {
                    intent.cycle_weapon = true; // Swap to 银龙长枪 (Pierce counter!)
                }
                if sf < 56 {
                    caption = "十一 · 流派弱点破甲 · 银龙枪破水缸引【紫霄雷水传导】";
                    zoom = 1.04;
                    controller_badge =
                        Some("1× 手柄决战 [R3 锁敌] · 银龙枪破水缸 → 紫霄天雷触发【雷水传导】");
                    let (mx, mz) = steer_full(w, -4_200, oz - 39_600);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if sf == 14 {
                        intent.select_page_and_slot = Some((0, 1));
                    }
                    if (16..24).contains(&sf) {
                        intent.trigger_held = true;
                    }
                    if sf == 30 {
                        intent.select_page_and_slot = Some((1, 2)); // ThunderSkyBolt!
                    }
                    if (32..44).contains(&sf) {
                        intent.trigger_held = true;
                    }
                    if sf == 46 {
                        keyframe_name = self.claim_m35_key(12);
                    }
                } else {
                    caption = "十二 · 绝学【苍龙破九霄】· 百丈应龙衔雷破渊斩霸主";
                    zoom = 1.12;
                    controller_badge =
                        Some("1× 神话绝学爆发 [R3 锁敌] · 【苍龙破九霄】应龙裂穹 · 34万流明闪电");
                    let (mx, mz) = steer_full(w, bx, bz + 2_200);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if (60..102).contains(&sf) {
                        cg_plate = Some((MythicCgPlate::AzureDragonClimax, 0.96));
                    }
                    if sf == 66 {
                        intent.cast_menpai_skill = Some(10); // 苍龙破九霄!
                    }
                    if sf == 74 {
                        keyframe_name = self.claim_m35_key(13);
                    }
                    if sf >= 82 {
                        intent.select_page_and_slot = Some((1, 2));
                        intent.trigger_held = sf % 12 < 8;
                    }
                    if !w.active_tomb.boss.alive || sf >= 164 {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_m35_key(13);
                        }
                        self.advance_m35_stage(11);
                    }
                }
            }

            // Stage 11: Uncut walk to Beaming Tier 1..5 Boss Loot Pillars -> Collect Drops -> `KeyG` PCG Reset #2 (`归墟重铸`)!
            _ => {
                sim_speed_mult = 1;
                let bx = w.active_tomb.boss.x_mm;
                let bz = w.active_tomb.boss.z_mm;
                let reset_trigger = sf == 48 || (sf < 48 && f == 1044);
                if sf < 48 && f < 1044 {
                    caption = "十三 · 阶梯爆率光柱 · 实步拾取绝世遗珍与神兵灵玉";
                    zoom = 0.96;
                    controller_badge =
                        Some("1× 战利品收囊 · 实步走向五色光柱按 V 拾取 · 即将 G 键重铸");
                    let (mx, mz) = steer_full(w, bx, bz + 400);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if sf >= 18 && sf.is_multiple_of(8) {
                        intent.interact_pressed = true;
                    }
                    if sf == 24 {
                        keyframe_name = self.claim_m35_key(14);
                    }
                } else {
                    caption = "十四 · 归墟重铸 · 第 2 轮 PCG 地宫（零瞬移一镜到底完结）";
                    zoom = 1.08;
                    controller_badge =
                        Some("G 键归墟重铸 · 第 2 轮随机地宫 · 全程零瞬移零旋镜完结");
                    if reset_trigger {
                        intent.reset_tomb_dungeon = true;
                    } else {
                        let (mx, mz) = steer_full(w, 0, w.active_tomb.layout.origin_z_mm - 14_000);
                        intent.move_x = mx;
                        intent.move_z = mz;
                    }
                    if f >= 1060 || sf >= 66 {
                        keyframe_name = self.claim_m35_key(15);
                    }
                }
            }
        }

        // Fallback sweep in the final 18 frames so every single one of `m35_00..m35_15` is guaranteed present!
        if keyframe_name.is_none()
            && f >= 1062
            && let Some(missing) = self.m35_key_emitted.iter().position(|&done| !done)
        {
            keyframe_name = self.claim_m35_key(missing);
        }

        ShowcaseStep {
            intent,
            caption,
            target_zoom: zoom,
            target_orbit_rad: 0.0, // Strict zero-spin steady camera across ALL 1,080 frames!
            time_of_day,
            day_number,
            camera_focus_override: None,
            teleport_mm: None, // Strict zero-teleport uncut run!
            teleport_floor: None,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage: false,
            world_map_view: None,
            keyframe_name,
            sim_speed_mult,
            archviz_mode,
            lock_on_target,
            cg_plate,
            controller_badge,
            archviz_pose: None,
        }
    }
}

impl ShowcaseDirector {
    fn claim_road_key(&mut self, slot: usize) -> Option<String> {
        if slot < 16 && !self.m35_key_emitted[slot] {
            self.m35_key_emitted[slot] = true;
            Some(format!("road_{slot:02}.png"))
        } else {
            None
        }
    }

    /// M36 — 100% Uncut, Zero-Teleport, Zero-Spin Northern Song Open-Road Roaming Odyssey (`1,080` frames @ `30 fps`).
    /// Showcases the joy of exploring the living open world along the imperial post-road (`185+ m` unbroken!):
    /// Qinghe Canal Town -> Hongqiao -> Suburb Milestone & Rolling Trade Coach -> Rural `杏花桑麻村`
    /// (farmers, millstone, silk loom, communal well water refill) -> `十里长亭 · 官道茶棚` (hot tea,
    /// scholar-tourists, caravan rest & hidden crypt rumor) -> `翠溪石桥` Ecological Gallery (Sika Deer,
    /// Red-Crowned Cranes, wild herb foraging & Stoneshard `望气寻踪` scouting) -> Dynamic Highwayman Ambush
    /// Rescue beside `威远镖车` -> Seamless Arrival in 2nd City `姑苏桃花坞` -> Off-Road Wilderness Scouting
    /// -> Discovering & Descending Hidden `姑苏水下古墓 · 寒渊地宫` -> Song Cartographic Worldview Map Finale!
    #[allow(clippy::too_many_lines)]
    fn eval_song_open_road_odyssey(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let mut intent = PlayerIntent::default();
        let mut sim_speed_mult: u8 = 1;
        let mut lock_on_target = false;
        let mut world_map_view: Option<(f32, [f32; 2], usize)> = None;
        let mut keyframe_name: Option<String> = None;
        let controller_badge: Option<&'static str>;
        let caption: &'static str;
        let zoom: f32;
        let time_of_day: f32 = (0.08 + (f as f32 / 1080.0) * 0.30).clamp(0.08, 0.38);
        let day_number: u16 = 1;

        let sf = self.m35_stage_frames;
        self.m35_stage_frames += 1;
        self.m35_wp_frames += 1;

        // Safety timeline anchor so the final Song Cartographic Worldview Map reveal always lands cleanly!
        if self.m35_stage < 8 && f >= 1028 {
            self.advance_m35_stage(8);
        }

        match self.m35_stage {
            // Stage 0: Dawn departure from 清河长街 -> cross Hongqiao Bridge -> mount 乌骓战马 (`KeyR`)
            0 => {
                caption = "一 · 清河启程 · 渡虹桥出关厢踏青州官道";
                zoom = if w.player.z_mm > 10_500 && w.player.z_mm < 21_500 {
                    1.14
                } else {
                    1.02
                };
                controller_badge = Some("2× 零瞬移实景漫游 · 行旅生存整备 · 渡清河虹桥寻马出城");
                const WPS: [(i32, i32, u8, u32); 4] = [
                    (-4_400, 10_200, 2, 18),
                    (-4_400, 15_800, 2, 18), // Hongqiao Bridge midpoint
                    (-4_400, 23_800, 2, 20),
                    (-9_600, 24_200, 2, 22), // 乌骓战马 at (-10.4, 24.2)
                ];
                if self.m35_wp_idx < WPS.len() {
                    let wp = WPS[self.m35_wp_idx];
                    sim_speed_mult = wp.2;
                    let (mx, mz) = steer_full(w, wp.0, wp.1);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if w.player.z_mm >= 14_200 {
                        keyframe_name = self.claim_road_key(0);
                    }
                    if dist_mm(w, wp.0, wp.1) <= 680 || self.m35_wp_frames >= wp.3 {
                        self.m35_wp_idx += 1;
                        self.m35_wp_frames = 0;
                    }
                } else {
                    sim_speed_mult = 1;
                    if w.player.mounted_horse_idx.is_none() && self.m35_wp_frames.is_multiple_of(3)
                    {
                        intent.toggle_mount = true;
                    }
                    if w.player.mounted_horse_idx.is_some() || self.m35_wp_frames >= 10 {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_road_key(0);
                        }
                        self.advance_m35_stage(1);
                    }
                }
            }

            // Stage 1: City-to-Suburb transition (`城郊关厢`) passing Milestone Stele & Rolling Grain/Silk Trade Coach!
            1 => {
                caption = "二 · 城郊关厢 · 青州南驿官道与杏花村粮丝商车";
                zoom = 1.08;
                sim_speed_mult = 2;
                controller_badge = Some("2× 策马出城 · 城郭→关厢→官道里碑 · 迎面偶遇粮丝商车");
                const WPS: [(i32, i32, u32); 4] = [
                    (-4_400, 24_600, 16),
                    (-4_400, 43_600, 28),
                    (-600, 48_200, 18), // Right past `清河关厢 · 南驿官道` milestone stele & Coach 0!
                    (-600, 62_800, 24), // Junction to 杏花桑麻村
                ];
                let wp = WPS[self.m35_wp_idx.min(WPS.len() - 1)];
                let (mx, mz) = steer_full(w, wp.0, wp.1);
                intent.move_x = mx;
                intent.move_z = mz;
                if w.player.z_mm >= 46_800 {
                    keyframe_name = self.claim_road_key(1);
                }
                if dist_mm(w, wp.0, wp.1) <= 850 || self.m35_wp_frames >= wp.2 {
                    self.m35_wp_idx += 1;
                    self.m35_wp_frames = 0;
                    if self.m35_wp_idx >= WPS.len() {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_road_key(1);
                        }
                        self.advance_m35_stage(2);
                    }
                }
            }

            // Stage 2: Roam Rural Northern Song Village `杏花桑麻村` — farmers, millstone, silk loom & well refill!
            2 => {
                caption = "三 · 杏花桑麻村 · 北宋农庄晒谷、桑蚕织造与古井充囊";
                zoom = 0.96;
                controller_badge = Some("1× 乡村慢游 · 发现【杏花桑麻村】· V 键古井灌满水囊 (4/4)");
                match self.m35_wp_idx {
                    0 => {
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, -14_200, 62_800);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if w.player.x_mm <= -10_500 {
                            keyframe_name = self.claim_road_key(2);
                        }
                        if dist_mm(w, -14_200, 62_800) <= 950 || self.m35_wp_frames >= 28 {
                            self.m35_wp_idx = 1;
                            self.m35_wp_frames = 0;
                        }
                    }
                    1 => {
                        // Dismount cleanly east of communal StoneWell rim (-15.8, 62.4), refill waterskin (`KeyV`), admire village life!
                        sim_speed_mult = 1;
                        if self.m35_wp_frames == 1 && w.player.mounted_horse_idx.is_some() {
                            intent.toggle_mount = true;
                        }
                        if dist_mm(w, -14_100, 62_400) > 450 {
                            let (mx, mz) = steer_full(w, -14_100, 62_400);
                            intent.move_x = mx;
                            intent.move_z = mz;
                        }
                        if (10..=22).contains(&self.m35_wp_frames)
                            && self.m35_wp_frames.is_multiple_of(4)
                        {
                            intent.interact_pressed = true;
                        }
                        if self.m35_wp_frames == 18 {
                            keyframe_name = self.claim_road_key(3);
                        }
                        if self.m35_wp_frames >= 32 {
                            if keyframe_name.is_none() {
                                keyframe_name = self.claim_road_key(3);
                            }
                            self.m35_wp_idx = 2;
                            self.m35_wp_frames = 0;
                        }
                    }
                    2 => {
                        // Remount horse & ride back east onto the Imperial Post-Road
                        sim_speed_mult = 1;
                        if w.player.mounted_horse_idx.is_none()
                            && self.m35_wp_frames.is_multiple_of(3)
                        {
                            intent.toggle_mount = true;
                        }
                        if w.player.mounted_horse_idx.is_some() || self.m35_wp_frames >= 10 {
                            self.m35_wp_idx = 3;
                            self.m35_wp_frames = 0;
                        }
                    }
                    _ => {
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, 0, 63_200);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if dist_mm(w, 0, 63_200) <= 900 || self.m35_wp_frames >= 28 {
                            self.advance_m35_stage(3);
                        }
                    }
                }
            }

            // Stage 3: Post-Road Ride to `十里长亭 · 官道茶棚` — drink hot tea, chat with scholar-tourists & learn hidden crypt rumor!
            3 => {
                caption = "四 · 十里长亭茶棚 · 饮茶解乏会文士游人、获姑苏秘墓传闻";
                zoom = 0.96;
                controller_badge =
                    Some("1× 驿亭歇脚 · V 键饮热茶恢复精力心神 · 获取【姑苏寒渊水墓】传闻");
                match self.m35_wp_idx {
                    0 => {
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, 600, 77_600);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if dist_mm(w, 600, 77_600) <= 950 || self.m35_wp_frames >= 26 {
                            self.m35_wp_idx = 1;
                            self.m35_wp_frames = 0;
                        }
                    }
                    1 => {
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, 8_400, 78_600);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if w.player.x_mm >= 5_800 {
                            keyframe_name = self.claim_road_key(4);
                        }
                        if dist_mm(w, 8_400, 78_600) <= 900 || self.m35_wp_frames >= 22 {
                            self.m35_wp_idx = 2;
                            self.m35_wp_frames = 0;
                        }
                    }
                    2 => {
                        // Dismount under tea-shed eaves, rest & drink hot tea (`KeyV`), hear Hidden Crypt Rumor!
                        sim_speed_mult = 1;
                        if self.m35_wp_frames == 1 && w.player.mounted_horse_idx.is_some() {
                            intent.toggle_mount = true;
                        }
                        let (mx, mz) = steer_full(w, 10_600, 79_000);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if (10..=22).contains(&self.m35_wp_frames)
                            && self.m35_wp_frames.is_multiple_of(4)
                        {
                            intent.interact_pressed = true;
                        }
                        if self.m35_wp_frames == 18 {
                            keyframe_name = self.claim_road_key(5);
                        }
                        if self.m35_wp_frames >= 32 {
                            if keyframe_name.is_none() {
                                keyframe_name = self.claim_road_key(5);
                            }
                            self.m35_wp_idx = 3;
                            self.m35_wp_frames = 0;
                        }
                    }
                    3 => {
                        sim_speed_mult = 1;
                        if w.player.mounted_horse_idx.is_none()
                            && self.m35_wp_frames.is_multiple_of(3)
                        {
                            intent.toggle_mount = true;
                        }
                        if w.player.mounted_horse_idx.is_some() || self.m35_wp_frames >= 10 {
                            self.m35_wp_idx = 4;
                            self.m35_wp_frames = 0;
                        }
                    }
                    _ => {
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, 0, 82_200);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if dist_mm(w, 0, 82_200) <= 950 || self.m35_wp_frames >= 22 {
                            self.advance_m35_stage(4);
                        }
                    }
                }
            }

            // Stage 4: `翠溪石桥 · 生态画廊` — Stoneshard `望气寻踪` Tracker Sense, Sika Deer, Red-Crowned Cranes & Stone Arch Bridge!
            4 => {
                caption = "五 · 翠溪石桥生态画廊 · 望气寻踪探鹿鹤灵药、踏石桥越清溪";
                zoom = 1.06;
                controller_badge = Some("1× 山水生态漫游 · F8【望气寻踪】侦察野鹿丹顶鹤与路畔灵芝");
                match self.m35_wp_idx {
                    0 => {
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, -4_800, 90_600);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if dist_mm(w, -4_800, 90_600) <= 1_000 || self.m35_wp_frames >= 22 {
                            self.m35_wp_idx = 1;
                            self.m35_wp_frames = 0;
                        }
                    }
                    1 => {
                        // Trigger Stoneshard `望气寻踪` Tracker Sense + forage roadside wild Ganoderma!
                        sim_speed_mult = 1;
                        if self.m35_wp_frames == 2 {
                            intent.scout_pressed = true;
                        }
                        let (mx, mz) = steer_full(w, -7_200, 90_600);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if self.m35_wp_frames == 14 || self.m35_wp_frames == 18 {
                            intent.interact_pressed = true;
                        }
                        if self.m35_wp_frames == 12 {
                            keyframe_name = self.claim_road_key(6);
                        }
                        if self.m35_wp_frames >= 24 {
                            if keyframe_name.is_none() {
                                keyframe_name = self.claim_road_key(6);
                            }
                            self.m35_wp_idx = 2;
                            self.m35_wp_frames = 0;
                        }
                    }
                    2 => {
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_full(w, 0, 91_200);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if dist_mm(w, 0, 91_200) <= 850 || self.m35_wp_frames >= 18 {
                            self.m35_wp_idx = 3;
                            self.m35_wp_frames = 0;
                        }
                    }
                    _ => {
                        // Ride gracefully across carved `翠溪石桥` Stone Arch Highway Bridge!
                        sim_speed_mult = 1;
                        let (mx, mz) = steer_full(w, 0, 100_200);
                        intent.move_x = mx;
                        intent.move_z = mz;
                        if w.player.z_mm >= 94_800 {
                            keyframe_name = self.claim_road_key(7);
                        }
                        if dist_mm(w, 0, 100_200) <= 950 || self.m35_wp_frames >= 32 {
                            if keyframe_name.is_none() {
                                keyframe_name = self.claim_road_key(7);
                            }
                            self.advance_m35_stage(5);
                        }
                    }
                }
            }

            // Stage 5: Dynamic Roadside Encounter — Rescue Ambushed `威远镖局银镖车` from 3 Highwaymen (`1×` R3-locked combat)!
            5 => {
                caption = "六 · 官道劫镖奇遇 · R3 锁敌击退绿林匪众、解围威远镖车";
                zoom = 0.90;
                sim_speed_mult = 1;
                lock_on_target = true;
                controller_badge = Some("1× 驿路突发奇遇 [R3 锁敌] · 击退剪径匪徒护送威远镖车续行");
                if sf == 0 && w.player.mounted_horse_idx.is_some() {
                    intent.toggle_mount = true;
                }
                if !w.open_road.ambush_resolved {
                    if let Some((tx, tz, _)) = w.nearest_combat_target_mm(16_000)
                        && dist_mm(w, tx, tz) > 2_800
                    {
                        let (mx, mz) = steer_full(w, tx, tz);
                        intent.move_x = mx;
                        intent.move_z = mz;
                    }
                    if sf == 6 {
                        intent.select_page_and_slot = Some((0, 1));
                    }
                    if (8..18).contains(&sf) {
                        intent.trigger_held = true;
                    }
                    if sf == 24 {
                        intent.select_page_and_slot = Some((1, 0)); // 焚天业火燎原斩!
                    }
                    if (26..40).contains(&sf) {
                        intent.trigger_held = true;
                    }
                    if sf == 42 {
                        keyframe_name = self.claim_road_key(8);
                    }
                    if sf == 48 {
                        intent.select_page_and_slot = Some((1, 2)); // 紫霄天雷九重劫!
                    }
                    if (50..62).contains(&sf) || (sf >= 66 && sf % 12 < 8) {
                        intent.trigger_held = true;
                    }
                    if sf >= 82 {
                        self.advance_m35_stage(6);
                    }
                } else {
                    if self.m35_wp_idx == 0 {
                        self.m35_wp_idx = 1;
                        self.m35_wp_frames = 0;
                    }
                    // Celebrate rescue victory banner as Coach 2 resumes rolling south, then remount!
                    if keyframe_name.is_none() {
                        keyframe_name = self.claim_road_key(8);
                    }
                    if self.m35_wp_frames == 8 {
                        keyframe_name = self.claim_road_key(9);
                    }
                    if w.player.mounted_horse_idx.is_none()
                        && self.m35_wp_frames >= 12
                        && self.m35_wp_frames.is_multiple_of(3)
                    {
                        intent.toggle_mount = true;
                    }
                    if (w.player.mounted_horse_idx.is_some() && self.m35_wp_frames >= 18)
                        || self.m35_wp_frames >= 28
                    {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_road_key(9);
                        }
                        self.advance_m35_stage(6);
                    }
                }
            }

            // Stage 6: Seamless 3× Ride Across `姑苏界碑` Into 2nd Full Jiangnan City (`姑苏桃花坞 · 醉仙楼坊`)!
            6 => {
                caption = "七 · 无缝抵江南名镇 · 过姑苏界碑入醉仙楼彩灯花街";
                zoom = 1.08;
                sim_speed_mult = 3;
                controller_badge = Some("3× 跨城无缝漫游 · 青州官道 → 姑苏界碑 → 醉仙楼坊彩灯商街");
                const WPS: [(i32, i32, u32); 5] = [
                    (0, 115_200, 18),       // `姑苏界碑 · 桃花坞` stele!
                    (0, 124_200, 16),       // Enter Suzhou North Plaza
                    (-15_000, 125_200, 22), // Turn onto 7 m-wide Suzhou West Lantern Avenue
                    (-15_000, 148_000, 28), // Between 锦绣百货坊 & 3-tier 醉仙楼!
                    (-15_000, 166_000, 24), // Suzhou South Waterfront Plaza
                ];
                let wp = WPS[self.m35_wp_idx.min(WPS.len() - 1)];
                let (mx, mz) = steer_full(w, wp.0, wp.1);
                intent.move_x = mx;
                intent.move_z = mz;
                if w.player.z_mm >= 113_600 {
                    keyframe_name = self.claim_road_key(10);
                }
                if w.player.z_mm >= 143_000 {
                    keyframe_name = self.claim_road_key(11);
                }
                if dist_mm(w, wp.0, wp.1) <= 980 || self.m35_wp_frames >= wp.2 {
                    self.m35_wp_idx += 1;
                    self.m35_wp_frames = 0;
                    if self.m35_wp_idx >= WPS.len() {
                        if keyframe_name.is_none() {
                            keyframe_name = self.claim_road_key(11);
                        }
                        self.advance_m35_stage(7);
                    }
                }
            }

            // Stage 7: Veer Off-Road Through Suzhou West Orchards -> `望气寻踪` -> Discover & Enter Hidden `姑苏水下古墓`!
            7 => {
                caption = "八 · 荒野寻幽探秘 · 循传闻入古柏桃林发现隐秘寒渊水墓";
                zoom = 0.96;
                controller_badge =
                    Some("2× 荒野探幽 · F8 望气寻踪识破古柏秘径 → V 键无缝潜入寒渊水墓");
                if w.active_tomb.active_inside {
                    self.advance_m35_stage(8);
                } else {
                    match self.m35_wp_idx {
                        0 => {
                            sim_speed_mult = 2;
                            let (mx, mz) = steer_full(w, -15_000, 175_800);
                            intent.move_x = mx;
                            intent.move_z = mz;
                            if dist_mm(w, -15_000, 175_800) <= 950 || self.m35_wp_frames >= 18 {
                                self.m35_wp_idx = 1;
                                self.m35_wp_frames = 0;
                            }
                        }
                        1 => {
                            // Pass Hermit Monk 慧明 & trigger `望气寻踪` revealing the hidden crypt!
                            sim_speed_mult = 2;
                            let (mx, mz) = steer_full(w, -27_400, 176_200);
                            intent.move_x = mx;
                            intent.move_z = mz;
                            if w.player.x_mm <= -24_000
                                && w.open_road.survival.scout_pulse_ticks == 0
                            {
                                intent.scout_pressed = true;
                            }
                            if w.player.x_mm <= -25_200 {
                                keyframe_name = self.claim_road_key(12);
                            }
                            if dist_mm(w, -27_400, 176_200) <= 1_000 || self.m35_wp_frames >= 24 {
                                self.m35_wp_idx = 2;
                                self.m35_wp_frames = 0;
                            }
                        }
                        _ => {
                            // Ride up to Hidden Suzhou Water Crypt Archway (-34.5, 184.5), dismount & descend!
                            sim_speed_mult = if dist_mm(w, -34_500, 184_500) < 4_200 {
                                1
                            } else {
                                2
                            };
                            if dist_mm(w, -34_500, 184_500) < 3_600
                                && w.player.mounted_horse_idx.is_some()
                            {
                                intent.toggle_mount = true;
                            }
                            let (mx, mz) = steer_full(w, -34_500, 183_000);
                            intent.move_x = mx;
                            intent.move_z = mz;
                            if dist_mm(w, -34_500, 184_500) <= 4_200 {
                                keyframe_name = self.claim_road_key(13);
                            }
                            if dist_mm(w, -34_500, 184_500) <= 3_400
                                && self.m35_wp_frames >= 10
                                && self.m35_wp_frames.is_multiple_of(3)
                            {
                                intent.interact_pressed = true;
                            }
                        }
                    }
                }
            }

            // Stage 8: Inside Hidden `姑苏水下古墓 · 寒渊地宫` + Final Artistic Song Cartographic Worldview Map (`舆图大观`)!
            _ => {
                sim_speed_mult = 1;
                if sf < 34 && f < 1044 {
                    caption = "九 · 隐秘地宫现世 · 姑苏寒渊水墓玄关与冷光穹顶";
                    zoom = 1.02;
                    controller_badge =
                        Some("1× 开放世界直入隐秘地宫 · 姑苏寒渊水墓 (-18.0 m) · 零瞬移衔接");
                    let oz = w.active_tomb.layout.origin_z_mm;
                    let (mx, mz) = steer_full(w, 0, oz - 12_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if sf == 18 {
                        keyframe_name = self.claim_road_key(14);
                    }
                } else {
                    caption = "十 · 大宋舆图大观 · 全程零瞬移 185m 城村官道秘境总览";
                    zoom = 1.08;
                    controller_badge =
                        Some("青绿山水大宋舆图 · 探索发现已记入图志 · 全程零瞬移零旋镜完结");
                    world_map_view = Some((1.0, [0.0, 92.0], 8));
                    if sf >= 42 || f >= 1054 {
                        keyframe_name = self.claim_road_key(15);
                    }
                }
            }
        }

        // Guarantee all 16 keyframes exist cleanly even under minor physics timing jitter
        if keyframe_name.is_none()
            && f >= 1062
            && let Some(missing) = self.m35_key_emitted.iter().position(|&done| !done)
        {
            keyframe_name = self.claim_road_key(missing);
        }

        ShowcaseStep {
            intent,
            caption,
            target_zoom: zoom,
            target_orbit_rad: 0.0, // Strict zero-spin steady camera across ALL 1,080 frames!
            time_of_day,
            day_number,
            camera_focus_override: None,
            teleport_mm: None, // Strict zero-teleport uncut open-world road-trip!
            teleport_floor: None,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage: false,
            world_map_view,
            keyframe_name,
            sim_speed_mult,
            archviz_mode: false,
            lock_on_target,
            cg_plate: None,
            controller_badge,
            archviz_pose: None,
        }
    }
}

/// M37 World-Engine Overhaul Showcase (`1,080` frames = `36.0 s @ 30 fps`, `16` keyframes `eng_00`..`eng_15`).
/// Showcases all 7 adapted `bevy-survival-lab` `v16-v21b` world-engine pillars inside Jianghu:
/// 1) DepthPrepass Beer-Lambert refracted Song water, 2) Simplex Hex-Tile + POM + 3D Dipping Strata terrain,
/// 3) Box-Projected Parallax Song Lattice Windows, 4) Rayleigh+Mie FBM Cumulus Sky Dome,
/// 5) Two-Point Eye-Level `ArchVizPerspective` camera + full-height timber-beam Song ceilings,
/// 6) Async Ring 2 (`96 m`) & Ring 3 (`384 m`) Distant Terrain Clipmaps (24 km compressed Song continent),
/// 7) GPU-Instanced 3-Tier VAT Song Crowd (`3,200+` live citizens in `<= 8` batches) + Stormveil SpatialGraph.
#[allow(clippy::too_many_lines)]
fn eval_world_engine_m37_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let caption: &'static str;
    let mut target_zoom = 1.05f32;
    let target_orbit_rad = 0.0f32;
    let mut time_of_day = 0.14f32;
    let mut teleport_mm: Option<(i32, i32)> = None;
    let mut ensure_full_rage = false;
    let mut archviz_mode = false;
    let mut archviz_pose: Option<ArchVizPose> = None;
    let controller_badge: Option<&'static str>;
    let mut camera_focus_override: Option<[f32; 2]> = None;

    if f < 75 {
        // Act 1A: Qinghe Canal Promenade Ortho — DepthPrepass Beer-Lambert jade water + GPU VAT crowd + parallax windows
        caption = "一 · 清河水韵 · 物理水深折射与千人 GPU-VAT 宋民";
        controller_badge = Some("M37 引擎 · DepthPrepass 折射水体 + GPU-VAT 群体实例化");
        target_zoom = 1.18;
        if f == 0 {
            teleport_mm = Some((-5_200, 8_200));
        }
        let (mx, mz) = steer_to(w, 3_200, 8_200);
        intent.move_x = mx;
        intent.move_z = mz;
    } else if f < 150 {
        // Act 1B: Unobstructed Open Canal Quay ArchVizPerspective (zero willow branches — crisp water, boats, Hongqiao & cumulus sky!)
        caption = "二 · 运河平视 · 瑞利米氏云穹与宋式视差窗格";
        controller_badge = Some("F10 ArchViz 两点透视 · 26mm 广角 + 瑞利积云穹顶");
        archviz_mode = true;
        let t = (f - 75) as f32 / 75.0;
        let eye_x = -2.2 + t * 5.2;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [eye_x, 3.15, 16.0],
            look_target: [eye_x + 24.0, 2.75, 11.2],
            fov_deg: 48.0,
        });
    } else if f < 235 {
        // Act 2A: Real-Estate Two-Point Eye-Level ArchViz INSIDE Open Central Hall of 清河酒楼 1F (clear of stairwell partitions!)
        caption = "三 · 酒楼实景验房 · 26mm 两点透视与满高梁架藻井";
        controller_badge = Some("ArchViz 实景内观 · 1.55m 视高 · 0° 垂线 · 满高墙与宋式椽梁");
        archviz_mode = true;
        if f == 150 {
            teleport_mm = Some((-5_500, -5_500));
        }
        let t = (f - 150) as f32 / 85.0;
        let eye_x = -0.8 - t * 2.4;
        let eye_z = -2.4 - t * 1.2;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [eye_x, 1.58, eye_z],
            look_target: [-10.2, 1.62, -9.6],
            fov_deg: 48.0,
        });
    } else if f < 310 {
        // Act 2B: Qinghe Hongqiao Wide ArchViz Panorama framing town + bustling GPU VAT crowd + northern mountains
        caption = "四 · 清河远眺 · 异步 Ring2/3 远山地形剪裁图";
        controller_badge = Some("Ring 2 (96m) + Ring 3 (384m) 异步地形流式远景 · 无缝拼接");
        let t = (f - 235) as f32 / 75.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-18.0 + t * 6.0, 7.2, 34.0],
            look_target: [4.0, 4.5, -48.0],
            fov_deg: 50.0,
        });
    } else if f < 395 {
        // Act 3A: Suzhou 醉仙楼坊 Grand Pavilion ArchViz Monumental Shot (lions, lanterns, sky dome, Jiangnan karst horizon)
        caption = "五 · 姑苏醉仙楼 · 飞檐楼阁与江南喀斯特天际线";
        controller_badge = Some("姑苏桃花坞 · 瑞利云穹 + 视差窗格 + 江南远山");
        if f == 310 {
            intent.travel_region = Some(8);
        }
        if f == 312 {
            teleport_mm = Some((0, 162_000));
        }
        let t = (f - 310) as f32 / 85.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-7.5 + t * 15.0, 2.8, 173.5],
            look_target: [0.0, 4.8, 136.0],
            fov_deg: 48.0,
        });
    } else if f < 470 {
        // Act 3B: Real-Estate Two-Point ArchViz INSIDE 姑苏 · 醉仙楼 1F Grand Banquet Hall
        caption = "六 · 醉仙楼大堂 · 两点透视室内实景与暖光椽顶";
        controller_badge = Some("ArchViz 实景内观 · 醉仙楼一层 · 满高墙柱与垂挂宫灯");
        archviz_mode = true;
        if f == 395 {
            teleport_mm = Some((0, 141_000));
        }
        let t = (f - 395) as f32 / 75.0;
        let eye_x = -8.6 + t * 4.4;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [eye_x, 1.60, 145.6],
            look_target: [9.0, 1.60, 134.2],
            fov_deg: 46.0,
        });
    } else if f < 560 {
        // Act 4A: Qilian Desert & Canglang River Gorge (Hex-Tiling + POM + 3D Dipping Strata + Depth-Refracted River!)
        caption = "七 · 祁连大漠 · 六角无拼缝 Hex-Tile + POM 与 3D 倾斜岩层";
        controller_badge = Some("terrain_geo.wesl · Simplex Hex-Tiling + POM + 3D 岩层");
        time_of_day = 0.24;
        if f == 470 {
            intent.travel_region = Some(7);
        }
        if f == 472 {
            teleport_mm = Some((172_000, -96_000));
        }
        let t = (f - 470) as f32 / 90.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [148.0 + t * 14.0, 15.5, -62.0 - t * 8.0],
            look_target: [194.0, 9.0, -134.0],
            fov_deg: 52.0,
        });
    } else if f < 645 {
        // Act 4B: Qilian Alpine Summit & Crescent Oasis Horizon extending seamlessly across 2 km Ring 2/3 Mountains!
        caption = "八 · 沧浪雪峰 · 24公里压缩大宋大陆雪线与远山流式视界";
        controller_badge = Some("Macro-PCG 地质主脊 · 异步 Ring 2/3 跨公里雪峰连脉");
        time_of_day = 0.30;
        let t = (f - 560) as f32 / 85.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [192.0 - t * 12.0, 22.0, -76.0],
            look_target: [152.0, 16.0, -260.0],
            fov_deg: 52.0,
        });
    } else if f < 735 {
        // Act 5A: Windcliff Peak Castle Acropolis (`听风悬城 · 镇岳天堡`) Hero Low-Angle ArchViz Vista (SpatialGraph 12Z/16E)
        caption = "九 · 听风镇岳天堡 · 史东薇尔级 12 区 16 边立体拓扑雄关";
        controller_badge = Some("Stormveil SpatialGraph · 12区/16边单向捷径与中庭回廊");
        time_of_day = 0.36;
        if f == 645 {
            intent.travel_region = Some(6);
        }
        if f == 647 {
            teleport_mm = Some((-124_000, -102_000));
        }
        let t = (f - 645) as f32 / 90.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-104.0 - t * 14.0, 14.8, -80.0],
            look_target: [-124.0, 13.5, -148.0],
            fov_deg: 50.0,
        });
    } else if f < 815 {
        // Act 5B: Windcliff Ortho Gameplay Traverse along Battlements & Peak Summit
        caption = "十 · 悬城马道 · 正交战术视角无缝切换与实时战技";
        controller_badge = Some("正交战术 ↔ ArchViz 实时无缝切换 · 零卡顿");
        time_of_day = 0.38;
        target_zoom = 1.15;
        if f == 735 {
            teleport_mm = Some((-124_000, -126_000));
        }
        if f == 760 {
            intent.cast_menpai_skill = Some(1); // Feilong Zaitian twin orbiting dragons
        }
        let (mx, mz) = steer_to(w, -124_000, -134_000);
        intent.move_x = mx;
        intent.move_z = mz;
    } else if f < 915 {
        // Act 6: Open-Road Ecological Creek Bridge (`翠溪石桥`) with Rolling Coaches, Deer, Cranes & Distant Horizon!
        caption = "十一 · 翠溪官道 · 车马商队、梅花鹿鹤与远山官道画廊";
        controller_badge = Some("M36 开放官道 × M37 世界引擎 · 商车、水体、云穹共生");
        time_of_day = 0.44;
        if f == 815 {
            intent.travel_region = Some(0);
        }
        if f == 817 {
            teleport_mm = Some((-12_000, 102_000));
        }
        if f == 820 && w.player.mounted_horse_idx.is_none() {
            intent.toggle_mount = true;
        }
        let (mx, mz) = steer_to(w, -10_000, 108_000);
        intent.move_x = mx;
        intent.move_z = mz;
        if f >= 855 {
            let t = (f - 855) as f32 / 60.0;
            archviz_pose = Some(ArchVizPose {
                eye_pos: [-20.5 + t * 5.0, 3.2, 96.5],
                look_target: [6.0, 1.8, 114.0],
                fov_deg: 50.0,
            });
        } else {
            target_zoom = 1.02;
        }
    } else if f < 1005 {
        // Act 7A: Qinghe Lantern Dusk — Glowing Box-Projected Parallax Song Lattice Windows + Gaibang Tianxia Wugou Climax!
        caption = "十二 · 暮色华灯 · 万家烛火视差窗与丐帮天下无狗";
        controller_badge = Some("暮色时辰驱动 · song_lattice_window.wesl 万家灯火 + 神龙绝学");
        time_of_day = 0.86;
        target_zoom = 1.12;
        ensure_full_rage = true;
        if f == 915 {
            if w.player.mounted_horse_idx.is_some() {
                intent.toggle_mount = true;
            }
            teleport_mm = Some((-2_000, 9_500));
        }
        if f == 942 {
            intent.cast_menpai_skill = Some(0); // Gaibang Tianxia Wugou emerald-gold Spirit Dragons!
        }
        camera_focus_override = Some([-1.5, 11.0]);
    } else {
        // Act 7B: Golden-Dusk ArchViz Waterfront Grand Finale — Clean Unobstructed Canal & Hongqiao Reflections + Candlelit Parallax Windows + Dusk Cloud Dome!
        caption = "十三 · 大宋千载 · 水墨云穹、千人市井与百业长卷终章";
        controller_badge = Some("M37 世界引擎全量落地 · 10群体零异常 · 100k 确定性底座");
        time_of_day = 0.78;
        let t = (f - 1005) as f32 / 75.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [12.5 - t * 8.0, 4.2, 16.8],
            look_target: [-14.0, 3.0, -3.5],
            fov_deg: 50.0,
        });
    }

    let keyframe_name = match f {
        28 => Some("eng_00.png".into()),
        112 => Some("eng_01.png".into()),
        186 => Some("eng_02.png".into()),
        222 => Some("eng_03.png".into()),
        278 => Some("eng_04.png".into()),
        358 => Some("eng_05.png".into()),
        436 => Some("eng_06.png".into()),
        520 => Some("eng_07.png".into()),
        608 => Some("eng_08.png".into()),
        696 => Some("eng_09.png".into()),
        782 => Some("eng_10.png".into()),
        844 => Some("eng_11.png".into()),
        892 => Some("eng_12.png".into()),
        960 => Some("eng_13.png".into()),
        992 => Some("eng_14.png".into()),
        1060 => Some("eng_15.png".into()),
        _ => None,
    };

    ShowcaseStep {
        intent,
        caption,
        target_zoom,
        target_orbit_rad,
        time_of_day,
        day_number: 1,
        camera_focus_override,
        teleport_mm,
        teleport_floor: None,
        drawer_open: false,
        drawer_tab: None,
        ensure_full_rage,
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode,
        lock_on_target: false,
        cg_plate: None,
        controller_badge,
        archviz_pose,
    }
}

/// M38 Flagship 36-second (`1,080` frames @ `30 fps`, Full HD `1920×1080`) Showcase:
///   Act 1 (`0..150`)   — Close-up Portrait & Full-Body of HM08 27-Joint + 10-FACS Hero (*Xingzhe*)
///                        in live Greeting/Smile FACS -> Martial Sword Kata (`BrowFurrow + SneerAngry`)
///   Act 2 (`150..290`) — Living 6-Somatotype Northern Song Cast (`162.5 cm -> 191 cm`) in Qinghe Plaza
///                        + Upgraded Anatomical HM08 GPU-VAT Crowd (`1,311+` citizens in `3` draw calls)
///   Act 3 (`290..430`) — Seamless ZERO-TELEPORT Horseback Ride South across the `z = 248 m` Hero Hub
///                        seam onto live Ring 0/1 (`24 m`) streamed `24 km × 24 km` Song Countryside!
///   Act 4 (`430..560`) — Regional Hero Stamp `翠屏茶寮` (`12 m, 312 m`): Wayside Tea-Shed + HM08 Travelers
///   Act 5 (`560..700`) — Regional Hero Stamp `杏花岗村` (`336 m, 24 m`): Streamed Song Rural Village
///   Act 6 (`700..830`) — Regional Hero Stamp `青城古墓入口` (`396 m, -144 m`): Hidden Tomb Portal & Warlord
///   Act 7 (`830..960`) — HM08 Hero vs. Towering `191 cm` HM08 Warlord Boss + *Tianxia Wugou* Dragons
///   Act 8 (`960..1080`) — Golden-Dusk Panoramic Finale (`Qinghe Hub + HM08 VAT + 24 km Song Horizon`)
fn eval_continent_characters_m38_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let caption;
    let mut target_zoom = 1.15f32;
    let target_orbit_rad = 0.0f32;
    let time_of_day;
    let mut camera_focus_override: Option<[f32; 2]> = None;
    let mut teleport_mm: Option<(i32, i32)> = None;
    let mut ensure_full_rage = false;
    let controller_badge;
    let mut archviz_pose: Option<ArchVizPose> = None;
    let mut drawer_open = false;
    let mut drawer_tab: Option<u8> = None;

    let px = w.player.x_mm as f32 * 0.001;
    let pz = w.player.z_mm as f32 * 0.001;
    let py = w
        .scene
        .terrain_height_at(w.player.x_mm, w.player.z_mm, 30_000)
        .0 as f32
        * 0.001;

    if f < 150 {
        // Act 1: Sunlit unobstructed close-up portrait -> full-body martial kata of HM08 27-joint + 10-FACS Hero!
        // Placed on open sunlit Hongqiao North Stone Apron (`-5.5 m, 6.5 m`) facing SW straight into bright sun!
        time_of_day = 0.28;
        if f == 0 {
            teleport_mm = Some((-5_500, 6_500));
        }
        intent.aim_x = -650;
        intent.aim_z = 760;
        if f < 84 {
            caption = "一 · 北宋考据行者 · 交领右衽宋锦暗纹、蹀躞带玉佩与 10-FACS 面容";
            controller_badge = Some("历史考据建模 · 27关节 + 10-FACS + 东亚深眸 + 宋锦暗纹法线");
            // Keep hero standing upright & smiling proudly at f=64 (`m38_00`), then bow greeting at f=74!
            if f == 74 {
                intent.trigger_activity = Some(jianghu_core::ActivityKind::Greeting as u8);
            }
            let t = f as f32 / 84.0;
            archviz_pose = Some(ArchVizPose {
                eye_pos: [px - 1.15 + t * 0.16, py + 1.54, pz + 1.48 - t * 0.18],
                look_target: [px, py + 1.42, pz],
                fov_deg: 36.0,
            });
        } else if f < 122 {
            caption = "二 · 魂献法环双御器 · C² 步态、LB/RB 三页供物与十字御器槽";
            controller_badge = Some("魂献三页切诀 + 法环十字御器 + 行滕武靴 + R_Hand 佩剑");
            if f == 92 {
                intent.trigger_held = true;
            }
            let t = (f - 84) as f32 / 38.0;
            archviz_pose = Some(ArchVizPose {
                eye_pos: [px - 2.35 + t * 0.45, py + 1.46, pz + 2.55 - t * 0.35],
                look_target: [px, py + 1.06, pz],
                fov_deg: 42.0,
            });
        } else {
            caption = "二 · 侠客行卷 · 天龙八部装备三孔灵玉 × 侠客前传水墨卷轴";
            controller_badge = Some("手柄优先 [LB/RB] 切卷 · [十字键] 八器纸娃娃 · [A] 穿戴镶嵌");
            drawer_open = true;
            drawer_tab = Some(0);
            archviz_pose = Some(ArchVizPose {
                eye_pos: [px - 2.0, py + 1.50, pz + 2.25],
                look_target: [px, py + 1.10, pz],
                fov_deg: 42.0,
            });
        }
    } else if f < 290 {
        // Act 2: Unobstructed Hongqiao & Qinghe Stone Promenade — Living 6-Somatotype Historical Song Cast + HM08 VAT Crowd!
        caption = "三 · 清河六体型群像 · 褙子簪花/襕衫东坡巾/短褐围裙/展脚幞头";
        controller_badge = Some("六大解剖体型 (162.5cm→191cm) + 宋史舆服考据 + HM08 GPU-VAT 群众");
        time_of_day = 0.28;
        let (mx, mz) = steer_to(w, -4_400, 12_500);
        intent.move_x = mx;
        intent.move_z = mz;
        let t = (f - 150) as f32 / 140.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [2.4 - t * 4.4, 3.6, 19.6 - t * 2.8],
            look_target: [-1.0, 1.4, 7.2],
            fov_deg: 48.0,
        });
    } else if f < 430 {
        // Act 3: Seamless ZERO-TELEPORT Horseback Ride OUT of Qinghe South Gate across z = 248 m seam -> Ring 0/1 Continent!
        caption = "四 · 出关策马 · 零加载无缝跨过清河界碑驰入 24 公里大宋流式疆域";
        controller_badge =
            Some("无缝跨界 · z=218m → 312m · Ring 0/1 (24m) + Ring 2/3 实时流式拼接");
        time_of_day = 0.28;
        if f == 290 {
            teleport_mm = Some((0, 218_000));
        }
        if f == 293 && w.player.mounted_horse_idx.is_none() {
            intent.toggle_mount = true;
        }
        let (mx, mz) = steer_to(w, 6_000, 310_000);
        intent.move_x = mx;
        intent.move_z = mz;
        if f < 365 {
            archviz_pose = Some(ArchVizPose {
                eye_pos: [px - 6.5, py + 4.4, pz - 11.5],
                look_target: [px + 1.5, py + 1.8, pz + 16.0],
                fov_deg: 50.0,
            });
        } else {
            archviz_pose = Some(ArchVizPose {
                eye_pos: [px - 10.5, py + 6.2, pz - 14.0],
                look_target: [px + 6.0, py + 2.4, pz + 24.0],
                fov_deg: 52.0,
            });
        }
    } else if f < 560 {
        // Act 4: Regional Hero Stamp `翠屏茶寮 · 南驿外亭` (`12 m, 312 m`) on the streamed continent!
        caption = "五 · 翠屏茶寮 · 流式南驿官道飞檐茶亭、石碑与活态旅商文士";
        controller_badge = Some("区域印章 · stamp.cuiping_teashed · 飞檐茶亭 + HM08 旅人");
        time_of_day = 0.30;
        if f == 430 {
            if w.player.mounted_horse_idx.is_some() {
                intent.toggle_mount = true;
            }
            teleport_mm = Some((7_500, 315_000));
        }
        let t = (f - 430) as f32 / 130.0;
        let ty = w.scene.terrain_height_at(12_000, 312_000, 30_000).0 as f32 * 0.001;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [3.2 + t * 4.5, ty + 3.0, 302.0 + t * 2.5],
            look_target: [12.0, ty + 2.1, 312.0],
            fov_deg: 46.0,
        });
    } else if f < 700 {
        // Act 5: Regional Hero Stamp `杏花岗村 · 东驿桑麻` (`336 m, 24 m`) — Streamed Rural Song Hamlet!
        caption = "六 · 杏花岗村 · 东驿流式北宋农舍、飞檐翘角与桃柳桑麻";
        controller_badge = Some("区域印章 · stamp.xinghuagang_village · 飞檐白墙流式乡村");
        time_of_day = 0.34;
        if f == 560 {
            teleport_mm = Some((334_000, 31_000));
        }
        let t = (f - 560) as f32 / 140.0;
        let vy = w.scene.terrain_height_at(336_000, 24_000, 30_000).0 as f32 * 0.001;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [332.5 + t * 8.0, vy + 3.9, 41.5 - t * 3.5],
            look_target: [336.5, vy + 2.4, 23.0],
            fov_deg: 48.0,
        });
    } else if f < 830 {
        // Act 6: Regional Hero Stamp `青城古墓入口` (`396 m, -144 m`) — Hidden Wilderness Tomb & 191cm Warlord Sentinel!
        caption = "七 · 青城古墓 · 苍松荒岭隐秘地宫石阙与玄甲守陵悍将";
        controller_badge =
            Some("区域印章 · stamp.xuanling_outer_tomb · 隐秘地宫 + 191cm HM08 守将");
        time_of_day = 0.44;
        if f == 700 {
            teleport_mm = Some((394_000, -135_000));
        }
        let t = (f - 700) as f32 / 130.0;
        let gy = w.scene.terrain_height_at(396_000, -144_000, 30_000).0 as f32 * 0.001;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [395.5 + t * 5.2, gy + 3.4, -133.8 - t * 1.6],
            look_target: [396.5, gy + 2.1, -144.5],
            fov_deg: 48.0,
        });
    } else if f < 960 {
        // Act 7: Real-Time Wuxia Boss Clash — 27-Joint HM08 Hero vs. Towering 191 cm HM08 Fortress Warlord!
        caption = "八 · 镇山虎对决 · 27关节行者战 191cm 悍将与丐帮天下无狗";
        controller_badge = Some("实时动作对决 · HM08 主角 × HM08 镇山虎 + 天下无狗神龙特效");
        time_of_day = 0.72;
        ensure_full_rage = true;
        target_zoom = 1.05;
        if f == 830 {
            teleport_mm = Some((62_500, -58_500));
        }
        let (mx, mz) = steer_to(w, 64_000, -61_200);
        intent.move_x = mx;
        intent.move_z = mz;
        intent.aim_x = 400;
        intent.aim_z = -900;
        if f == 868 || f == 912 {
            intent.trigger_held = true;
        }
        if f == 888 {
            intent.cast_menpai_skill = Some(0); // Gaibang Tianxia Wugou dragons!
        }
        if f >= 926 {
            drawer_open = true;
            drawer_tab = Some(5); // Showcase artistic animated `武学·心法` Skill Book + floating skill emblem!
        }
        camera_focus_override = Some([63.5, -60.5]);
    } else {
        // Act 8: Unobstructed Golden-Hour Panoramic Grand Finale (Hongqiao + Qinghe + HM08 VAT Crowd + Streamed Mountains!)
        caption = "九 · 大宋千载 · 2000万宋民定时轮内核、Lisp-AOT 与活态江湖";
        controller_badge = Some("M38 全栈落地 · 定时轮/Lisp-AOT/AVX-512 VBMI+VNNI · 100k→20M");
        time_of_day = 0.64;
        if f == 960 {
            teleport_mm = Some((0, 6_000));
        }
        let t = (f - 960) as f32 / 120.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-16.5 + t * 5.0, 6.2, 34.5],
            look_target: [2.0, 3.6, -24.0],
            fov_deg: 50.0,
        });
    }

    let keyframe_name = match f {
        64 => Some("m38_00.png".into()),
        104 => Some("m38_01.png".into()),
        138 => Some("m38_02.png".into()),
        196 => Some("m38_03.png".into()),
        256 => Some("m38_04.png".into()),
        336 => Some("m38_05.png".into()),
        408 => Some("m38_06.png".into()),
        476 => Some("m38_07.png".into()),
        536 => Some("m38_08.png".into()),
        612 => Some("m38_09.png".into()),
        676 => Some("m38_10.png".into()),
        748 => Some("m38_11.png".into()),
        808 => Some("m38_12.png".into()),
        896 => Some("m38_13.png".into()),
        940 => Some("m38_14.png".into()),
        1045 => Some("m38_15.png".into()),
        _ => None,
    };

    ShowcaseStep {
        intent,
        caption,
        target_zoom,
        target_orbit_rad,
        time_of_day,
        day_number: 1,
        camera_focus_override,
        teleport_mm,
        teleport_floor: None,
        drawer_open,
        drawer_tab,
        ensure_full_rage,
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge,
        archviz_pose,
    }
}

/// M39 Flagship 36-second (`1,080` frames @ `30 fps`, Full HD `1920×1080`) Showcase:
///   Act 1 (`0..150`)   — Exterior Northern Song Literary Street (`清河酒楼` gilt plaque, doorway
///                        couplets, fluttering `樊楼流霞` wine flag, `晓市炊饼摊`, outdoor `蟹酿橙`
///                        feast & fluid non-puppet stride-locked Hero/citizen motion!)
///   Act 2 (`150..290`) — Interior Richness ArchViz inside `清河酒楼 1F 大堂`: `樊楼正店 · 时令水牌`,
///                        `大江东去 / 东坡猪肉颂` hanging calligraphy scroll, indoor plaque & banquet!
///   Act 3 (`290..430`) — *Tianlong Babu* `人物·装备` Menu showcasing live rotating 3D Hero +
///                        `67,108,864+` `ItemDna` Provenance (`传承/材质/雕纹/图谱编号`) & Import/Export Trace!
///   Act 4 (`430..570`) — Brand-new `庖厨·珍馐` Song Gastronomy Menu: live 5-stage cooking of
///                        `蟹酿橙` (Ru Ware) & `建盏七汤点茶` (Hare's-Fur Jian Ware) with `色香味形器`!
///   Act 5 (`570..710`) — `建盏茶坊 · 斗茶雅会` (`建盏七汤点茶`, `荷花酥`, `七汤点茶` banner) &
///                        smooth living-citizen routines + takeout runner carrying `朱漆食盒` across Hongqiao!
///   Act 6 (`710..850`) — Golden-Dusk `州桥夜市` Promenade: glowing snack stalls, charcoal wok,
///                        bamboo steamers, hanging braised geese, copper ice tub (`冰雪冷元子`)!
///   Act 7 (`850..960`) — `行旅·百业` Menu displaying real-world 32-resident diaries, 8 households,
///                        weather, clinic triage & 4-corridor Import/Export Trade Balance!
///   Act 8 (`960..1080`) — Lantern-Lit Qinghe Finale: smooth curved stride + Menpai wuxia skill burst
///                        beside illuminated plaques, couplets, banners & 128-frame HM08 GPU-VAT crowd!
fn eval_living_gastronomy_m39_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let caption;
    let target_zoom = 1.12f32;
    let target_orbit_rad = 0.0f32;
    let time_of_day;
    let mut teleport_mm: Option<(i32, i32)> = None;
    let mut ensure_full_rage = false;
    let controller_badge;
    let archviz_pose: Option<ArchVizPose>;
    let mut drawer_open = false;
    let mut drawer_tab: Option<u8> = None;

    let px = w.player.x_mm as f32 * 0.001;
    let pz = w.player.z_mm as f32 * 0.001;
    let py = w
        .scene
        .terrain_height_at(w.player.x_mm, w.player.z_mm, 30_000)
        .0 as f32
        * 0.001;

    if f < 150 {
        // Act 1: Sunlit Qinghe Main Street — Exterior `清河酒楼` plaque (100% clear below eaves!), couplets, wine flag,
        // `晓市炊饼摊` & smooth stride-locked Hero walking gently without puppet bobbing!
        time_of_day = 0.24;
        caption = "一 · 清明文韵 · 清河酒楼匾额楹联、晓市炊饼摊与去木偶丝滑步态";
        controller_badge =
            Some("M39 流畅步态 · frame_step=1 + 速度锁步 + 零僵硬弹跳 + 室外题匾酒旗");
        if f == 0 {
            teleport_mm = Some((-7_400, 6_800));
        }
        let (mx, mz) = if f < 95 {
            steer_to(w, 6_600, 7_600)
        } else {
            steer_to(w, 9_200, 7_200)
        };
        intent.move_x = mx;
        intent.move_z = mz;
        let t = f as f32 / 150.0;
        if f < 86 {
            // Clean elevated street sightline over cauldron framing full `清河酒楼` gilt plaque + crimson couplets + wine flag + Hero!
            archviz_pose = Some(ArchVizPose {
                eye_pos: [-5.6 + t * 4.0, 2.62, 10.4 - t * 0.8],
                look_target: [-3.9 + t * 2.2, 2.02, 0.8],
                fov_deg: 46.0,
            });
        } else {
            // Unobstructed roadway sightline framing `晓市炊饼摊` (`武大炊饼` banner, bamboo steamers, glowing wok & dawn patrons — zero awning clip!)
            let u = (f - 86) as f32 / 64.0;
            archviz_pose = Some(ArchVizPose {
                eye_pos: [6.8 + u * 2.2, 2.18, 9.7 - u * 0.4],
                look_target: [8.4, 1.48, 4.6],
                fov_deg: 46.0,
            });
        }
    } else if f < 290 {
        // Act 2: Inside `清河酒楼 1F 大堂` — Rich Indoor Song Calligraphy (`樊楼正店 · 时令水牌` +
        // `大江东去 / 东坡猪肉颂` Hanging Scroll + Indoor Gilt Plaque + `蟹酿橙 / 东坡焖肉` Feast on real tables!)
        time_of_day = 0.28;
        caption = "二 · 室内文心 · 清河酒楼大堂时令水牌、东坡书画立轴与汝窑蟹酿橙";
        controller_badge =
            Some("室内两点透视 · 樊楼水牌菜目 + 元丰苏轼立轴 + 3D 蟹酿橙/东坡肉宴席");
        if f == 150 {
            teleport_mm = Some((-4_400, -3_200));
        }
        let (mx, mz) = steer_to(w, -4_400, -5_600);
        intent.move_x = mx;
        intent.move_z = mz;
        let t = (f - 150) as f32 / 140.0;
        if f < 225 {
            // Wide clean interior central aisle sightline — frames `清河酒楼` indoor plaque + full `樊楼正店·时令水牌` + Su Dongpo scroll!
            archviz_pose = Some(ArchVizPose {
                eye_pos: [-4.6 + t * 1.4, 1.84, -2.0 - t * 1.0],
                look_target: [-2.4, 1.82, -12.1],
                fov_deg: 52.0,
            });
        } else {
            // Unobstructed close-up of the real east banquet table `(-2.2, -4.8)` with `蟹酿橙` + `东坡焖肉` + `宋嫂鱼羹` & Su Dongpo scroll behind!
            let u = (f - 225) as f32 / 65.0;
            archviz_pose = Some(ArchVizPose {
                eye_pos: [-4.0 + u * 0.5, 1.56, -3.1 - u * 0.3],
                look_target: [-2.1, 1.04, -5.0],
                fov_deg: 44.0,
            });
        }
    } else if f < 430 {
        // Act 3: *Tianlong Babu* `人物·装备` Art Menu with live 3D rotating Hero + `67,108,864+` `ItemDna`
        // Provenance (`传承 / 材质 / 工艺 / 雕纹 / 图谱编号`) & Live Import/Export Supply Chain Trace!
        time_of_day = 0.30;
        caption = "三 · 百万图谱 · 6710万神兵词条 DNA、雕纹传承与市舶丝路物源溯源";
        controller_badge =
            Some("1M+ 图谱引擎 · 67,108,864 非冗余装备 DNA + 市舶司/河西茶马进出口溯源");
        if f == 290 {
            teleport_mm = Some((-5_500, 6_500));
        }
        if f == 315 {
            intent.reforge_slot = Some(0); // Mint a brand-new `67M+` ItemDna weapon live!
        }
        drawer_open = true;
        drawer_tab = Some(0);
        archviz_pose = Some(ArchVizPose {
            eye_pos: [px - 2.2, py + 1.50, pz + 2.4],
            look_target: [px, py + 1.15, pz],
            fov_deg: 44.0,
        });
    } else if f < 570 {
        // Act 4: Brand-New `庖厨·珍馐` Song Gastronomy Workbench + Live 5-Stage Cooking (`蟹酿橙` & `建盏点茶`)!
        time_of_day = 0.34;
        caption = "四 · 神级庖厨 · 36品北宋名菜酒饮点心、五阶火候化学与色香味形器";
        controller_badge =
            Some("庖厨·珍馐 · 选材/刀工/腌酿/火候/盛器 · 《山家清供》《东京梦华录》《大观茶论》");
        if f == 450 {
            intent.cook_song_dish = Some((0, 0)); // Live 5-stage cook: `蟹酿橙` on Ru Ware!
        }
        if f == 510 {
            intent.cook_song_dish = Some((31, 1)); // Live 7-pour Diancha: `建盏七汤点茶`!
        }
        drawer_open = true;
        drawer_tab = Some(6); // `DrawerTab::Gastronomy`!
        archviz_pose = Some(ArchVizPose {
            eye_pos: [px - 2.2, py + 1.50, pz + 2.4],
            look_target: [px, py + 1.15, pz],
            fov_deg: 44.0,
        });
    } else if f < 710 {
        // Act 5: `建盏茶坊 · 斗茶雅会` (`建盏七汤点茶`, `荷花酥`, `建盏茶坊` plaque + `七汤点茶` banner) &
        // Live 32-Resident Real-World Routines + Takeout Runner carrying `朱漆食盒` across `清河虹桥`!
        time_of_day = 0.38;
        caption = "五 · 斗茶民生 · 建盏点茶荷花酥、32位活民昼夜起居与朱漆食盒外卖";
        controller_badge =
            Some("真实民生机制 · 8维生理/家计/天气/诊病/风闻 + 食盒跑堂过虹桥送外卖");
        if f == 570 {
            teleport_mm = Some((12_200, 7_600));
        }
        let (mx, mz) = if f < 640 {
            steer_to(w, 13_800, 7_400)
        } else {
            steer_to(w, -4_200, 12_200)
        };
        intent.move_x = mx;
        intent.move_z = mz;
        if f < 645 {
            // Frame full `建盏茶坊` plaque + `七汤点茶` silk banner + gleaming 3D Jian Ware & blooming `荷花酥`!
            let t = (f - 570) as f32 / 75.0;
            archviz_pose = Some(ArchVizPose {
                eye_pos: [12.5 + t * 2.2, 2.02, 9.9 - t * 1.1],
                look_target: [14.8, 1.56, 4.9],
                fov_deg: 46.0,
            });
        } else {
            // Frame living citizens strolling smoothly across `清河虹桥` + takeout runner with `朱漆食盒`!
            let u = (f - 645) as f32 / 65.0;
            archviz_pose = Some(ArchVizPose {
                eye_pos: [-6.4 + u * 5.8, 3.15, 20.6 - u * 1.8],
                look_target: [-2.2, 1.45, 11.2],
                fov_deg: 48.0,
            });
        }
    } else if f < 850 {
        // Act 6: Golden-Dusk `州桥夜市` Gastronomy Promenade on wide-open willow-free Hongqiao South Plaza!
        // Glowing Snack Stalls, Bamboo Steamers, Cast-Iron Wok, Hanging Braised Geese, Copper Ice-Tub (`冰雪冷元子`) & Live Diners!
        time_of_day = 0.68;
        caption = "六 · 州桥夜市 · 铜箍冰鉴冰雪冷元子、灌浆馒头、五香卤鹅与烟火食客";
        controller_badge = Some("州桥夜市 · 冰窖冬冰保鲜 + 炭炉铁锅竹笼 + 夜市活民消费购膳扣铜钱");
        if f == 710 {
            teleport_mm = Some((-4_400, 20_900));
        }
        let (mx, mz) = steer_to(w, -3_800, 22_900);
        intent.move_x = mx;
        intent.move_z = mz;
        let t = (f - 710) as f32 / 140.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-6.4 + t * 4.4, 2.28, 20.2 + t * 0.4],
            look_target: [-4.2, 1.56, 25.0],
            fov_deg: 48.0,
        });
    } else if f < 960 {
        // Act 7: `行旅·百业` Live Society & 4-Corridor Import/Export Trade Ledger!
        time_of_day = 0.70;
        caption = "七 · 商贸民生 · 明州市舶司/河西茶马进出口顺差与北宋活民手记";
        controller_badge = Some("进出口供应链 · 瓷锦团茶出口换寒铁/和田玉/番舶香料 + 个人生平手记");
        drawer_open = true;
        drawer_tab = Some(4); // `DrawerTab::Life`!
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-4.6, 2.35, 20.4],
            look_target: [-4.2, 1.55, 25.0],
            fov_deg: 48.0,
        });
    } else {
        // Act 8: Lantern-Lit Qinghe Literary & Wuxia Finale — Smooth Curved Stride + *Tianxia Wugou*
        // Dragons beside Illuminated `清河酒楼` Plaques, Couplets, Wine Flag & 128-Frame HM08 VAT Crowd!
        time_of_day = 0.66;
        ensure_full_rage = true;
        caption = "八 · 烟火江湖 · 丝滑轻步御龙诀、千家灯火题匾与十二时辰活态大宋";
        controller_badge =
            Some("M39 全栈落地 · 128帧 HM08 VAT + 丝滑步态 + 百万图谱 + 神级北宋庖厨");
        if f == 960 {
            teleport_mm = Some((-3_600, 8_200));
        }
        let (mx, mz) = steer_to(w, 4_200, 8_400);
        intent.move_x = mx;
        intent.move_z = mz;
        if f == 992 {
            intent.cast_menpai_skill = Some(0); // Emerald-Gold Spirit Dragons framing illuminated Qinghe!
        }
        let t = (f - 960) as f32 / 120.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-11.5 + t * 6.5, 4.4, 18.8 - t * 2.0],
            look_target: [0.5, 2.2, 3.2],
            fov_deg: 50.0,
        });
    }

    let keyframe_name = match f {
        48 => Some("m39_00.png".into()),
        118 => Some("m39_01.png".into()),
        186 => Some("m39_02.png".into()),
        258 => Some("m39_03.png".into()),
        340 => Some("m39_04.png".into()),
        400 => Some("m39_05.png".into()),
        482 => Some("m39_06.png".into()),
        544 => Some("m39_07.png".into()),
        612 => Some("m39_08.png".into()),
        680 => Some("m39_09.png".into()),
        754 => Some("m39_10.png".into()),
        822 => Some("m39_11.png".into()),
        896 => Some("m39_12.png".into()),
        938 => Some("m39_13.png".into()),
        1008 => Some("m39_14.png".into()),
        1056 => Some("m39_15.png".into()),
        _ => None,
    };

    ShowcaseStep {
        intent,
        caption,
        target_zoom,
        target_orbit_rad,
        time_of_day,
        day_number: 1,
        camera_focus_override: None,
        teleport_mm,
        teleport_floor: None,
        drawer_open,
        drawer_tab,
        ensure_full_rage,
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge,
        archviz_pose,
    }
}

/// M40 — Full HD `1920×1080 @ 30 fps` (`1,080` frames / `36.0 s`) Unified 6-Pillar Real-World Survey
/// Consolidation Showcase:
///   Act 1 (`0..180`)   — Real Satellite SRTM/ETOPO z=6 *Qianli Jiangshan* Empire Atlas (`KeyM`):
///                        panning live across Kaifeng (`74m, 23.6万户, 58.5万贯`), Liangzhe Hangzhou
///                        (`16m, 183万户, 104.7万贯`), and Chengdu Basin (`498m, 91.3万户, 59.3万贯`)!
///   Act 2 (`180..320`) — 8th Art-Scroll Tab `实测·志略` (`DrawerTab::Surveys`): 6/6 Survey Pillars
///                        PASS (`100.0/100`), exact primary-source citations & live Yuanfeng economy!
///   Act 3 (`320..460`) — Pillar 5 *Yingzao Fashi* & *Pingjiang Tu* Urban-Architectural Survey:
///                        sunlit `清河酒楼` (11.1 宋尺 storey), twin-archway plaques & `清河虹桥` grid!
///   Act 4 (`460..600`) — Pillar 2 & 3 Real SRTM Continent Spine & Horseback Ride past `翠屏茶寮`
///                        looking across real-DEM-modulated northern mountain horizons & Ring 2/3 LOD!
///   Act 5 (`600..740`) — Pillar 3 & 4 Agro-Climate Terroir + Peng Xinwei Wage-Price Song Tavern:
///                        inside `清河酒楼 1F` (`樊楼正店·时令水牌` prices `12–112文` calibrated to `80文/斗` rice)!
///   Act 6 (`740..880`) — Pillar 6 USGS Spectral PBR & Flora of China Vertical Zonation in Region 8
///                        `祁连大漠 · 沧浪雪峰` (`月牙泉` → river cobbles → broadleaf → conifer → snow peak)!
///   Act 7 (`880..960`) — Regional *Qianli Jiangshan* Topographic Survey Map (`KeyM` Regional View)!
///   Act 8 (`960..1080`)— Lantern-Lit `清河虹桥` & `州桥夜市` Unified Survey Finale + `天下无狗` climax!
#[allow(clippy::too_many_lines)]
fn eval_unified_surveys_m40_showcase(f: u32, w: &SimWorld) -> ShowcaseStep {
    let mut intent = PlayerIntent::default();
    let caption;
    let target_zoom = 1.12f32;
    let target_orbit_rad = 0.0f32;
    let time_of_day;
    let mut teleport_mm: Option<(i32, i32)> = None;
    let mut ensure_full_rage = false;
    let controller_badge;
    let archviz_pose: Option<ArchVizPose>;
    let mut drawer_open = false;
    let mut drawer_tab: Option<u8> = None;
    let mut world_map_view: Option<(f32, [f32; 2], usize)> = None;
    let mut archviz_mode = false;

    if f < 180 {
        // Act 1: Real Satellite SRTM/ETOPO z=6 *Qianli Jiangshan* Northern Song Empire Atlas!
        time_of_day = 0.25;
        caption = "一 · 实测山河 · SRTM 卫星高程中国总图与《元丰九域志》23路户籍商税";
        controller_badge =
            Some("Pillar 1+2 · 30幅真实SRTM z6瓦片 + D8流域水文 + 1080年1588.9万户/885万贯商税");
        if f == 0 {
            teleport_mm = Some((-5_200, 7_200));
        }
        let (sel_c, pan) = if f < 62 {
            (1usize, [25.0, -35.0]) // 开封府界 (`74 m`, `235,599户`, `584,920贯`)
        } else if f < 122 {
            (12usize, [105.0, 45.0]) // 两浙路·杭州 (`16 m`, `1,830,090户`, `1,046,800贯`)
        } else {
            (18usize, [-125.0, 28.0]) // 成都府路 (`498 m`, `913,320户`, `592,800贯`)
        };
        world_map_view = Some((0.54, pan, sel_c));
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-5.4, 2.55, 10.6],
            look_target: [-4.0, 1.95, 1.0],
            fov_deg: 46.0,
        });
    } else if f < 320 {
        // Act 2: Live 8th Art-Scroll Tab `实测·志略` (`DrawerTab::Surveys`) — 6/6 Pillars PASS!
        time_of_day = 0.27;
        caption = "二 · 六维实测志略 · 户籍商税、SRTM、农候、元丰物价、营造法式与USGS光谱";
        controller_badge =
            Some("M40 统一实测引擎 · 6/6 维 100.0分实时校核 + 学术文献溯源 + SHA256校验");
        drawer_open = true;
        drawer_tab = Some(7);
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-5.4, 2.55, 10.6],
            look_target: [-4.0, 1.95, 1.0],
            fov_deg: 46.0,
        });
    } else if f < 460 {
        // Act 3: Pillar 5 *Yingzao Fashi* & *Pingjiang Tu* Urban-Architectural Survey Inspection!
        time_of_day = 0.30;
        archviz_mode = true;
        caption = "三 · 平江营造 · 《平江图》水陆双棋盘与《营造法式》宋尺312mm八等材核验";
        controller_badge =
            Some("Pillar 5 · 宋尺312mm · 八等材严格3:2模数 · 359桥61坊264巷水陆规制");
        if f == 320 {
            teleport_mm = Some((-4_400, 14_200));
        }
        let (mx, mz) = steer_to(w, -4_400, 8_200);
        intent.move_x = mx;
        intent.move_z = mz;
        let t = (f - 320) as f32 / 140.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-9.8 + t * 7.8, 3.65, 20.6 - t * 2.2],
            look_target: [-3.4 + t * 2.5, 2.05, 3.6],
            fov_deg: 48.0,
        });
    } else if f < 600 {
        // Act 4: Pillar 2 Real SRTM-Modulated 24 km Continent Vista & Imperial Post-Road Ride!
        time_of_day = 0.34;
        caption = "四 · 实测大陆脊 · SRTM 三级阶梯调制 24km 官道流式大陆与远景山脉";
        controller_badge =
            Some("Pillar 2 · 实测SRTM高程无损融入24km大陆 + Ring 2/3 远景地形 + 零接缝流式官道");
        if f == 460 {
            teleport_mm = Some((12_000, 298_000));
        }
        let (mx, mz) = steer_to(w, 12_000, 326_000);
        intent.move_x = mx;
        intent.move_z = mz;
        let t = (f - 460) as f32 / 140.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [3.2 + t * 12.0, 4.8 + t * 1.4, 292.0 + t * 24.0],
            look_target: [14.0, 2.4, 336.0],
            fov_deg: 50.0,
        });
    } else if f < 740 {
        // Act 5: Pillar 3 & 4 Agro-Climate Terroir + Peng Xinwei Wage-Price Living Song Tavern!
        time_of_day = 0.38;
        caption = "五 · 农候物价 · 宋代暖期(+0.4°C)物产与元丰斗米80文/和雇百文实景酒肆";
        controller_badge =
            Some("Pillar 3+4 · WorldClim农候产率 + 斗米60-110文/日薪100-200文 + 户均4.8口生命表");
        if f == 600 {
            teleport_mm = Some((-4_400, -3_400));
        }
        let (mx, mz) = steer_to(w, -4_400, -5_600);
        intent.move_x = mx;
        intent.move_z = mz;
        let t = (f - 600) as f32 / 140.0;
        if f < 670 {
            archviz_pose = Some(ArchVizPose {
                eye_pos: [-4.6 + t * 1.6, 1.84, -2.0 - t * 1.0],
                look_target: [-2.4, 1.82, -12.1],
                fov_deg: 52.0,
            });
        } else {
            let u = (f - 670) as f32 / 70.0;
            archviz_pose = Some(ArchVizPose {
                eye_pos: [-4.0 + u * 0.5, 1.56, -3.1 - u * 0.3],
                look_target: [-2.1, 1.04, -5.0],
                fov_deg: 44.0,
            });
        }
    } else if f < 880 {
        // Act 6: Pillar 6 USGS Spectral PBR & Flora of China Vertical Zonation (Qilian Wilds!)
        time_of_day = 0.42;
        caption = "六 · 光谱生态 · USGS 12类矿物反照率与 FOC 0-6500m 垂直植被谱";
        controller_badge =
            Some("Pillar 6 · 祁连鸣沙/寒岩玄武/河滩阔叶/高山针叶/积雪峰 · USGS光谱包络全绿");
        if f == 740 {
            intent.travel_region = Some(7); // Region 8: QilianWilds (`祁连大漠 · 沧浪雪峰`)
            teleport_mm = Some((186_000, -64_000));
        }
        let (mx, mz) = steer_to(w, 174_000, -78_000);
        intent.move_x = mx;
        intent.move_z = mz;
        let t = (f - 740) as f32 / 140.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [198.0 - t * 22.0, 9.5 + t * 6.5, -52.0 - t * 14.0],
            look_target: [158.0, 6.2, -112.0],
            fov_deg: 50.0,
        });
    } else if f < 960 {
        // Act 7: Regional *Qianli Jiangshan* Topographic & Ecology Survey Map (`KeyM` Regional View)!
        time_of_day = 0.46;
        caption = "七 · 区域实测 · 八域等高线水文、生态群落与驿路导航总览";
        controller_badge = Some("KeyM 区域青绿实测图 · 实时高程等高线 + 生态分布 + 计里画方导航");
        if f == 880 {
            intent.travel_region = Some(0); // Return cleanly to QingheTown for finale!
            teleport_mm = Some((-4_200, 20_800));
        }
        world_map_view = Some((1.05, [0.0, 0.0], 0));
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-5.8, 2.35, 20.2],
            look_target: [-4.2, 1.55, 25.0],
            fov_deg: 48.0,
        });
    } else {
        // Act 8: Lantern-Lit Qinghe Hongqiao & `州桥夜市` Unified Survey Finale!
        time_of_day = 0.66;
        ensure_full_rage = true;
        caption = "八 · 实测大宋 · 千家灯火州桥夜市、1082年烟火江湖与御龙终章";
        controller_badge = Some("M40 统一六维实测落地 · 50/50单测PASS · 100K<0.28ms · 零轨迹异常");
        if f == 960 {
            teleport_mm = Some((-3_600, 8_200));
        }
        let (mx, mz) = steer_to(w, 4_200, 8_400);
        intent.move_x = mx;
        intent.move_z = mz;
        if f == 992 {
            intent.cast_menpai_skill = Some(0);
        }
        let t = (f - 960) as f32 / 120.0;
        archviz_pose = Some(ArchVizPose {
            eye_pos: [-11.5 + t * 6.5, 4.4, 18.8 - t * 2.0],
            look_target: [0.5, 2.2, 3.2],
            fov_deg: 50.0,
        });
    }

    let keyframe_name = match f {
        30 => Some("m40_00.png".into()), // Real SRTM Empire Atlas — Kaifeng Capital (74m, 23.6万户)
        90 => Some("m40_01.png".into()), // Real SRTM Empire Atlas — Liangzhe Hangzhou (16m, 183万户)
        150 => Some("m40_02.png".into()), // Real SRTM Empire Atlas — Chengdu Basin (498m, 91.3万户)
        230 => Some("m40_03.png".into()), // Tab 8 `实测·志略` 6/6 Pillars PASS Dashboard
        290 => Some("m40_04.png".into()), // Tab 8 `实测·志略` Hover Citation & Benchmarks
        370 => Some("m40_05.png".into()), // Pillar 5 Yingzao Fashi & Pingjiang Tu Hongqiao Audit
        435 => Some("m40_06.png".into()), // Pillar 5 Clear Sunlit Qinghe Street & Twin-Archway Signs
        510 => Some("m40_07.png".into()), // Pillar 2 Real SRTM-Modulated 24km Continent & Teashed
        575 => Some("m40_08.png".into()), // Pillar 2 Distant Ring 2/3 Real-DEM Mountain Horizon
        640 => Some("m40_09.png".into()), // Pillar 3+4 Inside Qinghe Winehouse 1F (Menu Board + Scroll)
        710 => Some("m40_10.png".into()), // Pillar 3+4 3D Song Banquet calibrated to Yuanfeng prices
        785 => Some("m40_11.png".into()), // Pillar 6 Qilian Crescent Oasis & USGS Desert/Strata Albedo
        855 => Some("m40_12.png".into()), // Pillar 6 Flora of China Vertical Conifer -> Alpine Snow Band
        920 => Some("m40_13.png".into()), // Regional Qianli Jiangshan Topographic Survey Scroll
        1008 => Some("m40_14.png".into()), // Lantern-Lit Qinghe Hongqiao Tianxia Wugou Climax
        1056 => Some("m40_15.png".into()), // Dusk Song Illuminated Finale
        _ => None,
    };

    ShowcaseStep {
        intent,
        caption,
        target_zoom,
        target_orbit_rad,
        time_of_day,
        day_number: 1,
        camera_focus_override: None,
        teleport_mm,
        teleport_floor: None,
        drawer_open,
        drawer_tab,
        ensure_full_rage,
        world_map_view,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode,
        lock_on_target: false,
        cg_plate: None,
        controller_badge,
        archviz_pose,
    }
}

impl ShowcaseDirector {
    /// M41 — Full HD `1920×1080 @ 30 fps` (`1,080` frames / `36.0 s`) Visual Defect Remediation,
    /// Dual-Tier Typography/i18n (`中 / 中/EN / EN`), and Culinary Master Biopic Narrative
    /// (`《味圣行纪 · 庖丁化境》` — Bergson *Matter & Memory* × *Creative Evolution* × Spinoza *Conatus*):
    ///   Act 1 (`0..130`)   — Visual Fix Proofs #1 & #2: Clean HM08 Hero Back (ZERO red hat-ribbon planks!)
    ///                        + Crisp Dual-Tier HUD (`NotoSansSC` + `Songti`) + Clean Indoor `清河酒楼 1F`
    ///                        Banquet Table (ZERO terracotta wine-jar clipping into `蟹酿橙/东坡肉`!).
    ///   Act 2 (`130..255`) — Visual Fix Proof #3: Obsidian-Jade Unlit 3D Hero Portrait Studio (zero cream washout,
    ///                        grounded boots!) + `128×128` Gilded Cloisonné Icons + Live `中` → `中/EN` Bilingual UI.
    ///   Act 3 (`255..385`) — Visual Fix Proof #4 & #5: Seamless Ring2↔Ring3 SRTM Continent Horizon behind `翠屏茶寮`
    ///                        (ZERO vertical cliff wall!) + Single-Line Zero-Wrap `KeyM` SRTM Empire Atlas (`中/EN`).
    ///   Act 4 (`385..540`) — Biopic Acts I–III (`杏花灶村` → `庖丁入世` 10 Instrumental Means → `八极寻珍` 8 Extreme
    ///                        Frontiers) in Tab 9 `味圣·行纪` (`DrawerTab::Biopic`) + Live `祁连大漠·沧浪雪峰` expedition.
    ///   Act 5 (`540..710`) — Biopic Act IV (`窃鼎闯府 · Maniac Viceroy Mansion & High-Security Vault Heists`):
    ///                        Nocturnal *Qinggong* rooftop sprint & high-rise breach at `汴京樊楼`, liberating all 4
    ///                        High-Security Vaults & 8 Legendary Cookers while Salt-Viceroy *Invidia* surges!
    ///   Act 6 (`710..875`) — Biopic Acts V–VI (`情火恩仇` Culinary Marriage & Power Web + `暗宴试炼` Decadent Banquet
    ///                        Trial) on golden-dusk `清河酒楼 / 州桥夜市` + Tab 9 `味圣·行纪` in full `EN` International Mode!
    ///   Act 7 (`875..1080`)— Biopic Act VII (`庖丁化境 · Bergson Creative Evolution × Spinoza Amor Intellectualis`):
    ///                        Contracting the entire inverted Memory Cone into unrepeatable 64-bit `CulinaryEpiphanyDish`
    ///                        masterpieces (`中/EN`), closing with lantern-lit `清河虹桥` roaring dragon finale!
    #[allow(clippy::too_many_lines)]
    fn eval_culinary_biopic_m41_showcase(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let mut intent = PlayerIntent::default();
        let caption;
        let target_zoom = 1.12f32;
        let target_orbit_rad = 0.0f32;
        let time_of_day;
        let mut teleport_mm: Option<(i32, i32)> = None;
        let mut teleport_floor: Option<u8> = None;
        let mut ensure_full_rage = false;
        let controller_badge;
        let archviz_pose: Option<ArchVizPose>;
        let mut drawer_open = false;
        let mut drawer_tab: Option<u8> = None;
        let mut world_map_view: Option<(f32, [f32; 2], usize)> = None;

        if f < 130 {
            // Act 1: Visual Fix Proof #1 & #2 — Clean HM08 Hero Back (ZERO red planks!) + Uncluttered Indoor Banquet!
            time_of_day = 0.28;
            self.locale_override = Some(jianghu_core::UiLocale::Zh);
            caption = "一 · 根因修缮 · 零穿模侠背、双层清晰字体与清河酒楼无瑕珍馐";
            controller_badge = Some(
                "视觉修缮 #1/#2 · 彻底移除背部红带穿模 + 移除酒楼桌面大坛穿模 + 双层宋刻/思源黑体HUD",
            );
            if f == 0 {
                teleport_mm = Some((-4_400, 6_600));
            }
            if f < 66 {
                let (mx, mz) = steer_to(w, -4_400, 2_200);
                intent.move_x = mx;
                intent.move_z = mz;
                let t = f as f32 / 66.0;
                // Rear 3/4 portrait follow specifically proving ZERO red planks on HM08 Hero's back!
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-4.4 - 0.6 + t * 1.2, 2.05, 8.8 - t * 3.8],
                    look_target: [-4.4, 1.28, 5.2 - t * 3.4],
                    fov_deg: 42.0,
                });
            } else {
                if f == 66 {
                    teleport_mm = Some((-4_400, -3_600));
                }
                let (mx, mz) = steer_to(w, -4_400, -5_600);
                intent.move_x = mx;
                intent.move_z = mz;
                let u = (f - 66) as f32 / 64.0;
                // Close-up of the east banquet table `(-2.2, -4.8)` proving ZERO WineJar clipping into `蟹酿橙/东坡肉`!
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-4.0 + u * 0.45, 1.54, -3.1 - u * 0.25],
                    look_target: [-2.1, 1.04, -5.0],
                    fov_deg: 44.0,
                });
            }
        } else if f < 255 {
            // Act 2: Visual Fix Proof #3 — Fixed Unlit Obsidian-Jade 3D Portrait Studio + 128px Icons + Live 中/EN!
            time_of_day = 0.30;
            self.locale_override = Some(if f < 195 {
                jianghu_core::UiLocale::Zh
            } else {
                jianghu_core::UiLocale::Bilingual
            });
            caption = if f < 195 {
                "二 · 精修界面 · 墨玉3D侠像摄影棚（去过曝、脚踏实地）与128px鎏金徽章"
            } else {
                "二 · 国际化排版 · [F11] 实时切换 中 / 中·EN 双语与现代可读性字体"
            };
            controller_badge = Some(
                "视觉修缮 #3 · Unlit墨玉台座 + 128×128景泰蓝图标 + 宋刻标题×NotoSansSC正文双层排版",
            );
            drawer_open = true;
            drawer_tab = Some(0);
            archviz_pose = Some(ArchVizPose {
                eye_pos: [-5.4, 2.55, 10.6],
                look_target: [-4.0, 1.95, 1.0],
                fov_deg: 46.0,
            });
        } else if f < 385 {
            // Act 3: Visual Fix Proof #4 & #5 — Seamless Ring2↔Ring3 SRTM Horizon + Single-Line KeyM Atlas!
            time_of_day = 0.34;
            self.locale_override = Some(jianghu_core::UiLocale::Bilingual);
            if f < 325 {
                caption =
                    "三 · 远景无瑕 · Ring2↔Ring3 统一SRTM高程采样（彻底消除翠屏茶寮后方垂直断崖）";
                controller_badge = Some(
                    "视觉修缮 #4 · Ring2与Ring3统一采样sample_continent_ground_height_m · 无缝山脊地平线",
                );
                if f == 255 {
                    teleport_mm = Some((12_000, 298_000));
                }
                let (mx, mz) = steer_to(w, 12_000, 324_000);
                intent.move_x = mx;
                intent.move_z = mz;
                let t = (f - 255) as f32 / 70.0;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [3.4 + t * 10.5, 4.9 + t * 1.2, 292.0 + t * 22.0],
                    look_target: [14.0, 2.5, 336.0],
                    fov_deg: 50.0,
                });
            } else {
                caption = "三 · 舆图精排 · 单行不换行SRTM双语总图与紧凑志略卡片（零遮挡成都府路）";
                controller_badge = Some(
                    "视觉修缮 #5 · KeyM 宋境SRTM总图单行表头(NoWrap) + 260px志略卡 + 双层无衬线字",
                );
                world_map_view = Some((0.54, [-12.0, 8.0], 18)); // Chengdu circuit cleanly visible!
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [12.0, 5.5, 314.0],
                    look_target: [14.0, 2.4, 336.0],
                    fov_deg: 50.0,
                });
            }
        } else if f < 540 {
            // Act 4: Biopic Acts I–III (`杏花灶村` -> `庖丁入世` 10 Means -> `八极寻珍` 8 Extreme Frontiers)!
            time_of_day = 0.36;
            self.locale_override = Some(jianghu_core::UiLocale::Zh);
            // Step deterministically through Act II Brigade + all 8 Extreme Frontiers!
            match f {
                390 => intent.biopic_action = Some(0), // Act II: Brigade & 10 Instrumental Means
                402 => intent.biopic_action = Some(1), // Frontier 1: Desert
                410 => intent.biopic_action = Some(2), // Frontier 2: Wasteland
                418 => intent.biopic_action = Some(3), // Frontier 3: Glacier
                426 => intent.biopic_action = Some(4), // Frontier 4: Swamp
                434 => intent.biopic_action = Some(5), // Frontier 5: Tropic Rainforest
                442 => intent.biopic_action = Some(6), // Frontier 6: Volcano
                450 => intent.biopic_action = Some(7), // Frontier 7: Deep Ocean
                458 => intent.biopic_action = Some(8), // Frontier 8: Secluded Hermit Peaks
                _ => {}
            }
            if f < 476 {
                caption = "四 · 《味圣行纪》第一至三幕 · 村灶启明、十艺皆器与八极极境寻珍";
                controller_badge = Some(
                    "味圣·行纪 (Tab 9) · 杏花灶村→唯诺灶台十艺→大漠/荒原/冰川/沼泽/雨林/火山/深海/绝峰",
                );
                drawer_open = true;
                drawer_tab = Some(8); // 9th Tab: `味圣·行纪`!
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-5.4, 2.55, 10.6],
                    look_target: [-4.0, 1.95, 1.0],
                    fov_deg: 46.0,
                });
            } else {
                // Live expedition vista in extreme Qilian Desert + Glacial Snow Peak (`祁连大漠·沧浪雪峰`)!
                caption = "四 · 八极采珍实景 · 深入祁连赤岩大漠与万载玄冰峰采得原子奇材";
                controller_badge = Some(
                    "柏格森物质原子 (MatterAtom) · 16种极境奇材 + 8大隐士偏方烹饪绝技实景采风",
                );
                if f == 476 {
                    intent.travel_region = Some(7); // QilianWilds
                    teleport_mm = Some((186_000, -64_000));
                }
                let (mx, mz) = steer_to(w, 174_000, -78_000);
                intent.move_x = mx;
                intent.move_z = mz;
                let t = (f - 476) as f32 / 64.0;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [198.0 - t * 18.0, 9.2 + t * 5.2, -52.0 - t * 12.0],
                    look_target: [158.0, 6.2, -112.0],
                    fov_deg: 50.0,
                });
            }
        } else if f < 710 {
            // Act 5: Biopic Act IV (`窃鼎闯府 · Maniac Viceroy Mansion & High-Security Vault Heists`)!
            time_of_day = 0.60; // Dramatic golden-crimson twilight heist lighting!
            self.locale_override = Some(jianghu_core::UiLocale::Bilingual);
            caption = "五 · 第四幕 窃鼎闯府 · 轻功夜闯节度使冰窖与权相秘库（不盗金银独夺宝镬）";
            controller_badge = Some(
                "Act IV Maniac Heist · 轻功飞檐破窗连闯4座严密秘库 · 夺8件传世厨器 · 权贵嫉火(Invidia)暴涨",
            );
            if f == 540 {
                intent.travel_region = Some(5); // Region 6: Bianjing Imperial Metropolis (`汴京樊楼`)
                teleport_mm = Some((111_000, 118_000));
                teleport_floor = Some(0);
            }
            match f {
                556 => intent.biopic_action = Some(10), // Salt-Viceroy Ice Vault
                586 => intent.biopic_action = Some(11), // Grand Chancellor Sealed Cellar
                616 => intent.biopic_action = Some(12), // Windcliff Iron-Marshal Armory-Pantry
                646 => intent.biopic_action = Some(13), // Taihu Admiral Floating Jade Ice-Pavilion
                _ => {}
            }
            // Sprint & Qinggong-vault cleanly along wide Bianjing Imperial Boulevard (`z >= 100 m`, south of the 4.2m sky-bridge overhang!)
            let (mx, mz) = steer_to(w, 111_400, 100_500);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.jump_pressed = matches!(f, 568 | 578 | 620 | 630);
            let t = (f - 540) as f32 / 170.0;
            archviz_pose = Some(ArchVizPose {
                eye_pos: [102.5 + t * 17.0, 6.2 + t * 2.4, 121.0 - t * 14.0],
                look_target: [112.0, 2.8, 90.0],
                fov_deg: 48.0,
            });
        } else if f < 875 {
            // Act 6: Biopic Acts V–VI (`情火恩仇` Romance & Power Web + `暗宴试炼` Decadent Banquet Trial) + Full `EN` UI!
            time_of_day = 0.66;
            if f == 710 {
                intent.travel_region = Some(0); // Return to Qinghe Hongqiao South Plaza & Winehouse!
                teleport_mm = Some((-4_400, 20_900));
                intent.biopic_action = Some(20); // Act V: Culinary Marriage & Power Web
            }
            if f == 768 {
                intent.biopic_action = Some(21); // Act VI: Decadent Banquet Trial won!
            }
            if f < 805 {
                self.locale_override = Some(jianghu_core::UiLocale::Bilingual);
                caption = "六 · 第五至六幕 · 同灶结发欢悦(Laetitia)与州桥炭火击碎浮华暗宴";
                controller_badge = Some(
                    "Acts V–VI · 《味觉之爱》×《菜单》×《食神》×《落魄大厨》：真味化解权网嫉火",
                );
                let (mx, mz) = steer_to(w, -3_800, 22_900);
                intent.move_x = mx;
                intent.move_z = mz;
                let t = (f - 710) as f32 / 95.0;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-6.4 + t * 4.2, 2.28, 20.2 + t * 0.4],
                    look_target: [-4.2, 1.56, 25.0],
                    fov_deg: 48.0,
                });
            } else {
                // Full International English (`UiLocale::En`) view of Tab 9 `Biopic`!
                self.locale_override = Some(jianghu_core::UiLocale::En);
                caption = "Act VI · International EN Mode · Culinary Biopic, Spinoza Power Web & Bergson Cone";
                controller_badge = Some(
                    "Live i18n [F11 = EN] · Full English Biopic UI + NotoSansSC Legibility + 128px Medallions",
                );
                drawer_open = true;
                drawer_tab = Some(8);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-4.6, 2.35, 20.4],
                    look_target: [-4.2, 1.55, 25.0],
                    fov_deg: 48.0,
                });
            }
        } else {
            // Act 7: Biopic Act VII (`庖丁化境 · Bergson Creative Evolution Infinity × Spinoza Amor Intellectualis`) + Climax!
            time_of_day = 0.66;
            ensure_full_rage = true;
            if f == 878 || f == 910 {
                intent.biopic_action = Some(22); // Synthesize two unrepeatable 64-bit Bergson Creative Evolution dishes!
            }
            if f < 960 {
                self.locale_override = Some(jianghu_core::UiLocale::Bilingual);
                caption =
                    "七 · 第七幕 庖丁化境 · 柏格森记忆圆锥创造进化无穷圣味 × 斯宾诺莎理智之爱";
                controller_badge = Some(
                    "Act VII Saint-Like Legacy · 倒置记忆圆锥收缩创制无穷新味 (64-bit Hash) · Amor Intellectualis",
                );
                drawer_open = true;
                drawer_tab = Some(8);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-5.2, 3.85, 14.0],
                    look_target: [-4.0, 1.8, 4.0],
                    fov_deg: 48.0,
                });
            } else {
                self.locale_override = Some(jianghu_core::UiLocale::Zh);
                caption = "终章 · 味圣化境 · 千家灯火清河虹桥、零穿模实机与苍龙烟火江湖";
                controller_badge = Some(
                    "M41 全栈验证 · 五大视觉修缮清零 + 双层字体中英双语 + 七幕味圣行纪 × 柏格森斯宾诺莎本体",
                );
                if f == 960 {
                    teleport_mm = Some((-3_600, 8_200));
                }
                let (mx, mz) = steer_to(w, 4_200, 8_400);
                intent.move_x = mx;
                intent.move_z = mz;
                if f == 992 {
                    intent.cast_menpai_skill = Some(0);
                }
                let t = (f - 960) as f32 / 120.0;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-11.5 + t * 6.5, 4.4, 18.8 - t * 2.0],
                    look_target: [0.5, 2.2, 3.2],
                    fov_deg: 50.0,
                });
            }
        }

        let keyframe_name = match f {
            34 => Some("m41_00.png".into()), // Fix #1: Clean HM08 Hero Back (ZERO red planks!) + Crisp Dual-Tier HUD
            102 => Some("m41_01.png".into()), // Fix #2: Clean Indoor Qinghe Winehouse Banquet (ZERO WineJar clipping!)
            165 => Some("m41_02.png".into()), // Fix #3: Fixed Obsidian-Jade 3D Portrait Studio + 128px Icons (ZH)
            228 => Some("m41_03.png".into()), // Fix #3b: Live Bilingual (`中/EN`) Art-Scroll Menu + Dual-Tier Fonts
            296 => Some("m41_04.png".into()), // Fix #4: Seamless Ring2↔Ring3 SRTM Horizon behind 翠屏茶寮 (ZERO cliff wall!)
            356 => Some("m41_05.png".into()), // Fix #5: Zero-Wrap Single-Line KeyM SRTM Empire Atlas (`中/EN`)
            420 => Some("m41_06.png".into()), // Tab 9 `味圣·行纪` Acts I–III (Brigade 10 Means + Extreme Expeditions)
            468 => Some("m41_07.png".into()), // Tab 9 `味圣·行纪` All 8 Extreme Frontiers Conquered (16 Rare Atoms!)
            516 => Some("m41_08.png".into()), // Live Expedition in Extreme Qilian Desert & Glacial Peaks
            596 => Some("m41_09.png".into()), // Act IV Maniac Nocturnal Qinggong Heist at Bianjing Fanlou
            668 => Some("m41_10.png".into()), // Act IV Viceroy Mansion Rooftop Vault Heist (4/4 Vaults, 8/8 Cookers!)
            752 => Some("m41_11.png".into()), // Act V–VI Culinary Marriage & Golden-Dusk Zhouqiao Night-Market Joy
            838 => Some("m41_12.png".into()), // Full International `EN` Mode (`Tab 9 Biopic` — Spinoza & Bergson!)
            926 => Some("m41_13.png".into()), // Act VII Saint-Like Creative Evolution (Unrepeatable 64-bit Epiphany!)
            1008 => Some("m41_14.png".into()), // Lantern-Lit Qinghe Hongqiao Tianxia Wugou Dragon Finale
            1056 => Some("m41_15.png".into()), // Dusk Illuminated Song Gastronomy & Culinary Master Legend Closing
            _ => None,
        };

        ShowcaseStep {
            intent,
            caption,
            target_zoom,
            target_orbit_rad,
            time_of_day,
            day_number: 1 + (f / 180) as u16,
            camera_focus_override: None,
            teleport_mm,
            teleport_floor,
            drawer_open,
            drawer_tab,
            ensure_full_rage,
            world_map_view,
            keyframe_name,
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target: false,
            cg_plate: None,
            controller_badge,
            archviz_pose,
        }
    }

    /// M42 — 16-Cohort Multi-Cohort Visual Frame-View QA Harness (`960` frames = `32.0 s @ 30 fps`,
    /// `60` frames = `2.0 s` per visual cohort, `m42_00.png..m42_15.png`):
    /// Systematically audits all 8 high-risk visual domains across 16 distinct camera cohorts so
    /// clipping, flat materials, distant normal-map seams, indoor arcade markers, and HUD collisions
    /// can never hide behind a single hero path!
    #[allow(clippy::too_many_lines)]
    fn eval_multi_cohort_qa_m42_showcase(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let mut intent = PlayerIntent::default();
        let cohort = (f / 60).min(15);
        let cf = f % 60;
        let t = cf as f32 / 60.0;
        let mut teleport_mm: Option<(i32, i32)> = None;
        let mut teleport_floor: Option<u8> = None;
        let mut drawer_open = false;
        let mut drawer_tab: Option<u8> = None;
        let mut world_map_view: Option<(f32, [f32; 2], usize)> = None;
        let mut archviz_mode = false;
        let mut ensure_full_rage = false;
        let mut time_of_day = 0.30f32;
        let caption: &'static str;
        let controller_badge: Option<&'static str>;
        let archviz_pose: Option<ArchVizPose>;

        match cohort {
            0 => {
                // Cohort 1A: Hero Rear 3/4 Close-Up (verify zero back planks, clean wrist/sword angle, zero HUD overlap!)
                caption = "队列 1A · 行者近影 · 零穿模侠背、佩剑间隙与零重叠双层HUD";
                controller_badge =
                    Some("Cohort 1A · Hero Rigging & Weapon Clearance + Zero-Collision HUD");
                if cf == 0 {
                    teleport_mm = Some((-4_400, 6_600));
                }
                let (mx, mz) = steer_to(w, -4_400, 2_800);
                intent.move_x = mx;
                intent.move_z = mz;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-2.6 + t * 0.8, 2.10, 8.4 - t * 2.4],
                    look_target: [-4.2, 1.35, 4.4 - t * 2.2],
                    fov_deg: 46.0,
                });
            }
            1 => {
                // Cohort 1B: 6-Somatotype Song Cast & Carved Flagstone Qinghe Street Front Close-Up
                caption = "队列 1B · 宋韵群像 · 6体态HM08名宿与青石古街铺装质检";
                controller_badge =
                    Some("Cohort 1B · 6-Somatotype Cast Grounding & Flagstone Street PBR");
                if cf == 0 {
                    teleport_mm = Some((-4_200, 9_400));
                }
                let (mx, mz) = steer_to(w, -1_200, 8_800);
                intent.move_x = mx;
                intent.move_z = mz;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-6.8 + t * 2.2, 1.85, 11.4 - t * 0.6],
                    look_target: [-2.4, 1.35, 7.2],
                    fov_deg: 44.0,
                });
            }
            2 => {
                // Cohort 2A: Indoor `清河酒楼 1F` Banquet (zero jar clipping, zero cyan ceiling laser, weathered plaster!)
                caption = "队列 2A · 酒楼1F室内 · 零坛穿模珍馐、去激光柱与风化灰泥墙面";
                controller_badge =
                    Some("Cohort 2A · Indoor Banquet Contact + Subtle Chest Halo + Plaster PBR");
                if cf == 0 {
                    teleport_mm = Some((-4_400, -3_600));
                }
                let (mx, mz) = steer_to(w, -4_400, -5_600);
                intent.move_x = mx;
                intent.move_z = mz;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-4.0 + t * 0.45, 1.54, -3.1 - t * 0.25],
                    look_target: [-2.1, 1.04, -5.0],
                    fov_deg: 44.0,
                });
            }
            3 => {
                // Cohort 2B: Indoor `清河酒楼 2F` Cutaway ArchViz + Staircase Clearance
                caption = "队列 2B · 酒楼2F验房 · 实木楼板、窗棂与房产巡检零遮挡";
                controller_badge =
                    Some("Cohort 2B · 2F ArchViz Cutaway & Top-Left Card Non-Collision");
                archviz_mode = true;
                if cf == 0 {
                    teleport_mm = Some((-2_400, -6_200));
                    teleport_floor = Some(1);
                }
                let (mx, mz) = steer_to(w, -2_800, -4_200);
                intent.move_x = mx;
                intent.move_z = mz;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-5.2 + t * 0.8, 5.15, -3.0 - t * 0.5],
                    look_target: [-2.4, 4.45, -6.2],
                    fov_deg: 46.0,
                });
            }
            4 => {
                // Cohort 3A: Bianjing Imperial Boulevard (`汴京御街`) — NEW Carved Flagstones + Weathered Plaster + Normal-Mapped Mountains!
                caption = "队列 3A · 汴京御街 · 青石铺装、风化灰泥樊楼与远山法线地层修复";
                controller_badge = Some(
                    "Cohort 3A · Bianjing Flat-Surface Fix (Mossy Flagstone + Weathered Plaster + Distant Tangents)",
                );
                time_of_day = 0.36;
                if cf == 0 {
                    intent.travel_region = Some(5); // BianjingMetro
                } else if cf == 1 {
                    teleport_mm = Some((111_000, 117_000));
                    teleport_floor = Some(0);
                }
                if cf >= 2 {
                    let (mx, mz) = steer_to(w, 111_200, 102_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [104.0 + t * 9.0, 5.6, 120.0 - t * 6.0],
                    look_target: [111.5, 2.4, 92.0],
                    fov_deg: 48.0,
                });
            }
            5 => {
                // Cohort 3B: Bianjing Market Stalls & Sky-Bridge Detail + Ink-Backed Nameplates
                caption = "队列 3B · 汴京市集 · 飞桥檐廊、绸缎青瓷摊位与墨底名牌可读性";
                controller_badge =
                    Some("Cohort 3B · Bianjing Street Stalls & Readable Ink-Pill Nameplates");
                time_of_day = 0.38;
                let (mx, mz) = steer_to(w, 111_400, 100_500);
                intent.move_x = mx;
                intent.move_z = mz;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [117.5 - t * 4.5, 3.1, 114.0 - t * 4.0],
                    look_target: [107.0, 1.9, 101.0],
                    fov_deg: 46.0,
                });
            }
            6 => {
                // Cohort 4A: Suzhou Peach-Blossom Terrace (`姑苏桃花坞 · 醉仙楼坊`)
                caption = "队列 4A · 姑苏桃花坞 · 醉仙三层飞檐、石狮油纸伞与灯笼索";
                controller_badge =
                    Some("Cohort 4A · Suzhou Pavilion Facade, Stone Lions & Peach Blossoms");
                time_of_day = 0.32;
                if cf == 0 {
                    intent.travel_region = Some(8); // SuzhouPeachTerrace
                } else if cf == 1 {
                    teleport_mm = Some((0, 168_000));
                }
                if cf >= 2 {
                    let (mx, mz) = steer_to(w, 0, 156_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-11.0 + t * 6.0, 3.6, 174.0 - t * 4.0],
                    look_target: [0.0, 3.2, 146.0],
                    fov_deg: 48.0,
                });
            }
            7 => {
                // Cohort 4B: Northern Post-Road `翠屏茶寮` & Unified Ring2↔Ring3 SRTM Mountain Horizon
                caption = "队列 4B · 翠屏茶寮远景 · Ring2↔Ring3 无缝SRTM山脊与法线质感";
                controller_badge =
                    Some("Cohort 4B · Unified Ring2/Ring3 SRTM Horizon + Tangent Normal Maps");
                time_of_day = 0.34;
                if cf == 0 {
                    intent.travel_region = Some(0); // QingheTown / north road
                } else if cf == 1 {
                    teleport_mm = Some((12_000, 298_000));
                }
                if cf >= 2 {
                    let (mx, mz) = steer_to(w, 12_000, 318_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [4.2 + t * 9.0, 4.9 + t * 0.8, 293.0 + t * 18.0],
                    look_target: [14.0, 2.6, 336.0],
                    fov_deg: 50.0,
                });
            }
            8 => {
                // Cohort 5A: Qilian Desert Crescent Oasis & Red Sandstone Yardang Strata
                caption = "队列 5A · 祁连月牙泉 · 鸣沙绿洲、赤岩雅丹与胡杨林生态带";
                controller_badge =
                    Some("Cohort 5A · Qilian Desert Dunes, Yardang Strata & Oasis Water");
                time_of_day = 0.38;
                if cf == 0 {
                    intent.travel_region = Some(7); // QilianWilds
                } else if cf == 1 {
                    teleport_mm = Some((172_000, -56_000));
                }
                if cf >= 2 {
                    let (mx, mz) = steer_to(w, 166_000, -64_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [182.0 - t * 8.0, 8.8, -46.0 - t * 6.0],
                    look_target: [160.0, 2.2, -68.0],
                    fov_deg: 48.0,
                });
            }
            9 => {
                // Cohort 5B: Canglang Alpine Gorge, Vertical Conifer Forest & Glacial Snow Peak
                caption = "队列 5B · 沧浪雪峰 · 高山针叶林垂直带与积雪峰顶远望";
                controller_badge = Some("Cohort 5B · Alpine Vertical Ecology & Snow Peak Relief");
                time_of_day = 0.40;
                if cf == 0 {
                    teleport_mm = Some((186_000, -78_000));
                }
                let (mx, mz) = steer_to(w, 182_000, -90_000);
                intent.move_x = mx;
                intent.move_z = mz;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [194.0 - t * 10.0, 11.0 + t * 3.0, -68.0 - t * 10.0],
                    look_target: [176.0, 8.0, -118.0],
                    fov_deg: 50.0,
                });
            }
            10 => {
                // Cohort 6A: Wudang Sacred Mountain Sanctuary (`武当紫霄宫`) Terraces & Waterfalls
                caption = "队列 6A · 武当仙山 · 绝壁飞瀑、太极演武云台与紫霄道观";
                controller_badge =
                    Some("Cohort 6A · Wudang Stepped Granite Cliffs, Waterfalls & Taiji Dais");
                time_of_day = 0.24;
                if cf == 0 {
                    intent.travel_region = Some(4); // WudangPeak
                } else if cf == 1 {
                    teleport_mm = Some((-115_000, 92_000));
                }
                if cf >= 2 {
                    let (mx, mz) = steer_to(w, -115_000, 82_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-103.0 - t * 5.0, 12.2, 102.0 - t * 8.0],
                    look_target: [-116.0, 7.6, 74.0],
                    fov_deg: 48.0,
                });
            }
            11 => {
                // Cohort 6B: Windcliff Stormveil Citadel (`听风悬城`) Battlements & Keep
                caption = "队列 6B · 听风悬城 · 绝壁瓮城雉堞、飞桥箭道与镇岳天堡";
                controller_badge =
                    Some("Cohort 6B · Windcliff Citadel Ashlar Masonry & Stormveil Verticality");
                time_of_day = 0.30;
                if cf == 0 {
                    intent.travel_region = Some(6); // WindcliffCitadel
                } else if cf == 1 {
                    teleport_mm = Some((-119_000, -76_000));
                }
                if cf >= 2 {
                    let (mx, mz) = steer_to(w, -128_000, -76_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-112.0 - t * 8.0, 11.5, -66.0 - t * 6.0],
                    look_target: [-124.0, 8.2, -108.0],
                    fov_deg: 50.0,
                });
            }
            12 => {
                // Cohort 7A: Golden-Dusk `州桥夜市` Food Stalls, Ice-Tubs & Living Citizens
                caption = "队列 7A · 州桥夜市 · 暖暮灯笼、冰鉴食摊与北宋活民食客";
                controller_badge =
                    Some("Cohort 7A · Golden-Dusk Lantern Balance & Night-Market Gastronomy");
                time_of_day = 0.66;
                if cf == 0 {
                    intent.travel_region = Some(0); // QingheTown
                } else if cf == 1 {
                    teleport_mm = Some((-4_400, 20_900));
                }
                if cf >= 2 {
                    let (mx, mz) = steer_to(w, -3_800, 22_900);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-6.4 + t * 4.0, 2.35, 20.2 + t * 0.4],
                    look_target: [-4.2, 1.56, 25.0],
                    fov_deg: 48.0,
                });
            }
            13 => {
                // Cohort 7B: Lantern-Lit `清河虹桥` Roaring `天下无狗` Dragon & VFX Readability
                caption = "队列 7B · 虹桥夜战 · 天下无狗苍龙特效、水面倒影与连击HUD";
                controller_badge =
                    Some("Cohort 7B · HDR Dragon VFX Readability & Water Reflections");
                time_of_day = 0.66;
                ensure_full_rage = true;
                if cf == 0 {
                    teleport_mm = Some((-3_600, 8_200));
                }
                let (mx, mz) = steer_to(w, 4_000, 8_400);
                intent.move_x = mx;
                intent.move_z = mz;
                if cf == 16 {
                    intent.cast_menpai_skill = Some(0);
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-11.2 + t * 6.0, 4.4, 18.6 - t * 2.0],
                    look_target: [0.5, 2.2, 3.2],
                    fov_deg: 50.0,
                });
            }
            14 => {
                // Cohort 8A: UI Cohort — Art-Scroll `人物·装备` (Centered 3D Portrait, ZERO Left-Edge HUD Leak!)
                caption = "队列 8A · 界面质检 · 居中3D侠像、墨玉金环底座与零侧漏背景HUD";
                controller_badge = None;
                self.locale_override = Some(jianghu_core::UiLocale::Bilingual);
                time_of_day = 0.30;
                drawer_open = true;
                drawer_tab = Some(0);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-5.4, 2.8, 10.6],
                    look_target: [-4.0, 1.95, 1.0],
                    fov_deg: 46.0,
                });
            }
            _ => {
                // Cohort 8B: UI Cohort — `KeyM` Real-SRTM Empire Atlas (Zero Background HUD Leak!)
                caption = "队列 8B · 舆图质检 · 零背景HUD穿帮、单行双语表头与成都府路无遮挡";
                controller_badge = None;
                self.locale_override = Some(jianghu_core::UiLocale::Bilingual);
                time_of_day = 0.30;
                world_map_view = Some((0.54, [-12.0, 8.0], 18));
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-5.4, 2.8, 10.6],
                    look_target: [-4.0, 1.95, 1.0],
                    fov_deg: 46.0,
                });
            }
        }

        // Emit one sharp keyframe cleanly near the middle/peak of each 60-frame cohort (`cf == 36`).
        let keyframe_name = (cf == 36).then(|| format!("m42_{cohort:02}.png"));

        ShowcaseStep {
            intent,
            caption,
            target_zoom: 1.12,
            target_orbit_rad: 0.0,
            time_of_day,
            day_number: 1 + (cohort / 4) as u16,
            camera_focus_override: None,
            teleport_mm,
            teleport_floor,
            drawer_open,
            drawer_tab,
            ensure_full_rage,
            world_map_view,
            keyframe_name,
            sim_speed_mult: 1,
            archviz_mode,
            lock_on_target: false,
            cg_plate: None,
            controller_badge,
            archviz_pose,
        }
    }

    /// M43 Comparative AAA MMORPG HUD Overhaul & Full i18n Parity Showcase (`720` frames = `16 × 45`f beats):
    /// showcases Circular Sect Crest Medallion, smooth trailing ghost HP ease, Top-Center Boss/Target Frame
    /// (`HP%` + 25/50/75% ticks + Posture + Cast Bar), Illustrated Offering Deck with vertical cooldown curtains,
    /// Circular `绝学` Medallion Orb, Top-Right Bronze-Mirror Minimap + 5-Slot Buff/Culinary Aura Tray,
    /// Weather/Solar Pill, Painted *Qianli Jiangshan* 3D Portrait Studio Backdrop, and live `ZH / Bilingual / EN`.
    #[allow(clippy::too_many_lines)]
    fn eval_mmorpg_hud_m43_showcase(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let mut intent = PlayerIntent::default();
        let beat = (f / 45).min(15);
        let cf = f % 45;
        let t = cf as f32 / 45.0;
        let mut teleport_mm: Option<(i32, i32)> = None;
        let mut teleport_floor: Option<u8> = None;
        let mut drawer_open = false;
        let mut drawer_tab: Option<u8> = None;
        let mut world_map_view: Option<(f32, [f32; 2], usize)> = None;
        let mut ensure_full_rage = false;
        let mut time_of_day = 0.32f32;
        let caption: &'static str;
        let controller_badge: Option<&'static str>;
        let archviz_pose: Option<ArchVizPose>;

        match beat {
            0 => {
                // Beat 0: Sunlit Qinghe Street — trigger culinary buff so Top-Right MMORPG Buff Tray glows!
                caption = "一 · 清河晴昼 · 门派徽章、天时药丸、图绘供物与右上增益托盘";
                controller_badge = Some(
                    "M43 MMORPG HUD · Sect Crest + Illustrated Offering Deck + Top-Right Buff Tray",
                );
                if cf == 0 {
                    teleport_mm = Some((-4_400, 7_600));
                }
                if cf == 3 {
                    intent.cook_recipe = Some(0); // SteamedCarp -> activates 饱腹 meal buff!
                }
                if cf >= 2 {
                    let (mx, mz) = steer_to(w, -2_000, 6_600);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-6.4 + t * 1.8, 2.25, 11.4 - t * 1.2],
                    look_target: [-2.4, 1.35, 5.8],
                    fov_deg: 46.0,
                });
            }
            1 => {
                // Beat 1: Hongqiao Bridge — serene bridge crossing with suit + meal buffs
                caption = "二 · 虹桥御风 · 动态增益图标托盘与宋韵水岸可读性";
                controller_badge = Some(
                    "M43 Top-Right Buff/Aura Tray · Suit Synergy + Culinary Meal + Clean Waterline",
                );
                let (mx, mz) = steer_to(w, -4_200, 14_800);
                intent.move_x = mx;
                intent.move_z = mz;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-10.2 + t * 3.0, 4.0, 18.8 - t * 2.0],
                    look_target: [-3.2, 1.8, 12.6],
                    fov_deg: 48.0,
                });
            }
            2 => {
                // Beat 2: Grounded Indoor `清河酒楼 1F` — clean minimalist HUD framing inside interior
                caption = "三 · 酒楼室内 · 简约零遮挡宋韵界标与无光柱静谧堂食";
                controller_badge =
                    Some("M43 Indoor HUD Clarity · Zero Clutter + Weather Pill + Clean Framing");
                if cf == 0 {
                    teleport_mm = Some((-4_400, -3_800));
                }
                if cf >= 2 {
                    let (mx, mz) = steer_to(w, -4_400, -5_400);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-4.0 + t * 0.4, 1.56, -3.1 - t * 0.2],
                    look_target: [-2.1, 1.04, -5.0],
                    fov_deg: 44.0,
                });
            }
            3 => {
                // Beat 3: Blackwind Fortress Raid Boss — Top-Center MMORPG Target/Boss Frame (`宗师首领`, HP%, ticks, Posture!)
                caption = "四 · 首领目标框 · 宗师徽印、实时血量%、三段刻度与架势条";
                controller_badge = None; // Hidden cleanly while Boss Target Frame occupies top-center!
                ensure_full_rage = true;
                if cf == 0 {
                    teleport_mm = Some((62_000, -56_000));
                }
                if cf == 12 {
                    intent.cast_menpai_skill = Some(1); // Feilong Zaitian aura inside Fortress battle!
                }
                if cf >= 2 {
                    let (mx, mz) = steer_to(w, 62_000, -61_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [55.0 + t * 4.5, 4.2, -49.0 - t * 3.0],
                    look_target: [62.0, 1.8, -62.0],
                    fov_deg: 48.0,
                });
            }
            4 => {
                // Beat 4: Active Boss Strike Exchange — Trailing Ghost HP Ease + Live Cooldown Curtains!
                caption = "五 · 攻防博弈 · 首领残血缓降条与供物卡面实时半透明冷却帘";
                controller_badge = None;
                let (mx, mz) = steer_to(w, 62_000, -61_800);
                intent.move_x = mx;
                intent.move_z = mz;
                // Hold & release RT (`trigger_held`) across 3 slots so live cooldown curtains & ghost HP glow!
                if cf == 4 {
                    intent.select_slot = Some(0);
                    intent.trigger_held = true;
                } else if cf == 5 {
                    intent.trigger_held = true;
                } else if cf == 12 {
                    intent.select_slot = Some(1);
                    intent.trigger_held = true;
                } else if cf == 13 {
                    intent.trigger_held = true;
                } else if cf == 21 {
                    intent.select_slot = Some(2);
                    intent.trigger_held = true;
                } else if cf == 22 {
                    intent.trigger_held = true;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [68.5 - t * 3.5, 4.0, -53.0 - t * 2.5],
                    look_target: [62.0, 1.7, -61.5],
                    fov_deg: 46.0,
                });
            }
            5 => {
                // Beat 5: Page II Elemental Arts + Pulsing Full Circular `绝学` Medallion Orb!
                caption = "六 · 五行翻页 · 圆形鎏金绝学宝珠满蓄脉动与右键化解提示";
                controller_badge = None;
                ensure_full_rage = true;
                if cf == 2 {
                    intent.page_delta = 1;
                }
                if cf == 10 || cf == 11 {
                    intent.select_slot = Some(0);
                    intent.trigger_held = true;
                }
                if cf == 20 || cf == 21 {
                    intent.select_slot = Some(1);
                    intent.trigger_held = true;
                }
                let (mx, mz) = steer_to(w, 61_200, -60_500);
                intent.move_x = mx;
                intent.move_z = mz;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [55.5 + t * 4.0, 3.8, -53.0 - t * 2.0],
                    look_target: [62.0, 1.7, -61.2],
                    fov_deg: 46.0,
                });
            }
            6 => {
                // Beat 6: Page III Control Arts + Ultimate Triggered + Calligraphic Combo Stamp!
                caption = "七 · 绝学倾泻 · 圆形印珠触发、连击印章与跨页供物冷却帘";
                controller_badge = None;
                ensure_full_rage = true;
                if cf == 2 {
                    intent.page_delta = 1;
                }
                if cf == 10 {
                    intent.trigger_ultimate = true;
                }
                if cf == 19 || cf == 20 {
                    intent.select_slot = Some(2);
                    intent.trigger_held = true;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [67.0 - t * 4.5, 4.4, -52.0 - t * 3.0],
                    look_target: [62.0, 1.9, -61.5],
                    fov_deg: 48.0,
                });
            }
            7 => {
                // Beat 7: Bianjing Imperial Boulevard in Full International `EN` Mode!
                caption = "八 · 国际英文化 · 汴京御街全英文HUD、天时药丸与增益托盘";
                controller_badge = Some(
                    "M43 Full EN Mode · Clear Sunlit + Beggar Crest + I/II/III Deck + Buff Tray",
                );
                self.locale_override = Some(jianghu_core::UiLocale::En);
                time_of_day = 0.36;
                if cf == 0 {
                    intent.travel_region = Some(5); // BianjingMetro
                } else if cf == 1 {
                    teleport_mm = Some((111_000, 117_000));
                    teleport_floor = Some(0);
                }
                if cf >= 2 {
                    let (mx, mz) = steer_to(w, 111_200, 102_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [104.5 + t * 7.0, 5.2, 120.0 - t * 5.0],
                    look_target: [111.5, 2.3, 95.0],
                    fov_deg: 48.0,
                });
            }
            8 => {
                // Beat 8: Suzhou Peach-Blossom Terrace (`Bilingual`) — cycle Menpai to Dali Tianlong crest!
                caption = "九 · 姑苏双语 · 门派切换（大理天龙徽章）与中英双语HUD";
                controller_badge =
                    Some("M43 Bilingual HUD · Dali Tianlong Sect Crest + Suzhou Pavilion");
                self.locale_override = Some(jianghu_core::UiLocale::Bilingual);
                time_of_day = 0.34;
                if cf == 0 {
                    intent.travel_region = Some(8); // SuzhouPeachTerrace
                    intent.cycle_menpai = true;
                } else if cf == 1 {
                    teleport_mm = Some((0, 168_000));
                }
                if cf >= 2 {
                    let (mx, mz) = steer_to(w, 0, 156_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-10.5 + t * 5.0, 3.6, 173.0 - t * 4.0],
                    look_target: [0.0, 3.1, 146.0],
                    fov_deg: 48.0,
                });
            }
            9 => {
                // Beat 9: Wudang Sacred Peak — Golden Dusk (`暮霭 · 晚照` pill) + Wudang Sect Crest!
                caption = "十 · 武当晚照 · 暮霭天时药丸、武当徽章与悬崖云台";
                controller_badge =
                    Some("M43 Dusk Palette · Wudang Sect Crest + Golden Dusk Weather Pill");
                time_of_day = 0.64;
                if cf == 0 {
                    intent.travel_region = Some(4); // WudangPeak
                    intent.cycle_menpai = true;
                } else if cf == 1 {
                    teleport_mm = Some((-115_000, 92_000));
                }
                if cf >= 2 {
                    let (mx, mz) = steer_to(w, -115_000, 82_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-103.0 - t * 4.0, 12.2, 101.0 - t * 6.0],
                    look_target: [-116.0, 7.6, 74.0],
                    fov_deg: 48.0,
                });
            }
            10 => {
                // Beat 10: Golden-Dusk `州桥夜市` — Warm Lantern Market + HUD Contrast Audit
                caption = "十一 · 州桥夜市 · 暖暮灯火下的高可读墨底界面与增益托盘";
                controller_badge =
                    Some("M43 Golden-Dusk Readability · Zhouqiao Night Market Gastronomy");
                time_of_day = 0.66;
                if cf == 0 {
                    intent.travel_region = Some(0); // QingheTown
                } else if cf == 1 {
                    teleport_mm = Some((-4_400, 20_900));
                }
                if cf >= 2 {
                    let (mx, mz) = steer_to(w, -3_800, 22_900);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-6.4 + t * 3.5, 2.35, 20.2 + t * 0.4],
                    look_target: [-4.2, 1.56, 25.0],
                    fov_deg: 48.0,
                });
            }
            11 => {
                // Beat 11: Lantern Night `清河虹桥` (`夜灯 · 星辉`) — Roaring `天下无狗` Dragon Climax!
                caption = "十二 · 虹桥夜战 · 夜灯天时、天下无狗苍龙与满蓄圆形宝珠";
                controller_badge = None;
                time_of_day = 0.78;
                ensure_full_rage = true;
                if cf == 0 {
                    teleport_mm = Some((-3_400, 8_200));
                }
                if cf >= 2 {
                    let (mx, mz) = steer_to(w, 3_200, 6_400);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                if cf == 14 {
                    intent.cast_menpai_skill = Some(0); // Tianxia Wugou
                }
                if cf == 21 || cf == 22 {
                    intent.select_slot = Some(0);
                    intent.trigger_held = true;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-10.8 + t * 5.0, 4.4, 18.2 - t * 2.0],
                    look_target: [0.6, 2.1, 4.2],
                    fov_deg: 50.0,
                });
            }
            12 => {
                // Beat 12: `KeyC` Art-Scroll (`ZH`) — NEW Painted *Qianli Jiangshan* 3D Studio Backdrop!
                caption = "十三 · 侠客行卷 · 全新《千里江山图》3D侠像画屏背景（中文）";
                controller_badge = None;
                time_of_day = 0.32;
                drawer_open = true;
                drawer_tab = Some(0);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-5.4, 2.8, 10.6],
                    look_target: [-4.0, 1.95, 1.0],
                    fov_deg: 46.0,
                });
            }
            13 => {
                // Beat 13: `KeyC` Art-Scroll (`EN`) — Full International Mode + Painted Studio Backdrop!
                caption = "十四 · 国际行卷 · 全英文人物装备卷轴与青绿山水3D展台";
                controller_badge = None;
                self.locale_override = Some(jianghu_core::UiLocale::En);
                time_of_day = 0.32;
                drawer_open = true;
                drawer_tab = Some(0);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-5.4, 2.8, 10.6],
                    look_target: [-4.0, 1.95, 1.0],
                    fov_deg: 46.0,
                });
            }
            14 => {
                // Beat 14: `KeyM` Real-SRTM Empire Atlas (`Bilingual`) — Zero HUD Leak
                caption = "十五 · 舆图双语 · 实测SRTM宋境总图与零侧漏背景HUD";
                controller_badge = None;
                self.locale_override = Some(jianghu_core::UiLocale::Bilingual);
                time_of_day = 0.32;
                world_map_view = Some((0.54, [-12.0, 8.0], 18));
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-5.4, 2.8, 10.6],
                    look_target: [-4.0, 1.95, 1.0],
                    fov_deg: 46.0,
                });
            }
            _ => {
                // Beat 15: `KeyM` Real-SRTM Empire Atlas (`EN` Full International Mode!)
                caption = "十六 · 国际舆图 · 全英文筛选按钮、缩放预设与实测SRTM总图";
                controller_badge = None;
                self.locale_override = Some(jianghu_core::UiLocale::En);
                time_of_day = 0.32;
                world_map_view = Some((0.54, [8.0, 2.0], 0));
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-5.4, 2.8, 10.6],
                    look_target: [-4.0, 1.95, 1.0],
                    fov_deg: 46.0,
                });
            }
        }

        let keyframe_name = (cf == 30).then(|| format!("m43_{beat:02}.png"));

        ShowcaseStep {
            intent,
            caption,
            target_zoom: 1.12,
            target_orbit_rad: 0.0,
            time_of_day,
            day_number: 1 + (beat / 4) as u16,
            camera_focus_override: None,
            teleport_mm,
            teleport_floor,
            drawer_open,
            drawer_tab,
            ensure_full_rage,
            world_map_view,
            keyframe_name,
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target: false,
            cg_plate: None,
            controller_badge,
            archviz_pose,
        }
    }

    /// M44 Final 16-Cohort Multi-Cohort Visual QA + Continuous High-Fidelity Blender 5.3 Hero PBR
    /// Asset Refinement Showcase (`960` frames = `16 × 60`f cohorts, apples-to-apples vs M42).
    fn eval_asset_refinement_m44_showcase(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let mut step = self.eval_multi_cohort_qa_m42_showcase(f, w);
        let cohort = (f / 60).min(15);
        let cf = f % 60;
        let t = cf as f32 / 60.0;
        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m42_", "m44_");
        }
        // Frame our 6 brand-new M44 Blender 5.3 Hero PBR GLBs cleanly inside key cohorts!
        match cohort {
            0 => {
                step.caption = "M44 队列 1A · 行者与北宋翘檐宫灯柱 · 精雕石座暖丝宫灯实装";
                step.controller_badge =
                    Some("M44 Asset Refinement · Street Archway Lantern + M43 MMORPG HUD");
                if cf == 3 {
                    step.intent.cook_recipe = Some(0); // Activate meal buff so top-right Buff Tray gleams!
                }
            }
            1 => {
                step.caption =
                    "M44 队列 1B · 清明菜果手推车与博山铜鼎 · 12辐木轮、鲜果青鲤与古青铜炉";
                step.controller_badge =
                    Some("M44 Hero GLBs · Market Produce Cart + Patinated Bronze Boshan Brazier");
                step.archviz_pose = stall_portrait(
                    Furnishing::Produce,
                    [-3.4 + t * 1.9, 2.61, -4.10],
                    [-2.27, 0.87],
                    48.,
                );
            }
            2 => {
                step.caption = "M44 队列 2A · 酒楼1F御膳双灶铁釜与总督秘库珍器柜 · 室内高精PBR实装";
                step.controller_badge =
                    Some("M44 Indoor Hero GLBs · Dual-Wok Brick Hearth + Viceroy Treasure Vault");
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-3.4 + t * 0.6, 1.62, -2.5 - t * 0.2],
                    look_target: [-2.4, 1.15, -6.8],
                    fov_deg: 52.0,
                });
            }
            4 => {
                step.caption = "M44 队列 3A · 汴京御街精雕实装 · 宫灯长廊、石狮抱鼓、御灶与菜果车";
                step.controller_badge = Some(
                    "M44 Bianjing Boulevard · 4 Palace Lanterns + Stone Lions + Produce Cart + Hearth",
                );
            }
            5 => {
                step.caption = "M44 队列 3B · 樊楼石狮抱鼓与市集手推车 · 近景高精雕刻与墨底名牌";
                step.controller_badge = Some(
                    "M44 Bianjing Close-Up · Carved Stone Lions + Produce Cart + Boshan Brazier",
                );
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [112.4 - t * 3.2, 2.45, 111.4 - t * 2.2],
                    look_target: [106.8, 1.25, 105.6],
                    fov_deg: 46.0,
                });
            }
            10 => {
                step.caption = "M44 队列 6A · 武当紫霄云台 · 鎏金博山铜鼎双炉与悬崖道观";
                step.controller_badge =
                    Some("M44 Wudang Sanctuary · Twin Gilded Boshan Tripod Braziers");
            }
            11 => {
                step.caption = "M44 队列 6B · 听风悬城 · 镇关双石狮、博山铜鼎与绝壁雄关";
                step.controller_badge =
                    Some("M44 Windcliff Citadel · Guardian Stone Lions + Twin Boshan Braziers");
            }
            12 => {
                step.caption = "M44 队列 7A · 州桥夜市 · 暖暮宫灯柱、御膳铁釜、菜果车与北宋活民";
                step.controller_badge = Some(
                    "M44 Zhouqiao Night Market · Palace Lanterns + Imperial Hearth + Produce Cart",
                );
            }
            14 => {
                step.caption = "M44 队列 8A · 侠客行卷 · 《千里江山图》3D侠像画屏与双语国际化";
            }
            15 => {
                step.caption = "M44 队列 8B · 舆图大观 · 零穿帮实测SRTM宋境总图与中英切换";
            }
            _ => {}
        }
        step
    }

    /// M45 Autonomous Living Engine Showcase (`720` frames = `16 × 45`f beats @ `1920×1080`):
    /// showcases live 13-thinker Desiring-Function autonomous whispers across Qinghe's 32 living
    /// citizens, Winehouse 1F, Zhouqiao Night Market, Bianjing Imperial Boulevard, Suzhou,
    /// Wudang Sanctuary, lantern-lit Hongqiao climax, and `KeyC` Life/Biopic ledger.
    fn eval_autonomous_living_m45_showcase(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let beat = (f / 45).min(15);
        let cf = f % 45;
        let mapped_f = beat * 60 + (cf * 60) / 45;
        let mut step = self.eval_asset_refinement_m44_showcase(mapped_f, w);
        step.keyframe_name = (cf == 32).then(|| format!("m45_{beat:02}.png"));
        if cf == 0 {
            step.teleport_mm = None;
            step.teleport_floor = None;
        } else if cf == 1 {
            let s1 = self.eval_asset_refinement_m44_showcase(beat * 60 + 1, w);
            step.intent.travel_region = None;
            step.teleport_mm = s1.teleport_mm;
            step.teleport_floor = s1.teleport_floor;
            if beat == 0 {
                step.teleport_mm = Some((-4_400, 6_600));
            } else if beat == 1 {
                step.teleport_mm = Some((-4_200, 9_400));
            } else if beat == 2 {
                step.teleport_mm = Some((-4_400, -3_600));
            } else if beat == 3 {
                step.teleport_mm = Some((-2_400, -6_200));
                step.teleport_floor = Some(1);
            } else if beat == 9 {
                step.teleport_mm = Some((186_000, -78_000));
            } else if beat == 13 {
                step.teleport_mm = Some((-3_600, 8_200));
            }
        } else {
            step.intent.travel_region = None;
            step.teleport_mm = None;
            step.teleport_floor = None;
        }
        match beat {
            0 => {
                step.caption = "M45 一 · 十三哲自驱民生 · 清河长街活民实时欲望函数决策";
                step.controller_badge = Some(
                    "M45 Autonomous Living · 13-Thinker Drive-Dominant Fusion + Zero-Heap POD",
                );
            }
            1 => {
                step.caption = "M45 二 · 市井百工与雅韵游赏 · 实时【自驱民生】耳语播报";
                step.controller_badge = Some(
                    "M45 Emergent Whispers · Freud Sublimation / Foucault Care / Sontag Aesthetics",
                );
            }
            2 => {
                step.caption = "M45 三 · 酒楼1F庖厨造物 · 御膳双灶铁釜与总督秘库珍器柜";
                step.controller_badge =
                    Some("M45 Matter-Shaping Craft · Winehouse 1F Hearth & Vault");
            }
            4 => {
                step.caption = "M45 五 · 汴京御街自驱生态 · 熙宁物价与供需弹性联动";
                step.controller_badge =
                    Some("M45 Coupled Song Economy · Bianjing Boulevard & Stone Lions");
            }
            12 => {
                step.caption = "M45 十三 · 州桥夜市知音共饮 · 黑格尔互认与暖暮灯火";
                step.controller_badge =
                    Some("M45 Mutual Recognition Feast · Zhouqiao Golden-Dusk Market");
            }
            14 => {
                step.caption = "M45 十五 · 行旅百业与味圣行纪 · 实机自驱队列验证总览";
                step.drawer_open = true;
                step.drawer_tab = Some(6);
            }
            _ => {}
        }
        step
    }

    /// M47 Diegetic Enrichment & Tasteful *Guofeng* Couture Showcase (`720` frames = `16 × 45`f
    /// @ `1920×1080`): close-up inspection of all 6 beveled PBR *Guofeng* GLBs (`流霞披帛锦衣架`,
    /// `幽兰香粉阁`, `雅乐古筝台`, `西湖油纸伞架`, `流光锦绣彩幡`, `花朝宫灯彩楼`) across Qinghe,
    /// Winehouse 1F, Zhouqiao Night Market, Bianjing Boulevard, and Suzhou Peach-Blossom Terrace.
    fn eval_guofeng_couture_m47_showcase(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let beat = (f / 45).min(15);
        let cf = f % 45;
        let mut step = self.eval_autonomous_living_m45_showcase(f, w);
        step.keyframe_name = (cf == 32).then(|| format!("m47_{beat:02}.png"));
        match beat {
            0 => {
                // Close-up Qinghe Street Floral Arch, Silk Banners & Flowing *Pibo* Couture Stand
                if cf == 1 {
                    step.teleport_mm = Some((-4_400, 9_200));
                }
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-2.8, 2.5, 17.8],
                    look_target: [-4.8, 1.8, 9.6],
                    fov_deg: 46.0,
                });
                step.caption = "M47 一 · 清河花朝宫灯彩楼 · 流霞披帛锦衣架与流光彩幡";
                step.controller_badge =
                    Some("M47 Guofeng Couture · Flower-Lantern Arch & Iridescent Pibo Drape");
            }
            1 => {
                // Close-up `幽兰香粉阁` Song Rouge/Perfume Atelier (clean unobstructed angle!)
                if cf == 1 {
                    step.teleport_mm = Some((-1_800, 8_400));
                }
                step.archviz_pose =
                    stall_portrait(Furnishing::Cosmetics, [-0.86, 1.92, 1.88], [0., 1.28], 50.);
                step.caption = "M47 二 · 幽兰香粉阁 · 宋代花露青瓷瓶 · 菱花铜镜与胭脂玉梳";
                step.controller_badge =
                    Some("M47 Beauty & Fragrance Atelier · 70% Song Craft + 30% Guofeng Radiance");
            }
            2 => {
                // Qinghe Winehouse 1F interior with Dual-Wok Hearth, Vault & Indoor Couture Stand
                step.caption = "M47 三 · 酒楼1F雅韵陈设 · 御膳双灶 · 秘库珍器与流霞锦衣架";
                step.controller_badge =
                    Some("M47 Interior Diegetic Dressing · Winehouse 1F Couture & Hearth");
            }
            3 => {
                // Close-up `西湖油纸伞架` & `流霞披帛锦衣架` west curb of Qinghe Street
                if cf == 1 {
                    step.teleport_mm = Some((-5_200, 9_400));
                    step.teleport_floor = Some(0);
                }
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-2.8, 2.0, 12.0],
                    look_target: [-7.5, 1.3, 8.8],
                    fov_deg: 44.0,
                });
                step.caption = "M47 四 · 西湖油纸伞架与流霞披帛 · 绘桃油纸伞 · 团扇与步摇";
                step.controller_badge =
                    Some("M47 West-Lake Parasols & Pibo Couture · Zero Gaudy / High Dignity");
            }
            4 => {
                step.caption = "M47 五 · 汴京御街 · 流光锦绣彩幡 · 雅乐古筝台与香粉阁";
                step.controller_badge =
                    Some("M47 Bianjing Imperial Boulevard · Silk Banners & Guzheng Stage");
            }
            6 => {
                // Suzhou Peach-Blossom Terrace Floral Arch, Pibo Stand & Guzheng Pavilion
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-0.6, 2.6, 169.8],
                    look_target: [0.8, 1.9, 159.4],
                    fov_deg: 46.0,
                });
                step.caption = "M47 七 · 姑苏桃花坞 · 花朝彩楼 · 雅乐古筝与西湖油纸伞";
                step.controller_badge =
                    Some("M47 Suzhou Peach Terrace · Floral Arch, Parasols & Guzheng Dais");
            }
            12 => {
                // Golden-dusk Zhouqiao Night Market `雅乐古筝台` + `花朝宫灯彩楼` + `幽兰香粉阁`
                if cf == 1 {
                    step.teleport_mm = Some((-4_200, 24_200));
                }
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-1.6, 2.4, 30.8],
                    look_target: [-5.2, 1.5, 25.4],
                    fov_deg: 46.0,
                });
                step.caption = "M47 十三 · 州桥夜市暖暮 · 雅乐古筝台 · 花朝宫灯与流霞夜游";
                step.controller_badge =
                    Some("M47 Zhouqiao Dusk · Rosewood Guzheng Stage & Palace Lantern Arch");
            }
            14 => {
                step.caption = "M47 十五 · 侠客行卷 · 千里江山3D华服端详与雅韵气度";
                step.drawer_open = true;
                step.drawer_tab = Some(0);
            }
            _ => {}
        }
        step
    }

    /// M48 Northern Song Material & Item Ontology Network + Parallel Asset Pipeline Showcase
    /// (`720` frames = `16 × 45`f @ `1920×1080`): close-up inspection of all 6 ontology artisan
    /// craft-station GLBs (`宋锦织机坊`, `龙泉青瓷晾坯架`, `琢玉旋车坊`, `西湖焙茶铁锅灶`,
    /// `回春百草药柜`, `生漆茜草染缸坊`) across Qinghe, Bianjing & Suzhou.
    fn eval_ontology_pipeline_m48_showcase(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let beat = (f / 45).min(15);
        let cf = f % 45;
        let mut step = self.eval_guofeng_couture_m47_showcase(f, w);
        step.keyframe_name = (cf == 32).then(|| format!("m48_{beat:02}.png"));
        match beat {
            0 => {
                // The loom is inside the north arcade. The pottery faces the lane.
                if cf == 1 {
                    step.teleport_mm = Some((1_200, 9_000));
                }
                step.archviz_pose =
                    stall_portrait(Furnishing::Loom, [1.47, 2.02, 2.81], [0., 1.17], 46.);
                step.caption = "M48 一 · 清河百工坊 · 北廊宋锦织机";
                step.controller_badge = Some("M48 Artisan Row · Silk drawloom");
            }
            1 => {
                // Canal-side pottery rack.
                if cf == 1 {
                    step.teleport_mm = Some((4_343, 8_908));
                }
                step.archviz_pose =
                    stall_portrait(Furnishing::KilnRack, [-1.51, 2.08, -2.98], [0., 1.01], 44.);
                step.caption = "M48 二 · 清河百工坊 · 龙泉青瓷晾坯架";
                step.controller_badge = Some("M48 Artisan Row · Celadon drying rack");
            }
            3 => {
                // Lacquer vats alongside the tea station.
                if cf == 1 {
                    step.teleport_mm = Some((-6_200, 9_800));
                    step.teleport_floor = Some(0);
                }
                step.archviz_pose = stall_portrait(
                    Furnishing::Roaster,
                    [-2.38, 2.32, -3.40],
                    [-1.09, 1.19],
                    48.,
                );
                step.caption = "M48 四 · 西湖焙茶灶与生漆茜草染缸坊";
                step.controller_badge = Some("M48 Artisan Row · Tea roaster and dye vats");
            }
            4 => {
                // Bianjing Artisan Boulevard showing Kiln Rack, Jade Lathe & Apothecary Cabinet
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [110.8, 2.5, 118.4],
                    look_target: [110.6, 1.4, 112.0],
                    fov_deg: 46.0,
                });
                step.caption = "M48 五 · 汴京百工御街 · 零牛鞭Base-Stock漕运海舶补给网";
                step.controller_badge =
                    Some("M48 Zero-Bullwhip Base-Stock · 2d Post-Road / 4d Canal / 12d Maritime");
            }
            6 => {
                // Suzhou Terrace with Silk Loom & Lacquer Dye Vats framing the floral archway
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [0.4, 2.8, 169.4],
                    look_target: [0.2, 1.6, 159.4],
                    fov_deg: 48.0,
                });
                step.caption = "M48 七 · 姑苏桑梓染织 · 宋锦织机 · 茜草染缸与花朝彩楼";
                step.controller_badge =
                    Some("M48 Jiangnan Silk Ontology · Loom + Dye Vats + Guofeng Couture");
            }
            14 => {
                step.caption = "M48 十五 · 侠客行卷 · 行旅市井与六层物产本体检验";
                step.drawer_open = true;
                step.drawer_tab = Some(7);
            }
            _ => {}
        }
        step
    }

    /// M49 Final Integrated Lore & Biopic Narrative Odyssey Showcase (`720` frames = `16 × 45`f
    /// @ `1920×1080`): grand synthesis of M45 Autonomous Living, M46 Zero-Relayout HUD,
    /// M47 Tasteful *Guofeng* Couture, M48 Parallel Ontology Craft Stations, and M49 Chronicle +
    /// 7-Act Culinary Biopic (`KeyC` Tab 8 `味圣·行纪` & `KeyM` SRTM Empire Atlas).
    fn eval_living_odyssey_m49_showcase(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let beat = (f / 45).min(15);
        let cf = f % 45;
        let mut step = self.eval_guofeng_couture_m47_showcase(f, w);
        step.keyframe_name = (cf == 32).then(|| format!("m49_{beat:02}.png"));
        match beat {
            0 => {
                // Qinghe Grand Boulevard: Floral Arch, Silk Banners, Pibo Couture & Autonomous Citizens
                step.caption = "M49 一 · 清河编年开篇 · 花朝彩楼 · 流霞披帛与自驱活民";
                step.controller_badge =
                    Some("M49 Final Odyssey · M45 Living + M47 Guofeng Arch + M48 Stations");
            }
            1 => {
                // Canal pottery, approached from the opposite end of the lane.
                if cf == 1 {
                    step.teleport_mm = Some((4_343, 8_908));
                }
                step.archviz_pose =
                    stall_portrait(Furnishing::KilnRack, [1.19, 1.83, -3.15], [0., 0.93], 44.);
                step.caption = "M49 二 · 清河百工坊 · 龙泉青瓷";
                step.controller_badge = Some("M49 Artisan Row · Longquan celadon");
            }
            3 => {
                // The parasols sit on the same edge of the canal.
                if cf == 1 {
                    step.teleport_mm = Some((-5_200, 9_400));
                    step.teleport_floor = Some(0);
                }
                step.archviz_pose =
                    stall_portrait(Furnishing::Parasols, [1.90, 2.07, -3.76], [0., 1.30], 44.);
                step.caption = "M49 四 · 河街伞铺 · 西湖油纸伞";
                step.controller_badge = Some("M49 Canal street · Oiled-paper parasols");
            }
            4 => {
                // Bianjing Imperial Boulevard full synthesis
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [110.8, 2.5, 118.4],
                    look_target: [110.6, 1.4, 112.0],
                    fov_deg: 46.0,
                });
                step.caption = "M49 五 · 汴京御街全览 · 百工工坊 · 锦绣彩幡与熙宁商市";
                step.controller_badge =
                    Some("M49 Bianjing Metropolis · Full Integrated M45-M49 World");
            }
            6 => {
                // Suzhou Peach-Blossom Terrace: Floral Arch, Pibo, Parasols, Silk Loom, Dye Vats & Guzheng
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [0.4, 2.8, 169.4],
                    look_target: [0.2, 1.6, 159.4],
                    fov_deg: 48.0,
                });
                step.caption = "M49 七 · 姑苏桃花坞 · 桑梓染织 · 雅乐古筝与花朝盛景";
                step.controller_badge =
                    Some("M49 Suzhou Terrace · Complete Craft-to-Couture Living Ecosystem");
            }
            12 => {
                // Zhouqiao Golden-Dusk Guzheng Stage + Lantern Market
                step.caption = "M49 十三 · 州桥暖暮雅乐 · 十三弦古筝 · 知音共饮与万家灯火";
                step.controller_badge =
                    Some("M49 Zhouqiao Dusk · Mutual Recognition Feast & Guzheng Acoustics");
            }
            14 => {
                // Open 9th Art-Scroll Tab `味圣·行纪` (7-Act Culinary Biopic & Bergson-Spinoza Exam!)
                step.caption = "M49 十五 · 《味圣行纪》与清河编年 · 八大鲁棒性不变量 8/8 通过";
                step.drawer_open = true;
                step.drawer_tab = Some(8);
            }
            15 => {
                // Finale: SRTM Northern Song 23-Circuit Empire Atlas (`KeyM`)
                step.caption = "M49 十六 · 舆图大观 · 大宋二十三路实测山河与全境闭环终验";
            }
            _ => {}
        }
        step
    }

    /// M51 Tier 2 Live GPU-Rendered Autonomous Visual Patrol Showcase (`720` frames = `16 × 45`f
    /// @ `1920×1080`): proves zero frame-0 gray texture pop-in via full `PbrTriple` + HM08 readiness
    /// barrier, showcases the new woven Northern Song obsidian-silk damask `KeyC` (`侠客行卷`)
    /// backdrop, and drives the live Bevy client using all 5 `AutonomousPlayerBot` personas from
    /// `jianghu_sim::playtester`!
    fn eval_autonomous_visual_patrol_m51_showcase(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let beat = (f / 45).min(15);
        let cf = f % 45;
        let mut step = self.eval_living_odyssey_m49_showcase(f, w);
        step.keyframe_name = (cf == 32).then(|| format!("m51_{beat:02}.png"));

        // Drive live gameplay beats 0..=13 via real `AutonomousPlayerBot::decide_intent(w)`!
        if beat <= 13 && cf >= 3 {
            let bot_idx = match beat {
                0 | 1 | 8 | 9 => 0, // ExplorerParkourist
                4 | 5 | 11 => 1,    // CombatMenpaiFuzzer
                2 | 3 | 6 => 2,     // ArtisanGastronomeBiopic
                7 | 10 => 3,        // SocialOutlawChaosMonkey
                _ => 4,             // LongHorizonSoakBot
            };
            let mut bot_intent = self.m51_bots[bot_idx].decide_intent(w);
            // Let the director manage cross-region transitions cleanly between beats while the
            // bot autonomously steers, leaps, casts menpai skills, cooks, and interacts live!
            bot_intent.travel_region = None;
            bot_intent.reset_raids = false;
            bot_intent.reset_tomb_dungeon = false;
            step.intent = bot_intent;
        }

        match beat {
            0 => {
                // Direct apples-to-apples frame-0 zero-pop-in proof vs `m49_00.png`!
                step.caption = "M51 一 · 零帧灰模彻底消除 · 轻功游侠自驱巡游清河花朝彩楼";
                step.controller_badge =
                    Some("M51 Zero-Pop-In Barrier · Full PbrTriple + HM08 GPU Settle + Live Bot");
            }
            1 => {
                step.caption = "M51 二 · 轻功游侠自驱巡检 · 清河百工青瓷坊与琢玉旋车";
                step.controller_badge = Some("Tier 2 Autonomous Patrol · EXPLORER_PARKOURIST");
            }
            2 => {
                step.caption = "M51 三 · 百工味圣自驱室内巡检 · 清河酒楼一楼双灶与秘库";
                step.controller_badge =
                    Some("Tier 2 Autonomous Patrol · ARTISAN_GASTRONOME_BIOPIC");
            }
            3 => {
                step.caption = "M51 四 · 百工味圣清河西市自驱 · 油纸伞架 · 披帛锦衣与药柜";
                step.controller_badge =
                    Some("Tier 2 Autonomous Patrol · ARTISAN_GASTRONOME_BIOPIC");
            }
            4 => {
                step.caption = "M51 五 · 百战狂侠汴京御街自驱演武 · 门派绝学与兵刃连招";
                step.controller_badge = Some("Tier 2 Autonomous Patrol · COMBAT_MENPAI_FUZZER");
            }
            5 => {
                // Tighter dynamic chase-camera framing Bianjing street architecture & live bot combat!
                step.archviz_pose = None;
                step.target_zoom = 0.66;
                step.target_orbit_rad = 0.0;
                step.caption = "M51 六 · 百战狂侠实机定轴跟拍 · 自动切换门派与实景战斗";
                step.controller_badge = Some("Live Bot Combat Chase · COMBAT_MENPAI_FUZZER");
            }
            6 => {
                step.caption = "M51 七 · 百工味圣姑苏桃花坞自驱 · 宋锦织机 · 染缸与彩楼";
                step.controller_badge = Some("Tier 2 Autonomous Patrol · Suzhou Living Ecosystem");
            }
            7 => {
                step.archviz_pose = None;
                step.target_zoom = 1.15;
                step.target_orbit_rad = 0.0;
                step.caption = "M51 八 · 市井顽徒自驱交互巡检 · 实景饮宴闲聊与百态动作";
                step.controller_badge = Some("Live Bot Social Patrol · SOCIAL_OUTLAW_CHAOS");
            }
            8 => {
                step.caption = "M51 九 · 轻功游侠踏雪轻功巡检 · 屋脊落点与高程楼层零漂移";
                step.controller_badge =
                    Some("Tier 2 Autonomous Patrol · M50 Floor-Level Guard Live");
            }
            9 => {
                step.caption = "M51 十 · 轻功游侠山川官道自驱 · 祁连山脊与多生态实景";
                step.controller_badge = Some("Tier 2 Autonomous Patrol · EXPLORER_PARKOURIST");
            }
            10 => {
                step.caption = "M51 十一 · 市井顽徒官道漫游自驱 · 战马门阶下马防穿模实测";
                step.controller_badge = Some("Tier 2 Autonomous Patrol · M50 Mount Guard Live");
            }
            11 => {
                // Tighter dynamic chase-camera framing Windcliff fortress stone masonry & live combat!
                step.archviz_pose = None;
                step.target_zoom = 0.64;
                step.target_orbit_rad = 0.0;
                step.caption = "M51 十二 · 百战狂侠实机压测 · 粒子特效队列严守上限零泄露";
                step.controller_badge = Some("Live Bot Combat Soak · Zero Queue/Memory Leaks");
            }
            12 => {
                step.caption = "M51 十三 · 百年行者州桥暖暮巡检 · 古筝雅乐与万家灯火";
                step.controller_badge = Some("Tier 2 Autonomous Patrol · LONG_HORIZON_SOAK");
            }
            13 => {
                step.caption = "M51 十四 · 百年行者全境自驱收官 · 零软锁零异常实机验证";
                step.controller_badge =
                    Some("Tier 2 Autonomous Patrol · 0 Anomalies / 0 Softlocks");
            }
            14 => {
                // Direct apples-to-apples proof vs `m49_14.png`: woven Song obsidian-silk damask `KeyC`!
                step.caption = "M51 十五 · 侠客行卷玄墨宋锦团花底纹 · 消除纯色块告警与雅致升级";
                step.drawer_open = true;
                step.drawer_tab = Some(8);
            }
            15 => {
                step.caption = "M51 十六 · 舆图大观 · 实机自驱巡检全境闭环收官";
            }
            _ => {}
        }
        step
    }

    /// M52 Final Full-Stack Integration Showcase (`720` frames = `16 × 45`f @ `1920×1080`):
    /// verifies zero frame-0 pop-in, live autonomous bot gameplay across all Song landmarks
    /// (including Windcliff Citadel stone gatehouse masonry on beat 11!), and surfaces live M45
    /// Autonomous Living (32 citizens) + M48 6-Layer Item Ontology & Zero-Bullwhip Supply metrics
    /// directly inside `KeyC` (`行旅·百业` in both Bilingual & EN locales!) and `KeyM` (`舆图大观`).
    fn eval_full_integration_m52_showcase(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let beat = (f / 45).min(15);
        let cf = f % 45;
        let mut step = self.eval_autonomous_visual_patrol_m51_showcase(f, w);
        step.keyframe_name = (cf == 32).then(|| format!("m52_{beat:02}.png"));

        match beat {
            0 => {
                step.caption = "M52 一 · 零灰模全量PBR终验 · 清河花朝彩楼与自驱游侠";
                step.controller_badge =
                    Some("M52 Final Integration · Zero Frame-0 Pop-In + Live Bot");
            }
            11 => {
                // Keep monumental Windcliff Citadel stone gatehouse ArchViz framing while live
                // CombatMenpaiFuzzer executes skills in the courtyard (eliminates flat outer apron!)
                let m49_11 = self.eval_living_odyssey_m49_showcase(f, w);
                step.archviz_pose = m49_11.archviz_pose;
                step.caption = "M52 十二 · 听风悬城雄关石垒 · 百战狂侠实机绝学演武";
                step.controller_badge =
                    Some("M52 Windcliff Iron Citadel · Stone Masonry + Live Bot Combat");
            }
            13 => {
                // Showcase M45 Autonomous Living + M48 6-Layer Item Ontology in KeyC `行旅·百业` (Bilingual)!
                self.locale_override = Some(jianghu_core::UiLocale::Bilingual);
                step.intent = PlayerIntent::default();
                step.drawer_open = true;
                step.drawer_tab = Some(4); // DrawerTab::Life (`行旅·百业`)
                step.caption = "M52 十四 · 侠客行卷·百业本体 · 自驱民生32活民×六层物产补给网(中英)";
                step.controller_badge =
                    Some("M52 KeyC Tab Life (Bilingual) · Live M45 Living + M48 Supply DAG");
            }
            14 => {
                // Verify 100% zero-wrap English (`UiLocale::En`) i18n parity on KeyC `Trade` (`行旅·百业`)!
                self.locale_override = Some(jianghu_core::UiLocale::En);
                step.intent = PlayerIntent::default();
                step.drawer_open = true;
                step.drawer_tab = Some(4); // DrawerTab::Life (`Trade`)
                step.caption =
                    "M52 十五 · KeyC Living & Ontology Supply (EN Parity · Silk Backdrop)";
                step.controller_badge =
                    Some("M52 KeyC Tab Trade (EN) · Full i18n Parity + Song Silk Damask");
            }
            15 => {
                // Finale: SRTM Empire Atlas (`KeyM`) with live M48 Supply & M45 Living dossier card!
                self.locale_override = Some(jianghu_core::UiLocale::Bilingual);
                step.caption = "M52 十六 · 舆图大观终验 · 二十三路SRTM山河×本体补给与自驱民生卡";
            }
            _ => {}
        }
        step
    }

    /// M55 Sacred Martial Mountains, Mountain-Climbing Ordeal & SOTA Visual Critic Showcase
    /// (`720` frames = `16 × 45`f @ `1920×1080`):
    ///   - Beats 0..=5: **Mt. Huashan (`西岳华山`, 0 -> 32 m)** — Trailhead Paifang, `回心石亭`,
    ///     live-bot `千尺幢` iron-chain climb, `苍龙岭` knife-edge ridge over valley mist,
    ///     `华山派` Sword-Sect compound & `思过崖` sunset monolith granite spires!
    ///   - Beats 6..=11: **Mt. Emei (`峨眉金顶`, 0 -> 36 m)** — `清音阁` twin waterfalls,
    ///     live-bot `九十九道拐` ascent, `洗象池` rest pavilion, `雷洞坪` cloud-piercing stairs,
    ///     gilded bronze `金顶华藏殿`, and `舍身崖` overlook gazing across the volumetric
    ///     Golden Sea of Clouds & luminous `峨眉佛光` Brocken Spectre!
    ///   - Beat 12: **Mt. Wudang (`武当紫霄`)** sacred martial peak trinity!
    ///   - Beat 13: **Windcliff Iron Citadel** outer apron micro-foliage & boulder breakup fix!
    ///   - Beat 14–15: **`KeyC` (`行旅·百业`)** woven silk damask + **`KeyM` (`舆图大观`)** Regional
    ///     Topographic Scroll highlighting Mt. Huashan & Mt. Emei landmarks!
    #[allow(clippy::too_many_lines)]
    fn eval_sacred_mountains_m55_showcase(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let beat = (f / 45).min(15);
        let cf = f % 45;
        let mut intent = PlayerIntent::default();
        let mut teleport_mm: Option<(i32, i32)> = None;
        let mut teleport_floor: Option<u8> = None;
        let archviz_pose: Option<ArchVizPose>;
        let mut drawer_open = false;
        let mut drawer_tab: Option<u8> = None;
        let mut world_map_view: Option<(f32, [f32; 2], usize)> = None;
        let time_of_day: f32;
        let mut day_number = 1u16;
        let caption: &'static str;
        let controller_badge: Option<&'static str>;

        match beat {
            0 => {
                // Mt. Huashan Trailhead (`华山玉泉山门`, y = 0 m) gazing up at Paifang & sculpted granite cliffs
                time_of_day = 0.22;
                if cf == 0 {
                    intent.travel_region = Some(9); // WorldRegionId::HuashanPrecipice
                } else if cf == 1 {
                    teleport_mm = Some((-202_000, 202_200));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -202_000, 196_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-196.2, 3.2, 208.2],
                    look_target: [-202.0, 13.8, 174.0],
                    fov_deg: 50.0,
                });
                caption = "M55 一 · 西岳华山 · 玉泉山门仰望花岗岩绝壁千仞";
                controller_badge =
                    Some("Mt. Huashan Trailhead (0 -> 32 m) · Mesozoic Granite Batholith");
            }
            1 => {
                // Mt. Huashan Tier 1: `回心石亭` Cantilevered Pilgrim Rest Pavilion (y = 9.0 m)
                time_of_day = 0.28;
                if cf == 0 {
                    teleport_mm = Some((-200_400, 177_600));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -201_200, 175_200);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-195.8, 12.6, 181.2],
                    look_target: [-202.0, 11.4, 172.0],
                    fov_deg: 48.0,
                });
                caption = "M55 二 · 华山回心亭 · 崖松炉火歇脚与千尺幢峡口";
                controller_badge =
                    Some("Huashan Turn-Back-Heart Pavilion (9.0 m) · Grip & Chill Recovery");
            }
            2 => {
                // Mt. Huashan Ramp 2: `千尺幢 · 铁索百丈险阶` — Live MountainPilgrimClimber bot ascending!
                // Bright midday sun (`tod = 0.44`) slicing down the granite chasm + golden shrine lanterns!
                time_of_day = 0.44;
                if cf == 0 {
                    teleport_mm = Some((-202_000, 165_200));
                    teleport_floor = Some(0);
                } else {
                    let mut bot_intent = self.m55_climber.decide_intent(w);
                    bot_intent.travel_region = None;
                    intent = bot_intent;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-201.6, 17.8, 165.4],
                    look_target: [-202.0, 23.2, 151.5],
                    fov_deg: 52.0,
                });
                caption = "M55 三 · 华山千尺幢 · 铁索百丈险阶实机登攀苦旅";
                controller_badge =
                    Some("Thousand-Foot Iron-Chain Gorge (9 -> 22 m) · Live Pilgrim Bot");
            }
            3 => {
                // Mt. Huashan Ramp 3: `苍龙岭 · 绝壁刃脊` knife-edge spine over chasm cloud-mist!
                time_of_day = 0.28;
                if cf == 0 {
                    teleport_mm = Some((-202_000, 148_400));
                    teleport_floor = Some(0);
                } else {
                    let mut bot_intent = self.m55_climber.decide_intent(w);
                    bot_intent.travel_region = None;
                    intent = bot_intent;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-194.0, 30.8, 152.0],
                    look_target: [-202.2, 27.2, 138.0],
                    fov_deg: 50.0,
                });
                caption = "M55 四 · 华山苍龙岭 · 绝壁刃脊横风与苍松云霭";
                controller_badge =
                    Some("Canglongling Knife-Edge Spine (22 -> 32 m) · Katabatic Crosswind");
            }
            4 => {
                // Mt. Huashan Summit (`华山派 · 朝阳剑阁`, y = 32.0 m): Sword Stele, Bell, Braziers & Sword Salute!
                time_of_day = 0.64;
                if cf == 0 {
                    teleport_mm = Some((-202_000, 131_600));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -202_000, 128_800);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                    if cf == 22 {
                        intent.cast_menpai_skill = Some(4); // Crisp golden-sword aura salute at Sword Stele!
                    }
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-194.8, 35.6, 136.4],
                    look_target: [-202.4, 34.4, 124.2],
                    fov_deg: 48.0,
                });
                caption = "M55 五 · 华山剑宗绝顶 · 朝阳剑碑、古钟炉鼎与剑气凌霄";
                controller_badge =
                    Some("Huashan Sword-Sect Summit (32.0 m) · Reverence Awe & Sword Stele");
            }
            5 => {
                // Mt. Huashan `思过崖` Golden-Dusk Granite Monolith Spire Vista (y = 32.0 m)
                time_of_day = 0.68;
                if cf == 0 {
                    teleport_mm = Some((-208_800, 126_000));
                    teleport_floor = Some(0);
                } else {
                    intent.aim_x = -600;
                    intent.aim_z = -800;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-202.6, 36.2, 132.4],
                    look_target: [-214.5, 31.8, 113.0],
                    fov_deg: 52.0,
                });
                caption = "M55 六 · 华山思过崖 · 夕照莲花孤峰与千仞峡谷云烟";
                controller_badge =
                    Some("Siguo Cliff Vista (32.0 m) · 46 m Granite Monolith Spires & Mist");
            }
            6 => {
                // Mt. Emei Trailhead (`峨眉清音阁山门`, y = 0 m): Paifang, Stone Stupas & Twin Waterfalls!
                day_number = 2;
                time_of_day = 0.24;
                if cf == 0 {
                    intent.travel_region = Some(10); // WorldRegionId::EmeiCloudSummit
                } else if cf == 1 {
                    teleport_mm = Some((201_000, 202_200));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 201_000, 196_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [194.6, 3.6, 208.4],
                    look_target: [201.0, 13.8, 173.0],
                    fov_deg: 50.0,
                });
                caption = "M55 七 · 峨眉清音山门 · 石经幢、银杏古道与双崖飞瀑";
                controller_badge =
                    Some("Mt. Emei Trailhead (0 -> 36 m) · Sichuan Cloud-Forest Pilgrimage");
            }
            7 => {
                // Mt. Emei Ramp 1: `九十九道拐 · 蜀山苍翠竹阶` — Live Pilgrim Bot ascending!
                day_number = 2;
                time_of_day = 0.26;
                if cf == 0 {
                    teleport_mm = Some((201_000, 191_800));
                    teleport_floor = Some(0);
                } else {
                    let mut bot_intent = self.m55_climber.decide_intent(w);
                    bot_intent.travel_region = None;
                    intent = bot_intent;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [208.6, 9.8, 192.6],
                    look_target: [200.6, 9.2, 177.0],
                    fov_deg: 48.0,
                });
                caption = "M55 八 · 峨眉九十九道拐 · 苍松丹枫石阶与双瀑回声";
                controller_badge =
                    Some("Emei 99 Switchbacks (0 -> 12 m) · Live Mountain Pilgrim Bot");
            }
            8 => {
                // Mt. Emei Tier 1: `洗象池 · 翠泉歇脚亭` (y = 12.0 m)
                day_number = 2;
                time_of_day = 0.28;
                if cf == 0 {
                    teleport_mm = Some((200_200, 174_600));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 198_500, 172_200);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = -400;
                    intent.aim_z = -900;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [208.4, 15.8, 177.8],
                    look_target: [198.2, 15.2, 169.5],
                    fov_deg: 48.0,
                });
                caption = "M55 九 · 峨眉洗象池 · 翠泉石亭歇脚与穿云天梯起阶";
                controller_badge = Some("Elephant-Bathing Spring Pavilion (12.0 m) · Shrine Rest");
            }
            9 => {
                // Mt. Emei Ramp 2: `雷洞坪 · 穿云天梯` soaring straight through the Golden Sea of Clouds!
                day_number = 2;
                time_of_day = 0.66;
                if cf == 0 {
                    teleport_mm = Some((201_000, 156_200));
                    teleport_floor = Some(0);
                } else {
                    let mut bot_intent = self.m55_climber.decide_intent(w);
                    bot_intent.travel_region = None;
                    intent = bot_intent;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [209.6, 30.2, 160.8],
                    look_target: [201.0, 30.6, 143.5],
                    fov_deg: 50.0,
                });
                caption = "M55 十 · 峨眉雷洞坪 · 铁索穿云天梯破开金顶云海";
                controller_badge =
                    Some("Leidongping Cloud-Piercing Steps (12 -> 36 m) · Above Cloud Deck");
            }
            10 => {
                // Mt. Emei Golden Summit Sanctuary (`峨眉派 · 金顶华藏殿`, y = 36.0 m) — ornate gilded front facade!
                day_number = 2;
                time_of_day = 0.68;
                if cf == 0 {
                    teleport_mm = Some((201_000, 125_400));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 201_000, 127_400);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = 1_000;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [193.6, 39.8, 118.4],
                    look_target: [201.0, 40.4, 134.5],
                    fov_deg: 48.0,
                });
                caption = "M55 十一 · 峨眉金顶华藏殿 · 鎏金重檐铜殿与镇山石狮";
                controller_badge =
                    Some("Emei Golden Summit Hall (36.0 m) · Gilded Bronze Sanctuary");
            }
            11 => {
                // Mt. Emei `舍身崖` Cantilevered Overlook gazing over Volumetric Golden Sea of Clouds & Gossamer `佛光`!
                day_number = 2;
                time_of_day = 0.72;
                if cf == 0 {
                    teleport_mm = Some((201_000, 118_600));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 201_000, 116_600);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [204.2, 38.6, 121.6],
                    look_target: [201.0, 30.8, 100.5],
                    fov_deg: 50.0,
                });
                caption = "M55 十二 · 峨眉舍身崖 · 俯瞰翻涌金顶云海与祥瑞佛光";
                controller_badge =
                    Some("Sheshen Cliff Overlook (36.0 m) · Golden Sea of Clouds & Buddha Halo");
            }
            12 => {
                // Mt. Wudang `紫霄演武台` (`7.4 m` Taiji Plaza ascending to `10.8 m` `紫霄真武大殿`)!
                day_number = 3;
                time_of_day = 0.25;
                if cf == 0 {
                    intent.travel_region = Some(4); // WorldRegionId::WudangPeak
                } else if cf == 1 {
                    teleport_mm = Some((-116_000, 81_200));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -116_000, 75_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-107.6, 13.8, 86.8],
                    look_target: [-116.0, 12.6, 63.0],
                    fov_deg: 48.0,
                });
                caption = "M55 十三 · 武当紫霄绝顶 · 太极演武云台与三大仙山交辉";
                controller_badge =
                    Some("Mt. Wudang Zixiao Peak (7.4 -> 10.8 m) · Sacred Mountain Trinity");
            }
            13 => {
                // Windcliff Iron Citadel outer apron micro-foliage & boulder breakup verification (0 stuck frames!)
                day_number = 3;
                time_of_day = 0.64;
                if cf == 0 {
                    intent.travel_region = Some(6); // WorldRegionId::WindcliffCitadel
                } else if cf == 1 {
                    teleport_mm = Some((-125_500, -76_500));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -121_500, -76_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-118.2, 4.4, -67.2],
                    look_target: [-124.0, 4.8, -86.5],
                    fov_deg: 48.0,
                });
                caption = "M55 十四 · 听风悬城外坪修缮 · 山石崖松错落与玄铁雄关";
                controller_badge =
                    Some("Windcliff Apron Fix Verification · Boulders + Cliff Pines + Citadel");
            }
            14 => {
                // KeyC (`侠客行卷 · 行旅百业`) woven silk damask backdrop + live Living & Ontology telemetry
                day_number = 3;
                time_of_day = 0.64;
                self.locale_override = Some(jianghu_core::UiLocale::Bilingual);
                drawer_open = true;
                drawer_tab = Some(4); // DrawerTab::Life
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-118.2, 4.4, -67.2],
                    look_target: [-124.0, 4.8, -86.5],
                    fov_deg: 48.0,
                });
                caption = "M55 十五 · 侠客行卷·百业本体 · 宋锦团花底纹与全栈民生检验";
                controller_badge =
                    Some("KeyC Scroll (Bilingual) · M45 Living + M48 Supply + M54 Mountains");
            }
            _ => {
                // Finale: KeyM Regional Topographic Scroll showcasing BOTH Mt. Huashan & Mt. Emei landmarks!
                day_number = 3;
                time_of_day = 0.64;
                self.locale_override = Some(jianghu_core::UiLocale::Bilingual);
                world_map_view = Some((0.88, [0.0, 118.0], 22)); // Regional Shan-Shui scroll, `峨眉金顶 · 华藏云海` selected!
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-118.2, 4.4, -67.2],
                    look_target: [-124.0, 4.8, -86.5],
                    fov_deg: 48.0,
                });
                caption = "M55 十六 · 舆图大观 · 西岳华山与峨眉金顶山川地标全览";
                controller_badge =
                    Some("KeyM Shan-Shui Regional Scroll · Huashan & Emei Landmarks Live");
            }
        }

        ShowcaseStep {
            intent,
            caption,
            target_zoom: 1.0,
            target_orbit_rad: 0.0,
            time_of_day,
            day_number,
            camera_focus_override: None,
            teleport_mm,
            teleport_floor,
            drawer_open,
            drawer_tab,
            ensure_full_rage: false,
            world_map_view,
            keyframe_name: (cf == 32).then(|| format!("m55_{beat:02}.png")),
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target: false,
            cg_plate: None,
            controller_badge,
            archviz_pose,
        }
    }

    /// M58 Flagship Showcase (`720` frames = `16 × 45`f @ `1920×1080`, `24.0 s`):
    /// Region 12 `泉州刺桐港 · 市舶司` (*Fuchuan* junks, Kaiyuan twin stone pagodas, Customs Hall,
    /// cranes & deep-water timber jetties), all 6 Northern Song dynamic weather regimes (Clear,
    /// Mountain Mist, Jiangnan Rain, Alpine Snow, Monsoon Squall, Golden Afterglow), M57 Sacred
    /// Mountain Menpai Boss Sparring Trials (`风清玄 · 华山剑圣` & `灭绝静慧 · 峨眉宗师`) with active
    /// Raid Boss Bar + summit telegraphs + aerial *Qinggong* counters, AgX rim-lit chiaroscuro,
    /// `KeyC` Bilingual Scroll, and `KeyM` 12-Region Shan-Shui Atlas selecting `泉州刺桐港`!
    #[allow(clippy::too_many_lines)]
    fn eval_maritime_weather_boss_m58_showcase(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let beat = (f / 45).min(15);
        let cf = f % 45;
        let mut intent = PlayerIntent::default();
        let mut teleport_mm: Option<(i32, i32)> = None;
        let mut teleport_floor: Option<u8> = None;
        let mut drawer_open = false;
        let mut drawer_tab: Option<u8> = None;
        let mut world_map_view: Option<(f32, [f32; 2], usize)> = None;
        let mut lock_on_target = false;
        let mut ensure_full_rage = false;
        let mut day_number: u16 = 1;
        let time_of_day: f32;
        let archviz_pose: Option<ArchVizPose>;
        let caption: &'static str;
        let controller_badge: Option<&'static str>;

        match beat {
            0 => {
                // Region 12 Quanzhou Maritime Port Grand Plaza: Paifang -> 市舶司 Hall -> Twin 17m Kaiyuan Pagodas!
                time_of_day = 0.24;
                if cf == 0 {
                    intent.travel_region = Some(11); // WorldRegionId::QuanzhouPort
                    intent.set_weather = Some(0); // ClearSunlit
                } else if cf == 1 {
                    teleport_mm = Some((54_000, -142_500));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 54_000, -148_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [43.5, 8.2, -133.5],
                    look_target: [54.5, 4.8, -162.0],
                    fov_deg: 50.0,
                });
                caption = "M58 一 · 泉州刺桐港 · 市舶司燕尾脊官署与东西开元石塔";
                controller_badge =
                    Some("Region 12 Quanzhou Maritime Port · Shibosi Hall & Twin 17m Pagodas");
            }
            1 => {
                // West Deep-Water Timber Jetty: Harbor Cranes, Spice/Silk Crates & Moored Song *Fuchuan* Junk!
                time_of_day = 0.26;
                if cf == 0 {
                    intent.set_weather = Some(0);
                    teleport_mm = Some((40_000, -172_500));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 40_000, -184_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = -400;
                    intent.aim_z = -900;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [48.6, 5.4, -170.5],
                    look_target: [33.8, 4.4, -184.5],
                    fov_deg: 48.0,
                });
                caption = "M58 二 · 刺桐西栈桥 · 绞盘吊机、瓷帛货箱与大宋远洋福船";
                controller_badge =
                    Some("West Timber Jetty · Harbor Cranes & 22m Song Fuchuan Ocean Junk");
            }
            2 => {
                // Quanzhou Harbor Bay Hero Panorama: All 3 Wave-Rocking Ocean *Fuchuan* Junks on South China Sea!
                time_of_day = 0.28;
                if cf == 0 {
                    intent.set_weather = Some(0);
                    teleport_mm = Some((68_000, -174_000));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 68_000, -184_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = -500;
                    intent.aim_z = -860;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [77.5, 9.8, -166.0],
                    look_target: [51.0, 3.6, -196.5],
                    fov_deg: 52.0,
                });
                caption = "M58 三 · 刺桐碧湾全景 · 三艘远洋福船扬帆破浪与海丝通商";
                controller_badge =
                    Some("Quanzhou Bay Panorama · 3 Wave-Rocking Fuchuan Junks & Song Water");
            }
            3 => {
                // Monsoon Squall (`南海季风骤雨`) over Quanzhou Harbor: Slanted 3D Rain, Wet Jetty & Rolling Swell!
                time_of_day = 0.34;
                if cf == 0 {
                    intent.set_weather = Some(4); // MonsoonSquall
                    teleport_mm = Some((40_000, -179_000));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 40_000, -188_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = -350;
                    intent.aim_z = -920;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [48.2, 5.2, -174.0],
                    look_target: [34.0, 4.2, -189.0],
                    fov_deg: 48.0,
                });
                caption = "M58 四 · 南海季风骤雨 · 刺桐港斜风急雨与怒涛摇曳福船";
                controller_badge =
                    Some("Dynamic Weather · Monsoon Squall (SE Trade Gale + 3D Rain Streaks)");
            }
            4 => {
                // Jiangnan Spring Rain (`江南春雨`) over Region 9 Suzhou Peach-Blossom Terrace!
                day_number = 2;
                time_of_day = 0.32;
                if cf == 0 {
                    intent.travel_region = Some(8); // WorldRegionId::SuzhouPeachTerrace
                    intent.set_weather = Some(2); // JiangnanRain
                } else if cf == 1 {
                    teleport_mm = Some((0, 169_500));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 0, 161_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-8.6, 5.2, 174.5],
                    look_target: [0.6, 2.8, 154.0],
                    fov_deg: 48.0,
                });
                caption = "M58 五 · 姑苏江南春雨 · 桃花坞烟雨画舫与湿润青石古街";
                controller_badge =
                    Some("Dynamic Weather · Jiangnan Rain over Suzhou Peach-Blossom Terrace");
            }
            5 => {
                // Alpine Snowfall (`高山飞雪`) drifting over Mt. Huashan `苍龙岭` with Rim-Lit Hero Ascent!
                day_number = 2;
                time_of_day = 0.28;
                if cf == 0 {
                    intent.travel_region = Some(9); // WorldRegionId::HuashanPrecipice
                    intent.set_weather = Some(3); // AlpineSnow
                } else if cf == 1 {
                    teleport_mm = Some((-202_000, 148_400));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -202_000, 138_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-194.2, 30.6, 151.8],
                    look_target: [-202.0, 27.2, 138.0],
                    fov_deg: 50.0,
                });
                caption = "M58 六 · 华山苍龙飞雪 · 高山瑞雪飘零与三点逆光行者剪影";
                controller_badge =
                    Some("Dynamic Weather · Alpine Snowfall + M57 HeroRimLight Ascent");
            }
            6 => {
                // M57 Mt. Huashan 32.0m Boss Sparring Trial — Opening Clash vs `风清玄 · 华山剑圣` (zero stele occlusion!)
                day_number = 2;
                time_of_day = 0.26;
                lock_on_target = true;
                if cf == 0 {
                    intent.set_weather = Some(1); // MountainMist
                    teleport_mm = Some((-202_000, 125_200));
                    teleport_floor = Some(0);
                } else if cf == 2 {
                    intent.start_mountain_trial = Some(0); // Huashan Sword-Saint!
                } else {
                    let (mx, mz) = steer_to(w, -202_000, 126_400);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if (22..=28).contains(&cf) {
                        intent.guard_held = true;
                    }
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-194.2, 36.2, 132.4],
                    look_target: [-202.0, 33.4, 127.6],
                    fov_deg: 48.0,
                });
                caption = "M58 七 · 华山绝顶论剑 · 风清玄剑圣现身与「独孤破剑环」蓄势";
                controller_badge =
                    Some("M57 Boss Trial · Huashan Sword-Saint (32.0 m) + Active Raid Bar");
            }
            7 => {
                // M57 Mt. Huashan Boss Trial — Aerial *Qinggong* Counter-Strike (+55% Poise Shatter)!
                day_number = 2;
                time_of_day = 0.62;
                lock_on_target = true;
                ensure_full_rage = true;
                if cf == 0 {
                    intent.set_weather = Some(0); // ClearSunlit
                    teleport_mm = Some((-202_000, 125_200));
                    teleport_floor = Some(0);
                } else {
                    let b = &w.mountain_trials.bosses[0];
                    let (mx, mz) = steer_to(w, b.x_mm, b.z_mm);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if cf == 16 {
                        intent.jump_pressed = true; // Qinggong leap!
                    }
                    if cf == 22 {
                        intent.cast_menpai_skill = Some(0); // Tianxia Wugou aerial counter burst!
                    }
                    if (26..=34).contains(&cf) {
                        intent.trigger_held = true;
                    }
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-194.0, 36.2, 133.4],
                    look_target: [-202.0, 33.5, 127.2],
                    fov_deg: 48.0,
                });
                caption = "M58 八 · 凌空御风破剑 · 轻功空中反击(+55%)与剑气震撼山巅";
                controller_badge =
                    Some("M57 Aerial Qinggong Counter (+55% DMG/Poise) vs Huashan Sword-Saint");
            }
            8 => {
                // Mt. Huashan `思过崖` Golden Afterglow (`雨霁晚霞`) Granite Monolith Vista!
                day_number = 2;
                time_of_day = 0.66;
                if cf == 0 {
                    intent.set_weather = Some(5); // GoldenAfterglow
                    teleport_mm = Some((-208_800, 126_000));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -210_200, 125_200);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = -600;
                    intent.aim_z = -800;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-202.4, 36.4, 132.4],
                    look_target: [-214.5, 31.8, 113.0],
                    fov_deg: 52.0,
                });
                caption = "M58 九 · 雨霁晚霞思过崖 · 夕照华山层理花岗孤峰与峡谷云岚";
                controller_badge =
                    Some("Dynamic Weather · Golden Afterglow over Huashan Granite Spires");
            }
            9 => {
                // M57 Mt. Emei 36.0m Boss Sparring Trial — `灭绝静慧 · 峨眉宗师` before `金顶华藏殿`!
                day_number = 3;
                time_of_day = 0.62;
                lock_on_target = true;
                if cf == 0 {
                    intent.travel_region = Some(10); // WorldRegionId::EmeiCloudSummit
                    intent.set_weather = Some(0); // ClearSunlit
                } else if cf == 1 {
                    teleport_mm = Some((201_000, 123_800));
                    teleport_floor = Some(0);
                } else if cf == 2 {
                    intent.start_mountain_trial = Some(1); // Emei Golden Abbot!
                } else {
                    let (mx, mz) = steer_to(w, 201_000, 125_200);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [194.8, 39.2, 119.6],
                    look_target: [201.0, 38.2, 130.5],
                    fov_deg: 46.0,
                });
                caption = "M58 十 · 峨眉金顶问禅 · 灭绝静慧宗师与「佛光普照印」金莲阵";
                controller_badge =
                    Some("M57 Boss Trial · Emei Golden Abbot (36.0 m) + Buddhist Gold Telegraph");
            }
            10 => {
                // M57 Mt. Emei Boss Trial — Martial Climax: `冰魄广寒莲` Frost Lotus vs Golden Abbot (unobstructed west terrace sightline!)
                day_number = 3;
                time_of_day = 0.64;
                lock_on_target = true;
                ensure_full_rage = true;
                if cf == 0 {
                    intent.set_weather = Some(0);
                    teleport_mm = Some((201_000, 124_400));
                    teleport_floor = Some(0);
                } else {
                    let b = &w.mountain_trials.bosses[1];
                    let (mx, mz) = steer_to(w, b.x_mm, b.z_mm);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if cf == 14 {
                        intent.jump_pressed = true;
                    }
                    if cf == 20 {
                        intent.cast_menpai_skill = Some(8); // Emei Frost Lotus Field!
                    }
                    if (25..=34).contains(&cf) {
                        intent.trigger_held = true;
                    }
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [194.6, 39.6, 121.2],
                    look_target: [201.0, 38.2, 129.0],
                    fov_deg: 48.0,
                });
                caption = "M58 十一 · 冰莲映佛光 · 峨眉宗师二阶交锋与鎏金铜殿绝景";
                controller_badge =
                    Some("M57 Emei Climax · Frost-Lotus Domain vs Golden-Summit Abbot");
            }
            11 => {
                // Mt. Emei `舍身崖` Golden Afterglow Sea of Clouds & Gossamer `峨眉佛光`!
                day_number = 3;
                time_of_day = 0.70;
                if cf == 0 {
                    intent.set_weather = Some(5); // GoldenAfterglow
                    teleport_mm = Some((201_000, 118_600));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 201_000, 116_600);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [204.2, 38.6, 121.6],
                    look_target: [201.0, 30.8, 100.5],
                    fov_deg: 50.0,
                });
                caption = "M58 十二 · 晚霞金顶云海 · 舍身崖俯瞰翻涌云涛与瑞光佛环";
                controller_badge =
                    Some("Emei Sheshen Cliff · Golden Afterglow Sea of Clouds & Buddha Halo");
            }
            12 => {
                // Qinghe Rainbow Bridge Golden Chiaroscuro (unobstructed stone bridge approach — zero willow occlusion!)
                day_number = 4;
                time_of_day = 0.56;
                if cf == 0 {
                    intent.travel_region = Some(0); // WorldRegionId::QingheTown
                    intent.set_weather = Some(5); // GoldenAfterglow
                } else if cf == 1 {
                    teleport_mm = Some((-4_200, 14_800));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -4_200, 8_200);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-5.8, 3.6, 20.4],
                    look_target: [-2.4, 1.8, 9.6],
                    fov_deg: 46.0,
                });
                caption = "M58 十三 · 清河虹桥晚霞 · 明暗层次升华与三点轮廓光行者";
                controller_badge =
                    Some("M57 Lighting Calibration · HeroRimLight + Chiaroscuro on Hongqiao");
            }
            13 => {
                // Bianjing Imperial Boulevard (`汴京御街 · 樊楼`) warm sunlit avenue framing (zero empty dusk sky band!)
                day_number = 4;
                time_of_day = 0.44;
                if cf == 0 {
                    intent.travel_region = Some(5); // WorldRegionId::BianjingMetro
                    intent.set_weather = Some(0); // ClearSunlit
                } else if cf == 1 {
                    teleport_mm = Some((111_000, 108_500));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 111_000, 94_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [106.8, 4.8, 111.2],
                    look_target: [111.5, 1.5, 94.0],
                    fov_deg: 46.0,
                });
                caption = "M58 十四 · 汴京御街樊楼 · 大宋帝都高楼天际与明暗光影";
                controller_badge =
                    Some("Bianjing Imperial Avenue · Fanlou Skyline & Calibrated Shadows");
            }
            14 => {
                // KeyC (`侠客行卷 · 行旅百业` Bilingual): Weather, Maritime, Living & Sacred Summits Telemetry!
                day_number = 4;
                time_of_day = 0.62;
                self.locale_override = Some(jianghu_core::UiLocale::Bilingual);
                drawer_open = true;
                drawer_tab = Some(4); // DrawerTab::Life
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [103.5, 5.4, 116.5],
                    look_target: [111.5, 4.6, 89.0],
                    fov_deg: 50.0,
                });
                caption = "M58 十五 · 侠客行卷·百业气象 · 海丝港埠、四季气象与双峰论剑";
                controller_badge =
                    Some("KeyC Scroll (Bilingual) · M56 Weather/Maritime + M57 Summit Trials");
            }
            _ => {
                // Finale: KeyM 12-Region Shan-Shui Atlas selecting Landmark 23 (`泉州刺桐港 · 市舶司`)!
                day_number = 4;
                time_of_day = 0.62;
                self.locale_override = Some(jianghu_core::UiLocale::Bilingual);
                world_map_view = Some((0.86, [28.0, -135.0], 23)); // 泉州刺桐港 · 市舶司 selected!
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [103.5, 5.4, 116.5],
                    look_target: [111.5, 4.6, 89.0],
                    fov_deg: 50.0,
                });
                caption = "M58 十六 · 舆图大观·十二域全览 · 泉州刺桐海丝港埠与万里山河";
                controller_badge =
                    Some("KeyM 12-Region Shan-Shui Atlas · Quanzhou Maritime Port Selected");
            }
        }

        ShowcaseStep {
            intent,
            caption,
            target_zoom: 1.0,
            target_orbit_rad: 0.0,
            time_of_day,
            day_number,
            camera_focus_override: None,
            teleport_mm,
            teleport_floor,
            drawer_open,
            drawer_tab,
            ensure_full_rage,
            world_map_view,
            keyframe_name: (cf == 32).then(|| format!("m58_{beat:02}.png")),
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target,
            cg_plate: None,
            controller_badge,
            archviz_pose,
        }
    }

    /// M61: **Songshan Shaolin Monastery, Maritime Silk Road Voyages & Song Four-Season Living Festivals
    /// Final Verification Showcase** (`720` frames = `24.0 s @ 30 fps 1080p`, 16 beats × 45 frames).
    /// Covers Region 13 Songshan Shaolin (`0 -> 14 -> 26 -> 34 m` Pagoda Forest, *Meihuazhuang*,
    /// `大雄宝殿` & live M59 Shaolin Vajra Abbot `玄慈方丈` duel, `五乳峰 · 达摩面壁石窟`),
    /// M60 Quanzhou Maritime Silk Road live voyages & monsoon tailwinds, all 4 Northern Song seasonal
    /// festivals (`元宵鳌山 / 中秋拜月 / 清明踏青 / 端阳竞渡`) with 3D rising *Kongming* sky-lanterns,
    /// Sacred Mountain Trinity, `KeyC` Bilingual scroll, and `KeyM` 13-Region Shan-Shui Atlas!
    #[allow(clippy::too_many_lines)]
    fn eval_shaolin_voyage_festival_m61_showcase(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let mut intent = PlayerIntent::default();
        let mut teleport_mm: Option<(i32, i32)> = None;
        let mut teleport_floor: Option<u8> = None;
        let mut drawer_open = false;
        let mut drawer_tab: Option<u8> = None;
        let mut ensure_full_rage = false;
        let mut world_map_view: Option<(f32, [f32; 2], usize)> = None;
        let mut lock_on_target = false;
        let mut day_number = 1u16;
        let time_of_day: f32;
        let caption: &'static str;
        let controller_badge: Option<&'static str>;
        let archviz_pose: Option<ArchVizPose>;

        let beat = (f / 45).min(15);
        let cf = f % 45;

        match beat {
            0 => {
                // Region 13 Songshan Shaolin Mountain Gate & UNESCO Pagoda Forest (`少林山门 · 千年塔林`, `0 m`)!
                time_of_day = 0.24;
                if cf == 0 {
                    intent.travel_region = Some(12); // WorldRegionId::SongshanShaolin
                    intent.set_weather = Some(0); // ClearSunlit
                } else if cf == 1 {
                    teleport_mm = Some((-208_000, -142_500));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -208_000, -152_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-197.5, 6.4, -135.8],
                    look_target: [-209.5, 4.4, -152.5],
                    fov_deg: 50.0,
                });
                caption = "M61 一 · 嵩山少林山门 · 千年砖石塔林与古道登阶";
                controller_badge =
                    Some("Region 13 Songshan Shaolin · Mountain Gate & UNESCO Pagoda Forest");
            }
            1 => {
                // Tier 1 (`14.0 m`): `少林禅武坪 · 梅花桩阵` & Bronze Temple Bell (tight heroic martial framing!)
                time_of_day = 0.28;
                if cf == 0 {
                    intent.set_weather = Some(0);
                    teleport_mm = Some((-212_500, -176_800));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -216_000, -178_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = -800;
                    intent.aim_z = -400;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-209.6, 17.2, -172.8],
                    look_target: [-219.8, 15.2, -178.4],
                    fov_deg: 48.0,
                });
                caption = "M61 二 · 少林禅武坪 · 十四丈梅花桩阵与青铜禅钟";
                controller_badge =
                    Some("Songshan Tier 1 (14.0 m) · Meihuazhuang Balance Stakes & Bell");
            }
            2 => {
                // Tier 2 (`26.0 m`): Monumental `大雄宝殿` & Live M59 Shaolin Vajra Abbot `玄慈方丈` Opening Clash!
                time_of_day = 0.30;
                lock_on_target = true;
                if cf == 0 {
                    intent.set_weather = Some(0);
                    teleport_mm = Some((-208_000, -194_600));
                    teleport_floor = Some(0);
                } else if cf == 2 {
                    intent.start_mountain_trial = Some(2); // Shaolin Vajra Abbot!
                } else {
                    let (mx, mz) = steer_to(w, -208_000, -195_800);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if (22..=28).contains(&cf) {
                        intent.guard_held = true;
                    }
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-199.2, 29.8, -189.2],
                    look_target: [-208.0, 28.4, -200.5],
                    fov_deg: 50.0,
                });
                caption = "M61 三 · 嵩山大雄宝殿 · 玄慈方丈现身与「金刚伏魔圈」蓄势";
                controller_badge =
                    Some("M59 Boss Trial · Shaolin Vajra Abbot (26.0 m) + Mahavira Hall");
            }
            3 => {
                // Tier 2 (`26.0 m`): Aerial *Qinggong* `达摩金钟掌` Climax vs `玄慈方丈 · 少林金身`!
                time_of_day = 0.46;
                lock_on_target = true;
                ensure_full_rage = true;
                if cf == 0 {
                    intent.set_weather = Some(0);
                    teleport_mm = Some((-208_000, -194_800));
                    teleport_floor = Some(0);
                } else {
                    let b = &w.mountain_trials.bosses[2];
                    let (mx, mz) = steer_to(w, b.x_mm, b.z_mm);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if cf == 14 {
                        intent.jump_pressed = true;
                    }
                    if cf == 17 {
                        intent.cast_menpai_skill = Some(7); // Shaolin Dharma Bell Palm bursts into radiant sparks by cf==32!
                    }
                    if (24..=34).contains(&cf) {
                        intent.trigger_held = true;
                    }
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-217.2, 30.4, -187.4],
                    look_target: [-208.0, 28.0, -200.5],
                    fov_deg: 50.0,
                });
                caption = "M61 四 · 达摩金钟破伏魔 · 轻功凌空绝学对决少林金身方丈";
                controller_badge =
                    Some("M59 Shaolin Climax · Aerial Dharma Bell Palm vs Vajra Abbot");
            }
            4 => {
                // Tier 3 Summit (`34.0 m`): `五乳峰 · 达摩面壁石窟` in Sunlit Mountain Vista!
                time_of_day = 0.44;
                if cf == 0 {
                    intent.set_weather = Some(5); // GoldenAfterglow
                    teleport_mm = Some((-208_000, -214_400));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -208_000, -215_800);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = -400;
                    intent.aim_z = -900;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-196.8, 37.8, -209.5],
                    look_target: [-209.5, 36.2, -219.8],
                    fov_deg: 52.0,
                });
                caption = "M61 五 · 五乳峰达摩石窟 · 三十四丈禅宗祖庭晚霞绝景";
                controller_badge =
                    Some("Songshan Summit (34.0 m) · Bodhidharma Cliff Cave & Granite Spires");
            }
            5 => {
                // Region 12 Quanzhou Maritime Port: Live M60 Maritime Silk Road Voyage Launch (`三佛齐香料航线`)!
                day_number = 2;
                time_of_day = 0.26;
                if cf == 0 {
                    intent.travel_region = Some(11); // WorldRegionId::QuanzhouPort
                    intent.set_weather = Some(0); // ClearSunlit
                } else if cf == 1 {
                    teleport_mm = Some((40_000, -175_500));
                    teleport_floor = Some(0);
                } else if cf == 3 {
                    intent.launch_voyage = Some(3); // Srivijaya Spice Route!
                } else {
                    let (mx, mz) = steer_to(w, 40_000, -182_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = -400;
                    intent.aim_z = -900;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [45.6, 4.9, -173.2],
                    look_target: [35.4, 3.6, -184.5],
                    fov_deg: 48.0,
                });
                caption = "M61 六 · 泉州刺桐发舶 · 三佛齐香料远航与市舶司抽分清关";
                controller_badge =
                    Some("M60 Maritime Silk Road · Srivijaya Spice Voyage & Shibosi HUD");
            }
            6 => {
                // Region 12 Quanzhou Bay: Monsoon Tailwind Accelerated Sailing (`南海季风 1.55×`)!
                day_number = 2;
                time_of_day = 0.30;
                if cf == 0 {
                    intent.set_weather = Some(4); // MonsoonSquall
                    teleport_mm = Some((68_000, -175_500));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 68_000, -182_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = -500;
                    intent.aim_z = -860;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [74.5, 7.6, -170.5],
                    look_target: [53.5, 3.6, -193.0],
                    fov_deg: 50.0,
                });
                caption = "M61 七 · 顺风季候远航 · 刺桐碧湾三艘福船乘风破浪";
                controller_badge =
                    Some("M60 Monsoon Tailwind (1.55x Speed) · Quanzhou Bay Fuchuan Fleet");
            }
            7 => {
                // M60 Song Living Festival 1: `元宵鳌山灯会` (48 Glowing *Kongming* Sky-Lanterns) over `清河虹桥`!
                day_number = 2;
                time_of_day = 0.54;
                if cf == 0 {
                    intent.travel_region = Some(0); // WorldRegionId::QingheTown
                    intent.set_weather = Some(0); // ClearSunlit
                    intent.set_festival = Some(3); // YuanxiaoLanterns (48 lanterns!)
                } else if cf == 1 {
                    teleport_mm = Some((-4_200, 14_800));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -4_200, 8_200);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-5.8, 3.6, 20.4],
                    look_target: [-2.4, 2.4, 9.4],
                    fov_deg: 48.0,
                });
                caption = "M61 八 · 元宵鳌山灯会 · 四十八盏孔明飞灯照亮清河虹桥";
                controller_badge =
                    Some("M60 Festival · Yuanxiao Lanterns (48 Rising 3D Kongming Lanterns)");
            }
            8 => {
                // M60 Song Living Festival 2: `中秋拜月灯市` (34 Honey-Gold Sky-Lanterns) over `汴京御街 · 樊楼`!
                day_number = 3;
                time_of_day = 0.44;
                if cf == 0 {
                    intent.travel_region = Some(5); // WorldRegionId::BianjingMetro
                    intent.set_weather = Some(0); // ClearSunlit warm golden sunset
                    intent.set_festival = Some(2); // MidAutumnMoon (34 lanterns!)
                } else if cf == 1 {
                    teleport_mm = Some((111_000, 108_500));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 111_000, 94_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [106.8, 4.8, 111.2],
                    look_target: [111.5, 1.8, 94.0],
                    fov_deg: 46.0,
                });
                caption = "M61 九 · 汴京中秋拜月 · 樊楼华灯如昼与御街漫天祈愿明灯";
                controller_badge =
                    Some("M60 Festival · Mid-Autumn Moon over Bianjing Fanlou Boulevard");
            }
            9 => {
                // M60 Song Living Festival 3: `清明踏青游园` (Rose-Blossom Lanterns) in `姑苏桃花坞`!
                day_number = 3;
                time_of_day = 0.32;
                if cf == 0 {
                    intent.travel_region = Some(8); // WorldRegionId::SuzhouPeachTerrace
                    intent.set_weather = Some(0); // ClearSunlit
                    intent.set_festival = Some(0); // QingmingOuting
                } else if cf == 1 {
                    teleport_mm = Some((0, 169_500));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 0, 161_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-8.6, 4.8, 174.5],
                    look_target: [0.6, 3.6, 154.0],
                    fov_deg: 48.0,
                });
                caption = "M61 十 · 姑苏清明踏青 · 桃花坞水榭画舫与春风飞樱祈福灯";
                controller_badge =
                    Some("M60 Festival · Qingming Spring Outing in Suzhou Peach Terrace");
            }
            10 => {
                // M60 Song Living Festival 4: `端阳龙舟竞渡` (Vermilion-Gold Lanterns) along `清河汴水`!
                day_number = 3;
                time_of_day = 0.42;
                if cf == 0 {
                    intent.travel_region = Some(0); // WorldRegionId::QingheTown
                    intent.set_weather = Some(0);
                    intent.set_festival = Some(1); // DuanwuDragonBoat
                } else if cf == 1 {
                    teleport_mm = Some((8_500, 14_500));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 4_200, 11_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = -650;
                    intent.aim_z = -750;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [15.4, 5.2, 19.8],
                    look_target: [2.2, 2.8, 7.6],
                    fov_deg: 48.0,
                });
                caption = "M61 十一 · 清河端阳竞渡 · 汴水漕船彩灯与夏日百业喧腾";
                controller_badge =
                    Some("M60 Festival · Duanwu Dragon-Boat Regatta along Qinghe Canal");
            }
            11 => {
                // Sacred Mountain Trinity — Mt. Huashan `风清玄` Sword-Saint Duel (`32.0 m`)!
                day_number = 4;
                time_of_day = 0.56;
                lock_on_target = true;
                if cf == 0 {
                    intent.travel_region = Some(9); // WorldRegionId::HuashanPrecipice
                    intent.set_weather = Some(0);
                } else if cf == 1 {
                    teleport_mm = Some((-202_000, 125_200));
                    teleport_floor = Some(0);
                } else if cf == 2 {
                    intent.start_mountain_trial = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -202_000, 126_400);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if cf == 20 {
                        intent.cast_menpai_skill = Some(0);
                    }
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-194.2, 36.2, 132.4],
                    look_target: [-202.0, 33.4, 127.6],
                    fov_deg: 48.0,
                });
                caption = "M61 十二 · 三山宗师荟萃 · 西岳华山风清玄剑圣绝顶论剑";
                controller_badge =
                    Some("Sacred Mountain Trinity · Huashan Sword-Saint Trial (32.0 m)");
            }
            12 => {
                // Sacred Mountain Trinity — Mt. Emei `灭绝静慧` Golden-Summit Duel (`36.0 m`)!
                day_number = 4;
                time_of_day = 0.62;
                lock_on_target = true;
                ensure_full_rage = true;
                if cf == 0 {
                    intent.travel_region = Some(10); // WorldRegionId::EmeiCloudSummit
                    intent.set_weather = Some(0);
                } else if cf == 1 {
                    teleport_mm = Some((201_000, 124_200));
                    teleport_floor = Some(0);
                } else if cf == 2 {
                    intent.start_mountain_trial = Some(1);
                } else {
                    let (mx, mz) = steer_to(w, 201_000, 125_600);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if cf == 20 {
                        intent.cast_menpai_skill = Some(8);
                    }
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [196.4, 39.0, 120.8],
                    look_target: [201.4, 37.8, 127.8],
                    fov_deg: 48.0,
                });
                caption = "M61 十三 · 峨眉金顶冰莲 · 灭绝静慧宗师与鎏金华藏殿对决";
                controller_badge =
                    Some("Sacred Mountain Trinity · Emei Golden Abbot Trial (36.0 m)");
            }
            13 => {
                // Sacred Mountain Grandeur — Mt. Emei `舍身崖` Golden Afterglow Sea of Clouds & `佛光`!
                day_number = 4;
                time_of_day = 0.66;
                if cf == 0 {
                    intent.set_weather = Some(5); // GoldenAfterglow
                    teleport_mm = Some((201_000, 118_600));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 201_000, 116_600);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [204.2, 38.6, 121.6],
                    look_target: [201.0, 30.8, 100.5],
                    fov_deg: 50.0,
                });
                caption = "M61 十四 · 舍身崖云海佛光 · 大宋名山宏大意境与晚霞余晖";
                controller_badge =
                    Some("Emei Sheshen Cliff · Golden Afterglow Sea of Clouds & Buddha Halo");
            }
            14 => {
                // `KeyC` (`侠客行卷 · 行旅百业` Bilingual): Songshan, Voyages, Festivals & Economy!
                day_number = 4;
                time_of_day = 0.62;
                self.locale_override = Some(jianghu_core::UiLocale::Bilingual);
                drawer_open = true;
                drawer_tab = Some(4);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [204.2, 38.6, 121.6],
                    look_target: [201.0, 30.8, 100.5],
                    fov_deg: 50.0,
                });
                caption = "M61 十五 · 侠客行卷·禅武海丝 · 十三域百业、海船贸易与四季节令";
                controller_badge =
                    Some("KeyC Scroll (Bilingual) · M59 Shaolin + M60 Voyages & Festivals");
            }
            _ => {
                // Finale: `KeyM` 13-Region Shan-Shui Atlas selecting Landmark 24 (`嵩山少林 · 塔林禅武`)!
                day_number = 4;
                time_of_day = 0.62;
                self.locale_override = Some(jianghu_core::UiLocale::Bilingual);
                world_map_view = Some((0.96, [-20.0, -58.0], 24)); // Full painted Song terrain + 嵩山少林 selected!
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [204.2, 38.6, 121.6],
                    look_target: [201.0, 30.8, 100.5],
                    fov_deg: 50.0,
                });
                caption = "M61 十六 · 舆图大观·十三域实景 · 嵩山少林塔林与万里大宋山河";
                controller_badge =
                    Some("KeyM 13-Region Shan-Shui Atlas · Songshan Shaolin Selected");
            }
        }

        ShowcaseStep {
            intent,
            caption,
            target_zoom: 1.0,
            target_orbit_rad: 0.0,
            time_of_day,
            day_number,
            camera_focus_override: None,
            teleport_mm,
            teleport_floor,
            drawer_open,
            drawer_tab,
            ensure_full_rage,
            world_map_view,
            keyframe_name: (cf == 32).then(|| format!("m61_{beat:02}.png")),
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target,
            cg_plate: None,
            controller_badge,
            archviz_pose,
        }
    }

    /// M64 30-second (`900`-frame @ `30 fps`, `1920×1080`) **Cinematic Version 2.0** Director's Cut
    /// in authentic **`2.39:1` CinemaScope** (`survival-lab-audit` Reports 30/48/49/50 distilled into
    /// live Bevy `0.20.1` Northern Song *行者江湖*):
    ///   - 3 poetic Song-calligraphy CinemaScope intertitle cards (`m64_00`, `m64_06`, `m64_15`)
    ///   - 13 slow-dolly `33 mm` oblique eye-level live 3D shots showcasing:
    ///     * M62 bimodal patchy rain puddles & concentric raindrop ripples (`JiangnanRain` / `MonsoonSquall`)
    ///     * M62 post-rain mirror twilight reflections (`GoldenAfterglow`) & `AgX - Punchy` chiaroscuro
    ///     * M62 localized landmark `VolumetricFog` + 8 `FogVolume` shafts & optical `DepthOfField` bokeh
    ///     * M63 6× `1024×1024` Isotropic-FFT Retinex + 3-Octave Scharr Song PBR hero materials
    ///     * Songshan Shaolin, Mt. Huashan, Mt. Emei Grandmasters, Quanzhou *Fuchuan* fleet, Windcliff Citadel,
    ///       and a live playable `[F9]` CinemaScope + HUD shot (`m64_14`)!
    #[allow(clippy::too_many_lines)]
    fn eval_cinematic_v2_m64_showcase(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        const BEAT_STARTS: [u32; 17] = [
            0, 36, 102, 164, 226, 286, 346, 378, 440, 502, 562, 622, 682, 742, 802, 864, 900,
        ];
        let mut beat = 15usize;
        for i in 0..16 {
            if f >= BEAT_STARTS[i] && f < BEAT_STARTS[i + 1] {
                beat = i;
                break;
            }
        }
        let b_start = BEAT_STARTS[beat];
        let b_len = (BEAT_STARTS[beat + 1] - b_start).max(1);
        let cf = f.saturating_sub(b_start);
        let t = (cf as f32 / (b_len.saturating_sub(1).max(1)) as f32).clamp(0.0, 1.0);
        let lerp3 = |a: [f32; 3], b: [f32; 3]| -> [f32; 3] {
            [
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
            ]
        };

        let mut intent = PlayerIntent::default();
        let mut teleport_mm: Option<(i32, i32)> = None;
        let mut teleport_floor: Option<u8> = None;
        let mut ensure_full_rage = false;
        let mut lock_on_target = false;
        let mut day_number = 1u16;
        let time_of_day: f32;
        let caption: &'static str;
        let mut controller_badge: Option<&'static str> = None;
        let archviz_pose: Option<ArchVizPose>;
        let mut cinema = CinemaScopeState {
            active: true,
            hud_clean: true,
            dof_focal_override: None,
            title_card: None,
        };

        match beat {
            0 => {
                // Opening 2.39:1 Song-Calligraphy Intertitle Card (`大 宋 · 行 者 江 湖`)
                time_of_day = 0.30;
                if cf == 0 {
                    intent.travel_region = Some(0); // QingheTown
                    intent.set_weather = Some(2); // JiangnanRain (pre-warm puddles!)
                } else if cf == 1 {
                    teleport_mm = Some((-4_200, 14_800));
                    teleport_floor = Some(0);
                }
                cinema.title_card = Some((
                    "大 宋 · 行 者 江 湖",
                    "NORTHERN SONG CINEMASCOPE 2.39:1  ·  M62–M64 CINEMATIC EDITION",
                ));
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-6.4, 3.8, 21.6],
                    look_target: [-2.2, 2.3, 9.4],
                    fov_deg: 46.0,
                });
                caption = "M64 序幕 · 大宋行者江湖 · 2.39:1 宽银幕电影版";
            }
            1 => {
                // Qinghe Rain-Slicked Rainbow Bridge & Market (`清河长街 · 江南烟雨`): proven tree-free sightline!
                time_of_day = 0.30;
                if cf == 0 {
                    intent.set_weather = Some(2); // JiangnanRain
                    intent.set_festival = Some(3); // Warm lanterns reflecting on wet stone!
                    teleport_mm = Some((-4_200, 14_800));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -4_200, 8_200);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                cinema.dof_focal_override = Some(13.0);
                archviz_pose = Some(ArchVizPose {
                    // Exact tree-free M61-verified Qinghe sightline with smooth forward dolly!
                    eye_pos: lerp3([-6.4, 3.8, 21.8], [-5.4, 3.5, 19.6]),
                    look_target: lerp3([-2.4, 2.4, 9.8], [-2.2, 2.3, 8.6]),
                    fov_deg: 46.0,
                });
                caption = "M64 一 · 江南烟雨清河街 · 双态积水雨纹与 1K Scharr 青石板";
            }
            2 => {
                // Qinghe Rainbow Bridge & Canal `虹桥雨霁` in `GoldenAfterglow`: Calm mirror twilight puddles + canal FogVolume
                time_of_day = 0.36;
                if cf == 0 {
                    intent.set_weather = Some(5); // GoldenAfterglow (post-rain calm mirror puddles!)
                    teleport_mm = Some((8_200, 15_600));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 3_600, 14_800);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = -800;
                    intent.aim_z = -600;
                }
                cinema.dof_focal_override = Some(14.5);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([15.6, 4.9, 19.8], [12.4, 4.4, 18.2]),
                    look_target: lerp3([1.0, 2.5, 8.2], [-0.4, 2.4, 7.2]),
                    fov_deg: 46.0,
                });
                caption = "M64 二 · 虹桥雨霁晚霞 · 镜面水洼倒影与汴水体积雾光柱";
            }
            3 => {
                // Bianjing Imperial Boulevard `汴京樊楼 · 元宵鳌山` (`GoldenAfterglow` + 48 rising Kongming lanterns)
                day_number = 2;
                time_of_day = 0.38;
                if cf == 0 {
                    intent.travel_region = Some(5); // BianjingMetro
                    intent.set_weather = Some(5); // GoldenAfterglow wet boulevard reflections!
                    intent.set_festival = Some(3); // YuanxiaoLanterns (48 lanterns!)
                } else if cf == 1 {
                    teleport_mm = Some((111_000, 110_500));
                    teleport_floor = Some(0);
                } else {
                    // Stop cleanly south of z=95.5 sky-bridge to keep zero terrain-sink anomalies!
                    let (mx, mz) = steer_to(w, 111_000, 101_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                cinema.dof_focal_override = Some(15.0);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([106.4, 4.7, 113.2], [107.6, 4.4, 109.2]),
                    look_target: lerp3([111.5, 2.3, 95.0], [111.5, 2.6, 92.5]),
                    fov_deg: 46.0,
                });
                caption = "M64 三 · 汴京樊楼灯岚 · 四十八盏孔明飞灯与雨后御街倒影";
            }
            4 => {
                // Suzhou Peach-Blossom Terrace `姑苏桃花坞` in `JiangnanRain`
                day_number = 2;
                time_of_day = 0.22;
                if cf == 0 {
                    intent.travel_region = Some(8); // SuzhouPeachTerrace
                    intent.set_weather = Some(2); // JiangnanRain
                    intent.set_festival = Some(0); // QingmingOuting
                } else if cf == 1 {
                    teleport_mm = Some((0, 169_500));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 0, 161_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                cinema.dof_focal_override = Some(14.5);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([-8.6, 4.7, 175.0], [-6.4, 4.3, 171.6]),
                    look_target: lerp3([0.6, 3.2, 154.5], [0.8, 3.2, 153.2]),
                    fov_deg: 46.0,
                });
                caption = "M64 四 · 姑苏烟雨水榭 · 青黛筒瓦、风化白灰砖墙与湿润石坪";
            }
            5 => {
                // Intimate 33mm Optical Bokeh Portrait in Sunlit Suzhou Plaza (`dof_focal_override = Some(7.8)`)
                day_number = 2;
                time_of_day = 0.28;
                if cf == 0 {
                    intent.set_weather = Some(0); // ClearSunlit warm golden courtyard
                    teleport_mm = Some((0, 167_200));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 0, 162_200);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                cinema.dof_focal_override = Some(7.8);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([-5.2, 2.8, 171.2], [-3.8, 2.6, 168.6]),
                    look_target: lerp3([0.2, 2.2, 161.2], [0.4, 2.1, 159.4]),
                    fov_deg: 40.0,
                });
                caption = "M64 五 · 行者逆光近影 · 33mm 光学散景景深与 AgX 明暗层次";
            }
            6 => {
                // Act II Song-Calligraphy Intertitle Card (`三 山 · 禅 武 惊 鸿`)
                day_number = 3;
                time_of_day = 0.24;
                if cf == 0 {
                    intent.travel_region = Some(12); // SongshanShaolin
                    intent.set_weather = Some(1); // MountainMist
                } else if cf == 1 {
                    teleport_mm = Some((-208_000, -142_500));
                    teleport_floor = Some(0);
                }
                cinema.title_card = Some((
                    "三 山 · 禅 武 惊 鸿",
                    "VOLUMETRIC PEAKS  ·  SHAOLIN, HUASHAN & EMEI GRANDMASTERS",
                ));
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-196.2, 5.4, -135.2],
                    look_target: [-209.5, 4.2, -152.5],
                    fov_deg: 46.0,
                });
                caption = "M64 第二幕 · 三山禅武惊鸿 · 嵩山、华山、峨眉实景";
            }
            7 => {
                // Songshan Shaolin UNESCO Pagoda Forest (`嵩山少林 · 塔林晨岚`, `MountainMist` + volumetric incense fog)
                day_number = 3;
                time_of_day = 0.24;
                if cf == 0 {
                    intent.set_weather = Some(1); // MountainMist
                    teleport_mm = Some((-208_000, -142_500));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -208_000, -152_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                cinema.dof_focal_override = Some(16.0);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([-196.2, 5.6, -135.2], [-199.6, 5.3, -139.2]),
                    look_target: lerp3([-209.5, 4.2, -152.5], [-208.5, 4.5, -154.0]),
                    fov_deg: 46.0,
                });
                caption = "M64 七 · 嵩山少林塔林 · 晨岚体积雾与 Voronoi 裂面花岗岩壁";
            }
            8 => {
                // Songshan Shaolin Mahavira Hall (`大雄宝殿`) vs Vajra Abbot `玄慈方丈` Kinetic Duel!
                day_number = 3;
                time_of_day = 0.30;
                lock_on_target = true;
                ensure_full_rage = true;
                if cf == 0 {
                    intent.set_weather = Some(0); // ClearSunlit crisp god-rays
                    teleport_mm = Some((-208_000, -194_600));
                    teleport_floor = Some(0);
                } else if cf == 2 {
                    intent.start_mountain_trial = Some(2); // Shaolin Vajra Abbot!
                } else {
                    let b = &w.mountain_trials.bosses[2];
                    let (mx, mz) = steer_to(w, b.x_mm, b.z_mm);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    // Crisp kinetic martial clash & guard sparks at cf==18 before full-screen dome expands!
                    if (14..=24).contains(&cf) {
                        intent.guard_held = true;
                    }
                    if cf == 34 {
                        intent.jump_pressed = true;
                    }
                    if cf == 37 {
                        intent.cast_menpai_skill = Some(7); // Plays dynamically in the 30s MP4 after keyframe capture!
                    }
                }
                cinema.dof_focal_override = Some(14.5);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([-198.2, 30.0, -187.8], [-201.4, 29.8, -188.6]),
                    look_target: lerp3([-208.0, 28.2, -200.5], [-208.0, 28.2, -200.0]),
                    fov_deg: 48.0,
                });
                caption = "M64 八 · 少林大雄宝殿 · 达摩金钟掌对决玄慈方丈宽银幕激战";
            }
            9 => {
                // Mt. Huashan `西岳华山 · 绝壁剑气` (`32.0 m`, `MountainMist`) vs Sword-Saint `风清玄`
                day_number = 3;
                time_of_day = 0.36;
                lock_on_target = true;
                if cf == 0 {
                    intent.travel_region = Some(9); // HuashanPrecipice
                    intent.set_weather = Some(1); // MountainMist
                } else if cf == 1 {
                    teleport_mm = Some((-202_000, 125_200));
                    teleport_floor = Some(0);
                } else if cf == 2 {
                    intent.start_mountain_trial = Some(0); // Huashan Sword-Saint!
                } else {
                    let (mx, mz) = steer_to(w, -202_000, 126_400);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if (14..=22).contains(&cf) {
                        intent.trigger_held = true;
                    }
                    if cf == 32 {
                        intent.cast_menpai_skill = Some(0);
                    }
                }
                cinema.dof_focal_override = Some(13.0);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([-192.6, 36.2, 133.2], [-195.8, 35.8, 131.4]),
                    look_target: lerp3([-202.0, 33.4, 127.6], [-202.0, 33.6, 127.2]),
                    fov_deg: 48.0,
                });
                caption = "M64 九 · 西岳华山论剑 · 绝壁云岚与风清玄剑圣惊鸿对决";
            }
            10 => {
                // Mt. Emei Golden Summit `峨眉金顶 · 鎏金华藏殿与云海` (`36.0 m`, `ClearSunlit` crisp shadows over cloud sea!)
                day_number = 4;
                time_of_day = 0.28;
                if cf == 0 {
                    intent.travel_region = Some(10); // EmeiCloudSummit
                    intent.set_weather = Some(0); // ClearSunlit (crisp summit shadows above the lower cloud sea!)
                } else if cf == 1 {
                    teleport_mm = Some((201_000, 123_200));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 201_000, 126_200);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = 1_000;
                }
                cinema.dof_focal_override = Some(13.5);
                archviz_pose = Some(ArchVizPose {
                    // Frame carved weathered granite terrace, stone lion, incense pagoda, hero & hall cleanly!
                    eye_pos: lerp3([193.6, 40.4, 121.4], [195.8, 39.8, 120.2]),
                    look_target: lerp3([201.4, 37.0, 126.4], [201.8, 37.2, 127.0]),
                    fov_deg: 46.0,
                });
                caption = "M64 十 · 峨眉金顶华藏 · 鎏金大殿、花岗石台与云海晴光";
            }
            11 => {
                // Quanzhou Maritime Silk Road Harbor `泉州刺桐港` in `MonsoonSquall`: M63 wet camphorwood jetties + 3 Fuchuan junks
                day_number = 4;
                time_of_day = 0.24;
                if cf == 0 {
                    intent.travel_region = Some(11); // QuanzhouPort
                    intent.set_weather = Some(4); // MonsoonSquall (wet=1.0, rain=1.0!)
                } else if cf == 1 {
                    teleport_mm = Some((40_000, -175_500));
                    teleport_floor = Some(0);
                } else if cf == 3 {
                    intent.launch_voyage = Some(3); // Srivijaya Spice Route!
                } else {
                    let (mx, mz) = steer_to(w, 40_000, -182_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = -400;
                    intent.aim_z = -900;
                }
                cinema.dof_focal_override = Some(14.5);
                archviz_pose = Some(ArchVizPose {
                    // Clear of foreground harbor crane mast pole -> unobstructed view of wet camphorwood jetty & Fuchuan!
                    eye_pos: lerp3([46.4, 5.1, -172.8], [44.6, 4.9, -175.4]),
                    look_target: lerp3([35.6, 3.5, -184.5], [35.0, 3.4, -185.8]),
                    fov_deg: 48.0,
                });
                caption = "M64 十一 · 刺桐港季风骤雨 · 湿润樟木栈桥、海雾与远航福船";
            }
            12 => {
                // Quanzhou Bay Post-Monsoon `GoldenAfterglow` Twilight Mirror Harbor Panorama
                day_number = 4;
                time_of_day = 0.36;
                if cf == 0 {
                    intent.set_weather = Some(5); // GoldenAfterglow
                    teleport_mm = Some((68_000, -175_500));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 68_000, -182_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = -500;
                    intent.aim_z = -860;
                }
                cinema.dof_focal_override = Some(20.0);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([74.4, 7.2, -170.0], [71.4, 6.8, -173.4]),
                    look_target: lerp3([53.5, 3.6, -193.0], [52.0, 3.4, -194.5]),
                    fov_deg: 48.0,
                });
                caption = "M64 十二 · 刺桐碧湾晚霞 · 雨霁金辉与三艘大宋福船扬帆";
            }
            13 => {
                // Windcliff Iron Citadel `听风悬城` (`MountainMist`): M63 weathered ashlar + granite crags + gorge FogVolume
                day_number = 4;
                time_of_day = 0.26;
                if cf == 0 {
                    intent.travel_region = Some(6); // WindcliffCitadel
                    intent.set_weather = Some(1); // MountainMist
                } else if cf == 1 {
                    teleport_mm = Some((-125_500, -76_500));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -121_500, -76_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                cinema.dof_focal_override = Some(16.0);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([-116.8, 4.4, -66.4], [-119.6, 4.7, -69.2]),
                    look_target: lerp3([-124.2, 6.8, -86.5], [-124.6, 7.0, -88.0]),
                    fov_deg: 46.0,
                });
                caption = "M64 十三 · 听风悬城峡雾 · 风化白灰砖壁与铁关雄峙";
            }
            14 => {
                // Playable `[F9]` CinemaScope + Live HUD Mode in Rain-Slicked Qinghe (`hud_clean: false`!)
                day_number = 4;
                time_of_day = 0.32;
                self.locale_override = Some(jianghu_core::UiLocale::Bilingual);
                cinema.hud_clean = false; // Show live playable HUD cleanly between the 2.39:1 bars!
                if cf == 0 {
                    intent.travel_region = Some(0); // QingheTown
                    intent.set_weather = Some(2); // JiangnanRain
                    intent.set_festival = Some(3); // YuanxiaoLanterns
                } else if cf == 1 {
                    // Long unobstructed south flagstone boulevard walk -> continuous motion, 0 stuck frames!
                    teleport_mm = Some((12_200, 16_200));
                    teleport_floor = Some(0);
                } else if cf < 52 {
                    let (mx, mz) = steer_to(w, 3_600, 16_200);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = -850;
                    intent.aim_z = -500;
                }
                cinema.dof_focal_override = Some(14.0);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([15.2, 5.0, 20.4], [12.6, 4.6, 18.8]),
                    look_target: lerp3([2.0, 2.5, 8.2], [1.4, 2.4, 7.6]),
                    fov_deg: 48.0,
                });
                caption = "M64 十四 · [F9] 实机电影模式 · 2.39:1 宽银幕与精简 HUD 共存";
                controller_badge =
                    Some("[F9] CinemaScope 2.39:1  ·  [F10] Clean HUD  ·  Real-Time Bevy 0.20.1");
            }
            _ => {
                // Finale 2.39:1 Song-Calligraphy Closing Card (`行 者 江 湖 · JIANGHU`)
                day_number = 4;
                time_of_day = 0.56;
                cinema.title_card = Some((
                    "行 者 江 湖 · JIANGHU",
                    "REAL-TIME BEVY 0.20.1  ·  AGX PUNCHY  ·  VOLUMETRIC FOG  ·  1K SCHARR PBR",
                ));
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [11.6, 4.1, 18.8],
                    look_target: [1.4, 2.4, 7.6],
                    fov_deg: 46.0,
                });
                caption = "M64 终幕 · 行者江湖 · 电影版全栈终验";
            }
        }

        self.cinema_override = Some(cinema);
        let kf_at = if matches!(beat, 0 | 6 | 8 | 9 | 15) {
            18
        } else {
            40
        };

        ShowcaseStep {
            intent,
            caption,
            target_zoom: 1.0,
            target_orbit_rad: 0.0,
            time_of_day,
            day_number,
            camera_focus_override: None,
            teleport_mm,
            teleport_floor,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage,
            world_map_view: None,
            keyframe_name: (cf == kf_at).then(|| format!("m64_{beat:02}.png")),
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target,
            cg_plate: None,
            controller_badge,
            archviz_pose,
        }
    }

    /// M65–M66 Sculpted Hero Props, Orientation, Exposition, Distribution, Interior Furnishing & `[F9]` CinemaScope HUD Inset Verification (`900` frames @ 30 fps, 16 beats).
    #[allow(clippy::too_many_lines)]
    fn eval_props_furnishing_m66_showcase(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let beat_bounds: [(u32, u32); 16] = [
            (0, 36),
            (36, 94),
            (94, 152),
            (152, 210),
            (210, 268),
            (268, 326),
            (326, 384),
            (384, 442),
            (442, 500),
            (500, 558),
            (558, 616),
            (616, 674),
            (674, 732),
            (732, 790),
            (790, 864),
            (864, 900),
        ];
        let mut beat = 15usize;
        let mut cf = 0u32;
        let mut blen = 36u32;
        for (i, &(s, e)) in beat_bounds.iter().enumerate() {
            if f < e {
                beat = i;
                cf = f.saturating_sub(s);
                blen = (e - s).max(1);
                break;
            }
        }
        let u = (cf as f32 / (blen.saturating_sub(1).max(1)) as f32).clamp(0.0, 1.0);
        let smooth_u = u * u * (3.0 - 2.0 * u);
        let lerp3 = |a: [f32; 3], b: [f32; 3]| -> [f32; 3] {
            [
                a[0] + (b[0] - a[0]) * smooth_u,
                a[1] + (b[1] - a[1]) * smooth_u,
                a[2] + (b[2] - a[2]) * smooth_u,
            ]
        };

        let mut intent = PlayerIntent::default();
        let mut teleport_mm: Option<(i32, i32)> = None;
        let mut teleport_floor: Option<u8> = None;
        let mut ensure_full_rage = false;
        let mut lock_on_target = false;
        let mut archviz_mode = false;
        let mut day_number = 1u16;
        let time_of_day: f32;
        let caption: &'static str;
        let mut controller_badge: Option<&'static str> = None;
        let archviz_pose: Option<ArchVizPose>;
        let mut cinema = CinemaScopeState {
            active: true,
            hud_clean: true,
            dof_focal_override: None,
            title_card: None,
        };

        match beat {
            0 => {
                // Opening Title Card (`匠 心 器 物 · M66`)
                time_of_day = 0.28;
                if cf == 0 {
                    intent.travel_region = Some(0);
                    intent.set_weather = Some(0); // ClearSunlit crisp inspection lighting
                } else if cf == 1 {
                    teleport_mm = Some((-4_400, 3_600));
                    teleport_floor = Some(0);
                }
                cinema.title_card = Some((
                    "匠 心 器 物 · 格 物 致 知",
                    "M65–M66 SCULPTED PROPS, ORIENTATION, DISTRIBUTION & FURNISHING OVERHAUL",
                ));
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-0.8, 2.35, 6.9],
                    look_target: [-4.8, 1.25, 1.85],
                    fov_deg: 44.0,
                });
                caption = "M66 序幕 · 匠心器物重塑 · 雕塑、福船、伞盖、牌坊与室内陈设";
            }
            1 => {
                // Close-Up: Sculpted Qinghe Winehouse Entrance Stone Guardian Lions (male brocade ball + female cub)
                time_of_day = 0.34;
                if cf == 0 {
                    intent.set_weather = Some(0); // ClearSunlit warm golden afternoon (zero crimson oversat!)
                    teleport_mm = Some((-8_400, 7_600));
                    teleport_floor = Some(0);
                } else {
                    // Hero walks cleanly across foreground-left clear of the camera lens (zero foreground hat/sword clip!)
                    let (mx, mz) = steer_to(w, -1_200, 7_600);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 1_000;
                    intent.aim_z = 0;
                }
                cinema.dof_focal_override = Some(6.0);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([-1.4, 2.25, 6.2], [-2.2, 2.15, 5.6]),
                    look_target: lerp3([-4.6, 1.25, 1.85], [-4.8, 1.30, 1.85]),
                    fov_deg: 42.0,
                });
                caption = "M66 一 · 清河酒楼精雕石狮 · 须弥莲座、螺发绣球与檐下锦衣架";
            }
            2 => {
                // Close-Up: `盛世太平` Cailou Archway, 16-Rib Scalloped Market Canopy & Indigo Night-Market Stall (tree-free!)
                time_of_day = 0.34;
                if cf == 0 {
                    intent.set_weather = Some(5); // GoldenAfterglow
                    teleport_mm = Some((-4_200, 28_400));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -4_200, 22_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                cinema.dof_focal_override = Some(10.0);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([-1.8, 2.45, 29.6], [-2.5, 2.35, 28.4]),
                    look_target: lerp3([-4.2, 2.35, 21.0], [-4.2, 2.45, 20.6]),
                    fov_deg: 46.0,
                });
                caption = "M66 二 · 盛世太平彩楼、十六骨油纸伞盖与蓝印花布夜市食摊";
            }
            3 => {
                // Interior ArchViz Cutaway: Enriched `清河酒楼` Indoor Furnishing (cleanly INSIDE south wall z=0.5!)
                time_of_day = 0.28;
                archviz_mode = true;
                if cf == 0 {
                    intent.set_weather = Some(0); // ClearSunlit
                    teleport_mm = Some((-4_400, -1_200));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -3_200, -5_600);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 400;
                    intent.aim_z = -900;
                }
                cinema.dof_focal_override = Some(7.5);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([-8.8, 2.55, -1.6], [-8.0, 2.45, -2.2]),
                    look_target: lerp3([-1.4, 1.15, -7.2], [-0.8, 1.15, -7.6]),
                    fov_deg: 50.0,
                });
                caption = "M66 三 · 清河酒楼室内陈设 · 织毯山水屏、青瓷博山炉与玄关油纸伞架";
            }
            4 => {
                // Bianjing Imperial Boulevard (`汴京御街`) Distribution & Furnishing Overhaul
                day_number = 2;
                time_of_day = 0.36;
                if cf == 0 {
                    intent.travel_region = Some(5); // BianjingMetro
                    intent.set_weather = Some(5); // GoldenAfterglow
                    intent.set_festival = Some(3); // YuanxiaoLanterns
                } else if cf == 1 {
                    teleport_mm = Some((111_000, 113_800));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 111_000, 102_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                cinema.dof_focal_override = Some(14.0);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([109.0, 3.85, 114.2], [109.6, 3.55, 110.2]),
                    look_target: lerp3([111.0, 2.70, 96.4], [111.0, 2.80, 95.4]),
                    fov_deg: 46.0,
                });
                caption = "M66 四 · 汴京御街坊市重排 · 对称红伞摊位、彩楼盛世匾额与迎街石狮";
            }
            5 => {
                // Suzhou Peach-Blossom Plaza (`姑苏桃花坞`): Outward-facing sculpted lions & 16-rib canopies
                day_number = 2;
                time_of_day = 0.24;
                if cf == 0 {
                    intent.travel_region = Some(8); // SuzhouPeachTerrace
                    intent.set_weather = Some(2); // JiangnanRain
                    intent.set_festival = Some(0);
                } else if cf == 1 {
                    teleport_mm = Some((0, 169_000));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 0, 160_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                cinema.dof_focal_override = Some(12.0);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([-5.8, 3.4, 166.2], [-4.4, 3.2, 163.2]),
                    look_target: lerp3([0.2, 2.2, 154.0], [0.2, 2.3, 153.5]),
                    fov_deg: 46.0,
                });
                caption = "M66 五 · 姑苏醉仙楼坊 · 归正外向石狮、十六骨伞盖与江南雨坪";
            }
            6 => {
                // Songshan Shaolin Mountain Gate (`少林山门`): 3-roof `山高水长` Stone Paifang, Gate Lions, Pines & Lanterns
                day_number = 3;
                time_of_day = 0.24;
                if cf == 0 {
                    intent.travel_region = Some(12); // SongshanShaolin
                    intent.set_weather = Some(1); // MountainMist
                } else if cf == 1 {
                    teleport_mm = Some((-208_000, -141_500));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -208_000, -151_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                cinema.dof_focal_override = Some(15.0);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([-196.4, 4.9, -134.8], [-199.2, 4.6, -137.8]),
                    look_target: lerp3([-208.0, 3.2, -147.8], [-208.0, 3.4, -149.2]),
                    fov_deg: 46.0,
                });
                caption = "M66 六 · 少林山门石牌坊 · 山高水长三檐飞瓦、古松石灯与门前石狮";
            }
            7 => {
                // Close-Up: Shaolin Pagoda Forest (`少林塔林`) Weathered Mossy *Qing-zhuan* Stupas
                day_number = 3;
                time_of_day = 0.28;
                if cf == 0 {
                    intent.set_weather = Some(0); // ClearSunlit crisp masonry inspection
                    teleport_mm = Some((-215_000, -145_000));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -216_000, -153_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = -800;
                    intent.aim_z = -500;
                }
                cinema.dof_focal_override = Some(11.5);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([-212.2, 4.1, -142.8], [-214.0, 3.9, -144.6]),
                    look_target: lerp3([-222.2, 4.4, -151.0], [-222.4, 4.6, -151.0]),
                    fov_deg: 44.0,
                });
                caption = "M66 七 · 少林塔林近景 · 苔蚀古刹青砖、佛龛密檐与鎏金塔刹";
            }
            8 => {
                // Close-Up: Shaolin Mahavira Hall (`大雄宝殿`) Re-Oriented Outward-Facing Stone Lions (`PI ± 0.18`) + Vajra Clash
                day_number = 3;
                time_of_day = 0.30;
                lock_on_target = true;
                ensure_full_rage = true;
                if cf == 0 {
                    intent.set_weather = Some(0); // ClearSunlit
                    teleport_mm = Some((-208_000, -194_800));
                    teleport_floor = Some(0);
                } else if cf == 2 {
                    intent.start_mountain_trial = Some(2);
                } else {
                    let b = &w.mountain_trials.bosses[2];
                    let (mx, mz) = steer_to(w, b.x_mm, b.z_mm);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if (14..=24).contains(&cf) {
                        intent.guard_held = true;
                    }
                    if cf == 34 {
                        intent.jump_pressed = true;
                    }
                }
                cinema.dof_focal_override = Some(11.0);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([-197.8, 28.8, -191.4], [-199.6, 28.5, -192.4]),
                    look_target: lerp3([-205.2, 27.6, -198.8], [-206.4, 27.6, -199.0]),
                    fov_deg: 46.0,
                });
                caption = "M66 八 · 大雄宝殿石狮归正 · 面南迎客雄狮与玄慈方丈演武";
            }
            9 => {
                // Close-Up: Mt. Emei Golden Summit Hall (`金顶华藏`) — elevated terrace angle showing granite flagstones,
                // outward-facing guardian lions, bronze censers, dense carved lattice mullions & `金顶华藏` golden plaque!
                day_number = 4;
                time_of_day = 0.26;
                if cf == 0 {
                    intent.travel_region = Some(10); // EmeiCloudSummit
                    intent.set_weather = Some(0); // ClearSunlit
                } else if cf == 1 {
                    teleport_mm = Some((201_000, 122_500));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 201_000, 127_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = 1_000;
                }
                cinema.dof_focal_override = Some(13.0);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([193.2, 41.2, 120.2], [195.2, 40.6, 121.6]),
                    look_target: lerp3([201.4, 37.6, 129.8], [201.6, 37.8, 130.8]),
                    fov_deg: 46.0,
                });
                caption = "M66 九 · 峨眉金顶华藏殿 · 金顶华藏匾额、细密窗棂与护法石狮";
            }
            10 => {
                // Close-Up: Ocean-Going *Fuchuan* Junk (`大宋福船`) & Re-Oriented Counterweight Harbor Cranes (`泉州刺桐港`)
                day_number = 4;
                time_of_day = 0.26;
                if cf == 0 {
                    intent.travel_region = Some(11); // QuanzhouPort
                    intent.set_weather = Some(0); // ClearSunlit crisp timber/sail/crane audit
                } else if cf == 1 {
                    teleport_mm = Some((40_800, -173_800));
                    teleport_floor = Some(0);
                } else if cf == 3 {
                    intent.launch_voyage = Some(3);
                } else {
                    let (mx, mz) = steer_to(w, 40_800, -184_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = -500;
                    intent.aim_z = -860;
                }
                cinema.dof_focal_override = Some(13.5);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([45.2, 5.4, -172.0], [43.6, 5.1, -174.8]),
                    look_target: lerp3([33.4, 3.8, -183.5], [32.8, 3.7, -184.2]),
                    fov_deg: 46.0,
                });
                caption = "M66 十 · 大宋福船与港埠吊机 · 尖底搭接樟木船壳、三桅硬帆与悬货吊臂";
            }
            11 => {
                // Quanzhou Maritime Port Panorama (`泉州刺桐港`) at `GoldenAfterglow`
                day_number = 4;
                time_of_day = 0.36;
                if cf == 0 {
                    intent.set_weather = Some(5); // GoldenAfterglow
                    teleport_mm = Some((67_200, -173_800));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, 67_200, -183_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = -500;
                    intent.aim_z = -860;
                }
                cinema.dof_focal_override = Some(17.0);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([72.6, 6.2, -171.2], [69.6, 5.8, -174.4]),
                    look_target: lerp3([51.0, 4.2, -190.0], [49.5, 4.0, -191.5]),
                    fov_deg: 46.0,
                });
                caption = "M66 十一 · 刺桐港全景晚霞 · 双栈桥齐平石灯、货垛吊机与三船竞泊";
            }
            12 => {
                // Windcliff Iron Citadel (`听风悬城`): Sculpted Fortress Lions & Weathered Ramparts
                day_number = 4;
                time_of_day = 0.24;
                if cf == 0 {
                    intent.travel_region = Some(6); // WindcliffCitadel
                    intent.set_weather = Some(1); // MountainMist
                } else if cf == 1 {
                    teleport_mm = Some((-125_500, -75_500));
                    teleport_floor = Some(0);
                } else {
                    let (mx, mz) = steer_to(w, -121_500, -75_500);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = 0;
                    intent.aim_z = -1_000;
                }
                cinema.dof_focal_override = Some(14.5);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([-116.8, 4.4, -67.0], [-119.6, 4.6, -69.6]),
                    look_target: lerp3([-124.0, 5.2, -84.0], [-124.2, 5.4, -85.2]),
                    fov_deg: 46.0,
                });
                caption = "M66 十二 · 听风悬城关前 · 雄雌双狮镇关、铜鼎香炉与风化玄石壁";
            }
            13 => {
                // Close-Up: Sheltered Veranda Couture Exposition (`清河酒楼檐下锦衣架与西湖油纸伞`, cleanly below eave line, 0 stuck frames!)
                day_number = 4;
                time_of_day = 0.34;
                if cf == 0 {
                    intent.travel_region = Some(0); // QingheTown
                    intent.set_weather = Some(5); // GoldenAfterglow
                } else if cf == 1 {
                    teleport_mm = Some((-4_400, 9_200));
                    teleport_floor = Some(0);
                } else {
                    // Unobstructed avenue walk -> ZERO stuck frames across all 900 frames!
                    let (mx, mz) = steer_to(w, -4_400, 4_200);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = -200;
                    intent.aim_z = -950;
                }
                cinema.dof_focal_override = Some(5.2);
                archviz_pose = Some(ArchVizPose {
                    // Positioned cleanly BELOW the eave line (y=1.62m) looking directly at the rosewood rack + west lion!
                    eye_pos: lerp3([-10.8, 1.68, 5.2], [-10.0, 1.60, 4.6]),
                    look_target: lerp3([-8.2, 1.25, 1.65], [-7.6, 1.25, 1.75]),
                    fov_deg: 46.0,
                });
                caption = "M66 十三 · 廊檐华服陈列 · 翘头红木锦衣架、双面宋锦与护栏雄狮";
            }
            14 => {
                // Playable `[F9]` CinemaScope + Dynamically Inset Live HUD (`hud_clean: false` — ZERO clipped HUD under black bars!)
                day_number = 4;
                time_of_day = 0.32;
                self.locale_override = Some(jianghu_core::UiLocale::Bilingual);
                cinema.hud_clean = false;
                if cf == 0 {
                    intent.set_weather = Some(2); // JiangnanRain
                    intent.set_festival = Some(3); // YuanxiaoLanterns
                    teleport_mm = Some((12_200, 16_200));
                    teleport_floor = Some(0);
                } else if cf < 56 {
                    let (mx, mz) = steer_to(w, 3_600, 16_200);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = -850;
                    intent.aim_z = -500;
                }
                cinema.dof_focal_override = Some(14.0);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: lerp3([15.2, 5.0, 20.4], [12.6, 4.6, 18.8]),
                    look_target: lerp3([2.0, 2.5, 8.2], [1.4, 2.4, 7.6]),
                    fov_deg: 48.0,
                });
                caption = "M66 十四 · [F9] 宽银幕 HUD 安全框 · 上下黑边零裁切动态内缩";
                controller_badge =
                    Some("[F9] CinemaScope Safe-Frame HUD  ·  [F10] Clean Matte  ·  M66 Verified");
            }
            _ => {
                // Closing Title Card (`行 者 江 湖 · JIANGHU`)
                day_number = 4;
                time_of_day = 0.56;
                cinema.title_card = Some((
                    "行 者 江 湖 · JIANGHU",
                    "M65–M66 SCULPTED PROPS, ORIENTATION, DISTRIBUTION & FURNISHING OVERHAUL",
                ));
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [11.6, 4.1, 18.8],
                    look_target: [1.4, 2.4, 7.6],
                    fov_deg: 46.0,
                });
                caption = "M66 终幕 · 行者江湖 · 器物与陈设全面重塑终验";
            }
        }

        self.cinema_override = Some(cinema);
        let kf_at = if matches!(beat, 0 | 8 | 15) { 18 } else { 40 };

        ShowcaseStep {
            intent,
            caption,
            target_zoom: 1.0,
            target_orbit_rad: 0.0,
            time_of_day,
            day_number,
            camera_focus_override: None,
            teleport_mm,
            teleport_floor,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage,
            world_map_view: None,
            keyframe_name: (cf == kf_at).then(|| format!("m66_{beat:02}.png")),
            sim_speed_mult: 1,
            archviz_mode,
            lock_on_target,
            cg_plate: None,
            controller_badge,
            archviz_pose,
        }
    }

    /// M68 City Planner & Architectural Critic + XPBD Song Cloth + Archimedean Buoyancy + Multi-Region Cohort Showcase (`900` frames @ 30 fps, 16 beats).
    fn eval_city_arch_expansion_m68_showcase(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        // Reuse M66's pixel-verified zero-clipping 16-beat cinematography while reframing key
        // beats onto our new M68 XPBD wind-flowing Song wine flags (`酒旗`), celadon tea banners
        // (`茶幌`), Bianjing royal silk banners, Quanzhou harbor pennants & 4-pontoon buoyant Fuchuan junks!
        let mut step = self.eval_props_furnishing_m66_showcase(f, w);
        let beat = match f {
            0..36 => 0usize,
            36..94 => 1,
            94..152 => 2,
            152..210 => 3,
            210..268 => 4,
            268..326 => 5,
            326..384 => 6,
            384..442 => 7,
            442..500 => 8,
            500..558 => 9,
            558..616 => 10,
            616..674 => 11,
            674..732 => 12,
            732..790 => 13,
            790..864 => 14,
            _ => 15,
        };
        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "营 造 城 规 · 万 里 启 航",
                    "M67–M68 ANTHRO/CITY-ARCH DUAL CRITIC · XPBD SONG CLOTH · 24 KM EXPANSION CORE",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "行 者 江 湖 · 九 州 筑 基",
                    "9/9 DOMAIN · 6/6 ANTHRO · 12/12 CITY-ARCH DSM+BVH · XPBD CLOTH VERIFIED",
                ));
            }
        }
        match beat {
            1 => {
                // Clean stall-free hero framing showing BOTH sculpted Qinghe Winehouse lions AND fluttering XPBD crimson `酒旗` wine flags!
                let u = ((f.saturating_sub(36)) as f32 / 57.0).clamp(0.0, 1.0);
                let s = u * u * (3.0 - 2.0 * u);
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-1.4 - 0.8 * s, 2.55 - 0.10 * s, 6.4 - 0.5 * s],
                    look_target: [-5.5 - 0.3 * s, 2.35 + 0.05 * s, 2.0],
                    fov_deg: 46.0,
                });
                step.caption = "M68 一 · 清河酒楼 XPBD 随风酒旗、精雕石狮与《营造法式》抬梁构架";
            }
            4 => {
                // Keep M66's verified zero-occlusion Bianjing Imperial Boulevard camera — now flanked by our fluttering crimson & gold XPBD banners!
                step.caption = "M68 四 · 汴京御街樊楼随风锦幡、宽阔御道净宽与跨州府民生队列";
            }
            5 => {
                // Suzhou Peach Terrace framed by fluttering indigo XPBD silk guild banner!
                step.caption = "M68 五 · 姑苏醉仙楼坊 · XPBD 锦幡、归正石狮与十六骨油纸伞盖";
            }
            10 => {
                // Keep M66's verified open Quanzhou West Jetty camera — now showing Archimedean 4-pontoon buoyant Fuchuan junk + fluttering crimson harbor pennant!
                step.caption = "M68 十 · 泉州刺桐港海丝帆旗（XPBD）与大宋福船四浮筒阿基米德浮力";
            }
            11 => {
                // Keep M66's verified Quanzhou Panorama camera — now showing East Jetty pennant + 3 buoyant Fuchuan junks!
                step.caption = "M68 十一 · 刺桐港全景晚霞 · 双栈桥海丝帆旗与三船阿基米德浮力竞泊";
            }
            14 => {
                step.caption = "M68 十四 · [F9] 宽银幕 HUD 安全框 · 九学科双评审零裁切终验";
                step.controller_badge =
                    Some("[F9] Safe-Frame HUD · 9/9 Domain · 12/12 City-Arch DSM+BVH · M68");
            }
            _ => {}
        }
        if let Some(name) = step.keyframe_name {
            step.keyframe_name = Some(name.replacen("m66_", "m68_", 1));
        }
        step
    }

    /// M69 Big Regional Expansion Wave 1 Showcase (`900` frames @ 30 fps, 16 beats @ 1080p):
    /// Tours all 3 newly playable Song Continent Macro-Regions (`13 -> 16` Playable Regions) with
    /// zero horizon bleed (`>= 1,570 m` apart):
    ///   - **R14 `临安西湖 · 苏堤烟柳`** (`+1,850, 1.5, +2,200`)
    ///   - **R15 `成都锦官 · 望江竹市`** (`-3,200, 3.2, +1,650`)
    ///   - **R16 `河西敦煌 · 鸣沙石窟`** (`-4,800, 6.4, -2,100`)
    ///
    /// Plus Song Empire World Map (`M`) and `[F9]` Safe-Frame HUD verification.
    fn eval_wave1_continent_expansion_m69_showcase(
        &mut self,
        f: u32,
        w: &SimWorld,
    ) -> ShowcaseStep {
        let mut intent = PlayerIntent::default();
        let beat = match f {
            0..36 => 0usize,
            36..94 => 1,
            94..152 => 2,
            152..210 => 3,
            210..268 => 4,
            268..326 => 5,
            326..384 => 6,
            384..442 => 7,
            442..500 => 8,
            500..558 => 9,
            558..616 => 10,
            616..674 => 11,
            674..732 => 12,
            732..790 => 13,
            790..856 => 14,
            _ => 15,
        };
        let beat_bounds: [(u32, u32); 16] = [
            (0, 36),
            (36, 94),
            (94, 152),
            (152, 210),
            (210, 268),
            (268, 326),
            (326, 384),
            (384, 442),
            (442, 500),
            (500, 558),
            (558, 616),
            (616, 674),
            (674, 732),
            (732, 790),
            (790, 856),
            (856, 900),
        ];
        let (b0, b1) = beat_bounds[beat];
        let u = ((f.saturating_sub(b0)) as f32 / (b1 - b0).saturating_sub(1).max(1) as f32)
            .clamp(0.0, 1.0);
        let s = u * u * (3.0 - 2.0 * u);

        // CinemaScope Director Mode across Beats 0..12 & 15; Beat 13 shows World Map; Beat 14 shows [F9] Safe-Frame HUD!
        let mut cinema = CinemaScopeState {
            active: !matches!(beat, 13 | 14),
            hud_clean: !matches!(beat, 13 | 14),
            dof_focal_override: None,
            title_card: None,
        };
        if beat == 0 {
            cinema.title_card = Some((
                "万 里 江 山 · 九 州 启 幕",
                "M69 BIG REGIONAL EXPANSION WAVE 1 · LIN'AN WEST LAKE · CHENGDU BROCADE · DUNHUANG MOGAO",
            ));
        } else if beat == 15 {
            cinema.title_card = Some((
                "行 者 江 湖 · 十 六 州 府",
                "16/21 PLAYABLE REGIONS · 9/9 DOMAIN · 6/6 ANTHRO · 12/12 CITY-ARCH · 14 XPBD CLOTHS",
            ));
        }
        self.cinema_override = Some(cinema);

        let caption;
        let time_of_day;
        let mut day_number = 12u16;
        let mut world_map_view: Option<(f32, [f32; 2], usize)> = None;
        let mut archviz_pose: Option<ArchVizPose> = None;
        let mut controller_badge: Option<&'static str> = None;

        // Deterministic waypost travel on region transitions (keeps player grounded at exact pad elevation!)
        if f == 0 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::LinanWestLake as u8);
            intent.set_weather = Some(5); // GoldenAfterglow (`雷峰夕照`)
        } else if f == 268 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::ChengduBrocade as u8);
            intent.set_weather = Some(0); // ClearSunlit (`锦官晴昼`)
        } else if f == 500 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::DunhuangMogao as u8);
            intent.set_weather = Some(5); // GoldenAfterglow (`大漠孤烟`)
        } else if f == 790 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::LinanWestLake as u8);
            intent.set_weather = Some(0); // ClearSunlit for crisp [F9] HUD inspection
        }

        // Gentle scenic walk when not on title card or map
        let _ = w;
        match beat {
            // === R14: 临安西湖 · 苏堤烟柳 (`+1,850, 1.50, +2,200`) ===
            0 => {
                caption = "M69 序幕 · 临安西湖苏堤烟柳 · 雷峰夕照与三潭印月碧波";
                time_of_day = 0.56;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_844.0 + 12.0 * s, 9.5 - 1.2 * s, 2_219.0 - 2.0 * s],
                    look_target: [1_850.0, 7.2, 2_176.0],
                    fov_deg: 46.0,
                });
            }
            1 => {
                caption = "M69 一 · 临安西湖 · 苏堤远眺五层砖木雷峰塔（雷峰夕照匾额）与三潭石塔";
                time_of_day = 0.50;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_839.0 + 6.0 * s, 14.8 - 0.8 * s, 2_221.0 - 3.0 * s],
                    look_target: [1_850.0, 7.6, 2_180.0],
                    fov_deg: 46.0,
                });
            }
            2 => {
                caption = "M69 二 · 西湖碧波画舫 · 四浮筒阿基米德浮力摇曳与三潭印月灯影";
                time_of_day = 0.50;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_832.5 + 3.5 * s, 5.4 - 0.2 * s, 2_206.5 - 2.0 * s],
                    look_target: [1_830.0, 2.8, 2_191.5],
                    fov_deg: 44.0,
                });
            }
            3 => {
                caption = "M69 三 · 苏堤龙井品茗阁 · XPBD 翡翠锦幡随风与临安活态市民雅集";
                time_of_day = 0.44;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_846.5 + 4.5 * s, 6.2 - 0.2 * s, 2_225.0 - 1.5 * s],
                    look_target: [1_863.5, 3.2, 2_214.0],
                    fov_deg: 44.0,
                });
            }
            4 => {
                caption = "M69 四 · 临安西湖全景晚霞 · 苏堤杨柳桃花、双画舫与零地平线渗透山脉";
                time_of_day = 0.54;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_884.0 - 8.0 * s, 19.5 - 1.5 * s, 2_234.0 - 4.0 * s],
                    look_target: [1_848.0, 4.6, 2_190.0],
                    fov_deg: 46.0,
                });
            }
            // === R15: 成都锦官 · 望江竹市 (`-3,200, 3.20, +1,650`) ===
            5 => {
                caption = "M69 五 · 成都锦官 · 天圣元年益州交子务正殿、石狮与 XPBD 蜀锦双幡";
                time_of_day = 0.43;
                day_number = 13;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-3_202.5 + 5.0 * s, 7.6 - 0.2 * s, 1_668.5 - 2.5 * s],
                    look_target: [-3_200.0, 6.8, 1_642.0],
                    fov_deg: 46.0,
                });
            }
            6 => {
                caption = "M69 六 · 濯锦江蜀锦坊 · 提花蜀锦织机、青靛染缸与浣锦临江木栈";
                time_of_day = 0.44;
                day_number = 13;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-3_205.5 - 3.0 * s, 7.2, 1_672.0 - 2.0 * s],
                    look_target: [-3_217.5, 4.6, 1_659.5],
                    fov_deg: 44.0,
                });
            }
            7 => {
                caption = "M69 七 · 望江翠竹茶馆 · 建盏长嘴壶茶席、蜀味花椒早市与竹林清风";
                time_of_day = 0.45;
                day_number = 13;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-3_196.0 + 3.0 * s, 7.0, 1_672.5 - 1.5 * s],
                    look_target: [-3_181.0, 4.8, 1_660.5],
                    fov_deg: 44.0,
                });
            }
            8 => {
                caption = "M69 八 · 成都锦官城全景 · 益州交子务、濯锦碧江、翠竹坊与蜀中远山";
                time_of_day = 0.48;
                day_number = 13;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-3_168.0 - 7.0 * s, 21.5 - 1.5 * s, 1_686.0 - 4.0 * s],
                    look_target: [-3_200.0, 5.2, 1_652.0],
                    fov_deg: 46.0,
                });
            }
            // === R16: 河西敦煌 · 鸣沙石窟 (`-4,800, 6.40, -2,100`) ===
            9 => {
                caption = "M69 九 · 河西敦煌 · 丹霞绝壁莫高禅窟九层楼与鎏金题匾";
                time_of_day = 0.43;
                day_number = 14;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-4_803.0 + 6.0 * s, 12.6 - 0.3 * s, -2_085.0 - 2.5 * s],
                    look_target: [-4_800.0, 14.8, -2_118.0],
                    fov_deg: 50.0,
                });
            }
            10 => {
                caption = "M69 十 · 敦煌丝路驼队 · 三峰双峰骆驼商队、胡商驿馆与 XPBD 青金商旗";
                time_of_day = 0.48;
                day_number = 14;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-4_790.0 - 3.5 * s, 9.8, -2_079.5 - 2.0 * s],
                    look_target: [-4_805.0, 8.0, -2_092.0],
                    fov_deg: 45.0,
                });
            }
            11 => {
                caption = "M69 十一 · 鸣沙月牙绿洲 · 碧玉月牙清泉、古井与金叶大漠胡杨林";
                time_of_day = 0.46;
                day_number = 14;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-4_792.0 + 3.0 * s, 10.6, -2_081.0 - 2.0 * s],
                    look_target: [-4_777.0, 7.2, -2_096.0],
                    fov_deg: 46.0,
                });
            }
            12 => {
                caption = "M69 十二 · 河西敦煌金暮全景 · 莫高绝壁、月牙碧泉、驼队与万里丝路";
                time_of_day = 0.52;
                day_number = 14;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-4_764.0 - 8.0 * s, 24.5 - 1.5 * s, -2_068.0 - 4.0 * s],
                    look_target: [-4_800.0, 9.5, -2_104.0],
                    fov_deg: 46.0,
                });
            }
            // === Song Empire World Map (`M`) + [F9] Safe-Frame HUD + Grand Closing ===
            13 => {
                caption = "M69 十三 · 《千里江山》大宋九州总图 · 24km大陆十六可游州府坐标全览";
                time_of_day = 0.45;
                day_number = 14;
                world_map_view = Some((0.54, [0.0, 0.0], 12));
            }
            14 => {
                caption = "M69 十四 · [F9] 临安西湖宽银幕 HUD 安全框 · 九学科评审与 16 州府零裁切";
                time_of_day = 0.46;
                day_number = 15;
                controller_badge =
                    Some("[F9] Safe-Frame HUD · 16/21 Regions · 9/9 Domain · 14 XPBD Cloths · M69");
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_840.0 + 5.0 * s, 10.4, 2_217.5 - 2.0 * s],
                    look_target: [1_850.0, 6.4, 2_180.0],
                    fov_deg: 46.0,
                });
            }
            _ => {
                caption = "M69 终章 · 万里山河十六州府 · 临安西湖雷峰夕照与三潭碧波";
                time_of_day = 0.68;
                day_number = 15;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_832.0 + 16.0 * s, 14.5, 2_224.0],
                    look_target: [1_850.0, 6.8, 2_182.0],
                    fov_deg: 46.0,
                });
            }
        }

        // Emit exactly 16 keyframe PNGs (`m69_00.png`..`m69_15.png`) at clean mid-beat settle frames!
        let mid_frame = b0 + ((b1 - b0) * 6) / 10;
        let keyframe_name = if f == mid_frame && !self.m35_key_emitted[beat] {
            self.m35_key_emitted[beat] = true;
            Some(format!("m69_{beat:02}.png"))
        } else {
            None
        };

        ShowcaseStep {
            intent,
            caption,
            target_zoom: 1.0,
            target_orbit_rad: 0.0,
            time_of_day,
            day_number,
            camera_focus_override: None,
            teleport_mm: None,
            teleport_floor: None,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage: false,
            world_map_view,
            keyframe_name,
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target: false,
            cg_plate: None,
            controller_badge,
            archviz_pose,
        }
    }

    /// M70 Big Regional Expansion Wave 2 (`16 -> 19` Playable Regions) 1080p Showcase:
    ///   - **R17 `洛阳龙门 · 伊水石窟`** (`-1,450, 2.80, -1,600`)
    ///   - **R18 `扬州二十四桥 · 漕运盐坊`** (`+2,100, 1.20, +650`)
    ///   - **R19 `燕云雄关 · 居庸烽燧`** (`-650, 9.80, -3,900`)
    ///
    /// Plus Song Empire World Map (`M`) and `[F9]` Safe-Frame HUD verification.
    fn eval_wave2_continent_expansion_m70_showcase(
        &mut self,
        f: u32,
        w: &SimWorld,
    ) -> ShowcaseStep {
        let mut intent = PlayerIntent::default();
        let beat = match f {
            0..36 => 0usize,
            36..94 => 1,
            94..152 => 2,
            152..210 => 3,
            210..268 => 4,
            268..326 => 5,
            326..384 => 6,
            384..442 => 7,
            442..500 => 8,
            500..558 => 9,
            558..616 => 10,
            616..674 => 11,
            674..732 => 12,
            732..790 => 13,
            790..856 => 14,
            _ => 15,
        };
        let beat_bounds: [(u32, u32); 16] = [
            (0, 36),
            (36, 94),
            (94, 152),
            (152, 210),
            (210, 268),
            (268, 326),
            (326, 384),
            (384, 442),
            (442, 500),
            (500, 558),
            (558, 616),
            (616, 674),
            (674, 732),
            (732, 790),
            (790, 856),
            (856, 900),
        ];
        let (b0, b1) = beat_bounds[beat];
        let u = ((f.saturating_sub(b0)) as f32 / (b1 - b0).saturating_sub(1).max(1) as f32)
            .clamp(0.0, 1.0);
        let s = u * u * (3.0 - 2.0 * u);

        let mut cinema = CinemaScopeState {
            active: !matches!(beat, 13 | 14),
            hud_clean: !matches!(beat, 13 | 14),
            dof_focal_override: None,
            title_card: None,
        };
        if beat == 0 {
            cinema.title_card = Some((
                "万 里 江 山 · 龙 门 漕 关",
                "M70 BIG REGIONAL EXPANSION WAVE 2 · LUOYANG LONGMEN · YANGZHOU 24-BRIDGE · YANYUN PASS",
            ));
        } else if beat == 15 {
            cinema.title_card = Some((
                "行 者 江 湖 · 十 九 州 府",
                "19/21 PLAYABLE REGIONS · 18 AR7 SCALE SPECS · 20 XPBD CLOTHS · 92 LIVE CITIZENS",
            ));
        }
        self.cinema_override = Some(cinema);

        let caption;
        let time_of_day;
        let mut day_number = 16u16;
        let mut world_map_view: Option<(f32, [f32; 2], usize)> = None;
        let mut archviz_pose: Option<ArchVizPose> = None;
        let mut controller_badge: Option<&'static str> = None;

        if f == 0 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::LuoyangLongmen as u8);
            intent.set_weather = Some(0); // ClearSunlit (`龙门晴光`)
        } else if f == 268 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::YangzhouCanal as u8);
            intent.set_weather = Some(0); // ClearSunlit (`运河碧波`)
        } else if f == 500 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::YanyunPass as u8);
            intent.set_weather = Some(0); // ClearSunlit (`居庸晴雄`) — crisp sunlit mountain pass!
        } else if f == 790 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::YangzhouCanal as u8);
            intent.set_weather = Some(0); // ClearSunlit for crisp [F9] HUD inspection
        }

        let _ = w;
        match beat {
            // === R17: 洛阳龙门 · 伊水石窟 (`-1,450, 2.80, -1,600`) ===
            0 => {
                caption = "M70 序幕 · 洛阳龙门伊水石窟 · 卢舍那大佛龛与皇家牡丹园";
                time_of_day = 0.36;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-1_454.0 + 8.0 * s, 14.2 - 1.0 * s, -1_578.0 - 2.0 * s],
                    look_target: [-1_450.0, 9.2, -1_614.0],
                    fov_deg: 46.0,
                });
            }
            1 => {
                caption = "M70 一 · 洛阳龙门奉先寺 · 灰岩崖壁卢舍那大佛龛与龙门伊阙题匾";
                time_of_day = 0.34;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-1_453.5 + 7.0 * s, 14.2 - 0.5 * s, -1_585.5 - 2.5 * s],
                    look_target: [-1_450.0, 10.6, -1_617.0],
                    fov_deg: 48.0,
                });
            }
            2 => {
                caption = "M70 二 · 洛阳皇家牡丹园 · 重檐八角国色天香亭、姚黄魏紫花圃与游园文士";
                time_of_day = 0.28;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-1_445.5 + 3.5 * s, 9.6 - 0.2 * s, -1_572.5 - 2.0 * s],
                    look_target: [-1_436.0, 5.2, -1_587.5],
                    fov_deg: 46.0,
                });
            }
            3 => {
                caption = "M70 三 · 伊水石桥与西京诗社 · XPBD 牡丹锦幡随风与活态洛阳市民";
                time_of_day = 0.36;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-1_441.0 - 4.0 * s, 8.6, -1_577.0 - 2.0 * s],
                    look_target: [-1_458.0, 5.2, -1_590.0],
                    fov_deg: 46.0,
                });
            }
            4 => {
                caption = "M70 四 · 洛阳龙门晴昼全景 · 伊水贯峡、奉先寺石窟、牡丹园与零串景远山";
                time_of_day = 0.40;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-1_416.0 - 7.0 * s, 21.8 - 1.4 * s, -1_566.0 - 4.0 * s],
                    look_target: [-1_450.0, 7.2, -1_604.0],
                    fov_deg: 46.0,
                });
            }
            // === R18: 扬州二十四桥 · 漕运盐坊 (`+2,100, 1.20, +650`) ===
            5 => {
                caption = "M70 五 · 扬州二十四桥 · 汉白玉单孔月拱桥、大运河碧波与四浮筒画舫";
                time_of_day = 0.38;
                day_number = 17;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_090.5 + 4.0 * s, 8.6 - 0.3 * s, 673.5 - 2.5 * s],
                    look_target: [2_100.0, 3.6, 654.0],
                    fov_deg: 46.0,
                });
            }
            6 => {
                caption = "M70 六 · 大运河真州复闸 · 北宋乔维岳木石船闸绞车、漕船与盐坊吊机";
                time_of_day = 0.30;
                day_number = 17;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_094.0 + 4.5 * s, 9.2 - 0.3 * s, 651.5 - 2.5 * s],
                    look_target: [2_100.5, 4.8, 635.5],
                    fov_deg: 46.0,
                });
            }
            7 => {
                caption = "M70 七 · 瘦西湖柳岸茶坊与两淮盐运司 · XPBD 靛金商旗与淮扬市民早茶";
                time_of_day = 0.38;
                day_number = 17;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_098.0 + 3.0 * s, 8.4, 674.0 - 2.0 * s],
                    look_target: [2_115.0, 4.2, 658.0],
                    fov_deg: 45.0,
                });
            }
            8 => {
                caption = "M70 八 · 扬州大运河全景 · 二十四桥、真州复闸、双漕船、盐运司与垂柳两岸";
                time_of_day = 0.42;
                day_number = 17;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_068.0 + 6.0 * s, 21.5 - 1.5 * s, 686.0 - 4.0 * s],
                    look_target: [2_100.0, 4.2, 648.0],
                    fov_deg: 46.0,
                });
            }
            // === R19: 燕云雄关 · 居庸烽燧 (`-650, 9.80, -3,900`) ===
            9 => {
                caption = "M70 九 · 燕云居庸雄关 · 灰岩条石拱门箭楼、长城翼墙与 XPBD 猩靛军旗";
                time_of_day = 0.36;
                day_number = 18;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-653.5 + 7.0 * s, 18.2 - 0.5 * s, -3_884.0 - 2.5 * s],
                    look_target: [-650.0, 15.8, -3_913.5],
                    fov_deg: 48.0,
                });
            }
            10 => {
                caption = "M70 十 · 燕云边塞狼烟烽燧台 · 夯土青砖瞭望台与炽燃烽火鼎";
                time_of_day = 0.28;
                day_number = 18;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-645.5 + 3.0 * s, 17.6 - 0.3 * s, -3_880.5 - 2.0 * s],
                    look_target: [-632.0, 14.8, -3_901.5],
                    fov_deg: 46.0,
                });
            }
            11 => {
                caption = "M70 十一 · 北境茶马互市 · 三匹大宋战马、拴马桩、军鼓兵器架与戌边将士";
                time_of_day = 0.38;
                day_number = 18;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-654.0 - 3.0 * s, 14.2, -3_881.5 - 2.0 * s],
                    look_target: [-665.0, 11.4, -3_895.0],
                    fov_deg: 45.0,
                });
            }
            12 => {
                caption = "M70 十二 · 燕云雄关晴昼全景 · 居庸铁关、狼烟烽燧、燕山苍岩与万里北疆";
                time_of_day = 0.32;
                day_number = 18;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-622.0 - 6.0 * s, 26.5 - 1.2 * s, -3_870.0 - 4.0 * s],
                    look_target: [-650.0, 14.2, -3_906.0],
                    fov_deg: 46.0,
                });
            }
            // === Song Empire World Map (`M`) + [F9] Safe-Frame HUD + Grand Closing ===
            13 => {
                caption = "M70 十三 · 《千里江山》大宋九州总图 · 24km大陆十九可游州府坐标全览";
                time_of_day = 0.40;
                day_number = 18;
                world_map_view = Some((0.54, [0.0, 0.0], 3));
            }
            14 => {
                caption = "M70 十四 · [F9] 扬州运河宽银幕 HUD 安全框 · 19 州府九学科零裁切";
                time_of_day = 0.38;
                day_number = 19;
                controller_badge = Some(
                    "[F9] Safe-Frame HUD · 19/21 Regions · 18 AR7 Specs · 20 XPBD Cloths · M70",
                );
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_089.0 + 5.0 * s, 9.6, 672.5 - 2.0 * s],
                    look_target: [2_100.0, 4.0, 651.0],
                    fov_deg: 46.0,
                });
            }
            _ => {
                caption = "M70 终章 · 万里山河十九州府 · 扬州二十四桥与大运河碧波";
                time_of_day = 0.42;
                day_number = 19;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_082.0 + 16.0 * s, 14.8, 678.0],
                    look_target: [2_100.0, 4.4, 650.0],
                    fov_deg: 46.0,
                });
            }
        }

        // Emit exactly 16 keyframe PNGs (`m70_00.png`..`m70_15.png`) at clean mid-beat settle frames!
        let mid_frame = b0 + ((b1 - b0) * 6) / 10;
        let keyframe_name = if f == mid_frame && !self.m35_key_emitted[beat] {
            self.m35_key_emitted[beat] = true;
            Some(format!("m70_{beat:02}.png"))
        } else {
            None
        };

        ShowcaseStep {
            intent,
            caption,
            target_zoom: 1.0,
            target_orbit_rad: 0.0,
            time_of_day,
            day_number,
            camera_focus_override: None,
            teleport_mm: None,
            teleport_floor: None,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage: false,
            world_map_view,
            keyframe_name,
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target: false,
            cg_plate: None,
            controller_badge,
            archviz_pose,
        }
    }

    /// M71 Big Regional Expansion Wave 3 Capstone (`19 -> 21` Playable Regions — 100% Complete!)
    /// + Live Dynamic GPU Macro-Region Residency Streaming Stress Proof (`<= 3` active macros!):
    ///   - **R20 `广州番坊 · 南海波斯市`** (`+1,600, 0.80, +4,600`)
    ///   - **R21 `东岳泰山 · 十八盘南天门`** (`+3,400, 18.50, -1,500`)
    ///   - Live LRU Streaming & Eviction Tour across `R20 -> R21 -> R14 -> R17 -> R18 -> R20 -> R21`
    ///     (`5` distinct continent macro-regions visited, `4` live GPU evictions, `resident <= 3` always!)
    fn eval_wave3_capstone_m71_showcase(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let mut intent = PlayerIntent::default();
        let beat = match f {
            0..36 => 0usize,
            36..94 => 1,
            94..152 => 2,
            152..210 => 3,
            210..268 => 4,
            268..326 => 5,
            326..384 => 6,
            384..442 => 7,
            442..500 => 8,
            500..558 => 9,
            558..616 => 10,
            616..674 => 11,
            674..732 => 12,
            732..790 => 13,
            790..856 => 14,
            _ => 15,
        };
        let beat_bounds: [(u32, u32); 16] = [
            (0, 36),
            (36, 94),
            (94, 152),
            (152, 210),
            (210, 268),
            (268, 326),
            (326, 384),
            (384, 442),
            (442, 500),
            (500, 558),
            (558, 616),
            (616, 674),
            (674, 732),
            (732, 790),
            (790, 856),
            (856, 900),
        ];
        let (b0, b1) = beat_bounds[beat];
        let u = ((f.saturating_sub(b0)) as f32 / (b1 - b0).saturating_sub(1).max(1) as f32)
            .clamp(0.0, 1.0);
        let s = u * u * (3.0 - 2.0 * u);

        let mut cinema = CinemaScopeState {
            active: !matches!(beat, 13 | 14),
            hud_clean: !matches!(beat, 13 | 14),
            dof_focal_override: None,
            title_card: None,
        };
        if beat == 0 {
            cinema.title_card = Some((
                "万 里 江 山 · 廿 一 州 府",
                "M71 WAVE 3 CAPSTONE · GUANGZHOU FANFANG · MOUNT TAI · DYNAMIC <=3 GPU STREAMING",
            ));
        } else if beat == 15 {
            cinema.title_card = Some((
                "大 宋 山 河 · 全 境 贯 通",
                "21/21 PLAYABLE REGIONS · <=3 DYNAMIC GPU MACROS · 23 AR7 SPECS · 104 LIVE CITIZENS",
            ));
        }
        self.cinema_override = Some(cinema);

        let caption;
        let time_of_day;
        let mut day_number = 20u16;
        let mut world_map_view: Option<(f32, [f32; 2], usize)> = None;
        let mut archviz_pose: Option<ArchVizPose> = None;
        let mut controller_badge: Option<&'static str> = None;

        // Live 5-Macro-Region Dynamic LRU Streaming Transitions (`resident <= 3` at every frame, 4 evictions!):
        if f == 0 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::GuangzhouFanfang as u8); // resident=1/3
            intent.set_weather = Some(0);
        } else if f == 268 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::TaishanAscent as u8); // resident=2/3
            intent.set_weather = Some(0);
        } else if f == 500 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::LinanWestLake as u8); // resident=3/3
            intent.set_weather = Some(0);
        } else if f == 558 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::LuoyangLongmen as u8); // EVICT R20, resident=3/3
            intent.set_weather = Some(0);
        } else if f == 616 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::YangzhouCanal as u8); // EVICT R21, resident=3/3
            intent.set_weather = Some(0);
        } else if f == 674 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::GuangzhouFanfang as u8); // EVICT R14, RE-SPAWN R20!
            intent.set_weather = Some(0);
        } else if f == 790 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::TaishanAscent as u8); // EVICT R17, RE-SPAWN R21!
            intent.set_weather = Some(0);
        }

        let _ = w;
        match beat {
            // === R20: 广州番坊 · 南海波斯市 (`+1,600, 0.80, +4,600`) ===
            0 => {
                caption = "M71 序幕 · 广州番坊南海波斯市 · 怀圣光塔、翠瓦香料廊与大食蕃舶";
                time_of_day = 0.34;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_595.0 + 8.0 * s, 14.5 - 0.8 * s, 4_624.0 - 2.0 * s],
                    look_target: [1_600.0, 6.2, 4_590.0],
                    fov_deg: 46.0,
                });
            }
            1 => {
                caption = "M71 一 · 广州蕃坊香料廊 · 岭南翠琉璃重檐回廊、波斯商贾与 XPBD 海丝锦旗";
                time_of_day = 0.32;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_598.5 + 7.0 * s, 11.2 - 0.4 * s, 4_611.0 - 2.0 * s],
                    look_target: [1_603.5, 5.2, 4_587.5],
                    fov_deg: 46.0,
                });
            }
            2 => {
                caption = "M71 二 · 广州怀圣光塔 · 二十二米南海航标圆柱古塔与热带榕荫坊市";
                time_of_day = 0.34;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_586.0 - 4.0 * s, 14.8 - 0.4 * s, 4_616.5 - 2.5 * s],
                    look_target: [1_582.5, 10.6, 4_589.0],
                    fov_deg: 48.0,
                });
            }
            3 => {
                caption = "M71 三 · 珠江深水海埠 · 四浮筒大食三角帆蕃舶、大宋福船与市舶司吊机";
                time_of_day = 0.35;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_584.0 + 6.0 * s, 10.5 - 0.3 * s, 4_632.0 - 2.0 * s],
                    look_target: [1_601.0, 3.6, 4_614.0],
                    fov_deg: 46.0,
                });
            }
            4 => {
                caption = "M71 四 · 广州番坊全景 · 怀圣光塔、蕃坊香料市、双海舶与碧波珠江";
                time_of_day = 0.38;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_634.0 - 7.0 * s, 22.8 - 1.2 * s, 4_638.0 - 4.0 * s],
                    look_target: [1_598.0, 5.8, 4_598.0],
                    fov_deg: 46.0,
                });
            }
            // === R21: 东岳泰山 · 十八盘南天门 (`+3,400, 18.50, -1,500`) ===
            5 => {
                caption = "M71 五 · 东岳泰山南天门 · 十八盘青石登天阶、黄琉璃摩空阁与迎客苍松";
                time_of_day = 0.32;
                day_number = 21;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [3_396.5 + 7.0 * s, 27.6 - 0.5 * s, -1_476.0 - 2.5 * s],
                    look_target: [3_400.0, 24.8, -1_505.5],
                    fov_deg: 48.0,
                });
            }
            6 => {
                caption = "M71 六 · 泰山玉皇顶封禅坛 · 大宋真宗封禅石碑（东岳泰山）与双铜礼鼎";
                time_of_day = 0.30;
                day_number = 21;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [3_406.0 + 4.0 * s, 25.4 - 0.3 * s, -1_504.5 - 2.0 * s],
                    look_target: [3_413.5, 22.8, -1_521.5],
                    fov_deg: 46.0,
                });
            }
            7 => {
                caption = "M71 七 · 泰山天街望云亭 · 道观烹茶席、剑碑苍松与登岳朝圣香客";
                time_of_day = 0.28;
                day_number = 21;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [3_400.5 - 2.5 * s, 23.6 - 0.3 * s, -1_510.5 - 1.2 * s],
                    look_target: [3_390.5, 20.9, -1_520.5],
                    fov_deg: 46.0,
                });
            }
            8 => {
                caption = "M71 八 · 东岳泰山全景 · 十八盘、南天门、玉皇顶封禅坛与巍峨苍岩";
                time_of_day = 0.36;
                day_number = 21;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [3_432.0 - 6.0 * s, 38.5 - 1.4 * s, -1_468.0 - 4.0 * s],
                    look_target: [3_400.0, 22.8, -1_508.0],
                    fov_deg: 46.0,
                });
            }
            // === Dynamic GPU Residency Streaming Stress Proof (`resident <= 3`, 4 live evictions & reloads!) ===
            9 => {
                caption = "M71 九 · 动态流式实证 (3/3 驻留) · 无缝跨州入临安西湖雷峰塔与苏堤画舫";
                time_of_day = 0.38;
                day_number = 22;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_839.0 + 6.0 * s, 14.4 - 0.6 * s, 2_221.0 - 2.5 * s],
                    look_target: [1_850.0, 7.6, 2_180.0],
                    fov_deg: 46.0,
                });
            }
            10 => {
                caption = "M71 十 · 动态流式逐出 #1 (逐出广州 · 3/3 驻留) · 洛阳龙门卢舍那大佛龛";
                time_of_day = 0.34;
                day_number = 22;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-1_453.5 + 7.0 * s, 14.2 - 0.5 * s, -1_585.5 - 2.5 * s],
                    look_target: [-1_450.0, 10.6, -1_617.0],
                    fov_deg: 48.0,
                });
            }
            11 => {
                caption = "M71 十一 · 动态流式逐出 #2 (逐出泰山 · 3/3 驻留) · 扬州二十四桥与大运河";
                time_of_day = 0.36;
                day_number = 22;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_090.5 + 4.0 * s, 8.6 - 0.3 * s, 673.5 - 2.5 * s],
                    look_target: [2_100.0, 3.6, 654.0],
                    fov_deg: 46.0,
                });
            }
            12 => {
                caption = "M71 十二 · 动态流式重返广州 (逐出临安 · 零pop-in 重载) · 珠江蕃舶香料港";
                time_of_day = 0.36;
                day_number = 23;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_589.0 + 6.0 * s, 12.6 - 0.4 * s, 4_626.0 - 2.0 * s],
                    look_target: [1_602.0, 5.4, 4_595.0],
                    fov_deg: 46.0,
                });
            }
            // === Song Empire World Map (`M`) + [F9] Safe-Frame HUD (Mount Tai Reload!) + Grand Closing ===
            13 => {
                caption = "M71 十三 · 《千里江山》大宋廿一州府总图 · 21/21 全境贯通与 33 地标全览";
                time_of_day = 0.38;
                day_number = 23;
                world_map_view = Some((0.54, [0.0, 0.0], 22));
            }
            14 => {
                caption = "M71 十四 · [F9] 东岳泰山重载安全框 · 21/21 州府 · 动态 <=3 GPU 宏区流式";
                time_of_day = 0.34;
                day_number = 24;
                controller_badge = Some(
                    "[F9] Safe-Frame HUD · 21/21 Regions · Dynamic GPU <=3 Macros · 24 XPBD Cloths · M71",
                );
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [3_395.0 + 6.0 * s, 27.6, -1_477.5 - 2.0 * s],
                    look_target: [3_400.0, 24.4, -1_505.5],
                    fov_deg: 46.0,
                });
            }
            _ => {
                caption = "M71 终章 · 万里江山廿一州府全境贯通 · 东岳泰山南天门与封禅御坛";
                time_of_day = 0.38;
                day_number = 24;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [3_386.0 + 18.0 * s, 31.8, -1_472.0],
                    look_target: [3_400.0, 24.2, -1_508.0],
                    fov_deg: 46.0,
                });
            }
        }

        // Emit exactly 16 keyframe PNGs (`m71_00.png`..`m71_15.png`) at clean mid-beat settle frames!
        let mid_frame = b0 + ((b1 - b0) * 6) / 10;
        let keyframe_name = if f == mid_frame && !self.m35_key_emitted[beat] {
            self.m35_key_emitted[beat] = true;
            Some(format!("m71_{beat:02}.png"))
        } else {
            None
        };

        ShowcaseStep {
            intent,
            caption,
            target_zoom: 1.0,
            target_orbit_rad: 0.0,
            time_of_day,
            day_number,
            camera_focus_override: None,
            teleport_mm: None,
            teleport_floor: None,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage: false,
            world_map_view,
            keyframe_name,
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target: false,
            cg_plate: None,
            controller_badge,
            archviz_pose,
        }
    }

    /// M72 Imperial 21-Region Caravan, Grand Canal Grain Barge & Coastal Maritime Fleet Network
    /// + Rayleigh Sky-Bounce & Filmic Chiaroscuro V3 (`900` frames = `30.0 s @ 30 fps`):
    ///   - Tours 7 dynamically streamed macro-regions (`R18 -> R14 -> R16 -> R19 -> R17 -> R20 -> R21 -> R18`)
    ///     proving `resident <= 3/3` at every frame with live GPU evictions and zero pop-in reloads!
    ///   - Showcases all 3 new parallel-baked Blender hero convoys (`m72_grand_canal_grain_barge.glb`,
    ///     `m72_silk_road_camel_caravan.glb` 2-camel train, `m72_imperial_ox_cart.glb`), live maritime
    ///     harbor fleet, 12 live moving convoy seals on the `《千里江山》` Empire Atlas, and Rayleigh V3 chiaroscuro!
    fn eval_empire_transit_chiaroscuro_m72_showcase(
        &mut self,
        f: u32,
        w: &SimWorld,
    ) -> ShowcaseStep {
        let mut intent = PlayerIntent::default();
        let beat = match f {
            0..36 => 0usize,
            36..94 => 1,
            94..152 => 2,
            152..210 => 3,
            210..268 => 4,
            268..326 => 5,
            326..384 => 6,
            384..442 => 7,
            442..500 => 8,
            500..558 => 9,
            558..616 => 10,
            616..674 => 11,
            674..732 => 12,
            732..790 => 13,
            790..856 => 14,
            _ => 15,
        };
        let beat_bounds: [(u32, u32); 16] = [
            (0, 36),
            (36, 94),
            (94, 152),
            (152, 210),
            (210, 268),
            (268, 326),
            (326, 384),
            (384, 442),
            (442, 500),
            (500, 558),
            (558, 616),
            (616, 674),
            (674, 732),
            (732, 790),
            (790, 856),
            (856, 900),
        ];
        let (b0, b1) = beat_bounds[beat];
        let u = ((f.saturating_sub(b0)) as f32 / (b1 - b0).saturating_sub(1).max(1) as f32)
            .clamp(0.0, 1.0);
        let s = u * u * (3.0 - 2.0 * u);

        let mut cinema = CinemaScopeState {
            active: !matches!(beat, 13 | 14),
            hud_clean: !matches!(beat, 13 | 14),
            dof_focal_override: None,
            title_card: None,
        };
        if beat == 0 {
            cinema.title_card = Some((
                "大 宋 万 里 · 水 陆 漕 运",
                "M72 EMPIRE TRANSIT · 12 LIVE CONVOYS · GRAND CANAL · SILK ROAD · RAYLEIGH V3",
            ));
        } else if beat == 15 {
            cinema.title_card = Some((
                "万 里 漕 运 · 丝 路 畅 通",
                "12 IMPERIAL CONVOYS · 21/21 REGIONS · <=3 GPU STREAMING · RAYLEIGH CHIAROSCURO V3",
            ));
        }
        self.cinema_override = Some(cinema);

        // Live 7-Macro-Region Dynamic LRU Streaming Transitions (`resident <= 3/3` every frame, 5 live evictions!)
        if f == 0 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::YangzhouCanal as u8);
            intent.set_weather = Some(0);
        } else if f == 152 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::LinanWestLake as u8);
            intent.set_weather = Some(0);
        } else if f == 210 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::DunhuangMogao as u8);
            intent.set_weather = Some(0);
        } else if f == 326 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::YanyunPass as u8);
            intent.set_weather = Some(0);
        } else if f == 384 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::LuoyangLongmen as u8);
            intent.set_weather = Some(0);
        } else if f == 500 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::GuangzhouFanfang as u8);
            intent.set_weather = Some(0);
        } else if f == 616 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::TaishanAscent as u8);
            intent.set_weather = Some(0);
        } else if f == 790 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::YangzhouCanal as u8); // RELOAD R18!
            intent.set_weather = Some(0);
        }

        let caption;
        let time_of_day;
        let mut day_number = 25u16;
        let mut world_map_view: Option<(f32, [f32; 2], usize)> = None;
        let mut archviz_pose: Option<ArchVizPose> = None;
        let mut controller_badge: Option<&'static str> = None;

        // Track live convoy world coordinates smoothly so cameras frame moving vessels/caravans heroically!
        let c_pos = |cid: usize, fallback: [f32; 3]| -> [f32; 3] {
            w.empire_transit.convoys.get(cid).map_or(fallback, |c| {
                [
                    c.local_x_mm as f32 * 0.001,
                    c.lane_y_mm as f32 * 0.001,
                    c.local_z_mm as f32 * 0.001,
                ]
            })
        };

        match beat {
            0 => {
                caption = "M72 序幕 · 大宋万里水陆漕运商旅网 · 十二支活态商队与瑞利天光明暗 V3";
                time_of_day = 0.34;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_086.0 + 4.0 * s, 9.2, 686.0 - 2.0 * s],
                    look_target: [2_100.0, 3.8, 658.0],
                    fov_deg: 46.0,
                });
            }
            1 => {
                caption = "M72 一 · 扬州大运河官漕甲号 · 平底硬帆粮船与二十四桥碧波浮力航行";
                time_of_day = 0.32;
                let p = c_pos(0, [2_097.2, 1.15, 673.0]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_084.5 + 2.5 * s, 6.8, p[2] + 9.5 - 2.0 * s],
                    look_target: [p[0] + 1.5, 3.2, p[2] - 4.0],
                    fov_deg: 46.0,
                });
            }
            2 => {
                caption = "M72 二 · 两淮盐纲乙号 · 漕运官船过真州复闸与运河盐坊埠头";
                time_of_day = 0.34;
                let p = c_pos(1, [2_102.8, 1.15, 623.0]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_120.0 - 3.0 * s, 10.2, 616.0 + 2.5 * s],
                    look_target: [2_100.0, 3.8, p[2] + 9.5],
                    fov_deg: 46.0,
                });
            }
            3 => {
                caption = "M72 三 · 临安西湖贡丝官船 · 碧水硬帆横渡苏堤映照雷峰古塔";
                time_of_day = 0.35;
                day_number = 26;
                let p = c_pos(2, [1_850.0, 1.45, 2_196.5]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [p[0] - 10.0 + 6.0 * s, 8.2, 2_215.5 - 1.5 * s],
                    look_target: [p[0] * 0.55 + 1_850.0 * 0.45, 4.8, 2_190.0],
                    fov_deg: 46.0,
                });
            }
            4 => {
                caption = "M72 四 · 河西丝路敦煌驼队 · 双峰骆驼织锦商帮行经莫高九层楼";
                time_of_day = 0.32;
                day_number = 26;
                let p = c_pos(4, [-4_806.0, 6.40, -2_086.0]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [p[0] - 5.5 + 4.5 * s, 10.6, -2_071.5 - 1.5 * s],
                    look_target: [p[0] + 1.5, 8.6, -2_092.0],
                    fov_deg: 46.0,
                });
            }
            5 => {
                caption = "M72 五 · 敦煌鸣沙丝路驼帮特写 · 波斯锦毯、蜀锦丝卷与月牙清泉";
                time_of_day = 0.30;
                day_number = 26;
                let p = c_pos(5, [-4_804.0, 6.40, -2_080.5]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [p[0] + 7.5 - 3.0 * s, 9.2, -2_069.5 - 1.2 * s],
                    look_target: [p[0] - 1.5, 7.6, p[2] - 2.0],
                    fov_deg: 45.0,
                });
            }
            6 => {
                caption = "M72 六 · 燕云军饷官驿辎重车 · 十二辐铁轮竹篷官车驰赴居庸雄关";
                time_of_day = 0.34;
                day_number = 27;
                let p = c_pos(7, [-650.0, 9.80, -3_892.0]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-639.0 - 2.5 * s, 13.8, p[2] + 10.5 - 2.5 * s],
                    look_target: [-650.0, 12.2, p[2] - 8.0],
                    fov_deg: 46.0,
                });
            }
            7 => {
                caption = "M72 七 · 西京洛阳花纲官驿车 · 官造辎重满载牡丹典籍赴伊水石窟";
                time_of_day = 0.30;
                day_number = 27;
                let p = c_pos(8, [-1_450.0, 2.80, -1_577.5]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-1_454.5 + 4.0 * s, 7.8, -1_563.5 - 1.5 * s],
                    look_target: [p[0] * 0.35 + (-1_445.5) * 0.65, 5.2, -1_583.5],
                    fov_deg: 46.0,
                });
            }
            8 => {
                caption = "M72 八 · 洛阳龙门瑞利天光实证 · 卢舍那大佛龛澄澈冷调天光暗部";
                time_of_day = 0.34;
                day_number = 27;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-1_453.5 + 7.0 * s, 14.2 - 0.5 * s, -1_585.5 - 2.5 * s],
                    look_target: [-1_450.0, 10.6, -1_617.0],
                    fov_deg: 48.0,
                });
            }
            9 => {
                caption = "M72 九 · 南海市舶大食蕃舶与福船编队 · 珠江航道瑞利天光清透水色";
                time_of_day = 0.33;
                day_number = 28;
                let p = c_pos(10, [1_600.0, 0.72, 4_627.5]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [p[0] - 12.0 + 6.0 * s, 10.8 - 0.3 * s, 4_645.0 - 2.0 * s],
                    look_target: [p[0] + 2.0, 3.8, 4_616.0],
                    fov_deg: 46.0,
                });
            }
            10 => {
                caption = "M72 十 · 广州番坊香料廊与怀圣光塔 · 电影级瑞利冷天光暗部无死黑";
                time_of_day = 0.32;
                day_number = 28;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_595.0 + 7.0 * s, 11.4 - 0.3 * s, 4_612.0 - 2.0 * s],
                    look_target: [1_601.0, 5.4, 4_588.0],
                    fov_deg: 46.0,
                });
            }
            11 => {
                caption = "M72 十一 · 东岳泰山封禅香火官车 · 满载沉香祭器抵十八盘南天门";
                time_of_day = 0.32;
                day_number = 28;
                let p = c_pos(9, [3_400.0, 18.50, -1_477.5]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [p[0] - 8.5 + 6.0 * s, 23.8, -1_463.5 - 2.0 * s],
                    look_target: [p[0] * 0.45 + 3_400.0 * 0.55, 22.8, -1_496.0],
                    fov_deg: 47.0,
                });
            }
            12 => {
                caption = "M72 十二 · 泰山天街望云亭 · 瑞利冷天光透亮檐影与苍岩古松";
                time_of_day = 0.30;
                day_number = 28;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [3_400.5 - 2.5 * s, 23.6 - 0.3 * s, -1_510.5 - 1.2 * s],
                    look_target: [3_390.5, 20.9, -1_520.5],
                    fov_deg: 46.0,
                });
            }
            13 => {
                caption = "M72 十三 · 《千里江山》大宋活态水陆舆图 · 十二支舟驼车舶实时巡行";
                time_of_day = 0.36;
                day_number = 29;
                world_map_view = Some((0.54, [0.0, 0.0], 11));
            }
            14 => {
                caption = "M72 十四 · [F9] 扬州大运河重载安全框 · 12商队 · <=3 GPU 流式零延迟";
                time_of_day = 0.34;
                day_number = 29;
                controller_badge = Some(
                    "[F9] Safe-Frame HUD · 12 Imperial Convoys · Rayleigh V3 · 26 AR7 Specs · M72",
                );
                let p = c_pos(0, [2_097.2, 1.15, 672.0]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_085.0 + 4.0 * s, 8.8, p[2] + 9.0 - 2.0 * s],
                    look_target: [2_100.0, 3.8, 656.0],
                    fov_deg: 46.0,
                });
            }
            _ => {
                caption = "M72 终章 · 万里漕运丝路畅通 · 大宋廿一州府水陆通衢";
                time_of_day = 0.36;
                day_number = 29;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_082.0 + 14.0 * s, 14.6, 680.0],
                    look_target: [2_100.0, 4.2, 652.0],
                    fov_deg: 46.0,
                });
            }
        }

        // Emit exactly 16 keyframe PNGs (`m72_00.png`..`m72_15.png`) at clean mid-beat settle frames!
        let mid_frame = b0 + ((b1 - b0) * 6) / 10;
        let keyframe_name = if f == mid_frame && !self.m35_key_emitted[beat] {
            self.m35_key_emitted[beat] = true;
            Some(format!("m72_{beat:02}.png"))
        } else {
            None
        };

        ShowcaseStep {
            intent,
            caption,
            target_zoom: 1.0,
            target_orbit_rad: 0.0,
            time_of_day,
            day_number,
            camera_focus_override: None,
            teleport_mm: None,
            teleport_floor: None,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage: false,
            world_map_view,
            keyframe_name,
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target: false,
            cg_plate: None,
            controller_badge,
            archviz_pose,
        }
    }

    /// M73 Botaniq High-Density 5-Stratum Vegetation Enrichment + Interactive Convoy Escort & Arbitrage
    /// (`900` frames = `30.0 s @ 30 fps`, touring Core Hub + ALL 8 dynamically streamed macro-regions!):
    ///   - Proves dense multi-stratum Botaniq flora (6 alpha-cutout Blender GLB species + batched
    ///     800-1200 tuft meadow/wildflower/reed carpets per region) with zero plaza/water clipping!
    ///   - Exercises live M73 Convoy Escort & Cross-Region Arbitrage contracts across 7 convoys while
    ///     keeping M71 `resident <= 3/3` dynamic GPU streaming clean across 8 spawns & 6 live evictions!
    fn eval_botaniq_ecosystem_convoy_m73_showcase(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        let mut intent = PlayerIntent::default();
        let beat = match f {
            0..36 => 0usize,
            36..94 => 1,
            94..152 => 2,
            152..210 => 3,
            210..268 => 4,
            268..326 => 5,
            326..384 => 6,
            384..442 => 7,
            442..500 => 8,
            500..558 => 9,
            558..616 => 10,
            616..674 => 11,
            674..732 => 12,
            732..790 => 13,
            790..856 => 14,
            _ => 15,
        };
        let beat_bounds: [(u32, u32); 16] = [
            (0, 36),
            (36, 94),
            (94, 152),
            (152, 210),
            (210, 268),
            (268, 326),
            (326, 384),
            (384, 442),
            (442, 500),
            (500, 558),
            (558, 616),
            (616, 674),
            (674, 732),
            (732, 790),
            (790, 856),
            (856, 900),
        ];
        let (b0, b1) = beat_bounds[beat];
        let u = ((f.saturating_sub(b0)) as f32 / (b1 - b0).saturating_sub(1).max(1) as f32)
            .clamp(0.0, 1.0);
        let s = u * u * (3.0 - 2.0 * u);

        let mut cinema = CinemaScopeState {
            active: beat != 14,
            hud_clean: beat != 14,
            dof_focal_override: None,
            title_card: None,
        };
        if beat == 0 {
            cinema.title_card = Some((
                "万 木 葱 茏 · 押 镖 护 漕",
                "M73 BOTANIQ 5-STRATUM VEGETATION · 10,000+ FLORA CLUSTERS · CONVOY ESCORT",
            ));
        } else if beat == 15 {
            cinema.title_card = Some((
                "千 里 青 绿 · 商 旅 护 漕",
                "6 BOTANIQ HERO SPECIES · 32 AR7 SPECS · DYNAMIC <=3 GPU STREAMING · M73",
            ));
        }
        self.cinema_override = Some(cinema);

        // Tour Core Hub + ALL 8 dynamically streamed macro-regions + trigger live M73 Convoy Escort & Arbitrage!
        if f == 0 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::QingheTown as u8);
            intent.set_weather = Some(0);
        } else if f == 94 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::YangzhouCanal as u8);
            intent.set_weather = Some(0);
        } else if f == 124 {
            intent.convoy_action = Some((0, 0)); // Yangzhou Grand Canal Grain Barge Escort & Arbitrage!
        } else if f == 210 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::LinanWestLake as u8);
            intent.set_weather = Some(0);
        } else if f == 238 {
            intent.convoy_action = Some((2, 0)); // Lin'an West Lake Silk Barge Escort!
        } else if f == 268 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::LuoyangLongmen as u8);
            intent.set_weather = Some(0);
        } else if f == 296 {
            intent.convoy_action = Some((8, 0)); // Luoyang Imperial Peony Cart Escort!
        } else if f == 384 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::ChengduBrocade as u8);
            intent.set_weather = Some(0);
        } else if f == 412 {
            intent.convoy_action = Some((6, 0)); // Chengdu Shu-Brocade Caravan Escort!
        } else if f == 442 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::DunhuangMogao as u8);
            intent.set_weather = Some(0);
        } else if f == 470 {
            intent.convoy_action = Some((4, 0)); // Dunhuang Silk-Road Camel Caravan Escort!
        } else if f == 500 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::GuangzhouFanfang as u8);
            intent.set_weather = Some(0);
        } else if f == 584 {
            intent.convoy_action = Some((10, 0)); // Guangzhou Maritime Dhow Escort & Tariff Trade!
        } else if f == 616 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::TaishanAscent as u8);
            intent.set_weather = Some(0);
        } else if f == 644 {
            intent.convoy_action = Some((9, 0)); // Mount Tai Fengshan Supply Cart Escort!
        } else if f == 732 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::YanyunPass as u8);
            intent.set_weather = Some(0);
        } else if f == 760 {
            intent.convoy_action = Some((7, 0)); // Yanyun Frontier Ox-Cart Escort!
        } else if f == 790 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::YangzhouCanal as u8); // RELOAD R18!
            intent.set_weather = Some(0);
        }

        let caption;
        let time_of_day;
        let mut day_number = 30u16;
        let archviz_pose: Option<ArchVizPose>;
        let mut controller_badge: Option<&'static str> = None;

        let c_pos = |cid: usize, fallback: [f32; 3]| -> [f32; 3] {
            w.empire_transit.convoys.get(cid).map_or(fallback, |c| {
                [
                    c.local_x_mm as f32 * 0.001,
                    c.lane_y_mm as f32 * 0.001,
                    c.local_z_mm as f32 * 0.001,
                ]
            })
        };

        match beat {
            0 => {
                caption =
                    "M73 序幕 · 万木葱茏五层生态植被 · 江南垂柳、迎客苍松、岭南古榕与押镖护漕";
                time_of_day = 0.34;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [6.0 + 4.0 * s, 9.4, 48.0 - 2.0 * s],
                    look_target: [19.5, 2.2, 33.5],
                    fov_deg: 46.0,
                });
            }
            1 => {
                caption = "M73 一 · 清河栖霞书院荷池与翠竹 · Botaniq 碧水荷花芦苇、垂柳牡丹全覆盖";
                time_of_day = 0.33;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [7.5 + 3.5 * s, 7.6, 46.5 - 2.0 * s],
                    look_target: [20.5, 2.0, 32.5],
                    fov_deg: 46.0,
                });
            }
            2 => {
                caption = "M73 二 · 扬州大运河垂柳竹林与押镖护漕 · 官漕粮船穿梭碧水蒲苇莲丛";
                time_of_day = 0.32;
                let p = c_pos(0, [2_097.2, 1.15, 672.0]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_091.5 + 2.0 * s, 9.8, 686.0 - 2.0 * s],
                    look_target: [2_100.0, 3.6, (p[2] - 8.0).min(658.0)],
                    fov_deg: 47.0,
                });
            }
            3 => {
                caption = "M73 三 · 扬州真州复闸与五层生态堤岸 · 千簇草甸野花、垂柳与翠篁连绵";
                time_of_day = 0.34;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_122.0 - 3.0 * s, 10.8, 616.5 + 2.5 * s],
                    look_target: [2_098.0, 3.6, 636.0],
                    fov_deg: 46.0,
                });
            }
            4 => {
                caption = "M73 四 · 临安西湖接天莲叶与垂柳苏堤 · 贡丝官船押运映照雷峰古塔";
                time_of_day = 0.35;
                day_number = 31;
                let p = c_pos(2, [1_850.0, 1.45, 2_196.5]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_832.0 + 8.0 * s, 9.0, 2_218.5 - 1.5 * s],
                    look_target: [p[0] * 0.4 + 1_850.0 * 0.6, 4.6, 2_188.0],
                    fov_deg: 47.0,
                });
            }
            5 => {
                caption =
                    "M73 五 · 洛阳御苑牡丹花丛精雕重塑 · 多层重瓣姚黄魏紫、伊水蒲苇与花纲官车";
                time_of_day = 0.31;
                day_number = 31;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-1_454.0 + 4.0 * s, 7.6, -1_564.0 - 1.5 * s],
                    look_target: [-1_444.0, 4.8, -1_585.5],
                    fov_deg: 46.0,
                });
            }
            6 => {
                caption = "M73 六 · 洛阳龙门伊水青绿生态画卷 · 岸柳修竹簇拥奉先寺卢舍那大佛";
                time_of_day = 0.33;
                day_number = 31;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-1_462.0 + 10.0 * s, 13.8 - 0.5 * s, -1_575.0 - 2.0 * s],
                    look_target: [-1_450.0, 8.8, -1_614.0],
                    fov_deg: 48.0,
                });
            }
            7 => {
                caption = "M73 七 · 成都锦官蜀南翠竹林海与茶马驼队 · 十四丛修竹环拥大宋交子务";
                time_of_day = 0.32;
                day_number = 32;
                let p = c_pos(6, [-3_200.0, 3.20, 1_664.5]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-3_216.0 + 7.0 * s, 11.2, 1_676.0 - 2.0 * s],
                    look_target: [p[0] * 0.35 + (-3_200.0) * 0.65, 5.8, 1_644.0],
                    fov_deg: 47.0,
                });
            }
            8 => {
                caption = "M73 八 · 河西敦煌鸣沙绿洲蒲苇荷莲 · 丝路双峰驼队护镖驰过月牙清泉";
                time_of_day = 0.32;
                day_number = 32;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-4_790.0 - 4.0 * s, 11.2, -2_068.0 - 1.5 * s],
                    look_target: [-4_792.0, 8.2, -2_096.0],
                    fov_deg: 48.0,
                });
            }
            9 => {
                caption = "M73 九 · 广州番坊岭南气根古榕密林 · 热带翠竹繁花簇拥南海香料回廊";
                time_of_day = 0.32;
                day_number = 33;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_590.0 + 8.0 * s, 12.2 - 0.4 * s, 4_616.0 - 2.0 * s],
                    look_target: [1_600.0, 5.8, 4_584.0],
                    fov_deg: 48.0,
                });
            }
            10 => {
                caption = "M73 十 · 广州珠江海埠大食蕃舶押运 · 亚热带岸苇榕荫与南海市舶贸易";
                time_of_day = 0.34;
                day_number = 33;
                let p = c_pos(10, [1_600.0, 0.72, 4_627.5]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [p[0] - 12.0 + 6.0 * s, 11.2 - 0.3 * s, 4_644.0 - 2.0 * s],
                    look_target: [1_600.0, 4.2, 4_610.0],
                    fov_deg: 47.0,
                });
            }
            11 => {
                caption = "M73 十一 · 东岳泰山迎客苍松与高山草甸 · 封禅香火官车护行十八盘南天门";
                time_of_day = 0.32;
                day_number = 33;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [3_386.0 + 8.0 * s, 24.4, -1_461.0 - 2.0 * s],
                    look_target: [3_400.0, 23.0, -1_498.0],
                    fov_deg: 48.0,
                });
            }
            12 => {
                caption = "M73 十二 · 泰山天街绝顶苍松杜鹃全景 · 苍岩翠柏拥簇玉皇顶封禅御坛";
                time_of_day = 0.34;
                day_number = 33;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [3_432.0 - 6.0 * s, 37.8 - 1.2 * s, -1_468.0 - 3.5 * s],
                    look_target: [3_400.0, 22.8, -1_508.0],
                    fov_deg: 47.0,
                });
            }
            13 => {
                caption = "M73 十三 · 燕云雄关塞外草原与岭松 · 八百簇风蚀草甸伴军饷官车驰关";
                time_of_day = 0.34;
                day_number = 34;
                let p = c_pos(7, [-650.0, 9.80, -3_892.0]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-636.0 - 3.0 * s, 15.2, p[2] + 13.0 - 2.5 * s],
                    look_target: [-650.0, 12.6, -3_908.0],
                    fov_deg: 48.0,
                });
            }
            14 => {
                caption =
                    "M73 十四 · [F9] 扬州大运河生态重载安全框 · 五层Botaniq植被与押镖护漕零延迟";
                time_of_day = 0.34;
                day_number = 34;
                controller_badge = Some(
                    "[F9] Safe-Frame HUD · Botaniq 5-Stratum Flora · 32 AR7 Specs · Convoy Escort · M73",
                );
                let p = c_pos(0, [2_097.2, 1.15, 672.0]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_083.0 + 4.0 * s, 9.4, p[2] + 10.0 - 2.0 * s],
                    look_target: [2_100.0, 3.8, 654.0],
                    fov_deg: 47.0,
                });
            }
            _ => {
                caption = "M73 终章 · 千里青绿商旅护漕 · 大宋廿一州府万木葱茏";
                time_of_day = 0.36;
                day_number = 34;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_078.0 + 14.0 * s, 15.4, 682.0],
                    look_target: [2_100.0, 4.2, 650.0],
                    fov_deg: 47.0,
                });
            }
        }

        let mid_frame = b0 + ((b1 - b0) * 6) / 10;
        let keyframe_name = if f == mid_frame && !self.m35_key_emitted[beat] {
            self.m35_key_emitted[beat] = true;
            Some(format!("m73_{beat:02}.png"))
        } else {
            None
        };

        ShowcaseStep {
            intent,
            caption,
            target_zoom: 1.0,
            target_orbit_rad: 0.0,
            time_of_day,
            day_number,
            camera_focus_override: None,
            teleport_mm: None,
            teleport_floor: None,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage: false,
            world_map_view: None,
            keyframe_name,
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target: false,
            cg_plate: None,
            controller_badge,
            archviz_pose,
        }
    }

    /// M74 Showcase (`风拂万木 · 远黛重峦 · 镖路伏击`):
    /// 16-beat 1080p showcase across Qinghe Core Hub + ALL 8 dynamically streamed macro-regions (`<= 3/3` LRU),
    /// proving:
    ///   1. Zero-banding stochastic `SongMacroTerrainMaterial` distant mountain vistas across all 4 Song seasons;
    ///   2. Root-locked GPU `BotaniqWindMaterial` gust sway + `BotaniqWindTree` canopy breathing;
    ///   3. Live playable real-time Convoy Escort Ambush Combat (`3` armored HM08 raiders + Wuxia AoE defeat & tariff conservation).
    #[allow(clippy::too_many_lines)]
    fn eval_wind_terrain_ambush_m74_showcase(&mut self, frame: u32, w: &SimWorld) -> ShowcaseStep {
        let f = frame.min(899);
        let mut intent = PlayerIntent::default();
        self.locale_override = Some(jianghu_core::UiLocale::Bilingual);

        let beat: usize = match f {
            0..=37 => 0,
            38..=93 => 1,
            94..=151 => 2,
            152..=209 => 3,
            210..=267 => 4,
            268..=325 => 5,
            326..=383 => 6,
            384..=441 => 7,
            442..=499 => 8,
            500..=557 => 9,
            558..=615 => 10,
            616..=673 => 11,
            674..=731 => 12,
            732..=789 => 13,
            790..=855 => 14,
            _ => 15,
        };
        let beat_bounds: [(u32, u32); 16] = [
            (0, 38),
            (38, 94),
            (94, 152),
            (152, 210),
            (210, 268),
            (268, 326),
            (326, 384),
            (384, 442),
            (442, 500),
            (500, 558),
            (558, 616),
            (616, 674),
            (674, 732),
            (732, 790),
            (790, 856),
            (856, 900),
        ];
        let (b0, b1) = beat_bounds[beat];
        let u = ((f.saturating_sub(b0)) as f32 / (b1 - b0).saturating_sub(1).max(1) as f32)
            .clamp(0.0, 1.0);
        let s = u * u * (3.0 - 2.0 * u);

        let mut cinema = CinemaScopeState {
            active: beat != 14,
            hud_clean: beat != 14,
            dof_focal_override: None,
            title_card: None,
        };
        if beat == 0 {
            cinema.title_card = Some((
                "风 拂 万 木 · 远 黛 重 峦",
                "M74 BOTANIQ WIND SWAY · STOCHASTIC SHANSHUI TERRAIN · 4 SEASONS · CONVOY AMBUSH",
            ));
        } else if beat == 15 {
            cinema.title_card = Some((
                "山 川 无 界 · 镖 路 长 歌",
                "ZERO CONTOUR BANDING · 4-SEASON FLORA · LIVE WUXIA CONVOY COMBAT · M74",
            ));
        }
        self.cinema_override = Some(cinema);

        let mut teleport_mm: Option<(i32, i32)> = None;
        let mut lock_on_target = false;
        let mut ensure_full_rage = false;

        // Four-Season Continental Tour (driven authentically by `day_number` -> `SongSeason::from_day`, zero daytime lanterns!)
        // + Live Playable Convoy Escort Ambush Combat in Luoyang (Beats 7-8)!
        if f == 0 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::QingheTown as u8);
            intent.set_weather = Some(0);
        } else if f == 94 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::YangzhouCanal as u8);
            intent.set_weather = Some(0);
        } else if f == 120 {
            intent.convoy_action = Some((0, 0));
        } else if f == 152 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::LinanWestLake as u8);
            intent.set_weather = Some(1); // MountainMist
        } else if f == 210 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::GuangzhouFanfang as u8);
            intent.set_weather = Some(0);
        } else if f == 268 {
            intent.set_weather = Some(5); // GoldenAfterglow
        } else if f == 290 {
            intent.convoy_action = Some((10, 0));
        } else if f == 326 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::LuoyangLongmen as u8);
            intent.set_weather = Some(0);
        } else if f == 384 {
            // Beat 7: Hero steps right beside Luoyang's Imperial Flower Ox-Cart as 3 ambush raiders strike!
            let c8 = w
                .empire_transit
                .convoys
                .get(8)
                .map_or((-1_448_000, -1_577_500), |c| (c.local_x_mm, c.local_z_mm));
            teleport_mm = Some((c8.0 - 2_000, c8.1 + 1_600));
            intent.set_weather = Some(0);
        } else if f == 392 {
            intent.convoy_action = Some((8, 2)); // M74 MODE 2: Spawn 3 live armored HM08 ambush raiders!
        } else if f == 446 {
            // Beat 8: Hero unleashes Menpai Wuxia Dragon AoE (`飞龙在天` / `天下无狗`) clearing all 3 raiders!
            ensure_full_rage = true;
            intent.cast_menpai_skill = Some(0); // Feilong Zaitian orbiting golden dragons
            lock_on_target = true;
        } else if f == 468 {
            intent.cast_menpai_skill = Some(1); // Tianxia Wugou ground dragon shockwave AoE!
            lock_on_target = true;
        } else if f == 500 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::ChengduBrocade as u8);
            intent.set_weather = Some(0);
        } else if f == 526 {
            intent.convoy_action = Some((6, 0));
        } else if f == 558 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::DunhuangMogao as u8);
            intent.set_weather = Some(0);
        } else if f == 584 {
            intent.convoy_action = Some((4, 0));
        } else if f == 616 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::TaishanAscent as u8);
            intent.set_weather = Some(0);
        } else if f == 644 {
            intent.convoy_action = Some((9, 0));
        } else if f == 732 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::YanyunPass as u8);
            intent.set_weather = Some(0);
        } else if f == 758 {
            intent.convoy_action = Some((7, 0));
        } else if f == 790 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::YangzhouCanal as u8); // RELOAD R18!
            intent.set_weather = Some(0);
        }
        if beat == 7 || beat == 8 {
            lock_on_target = true;
        }

        let caption;
        let time_of_day;
        // Authentic Northern Song Four-Season calendar (`Day 1..7=Spring, 8..14=Summer, 15..21=Autumn, 22..28=Winter, 29..35=Spring`)
        let day_number = match beat {
            0..=3 => 3u16,    // Spring (`春霁`)
            4..=5 => 10u16,   // Summer (`盛夏`)
            6..=10 => 18u16,  // Autumn (`金秋`)
            11..=13 => 25u16, // Winter (`朔冬`)
            _ => 31u16,       // Spring Return (`春归`)
        };
        let archviz_pose: Option<ArchVizPose>;
        let mut controller_badge: Option<&'static str> = None;

        let c_pos = |cid: usize, fallback: [f32; 3]| -> [f32; 3] {
            w.empire_transit.convoys.get(cid).map_or(fallback, |c| {
                [
                    c.local_x_mm as f32 * 0.001,
                    c.lane_y_mm as f32 * 0.001,
                    c.local_z_mm as f32 * 0.001,
                ]
            })
        };

        match beat {
            0 => {
                caption = "M74 序幕 · 风拂万木、远黛重峦与押镖伏击实战 · 四时山河无缝演进";
                time_of_day = 0.34;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [7.5 + 3.5 * s, 7.6, 46.5 - 2.0 * s],
                    look_target: [20.5, 2.0, 32.5],
                    fov_deg: 46.0,
                });
            }
            1 => {
                caption = "M74 一 · [春霁] 清河栖霞荷池与摇曳翠竹 · GPU 根锁风摇零浮空";
                time_of_day = 0.33;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [7.5 + 3.5 * s, 7.6, 46.5 - 2.0 * s],
                    look_target: [20.5, 2.0, 32.5],
                    fov_deg: 46.0,
                });
            }
            2 => {
                caption = "M74 二 · [春霁] 扬州二十四桥远黛青绿山水 · 零等高条纹林海与漕船";
                time_of_day = 0.32;
                let p = c_pos(0, [2_097.2, 1.15, 672.0]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_091.5 + 2.0 * s, 9.8, 686.0 - 2.0 * s],
                    look_target: [2_100.0, 3.6, (p[2] - 8.0).min(658.0)],
                    fov_deg: 47.0,
                });
            }
            3 => {
                caption = "M74 三 · [春岚] 临安西湖瑞利远山云霭 · 垂柳苏堤与雷峰夕照";
                time_of_day = 0.35;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_832.0 + 8.0 * s, 9.0, 2_218.5 - 1.5 * s],
                    look_target: [1_850.0, 4.6, 2_188.0],
                    fov_deg: 47.0,
                });
            }
            4 => {
                caption = "M74 四 · [盛夏] 广州番坊浓绿林峦与摇曳古榕 · 零条纹岭南苍翠群山";
                time_of_day = 0.33;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_590.0 + 8.0 * s, 12.2 - 0.4 * s, 4_616.0 - 2.0 * s],
                    look_target: [1_600.0, 5.8, 4_584.0],
                    fov_deg: 48.0,
                });
            }
            5 => {
                caption = "M74 五 · [夏霞] 广州珠江海埠大食蕃舶 · 瑞利晚霞映照南海帆影";
                time_of_day = 0.37;
                let p = c_pos(10, [1_600.0, 0.72, 4_627.5]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [p[0] - 12.0 + 6.0 * s, 11.2 - 0.3 * s, 4_644.0 - 2.0 * s],
                    look_target: [1_600.0, 4.2, 4_610.0],
                    fov_deg: 47.0,
                });
            }
            6 => {
                caption = "M74 六 · [金秋] 洛阳龙门霜枫银杏远山与御苑牡丹 · 秋草摇曳伊水畔";
                time_of_day = 0.32;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-1_462.0 + 10.0 * s, 13.8 - 0.5 * s, -1_575.0 - 2.0 * s],
                    look_target: [-1_450.0, 8.8, -1_614.0],
                    fov_deg: 48.0,
                });
            }
            7 => {
                caption = "M74 七 · [押镖伏击] 黑风山劫镖寨主率悍匪突袭洛阳花纲官车！";
                time_of_day = 0.33;
                let p = c_pos(8, [-1_448.0, 2.80, -1_577.5]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [p[0] - 12.2 + 2.5 * s, 8.2, p[2] + 13.8 - 1.5 * s],
                    look_target: [p[0] - 0.5, 4.1, p[2] - 1.5],
                    fov_deg: 46.0,
                });
            }
            8 => {
                caption = "M74 八 · [护镖破阵] 飞龙在天×天下无狗实时斩匪 · 赏银与抽分税守恒！";
                time_of_day = 0.33;
                let p = c_pos(8, [-1_448.0, 2.80, -1_577.5]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [p[0] - 12.5 + 4.0 * s, 9.4, p[2] + 16.0 - 1.5 * s],
                    look_target: [p[0], 4.6, p[2] - 1.5],
                    fov_deg: 48.0,
                });
            }
            9 => {
                caption = "M74 九 · [金秋] 成都锦官霜叶蜀山与风拂翠竹 · 巴蜀茶马驼队入市";
                time_of_day = 0.32;
                let p = c_pos(6, [-3_200.0, 3.20, 1_664.5]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-3_216.0 + 7.0 * s, 11.2, 1_676.0 - 2.0 * s],
                    look_target: [p[0] * 0.35 + (-3_200.0) * 0.65, 5.8, 1_644.0],
                    fov_deg: 47.0,
                });
            }
            10 => {
                caption = "M74 十 · [金秋] 河西敦煌鸣沙风纹雅丹与月牙泉摇曳芦苇驼队";
                time_of_day = 0.32;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-4_790.0 - 4.0 * s, 11.2, -2_068.0 - 1.5 * s],
                    look_target: [-4_792.0, 8.2, -2_096.0],
                    fov_deg: 48.0,
                });
            }
            11 => {
                caption = "M74 十一 · [朔冬] 东岳泰山覆雪崇岭与迎客苍松 · 零条纹峻崖南天门";
                time_of_day = 0.32;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [3_390.0 + 6.0 * s, 25.0 - 0.5 * s, -1_474.0 - 2.0 * s],
                    look_target: [3_400.0, 22.8, -1_508.0],
                    fov_deg: 47.0,
                });
            }
            12 => {
                caption = "M74 十二 · [朔冬] 泰山玉皇顶封禅古坛 · 寒松霜草与苍茫雪岭天际";
                time_of_day = 0.34;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [3_418.0 - 6.0 * s, 28.0, -1_505.0 - 2.0 * s],
                    look_target: [3_400.0, 22.8, -1_530.0],
                    fov_deg: 48.0,
                });
            }
            13 => {
                caption = "M74 十三 · [朔冬] 燕云居庸雄关雪岭苍松 · 边关军饷官车护行长城";
                time_of_day = 0.34;
                let p = c_pos(7, [-650.0, 9.80, -3_892.0]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-636.0 - 3.0 * s, 15.2, p[2] + 13.0 - 2.5 * s],
                    look_target: [-650.0, 12.6, -3_908.0],
                    fov_deg: 48.0,
                });
            }
            14 => {
                caption =
                    "M74 十四 · [F9 春归重载] 扬州运河生态重载 · 四季风摇×无条纹山河×押镖实战";
                time_of_day = 0.34;
                controller_badge = Some(
                    "[F9] Safe-Frame HUD · Wind-Sway Botaniq · Zero-Banding Shanshui · Live Ambush · M74",
                );
                let p = c_pos(0, [2_097.2, 1.15, 672.0]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_091.5 + 2.0 * s, 9.8, 686.0 - 2.0 * s],
                    look_target: [2_100.0, 3.6, (p[2] - 8.0).min(658.0)],
                    fov_deg: 47.0,
                });
            }
            _ => {
                caption = "M74 终章 · 山川无界镖路长歌 · 大宋廿一州府四季生息";
                time_of_day = 0.36;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_091.5 + 4.0 * s, 14.0, 686.0],
                    look_target: [2_100.0, 4.2, 650.0],
                    fov_deg: 47.0,
                });
            }
        }

        let mid_frame = b0 + ((b1 - b0) * 6) / 10;
        let keyframe_name = if f == mid_frame && !self.m35_key_emitted[beat] {
            self.m35_key_emitted[beat] = true;
            Some(format!("m74_{beat:02}.png"))
        } else {
            None
        };

        ShowcaseStep {
            intent,
            caption,
            target_zoom: 1.0,
            target_orbit_rad: 0.0,
            time_of_day,
            day_number,
            camera_focus_override: None,
            teleport_mm,
            teleport_floor: None,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage,
            world_map_view: None,
            keyframe_name,
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target,
            cg_plate: None,
            controller_badge,
            archviz_pose,
        }
    }

    /// M75 Showcase (`万里无垠 · 灵步生风`):
    /// Adapts `survival-lab v39` (`6.14 km` seamless Ring-3 horizon, zero-pop-in macro priming, non-stalling
    /// hybrid easing `0.25*u + 0.75*smoothstep(u)`) AND `v38` + `SOTA_CHARGEN_V2` Supple 3-Rocker Leg Biomechanics
    /// across all 6 Northern Song HM08 rigs (`Idle_Relaxed`, `Walk_Natural`, `Climb_Stairs`, `0.00%` foot slip).
    #[allow(clippy::too_many_lines)]
    fn eval_seamless_horizon_biomech_m75_showcase(
        &mut self,
        frame: u32,
        w: &SimWorld,
    ) -> ShowcaseStep {
        let f = frame.min(899);
        let mut intent = PlayerIntent::default();
        self.locale_override = Some(jianghu_core::UiLocale::Bilingual);

        let beat: usize = match f {
            0..=37 => 0,
            38..=93 => 1,
            94..=151 => 2,
            152..=209 => 3,
            210..=267 => 4,
            268..=325 => 5,
            326..=383 => 6,
            384..=441 => 7,
            442..=499 => 8,
            500..=557 => 9,
            558..=615 => 10,
            616..=673 => 11,
            674..=731 => 12,
            732..=789 => 13,
            790..=855 => 14,
            _ => 15,
        };
        let beat_bounds: [(u32, u32); 16] = [
            (0, 38),
            (38, 94),
            (94, 152),
            (152, 210),
            (210, 268),
            (268, 326),
            (326, 384),
            (384, 442),
            (442, 500),
            (500, 558),
            (558, 616),
            (616, 674),
            (674, 732),
            (732, 790),
            (790, 856),
            (856, 900),
        ];
        let (b0, b1) = beat_bounds[beat];
        let u = ((f.saturating_sub(b0)) as f32 / (b1 - b0).saturating_sub(1).max(1) as f32)
            .clamp(0.0, 1.0);
        // Survival-Lab v39 Non-Stalling Hybrid Easing (`du/dt >= 0.25` at endpoints -> 0.0% frozen frame pairs!)
        let s = 0.25 * u + 0.75 * (u * u * (3.0 - 2.0 * u));

        let mut cinema = CinemaScopeState {
            active: beat != 14,
            hud_clean: beat != 14,
            dof_focal_override: None,
            title_card: None,
        };
        if beat == 0 {
            cinema.title_card = Some((
                "万 里 无 垠 · 灵 步 生 风",
                "M75 V39 6.14KM SEAMLESS HORIZON · V38+CHARGEN_V2 3-ROCKER BIOMECHANICS",
            ));
        } else if beat == 15 {
            cinema.title_card = Some((
                "山 海 阔 步 · 六 骏 焕 新",
                "6.14KM RING-3 HORIZON · 0.00% FOOT SLIP · 6-CLIP HM08 · A1-A6 CRITIC · M75",
            ));
        }
        self.cinema_override = Some(cinema);

        let mut teleport_mm: Option<(i32, i32)> = None;

        // Tour Core Hub (close-up 3-Rocker stride!) + ALL 8 macro-regions (`<= 3/3` LRU + instant 6.14km priming!)
        if f == 0 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::QingheTown as u8);
            intent.set_weather = Some(0);
        } else if f == 38 {
            // Beat 1: Wide-open sunlit Qixia South Garden Boulevard (`z = 42.5`, strictly 2.0 m south
            // of `pond.max_z = 40.5`) — unobstructed full-body 3-Rocker walk with lotus pond & gazebo behind!
            teleport_mm = Some((12_800, 42_500));
        } else if f == 94 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::YangzhouCanal as u8);
            intent.set_weather = Some(0);
        } else if f == 152 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::LinanWestLake as u8);
            intent.set_weather = Some(0);
        } else if f == 210 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::GuangzhouFanfang as u8);
            intent.set_weather = Some(0);
        } else if f == 268 {
            intent.set_weather = Some(5); // GoldenAfterglow
        } else if f == 326 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::LuoyangLongmen as u8);
            intent.set_weather = Some(0);
        } else if f == 384 {
            teleport_mm = Some((-1_454_000, -1_575_500));
            intent.set_weather = Some(0);
        } else if f == 442 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::ChengduBrocade as u8);
            intent.set_weather = Some(0);
        } else if f == 500 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::DunhuangMogao as u8);
            intent.set_weather = Some(0);
        } else if f == 558 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::TaishanAscent as u8);
            intent.set_weather = Some(0);
        } else if f == 616 {
            // Beat 11: Hero strides straight up Mount Tai Eighteen Bends showing v38 3-Rocker / stair posture!
            teleport_mm = Some((3_400_000, -1_484_000));
        } else if f == 674 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::YanyunPass as u8);
            intent.set_weather = Some(0);
        } else if f == 732 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::LinanWestLake as u8); // RELOAD R14!
            intent.set_weather = Some(0);
        } else if f == 790 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::YangzhouCanal as u8); // RELOAD R18!
            intent.set_weather = Some(0);
        }

        // Live hero walking inputs during Beats 1, 7 & 11 so 3-Rocker stride-locked gait is visibly in motion!
        if beat == 1 {
            intent.move_x = 580;
            intent.move_z = 0;
        } else if beat == 7 {
            intent.move_x = 520;
            intent.move_z = -140;
        } else if beat == 11 {
            intent.move_x = 0;
            intent.move_z = -560;
        }

        let caption;
        let time_of_day;
        let day_number = match beat {
            0..=3 => 3u16,    // Spring (`春霁`)
            4..=5 => 10u16,   // Summer (`盛夏`)
            6..=10 => 18u16,  // Autumn (`金秋`)
            11..=12 => 25u16, // Winter (`朔冬`)
            _ => 31u16,       // Spring Return (`春归`)
        };
        let archviz_pose: Option<ArchVizPose>;
        let mut controller_badge: Option<&'static str> = None;

        let hx = w.player.x_mm as f32 * 0.001;
        let hy = w.player.elevation_mm as f32 * 0.001;
        let hz = w.player.z_mm as f32 * 0.001;
        let c_pos = |cid: usize, fallback: [f32; 3]| -> [f32; 3] {
            w.empire_transit.convoys.get(cid).map_or(fallback, |c| {
                [
                    c.local_x_mm as f32 * 0.001,
                    c.lane_y_mm as f32 * 0.001,
                    c.local_z_mm as f32 * 0.001,
                ]
            })
        };

        match beat {
            0 => {
                caption = "M75 序幕 · 万里无垠 6.14km 无缝视界 × 三摇杆灵步生风";
                time_of_day = 0.34;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [7.5 + 3.5 * s, 7.6, 46.5 - 2.0 * s],
                    look_target: [20.5, 2.0, 32.5],
                    fov_deg: 46.0,
                });
            }
            1 => {
                caption = "M75 一 · [三摇杆步态近镜] 行者栖霞荷池南堤阔步 · 踝背屈/跖趾滚转/零滑步";
                time_of_day = 0.33;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [hx - 2.6 + 0.8 * s, hy + 2.35, hz + 4.4 - 0.5 * s],
                    look_target: [hx + 2.4, hy + 1.25, hz - 5.5],
                    fov_deg: 46.0,
                });
            }
            2 => {
                caption =
                    "M75 二 · [6.14km 无缝视界] 扬州二十四桥远黛延绵 · 零边界断层与多身高宋民";
                time_of_day = 0.32;
                let p = c_pos(0, [2_097.2, 1.15, 672.0]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_091.5 + 2.5 * s, 10.2, 686.0 - 2.5 * s],
                    look_target: [2_100.0, 3.8, (p[2] - 8.0).min(658.0)],
                    fov_deg: 47.0,
                });
            }
            3 => {
                caption = "M75 三 · [6.14km 天际线] 临安西湖苏堤长卷 · 远山重叠零框界与步速锁止";
                time_of_day = 0.34;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_830.0 + 9.0 * s, 10.6, 2_220.0 - 2.0 * s],
                    look_target: [1_850.0, 5.2, 2_186.0],
                    fov_deg: 48.0,
                });
            }
            4 => {
                caption = "M75 四 · [盛夏岭南] 广州番坊古榕群山 6.14km 延展 · 异身高市民自然穿行";
                time_of_day = 0.33;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_590.0 + 8.0 * s, 12.2 - 0.4 * s, 4_616.0 - 2.0 * s],
                    look_target: [1_600.0, 5.8, 4_584.0],
                    fov_deg: 48.0,
                });
            }
            5 => {
                caption = "M75 五 · [南海夏霞] 广州珠江海埠大食蕃舶 · 远海山峦 3.4km 瑞利散射";
                time_of_day = 0.37;
                let p = c_pos(10, [1_600.0, 0.72, 4_627.5]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [p[0] - 12.0 + 6.0 * s, 11.2 - 0.3 * s, 4_644.0 - 2.0 * s],
                    look_target: [1_600.0, 4.2, 4_610.0],
                    fov_deg: 47.0,
                });
            }
            6 => {
                caption = "M75 六 · [金秋洛阳] 龙门奉先寺大佛与秋枫群峰 · 6.14km 零接缝天际";
                time_of_day = 0.32;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-1_462.0 + 10.0 * s, 13.8 - 0.5 * s, -1_575.0 - 2.0 * s],
                    look_target: [-1_450.0, 8.8, -1_614.0],
                    fov_deg: 48.0,
                });
            }
            7 => {
                caption =
                    "M75 七 · [洛阳御苑行步] 行者牡丹园三摇杆自然步态 · 骨盆胸廓反向扭转 r=-1.0";
                time_of_day = 0.33;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [hx - 5.2 + 1.5 * s, hy + 2.8, hz + 7.2 - 0.8 * s],
                    look_target: [hx + 1.2, hy + 1.3, hz - 1.2],
                    fov_deg: 45.0,
                });
            }
            8 => {
                caption = "M75 八 · [金秋蜀山] 成都锦官交子务与层林尽染群峦 · 6.14km 蜀道远景";
                time_of_day = 0.32;
                let p = c_pos(6, [-3_200.0, 3.20, 1_664.5]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-3_216.0 + 7.0 * s, 11.2, 1_676.0 - 2.0 * s],
                    look_target: [p[0] * 0.35 + (-3_200.0) * 0.65, 5.8, 1_644.0],
                    fov_deg: 47.0,
                });
            }
            9 => {
                caption = "M75 九 · [河西大漠] 敦煌莫高窟鸣沙风纹沙海 · 6.14km 丝路无垠地平线";
                time_of_day = 0.32;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-4_790.0 - 4.0 * s, 11.2, -2_068.0 - 1.5 * s],
                    look_target: [-4_792.0, 8.2, -2_096.0],
                    fov_deg: 48.0,
                });
            }
            10 => {
                caption = "M75 十 · [朔冬泰岳] 东岳泰山十八盘南天门 · 6.14km 覆雪崇岭迎客苍松";
                time_of_day = 0.32;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [3_390.0 + 6.0 * s, 25.0 - 0.5 * s, -1_474.0 - 2.0 * s],
                    look_target: [3_400.0, 22.8, -1_508.0],
                    fov_deg: 47.0,
                });
            }
            11 => {
                caption = "M75 十一 · [高抬膝登阶] 行者泰山石阶步履 · v38 专属登阶剪辑与防滑锁速";
                time_of_day = 0.33;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [hx + 5.8 - 1.2 * s, hy + 3.6, hz + 8.6 - 1.5 * s],
                    look_target: [hx, hy + 1.5, hz - 3.5],
                    fov_deg: 45.0,
                });
            }
            12 => {
                caption = "M75 十二 · [燕云雪关] 居庸雄关长城雪岭 6.14km 天际 · 军饷官车护行";
                time_of_day = 0.34;
                let p = c_pos(7, [-650.0, 9.80, -3_892.0]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-636.0 - 3.0 * s, 15.2, p[2] + 13.0 - 2.5 * s],
                    look_target: [-650.0, 12.6, -3_908.0],
                    fov_deg: 48.0,
                });
            }
            13 => {
                caption = "M75 十三 · [春归西湖重载] 临安西湖动态重载 · 6.14km 视界帧零秒开零穿帮";
                time_of_day = 0.34;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_836.0 + 8.0 * s, 12.0, 2_214.0 - 2.0 * s],
                    look_target: [1_850.0, 4.8, 2_186.0],
                    fov_deg: 48.0,
                });
            }
            14 => {
                caption = "M75 十四 · [F9 全境重载] 扬州运河 6.14km 无缝视界 × 三摇杆灵步生风";
                time_of_day = 0.34;
                controller_badge = Some(
                    "[F9] Safe-Frame HUD · v39 6.14km Horizon · v38 3-Rocker 6-Clip HM08 · M75",
                );
                let p = c_pos(0, [2_097.2, 1.15, 672.0]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_091.5 + 2.5 * s, 9.8, 686.0 - 2.0 * s],
                    look_target: [2_100.0, 3.6, (p[2] - 8.0).min(658.0)],
                    fov_deg: 47.0,
                });
            }
            _ => {
                caption = "M75 终章 · 山海阔步六骏焕新 · 6.14km 万里江山与三摇杆仿生步态";
                time_of_day = 0.36;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_091.5 + 4.0 * s, 14.0, 686.0],
                    look_target: [2_100.0, 4.2, 650.0],
                    fov_deg: 47.0,
                });
            }
        }

        let mid_frame = b0 + ((b1 - b0) * 6) / 10;
        let keyframe_name = if f == mid_frame && !self.m35_key_emitted[beat] {
            self.m35_key_emitted[beat] = true;
            Some(format!("m75_{beat:02}.png"))
        } else {
            None
        };

        ShowcaseStep {
            intent,
            caption,
            target_zoom: 1.0,
            target_orbit_rad: 0.0,
            time_of_day,
            day_number,
            camera_focus_override: None,
            teleport_mm,
            teleport_floor: None,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage: false,
            world_map_view: None,
            keyframe_name,
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target: false,
            cg_plate: None,
            controller_badge,
            archviz_pose,
        }
    }

    /// M76 Showcase (`游龙戏水 · 落英飞雪`):
    /// Showcases our Blender 5.3.0 sculpted Celestial Jade-Gold Dragon (`飞龙在天` orbiting VFX
    /// overhaul), Four-Season atmospheric flora particles (Spring peach blossoms, Summer fireflies,
    /// Autumn maple leaves, Winter snowflakes), soaring Song Red-Crowned White Cranes, and
    /// schooling Kohaku Pond Koi Carp across Qinghe & all 8 dynamically streamed macro-regions!
    #[allow(clippy::too_many_lines)]
    fn eval_celestial_wildlife_m76_showcase(&mut self, frame: u32, w: &SimWorld) -> ShowcaseStep {
        let f = frame.min(899);
        let mut intent = PlayerIntent::default();
        self.locale_override = Some(jianghu_core::UiLocale::Bilingual);

        let beat: usize = match f {
            0..=37 => 0,
            38..=93 => 1,
            94..=151 => 2,
            152..=209 => 3,
            210..=267 => 4,
            268..=325 => 5,
            326..=383 => 6,
            384..=441 => 7,
            442..=499 => 8,
            500..=557 => 9,
            558..=615 => 10,
            616..=673 => 11,
            674..=731 => 12,
            732..=789 => 13,
            790..=855 => 14,
            _ => 15,
        };
        let beat_bounds: [(u32, u32); 16] = [
            (0, 38),
            (38, 94),
            (94, 152),
            (152, 210),
            (210, 268),
            (268, 326),
            (326, 384),
            (384, 442),
            (442, 500),
            (500, 558),
            (558, 616),
            (616, 674),
            (674, 732),
            (732, 790),
            (790, 856),
            (856, 900),
        ];
        let (b0, b1) = beat_bounds[beat];
        let u = ((f.saturating_sub(b0)) as f32 / (b1 - b0).saturating_sub(1).max(1) as f32)
            .clamp(0.0, 1.0);
        // Survival-Lab v39 Non-Stalling Hybrid Easing (`du/dt >= 0.25` at endpoints!)
        let s = 0.25 * u + 0.75 * (u * u * (3.0 - 2.0 * u));

        let mut cinema = CinemaScopeState {
            active: beat != 14,
            hud_clean: beat != 14,
            dof_focal_override: None,
            title_card: None,
        };
        if beat == 0 {
            cinema.title_card = Some((
                "游 龙 戏 水 · 落 英 飞 雪",
                "M76 SCULPTED CELESTIAL DRAGON VFX · 4-SEASON ATMOSPHERE · SONG CRANES & KOI",
            ));
        } else if beat == 15 {
            cinema.title_card = Some((
                "青 龙 环 宇 · 万 物 生 灵",
                "BLENDER 5.3 JADE-GOLD DRAGON · SPRING/SUMMER/AUTUMN/WINTER PARTICLES · M76",
            ));
        }
        self.cinema_override = Some(cinema);

        let mut teleport_mm: Option<(i32, i32)> = None;
        let mut ensure_full_rage = false;
        let mut lock_on_target = false;

        if f == 0 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::QingheTown as u8);
            intent.set_weather = Some(0);
        } else if f == 38 {
            // Beat 1 (Spring): Qixia Lotus Pond south promenade with Hero walking past koi & blossoms!
            teleport_mm = Some((12_800, 42_500));
        } else if f == 94 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::YangzhouCanal as u8);
            intent.set_weather = Some(0);
        } else if f == 152 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::LinanWestLake as u8);
            intent.set_weather = Some(0);
        } else if f == 210 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::GuangzhouFanfang as u8);
            intent.set_weather = Some(0);
        } else if f == 268 {
            intent.set_weather = Some(5); // GoldenAfterglow highlighting Summer emerald fireflies!
        } else if f == 326 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::LuoyangLongmen as u8);
            intent.set_weather = Some(0);
        } else if f == 384 {
            // Beat 7 (Autumn Climax): Hero in open Luoyang Peony Garden unleashing twin sculpted
            // Celestial Jade-Gold Dragons (`飞龙在天`) amidst spinning crimson maple leaves!
            teleport_mm = Some((-1_454_000, -1_575_500));
            intent.set_weather = Some(0);
        } else if f == 392 {
            ensure_full_rage = true;
            intent.cast_menpai_skill = Some(jianghu_core::MenpaiSkillId::FeilongZaitian as u8);
            lock_on_target = true;
        } else if f == 442 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::ChengduBrocade as u8);
            intent.set_weather = Some(0);
        } else if f == 500 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::DunhuangMogao as u8);
            intent.set_weather = Some(0);
        } else if f == 558 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::TaishanAscent as u8);
            intent.set_weather = Some(0);
        } else if f == 616 {
            teleport_mm = Some((3_400_000, -1_484_000));
        } else if f == 674 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::YanyunPass as u8);
            intent.set_weather = Some(0);
        } else if f == 732 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::LinanWestLake as u8);
            intent.set_weather = Some(0);
        } else if f == 790 {
            intent.travel_region = Some(jianghu_world::WorldRegionId::YangzhouCanal as u8);
            intent.set_weather = Some(0);
        }

        if beat == 1 {
            intent.move_x = 580;
            intent.move_z = 0;
        } else if beat == 7 {
            intent.move_x = 320;
            intent.move_z = -120;
        } else if beat == 11 {
            intent.move_x = 0;
            intent.move_z = -560;
        }

        let caption;
        let time_of_day;
        let day_number = match beat {
            0..=3 => 3u16,    // Spring (`春霁` -> drifting pink peach petals)
            4..=5 => 10u16,   // Summer (`盛夏` -> glowing emerald fireflies)
            6..=9 => 18u16,   // Autumn (`金秋` -> spinning crimson maple leaves)
            10..=12 => 25u16, // Winter (`朔冬` -> crisp mountain snowflakes)
            _ => 31u16,       // Spring Return (`春归` -> petals return on reload!)
        };
        let archviz_pose: Option<ArchVizPose>;
        let mut controller_badge: Option<&'static str> = None;

        let hx = w.player.x_mm as f32 * 0.001;
        let hy = w.player.elevation_mm as f32 * 0.001;
        let hz = w.player.z_mm as f32 * 0.001;
        let c_pos = |cid: usize, fallback: [f32; 3]| -> [f32; 3] {
            w.empire_transit.convoys.get(cid).map_or(fallback, |c| {
                [
                    c.local_x_mm as f32 * 0.001,
                    c.lane_y_mm as f32 * 0.001,
                    c.local_z_mm as f32 * 0.001,
                ]
            })
        };

        match beat {
            0 => {
                caption = "M76 序幕 · 游龙戏水落英飞雪 · 雕琢青龙、四季灵氛与丹顶鹤锦鲤";
                time_of_day = 0.34;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [7.5 + 3.5 * s, 7.6, 46.5 - 2.0 * s],
                    look_target: [20.5, 2.0, 32.5],
                    fov_deg: 46.0,
                });
            }
            1 => {
                caption = "M76 一 · [春霁落英 · 锦鲤戏莲] 栖霞荷池红白锦鲤巡游、桃花纷落与鹤影";
                time_of_day = 0.33;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [hx - 2.6 + 0.8 * s, hy + 2.35, hz + 4.4 - 0.5 * s],
                    look_target: [hx + 2.4, hy + 1.25, hz - 5.5],
                    fov_deg: 46.0,
                });
            }
            2 => {
                caption = "M76 二 · [春霁扬州] 二十四桥落英纷飞、碧波锦鲤与丹顶鹤盘旋运河";
                time_of_day = 0.32;
                let p = c_pos(0, [2_097.2, 1.15, 672.0]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_091.5 + 2.5 * s, 10.2, 686.0 - 2.5 * s],
                    look_target: [2_100.0, 3.8, (p[2] - 8.0).min(658.0)],
                    fov_deg: 47.0,
                });
            }
            3 => {
                caption = "M76 三 · [江南鹤影] 临安西湖苏堤丹顶鹤齐飞、落英拂水与画舫莲池";
                time_of_day = 0.34;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_830.0 + 9.0 * s, 10.6, 2_220.0 - 2.0 * s],
                    look_target: [1_850.0, 5.6, 2_186.0],
                    fov_deg: 48.0,
                });
            }
            4 => {
                caption = "M76 四 · [盛夏流萤] 广州番坊古榕群山与碧金萤火点翠";
                time_of_day = 0.33;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_590.0 + 8.0 * s, 12.2 - 0.4 * s, 4_616.0 - 2.0 * s],
                    look_target: [1_600.0, 5.8, 4_584.0],
                    fov_deg: 48.0,
                });
            }
            5 => {
                caption = "M76 五 · [南海夏霞流萤] 珠江海埠大食蕃舶、盘旋海鹤与暖暮萤火";
                time_of_day = 0.37;
                let p = c_pos(10, [1_600.0, 0.72, 4_627.5]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [p[0] - 12.0 + 6.0 * s, 11.2 - 0.3 * s, 4_644.0 - 2.0 * s],
                    look_target: [1_600.0, 4.2, 4_610.0],
                    fov_deg: 47.0,
                });
            }
            6 => {
                caption = "M76 六 · [金秋红叶] 洛阳龙门大佛秋枫漫舞与伊水群峰";
                time_of_day = 0.32;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-1_462.0 + 10.0 * s, 13.8 - 0.5 * s, -1_575.0 - 2.0 * s],
                    look_target: [-1_450.0, 8.8, -1_614.0],
                    fov_deg: 48.0,
                });
            }
            7 => {
                caption = "M76 七 · [飞龙在天 · 雕琢青龙] 双尊翡翠鎏金真龙环绕护体 × 洛阳金秋红叶";
                time_of_day = 0.33;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [hx - 5.4 + 1.8 * s, hy + 3.0, hz + 7.6 - 0.8 * s],
                    look_target: [hx + 0.8, hy + 1.5, hz - 0.8],
                    fov_deg: 46.0,
                });
            }
            8 => {
                caption = "M76 八 · [金秋蜀江] 成都锦官交子务红叶飘舞、濯锦江锦鲤与白鹤";
                time_of_day = 0.32;
                let p = c_pos(6, [-3_200.0, 3.20, 1_664.5]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-3_216.0 + 7.0 * s, 11.2, 1_676.0 - 2.0 * s],
                    look_target: [p[0] * 0.35 + (-3_200.0) * 0.65, 5.8, 1_644.0],
                    fov_deg: 47.0,
                });
            }
            9 => {
                caption = "M76 九 · [大漠秋风] 敦煌莫高窟鸣沙雅丹与 6.14km 丝路无垠视界";
                time_of_day = 0.32;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-4_790.0 - 4.0 * s, 11.2, -2_068.0 - 1.5 * s],
                    look_target: [-4_792.0, 8.2, -2_096.0],
                    fov_deg: 48.0,
                });
            }
            10 => {
                caption = "M76 十 · [朔冬瑞雪] 东岳泰山十八盘南天门雪花纷扬与云海仙鹤";
                time_of_day = 0.32;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [3_390.0 + 6.0 * s, 25.0 - 0.5 * s, -1_474.0 - 2.0 * s],
                    look_target: [3_400.0, 22.8, -1_508.0],
                    fov_deg: 47.0,
                });
            }
            11 => {
                caption = "M76 十一 · [踏雪登阶] 行者瑞雪中阔步南天门石阶 · 零陷脚三摇杆步态";
                time_of_day = 0.33;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [hx + 5.8 - 1.2 * s, hy + 3.6, hz + 8.6 - 1.5 * s],
                    look_target: [hx, hy + 1.5, hz - 3.5],
                    fov_deg: 45.0,
                });
            }
            12 => {
                caption = "M76 十二 · [燕云飞雪] 居庸雄关长城雪花飘落、孤鹤巡边与官车护行";
                time_of_day = 0.34;
                let p = c_pos(7, [-650.0, 9.80, -3_892.0]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [-636.0 - 3.0 * s, 15.2, p[2] + 13.0 - 2.5 * s],
                    look_target: [-650.0, 12.6, -3_908.0],
                    fov_deg: 48.0,
                });
            }
            13 => {
                caption = "M76 十三 · [春归西湖重载] 临安西湖动态重载 · 白鹤锦鲤与落英无缝复现";
                time_of_day = 0.34;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_836.0 + 8.0 * s, 12.0, 2_214.0 - 2.0 * s],
                    look_target: [1_850.0, 4.8, 2_186.0],
                    fov_deg: 48.0,
                });
            }
            14 => {
                caption = "M76 十四 · [F9 全境生息] 扬州运河春樱落英 × 丹顶鹤锦鲤 × 雕琢青龙特效";
                time_of_day = 0.34;
                controller_badge = Some(
                    "[F9] Safe-Frame HUD · Sculpted Jade Dragon VFX · 4-Season Petals/Snow · Song Cranes & Koi · M76",
                );
                let p = c_pos(0, [2_097.2, 1.15, 672.0]);
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_091.5 + 2.5 * s, 9.8, 686.0 - 2.0 * s],
                    look_target: [2_100.0, 3.6, (p[2] - 8.0).min(658.0)],
                    fov_deg: 47.0,
                });
            }
            _ => {
                caption = "M76 终章 · 青龙环宇万物生灵 · 大宋四季气象与山海生息";
                time_of_day = 0.36;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_091.5 + 4.0 * s, 14.0, 686.0],
                    look_target: [2_100.0, 4.2, 650.0],
                    fov_deg: 47.0,
                });
            }
        }

        let mid_frame = b0 + ((b1 - b0) * 6) / 10;
        let keyframe_name = if f == mid_frame && !self.m35_key_emitted[beat] {
            self.m35_key_emitted[beat] = true;
            Some(format!("m76_{beat:02}.png"))
        } else {
            None
        };

        ShowcaseStep {
            intent,
            caption,
            target_zoom: 1.0,
            target_orbit_rad: 0.0,
            time_of_day,
            day_number,
            camera_focus_override: None,
            teleport_mm,
            teleport_floor: None,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage,
            world_map_view: None,
            keyframe_name,
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target,
            cg_plate: None,
            controller_badge,
            archviz_pose,
        }
    }

    /// M77 Showcase (`真龙破土 · 碧水红莲`):
    /// Showcases all 3 newly sculpted Blender 5.3.0 PBR hero upgrades:
    ///   - Beat 1: Sculpted 24-petal multi-whorl Song Floating Lotus Blooms replacing legacy pink cones in Qixia Lotus Pond!
    ///   - Beat 6: `丐帮 · 天下无狗` 3 sculpted Earth-Breaching Emerald-Gold Spirit Dragons roaring before Longmen Buddha!
    ///   - Beat 7: `丐帮 · 飞龙在天` twin sculpted orbiting Celestial Jade-Gold Dragons!
    ///   - Beat 10: `武当星宿 · 北斗神兽天象阵` towering Astral Sapphire-Gold Qilin Guardian + Seven Big Dipper Stars over Mount Tai `南天门`!
    #[allow(clippy::too_many_lines)]
    fn eval_wuxia_ultimates_lotus_m77_showcase(
        &mut self,
        frame: u32,
        w: &SimWorld,
    ) -> ShowcaseStep {
        let f = frame.min(899);
        let mut step = self.eval_celestial_wildlife_m76_showcase(f, w);
        let beat: usize = match f {
            0..=37 => 0,
            38..=93 => 1,
            94..=151 => 2,
            152..=209 => 3,
            210..=267 => 4,
            268..=325 => 5,
            326..=383 => 6,
            384..=441 => 7,
            442..=499 => 8,
            500..=557 => 9,
            558..=615 => 10,
            616..=673 => 11,
            674..=731 => 12,
            732..=789 => 13,
            790..=855 => 14,
            _ => 15,
        };
        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m76_", "m77_");
        }
        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "真 龙 破 土 · 碧 水 红 莲",
                    "M77 SCULPTED TIANXIA DRAGONS · BEIDOU ASTRAL GUARDIAN · MULTI-PETAL SONG LOTUS",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "北 斗 凌 霄 · 莲 动 清 河",
                    "ALL 3 WUXIA ULTIMATES SCULPTED IN BLENDER 5.3 · 38/38 AR7 SCALE PARITY · M77",
                ));
            }
        }
        // Clean staggered Menpai skill timing across Beats 6, 7 & 10 with zero cooldown collision!
        // Override M76's `f == 392` cast so Beat 6 fires `TianxiaWugou` cleanly first.
        if f == 392 {
            step.intent.cast_menpai_skill = None;
            step.ensure_full_rage = false;
            step.lock_on_target = false;
        }
        if f == 330 {
            // Beat 6: Position Hero center-stage before Longmen Vairocana Buddha plaza
            step.teleport_mm = Some((-1_450_000, -1_588_000));
        } else if f == 338 {
            // Beat 6 (`mid_frame = 360`): unleash `丐帮 · 天下无狗` (3 sculpted Earth-Breaching Dragons!)
            step.ensure_full_rage = true;
            step.intent.cast_menpai_skill = Some(jianghu_core::MenpaiSkillId::TianxiaWugou as u8);
            step.lock_on_target = true;
        } else if f == 410 {
            // Beat 7 (`mid_frame = 418`, 72 frames = 144 ticks after `f=338` > 140t cd!): unleash `飞龙在天`!
            step.ensure_full_rage = true;
            step.intent.cast_menpai_skill = Some(jianghu_core::MenpaiSkillId::FeilongZaitian as u8);
            step.lock_on_target = true;
        } else if f == 562 {
            // Beat 10: Position Hero before Mount Tai `南天门` gate plaza
            step.teleport_mm = Some((3_400_000, -1_490_000));
        } else if f == 572 {
            // Beat 10 (`mid_frame = 592`, 20f = 0.67s into 2.35s ascent!): unleash `北斗神兽天象阵`!
            step.ensure_full_rage = true;
            step.intent.cast_menpai_skill =
                Some(jianghu_core::MenpaiSkillId::StarChartMythic as u8);
            step.lock_on_target = true;
        }

        match beat {
            1 => {
                step.caption =
                    "M77 一 · [碧水红莲 · 多瓣雕琢] 栖霞荷池24瓣并蒂红莲、缺口荷叶与游弋锦鲤";
            }
            6 => {
                step.caption = "M77 六 · [丐帮 · 天下无狗] 三尊雕琢翠金苍龙破土咆哮 × 洛阳龙门大佛";
            }
            7 => {
                step.caption = "M77 七 · [丐帮 · 飞龙在天] 双尊翡翠鎏金真龙环绕护体 × 洛阳金秋红叶";
            }
            10 => {
                step.caption =
                    "M77 十 · [武当星宿 · 北斗神兽天象阵] 苍穹星麟瑞兽与北斗七星冠凌跃泰山南天门";
            }
            14 => {
                step.caption =
                    "M77 十四 · [F9 全境实机] 雕琢三大门派绝学 × 多瓣红莲 × 6.14km 无缝山河";
                step.controller_badge = Some(
                    "[F9] Safe-Frame HUD · Tianxia Dragons · Beidou Star Guardian · 24-Petal Lotus · M77",
                );
            }
            _ => {}
        }
        step
    }

    /// M78 Showcase (`惊鹤起汀 · 万籁和鸣`):
    /// Showcases interactive reactive Song wildlife (Hero lakeside sprint & Qinggong hop startling
    /// Qixia Kohaku Koi into shimmering expanding surface ripple rings + flaring Red-Crowned Cranes
    /// with resonant `鹤唳九皋` calls) coupled to our procedural Four-Season & Multi-Biome Spatial
    /// Soundscape (Spring brook/birdsong, Summer cicadas, Autumn maple gusts, Winter alpine gale)!
    fn eval_reactive_wildlife_soundscape_m78_showcase(
        &mut self,
        frame: u32,
        w: &SimWorld,
    ) -> ShowcaseStep {
        let f = frame.min(899);
        let mut step = self.eval_wuxia_ultimates_lotus_m77_showcase(f, w);
        let beat: usize = match f {
            0..=37 => 0,
            38..=93 => 1,
            94..=151 => 2,
            152..=209 => 3,
            210..=267 => 4,
            268..=325 => 5,
            326..=383 => 6,
            384..=441 => 7,
            442..=499 => 8,
            500..=557 => 9,
            558..=615 => 10,
            616..=673 => 11,
            674..=731 => 12,
            732..=789 => 13,
            790..=855 => 14,
            _ => 15,
        };
        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m77_", "m78_");
        }
        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "惊 鹤 起 汀 · 万 籁 和 鸣",
                    "M78 REACTIVE KOI RIPPLES & CRANE FLARE · 4-SEASON MULTI-BIOME SOUNDSCAPE",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "鹤 唳 九 皋 · 锦 鲤 跃 波",
                    "INTERACTIVE WILDLIFE REACTIVITY · -14 LUFS PROCEDURAL SONG AMBIENCE · M78",
                ));
            }
        }
        // Beat 1 (`f = 38..93`): Hero strides briskly along sunlit Qixia South Promenade (`move_x = 620`)
        // and performs an early light Qinggong hop (`f = 46`) -> lands cleanly in the sunlit clearing
        // before `mid_frame = 71` while startled Kohaku Koi dart with shimmering concentric surface
        // ripple rings (`KoiSplash`) and circling cranes flare high overhead (`CraneCall`)!
        if beat == 1 {
            step.intent.move_x = 620;
            step.intent.move_z = 0;
            if f == 46 {
                step.intent.jump_pressed = true;
            }
            step.caption =
                "M78 一 · [惊鹤跃鲤 · 水面涟漪] 轻功掠岸惊起栖霞锦鲤散射涟漪与丹顶鹤警鸣";
        } else if beat == 4 {
            step.caption = "M78 四 · [盛夏蝉鸣 · 岭南番坊] 盛夏流萤与双频空间夏蝉鸣柳声景实录";
        } else if beat == 6 {
            step.caption = "M78 六 · [天下无狗 · 惊鹤起崖] 三尊苍龙破土声震龙门惊起绝壁丹顶鹤群";
        } else if beat == 10 {
            step.caption =
                "M78 十 · [北斗凌霄 · 朔冬松涛] 泰山南天门北斗神兽、瑞雪与高山朔风空间混音";
        } else if beat == 14 {
            step.caption = "M78 十四 · [F9 全境声景] 惊鹤跃鲤交互生态 × 四季万籁和鸣 -14 LUFS 终验";
            step.controller_badge = Some(
                "[F9] Safe-Frame HUD · Reactive Koi Ripples & Crane Calls · 4-Season Soundscape · M78",
            );
        }
        step
    }

    /// M79 Showcase (`金刚梵钟 · 冰魄剑阵`):
    /// Showcases all 3 newly sculpted Blender 5.3.0 PBR Wave-2 Wuxia Ultimates replacing the
    /// remaining legacy cylinder/cone VFX primitives (`AR7 41/41`):
    ///   - Beat 6 (`f=342` -> `mid=360`): `少林寺 · 达摩金钟掌` sculpted 5,108-tri cast-bronze temple bell (`m79_golden_buddha_bell.glb`)!
    ///   - Beat 7 (`f=410` -> `mid=418`): `峨眉派 · 冰魄广寒莲` sculpted 24-petal crystalline glacial frost lotus (`m79_frost_crystal_lotus.glb`)!
    ///   - Beat 10 (`f=574` -> `mid=592`): `万剑归宗` 18+1 sculpted Song Longquan Jade-Gold Flying Jian (`m79_jade_flying_sword.glb`)!
    fn eval_wuxia_wave2_m79_showcase(&mut self, frame: u32, w: &SimWorld) -> ShowcaseStep {
        let f = frame.min(899);
        let mut step = self.eval_reactive_wildlife_soundscape_m78_showcase(f, w);
        let beat: usize = match f {
            0..=37 => 0,
            38..=93 => 1,
            94..=151 => 2,
            152..=209 => 3,
            210..=267 => 4,
            268..=325 => 5,
            326..=383 => 6,
            384..=441 => 7,
            442..=499 => 8,
            500..=557 => 9,
            558..=615 => 10,
            616..=673 => 11,
            674..=731 => 12,
            732..=789 => 13,
            790..=855 => 14,
            _ => 15,
        };
        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m78_", "m79_");
        }
        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "金 刚 梵 钟 · 冰 魄 剑 阵",
                    "M79 SCULPTED SHAOLIN BUDDHA BELL · EMEI FROST LOTUS · LONGQUAN FLYING SWORDS",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "万 剑 归 宗 · 禅 武 合 一",
                    "WAVE-2 WUXIA ULTIMATES SCULPTED IN BLENDER 5.3 · 41/41 AR7 SCALE PARITY · M79",
                ));
            }
        }
        // Clear inherited M77/M78 skill triggers on Beats 6, 7 & 10 and fire our 3 M79 Wave-2 sculpted ultimates!
        if f == 338 || f == 410 || f == 572 {
            step.intent.cast_menpai_skill = None;
            step.ensure_full_rage = false;
            step.lock_on_target = false;
        }
        if f == 338 {
            // Beat 6 (`mid_frame = 360`): `少林寺 · 达摩金钟掌` (132t cd + 5t hitstop -> clears at f=407!)
            step.ensure_full_rage = true;
            step.intent.cast_menpai_skill = Some(jianghu_core::MenpaiSkillId::GoldenPalmBell as u8);
            step.lock_on_target = true;
        } else if f == 412 {
            // Beat 7 (`mid_frame = 418`, cooldown guaranteed 0!): `峨眉派 · 冰魄广寒莲` 24-petal glacial lotus!
            step.ensure_full_rage = true;
            step.intent.cast_menpai_skill =
                Some(jianghu_core::MenpaiSkillId::FrostLotusBloom as u8);
            step.lock_on_target = true;
        } else if f == 570 {
            // Ensure Page 0 (`万剑归宗` SwordRainUlt) is selected before unleashing Ultimate on Beat 10!
            step.intent.select_page_and_slot = Some((0, 0));
            step.ensure_full_rage = true;
        } else if f == 576 {
            // Beat 10 (`mid_frame = 592`): `绝学 · 万剑归宗` (18+1 sculpted Song Longquan Jade Flying Jian!)
            step.ensure_full_rage = true;
            step.intent.trigger_ultimate = true;
            step.lock_on_target = true;
        }
        // Frame Beat 6 slightly wider so the entire 4.66 m burnished bronze Shaolin temple bell + Longmen Buddha read crisply!
        if beat == 6 {
            let hx = (w.player.x_mm as f32) * 0.001;
            let hy = (w.player.elevation_mm as f32) * 0.001;
            let hz = (w.player.z_mm as f32) * 0.001;
            let s = ((f.saturating_sub(326)) as f32 / 57.0).clamp(0.0, 1.0);
            step.archviz_pose = Some(ArchVizPose {
                eye_pos: [hx - 7.8 + 3.2 * s, hy + 5.2, hz + 12.2 - 1.6 * s],
                look_target: [hx, hy + 2.4, hz - 1.5],
                fov_deg: 46.0,
            });
            step.caption =
                "M79 六 · [少林 · 达摩金钟掌] 雕琢鎏金大宋梵钟降世 × 三重金纹音浪震彻龙门石窟";
        } else if beat == 7 {
            let hx = (w.player.x_mm as f32) * 0.001;
            let hy = (w.player.elevation_mm as f32) * 0.001;
            let hz = (w.player.z_mm as f32) * 0.001;
            let s = ((f.saturating_sub(384)) as f32 / 57.0).clamp(0.0, 1.0);
            step.archviz_pose = Some(ArchVizPose {
                eye_pos: [hx - 6.8 + 2.6 * s, hy + 4.4, hz + 10.6 - 1.4 * s],
                look_target: [hx, hy + 1.8, hz - 1.2],
                fov_deg: 46.0,
            });
            step.caption = "M79 七 · [峨眉 · 冰魄广寒莲] 24瓣六棱冰晶寒莲破地盛放 × 洛阳金秋红叶";
        } else if beat == 10 {
            let hx = (w.player.x_mm as f32) * 0.001;
            let hy = (w.player.elevation_mm as f32) * 0.001;
            let hz = (w.player.z_mm as f32) * 0.001;
            let s = ((f.saturating_sub(558)) as f32 / 57.0).clamp(0.0, 1.0);
            step.archviz_pose = Some(ArchVizPose {
                eye_pos: [hx - 6.6 + 2.8 * s, hy + 5.2, hz + 10.2 - 1.4 * s],
                look_target: [hx, hy + 2.8, hz - 1.2],
                fov_deg: 47.0,
            });
            step.caption = "M79 十 · [绝学 · 万剑归宗] 十八柄龙泉青霜飞剑与御天巨剑倒悬泰山南天门";
        } else if beat == 14 {
            step.caption =
                "M79 十四 · [F9 全境实机] 金刚梵钟 × 冰魄寒莲 × 万剑归宗全雕琢特效 · 41/41尺度终验";
            step.controller_badge = Some(
                "[F9] Safe-Frame HUD · Sculpted Buddha Bell · Frost Lotus · Jade Flying Swords · M79",
            );
        }
        step
    }

    /// M80 Showcase (`江湖绝巅 · 宗师死斗`):
    /// Live 1080p multi-tier Wuxia Boss Legends Gauntlet across all 6 Jin Yong / Gu Long / Fengyun
    /// bosses (`T1 飞刀浪子·沈探花` -> `T5+ APEX 天下会主·雄镇山河`) with live Sekiro Deflect /
    /// Mikiri / Perilous `危` Seals / Wukong Shadow-Clone & See-Through / Xiongba `三分归元气`
    /// Tri-Element Singularity Sphere + all sculpted MFF/TLBB Menpai Ultimates!
    #[allow(clippy::too_many_lines)]
    fn eval_boss_legends_m80_showcase(&mut self, frame: u32, w: &SimWorld) -> ShowcaseStep {
        let f = frame.min(899);
        let mut step = self.eval_wuxia_wave2_m79_showcase(f, w);
        let beat: usize = match f {
            0..=37 => 0,
            38..=93 => 1,
            94..=151 => 2,
            152..=209 => 3,
            210..=267 => 4,
            268..=325 => 5,
            326..=383 => 6,
            384..=441 => 7,
            442..=499 => 8,
            500..=557 => 9,
            558..=615 => 10,
            616..=673 => 11,
            674..=731 => 12,
            732..=789 => 13,
            790..=855 => 14,
            _ => 15,
        };
        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m79_", "m80_");
        }
        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "江 湖 绝 巅 · 宗 师 死 斗",
                    "M80 SIX-TIER WUXIA BOSS LEGENDS · SEKIRO & WUKONG ACT · 12-DISCIPLINE CRITIC",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "三 分 归 元 · 破 防 绝 杀",
                    "6 TIERED BOSSES (T1-T5+ APEX) · DEFLECT/MIKIRI/SEE-THROUGH · 44/44 AR7 · M80",
                ));
            }
        }

        // Helper for crisp heroic 3/4 two-shot camera anchored deterministically to the target boss's
        // sunlit arena so frame-0 region transitions NEVER place the camera into perimeter terrain!
        let two_shot = |w: &SimWorld,
                        boss_id: jianghu_sim::WuxiaLegendBossId,
                        s: f32,
                        side_x: f32,
                        back_z: f32,
                        height: f32|
         -> ArchVizPose {
            let (cx_mm, cz_mm, cy_mm) = boss_id.arena_center_mm();
            let (hx, hy, hz, bx, by, bz) = match w.wuxia_gauntlet.active_boss() {
                Some(b) if b.kind == boss_id => (
                    (w.player.x_mm as f32) * 0.001,
                    (w.player.elevation_mm as f32) * 0.001,
                    (w.player.z_mm as f32) * 0.001,
                    (b.x_mm as f32) * 0.001,
                    (b.elevation_mm as f32) * 0.001,
                    (b.z_mm as f32) * 0.001,
                ),
                _ => {
                    let cx = (cx_mm as f32) * 0.001;
                    let cy = (cy_mm as f32) * 0.001;
                    let cz = (cz_mm as f32) * 0.001;
                    (cx, cy, cz + 2.8, cx, cy, cz - 2.6)
                }
            };
            let mx = hx * 0.45 + bx * 0.55;
            let my = hy.max(by);
            let mz = hz * 0.45 + bz * 0.55;
            ArchVizPose {
                eye_pos: [
                    mx + side_x * (1.0 - 0.16 * s),
                    my + height,
                    mz + back_z - 0.8 * s,
                ],
                look_target: [mx, my + 1.55, mz - 0.5],
                fov_deg: 46.0,
            }
        };

        // Live Sekiro/Wukong ACT reaction during active Legend Boss duels:
        // auto-reads active Perilous cues & boss windups for genuine Deflect/Mikiri/See-Through!
        if let Some(b) = w.wuxia_gauntlet.active_boss()
            && b.active_windup_ticks > 0
            && b.active_windup_ticks <= 8
        {
            match b.active_perilous {
                jianghu_sim::PerilousKind::Thrust | jianghu_sim::PerilousKind::Grab => {
                    step.intent.dash_pressed = true;
                }
                _ => {
                    step.intent.guard_held = true;
                }
            }
        }

        // Beat 1 (`f=38..93`, mid=71): T1 `飞刀浪子 · 沈探花` (Gu Long) on sunlit Qinghe South Promenade!
        if beat == 1 {
            step.teleport_mm = None;
            step.intent.move_x = 0;
            step.intent.move_z = 0;
            step.intent.jump_pressed = false;
            if f == 38 {
                step.intent.start_legend_duel = Some(0);
            } else if f == 64 {
                step.intent.trigger_held = true;
            }
            let s = ((f.saturating_sub(38)) as f32 / 55.0).clamp(0.0, 1.0);
            step.archviz_pose = Some(two_shot(
                w,
                jianghu_sim::WuxiaLegendBossId::ShenTanhua,
                s,
                -5.6,
                7.6,
                4.2,
            ));
            step.caption =
                "M80 一 · [T1 飞刀浪子 · 沈探花] 古龙飞刀绝技对决 × 只狼看破突刺 (Mikiri)";
        }
        // Beat 3 (`f=152..209`, mid=186): T4 `绣花红魅 · 慕容青莲` (Jin Yong, 3-Phase) at West Lake!
        else if beat == 3 {
            step.teleport_mm = None;
            if f == 152 {
                step.intent.start_legend_duel = Some(3);
            } else if f == 176 {
                step.ensure_full_rage = true;
                step.intent.cast_menpai_skill =
                    Some(jianghu_core::MenpaiSkillId::ShaoshangPulse as u8);
            }
            let s = ((f.saturating_sub(152)) as f32 / 57.0).clamp(0.0, 1.0);
            step.archviz_pose = Some(two_shot(
                w,
                jianghu_sim::WuxiaLegendBossId::MurongQinglian,
                s,
                -5.8,
                7.4,
                4.6,
            ));
            step.caption =
                "M80 三 · [T4 绣花红魅 · 慕容青莲] 金庸葵花魅影三阶死斗 × 少商剑脉破招对攻";
        }
        // Beat 5 (`f=268..325`, mid=302): T3 `降龙豪侠 · 萧北峰` (Jin Yong) in Guangzhou Harbor Plaza vs `天下无狗`!
        else if beat == 5 {
            step.teleport_mm = None;
            if f == 268 {
                step.intent.start_legend_duel = Some(2);
            } else if f == 284 {
                step.ensure_full_rage = true;
                step.intent.cast_menpai_skill =
                    Some(jianghu_core::MenpaiSkillId::TianxiaWugou as u8);
            }
            let s = ((f.saturating_sub(268)) as f32 / 57.0).clamp(0.0, 1.0);
            step.archviz_pose = Some(two_shot(
                w,
                jianghu_sim::WuxiaLegendBossId::XiaoBeifeng,
                s,
                6.2,
                8.4,
                4.8,
            ));
            step.caption =
                "M80 五 · [T3 降龙豪侠 · 萧北峰] 擒龙功聚形散气闪避 × 丐帮天下无狗真龙对撼";
        }
        // Beat 6 (`f=326..383`, mid=360): T2 `踏雪剑神 · 柳孤云` (Gu Long) at Longmen vs `达摩金钟掌`!
        else if beat == 6 {
            step.teleport_mm = None;
            if f == 326 {
                step.intent.start_legend_duel = Some(1);
            }
            let s = ((f.saturating_sub(326)) as f32 / 57.0).clamp(0.0, 1.0);
            step.archviz_pose = Some(two_shot(
                w,
                jianghu_sim::WuxiaLegendBossId::LiuGuyun,
                s,
                -7.2,
                10.8,
                4.8,
            ));
            step.caption =
                "M80 六 · [T2 踏雪剑神 · 柳孤云] 吹雪居合连弹打铁 × 少林达摩金钟掌硬撼剑神";
        }
        // Beat 7 (`f=384..441`, mid=418): T2 `柳孤云` Phase-2 Awakening vs Sculpted `冰魄广寒莲`!
        else if beat == 7 {
            step.intent.move_x = 0;
            step.intent.move_z = 0;
            let s = ((f.saturating_sub(384)) as f32 / 57.0).clamp(0.0, 1.0);
            step.archviz_pose = Some(two_shot(
                w,
                jianghu_sim::WuxiaLegendBossId::LiuGuyun,
                s,
                6.4,
                9.6,
                4.5,
            ));
            step.caption =
                "M80 七 · [踏雪剑神二阶 · 冰魄广寒莲] 24瓣冰晶寒莲冻结吹雪剑域 × 悟空识破反击";
        }
        // Beat 8 (`f=442..499`, mid=476): T5 `天霜风神 · 聂步双绝` (Fengyun, 3-Phase) in Chengdu Brocade Court!
        else if beat == 8 {
            step.teleport_mm = None;
            if f == 442 {
                step.intent.start_legend_duel = Some(4);
            } else if f == 468 {
                step.ensure_full_rage = true;
                step.intent.cast_menpai_skill =
                    Some(jianghu_core::MenpaiSkillId::FeilongZaitian as u8);
            }
            let s = ((f.saturating_sub(442)) as f32 / 57.0).clamp(0.0, 1.0);
            step.archviz_pose = Some(two_shot(
                w,
                jianghu_sim::WuxiaLegendBossId::NieBuTwinTempest,
                s,
                -6.0,
                7.8,
                4.4,
            ));
            step.caption =
                "M80 八 · [T5 天霜风神 · 聂步双绝] 排云掌风神腿摩诃无量 × 双龙护体高空破招";
        }
        // Beat 10 (`f=558..615`, mid=592): T5+ APEX `天下会主 · 雄镇山河` (Fengyun Xiongba!) atop Mount Tai!
        else if beat == 10 {
            step.teleport_mm = None;
            if f == 558 {
                step.intent.start_legend_duel = Some(5);
            }
            let s = ((f.saturating_sub(558)) as f32 / 57.0).clamp(0.0, 1.0);
            step.archviz_pose = Some(two_shot(
                w,
                jianghu_sim::WuxiaLegendBossId::XiongZhenShanhe,
                s,
                -6.4,
                9.8,
                4.8,
            ));
            step.caption =
                "M80 十 · [T5+ APEX 天下会主 · 雄镇山河] 泰山绝顶对决雄霸 × 万剑归宗撼三分归元气";
        }
        // Beat 11 (`f=616..673`, mid=650): APEX Xiongba Climax — Close Duel Choreography & Posture Break!
        else if beat == 11 {
            step.teleport_mm = None;
            step.intent.move_x = 0;
            step.intent.move_z = 0;
            if f == 632 {
                step.intent.trigger_held = true;
            } else if f == 642 {
                step.ensure_full_rage = true;
                step.intent.cast_menpai_skill =
                    Some(jianghu_core::MenpaiSkillId::StarChartMythic as u8);
            }
            let s = ((f.saturating_sub(616)) as f32 / 57.0).clamp(0.0, 1.0);
            step.archviz_pose = Some(two_shot(
                w,
                jianghu_sim::WuxiaLegendBossId::XiongZhenShanhe,
                s,
                6.2,
                8.8,
                4.5,
            ));
            step.caption =
                "M80 十一 · [雄霸绝巅死斗] 北斗神兽星阵破三分归元 × 气势三豆识破与破防绝杀";
        } else if beat == 14 {
            step.caption = "M80 十四 · [F9 全境评审] 六阶金庸古龙风云首领 × 只狼悟空动作机制 × 十二维度专家评审";
            step.controller_badge = Some(
                "[F9] Safe-Frame HUD · 6 Tiered Bosses (T1-T5+ APEX) · Sekiro/Wukong ACT · 12 Critics · M80",
            );
        }
        step
    }

    /// M81 Showcase (`秘境破阵 · 铁甲伏兵`):
    /// Showcases all 4 Tiered Enemy Squad Archetypes (`铁盾重甲卫`, `六扇长枪阵`, `葵花暗影死士`,
    /// `天霜玄冰护法`) flanking open-world Boss Lairs marked by sculpted Martial War Banners
    /// (`m81_lair_war_banner.glb`) and framed by 24 destructible Dragon Stone Pillars
    /// (`m81_song_dragon_pillar.glb`) & Iron War Braziers (`m81_iron_war_brazier.glb`) shattering
    /// live under Wuxia Ultimates & Boss slams (`AR7 47/47`)!
    fn eval_squads_lairs_m81_showcase(&mut self, frame: u32, w: &SimWorld) -> ShowcaseStep {
        let f = frame.min(899);
        let mut step = self.eval_boss_legends_m80_showcase(f, w);
        let beat: usize = match f {
            0..=37 => 0,
            38..=93 => 1,
            94..=151 => 2,
            152..=209 => 3,
            210..=267 => 4,
            268..=325 => 5,
            326..=383 => 6,
            384..=441 => 7,
            442..=499 => 8,
            500..=557 => 9,
            558..=615 => 10,
            616..=673 => 11,
            674..=731 => 12,
            732..=789 => 13,
            790..=855 => 14,
            _ => 15,
        };
        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m80_", "m81_");
        }
        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "秘 境 破 阵 · 铁 甲 伏 兵",
                    "M81 TIERED ENEMY SQUADS · OPEN-WORLD BOSS LAIRS · DESTRUCTIBLE COVER",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "石 柱 崩 摧 · 战 旗 凌 风",
                    "4 SQUAD ARCHETYPES · 6 SEAMLESS BOSS LAIRS · 24 DESTRUCTIBLE PROPS · 47/47 AR7 · M81",
                ));
            }
        }
        match beat {
            1 => {
                step.caption = "M81 一 · [铁盾重甲卫 × 六扇长枪阵] 无缝踏入清河秘境据点 · 雕龙石柱、战鼎与战旗环列";
            }
            3 => {
                step.caption =
                    "M81 三 · [葵花暗影死士 · 绕背瞬步] 西湖据点死士夹击 × 慕容青莲秘境连环破招";
            }
            5 => {
                step.caption =
                    "M81 五 · [天下无狗 · 崩柱碎鼎] 广州番坊秘境三龙咆哮震碎雕龙石柱与玄铁战鼎";
            }
            8 => {
                step.caption =
                    "M81 八 · [天霜玄冰护法 · 锦官阵战] 成都秘境铁盾死士与护法三兵种协同夹攻";
            }
            10 => {
                step.caption = "M81 十 · [泰山雄霸秘境 · 绝巅群战] 万剑归宗破长枪死士护法阵 × 雄镇山河据点死斗";
            }
            14 => {
                step.caption = "M81 十四 · [F9 全境评审] 四类精锐小队 × 无缝首领据点 × 可摧毁掩体 · 47/47 尺度终验";
                step.controller_badge = Some(
                    "[F9] Safe-Frame HUD · 4 Squad Archetypes · 6 Open-World Boss Lairs · Destructible Cover · M81",
                );
            }
            _ => {}
        }
        step
    }

    /// M82 Showcase (`西湖放河灯 · 茶百戏盛会`, `AR7 50/50` Milestone):
    /// Showcases Living Northern Song Festival Spectacles across Qinghe, Yangzhou Canal & Linan
    /// West Lake — 28 drifting carved lotus river lanterns (`m82_song_river_lotus_lantern.glb`),
    /// 4 cruising crimson-gold festival lantern boats (`m82_festival_lantern_boat.glb`), and 3
    /// lively `茶百戏 · 斗茶盛会` Tea-Contest Pavilions (`m82_diancha_tea_contest_stall.glb`) with
    /// cheering HM08 tea connoisseurs, paired with ceremonial *tanggu* drum & pentatonic *dizi*
    /// flute ambience AND full M80/M81 boss-lair action spectacles!
    fn eval_song_festivals_m82_showcase(&mut self, frame: u32, w: &SimWorld) -> ShowcaseStep {
        let f = frame.min(899);
        let mut step = self.eval_squads_lairs_m81_showcase(f, w);
        let beat: usize = match f {
            0..=37 => 0,
            38..=93 => 1,
            94..=151 => 2,
            152..=209 => 3,
            210..=267 => 4,
            268..=325 => 5,
            326..=383 => 6,
            384..=441 => 7,
            442..=499 => 8,
            500..=557 => 9,
            558..=615 => 10,
            616..=673 => 11,
            674..=731 => 12,
            732..=789 => 13,
            790..=855 => 14,
            _ => 15,
        };
        let (b0, b1): (u32, u32) = match beat {
            0 => (0, 37),
            1 => (38, 93),
            2 => (94, 151),
            3 => (152, 209),
            4 => (210, 267),
            5 => (268, 325),
            6 => (326, 383),
            7 => (384, 441),
            8 => (442, 499),
            9 => (500, 557),
            10 => (558, 615),
            11 => (616, 673),
            12 => (674, 731),
            13 => (732, 789),
            14 => (790, 855),
            _ => (856, 899),
        };
        let s =
            ((f.saturating_sub(b0)) as f32 / (b1.saturating_sub(b0).max(1)) as f32).clamp(0.0, 1.0);

        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m81_", "m82_");
        }
        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "西 湖 放 河 灯 · 茶 百 戏 盛 会",
                    "M82 LIVING SONG FESTIVAL PARADE · LANTERN BOATS · CHABAIXI TEA CONTEST · 50/50 AR7",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "万 盏 河 灯 · 百 戏 斗 茶",
                    "28 RIVER LANTERNS · 4 LANTERN BOATS · 3 CHABAIXI PAVILIONS · 50/50 AR7 · M82",
                ));
            }
        }

        // Ignite Mid-Autumn / Yuanxiao lantern festival mood cleanly across festival beats!
        if f == 0 {
            step.intent.set_festival = Some(3); // YuanxiaoLanterns — full 48 sky-lanterns + glowing water parade!
        }

        match beat {
            0 => {
                step.time_of_day = 0.50;
                step.caption =
                    "M82 序幕 · [清河放河灯] 栖霞荷池碧波莲灯浮水、孔明千灯升空与宋城晚霞";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [8.5 + 3.0 * s, 7.2, 45.8 - 1.8 * s],
                    look_target: [20.0, 1.8, 33.8],
                    fov_deg: 46.0,
                });
            }
            1 => {
                // Qinghe Qixia Garden East-South Courtyard `茶百戏 · 斗茶盛会` (>16 m from Shen Tanhua lair — zero aggro/sparks!)
                step.intent.start_legend_duel = None;
                step.intent.cast_menpai_skill = None;
                step.intent.trigger_held = false;
                step.ensure_full_rage = false;
                step.lock_on_target = false;
                step.intent.move_x = 0;
                step.intent.move_z = 0;
                if f == 38 {
                    step.teleport_mm = Some((26_200, 44_200));
                } else {
                    step.teleport_mm = None;
                }
                step.time_of_day = 0.36;
                step.caption =
                    "M82 一 · [清河茶百戏 · 斗茶盛会] 建盏茶筅击拂汤花、宋代茗客喝彩与栖霞河灯映辉";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [23.8 + 1.8 * s, 2.55, 45.2 - 0.5 * s],
                    look_target: [28.4, 1.45, 42.4],
                    fov_deg: 46.0,
                });
            }
            2 => {
                // Yangzhou Grand Canal `扬州夜游 · 画舫灯船` East-Lane Parade + Twenty-Four Moon Bridge!
                step.time_of_day = 0.51;
                step.caption = "M82 二 · [扬州运河灯船巡游] 二十四桥暖暮金霞、双画舫灯船东道巡江与八盏莲花河灯";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_094.5 + 2.2 * s, 6.2, 686.5 - 2.0 * s],
                    look_target: [2_103.0, 2.1, 668.0],
                    fov_deg: 46.0,
                });
            }
            3 => {
                // Linan West Lake `西湖放河灯 · 雷峰夕照灯船` Unobstructed East-Causeway Panorama!
                step.intent.start_legend_duel = None;
                step.intent.cast_menpai_skill = None;
                step.intent.trigger_held = false;
                step.ensure_full_rage = false;
                if f == 152 {
                    step.teleport_mm = Some((1_852_000, 2_211_500));
                } else {
                    step.teleport_mm = None;
                }
                step.time_of_day = 0.52; // Peak Song golden sunset (`雷峰夕照`) + glowing sky & river lanterns!
                step.caption =
                    "M82 三 · [西湖放河灯 · 雷峰夕照] 十二莲灯漂浮碧波、双画舫灯船巡湖映雷峰塔";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_866.2 - 4.0 * s, 5.4, 2_212.5 - 0.6 * s],
                    look_target: [1_851.5, 3.6, 2_193.5],
                    fov_deg: 47.0,
                });
            }
            4 => {
                // Linan West Lake Su Causeway East Tea Terrace `茶百戏` Close-up!
                // Stay in LinanWestLake for Beat 4, then pre-travel to GuangzhouFanfang at `f == 266` before Beat 5!
                if f == 210 {
                    step.intent.travel_region = None;
                    step.teleport_mm = Some((1_854_400, 2_212_400));
                } else if f == 266 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::GuangzhouFanfang as u8);
                }
                step.time_of_day = 0.36;
                step.caption = "M82 四 · [苏堤茶百戏 · 斗茶雅集] 西湖东茶台茶百戏摊位、宋代士女品茗喝彩与远湖灯船";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_851.8 + 1.6 * s, 3.85, 2_217.6 - 0.6 * s],
                    look_target: [1_856.2, 2.95, 2_212.0],
                    fov_deg: 45.0,
                });
            }
            5 => {
                // Elevate & pull back slightly on Guangzhou `天下无狗` so soaring dragons arch ABOVE crisp Hero/Boss silhouettes!
                if f == 284 {
                    step.intent.cast_menpai_skill = None;
                } else if f == 276 {
                    step.ensure_full_rage = true;
                    step.intent.cast_menpai_skill =
                        Some(jianghu_core::MenpaiSkillId::TianxiaWugou as u8);
                }
                let (cx, cz, elev) = jianghu_sim::WuxiaLegendBossId::XiaoBeifeng.arena_center_mm();
                let bx = cx as f32 * 0.001;
                let bz = cz as f32 * 0.001;
                let by = elev as f32 * 0.001;
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [bx + 7.8 - 1.4 * s, by + 5.8, bz + 10.8 - 1.0 * s],
                    look_target: [bx, by + 1.8, bz - 0.8],
                    fov_deg: 46.0,
                });
            }
            13 => {
                // West Lake Dynamic Reload (`<= 3/3` LRU streaming) — clear lakeside edge (`z = 2209.6`, zero banner clip!)
                step.time_of_day = 0.52;
                step.caption = "M82 十三 · [西湖灯节动态重载] 跨省归返临安 · 十二河灯、画舫灯船与斗茶台无缝复现";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_866.8 - 4.2 * s, 5.6, 2_209.6 - 0.5 * s],
                    look_target: [1_851.5, 3.2, 2_195.0],
                    fov_deg: 47.0,
                });
            }
            14 => {
                // Yangzhou Canal `[F9]` Safe-Frame HUD Festival Finale — Open Quay Walkway (ZERO willow tree occlusion!)
                step.time_of_day = 0.51;
                step.caption =
                    "M82 十四 · [F9 全境评审] 西湖扬州河灯灯船 × 三地茶百戏斗茶 × 50/50 尺度里程碑";
                step.controller_badge = Some(
                    "[F9] Safe-Frame HUD · 28 River Lanterns · 4 Lantern Boats · 3 Chabaixi Stalls · AR7 50/50 · M82",
                );
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_090.2 + 1.4 * s, 4.35, 677.6 - 1.4 * s],
                    look_target: [2_096.8, 2.3, 665.0],
                    fov_deg: 46.0,
                });
            }
            15 => {
                step.time_of_day = 0.52;
                step.caption =
                    "M82 终章 · 万盏河灯映二十四桥 · 大宋四时节庆、画舫灯船与茶百戏生生不息";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_090.5 + 3.2 * s, 8.8, 686.5 - 1.5 * s],
                    look_target: [2_100.0, 2.8, 663.0],
                    fov_deg: 47.0,
                });
            }
            _ => {}
        }
        step
    }

    /// M83 Showcase (`镇岳天堡 · 飞檐破关`, `AR7 53/53`):
    /// Showcases the Stormveil-Grade Multi-Storey Song Frontier Citadel Raid at `燕云雄关 · 居庸烽燧`:
    ///   - Beat 1: Multi-storey fortress panorama with 6 cantilevered `m83_timber_war_balcony.glb` fighting galleries,
    ///     3 tiered `m83_imperial_set_vault_chest.glb` rarity beacons, West Bastion Secret Tomb Portal, & Iron Pagoda Boss!
    ///   - Beat 2: Destructible Timber War-Balcony breach (`天下无狗` + `citadel_action = Some(2)`)!
    ///   - Beat 3: Rooftop Qinggong Shortcut Leap (`0F -> 1F -> 2F` Great Wall Rampart) + Rare/Epic Set Vault Chest Looting!
    ///   - Beat 4: West Bastion Secret Basement Tomb Portal (`暗道入陵`) & `镇岳铁浮屠 · 幽冥战尊` Boss Clash + Mythic 3/3 Set Vault!
    ///   - Beats 5–13: Cross-empire Song continent & Boss-Lair sweep + West Lake Festival Reload!
    ///   - Beat 14: Yanyun Citadel `[F9]` Safe-Frame HUD Victory Finale!
    fn eval_citadel_raid_m83_showcase(&mut self, frame: u32, w: &SimWorld) -> ShowcaseStep {
        let f = frame.min(899);
        let mut step = self.eval_song_festivals_m82_showcase(f, w);
        let beat: usize = match f {
            0..=37 => 0,
            38..=93 => 1,
            94..=151 => 2,
            152..=209 => 3,
            210..=267 => 4,
            268..=325 => 5,
            326..=383 => 6,
            384..=441 => 7,
            442..=499 => 8,
            500..=557 => 9,
            558..=615 => 10,
            616..=673 => 11,
            674..=731 => 12,
            732..=789 => 13,
            790..=855 => 14,
            _ => 15,
        };
        let (b0, b1): (u32, u32) = match beat {
            0 => (0, 37),
            1 => (38, 93),
            2 => (94, 151),
            3 => (152, 209),
            4 => (210, 267),
            5 => (268, 325),
            6 => (326, 383),
            7 => (384, 441),
            8 => (442, 499),
            9 => (500, 557),
            10 => (558, 615),
            11 => (616, 673),
            12 => (674, 731),
            13 => (732, 789),
            14 => (790, 855),
            _ => (856, 899),
        };
        let s =
            ((f.saturating_sub(b0)) as f32 / (b1.saturating_sub(b0).max(1)) as f32).clamp(0.0, 1.0);

        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m82_", "m83_");
        }
        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "镇 岳 天 堡 · 飞 檐 破 关",
                    "M83 STORMVEIL MULTI-STOREY CITADEL RAID · DESTRUCTIBLE BALCONIES · IRON PAGODA BOSS · 53/53 AR7",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "铁 浮 屠 伏 诛 · 镇 岳 玄 甲 成",
                    "6 DESTRUCTIBLE BALCONIES · 4 QINGGONG SHORTCUTS · 3 SET VAULTS · 53/53 AR7 · M83",
                ));
            }
        }

        let (cx, cy, cz) = (-650.0f32, 9.80f32, -3_900.0f32);
        match beat {
            0 => {
                if f == 0 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::YanyunPass as u8);
                    step.intent.set_weather = Some(0);
                    step.intent.set_festival = None; // Keep sunlit frontier citadel free of daytime sky-lanterns!
                }
                step.time_of_day = 0.35;
                step.caption =
                    "M83 序幕 · [镇岳天堡 · 居庸雄关] 多层飞檐敌楼木栈、轻功城垣捷径与铁浮屠玄陵";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [cx + 2.0 + 4.0 * s, cy + 9.2, cz + 21.0 - 2.0 * s],
                    look_target: [cx, cy + 5.2, cz - 11.5],
                    fov_deg: 47.0,
                });
            }
            1 => {
                // Multi-storey Yanyun Frontier Citadel Overview (all 6 timber war-balconies + chests + tomb portal + boss!)
                step.intent.travel_region = None;
                step.intent.start_legend_duel = None;
                step.intent.cast_menpai_skill = None;
                if f == 38 {
                    step.teleport_mm = Some((-648_000, -3_897_000));
                } else {
                    step.teleport_mm = None;
                }
                step.time_of_day = 0.35;
                step.caption = "M83 一 · [立体攻关全景] 六座一二层敌楼木栈悬挑长城、三色镇岳秘库与西垣玄陵密门";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [cx - 6.5 + 8.0 * s, cy + 7.2, cz + 14.5 - 2.5 * s],
                    look_target: [cx + 4.0, cy + 4.4, cz - 10.5],
                    fov_deg: 47.0,
                });
            }
            2 => {
                // Destructible Timber War-Balcony Breach (`天下无狗` shattering 1F & 2F East Timber Galleries!)
                step.intent.travel_region = None;
                step.intent.start_legend_duel = None;
                if f == 94 {
                    step.teleport_mm = Some((-636_000, -3_906_000));
                } else if f == 108 {
                    step.ensure_full_rage = true;
                    step.intent.cast_menpai_skill =
                        Some(jianghu_core::MenpaiSkillId::TianxiaWugou as u8);
                    step.intent.citadel_action = Some(2);
                } else if f == 120 {
                    step.intent.citadel_action = Some(2);
                } else {
                    step.teleport_mm = None;
                }
                step.time_of_day = 0.36;
                step.caption =
                    "M83 二 · [飞檐破廊 · 摧毁木栈] 天下无狗苍龙咆哮震塌东城一二层敌楼木栈";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [cx + 4.5 + 3.0 * s, cy + 6.4, cz + 5.8 - 1.5 * s],
                    look_target: [cx + 16.5, cy + 3.2, cz - 9.8],
                    fov_deg: 46.0,
                });
            }
            3 => {
                // Rooftop Qinggong Shortcut Leap (`0F -> 1F -> 2F Great Wall Rampart`) + Rare & Epic Set Chest Looting!
                step.intent.travel_region = None;
                step.intent.start_legend_duel = None;
                step.intent.cast_menpai_skill = None;
                if f == 154 {
                    step.intent.citadel_action = Some(1); // Leap 0F -> 1F Gallery
                } else if f == 160 {
                    step.intent.citadel_action = Some(3); // Loot 1F Rare Set Chest
                } else if f == 166 {
                    step.intent.citadel_action = Some(1); // Leap 1F -> 2F Great Wall Rampart
                } else if f == 172 {
                    step.intent.citadel_action = Some(3); // Loot 2F Epic Set Chest (`2/3 Set Synergy +15%`!)
                }
                step.teleport_mm = None;
                step.time_of_day = 0.36;
                step.caption = "M83 三 · [踏云登城 · 镇岳秘库] 屋脊轻功二段跃上长城雉堞 · 连开珍品绝品战箱激活共鸣";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [cx + 2.2 + 3.0 * s, cy + 9.8, cz - 1.2 - 1.4 * s],
                    look_target: [cx + 11.5, cy + 6.8, cz - 12.6],
                    fov_deg: 46.0,
                });
            }
            4 => {
                // West Bastion Secret Basement Tomb Portal (`暗道入陵`) & `镇岳铁浮屠 · 幽冥战尊` Boss Awakening + Mythic Vault!
                if f == 210 {
                    step.intent.travel_region = None;
                    step.intent.citadel_action = Some(4); // Unseal Secret Tomb Portal & Awaken Iron Pagoda Boss!
                } else if f == 218 {
                    step.intent.citadel_action = Some(3); // Loot 3rd Mythic Set Chest (`3/3 Set Synergy +32%`!)
                } else if f == 224 {
                    step.ensure_full_rage = true;
                    step.intent.trigger_ultimate = true;
                    step.intent.citadel_action = Some(5); // Phase 1 -> Phase 2 Boss Strike!
                } else if f == 234 {
                    step.intent.citadel_action = Some(5); // Phase 2 -> Phase 3 Awakening!
                } else if f == 266 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::GuangzhouFanfang as u8);
                }
                step.teleport_mm = None;
                step.time_of_day = 0.37;
                step.caption = "M83 四 · [铁浮屠玄陵 · 幽冥战尊] 启西垣暗门战三阶镇岳铁浮屠 × 三件套共鸣万剑破甲";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [cx + 0.8 - 2.0 * s, cy + 4.8, cz + 8.6 - 1.2 * s],
                    look_target: [cx - 7.4, cy + 2.2, cz - 5.2],
                    fov_deg: 46.0,
                });
            }
            14 => {
                // Yanyun Frontier Citadel `[F9]` Safe-Frame HUD Finale (seamless reload back into YanyunPass!)
                if f == 790 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::YanyunPass as u8);
                    step.intent.set_weather = Some(0);
                }
                step.time_of_day = 0.36;
                step.caption = "M83 十四 · [F9 全境评审] 镇岳多层攻关 × 摧毁敌楼木栈 × 铁浮屠秘陵 × 53/53 尺度终验";
                step.controller_badge = Some(
                    "[F9] Safe-Frame HUD · 6 Destructible Balconies · 4 Qinggong Shortcuts · 3 Set Vaults · AR7 53/53 · M83",
                );
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [cx + 2.5 + 3.0 * s, cy + 7.0, cz + 14.2 - 2.0 * s],
                    look_target: [cx - 2.5, cy + 3.6, cz - 8.5],
                    fov_deg: 46.0,
                });
            }
            15 => {
                step.time_of_day = 0.37;
                step.caption =
                    "M83 终章 · 镇岳天堡飞檐破关 · 多层城垣捷径、镇岳三件套共鸣与铁浮屠地宫首领";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [cx + 6.0 - 2.5 * s, cy + 9.4, cz + 17.5 - 1.5 * s],
                    look_target: [cx, cy + 4.8, cz - 10.5],
                    fov_deg: 47.0,
                });
            }
            _ => {}
        }
        step
    }

    /// M84 Showcase (`画舫登船 · 放灯祈福 · 点茶斗艺`, `AR7 56/56`):
    /// Showcases the full interactive Song Festival Gameplay Loop:
    ///   - Beat 1: West Lake Su Causeway Boarding Pier Arch (`m84_lantern_pier_boarding_arch.glb`) & boarding the cruising painted lantern boat!
    ///   - Beat 2: Cruising aboard the West Lake lantern boat while launching 2 custom gilded Wishing Lotus Lanterns (`m84_imperial_wishing_lantern.glb`)!
    ///   - Beat 3: Playable 3-stage `茶百戏 · 点茶斗艺` Championship around the carved rosewood judging table (`m84_diancha_whisk_table.glb`) & animated Song connoisseurs!
    ///   - Beat 4: Yangzhou East-Quay Lantern-Boat Boarding + Grand Canal Wishing Lantern Release facing Twenty-Four Moon Bridge!
    ///   - Beats 5–13: Full cross-empire Boss-Lair + Stormveil Citadel + West Lake Reload sweep!
    ///   - Beat 14: West Lake Su Causeway `[F9]` Safe-Frame HUD Finale (`AR7 56/56`)!
    fn eval_interactive_festivals_m84_showcase(
        &mut self,
        frame: u32,
        w: &SimWorld,
    ) -> ShowcaseStep {
        let f = frame.min(899);
        let mut step = self.eval_song_festivals_m82_showcase(f, w);
        let (beat, s) = tour_shot(f);

        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m82_", "m84_");
        }
        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "画 舫 登 船 · 放 灯 祈 福 · 点 茶 斗 艺",
                    "M84 INTERACTIVE LANTERN-BOAT BOARDING · PLAYABLE CHABAIXI · WISHING LANTERNS · 56/56 AR7",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "千 灯 寄 愿 · 茶 韵 满 江 湖",
                    "LANTERN-BOAT RIDES · 3-STAGE CHABAIXI · 8 WISHING LANTERNS · 56/56 AR7 · M84",
                ));
            }
        }

        // Only the standalone montage compresses the pier trip. Later tours
        // inherit the edit, but own other regions and interaction commands.
        if self.kind == ShowcaseKind::InteractiveFestivalsM84 && f < 152 {
            step.intent = PlayerIntent {
                interact_pressed: f == 66,
                festival_action: matches!(f, 40 | 55 | 78).then_some(2),
                ..Default::default()
            };
            step.sim_speed_mult = 5;
            step.teleport_mm = None;
            step.teleport_floor = None;
            step.time_of_day = 0.51;
            step.caption = "M84 · 苏堤西渡与放灯祈福 · 行程加速";
            let p = &w.player;
            step.archviz_pose = Some(ArchVizPose {
                eye_pos: [1826.0 + 2.5 * s, 7., 2194. + 4. * beat as f32],
                look_target: [
                    crate::actors::m(p.x_mm),
                    crate::actors::m(p.elevation_mm) + 0.7,
                    crate::actors::m(p.z_mm),
                ],
                fov_deg: 42.,
            });
            return step;
        }
        let (bx_m, by_m, bz_m) = if let Some(b_idx) = w.festivals.boat_ride.boarded_boat_idx {
            let (dx, dy, dz) =
                jianghu_sim::eval_lantern_boat_deck_mm(&w.festivals.lantern_boats[b_idx as usize]);
            (dx as f32 * 0.001, dy as f32 * 0.001, dz as f32 * 0.001)
        } else {
            (
                w.player.x_mm as f32 * 0.001,
                w.player.elevation_mm as f32 * 0.001,
                w.player.z_mm as f32 * 0.001,
            )
        };

        match beat {
            0 => {
                if f == 0 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::LinanWestLake as u8);
                    step.intent.set_weather = Some(0);
                    step.intent.set_festival = Some(2); // MidAutumnMoon warm moon-lantern ambience
                }
                step.time_of_day = 0.51;
                step.caption = "M84 序幕 · [临安西湖 · 画舫渡口] 朱漆登船牌坊、碧波灯船与雷峰夕照";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_865.5 - 3.5 * s, 5.4, 2_210.5 - 0.5 * s],
                    look_target: [1_852.4, 3.2, 2_201.0],
                    fov_deg: 46.0,
                });
            }
            1 => {
                // West Lake Boarding Pier Arch (`画舫登船牌坊`) & Interactive Lantern-Boat Boarding!
                step.intent.travel_region = None;
                step.intent.start_legend_duel = None;
                step.intent.cast_menpai_skill = None;

                step.teleport_mm = None;
                step.time_of_day = 0.51;
                step.caption = "M84 一 · [画舫登船 · 轻舟破波] 步过苏堤登船牌坊亲乘西湖灯船 · 燃放首盏皇家祈福莲灯";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [bx_m + 6.8 - 1.6 * s, 4.9, bz_m + 7.2 - 0.6 * s],
                    look_target: [bx_m, 2.7, bz_m - 1.4],
                    fov_deg: 46.0,
                });
            }
            2 => {
                // Cruising aboard the West Lake Lantern Boat + Releasing 2 more Wishing Lotus Lanterns -> Disembark!
                step.intent.travel_region = None;
                step.intent.start_legend_duel = None;
                if f == 104 {
                    step.intent.festival_action = Some(2); // Release 2nd Wishing Lantern (Trade Prosperity)
                } else if f == 118 {
                    step.intent.festival_action = Some(2); // Release 3rd Wishing Lantern (Culinary Epiphany)
                } else if f == 148 {
                    step.intent.festival_action = Some(1); // Disembark smoothly onto dry Su Causeway!
                }
                step.teleport_mm = None;
                step.time_of_day = 0.52;
                step.caption =
                    "M84 二 · [西湖放灯祈福] 舟行碧波亲放三盏鎏金莲灯 · 诗意灵感加持与雷峰塔影";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_866.2 - 4.0 * s, 5.2, 2_209.6 - 0.5 * s],
                    look_target: [bx_m * 0.5 + 1_853.0 * 0.5, by_m + 1.3, 2_198.5],
                    fov_deg: 46.0,
                });
            }
            3 => {
                // Playable 3-Stage `茶百戏 · 点茶斗艺` Championship around `m84_diancha_whisk_table.glb`!
                step.intent.travel_region = None;
                step.intent.start_legend_duel = None;
                step.intent.cast_menpai_skill = None;
                if f == 154 {
                    step.teleport_mm = Some((1_855_200, 2_214_800));
                } else {
                    step.teleport_mm = None;
                }
                if f == 162 {
                    step.intent.festival_action = Some(3); // Stage 1: 一击拂 · 建盏润膏
                } else if f == 172 {
                    step.intent.festival_action = Some(3); // Stage 2: 二击拂 · 汤花乳雾
                } else if f == 182 {
                    step.intent.festival_action = Some(3); // Stage 3: 三击拂 · 水丹青折桂!
                }
                step.time_of_day = 0.36;
                step.caption = "M84 三 · [可玩茶百戏 · 三击拂夺魁] 红木点茶案铜汤瓶建盏茶筅 · 亲绘水丹青力压茗客";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_852.4 + 1.6 * s, 3.65, 2_218.2 - 0.6 * s],
                    look_target: [1_856.2, 2.65, 2_213.6],
                    fov_deg: 45.0,
                });
            }
            4 => {
                // Yangzhou Canal East-Quay Lantern-Boat Boarding Arch + Grand Canal Wishing Lantern!
                if f == 210 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::YangzhouCanal as u8);
                    step.intent.set_weather = Some(0);
                } else if f == 218 {
                    step.intent.festival_action = Some(1); // Board Yangzhou East-Lane Lantern Boat #2!
                } else if f == 228 {
                    step.intent.festival_action = Some(2); // Launch 4th Wishing Lantern on Grand Canal!
                } else if f == 262 {
                    step.intent.festival_action = Some(1); // Disembark smoothly before Guangzhou!
                } else if f == 266 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::GuangzhouFanfang as u8);
                }
                step.teleport_mm = None;
                step.time_of_day = 0.51;
                step.caption =
                    "M84 四 · [扬州运河登舟放灯] 东岸画舫牌坊登船巡江 · 鎏金莲灯飘向二十四桥";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [2_095.5 + 2.2 * s, 5.8, 686.0 - 2.0 * s],
                    look_target: [2_104.8, 2.3, 670.0],
                    fov_deg: 46.0,
                });
            }
            14 => {
                // West Lake Su Causeway `[F9]` Safe-Frame HUD Finale (clear view of Boarding Arch + Chabaixi + Boats!)
                if f == 790 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::LinanWestLake as u8);
                    step.intent.set_weather = Some(0);
                    step.teleport_mm = Some((1_854_400, 2_212_400));
                } else {
                    step.teleport_mm = None;
                }
                step.time_of_day = 0.51;
                step.caption = "M84 十四 · [F9 全境评审] 西湖画舫登船牌坊 × 可玩茶百戏点茶案 × 皇家祈福莲灯 · 56/56";
                step.controller_badge = Some(
                    "[F9] Safe-Frame HUD · Lantern-Boat Boarding · Playable Chabaixi · 8 Wish Lanterns · AR7 56/56 · M84",
                );
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_863.8 - 3.6 * s, 5.2, 2_210.4 - 0.5 * s],
                    look_target: [1_852.4, 3.0, 2_201.5],
                    fov_deg: 46.0,
                });
            }
            15 => {
                step.time_of_day = 0.52;
                step.caption = "M84 终章 · 画舫夜游千灯寄愿 · 西湖扬州登船放灯与大宋茶百戏雅集";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_865.2 - 3.2 * s, 6.4, 2_211.0 - 0.8 * s],
                    look_target: [1_851.5, 3.2, 2_196.0],
                    fov_deg: 47.0,
                });
            }
            _ => {}
        }
        step
    }

    /// M85 — SOTA `v11/v12` Song Character Biomechanics, 8 Bone-Socketed Song Hand Props,
    /// Backlit Translucent Foliage (`0.42`) & Cross-Vendor `u32` PCG Shader Parity (`AR7 64/64`).
    fn eval_biomech_props_foliage_m85_showcase(
        &mut self,
        frame: u32,
        world: &SimWorld,
    ) -> ShowcaseStep {
        let mut step = self.eval_interactive_festivals_m84_showcase(frame, world);
        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m84_", "m85_");
        }
        let (beat, u) = legacy_shot(frame);
        let (shot, phase) = overlay_shot(self.kind, frame);
        if let Some(ref mut c) = self.cinema_override {
            if shot == 0 {
                c.title_card = Some((
                    "宋 人 仿 生 · 八 器 透 叶 · 跨 卡 一 致",
                    "M85 V11/V12 BIOMECHANICS · 8 SONG HAND PROPS · 0.42 BACKLIT FOLIAGE · 64/64 AR7",
                ));
            } else if shot == 15 {
                c.title_card = Some((
                    "万 民 灵 步 · 器 物 生 辉 · 逆 光 山 河",
                    "V11/V12 ZERO-CLIP GAIT · 1-DOF PENDULUM PROPS · U32 PCG PARITY · 64/64 AR7 · M85",
                ));
            }
        }
        let s = 0.25 * u + 0.75 * (u * u * (3.0 - 2.0 * u));
        let f = frame;

        match beat {
            0 => {
                // Qinghe Dawn Promenade: Hero with Folding Silk Fan (`折扇`) + Backlit Weeping Willows + u32 PCG Canal!
                step.intent.travel_region = None;
                step.intent.set_festival = None;
                step.intent.set_weather = Some(0);
                step.intent.trigger_activity = if f == 6 {
                    Some(jianghu_core::ActivityKind::Greeting as u8)
                } else {
                    None
                };
                if f == 0 {
                    step.teleport_mm = Some((-6_000, 6_500));
                } else {
                    step.teleport_mm = None;
                }
                step.intent.move_x = if (14..46).contains(&f) { 760 } else { 0 };
                step.intent.move_z = if (14..46).contains(&f) { 120 } else { 0 };
                step.time_of_day = 0.28; // Luminous golden Song morning backlighting 0.42 willow/maple leaves!
                step.caption = "M85 一 · [清河晨步 · 宋人仿生与八器] v11 三摇杆零滑步 · 手执折扇、单摆提灯与 0.42 逆光垂柳";
                let px = world.player.x_mm as f32 * 0.001;
                let pz = world.player.z_mm as f32 * 0.001;
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [px - 3.6 + 1.8 * s, 2.75, pz + 4.8 - 0.6 * s],
                    look_target: [px + 0.4, 1.45, pz + 0.2],
                    fov_deg: 44.0,
                });
            }
            1 => {
                // Qixia Scholar Courtyard: Calligraphy Scroll/Brush + Song Pipa Lute + Backlit Bamboo/Maple Canopy!
                // Unobstructed open-plaza orbit completely clear of courtyard stone columns!
                step.intent.travel_region = None;
                step.intent.set_weather = Some(0);
                step.intent.trigger_activity = if f == 62 {
                    Some(jianghu_core::ActivityKind::Entertainment as u8)
                } else {
                    None
                };
                if f == 56 {
                    step.teleport_mm = Some((19_200, 34_200));
                } else {
                    step.teleport_mm = None;
                }
                step.time_of_day = 0.34;
                step.caption = "M85 二 · [栖霞书院 · 琵琶画卷与逆光修竹] 曲项琵琶与狼毫画卷骨绑手执 · 0.42 透光竹叶枫林";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [17.4 + 1.8 * s, 3.05, 36.4 - 0.8 * s],
                    look_target: [20.2, 1.55, 33.4],
                    fov_deg: 45.0,
                });
            }
            2 => {
                // Qinghe Rainy Mist Avenue beside Hongqiao Bridge: 16-Rib Oiled Paper Umbrella over u32 PCG Rain Puddles!
                // Open stone quay north of canal (zero red market-canopy obstruction!).
                step.intent.travel_region = None;
                step.intent.set_weather = Some(2); // Rainy mist activating Oiled Paper Umbrellas + PCG puddles!
                step.intent.trigger_activity = None;
                step.intent.festival_action = None;
                if f == 112 {
                    step.teleport_mm = Some((-10_500, 7_600));
                } else {
                    step.teleport_mm = None;
                }
                step.intent.move_x = if (120..160).contains(&f) { 680 } else { 0 };
                step.intent.move_z = 0;
                step.time_of_day = 0.34;
                step.caption = "M85 三 · [江南烟雨 · 油纸伞与跨卡 PCG 积水] 十六骨油纸伞自动撑开 · u32 PCG 确定性雨滴涟漪";
                let px = world.player.x_mm as f32 * 0.001;
                let pz = world.player.z_mm as f32 * 0.001;
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [px - 2.6 + 1.6 * s, 3.15, pz + 3.6 - 0.3 * s],
                    look_target: [px + 0.6, 1.50, pz - 0.1],
                    fov_deg: 44.0,
                });
            }
            3 => {
                // Transition to Linan West Lake Golden Sunset (`雷峰夕照`) for Tea Whisk + Pendulum Lotus Lanterns!
                step.intent.set_weather = Some(0);
                if f == 168 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::LinanWestLake as u8);
                    step.intent.set_festival = Some(1);
                } else {
                    step.intent.travel_region = None;
                    step.intent.set_festival = None;
                }
                if f == 172 {
                    step.teleport_mm = Some((1_855_200, 2_214_800));
                } else {
                    step.teleport_mm = None;
                }
                if f == 180 {
                    step.intent.festival_action = Some(3); // Stage 1 Chabaixi -> wields Bamboo Tea Whisk (`茶筅`)!
                } else if f == 194 {
                    step.intent.festival_action = Some(3); // Stage 2 Chabaixi
                } else {
                    step.intent.festival_action = None;
                }
                step.time_of_day = 0.48;
                step.caption = "M85 四 · [苏堤斗茶 · 茶筅击拂与荷花提灯] 手执竹制茶筅点茶 · 围观茗客单摆荷花提灯摇曳";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_852.2 + 1.8 * s, 3.60, 2_218.2 - 0.6 * s],
                    look_target: [1_856.2, 2.55, 2_213.6],
                    fov_deg: 45.0,
                });
            }
            4 => {
                // West Lake Su Causeway Golden Dusk Pendulum Lotus Lantern Stroll + Backlit Lake Willows -> Guangzhou!
                step.intent.festival_action = if f == 228 || f == 262 { Some(1) } else { None };
                if f == 266 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::GuangzhouFanfang as u8);
                } else {
                    step.intent.travel_region = None;
                }
                step.teleport_mm = None;
                step.time_of_day = 0.51;
                step.caption = "M85 五 · [西湖暮色 · 单摆荷灯巡舟] 1-DOF 阻尼重力提灯随步摇曳 · 0.42 透光垂柳映碧波";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_865.6 - 3.6 * s, 5.1, 2_210.4 - 0.5 * s],
                    look_target: [1_852.6, 2.9, 2_199.0],
                    fov_deg: 46.0,
                });
            }
            14 => {
                // `[F9]` Safe-Frame HUD Finale over West Lake Sunlit Afternoon (`AR7 64/64`, crisp < 0.4% sat!)
                // set_solar_clock consumes this input. A camera edit must not
                // move a resident to a different simulated hour.
                step.time_of_day = 0.41;
                if f == 790 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::LinanWestLake as u8);
                    step.intent.set_weather = Some(0);
                    step.teleport_mm = Some((1_854_400, 2_212_400));
                } else {
                    step.teleport_mm = None;
                }
            }
            15 => step.time_of_day = 0.44,
            _ => {}
        }
        let s = 0.25 * phase + 0.75 * (phase * phase * (3.0 - 2.0 * phase));
        match shot {
            14 => {
                step.caption = "M85 十四 · [F9 全境评审] v11/v12 宋人仿生 × 八大手执器物 × 0.42 逆光透叶 × 跨卡 PCG · 64/64";
                step.controller_badge = Some(
                    "[F9] Safe-Frame HUD · v11/v12 Biomech · 8 Hand Props · 0.42 Backlit Foliage · u32 PCG · AR7 64/64",
                );
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_863.8 - 3.6 * s, 5.2, 2_210.4 - 0.5 * s],
                    look_target: [1_852.4, 3.0, 2_201.5],
                    fov_deg: 46.0,
                });
            }
            15 => {
                step.caption =
                    "M85 终章 · 万民灵步器物生辉 · 八大宋制骨绑手执器物、逆光林苑与确定性山河";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_865.2 - 3.2 * s, 6.4, 2_211.0 - 0.8 * s],
                    look_target: [1_851.5, 3.2, 2_196.0],
                    fov_deg: 47.0,
                });
            }
            _ => {}
        }
        step
    }

    /// M86 — Live `F12` Song Resident Anatomy Editorial HUD (4 Live Tabs) + `AEGIS` Fixed-Point
    /// 4-Pass Joint Active-Set CBF Crowd Separation + `FNV-1a` Physical LOS Sighting Provenance.
    fn eval_anatomy_aegis_hud_m86_showcase(
        &mut self,
        frame: u32,
        world: &SimWorld,
    ) -> ShowcaseStep {
        let mut step = self.eval_biomech_props_foliage_m85_showcase(frame, world);
        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m85_", "m86_");
        }
        let (beat, u) = overlay_shot(self.kind, frame);
        let s = 0.25 * u + 0.75 * (u * u * (3.0 - 2.0 * u));
        let f = frame;

        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "宋 民 剖 析 · 盾 卫 防 穿 · 视 线 溯 源",
                    "M86 F12 EDITORIAL ANATOMY HUD · AEGIS 4-PASS JOINT CBF · FNV-1A LOS PROVENANCE",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "百 业 透 视 · 礼 让 无 穿 · 实 证 江 湖",
                    "24.0H SHICHEN SIMPLEX · ZERO-FLOAT AEGIS SSM · CHAINED LOS LEDGER · M86",
                ));
            }
        }

        // Showcase all 4 translucent Editorial Anatomy HUD tabs across Beats 1..4, then hide for unobstructed CinemaScope!
        self.anatomy_hud_override = match beat {
            1 => Some((0, 0)),  // Tab 1/4: 十三哲自驱 · 欲望与自存 (Resident #1 郑大勺)
            2 => Some((1, 4)),  // Tab 2/4: 宋宴冷链供应链 (Resident #5 陆点茶)
            3 => Some((2, 10)), // Tab 3/4: 十二时辰 24.000h 流形 + v11 仿生 (Resident #11 苏书生)
            4 => Some((3, 16)), // Tab 4/4: AEGIS 联合主动集 CBF + FNV-1a 视线溯源 (Resident #17 巡街捕快)
            _ => None,
        };

        match beat {
            1 => {
                // Qinghe Winehouse & Bustling Morning Street with Tab 1/4 (`十三哲自驱`) translucent glass HUD!
                step.intent.travel_region = None;
                step.intent.set_weather = Some(0);
                step.intent.trigger_activity = None;
                if f == 56 {
                    step.teleport_mm = Some((-7_200, 6_800));
                } else {
                    step.teleport_mm = None;
                }
                step.intent.move_x = if (62..106).contains(&f) { 540 } else { 0 };
                step.intent.move_z = 0;
                step.time_of_day = 0.30;
                step.caption = "M86 一 · [F12 民生剖析 1/4 · 十三哲自驱] 实机追踪清河百业自存 Conatus、国风雅韵与铜钱收支";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-11.5 + 2.2 * s, 3.65, 11.4 - 0.5 * s],
                    look_target: [-4.5, 1.65, 6.4],
                    fov_deg: 46.0,
                });
            }
            2 => {
                // Qinghe Culinary Avenue & Tea Market with Tab 2/4 (`宋宴冷链供应链`) translucent glass HUD!
                step.intent.travel_region = None;
                step.intent.set_weather = Some(0);
                step.intent.trigger_activity = None;
                if f == 112 {
                    step.teleport_mm = Some((4_800, 7_200));
                } else {
                    step.teleport_mm = None;
                }
                step.intent.move_x = if (118..160).contains(&f) { 480 } else { 0 };
                step.intent.move_z = 0;
                step.time_of_day = 0.34;
                step.caption = "M86 二 · [F12 民生剖析 2/4 · 宋宴冷链供应] 建盏茶坊与酒楼实机菜谱库存、冰窖藏鲜与零牛鞭效应";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [1.5 + 2.4 * s, 3.85, 11.8 - 0.5 * s],
                    look_target: [9.5, 1.75, 7.2],
                    fov_deg: 46.0,
                });
            }
            3 => {
                // West Lake Su Causeway with Tab 3/4 (`十二时辰 24.0h 流形 + v11 仿生`) translucent glass HUD!
                step.caption = "M86 三 · [F12 民生剖析 3/4 · 十二时辰精确流形] 24.0h 严格守恒分配 × v11 鞋底零穿模与八器统计";
            }
            4 => {
                // West Lake Dusk Pier with Tab 4/4 (`AEGIS 盾卫防穿 + FNV-1a 视线溯源`) translucent glass HUD!
                step.caption = "M86 四 · [F12 民生剖析 4/4 · 盾卫防穿与视线溯源] AEGIS 四趟主动集避让统计与 FNV-1a 链式目击账本";
            }
            14 => {
                step.caption = "M86 十四 · [F9 全境评审] F12 四页宋民剖析HUD × AEGIS 定点联合CBF防穿 × FNV-1a 视线实证溯源";
                step.controller_badge = Some(
                    "[F9] Safe-Frame HUD · [F12] 4-Tab Anatomy HUD · AEGIS Joint CBF · FNV-1a LOS Ledger · M86",
                );
            }
            15 => {
                step.caption = "M86 终章 · 百业透视礼让无穿 · 十二时辰精确流形、定点盾卫防穿与物理视线溯源江湖";
            }
            _ => {}
        }
        step
    }

    /// M87 — `AFTERLIGHT` Live 5-Bounce 6-Lobe Ambient Cube Interior GI, `Jimenez IGN` Volumetric
    /// Sunbeam & Incense Shafts, Zero-Bloat `2K` Weathered Architectural PBR Sweep, Candlelit
    /// Chiaroscuro `EV100`, & 2 Sculpted Song Bronze Interior GI Light Fixtures (`AR7 66/66`).
    fn eval_interior_gi_shafts_m87_showcase(
        &mut self,
        frame: u32,
        world: &SimWorld,
    ) -> ShowcaseStep {
        let mut step = self.eval_biomech_props_foliage_m85_showcase(frame, world);
        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m85_", "m87_");
        }
        let (beat, u) = legacy_shot(frame);
        let (shot, _) = overlay_shot(self.kind, frame);
        let s = 0.25 * u + 0.75 * (u * u * (3.0 - 2.0 * u));
        let f = frame;

        self.anatomy_hud_override = None;
        if let Some(ref mut c) = self.cinema_override {
            if shot == 0 {
                c.title_card = Some((
                    "光 影 宋 韵 · 五 弹 间 光 · 丁 达 尔 烟 岚",
                    "M87 AFTERLIGHT 5-BOUNCE 6-LOBE GI · JIMENEZ IGN SHAFTS · 2K WEATHERED PBR · 66/66 AR7",
                ));
            } else if shot == 15 {
                c.title_card = Some((
                    "烛 影 斑 驳 · 檀 香 浮 动 · 盛 宋 写 实",
                    "LIVE AMBIENT CUBE GI · BAND-FREE IGN SHAFTS · BRONZE CENSER & BRAZIER · 66/66 AR7 · M87",
                ));
            }
        }

        match beat {
            0 => {
                // Opening Title Card over Qinghe Winehouse South Facade, Sculpted Bronze Boshan Censer & 2K Plinth AO!
                step.intent.travel_region = None;
                step.intent.set_weather = Some(0);
                step.intent.trigger_activity = None;
                if f == 0 {
                    step.teleport_mm = Some((-5_500, 6_200));
                    step.teleport_floor = Some(0);
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.intent.move_x = 0;
                step.intent.move_z = 0;
                step.time_of_day = 0.30;
                step.caption = "M87 序幕 · 清河酒楼外廊 · 临街茶席";
                step.archviz_pose = stall_portrait(
                    Furnishing::Feast,
                    [-2.00 + 1.37 * s, 2.68, 4.64],
                    [0.42, 1.25],
                    46.,
                );
            }
            1 => {
                // The incense now stands near the bridge approach.
                step.intent.travel_region = None;
                step.intent.set_weather = Some(0);
                step.intent.trigger_activity = if f == 64 {
                    Some(jianghu_core::ActivityKind::Greeting as u8)
                } else {
                    None
                };
                if f == 56 {
                    step.teleport_mm = Some((-5_450, 5_350));
                    step.teleport_floor = Some(0);
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.intent.move_x = 0;
                step.intent.move_z = 0;
                step.time_of_day = 0.30;
                step.caption = "M87 一 · 虹桥北岸 · 博山铜炉与水边灯影";
                step.archviz_pose = stall_portrait(
                    Furnishing::Censer,
                    [-1.85 + 1.28 * s, 2.17, -3.03],
                    [0., 1.03],
                    43.,
                );
            }
            2 => {
                // Qinghe Winehouse 2F Linjiang Pavilion (`临江雅阁`) Candlelit Chiaroscuro EV100 + Sunbeam Shafts + Bronze Censer!
                // Tight 42-deg Vermeer/Song chiaroscuro lens highlighting carved oak table, crane carpet, palace bronze brazier,
                // Boshan incense censer, silky off-center Jimenez IGN sunbeams & 2K weathered masonry!
                step.intent.travel_region = None;
                step.intent.set_weather = Some(0);
                step.intent.trigger_activity = if f == 120 {
                    Some(jianghu_core::ActivityKind::Drink as u8)
                } else {
                    None
                };
                if f == 112 {
                    step.teleport_mm = Some((-4_850, -4_550));
                    step.teleport_floor = Some(1);
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.intent.move_x = 0;
                step.intent.move_z = 0;
                step.time_of_day = 0.44;
                step.caption = "M87 二 · [清河酒楼 2F 临江雅阁 · 五弹六瓣室内GI] 宣和铜炭火盆 × 博山铜香炉 × 无条纹IGN光柱";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-7.25 + 0.70 * s, 4.88, -7.55 + 0.40 * s],
                    look_target: [-4.45, 4.35, -3.55],
                    fov_deg: 42.0,
                });
            }
            3 => {
                // Qixia Scholar Courtyard: Boshan Bronze Censer + Palace Brazier + Sunlit Incense Plumes + 2K Masonry!
                step.intent.travel_region = None;
                step.intent.set_weather = Some(0);
                step.intent.festival_action = None;
                step.intent.trigger_activity = if f == 176 {
                    Some(jianghu_core::ActivityKind::Entertainment as u8)
                } else {
                    None
                };
                if f == 168 {
                    step.teleport_mm = Some((19_400, 33_600));
                    step.teleport_floor = Some(0);
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.time_of_day = 0.36;
                step.caption = "M87 三 · [栖霞书院庭院 · 博山檀烟与2K砖石] 雕琢鎏金香炉青烟袅袅 × 0.42 逆光修竹与风化砖墙";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [16.8 + 1.6 * s, 2.75, 36.2 - 0.7 * s],
                    look_target: [20.1, 1.45, 32.6],
                    fov_deg: 46.0,
                });
            }
            4 => {
                // Yanyun Frontier Citadel Gallery: Golden Frontier Sunbeams + Twin Palace Bronze Braziers + 2K Ashlar -> Guangzhou!
                step.intent.festival_action = None;
                if f == 224 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::YanyunPass as u8);
                    step.intent.set_weather = Some(0);
                } else if f == 266 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::GuangzhouFanfang as u8);
                } else {
                    step.intent.travel_region = None;
                }
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.time_of_day = 0.36;
                step.caption = "M87 四 · [镇岳雄关 · 边塞光柱与双铜炭盆] 丁达尔金光斜切敌楼长廊 × 2K风化边城青石微粒";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-651.5 + 3.5 * s, 13.6, -3_893.0 - 1.2 * s],
                    look_target: [-647.5, 11.4, -3_906.0],
                    fov_deg: 47.0,
                });
            }
            _ => {}
        }
        match shot {
            14 => {
                // West Lake Su Causeway `[F9]` Safe-Frame HUD Finale with Sculpted Boshan Censer + 2K PBR + AR7 66/66!
                step.caption = "M87 十四 · [F9 全境评审] AFTERLIGHT 五弹六瓣GI × IGN丁达尔光柱 × 2K风化PBR × 66/66 尺度终验";
                step.controller_badge = Some(
                    "[F9] Safe-Frame HUD · AFTERLIGHT 5-Bounce GI · Jimenez IGN Shafts · 2K Weathered PBR · AR7 66/66 · M87",
                );
            }
            15 => {
                step.caption = "M87 终章 · 光影宋韵烛影斑驳 · 五弹六瓣间光、无条纹IGN丁达尔光柱与大宋百城写实终验";
            }
            _ => {}
        }
        step
    }

    /// M88 — Interactive Multi-Room Underground Tomb-City (`地宫秘窟`) `AFTERLIGHT` 6-Lobe Cyan-Oculus
    /// and Warm-Brazier GI, `Jimenez IGN` Skylight Shafts, `2K` Weathered Basalt PBR, and 3-Mirror Bronze
    /// Optical Light-Beam Puzzle (`AR7 68/68`).
    fn eval_tomb_gi_mirror_puzzle_m88_showcase(
        &mut self,
        frame: u32,
        world: &SimWorld,
    ) -> ShowcaseStep {
        let mut step = self.eval_interior_gi_shafts_m87_showcase(frame, world);
        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m87_", "m88_");
        }
        let f = frame.min(899);
        let (beat, u) = tour_shot(f);
        let s = 0.25 * u + 0.75 * (u * u * (3.0 - 2.0 * u));

        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "地 宫 秘 窟 · 铜 镜 引 光 · 五 弹 幽 冥",
                    "M88 TOMB AFTERLIGHT 6-LOBE GI · JIMENEZ IGN SKYLIGHT SHAFTS · BRONZE MIRROR PUZZLE · 68/68 AR7",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "三 镜 贯 霄 · 玄 玉 启 封 · 镇 陵 遗 珍",
                    "OPTICAL MIRROR RELAY · JADE SUN-SEAL VAULT · 2K BASALT PBR · 68/68 AR7 · M88",
                ));
            }
        }

        let fy = jianghu_world::TOMB_FLOOR_Y_MM as f32 * 0.001;
        match beat {
            0 => {
                // Opening Title Card over Qinghe Winehouse South Facade (clean pre-descent staging)
                step.caption = "M88 序幕 · [地宫秘窟 · 铜镜引光] 探秘清河古墓、五弹幽冥六瓣间光与三镜贯霄玄玉阵";
            }
            1 => {
                // Beat 1 (`m88_01.png` @ f=71 — Crisp Frame-0 3D benchmark at Sunlit Northern Frontier Tomb Portal Arch!)
                // Framed cleanly clear of timber gate posts so backlit pines, stone lanterns & tomb archway pop!
                step.intent.travel_region = None;
                step.intent.set_weather = Some(0);
                step.intent.trigger_activity = None;
                step.intent.tomb_mirror_action = None;
                if f == 38 {
                    step.teleport_mm = Some((-33_600, -38_400));
                    step.teleport_floor = Some(0);
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.intent.move_x = 0;
                step.intent.move_z = if (46..84).contains(&f) { -420 } else { 0 };
                step.time_of_day = 0.28;
                step.caption =
                    "M88 一 · [清河古墓入口 · 无缝潜入] 苍松绝壁隐秘石阙 · 零加载步入地下玄甲古墓";
                let gy = world.scene.terrain_height_at(-34_000, -40_800, 20_000).0 as f32 * 0.001;
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-28.8 - 1.6 * s, gy + 3.85, -31.2 - 1.0 * s],
                    look_target: [-34.0, gy + 1.55, -40.8],
                    fov_deg: 48.0,
                });
            }
            2 => {
                // Beat 2 (`m88_02.png` @ f=128): Underground Tomb-City Entry & Guard Hall (`清河古墓 · 归墟石龛与兵俑厅`)!
                step.intent.travel_region = None;
                step.intent.set_weather = Some(0);
                step.intent.trigger_activity = None;
                if f == 94 {
                    step.intent.tomb_mirror_action = Some(20); // Seamless enter QingheCrypt!
                } else {
                    step.intent.tomb_mirror_action = None;
                }
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.intent.move_x = 0;
                step.intent.move_z = if (102..140).contains(&f) { -540 } else { 0 };
                step.time_of_day = 0.50;
                step.caption = "M88 二 · [玄甲地宫 · 五弹天窗六瓣GI] IGN 青曜天窗光柱 × 宣和铜炭火盆 × 2K风化玄石穹顶";
                let ox = world.active_tomb.layout.origin_x_mm as f32 * 0.001;
                let oz = world.active_tomb.layout.origin_z_mm as f32 * 0.001;
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [ox + 3.2 - 0.8 * s, fy + 2.45, oz - 3.0 - 1.0 * s],
                    look_target: [ox - 0.8, fy + 1.30, oz - 12.6],
                    fov_deg: 46.0,
                });
            }
            3 => {
                // Beat 3 (`m88_03.png` @ f=186): Live 3-Mirror Bronze Optical Light-Beam Puzzle inside `五行机关密室`!
                step.intent.travel_region = None;
                step.intent.set_weather = Some(0);
                step.intent.festival_action = None;
                step.intent.trigger_activity = None;
                let lp = &world.active_tomb.layout.light_puzzle;
                let sx_mm = lp.seal_x_mm;
                let sz_mm = lp.seal_z_mm;
                let sx = sx_mm as f32 * 0.001;
                let sz = sz_mm as f32 * 0.001;
                let m0x = lp.mirrors[0].x_mm as f32 * 0.001;
                let m0z = lp.mirrors[0].z_mm as f32 * 0.001;
                let bs = world.active_tomb.layout.branch_sign as f32;
                if f == 152 {
                    step.teleport_mm = Some((sx_mm + (bs as i32) * 800, sz_mm + 2_100));
                    step.teleport_floor = Some(0);
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                // Rotate & align Mirrors 0 -> 1 -> 2 early so by f=186 the full 4-segment cyan optical beam shines crisply!
                step.intent.tomb_mirror_action = match f {
                    156 | 162 | 168 => Some(10),
                    174 => Some(11),
                    _ => None,
                };
                step.intent.move_x = 0;
                step.intent.move_z = 0;
                step.time_of_day = 0.50;
                step.caption = "M88 三 · [五行机关密室 · 青铜三镜引光] 旋转三座八卦铜镜贯通天窗光束 · 破日晷玄玉印启绝世秘库";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [sx - bs * 1.1 + bs * 0.9 * s, fy + 3.45, m0z + 1.4 - 0.3 * s],
                    look_target: [sx * 0.55 + m0x * 0.45, fy + 1.10, sz + 0.2],
                    fov_deg: 50.0,
                });
            }
            4 => {
                // Beat 4 (`m88_04.png` @ f=244): Grand Imperial Boss Vault (`地宫主陵殿 · 镇陵玄甲将军`) under vaulted rock roof!
                let bx_mm = world.active_tomb.layout.boss_x_mm;
                let bz_mm = world.active_tomb.layout.boss_z_mm;
                let bx = bx_mm as f32 * 0.001;
                let bz = bz_mm as f32 * 0.001;
                step.intent.travel_region = None;
                step.intent.tomb_mirror_action = None;
                if f == 210 {
                    step.teleport_mm = Some((bx_mm - 900, bz_mm + 3_900));
                    step.teleport_floor = Some(0);
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                if f == 222 {
                    step.ensure_full_rage = true;
                    step.intent.cast_menpai_skill =
                        Some(jianghu_core::MenpaiSkillId::FeilongZaitian as u8);
                }
                step.time_of_day = 0.50;
                step.caption = "M88 四 · [地宫主陵殿 · 玄甲将军死斗] 青曜天窗双光柱 × 宫廷炭盆暖反光 × 飞龙在天破玄甲";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [bx + 3.8 - 1.4 * s, fy + 2.65, bz + 7.2 - 0.6 * s],
                    look_target: [bx - 0.2, fy + 1.55, bz - 1.4],
                    fov_deg: 45.0,
                });
            }
            5 => {
                // Exit subterranean tomb cleanly on the EXACT first frame of Beat 5 as Guangzhou overworld camera takes over!
                if f == 268 {
                    step.intent.tomb_mirror_action = Some(255);
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::GuangzhouFanfang as u8);
                }
            }
            14 => {
                step.caption = "M88 十四 · [F9 全境评审] 地下古墓六瓣GI × IGN青曜光柱 × 三铜镜引光解谜 × 68/68 尺度终验";
                step.controller_badge = Some(
                    "[F9] Safe-Frame HUD · Tomb AFTERLIGHT GI · IGN Skylights · 3-Mirror Optical Puzzle · AR7 68/68 · M88",
                );
            }
            15 => {
                step.caption = "M88 终章 · 三镜贯霄玄玉启封 · 地下古墓五弹六瓣间光、青铜聚光机关与镇陵秘库全量落地";
            }
            _ => {}
        }
        step
    }

    /// M89 — Expanded Wuxia Menpai & Companion Squad Co-op AI (`侠侣/门徒同行`) featuring
    /// Lin Wan (`峨眉青霜剑`), Su Shusheng (`栖霞焦尾琴`), and Zhan Butou (`六扇门铁锁链`) with
    /// AEGIS crowd-safe formation, 3 signature Co-op Combos (`双剑合璧` / `琴音破阵` / `铁锁擒龙`),
    /// 2 sculpted companion relics (`AR7 70/70`), and cross-region 21-region journey!
    fn eval_companion_squad_m89_showcase(&mut self, frame: u32, world: &SimWorld) -> ShowcaseStep {
        let mut step = self.eval_interior_gi_shafts_m87_showcase(frame, world);
        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m87_", "m89_");
        }
        let f = frame.min(899);
        let (beat, u) = tour_shot(f);
        let s = 0.25 * u + 0.75 * (u * u * (3.0 - 2.0 * u));

        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "侠 侣 同 行 · 三 杰 破 阵 · 剑 琴 铁 锁",
                    "M89 COMPANION SQUAD CO-OP AI · AEGIS CROWD FORMATION · TWIN-SWORD / GUQIN / IRON-CHAIN COMBOS · 70/70 AR7",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "双 剑 合 璧 · 琴 音 破 阵 · 铁 锁 擒 龙",
                    "LIN WAN · SU SHUSHENG · ZHAN BUTOU · 21-REGION SQUAD JOURNEY · 70/70 AR7 · M89",
                ));
            }
        }

        match beat {
            0 => {
                step.caption = "M89 序幕 · [侠侣门徒同行] 林晚、苏书生、展捕头齐聚清河坊市 · AEGIS 编队与合击绝技";
                if f == 2 {
                    step.intent.companion_action = Some(30); // Recruit all 3
                }
            }
            1 => {
                // Beat 1 (`m89_01.png` @ f=71): Qinghe Square Squad Muster beside sculpted Guqin Table & Six-Doors Chain Rack!
                step.intent.travel_region = None;
                step.intent.set_weather = Some(0);
                step.intent.trigger_activity = None;
                if f == 38 {
                    step.teleport_mm = Some((800, 11_600));
                    step.teleport_floor = Some(0);
                    step.intent.companion_action = Some(11); // Guard formation
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.intent.move_x = 0;
                step.intent.move_z = if (46..64).contains(&f) { 260 } else { 0 };
                step.time_of_day = 0.28;
                step.caption = "M89 一 · [清河坊市 · 三杰列阵] 林晚青霜剑 × 苏书生仲尼古琴案 × 展捕头六扇门玄铁锁架";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [1.6 - 1.6 * s, 3.25, 19.2 - 1.2 * s],
                    look_target: [0.8, 1.15, 11.4],
                    fov_deg: 46.0,
                });
            }
            2 => {
                // Beat 2 (`m89_02.png` @ f=128): Qixia Academy Courtyard — Su Shusheng `琴音破阵` Guqin Sonic Shatter!
                step.intent.travel_region = None;
                step.intent.set_weather = Some(0);
                step.intent.trigger_activity = None;
                if f == 94 {
                    step.teleport_mm = Some((19_400, 33_200));
                    step.teleport_floor = Some(0);
                    step.intent.companion_action = Some(12); // ComboStrike formation
                } else if f == 120 {
                    step.intent.companion_action = Some(21); // 琴音破阵 Guqin Sonic Shatter!
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.time_of_day = 0.30;
                step.caption =
                    "M89 二 · [栖霞书院 · 琴音破阵] 苏书生焦尾七弦琴共振五音气浪 · 破势回气";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [16.6 + 1.6 * s, 2.55, 36.2 - 0.7 * s],
                    look_target: [20.0, 1.25, 31.8],
                    fov_deg: 46.0,
                });
            }
            3 => {
                // Beat 3 (`m89_03.png` @ f=186): Qinghe Bridge Plaza — Lin Wan `双剑合璧` Twin-Sword Harmony!
                step.intent.travel_region = None;
                step.intent.set_weather = Some(0);
                step.intent.trigger_activity = None;
                if f == 152 {
                    step.teleport_mm = Some((-3_800, 14_800));
                    step.teleport_floor = Some(0);
                    step.intent.companion_action = Some(12);
                } else if f == 176 {
                    step.intent.companion_action = Some(20); // 双剑合璧 Twin-Sword Harmony!
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.time_of_day = 0.28;
                step.caption = "M89 三 · [清河虹桥 · 双剑合璧] 林晚峨眉青霜剑联袂出击 · 翠霜双剑阵";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-9.2 + 2.2 * s, 3.65, 20.8 - 1.4 * s],
                    look_target: [-3.8, 1.20, 14.8],
                    fov_deg: 46.0,
                });
            }
            4 => {
                // Beat 4 (`m89_04.png` @ f=244): Yanyun Pass Citadel — Zhan Butou `铁锁擒龙` Iron-Chain Dragon Bind!
                step.intent.set_weather = Some(0);
                step.intent.trigger_activity = None;
                if f == 210 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::YanyunPass as u8);
                } else if f == 234 {
                    step.intent.travel_region = None;
                    step.intent.companion_action = Some(22); // 铁锁擒龙 Iron-Chain Dragon Bind!
                } else {
                    step.intent.travel_region = None;
                }
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.time_of_day = 0.34;
                step.caption =
                    "M89 四 · [燕云雄关 · 铁锁擒龙] 展捕头玄铁锁链破敌护关 · 21域跨州同步随行";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-651.2 + 3.2 * s, 13.8, -3_893.8 - 1.2 * s],
                    look_target: [-647.4, 11.2, -3_903.5],
                    fov_deg: 47.0,
                });
            }
            5 => {
                if f == 268 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::GuangzhouFanfang as u8);
                }
            }
            14 => {
                step.caption = "M89 十四 · [F9 全境评审] 侠侣三杰同行 × AEGIS安全编队 × 三大合击绝技 × 70/70 尺度终验";
                step.controller_badge = Some(
                    "[F9] Safe-Frame HUD · Companion Squad Co-op AI · AEGIS Formation · 3 Combos · AR7 70/70 · M89",
                );
            }
            15 => {
                step.caption = "M89 终章 · 侠侣同行剑琴铁锁 · 林晚、苏书生、展捕头 21 域跨州伴行与合击武学全量落地";
            }
            _ => {}
        }
        step
    }

    /// M90 — Song Culinary Mastery (`神级庖厨`) Live Interactive 4-Stage Wok-Cooking, Tea-Whisking
    /// & Supply-Chain Tasting Loop (`备料切配 → 控火翻炒 → 勾芡装盘 → 客座品鉴`) tied directly to
    /// regional cold-chain ingredients, tavern reputation, sculpted Ru-ware celadon banquet tureen,
    /// cast-iron master wok hearth (`AR7 72/72`), and live `F12` Anatomy HUD Tab 2 telemetry!
    fn eval_culinary_mastery_m90_showcase(&mut self, frame: u32, world: &SimWorld) -> ShowcaseStep {
        let mut step = self.eval_companion_squad_m89_showcase(frame, world);
        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m89_", "m90_");
        }
        let f = frame.min(899);
        let (beat, u) = tour_shot(f);
        let s = 0.25 * u + 0.75 * (u * u * (3.0 - 2.0 * u));

        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "神 级 庖 厨 · 猛 火 颠 勺 · 汝 窑 御 膳",
                    "M90 SONG CULINARY MASTERY · 4-STAGE WOK COOKING & TEA WHISKING · SUPPLY-CHAIN TASTING · 72/72 AR7",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "色 香 味 器 · 客 座 品 鉴 · 天 下 食 神",
                    "RU-WARE CELADON TUREEN · MASTER WOK HEARTH · F12 TAB 2 TELEMETRY · 72/72 AR7 · M90",
                ));
            }
        }

        // Toggle live translucent F12 Tab 2 (`宋宴供应 · 神级庖厨`) ONLY during Beat 2 (`m90_02.png`)!
        self.anatomy_hud_override = if beat == 2 { Some((1, 0)) } else { None };

        match beat {
            0 => {
                step.caption = "M90 序幕 · [神级庖厨 · 四阶交互掌勺] 青砖大锅灶 × 汝窑天青御膳盅 × 宋宴冷链品鉴";
            }
            1 => {
                // Beat 1 (`m90_01.png` @ f=71): Qinghe Winehouse Culinary Plaza — Master Wok Hearth + Ru-Ware Celadon Tureen!
                step.intent.travel_region = None;
                step.intent.set_weather = Some(0);
                step.intent.companion_action = None;
                if f == 38 {
                    step.teleport_mm = Some((1_350, 9_015));
                    step.teleport_floor = Some(0);
                    step.intent.culinary_action = Some(0); // Stage 1: 蟹酿橙 备料切配!
                } else if f == 64 {
                    step.intent.culinary_action = Some(10); // Stage 2: 控火翻炒 golden Maillard wok-hei!
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                    step.intent.culinary_action = None;
                }
                step.intent.move_x = 0;
                step.intent.move_z = 0;
                step.time_of_day = 0.28;
                step.caption = "M90 一 · [清河酒楼外灶 · 备料控火] 青砖熟铁大锅灶 × 汝窑天青莲瓣御膳盅 × 蟹酿橙颠勺凝香";
                step.archviz_pose = stall_portrait(
                    Furnishing::Wok,
                    [2.72 - 0.8 * s, 2.75, -3.19],
                    [0.61, 0.94],
                    46.,
                );
            }
            2 => {
                // Beat 2 (`m90_02.png` @ f=128): Stage 3 Glaze & Plate -> Stage 4 Patron Tasting + Live `F12` Tab 2 Telemetry!
                step.intent.travel_region = None;
                step.intent.set_weather = Some(0);
                step.intent.companion_action = None;
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.intent.culinary_action = match f {
                    104 => Some(11), // Stage 3: 勾芡装盘
                    120 => Some(12), // Stage 4: 客座品鉴 -> 御膳神品!
                    _ => None,
                };
                step.time_of_day = 0.30;
                step.caption = "M90 二 · [F12 宋宴冷链实测 · 客座品鉴] 勾芡装盘盛入汝窑天青盅 · 客座评定御膳神品与酒楼声望跃升";
                step.archviz_pose = stall_portrait(
                    Furnishing::Tureen,
                    [1.84 - 0.6 * s, 2.38, -3.31],
                    [-0.45, 1.015],
                    44.,
                );
            }
            3 => {
                // Beat 3 (`m90_03.png` @ f=186): Qixia Academy Open Moon-Gate Gravel Forecourt — `建盏七汤点茶` Feast!
                step.intent.travel_region = None;
                step.intent.set_weather = Some(0);
                step.intent.companion_action = None;
                if f == 152 {
                    step.teleport_mm = Some((19_400, 25_600));
                    step.teleport_floor = Some(0);
                    step.intent.culinary_action = Some(3); // 建盏七汤点茶
                } else if f == 164 {
                    step.intent.culinary_action = Some(10); // 七汤击拂
                } else if f == 172 {
                    step.intent.culinary_action = Some(11);
                } else if f == 180 {
                    step.intent.culinary_action = Some(12); // 品鉴成茶!
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                    step.intent.culinary_action = None;
                }
                step.time_of_day = 0.32;
                step.caption = "M90 三 · [栖霞书院 · 建盏七汤点茶] 宋代斗茶四阶击拂 × 雕漆汝窑宴席与荷塘亭台雅集";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [18.9 + 1.0 * s, 2.45, 22.9 + 0.3 * s],
                    look_target: [19.4, 0.98, 26.8],
                    fov_deg: 46.0,
                });
            }
            4 => {
                // Beat 4 (`m90_04.png` @ f=244): Yanyun Pass Vanguard Feast beside sculpted Celadon Tureen & Six-Doors Rack!
                step.intent.set_weather = Some(0);
                step.intent.companion_action = None;
                if f == 210 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::YanyunPass as u8);
                    step.intent.culinary_action = None;
                } else if f == 224 {
                    step.intent.travel_region = None;
                    step.intent.culinary_action = Some(5); // 塞外胡枣炙全羊
                } else if f == 230 {
                    step.intent.travel_region = None;
                    step.intent.culinary_action = Some(10);
                } else if f == 236 {
                    step.intent.travel_region = None;
                    step.intent.culinary_action = Some(11);
                } else if f == 240 {
                    step.intent.travel_region = None;
                    step.intent.culinary_action = Some(12);
                } else {
                    step.intent.travel_region = None;
                    step.intent.culinary_action = None;
                }
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.time_of_day = 0.34;
                step.caption =
                    "M90 四 · [燕云雄关 · 边塞炙羊庆功宴] 塞外炙羊御膳品鉴 × 侠侣同行犒赏三军";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-651.2 + 3.2 * s, 13.8, -3_893.8 - 1.2 * s],
                    look_target: [-648.0, 11.2, -3_902.5],
                    fov_deg: 47.0,
                });
            }
            14 => {
                step.caption = "M90 十四 · [F9 全境评审] 神级庖厨四阶烹调 × 汝窑天青御膳盅 × 青砖大锅灶 × 72/72 尺度终验";
                step.controller_badge = Some(
                    "[F9] Safe-Frame HUD · Song Culinary Mastery · 4-Stage Wok & Tea Loop · F12 Tab 2 · AR7 72/72 · M90",
                );
            }
            15 => {
                step.caption = "M90 终章 · 神级庖厨天下食神 · 四阶烹调点茶、冷链声望闭环与大宋二十三路全境终验";
            }
            _ => {}
        }
        step
    }

    /// M91 — Wave 4 Frontier Expansion (`荆湖南路 · 岳麓书院` / `利州路 · 剑门雄关` / `夔州路 · 白帝瞿塘`)
    /// graduating all 3 remaining MacroPlanned Song circuits to `100% Handcrafted 3D` (`16/23` Full · `89.3%`
    /// empire coverage · `24/24` playable regions · `AR7 75/75` · strict `<= 3` GPU macro LRU cap)!
    fn eval_wave4_frontiers_m91_showcase(&mut self, frame: u32, world: &SimWorld) -> ShowcaseStep {
        let mut step = self.eval_culinary_mastery_m90_showcase(frame, world);
        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m90_", "m91_");
        }
        self.anatomy_hud_override = None;
        let f = frame.min(899);
        let (beat, u) = tour_shot(f);
        let s = 0.25 * u + 0.75 * (u * u * (3.0 - 2.0 * u));

        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "岳 麓 剑 门 · 瞿 塘 白 帝 · 二 十 四 域",
                    "M91 WAVE 4 FRONTIERS · HENGSHAN YUELU · JIANMEN PASS · BAIDI THREE GORGES · 89.3% EMPIRE · 75/75 AR7",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "十 六 路 精 雕 · 零 待 扩 边 疆 · 万 里 江 山",
                    "24/24 PLAYABLE REGIONS · 16/23 FULL 3D CIRCUITS · 89.3% COVERAGE · 75/75 AR7 · M91",
                ));
            }
        }

        match beat {
            0 => {
                step.caption = "M91 序幕 · [第四波三路精雕] 荆湖南岳麓书院 × 利州剑门雄关 × 夔州白帝瞿塘 · 24/24 域全境贯通";
            }
            1 => {
                // Beat 1 (`m91_01.png` @ f=71): R22 `南岳衡山 · 岳麓书院` (`荆湖南路`, `-400, 11.4, +3500`)!
                step.intent.set_weather = Some(0);
                step.intent.culinary_action = None;
                step.intent.companion_action = None;
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.intent.travel_region = if f == 38 {
                    Some(jianghu_world::WorldRegionId::HengshanYuelu as u8)
                } else {
                    None
                };
                step.time_of_day = 0.28;
                step.caption = "M91 一 · [荆湖南路 · 岳麓书院] 御赐青石牌坊 × 赫曦讲堂 × 岳麓红枫谷与湖湘理学诸生";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-406.5 + 8.0 * s, 15.8, 3_517.5 - 2.2 * s],
                    look_target: [-400.0, 13.6, 3_498.5],
                    fov_deg: 48.0,
                });
            }
            2 => {
                // Beat 2 (`m91_02.png` @ f=128): R23 `剑门雄关 · 蜀道天梯` (`利州路`, `-3600, 14.8, -200`)!
                step.intent.set_weather = Some(0);
                step.intent.culinary_action = None;
                step.intent.companion_action = None;
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.intent.travel_region = if f == 94 {
                    Some(jianghu_world::WorldRegionId::JianmenPass as u8)
                } else {
                    None
                };
                step.time_of_day = 0.25;
                step.caption =
                    "M91 二 · [利州路 · 剑门雄关] 双峰夹峙金牛古道 × 崖壁悬空栈道 × 锻铁狼烟烽火台";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-3_605.5 + 7.5 * s, 18.8, -184.0 - 2.0 * s],
                    look_target: [-3_600.0, 17.6, -208.0],
                    fov_deg: 49.0,
                });
            }
            3 => {
                // Beat 3 (`m91_03.png` @ f=186): R24 `白帝孤城 · 瞿塘夔门` (`夔州路`, `-1850, 6.2, +2650`)!
                step.intent.set_weather = Some(0);
                step.intent.culinary_action = None;
                step.intent.companion_action = None;
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.intent.travel_region = if f == 152 {
                    Some(jianghu_world::WorldRegionId::BaidiThreeGorges as u8)
                } else {
                    None
                };
                step.time_of_day = 0.26;
                step.caption = "M91 三 · [夔州路 · 白帝瞿塘夔门] 夔门双崖锁江铁柱绞盘 × 白帝托孤堂 × 川江木船穿峡";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-1_863.5 + 8.5 * s, 11.4, 2_647.5 + 1.5 * s],
                    look_target: [-1_845.5, 6.2, 2_674.0],
                    fov_deg: 49.0,
                });
            }
            4 => {
                // Beat 4 (`m91_04.png` @ f=244): Seamless Return to Yanyun Pass demonstrating strict LRU `<= 3` cap!
                step.intent.set_weather = Some(0);
                step.intent.culinary_action = None;
                step.intent.companion_action = None;
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.intent.travel_region = if f == 210 {
                    Some(jianghu_world::WorldRegionId::YanyunPass as u8)
                } else {
                    None
                };
                step.time_of_day = 0.34;
                step.caption = "M91 四 · [动态流式LRU ≤ 3驻留] 跨越4000公里从瞿塘三峡无缝跃迁燕云雄关 · 显存恒定零溢出";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-651.2 + 3.2 * s, 13.8, -3_893.8 - 1.2 * s],
                    look_target: [-648.0, 11.2, -3_902.5],
                    fov_deg: 47.0,
                });
            }
            14 => {
                step.caption = "M91 十四 · [F9 全境评审] 24/24 实景域 × 16/23 精雕路(89.3%) × 零待扩边疆 × 75/75 尺度终验";
                step.controller_badge = Some(
                    "[F9] Safe-Frame HUD · Wave 4 Frontiers (Hengshan/Jianmen/Baidi) · 24/24 Regions · 89.3% Atlas · AR7 75/75 · M91",
                );
            }
            15 => {
                step.caption = "M91 终章 · 岳麓书院、剑门雄关、白帝瞿塘全量实装 · 大宋二十三路覆盖率跃升 89.3%";
            }
            _ => {}
        }
        step
    }

    /// M92 — Seasonal Song Tavern Banquet & Imperial Culinary Tournament (`御宴食神大会`)
    /// uniting M89 Companion Squad synergy (`+16.5` judge bonus), M90 Culinary Mastery & cold-chain
    /// freshness, sculpted Imperial Judge Dais & Heirloom Spice Treasure Chest (`AR7 77/77`), live
    /// `F12` Tab 2 tournament telemetry, and multi-venue Qinghe/Bianjing showcases!
    fn eval_banquet_tournament_m92_showcase(
        &mut self,
        frame: u32,
        world: &SimWorld,
    ) -> ShowcaseStep {
        let mut step = self.eval_wave4_frontiers_m91_showcase(frame, world);
        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m91_", "m92_");
        }
        let f = frame.min(899);
        let (beat, u) = tour_shot(f);
        let s = 0.25 * u + 0.75 * (u * u * (3.0 - 2.0 * u));

        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "御 宴 食 神 · 侠 侣 斗 味 · 奇 香 宝 匣",
                    "M92 SEASONAL SONG BANQUET TOURNAMENT · 3-COURSE CRITIC JUDGING · COMPANION SYNERGY · 77/77 AR7",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "御 榜 揭 晓 · 奇 香 赐 珍 · 宋 宴 盛 景",
                    "QINGHE & BIANJING GRAND BANQUET · F12 TAB 2 TELEMETRY · 24/24 REGIONS · 77/77 AR7 · M92",
                ));
            }
        }

        self.anatomy_hud_override = if beat == 2 { Some((1, 0)) } else { None };

        match beat {
            0 => {
                step.caption =
                    "M92 序幕 · [御宴食神大会] 御宴朱漆品评主案 × 奇香宝匣 × 侠侣三杰协同斗味";
            }
            1 => {
                // The judge's table and chest now face the road from the canal side.
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                if f == 38 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::QingheTown as u8);
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                } else if f == 39 {
                    step.teleport_mm = Some((10_800, 8_400));
                    step.teleport_floor = Some(0);
                    step.intent.banquet_action = Some(0);
                } else if f == 56 {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                    step.intent.banquet_action = Some(10);
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.time_of_day = 0.28;
                step.caption = "M92 一 · [清河酒楼 · 春茗乡宴] 御宴朱漆品评主案 × 奇香宝匣 × 钱学士登座品评头道蟹酿橙";
                step.archviz_pose = stall_portrait(
                    Furnishing::Judges,
                    [2.65 - 1.0 * s, 2.55, -3.81],
                    [0.51, 1.05],
                    47.,
                );
            }
            2 => {
                // Beat 2 (`m92_02.png` @ f=128): Course 2 & 3 -> ImperialChef Award + Live `F12` Tab 2 Telemetry!
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.intent.banquet_action = match f {
                    102 => Some(11),
                    118 => Some(13),
                    _ => None,
                };
                step.time_of_day = 0.29;
                step.caption = "M92 二 · [F12 御宴实测 · 揭榜赐珍] 三道品评荣膺御宴食神 · 侠侣协同加成 +16 分并获赐奇香宝匣";
                step.archviz_pose = stall_portrait(
                    Furnishing::SpiceChest,
                    [1.38 - 0.81 * s, 2.33, -3.0],
                    [-0.81, 0.94],
                    46.,
                );
            }
            3 => {
                // Beat 3 (`m92_03.png` @ f=186): Bianjing Fanlou Imperial Boulevard Autumn Grand Banquet Cup!
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                if f == 152 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::BianjingMetro as u8);
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                } else if f == 153 {
                    step.teleport_mm = Some((110_900, 105_800));
                    step.teleport_floor = Some(0);
                    step.intent.banquet_action = Some(1);
                } else if f == 164 {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                    step.intent.banquet_action = Some(12);
                } else if f == 172 {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                    step.intent.banquet_action = Some(15);
                } else if f == 180 {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                    step.intent.banquet_action = Some(13);
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.time_of_day = 0.30;
                step.caption = "M92 三 · [汴京樊楼 · 中秋御宴] 东京天街三层樊楼前开席 · 尚食局冯提举御赐玄铁龙纹勺";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [110.5 + 1.8 * s, 2.85, 109.2 - 0.5 * s],
                    look_target: [110.9, 1.45, 102.5],
                    fov_deg: 46.0,
                });
            }
            14 => {
                step.caption = "M92 十四 · [F9 全境评审] 季节御宴食神大会 × 侠侣三杰协同 × 奇香宝匣 × 77/77 尺度终验";
                step.controller_badge = Some(
                    "[F9] Safe-Frame HUD · Song Banquet Tournament · Companion Synergy · F12 Tab 2 · AR7 77/77 · M92",
                );
            }
            15 => {
                step.caption =
                    "M92 终章 · 宋宴食神大会圆满落幕 · 侠侣斗味、御宴赐珍与二十四域全境共生";
            }
            _ => {}
        }
        step
    }

    /// M93 — Interactive `[M]` Worldview Map Coverage-Tier Filters, 12 Live Quest/Activity Jewel Pins,
    /// Dynamic Hero Circuit Tracking (`君`) & Direct 24-Region Fast-Travel (`舆图筛查 · 标信直达`).
    fn eval_world_map_quest_m93_showcase(&mut self, frame: u32, world: &SimWorld) -> ShowcaseStep {
        let mut step = self.eval_banquet_tournament_m92_showcase(frame, world);
        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m92_", "m93_");
        }
        self.anatomy_hud_override = None;
        let f = frame.min(899);
        let (beat, u) = tour_shot(f);
        let s = 0.25 * u + 0.75 * (u * u * (3.0 - 2.0 * u));

        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "舆 图 大 观 · 筛 查 标 信 · 驿 马 直 达",
                    "M93 INTERACTIVE WORLDVIEW ATLAS · COVERAGE TIER FILTERS · 12 QUEST PINS · DIRECT 24-REGION TRAVEL",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "山 河 舆 图 · 州 府 直 达 · 盛 世 长 卷",
                    "16/23 FULL 3D CIRCUITS · 24/24 PLAYABLE REGIONS · 89.3% COVERAGE · 12 LIVE QUEST PINS · M93",
                ));
            }
        }

        match beat {
            0 => {
                step.caption = "M93 序幕 · [舆图交互升级] 覆盖等级一键筛选 × 12九州活动标信 × 动态君印 × 24域驿马直达";
            }
            1 => {
                // Beat 1 (`m93_01.png` @ f=71): Wave 4 `南岳衡山 · 岳麓书院` — scenic departure hub before opening `[M]`!
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.world_map_view = None;
                step.intent.travel_region = if f == 38 {
                    Some(jianghu_world::WorldRegionId::HengshanYuelu as u8)
                } else {
                    None
                };
                step.time_of_day = 0.28;
                step.caption = "M93 一 · [荆湖南路 · 岳麓书院] 第四波边疆名胜实景巡游 · 准备展卷查览九州活动标信";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-406.8 + 4.8 * s, 14.0, 3_509.2 - 1.2 * s],
                    look_target: [-399.5, 13.0, 3_497.5],
                    fov_deg: 46.0,
                });
            }
            2 => {
                // Beat 2 (`m93_02.png` @ f=128): Live `[M]` Interactive Empire Atlas (MODAL_UI, non-CinemaScope)!
                // Hero pin `君` dynamically tracks `荆湖南 100%`, tier filter = `★精雕16路`, `[宴] 汴京樊楼御宴` selected!
                self.cinema_override = None;
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.world_map_view = Some((0.39, [-148.0, 2.0], 1));
                self.world_map_extras = Some((1, true, Some(1)));
                step.time_of_day = 0.28;
                step.caption = "M93 二 · [舆图大观 · 精雕筛查与活动标信] 君印实位荆湖南 · 筛选★精雕16路 · 选定[宴]汴京樊楼御宴一键直达";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-402.0, 14.0, 3_508.0],
                    look_target: [-399.5, 13.0, 3_497.5],
                    fov_deg: 46.0,
                });
            }
            3 => {
                // Beat 3 (`m93_03.png` @ f=186): Direct 1-click fast-travel from `[M]` straight into Bianjing Banquet!
                step.world_map_view = None;
                step.caption = "M93 三 · [驿马直赴 · 汴京樊楼御宴] 自舆图活动标信一键驰驿东京天街 · 御宴品评主案与奇香宝匣即刻迎宾";
            }
            4 => {
                // Beat 4 (`m93_04.png` @ f=244): Direct fast-travel into Wave 4 `夔州路 · 白帝瞿塘夔门`!
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.world_map_view = None;
                step.intent.travel_region = if f == 210 {
                    Some(jianghu_world::WorldRegionId::BaidiThreeGorges as u8)
                } else {
                    None
                };
                step.time_of_day = 0.26;
                step.caption = "M93 四 · [驿马直达 · 白帝瞿塘夔门] 跨越千里直抵长江三峡白帝古渡 · 锁江铁柱绞盘与川江木船实景";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-1_863.5 + 8.5 * s, 11.4, 2_647.5 + 1.5 * s],
                    look_target: [-1_845.5, 6.2, 2_674.0],
                    fov_deg: 49.0,
                });
            }
            14 => {
                step.caption = "M93 十四 · [F9 全境评审] 交互舆图筛查 × 12九州活动标信 × 动态君印 × 24域驿马直达终验";
                step.controller_badge = Some(
                    "[F9] Safe-Frame HUD · Interactive Worldview Map · Tier Filters · 12 Quest Pins · Direct 24-Region Travel · M93",
                );
            }
            15 => {
                step.caption = "M93 终章 · 舆图覆盖筛查、九州活动标信与二十四域驿马直达全面贯通";
            }
            _ => {}
        }
        step
    }

    /// M94 — Wave 5A Corridor City Graduations (`24 -> 27` Playable 3D Regions, `93.9%` Empire Coverage,
    /// `19/23` Full 3D Circuits, `AR7 80/80`) + Global EN-First / ZH-Auxiliary UI Localization Default!
    fn eval_wave5a_cities_m94_showcase(&mut self, frame: u32, world: &SimWorld) -> ShowcaseStep {
        let mut step = self.eval_world_map_quest_m93_showcase(frame, world);
        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m93_", "m94_");
        }
        self.anatomy_hud_override = None;
        let f = frame.min(899);
        let (beat, u) = tour_shot(f);
        let s = 0.25 * u + 0.75 * (u * u * (3.0 - 2.0 * u));

        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "JINGDEZHEN · YELLOW CRANE · WHITE DEER",
                    "M94 WAVE 5A · 19/23 FULL 3D · 27/27 REGIONS · 93.9% EMPIRE · AR7 80/80 · 景德御窑·黄鹤楼·白鹿洞",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "93.9% SONG EMPIRE · 27/27 REGIONS",
                    "19/23 FULL 3D CIRCUITS · EN-FIRST BILINGUAL UI · 15 QUEST PINS · AR7 80/80 · M94 · 万里大宋",
                ));
            }
        }

        match beat {
            0 => {
                step.caption = "M94 Opening · Wave 5A Cities (Jingdezhen Kilns · Wuchang Yellow Crane · Lushan White Deer) · 93.9% Empire · 二十七域实装";
            }
            1 => {
                // Beat 1 (`m94_01.png` @ f=71): R25 `Jingdezhen Imperial Kilns · 景德镇御窑` (`+3600, 4.6, +2400`)!
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.world_map_view = None;
                step.intent.travel_region = if f == 38 {
                    Some(jianghu_world::WorldRegionId::JingdezhenKiln as u8)
                } else {
                    None
                };
                step.time_of_day = 0.28;
                step.caption = "M94 Beat 1 · Jingdezhen Imperial Kilns (景德镇御窑) · Vaulted Brick Dragon-Kiln, Qingbai Celadon Rack & Chang River Wharf";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [3_593.5 + 7.5 * s, 9.2, 2_411.5 - 2.0 * s],
                    look_target: [3_600.5, 6.4, 2_397.0],
                    fov_deg: 48.0,
                });
            }
            2 => {
                // Beat 2 (`m94_02.png` @ f=128): R26 `Wuchang Yellow Crane Tower · 武昌黄鹤楼` (`-400, 8.4, +1750`)!
                // Restore clean 2.39:1 CinemaScope (base M93 beat 2 had `cinema_override = None` for modal atlas!)
                self.cinema_override = Some(CinemaScopeState {
                    active: true,
                    hud_clean: true,
                    dof_focal_override: None,
                    title_card: None,
                });
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.world_map_view = None;
                if f == 94 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::WuchangYellowCrane as u8);
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                } else if f == 95 {
                    step.teleport_mm = Some((-396_500, 1_753_500));
                    step.teleport_floor = Some(0);
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.time_of_day = 0.27;
                step.caption = "M94 Beat 2 · Wuchang Yellow Crane Tower (武昌黄鹤楼) · Chu Bronze Bell Pavilion, Pagoda Bluff & Yangtze-Han Confluence";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-407.5 + 8.0 * s, 13.0, 1_762.5 - 1.5 * s],
                    look_target: [-400.0, 10.6, 1_745.5],
                    fov_deg: 48.0,
                });
            }
            3 => {
                // Beat 3 (`m94_03.png` @ f=186): R27 `Lushan White Deer Academy · 庐山白鹿洞` (`+3400, 12.6, +4200`)!
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.world_map_view = None;
                step.intent.travel_region = if f == 152 {
                    Some(jianghu_world::WorldRegionId::LushanWhiteDeer as u8)
                } else {
                    None
                };
                step.time_of_day = 0.29;
                step.caption = "M94 Beat 3 · Lushan White Deer Academy (庐山白鹿洞书院) · Granite Gate, Lisheng Lecture Hall & Five-Old-Peaks Sanctuary";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [3_393.5 + 7.5 * s, 16.8, 4_215.5 - 2.0 * s],
                    look_target: [3_400.0, 14.8, 4_199.0],
                    fov_deg: 48.0,
                });
            }
            4 => {
                // Beat 4 (`m94_04.png` @ f=244): Live EN-First / ZH-Aux `[M]` Song Empire Atlas showing `93.9%` & `19/23` Full 3D!
                self.cinema_override = None;
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.world_map_view = Some((0.39, [-148.0, 2.0], 13));
                self.world_map_extras = Some((0, true, Some(12))); // All 23 circuits + 15 Quests + Jingdezhen Kilns selected!
                step.time_of_day = 0.29;
                step.caption = "M94 Beat 4 · Song SRTM Atlas (EN-First / 中文辅) · 93.9% Coverage · 19/23 Full 3D · 27/27 Regions · 15 Quest Pins";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [3_398.0, 16.8, 4_213.0],
                    look_target: [3_400.0, 14.8, 4_199.0],
                    fov_deg: 48.0,
                });
            }
            14 => {
                step.caption = "M94 Beat 14 · [F9] Safe-Frame HUD (EN-First / 中文辅) · 19/23 Full 3D (93.9%) · 27/27 Regions · AR7 80/80";
                step.controller_badge = Some(
                    "[F9] Safe-Frame HUD · Wave 5A (Jingdezhen/Wuchang/Lushan) · 27/27 Regions · 93.9% Atlas · AR7 80/80 · M94",
                );
            }
            15 => {
                step.caption = "M94 Finale · Jingdezhen, Wuchang & Lushan Graduated · 93.9% Song Empire Coverage · 景德黄鹤白鹿全量实装";
            }
            _ => {}
        }
        step
    }

    /// M95 — Dynamic Imperial Bounty, Merchant Guild & Maritime Commission Board (`御榜悬赏 · 行商海舶委任榜`):
    /// Showcases sculpted Imperial Bounty Notice Boards & Merchant Guild Scale Desks (`AR7 82/82`),
    /// live deterministic contract accept -> field progress -> purse claim -> warrant rotation,
    /// live `F12` Tab 2 Bounty Telemetry, Bianjing Imperial Avenue Outpost & EN-first `[M]` Atlas!
    fn eval_bounty_board_m95_showcase(&mut self, frame: u32, world: &SimWorld) -> ShowcaseStep {
        let mut step = self.eval_wave5a_cities_m94_showcase(frame, world);
        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m94_", "m95_");
        }
        let f = frame.min(899);
        let (beat, u) = tour_shot(f);
        let s = 0.25 * u + 0.75 * (u * u * (3.0 - 2.0 * u));

        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "IMPERIAL BOUNTY · MERCHANT GUILD BOARD",
                    "M95 · 4 CONTRACT ARCHETYPES · DETERMINISTIC ROTATION · F12 TELEMETRY · AR7 82/82 · 御榜悬赏",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "GUILD CHARTERS · PURSE & STANDING LIVE",
                    "QINGHE & BIANJING BOUNTY PLAZAS · 27/27 REGIONS · 93.9% EMPIRE · AR7 82/82 · M95 · 行商委任",
                ));
            }
        }

        self.anatomy_hud_override = if beat == 2 { Some((1, 0)) } else { None };

        match beat {
            0 => {
                step.caption = "M95 Opening · Imperial Bounty & Merchant Guild Commission Board (御榜悬赏 · 行商海舶委任榜) · AR7 82/82";
            }
            1 => {
                // Beat 1 (`m95_01.png` @ f=71): Qinghe East Promenade Imperial Bounty Notice Board & Guild Scale Desk!
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.world_map_view = None;
                if f == 38 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::QingheTown as u8);
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                } else if f == 39 {
                    step.teleport_mm = Some((15_830, 9_515));
                    step.teleport_floor = Some(0);
                    step.intent.bounty_action = Some(0); // Accept Grand Canal Escort!
                } else if f == 56 {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                    step.intent.bounty_action = Some(10); // Progress 1/2
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.time_of_day = 0.28;
                step.caption = "M95 Beat 1 · Qinghe Imperial Bounty Plaza (清河皇榜坊) · Roofed Proclamation Board, Brass Balance Scale Desk & Live Warrant Seal";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [10.86 + 0.72 * s, 2.51, 6.85 - 0.18 * s],
                    look_target: [13.57, 1.33, 10.55],
                    fov_deg: 47.0,
                });
            }
            2 => {
                // Beat 2 (`m95_02.png` @ f=128): Complete & Claim Contract #0 + Rotate Fresh Warrant + Live `F12` Tab 2 HUD!
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.world_map_view = None;
                step.intent.bounty_action = match f {
                    102 => Some(10), // Progress 2/2 -> ReadyToClaim
                    112 => Some(20), // Claim Purse Wen & Guild Reputation + Rotate Warrant!
                    120 => Some(3),  // Accept Maritime Silk Charter!
                    _ => None,
                };
                step.time_of_day = 0.29;
                step.caption = "M95 Beat 2 · [F12] Live Bounty Telemetry (御榜实测) · Purse Claimed, Guild Standing Raised & Fresh Imperial Warrant Rotated";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [21.8 - 0.6 * s, 2.60, 8.4 + 0.15 * s],
                    look_target: [16.5, 1.38, 7.6],
                    fov_deg: 47.0,
                });
            }
            3 => {
                // Beat 3 (`m95_03.png` @ f=186): Bianjing Imperial Boulevard South Commission Outpost framing Fanlou behind!
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.world_map_view = None;
                if f == 152 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::BianjingMetro as u8);
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                } else if f == 153 {
                    step.teleport_mm = Some((110_400, 112_200));
                    step.teleport_floor = Some(0);
                    step.intent.bounty_action = Some(13); // Progress Maritime Charter 1/2
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.time_of_day = 0.30;
                step.caption = "M95 Beat 3 · Bianjing Imperial Avenue Commission Outpost (汴京市舶委任案) · Framing Fanlou Pavilion & Imperial Archway";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [110.0 + 1.2 * s, 2.55, 115.6 - 0.4 * s],
                    look_target: [110.4, 1.45, 109.2],
                    fov_deg: 46.0,
                });
            }
            4 => {
                // Beat 4 (`m95_04.png` @ f=244): Live EN-First `[M]` Song SRTM Atlas showing `AR7 82/82` + `Bounties 1`!
                self.cinema_override = None;
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.world_map_view = Some((0.39, [-148.0, 2.0], 1));
                self.world_map_extras = Some((0, true, Some(12)));
                step.time_of_day = 0.30;
                step.caption = "M95 Beat 4 · Song SRTM Atlas (舆图大观) · Live Completed Bounties Counter, AR7 82/82 & 93.9% Coverage Across 27 Regions";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [110.0, 2.50, 115.0],
                    look_target: [109.7, 1.45, 109.2],
                    fov_deg: 46.0,
                });
            }
            14 => {
                step.caption = "M95 Beat 14 · [F9] Safe-Frame HUD · Imperial Bounty Board × Merchant Guild Scale Desk × F12 Telemetry × AR7 82/82";
                step.controller_badge = Some(
                    "[F9] Safe-Frame HUD · M95 Imperial Bounty Board · 4 Contract Archetypes · F12 Tab 2 · AR7 82/82",
                );
            }
            15 => {
                step.caption = "M95 Finale · Imperial Bounty & Merchant Guild Commission Board Live Across Song Empire · 御榜悬赏全量实装";
            }
            _ => {}
        }
        step
    }

    /// M96 — Wave 5B Final Graduation (`100.0%` 23/23 Song Circuits Handcrafted 3D · `31/31` Playable Regions · `AR7 86/86` · `19` Quest Pins!):
    /// Showcases the final 4 graduated Song cities — **Bianhe Grand Canal Lock**, **Cangzhou Imperial Salt Granary**,
    /// **Luzhou Tea-Horse Imperial Post**, and **Zigong Zhuotong Bamboo Salt Well** — under strict `<= 3/3` GPU LRU
    /// residency streaming, culminating in the historic `100.0%` EN-First `[M]` Song SRTM Worldview Atlas!
    fn eval_wave5b_empire_m96_showcase(&mut self, frame: u32, world: &SimWorld) -> ShowcaseStep {
        let mut step = self.eval_bounty_board_m95_showcase(frame, world);
        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m95_", "m96_");
        }
        let f = frame.min(899);
        let (beat, u) = tour_shot(f);
        let s = 0.25 * u + 0.75 * (u * u * (3.0 - 2.0 * u));

        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "100.0% SONG EMPIRE · ALL 23 CIRCUITS 3D",
                    "M96 WAVE 5B · BIANHE · CANGZHOU · LUZHOU · ZIGONG · 31/31 REGIONS · AR7 86/86 · 万里大宋全境实装",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "23/23 FULL 3D · 31/31 PLAYABLE REGIONS",
                    "100.0% NORTHERN SONG EMPIRE · 18/18 SCULPTED PACKS · 19 QUEST PINS · AR7 86/86 · M96 · 锦绣大宋",
                ));
            }
        }

        // Clear inherited M95 F12 Tab 2 override across all M96 beats
        self.anatomy_hud_override = None;

        match beat {
            0 => {
                step.caption = "M96 Opening · Wave 5B Final Graduation (Bianhe Canal Lock · Cangzhou Salt Granary · Luzhou Tea Post · Zigong Salt Well) · 100.0% Empire";
            }
            1 => {
                // Beat 1 (`m96_01.png` @ f=71): R28 `Bianhe Grand Canal Lock · 汴河运河大闸` (`+1450, 2.4, -1600`)!
                self.cinema_override = Some(CinemaScopeState {
                    active: true,
                    hud_clean: true,
                    dof_focal_override: None,
                    title_card: None,
                });
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.world_map_view = None;
                self.world_map_extras = None;
                if f == 38 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::BianheCanalLock as u8);
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                } else if f == 39 {
                    step.teleport_mm = Some((1_454_000, -1_594_000));
                    step.teleport_floor = Some(0);
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.time_of_day = 0.28;
                step.caption = "M96 Beat 1 · Bianhe Grand Canal Lock (汴河运河大闸 · 京东西路) · Double Pound-Lock Sluice, Timber Winch & Imperial Grain Barges";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_443.5 + 7.5 * s, 6.8, -1_587.0 - 1.5 * s],
                    look_target: [1_450.0, 4.4, -1_605.0],
                    fov_deg: 48.0,
                });
            }
            2 => {
                // Beat 2 (`m96_02.png` @ f=128): R29 `Cangzhou Imperial Salt Granary · 沧州御河盐仓` (`+1550, 3.2, -3750`)!
                self.cinema_override = Some(CinemaScopeState {
                    active: true,
                    hud_clean: true,
                    dof_focal_override: None,
                    title_card: None,
                });
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.world_map_view = None;
                self.world_map_extras = None;
                if f == 94 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::CangzhouSaltGranary as u8);
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                } else if f == 95 {
                    step.teleport_mm = Some((1_553_500, -3_744_500));
                    step.teleport_floor = Some(0);
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.time_of_day = 0.28;
                step.caption = "M96 Beat 2 · Cangzhou Imperial Salt Granary (沧州御河盐仓 · 河北东路) · Salt Watchtower, Customs Scale Desk & Imperial River Wharf";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_543.5 + 7.5 * s, 7.6, -3_737.0 - 1.5 * s],
                    look_target: [1_550.2, 5.2, -3_755.0],
                    fov_deg: 48.0,
                });
            }
            3 => {
                // Beat 3 (`m96_03.png` @ f=186): R30 `Luzhou Tea-Horse Imperial Post · 庐州茶马驿城` (`+4100, 5.4, +500`)!
                self.cinema_override = Some(CinemaScopeState {
                    active: true,
                    hud_clean: true,
                    dof_focal_override: None,
                    title_card: None,
                });
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.world_map_view = None;
                self.world_map_extras = None;
                if f == 152 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::LuzhouTeaPost as u8);
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                } else if f == 153 {
                    step.teleport_mm = Some((4_104_000, 507_500));
                    step.teleport_floor = Some(0);
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.time_of_day = 0.29;
                step.caption = "M96 Beat 3 · Luzhou Tea-Horse Imperial Post (庐州茶马驿城 · 淮南西路) · Imperial Relay Archway, Lu'an Tea Pavilion & Courier Hall";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [4_093.5 + 7.5 * s, 9.6, 515.0 - 2.0 * s],
                    look_target: [4_100.0, 7.5, 498.0],
                    fov_deg: 48.0,
                });
            }
            4 => {
                // Beat 4 (`m96_04.png` @ f=244): R31 `Zigong Zhuotong Bamboo Salt Well · 自贡卓筒盐井` (`-3400, 7.6, +3600`)!
                self.cinema_override = Some(CinemaScopeState {
                    active: true,
                    hud_clean: true,
                    dof_focal_override: None,
                    title_card: None,
                });
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.world_map_view = None;
                self.world_map_extras = None;
                if f == 210 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::ZigongSaltWell as u8);
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                } else if f == 211 {
                    step.teleport_mm = Some((-3_396_000, 3_606_000));
                    step.teleport_floor = Some(0);
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.time_of_day = 0.29;
                step.caption = "M96 Beat 4 · Zigong Zhuotong Bamboo Salt Well (自贡卓筒盐井 · 梓州路) · Deep-Drilled Bamboo Derrick, Brine Kilns & Shu Karst Valley";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-3_407.0 + 7.5 * s, 11.8, 3_613.5 - 2.0 * s],
                    look_target: [-3_400.5, 9.7, 3_596.5],
                    fov_deg: 48.0,
                });
            }
            5 => {
                // Beat 5 (`m96_05.png` @ f=301): Live EN-First `[M]` Song SRTM Empire Atlas — HISTORIC `100.0%` 23/23 FULL 3D!
                self.cinema_override = None;
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.world_map_view = Some((0.39, [-148.0, 2.0], 19));
                self.world_map_extras = Some((0, true, Some(18))); // All 23 Full 3D + 19 Quests + Zigong Salt Well selected!
                step.time_of_day = 0.29;
                step.caption = "M96 Beat 5 · Song SRTM Atlas (100.0% · 舆图大观) · All 23/23 Circuits Handcrafted 3D · 31/31 Regions · 19 Quest Pins · AR7 86/86";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-3_402.0, 11.8, 3_611.5],
                    look_target: [-3_400.5, 9.7, 3_596.5],
                    fov_deg: 48.0,
                });
            }
            14 => {
                step.caption = "M96 Beat 14 · [F9] Safe-Frame HUD · 100.0% Song Empire (23/23 Full 3D · 31/31 Regions · AR7 86/86 · 19 Quests)";
                step.controller_badge = Some(
                    "[F9] Safe-Frame HUD · M96 100.0% Song Empire · 23/23 Full 3D · 31/31 Regions · AR7 86/86",
                );
            }
            15 => {
                step.caption = "M96 Finale · 100.0% Northern Song Empire Graduated — All 23 Circuits & 31 Playable Regions Live · 万里大宋全境实装";
            }
            _ => {}
        }
        step
    }

    /// M97 — Unified Dual View-Mode Setting (`Default Project Zomboid Isometric Cutaway` vs.
    /// `ArchViz Dev / Maintenance / Showcase Perspective [F10]`) + Report-70 Gap-Aware Completion Ledger:
    ///   - Beat 1 (`m97_01.png`): Default `PlayIsometric` inside Qinghe Winehouse (seamless cutaway + `ISO Play [F10]` pill).
    ///   - Beat 2 (`m97_02.png`): Instant `[F10]` switch to `ArchVizDev` at the EXACT same interior (enclosed ceilings + ArchViz inspection card + `ARCHVIZ Dev [F10]` pill).
    ///   - Beat 3 (`m97_03.png`): `ArchVizDev` + `[F12]` Tab 5 (`Progress & Gaps · 进度与缺口`) displaying the live 8-pillar Report-70 completion & gap ledger!
    ///   - Beat 4 (`m97_04.png`): Honest Dual-% `[M]` Song SRTM Worldview Atlas (driven by `UnifiedProgressSnapshot` SSOT)!
    fn eval_dual_view_gap_eval_m97_showcase(
        &mut self,
        frame: u32,
        world: &SimWorld,
    ) -> ShowcaseStep {
        let mut step = self.eval_wave5b_empire_m96_showcase(frame, world);
        if let Some(ref mut name) = step.keyframe_name {
            *name = name.replace("m96_", "m97_");
        }
        let f = frame.min(899);
        let (beat, u) = tour_shot(f);
        let s = 0.25 * u + 0.75 * (u * u * (3.0 - 2.0 * u));

        if let Some(ref mut c) = self.cinema_override {
            if beat == 0 {
                c.title_card = Some((
                    "DUAL VIEW MODES · REPORT-70 GAP LEDGER",
                    "M97 · DEFAULT ISO CUTAWAY vs ARCHVIZ DEV [F10] · HONEST COMPLETION % & GAP AUDIT · 双视角与缺口评估",
                ));
            } else if beat == 15 {
                c.title_card = Some((
                    "ISO PLAY · ARCHVIZ DEV · HONEST METRICS",
                    m97_finale_subtitle(),
                ));
            }
        }

        self.anatomy_hud_override = if beat == 3 { Some((4, 0)) } else { None };

        match beat {
            0 => {
                step.caption = "M97 Opening · Unified Dual View-Mode (Project Zomboid Isometric Default vs ArchViz Dev [F10]) + Report-70 Gap-Aware Ledger";
            }
            1 => {
                // Beat 1 (`m97_01.png` @ f=71): DEFAULT Mode 1 — Original Project Zomboid Isometric Cutaway View!
                // Full 16:9 gameplay HUD inside peaceful `六扇门巡亭` (Six Doors Patrol Hall, 20.5 m clear of bandit aggro) showing 3-zone cutaway + `ISO Play [F10]` pill!
                self.cinema_override = None;
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.world_map_view = None;
                self.world_map_extras = None;
                step.archviz_mode = false;
                step.archviz_pose = None; // Strictly `CameraMode::IsometricOrtho`!
                step.target_zoom = 1.02;
                step.target_orbit_rad = 0.0;
                if f == 38 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::QingheTown as u8);
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                } else if f == 39 {
                    step.teleport_mm = Some((15_800, -5_600));
                    step.teleport_floor = Some(0);
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.time_of_day = 0.28;
                step.caption = "M97 Beat 1 · Mode 1 (Default): Project Zomboid ISO Cutaway [ISO Play · 等距实战]";
            }
            2 => {
                // Beat 2 (`m97_02.png` @ f=128): Mode 2 — `[F10]` ArchViz Dev / Maintenance / Showcase View at the EXACT same Six Doors Patrol Hall!
                // Full enclosed ceilings (`ArchVizCeiling`), live ArchViz Inspection + Report-70 Gap card, and cyan `ARCHVIZ Dev [F10]` pill!
                self.cinema_override = None;
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.world_map_view = None;
                self.world_map_extras = None;
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.archviz_mode = true;
                step.time_of_day = 0.28;
                step.caption =
                    "M97 Beat 2 · Mode 2 [F10]: ArchViz Dev View [ARCHVIZ Dev · 建筑检视]";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [11.55 + 0.45 * s, 1.92, -5.55],
                    look_target: [15.8, 1.38, -3.2],
                    fov_deg: 58.0,
                });
            }
            3 => {
                // Beat 3 (`m97_03.png` @ f=186): ArchViz Dev + `[F12]` Tab 5 (`5 Gaps & % · 进度与缺口`) over sunlit Qinghe Plaza!
                self.cinema_override = Some(CinemaScopeState {
                    active: true,
                    hud_clean: true,
                    dof_focal_override: None,
                    title_card: None,
                });
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.world_map_view = None;
                self.world_map_extras = None;
                step.archviz_mode = false;
                if f == 152 {
                    step.teleport_mm = Some((18_600, 8_600));
                    step.teleport_floor = Some(0);
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.time_of_day = 0.28;
                step.caption = m97_beat3_caption();
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [22.0 - 0.8 * s, 2.55, 8.2],
                    look_target: [16.5, 1.38, 7.8],
                    fov_deg: 47.0,
                });
            }
            4 => {
                // Beat 4 (`m97_04.png` @ f=244): Honest Dual-% `[M]` Song SRTM Worldview Atlas (UnifiedProgressSnapshot SSOT)!
                self.cinema_override = None;
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.teleport_mm = None;
                step.teleport_floor = None;
                step.archviz_mode = false;
                step.world_map_view = Some((0.39, [-148.0, 2.0], 19));
                self.world_map_extras = Some((0, true, Some(18)));
                step.time_of_day = 0.28;
                step.caption = m97_beat4_caption();
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [21.5, 2.55, 8.2],
                    look_target: [16.5, 1.38, 7.8],
                    fov_deg: 47.0,
                });
            }
            5 => {
                // Beat 5 (`m97_05.png` @ f=301): Return to sunlit 2.39:1 CinemaScope in Zigong Salt Well so M96's Beat 5 modal doesn't double-show the Atlas!
                self.cinema_override = Some(CinemaScopeState {
                    active: true,
                    hud_clean: true,
                    dof_focal_override: None,
                    title_card: None,
                });
                step.intent = PlayerIntent::default();
                step.intent.set_weather = Some(0);
                step.world_map_view = None;
                self.world_map_extras = None;
                step.archviz_mode = false;
                if f == 268 {
                    step.intent.travel_region =
                        Some(jianghu_world::WorldRegionId::ZigongSaltWell as u8);
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                } else if f == 269 {
                    step.teleport_mm = Some((-3_396_000, 3_606_000));
                    step.teleport_floor = Some(0);
                } else {
                    step.teleport_mm = None;
                    step.teleport_floor = None;
                }
                step.time_of_day = 0.29;
                step.caption = "M97 Beat 5 · ArchViz Showcase Tour · Zigong Zhuotong Bamboo Salt Well (自贡卓筒盐井) · Clean 2.39:1 CinemaScope Inspection";
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [-3_407.0 + 7.5 * s, 11.8, 3_613.5 - 2.0 * s],
                    look_target: [-3_400.5, 9.7, 3_596.5],
                    fov_deg: 48.0,
                });
            }
            13 => {
                // Close-midground golden-dusk framing over Su Causeway, TeaBooth lanterns,
                // Chabaixi performers, Stone Arch Bridge & lotus skiffs (clear of banner poles & horizon fog).
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_859.0 - 1.8 * s, 4.75, 2_216.8 - 0.5 * s],
                    look_target: [1_851.8, 1.55, 2_206.8],
                    fov_deg: 45.0,
                });
            }
            14 => {
                step.caption =
                    "M97 Beat 14 · [F9] Safe-Frame HUD · Dual View [F10] & Report-70 Ledger";
                step.controller_badge = Some(m97_beat14_badge());
                step.archviz_pose = Some(ArchVizPose {
                    eye_pos: [1_860.4 - 2.4 * s, 6.05, 2_217.6 - 0.5 * s],
                    look_target: [1_852.4, 1.50, 2_206.8],
                    fov_deg: 45.0,
                });
            }
            15 => {
                step.caption = "M97 Finale · Default Isometric Play vs ArchViz Dev [F10] + Report-70 Honest Gap Metrics Live · 双视角与诚实缺口评估";
            }
            _ => {}
        }
        step
    }

    /// Dedicated 1080p snapshot of the `[M]` Song Empire Worldview Map with dual honest metrics
    /// sourced directly from `UnifiedProgressSnapshot::canonical()` (SSOT, zero hardcoded percentages).
    fn eval_world_map_coverage_shot(&mut self, frame: u32) -> ShowcaseStep {
        self.world_map_extras = Some((0, true, Some(18))); // All 23 Full 3D circuits + 19 Quest Pins + Wave 5B Zigong Salt Well selected
        let mut step = ShowcaseStep {
            intent: PlayerIntent::default(),
            caption: world_map_shot_caption(),
            target_zoom: 1.24,
            target_orbit_rad: 0.0,
            time_of_day: 0.28,
            day_number: 1,
            camera_focus_override: None,
            teleport_mm: None,
            teleport_floor: None,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage: false,
            world_map_view: Some((0.39, [-148.0, 2.0], 19)),
            keyframe_name: if frame == 8 {
                Some("world_map_coverage.png".to_owned())
            } else {
                None
            },
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target: false,
            cg_plate: None,
            controller_badge: None,
            archviz_pose: None,
        };
        step.intent.set_weather = Some(0);
        step
    }

    /// T6 — 60-Second (`1,800` frames @ `30 fps`) Continuous Real-`PlayerIntent` Exploration Tour
    /// (`--long-exploration-tour`) spanning 6 cohesive segments and 18 exact keyframes (`tour_01..18.png`):
    ///   1. `f 0..300` (10s): Qinghe street walking -> walk inside cutaway `清河酒楼` -> exit & cross Hongqiao arch bridge.
    ///   2. `f 300..690` (13s): Mount warhorse `[R]` -> gallop Qinghe Open Road past `杏花桑麻村`, `十里茶棚`, rolling
    ///      trade coaches, `翠溪石桥` (`290 mm` deck) -> overland arrival in `姑苏桃花坞`.
    ///   3. `f 690..1110` (14s): Waypost to `LinanWestLake` -> walk West Pier -> `[V]` board painted skiff ->
    ///      cruise West Lake -> disembark & cross `20.9 m` Su Causeway arched bridge.
    ///   4. `f 1110..1410` (10s): Stream `JingdezhenKiln` -> walk through M102 flagship cutaway interior -> observe live convoy.
    ///   5. `f 1410..1650` (8s): Discover & descend M106 secret underground crypt -> explore vaulted chambers -> exit to daylight.
    ///   6. `f 1650..1800` (5s): `[F10]` ArchViz perspective depth sweep -> `[M]` Song Empire World Map finale.
    #[allow(clippy::too_many_lines)]
    fn eval_long_exploration_odyssey(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        use jianghu_sim::{festivals::WestPier, sim::OuterBossCryptIntent};
        use jianghu_world::{
            WorldRegionId, build_macro_city_interior, linan as lake,
            secret_crypt_entrance_for_region,
        };

        let keyframe_name = capture_schedule::TOUR.keyframe(f);

        let mut intent = PlayerIntent::default();
        let mut sim_speed_mult: u8 = 1;
        let mut zoom: f32 = 1.04;
        let mut orbit: f32 = 0.0;
        let time_of_day: f32;
        let mut world_map_view: Option<(f32, [f32; 2], usize)> = None;
        let mut archviz_pose: Option<ArchVizPose> = None;
        let caption: &'static str;

        if f == 0 {
            intent.set_weather = Some(0);
        }

        // Real-PlayerIntent stick steering with gentle crowd sidestepping inside Qinghe's
        // `in_traffic_corridor` (`z in [-2_200, 12_000]`) so the hero glides past patrons & companions.
        let steer_clear = |w: &SimWorld, tx: i32, tz: i32| -> (i16, i16) {
            if w.player.z_mm < -2_200 || w.player.z_mm > 12_000 {
                return steer_full(w, tx, tz);
            }
            let dx = f64::from(tx - w.player.x_mm);
            let dz = f64::from(tz - w.player.z_mm);
            let dist = dx.hypot(dz);
            if dist < 240.0 {
                return (0, 0);
            }
            let mut ux = dx / dist;
            let mut uz = dz / dist;
            let mut push_x = 0.0f64;
            let mut push_z = 0.0f64;
            let mut repel = |ox: i32, oz: i32| {
                let rx = f64::from(w.player.x_mm - ox);
                let rz = f64::from(w.player.z_mm - oz);
                let d = rx.hypot(rz);
                if d > 1.0 && d < 1_450.0 {
                    let ahead = -(rx * ux + rz * uz) / d;
                    if ahead > -0.05 {
                        let weight = ((1_450.0 - d) / 1_450.0) * 1.85;
                        let tx_side = -uz;
                        let tz_side = ux;
                        push_x += (rx / d + tx_side * 1.05) * weight;
                        push_z += (rz / d + tz_side * 1.05) * weight;
                    }
                }
            };
            for i in 0..w.agents.tier0_count {
                if w.agents.ai_state[i] != jianghu_sim::AI_DEAD {
                    repel(w.agents.rel_x_mm[i], w.agents.rel_z_mm[i]);
                }
            }
            for m in &w.companion_squad.members {
                if m.recruited {
                    repel(m.x_mm, m.z_mm);
                }
            }
            ux += push_x;
            uz += push_z;
            let n = ux.hypot(uz).max(1e-6);
            (
                ((ux / n) * 1000.0).clamp(-1000.0, 1000.0) as i16,
                ((uz / n) * 1000.0).clamp(-1000.0, 1000.0) as i16,
            )
        };

        if f < 300 {
            // Segment 1 (`f 0..300`): Qinghe Street -> Walk-In Cutaway Tavern (`清河酒楼`) -> Hongqiao Arch Bridge
            time_of_day = 0.14 + (f as f32 / 300.0) * 0.06;
            if f < 58 {
                caption = "一 · 清河长街 · 步赴清河酒楼门前";
                zoom = 1.06;
                let (mx, mz) = steer_clear(w, -4_100, 1_800);
                intent.move_x = mx;
                intent.move_z = mz;
            } else if f < 175 {
                caption = "一 · 清河酒楼 · 剖面入室暖光与雅座器物";
                zoom = 0.94;
                // Enter dead-center down the unobstructed 3.6 m grand aisle (`x = -4_100`,
                // clear of walls at `-6_200`/`-2_600` & westbound patrons at `-5.4 m`), then
                // shift onto the wide-open eastern exit lane (`x = -3_600`) clear of indoor
                // patrons (`-4.8 m`) and trailing companions!
                let target = if f < 118 {
                    (-4_100, -3_200)
                } else {
                    (-3_600, -2_600)
                };
                if !w.player.is_indoors && f >= 60 && (f - 60).is_multiple_of(12) {
                    intent.dash_pressed = true;
                }
                if dist_mm(w, target.0, target.1) > 560 {
                    let (mx, mz) = steer_clear(w, target.0, target.1);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
            } else {
                caption = "一 · 清河虹桥 · 出楼跨虹桥远眺运河";
                zoom = 1.08;
                // Under W15-1's authentic `<= 2.4 m/s` indoor/doorway pace moderation & `-22%`
                // uphill bridge grade, run `2x` sim pacing (`<= 0.40 m/frame << 1.50 m`) on the
                // tavern-to-Hongqiao leg so `tour_03` (`f=265`) crests Hongqiao arch cleanly and
                // `tour_06` (`f=520`) lands dead-center on Creek Stone Bridge deck!
                if f < 296 {
                    sim_speed_mult = 2;
                }
                // Exit cleanly through the center doorway lane (`x = -4_400`, clear of west stone lion at `-5.1, 2.6 m`) -> Hongqiao arch (`x = -4_400`).
                // Inside `B00` (`z < 600`), use `steer_clear` aimed at the wide-open eastern half of the
                // doorway (`-3_700, 1_400`) to glide past indoor patrons, while clamping against any west
                // push behind the `-6_200` south wall jamb!
                let (mx, mz) = if w.player.z_mm < 600 {
                    let (mut smx, mut smz) = steer_clear(w, -3_700, 1_400);
                    if w.player.x_mm < -5_100 && smx < 450 {
                        smx = 650;
                        smz = smz.clamp(-300, 750);
                    }
                    (smx, smz)
                } else {
                    let target = if w.player.z_mm < 2_200 {
                        (-4_400, 4_200)
                    } else if w.player.z_mm < 11_000 {
                        (-4_400, 12_200)
                    } else if w.player.z_mm < 16_000 {
                        (-4_400, 16_800)
                    } else {
                        (-4_400, 22_800)
                    };
                    if dist_mm(w, target.0, target.1) > 450 {
                        steer_clear(w, target.0, target.1)
                    } else {
                        (0, 0)
                    }
                };
                intent.move_x = mx;
                intent.move_z = mz;
            }
        } else if f < 690 {
            // Segment 2 (`f 300..690`): Mount Warhorse `[R]` -> 1x Real-Time Open Road Gallop (`杏花村`/`十里茶棚`/`翠溪石桥`) -> `姑苏桃花坞`
            time_of_day = 0.20 + ((f - 300) as f32 / 390.0) * 0.10;
            zoom = 1.06;
            if f < 333 {
                caption = "二 · 策马南行 · 跨虹桥登乌骓战马";
                if w.player.mounted_horse_idx.is_none() {
                    // Route south around the Qinghe South Bank `TeaKettleStove` (`-8.6, 22.8 m`)
                    // before approaching the tethered warhorse at `(-9_800, 24_200)`.
                    let wp = if w.player.z_mm < 25_600 && w.player.x_mm > -8_800 {
                        (-5_400, 26_400)
                    } else {
                        (-9_800, 24_200)
                    };
                    if dist_mm(w, -9_800, 24_200) > 1_950 {
                        sim_speed_mult = 2;
                        let (mx, mz) = steer_clear(w, wp.0, wp.1);
                        intent.move_x = mx;
                        intent.move_z = mz;
                    } else if f.is_multiple_of(2) {
                        intent.toggle_mount = true;
                    }
                }
            } else {
                if w.player.mounted_horse_idx.is_none() && f < 680 && f.is_multiple_of(4) {
                    intent.toggle_mount = true;
                }
                // Position-guided highway waypoints sweeping cleanly west around the South Post-Station Inn
                // (`x in [-6_800, 5_600], z in [62_200, 73_000]`) past `杏花桑麻村`, then across `翠溪石桥` to `姑苏桃花坞`!
                let (wx, wz, seg_cap) = if w.player.z_mm < 52_000 {
                    (-4_800, 54_000, "二 · 官道疾驰 · 商队镖车与青州关厢")
                } else if w.player.z_mm < 60_500 && w.player.x_mm > -8_000 {
                    (-8_600, 60_500, "二 · 杏花桑麻村 · 绕过南驿客栈策马南下")
                } else if w.player.z_mm < 75_500 {
                    (-8_600, 76_500, "二 · 杏花桑麻村 · 官道商旅策马南下")
                } else if w.player.z_mm < 87_000 {
                    (0, 88_000, "二 · 十里长亭茶棚 · 驰过驿亭商车")
                } else if w.player.z_mm < 103_000 {
                    (0, 104_000, "二 · 翠溪石桥 · 铁蹄稳踏桥面坡度")
                } else if w.player.z_mm < 123_500 {
                    (0, 124_500, "二 · 青州官道南段 · 策马沿驰道直赴姑苏")
                } else if w.player.z_mm < 128_000 && w.player.x_mm > -15_000 {
                    (-16_000, 126_500, "二 · 姑苏桃花坞 · 策马入城绕行醉仙楼广场")
                } else if w.player.z_mm < 153_000 {
                    (-16_000, 155_000, "二 · 姑苏桃花坞 · 驰过醉仙楼西廊石阶")
                } else {
                    (0, 158_000, "二 · 姑苏桃花坞 · 陆路直抵醉仙楼前广场")
                };
                caption = seg_cap;
                // Natural 1x real-time 11.7 m/s warhorse gallop lands tour_04..07 squarely at Qinghe Gate,
                // Xinghua/Tea Shed, Creek Stone Bridge (z=95m), and Suzhou Peach Terrace!
                if f == 688 && w.player.mounted_horse_idx.is_some() {
                    intent.toggle_mount = true;
                } else if dist_mm(w, wx, wz) > 600 {
                    let (mx, mz) = steer_clear(w, wx, wz);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
            }
        } else if f < 1110 {
            // Segment 3 (`f 690..1110`): West Lake Pier Boarding -> Skiff Cruise -> 20.9 m Su Causeway Arched Bridge
            time_of_day = 0.36 + ((f - 690) as f32 / 420.0) * 0.08;
            zoom = 1.08;
            let sf = f - 690;
            let sailed = w.festivals.boat_ride.rides_completed > 0;
            if sf == 0 {
                caption = "三 · 临安西湖 · 驿抵苏堤西码头";
                intent.travel_region = Some(WorldRegionId::LinanWestLake as u8);
            } else if !sailed && !w.festivals.west_pier.engaged() {
                if w.player.x_mm > lake::PIER_X + 700 {
                    caption = "三 · 苏堤西渡 · 步上木栈码头近画舫";
                    intent.move_x = -1_000;
                    if sf > 4 && sf < 58 {
                        sim_speed_mult = 2;
                    }
                } else {
                    caption = "三 · 登船解缆 · 步入西湖画舫";
                    intent.interact_pressed = true;
                }
            } else if w.festivals.west_pier.engaged() {
                let on_boat = w.festivals.boat_ride.boarded_boat_idx.is_some();
                caption = if on_boat {
                    "三 · 西湖画舫 · 荡舟湖心水声拍岸"
                } else {
                    "三 · 苏堤西渡 · 登舟返泊栈桥收展"
                };
                if let WestPier::Sailing {
                    elapsed,
                    return_requested,
                } = w.festivals.west_pier
                {
                    // Book return berth promptly once sailing so the full circuit docks smoothly before f=1015
                    if !return_requested && elapsed >= 20 {
                        intent.interact_pressed = true;
                    }
                    // Gentle steering stick intent during mid-lake cruise (drives WASD skiff steering once merged)
                    if (145..245).contains(&sf) {
                        intent.move_x = 320;
                        intent.move_z = -240;
                    }
                }
                let near_key = (60..=80).contains(&sf)
                    || (195..=215).contains(&sf)
                    || (286..=305).contains(&sf);
                if !near_key {
                    sim_speed_mult = if sf >= 216 { 4 } else { 2 };
                }
            } else {
                caption = "三 · 苏堤长虹石拱桥 · 登桥俯瞰雷峰夕照";
                // Walk east back to Su Causeway spine (`lake::X`), then north onto the 20.9 m arched bridge (`lake::ARCH`)
                let near_key = (384..=406).contains(&sf);
                if w.player.x_mm < lake::X - 180 {
                    let ux = 1.0_f64;
                    let mut uz = 0.0_f64;
                    // Gently sidestep any disembarking companion or Su Causeway pedestrian blocking `+X`.
                    let mut dodge_lake = |ox: i32, oz: i32| {
                        let rx = f64::from(w.player.x_mm - ox);
                        let rz = f64::from(w.player.z_mm - oz);
                        let d = rx.hypot(rz);
                        if d > 1.0 && d < 1_350.0 && rx < 250.0 {
                            let side = if w.player.z_mm <= lake::RETURN_Z + 1_100 {
                                1.0
                            } else {
                                -1.0
                            };
                            uz += side * ((1_350.0 - d) / 1_350.0) * 1.65;
                        }
                    };
                    for m in &w.companion_squad.members {
                        if m.recruited {
                            dodge_lake(m.x_mm, m.z_mm);
                        }
                    }
                    for r in &w.life_sim.regional_citizens {
                        if r.region == WorldRegionId::LinanWestLake {
                            dodge_lake(r.x_mm, r.z_mm);
                        }
                    }
                    // Keep cleanly inside the walkable Su Causeway deck (`Z + 9_400 .. Z + 14_400`).
                    if w.player.z_mm > lake::Z + 14_200 {
                        uz = uz.min(-0.35);
                    } else if w.player.z_mm < lake::Z + 9_600 {
                        uz = uz.max(0.35);
                    }
                    let n = ux.hypot(uz).max(1e-6);
                    let mag = ((lake::X - w.player.x_mm) * 2).clamp(320, 1_000) as f64;
                    intent.move_x = ((ux / n) * mag).clamp(-1000.0, 1000.0) as i16;
                    intent.move_z = ((uz / n) * mag).clamp(-1000.0, 1000.0) as i16;
                    if !near_key && uz.abs() < 0.15 {
                        sim_speed_mult = 2;
                    }
                } else if w.player.z_mm > lake::Z - 16_200 {
                    intent.move_z = -820;
                    if !near_key && w.player.z_mm > lake::ARCH.south {
                        sim_speed_mult = 2;
                    }
                }
            }
        } else if f < 1410 {
            // Segment 4 (`f 1110..1410`): Outer Macro City `JingdezhenKiln` M102 Walk-In Cutaway & Imperial Convoy
            time_of_day = 0.24;
            zoom = 1.02;
            let sf = f - 1110;
            let jdz_interior = build_macro_city_interior(WorldRegionId::JingdezhenKiln);
            if sf == 0 {
                caption = "四 · 景德镇御窑 · 流式加载江南东路瓷都";
                intent.travel_region = Some(WorldRegionId::JingdezhenKiln as u8);
            } else if let Some(spec) = jdz_interior {
                let entry_door = spec
                    .doorways
                    .first()
                    .map_or((spec.anchor_x_mm, spec.footprint_max_z_mm), |d| {
                        (d.center_x_mm, d.center_z_mm)
                    });
                let room0 = spec
                    .rooms
                    .first()
                    .map_or((spec.anchor_x_mm, spec.anchor_z_mm), |r| {
                        ((r.min_x_mm + r.max_x_mm) / 2, (r.min_z_mm + r.max_z_mm) / 2)
                    });
                let room1 = spec.rooms.get(1).map_or(room0, |r| {
                    ((r.min_x_mm + r.max_x_mm) / 2, (r.min_z_mm + r.max_z_mm) / 2)
                });
                let int_door = spec
                    .doorways
                    .get(1)
                    .map_or(room0, |d| (d.center_x_mm, d.center_z_mm));
                let convoy_spot = w
                    .empire_transit
                    .convoys
                    .iter()
                    .find(|c| c.anchor_region == WorldRegionId::JingdezhenKiln)
                    .map_or((entry_door.0 + 12_000, entry_door.1 + 10_000), |c| {
                        (c.local_x_mm, c.local_z_mm + 4_500)
                    });
                if sf < 75 {
                    caption = "四 · 景德镇御窑瓷坊 · 步赴宋制剖面旗舰厅堂";
                    let approach = (entry_door.0, entry_door.1 + 3_200);
                    if dist_mm(w, approach.0, approach.1) > 480 {
                        if sf < 40 {
                            sim_speed_mult = 2;
                        }
                        let (mx, mz) = steer_full(w, approach.0, approach.1);
                        intent.move_x = mx;
                        intent.move_z = mz;
                    }
                } else if sf < 205 {
                    caption = "四 · M102 剖面室内 · 步入御窑主厅与雕琢器物";
                    zoom = 0.94;
                    // `ThreeRoomCourtyard`: `r0_slots` props sit across `z = bz + 2.3..2.8 m`, leaving
                    // an unobstructed south corridor at `z = entry_door.1 - 1_100` (`bz + 4.1 m`) and a
                    // wide north aisle at `x = int_door.0` (`bx - 3.6 m`) straight into `room1`!
                    let south_aisle_z = entry_door.1 - 1_100;
                    let target = if !w.player.is_indoors || w.player.z_mm > entry_door.1 - 650 {
                        if (w.player.x_mm - entry_door.0).abs() > 420 {
                            (entry_door.0, entry_door.1 + 900)
                        } else {
                            (entry_door.0, south_aisle_z)
                        }
                    } else if sf < 142 {
                        (entry_door.0, south_aisle_z)
                    } else if w.player.z_mm > int_door.1 + 300 {
                        if (w.player.x_mm - int_door.0).abs() > 420 {
                            (int_door.0, south_aisle_z)
                        } else {
                            int_door
                        }
                    } else {
                        (int_door.0, room1.1 + 600)
                    };
                    if dist_mm(w, target.0, target.1) > 450 {
                        let (mx, mz) = steer_full(w, target.0, target.1);
                        intent.move_x = mx;
                        intent.move_z = mz;
                    }
                } else {
                    caption = "四 · 御窑商埠 · 观大宋水陆漕运商队往来";
                    zoom = 1.12;
                    let south_aisle_z = entry_door.1 - 1_100;
                    let target = if w.player.z_mm < south_aisle_z - 500 {
                        (int_door.0, south_aisle_z)
                    } else if w.player.is_indoors || w.player.z_mm < entry_door.1 + 1_800 {
                        if (w.player.x_mm - entry_door.0).abs() > 450
                            && w.player.z_mm < entry_door.1 - 200
                        {
                            (entry_door.0, south_aisle_z)
                        } else {
                            (entry_door.0, entry_door.1 + 4_200)
                        }
                    } else {
                        convoy_spot
                    };
                    if sf < 252 && dist_mm(w, target.0, target.1) > 1_200 {
                        sim_speed_mult = 2;
                    }
                    if dist_mm(w, target.0, target.1) > 900 {
                        let (mx, mz) = steer_full(w, target.0, target.1);
                        intent.move_x = mx;
                        intent.move_z = mz;
                    }
                }
            } else {
                caption = "四 · 景德镇御窑 · 瓷都巡游";
            }
        } else if f < 1650 {
            // Segment 5 (`f 1410..1650`): M106 Subterranean Secret Crypt Descent, Vault Exploration & Exit
            time_of_day = 0.28;
            let sf = f - 1410;
            zoom = if (34..214).contains(&sf) { 0.74 } else { 0.96 };
            let crypt_idx = w
                .outer_bosses_crypts
                .index_for_region(WorldRegionId::JingdezhenKiln)
                .unwrap_or(3);
            let crypt_spec = secret_crypt_entrance_for_region(WorldRegionId::JingdezhenKiln);
            if sf < 30 {
                caption = "五 · 暗窟石门 · 寻得景德窑下秘窟入口";
                if let Some(ref sp) = crypt_spec {
                    let (mx, mz) = steer_full(w, sp.entrance_x_mm, sp.entrance_z_mm + 1_200);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    if sf < 20 {
                        sim_speed_mult = 2;
                    }
                }
            } else if sf == 30 {
                caption = "五 · 启印入窟 · 破除地表秘印潜入地宫";
                intent.outer_boss_crypt_action =
                    Some(OuterBossCryptIntent::DiscoverCrypt(crypt_idx));
            } else if sf == 34 {
                caption = "五 · 潜入地宫 · 拱券石肋与幽冥火盆明暗";
                intent.outer_boss_crypt_action = Some(OuterBossCryptIntent::EnterCrypt(crypt_idx));
            } else if sf < 132 {
                caption = "五 · 地宫前室 · 拱券石柱与雕琢青铜水缸";
                if let Some(ref sp) = crypt_spec {
                    let layout = crate::tomb_render::build_outer_crypt_layout(sp);
                    if let Some((rx, _, rz)) = layout.room_center_mm(0)
                        && dist_mm(w, rx, rz) > 450
                    {
                        let (mx, mz) = steer_full(w, rx, rz);
                        intent.move_x = mx;
                        intent.move_z = mz;
                    }
                }
            } else if sf == 132 {
                caption = "五 · 深入秘室 · 推演地宫纵深走廊";
                intent.outer_boss_crypt_action = Some(OuterBossCryptIntent::AdvanceCryptRoom);
            } else if sf < 214 {
                caption = "五 · 秘窟圣殿 · 地宫石拓小图与幽光探索";
                if let Some(ref sp) = crypt_spec {
                    let layout = crate::tomb_render::build_outer_crypt_layout(sp);
                    let target_room = usize::from(w.outer_bosses_crypts.active_crypt_room_idx)
                        .min(layout.rooms.len().saturating_sub(1));
                    if let Some((rx, _, rz)) = layout.room_center_mm(target_room)
                        && dist_mm(w, rx, rz) > 450
                    {
                        let (mx, mz) = steer_full(w, rx, rz);
                        intent.move_x = mx;
                        intent.move_z = mz;
                    }
                }
            } else if sf == 214 {
                caption = "五 · 归途石龛 · 沿捷径重返天日";
                intent.outer_boss_crypt_action = Some(OuterBossCryptIntent::ExitCrypt);
            } else {
                caption = "五 · 重见天日 · 地表明光与远岫复现";
                zoom = 1.06;
            }
        } else {
            // Segment 6 (`f 1650..1800`): `[F10]` ArchViz Perspective Depth Sweep + `[M]` Song World Map Finale
            time_of_day = 0.30;
            if f < 1740 {
                caption = "六 · [F10] 建筑透视巡检 · 千里江山景深平扫";
                let t = (f - 1650) as f32 / 90.0;
                let px = w.player.x_mm as f32 * 0.001;
                let py = w.player.elevation_mm as f32 * 0.001;
                let pz = w.player.z_mm as f32 * 0.001;
                orbit = t * 0.22;
                archviz_pose = Some(ArchVizPose {
                    eye_pos: [px - 8.5 + 12.0 * t, py + 4.4 + 0.8 * t, pz + 11.5 - 2.4 * t],
                    look_target: [px + 1.5 * t, py + 1.8, pz - 4.0],
                    fov_deg: 46.0,
                });
            } else {
                caption = world_map_shot_caption();
                // Select Jiangnan East (`JingdezhenKiln` circuit 13) on the 23-circuit Song Empire Atlas
                world_map_view = Some((0.39, [-148.0, 2.0], 13));
                self.world_map_extras = Some((0, true, Some(12)));
            }
        }

        ShowcaseStep {
            intent,
            caption,
            target_zoom: zoom,
            target_orbit_rad: orbit,
            time_of_day,
            day_number: 1,
            camera_focus_override: None,
            teleport_mm: None,
            teleport_floor: None,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage: false,
            world_map_view,
            keyframe_name,
            sim_speed_mult,
            archviz_mode: false,
            lock_on_target: false,
            cg_plate: None,
            controller_badge: None,
            archviz_pose,
        }
    }

    /// M114 Wave-6 (`B9`) — 60.0-Second (`1,800` frames @ `30 fps`) 100% Zero-Cut, Zero-Teleport
    /// Continuous Horizon Odyssey (`--horizon-odyssey-tour`) from Qinghe Hongqiao `( -4.4, +15.7 m )`
    /// across `1.78 km` of seamless streaming Song continent into `WuchangYellowCrane` (`(-400, +1,750 m)`):
    ///   - Act 1 (`f 0..180`, 6s): Climb Qinghe Hongqiao arch, sight & lock `WuchangYellowCrane`
    ///     (`◆ 武昌黄鹤楼 · 1.78 km` on sliding compass), descend south stairs to tethered `乌骓战马` & mount `[R]`.
    ///   - Act 2 (`f 180..480`, 10s): Ride south out Qinghe gate, across `翠溪石桥` (`z = 95 m`, yielding
    ///     open-road travelers & trade coaches), and past `姑苏桃花坞` (`z = 158 m`) toward the `z = 248 m` seam.
    ///   - Act 3 (`f 480..1450`, 32.3s): Cross `z = 248 m` continent seam, pass `翠屏茶寮 (12, 312 m)` and
    ///     `姑苏烟雨渡 (44, 468 m)`, follow the Imperial Post-Road / parted Jiangnan sightline valley across
    ///     the continent (`<= 1.43 m/frame`, `0` teleports, `0` camera snaps) as Yellow Crane Pagoda grows
    ///     from `1.78 km` skyline silhouette into full 3D Wuchang architecture!
    ///   - Act 4 (`f 1450..1800`, 11.7s): Ride down Wuchang central avenue, dismount `[R]`, walk across
    ///     Yellow Crane plaza through `"西厅南大门"` into Wuchang's M102 cutaway hall (`is_indoors = true`).
    #[allow(clippy::too_many_lines)]
    fn eval_horizon_odyssey(&mut self, f: u32, w: &SimWorld) -> ShowcaseStep {
        use jianghu_world::{
            WorldRegionId, build_macro_city_interior, plan_long_horizon_route_mm,
            sample_imperial_road,
        };

        let keyframe_name = capture_schedule::ODYSSEY.keyframe(f);

        self.horizon_chase_override = true;
        // Glue 4: lock `WuchangYellowCrane` on frame 1 so the entire 60s MP4 showcases BOTH the
        // sliding gold compass chevron AND W6-5's 3D `天际引标` spire + `引路灵风` wind ribbons!
        if f >= 1 {
            self.pinned_horizon_override = Some(Some(WorldRegionId::WuchangYellowCrane));
        } else {
            self.pinned_horizon_override = Some(None);
        }

        let mut intent = PlayerIntent::default();
        if f == 0 {
            intent.set_weather = Some(0);
            self.horizon_odyssey_route.clear();
            self.horizon_odyssey_vaults.clear();
            self.horizon_odyssey_cursor = 0;
            self.horizon_odyssey_in_act4 = false;
        } else if f == 1 {
            intent.pin_horizon_landmark = Some(Some(WorldRegionId::WuchangYellowCrane));
        }
        let time_of_day = 0.18 + (f as f32 / 1_800.0) * 0.18;
        let zoom: f32;
        let mut orbit: f32 = 0.0;
        let caption: &'static str;

        // Smooth camera aim helper pointing toward `(ax_mm, az_mm)` so Over-Shoulder Horizon Chase
        // keeps `武昌黄鹤楼` (-400 m, +1750 m) framed steadily on the southern skyline.
        let aim_toward = |w: &SimWorld, ax_mm: i32, az_mm: i32| -> (i16, i16) {
            let dx = f64::from(ax_mm - w.player.x_mm);
            let dz = f64::from(az_mm - w.player.z_mm);
            let d = dx.hypot(dz).max(1.0);
            (
                ((dx / d) * 1000.0).clamp(-1000.0, 1000.0) as i16,
                ((dz / d) * 1000.0).clamp(-1000.0, 1000.0) as i16,
            )
        };

        // Crowd-aware steering inside Qinghe (`z in [-2_200, 26_000]`) + obstacle sidestepping overland
        let steer_odyssey = |w: &SimWorld, tx: i32, tz: i32, on_waygraph: bool| -> (i16, i16) {
            let dx = f64::from(tx - w.player.x_mm);
            let dz = f64::from(tz - w.player.z_mm);
            let dist = dx.hypot(dz);
            if dist < 240.0 {
                return (0, 0);
            }
            let mut ux = dx / dist;
            let mut uz = dz / dist;
            if w.player.z_mm >= -2_200 && w.player.z_mm <= 26_000 {
                let mut push_x = 0.0f64;
                let mut push_z = 0.0f64;
                for i in 0..w.agents.tier0_count {
                    if w.agents.ai_state[i] != jianghu_sim::AI_DEAD {
                        let rx = f64::from(w.player.x_mm - w.agents.rel_x_mm[i]);
                        let rz = f64::from(w.player.z_mm - w.agents.rel_z_mm[i]);
                        let d = rx.hypot(rz);
                        if d > 1.0 && d < 1_050.0 {
                            let ahead = -(rx * ux + rz * uz) / d;
                            if ahead > 0.05 {
                                let wt = ((1_050.0 - d) / 1_050.0) * 1.1;
                                push_x += (rx / d - uz * 0.7) * wt;
                                push_z += (rz / d + ux * 0.7) * wt;
                            }
                        }
                    }
                }
                ux += push_x;
                uz += push_z;
            } else if !on_waygraph && w.player.z_mm > 475_000 && w.player.z_mm < 1_620_000 {
                let spur_present = sample_imperial_road(-180.0, 1_060.0).0 < 120.0;
                if spur_present {
                    let px_m = w.player.x_mm as f32 * 0.001;
                    let pz_m = w.player.z_mm as f32 * 0.001;
                    let d0 = sample_imperial_road(px_m, pz_m).0;
                    if (2.5..64.0).contains(&d0) {
                        let perp_x = -uz as f32;
                        let perp_z = ux as f32;
                        let dl = sample_imperial_road(px_m - perp_x * 6.0, pz_m - perp_z * 6.0).0;
                        let dr = sample_imperial_road(px_m + perp_x * 6.0, pz_m + perp_z * 6.0).0;
                        let grad = ((dl - dr) / 12.0).clamp(-0.55, 0.55) as f64;
                        ux += perp_x as f64 * grad * 0.65;
                        uz += perp_z as f64 * grad * 0.65;
                    }
                }
            }
            let n = ux.hypot(uz).max(1e-6);
            (
                ((ux / n) * 1000.0).clamp(-1000.0, 1000.0) as i16,
                ((uz / n) * 1000.0).clamp(-1000.0, 1000.0) as i16,
            )
        };

        let wuchang_anchor = (-400_000, 1_750_000);
        let plaza_target = (-400_000, 1_743_500);

        if f >= 180 && (dist_mm(w, plaza_target.0, plaza_target.1) <= 5_500 || f >= 1620) {
            self.horizon_odyssey_in_act4 = true;
        }

        if f < 180 {
            // Act 1 (`f 0..180`, Wave-6b `V6a`): Climb over Qinghe Hongqiao Arch (`elev = 1_675 mm`)
            // and advance cleanly past the `z = 20.6 m` Cailou archway & market stalls onto the
            // open tree-free South Avenue (`z ~ 28 m`) so `odyssey_01/02` frame the unobstructed
            // southern valley + `天际引标`, then walk to the tethered warhorse & mount `[R]`.
            if f < 62 {
                caption = "一 · 清河虹桥登顶 · 极目南天一镜无剪辑";
                zoom = 0.96;
                self.exact_substeps_override = Some(5);
                self.max_frame_disp_mm_override = Some(950);
                let wp = if w.player.z_mm < 11_800 {
                    (-4_400, 12_200)
                } else if w.player.z_mm < 15_600 {
                    (-4_400, 16_000)
                } else if w.player.z_mm < 21_200 {
                    (-4_400, 21_600)
                } else if w.player.z_mm < 26_200 {
                    (-2_200, 26_800)
                } else {
                    (-4_200, 28_400)
                };
                if dist_mm(w, wp.0, wp.1) > 400 {
                    let (mx, mz) = steer_odyssey(w, wp.0, wp.1, false);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                let (ax, az) = aim_toward(w, wuchang_anchor.0, wuchang_anchor.1);
                intent.aim_x = ax;
                intent.aim_z = az;
            } else if f < 116 {
                caption = "一 · 天际引标锁定 · 远眺 1.78 公里外武昌黄鹤楼";
                zoom = 0.92;
                self.exact_substeps_override = Some(3);
                if dist_mm(w, -4_200, 29_200) > 420 {
                    let (mx, mz) = steer_odyssey(w, -4_200, 29_200, false);
                    intent.move_x = mx / 2;
                    intent.move_z = mz / 2;
                }
                let (ax, az) = aim_toward(w, wuchang_anchor.0, wuchang_anchor.1);
                intent.aim_x = ax;
                intent.aim_z = az;
            } else {
                caption = "一 · 步下虹桥南阶 · 赴系马桩登乌骓战马";
                zoom = 0.98;
                self.exact_substeps_override = Some(4);
                self.max_frame_disp_mm_override = Some(950);
                let horse_pos = (-10_400, 24_200);
                // Route west along open South Avenue (`z = 27.6 m`) clear of the South Bank
                // `TeaKettleStove` & stall corner (`-8.6, 25.3 m`) before approaching the warhorse.
                let wp = if w.player.x_mm > -10_000 && w.player.z_mm > 25_600 {
                    (-10_400, 27_600)
                } else {
                    horse_pos
                };
                if w.player.mounted_horse_idx.is_none() {
                    if dist_mm(w, horse_pos.0, horse_pos.1) <= 1_900 {
                        // Mount early (`f >= 140`) so `odyssey_03` (`f = 160`) frames Hero
                        // cleanly astride the black warhorse in open South Avenue rather than
                        // standing behind the saddle & brick wall (`#905 L4`).
                        if f >= 140 && f.is_multiple_of(2) {
                            intent.toggle_mount = true;
                        }
                    } else {
                        let (mx, mz) = steer_odyssey(w, wp.0, wp.1, false);
                        intent.move_x = mx;
                        intent.move_z = mz;
                    }
                } else {
                    // Trot smoothly out onto wide-open South Avenue (`(-7.8, 28.6 m)`) well clear
                    // of the hitching-post masonry wall with a clean `~25°` oblique 3/4 view!
                    let open_avenue = (-7_800, 28_600);
                    if dist_mm(w, open_avenue.0, open_avenue.1) > 700 {
                        let (mx, mz) = steer_odyssey(w, open_avenue.0, open_avenue.1, false);
                        intent.move_x = mx;
                        intent.move_z = mz;
                    }
                    orbit = if (148..=174).contains(&f) {
                        0.44
                    } else if f > 174 {
                        0.44 * ((180 - f) as f32 / 6.0).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                }
                let (ax, az) = aim_toward(w, wuchang_anchor.0, wuchang_anchor.1);
                intent.aim_x = ax;
                intent.aim_z = az;
            }
        } else if !self.horizon_odyssey_in_act4 {
            // Acts 2 & 3: Continuous Zero-Cut Overland Horseback Odyssey (`1.78 km`) strictly
            // following W6-1's `plan_long_horizon_route_mm` spur highway & stone-arch bridges!
            if w.player.mounted_horse_idx.is_none() && f < 280 {
                if dist_mm(w, -10_400, 24_200) > 1_800 {
                    self.exact_substeps_override = Some(4);
                    self.max_frame_disp_mm_override = Some(950);
                    let (mx, mz) = steer_odyssey(w, -10_400, 24_200, false);
                    intent.move_x = mx;
                    intent.move_z = mz;
                } else if f.is_multiple_of(2) {
                    intent.toggle_mount = true;
                }
                caption = "二 · 翻身上马 [R] · 乌骓铁骑启程南征";
                zoom = 1.02;
            } else {
                // Lazily plan W6-1's canonical `ContinentWaygraph` spur-highway & stone-arch bridge
                // route once crossing into the south continent seam (`z >= 242 m`).
                if w.player.z_mm >= 242_000 && self.horizon_odyssey_route.is_empty() {
                    let plan = plan_long_horizon_route_mm(
                        &w.scene,
                        w.player.x_mm,
                        w.player.z_mm,
                        WorldRegionId::WuchangYellowCrane,
                    );
                    self.horizon_odyssey_route = plan.waypoints_mm;
                    self.horizon_odyssey_vaults = plan.vault_indices;
                    self.horizon_odyssey_cursor = 0;
                }

                let mut on_waygraph = false;
                let mut vault_here = false;
                let (wx, wz, seg_cap, seg_zoom) = if !self.horizon_odyssey_route.is_empty()
                    && self.horizon_odyssey_cursor < self.horizon_odyssey_route.len()
                {
                    on_waygraph = true;
                    // Advance cursor across reached waypoints (`<= 7.5 m`), and skip behind if a
                    // lookahead waypoint is closer (prevents warhorse turn-radius orbiting).
                    while self.horizon_odyssey_cursor < self.horizon_odyssey_route.len() {
                        let cur_wp = self.horizon_odyssey_route[self.horizon_odyssey_cursor];
                        let cur_d = dist_mm(w, cur_wp.0, cur_wp.1);
                        if cur_d <= 7_500 {
                            if self
                                .horizon_odyssey_vaults
                                .contains(&self.horizon_odyssey_cursor)
                            {
                                vault_here = true;
                            }
                            self.horizon_odyssey_cursor += 1;
                            continue;
                        }
                        if self.horizon_odyssey_cursor + 1 < self.horizon_odyssey_route.len() {
                            let next_wp =
                                self.horizon_odyssey_route[self.horizon_odyssey_cursor + 1];
                            if dist_mm(w, next_wp.0, next_wp.1) + 1_200 < cur_d {
                                self.horizon_odyssey_cursor += 1;
                                continue;
                            }
                        }
                        break;
                    }

                    let (tx, tz) = if self.horizon_odyssey_cursor < self.horizon_odyssey_route.len()
                    {
                        let wp = self.horizon_odyssey_route[self.horizon_odyssey_cursor];
                        if self
                            .horizon_odyssey_vaults
                            .contains(&self.horizon_odyssey_cursor)
                            && dist_mm(w, wp.0, wp.1) <= 5_000
                        {
                            vault_here = true;
                        }
                        wp
                    } else {
                        plaza_target
                    };
                    let (cap, zm) = if w.player.z_mm < 325_000 {
                        ("三 · 翠屏茶寮 · 掠过京东东路南驿外亭", 1.08)
                    } else if w.player.z_mm < 485_000 {
                        ("三 · 姑苏烟雨渡 · 运河官津远望江南群峰", 1.10)
                    } else if w.player.z_mm < 820_000 {
                        ("三 · 江南官道 · 飞跨石拱溪桥穿行层峦峡谷", 1.10)
                    } else if w.player.z_mm < 1_160_000 {
                        ("三 · 荆湖官道 · 黄鹤楼飞檐轮廓于天际渐显", 1.08)
                    } else if w.player.z_mm < 1_480_000 {
                        ("三 · 450 米无感预流式 · 远景剪影无缝化入精雕楼阁", 1.06)
                    } else if w.player.z_mm < 1_655_000 {
                        ("三 · 抵临武昌北阙 · 巍峨黄鹤楼拔地入云", 1.02)
                    } else {
                        ("四 · 武昌江汉御街 · 策马缓步入黄鹤楼前广场", 0.98)
                    };
                    (tx, tz, cap, zm)
                } else if w.player.z_mm < 33_000 && w.player.x_mm < -3_800 {
                    (0, 34_000, "二 · 策马入清河中轴大道 · 驰向南关门", 1.03)
                } else if w.player.z_mm < 52_000 {
                    (
                        -2_400,
                        54_000,
                        "二 · 出清河关厢 · 街市行人避让与侠侣随行",
                        1.04,
                    )
                } else if w.player.z_mm < 60_500 && w.player.x_mm > -8_000 {
                    (
                        -8_600,
                        60_500,
                        "二 · 杏花桑麻村 · 绕南驿客栈驰入青州官道",
                        1.05,
                    )
                } else if w.player.z_mm < 76_000 {
                    (
                        -8_600,
                        77_000,
                        "二 · 十里长亭茶棚 · 担夫行客侧身礼让战马",
                        1.05,
                    )
                } else if w.player.z_mm < 100_000 {
                    (
                        0,
                        102_000,
                        "二 · 翠溪石桥 · 铁蹄与北宋商队镖车并驰过桥",
                        1.02,
                    )
                } else if w.player.z_mm < 146_000 && w.player.x_mm < 34_500 {
                    // Wave-6b (`V6a`): Gentle ~44° southeast arc keeps southern horizon & Suzhou
                    // pavilions framed instead of turning 90° east toward Emei's cliff/clouds.
                    (
                        42_000,
                        136_000,
                        "二 · 青州官道南段 · 循天际引标疾驰赴姑苏",
                        1.05,
                    )
                } else if w.player.z_mm < 166_000 {
                    (
                        43_000,
                        174_000,
                        "二 · 姑苏桃花坞 · 策马掠过醉仙楼东畔",
                        1.04,
                    )
                } else if w.player.z_mm < 245_000 {
                    (
                        0,
                        248_000,
                        "三 · 跨越大陆无缝接缝 · 零加载直入万里江山",
                        1.08,
                    )
                } else {
                    (
                        plaza_target.0,
                        plaza_target.1,
                        "四 · 武昌江汉御街 · 策马缓步入黄鹤楼前广场",
                        0.98,
                    )
                };
                caption = seg_cap;
                zoom = seg_zoom;

                // Closed-loop tick pacing + strict 1.43 m/frame displacement cap (`<= 1.50 m` zero-teleport invariant!)
                let rem_to_plaza_mm = dist_mm(w, plaza_target.0, plaza_target.1);
                let substeps = if f < 205 || rem_to_plaza_mm < 22_000 {
                    3
                } else if f < 225 || rem_to_plaza_mm < 55_000 {
                    5
                } else if on_waygraph {
                    9
                } else {
                    7
                };
                self.exact_substeps_override = Some(substeps);
                self.max_frame_disp_mm_override = Some(1_430);

                if rem_to_plaza_mm > 900 {
                    let (mx, mz) = steer_odyssey(w, wx, wz, on_waygraph);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    let spd_sq =
                        i64::from(w.player.vel_x_mm).pow(2) + i64::from(w.player.vel_z_mm).pow(2);
                    if vault_here || (f > 250 && spd_sq < 1_200_000 && f.is_multiple_of(15)) {
                        intent.jump_pressed = true;
                    }
                }
                // Keep `aim_x/aim_z == 0` while mounted so W6-2's high-speed warhorse carves smooth
                // equine arcs along `move_x/move_z` (instead of pulling `yaw_u16` sideways off bridges).
            }
        } else {
            // Act 4: Dismount at Wuchang Plaza & Walk Through South Entrance into M102 Cutaway Hall!
            let wuchang_spec = build_macro_city_interior(WorldRegionId::WuchangYellowCrane);
            let entry_door = wuchang_spec
                .as_ref()
                .and_then(|s| s.doorways.first())
                .map_or((-419_470, 1_739_600), |d| (d.center_x_mm, d.center_z_mm));
            let room0 = wuchang_spec
                .as_ref()
                .and_then(|s| s.rooms.first())
                .map_or((-419_470, 1_736_000), |r| {
                    ((r.min_x_mm + r.max_x_mm) / 2, (r.min_z_mm + r.max_z_mm) / 2)
                });
            let room1 = wuchang_spec
                .as_ref()
                .and_then(|s| s.rooms.get(1))
                .map_or((-412_530, 1_736_000), |r| {
                    ((r.min_x_mm + r.max_x_mm) / 2, (r.min_z_mm + r.max_z_mm) / 2)
                });
            let int_door = wuchang_spec
                .as_ref()
                .and_then(|s| s.doorways.get(1))
                .map_or((-416_000, 1_736_000), |d| (d.center_x_mm, d.center_z_mm));
            let south_apron = (entry_door.0, entry_door.1 + 2_400);

            if w.player.mounted_horse_idx.is_some() {
                // Always pull up south of the pavilion along the clear central avenue (`x = -400 m`) before dismounting `[R]`!
                if w.player.z_mm < entry_door.1 + 2_600 && f < 1680 {
                    caption = "四 · 抵达武昌黄鹤楼 · 驰入江汉诗渡南广场";
                    zoom = 0.98;
                    self.exact_substeps_override = Some(6);
                    self.max_frame_disp_mm_override = Some(1_400);
                    let (mx, mz) = steer_odyssey(w, -400_000, entry_door.1 + 3_800, false);
                    intent.move_x = mx;
                    intent.move_z = mz;
                } else {
                    caption = "四 · 勒马卸鞍 [R] · 漫步武昌黄鹤江汉街坊";
                    zoom = 0.95;
                    self.exact_substeps_override = Some(2);
                    if f.is_multiple_of(2) {
                        intent.toggle_mount = true;
                    }
                    let (ax, az) = aim_toward(w, entry_door.0, entry_door.1);
                    intent.aim_x = ax;
                    intent.aim_z = az;
                }
            } else if !w.player.is_indoors {
                caption = "四 · 步赴黄鹤茶诗楼 · 经西厅南大门无缝入室";
                zoom = 0.92;
                self.exact_substeps_override = Some(3);
                self.max_frame_disp_mm_override = Some(900);
                let wp = if w.player.z_mm < entry_door.1 + 1_600
                    && (w.player.x_mm - entry_door.0).abs() > 1_100
                {
                    // Clear south of the pavilion exterior wall first
                    (w.player.x_mm.max(-402_000), entry_door.1 + 3_200)
                } else if (w.player.x_mm - entry_door.0).abs() > 850 {
                    // Walk west across the open south plaza to align squarely with the front doorway
                    south_apron
                } else {
                    // Walk straight north through the front doorway into Room 0 (`江汉汇流品茗诗堂`)
                    room0
                };
                let (mx, mz) = steer_full(w, wp.0, wp.1);
                intent.move_x = mx;
                intent.move_z = mz;
                let (ax, az) = aim_toward(w, room0.0, room0.1);
                intent.aim_x = ax;
                intent.aim_z = az;
            } else if f < 1730 {
                caption = "四 · 步入江汉汇流品茗诗堂 · 一镜到底无缝入室";
                zoom = 0.88;
                self.exact_substeps_override = Some(2);
                let wp = if f >= 1665 && w.player.x_mm < int_door.0 - 350 {
                    // Align cleanly with interior doorway Z before stepping east through the dividing wall!
                    if (w.player.z_mm - int_door.1).abs() > 420 {
                        (w.player.x_mm, int_door.1)
                    } else {
                        int_door
                    }
                } else if f >= 1665 {
                    room1
                } else {
                    room0
                };
                if dist_mm(w, wp.0, wp.1) > 380 {
                    let (mx, mz) = steer_full(w, wp.0, wp.1);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
                let (ax, az) = aim_toward(w, room1.0, room1.1 - 3_000);
                intent.aim_x = ax;
                intent.aim_z = az;
            } else {
                caption = "四 · 抵达 · 武昌黄鹤楼 · 千里江山一镜贯通";
                zoom = 0.96;
                self.exact_substeps_override = Some(2);
                let sweep_t = (f - 1730) as f32 / 70.0;
                orbit = sweep_t * 0.28;
                let (ax, az) = aim_toward(w, wuchang_anchor.0, wuchang_anchor.1);
                intent.aim_x = ax;
                intent.aim_z = az;
            }
        }

        ShowcaseStep {
            intent,
            caption,
            target_zoom: zoom,
            target_orbit_rad: orbit,
            time_of_day,
            day_number: 1,
            camera_focus_override: None,
            teleport_mm: None,
            teleport_floor: None,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage: false,
            world_map_view: None,
            keyframe_name,
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target: false,
            cg_plate: None,
            controller_badge: None,
            archviz_pose: None,
        }
    }

    /// Wave-7 / 7b (`M115` / `W6`) — 60.0 s (`1,800` frames @ `30 fps`) 100% Zero-Cut,
    /// Zero-Teleport, Zero-Combat Qinghe Living-Day Civic Ecosystem Tour (`--living-day-tour`).
    ///
    /// Walks smoothly through all 8 W1 civic buildings (stepping `~2.6–3.4 m` past each doorway
    /// into clear open interior centers facing sculpted fixtures), observes `清河酒楼` cleanly
    /// from sunlit Long Street (avoiding the indoor bandit boss room so `HP == full`, `0` aggro),
    /// crosses `清河虹桥` twice (midday & golden dusk), briefly opens `[F12]` Tab 1 on `living_13`
    /// & Tab 2 on `living_14` before closing cleanly, and finishes dusk inside peaceful `安居坊民居乙`.
    fn eval_living_day_ecosystem(&mut self, frame: u32, w: &SimWorld) -> ShowcaseStep {
        use jianghu_world::SiteNodeKind;

        let f = frame.min(1_799);
        self.locale_override = Some(jianghu_core::UiLocale::Zh);
        self.horizon_chase_override = true;

        // Smooth continuous diurnal cycle from dawn (0.24) through noon (0.52) to golden dusk (0.79)
        let time_of_day = 0.24 + 0.55 * (f as f32 / 1_799.0);

        struct LivingStage {
            venue_code: &'static str,
            dwell_frames: u32,
            walk_caption: &'static str,
            dwell_caption: &'static str,
            /// Outdoor observation target when observing a terrace instead of stepping indoors.
            outdoor_goal_mm: Option<(i32, i32)>,
            /// Optional clear prop-free interior waypoints `~2.6–3.4 m` past `t_in` facing fixtures.
            interior_stops_mm: &'static [(i32, i32)],
            /// Absolute world look target `(x_mm, z_mm)` showcasing sculpted room fixtures.
            look_target_mm: (i32, i32),
        }
        const STAGES: [LivingStage; 9] = [
            LivingStage {
                venue_code: "venue.qinghe.winehouse_inn",
                dwell_frames: 34,
                walk_caption: "一 · 卯时开市 · 漫步清河长街观清河酒楼与晓市人流",
                dwell_caption: "一 · 清河酒楼南阶 · 长街晨烟、食盒跑堂与百业人流",
                outdoor_goal_mm: Some((4_800, 8_200)),
                interior_stops_mm: &[],
                look_target_mm: (-3_000, -4_000),
            },
            LivingStage {
                venue_code: "venue.qinghe.housing_west",
                dwell_frames: 40,
                walk_caption: "二 · 辰初晨起 · 循东坊官巷步入安居坊民居甲",
                dwell_caption: "二 · 安居坊民居甲 · 宋民晨起整装与家户炊烟",
                outdoor_goal_mm: None,
                interior_stops_mm: &[(-9_600, -27_600)],
                look_target_mm: (-11_200, -31_200),
            },
            LivingStage {
                venue_code: "venue.qinghe.latrine_north",
                dwell_frames: 38,
                walk_caption: "三 · 移步西侧 · 探访北坊净房井台与夜香环卫",
                dwell_caption: "三 · 北坊净房井台 · 影壁隔间、井台净手与夜香扁担",
                outdoor_goal_mm: None,
                interior_stops_mm: &[(-18_400, -27_400)],
                look_target_mm: (-21_200, -30_600),
            },
            LivingStage {
                venue_code: "venue.qinghe.textile_workshop",
                dwell_frames: 24,
                walk_caption: "四 · 巳时百工 · 穿百工巷赴锦绣织染布庄",
                dwell_caption: "四 · 锦绣织染布庄 · 宋锦织机、染布架与寒衣工坊",
                outdoor_goal_mm: None,
                interior_stops_mm: &[(50_800, -5_100)],
                look_target_mm: (49_000, -8_800),
            },
            LivingStage {
                venue_code: "venue.qinghe.watermill_granary",
                dwell_frames: 20,
                walk_caption: "五 · 午时过虹桥 · 赴南岸清河水磨粮仓观实货转运",
                dwell_caption: "五 · 清河水磨粮仓 · 水磨石碾、粗麻粮袋与转运脚夫",
                outdoor_goal_mm: None,
                interior_stops_mm: &[(-26_000, 25_600)],
                look_target_mm: (-27_600, 29_200),
            },
            LivingStage {
                venue_code: "venue.qinghe.public_bathhouse",
                dwell_frames: 20,
                walk_caption: "六 · 未时沐浴 · 沿水岸小道步入清泉混堂浴堂",
                dwell_caption: "六 · 清泉混堂 · 柏木汤池氤氲与炭薪清水账簿",
                outdoor_goal_mm: None,
                interior_stops_mm: &[(-17_800, 37_400), (-19_800, 37_300), (-22_000, 37_300)],
                look_target_mm: (-24_800, 37_800),
            },
            LivingStage {
                venue_code: "venue.qinghe.wazi_theater",
                dwell_frames: 20,
                walk_caption: "七 · 申时听戏 · 穿南岸广场步入清河瓦舍勾栏戏台",
                dwell_caption: "七 · 清河瓦舍 · 北向阶梯看座与宋代勾栏戏台",
                outdoor_goal_mm: None,
                interior_stops_mm: &[(41_600, 39_300)],
                look_target_mm: (41_600, 32_400),
            },
            LivingStage {
                venue_code: "venue.qinghe.latrine_south",
                dwell_frames: 52,
                walk_caption: "八 · 酉初巡检 · 赴南岸净房井台核验民生与七行账簿",
                dwell_caption: "八 · 南岸净房井台 · [F12] 实时民生需求与百业供应链",
                outdoor_goal_mm: None,
                interior_stops_mm: &[(55_400, 39_000)],
                look_target_mm: (56_400, 36_000),
            },
            LivingStage {
                venue_code: "venue.qinghe.housing_east",
                dwell_frames: 900,
                walk_caption: "九 · 酉时暮归 · 踏清河虹桥灯火返安居坊东宅",
                dwell_caption: "九 · 安居坊民居乙 · 清河暮色灯火与十二时辰闭环百业江湖",
                outdoor_goal_mm: None,
                interior_stops_mm: &[(17_600, -27_600)],
                look_target_mm: (16_000, -31_200),
            },
        ];

        let stage_idx = self.living_day_stage.min(STAGES.len() - 1);
        let stage = &STAGES[stage_idx];

        let dist_mm = |ax: i32, az: i32, bx: i32, bz: i32| -> i32 {
            let dx = i64::from(bx - ax);
            let dz = i64::from(bz - az);
            (dx * dx + dz * dz).unsigned_abs().isqrt() as i32
        };

        let target_venue = w
            .scene
            .civic_venues
            .iter()
            .find(|v| v.code == stage.venue_code);
        let fallback_anchor =
            target_venue.map_or((-4_400, 6_000), |v| (v.anchor_x_mm, v.anchor_z_mm));

        // Plan a strictly peaceful outdoor street/bridge route plus clean doorway entry/exit:
        // - Leaves current building via its own `in_id -> out_id`
        // - Outdoor A* traverses ONLY peaceful street/bridge nodes (preferring Qinghe Hongqiao &
        //   east Six-Doors/Yamen alleys, strictly avoiding the bamboo-grove ambush alley `x=-13.1 m`
        //   and West Bandit Outpost `x <= -28 m, z <= -18 m` so `HP == full`, `0` boss aggro!)
        // - Steps cleanly through `out_id -> in_id` and `~2.6–3.4 m` into clear interior center.
        if self.living_day_route.is_empty() && self.living_day_dwell_frames == 0 {
            use std::cmp::Ordering;
            use std::collections::BinaryHeap;

            let graph = &w.npc_nav.graph;
            let px = w.player.x_mm;
            let pz = w.player.z_mm;
            let cur_b = w.player.active_building;

            let is_peaceful_outdoor = |x_mm: i32, z_mm: i32| -> bool {
                // Avoid bamboo-grove ambushers along West Winehouse alley (`x=-13.1 m, z=-16..+1 m`)
                let bamboo_ambush =
                    (-22_000..=-11_500).contains(&x_mm) && (-16_500..=1_000).contains(&z_mm);
                // Avoid `x=8.2 m` alley mouth obstructed by the Breakfast stall (`x=6.54..9.46 m, z=3.5..5.4 m`)
                // & hugging the winehouse court so N-S crossings use the authoritative `x=20.5 m` / `x=44.3 m` avenues!
                let breakfast_alley =
                    (6_000..=10_500).contains(&x_mm) && (-16_500..=5_500).contains(&z_mm);
                // Avoid West Bandit Outpost stockade (`x <= -28 m, z <= -18 m`)
                let west_stockade = x_mm <= -28_000 && z_mm <= -18_000;
                // Avoid southwest forest wolf pack (`x <= -30 m, z >= 28 m`) so Stage 5 uses Hongqiao South Ave
                let west_forest_wolves = x_mm <= -30_000 && z_mm >= 28_000;
                // Avoid M80/M81 Shen Tanhua boss lair (`(12.0, 42.5 m)`, `11.5 m` wake radius) so Stage 6
                // takes the scenic South Canal Quay (`z = 21.2 m`) + Qixia East Alley (`x = 37.0 m`)!
                let shen_tanhua_lair = (-1_000..=26_000).contains(&x_mm) && z_mm >= 30_000;
                !bamboo_ambush
                    && !breakfast_alley
                    && !west_stockade
                    && !west_forest_wolves
                    && !shen_tanhua_lair
            };

            let find_door_pair = |bid: u8| -> Option<(u16, u16)> {
                let mut pairs: Vec<(u16, u16, i32)> = Vec::new();
                for in_node in graph.nodes.iter().filter(|n| {
                    n.floor_level == 0
                        && n.building_id == Some(bid)
                        && n.kind == SiteNodeKind::DoorwayPortal
                }) {
                    if let Some(out_id) = graph.adj[usize::from(in_node.id)].iter().find_map(|e| {
                        let nb = &graph.nodes[usize::from(e.to)];
                        (nb.building_id.is_none() && nb.kind == SiteNodeKind::DoorwayPortal)
                            .then_some(nb.id)
                    }) {
                        pairs.push((in_node.id, out_id, in_node.x_mm));
                    }
                }
                pairs.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
                pairs.first().map(|&(in_id, out_id, _)| (in_id, out_id))
            };

            let mut route: Vec<(i32, i32, bool)> = Vec::new();

            // 1. If currently indoors in another building, exit cleanly through its own doorway
            let start_outdoor = if let Some(bid) = cur_b {
                if stage.outdoor_goal_mm.is_none()
                    && Some(bid) == target_venue.and_then(|tv| tv.building_id)
                {
                    None
                } else if let Some((in_id, out_id)) = find_door_pair(bid) {
                    let ni = &graph.nodes[usize::from(in_id)];
                    let no = &graph.nodes[usize::from(out_id)];
                    // If inside deep room of 2-room bathhouse, step back through partition doorway first
                    if Some(bid)
                        == w.scene
                            .civic_venues
                            .iter()
                            .find(|v| v.code == "venue.qinghe.public_bathhouse")
                            .and_then(|v| v.building_id)
                        && px < -20_600
                    {
                        route.push((-19_800, 37_300, false));
                        route.push((-17_800, 37_400, false));
                    }
                    route.push((ni.x_mm, ni.z_mm, true));
                    route.push((no.x_mm, no.z_mm, true));
                    Some(out_id)
                } else {
                    graph
                        .nodes
                        .iter()
                        .filter(|n| {
                            n.floor_level == 0
                                && n.building_id.is_none()
                                && n.kind == SiteNodeKind::StreetJunction
                                && (n.z_mm < 15_700) == (pz < 15_700)
                                && is_peaceful_outdoor(n.x_mm, n.z_mm)
                        })
                        .min_by_key(|n| (dist_mm(px, pz, n.x_mm, n.z_mm), n.id))
                        .map(|n| n.id)
                }
            } else {
                graph
                    .nodes
                    .iter()
                    .filter(|n| {
                        n.floor_level == 0
                            && n.building_id.is_none()
                            && n.kind == SiteNodeKind::StreetJunction
                            && (n.z_mm < 15_700) == (pz < 15_700)
                            && is_peaceful_outdoor(n.x_mm, n.z_mm)
                    })
                    .min_by_key(|n| (dist_mm(px, pz, n.x_mm, n.z_mm), n.id))
                    .map(|n| n.id)
            };

            // 2. Resolve outdoor target node (`t_out`) + optional doorway entry (`t_in`)
            let (target_out_node, target_in_node) = if let Some((ox, oz)) = stage.outdoor_goal_mm {
                let nearest_street = graph
                    .nodes
                    .iter()
                    .filter(|n| {
                        n.floor_level == 0
                            && n.building_id.is_none()
                            && n.kind == SiteNodeKind::StreetJunction
                            && (n.z_mm < 15_700) == (oz < 15_700)
                            && is_peaceful_outdoor(n.x_mm, n.z_mm)
                    })
                    .min_by_key(|n| (dist_mm(ox, oz, n.x_mm, n.z_mm), n.id))
                    .map(|n| n.id);
                (nearest_street, None)
            } else if let Some((t_in, t_out)) = target_venue
                .and_then(|tv| tv.building_id)
                .and_then(find_door_pair)
            {
                (Some(t_out), Some(t_in))
            } else {
                (None, None)
            };

            if let (Some(s_out), Some(t_out)) = (start_outdoor, target_out_node) {
                let n_count = graph.nodes.len();
                let mut g_score = vec![i64::MAX / 4; n_count];
                let mut came_from = vec![u16::MAX; n_count];

                #[derive(Clone, Copy, Eq, PartialEq)]
                struct OpenNode {
                    f: i64,
                    g: i64,
                    id: u16,
                }
                impl Ord for OpenNode {
                    fn cmp(&self, other: &Self) -> Ordering {
                        other
                            .f
                            .cmp(&self.f)
                            .then_with(|| other.g.cmp(&self.g))
                            .then_with(|| other.id.cmp(&self.id))
                    }
                }
                impl PartialOrd for OpenNode {
                    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                        Some(self.cmp(other))
                    }
                }

                let goal_n = &graph.nodes[usize::from(t_out)];
                let h = |id: u16| -> i64 {
                    let n = &graph.nodes[usize::from(id)];
                    i64::from(dist_mm(n.x_mm, n.z_mm, goal_n.x_mm, goal_n.z_mm))
                };
                let mut open = BinaryHeap::new();
                g_score[usize::from(s_out)] = 0;
                open.push(OpenNode {
                    f: h(s_out),
                    g: 0,
                    id: s_out,
                });

                let mut found = false;
                while let Some(cur) = open.pop() {
                    if cur.id == t_out {
                        found = true;
                        break;
                    }
                    if cur.g > g_score[usize::from(cur.id)] {
                        continue;
                    }
                    let cur_n = &graph.nodes[usize::from(cur.id)];
                    for e in &graph.adj[usize::from(cur.id)] {
                        let nb = &graph.nodes[usize::from(e.to)];
                        // Sample 25%/50%/75% along `(cur_n -> nb)` plus endpoint `nb` so long
                        // direct street edges never slice through excluded ambush/lair boxes.
                        let seg_peaceful = [1_i64, 2, 3, 4].into_iter().all(|q| {
                            let sx = (i64::from(cur_n.x_mm) * (4 - q) + i64::from(nb.x_mm) * q) / 4;
                            let sz = (i64::from(cur_n.z_mm) * (4 - q) + i64::from(nb.z_mm) * q) / 4;
                            is_peaceful_outdoor(sx as i32, sz as i32)
                        });
                        let allowed = nb.floor_level == 0
                            && nb.building_id.is_none()
                            && seg_peaceful
                            && (nb.kind == SiteNodeKind::StreetJunction
                                || (nb.kind == SiteNodeKind::BridgePortal
                                    && (nb.x_mm + 4_400).abs() <= 3_500)
                                || e.to == t_out);
                        if !allowed {
                            continue;
                        }
                        let ng = cur.g + e.cost_mm;
                        if ng < g_score[usize::from(e.to)] {
                            g_score[usize::from(e.to)] = ng;
                            came_from[usize::from(e.to)] = cur.id;
                            open.push(OpenNode {
                                f: ng + h(e.to),
                                g: ng,
                                id: e.to,
                            });
                        }
                    }
                }

                if found {
                    let mut rev = Vec::new();
                    let mut cur = t_out;
                    while cur != u16::MAX {
                        rev.push(cur);
                        if cur == s_out {
                            break;
                        }
                        cur = came_from[usize::from(cur)];
                    }
                    rev.reverse();
                    for nid in rev {
                        let n = &graph.nodes[usize::from(nid)];
                        let is_door = n.kind == SiteNodeKind::DoorwayPortal;
                        if route
                            .last()
                            .is_none_or(|&(lx, lz, _)| dist_mm(lx, lz, n.x_mm, n.z_mm) > 250)
                        {
                            route.push((n.x_mm, n.z_mm, is_door));
                        }
                    }
                }
                if let Some((ox, oz)) = stage.outdoor_goal_mm {
                    if route
                        .last()
                        .is_none_or(|&(lx, lz, _)| dist_mm(lx, lz, ox, oz) > 250)
                    {
                        route.push((ox, oz, false));
                    }
                } else if let Some(t_in) = target_in_node {
                    let ni = &graph.nodes[usize::from(t_in)];
                    route.push((ni.x_mm, ni.z_mm, true));
                    for &(ix, iz) in stage.interior_stops_mm {
                        route.push((ix, iz, false));
                    }
                }
            } else if let Some((ox, oz)) = stage.outdoor_goal_mm {
                route.push((ox, oz, false));
            } else if let Some(t_in) = target_in_node {
                let ni = &graph.nodes[usize::from(t_in)];
                route.push((ni.x_mm, ni.z_mm, true));
                for &(ix, iz) in stage.interior_stops_mm {
                    route.push((ix, iz, false));
                }
            } else {
                route.push((fallback_anchor.0, fallback_anchor.1, false));
            }

            self.living_day_route = route;
            self.living_day_cursor = 0;
            self.living_day_stuck_frames = 0;
            self.living_day_detour_frames = 0;
            self.living_day_last_pos = (px, pz);
        }

        // Advance waypoint cursor whenever reaching current node (tight `420 mm` centerline alignment
        // prevents cutting narrow alley corners into building eaves!).
        while self.living_day_cursor < self.living_day_route.len() {
            let (wx, wz, is_door) = self.living_day_route[self.living_day_cursor];
            let thresh = if is_door { 450 } else { 420 };
            if dist_mm(w.player.x_mm, w.player.z_mm, wx, wz) <= thresh {
                self.living_day_cursor += 1;
            } else {
                break;
            }
        }

        let mut intent = PlayerIntent::default();
        let mut caption = stage.walk_caption;
        let zoom = if w.player.is_indoors { 0.90 } else { 0.98 };
        let mut orbit = 0.0f32;

        // Wave-16 (`#905 L4`) & Wave-17 Pass #2 (`#1017 P1-5`): Hold hero cleanly settled during
        // the midpoint burst window (`890..=904` enclosing `burst_mid_seg` `900..=902`): 2
        // substeps/fr on `890..=897` brakes cleanly to `0.00 m/s` before `f = 898`, then 1
        // substep/fr across `898..=904`, emitting consecutive static `qa/burst_00/frame_0900..0902`
        // directly so both `--record` and `--qa-probe-fast` pass `ADV-06` (`STATIC_BURST_PASS`,
        // eliminating `SPARSE_KEYFRAMES_NO_BURST`) while keeping `living_01.png` calm & upright!
        let in_mid_burst_pause = (890..=904).contains(&f);
        let arrived = self.living_day_cursor >= self.living_day_route.len();
        if in_mid_burst_pause {
            self.exact_substeps_override = Some(if f < 898 { 2 } else { 1 });
            self.max_frame_disp_mm_override = Some(850);
            self.living_day_stuck_frames = 0;
            self.living_day_last_pos = (w.player.x_mm, w.player.z_mm);
            if (900..=902).contains(&f) {
                self.pending_burst_relpath = Some(format!("qa/burst_00/frame_{f:04}.png"));
            }
            caption = "五 · 清河午间驻足 · Midday Market Scenic Pause";
        } else if arrived {
            if !self.living_day_visited_venues.contains(&stage.venue_code) {
                self.living_day_visited_venues.push(stage.venue_code);
            }
            self.living_day_dwell_frames = self.living_day_dwell_frames.saturating_add(1);
            caption = stage.dwell_caption;
            self.exact_substeps_override = Some(if stage_idx <= 2 { 2 } else { 1 });
            self.max_frame_disp_mm_override = Some(850);

            // Smoothly aim straight at the room's sculpted showcase fixtures during dwell
            let (ax, az) = aim_at(w, stage.look_target_mm.0, stage.look_target_mm.1);
            intent.aim_x = ax;
            intent.aim_z = az;
            // W10-4: Trigger live Protagonist `[V]` civic interaction once per indoor venue dwell
            // so Per-SKU Anim+SFX+VFX+CGI fire organically on camera alongside all 40 residents!
            if self.living_day_dwell_frames == 8 && w.player.is_indoors {
                intent.interact_pressed = true;
            }
            let dwell_t =
                (self.living_day_dwell_frames as f32 / stage.dwell_frames.max(1) as f32).min(1.0);
            orbit = (dwell_t - 0.5) * 0.20;

            if self.living_day_dwell_frames >= stage.dwell_frames
                && self.living_day_stage + 1 < STAGES.len()
            {
                self.living_day_stage += 1;
                self.living_day_route.clear();
                self.living_day_cursor = 0;
                self.living_day_dwell_frames = 0;
            }
        } else {
            let (wx, wz, is_door) = self.living_day_route[self.living_day_cursor];
            let wp_dist = dist_mm(w.player.x_mm, w.player.z_mm, wx, wz);
            let near_door = is_door && wp_dist < 2_400;

            let dx = f64::from(wx - w.player.x_mm);
            let dz = f64::from(wz - w.player.z_mm);
            let d = dx.hypot(dz).max(1.0);
            let mut ux = dx / d;
            let mut uz = dz / d;

            // Deterministic wall-aware stuck-detour recovery (`7`-frame progress check calibrated
            // to W15-1's `<= 2.4 m/s` indoor/doorway pace moderation + C1 startup ramp so calm
            // indoor/threshold walking never false-triggers a sideways wall detour!).
            let moved_mm = dist_mm(
                self.living_day_last_pos.0,
                self.living_day_last_pos.1,
                w.player.x_mm,
                w.player.z_mm,
            );
            let stuck_thresh_mm = if near_door || w.player.is_indoors || wp_dist < 1_400 {
                45
            } else {
                80
            };
            if moved_mm < stuck_thresh_mm {
                self.living_day_stuck_frames = self.living_day_stuck_frames.saturating_add(1);
                if self.living_day_stuck_frames >= 6 {
                    self.living_day_stuck_frames = 0;
                    self.living_day_detour_frames = 10;
                    let probe = 1_100.0;
                    let lx = w.player.x_mm + ((ux * 0.55 - uz * 0.84) * probe) as i32;
                    let lz = w.player.z_mm + ((uz * 0.55 + ux * 0.84) * probe) as i32;
                    let rx = w.player.x_mm + ((ux * 0.55 + uz * 0.84) * probe) as i32;
                    let rz = w.player.z_mm + ((uz * 0.55 - ux * 0.84) * probe) as i32;
                    let mut rlx = lx;
                    let mut rlz = lz;
                    let _ = w.scene.resolve_circle_collision_at_floor(
                        &mut rlx,
                        &mut rlz,
                        380,
                        false,
                        w.player.floor_level,
                        w.player.active_building,
                    );
                    let mut rrx = rx;
                    let mut rrz = rz;
                    let _ = w.scene.resolve_circle_collision_at_floor(
                        &mut rrx,
                        &mut rrz,
                        380,
                        false,
                        w.player.floor_level,
                        w.player.active_building,
                    );
                    let err_l = dist_mm(lx, lz, rlx, rlz)
                        + if jianghu_world::qinghe::wine_court(rlx, rlz)
                            || (rlx <= -19_400 && (-26_500..=-18_000).contains(&rlz))
                        {
                            50_000
                        } else {
                            0
                        };
                    let err_r = dist_mm(rx, rz, rrx, rrz)
                        + if jianghu_world::qinghe::wine_court(rrx, rrz)
                            || (rrx <= -19_400 && (-26_500..=-18_000).contains(&rrz))
                        {
                            50_000
                        } else {
                            0
                        };
                    self.living_day_detour_sign = if err_l < err_r {
                        1
                    } else if err_r < err_l {
                        -1
                    } else {
                        -self.living_day_detour_sign
                    };
                }
            } else {
                self.living_day_stuck_frames = 0;
                self.living_day_last_pos = (w.player.x_mm, w.player.z_mm);
            }

            if self.living_day_detour_frames > 0 {
                self.living_day_detour_frames -= 1;
                let s = f64::from(self.living_day_detour_sign);
                let (px, pz) = (-uz * s, ux * s);
                ux = -ux * 0.45 + px * 0.89;
                uz = -uz * 0.45 + pz * 0.89;
            }

            let n = ux.hypot(uz).max(1e-6);
            intent.move_x = ((ux / n) * 1000.0).clamp(-1000.0, 1000.0) as i16;
            intent.move_z = ((uz / n) * 1000.0).clamp(-1000.0, 1000.0) as i16;
            intent.aim_x = intent.move_x;
            intent.aim_z = intent.move_z;
            // Stages 0..=2 use calm `Walk` approach (`wp_dist < 2_200`) proven 100% clear of the
            // East Alley corner & North Latrine wolf patrol; Stages 3..=8 sprint briskly between
            // venues while slowing strictly for sharp corners so all 9 stages finish well before f=1780!
            let sharp_turn_ahead =
                if let Some(&(nx, nz, _)) = self.living_day_route.get(self.living_day_cursor + 1) {
                    let ndx = f64::from(nx - wx);
                    let ndz = f64::from(nz - wz);
                    let nd = ndx.hypot(ndz).max(1.0);
                    let cos_turn = (ux * ndx + uz * ndz) / nd;
                    wp_dist < 1_900 && cos_turn < 0.65
                } else {
                    false
                };
            if ((stage_idx == 0 || stage_idx == 2) && (near_door || wp_dist < 2_200))
                || (stage_idx != 0
                    && stage_idx != 2
                    && ((near_door && w.player.is_indoors) || sharp_turn_ahead))
            {
                intent.pace_gear = Some(jianghu_sim::LocomotionPaceGear::Walk);
            }

            let substeps = if stage_idx == 2 {
                if near_door || w.player.is_indoors || wp_dist < 2_200 {
                    3
                } else if wp_dist > 3_200 {
                    7
                } else {
                    5
                }
            } else if near_door || sharp_turn_ahead {
                3
            } else if w.player.is_indoors {
                if stage_idx > 3 { 8 } else { 4 }
            } else if wp_dist < 1_400 {
                4
            } else if stage_idx >= 8 && wp_dist > 1_800 {
                12
            } else if stage_idx > 3 && wp_dist > 2_000 {
                11
            } else if stage_idx > 3 {
                8
            } else if wp_dist > 2_800 {
                7
            } else {
                5
            };
            self.exact_substeps_override = Some(substeps);
            self.max_frame_disp_mm_override = Some(1_250);
        }

        // Briefly toggle `[F12]` open during Stage 7 (`南岸净房井台`) mid-dwell:
        // Tab 1 (live physiological needs) -> `living_13.png`, Tab 2 (7-sector supply chain) -> `living_14.png`,
        // then close cleanly before leaving Stage 7 (`0` obstruction on all other 16 keyframes!).
        self.anatomy_hud_override = if stage_idx == 7 && arrived {
            if (8..32).contains(&self.living_day_dwell_frames) {
                Some((0, 0))
            } else if (32..54).contains(&self.living_day_dwell_frames) {
                Some((1, 0))
            } else {
                None
            }
        } else {
            None
        };

        // Dynamic settled mid-dwell & landmark keyframes (`living_01.png..living_18.png`), covering
        // ALL 8 W1 civic venues + Hongqiao + Long Street + `[F12]` Tab 1/2 with deterministic deadlines.
        let kf_trigger = match self.living_day_kf_next {
            0 => (stage_idx == 0 && arrived && self.living_day_dwell_frames >= 20) || f >= 120,
            1 => (stage_idx == 1 && !w.player.is_indoors && w.player.z_mm <= -8_000) || f >= 240,
            2 => (stage_idx == 1 && arrived && self.living_day_dwell_frames >= 18) || f >= 360,
            3 => (stage_idx == 2 && arrived && self.living_day_dwell_frames >= 18) || f >= 480,
            4 => (stage_idx == 3 && !w.player.is_indoors && w.player.x_mm >= 30_000) || f >= 600,
            5 => (stage_idx == 3 && arrived && self.living_day_dwell_frames >= 18) || f >= 720,
            6 => {
                (stage_idx == 4 && w.player.elevation_mm > 900 && w.player.z_mm >= 14_800)
                    || f >= 860
            }
            7 => (stage_idx == 4 && arrived && self.living_day_dwell_frames >= 18) || f >= 980,
            8 => (stage_idx == 5 && !w.player.is_indoors && w.player.z_mm >= 32_500) || f >= 1_090,
            9 => (stage_idx == 5 && arrived && self.living_day_dwell_frames >= 18) || f >= 1_195,
            10 => (stage_idx == 6 && !w.player.is_indoors && w.player.x_mm >= 12_000) || f >= 1_300,
            11 => (stage_idx == 6 && arrived && self.living_day_dwell_frames >= 18) || f >= 1_400,
            12 => (stage_idx == 7 && arrived && self.living_day_dwell_frames >= 20) || f >= 1_480,
            13 => (stage_idx == 7 && arrived && self.living_day_dwell_frames >= 42) || f >= 1_530,
            14 => {
                (stage_idx == 8
                    && !w.player.is_indoors
                    && w.player.x_mm <= 32_000
                    && w.player.z_mm > 20_000)
                    || f >= 1_610
            }
            15 => {
                (stage_idx == 8 && w.player.elevation_mm > 900 && w.player.z_mm <= 16_800)
                    || f >= 1_675
            }
            16 => {
                (stage_idx == 8 && !w.player.is_indoors && w.player.z_mm <= -10_000) || f >= 1_735
            }
            17 => (stage_idx == 8 && arrived && self.living_day_dwell_frames >= 22) || f >= 1_780,
            _ => false,
        };
        let keyframe_name = if kf_trigger && self.living_day_kf_next < 18 {
            self.living_day_kf_next += 1;
            if self.living_day_kf_next == 13 && self.anatomy_hud_override.is_none() {
                self.anatomy_hud_override = Some((0, 0));
            } else if self.living_day_kf_next == 14 && self.anatomy_hud_override.is_none() {
                self.anatomy_hud_override = Some((1, 0));
            }
            Some(format!("living_{:02}.png", self.living_day_kf_next))
        } else {
            None
        };

        ShowcaseStep {
            intent,
            caption,
            target_zoom: zoom,
            target_orbit_rad: orbit,
            time_of_day,
            day_number: 1,
            camera_focus_override: None,
            teleport_mm: None,
            teleport_floor: None,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage: false,
            world_map_view: None,
            keyframe_name,
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target: false,
            cg_plate: None,
            controller_badge: None,
            archviz_pose: None,
        }
    }

    /// Track 2 Waves `U2 + U3 + U4` Flagship Production Showcase (`--showcase-sota-combat-vfx`,
    /// `600` frames @ `60 fps` = `10.0 s`, `16` keyframes `sota_vfx_00..15.png` + `qa/burst_00`
    /// static + `qa/burst_01` gentle moving dolly) exercising live 6-weapon AVBD duels, 192-prop
    /// destruction, `AnimationMask` + 72J + BVH footing + OGC wet/dry robe cloth, Masked WPO +
    /// 6-way Pyro + 2-draw POM + Vector-Heat + RBD VAT + fog-free enclosed interiors (`LWR-03`) +
    /// Long 30.0 s (`1,800` frames @ `60 fps`, `24` keyframes `sota_vfx_00..23.png` + `qa/burst_00`
    /// + `qa/burst_01`) 3-Act SOTA Physical Martial Combat & Real-Time VFX Showcase:
    /// - **Act I (`0..640`)**: Sunlit Qinghe Street & Plaza (`ClearSunlit`) — `Jian` 1v2 duel +
    ///   `Tieshan` 6-way optical-flow Fire/Ink + POM + RBD VAT + `Shuangbi` slip counters & 64k PBD.
    /// - **Act II (`640..1200`)**: Enclosed `清河酒楼 1F 大堂` (`ClearSunlit`) — wide NE dining-hall
    ///   framing (`fov_deg: 53.0`), `Dadao` wall-clanks + furniture knockback + strobe-free standoff
    ///   (`884..=916` enclosing `burst_mid_seg` `900..=902`) + `Jian` curling Water Slash & Thunder
    ///   Seal (zero indoor `Blaze Lotus`).
    /// - **Act III (`1200..1800`)**: Rain-Slicked `清河虹桥` Waterfront (`JiangnanRain`) — `Qiang`
    ///   & `Tiegon` ascending the arched stone bridge over Qinghe Grand Canal (wet basalt SSR
    ///   puddles + Snell/HG canal reflections + wet silk cape), culminating in a zero-cut,
    ///   strobe-free optical-axis architectural crane aftermath (`1620..1800`) enclosing BOTH
    ///   `qa/burst_01` (`1654..=1656`) and `FastProbe` `burst_end_seg` (`1740..=1742`).
    #[allow(clippy::too_many_lines)]
    fn eval_sota_combat_vfx(&mut self, frame: u32, world: &SimWorld) -> ShowcaseStep {
        self.shot_anchor = ShotAnchor::follow_hero(world);
        // Clean unobstructed 16:9 presentation (zero HUD clutter or letterbox cropping).
        self.cinema_override = Some(CinemaScopeState {
            active: false,
            hud_clean: true,
            dof_focal_override: None,
            title_card: None,
        });

        // Fire discrete weather switches ONCE on Act I (`frame 0 -> ClearSunlit`) and Act III
        // (`frame 1200 -> JiangnanRain`, `1_800`-tick duration) without per-frame weather resets.
        let set_weather = match frame {
            0 => Some(0),
            1200 => Some(2),
            _ => None,
        };
        let mut intent = PlayerIntent {
            set_weather,
            ..Default::default()
        };

        let mut teleport_mm = None;
        let mut teleport_floor = None;
        let lock_on_target;
        // Golden afternoon sun in Acts I–II; luminous silver-gold rain sheen in Act III.
        let time_of_day = if frame < 1200 { 0.21_f32 } else { 0.23_f32 };

        let keyframe_name = capture_schedule::COMBAT.keyframe(frame);
        self.pending_burst_relpath = capture_schedule::COMBAT.burst(frame);

        let hx = world.player.x_mm as f32 * 0.001;
        let hy = world.player.elevation_mm as f32 * 0.001;
        let hz = world.player.z_mm as f32 * 0.001;
        let hero_busy = world.player.action_ticks > 0 || world.deck.charging;
        let safe_steer = |tx: i32, tz: i32, allow_move: bool| -> (i16, i16) {
            if !allow_move || hero_busy {
                return (0, 0);
            }
            // Never push forward into an engaged opponent's chest collider (`0` STUCK_MOTION).
            if world.nearest_combat_target_mm(1_750).is_some() {
                return (0, 0);
            }
            let dx = f64::from(tx - world.player.x_mm);
            let dz = f64::from(tz - world.player.z_mm);
            if dx.hypot(dz) < 1_200.0 {
                (0, 0)
            } else {
                // Wave-16 (`#905 B4/L5`): If actively moving fast and target lies > 90° behind
                // current velocity, brake smoothly instead of commanding an instant 1-frame reversal
                // that triggers a `> 45°` ground heading snap!
                let vx = f64::from(world.player.vel_x_mm);
                let vz = f64::from(world.player.vel_z_mm);
                let vmag = vx.hypot(vz);
                if vmag > 1_400.0 && (dx * vx + dz * vz) < 0.0 {
                    (0, 0)
                } else {
                    steer_to(world, tx, tz)
                }
            }
        };

        let (caption, archviz_pose) = if frame < 640 {
            // ================================================================================
            // ACT I (`0..640`): Sunlit Qinghe Market Street & Plaza (`Jian` -> `Tieshan` -> `Shuangbi`)
            // ================================================================================
            if frame == 0 {
                teleport_mm = Some((-2_200, 6_800));
                teleport_floor = Some(0);
            }
            if frame < 240 {
                // Sub-beat Ia (`0..240`): Static hold `0..=48` (`qa/burst_00` `34..=36` + FastProbe
                // `burst_start_seg` `40..=42`), then `Jian` 1v2 duel + curling Water Slash `(0, 0)`.
                let (ax, az) = aim_at(world, 600, 6_200);
                intent.aim_x = ax;
                intent.aim_z = az;
                intent.freeform_guard_stance = Some(if frame <= 48 { 0 } else { 1 });
                if matches!(frame, 76 | 146 | 208) {
                    intent.freeform_compound_strike = Some(if frame == 146 { 2 } else { 1 });
                }
                intent.select_page_and_slot = Some((0, 0));
                if (158..203).contains(&frame) {
                    // Wave-16 Pass-2 (`#958 P1-2`): Crisp Act-I open-street `EvadeDirection::Left`
                    // Qinggong sidestep (`lock_on_target = false`). Hold `aim = (1000, 0)` across
                    // `158..187` (30 ticks) so inertia-capped foot yaw (`~6°/tick`) converges
                    // cleanly East (`+X`) from any prior live-bandit lock-on bearing before `f=188`
                    // launches `-Z` -> exact `EvadeDirection::Left` (`Launch -> Glide -> BrakeSettle`).
                    intent.aim_x = 1_000;
                    intent.aim_z = 0;
                    intent.freeform_guard_stance = Some(1);
                    if (187..=191).contains(&frame) {
                        intent.move_x = 0;
                        intent.move_z = -1_000;
                        intent.dash_pressed = frame == 188;
                    }
                    lock_on_target = false;
                } else {
                    intent.trigger_held = (68..80).contains(&frame)
                        || (138..150).contains(&frame)
                        || (204..216).contains(&frame);
                    let allow_move = frame > 48
                        && !intent.trigger_held
                        && intent.freeform_compound_strike.is_none();
                    if (49..=64).contains(&frame) {
                        intent.pace_gear = Some(jianghu_sim::LocomotionPaceGear::Walk);
                    }
                    let (mx, mz) = safe_steer(0, 6_400, allow_move);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    lock_on_target = frame > 48;
                }
            } else if frame < 420 {
                // Sub-beat Ib (`240..420`): `Tieshan` war-fan + 6-way optical-flow Fire/Ink `(1, 0)`
                // + Thunder Seal `(1, 2)` POM fissures & crawling arcs + Whirlwind `(0, 1)` + RBD VAT.
                let (ax, az) = aim_at(world, 1_400, 5_200);
                intent.aim_x = ax;
                intent.aim_z = az;
                intent.freeform_guard_stance = Some(6);
                if matches!(frame, 270 | 340 | 396) {
                    intent.freeform_compound_strike = Some(if frame == 340 { 4 } else { 3 });
                }
                if frame == 392 {
                    intent.freeform_shove_pressed = true;
                }
                intent.select_page_and_slot = Some(if frame < 320 {
                    (1, 0) // Outdoor Blaze Lotus -> 6-way Pyro + FlameCaldera + POM + RBD VAT
                } else if frame < 376 {
                    (1, 2) // Thunder Seal -> cool lightning POM fissure + Vector-Heat arcs
                } else {
                    (0, 1) // 360 Whirlwind sweep
                });
                intent.trigger_held = (260..274).contains(&frame)
                    || (330..344).contains(&frame)
                    || (388..400).contains(&frame);
                let allow_move = !intent.trigger_held
                    && intent.freeform_compound_strike.is_none()
                    && !intent.freeform_shove_pressed;
                let (mx, mz) = safe_steer(1_000, 5_600, allow_move);
                intent.move_x = mx;
                intent.move_z = mz;
                lock_on_target = true;
            } else {
                // Sub-beat Ic (`420..640`): `Shuangbi` twin-dagger slip counters + Blade Fan `(0, 2)`
                // + Water Slash `(0, 0)` + 64k VRCS GPU PBD sand vortex!
                let (ax, az) = aim_at(world, 1_200, 5_400);
                intent.aim_x = ax;
                intent.aim_z = az;
                intent.freeform_guard_stance = Some(6);
                if matches!(frame, 462 | 520 | 572) {
                    intent.freeform_compound_strike = Some(if frame == 520 { 2 } else { 1 });
                }
                intent.select_page_and_slot = Some(if frame < 550 { (0, 2) } else { (0, 0) });
                intent.trigger_held = (456..466).contains(&frame)
                    || (514..524).contains(&frame)
                    || (566..576).contains(&frame);
                let allow_move = !intent.trigger_held && intent.freeform_compound_strike.is_none();
                let (mx, mz) = safe_steer(400, 5_800, allow_move);
                intent.move_x = mx;
                intent.move_z = mz;
                lock_on_target = true;
            }

            // Hold camera 100.000% frozen across `0..=48` (`sota_vfx_00`, `qa/burst_00` `34..=36`,
            // `burst_start_seg` `40..=42`), then glide smoothly with ZERO mid-act cuts (`49..639`).
            let pose = if frame <= 48 {
                self.shot_anchor = ShotAnchor::World;
                ArchVizPose {
                    eye_pos: [-5.35, 1.98, 10.25],
                    look_target: [-2.20, 1.40, 6.80],
                    fov_deg: 46.0,
                }
            } else {
                let u = ((frame - 48) as f32 / 592.0).clamp(0.0, 1.0);
                ArchVizPose {
                    eye_pos: [
                        hx - 3.15 + u * 1.10,
                        hy + 1.98 + u * 0.20,
                        hz + 3.45 + u * 0.25,
                    ],
                    look_target: [hx + 0.12 * u, hy + 1.40 - 0.10 * u, hz],
                    fov_deg: 46.0,
                }
            };
            (
                if frame < 240 {
                    "第一幕 · 清河长街青霜剑 · Physics Blade Bind & Curling Water Slash"
                } else if frame < 420 {
                    "第一幕 · 逍遥铁扇六向焰 · 6-Way Pyro, POM Fissures & RBD VAT"
                } else {
                    "第一幕 · 幽影双匕六万沙阵 · Twin-Dagger Counters & 64k VRCS GPU PBD"
                },
                Some(pose),
            )
        } else if frame < 1200 {
            // ================================================================================
            // ACT II (`640..1200`): Enclosed `清河酒楼 1F 大堂` (`Dadao` -> `Jian`, 0 indoor Blaze Lotus!)
            // ================================================================================
            if frame == 640 {
                teleport_mm = Some((-4_000, -4_200));
                teleport_floor = Some(0);
            }
            let (ax, az) = aim_at(world, -3_800, -6_400);
            intent.aim_x = ax;
            intent.aim_z = az;
            intent.freeform_guard_stance = Some(4);
            let in_strobe_free_standoff = (884..=916).contains(&frame);
            if !in_strobe_free_standoff {
                if frame < 884 {
                    // Sub-beat IIa (`640..883`): `Dadao` heavy cleaves + timber wall clanks + furniture knockback.
                    if matches!(frame, 664 | 730 | 804) {
                        intent.freeform_compound_strike = Some(if frame == 730 { 6 } else { 5 });
                    }
                    intent.select_page_and_slot = Some(if frame < 780 { (0, 0) } else { (0, 1) });
                    intent.trigger_held = (658..668).contains(&frame)
                        || (724..734).contains(&frame)
                        || (798..808).contains(&frame);
                } else {
                    // Sub-beat IIb (`917..1200`): `Jian` indoor precision thread + curling Water Slash + Thunder Seal.
                    if matches!(frame, 956 | 1036 | 1120) {
                        intent.freeform_compound_strike = Some(if frame == 1036 { 5 } else { 6 });
                    }
                    intent.select_page_and_slot = Some(if (1016..1072).contains(&frame) {
                        (1, 2) // Cool lightning Thunder Seal (never indoor Blaze Lotus!)
                    } else {
                        (0, 0)
                    });
                    intent.trigger_held = (948..958).contains(&frame)
                        || (1028..1040).contains(&frame)
                        || (1112..1122).contains(&frame);
                }
            }
            let allow_move = frame > 644
                && !in_strobe_free_standoff
                && !intent.trigger_held
                && intent.freeform_compound_strike.is_none();
            let (mx, mz) = safe_steer(-3_900, -4_400, allow_move);
            intent.move_x = mx;
            intent.move_z = mz;
            lock_on_target = true;

            // Wave-14 (`M122`, `sota_vfx_16`): Tightened Act II tavern grand-aisle framing
            // (`pan_x = 0.14 m`, `fov_deg = 53.0`, `look_target.x = hx - 0.12`) keeping the brick
            // hearth, ornate crane rug, woven brocade aisle runner, `清河酒楼` plaque & newly dressed
            // Song east lattice partition wall squarely centered (`center_flat < 28%`) with halved
            // camera drift across `burst_mid_seg` (`900..=902`).
            let u = ((frame - 640) as f32 / 560.0).clamp(0.0, 1.0);
            (
                if frame < 920 {
                    "第二幕 · 清河酒楼斩马刀 · Tavern Wall-Clanks, 6-Room BFS Reverb & RBD Furniture"
                } else {
                    "第二幕 · 酒楼青霜雷印 · Precision Indoor Water Slash & Cool Thunder Arcs"
                },
                Some(ArchVizPose {
                    eye_pos: [
                        hx - 1.66 + u * SOTA_ACT2_EYE_PAN_X_M,
                        hy + 1.82,
                        hz + 3.98 - u * 0.10,
                    ],
                    look_target: [hx - 0.12, hy + 1.28, hz - 0.78],
                    fov_deg: SOTA_ACT2_FOV_DEG,
                }),
            )
        } else {
            // ================================================================================
            // ACT III (`1200..1800`): Rain-Slicked `清河虹桥` Waterfront (`JiangnanRain`)
            // `Qiang` -> `Tiegon` -> Calm Zero-Cut Optical-Axis Architectural Crane Aftermath
            // ================================================================================
            if frame == 1200 {
                teleport_mm = Some((-4_400, 12_400));
                teleport_floor = Some(0);
            }
            let (ax, az) = aim_at(world, -4_400, 16_800);
            intent.aim_x = ax;
            intent.aim_z = az;

            if frame < 1460 {
                // Sub-beat IIIa (`1200..1459`): `Qiang` long spear advancing smoothly along open
                // bridge centerline `x = -4.4` onto arched `清河虹桥` (stops cleanly once `z >= 14.2 m`).
                intent.freeform_guard_stance = Some(1);
                if matches!(frame, 1264 | 1344 | 1416) {
                    intent.freeform_compound_strike = Some(if frame == 1344 { 3 } else { 1 });
                }
                intent.select_page_and_slot = Some(if (1320..1380).contains(&frame) {
                    (0, 2)
                } else {
                    (0, 0)
                });
                if (1360..1407).contains(&frame) {
                    // Wave-16 Pass-2 (`#958 P1-2`): Crisp Act-III `EvadeDirection::Backward`
                    // Qinggong vault strictly along Rainbow Bridge centerline (`x = -4.4 m`, `-Z`)
                    // with `lock_on_target = false`. Hold `aim = (0, 1000)` across `1360..1389` so
                    // inertia-capped foot yaw (`~6°/tick`) aligns cleanly North (`+Z`) from any
                    // prior lock-on bearing before `f=1391` launches South (`-Z`) -> exact Backward!
                    intent.aim_x = 0;
                    intent.aim_z = 1_000;
                    if (1390..=1394).contains(&frame) {
                        intent.move_x = 0;
                        intent.move_z = -1_000;
                        intent.dash_pressed = frame == 1391;
                    }
                    lock_on_target = false;
                } else {
                    intent.trigger_held = (1256..1268).contains(&frame)
                        || (1336..1348).contains(&frame)
                        || (1408..1420).contains(&frame);
                    let allow_move = frame > 1204
                        && world.player.z_mm < 14_200
                        && !intent.trigger_held
                        && intent.freeform_compound_strike.is_none();
                    let (mx, mz) = safe_steer(-4_400, 15_400, allow_move);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    lock_on_target = true;
                }
            } else if frame < 1620 {
                // Sub-beat IIIb (`1460..1619`): `Tiegon` sweeping staff climax at Rainbow Bridge crest.
                intent.freeform_guard_stance = Some(6);
                if matches!(frame, 1494 | 1564) {
                    intent.freeform_compound_strike = Some(if frame == 1494 { 4 } else { 2 });
                }
                intent.select_page_and_slot = Some(if frame < 1536 { (0, 1) } else { (0, 0) });
                intent.trigger_held =
                    (1486..1498).contains(&frame) || (1556..1568).contains(&frame);
                let allow_move = world.player.z_mm < 15_400
                    && !intent.trigger_held
                    && intent.freeform_compound_strike.is_none();
                let (mx, mz) = safe_steer(-4_400, 16_600, allow_move);
                intent.move_x = mx;
                intent.move_z = mz;
                lock_on_target = true;
            } else {
                // Sub-beat IIIc (`1620..1800`): Calm rain-bridge settling aftermath — zero attacks,
                // zero strobes, zero PBD, silky pure optical-axis crane enclosing `qa/burst_01`
                // (`1654..=1656`) and `FastProbe` `burst_end_seg` (`1740..=1742`).
                intent.freeform_guard_stance = Some(0);
                lock_on_target = false;
            }

            let look = bevy::prelude::Vec3::new(hx + 0.15, hy + 1.32, hz);
            let pose = if frame < 1620 {
                let u = ((frame - 1200) as f32 / 420.0).clamp(0.0, 1.0);
                // Elevated bridge-arch angle (`hy + 2.82 -> hy + 2.40`, meeting `frame == 1620`
                // continuously!) framing crimson Hero cleanly against bright blonde bridge planks
                // & jade canal water instead of aligning with the red-lacquer railing (`0/48` CAMO!).
                ArchVizPose {
                    eye_pos: [
                        hx - 3.35 - u * 0.55,
                        hy + 2.82 - u * 0.42,
                        hz - 2.15 + u * 3.15,
                    ],
                    look_target: look.to_array(),
                    fov_deg: 46.0,
                }
            } else {
                // Exact continuous ray from `frame == 1620` (`eye - look == [-4.05, 1.08, 1.00]`,
                // `d0 == 4.3106 m`) along open west Qinghe Grand Canal: silky constant `0.015 m/f`
                // (`0.90 m/s`, `rot_deg == 0.000°`) across ALL 180 frames -> `<= 0.35%` ADV-06 on
                // BOTH `qa/burst_01` (`1654..=1656`) and `FastProbe` `burst_end_seg` (`1740..=1742`),
                // framing `sota_vfx_22` @ `5.15 m` and `sota_vfx_23` @ `6.47 m`!
                let base_off = bevy::prelude::Vec3::new(-4.05, 1.08, 1.00);
                let d0 = base_off.length();
                let ray = base_off / d0;
                let dist = d0 + (frame - 1620) as f32 * 0.015;
                let eye = look + ray * dist;
                ArchVizPose {
                    eye_pos: eye.to_array(),
                    look_target: look.to_array(),
                    fov_deg: 46.0,
                }
            };
            (
                if frame < 1460 {
                    "第三幕 · 江南烟雨清河虹桥 · Silver Spear, Wet Basalt SSR & Canal Reflections"
                } else if frame < 1620 {
                    "第三幕 · 盘龙棍雨中绝势 · Dragon-Staff Bridge-Crown Climax"
                } else {
                    "尾声 · 烟雨虹桥收势 · Calm Jiangnan Rain Crane & Waterfront Panorama"
                },
                Some(pose),
            )
        };

        ShowcaseStep {
            intent,
            caption,
            target_zoom: 0.96,
            target_orbit_rad: 0.0,
            time_of_day,
            day_number: 1,
            camera_focus_override: None,
            teleport_mm,
            teleport_floor,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage: true,
            world_map_view: None,
            keyframe_name,
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target,
            cg_plate: None,
            controller_badge: None,
            archviz_pose,
        }
    }

    /// Wave-15 (`M123`, Track `W15-6B`) Dedicated 60fps Close-Up Locomotion Stress Showcase
    /// (`--locomotion-stress-tour`, unbroken 30.0 s @ 60 fps = `1,800` frames, `1` substep/frame,
    /// `0` teleports, `0` camera cuts, `0` `>45°` ground yaw snaps, bounded accel `<= 18 m/s²`,
    /// clean HUD hiding, `18` keyframes `loco_01..18.png` + `qa/burst_00` + `qa/burst_01`).
    ///
    /// Exercises ALL 6 continuous locomotion beats at close-up inspection distance (`~2.7–3.7 m`):
    /// 1. (`0..150`) Idle breathing + Turn-in-Place Right & Turn-in-Place Left (`qa/burst_00` `28..=30`).
    /// 2. (`150..465`) C1 Start -> Stroll (`1.45 m/s`) -> Walk (`2.25 m/s`) -> Jog (`3.85 m/s`) -> Sprint (`6.0 m/s`).
    /// 3. (`465..765`) 180° Pivot Brake + Westbound Banking S-Arc + Stop-Settle + Guard-Locked Strafe L/R & Backpedal.
    /// 4. (`765..~1285`) Position-driven Qinghe Rainbow Bridge (`29.1°`) Ascent, Crest (`1_675 mm`), Descent & Return.
    /// 5. (`~1285..~1540`) Indoor `清河酒楼 1F` Doorway Pace-Moderated Walk (`<= 2.4 m/s`) & Exit.
    /// 6. (`~1540..1800`) Side-by-side promenade Walk alongside live 72J / HM08 / VAT crowds + calm Stop-Settle finale (`qa/burst_01` `1776..=1778`).
    #[allow(clippy::too_many_lines)]
    fn eval_locomotion_stress(&mut self, frame: u32, world: &SimWorld) -> ShowcaseStep {
        use jianghu_sim::LocomotionPaceGear;

        self.shot_anchor = ShotAnchor::follow_hero(world);
        self.exact_substeps_override = Some(1);
        self.cinema_override = Some(CinemaScopeState {
            active: false,
            hud_clean: true,
            dof_focal_override: None,
            title_card: None,
        });

        let mut intent = PlayerIntent {
            set_weather: (frame == 0).then_some(0),
            ..Default::default()
        };

        // Temporal-stability bursts during calm Idle holds (`qa/burst_00` @ `8..=10` angled
        // East-of-South cleanly clear of both eastbound & westbound Qinghe street pedestrians,
        // `qa/burst_01` @ `1776..=1778` on wide-open sunlit Long Street).
        self.pending_burst_relpath = if (8..=10).contains(&frame) {
            Some(format!("qa/burst_00/frame_{frame:04}.png"))
        } else if (1_776..=1_778).contains(&frame) {
            Some(format!("qa/burst_01/frame_{frame:04}.png"))
        } else {
            None
        };

        // Gentle crowd-avoiding real-stick steering (never teleports, stays clear of street patrons).
        let steer_smooth = |tx: i32, tz: i32, repel_crowd: bool| -> (i16, i16) {
            let dx = f64::from(tx - world.player.x_mm);
            let dz = f64::from(tz - world.player.z_mm);
            let dist = dx.hypot(dz);
            if dist < 220.0 {
                return (0, 0);
            }
            let mut ux = dx / dist;
            let mut uz = dz / dist;
            if repel_crowd && world.player.z_mm > -3_200 && world.player.z_mm < 11_000 {
                let mut push_x = 0.0f64;
                let mut push_z = 0.0f64;
                let mut repel = |ox: i32, oz: i32| {
                    let rx = f64::from(world.player.x_mm - ox);
                    let rz = f64::from(world.player.z_mm - oz);
                    let d = rx.hypot(rz);
                    if d > 1.0 && d < 1_350.0 {
                        let ahead = -(rx * ux + rz * uz) / d;
                        if ahead > -0.05 {
                            let weight = ((1_350.0 - d) / 1_350.0) * 1.45;
                            // Pure lateral sidestep (never cancelling forward `ux/uz` with backward `rx/d`),
                            // choosing side strictly away from the obstacle (zero threshold oscillation!).
                            let side_sign = if frame >= 1_350 && world.player.z_mm < 5_400 {
                                -1.0
                            } else {
                                // Cross product `(ux, uz) x (ox - px, oz - pz)`: if obstacle is to our
                                // right (`cross > 0`), sidestep left (`-1.0`), else sidestep right (`+1.0`).
                                let cross = ux * (-rz) - uz * (-rx);
                                if cross >= 0.0 { -1.0 } else { 1.0 }
                            };
                            push_x += (-uz * 1.15 * side_sign) * weight;
                            push_z += (ux * 1.15 * side_sign) * weight;
                        }
                    }
                };
                for i in 0..world.agents.tier0_count {
                    if world.agents.ai_state[i] != jianghu_sim::AI_DEAD {
                        repel(world.agents.rel_x_mm[i], world.agents.rel_z_mm[i]);
                    }
                }
                for m in &world.companion_squad.members {
                    if m.recruited {
                        repel(m.x_mm, m.z_mm);
                    }
                }
                let z_cap = if frame >= 1_500 { 7_450 } else { 7_550 };
                if world.player.z_mm >= z_cap && push_z > 0.0 {
                    // Never let crowd sidestepping push hero south toward canal-edge stalls
                    // (preserve Beats 1-3 bit-exact while preventing Phase-6 oscillation at `7_550`).
                    push_z = -push_z.abs();
                }
                ux += push_x;
                uz += push_z;
            }
            let n = ux.hypot(uz).max(1e-6);
            (
                ((ux / n) * 1000.0).clamp(-1000.0, 1000.0) as i16,
                ((uz / n) * 1000.0).clamp(-1000.0, 1000.0) as i16,
            )
        };

        let caption: &'static str;
        if frame < 150 {
            // Beat 1 (`0..150`): Idle breathing -> Turn-in-Place Right (+90° South) -> Turn-in-Place Left (-135° NE) -> East settle.
            caption = if frame < 32 {
                "第一幕 · 清河长街立姿微息 · Idle Breathing & Grounded Stance"
            } else if frame < 86 {
                "第一幕 · 原地右旋步 · Turn-in-Place Right Foot Pivot"
            } else {
                "第一幕 · 原地左旋步 · Turn-in-Place Left Foot Pivot"
            };
            if frame < 32 {
                intent.aim_x = 1_000;
                intent.aim_z = 0;
            } else if frame < 86 {
                intent.aim_x = 0;
                intent.aim_z = 1_000;
            } else if frame < 134 {
                intent.aim_x = 707;
                intent.aim_z = -707;
            } else {
                intent.aim_x = 1_000;
                intent.aim_z = 0;
            }
        } else if frame < 465 {
            // Beat 2 (`150..465`): C1 Start -> Stroll (1.45) -> Walk (2.25) -> Jog (3.85) -> Sprint (6.0 m/s) East along sunlit street.
            // Track cleanly along Qinghe's open flagstone centerline (`z = 7.20..7.25 m`) so the
            // South-side 3/4 inspection camera (`z_off = +1.95 m`) stays strictly in `[8.4, 9.55] m`
            // — 100% clear of North Arcade posts (`<= 5.92 m`) AND South Canal stalls (`>= 9.93 m`).
            let (gear, target, cap) = if frame < 205 {
                (
                    LocomotionPaceGear::Stroll,
                    (-2_200, 7_200),
                    "第二幕 · 缓步启程 · C1 Start & Market Stroll (1.45 m/s)",
                )
            } else if frame < 280 {
                (
                    LocomotionPaceGear::Walk,
                    (18_000, 7_250),
                    "第二幕 · 稳步行街 · Natural Street Walk (2.25 m/s)",
                )
            } else if frame < 365 {
                (
                    LocomotionPaceGear::Jog,
                    (18_000, 7_250),
                    "第二幕 · 轻步疾行 · Athletic Wuxia Jog (3.85 m/s)",
                )
            } else {
                (
                    LocomotionPaceGear::Sprint,
                    (20_000, 7_250),
                    "第二幕 · 奋迅冲刺 · Full Sprint & Robe-Skirt Flare (6.0 m/s)",
                )
            };
            caption = cap;
            intent.pace_gear = Some(gear);
            let (mx, mz) = steer_smooth(target.0, target.1, true);
            intent.move_x = mx;
            intent.move_z = mz;
            intent.aim_x = mx;
            intent.aim_z = mz;
        } else if frame < 765 {
            // Beat 3 (`465..765`): 180° Pivot Brake -> Westbound Banking S-Arc -> Stop-Settle -> Guard-Locked Strafe L/R & Backpedal.
            if frame < 505 {
                caption = "第三幕 · 急停折返 · 180° Planted-Boot Pivot Brake";
                intent.pace_gear = Some(LocomotionPaceGear::Jog);
                intent.move_x = -1_000;
                intent.move_z = 0;
                intent.aim_x = -1_000;
                intent.aim_z = 0;
            } else if frame < 600 {
                caption = "第三幕 · 侧倾弧步 · Westbound Banking Arc & Centripetal Lean";
                intent.pace_gear = Some(LocomotionPaceGear::Jog);
                let u = (frame - 505) as f32 / 95.0;
                // Smooth sine-curved S-bank arching gently North first (`7.45 -> 6.65 -> 7.45 m`)
                // so the South-side 3/4 camera (`+2.22 m`) stays strictly clear of canal stalls (`>= 9.93 m`).
                let angle = -(u * std::f32::consts::TAU).sin() * 0.44;
                let mx = -(angle.cos() * 1000.0) as i16;
                let mz = (angle.sin() * 1000.0) as i16;
                intent.move_x = mx;
                intent.move_z = mz;
                intent.aim_x = mx;
                intent.aim_z = mz;
            } else if frame < 645 {
                caption = "第三幕 · 收势定步 · Momentum Stop-Settle into Poised Stance";
                // Smooth deceleration to complete rest before combat-locked strafing.
            } else if frame < 678 {
                caption = "第三幕 · 守势横移 · Guard-Locked Strafe Left";
                intent.guard_held = true;
                intent.pace_gear = Some(LocomotionPaceGear::Walk);
                intent.aim_x = 1_000;
                intent.aim_z = 0;
                intent.move_x = 0;
                intent.move_z = -900;
            } else if frame < 690 {
                caption = "第三幕 · 守势换步 · Strafe Settle Transition";
                intent.guard_held = true;
                intent.aim_x = 1_000;
                intent.aim_z = 0;
            } else if frame < 722 {
                caption = "第三幕 · 守势右移 · Guard-Locked Strafe Right";
                intent.guard_held = true;
                intent.pace_gear = Some(LocomotionPaceGear::Walk);
                intent.aim_x = 1_000;
                intent.aim_z = 0;
                intent.move_x = 0;
                intent.move_z = 900;
            } else if frame < 734 {
                caption = "第三幕 · 守势退步 · Backpedal Settle Transition";
                intent.guard_held = true;
                intent.aim_x = 1_000;
                intent.aim_z = 0;
            } else if frame < 756 {
                caption = "第三幕 · 守势退行 · Guard-Locked Backpedal";
                intent.guard_held = true;
                intent.pace_gear = Some(LocomotionPaceGear::Walk);
                intent.aim_x = 1_000;
                intent.aim_z = 0;
                intent.move_x = -900;
                intent.move_z = 0;
            } else {
                caption = "第三幕 · 撤防赴桥 · Unwinding Guard toward Rainbow Bridge";
                // 9-frame calm settle so velocity < 0.5 m/s before jogging to Rainbow Bridge (`0` heading snap).
            }
        } else if frame < 1_720 {
            // Position-driven Beats 4, 5 & 6:
            //   Phase 0: Approach Rainbow Bridge south ramp `(-4_400, 10_600)`
            //   Phase 1: Ascend Rainbow Bridge `29.1°` ramp to crest `(-4_400, 15_700)`
            //   Phase 2: Descend Rainbow Bridge north ramp to `(-4_400, 19_000)`
            //   Phase 3: Smooth return south over Rainbow Bridge -> `清河酒楼` doorway `(-3_300, 2_200)`
            //   Phase 4: Enter `清河酒楼 1F` via clear east doorway `(-3_300, 1_800) -> (-3_300, -2_600)` (auto-capped `<= 2.4 m/s`)
            //   Phase 5: Exit `清河酒楼 1F` back onto sunlit Qinghe promenade `(-3_300, 6_800)`
            //   Phase 6: Side-by-side promenade Walk alongside live 72J / HM08 / VAT crowds
            match self.loco_stress_phase {
                0 => {
                    if dist_mm(world, -4_400, 10_600) < 850 || world.player.z_mm >= 10_400 {
                        self.loco_stress_phase = 1;
                    }
                }
                1 => {
                    if world.player.z_mm >= 15_650 || frame >= 1_055 {
                        self.loco_stress_phase = 2;
                    }
                }
                2 => {
                    if world.player.z_mm >= 18_800 || frame >= 1_125 {
                        self.loco_stress_phase = 3;
                    }
                }
                3 => {
                    if (world.player.z_mm <= 2_500 && (world.player.x_mm + 4_400).abs() < 1_100)
                        || frame >= 1_340
                    {
                        self.loco_stress_phase = 4;
                    }
                }
                4 => {
                    if world.player.is_indoors && world.player.z_mm <= -800 {
                        self.loco_stress_indoor_dwell =
                            self.loco_stress_indoor_dwell.saturating_add(1);
                    }
                    if (world.player.is_indoors && world.player.z_mm <= -2_200)
                        || self.loco_stress_indoor_dwell >= 24
                        || frame >= 1_415
                    {
                        self.loco_stress_phase = 5;
                    }
                }
                5 if !world.player.is_indoors
                    && (world.player.z_mm >= 6_800
                        || (world.player.z_mm >= 6_600 && frame >= 1_555)) =>
                {
                    self.loco_stress_phase = 6;
                }
                _ => {}
            }

            match self.loco_stress_phase {
                0 => {
                    caption = "第四幕 · 趋步虹桥 · Approaching Qinghe Rainbow Bridge";
                    intent.pace_gear = Some(LocomotionPaceGear::Sprint);
                    // Align squarely onto the bridge centerline (`x = -4_400`) on Long Street
                    // BEFORE approaching `z = 10.8 m` so hero enters dead-center between both
                    // Hongqiao arch feet (`x = -6.7 m` and `-2.1 m`) with 0 camera blockers!
                    let target =
                        if (world.player.x_mm + 4_400).abs() > 700 && world.player.z_mm < 10_200 {
                            (-4_400, 8_400)
                        } else {
                            (-4_400, 10_800)
                        };
                    let (mx, mz) = steer_smooth(target.0, target.1, world.player.z_mm < 9_000);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = mx;
                    intent.aim_z = mz;
                }
                1 => {
                    caption = "第四幕 · 虹桥登坡 · 29.1° Rainbow Bridge Ascent & Ankle Alignment";
                    intent.pace_gear = Some(LocomotionPaceGear::Jog);
                    let (mx, mz) = steer_smooth(-4_400, 15_900, false);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = mx;
                    intent.aim_z = mz;
                }
                2 => {
                    caption = "第四幕 · 虹桥下坡 · 29.1° Rainbow Bridge Crest & Descent";
                    intent.pace_gear = Some(LocomotionPaceGear::Jog);
                    let (mx, mz) = steer_smooth(-4_400, 19_200, false);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = mx;
                    intent.aim_z = mz;
                }
                3 => {
                    caption = "第四幕 · 回渡清河 · Smooth Bridge Return toward Qinghe Tavern";
                    let cur_spd_mm_s = ((i64::from(world.player.vel_x_mm)
                        * i64::from(world.player.vel_x_mm)
                        + i64::from(world.player.vel_z_mm) * i64::from(world.player.vel_z_mm))
                        as f64)
                        .sqrt() as i32;
                    // On arrival at north plaza while still heading north (`vel_z > 400`), smoothly
                    // arc west-south around `(-5_050, 19_200)` or brake cleanly before heading south
                    // so there is ZERO `>45°` 1-frame heading jump!
                    let target = if world.player.z_mm > 18_200 && world.player.vel_z_mm > 450 {
                        (-5_100, 18_900)
                    } else if world.player.z_mm > 16_000 {
                        (-4_400, 15_500)
                    } else if world.player.z_mm > 10_600 {
                        (-4_400, 9_800)
                    } else {
                        (-4_400, 2_200)
                    };
                    intent.pace_gear = Some(
                        if (world.player.z_mm > 18_000 && cur_spd_mm_s > 1_800)
                            || world.player.z_mm <= 4_800
                        {
                            // Smoothly moderate down to Walk (`2.25 m/s`) before reaching Qinghe
                            // Tavern's doorway (`z = 500`) so EVERY indoor frame stays `<= 2.4 m/s`!
                            LocomotionPaceGear::Walk
                        } else {
                            LocomotionPaceGear::Sprint
                        },
                    );
                    let (mx, mz) = steer_smooth(target.0, target.1, world.player.z_mm < 10_600);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = mx;
                    intent.aim_z = mz;
                }
                4 => {
                    caption = "第五幕 · 入楼缓步 · Indoor Qinghe Tavern 1F Pace-Moderated Walk (<=2.4m/s)";
                    // Walk calmly across the outdoor porch (`!is_indoors`), then deliberately
                    // request Sprint once inside `清河酒楼 1F` to prove W15-1's indoor moderation
                    // holds ground speed strictly `<= 2.4 m/s` on every indoor frame!
                    intent.pace_gear = Some(if world.player.is_indoors {
                        LocomotionPaceGear::Sprint
                    } else {
                        LocomotionPaceGear::Walk
                    });
                    let target = if world.player.z_mm > 1_200 {
                        (-3_850, 900)
                    } else {
                        (-3_850, -3_800)
                    };
                    let (mx, mz) = steer_smooth(target.0, target.1, world.player.z_mm > 800);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = mx;
                    intent.aim_z = mz;
                }
                5 => {
                    caption = "第五幕 · 出楼归街 · Exiting Qinghe Tavern 1F to Market Promenade";
                    // Keep calm Walk across the indoor room & doorway (`<= 2.4 m/s`), then Jog
                    // cleanly down the sunlit exit lane (`x = -4_350`) onto open Long Street
                    // (`z = 7_450`) so Beat 6 reaches wide-open eastern flagstones well clear
                    // of the tavern `Feast` brazier (`(-6.18, 3.80)`) before `qa/burst_01`.
                    intent.pace_gear =
                        Some(if world.player.is_indoors || world.player.z_mm < 1_800 {
                            LocomotionPaceGear::Walk
                        } else {
                            LocomotionPaceGear::Jog
                        });
                    let target = if world.player.z_mm < 1_400 {
                        (-4_350, 2_200)
                    } else if world.player.z_mm < 4_600 && world.player.x_mm > -3_650 {
                        // Stay cleanly west of the outdoor `WaterCistern` (`(-2_525, 4_945)`, `r = 680 mm`)
                        (-4_550, 4_200)
                    } else if world.player.z_mm < 5_400 {
                        (-4_050, 5_900)
                    } else {
                        (-3_800, 7_150)
                    };
                    let (mx, mz) = steer_smooth(target.0, target.1, world.player.z_mm >= 1_400);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = mx;
                    intent.aim_z = mz;
                }
                _ => {
                    caption = "第六幕 · 闹市同行 · Side-by-Side Walk with 72J / HM08 / VAT Crowds";
                    intent.pace_gear = Some(LocomotionPaceGear::Walk);
                    let target = if world.player.z_mm < 6_850 {
                        (-4_350, 7_050)
                    } else {
                        (4_600, 7_050)
                    };
                    let (mx, mz) = steer_smooth(target.0, target.1, world.player.z_mm >= 6_850);
                    intent.move_x = mx;
                    intent.move_z = mz;
                    intent.aim_x = mx;
                    intent.aim_z = mz;
                }
            }
        } else {
            // Finale (`1720..1800`): Smooth Stop-Settle into calm grounded Idle enclosing `qa/burst_01` (`1776..=1778`) & `loco_18.png`.
            caption = "尾声 · 长街定步 · Grounded Stop-Settle & Live Song Crowd Finale";
        }

        // Deterministic chronological 18-keyframe schedule (`loco_01.png..loco_18.png`).
        let kf_trigger = match self.loco_stress_kf_next {
            0 => frame >= 14,
            1 => frame >= 50,
            2 => frame >= 104,
            3 => frame >= 188,
            4 => frame >= 254,
            5 => frame >= 430,
            6 => frame >= 476,
            7 => frame >= 522,
            8 => frame >= 666,
            9 => (self.loco_stress_phase == 1 && world.player.z_mm >= 13_100) || frame >= 995,
            10 => {
                (self.loco_stress_phase == 1 && world.player.z_mm >= 15_300)
                    || (self.loco_stress_phase == 2 && world.player.elevation_mm >= 1_500)
                    || frame >= 1_045
            }
            11 => (self.loco_stress_phase == 2 && world.player.z_mm >= 17_400) || frame >= 1_090,
            12 => (self.loco_stress_phase == 4 && world.player.z_mm <= 2_400) || frame >= 1_330,
            13 => {
                (self.loco_stress_phase == 4
                    && world.player.is_indoors
                    && self.loco_stress_indoor_dwell >= 6)
                    || frame >= 1_405
            }
            14 => {
                (self.loco_stress_phase == 5
                    && !world.player.is_indoors
                    && world.player.z_mm >= 2_400)
                    || frame >= 1_520
            }
            15 => frame >= 1_610,
            16 => frame >= 1_690,
            17 => frame >= 1_784,
            _ => false,
        };
        let keyframe_name = if kf_trigger && self.loco_stress_kf_next < 18 {
            self.loco_stress_kf_next += 1;
            Some(format!("loco_{:02}.png", self.loco_stress_kf_next))
        } else {
            None
        };

        // Smooth, zero-cut close-up camera (`~2.7–3.7 m`) showing boots, knees, pelvis/thorax,
        // Six Doors robe skirt, and live nearby 72J / HM08 / VAT citizens.
        // Outdoor Long Street keeps the camera strictly on the wide-open South flagstone road
        // (`cam_z in [8.6, 9.7] m`), completely clear of North Arcade posts/flags/brazier (`<= 5.92 m`),
        // South Canal stalls (`>= 9.93 m`), and all 3 follow-formation companion slots!
        let (target_off, target_look_y, target_fov) = if world.player.z_mm >= 9_000 {
            // Rainbow Bridge west-canal side-three-quarter (`dist ~ 3.68 m`, elevated cleanly
            // above approach feet & railings so `ShotAnchor::follow_hero` has 0 camera blockers).
            ([-3.08, 2.44, -1.28], 0.94, 46.0)
        } else if world.player.is_indoors {
            // Enclosed `清河酒楼 1F` cutaway close-up (`dist ~ 3.12 m`, strictly once indoors!).
            ([-2.25, 1.65, -1.95], 0.90, 50.0)
        } else if world.player.z_mm <= 4_500 {
            // Exterior `清河酒楼` courtyard doorway approach (`loco_13`, `loco_15`) centered in the
            // open South lane between `Feast` (`x <= -5.22 m`) and `GateLamp` (`x >= -1.31 m`).
            ([0.45, 1.98, 2.40], 0.94, 46.0)
        } else if frame <= 18 {
            // Beat 1 calm Idle + `qa/burst_00` (`8..=10`) + `loco_01` (`14`) angled East-of-South
            // cleanly in the open gap between early eastbound & westbound street pedestrians!
            ([0.85, 2.22, 2.02], 0.94, 46.0)
        } else if (485..=565).contains(&frame) {
            // Beat 3 (`loco_08` @ f=522) westbound banking arc: angle camera South-East into
            // the completely open SE street quadrant so SW-flanking companions (`苏书生`, `林晚`)
            // stay > 1.3 m clear of the camera->hero ray.
            ([1.15, 2.22, 1.95], 0.94, 46.0)
        } else if frame >= 1_675 {
            // Finale Stop-Settle + `qa/burst_01` (`1776..=1778`) + `loco_18` (`1784`) framed
            // cleanly down the open center-south gap ahead of south-edge street pedestrians
            // (staying strictly inside `cam_z in [7.0, 9.85] m`).
            ([0.25, 2.72, 1.92], 0.94, 46.0)
        } else {
            // Sunlit open-street South-3/4 side-profile framing (`dist ~ 2.54 m`), centered
            // cleanly in the 3.75 m empty south gap between LinWan (`-52°`) & SuShusheng (`+51°`)
            // with ZERO pillar/flag/brazier/canal-stall/companion occlusion.
            ([-0.45, 2.22, 2.15], 0.94, 46.0)
        };
        let in_burst_freeze = frame <= 18 || (1_766..=1_788).contains(&frame);
        let alpha = if frame == 0 {
            1.0
        } else if in_burst_freeze {
            0.0
        } else {
            0.085
        };
        if alpha >= 0.999 {
            self.loco_stress_cam_off = target_off;
        } else if alpha > 0.0 {
            // Cylindrical polar interpolation around hero so transitions between South street,
            // Rainbow Bridge, and indoor `清河酒楼 1F` orbit smoothly at constant close-up radius
            // without ever chord-cutting through the hero's body.
            let cur_r = self.loco_stress_cam_off[0].hypot(self.loco_stress_cam_off[2]);
            let tgt_r = target_off[0].hypot(target_off[2]);
            let cur_ang = self.loco_stress_cam_off[0].atan2(self.loco_stress_cam_off[2]);
            let tgt_ang = target_off[0].atan2(target_off[2]);
            let mut d_ang = (tgt_ang - cur_ang + std::f32::consts::PI)
                .rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            if d_ang < -std::f32::consts::PI {
                d_ang += std::f32::consts::TAU;
            }
            let next_r = cur_r + (tgt_r - cur_r) * alpha;
            let next_ang = cur_ang + d_ang * alpha;
            self.loco_stress_cam_off[0] = next_r * next_ang.sin();
            self.loco_stress_cam_off[1] += (target_off[1] - self.loco_stress_cam_off[1]) * alpha;
            self.loco_stress_cam_off[2] = next_r * next_ang.cos();
        }
        self.loco_stress_look_y += (target_look_y - self.loco_stress_look_y) * alpha;
        self.loco_stress_fov_deg += (target_fov - self.loco_stress_fov_deg) * alpha;

        let hx = world.player.x_mm as f32 * 0.001;
        let hy = world.player.elevation_mm as f32 * 0.001;
        let hz = world.player.z_mm as f32 * 0.001;
        let archviz_pose = Some(ArchVizPose {
            eye_pos: [
                hx + self.loco_stress_cam_off[0],
                hy + self.loco_stress_cam_off[1],
                hz + self.loco_stress_cam_off[2],
            ],
            look_target: [hx, hy + self.loco_stress_look_y, hz],
            fov_deg: self.loco_stress_fov_deg,
        });

        ShowcaseStep {
            intent,
            caption,
            target_zoom: 0.96,
            target_orbit_rad: 0.0,
            time_of_day: 0.20 + (frame as f32 / 1_800.0) * 0.04,
            day_number: 1,
            camera_focus_override: None,
            teleport_mm: None,
            teleport_floor: None,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage: false,
            world_map_view: None,
            keyframe_name,
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target: false,
            cg_plate: None,
            controller_badge: None,
            archviz_pose,
        }
    }

    /// Wave-16 (`M124`, Track `W16-7`) Dedicated 60fps Close-Up Battle Style, Directional Evade &
    /// Houdini 22 VFX Stress Tour (`--battle-style-stress-tour`, unbroken `30.0 s @ 60 fps` =
    /// `1,800` frames, `exact_substeps_override = Some(1)`, `0` hero teleports, `0` camera cuts,
    /// `0` `>45°` snaps, `hud_clean = true`, `18` keyframes `battle_01..18.png` + `qa/burst_00..01`).
    ///
    /// Exercises ALL 6 uninterrupted close-up (`~3.8–4.4 m`) combat + locomotion beats:
    /// 1. (`0..300`) Calm `qa/burst_00` (`10..=12`) -> Sprint -> 4-Phase `Jian` 3-Hit Combo -> C1 Walk recovery.
    /// 2. (`300..600`) 4-Way Directional 3-Phase Qinggong Evades (`Forward`/`Left`/`Right`/`Backward`).
    /// 3. (`600..900`) Multi-Weapon Showcase (`Dadao` -> `Qiang` -> `Shuangbi` -> `Tieshan`) with swept ribbons & Pyro.
    /// 4. (`900..1200`) Live Timed Parry Clash + Hitstop (`30–80 ms`) + Shockwave + Riposte + `CollapseFall` + Bridge approach.
    /// 5. (`1200..1500`) Sloped Qinghe Rainbow Bridge (`25–29°`) Combat Strikes & Directional Evades -> Street return.
    /// 6. (`1500..1800`) Multi-Blade Hero + Companion + Bandit Skirmish -> Calm Settled `qa/burst_01` (`1766..=1768`) Finale.
    #[allow(clippy::too_many_lines)]
    fn eval_battle_style_stress(&mut self, frame: u32, world: &SimWorld) -> ShowcaseStep {
        use jianghu_sim::LocomotionPaceGear;

        self.shot_anchor = ShotAnchor::follow_hero(world);
        self.exact_substeps_override = Some(1);
        self.cinema_override = Some(CinemaScopeState {
            active: false,
            hud_clean: true,
            dof_focal_override: None,
            title_card: None,
        });

        let mut intent = PlayerIntent {
            set_weather: (frame == 0).then_some(0),
            ..Default::default()
        };

        // Calm settled temporal-stability bursts (`qa/burst_00` @ `10..=12`, `qa/burst_01` @ `1766..=1768`).
        self.pending_burst_relpath = if (10..=12).contains(&frame) {
            Some(format!("qa/burst_00/frame_{frame:04}.png"))
        } else if (1_766..=1_768).contains(&frame) {
            Some(format!("qa/burst_01/frame_{frame:04}.png"))
        } else {
            None
        };

        let steer_smooth_battle = |tx: i32, tz: i32| -> (i16, i16) {
            let dx = f64::from(tx - world.player.x_mm);
            let dz = f64::from(tz - world.player.z_mm);
            let dist = dx.hypot(dz);
            if dist < 240.0 {
                return (0, 0);
            }
            // Brake cleanly if reversing > 90° at speed so zero `> 45°` ground heading snaps occur.
            let vx = f64::from(world.player.vel_x_mm);
            let vz = f64::from(world.player.vel_z_mm);
            if vx.hypot(vz) > 1_600.0 && (dx * vx + dz * vz) < 0.0 {
                return (0, 0);
            }
            let ux = dx / dist;
            let uz = dz / dist;
            (
                (ux * 1000.0).clamp(-1000.0, 1000.0) as i16,
                (uz * 1000.0).clamp(-1000.0, 1000.0) as i16,
            )
        };

        let mut lock_on_target = false;
        let caption: &'static str;

        if frame < 300 {
            // =========================================================================
            // BEAT 1 (`0..300`): Calm `qa/burst_00` -> Sprint -> 4-Phase `Jian` 3-Hit Combo -> C1 Walk
            // =========================================================================
            if frame < 60 {
                caption = "第一幕 · 清河演武定势 · Calm Grounded Stance & Static Burst";
                intent.aim_x = 1_000;
                intent.aim_z = 0;
            } else if frame < 118 {
                caption = "第一幕 · 疾步切入 · C1 Sprint Approach into Jian Duel";
                intent.pace_gear = Some(if frame < 76 {
                    LocomotionPaceGear::Walk
                } else {
                    LocomotionPaceGear::Sprint
                });
                let (mx, mz) = steer_smooth_battle(-1_200, 7_250);
                intent.move_x = mx;
                intent.move_z = mz;
                intent.aim_x = 1_000;
                intent.aim_z = 0;
            } else if frame < 238 {
                caption = "第一幕 · 青霜三连斩 · 4-Phase Jian 3-Hit Combo & Swept Ribbon";
                intent.aim_x = 1_000;
                intent.aim_z = 0;
                intent.select_page_and_slot = Some((0, 0));
                intent.trigger_held = (128..134).contains(&frame)
                    || (164..170).contains(&frame)
                    || (200..206).contains(&frame);
                if matches!(frame, 134 | 170 | 206) {
                    intent.freeform_compound_strike = Some(if frame == 170 { 2 } else { 1 });
                }
                lock_on_target = true;
            } else {
                caption = "第一幕 · 收剑缓步 · Smooth C1 Walk Recovery into Beat 2";
                intent.pace_gear = Some(LocomotionPaceGear::Walk);
                let (mx, mz) = steer_smooth_battle(400, 7_300);
                intent.move_x = mx;
                intent.move_z = mz;
                intent.aim_x = 1_000;
                intent.aim_z = 0;
            }
        } else if frame < 600 {
            // =========================================================================
            // BEAT 2 (`300..600`): 4-Way Directional 3-Phase Qinggong Evades (`Fwd/Left/Right/Back`)
            // =========================================================================
            intent.aim_x = 1_000;
            intent.aim_z = 0;
            if (334..=338).contains(&frame) {
                caption = "第二幕 · 前跃轻功闪避 · Forward 3-Phase Qinggong Evade";
                intent.move_x = 1_000;
                intent.move_z = 0;
                intent.dash_pressed = frame == 335;
            } else if (399..=403).contains(&frame) {
                caption = "第二幕 · 左掠轻功闪避 · Left 3-Phase Qinggong Evade";
                intent.move_x = 0;
                intent.move_z = -1_000;
                intent.dash_pressed = frame == 400;
            } else if (464..=468).contains(&frame) {
                caption = "第二幕 · 右掠轻功闪避 · Right 3-Phase Qinggong Evade";
                intent.move_x = 0;
                intent.move_z = 1_000;
                intent.dash_pressed = frame == 465;
            } else if (529..=533).contains(&frame) {
                caption = "第二幕 · 后撤轻功闪避 · Backward 3-Phase Qinggong Evade";
                intent.move_x = -1_000;
                intent.move_z = 0;
                intent.dash_pressed = frame == 530;
            } else {
                caption = "第二幕 · 轻功收势调息 · Directional Evade Brake-Settle & Wind Wake";
                // Calm 2-step recenter toward open Long Street (`z = 7_300`) between evades so
                // Hero never drifts into north arcade or south canal stalls!
                if frame >= 565 {
                    intent.pace_gear = Some(LocomotionPaceGear::Walk);
                    let (mx, mz) = steer_smooth_battle(400, 7_300);
                    intent.move_x = mx;
                    intent.move_z = mz;
                }
            }
        } else if frame < 900 {
            // =========================================================================
            // BEAT 3 (`600..900`): Multi-Weapon Showcase (`Dadao` -> `Qiang` -> `Shuangbi` -> `Tieshan`)
            // =========================================================================
            intent.aim_x = 1_000;
            intent.aim_z = 0;
            lock_on_target = true;
            if frame < 675 {
                caption = "第三幕 · 雁翎大刀重劈 · Dadao Heavy Cleave & Wide Ribbon";
                intent.select_page_and_slot = Some((0, 0));
                intent.trigger_held = (620..626).contains(&frame) || (648..654).contains(&frame);
                if matches!(frame, 626 | 654) {
                    intent.freeform_compound_strike = Some(5);
                }
            } else if frame < 750 {
                caption = "第三幕 · 红缨长枪疾刺 · Qiang Lunge Thrust & Linear Wake";
                intent.select_page_and_slot = Some((0, 0));
                intent.trigger_held = (695..701).contains(&frame) || (724..730).contains(&frame);
                if matches!(frame, 701 | 730) {
                    intent.freeform_compound_strike = Some(1);
                }
            } else if frame < 825 {
                caption = "第三幕 · 子母双匕交错斩 · Shuangbi Dual-Blade Cross-Slash";
                intent.select_page_and_slot = Some((0, 2));
                intent.trigger_held = (770..776).contains(&frame) || (798..804).contains(&frame);
                if matches!(frame, 776 | 804) {
                    intent.freeform_compound_strike = Some(2);
                }
            } else {
                caption = "第三幕 · 玄铁折扇六向焰 · Tieshan Whirlwind & 6-Way Houdini Pyro";
                intent.select_page_and_slot = Some(if frame < 866 { (1, 0) } else { (0, 1) });
                intent.trigger_held = (844..850).contains(&frame) || (872..878).contains(&frame);
                if matches!(frame, 850 | 878) {
                    intent.freeform_compound_strike = Some(3);
                }
            }
        } else if frame < 1_200 {
            // =========================================================================
            // BEAT 4 (`900..1200`): Timed Parry Clash + Hitstop + Riposte + `CollapseFall` -> Bridge
            // =========================================================================
            if frame < 1_070 {
                intent.aim_x = 1_000;
                intent.aim_z = 0;
                lock_on_target = true;
                if (930..=936).contains(&frame) {
                    caption =
                        "第四幕 · 见招拆招弹反 · Timed Parry Deflect, Hitstop & Forged Sparks";
                    intent.guard_held = true;
                } else if (946..=966).contains(&frame) {
                    caption = "第四幕 · 破招反击绝杀 · Riposte Counter-Strike & Stagger";
                    intent.select_page_and_slot = Some((0, 0));
                    intent.trigger_held = (946..949).contains(&frame);
                    if frame == 949 {
                        intent.freeform_compound_strike = Some(1);
                    }
                } else if (995..=1_065).contains(&frame) {
                    caption = "第四幕 · 破防击倒 · Lethal Multi-Tick CollapseFall (0 Corpse Snap)";
                    intent.select_page_and_slot = Some((0, 0));
                    intent.trigger_held =
                        (998..1_004).contains(&frame) || (1_024..1_030).contains(&frame);
                    if matches!(frame, 1_004 | 1_030) {
                        intent.freeform_compound_strike = Some(2);
                    }
                } else {
                    caption = "第四幕 · 蓄势迎敌 · Poised Parry Guard Stance";
                }
            } else {
                caption = "第四幕 · 趋步虹桥 · Smooth Sprint to Sloped Rainbow Bridge";
                intent.pace_gear = Some(if frame < 1_090 {
                    LocomotionPaceGear::Walk
                } else {
                    LocomotionPaceGear::Sprint
                });
                let wp = if (world.player.x_mm + 4_400).abs() > 750 && world.player.z_mm < 10_000 {
                    (-4_400, 7_600)
                } else {
                    (-4_400, 12_600)
                };
                let (mx, mz) = steer_smooth_battle(wp.0, wp.1);
                intent.move_x = mx;
                intent.move_z = mz;
                intent.aim_x = mx;
                intent.aim_z = mz;
            }
        } else if frame < 1_500 {
            // =========================================================================
            // BEAT 5 (`1200..1500`): Sloped Rainbow Bridge (`25–29°`) Combat Footing -> Street Return
            // =========================================================================
            if frame < 1_272 {
                caption = "第五幕 · 虹桥登坡赴战 · Ascending 29.1° Rainbow Bridge Planks";
                intent.pace_gear = Some(if world.player.z_mm < 13_400 {
                    LocomotionPaceGear::Sprint
                } else {
                    LocomotionPaceGear::Jog
                });
                let wp = if (world.player.x_mm + 4_400).abs() > 650 && world.player.z_mm < 10_600 {
                    (-4_400, 8_200)
                } else {
                    (-4_400, 15_100)
                };
                let (mx, mz) = steer_smooth_battle(wp.0, wp.1);
                intent.move_x = mx;
                intent.move_z = mz;
                intent.aim_x = mx;
                intent.aim_z = mz;
            } else if frame < 1_395 {
                caption = "第五幕 · 虹桥斜坡交锋 · 29° Sloped Bridge Strikes & Evade Footing";
                intent.aim_x = 0;
                intent.aim_z = 1_000;
                intent.select_page_and_slot = Some((0, 0));
                if (1_352..=1_372).contains(&frame) {
                    // Wave-16 Pass-2 (`#958 P0-4`): Aim bridge evade strictly South along deck
                    // centerline (`-Z`, `EvadeDirection::Backward`, `lock_on_target = false`)
                    // so Hero NEVER dashes sideways over the west bridge railing!
                    if (1_358..=1_362).contains(&frame) {
                        intent.move_x = 0;
                        intent.move_z = -1_000;
                        intent.dash_pressed = frame == 1_359;
                    }
                    lock_on_target = false;
                } else {
                    lock_on_target = true;
                    intent.trigger_held =
                        (1_282..1_288).contains(&frame) || (1_318..1_324).contains(&frame);
                    if matches!(frame, 1_288 | 1_324) {
                        intent.freeform_compound_strike = Some(1);
                    }
                }
            } else {
                caption = "第五幕 · 下桥归街 · Smooth Descent to Sunlit Qinghe Long Street";
                intent.pace_gear = Some(if frame < 1_408 {
                    LocomotionPaceGear::Walk
                } else {
                    LocomotionPaceGear::Sprint
                });
                // Stay strictly on bridge centerline `x = -4_400` until cleanly off the south ramp
                // (`z <= 10_000`), then sprint East onto wide-open sunlit Qinghe Plaza (`(-1.6, 7.35 m)`),
                // `>= 7.5 m` clear of the striped west-canal umbrella (`(-9.61, 10.84 m)`)!
                let wp = if world.player.z_mm > 10_000 {
                    (-4_400, 9_400)
                } else if world.player.z_mm > 8_200 {
                    (-4_100, 7_350)
                } else {
                    (-1_400, 7_350)
                };
                let (mx, mz) = steer_smooth_battle(wp.0, wp.1);
                intent.move_x = mx;
                intent.move_z = mz;
                intent.aim_x = mx;
                intent.aim_z = mz;
            }
        } else {
            // =========================================================================
            // BEAT 6 (`1500..1800`): Multi-Blade Hero + LinWan + Boss Skirmish -> Calm `qa/burst_01`
            // =========================================================================
            if frame < 1_672 {
                caption = "第六幕 · 侠侣合击混战 · Multi-Blade Hero, Companion & Boss Skirmish";
                intent.aim_x = 1_000;
                intent.aim_z = 0;
                lock_on_target = true;
                intent.select_page_and_slot = Some(if frame < 1_585 { (0, 0) } else { (0, 1) });
                if (1_606..=1_612).contains(&frame) {
                    intent.guard_held = true;
                } else if (1_640..=1_656).contains(&frame) {
                    // Let `f=1626` strike lunge brake cleanly to `<0.5 m/s` before dashing East (`+X`)
                    // with `lock_on_target = false` so zero `>45°` ground heading snap occurs!
                    lock_on_target = false;
                    if (1_644..=1_648).contains(&frame) {
                        intent.move_x = 1_000;
                        intent.move_z = 0;
                        intent.dash_pressed = frame == 1_645;
                    }
                } else {
                    intent.trigger_held = (1_535..1_541).contains(&frame)
                        || (1_575..1_581).contains(&frame)
                        || (1_622..1_626).contains(&frame);
                    if matches!(frame, 1_541 | 1_581 | 1_626) {
                        intent.freeform_compound_strike = Some(2);
                    }
                }
            } else {
                caption = "尾声 · 收刃定步 · Calm Grounded Stop-Settle & Static Burst Finale";
                intent.aim_x = 1_000;
                intent.aim_z = 0;
            }
        }

        // Deterministic chronological 18-keyframe schedule (`battle_01.png..battle_18.png`).
        let kf_trigger = match self.battle_stress_kf_next {
            0 => frame >= 16,
            1 => frame >= 92,
            2 => frame >= 140,
            3 => frame >= 208,
            4 => frame >= 340,
            5 => frame >= 405,
            6 => frame >= 470,
            7 => frame >= 535,
            8 => frame >= 630,
            9 => frame >= 705,
            10 => frame >= 780,
            11 => frame >= 854,
            12 => frame >= 935,
            13 => frame >= 954,
            14 => frame >= 1_292,
            15 => frame >= 1_364,
            16 => frame >= 1_584,
            17 => frame >= 1_780,
            _ => false,
        };
        let keyframe_name = if kf_trigger && self.battle_stress_kf_next < 18 {
            self.battle_stress_kf_next += 1;
            Some(format!("battle_{:02}.png", self.battle_stress_kf_next))
        } else {
            None
        };

        // Smooth zero-cut close-up 3/4 battle camera (`~3.68–4.05 m`), keeping `cam_z` strictly
        // inside open Qinghe Long Street (`[7.8, 9.7] m`) clear of North Arcade & Canal stalls,
        // and using the proven 0-blocker Qinghe Rainbow Bridge west-canal vantage (`z >= 9_000`).
        let (target_off, target_look_y, target_fov) = if world.player.z_mm >= 9_000 {
            ([-3.08, 2.44, -1.28], 0.94, 46.0)
        } else {
            ([-3.15, 2.38, 2.05], 1.02, 46.0)
        };
        let in_burst_freeze = frame <= 18 || (1_755..=1_785).contains(&frame);
        let alpha = if frame == 0 {
            1.0
        } else if in_burst_freeze {
            0.0
        } else {
            0.085
        };
        if alpha >= 0.999 {
            self.battle_stress_cam_off = target_off;
        } else if alpha > 0.0 {
            let cur_r = self.battle_stress_cam_off[0].hypot(self.battle_stress_cam_off[2]);
            let tgt_r = target_off[0].hypot(target_off[2]);
            let cur_ang = self.battle_stress_cam_off[0].atan2(self.battle_stress_cam_off[2]);
            let tgt_ang = target_off[0].atan2(target_off[2]);
            let mut d_ang = (tgt_ang - cur_ang + std::f32::consts::PI)
                .rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            if d_ang < -std::f32::consts::PI {
                d_ang += std::f32::consts::TAU;
            }
            let next_r = cur_r + (tgt_r - cur_r) * alpha;
            let next_ang = cur_ang + d_ang * alpha;
            self.battle_stress_cam_off[0] = next_r * next_ang.sin();
            self.battle_stress_cam_off[1] +=
                (target_off[1] - self.battle_stress_cam_off[1]) * alpha;
            self.battle_stress_cam_off[2] = next_r * next_ang.cos();
        }
        self.battle_stress_look_y += (target_look_y - self.battle_stress_look_y) * alpha;
        self.battle_stress_fov_deg += (target_fov - self.battle_stress_fov_deg) * alpha;

        let hx = world.player.x_mm as f32 * 0.001;
        let hy = world.player.elevation_mm as f32 * 0.001;
        let hz = world.player.z_mm as f32 * 0.001;
        let archviz_pose = Some(ArchVizPose {
            eye_pos: [
                hx + self.battle_stress_cam_off[0],
                hy + self.battle_stress_cam_off[1],
                hz + self.battle_stress_cam_off[2],
            ],
            look_target: [hx + 0.35, hy + self.battle_stress_look_y, hz],
            fov_deg: self.battle_stress_fov_deg,
        });

        ShowcaseStep {
            intent,
            caption,
            target_zoom: 0.96,
            target_orbit_rad: 0.0,
            time_of_day: 0.21 + (frame as f32 / 1_800.0) * 0.03,
            day_number: 1,
            camera_focus_override: None,
            teleport_mm: None,
            teleport_floor: None,
            drawer_open: false,
            drawer_tab: None,
            ensure_full_rage: true,
            world_map_view: None,
            keyframe_name,
            sim_speed_mult: 1,
            archviz_mode: false,
            lock_on_target,
            cg_plate: None,
            controller_badge: None,
            archviz_pose,
        }
    }
}

/// Shared deterministic per-frame opponent & weapon staging for `ShowcaseKind::BattleStyleStress`
/// (called identically by `step_showcase_offscreen`, `precompute_fast_probe_keyframes`, and tests).
/// Never teleports the Hero — stages only sparring bandits, companion joins, deterministic weapon
/// rotation, and the 1-tick timed parry-deflect cue cleanly inside `SimWorld`.
pub(crate) fn stage_battle_style_stress_frame(
    frame: u32,
    sim: &mut SimWorld,
    step: &mut ShowcaseStep,
) {
    use jianghu_core::cultivation::WeaponClass;

    // Keep giant arcade circles offscreen outside the 1-tick timed parry-deflect cue frames.
    if !matches!(frame, 933..=935 | 1_609..=1_611) {
        sim.boss_telegraphs.clear();
    }

    // Deterministic multi-weapon rotation through real `cycle_weapon`:
    // `0=Jian`, `600=Dadao`, `675=Qiang`, `750=Shuangbi`, `825=Tieshan`, `900=Jian`, `1200=Qiang`, `1500=Jian`.
    let switch_weapon = match frame {
        600 => Some(WeaponClass::Dadao),
        675 => Some(WeaponClass::Qiang),
        750 => Some(WeaponClass::Shuangbi),
        825 => Some(WeaponClass::Tieshan),
        900 => Some(WeaponClass::Jian),
        1_200 => Some(WeaponClass::Qiang),
        1_500 => Some(WeaponClass::Jian),
        _ => None,
    };
    if let Some(target_wc) = switch_weapon {
        sim.hero_build.weapon_class = WeaponClass::from_u8((target_wc as u8 + 5) % 6);
        step.intent.cycle_weapon = true;
    }

    let park_all_bandits = |sim: &mut SimWorld| {
        for i in 0..sim.agents.tier0_count {
            if sim.agents.faction[i] == jianghu_core::Faction::BlackwindBandit as u8 {
                sim.agents.rel_x_mm[i] = -26_000 - ((i as i32 % 4) * 1_600);
                sim.agents.rel_z_mm[i] = 6_000 + ((i as i32 % 3) * 1_400);
                sim.agents.elevation_mm[i] = 0;
                sim.agents.active_building[i] = None;
                sim.agents.is_indoors[i] = false;
                sim.agents.vel_x_mm[i] = 0;
                sim.agents.vel_z_mm[i] = 0;
                if sim.agents.ai_state[i] != jianghu_sim::AI_DEAD {
                    sim.agents.ai_state[i] = jianghu_sim::AI_IDLE;
                }
            }
        }
    };

    let stage_bandits_at = |sim: &mut SimWorld, targets: &[(i32, i32, i16)]| -> Option<usize> {
        park_all_bandits(sim);
        let mut staged = 0usize;
        let mut first_idx = None;
        for allow_revive in [false, true] {
            if staged >= targets.len() {
                break;
            }
            for i in 0..sim.agents.tier0_count {
                if staged >= targets.len() {
                    break;
                }
                if sim.agents.faction[i] != jianghu_core::Faction::BlackwindBandit as u8 {
                    continue;
                }
                let is_dead = sim.agents.ai_state[i] == jianghu_sim::AI_DEAD;
                if !allow_revive && is_dead {
                    continue;
                }
                if allow_revive && !is_dead {
                    continue;
                }
                let (tx, tz, hp) = targets[staged];
                sim.agents.rel_x_mm[i] = tx;
                sim.agents.rel_z_mm[i] = tz;
                sim.agents.elevation_mm[i] = sim.scene.terrain_height_at(tx, tz, 5_000).0;
                sim.agents.active_building[i] = None;
                sim.agents.is_indoors[i] = false;
                sim.agents.vel_x_mm[i] = 0;
                sim.agents.vel_z_mm[i] = 0;
                sim.agents.max_hp[i] = sim.agents.max_hp[i].max(hp);
                sim.agents.hp[i] = hp;
                sim.agents.posture[i] = 100;
                sim.agents.stun_ticks[i] = 0;
                sim.agents.burn_ticks[i] = 0;
                sim.agents.ai_state[i] = jianghu_sim::AI_CHASE;
                sim.agents.anim_state[i] = jianghu_sim::ANIM_IDLE;
                if first_idx.is_none() {
                    first_idx = Some(i);
                }
                staged += 1;
            }
        }
        sim.agents.rebuild_tier0_spatial();
        first_idx
    };

    let clear_arena_civilians = |sim: &mut SimWorld| {
        for i in 0..sim.agents.tier0_count {
            let is_bandit = sim.agents.faction[i] == jianghu_core::Faction::BlackwindBandit as u8;
            if !is_bandit
                && (-12_000..=14_000).contains(&sim.agents.rel_x_mm[i])
                && (2_000..=21_800).contains(&sim.agents.rel_z_mm[i])
            {
                let slot = (i as i32) % 6;
                let tx = if i.is_multiple_of(2) {
                    -16_500 - slot * 1_100
                } else {
                    17_500 + slot * 1_100
                };
                let tz = 7_300 + ((slot % 3) - 1) * 1_200;
                sim.agents.rel_x_mm[i] = tx;
                sim.agents.rel_z_mm[i] = tz;
                sim.agents.elevation_mm[i] = sim.scene.terrain_height_at(tx, tz, 5_000).0;
                sim.agents.active_building[i] = None;
                sim.agents.is_indoors[i] = false;
                sim.agents.vel_x_mm[i] = 0;
                sim.agents.vel_z_mm[i] = 0;
                if sim.agents.ai_state[i] != jianghu_sim::AI_DEAD {
                    sim.agents.ai_state[i] = jianghu_sim::AI_IDLE;
                }
            }
        }
        sim.agents.rebuild_tier0_spatial();
    };

    let hx = sim.player.x_mm;
    let hz = sim.player.z_mm;

    match frame {
        // Frame 0: solo arena during Beats 1..5 so `qa/burst_00` (`10..=12`) & 4-way evades are 100% unobstructed.
        0 => {
            for m in &mut sim.companion_squad.members {
                m.recruited = false;
            }
            park_all_bandits(sim);
            clear_arena_civilians(sim);
        }
        // Beat 1 (`65..238`): stage 2 bandits cleanly ahead on Qinghe Long Street for Jian 3-hit combo.
        65 => {
            stage_bandits_at(sim, &[(400, 7_250, 260), (1_500, 6_750, 260)]);
            clear_arena_civilians(sim);
        }
        // Beat 2 (`300..599`): clear street so all 4 directional Qinggong evades have full open runway.
        300 => {
            park_all_bandits(sim);
            clear_arena_civilians(sim);
        }
        // Beat 3 (`600..899`): refresh 2 sparring targets ahead of Hero for each weapon showcase.
        600 | 675 | 750 | 825 => {
            stage_bandits_at(
                sim,
                &[
                    (hx + 1_650, hz.clamp(6_600, 7_800) - 250, 300),
                    (hx + 2_350, hz.clamp(6_600, 7_800) + 450, 300),
                ],
            );
        }
        // Beat 4 (`900..1070`): Timed Parry Clash + Riposte + Lethal Multi-Tick `CollapseFall`!
        900 => {
            stage_bandits_at(
                sim,
                &[
                    (hx + 1_550, hz.clamp(6_600, 7_800), 260),
                    (hx + 1_800, hz.clamp(6_600, 7_800) - 450, 55),
                ],
            );
        }
        934 => {
            // 1-tick detonating incoming bandit strike while Hero holds `ParryPhase::ActiveDeflect`
            // -> triggers genuine `on_player_parry_deflect` (`hitstop >= 3`, `ParryRecoil`, `RiposteWindow`,
            // attacker `HitReactKind::Stagger`, `BattleCueKind::ParryDeflect` + `HitStagger`)!
            let caster_idx = (0..sim.agents.tier0_count)
                .find(|&i| {
                    sim.agents.faction[i] == jianghu_core::Faction::BlackwindBandit as u8
                        && sim.agents.ai_state[i] != jianghu_sim::AI_DEAD
                        && (sim.agents.rel_x_mm[i] - hx).abs() < 4_500
                })
                .unwrap_or(0);
            sim.boss_telegraphs.push(jianghu_sim::SimBossTelegraph {
                id: 96_101,
                caster_idx: caster_idx as u32,
                shape: jianghu_sim::BossTelegraphShape::Circle,
                x_mm: hx,
                z_mm: hz,
                yaw_u16: 32_768,
                radius_mm: 3_200,
                age_ticks: 19,
                windup_ticks: 20,
                damage: 42,
                enraged: false,
                is_palace: false,
                is_fortress: false,
                title_zh: "黑风斩",
            });
        }
        994 => {
            // Stage weakened bandit directly in blade reach for genuine lethal `CollapseFall` (>=22 ticks)!
            stage_bandits_at(sim, &[(hx + 1_350, hz.clamp(6_600, 7_800), 24)]);
        }
        // Beat 5 (`1200..1499`): clear bridge & stage 2 sloped-plank opponents on `清河虹桥` (`25–29°`)!
        1_200 => {
            park_all_bandits(sim);
            clear_arena_civilians(sim);
        }
        1_268 => {
            // Stage bridge duelists squarely along bridge centerline (`x = -4.4..-4.0 m`) so Hero
            // stays dead-center on the arched deck and never drifts toward the west railing!
            stage_bandits_at(sim, &[(-4_400, 15_600, 280), (-3_900, 16_200, 280)]);
            clear_arena_civilians(sim);
        }
        1_395 => {
            park_all_bandits(sim);
            clear_arena_civilians(sim);
        }
        // Beat 6 (`1500..1800`): recruit `LinWan` companion + stage bandit skirmish, then calm settled finale!
        1_500 => {
            if let Some(m) = sim.companion_squad.members.first_mut() {
                m.recruited = true;
                m.x_mm = hx - 1_550;
                m.z_mm = hz - 950;
                m.y_mm = sim.scene.terrain_height_at(m.x_mm, m.z_mm, 5_000).0;
            }
            stage_bandits_at(
                sim,
                &[
                    (hx + 1_650, hz.clamp(6_600, 7_800) - 200, 320),
                    (hx + 2_300, hz.clamp(6_600, 7_800) + 450, 280),
                ],
            );
            clear_arena_civilians(sim);
        }
        1_610 => {
            let caster_idx = (0..sim.agents.tier0_count)
                .find(|&i| {
                    sim.agents.faction[i] == jianghu_core::Faction::BlackwindBandit as u8
                        && sim.agents.ai_state[i] != jianghu_sim::AI_DEAD
                        && (sim.agents.rel_x_mm[i] - hx).abs() < 5_000
                })
                .unwrap_or(0);
            sim.boss_telegraphs.push(jianghu_sim::SimBossTelegraph {
                id: 96_102,
                caster_idx: caster_idx as u32,
                shape: jianghu_sim::BossTelegraphShape::Circle,
                x_mm: hx,
                z_mm: hz,
                yaw_u16: 32_768,
                radius_mm: 3_200,
                age_ticks: 19,
                windup_ticks: 20,
                damage: 38,
                enraged: false,
                is_palace: false,
                is_fortress: false,
                title_zh: "黑风斩",
            });
        }
        1_675 => {
            // Park skirmishers & calm companions before `qa/burst_01` (`1766..=1768`) & `battle_18`.
            park_all_bandits(sim);
            clear_arena_civilians(sim);
            for m in &mut sim.companion_squad.members {
                m.recruited = false;
            }
        }
        _ => {}
    }
}

/// Pure-integer substep displacement guard ensuring multi-tick continent rides never exceed
/// `cap_mm` (e.g. `1_430 mm = 1.43 m <= 1.50 m`) in a single rendered video frame, regardless
/// of whether warhorses run at `11.7 m/s` or `16.5 m/s` post-road boost.
#[inline]
pub fn would_exceed_frame_disp_cap(
    start_mm: (i32, i32),
    cur_mm: (i32, i32),
    prev_tick_mm: (i32, i32),
    cap_mm: i32,
) -> bool {
    let dx_tot = (i64::from(cur_mm.0) - i64::from(start_mm.0)).unsigned_abs();
    let dz_tot = (i64::from(cur_mm.1) - i64::from(start_mm.1)).unsigned_abs();
    let so_far_mm = (dx_tot * dx_tot + dz_tot * dz_tot).isqrt() as i32;

    let dx_last = (i64::from(cur_mm.0) - i64::from(prev_tick_mm.0)).unsigned_abs();
    let dz_last = (i64::from(cur_mm.1) - i64::from(prev_tick_mm.1)).unsigned_abs();
    let est_next_mm = ((dx_last * dx_last + dz_last * dz_last).isqrt() as i32).max(200);

    so_far_mm + est_next_mm > cap_mm
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_m97_title_hud_pose_and_keyframe_boundaries() {
        let world = SimWorld::new(42, 256, 32, &jianghu_core::ContentRegistry::default());
        let mut director = ShowcaseDirector::new(ShowcaseKind::DualViewGapEvalM97);
        let mut keys = Vec::new();
        let mut wrong_titles = Vec::new();
        let mut jumps = Vec::new();
        let mut previous: Option<[f32; 3]> = None;
        for frame in 0..director.total_frames {
            let step = director.evaluate(frame, &world);
            let title = director
                .cinema_override
                .as_ref()
                .and_then(|c| c.title_card)
                .map(|c| c.0);
            let expected = match frame {
                0..=37 => Some("DUAL VIEW MODES · REPORT-70 GAP LEDGER"),
                38..=855 => None,
                _ => Some("ISO PLAY · ARCHVIZ DEV · HONEST METRICS"),
            };
            if title != expected {
                wrong_titles.push(frame);
            }
            // Solar phase is also a simulation input. The older scene cues
            // at 784 and 840 must not follow a change to the camera edit.
            match frame {
                783 => assert_eq!(step.time_of_day, 0.52),
                784..=839 => assert_eq!(step.time_of_day, 0.41),
                840..=899 => assert_eq!(step.time_of_day, 0.44),
                _ => {}
            }
            if (790..=855).contains(&frame) {
                assert_eq!(step.controller_badge, Some(m97_beat14_badge()));
                let eye = step.archviz_pose.expect("West Lake HUD shot").eye_pos;
                if let Some(last) = previous {
                    let distance2: f32 = eye.iter().zip(last).map(|(a, b)| (a - b) * (a - b)).sum();
                    if distance2 > 0.2 * 0.2 {
                        jumps.push(frame);
                    }
                }
                previous = Some(eye);
            }
            if let Some(key) = step.keyframe_name {
                assert_eq!(key, format!("m97_{:02}.png", keys.len()));
                keys.push(frame);
            }
        }
        assert_eq!(director.total_frames, 900);
        assert_eq!(
            keys,
            [
                22, 71, 128, 186, 244, 302, 360, 418, 476, 534, 592, 650, 708, 766, 829, 882
            ]
        );
        assert!(
            wrong_titles.is_empty(),
            "unexpected title frames: {wrong_titles:?}"
        );
        assert!(jumps.is_empty(), "unexpected camera cut: {jumps:?}");
    }

    #[test]
    fn capture_tour_titles_follow_the_active_edit() {
        use ShowcaseKind::*;
        let world = SimWorld::new(42, 256, 32, &jianghu_core::ContentRegistry::default());
        for kind in [
            InteractiveFestivalsM84,
            BiomechPropsFoliageM85,
            AnatomyAegisHudM86,
            InteriorGiShaftsM87,
            TombGiMirrorPuzzleM88,
            CompanionSquadM89,
            CulinaryMasteryM90,
            Wave4FrontiersM91,
            BanquetTournamentM92,
            WorldMapQuestM93,
            Wave5ACitiesM94,
            BountyBoardM95,
            Wave5BEmpire100M96,
        ] {
            let mut director = ShowcaseDirector::new(kind);
            let live = match kind {
                BiomechPropsFoliageM85 | AnatomyAegisHudM86 | InteriorGiShaftsM87 => 56..840,
                _ => 38..856,
            };
            for frame in 0..director.total_frames {
                director.evaluate(frame, &world);
                let card = director.cinema_override.as_ref().and_then(|c| c.title_card);
                assert_eq!(
                    card.is_none(),
                    live.contains(&frame),
                    "{kind:?} frame {frame}"
                );
            }
        }
    }

    #[test]
    fn m101_showcase_m97_and_world_map_shot_pull_dynamically_from_unified_progress_ssot() {
        let snap = UnifiedProgressSnapshot::canonical();
        let content = jianghu_core::ContentRegistry::default();
        let world = SimWorld::new(42, 256, 32, &content);

        let mut dir_atlas = ShowcaseDirector::new(ShowcaseKind::WorldMapCoverageAtlas);
        assert_eq!(
            dir_atlas.current_caption,
            snap.format_world_map_shot_caption()
        );
        let step_atlas = dir_atlas.evaluate(8, &world);
        assert_eq!(step_atlas.caption, snap.format_world_map_shot_caption());

        let mut dir_m97 = ShowcaseDirector::new(ShowcaseKind::DualViewGapEvalM97);
        let beat3 = dir_m97.evaluate(180, &world);
        assert_eq!(beat3.caption, snap.format_showcase_beat3_caption());

        let beat4 = dir_m97.evaluate(244, &world);
        assert_eq!(beat4.caption, snap.format_showcase_beat4_caption());

        let beat14 = dir_m97.evaluate(810, &world);
        assert_eq!(
            beat14.controller_badge,
            Some(snap.format_showcase_beat14_badge().as_str())
        );

        let _beat15 = dir_m97.evaluate(880, &world);
        let subtitle = dir_m97
            .cinema_override
            .as_ref()
            .and_then(|c| c.title_card)
            .map(|(_, sub)| sub);
        assert_eq!(
            subtitle,
            Some(snap.format_showcase_finale_subtitle().as_str())
        );
    }

    #[test]
    fn t6_long_exploration_odyssey_1800_frames_18_keyframes_and_segments_are_deterministic() {
        let content = jianghu_core::ContentRegistry::default();
        let mut sim = SimWorld::new(42, 256, 32, &content);
        let mut director = ShowcaseDirector::new(ShowcaseKind::LongExplorationOdyssey);
        assert_eq!(director.total_frames, 1_800);

        let mut emitted: Vec<(u32, String)> = Vec::new();
        let mut saw_indoors_seg1 = false;
        let mut saw_hongqiao_elev = false;
        let mut max_z_seg1 = i32::MIN;
        let mut max_elev_seg1 = i32::MIN;
        let mut seg1_end = (0i32, 0i32, 0i32);
        let mut saw_mounted_seg2 = false;
        let mut max_z_seg2 = 0i32;
        let mut saw_west_lake_boat = false;
        let mut saw_west_lake_arch = false;
        let mut saw_jingdezhen = false;
        let mut saw_crypt_active = false;
        let mut saw_crypt_exited = false;
        let mut saw_archviz_seg6 = false;
        let mut saw_world_map_seg6 = false;
        let mut saw_jdz_indoors = false;
        let mut tour06_pose: Option<(i32, i32, i32)> = None;
        let mut max_hwy_abs_x_mm = 0i32;
        let mut crypt_zoom_samples: Vec<(u32, f32)> = Vec::new();
        let mut prev_pos = (sim.player.x_mm, sim.player.z_mm);
        let mut stuck_streak = 0u32;
        let mut stuck_events: Vec<(u32, &'static str, i32, i32, u32)> = Vec::new();

        for frame in 0..director.total_frames {
            let step = director.evaluate(frame, &sim);
            assert!(
                step.teleport_mm.is_none(),
                "LongExplorationOdyssey must drive gameplay via real PlayerIntent, not teleport_mm (frame {frame})"
            );
            let move_requested =
                (i32::from(step.intent.move_x).abs() + i32::from(step.intent.move_z).abs()) > 400;
            if let Some(ref key) = step.keyframe_name {
                emitted.push((frame, key.clone()));
            }
            if (1650..1740).contains(&frame) && step.archviz_pose.is_some() {
                saw_archviz_seg6 = true;
            }
            if frame >= 1740 && step.world_map_view.is_some() {
                saw_world_map_seg6 = true;
            }
            // Mirror `main.rs` 30 fps substep loop (`2 * sim_speed_mult` ticks/frame)
            let substeps = 2 * u32::from(step.sim_speed_mult.clamp(1, 5));
            for sub in 0..substeps {
                let intent = if sub == 0 {
                    step.intent
                } else {
                    step.intent.held_only()
                };
                sim.step(intent);
            }
            let moved_mm =
                (sim.player.x_mm - prev_pos.0).abs() + (sim.player.z_mm - prev_pos.1).abs();
            if move_requested && moved_mm < 45 {
                stuck_streak = stuck_streak.saturating_add(1);
                if stuck_streak == 24 {
                    stuck_events.push((
                        frame,
                        sim.active_region.name_zh(),
                        sim.player.x_mm,
                        sim.player.z_mm,
                        stuck_streak,
                    ));
                }
            } else {
                stuck_streak = 0;
            }
            prev_pos = (sim.player.x_mm, sim.player.z_mm);
            if frame < 300 {
                if sim.player.is_indoors {
                    saw_indoors_seg1 = true;
                }
                if sim.player.elevation_mm > 900 {
                    saw_hongqiao_elev = true;
                }
                max_z_seg1 = max_z_seg1.max(sim.player.z_mm);
                max_elev_seg1 = max_elev_seg1.max(sim.player.elevation_mm);
                if frame == 299 {
                    seg1_end = (sim.player.x_mm, sim.player.elevation_mm, sim.player.z_mm);
                }
            } else if frame < 690 {
                if sim.player.mounted_horse_idx.is_some() {
                    saw_mounted_seg2 = true;
                }
                max_z_seg2 = max_z_seg2.max(sim.player.z_mm);
                if (90_000..=123_000).contains(&sim.player.z_mm) {
                    max_hwy_abs_x_mm = max_hwy_abs_x_mm.max(sim.player.x_mm.abs());
                }
                if frame == 520 {
                    tour06_pose = Some((sim.player.x_mm, sim.player.elevation_mm, sim.player.z_mm));
                }
            } else if frame < 1110 {
                if sim.festivals.boat_ride.boarded_boat_idx.is_some() {
                    saw_west_lake_boat = true;
                }
                if frame >= 1030
                    && sim.active_region == jianghu_world::WorldRegionId::LinanWestLake
                    && sim.player.elevation_mm > 800
                {
                    saw_west_lake_arch = true;
                }
            } else if frame < 1410 {
                if sim.active_region == jianghu_world::WorldRegionId::JingdezhenKiln {
                    saw_jingdezhen = true;
                    if sim.player.is_indoors {
                        saw_jdz_indoors = true;
                    }
                }
            } else if frame < 1650 {
                if sim.outer_bosses_crypts.active_crypt_idx.is_some() {
                    saw_crypt_active = true;
                    if frame == 1470 || frame == 1565 {
                        crypt_zoom_samples.push((frame, step.target_zoom));
                    }
                    assert_eq!(
                        crate::track_qa::resolve_expected_floor_mm(&sim),
                        sim.player.elevation_mm,
                        "Seg 5 crypt frame {frame} must maintain 0.000 m foot gap"
                    );
                    assert!(
                        (crate::actors::resolve_player_render_base_y_m(&sim)
                            - crate::actors::m(sim.player.elevation_mm))
                        .abs()
                            < 1e-4,
                        "Seg 5 crypt frame {frame} hero Y must not clamp to surface elevation"
                    );
                } else if saw_crypt_active {
                    saw_crypt_exited = true;
                }
            }
        }

        let expected: [(u32, &str); 18] = [
            (45, "tour_01.png"),
            (150, "tour_02.png"),
            (265, "tour_03.png"),
            (350, "tour_04.png"),
            (475, "tour_05.png"),
            (520, "tour_06.png"),
            (670, "tour_07.png"),
            (760, "tour_08.png"),
            (895, "tour_09.png"),
            (985, "tour_10.png"),
            (1085, "tour_11.png"),
            (1160, "tour_12.png"),
            (1260, "tour_13.png"),
            (1375, "tour_14.png"),
            (1470, "tour_15.png"),
            (1565, "tour_16.png"),
            (1705, "tour_17.png"),
            (1770, "tour_18.png"),
        ];
        assert_eq!(emitted.len(), expected.len());
        for ((got_f, got_name), (exp_f, exp_name)) in emitted.iter().zip(expected.iter()) {
            assert_eq!(*got_f, *exp_f);
            assert_eq!(got_name, exp_name);
        }

        assert!(
            saw_indoors_seg1,
            "Seg 1 must walk inside Qinghe cutaway tavern"
        );
        assert!(
            saw_hongqiao_elev,
            "Seg 1 must cross arched Hongqiao bridge (max_z_seg1={max_z_seg1}, max_elev_seg1={max_elev_seg1}, seg1_end={seg1_end:?})"
        );
        assert!(saw_mounted_seg2, "Seg 2 must mount warhorse via [R]");
        assert!(
            max_z_seg2 >= 130_000,
            "Seg 2 warhorse must gallop past Creek Bridge toward Suzhou (max_z_mm={max_z_seg2})"
        );
        assert!(
            max_hwy_abs_x_mm <= 3_500,
            "Seg 2 warhorse must remain on the 6.8 m paved highway through z=123 m without cutting across roadside crop rows (max |x|={max_hwy_abs_x_mm} mm)"
        );
        let (t6x, t6y, t6z) = tour06_pose.expect("tour_06 pose captured at f=520");
        assert!(
            t6x.abs() <= 3_500 && (91_000..=99_500).contains(&t6z) && t6y >= 200,
            "tour_06.png (f=520) must align directly on Creek Stone Bridge deck (got x={t6x}, y={t6y}, z={t6z} mm)"
        );
        assert_eq!(
            crypt_zoom_samples.len(),
            2,
            "Seg 5 must capture both tour_15 (f=1470) and tour_16 (f=1565) while subterranean"
        );
        for (cf, cz) in crypt_zoom_samples {
            assert!(
                (0.70..=0.78).contains(&cz),
                "Seg 5 crypt frame {cf} zoom must frame stone chamber tightly (~0.72..0.76), got {cz:.3}"
            );
        }
        assert!(
            saw_west_lake_boat,
            "Seg 3 must board West Lake painted skiff"
        );
        assert!(
            saw_west_lake_arch,
            "Seg 3 must disembark and climb 20.9 m Su Causeway arched bridge"
        );
        assert!(saw_jingdezhen, "Seg 4 must stream JingdezhenKiln");
        assert!(
            saw_jdz_indoors,
            "Seg 4 must walk inside JingdezhenKiln M102 cutaway interior"
        );
        assert!(
            stuck_events.is_empty(),
            "LongExplorationOdyssey must have zero STUCK_MOTION (>=24f) anomalies across 1800 frames, got: {stuck_events:?}"
        );
        assert!(
            saw_crypt_active,
            "Seg 5 must descend into M106 secret crypt"
        );
        assert!(
            saw_crypt_exited,
            "Seg 5 must exit M106 crypt back to daylight"
        );
        assert!(
            saw_archviz_seg6,
            "Seg 6 must sweep [F10] ArchViz perspective"
        );
        assert!(saw_world_map_seg6, "Seg 6 must reveal [M] World Map finale");
    }

    #[test]
    fn w6_horizon_odyssey_1800_frames_zero_cuts_zero_teleports_reaches_wuchang_indoors() {
        let content = jianghu_core::ContentRegistry::default();
        let mut sim = SimWorld::new(42, 256, 32, &content);
        let mut director = ShowcaseDirector::new(ShowcaseKind::HorizonOdyssey);
        assert_eq!(director.total_frames, 1_800);
        assert_eq!(sim.active_region, jianghu_world::WorldRegionId::QingheTown);

        let mut emitted: Vec<(u32, String)> = Vec::new();
        let mut travel_region_count = 0usize;
        let mut teleport_count = 0usize;
        let mut camera_mode_cuts = 0usize;
        let mut max_step_m = 0.0f32;
        let mut max_step_frame = 0u32;
        let mut saw_hongqiao_crest = false;
        let mut saw_pinned_wuchang = false;
        let mut saw_mounted = false;
        let mut saw_creek_bridge = false;
        let mut saw_continent_seam = false;
        let mut saw_cuiping_stamp = false;
        let mut saw_gusu_ferry_stamp = false;
        let mut saw_wuchang_region = false;
        let mut saw_wuchang_indoors = false;
        let mut stuck_streak = 0u32;
        let mut stuck_events: Vec<(u32, i32, i32)> = Vec::new();
        let mut oob_frames = 0usize;

        let mut trace_pts: Vec<(u32, i32, i32, bool, usize, usize)> = Vec::new();
        let mut first_dismount: Option<(u32, i32, i32, bool, Option<u8>, bool)> = None;
        let mut prev_mounted = false;
        for frame in 0..director.total_frames {
            let start_pos = (sim.player.x_mm, sim.player.z_mm);
            let step = director.evaluate(frame, &sim);
            if frame % 180 == 0 || frame == 179 || frame == 240 || frame == 1619 {
                trace_pts.push((
                    frame,
                    sim.player.x_mm,
                    sim.player.z_mm,
                    sim.player.mounted_horse_idx.is_some(),
                    director.horizon_odyssey_cursor,
                    director.horizon_odyssey_route.len(),
                ));
            }
            if step.intent.travel_region.is_some() {
                travel_region_count += 1;
            }
            if step.teleport_mm.is_some() {
                teleport_count += 1;
            }
            if !director.horizon_chase_override
                || step.archviz_pose.is_some()
                || step.world_map_view.is_some()
            {
                camera_mode_cuts += 1;
            }
            if director.pinned_horizon_override
                == Some(Some(jianghu_world::WorldRegionId::WuchangYellowCrane))
            {
                saw_pinned_wuchang = true;
            }
            if frame == 1 {
                assert_eq!(
                    director.pinned_horizon_override,
                    Some(Some(jianghu_world::WorldRegionId::WuchangYellowCrane)),
                    "Glue 4: HorizonOdyssey must lock WuchangYellowCrane on frame 1 so the 60s MP4 showcases compass chevron + 3D beacon spire + wind ribbons from the start"
                );
            }
            if let Some(ref key) = step.keyframe_name {
                emitted.push((frame, key.clone()));
            }

            let move_requested =
                (i32::from(step.intent.move_x).abs() + i32::from(step.intent.move_z).abs()) > 400;
            let max_substeps = director
                .exact_substeps_override
                .map_or(2 * u32::from(step.sim_speed_mult.clamp(1, 5)), |n| {
                    u32::from(n.max(1))
                });
            let cap_mm = director.max_frame_disp_mm_override;
            let mut prev_tick_pos = start_pos;
            for sub in 0..max_substeps {
                if sub > 0
                    && let Some(c_mm) = cap_mm
                    && would_exceed_frame_disp_cap(
                        start_pos,
                        (sim.player.x_mm, sim.player.z_mm),
                        prev_tick_pos,
                        c_mm,
                    )
                {
                    break;
                }
                prev_tick_pos = (sim.player.x_mm, sim.player.z_mm);
                let sub_intent = if sub == 0 {
                    step.intent
                } else {
                    step.intent.held_only()
                };
                sim.step(sub_intent);
            }
            if frame == 1 {
                assert_eq!(
                    sim.horizon_nav.active_target,
                    Some(jianghu_world::WorldRegionId::WuchangYellowCrane),
                    "Glue 4: SimWorld horizon_nav must lock WuchangYellowCrane on frame 1"
                );
            }

            let end_pos = (sim.player.x_mm, sim.player.z_mm);
            let dx_m = (end_pos.0 - start_pos.0) as f32 * 0.001;
            let dz_m = (end_pos.1 - start_pos.1) as f32 * 0.001;
            let step_m = dx_m.hypot(dz_m);
            if step_m > max_step_m {
                max_step_m = step_m;
                max_step_frame = frame;
            }
            assert!(
                crate::track_qa::is_continuous_step_valid(start_pos, end_pos, 1_500),
                "frame {frame} exceeded 1.50 m continuous step cap: {step_m:.3} m ({start_pos:?} -> {end_pos:?})"
            );
            if crate::track_qa::is_out_of_bounds(
                &sim,
                end_pos.0 as f32 * 0.001,
                end_pos.1 as f32 * 0.001,
            ) {
                oob_frames += 1;
            }

            let moved_l1 = (end_pos.0 - start_pos.0).abs() + (end_pos.1 - start_pos.1).abs();
            if move_requested && moved_l1 < 45 {
                stuck_streak = stuck_streak.saturating_add(1);
                if stuck_streak == 24 {
                    stuck_events.push((frame, end_pos.0, end_pos.1));
                }
            } else {
                stuck_streak = 0;
            }

            if frame < 140 && sim.player.elevation_mm > 900 {
                saw_hongqiao_crest = true;
            }
            if sim.player.mounted_horse_idx.is_some() {
                saw_mounted = true;
            }
            let cur_mounted = sim.player.mounted_horse_idx.is_some();
            if prev_mounted && !cur_mounted && first_dismount.is_none() {
                first_dismount = Some((
                    frame,
                    sim.player.x_mm,
                    sim.player.z_mm,
                    sim.player.is_indoors,
                    sim.player.active_building,
                    sim.player.on_rooftop,
                ));
            }
            prev_mounted = cur_mounted;
            if (91_000..=99_500).contains(&end_pos.1) && sim.player.elevation_mm >= 200 {
                saw_creek_bridge = true;
            }
            if (245_000..=265_000).contains(&end_pos.1) {
                saw_continent_seam = true;
            }
            if (end_pos.0 - 12_000).abs() <= 24_000 && (end_pos.1 - 312_000).abs() <= 24_000 {
                saw_cuiping_stamp = true;
            }
            if (end_pos.0 - 44_000).abs() <= 32_000 && (end_pos.1 - 468_000).abs() <= 32_000 {
                saw_gusu_ferry_stamp = true;
            }
            if sim.active_region == jianghu_world::WorldRegionId::WuchangYellowCrane {
                saw_wuchang_region = true;
                if sim.player.is_indoors {
                    saw_wuchang_indoors = true;
                }
            }
        }

        assert_eq!(
            travel_region_count, 0,
            "HorizonOdyssey must emit 0 travel_region teleports"
        );
        assert_eq!(
            teleport_count, 0,
            "HorizonOdyssey must emit 0 teleport_mm jumps"
        );
        assert_eq!(
            camera_mode_cuts, 0,
            "HorizonOdyssey must maintain continuous Horizon Chase camera with 0 cuts"
        );
        assert_eq!(
            oob_frames, 0,
            "HorizonOdyssey must have 0 OUT_OF_BOUNDS frames"
        );
        assert!(
            max_step_m <= 1.50,
            "HorizonOdyssey max frame-to-frame player step must be <= 1.50 m, got {max_step_m:.3} m at frame {max_step_frame}"
        );
        assert_eq!(emitted.len(), 18);
        for (i, (_, name)) in emitted.iter().enumerate() {
            assert_eq!(name, &format!("odyssey_{:02}.png", i + 1));
        }
        assert!(
            saw_hongqiao_crest,
            "Act 1 must climb atop Qinghe Hongqiao arch crest"
        );
        assert!(
            saw_pinned_wuchang,
            "Act 1 must lock WuchangYellowCrane as Horizon Landmark"
        );
        assert!(saw_mounted, "Act 2 must mount Qinghe warhorse via [R]");
        assert!(
            saw_creek_bridge,
            "Act 2 must ride across 290 mm Creek Stone Bridge"
        );
        assert!(
            saw_continent_seam,
            "Act 3 must cross z=248 m continent boundary continuously"
        );
        assert!(
            saw_cuiping_stamp,
            "Act 3 must pass Cuiping Wayside Tea Shed (12, 312 m)"
        );
        assert!(
            saw_gusu_ferry_stamp,
            "Act 3 must pass Gusu Rainy Ferry Wharf (44, 468 m)"
        );
        assert!(
            director.horizon_odyssey_route.len() >= 20,
            "Glue 4: HorizonOdyssey must plan and follow W6-1 plan_long_horizon_route_mm waypoints, got {}",
            director.horizon_odyssey_route.len()
        );
        assert!(
            saw_wuchang_region,
            "Act 4 must physically arrive in WuchangYellowCrane overland (end pos=({}, {}), region={:?}, mounted={}, dismount={:?}, route_cur={}/{}, stuck={:?}, max_step={:.3}@f{}, trace={:?})",
            sim.player.x_mm,
            sim.player.z_mm,
            sim.active_region,
            sim.player.mounted_horse_idx.is_some(),
            first_dismount,
            director.horizon_odyssey_cursor,
            director.horizon_odyssey_route.len(),
            stuck_events,
            max_step_m,
            max_step_frame,
            trace_pts
        );
        assert!(
            saw_wuchang_indoors,
            "Act 4 must dismount and walk inside WuchangYellowCrane M102 cutaway hall (end pos=({}, {}), indoors={})",
            sim.player.x_mm, sim.player.z_mm, sim.player.is_indoors
        );
        assert!(
            stuck_events.is_empty(),
            "HorizonOdyssey must have 0 STUCK_MOTION (>=24f) anomalies across 1,800 frames, got {stuck_events:?}"
        );
    }

    #[test]
    fn w7_living_day_ecosystem_tour_1800_frames_zero_teleports_visits_all_civic_districts() {
        let content = jianghu_core::ContentRegistry::default();
        // Match full live release binary (`512` agents, `96` crowd) so combat aggro & body-blocking match 1:1!
        let mut sim = SimWorld::new(42, 512, 96, &content);
        let initial_hp = sim.player.hp;
        // Detect whether Track W7b-2's indoor-wildling relocation is merged into `jianghu_sim`.
        // On merged `swarm/m115-living-world`, zero boars spawn inside W1 latrine buildings so HP stays
        // strictly `initial_hp`; even on pre-merge base commits, bandit/boss/lair/wolf hits must be 0.
        let has_legacy_indoor_boar = (0..sim.agents.tier0_count).any(|i| {
            jianghu_core::Faction::from_u8(sim.agents.faction[i])
                == jianghu_core::Faction::WildlingBoar
                && sim
                    .scene
                    .building_containing(sim.agents.rel_x_mm[i], sim.agents.rel_z_mm[i])
                    .is_some()
        });
        let mut director = ShowcaseDirector::new(ShowcaseKind::LivingDayEcosystem);
        assert_eq!(director.total_frames, 1_800);

        let mut emitted: Vec<(u32, String, usize, bool)> = Vec::new();
        let mut teleport_count = 0usize;
        let mut travel_region_count = 0usize;
        let mut camera_mode_cuts = 0usize;
        let mut oob_frames = 0usize;
        let mut max_step_m = 0.0f32;
        let mut max_step_frame = 0u32;
        let mut max_elev_mm = i32::MIN;
        let mut saw_hongqiao_crest = false;
        let mut saw_indoors = false;
        let mut saw_f12_tab1_living13 = false;
        let mut saw_f12_tab2_living14 = false;
        let mut saw_f12_closed_after = false;
        let mut stuck_streak = 0u32;
        let mut stuck_events: Vec<(u32, i32, i32, usize)> = Vec::new();
        let mut non_boar_hp_drops: Vec<(u32, usize, i32, i32, i32, i32, String)> = Vec::new();
        let mut bandit_or_boss_alerted = false;
        let mut prev_hp = initial_hp;

        for frame in 0..director.total_frames {
            let start_pos = (sim.player.x_mm, sim.player.z_mm);
            let step = director.evaluate(frame, &sim);
            if step.teleport_mm.is_some() {
                teleport_count += 1;
            }
            if step.intent.travel_region.is_some() {
                travel_region_count += 1;
            }
            if !director.horizon_chase_override
                || step.archviz_pose.is_some()
                || step.world_map_view.is_some()
            {
                camera_mode_cuts += 1;
            }
            if let Some(ref key) = step.keyframe_name {
                if key == "living_13.png" && director.anatomy_hud_override == Some((0, 0)) {
                    saw_f12_tab1_living13 = true;
                }
                if key == "living_14.png" && director.anatomy_hud_override == Some((1, 0)) {
                    saw_f12_tab2_living14 = true;
                }
                if key == "living_15.png" && director.anatomy_hud_override.is_none() {
                    saw_f12_closed_after = true;
                }
                emitted.push((
                    frame,
                    key.clone(),
                    director.living_day_stage,
                    sim.player.is_indoors,
                ));
            }

            let move_requested =
                (i32::from(step.intent.move_x).abs() + i32::from(step.intent.move_z).abs()) > 400;
            let max_substeps = director
                .exact_substeps_override
                .map_or(2 * u32::from(step.sim_speed_mult.clamp(1, 5)), |n| {
                    u32::from(n.max(1))
                });
            let cap_mm = director.max_frame_disp_mm_override;
            let mut prev_tick_pos = start_pos;
            for sub in 0..max_substeps {
                if sub > 0
                    && let Some(c_mm) = cap_mm
                    && would_exceed_frame_disp_cap(
                        start_pos,
                        (sim.player.x_mm, sim.player.z_mm),
                        prev_tick_pos,
                        c_mm,
                    )
                {
                    break;
                }
                prev_tick_pos = (sim.player.x_mm, sim.player.z_mm);
                let sub_intent = if sub == 0 {
                    step.intent
                } else {
                    step.intent.held_only()
                };
                sim.step(sub_intent);
            }
            sim.set_solar_clock(step.day_number, step.time_of_day);

            let end_pos = (sim.player.x_mm, sim.player.z_mm);
            let step_m = ((end_pos.0 - start_pos.0) as f32 * 0.001)
                .hypot((end_pos.1 - start_pos.1) as f32 * 0.001);
            if step_m > max_step_m {
                max_step_m = step_m;
                max_step_frame = frame;
            }
            assert!(
                crate::track_qa::is_continuous_step_valid(start_pos, end_pos, 1_500),
                "LivingDayEcosystem frame {frame} exceeded 1.50 m step cap: {step_m:.3} m"
            );
            if crate::track_qa::is_out_of_bounds(
                &sim,
                end_pos.0 as f32 * 0.001,
                end_pos.1 as f32 * 0.001,
            ) {
                oob_frames += 1;
            }
            if sim.player.elevation_mm > max_elev_mm {
                max_elev_mm = sim.player.elevation_mm;
            }
            if sim.player.elevation_mm > 900 {
                saw_hongqiao_crest = true;
            }
            if sim.player.is_indoors {
                saw_indoors = true;
            }
            if sim.squads_lairs.lairs_awakened_mask != 0
                || sim.squads_lairs.active_lair.is_some()
                || !sim.boss_telegraphs.is_empty()
                || (0..sim.agents.tier0_count).any(|i| {
                    jianghu_core::Faction::from_u8(sim.agents.faction[i])
                        == jianghu_core::Faction::BlackwindBandit
                        && matches!(sim.agents.ai_state[i], 2 | 3)
                })
            {
                bandit_or_boss_alerted = true;
            }
            if sim.player.hp < prev_hp {
                let mut best: Option<(i64, usize)> = None;
                for i in 0..sim.agents.tier0_count {
                    let fac = jianghu_core::Faction::from_u8(sim.agents.faction[i]);
                    if matches!(
                        fac,
                        jianghu_core::Faction::BlackwindBandit
                            | jianghu_core::Faction::WildlingWolf
                            | jianghu_core::Faction::WildlingBoar
                            | jianghu_core::Faction::WildlingTiger
                    ) {
                        let dx = i64::from(sim.agents.rel_x_mm[i] - sim.player.x_mm);
                        let dz = i64::from(sim.agents.rel_z_mm[i] - sim.player.z_mm);
                        let d2 = dx * dx + dz * dz;
                        if best.is_none_or(|(bd2, _)| d2 < bd2) {
                            best = Some((d2, i));
                        }
                    }
                }
                let is_legacy_boar_hit = has_legacy_indoor_boar
                    && best.is_some_and(|(d2, i)| {
                        d2 <= 3_500i64 * 3_500i64
                            && jianghu_core::Faction::from_u8(sim.agents.faction[i])
                                == jianghu_core::Faction::WildlingBoar
                    });
                if !is_legacy_boar_hit && non_boar_hp_drops.len() < 12 {
                    let attacker = if let Some((d2, i)) = best {
                        let fac = jianghu_core::Faction::from_u8(sim.agents.faction[i]);
                        let title = sim.agents.cold.get(&(i as u32)).map_or("", |c| c.title_zh);
                        format!(
                            "idx={i} fac={fac:?} title={title} pos=({},{}) home=({},{}) dist={:.1}m",
                            sim.agents.rel_x_mm[i],
                            sim.agents.rel_z_mm[i],
                            sim.agents.home_x_mm[i],
                            sim.agents.home_z_mm[i],
                            (d2 as f64).sqrt() * 0.001
                        )
                    } else {
                        "lair_or_env".to_string()
                    };
                    non_boar_hp_drops.push((
                        frame,
                        director.living_day_stage,
                        sim.player.x_mm,
                        sim.player.z_mm,
                        prev_hp,
                        sim.player.hp,
                        attacker,
                    ));
                }
                prev_hp = sim.player.hp;
            } else {
                prev_hp = sim.player.hp;
            }
            let moved_l1 = (end_pos.0 - start_pos.0).abs() + (end_pos.1 - start_pos.1).abs();
            if move_requested && moved_l1 < 45 {
                stuck_streak = stuck_streak.saturating_add(1);
                if stuck_streak == 24 {
                    stuck_events.push((frame, end_pos.0, end_pos.1, director.living_day_stage));
                }
            } else {
                stuck_streak = 0;
            }
        }

        assert_eq!(
            teleport_count, 0,
            "LivingDayEcosystem must emit 0 teleports"
        );
        assert_eq!(
            travel_region_count, 0,
            "LivingDayEcosystem must emit 0 region travel teleports"
        );
        assert_eq!(
            camera_mode_cuts, 0,
            "LivingDayEcosystem must keep 0 camera mode cuts"
        );
        assert_eq!(oob_frames, 0, "LivingDayEcosystem must have 0 OOB frames");
        assert!(
            !bandit_or_boss_alerted && non_boar_hp_drops.is_empty(),
            "LivingDayEcosystem under 512 agents must trigger 0 bandit/boss/lair/wolf aggro or hits (alerted={bandit_or_boss_alerted}, drops={non_boar_hp_drops:?}, hp={}/{initial_hp})",
            sim.player.hp
        );
        assert_eq!(
            sim.player.hp, initial_hp,
            "LivingDayEcosystem under 512 agents must finish with full HP (got {} vs {initial_hp})",
            sim.player.hp
        );
        assert!(
            max_step_m <= 1.50,
            "LivingDayEcosystem max step must be <= 1.50 m, got {max_step_m:.3} m @ f={max_step_frame}"
        );
        assert_eq!(emitted.len(), 18, "emitted={emitted:?}");
        for (i, (_, name, _, _)) in emitted.iter().enumerate() {
            assert_eq!(name, &format!("living_{:02}.png", i + 1));
        }
        assert!(
            saw_hongqiao_crest,
            "must cross Qinghe Hongqiao arch crest (max_elev_mm={max_elev_mm}, visited={:?}, final_stage={}, end_pos=({}, {}), stuck={:?})",
            director.living_day_visited_venues,
            director.living_day_stage,
            sim.player.x_mm,
            sim.player.z_mm,
            stuck_events
        );
        assert!(
            saw_indoors,
            "must walk smoothly inside civic cutaway interiors"
        );
        assert!(
            saw_f12_tab1_living13 && saw_f12_tab2_living14 && saw_f12_closed_after,
            "must toggle [F12] Tab 1 on living_13, Tab 2 on living_14, and close cleanly by living_15 (emitted={emitted:?})"
        );
        for required_venue in [
            "venue.qinghe.housing_west",
            "venue.qinghe.latrine_north",
            "venue.qinghe.winehouse_inn",
            "venue.qinghe.textile_workshop",
            "venue.qinghe.watermill_granary",
            "venue.qinghe.public_bathhouse",
            "venue.qinghe.wazi_theater",
            "venue.qinghe.latrine_south",
            "venue.qinghe.housing_east",
        ] {
            assert!(
                director.living_day_visited_venues.contains(&required_venue),
                "LivingDayEcosystem must visit `{required_venue}`, visited={:?}, final_stage={}, end_pos=({}, {}), stuck={:?}, emitted={emitted:?}",
                director.living_day_visited_venues,
                director.living_day_stage,
                sim.player.x_mm,
                sim.player.z_mm,
                stuck_events
            );
        }
        // Verify indoor keyframes land squarely inside all 8 W1 cutaway venues!
        for &kf_idx in &[2usize, 3, 5, 7, 9, 11, 12, 13, 17] {
            assert!(
                emitted[kf_idx].3,
                "keyframe {} must be captured indoors at settled mid-dwell (emitted={emitted:?})",
                emitted[kf_idx].1
            );
        }
        assert!(
            stuck_events.is_empty(),
            "LivingDayEcosystem must have 0 STUCK_MOTION (>=24f) events under 512 agents, got {stuck_events:?}"
        );
        // W10-4: Verify live Protagonist + NPC Per-SKU FX events and upgraded nav-avoidance counters!
        assert!(
            sim.sku_fx_ring.protagonist_emitted >= 1,
            "LivingDayEcosystem must emit >= 1 Protagonist SkuInteractionFxEvent via dwell [V] interact (got {})",
            sim.sku_fx_ring.protagonist_emitted
        );
        assert!(
            sim.sku_fx_ring.npc_emitted >= 1,
            "LivingDayEcosystem must emit >= 1 autonomous NPC SkuInteractionFxEvent (got {})",
            sim.sku_fx_ring.npc_emitted
        );
        let nav_avoid_total = sim.life_sim.nav_whisker_steers
            + sim.life_sim.nav_rvo_yields
            + sim.life_sim.nav_los_shortcuts;
        assert!(
            nav_avoid_total > 0,
            "LivingDayEcosystem must exercise upgraded W10 NPC nav avoidance (whisker={}, rvo={}, los={})",
            sim.life_sim.nav_whisker_steers,
            sim.life_sim.nav_rvo_yields,
            sim.life_sim.nav_los_shortcuts
        );
    }

    #[test]
    fn w10_living_day_tour_triggers_protagonist_and_npc_sku_fx_and_nav_avoidance() {
        let content = jianghu_core::ContentRegistry::default();
        let mut sim = SimWorld::new(42, 256, 32, &content);
        let initial_hp = sim.player.hp;
        let mut director = ShowcaseDirector::new(ShowcaseKind::LivingDayEcosystem);

        for frame in 0..720u32 {
            let step = director.evaluate(frame, &sim);
            assert!(step.teleport_mm.is_none());
            for sub in 0..2u32 {
                let sub_intent = if sub == 0 {
                    step.intent
                } else {
                    step.intent.held_only()
                };
                sim.step(sub_intent);
            }
            sim.set_solar_clock(step.day_number, step.time_of_day);
        }
        assert_eq!(sim.player.hp, initial_hp);
        assert!(
            sim.sku_fx_ring.protagonist_emitted >= 1,
            "expected Protagonist SKU FX events in first 720 frames of LivingDayEcosystem"
        );
        assert!(
            sim.sku_fx_ring.npc_emitted >= 1,
            "expected autonomous NPC SKU FX events in first 720 frames of LivingDayEcosystem"
        );
        assert!(
            sim.life_sim.nav_whisker_steers
                + sim.life_sim.nav_rvo_yields
                + sim.life_sim.nav_los_shortcuts
                > 0,
            "expected W10 NPC nav avoidance telemetry > 0"
        );
    }

    #[test]
    fn sota_combat_vfx_long_1800_3act_contract_zero_stuck_24_keyframes() {
        let content = jianghu_core::ContentRegistry::default();
        let mut sim = SimWorld::new(42, 256, 32, &content);
        sim.set_combat_physics_v2_enabled(true);
        let mut director = ShowcaseDirector::new(ShowcaseKind::SotaCombatVfx);
        assert_eq!(director.total_frames, 1_800);

        let mut keyframes: Vec<(u32, String)> = Vec::new();
        let mut bursts: Vec<(u32, String)> = Vec::new();
        let mut saw_act2_indoors = false;
        let mut saw_act3_rain = false;
        let mut max_act3_elev_mm = i32::MIN;
        let mut oob_frames = 0usize;
        let mut stuck_streak = 0u32;
        let mut stuck_frames = 0usize;
        let mut max_ground_speed_mps = 0.0_f32;
        let mut ground_yaw_snaps_gt45 = 0usize;
        let mut max_ground_yaw_snap_deg = 0.0_f32;
        let mut prev_heading_deg: Option<f32> = None;
        let mut evade_dirs_completed = std::collections::BTreeSet::new();
        let mut evade_trace: Vec<(u32, u8, u8, u16)> = Vec::new();
        let mut active_evade_dir: Option<jianghu_sim::EvadeDirection> = None;
        let mut evade_stage: i32 = -1;

        for frame in 0..director.total_frames {
            let start_pos = (sim.player.x_mm, sim.player.z_mm);
            let mut step = director.evaluate(frame, &sim);
            // Mirror live `main.rs::stage_sota_combat_vfx_frame` weapon rotations & Act I/III
            // bandit staging so `lock_on_target` + weapon evade timings match 1:1 with live play!
            let stage_wc = match frame {
                240 => Some(jianghu_core::cultivation::WeaponClass::Tieshan),
                420 => Some(jianghu_core::cultivation::WeaponClass::Shuangbi),
                640 => Some(jianghu_core::cultivation::WeaponClass::Dadao),
                920 => Some(jianghu_core::cultivation::WeaponClass::Jian),
                1200 => Some(jianghu_core::cultivation::WeaponClass::Qiang),
                1460 => Some(jianghu_core::cultivation::WeaponClass::Tiegon),
                _ => None,
            };
            if let Some(target_wc) = stage_wc {
                sim.hero_build.weapon_class =
                    jianghu_core::cultivation::WeaponClass::from_u8((target_wc as u8 + 5) % 6);
                step.intent.cycle_weapon = true;
            }
            if matches!(frame, 49 | 1200) {
                let targets: &[(i32, i32)] = if frame == 49 {
                    &[(400, 6_200), (1_800, 5_200)]
                } else {
                    &[(-5_500, 15_200), (-3_300, 14_500)]
                };
                let mut placed = 0usize;
                for i in 0..sim.agents.tier0_count {
                    if sim.agents.faction[i] != jianghu_core::Faction::BlackwindBandit as u8 {
                        continue;
                    }
                    if placed < targets.len() {
                        let (tx, tz) = targets[placed];
                        sim.agents.rel_x_mm[i] = tx;
                        sim.agents.rel_z_mm[i] = tz;
                        sim.agents.elevation_mm[i] = sim.scene.terrain_height_at(tx, tz, 5_000).0;
                        sim.agents.active_building[i] = None;
                        sim.agents.is_indoors[i] = false;
                        sim.agents.hp[i] = sim.agents.max_hp[i].max(160);
                        sim.agents.ai_state[i] = jianghu_sim::AI_CHASE;
                        placed += 1;
                    }
                }
            }
            if let Some(k) = step.keyframe_name.clone() {
                keyframes.push((frame, k));
            }
            if let Some(b) = director.pending_burst_relpath.take() {
                bursts.push((frame, b));
            }
            if let Some((tx, tz)) = step.teleport_mm {
                sim.player.x_mm = tx;
                sim.player.z_mm = tz;
                sim.player.floor_level = step.teleport_floor.unwrap_or(0);
                sim.player.elevation_mm = sim.scene.terrain_height_at(tx, tz, 50_000).0;
                sim.player.vel_x_mm = 0;
                sim.player.vel_y_mm = 0;
                sim.player.vel_z_mm = 0;
                prev_heading_deg = None;
            }
            if step.lock_on_target
                && let Some((tx, tz, _)) = sim.nearest_combat_target_mm(22_000)
            {
                let dx = f32::from((tx - sim.player.x_mm).clamp(-30_000, 30_000) as i16);
                let dz = f32::from((tz - sim.player.z_mm).clamp(-30_000, 30_000) as i16);
                let len = dx.hypot(dz).max(1.0);
                step.intent.aim_x = ((dx / len) * 1000.0).clamp(-1000.0, 1000.0) as i16;
                step.intent.aim_z = ((dz / len) * 1000.0).clamp(-1000.0, 1000.0) as i16;
            }
            sim.grant_rage_bps(jianghu_sim::RAGE_MAX_BPS);
            sim.step(step.intent);
            sim.set_solar_clock(step.day_number, step.time_of_day);

            if ((185..=202).contains(&frame) || (1388..=1406).contains(&frame))
                && (sim.player.evade_phase != jianghu_sim::EvadePhase::None
                    || frame == 188
                    || frame == 1391)
            {
                evade_trace.push((
                    frame,
                    sim.player.evade_dir as u8,
                    sim.player.evade_phase as u8,
                    sim.player.yaw_u16,
                ));
            }
            match sim.player.evade_phase {
                jianghu_sim::EvadePhase::None => {
                    active_evade_dir = None;
                    evade_stage = -1;
                }
                jianghu_sim::EvadePhase::Launch => {
                    active_evade_dir = Some(sim.player.evade_dir);
                    evade_stage = 0;
                }
                jianghu_sim::EvadePhase::Glide
                    if active_evade_dir == Some(sim.player.evade_dir)
                        && (evade_stage == 0 || evade_stage == 1) =>
                {
                    evade_stage = 1;
                }
                jianghu_sim::EvadePhase::BrakeSettle
                    if active_evade_dir == Some(sim.player.evade_dir) && evade_stage == 1 =>
                {
                    evade_dirs_completed.insert(sim.player.evade_dir as u8);
                    active_evade_dir = None;
                    evade_stage = -1;
                }
                _ => {}
            }

            if (640..1200).contains(&frame) && sim.player.is_indoors {
                saw_act2_indoors = true;
            }
            if frame >= 1200 {
                if sim.weather.regime == jianghu_sim::WeatherRegime::JiangnanRain {
                    saw_act3_rain = true;
                }
                max_act3_elev_mm = max_act3_elev_mm.max(sim.player.elevation_mm);
            }
            let end_pos = (sim.player.x_mm, sim.player.z_mm);
            if step.teleport_mm.is_none() && !sim.player.on_rooftop {
                let spd =
                    (sim.player.vel_x_mm as f32 * 0.001).hypot(sim.player.vel_z_mm as f32 * 0.001);
                max_ground_speed_mps = max_ground_speed_mps.max(spd);
                let dx_m = (end_pos.0 - start_pos.0) as f32 * 0.001;
                let dz_m = (end_pos.1 - start_pos.1) as f32 * 0.001;
                if dx_m.hypot(dz_m) >= 0.02 && spd >= 0.5 {
                    let hdg = dx_m.atan2(dz_m).to_degrees();
                    if let Some(prev_h) = prev_heading_deg {
                        let mut diff = (hdg - prev_h + 180.0).rem_euclid(360.0) - 180.0;
                        if diff < -180.0 {
                            diff += 360.0;
                        }
                        let snap = diff.abs();
                        max_ground_yaw_snap_deg = max_ground_yaw_snap_deg.max(snap);
                        if snap > 45.0 {
                            ground_yaw_snaps_gt45 += 1;
                        }
                    }
                    prev_heading_deg = Some(hdg);
                } else {
                    prev_heading_deg = None;
                }
            }
            if crate::track_qa::is_out_of_bounds(
                &sim,
                end_pos.0 as f32 * 0.001,
                end_pos.1 as f32 * 0.001,
            ) {
                oob_frames += 1;
            }
            let move_req =
                (i32::from(step.intent.move_x).abs() + i32::from(step.intent.move_z).abs()) > 400;
            let moved_l1 = (end_pos.0 - start_pos.0).abs() + (end_pos.1 - start_pos.1).abs();
            if step.teleport_mm.is_none() && move_req && moved_l1 < 25 {
                stuck_streak += 1;
                if stuck_streak == 24 {
                    stuck_frames += 1;
                }
            } else {
                stuck_streak = 0;
            }
        }

        assert_eq!(keyframes.len(), 24, "keyframes={keyframes:?}");
        for (i, (_, name)) in keyframes.iter().enumerate() {
            assert_eq!(name, &format!("sota_vfx_{i:02}.png"));
        }
        assert_eq!(
            bursts.len(),
            6,
            "expected qa/burst_00 + qa/burst_01 (6 frames), got {bursts:?}"
        );
        assert!(
            saw_act2_indoors,
            "Act II must fight inside enclosed Qinghe Tavern 1F"
        );
        assert!(
            saw_act3_rain,
            "Act III must activate JiangnanRain on frame 1200"
        );
        assert!(
            max_act3_elev_mm >= 1_100,
            "Act III must ascend Qinghe Hongqiao arch (max_act3_elev_mm={max_act3_elev_mm})"
        );
        assert_eq!(oob_frames, 0, "SotaCombatVfx must have 0 OOB frames");
        assert_eq!(stuck_frames, 0, "SotaCombatVfx must have 0 stuck events");
        assert!(
            max_ground_speed_mps <= 10.5,
            "SotaCombatVfx must never rocket-slide > 10.5 m/s (got {max_ground_speed_mps:.2} m/s)"
        );
        assert_eq!(
            ground_yaw_snaps_gt45, 0,
            "SotaCombatVfx must have 0 ground combat-to-loco yaw snaps > 45° (max={max_ground_yaw_snap_deg:.1}°)"
        );
        assert!(
            evade_dirs_completed.contains(&(jianghu_sim::EvadeDirection::Left as u8))
                && evade_dirs_completed.contains(&(jianghu_sim::EvadeDirection::Backward as u8)),
            "SotaCombatVfx must complete both Left and Backward 3-phase directional evades (P1-2), got {evade_dirs_completed:?}, trace={evade_trace:?}"
        );
    }

    #[test]
    fn w14_sota_vfx_16_act2_framing_centers_tavern_relief_and_cuts_burst_drift() {
        const {
            assert!(SOTA_ACT2_EYE_PAN_X_M <= 0.16);
            assert!(SOTA_ACT2_FOV_DEG >= 52.0 && SOTA_ACT2_FOV_DEG <= 55.0);
        }
        let content = jianghu_core::ContentRegistry::default();
        let mut sim = SimWorld::new(42, 128, 16, &content);
        sim.player.x_mm = -3_900;
        sim.player.z_mm = -4_400;
        sim.player.is_indoors = true;
        let mut director = ShowcaseDirector::new(ShowcaseKind::SotaCombatVfx);

        let step_16 = director.evaluate(1_128, &sim);
        assert_eq!(step_16.keyframe_name.as_deref(), Some("sota_vfx_16.png"));
        let pose_16 = step_16
            .archviz_pose
            .expect("sota_vfx_16 must emit an Act II ArchVizPose");
        assert!((pose_16.fov_deg - SOTA_ACT2_FOV_DEG).abs() < 1e-4);
        let hx = sim.player.x_mm as f32 * 0.001;
        // Eye stays cleanly left of hero to frame the brick hearth, crane rug, brocade runner & lattice wall!
        assert!(
            pose_16.eye_pos[0] < hx - 1.45,
            "sota_vfx_16 eye_x ({:.3}) must stay left of blank east plaster corner (hx={hx:.3})",
            pose_16.eye_pos[0]
        );
        assert!(
            pose_16.look_target[0] < hx,
            "sota_vfx_16 look_target.x ({:.3}) must bias toward hearth & dressed partition",
            pose_16.look_target[0]
        );

        // Smooth zero-cut burst continuity across `burst_mid_seg` (`900..=902`).
        let p0 = director.evaluate(900, &sim).archviz_pose.unwrap();
        let p2 = director.evaluate(902, &sim).archviz_pose.unwrap();
        let drift_x = (p2.eye_pos[0] - p0.eye_pos[0]).abs();
        assert!(
            drift_x <= 0.002,
            "Act II burst_mid_seg horizontal drift must stay <= 2 mm across 3 frames, got {drift_x:.5} m"
        );
    }

    #[test]
    fn w15_locomotion_stress_tour_1800_frames_60fps_bounded_accel_zero_snaps_all_6_beats() {
        use jianghu_sim::{LocomotionIntentState, LocomotionPaceGear};

        let content = jianghu_core::ContentRegistry::default();
        let mut sim = SimWorld::new(42, 256, 32, &content);
        let mut director = ShowcaseDirector::new(ShowcaseKind::LocomotionStress);
        assert_eq!(director.total_frames, 1_800);

        let mut keyframes = Vec::new();
        let mut bursts = Vec::new();
        let mut oob_frames = 0usize;
        let mut stuck_streak = 0u32;
        let mut stuck_events: Vec<(u32, u8, i32, i32, jianghu_sim::LocomotionIntentState)> =
            Vec::new();
        let mut teleport_count = 0usize;
        let mut saw_turn_right = false;
        let mut saw_turn_left = false;
        let mut saw_start = false;
        let mut saw_stroll = false;
        let mut saw_walk = false;
        let mut saw_jog = false;
        let mut saw_sprint = false;
        let mut saw_pivot_brake = false;
        let mut saw_stop_settle = false;
        let mut saw_strafe = false;
        let mut saw_indoors = false;
        let mut max_indoor_speed_mps = 0.0_f32;
        let mut max_bridge_elev_mm = 0_i32;
        let mut max_bridge_slope_deg = 0.0_f32;
        let mut saw_promenade_crowd = false;
        let mut bridge_blocker_hits: Vec<(u32, &'static str, i32, i32, [f32; 3])> = Vec::new();
        let mut street_sightline_violations: Vec<(u32, String, f32)> = Vec::new();
        let mut companion_blocker_hits: Vec<(u32, String, &'static str, f32, f32)> = Vec::new();
        let mut burst01_max_speed_mps = 0.0_f32;
        let mut accels = Vec::with_capacity(1_800);
        let mut yaw_snaps_gt45 = 0usize;
        let mut max_yaw_snap_deg = 0.0_f32;

        let angle_diff_deg = |a: f32, b: f32| -> f32 {
            let mut d = (b - a + 180.0).rem_euclid(360.0) - 180.0;
            if d < -180.0 {
                d += 360.0;
            }
            d.abs()
        };

        let mut prev_pos = (sim.player.x_mm, sim.player.z_mm);
        let mut prev_speed = 0.0_f32;
        let mut prev_facing_deg = f32::from(sim.player.yaw_u16) * 360.0 / 65_536.0;
        let mut prev_heading_deg: Option<f32> = None;

        for frame in 0..director.total_frames {
            let step = director.evaluate(frame, &sim);
            assert_eq!(director.exact_substeps_override, Some(1));
            assert!(
                step.teleport_mm.is_none(),
                "frame {frame}: LocomotionStress must have 0 teleports"
            );
            assert!(
                director
                    .cinema_override
                    .as_ref()
                    .is_some_and(|c| c.hud_clean),
                "frame {frame}: LocomotionStress must hide HUD cleanly"
            );
            if let Some(k) = step.keyframe_name.clone() {
                keyframes.push((frame, k));
            }
            if let Some(b) = director.pending_burst_relpath.take() {
                bursts.push((frame, b));
            }
            let raw_pose = step
                .archviz_pose
                .expect("LocomotionStress must emit a continuous close-up ArchVizPose");

            sim.step(step.intent);
            sim.set_solar_clock(step.day_number, step.time_of_day);

            let resolved_pose = director.shot_anchor.resolve(raw_pose, &sim);
            let eye = bevy::prelude::Vec3::from_array(resolved_pose.eye_pos);
            let look = bevy::prelude::Vec3::from_array(resolved_pose.look_target);
            let cam_dist = eye.distance(look);
            assert!(
                (2.5..=4.5).contains(&cam_dist),
                "frame {frame}: close-up camera distance must stay ~2.6-3.8m, got {cam_dist:.2}m"
            );
            let is_open_street_shot = step.keyframe_name.as_deref().is_some_and(|k| {
                matches!(
                    k,
                    "loco_01.png"
                        | "loco_02.png"
                        | "loco_03.png"
                        | "loco_04.png"
                        | "loco_05.png"
                        | "loco_06.png"
                        | "loco_07.png"
                        | "loco_08.png"
                        | "loco_09.png"
                        | "loco_16.png"
                        | "loco_17.png"
                        | "loco_18.png"
                )
            }) || (8..=10).contains(&frame)
                || (1_776..=1_778).contains(&frame);
            if is_open_street_shot && !(7.0..=9.85).contains(&eye.z) {
                street_sightline_violations.push((
                    frame,
                    step.keyframe_name
                        .clone()
                        .unwrap_or_else(|| "burst".to_owned()),
                    eye.z,
                ));
            }
            if is_open_street_shot {
                // Verify ZERO North-Arcade wine posts, flags, cloth masts, or Feast brazier
                // lie within `0.65 m` of the camera-to-hero sightline segment!
                let ax = eye.x;
                let az = eye.z;
                let bx = sim.player.x_mm as f32 * 0.001;
                let bz = sim.player.z_mm as f32 * 0.001;
                let seg_x = bx - ax;
                let seg_z = bz - az;
                let seg_len_sq = (seg_x * seg_x + seg_z * seg_z).max(1e-6);
                let check_blocker = |label: &str, ox_mm: i32, oz_mm: i32, min_clear_m: f32| {
                    let ox = ox_mm as f32 * 0.001;
                    let oz = oz_mm as f32 * 0.001;
                    let t = (((ox - ax) * seg_x + (oz - az) * seg_z) / seg_len_sq).clamp(0.0, 0.95);
                    let cx = ax + seg_x * t;
                    let cz = az + seg_z * t;
                    let d = (ox - cx).hypot(oz - cz);
                    assert!(
                        d >= min_clear_m,
                        "frame {frame} ({:?}): `{label}` at ({ox:.2}, {oz:.2}) obstructs camera->hero ray ({ax:.2},{az:.2})->({bx:.2},{bz:.2}) at dist={d:.2}m (t={t:.2})",
                        step.keyframe_name
                    );
                };
                for &(px, pz) in &jianghu_world::qinghe::WINE_POSTS {
                    check_blocker("WINE_POST", px, pz, 0.65);
                }
                for mast in &jianghu_world::qinghe::layout::CLOTH_MASTS {
                    check_blocker("CLOTH_MAST", mast.foot.0, mast.foot.1, 0.65);
                }
                check_blocker(
                    "BREAKFAST_FLAG",
                    jianghu_world::qinghe::layout::BREAKFAST_FLAG.0,
                    jianghu_world::qinghe::layout::BREAKFAST_FLAG.1,
                    0.65,
                );
                check_blocker(
                    "TEA_FLAG",
                    jianghu_world::qinghe::layout::TEA_FLAG.0,
                    jianghu_world::qinghe::layout::TEA_FLAG.1,
                    0.65,
                );
                check_blocker("FEAST_BRAZIER", -6_175, 3_800, 0.95);
                for m in &sim.companion_squad.members {
                    if m.recruited {
                        let ox = m.x_mm as f32 * 0.001;
                        let oz = m.z_mm as f32 * 0.001;
                        let t = ((ox - ax) * seg_x + (oz - az) * seg_z) / seg_len_sq;
                        if (0.05..=0.88).contains(&t) {
                            let cx = ax + seg_x * t;
                            let cz = az + seg_z * t;
                            let d = (ox - cx).hypot(oz - cz);
                            if d < 0.55 {
                                companion_blocker_hits.push((
                                    frame,
                                    step.keyframe_name
                                        .clone()
                                        .unwrap_or_else(|| "burst".to_owned()),
                                    m.id.name_zh(),
                                    t,
                                    d,
                                ));
                            }
                        }
                    }
                }
                if (8..=10).contains(&frame)
                    || (1_776..=1_778).contains(&frame)
                    || step.keyframe_name.as_deref() == Some("loco_01.png")
                {
                    for i in 0..sim.agents.tier0_count {
                        if sim.agents.ai_state[i] == jianghu_sim::AI_DEAD {
                            continue;
                        }
                        let ox = sim.agents.rel_x_mm[i] as f32 * 0.001;
                        let oz = sim.agents.rel_z_mm[i] as f32 * 0.001;
                        let t = ((ox - ax) * seg_x + (oz - az) * seg_z) / seg_len_sq;
                        if (0.05..=0.92).contains(&t) {
                            let cx = ax + seg_x * t;
                            let cz = az + seg_z * t;
                            let d = (ox - cx).hypot(oz - cz);
                            if d < 0.70 {
                                companion_blocker_hits.push((
                                    frame,
                                    step.keyframe_name
                                        .clone()
                                        .unwrap_or_else(|| "burst_npc".to_owned()),
                                    "tier0_npc",
                                    t,
                                    d,
                                ));
                            }
                        }
                    }
                }
            }
            let chest = crate::framing::HeroView::new(&sim, Some(eye)).chest();
            if let Some(b) = crate::camera_collision::bridge_blocker(&sim.scene, eye, chest) {
                bridge_blocker_hits.push((
                    frame,
                    b,
                    sim.player.x_mm,
                    sim.player.z_mm,
                    eye.to_array(),
                ));
            }

            let cur_pos = (sim.player.x_mm, sim.player.z_mm);
            let step_manhattan_mm = (cur_pos.0 - prev_pos.0).abs() + (cur_pos.1 - prev_pos.1).abs();
            let dx_m = (cur_pos.0 - prev_pos.0) as f32 * 0.001;
            let dz_m = (cur_pos.1 - prev_pos.1) as f32 * 0.001;
            let horiz_m = dx_m.hypot(dz_m);
            if frame > 0 && horiz_m > 1.5 {
                teleport_count += 1;
            }

            let speed_mps =
                (sim.player.vel_x_mm as f32 * 0.001).hypot(sim.player.vel_z_mm as f32 * 0.001);
            if (1_776..=1_778).contains(&frame) {
                burst01_max_speed_mps = burst01_max_speed_mps.max(speed_mps);
            }
            let facing_deg = f32::from(sim.player.yaw_u16) * 360.0 / 65_536.0;
            if frame > 0 {
                let accel = (speed_mps - prev_speed).abs() * 60.0;
                accels.push(accel);

                let mut snap = angle_diff_deg(prev_facing_deg, facing_deg);
                if !sim.player.on_rooftop && horiz_m >= 0.02 && speed_mps >= 0.5 {
                    let hdg = dx_m.atan2(dz_m).to_degrees();
                    if let Some(prev_h) = prev_heading_deg {
                        snap = snap.max(angle_diff_deg(prev_h, hdg));
                    }
                    prev_heading_deg = Some(hdg);
                } else {
                    prev_heading_deg = None;
                }
                max_yaw_snap_deg = max_yaw_snap_deg.max(snap);
                if snap > 45.0 {
                    yaw_snaps_gt45 += 1;
                }
            }
            prev_pos = cur_pos;
            prev_speed = speed_mps;
            prev_facing_deg = facing_deg;

            match sim.player.loco_intent {
                LocomotionIntentState::TurnInPlaceRight => saw_turn_right = true,
                LocomotionIntentState::TurnInPlaceLeft => saw_turn_left = true,
                LocomotionIntentState::Start => saw_start = true,
                LocomotionIntentState::Walk => saw_walk = true,
                LocomotionIntentState::Jog => saw_jog = true,
                LocomotionIntentState::Sprint => saw_sprint = true,
                LocomotionIntentState::PivotBrake => saw_pivot_brake = true,
                LocomotionIntentState::StopSettle => saw_stop_settle = true,
                LocomotionIntentState::Strafe => saw_strafe = true,
                _ => {}
            }
            if sim.player.pace_gear == LocomotionPaceGear::Stroll && speed_mps > 0.8 {
                saw_stroll = true;
            }
            if sim.player.is_indoors {
                saw_indoors = true;
                max_indoor_speed_mps = max_indoor_speed_mps.max(speed_mps);
            }
            if sim.player.z_mm >= 11_250 && sim.player.z_mm <= 20_150 {
                max_bridge_elev_mm = max_bridge_elev_mm.max(sim.player.elevation_mm);
                max_bridge_slope_deg =
                    max_bridge_slope_deg.max(crate::track_qa::sample_real_local_slope_deg(&sim));
            }
            if frame >= 1_550 && !sim.player.is_indoors {
                let near_npc = (0..sim.agents.tier0_count).any(|i| {
                    sim.agents.ai_state[i] != jianghu_sim::AI_DEAD
                        && dist_mm(&sim, sim.agents.rel_x_mm[i], sim.agents.rel_z_mm[i]) <= 12_000
                });
                if near_npc {
                    saw_promenade_crowd = true;
                }
            }

            if crate::track_qa::is_out_of_bounds(
                &sim,
                cur_pos.0 as f32 * 0.001,
                cur_pos.1 as f32 * 0.001,
            ) {
                oob_frames += 1;
            }
            let move_req =
                (i32::from(step.intent.move_x).abs() + i32::from(step.intent.move_z).abs()) > 400;
            let stuck_min_mm = crate::track_qa::stuck_motion_threshold_mm(1);
            if frame > 0 && move_req && step_manhattan_mm < stuck_min_mm {
                stuck_streak += 1;
                if stuck_streak == 24 {
                    stuck_events.push((
                        frame,
                        director.loco_stress_phase,
                        cur_pos.0,
                        cur_pos.1,
                        sim.player.loco_intent,
                    ));
                }
            } else {
                stuck_streak = 0;
            }
        }

        accels.sort_by(|a, b| a.total_cmp(b));
        let p99_idx = ((accels.len() * 99) / 100).min(accels.len().saturating_sub(1));
        let accel_p99 = accels.get(p99_idx).copied().unwrap_or(0.0);

        assert_eq!(keyframes.len(), 18, "keyframes={keyframes:?}");
        for (i, (_, name)) in keyframes.iter().enumerate() {
            assert_eq!(name, &format!("loco_{:02}.png", i + 1));
        }
        assert_eq!(
            bursts.len(),
            6,
            "expected qa/burst_00 + qa/burst_01 (6 frames), got {bursts:?}"
        );
        assert_eq!(teleport_count, 0, "LocomotionStress must have 0 teleports");
        assert_eq!(oob_frames, 0, "LocomotionStress must have 0 OOB frames");
        assert!(
            stuck_events.is_empty(),
            "LocomotionStress must have 0 stuck events, got {stuck_events:?} (end_pos=({}, {}), phase={}, max_bridge_elev={}, saw_indoors={}, accel_p99={accel_p99:.2}, yaw_snaps_gt45={yaw_snaps_gt45}, max_yaw_snap={max_yaw_snap_deg:.1})",
            sim.player.x_mm,
            sim.player.z_mm,
            director.loco_stress_phase,
            max_bridge_elev_mm,
            saw_indoors
        );
        assert!(
            bridge_blocker_hits.is_empty(),
            "ShotAnchor::follow_hero must prevent all bridge camera blockers, got {bridge_blocker_hits:?}"
        );
        assert!(
            street_sightline_violations.is_empty(),
            "open-street keyframes & static bursts must keep camera in open road z in [7.0, 9.85]m, got {street_sightline_violations:?}"
        );
        assert!(
            companion_blocker_hits.is_empty(),
            "open-street keyframes & static bursts must keep companions clear of camera->hero ray, got {companion_blocker_hits:?}"
        );
        assert!(
            sim.player.x_mm >= -1_000,
            "Beat 6 finale must walk onto wide-open East Long Street clear of the tavern brazier (end x_mm={}, z_mm={})",
            sim.player.x_mm,
            sim.player.z_mm
        );
        assert!(
            burst01_max_speed_mps <= 0.05,
            "qa/burst_01 (f1776..=1778) must occur in calm settled Idle, got {burst01_max_speed_mps:.3} m/s"
        );
        assert!(
            accel_p99 <= 18.0,
            "root accel P99 must stay <= 18.0 m/s², got {accel_p99:.2} m/s²"
        );
        assert_eq!(
            yaw_snaps_gt45, 0,
            "must have 0 ground yaw snaps > 45° (max_yaw_snap_deg={max_yaw_snap_deg:.1}°)"
        );
        assert!(saw_turn_right, "Beat 1 must exercise TurnInPlaceRight");
        assert!(saw_turn_left, "Beat 1 must exercise TurnInPlaceLeft");
        assert!(saw_start, "Beat 2 must exercise C1 Start");
        assert!(saw_stroll, "Beat 2 must exercise Stroll (1.45 m/s)");
        assert!(saw_walk, "Beat 2 must exercise Walk (2.25 m/s)");
        assert!(saw_jog, "Beat 2 must exercise Jog (3.85 m/s)");
        assert!(saw_sprint, "Beat 2 must exercise Sprint (6.0 m/s)");
        assert!(saw_pivot_brake, "Beat 3 must exercise 180° PivotBrake");
        assert!(saw_stop_settle, "Beat 3 must exercise StopSettle");
        assert!(
            saw_strafe,
            "Beat 3 must exercise guard-locked Strafe L/R & Backpedal"
        );
        assert!(
            max_bridge_elev_mm >= 1_450,
            "Beat 4 must crest Rainbow Bridge (max_bridge_elev_mm={max_bridge_elev_mm})"
        );
        assert!(
            max_bridge_slope_deg >= 20.0,
            "Beat 4 must register real ~29.1° Rainbow Bridge slope (max={max_bridge_slope_deg:.1}°)"
        );
        assert!(saw_indoors, "Beat 5 must enter enclosed Qinghe Tavern 1F");
        assert!(
            max_indoor_speed_mps <= 2.55,
            "Beat 5 indoor walk must stay pace-moderated <= 2.4 m/s (got {max_indoor_speed_mps:.2} m/s)"
        );
        assert!(
            saw_promenade_crowd,
            "Beat 6 must walk alongside live nearby Qinghe street citizens"
        );
    }

    #[test]
    fn w16_battle_style_stress_tour_1800_frames_60fps_all_6_beats_zero_snaps() {
        use jianghu_sim::{EvadeDirection, EvadePhase, HitReactKind, ParryPhase, StrikePhase};

        let content = jianghu_core::ContentRegistry::default();
        let mut sim = SimWorld::new(42, 256, 32, &content);
        sim.set_combat_physics_v2_enabled(true);
        sim.hero_build.uniform = jianghu_core::HeroUniformId::SixDoorsFeiyu;
        let mut director = ShowcaseDirector::new(ShowcaseKind::BattleStyleStress);
        assert_eq!(director.total_frames, 1_800);

        let mut keyframes = Vec::new();
        let mut bursts = Vec::new();
        let mut oob_frames = 0usize;
        let mut teleport_count = 0usize;
        let mut stuck_streak = 0u32;
        let mut stuck_events: Vec<(u32, i32, i32)> = Vec::new();
        let mut bridge_blocker_hits: Vec<(u32, &'static str)> = Vec::new();
        let mut yaw_snaps_gt45 = 0usize;
        let mut yaw_snap_events: Vec<(u32, f32, i32, i32)> = Vec::new();
        let mut max_yaw_snap_deg = 0.0_f32;
        let mut max_ground_speed_mps = 0.0_f32;
        let mut burst00_max_speed_mps = 0.0_f32;
        let mut burst01_max_speed_mps = 0.0_f32;

        // Clinical 6-beat coverage flags
        let mut strike_stage: i32 = -1;
        let mut complete_4phase_strikes = 0u32;
        let mut evade_dirs_completed = std::collections::BTreeSet::new();
        let mut active_evade_dir: Option<EvadeDirection> = None;
        let mut evade_stage: i32 = -1;
        let mut weapons_seen = std::collections::BTreeSet::new();
        let mut saw_parry_deflect = false;
        let mut saw_hitstop = false;
        let mut saw_riposte = false;
        let mut saw_target_stagger = false;
        let mut saw_collapse_fall = false;
        let mut max_bridge_combat_elev_mm = 0_i32;
        let mut max_bridge_combat_slope_deg = 0.0_f32;
        let mut saw_beat6_companion = false;
        let mut floating_feet_hits: Vec<(u32, i32, i32, f32)> = Vec::new();
        let mut bridge_deck_offside_hits: Vec<(u32, i32, i32)> = Vec::new();
        let mut beat6_umbrella_risk_hits: Vec<(u32, i32, i32)> = Vec::new();

        let mut prev_pos = (sim.player.x_mm, sim.player.z_mm);
        let mut prev_heading_deg: Option<f32> = None;

        for frame in 0..director.total_frames {
            let mut step = director.evaluate(frame, &sim);
            assert_eq!(director.exact_substeps_override, Some(1));
            assert!(
                step.teleport_mm.is_none(),
                "frame {frame}: BattleStyleStress must have 0 hero teleports"
            );
            assert!(
                director
                    .cinema_override
                    .as_ref()
                    .is_some_and(|c| c.hud_clean),
                "frame {frame}: BattleStyleStress must hide HUD cleanly"
            );
            stage_battle_style_stress_frame(frame, &mut sim, &mut step);
            if step.ensure_full_rage {
                sim.grant_rage_bps(jianghu_sim::RAGE_MAX_BPS);
            }
            if step.lock_on_target
                && let Some((tx, tz, _)) = sim.nearest_combat_target_mm(22_000)
            {
                let dx = f32::from((tx - sim.player.x_mm).clamp(-30_000, 30_000) as i16);
                let dz = f32::from((tz - sim.player.z_mm).clamp(-30_000, 30_000) as i16);
                let len = dx.hypot(dz).max(1.0);
                step.intent.aim_x = ((dx / len) * 1000.0).clamp(-1000.0, 1000.0) as i16;
                step.intent.aim_z = ((dz / len) * 1000.0).clamp(-1000.0, 1000.0) as i16;
            }
            if let Some(k) = step.keyframe_name.clone() {
                keyframes.push((frame, k));
            }
            if let Some(b) = director.pending_burst_relpath.take() {
                bursts.push((frame, b));
            }
            let raw_pose = step
                .archviz_pose
                .expect("BattleStyleStress must emit a continuous close-up ArchVizPose");

            sim.step(step.intent);
            sim.set_solar_clock(step.day_number, step.time_of_day);

            if !sim.player.is_indoors
                && !sim.player.on_rooftop
                && sim.player.vel_y_mm == 0
                && sim.player.floor_level == 0
            {
                let exp_floor_mm = crate::track_qa::resolve_expected_floor_mm(&sim);
                let gap_m = (sim.player.elevation_mm - exp_floor_mm) as f32 * 0.001;
                if !(-0.45..=0.55).contains(&gap_m) {
                    floating_feet_hits.push((frame, sim.player.x_mm, sim.player.z_mm, gap_m));
                }
            }
            if (1_260..=1_410).contains(&frame)
                && sim.player.z_mm >= 11_250
                && !(-5_650..=-3_150).contains(&sim.player.x_mm)
            {
                bridge_deck_offside_hits.push((frame, sim.player.x_mm, sim.player.z_mm));
            }
            if frame >= 1_500 && (sim.player.x_mm < -3_800 || sim.player.z_mm > 8_800) {
                beat6_umbrella_risk_hits.push((frame, sim.player.x_mm, sim.player.z_mm));
            }

            let resolved_pose = director.shot_anchor.resolve(raw_pose, &sim);
            let eye = bevy::prelude::Vec3::from_array(resolved_pose.eye_pos);
            let look = bevy::prelude::Vec3::from_array(resolved_pose.look_target);
            let cam_dist = eye.distance(look);
            assert!(
                (3.0..=5.0).contains(&cam_dist),
                "frame {frame}: BattleStyleStress close-up camera distance must stay ~3.8-4.4m, got {cam_dist:.2}m"
            );
            let chest = crate::framing::HeroView::new(&sim, Some(eye)).chest();
            if let Some(b) = crate::camera_collision::bridge_blocker(&sim.scene, eye, chest) {
                bridge_blocker_hits.push((frame, b));
            }

            let cur_pos = (sim.player.x_mm, sim.player.z_mm);
            let step_manhattan_mm = (cur_pos.0 - prev_pos.0).abs() + (cur_pos.1 - prev_pos.1).abs();
            let dx_m = (cur_pos.0 - prev_pos.0) as f32 * 0.001;
            let dz_m = (cur_pos.1 - prev_pos.1) as f32 * 0.001;
            let horiz_m = dx_m.hypot(dz_m);
            if frame > 0 && horiz_m > 1.5 {
                teleport_count += 1;
            }
            let spd =
                (sim.player.vel_x_mm as f32 * 0.001).hypot(sim.player.vel_z_mm as f32 * 0.001);
            max_ground_speed_mps = max_ground_speed_mps.max(spd);
            if (10..=12).contains(&frame) {
                burst00_max_speed_mps = burst00_max_speed_mps.max(spd);
            }
            if (1_766..=1_768).contains(&frame) {
                burst01_max_speed_mps = burst01_max_speed_mps.max(spd);
            }
            if frame > 0 && !sim.player.on_rooftop && horiz_m >= 0.02 && spd >= 0.5 {
                let hdg = dx_m.atan2(dz_m).to_degrees();
                if let Some(prev_h) = prev_heading_deg {
                    let mut diff = (hdg - prev_h + 180.0).rem_euclid(360.0) - 180.0;
                    if diff < -180.0 {
                        diff += 360.0;
                    }
                    let snap = diff.abs();
                    max_yaw_snap_deg = max_yaw_snap_deg.max(snap);
                    if snap > 45.0 {
                        yaw_snaps_gt45 += 1;
                        yaw_snap_events.push((frame, snap, cur_pos.0, cur_pos.1));
                    }
                }
                prev_heading_deg = Some(hdg);
            } else {
                prev_heading_deg = None;
            }
            prev_pos = cur_pos;

            if crate::track_qa::is_out_of_bounds(
                &sim,
                cur_pos.0 as f32 * 0.001,
                cur_pos.1 as f32 * 0.001,
            ) {
                oob_frames += 1;
            }
            let move_req =
                (i32::from(step.intent.move_x).abs() + i32::from(step.intent.move_z).abs()) > 400;
            if frame > 0
                && move_req
                && step_manhattan_mm < crate::track_qa::stuck_motion_threshold_mm(1)
            {
                stuck_streak += 1;
                if stuck_streak == 24 {
                    stuck_events.push((frame, cur_pos.0, cur_pos.1));
                }
            } else {
                stuck_streak = 0;
            }

            // Track 4-phase strike progression
            match sim.player.strike_phase {
                StrikePhase::None => strike_stage = -1,
                StrikePhase::Anticipation => strike_stage = 0,
                StrikePhase::ActiveStrike if strike_stage == 0 || strike_stage == 1 => {
                    strike_stage = 1;
                }
                StrikePhase::FollowThrough if strike_stage == 1 || strike_stage == 2 => {
                    strike_stage = 2;
                }
                StrikePhase::CancelRecovery if strike_stage == 2 => {
                    complete_4phase_strikes += 1;
                    strike_stage = -1;
                }
                _ => {}
            }

            // Track 4-way 3-phase evade progression (`Launch -> Glide -> BrakeSettle`)
            match sim.player.evade_phase {
                EvadePhase::None => {
                    active_evade_dir = None;
                    evade_stage = -1;
                }
                EvadePhase::Launch => {
                    active_evade_dir = Some(sim.player.evade_dir);
                    evade_stage = 0;
                }
                EvadePhase::Glide
                    if active_evade_dir == Some(sim.player.evade_dir)
                        && (evade_stage == 0 || evade_stage == 1) =>
                {
                    evade_stage = 1;
                }
                EvadePhase::BrakeSettle
                    if active_evade_dir == Some(sim.player.evade_dir) && evade_stage == 1 =>
                {
                    evade_dirs_completed.insert(sim.player.evade_dir as u8);
                    active_evade_dir = None;
                    evade_stage = -1;
                }
                _ => {}
            }

            weapons_seen.insert(sim.player_weapon_family() as u8);
            if matches!(sim.player.parry_phase, ParryPhase::ParryRecoil) {
                saw_parry_deflect = true;
            }
            if sim.player.hitstop_ticks >= 2 {
                saw_hitstop = true;
            }
            if sim.player.combat_style_state.beat == jianghu_sim::CombatBeatKind::Riposte {
                saw_riposte = true;
            }
            for i in 0..sim.agents.tier0_count {
                let hr = sim.agent_hit_react(i);
                if hr.kind == HitReactKind::Stagger {
                    saw_target_stagger = true;
                }
                if hr.kind == HitReactKind::CollapseFall {
                    saw_collapse_fall = true;
                }
            }
            if (1_200..1_450).contains(&frame) && sim.player.z_mm >= 11_250 {
                max_bridge_combat_elev_mm = max_bridge_combat_elev_mm.max(sim.player.elevation_mm);
                max_bridge_combat_slope_deg = max_bridge_combat_slope_deg
                    .max(crate::track_qa::sample_real_local_slope_deg(&sim));
            }
            if (1_500..1_670).contains(&frame)
                && sim.companion_squad.members.iter().any(|m| m.recruited)
            {
                saw_beat6_companion = true;
            }
        }

        assert_eq!(keyframes.len(), 18, "keyframes={keyframes:?}");
        for (i, (_, name)) in keyframes.iter().enumerate() {
            assert_eq!(name, &format!("battle_{:02}.png", i + 1));
        }
        assert_eq!(
            bursts.len(),
            6,
            "expected qa/burst_00 + qa/burst_01 (6 frames), got {bursts:?}"
        );
        assert_eq!(teleport_count, 0, "BattleStyleStress must have 0 teleports");
        assert_eq!(oob_frames, 0, "BattleStyleStress must have 0 OOB frames");
        assert!(
            stuck_events.is_empty(),
            "BattleStyleStress must have 0 STUCK_MOTION events, got {stuck_events:?}"
        );
        assert!(
            bridge_blocker_hits.is_empty(),
            "BattleStyleStress must have 0 bridge camera blockers, got {bridge_blocker_hits:?}"
        );
        assert!(
            floating_feet_hits.is_empty(),
            "BattleStyleStress must have 0 FLOATING_FEET / TERRAIN_SINK anomalies, got {floating_feet_hits:?}"
        );
        assert!(
            bridge_deck_offside_hits.is_empty(),
            "Beat 5 bridge combat & evade must stay strictly inside bridge deck x in [-5.65, -3.15]m, got {bridge_deck_offside_hits:?}"
        );
        assert!(
            beat6_umbrella_risk_hits.is_empty(),
            "Beat 6 skirmish & finale must stay on open sunlit Qinghe Long Street clear of the west-canal umbrella (x >= -3.8m, z <= 8.8m), got first hits {:?}",
            &beat6_umbrella_risk_hits[..beat6_umbrella_risk_hits.len().min(6)]
        );
        assert!(
            max_ground_speed_mps <= 18.0,
            "BattleStyleStress ground speed must stay <= 18 m/s (got {max_ground_speed_mps:.2} m/s)"
        );
        assert_eq!(
            yaw_snaps_gt45, 0,
            "BattleStyleStress must have 0 ground yaw snaps > 45° (max={max_yaw_snap_deg:.1}°, events={yaw_snap_events:?})"
        );
        assert!(
            complete_4phase_strikes >= 4,
            "expected >= 4 full 4-phase strikes across Beats 1/3/4/5/6, got {complete_4phase_strikes}"
        );
        assert_eq!(
            evade_dirs_completed.len(),
            4,
            "Beat 2 must complete all 4 directional 3-phase evades (Fwd/Right/Back/Left), got {evade_dirs_completed:?}"
        );
        assert!(
            weapons_seen.len() >= 5,
            "Beat 3 must exercise Jian/Dadao/Qiang/Shuangbi/Tieshan (>=5 weapons), got {weapons_seen:?}"
        );
        assert!(
            saw_parry_deflect,
            "Beat 4 must trigger live timed ParryDeflect"
        );
        assert!(saw_hitstop, "Beat 4 must trigger crisp >=2-tick hitstop");
        assert!(saw_riposte, "Beat 4 must unleash Riposte counter-strike");
        assert!(
            saw_target_stagger,
            "Beat 4 must apply multi-tick HitReactKind::Stagger"
        );
        assert!(
            saw_collapse_fall,
            "Beat 4 must apply multi-tick HitReactKind::CollapseFall"
        );
        assert!(
            max_bridge_combat_elev_mm >= 1_200 && max_bridge_combat_slope_deg >= 20.0,
            "Beat 5 must fight on sloped Qinghe Rainbow Bridge (elev={max_bridge_combat_elev_mm}mm, slope={max_bridge_combat_slope_deg:.1}°)"
        );
        assert!(
            saw_beat6_companion,
            "Beat 6 must fight alongside recruited LinWan companion"
        );
        assert!(
            burst00_max_speed_mps <= 0.05 && burst01_max_speed_mps <= 0.05,
            "both static bursts must be settled Idle <= 0.05 m/s (b00={burst00_max_speed_mps:.3}, b01={burst01_max_speed_mps:.3})"
        );
    }

    #[test]
    fn w16_carryover_odyssey_03_mounted_oblique_and_living_day_mid_burst_settled() {
        let content = jianghu_core::ContentRegistry::default();

        // 1. `odyssey_03` (`f = 160`): Hero mounted on warhorse, out on open South Avenue
        //    with clean `~25°` oblique azimuth (`orbit >= 0.40`), never stuck behind saddle/wall!
        let mut sim_od = SimWorld::new(42, 256, 32, &content);
        let mut dir_od = ShowcaseDirector::new(ShowcaseKind::HorizonOdyssey);
        let mut od03_mounted = false;
        let mut od03_orbit = 0.0_f32;
        for f in 0..=165u32 {
            let step = dir_od.evaluate(f, &sim_od);
            let substeps = dir_od.exact_substeps_override.unwrap_or(2);
            for sub in 0..substeps {
                let sub_intent = if sub == 0 {
                    step.intent
                } else {
                    step.intent.held_only()
                };
                sim_od.step(sub_intent);
            }
            if f == 160 {
                assert_eq!(step.keyframe_name.as_deref(), Some("odyssey_03.png"));
                od03_mounted = sim_od.player.mounted_horse_idx.is_some();
                od03_orbit = step.target_orbit_rad;
            }
        }
        assert!(
            od03_mounted,
            "odyssey_03 (f=160) must frame Hero cleanly mounted on warhorse (not standing behind saddle)"
        );
        assert!(
            (0.35..=0.55).contains(&od03_orbit),
            "odyssey_03 (f=160) must use ~25 deg oblique camera azimuth, got {od03_orbit:.3} rad"
        );

        // 2. `Living Day` `qa/burst_00` (`f = 900..=902`): Hero must be calmly settled (`<= 0.05 m/s`)
        //    AND emit all 3 consecutive burst frames directly (`STATIC_BURST_PASS`, never `NO_BURST`)!
        let mut sim_ld = SimWorld::new(42, 256, 32, &content);
        let mut dir_ld = ShowcaseDirector::new(ShowcaseKind::LivingDayEcosystem);
        let mut mid_burst_max_spd = 0.0_f32;
        let mut ld_bursts: Vec<(u32, String)> = Vec::new();
        for f in 0..=904u32 {
            let step = dir_ld.evaluate(f, &sim_ld);
            if let Some(b) = dir_ld.pending_burst_relpath.take() {
                ld_bursts.push((f, b));
            }
            let substeps = dir_ld.exact_substeps_override.unwrap_or(2);
            for sub in 0..substeps {
                let sub_intent = if sub == 0 {
                    step.intent
                } else {
                    step.intent.held_only()
                };
                sim_ld.step(sub_intent);
            }
            if (900..=902).contains(&f) {
                let spd = (sim_ld.player.vel_x_mm as f32 * 0.001)
                    .hypot(sim_ld.player.vel_z_mm as f32 * 0.001);
                mid_burst_max_spd = mid_burst_max_spd.max(spd);
            }
        }
        assert!(
            mid_burst_max_spd <= 0.05,
            "Living Day qa/burst_00 (f=900..=902) must be calmly settled <= 0.05 m/s, got {mid_burst_max_spd:.3} m/s"
        );
        assert_eq!(
            ld_bursts,
            vec![
                (900, "qa/burst_00/frame_0900.png".to_string()),
                (901, "qa/burst_00/frame_0901.png".to_string()),
                (902, "qa/burst_00/frame_0902.png".to_string()),
            ],
            "Living Day must emit 3 consecutive settled burst frames at f=900..=902 for ADV-06"
        );
    }

    #[test]
    fn w17_living_01_settled_upright_and_loco_stress_frames_hands_posture_sprint_turn() {
        // 1. Verify `LivingDayEcosystem` `living_01.png` arrives via calm Walk into Stage 0 dwell
        //    with zero active SKU / activity / overhead gesture and settled speed `< 0.05 m/s`!
        let content = jianghu_core::ContentRegistry::default();
        let mut sim = SimWorld::new(42, 128, 16, &content);
        let mut director = ShowcaseDirector::new(ShowcaseKind::LivingDayEcosystem);
        let mut saw_living_01 = false;
        for frame in 0..140u32 {
            let step = director.evaluate(frame, &sim);
            let substeps = director.exact_substeps_override.unwrap_or(2);
            for s in 0..substeps {
                let sub = if s == 0 {
                    step.intent
                } else {
                    step.intent.held_only()
                };
                sim.step(sub);
            }
            sim.set_solar_clock(step.day_number, step.time_of_day);
            if step.keyframe_name.as_deref() == Some("living_01.png") {
                saw_living_01 = true;
                let spd =
                    (sim.player.vel_x_mm as f32 * 0.001).hypot(sim.player.vel_z_mm as f32 * 0.001);
                assert!(
                    spd < 0.05,
                    "living_01.png (frame {frame}) must be cleanly settled upright (spd={spd:.3})"
                );
                assert_eq!(
                    sim.player.active_activity,
                    jianghu_core::ActivityKind::None,
                    "living_01.png must have zero active overhead ActivityKind"
                );
                assert_eq!(
                    sim.sku_fx_ring.protagonist_emitted, 0,
                    "living_01.png opener must not fire a Protagonist SKU gesture"
                );
                break;
            }
        }
        assert!(
            saw_living_01,
            "LivingDayEcosystem must emit living_01.png within 140 frames"
        );

        // 2. Verify `LocomotionStress` `loco_02`/`loco_04`/`loco_06`/`loco_07` capture hands,
        //    walk posture, sprint elbow pump (`>= 5.0 m/s`), and turnaround cleanly at close-up!
        let mut sim_l = SimWorld::new(42, 128, 16, &content);
        let mut dir_l = ShowcaseDirector::new(ShowcaseKind::LocomotionStress);
        let mut seen: std::collections::BTreeMap<String, (f32, f32)> = Default::default();
        for frame in 0..520u32 {
            let step = dir_l.evaluate(frame, &sim_l);
            sim_l.step(step.intent);
            sim_l.set_solar_clock(step.day_number, step.time_of_day);
            if let Some(kf) = step.keyframe_name
                && matches!(
                    kf.as_str(),
                    "loco_02.png" | "loco_04.png" | "loco_06.png" | "loco_07.png"
                )
            {
                let pose = dir_l
                    .shot_anchor
                    .resolve(step.archviz_pose.unwrap(), &sim_l);
                let dist = bevy::prelude::Vec3::from_array(pose.eye_pos)
                    .distance(bevy::prelude::Vec3::from_array(pose.look_target));
                let spd = (sim_l.player.vel_x_mm as f32 * 0.001)
                    .hypot(sim_l.player.vel_z_mm as f32 * 0.001);
                seen.insert(kf, (dist, spd));
            }
        }
        for kf in ["loco_02.png", "loco_04.png", "loco_06.png", "loco_07.png"] {
            let &(dist, _spd) = seen.get(kf).unwrap_or_else(|| panic!("missing {kf}"));
            assert!(
                (2.1..=3.2).contains(&dist),
                "{kf} must frame close-up at 2.1..3.2 m for 1:1 posture/hands QA, got {dist:.2} m"
            );
        }
        assert!(
            seen["loco_06.png"].1 >= 5.0,
            "loco_06.png must capture full sprint (>= 5.0 m/s), got {:.2} m/s",
            seen["loco_06.png"].1
        );
    }
}
