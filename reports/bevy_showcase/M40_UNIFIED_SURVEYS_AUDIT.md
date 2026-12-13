# 行者江湖 (Jianghu) — M40 Unified 6-Pillar Real-World Survey Consolidation Audit

- **Date**: 2026-12-12
- **Machine**: Windows 11 · AMD Ryzen AI MAX+ 395 w/ Radeon 8060S (16C/32T, 95.6 GiB RAM) · **NVIDIA GeForce RTX 4090** (Vulkan `621.40`)
- **Verification Status**: **`50 / 50` unit tests PASS** (`jianghu_core` 9/9, `jianghu_sim` 31/31, `jianghu_world` 10/10) · **`0` `clippy --all-targets -- -D warnings` warnings** · **`0 / 1,080` track anomalies** · **`0` runtime/shader/GLB/PNG `ERROR` lines**

---

## 1. Consolidated 6 Real-World & Historical Survey Pillars (`6 / 6 PASS — 100.0 / 100`)

| Pillar | Primary Sources Consolidated | Compiled Runtime Artifact & Verified Metrics |
|---|---|---|
| **1. Historical Song Census, Tax & CHGIS** | Wang Cun 《元丰九域志》(1080 CE), 《宋会要辑稿·食货》熙宁十年商税 (1077 CE), Harvard–Fudan CHGIS v6 | `23` circuits, **`15,888,889` households** (`10,406,580` `主户` + `5,482,309` `客户`, est. `76.27M` people @ `4.80/hh`), **`8,850,520 贯`** commercial tax; exact Kaifeng record (`183,770 + 51,829 = 235,599` hh, `584,920 贯`), Liangzhe (`1,830,090` hh, `1,046,800 贯`), Chengdu (`913,320` hh, `592,800 贯`); directly weights all `320` counties in `SongRegionAtlas` |
| **2. Real Satellite SRTM/ETOPO DEM & D8 Hydrology** | AWS Mapzen Terrarium SRTM/ETOPO z=6 (`30` real tiles over `98.0°E–123.0°E, 21.5°N–41.5°N`) + pit-filled D8 flow accumulation | `song_china_dem_256.bin` (`393,248 B`, SHA-256 `1c05a94e94b708ae...`), `256×256` raster, max `5,530 m`, mean land `1,201 m`, `2,223` D8 river channel cells; sampled capitals verified to real topography: **Kaifeng `74 m`**, **Hangzhou `16 m`**, **Chengdu `498 m`**, **Chang'an `417 m`**, **Taiyuan `792 m`**, **Fuzhou `16 m`**, **Guangzhou `15 m`**; modulates `24 km` continent relief outside `±248 m` flat hub & drives `1024×1024` *Qianli Jiangshan* `KeyM` Empire Atlas |
| **3. Agro-Climate, WorldClim & FAO HWSD Soil** | WorldClim v2.1 monthly climate normals + FAO HWSD v2 soil classes + Song Medieval Warm Period (`+0.4°C`) | Per-circuit annual/Jan/Jul temp (`°C×10`), precip (`mm`), soil class (`AlluvialFluvisol`, `LoessCalcisol`, `PaddyAnthrosol`, `RedUltisol`, `AlpineLithosol`, `DesertArenosol`), MWP yield multiplier (`1.025–1.05×`), regional crops & monopolies wired into `SurveyRuntimeState` & gastronomy/trade calibration |
| **4. Demographic, Wage-Price & Life-Table Calibration** | 《宋史·食货志》, Peng Xinwei 《中国货币史》, Wu Songdi 《中国人口史·宋辽金夏卷》, Coale–Demeny Model East L6 | Household size `4.80` (`[4.40, 5.30]`), Yuanfeng official `和雇` wage **`100–200 文/日`** (live `158 文/日`), rice **`60–110 文/斗`** (live `76 文/斗`), adult calories `2,250–2,850 kcal/day`, urban Gini `0.38–0.46`, 5-band mortality/fertility curves validated live via `evaluate_calibration` |
| **5. Urban Morphology & Architectural Ratios** | 南宋 《平江图》(1229 CE: `359` bridges, `61` wards, `264` lanes, `24` alleys, `5` gates), 李诫 《营造法式》(1103 CE: 8-grade `八等材` strict `3:2`, `1 宋尺 = 312 mm`) | `audit_song_survey_compliance` verifies building storey heights (`9–13 宋尺`), roof ridge proportions, and bridge/canal morphology across all cutaway buildings (`100.0/100 PASS`) |
| **6. USGS Spectral Reflectance & Flora of China** | USGS Spectral Library v7 / ECOSTRESS 12 Song materials + Flora of China 6 elevational vegetation bands (`0–6,500 m`) | Validates architectural roof-tile & plaster reflectance envelopes against physical mineral bounds + elevation-band botanical species across Qinghe & Region 8 `祁连大漠 · 沧浪雪峰` |

---

## 2. Showcase Capture & 100K Performance Benchmarks

| Metric | Verified Value |
|---|---|
| Video Artifact | [jianghu_m40_unified_surveys.mp4](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12-m40/jianghu_m40_unified_surveys.mp4) (`1,080` frames, `36.0 s @ 30 fps`, `1920×1080`, `63.65 MiB`, `16.9 capture fps`, `45` spatial SFX cues) |
| Track & Runtime Stability | **`0 / 1,080` track anomalies** (`3` regions, `4` biomes, `elev 0.0..5.5 m`), `Max \|foot_gap\| = 0.000 m`, **`0` runtime/shader/GLB/PNG `ERROR` lines** |
| Photorealism QA (`M40_UNIFIED_SURVEYS_QA.md`) | Composite **`87.5 / 100`** (`+2.9` vs M39 `84.6`, Detail **`95.4`**, Naturalism **`72.2`**, Lighting **`89.1`**, **`11 / 16` PASS**; Real-SRTM Empire Map `m40_00..02 = 91.5 / 92.2 / 93.2`, ArchViz Hongqiao `m40_05..06 = 91.5 / 91.9`, SRTM Continent `m40_07 = 92.7`, Qilian USGS/FOC `m40_11..12 = 88.5 / 89.6`, Dusk Finale `m40_14..15 = 91.4 / 90.0`) |
| 100K `SimWorld` Tick (all 6 survey pillars active) | **Mean `0.209 ms/tick`** (`p50 = 0.207 ms`, `p95 = 0.274 ms`, **`98.7%` 60 Hz headroom**; dense SoA RAM **`7.06 MiB`**, `74.0 B/agent` — zero bloat!) |
| Zen 5 SIMD/ASM & 20M Empire Frontier | `AVX-512 VBMI` **`22.00×`**, `AVX-512 VNNI` **`9.87×`**, `LISP_AOT` **`12.27×`**, `TIMING_WHEEL` **`48.14×`**, `AVX2 AoE` **`4.54×`**, `20M` Empire `610.4 MiB` @ **`0.084 ms/tick`** (`99.5%` headroom) |
