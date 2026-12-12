//! Deterministic 60 Hz reducer unifying real-time indoor/outdoor action combat, destructible
//! props, flying fracture debris, persistent aftermath decals, witness/crime escalation, and
//! 100,000+ inhabitant tiered simulation.

use crate::{
    agents::{
        AI_ATTACK, AI_CHASE, AI_DEAD, AI_FLEE, AI_IDLE, AI_PATROL, AI_STUNNED, ANIM_ATTACK,
        ANIM_DASH, ANIM_DEAD, ANIM_GUARD, ANIM_IDLE, ANIM_RUN, ANIM_WALK, AgentStore,
    },
    deck::{DeliveryKind, OfferingDeck},
    kernels::{
        DT_60HZ_Q16, KernelBackend, active_backend, filter_within_radius_sq,
        integrate_positions_q16, sum_kinetic_energy,
    },
};
use jianghu_core::{
    ComputedStats, ContentRegistry, ElemAxis, ElemTriple, Faction, HeroBuild, ItemRarity, LootDrop,
    MaterialKind, MenpaiSkillId, RecipeId, RngService, RngStreamId, SAVE_FORMAT_VERSION,
    SaveSnapshot, StateHash, TreasureRelic, atan2_u16, cos_bps, fixed::angle_diff_u16, isqrt_u64,
    sin_bps,
};
use jianghu_world::{
    ActiveChunkWindow, BuildingId, PropKind, PropMaterial, SettlementScene, SongRegionAtlas,
    WorldRegionId,
};
use std::{collections::VecDeque, time::Instant};

pub const FIXED_HZ: u32 = 60;
pub const RAGE_MAX_BPS: u16 = 10_000;
const MAX_SKILL_FIELDS: usize = 16;
const PLAYER_RADIUS_MM: i32 = 400;
const AGENT_RADIUS_MM: i32 = 360;
const MAX_DEBRIS: usize = 560;
const MAX_DECALS: usize = 220;
const MAX_LOG: usize = 7;

#[derive(Clone, Copy, Debug, Default)]
pub struct PlayerIntent {
    /// Quantized planar left-stick input in `[-1000, 1000]`.
    pub move_x: i16,
    pub move_z: i16,
    /// Quantized planar right-stick / mouse-focus aim vector in `[-1000, 1000]`.
    pub aim_x: i16,
    pub aim_z: i16,
    /// Tap face button `X`/`Y`/`B` (`0`/`1`/`2`) to arm offering slot.
    pub select_slot: Option<u8>,
    /// Shoulder button flip `-1` (`LB`) or `+1` (`RB`).
    pub page_delta: i8,
    /// Simultaneous Soul Sacrifice combo (`RB`/`LB` + face button or direct hotkey).
    pub select_page_and_slot: Option<(u8, u8)>,
    /// `RT` / Left Mouse hold to charge telegraph, release to unleash armed offering.
    pub trigger_held: bool,
    /// `LT` / Right Mouse hold for Qi Guard & opening deflect window.
    pub guard_held: bool,
    /// `A` / Space tap for Qinggong dash with evade frames & ink ghost trail.
    pub dash_pressed: bool,
    /// `LB + RB` / `F` tap to unleash the page-specific `绝学` rage ultimate when `rage_bps == 10_000`.
    pub trigger_ultimate: bool,
    /// `U` tap to cycle equipped Song sect uniform visually & cosmetically.
    pub cycle_uniform: bool,
    /// `M` tap to switch respec-free `经脉` meridian stance.
    pub cycle_meridian: bool,
    /// `G` tap (optional slot index) to artisan-reforge a `2★–6★` item via `RngStreamId::Loot`.
    pub reforge_slot: Option<u8>,
    /// Lossless `灵玉` inlay swap `(equip_slot, socket_idx, spare_bag_idx)`.
    pub swap_inlay: Option<(u8, u8, u8)>,
    /// `H` tap for deterministic `三合一` (3-into-1) zero-break tiered gem upgrade.
    pub fuse_jades: bool,
    /// `V` tap to open the nearest unopened treasure chest.
    pub interact_pressed: bool,
    /// Clicking a gear row in `KeyC` `战利藏器` swaps that stashed item straight onto the hero.
    pub equip_stash_idx: Option<u8>,
    /// Tap `X` (or click `熔炼` in `KeyC`) to smelt a surplus stashed piece into copper & a `灵玉`.
    pub salvage_stash_idx: Option<u8>,
    /// Tap `R` (or click `重置秘境` in `KeyC`) to deterministically reset all raid strongholds,
    /// respawn raid bosses/guards at escalated `raid_tier`, and re-arm all treasure chests.
    pub reset_raids: bool,
    /// M14: Regional post-station / ferry travel destination (`0..4` -> `WorldRegionId`).
    pub travel_region: Option<u8>,
    /// M15: Cook a Song culinary/alchemy recipe (`0..4` -> `RecipeId`).
    pub cook_recipe: Option<u8>,
    /// M15: Lodge overnight at an inn bed (60文, advances day, restores vitals, grants `安枕养神`).
    pub rest_at_inn: bool,
    /// M15: Sell 1 unit of `MaterialKind` at current region's dynamic arbitrage price.
    pub sell_material: Option<u8>,
    /// M15: Ore-enhanced master forging on `slot_idx` (`4★–6★` guaranteed, consumes 1 ore + 260文).
    pub ore_forge_slot: Option<u8>,
    /// M20: `轻功` vertical leap / mid-air cloud-step (`Space` / `J`) for rooftop parkour,
    /// mountain cliff vaults, and breaking straight through high-rise building windows!
    pub jump_pressed: bool,
    /// M20–M21: Classic Menpai (`门派`) signature art (`Key4`–`Key9` -> `0..=5 = MenpaiSkillId`).
    pub cast_menpai_skill: Option<u8>,
    /// M23: Cycle active Menpai sect identity (`KeyP` -> 丐帮 / 大理天龙 / 武当派 / 逍遥派).
    pub cycle_menpai: bool,
}

#[derive(Clone, Debug)]
pub struct PlayerState {
    pub x_mm: i32,
    pub z_mm: i32,
    /// Vertical height above sea level (`0` on ground/1F, `~3500 mm` on 2F, `~7000 mm` on 3F, up to `16m+` on peaks/roofs).
    pub elevation_mm: i32,
    /// Vertical velocity (`mm/s`) for deterministic `轻功` leaps, cloud-steps, and rooftop landings.
    pub vel_y_mm: i32,
    /// Number of mid-air `轻功` jumps spent since leaving ground/rooftop (`0..=max_air_jumps`).
    pub air_jumps_used: u8,
    /// True while standing or striding across a walkable building rooftop (`飞檐屋脊`).
    pub on_rooftop: bool,
    /// Countdown flash ticks after smashing straight through a high-rise building window (`破窗入阁`).
    pub window_breach_flash: u8,
    /// M21 `丐帮 · 飞龙在天`: remaining ticks while twin 3D dragon sentries revolve around the hero.
    pub feilong_sentry_ticks: u16,
    /// M21 `大理天龙 · 六脉神剑`: remaining ticks in continuous move-and-fire wave shooter mode.
    pub liumai_stream_ticks: u16,
    /// Current walkable building storey (`0` = ground/1F, `1` = 2F, `2` = 3F).
    pub floor_level: u8,
    pub vel_x_mm: i32,
    pub vel_z_mm: i32,
    pub yaw_u16: u16,
    pub move_yaw_u16: u16,
    pub hp: i32,
    pub max_hp: i32,
    pub qi_x10: i32,
    pub max_qi_x10: i32,
    /// Deterministic `绝学` (MFF T3-equivalent) rage gauge in `0..=10_000`.
    pub rage_bps: u16,
    /// Escalating hit-streak `怒火` ramp stacks (`0..=8`).
    pub fury_ramp_stacks: u8,
    pub fury_ramp_timer: u16,
    /// Remaining `霸体` super-armor frames (Stage-2 overcharge release & ultimate cast).
    pub super_armor_ticks: u8,
    /// Remaining invulnerability frames during `绝学` ultimate launch.
    pub ultimate_iframe_ticks: u8,
    pub active_ultimate_page: u8,
    /// Remaining `action_ticks` threshold at or below which delay-cancel (`dc`) awards bonus rage.
    pub cancel_tick_gate: u8,
    pub dc_flash_ticks: u8,
    pub last_dc_count: u32,
    pub anim_state: u8,
    pub anim_phase: u16,
    pub action_ticks: u8,
    pub action_total: u8,
    /// M18 contextual gather / clue-inspect / lever-pull / craft crouch gesture countdown.
    pub interact_anim_ticks: u8,
    pub dash_ticks: u8,
    pub dash_cd: u8,
    pub dash_yaw_u16: u16,
    pub guard_ticks: u16,
    pub hit_flash: u8,
    pub combo_hits: u32,
    pub combo_timer: u16,
    pub kills: u32,
    pub last_delivery: DeliveryKind,
    pub active_building: Option<BuildingId>,
    pub room_name_zh: &'static str,
    pub is_indoors: bool,
}

