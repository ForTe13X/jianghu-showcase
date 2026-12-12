# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`reports\raw\bevy_showcase\living_frames`)
- **Composite Photorealism Score**: **`91.2 / 100`** (Detail `86.4` | Naturalism `90.4` | Lighting `94.4`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `13.0%` | Mean oversaturated neon pixels `0.00%`
- **Visual + Track Defect Flags**: `0` across `16` keyframes (`0` / `1080` total track frames)
- **Annotated QA Contact Sheet**: `suzhou_living_annotated_sheet.jpg`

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
- **Regions Traversed (1)**: 姑苏桃花坞
- **Biomes Sampled (1)**: `settlement`
- **Elevation Span Traversed**: `0.00 m` → `3.51 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 0.000 m`, Max `|foot_gap| = 3.504 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `living_00` | 醉仙渡驿 · 石狮广场 | 0.0m | **95.4** | 100 | 88 | 96 | 15.0% | 0.0% | 9–181 | **PASS** |
| `living_01` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **89.6** | 74 | 99 | 95 | 6.9% | 0.0% | 8–173 | **PASS** |
| `living_02` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **96.1** | 92 | 100 | 95 | 5.5% | 0.0% | 10–179 | **PASS** |
| `living_03` | 百果桃林 · 丰收果园 | 0.0m | **93.5** | 95 | 94 | 88 | 10.4% | 0.0% | 5–145 | **PASS** |
| `living_04` | 醉仙楼 · 一层酒肆大堂 | 0.0m | **83.7** | 68 | 84 | 97 | 17.6% | 0.0% | 5–184 | **PASS** |
| `living_05` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **90.5** | 76 | 98 | 96 | 7.3% | 0.0% | 10–182 | **PASS** |
| `living_06` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **91.2** | 79 | 100 | 94 | 6.3% | 0.0% | 11–178 | **PASS** |
| `living_07` | 雅集戏台 · 临水茶院 | 0.0m | **90.0** | 89 | 82 | 96 | 19.1% | 0.0% | 6–179 | **PASS** |
| `living_08` | 醉仙楼 · 二层赏花雅阁 | 3.5m | **87.0** | 76 | 86 | 98 | 16.7% | 0.0% | 7–182 | **PASS** |
| `living_09` | 醉仙渡驿 · 石狮广场 | 0.0m | **93.1** | 86 | 99 | 93 | 6.9% | 0.0% | 8–160 | **PASS** |
| `living_10` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **82.9** | 80 | 79 | 84 | 21.9% | 0.0% | 4–151 | **PASS** |
| `living_11` | 醉仙渡驿 · 石狮广场 | 0.0m | **92.8** | 89 | 90 | 98 | 13.5% | 0.0% | 10–199 | **PASS** |
| `living_12` | 醉仙渡驿 · 石狮广场 | 0.0m | **87.6** | 81 | 80 | 100 | 20.8% | 0.0% | 14–227 | **PASS** |
| `living_13` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **94.1** | 99 | 92 | 87 | 11.8% | 0.0% | 6–146 | **PASS** |
| `living_14` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **97.5** | 99 | 93 | 99 | 11.1% | 0.0% | 11–189 | **PASS** |
| `living_15` | 醉仙渡驿 · 石狮广场 | 0.0m | **93.8** | 100 | 84 | 94 | 17.8% | 0.0% | 7–165 | **PASS** |
