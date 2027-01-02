//! M71 True Dynamic GPU Macro-Region Residency Streaming (`<= 3` Active Macro-Regions Simultaneously).
//!
//! Replaces static startup spawning of all 8 continent expansion macro-regions (`R14–R21`) with a
//! deterministic LRU residency streamer strictly capped at `MAX_RESIDENT_MACROS = 3`:
//! - When the player travels to or approaches any of the 8 continent macro-regions (`R14–R21`),
//!   ONLY that region's GPU entities (scenery, water shaders, buoyant vessels, lights, animated HM08
//!   citizens, and XPBD Song cloth banners — all tagged with `RegionEntityScope(reg)`) are spawned.
//! - Whenever `resident_order.len() > 3`, the least-recently-visited macro-region is cleanly evicted:
//!   every entity with `RegionEntityScope(evicted)` is despawned recursively AND its `SongWaterMaterial`
//!   handles are pruned from `WaterHandles`, keeping GPU memory strictly bounded across all 21 regions!

#[path = "macro_interior_render.rs"]
pub mod macro_interior_render;

use bevy::prelude::*;
use jianghu_world::WorldRegionId;
use std::collections::{HashMap, VecDeque};

use crate::{
    SimRes,
    botaniq_flora::spawn_macro_region_botaniq_ecosystem,
    empire_transit_render::spawn_region_imperial_convoys,
    m76_atmosphere_wildlife::spawn_macro_region_wildlife,
    song_cloth::spawn_macro_region_cloth_banners,
    textures::{BotaniqWindMaterial, ProceduralTextures, SongWaterMaterial},
    tomb_render::{spawn_outer_crypt_for_region, spawn_secret_realm_entrances_for_region},
    wave1_render::spawn_wave1_single_region,
    wave2_render::spawn_wave2_single_region,
    wave3_render::spawn_wave3_single_region,
    wave4_render::spawn_wave4_single_region,
    wave5a_render::spawn_wave5a_single_region,
    wave5b_render::spawn_wave5b_single_region,
    world_render::{ActiveRegionResidency, RegionEntityScope, WaterHandles},
};

/// Hard GPU residency cap across the 18 `24 km × 24 km` continent expansion macro-regions (`R14–R31`).
pub const MAX_RESIDENT_MACROS: usize = 3;
/// Overland pre-streaming radius (`450 m`) so approaching travellers pre-spawn the target macro-city
/// ahead of the `420..300 m` horizon-monument crossfade band with zero geometry pop-in.
pub const MACRO_PRESTREAM_RADIUS_M: f32 = 450.0;

/// Finds the closest outer continent macro-city (`R14–R31`) whose anchor lies within
/// `prestream_radius_m` (Euclidean 2D distance in meters) of `(x_mm, z_mm)`.
pub fn nearest_prestream_macro_region(
    x_mm: i32,
    z_mm: i32,
    prestream_radius_m: f32,
) -> Option<(WorldRegionId, f32)> {
    let px_m = x_mm as f32 * 0.001;
    let pz_m = z_mm as f32 * 0.001;
    let mut best: Option<(WorldRegionId, f32)> = None;
    for desc in &jianghu_world::EXPANSION_MACRO_DESCRIPTORS {
        let Some(reg) = desc.world_region else {
            continue;
        };
        if !reg.is_continent_macro() {
            continue;
        }
        let ax_m = desc.anchor_mm.0 as f32 * 0.001;
        let az_m = desc.anchor_mm.1 as f32 * 0.001;
        let dist_m = Vec2::new(px_m - ax_m, pz_m - az_m).length();
        if dist_m <= prestream_radius_m && best.is_none_or(|(_, best_d)| dist_m < best_d) {
            best = Some((reg, dist_m));
        }
    }
    best
}

/// Pure deterministic LRU planner enforcing `resident_order.len() <= MAX_RESIDENT_MACROS` at all times.
#[derive(Clone, Debug, Default)]
pub struct MacroRegionLruCache {
    resident_order: VecDeque<WorldRegionId>,
    pub spawns_total: u32,
    pub evictions_total: u32,
    pub peak_resident_macros: usize,
}

impl MacroRegionLruCache {
    #[inline]
    pub fn resident_count(&self) -> usize {
        self.resident_order.len()
    }