impl PlayerState {
    /// True while releasing the next Offering cancels recovery cleanly (`dc`) for bonus rage.
    #[inline]
    pub const fn in_dc_window(&self) -> bool {
        self.action_ticks > 0
            && self.cancel_tick_gate > 0
            && self.action_ticks <= self.cancel_tick_gate
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillFieldKind {
    FlameCaldera,
    FrostStorm,
    ThunderArray,
    SwordRainUlt,
    MagmaDomainUlt,
    StormJudgementUlt,
    /// M20 `丐帮 · 天下无狗` fractured jade-gold ground dragon roaring vortex field.
    DragonGroundRoar,
    /// M21 `武当星宿 · 北斗神兽天象阵` Big Dipper astrology chart + falling starlight swords.
    StarChartDomain,
}

/// Independent lingering world-space martial formation spawned by Offerings and `绝学` ultimates.
/// Persists cleanly when the hero delay-cancels (`dc`) into follow-up techniques.
#[derive(Clone, Debug)]
pub struct SimSkillField {
    pub id: u32,
    pub kind: SkillFieldKind,
    pub x_mm: i32,
    pub z_mm: i32,
    pub radius_mm: i32,
    pub damage_per_pulse: i32,
    pub pulse_interval: u8,
    pub age_ticks: u16,
    pub duration_ticks: u16,
    pub yaw_u16: u16,
    pub color_rgb: [f32; 3],
}

pub const MAX_BOSS_TELEGRAPHS: usize = 8;

/// Ground danger-zone geometry for telegraphed raid boss signature skills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossTelegraphShape {
    Cone { half_arc_u16: u16 },
    Circle,
}

/// Deterministic filling warning zone broadcast by a named bandit/raid boss before release.
/// Stored out-of-band (max 8 active) so the 100k dense SoA layout incurs zero extra bytes.
#[derive(Clone, Debug)]
pub struct SimBossTelegraph {
    pub id: u32,
    pub caster_idx: u32,
    pub shape: BossTelegraphShape,
    pub x_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
    pub radius_mm: i32,
    pub age_ticks: u16,
    pub windup_ticks: u16,
    pub damage: i32,
    pub enraged: bool,
    pub is_palace: bool,
    pub is_fortress: bool,
    pub title_zh: &'static str,
}

/// Lightweight read-only HUD snapshot for the closest living named raid boss within range.
#[derive(Clone, Copy, Debug)]
pub struct ActiveBossInfo {
    pub idx: u32,
    pub title_zh: &'static str,
    pub role_zh: &'static str,
    pub hp: i32,
    pub max_hp: i32,
    pub posture: i32,
    pub enraged: bool,
    pub casting_zh: Option<&'static str>,
    pub cast_progress_bps: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectileKind {
    ThrowingKnife,
    SnareNet,
    /// M21 `六脉神剑 · 游龙剑气` fast piercing move-and-fire meridian energy wave.
    LiumaiWave,
}

#[derive(Clone, Debug)]
pub struct Projectile {
    pub id: u32,
    pub kind: ProjectileKind,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub vx_mm: i32,
    pub vz_mm: i32,
    pub yaw_u16: u16,
    pub damage: i32,
    pub ttl_ticks: u16,
    pub charge_stage: u8,
    pub empowered: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecalKind {
    WineSpill,
    ScorchMark,
    FrostCrust,
    InkSlash,
    SnareWeb,
    ThunderSeal,
    WoodDust,
}

#[derive(Clone, Debug)]
pub struct FloorDecal {
    pub id: u32,
    pub kind: DecalKind,
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub radius_mm: i32,
    pub yaw_u16: u16,
}

#[derive(Clone, Debug)]
pub struct DebrisChunk {
    pub active: bool,
    pub material: PropMaterial,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub vx_mm: i32,
    pub vy_mm: i32,
    pub vz_mm: i32,
    pub yaw_u16: u16,
    pub pitch_u16: u16,
    pub spin: i16,
    pub scale_mm: i16,
    pub age_ticks: u16,
    pub is_ember: bool,
}

impl Default for DebrisChunk {
    fn default() -> Self {
        Self {
            active: false,
            material: PropMaterial::LacquerWood,
            x_mm: 0,
            y_mm: 0,
            z_mm: 0,
            vx_mm: 0,
            vy_mm: 0,
            vz_mm: 0,
            yaw_u16: 0,
            pitch_u16: 0,
            spin: 0,
            scale_mm: 120,
            age_ticks: 0,
            is_ember: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimVfxKind {
    BladeArcWave,
    WhirlwindVortex,
    FireMeteorLotus,
    FrostSpikeFan,
    ThunderSkyBolt,
    MeridianPierceCone,
    SnareNetBurst,
    QiEmpowerDome,
    HitSpark,
    DeflectRing,
    DashAfterimage,
    ChargeStageGlint,
    PropShatterPuff,
    SwordRainUltimate,
    MagmaCalderaUltimate,
    StormJudgementUltimate,
    MeltReactionBurst,
    SuperconductChain,
    CancelFlash,
    ChestLootBurst,
    QinggongLeapRing,
    /// M20 `丐帮 · 天下无狗` — three colossal articulated emerald-gold dragons roaring through fractured earth!
    GaibangDragonAoE,
    /// M21 `丐帮 · 飞龙在天` — summoning twin orbiting 3D Chinese dragon illusion sentries.
    FeilongOrbitBurst,
    /// M21 `大理天龙 · 六脉神剑` — crisp finger-Qi muzzle glint on move-and-fire wave launch.
    LiumaiWaveCast,
    /// M21 `大理天龙 · 中冲剑` — high-caliber piercing Qi bazooka corridor beam (`16 m`).
    ZhongchongBazooka,
    /// M21 `大理天龙 · 少商剑` — low-profile ground-hugging tactical control & debuff pulse.
    ShaoshangControlPulse,
    /// M21 `武当星宿 · 北斗神兽天象阵` — Big Dipper astrology chart + 3D mythic guardian + sky swords.
    StarChartMythicArray,
}

#[derive(Clone, Debug)]
pub struct SimVfxEvent {
    pub kind: SimVfxKind,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
    pub radius_mm: i32,
    pub charge_stage: u8,
    pub empowered: bool,
    pub color_rgb: [f32; 3],
    pub hdr_rgb: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimAudioKind {
    PageFlip,
    ChargeStage(u8),
    Dash,
    BladeArc,
    Whirlwind,
    KnifeFan,
    FireMeteor,
    FrostFan,
    ThunderStrike,
    MeridianDash,
    SnareNet,
    QiEmpower,
    HitImpact,
    Deflect,
    DoorSmash,
    PropBreak(PropMaterial),
    UltimateRelease,
    ElementalReaction,
    DelayCancel,
    ForgeChime,
    KegExplosion,
    RitualBell,
    StairStep,
    HerbGather,
    CookSizzle,
    CoinClink,
    InnRestChime,
    GateSwitch,
    ClueInspect,
    QinggongLeap,
    WindowSmash,
    DragonRoar,
    FeilongOrbit,
    LiumaiShot,
    BazookaBeam,
    ShaoshangPulse,
    StarChartChime,
}

#[derive(Clone, Copy, Debug)]
pub struct SimAudioEvent {
    pub tick: u64,
    pub kind: SimAudioKind,
    /// Stereo pan in `[-1.0, 1.0]` relative to player.
    pub pan: f32,
    pub gain: f32,
}

#[derive(Clone, Debug)]
pub struct CombatLogEntry {
    pub tick: u64,
    pub text: String,
    pub accent_rgb: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamagePopupKind {
    Normal,
    Crit,
    Break,
    Deflect,
    Melt,
    Superconduct,
}

#[derive(Clone, Copy, Debug)]
pub struct SimDamagePopup {
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub amount: i32,
    pub kind: DamagePopupKind,
}

const MACRO_RUMORS: [(&str, [f32; 3]); 6] = [
    (
        "【告急】黑风宵小现身清河长街 (2, 5)，六扇门已遣捕快合围",
        [1.0, 0.72, 0.36],
    ),
    (
        "【市井】京东东路·青州漕船抵清河虹桥 (-4, 15)，新米价微落",
        [0.92, 0.84, 0.56],
    ),
    (
        "【江湖】栖霞园林 (19, 32) 晚荷初绽，数名太学文士聚亭听琴",
        [0.48, 0.94, 0.72],
    ),
    (
        "【边报】河东路·雁门关烽烟暂歇，北境商队南下京畿",
        [0.64, 0.84, 0.98],
    ),
    (
        "【江湖】回春堂名医孙济世开炉炼丹，百工坊巷 (28, -5) 药香四溢",
        [0.48, 0.94, 0.72],
    ),
    (
        "【市井】开封府汴京夜市初开，苏杭丝绸画舫沿运河夜航",
        [0.92, 0.84, 0.56],
    ),
];

#[derive(Clone, Copy, Debug)]
pub struct SimMetrics {
    pub backend: KernelBackend,
    pub last_step_us: u32,
    pub last_kernel_us: u32,
    pub total_agents: usize,
    pub tier0_agents: usize,
    pub tier1_agents: usize,
    pub tier2_agents: usize,
    pub props_intact: usize,
    pub props_destroyed: usize,
    pub debris_active: usize,
    pub decals_active: usize,
    pub macro_events_processed: u64,
    pub kinetic_energy_checksum: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct SimBoat {
    pub x_mm: i32,
    pub z_mm: i32,
    pub vx_mm_s: i32,
    pub yaw_u16: u16,
    pub is_barge: bool,
    pub phase_u16: u16,
}

/// Closed deterministic farm -> Hongqiao bridge -> cargo pier -> Artisan Lane supply corridor.
const SUPPLY_LOOP: &[(i32, i32)] = &[
    (-4_400, 44_200),
    (-4_400, 22_000),
    (-4_400, 15_700),
    (-4_400, 9_600),
    (6_400, 10_800),
    (27_800, 6_800),
    (16_200, 7_600),
    (-4_400, 8_200),
];

/// Scheduled deterministic chain-detonation blast from a smashed `PropKind::PowderKeg`.
#[derive(Clone, Copy, Debug)]
pub struct PendingKegBlast {
    pub x_mm: i32,
    pub z_mm: i32,
    pub delay_ticks: u8,
    pub chain_depth: u8,
}

/// Four canonical interior ritual braziers forming the `玄宫火阵` puzzle in `昭陵地宫 · 秘藏偏殿`.
pub const TOMB_RITUAL_BRAZIERS: [(i32, i32); 4] = [
    (-83_800, -63_600),
    (-83_800, -55_400),
    (-93_200, -63_600),
    (-93_200, -55_400),
];

pub struct SimWorld {
    pub tick: u64,
    pub rng: RngService,
    pub atlas: SongRegionAtlas,
    pub scene: SettlementScene,
    pub chunk_window: ActiveChunkWindow,
    pub agents: AgentStore,
    pub cruising_boats: Vec<SimBoat>,
    pub supply_porters: Vec<(usize, u8)>,
    pub deck: OfferingDeck,
    pub hero_build: HeroBuild,
    pub computed_stats: ComputedStats,
    pub player: PlayerState,
    pub skill_fields: Vec<SimSkillField>,
    pub boss_telegraphs: Vec<SimBossTelegraph>,
    pub chest_opened: Vec<bool>,
    pub pending_keg_blasts: Vec<PendingKegBlast>,
    pub keg_explosions_total: u32,
    pub tomb_braziers_lit: u8,
    pub projectiles: Vec<Projectile>,
    pub debris: Vec<DebrisChunk>,
    debris_cursor: usize,
    pub decals: VecDeque<FloorDecal>,
    next_id: u32,
    pub vfx_queue: Vec<SimVfxEvent>,
    pub audio_queue: Vec<SimAudioEvent>,
    pub damage_popups: Vec<SimDamagePopup>,
    pub current_rumor_zh: &'static str,
    pub log: VecDeque<CombatLogEntry>,
    pub crime_heat_bps: i32,
    pub hitstop_ticks: u8,
    pub screen_shake_bps: i32,
    pub last_step_us: u32,
    pub last_kernel_us: u32,
    pub last_energy_checksum: u64,
    pub skill_casts_total: u32,
    pub reactions_triggered_total: u32,
    pub ultimates_cast_total: u32,
    pub boss_telegraphs_fired: u32,
    pub boss_telegraphs_deflected: u32,
    pub raid_tier: u16,
    pub raid_clears: u32,
    /// M14 deterministic Northern Song calendar day (`1..`) & solar clock (`0..10_000` across day->night).
    pub day_count: u16,
    pub solar_hour_bps: u16,
    pub active_region: WorldRegionId,
    /// M15 harvest state for each world `ResourceNodeDef` + daily deterministic market price flux.
    pub node_harvested: Vec<bool>,
    pub daily_market_flux_bps: u16,
    /// M16 interactive maze lever bitmask (`0b11` unlocks Heifeng Labyrinth iron portcullis gates).
    pub maze_levers_pulled: u8,
    /// M20 total high-rise upper-storey windows shattered via mid-air `轻功破窗`.
    pub windows_breached_total: u32,
    pub menpai_cd_ticks: u16,
    query_scratch: Vec<u32>,
    prev_trigger_held: bool,
    prev_charge_stage: u8,
    pub skills_loaded_count: usize,
    pub tiles_loaded_count: usize,
    pub items_loaded_count: usize,
}

impl SimWorld {
    pub fn new(
        seed: u64,
        population: usize,
        visible_crowd_target: usize,
        content: &ContentRegistry,
    ) -> Self {
        let mut rng = RngService::new(seed);
        let atlas = SongRegionAtlas::generate(seed, population as u32, content);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let agents =
            AgentStore::generate(population, visible_crowd_target, &atlas, &scene, &mut rng);
        let deck = OfferingDeck::from_content(content);

        let start_x = -4_300;
        let start_z = 6_450;
        let active_building = scene.building_containing(start_x, start_z).map(|b| b.id);
        let (room_name_zh, is_indoors) = scene.room_label_at(start_x, start_z);

        let mut supply_porters = Vec::new();
        for i in 0..agents.tier0_count {
            if agents.faction[i] == Faction::Merchant as u8 && supply_porters.len() < 6 {
                let wp = (supply_porters.len() * 8 / 6) as u8 % SUPPLY_LOOP.len() as u8;
                supply_porters.push((i, wp));
            }
        }
        let cruising_boats = vec![
            // Eastbound cargo grain barges (*caochuan* 漕船) on unobstructed north shipping lane
            SimBoat {
                x_mm: -10_400,
                z_mm: 14_850,
                vx_mm_s: 2_300,
                yaw_u16: 0,
                is_barge: true,
                phase_u16: 0,
            },
            SimBoat {
                x_mm: -68_200,
                z_mm: 14_850,
                vx_mm_s: 2_380,
                yaw_u16: 0,
                is_barge: true,
                phase_u16: 21_000,
            },
            SimBoat {
                x_mm: 46_000,
                z_mm: 14_850,
                vx_mm_s: 2_150,
                yaw_u16: 0,
                is_barge: true,
                phase_u16: 43_000,
            },
            // Westbound passenger sampan ferries (*wupeng chuan* 乌篷船) on south shipping lane
            SimBoat {
                x_mm: 44_200,
                z_mm: 16_900,
                vx_mm_s: -2_420,
                yaw_u16: 32_768,
                is_barge: false,
                phase_u16: 12_400,
            },
            SimBoat {
                x_mm: -40_000,
                z_mm: 16_900,
                vx_mm_s: -2_280,
                yaw_u16: 32_768,
                is_barge: false,
                phase_u16: 52_800,
            },
        ];

        let chunk_window = ActiveChunkWindow::new(&atlas, agents.origin_chunk);
        let hero_build = HeroBuild::starter();
        let computed_stats = hero_build.compute_stats();
        let chest_count = scene.chests.len();
        let node_count = scene.resource_nodes.len();
        let mut world = Self {
            tick: 0,
            rng,
            atlas,
            scene,
            chunk_window,
            agents,
            cruising_boats,
            supply_porters,
            deck,
            hero_build,
            computed_stats,
            player: PlayerState {
                x_mm: start_x,
                z_mm: start_z,
                elevation_mm: 0,
                vel_y_mm: 0,
                air_jumps_used: 0,
                on_rooftop: false,
                window_breach_flash: 0,
                feilong_sentry_ticks: 0,
                liumai_stream_ticks: 0,
                floor_level: 0,
                vel_x_mm: 0,
                vel_z_mm: 0,
                yaw_u16: 0, // facing east toward outdoor market & bandits
                move_yaw_u16: 0,
                hp: computed_stats.max_hp,
                max_hp: computed_stats.max_hp,
                qi_x10: computed_stats.max_qi_x10,
                max_qi_x10: computed_stats.max_qi_x10,
                rage_bps: 800,
                fury_ramp_stacks: 0,
                fury_ramp_timer: 0,
                super_armor_ticks: 0,
                ultimate_iframe_ticks: 0,
                active_ultimate_page: 0,
                cancel_tick_gate: 0,
                dc_flash_ticks: 0,
                last_dc_count: 0,
                anim_state: ANIM_IDLE,
                anim_phase: 0,
                action_ticks: 0,
                action_total: 0,
                interact_anim_ticks: 0,
                dash_ticks: 0,
                dash_cd: 0,
                dash_yaw_u16: 0,
                guard_ticks: 0,
                hit_flash: 0,
                combo_hits: 0,
                combo_timer: 0,
                kills: 0,
                last_delivery: DeliveryKind::BladeArc,
                active_building,
                room_name_zh,
                is_indoors,
            },
            skill_fields: Vec::with_capacity(MAX_SKILL_FIELDS),
            boss_telegraphs: Vec::with_capacity(MAX_BOSS_TELEGRAPHS),
            chest_opened: vec![false; chest_count],
            pending_keg_blasts: Vec::with_capacity(16),
            keg_explosions_total: 0,
            tomb_braziers_lit: 0,
            projectiles: Vec::with_capacity(64),
            debris: vec![DebrisChunk::default(); MAX_DEBRIS],
            debris_cursor: 0,
            decals: VecDeque::with_capacity(MAX_DECALS + 4),
            next_id: 1,
            vfx_queue: Vec::with_capacity(96),
            audio_queue: Vec::with_capacity(64),
            damage_popups: Vec::with_capacity(48),
            current_rumor_zh: MACRO_RUMORS[0].0,
            log: VecDeque::with_capacity(MAX_LOG + 2),
            crime_heat_bps: 400,
            hitstop_ticks: 0,
            screen_shake_bps: 0,
            last_step_us: 0,
            last_kernel_us: 0,
            last_energy_checksum: 0,
            skill_casts_total: 0,
            reactions_triggered_total: 0,
            ultimates_cast_total: 0,
            boss_telegraphs_fired: 0,
            boss_telegraphs_deflected: 0,
            raid_tier: 1,
            raid_clears: 0,
            day_count: 1,
            solar_hour_bps: 1_500,
            active_region: WorldRegionId::QingheTown,
            node_harvested: vec![false; node_count],
            daily_market_flux_bps: 420,
            maze_levers_pulled: 0,
            windows_breached_total: 0,
            menpai_cd_ticks: 0,
            query_scratch: Vec::with_capacity(256),
            prev_trigger_held: false,
            prev_charge_stage: 0,
            skills_loaded_count: content.skills.len(),
            tiles_loaded_count: content.tiles.len(),
            items_loaded_count: content.items.len(),
        };
        world.push_log(MACRO_RUMORS[1].0, MACRO_RUMORS[1].1);
        world.push_log(MACRO_RUMORS[0].0, MACRO_RUMORS[0].1);
        world
    }

    pub fn is_porter(&self, agent_idx: usize) -> bool {
        self.supply_porters.iter().any(|&(idx, _)| idx == agent_idx)
    }

    /// Returns the nearest living named boss within `max_dist_mm` of the player (matching indoor
    /// parity) for the minimalist top-center raid boss bar.
    pub fn nearest_awake_boss(&self, max_dist_mm: i32) -> Option<ActiveBossInfo> {
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let max_d2 = i64::from(max_dist_mm) * i64::from(max_dist_mm);
        let mut best: Option<(i64, usize, &'static str)> = None;
        for (&idx_u32, detail) in &self.agents.cold {
            if !detail.is_boss {
                continue;
            }
            let i = idx_u32 as usize;
            if i >= self.agents.tier0_count || self.agents.ai_state[i] == AI_DEAD {
                continue;
            }
            let bx = self.agents.rel_x_mm[i];
            let bz = self.agents.rel_z_mm[i];
            let b_bldg = self.scene.building_containing(bx, bz).map(|b| b.id);
            if b_bldg != self.player.active_building {
                continue;
            }
            let dx = i64::from(bx - px);
            let dz = i64::from(bz - pz);
            let d2 = dx * dx + dz * dz;
            if d2 <= max_d2 && best.is_none_or(|(bd, _, _)| d2 < bd) {
                best = Some((d2, i, detail.title_zh));
            }
        }
        let (_, i, title_zh) = best?;
        let hx = self.agents.home_x_mm[i];
        let hz = self.agents.home_z_mm[i];
        let role_zh = if hx < -100_000 && hz < -125_000 {
            "听风悬城 · 绝壁铁帅"
        } else if hx > 80_000 && hz < -42_000 {
            "伏牛山寨 · 军械校尉"
        } else if hx > 46_000 && hz < -42_000 {
            "伏牛山寨 · 镇寨堡主"
        } else if hx < -80_000 && hz < -42_000 {
            "昭陵地宫 · 秘殿护陵"
        } else if hx < -44_000 && hz < -42_000 {
            "昭陵秘窟 · 玄宫守将"
        } else if hx < -43_000 && (-42_000..=-18_000).contains(&hz) {
            "黑风暗窟 · 迷宫校尉"
        } else if hx < -22_000 && hz < -22_000 {
            "黑风外哨 · 巡山哨长"
        } else {
            "黑风寨 · 分舵匪首"
        };
        let is_street_subboss = !(hx > 46_000 && hz < -42_000)
            && !(hx < -44_000 && hz < -42_000)
            && !(hx < -22_000 && hz < -22_000)
            && !(hx < -100_000 && hz < -125_000)
            && self.player.active_building.is_none();
        let hp = i32::from(self.agents.hp[i]).max(0);
        let max_hp = i32::from(self.agents.max_hp[i]).max(1);
        if is_street_subboss && hp >= max_hp && self.tick < 60 {
            return None;
        }
        let enraged = hp * 2 <= max_hp;
        let tg = self
            .boss_telegraphs
            .iter()
            .find(|t| t.caster_idx == i as u32);
        let (casting_zh, cast_progress_bps) = match tg {
            Some(t) => {
                let pct = ((u32::from(t.age_ticks) * 10_000) / u32::from(t.windup_ticks.max(1)))
                    .min(10_000) as u16;
                (Some(t.title_zh), pct)
            }
            None => (None, 0),
        };
        Some(ActiveBossInfo {
            idx: i as u32,
            title_zh,
            role_zh,
            hp,
            max_hp,
            posture: i32::from(self.agents.posture[i]).clamp(0, 100),
            enraged,
            casting_zh,
            cast_progress_bps,
        })
    }

    /// Retro wuxia two-line overhead `(epithet_zh, name_zh)` with zero extra dense SoA memory.
    pub fn npc_display_title(&self, idx: usize) -> Option<(&'static str, &'static str)> {
        let fac = Faction::from_u8(*self.agents.faction.get(idx)?);
        if fac.is_wildling() {
            return None;
        }
        let is_boss = self
            .agents
            .cold
            .get(&(idx as u32))
            .is_some_and(|c| c.is_boss);
        let h = self.agents.seed_id[idx] as usize;
        match fac {
            Faction::BlackwindBandit if is_boss => {
                if let Some(detail) = self.agents.cold.get(&(idx as u32)) {
                    let role = if self.agents.rel_x_mm[idx] < -100_000
                        && self.agents.rel_z_mm[idx] < -125_000
                    {
                        "★ 听风悬城铁帅 ★"
                    } else if self.agents.rel_x_mm[idx] > 80_000 {
                        "★ 黑风军械校尉 ★"
                    } else if self.agents.rel_x_mm[idx] > 46_000 {
                        "★ 伏牛山寨堡主 ★"
                    } else if self.agents.rel_x_mm[idx] < -80_000 {
                        "★ 昭陵秘殿石傀 ★"
                    } else if self.agents.rel_x_mm[idx] < -43_000
                        && (-42_000..=-18_000).contains(&self.agents.rel_z_mm[idx])
                    {
                        "★ 暗窟鬼影校尉 ★"
                    } else if self.agents.rel_x_mm[idx] < -44_000 {
                        "★ 昭陵玄宫首领 ★"
                    } else {
                        "★ 黑风寨匪首 ★"
                    };
                    Some((role, detail.title_zh))
                } else {
                    Some(("★ 黑风寨匪首 ★", "铁面阎罗"))
                }
            }
            Faction::BlackwindBandit => {
                if h.is_multiple_of(3) {
                    const NAMES: [&str; 6] =
                        ["赵疤脸", "周黑虎", "孙独眼", "钱裂石", "郑三刀", "冯铁钩"];
                    Some(("黑风喽啰头目", NAMES[idx % NAMES.len()]))
                } else {
                    None
                }
            }
            Faction::SixDoorsConstable => {
                const NAMES: [&str; 6] =
                    ["沈青崖", "裴无咎", "韩铁衣", "陆惊弦", "萧寒声", "秦镇岳"];
                let role = if h.is_multiple_of(3) {
                    "六扇门银牌捕头"
                } else {
                    "六扇门快捕"
                };
                Some((role, NAMES[idx % NAMES.len()]))
            }
            Faction::Monk => {
                const NAMES: [&str; 4] = ["玄明禅师", "澄心行僧", "慧远法师", "了尘居僧"];
                Some(("幽篁古刹僧众", NAMES[idx % NAMES.len()]))
            }
            Faction::Merchant => {
                const PAIRS: [(&str, &str); 6] = [
                    ("酒楼掌柜", "陆三娘"),
                    ("回春坐堂医", "孙济世"),
                    ("南货行东家", "周伯安"),
                    ("茶肆评书客", "柳敬亭"),
                    ("绸缎庄管事", "宋文德"),
                    ("铁匠铺老师傅", "欧冶诚"),
                ];
                Some(PAIRS[idx % PAIRS.len()])
            }
            Faction::Scholar => {
                if h.is_multiple_of(2) {
                    const PAIRS: [(&str, &str); 6] = [
                        ("栖霞居士", "苏怀远"),
                        ("太学琴士", "顾清商"),
                        ("墨林画师", "张择之"),
                        ("白鹿书生", "谢云卿"),
                        ("竹溪词客", "辛弃疾友"),
                        ("松风道人", "陈抟弟子"),
                    ];
                    Some(PAIRS[idx % PAIRS.len()])
                } else {
                    None
                }
            }
            _ if self.is_porter(idx) => {
                const NAMES: [&str; 6] =
                    ["王大牛", "李石柱", "陈水生", "吴顺风", "刘阿福", "何满仓"];
                Some(("清河漕运脚夫", NAMES[idx % NAMES.len()]))
            }
            _ => None,
        }
    }

    fn emit_damage_popup(
        &mut self,
        x_mm: i32,
        y_mm: i32,
        z_mm: i32,
        amount: i32,
        kind: DamagePopupKind,
    ) {
        if self.damage_popups.len() >= 48 {
            self.damage_popups.drain(..16);
        }
        self.damage_popups.push(SimDamagePopup {
            x_mm,
            y_mm,
            z_mm,
            amount,
            kind,
        });
    }

    pub fn push_log(&mut self, text: impl Into<String>, accent_rgb: [f32; 3]) {
        if self.log.len() >= MAX_LOG {
            self.log.pop_front();
        }
        self.log.push_back(CombatLogEntry {
            tick: self.tick,
            text: text.into(),
            accent_rgb,
        });
    }

    pub fn wanted_stars(&self) -> u8 {
        match self.crime_heat_bps {
            0..=1_499 => 0,
            1_500..=3_499 => 1,
            3_500..=5_999 => 2,
            6_000..=8_499 => 3,
            _ => 4,
        }
    }

    /// Deterministic fixed-tick step (`1 / 60 s`).
    pub fn step(&mut self, intent: PlayerIntent) {
        let t0 = Instant::now();
        self.tick += 1;
        self.screen_shake_bps = (self.screen_shake_bps * 84) / 100;

        if self.hitstop_ticks > 0 {
            self.hitstop_ticks -= 1;
            self.step_debris();
            self.last_step_us = t0.elapsed().as_micros() as u32;
            return;
        }

        self.chunk_window.update_for_local_pos(
            &self.atlas,
            self.agents.origin_chunk,
            self.player.x_mm,
            self.player.z_mm,
        );
        // Advance deterministic cruising canal vessels smoothly beneath Hongqiao & outer bridges.
        for boat in &mut self.cruising_boats {
            boat.x_mm += ((i64::from(boat.vx_mm_s) * i64::from(DT_60HZ_Q16)) >> 16) as i32;
            if boat.x_mm > 94_000 {
                boat.x_mm = -94_000;
            } else if boat.x_mm < -94_000 {
                boat.x_mm = 94_000;
            }
            boat.phase_u16 = boat.phase_u16.wrapping_add(310);
        }

        // Cool timers & regenerate Qi briskly for fluid action pacing.
        self.deck.tick_cooldowns();
        self.player.qi_x10 = (self.player.qi_x10 + 18).min(self.player.max_qi_x10);
        self.player.hp =
            (self.player.hp + i32::from(self.tick.is_multiple_of(45))).min(self.player.max_hp);
        self.player.dash_cd = self.player.dash_cd.saturating_sub(1);
        self.player.hit_flash = self.player.hit_flash.saturating_sub(1);
        self.player.super_armor_ticks = self.player.super_armor_ticks.saturating_sub(1);
        self.player.ultimate_iframe_ticks = self.player.ultimate_iframe_ticks.saturating_sub(1);
        self.player.dc_flash_ticks = self.player.dc_flash_ticks.saturating_sub(1);
        self.player.interact_anim_ticks = self.player.interact_anim_ticks.saturating_sub(1);
        self.player.window_breach_flash = self.player.window_breach_flash.saturating_sub(1);
        self.menpai_cd_ticks = self.menpai_cd_ticks.saturating_sub(1);
        if self.player.fury_ramp_timer > 0 {
            self.player.fury_ramp_timer -= 1;
            if self.player.fury_ramp_timer == 0 {
                self.player.fury_ramp_stacks = 0;
            }
        }
        if self.player.combo_timer > 0 {
            self.player.combo_timer -= 1;
            if self.player.combo_timer == 0 {
                self.player.combo_hits = 0;
            }
        }
        for p in &mut self.scene.props {
            p.hit_flash = p.hit_flash.saturating_sub(1);
        }

        // --- Deterministic cultivation / gear / uniform toggles (zero P2W) ---
        if intent.cycle_uniform {
            self.hero_build.uniform = self.hero_build.uniform.next();
            self.recompute_hero_stats();
            self.emit_audio(SimAudioKind::PageFlip, 0.0, 0.50);
            self.push_log(
                format!("易装 → 【{}】", self.hero_build.uniform.name_zh()),
                [0.92, 0.84, 0.62],
            );
        }
        if intent.cycle_meridian {
            self.hero_build.stance = self.hero_build.stance.next();
            self.recompute_hero_stats();
            self.emit_audio(SimAudioKind::PageFlip, 0.0, 0.48);
            self.push_log(
                format!("调脉 → {}", self.hero_build.stance.name_zh()),
                [0.54, 0.90, 0.84],
            );
        }
        if let Some(slot_idx) = intent.reforge_slot {
            let loot = self.rng.stream(RngStreamId::Loot);
            let forged = self.hero_build.reforge_slot(slot_idx as usize, loot);
            let msg = format!(
                "锻造 → {} ({}★ · {}制)",
                forged.name_zh, forged.stars, forged.maker_zh
            );
            self.recompute_hero_stats();
            self.emit_audio(SimAudioKind::ForgeChime, 0.0, 0.72);
            self.push_log(msg, [0.98, 0.82, 0.42]);
        }
        if let Some((slot_idx, sock_idx, bag_idx)) = intent.swap_inlay {
            self.hero_build
                .swap_inlay(slot_idx as usize, sock_idx as usize, bag_idx as usize);
            self.recompute_hero_stats();
            self.emit_audio(SimAudioKind::PageFlip, 0.0, 0.42);
        }
        if intent.fuse_jades
            && let Some(upgraded) = self.hero_build.fuse_first_jade_triple()
        {
            self.emit_audio(SimAudioKind::ForgeChime, 0.0, 0.76);
            self.push_log(
                format!("三合升玉 → {}", upgraded.label_short()),
                [0.98, 0.82, 0.38],
            );
        }
        if let Some(stash_idx) = intent.equip_stash_idx
            && let Some(equipped) = self.hero_build.equip_from_stash(stash_idx as usize)
        {
            let msg = format!("换装 → {} {}★", equipped.name_zh, equipped.stars);
            let col = equipped.rarity.color_rgb();
            self.recompute_hero_stats();
            self.emit_audio(SimAudioKind::PageFlip, 0.0, 0.56);
            self.push_log(msg, col);
        }
        if let Some(stash_idx) = intent.salvage_stash_idx {
            let loot_rng = self.rng.stream(RngStreamId::Loot);
            if let Some((name_zh, coins, gem)) = self
                .hero_build
                .salvage_stash_item(stash_idx as usize, loot_rng)
            {
                self.emit_audio(SimAudioKind::ForgeChime, 0.0, 0.78);
                self.push_log(
                    format!("【熔炼藏器】{name_zh} → {coins}文 · {}", gem.label_short()),
                    [0.98, 0.80, 0.36],
                );
            }
        }
        if intent.interact_pressed
            && !self.try_open_nearby_chest(self.player.x_mm, self.player.z_mm, 3_600)
            && !self.try_pull_nearby_maze_lever(self.player.x_mm, self.player.z_mm, 3_200)
            && !self.try_inspect_nearby_clue(self.player.x_mm, self.player.z_mm, 3_400)
            && !self.try_gather_nearby_node(self.player.x_mm, self.player.z_mm, 3_400)
            && !self.try_rest_at_nearby_inn_bed()
        {
            self.try_travel_nearby_waypost();
        }
        if let Some(rec_u8) = intent.cook_recipe {
            self.cook_recipe(RecipeId::from_u8(rec_u8));
        }
        if intent.rest_at_inn {
            self.rest_at_inn();
        }
        if let Some(mat_u8) = intent.sell_material {
            self.sell_material_at_market(MaterialKind::from_u8(mat_u8));
        }
        if let Some(slot_u8) = intent.ore_forge_slot {
            self.ore_master_forge_slot(usize::from(slot_u8));
        }
        // Tick down culinary & lodging buff timers deterministically
        let mut buff_changed = false;
        if self.hero_build.pantry.meal_buff_ticks > 0 {
            self.hero_build.pantry.meal_buff_ticks -= 1;
            if self.hero_build.pantry.meal_buff_ticks == 0 {
                buff_changed = true;
            }
        }
        if self.hero_build.pantry.rest_buff_ticks > 0 {
            self.hero_build.pantry.rest_buff_ticks -= 1;
            if self.hero_build.pantry.rest_buff_ticks == 0 {
                buff_changed = true;
            }
        }
        if buff_changed {
            self.recompute_hero_stats();
        }
        if intent.reset_raids {
            self.reset_raid_zones();
        }
        if let Some(reg_u8) = intent.travel_region {
            self.travel_to_region(WorldRegionId::from_u8(reg_u8));
        }
        if intent.cycle_menpai {
            self.hero_build.menpai = self.hero_build.menpai.next();
            self.emit_audio(SimAudioKind::PageFlip, 0.0, 0.54);
            let mp = self.hero_build.menpai;
            self.push_log(
                format!("门派切换 → 【{}】· {}", mp.name_zh(), mp.title_zh()),
                mp.accent_rgb(),
            );
        }
        if let Some(mp_idx) = intent.cast_menpai_skill {
            self.try_cast_menpai_skill(mp_idx);
        }
        // --- M21 Active Orbiting Dragon Sentry (`飞龙在天`) & Move-and-Fire Wave Stream (`六脉神剑`) ---
        if self.player.feilong_sentry_ticks > 0 {
            self.player.feilong_sentry_ticks -= 1;
            if self.player.feilong_sentry_ticks.is_multiple_of(14) {
                let px = self.player.x_mm;
                let pz = self.player.z_mm;
                let orbit_yaw = ((self.tick * 910) & 0xFFFF) as u16;
                let (hits, _) = self.apply_arc_damage(
                    px,
                    pz,
                    orbit_yaw,
                    4_100,
                    32_767,
                    38,
                    2_600,
                    8,
                    0,
                    60,
                    true,
                    ElemAxis::Fire,
                );
                if hits > 0 {
                    self.grant_rage_bps(180);
                }
            }
        }
        if self.player.liumai_stream_ticks > 0 {
            self.player.liumai_stream_ticks -= 1;
            if self.player.liumai_stream_ticks.is_multiple_of(6) {
                self.spawn_liumai_wave_projectile();
            }
        }
        // Advance deterministic solar clock smoothly every 4 ticks (`10_000 bps` = 1 full solar cycle)
        if self.tick.is_multiple_of(4) {
            self.solar_hour_bps = self.solar_hour_bps.saturating_add(1);
            if self.solar_hour_bps >= 10_000 {
                self.solar_hour_bps = 0;
                self.day_count = self.day_count.saturating_add(1);
            }
        }

        // --- Soul Sacrifice Offering Deck switching (always responsive, even mid-walk or tail recovery) ---
        if let Some((page, slot)) = intent.select_page_and_slot {
            let prev_page = self.deck.active_page;
            self.deck.select_page_and_slot(page, slot);
            if self.deck.active_page != prev_page {
                self.emit_audio(SimAudioKind::PageFlip, 0.0, 0.55);
                self.push_log(
                    format!(
                        "翻页 → {} · 执招【{}】",
                        crate::deck::PAGE_TITLES[self.deck.active_page].0,
                        self.deck.active_skill().display_name
                    ),
                    self.deck.active_skill().color_rgb,
                );
            }
        } else {
            if intent.page_delta != 0 {
                self.deck.flip_page(intent.page_delta);
                self.emit_audio(SimAudioKind::PageFlip, 0.0, 0.55);
                self.push_log(
                    format!(
                        "翻页 → {} · 【{}】",
                        crate::deck::PAGE_TITLES[self.deck.active_page].0,
                        self.deck.active_skill().display_name
                    ),
                    self.deck.active_skill().color_rgb,
                );
            }
            if let Some(slot) = intent.select_slot {
                self.deck.select_slot(slot);
            }
        }

        // --- Aim focus (right stick / cursor ray) ---
        if intent.aim_x.abs() > 80 || intent.aim_z.abs() > 80 {
            self.player.yaw_u16 = atan2_u16(i32::from(intent.aim_z), i32::from(intent.aim_x));
        } else if intent.move_x.abs() > 120 || intent.move_z.abs() > 120 {
            self.player.yaw_u16 = atan2_u16(i32::from(intent.move_z), i32::from(intent.move_x));
        }

        // --- Qinggong Dash (`A` / Space) with cancel & ink-cyan afterimages ---
        if intent.dash_pressed && self.player.dash_cd == 0 && self.player.dash_ticks == 0 {
            let dash_yaw = if intent.move_x.abs() > 100 || intent.move_z.abs() > 100 {
                atan2_u16(i32::from(intent.move_z), i32::from(intent.move_x))
            } else {
                self.player.yaw_u16
            };
            self.player.dash_yaw_u16 = dash_yaw;
            self.player.dash_ticks = 11;
            self.player.dash_cd = 22;
            self.player.action_ticks = 0;
            self.deck.charging = false;
            self.deck.charge_ticks = 0;
            self.emit_audio(SimAudioKind::Dash, 0.0, 0.58);
            self.emit_vfx(
                SimVfxKind::DashAfterimage,
                self.player.x_mm,
                0,
                self.player.z_mm,
                self.player.yaw_u16,
                650,
                0,
                false,
                [0.24, 0.88, 0.84],
                [1.4, 4.8, 4.6],
            );
        }

        // --- Qi Guard (`LT` / RMB) ---
        let guarding =
            intent.guard_held && self.player.dash_ticks == 0 && self.player.action_ticks == 0;
        if guarding {
            self.player.guard_ticks = self.player.guard_ticks.saturating_add(1);
            self.deck.charging = false;
            self.deck.charge_ticks = 0;
        } else {
            self.player.guard_ticks = 0;
        }

        // --- Page-specific `绝学` Rage Ultimate (`LB+RB` / `F`) ---
        if intent.trigger_ultimate && self.player.rage_bps >= RAGE_MAX_BPS {
            self.deck.charging = false;
            self.deck.charge_ticks = 0;
            self.prev_charge_stage = 0;
            self.try_release_ultimate();
        }

        // --- Trigger (`RT` / LMB) hold-to-charge, release-to-unleash ---
        if !guarding && self.player.dash_ticks == 0 {
            if intent.trigger_held {
                if !self.deck.charging {
                    self.deck.charging = true;
                    self.deck.charge_ticks = 0;
                    self.prev_charge_stage = 0;
                } else {
                    self.deck.charge_ticks =
                        (self.deck.charge_ticks + 1).min(OfferingDeck::CHARGE_MAX_TICKS);
                    let stage = self.deck.charge_stage();
                    if stage > self.prev_charge_stage {
                        self.prev_charge_stage = stage;
                        self.emit_audio(SimAudioKind::ChargeStage(stage), 0.0, 0.62);
                        let sk = self.deck.active_skill().clone();
                        self.emit_vfx(
                            SimVfxKind::ChargeStageGlint,
                            self.player.x_mm,
                            1_050,
                            self.player.z_mm,
                            self.player.yaw_u16,
                            if stage == 2 { 1_650 } else { 1_100 },
                            stage,
                            self.deck.empowered,
                            sk.color_rgb,
                            sk.hdr_rgb,
                        );
                    }
                }
            } else if self.prev_trigger_held && self.deck.charging {
                let stage = self.deck.charge_stage();
                self.deck.charging = false;
                self.deck.charge_ticks = 0;
                self.prev_charge_stage = 0;
                self.try_release_active_offering(stage);
            }
        }
        self.prev_trigger_held = intent.trigger_held;

        // --- M20 Trait-Driven `轻功` Vertical Leap & Mid-Air Cloud-Step (`Space` / `J`) ---
        let qg = self.computed_stats.qinggong;
        let cur_terrain_y = self
            .scene
            .terrain_height_at(self.player.x_mm, self.player.z_mm, self.player.elevation_mm)
            .0;
        let cur_roof_y = self
            .scene
            .rooftop_surface_at(self.player.x_mm, self.player.z_mm, self.player.elevation_mm)
            .map(|(_, y, _)| y)
            .unwrap_or(0);
        let cur_floor_y = if !self.player.on_rooftop
            && let Some(bid) = self.player.active_building
        {
            let (_, st_y, on_st) = self.scene.sample_stair_and_elevation(
                Some(bid),
                self.player.x_mm,
                self.player.z_mm,
                self.player.floor_level,
            );
            if on_st || self.player.floor_level > 0 {
                st_y
            } else {
                self.scene.building_base_y_mm(bid).max(cur_terrain_y)
            }
        } else {
            cur_terrain_y.max(cur_roof_y)
        };
        let is_currently_airborne = self.player.vel_y_mm > 0
            || (self.player.active_building.is_none()
                && self.player.elevation_mm > cur_floor_y + 220);
        if intent.jump_pressed && self.player.action_ticks == 0 {
            let leap_yaw = if intent.move_x.abs() > 100 || intent.move_z.abs() > 100 {
                atan2_u16(i32::from(intent.move_z), i32::from(intent.move_x))
            } else {
                self.player.yaw_u16
            };
            let vrgb = qg.trait_kind.vfx_rgb();
            if !is_currently_airborne {
                self.player.vel_y_mm = qg.jump_impulse_mm_s;
                self.player.air_jumps_used = 0;
                self.player.on_rooftop = false;
                self.player.vel_x_mm += (cos_bps(leap_yaw) * 3_200) / 10_000;
                self.player.vel_z_mm += (sin_bps(leap_yaw) * 3_200) / 10_000;
                self.emit_audio(SimAudioKind::QinggongLeap, 0.0, 0.72);
                self.emit_vfx(
                    SimVfxKind::QinggongLeapRing,
                    self.player.x_mm,
                    self.player.elevation_mm + 120,
                    self.player.z_mm,
                    leap_yaw,
                    1_450,
                    0,
                    false,
                    vrgb,
                    [vrgb[0] * 3.8, vrgb[1] * 3.8, vrgb[2] * 3.8],
                );
            } else if self.player.air_jumps_used < qg.max_air_jumps
                && self.player.qi_x10 >= qg.qi_cost_x10
            {
                self.player.qi_x10 -= qg.qi_cost_x10;
                self.player.air_jumps_used = self.player.air_jumps_used.saturating_add(1);
                self.player.vel_y_mm = qg.air_jump_impulse_mm_s;
                self.player.on_rooftop = false;
                self.player.vel_x_mm = (cos_bps(leap_yaw) * qg.air_surge_mm_s) / 10_000;
                self.player.vel_z_mm = (sin_bps(leap_yaw) * qg.air_surge_mm_s) / 10_000;
                self.emit_audio(SimAudioKind::QinggongLeap, 0.0, 0.86);
                self.emit_vfx(
                    SimVfxKind::QinggongLeapRing,
                    self.player.x_mm,
                    self.player.elevation_mm + 140,
                    self.player.z_mm,
                    leap_yaw,
                    1_850,
                    self.player.air_jumps_used,
                    true,
                    vrgb,
                    [vrgb[0] * 4.8, vrgb[1] * 4.8, vrgb[2] * 4.8],
                );
                if self.player.air_jumps_used >= 2 {
                    self.push_log(
                        format!(
                            "【轻功 · {}】云龙{}折，凌空腾跃！",
                            qg.trait_kind.name_zh(),
                            self.player.air_jumps_used
                        ),
                        vrgb,
                    );
                }
            }
        }

        // --- Planar Player Movement ---
        let airborne_now = self.player.vel_y_mm != 0
            || (self.player.active_building.is_none()
                && self.player.elevation_mm > cur_floor_y + 220);
        if self.player.dash_ticks > 0 {
            self.player.dash_ticks -= 1;
            let spd = 15_800;
            self.player.vel_x_mm = (cos_bps(self.player.dash_yaw_u16) * spd) / 10_000;
            self.player.vel_z_mm = (sin_bps(self.player.dash_yaw_u16) * spd) / 10_000;
            self.player.anim_state = ANIM_DASH;
            if self.player.dash_ticks.is_multiple_of(3) {
                self.emit_vfx(
                    SimVfxKind::DashAfterimage,
                    self.player.x_mm,
                    self.player.elevation_mm,
                    self.player.z_mm,
                    self.player.yaw_u16,
                    620,
                    if self.deck.empowered { 2 } else { 1 },
                    self.deck.empowered,
                    [0.24, 0.86, 0.88],
                    [1.5, 4.6, 5.2],
                );
            }
        } else {
            let mx = i32::from(intent.move_x);
            let mz = i32::from(intent.move_z);
            let mag = isqrt_u64((mx * mx + mz * mz) as u64) as i32;
            let raw_speed = if self.player.action_ticks > 0 {
                2_200
            } else if guarding {
                2_400
            } else if self.deck.charging {
                4_300
            } else if self.player.on_rooftop {
                (6_800 * qg.rooftop_speed_bps) / 10_000
            } else if airborne_now {
                (7_400 * qg.rooftop_speed_bps) / 11_000
            } else {
                6_800
            };
            if mag > 80 {
                let clamped = mag.min(1_000);
                let spd = (raw_speed * clamped) / 1_000;
                if airborne_now {
                    // Preserve smooth aerial leap momentum while steering toward desired roof/window
                    let tx = (mx * spd) / mag;
                    let tz = (mz * spd) / mag;
                    self.player.vel_x_mm = (self.player.vel_x_mm * 72 + tx * 28) / 100;
                    self.player.vel_z_mm = (self.player.vel_z_mm * 72 + tz * 28) / 100;
                } else {
                    self.player.vel_x_mm = (mx * spd) / mag;
                    self.player.vel_z_mm = (mz * spd) / mag;
                }
                self.player.move_yaw_u16 = atan2_u16(mz, mx);
                if self.player.action_ticks == 0 && !guarding {
                    self.player.anim_state = if spd > 5_000 { ANIM_RUN } else { ANIM_WALK };
                    self.player.anim_phase = self.player.anim_phase.wrapping_add((spd / 3) as u16);
                }
            } else if airborne_now {
                self.player.vel_x_mm = (self.player.vel_x_mm * 94) / 100;
                self.player.vel_z_mm = (self.player.vel_z_mm * 94) / 100;
            } else {
                self.player.vel_x_mm = (self.player.vel_x_mm * 55) / 100;
                self.player.vel_z_mm = (self.player.vel_z_mm * 55) / 100;
                if self.player.action_ticks == 0 && !guarding {
                    self.player.anim_state = ANIM_IDLE;
                    self.player.anim_phase = self.player.anim_phase.wrapping_add(480);
                }
            }
        }

        if self.player.action_ticks > 0 {
            self.player.action_ticks -= 1;
            self.player.anim_state = ANIM_ATTACK;
        } else if guarding {
            self.player.anim_state = ANIM_GUARD;
        }

        self.player.x_mm += (self.player.vel_x_mm * DT_60HZ_Q16) >> 16;
        self.player.z_mm += (self.player.vel_z_mm * DT_60HZ_Q16) >> 16;
        let prev_elev_mm = self.player.elevation_mm;
        if airborne_now || self.player.vel_y_mm != 0 {
            self.player.elevation_mm += (self.player.vel_y_mm * DT_60HZ_Q16) >> 16;
            self.player.vel_y_mm =
                (self.player.vel_y_mm - ((qg.gravity_mm_s2 * DT_60HZ_Q16) >> 16)).max(-16_500);
        }

        // --- M20 Mid-Air High-Rise Window Breach (`飞身破窗` straight into 2F/3F cutaway rooms!) ---
        let breached_window = if qg.can_breach_window
            && (airborne_now || self.player.on_rooftop || self.player.dash_ticks > 0)
        {
            self.try_breach_nearby_window()
        } else {
            false
        };

        let prev_b = self.player.active_building;
        let prev_floor = self.player.floor_level;
        if !breached_window {
            let crashing_door = self.player.dash_ticks > 0 || self.player.action_ticks > 0;
            let is_elevated_flight = self.player.on_rooftop
                || self.player.vel_y_mm != 0
                || airborne_now
                || (self.player.active_building.is_none() && self.player.elevation_mm >= 1_200);
            if is_elevated_flight {
                self.scene.resolve_airborne_collision(
                    &mut self.player.x_mm,
                    &mut self.player.z_mm,
                    PLAYER_RADIUS_MM,
                    self.player.elevation_mm,
                );
            } else {
                if let Some(door_idx) = self.scene.resolve_circle_collision_at_floor(
                    &mut self.player.x_mm,
                    &mut self.player.z_mm,
                    PLAYER_RADIUS_MM,
                    crashing_door,
                    self.player.floor_level,
                    self.player.active_building,
                ) && crashing_door
                {
                    let yaw = self.player.yaw_u16;
                    self.damage_prop(door_idx, 120, yaw, false);
                    let dx_pos = self.scene.props[door_idx].x_mm;
                    let dz_pos = self.scene.props[door_idx].z_mm;
                    for other in 0..self.scene.props.len() {
                        if other != door_idx
                            && !self.scene.props[other].is_destroyed
                            && self.scene.props[other].kind == PropKind::DoorLeaf
                            && (self.scene.props[other].x_mm - dx_pos).abs() < 2_800
                            && (self.scene.props[other].z_mm - dz_pos).abs() < 900
                        {
                            self.damage_prop(other, 120, yaw, false);
                        }
                    }
                    self.screen_shake_bps = self.screen_shake_bps.max(4_600);
                    self.emit_audio(SimAudioKind::DoorSmash, 0.0, 0.92);
                    self.push_log("飞身撞碎木门，直闯室内！", [0.96, 0.78, 0.42]);
                }
                if self.player.floor_level == 0 {
                    let mask = self.unlocked_gate_mask();
                    self.scene.resolve_maze_gate_collision_mask(
                        &mut self.player.x_mm,
                        &mut self.player.z_mm,
                        PLAYER_RADIUS_MM,
                        mask,
                    );
                    self.scene.resolve_cliff_wall_collision(
                        &mut self.player.x_mm,
                        &mut self.player.z_mm,
                        PLAYER_RADIUS_MM,
                        self.player.elevation_mm,
                    );
                }
            }

            // --- Vertical Surface & Rooftop Landing Resolution ---
            let (terr_y, terr_lbl) = self.scene.terrain_height_at(
                self.player.x_mm,
                self.player.z_mm,
                prev_elev_mm.max(self.player.elevation_mm),
            );
            let roof_hit = self.scene.rooftop_surface_at(
                self.player.x_mm,
                self.player.z_mm,
                prev_elev_mm.max(self.player.elevation_mm),
            );
            let inside_low_bldg = !self.player.on_rooftop
                && self.player.vel_y_mm == 0
                && !airborne_now
                && self
                    .scene
                    .building_containing(self.player.x_mm, self.player.z_mm)
                    .is_some();

            let mut on_stair = false;
            if inside_low_bldg {
                self.player.active_building = self
                    .scene
                    .building_containing(self.player.x_mm, self.player.z_mm)
                    .map(|b| b.id);
                let (new_floor, stair_elev_mm, st_flag) = self.scene.sample_stair_and_elevation(
                    self.player.active_building,
                    self.player.x_mm,
                    self.player.z_mm,
                    if prev_b == self.player.active_building {
                        prev_floor
                    } else {
                        0
                    },
                );
                on_stair = st_flag;
                self.player.floor_level = new_floor;
                self.player.elevation_mm = if new_floor > 0 || st_flag {
                    stair_elev_mm
                } else if let Some(bid) = self.player.active_building {
                    self.scene.building_base_y_mm(bid).max(terr_y)
                } else {
                    terr_y
                };
                self.player.on_rooftop = false;
            } else {
                // Airborne, rooftop running, or mountain-climbing outdoor traversal
                let (support_y, landed_roof) = match roof_hit {
                    Some((_, ry, _)) if ry >= terr_y => (ry, true),
                    _ => (terr_y, false),
                };
                if self.player.vel_y_mm <= 0 && self.player.elevation_mm <= support_y + 160 {
                    if self.player.elevation_mm < support_y || self.player.vel_y_mm < 0 {
                        self.player.elevation_mm = support_y;
                        self.player.vel_y_mm = 0;
                        self.player.air_jumps_used = 0;
                    } else if self.player.vel_y_mm == 0 {
                        // Smoothly walk down sloped roofs, mountain stairs & bridges
                        self.player.elevation_mm = support_y;
                    }
                    self.player.on_rooftop = landed_roof;
                    if landed_roof {
                        self.player.active_building = None;
                        self.player.floor_level = 0;
                    } else {
                        let b_opt = self
                            .scene
                            .building_containing(self.player.x_mm, self.player.z_mm)
                            .map(|b| b.id);
                        self.player.active_building = b_opt;
                        if b_opt.is_none() {
                            self.player.floor_level = 0;
                        }
                    }
                } else {
                    // Actively soaring mid-air above rooftops/streets!
                    self.player.on_rooftop = false;
                    if self.player.elevation_mm > terr_y + 1_600 {
                        self.player.active_building = None;
                    }
                }
            }

            let (room_zh, indoors) = if self.player.on_rooftop {
                ("飞檐屋脊", false)
            } else if self.player.vel_y_mm != 0 && self.player.active_building.is_none() {
                ("凌空轻功", false)
            } else if let Some(tl) = terr_lbl
                && self.player.active_building.is_none()
            {
                (tl, false)
            } else {
                self.scene.room_label_at_floor(
                    self.player.x_mm,
                    self.player.z_mm,
                    self.player.floor_level,
                )
            };
            self.player.room_name_zh = room_zh;
            self.player.is_indoors = indoors;

            if prev_b == self.player.active_building && self.player.floor_level != prev_floor {
                self.emit_audio(SimAudioKind::StairStep, 0.0, 0.72);
                let dir_zh = if self.player.floor_level > prev_floor {
                    "登阶而上"
                } else {
                    "缓步下楼"
                };
                self.push_log(format!("{dir_zh} → {room_zh}"), [0.92, 0.86, 0.62]);
            } else if on_stair
                && (self.player.vel_x_mm.abs() + self.player.vel_z_mm.abs()) > 350
                && self.tick.is_multiple_of(14)
            {
                self.emit_audio(SimAudioKind::StairStep, 0.0, 0.42);
            }
            if prev_b != self.player.active_building {
                if let Some(bid) = self.player.active_building {
                    let bname = self
                        .scene
                        .buildings
                        .iter()
                        .find(|b| b.id == bid)
                        .map(|b| b.name_zh)
                        .unwrap_or("室内");
                    self.push_log(
                        format!("无缝切入室内 → {bname} · {room_zh}"),
                        [0.95, 0.84, 0.56],
                    );
                } else if !self.player.on_rooftop {
                    self.push_log(format!("跃出室外 → {room_zh}"), [0.68, 0.88, 0.96]);
                }
            }
        }
        let new_region = self.scene.region_at(self.player.x_mm, self.player.z_mm);
        if new_region != self.active_region {
            self.active_region = new_region;
            self.push_log(
                format!(
                    "踏入新境 → {}（{}）",
                    new_region.name_zh(),
                    new_region.circuit_zh()
                ),
                [0.62, 0.90, 0.84],
            );
        }

        // --- Lingering world-space martial formations (`dc`-persistent fields & ultimates) ---
        self.step_skill_fields();
        self.step_keg_blasts();

        // --- Projectiles ---
        self.step_projectiles();

        // --- Tier 0 / Tier 1 / Tier 2 100k Agent Simulation ---
        let tk = Instant::now();
        self.step_tier0_agents();
        self.agents.step_tier1_staggered(self.tick);
        self.agents.step_tier2_events(self.tick);
        self.last_energy_checksum = sum_kinetic_energy(
            &self.agents.vel_x_mm[..self.agents.tier0_count],
            &self.agents.vel_z_mm[..self.agents.tier0_count],
        );
        self.last_kernel_us = tk.elapsed().as_micros() as u32;

        // --- Fracture Debris Physics ---
        self.step_debris();

        // Deterministic living-world macro rumor broadcast (23-circuit Song telegraph feed)
        if self.tick.is_multiple_of(260) {
            let slot = ((self.tick / 260) as usize) % MACRO_RUMORS.len();
            let (line, rgb) = MACRO_RUMORS[slot];
            self.current_rumor_zh = line;
            self.push_log(line, rgb);
        }

        self.last_step_us = t0.elapsed().as_micros() as u32;
    }

    /// Returns the live Tier-0 guardian boss index sealing an imperial stronghold chest, if any.
    pub fn chest_guardian_boss(&self, chest_idx: usize) -> Option<usize> {
        let ch = self.scene.chests.get(chest_idx)?;
        if !ch.is_imperial {
            return None;
        }
        let is_fortress = (46_000..=80_000).contains(&ch.x_mm) && ch.z_mm < -42_000;
        let is_palace = (-80_000..=-44_000).contains(&ch.x_mm) && ch.z_mm < -42_000;
        let is_citadel = ch.x_mm < -100_000 && ch.z_mm < -125_000;
        if !is_fortress && !is_palace && !is_citadel {
            return None;
        }
        for (&idx_u32, detail) in &self.agents.cold {
            if !detail.is_boss {
                continue;
            }
            let i = idx_u32 as usize;
            if i >= self.agents.tier0_count || self.agents.ai_state[i] == AI_DEAD {
                continue;
            }
            let hx = self.agents.home_x_mm[i];
            let hz = self.agents.home_z_mm[i];
            if (is_fortress && (46_000..=80_000).contains(&hx) && hz < -42_000)
                || (is_palace && (-80_000..=-44_000).contains(&hx) && hz < -42_000)
                || (is_citadel && hx < -100_000 && hz < -125_000)
            {
                return Some(i);
            }
        }
        None
    }

    /// True while an imperial stronghold chest is locked by a living guardian raid boss's seal ward.
    pub fn is_chest_vault_sealed(&self, chest_idx: usize) -> bool {
        self.chest_guardian_boss(chest_idx).is_some()
    }

    /// Returns `(is_sealed, label_zh)` for the closest unopened treasure chest within `4.2 m`
    /// matching current indoor/outdoor building parity (used by the minimalist HUD context prompt).
    pub fn nearby_chest_prompt(&self) -> Option<(bool, &'static str)> {
        if self.player.floor_level > 0 {
            return None;
        }
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let r2 = 4_200i64 * 4_200i64;
        let mut best: Option<(i64, usize, &'static str)> = None;
        for (idx, ch) in self.scene.chests.iter().enumerate() {
            if self.chest_opened.get(idx).copied().unwrap_or(true) {
                continue;
            }
            let ch_b = self
                .scene
                .building_containing(ch.x_mm, ch.z_mm)
                .map(|b| b.id);
            if ch_b != self.player.active_building {
                continue;
            }
            let dx = i64::from(ch.x_mm - px);
            let dz = i64::from(ch.z_mm - pz);
            let d2 = dx * dx + dz * dz;
            if d2 <= r2 && best.is_none_or(|(bd, _, _)| d2 < bd) {
                best = Some((d2, idx, ch.label_zh));
            }
        }
        best.map(|(_, idx, lbl)| (self.is_chest_vault_sealed(idx), lbl))
    }

    /// True once both Heifeng Labyrinth mechanical levers have been pulled (`2/2`).
    #[inline]
    pub const fn maze_gates_unlocked(&self) -> bool {
        (self.maze_levers_pulled & 0b11) == 0b11
    }

    /// True once Windcliff Citadel's one-way gatehouse winch (`瓮城绞盘掣`) has been pulled.
    #[inline]
    pub const fn citadel_gate_unlocked(&self) -> bool {
        (self.maze_levers_pulled & 0b100) != 0
    }

    /// Per-gate bitmask (`bit i == 1` means `MazeGateDef id=i` is unlocked/raised).
    #[inline]
    pub const fn unlocked_gate_mask(&self) -> u8 {
        let mut mask = 0u8;
        if self.maze_gates_unlocked() {
            mask |= 0b011;
        }
        if self.citadel_gate_unlocked() {
            mask |= 0b100;
        }
        mask
    }

    /// Name of a multi-clue Song investigation case (`0` or `1`).
    #[inline]
    pub const fn case_name_zh(case_id: u8) -> &'static str {
        match case_id {
            0 => "清河漕运奇案",
            _ => "昭陵秘钥考据",
        }
    }

    /// Number of discovered clues (`0..=3`) belonging to `case_id`.
    pub fn case_clues_count(&self, case_id: u8) -> u32 {
        self.scene
            .clue_nodes
            .iter()
            .filter(|c| {
                c.case_id == case_id && (self.hero_build.pantry.clues_found & (1u8 << c.id)) != 0
            })
            .count() as u32
    }

    /// Unified M15/M16 contextual interaction prompt `(is_warning, caption)` for HUD `HudInteractWrap`.
    pub fn nearby_interact_prompt(&self) -> Option<(bool, String)> {
        if let Some((sealed, label)) = self.nearby_chest_prompt() {
            let txt = if sealed {
                format!("封印未破 · 须斩首领方可启【{label}】")
            } else {
                format!("［V］开启 · {label}")
            };
            return Some((sealed, txt));
        }
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        if self.player.floor_level == 0 {
            let lr2 = 3_400i64 * 3_400i64;
            for lv in &self.scene.maze_levers {
                if (self.maze_levers_pulled & (1u8 << lv.id)) != 0 {
                    continue;
                }
                let b_ok = if lv.building_id == 250 {
                    self.player.active_building.is_none()
                        && (self.player.elevation_mm - lv.y_mm).abs() <= 2_400
                } else {
                    self.player.active_building == Some(lv.building_id)
                };
                if !b_ok {
                    continue;
                }
                let dx = i64::from(lv.x_mm - px);
                let dz = i64::from(lv.z_mm - pz);
                if dx * dx + dz * dz <= lr2 {
                    return Some((false, format!("［V］扳动机关 · {}", lv.label_zh)));
                }
            }
            let mask = self.unlocked_gate_mask();
            let gr2 = 3_200i64 * 3_200i64;
            for g in &self.scene.maze_gates {
                if (mask & (1u8 << (g.id & 7))) != 0 {
                    continue;
                }
                let b_ok = if g.building_id == 250 {
                    self.player.active_building.is_none() && self.player.elevation_mm < 2_200
                } else {
                    self.player.active_building == Some(g.building_id)
                };
                if !b_ok {
                    continue;
                }
                let gx = (g.min_x + g.max_x) / 2;
                let gz = (g.min_z + g.max_z) / 2;
                let dx = i64::from(gx - px);
                let dz = i64::from(gz - pz);
                if dx * dx + dz * dz <= gr2 {
                    if g.id == 2 {
                        return Some((
                            true,
                            "玄铁城门紧锁 · 绕西崖登城扳动「瓮城绞盘掣」开启捷径".to_owned(),
                        ));
                    }
                    let n = (self.maze_levers_pulled & 0b11).count_ones();
                    return Some((true, format!("玄铁闸门紧锁 · 须扳动南北双掣（{n}/2）")));
                }
            }
        }
        // Site investigation clues match the player's current storey (`floor_level`)
        {
            let cr2 = 3_600i64 * 3_600i64;
            for c in &self.scene.clue_nodes {
                if (self.hero_build.pantry.clues_found & (1u8 << c.id)) != 0 {
                    continue;
                }
                if c.floor_level != self.player.floor_level {
                    continue;
                }
                let dx = i64::from(c.x_mm - px);
                let dz = i64::from(c.z_mm - pz);
                if dx * dx + dz * dz <= cr2 {
                    return Some((false, format!("［V］勘察证物 · {}", c.title_zh)));
                }
            }
        }
        if self.player.floor_level == 0 {
            let r2 = 3_600i64 * 3_600i64;
            let mut best_node: Option<(i64, MaterialKind)> = None;
            for (idx, nd) in self.scene.resource_nodes.iter().enumerate() {
                if self.node_harvested.get(idx).copied().unwrap_or(true) {
                    continue;
                }
                let dx = i64::from(nd.x_mm - px);
                let dz = i64::from(nd.z_mm - pz);
                let d2 = dx * dx + dz * dz;
                if d2 <= r2 && best_node.is_none_or(|(bd, _)| d2 < bd) {
                    best_node = Some((d2, MaterialKind::from_u8(nd.material_u8)));
                }
            }
            if let Some((_, mat)) = best_node {
                return Some((
                    false,
                    format!("［V］采集 · {}（{}）", mat.label_zh(), mat.category_zh()),
                ));
            }
        }
        if self.has_nearby_inn_bed() {
            return Some((false, "［V］客栈投宿 · 安枕养神（60文）".to_owned()));
        }
        if self.player.floor_level == 0 {
            let r2 = 3_400i64 * 3_400i64;
            for wp in &self.scene.wayposts {
                let dx = i64::from(wp.x_mm - px);
                let dz = i64::from(wp.z_mm - pz);
                if dx * dx + dz * dz <= r2 {
                    let next = wp.region.next();
                    return Some((
                        false,
                        format!("［V/N］{} · 启程前往【{}】", wp.name_zh, next.name_zh()),
                    ));
                }
            }
        }
        None
    }

    fn has_nearby_inn_bed(&self) -> bool {
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let r2 = 3_400i64 * 3_400i64;
        self.scene.props.iter().any(|p| {
            !p.is_destroyed
                && p.kind == PropKind::InnBed
                && p.floor_level == self.player.floor_level
                && {
                    let dx = i64::from(p.x_mm - px);
                    let dz = i64::from(p.z_mm - pz);
                    dx * dx + dz * dz <= r2
                }
        })
    }

    fn try_pull_nearby_maze_lever(&mut self, ox: i32, oz: i32, radius_mm: i32) -> bool {
        if self.player.floor_level > 0 {
            return false;
        }
        let r2 = i64::from(radius_mm) * i64::from(radius_mm);
        let picked = self.scene.maze_levers.iter().copied().find(|lv| {
            let b_ok = if lv.building_id == 250 {
                self.player.active_building.is_none()
                    && (self.player.elevation_mm - lv.y_mm).abs() <= 2_400
            } else {
                self.player.active_building == Some(lv.building_id)
            };
            (self.maze_levers_pulled & (1u8 << lv.id)) == 0 && b_ok && {
                let dx = i64::from(lv.x_mm - ox);
                let dz = i64::from(lv.z_mm - oz);
                dx * dx + dz * dz <= r2
            }
        });
        let Some(lv) = picked else {
            return false;
        };
        self.maze_levers_pulled |= 1u8 << lv.id;
        self.player.interact_anim_ticks = 22;
        self.emit_audio(SimAudioKind::GateSwitch, 0.0, 0.92);
        self.emit_vfx(
            SimVfxKind::CancelFlash,
            lv.x_mm,
            lv.y_mm + 950,
            lv.z_mm,
            self.player.yaw_u16,
            1_800,
            2,
            true,
            [0.28, 0.94, 0.78],
            [1.2, 4.8, 3.8],
        );
        if lv.id == 2 {
            self.screen_shake_bps = self.screen_shake_bps.max(5_800);
            self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.92);
            self.push_log(
                format!(
                    "【雄关捷径已启】拉动「{}」· 听风悬城玄铁正门轰然升起，直通听风关驿！",
                    lv.label_zh
                ),
                [0.98, 0.84, 0.36],
            );
            return true;
        }
        let pulled = (self.maze_levers_pulled & 0b11).count_ones();
        self.screen_shake_bps = self
            .screen_shake_bps
            .max(if pulled >= 2 { 5_200 } else { 2_800 });
        if pulled >= 2 {
            self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.85);
            self.push_log(
                format!(
                    "【机关破阵】{} 已启（2/2），绝壁金库玄铁闸门轰然升起！",
                    lv.label_zh
                ),
                [0.34, 0.96, 0.78],
            );
        } else {
            self.push_log(
                format!(
                    "【机关掣动】{} 已扳动（{pulled}/2），尚余一处暗掣",
                    lv.label_zh
                ),
                [0.96, 0.82, 0.42],
            );
        }
        true
    }

    fn try_inspect_nearby_clue(&mut self, ox: i32, oz: i32, radius_mm: i32) -> bool {
        let r2 = i64::from(radius_mm) * i64::from(radius_mm);
        let picked = self.scene.clue_nodes.iter().copied().find(|c| {
            (self.hero_build.pantry.clues_found & (1u8 << c.id)) == 0
                && c.floor_level == self.player.floor_level
                && {
                    let dx = i64::from(c.x_mm - ox);
                    let dz = i64::from(c.z_mm - oz);
                    dx * dx + dz * dz <= r2
                }
        });
        let Some(clue) = picked else {
            return false;
        };
        self.hero_build.pantry.clues_found |= 1u8 << clue.id;
        self.player.interact_anim_ticks = 22;
        let found_in_case = self.case_clues_count(clue.case_id);
        let case_zh = Self::case_name_zh(clue.case_id);
        self.emit_audio(SimAudioKind::ClueInspect, 0.0, 0.88);
        self.emit_vfx(
            SimVfxKind::ChargeStageGlint,
            clue.x_mm,
            clue.y_mm + 650,
            clue.z_mm,
            self.player.yaw_u16,
            1_650,
            2,
            false,
            [0.98, 0.84, 0.38],
            [4.5, 3.6, 1.1],
        );
        self.push_log(
            format!(
                "【勘察证物】{}（{case_zh} {found_in_case}/3）· {}",
                clue.title_zh, clue.summary_zh
            ),
            [0.96, 0.86, 0.46],
        );
        let case_bit = 1u8 << clue.case_id;
        if found_in_case >= 3 && (self.hero_build.pantry.cases_solved & case_bit) == 0 {
            let (solved_zh, bounty, relic_zh) =
                self.hero_build.grant_investigation_reward(clue.case_id);
            self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.95);
            self.emit_vfx(
                SimVfxKind::ChestLootBurst,
                self.player.x_mm,
                self.player.elevation_mm + 950,
                self.player.z_mm,
                self.player.yaw_u16,
                2_400,
                2,
                true,
                [1.0, 0.84, 0.30],
                [5.4, 4.1, 1.0],
            );
            self.push_log(
                format!("【悬案告破】{solved_zh} 真相大白！赏 {bounty}文 · 传世【{relic_zh}】"),
                [1.0, 0.86, 0.34],
            );
        }
        true
    }

    fn try_gather_nearby_node(&mut self, ox: i32, oz: i32, radius_mm: i32) -> bool {
        if self.player.floor_level > 0 {
            return false;
        }
        let r2 = i64::from(radius_mm) * i64::from(radius_mm);
        let mut picked: Option<(i64, usize)> = None;
        for (idx, nd) in self.scene.resource_nodes.iter().enumerate() {
            if self.node_harvested.get(idx).copied().unwrap_or(true) {
                continue;
            }
            let dx = i64::from(nd.x_mm - ox);
            let dz = i64::from(nd.z_mm - oz);
            let d2 = dx * dx + dz * dz;
            if d2 <= r2 && picked.is_none_or(|(bd, _)| d2 < bd) {
                picked = Some((d2, idx));
            }
        }
        let Some((_, idx)) = picked else {
            return false;
        };
        let nd = self.scene.resource_nodes[idx];
        let mat = MaterialKind::from_u8(nd.material_u8);
        self.node_harvested[idx] = true;
        self.player.interact_anim_ticks = 22;
        let qty = if self.rng.stream(RngStreamId::Loot).chance_bps(3_500) {
            2
        } else {
            1
        };
        self.hero_build.pantry.add(mat, qty);
        self.emit_audio(SimAudioKind::HerbGather, 0.0, 0.80);
        let c = mat.color_rgb();
        self.emit_vfx(
            SimVfxKind::ChargeStageGlint,
            nd.x_mm,
            nd.y_mm + 460,
            nd.z_mm,
            self.player.yaw_u16,
            1_350,
            1,
            false,
            c,
            [c[0] * 3.8, c[1] * 3.8, c[2] * 3.8],
        );
        self.push_log(
            format!(
                "【采集{}】{} ×{qty}（行囊共 {}）",
                mat.category_zh(),
                mat.label_zh(),
                self.hero_build.pantry.counts[mat as usize]
            ),
            c,
        );
        true
    }

    fn try_rest_at_nearby_inn_bed(&mut self) -> bool {
        if !self.has_nearby_inn_bed() {
            return false;
        }
        self.rest_at_inn();
        true
    }

    fn try_travel_nearby_waypost(&mut self) -> bool {
        if self.player.floor_level > 0 {
            return false;
        }
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let r2 = 3_400i64 * 3_400i64;
        if let Some(wp) = self.scene.wayposts.iter().find(|wp| {
            let dx = i64::from(wp.x_mm - px);
            let dz = i64::from(wp.z_mm - pz);
            dx * dx + dz * dz <= r2
        }) {
            let dest = wp.region.next();
            self.travel_to_region(dest);
            return true;
        }
        false
    }

    /// M15 Cooking & Herbal Alchemy Hearth: consumes deterministic ingredients, heals vitals & grants buff.
    pub fn cook_recipe(&mut self, recipe: RecipeId) -> bool {
        if !self.hero_build.pantry.consume_for_recipe(recipe) {
            return false;
        }
        self.recompute_hero_stats();
        self.player.interact_anim_ticks = 20;
        self.player.hp = (self.player.hp + 260).min(self.player.max_hp);
        self.player.qi_x10 = (self.player.qi_x10 + 700).min(self.player.max_qi_x10);
        self.emit_audio(SimAudioKind::CookSizzle, 0.0, 0.85);
        self.emit_vfx(
            SimVfxKind::QiEmpowerDome,
            self.player.x_mm,
            self.player.elevation_mm + 450,
            self.player.z_mm,
            self.player.yaw_u16,
            1_850,
            1,
            false,
            [0.98, 0.78, 0.34],
            [4.2, 2.8, 0.7],
        );
        self.push_log(
            format!(
                "【炊烟烹饪】{} 成菜！获【{}】",
                recipe.name_zh(),
                recipe.buff_label_zh()
            ),
            [0.98, 0.82, 0.42],
        );
        true
    }

    /// M15 Inn Lodging: pays `60 文`, advances solar calendar to dawn, restores full vitals,
    /// grants `安枕养神` buff, respawns wild gather nodes & refreshes regional market prices.
    pub fn rest_at_inn(&mut self) -> bool {
        if self.hero_build.copper_wen < 60 {
            return false;
        }
        self.hero_build.copper_wen -= 60;
        self.hero_build.pantry.lodging_nights =
            self.hero_build.pantry.lodging_nights.saturating_add(1);
        self.hero_build.pantry.rest_buff_ticks = 4_800;
        self.recompute_hero_stats();
        self.player.hp = self.player.max_hp;
        self.player.qi_x10 = self.player.max_qi_x10;
        self.day_count = self.day_count.saturating_add(1);
        self.solar_hour_bps = 650; // Crisp morning dawn (`晨曦 · 卯时`)
        for harvested in &mut self.node_harvested {
            *harvested = false;
        }
        self.daily_market_flux_bps =
            (self.rng.stream(RngStreamId::World).next_u32() % 1_600) as u16;
        self.emit_audio(SimAudioKind::InnRestChime, 0.0, 0.82);
        self.emit_vfx(
            SimVfxKind::CancelFlash,
            self.player.x_mm,
            self.player.elevation_mm + 600,
            self.player.z_mm,
            self.player.yaw_u16,
            2_100,
            1,
            false,
            [0.98, 0.86, 0.52],
            [3.6, 2.8, 1.1],
        );
        self.push_log(
            format!(
                "【客栈投宿】第{}日晨曦 · 宿资60文 · 获【安枕养神】 · 山野物产重萌",
                self.day_count
            ),
            [0.96, 0.86, 0.56],
        );
        true
    }

    /// M15 Regional Market Economy: sells 1 unit of `kind` at the local region's arbitrage rate.
    pub fn sell_material_at_market(&mut self, kind: MaterialKind) -> Option<u32> {
        let reg = self.active_region;
        let price = self
            .hero_build
            .sell_material(kind, reg as u8, self.daily_market_flux_bps)?;
        self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.78);
        self.push_log(
            format!(
                "【{}市集】售出 {} → +{}文（囊余 {}文）",
                reg.name_zh(),
                kind.label_zh(),
                price,
                self.hero_build.copper_wen
            ),
            [0.96, 0.84, 0.36],
        );
        Some(price)
    }

    /// M15 Ore-Enhanced Master Forging: guarantees `4★–6★` gear via gathered iron/cinnabar ore.
    pub fn ore_master_forge_slot(&mut self, slot_idx: usize) -> bool {
        let loot_rng = self.rng.stream(RngStreamId::Loot);
        if let Some((forged, ore)) = self.hero_build.ore_master_forge(slot_idx, loot_rng) {
            self.recompute_hero_stats();
            self.player.interact_anim_ticks = 20;
            self.emit_audio(SimAudioKind::ForgeChime, 0.0, 0.90);
            self.emit_vfx(
                SimVfxKind::CancelFlash,
                self.player.x_mm,
                self.player.elevation_mm + 700,
                self.player.z_mm,
                self.player.yaw_u16,
                1_900,
                2,
                true,
                [1.0, 0.72, 0.24],
                [5.2, 3.0, 0.6],
            );
            self.push_log(
                format!(
                    "【精矿锻兵】耗{} → {}（{}★ · 玄铁精工）",
                    ore.label_zh(),
                    forged.name_zh,
                    forged.stars
                ),
                forged.rarity.color_rgb(),
            );
            true
        } else {
            false
        }
    }

    /// Synchronizes calendar day & solar hour cleanly (used by deterministic showcases & lodging).
    pub fn set_solar_clock(&mut self, day: u16, phase_01: f32) {
        if day >= 1 {
            self.day_count = day;
        }
        self.solar_hour_bps = ((phase_01.clamp(0.0, 0.999) * 10_000.0) as u16).min(9_999);
    }

    /// Northern Song traditional 12-shichen solar hour badge derived purely from `solar_hour_bps`.
    pub const fn solar_shichen_zh(&self) -> &'static str {
        match self.solar_hour_bps {
            0..=1_499 => "晨曦 · 卯时",
            1_500..=2_999 => "晴昼 · 辰时",
            3_000..=4_499 => "日丽 · 午时",
            4_500..=6_199 => "暮晖 · 申时",
            6_200..=7_799 => "晚霞 · 酉时",
            _ => "华灯 · 戌时",
        }
    }

    /// Deterministically travels via post-station carriage / canal ferry to one of the 4 regions.
    pub fn travel_to_region(&mut self, target: WorldRegionId) {
        let Some(wp) = self.scene.wayposts.iter().find(|w| w.region == target) else {
            return;
        };
        let (tx, tz, wp_name) = (wp.x_mm, wp.z_mm, wp.name_zh);
        self.player.x_mm = tx;
        self.player.z_mm = tz;
        self.player.floor_level = 0;
        self.player.elevation_mm = self.scene.terrain_height_at(tx, tz, 20_000).0;
        self.player.vel_x_mm = 0;
        self.player.vel_y_mm = 0;
        self.player.vel_z_mm = 0;
        self.player.air_jumps_used = 0;
        self.player.on_rooftop = false;
        self.player.active_building = self.scene.building_containing(tx, tz).map(|b| b.id);
        let (room_zh, indoors) = self.scene.room_label_at_floor(tx, tz, 0);
        self.player.room_name_zh = room_zh;
        self.player.is_indoors = indoors;
        self.active_region = target;
        // Scenic travel consumes ~1 shichen of solar time
        let next_solar = u32::from(self.solar_hour_bps) + 750;
        if next_solar >= 10_000 {
            self.solar_hour_bps = (next_solar - 10_000) as u16;
            self.day_count = self.day_count.saturating_add(1);
        } else {
            self.solar_hour_bps = next_solar as u16;
        }
        self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.55);
        self.push_log(
            format!("【驿路远行】抵达 {wp_name} · {}", target.name_zh()),
            [0.88, 0.84, 0.56],
        );
    }

    /// Deterministically resets all frontier raid strongholds, cutaway wings, chests, powder kegs,
    /// and ritual braziers at the next `raid_tier` (`秘境劫数`) with zero extra dense SoA bytes.
    pub fn reset_raid_zones(&mut self) {
        self.raid_tier = self.raid_tier.saturating_add(1).min(99);
        for opened in &mut self.chest_opened {
            *opened = false;
        }
        self.boss_telegraphs.clear();
        self.pending_keg_blasts.clear();
        self.tomb_braziers_lit = 0;
        self.maze_levers_pulled = 0;
        for p in &mut self.scene.props {
            if p.kind == PropKind::PowderKeg && (p.x_mm > 46_000 || p.x_mm < -44_000) {
                p.is_destroyed = false;
                p.hp = PropKind::PowderKeg.max_hp();
                p.hit_flash = 0;
            }
        }

        let scale_bps = (10_000 + i32::from(self.raid_tier.saturating_sub(1)) * 1_200).min(20_000);
        let t0 = self.agents.tier0_count;
        for i in 0..t0 {
            if Faction::from_u8(self.agents.faction[i]) != Faction::BlackwindBandit {
                continue;
            }
            let hx = self.agents.home_x_mm[i];
            let hz = self.agents.home_z_mm[i];
            let in_raid = (hx > 46_000 && hz < -42_000)
                || (hx < -44_000 && hz < -42_000)
                || (hx < -22_000 && hz < -18_000)
                || (hx < -94_000 && hz < -74_000);
            if !in_raid {
                continue;
            }
            let is_boss = self.agents.cold.get(&(i as u32)).is_some_and(|c| c.is_boss);
            let is_citadel_lord = is_boss && hx < -100_000 && hz < -125_000;
            let base_hp = if is_citadel_lord {
                1_450
            } else if is_boss {
                260
            } else {
                118
            };
            let scaled_hp = ((base_hp * scale_bps) / 10_000).min(i32::from(i16::MAX)) as i16;
            self.agents.rel_x_mm[i] = hx;
            self.agents.rel_z_mm[i] = hz;
            self.agents.vel_x_mm[i] = 0;
            self.agents.vel_z_mm[i] = 0;
            self.agents.max_hp[i] = scaled_hp;
            self.agents.hp[i] = scaled_hp;
            self.agents.posture[i] = 100;
            self.agents.ai_state[i] = AI_IDLE;
            self.agents.anim_state[i] = ANIM_IDLE;
            self.agents.attack_cd[i] = 0;
            self.agents.attack_windup[i] = 0;
            self.agents.stun_ticks[i] = 0;
            self.agents.burn_ticks[i] = 0;
            self.agents.chill_ticks[i] = 0;
            self.agents.snare_ticks[i] = 0;
            self.agents.hit_flash[i] = 0;
        }
        self.agents.rebuild_tier0_spatial();
        self.emit_audio(SimAudioKind::UltimateRelease, 0.0, 0.72);
        self.emit_vfx(
            SimVfxKind::CancelFlash,
            self.player.x_mm,
            920,
            self.player.z_mm,
            self.player.yaw_u16,
            3_400,
            2,
            true,
            [1.0, 0.84, 0.36],
            [4.2, 3.1, 0.65],
        );
        self.push_log(
            format!(
                "【秘境重开】第{}重劫数 · 伏牛黑风堡与昭陵玄宫强敌、宝匣尽数刷新！",
                self.raid_tier
            ),
            [1.0, 0.84, 0.38],
        );
    }

    /// M20 High-Rise Window Breach (`飞身破窗`): detects airborne/dashing impact against any upper-storey
    /// `BreakableWindowDef`, shatters its carved Song lattice into splinters, and lands seamlessly inside!
    fn try_breach_nearby_window(&mut self) -> bool {
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let py = self.player.elevation_mm;
        let hit_idx = self.scene.breakable_windows.iter().position(|w| {
            let half_w = w.width_mm / 2 + 850;
            let perp = 2_100;
            let (dx, dz) = ((px - w.x_mm).abs(), (pz - w.z_mm).abs());
            let in_xy = if w.along_x {
                dx <= half_w && dz <= perp
            } else {
                dz <= half_w && dx <= perp
            };
            in_xy && py >= w.base_y_mm - 1_350 && py <= w.base_y_mm + w.height_mm + 1_150
        });
        let Some(idx) = hit_idx else {
            return false;
        };
        let win = self.scene.breakable_windows[idx];
        let freshly_broken = !win.is_broken;
        if freshly_broken {
            self.scene.breakable_windows[idx].is_broken = true;
            self.windows_breached_total = self.windows_breached_total.saturating_add(1);
            let dir_yaw = atan2_u16(i32::from(win.inward_z), i32::from(win.inward_x));
            self.spawn_debris(
                win.x_mm,
                win.base_y_mm + 1_100,
                win.z_mm,
                PropMaterial::LacquerWood,
                14,
                dir_yaw,
                false,
            );
            self.spawn_debris(
                win.x_mm,
                win.base_y_mm + 1_250,
                win.z_mm,
                PropMaterial::PaperScreen,
                12,
                dir_yaw,
                false,
            );
            self.emit_audio(SimAudioKind::WindowSmash, 0.0, 0.96);
            self.screen_shake_bps = self.screen_shake_bps.max(5_800);
            self.hitstop_ticks = self.hitstop_ticks.max(3);
            self.player.window_breach_flash = 36;
            let vrgb = self.computed_stats.qinggong.trait_kind.vfx_rgb();
            self.emit_vfx(
                SimVfxKind::CancelFlash,
                win.x_mm,
                win.base_y_mm + 1_150,
                win.z_mm,
                dir_yaw,
                2_400,
                2,
                true,
                [1.0, 0.86, 0.38],
                [5.8, 4.4, 1.1],
            );
            self.emit_vfx(
                SimVfxKind::QinggongLeapRing,
                win.x_mm,
                win.base_y_mm + 950,
                win.z_mm,
                dir_yaw,
                2_250,
                2,
                true,
                vrgb,
                [vrgb[0] * 5.0, vrgb[1] * 5.0, vrgb[2] * 5.0],
            );
        }
        // Vault cleanly inside the target upper-storey room!
        self.player.x_mm = win.x_mm + i32::from(win.inward_x) * 1_650;
        self.player.z_mm = win.z_mm + i32::from(win.inward_z) * 1_650;
        self.player.elevation_mm = win.base_y_mm;
        self.player.vel_y_mm = 0;
        self.player.vel_x_mm = i32::from(win.inward_x) * 3_400;
        self.player.vel_z_mm = i32::from(win.inward_z) * 3_400;
        self.player.air_jumps_used = 0;
        self.player.on_rooftop = false;
        self.player.active_building = Some(win.building_id);
        self.player.floor_level = win.floor_level;
        let (room_zh, indoors) = self.scene.room_label_at_floor(
            self.player.x_mm,
            self.player.z_mm,
            self.player.floor_level,
        );
        self.player.room_name_zh = room_zh;
        self.player.is_indoors = indoors;
        if freshly_broken {
            let bname = self
                .scene
                .buildings
                .iter()
                .find(|b| b.id == win.building_id)
                .map(|b| b.name_zh)
                .unwrap_or("高阁");
            let fl_zh = match win.floor_level {
                2 => "三层",
                1 => "二层",
                _ => "一层",
            };
            self.push_log(
                format!("【轻功破窗】飞身撞碎「{bname}」{fl_zh}雕花窗棂，凌空掠入【{room_zh}】！"),
                [1.0, 0.84, 0.36],
            );
        }
        true
    }

    pub fn try_open_nearby_chest(&mut self, ox: i32, oz: i32, radius_mm: i32) -> bool {
        if self.player.floor_level > 0 {
            return false;
        }
        let r2 = i64::from(radius_mm) * i64::from(radius_mm);
        let mut target_idx = None;
        for (idx, ch) in self.scene.chests.iter().enumerate() {
            if self.chest_opened.get(idx).copied().unwrap_or(true) {
                continue;
            }
            let dx = i64::from(ch.x_mm - ox);
            let dz = i64::from(ch.z_mm - oz);
            if dx * dx + dz * dz <= r2 {
                target_idx = Some(idx);
                break;
            }
        }
        let Some(idx) = target_idx else {
            return false;
        };
        if let Some(boss_idx) = self.chest_guardian_boss(idx) {
            let boss_name = self
                .agents
                .cold
                .get(&(boss_idx as u32))
                .map(|c| c.title_zh)
                .unwrap_or("镇守首领");
            let (ch_x, ch_z, ch_yaw) = {
                let ch = &self.scene.chests[idx];
                (ch.x_mm, ch.z_mm, ch.yaw_u16)
            };
            self.emit_audio(SimAudioKind::Deflect, 0.0, 0.62);
            self.emit_vfx(
                SimVfxKind::DeflectRing,
                ch_x,
                920,
                ch_z,
                ch_yaw,
                1_900,
                1,
                false,
                [0.98, 0.36, 0.24],
                [3.4, 0.9, 0.4],
            );
            self.push_log(
                format!("【封印未破】须先击败「{boss_name}」方能开启秘宝！"),
                [0.98, 0.46, 0.32],
            );
            return false;
        }
        self.chest_opened[idx] = true;
        let ch = self.scene.chests[idx].clone();
        let prev_curio_tier = self.hero_build.curio_set_bonus().tier_name_zh;
        let tier_bonus = self.raid_tier.saturating_sub(1).min(4);
        let boosted_min_stars = (ch.min_stars + u8::from(tier_bonus >= 2)).min(6);
        let loot_rng = self.rng.stream(RngStreamId::Loot);
        let (base_coins, drops) =
            self.hero_build
                .open_raid_chest(ch.provenance_zh, boosted_min_stars, loot_rng);
        let bonus_coins = (base_coins * u32::from(tier_bonus) * 20) / 100;
        self.hero_build.copper_wen = self.hero_build.copper_wen.saturating_add(bonus_coins);
        let coins = base_coins + bonus_coins;
        if tier_bonus >= 1 {
            let loot_rng2 = self.rng.stream(RngStreamId::Loot);
            let _ = self.hero_build.roll_enemy_loot(true, loot_rng2);
        }
        self.recompute_hero_stats();
        let next_curio = self.hero_build.curio_set_bonus();
        if next_curio.tier_name_zh != prev_curio_tier {
            self.push_log(
                format!(
                    "【奇珍成集】{}（{}/6）· 气血+{} 全攻+{:.1}%",
                    next_curio.tier_name_zh,
                    next_curio.unique_provenances,
                    next_curio.hp_flat,
                    next_curio.elem_atk_bps as f32 / 100.0
                ),
                [0.98, 0.84, 0.42],
            );
        }
        let (col, hdr) = if ch.min_stars >= 6 {
            ([1.0, 0.80, 0.30], [4.2, 2.8, 0.48])
        } else if ch.min_stars >= 5 {
            ([0.76, 0.52, 1.0], [3.1, 1.8, 4.8])
        } else {
            ([0.38, 0.74, 1.0], [1.4, 2.8, 4.2])
        };
        self.emit_audio(SimAudioKind::ForgeChime, 0.0, 0.96);
        self.emit_vfx(
            SimVfxKind::ChestLootBurst,
            ch.x_mm,
            420,
            ch.z_mm,
            ch.yaw_u16,
            3_600,
            2,
            true,
            col,
            hdr,
        );
        self.spawn_debris(
            ch.x_mm,
            680,
            ch.z_mm,
            PropMaterial::IronBrazier,
            14,
            ch.yaw_u16,
            true,
        );
        let headline = drops
            .iter()
            .find_map(|d| match d {
                LootDrop::Gear(it) => Some(format!("{} {}★", it.name_zh, it.stars)),
                _ => None,
            })
            .unwrap_or_else(|| "秘宝若干".to_owned());
        self.push_log(
            format!("开启【{}】得 {headline} · 灵玉×2 · {coins}文", ch.label_zh),
            col,
        );
        true
    }

    /// Exports deterministic player cultivation, raid progression, and chest state as a JSON snapshot.
    pub fn export_save_snapshot(&self, world_seed: u64) -> SaveSnapshot {
        SaveSnapshot {
            format_version: SAVE_FORMAT_VERSION,
            world_seed,
            tick: self.tick,
            player_kills: self.player.kills,
            raid_tier: self.raid_tier,
            raid_clears: self.raid_clears,
            chest_opened: self.chest_opened.clone(),
            hero_build: self.hero_build.to_saved(),
        }
    }

    /// Restores cultivation, hoard, raid progression, and opened chests from a validated `SaveSnapshot`.
    pub fn apply_save_snapshot(&mut self, snap: &SaveSnapshot) {
        self.hero_build = HeroBuild::from_saved(&snap.hero_build);
        self.raid_tier = snap.raid_tier.clamp(1, 99);
        self.raid_clears = snap.raid_clears;
        self.player.kills = snap.player_kills;
        for (idx, dst) in self.chest_opened.iter_mut().enumerate() {
            *dst = snap.chest_opened.get(idx).copied().unwrap_or(false);
        }
        self.recompute_hero_stats();
        self.emit_audio(SimAudioKind::ForgeChime, 0.0, 0.82);
        self.push_log(
            format!(
                "【载入存档】第{}重劫数 · 破关 {} · 藏器 {} 件 · 奇珍 {} 件",
                self.raid_tier,
                self.raid_clears,
                self.hero_build.stash_gear.len(),
                self.hero_build.treasures.len()
            ),
            [0.64, 0.90, 0.82],
        );
    }

    pub fn grant_rage_bps(&mut self, delta: u16) {
        self.player.rage_bps = self.player.rage_bps.saturating_add(delta).min(RAGE_MAX_BPS);
    }

    fn recompute_hero_stats(&mut self) {
        let prev_max_hp = self.player.max_hp.max(1);
        let prev_max_qi = self.player.max_qi_x10.max(1);
        let stats = self.hero_build.compute_stats();
        self.computed_stats = stats;
        self.player.max_hp = stats.max_hp;
        self.player.max_qi_x10 = stats.max_qi_x10;
        if stats.max_hp > prev_max_hp {
            self.player.hp += stats.max_hp - prev_max_hp;
        }
        if stats.max_qi_x10 > prev_max_qi {
            self.player.qi_x10 += stats.max_qi_x10 - prev_max_qi;
        }
        self.player.hp = self.player.hp.clamp(1, self.player.max_hp);
        self.player.qi_x10 = self.player.qi_x10.clamp(0, self.player.max_qi_x10);
    }

    #[allow(clippy::too_many_arguments)]
    fn spawn_skill_field(
        &mut self,
        kind: SkillFieldKind,
        x_mm: i32,
        z_mm: i32,
        radius_mm: i32,
        damage_per_pulse: i32,
        pulse_interval: u8,
        duration_ticks: u16,
        yaw_u16: u16,
        color_rgb: [f32; 3],
    ) {
        if self.skill_fields.len() >= MAX_SKILL_FIELDS {
            self.skill_fields.remove(0);
        }
        let id = self.alloc_id();
        self.skill_fields.push(SimSkillField {
            id,
            kind,
            x_mm,
            z_mm,
            radius_mm,
            damage_per_pulse,
            pulse_interval: pulse_interval.max(6),
            age_ticks: 0,
            duration_ticks,
            yaw_u16,
            color_rgb,
        });
    }

    fn step_keg_blasts(&mut self) {
        if self.pending_keg_blasts.is_empty() {
            return;
        }
        let mut ready = Vec::new();
        let mut i = 0;
        while i < self.pending_keg_blasts.len() {
            if self.pending_keg_blasts[i].delay_ticks == 0 {
                ready.push(self.pending_keg_blasts.swap_remove(i));
            } else {
                self.pending_keg_blasts[i].delay_ticks -= 1;
                i += 1;
            }
        }
        for blast in ready {
            self.keg_explosions_total = self.keg_explosions_total.saturating_add(1);
            let pan = ((blast.x_mm - self.player.x_mm) as f32 / 16_000.0).clamp(-1.0, 1.0);
            self.emit_audio(SimAudioKind::KegExplosion, pan, 0.98);
            self.emit_vfx(
                SimVfxKind::FireMeteorLotus,
                blast.x_mm,
                220,
                blast.z_mm,
                0,
                3_900,
                2,
                true,
                [1.0, 0.42, 0.12],
                [6.2, 2.2, 0.35],
            );
            self.add_decal(DecalKind::ScorchMark, blast.x_mm, blast.z_mm, 2_900, 0);
            self.spawn_debris(
                blast.x_mm,
                560,
                blast.z_mm,
                PropMaterial::IronBrazier,
                16,
                0,
                true,
            );
            self.screen_shake_bps = self.screen_shake_bps.max(5_400);

            let mut hits = 0usize;
            let r2 = 4_300i64 * 4_300i64;
            let t0 = self.agents.tier0_count;
            for a in 0..t0 {
                if self.agents.ai_state[a] == AI_DEAD
                    || !matches!(
                        Faction::from_u8(self.agents.faction[a]),
                        Faction::BlackwindBandit | Faction::WildlingWolf | Faction::WildlingBoar
                    )
                {
                    continue;
                }
                let dx = i64::from(self.agents.rel_x_mm[a] - blast.x_mm);
                let dz = i64::from(self.agents.rel_z_mm[a] - blast.z_mm);
                if dx * dx + dz * dz <= r2 {
                    let dir = atan2_u16(dz as i32, dx as i32);
                    self.damage_agent(a, 148, dir, 8_600, 34, 0, 180, true, ElemAxis::Fire);
                    hits += 1;
                }
            }

            let mut props_hit = 0usize;
            let pr2 = 3_950i64 * 3_950i64;
            let prop_count = self.scene.props.len();
            let mut chain_targets = Vec::new();
            for pi in 0..prop_count {
                let p = &self.scene.props[pi];
                if p.is_destroyed {
                    continue;
                }
                let dx = i64::from(p.x_mm - blast.x_mm);
                let dz = i64::from(p.z_mm - blast.z_mm);
                if dx * dx + dz * dz <= pr2 {
                    chain_targets.push((pi, atan2_u16(dz as i32, dx as i32), p.kind));
                }
            }
            for (pi, dir, kind) in chain_targets {
                let broke = self.damage_prop(pi, 80, dir, true);
                if broke {
                    props_hit += 1;
                    if kind == PropKind::PowderKeg
                        && blast.chain_depth < 6
                        && let Some(last) = self.pending_keg_blasts.last_mut()
                    {
                        last.delay_ticks = 6;
                        last.chain_depth = blast.chain_depth + 1;
                    }
                }
            }
            if hits > 0 || props_hit > 0 {
                let tag = if blast.chain_depth > 0 {
                    "火药连爆"
                } else {
                    "火药轰爆"
                };
                self.push_log(
                    format!("【{tag}】震伤 {hits} 敌 · 毁物 {props_hit}"),
                    [1.0, 0.56, 0.22],
                );
            }
        }
    }

    fn step_skill_fields(&mut self) {
        if self.skill_fields.is_empty() {
            return;
        }
        let mut fields = std::mem::take(&mut self.skill_fields);
        let mut keep = Vec::with_capacity(fields.len());
        for mut f in fields.drain(..) {
            f.age_ticks = f.age_ticks.saturating_add(1);
            if f.age_ticks > f.duration_ticks {
                continue;
            }
            if f.age_ticks.is_multiple_of(u16::from(f.pulse_interval)) {
                let (axis, chill, burn, stun, fiery) = match f.kind {
                    SkillFieldKind::FlameCaldera => (ElemAxis::Fire, 0, 120, 0, true),
                    SkillFieldKind::FrostStorm => (ElemAxis::Ice, 160, 0, 0, false),
                    SkillFieldKind::ThunderArray => (ElemAxis::Xuan, 0, 0, 28, true),
                    SkillFieldKind::SwordRainUlt => (ElemAxis::Poison, 0, 0, 16, false),
                    SkillFieldKind::MagmaDomainUlt => (ElemAxis::Fire, 0, 180, 22, true),
                    SkillFieldKind::StormJudgementUlt => (ElemAxis::Xuan, 0, 0, 40, true),
                    SkillFieldKind::DragonGroundRoar => (ElemAxis::Poison, 0, 90, 26, false),
                    SkillFieldKind::StarChartDomain => (ElemAxis::Xuan, 90, 0, 32, false),
                };
                self.apply_arc_damage(
                    f.x_mm,
                    f.z_mm,
                    f.yaw_u16,
                    f.radius_mm,
                    32_767,
                    f.damage_per_pulse,
                    2_200,
                    stun,
                    chill,
                    burn,
                    fiery,
                    axis,
                );
            }
            keep.push(f);
        }
        self.skill_fields = keep;
    }

    fn spawn_liumai_wave_projectile(&mut self) {
        let yaw = self.player.yaw_u16;
        let fx = cos_bps(yaw);
        let fz = sin_bps(yaw);
        let speed = 24_000;
        let id = self.alloc_id();
        let px = self.player.x_mm + (fx * 920) / 10_000;
        let pz = self.player.z_mm + (fz * 920) / 10_000;
        let py = self.player.elevation_mm + 1_120;
        self.projectiles.push(Projectile {
            id,
            kind: ProjectileKind::LiumaiWave,
            x_mm: px,
            y_mm: py,
            z_mm: pz,
            vx_mm: (fx * speed) / 10_000,
            vz_mm: (fz * speed) / 10_000,
            yaw_u16: yaw,
            damage: 46,
            ttl_ticks: 42,
            charge_stage: 2,
            empowered: true,
        });
        self.emit_audio(SimAudioKind::LiumaiShot, 0.0, 0.62);
        self.emit_vfx(
            SimVfxKind::LiumaiWaveCast,
            px,
            py,
            pz,
            yaw,
            1_350,
            1,
            true,
            [0.24, 0.88, 1.0],
            [1.6, 5.2, 6.4],
        );
    }

    /// M20–M21 Classic Retro Wuxia MMORPG (`天龙八部`) + Action-Shooter Menpai Signature Skills (`Key4`–`Key9`):
    /// - `0` `丐帮 · 天下无狗` (3 colossal emerald-gold dragons roaring through fractured earth)
    /// - `1` `丐帮 · 飞龙在天` (twin 3D Chinese dragon illusion sentries revolving around the hero for 8 s)
    /// - `2` `大理天龙 · 六脉神剑` (4.5 s continuous move-and-fire meridian wave shooter)
    /// - `3` `大理天龙 · 中冲剑` (high-caliber 16 m piercing Qi bazooka railgun corridor)
    /// - `4` `大理天龙 · 少商剑` (sleek low-profile tactical control & debuff energy pulse)
    /// - `5` `武当星宿 · 北斗神兽天象阵` (Big Dipper astrology chart + 3D mythic guardian + sky swords)
    pub fn try_cast_menpai_skill(&mut self, skill_idx: u8) -> bool {
        if self.menpai_cd_ticks > 0 {
            return false;
        }
        let skill = MenpaiSkillId::from_u8(skill_idx);
        self.skill_casts_total = self.skill_casts_total.saturating_add(1);
        let px = self.player.x_mm;
        let py = self.player.elevation_mm;
        let pz = self.player.z_mm;
        let yaw = self.player.yaw_u16;
        let fury_mult = 100 + i32::from(self.player.fury_ramp_stacks) * 6;

        match skill {
            MenpaiSkillId::TianxiaWugou => {
                self.menpai_cd_ticks = 140;
                self.player.action_ticks = 26;
                self.player.action_total = 26;
                self.player.super_armor_ticks = 48;
                let burst_dmg = (138 * fury_mult) / 100;
                self.emit_audio(SimAudioKind::DragonRoar, 0.0, 1.0);
                self.hitstop_ticks = 4;
                self.screen_shake_bps = self.screen_shake_bps.max(8_800);
                self.emit_vfx(
                    SimVfxKind::GaibangDragonAoE,
                    px,
                    py + 120,
                    pz,
                    yaw,
                    6_800,
                    2,
                    true,
                    [0.24, 0.94, 0.56],
                    [1.6, 5.8, 2.4],
                );
                self.add_decal(DecalKind::InkSlash, px, pz, 5_600, yaw);
                self.add_decal(
                    DecalKind::ScorchMark,
                    px,
                    pz,
                    4_200,
                    yaw.wrapping_add(16_384),
                );
                self.spawn_debris(px, py + 450, pz, PropMaterial::IronBrazier, 10, yaw, false);
                self.spawn_skill_field(
                    SkillFieldKind::DragonGroundRoar,
                    px,
                    pz,
                    6_400,
                    34,
                    18,
                    108,
                    yaw,
                    [0.22, 0.92, 0.54],
                );
                let (hits, smashed) = self.apply_arc_damage(
                    px,
                    pz,
                    yaw,
                    6_800,
                    32_767,
                    burst_dmg,
                    6_400,
                    36,
                    0,
                    120,
                    false,
                    ElemAxis::Poison,
                );
                self.grant_rage_bps(950);
                self.push_log(
                    format!(
                        "【丐帮绝学 · 天下无狗】青龙破地怒啸！震伤 {hits} 敌 · 撼毁 {smashed} 物"
                    ),
                    [0.34, 0.98, 0.62],
                );
            }
            MenpaiSkillId::FeilongZaitian => {
                self.menpai_cd_ticks = 80;
                self.player.action_ticks = 14;
                self.player.action_total = 14;
                self.player.super_armor_ticks = 36;
                self.player.feilong_sentry_ticks = 360; // 6.0 s twin orbiting 3D dragon sentries!
                let burst_dmg = (84 * fury_mult) / 100;
                self.emit_audio(SimAudioKind::FeilongOrbit, 0.0, 0.96);
                self.screen_shake_bps = self.screen_shake_bps.max(5_200);
                self.emit_vfx(
                    SimVfxKind::FeilongOrbitBurst,
                    px,
                    py + 900,
                    pz,
                    yaw,
                    4_400,
                    2,
                    true,
                    [1.0, 0.72, 0.20],
                    [6.4, 3.8, 0.85],
                );
                let (hits, smashed) = self.apply_arc_damage(
                    px,
                    pz,
                    yaw,
                    4_400,
                    32_767,
                    burst_dmg,
                    5_400,
                    20,
                    0,
                    120,
                    true,
                    ElemAxis::Fire,
                );
                self.grant_rage_bps(720);
                self.push_log(
                    format!(
                        "【丐帮绝学 · 飞龙在天】双龙护体盘旋噬敌！初震 {hits} 敌 · 破 {smashed} 物"
                    ),
                    [1.0, 0.78, 0.24],
                );
            }
            MenpaiSkillId::LiumaiWaveStream => {
                self.menpai_cd_ticks = 75;
                self.player.liumai_stream_ticks = 270; // 4.5 s continuous move-and-fire wave shooter!
                self.spawn_liumai_wave_projectile();
                self.grant_rage_bps(580);
                self.push_log(
                    "【大理天龙 · 六脉神剑】移形换影，游龙剑气连发御敌！",
                    [0.32, 0.92, 1.0],
                );
            }
            MenpaiSkillId::ZhongchongCannon => {
                self.menpai_cd_ticks = 105;
                self.player.action_ticks = 24;
                self.player.action_total = 24;
                self.player.super_armor_ticks = 42;
                let cannon_dmg = (224 * fury_mult) / 100;
                self.emit_audio(SimAudioKind::BazookaBeam, 0.0, 1.0);
                self.hitstop_ticks = 5;
                self.screen_shake_bps = self.screen_shake_bps.max(9_200);
                self.emit_vfx(
                    SimVfxKind::ZhongchongBazooka,
                    px,
                    py + 1_180,
                    pz,
                    yaw,
                    16_000,
                    2,
                    true,
                    [1.0, 0.36, 0.14],
                    [7.4, 2.6, 0.55],
                );
                let fx = cos_bps(yaw);
                let fz = sin_bps(yaw);
                // 3 charred blast decals along the 16 m bazooka corridor
                for step_d in [4_200, 8_600, 13_200] {
                    let bx = px + (fx * step_d) / 10_000;
                    let bz = pz + (fz * step_d) / 10_000;
                    self.add_decal(DecalKind::ScorchMark, bx, bz, 2_250, yaw);
                }
                // Corridor line-box hit detection (16.0 m long × ±1.85 m half-width!)
                let mut hits = 0usize;
                let t0 = self.agents.tier0_count;
                for a in 0..t0 {
                    if self.agents.ai_state[a] == AI_DEAD {
                        continue;
                    }
                    let fac = Faction::from_u8(self.agents.faction[a]);
                    let hostile = matches!(
                        fac,
                        Faction::BlackwindBandit | Faction::WildlingWolf | Faction::WildlingBoar
                    ) || (fac == Faction::SixDoorsConstable
                        && self.wanted_stars() >= 1);
                    if !hostile {
                        continue;
                    }
                    let dx = i64::from(self.agents.rel_x_mm[a] - px);
                    let dz = i64::from(self.agents.rel_z_mm[a] - pz);
                    let along = (dx * i64::from(fx) + dz * i64::from(fz)) / 10_000;
                    let perp = (-dx * i64::from(fz) + dz * i64::from(fx)).abs() / 10_000;
                    if (0..=16_400).contains(&along) && perp <= 1_950 {
                        self.damage_agent(
                            a,
                            cannon_dmg,
                            yaw,
                            12_400,
                            46,
                            0,
                            180,
                            true,
                            ElemAxis::Fire,
                        );
                        hits += 1;
                    }
                }
                let mut smashed = 0usize;
                let prop_count = self.scene.props.len();
                for pi in 0..prop_count {
                    let p = &self.scene.props[pi];
                    if p.is_destroyed {
                        continue;
                    }
                    let dx = i64::from(p.x_mm - px);
                    let dz = i64::from(p.z_mm - pz);
                    let along = (dx * i64::from(fx) + dz * i64::from(fz)) / 10_000;
                    let perp = (-dx * i64::from(fz) + dz * i64::from(fx)).abs() / 10_000;
                    if (0..=16_000).contains(&along)
                        && perp <= 1_800 + i64::from(p.kind.radius_mm())
                        && self.damage_prop(pi, 160, yaw, true)
                    {
                        smashed += 1;
                    }
                }
                // Slight tactical recoil step back for weighty bazooka feel
                self.player.vel_x_mm -= (fx * 3_400) / 10_000;
                self.player.vel_z_mm -= (fz * 3_400) / 10_000;
                self.grant_rage_bps(920);
                self.push_log(
                    format!(
                        "【大理天龙 · 中冲剑】破军重炮洞穿十六丈！贯敌 {hits} · 摧物 {smashed}"
                    ),
                    [1.0, 0.54, 0.24],
                );
            }
            MenpaiSkillId::ShaoshangPulse => {
                self.menpai_cd_ticks = 68;
                self.player.action_ticks = 14;
                self.player.action_total = 14;
                let pulse_dmg = (72 * fury_mult) / 100;
                self.emit_audio(SimAudioKind::ShaoshangPulse, 0.0, 0.88);
                self.screen_shake_bps = self.screen_shake_bps.max(3_200);
                self.emit_vfx(
                    SimVfxKind::ShaoshangControlPulse,
                    px,
                    py + 120,
                    pz,
                    yaw,
                    6_600,
                    1,
                    false,
                    [0.34, 0.66, 1.0],
                    [1.4, 3.2, 6.2],
                );
                self.add_decal(DecalKind::FrostCrust, px, pz, 4_800, yaw);
                // Low-profile tactical control: snare + chill + heavy posture break across 6.6 m!
                let mut hits = 0usize;
                let r2 = 6_600i64 * 6_600i64;
                let t0 = self.agents.tier0_count;
                for a in 0..t0 {
                    if self.agents.ai_state[a] == AI_DEAD {
                        continue;
                    }
                    let fac = Faction::from_u8(self.agents.faction[a]);
                    let hostile = matches!(
                        fac,
                        Faction::BlackwindBandit | Faction::WildlingWolf | Faction::WildlingBoar
                    ) || (fac == Faction::SixDoorsConstable
                        && self.wanted_stars() >= 1);
                    if !hostile {
                        continue;
                    }
                    let dx = i64::from(self.agents.rel_x_mm[a] - px);
                    let dz = i64::from(self.agents.rel_z_mm[a] - pz);
                    if dx * dx + dz * dz <= r2 {
                        let dir = atan2_u16(dz as i32, dx as i32);
                        self.agents.snare_ticks[a] = self.agents.snare_ticks[a].max(195);
                        self.agents.posture[a] = self.agents.posture[a].saturating_sub(90);
                        self.damage_agent(
                            a,
                            pulse_dmg,
                            dir,
                            1_800,
                            42,
                            240,
                            0,
                            false,
                            ElemAxis::Ice,
                        );
                        hits += 1;
                    }
                }
                self.grant_rage_bps(640);
                self.push_log(
                    format!("【大理天龙 · 少商剑】绝脉寒波凝滞封脉！控敌 {hits}（减速+定身+破防）"),
                    [0.44, 0.78, 1.0],
                );
            }
            MenpaiSkillId::StarChartMythic => {
                self.menpai_cd_ticks = 148;
                self.player.action_ticks = 26;
                self.player.action_total = 26;
                self.player.super_armor_ticks = 52;
                let burst_dmg = (132 * fury_mult) / 100;
                self.emit_audio(SimAudioKind::StarChartChime, 0.0, 1.0);
                self.hitstop_ticks = 4;
                self.screen_shake_bps = self.screen_shake_bps.max(7_800);
                self.emit_vfx(
                    SimVfxKind::StarChartMythicArray,
                    px,
                    py + 120,
                    pz,
                    yaw,
                    8_000,
                    2,
                    true,
                    [0.54, 0.74, 1.0],
                    [2.4, 3.8, 7.2],
                );
                self.add_decal(DecalKind::ThunderSeal, px, pz, 6_200, yaw);
                self.spawn_skill_field(
                    SkillFieldKind::StarChartDomain,
                    px,
                    pz,
                    7_600,
                    38,
                    18,
                    195,
                    yaw,
                    [0.64, 0.80, 1.0],
                );
                let (hits, smashed) = self.apply_arc_damage(
                    px,
                    pz,
                    yaw,
                    8_000,
                    32_767,
                    burst_dmg,
                    5_200,
                    38,
                    140,
                    0,
                    false,
                    ElemAxis::Xuan,
                );
                self.grant_rage_bps(1_050);
                self.push_log(
                    format!("【武当星宿 · 北斗神兽天象阵】星图现世天兽降临！落剑震伤 {hits} 敌 · 毁 {smashed} 物"),
                    [0.74, 0.86, 1.0],
                );
            }
        }
        true
    }

    fn try_release_ultimate(&mut self) {
        let page = self.deck.active_page as u8;
        self.player.rage_bps = 0;
        self.player.ultimate_iframe_ticks = 42;
        self.player.super_armor_ticks = 60;
        self.player.action_ticks = 30;
        self.player.action_total = 30;
        self.player.cancel_tick_gate = 0;
        self.player.active_ultimate_page = page;
        self.ultimates_cast_total = self.ultimates_cast_total.saturating_add(1);
        self.skill_casts_total = self.skill_casts_total.saturating_add(1);

        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let yaw = self.player.yaw_u16;
        let cx = px + (cos_bps(yaw) * 2_200) / 10_000;
        let cz = pz + (sin_bps(yaw) * 2_200) / 10_000;
        let fury_mult = 100 + i32::from(self.player.fury_ramp_stacks) * 6;
        let burst_dmg = (118 * fury_mult) / 100;
        let pulse_dmg = (34 * fury_mult) / 100;
        self.emit_audio(SimAudioKind::UltimateRelease, 0.0, 1.0);
        self.hitstop_ticks = 5;
        self.screen_shake_bps = self.screen_shake_bps.max(8_400);

        let (name_zh, vfx_kind, field_kind, decal_kind, axis, radius, col, hdr, chill, burn, fiery) =
            match page {
                0 => (
                    "万剑归宗",
                    SimVfxKind::SwordRainUltimate,
                    SkillFieldKind::SwordRainUlt,
                    DecalKind::InkSlash,
                    ElemAxis::Poison,
                    6_200,
                    [0.18, 0.86, 0.72],
                    [0.65, 3.80, 2.95],
                    0,
                    0,
                    false,
                ),
                1 => (
                    "九阳焚天阵",
                    SimVfxKind::MagmaCalderaUltimate,
                    SkillFieldKind::MagmaDomainUlt,
                    DecalKind::ScorchMark,
                    ElemAxis::Fire,
                    6_400,
                    [1.00, 0.40, 0.12],
                    [5.80, 1.85, 0.24],
                    0,
                    240,
                    true,
                ),
                _ => (
                    "九霄引雷劫",
                    SimVfxKind::StormJudgementUltimate,
                    SkillFieldKind::StormJudgementUlt,
                    DecalKind::ThunderSeal,
                    ElemAxis::Xuan,
                    6_400,
                    [0.62, 0.48, 1.00],
                    [3.60, 2.40, 6.80],
                    0,
                    0,
                    true,
                ),
            };

        self.emit_vfx(vfx_kind, cx, 120, cz, yaw, radius, 2, true, col, hdr);
        self.add_decal(decal_kind, cx, cz, (radius * 78) / 100, yaw);
        self.spawn_skill_field(field_kind, cx, cz, radius, pulse_dmg, 22, 180, yaw, col);
        let (hits, smashed) = self.apply_arc_damage(
            cx, cz, yaw, radius, 32_767, burst_dmg, 11_400, 56, chill, burn, fiery, axis,
        );
        self.spawn_debris(cx, 720, cz, PropMaterial::IronBrazier, 18, yaw, fiery);
        self.alert_witnesses(cx, cz, 22_000, 180 * hits as i32);
        self.push_log(
            format!("绝学·【{name_zh}】 破阵 {hits} 敌 · 震碎 {smashed} 物"),
            [0.99, 0.84, 0.36],
        );
    }

    fn try_release_active_offering(&mut self, charge_stage: u8) {
        let idx = self.deck.active_index();
        if self.deck.cooldowns[idx] > 0 {
            return;
        }
        let skill = self.deck.skills[idx].clone();
        let cost_x10 = skill.qi_cost * 10;
        if self.player.qi_x10 < cost_x10 {
            return;
        }
        let was_dc = self.player.in_dc_window();
        self.player.qi_x10 -= cost_x10;
        let reduced_cd =
            ((i32::from(skill.cooldown_ticks) * (10_000 - self.computed_stats.cdr_bps)) / 10_000)
                .max(8) as u16;
        self.deck.cooldowns[idx] = reduced_cd;
        let empowered = self.deck.empowered && skill.delivery != DeliveryKind::QiEmpower;
        if empowered {
            self.deck.empowered = false;
        }
        self.skill_casts_total += 1;
        self.grant_rage_bps(460 + u16::from(charge_stage) * 180);

        if was_dc {
            self.player.last_dc_count = self.player.last_dc_count.saturating_add(1);
            self.player.dc_flash_ticks = 24;
            self.player.fury_ramp_stacks = self.player.fury_ramp_stacks.saturating_add(1).min(8);
            self.player.fury_ramp_timer = 300;
            self.grant_rage_bps(1_250);
            self.emit_audio(SimAudioKind::DelayCancel, 0.0, 0.68);
            self.emit_vfx(
                SimVfxKind::CancelFlash,
                self.player.x_mm,
                920,
                self.player.z_mm,
                self.player.yaw_u16,
                1_850,
                1,
                true,
                [0.24, 0.92, 0.78],
                [0.75, 3.80, 3.10],
            );
        }
        if charge_stage >= 2 {
            self.player.super_armor_ticks = self.player.super_armor_ticks.max(28);
        }

        let axis = ElemAxis::from_element(skill.element);
        let stage_mult = match charge_stage {
            2 => 180,
            1 => 135,
            _ => 100,
        };
        let emp_mult = if empowered { 155 } else { 100 };
        let fury_mult = 100 + i32::from(self.player.fury_ramp_stacks) * 6;
        let damage = (skill.base_power * stage_mult * emp_mult * fury_mult) / 1_000_000;
        let rad_mult = 100 + i32::from(charge_stage) * 14 + if empowered { 26 } else { 0 };
        let radius = (skill.range_mm * rad_mult) / 100;

        let total_anim = skill.windup_ticks + skill.active_ticks + skill.recovery_ticks;
        self.player.action_ticks = total_anim;
        self.player.action_total = total_anim;
        self.player.cancel_tick_gate = total_anim.saturating_sub(skill.cancel_tick);
        self.player.last_delivery = skill.delivery;
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let yaw = self.player.yaw_u16;
        let fx = cos_bps(yaw);
        let fz = sin_bps(yaw);
        let stage_tag = match (charge_stage, empowered) {
            (_, true) => "【墨鸣·蓄劲】",
            (2, false) => "【墨鸣满蓄】",
            (1, false) => "【蓄势】",
            _ => "",
        };

        let mut hits = 0usize;
        let mut smashed = 0usize;

        let cast_sfx = match skill.delivery {
            DeliveryKind::BladeArc => SimAudioKind::BladeArc,
            DeliveryKind::Whirlwind => SimAudioKind::Whirlwind,
            DeliveryKind::KnifeFan => SimAudioKind::KnifeFan,
            DeliveryKind::FireMeteor => SimAudioKind::FireMeteor,
            DeliveryKind::FrostFan => SimAudioKind::FrostFan,
            DeliveryKind::ThunderPillar => SimAudioKind::ThunderStrike,
            DeliveryKind::MeridianDash => SimAudioKind::MeridianDash,
            DeliveryKind::SnareNet => SimAudioKind::SnareNet,
            DeliveryKind::QiEmpower => SimAudioKind::QiEmpower,
        };
        let cast_gain = 0.76 + f32::from(charge_stage) * 0.12 + if empowered { 0.12 } else { 0.0 };
        self.emit_audio(cast_sfx, 0.0, cast_gain.min(1.0));

        match skill.delivery {
            DeliveryKind::BladeArc => {
                // Step forward slightly for meaty blade momentum.
                self.player.x_mm += (fx * 680) / 10_000;
                self.player.z_mm += (fz * 680) / 10_000;
                self.scene.resolve_circle_collision(
                    &mut self.player.x_mm,
                    &mut self.player.z_mm,
                    PLAYER_RADIUS_MM,
                    true,
                );
                let cx = self.player.x_mm + (fx * 1_050) / 10_000;
                let cz = self.player.z_mm + (fz * 1_050) / 10_000;
                self.emit_vfx(
                    SimVfxKind::BladeArcWave,
                    cx,
                    1_050,
                    cz,
                    yaw,
                    radius,
                    charge_stage,
                    empowered,
                    skill.color_rgb,
                    skill.hdr_rgb,
                );
                self.add_decal(
                    DecalKind::InkSlash,
                    cx + (fx * 1_100) / 10_000,
                    cz + (fz * 1_100) / 10_000,
                    1_900,
                    yaw,
                );
                let (h, b) = self.apply_arc_damage(
                    px,
                    pz,
                    yaw,
                    radius,
                    skill.arc_half_u16,
                    damage,
                    6_400,
                    0,
                    0,
                    0,
                    false,
                    axis,
                );
                hits += h;
                smashed += b;
                self.screen_shake_bps = self
                    .screen_shake_bps
                    .max(2_400 + i32::from(charge_stage) * 1_200);
            }
            DeliveryKind::Whirlwind => {
                self.emit_vfx(
                    SimVfxKind::WhirlwindVortex,
                    px,
                    950,
                    pz,
                    yaw,
                    radius,
                    charge_stage,
                    empowered,
                    skill.color_rgb,
                    skill.hdr_rgb,
                );
                self.add_decal(DecalKind::InkSlash, px, pz, (radius * 72) / 100, yaw);
                let (h, b) = self.apply_arc_damage(
                    px, pz, yaw, radius, 32_767, damage, 9_200, 12, 0, 0, false, axis,
                );
                hits += h;
                smashed += b;
                self.screen_shake_bps = self
                    .screen_shake_bps
                    .max(3_600 + i32::from(charge_stage) * 1_200);
            }
            DeliveryKind::KnifeFan => {
                let count: i32 = if charge_stage >= 2 || empowered { 7 } else { 5 };
                let step_ang: i32 = 1_550;
                let half = (count - 1) / 2;
                for k in -half..=half {
                    let a = yaw.wrapping_add((k * step_ang) as i16 as u16);
                    let id = self.alloc_id();
                    self.projectiles.push(Projectile {
                        id,
                        kind: ProjectileKind::ThrowingKnife,
                        x_mm: px + (cos_bps(a) * 620) / 10_000,
                        y_mm: 1_120,
                        z_mm: pz + (sin_bps(a) * 620) / 10_000,
                        vx_mm: (cos_bps(a) * 24_500) / 10_000,
                        vz_mm: (sin_bps(a) * 24_500) / 10_000,
                        yaw_u16: a,
                        damage,
                        ttl_ticks: 34,
                        charge_stage,
                        empowered,
                    });
                }
                self.emit_vfx(
                    SimVfxKind::HitSpark,
                    px + (fx * 650) / 10_000,
                    1_120,
                    pz + (fz * 650) / 10_000,
                    yaw,
                    950,
                    charge_stage,
                    empowered,
                    skill.color_rgb,
                    skill.hdr_rgb,
                );
                self.screen_shake_bps = self.screen_shake_bps.max(1_400);
            }
            DeliveryKind::FireMeteor => {
                let cx = px + (fx * 2_950) / 10_000;
                let cz = pz + (fz * 2_950) / 10_000;
                self.emit_vfx(
                    SimVfxKind::FireMeteorLotus,
                    cx,
                    120,
                    cz,
                    yaw,
                    radius,
                    charge_stage,
                    empowered,
                    skill.color_rgb,
                    skill.hdr_rgb,
                );
                self.add_decal(DecalKind::ScorchMark, cx, cz, (radius * 78) / 100, yaw);
                // Persist molten caldera field independently when delay-canceled (`dc`) into follow-up art.
                self.spawn_skill_field(
                    SkillFieldKind::FlameCaldera,
                    cx,
                    cz,
                    (radius * 76) / 100,
                    (damage / 4).max(12),
                    28,
                    148,
                    yaw,
                    skill.color_rgb,
                );
                let (h, b) = self.apply_arc_damage(
                    cx, cz, yaw, radius, 32_767, damage, 10_500, 18, 0, 210, true, axis,
                );
                hits += h;
                smashed += b;
                // Spray extra incandescent floating embers
                self.spawn_debris(cx, 600, cz, PropMaterial::IronBrazier, 20, yaw, true);
                self.screen_shake_bps = self
                    .screen_shake_bps
                    .max(5_800 + i32::from(charge_stage) * 1_400);
            }
            DeliveryKind::FrostFan => {
                let cx = px + (fx * 900) / 10_000;
                let cz = pz + (fz * 900) / 10_000;
                self.emit_vfx(
                    SimVfxKind::FrostSpikeFan,
                    cx,
                    120,
                    cz,
                    yaw,
                    radius,
                    charge_stage,
                    empowered,
                    skill.color_rgb,
                    skill.hdr_rgb,
                );
                let fc_x = px + (fx * 3_000) / 10_000;
                let fc_z = pz + (fz * 3_000) / 10_000;
                self.add_decal(DecalKind::FrostCrust, fc_x, fc_z, (radius * 58) / 100, yaw);
                self.spawn_skill_field(
                    SkillFieldKind::FrostStorm,
                    fc_x,
                    fc_z,
                    (radius * 62) / 100,
                    (damage / 4).max(10),
                    30,
                    148,
                    yaw,
                    skill.color_rgb,
                );
                let (h, b) = self.apply_arc_damage(
                    px,
                    pz,
                    yaw,
                    radius,
                    skill.arc_half_u16,
                    damage,
                    4_800,
                    10,
                    240,
                    0,
                    false,
                    axis,
                );
                hits += h;
                smashed += b;
                self.screen_shake_bps = self.screen_shake_bps.max(3_200);
            }
            DeliveryKind::ThunderPillar => {
                let cx = px + (fx * 3_950) / 10_000;
                let cz = pz + (fz * 3_950) / 10_000;
                self.emit_vfx(
                    SimVfxKind::ThunderSkyBolt,
                    cx,
                    80,
                    cz,
                    yaw,
                    radius,
                    charge_stage,
                    empowered,
                    skill.color_rgb,
                    skill.hdr_rgb,
                );
                self.add_decal(DecalKind::ThunderSeal, cx, cz, (radius * 76) / 100, yaw);
                self.spawn_skill_field(
                    SkillFieldKind::ThunderArray,
                    cx,
                    cz,
                    (radius * 72) / 100,
                    (damage / 4).max(12),
                    32,
                    156,
                    yaw,
                    skill.color_rgb,
                );
                let (h, b) = self.apply_arc_damage(
                    cx, cz, yaw, radius, 32_767, damage, 6_200, 125, 0, 0, true, axis,
                );
                hits += h;
                smashed += b;
                self.screen_shake_bps = self
                    .screen_shake_bps
                    .max(6_800 + i32::from(charge_stage) * 1_400);
            }
            DeliveryKind::MeridianDash => {
                // High-speed stepped pierce thrust emitting 5 cyan-gold shadow ghosts & shattering props in path.
                let steps = 5;
                let step_len = radius / steps;
                for s_idx in 0..steps {
                    self.emit_vfx(
                        SimVfxKind::DashAfterimage,
                        self.player.x_mm,
                        0,
                        self.player.z_mm,
                        yaw,
                        680,
                        2,
                        empowered,
                        skill.color_rgb,
                        skill.hdr_rgb,
                    );
                    self.player.x_mm += (fx * step_len) / 10_000;
                    self.player.z_mm += (fz * step_len) / 10_000;
                    if let Some(door_idx) = self.scene.resolve_circle_collision(
                        &mut self.player.x_mm,
                        &mut self.player.z_mm,
                        PLAYER_RADIUS_MM,
                        true,
                    ) {
                        self.damage_prop(door_idx, damage * 2, yaw, false);
                        smashed += 1;
                    }
                    if s_idx == steps - 1 {
                        self.emit_vfx(
                            SimVfxKind::MeridianPierceCone,
                            self.player.x_mm + (fx * 1_250) / 10_000,
                            1_080,
                            self.player.z_mm + (fz * 1_250) / 10_000,
                            yaw,
                            3_600 + i32::from(charge_stage) * 600,
                            charge_stage,
                            empowered,
                            skill.color_rgb,
                            skill.hdr_rgb,
                        );
                    }
                    let (h, b) = self.apply_arc_damage(
                        self.player.x_mm,
                        self.player.z_mm,
                        yaw,
                        2_450,
                        32_767,
                        damage,
                        7_600,
                        48,
                        0,
                        0,
                        false,
                        axis,
                    );
                    hits += h;
                    smashed += b;
                }
                self.screen_shake_bps = self.screen_shake_bps.max(4_400);
            }
            DeliveryKind::SnareNet => {
                let id = self.alloc_id();
                self.projectiles.push(Projectile {
                    id,
                    kind: ProjectileKind::SnareNet,
                    x_mm: px + (fx * 850) / 10_000,
                    y_mm: 1_050,
                    z_mm: pz + (fz * 850) / 10_000,
                    vx_mm: (fx * 15_500) / 10_000,
                    vz_mm: (fz * 15_500) / 10_000,
                    yaw_u16: yaw,
                    damage,
                    ttl_ticks: 26,
                    charge_stage,
                    empowered,
                });
                self.screen_shake_bps = self.screen_shake_bps.max(1_600);
            }
            DeliveryKind::QiEmpower => {
                self.deck.empowered = true;
                self.player.qi_x10 = (self.player.qi_x10 + 320).min(self.player.max_qi_x10);
                self.emit_vfx(
                    SimVfxKind::QiEmpowerDome,
                    px,
                    120,
                    pz,
                    yaw,
                    radius,
                    charge_stage.max(1),
                    true,
                    skill.color_rgb,
                    skill.hdr_rgb,
                );
                self.add_decal(DecalKind::ThunderSeal, px, pz, 2_500, yaw);
                let (h, b) = self.apply_arc_damage(
                    px, pz, yaw, radius, 32_767, damage, 8_400, 20, 0, 0, false, axis,
                );
                hits += h;
                smashed += b;
                self.screen_shake_bps = self.screen_shake_bps.max(2_800);
            }
        }

        if hits > 0 || smashed >= 2 {
            self.hitstop_ticks = if charge_stage >= 2 || empowered { 4 } else { 2 };
            self.alert_witnesses(px, pz, 18_000, 120 * hits as i32);
        }
        let dc_prefix = if was_dc { "断招·" } else { "" };
        self.push_log(
            if hits > 0 || smashed > 0 {
                format!(
                    "{dc_prefix}{stage_tag}【{}】 命中 {hits} · 损毁 {smashed}",
                    skill.display_name
                )
            } else {
                format!("{dc_prefix}{stage_tag}【{}】", skill.display_name)
            },
            skill.color_rgb,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_arc_damage(
        &mut self,
        ox: i32,
        oz: i32,
        aim_yaw: u16,
        radius_mm: i32,
        arc_half_u16: u16,
        damage: i32,
        knock_speed: i32,
        stun: u16,
        chill: u16,
        burn: u16,
        fiery: bool,
        axis: ElemAxis,
    ) -> (usize, usize) {
        let t0_n = self.agents.tier0_count;
        filter_within_radius_sq(
            &self.agents.rel_x_mm[..t0_n],
            &self.agents.rel_z_mm[..t0_n],
            ox,
            oz,
            radius_mm + AGENT_RADIUS_MM,
            &mut self.query_scratch,
        );
        let candidates = std::mem::take(&mut self.query_scratch);
        let mut hits = 0usize;
        for &idx_u32 in &candidates {
            let i = idx_u32 as usize;
            if self.agents.ai_state[i] == AI_DEAD {
                continue;
            }
            let fac = Faction::from_u8(self.agents.faction[i]);
            let hostile_target = matches!(
                fac,
                Faction::BlackwindBandit | Faction::WildlingWolf | Faction::WildlingBoar
            ) || (fac == Faction::SixDoorsConstable
                && self.wanted_stars() >= 1);
            if !hostile_target {
                continue;
            }
            let dx = self.agents.rel_x_mm[i] - ox;
            let dz = self.agents.rel_z_mm[i] - oz;
            let ang = atan2_u16(dz, dx);
            if arc_half_u16 < 32_767 && angle_diff_u16(ang, aim_yaw).abs() > i32::from(arc_half_u16)
            {
                // Always catch enemies virtually touching the caster.
                if i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz) > 1_150 * 1_150 {
                    continue;
                }
            }
            self.damage_agent(i, damage, ang, knock_speed, stun, chill, burn, fiery, axis);
            hits += 1;
        }
        self.query_scratch = candidates;

        // Simultaneously shatter / chip every surrounding indoor or outdoor destructible object!
        let mut smashed = 0usize;
        for p_idx in 0..self.scene.props.len() {
            if self.scene.props[p_idx].is_destroyed
                || self.scene.props[p_idx].floor_level != self.player.floor_level
            {
                continue;
            }
            let px = self.scene.props[p_idx].x_mm;
            let pz = self.scene.props[p_idx].z_mm;
            let pr = self.scene.props[p_idx].kind.radius_mm();
            let dx = px - ox;
            let dz = pz - oz;
            let lim = i64::from(radius_mm + pr);
            let d2 = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
            if d2 > lim * lim {
                continue;
            }
            let ang = atan2_u16(dz, dx);
            if arc_half_u16 < 32_767
                && d2 > 1_200 * 1_200
                && angle_diff_u16(ang, aim_yaw).abs() > i32::from(arc_half_u16) + 2_200
            {
                continue;
            }
            if self.damage_prop(p_idx, damage, ang, fiery) {
                smashed += 1;
            }
        }
        self.try_open_nearby_chest(ox, oz, (radius_mm + 900).min(5_200));
        (hits, smashed)
    }

    #[allow(clippy::too_many_arguments)]
    fn damage_agent(
        &mut self,
        i: usize,
        damage: i32,
        dir_yaw: u16,
        knock_speed: i32,
        stun: u16,
        chill: u16,
        burn: u16,
        fiery: bool,
        axis: ElemAxis,
    ) {
        let ch = self.computed_stats.elem[axis as usize];
        let fac = Faction::from_u8(self.agents.faction[i]);
        let target_res = match (fac, axis) {
            (Faction::SixDoorsConstable, ElemAxis::Xuan) => 1_800,
            (Faction::BlackwindBandit, ElemAxis::Fire) => 1_200,
            (Faction::WildlingWolf, ElemAxis::Ice) => 1_600,
            _ => 800,
        };
        let elem_mult = ElemTriple::damage_multiplier_bps(ch.atk_bps, ch.shred_bps, target_res);
        let is_crit = self
            .rng
            .stream(RngStreamId::Battle)
            .chance_bps(self.computed_stats.crit_bps);
        let crit_mult = if is_crit { 135 } else { 100 };
        let mut final_damage = ((damage * elem_mult) / 10_000 * crit_mult) / 100;
        let mut reaction_kind: Option<DamagePopupKind> = None;

        let ax = self.agents.rel_x_mm[i];
        let az = self.agents.rel_z_mm[i];
        // Cross-element wuxia reactions reward delay-canceling lingering fields into complementary schools.
        if (axis == ElemAxis::Fire && self.agents.chill_ticks[i] > 0)
            || (axis == ElemAxis::Ice && self.agents.burn_ticks[i] > 0)
        {
            self.agents.chill_ticks[i] = 0;
            self.agents.burn_ticks[i] = 0;
            final_damage = (final_damage * 145) / 100;
            reaction_kind = Some(DamagePopupKind::Melt);
            self.reactions_triggered_total = self.reactions_triggered_total.saturating_add(1);
            self.grant_rage_bps(650);
            self.emit_audio(SimAudioKind::ElementalReaction, 0.0, 0.84);
            self.emit_vfx(
                SimVfxKind::MeltReactionBurst,
                ax,
                980,
                az,
                dir_yaw,
                2_900,
                2,
                true,
                [1.0, 0.56, 0.22],
                [5.4, 2.2, 0.48],
            );
            self.push_log("冰火相激 · 【融爆】", [1.0, 0.60, 0.26]);
        } else if axis == ElemAxis::Xuan && self.agents.chill_ticks[i] > 0 {
            self.agents.chill_ticks[i] /= 2;
            final_damage = (final_damage * 132) / 100;
            self.agents.posture[i] = (i32::from(self.agents.posture[i]) - 45).max(0) as i16;
            reaction_kind = Some(DamagePopupKind::Superconduct);
            self.reactions_triggered_total = self.reactions_triggered_total.saturating_add(1);
            self.grant_rage_bps(650);
            self.emit_audio(SimAudioKind::ElementalReaction, 0.0, 0.82);
            self.emit_vfx(
                SimVfxKind::SuperconductChain,
                ax,
                1_080,
                az,
                dir_yaw,
                3_200,
                2,
                true,
                [0.64, 0.78, 1.0],
                [3.4, 4.2, 7.6],
            );
            self.push_log("寒雷相鸣 · 【感电】破势", [0.68, 0.80, 1.0]);
        }
        final_damage = final_damage.max(1);

        let prev_posture = self.agents.posture[i];
        self.agents.hp[i] = (i32::from(self.agents.hp[i]) - final_damage).max(0) as i16;
        self.agents.posture[i] =
            (i32::from(self.agents.posture[i]) - final_damage / 2).max(0) as i16;
        let pop_kind = if let Some(rk) = reaction_kind {
            rk
        } else if prev_posture > 0 && self.agents.posture[i] == 0 {
            DamagePopupKind::Break
        } else if is_crit || final_damage >= 78 || fiery {
            DamagePopupKind::Crit
        } else {
            DamagePopupKind::Normal
        };
        self.emit_damage_popup(ax, 1_960, az, final_damage, pop_kind);
        self.agents.hit_flash[i] = 9;
        self.agents.vel_x_mm[i] = (cos_bps(dir_yaw) * knock_speed) / 10_000;
        self.agents.vel_z_mm[i] = (sin_bps(dir_yaw) * knock_speed) / 10_000;
        if stun > 0 {
            self.agents.stun_ticks[i] = self.agents.stun_ticks[i].max(stun);
            self.agents.ai_state[i] = AI_STUNNED;
        }
        if chill > 0 && reaction_kind != Some(DamagePopupKind::Melt) {
            self.agents.chill_ticks[i] = self.agents.chill_ticks[i].max(chill);
        }
        if burn > 0 && reaction_kind != Some(DamagePopupKind::Melt) {
            self.agents.burn_ticks[i] = self.agents.burn_ticks[i].max(burn);
        }
        self.player.combo_hits += 1;
        self.player.combo_timer = 210;
        self.player.fury_ramp_stacks = self.player.fury_ramp_stacks.saturating_add(1).min(8);
        self.player.fury_ramp_timer = 280;
        self.grant_rage_bps(310);
        if let Some((mname, mrank)) = self.hero_build.grant_combat_insight(axis, 14) {
            self.recompute_hero_stats();
            self.push_log(
                format!("心法突破 · 《{mname}》第{mrank}重"),
                [0.98, 0.86, 0.44],
            );
        }
        let pan = ((ax - self.player.x_mm) as f32 / 14_000.0).clamp(-1.0, 1.0);
        self.emit_audio(SimAudioKind::HitImpact, pan, 0.52);
        self.emit_vfx(
            SimVfxKind::HitSpark,
            ax,
            1_080,
            az,
            dir_yaw,
            if fiery { 1_150 } else { 880 },
            1,
            fiery,
            if fiery {
                [1.0, 0.48, 0.16]
            } else {
                [0.98, 0.90, 0.56]
            },
            if fiery {
                [8.0, 3.6, 1.0]
            } else {
                [6.8, 5.8, 2.8]
            },
        );
        if self.agents.hp[i] <= 0 {
            self.agents.ai_state[i] = AI_DEAD;
            self.agents.anim_state[i] = ANIM_DEAD;
            self.agents.vel_x_mm[i] /= 2;
            self.agents.vel_z_mm[i] /= 2;
            self.player.kills += 1;
            self.grant_rage_bps(820);
            if let Some((mname, mrank)) = self.hero_build.grant_combat_insight(axis, 36) {
                self.recompute_hero_stats();
                self.push_log(
                    format!("心法突破 · 《{mname}》第{mrank}重"),
                    [0.98, 0.86, 0.44],
                );
            }
            let is_boss = self.agents.cold.get(&(i as u32)).is_some_and(|c| c.is_boss);
            if is_boss {
                let hx = self.agents.home_x_mm[i];
                let hz = self.agents.home_z_mm[i];
                let is_fortress_court = (46_000..=80_000).contains(&hx) && hz < -42_000;
                let is_armory_wing = hx > 80_000 && hz < -42_000;
                let is_palace_court = (-80_000..=-44_000).contains(&hx) && hz < -42_000;
                let is_tomb_wing = hx < -80_000 && hz < -42_000;
                let is_outpost = hx < -22_000 && hz < -18_000 && !is_palace_court && !is_tomb_wing;
                if is_fortress_court
                    || is_armory_wing
                    || is_palace_court
                    || is_tomb_wing
                    || is_outpost
                {
                    self.raid_clears = self.raid_clears.saturating_add(1);
                }
                if is_fortress_court || is_palace_court {
                    let chest_pos = self.scene.chests.iter().find_map(|ch| {
                        let matches = ch.is_imperial
                            && ((is_fortress_court
                                && (46_000..=80_000).contains(&ch.x_mm)
                                && ch.z_mm < -42_000)
                                || (is_palace_court
                                    && (-80_000..=-44_000).contains(&ch.x_mm)
                                    && ch.z_mm < -42_000));
                        matches.then_some((ch.x_mm, ch.z_mm, ch.yaw_u16, ch.label_zh))
                    });
                    if let Some((cx, cz, cyaw, clabel)) = chest_pos {
                        self.emit_audio(SimAudioKind::ForgeChime, 0.0, 0.94);
                        self.emit_vfx(
                            SimVfxKind::CancelFlash,
                            cx,
                            920,
                            cz,
                            cyaw,
                            3_200,
                            2,
                            true,
                            [1.0, 0.86, 0.36],
                            [4.6, 3.2, 0.6],
                        );
                        self.push_log(
                            format!("【封印破碎】首领伏诛 · 「{clabel}」灵印已解！"),
                            [1.0, 0.86, 0.38],
                        );
                    }
                }
            }
            let loot_rng = self.rng.stream(RngStreamId::Loot);
            if let Some(drop) = self.hero_build.roll_enemy_loot(is_boss, loot_rng) {
                let (msg, col, is_treasure) = match drop {
                    LootDrop::Gear(it) => (
                        format!(
                            "拾获［{}］{} {}★",
                            it.rarity.label_zh(),
                            it.name_zh,
                            it.stars
                        ),
                        it.rarity.color_rgb(),
                        false,
                    ),
                    LootDrop::Gem(gem) => (
                        format!("拾获灵玉 · {}", gem.label_short()),
                        [0.44, 0.88, 0.96],
                        false,
                    ),
                    LootDrop::Treasure(tr) => (
                        format!("拾获奇珍［{}］{}", tr.rarity.label_zh(), tr.name_zh),
                        tr.rarity.color_rgb(),
                        true,
                    ),
                };
                if is_treasure {
                    self.recompute_hero_stats();
                }
                self.push_log(msg, col);
            }
            self.add_decal(DecalKind::InkSlash, ax, az, 1_150, dir_yaw);
        } else if Faction::from_u8(self.agents.faction[i]) == Faction::SixDoorsConstable {
            self.add_crime_heat(550);
        }
    }

    pub fn damage_prop(&mut self, prop_idx: usize, damage: i32, dir_yaw: u16, fiery: bool) -> bool {
        let p = &mut self.scene.props[prop_idx];
        if p.is_destroyed {
            return false;
        }
        // Interactive `玄宫火阵` subterranean ritual brazier puzzle inside `昭陵地宫 · 秘藏偏殿`:
        // striking any of the 4 interior braziers ignites its ritual seal instead of smashing it;
        // lighting all 4 shatters `玄宫护陵 · 石甲傀`'s stone armor & awards a mythic curio.
        if p.kind == PropKind::BronzeBrazier
            && let Some(slot) = TOMB_RITUAL_BRAZIERS
                .iter()
                .position(|&(bx, bz)| (p.x_mm - bx).abs() <= 400 && (p.z_mm - bz).abs() <= 400)
        {
            let px = p.x_mm;
            let pz = p.z_mm;
            p.hp = PropKind::BronzeBrazier.max_hp();
            p.hit_flash = 10;
            let bit = 1u8 << slot;
            if (self.tomb_braziers_lit & bit) == 0 {
                self.tomb_braziers_lit |= bit;
                let lit = self.tomb_braziers_lit.count_ones();
                self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.90);
                self.emit_vfx(
                    SimVfxKind::ChargeStageGlint,
                    px,
                    820,
                    pz,
                    dir_yaw,
                    1_900,
                    2,
                    true,
                    [1.0, 0.68, 0.24],
                    [5.4, 2.5, 0.45],
                );
                self.add_decal(DecalKind::ScorchMark, px, pz, 1_450, dir_yaw);
                if lit < 4 {
                    self.push_log(
                        format!("【玄宫火阵】燃灯 {lit}/4 · 石室地脉震动！"),
                        [1.0, 0.78, 0.34],
                    );
                } else {
                    self.complete_tomb_brazier_puzzle();
                }
            }
            return true;
        }
        p.hp = (i32::from(p.hp) - damage).max(0) as i16;
        p.hit_flash = 8;
        let kind = p.kind;
        let mat = kind.material();
        let px = p.x_mm;
        let py = p.y_mm;
        let pz = p.z_mm;
        let broke = p.hp <= 0;
        if broke {
            p.is_destroyed = true;
            if kind == PropKind::PowderKeg {
                self.pending_keg_blasts.push(PendingKegBlast {
                    x_mm: px,
                    z_mm: pz,
                    delay_ticks: 2,
                    chain_depth: 0,
                });
            }
            let pan = ((px - self.player.x_mm) as f32 / 14_000.0).clamp(-1.0, 1.0);
            self.audio_queue.push(SimAudioEvent {
                tick: self.tick,
                kind: SimAudioKind::PropBreak(mat),
                pan,
                gain: 0.44,
            });
            let count = match kind {
                PropKind::TeaTable
                | PropKind::ServingCounter
                | PropKind::InkScreen
                | PropKind::DoorLeaf => 14,
                PropKind::WineVat | PropKind::WeaponRack | PropKind::StallTable => 11,
                _ => 8,
            };
            let is_ember = fiery
                || matches!(
                    kind,
                    PropKind::BronzeBrazier | PropKind::HangingLantern | PropKind::StreetLantern
                );
            self.spawn_debris(px, py + 480, pz, mat, count, dir_yaw, is_ember);
            let puff_col = match mat {
                PropMaterial::Ceramic => [0.76, 0.52, 0.30],
                PropMaterial::Bamboo => [0.34, 0.72, 0.34],
                PropMaterial::IronBrazier => [1.0, 0.52, 0.18],
                PropMaterial::SilkLantern => [1.0, 0.36, 0.20],
                PropMaterial::PaperScreen => [0.86, 0.82, 0.72],
                _ => [0.68, 0.48, 0.28],
            };
            self.emit_vfx(
                SimVfxKind::PropShatterPuff,
                px,
                py + 520,
                pz,
                dir_yaw,
                kind.radius_mm() * 2 + 450,
                0,
                is_ember,
                puff_col,
                if is_ember {
                    [6.2, 2.8, 0.8]
                } else {
                    [1.4, 1.2, 0.9]
                },
            );
            match kind {
                PropKind::WineJar | PropKind::WineVat => {
                    self.add_decal(
                        DecalKind::WineSpill,
                        px,
                        pz,
                        if kind == PropKind::WineVat {
                            1_650
                        } else {
                            1_150
                        },
                        dir_yaw,
                    );
                }
                PropKind::BronzeBrazier | PropKind::PowderKeg => {
                    self.add_decal(DecalKind::ScorchMark, px, pz, 1_650, dir_yaw);
                }
                PropKind::InkScreen => {
                    self.add_decal(DecalKind::InkSlash, px, pz, 1_500, dir_yaw);
                }
                PropKind::TeaTable
                | PropKind::ServingCounter
                | PropKind::DoorLeaf
                | PropKind::StallTable => {
                    self.add_decal(DecalKind::WoodDust, px, pz, 1_350, dir_yaw);
                }
                _ => {}
            }
            // Also burst the adjacent paired double-door leaf open cleanly for wide doorway flow.
            if kind == PropKind::DoorLeaf {
                for other in 0..self.scene.props.len() {
                    if other != prop_idx
                        && !self.scene.props[other].is_destroyed
                        && self.scene.props[other].kind == PropKind::DoorLeaf
                        && (self.scene.props[other].x_mm - px).abs() < 2_800
                        && (self.scene.props[other].z_mm - pz).abs() < 900
                    {
                        self.damage_prop(other, 999, dir_yaw, fiery);
                    }
                }
            }
            // Drop any tabletop wine jars perched directly on a smashed tea table.
            if kind == PropKind::TeaTable {
                for other in 0..self.scene.props.len() {
                    if !self.scene.props[other].is_destroyed
                        && self.scene.props[other].y_mm > 500
                        && (self.scene.props[other].x_mm - px).abs() < 900
                        && (self.scene.props[other].z_mm - pz).abs() < 900
                    {
                        self.damage_prop(other, 999, dir_yaw, fiery);
                    }
                }
            }
            let heat = kind.crime_heat_on_break();
            if heat > 0 {
                self.alert_witnesses(px, pz, 16_000, heat);
            }
        } else {
            self.spawn_debris(px, py + 520, pz, mat, 3, dir_yaw, fiery);
        }
        broke
    }

    fn complete_tomb_brazier_puzzle(&mut self) {
        self.emit_audio(SimAudioKind::UltimateRelease, 0.0, 0.92);
        let boss_opt = self.agents.cold.iter().find_map(|(&idx_u32, c)| {
            let i = idx_u32 as usize;
            (c.is_boss
                && i < self.agents.tier0_count
                && self.agents.ai_state[i] != AI_DEAD
                && self.agents.home_x_mm[i] < -80_000
                && self.agents.home_z_mm[i] < -42_000)
                .then_some(i)
        });
        if let Some(bi) = boss_opt {
            let bx = self.agents.rel_x_mm[bi];
            let bz = self.agents.rel_z_mm[bi];
            self.agents.posture[bi] = 0;
            self.agents.stun_ticks[bi] = self.agents.stun_ticks[bi].max(80);
            self.agents.ai_state[bi] = AI_STUNNED;
            self.damage_agent(bi, 110, 0, 4_200, 80, 0, 200, true, ElemAxis::Fire);
            self.emit_vfx(
                SimVfxKind::DeflectRing,
                bx,
                1_080,
                bz,
                0,
                3_200,
                2,
                true,
                [1.0, 0.84, 0.34],
                [6.4, 4.6, 0.95],
            );
        }
        self.hero_build.copper_wen = self.hero_build.copper_wen.saturating_add(880);
        if self.hero_build.treasures.len() < 36 {
            self.hero_build.treasures.push(TreasureRelic {
                name_zh: "昭陵金缕玉匣印",
                provenance_zh: "昭陵地宫",
                rarity: ItemRarity::Mythic,
                value_wen: 5_800,
            });
        }
        self.recompute_hero_stats();
        self.push_log(
            "【玄宫火阵大成】石傀护甲崩碎 · 获传世奇珍「昭陵金缕玉匣印」！",
            [1.0, 0.84, 0.36],
        );
    }

    fn add_crime_heat(&mut self, delta: i32) {
        let prev = self.wanted_stars();
        self.crime_heat_bps = (self.crime_heat_bps + delta).clamp(0, 10_000);
        let now = self.wanted_stars();
        if now > prev {
            self.push_log(
                format!("六扇门通缉热度升至 {now} 级！捕快正赶往事发地"),
                [0.98, 0.38, 0.34],
            );
        }
    }

    fn alert_witnesses(&mut self, ox: i32, oz: i32, radius_mm: i32, heat_delta: i32) {
        let mut saw = false;
        let t0 = self.agents.tier0_count;
        let r2 = i64::from(radius_mm) * i64::from(radius_mm);
        for i in 0..t0 {
            if self.agents.ai_state[i] == AI_DEAD {
                continue;
            }
            let dx = i64::from(self.agents.rel_x_mm[i] - ox);
            let dz = i64::from(self.agents.rel_z_mm[i] - oz);
            if dx * dx + dz * dz > r2 {
                continue;
            }
            match Faction::from_u8(self.agents.faction[i]) {
                Faction::Civilian
                | Faction::Merchant
                | Faction::Scholar
                | Faction::Monk
                | Faction::WildlingDeer => {
                    self.agents.ai_state[i] = AI_FLEE;
                    self.agents.morale[i] = self.agents.morale[i].saturating_sub(45);
                    if fac_is_human(self.agents.faction[i]) {
                        saw = true;
                    }
                }
                Faction::SixDoorsConstable => {
                    saw = true;
                }
                Faction::BlackwindBandit | Faction::WildlingWolf | Faction::WildlingBoar => {
                    if self.agents.ai_state[i] == AI_IDLE {
                        self.agents.ai_state[i] = AI_CHASE;
                    }
                }
                Faction::Player => {}
            }
        }
        if saw && heat_delta > 0 {
            self.add_crime_heat(heat_delta);
        }
    }

    fn step_projectiles(&mut self) {
        let mut proj = std::mem::take(&mut self.projectiles);
        let mut keep = Vec::with_capacity(proj.len());
        for mut p in proj.drain(..) {
            if p.ttl_ticks == 0 {
                if p.kind == ProjectileKind::SnareNet {
                    self.detonate_snare_net(
                        p.x_mm,
                        p.z_mm,
                        p.yaw_u16,
                        p.damage,
                        p.charge_stage,
                        p.empowered,
                    );
                }
                continue;
            }
            p.ttl_ticks -= 1;
            p.x_mm += (p.vx_mm * DT_60HZ_Q16) >> 16;
            p.z_mm += (p.vz_mm * DT_60HZ_Q16) >> 16;

            if self.scene.point_hits_wall(p.x_mm, p.z_mm) {
                if p.kind == ProjectileKind::SnareNet {
                    self.detonate_snare_net(
                        p.x_mm,
                        p.z_mm,
                        p.yaw_u16,
                        p.damage,
                        p.charge_stage,
                        p.empowered,
                    );
                } else {
                    self.emit_vfx(
                        SimVfxKind::HitSpark,
                        p.x_mm,
                        p.y_mm,
                        p.z_mm,
                        p.yaw_u16,
                        520,
                        0,
                        false,
                        [0.9, 0.95, 1.0],
                        [4.5, 5.2, 6.2],
                    );
                }
                continue;
            }

            let mut consumed = false;
            // Agent hit via spatial grid
            let mut hit_agent = None;
            self.agents.spatial.query_rect(p.x_mm, p.z_mm, 620, |idx| {
                if hit_agent.is_some() {
                    return;
                }
                let i = idx as usize;
                let fac = Faction::from_u8(self.agents.faction[i]);
                let valid = matches!(
                    fac,
                    Faction::BlackwindBandit | Faction::WildlingWolf | Faction::WildlingBoar
                ) || (fac == Faction::SixDoorsConstable && self.wanted_stars() >= 1);
                if !valid || self.agents.ai_state[i] == AI_DEAD {
                    return;
                }
                let dx = self.agents.rel_x_mm[i] - p.x_mm;
                let dz = self.agents.rel_z_mm[i] - p.z_mm;
                if dx * dx + dz * dz <= 620 * 620 {
                    hit_agent = Some(i);
                }
            });
            if let Some(ai) = hit_agent {
                match p.kind {
                    ProjectileKind::ThrowingKnife => {
                        self.damage_agent(
                            ai,
                            p.damage,
                            p.yaw_u16,
                            2_800,
                            0,
                            0,
                            0,
                            false,
                            ElemAxis::Poison,
                        );
                        consumed = true;
                    }
                    ProjectileKind::SnareNet => {
                        self.detonate_snare_net(
                            p.x_mm,
                            p.z_mm,
                            p.yaw_u16,
                            p.damage,
                            p.charge_stage,
                            p.empowered,
                        );
                        consumed = true;
                    }
                    ProjectileKind::LiumaiWave => {
                        // Piercing high-speed meridian crescent blade!
                        self.damage_agent(
                            ai,
                            p.damage,
                            p.yaw_u16,
                            2_400,
                            6,
                            0,
                            0,
                            false,
                            ElemAxis::Xuan,
                        );
                        self.emit_vfx(
                            SimVfxKind::HitSpark,
                            p.x_mm,
                            p.y_mm,
                            p.z_mm,
                            p.yaw_u16,
                            720,
                            1,
                            true,
                            [0.28, 0.90, 1.0],
                            [1.8, 5.2, 6.4],
                        );
                        // Pierces through targets cleanly (consumed only after brief range cap)
                        p.ttl_ticks = p.ttl_ticks.saturating_sub(8);
                    }
                }
            }
            if !consumed
                && matches!(
                    p.kind,
                    ProjectileKind::ThrowingKnife | ProjectileKind::LiumaiWave
                )
            {
                for pi in 0..self.scene.props.len() {
                    let prop = &self.scene.props[pi];
                    if prop.is_destroyed {
                        continue;
                    }
                    let r = prop.kind.radius_mm() + 240;
                    let dx = prop.x_mm - p.x_mm;
                    let dz = prop.z_mm - p.z_mm;
                    if dx * dx + dz * dz <= r * r {
                        self.damage_prop(pi, p.damage, p.yaw_u16, false);
                        if p.kind == ProjectileKind::ThrowingKnife {
                            consumed = true;
                        }
                        break;
                    }
                }
            }
            if !consumed {
                keep.push(p);
            }
        }
        self.projectiles = keep;
    }

    fn detonate_snare_net(&mut self, x: i32, z: i32, yaw: u16, damage: i32, stage: u8, emp: bool) {
        let radius = 3_400 + i32::from(stage) * 550 + if emp { 850 } else { 0 };
        self.emit_vfx(
            SimVfxKind::SnareNetBurst,
            x,
            260,
            z,
            yaw,
            radius,
            stage,
            emp,
            [0.92, 0.74, 0.34],
            [5.0, 3.8, 1.3],
        );
        self.add_decal(DecalKind::SnareWeb, x, z, (radius * 84) / 100, yaw);
        let t0 = self.agents.tier0_count;
        filter_within_radius_sq(
            &self.agents.rel_x_mm[..t0],
            &self.agents.rel_z_mm[..t0],
            x,
            z,
            radius,
            &mut self.query_scratch,
        );
        let caught = std::mem::take(&mut self.query_scratch);
        for &idx in &caught {
            let i = idx as usize;
            let fac = Faction::from_u8(self.agents.faction[i]);
            if self.agents.ai_state[i] != AI_DEAD
                && matches!(fac, Faction::BlackwindBandit | Faction::SixDoorsConstable)
            {
                self.agents.snare_ticks[i] = 200;
                self.damage_agent(i, damage, yaw, 900, 28, 0, 0, false, ElemAxis::Poison);
            }
        }
        self.query_scratch = caught;
    }

    fn step_tier0_agents(&mut self) {
        let t0 = self.agents.tier0_count;
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let wanted = self.wanted_stars();

        let mut incoming_hits = 0i32;
        let mut deflected = false;

        for i in 0..t0 {
            if self.agents.ai_state[i] == AI_DEAD {
                self.agents.vel_x_mm[i] = (self.agents.vel_x_mm[i] * 78) / 100;
                self.agents.vel_z_mm[i] = (self.agents.vel_z_mm[i] * 78) / 100;
                continue;
            }
            self.agents.hit_flash[i] = self.agents.hit_flash[i].saturating_sub(1);
            self.agents.attack_cd[i] = self.agents.attack_cd[i].saturating_sub(1);
            self.agents.chill_ticks[i] = self.agents.chill_ticks[i].saturating_sub(1);
            self.agents.snare_ticks[i] = self.agents.snare_ticks[i].saturating_sub(1);
            if self.agents.burn_ticks[i] > 0 {
                self.agents.burn_ticks[i] -= 1;
                if self.agents.burn_ticks[i].is_multiple_of(30) {
                    self.agents.hp[i] = self.agents.hp[i].saturating_sub(6);
                    self.agents.hit_flash[i] = 4;
                    if self.agents.hp[i] <= 0 {
                        self.agents.ai_state[i] = AI_DEAD;
                        self.agents.anim_state[i] = ANIM_DEAD;
                        self.player.kills += 1;
                        continue;
                    }
                }
            }

            if self.agents.stun_ticks[i] > 0 {
                self.agents.stun_ticks[i] -= 1;
                self.agents.vel_x_mm[i] = (self.agents.vel_x_mm[i] * 80) / 100;
                self.agents.vel_z_mm[i] = (self.agents.vel_z_mm[i] * 80) / 100;
                self.agents.anim_state[i] = ANIM_IDLE;
                if self.agents.stun_ticks[i] == 0 {
                    self.agents.ai_state[i] = AI_CHASE;
                }
                continue;
            }

            let ax = self.agents.rel_x_mm[i];
            let az = self.agents.rel_z_mm[i];
            let dxp = px - ax;
            let dzp = pz - az;
            let d2p = i64::from(dxp) * i64::from(dxp) + i64::from(dzp) * i64::from(dzp);
            let fac = Faction::from_u8(self.agents.faction[i]);
            let is_hostile = matches!(
                fac,
                Faction::BlackwindBandit | Faction::WildlingWolf | Faction::WildlingBoar
            ) || (fac == Faction::SixDoorsConstable && wanted >= 1);
            let speed_scale = if self.agents.snare_ticks[i] > 0 {
                12
            } else if self.agents.chill_ticks[i] > 0 {
                52
            } else {
                100
            };

            let mut desire_vx = 0i32;
            let mut desire_vz = 0i32;

            if is_hostile {
                let is_boss = fac == Faction::BlackwindBandit
                    && self.agents.cold.get(&(i as u32)).is_some_and(|c| c.is_boss);
                let aggro_r: i64 = match fac {
                    Faction::SixDoorsConstable => 26_000,
                    Faction::WildlingWolf => 14_500,
                    Faction::WildlingBoar => 8_200,
                    _ if is_boss => 15_000,
                    _ => 11_800,
                };
                if d2p < aggro_r * aggro_r {
                    let yaw_to_p = atan2_u16(dzp, dxp);
                    let casting_tg = is_boss
                        && self
                            .boss_telegraphs
                            .iter()
                            .any(|t| t.caster_idx == i as u32);
                    if !casting_tg {
                        self.agents.yaw_u16[i] = yaw_to_p;
                    }
                    if casting_tg {
                        // Commit heading and plant stance while telegraph danger ring charges
                        self.agents.anim_state[i] = ANIM_ATTACK;
                        self.agents.anim_phase[i] = self.agents.anim_phase[i].wrapping_add(1_100);
                    } else if is_boss
                        && self.agents.attack_cd[i] == 0
                        && self.agents.attack_windup[i] == 0
                        && d2p < 7_800 * 7_800
                        && self.boss_telegraphs.len() < MAX_BOSS_TELEGRAPHS
                    {
                        let enraged =
                            i32::from(self.agents.hp[i]) * 2 <= i32::from(self.agents.max_hp[i]);
                        let hx = self.agents.home_x_mm[i];
                        let hz = self.agents.home_z_mm[i];
                        let is_fortress = hx > 46_000 && hz < -42_000;
                        let is_palace = hx < -44_000 && hz < -42_000;
                        let is_outpost = hx < -22_000 && hz < -22_000;
                        let street_opening_grace = self.agents.tier0_count >= 500
                            || (!is_fortress
                                && !is_palace
                                && !is_outpost
                                && self.player.active_building.is_none()
                                && self.agents.hp[i] >= self.agents.max_hp[i]
                                && self.tick < 60);
                        if !street_opening_grace {
                            let (shape, radius_mm, windup_ticks, damage, title_zh) = if is_fortress
                            {
                                if enraged && !self.boss_telegraphs_fired.is_multiple_of(2) {
                                    (BossTelegraphShape::Circle, 5_700, 34u16, 30, "震山烈焰环")
                                } else {
                                    (
                                        BossTelegraphShape::Cone {
                                            half_arc_u16: 8_400,
                                        },
                                        5_400,
                                        if enraged { 34 } else { 42 },
                                        if enraged { 28 } else { 22 },
                                        "裂地猛虎斩",
                                    )
                                }
                            } else if is_palace {
                                (
                                    BossTelegraphShape::Circle,
                                    if enraged { 6_400 } else { 5_500 },
                                    if enraged { 34 } else { 44 },
                                    if enraged { 32 } else { 24 },
                                    if enraged {
                                        "幽冥裂魂阵"
                                    } else {
                                        "玄阴九幽阵"
                                    },
                                )
                            } else {
                                (
                                    BossTelegraphShape::Cone {
                                        half_arc_u16: 6_400,
                                    },
                                    4_700,
                                    if enraged { 34 } else { 40 },
                                    if enraged { 24 } else { 18 },
                                    "断风破军斩",
                                )
                            };
                            let tg_id = self.alloc_id();
                            self.boss_telegraphs.push(SimBossTelegraph {
                                id: tg_id,
                                caster_idx: i as u32,
                                shape,
                                x_mm: ax,
                                z_mm: az,
                                yaw_u16: yaw_to_p,
                                radius_mm,
                                age_ticks: 0,
                                windup_ticks,
                                damage,
                                enraged,
                                is_palace,
                                is_fortress,
                                title_zh,
                            });
                            self.agents.attack_cd[i] = if enraged { 96 } else { 132 };
                            self.agents.ai_state[i] = AI_ATTACK;
                            self.agents.anim_state[i] = ANIM_ATTACK;
                            self.boss_telegraphs_fired = self.boss_telegraphs_fired.wrapping_add(1);
                        }
                    } else if self.agents.attack_windup[i] > 0 {
                        self.agents.attack_windup[i] -= 1;
                        self.agents.anim_state[i] = ANIM_ATTACK;
                        if self.agents.attack_windup[i] == 0
                            && d2p < 2_250 * 2_250
                            && self.player.dash_ticks == 0
                            && self.player.ultimate_iframe_ticks == 0
                        {
                            if self.player.guard_ticks > 0 && self.player.guard_ticks <= 14 {
                                deflected = true;
                                self.agents.stun_ticks[i] = 45;
                                self.agents.vel_x_mm[i] = -(cos_bps(yaw_to_p) * 7_500) / 10_000;
                                self.agents.vel_z_mm[i] = -(sin_bps(yaw_to_p) * 7_500) / 10_000;
                            } else if self.player.guard_ticks > 0
                                || self.player.super_armor_ticks > 0
                            {
                                incoming_hits += 4;
                            } else {
                                incoming_hits += 10;
                            }
                        }
                    } else if d2p < 1_850 * 1_850 {
                        if self.agents.attack_cd[i] == 0 {
                            self.agents.attack_windup[i] = 16;
                            self.agents.attack_cd[i] = 74;
                            self.agents.ai_state[i] = AI_ATTACK;
                            self.agents.anim_state[i] = ANIM_ATTACK;
                        } else {
                            self.agents.anim_state[i] = ANIM_IDLE;
                        }
                    } else {
                        let spd = match fac {
                            Faction::WildlingWolf => 5_100,
                            Faction::WildlingBoar => 4_600,
                            Faction::SixDoorsConstable => 4_200,
                            _ => 3_450,
                        };
                        let s = (spd * speed_scale) / 100;
                        desire_vx = (cos_bps(yaw_to_p) * s) / 10_000;
                        desire_vz = (sin_bps(yaw_to_p) * s) / 10_000;
                        self.agents.ai_state[i] = AI_CHASE;
                        self.agents.anim_state[i] = ANIM_RUN;
                        self.agents.anim_phase[i] = self.agents.anim_phase[i].wrapping_add(1_550);
                    }
                } else if matches!(fac, Faction::WildlingWolf | Faction::WildlingBoar) {
                    // Wildlings roam naturally around their forest/terrace lair when unprovoked.
                    let cycle = ((self.tick / 140) + (self.agents.seed_id[i] & 0x1F)) as u16;
                    let ang = cycle.wrapping_mul(9_421);
                    let tx = self.agents.home_x_mm[i] + (cos_bps(ang) * 5_800) / 10_000;
                    let tz = self.agents.home_z_mm[i] + (sin_bps(ang) * 4_600) / 10_000;
                    let gx = tx - ax;
                    let gz = tz - az;
                    if gx.abs() + gz.abs() > 600 {
                        let yaw = atan2_u16(gz, gx);
                        self.agents.yaw_u16[i] = yaw;
                        desire_vx = (cos_bps(yaw) * 1_900) / 10_000;
                        desire_vz = (sin_bps(yaw) * 1_900) / 10_000;
                        self.agents.anim_state[i] = ANIM_WALK;
                        self.agents.anim_phase[i] = self.agents.anim_phase[i].wrapping_add(1_100);
                    }
                } else {
                    self.agents.anim_state[i] = ANIM_IDLE;
                    self.agents.anim_phase[i] = self.agents.anim_phase[i].wrapping_add(360);
                }
            } else if self.agents.ai_state[i] == AI_FLEE {
                if d2p < 24_000 * 24_000 {
                    let away = atan2_u16(-dzp, -dxp);
                    self.agents.yaw_u16[i] = away;
                    desire_vx = (cos_bps(away) * 4_100) / 10_000;
                    desire_vz = (sin_bps(away) * 4_100) / 10_000;
                    self.agents.anim_state[i] = ANIM_RUN;
                    self.agents.anim_phase[i] = self.agents.anim_phase[i].wrapping_add(1_900);
                } else {
                    self.agents.ai_state[i] = AI_PATROL;
                }
            } else if let Some(slot) = self.supply_porters.iter_mut().find(|(idx, _)| *idx == i) {
                // Policy-compliant grain/herb porter shuttling farm <-> Hongqiao <-> piers <-> Artisan Lane
                let (tx, tz) = SUPPLY_LOOP[slot.1 as usize];
                let gx = tx - ax;
                let gz = tz - az;
                if gx.abs() + gz.abs() < 1_450 {
                    slot.1 = ((slot.1 as usize + 1) % SUPPLY_LOOP.len()) as u8;
                } else {
                    let yaw = atan2_u16(gz, gx);
                    self.agents.yaw_u16[i] = yaw;
                    desire_vx = (cos_bps(yaw) * 1_950) / 10_000;
                    desire_vz = (sin_bps(yaw) * 1_950) / 10_000;
                    self.agents.anim_state[i] = ANIM_WALK;
                    self.agents.anim_phase[i] = self.agents.anim_phase[i].wrapping_add(980);
                }
            } else {
                // M14 24-hour deterministic Song citizen daily routine schedules (0 extra SoA bytes!):
                // Shift peaceful wander anchor smoothly across morning stalls, noon tavern plaza,
                // sunset canal/garden promenade, and night constable patrol vs home-eaves rest.
                let base_hx = self.agents.home_x_mm[i];
                let base_hz = self.agents.home_z_mm[i];
                let (shift_x, shift_z, span_x, span_z) = match (fac, self.solar_hour_bps) {
                    (Faction::SixDoorsConstable, 7_800..=10_000) => (0, 2_400, 6_400, 3_600),
                    (Faction::Merchant, 0..=3_800) => (0, 600, 2_200, 1_400),
                    (Faction::Civilian, 3_000..=5_400) if (-20_000..=24_000).contains(&base_hx) => {
                        ((-4_200 - base_hx) / 4, (2_800 - base_hz) / 4, 4_200, 2_400)
                    }
                    (Faction::Scholar, 4_800..=7_799) if base_hz > 18_000 => {
                        ((19_500 - base_hx) / 4, (33_000 - base_hz) / 4, 4_600, 2_800)
                    }
                    (_, 7_800..=10_000) => (0, 0, 1_800, 1_200),
                    _ => (0, 0, 4_600, 2_400),
                };
                let cycle = ((self.tick / 150) + (self.agents.seed_id[i] & 0x1F)) as u16;
                let ang = cycle.wrapping_mul(11_213);
                let tx = base_hx + shift_x + (cos_bps(ang) * span_x) / 10_000;
                let tz = base_hz + shift_z + (sin_bps(ang) * span_z) / 10_000;
                let gx = tx - ax;
                let gz = tz - az;
                if gx.abs() + gz.abs() > 500 {
                    let yaw = atan2_u16(gz, gx);
                    self.agents.yaw_u16[i] = yaw;
                    desire_vx = (cos_bps(yaw) * 1_450) / 10_000;
                    desire_vz = (sin_bps(yaw) * 1_450) / 10_000;
                    self.agents.anim_state[i] = ANIM_WALK;
                    self.agents.anim_phase[i] = self.agents.anim_phase[i].wrapping_add(740);
                } else {
                    self.agents.anim_state[i] = ANIM_IDLE;
                    self.agents.anim_phase[i] = self.agents.anim_phase[i].wrapping_add(340);
                }
            }

            // O(1) local crowd separation using generation-stamped spatial hash (zero O(N²) scan!).
            let mut sep_x = 0i32;
            let mut sep_z = 0i32;
            let mut neighbors = 0u8;
            self.agents.spatial.query_rect(ax, az, 920, |other_u32| {
                let o = other_u32 as usize;
                if o == i || neighbors >= 5 {
                    return;
                }
                let sx = ax - self.agents.rel_x_mm[o];
                let sz = az - self.agents.rel_z_mm[o];
                let d2 = sx * sx + sz * sz;
                if d2 > 0 && d2 < 840 * 840 {
                    sep_x += sx * 3;
                    sep_z += sz * 3;
                    neighbors += 1;
                }
            });

            self.agents.vel_x_mm[i] =
                (self.agents.vel_x_mm[i] * 72 + (desire_vx + sep_x) * 28) / 100;
            self.agents.vel_z_mm[i] =
                (self.agents.vel_z_mm[i] * 72 + (desire_vz + sep_z) * 28) / 100;
        }

        // Batch AVX2 + inline-asm velocity integration across all active Tier 0 agents.
        integrate_positions_q16(
            &mut self.agents.rel_x_mm[..t0],
            &mut self.agents.rel_z_mm[..t0],
            &self.agents.vel_x_mm[..t0],
            &self.agents.vel_z_mm[..t0],
            DT_60HZ_Q16,
        );

        for i in 0..t0 {
            if self.agents.ai_state[i] != AI_DEAD {
                let mut x = self.agents.rel_x_mm[i];
                let mut z = self.agents.rel_z_mm[i];
                self.scene
                    .resolve_circle_collision(&mut x, &mut z, AGENT_RADIUS_MM, false);
                self.agents.rel_x_mm[i] = x;
                self.agents.rel_z_mm[i] = z;
            }
        }
        self.agents.rebuild_tier0_spatial();
        let (tg_dmg, tg_deflected) = self.tick_boss_telegraphs();
        incoming_hits += tg_dmg;
        deflected |= tg_deflected;

        if deflected {
            self.player.qi_x10 = (self.player.qi_x10 + 180).min(self.player.max_qi_x10);
            self.grant_rage_bps(1_800);
            self.hitstop_ticks = 4;
            self.emit_audio(SimAudioKind::Deflect, 0.0, 0.88);
            self.emit_damage_popup(
                self.player.x_mm,
                2_080,
                self.player.z_mm,
                0,
                DamagePopupKind::Deflect,
            );
            self.emit_vfx(
                SimVfxKind::DeflectRing,
                self.player.x_mm,
                1_100,
                self.player.z_mm,
                self.player.yaw_u16,
                2_100,
                2,
                true,
                [1.0, 0.90, 0.42],
                [8.2, 6.8, 2.2],
            );
            self.push_log("护体弹反成功！敌势受挫 · 内力恢复", [1.0, 0.88, 0.38]);
        }
        if incoming_hits > 0 {
            // Keep player alive at minimum 60 HP only if lethal burst hits? No—clamp cleanly to 18 in demo resilience or allow normal HP drop (420 HP easily absorbs demo hits).
            self.player.hp = (self.player.hp - incoming_hits).max(40);
            self.player.hit_flash = 7;
            self.screen_shake_bps = self.screen_shake_bps.max(2_200);
        }
    }

    fn tick_boss_telegraphs(&mut self) -> (i32, bool) {
        if self.boss_telegraphs.is_empty() {
            return (0, false);
        }
        let mut ready = Vec::new();
        let mut i = 0;
        while i < self.boss_telegraphs.len() {
            let c = self.boss_telegraphs[i].caster_idx as usize;
            if c >= self.agents.tier0_count
                || self.agents.ai_state[c] == AI_DEAD
                || self.agents.stun_ticks[c] > 0
            {
                self.boss_telegraphs.swap_remove(i);
                continue;
            }
            self.boss_telegraphs[i].age_ticks = self.boss_telegraphs[i].age_ticks.saturating_add(1);
            if self.boss_telegraphs[i].age_ticks >= self.boss_telegraphs[i].windup_ticks {
                ready.push(self.boss_telegraphs.swap_remove(i));
            } else {
                i += 1;
            }
        }
        let mut total_dmg = 0i32;
        let mut any_deflect = false;
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        for tg in ready {
            if tg.is_fortress {
                self.emit_vfx(
                    SimVfxKind::FireMeteorLotus,
                    tg.x_mm,
                    120,
                    tg.z_mm,
                    tg.yaw_u16,
                    tg.radius_mm,
                    if tg.enraged { 2 } else { 1 },
                    tg.enraged,
                    [1.0, 0.36, 0.08],
                    [5.6, 1.85, 0.24],
                );
                self.add_decal(
                    DecalKind::ScorchMark,
                    tg.x_mm,
                    tg.z_mm,
                    tg.radius_mm * 78 / 100,
                    tg.yaw_u16,
                );
                self.emit_audio(SimAudioKind::ElementalReaction, 0.0, 0.92);
            } else if tg.is_palace {
                self.emit_vfx(
                    SimVfxKind::FrostSpikeFan,
                    tg.x_mm,
                    120,
                    tg.z_mm,
                    tg.yaw_u16,
                    tg.radius_mm,
                    if tg.enraged { 2 } else { 1 },
                    tg.enraged,
                    [0.20, 0.88, 0.84],
                    [0.45, 3.2, 3.1],
                );
                self.emit_vfx(
                    SimVfxKind::SuperconductChain,
                    tg.x_mm,
                    480,
                    tg.z_mm,
                    tg.yaw_u16,
                    tg.radius_mm,
                    2,
                    tg.enraged,
                    [0.32, 0.96, 0.88],
                    [0.72, 3.8, 3.6],
                );
                self.add_decal(
                    DecalKind::FrostCrust,
                    tg.x_mm,
                    tg.z_mm,
                    tg.radius_mm * 82 / 100,
                    tg.yaw_u16,
                );
                self.emit_audio(SimAudioKind::ElementalReaction, 0.0, 0.92);
            } else {
                self.emit_vfx(
                    SimVfxKind::BladeArcWave,
                    tg.x_mm,
                    1_020,
                    tg.z_mm,
                    tg.yaw_u16,
                    tg.radius_mm,
                    if tg.enraged { 2 } else { 1 },
                    tg.enraged,
                    [0.98, 0.26, 0.16],
                    [4.8, 0.88, 0.32],
                );
                self.add_decal(
                    DecalKind::InkSlash,
                    tg.x_mm,
                    tg.z_mm,
                    tg.radius_mm * 70 / 100,
                    tg.yaw_u16,
                );
                self.emit_audio(SimAudioKind::HitImpact, 0.0, 0.86);
            }
            self.screen_shake_bps =
                self.screen_shake_bps
                    .max(if tg.enraged { 4_200 } else { 2_900 });

            let dx = px - tg.x_mm;
            let dz = pz - tg.z_mm;
            let d2 = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
            let r2 = i64::from(tg.radius_mm) * i64::from(tg.radius_mm);
            if d2 > r2 {
                continue;
            }
            let in_arc = match tg.shape {
                BossTelegraphShape::Circle => true,
                BossTelegraphShape::Cone { half_arc_u16 } => {
                    if d2 < 900 * 900 {
                        true
                    } else {
                        let yaw_to_p = atan2_u16(dz, dx);
                        let delta = i32::from(yaw_to_p.wrapping_sub(tg.yaw_u16) as i16).abs();
                        delta <= i32::from(half_arc_u16)
                    }
                }
            };
            if !in_arc || self.player.dash_ticks > 0 || self.player.ultimate_iframe_ticks > 0 {
                continue;
            }
            if self.player.guard_ticks > 0 && self.player.guard_ticks <= 16 {
                any_deflect = true;
                self.boss_telegraphs_deflected = self.boss_telegraphs_deflected.wrapping_add(1);
                let c = tg.caster_idx as usize;
                if c < self.agents.tier0_count {
                    self.agents.stun_ticks[c] = 68;
                    self.agents.posture[c] = (self.agents.posture[c] - 65).max(0);
                    self.agents.vel_x_mm[c] = -(cos_bps(tg.yaw_u16) * 8_200) / 10_000;
                    self.agents.vel_z_mm[c] = -(sin_bps(tg.yaw_u16) * 8_200) / 10_000;
                }
                self.push_log(
                    format!("【破招化解】弹返「{}」· 强敌失衡硬直！", tg.title_zh),
                    [1.0, 0.86, 0.36],
                );
            } else if self.player.guard_ticks > 0 || self.player.super_armor_ticks > 0 {
                total_dmg += (tg.damage * 35) / 100;
            } else {
                total_dmg += tg.damage;
            }
        }
        (total_dmg, any_deflect)
    }

    #[allow(clippy::too_many_arguments)]
    fn spawn_debris(
        &mut self,
        x_mm: i32,
        y_mm: i32,
        z_mm: i32,
        material: PropMaterial,
        count: usize,
        dir_yaw: u16,
        is_ember: bool,
    ) {
        let s = self.rng.stream(RngStreamId::Battle);
        for _ in 0..count {
            let spread = s.range_i32(-22_000, 22_000) as i16 as u16;
            let yaw = dir_yaw.wrapping_add(spread);
            let hspd = s.range_i32(2_400, 8_600);
            let vy = if is_ember {
                s.range_i32(4_200, 9_800)
            } else {
                s.range_i32(2_800, 7_200)
            };
            let slot = &mut self.debris[self.debris_cursor];
            self.debris_cursor = (self.debris_cursor + 1) % MAX_DEBRIS;
            *slot = DebrisChunk {
                active: true,
                material,
                x_mm: x_mm + s.range_i32(-240, 240),
                y_mm: y_mm + s.range_i32(-80, 320),
                z_mm: z_mm + s.range_i32(-240, 240),
                vx_mm: (cos_bps(yaw) * hspd) / 10_000,
                vy_mm: vy,
                vz_mm: (sin_bps(yaw) * hspd) / 10_000,
                yaw_u16: (s.next_u32() & 0xFFFF) as u16,
                pitch_u16: (s.next_u32() & 0xFFFF) as u16,
                spin: s.range_i32(-2_600, 2_600) as i16,
                scale_mm: if is_ember {
                    s.range_i32(75, 165) as i16
                } else {
                    s.range_i32(115, 290) as i16
                },
                age_ticks: 0,
                is_ember,
            };
        }
    }

    fn step_debris(&mut self) {
        for d in &mut self.debris {
            if !d.active {
                continue;
            }
            d.age_ticks += 1;
            if (d.is_ember && d.age_ticks > 68) || d.age_ticks > 1_600 {
                d.active = false;
                continue;
            }
            if d.is_ember {
                d.vy_mm -= 95;
                d.vx_mm = (d.vx_mm * 96) / 100;
                d.vz_mm = (d.vz_mm * 96) / 100;
                d.x_mm += (d.vx_mm * DT_60HZ_Q16) >> 16;
                d.y_mm = (d.y_mm + ((d.vy_mm * DT_60HZ_Q16) >> 16)).max(60);
                d.z_mm += (d.vz_mm * DT_60HZ_Q16) >> 16;
                d.yaw_u16 = d.yaw_u16.wrapping_add(d.spin as u16);
                continue;
            }
            if d.y_mm > 85 || d.vy_mm.abs() > 180 || d.vx_mm.abs() > 140 || d.vz_mm.abs() > 140 {
                d.vy_mm -= 340;
                d.x_mm += (d.vx_mm * DT_60HZ_Q16) >> 16;
                d.y_mm += (d.vy_mm * DT_60HZ_Q16) >> 16;
                d.z_mm += (d.vz_mm * DT_60HZ_Q16) >> 16;
                d.yaw_u16 = d.yaw_u16.wrapping_add(d.spin as u16);
                d.pitch_u16 = d.pitch_u16.wrapping_add((d.spin / 2) as u16);
                if d.y_mm <= 85 {
                    d.y_mm = 85;
                    d.vy_mm = if d.vy_mm < -900 {
                        -(d.vy_mm * 38) / 100
                    } else {
                        0
                    };
                    d.vx_mm = (d.vx_mm * 64) / 100;
                    d.vz_mm = (d.vz_mm * 64) / 100;
                    d.spin = (d.spin * 60) / 100;
                }
            }
        }
    }

    fn add_decal(&mut self, kind: DecalKind, x_mm: i32, z_mm: i32, radius_mm: i32, yaw_u16: u16) {
        if self.decals.len() >= MAX_DECALS {
            self.decals.pop_front();
        }
        let id = self.alloc_id();
        let y_mm = if self.scene.building_containing(x_mm, z_mm).is_some() {
            68
        } else {
            34
        };
        self.decals.push_back(FloorDecal {
            id,
            kind,
            x_mm,
            z_mm,
            y_mm,
            radius_mm,
            yaw_u16,
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_vfx(
        &mut self,
        kind: SimVfxKind,
        x_mm: i32,
        y_mm: i32,
        z_mm: i32,
        yaw_u16: u16,
        radius_mm: i32,
        charge_stage: u8,
        empowered: bool,
        color_rgb: [f32; 3],
        hdr_rgb: [f32; 3],
    ) {
        self.vfx_queue.push(SimVfxEvent {
            kind,
            x_mm,
            y_mm,
            z_mm,
            yaw_u16,
            radius_mm,
            charge_stage,
            empowered,
            color_rgb,
            hdr_rgb,
        });
    }

    #[inline]
    fn emit_audio(&mut self, kind: SimAudioKind, pan: f32, gain: f32) {
        self.audio_queue.push(SimAudioEvent {
            tick: self.tick,
            kind,
            pan: pan.clamp(-1.0, 1.0),
            gain,
        });
    }

    fn alloc_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        id
    }

    pub fn metrics(&self) -> SimMetrics {
        SimMetrics {
            backend: active_backend(),
            last_step_us: self.last_step_us,
            last_kernel_us: self.last_kernel_us,
            total_agents: self.agents.len(),
            tier0_agents: self.agents.tier0_count,
            tier1_agents: self.agents.tier1_count(),
            tier2_agents: self.agents.tier2_count(),
            props_intact: self.scene.intact_prop_count(),
            props_destroyed: self.scene.destroyed_prop_count(),
            debris_active: self.debris.iter().filter(|d| d.active).count(),
            decals_active: self.decals.len(),
            macro_events_processed: self.agents.macro_events_processed,
            kinetic_energy_checksum: self.last_energy_checksum,
        }
    }

    pub fn state_hash(&self) -> StateHash {
        let mut h = StateHash::builder();
        h.u64(self.tick)
            .i32(self.player.x_mm)
            .i32(self.player.z_mm)
            .i32(self.player.elevation_mm)
            .u8(self.player.floor_level)
            .i32(self.player.hp)
            .i32(self.player.qi_x10)
            .u32(self.player.kills)
            .u32(u32::from(self.player.rage_bps))
            .u8(self.player.fury_ramp_stacks)
            .u32(self.player.last_dc_count)
            .u32(self.skill_fields.len() as u32)
            .u32(self.reactions_triggered_total)
            .u32(self.ultimates_cast_total)
            .i32(self.crime_heat_bps)
            .u32(self.scene.destroyed_prop_count() as u32)
            .u64(self.agents.macro_events_processed)
            .u64(self.last_energy_checksum);
        for i in 0..self.agents.tier0_count {
            h.i32(self.agents.rel_x_mm[i])
                .i32(self.agents.rel_z_mm[i])
                .i16(self.agents.hp[i])
                .u8(self.agents.ai_state[i]);
        }
        h.i32(self.chunk_window.center.x)
            .i32(self.chunk_window.center.z)
            .i32(i32::from(self.chunk_window.active_county_id));
        for b in &self.cruising_boats {
            h.i32(b.x_mm).i32(b.z_mm);
        }
        for f in &self.skill_fields {
            h.u32(f.id).u8(f.kind as u8).u32(u32::from(f.age_ticks));
        }
        for &opened in &self.chest_opened {
            h.u8(u8::from(opened));
        }
        h.u32(self.boss_telegraphs_fired)
            .u32(self.boss_telegraphs_deflected)
            .u32(u32::from(self.raid_tier))
            .u32(u32::from(self.day_count))
            .u32(u32::from(self.solar_hour_bps))
            .u8(self.active_region as u8)
            .u32(u32::from(self.daily_market_flux_bps));
        for &nh in &self.node_harvested {
            h.u8(u8::from(nh));
        }
        h.u32(self.raid_clears)
            .u32(self.keg_explosions_total)
            .u8(self.tomb_braziers_lit)
            .u8(self.maze_levers_pulled)
            .u32(self.windows_breached_total)
            .i32(self.player.vel_y_mm)
            .u8(u8::from(self.player.on_rooftop))
            .u32(u32::from(self.player.feilong_sentry_ticks))
            .u32(u32::from(self.player.liumai_stream_ticks))
            .u32(self.pending_keg_blasts.len() as u32)
            .u32(self.boss_telegraphs.len() as u32);
        for tg in &self.boss_telegraphs {
            h.u32(tg.caster_idx)
                .i32(tg.x_mm)
                .i32(tg.z_mm)
                .u32(u32::from(tg.age_ticks))
                .u8(u8::from(tg.enraged));
        }
        self.hero_build.hash_into(&mut h);
        for (st, dr) in self.rng.all_states() {
            h.u64(st).u64(dr);
        }
        h.finish()
    }
}

#[inline]
fn fac_is_human(raw: u8) -> bool {
    !Faction::from_u8(raw).is_wildling()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn deterministic_100k_world_and_offering_combat_destroy_props() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(42, 100_000, 96, &content);
            assert_eq!(w.agents.len(), 100_000);
            // Walk close to wine jar stall and unleash charged 破风刀 (Page I · X)
            w.player.x_mm = 400;
            w.player.z_mm = 5_500;
            for t in 0..50 {
                let intent = PlayerIntent {
                    aim_x: 1_000,
                    aim_z: -450,
                    trigger_held: t < 40,
                    ..Default::default()
                };
                w.step(intent);
            }
            // Flip to Page II (RB), smash door and enter 清河酒楼 seamlessly
            w.player.x_mm = -4_400;
            w.player.z_mm = 1_100;
            for t in 0..24 {
                let intent = PlayerIntent {
                    move_z: -1_000,
                    aim_z: -1_000,
                    page_delta: i8::from(t == 0),
                    dash_pressed: t == 2,
                    ..Default::default()
                };
                w.step(intent);
            }
            assert!(
                w.player.is_indoors,
                "player should cross smashed door indoors"
            );
            assert_eq!(w.deck.active_page, 1);
            assert!(
                w.scene.destroyed_prop_count() >= 3,
                "expected destroyed outdoor jars + tavern doors"
            );
            let caught_up = w.agents.catch_up_county(1, w.tick + 7_200);
            assert!(caught_up > 0);
            (w.state_hash(), w.scene.destroyed_prop_count())
        };
        let (h1, d1) = run();
        let (h2, d2) = run();
        assert_eq!(
            h1, h2,
            "same seed + quantized intents must match bit-for-bit"
        );
        assert_eq!(d1, d2);
    }

    #[test]
    fn delay_cancel_fields_elemental_melt_and_ultimate_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(99, 2_000, 64, &content);
            // Pull first bandit directly in front of player to guarantee Fire dc -> Frost Melt reaction.
            let bandit_idx = (0..w.agents.tier0_count)
                .find(|&i| Faction::from_u8(w.agents.faction[i]) == Faction::BlackwindBandit)
                .expect("at least one Tier-0 bandit");
            w.player.x_mm = 0;
            w.player.z_mm = 5_600;
            w.agents.rel_x_mm[bandit_idx] = 2_600;
            w.agents.rel_z_mm[bandit_idx] = 5_600;
            w.agents.hp[bandit_idx] = 600;
            w.agents.ai_state[bandit_idx] = AI_IDLE;

            // Cast FireMeteor (Page II slot 0)
            w.step(PlayerIntent {
                aim_x: 1_000,
                select_page_and_slot: Some((1, 0)),
                trigger_held: true,
                ..Default::default()
            });
            w.step(PlayerIntent {
                aim_x: 1_000,
                select_page_and_slot: Some((1, 0)),
                trigger_held: false,
                ..Default::default()
            });
            assert!(
                !w.skill_fields.is_empty(),
                "FireMeteor should leave a lingering FlameCaldera field"
            );

            // Wait until inside the recovery delay-cancel (`dc`) window and snap into FrostFan (Page II slot 1)
            for _ in 0..14 {
                if w.player.in_dc_window() {
                    break;
                }
                w.step(PlayerIntent {
                    aim_x: 1_000,
                    select_page_and_slot: Some((1, 1)),
                    trigger_held: true,
                    ..Default::default()
                });
            }
            if !w.deck.charging {
                w.step(PlayerIntent {
                    aim_x: 1_000,
                    select_page_and_slot: Some((1, 1)),
                    trigger_held: true,
                    ..Default::default()
                });
            }
            w.step(PlayerIntent {
                aim_x: 1_000,
                select_page_and_slot: Some((1, 1)),
                trigger_held: false,
                ..Default::default()
            });
            assert!(w.player.last_dc_count >= 1, "expected delay-cancel hit");
            assert!(
                w.reactions_triggered_total >= 1,
                "expected Ice + Fire Melt reaction"
            );
            assert!(
                w.skill_fields.len() >= 2,
                "both FlameCaldera and FrostStorm should linger concurrently after dc"
            );

            // Wait for Melt hitstop frames to finish before tapping uniform/forge/fuse/ultimate.
            while w.hitstop_ticks > 0 {
                w.step(PlayerIntent::default());
            }
            w.grant_rage_bps(RAGE_MAX_BPS);
            w.step(PlayerIntent {
                aim_x: 1_000,
                select_page_and_slot: Some((0, 0)),
                cycle_uniform: true,
                cycle_meridian: true,
                reforge_slot: Some(0),
                fuse_jades: true,
                trigger_ultimate: true,
                ..Default::default()
            });
            assert_eq!(w.ultimates_cast_total, 1);
            assert_eq!(w.hero_build.fuse_count, 1);
            assert!(w.player.rage_bps < RAGE_MAX_BPS);
            w.step(PlayerIntent::default());
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn raid_zones_chest_loot_and_lossless_stash_equip_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(77, 2_000, 96, &content);
            assert_eq!(w.scene.raid_sites.len(), 3);
            assert!(w.scene.chests.len() >= 9);
            for site in &w.scene.raid_sites {
                for t in &w.scene.trees {
                    let inside = t.x_mm >= site.min_x
                        && t.x_mm <= site.max_x
                        && t.z_mm >= site.min_z
                        && t.z_mm <= site.max_z;
                    assert!(
                        !inside,
                        "tree at ({}, {}) intrudes on {}",
                        t.x_mm, t.z_mm, site.name_zh
                    );
                }
            }
            let (ch_idx, ch) = w
                .scene
                .chests
                .iter()
                .enumerate()
                .find(|(_, c)| c.min_stars >= 6)
                .map(|(i, c)| (i, (c.x_mm, c.z_mm, c.min_stars)))
                .expect("imperial 6-star raid chest present");
            w.player.x_mm = ch.0;
            w.player.z_mm = ch.1 + 1_200;

            // Imperial chest must start sealed while its palace guardian boss lives.
            assert!(w.is_chest_vault_sealed(ch_idx));
            let guardian = w
                .chest_guardian_boss(ch_idx)
                .expect("guardian boss seals imperial palace chest");
            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
            assert!(
                !w.chest_opened[ch_idx],
                "sealed chest must not open while boss lives"
            );

            // Defeating the guardian boss shatters the seal and unlocks the imperial chest.
            w.damage_agent(guardian, 9_999, 0, 0, 0, 0, 0, false, ElemAxis::Fire);
            assert!(
                !w.is_chest_vault_sealed(ch_idx),
                "boss death must shatter vault seal"
            );
            assert_eq!(w.raid_clears, 1);

            let coins_before = w.hero_build.copper_wen;
            let stash_before = w.hero_build.stash_gear.len();
            let jades_before = w.hero_build.spare_jades.len();
            let relics_before = w.hero_build.treasures.len();
            let hash_before = w.state_hash();

            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
            assert!(w.chest_opened[ch_idx], "unsealed chest should open cleanly");
            assert!(w.hero_build.copper_wen > coins_before);
            assert_eq!(w.hero_build.stash_gear.len(), stash_before + 1);
            assert_eq!(w.hero_build.spare_jades.len(), jades_before + 2);
            assert_eq!(w.hero_build.treasures.len(), relics_before + 1);
            assert!(
                w.vfx_queue
                    .iter()
                    .any(|e| e.kind == SimVfxKind::ChestLootBurst),
                "opening chest must emit ChestLootBurst VFX"
            );
            assert_ne!(w.state_hash(), hash_before);

            // Second interact on the same opened chest must be a no-op.
            let coins_after_open = w.hero_build.copper_wen;
            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
            assert_eq!(w.hero_build.copper_wen, coins_after_open);
            assert_eq!(w.hero_build.stash_gear.len(), stash_before + 1);

            // Equip newly raided piece from stash and verify lossless 1-for-1 swap.
            let new_idx = w.hero_build.stash_gear.len() - 1;
            let raided = w.hero_build.stash_gear[new_idx].clone();
            assert!(raided.stars >= ch.2);
            let slot_idx = raided.slot as usize;
            let prev_equipped = w.hero_build.gear[slot_idx].clone();
            w.step(PlayerIntent {
                equip_stash_idx: Some(new_idx as u8),
                ..Default::default()
            });
            assert_eq!(w.hero_build.stash_gear.len(), stash_before + 1);
            assert_eq!(w.hero_build.gear[slot_idx].name_zh, raided.name_zh);
            assert_eq!(w.hero_build.gear[slot_idx].stars, raided.stars);
            assert_eq!(
                w.hero_build.stash_gear[new_idx].name_zh,
                prev_equipped.name_zh
            );

            // Resetting strongholds escalates raid_tier, respawns scaled boss, and re-seals vault.
            let base_boss_max = w.agents.max_hp[guardian];
            w.step(PlayerIntent {
                reset_raids: true,
                ..Default::default()
            });
            assert_eq!(w.raid_tier, 2);
            assert!(!w.chest_opened[ch_idx], "raid reset must re-arm chest");
            assert!(
                w.is_chest_vault_sealed(ch_idx),
                "respawned boss must re-seal vault"
            );
            assert!(w.agents.max_hp[guardian] > base_boss_max);
            assert_eq!(w.agents.hp[guardian], w.agents.max_hp[guardian]);
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn raid_boss_two_phase_telegraph_and_qi_deflect_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(55, 2_000, 160, &content);
            let boss_idx = w
                .agents
                .cold
                .iter()
                .find_map(|(&idx, c)| {
                    (c.is_boss
                        && (idx as usize) < w.agents.tier0_count
                        && w.agents.home_x_mm[idx as usize] > 46_000)
                        .then_some(idx as usize)
                })
                .expect("fortress raid boss must exist in Tier 0");
            w.player.x_mm = w.agents.rel_x_mm[boss_idx];
            w.player.z_mm = w.agents.rel_z_mm[boss_idx] + 3_200;
            w.agents.hp[boss_idx] = w.agents.max_hp[boss_idx] / 2 - 5; // Force Phase II enraged
            w.agents.attack_cd[boss_idx] = 0;

            w.step(PlayerIntent::default());
            assert_eq!(w.boss_telegraphs_fired, 1);
            assert_eq!(w.boss_telegraphs.len(), 1);
            assert!(w.boss_telegraphs[0].enraged);
            let snap = w
                .nearest_awake_boss(16_000)
                .expect("nearest awake boss snapshot visible");
            assert!(snap.enraged);
            assert!(snap.casting_zh.is_some());

            let remaining = w.boss_telegraphs[0]
                .windup_ticks
                .saturating_sub(w.boss_telegraphs[0].age_ticks);
            for _ in 0..remaining.saturating_sub(2) {
                w.step(PlayerIntent::default());
            }
            let hp_before = w.player.hp;
            // Tap Qi Guard inside the 16-tick perfect deflect window as the boss cleave detonates.
            for _ in 0..3 {
                w.step(PlayerIntent {
                    guard_held: true,
                    ..Default::default()
                });
            }
            assert_eq!(w.boss_telegraphs_deflected, 1);
            assert_eq!(w.player.hp, hp_before);
            assert!(w.agents.stun_ticks[boss_idx] > 40);
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn subterranean_tomb_cutaway_curio_bonus_and_save_roundtrip_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let mut w = SimWorld::new(88, 2_000, 96, &content);

        // Verify playable cutaway subterranean tomb wing & 7th roof-culled 6-star chest exist.
        let tomb_id = {
            let tomb = w
                .scene
                .building_containing(-95_000, -59_500)
                .expect("subterranean cutaway tomb building must cover inner sanctum");
            assert!(!tomb.is_background_shell);
            assert_eq!(tomb.name_zh, "昭陵地宫 · 秘藏偏殿");
            tomb.id
        };
        let ch6 = &w.scene.chests[6];
        assert_eq!(ch6.label_zh, "地宫琉璃玉匣");
        assert_eq!(ch6.min_stars, 6);
        assert_eq!(
            w.scene
                .building_containing(ch6.x_mm, ch6.z_mm)
                .map(|b| b.id),
            Some(tomb_id)
        );

        // Walk into inner sanctum and open `地宫琉璃玉匣`; curio set bonus should advance to 4/6 `博古通今`.
        let hp_before = w.computed_stats.max_hp;
        w.player.x_mm = -96_200;
        w.player.z_mm = -59_500;
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert!(w.player.is_indoors);
        assert_eq!(w.player.active_building, Some(tomb_id));
        assert!(w.chest_opened[6]);
        assert_eq!(w.hero_build.curio_set_bonus().unique_provenances, 4);
        assert_eq!(w.hero_build.curio_set_bonus().tier_name_zh, "博古通今");
        assert!(w.computed_stats.max_hp > hp_before);

        // Export JSON snapshot, round-trip through serde_json, apply to fresh world, verify exact parity.
        let snap = w.export_save_snapshot(88);
        let json = snap.to_json_pretty().expect("serialize sim save snapshot");
        let parsed = SaveSnapshot::from_json(&json).expect("deserialize sim save snapshot");
        let mut w2 = SimWorld::new(88, 2_000, 96, &content);
        w2.apply_save_snapshot(&parsed);
        assert_eq!(w2.hero_build, w.hero_build);
        assert_eq!(w2.computed_stats, w.computed_stats);
        assert_eq!(w2.chest_opened, w.chest_opened);
        assert_eq!(w2.raid_tier, w.raid_tier);
        assert_eq!(w2.raid_clears, w.raid_clears);
    }

