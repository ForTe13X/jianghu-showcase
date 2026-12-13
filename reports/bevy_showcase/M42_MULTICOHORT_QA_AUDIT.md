# M42 Multi-Cohort Visual Frame-View QA & Engine-Wide Root-Cause Visual Defect Remediation Audit

- **Date**: 2026-12-13
- **Scope**: Stride 1 of the M42–M44 autonomous `/goal` campaign — establish a systematic **16-Cohort Multi-Cohort Visual Frame-View QA Harness** (`--m42-multicohort-qa` / `.\tools\bevy_dev.ps1 -Action ShowcaseM42`) spanning all major visual cohorts (hero rigging, 6-somatotype cast, 1F/2F interiors & cutaway ArchViz, metropolitan Bianjing, Suzhou, open-road Ring2↔Ring3 SRTM horizon, desert/alpine biomes, Wudang/Windcliff vertical strongholds, dusk night-market & HDR combat VFX, and modal UI `KeyC`/`KeyM`) and apply root-cause engine-wide visual & HUD collision fixes.
- **Verification**:
  - `.\tools\bevy_dev.ps1 -Action Format` + `Verify`: **`53 / 53` tests PASS**, `0` clippy warnings (`-D warnings`).
  - `.\tools\bevy_dev.ps1 -Action ShowcaseM42`: `960` frames (`32.0 s @ 30 fps`, `1920×1080`, AAC `48 kHz` stereo, `42` spatial SFX cues), **`69.23 MiB`** (`72,587,903 B`), **`11.5 capture fps`**, `0` runtime/shader/GLB/PNG `ERROR` lines.
  - **Lifetime Track Telemetry**: **`0 / 960` anomalies** across `6` regions (`清河镇`, `汴京御街`, `姑苏桃花坞`, `祁连大漠`, `武当山`, `听风悬城`) and `5` biomes (`settlement`, `desert_dune`, `riparian_bank`, `river_channel`, `sandstone_yardang`), `P95 |foot_gap| = 0.000 m`, `Max |foot_gap| = 0.000 m`.
  - **Composite Photorealism**: **`89.7 / 100`** (`+3.2` vs M41 `86.5`; Detail **`97.3`**, Naturalism **`80.3`** (`+10.3` vs M41 `70.0`), Lighting **`85.5`**, Flat-tile fraction **`20.5%`** (`-7.4%` vs M41 `27.9%`), Oversaturated neon **`0.07%`**; **`13 / 16` PASS**, peak frames `m42_07 = 96.4`, `m42_12 = 96.1`, `m42_08 = 93.2`, `m42_13 = 93.1`, `m42_01 = 92.8`, `m42_15 = 92.8`, `m42_11 = 92.5`, `m42_06 = 92.2`).

---

## 1. Root-Cause Visual & HUD Defects Identified and Eliminated

| # | Defect Caught by Pixel Inspection | Root Cause | Engine-Wide Fix | Verified Result |
|---|---|---|---|---|
| 1 | **Background HUD leaking into `KeyC` & `KeyM` modals** | `HudMainLayer`, `OpenRoadHudRoot`, `ControllerPillRoot`, `ArchvizCardRoot`, and `DiscoveryBannerRoot` stayed visible behind modal drawers | Gated `HudMainLayer` (`hud.rs`), `OpenRoadHudRoot` (`open_road_render.rs`), and all M35 overlays (`wuxia_mythos.rs`) strictly on `!(drawer.open || world_map.open)` | `m42_14` (`KeyC`) & `m42_15` (`KeyM`, `92.8/100 PASS`) have **zero** background HUD leakage |
| 2 | **Top-left & bottom-center HUD collisions (`OpenRoadHudRoot`, `ControllerPillRoot`, `DiscoveryBannerRoot`)** | Overlapping absolute coordinates (`OpenRoadHudRoot` collided with zone header; `ControllerPillRoot` sat over bottom HUD; `DiscoveryBannerRoot` at `56 px` collided with `ControllerPillRoot` at `50 px`) | Unified strict vertical safe-zone lanes: `OpenRoadHudRoot` & `ArchvizCardRoot` at `top: 120 px`, `ControllerPillRoot` at `top: 50 px`, `DiscoveryBannerRoot` at `top: 80 px` (all `noto_sans_sc_ui.otf`) | Zero overlap across all 16 cohorts including simultaneous arrival banner (`m42_07`) |
| 3 | **Flat gray Bianjing streets & bland Song plaster walls** | `FloorStyle::FlagstoneStreet` used low-contrast `park_setts`, `CourtyardStone` used `clay_setts`, and Song plaster walls used low-relief `limewash` | Upgraded `world_render.rs` to carved `mossy_flagstone` / `flagstone` masonry and `weathered_plaster` (`784 KB` PBR) | Flat-tile fraction plunged **`-7.4%`** (`27.9% -> 20.5%`), Naturalism surged **`+10.3`** (`70.0 -> 80.3`), `m42_05 = 91.6 PASS` |
| 4 | **Untextured/flat distant Ring2 & Ring3 SRTM mountains** | Procedural distant terrain meshes in `distant_lod.rs` lacked tangent attributes (`ATTRIBUTE_TANGENT`), disabling PBR normal maps | Added `mesh.generate_tangents()` + boosted UV tiling (`0.085` / `0.032`) & elevation slope strata offset (`h * 0.055`) | Crisp layered rock strata visible behind Bianjing (`m42_04`) and Cuiping (`m42_07 = 96.4 PASS`) |
| 5 | **Arcade-like `7.2 m` cyan laser beam & floating lavender spark cubes inside `清河酒楼 1F`** | `RaidChestBeacon` spawned a vertical beam even on indoor town chests, and `particles.rs` emitted `VioletSpark` every tick on all chests | Replaced non-imperial indoor `RaidChestBeacon` beams (`raid_render.rs`) with subtle floor shimmer rings and suppressed indoor quiet-chest spark motes (`particles.rs`) | `m42_02` (`清河酒楼 1F`) reads as a grounded historical Northern Song tavern with zero beams or floating cubes |
| 6 | **Duplicate region prefix in Bianjing HUD header & status chip** | `active_region.name_zh()` (`"汴京御街"`) was prepended even when `room_name_zh` already began with `"汴京御街"` | Added prefix deduplication in `hud.rs` (`place_q` + `BianjingMetro` status chip) | Clean `"汴京御街 · 樊楼天街"` and `"东京大都 · 汴京御街 · 樊楼天街"` in `m42_04` & `m42_05` |
| 7 | **Hero sword-wrist clearance, 3D portrait headroom & low-contrast NPC nameplates** | Close sword-socket offset in `actors.rs`, tight `z=3.4` studio camera in `character_ui.rs`, and bare white overhead text in `wuxia_overlay.rs` | Adjusted right-hand socket (`(0.032, 0.088, 0.042)`), pulled 3D studio camera back to `(0, 1.06, 3.92)`, and added translucent Song-ink pills (`alpha 0.46–0.48`) behind Hero/NPC nameplates | Clean weapon grip (`m42_00`), centered full-body portrait (`m42_14`), crisp NPC names against sky/plaster (`m42_04`) |
| 8 | **Cross-region `travel_region` + `teleport_mm` race & Windcliff/Desert track anomalies** | Issuing `travel_region` and `teleport_mm` on the same frame caused `travel_region` to overwrite `teleport_mm`; desert dune camera `y=7.2m` grazed `6.4m` ridge; Windcliff steering walked into bastion wall | Split `travel_region` (`cf == 0`) and `teleport_mm` (`cf == 1`) with `cf >= 2` steering, raised Qilian camera to `y=8.8m`, and steered Windcliff along open entry apron `(-119..-128, -76)` | Track anomalies dropped `39 -> 37 ->` **`0 / 960`** |

