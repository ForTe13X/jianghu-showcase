# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m38_frames`)
- **Composite Photorealism Score**: **`89.9 / 100`** (Detail `98.2` | Naturalism `76.5` | Lighting `90.0`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `23.3%` | Mean oversaturated neon pixels `0.06%`
- **Visual + Track Defect Flags**: `6` across `16` keyframes (`0` / `1080` total track frames)
- **Annotated QA Contact Sheet**: `m38_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 86.5 | **89.9** | **+3.5** |
| Micro-Texture Detail (Laplacian + Sobel) | 93.1 | **98.2** | **+5.1** |
| Naturalism (Anti-Cartoon) | 77.2 | **76.5** | **-0.7** |
| Photographic Lighting & Range | 81.9 | **90.0** | **+8.1** |
| Flat Cartoon Patch % (lower = better) | 22.8% | **23.3%** | **+0.5%** |
| Oversaturated Neon % (lower = better) | 0.02% | **0.06%** | **+0.04%** |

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
- **Regions Traversed (4)**: 北境关隘, 南岸渔港, 姑苏桃花坞, 清河镇
- **Biomes Sampled (1)**: `settlement`
- **Elevation Span Traversed**: `0.00 m` → `18.57 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 0.000 m`, Max `|foot_gap| = 0.000 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `m38_00` | 清河长街 | 0.0m | **93.3** | 100 | 89 | 86 | 14.1% | 0.0% | 23–153 | **PASS** |
| `m38_01` | 清河长街 | 0.0m | **96.2** | 100 | 89 | 98 | 13.9% | 0.0% | 27–187 | **PASS** |
| `m38_02` | 清河长街 | 0.0m | **81.5** | 100 | 53 | 82 | 40.3% | 0.5% | 6–151 | WARN: FLAT_CARTOON_SURFACE(40% flat tiles) |
| `m38_03` | 清河虹桥 | 0.8m | **93.8** | 100 | 84 | 94 | 17.9% | 0.0% | 36–188 | **PASS** |
| `m38_04` | 清河虹桥 | 0.8m | **92.6** | 100 | 76 | 99 | 23.8% | 0.0% | 33–218 | **PASS** |
| `m38_05` | 醉仙渡驿 · 石狮广场 | 0.0m | **83.5** | 92 | 64 | 87 | 32.6% | 0.0% | 35–172 | WARN: FLAT_CARTOON_SURFACE(33% flat tiles) |
| `m38_06` | 醉仙渡驿 · 石狮广场 | 0.0m | **90.6** | 100 | 69 | 99 | 28.6% | 0.0% | 23–183 | WARN: FLAT_CARTOON_SURFACE(29% flat tiles) |
| `m38_07` | 醉仙渡驿 · 石狮广场 | 2.3m | **94.9** | 100 | 83 | 100 | 18.5% | 0.0% | 23–191 | **PASS** |
| `m38_08` | 醉仙渡驿 · 石狮广场 | 2.3m | **97.7** | 100 | 92 | 100 | 11.6% | 0.0% | 20–184 | **PASS** |
| `m38_09` | 南岸草甸 | 6.8m | **85.5** | 99 | 68 | 81 | 30.0% | 0.0% | 28–151 | WARN: FLAT_CARTOON_SURFACE(30% flat tiles) |
| `m38_10` | 南岸草甸 | 6.8m | **83.8** | 92 | 68 | 83 | 29.4% | 0.0% | 27–154 | WARN: FLAT_CARTOON_SURFACE(29% flat tiles) |
| `m38_11` | 北坊更楼街 | 18.6m | **95.9** | 100 | 91 | 94 | 12.7% | 0.0% | 23–164 | **PASS** |
| `m38_12` | 北坊更楼街 | 18.6m | **95.4** | 99 | 90 | 95 | 13.3% | 0.0% | 25–169 | **PASS** |
| `m38_13` | 北坊更楼街 | 0.0m | **86.6** | 88 | 74 | 94 | 25.4% | 0.0% | 34–181 | **PASS** |
| `m38_14` | 北坊更楼街 | 0.0m | **80.8** | 100 | 52 | 80 | 41.3% | 0.2% | 3–148 | WARN: FLAT_CARTOON_SURFACE(41% flat tiles) |
| `m38_15` | 清河长街 | 0.0m | **86.7** | 100 | 82 | 67 | 19.3% | 0.0% | 27–129 | **PASS** |
