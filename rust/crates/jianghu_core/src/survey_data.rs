//! M40 Unified 6-Pillar Real-World Survey Data Pack (`jianghu_core::survey_data`).
//!
//! Consolidates six offline-verified real-world & historical Northern Song (`1082 CE`) surveys
//! compiled by `tools/survey_ingest/consolidate_real_surveys.py` into a compact, deterministic,
//! zero-network-at-runtime data structure shared across `jianghu_core`, `jianghu_world`,
//! `jianghu_sim`, and `jianghu_client`:
//!
//! 1. **Historical 1080 CE Census, Tax & CHGIS** (*Yuanfeng Jiuyu Zhi* + *Song Huiyao Jigao* 1077 CE).
//! 2. **Real Satellite SRTM/ETOPO DEM & D8 Hydrology** metadata & SHA-256 checksum.
//! 3. **Agro-Climate, WorldClim Seasonality & FAO HWSD Soil Terroir** (+ Song Medieval Warm Period).
//! 4. **Northern Song Demographic, Wage-Price & Coale-Demeny Life-Table Calibration**.
//! 5. **Urban Morphology & Structural Architecture** (*Pingjiang Tu* 1229 CE + *Yingzao Fashi* 8-grade `材分`).
//! 6. **USGS / ECOSTRESS Spectral Reflectance & Flora of China Elevational Vegetation Bands**.

use crate::hash::StateHasher;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::OnceLock;

