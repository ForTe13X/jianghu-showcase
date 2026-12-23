//! Wave-7 (`M115` / `L8`) Character-Grade Pure-Integer 3D Door-to-Door NPC Navigation,
//! `SiteNode` Occupancy Reservation Bitmasks, Player-Parity Collision/Stair Physics, and
//! Real Physical `LogisticsJobBoard` Carrier Controller (`0` floats, `0` `.sqrt()`, `0` `HashMap`).

use crate::{
    agents::{AI_DEAD, AI_FLEE, ANIM_IDLE, ANIM_WALK, AgentStore},
    life_sim::{CarriedPropKind, LiveActivityGoal, TownVenue, turn_towards_u16},
    supply_chain::{CarrierKind, CarrierOrderStatus, SupplyChainState, SupplyVenueId},
};
use jianghu_core::{atan2_u16, cos_bps, hash::StateHasher, isqrt_u64, sin_bps};
use jianghu_world::{
    SettlementNavGraph, SettlementPathPlan, SettlementScene, SiteCapability, SiteNodeKind,
    WorldRegionId,
};

/// Maximum 3D waypoints stored per navigating NPC (zero per-tick heap allocations!).
pub const MAX_NPC_WAYPOINTS: usize = 16;

/// Single 3D door-to-door waypoint in millimeter coordinates + interior storey.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NpcWaypoint3d {
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub floor_level: u8,
    pub building_id: Option<u16>,
    pub node_id: u16,
    pub is_doorway: bool,
    pub is_stair: bool,
}

/// Fixed-capacity 16-waypoint 3D path buffer for living residents & physical carriers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NpcPath3d {
    pub waypoints: [NpcWaypoint3d; MAX_NPC_WAYPOINTS],
    pub len: u8,
    pub idx: u8,
    pub target_node: Option<u16>,
    pub crosses_doorway: bool,
    pub uses_stairs: bool,
    pub crosses_bridge: bool,
}

impl Default for NpcPath3d {
    fn default() -> Self {
        Self {
            waypoints: [NpcWaypoint3d::default(); MAX_NPC_WAYPOINTS],
            len: 0,
            idx: 0,
            target_node: None,
            crosses_doorway: false,
            uses_stairs: false,
            crosses_bridge: false,
        }
    }
}

impl NpcPath3d {
    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline]
    pub const fn is_complete(&self) -> bool {
        self.idx >= self.len
    }

    #[inline]
    pub fn current(&self) -> Option<NpcWaypoint3d> {
        if self.idx < self.len {
            Some(self.waypoints[usize::from(self.idx)])
        } else {
            None
        }
    }

    #[inline]
    pub fn advance(&mut self) {
        if self.idx < self.len {
            self.idx += 1;
        }
    }

    /// True when the active or immediately preceding waypoint is a doorway portal, signalling
    /// `AegisCrowdShield::project_safe_velocity_doorway_aware` to allow smooth passing.
    #[inline]
    pub fn near_doorway(&self) -> bool {
        if self.idx < self.len && self.waypoints[usize::from(self.idx)].is_doorway {
            return true;
        }
        self.idx > 0
            && usize::from(self.idx - 1) < usize::from(self.len)
            && self.waypoints[usize::from(self.idx - 1)].is_doorway
    }

    /// Compacts a `SettlementPathPlan` into `<= 16` waypoints while strictly preserving start,
    /// goal, doorway portals, stair transitions, and bridge endpoints.
    pub fn from_plan(plan: &SettlementPathPlan, graph: &SettlementNavGraph) -> Self {
        let mut out = Self {
            target_node: plan.waypoints.last().map(|w| w.node_id),
            crosses_doorway: plan.crosses_doorway,
            uses_stairs: plan.uses_stairs,
            crosses_bridge: plan.crosses_bridge,
            ..Self::default()
        };
        let total = plan.waypoints.len();
        if total == 0 {
            return out;
        }

        let to_wp = |i: usize| -> NpcWaypoint3d {
            let w = plan.waypoints[i];
            let kind = graph
                .nodes
                .get(usize::from(w.node_id))
                .map(|n| n.kind)
                .unwrap_or(SiteNodeKind::StreetJunction);
            NpcWaypoint3d {
                x_mm: w.x_mm,
                z_mm: w.z_mm,
                y_mm: w.y_mm,
                floor_level: w.floor_level,
                building_id: w.building_id.map(u16::from),
                node_id: w.node_id,
                is_doorway: kind == SiteNodeKind::DoorwayPortal,
                is_stair: kind == SiteNodeKind::StairLanding,
            }
        };

        if total <= MAX_NPC_WAYPOINTS {
            for i in 0..total {
                out.waypoints[i] = to_wp(i);
            }
            out.len = total as u8;
            return out;
        }

        // Priority-preserve endpoints, doorway portals, bridge portals, and stair landings!
        let mut keep = vec![false; total];
        keep[0] = true;
        keep[total - 1] = true;
        let mut kept = 2usize;
        for (i, w) in plan.waypoints.iter().enumerate().take(total - 1).skip(1) {
            let kind = graph
                .nodes
                .get(usize::from(w.node_id))
                .map(|n| n.kind)
                .unwrap_or(SiteNodeKind::StreetJunction);
            let floor_change = w.floor_level != plan.waypoints[i - 1].floor_level
                || w.floor_level != plan.waypoints[i + 1].floor_level;
            if (floor_change
                || matches!(
                    kind,
                    SiteNodeKind::DoorwayPortal
                        | SiteNodeKind::StairLanding
                        | SiteNodeKind::BridgePortal
                ))
                && kept < MAX_NPC_WAYPOINTS
            {
                keep[i] = true;
                kept += 1;
            }
        }
        // Fill any remaining slots evenly along the route for smooth turns.
        if kept < MAX_NPC_WAYPOINTS {
            let rem = MAX_NPC_WAYPOINTS - kept;
            for step in 1..=rem {
                let idx = (step * (total - 1)) / (rem + 1);
                if !keep[idx] && kept < MAX_NPC_WAYPOINTS {
                    keep[idx] = true;
                    kept += 1;
                }
            }
        }
        let mut dst = 0usize;
        for (i, &k) in keep.iter().enumerate() {
            if k && dst < MAX_NPC_WAYPOINTS {
                out.waypoints[dst] = to_wp(i);
                dst += 1;
            }
        }
        out.len = dst as u8;
        out
    }

    /// Creates a direct 1-hop fallback path when already inside a room or open plaza.
    pub fn single_point(x_mm: i32, z_mm: i32, y_mm: i32, floor_level: u8) -> Self {
        let mut out = Self::default();
        out.waypoints[0] = NpcWaypoint3d {
            x_mm,
            z_mm,
            y_mm,
            floor_level,
            building_id: None,
            node_id: u16::MAX,
            is_doorway: false,
            is_stair: false,
        };
        out.len = 1;
        out
    }
}

