//! Deterministic Northern Song Dynasty regional atlas (`1,680 km × 1,680 km = 2,822,400 km²`).

use jianghu_core::{CHUNK_SIZE_M, ChunkCoord, ContentRegistry, UnifiedSurveyPack, rng::mix_u64};
use serde::{Deserialize, Serialize};

/// 70,000 × 70,000 chunks of 24 m = 1,680 km × 1,680 km (~Yuanfeng-era Northern Song territory).
pub const REGION_CHUNKS_PER_AXIS: i32 = 70_000;
pub const REGION_SPAN_KM: u64 = (REGION_CHUNKS_PER_AXIS as u64 * CHUNK_SIZE_M as u64) / 1_000;
pub const REGION_AREA_KM2: u64 = REGION_SPAN_KM * REGION_SPAN_KM; // 2,822,400 km²
pub const REGION_GENERATOR_VERSION: u32 = 1;

/// Playable anchor chunk for Qinghe Town (`清河镇`, `京东东路`).
pub const QINGHE_ORIGIN_CHUNK: ChunkCoord = ChunkCoord {
    x: 47_600,
    z: 25_400,
};
pub const QINGHE_COUNTY_ID: u16 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum BiomeKind {
    AlluvialPlain = 0,
    BambooHighland = 1,
    JiangnanCanal = 2,
    LoessRidge = 3,
    TeaFoothill = 4,
    RiverDelta = 5,
    FrontierSteppe = 6,
    MountainPass = 7,
}

