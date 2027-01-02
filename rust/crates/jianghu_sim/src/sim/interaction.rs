//! A press and its caption resolve the same target in the same order.
//! Indices live only for the current invocation, never across simulation
//! steps, save files or changes of region. A refusal also owns the press.
use super::*;
use crate::character_kernel::{
    CIVIC_CLINIC_FEE_WEN, CIVIC_INCENSE_FEE_WEN, CIVIC_INN_BED_FEE_WEN, CIVIC_PROVISION_BUNDLE_WEN,
    CIVIC_SUMMER_GAUZE_WEN, CIVIC_THEATER_TICKET_WEN, CIVIC_WINTER_CLOAK_WEN, CIVIC_WORK_TUNIC_WEN,
    CivicActionKind, civic_household_sku_price_wen, civic_household_sku_venue,
};
use crate::empire_transit::ConvoyStatus;
use crate::maritime_voyage::MaritimeRouteId;
use crate::mountain_trials::MountainBossKind;
use crate::open_road::RoadStop;
use crate::wuxia_boss_gauntlet::WuxiaLegendBossId;

// A preview is never an instruction. The reducer resolves the next
// press against the live world and never accepts a cached index from UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreetCue {
    Press(String),
    Light(String),
    Notice(String),
    Refused(String),
    Counter { again: bool },
    Crossing(crate::festivals::WestPier),
}

impl StreetCue {
    pub(super) fn keyboard(self) -> (bool, String) {
        use StreetCue::*;
        match self {
            Press(line) => (false, format!("［V］{line}")),
            Light(line) => (false, format!("［V / 火雷］{line}")),
            Refused(line) => (true, line),
            Notice(line) => (false, line),
            Counter { again } => (
                false,
                if again {
                    "［V］张掌柜 · 又来买酥？"
                } else {
                    "［V］张掌柜 · 问荷花酥"
                }
                .into(),
            ),
            Crossing(pier) => (false, pier.prompt().into()),
        }
    }
}

#[derive(Clone, Copy)]
enum CitadelUse {
    Shortcut(u8),
    VaultChest(u8),
    Balcony,
    IronPagodaBoss,
}

#[derive(Clone, Copy)]
enum SecretRealmInsideUse {
    Alcove(u8),
    Lever(u8),
    Exit,
    StepRoom(u8),
}

#[derive(Clone, Copy)]
enum Interaction {
    Ferry,
    Tomb(TombUse),
    OuterCryptInside(u8),
    SecretRealmInside(SecretRealmInsideUse),
    Chest(usize),
    Lever(usize),
    Beacon(usize),
    Clue(usize),
    Harvest(usize),
    Citadel(CitadelUse),
    Road(RoadStop),
    Trial(MountainBossKind),
    Voyage(MaritimeRouteId),
    Post(usize),
    Convoy(u8),
    LegendStele(WuxiaLegendBossId),
    OuterBoss(u8),
    OuterCrypt(u8),
    SecretRealmClue(u8, u8),
    SecretRealmEntrance(u8),
    BountyBoard,
    CulinaryStove,
    BanquetHall(u8),
    Festival(u8),
    NarrativeExam(u8),
    LockedGate(u8),
    CivicFixture(CivicActionKind, usize),
}

const CIVIC_ANNEX_INDEX_BASE: usize = 1 << 20;
const CIVIC_FIXTURE_REACH: i32 = 2_800;

pub(super) const LODGING: u32 = 60;
const CHEST_REACH: i32 = 3_600;

fn nearest(
    items: impl Iterator<Item = (usize, Point)>,
    origin: Point,
    radius: i32,
) -> Option<usize> {
    let limit = i64::from(radius).pow(2);
    items
        .map(|(i, p)| (d2(origin, p), i))
        .filter(|&(d, _)| d <= limit)
        .min()
        .map(|(_, i)| i)
}

impl SimWorld {
    // The reducer handles a press before refreshing the cutaway cache.
    // Resolve both endpoints from coordinates, including the first step
    // after a transfer. A roof over a chest is not its ground floor.
    fn hand_room(&self) -> Option<BuildingId> {
        self.scene
            .building_containing(self.player.x_mm, self.player.z_mm)
            .map(|b| b.id)
    }

    pub(super) fn clear_reach(&self, x: i32, z: i32) -> bool {
        let h = &self.player;
        !self.scene.walls.iter().any(|wall| {
            wall.floor_level == h.floor_level
                && wall.height_mm > 350
                && intersects(
                    (h.x_mm, h.z_mm),
                    (x, z),
                    (wall.min_x, wall.min_z),
                    (wall.max_x, wall.max_z),
                )
        })
    }

    fn chest_in_reach(&self) -> Option<usize> {
        self.chest_near((self.player.x_mm, self.player.z_mm), CHEST_REACH)
    }

    pub(super) fn chest_near(&self, at: Point, radius: i32) -> Option<usize> {
        let p = &self.player;
        if p.on_rooftop
            || p.vel_y_mm != 0
            || p.floor_level > 0
            || radius < 0
            || self.active_tomb.active_inside
        {
            return None;
        }
        // Reject by range before asking which room owns a chest.
        let near = nearby(at);
        let chests = self.scene.chests.iter().enumerate().filter_map(|(i, c)| {
            if self.chest_opened.get(i).copied().unwrap_or(true) || !near(c.x_mm, c.z_mm, radius) {
                return None;
            }
            let room = self.scene.building_containing(c.x_mm, c.z_mm).map(|b| b.id);
            (room == self.hand_room() && self.clear_reach(c.x_mm, c.z_mm))
                .then_some((i, (c.x_mm, c.z_mm)))
        });
        nearest(chests, at, radius)
    }

    pub(super) fn beacon_in_reach(&self, at: Point, radius: i32) -> Option<usize> {
        let near = nearby(at);
        self.scene.signal_beacons.iter().position(|b| {
            (self.signal_beacons_lit & (1u8 << (b.id & 7))) == 0
                && (self.player.elevation_mm - b.y_mm).abs() <= 2_600
                && near(b.x_mm, b.z_mm, radius)
        })
    }

    pub fn nearby_chest_prompt(&self) -> Option<(bool, &'static str)> {
        let i = self.chest_in_reach()?;
        Some((self.is_chest_vault_sealed(i), self.scene.chests[i].label_zh))
    }

