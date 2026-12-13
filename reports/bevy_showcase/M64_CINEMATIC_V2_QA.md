# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m64_frames`)
- **Composite Photorealism Score**: **`89.6 / 100`** (Detail `84.7` | Naturalism `91.4` | Lighting `89.8`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `10.6%` | Mean oversaturated neon pixels `0.03%`
- **Visual + Track Defect Flags**: `0` across `16` keyframes (`0` / `900` total track frames)
- **Annotated QA Contact Sheet**: `m64_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 90.5 | **89.6** | **-0.9** |
| Micro-Texture Detail (Laplacian + Sobel) | 98.5 | **84.7** | **-13.8** |
| Naturalism (Anti-Cartoon) | 78.6 | **91.4** | **+12.8** |
| Photographic Lighting & Range | 89.3 | **89.8** | **+0.5** |
| Flat Cartoon Patch % (lower = better) | 21.4% | **10.6%** | **-10.8%** |
| Oversaturated Neon % (lower = better) | 0.28% | **0.03%** | **-0.26%** |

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

- **Total Recorded Frames**: `900` (Day `1` → `4`)
- **Regions Traversed (8)**: 听风悬城, 姑苏桃花坞, 峨眉金顶, 嵩山少林, 汴京御街, 泉州刺桐港, 清河镇, 西岳华山
- **Biomes Sampled (1)**: `settlement`
- **Elevation Span Traversed**: `0.00 m` → `36.00 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 0.000 m`, Max `|foot_gap| = 3.017 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `m64_00` | 清河虹桥 | 1.6m | **96.0** | 94 | 96 | 100 | 0.0% | 0.0% | 3–3 | **PASS** |
| `m64_01` | 清河长街 | 0.0m | **95.7** | 100 | 94 | 89 | 9.9% | 0.2% | 38–179 | **PASS** |
| `m64_02` | 清河长街 | 0.0m | **98.1** | 100 | 96 | 98 | 9.2% | 0.0% | 28–196 | **PASS** |
| `m64_03` | 汴京御街 · 樊楼天街 | 0.0m | **80.9** | 73 | 85 | 77 | 16.9% | 0.2% | 28–136 | **PASS** |
| `m64_04` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **85.9** | 77 | 90 | 85 | 13.2% | 0.0% | 31–164 | **PASS** |
| `m64_05` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **88.9** | 81 | 92 | 89 | 11.6% | 0.0% | 27–158 | **PASS** |
| `m64_06` | 少林山门 · 千年砖石塔林 | 0.0m | **96.0** | 94 | 96 | 100 | 0.0% | 0.0% | 3–3 | **PASS** |
| `m64_07` | 少林山门 · 千年砖石塔林 | 0.0m | **86.7** | 83 | 94 | 76 | 10.4% | 0.0% | 50–172 | **PASS** |
| `m64_08` | 嵩山少林 · 大雄宝殿演武场 | 26.0m | **88.6** | 79 | 88 | 96 | 14.6% | 0.0% | 30–185 | **PASS** |
| `m64_09` | 华山派 · 朝阳剑阁与思过崖 | 32.0m | **80.3** | 64 | 83 | 91 | 18.8% | 0.0% | 53–200 | **PASS** |
| `m64_10` | 峨眉派 · 金顶华藏寺 | 36.0m | **89.8** | 88 | 80 | 100 | 21.0% | 0.0% | 24–230 | **PASS** |
| `m64_11` | 刺桐港 · 西栈桥货埠 | 0.5m | **79.1** | 64 | 92 | 74 | 11.9% | 0.0% | 52–163 | **PASS** |
| `m64_12` | 刺桐港 · 东栈桥货埠 | 0.5m | **80.6** | 65 | 96 | 74 | 9.3% | 0.0% | 44–156 | **PASS** |
| `m64_13` | 听风关驿 · 城门坪 | 0.0m | **94.1** | 98 | 84 | 97 | 17.7% | 0.0% | 9–163 | **PASS** |
| `m64_14` | 南岸草甸 | 0.0m | **97.7** | 100 | 100 | 91 | 4.4% | 0.0% | 24–171 | **PASS** |
| `m64_15` | 南岸草甸 | 0.0m | **96.0** | 94 | 96 | 100 | 0.0% | 0.0% | 3–3 | **PASS** |