    #[inline]
    pub fn is_resident(&self, region: WorldRegionId) -> bool {
        self.resident_order.contains(&region)
    }

    /// Ensures `region` is resident (if it is one of the 8 continent macro-regions `R14–R21`).
    /// Returns `(to_spawn, to_evict)` so callers atomically despawn `to_evict` and spawn `to_spawn`.
    pub fn ensure_region(
        &mut self,
        region: WorldRegionId,
    ) -> (Option<WorldRegionId>, Option<WorldRegionId>) {
        if !region.is_continent_macro() {
            return (None, None);
        }
        if let Some(pos) = self.resident_order.iter().position(|&r| r == region) {
            // Cache hit: refresh to MRU back without spawning or evicting!
            self.resident_order.remove(pos);
            self.resident_order.push_back(region);
            return (None, None);
        }
        self.resident_order.push_back(region);
        self.spawns_total = self.spawns_total.saturating_add(1);
        let evicted = if self.resident_order.len() > MAX_RESIDENT_MACROS {
            self.evictions_total = self.evictions_total.saturating_add(1);
            self.resident_order.pop_front()
        } else {
            None
        };
        self.peak_resident_macros = self.peak_resident_macros.max(self.resident_order.len());
        (Some(region), evicted)
    }
}

/// Bevy runtime resource tracking live GPU residency & per-region water shader handles.
#[derive(Resource, Default)]
pub struct MacroRegionStreamer {
    pub lru: MacroRegionLruCache,
    pub region_waters: HashMap<WorldRegionId, Vec<Handle<SongWaterMaterial>>>,
    pub despawned_entities_total: u64,
}