    #[test]
    fn fortress_armory_powder_keg_chain_and_tomb_brazier_puzzle_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(111, 2_000, 96, &content);
            // 1. Verify cutaway Fortress Armory & 8th roof-culled chest `堡主密库兵匣`.
            let armory_id = {
                let b = w
                    .scene
                    .building_containing(92_000, -59_500)
                    .expect("fortress cutaway armory must cover inner war-room");
                assert!(!b.is_background_shell);
                assert_eq!(b.name_zh, "黑风堡 · 军械议事厅");
                b.id
            };
            assert_eq!(
                w.scene
                    .building_containing(w.scene.chests[7].x_mm, w.scene.chests[7].z_mm)
                    .map(|b| b.id),
                Some(armory_id)
            );

            // 2. Strike the first PowderKeg inside `军械库 · 火药棚` and step 25 ticks -> chain detonation!
            let keg_idx = w
                .scene
                .props
                .iter()
                .position(|p| p.kind == PropKind::PowderKeg && p.x_mm > 80_000)
                .expect("armory must contain PowderKeg chain");
            w.player.x_mm = 81_200;
            w.player.z_mm = -59_500;
            assert!(w.damage_prop(keg_idx, 99, 0, true));
            for _ in 0..25 {
                w.step(PlayerIntent::default());
            }
            assert!(
                w.keg_explosions_total >= 3,
                "expected cascading chain detonation of >= 3 kegs, got {}",
                w.keg_explosions_total
            );
            assert!(w.player.is_indoors);
            assert_eq!(w.player.active_building, Some(armory_id));

