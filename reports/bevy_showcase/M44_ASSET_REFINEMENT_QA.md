# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m44_frames`)
- **Composite Photorealism Score**: **`90.6 / 100`** (Detail `98.6` | Naturalism `82.4` | Lighting `84.7`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `18.9%` | Mean oversaturated neon pixels `0.08%`
- **Visual + Track Defect Flags**: `2` across `16` keyframes (`0` / `960` total track frames)
- **Annotated QA Contact Sheet**: `m44_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 89.7 | **90.6** | **+0.9** |
| Micro-Texture Detail (Laplacian + Sobel) | 97.3 | **98.6** | **+1.4** |
| Naturalism (Anti-Cartoon) | 80.3 | **82.4** | **+2.0** |
| Photographic Lighting & Range | 85.5 | **84.7** | **-0.8** |
| Flat Cartoon Patch % (lower = better) | 20.5% | **18.9%** | **-1.5%** |
| Oversaturated Neon % (lower = better) | 0.07% | **0.08%** | **+0.01%** |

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
| `m44_00` | 清河长街 | 0.0m | **88.4** | 98 | 73 | 88 | 25.7% | 0.1% | 37–171 | **PASS** |
| `m44_01` | 清河长街 | 0.0m | **92.3** | 100 | 89 | 81 | 13.7% | 0.0% | 25–146 | **PASS** |
| `m44_02` | 酒楼大堂 | 0.0m | **84.6** | 92 | 76 | 77 | 23.7% | 0.0% | 58–177 | **PASS** |
| `m44_03` | 二楼 · 临江雅阁 | 3.5m | **81.1** | 90 | 76 | 66 | 23.9% | 0.0% | 51–145 | **PASS** |
| `m44_04` | 汴京御街 · 樊楼天街 | 0.0m | **85.1** | 100 | 64 | 83 | 32.6% | 0.0% | 22–149 | WARN: FLAT_CARTOON_SURFACE(33% flat tiles) |
| `m44_05` | 汴京御街 · 樊楼天街 | 0.0m | **90.7** | 98 | 80 | 90 | 21.1% | 0.0% | 27–170 | **PASS** |
| `m44_06` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **92.4** | 100 | 79 | 94 | 21.2% | 0.0% | 25–179 | **PASS** |
| `m44_07` | 醉仙渡驿 · 石狮广场 | 2.3m | **96.3** | 100 | 93 | 93 | 10.9% | 0.0% | 17–157 | **PASS** |
| `m44_08` | 鸣沙风蚀沙丘 | 2.0m | **97.2** | 100 | 95 | 94 | 9.4% | 0.0% | 40–185 | **PASS** |
| `m44_09` | 河滩鹅卵石岸 | 1.6m | **91.9** | 100 | 97 | 70 | 8.5% | 0.0% | 17–122 | **PASS** |
| `m44_10` | 武当 · 紫霄演武台 | 7.4m | **87.9** | 100 | 84 | 70 | 18.2% | 0.0% | 54–163 | **PASS** |
| `m44_11` | 听风关驿 · 城门坪 | 0.0m | **92.7** | 100 | 91 | 81 | 12.9% | 0.0% | 18–145 | **PASS** |
| `m44_12` | 南岸草甸 | 0.0m | **97.6** | 100 | 95 | 97 | 10.0% | 0.0% | 33–188 | **PASS** |
| `m44_13` | 清河长街 | 0.0m | **94.0** | 100 | 80 | 100 | 20.7% | 0.0% | 51–226 | **PASS** |
| `m44_14` | 清河长街 | 0.0m | **83.2** | 100 | 63 | 76 | 32.4% | 0.5% | 14–151 | WARN: FLAT_CARTOON_SURFACE(32% flat tiles) |
| `m44_15` | 清河长街 | 0.0m | **93.9** | 100 | 83 | 96 | 17.9% | 0.5% | 26–170 | **PASS** |