/// Deterministic per-`SiteNode` occupancy bitmask preventing fixture/stall/bed stacking (`0` `HashMap`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SiteNodeOccupancy {
    masks: Vec<u64>,
    pub reservations_total: u64,
}

impl SiteNodeOccupancy {
    pub fn new(node_count: usize) -> Self {
        Self {
            masks: vec![0u64; node_count],
            reservations_total: 0,
        }
    }

    /// Reserves the lowest free slot bit `< capacity.clamp(1, 64)` at `node_id`.
    pub fn try_reserve(&mut self, node_id: u16, capacity: u8) -> Option<u8> {
        let idx = usize::from(node_id);
        let mask = self.masks.get_mut(idx)?;
        let cap = capacity.clamp(1, 64);
        for slot in 0..cap {
            let bit = 1u64 << slot;
            if (*mask & bit) == 0 {
                *mask |= bit;
                self.reservations_total = self.reservations_total.saturating_add(1);
                return Some(slot);
            }
        }
        None
    }

    /// Releases a previously reserved slot bit at `node_id`.
    pub fn release(&mut self, node_id: u16, slot: u8) {
        if let Some(mask) = self.masks.get_mut(usize::from(node_id))
            && slot < 64
        {
            *mask &= !(1u64 << slot);
        }
    }

    #[inline]
    pub fn occupied_count(&self, node_id: u16) -> u8 {
        self.masks
            .get(usize::from(node_id))
            .map_or(0, |m| m.count_ones() as u8)
    }

    #[inline]
    pub fn is_full(&self, node_id: u16, capacity: u8) -> bool {
        self.occupied_count(node_id) >= capacity.clamp(1, 64)
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u64(self.reservations_total).u32(self.masks.len() as u32);
        for &m in &self.masks {
            if m != 0 {
                h.u64(m);
            }
        }
    }
}

/// Real physical door-to-door logistics carrier replacing cosmetic `SUPPLY_LOOP` porters (`L5`/`L8`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveCarrierAgent {
    pub agent_idx: usize,
    pub carrier_id: u32,
    pub carrier_kind: CarrierKind,
    pub active_order_id: Option<u32>,
    pub carrying: bool,
    pub carried_prop: CarriedPropKind,
    pub purse_wen: u32,
    pub path: NpcPath3d,
    pub dwell_ticks: u16,
    pub deliveries_completed: u32,
    last_pos_mm: (i32, i32),
    stuck_ticks: u8,
    detour_ticks: u8,
    detour_sign: i8,
}

impl LiveCarrierAgent {
    pub fn new(agent_idx: usize, carrier_id: u32, carrier_kind: CarrierKind) -> Self {
        Self {
            agent_idx,
            carrier_id,
            carrier_kind,
            active_order_id: None,
            carrying: false,
            carried_prop: CarriedPropKind::None,
            purse_wen: 120,
            path: NpcPath3d::default(),
            dwell_ticks: 0,
            deliveries_completed: 0,
            last_pos_mm: (0, 0),
            stuck_ticks: 0,
            detour_ticks: 0,
            detour_sign: 1,
        }
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u32(self.carrier_id)
            .u8(self.carrier_kind as u8)
            .u32(self.active_order_id.unwrap_or(0))
            .u8(u8::from(self.carrying))
            .u8(self.carried_prop as u8)
            .u32(self.purse_wen)
            .u32(self.deliveries_completed);
    }
}

/// Character-grade 3D door-to-door navigation manager wrapping W7-1's `SettlementNavGraph`.
#[derive(Clone, Debug)]
pub struct NpcNavSystem {
    pub graph: SettlementNavGraph,
    pub occupancy: SiteNodeOccupancy,
    /// Cached Qinghe cutaway building footprints `(id, min_x, max_x, min_z, max_z)` so outdoor
    /// NPCs never snap to indoor room/fixture nodes behind solid exterior walls.
    building_boxes: Vec<(u8, i32, i32, i32, i32)>,
    pub paths_planned_total: u64,
    pub stair_transitions_total: u64,
    pub doorway_traversals_total: u64,
}

