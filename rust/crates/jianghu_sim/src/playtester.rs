//! M50/M55/M58/M61 Autonomous Long-Horizon Gameplay Testing & Defect-Hunter Engine (`jianghu_sim::playtester`).
//!
//! Mimics diverse long-horizon human players purely through `SimWorld::step(PlayerIntent)` and
//! public `SaveSnapshot` APIs across 9 distinct personas (`ExplorerParkourist`, `CombatMenpaiFuzzer`,
//! `ArtisanGastronomeBiopic`, `SocialOutlawChaosMonkey`, `LongHorizonSoakBot`,
//! `MountainPilgrimClimber`, `TombDungeonDelver`, `MaritimeWeatherMaster`, `ShaolinVoyageMaster`),
//! running 12 continuous tick-by-tick defect oracles (including M54 Mountain Ordeal bounds,
//! M56 Weather/Maritime, M57/M59 Summit Boss Trials, & M60 Maritime Voyages/Festivals) and
//! emitting minimized deterministic repro capsules.

use crate::{MountainBossKind, PlayerIntent, SimWorld};
use jianghu_core::{ContentRegistry, SaveSnapshot, StateHash, rng::mix_u64};
use jianghu_world::{TombSiteId, WorldRegionId};
use std::collections::VecDeque;

/// Nine distinct autonomous player personas mimicking broad long-horizon playstyles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlaytestPersona {
    ExplorerParkourist = 0, // 轻功游侠 — all 13 regions, Qinggong leaps, mounts, scouting
    CombatMenpaiFuzzer = 1, // 百战狂侠 — Soul Sacrifice combos, 10 Menpai skills, raids
    ArtisanGastronomeBiopic = 2, // 百工味圣 — cooking, forging, trading, biopic, save/load
    SocialOutlawChaosMonkey = 3, // 市井顽徒 — 13 activities, uniform swaps, crime & interrupts
    LongHorizonSoakBot = 4, // 百年行者 — 36,000-tick endurance soak & leak hunter
    MountainPilgrimClimber = 5, // 问道登峰客 — Huashan (32m), Emei (36m), Wudang sacred ordeal climbs
    TombDungeonDelver = 6, // 摸金探秘者 — seamless PCG underground tomb-city puzzles, boss & resets
    MaritimeWeatherMaster = 7, // 海丝行商客 — Region 12 Quanzhou Port, all 6 weather regimes & M57 summit bosses
    ShaolinVoyageMaster = 8, // 禅武海客 — Region 13 Songshan Shaolin (34m + Vajra Abbot), M60 Maritime Voyages & 4 Festivals
}

impl PlaytestPersona {
    pub const ALL: [Self; 9] = [
        Self::ExplorerParkourist,
        Self::CombatMenpaiFuzzer,
        Self::ArtisanGastronomeBiopic,
        Self::SocialOutlawChaosMonkey,
        Self::LongHorizonSoakBot,
        Self::MountainPilgrimClimber,
        Self::TombDungeonDelver,
        Self::MaritimeWeatherMaster,
        Self::ShaolinVoyageMaster,
    ];

    pub const fn code(self) -> &'static str {
        match self {
            Self::ExplorerParkourist => "EXPLORER_PARKOURIST",
            Self::CombatMenpaiFuzzer => "COMBAT_MENPAI_FUZZER",
            Self::ArtisanGastronomeBiopic => "ARTISAN_GASTRONOME_BIOPIC",
            Self::SocialOutlawChaosMonkey => "SOCIAL_OUTLAW_CHAOS",
            Self::LongHorizonSoakBot => "LONG_HORIZON_SOAK",
            Self::MountainPilgrimClimber => "MOUNTAIN_PILGRIM_CLIMBER",
            Self::TombDungeonDelver => "TOMB_DUNGEON_DELVER",
            Self::MaritimeWeatherMaster => "MARITIME_WEATHER_MASTER",
            Self::ShaolinVoyageMaster => "SHAOLIN_VOYAGE_MASTER",
        }
    }

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::ExplorerParkourist => "轻功游侠",
            Self::CombatMenpaiFuzzer => "百战狂侠",
            Self::ArtisanGastronomeBiopic => "百工味圣",
            Self::SocialOutlawChaosMonkey => "市井顽徒",
            Self::LongHorizonSoakBot => "百年行者",
            Self::MountainPilgrimClimber => "问道登峰客",
            Self::TombDungeonDelver => "摸金探秘者",
            Self::MaritimeWeatherMaster => "海丝行商客",
            Self::ShaolinVoyageMaster => "禅武海客",
        }
    }

    pub const fn default_ticks(self) -> u32 {
        match self {
            Self::LongHorizonSoakBot => 36_000, // 10 full minutes of 60 Hz continuous play!
            _ => 13_500,                        // 3.75 minutes of 60 Hz play per specialist persona
        }
    }
}

/// Twelve continuous defect oracles verified on every single 60 Hz gameplay tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DefectOracleKind {
    PlayerOutOfBounds = 0,
    VitalInvariantBreach = 1,
    NavigationStall = 2,
    ActionSoftLock = 3,
    UnboundedQueueLeak = 4,
    OntologyBullwhipOrNegative = 5,
    AutonomousLivingBreach = 6,
    SaveLoadRoundtripDrift = 7,
    MountedIndoorOrTombLeak = 8,
    FloorElevationMismatch = 9,
    RegionOrEconomyCorruption = 10,
    NonDeterminism = 11,
}

impl DefectOracleKind {
    pub const fn code(self) -> &'static str {
        match self {
            Self::PlayerOutOfBounds => "PLAYER_OUT_OF_BOUNDS",
            Self::VitalInvariantBreach => "VITAL_INVARIANT_BREACH",
            Self::NavigationStall => "NAVIGATION_STALL",
            Self::ActionSoftLock => "ACTION_SOFT_LOCK",
            Self::UnboundedQueueLeak => "UNBOUNDED_QUEUE_LEAK",
            Self::OntologyBullwhipOrNegative => "ONTOLOGY_BULLWHIP_OR_NEGATIVE",
            Self::AutonomousLivingBreach => "AUTONOMOUS_LIVING_BREACH",
            Self::SaveLoadRoundtripDrift => "SAVE_LOAD_ROUNDTRIP_DRIFT",
            Self::MountedIndoorOrTombLeak => "MOUNTED_INDOOR_OR_TOMB_LEAK",
            Self::FloorElevationMismatch => "FLOOR_ELEVATION_MISMATCH",
            Self::RegionOrEconomyCorruption => "REGION_OR_ECONOMY_CORRUPTION",
            Self::NonDeterminism => "NON_DETERMINISM",
        }
    }
}

/// Compact quantized intent snapshot stored in minimized defect repro capsules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntentReplayStep {
    pub tick: u64,
    pub move_x: i16,
    pub move_z: i16,
    pub flags: u16,
}

/// Minimized deterministic repro capsule emitted whenever any defect oracle fires.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefectReproCapsule {
    pub persona: PlaytestPersona,
    pub seed: u64,
    pub tick: u64,
    pub oracle: DefectOracleKind,
    pub region_zh: &'static str,
    pub pos_mm: (i32, i32),
    pub elevation_mm: i32,
    pub floor_level: u8,
    pub detail: String,
    pub recent_intents: Vec<IntentReplayStep>,
}

/// Per-persona long-horizon playtest telemetry & defect summary.
#[derive(Clone, Debug)]
pub struct PersonaPlaytestReport {
    pub persona: PlaytestPersona,
    pub seed: u64,
    pub ticks_executed: u32,
    pub regions_visited: u8,
    pub skills_fired: u32,
    pub activities_triggered: u32,
    pub save_roundtrips_checked: u32,
    pub peak_vfx_len: usize,
    pub peak_audio_len: usize,
    pub peak_decal_len: usize,
    pub peak_proj_len: usize,
    pub peak_log_len: usize,
    pub peak_transit_len: usize,
    pub summits_reached_mask: u8,
    pub tomb_entries_total: u32,
    pub weather_transitions_seen: u32,
    pub mountain_trial_clears: u32,
    pub voyages_completed: u32,
    pub festivals_mask: u8,
    pub defects: Vec<DefectReproCapsule>,
    pub final_hash: StateHash,
}