const EMBEDDED_SURVEY_JSON: &str =
    include_str!("../../../assets/surveys/song_unified_surveys.json");

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProvenanceSource {
    pub pillar: u8,
    pub id: String,
    pub citation: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DemRasterMeta {
    pub binary_path: String,
    pub relief_map_path: String,
    pub sha256: String,
    pub width: u16,
    pub height: u16,
    pub lon_min: f32,
    pub lon_max: f32,
    pub lat_min: f32,
    pub lat_max: f32,
    pub land_cells: u32,
    pub major_river_cells: u32,
    pub alpine_snow_cells: u32,
    pub max_elev_m: i32,
    pub mean_land_elev_m: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EmpireTotals1080 {
    pub circuits: u32,
    pub zhuhu_1080: u64,
    pub kehu_1080: u64,
    pub total_households_1080: u64,
    pub est_population_1080: u64,
    pub shangshui_guan_1077: u64,
    pub yuanfeng_annual_mint_guan: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CircuitSurvey1080 {
    pub id: u8,
    pub name_zh: String,
    pub name_en: String,
    pub capital_zh: String,
    pub lat_deg: f32,
    pub lon_deg: f32,
    pub anchor_km: [i32; 2],
    pub biome_id: u8,
    pub srtm_elev_m: i32,
    pub srtm_slope_deg: u8,
    pub srtm_flow_rank: u8,
    pub zhuhu_1080: u32,
    pub kehu_1080: u32,
    pub total_households_1080: u32,
    pub est_population_1080: u32,
    pub shangshui_guan_1077: u32,
    pub prefectures: u16,
    pub counties: u16,
    pub post_li_from_kaifeng: u16,
    pub mean_temp_c10: i16,
    pub jan_temp_c10: i16,
    pub jul_temp_c10: i16,
    pub annual_precip_mm: u16,
    pub soil_class: String,
    pub monopoly_goods_zh: String,
    pub primary_crops_zh: String,
    pub mwp_yield_bps: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LifeTableBand {
    pub stage: String,
    pub mort_bps: u16,
    pub fertility_bps: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DemographicsEconomySurvey {
    pub household_size_x100: u16,
    pub household_size_band_x100: [u16; 2],
    pub day_labor_wage_wen: [u16; 2],
    pub rice_dou_price_wen: [u16; 2],
    pub rice_dou_normal_wen: u16,
    pub adult_daily_kcal: [u16; 2],
    pub urban_gini_bps: [u16; 2],
    pub annual_clinic_morbidity_bps: u16,
    pub life_table_5band_annual_mort_bps: Vec<LifeTableBand>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PingjiangTuMetrics {
    pub bridges: u16,
    pub wards_fang: u16,
    pub lanes_xiang: u16,
    pub alleys_nong: u16,
    pub water_land_gates: u8,
    pub bridge_spacing_target_m: [u16; 2],
    pub main_street_width_m: [f32; 2],
    pub canal_street_parallel_ratio_bps: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct YingzaoFashiGrade {
    pub grade: u8,
    pub height_cun_x100: u16,
    pub width_cun_x100: u16,
    pub fen_mm_x10: u16,
    pub span_bays: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UrbanArchSurvey {
    pub song_chi_mm: u16,
    pub pingjiang_tu_1229: PingjiangTuMetrics,
    pub yingzao_fashi_8_grades: Vec<YingzaoFashiGrade>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SpectralMaterialSurvey {
    pub id: String,
    pub name_zh: String,
    pub albedo_srgb: [f32; 3],
    pub albedo_luma_band: [f32; 2],
    pub roughness_band: [f32; 2],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BotanicalElevationBand {
    pub band_id: u8,
    pub name_zh: String,
    pub elev_m: [i32; 2],
    pub species_zh: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UnifiedSurveyPack {
    pub schema_version: u32,
    pub epoch_zh: String,
    pub provenance_sources: Vec<ProvenanceSource>,
    pub dem_raster: DemRasterMeta,
    pub empire_totals_1080: EmpireTotals1080,
    pub circuits: Vec<CircuitSurvey1080>,
    pub demographics_and_economy: DemographicsEconomySurvey,
    pub urban_and_architecture: UrbanArchSurvey,
    pub spectral_materials_usgs: Vec<SpectralMaterialSurvey>,
    pub botanical_elevation_bands_foc: Vec<BotanicalElevationBand>,
}

static CANONICAL_PACK: OnceLock<UnifiedSurveyPack> = OnceLock::new();

impl UnifiedSurveyPack {
    /// Returns the zero-I/O compiled-in canonical 6-pillar Northern Song real-world survey pack.
    pub fn canonical() -> &'static Self {
        CANONICAL_PACK.get_or_init(|| {
            serde_json::from_str(EMBEDDED_SURVEY_JSON)
                .expect("embedded song_unified_surveys.json must be valid JSON")
        })
    }

    /// Loads an updated survey pack from `repo_root/rust/assets/surveys/song_unified_surveys.json`
    /// if present, otherwise falls back cleanly to the embedded canonical pack.
    pub fn load_from_repo(repo_root: &Path) -> Self {
        let p = repo_root
            .join("rust")
            .join("assets")
            .join("surveys")
            .join("song_unified_surveys.json");
        if let Ok(text) = std::fs::read_to_string(&p)
            && let Ok(parsed) = serde_json::from_str::<Self>(&text)
        {
            return parsed;
        }
        Self::canonical().clone()
    }

    #[inline]
    pub fn circuit(&self, id: u8) -> Option<&CircuitSurvey1080> {
        self.circuits.get(id as usize).filter(|c| c.id == id)
    }

    /// Returns the deterministic agro-climatic yield multiplier in basis points (`10_000 = 1.00×`)
    /// combining WorldClim precipitation/temperature suitability and the Song Medieval Warm Period.
    pub fn circuit_agro_yield_bps(&self, circuit_id: u8) -> u16 {
        let Some(c) = self.circuit(circuit_id) else {
            return 10_000;
        };
        let rain_bonus: i32 = if c.annual_precip_mm >= 1_000 {
            320
        } else if c.annual_precip_mm >= 600 {
            120
        } else {
            -180
        };
        (i32::from(c.mwp_yield_bps) + rain_bonus).clamp(8_500, 11_500) as u16
    }

    /// Computes relative commercial tax intensity (`[6_000, 15_000]` bps) from *Song Huiyao Jigao* 1077 CE.
    pub fn circuit_commerce_index_bps(&self, circuit_id: u8) -> u16 {
        let Some(c) = self.circuit(circuit_id) else {
            return 10_000;
        };
        let avg_tax = (self.empire_totals_1080.shangshui_guan_1077 / 23).max(1);
        let ratio = (u64::from(c.shangshui_guan_1077) * 10_000) / avg_tax;
        ratio.clamp(6_000, 15_000) as u16
    }

    /// Validates a linear/sRGB surface tint luminance & perceptual roughness against USGS/ECOSTRESS bounds.
    pub fn check_spectral_material(&self, id: &str, srgb: [f32; 3], roughness: f32) -> bool {
        let Some(m) = self.spectral_materials_usgs.iter().find(|s| s.id == id) else {
            return false;
        };
        let luma = 0.2126 * srgb[0] + 0.7152 * srgb[1] + 0.0722 * srgb[2];
        luma >= m.albedo_luma_band[0]
            && luma <= m.albedo_luma_band[1]
            && roughness >= m.roughness_band[0]
            && roughness <= m.roughness_band[1]
    }

    /// Looks up the Flora of China vegetation elevation band for a real-world elevation in meters.
    pub fn botanical_band_for_elev(&self, elev_m: i32) -> Option<&BotanicalElevationBand> {
        self.botanical_elevation_bands_foc
            .iter()
            .find(|b| elev_m >= b.elev_m[0] && elev_m < b.elev_m[1])
            .or_else(|| self.botanical_elevation_bands_foc.last())
    }

    /// Deterministic checksum folding all 6 consolidated pillars into `StateHasher`.
    pub fn write_hash(&self, h: &mut StateHasher) {
        h.u32(self.schema_version);
        h.u64(self.empire_totals_1080.total_households_1080);
        h.u64(self.empire_totals_1080.shangshui_guan_1077);
        h.u32(self.dem_raster.land_cells);
        h.u32(self.dem_raster.major_river_cells);
        h.u32(self.urban_and_architecture.pingjiang_tu_1229.bridges as u32);
        h.u32(self.spectral_materials_usgs.len() as u32);
        for c in &self.circuits {
            h.u32(c.total_households_1080);
            h.u32(c.shangshui_guan_1077);
            h.u32(c.srtm_elev_m as u32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unified_6pillar_survey_pack_is_internally_consistent_and_historically_grounded() {
        let pack = UnifiedSurveyPack::canonical();
        assert_eq!(pack.schema_version, 1);
        assert_eq!(pack.provenance_sources.len(), 6);
        assert_eq!(pack.circuits.len(), 23);

        // Pillar 1: Exact conservation of 1080 CE Yuanfeng Jiuyu Zhi households & 1077 CE Shangshui tax
        let sum_zhuhu: u64 = pack.circuits.iter().map(|c| u64::from(c.zhuhu_1080)).sum();
        let sum_kehu: u64 = pack.circuits.iter().map(|c| u64::from(c.kehu_1080)).sum();
        let sum_tax: u64 = pack
            .circuits
            .iter()
            .map(|c| u64::from(c.shangshui_guan_1077))
            .sum();
        assert_eq!(sum_zhuhu, pack.empire_totals_1080.zhuhu_1080);
        assert_eq!(sum_kehu, pack.empire_totals_1080.kehu_1080);
        assert_eq!(
            sum_zhuhu + sum_kehu,
            pack.empire_totals_1080.total_households_1080
        );
        assert_eq!(sum_tax, pack.empire_totals_1080.shangshui_guan_1077);
        assert!(
            pack.empire_totals_1080.total_households_1080 > 14_000_000,
            "1080 CE Northern Song registered households exceeded 14M"
        );
        // Kaifeng Capital matches 《元丰九域志》 exact record: 主户 183,770 + 客户 51,829 = 235,599
        let kaifeng = pack.circuit(1).expect("Kaifeng circuit 1");
        assert_eq!(kaifeng.zhuhu_1080, 183_770);
        assert_eq!(kaifeng.kehu_1080, 51_829);
        assert!(
            (60..=95).contains(&kaifeng.srtm_elev_m),
            "Kaifeng SRTM elevation must match real Yellow River alluvial plain (~74m), got {}",
            kaifeng.srtm_elev_m
        );
        let chengdu = pack.circuit(18).expect("Chengdu circuit 18");
        assert!(
            (460..=550).contains(&chengdu.srtm_elev_m),
            "Chengdu SRTM elevation must match Sichuan Basin (~500m), got {}",
            chengdu.srtm_elev_m
        );

        // Pillar 5: Yingzao Fashi 8 timber grades must strictly obey the canonical 3:2 cross-section!
        assert_eq!(pack.urban_and_architecture.yingzao_fashi_8_grades.len(), 8);
        for g in &pack.urban_and_architecture.yingzao_fashi_8_grades {
            assert_eq!(
                u32::from(g.height_cun_x100) * 2,
                u32::from(g.width_cun_x100) * 3,
                "Yingzao Fashi grade {} must strictly obey 3:2 timber module",
                g.grade
            );
        }
        assert_eq!(pack.urban_and_architecture.pingjiang_tu_1229.bridges, 359);

        // Pillar 6: Every canonical USGS spectral material sample must self-validate inside its own band
        assert_eq!(pack.spectral_materials_usgs.len(), 12);
        for m in &pack.spectral_materials_usgs {
            let mid_r = (m.roughness_band[0] + m.roughness_band[1]) * 0.5;
            assert!(
                pack.check_spectral_material(&m.id, m.albedo_srgb, mid_r),
                "USGS material {} failed self-validation",
                m.id
            );
        }
        assert!(pack.botanical_band_for_elev(120).is_some());
        assert!(pack.botanical_band_for_elev(3800).is_some());
    }
}