impl NpcNavSystem {
    pub fn from_scene(scene: &SettlementScene) -> Self {
        let mut graph = SettlementNavGraph::from_scene(scene);
        // Physically audit each canal bridge mouth against real scene collision (`StreetGeometry`,
        // parked `MerchantCart`s, stalls, bollards) so NPCs never route onto a bridge whose apron
        // is sealed by street props. If future layout updates clear the apron, it re-opens cleanly.
        for br in &scene.bridges {
            let mut has_clear_north_lane = false;
            let mut lx = br.min_x + 450;
            while lx <= br.max_x - 450 {
                let mut lane_clear = true;
                for &sz in &[11_400i32, 11_000, 10_600, 10_200, 9_800] {
                    let mut tx = lx;
                    let mut tz = sz;
                    let _ = scene
                        .resolve_circle_collision_at_floor(&mut tx, &mut tz, 320, true, 0, None);
                    if (tx - lx).abs() + (tz - sz).abs() > 250 {
                        lane_clear = false;
                        break;
                    }
                }
                if lane_clear {
                    has_clear_north_lane = true;
                    break;
                }
                lx += 400;
            }
            if !has_clear_north_lane {
                let bx = (br.min_x + br.max_x) / 2;
                let blocked_nodes: Vec<u16> = graph
                    .nodes
                    .iter()
                    .filter(|n| {
                        n.kind == SiteNodeKind::BridgePortal && (n.x_mm - bx).abs() <= 1_500
                    })
                    .map(|n| n.id)
                    .collect();
                for adj_list in &mut graph.adj {
                    adj_list.retain(|e| !(e.is_bridge && blocked_nodes.contains(&e.to)));
                }
                for &nid in &blocked_nodes {
                    if let Some(adj_list) = graph.adj.get_mut(usize::from(nid)) {
                        adj_list.retain(|e| !e.is_bridge);
                    }
                }
            }
        }
        let occupancy = SiteNodeOccupancy::new(graph.nodes.len());
        let building_boxes = scene
            .buildings
            .iter()
            .map(|b| (b.id, b.min_x, b.max_x, b.min_z, b.max_z))
            .collect();
        Self {
            graph,
            occupancy,
            building_boxes,
            paths_planned_total: 0,
            stair_transitions_total: 0,
            doorway_traversals_total: 0,
        }
    }

    #[inline]
    fn building_at(&self, x_mm: i32, z_mm: i32) -> Option<u8> {
        self.building_boxes
            .iter()
            .find(|&&(_, x0, x1, z0, z1)| x_mm >= x0 && x_mm <= x1 && z_mm >= z0 && z_mm <= z1)
            .map(|&(id, ..)| id)
    }

    /// True when `(x_mm, z_mm)` lies inside any indexed cutaway building footprint so indoor NPCs
    /// ALWAYS plan doorway-valid exit routes via `SettlementNavGraph` instead of straight-line walks.
    #[inline]
    pub fn is_inside_building(&self, x_mm: i32, z_mm: i32) -> bool {
        self.building_at(x_mm, z_mm).is_some()
    }

    /// Picks the nearest reachable `SiteNode` respecting outdoor/building containment so an
    /// outdoor NPC never snaps through a solid wall onto an indoor room/fixture node.
    fn nearest_reachable_node(&self, x_mm: i32, z_mm: i32, floor_level: u8) -> Option<u16> {
        let cur_b = self.building_at(x_mm, z_mm);
        self.graph
            .nodes
            .iter()
            .filter(|n| {
                n.floor_level == floor_level
                    && match cur_b {
                        Some(bid) => n.building_id == Some(bid),
                        None => n.building_id.is_none(),
                    }
            })
            .min_by_key(|n| {
                let dx = i64::from(n.x_mm - x_mm);
                let dz = i64::from(n.z_mm - z_mm);
                (isqrt_u64((dx * dx + dz * dz) as u64), n.id)
            })
            .map(|n| n.id)
            .or_else(|| self.graph.nearest_node(x_mm, z_mm, floor_level))
    }

    /// Plans a pure-integer 3D door-to-door path (`<= 16` waypoints) via `SettlementNavGraph` A*
    /// while strictly respecting outdoor/indoor building wall containment.
    #[allow(clippy::too_many_arguments)]
    pub fn plan_path_3d(
        &mut self,
        start_x_mm: i32,
        start_z_mm: i32,
        start_floor: u8,
        goal_x_mm: i32,
        goal_z_mm: i32,
        goal_floor: u8,
    ) -> Option<NpcPath3d> {
        let start_node = self.nearest_reachable_node(start_x_mm, start_z_mm, start_floor)?;
        let goal_node = self.nearest_reachable_node(goal_x_mm, goal_z_mm, goal_floor)?;
        let plan = self.graph.plan_path_between_nodes(start_node, goal_node)?;
        self.paths_planned_total = self.paths_planned_total.saturating_add(1);
        Some(NpcPath3d::from_plan(&plan, &self.graph))
    }