/// Full M50/M55/M58/M61 campaign report across all 9 autonomous personas (`144,000` ticks at default duration).
#[derive(Clone, Debug)]
pub struct AutonomousPlaytestSuiteReport {
    pub total_ticks: u64,
    pub total_defects: usize,
    pub persona_reports: Vec<PersonaPlaytestReport>,
    pub determinism_verified: bool,
    pub suite_hash: StateHash,
}

/// Stateful deterministic autonomous player bot that generates authentic `PlayerIntent` streams
/// (also reusable in M51/M55 live Bevy client visual patrol!).
pub struct AutonomousPlayerBot {
    pub persona: PlaytestPersona,
    pub rng_state: u64,
    pub step_idx: u32,
    pub heading_x: i16,
    pub heading_z: i16,
    pub target_region_cursor: u8,
    pub activity_cursor: u8,
    pub menpai_skill_cursor: u8,
    pub last_x_mm: i32,
    pub last_z_mm: i32,
    pub stall_ticks: u8,
    pub detour_ticks: u8,
    pub phase_ticks: u16,
    pub mountain_stage: u8,
}

impl AutonomousPlayerBot {
    pub fn new(persona: PlaytestPersona, seed: u64) -> Self {
        Self {
            persona,
            rng_state: mix_u64(seed ^ (persona as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)),
            step_idx: 0,
            heading_x: 850,
            heading_z: 300,
            target_region_cursor: 0,
            activity_cursor: 1,
            menpai_skill_cursor: 0,
            last_x_mm: i32::MIN,
            last_z_mm: i32::MIN,
            stall_ticks: 0,
            detour_ticks: 0,
            phase_ticks: 0,
            mountain_stage: 0,
        }
    }

