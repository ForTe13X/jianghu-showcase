# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m58_frames`)
- **Composite Photorealism Score**: **`89.8 / 100`** (Detail `97.2` | Naturalism `78.1` | Lighting `89.0`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `21.6%` | Mean oversaturated neon pixels `0.29%`
- **Visual + Track Defect Flags**: `4` across `16` keyframes (`0` / `720` total track frames)
- **Annotated QA Contact Sheet**: `m58_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 88.3 | **89.8** | **+1.6** |
| Micro-Texture Detail (Laplacian + Sobel) | 95.2 | **97.2** | **+2.0** |
| Naturalism (Anti-Cartoon) | 76.3 | **78.1** | **+1.8** |
| Photographic Lighting & Range | 87.7 | **89.0** | **+1.4** |
| Flat Cartoon Patch % (lower = better) | 23.5% | **21.6%** | **-1.8%** |
| Oversaturated Neon % (lower = better) | 0.06% | **0.29%** | **+0.23%** |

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
- **Regions Traversed (6)**: 姑苏桃花坞, 峨眉金顶, 汴京御街, 泉州刺桐港, 清河镇, 西岳华山
- **Biomes Sampled (1)**: `settlement`
- **Elevation Span Traversed**: `0.00 m` → `39.02 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 2.235 m`, Max `|foot_gap| = 3.017 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `m58_00` | 泉州刺桐港 · 市舶司海埠 | 0.3m | **93.0** | 100 | 91 | 82 | 12.9% | 0.0% | 35–159 | **PASS** |
| `m58_01` | 刺桐港 · 西栈桥货埠 | 0.5m | **86.5** | 92 | 89 | 70 | 13.8% | 0.3% | 61–167 | **PASS** |
| `m58_02` | 刺桐港 · 东栈桥货埠 | 0.5m | **90.5** | 98 | 92 | 73 | 11.2% | 0.3% | 45–158 | **PASS** |
| `m58_03` | 刺桐港 · 西栈桥货埠 | 0.5m | **89.5** | 93 | 97 | 69 | 7.4% | 0.3% | 41–142 | **PASS** |
| `m58_04` | 姑苏桃花坞 · 醉仙楼坊 | 0.0m | **92.9** | 100 | 84 | 90 | 17.5% | 0.0% | 17–163 | **PASS** |
| `m58_05` | 青石登仙台阶 | 28.2m | **92.2** | 93 | 84 | 97 | 17.8% | 0.0% | 14–160 | **PASS** |
| `m58_06` | 华山派 · 朝阳剑阁与思过崖 | 32.0m | **93.1** | 100 | 77 | 100 | 22.3% | 0.5% | 34–208 | **PASS** |
| `m58_07` | 凌空轻功 | 35.0m | **93.7** | 97 | 82 | 100 | 18.3% | 0.5% | 33–214 | **PASS** |
| `m58_08` | 华山派 · 朝阳剑阁与思过崖 | 32.0m | **94.0** | 95 | 88 | 97 | 14.0% | 0.3% | 27–206 | **PASS** |
| `m58_09` | 峨眉派 · 金顶华藏寺 | 36.0m | **85.9** | 98 | 55 | 100 | 38.8% | 0.5% | 34–232 | WARN: FLAT_CARTOON_SURFACE(39% flat tiles) |
| `m58_10` | 凌空轻功 | 39.0m | **87.4** | 88 | 71 | 100 | 26.4% | 0.5% | 46–235 | WARN: FLAT_CARTOON_SURFACE(26% flat tiles) |
| `m58_11` | 峨眉金顶 · 舍身崖云海观台 | 36.0m | **87.1** | 100 | 57 | 100 | 37.2% | 0.3% | 27–193 | WARN: FLAT_CARTOON_SURFACE(37% flat tiles) |
| `m58_12` | 清河长街 | 0.0m | **95.0** | 100 | 90 | 92 | 11.5% | 0.4% | 40–189 | **PASS** |
| `m58_13` | 汴京御街 · 樊楼天街 | 0.0m | **89.1** | 100 | 83 | 76 | 18.8% | 0.0% | 16–127 | **PASS** |
| `m58_14` | 汴京御街 · 樊楼天街 | 0.0m | **85.7** | 100 | 69 | 80 | 28.8% | 0.3% | 17–161 | WARN: FLAT_CARTOON_SURFACE(29% flat tiles) |
| `m58_15` | 汴京御街 · 樊楼天街 | 0.0m | **82.1** | 100 | 40 | 100 | 49.1% | 0.6% | 22–200 | **PASS** |