    /// Picks the nearest non-full `SiteNode` carrying `cap` in `region` (tie-broken by `node_id`)
    /// and plans a 3D door-to-door path to it.
    pub fn plan_to_capability(
        &mut self,
        region: WorldRegionId,
        cap: SiteCapability,
        start_x_mm: i32,
        start_z_mm: i32,
        start_floor: u8,
    ) -> Option<(u16, NpcPath3d)> {
        let start_node = self.nearest_reachable_node(start_x_mm, start_z_mm, start_floor)?;
        let goal_node = self
            .graph
            .nodes
            .iter()
            .filter(|n| {
                n.region == region
                    && n.capability == Some(cap)
                    && !self.occupancy.is_full(n.id, n.capacity)
            })
            .min_by_key(|n| {
                let dx = i64::from(n.x_mm - start_x_mm);
                let dz = i64::from(n.z_mm - start_z_mm);
                (isqrt_u64((dx * dx + dz * dz) as u64), n.id)
            })
            .or_else(|| {
                // Fallback if every slot is full: pick nearest matching capability node to queue nearby
                self.graph
                    .nearest_capability_node(region, cap, start_x_mm, start_z_mm)
                    .map(|id| &self.graph.nodes[usize::from(id)])
            })?
            .id;
        let plan = self.graph.plan_path_between_nodes(start_node, goal_node)?;
        self.paths_planned_total = self.paths_planned_total.saturating_add(1);
        Some((goal_node, NpcPath3d::from_plan(&plan, &self.graph)))
    }

    /// Maps every `SupplyVenueId` onto its real walkable Qinghe 3D `(x_mm, z_mm, floor_level)` anchor.
    pub fn supply_venue_anchor_3d(&self, venue: SupplyVenueId) -> (i32, i32, u8) {
        let cap_hint = match venue {
            SupplyVenueId::WestGrainField => return (-30_500, 7_800, 0),
            SupplyVenueId::CanalWharf => Some(SiteCapability::MarketWharf),
            SupplyVenueId::WatermillGranary => Some(SiteCapability::GrainMillGranary),
            SupplyVenueId::TavernKitchen => return (-4_400, 4_200, 0),
            SupplyVenueId::MarketStalls => return (8_200, 7_500, 0),
            SupplyVenueId::IronSmithy => Some(SiteCapability::SmithyCraft),
            SupplyVenueId::ApothecaryHall => Some(SiteCapability::ClinicApothecary),
            SupplyVenueId::TextileWorkshop => Some(SiteCapability::TextileTailor),
            SupplyVenueId::PublicBathhouse => Some(SiteCapability::BathingHygiene),
            SupplyVenueId::LatrineSanitation => Some(SiteCapability::SanitationDepot),
            SupplyVenueId::WaziTheater => Some(SiteCapability::TheaterLeisure),
            SupplyVenueId::HouseholdQuarter => Some(SiteCapability::SleepHousing),
        };
        if let Some(cap) = cap_hint
            && let Some(nid) =
                self.graph
                    .nearest_capability_node(WorldRegionId::QingheTown, cap, 0, 0)
        {
            let n = &self.graph.nodes[usize::from(nid)];
            return (n.x_mm, n.z_mm, n.floor_level);
        }
        match venue {
            SupplyVenueId::CanalWharf => (-13_100, 9_800, 0),
            SupplyVenueId::WatermillGranary => (-26_200, 27_300, 0),
            SupplyVenueId::IronSmithy => (37_200, -7_400, 0),
            SupplyVenueId::ApothecaryHall => (28_400, -8_600, 0),
            SupplyVenueId::TextileWorkshop => (50_800, -7_600, 0),
            SupplyVenueId::PublicBathhouse => (-23_400, 37_800, 0),
            SupplyVenueId::LatrineSanitation => (-20_000, -26_800, 0),
            SupplyVenueId::WaziTheater => (41_600, 35_800, 0),
            SupplyVenueId::HouseholdQuarter => (-6_200, -29_700, 0),
            _ => (0, 7_500, 0),
        }
    }

    /// Maps any `TownVenue` onto its 3D `(x_mm, z_mm, floor_level)` target for door-to-door A*.
    pub const fn town_venue_target_3d(venue: TownVenue) -> (i32, i32, u8) {
        let (x, z) = venue.pos_mm();
        let floor = match venue {
            TownVenue::WinehouseInn2F => 1,
            _ => 0,
        };
        (x, z, floor)
    }

    /// Deterministic calm street-junction stroll target near `(home_x, home_z)` replacing legacy
    /// `cycle.wrapping_mul(11_213)` random circling for unbound peaceful Tier-0 citizens (`L8`).
    pub fn calm_district_stroll_target(
        &self,
        home_x_mm: i32,
        home_z_mm: i32,
        seed_id: u64,
        tick: u64,
    ) -> (i32, i32) {
        let Some(anchor_id) = self.nearest_reachable_node(home_x_mm, home_z_mm, 0) else {
            return (home_x_mm, home_z_mm);
        };
        let anchor = &self.graph.nodes[usize::from(anchor_id)];
        let dx = i64::from(anchor.x_mm - home_x_mm);
        let dz = i64::from(anchor.z_mm - home_z_mm);
        // Only pull toward graph street nodes within 4.6 m of home so authored districts & warhorse tests hold!
        if dx * dx + dz * dz > 4_600 * 4_600 {
            return (home_x_mm, home_z_mm);
        }
        let edges = &self.graph.adj[usize::from(anchor_id)];
        let phase = ((tick / 420) + (seed_id & 0x1F)) as usize;
        if !edges.is_empty() && !phase.is_multiple_of(3) {
            let edge = edges[phase % edges.len()];
            let nb = &self.graph.nodes[usize::from(edge.to)];
            if nb.floor_level == 0 && nb.kind == SiteNodeKind::StreetJunction {
                let mx = home_x_mm + ((nb.x_mm - home_x_mm) / 4).clamp(-3_600, 3_600);
                let mz = home_z_mm + ((nb.z_mm - home_z_mm) / 4).clamp(-2_400, 2_400);
                return (mx, mz);
            }
        }
        (anchor.x_mm, anchor.z_mm)
    }

