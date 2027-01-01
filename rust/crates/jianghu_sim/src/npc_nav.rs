//! Wave-7 (`M115` / `L8`) Character-Grade Pure-Integer 3D Door-to-Door NPC Navigation,
//! `SiteNode` Occupancy Reservation Bitmasks, Player-Parity Collision/Stair Physics, and
//! Real Physical `LogisticsJobBoard` Carrier Controller (`0` floats, `0` `.sqrt()`, `0` `HashMap`).

use crate::{
    agents::{AI_DEAD, AI_FLEE, ANIM_IDLE, ANIM_WALK, AgentStore},
    character_kernel::CivicActionKind,
    life_sim::{CarriedPropKind, LiveActivityGoal, LivingResident, TownVenue, turn_towards_u16},
    sku_fx::{SkuFxActorKind, SkuInteractionFxEvent, SkuInteractionFxRing, resolve_civic_sku_fx},
    supply_chain::{CarrierKind, CarrierOrderStatus, SupplyChainState, SupplyVenueId},
};
use jianghu_core::{atan2_u16, cos_bps, hash::StateHasher, isqrt_u64, sin_bps};
use jianghu_world::{
    SettlementNavGraph, SettlementPathPlan, SettlementScene, SiteCapability, SiteNodeKind,
    WorldRegionId, site_nav::right_hand_portal_lane_offset_mm,
};

/// Maximum 3D waypoints stored per navigating NPC (zero per-tick heap allocations!).
pub const MAX_NPC_WAYPOINTS: usize = 16;
/// Fixed-capacity ring of temporarily blocked directed nav edges (`0` `HashMap`, `0` heap!).
pub const MAX_BLOCKED_NAV_EDGES: usize = 16;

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
    pub is_bridge: bool,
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
                is_bridge: kind == SiteNodeKind::BridgePortal,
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
            is_bridge: false,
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
    leg_best_dist_mm: i32,
    leg_stalled_ticks: u16,
    leg_total_stalled_ticks: u16,
    leg_replan_attempts: u8,
    pub leg_replans_total: u32,
    pub leg_cancels_total: u32,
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
            leg_best_dist_mm: i32::MAX,
            leg_stalled_ticks: 0,
            leg_total_stalled_ticks: 0,
            leg_replan_attempts: 0,
            leg_replans_total: 0,
            leg_cancels_total: 0,
        }
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u32(self.carrier_id)
            .u8(self.carrier_kind as u8)
            .u32(self.active_order_id.unwrap_or(0))
            .u8(u8::from(self.carrying))
            .u8(self.carried_prop as u8)
            .u32(self.purse_wen)
            .u32(self.deliveries_completed)
            .u8(self.leg_replan_attempts)
            .u32(self.leg_replans_total)
            .u32(self.leg_cancels_total);
    }
}