    fn interaction(&self) -> Option<Interaction> {
        use Interaction::*;
        let p = &self.player;
        let at = (p.x_mm, p.z_mm);
        let near = nearby(at);
        if self.lake_boat_available() {
            return Some(Ferry);
        }
        if p.on_rooftop || p.vel_y_mm != 0 {
            return None;
        }
        if let Some(t) = self.tomb_use() {
            return Some(Tomb(t));
        }
        if self.active_tomb.active_inside {
            return None;
        }
        if let Some(cid) = self.outer_bosses_crypts.active_crypt_idx {
            return Some(OuterCryptInside(cid));
        }
        if let Some(inside) = self.secret_realm_inside_use() {
            return Some(SecretRealmInside(inside));
        }
        if self.secret_dungeons.is_inside() {
            return None;
        }
        if let Some(i) = self.chest_in_reach() {
            return Some(Chest(i));
        }
        let room = self.hand_room();
        let ground = p.floor_level == 0;
        if ground
            && let Some(i) = self.scene.maze_levers.iter().position(|lever| {
                let eligible = if lever.building_id == 250 {
                    room.is_none() && (p.elevation_mm - lever.y_mm).abs() <= 2_400
                } else {
                    room == Some(lever.building_id)
                };
                eligible
                    && self.maze_levers_pulled & (1u8 << lever.id) == 0
                    && near(lever.x_mm, lever.z_mm, 3_200)
            })
        {
            return Some(Lever(i));
        }
        if let Some(i) = self.beacon_in_reach(at, 3_600) {
            return Some(Beacon(i));
        }
        if let Some(i) = self.scene.clue_nodes.iter().position(|c| {
            self.hero_build.pantry.clues_found & (1u8 << c.id) == 0
                && c.floor_level == p.floor_level
                && near(c.x_mm, c.z_mm, 3_400)
                && self.clear_reach(c.x_mm, c.z_mm)
        }) {
            return Some(Clue(i));
        }
        if ground {
            let nodes = self
                .scene
                .resource_nodes
                .iter()
                .enumerate()
                .filter_map(|(i, n)| {
                    (!self.node_harvested.get(i).copied().unwrap_or(true)
                        && near(n.x_mm, n.z_mm, 3400)
                        && self.clear_reach(n.x_mm, n.z_mm))
                    .then_some((i, (n.x_mm, n.z_mm)))
                });
            if let Some(i) = nearest(nodes, at, 3_400) {
                return Some(Harvest(i));
            }
        }
        if self.active_region == WorldRegionId::YanyunPass {
            let mut best: Option<(i64, CitadelUse)> = None;
            let mut offer = |x: i32, z: i32, y: i32, r: i32, y_tol: i32, target: CitadelUse| {
                let d = d2(at, (x, z));
                if (p.elevation_mm - y).abs() <= y_tol
                    && d <= i64::from(r).pow(2)
                    && best.is_none_or(|(bd, _)| d < bd)
                {
                    best = Some((d, target));
                }
            };
            for ch in &self.citadel_raid.chests {
                if !ch.opened {
                    offer(
                        ch.x_mm,
                        ch.z_mm,
                        ch.y_mm,
                        3_600,
                        3_200,
                        CitadelUse::VaultChest(ch.id),
                    );
                }
            }
            for sc in &self.citadel_raid.shortcuts {
                let r = if sc.unlocked { 2_200 } else { 4_200 };
                offer(
                    sc.x_mm,
                    sc.z_mm,
                    sc.y_mm,
                    r,
                    3_200,
                    CitadelUse::Shortcut(sc.id),
                );
            }
            for b in &self.citadel_raid.balconies {
                if !b.collapsed {
                    offer(b.x_mm, b.z_mm, b.y_mm, 4_800, 3_600, CitadelUse::Balcony);
                }
            }
            let boss = self.citadel_raid.iron_pagoda_boss;
            if !boss.defeated {
                offer(
                    boss.x_mm,
                    boss.z_mm,
                    boss.y_mm,
                    5_400,
                    3_600,
                    CitadelUse::IronPagodaBoss,
                );
            }
            if let Some((_, target)) = best {
                return Some(Citadel(target));
            }
        }
        if !ground {
            return self
                .nearby_civic_fixture(room)
                .map(|(kind, idx)| CivicFixture(kind, idx));
        }
        if room.is_none()
            && let Some(stop) = RoadStop::at(at.0, at.1)
        {
            return Some(Road(stop));
        }
        if let Some(kind) = self
            .mountain_trials
            .challenge_at(at.0, at.1, p.elevation_mm)
        {
            return Some(Trial(kind));
        }
        if self.active_region == WorldRegionId::QuanzhouPort
            && p.z_mm <= -168_000
            && self.maritime_voyage.active.is_none()
        {
            return Some(Voyage(MaritimeRouteId::from_u8(
                self.maritime_voyage.next_route_cursor,
            )));
        }
        if let Some(i) = self
            .scene
            .wayposts
            .iter()
            .position(|wp| near(wp.x_mm, wp.z_mm, 3400))
        {
            return Some(Post(i));
        }
        if let Some(id) = self.empire_transit.nearest_convoy_in_region(
            self.scene.region_at(at.0, at.1),
            at.0,
            at.1,
            9_500,
        ) {
            return Some(Convoy(id));
        }
        // M80: Legend Boss challenge steles across all 6 tiered arenas
        if self.wuxia_gauntlet.active_boss().is_none()
            && let Some(kind) = WuxiaLegendBossId::ALL.into_iter().find(|k| {
                let (cx, cz, elev) = k.arena_center_mm();
                near(cx, cz, 4_200) && (p.elevation_mm - elev).abs() <= 4_500
            })
        {
            return Some(LegendStele(kind));
        }
        // M106: Outer Wave 4–5B bespoke Frontier Bosses & Secret Underground Crypt entrances
        if let Some(idx) = self.outer_bosses_crypts.bosses.iter().position(|b| {
            b.region == self.active_region
                && !b.defeated
                && !b.engaged
                && near(b.x_mm, b.z_mm, 4_800)
                && (p.elevation_mm - b.elev_mm).abs() <= 4_500
        }) {
            return Some(OuterBoss(idx as u8));
        }
        if let Some(idx) = self.outer_bosses_crypts.crypts.iter().position(|c| {
            c.region == self.active_region
                && near(c.entrance_x_mm, c.entrance_z_mm, 3_600)
                && (p.elevation_mm - c.surface_elev_mm).abs() <= 4_500
        }) {
            return Some(OuterCrypt(idx as u8));
        }
        // Wave-22 (`W22-2`): Subtle environmental clues & disguised secret realm entrances
        for spec in &jianghu_world::SECRET_REALM_SPECS {
            if spec.region != self.active_region {
                continue;
            }
            let prog = self.secret_dungeons.progress(spec.id);
            for clue in &spec.clues {
                let bit = 1u8 << clue.clue_idx;
                if (prog.clues_inspected_mask & bit) == 0 && near(clue.x_mm, clue.z_mm, 3_600) {
                    return Some(SecretRealmClue(spec.id as u8, clue.clue_idx));
                }
            }
            if near(spec.entrance_x_mm, spec.entrance_z_mm, 3_600) {
                return Some(SecretRealmEntrance(spec.id as u8));
            }
        }
        // M95: Imperial Bounty Notice Boards (Qinghe Canal Board/Scales & Bianjing Boulevard)
        let near_bounty = (self.active_region == WorldRegionId::QingheTown
            && (near(
                jianghu_world::qinghe::BOARD.centre.0,
                jianghu_world::qinghe::BOARD.centre.1,
                2_600,
            ) || near(
                jianghu_world::qinghe::SCALES.centre.0,
                jianghu_world::qinghe::SCALES.centre.1,
                2_600,
            )))
            || (self.active_region == WorldRegionId::BianjingMetro
                && near(109_200, 110_000, 3_400));
        if near_bounty {
            return Some(BountyBoard);
        }
        // M90: Culinary Wok & Cooking Stoves (Qinghe Canal Wok/Tureen, Qixia Courtyard, or intact stove prop)
        let near_culinary = (self.active_region == WorldRegionId::QingheTown
            && (near(845, 10_650, 2_600)
                || near(1_990, 10_650, 2_600)
                || near(18_200, 25_800, 3_000)))
            || self.scene.props.iter().any(|prop| {
                !prop.is_destroyed
                    && prop.kind == PropKind::TeaKettleStove
                    && near(prop.x_mm, prop.z_mm, 2_200)
                    && self.clear_reach(prop.x_mm, prop.z_mm)
            });
        if near_culinary {
            return Some(CulinaryStove);
        }
        // M92: Seasonal Banquet Halls (Qinghe Judges Dais, Bianjing Fanlou, Lin'an Terrace, or BanquetTable)
        if self.active_region == WorldRegionId::QingheTown && near(8_700, 10_665, 2_600) {
            return Some(BanquetHall(0));
        }
        if self.active_region == WorldRegionId::BianjingMetro && near(109_700, 103_400, 3_400) {
            return Some(BanquetHall(1));
        }
        if self.active_region == WorldRegionId::LinanWestLake && near(1_862_000, 2_216_000, 3_400) {
            return Some(BanquetHall(2));
        }
        if self.scene.props.iter().any(|prop| {
            !prop.is_destroyed
                && prop.kind == PropKind::BanquetTable
                && near(prop.x_mm, prop.z_mm, 2_400)
                && self.clear_reach(prop.x_mm, prop.z_mm)
        }) {
            let venue = match self.active_region {
                WorldRegionId::BianjingMetro => 1,
                WorldRegionId::LinanWestLake => 2,
                _ => 0,
            };
            return Some(BanquetHall(venue));
        }
        // M84: Interactive Festival Stations (1=Yangzhou Lantern Boat, 2=Wishing Lantern, 3=Chabaixi, 4=Blessing)
        if self.active_region == WorldRegionId::YangzhouCanal
            && (self.festivals.boat_ride.boarded_boat_idx.is_some()
                || near(2_089_500, 668_000, 3_600))
        {
            return Some(Festival(1));
        }
        let near_wishing_lantern = (self.active_region == WorldRegionId::QingheTown
            && near(22_000, 39_500, 3_200))
            || (self.active_region == WorldRegionId::LinanWestLake
                && near(
                    jianghu_world::linan::BRAZIER.0,
                    jianghu_world::linan::BRAZIER.1,
                    3_400,
                ))
            || (self.active_region == WorldRegionId::YangzhouCanal
                && near(2_094_000, 672_500, 3_200));
        if near_wishing_lantern {
            return Some(Festival(2));
        }
        let near_chabaixi = (self.active_region == WorldRegionId::QingheTown
            && near(28_500, 43_200, 3_400))
            || (self.active_region == WorldRegionId::YangzhouCanal
                && near(2_086_800, 666_500, 3_400))
            || (self.active_region == WorldRegionId::LinanWestLake
                && near(1_868_000, 2_212_000, 3_400));
        if near_chabaixi {
            return Some(Festival(3));
        }
        let near_blessing = (self.active_region == WorldRegionId::QingheTown
            && near(24_500, 43_200, 2_400))
            || (self.active_region == WorldRegionId::LinanWestLake
                && near(
                    jianghu_world::linan::EAST_STONE_LANTERN.0,
                    jianghu_world::linan::EAST_STONE_LANTERN.1,
                    3_000,
                ));
        if near_blessing {
            return Some(Festival(4));
        }
        // M49: Imperial Exam Halls & Song Scholar Pavilions (`栖霞书院 / 汴京贡院 / 岳麓书院 / 白鹿洞书院`)
        if let Some(venue) = NarrativeExamVenue::ALL.into_iter().find(|v| {
            v.region() == self.active_region && {
                let (vx, vz) = v.anchor_mm();
                near(vx, vz, v.interact_radius_mm())
            }
        }) {
            return Some(NarrativeExam(venue as u8));
        }
        // A closed gate explains a blocked path. Never let this replace
        // the preview of a reachable action.
        let unlocked = self.unlocked_gate_mask();
        if let Some(gate) = self.scene.maze_gates.iter().find_map(|g| {
            let eligible = if g.building_id == 250 {
                room.is_none() && p.elevation_mm < 2200
            } else {
                room == Some(g.building_id)
            };
            (unlocked & (1u8 << (g.id & 7)) == 0
                && eligible
                && near((g.min_x + g.max_x) / 2, (g.min_z + g.max_z) / 2, 3200))
            .then_some(LockedGate(g.id))
        }) {
            return Some(gate);
        }
        // Wave-8 (`PARITY-3`): Unified Qinghe W1 & outer-city `MacroCivicAnnex` fixtures at the
        // strict tail of `interaction()` so zero existing interaction precedences change!
        self.nearby_civic_fixture(room)
            .map(|(kind, idx)| CivicFixture(kind, idx))
    }

