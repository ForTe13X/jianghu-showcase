# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m42_frames`)
- **Composite Photorealism Score**: **`89.7 / 100`** (Detail `97.3` | Naturalism `80.3` | Lighting `85.5`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `20.5%` | Mean oversaturated neon pixels `0.07%`
- **Visual + Track Defect Flags**: `3` across `16` keyframes (`0` / `960` total track frames)
- **Annotated QA Contact Sheet**: `m42_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 86.5 | **89.7** | **+3.2** |
| Micro-Texture Detail (Laplacian + Sobel) | 97.5 | **97.3** | **-0.3** |
| Naturalism (Anti-Cartoon) | 70.0 | **80.3** | **+10.3** |
| Photographic Lighting & Range | 84.9 | **85.5** | **+0.7** |
| Flat Cartoon Patch % (lower = better) | 27.9% | **20.5%** | **-7.5%** |
| Oversaturated Neon % (lower = better) | 0.17% | **0.07%** | **-0.10%** |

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

- **Total Recorded Frames**: `960` (Day `1` → `4`)
- **Regions Traversed (6)**: 听风悬城, 姑苏桃花坞, 武当山, 汴京御街, 清河镇, 祁连大漠
- **Biomes Sampled (5)**: `desert_dune, riparian_bank, river_channel, sandstone_yardang, settlement`
- **Elevation Span Traversed**: `0.00 m` → `7.40 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 0.000 m`, Max `|foot_gap| = 0.000 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `m42_00` | 清河长街 | 0.0m | **87.2** | 96 | 72 | 88 | 26.7% | 0.1% | 38–171 | WARN: FLAT_CARTOON_SURFACE(27% flat tiles) |
| `m42_01` | 清河长街 | 0.0m | **92.7** | 100 | 78 | 97 | 22.4% | 0.0% | 29–192 | **PASS** |
| `m42_02` | 酒楼大堂 | 0.0m | **81.3** | 86 | 73 | 75 | 26.0% | 0.0% | 67–181 | **PASS** |
| `m42_03` | 二楼 · 临江雅阁 | 3.5m | **79.1** | 86 | 74 | 65 | 25.3% | 0.0% | 52–144 | **PASS** |
| `m42_04` | 汴京御街 · 樊楼天街 | 0.0m | **83.8** | 97 | 64 | 82 | 33.0% | 0.0% | 22–149 | WARN: FLAT_CARTOON_SURFACE(33% flat tiles) |
| `m42_05` | 汴京御街 · 樊楼天街 | 0.0m | **91.6** | 100 | 79 | 91 | 21.5% | 0.0% | 23–169 | **PASS** |
| `m42_06` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **92.3** | 100 | 79 | 94 | 21.8% | 0.0% | 26–179 | **PASS** |
| `m42_07` | 醉仙渡驿 · 石狮广场 | 2.3m | **96.2** | 100 | 93 | 93 | 11.1% | 0.0% | 17–157 | **PASS** |
| `m42_08` | 鸣沙风蚀沙丘 | 2.0m | **97.0** | 100 | 95 | 93 | 9.5% | 0.0% | 40–184 | **PASS** |
| `m42_09` | 河滩鹅卵石岸 | 1.6m | **91.7** | 99 | 97 | 71 | 8.5% | 0.0% | 17–122 | **PASS** |
| `m42_10` | 武当 · 紫霄演武台 | 7.4m | **85.8** | 96 | 82 | 69 | 19.4% | 0.0% | 57–162 | **PASS** |
| `m42_11` | 听风关驿 · 城门坪 | 0.0m | **92.5** | 100 | 91 | 80 | 13.0% | 0.0% | 18–143 | **PASS** |
| `m42_12` | 南岸草甸 | 0.0m | **96.1** | 96 | 95 | 96 | 9.9% | 0.0% | 34–188 | **PASS** |
| `m42_13` | 清河长街 | 0.0m | **93.1** | 100 | 77 | 100 | 23.0% | 0.0% | 52–226 | **PASS** |
| `m42_14` | 清河长街 | 0.0m | **81.9** | 100 | 58 | 77 | 36.0% | 0.5% | 9–150 | WARN: FLAT_CARTOON_SURFACE(36% flat tiles) |
| `m42_15` | 清河长街 | 0.0m | **92.8** | 100 | 79 | 96 | 20.3% | 0.5% | 26–170 | **PASS** |