            // 3. Ignite all 4 subterranean ritual braziers (`玄宫火阵`) -> stun `石甲傀` & award mythic relic.
            let relics_before = w.hero_build.treasures.len();
            let tomb_boss = w
                .agents
                .cold
                .iter()
                .find_map(|(&idx, c)| {
                    (c.is_boss && w.agents.home_x_mm[idx as usize] < -80_000)
                        .then_some(idx as usize)
                })
                .expect("tomb wing stone sentinel boss present");
            let boss_hp_before = w.agents.hp[tomb_boss];
            for &(bx, bz) in &TOMB_RITUAL_BRAZIERS {
                let pi = w
                    .scene
                    .props
                    .iter()
                    .position(|p| {
                        p.kind == PropKind::BronzeBrazier
                            && (p.x_mm - bx).abs() <= 400
                            && (p.z_mm - bz).abs() <= 400
                    })
                    .expect("tomb ritual brazier present");
                assert!(w.damage_prop(pi, 60, 0, true));
                assert!(
                    !w.scene.props[pi].is_destroyed,
                    "ritual braziers ignite rather than shattering"
                );
            }
            assert_eq!(w.tomb_braziers_lit, 0b1111);
            assert_eq!(w.hero_build.treasures.len(), relics_before + 1);
            assert!(w.agents.hp[tomb_boss] < boss_hp_before);
            assert!(w.agents.stun_ticks[tomb_boss] >= 60);
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn micro_zoned_town_five_room_labyrinth_and_stash_salvage_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(122, 2_000, 96, &content);
            // 1. Verify *Never Too Small* room segmentation across town cutaway buildings.
            let rooms_for = |bid: u8| {
                w.scene
                    .rooms
                    .iter()
                    .filter(|r| r.building_id == bid)
                    .count()
            };
            assert_eq!(rooms_for(1), 3, "Six Doors Patrol Hall should have 3 zones");
            assert_eq!(rooms_for(2), 3, "Huichun Apothecary should have 3 zones");
            assert_eq!(rooms_for(3), 2, "Xuantie Smithy should have 2 zones");

