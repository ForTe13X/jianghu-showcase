# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m55_frames`)
- **Composite Photorealism Score**: **`88.3 / 100`** (Detail `95.2` | Naturalism `76.3` | Lighting `87.7`)
- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `23.5%` | Mean oversaturated neon pixels `0.06%`
- **Visual + Track Defect Flags**: `5` across `16` keyframes (`0` / `720` total track frames)
- **Annotated QA Contact Sheet**: `m55_annotated_sheet.jpg`

## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)

| Metric | M23 Baseline | M24–M26 Realism | Delta |
|---|---:|---:|---:|
| Composite Photorealism Score | 91.6 | **88.3** | **-3.4** |
| Micro-Texture Detail (Laplacian + Sobel) | 99.4 | **95.2** | **-4.3** |
| Naturalism (Anti-Cartoon) | 85.0 | **76.3** | **-8.7** |
| Photographic Lighting & Range | 84.7 | **87.7** | **+2.9** |
| Flat Cartoon Patch % (lower = better) | 17.0% | **23.5%** | **+6.5%** |
| Oversaturated Neon % (lower = better) | 0.08% | **0.06%** | **-0.02%** |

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

- **Total Recorded Frames**: `720` (Day `1` → `3`)
- **Regions Traversed (4)**: 听风悬城, 峨眉金顶, 武当山, 西岳华山
- **Biomes Sampled (1)**: `settlement`
- **Elevation Span Traversed**: `0.00 m` → `36.00 m`
- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = 0.000 m`, Max `|foot_gap| = 0.000 m`
- **Runtime Anomalies**: `0` frames flagged

## 4. Per-Keyframe Photorealism & Defect Scorecard

| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `m55_00` | 华山玉泉山门 · 青柯古道 | 0.0m | **97.9** | 100 | 98 | 94 | 7.6% | 0.0% | 20–168 | **PASS** |
| `m55_01` | 华山 · 回心石亭坪 | 9.0m | **83.2** | 79 | 83 | 81 | 18.5% | 0.0% | 18–133 | **PASS** |
| `m55_02` | 青石登仙台阶 | 18.9m | **80.1** | 84 | 62 | 87 | 33.8% | 0.0% | 15–146 | WARN: FLAT_CARTOON_SURFACE(34% flat tiles) |
| `m55_03` | 青石登仙台阶 | 28.1m | **94.7** | 94 | 90 | 99 | 13.2% | 0.0% | 18–169 | **PASS** |
| `m55_04` | 华山派 · 朝阳剑阁与思过崖 | 32.0m | **90.3** | 97 | 86 | 81 | 16.5% | 0.0% | 27–153 | **PASS** |
| `m55_05` | 华山派 · 朝阳剑阁与思过崖 | 32.0m | **89.8** | 100 | 90 | 70 | 13.4% | 0.0% | 24–126 | **PASS** |
| `m55_06` | 峨眉清音山门 · 九十九道拐 | 0.0m | **95.3** | 100 | 84 | 100 | 17.6% | 0.0% | 17–206 | **PASS** |
| `m55_07` | 青石登仙台阶 | 8.1m | **96.8** | 100 | 89 | 100 | 13.8% | 0.0% | 16–175 | **PASS** |
| `m55_08` | 峨眉 · 洗象池翠泉坪 | 12.0m | **89.8** | 91 | 83 | 92 | 18.4% | 0.0% | 17–146 | **PASS** |
| `m55_09` | 青石登仙台阶 | 30.2m | **89.4** | 100 | 80 | 81 | 20.7% | 0.0% | 21–137 | **PASS** |
| `m55_10` | 峨眉派 · 金顶华藏寺 | 36.0m | **77.2** | 81 | 46 | 100 | 46.0% | 0.0% | 28–232 | WARN: FLAT_CARTOON_SURFACE(46% flat tiles) |
| `m55_11` | 峨眉金顶 · 舍身崖云海观台 | 36.0m | **87.3** | 97 | 61 | 100 | 34.7% | 0.0% | 27–188 | WARN: FLAT_CARTOON_SURFACE(35% flat tiles) |
| `m55_12` | 青石登仙台阶 | 7.6m | **80.3** | 100 | 61 | 67 | 34.8% | 0.0% | 44–144 | WARN: FLAT_CARTOON_SURFACE(35% flat tiles) |
| `m55_13` | 听风关驿 · 城门坪 | 0.0m | **90.8** | 100 | 90 | 74 | 13.1% | 0.0% | 10–121 | **PASS** |
| `m55_14` | 听风关驿 · 城门坪 | 0.0m | **85.4** | 100 | 69 | 78 | 28.6% | 0.3% | 17–160 | WARN: FLAT_CARTOON_SURFACE(29% flat tiles) |
| `m55_15` | 听风关驿 · 城门坪 | 0.0m | **84.0** | 100 | 47 | 100 | 44.5% | 0.5% | 25–200 | **PASS** |