    fn nearby_civic_fixture(&self, room: Option<BuildingId>) -> Option<(CivicActionKind, usize)> {
        let p = &self.player;
        let at = (p.x_mm, p.z_mm);
        let limit = i64::from(CIVIC_FIXTURE_REACH).pow(2);
        let mut best: Option<(u8, i64, CivicActionKind, usize)> = None;
        let needs_handwash = self.player_needs.needs_handwash;

        for (idx, prop) in self.scene.props.iter().enumerate() {
            if prop.is_destroyed || prop.floor_level != p.floor_level || prop.building_id != room {
                continue;
            }
            let Some(kind) = CivicActionKind::from_prop_kind(prop.kind) else {
                continue;
            };
            let dist = d2(at, (prop.x_mm, prop.z_mm));
            // Wave-11 (`P3.2`): Inside a room, prioritize primary civic fixtures (`BathSteamTub`,
            // `TimberLatrineStall`, `InnBed`) over entrance utility basins (`WashBasinStand`,
            // `WaterCistern`), while honoring post-latrine handwashing when `needs_handwash` is set.
            let tier: u8 = if room.is_some() {
                if (prop.kind == PropKind::WashBasinStand && needs_handwash)
                    || matches!(
                        prop.kind,
                        PropKind::BathSteamTub | PropKind::TimberLatrineStall | PropKind::InnBed
                    )
                {
                    0
                } else if matches!(prop.kind, PropKind::WashBasinStand | PropKind::WaterCistern) {
                    2
                } else {
                    1
                }
            } else {
                1
            };
            if dist <= limit
                && self.clear_reach(prop.x_mm, prop.z_mm)
                && best.is_none_or(|(bt, bd, _, _)| (tier, dist) < (bt, bd))
            {
                best = Some((tier, dist, kind, idx));
            }
        }

        if p.floor_level == 0 {
            for (ai, annex) in self.scene.macro_civic_annexes.iter().enumerate() {
                if annex.region != self.active_region {
                    continue;
                }
                for (pi, prop) in annex.props.iter().enumerate() {
                    if pi >= 32 {
                        break;
                    }
                    let Some(kind) = CivicActionKind::from_prop_kind(prop.kind) else {
                        continue;
                    };
                    let dist = d2(at, (prop.x_mm, prop.z_mm));
                    if dist <= limit && best.is_none_or(|(bt, bd, _, _)| (1u8, dist) < (bt, bd)) {
                        best = Some((1u8, dist, kind, CIVIC_ANNEX_INDEX_BASE + (ai << 5) + pi));
                    }
                }
            }
        }

        best.map(|(_, _, kind, idx)| (kind, idx))
    }

    fn resolve_civic_fixture_meta(
        &self,
        kind: CivicActionKind,
        idx: usize,
    ) -> (
        Option<PropKind>,
        Option<crate::supply_chain::SupplyVenueId>,
        u8,
    ) {
        let prop_kind = if idx >= CIVIC_ANNEX_INDEX_BASE {
            let rel = idx - CIVIC_ANNEX_INDEX_BASE;
            let ai = rel >> 5;
            let pi = rel & 31;
            self.scene
                .macro_civic_annexes
                .get(ai)
                .and_then(|a| a.props.get(pi))
                .map(|p| p.kind)
        } else {
            self.scene.props.get(idx).map(|p| p.kind)
        };
        let is_residential_home = idx < CIVIC_ANNEX_INDEX_BASE
            && self.scene.props.get(idx).is_some_and(|p| {
                p.floor_level == 0
                    && p.building_id.is_some_and(|bid| {
                        self.scene
                            .buildings
                            .iter()
                            .any(|b| b.id == bid && b.name_zh.contains("民居"))
                    })
            });
        // Wave-11 (`P3.1` / `RC-6.1`): Both beds AND dining tables/stoves inside residential `民居`
        // dwellings route to `HouseholdQuarter` (`0文` home rest / free pantry-backed family meal),
        // never to paid street-restaurant `TavernKitchen`!
        let venue_id = if prop_kind == Some(PropKind::InnBed) {
            if is_residential_home {
                Some(crate::supply_chain::SupplyVenueId::HouseholdQuarter)
            } else {
                Some(crate::supply_chain::SupplyVenueId::TavernKitchen)
            }
        } else if is_residential_home
            && matches!(
                prop_kind,
                Some(PropKind::TeaTable | PropKind::BanquetTable | PropKind::TeaKettleStove)
            )
        {
            Some(crate::supply_chain::SupplyVenueId::HouseholdQuarter)
        } else {
            prop_kind.and_then(CivicActionKind::default_venue_for_prop)
        };
        let dish_id = match kind {
            CivicActionKind::EatMeal => self.pick_civic_meal_dish(prop_kind),
            CivicActionKind::WashAtWell => u8::from(prop_kind == Some(PropKind::WashBasinStand)),
            CivicActionKind::BuyApparel => self.pick_civic_apparel_mode(),
            CivicActionKind::BuyHouseholdSku => self.pick_civic_household_sku(),
            CivicActionKind::UseLatrine
                if self.player.x_mm > 20_000 && self.player.z_mm > 20_000 =>
            {
                // South latrine uses stall group 1 (`3..6`), north/outer uses `0..6`.
                1
            }
            _ => 0,
        };
        (prop_kind, venue_id, dish_id)
    }