            // 2. Verify M12 5-room cutaway Stronghold Labyrinth & 9th roof-culled chest.
            let maze_id = {
                let b = w
                    .scene
                    .building_containing(-65_000, -30_000)
                    .expect("5-room cutaway stronghold labyrinth must cover inner vault");
                assert!(!b.is_background_shell);
                assert_eq!(b.name_zh, "黑风暗窟 · 连环迷宫");
                b.id
            };
            assert_eq!(rooms_for(maze_id), 5, "labyrinth must segment 5 rooms");
            let ch8 = &w.scene.chests[8];
            assert_eq!(ch8.label_zh, "绝壁密藏金匣");
            assert_eq!(
                w.scene
                    .building_containing(ch8.x_mm, ch8.z_mm)
                    .map(|b| b.id),
                Some(maze_id)
            );

            // 3. Verify zero-P2W artisan salvage smelter converts surplus stash gear -> coins + gem.
            let stash_before = w.hero_build.stash_gear.len();
            let gems_before = w.hero_build.spare_jades.len();
            let coins_before = w.hero_build.copper_wen;
            assert!(stash_before >= 1);
            w.step(PlayerIntent {
                salvage_stash_idx: Some(0),
                ..Default::default()
            });
            assert_eq!(w.hero_build.stash_gear.len(), stash_before - 1);
            assert_eq!(w.hero_build.spare_jades.len(), gems_before + 1);
            assert!(w.hero_build.copper_wen > coins_before);
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn multistorey_stairs_winehouse_2f_and_qixia_3f_compound_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(131, 2_000, 96, &content);
            // 1. 清河酒楼 (id = 0) has 2 walkable storeys and an interior staircase.
            assert_eq!(w.scene.building_floors_count(0), 2);
            w.player.x_mm = -6_000;
            w.player.z_mm = -11_200;
            w.player.floor_level = 0;
            for _ in 0..55 {
                w.step(PlayerIntent {
                    move_x: 1000,
                    ..Default::default()
                });
            }
            assert_eq!(w.player.active_building, Some(0));
            assert_eq!(
                w.player.floor_level, 1,
                "hero climbed stairs to 2F Winehouse"
            );
            assert!(w.player.elevation_mm >= 3_400);
            assert!(w.player.room_name_zh.contains("二楼"));

