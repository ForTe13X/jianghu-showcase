# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m52_frames`)
- **Composite Photorealism Score**: **`91.6 / 100`** (Detail `99.4` | Naturalism `85.0` | Lighting `84.7`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `17.0%` | Mean oversaturated neon pixels `0.08%`
- **Visual + Track Defect Flags**: `1` across `16` keyframes (`0` / `720` total track frames)
- **Annotated QA Contact Sheet**: `m52_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 91.6 | **91.6** | **+0.1** |
| Micro-Texture Detail (Laplacian + Sobel) | 98.8 | **99.4** | **+0.7** |
| Naturalism (Anti-Cartoon) | 83.8 | **85.0** | **+1.2** |
| Photographic Lighting & Range | 86.8 | **84.7** | **-2.1** |
| Flat Cartoon Patch % (lower = better) | 17.9% | **17.0%** | **-0.9%** |
| Oversaturated Neon % (lower = better) | 0.06% | **0.08%** | **+0.03%** |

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
- **Biomes Sampled (3)**: `desert_dune, sandstone_yardang, settlement`
- **Elevation Span Traversed**: `0.00 m` → `7.40 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 2.797 m`, Max `|foot_gap| = 3.908 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `m52_00` | 凌空轻功 | 0.4m | **95.6** | 100 | 91 | 93 | 12.5% | 0.0% | 42–192 | **PASS** |
| `m52_01` | 凌空轻功 | 1.6m | **95.1** | 100 | 92 | 89 | 11.7% | 0.0% | 24–167 | **PASS** |
| `m52_02` | 酒楼大堂 | 0.0m | **87.9** | 100 | 78 | 78 | 22.4% | 0.0% | 55–175 | **PASS** |
| `m52_03` | 清河长街 | 0.0m | **96.5** | 100 | 91 | 96 | 12.4% | 0.0% | 37–193 | **PASS** |
| `m52_04` | 汴京御街 · 樊楼天街 | 0.0m | **96.8** | 100 | 89 | 100 | 14.0% | 0.0% | 34–227 | **PASS** |
| `m52_05` | 汴京御街 · 樊楼天街 | 0.0m | **88.0** | 97 | 82 | 77 | 19.5% | 0.0% | 35–153 | **PASS** |
| `m52_06` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **92.4** | 100 | 87 | 84 | 15.3% | 0.0% | 24–152 | **PASS** |
| `m52_07` | 凌空轻功 | 4.3m | **90.4** | 99 | 84 | 82 | 18.0% | 0.0% | 42–160 | **PASS** |
| `m52_08` | 鸣沙风蚀沙丘 | 3.6m | **93.1** | 100 | 91 | 83 | 12.6% | 0.0% | 16–137 | **PASS** |
| `m52_09` | 鸣沙风蚀沙丘 | 6.2m | **91.4** | 100 | 94 | 71 | 10.4% | 0.0% | 16–122 | **PASS** |
| `m52_10` | 武当 · 紫霄演武台 | 7.4m | **88.2** | 100 | 84 | 71 | 18.0% | 0.0% | 53–165 | **PASS** |
| `m52_11` | 听风关驿 · 城门坪 | 0.0m | **92.4** | 98 | 92 | 81 | 12.2% | 0.0% | 18–144 | **PASS** |
| `m52_12` | 南岸草甸 | 0.0m | **91.2** | 96 | 75 | 100 | 24.8% | 0.0% | 56–228 | **PASS** |
| `m52_13` | 清河长街 | 0.0m | **87.7** | 100 | 76 | 78 | 23.2% | 0.3% | 20–162 | **PASS** |
| `m52_14` | 清河长街 | 0.0m | **85.6** | 100 | 72 | 75 | 26.5% | 0.3% | 20–154 | WARN: FLAT_CARTOON_SURFACE(27% flat tiles) |
| `m52_15` | 清河长街 | 0.0m | **93.9** | 100 | 83 | 96 | 17.9% | 0.5% | 26–170 | **PASS** |