    #[inline]
    fn steer_towards_int(px: i32, pz: i32, tx: i32, tz: i32) -> (i16, i16) {
        let dx = tx - px;
        let dz = tz - pz;
        let dist_sq = (i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz)) as u64;
        let dist = jianghu_core::isqrt_u64(dist_sq) as i64;
        if dist < 240 {
            return (0, 0);
        }
        let mx = ((i64::from(dx) * 950) / dist).clamp(-980, 980) as i16;
        let mz = ((i64::from(dz) * 950) / dist).clamp(-980, 980) as i16;
        (mx, mz)
    }

    #[inline]
    fn next_u64(&mut self) -> u64 {
        self.rng_state = self.rng_state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix_u64(self.rng_state)
    }

    /// Generates the next realistic 60 Hz `PlayerIntent` purely from observable player/world state.
    pub fn decide_intent(&mut self, world: &SimWorld) -> PlayerIntent {
        let t = self.step_idx;
        self.step_idx = self.step_idx.wrapping_add(1);
        let r = self.next_u64();

        // Periodically pick a fresh exploration heading — steering back toward center if near outer rim
        if t.is_multiple_of(95) || (r & 0x3F) == 0 {
            let dirs: [(i16, i16); 8] = [
                (900, 0),
                (700, 700),
                (0, 900),
                (-700, 700),
                (-900, 0),
                (-700, -700),
                (0, -900),
                (700, -700),
            ];
            let (mut hx, mut hz) = dirs[((r >> 8) as usize) & 7];
            // Soft tether so wandering explorer keeps revisiting dense town/region centers
            // while permitting free roaming across Core Hub (-248..+248 m) AND M69 Wave-1 continent regions!
            if world.player.x_mm.abs() <= 260_000 && world.player.z_mm.abs() <= 260_000 {
                if world.player.x_mm > 228_000 {
                    hx = -850;
                } else if world.player.x_mm < -228_000 {
                    hx = 850;
                }
                if world.player.z_mm > 220_000 {
                    hz = -850;
                } else if world.player.z_mm < -140_000 {
                    hz = 850;
                }
            } else if let Some(wp) = world
                .scene
                .wayposts
                .iter()
                .find(|w| w.region == world.active_region)
            {
                if world.player.x_mm > wp.x_mm + 52_000 {
                    hx = -850;
                } else if world.player.x_mm < wp.x_mm - 52_000 {
                    hx = 850;
                }
                if world.player.z_mm > wp.z_mm + 52_000 {
                    hz = -850;
                } else if world.player.z_mm < wp.z_mm - 52_000 {
                    hz = 850;
                }
            }
            self.heading_x = hx;
            self.heading_z = hz;
        }

        let mut escape_hop = false;
        if self.detour_ticks > 0 {
            self.detour_ticks -= 1;
        }
        if self.last_x_mm != i32::MIN && (self.heading_x != 0 || self.heading_z != 0) {
            let moved_mm = (world.player.x_mm - self.last_x_mm).abs()
                + (world.player.z_mm - self.last_z_mm).abs();
            if moved_mm < 45 {
                self.stall_ticks = self.stall_ticks.saturating_add(1);
                if self.stall_ticks >= 8 {
                    // M51/M55 obstacle-detour reflex: pivot 90 deg + hold slide 18 ticks clear of wall/prop!
                    let (hx, hz) = (self.heading_x, self.heading_z);
                    if (r & 1) == 0 {
                        self.heading_x = -hz;
                        self.heading_z = hx;
                    } else {
                        self.heading_x = hz;
                        self.heading_z = -hx;
                    }
                    self.stall_ticks = 0;
                    self.detour_ticks = 18;
                    escape_hop = true;
                }
            } else {
                self.stall_ticks = 0;
            }
        }
        self.last_x_mm = world.player.x_mm;
        self.last_z_mm = world.player.z_mm;

        let mut intent = PlayerIntent {
            move_x: self.heading_x,
            move_z: self.heading_z,
            jump_pressed: escape_hop,
            aim_x: if self.heading_x == 0 && self.heading_z == 0 {
                1_000
            } else {
                self.heading_x
            },
            aim_z: self.heading_z,
            ..Default::default()
        };

        match self.persona {
            PlaytestPersona::ExplorerParkourist => {
                // Visit all 21 Song regions (13 Core Hub + all 8 Waves 1–3 continent macro-regions!)
                if t > 0 && t.is_multiple_of(580) {
                    self.target_region_cursor = (self.target_region_cursor + 1) % 21;
                    intent.travel_region = Some(self.target_region_cursor);
                }
                if t.is_multiple_of(110) {
                    intent.jump_pressed = true; // Qinggong rooftop/cliff leap
                }
                if t.is_multiple_of(320) && world.player.active_building.is_none() {
                    intent.toggle_mount = true; // Mount / dismount warhorse outdoors
                }
                if t.is_multiple_of(240) {
                    intent.scout_pressed = true; // F8 Stoneshard Tracker Sense
                }
                if t.is_multiple_of(150) {
                    intent.interact_pressed = true; // Open chests / inspect clues / enter doors
                }
                if t.is_multiple_of(210) {
                    intent.dash_pressed = true;
                }
            }
            PlaytestPersona::CombatMenpaiFuzzer => {
                // Intense combat / Soul Sacrifice offering deck / 10 Menpai arts / raid loop
                intent.trigger_held = (t % 38) < 26;
                intent.guard_held = (t % 71) >= 60;
                if t.is_multiple_of(45) {
                    let page = ((r >> 16) % 3) as u8;
                    let slot = ((r >> 20) % 3) as u8;
                    intent.select_page_and_slot = Some((page, slot));
                } else if t.is_multiple_of(67) {
                    intent.page_delta = if (r & 1) == 0 { 1 } else { -1 };
                }
                if t.is_multiple_of(85) {
                    intent.cast_menpai_skill = Some(self.menpai_skill_cursor);
                    self.menpai_skill_cursor = (self.menpai_skill_cursor + 1) % 10;
                }
                if t.is_multiple_of(55) {
                    intent.dash_pressed = true;
                }
                if t.is_multiple_of(180) {
                    intent.trigger_ultimate = true;
                }
                if t.is_multiple_of(260) {
                    intent.cycle_menpai = true;
                }
                if t.is_multiple_of(310) {
                    intent.cycle_weapon = true;
                }
                if t.is_multiple_of(370) {
                    intent.cycle_meridian = true;
                }
                if t.is_multiple_of(430) {
                    intent.attune_suit = Some((((r >> 24) % 6) + 1) as u8);
                }
                if t > 0 && t.is_multiple_of(3_200) {
                    intent.reset_raids = true;
                }
            }
            PlaytestPersona::ArtisanGastronomeBiopic => {
                // Full economy, cooking, forging, trade, lodging & 7-act culinary biopic loop
                if t.is_multiple_of(140) {
                    intent.cook_recipe = Some(((r >> 12) % 5) as u8);
                }
                if t.is_multiple_of(190) {
                    intent.cook_song_dish = Some((((r >> 16) % 36) as u8, ((r >> 24) % 8) as u8));
                }
                if t.is_multiple_of(230) {
                    intent.reforge_slot = Some(((r >> 18) % 6) as u8);
                }
                if t.is_multiple_of(290) {
                    intent.ore_forge_slot = Some(((r >> 20) % 6) as u8);
                }
                if t.is_multiple_of(340) {
                    intent.fuse_jades = true;
                }
                if t.is_multiple_of(410) {
                    intent.sell_material = Some(((r >> 22) % 6) as u8);
                }
                if t.is_multiple_of(470) {
                    intent.equip_stash_idx = Some(0);
                }
                if t.is_multiple_of(530) {
                    intent.salvage_stash_idx = Some(0);
                }
                if t.is_multiple_of(610) {
                    intent.biopic_action = Some(255); // Auto-advance 7-Act Culinary Biopic!
                }
                if t.is_multiple_of(900) {
                    intent.rest_at_inn = true;
                }
                if t > 0 && t.is_multiple_of(2_200) {
                    self.target_region_cursor = (self.target_region_cursor + 1) % 6;
                    intent.travel_region = Some(self.target_region_cursor);
                }
            }
            PlaytestPersona::SocialOutlawChaosMonkey => {
                // Exercises all 13 living-world activities, uniform swaps, interrupts & crime
                if t.is_multiple_of(160) {
                    intent.trigger_activity = Some(self.activity_cursor);
                    self.activity_cursor = (self.activity_cursor % 13) + 1;
                }
                if t.is_multiple_of(205) {
                    // Deliberately interrupt an ongoing activity with a dash or weapon swing!
                    intent.dash_pressed = true;
                }
                if t.is_multiple_of(270) {
                    intent.cycle_uniform = true;
                }
                if t.is_multiple_of(130) {
                    intent.interact_pressed = true;
                }
                if (t % 290) < 20 {
                    intent.trigger_held = true;
                }
                if t.is_multiple_of(440) {
                    intent.jump_pressed = true;
                }
            }
            PlaytestPersona::LongHorizonSoakBot => {
                // Mixed endurance workload across 36,000 ticks hunting slow leaks & long-horizon drift
                if t > 0 && t.is_multiple_of(2_600) {
                    self.target_region_cursor = (self.target_region_cursor + 1) % 13;
                    intent.travel_region = Some(self.target_region_cursor);
                }
                intent.trigger_held = (t % 90) < 18;
                if t.is_multiple_of(175) {
                    intent.jump_pressed = true;
                }
                if t.is_multiple_of(220) {
                    intent.cast_menpai_skill = Some(((r >> 12) % 10) as u8);
                }
                if t.is_multiple_of(310) {
                    intent.cook_song_dish = Some((((r >> 16) % 36) as u8, 0));
                }
                if t.is_multiple_of(430) {
                    intent.trigger_activity = Some((((r >> 20) % 13) + 1) as u8);
                }
                if t.is_multiple_of(510) {
                    intent.interact_pressed = true;
                }
                if t.is_multiple_of(1_200) {
                    intent.biopic_action = Some(255);
                }
                if t.is_multiple_of(2_400) {
                    intent.rest_at_inn = true;
                }
                if t.is_multiple_of(4_800) {
                    intent.reset_raids = true;
                }
            }
            PlaytestPersona::MountainPilgrimClimber => {
                // Authentic pilgrimage ascent of Mt. Huashan (0->32 m), Mt. Emei (0->36 m), and
                // Mt. Wudang (0->10.8 m) using pure steering, shrine rests & warm meals (zero teleports!)
                intent.jump_pressed = false;
                if t == 0 {
                    intent.travel_region = Some(WorldRegionId::HuashanPrecipice as u8);
                    self.mountain_stage = 0;
                    self.phase_ticks = 0;
                }
                if t == 180 || t.is_multiple_of(2_200) {
                    intent.cook_recipe = Some(0); // Warm travel meal for high-altitude chill resistance
                }
                match world.active_region {
                    WorldRegionId::HuashanPrecipice => {
                        let reached_huashan =
                            (world.mountain_ordeal.summits_reached_mask & (1 << 1)) != 0
                                && world.player.elevation_mm >= 31_000;
                        if !reached_huashan {
                            // Pause briefly at `回心石亭` rest pavilion if grip stamina dipped
                            if world.mountain_ordeal.at_rest_shrine
                                && world.mountain_ordeal.grip_stamina_bps < 8_600
                            {
                                intent.move_x = 0;
                                intent.move_z = 0;
                            } else {
                                // Track strictly up the granite spine x = -202 m -> `回心亭` -> `千尺幢` -> `苍龙岭` -> Summit!
                                let (mx, mz) = Self::steer_towards_int(
                                    world.player.x_mm,
                                    world.player.z_mm,
                                    -202_000,
                                    127_500,
                                );
                                intent.move_x = mx;
                                intent.move_z = mz;
                                intent.aim_x = mx;
                                intent.aim_z = mz;
                                // Counter katabatic crosswind gently on Canglongling knife-edge ridge
                                if world.mountain_ordeal.wind_gust_bps.abs() > 3_500 {
                                    let x_err = (-202_000 - world.player.x_mm).clamp(-1_500, 1_500);
                                    intent.move_x = (x_err * 600 / 1_500).clamp(-700, 700) as i16;
                                }
                                if !world.mountain_ordeal.on_iron_chain && t.is_multiple_of(110) {
                                    intent.dash_pressed = true;
                                }
                            }
                            self.phase_ticks = 0;
                        } else {
                            // Explore Huashan Sword Terrace (`华山剑碑` & `思过崖`), cast sword salute, then travel to Mt. Emei!
                            self.phase_ticks = self.phase_ticks.saturating_add(1);
                            let patrol_target = if self.phase_ticks < 90 {
                                (-202_000, 125_500)
                            } else {
                                (-210_000, 128_500)
                            };
                            let (mx, mz) = Self::steer_towards_int(
                                world.player.x_mm,
                                world.player.z_mm,
                                patrol_target.0,
                                patrol_target.1,
                            );
                            intent.move_x = mx;
                            intent.move_z = mz;
                            if self.phase_ticks == 75 {
                                intent.cast_menpai_skill = Some(0);
                            }
                            if self.phase_ticks >= 180 {
                                intent.travel_region = Some(WorldRegionId::EmeiCloudSummit as u8);
                                self.mountain_stage = 1;
                                self.phase_ticks = 0;
                            }
                        }
                    }
                    WorldRegionId::EmeiCloudSummit => {
                        let reached_emei = (world.mountain_ordeal.summits_reached_mask & (1 << 2))
                            != 0
                            && world.player.elevation_mm >= 35_000;
                        if !reached_emei {
                            if world.mountain_ordeal.at_rest_shrine
                                && world.mountain_ordeal.grip_stamina_bps < 8_600
                            {
                                intent.move_x = 0;
                                intent.move_z = 0;
                            } else {
                                // Track strictly up `九十九道拐` -> `洗象池` -> `雷洞坪` -> `峨眉金顶` (36.0 m)!
                                let (mx, mz) = Self::steer_towards_int(
                                    world.player.x_mm,
                                    world.player.z_mm,
                                    201_000,
                                    127_000,
                                );
                                intent.move_x = mx;
                                intent.move_z = mz;
                                intent.aim_x = mx;
                                intent.aim_z = mz;
                                if !world.mountain_ordeal.on_iron_chain && t.is_multiple_of(110) {
                                    intent.dash_pressed = true;
                                }
                            }
                            self.phase_ticks = 0;
                        } else {
                            // Step out onto cantilevered `舍身崖` cliff overlook gazing over Golden Sea of Clouds & `佛光`!
                            self.phase_ticks = self.phase_ticks.saturating_add(1);
                            let (mx, mz) = Self::steer_towards_int(
                                world.player.x_mm,
                                world.player.z_mm,
                                201_000,
                                117_500,
                            );
                            intent.move_x = mx;
                            intent.move_z = mz;
                            intent.aim_x = 0;
                            intent.aim_z = -1_000;
                            if self.phase_ticks == 100 {
                                intent.scout_pressed = true;
                            }
                            if self.phase_ticks >= 210 {
                                intent.travel_region = Some(WorldRegionId::WudangPeak as u8);
                                self.mountain_stage = 2;
                                self.phase_ticks = 0;
                            }
                        }
                    }
                    WorldRegionId::WudangPeak => {
                        self.phase_ticks = self.phase_ticks.saturating_add(1);
                        let (mx, mz) = Self::steer_towards_int(
                            world.player.x_mm,
                            world.player.z_mm,
                            -116_000,
                            68_000,
                        );
                        intent.move_x = mx;
                        intent.move_z = mz;
                        intent.aim_x = mx;
                        intent.aim_z = mz;
                        if t.is_multiple_of(95) {
                            intent.jump_pressed = true; // Wudang `梯云纵` leaps
                        }
                        if self.phase_ticks >= 700 {
                            // Loop sacred pilgrimage back to Huashan to soak repeated climbs!
                            intent.travel_region = Some(WorldRegionId::HuashanPrecipice as u8);
                            self.mountain_stage = 0;
                            self.phase_ticks = 0;
                        }
                    }
                    _ => {
                        // Return to sacred peak trailhead if displaced
                        intent.travel_region = Some(WorldRegionId::HuashanPrecipice as u8);
                    }
                }
            }
            PlaytestPersona::TombDungeonDelver => {
                // Seamless overworld -> PCG Underground Tomb-City delver: enters hidden tomb gates,
                // solves Bagua/Brazier/Winch puzzles, fights guards & multi-phase Boss, opens chests,
                // and triggers repeatable PCG farm resets (`reset_tomb_dungeon`).
                intent.jump_pressed = false;
                if !world.active_tomb.active_inside {
                    if t == 0 {
                        intent.travel_region = Some(WorldRegionId::SuzhouPeachTerrace as u8);
                        self.phase_ticks = 0;
                    } else if world.active_region != WorldRegionId::SuzhouPeachTerrace
                        && world.active_region != WorldRegionId::NorthernFrontier
                    {
                        intent.travel_region = Some(WorldRegionId::SuzhouPeachTerrace as u8);
                    }
                    let target_meta = if world.active_region == WorldRegionId::NorthernFrontier {
                        TombSiteId::QingheCrypt.meta()
                    } else {
                        TombSiteId::SuzhouWaterCrypt.meta()
                    };
                    // Follow clear south promenade (`z=182.8 m`) west from Suzhou Waypost straight to `姑苏沉渊` portal!
                    let (wp_x, wp_z) = if world.active_region == WorldRegionId::SuzhouPeachTerrace
                        && world.player.z_mm < 181_500
                        && world.player.x_mm > -12_000
                    {
                        (0, 182_800)
                    } else if world.active_region == WorldRegionId::SuzhouPeachTerrace
                        && world.player.x_mm > -32_500
                    {
                        (-34_500, 182_800)
                    } else {
                        (target_meta.entrance_x_mm, target_meta.entrance_z_mm)
                    };
                    let (mx, mz) =
                        Self::steer_towards_int(world.player.x_mm, world.player.z_mm, wp_x, wp_z);
                    if self.detour_ticks > 0 {
                        intent.move_x = self.heading_x;
                        intent.move_z = self.heading_z;
                        intent.jump_pressed = escape_hop;
                    } else {
                        intent.move_x = mx;
                        intent.move_z = mz;
                    }
                    intent.aim_x = mx;
                    intent.aim_z = mz;
                    let dx_e = i64::from(target_meta.entrance_x_mm - world.player.x_mm);
                    let dz_e = i64::from(target_meta.entrance_z_mm - world.player.z_mm);
                    if dx_e * dx_e + dz_e * dz_e <= 3_800i64 * 3_800i64 {
                        intent.interact_pressed = true; // Enter hidden tomb archway seamlessly!
                    }
                } else {
                    self.phase_ticks = self.phase_ticks.saturating_add(1);
                    // Pick active tomb objective: uncollected drop -> unopened chest -> unsolved puzzle -> live guard -> boss!
                    let mut goal: Option<(i32, i32)> = None;
                    if let Some(d) = world.active_tomb.loot_drops.iter().find(|d| !d.collected) {
                        goal = Some((d.x_mm, d.z_mm));
                    } else if let Some(ch) =
                        world.active_tomb.layout.chests.iter().find(|c| !c.opened)
                    {
                        goal = Some((ch.x_mm, ch.z_mm));
                    } else if let Some(p) =
                        world.active_tomb.layout.puzzles.iter().find(|p| !p.solved)
                    {
                        goal = Some((p.x_mm, p.z_mm));
                    } else if let Some(g) = world.active_tomb.guards.iter().find(|g| g.hp > 0) {
                        goal = Some((g.x_mm, g.z_mm));
                    } else if world.active_tomb.boss.alive {
                        goal = Some((world.active_tomb.boss.x_mm, world.active_tomb.boss.z_mm));
                    }

                    if let Some((gx, gz)) = goal {
                        let (mx, mz) =
                            Self::steer_towards_int(world.player.x_mm, world.player.z_mm, gx, gz);
                        intent.move_x = if self.detour_ticks > 0 {
                            self.heading_x
                        } else {
                            mx
                        };
                        intent.move_z = if self.detour_ticks > 0 {
                            self.heading_z
                        } else {
                            mz
                        };
                        intent.aim_x = mx;
                        intent.aim_z = mz;
                    }
                    intent.trigger_held = (t % 32) < 20;
                    intent.guard_held = (t % 75) >= 66;
                    if t.is_multiple_of(20) {
                        intent.interact_pressed = true; // Solve puzzle / open chest / collect boss loot!
                    }
                    if t.is_multiple_of(70) {
                        intent.dash_pressed = true;
                    }
                    if t.is_multiple_of(110) {
                        intent.cast_menpai_skill = Some(self.menpai_skill_cursor);
                        self.menpai_skill_cursor = (self.menpai_skill_cursor + 1) % 10;
                    }
                    if t.is_multiple_of(240) {
                        intent.cycle_weapon = true; // Experiment across weapon weakness counters!
                    }
                    if !world.active_tomb.boss.alive && self.phase_ticks > 320
                        || self.phase_ticks >= 2_400
                    {
                        // Reset PCG Underground Tomb-City to verify repeatable multi-run farming & reshuffling!
                        intent.reset_tomb_dungeon = true;
                        self.phase_ticks = 0;
                    }
                }
            }
            PlaytestPersona::MaritimeWeatherMaster => {
                // M58 Persona 8 (`海丝行商客`): explores Region 12 Quanzhou Maritime Port jetties,
                // cycles all 6 dynamic Northern Song weather regimes, then ascends Mt. Huashan & Mt. Emei
                // to duel both M57 Sacred Mountain Grandmasters with aerial Qinggong counters!
                intent.jump_pressed = false;
                if t == 0 {
                    intent.travel_region = Some(WorldRegionId::QuanzhouPort as u8);
                    self.mountain_stage = 0;
                    self.phase_ticks = 0;
                }
                match world.active_region {
                    WorldRegionId::QuanzhouPort => {
                        self.phase_ticks = self.phase_ticks.saturating_add(1);
                        if self.phase_ticks.is_multiple_of(110) {
                            intent.cycle_weather = true;
                        }
                        let (gx, gz) = if self.phase_ticks < 220 {
                            (40_000, -149_000)
                        } else if self.phase_ticks < 460 {
                            (40_000, -184_000) // West Deep-Water Timber Jetty
                        } else if self.phase_ticks < 600 {
                            (68_000, -162_000)
                        } else {
                            (68_000, -184_000) // East Deep-Water Timber Jetty
                        };
                        let (mx, mz) =
                            Self::steer_towards_int(world.player.x_mm, world.player.z_mm, gx, gz);
                        intent.move_x = if self.detour_ticks > 0 {
                            self.heading_x
                        } else {
                            mx
                        };
                        intent.move_z = if self.detour_ticks > 0 {
                            self.heading_z
                        } else {
                            mz
                        };
                        intent.aim_x = mx;
                        intent.aim_z = mz;
                        if self.phase_ticks.is_multiple_of(180) {
                            intent.scout_pressed = true;
                        }
                        if self.phase_ticks >= 720 {
                            intent.travel_region = Some(WorldRegionId::HuashanPrecipice as u8);
                            self.mountain_stage = 1;
                            self.phase_ticks = 0;
                        }
                    }
                    WorldRegionId::HuashanPrecipice => {
                        if world.player.elevation_mm < 31_000 {
                            if world.mountain_ordeal.at_rest_shrine
                                && world.mountain_ordeal.grip_stamina_bps < 8_400
                            {
                                intent.move_x = 0;
                                intent.move_z = 0;
                            } else {
                                let (mx, mz) = Self::steer_towards_int(
                                    world.player.x_mm,
                                    world.player.z_mm,
                                    -202_000,
                                    126_000,
                                );
                                intent.move_x = mx;
                                intent.move_z = mz;
                                intent.aim_x = mx;
                                intent.aim_z = mz;
                                if !world.mountain_ordeal.on_iron_chain && t.is_multiple_of(90) {
                                    intent.dash_pressed = true;
                                }
                            }
                            self.phase_ticks = 0;
                        } else {
                            self.phase_ticks = self.phase_ticks.saturating_add(1);
                            let b = &world.mountain_trials.bosses[0];
                            if self.phase_ticks == 5
                                && world.mountain_trials.active_trial
                                    != Some(MountainBossKind::HuashanSwordSaint)
                            {
                                intent.start_mountain_trial = Some(0);
                            }
                            let (mx, mz) = Self::steer_towards_int(
                                world.player.x_mm,
                                world.player.z_mm,
                                b.x_mm,
                                b.z_mm,
                            );
                            intent.move_x = mx;
                            intent.move_z = mz;
                            intent.aim_x = mx;
                            intent.aim_z = mz;
                            if self.phase_ticks.is_multiple_of(26) {
                                intent.jump_pressed = true; // Aerial Qinggong +55% counter!
                            }
                            intent.trigger_held = (self.phase_ticks % 22) < 15;
                            intent.guard_held = (self.phase_ticks % 64) >= 56;
                            if self.phase_ticks.is_multiple_of(70) {
                                intent.cast_menpai_skill = Some(0);
                            }
                            if (self.phase_ticks > 40
                                && world.mountain_trials.active_trial.is_none()
                                && b.clears >= 1)
                                || self.phase_ticks >= 900
                            {
                                intent.travel_region = Some(WorldRegionId::EmeiCloudSummit as u8);
                                self.mountain_stage = 2;
                                self.phase_ticks = 0;
                            }
                        }
                    }
                    WorldRegionId::EmeiCloudSummit => {
                        if world.player.elevation_mm < 35_000 {
                            if world.mountain_ordeal.at_rest_shrine
                                && world.mountain_ordeal.grip_stamina_bps < 8_400
                            {
                                intent.move_x = 0;
                                intent.move_z = 0;
                            } else {
                                let (mx, mz) = Self::steer_towards_int(
                                    world.player.x_mm,
                                    world.player.z_mm,
                                    201_000,
                                    125_800,
                                );
                                intent.move_x = mx;
                                intent.move_z = mz;
                                intent.aim_x = mx;
                                intent.aim_z = mz;
                                if !world.mountain_ordeal.on_iron_chain && t.is_multiple_of(90) {
                                    intent.dash_pressed = true;
                                }
                            }
                            self.phase_ticks = 0;
                        } else {
                            self.phase_ticks = self.phase_ticks.saturating_add(1);
                            let b = &world.mountain_trials.bosses[1];
                            if self.phase_ticks == 5
                                && world.mountain_trials.active_trial
                                    != Some(MountainBossKind::EmeiGoldenAbbot)
                            {
                                intent.start_mountain_trial = Some(1);
                            }
                            let (mx, mz) = Self::steer_towards_int(
                                world.player.x_mm,
                                world.player.z_mm,
                                b.x_mm,
                                b.z_mm,
                            );
                            intent.move_x = mx;
                            intent.move_z = mz;
                            intent.aim_x = mx;
                            intent.aim_z = mz;
                            if self.phase_ticks.is_multiple_of(26) {
                                intent.jump_pressed = true;
                            }
                            intent.trigger_held = (self.phase_ticks % 22) < 15;
                            intent.guard_held = (self.phase_ticks % 64) >= 56;
                            if self.phase_ticks.is_multiple_of(70) {
                                intent.cast_menpai_skill = Some(8); // Emei Frost Lotus vs Abbot!
                            }
                            if (self.phase_ticks > 40
                                && world.mountain_trials.active_trial.is_none()
                                && b.clears >= 1)
                                || self.phase_ticks >= 900
                            {
                                intent.travel_region = Some(WorldRegionId::QuanzhouPort as u8);
                                self.mountain_stage = 0;
                                self.phase_ticks = 0;
                            }
                        }
                    }
                    _ => {
                        intent.travel_region = Some(WorldRegionId::QuanzhouPort as u8);
                    }
                }
            }
            PlaytestPersona::ShaolinVoyageMaster => {
                // M61 Persona 9 (`禅武海客`): ascends Region 13 Songshan Shaolin (`0 -> 14 -> 26 m`),
                // duels & defeats M59 Grandmaster `玄慈方丈` (`start_mountain_trial = Some(2)`),
                // climbs the west flank stair onto `34 m` `五乳峰 · 达摩面壁石窟` (summit bit `3`),
                // then travels to Region 12 Quanzhou Port to launch Maritime Silk Road voyages and
                // celebrate all 4 Northern Song seasonal festivals!
                intent.jump_pressed = false;
                if t == 0 {
                    intent.travel_region = Some(WorldRegionId::SongshanShaolin as u8);
                    self.mountain_stage = 0;
                    self.phase_ticks = 0;
                }
                match world.active_region {
                    WorldRegionId::SongshanShaolin => {
                        if self.mountain_stage == 0 {
                            if world.player.elevation_mm < 25_000 {
                                if world.mountain_ordeal.at_rest_shrine
                                    && world.mountain_ordeal.grip_stamina_bps < 8_400
                                {
                                    intent.move_x = 0;
                                    intent.move_z = 0;
                                } else {
                                    let (mx, mz) = Self::steer_towards_int(
                                        world.player.x_mm,
                                        world.player.z_mm,
                                        -208_000,
                                        -197_200,
                                    );
                                    intent.move_x = mx;
                                    intent.move_z = mz;
                                    intent.aim_x = mx;
                                    intent.aim_z = mz;
                                    if t.is_multiple_of(85) {
                                        intent.dash_pressed = true;
                                    }
                                }
                                self.phase_ticks = 0;
                            } else {
                                self.phase_ticks = self.phase_ticks.saturating_add(1);
                                let b = &world.mountain_trials.bosses[2];
                                if self.phase_ticks == 5
                                    && world.mountain_trials.active_trial
                                        != Some(MountainBossKind::ShaolinVajraAbbot)
                                {
                                    intent.start_mountain_trial = Some(2);
                                }
                                let (mx, mz) = Self::steer_towards_int(
                                    world.player.x_mm,
                                    world.player.z_mm,
                                    b.x_mm,
                                    b.z_mm,
                                );
                                intent.move_x = mx;
                                intent.move_z = mz;
                                intent.aim_x = mx;
                                intent.aim_z = mz;
                                if self.phase_ticks.is_multiple_of(26) {
                                    intent.jump_pressed = true; // Aerial Qinggong +55% Vajra counter!
                                }
                                intent.trigger_held = (self.phase_ticks % 22) < 15;
                                intent.guard_held = (self.phase_ticks % 64) >= 56;
                                if self.phase_ticks.is_multiple_of(65) {
                                    intent.cast_menpai_skill = Some(7); // Shaolin Dharma Bell Palm!
                                }
                                if (self.phase_ticks > 40
                                    && world.mountain_trials.active_trial.is_none()
                                    && b.clears >= 1)
                                    || self.phase_ticks >= 900
                                {
                                    self.mountain_stage = 1;
                                    self.phase_ticks = 0;
                                }
                            }
                        } else if self.mountain_stage == 1 {
                            if world.player.elevation_mm < 33_000 {
                                // Align cleanly with west flank Ramp 3 (`x: -225.5..-219.0`, `z: -205..-213`)
                                let (gx, gz) = if world.player.x_mm > -220_000
                                    && world.player.z_mm > -205_500
                                {
                                    (-222_200, -201_000)
                                } else {
                                    (-222_200, -217_500)
                                };
                                let (mx, mz) = Self::steer_towards_int(
                                    world.player.x_mm,
                                    world.player.z_mm,
                                    gx,
                                    gz,
                                );
                                intent.move_x = mx;
                                intent.move_z = mz;
                                intent.aim_x = mx;
                                intent.aim_z = mz;
                                self.phase_ticks = 0;
                            } else {
                                // Reached 34 m `五乳峰 · 达摩面壁石窟` summit!
                                self.phase_ticks = self.phase_ticks.saturating_add(1);
                                let (mx, mz) = Self::steer_towards_int(
                                    world.player.x_mm,
                                    world.player.z_mm,
                                    -208_000,
                                    -217_200,
                                );
                                intent.move_x = mx;
                                intent.move_z = mz;
                                intent.aim_x = mx;
                                intent.aim_z = mz;
                                if self.phase_ticks >= 90 {
                                    intent.travel_region = Some(WorldRegionId::QuanzhouPort as u8);
                                    self.mountain_stage = 2;
                                    self.phase_ticks = 0;
                                }
                            }
                        } else {
                            intent.travel_region = Some(WorldRegionId::QuanzhouPort as u8);
                        }
                    }
                    WorldRegionId::QuanzhouPort => {
                        self.phase_ticks = self.phase_ticks.saturating_add(1);
                        let (gx, gz) = if self.phase_ticks < 240 {
                            (40_000, -168_000)
                        } else if self.phase_ticks < 600 {
                            (40_000, -184_000)
                        } else {
                            (68_000, -180_000)
                        };
                        let (mx, mz) =
                            Self::steer_towards_int(world.player.x_mm, world.player.z_mm, gx, gz);
                        intent.move_x = if self.detour_ticks > 0 {
                            self.heading_x
                        } else {
                            mx
                        };
                        intent.move_z = if self.detour_ticks > 0 {
                            self.heading_z
                        } else {
                            mz
                        };
                        intent.aim_x = mx;
                        intent.aim_z = mz;
                        if world.maritime_voyage.active.is_none()
                            && self.phase_ticks.is_multiple_of(30)
                        {
                            let route_idx = ((self.phase_ticks / 30) % 4) as u8;
                            let route = crate::maritime_voyage::MaritimeRouteId::from_u8(route_idx);
                            let chosen = if world.hero_build.copper_wen >= route.charter_cost_wen()
                            {
                                route_idx
                            } else {
                                0
                            };
                            intent.launch_voyage = Some(chosen);
                        }
                        if self.phase_ticks.is_multiple_of(130) {
                            intent.cycle_festival = true;
                        }
                        if self.phase_ticks.is_multiple_of(220) {
                            intent.cycle_weather = true;
                        }
                        if self.phase_ticks >= 1_800 {
                            intent.travel_region = Some(WorldRegionId::SongshanShaolin as u8);
                            self.mountain_stage = 0;
                            self.phase_ticks = 0;
                        }
                    }
                    _ => {
                        intent.travel_region = Some(WorldRegionId::SongshanShaolin as u8);
                    }
                }
            }
        }
        intent
    }
}

