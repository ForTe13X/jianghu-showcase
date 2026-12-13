# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m49_frames`)
- **Composite Photorealism Score**: **`91.6 / 100`** (Detail `98.8` | Naturalism `83.8` | Lighting `86.8`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `17.9%` | Mean oversaturated neon pixels `0.06%`
- **Visual + Track Defect Flags**: `2` across `16` keyframes (`0` / `720` total track frames)
- **Annotated QA Contact Sheet**: `m49_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 90.6 | **91.6** | **+1.0** |
| Micro-Texture Detail (Laplacian + Sobel) | 98.6 | **98.8** | **+0.1** |
| Naturalism (Anti-Cartoon) | 82.4 | **83.8** | **+1.4** |
| Photographic Lighting & Range | 84.7 | **86.8** | **+2.1** |
| Flat Cartoon Patch % (lower = better) | 18.9% | **17.9%** | **-1.0%** |
| Oversaturated Neon % (lower = better) | 0.08% | **0.06%** | **-0.03%** |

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
- **Regions Traversed (6)**: 听风悬城, 姑苏桃花坞, 武当山, 汴京御街, 清河镇, 祁连大漠
- **Biomes Sampled (4)**: `desert_dune, riparian_bank, sandstone_yardang, settlement`
- **Elevation Span Traversed**: `0.00 m` → `7.40 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 0.000 m`, Max `|foot_gap| = 0.000 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `m49_00` | 清河长街 | 0.0m | **81.6** | 91 | 54 | 93 | 40.2% | 0.0% | 47–204 | WARN: FLAT_CARTOON_SURFACE(40% flat tiles) |
| `m49_01` | 清河长街 | 0.0m | **93.1** | 100 | 90 | 83 | 13.3% | 0.0% | 24–153 | **PASS** |
| `m49_02` | 酒楼大堂 | 0.0m | **85.3** | 94 | 77 | 76 | 23.1% | 0.0% | 58–175 | **PASS** |
| `m49_03` | 清河长街 | 0.0m | **96.4** | 100 | 91 | 96 | 12.8% | 0.0% | 37–193 | **PASS** |
| `m49_04` | 汴京御街 · 樊楼天街 | 0.0m | **93.7** | 100 | 91 | 85 | 12.4% | 0.0% | 20–154 | **PASS** |
| `m49_05` | 汴京御街 · 樊楼天街 | 0.0m | **88.9** | 95 | 78 | 89 | 22.6% | 0.0% | 30–170 | **PASS** |
| `m49_06` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **92.4** | 100 | 87 | 84 | 15.3% | 0.0% | 24–153 | **PASS** |
| `m49_07` | 醉仙渡驿 · 石狮广场 | 2.3m | **95.4** | 100 | 88 | 96 | 14.9% | 0.0% | 15–159 | **PASS** |
| `m49_08` | 鸣沙风蚀沙丘 | 2.0m | **96.6** | 100 | 96 | 91 | 9.0% | 0.0% | 46–185 | **PASS** |
| `m49_09` | 鸣沙风蚀沙丘 | 2.6m | **91.4** | 100 | 94 | 71 | 10.4% | 0.0% | 16–122 | **PASS** |
| `m49_10` | 武当 · 紫霄演武台 | 7.4m | **88.1** | 100 | 83 | 71 | 18.4% | 0.0% | 53–164 | **PASS** |
| `m49_11` | 听风关驿 · 城门坪 | 0.0m | **93.4** | 100 | 92 | 82 | 11.8% | 0.0% | 18–147 | **PASS** |
| `m49_12` | 南岸草甸 | 0.0m | **97.3** | 100 | 96 | 94 | 9.3% | 0.0% | 37–188 | **PASS** |
| `m49_13` | 清河长街 | 0.0m | **92.6** | 100 | 75 | 100 | 24.3% | 0.0% | 47–225 | **PASS** |
| `m49_14` | 清河长街 | 0.0m | **85.0** | 100 | 66 | 80 | 30.6% | 0.3% | 14–161 | WARN: FLAT_CARTOON_SURFACE(31% flat tiles) |
| `m49_15` | 清河长街 | 0.0m | **93.7** | 100 | 82 | 96 | 18.1% | 0.5% | 26–170 | **PASS** |
