# Xingzhe Jianghu — M104B Report-70 Law 5 Zero-Recompile Spec-Plane Engine & Camera/Weather Presets Audit (`零重编译声明式镜头与天时规范引擎审计报告`)

- **Audit Verdict (综合结论)**: **`PASS`** | **Determinism Replay (复现校验)**: **`BIT-EXACT 2/2 PASS`** | **Canonical `StateHash`**: `b13ae3c9f61e154f`
- **Report-70 Anchor (对标基准)**: Operationalizes **Law 5 (Zero-Recompile Spec Plane)** to close the `DUAL_VIEW_TOOLING` open gap by decoupling Song Dynasty camera presets, dual-view modes (`IsoPlay` vs `ArchVizDev`), weather beats, and 16-beat showcase schedules into `< 0.500 ms` hot-reloadable JSON specs.
- **Engine Boundary (架构约束)**: Pure deterministic integer/millimeter/basis-point Rust (`jianghu_world::spec_plane`), zero SceneTree coupling, zero floating-point transcendental math, zero global RNG, zero external JSON parser dependencies.
- **Verification Totals (汇总实测)**: **`2/2`** canonical JSON specs validated | **`12`** curated presets in `camera_presets.json` (`>= 8`) | **`16`** declarative showcase beats in `m104_dual_view_options_spec.json` (`f0..=f899`) | **`8/8`** Law 5 safety blocklist rules verified | **`4/4`** anti-tautology negative controls rejected | **Hot-Reload Fallback**: **`PASS`**.

## 1. Canonical Hot-Reloadable JSON Specs & `< 0.500 ms` Latency Gate (`热重载规范文件与亚毫秒门禁`)

Each canonical spec is parsed & validated cold across **`1000`** consecutive iterations per run. Live per-run microsecond wall-clock telemetry (`median`, `mean`, `p95`, and FNV-1a unchanged cache-hit latency) is printed on stdout while this Markdown records the deterministic `< 0.500 ms` (`< 500 us`) gate outcome to remain **100% byte-exact** across replays:

| Spec File (规范文件) | `doc_id` | Bytes | Presets (ISO/ArchViz) | Beats (`Frames`) | `FNV-1a 64` | `StateHash` | `< 0.500 ms` (`1000x`) | Status |
|---|---|---:|---|---:|---|---|---:|:---:|
| `rust/assets/specs/camera_presets.json` | `song_camera_presets_v1` | `10144` B | `12` (`3`/`9` · 7 regions) | `12` (`0..=719`) | `0xa513d19e8efd75b7` | `fa8e20700583a845` | **PASS** | **PASS** |
| `rust/assets/specs/m104_dual_view_options_spec.json` | `m104_dual_view_options_spec` | `12807` B | `13` (`3`/`10` · 7 regions) | `16` (`0..=899`) | `0xcaddc38aa33db62a` | `ac4921197969eb85` | **PASS** | **PASS** |

## 2. Curated Song Dynasty Dual-View Camera & Weather Presets (`camera_presets.json` · 大宋双视角镜头与天时预设)

| Preset ID | Region (`id`) | Mode | Eye `(x, y, z)` mm | Look `(x, y, z)` mm | FOV | ISO Zoom | Wx | ToD (bps) | Scope |
|---|---|---|---:|---:|---:|---:|---:|---:|:---:|
| `qinghe_six_doors_iso` | Qinghe Town (`0`) | `IsoPlay` | `[29800, 18500, 8400]` | `[15800, 1200, -5600]` | `36.0°` | `10200` bps | `0` | `2800` | `16:9` |
| `qinghe_six_doors_archviz` | Qinghe Town (`0`) | `ArchVizDev` | `[11550, 1920, -5550]` | `[15800, 1380, -3200]` | `58.0°` | `10000` bps | `0` | `2800` | `16:9` |
| `qinghe_plaza_tab5` | Qinghe Town (`0`) | `ArchVizDev` | `[10910, 2530, 6720]` | `[13620, 1330, 10550]` | `47.0°` | `10000` bps | `0` | `2800` | `2.39:1` |
| `qinghe_atlas_overlook` | Qinghe Town (`0`) | `ArchVizDev` | `[21500, 2550, 8200]` | `[16500, 1380, 7800]` | `47.0°` | `12400` bps | `0` | `2800` | `16:9` |
| `qinghe_rainy_quay_iso` | Qinghe Town (`0`) | `IsoPlay` | `[-24500, 19000, 21600]` | `[-10500, 1500, 7600]` | `36.0°` | `10500` bps | `2` | `3400` | `16:9` |
| `qinghe_qixia_courtyard_iso` | Qinghe Town (`0`) | `IsoPlay` | `[5200, 18000, 48200]` | `[19200, 1550, 34200]` | `36.0°` | `9800` bps | `0` | `3400` | `16:9` |
| `zigong_salt_well_archviz` | Zigong Salt Well (`30`) | `ArchVizDev` | `[-3407000, 11800, 3613500]` | `[-3400500, 9700, 3596500]` | `48.0°` | `10000` bps | `0` | `2900` | `2.39:1` |
| `cangzhou_salt_granary_archviz` | Cangzhou Salt Granary (`28`) | `ArchVizDev` | `[1543500, 7600, -3737000]` | `[1550200, 5200, -3755000]` | `48.0°` | `10000` bps | `0` | `2800` | `2.39:1` |
| `luzhou_tea_horse_post_archviz` | Luzhou Tea Post (`29`) | `ArchVizDev` | `[4093500, 9600, 515000]` | `[4100000, 7500, 498000]` | `48.0°` | `10000` bps | `1` | `2900` | `2.39:1` |
| `bianhe_canal_lock_archviz` | Bianhe Canal Lock (`27`) | `ArchVizDev` | `[1443500, 6800, -1587000]` | `[1450000, 4400, -1605000]` | `48.0°` | `10000` bps | `0` | `2800` | `2.39:1` |
| `linan_west_lake_archviz` | Lin'an West Lake (`13`) | `ArchVizDev` | `[1863800, 5200, 2210400]` | `[1852400, 3000, 2201500]` | `46.0°` | `10000` bps | `0` | `4100` | `2.39:1` |
| `bianjing_imperial_avenue_archviz` | Bianjing Capital (`5`) | `ArchVizDev` | `[110000, 2550, 115600]` | `[110400, 1450, 109200]` | `46.0°` | `10000` bps | `0` | `3000` | `2.39:1` |