    fn pick_civic_meal_dish(&self, prop_kind: Option<PropKind>) -> u8 {
        let weather_temp_c = match self.life_sim.weather {
            crate::life_sim::AmbientWeather::ClearMild => 21,
            crate::life_sim::AmbientWeather::SummerHeat => 31,
            crate::life_sim::AmbientWeather::LightRain => 16,
            crate::life_sim::AmbientWeather::CrispColdWind => 6,
        };
        let shichen =
            crate::society::SongSocietyState::shichen_index_from_solar(self.solar_hour_bps);
        let prop_salt = match prop_kind {
            Some(PropKind::TeaTable) => 0x5445_4131u64,
            Some(PropKind::BanquetTable) => 0x4241_4E51u64,
            Some(PropKind::ServingCounter) => 0x434E_5452u64,
            _ => 0x4449_5348u64,
        };
        let seed = u64::from(self.day_count).wrapping_mul(31)
            ^ u64::from(shichen)
            ^ ((self.player.x_mm / 2_000) as i64 as u64).wrapping_mul(0x517C_C1B7)
            ^ prop_salt;
        self.gastronomy.pick_available_contextual_dish_id(
            self.active_region,
            weather_temp_c,
            shichen,
            seed,
        )
    }

    fn pick_civic_apparel_mode(&self) -> u8 {
        use crate::life_sim::AmbientWeather;
        use crate::supply_chain::{SupplyCommodity, SupplyVenueId};
        let has_stock = |c: SupplyCommodity| {
            self.supply_chain
                .venues
                .venue_qty(SupplyVenueId::TextileWorkshop, c)
                > 0
        };
        if self.life_sim.weather == AmbientWeather::SummerHeat
            && !self.player_needs.has_summer_gauze
            && has_stock(SupplyCommodity::SummerGauze)
        {
            return 1;
        }
        if self.life_sim.weather == AmbientWeather::CrispColdWind
            && !self.player_needs.has_winter_cloak
            && has_stock(SupplyCommodity::WinterCloaks)
        {
            return 0;
        }
        if self.player_needs.apparel_wear_bps < 5_400 && has_stock(SupplyCommodity::WorkTunics) {
            return 2;
        }
        if self.life_sim.weather == AmbientWeather::SummerHeat
            && has_stock(SupplyCommodity::SummerGauze)
        {
            return 1;
        }
        if has_stock(SupplyCommodity::WinterCloaks) {
            0
        } else if has_stock(SupplyCommodity::SummerGauze) {
            1
        } else if has_stock(SupplyCommodity::WorkTunics) {
            2
        } else {
            0
        }
    }

    fn pick_civic_household_sku(&self) -> u8 {
        use crate::supply_chain::{SupplyCommodity, SupplyVenueId};
        let stocked = |c: SupplyCommodity| {
            self.supply_chain
                .venues
                .venue_qty(SupplyVenueId::MarketStalls, c)
                > 0
                || self
                    .supply_chain
                    .venues
                    .venue_qty(civic_household_sku_venue(c), c)
                    > 0
        };
        if self.active_region != WorldRegionId::QingheTown
            && let Some(spec) = crate::trade_supply::regional_specialty_for(self.active_region)
            && stocked(spec.commodity)
        {
            return spec.commodity as u8;
        }
        const MARKET_SKUS: [SupplyCommodity; 8] = [
            SupplyCommodity::LampOil,
            SupplyCommodity::TempleIncense,
            SupplyCommodity::BambooPaper,
            SupplyCommodity::CeladonWare,
            SupplyCommodity::StationeryScrolls,
            SupplyCommodity::MusicalLutes,
            SupplyCommodity::TeaCakes,
            SupplyCommodity::AgedWine,
        ];
        let shichen =
            crate::society::SongSocietyState::shichen_index_from_solar(self.solar_hour_bps);
        let start = (usize::from(self.day_count)
            + usize::from(shichen)
            + ((self.player.x_mm / 3_000).unsigned_abs() as usize))
            % MARKET_SKUS.len();
        for off in 0..MARKET_SKUS.len() {
            let comm = MARKET_SKUS[(start + off) % MARKET_SKUS.len()];
            if stocked(comm) {
                return comm as u8;
            }
        }
        SupplyCommodity::LampOil as u8
    }

    /// Legacy text used by the track logger and keyboard clients.
    pub fn nearby_interact_prompt(&self) -> Option<(bool, String)> {
        if self.counter.phase != confection::Sale::Ready {
            return self.counter_prompt();
        }
        self.street_cue().map(StreetCue::keyboard)
    }

