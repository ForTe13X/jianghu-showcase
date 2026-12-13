# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m61_frames`)
- **Composite Photorealism Score**: **`90.5 / 100`** (Detail `98.5` | Naturalism `78.6` | Lighting `89.3`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `21.4%` | Mean oversaturated neon pixels `0.28%`
- **Visual + Track Defect Flags**: `4` across `16` keyframes (`0` / `720` total track frames)
- **Annotated QA Contact Sheet**: `m61_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 89.8 | **90.5** | **+0.7** |
| Micro-Texture Detail (Laplacian + Sobel) | 97.2 | **98.5** | **+1.3** |
| Naturalism (Anti-Cartoon) | 78.1 | **78.6** | **+0.5** |
| Photographic Lighting & Range | 89.0 | **89.3** | **+0.3** |
| Flat Cartoon Patch % (lower = better) | 21.6% | **21.4%** | **-0.3%** |
| Oversaturated Neon % (lower = better) | 0.29% | **0.28%** | **-0.01%** |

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

- **Total Recorded Frames**: `720` (Day `1` → `4`)
- **Regions Traversed (7)**: 姑苏桃花坞, 峨眉金顶, 嵩山少林, 汴京御街, 泉州刺桐港, 清河镇, 西岳华山
- **Biomes Sampled (1)**: `settlement`
- **Elevation Span Traversed**: `0.00 m` → `36.00 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 0.000 m`, Max `|foot_gap| = 3.017 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `m61_00` | 少林山门 · 千年砖石塔林 | 0.0m | **93.1** | 100 | 89 | 86 | 14.5% | 0.0% | 31–167 | **PASS** |
| `m61_01` | 少林禅武坪 · 梅花桩阵 | 14.0m | **95.0** | 100 | 95 | 86 | 10.0% | 0.0% | 19–153 | **PASS** |
| `m61_02` | 嵩山少林 · 大雄宝殿演武场 | 26.0m | **94.7** | 100 | 82 | 100 | 18.4% | 0.5% | 31–206 | **PASS** |
| `m61_03` | 凌空轻功 | 29.0m | **87.5** | 98 | 61 | 100 | 34.3% | 0.5% | 27–215 | WARN: FLAT_CARTOON_SURFACE(34% flat tiles) |
| `m61_04` | 五乳峰 · 达摩面壁石窟 | 34.0m | **86.2** | 86 | 91 | 74 | 12.5% | 0.0% | 44–159 | **PASS** |
| `m61_05` | 刺桐港 · 西栈桥货埠 | 0.5m | **90.5** | 93 | 94 | 78 | 10.2% | 0.3% | 50–170 | **PASS** |
| `m61_06` | 刺桐港 · 东栈桥货埠 | 0.5m | **93.1** | 100 | 98 | 74 | 7.1% | 0.3% | 26–141 | **PASS** |
| `m61_07` | 清河长街 | 0.0m | **94.4** | 100 | 87 | 94 | 15.3% | 0.4% | 34–190 | **PASS** |
| `m61_08` | 汴京御街 · 樊楼天街 | 0.0m | **88.4** | 100 | 80 | 76 | 20.6% | 0.0% | 16–127 | **PASS** |
| `m61_09` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **92.3** | 100 | 77 | 96 | 22.8% | 0.0% | 22–180 | **PASS** |
| `m61_10` | 漕运码头 | 0.0m | **93.3** | 100 | 90 | 85 | 12.8% | 0.3% | 32–169 | **PASS** |
| `m61_11` | 华山派 · 朝阳剑阁与思过崖 | 32.0m | **97.1** | 100 | 90 | 100 | 12.5% | 0.4% | 53–227 | **PASS** |
| `m61_12` | 峨眉派 · 金顶华藏寺 | 36.0m | **84.9** | 100 | 50 | 100 | 42.2% | 0.5% | 36–232 | WARN: FLAT_CARTOON_SURFACE(42% flat tiles) |
| `m61_13` | 峨眉金顶 · 舍身崖云海观台 | 36.0m | **87.4** | 100 | 58 | 100 | 36.2% | 0.5% | 28–195 | WARN: FLAT_CARTOON_SURFACE(36% flat tiles) |
| `m61_14` | 峨眉金顶 · 舍身崖云海观台 | 36.0m | **85.9** | 100 | 68 | 81 | 29.0% | 0.3% | 18–165 | WARN: FLAT_CARTOON_SURFACE(29% flat tiles) |
| `m61_15` | 峨眉金顶 · 舍身崖云海观台 | 36.0m | **84.5** | 100 | 48 | 100 | 43.2% | 0.5% | 24–180 | **PASS** |