## 3. Declarative 16-Beat Showcase Timeline (`m104_dual_view_options_spec.json` · 16段巡演与设置抽屉脚本)

Covers frames **`0..=899`** (`16` beats, `0` overlaps, `0` gaps) driving `IsoPlay`, `ArchVizDev`, **`2`** `[O]` Options Drawer beats, **`1`** `[M]` Song Atlas beat(s), and **`1`** `[F12]` Tab 5 Report-70 Ledger beat(s):

| Beat | Frames | Preset ID | `[O]` Drawer | `[M]` Atlas | `[F12]` Tab | Caption (EN) |
|---:|---:|---|:---:|:---:|:---:|---|
| `00` | `0..=37` | `qinghe_six_doors_iso` | `-` | `-` | `-` | M104 Beat 00 - Opening: Zero-Recompile Spec Plane & Dual-View Options Suite |
| `01` | `38..=93` | `qinghe_six_doors_iso` | `-` | `-` | `-` | M104 Beat 01 - Mode 1 Default: Project Zomboid ISO Play Cutaway at Six Doors Hall |
| `02` | `94..=151` | `qinghe_six_doors_archviz` | `-` | `-` | `-` | M104 Beat 02 - Mode 2 [F10]: ArchViz Dev Perspective at Exact Same Interior |
| `03` | `152..=209` | `qinghe_six_doors_iso` | `OPEN` | `-` | `-` | M104 Beat 03 - [O] Options Drawer Live Over ISO Play (View, Locale, HUD & Audio) |
| `04` | `210..=267` | `qinghe_six_doors_archviz` | `OPEN` | `-` | `-` | M104 Beat 04 - [O] Options Drawer Synced with ArchViz Dev & EN-First [F11] Locale |
| `05` | `268..=325` | `qinghe_plaza_tab5` | `-` | `-` | `Tab 5` | M104 Beat 05 - [F12] Tab 5 Report-70 Honest Progress & Gap Ledger Over Qinghe Plaza |
| `06` | `326..=383` | `qinghe_atlas_overlook` | `-` | `OPEN` | `-` | M104 Beat 06 - [M] Song Empire SRTM Worldview Atlas (23/23 Circuits & 31 Regions) |
| `07` | `384..=441` | `zigong_salt_well_archviz` | `-` | `-` | `-` | M104 Beat 07 - Zigong Zhuotong Bamboo Salt Well Hero GLB ArchViz CinemaScope Tour |
| `08` | `442..=499` | `zigong_salt_well_iso` | `-` | `-` | `-` | M104 Beat 08 - Zigong Salt Well ISO Play Cutaway & Brine Workshop Inspection |
| `09` | `500..=557` | `cangzhou_salt_granary_archviz` | `-` | `-` | `-` | M104 Beat 09 - Cangzhou Imperial Salt Granary & Customs Wharf ArchViz Rail |
| `10` | `558..=615` | `luzhou_tea_horse_post_archviz` | `-` | `-` | `-` | M104 Beat 10 - Luzhou Tea-Horse Imperial Post Under Mountain Mist Weather Beat |
| `11` | `616..=673` | `bianhe_canal_lock_archviz` | `-` | `-` | `-` | M104 Beat 11 - Bianhe Grand Canal Double Pound-Lock Sluice ArchViz Tour |
| `12` | `674..=731` | `bianjing_imperial_avenue_archviz` | `-` | `-` | `Tab 3` | M104 Beat 12 - Bianjing Imperial Avenue Fanlou Outpost with [F12] Tab 3 Telemetry |
| `13` | `732..=789` | `qinghe_rainy_quay_iso` | `-` | `-` | `-` | M104 Beat 13 - Qinghe Rainbow Bridge Quay Jiangnan Rain ISO Weather Preset |
| `14` | `790..=855` | `linan_west_lake_dusk_hud` | `-` | `-` | `-` | M104 Beat 14 - [F9] Safe-Frame HUD Finale at Lin'an West Lake Su Causeway |
| `15` | `856..=899` | `linan_west_lake_archviz` | `-` | `-` | `-` | M104 Beat 15 - Finale: Hot-Reload Spec Plane (<0.5 ms), Dual-View & Options Live |

