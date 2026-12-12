# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\realism_frames`)
- **Composite Photorealism Score**: **`85.6 / 100`** (Detail `87.2` | Naturalism `75.8` | Lighting `88.5`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `23.6%` | Mean oversaturated neon pixels `0.13%`
- **Visual + Track Defect Flags**: `5` across `16` keyframes (`0` / `900` total track frames)
- **Annotated QA Contact Sheet**: `realism_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 72.7 | **85.6** | **+12.9** |
| Micro-Texture Detail (Laplacian + Sobel) | 95.0 | **87.2** | **-7.8** |
| Naturalism (Anti-Cartoon) | 21.8 | **75.8** | **+54.0** |
| Photographic Lighting & Range | 91.2 | **88.5** | **-2.8** |
| Flat Cartoon Patch % (lower = better) | 37.0% | **23.6%** | **-13.4%** |
| Oversaturated Neon % (lower = better) | 20.48% | **0.13%** | **-20.35%** |

## 2. Region 8 Geomorphology & Quantitative Ecology Coverage Audit

- **Preserve Area**: `1.64 ha` (`128 m × 128 m` @ `1.0 m` geological grid)
- **Elevation Relief**: `0.0 → 19.98 m` (mean `4.35 m`), mean slope `22.0°`, steep cliff/strata `24.2%`
- **Stream Power Law D8 Hydrology**: max flow accumulation `640` cells
- **Ecological Biomass & Biodiversity**: `102` trees (`62.3/ha`), `156` understory flora (`95.2/ha`), `120` geological boulders
- **Shannon-Wiener Diversity Indices**: Biome $H' = 1.920$ | Forest Species $H' = 1.311$

| GeoBiome | Chinese Name | Coverage % |
|---|---|---:|
| `river_channel` | 沧浪激流河道 | 9.38% |
| `riparian_bank` | 河滩鹅卵石岸 | 6.98% |
| `temperate_broadleaf` | 秦巴阔叶林带 | 18.20% |
| `montane_conifer` | 高山针叶松林 | 8.27% |
| `alpine_scree` | 寒岩砾石碎屑带 | 15.85% |
| `alpine_snow_peak` | 祁连积雪岩峰 | 1.87% |
| `desert_dune` | 鸣沙风蚀沙丘 | 30.60% |
| `sandstone_yardang` | 赤岩雅丹地貌 | 6.36% |
| `desert_oasis` | 瀚海月牙绿洲 | 2.49% |

## 3. Lifetime Track Telemetry Audit (`track_log.jsonl`)

- **Total Recorded Frames**: `900` (Day `1` → `3`)
- **Regions Traversed (3)**: 听风悬城, 清河镇, 祁连大漠
- **Biomes Sampled (10)**: `alpine_scree, alpine_snow_peak, desert_dune, desert_oasis, montane_conifer, riparian_bank, river_channel, sandstone_yardang, settlement, temperate_broadleaf`
- **Elevation Span Traversed**: `0.00 m` → `19.28 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 0.000 m`, Max `|foot_gap| = 3.211 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `geo_00` | 鸣沙风蚀沙丘 | 2.5m | **84.7** | 76 | 80 | 96 | 21.1% | 0.0% | 37–201 | **PASS** |
| `geo_01` | 鸣沙风蚀沙丘 | 8.2m | **81.0** | 74 | 86 | 75 | 16.4% | 0.0% | 95–202 | **PASS** |
| `geo_02` | 瀚海月牙绿洲 | 1.3m | **88.4** | 89 | 84 | 87 | 17.7% | 0.0% | 62–199 | **PASS** |
| `geo_03` | 瀚海月牙绿洲 | 1.3m | **91.9** | 93 | 93 | 84 | 10.8% | 0.0% | 71–199 | **PASS** |
| `geo_04` | 沧浪激流河道 | 0.5m | **72.0** | 66 | 65 | 76 | 32.2% | 0.0% | 65–189 | WARN: FLAT_CARTOON_SURFACE(32% flat tiles) |
| `geo_05` | 沧浪激流河道 | 0.6m | **72.8** | 68 | 63 | 78 | 33.5% | 0.0% | 53–180 | WARN: FLAT_CARTOON_SURFACE(34% flat tiles) |
| `geo_06` | 沧浪激流河道 | 1.0m | **75.5** | 69 | 67 | 83 | 30.3% | 0.0% | 56–189 | WARN: FLAT_CARTOON_SURFACE(30% flat tiles) |
| `geo_07` | 秦巴阔叶林带 | 4.6m | **92.4** | 100 | 76 | 98 | 23.6% | 0.0% | 3–171 | **PASS** |
| `geo_08` | 高山针叶松林 | 7.8m | **94.2** | 100 | 85 | 95 | 17.4% | 0.0% | 3–176 | **PASS** |
| `geo_09` | 祁连积雪岩峰 | 16.3m | **83.6** | 82 | 67 | 99 | 30.7% | 0.0% | 3–210 | WARN: FLAT_CARTOON_SURFACE(31% flat tiles) |
| `geo_10` | 祁连积雪岩峰 | 16.1m | **87.3** | 80 | 83 | 96 | 18.5% | 0.0% | 13–168 | **PASS** |
| `geo_11` | 祁连积雪岩峰 | 16.1m | **86.0** | 100 | 53 | 100 | 39.2% | 0.8% | 25–181 | **PASS** |
| `geo_12` | 祁连积雪岩峰 | 16.1m | **88.2** | 100 | 61 | 100 | 33.7% | 0.7% | 25–179 | **PASS** |
| `geo_13` | 听风 · 西城马道 | 4.6m | **84.4** | 98 | 66 | 81 | 31.1% | 0.0% | 3–150 | WARN: FLAT_CARTOON_SURFACE(31% flat tiles) |
| `geo_14` | 清河虹桥 | 1.6m | **94.6** | 100 | 92 | 88 | 11.6% | 0.3% | 21–168 | **PASS** |
| `geo_15` | 清河虹桥 | 1.1m | **93.0** | 100 | 92 | 80 | 9.7% | 0.3% | 13–139 | **PASS** |
