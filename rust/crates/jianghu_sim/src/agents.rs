//! Cache-friendly Structure-of-Arrays (SoA) storage for 100,000+ Song Dynasty inhabitants
//! partitioned into 3 coupled simulation LOD tiers with a min-heap regional event ledger.

use crate::{
    kernels::{DT_60HZ_Q16, integrate_positions_q16},
    timing_wheel::HashedTimingWheel,
};
use jianghu_core::{
    ChunkCoord, Faction, RngService, RngStreamId, atan2_u16, cos_bps, rng::mix_u64, sin_bps,
};
use jianghu_world::{QINGHE_COUNTY_ID, QINGHE_ORIGIN_CHUNK, SettlementScene, SongRegionAtlas};
use std::collections::BTreeMap;

pub const DEFAULT_POPULATION: usize = 100_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SimTier {
    /// 0–80 m around player: continuous combat/steering/avoidance/witnessing every tick.
    Tier0Tactile = 0,
    /// 80–600 m district belt: staggered bucket waypoint integration using AVX2/ASM.
    Tier1District = 1,
    /// > 600 m across all 23 Song circuits: zero idle per-tick work; event-driven analytical catch-up.
    Tier2Regional = 2,
}

pub const AI_IDLE: u8 = 0;
pub const AI_PATROL: u8 = 1;
pub const AI_CHASE: u8 = 2;
pub const AI_ATTACK: u8 = 3;
pub const AI_FLEE: u8 = 4;
pub const AI_GUARD: u8 = 5;
pub const AI_STUNNED: u8 = 6;
pub const AI_DEAD: u8 = 7;