    /// Preview one street action including price, refusal or destination.
    /// During a sale, use `counter_report` for the live conversation.
    pub fn street_cue(&self) -> Option<StreetCue> {
        if self.counter.phase != confection::Sale::Ready {
            return None;
        }
        if let Some(cue) = self.counter_invitation() {
            return Some(cue);
        }
        use Interaction::*;
        let price = |label: &str, cost: u32| {
            if self.hero_build.copper_wen < cost {
                StreetCue::Refused(format!(
                    "{label} · 需{cost}文，还差{}文",
                    cost - self.hero_build.copper_wen
                ))
            } else {
                StreetCue::Press(format!("{label} · {cost}文"))
            }
        };
        let action = match self.interaction()? {
            Ferry => return Some(StreetCue::Crossing(self.festivals.west_pier)),
            Tomb(t) => return Some(self.describe_tomb(t)),
            OuterCryptInside(cid) => {
                let c = &self.outer_bosses_crypts.crypts[usize::from(cid)];
                let cspec = &outer_boss_crypt_specs()[usize::from(cid)].crypt;
                if c.cleared {
                    format!("沿捷径重返地面 · {}", cspec.exit_shortcut_label_zh)
                } else {
                    format!(
                        "探索外域暗窟 · {}（{}/{}室）",
                        cspec.name_zh,
                        self.outer_bosses_crypts.active_crypt_room_idx + 1,
                        c.room_count
                    )
                }
            }
            SecretRealmInside(inside) => {
                let layout = self.secret_dungeons.active_layout()?;
                match inside {
                    SecretRealmInsideUse::Alcove(aid) => {
                        let alc = layout.alcoves.get(usize::from(aid))?;
                        format!("开启秘境藏珍 · {}", alc.label_zh)
                    }
                    SecretRealmInsideUse::Lever(lid) => {
                        let lev = layout.shortcut_levers.get(usize::from(lid))?;
                        format!("拉动捷径铁掣 · {}", lev.label_zh)
                    }
                    SecretRealmInsideUse::Exit => {
                        format!("沿秘道重返地面 · {}", layout.realm.spec().name_zh)
                    }
                    SecretRealmInsideUse::StepRoom(next_r) => {
                        let rm = layout.rooms.get(usize::from(next_r))?;
                        format!("步入秘室 #{} · {}", next_r, rm.role.label_zh())
                    }
                }
            }
            Chest(i) => {
                let label = self.scene.chests[i].label_zh;
                if self.is_chest_vault_sealed(i) {
                    return Some(StreetCue::Refused(format!(
                        "封印未破 · 须斩首领方可启【{label}】"
                    )));
                }
                format!("开启 · {label}")
            }
            Lever(i) => format!("扳动机关 · {}", self.scene.maze_levers[i].label_zh),
            Beacon(i) => {
                let b = &self.scene.signal_beacons[i];
                let verb = if b.is_bell {
                    "敲响古钟"
                } else {
                    "点燃狼烟"
                };
                format!("{verb} · {}", b.label_zh)
            }
            Clue(i) => format!("勘察证物 · {}", self.scene.clue_nodes[i].title_zh),
            Harvest(i) => {
                let m = MaterialKind::from_u8(self.scene.resource_nodes[i].material_u8);
                format!("采集 · {}（{}）", m.label_zh(), m.category_zh())
            }
            Citadel(cu) => match cu {
                CitadelUse::Shortcut(id) => {
                    let sc = self.citadel_raid.shortcuts[usize::from(id)];
                    format!("镇岳轻功捷径 · {}", sc.label_zh)
                }
                CitadelUse::VaultChest(id) => {
                    let ch = self.citadel_raid.chests[usize::from(id)];
                    format!("开启镇岳战箱 · {}", ch.piece_name_zh)
                }
                CitadelUse::Balcony => "震塌敌楼木栈 · 破袭上层城垣".into(),
                CitadelUse::IronPagodaBoss => {
                    if self.citadel_raid.iron_pagoda_boss.awakened {
                        "迎战镇岳铁浮屠 · 幽冥战尊".into()
                    } else {
                        "开启铁浮屠玄陵秘门".into()
                    }
                }
            },
            Road(stop) => match stop {
                RoadStop::TeaShed => return Some(price("十里茶棚 · 用茶歇脚", stop.price())),
                RoadStop::VillageWell => "杏花村古井 · 免费汲水".into(),
            },
            Trial(kind) => format!("切磋 · {}", kind.name_zh()),
            Voyage(route) => {
                return Some(price(
                    &format!("租船 · {}", route.name_zh()),
                    route.charter_cost_wen(),
                ));
            }
            Post(i) => {
                let wp = &self.scene.wayposts[i];
                return Some(StreetCue::Press(format!(
                    "{} · 前往【{}】",
                    wp.name_zh,
                    wp.region.next().name_zh()
                )));
            }
            Convoy(id) => {
                let c = self.empire_transit.convoys.get(usize::from(id))?;
                if c.status == ConvoyStatus::Docking {
                    let dest = if c.macro_outbound {
                        c.dest_region
                    } else {
                        c.origin_region
                    };
                    format!("登乘渡行 · {} → 【{}】", c.name_zh, dest.name_zh())
                } else {
                    format!("押运货物 · {}（[Ctrl+V] 登乘渡行）", c.name_zh)
                }
            }
            LegendStele(kind) => {
                format!("挑战江湖宗师 · {}（{}）", kind.name_zh(), kind.tier_badge())
            }
            OuterBoss(idx) => {
                let spec = &outer_boss_crypt_specs()[usize::from(idx)].boss;
                format!(
                    "挑战外域首领 · {}（{}）",
                    spec.title_zh, spec.menpai_style_zh
                )
            }
            OuterCrypt(idx) => {
                let c = &self.outer_bosses_crypts.crypts[usize::from(idx)];
                let cspec = &outer_boss_crypt_specs()[usize::from(idx)].crypt;
                if c.discovered {
                    format!("潜入外域暗窟 · {}", cspec.name_zh)
                } else {
                    format!(
                        "触发暗窟机关（{}）· {}",
                        cspec.trigger.label_zh(),
                        cspec.name_zh
                    )
                }
            }
            SecretRealmClue(rid_u8, clue_idx) => {
                let rid = jianghu_world::SecretRealmId::from_u8(rid_u8)?;
                let clue = rid.spec().clues[usize::from(clue_idx.min(1))];
                format!("查探异象 · {}（{}）", clue.label_zh, clue.tell.label_zh())
            }
            SecretRealmEntrance(rid_u8) => {
                let rid = jianghu_world::SecretRealmId::from_u8(rid_u8)?;
                let spec = rid.spec();
                let prog = self.secret_dungeons.progress(rid);
                match prog.stage {
                    jianghu_world::DiscoveryStage::Hidden
                    | jianghu_world::DiscoveryStage::Clued => {
                        return Some(StreetCue::Notice(
                            spec.entrance_kind.sealed_hint_zh().to_owned(),
                        ));
                    }
                    jianghu_world::DiscoveryStage::Revealed => {
                        let next_code = spec
                            .expected_puzzle_step(prog.puzzle_steps_completed)
                            .unwrap_or(0);
                        format!(
                            "拨动秘门机关（{} {}/{} · {}）· {}",
                            spec.puzzle_kind.label_zh(),
                            prog.puzzle_steps_completed,
                            spec.puzzle_step_count,
                            spec.puzzle_kind.step_label_zh(next_code),
                            spec.name_zh
                        )
                    }
                    jianghu_world::DiscoveryStage::Unsealed => {
                        format!("潜入隐秘{} · {}", spec.archetype.label_zh(), spec.name_zh)
                    }
                }
            }
            BountyBoard => "查看御榜悬赏 · 揭榜领赏".into(),
            CulinaryStove => format!("神级庖厨灶台 · {}", self.culinary_mastery.stage.label_zh()),
            BanquetHall(venue) => format!(
                "御宴食神大会 · {}",
                crate::banquet_tournament::BanquetVenueId::from_u8(venue).name_zh()
            ),
            Festival(act) => match act {
                1 => {
                    if self.festivals.boat_ride.boarded_boat_idx.is_some() {
                        "画舫灯船 · 靠岸下船".into()
                    } else {
                        "画舫灯船 · 登船夜游".into()
                    }
                }
                2 => format!(
                    "放飞祈福河灯 · {}",
                    self.festivals.selected_blessing.label_zh()
                ),
                3 => format!(
                    "茶百戏点茶 · 第{}击拂",
                    (self.festivals.chabaixi_player.whisk_stage % 3) + 1
                ),
                _ => format!(
                    "切换祈福愿景 · 当前「{}」",
                    self.festivals.selected_blessing.label_zh()
                ),
            },
            NarrativeExam(venue_u8) => {
                let venue = NarrativeExamVenue::from_u8(venue_u8);
                let passed = self.narrative_exam.passed_count();
                let total = crate::narrative_exam::EXAM_INVARIANT_COUNT;
                format!(
                    "科举策试 · {}（当前：{} {passed}/{total}）",
                    venue.name_zh(),
                    self.narrative_exam.title().label_zh(),
                )
            }
            LockedGate(id) => {
                return Some(StreetCue::Refused(match id {
                    2 => "玄铁城门紧锁 · 绕西崖扳动「瓮城绞盘掣」或踩「镇关踏石掣」".into(),
                    3 => "天堡秘库紧锁 · 踩「玉阶龙纹踏板」或扳「东崖机括掣」".into(),
                    _ => format!(
                        "玄铁闸门紧锁 · 须扳动南北双掣（{}/2）",
                        (self.maze_levers_pulled & 3).count_ones()
                    ),
                }));
            }
            CivicFixture(kind, idx) => {
                let (prop_kind, venue_id, dish_id) = self.resolve_civic_fixture_meta(kind, idx);
                match kind {
                    CivicActionKind::BatheInTub => {
                        let bh = &self.supply_chain.bathhouse;
                        if bh.charcoal_units < 1 || bh.water_units < 2 || bh.soapberry_units < 1 {
                            return Some(StreetCue::Refused(
                                "清泉混堂 · 炭水皂角暂罄，无法热水沐浴".into(),
                            ));
                        }
                        let label = if bh.mugwort_herb_units > 0 {
                            "清泉混堂 · 艾草药泉沐浴"
                        } else {
                            "清泉混堂 · 热水沐浴"
                        };
                        return Some(price(label, bh.bath_fee_wen));
                    }
                    CivicActionKind::UseLatrine => {
                        let mask = self.supply_chain.sanitation.occupied_stalls_mask;
                        let full = if dish_id == 1 {
                            (mask & 0b0011_1000) == 0b0011_1000
                        } else {
                            (mask & 0b0011_1111) == 0b0011_1111
                        };
                        if full {
                            return Some(StreetCue::Refused(
                                "净房隔间 · 隔间暂满，请于影壁外候位".into(),
                            ));
                        }
                        if self.supply_chain.sanitation.bamboo_paper_units > 0 {
                            "净房隔间 · 竹纸如厕净手".into()
                        } else {
                            "净房隔间 · 如厕净手".into()
                        }
                    }
                    CivicActionKind::WashAtWell => crate::character_kernel::wash_fixture_prompt_zh(
                        prop_kind,
                        self.player_needs.needs_handwash,
                    )
                    .into(),
                    CivicActionKind::WatchPerformance => {
                        return Some(price("勾栏戏台 · 购票听戏", CIVIC_THEATER_TICKET_WEN));
                    }
                    CivicActionKind::BuyApparel => {
                        let (comm, fee, empty_msg, buy_label) = match dish_id {
                            1 => (
                                crate::supply_chain::SupplyCommodity::SummerGauze,
                                CIVIC_SUMMER_GAUZE_WEN,
                                "锦绣布庄 · 蝉翼暑纱衣暂罄，待织造补货",
                                "锦绣布庄 · 置办蝉翼暑纱衣",
                            ),
                            2 => (
                                crate::supply_chain::SupplyCommodity::WorkTunics,
                                CIVIC_WORK_TUNIC_WEN,
                                "锦绣布庄 · 青布工衣暂罄，待缝制补货",
                                "锦绣布庄 · 置办青布工衣",
                            ),
                            _ => (
                                crate::supply_chain::SupplyCommodity::WinterCloaks,
                                CIVIC_WINTER_CLOAK_WEN,
                                "锦绣布庄 · 宋锦寒氅暂罄，待织造补货",
                                "锦绣布庄 · 置办宋锦寒氅",
                            ),
                        };
                        if self
                            .supply_chain
                            .venues
                            .venue_qty(crate::supply_chain::SupplyVenueId::TextileWorkshop, comm)
                            == 0
                        {
                            return Some(StreetCue::Refused(empty_msg.into()));
                        }
                        return Some(price(buy_label, fee));
                    }
                    CivicActionKind::ClinicTreatment => {
                        if self.supply_chain.venues.venue_qty(
                            crate::supply_chain::SupplyVenueId::ApothecaryHall,
                            crate::supply_chain::SupplyCommodity::HealingElixirs,
                        ) == 0
                        {
                            return Some(StreetCue::Refused(
                                "回春堂 · 汤药暂罄，待炮制补货".into(),
                            ));
                        }
                        return Some(price("回春堂 · 诊脉服药", CIVIC_CLINIC_FEE_WEN));
                    }
                    CivicActionKind::EatMeal => {
                        if venue_id == Some(crate::supply_chain::SupplyVenueId::HouseholdQuarter) {
                            let has_pantry = self
                                .supply_chain
                                .pantries
                                .slots
                                .iter()
                                .any(|s| s.grain_units > 0 && s.fuel_units > 0);
                            if !has_pantry {
                                return Some(StreetCue::Refused(
                                    "安居私厨 · 家厨粮薪暂罄，请先赴市集采买".into(),
                                ));
                            }
                            "安居私厨 · 家常便饭".into()
                        } else {
                            let di =
                                usize::from(dish_id).min(crate::gastronomy::SONG_DISH_COUNT - 1);
                            if self.gastronomy.dish_stock[di] == 0 {
                                return Some(StreetCue::Refused(
                                    "坊市食肆 · 菜肴暂罄，待灶台补烹".into(),
                                ));
                            }
                            let spec = &crate::gastronomy::SONG_MENU[di];
                            return Some(price(
                                &format!("坊市食肆 · 品尝{}", spec.name_zh),
                                u32::from(spec.base_price_wen),
                            ));
                        }
                    }
                    CivicActionKind::SleepOnBed => {
                        if venue_id == Some(crate::supply_chain::SupplyVenueId::HouseholdQuarter) {
                            "安居卧榻 · 安枕养神".into()
                        } else {
                            return Some(price("客栈卧榻 · 安枕养神", CIVIC_INN_BED_FEE_WEN));
                        }
                    }
                    CivicActionKind::CraftAtStation => match prop_kind {
                        Some(PropKind::WatermillStone | PropKind::GranarySackStack) => {
                            "水磨石碾 · 碾麦制面".into()
                        }
                        Some(PropKind::SilkLoom) => "锦绣织机 · 织锦裁衣".into(),
                        Some(PropKind::ForgeAnvil) => "玄铁锻砧 · 炼钢锻刃".into(),
                        _ => "作坊工台 · 营生劳作".into(),
                    },
                    CivicActionKind::TradeAtCounter => {
                        return Some(price("坊市柜台 · 采买粮面薪炭", CIVIC_PROVISION_BUNDLE_WEN));
                    }
                    CivicActionKind::HaulCargo => "漕运脚行 · 搬运实货领工钱".into(),
                    CivicActionKind::OfferIncense => {
                        let has_incense = self.supply_chain.venues.venue_qty(
                            crate::supply_chain::SupplyVenueId::ApothecaryHall,
                            crate::supply_chain::SupplyCommodity::TempleIncense,
                        ) > 0
                            || self.supply_chain.venues.venue_qty(
                                crate::supply_chain::SupplyVenueId::MarketStalls,
                                crate::supply_chain::SupplyCommodity::TempleIncense,
                            ) > 0;
                        if !has_incense {
                            return Some(StreetCue::Refused(
                                "西竹古刹 · 线香檀炷暂罄，待药坊制香补货".into(),
                            ));
                        }
                        return Some(price("西竹古刹 · 焚香祈福", CIVIC_INCENSE_FEE_WEN));
                    }
                    CivicActionKind::BuyHouseholdSku => {
                        use crate::supply_chain::{
                            SUPPLY_COMMODITY_COUNT, SupplyCommodity, SupplyVenueId,
                        };
                        let comm = if dish_id == 0 || usize::from(dish_id) >= SUPPLY_COMMODITY_COUNT
                        {
                            SupplyCommodity::LampOil
                        } else {
                            SupplyCommodity::ALL[usize::from(dish_id)]
                        };
                        let stocked = [
                            venue_id.unwrap_or(SupplyVenueId::MarketStalls),
                            civic_household_sku_venue(comm),
                            SupplyVenueId::MarketStalls,
                        ]
                        .into_iter()
                        .any(|v| self.supply_chain.venues.venue_qty(v, comm) > 0);
                        if !stocked {
                            return Some(StreetCue::Refused(
                                "坊市摊位 · 此货暂罄，待作坊脚行补货".into(),
                            ));
                        }
                        return Some(price(
                            &format!("坊市百货 · 采买{}", comm.name_zh()),
                            civic_household_sku_price_wen(comm),
                        ));
                    }
                }
            }
        };
        Some(StreetCue::Press(action))
    }

