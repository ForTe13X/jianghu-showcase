//! Deterministic multi-county macro chunk streamer spanning the 23-circuit, 320-county Northern
//! Song Dynasty regional atlas (`1,680 km × 1,680 km`, 24 m chunk grain matching `survival-lab`).
//!
//! Maintains a centered `5×5` streamed neighborhood (`25` active chunks) around the player's
//! `ChunkCoord`, resolving nearest historical circuit/county & deterministic procedural border
//! biome metadata strictly via integer coordinates (zero Bevy/SceneTree dependencies).

use crate::atlas::{BiomeKind, QINGHE_COUNTY_ID, SONG_CIRCUITS, SongRegionAtlas};
use jianghu_core::{CHUNK_SIZE_MM, ChunkCoord, rng::mix_u64};

/// Stream half-radius in 24 m chunks (`2` => `5×5 = 25` active streamed chunks around the player).
pub const STREAM_RADIUS_CHUNKS: i32 = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamedChunkSummary {
    pub coord: ChunkCoord,
    pub county_id: u16,
    pub circuit_name_zh: &'static str,
    pub biome: BiomeKind,
    pub is_handcrafted_hub: bool,
    pub ambient_tree_budget: u16,
    pub ambient_hamlet_count: u8,
    pub content_seed: u64,
}

#[derive(Clone, Debug)]
pub struct ActiveChunkWindow {
    pub center: ChunkCoord,
    pub active_county_id: u16,
    pub active_circuit_zh: &'static str,
    pub active_county_zh: String,
    pub active_biome: BiomeKind,
    pub chunks: Vec<StreamedChunkSummary>,
    pub transitions_total: u32,
    pub chunks_loaded_total: u32,
    pub chunks_evicted_total: u32,
}

impl ActiveChunkWindow {
    pub fn new(atlas: &SongRegionAtlas, origin: ChunkCoord) -> Self {
        let chunks = build_window(atlas, origin, origin);
        let center_info = chunks
            .iter()
            .find(|c| c.coord == origin)
            .cloned()
            .expect("stream window always includes center chunk");
        let county_zh = atlas.counties[center_info.county_id as usize]
            .name_zh
            .clone();
        let loaded = chunks.len() as u32;
        Self {
            center: origin,
            active_county_id: center_info.county_id,
            active_circuit_zh: center_info.circuit_name_zh,
            active_county_zh: county_zh,
            active_biome: center_info.biome,
            chunks,
            transitions_total: 0,
            chunks_loaded_total: loaded,
            chunks_evicted_total: 0,
        }
    }

    /// Updates the resident `5×5` chunk window when local millimeter coordinates cross a 24 m seam.
    pub fn update_for_local_pos(
        &mut self,
        atlas: &SongRegionAtlas,
        origin: ChunkCoord,
        rel_x_mm: i32,
        rel_z_mm: i32,
    ) -> bool {
        let next = ChunkCoord {
            x: origin.x + rel_x_mm.div_euclid(CHUNK_SIZE_MM),
            z: origin.z + rel_z_mm.div_euclid(CHUNK_SIZE_MM),
        };
        if next == self.center {
            return false;
        }
        let next_chunks = build_window(atlas, next, origin);
        let evicted = self
            .chunks
            .iter()
            .filter(|old| !next_chunks.iter().any(|n| n.coord == old.coord))
            .count() as u32;
        let loaded = next_chunks
            .iter()
            .filter(|n| !self.chunks.iter().any(|old| old.coord == n.coord))
            .count() as u32;
        if let Some(c) = next_chunks.iter().find(|c| c.coord == next) {
            self.active_county_id = c.county_id;
            self.active_circuit_zh = c.circuit_name_zh;
            self.active_county_zh = atlas.counties[c.county_id as usize].name_zh.clone();
            self.active_biome = c.biome;
        }
        self.center = next;
        self.chunks = next_chunks;
        self.transitions_total += 1;
        self.chunks_loaded_total += loaded;
        self.chunks_evicted_total += evicted;
        true
    }
}