pub const ANIM_IDLE: u8 = 0;
pub const ANIM_WALK: u8 = 1;
pub const ANIM_RUN: u8 = 2;
pub const ANIM_ATTACK: u8 = 3;
pub const ANIM_GUARD: u8 = 4;
pub const ANIM_DASH: u8 = 5;
pub const ANIM_DEAD: u8 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MacroEventKind {
    MarketOpen,
    GrainConvoyArrival,
    SixDoorsWarrantDispatch,
    DuskCurfewBell,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct MacroEvent {
    pub tick: u64,
    pub county_id: u16,
    pub kind: MacroEventKind,
}

/// Sparse cold record attached only to named champions, bosses, or alerted witnesses.
#[derive(Clone, Debug)]
pub struct ColdAgentDetail {
    pub title_zh: &'static str,
    pub is_boss: bool,
    pub alert_ticks: u16,
}

/// Generation-stamped uniform planar spatial grid (2 m cell grain) for O(1) neighbor lookups.
pub struct SpatialHash {
    cell_shift: u32,
    table_mask: usize,
    stamps: Vec<u32>,
    heads: Vec<i32>,
    next: Vec<i32>,
    indices: Vec<u32>,
    gen_stamp: u32,
}

impl SpatialHash {
    pub fn new(buckets_pow2: usize) -> Self {
        let cap = buckets_pow2.next_power_of_two();
        Self {
            cell_shift: 11, // 2048 mm ≈ 2.05 m cells
            table_mask: cap - 1,
            stamps: vec![0; cap],
            heads: vec![-1; cap],
            next: Vec::with_capacity(2048),
            indices: Vec::with_capacity(2048),
            gen_stamp: 1,
        }
    }

    pub fn clear(&mut self) {
        self.gen_stamp = self.gen_stamp.wrapping_add(1);
        if self.gen_stamp == 0 {
            self.stamps.fill(0);
            self.gen_stamp = 1;
        }
        self.next.clear();
        self.indices.clear();
    }

    #[inline(always)]
    fn bucket(&self, cx: i32, cz: i32) -> usize {
        let h = (cx as u32).wrapping_mul(73856093) ^ (cz as u32).wrapping_mul(19349663);
        (h as usize) & self.table_mask
    }

    #[inline(always)]
    pub fn insert(&mut self, agent_idx: u32, x_mm: i32, z_mm: i32) {
        let b = self.bucket(x_mm >> self.cell_shift, z_mm >> self.cell_shift);
        let head = if self.stamps[b] == self.gen_stamp {
            self.heads[b]
        } else {
            self.stamps[b] = self.gen_stamp;
            -1
        };
        let slot = self.indices.len() as i32;
        self.indices.push(agent_idx);
        self.next.push(head);
        self.heads[b] = slot;
    }

    #[inline(always)]
    pub fn query_rect(&self, x_mm: i32, z_mm: i32, radius_mm: i32, mut f: impl FnMut(u32)) {
        let min_cx = (x_mm - radius_mm) >> self.cell_shift;
        let max_cx = (x_mm + radius_mm) >> self.cell_shift;
        let min_cz = (z_mm - radius_mm) >> self.cell_shift;
        let max_cz = (z_mm + radius_mm) >> self.cell_shift;
        for cz in min_cz..=max_cz {
            for cx in min_cx..=max_cx {
                let b = self.bucket(cx, cz);
                if self.stamps[b] != self.gen_stamp {
                    continue;
                }
                let mut slot = self.heads[b];
                while slot >= 0 {
                    let s = slot as usize;
                    f(self.indices[s]);
                    slot = self.next[s];
                }
            }
        }
    }
}

/// Dense SoA citizen & combatant store capable of scaling past 100k–1M characters smoothly.
pub struct AgentStore {
    pub origin_chunk: ChunkCoord,
    // Hot planar coordinates relative to origin_chunk for Tier 0/1 AVX2 slices (0 for distant Tier 2 until promoted).
    pub rel_x_mm: Vec<i32>,
    pub rel_z_mm: Vec<i32>,
    /// Wave-7 (`L8`) 3D ground/floor/stair elevation (`mm`) for character-grade multi-storey rendering.
    pub elevation_mm: Vec<i32>,
    /// Wave-7 (`L8`) active interior storey (`0 = 1F/outdoor`, `1 = 2F`, `2 = 3F`).
    pub floor_level: Vec<u8>,
    /// Wave-7 (`L8`) active walkable cutaway building ID when indoors (`None` outdoors).
    pub active_building: Vec<Option<u16>>,
    /// Wave-8 (`PARITY-1`) unified indoor flag (`active_building.is_some() || macro_interior_room_at.is_some()`).
    pub is_indoors: Vec<bool>,
    /// Wave-7 (`L8`) active `CarriedPropKind as u8` held by living residents & physical logistics carriers.
    pub carried_prop: Vec<u8>,
    /// Wave-7 (`L8`) active `LiveActivityGoal as u8` for unified animation & HUD inspection.
    pub activity_goal: Vec<u8>,
    pub vel_x_mm: Vec<i32>,
    pub vel_z_mm: Vec<i32>,
    pub home_x_mm: Vec<i32>,
    pub home_z_mm: Vec<i32>,
    pub chunk_x: Vec<i32>,
    pub chunk_z: Vec<i32>,
    pub yaw_u16: Vec<u16>,
    pub anim_phase: Vec<u16>,
    pub hp: Vec<i16>,
    pub max_hp: Vec<i16>,
    pub posture: Vec<i16>,
    pub tier: Vec<u8>,
    pub faction: Vec<u8>,
    pub ai_state: Vec<u8>,
    pub anim_state: Vec<u8>,
    pub hit_flash: Vec<u8>,
    pub stun_ticks: Vec<u16>,
    pub chill_ticks: Vec<u16>,
    pub snare_ticks: Vec<u16>,
    pub burn_ticks: Vec<u16>,
    pub attack_cd: Vec<u16>,
    pub attack_windup: Vec<u8>,
    pub palette_idx: Vec<u8>,
    pub has_hat: Vec<u8>,
    // Warm demographic/regional fields
    pub seed_id: Vec<u64>,
    pub county_id: Vec<u16>,
    pub satiety: Vec<u8>,
    pub morale: Vec<u8>,
    pub last_sim_tick: Vec<u64>,
    // Dense index partitions (Tier 0 is contiguous slice 0..tier0_count; Tier 1 is tier0_count..tier1_end)
    pub tier0_count: usize,
    pub tier1_end: usize,
    pub county_ranges: Vec<(usize, usize)>,
    pub county_last_tick: Vec<u64>,
    /// M38 O(1) 4,096-slot Hashed Timing Wheel replacing `BinaryHeap<Reverse<MacroEvent>>`.
    pub macro_wheel: HashedTimingWheel<MacroEvent>,
    macro_drain_scratch: Vec<MacroEvent>,
    pub macro_events_processed: u64,
    pub cold: BTreeMap<u32, ColdAgentDetail>,
    pub spatial: SpatialHash,
}

impl AgentStore {
    pub fn generate(
        total_population: usize,
        visible_crowd_target: usize,
        atlas: &SongRegionAtlas,
        scene: &SettlementScene,
        rng: &mut RngService,
    ) -> Self {
        let total = total_population.max(256);
        let s = rng.stream(RngStreamId::AgentVariation);

        let mut store = Self {
            origin_chunk: QINGHE_ORIGIN_CHUNK,
            rel_x_mm: Vec::with_capacity(total),
            rel_z_mm: Vec::with_capacity(total),
            elevation_mm: Vec::with_capacity(total),
            floor_level: Vec::with_capacity(total),
            active_building: Vec::with_capacity(total),
            is_indoors: Vec::with_capacity(total),
            carried_prop: Vec::with_capacity(total),
            activity_goal: Vec::with_capacity(total),
            vel_x_mm: vec![0; total],
            vel_z_mm: vec![0; total],
            home_x_mm: Vec::with_capacity(total),
            home_z_mm: Vec::with_capacity(total),
            chunk_x: Vec::with_capacity(total),
            chunk_z: Vec::with_capacity(total),
            yaw_u16: Vec::with_capacity(total),
            anim_phase: Vec::with_capacity(total),
            hp: Vec::with_capacity(total),
            max_hp: Vec::with_capacity(total),
            posture: Vec::with_capacity(total),
            tier: Vec::with_capacity(total),
            faction: Vec::with_capacity(total),
            ai_state: Vec::with_capacity(total),
            anim_state: Vec::with_capacity(total),
            hit_flash: vec![0; total],
            stun_ticks: vec![0; total],
            chill_ticks: vec![0; total],
            snare_ticks: vec![0; total],
            burn_ticks: vec![0; total],
            attack_cd: vec![0; total],
            attack_windup: vec![0; total],
            palette_idx: Vec::with_capacity(total),
            has_hat: Vec::with_capacity(total),
            seed_id: Vec::with_capacity(total),
            county_id: Vec::with_capacity(total),
            satiety: Vec::with_capacity(total),
            morale: Vec::with_capacity(total),
            last_sim_tick: vec![0; total],
            tier0_count: 0,
            tier1_end: 0,
            county_ranges: vec![(0, 0); atlas.counties.len()],
            county_last_tick: vec![0; atlas.counties.len()],
            macro_wheel: HashedTimingWheel::default(),
            macro_drain_scratch: Vec::with_capacity(64),
            macro_events_processed: 0,
            cold: BTreeMap::new(),
            spatial: SpatialHash::new(2048),
        };

        // --- Curated tactical Tier 0 anchors in Qinghe Town (bandits, constables, diners, citizens) ---
        // Market guards keep the public street clear. Preserve the original
        // actor order so indices, palettes and authored roles remain stable.
        let posts = jianghu_world::qinghe::WINE_POSTS;
        let outdoor_bandits: &[(i32, i32, bool)] = &[
            (posts[0].0, posts[0].1, false),
            (posts[1].0, posts[1].1, false),
            (posts[2].0, posts[2].1, true),
            (posts[3].0, posts[3].1, false),
            (posts[4].0, posts[4].1, false),
            // Bamboo grove ambushers
            (-16_200, -4_800, false),
            (-18_400, -7_200, false),
            (-19_900, -3_900, false),
            // Wave-8 (`ODY-V8`): Relocated out of peaceful `清河酒楼` dining hall into the West
            // Outpost bamboo ambush clearing (`>= 16 m` clear of `北坊净房` & `清河酒楼`, preserving
            // exact actor count, indices, and `黑风铁面头目` captain slot!).
            (-34_600, -16_200, false),
            (-36_600, -17_800, true), // West Bamboo Ambush Captain: 黑风铁面头目
            (-38_400, -16_600, false),
            (-35_400, -19_400, false),
            (-38_200, -19_600, false),
            (-34_800, -14_800, false),
            // Northeast Stone Fortress garrison: 伏牛山寨 · 黑风堡
            (61_400, -54_200, false),
            (66_800, -54_400, false),
            (59_200, -59_600, false),
            (68_800, -59_600, false),
            (64_000, -61_800, true), // Fortress Warlord Boss: 镇山虎
            (61_200, -65_800, false),
            (66_800, -65_800, false),
            // Cutaway Fortress Armory & War-Room: 黑风堡 · 军械议事厅
            (83_800, -60_200, false),
            (86_200, -57_400, false),
            (88_400, -59_800, true), // Fortress Armory Quartermaster Boss: 黑风铁匠·爆炎校尉
            (94_400, -59_500, false),
            // Northwest Sunken Underground Palace sentinels: 昭陵秘窟 · 玄宫
            (-65_800, -52_200, false),
            (-60_200, -52_200, false),
            (-67_600, -58_600, false),
            (-58_400, -58_600, false),
            (-63_000, -61_200, true), // Underground Palace Sentinel Boss: 玄甲煞
            (-66_200, -65_800, false),
            (-59_800, -65_800, false),
            // Cutaway Subterranean Tomb Wing: 昭陵地宫 · 秘藏偏殿 (`前厅 · 兵马石室` & `内室 · 琉璃丹室`)
            (-84_600, -61_800, false),
            (-84_600, -57_200, false),
            (-87_800, -59_500, true), // Tomb Wing Stone Sentinel Boss: 玄宫护陵·石甲傀
            (-94_200, -59_500, false),
            // West Bandit Outpost stockade: 黑风外哨
            (-36_400, -30_600, false),
            (-31_600, -30_800, false),
            (-34_000, -31_800, true),
            // M12 Megaproject: 5-Chamber Stronghold Labyrinth (`黑风暗窟 · 连环迷宫`)
            (-47_400, -30_000, false),
            (-52_200, -37_600, false),
            (-55_800, -29_600, false),
            (-51_600, -22_000, false),
            (-64_600, -30_000, true), // Labyrinth Warden Boss: 黑风密探·鬼影校尉
            // M22 Stormveil-Inspired Vertical Citadel Garrison (`听风悬城 · 绝壁雄关`)
            (-128_000, -94_600, false), // Lower Barbican kill-box sentry W (`0.0 m`, strictly north of sky-bridge!)
            (-120_000, -94_600, false), // Lower Barbican kill-box sentry E (`0.0 m`, strictly north of sky-bridge!)
            (-124_000, -97_800, false), // Lower Barbican halberdier (`0.0 m`)
            (-113_500, -88_700, false), // Sky-Rampart East Bridge watchman (`4.6 m`)
            (-146_000, -98_000, false), // West Curtain-Wall Battlement guard (`4.6 m`)
            (-146_000, -114_000, false), // West Rampart watch guard (`4.6 m`)
            (-102_000, -98_000, false), // East Battlement archer/guard (`4.6 m`)
            (-124_000, -113_000, false), // Inner Keep `听风主堡` 1F guard (`4.65 m`)
            (-132_000, -138_000, false), // Summit Arena vanguard (`8.4 m`)
            (-124_000, -139_000, true), // Citadel Lord Boss: 镇关铁帅·独孤啸天 (`8.4 m`)
            // M32 Region 9 (`姑苏桃花坞`) southern Paifang apron ruffians (clear of peaceful plaza center!)
            (7_400, 181_600, false),
            (-7_200, 181_800, false),
            (2_600, 184_000, false),
        ];
        for (idx, &(bx, bz, is_boss)) in outdoor_bandits.iter().enumerate() {
            let is_citadel_lord = is_boss && bx < -100_000 && bz < -125_000;
            let hp = if is_citadel_lord {
                1_450
            } else if is_boss {
                260
            } else {
                118
            };
            let id = store.push_agent(
                QINGHE_ORIGIN_CHUNK,
                bx,
                bz,
                SimTier::Tier0Tactile,
                Faction::BlackwindBandit,
                AI_IDLE,
                hp,
                if is_boss { 12 } else { 11 },
                1,
                mix_u64(atlas.seed ^ (1000 + idx as u64)),
                QINGHE_COUNTY_ID,
            );
            if is_boss {
                let title_zh = if bx < -100_000 && bz < -125_000 {
                    "镇关铁帅·独孤啸天"
                } else if bx > 80_000 && bz < -42_000 {
                    "黑风铁匠·爆炎校尉"
                } else if bx > 46_000 && bz < -42_000 {
                    "伏牛堡主·镇山虎"
                } else if bx < -80_000 && bz < -42_000 {
                    "玄宫护陵·石甲傀"
                } else if bx < -44_000 && bz < -42_000 {
                    "玄宫镇陵·玄甲煞"
                } else if bx < -43_000 && (-42_000..=-18_000).contains(&bz) {
                    "黑风密探·鬼影校尉"
                } else if bx < -22_000 && bz < -22_000 {
                    "黑风哨长·独眼狼"
                } else {
                    "黑风铁面头目"
                };
                store.cold.insert(
                    id,
                    ColdAgentDetail {
                        title_zh,
                        is_boss: true,
                        alert_ticks: 0,
                    },
                );
            }
        }

        // 2. Six Doors constables patrolling east plaza & inside 六扇门巡亭
        let constables: &[(i32, i32)] = &[
            (11_400, 1_900),
            (13_800, 2_400),
            (16_600, 1_800),
            (9_400, 6_800),
            (13_600, -5_800),
            (16_400, -6_400),
        ];
        for (idx, &(cx, cz)) in constables.iter().enumerate() {
            let id = store.push_agent(
                QINGHE_ORIGIN_CHUNK,
                cx,
                cz,
                SimTier::Tier0Tactile,
                Faction::SixDoorsConstable,
                AI_PATROL,
                175,
                13,
                1,
                mix_u64(atlas.seed ^ (2000 + idx as u64)),
                QINGHE_COUNTY_ID,
            );
            store.cold.insert(
                id,
                ColdAgentDetail {
                    title_zh: "六扇门捕快",
                    is_boss: false,
                    alert_ticks: 0,
                },
            );
        }

        // 3. Innkeeper, merchants, diners, scholars, bridge pedestrians (flee smoothly when violence starts)
        let named_civs: &[(i32, i32, Faction)] = &[
            (-9_100, -9_100, Faction::Merchant), // Winehouse innkeeper behind/near counter
            (-9_600, -4_600, Faction::Civilian),
            (-1_200, -6_400, Faction::Scholar),
            (1_800, -7_800, Faction::Scholar),
            (2_600, 2_850, Faction::Merchant),
            (-10_400, 2_900, Faction::Merchant),
            (13_400, 3_100, Faction::Merchant),
            (-4_800, 14_200, Faction::Scholar),
            (-3_600, 16_800, Faction::Civilian),
            (-5_600, 17_900, Faction::Civilian),
            (-12_800, 7_800, Faction::Civilian),
            (-6_800, 8_400, Faction::Civilian),
            (-1_400, 8_600, Faction::Scholar),
            (6_900, 8_200, Faction::Civilian),
            (15_800, 7_900, Faction::Civilian),
            (19_400, 6_600, Faction::Merchant),
            (-19_200, 7_100, Faction::Civilian),
            (-24_400, 6_400, Faction::Civilian),
            (-4_400, 22_800, Faction::Scholar),
            (-3_200, 25_600, Faction::Civilian),
            // Scholar garden, apothecary, smithy, watchtower & training yard cast
            (28_400, -8_600, Faction::Merchant), // Huichun Apothecary herbalist
            (37_200, -7_400, Faction::Merchant), // Xuantie Blacksmith
            (26_200, 14_800, Faction::Civilian), // Bridge pedestrian
            (19_500, 31_800, Faction::Scholar),  // Lotus gazebo poet
            (13_400, 34_200, Faction::Scholar),  // Lotus garden walker
            (28_800, 34_000, Faction::Scholar),  // Lotus garden viewer
            (19_400, 24_800, Faction::Scholar),  // Moon gate scholar
            (15_800, 44_400, Faction::Scholar),  // Academy avenue
            (24_600, 44_200, Faction::Scholar),  // Academy avenue
            (31_800, 5_600, Faction::Merchant),  // Artisan lane
            (38_600, 6_400, Faction::Civilian),  // Smithy street
            (-28_600, -17_400, Faction::Monk),   // Bamboo ruined shrine monk
            (-30_800, -17_800, Faction::Monk),   // Shrine companion monk
            (-19_200, 38_400, Faction::Civilian), // Meadow villager
            (-22_400, 52_600, Faction::Civilian), // Wheat terrace farmer
            // M14 Region 2 (`西山药谷`) & Region 3 (`南岸渔港`) inhabitants
            (-27_400, -7_200, Faction::Merchant), // West Herb Valley gatherer/herbalist
            (-29_800, -6_400, Faction::Civilian), // Mountain herb picker
            (49_600, 22_000, Faction::Merchant),  // South Fishery fresh carp fishmonger
            (55_800, 22_200, Faction::Merchant),  // Lotus root vendor
            (63_200, 22_200, Faction::Merchant),  // Fishing net & salt merchant
            (50_600, 18_800, Faction::Civilian),  // Wharf fisherman
            (61_800, 18_900, Faction::Civilian),  // Sampan ferryman
            (58_200, 24_800, Faction::Scholar),   // Waterfront poet visitor
            // M20 Region 5 (`武当山 · 紫霄仙观`) Taoist sword disciples across cliff tiers
            (-100_000, 129_000, Faction::Monk), // Wudang Mountain Gate acolyte
            (-104_000, 105_000, Faction::Scholar), // 72-Steps cliff guardian
            (-119_000, 83_000, Faction::Scholar), // Zixiao Taiji Plaza sword disciple
            (-111_000, 84_000, Faction::Scholar), // Zixiao Taiji Plaza sparring disciple
            (-116_000, 80_500, Faction::Monk),  // Wudang Elder observer
            (-114_000, 61_500, Faction::Monk),  // Summit Hall Taoist master
            // M20 Region 6 (`汴京御街 · 樊楼坊市`) bustling Northern Song capital citizens
            (108_000, 112_000, Faction::Merchant), // Capital silk guild merchant
            (114_000, 112_000, Faction::Merchant), // Imperial kiln porcelain vendor
            (111_000, 100_000, Faction::Scholar),  // Imperial Academy scholar
            (108_500, 86_000, Faction::Civilian),  // Fanlou avenue patron
            (114_500, 84_000, Faction::Scholar),   // Jinming pavilion poet
            (111_000, 76_000, Faction::Civilian),  // Grand avenue stroller
            // M32 Region 9 (`姑苏桃花坞 · 醉仙楼坊`) lively market merchants, scholars, storytellers & patrons
            (-14_000, 163_800, Faction::Merchant), // Fruit & peach stall vendor (`姑苏蜜果摊`)
            (-15_200, 170_800, Faction::Merchant), // Peach-blossom wine merchant (`桃花醉酒肆`)
            (14_000, 163_200, Faction::Merchant),  // Suzhou silk-fan artisan (`吴门锦扇铺`)
            (2_200, 164_800, Faction::Scholar),    // Plaza greeting scholar (`姑苏雅士`)
            (-4_200, 160_800, Faction::Civilian),  // Jovial winehouse patron (`游侠酒客`)
            (4_200, 158_400, Faction::Scholar),    // Pavilion poet admiring blossoms
            (22_400, 166_500, Faction::Scholar),   // Storyteller on/beside `说书戏台`
            (19_400, 170_400, Faction::Civilian),  // Tea-house & stage audience patron
            (17_200, 168_200, Faction::Civilian),  // Guqin listener
            (-9_400, 168_000, Faction::Civilian),  // Market browser beside barrels
            (-24_400, 168_800, Faction::Civilian), // Orchard fruit-picker villager
            (0, 156_200, Faction::Merchant),       // Drunken-Immortal Pavilion host
        ];
        for (idx, &(px, pz, fac)) in named_civs.iter().enumerate() {
            let pal = match fac {
                Faction::Merchant => 6 + (idx as u8 % 2),
                Faction::Scholar => 8 + (idx as u8 % 3),
                Faction::Monk => 14,
                _ => idx as u8 % 6,
            };
            store.push_agent(
                QINGHE_ORIGIN_CHUNK,
                px,
                pz,
                SimTier::Tier0Tactile,
                fac,
                AI_PATROL,
                60,
                pal,
                u8::from(fac != Faction::Monk && idx % 4 == 0),
                mix_u64(atlas.seed ^ (3000 + idx as u64)),
                QINGHE_COUNTY_ID,
            );
        }

        // 3b. Extra drilling Six Doors constables on the rear muster yard
        for (idx, &(cx, cz)) in [
            (13_200, -14_600),
            (16_400, -14_800),
            (18_600, -15_400),
            (27_400, 6_800),
        ]
        .iter()
        .enumerate()
        {
            store.push_agent(
                QINGHE_ORIGIN_CHUNK,
                cx,
                cz,
                SimTier::Tier0Tactile,
                Faction::SixDoorsConstable,
                AI_PATROL,
                175,
                13,
                1,
                mix_u64(atlas.seed ^ (2500 + idx as u64)),
                QINGHE_COUNTY_ID,
            );
        }

        // 3c. Autonomous Wildlings strictly on open outer meadows, lotus banks, wheat fringes & deep forests
        //     (`>= 4.0 m` outside every Qinghe building footprint, W1 civic venue & urban street!).
        let wildlings: &[(i32, i32, Faction, i16)] = &[
            // Peaceful grazing sika deer herds (*梅花鹿*) on wide-open outer SW & SE meadows
            // (`>= 6.0 m` outside every Qinghe building, W1 venue, shell & Xinghua farmhouse!)
            (-42_400, 61_200, Faction::WildlingDeer, 65),
            (-46_200, 62_800, Faction::WildlingDeer, 65),
            (-49_800, 61_600, Faction::WildlingDeer, 65),
            (-53_400, 64_200, Faction::WildlingDeer, 65),
            (-44_600, 66_400, Faction::WildlingDeer, 65),
            (-48_800, 67_800, Faction::WildlingDeer, 65),
            (38_600, 66_200, Faction::WildlingDeer, 65),
            (43_400, 67_800, Faction::WildlingDeer, 65),
            (48_200, 66_600, Faction::WildlingDeer, 65),
            (53_800, 68_400, Faction::WildlingDeer, 65),
            // Prowling mountain wolf packs (*苍狼*) in deep southwest forest & west highland bamboo woods
            // (`>= 5.5 m` west of the SW `宋韵合院` compound and strictly outside all urban shells)
            (-60_400, 29_600, Faction::WildlingWolf, 105),
            (-63_200, 32_400, Faction::WildlingWolf, 115),
            (-59_800, 35_800, Faction::WildlingWolf, 105),
            (-64_600, 37_600, Faction::WildlingWolf, 105),
            (-61_800, 41_200, Faction::WildlingWolf, 105),
            (-34_200, -18_400, Faction::WildlingWolf, 105),
            (-36_400, -21_600, Faction::WildlingWolf, 115),
            (-33_800, -23_800, Faction::WildlingWolf, 105),
            (-36_800, -25_600, Faction::WildlingWolf, 105),
            // Territorial wild boars (*山猪*) on outer wheat fringe, deep NW bamboo slope & far SE woods
            (-56_200, 54_800, Faction::WildlingBoar, 130),
            (-58_400, 62_400, Faction::WildlingBoar, 130),
            (-56_400, 46_200, Faction::WildlingBoar, 130),
            (-38_400, -40_600, Faction::WildlingBoar, 130),
            (-34_800, -44_600, Faction::WildlingBoar, 130),
            (-76_400, -22_600, Faction::WildlingBoar, 130),
            (66_800, 46_400, Faction::WildlingBoar, 130),
            // M33 Apex Mountain Tigers (`吊睛白额猛虎`) prowling Suzhou orchard wood, Wudang & Qilian woods
            (-29_800, 177_600, Faction::WildlingTiger, 240),
            (-54_600, 44_200, Faction::WildlingTiger, 240),
            (164_500, -104_000, Faction::WildlingTiger, 260),
            (-89_500, 22_000, Faction::WildlingTiger, 240),
            // M33 Auspicious Red-Crowned Cranes (`丹顶仙鹤`) by Suzhou courtyard, Qinghe lotus pond & Crescent Oasis
            (24_800, 174_200, Faction::WildlingCrane, 55),
            (27_200, 171_800, Faction::WildlingCrane, 55),
            (17_200, 32_600, Faction::WildlingCrane, 55),
            (21_400, 35_200, Faction::WildlingCrane, 55),
            (179_400, -72_400, Faction::WildlingCrane, 55),
        ];
        for (idx, &(wx, wz, fac, hp)) in wildlings.iter().enumerate() {
            let pal = match fac {
                Faction::WildlingDeer => 15,
                Faction::WildlingWolf => 16,
                Faction::WildlingTiger => 18,
                Faction::WildlingCrane => 19,
                _ => 17,
            };
            let title = match fac {
                Faction::WildlingDeer => "林间梅花鹿",
                Faction::WildlingWolf => "苍林野狼",
                Faction::WildlingTiger => "吊睛白额猛虎",
                Faction::WildlingCrane => "丹顶仙鹤",
                _ => "山林野猪",
            };
            let id = store.push_agent(
                QINGHE_ORIGIN_CHUNK,
                wx,
                wz,
                SimTier::Tier0Tactile,
                fac,
                AI_PATROL,
                hp,
                pal,
                u8::from(idx % 2 == 0), // antler flag for deer stags / alpha flag for wolves
                mix_u64(atlas.seed ^ (4500 + idx as u64)),
                QINGHE_COUNTY_ID,
            );
            store.cold.insert(
                id,
                ColdAgentDetail {
                    title_zh: title,
                    is_boss: false,
                    alert_ticks: 0,
                },
            );
        }

        // 4. Fill remaining Tier 0 bustling town citizens (higher density in crowd-showcase mode)
        let max_t0 = total.min(2_800);
        let target_t0 = visible_crowd_target.clamp(160.min(max_t0), max_t0);
        while store.len() < target_t0 {
            let i = store.len() as u64;
            let (mut x, mut z) = if visible_crowd_target > 260 {
                // Dense Qinghe market avenues, scholar garden boulevard, artisan lanes & south road
                let band = s.range_i32(0, 5);
                match band {
                    0 => (s.range_i32(-78_000, 78_000), s.range_i32(2_400, 10_200)),
                    1 => (s.range_i32(-64_000, 64_000), s.range_i32(20_600, 23_400)),
                    2 => (s.range_i32(-62_000, 62_000), s.range_i32(41_800, 46_200)),
                    3 => (s.range_i32(-42_000, 62_000), s.range_i32(-23_000, -18_800)),
                    4 => (s.range_i32(-7_000, -1_800), s.range_i32(21_000, 68_000)),
                    _ => (s.range_i32(-54_000, 54_000), s.range_i32(-42_000, -24_000)),
                }
            } else {
                let band = s.range_i32(0, 3);
                match band {
                    0 => (s.range_i32(-48_000, 56_000), s.range_i32(6_000, 10_200)),
                    1 => (s.range_i32(-32_000, 38_000), s.range_i32(20_400, 26_000)),
                    2 => (s.range_i32(-26_000, 44_000), s.range_i32(-22_800, -15_000)),
                    _ => (s.range_i32(6_800, 36_000), s.range_i32(42_000, 45_600)),
                }
            };
            // Keep hero opening framing readable right in front of winehouse door.
            if (x + 4_400).abs() < 4_200 && (z - 5_500).abs() < 3_600 {
                x += 11_000;
            }
            scene.resolve_circle_collision(&mut x, &mut z, 360, false);
            let fac = match s.range_i32(0, 9) {
                0..=1 => Faction::Scholar,
                2..=3 => Faction::Merchant,
                _ => Faction::Civilian,
            };
            let pal = (s.next_u32() % 11) as u8;
            let hat = u8::from(s.chance_bps(2_800));
            let yaw = (s.next_u32() & 0xFFFF) as u16;
            let idx = store.push_agent(
                QINGHE_ORIGIN_CHUNK,
                x,
                z,
                SimTier::Tier0Tactile,
                fac,
                AI_PATROL,
                60,
                pal,
                hat,
                mix_u64(atlas.seed ^ (10_000 + i)),
                QINGHE_COUNTY_ID,
            );
            store.yaw_u16[idx as usize] = yaw;
            store.anim_phase[idx as usize] = (s.next_u32() & 0xFFFF) as u16;
        }
        store.tier0_count = store.len();

        // 5. Tier 1 District Abstract crowd (~2,500 minus Tier 0, ringing Qinghe 80 m..580 m)
        let qinghe_total = (atlas.counties[0].target_population as usize)
            .max(store.tier0_count + 200)
            .min(total);
        while store.len() < qinghe_total {
            let i = store.len() as u64;
            let angle = (s.next_u32() & 0xFFFF) as u16;
            let dist = s.range_i32(82_000, 560_000);
            let rx = (i64::from(cos_bps(angle)) * i64::from(dist) / 10_000) as i32;
            let rz = (i64::from(sin_bps(angle)) * i64::from(dist) / 10_000) as i32;
            let vx = (i64::from(cos_bps(angle.wrapping_add(16_384))) * 1_150 / 10_000) as i32;
            let vz = (i64::from(sin_bps(angle.wrapping_add(16_384))) * 1_150 / 10_000) as i32;
            let chunk = ChunkCoord::new(
                QINGHE_ORIGIN_CHUNK.x + rx.div_euclid(24_000),
                QINGHE_ORIGIN_CHUNK.z + rz.div_euclid(24_000),
            );
            let idx = store.push_agent(
                chunk,
                rx,
                rz,
                SimTier::Tier1District,
                Faction::Civilian,
                AI_PATROL,
                60,
                (i % 11) as u8,
                u8::from(i.is_multiple_of(3)),
                mix_u64(atlas.seed ^ (100_000 + i)),
                QINGHE_COUNTY_ID,
            ) as usize;
            store.vel_x_mm[idx] = vx;
            store.vel_z_mm[idx] = vz;
        }
        store.tier1_end = store.len();
        store.county_ranges[0] = (0, store.tier1_end);

        // 6. Tier 2 Regional Statistical inhabitants spanning all remaining 319 counties across 23 Song circuits
        let mut cursor = store.len();
        for county in atlas.counties.iter().skip(1) {
            if cursor >= total {
                break;
            }
            let start = cursor;
            let want = (county.target_population as usize).min(total - cursor);
            for local_i in 0..want {
                let h = mix_u64(atlas.seed ^ ((county.id as u64) << 32) ^ local_i as u64);
                let cx = county.center_chunk.x + (((h & 0x3F) as i32) - 32);
                let cz = county.center_chunk.z + ((((h >> 6) & 0x3F) as i32) - 32);
                let lx = ((h >> 12) % 24_000) as i32;
                let lz = ((h >> 28) % 24_000) as i32;
                store.chunk_x.push(cx);
                store.chunk_z.push(cz);
                store.rel_x_mm.push(lx);
                store.rel_z_mm.push(lz);
                store.elevation_mm.push(0);
                store.floor_level.push(0);
                store.active_building.push(None);
                store.carried_prop.push(0);
                store.activity_goal.push(0);
                store.home_x_mm.push(lx);
                store.home_z_mm.push(lz);
                store.yaw_u16.push((h >> 40) as u16);
                store.anim_phase.push((h >> 48) as u16);
                store.hp.push(60);
                store.max_hp.push(60);
                store.posture.push(50);
                store.tier.push(SimTier::Tier2Regional as u8);
                store.faction.push(Faction::Civilian as u8);
                store.ai_state.push(AI_PATROL);
                store.anim_state.push(ANIM_WALK);
                store.palette_idx.push((local_i % 11) as u8);
                store.has_hat.push(u8::from(local_i % 4 == 0));
                store.seed_id.push(h);
                store.county_id.push(county.id);
                store.satiety.push(195);
                store.morale.push(185);
            }
            cursor = store.len();
            store.county_ranges[county.id as usize] = (start, cursor);
        }
        // Top off any rounding remainder in county 1 so `store.len() == total` holds strictly.
        while store.len() < total {
            let idx = store.len() as u64;
            let h = mix_u64(atlas.seed ^ idx.wrapping_mul(0x9e37_79b9));
            let c = &atlas.counties[1];
            store.push_agent(
                c.center_chunk,
                0,
                0,
                SimTier::Tier2Regional,
                Faction::Civilian,
                AI_PATROL,
                60,
                (idx % 11) as u8,
                0,
                h,
                c.id,
            );
        }

        // Seed initial O(1) Hashed Timing Wheel macro simulation events across all 320 counties.
        for county in &atlas.counties {
            let stagger = u64::from(county.id) * 3;
            let t_open = 60 + stagger;
            store.macro_wheel.push(
                0,
                t_open,
                MacroEvent {
                    tick: t_open,
                    county_id: county.id,
                    kind: MacroEventKind::MarketOpen,
                },
            );
            let t_convoy = 240 + stagger * 2;
            store.macro_wheel.push(
                0,
                t_convoy,
                MacroEvent {
                    tick: t_convoy,
                    county_id: county.id,
                    kind: MacroEventKind::GrainConvoyArrival,
                },
            );
        }

        // Sync initial 3D elevations & interior building bindings for all Tier-0/1 Qinghe agents.
        for i in 0..store.tier0_count {
            store.sync_agent_3d_pose(i, scene);
        }
        for i in store.tier0_count..store.tier1_end {
            store.elevation_mm[i] = scene.ground_height_mm(store.rel_x_mm[i], store.rel_z_mm[i]);
        }

        store.rebuild_tier0_spatial();
        store
    }

    /// Wave-7 (`L8`): Synchronizes an agent's 3D elevation (`mm`), storey (`floor_level`), and
    /// `active_building` identically to the player using `SettlementScene::sample_stair_and_elevation`.
    pub fn sync_agent_3d_pose(&mut self, idx: usize, scene: &SettlementScene) {
        if idx >= self.rel_x_mm.len() {
            return;
        }
        let x = self.rel_x_mm[idx];
        let z = self.rel_z_mm[idx];
        let prev_b = self.active_building[idx].map(|b| b as u8);
        let prev_floor = self.floor_level[idx];
        let prev_elev = self.elevation_mm[idx];
        let cur_b = scene.building_containing(x, z).map(|b| b.id);
        self.active_building[idx] = cur_b.map(u16::from);
        let terr_y = scene.terrain_height_at(x, z, prev_elev).0;
        if let Some(bid) = cur_b {
            let start_floor = if prev_b == Some(bid) { prev_floor } else { 0 };
            let (new_floor, stair_elev_mm, on_stair) =
                scene.sample_stair_and_elevation(Some(bid), x, z, start_floor);
            self.floor_level[idx] = new_floor;
            self.elevation_mm[idx] = if new_floor > 0 || on_stair {
                stair_elev_mm
            } else {
                scene.building_base_y_mm(bid).max(terr_y)
            };
        } else {
            self.floor_level[idx] = 0;
            self.elevation_mm[idx] = terr_y;
        }
        self.is_indoors[idx] = cur_b.is_some() || scene.macro_interior_room_at(x, z).is_some();
    }

    /// Client-facing 3D elevation accessor (`mm`).
    #[inline]
    pub fn agent_elevation_mm(&self, idx: usize) -> i32 {
        self.elevation_mm.get(idx).copied().unwrap_or(0)
    }

    /// Client-facing interior storey accessor (`0 = 1F/outdoor`, `1 = 2F`, `2 = 3F`).
    #[inline]
    pub fn agent_floor_level(&self, idx: usize) -> u8 {
        self.floor_level.get(idx).copied().unwrap_or(0)
    }

    /// Client-facing cutaway building ID accessor.
    #[inline]
    pub fn agent_active_building(&self, idx: usize) -> Option<u16> {
        self.active_building.get(idx).copied().flatten()
    }

    /// Wave-8 (`PARITY-1`): Unified indoor accessor (`core cutaway building || M102 macro interior`).
    #[inline]
    pub fn agent_is_indoors(&self, idx: usize) -> bool {
        self.is_indoors.get(idx).copied().unwrap_or(false)
    }

    /// Client-facing unified carried-prop accessor for both living residents and physical carriers.
    #[inline]
    pub fn agent_carried_prop(&self, idx: usize) -> crate::life_sim::CarriedPropKind {
        crate::life_sim::CarriedPropKind::from_u8(self.carried_prop.get(idx).copied().unwrap_or(0))
    }

    /// Client-facing unified activity-goal accessor for animation and HUD inspection.
    #[inline]
    pub fn agent_activity_goal(&self, idx: usize) -> crate::life_sim::LiveActivityGoal {
        crate::life_sim::LiveActivityGoal::from_u8(
            self.activity_goal.get(idx).copied().unwrap_or(0),
        )
    }

    /// Updates an agent's unified activity goal and carried 3D prop for client rendering.
    #[inline]
    pub fn set_agent_activity(
        &mut self,
        idx: usize,
        goal: crate::life_sim::LiveActivityGoal,
        prop: crate::life_sim::CarriedPropKind,
    ) {
        if idx < self.activity_goal.len() {
            self.activity_goal[idx] = goal as u8;
            self.carried_prop[idx] = prop as u8;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn push_agent(
        &mut self,
        chunk: ChunkCoord,
        rel_x_mm: i32,
        rel_z_mm: i32,
        tier: SimTier,
        faction: Faction,
        ai_state: u8,
        hp: i16,
        palette_idx: u8,
        has_hat: u8,
        seed_id: u64,
        county_id: u16,
    ) -> u32 {
        let id = self.rel_x_mm.len() as u32;
        self.chunk_x.push(chunk.x);
        self.chunk_z.push(chunk.z);
        self.rel_x_mm.push(rel_x_mm);
        self.rel_z_mm.push(rel_z_mm);
        self.elevation_mm.push(0);
        self.floor_level.push(0);
        self.active_building.push(None);
        self.is_indoors.push(false);
        self.carried_prop.push(0);
        self.activity_goal.push(0);
        self.home_x_mm.push(rel_x_mm);
        self.home_z_mm.push(rel_z_mm);
        self.yaw_u16.push(16_384);
        self.anim_phase.push((seed_id & 0xFFFF) as u16);
        self.hp.push(hp);
        self.max_hp.push(hp);
        self.posture.push(100);
        self.tier.push(tier as u8);
        self.faction.push(faction as u8);
        self.ai_state.push(ai_state);
        self.anim_state.push(ANIM_IDLE);
        self.palette_idx.push(palette_idx);
        self.has_hat.push(has_hat);
        self.seed_id.push(seed_id);
        self.county_id.push(county_id);
        self.satiety.push(210);
        self.morale.push(200);
        id
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.rel_x_mm.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.rel_x_mm.is_empty()
    }

    #[inline]
    pub fn tier1_count(&self) -> usize {
        self.tier1_end.saturating_sub(self.tier0_count)
    }

    #[inline]
    pub fn tier2_count(&self) -> usize {
        self.len().saturating_sub(self.tier1_end)
    }

    pub fn approx_dense_bytes(&self) -> usize {
        let n = self.len();
        // Sum of hot + warm SoA element widths (bytes/agent), incl. Wave-7 3D elevation/floor/building/activity.
        n * (4 * 8 + 2 * 8 + 10 + 8 * 2 + 11)
    }

    pub fn rebuild_tier0_spatial(&mut self) {
        self.spatial.clear();
        for i in 0..self.tier0_count {
            if self.ai_state[i] != AI_DEAD {
                self.spatial
                    .insert(i as u32, self.rel_x_mm[i], self.rel_z_mm[i]);
            }
        }
    }

    /// Steps 1/8th of Tier 1 district agents each tick using the AVX2/inline-asm integrator.
    pub fn step_tier1_staggered(&mut self, tick: u64) {
        self.step_district(tick, None);
    }

    pub(crate) fn step_district(&mut self, tick: u64, scene: Option<&SettlementScene>) {
        let count = self.tier1_count();
        if count == 0 {
            return;
        }
        let buckets = 8usize;
        let bucket = (tick as usize) % buckets;
        let span = count.div_ceil(buckets);
        let lo = (self.tier0_count + bucket * span).min(self.tier1_end);
        let hi = (lo + span).min(self.tier1_end);
        if lo >= hi {
            return;
        }
        let dt = DT_60HZ_Q16 * buckets as i32;
        integrate_positions_q16(
            &mut self.rel_x_mm[lo..hi],
            &mut self.rel_z_mm[lo..hi],
            &self.vel_x_mm[lo..hi],
            &self.vel_z_mm[lo..hi],
            dt,
        );
        // Gentle orbital tether back toward home parcel when drifting > 18 m away,
        // smooth `turn_towards_u16` heading turns (`0` 1-tick 180° flips, `MOT-02`),
        // and monotonic displacement-integrated `anim_phase` (`47.5 u16/mm` -> `1.38 m` walk cycle, `N5`).
        for i in lo..hi {
            let from = (
                self.rel_x_mm[i] - (self.vel_x_mm[i].wrapping_mul(dt) >> 16),
                self.rel_z_mm[i] - (self.vel_z_mm[i].wrapping_mul(dt) >> 16),
            );
            let cur_spd = (crate::aegis_crowd::isqrt_u64(
                (i64::from(self.vel_x_mm[i]) * i64::from(self.vel_x_mm[i])
                    + i64::from(self.vel_z_mm[i]) * i64::from(self.vel_z_mm[i]))
                    as u64,
            ) as i32)
                .clamp(850, 2_400);
            let mut desired_yaw: Option<u16> = None;

            // Sparse far-field buckets normally miss Qinghe entirely.
            // Keep the original Q16 integration and only sweep near the street.
            if let Some(scene) = scene
                && jianghu_world::qinghe::on_market(self.rel_x_mm[i], self.rel_z_mm[i])
            {
                let to = (self.rel_x_mm[i], self.rel_z_mm[i]);
                let at = scene.market_step(from, to, 360, 0);
                if at != to {
                    (self.rel_x_mm[i], self.rel_z_mm[i]) = at;
                    desired_yaw = Some(atan2_u16(-self.vel_z_mm[i], -self.vel_x_mm[i]));
                }
            }
            let dx = self.home_x_mm[i] - self.rel_x_mm[i];
            let dz = self.home_z_mm[i] - self.rel_z_mm[i];
            if dx.abs() > 18_000 || dz.abs() > 18_000 {
                desired_yaw = Some(atan2_u16(dz, dx));
            }
            if let Some(target_yaw) = desired_yaw {
                // Smooth turnaround capped strictly below 22° (`2_800 u16 ≈ 15.4°`) even per 8-tick bucket!
                let next_yaw =
                    crate::life_sim::turn_towards_u16(self.yaw_u16[i], target_yaw, 2_800);
                self.yaw_u16[i] = next_yaw;
                let spd = if dx.abs() > 18_000 || dz.abs() > 18_000 {
                    1_250
                } else {
                    cur_spd
                };
                self.vel_x_mm[i] = (cos_bps(next_yaw) * spd) / 10_000;
                self.vel_z_mm[i] = (sin_bps(next_yaw) * spd) / 10_000;
            } else if self.vel_x_mm[i] != 0 || self.vel_z_mm[i] != 0 {
                let vel_yaw = atan2_u16(self.vel_z_mm[i], self.vel_x_mm[i]);
                self.yaw_u16[i] =
                    crate::life_sim::turn_towards_u16(self.yaw_u16[i], vel_yaw, 2_400);
            }

            let step_dx = i64::from(self.rel_x_mm[i] - from.0);
            let step_dz = i64::from(self.rel_z_mm[i] - from.1);
            let ds_mm =
                crate::aegis_crowd::isqrt_u64((step_dx * step_dx + step_dz * step_dz) as u64);
            if ds_mm > 0 {
                let phase_inc = ((ds_mm * 95) / 2).min(24_000) as u16;
                self.anim_phase[i] = self.anim_phase[i].wrapping_add(phase_inc);
                self.anim_state[i] = if cur_spd > 2_800 { ANIM_RUN } else { ANIM_WALK };
            } else {
                self.anim_state[i] = ANIM_IDLE;
            }
            self.last_sim_tick[i] = tick;
        }
    }

    /// Drains and re-schedules due Tier 2 macro regional events in O(1) amortized time via the
    /// 4,096-slot Hashed Timing Wheel (zero idle work per character, zero heap sift overhead).
    pub fn step_tier2_events(&mut self, tick: u64) {
        self.macro_wheel
            .drain_due(tick, &mut self.macro_drain_scratch);
        let count = self.macro_drain_scratch.len();
        for i in 0..count {
            let ev = self.macro_drain_scratch[i];
            self.macro_events_processed += 1;
            let next_tick = tick
                + match ev.kind {
                    MacroEventKind::MarketOpen => 1_800,
                    MacroEventKind::GrainConvoyArrival => 2_400,
                    MacroEventKind::SixDoorsWarrantDispatch => 3_600,
                    MacroEventKind::DuskCurfewBell => 3_600,
                };
            self.macro_wheel.push(
                tick,
                next_tick,
                MacroEvent {
                    tick: next_tick,
                    county_id: ev.county_id,
                    kind: ev.kind,
                },
            );
        }
    }

    /// Analytically catches up a Tier 2 county slice on promotion/entry across arbitrarily many ticks.
    pub fn catch_up_county(&mut self, county_id: u16, now_tick: u64) -> usize {
        let cid = county_id as usize;
        let Some(&(start, end)) = self.county_ranges.get(cid) else {
            return 0;
        };
        let prev = self.county_last_tick[cid];
        if now_tick <= prev {
            return 0;
        }
        let elapsed_minutes = ((now_tick - prev) / 3_600).min(120) as u8;
        for i in start..end {
            // Cyclic daily satiety curve representing meals consumed during off-screen schedule.
            let phase = ((self.seed_id[i] + now_tick / 900) & 0x3F) as u8;
            self.satiety[i] = 160u8
                .saturating_add(phase)
                .saturating_sub(elapsed_minutes / 4);
            self.last_sim_tick[i] = now_tick;
        }
        self.county_last_tick[cid] = now_tick;
        end - start
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::ContentRegistry;

    #[test]
    fn agent_store_cold_iterates_in_strictly_ascending_deterministic_order() {
        let content = ContentRegistry::default();
        let atlas = SongRegionAtlas::generate(42, 512, &content);
        let mut scene_rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut scene_rng);
        let mut rng_a = RngService::new(42);
        let mut rng_b = RngService::new(42);
        let store_a = AgentStore::generate(512, 96, &atlas, &scene, &mut rng_a);
        let store_b = AgentStore::generate(512, 96, &atlas, &scene, &mut rng_b);

        let keys_a: Vec<u32> = store_a.cold.keys().copied().collect();
        let keys_b: Vec<u32> = store_b.cold.keys().copied().collect();
        assert!(
            !keys_a.is_empty(),
            "cold details must contain named bosses/NPCs"
        );
        assert_eq!(keys_a, keys_b);
        assert!(
            keys_a.windows(2).all(|w| w[0] < w[1]),
            "BTreeMap cold keys must iterate in strictly ascending order"
        );
    }
}
