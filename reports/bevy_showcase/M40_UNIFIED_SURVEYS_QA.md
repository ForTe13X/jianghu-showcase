# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m40_frames`)
- **Composite Photorealism Score**: **`87.5 / 100`** (Detail `95.4` | Naturalism `72.2` | Lighting `89.1`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `26.2%` | Mean oversaturated neon pixels `0.23%`
- **Visual + Track Defect Flags**: `5` across `16` keyframes (`0` / `1080` total track frames)
- **Annotated QA Contact Sheet**: `m40_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 84.6 | **87.5** | **+2.9** |
| Micro-Texture Detail (Laplacian + Sobel) | 93.6 | **95.4** | **+1.9** |
| Naturalism (Anti-Cartoon) | 66.4 | **72.2** | **+5.9** |
| Photographic Lighting & Range | 86.9 | **89.1** | **+2.2** |
| Flat Cartoon Patch % (lower = better) | 30.6% | **26.2%** | **-4.4%** |
| Oversaturated Neon % (lower = better) | 0.17% | **0.23%** | **+0.05%** |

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

- **Total Recorded Frames**: `1080` (Day `1` → `1`)
- **Regions Traversed (3)**: 姑苏桃花坞, 清河镇, 祁连大漠
- **Biomes Sampled (4)**: `desert_dune, sandstone_yardang, settlement, temperate_broadleaf`
- **Elevation Span Traversed**: `0.00 m` → `5.47 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 0.000 m`, Max `|foot_gap| = 0.000 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `m40_00` | 清河长街 | 0.0m | **91.5** | 100 | 76 | 95 | 22.5% | 0.8% | 26–170 | **PASS** |
| `m40_01` | 清河长街 | 0.0m | **92.2** | 100 | 74 | 100 | 23.9% | 0.7% | 26–200 | **PASS** |
| `m40_02` | 清河长街 | 0.0m | **93.2** | 100 | 77 | 100 | 21.6% | 0.7% | 26–200 | **PASS** |
| `m40_03` | 清河长街 | 0.0m | **83.6** | 100 | 59 | 83 | 35.9% | 0.4% | 7–159 | WARN: FLAT_CARTOON_SURFACE(36% flat tiles) |
| `m40_04` | 清河长街 | 0.0m | **83.7** | 100 | 59 | 84 | 36.0% | 0.4% | 7–159 | WARN: FLAT_CARTOON_SURFACE(36% flat tiles) |
| `m40_05` | 清河长街 | 0.0m | **91.5** | 100 | 77 | 93 | 23.2% | 0.0% | 33–184 | **PASS** |
| `m40_06` | 清河长街 | 0.0m | **91.9** | 100 | 76 | 96 | 23.8% | 0.0% | 33–201 | **PASS** |
| `m40_07` | 醉仙渡驿 · 石狮广场 | 2.3m | **92.7** | 100 | 81 | 93 | 19.7% | 0.0% | 18–163 | **PASS** |
| `m40_08` | 醉仙渡驿 · 石狮广场 | 2.3m | **82.5** | 80 | 67 | 97 | 30.5% | 0.0% | 15–160 | WARN: FLAT_CARTOON_SURFACE(30% flat tiles) |
| `m40_09` | 酒楼大堂 | 0.0m | **77.6** | 78 | 73 | 72 | 26.1% | 0.0% | 63–173 | WARN: FLAT_CARTOON_SURFACE(26% flat tiles) |
| `m40_10` | 酒楼大堂 | 0.0m | **76.9** | 78 | 68 | 74 | 29.4% | 0.0% | 71–183 | WARN: FLAT_CARTOON_SURFACE(29% flat tiles) |
| `m40_11` | 赤岩雅丹地貌 | 4.9m | **88.5** | 95 | 88 | 73 | 14.7% | 0.0% | 23–136 | **PASS** |
| `m40_12` | 鸣沙风蚀沙丘 | 1.2m | **89.6** | 98 | 90 | 72 | 13.4% | 0.0% | 18–126 | **PASS** |
| `m40_13` | 清河长街 | 0.0m | **83.0** | 100 | 44 | 99 | 46.3% | 0.6% | 26–177 | **PASS** |
| `m40_14` | 清河长街 | 0.0m | **91.4** | 100 | 73 | 98 | 25.9% | 0.1% | 45–219 | **PASS** |
| `m40_15` | 清河长街 | 0.0m | **90.0** | 97 | 73 | 96 | 25.9% | 0.0% | 36–214 | **PASS** |