            // 2. 栖霞书院 · 藏经阁 compound has 3 walkable storeys (1F -> 2F -> 3F).
            let acad = w
                .scene
                .building_containing(19_500, 58_000)
                .expect("Qixia 3-storey Academy Pavilion must exist");
            let acad_id = acad.id;
            assert_eq!(acad.name_zh, "栖霞书院 · 藏经阁");
            assert_eq!(w.scene.building_floors_count(acad_id), 3);

            // Climb Stair 1 (1F -> 2F, +X)
            w.player.x_mm = 22_200;
            w.player.z_mm = 56_100;
            w.player.floor_level = 0;
            w.player.active_building = Some(acad_id);
            for _ in 0..60 {
                w.step(PlayerIntent {
                    move_x: 1000,
                    ..Default::default()
                });
            }
            assert_eq!(w.player.floor_level, 1);
            assert_eq!(w.player.room_name_zh, "二层 · 丹青绘卷阁");

            // Climb Stair 2 (2F -> 3F, -X) onto the flat 3F terrace landing!
            w.player.x_mm = 17_200;
            w.player.z_mm = 56_300;
            for _ in 0..70 {
                w.step(PlayerIntent {
                    move_x: -1000,
                    ..Default::default()
                });
            }
            assert_eq!(w.player.floor_level, 2);
            assert!(w.player.elevation_mm >= 6_900);
            assert_eq!(w.player.room_name_zh, "三层 · 栖霞观星台");
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn multi_region_travel_wayposts_and_npc_schedules_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(141, 2_000, 96, &content);
            assert!(w.scene.wayposts.len() >= 6);
            assert_eq!(w.active_region, WorldRegionId::QingheTown);