    /// Player-parity 3D character collision, smooth `DoorLeaf` traversal, and `StairDef` elevation sync.
    #[allow(clippy::too_many_arguments)]
    pub fn step_npc_character_physics(
        &mut self,
        scene: &SettlementScene,
        x_mm: &mut i32,
        z_mm: &mut i32,
        elevation_mm: &mut i32,
        floor_level: &mut u8,
        active_building: &mut Option<u16>,
        radius_mm: i32,
        allow_smooth_door_pass: bool,
    ) -> Option<usize> {
        let prev_b = active_building.map(|b| b as u8);
        let prev_floor = *floor_level;
        let bumped_door = scene.resolve_circle_collision_at_floor(
            x_mm,
            z_mm,
            radius_mm,
            allow_smooth_door_pass,
            prev_floor,
            prev_b,
        );
        if bumped_door.is_some() && allow_smooth_door_pass {
            self.doorway_traversals_total = self.doorway_traversals_total.saturating_add(1);
        }
        let cur_b = scene.building_containing(*x_mm, *z_mm).map(|b| b.id);
        *active_building = cur_b.map(u16::from);
        if let Some(bid) = cur_b {
            let start_floor = if prev_b == Some(bid) { prev_floor } else { 0 };
            let (new_floor, stair_elev_mm, on_stair) =
                scene.sample_stair_and_elevation(Some(bid), *x_mm, *z_mm, start_floor);
            if new_floor != prev_floor {
                self.stair_transitions_total = self.stair_transitions_total.saturating_add(1);
            }
            *floor_level = new_floor;
            let terr_y = scene.ground_height_mm(*x_mm, *z_mm);
            *elevation_mm = if new_floor > 0 || on_stair {
                stair_elev_mm
            } else {
                scene.building_base_y_mm(bid).max(terr_y)
            };
        } else {
            *floor_level = 0;
            *elevation_mm = scene.ground_height_mm(*x_mm, *z_mm);
        }
        bumped_door
    }

