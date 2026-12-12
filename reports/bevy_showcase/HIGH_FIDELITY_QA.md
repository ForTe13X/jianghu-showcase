# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\fidelity_frames`)
- **Composite Photorealism Score**: **`95.1 / 100`** (Detail `94.5` | Naturalism `92.3` | Lighting `97.2`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `11.7%` | Mean oversaturated neon pixels `0.01%`
- **Visual + Track Defect Flags**: `0` across `16` keyframes (`0` / `1080` total track frames)
- **Annotated QA Contact Sheet**: `fidelity_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 91.2 | **95.1** | **+4.0** |
| Micro-Texture Detail (Laplacian + Sobel) | 86.4 | **94.5** | **+8.1** |
| Naturalism (Anti-Cartoon) | 90.4 | **92.3** | **+1.8** |
| Photographic Lighting & Range | 94.4 | **97.2** | **+2.7** |
| Flat Cartoon Patch % (lower = better) | 13.0% | **11.7%** | **-1.3%** |
| Oversaturated Neon % (lower = better) | 0.00% | **0.01%** | **+0.00%** |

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
- **Regions Traversed (2)**: 姑苏桃花坞, 清河镇
- **Biomes Sampled (1)**: `settlement`
- **Elevation Span Traversed**: `0.00 m` → `0.00 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 0.000 m`, Max `|foot_gap| = 0.000 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `fid_00` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **88.6** | 74 | 92 | 100 | 11.7% | 0.0% | 7–187 | **PASS** |
| `fid_01` | 醉仙渡驿 · 石狮广场 | 0.0m | **96.4** | 95 | 98 | 94 | 7.1% | 0.0% | 6–158 | **PASS** |
| `fid_02` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **99.1** | 100 | 98 | 98 | 7.4% | 0.0% | 7–180 | **PASS** |
| `fid_03` | 雅集戏台 · 临水茶院 | 0.0m | **94.9** | 98 | 88 | 96 | 14.6% | 0.0% | 6–174 | **PASS** |
| `fid_04` | 锦绣百货坊 · 市集 | 0.0m | **98.7** | 100 | 97 | 98 | 8.0% | 0.0% | 7–178 | **PASS** |
| `fid_05` | 醉仙渡驿 · 石狮广场 | 0.0m | **93.9** | 92 | 88 | 100 | 14.8% | 0.0% | 11–216 | **PASS** |
| `fid_06` | 醉仙渡驿 · 石狮广场 | 0.0m | **93.8** | 91 | 89 | 100 | 13.8% | 0.0% | 13–216 | **PASS** |
| `fid_07` | 醉仙渡驿 · 石狮广场 | 0.0m | **97.1** | 94 | 97 | 100 | 7.9% | 0.0% | 16–215 | **PASS** |
| `fid_08` | 醉仙渡驿 · 石狮广场 | 0.0m | **92.3** | 88 | 88 | 100 | 15.2% | 0.0% | 29–229 | **PASS** |
| `fid_09` | 醉仙渡驿 · 石狮广场 | 0.0m | **98.5** | 97 | 99 | 100 | 6.9% | 0.0% | 16–216 | **PASS** |
| `fid_10` | 锦绣百货坊 · 市集 | 0.0m | **97.9** | 98 | 98 | 97 | 7.7% | 0.0% | 12–187 | **PASS** |
| `fid_11` | 百果桃林 · 丰收果园 | 0.0m | **91.6** | 91 | 86 | 96 | 16.6% | 0.0% | 4–181 | **PASS** |
| `fid_12` | 南岸草甸 | 0.0m | **93.6** | 100 | 90 | 86 | 13.4% | 0.0% | 6–139 | **PASS** |
| `fid_13` | 南岸草甸 | 0.0m | **94.9** | 100 | 89 | 92 | 13.8% | 0.0% | 10–156 | **PASS** |
| `fid_14` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **97.6** | 100 | 92 | 100 | 11.9% | 0.0% | 10–193 | **PASS** |
| `fid_15` | 醉仙渡驿 · 石狮广场 | 0.0m | **93.3** | 95 | 86 | 97 | 16.5% | 0.0% | 9–168 | **PASS** |