---

## 2. 16-Cohort Quantitative Scorecard (`M42_MULTICOHORT_QA.md`)

| Cohort | Keyframe | Scene / Focus | Real | Detail | Nat | Light | Flat% | Status |
|---|---|---|---:|---:|---:|---:|---:|---|
| 1A | `m42_00` | Hero Rear 3/4 Rigging & Weapon Clearance | **87.2** | 96 | 72 | 88 | 26.7% | WARN (red timber wall framing) |
| 1B | `m42_01` | 6-Somatotype HM08 Cast & Flagstone Street | **92.8** | 100 | 78 | 98 | 22.4% | **PASS** |
| 2A | `m42_02` | `清河酒楼 1F` Banquet (No Laser / No Motes) | **81.3** | 86 | 73 | 75 | 26.0% | **PASS** |
| 2B | `m42_03` | `清河酒楼 2F` Cutaway ArchViz | **79.2** | 86 | 74 | 65 | 25.1% | **PASS** |
| 3A | `m42_04` | `汴京御街` Flagstones, Plaster & Distant Strata | **84.0** | 98 | 64 | 82 | 33.0% | WARN (distant atmospheric wall) |
| 3B | `m42_05` | `汴京市集` Sky-Bridge Stalls & Ink Nameplates | **91.6** | 100 | 79 | 91 | 21.4% | **PASS** |
| 4A | `m42_06` | `姑苏桃花坞 · 醉仙楼坊` Facade & Blossoms | **92.2** | 100 | 79 | 94 | 21.6% | **PASS** |
| 4B | `m42_07` | `翠屏茶寮` Unified Ring2↔Ring3 SRTM Horizon | **96.4** | 100 | 94 | 93 | 10.6% | **PASS** |
| 5A | `m42_08` | `祁连月牙泉` Desert Dunes & Yardangs | **93.2** | 93 | 87 | 97 | 15.3% | **PASS** |
| 5B | `m42_09` | `沧浪雪峰` Alpine Vertical Conifers & Gorge | **91.7** | 99 | 97 | 71 | 8.5% | **PASS** |
| 6A | `m42_10` | `武当紫霄宫` Stepped Cliffs & Taiji Dais | **85.8** | 96 | 82 | 69 | 19.3% | **PASS** |
| 6B | `m42_11` | `听风悬城` Ashlar Battlements & Keep | **92.5** | 100 | 91 | 80 | 13.0% | **PASS** |
| 7A | `m42_12` | `州桥夜市` Golden-Dusk Lanterns & Stalls | **96.1** | 96 | 95 | 96 | 9.9% | **PASS** |
| 7B | `m42_13` | `清河虹桥` HDR `天下无狗` Dragon VFX | **93.1** | 100 | 77 | 100 | 23.0% | **PASS** |
| 8A | `m42_14` | `KeyC` 3D Portrait & Bilingual Scroll (No HUD Leak) | **81.8** | 100 | 58 | 77 | 36.3% | WARN (dark ink UI canvas) |
| 8B | `m42_15` | `KeyM` Real-SRTM Empire Atlas (No HUD Leak) | **92.8** | 100 | 79 | 96 | 20.3% | **PASS** |