    /// Steps all physical `LiveCarrierAgent`s (`LogisticsJobBoard` claim -> pickup -> 3D path -> deliver
    /// -> real stock transfer & conserved sector wage, with lossless cancel on flee/death!).
    /// Returns desired `(vx_mm, vz_mm)` for `carrier_slot` if called inside the Tier-0 steering loop.
    pub fn step_single_carrier(
        &mut self,
        carrier: &mut LiveCarrierAgent,
        agents: &mut AgentStore,
        supply_chain: &mut SupplyChainState,
        scene: &SettlementScene,
    ) -> (i32, i32) {
        let i = carrier.agent_idx;
        if i >= agents.tier0_count {
            return (0, 0);
        }
        if agents.ai_state[i] == AI_DEAD || agents.ai_state[i] == AI_FLEE {
            if let Some(oid) = carrier.active_order_id.take() {
                let _ = supply_chain.jobs.cancel_and_return_cargo(
                    oid,
                    &mut supply_chain.venues,
                    &mut supply_chain.sanitation,
                );
            }
            carrier.carrying = false;
            carrier.carried_prop = CarriedPropKind::None;
            agents.set_agent_activity(i, LiveActivityGoal::Commuting, CarriedPropKind::None);
            return (0, 0);
        }

        let ax = agents.rel_x_mm[i];
        let az = agents.rel_z_mm[i];
        let afloor = agents.floor_level[i];

        if carrier.dwell_ticks > 0 {
            carrier.dwell_ticks -= 1;
            agents.anim_state[i] = ANIM_IDLE;
            agents.anim_phase[i] = agents.anim_phase[i].wrapping_add(240);
            return (0, 0);
        }

        // 1. Claim an open physical `CarrierOrder` if idle!
        if carrier.active_order_id.is_none() {
            let claimed = supply_chain
                .jobs
                .claim_next_open(carrier.carrier_id, carrier.carrier_kind)
                .or_else(|| {
                    let alt = match carrier.carrier_kind {
                        CarrierKind::SanitationCarrier => CarrierKind::FootPorter,
                        CarrierKind::FootPorter => CarrierKind::SanitationCarrier,
                        other => other,
                    };
                    supply_chain.jobs.claim_next_open(carrier.carrier_id, alt)
                });
            if let Some(oid) = claimed
                && let Some(ord) = supply_chain.jobs.orders.iter().find(|o| o.id == oid)
            {
                let (ox, oz, ofloor) = self.supply_venue_anchor_3d(ord.origin);
                carrier.active_order_id = Some(oid);
                carrier.carrying = false;
                carrier.carried_prop = CarriedPropKind::None;
                carrier.path = self
                    .plan_path_3d(ax, az, afloor, ox, oz, ofloor)
                    .unwrap_or_else(|| {
                        NpcPath3d::single_point(ox, oz, scene.ground_height_mm(ox, oz), ofloor)
                    });
                let goal = if ord.carrier_kind == CarrierKind::SanitationCarrier {
                    LiveActivityGoal::NightsoilSanitation
                } else {
                    LiveActivityGoal::HaulingLogistics
                };
                agents.set_agent_activity(i, goal, CarriedPropKind::None);
            } else {
                // Idle gracefully at a calm wharf/granary post waiting for the next real order.
                agents.anim_state[i] = ANIM_IDLE;
                agents.anim_phase[i] = agents.anim_phase[i].wrapping_add(220);
                agents.set_agent_activity(
                    i,
                    LiveActivityGoal::HaulingLogistics,
                    CarriedPropKind::None,
                );
                return (0, 0);
            }
        }

        // 2. Follow 3D waypoints smoothly (`turn_towards_u16 <= 920` -> zero MOT-02 yaw snaps!)
        if let Some(wp) = carrier.path.current() {
            let gx = wp.x_mm - ax;
            let gz = wp.z_mm - az;
            let dist_manh = gx.abs() + gz.abs();
            let intermediate = carrier.path.idx + 1 < carrier.path.len;
            let arrive_thresh = if wp.is_stair {
                240
            } else if wp.is_doorway {
                820
            } else if intermediate {
                1_150
            } else {
                1_250
            };
            if dist_manh <= arrive_thresh && afloor == wp.floor_level {
                carrier.path.advance();
                carrier.stuck_ticks = 0;
                carrier.detour_ticks = 0;
            } else {
                if !wp.is_stair {
                    carrier.stuck_ticks = carrier.stuck_ticks.saturating_add(1);
                    if carrier.stuck_ticks >= 16 {
                        let net_moved =
                            (ax - carrier.last_pos_mm.0).abs() + (az - carrier.last_pos_mm.1).abs();
                        carrier.last_pos_mm = (ax, az);
                        carrier.stuck_ticks = 0;
                        if net_moved < 240 {
                            carrier.detour_ticks = 56;
                            carrier.detour_sign = -carrier.detour_sign;
                        }
                    }
                } else {
                    carrier.stuck_ticks = 0;
                    carrier.last_pos_mm = (ax, az);
                }
                let mut target_yaw = atan2_u16(gz, gx);
                if carrier.detour_ticks > 0 && !wp.is_stair {
                    carrier.detour_ticks -= 1;
                    // Smooth 90-degree tangent sidestep around market stalls / wall corners
                    let offset = if carrier.detour_sign >= 0 {
                        16_384u16
                    } else {
                        49_152u16
                    };
                    target_yaw = target_yaw.wrapping_add(offset);
                }
                let smooth_yaw = turn_towards_u16(agents.yaw_u16[i], target_yaw, 920);
                agents.yaw_u16[i] = smooth_yaw;
                let base_spd = if carrier.carrying { 2_050 } else { 2_300 };
                let spd = if intermediate {
                    base_spd
                } else {
                    let slow_factor = dist_manh.clamp(950, 2_200);
                    (base_spd * slow_factor) / 2_200
                };
                let heading = if wp.is_stair { target_yaw } else { smooth_yaw };
                agents.anim_state[i] = ANIM_WALK;
                return (
                    (cos_bps(heading) * spd) / 10_000,
                    (sin_bps(heading) * spd) / 10_000,
                );
            }
        }

        // 3. Reached destination of active leg -> execute real pickup OR delivery!
        if carrier.path.is_complete()
            && let Some(oid) = carrier.active_order_id
        {
            let order_snap = supply_chain
                .jobs
                .orders
                .iter()
                .find(|o| o.id == oid)
                .copied();
            let Some(ord) = order_snap else {
                carrier.active_order_id = None;
                carrier.carrying = false;
                carrier.carried_prop = CarriedPropKind::None;
                return (0, 0);
            };
            if !carrier.carrying && ord.status == CarrierOrderStatus::Claimed {
                let loaded = supply_chain.jobs.pickup_order(
                    oid,
                    carrier.carrier_id,
                    &mut supply_chain.venues,
                    &mut supply_chain.sanitation,
                );
                if loaded == 0 {
                    carrier.active_order_id = None;
                    carrier.carrying = false;
                    carrier.carried_prop = CarriedPropKind::None;
                    agents.set_agent_activity(
                        i,
                        LiveActivityGoal::HaulingLogistics,
                        CarriedPropKind::None,
                    );
                    carrier.dwell_ticks = 45;
                    return (0, 0);
                }
                carrier.carrying = true;
                carrier.carried_prop = CarriedPropKind::from_carrier_prop(ord.prop);
                let (dx, dz, dfloor) = self.supply_venue_anchor_3d(ord.dest);
                carrier.path = self
                    .plan_path_3d(ax, az, afloor, dx, dz, dfloor)
                    .unwrap_or_else(|| {
                        NpcPath3d::single_point(dx, dz, scene.ground_height_mm(dx, dz), dfloor)
                    });
                let goal = if ord.carrier_kind == CarrierKind::SanitationCarrier {
                    LiveActivityGoal::NightsoilSanitation
                } else {
                    LiveActivityGoal::HaulingLogistics
                };
                agents.set_agent_activity(i, goal, carrier.carried_prop);
                carrier.dwell_ticks = 30;
            } else if carrier.carrying && ord.status == CarrierOrderStatus::InTransit {
                let delivered = supply_chain.jobs.deliver_order(
                    oid,
                    carrier.carrier_id,
                    &mut supply_chain.venues,
                    &mut supply_chain.sanitation,
                    &mut supply_chain.bathhouse,
                    &mut supply_chain.treasuries,
                    &mut carrier.purse_wen,
                );
                if delivered > 0 {
                    carrier.deliveries_completed = carrier.deliveries_completed.saturating_add(1);
                }
                carrier.active_order_id = None;
                carrier.carrying = false;
                carrier.carried_prop = CarriedPropKind::None;
                agents.set_agent_activity(
                    i,
                    LiveActivityGoal::HaulingLogistics,
                    CarriedPropKind::None,
                );
                carrier.dwell_ticks = 45;
            } else {
                carrier.active_order_id = None;
                carrier.carrying = false;
                carrier.carried_prop = CarriedPropKind::None;
            }
        }
        (0, 0)
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.bytes(b"jianghu.w7.npc_nav.v1")
            .u64(self.paths_planned_total)
            .u64(self.stair_transitions_total)
            .u64(self.doorway_traversals_total);
        self.occupancy.hash_into(h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::supply_chain::SupplyCommodity;
    use jianghu_core::{ContentRegistry, RngService};
    use jianghu_world::SongRegionAtlas;

    #[test]
    fn w7_npc_nav_plans_3d_door_to_door_paths_reserves_nodes_and_climbs_2f_inn_stairs() {
        let mut rng = RngService::new(7_008);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let mut nav = NpcNavSystem::from_scene(&scene);

        // 1. 3D path from outdoor Qinghe street into 清河酒楼 2F InnBed (`floor_level = 1`, via StairDef!)
        let (inn_x, inn_z, inn_floor) =
            NpcNavSystem::town_venue_target_3d(TownVenue::WinehouseInn2F);
        assert_eq!(inn_floor, 1);
        let path_2f = nav
            .plan_path_3d(-4_400, 7_500, 0, inn_x, inn_z, 1)
            .expect("must plan 3D path to 2F inn lodging");
        assert!(path_2f.len >= 2 && usize::from(path_2f.len) <= MAX_NPC_WAYPOINTS);
        assert!(path_2f.uses_stairs, "2F inn path must climb StairDef");
        assert!(path_2f.crosses_doorway, "2F inn path must cross doorway");

        // 2. Step a simulated 3D character along the exact 清河酒楼 staircase (`x: -6_200 -> -2_600, z = -11_150`)
        let mut x = -6_100;
        let mut z = -11_150;
        let mut elev = 50;
        let mut floor = 0u8;
        let mut bldg: Option<u16> = Some(0);
        let mut climbed_to_2f = false;
        for step in 0..80 {
            x += 45;
            let _ = nav.step_npc_character_physics(
                &scene, &mut x, &mut z, &mut elev, &mut floor, &mut bldg, 320, true,
            );
            if floor == 1 && elev >= 3_450 {
                climbed_to_2f = true;
                assert!(
                    step > 10,
                    "elevation must ascend smoothly across stair steps"
                );
                break;
            }
        }
        assert!(
            climbed_to_2f,
            "NPC walking up 清河酒楼 StairDef must reach floor_level=1, elev={elev}, floor={floor}"
        );
        assert!(nav.stair_transitions_total >= 1);

        // 3. SiteNodeOccupancy reserves and releases deterministically without HashMap
        let latrine_node = nav
            .graph
            .nearest_capability_node(
                WorldRegionId::QingheTown,
                SiteCapability::ToiletryLatrine,
                -20_000,
                -26_000,
            )
            .expect("latrine node");
        assert_eq!(nav.occupancy.try_reserve(latrine_node, 1), Some(0));
        assert!(nav.occupancy.is_full(latrine_node, 1));
        assert_eq!(nav.occupancy.try_reserve(latrine_node, 1), None);
        nav.occupancy.release(latrine_node, 0);
        assert!(!nav.occupancy.is_full(latrine_node, 1));
        assert_eq!(nav.occupancy.try_reserve(latrine_node, 1), Some(0));
    }

    #[test]
    fn w7_live_carrier_agent_physically_hauls_stock_with_props_and_lossless_cancel() {
        let mut rng = RngService::new(7_009);
        let content = ContentRegistry::default();
        let atlas = SongRegionAtlas::generate(7_009, 512, &content);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let mut agents = AgentStore::generate(512, 96, &atlas, &scene, &mut rng);
        let mut nav = NpcNavSystem::from_scene(&scene);
        let mut sc = SupplyChainState::new();

        // Pick an open-street Tier-0 merchant agent (not a stall vendor behind a counter) as physical FootPorter
        let agent_idx = (0..agents.tier0_count)
            .find(|&i| {
                agents.faction[i] == jianghu_core::Faction::Merchant as u8
                    && agents.active_building[i].is_none()
                    && agents.rel_z_mm[i] >= 5_000
                    && agents.rel_x_mm[i].abs() <= 50_000
            })
            .expect("open-street merchant agent");
        let mut carrier = LiveCarrierAgent::new(agent_idx, 501, CarrierKind::FootPorter);

        // Seed a concrete RawGrain order WestGrainField -> WatermillGranary
        let grain_before = sc.venues.total_commodity(SupplyCommodity::RawGrain);
        let copper_before = sc.treasuries.total_copper() + u64::from(carrier.purse_wen);
        let _oid = sc
            .jobs
            .create_order(
                SupplyVenueId::WestGrainField,
                SupplyVenueId::WatermillGranary,
                SupplyCommodity::RawGrain,
                8,
                CarrierKind::FootPorter,
                16,
                1,
            )
            .expect("create grain order");

        let mut saw_carrying_prop = false;
        for _ in 0..4_500 {
            let (vx, vz) = nav.step_single_carrier(&mut carrier, &mut agents, &mut sc, &scene);
            agents.vel_x_mm[agent_idx] = vx;
            agents.vel_z_mm[agent_idx] = vz;
            agents.rel_x_mm[agent_idx] += vx / 60;
            agents.rel_z_mm[agent_idx] += vz / 60;
            let mut x = agents.rel_x_mm[agent_idx];
            let mut z = agents.rel_z_mm[agent_idx];
            let mut elev = agents.elevation_mm[agent_idx];
            let mut fl = agents.floor_level[agent_idx];
            let mut bldg = agents.active_building[agent_idx];
            nav.step_npc_character_physics(
                &scene, &mut x, &mut z, &mut elev, &mut fl, &mut bldg, 320, true,
            );
            agents.rel_x_mm[agent_idx] = x;
            agents.rel_z_mm[agent_idx] = z;
            agents.elevation_mm[agent_idx] = elev;
            agents.floor_level[agent_idx] = fl;
            agents.active_building[agent_idx] = bldg;
            if carrier.carrying && carrier.carried_prop == CarriedPropKind::GrainFlourSack {
                saw_carrying_prop = true;
            }
            if carrier.deliveries_completed >= 1 {
                break;
            }
        }
        assert!(
            saw_carrying_prop,
            "carrier must visibly equip GrainFlourSack while hauling | pos=({},{}) fl={} order={:?} carrying={} prop={:?} path_idx={}/{} cur_wp={:?} deliv={}",
            agents.rel_x_mm[agent_idx],
            agents.rel_z_mm[agent_idx],
            agents.floor_level[agent_idx],
            carrier.active_order_id,
            carrier.carrying,
            carrier.carried_prop,
            carrier.path.idx,
            carrier.path.len,
            carrier.path.current(),
            carrier.deliveries_completed,
        );
        assert_eq!(
            carrier.deliveries_completed, 1,
            "carrier must physically complete order"
        );
        assert_eq!(
            sc.venues.total_commodity(SupplyCommodity::RawGrain),
            grain_before
        );
        assert_eq!(
            sc.treasuries.total_copper() + u64::from(carrier.purse_wen),
            copper_before,
            "carrier wage must conserve copper bit-exact"
        );
        assert!(carrier.purse_wen > 120);

        // Second leg: verify lossless cargo return if carrier flees mid-haul!
        let grain_before_cancel = sc.venues.total_commodity(SupplyCommodity::RawGrain);
        let oid2 = sc
            .jobs
            .create_order(
                SupplyVenueId::WestGrainField,
                SupplyVenueId::WatermillGranary,
                SupplyCommodity::RawGrain,
                6,
                CarrierKind::FootPorter,
                12,
                5_000,
            )
            .expect("second grain order");
        carrier.dwell_ticks = 0;
        let mut picked_up_second = false;
        for _ in 0..3_000 {
            let (vx, vz) = nav.step_single_carrier(&mut carrier, &mut agents, &mut sc, &scene);
            agents.rel_x_mm[agent_idx] += vx / 60;
            agents.rel_z_mm[agent_idx] += vz / 60;
            let mut x = agents.rel_x_mm[agent_idx];
            let mut z = agents.rel_z_mm[agent_idx];
            let mut elev = agents.elevation_mm[agent_idx];
            let mut fl = agents.floor_level[agent_idx];
            let mut bldg = agents.active_building[agent_idx];
            nav.step_npc_character_physics(
                &scene, &mut x, &mut z, &mut elev, &mut fl, &mut bldg, 320, true,
            );
            agents.rel_x_mm[agent_idx] = x;
            agents.rel_z_mm[agent_idx] = z;
            agents.elevation_mm[agent_idx] = elev;
            agents.floor_level[agent_idx] = fl;
            agents.active_building[agent_idx] = bldg;
            if carrier.active_order_id == Some(oid2) && carrier.carrying {
                picked_up_second = true;
                break;
            }
        }
        assert!(picked_up_second, "carrier must pick up second grain order");
        assert_eq!(
            sc.venues.total_commodity(SupplyCommodity::RawGrain),
            grain_before_cancel - 6,
            "physical cargo must leave origin inventory while carried in transit"
        );
        agents.ai_state[agent_idx] = AI_FLEE;
        let _ = nav.step_single_carrier(&mut carrier, &mut agents, &mut sc, &scene);
        assert!(carrier.active_order_id.is_none());
        assert!(!carrier.carrying);
        assert_eq!(
            sc.venues.total_commodity(SupplyCommodity::RawGrain),
            grain_before_cancel,
            "fleeing mid-haul must return 100% of carried grain losslessly to origin"
        );
    }
}
