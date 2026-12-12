# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m39_frames`)
- **Composite Photorealism Score**: **`84.6 / 100`** (Detail `93.6` | Naturalism `66.4` | Lighting `86.9`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `30.6%` | Mean oversaturated neon pixels `0.17%`
- **Visual + Track Defect Flags**: `10` across `16` keyframes (`0` / `1080` total track frames)
- **Annotated QA Contact Sheet**: `m39_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 89.9 | **84.6** | **-5.4** |
| Micro-Texture Detail (Laplacian + Sobel) | 98.2 | **93.6** | **-4.6** |
| Naturalism (Anti-Cartoon) | 76.5 | **66.4** | **-10.2** |
| Photographic Lighting & Range | 90.0 | **86.9** | **-3.2** |
| Flat Cartoon Patch % (lower = better) | 23.3% | **30.6%** | **+7.3%** |
| Oversaturated Neon % (lower = better) | 0.06% | **0.17%** | **+0.12%** |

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
- **Regions Traversed (1)**: 清河镇
- **Biomes Sampled (1)**: `settlement`
- **Elevation Span Traversed**: `0.00 m` → `0.00 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 0.000 m`, Max `|foot_gap| = 0.000 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `m39_00` | 清河长街 | 0.0m | **83.3** | 90 | 57 | 99 | 37.9% | 0.0% | 35–220 | WARN: FLAT_CARTOON_SURFACE(38% flat tiles) |
| `m39_01` | 清河长街 | 0.0m | **82.7** | 83 | 63 | 99 | 33.7% | 0.0% | 25–180 | WARN: FLAT_CARTOON_SURFACE(34% flat tiles) |
| `m39_02` | 酒楼大堂 | 0.0m | **76.4** | 76 | 72 | 70 | 26.4% | 0.0% | 60–167 | WARN: FLAT_CARTOON_SURFACE(26% flat tiles) |
| `m39_03` | 酒楼大堂 | 0.0m | **77.7** | 81 | 69 | 72 | 28.9% | 0.0% | 67–176 | WARN: FLAT_CARTOON_SURFACE(29% flat tiles) |
| `m39_04` | 清河长街 | 0.0m | **81.7** | 100 | 54 | 81 | 39.4% | 0.4% | 6–151 | WARN: FLAT_CARTOON_SURFACE(39% flat tiles) |
| `m39_05` | 清河长街 | 0.0m | **81.6** | 100 | 54 | 81 | 39.4% | 0.4% | 6–151 | WARN: FLAT_CARTOON_SURFACE(39% flat tiles) |
| `m39_06` | 清河长街 | 0.0m | **81.7** | 100 | 54 | 82 | 39.2% | 0.6% | 6–151 | WARN: FLAT_CARTOON_SURFACE(39% flat tiles) |
| `m39_07` | 清河长街 | 0.0m | **82.0** | 100 | 55 | 81 | 38.2% | 0.6% | 6–150 | WARN: FLAT_CARTOON_SURFACE(38% flat tiles) |
| `m39_08` | 清河长街 | 0.0m | **86.0** | 94 | 77 | 79 | 22.7% | 0.0% | 25–145 | **PASS** |
| `m39_09` | 清河长街 | 0.0m | **95.6** | 100 | 92 | 91 | 11.9% | 0.0% | 40–188 | **PASS** |
| `m39_10` | 南岸草甸 | 0.0m | **91.9** | 91 | 87 | 95 | 15.7% | 0.0% | 35–188 | **PASS** |
| `m39_11` | 南岸草甸 | 0.0m | **88.3** | 86 | 77 | 100 | 22.8% | 0.0% | 40–203 | **PASS** |
| `m39_12` | 南岸草甸 | 0.0m | **81.2** | 100 | 52 | 82 | 41.3% | 0.3% | 2–152 | WARN: FLAT_CARTOON_SURFACE(41% flat tiles) |
| `m39_13` | 南岸草甸 | 0.0m | **81.2** | 100 | 51 | 82 | 41.4% | 0.3% | 2–151 | WARN: FLAT_CARTOON_SURFACE(41% flat tiles) |
| `m39_14` | 清河长街 | 0.0m | **91.4** | 100 | 74 | 97 | 25.3% | 0.1% | 48–221 | **PASS** |
| `m39_15` | 清河长街 | 0.0m | **90.5** | 98 | 74 | 96 | 25.5% | 0.0% | 36–214 | **PASS** |