            for &(dest, expected_name) in &[
                (WorldRegionId::HerbValley, "西山药谷"),
                (WorldRegionId::SouthFishery, "南岸渔港"),
                (WorldRegionId::NorthernFrontier, "北境关隘"),
                (WorldRegionId::QingheTown, "清河镇"),
            ] {
                w.step(PlayerIntent {
                    travel_region: Some(dest as u8),
                    ..Default::default()
                });
                assert_eq!(w.active_region, dest);
                assert_eq!(w.active_region.name_zh(), expected_name);
            }

            for &phase in &[0.10f32, 0.42, 0.68, 0.90] {
                w.set_solar_clock(2, phase);
                for _ in 0..8 {
                    w.step(PlayerIntent::default());
                }
            }
            assert_eq!(w.day_count, 2);
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn foraging_cooking_lodging_regional_economy_and_ore_forging_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(151, 2_000, 96, &content);
            assert!(w.scene.resource_nodes.len() >= 20);

            // 1. Gather a WildGinseng herb node in Region 2 (`西山药谷`)
            let nd = w.scene.resource_nodes[0];
            w.player.x_mm = nd.x_mm;
            w.player.z_mm = nd.z_mm;
            let mat = MaterialKind::from_u8(nd.material_u8);
            let before_qty = w.hero_build.pantry.counts[mat as usize];
            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
            assert!(w.node_harvested[0], "node should be marked harvested");
            assert!(w.hero_build.pantry.counts[mat as usize] > before_qty);