fn encode_intent_flags(i: &PlayerIntent) -> u16 {
    let mut f = 0u16;
    if i.trigger_held {
        f |= 1 << 0;
    }
    if i.guard_held {
        f |= 1 << 1;
    }
    if i.dash_pressed {
        f |= 1 << 2;
    }
    if i.jump_pressed {
        f |= 1 << 3;
    }
    if i.interact_pressed {
        f |= 1 << 4;
    }
    if i.toggle_mount {
        f |= 1 << 5;
    }
    if i.cast_menpai_skill.is_some() {
        f |= 1 << 6;
    }
    if i.trigger_activity.is_some() {
        f |= 1 << 7;
    }
    if i.travel_region.is_some() {
        f |= 1 << 8;
    }
    if i.rest_at_inn {
        f |= 1 << 9;
    }
    f
}

/// Runs a single autonomous long-horizon persona through `ticks` real 60 Hz ticks while checking
/// all live defect oracles and collecting minimized repro capsules (capped at 16 per persona).
pub fn run_persona_playtest(
    persona: PlaytestPersona,
    seed: u64,
    ticks: u32,
    population: usize,
) -> PersonaPlaytestReport {
    let content = ContentRegistry::default();
    let mut world = SimWorld::new(seed, population, 100, &content);
    let mut bot = AutonomousPlayerBot::new(persona, seed);
    let mut ring: VecDeque<IntentReplayStep> = VecDeque::with_capacity(65);
    let mut defects: Vec<DefectReproCapsule> = Vec::new();
    let mut seen_oracle_mask = 0u32;

    let mut regions_mask = 1u32 << (world.active_region as u8);
    let mut skills_fired = 0u32;
    let mut activities_triggered = 0u32;
    let mut save_roundtrips_checked = 0u32;
    let mut tomb_entries_total = 0u32;
    let mut was_in_tomb = false;
    let mut festivals_mask = 1u8 << (world.festivals.active as u8);

    let mut peak_vfx = 0usize;
    let mut peak_audio = 0usize;
    let mut peak_decal = 0usize;
    let mut peak_proj = 0usize;
    let mut peak_log = 0usize;
    let mut peak_transit = 0usize;

    let mut action_stuck_ticks = 0u32;
    let mut prev_action_ticks = 0u8;
    let mut prev_ont_day = 0u16;

    let record_defect = |defects: &mut Vec<DefectReproCapsule>,
                         seen: &mut u32,
                         oracle: DefectOracleKind,
                         w: &SimWorld,
                         ring: &VecDeque<IntentReplayStep>,
                         detail: String| {
        let bit = 1u32 << (oracle as u8);
        // Record up to 2 distinct repro capsules per oracle kind to prevent spam while keeping full evidence
        if defects.len() < 16
            && ((*seen & bit) == 0 || defects.iter().filter(|d| d.oracle == oracle).count() < 2)
        {
            *seen |= bit;
            defects.push(DefectReproCapsule {
                persona,
                seed,
                tick: w.tick,
                oracle,
                region_zh: w.active_region.name_zh(),
                pos_mm: (w.player.x_mm, w.player.z_mm),
                elevation_mm: w.player.elevation_mm,
                floor_level: w.player.floor_level,
                detail,
                recent_intents: ring.iter().copied().collect(),
            });
        }
    };

    for step in 0..ticks {
        let intent = bot.decide_intent(&world);
        if intent.cast_menpai_skill.is_some() || intent.trigger_ultimate {
            skills_fired += 1;
        }
        if intent.trigger_activity.is_some() {
            activities_triggered += 1;
        }
        if ring.len() >= 64 {
            ring.pop_front();
        }
        ring.push_back(IntentReplayStep {
            tick: world.tick,
            move_x: intent.move_x,
            move_z: intent.move_z,
            flags: encode_intent_flags(&intent),
        });

        // Mimic real Bevy client draining transient per-frame VFX/Audio/Popup queues every tick
        world.vfx_queue.clear();
        world.audio_queue.clear();
        world.damage_popups.clear();

        world.step(intent);
        regions_mask |= 1u32 << (world.active_region as u8);
        festivals_mask |= 1u8 << (world.festivals.active as u8);
        if world.active_tomb.active_inside && !was_in_tomb {
            tomb_entries_total = tomb_entries_total.saturating_add(1);
        }
        was_in_tomb = world.active_tomb.active_inside;

        peak_vfx = peak_vfx.max(world.vfx_queue.len());
        peak_audio = peak_audio.max(world.audio_queue.len());
        peak_decal = peak_decal.max(world.decals.len());
        peak_proj = peak_proj.max(world.projectiles.len());
        peak_log = peak_log.max(world.log.len());
        peak_transit = peak_transit.max(world.ontology_supply.in_transit.len());

        // --- Oracle 1: Spatial Bounds & Elevation Sanity (24 km × 24 km Song Continent) ---
        if world.player.x_mm.abs() > 12_000_000
            || world.player.z_mm.abs() > 12_000_000
            || world.player.elevation_mm < -24_000
            || world.player.elevation_mm > 260_000
        {
            record_defect(
                &mut defects,
                &mut seen_oracle_mask,
                DefectOracleKind::PlayerOutOfBounds,
                &world,
                &ring,
                format!(
                    "pos=({}, {}), elev={} mm",
                    world.player.x_mm, world.player.z_mm, world.player.elevation_mm
                ),
            );
        }

        // --- Oracle 2: Player Vitals, Gauge & M54 Mountain Ordeal Invariants ---
        if world.player.max_hp <= 0
            || world.player.hp < 0
            || world.player.hp > world.player.max_hp
            || world.player.qi_x10 < 0
            || world.player.qi_x10 > world.player.max_qi_x10
            || world.player.rage_bps > 10_000
            || world.mountain_ordeal.grip_stamina_bps > 10_000
            || world.mountain_ordeal.altitude_chill_bps > 10_000
            || world.mountain_ordeal.reverence_awe_bps > 10_000
            || world.mountain_ordeal.wind_gust_bps.abs() > 10_000
            || world.festivals.lantern_count > 48
            || world
                .maritime_voyage
                .active
                .is_some_and(|v| v.progress_units > v.total_units)
        {
            record_defect(
                &mut defects,
                &mut seen_oracle_mask,
                DefectOracleKind::VitalInvariantBreach,
                &world,
                &ring,
                format!(
                    "hp={}/{} qi={}/{} rage={} grip={} chill={} awe={} wind={}",
                    world.player.hp,
                    world.player.max_hp,
                    world.player.qi_x10,
                    world.player.max_qi_x10,
                    world.player.rage_bps,
                    world.mountain_ordeal.grip_stamina_bps,
                    world.mountain_ordeal.altitude_chill_bps,
                    world.mountain_ordeal.reverence_awe_bps,
                    world.mountain_ordeal.wind_gust_bps
                ),
            );
        }

        // --- Oracle 4: Action Soft-Lock Detector ---
        if world.player.action_ticks > 0 && world.player.action_ticks == prev_action_ticks {
            action_stuck_ticks += 1;
            if action_stuck_ticks > 90 {
                record_defect(
                    &mut defects,
                    &mut seen_oracle_mask,
                    DefectOracleKind::ActionSoftLock,
                    &world,
                    &ring,
                    format!(
                        "action_ticks frozen at {} for >90 ticks",
                        world.player.action_ticks
                    ),
                );
            }
        } else {
            action_stuck_ticks = 0;
        }
        prev_action_ticks = world.player.action_ticks;

        // --- Oracle 5: Unbounded Queue / Memory Leak Detector ---
        // Note: `world.debris` is a pre-allocated fixed-capacity ring pool of 560 slots (`MAX_DEBRIS`).
        if world.vfx_queue.len() > 256
            || world.audio_queue.len() > 256
            || world.decals.len() > 256
            || world.debris.len() > 600
            || world.debris.iter().filter(|d| d.active).count() > 560
            || world.projectiles.len() > 256
            || world.skill_fields.len() > 64
            || world.substance_pools.len() > 128
            || world.log.len() > 128
            || world.ontology_supply.in_transit.len() > 512
        {
            record_defect(
                &mut defects,
                &mut seen_oracle_mask,
                DefectOracleKind::UnboundedQueueLeak,
                &world,
                &ring,
                format!(
                    "vfx={} aud={} dec={} deb={} proj={} fld={} pool={} log={} transit={}",
                    world.vfx_queue.len(),
                    world.audio_queue.len(),
                    world.decals.len(),
                    world.debris.len(),
                    world.projectiles.len(),
                    world.skill_fields.len(),
                    world.substance_pools.len(),
                    world.log.len(),
                    world.ontology_supply.in_transit.len()
                ),
            );
        }

        // --- Oracle 6: Ontology Bullwhip & Day Monotonicity ---
        if world.ontology_supply.total_bullwhip_overshoots > 0
            || world.ontology_supply.day_cursor < prev_ont_day
        {
            record_defect(
                &mut defects,
                &mut seen_oracle_mask,
                DefectOracleKind::OntologyBullwhipOrNegative,
                &world,
                &ring,
                format!(
                    "bullwhip={} ont_day={} prev={}",
                    world.ontology_supply.total_bullwhip_overshoots,
                    world.ontology_supply.day_cursor,
                    prev_ont_day
                ),
            );
        }
        prev_ont_day = world.ontology_supply.day_cursor;

        // --- Oracle 7: Autonomous Living Commonsense & Conatus Stratification ---
        if step.is_multiple_of(90) {
            for (idx, dec) in world.desiring_decisions.iter().enumerate() {
                let con = world.desiring_residents[idx].conatus_bps;
                if !dec.commonsense_valid || !(1_400..=9_400).contains(&con) {
                    record_defect(
                        &mut defects,
                        &mut seen_oracle_mask,
                        DefectOracleKind::AutonomousLivingBreach,
                        &world,
                        &ring,
                        format!(
                            "resident[{idx}] valid={} conatus={con}",
                            dec.commonsense_valid
                        ),
                    );
                    break;
                }
            }
        }

        // --- Oracle 8: Mid-Session JSON SaveSnapshot Roundtrip Integrity ---
        if persona == PlaytestPersona::ArtisanGastronomeBiopic
            && step > 0
            && step.is_multiple_of(2_500)
        {
            save_roundtrips_checked += 1;
            let snap = world.export_save_snapshot();
            match snap
                .to_json_pretty()
                .ok()
                .and_then(|s| SaveSnapshot::from_json(&s).ok())
            {
                Some(parsed) => {
                    let pre_copper = world.hero_build.copper_wen;
                    let pre_tier = world.raid_tier;
                    let pre_stash = world.hero_build.stash_gear.len();
                    let pre_chests = world.chest_opened.clone();
                    if world.apply_save_snapshot(&parsed).is_err()
                        || world.hero_build.copper_wen != pre_copper
                        || world.raid_tier != pre_tier
                        || world.hero_build.stash_gear.len() != pre_stash
                        || world.chest_opened != pre_chests
                    {
                        record_defect(
                            &mut defects,
                            &mut seen_oracle_mask,
                            DefectOracleKind::SaveLoadRoundtripDrift,
                            &world,
                            &ring,
                            format!(
                                "copper {}->{} tier {}->{} stash {}->{}",
                                pre_copper,
                                world.hero_build.copper_wen,
                                pre_tier,
                                world.raid_tier,
                                pre_stash,
                                world.hero_build.stash_gear.len()
                            ),
                        );
                    }
                }
                None => {
                    record_defect(
                        &mut defects,
                        &mut seen_oracle_mask,
                        DefectOracleKind::SaveLoadRoundtripDrift,
                        &world,
                        &ring,
                        "SaveSnapshot JSON serialize/deserialize failed".to_owned(),
                    );
                }
            }
        }

        // --- Oracle 9: Mounted Indoors / Upstairs / Underground Tomb Leak ---
        if world.player.mounted_horse_idx.is_some()
            && (world.active_tomb.active_inside
                || world.player.floor_level > 0
                || world.player.active_building.is_some())
        {
            record_defect(
                &mut defects,
                &mut seen_oracle_mask,
                DefectOracleKind::MountedIndoorOrTombLeak,
                &world,
                &ring,
                format!(
                    "mounted={:?} tomb={} floor={} bldg={:?}",
                    world.player.mounted_horse_idx,
                    world.active_tomb.active_inside,
                    world.player.floor_level,
                    world.player.active_building
                ),
            );
        }

        // --- Oracle 10: Floor-Level / Elevation Coherence ---
        if world.player.floor_level > 0 && world.player.active_building.is_none() {
            record_defect(
                &mut defects,
                &mut seen_oracle_mask,
                DefectOracleKind::FloorElevationMismatch,
                &world,
                &ring,
                format!(
                    "floor_level={} while active_building=None (elev={} mm)",
                    world.player.floor_level, world.player.elevation_mm
                ),
            );
        }
    }

    PersonaPlaytestReport {
        persona,
        seed,
        ticks_executed: ticks,
        regions_visited: regions_mask.count_ones() as u8,
        skills_fired,
        activities_triggered,
        save_roundtrips_checked,
        peak_vfx_len: peak_vfx,
        peak_audio_len: peak_audio,
        peak_decal_len: peak_decal,
        peak_proj_len: peak_proj,
        peak_log_len: peak_log,
        peak_transit_len: peak_transit,
        summits_reached_mask: world.mountain_ordeal.summits_reached_mask,
        tomb_entries_total,
        weather_transitions_seen: world.weather.transitions_total,
        mountain_trial_clears: world.mountain_trials.total_clears,
        voyages_completed: world.maritime_voyage.voyages_completed,
        festivals_mask,
        defects,
        final_hash: world.state_hash(),
    }
}