/// Dynamic GPU macro-region streaming system: spawns entered macro-regions on demand and cleanly
/// evicts the least-recently-visited macro-region whenever `resident > MAX_RESIDENT_MACROS (3)`.
#[allow(clippy::too_many_arguments)]
pub fn sync_dynamic_macro_region_streaming(
    mut commands: Commands,
    sim: Res<SimRes>,
    tex: Res<ProceduralTextures>,
    asset_server: Option<Res<AssetServer>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut wind_materials: ResMut<Assets<BotaniqWindMaterial>>,
    mut water_materials: ResMut<Assets<SongWaterMaterial>>,
    mut water_handles: Option<ResMut<WaterHandles>>,
    mut streamer: ResMut<MacroRegionStreamer>,
    mut residency: ResMut<ActiveRegionResidency>,
    scoped_q: Query<(Entity, &RegionEntityScope)>,
) {
    let active = sim.0.scene.region_at(sim.0.player.x_mm, sim.0.player.z_mm);
    let target_macro = if active.is_continent_macro() {
        Some(active)
    } else {
        nearest_prestream_macro_region(
            sim.0.player.x_mm,
            sim.0.player.z_mm,
            MACRO_PRESTREAM_RADIUS_M,
        )
        .map(|(reg, _)| reg)
    };
    let (to_spawn, to_evict) =
        target_macro.map_or((None, None), |reg| streamer.lru.ensure_region(reg));

    if let Some(evicted) = to_evict {
        let mut despawned = 0u64;
        for (ent, scope) in &scoped_q {
            if scope.0 == evicted {
                commands.entity(ent).despawn();
                despawned += 1;
            }
        }
        streamer.despawned_entities_total =
            streamer.despawned_entities_total.saturating_add(despawned);
        if let Some(old_waters) = streamer.region_waters.remove(&evicted)
            && let Some(wh) = water_handles.as_mut()
        {
            wh.0.retain(|h| !old_waters.iter().any(|old| old.id() == h.id()));
        }
        println!(
            "[macro_stream] EVICT {:?} ({} entities despawned) | resident={}/{} | total_evictions={}",
            evicted,
            despawned,
            streamer.lru.resident_count(),
            MAX_RESIDENT_MACROS,
            streamer.lru.evictions_total,
        );
    }

    if let Some(spawn_reg) = to_spawn {
        let mut new_waters = Vec::new();
        match spawn_reg {
            WorldRegionId::LinanWestLake
            | WorldRegionId::ChengduBrocade
            | WorldRegionId::DunhuangMogao => {
                spawn_wave1_single_region(
                    spawn_reg,
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    &mut water_materials,
                    &mut new_waters,
                    &tex,
                    &sim.0,
                );
            }
            WorldRegionId::LuoyangLongmen
            | WorldRegionId::YangzhouCanal
            | WorldRegionId::YanyunPass => {
                spawn_wave2_single_region(
                    spawn_reg,
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    &mut water_materials,
                    &mut new_waters,
                    &tex,
                    &sim.0,
                );
            }
            WorldRegionId::GuangzhouFanfang | WorldRegionId::TaishanAscent => {
                spawn_wave3_single_region(
                    spawn_reg,
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    &mut water_materials,
                    &mut new_waters,
                    &tex,
                    &sim.0,
                );
            }
            WorldRegionId::HengshanYuelu
            | WorldRegionId::JianmenPass
            | WorldRegionId::BaidiThreeGorges => {
                spawn_wave4_single_region(
                    spawn_reg,
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    &mut water_materials,
                    &mut new_waters,
                    &tex,
                    &sim.0,
                );
            }
            WorldRegionId::JingdezhenKiln
            | WorldRegionId::WuchangYellowCrane
            | WorldRegionId::LushanWhiteDeer => {
                spawn_wave5a_single_region(
                    spawn_reg,
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    &mut water_materials,
                    &mut new_waters,
                    &tex,
                    &sim.0,
                );
            }
            WorldRegionId::BianheCanalLock
            | WorldRegionId::CangzhouSaltGranary
            | WorldRegionId::LuzhouTeaPost
            | WorldRegionId::ZigongSaltWell => {
                spawn_wave5b_single_region(
                    spawn_reg,
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    &mut water_materials,
                    &mut new_waters,
                    &tex,
                    &sim.0,
                );
            }
            _ => {}
        }
        spawn_macro_region_cloth_banners(spawn_reg, &mut commands, &mut meshes, &mut materials);
        spawn_region_imperial_convoys(spawn_reg, &mut commands, &tex, &sim.0);
        spawn_macro_region_botaniq_ecosystem(
            spawn_reg,
            &mut commands,
            &mut meshes,
            &mut wind_materials,
            &tex,
        );
        spawn_macro_region_wildlife(spawn_reg, &mut commands, &tex);
        // M102: Stream walkable 3D cutaway flagship interior for all 18 outer macro cities (`R14–R31`)
        // under `RegionEntityScope(spawn_reg)` so `<= 3/3` LRU eviction cleans up 100% of entities.
        if let Some(int_sum) = macro_interior_render::spawn_macro_city_interior(
            spawn_reg,
            &mut commands,
            &mut meshes,
            &mut materials,
            &tex,
        ) {
            println!(
                "[macro_interior] SPAWN {:?} | rooms={} doors={} props={} lamps={}",
                spawn_reg,
                int_sum.rooms_spawned,
                int_sum.doorways_spawned,
                int_sum.props_spawned,
                int_sum.lamps_spawned,
            );
        }
        // M106: Stream outer Wave 4–5B secret underground crypt entrance & vaulted rooms (`R22–R31`)
        // under `RegionEntityScope(spawn_reg)` respecting the `<= 3/3` LRU eviction cap.
        if let Some(crypt_sum) = spawn_outer_crypt_for_region(
            spawn_reg,
            &mut commands,
            &mut meshes,
            &mut materials,
            &tex,
        ) {
            println!(
                "[outer_crypt] SPAWN {:?} | rooms={} arch_ribs={} pillars={} braziers={} props={}",
                spawn_reg,
                crypt_sum.rooms_spawned,
                crypt_sum.arch_ribs_spawned,
                crypt_sum.pillars_spawned,
                crypt_sum.braziers_spawned,
                crypt_sum.props_spawned,
            );
        }
        // Wave-22 (`W22-6`): Stream concealed outer-continent secret realm entrances & subtle
        // environmental clue tells under `RegionEntityScope(spawn_reg)` (`<= 3/3` LRU eviction safe!).
        if let Some(sec_sum) = spawn_secret_realm_entrances_for_region(
            spawn_reg,
            &mut commands,
            &mut meshes,
            &mut materials,
            &tex,
            asset_server.as_deref(),
        ) {
            println!(
                "[secret_realm_stream] SPAWN {:?} | entrances={} clues={} puzzle_pieces={}",
                spawn_reg,
                sec_sum.entrances_spawned,
                sec_sum.clues_spawned,
                sec_sum.puzzle_pieces_spawned,
            );
        }
        if !new_waters.is_empty() {
            if let Some(wh) = water_handles.as_mut() {
                wh.0.extend(new_waters.iter().cloned());
            }
            streamer.region_waters.insert(spawn_reg, new_waters);
        }
        println!(
            "[macro_stream] SPAWN {:?} | resident={}/{} | spawns={} evictions={}",
            spawn_reg,
            streamer.lru.resident_count(),
            MAX_RESIDENT_MACROS,
            streamer.lru.spawns_total,
            streamer.lru.evictions_total,
        );
    }

    // Keep public residency telemetry strictly up to date (`<= 3` guaranteed invariant!)
    residency.max_resident_macros = MAX_RESIDENT_MACROS;
    residency.resident_macros_count = streamer.lru.resident_count();
    residency.peak_resident_macros = streamer.lru.peak_resident_macros;
    residency.spawns_total = streamer.lru.spawns_total;
    residency.evictions_total = streamer.lru.evictions_total;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m71_macro_region_lru_enforces_strict_max_3_resident_cap_across_all_8_continent_regions() {
        let mut lru = MacroRegionLruCache::default();
        // Core hub visits must never consume macro residency slots!
        assert_eq!(lru.ensure_region(WorldRegionId::QingheTown), (None, None));
        assert_eq!(lru.ensure_region(WorldRegionId::QuanzhouPort), (None, None));
        assert_eq!(lru.resident_count(), 0);

        let all_18_macros = [
            WorldRegionId::LinanWestLake,
            WorldRegionId::ChengduBrocade,
            WorldRegionId::DunhuangMogao,
            WorldRegionId::LuoyangLongmen,
            WorldRegionId::YangzhouCanal,
            WorldRegionId::YanyunPass,
            WorldRegionId::GuangzhouFanfang,
            WorldRegionId::TaishanAscent,
            WorldRegionId::HengshanYuelu,
            WorldRegionId::JianmenPass,
            WorldRegionId::BaidiThreeGorges,
            WorldRegionId::JingdezhenKiln,
            WorldRegionId::WuchangYellowCrane,
            WorldRegionId::LushanWhiteDeer,
            WorldRegionId::BianheCanalLock,
            WorldRegionId::CangzhouSaltGranary,
            WorldRegionId::LuzhouTeaPost,
            WorldRegionId::ZigongSaltWell,
        ];
        for (i, &reg) in all_18_macros.iter().enumerate() {
            let (spawned, evicted) = lru.ensure_region(reg);
            assert_eq!(spawned, Some(reg));
            if i < MAX_RESIDENT_MACROS {
                assert_eq!(evicted, None);
            } else {
                assert_eq!(evicted, Some(all_18_macros[i - MAX_RESIDENT_MACROS]));
            }
            assert!(
                lru.resident_count() <= MAX_RESIDENT_MACROS,
                "GPU macro residency exceeded strict cap {MAX_RESIDENT_MACROS}!"
            );
            assert!(lru.is_resident(reg));
        }
        assert_eq!(lru.resident_count(), 3);
        assert_eq!(lru.peak_resident_macros, 3);
        assert_eq!(lru.spawns_total, 18);
        assert_eq!(lru.evictions_total, 15);

        // Cache hit on LuzhouTeaPost promotes it to MRU (zero spawn, zero evict!)
        assert_eq!(
            lru.ensure_region(WorldRegionId::LuzhouTeaPost),
            (None, None)
        );
        assert_eq!(lru.spawns_total, 18);
        assert_eq!(lru.evictions_total, 15);

        // Revisiting previously evicted Lin'an cleanly spawns Lin'an and evicts CangzhouSaltGranary (the LRU)!
        assert_eq!(
            lru.ensure_region(WorldRegionId::LinanWestLake),
            (
                Some(WorldRegionId::LinanWestLake),
                Some(WorldRegionId::CangzhouSaltGranary)
            )
        );
        assert_eq!(lru.resident_count(), 3);
        assert_eq!(lru.peak_resident_macros, 3);
        assert_eq!(lru.spawns_total, 19);
        assert_eq!(lru.evictions_total, 16);
    }

    #[test]
    fn m102_headless_ecs_spawns_and_evicts_all_18_outer_cutaway_interiors_within_lru_cap() {
        use macro_interior_render::{
            MacroCityInteriorRoot, MacroCutawayDoorwayVis, MacroCutawayLampVis,
            MacroCutawayPropVis, MacroCutawayRoomVis, MacroInteriorMaterials,
            segment_wall_around_openings, spawn_macro_city_interior_spec,
        };

        // Pure wall-segmentation sanity check: opening in middle splits cleanly into two segments.
        let segs = segment_wall_around_openings(-6_000, 6_000, &[(-1_100, 1_100)]);
        assert_eq!(segs, vec![(-6_000, -1_100), (1_100, 6_000)]);

        let all_18_macros = [
            WorldRegionId::LinanWestLake,
            WorldRegionId::ChengduBrocade,
            WorldRegionId::DunhuangMogao,
            WorldRegionId::LuoyangLongmen,
            WorldRegionId::YangzhouCanal,
            WorldRegionId::YanyunPass,
            WorldRegionId::GuangzhouFanfang,
            WorldRegionId::TaishanAscent,
            WorldRegionId::HengshanYuelu,
            WorldRegionId::JianmenPass,
            WorldRegionId::BaidiThreeGorges,
            WorldRegionId::JingdezhenKiln,
            WorldRegionId::WuchangYellowCrane,
            WorldRegionId::LushanWhiteDeer,
            WorldRegionId::BianheCanalLock,
            WorldRegionId::CangzhouSaltGranary,
            WorldRegionId::LuzhouTeaPost,
            WorldRegionId::ZigongSaltWell,
        ];

        let mut world = World::new();
        world.insert_resource(Assets::<Mesh>::default());
        world.insert_resource(Assets::<StandardMaterial>::default());
        let mats = {
            let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
            MacroInteriorMaterials::headless_default(&mut materials)
        };

        let mut lru = MacroRegionLruCache::default();
        let mut total_rooms_seen = 0usize;
        let mut total_doors_seen = 0usize;
        let mut total_props_seen = 0usize;
        let mut total_lamps_seen = 0usize;

        for (step, &reg) in all_18_macros.iter().enumerate() {
            let spec = jianghu_world::build_macro_city_interior(reg)
                .unwrap_or_else(|| panic!("expected M102 cutaway interior for {reg:?}"));
            let (to_spawn, to_evict) = lru.ensure_region(reg);
            assert_eq!(to_spawn, Some(reg));

            // Evict least-recently-used region via `RegionEntityScope` exactly like live streamer.
            if let Some(evicted) = to_evict {
                let victims: Vec<Entity> = world
                    .query::<(Entity, &RegionEntityScope)>()
                    .iter(&world)
                    .filter_map(|(e, scope)| (scope.0 == evicted).then_some(e))
                    .collect();
                assert!(
                    !victims.is_empty(),
                    "evicted region {evicted:?} must have had resident root entities"
                );
                for ent in victims {
                    world.despawn(ent);
                }
                // Verify ZERO leftover rooms, doorways, props, or lamps for the evicted region!
                let leftover_roots = world
                    .query::<&MacroCityInteriorRoot>()
                    .iter(&world)
                    .filter(|r| r.region == evicted)
                    .count();
                let leftover_rooms = world
                    .query::<&MacroCutawayRoomVis>()
                    .iter(&world)
                    .filter(|r| r.region == evicted)
                    .count();
                let leftover_props = world
                    .query::<&MacroCutawayPropVis>()
                    .iter(&world)
                    .filter(|p| p.region == evicted)
                    .count();
                assert_eq!(leftover_roots, 0, "evicted root leaked for {evicted:?}");
                assert_eq!(leftover_rooms, 0, "evicted rooms leaked for {evicted:?}");
                assert_eq!(leftover_props, 0, "evicted props leaked for {evicted:?}");
            }

            // Spawn the new region's 3D cutaway interior via real Bevy Commands.
            let summary = world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
                let mut cmd_queue = bevy::ecs::world::CommandQueue::default();
                let sum = {
                    let mut commands = Commands::new(&mut cmd_queue, world);
                    spawn_macro_city_interior_spec(&spec, &mut commands, &mut meshes, &mats, None)
                };
                cmd_queue.apply(world);
                sum
            });

            assert_eq!(summary.region, reg);
            assert_eq!(summary.rooms_spawned, spec.rooms.len());
            assert_eq!(summary.doorways_spawned, spec.doorways.len());
            assert_eq!(summary.props_spawned, spec.props.len());
            assert!(
                summary.lamps_spawned >= spec.rooms.len() * 2,
                "every cutaway room in {reg:?} must have >= 2 warm lamps"
            );
            assert!(
                summary.walls_spawned >= spec.rooms.len() * 2,
                "every cutaway room in {reg:?} must have segmented walls"
            );

            total_rooms_seen += summary.rooms_spawned;
            total_doors_seen += summary.doorways_spawned;
            total_props_seen += summary.props_spawned;
            total_lamps_seen += summary.lamps_spawned;

            // Verify live ECS entities match summary AND total resident interiors never exceed `<= 3/3`!
            let resident_roots: Vec<MacroCityInteriorRoot> = world
                .query::<&MacroCityInteriorRoot>()
                .iter(&world)
                .copied()
                .collect();
            assert_eq!(
                resident_roots.len(),
                (step + 1).min(MAX_RESIDENT_MACROS),
                "resident 3D cutaway interiors must strictly respect <= {MAX_RESIDENT_MACROS} LRU cap"
            );
            assert!(resident_roots.iter().any(|r| r.region == reg));
            let reg_rooms = world
                .query::<&MacroCutawayRoomVis>()
                .iter(&world)
                .filter(|r| r.region == reg)
                .count();
            let reg_doors = world
                .query::<&MacroCutawayDoorwayVis>()
                .iter(&world)
                .filter(|d| d.region == reg)
                .count();
            let reg_props = world
                .query::<&MacroCutawayPropVis>()
                .iter(&world)
                .filter(|p| p.region == reg)
                .count();
            let reg_lamps = world
                .query::<&MacroCutawayLampVis>()
                .iter(&world)
                .filter(|l| l.region == reg)
                .count();
            assert_eq!(reg_rooms, spec.rooms.len());
            assert_eq!(reg_doors, spec.doorways.len());
            assert_eq!(reg_props, spec.props.len());
            assert_eq!(reg_lamps, summary.lamps_spawned);
        }

        // All 18 outer macro cities (44 rooms, 52 doorways, 243 props) verified live in ECS!
        assert_eq!(total_rooms_seen, 44);
        assert_eq!(total_doors_seen, 52);
        assert_eq!(total_props_seen, 243);
        assert!(total_lamps_seen >= 88);
        assert_eq!(lru.resident_count(), MAX_RESIDENT_MACROS);
        assert_eq!(lru.evictions_total, 15);
    }

    #[test]
    fn b1_macro_prestream_triggers_at_450m_and_preserves_max_3_lru_cap() {
        const {
            assert!(MACRO_PRESTREAM_RADIUS_M >= 450.0);
        }
        // Wuchang Yellow Crane Tower anchor: (-400 m, +1750 m)
        assert_eq!(
            nearest_prestream_macro_region(-400_000, 1_285_000, MACRO_PRESTREAM_RADIUS_M),
            None,
            "465m north of Wuchang must not prestream yet"
        );

        let (pre_reg, pre_dist) =
            nearest_prestream_macro_region(-400_000, 1_302_000, MACRO_PRESTREAM_RADIUS_M)
                .expect("448m north of Wuchang must trigger 450m overland prestream");
        assert_eq!(pre_reg, WorldRegionId::WuchangYellowCrane);
        assert!((pre_dist - 448.0).abs() < 0.5);

        let mut lru = MacroRegionLruCache::default();
        assert_eq!(
            lru.ensure_region(pre_reg),
            (Some(WorldRegionId::WuchangYellowCrane), None)
        );
        assert!(lru.is_resident(WorldRegionId::WuchangYellowCrane));

        // Walking across the 420->300m crossfade band and into the city hits resident cache (zero pop!)
        for z_mm in [1_330_000, 1_390_000, 1_450_000, 1_670_000, 1_750_000] {
            let (reg, _) = nearest_prestream_macro_region(-400_000, z_mm, MACRO_PRESTREAM_RADIUS_M)
                .expect("approaching Wuchang remains inside prestream radius");
            assert_eq!(reg, WorldRegionId::WuchangYellowCrane);
            assert_eq!(lru.ensure_region(reg), (None, None));
        }
        assert_eq!(lru.spawns_total, 1);
        assert_eq!(lru.evictions_total, 0);

        // Pre-streaming across 6 outer macro-cities strictly preserves MAX_RESIDENT_MACROS = 3!
        for desc in jianghu_world::EXPANSION_MACRO_DESCRIPTORS.iter().take(6) {
            let expected = desc.world_region.unwrap();
            let approach_z_mm = desc.anchor_mm.1 - 445_000;
            let (found, dist) = nearest_prestream_macro_region(
                desc.anchor_mm.0,
                approach_z_mm,
                MACRO_PRESTREAM_RADIUS_M,
            )
            .expect("445m approach must match target macro-city");
            assert_eq!(found, expected);
            assert!(dist <= MACRO_PRESTREAM_RADIUS_M);
            let _ = lru.ensure_region(found);
            assert!(lru.resident_count() <= MAX_RESIDENT_MACROS);
        }
        assert_eq!(lru.resident_count(), MAX_RESIDENT_MACROS);
        assert_eq!(lru.peak_resident_macros, MAX_RESIDENT_MACROS);
    }

    #[test]
    fn w22_macro_streaming_evicts_outer_secret_realm_entrances_within_3_region_lru_cap() {
        use crate::tomb_render::{
            SecretRealmClueVis, SecretRealmEntranceRoot, SecretRealmMaterials,
            spawn_secret_realm_entrance_assembly,
        };
        use jianghu_world::SECRET_REALM_SPECS;

        let outer_specs: Vec<_> = SECRET_REALM_SPECS
            .iter()
            .filter(|s| s.region.is_continent_macro())
            .collect();
        assert_eq!(
            outer_specs.len(),
            7,
            "expected exactly 7 outer-continent Wave-22 secret realms"
        );

        let mut world = World::new();
        world.insert_resource(Assets::<Mesh>::default());
        world.insert_resource(Assets::<StandardMaterial>::default());
        let mats = {
            let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
            SecretRealmMaterials::headless_default(&mut materials)
        };

        let mut lru = MacroRegionLruCache::default();
        for spec in &outer_specs {
            let (to_spawn, to_evict) = lru.ensure_region(spec.region);
            if let Some(evicted) = to_evict {
                let mut q = world.query::<(Entity, &RegionEntityScope)>();
                let doom: Vec<Entity> = q
                    .iter(&world)
                    .filter(|(_, sc)| sc.0 == evicted)
                    .map(|(e, _)| e)
                    .collect();
                assert!(
                    !doom.is_empty(),
                    "evicted outer region {evicted:?} must despawn its scoped secret entrance & clues"
                );
                for ent in doom {
                    world.entity_mut(ent).despawn();
                }
            }
            if let Some(spawn_reg) = to_spawn {
                let y = spec.surface_elev_mm as f32 * 0.001;
                world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
                    let mut commands = world.commands();
                    spawn_secret_realm_entrance_assembly(
                        spec,
                        y,
                        [y, y],
                        Some(spawn_reg),
                        &mut commands,
                        &mut meshes,
                        &mats,
                        None,
                    );
                    world.flush();
                });
            }
            assert!(lru.resident_count() <= MAX_RESIDENT_MACROS);
            let mut ent_q = world.query::<&SecretRealmEntranceRoot>();
            assert!(
                ent_q.iter(&world).count() <= MAX_RESIDENT_MACROS,
                "active streamed secret entrances must stay <= MAX_RESIDENT_MACROS"
            );
            let mut clue_q = world.query::<&SecretRealmClueVis>();
            assert!(
                clue_q.iter(&world).count() <= MAX_RESIDENT_MACROS * 2,
                "active streamed secret clues must stay <= 2 * MAX_RESIDENT_MACROS"
            );
        }
        assert_eq!(lru.resident_count(), MAX_RESIDENT_MACROS);
        assert_eq!(lru.evictions_total, 4);
    }
}