    pub(super) fn interact_once(&mut self, intent: &mut PlayerIntent) {
        if !std::mem::take(&mut intent.interact_pressed) || intent.travel_region.is_some() {
            return;
        }
        let Some(action) = self.interaction() else {
            return;
        };
        use Interaction::*;
        match action {
            Ferry => intent.festival_action = Some(1),
            Tomb(t) => {
                self.use_tomb_target(t);
            }
            OuterCryptInside(cid) => {
                let cleared = self.outer_bosses_crypts.crypts[usize::from(cid)].cleared;
                intent.outer_boss_crypt_action.get_or_insert(if cleared {
                    OuterBossCryptIntent::ExitCrypt
                } else {
                    OuterBossCryptIntent::AdvanceCryptRoom
                });
            }
            SecretRealmInside(inside) => {
                use crate::secret_dungeons_sim::SecretDungeonIntent;
                let act = match inside {
                    SecretRealmInsideUse::Alcove(aid) => SecretDungeonIntent::LootSecretAlcove(aid),
                    SecretRealmInsideUse::Lever(lid) => {
                        SecretDungeonIntent::PullMazeShortcutLever(lid)
                    }
                    SecretRealmInsideUse::Exit => SecretDungeonIntent::ExitSecretRealm,
                    SecretRealmInsideUse::StepRoom(next_r) => {
                        SecretDungeonIntent::StepSecretRealmRoom(next_r)
                    }
                };
                intent.secret_dungeon_action.get_or_insert(act);
            }
            Chest(i) => {
                self.open_chest(i);
            }
            Lever(i) => self.pull_lever(i),
            Beacon(i) => self.light_beacon(i),
            Clue(i) => self.inspect_clue(i),
            Harvest(i) => self.gather(i),
            Citadel(cu) => {
                let act = match cu {
                    CitadelUse::Shortcut(3) => 4,
                    CitadelUse::Shortcut(_) => 1,
                    CitadelUse::Balcony => 2,
                    CitadelUse::VaultChest(_) => 3,
                    CitadelUse::IronPagodaBoss => {
                        if self.citadel_raid.iron_pagoda_boss.awakened {
                            5
                        } else {
                            4
                        }
                    }
                };
                intent.citadel_action.get_or_insert(act);
            }
            Road(stop) => {
                let Some(balance) = self.hero_build.copper_wen.checked_sub(stop.price()) else {
                    self.push_log(
                        format!("【十里茶棚】需{}文，盘缠不足", stop.price()),
                        [0.98, 0.62, 0.34],
                    );
                    return;
                };
                self.hero_build.copper_wen = balance;
                let (msg, col) = self.open_road.visit(stop);
                self.emit_audio(SimAudioKind::InnRestChime, 0., 0.78);
                self.push_log(msg, col);
            }
            Trial(kind) => {
                let (msg, rgb) = self.mountain_trials.start_trial(kind);
                let (bx, bz, by) = kind.home_mm();
                self.emit_audio(SimAudioKind::StarChartChime, 0.0, 0.90);
                self.emit_vfx(
                    SimVfxKind::QiEmpowerDome,
                    bx,
                    by + 200,
                    bz,
                    0,
                    4_600,
                    2,
                    true,
                    rgb,
                    [rgb[0] * 4.2, rgb[1] * 4.2, rgb[2] * 4.2],
                );
                self.push_log(msg, rgb);
            }
            Voyage(route) => {
                match self
                    .maritime_voyage
                    .launch_voyage(route, self.hero_build.copper_wen)
                {
                    Ok((cost, msg, rgb)) => {
                        self.hero_build.copper_wen =
                            self.hero_build.copper_wen.saturating_sub(cost);
                        self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.85);
                        self.push_log(msg, rgb);
                    }
                    Err((msg, rgb)) => {
                        self.push_log(msg, rgb);
                    }
                }
            }
            Post(i) => self.travel_to_region(self.scene.wayposts[i].region.next()),
            Convoy(id) => {
                let mode = self
                    .empire_transit
                    .convoys
                    .get(usize::from(id))
                    .map_or(0, |c| u8::from(c.status == ConvoyStatus::Docking));
                intent.convoy_action.get_or_insert((id, mode));
            }
            LegendStele(kind) => {
                intent.start_legend_duel.get_or_insert(kind as u8);
            }
            OuterBoss(idx) => {
                intent
                    .outer_boss_crypt_action
                    .get_or_insert(OuterBossCryptIntent::EngageBoss(idx));
            }
            OuterCrypt(idx) => {
                let discovered = self.outer_bosses_crypts.crypts[usize::from(idx)].discovered;
                intent.outer_boss_crypt_action.get_or_insert(if discovered {
                    OuterBossCryptIntent::EnterCrypt(idx)
                } else {
                    OuterBossCryptIntent::DiscoverCrypt(idx)
                });
            }
            SecretRealmClue(rid_u8, clue_idx) => {
                intent.secret_dungeon_action.get_or_insert(
                    crate::secret_dungeons_sim::SecretDungeonIntent::InspectSecretClue {
                        realm: rid_u8,
                        clue_idx,
                    },
                );
            }
            SecretRealmEntrance(rid_u8) => {
                if let Some(rid) = jianghu_world::SecretRealmId::from_u8(rid_u8) {
                    let prog = self.secret_dungeons.progress(rid);
                    match prog.stage {
                        jianghu_world::DiscoveryStage::Hidden
                        | jianghu_world::DiscoveryStage::Clued => {
                            self.push_log(
                                rid.spec().entrance_kind.sealed_hint_zh().to_owned(),
                                [0.86, 0.78, 0.56],
                            );
                        }
                        jianghu_world::DiscoveryStage::Revealed => {
                            if let Some(code) =
                                rid.spec().expected_puzzle_step(prog.puzzle_steps_completed)
                            {
                                intent.secret_dungeon_action.get_or_insert(
                                    crate::secret_dungeons_sim::SecretDungeonIntent::TriggerSecretPuzzleStep {
                                        realm: rid_u8,
                                        step_code: code,
                                    },
                                );
                            }
                        }
                        jianghu_world::DiscoveryStage::Unsealed => {
                            intent.secret_dungeon_action.get_or_insert(
                                crate::secret_dungeons_sim::SecretDungeonIntent::EnterSecretRealm(
                                    rid_u8,
                                ),
                            );
                        }
                    }
                }
            }
            BountyBoard => {
                intent.bounty_action.get_or_insert(40);
            }
            CulinaryStove => {
                intent.culinary_action.get_or_insert(20);
            }
            BanquetHall(venue) => {
                let act = if matches!(
                    self.banquet_tournament.phase,
                    crate::banquet_tournament::BanquetMatchPhase::Idle
                        | crate::banquet_tournament::BanquetMatchPhase::Awarded
                ) {
                    venue
                } else {
                    20
                };
                intent.banquet_action.get_or_insert(act);
            }
            Festival(act) => {
                intent.festival_action.get_or_insert(act);
            }
            NarrativeExam(venue_u8) => {
                intent.narrative_exam_action.get_or_insert(venue_u8);
            }
            LockedGate(_) => {}
            CivicFixture(kind, idx) => {
                let (_prop_kind, venue_id, dish_id) = self.resolve_civic_fixture_meta(kind, idx);
                let _ = self.execute_player_civic_action(kind, venue_id, dish_id);
            }
        }
    }
}