            // 2. Verify regional arbitrage pricing: WildGinseng fetches higher copper in QingheTown than HerbValley
            let valley_px =
                MaterialKind::WildGinseng.regional_price_wen(1, w.daily_market_flux_bps);
            let town_px = MaterialKind::WildGinseng.regional_price_wen(0, w.daily_market_flux_bps);
            assert!(
                town_px > valley_px,
                "town apothecary pays premium for mountain herbs"
            );

            // 3. Sell in QingheTown -> copper & trade profit increase
            w.player.x_mm = 0;
            w.player.z_mm = 4_000;
            w.active_region = WorldRegionId::QingheTown;
            let coins_before = w.hero_build.copper_wen;
            w.step(PlayerIntent {
                sell_material: Some(MaterialKind::WildGinseng as u8),
                ..Default::default()
            });
            assert!(w.hero_build.copper_wen > coins_before);
            assert!(w.hero_build.pantry.trade_profit_wen > 0);

            // 4. Cook SteamedCarp (`清蒸汴河鲤`) -> meal buff active + stats boosted
            let hp_before = w.computed_stats.max_hp;
            w.step(PlayerIntent {
                cook_recipe: Some(RecipeId::SteamedCarp as u8),
                ..Default::default()
            });
            assert_eq!(w.hero_build.pantry.dishes_cooked, 1);
            assert!(w.hero_build.pantry.meal_buff_ticks > 3_000);
            assert!(w.computed_stats.max_hp > hp_before);

            // 5. Ore-enhanced Master Forge (`4★–6★` guaranteed)
            w.step(PlayerIntent {
                ore_forge_slot: Some(0),
                ..Default::default()
            });
            assert!(w.hero_build.gear[0].stars >= 4);

            // 6. Lodge overnight -> advances day, grants rest buff & respawns harvested node 0!
            let day_before = w.day_count;
            w.step(PlayerIntent {
                rest_at_inn: true,
                ..Default::default()
            });
            assert_eq!(w.day_count, day_before + 1);
            assert!(w.hero_build.pantry.rest_buff_ticks > 4_000);
            assert!(
                !w.node_harvested[0],
                "lodging sunrise respawns wild resource nodes"
            );
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn maze_lever_portcullis_and_site_investigation_cases_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(161, 2_000, 96, &content);
            assert!(w.scene.maze_levers.len() >= 2);
            assert!(w.scene.maze_gates.len() >= 2);
            assert_eq!(w.scene.clue_nodes.len(), 6);
            assert!(!w.maze_gates_unlocked());

            // 1. Locked iron portcullis blocks walking straight through the x = -61 m north doorway
            w.player.x_mm = -60_200;
            w.player.z_mm = -37_100;
            w.player.active_building = w
                .scene
                .building_containing(w.player.x_mm, w.player.z_mm)
                .map(|b| b.id);
            for _ in 0..40 {
                w.step(PlayerIntent {
                    move_x: -1_000,
                    ..Default::default()
                });
            }
            assert!(
                w.player.x_mm >= -60_800,
                "locked portcullis must block entry into inner vault, got x={}",
                w.player.x_mm
            );

            // 2. Pull both levers (0 and 1) -> portcullis unlocks and lets hero cross into vault!
            let lv0 = w.scene.maze_levers[0];
            w.player.x_mm = lv0.x_mm;
            w.player.z_mm = lv0.z_mm;
            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
            assert_eq!(w.maze_levers_pulled, 0b01);
            assert!(!w.maze_gates_unlocked());

            let lv1 = w.scene.maze_levers[1];
            w.player.x_mm = lv1.x_mm;
            w.player.z_mm = lv1.z_mm;
            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
            assert!(w.maze_gates_unlocked());

            w.player.x_mm = -60_200;
            w.player.z_mm = -37_100;
            for _ in 0..45 {
                w.step(PlayerIntent {
                    move_x: -1_000,
                    ..Default::default()
                });
            }
            assert!(
                w.player.x_mm < -62_000,
                "unlocked portcullis must allow vault entry, got x={}",
                w.player.x_mm
            );

            // 3. Inspect all 3 clues of Case 0 (`清河漕运奇案`) across 2F, fishery wharf & 3F observatory
            let coins_before = w.hero_build.copper_wen;
            let relics_before = w.hero_build.treasures.len();
            for cid in 0..3usize {
                let c = w.scene.clue_nodes[cid];
                w.player.x_mm = c.x_mm;
                w.player.z_mm = c.z_mm;
                w.player.floor_level = c.floor_level;
                w.player.elevation_mm = c.y_mm;
                w.player.active_building =
                    w.scene.building_containing(c.x_mm, c.z_mm).map(|b| b.id);
                w.step(PlayerIntent {
                    interact_pressed: true,
                    ..Default::default()
                });
            }
            assert_eq!(w.case_clues_count(0), 3);
            assert_eq!(w.hero_build.pantry.cases_solved & 1, 1);
            assert!(w.hero_build.copper_wen >= coins_before + 1_200);
            assert_eq!(w.hero_build.treasures.len(), relics_before + 1);
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn qinggong_rooftop_leaps_window_breach_and_wudang_bianjing_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(201, 2_000, 96, &content);
            assert!(w.scene.wayposts.len() >= 6);
            assert!(w.scene.breakable_windows.len() >= 6);
            assert!(w.scene.terrain_platforms.len() >= 4);

            // 1. Verify Qinggong traits differentiate jump capacity (QixiaJade -> 梯云纵 3 air jumps)
            let base_air = w.computed_stats.qinggong.max_air_jumps;
            w.hero_build.uniform = jianghu_core::HeroUniformId::QixiaJade;
            w.recompute_hero_stats();
            assert_eq!(
                w.computed_stats.qinggong.trait_kind,
                jianghu_core::QinggongTrait::CloudLadder
            );
            assert!(w.computed_stats.qinggong.max_air_jumps > base_air);

            // 2. Leap from street onto 2-storey `清河酒楼` rooftop via Qinggong multi-jump!
            w.player.x_mm = -4_400;
            w.player.z_mm = 2_200;
            let mut max_elev = 0i32;
            for t in 0..120 {
                w.step(PlayerIntent {
                    move_z: if t < 75 { -1_000 } else { 0 },
                    aim_z: -1_000,
                    jump_pressed: t == 1 || t == 16 || t == 32,
                    ..Default::default()
                });
                max_elev = max_elev.max(w.player.elevation_mm);
            }
            assert!(
                max_elev >= 6_600,
                "CloudLadder multi-jump must soar past 2F roof eaves, max_elev={max_elev}"
            );
            assert!(
                w.player.on_rooftop && w.player.elevation_mm >= 6_400,
                "hero should land cleanly atop 清河酒楼 roof, on_rooftop={}, elev={}",
                w.player.on_rooftop,
                w.player.elevation_mm
            );

            // 3. Travel to Region 5 (`武当山 · 紫霄仙观`) & ascend cliff tiers up to 10.8 m Summit!
            w.step(PlayerIntent {
                travel_region: Some(WorldRegionId::WudangPeak as u8),
                ..Default::default()
            });
            assert_eq!(w.active_region, WorldRegionId::WudangPeak);
            let summit_y = w.scene.terrain_height_at(-116_000, 66_000, 12_000).0;
            assert_eq!(summit_y, 10_800, "Wudang Summit tier must stand at 10.8 m");

            // 4. Travel to Region 6 (`汴京御街 · 樊楼坊市`) & mid-air `轻功破窗` straight into 3F `樊楼`!
            w.step(PlayerIntent {
                travel_region: Some(WorldRegionId::BianjingMetro as u8),
                ..Default::default()
            });
            assert_eq!(w.active_region, WorldRegionId::BianjingMetro);
            // Position mid-air right outside 3F East window of `汴京 · 樊楼` (`100_800, 81_000, y=6_950`)
            w.player.x_mm = 102_300;
            w.player.z_mm = 81_000;
            w.player.elevation_mm = 7_400;
            w.player.vel_y_mm = 1_200;
            for _ in 0..18 {
                w.step(PlayerIntent {
                    move_x: -1_000,
                    aim_x: -1_000,
                    ..Default::default()
                });
            }
            assert!(
                w.windows_breached_total >= 1,
                "mid-air lunge into Fanlou 3F window must shatter it"
            );
            assert_eq!(w.player.floor_level, 2, "breaching 3F window lands on 3F");
            assert!(w.player.is_indoors && w.player.active_building.is_some());
            assert_eq!(w.player.room_name_zh, "三层 · 摘星御宴台");

            // 5. Unleash classic Menpai signature `丐帮 · 天下无狗` ground-roaring dragon AoE!
            let casts_before = w.skill_casts_total;
            w.step(PlayerIntent {
                cast_menpai_skill: Some(0),
                ..Default::default()
            });
            assert_eq!(w.skill_casts_total, casts_before + 1);
            assert!(
                w.skill_fields
                    .iter()
                    .any(|f| f.kind == SkillFieldKind::DragonGroundRoar)
            );
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn m21_m22_menpai_skills_and_stormveil_citadel_shortcut_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(221, 2_000, 96, &content);
            assert_eq!(w.scene.wayposts.len(), 7);
            assert!(w.scene.chests.len() >= 10);
            assert!(!w.citadel_gate_unlocked());

            // 1. Travel to Region 7 (`听风悬城 · 绝壁雄关`) & confirm sealed main gate blocks Route A!
            w.step(PlayerIntent {
                travel_region: Some(WorldRegionId::WindcliffCitadel as u8),
                ..Default::default()
            });
            assert_eq!(w.active_region, WorldRegionId::WindcliffCitadel);
            w.player.x_mm = -124_000;
            w.player.z_mm = -84_600;
            w.player.elevation_mm = 0;
            for _ in 0..35 {
                w.step(PlayerIntent {
                    move_z: -1_000,
                    ..Default::default()
                });
            }
            assert!(
                w.player.z_mm >= -85_800,
                "sealed Citadel portcullis must block frontal entry, got z={}",
                w.player.z_mm
            );

            // 2. Flank via Route B onto `4.6 m` Overhead Sky-Rampart Bridge & pull One-Way Shortcut Winch Lever (`id=2`)!
            w.player.x_mm = -124_000;
            w.player.z_mm = -88_700;
            w.player.elevation_mm = 4_600;
            w.player.active_building = None;
            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
            assert!(
                w.citadel_gate_unlocked(),
                "pulling 瓮城绞盘掣 must unlock Citadel main gate"
            );
            assert!(
                !w.maze_gates_unlocked(),
                "Citadel winch must stay independent from Heifeng Labyrinth levers"
            );

            // Confirm unlocked main gate now lets hero walk straight into lower barbican!
            w.player.x_mm = -124_000;
            w.player.z_mm = -84_600;
            w.player.elevation_mm = 0;
            for _ in 0..45 {
                w.step(PlayerIntent {
                    move_z: -1_000,
                    ..Default::default()
                });
            }
            assert!(
                w.player.z_mm < -87_500,
                "unlocked Citadel main gate must allow straight passage into barbican, got z={}",
                w.player.z_mm
            );

            // 3. Test all 5 new M21 classic wuxia MMORPG + action-shooter Menpai skills + Menpai cycling!
            let mp0 = w.hero_build.menpai;
            w.step(PlayerIntent {
                cycle_menpai: true,
                ..Default::default()
            });
            assert_ne!(w.hero_build.menpai, mp0);

            // 3a. `飞龙在天` orbiting 3D dragon sentries auto-hit barbican guards
            w.menpai_cd_ticks = 0;
            w.step(PlayerIntent {
                cast_menpai_skill: Some(MenpaiSkillId::FeilongZaitian as u8),
                ..Default::default()
            });
            assert!(w.player.feilong_sentry_ticks > 300);

            // 3b. `六脉神剑` continuous move-and-fire wave stream launches piercing projectiles while moving!
            w.menpai_cd_ticks = 0;
            w.step(PlayerIntent {
                move_x: 800,
                aim_z: -1_000,
                cast_menpai_skill: Some(MenpaiSkillId::LiumaiWaveStream as u8),
                ..Default::default()
            });
            assert!(w.player.liumai_stream_ticks > 200);
            for _ in 0..14 {
                w.step(PlayerIntent {
                    move_x: 800,
                    aim_z: -1_000,
                    ..Default::default()
                });
            }
            assert!(
                w.projectiles
                    .iter()
                    .any(|p| p.kind == ProjectileKind::LiumaiWave),
                "Liumai stream must emit moving wave projectiles"
            );

            // 3c. `中冲剑` 16 m Qi bazooka corridor beam
            let casts_c = w.skill_casts_total;
            w.menpai_cd_ticks = 0;
            w.hitstop_ticks = 0;
            w.step(PlayerIntent {
                aim_z: -1_000,
                cast_menpai_skill: Some(MenpaiSkillId::ZhongchongCannon as u8),
                ..Default::default()
            });
            assert_eq!(w.skill_casts_total, casts_c + 1);
            while w.hitstop_ticks > 0 {
                w.step(PlayerIntent::default());
            }

            // 3d. `少商剑` low-profile control & debuff pulse
            let casts_d = w.skill_casts_total;
            w.menpai_cd_ticks = 0;
            w.step(PlayerIntent {
                cast_menpai_skill: Some(MenpaiSkillId::ShaoshangPulse as u8),
                ..Default::default()
            });
            assert_eq!(w.skill_casts_total, casts_d + 1);

            // 3e. `北斗神兽天象阵` on the `8.4 m` Citadel Summit Boss Arena facing `独孤啸天`!
            w.player.x_mm = -124_000;
            w.player.z_mm = -134_000;
            w.player.elevation_mm = 8_400;
            let boss = w
                .nearest_awake_boss(16_000)
                .expect("Citadel Lord 独孤啸天 must stand on 8.4 m Summit Arena");
            assert_eq!(boss.title_zh, "镇关铁帅·独孤啸天");
            w.menpai_cd_ticks = 0;
            w.hitstop_ticks = 0;
            w.step(PlayerIntent {
                aim_z: -1_000,
                cast_menpai_skill: Some(MenpaiSkillId::StarChartMythic as u8),
                ..Default::default()
            });
            assert!(
                w.skill_fields
                    .iter()
                    .any(|f| f.kind == SkillFieldKind::StarChartDomain)
            );
            w.state_hash()
        };
        assert_eq!(run(), run());
    }
}