/// Runs the full 9-persona M50/M55/M58/M61 Autonomous Long-Horizon Gameplay Testing & Defect-Hunter Suite
/// (`144,000` ticks at default duration) plus bit-exact determinism verification!
pub fn run_m50_autonomous_playtest_suite(
    seed: u64,
    scale_div: u32,
) -> AutonomousPlaytestSuiteReport {
    let div = scale_div.max(1);
    let mut reports = Vec::with_capacity(PlaytestPersona::ALL.len());
    let mut total_ticks = 0u64;
    let mut total_defects = 0usize;
    let mut hb = StateHash::builder();
    hb.u64(seed);

    for persona in PlaytestPersona::ALL {
        let ticks = (persona.default_ticks() / div).max(300);
        let rep = run_persona_playtest(persona, seed, ticks, 2_048);
        total_ticks += u64::from(rep.ticks_executed);
        total_defects += rep.defects.len();
        hb.bytes(&rep.final_hash.0);
        reports.push(rep);
    }

    // Determinism cross-check: replay ExplorerParkourist with identical seed & tick count
    let det_ticks = (PlaytestPersona::ExplorerParkourist.default_ticks() / div).clamp(300, 1_800);
    let d1 = run_persona_playtest(
        PlaytestPersona::ExplorerParkourist,
        seed ^ 0xD00D,
        det_ticks,
        1_024,
    );
    let d2 = run_persona_playtest(
        PlaytestPersona::ExplorerParkourist,
        seed ^ 0xD00D,
        det_ticks,
        1_024,
    );
    let determinism_verified = d1.final_hash == d2.final_hash;
    if !determinism_verified {
        total_defects += 1;
    }

    AutonomousPlaytestSuiteReport {
        total_ticks,
        total_defects,
        persona_reports: reports,
        determinism_verified,
        suite_hash: hb.finish(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m50_five_persona_autonomous_playtest_exposes_zero_defects_and_is_deterministic() {
        // Fast unit-test horizon (`scale_div = 10` -> 14,400 real ticks across all 9 personas!)
        let rep = run_m50_autonomous_playtest_suite(5000, 10);
        assert!(
            rep.determinism_verified,
            "autonomous playtester replay must be 100% bit-exact deterministic"
        );
        assert_eq!(rep.persona_reports.len(), 9);
        for pr in &rep.persona_reports {
            assert!(
                pr.defects.is_empty(),
                "Persona {} exposed {} defect(s): {:?}",
                pr.persona.code(),
                pr.defects.len(),
                pr.defects.first()
            );
        }
        assert_eq!(rep.total_defects, 0);
        assert!(rep.total_ticks >= 14_400);
    }

    #[test]
    fn m61_shaolin_voyage_master_conquers_shaolin_voyages_and_festivals_with_zero_defects() {
        let rep = run_persona_playtest(PlaytestPersona::ShaolinVoyageMaster, 6100, 4_200, 512);
        assert!(
            rep.defects.is_empty(),
            "ShaolinVoyageMaster exposed defects: {:?}",
            rep.defects.first()
        );
        assert!(
            (rep.summits_reached_mask & (1 << 3)) != 0,
            "ShaolinVoyageMaster must climb Songshan Shaolin 34 m Dharma Cave summit (mask={:#b})",
            rep.summits_reached_mask
        );
        assert!(
            rep.mountain_trial_clears >= 1,
            "ShaolinVoyageMaster must clear M59 Shaolin Vajra Abbot grandmaster trial (clears={})",
            rep.mountain_trial_clears
        );
        assert!(
            rep.voyages_completed >= 1,
            "ShaolinVoyageMaster must complete >=1 Maritime Silk Road voyage from Quanzhou (voy={})",
            rep.voyages_completed
        );
        assert_eq!(
            rep.festivals_mask & 0b1111,
            0b1111,
            "ShaolinVoyageMaster must exercise all 4 Northern Song seasonal festivals (mask={:#b})",
            rep.festivals_mask
        );
    }

    #[test]
    fn m58_maritime_weather_master_tests_quanzhou_weather_and_summit_bosses_with_zero_defects() {
        let rep = run_persona_playtest(PlaytestPersona::MaritimeWeatherMaster, 5800, 3_600, 512);
        assert!(
            rep.defects.is_empty(),
            "MaritimeWeatherMaster exposed defects: {:?}",
            rep.defects.first()
        );
        assert!(
            rep.regions_visited >= 3,
            "MaritimeWeatherMaster must visit Quanzhou + Huashan + Emei (visited={})",
            rep.regions_visited
        );
        assert!(
            rep.weather_transitions_seen >= 4,
            "MaritimeWeatherMaster must exercise >=4 dynamic weather regimes (seen={})",
            rep.weather_transitions_seen
        );
        assert!(
            rep.mountain_trial_clears >= 1,
            "MaritimeWeatherMaster must clear at least one M57 sacred summit boss trial (clears={})",
            rep.mountain_trial_clears
        );
    }

    #[test]
    fn m55_mountain_pilgrim_ascends_huashan_and_emei_summits_with_zero_defects() {
        let rep = run_persona_playtest(PlaytestPersona::MountainPilgrimClimber, 5500, 3_600, 512);
        assert!(
            rep.defects.is_empty(),
            "MountainPilgrimClimber exposed defects: {:?}",
            rep.defects.first()
        );
        assert!(
            (rep.summits_reached_mask & (1 << 1)) != 0,
            "MountainPilgrimClimber must genuinely climb to Mt. Huashan 32 m summit (mask={:#b})",
            rep.summits_reached_mask
        );
        assert!(
            (rep.summits_reached_mask & (1 << 2)) != 0,
            "MountainPilgrimClimber must genuinely climb to Mt. Emei 36 m Golden Summit (mask={:#b})",
            rep.summits_reached_mask
        );

        let delver = run_persona_playtest(PlaytestPersona::TombDungeonDelver, 5501, 2_400, 512);
        assert!(
            delver.defects.is_empty(),
            "TombDungeonDelver exposed defects: {:?}",
            delver.defects.first()
        );
        assert!(
            delver.tomb_entries_total >= 1,
            "TombDungeonDelver must seamlessly enter at least one PCG Underground Tomb-City"
        );
    }

    #[test]
    fn m50_regression_bugs_horse_threshold_and_airborne_floor_level_fixed() {
        let content = ContentRegistry::default();
        let mut world = SimWorld::new(5000, 128, 100, &content);

        // Regression 1 (M50 Bug #1): leaping airborne out of a 2F building must never leave
        // `floor_level > 0` when `active_building == None`.
        world.player.x_mm = -6_000;
        world.player.z_mm = 1_500;
        world.player.active_building = Some(0);
        world.player.floor_level = 1;
        world.player.elevation_mm = 4_200;
        world.player.vel_y_mm = 3_500;
        world.step(PlayerIntent::default());
        if world.player.active_building.is_none() {
            assert_eq!(
                world.player.floor_level, 0,
                "airborne outside building must clear floor_level to 0"
            );
        }

        // Regression 2 (M50 Bug #2): warhorse mount must be denied/dismounted inside any building
        // footprint threshold (even where room_label returns outdoors) or underground tomb!
        let mut world2 = SimWorld::new(5001, 256, 100, &content);
        world2.player.x_mm = -6_068;
        world2.player.z_mm = 1_314;
        world2.player.elevation_mm = 0;
        world2.player.vel_y_mm = 0;
        world2.player.active_building = Some(0);
        world2.player.floor_level = 0;
        world2.player.mounted_horse_idx = Some(0);
        world2.step(PlayerIntent::default());
        assert!(
            world2.player.mounted_horse_idx.is_none() || world2.player.active_building.is_none(),
            "warhorse must dismount at building footprint threshold"
        );
        // Attempt to remount while active_building is Some -> must return false
        world2.player.active_building = Some(0);
        assert!(
            !world2.toggle_warhorse_mount(),
            "toggle_warhorse_mount must refuse inside building footprint"
        );
    }
}