impl BiomeKind {
    pub const fn display_zh(self) -> &'static str {
        match self {
            Self::AlluvialPlain => "中原沃野",
            Self::BambooHighland => "翠竹丘陵",
            Self::JiangnanCanal => "江南水乡",
            Self::LoessRidge => "秦晋黄土",
            Self::TeaFoothill => "茶山溪谷",
            Self::RiverDelta => "江淮泽国",
            Self::FrontierSteppe => "燕赵边原",
            Self::MountainPass => "巴蜀险关",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CircuitInfo {
    pub id: u8,
    pub name_zh: &'static str,
    pub name_en: &'static str,
    /// Anchor position in kilometres `[0, 1680]`.
    pub anchor_km: [i32; 2],
    pub biome: BiomeKind,
    pub weight: u32,
}

/// The 23 historical Yuanfeng-era Northern Song circuits (*Lu* 路).
pub const SONG_CIRCUITS: [CircuitInfo; 23] = [
    CircuitInfo {
        id: 0,
        name_zh: "京东东路",
        name_en: "Jingdong East",
        anchor_km: [1150, 610],
        biome: BiomeKind::AlluvialPlain,
        weight: 62,
    },
    CircuitInfo {
        id: 1,
        name_zh: "开封府界",
        name_en: "Kaifeng Capital",
        anchor_km: [940, 650],
        biome: BiomeKind::AlluvialPlain,
        weight: 95,
    },
    CircuitInfo {
        id: 2,
        name_zh: "京东西路",
        name_en: "Jingdong West",
        anchor_km: [1040, 680],
        biome: BiomeKind::AlluvialPlain,
        weight: 58,
    },
    CircuitInfo {
        id: 3,
        name_zh: "京西北路",
        name_en: "Jingxi North",
        anchor_km: [830, 670],
        biome: BiomeKind::LoessRidge,
        weight: 52,
    },
    CircuitInfo {
        id: 4,
        name_zh: "京西南路",
        name_en: "Jingxi South",
        anchor_km: [810, 820],
        biome: BiomeKind::BambooHighland,
        weight: 46,
    },
    CircuitInfo {
        id: 5,
        name_zh: "河北东路",
        name_en: "Hebei East",
        anchor_km: [1060, 420],
        biome: BiomeKind::FrontierSteppe,
        weight: 54,
    },
    CircuitInfo {
        id: 6,
        name_zh: "河北西路",
        name_en: "Hebei West",
        anchor_km: [910, 390],
        biome: BiomeKind::FrontierSteppe,
        weight: 50,
    },
    CircuitInfo {
        id: 7,
        name_zh: "河东路",
        name_en: "Hedong",
        anchor_km: [760, 430],
        biome: BiomeKind::LoessRidge,
        weight: 48,
    },
    CircuitInfo {
        id: 8,
        name_zh: "永兴军路",
        name_en: "Yongxingjun",
        anchor_km: [600, 620],
        biome: BiomeKind::LoessRidge,
        weight: 55,
    },
    CircuitInfo {
        id: 9,
        name_zh: "秦凤路",
        name_en: "Qinfeng",
        anchor_km: [390, 640],
        biome: BiomeKind::MountainPass,
        weight: 42,
    },
    CircuitInfo {
        id: 10,
        name_zh: "淮南东路",
        name_en: "Huainan East",
        anchor_km: [1190, 830],
        biome: BiomeKind::RiverDelta,
        weight: 64,
    },
    CircuitInfo {
        id: 11,
        name_zh: "淮南西路",
        name_en: "Huainan West",
        anchor_km: [1020, 860],
        biome: BiomeKind::RiverDelta,
        weight: 54,
    },
    CircuitInfo {
        id: 12,
        name_zh: "两浙路",
        name_en: "Liangzhe",
        anchor_km: [1290, 1020],
        biome: BiomeKind::JiangnanCanal,
        weight: 88,
    },
    CircuitInfo {
        id: 13,
        name_zh: "江南东路",
        name_en: "Jiangnan East",
        anchor_km: [1150, 1040],
        biome: BiomeKind::JiangnanCanal,
        weight: 70,
    },
    CircuitInfo {
        id: 14,
        name_zh: "江南西路",
        name_en: "Jiangnan West",
        anchor_km: [990, 1140],
        biome: BiomeKind::TeaFoothill,
        weight: 66,
    },
    CircuitInfo {
        id: 15,
        name_zh: "荆湖北路",
        name_en: "Jinghu North",
        anchor_km: [840, 990],
        biome: BiomeKind::RiverDelta,
        weight: 52,
    },
    CircuitInfo {
        id: 16,
        name_zh: "荆湖南路",
        name_en: "Jinghu South",
        anchor_km: [810, 1210],
        biome: BiomeKind::BambooHighland,
        weight: 50,
    },
    CircuitInfo {
        id: 17,
        name_zh: "福建路",
        name_en: "Fujian",
        anchor_km: [1210, 1270],
        biome: BiomeKind::TeaFoothill,
        weight: 60,
    },
    CircuitInfo {
        id: 18,
        name_zh: "成都府路",
        name_en: "Chengdu",
        anchor_km: [360, 980],
        biome: BiomeKind::BambooHighland,
        weight: 74,
    },
    CircuitInfo {
        id: 19,
        name_zh: "梓州路",
        name_en: "Zizhou",
        anchor_km: [490, 990],
        biome: BiomeKind::TeaFoothill,
        weight: 48,
    },
    CircuitInfo {
        id: 20,
        name_zh: "利州路",
        name_en: "Lizhou",
        anchor_km: [450, 830],
        biome: BiomeKind::MountainPass,
        weight: 38,
    },
    CircuitInfo {
        id: 21,
        name_zh: "夔州路",
        name_en: "Kuizhou",
        anchor_km: [620, 1040],
        biome: BiomeKind::MountainPass,
        weight: 36,
    },
    CircuitInfo {
        id: 22,
        name_zh: "广南东路",
        name_en: "Guangnan East",
        anchor_km: [980, 1460],
        biome: BiomeKind::TeaFoothill,
        weight: 58,
    },
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CountyInfo {
    pub id: u16,
    pub circuit_id: u8,
    pub name_zh: String,
    pub center_chunk: ChunkCoord,
    pub biome: BiomeKind,
    pub law_heat_bps: i32,
    pub market_access_bps: i32,
    pub bandit_activity_bps: i32,
    pub target_population: u32,
}

#[derive(Clone, Debug)]
pub struct SongRegionAtlas {
    pub seed: u64,
    pub version: u32,
    pub counties: Vec<CountyInfo>,
}

const PREFIX_CHARS: &[&str] = &[
    "清", "云", "临", "安", "长", "青", "白", "江", "洛", "平", "东", "南", "凤", "龙", "玉", "松",
    "竹", "溪", "泉", "鹤", "枫", "柳", "沧", "明", "德", "宣", "永", "定", "靖", "兴",
];
const SUFFIX_CHARS: &[&str] = &[
    "河", "阳", "州", "阴", "水", "山", "城", "陵", "津", "浦", "宁", "化", "康", "昌", "丰", "原",
    "川", "关", "渡", "亭", "丘", "潭", "源", "乡",
];

impl SongRegionAtlas {
    pub const COUNTY_COUNT: usize = 320;

    pub fn generate(seed: u64, total_population: u32, content: &ContentRegistry) -> Self {
        let mut counties = Vec::with_capacity(Self::COUNTY_COUNT);
        let qinghe_tile = content.tiles.get("tile.qinghe.town");

        counties.push(CountyInfo {
            id: QINGHE_COUNTY_ID,
            circuit_id: 0,
            name_zh: qinghe_tile
                .map(|t| t.display_name.clone())
                .unwrap_or_else(|| "清河镇".to_owned()),
            center_chunk: QINGHE_ORIGIN_CHUNK,
            biome: BiomeKind::AlluvialPlain,
            law_heat_bps: qinghe_tile.map_or(4_000, |t| t.law_heat),
            market_access_bps: qinghe_tile.map_or(9_000, |t| t.market_access),
            bandit_activity_bps: qinghe_tile.map_or(200, |t| t.bandit_activity),
            target_population: 0,
        });

        let mut weights = Vec::with_capacity(Self::COUNTY_COUNT);
        // Reserve stronger share (~2.6%) for Qinghe anchor county so Tier 0 + Tier 1 feel alive.
        weights.push(900u64);

        let survey_pack = UnifiedSurveyPack::canonical();
        for i in 1..Self::COUNTY_COUNT {
            let h = mix_u64(seed ^ (i as u64).wrapping_mul(0x517c_c1b7_2722_0a95));
            let circuit = &SONG_CIRCUITS[i % SONG_CIRCUITS.len()];
            let survey_c = survey_pack.circuit(circuit.id);
            let jitter_x_km = ((h & 0xFF) as i32) - 128;
            let jitter_z_km = (((h >> 8) & 0xFF) as i32) - 128;
            let base_anchor = survey_c.map_or(circuit.anchor_km, |sc| sc.anchor_km);
            let km_x = (base_anchor[0] + jitter_x_km).clamp(24, REGION_SPAN_KM as i32 - 24);
            let km_z = (base_anchor[1] + jitter_z_km).clamp(24, REGION_SPAN_KM as i32 - 24);
            let chunk = ChunkCoord {
                x: (km_x * 1_000) / CHUNK_SIZE_M,
                z: (km_z * 1_000) / CHUNK_SIZE_M,
            };
            let p = PREFIX_CHARS[((h >> 16) as usize) % PREFIX_CHARS.len()];
            let s = SUFFIX_CHARS[((h >> 24) as usize) % SUFFIX_CHARS.len()];
            let kind_suffix = if i < 64 { "府" } else { "县" };
            // M40: Ground county market access & population weight in 1077 CE Shangshui tax &
            // 1080 CE Yuanfeng Jiuyu Zhi household census rather than pure synthetic hashes!
            let commerce_idx = i32::from(survey_pack.circuit_commerce_index_bps(circuit.id));
            let prosperity =
                ((commerce_idx * 55) / 100 + (((h >> 32) % 3_200) as i32)).clamp(2_200, 9_600);
            let law = (1_500 + (prosperity * 3) / 4).min(9_500);
            let bandit = (6_000 - law / 2).clamp(150, 5_500);
            counties.push(CountyInfo {
                id: i as u16,
                circuit_id: circuit.id,
                name_zh: format!("{p}{s}{kind_suffix}"),
                center_chunk: chunk,
                biome: circuit.biome,
                law_heat_bps: law,
                market_access_bps: prosperity,
                bandit_activity_bps: bandit,
                target_population: 0,
            });
            let hh_weight = survey_c.map_or(u64::from(circuit.weight), |sc| {
                (u64::from(sc.total_households_1080) / 10_000).max(20)
            });
            weights.push(hh_weight + ((h >> 40) % 28));
        }

        // Exact largest-remainder apportionment so sum(target_population) == total_population.
        let total_weight: u64 = weights.iter().sum();
        let mut assigned = 0u32;
        for (county, &w) in counties.iter_mut().zip(weights.iter()) {
            let share = ((u64::from(total_population) * w) / total_weight) as u32;
            county.target_population = share;
            assigned += share;
        }
        let mut rem = total_population.saturating_sub(assigned);
        let mut cursor = 0usize;
        let n_counties = counties.len();
        while rem > 0 {
            counties[cursor % n_counties].target_population += 1;
            rem -= 1;
            cursor += 1;
        }

        Self {
            seed,
            version: REGION_GENERATOR_VERSION,
            counties,
        }
    }

    pub fn circuit_at_chunk(&self, chunk: ChunkCoord) -> &'static CircuitInfo {
        let km_x = (i64::from(chunk.x) * i64::from(CHUNK_SIZE_M)) / 1_000;
        let km_z = (i64::from(chunk.z) * i64::from(CHUNK_SIZE_M)) / 1_000;
        let mut best = &SONG_CIRCUITS[0];
        let mut best_d2 = i64::MAX;
        for c in &SONG_CIRCUITS {
            let dx = km_x - i64::from(c.anchor_km[0]);
            let dz = km_z - i64::from(c.anchor_km[1]);
            let d2 = dx * dx + dz * dz;
            if d2 < best_d2 {
                best_d2 = d2;
                best = c;
            }
        }
        best
    }

    /// Deterministic world-scale terrain elevation in millimetres (flattened smoothly inside Qinghe anchor).
    pub fn terrain_height_mm(&self, chunk: ChunkCoord, local_x_mm: i32, local_z_mm: i32) -> i32 {
        let dx_q = (chunk.x - QINGHE_ORIGIN_CHUNK.x).abs();
        let dz_q = (chunk.z - QINGHE_ORIGIN_CHUNK.z).abs();
        if dx_q <= 4 && dz_q <= 4 {
            return 0;
        }
        let gx = i64::from(chunk.x) * i64::from(CHUNK_SIZE_M) + i64::from(local_x_mm / 1_000);
        let gz = i64::from(chunk.z) * i64::from(CHUNK_SIZE_M) + i64::from(local_z_mm / 1_000);
        let cell_x = gx.div_euclid(512);
        let cell_z = gz.div_euclid(512);
        let h = mix_u64(
            self.seed
                ^ (cell_x as u64).wrapping_mul(0x9e37_79b9)
                ^ (cell_z as u64).wrapping_mul(0x85eb_ca6b),
        );
        let circuit = self.circuit_at_chunk(chunk);
        let amp_mm: i64 = match circuit.biome {
            BiomeKind::MountainPass => 42_000,
            BiomeKind::BambooHighland | BiomeKind::TeaFoothill => 18_000,
            BiomeKind::LoessRidge => 22_000,
            BiomeKind::JiangnanCanal | BiomeKind::RiverDelta => 2_500,
            _ => 6_500,
        };
        let raw = (h % (amp_mm as u64 + 1)) as i64;
        raw as i32
    }

    pub fn chunk_to_km(chunk: ChunkCoord) -> (f64, f64) {
        let scale = f64::from(CHUNK_SIZE_M) / 1_000.0;
        (f64::from(chunk.x) * scale, f64::from(chunk.z) * scale)
    }

    pub fn total_population(&self) -> u64 {
        self.counties
            .iter()
            .map(|c| u64::from(c.target_population))
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn song_atlas_covers_2_8m_km2_and_conserves_100k_census() {
        assert_eq!(REGION_AREA_KM2, 2_822_400);
        assert_eq!(SONG_CIRCUITS.len(), 23);
        let atlas = SongRegionAtlas::generate(42, 100_000, &ContentRegistry::default());
        assert_eq!(atlas.counties.len(), SongRegionAtlas::COUNTY_COUNT);
        assert_eq!(atlas.total_population(), 100_000);
        assert_eq!(atlas.counties[0].name_zh, "清河镇");
        assert_eq!(
            atlas.circuit_at_chunk(QINGHE_ORIGIN_CHUNK).name_zh,
            "京东东路"
        );
    }
}
