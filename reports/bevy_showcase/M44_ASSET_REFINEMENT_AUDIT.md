# M44 Continuous High-Fidelity Blender 5.3 Asset Refinement Pipeline & Final 16-Cohort QA Audit

- **Date**: 2026-12-13
- **Scope**: Stride 3 of the M42–M44 autonomous `/goal` campaign — establish a continuous headless **Blender `5.3.0`** beveled PBR hero GLB refinement pipeline (`tools/bake_m44_assets_blender.py` → `rust/assets/models/m44_refinement/`), integrate 6 newly sculpted Northern Song hero assets across Qinghe, Zhouqiao, Bianjing, Suzhou, Wudang, and Windcliff, run a final apples-to-apples **16-Cohort Multi-Cohort Visual QA** (`ShowcaseM44`), and verify 100K/20M performance (`BenchM38`) & storage hygiene (`DiskAudit`).
- **Verification**:
  - `.\tools\bevy_dev.ps1 -Action Format` + `Verify`: **`53 / 53` tests PASS**, `0` clippy warnings (`-D warnings`).
  - `.\tools\bevy_dev.ps1 -Action ShowcaseM44`: `960` frames (`32.0 s @ 30 fps`, `1920×1080`, AAC `48 kHz` stereo, `43` spatial SFX cues), **`70.99 MiB`** (`74,442,488 B`), **`19.5 capture fps`**, `0` runtime/shader/GLB/PNG `ERROR` lines.
  - **Lifetime Track Telemetry**: **`0 / 960` anomalies** across `6` regions (`清河镇`, `汴京御街`, `姑苏桃花坞`, `祁连大漠`, `武当山`, `听风悬城`) and `5` biomes (`settlement`, `desert_dune`, `riparian_bank`, `river_channel`, `sandstone_yardang`), `P95 |foot_gap| = 0.000 m`, `Max |foot_gap| = 0.000 m`.
  - **Composite Photorealism (16-Cohort Apples-to-Apples)**: **`90.6 / 100`** (`+4.1` vs M41 `86.5`, `+0.9` vs M42 `89.7`; Detail **`98.6`**, Naturalism **`82.4`** (`+12.4` vs M41), Lighting **`84.7`**, Flat **`18.9%`** (`-9.0%` vs M41), Neon **`0.08%`**, **`14 / 16` PASS**; peak frames `m44_12 = 97.6`, `m44_08 = 97.2`, `m44_07 = 96.3`, `m44_13 = 94.0`, `m44_15 = 93.9`, `m44_11 = 92.7`, `m44_06 = 92.4`, `m44_01 = 92.3`, `m44_05 = 90.7`).

---

## 1. Six Newly Baked Blender 5.3 Hero PBR GLBs (`rust/assets/models/m44_refinement/`)

All 6 GLBs bake deterministically in **`1.4 s`** via headless Blender `5.3.0` (`E:\Tools\blender`) with packed `256×256` procedural Song PBR albedo maps (`song_brick`, `weathered_granite`, `patina_bronze`, `hammered_iron`, `song_timber`, `cinnabar_lacquer`, `bamboo_weave`, `lantern_silk`, `slate_roof`), beveled `bmesh` silhouettes, and zero writes to `C:` or `D:`.

| Hero GLB Asset | Parts | Size | Architectural / Cultural Craft | Deployed World Placements |
|---|---:|---:|---|---|
| `song_imperial_wok_hearth.glb` (`御膳双灶铁釜`) | 40 | `408.2 KiB` | Blue-gray Song brick dual firebox, glowing charcoal embers, cast-iron hammered woks, golden stew + copper ladle, 3-tier bamboo steamers, slate smoke hood & celadon spice jars | `清河酒楼 1F` kitchen alcove, `汴京御街` east curb, `州桥夜市` west flank |
| `song_viceroy_treasure_vault.glb` (`总督秘库珍器柜`) | 25 | `212.8 KiB` | Cinnabar lacquer & iron/gilt-bronze bound cabinet with chased octagonal imperial lockplate & open gallery displaying a legendary gold wok, celadon amphora, jade ladle & spice caskets | `清河酒楼 1F` display alcove, `汴京 · 樊楼` arcade |
| `song_street_archway_lantern.glb` (`北宋翘檐宫灯柱`) | 20 | `244.4 KiB` | Chamfered granite drum plinth, fluted cinnabar standard, curved-eave *Yingzao Fashi* slate canopy, golden finial & twin glowing oiled-silk hexagonal palace lanterns with crimson tassels | `清河长街` (×2), `汴京御街` Imperial Boulevard (×4), `州桥夜市` (×2) |
| `song_market_produce_cart.glb` (`清明市集菜果手推车`) | 85 | `399.1 KiB` | *Qingming Shanghe Tu* 12-spoked iron-rimmed timber handcart piled with bamboo baskets of golden Jiangnan oranges, emerald cabbages, lotus roots, silver river carp & red-sealed soy/wine jugs | `清河长街`, `汴京御街`, `州桥夜市` |
| `song_stone_lion_pedestal.glb` (`石狮抱鼓石座`) | 36 | `286.3 KiB` | Tiered lotus-petal granite plinth & seated anatomical Northern Song guardian lion with 14 carved spiral mane curls, broad chest, paw on brocade sphere (`绣球`) & mineral moss patina | `汴京 · 樊楼` (×2), `听风悬城` gatehouse (×2), `姑苏桃花坞` (×2) |
| `song_gilded_incense_brazier.glb` (`鎏金博山铜鼎香炉`) | 22 | `201.8 KiB` | Octagonal stone plinth, patinated verdigris-bronze tripod *ding* cauldron with twin gilded ear-handles, glowing ember bed & pierced mountain-peak *Boshan* dome lid | `清河长街`, `汴京御街`, `武当紫霄云台` (×2), `听风悬城` (×2) |

