# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m37_frames`)
- **Composite Photorealism Score**: **`86.5 / 100`** (Detail `93.1` | Naturalism `77.2` | Lighting `81.9`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `22.8%` | Mean oversaturated neon pixels `0.02%`
- **Visual + Track Defect Flags**: `4` across `16` keyframes (`0` / `1080` total track frames)
- **Annotated QA Contact Sheet**: `m37_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 90.9 | **86.5** | **-4.5** |
| Micro-Texture Detail (Laplacian + Sobel) | 97.8 | **93.1** | **-4.7** |
| Naturalism (Anti-Cartoon) | 83.1 | **77.2** | **-5.9** |
| Photographic Lighting & Range | 86.5 | **81.9** | **-4.6** |
| Flat Cartoon Patch % (lower = better) | 18.5% | **22.8%** | **+4.3%** |
| Oversaturated Neon % (lower = better) | 0.04% | **0.02%** | **-0.02%** |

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
- **Regions Traversed (4)**: 听风悬城, 姑苏桃花坞, 清河镇, 祁连大漠
- **Biomes Sampled (3)**: `desert_dune, riparian_bank, settlement`
- **Elevation Span Traversed**: `0.00 m` → `8.40 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 0.000 m`, Max `|foot_gap| = 0.000 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `eng_00` | 清河长街 | 0.0m | **92.6** | 100 | 89 | 83 | 14.4% | 0.0% | 41–175 | **PASS** |
| `eng_01` | 清河长街 | 0.0m | **90.5** | 100 | 68 | 100 | 29.5% | 0.0% | 27–202 | WARN: FLAT_CARTOON_SURFACE(29% flat tiles) |
| `eng_02` | 酒楼大堂 | 0.0m | **64.4** | 68 | 43 | 67 | 47.9% | 0.1% | 48–147 | WARN: FLAT_CARTOON_SURFACE(48% flat tiles) |
| `eng_03` | 酒楼大堂 | 0.0m | **57.6** | 61 | 28 | 69 | 59.3% | 0.1% | 42–138 | WARN: FLAT_CARTOON_SURFACE(59% flat tiles) |
| `eng_04` | 酒楼大堂 | 0.0m | **93.9** | 100 | 100 | 75 | 4.0% | 0.1% | 65–191 | **PASS** |
| `eng_05` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **91.8** | 100 | 74 | 98 | 25.2% | 0.0% | 30–189 | **PASS** |
| `eng_06` | 醉仙楼 · 一层酒肆大堂 | 0.0m | **76.8** | 86 | 66 | 65 | 30.9% | 0.0% | 38–134 | WARN: FLAT_CARTOON_SURFACE(31% flat tiles) |
| `eng_07` | 河滩鹅卵石岸 | 0.8m | **90.6** | 95 | 78 | 95 | 22.5% | 0.0% | 18–190 | **PASS** |
| `eng_08` | 河滩鹅卵石岸 | 0.8m | **87.5** | 89 | 93 | 72 | 11.2% | 0.0% | 18–127 | **PASS** |
| `eng_09` | 听风 · 中堡内台 | 4.6m | **86.3** | 92 | 84 | 74 | 17.6% | 0.0% | 17–125 | **PASS** |
| `eng_10` | 听风绝顶 · 啸天校场 | 8.4m | **88.7** | 100 | 87 | 69 | 15.3% | 0.1% | 52–153 | **PASS** |
| `eng_11` | 南岸草甸 | 0.0m | **90.4** | 100 | 91 | 71 | 12.4% | 0.0% | 32–130 | **PASS** |
| `eng_12` | 南岸草甸 | 0.0m | **92.5** | 100 | 75 | 100 | 24.6% | 0.0% | 8–184 | **PASS** |
| `eng_13` | 清河长街 | 0.0m | **96.3** | 100 | 90 | 97 | 13.2% | 0.0% | 30–185 | **PASS** |
| `eng_14` | 清河长街 | 0.0m | **93.0** | 100 | 89 | 84 | 14.0% | 0.0% | 29–160 | **PASS** |
| `eng_15` | 清河长街 | 0.0m | **90.3** | 96 | 78 | 92 | 22.1% | 0.0% | 35–181 | **PASS** |
