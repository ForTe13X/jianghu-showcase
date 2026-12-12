# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\dungeon_frames`)
- **Composite Photorealism Score**: **`81.8 / 100`** (Detail `69.9` | Naturalism `96.9` | Lighting `70.5`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `7.7%` | Mean oversaturated neon pixels `0.05%`
- **Visual + Track Defect Flags**: `6` across `16` keyframes (`0` / `1080` total track frames)
- **Annotated QA Contact Sheet**: `dungeon_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 95.1 | **81.8** | **-13.4** |
| Micro-Texture Detail (Laplacian + Sobel) | 94.5 | **69.9** | **-24.6** |
| Naturalism (Anti-Cartoon) | 92.3 | **96.9** | **+4.6** |
| Photographic Lighting & Range | 97.2 | **70.5** | **-26.7** |
| Flat Cartoon Patch % (lower = better) | 11.7% | **7.7%** | **-4.0%** |
| Oversaturated Neon % (lower = better) | 0.01% | **0.05%** | **+0.05%** |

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
- **Regions Traversed (4)**: 北境关隘, 姑苏桃花坞, 清河镇, 西山药谷
- **Biomes Sampled (2)**: `settlement, subterranean_tomb`
- **Elevation Span Traversed**: `-18.00 m` → `0.00 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 0.000 m`, Max `|foot_gap| = 0.000 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `dung_00` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **86.0** | 73 | 100 | 80 | 4.0% | 0.0% | 45–172 | **PASS** |
| `dung_01` | 锦绣百货坊 · 市集 | 0.0m | **92.4** | 94 | 100 | 77 | 3.5% | 0.0% | 39–155 | **PASS** |
| `dung_02` | 幽篁古刹 | 0.0m | **91.4** | 98 | 85 | 86 | 17.0% | 0.0% | 18–151 | **PASS** |
| `dung_03` | 幽篁古刹 | 0.0m | **89.2** | 86 | 94 | 82 | 10.1% | 0.0% | 34–151 | **PASS** |
| `dung_04` | 幽篁古刹 | 0.0m | **93.2** | 93 | 97 | 85 | 8.2% | 0.1% | 31–154 | **PASS** |
| `dung_05` | 幽冥地宫 | -18.0m | **76.4** | 62 | 98 | 58 | 7.7% | 0.0% | 72–148 | WARN: WASHED_OUT_RANGE(p95-p05=76) |
| `dung_06` | 幽冥地宫 | -18.0m | **79.0** | 63 | 94 | 72 | 10.3% | 0.0% | 41–149 | **PASS** |
| `dung_07` | 幽冥地宫 | -18.0m | **76.5** | 61 | 100 | 58 | 5.3% | 0.0% | 77–150 | WARN: WASHED_OUT_RANGE(p95-p05=73) |
| `dung_08` | 幽冥地宫 | -18.0m | **80.1** | 63 | 100 | 70 | 4.4% | 0.0% | 74–173 | **PASS** |
| `dung_09` | 幽冥地宫 | -18.0m | **77.7** | 63 | 100 | 59 | 5.1% | 0.0% | 79–155 | WARN: WASHED_OUT_RANGE(p95-p05=76) |
| `dung_10` | 幽冥地宫 | -18.0m | **77.0** | 62 | 98 | 60 | 6.7% | 0.3% | 63–145 | WARN: WASHED_OUT_RANGE(p95-p05=82) |
| `dung_11` | 幽冥地宫 | -18.0m | **82.0** | 59 | 96 | 88 | 8.6% | 0.3% | 79–214 | **PASS** |
| `dung_12` | 幽冥地宫 | -18.0m | **80.2** | 65 | 95 | 73 | 9.8% | 0.1% | 79–185 | **PASS** |
| `dung_13` | 幽冥地宫 | -18.0m | **76.4** | 54 | 100 | 67 | 5.3% | 0.0% | 80–173 | **PASS** |
| `dung_14` | 幽冥地宫 | -18.0m | **73.1** | 54 | 100 | 53 | 5.5% | 0.0% | 81–146 | WARN: WASHED_OUT_RANGE(p95-p05=65) |
| `dung_15` | 幽冥地宫 | -18.0m | **77.5** | 68 | 93 | 60 | 11.3% | 0.0% | 70–151 | WARN: WASHED_OUT_RANGE(p95-p05=80) |