*Pixel-Inspection Catch Fixed Prior to Final Capture*: Direct pixel inspection of initial `m44_02` and `m44_05` caught that Blender's `+Y` front axis exports to glTF `-Z`, causing the hearth, vault cabinet, and guardian stone lions to face 180° backward. Adding `+PI` rotation in `world_render.rs` immediately revealed the stone lion faces & brocade spheres (`m44_05 = 90.7 PASS`), the chased bronze octagonal lockplate & golden wok vault display (`m44_02 = 84.6 PASS`, `+3.3` vs M42), and lifted overall 16-cohort photorealism to **`90.6 / 100` (`14 / 16 PASS`)**.

---

## 2. Campaign-Wide Quantitative Trajectory (M41 → M42 → M43 → M44)

| Metric | M41 Baseline | M42 (Stride 1: 16-Cohort Fixes) | M43 (Stride 2: MMORPG HUD) | **M44 (Stride 3: Hero PBR GLBs + Final 16-Cohort)** | Total Campaign Delta (M41 → M44) |
|---|---:|---:|---:|---:|---:|
| Composite Photorealism | 86.5 | 89.7 | 89.8 | **90.6** | **+4.1** |
| Micro-Texture Detail | 97.5 | 97.3 | 97.7 | **98.6** | **+1.1** |
| Naturalism (Anti-Cartoon) | 70.0 | 80.3 | 78.2 | **82.4** | **+12.4** |
| Flat Cartoon Patch % (lower = better) | 27.9% | 20.5% | 21.9% | **18.9%** | **-9.0%** |
| Oversaturated Neon % | 0.17% | 0.07% | 0.16% | **0.08%** | **-0.09%** |
| Cohort PASS Rate (16-Cohort) | — | 13 / 16 | 11 / 16 | **14 / 16** | **+1 PASS vs M42** |
| Lifetime Track Anomalies | 0 / 1,080 | 0 / 960 | 0 / 720 | **0 / 960** | **0 Anomalies Across All 3 Strides** |
| Capture Throughput (1080p @ 30fps) | 13.7 fps | 11.5 fps | 15.4 fps | **19.5 fps** | **+5.8 fps** |

---

## 3. Performance (`BenchM38`) & Storage Hygiene (`DiskAudit`) Verification

- **100,000-Agent `SimWorld` (Song Scale `2,822,400 km²`, 23 Circuits / 320 Counties)**:
  - Dense SoA RAM: **`7.06 MiB`** (`74.0 B/agent`) · World Spawn: `22.73 ms`
  - Tiered 180-Tick Step: **`mean = 0.195 ms`**, `p50 = 0.205 ms`, `p95 = 0.221 ms` (`hash = beb3d34aff871255`)
  - Full-100K Integrate: `0.012 ms` (`2.03×` vs scalar) · Full-100K AoE Sweep: `0.015 ms` (`4.27×` vs scalar) [bit-exact OK]
- **Ancient High-Perf / Zen 5 Exotic ISA & 20M Empire Frontier**:
  - `LUT64_VPERMB` (`AVX-512 VBMI`): **`19.80×`** · `MLP64_VNNI` (`AVX-512 VNNI`): **`9.91×`** · `LISP_AOT`: **`11.50×`** · `HashedTimingWheel`: **`39.65×`** [all bit-exact OK]
  - `SONG_EMPIRE (20,000,000)`: **`610.4 MiB`** (`32 B/res`), **`0.077 ms/tick`** (`99.5%` 60 Hz headroom!)
- **Storage Audit (`DiskAudit`)**:
  - `E:` **`598.6 GB` free** · `H:` `1,354.6 GB` free · zero writes to `C:` or `D:` · `E:\tmp\jianghu` `83.2 MB` · `rust\target` `14.67 GB` · `reports\raw` `1.02 GB`.