#[derive(Clone, Copy)]
enum TombUse {
    Enter(TombSiteId),
    Drop(usize),
    Cache(usize),
    Puzzle(usize),
    Seal,
    Mirror(u8),
    Reset,
    Leave,
    Wall(usize),
}

// For a segment and a box there are three separating axes: X, Z
// and the normal to the segment. Test the latter only after the cheap
// range checks. Integer cross products do not skip a thin partition.
fn intersects((x, z): Point, (a, b): Point, (left, top): Point, (right, bottom): Point) -> bool {
    if x.max(a) < left || x.min(a) > right || z.max(b) < top || z.min(b) > bottom {
        return false;
    }
    let dx = i64::from(a) - i64::from(x);
    let dz = i64::from(b) - i64::from(z);
    let nx = i64::from(left) + i64::from(right) - 2 * i64::from(x);
    let nz = i64::from(top) + i64::from(bottom) - 2 * i64::from(z);
    (dx * nz - dz * nx).abs()
        <= dx.abs() * (i64::from(bottom) - i64::from(top))
            + dz.abs() * (i64::from(right) - i64::from(left))
}

type Point = (i32, i32);
fn d2((x, z): Point, (a, b): Point) -> i64 {
    (i64::from(x) - i64::from(a)).pow(2) + (i64::from(z) - i64::from(b)).pow(2)
}
fn nearby((x, z): Point) -> impl Fn(i32, i32, i32) -> bool {
    move |a, b, r| d2((x, z), (a, b)) <= i64::from(r).pow(2)
}

