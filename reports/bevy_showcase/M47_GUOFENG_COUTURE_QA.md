# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m47_frames`)
- **Composite Photorealism Score**: **`91.7 / 100`** (Detail `99.3` | Naturalism `83.8` | Lighting `86.6`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `17.9%` | Mean oversaturated neon pixels `0.07%`
- **Visual + Track Defect Flags**: `2` across `16` keyframes (`0` / `720` total track frames)
- **Annotated QA Contact Sheet**: `m47_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 90.1 | **91.7** | **+1.5** |
| Micro-Texture Detail (Laplacian + Sobel) | 98.2 | **99.3** | **+1.0** |
| Naturalism (Anti-Cartoon) | 81.1 | **83.8** | **+2.6** |
| Photographic Lighting & Range | 84.9 | **86.6** | **+1.7** |
| Flat Cartoon Patch % (lower = better) | 19.8% | **17.9%** | **-1.9%** |
| Oversaturated Neon % (lower = better) | 0.08% | **0.07%** | **-0.01%** |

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
| `m47_00` | 清河长街 | 0.0m | **96.5** | 100 | 92 | 96 | 12.0% | 0.0% | 47–210 | **PASS** |
| `m47_01` | 清河长街 | 0.0m | **89.5** | 100 | 79 | 82 | 21.3% | 0.0% | 26–149 | **PASS** |
| `m47_02` | 酒楼大堂 | 0.0m | **85.3** | 94 | 77 | 76 | 23.2% | 0.0% | 58–175 | **PASS** |
| `m47_03` | 清河长街 | 0.0m | **96.4** | 100 | 90 | 97 | 13.2% | 0.0% | 37–193 | **PASS** |
| `m47_04` | 汴京御街 · 樊楼天街 | 0.0m | **86.1** | 100 | 66 | 84 | 30.9% | 0.0% | 22–152 | WARN: FLAT_CARTOON_SURFACE(31% flat tiles) |
| `m47_05` | 汴京御街 · 樊楼天街 | 0.0m | **88.7** | 94 | 77 | 89 | 22.7% | 0.0% | 30–170 | **PASS** |
| `m47_06` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **92.4** | 100 | 89 | 83 | 14.5% | 0.0% | 22–148 | **PASS** |
| `m47_07` | 醉仙渡驿 · 石狮广场 | 2.3m | **95.4** | 100 | 88 | 96 | 14.9% | 0.0% | 15–159 | **PASS** |
| `m47_08` | 鸣沙风蚀沙丘 | 2.0m | **96.6** | 100 | 96 | 91 | 9.1% | 0.0% | 46–185 | **PASS** |
| `m47_09` | 鸣沙风蚀沙丘 | 2.6m | **91.4** | 100 | 94 | 71 | 10.4% | 0.0% | 16–122 | **PASS** |
| `m47_10` | 武当 · 紫霄演武台 | 7.4m | **88.0** | 100 | 83 | 71 | 18.5% | 0.0% | 53–164 | **PASS** |
| `m47_11` | 听风关驿 · 城门坪 | 0.0m | **93.4** | 100 | 92 | 82 | 11.8% | 0.0% | 18–147 | **PASS** |
| `m47_12` | 南岸草甸 | 0.0m | **97.2** | 100 | 96 | 94 | 9.3% | 0.0% | 37–187 | **PASS** |
| `m47_13` | 清河长街 | 0.0m | **92.6** | 100 | 75 | 100 | 24.3% | 0.0% | 51–225 | **PASS** |
| `m47_14` | 清河长街 | 0.0m | **83.2** | 100 | 63 | 76 | 32.5% | 0.5% | 14–151 | WARN: FLAT_CARTOON_SURFACE(32% flat tiles) |
| `m47_15` | 清河长街 | 0.0m | **93.7** | 100 | 82 | 96 | 18.1% | 0.5% | 26–170 | **PASS** |
