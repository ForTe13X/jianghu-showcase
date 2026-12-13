# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m43_frames`)
- **Composite Photorealism Score**: **`89.8 / 100`** (Detail `97.7` | Naturalism `78.2` | Lighting `88.1`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `21.9%` | Mean oversaturated neon pixels `0.16%`
- **Visual + Track Defect Flags**: `5` across `16` keyframes (`0` / `720` total track frames)
- **Annotated QA Contact Sheet**: `m43_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 89.7 | **89.8** | **+0.1** |
| Micro-Texture Detail (Laplacian + Sobel) | 97.3 | **97.7** | **+0.4** |
| Naturalism (Anti-Cartoon) | 80.3 | **78.2** | **-2.1** |
| Photographic Lighting & Range | 85.5 | **88.1** | **+2.6** |
| Flat Cartoon Patch % (lower = better) | 20.5% | **21.9%** | **+1.4%** |
| Oversaturated Neon % (lower = better) | 0.07% | **0.16%** | **+0.09%** |

## 2. Region 8 Geomorphology & Quantitative Ecology Coverage Audit

- **Preserve Area**: `1.64 ha` (`128 m × 128 m` @ `1.0 m` geological grid)
- **Elevation Relief**: `0.0 → 19.98 m` (mean `4.29 m`), mean slope `21.8°`, steep cliff/strata `24.2%`
- **Stream Power Law D8 Hydrology**: max flow accumulation `640` cells
- **Ecological Biomass & Biodiversity**: `101` trees (`61.6/ha`), `149` understory flora (`90.9/ha`), `118` geological boulders
- **Shannon-Wiener Diversity Indices**: Biome $H' = 1.916$ | Forest Species $H' = 1.830$

| GeoBiome | Chinese Name | Coverage % |
|---|---|---:|
| `river_channel` | 沧浪激流河道 | 9.38% |
| `riparian_bank` | 河滩鹅卵石岸 | 6.98% |
| `temperate_broadleaf` | 秦巴阔叶林带 | 18.20% |
| `montane_conifer` | 高山针叶松林 | 8.27% |
| `alpine_scree` | 寒岩砾石碎屑带 | 15.85% |
| `alpine_snow_peak` | 祁连积雪岩峰 | 1.87% |
| `desert_dune` | 鸣沙风蚀沙丘 | 30.89% |
| `sandstone_yardang` | 赤岩雅丹地貌 | 6.05% |
| `desert_oasis` | 瀚海月牙绿洲 | 2.51% |

## 3. Lifetime Track Telemetry Audit (`track_log.jsonl`)

- **Total Recorded Frames**: `720` (Day `1` → `4`)
- **Regions Traversed (5)**: 北境关隘, 姑苏桃花坞, 武当山, 汴京御街, 清河镇
- **Biomes Sampled (1)**: `settlement`
- **Elevation Span Traversed**: `0.00 m` → `7.40 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 0.000 m`, Max `|foot_gap| = 0.000 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `m43_00` | 清河长街 | 0.0m | **90.6** | 100 | 81 | 85 | 20.3% | 0.0% | 32–165 | **PASS** |
| `m43_01` | 清河虹桥 | 1.3m | **97.0** | 100 | 100 | 88 | 6.0% | 0.0% | 39–176 | **PASS** |
| `m43_02` | 酒楼大堂 | 0.0m | **83.2** | 91 | 75 | 75 | 24.8% | 0.0% | 66–181 | **PASS** |
| `m43_03` | 北坊更楼街 | 0.0m | **94.6** | 100 | 88 | 92 | 14.2% | 0.2% | 28–176 | **PASS** |
| `m43_04` | 北坊更楼街 | 0.0m | **89.0** | 97 | 81 | 82 | 19.8% | 0.0% | 53–179 | **PASS** |
| `m43_05` | 北坊更楼街 | 0.0m | **89.3** | 94 | 71 | 100 | 27.3% | 0.1% | 34–200 | WARN: FLAT_CARTOON_SURFACE(27% flat tiles) |
| `m43_06` | 北坊更楼街 | 0.0m | **84.6** | 82 | 70 | 100 | 28.5% | 0.0% | 62–227 | WARN: FLAT_CARTOON_SURFACE(28% flat tiles) |
| `m43_07` | 汴京御街 · 樊楼天街 | 0.0m | **85.0** | 100 | 64 | 82 | 32.4% | 0.0% | 21–149 | WARN: FLAT_CARTOON_SURFACE(32% flat tiles) |
| `m43_08` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **92.1** | 100 | 79 | 93 | 21.3% | 0.0% | 25–176 | **PASS** |
| `m43_09` | 武当 · 紫霄演武台 | 7.4m | **87.4** | 100 | 83 | 68 | 18.3% | 0.0% | 31–129 | **PASS** |
| `m43_10` | 南岸草甸 | 0.0m | **97.1** | 100 | 92 | 98 | 12.0% | 0.0% | 32–197 | **PASS** |
| `m43_11` | 清河长街 | 0.0m | **94.5** | 100 | 82 | 100 | 19.6% | 0.0% | 56–228 | **PASS** |
| `m43_12` | 清河长街 | 0.0m | **83.9** | 100 | 64 | 78 | 32.0% | 0.5% | 14–158 | WARN: FLAT_CARTOON_SURFACE(32% flat tiles) |
| `m43_13` | 清河长街 | 0.0m | **83.2** | 100 | 62 | 78 | 33.3% | 0.5% | 14–156 | WARN: FLAT_CARTOON_SURFACE(33% flat tiles) |
| `m43_14` | 清河长街 | 0.0m | **93.1** | 100 | 80 | 96 | 19.7% | 0.5% | 26–170 | **PASS** |
| `m43_15` | 清河长街 | 0.0m | **92.9** | 100 | 80 | 96 | 20.1% | 0.5% | 26–170 | **PASS** |
