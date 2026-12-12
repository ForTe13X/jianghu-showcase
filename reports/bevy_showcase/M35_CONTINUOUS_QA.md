# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m35_frames`)
- **Composite Photorealism Score**: **`87.1 / 100`** (Detail `81.7` | Naturalism `91.6` | Lighting `82.5`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `12.1%` | Mean oversaturated neon pixels `0.09%`
- **Visual + Track Defect Flags**: `2` across `16` keyframes (`0` / `1080` total track frames)
- **Annotated QA Contact Sheet**: `m35_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 81.8 | **87.1** | **+5.3** |
| Micro-Texture Detail (Laplacian + Sobel) | 69.9 | **81.7** | **+11.8** |
| Naturalism (Anti-Cartoon) | 96.9 | **91.6** | **-5.3** |
| Photographic Lighting & Range | 70.5 | **82.5** | **+12.0** |
| Flat Cartoon Patch % (lower = better) | 7.7% | **12.1%** | **+4.4%** |
| Oversaturated Neon % (lower = better) | 0.05% | **0.09%** | **+0.03%** |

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

- **Total Recorded Frames**: `1080` (Day `1` → `2`)
- **Regions Traversed (3)**: 北境关隘, 清河镇, 西山药谷
- **Biomes Sampled (2)**: `settlement, subterranean_tomb`
- **Elevation Span Traversed**: `-18.00 m` → `3.50 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 0.172 m`, Max `|foot_gap| = 0.172 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `m35_00` | 清河长街 | 0.0m | **94.2** | 100 | 90 | 88 | 13.4% | 0.0% | 42–187 | **PASS** |
| `m35_01` | 酒楼大堂 | 0.0m | **94.2** | 100 | 89 | 90 | 14.2% | 0.0% | 41–185 | **PASS** |
| `m35_02` | 二楼 · 临江雅阁 | 3.5m | **93.0** | 100 | 83 | 93 | 18.8% | 0.0% | 32–179 | **PASS** |
| `m35_03` | 清河虹桥 | 1.6m | **92.1** | 100 | 86 | 85 | 16.2% | 0.0% | 39–178 | **PASS** |
| `m35_04` | 南岸草甸 | 0.2m | **91.5** | 100 | 87 | 81 | 15.8% | 0.0% | 34–162 | **PASS** |
| `m35_05` | 幽篁古刹 | 0.0m | **94.2** | 100 | 94 | 84 | 10.5% | 0.1% | 30–154 | **PASS** |
| `m35_06` | 幽篁古刹 | 0.0m | **92.9** | 88 | 99 | 88 | 6.7% | 0.1% | 36–168 | **PASS** |
| `m35_07` | 幽篁古刹 | 0.0m | **92.0** | 92 | 94 | 85 | 10.4% | 0.0% | 34–159 | **PASS** |
| `m35_08` | 幽冥地宫 | -18.0m | **83.1** | 58 | 91 | 100 | 12.4% | 0.0% | 56–234 | **PASS** |
| `m35_09` | 幽冥地宫 | -18.0m | **75.1** | 56 | 99 | 60 | 6.8% | 0.0% | 58–132 | WARN: WASHED_OUT_RANGE(p95-p05=75) |
| `m35_10` | 幽冥地宫 | -18.0m | **79.0** | 59 | 97 | 74 | 7.6% | 0.3% | 58–161 | **PASS** |
| `m35_11` | 幽冥地宫 | -18.0m | **85.7** | 85 | 95 | 68 | 9.4% | 0.3% | 31–132 | **PASS** |
| `m35_12` | 幽冥地宫 | -18.0m | **81.0** | 57 | 86 | 99 | 15.6% | 0.3% | 62–221 | **PASS** |
| `m35_13` | 幽冥地宫 | -18.0m | **91.8** | 91 | 92 | 89 | 11.4% | 0.2% | 38–177 | **PASS** |
| `m35_14` | 幽冥地宫 | -18.0m | **79.2** | 61 | 93 | 77 | 11.0% | 0.0% | 60–173 | **PASS** |
| `m35_15` | 幽冥地宫 | -18.0m | **73.9** | 61 | 90 | 60 | 13.5% | 0.0% | 51–130 | WARN: WASHED_OUT_RANGE(p95-p05=79) |
