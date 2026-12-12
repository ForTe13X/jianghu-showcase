# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\ultra_frames`)
- **Composite Photorealism Score**: **`90.6 / 100`** (Detail `95.3` | Naturalism `80.7` | Lighting `91.7`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `20.2%` | Mean oversaturated neon pixels `0.06%`
- **Visual + Track Defect Flags**: `2` across `16` keyframes (`0` / `900` total track frames)
- **Annotated QA Contact Sheet**: `peak_fortress_ultra_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 85.6 | **90.6** | **+5.0** |
| Micro-Texture Detail (Laplacian + Sobel) | 87.2 | **95.3** | **+8.1** |
| Naturalism (Anti-Cartoon) | 75.8 | **80.7** | **+4.9** |
| Photographic Lighting & Range | 88.5 | **91.7** | **+3.2** |
| Flat Cartoon Patch % (lower = better) | 23.6% | **20.2%** | **-3.4%** |
| Oversaturated Neon % (lower = better) | 0.13% | **0.06%** | **-0.07%** |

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

- **Total Recorded Frames**: `900` (Day `1` → `2`)
- **Regions Traversed (3)**: 听风悬城, 清河镇, 祁连大漠
- **Biomes Sampled (3)**: `desert_dune, montane_conifer, settlement`
- **Elevation Span Traversed**: `0.00 m` → `15.70 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 0.000 m`, Max `|foot_gap| = 0.000 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `ultra_00` | 听风关驿 · 城门坪 | 0.0m | **85.6** | 98 | 66 | 85 | 31.2% | 0.0% | 18–161 | WARN: FLAT_CARTOON_SURFACE(31% flat tiles) |
| `ultra_01` | 听风 · 西城马道 | 4.6m | **80.0** | 79 | 65 | 90 | 32.0% | 0.0% | 3–163 | WARN: FLAT_CARTOON_SURFACE(32% flat tiles) |
| `ultra_02` | 一层 · 镇关铁甲厅 | 4.6m | **94.9** | 100 | 90 | 92 | 13.6% | 0.0% | 10–160 | **PASS** |
| `ultra_03` | 二层 · 虎符军机阁 | 8.1m | **92.0** | 98 | 82 | 93 | 19.5% | 0.0% | 5–172 | **PASS** |
| `ultra_04` | 三层 · 摘云观澜顶 | 11.6m | **94.1** | 93 | 88 | 100 | 14.9% | 0.0% | 7–242 | **PASS** |
| `ultra_05` | 听风绝顶 · 啸天校场 | 8.4m | **94.7** | 100 | 88 | 92 | 14.6% | 0.0% | 22–174 | **PASS** |
| `ultra_06` | 听风绝顶 · 啸天校场 | 8.4m | **95.5** | 100 | 89 | 95 | 13.8% | 0.0% | 9–165 | **PASS** |
| `ultra_07` | 凌霄绝顶 · 镇岳天堡台 | 12.2m | **93.5** | 100 | 81 | 97 | 20.0% | 0.0% | 12–169 | **PASS** |
| `ultra_08` | 凌霄王座大殿 | 12.2m | **93.6** | 100 | 88 | 88 | 14.7% | 0.0% | 10–150 | **PASS** |
| `ultra_09` | 西偏 · 镇关秘宝库 | 12.2m | **92.0** | 100 | 85 | 86 | 17.1% | 0.0% | 11–149 | **PASS** |
| `ultra_10` | 二层 · 摘星望岳楼 | 15.7m | **88.3** | 93 | 83 | 82 | 18.4% | 0.0% | 12–141 | **PASS** |
| `ultra_11` | 听风绝顶 · 啸天校场 | 8.4m | **90.8** | 95 | 79 | 95 | 21.6% | 0.0% | 4–158 | **PASS** |
| `ultra_12` | 鸣沙风蚀沙丘 | 3.0m | **88.1** | 76 | 95 | 90 | 9.6% | 0.0% | 22–167 | **PASS** |
| `ultra_13` | 高山针叶松林 | 11.3m | **89.9** | 92 | 78 | 96 | 22.1% | 0.0% | 2–204 | **PASS** |
| `ultra_14` | 高山针叶松林 | 11.3m | **82.9** | 100 | 45 | 98 | 45.7% | 0.6% | 24–172 | **PASS** |
| `ultra_15` | 清河长街 | 0.0m | **94.2** | 100 | 89 | 90 | 14.1% | 0.1% | 17–162 | **PASS** |
