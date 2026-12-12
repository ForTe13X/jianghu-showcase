# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m36_frames`)
- **Composite Photorealism Score**: **`90.9 / 100`** (Detail `97.8` | Naturalism `83.1` | Lighting `86.5`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `18.5%` | Mean oversaturated neon pixels `0.04%`
- **Visual + Track Defect Flags**: `2` across `16` keyframes (`0` / `1080` total track frames)
- **Annotated QA Contact Sheet**: `m36_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 87.1 | **90.9** | **+3.9** |
| Micro-Texture Detail (Laplacian + Sobel) | 81.7 | **97.8** | **+16.0** |
| Naturalism (Anti-Cartoon) | 91.6 | **83.1** | **-8.5** |
| Photographic Lighting & Range | 82.5 | **86.5** | **+4.0** |
| Flat Cartoon Patch % (lower = better) | 12.1% | **18.5%** | **+6.4%** |
| Oversaturated Neon % (lower = better) | 0.09% | **0.04%** | **-0.04%** |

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
- **Regions Traversed (3)**: 北境关隘, 姑苏桃花坞, 清河镇
- **Biomes Sampled (2)**: `settlement, subterranean_tomb`
- **Elevation Span Traversed**: `-18.00 m` → `1.67 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 0.000 m`, Max `|foot_gap| = 0.000 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `road_00` | 清河虹桥 | 1.6m | **92.1** | 100 | 87 | 84 | 15.9% | 0.0% | 41–178 | **PASS** |
| `road_01` | 青州南驿官道 | 0.0m | **89.0** | 100 | 80 | 80 | 21.1% | 0.0% | 32–154 | **PASS** |
| `road_02` | 杏花桑麻村 | 0.0m | **91.0** | 100 | 83 | 84 | 18.7% | 0.0% | 28–155 | **PASS** |
| `road_03` | 杏花桑麻村 | 0.0m | **92.0** | 100 | 86 | 84 | 16.3% | 0.0% | 28–156 | **PASS** |
| `road_04` | 十里长亭 · 官道茶棚 | 0.0m | **87.3** | 98 | 69 | 87 | 28.7% | 0.0% | 36–170 | WARN: FLAT_CARTOON_SURFACE(29% flat tiles) |
| `road_05` | 十里长亭 · 官道茶棚 | 0.0m | **91.1** | 100 | 79 | 90 | 21.9% | 0.0% | 34–169 | **PASS** |
| `road_06` | 翠溪石桥 · 生态官道 | 0.0m | **96.1** | 100 | 88 | 99 | 14.9% | 0.0% | 35–191 | **PASS** |
| `road_07` | 翠溪石桥 · 生态官道 | 0.0m | **95.3** | 100 | 86 | 98 | 16.2% | 0.0% | 35–194 | **PASS** |
| `road_08` | 翠溪石桥 · 生态官道 | 0.0m | **94.6** | 100 | 95 | 84 | 9.9% | 0.0% | 31–153 | **PASS** |
| `road_09` | 翠溪石桥 · 生态官道 | 0.0m | **95.6** | 100 | 96 | 87 | 9.1% | 0.1% | 29–158 | **PASS** |
| `road_10` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **91.9** | 100 | 93 | 75 | 11.2% | 0.0% | 40–148 | **PASS** |
| `road_11` | 锦绣百货坊 · 市集 | 0.0m | **88.0** | 91 | 85 | 82 | 17.4% | 0.0% | 35–163 | **PASS** |
| `road_12` | 百果桃林 · 丰收果园 | 0.0m | **98.5** | 100 | 95 | 100 | 9.7% | 0.0% | 26–237 | **PASS** |
| `road_13` | 百果桃林 · 丰收果园 | 0.0m | **91.3** | 100 | 76 | 94 | 24.1% | 0.0% | 25–176 | **PASS** |
| `road_14` | 幽冥地宫 | -18.0m | **80.2** | 74 | 96 | 59 | 9.2% | 0.0% | 50–130 | WARN: WASHED_OUT_RANGE(p95-p05=80) |
| `road_15` | 幽冥地宫 | -18.0m | **80.9** | 100 | 38 | 98 | 51.2% | 0.5% | 27–177 | **PASS** |