fn build_window(
    atlas: &SongRegionAtlas,
    center: ChunkCoord,
    hub_origin: ChunkCoord,
) -> Vec<StreamedChunkSummary> {
    let side = (STREAM_RADIUS_CHUNKS * 2 + 1) as usize;
    let mut out = Vec::with_capacity(side * side);
    for dz in -STREAM_RADIUS_CHUNKS..=STREAM_RADIUS_CHUNKS {
        for dx in -STREAM_RADIUS_CHUNKS..=STREAM_RADIUS_CHUNKS {
            let coord = ChunkCoord {
                x: center.x + dx,
                z: center.z + dz,
            };
            let is_hub = (coord.x - hub_origin.x).abs() <= 4 && (coord.z - hub_origin.z).abs() <= 4;
            let county_id = if is_hub {
                QINGHE_COUNTY_ID
            } else {
                nearest_county_id(atlas, coord)
            };
            let county = &atlas.counties[county_id as usize];
            let circuit = &SONG_CIRCUITS[county.circuit_id as usize];
            let seed = mix_u64(
                atlas.seed
                    ^ (u64::from(coord.x as u32) << 32)
                    ^ u64::from(coord.z as u32)
                    ^ 0x5A17_C0DE_u64,
            );
            let ambient_tree_budget = match county.biome {
                BiomeKind::BambooHighland | BiomeKind::TeaFoothill => 42 + (seed % 24) as u16,
                BiomeKind::RiverDelta | BiomeKind::AlluvialPlain | BiomeKind::JiangnanCanal => {
                    28 + (seed % 18) as u16
                }
                _ => 16 + (seed % 14) as u16,
            };
            let ambient_hamlet_count = if is_hub { 0 } else { (seed % 3) as u8 };
            out.push(StreamedChunkSummary {
                coord,
                county_id,
                circuit_name_zh: circuit.name_zh,
                biome: county.biome,
                is_handcrafted_hub: is_hub,
                ambient_tree_budget,
                ambient_hamlet_count,
                content_seed: seed,
            });
        }
    }
    out
}

fn nearest_county_id(atlas: &SongRegionAtlas, coord: ChunkCoord) -> u16 {
    let mut best_id = QINGHE_COUNTY_ID;
    let mut best_d2 = i64::MAX;
    for c in &atlas.counties {
        let dx = i64::from(c.center_chunk.x - coord.x);
        let dz = i64::from(c.center_chunk.z - coord.z);
        let d2 = dx * dx + dz * dz;
        if d2 < best_d2 {
            best_d2 = d2;
            best_id = c.id;
        }
    }
    best_id
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas::QINGHE_ORIGIN_CHUNK;
    use jianghu_core::ContentRegistry;

    #[test]
    fn chunk_window_streams_and_evicts_deterministically_across_song_atlas() {
        let atlas = SongRegionAtlas::generate(42, 100_000, &ContentRegistry::default());
        let mut win = ActiveChunkWindow::new(&atlas, QINGHE_ORIGIN_CHUNK);
        assert_eq!(win.chunks.len(), 25);
        assert_eq!(win.active_county_id, QINGHE_COUNTY_ID);
        assert!(!win.update_for_local_pos(&atlas, QINGHE_ORIGIN_CHUNK, 12_000, 8_000));
        // Crossing one 24 m chunk boundary evicts 5 trailing chunks and loads 5 leading chunks.
        assert!(win.update_for_local_pos(&atlas, QINGHE_ORIGIN_CHUNK, CHUNK_SIZE_MM + 500, 0));
        assert_eq!(win.transitions_total, 1);
        assert_eq!(win.chunks_evicted_total, 5);
        assert_eq!(win.chunks_loaded_total, 30);
        // Far crossing enters a distinct Song Dynasty county deterministically.
        assert!(win.update_for_local_pos(
            &atlas,
            QINGHE_ORIGIN_CHUNK,
            CHUNK_SIZE_MM * 4_500,
            -CHUNK_SIZE_MM * 3_200
        ));
        assert_ne!(win.active_county_id, QINGHE_COUNTY_ID);
    }
}