## 4. Report-70 Law 5 Safety Blocklist Verification (`8/8` 安全规则拦截验证)

| # | Rule Code | Requirement (EN / 中文) | Adversarial Probe (对抗探针) | Violations | Verdict |
|---:|---|---|---|---:|:---:|
| `R1` | `LAW5_R1_SCHEMA_NON_EMPTY` | Schema v1 & Non-Empty Presets/Beats (`架构版本1且预设与分镜非空`) | schema_version mutated to 99 | `1` | **PASS** |
| `R2` | `LAW5_R2_UNIQUE_SNAKE_ID` | Unique Strict snake_case Preset IDs (`预设ID唯一且符合蛇形命名`) | duplicate preset.id injected | `3` | **PASS** |
| `R3` | `LAW5_R3_SONG_REGION_0_30` | Valid Song Region Bounds (0..=30) (`大宋31域合法范围(0..=30)`) | region_id mutated to 31 (> 30) | `1` | **PASS** |
| `R4` | `LAW5_R4_OPTICS_BOUNDS` | Safe Optics Bounds (FOV 24..=85 deg, ISO 0.6..=1.8x) (`镜头光学安全边界(视场与等距缩放)`) | fov_deg_x10 mutated to 1400 (140.0 deg) | `1` | **PASS** |
| `R5` | `LAW5_R5_ELEVATION_NON_DEGEN` | Safe Elevation (-1..=120 m) & Non-Degenerate Ray (`机位高程防穿地飞天与非退化视线`) | eye_mm[1] mutated to -5000 mm (-5.0 m underground void) | `1` | **PASS** |
| `R6` | `LAW5_R6_WEATHER_SOLAR_BOUNDS` | Valid Weather (0..=4) & Solar Time (0..=10000 bps) (`天时(0..=4)与日晷时刻(0..=10000)合法`) | weather_id=7 & time_of_day_bps=12500 | `2` | **PASS** |
| `R7` | `LAW5_R7_MONOTONIC_BEATS` | Strictly Monotonic Non-Overlapping Beats (`分镜帧区间严格单调无重叠`) | beats[1].start_frame overlapped onto beats[0].end_frame | `1` | **PASS** |
| `R8` | `LAW5_R8_INTEGRITY_BLOCKLIST` | Referential Integrity, Anatomy Tab <= 4 & Zero Banned Tokens (`引用完整、面板页<=4且零高危词`) | dangling preset_id + C:\ + powershell + .. traversal | `4` | **PASS** |

## 5. Mandatory Anti-Tautology Negative Controls (`4/4` 防自证反例校验)

| Control (反例) | Injected Adversarial Payload (注入缺陷) | Observed Validator / Hot-Reload Behavior (实测行为) | Verdict |
|---|---|---|:---:|
| Control (a): Out-of-Bounds FOV (`超界视场角`) | `fov_deg_x10 = 1400` (`140.0°` > `85.0°`) | `validate_spec_doc` REJECTED (`LAW5_R4_OPTICS_BOUNDS`) | **PASS** |
| Control (b): Underground Void & Degenerate Ray (`地底穿模与退化视线`) | `eye_mm[1] = -5000` (`-5.0 m`) & `eye_mm == look_mm` | underground=REJECTED · degenerate=REJECTED (`LAW5_R5_ELEVATION_NON_DEGEN`) | **PASS** |
| Control (c): Overlapping Beats & Dangling Preset (`分镜重叠与悬空引用`) | `beats[1].start_frame = beats[0].end_frame` & `preset_id = nonexistent_ghost_preset` | overlap=REJECTED (`R7`) · dangling=REJECTED (`R8`) | **PASS** |
| Control (d): Banned Tokens & Hot-Reload Corrupt Fallback (`高危词与损坏热重载回退`) | `C:\`, `powershell`, `..` + truncated JSON live edit | drive=REJECTED · ps=REJECTED · trav=REJECTED · last-known-good=PRESERVED | **PASS** |

---
*Generated deterministically by `jianghu_bench --m104-spec-plane-audit` (schema v1) | Canonical `StateHash`: `b13ae3c9f61e154f33012d713c500da33a28bdc641948d1f51b5167aef176523`.*
