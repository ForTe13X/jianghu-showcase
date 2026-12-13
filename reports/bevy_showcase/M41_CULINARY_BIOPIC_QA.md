# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m41_frames`)
- **Composite Photorealism Score**: **`86.5 / 100`** (Detail `97.5` | Naturalism `70.0` | Lighting `84.9`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `27.9%` | Mean oversaturated neon pixels `0.17%`
- **Visual + Track Defect Flags**: `10` across `16` keyframes (`0` / `1080` total track frames)
- **Annotated QA Contact Sheet**: `m41_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 87.5 | **86.5** | **-1.0** |
| Micro-Texture Detail (Laplacian + Sobel) | 95.4 | **97.5** | **+2.1** |
| Naturalism (Anti-Cartoon) | 72.2 | **70.0** | **-2.2** |
| Photographic Lighting & Range | 89.1 | **84.9** | **-4.2** |
| Flat Cartoon Patch % (lower = better) | 26.2% | **27.9%** | **+1.8%** |
| Oversaturated Neon % (lower = better) | 0.23% | **0.17%** | **-0.06%** |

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

- **Total Recorded Frames**: `1080` (Day `1` → `6`)
- **Regions Traversed (4)**: 姑苏桃花坞, 汴京御街, 清河镇, 祁连大漠
- **Biomes Sampled (3)**: `desert_dune, sandstone_yardang, settlement`
- **Elevation Span Traversed**: `0.00 m` → `5.50 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 3.471 m`, Max `|foot_gap| = 5.021 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `m41_00` | 清河长街 | 0.0m | **83.6** | 95 | 67 | 79 | 30.1% | 0.0% | 41–155 | WARN: FLAT_CARTOON_SURFACE(30% flat tiles) |
| `m41_01` | 酒楼大堂 | 0.0m | **82.2** | 87 | 73 | 77 | 25.7% | 0.0% | 67–185 | **PASS** |
| `m41_02` | 酒楼大堂 | 0.0m | **82.7** | 100 | 59 | 79 | 35.3% | 0.5% | 9–152 | WARN: FLAT_CARTOON_SURFACE(35% flat tiles) |
| `m41_03` | 酒楼大堂 | 0.0m | **82.4** | 100 | 60 | 77 | 35.1% | 0.5% | 9–149 | WARN: FLAT_CARTOON_SURFACE(35% flat tiles) |
| `m41_04` | 醉仙渡驿 · 石狮广场 | 2.3m | **96.2** | 100 | 92 | 94 | 12.1% | 0.0% | 16–158 | **PASS** |
| `m41_05` | 醉仙渡驿 · 石狮广场 | 2.3m | **94.7** | 100 | 83 | 99 | 17.6% | 0.5% | 18–170 | **PASS** |
| `m41_06` | 醉仙渡驿 · 石狮广场 | 2.3m | **83.4** | 100 | 60 | 80 | 35.0% | 0.3% | 9–158 | WARN: FLAT_CARTOON_SURFACE(35% flat tiles) |
| `m41_07` | 醉仙渡驿 · 石狮广场 | 2.3m | **83.9** | 100 | 61 | 81 | 34.3% | 0.3% | 9–159 | WARN: FLAT_CARTOON_SURFACE(34% flat tiles) |
| `m41_08` | 赤岩雅丹地貌 | 5.3m | **90.5** | 100 | 86 | 78 | 16.3% | 0.0% | 24–147 | **PASS** |
| `m41_09` | 凌空轻功 | 4.7m | **74.6** | 90 | 49 | 73 | 44.0% | 0.0% | 20–129 | WARN: FLAT_CARTOON_SURFACE(44% flat tiles) |
| `m41_10` | 汴京御街 · 樊楼天街 | 0.0m | **80.9** | 93 | 58 | 83 | 37.2% | 0.0% | 20–150 | WARN: FLAT_CARTOON_SURFACE(37% flat tiles) |
| `m41_11` | 清河长街 | 0.0m | **95.9** | 97 | 90 | 99 | 13.2% | 0.0% | 34–193 | **PASS** |
| `m41_12` | 清河虹桥 | 0.7m | **85.2** | 100 | 67 | 80 | 30.3% | 0.3% | 9–161 | WARN: FLAT_CARTOON_SURFACE(30% flat tiles) |
| `m41_13` | 清河虹桥 | 0.7m | **86.3** | 100 | 68 | 83 | 29.4% | 0.3% | 9–165 | WARN: FLAT_CARTOON_SURFACE(29% flat tiles) |
| `m41_14` | 清河长街 | 0.0m | **91.9** | 100 | 74 | 98 | 25.0% | 0.1% | 49–221 | **PASS** |
| `m41_15` | 清河长街 | 0.0m | **90.3** | 98 | 73 | 96 | 26.0% | 0.0% | 36–214 | WARN: FLAT_CARTOON_SURFACE(26% flat tiles) |
