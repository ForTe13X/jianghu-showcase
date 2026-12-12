# 行者江湖 (Jianghu) — M40 Unified 6-Pillar Real-World Survey Consolidation Study

- **Target Epoch**: 北宋神宗元丰五年 (`1082 CE`)
- **Consolidation Pipeline**: [tools/survey_ingest/consolidate_real_surveys.py](../../tools/survey_ingest/consolidate_real_surveys.py)
- **Compiled Runtime Artifacts**:
  - [rust/assets/surveys/song_china_dem_256.bin](../../rust/assets/surveys/song_china_dem_256.bin) (`393,248 B`, SHA-256 `1c05a94e94b708ae...`, deterministic fixed-point binary `256×256` real satellite SRTM elevation + slope + D8 hydrology + biome + land/water flags)
  - [rust/assets/surveys/song_unified_surveys.json](../../rust/assets/surveys/song_unified_surveys.json) (`30.0 KB`, complete 6-pillar canonical survey database with scholarly citations)
  - [rust/assets/textures/m40_surveys/song_real_dem_relief.png](../../rust/assets/textures/m40_surveys/song_real_dem_relief.png) (`1024×1024` *Qianli Jiangshan* mineral-pigment relief map derived directly from 30 stitched real SRTM/ETOPO z=6 satellite tiles)

---

## 1. Consolidated 6 Survey Pillars & Primary Citations

| Pillar | Real-World / Historical Survey Sources | Consolidated Metrics & Runtime Consumers |
|---|---|---|
| **1. Historical Song Census, Tax & CHGIS** | Wang Cun 《元丰九域志》(1080 CE), 《宋会要辑稿·食货》熙宁十年商税 (1077 CE), Harvard–Fudan CHGIS v6 | **23 Circuits**: `15,888,889` households (`10,406,580` `主户` + `5,482,309` `客户`, `~76.27M` people @ `4.80/hh`), `8,850,520 贯` commercial tax, WGS-84 coordinates & courier *li* distances (`jianghu_core::survey_data`, `jianghu_world::atlas`, `jianghu_sim::trade_supply`) |
| **2. Real Satellite SRTM/ETOPO DEM & D8 Hydrology** | AWS Mapzen Terrarium SRTM/ETOPO z=6 (`30` tiles over `98.0°E–123.0°E, 21.5°N–41.5°N`) + pit-filled D8 flow accumulation | `256×256` binary raster (`6 B/cell`), max elevation `5,530 m`, mean land `1,201 m`, `2,223` D8 river channel cells; sampled capitals verified to real topography: Kaifeng `74 m`, Hangzhou `16 m`, Chengdu `498 m`, Chang'an `417 m`, Taiyuan `792 m`, Fuzhou `16 m`, Guangzhou `15 m` (`jianghu_world::survey_dem`, `geology.rs`, `world_map.rs`) |
| **3. Agro-Climate, WorldClim & FAO HWSD Soil** | WorldClim v2.1 monthly climate normals, FAO HWSD v2 soil taxonomy, Song Medieval Warm Period (`+0.4°C`) | Per-circuit mean/Jan/Jul temps (`°C×10`), annual precip (`mm`), soil class (`AlluvialFluvisol`, `LoessCalcisol`, `PaddyAnthrosol`, `RedUltisol`, `AlpineLithosol`, `DesertArenosol`), MWP yield boost (`1.025–1.04×`), primary Song crops & monopolies (`gastronomy.rs`, `trade_supply.rs`) |
| **4. Demographic, Wage-Price & Life-Table Calibration** | 《宋史·食货志》, Peng Xinwei 《中国货币史》, Wu Songdi 《中国人口史·宋辽金夏卷》, Coale–Demeny Model East L6 | Household size `4.80` (`[4.40, 5.30]`), Yuanfeng official `和雇` wage `100–200 文/日`, rice `60–110 文/斗` (normal `80 文/斗`), adult energy `2,250–2,850 kcal/day`, urban Gini `0.38–0.46`, 5-band mortality/fertility curves (`society.rs`, `life_sim.rs`, `SurveyCalibrationReport`) |
| **5. Urban Morphology & Structural Architecture** | 南宋 《平江图》(1229 CE: `359` bridges, `61` wards, `264` lanes, `24` alleys, `5` dual water-land gates), 李诫 《营造法式》(1103 CE: 8-grade `八等材` `3:2` module, `1 宋尺 = 312 mm`) | Automated `audit_song_survey_compliance` validator checking building storey heights, roof proportions, street carriageways, and bridge/canal morphology against real measured tolerances (`jianghu_world::audit`) |
| **6. USGS Spectral Reflectance & Flora of China** | USGS Spectral Library v7 / ECOSTRESS visible albedo & roughness bounds (12 Song materials), Flora of China 6 elevational forest bands (`0–6,500 m`) | Validates architectural/geological PBR material albedos & roughness (`青瓦`, `黄土夯墙`, `白灰粉墙`, `太湖石`, `朱漆`, `汝窑天青`, `建盏黑釉`, `宋锦`) and elevational tree biome zonation (`audit.rs`, `textures.rs`) |

---

## 2. Deterministic Integration Contract

1. **Zero Network Dependency at Runtime**: `tools/survey_ingest/consolidate_real_surveys.py` runs strictly offline at asset-authoring time (caching raw tiles in `E:\tmp\jianghu\srtm_terrarium_z6`), emitting versioned repo artifacts under `rust/assets/surveys/` and `rust/assets/textures/m40_surveys/`.
2. **Bit-Exact Determinism & Zero SoA Bloat**:
   - `jianghu_core::survey_data::UnifiedSurveyPack` loads `song_unified_surveys.json` (with compiled-in canonical defaults if running an isolated unit test without `--repo-root`) and hashes its survey checksum into `SimWorld::state_hash()`.
   - `jianghu_world::survey_dem::SongChinaDem` loads `song_china_dem_256.bin` (`393 KB`, verifying magic `JHDEM40\0` and byte length), providing O(1) fixed-point elevation, slope, D8 river rank, and biome lookup anywhere in `98°E–123°E, 21.5°N–41.5°N` while keeping `AgentStore` at `74.0 B/agent` (`7.06 MiB` for 100K) and the handcrafted `±248 m` Qinghe Hero Hub strictly flat (`0.0 m`).
3. **Closed-Loop Validation**: Both `jianghu_world` (`audit_song_survey_compliance`) and `jianghu_sim` (`evaluate_survey_calibration`) run automated assertion suites verifying zero out-of-distribution drift against all 6 survey pillars.
