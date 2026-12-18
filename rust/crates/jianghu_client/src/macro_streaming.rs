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
    wave1_render::spawn_wave1_single_region,
    wave2_render::spawn_wave2_single_region,
    wave3_render::spawn_wave3_single_region,
    wave4_render::spawn_wave4_single_region,
    wave5a_render::spawn_wave5a_single_region,
    wave5b_render::spawn_wave5b_single_region,
    world_render::{ActiveRegionResidency, RegionEntityScope, WaterHandles},
};

/// Hard GPU residency cap across the 8 `24 km × 24 km` continent expansion macro-regions (`R14–R21`).
pub const MAX_RESIDENT_MACROS: usize = 3;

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

    #[cfg(test)]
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
    let (to_spawn, to_evict) = streamer.lru.ensure_region(active);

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
}