impl SimWorld {
    fn secret_realm_inside_use(&self) -> Option<SecretRealmInsideUse> {
        let rid = self.secret_dungeons.active_realm?;
        let layout = self.secret_dungeons.active_layout()?;
        let prog = self.secret_dungeons.progress(rid);
        let near = nearby((self.player.x_mm, self.player.z_mm));
        for alc in &layout.alcoves {
            if (prog.looted_alcoves_mask & (1u8 << (alc.id & 7))) == 0
                && near(alc.x_mm, alc.z_mm, 3_200)
            {
                return Some(SecretRealmInsideUse::Alcove(alc.id));
            }
        }
        for lev in &layout.shortcut_levers {
            if (prog.shortcut_levers_mask & (1u8 << (lev.id & 7))) == 0
                && near(lev.x_mm, lev.z_mm, 3_200)
            {
                return Some(SecretRealmInsideUse::Lever(lev.id));
            }
        }
        let adj = layout.adjacent_rooms(
            self.secret_dungeons.active_room_idx,
            prog.shortcut_levers_mask,
        );
        if let Some(&unvisited) = adj
            .iter()
            .find(|&&r| (prog.visited_rooms_mask & (1u32 << u32::from(r.min(31)))) == 0)
        {
            return Some(SecretRealmInsideUse::StepRoom(unvisited));
        }
        let (ex, _, ez) = layout.entry_spawn_mm();
        if near(ex, ez, 3_400) {
            return Some(SecretRealmInsideUse::Exit);
        }
        adj.first().copied().map(SecretRealmInsideUse::StepRoom)
    }

    fn tomb_use(&self) -> Option<TombUse> {
        use TombUse::*;
        let near = nearby((self.player.x_mm, self.player.z_mm));
        let tomb = &self.active_tomb;
        if !tomb.active_inside {
            return TombSiteId::ALL
                .into_iter()
                .find(|site| {
                    let m = site.meta();
                    near(m.entrance_x_mm, m.entrance_z_mm, 3800)
                })
                .map(Enter);
        }
        let level = &tomb.layout;
        // Ranges overlap. A seal directly underfoot must win against a
        // plate further away and vice versa. For equal distances prefer
        // the first eligible object below. A breakable wall is a hint
        // only, so it cannot prevent use of any of these objects.
        let at = (self.player.x_mm, self.player.z_mm);
        let mut best = None;
        let mut offer = |x, z, r: i32, target| {
            let d = d2(at, (x, z));
            if d <= i64::from(r).pow(2) && best.is_none_or(|(dist, _)| d < dist) {
                best = Some((d, target));
            }
        };
        for (i, a) in tomb.loot_drops.iter().enumerate() {
            if !a.collected {
                offer(a.x_mm, a.z_mm, 3200, Drop(i));
            }
        }
        for (i, c) in level.chests.iter().enumerate() {
            if !c.opened {
                offer(c.x_mm, c.z_mm, 3000, Cache(i));
            }
        }
        let light = &level.light_puzzle;
        if light.seal_unlocked && !light.relic_vault_claimed {
            offer(light.seal_x_mm, light.seal_z_mm, 3200, Seal);
        }
        let mut wall = None;
        for (i, p) in level.puzzles.iter().enumerate() {
            if p.solved {
                continue;
            }
            if p.kind == TombPuzzleKind::CrackedSecretWall {
                if near(p.x_mm, p.z_mm, 3200) {
                    wall.get_or_insert(Wall(i));
                }
            } else {
                offer(p.x_mm, p.z_mm, 3200, Puzzle(i));
            }
        }
        for m in &light.mirrors {
            offer(m.x_mm, m.z_mm, 2200, Mirror(m.id));
        }
        // The irreversible reset should not pre-empt a coincident exit.
        offer(
            level.entry_spawn_x_mm,
            level.origin_z_mm - 1800,
            2800,
            Leave,
        );
        offer(
            level.reset_shrine_x_mm,
            level.reset_shrine_z_mm,
            2800,
            Reset,
        );
        best.map(|(_, action)| action).or(wall)
    }

    pub fn nearby_tomb_prompt(&self) -> Option<(bool, String)> {
        Some(self.describe_tomb(self.tomb_use()?).keyboard())
    }

    fn describe_tomb(&self, target: TombUse) -> StreetCue {
        use TombUse::*;
        let level = &self.active_tomb.layout;
        let action = match target {
            Enter(site) => {
                let m = site.meta();
                format!("潜入隐秘古墓 · {}（{}）", m.name_zh, m.subtitle_zh)
            }
            Drop(i) => {
                let d = &self.active_tomb.loot_drops[i];
                let bp = d.drop_rate_bps;
                format!(
                    "拾取 T{} 秘宝 · {}（爆率{}.{:02}%）",
                    d.tier,
                    d.label_zh,
                    bp / 100,
                    bp % 100
                )
            }
            Cache(i) => format!("开启古墓宝箱 · {}", level.chests[i].label_zh),
            Puzzle(i) => {
                let p = &level.puzzles[i];
                if p.kind == TombPuzzleKind::OilBrazier {
                    return StreetCue::Light(format!("点燃 · {}", p.label_zh));
                } else {
                    format!("触发机关 · {}", p.label_zh)
                }
            }
            Seal => "开启镜阵秘藏".into(),
            Mirror(_) => "转动铜镜".into(),
            Reset => format!(
                "归墟石龛 · 重置地宫至第 {} 轮",
                level.run_index.saturating_add(2)
            ),
            Leave => "沿石阶返回地面".into(),
            Wall(i) => {
                return StreetCue::Notice(format!("挥刃击碎 · {}", level.puzzles[i].label_zh));
            }
        };
        StreetCue::Press(action)
    }

    pub fn try_interact_tomb_dungeon(&mut self) -> bool {
        self.tomb_use()
            .is_some_and(|target| self.use_tomb_target(target))
    }

    fn use_tomb_target(&mut self, target: TombUse) -> bool {
        use TombUse::*;
        match target {
            Enter(site) => self.enter_tomb_site(site),
            Drop(i) => {
                self.collect_tomb_loot_drop(i);
                true
            }
            Cache(i) => {
                self.open_tomb_cache(i);
                true
            }
            Puzzle(i) => {
                let p = &self.active_tomb.layout.puzzles[i];
                self.solve_tomb_puzzle(i, p.kind, p.label_zh, p.x_mm, p.z_mm);
                true
            }
            Mirror(id) => {
                self.apply_tomb_mirror_action(id);
                true
            }
            Seal => {
                self.apply_tomb_mirror_action(11);
                true
            }
            Reset => self.reset_active_tomb_dungeon(),
            Leave => self.exit_tomb_dungeon(),
            Wall(_) => false,
        }
    }
}