/// Character-grade 3D door-to-door navigation manager wrapping W7-1's `SettlementNavGraph`
/// plus Wave-10 (`M118`) congestion/blocked-edge weighted A*, swept-LOS smoothing, right-hand
/// bridge/doorway lanes, and pure-integer 5-ray forward whisker probing.
#[derive(Clone, Debug)]
pub struct NpcNavSystem {
    pub graph: SettlementNavGraph,
    pub occupancy: SiteNodeOccupancy,
    /// Cached Qinghe cutaway building footprints `(id, min_x, max_x, min_z, max_z)` so outdoor
    /// NPCs never snap to indoor room/fixture nodes behind solid exterior walls.
    building_boxes: Vec<(u8, i32, i32, i32, i32)>,
    /// Wave-11 perf cache: pre-filtered Qinghe floor-0 outdoor `SiteNode` IDs (~60 nodes instead
    /// of scanning all ~2,500 continent nodes per path plan).
    qinghe_outdoor_nodes: Vec<u16>,
    /// Wave-11 perf cache: pre-padded Qinghe floor-0 static AABB blockers `(min_x, max_x, min_z, max_z)`
    /// (walls, watchtowers, farmhouses, creek banks, pond halves, building footprints) for single-pass
    /// analytic pure-integer segment-vs-AABB visibility checks (`0` per-sample full-scene scans).
    qinghe_outdoor_aabbs: Vec<(i32, i32, i32, i32)>,
    /// Wave-11 perf cache: pre-filtered Qinghe floor-0 non-market outdoor solid circular props
    /// `(x_mm, z_mm, reach_mm)` for single-pass analytic pure-integer segment-vs-circle checks.
    qinghe_outdoor_circles: Vec<(i32, i32, i32)>,
    /// Wave-10 (`M118`): Decayed per-node transit traffic count (`0..=12`, zero `HashMap`).
    pub node_congestion: Vec<u8>,
    /// Wave-10 (`M118`): Fixed-cap temporary blocked directed edges `(from_node, to_node, ttl_ticks)`.
    blocked_edges: [(u16, u16, u16); MAX_BLOCKED_NAV_EDGES],
    pub paths_planned_total: u64,
    pub stair_transitions_total: u64,
    pub doorway_traversals_total: u64,
    pub congestion_replans_total: u64,
    pub los_shortcuts_total: u64,
    pub whisker_steers_total: u64,
    pub blocked_edges_recorded_total: u64,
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
        let node_count = graph.nodes.len();
        let occupancy = SiteNodeOccupancy::new(node_count);
        let building_boxes: Vec<(u8, i32, i32, i32, i32)> = scene
            .buildings
            .iter()
            .map(|b| (b.id, b.min_x, b.max_x, b.min_z, b.max_z))
            .collect();
        let qinghe_outdoor_nodes: Vec<u16> = graph
            .nodes
            .iter()
            .filter(|n| {
                n.floor_level == 0
                    && n.building_id.is_none()
                    && n.region == WorldRegionId::QingheTown
            })
            .map(|n| n.id)
            .collect();
        const QINGHE_CORE_X: i32 = 75_000;
        const QINGHE_CORE_Z: i32 = 80_000;
        const WALL_PAD_MM: i32 = 220;
        let mut qinghe_outdoor_aabbs: Vec<(i32, i32, i32, i32)> = Vec::new();
        for w in &scene.walls {
            if w.floor_level == 0
                && w.max_x >= -QINGHE_CORE_X
                && w.min_x <= QINGHE_CORE_X
                && w.max_z >= -QINGHE_CORE_Z
                && w.min_z <= QINGHE_CORE_Z
            {
                qinghe_outdoor_aabbs.push((
                    w.min_x - WALL_PAD_MM,
                    w.max_x + WALL_PAD_MM,
                    w.min_z - WALL_PAD_MM,
                    w.max_z + WALL_PAD_MM,
                ));
            }
        }
        for &(_, x0, x1, z0, z1) in &building_boxes {
            if x1 >= -QINGHE_CORE_X
                && x0 <= QINGHE_CORE_X
                && z1 >= -QINGHE_CORE_Z
                && z0 <= QINGHE_CORE_Z
            {
                qinghe_outdoor_aabbs.push((x0, x1, z0, z1));
            }
        }
        for wt in &scene.watchtowers {
            if wt.x_mm.abs() <= QINGHE_CORE_X && wt.z_mm.abs() <= QINGHE_CORE_Z {
                let s = wt.half_span_mm + WALL_PAD_MM;
                qinghe_outdoor_aabbs.push((wt.x_mm - s, wt.x_mm + s, wt.z_mm - s, wt.z_mm + s));
            }
        }
        for fh in &scene.rural_farmhouses {
            if fh.x_mm.abs() <= QINGHE_CORE_X && fh.z_mm.abs() <= QINGHE_CORE_Z {
                let hw = fh.width_mm / 2 + WALL_PAD_MM;
                let hd = fh.depth_mm / 2 + WALL_PAD_MM;
                qinghe_outdoor_aabbs.push((fh.x_mm - hw, fh.x_mm + hw, fh.z_mm - hd, fh.z_mm + hd));
            }
        }
        for ck in &scene.woodland_creeks {
            if ck.max_x >= -QINGHE_CORE_X
                && ck.min_x <= QINGHE_CORE_X
                && ck.max_z >= -QINGHE_CORE_Z
                && ck.min_z <= QINGHE_CORE_Z
            {
                let b_left = ck.bridge_min_x + 320;
                let b_right = ck.bridge_max_x - 320;
                if ck.min_x < b_left {
                    qinghe_outdoor_aabbs.push((
                        ck.min_x - WALL_PAD_MM,
                        b_left,
                        ck.min_z - WALL_PAD_MM,
                        ck.max_z + WALL_PAD_MM,
                    ));
                }
                if b_right < ck.max_x {
                    qinghe_outdoor_aabbs.push((
                        b_right,
                        ck.max_x + WALL_PAD_MM,
                        ck.min_z - WALL_PAD_MM,
                        ck.max_z + WALL_PAD_MM,
                    ));
                }
            }
        }
        // Qixia Lotus Pond (split into west/east water basins flanking the central timber causeway)
        let pond = &scene.pond;
        if pond.min_x - 250 < 18_300 {
            qinghe_outdoor_aabbs.push((
                pond.min_x - 250,
                18_300,
                pond.min_z - 250,
                pond.max_z + 250,
            ));
        }
        if 20_700 < pond.max_x + 250 {
            qinghe_outdoor_aabbs.push((
                20_700,
                pond.max_x + 250,
                pond.min_z - 250,
                pond.max_z + 250,
            ));
        }
        let qinghe_outdoor_circles: Vec<(i32, i32, i32)> = scene
            .props
            .iter()
            .filter(|p| {
                !p.is_destroyed
                    && p.kind.is_solid()
                    && p.kind != jianghu_world::PropKind::DoorLeaf
                    && p.floor_level == 0
                    && p.building_id.is_none()
                    && p.y_mm <= 400
                    && p.x_mm.abs() <= QINGHE_CORE_X
                    && p.z_mm.abs() <= QINGHE_CORE_Z
                    && !jianghu_world::qinghe::on_market(p.x_mm, p.z_mm)
            })
            .map(|p| (p.x_mm, p.z_mm, p.kind.radius_mm() + WALL_PAD_MM))
            .collect();
        Self {
            graph,
            occupancy,
            building_boxes,
            qinghe_outdoor_nodes,
            qinghe_outdoor_aabbs,
            qinghe_outdoor_circles,
            node_congestion: vec![0u8; node_count],
            blocked_edges: [(u16::MAX, u16::MAX, 0); MAX_BLOCKED_NAV_EDGES],
            paths_planned_total: 0,
            stair_transitions_total: 0,
            doorway_traversals_total: 0,
            congestion_replans_total: 0,
            los_shortcuts_total: 0,
            whisker_steers_total: 0,
            blocked_edges_recorded_total: 0,
        }
    }

    /// Records live pedestrian/carrier presence at `node_id` (capped at `12` for bounded A* cost).
    #[inline]
    pub fn record_node_traffic(&mut self, node_id: u16) {
        if let Some(slot) = self.node_congestion.get_mut(usize::from(node_id)) {
            *slot = slot.saturating_add(1).min(12);
        }
    }

    /// Decays node transit congestion periodically and ticks down temporary blocked-edge TTLs.
    pub fn decay_and_tick_congestion(&mut self, tick: u64) {
        if tick.is_multiple_of(30) {
            for occ in &mut self.node_congestion {
                *occ = occ.saturating_sub(1);
            }
        }
        for entry in &mut self.blocked_edges {
            if entry.2 > 0 {
                entry.2 -= 1;
                if entry.2 == 0 {
                    entry.0 = u16::MAX;
                    entry.1 = u16::MAX;
                }
            }
        }
    }

    /// Refreshes transit congestion counters from active commuting Qinghe residents & carriers.
    pub fn update_transit_congestion(
        &mut self,
        residents: &[LivingResident],
        carriers: &[LiveCarrierAgent],
    ) {
        for r in residents {
            if r.wp_idx < r.wp_len
                && let Some(wp) = r.nav_path.current()
                && wp.node_id != u16::MAX
            {
                self.record_node_traffic(wp.node_id);
            }
        }
        for c in carriers {
            if let Some(wp) = c.path.current()
                && wp.node_id != u16::MAX
            {
                self.record_node_traffic(wp.node_id);
            }
        }
    }

    /// Records a stalled directed edge `(from_node, to_node)` so subsequent weighted A* replans
    /// route cleanly around jammed corridors or bottlenecks for `ttl_ticks`. When swept-LOS
    /// smoothing skipped intermediate nodes between `from_node` and `to_node`, resolves the real
    /// underlying first graph edge out of `from_node` and blocks it too!
    pub fn mark_edge_blocked(&mut self, from_node: u16, to_node: u16, ttl_ticks: u16) {
        if from_node == u16::MAX || to_node == u16::MAX || from_node == to_node || ttl_ticks == 0 {
            return;
        }
        let is_direct = self
            .graph
            .adj
            .get(usize::from(from_node))
            .is_some_and(|edges| edges.iter().any(|e| e.to == to_node));
        let real_to = if is_direct {
            to_node
        } else if let Some(raw) = self.graph.plan_path_between_nodes(from_node, to_node)
            && raw.waypoints.len() >= 2
        {
            raw.waypoints[1].node_id
        } else {
            to_node
        };
        let mut evict_idx = 0usize;
        let mut lowest_ttl = u16::MAX;
        for (idx, entry) in self.blocked_edges.iter_mut().enumerate() {
            if entry.2 > 0 && entry.0 == from_node && entry.1 == real_to {
                entry.2 = entry.2.max(ttl_ticks);
                self.blocked_edges_recorded_total =
                    self.blocked_edges_recorded_total.saturating_add(1);
                return;
            }
            if entry.2 < lowest_ttl {
                lowest_ttl = entry.2;
                evict_idx = idx;
            }
        }
        self.blocked_edges[evict_idx] = (from_node, real_to, ttl_ticks);
        self.blocked_edges_recorded_total = self.blocked_edges_recorded_total.saturating_add(1);
    }

    /// Copies currently active temporary blocked edges into stack buffer `out` (`0` heap!).
    pub fn active_blocked_edges(&self, out: &mut [(u16, u16); MAX_BLOCKED_NAV_EDGES]) -> usize {
        let mut len = 0usize;
        for &(a, b, ttl) in &self.blocked_edges {
            if ttl > 0 && a != u16::MAX && b != u16::MAX && len < MAX_BLOCKED_NAV_EDGES {
                out[len] = (a, b);
                len += 1;
            }
        }
        len
    }

    /// Applies collision-verified Y-up right-hand lane offsets on `BridgePortal` and wide
    /// (`>= 1_600 mm`) `DoorwayPortal` waypoints so opposing pedestrian streams pass cleanly.
    pub fn apply_right_hand_portal_lanes(
        &self,
        path: &mut NpcPath3d,
        scene: Option<&SettlementScene>,
    ) {
        let len = usize::from(path.len);
        if len < 2 {
            return;
        }
        for i in 0..len {
            let wp = path.waypoints[i];
            if !wp.is_bridge && !wp.is_doorway {
                continue;
            }
            let (fx, fz, tx, tz) = if i > 0 && i + 1 < len {
                (
                    path.waypoints[i - 1].x_mm,
                    path.waypoints[i - 1].z_mm,
                    path.waypoints[i + 1].x_mm,
                    path.waypoints[i + 1].z_mm,
                )
            } else if i + 1 < len {
                (
                    wp.x_mm,
                    wp.z_mm,
                    path.waypoints[i + 1].x_mm,
                    path.waypoints[i + 1].z_mm,
                )
            } else {
                (
                    path.waypoints[i - 1].x_mm,
                    path.waypoints[i - 1].z_mm,
                    wp.x_mm,
                    wp.z_mm,
                )
            };
            let corridor_w = if wp.is_bridge {
                scene
                    .and_then(|sc| {
                        sc.bridges
                            .iter()
                            .find(|br| wp.x_mm >= br.min_x - 600 && wp.x_mm <= br.max_x + 600)
                            .map(|br| br.max_x - br.min_x)
                    })
                    .unwrap_or(2_600)
            } else if let Some(sc) = scene {
                // Probe physical doorway clearance at ±550 mm perpendicular to travel axis;
                // only treat as a wide doorway (`>= 1_600 mm`) when BOTH sides clear cleanly!
                let (test_ox, test_oz) =
                    right_hand_portal_lane_offset_mm(fx, fz, tx, tz, 1_800, false);
                if test_ox == 0 && test_oz == 0 {
                    0
                } else {
                    let probe_ok = |sx: i32, sz: i32| -> bool {
                        let mut px = sx;
                        let mut pz = sz;
                        let _ = sc.resolve_circle_collision_at_floor(
                            &mut px,
                            &mut pz,
                            300,
                            true,
                            wp.floor_level,
                            wp.building_id.map(|b| b as u8),
                        );
                        (px - sx).abs() + (pz - sz).abs() <= 100
                    };
                    if probe_ok(wp.x_mm + test_ox, wp.z_mm + test_oz)
                        && probe_ok(wp.x_mm - test_ox, wp.z_mm - test_oz)
                    {
                        1_800
                    } else {
                        1_200 // narrow doorway -> returns (0, 0)
                    }
                }
            } else {
                0
            };
            let (ox, oz) =
                right_hand_portal_lane_offset_mm(fx, fz, tx, tz, corridor_w, wp.is_bridge);
            if ox == 0 && oz == 0 {
                continue;
            }
            let cand_x = wp.x_mm + ox;
            let cand_z = wp.z_mm + oz;
            let safe = if let Some(sc) = scene {
                let mut px = cand_x;
                let mut pz = cand_z;
                let _ = sc.resolve_circle_collision_at_floor(
                    &mut px,
                    &mut pz,
                    320,
                    true,
                    wp.floor_level,
                    wp.building_id.map(|b| b as u8),
                );
                let in_canal = wp.floor_level == 0
                    && (11_400..=20_000).contains(&pz)
                    && !sc
                        .bridges
                        .iter()
                        .any(|br| px >= br.min_x + 360 && px <= br.max_x - 360);
                !in_canal && (px - cand_x).abs() + (pz - cand_z).abs() <= 120
            } else {
                true
            };
            if safe {
                path.waypoints[i].x_mm = cand_x;
                path.waypoints[i].z_mm = cand_z;
            }
        }
    }

    /// Wave-10 (`M118`): Pure-integer 5-ray forward whisker probe (`0°, ±28°, ±56°`, ~1.2 m)
    /// against static scene colliders & Bian Canal water. Returns `None` when the center ray is
    /// completely clear, or `Some(steered_yaw_u16)` selecting the first clear flank ray so NPCs
    /// glide around corners/stalls/bamboo BEFORE contact instead of waiting 16 ticks to stall.
    pub fn probe_five_ray_whiskers(
        scene: &SettlementScene,
        x_mm: i32,
        z_mm: i32,
        floor_level: u8,
        active_building: Option<u8>,
        target_yaw: u16,
        prefer_right: bool,
    ) -> Option<u16> {
        // `65_536 = 360°`: +28° = +5_097 (Y-up right), -28° = 60_439, +56° = +10_194, -56° = 55_342.
        const RAY_OFFSETS_RIGHT: [u16; 4] = [5_097, 60_439, 10_194, 55_342];
        const RAY_OFFSETS_LEFT: [u16; 4] = [60_439, 5_097, 55_342, 10_194];
        const PROBE_DIST_MM: i32 = 1_150;

        let ray_push = |yaw: u16| -> i32 {
            let sx = x_mm + (cos_bps(yaw) * PROBE_DIST_MM) / 10_000;
            let sz = z_mm + (sin_bps(yaw) * PROBE_DIST_MM) / 10_000;
            if floor_level == 0 && (10_800..=20_600).contains(&sz) {
                let on_bridge = scene
                    .bridges
                    .iter()
                    .any(|br| sx >= br.min_x + 420 && sx <= br.max_x - 420);
                if !on_bridge {
                    return 10_000;
                }
            }
            let mut rx = sx;
            let mut rz = sz;
            let _ = scene.resolve_circle_collision_at_floor(
                &mut rx,
                &mut rz,
                320,
                true,
                floor_level,
                active_building,
            );
            (rx - sx).abs() + (rz - sz).abs()
        };

        let center_push = ray_push(target_yaw);
        if center_push <= 180 {
            return None;
        }
        let flanks = if prefer_right {
            &RAY_OFFSETS_RIGHT
        } else {
            &RAY_OFFSETS_LEFT
        };
        for &off in flanks {
            let cand_yaw = target_yaw.wrapping_add(off);
            if ray_push(cand_yaw) <= 120 {
                return Some(cand_yaw);
            }
        }
        None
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

    /// Exact pure-integer 2D segment-vs-AABB intersection test using bounding-box cull +
    /// Separating Axis Theorem (`i64`, `0` floats, `0` divisions, bit-exact even for odd widths).
    #[inline]
    fn segment_intersects_aabb_i64(
        (ax, az): (i32, i32),
        (bx, bz): (i32, i32),
        (seg_min_x, seg_max_x, seg_min_z, seg_max_z): (i32, i32, i32, i32),
        (x0, x1, z0, z1): (i32, i32, i32, i32),
    ) -> bool {
        if seg_max_x < x0 || seg_min_x > x1 || seg_max_z < z0 || seg_min_z > z1 {
            return false;
        }
        let sx = i64::from(bx - ax);
        let sz = i64::from(bz - az);
        let cx2 = i64::from(x0) + i64::from(x1);
        let cz2 = i64::from(z0) + i64::from(z1);
        let w = i64::from(x1 - x0);
        let d = i64::from(z1 - z0);
        let cross2 = (sx * (cz2 - 2 * i64::from(az)) - sz * (cx2 - 2 * i64::from(ax))).abs();
        let proj2 = sx.abs() * d + sz.abs() * w;
        cross2 <= proj2
    }

    /// Exact pure-integer 2D segment-vs-circle intersection test (bbox-culled, `i64`/`i128`, `0` `.sqrt()`).
    #[inline]
    fn segment_hits_circle_i64(
        (ax, az): (i32, i32),
        (bx, bz): (i32, i32),
        (seg_min_x, seg_max_x, seg_min_z, seg_max_z): (i32, i32, i32, i32),
        (px, pz, reach): (i32, i32, i32),
    ) -> bool {
        if seg_max_x < px - reach
            || seg_min_x > px + reach
            || seg_max_z < pz - reach
            || seg_min_z > pz + reach
        {
            return false;
        }
        let r2 = i64::from(reach) * i64::from(reach);
        let dbx = i64::from(bx - px);
        let dbz = i64::from(bz - pz);
        if dbx * dbx + dbz * dbz < r2 {
            return true;
        }
        let sx = i64::from(bx - ax);
        let sz = i64::from(bz - az);
        let len2 = sx * sx + sz * sz;
        if len2 == 0 {
            return false;
        }
        let cx = i64::from(px - ax);
        let cz = i64::from(pz - az);
        let along = cx * sx + cz * sz;
        if along > 0 && along < len2 {
            let cross = i128::from(sx * cz - sz * cx);
            return cross * cross < i128::from(r2) * i128::from(len2);
        }
        false
    }

    /// Checks whether a straight outdoor floor-0 segment clears static Qinghe walls, props,
    /// building interiors, Bian Canal water (outside bridges), Qixia Lotus Pond (outside its
    /// central causeway), and market-street fixtures in a single bbox-culled analytic integer pass
    /// (`0` floats, `0` `.sqrt()`, `0` heap, `0` per-sample full-scene scans).
    fn outdoor_segment_clear_for_npc(
        &self,
        scene: &SettlementScene,
        ax: i32,
        az: i32,
        bx: i32,
        bz: i32,
    ) -> bool {
        let dx = i64::from(bx - ax);
        let dz = i64::from(bz - az);
        if dx * dx + dz * dz <= 120 * 120 {
            return true;
        }
        let seg_min_x = ax.min(bx);
        let seg_max_x = ax.max(bx);
        let seg_min_z = az.min(bz);
        let seg_max_z = az.max(bz);
        let seg_bbox = (seg_min_x, seg_max_x, seg_min_z, seg_max_z);

        // 1. Bian Canal water band (`z in [10_900, 20_500]`): analytic bridge-span clip (`O(bridges)`).
        if seg_max_z >= 10_900 && seg_min_z <= 20_500 {
            let (x_lo, x_hi) = if az == bz {
                (seg_min_x, seg_max_x)
            } else {
                let z_a = az.clamp(10_900, 20_500);
                let z_b = bz.clamp(10_900, 20_500);
                let x_a = ax + ((dx * i64::from(z_a - az)) / dz) as i32;
                let x_b = ax + ((dx * i64::from(z_b - az)) / dz) as i32;
                (x_a.min(x_b), x_a.max(x_b))
            };
            if !scene
                .bridges
                .iter()
                .any(|br| x_lo >= br.min_x + 320 && x_hi <= br.max_x - 320)
            {
                return false;
            }
        }

        // 2. Single-pass bbox-culled analytic segment-vs-AABB over pre-cached Qinghe floor-0 blockers.
        for &aabb in &self.qinghe_outdoor_aabbs {
            if Self::segment_intersects_aabb_i64((ax, az), (bx, bz), seg_bbox, aabb) {
                return false;
            }
        }

        // 3. Single-pass bbox-culled analytic segment-vs-circle over pre-cached outdoor props.
        for &circle in &self.qinghe_outdoor_circles {
            if Self::segment_hits_circle_i64((ax, az), (bx, bz), seg_bbox, circle) {
                return false;
            }
        }

        // 4. Qinghe market street (`StreetGeometry`): exact analytic swept-circle check ONLY when
        //    the segment bbox overlaps `on_market`.
        if seg_max_x >= -17_820
            && seg_min_x <= 28_820
            && seg_max_z >= 80
            && seg_min_z <= 13_120
            && !scene.market_clear((ax, az), (bx, bz), 220, 0)
        {
            return false;
        }

        true
    }

    /// Picks the nearest reachable `SiteNode` respecting outdoor/building containment so an
    /// outdoor NPC never snaps through a solid wall onto an indoor room/fixture node, and
    /// avoiding `StairLanding` nodes as generic start/goal anchors unless no floor room node exists.
    fn nearest_reachable_node(&self, x_mm: i32, z_mm: i32, floor_level: u8) -> Option<u16> {
        let cur_b = self.building_at(x_mm, z_mm);
        let matches_container = |n: &&jianghu_world::SiteNode| -> bool {
            n.floor_level == floor_level
                && match cur_b {
                    Some(bid) => n.building_id == Some(bid),
                    None => n.building_id.is_none(),
                }
        };
        self.graph
            .nodes
            .iter()
            .filter(|n| matches_container(n) && n.kind != SiteNodeKind::StairLanding)
            .min_by_key(|n| {
                let dx = i64::from(n.x_mm - x_mm);
                let dz = i64::from(n.z_mm - z_mm);
                ((dx * dx + dz * dz) as u64, n.id)
            })
            .or_else(|| {
                self.graph
                    .nodes
                    .iter()
                    .filter(matches_container)
                    .min_by_key(|n| {
                        let dx = i64::from(n.x_mm - x_mm);
                        let dz = i64::from(n.z_mm - z_mm);
                        ((dx * dx + dz * dz) as u64, n.id)
                    })
            })
            .map(|n| n.id)
            .or_else(|| self.graph.nearest_node(x_mm, z_mm, floor_level))
    }

    /// Picks the closest collision-clear outdoor Qinghe floor-0 start `SiteNode`, falling back to
    /// a collision-verified 1-bend axis-aligned L-corner escape waypoint when an actor stands
    /// behind an exterior courtyard wall (such as the Qixia Lotus Garden NW corner) where no
    /// street junction has direct straight-line visibility.
    fn nearest_reachable_start_with_scene(
        &self,
        x_mm: i32,
        z_mm: i32,
        floor_level: u8,
        scene: Option<&SettlementScene>,
    ) -> Option<(u16, Option<(i32, i32)>)> {
        let Some(sc) = scene else {
            return self
                .nearest_reachable_node(x_mm, z_mm, floor_level)
                .map(|id| (id, None));
        };
        if floor_level != 0
            || self.building_at(x_mm, z_mm).is_some()
            || x_mm.abs() > 70_000
            || z_mm.abs() > 75_000
        {
            return self
                .nearest_reachable_node(x_mm, z_mm, floor_level)
                .map(|id| (id, None));
        }

        const MAX_CANDS: usize = 8;
        let mut cands = [(u64::MAX, u16::MAX); MAX_CANDS];
        let mut cand_len = 0usize;
        for &nid in &self.qinghe_outdoor_nodes {
            let n = &self.graph.nodes[usize::from(nid)];
            let dx = i64::from(n.x_mm - x_mm);
            let dz = i64::from(n.z_mm - z_mm);
            let key = ((dx * dx + dz * dz) as u64, nid);
            if cand_len < MAX_CANDS || key < cands[cand_len - 1] {
                let mut pos = cand_len.min(MAX_CANDS - 1);
                if cand_len < MAX_CANDS {
                    cand_len += 1;
                }
                while pos > 0 && key < cands[pos - 1] {
                    cands[pos] = cands[pos - 1];
                    pos -= 1;
                }
                cands[pos] = key;
            }
        }
        if cand_len == 0 {
            return self
                .nearest_reachable_node(x_mm, z_mm, floor_level)
                .map(|id| (id, None));
        }

        // Fast path: pick the closest outdoor node with direct unobstructed line-of-sight.
        for &(_, nid) in &cands[..cand_len] {
            let n = &self.graph.nodes[usize::from(nid)];
            if self.outdoor_segment_clear_for_npc(sc, x_mm, z_mm, n.x_mm, n.z_mm) {
                return Some((nid, None));
            }
        }

        // 1-bend L-corner escape: find the shortest collision-free `(start -> corner -> node)`
        // so an actor tucked inside a walled courtyard (e.g. Qixia Lotus Garden) exits cleanly
        // through a moon-gate onto the street spine instead of grinding into the courtyard wall.
        let mut best: Option<(u64, u16, (i32, i32))> = None;
        for &(_, nid) in &cands[..cand_len] {
            let n = &self.graph.nodes[usize::from(nid)];
            let corners = [
                (x_mm, n.z_mm),
                (n.x_mm, z_mm),
                (x_mm + 900, n.z_mm),
                (x_mm - 900, n.z_mm),
                (n.x_mm, z_mm + 900),
                (n.x_mm, z_mm - 900),
            ];
            for (cx, cz) in corners {
                let d1x = i64::from(cx - x_mm);
                let d1z = i64::from(cz - z_mm);
                let d2x = i64::from(n.x_mm - cx);
                let d2z = i64::from(n.z_mm - cz);
                let cost = isqrt_u64((d1x * d1x + d1z * d1z) as u64)
                    + isqrt_u64((d2x * d2x + d2z * d2z) as u64);
                if best.is_some_and(|(bc, bn, _)| (cost, nid) >= (bc, bn)) {
                    continue;
                }
                if self.outdoor_segment_clear_for_npc(sc, x_mm, z_mm, cx, cz)
                    && self.outdoor_segment_clear_for_npc(sc, cx, cz, n.x_mm, n.z_mm)
                {
                    best = Some((cost, nid, (cx, cz)));
                }
            }
        }
        if let Some((_, nid, corner)) = best {
            return Some((nid, Some(corner)));
        }

        Some((cands[0].1, None))
    }

    /// Wave-20 (`W20-4`): Picks the closest collision-clear outdoor Qinghe floor-0 goal `SiteNode`
    /// strictly on the SAME canal bank as `(x_mm, z_mm)` with direct unobstructed LOS (or a 1-bend
    /// L-corner arrival waypoint) so final venue legs never terminate across a wall or the canal!
    fn nearest_reachable_goal_with_scene(
        &self,
        x_mm: i32,
        z_mm: i32,
        floor_level: u8,
        scene: Option<&SettlementScene>,
    ) -> Option<(u16, Option<(i32, i32)>)> {
        let Some(sc) = scene else {
            return self
                .nearest_reachable_node(x_mm, z_mm, floor_level)
                .map(|id| (id, None));
        };
        if floor_level != 0
            || self.building_at(x_mm, z_mm).is_some()
            || x_mm.abs() > 70_000
            || z_mm.abs() > 75_000
        {
            return self
                .nearest_reachable_node(x_mm, z_mm, floor_level)
                .map(|id| (id, None));
        }

        let goal_south = z_mm >= 15_500;
        const MAX_CANDS: usize = 8;
        let mut cands = [(u64::MAX, u16::MAX); MAX_CANDS];
        let mut cand_len = 0usize;
        for &nid in &self.qinghe_outdoor_nodes {
            let n = &self.graph.nodes[usize::from(nid)];
            let node_south = n.z_mm >= 15_500;
            if node_south != goal_south && !(10_900..=20_500).contains(&z_mm) {
                continue;
            }
            let dx = i64::from(n.x_mm - x_mm);
            let dz = i64::from(n.z_mm - z_mm);
            let key = ((dx * dx + dz * dz) as u64, nid);
            if cand_len < MAX_CANDS || key < cands[cand_len - 1] {
                let mut pos = cand_len.min(MAX_CANDS - 1);
                if cand_len < MAX_CANDS {
                    cand_len += 1;
                }
                while pos > 0 && key < cands[pos - 1] {
                    cands[pos] = cands[pos - 1];
                    pos -= 1;
                }
                cands[pos] = key;
            }
        }
        if cand_len == 0 {
            return self
                .nearest_reachable_node(x_mm, z_mm, floor_level)
                .map(|id| (id, None));
        }

        for &(_, nid) in &cands[..cand_len] {
            let n = &self.graph.nodes[usize::from(nid)];
            if self.outdoor_segment_clear_for_npc(sc, n.x_mm, n.z_mm, x_mm, z_mm) {
                return Some((nid, None));
            }
        }

        let mut best: Option<(u64, u16, (i32, i32))> = None;
        for &(_, nid) in &cands[..cand_len] {
            let n = &self.graph.nodes[usize::from(nid)];
            let corners = [
                (n.x_mm, z_mm),
                (x_mm, n.z_mm),
                (x_mm + 900, n.z_mm),
                (x_mm - 900, n.z_mm),
                (n.x_mm, z_mm + 900),
                (n.x_mm, z_mm - 900),
            ];
            for (cx, cz) in corners {
                let d1x = i64::from(cx - n.x_mm);
                let d1z = i64::from(cz - n.z_mm);
                let d2x = i64::from(x_mm - cx);
                let d2z = i64::from(z_mm - cz);
                let cost = isqrt_u64((d1x * d1x + d1z * d1z) as u64)
                    + isqrt_u64((d2x * d2x + d2z * d2z) as u64);
                if best.is_some_and(|(bc, bn, _)| (cost, nid) >= (bc, bn)) {
                    continue;
                }
                if self.outdoor_segment_clear_for_npc(sc, n.x_mm, n.z_mm, cx, cz)
                    && self.outdoor_segment_clear_for_npc(sc, cx, cz, x_mm, z_mm)
                {
                    best = Some((cost, nid, (cx, cz)));
                }
            }
        }
        if let Some((_, nid, corner)) = best {
            return Some((nid, Some(corner)));
        }

        Some((cands[0].1, None))
    }

    /// Plans a pure-integer 3D door-to-door path (`<= 16` waypoints) via congestion/blocked-edge
    /// weighted `SettlementNavGraph` A*, swept-circle LOS smoothing, and collision-verified
    /// right-hand bridge/doorway lane offsets while strictly respecting building containment.
    #[allow(clippy::too_many_arguments)]
    pub fn plan_path_3d_with_scene(
        &mut self,
        start_x_mm: i32,
        start_z_mm: i32,
        start_floor: u8,
        goal_x_mm: i32,
        goal_z_mm: i32,
        goal_floor: u8,
        scene: Option<&SettlementScene>,
    ) -> Option<NpcPath3d> {
        let (start_node, lead_corner) =
            self.nearest_reachable_start_with_scene(start_x_mm, start_z_mm, start_floor, scene)?;
        let (goal_node, tail_corner) =
            self.nearest_reachable_goal_with_scene(goal_x_mm, goal_z_mm, goal_floor, scene)?;
        let mut blocked_buf = [(0u16, 0u16); MAX_BLOCKED_NAV_EDGES];
        let blocked_len = self.active_blocked_edges(&mut blocked_buf);
        let mut plan = self.graph.plan_path_weighted(
            start_node,
            goal_node,
            &self.node_congestion,
            &blocked_buf[..blocked_len],
        )?;
        if let Some(sc) = scene {
            // Use `420 mm` swept clearance (`340 mm` body + `80 mm` margin) so smoothed chords
            // never graze roadside lamp posts, stalls, or bridge wing walls!
            let removed = self.graph.smooth_path_swept_los(sc, &mut plan, 420);
            self.los_shortcuts_total = self.los_shortcuts_total.saturating_add(removed as u64);
        }
        self.paths_planned_total = self.paths_planned_total.saturating_add(1);
        let mut path = NpcPath3d::from_plan(&plan, &self.graph);
        self.apply_right_hand_portal_lanes(&mut path, scene);
        if let Some((cx, cz)) = lead_corner {
            let corner_wp = NpcWaypoint3d {
                x_mm: cx,
                z_mm: cz,
                y_mm: scene.map_or(0, |sc| sc.ground_height_mm(cx, cz)),
                floor_level: start_floor,
                building_id: None,
                node_id: u16::MAX,
                is_doorway: false,
                is_stair: false,
                is_bridge: false,
            };
            let cur_len = usize::from(path.len);
            if cur_len < MAX_NPC_WAYPOINTS {
                for i in (0..cur_len).rev() {
                    path.waypoints[i + 1] = path.waypoints[i];
                }
                path.waypoints[0] = corner_wp;
                path.len += 1;
            } else {
                for i in (0..(MAX_NPC_WAYPOINTS - 2)).rev() {
                    path.waypoints[i + 1] = path.waypoints[i];
                }
                path.waypoints[0] = corner_wp;
            }
        }
        if let Some((cx, cz)) = tail_corner {
            let cur_len = usize::from(path.len);
            if cur_len < MAX_NPC_WAYPOINTS {
                path.waypoints[cur_len] = NpcWaypoint3d {
                    x_mm: cx,
                    z_mm: cz,
                    y_mm: scene.map_or(0, |sc| sc.ground_height_mm(cx, cz)),
                    floor_level: goal_floor,
                    building_id: None,
                    node_id: u16::MAX,
                    is_doorway: false,
                    is_stair: false,
                    is_bridge: false,
                };
                path.len += 1;
            }
        }
        Some(path)
    }

    /// Plans a pure-integer 3D door-to-door path (`<= 16` waypoints) via weighted `SettlementNavGraph` A*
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
        self.plan_path_3d_with_scene(
            start_x_mm,
            start_z_mm,
            start_floor,
            goal_x_mm,
            goal_z_mm,
            goal_floor,
            None,
        )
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

    /// Maps every `SupplyVenueId` onto its real walkable Qinghe 3D `(x_mm, z_mm, floor_level)` anchor
    /// synced millimeter-exact to `W20-3` buildings, piers & south farmland (`#1211`).
    pub fn supply_venue_anchor_3d(&self, venue: SupplyVenueId) -> (i32, i32, u8) {
        let cap_hint = match venue {
            SupplyVenueId::WestGrainField => return (-25_600, 51_600, 0),
            SupplyVenueId::CanalWharf => return (6_700, 9_162, 0),
            SupplyVenueId::WatermillGranary => Some(SiteCapability::GrainMillGranary),
            SupplyVenueId::TavernKitchen => return (-4_400, 1_850, 0),
            SupplyVenueId::MarketStalls => return (7_431, 7_310, 0),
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
            SupplyVenueId::CanalWharf => (6_700, 9_162, 0),
            SupplyVenueId::WatermillGranary => (-26_200, 27_300, 0),
            SupplyVenueId::IronSmithy => (39_100, -5_600, 0),
            SupplyVenueId::ApothecaryHall => (28_000, -4_600, 0),
            SupplyVenueId::TextileWorkshop => (50_800, -7_600, 0),
            SupplyVenueId::PublicBathhouse => (-23_400, 38_100, 0),
            SupplyVenueId::LatrineSanitation => (-20_600, -26_800, 0),
            SupplyVenueId::WaziTheater => (41_600, 35_800, 0),
            SupplyVenueId::HouseholdQuarter => (-11_200, -27_600, 0),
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

    /// Wave-20 (`W20-4`): Zero-alloc circadian district patrol/stroll target for unbound peaceful
    /// Tier-0 crowd agents (`shichen 0..=1`: morning street promenade, `2..=5`: lively ward loop,
    /// `6..=8`: evening lantern stroll, `9..=11`: calm retreat off main thoroughfare toward eaves).
    pub fn calm_circadian_district_target(
        &self,
        home_x_mm: i32,
        home_z_mm: i32,
        seed_id: u64,
        tick: u64,
        shichen: u8,
    ) -> (i32, i32) {
        let Some(anchor_id) = self.nearest_reachable_node(home_x_mm, home_z_mm, 0) else {
            return (home_x_mm, home_z_mm);
        };
        let anchor = &self.graph.nodes[usize::from(anchor_id)];
        let dx = i64::from(anchor.x_mm - home_x_mm);
        let dz = i64::from(anchor.z_mm - home_z_mm);
        if dx * dx + dz * dz > 9_000 * 9_000 {
            return (home_x_mm, home_z_mm);
        }
        // Nighttime (`shichen 9..=11`): step gently off the center of Long Street toward residential eaves.
        if matches!(shichen, 9..=11) {
            if home_z_mm.abs() <= 11_000 && home_x_mm.abs() <= 45_000 {
                let quiet_z = if home_z_mm < 5_800 {
                    home_z_mm
                } else {
                    (home_z_mm - 1_400).max(5_900)
                };
                return (home_x_mm, quiet_z);
            }
            return (home_x_mm, home_z_mm);
        }
        let edges = &self.graph.adj[usize::from(anchor_id)];
        let cadence = if matches!(shichen, 0..=5) { 300 } else { 420 };
        let phase = ((tick / cadence) + (seed_id & 0x1F) + u64::from(shichen)) as usize;
        if !edges.is_empty() && !phase.is_multiple_of(4) {
            let edge = edges[phase % edges.len()];
            let nb = &self.graph.nodes[usize::from(edge.to)];
            if nb.floor_level == 0
                && nb.kind == SiteNodeKind::StreetJunction
                && !edge.is_bridge
                && (nb.z_mm >= 15_500) == (home_z_mm >= 15_500)
            {
                let span_x = if matches!(shichen, 1..=5) {
                    4_800
                } else {
                    3_200
                };
                let span_z = if matches!(shichen, 1..=5) {
                    3_200
                } else {
                    2_200
                };
                let mx = home_x_mm + ((nb.x_mm - home_x_mm) / 3).clamp(-span_x, span_x);
                let mz = home_z_mm + ((nb.z_mm - home_z_mm) / 3).clamp(-span_z, span_z);
                if !(10_800..=20_600).contains(&mz) {
                    return (mx, mz);
                }
            }
        }
        (anchor.x_mm, anchor.z_mm)
    }

    /// Player-parity 3D character collision, smooth `DoorLeaf` traversal, and `StairDef` elevation sync
    /// routed strictly through the shared [`crate::character_kernel::step_character_body`] kernel (`PARITY-1`).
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
        let mut body = crate::character_kernel::CharacterBody {
            x_mm: *x_mm,
            z_mm: *z_mm,
            elevation_mm: *elevation_mm,
            floor_level: *floor_level,
            active_building: active_building.map(|b| b as u8),
            radius_mm,
            ..Default::default()
        };
        let intent = crate::character_kernel::CharacterMoveIntent {
            allow_smooth_door: allow_smooth_door_pass,
            enforce_water_guard: true,
            enforce_building_exclusion: false,
            position_pre_integrated: true,
            update_locomotion_gait: true,
            ..Default::default()
        };
        let prev_bldg = *active_building;
        let outcome =
            crate::character_kernel::step_character_body(&mut body, intent, scene, (*x_mm, *z_mm));
        if allow_smooth_door_pass
            && (outcome.bumped_door.is_some()
                || (!outcome.stair_floor_changed
                    && body.active_building.map(u16::from) != prev_bldg))
        {
            self.doorway_traversals_total = self.doorway_traversals_total.saturating_add(1);
        }
        if outcome.stair_floor_changed {
            self.stair_transitions_total = self.stair_transitions_total.saturating_add(1);
        }
        *x_mm = body.x_mm;
        *z_mm = body.z_mm;
        *elevation_mm = body.elevation_mm;
        *floor_level = body.floor_level;
        *active_building = body.active_building.map(u16::from);
        outcome.bumped_door
    }

    /// Wave-15 (`W15-1`): Full gait-coupled NPC character physics step routing displacement,
    /// velocity clamping, Walk/Run hysteresis (`2_800 ± 300 mm/s`), and stride phase through
    /// [`crate::character_kernel::step_character_body`] with `update_locomotion_gait: true`.
    #[allow(clippy::too_many_arguments)]
    pub fn step_npc_character_physics_with_gait(
        &mut self,
        scene: &SettlementScene,
        prev_xz: (i32, i32),
        x_mm: &mut i32,
        z_mm: &mut i32,
        vx_mm: &mut i32,
        vz_mm: &mut i32,
        elevation_mm: &mut i32,
        floor_level: &mut u8,
        active_building: &mut Option<u16>,
        anim_state: &mut u8,
        anim_phase: &mut u16,
        radius_mm: i32,
        allow_smooth_door_pass: bool,
    ) -> crate::character_kernel::CharacterStepOutcome {
        let mut body = crate::character_kernel::CharacterBody {
            x_mm: *x_mm,
            z_mm: *z_mm,
            elevation_mm: *elevation_mm,
            vx_mm: *vx_mm,
            vz_mm: *vz_mm,
            floor_level: *floor_level,
            active_building: active_building.map(|b| b as u8),
            anim_state: *anim_state,
            anim_phase: *anim_phase,
            radius_mm,
            ..Default::default()
        };
        let intent = crate::character_kernel::CharacterMoveIntent {
            desire_vx_mm: *vx_mm,
            desire_vz_mm: *vz_mm,
            allow_smooth_door: allow_smooth_door_pass,
            enforce_water_guard: true,
            enforce_building_exclusion: false,
            position_pre_integrated: true,
            stride_phase_per_mm: 32,
            stride_phase_max_inc: 2_800,
            update_locomotion_gait: true,
            run_speed_threshold_mm_s: 2_800,
            ..Default::default()
        };
        let prev_bldg = *active_building;
        let outcome =
            crate::character_kernel::step_character_body(&mut body, intent, scene, prev_xz);
        if allow_smooth_door_pass
            && (outcome.bumped_door.is_some()
                || (!outcome.stair_floor_changed
                    && body.active_building.map(u16::from) != prev_bldg))
        {
            self.doorway_traversals_total = self.doorway_traversals_total.saturating_add(1);
        }
        if outcome.stair_floor_changed {
            self.stair_transitions_total = self.stair_transitions_total.saturating_add(1);
        }
        *x_mm = body.x_mm;
        *z_mm = body.z_mm;
        *vx_mm = body.vx_mm;
        *vz_mm = body.vz_mm;
        *elevation_mm = body.elevation_mm;
        *floor_level = body.floor_level;
        *active_building = body.active_building.map(u16::from);
        *anim_state = body.anim_state;
        *anim_phase = body.anim_phase;
        outcome
    }

    /// Steps a single physical `LiveCarrierAgent` (`LogisticsJobBoard` claim -> pickup -> 3D path
    /// -> deliver -> real stock transfer & conserved sector wage, with lossless cancel on flee/death!).
    pub fn step_single_carrier(
        &mut self,
        carrier: &mut LiveCarrierAgent,
        agents: &mut AgentStore,
        supply_chain: &mut SupplyChainState,
        scene: &SettlementScene,
    ) -> (i32, i32) {
        self.step_single_carrier_with_fx(carrier, agents, supply_chain, scene, None)
    }

    /// Wave-10 (`M118`): Steps a physical `LiveCarrierAgent` with weighted/swept-LOS replanning,
    /// 5-ray forward whiskers, non-oscillating detour control, and unified `SkuInteractionFxRing` cues.
    pub fn step_single_carrier_with_fx(
        &mut self,
        carrier: &mut LiveCarrierAgent,
        agents: &mut AgentStore,
        supply_chain: &mut SupplyChainState,
        scene: &SettlementScene,
        mut sku_fx: Option<(&mut SkuInteractionFxRing, u32)>,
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
            carrier.leg_best_dist_mm = i32::MAX;
            carrier.leg_stalled_ticks = 0;
            carrier.leg_total_stalled_ticks = 0;
            carrier.leg_replan_attempts = 0;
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
                carrier.last_pos_mm = (ax, az);
                carrier.stuck_ticks = 0;
                carrier.detour_ticks = 0;
                carrier.leg_best_dist_mm = i32::MAX;
                carrier.leg_stalled_ticks = 0;
                carrier.leg_total_stalled_ticks = 0;
                carrier.leg_replan_attempts = 0;
                carrier.path = self
                    .plan_path_3d_with_scene(ax, az, afloor, ox, oz, ofloor, Some(scene))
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
            if dist_manh + 240 < carrier.leg_best_dist_mm {
                carrier.leg_best_dist_mm = dist_manh;
                carrier.leg_stalled_ticks = 0;
            } else {
                carrier.leg_stalled_ticks = carrier.leg_stalled_ticks.saturating_add(1);
                carrier.leg_total_stalled_ticks = carrier.leg_total_stalled_ticks.saturating_add(1);
            }

            // Wave-8 (`ODY-S5`): Stuck-carrier watchdog breaks infinite detour oscillations!
            // - >= 900 cumulative stalled ticks (or >= 4 failed replans on one leg) -> cancel order
            //   cleanly, return cargo/nightsoil with exact conservation, and free carrier.
            // - >= 180 stalled ticks near non-stair/non-doorway apron (<= 2.6 m) -> advance cleanly.
            // - Every 240 stalled ticks -> replan fresh 3D A* path (preserving cumulative stall total!).
            if carrier.leg_total_stalled_ticks >= 900 || carrier.leg_replan_attempts >= 4 {
                if let Some(oid) = carrier.active_order_id.take() {
                    let _ = supply_chain.jobs.cancel_and_return_cargo(
                        oid,
                        &mut supply_chain.venues,
                        &mut supply_chain.sanitation,
                    );
                }
                carrier.carrying = false;
                carrier.carried_prop = CarriedPropKind::None;
                carrier.path = NpcPath3d::default();
                carrier.stuck_ticks = 0;
                carrier.detour_ticks = 0;
                carrier.leg_best_dist_mm = i32::MAX;
                carrier.leg_stalled_ticks = 0;
                carrier.leg_total_stalled_ticks = 0;
                carrier.leg_replan_attempts = 0;
                carrier.leg_cancels_total = carrier.leg_cancels_total.saturating_add(1);
                carrier.dwell_ticks = 45;
                agents.set_agent_activity(
                    i,
                    LiveActivityGoal::HaulingLogistics,
                    CarriedPropKind::None,
                );
                return (0, 0);
            }

            let close_final_apron = carrier.leg_stalled_ticks >= 150
                && !wp.is_stair
                && !wp.is_doorway
                && dist_manh <= 3_000
                && afloor == wp.floor_level;
            if (dist_manh <= arrive_thresh && afloor == wp.floor_level) || close_final_apron {
                carrier.path.advance();
                carrier.stuck_ticks = 0;
                carrier.detour_ticks = 0;
                carrier.leg_best_dist_mm = i32::MAX;
                carrier.leg_stalled_ticks = 0;
                carrier.leg_total_stalled_ticks = 0;
                carrier.leg_replan_attempts = 0;
            } else {
                if carrier.leg_stalled_ticks >= 240
                    && let Some(oid) = carrier.active_order_id
                    && let Some(ord) = supply_chain
                        .jobs
                        .orders
                        .iter()
                        .find(|o| o.id == oid)
                        .copied()
                {
                    if carrier.path.idx > 0
                        && let Some(prev_wp) = carrier
                            .path
                            .waypoints
                            .get(usize::from(carrier.path.idx - 1))
                    {
                        self.mark_edge_blocked(prev_wp.node_id, wp.node_id, 360);
                    }
                    let target_venue = if carrier.carrying {
                        ord.dest
                    } else {
                        ord.origin
                    };
                    let (tx, tz, tfloor) = self.supply_venue_anchor_3d(target_venue);
                    carrier.path = self
                        .plan_path_3d_with_scene(ax, az, afloor, tx, tz, tfloor, Some(scene))
                        .unwrap_or_else(|| {
                            NpcPath3d::single_point(tx, tz, scene.ground_height_mm(tx, tz), tfloor)
                        });
                    self.congestion_replans_total = self.congestion_replans_total.saturating_add(1);
                    carrier.stuck_ticks = 0;
                    carrier.detour_ticks = 0;
                    carrier.leg_best_dist_mm = carrier
                        .path
                        .current()
                        .map_or(i32::MAX, |nw| (nw.x_mm - ax).abs() + (nw.z_mm - az).abs());
                    carrier.leg_stalled_ticks = 0;
                    carrier.leg_replan_attempts = carrier.leg_replan_attempts.saturating_add(1);
                    carrier.leg_replans_total = carrier.leg_replans_total.saturating_add(1);
                }
                if !wp.is_stair {
                    if carrier.detour_ticks == 0 {
                        carrier.stuck_ticks = carrier.stuck_ticks.saturating_add(1);
                        if carrier.stuck_ticks >= 16 {
                            let net_moved = (ax - carrier.last_pos_mm.0).abs()
                                + (az - carrier.last_pos_mm.1).abs();
                            carrier.last_pos_mm = (ax, az);
                            carrier.stuck_ticks = 0;
                            if net_moved < 240 {
                                carrier.detour_ticks = 48;
                                if carrier.leg_stalled_ticks <= 24
                                    && gx.abs() >= 180
                                    && gz.abs() > gx.abs()
                                {
                                    carrier.detour_sign =
                                        if (gz < 0 && gx > 0) || (gz > 0 && gx < 0) {
                                            1
                                        } else {
                                            -1
                                        };
                                } else {
                                    carrier.detour_sign = -carrier.detour_sign;
                                }
                            }
                        }
                    } else {
                        // Allow 24 ticks (> 12-tick 90° turn at 1_400/tick + stride) before checking
                        // detour progress so carriers never oscillate left/right in place (`daac509e` parity).
                        carrier.stuck_ticks = carrier.stuck_ticks.saturating_add(1);
                        if carrier.stuck_ticks >= 24 {
                            let net_moved = (ax - carrier.last_pos_mm.0).abs()
                                + (az - carrier.last_pos_mm.1).abs();
                            carrier.last_pos_mm = (ax, az);
                            carrier.stuck_ticks = 0;
                            if net_moved < 240 {
                                carrier.detour_sign = -carrier.detour_sign;
                                carrier.detour_ticks = 48;
                            }
                        } else if carrier.detour_ticks == 1 {
                            carrier.last_pos_mm = (ax, az);
                            carrier.stuck_ticks = 0;
                        }
                    }
                } else {
                    carrier.stuck_ticks = 0;
                    carrier.last_pos_mm = (ax, az);
                }
                let mut target_yaw = atan2_u16(gz, gx);
                let detouring = carrier.detour_ticks > 0 && !wp.is_stair;
                if detouring {
                    carrier.detour_ticks -= 1;
                    // Smooth 90-degree tangent sidestep around market stalls / wall corners
                    let offset = if carrier.detour_sign >= 0 {
                        16_384u16
                    } else {
                        49_152u16
                    };
                    target_yaw = target_yaw.wrapping_add(offset);
                } else if !wp.is_stair
                    && !wp.is_doorway
                    && !wp.is_bridge
                    && !(afloor == 0 && (10_200..=21_200).contains(&az))
                    && dist_manh > 1_400
                    && carrier.stuck_ticks.is_multiple_of(4)
                    && let Some(steered) = Self::probe_five_ray_whiskers(
                        scene,
                        ax,
                        az,
                        afloor,
                        agents.active_building[i].map(|b| b as u8),
                        target_yaw,
                        carrier.detour_sign >= 0,
                    )
                {
                    target_yaw = steered;
                    self.whisker_steers_total = self.whisker_steers_total.saturating_add(1);
                }
                let turn_cap = if detouring {
                    1_400
                } else if wp.is_stair || wp.is_doorway {
                    1_080
                } else {
                    920
                };
                let smooth_yaw = turn_towards_u16(agents.yaw_u16[i], target_yaw, turn_cap);
                agents.yaw_u16[i] = smooth_yaw;
                let base_spd = if carrier.carrying { 2_900 } else { 3_200 };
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
                carrier.carried_prop = CarriedPropKind::from_supply_commodity(ord.commodity);
                carrier.last_pos_mm = (ax, az);
                carrier.stuck_ticks = 0;
                carrier.detour_ticks = 0;
                carrier.leg_best_dist_mm = i32::MAX;
                carrier.leg_stalled_ticks = 0;
                carrier.leg_total_stalled_ticks = 0;
                carrier.leg_replan_attempts = 0;
                let (dx, dz, dfloor) = self.supply_venue_anchor_3d(ord.dest);
                carrier.path = self
                    .plan_path_3d_with_scene(ax, az, afloor, dx, dz, dfloor, Some(scene))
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
                if let Some((ring, tick)) = sku_fx.as_mut() {
                    let (sku_id, comm, dish, profile) = resolve_civic_sku_fx(
                        CivicActionKind::HaulCargo,
                        None,
                        Some(ord.commodity),
                        None,
                    );
                    ring.push(SkuInteractionFxEvent {
                        seq: 0,
                        tick: *tick,
                        actor_kind: SkuFxActorKind::Carrier((carrier.carrier_id & 0xFF) as u8),
                        actor_agent_idx: Some(i),
                        region: WorldRegionId::QingheTown,
                        x_mm: ax,
                        y_mm: agents.elevation_mm[i],
                        z_mm: az,
                        yaw_u16: agents.yaw_u16[i],
                        floor_level: afloor,
                        action: CivicActionKind::HaulCargo,
                        ontology_sku_id: sku_id,
                        commodity: comm,
                        dish_id: dish,
                        profile,
                    });
                }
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
                    // Wave-20 (`W20-4`): Carriers spend excess earned wages above `220 wen` on a
                    // conserved hot meal (`24 wen` -> Kitchen + 2% Yamen tax, `Δcopper == 0`) so
                    // carrier purses never hoard currency out of Qinghe's economy!
                    if carrier.purse_wen > 220 {
                        let _ = supply_chain.treasuries.collect_revenue(
                            &mut carrier.purse_wen,
                            crate::supply_chain::SectorKind::Kitchen,
                            24,
                            200,
                        );
                    }
                    if let Some((ring, tick)) = sku_fx.as_mut() {
                        let (sku_id, comm, dish, profile) = resolve_civic_sku_fx(
                            CivicActionKind::HaulCargo,
                            None,
                            Some(ord.commodity),
                            None,
                        );
                        ring.push(SkuInteractionFxEvent {
                            seq: 0,
                            tick: *tick,
                            actor_kind: SkuFxActorKind::Carrier((carrier.carrier_id & 0xFF) as u8),
                            actor_agent_idx: Some(i),
                            region: WorldRegionId::QingheTown,
                            x_mm: ax,
                            y_mm: agents.elevation_mm[i],
                            z_mm: az,
                            yaw_u16: agents.yaw_u16[i],
                            floor_level: afloor,
                            action: CivicActionKind::HaulCargo,
                            ontology_sku_id: sku_id,
                            commodity: comm,
                            dish_id: dish,
                            profile,
                        });
                    }
                }
                carrier.active_order_id = None;
                carrier.carrying = false;
                carrier.carried_prop = CarriedPropKind::None;
                carrier.leg_best_dist_mm = i32::MAX;
                carrier.leg_stalled_ticks = 0;
                carrier.leg_total_stalled_ticks = 0;
                carrier.leg_replan_attempts = 0;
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
            .u64(self.doorway_traversals_total)
            .u64(self.congestion_replans_total)
            .u64(self.los_shortcuts_total)
            .u64(self.whisker_steers_total)
            .u64(self.blocked_edges_recorded_total);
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

    #[test]
    fn w8_carrier_stuck_watchdog_replans_then_cancels_with_exact_conservation() {
        let mut rng = RngService::new(8_505);
        let content = ContentRegistry::default();
        let atlas = SongRegionAtlas::generate(8_505, 256, &content);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let mut agents = AgentStore::generate(256, 64, &atlas, &scene, &mut rng);
        let mut nav = NpcNavSystem::from_scene(&scene);
        let mut sc = SupplyChainState::new();

        // Seed nightsoil waste at LatrineSanitation and spawn a SanitationCarrier
        sc.sanitation.latrine_waste_units = 6;
        sc.venues.deposit(
            SupplyVenueId::LatrineSanitation,
            SupplyCommodity::NightsoilCompost,
            4,
        );
        let compost_before = sc.venues.total_commodity(SupplyCommodity::NightsoilCompost);
        let waste_before = sc.sanitation.latrine_waste_units;
        let oid = sc
            .jobs
            .create_order(
                SupplyVenueId::LatrineSanitation,
                SupplyVenueId::WestGrainField,
                SupplyCommodity::NightsoilCompost,
                4,
                CarrierKind::SanitationCarrier,
                14,
                100,
            )
            .expect("nightsoil order");

        let agent_idx = 20usize;
        agents.ai_state[agent_idx] = crate::agents::AI_PATROL;
        let (ox, oz, _) = nav.supply_venue_anchor_3d(SupplyVenueId::LatrineSanitation);
        agents.rel_x_mm[agent_idx] = ox;
        agents.rel_z_mm[agent_idx] = oz;
        agents.sync_agent_3d_pose(agent_idx, &scene);
        let mut carrier = LiveCarrierAgent::new(agent_idx, 3_001, CarrierKind::SanitationCarrier);

        // Claim & pick up real nightsoil cargo at origin
        for _ in 0..80 {
            let (vx, vz) = nav.step_single_carrier(&mut carrier, &mut agents, &mut sc, &scene);
            agents.rel_x_mm[agent_idx] += vx / 60;
            agents.rel_z_mm[agent_idx] += vz / 60;
            agents.sync_agent_3d_pose(agent_idx, &scene);
            if carrier.active_order_id == Some(oid) && carrier.carrying {
                break;
            }
        }
        assert!(carrier.carrying, "carrier must load nightsoil cargo");
        assert_eq!(
            sc.venues.total_commodity(SupplyCommodity::NightsoilCompost),
            compost_before - 4
        );
        assert_eq!(sc.sanitation.latrine_waste_units, waste_before - 4);

        // Pin carrier mid-street (far from WestGrainField, ignoring returned velocity) for 1,050 ticks:
        // watchdog must fire multiple 240-tick replans AND then cancel cleanly at >= 900 ticks!
        carrier.dwell_ticks = 0;
        let pin_x = 0;
        let pin_z = 7_500;
        agents.rel_x_mm[agent_idx] = pin_x;
        agents.rel_z_mm[agent_idx] = pin_z;
        agents.sync_agent_3d_pose(agent_idx, &scene);
        for _ in 0..1_050 {
            let _ = nav.step_single_carrier(&mut carrier, &mut agents, &mut sc, &scene);
            agents.rel_x_mm[agent_idx] = pin_x;
            agents.rel_z_mm[agent_idx] = pin_z;
            if carrier.leg_cancels_total >= 1 {
                break;
            }
        }
        assert!(
            carrier.leg_replans_total >= 3,
            "pinned carrier must trigger >= 3 intermediate 240-tick replans before cancel, got {}",
            carrier.leg_replans_total
        );
        assert_eq!(
            carrier.leg_cancels_total, 1,
            "pinned carrier must trigger >= 900-tick cancel watchdog instead of looping forever"
        );
        assert!(carrier.active_order_id.is_none());
        assert!(!carrier.carrying);
        assert_eq!(
            sc.venues.total_commodity(SupplyCommodity::NightsoilCompost),
            compost_before,
            "cancelled nightsoil cargo must return bit-exact to VenueStockLedger"
        );
        assert_eq!(
            sc.sanitation.latrine_waste_units, waste_before,
            "cancelled nightsoil cargo must return bit-exact to SanitationCycleLedger"
        );
    }

    #[test]
    fn w11_qixia_courtyard_corner_escapes_via_clear_moon_gate_to_latrine_south() {
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let mut nav = NpcNavSystem::from_scene(&scene);

        // Inside the NW corner of the Qixia Lotus Garden courtyard wall (`x=6_622, z=23_756`),
        // the Euclidean-nearest street node `(4_400, 21_200)` lies directly behind the solid
        // courtyard wall. `plan_path_3d_with_scene` must prepend a collision-free L-corner escape
        // waypoint through an open moon-gate so both opening legs clear all walls and water!
        let start = (6_622, 23_756);
        let goal = (53_200, 37_200); // LatrineSouth slot 0
        let path = nav
            .plan_path_3d_with_scene(start.0, start.1, 0, goal.0, goal.1, 0, Some(&scene))
            .expect("path from Qixia NW courtyard corner to LatrineSouth");
        assert!(
            path.len >= 3,
            "escape path must include corner + street spine"
        );
        let w0 = path.waypoints[0];
        let w1 = path.waypoints[1];
        assert!(
            nav.outdoor_segment_clear_for_npc(&scene, start.0, start.1, w0.x_mm, w0.z_mm),
            "opening leg {start:?} -> ({},{}) must clear Qixia courtyard walls & pond",
            w0.x_mm,
            w0.z_mm
        );
        assert!(
            nav.outdoor_segment_clear_for_npc(&scene, w0.x_mm, w0.z_mm, w1.x_mm, w1.z_mm),
            "second leg ({},{}) -> ({},{}) must pass cleanly through moon-gate",
            w0.x_mm,
            w0.z_mm,
            w1.x_mm,
            w1.z_mm
        );
    }

    #[test]
    fn w15_npc_nav_physics_updates_locomotion_gait_with_hysteresis() {
        use crate::agents::{ANIM_IDLE, ANIM_RUN, ANIM_WALK};
        let mut rng = RngService::new(42);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let mut nav = NpcNavSystem::from_scene(&scene);

        // Open street position in Qinghe (`(-4_400, 26_000)`)
        let mut x = -4_400;
        let mut z = 26_000;
        let mut vx = 0;
        let mut vz = 2_100;
        let mut elev = scene.ground_height_mm(x, z);
        let mut floor = 0u8;
        let mut bldg: Option<u16> = None;
        let mut anim_state = ANIM_IDLE;
        let mut anim_phase = 0u16;

        // Walk stride (`35 mm/tick = 2_100 mm/s`) -> enters ANIM_WALK & advances phase
        let prev = (x, z);
        z += 35;
        let out = nav.step_npc_character_physics_with_gait(
            &scene,
            prev,
            &mut x,
            &mut z,
            &mut vx,
            &mut vz,
            &mut elev,
            &mut floor,
            &mut bldg,
            &mut anim_state,
            &mut anim_phase,
            320,
            true,
        );
        assert_eq!(out.actual_ds_mm, 35);
        assert_eq!(anim_state, ANIM_WALK);
        assert!(anim_phase > 0);

        // Speed `2_940 mm/s` (`49 mm/tick`, inside hysteresis band `2_500..3_100`) stays ANIM_WALK
        let prev = (x, z);
        vz = 2_940;
        z += 49;
        let _ = nav.step_npc_character_physics_with_gait(
            &scene,
            prev,
            &mut x,
            &mut z,
            &mut vx,
            &mut vz,
            &mut elev,
            &mut floor,
            &mut bldg,
            &mut anim_state,
            &mut anim_phase,
            320,
            true,
        );
        assert_eq!(anim_state, ANIM_WALK);

        // Speed `3_300 mm/s` (`55 mm/tick`, >= 3_100) enters ANIM_RUN, then `2_700 mm/s` stays ANIM_RUN
        let prev = (x, z);
        vz = 3_300;
        z += 55;
        let _ = nav.step_npc_character_physics_with_gait(
            &scene,
            prev,
            &mut x,
            &mut z,
            &mut vx,
            &mut vz,
            &mut elev,
            &mut floor,
            &mut bldg,
            &mut anim_state,
            &mut anim_phase,
            320,
            true,
        );
        assert_eq!(anim_state, ANIM_RUN);

        let prev = (x, z);
        vz = 2_700;
        z += 45;
        let _ = nav.step_npc_character_physics_with_gait(
            &scene,
            prev,
            &mut x,
            &mut z,
            &mut vx,
            &mut vz,
            &mut elev,
            &mut floor,
            &mut bldg,
            &mut anim_state,
            &mut anim_phase,
            320,
            true,
        );
        assert_eq!(anim_state, ANIM_RUN);
    }
}
