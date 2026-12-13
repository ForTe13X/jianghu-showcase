# 行者江湖 (Jianghu) — M62–M64 Cinematic Version 2.0 Upgrade Audit

- **Date**: 2026-12-13
- **Campaign Scope**: Three-stride Cinematic Version 2.0 architectural & visual upgrade distilled from sibling `E:\Dev\Bevy\survival-lab-audit` Reports **30, 48, 49, and 50 (`v30–v32`)** (strictly read-only reference) into live `Bevy 0.20.1` Vulkan rendering for **行者江湖 (Jianghu)**:
  - **Stride 1 — M62 (`PR #211`, `942d3c6a`)**: Architecture study (`docs/design/CINEMATIC_V2_UPGRADE_STUDY.md`), real-time bimodal patchy rain-puddle & animated ripple WESL shader (`song_wet_pavement.wesl` + `terrain_geo.wesl`), localized `VolumetricFog` + `VolumetricLight` + 8 landmark `FogVolume` AABBs, `AgX` filmic chiaroscuro `ColorGrading` + `Bloom::NATURAL` halation + `Vignette` + optical `DepthOfField` (`Bokeh`), live `[F9]`/`[F10]`/`--cinematic` `2.39:1` CinemaScope Director Mode & Song-calligraphy intertitle cards, CRF-15 high-bitrate capture (`-preset fast -crf 15`), and 12-tap stereo velvet-noise concert-hall reverb + EBU R128 `-14 LUFS` `320k` AAC audio mastering.
  - **Stride 2 — M63 (`PR #212`, `e56b476a`)**: `1024×1024` Isotropic 2D-FFT Spectral + Voronoi-Cleavage Retinex/Scharr Song PBR bakery (`tools/bake_pbr_m63_cinematic.py` → 6 Northern Song hero surfaces, `18` native `BC7 + Zstd12` mipmapped KTX2 files, `0.00000` toroidal wrap seam excess, `anisotropy_clamp: 16`) + hardened 9-axis `tools/sota_visual_critic.py` adding Report 50 Non-Silhouette Interior Surface Grain (`m3_grain_score`, `Sobel < 26/255`), automatic `2.39:1` CinemaScope (`CINEMA_3D`) / `TITLE_CARD` detection, and `ffprobe` V6 bitrate verification (`>= 8.0 Mbps`).
  - **Stride 3 — M64 (`PR #213`)**: 900-frame (`30.0 s @ 30 fps`, `1920×1080`) **`2.39:1` CinemaScope Director's Cut (`ShowcaseKind::CinematicUpgradeV2M64` / `-Action ShowcaseM64`)**, **World-Space Facade, Roof, Stair, Cliff & Meadow Weathering Shader (`song_weathered_facade.wesl` / `SongWeatheredFacadeMaterial`)** plus always-on dry/wet macro street patina in `song_wet_pavement.wesl` eliminating sterile/immaculate architectural surfaces, and 5-pass direct 1080p pixel inspection & remediation.

---

## 1. M63–M64 Anti-Immaculate Surface & World-Space Weathering Architecture

To permanently eliminate both **UV tiling** and **overly clean / immaculate facades & surfaces** across all 13 Northern Song regions without inflating texture memory:

1. **6× `1024×1024` Isotropic 2D-FFT + Voronoi-Cleavage Song PBR Triples (`tools/bake_pbr_m63_cinematic.py`)**:
   - `song-cinema-flagstone` (`seam_ex=0.00000`, `grain_lap=0.0456`, `rough=[0.43..0.95]`) — chiseled Song *青石板* flagstones, chipped arrises & crevice moss
   - `song-cinema-courtyard` (`seam_ex=0.00000`, `grain_lap=0.1094`, `rough=[0.42..0.93]`) — dressed temple granite pavers & feldspar/biotite crystal grit
   - `song-cinema-ashlar-wall` (`seam_ex=0.00000`, `grain_lap=0.0364`, `rough=[0.61..0.93]`) — weathered Song limewash spalling organically over aged *青砖* masonry
   - `song-cinema-cliff-granite` (`seam_ex=0.00000`, `grain_lap=0.0482`, `rough=[0.52..0.96]`) — angular Voronoi-cleaved Huashan/Songshan alpine granite strata & crustose lichen
   - `song-cinema-glazed-tile` (`seam_ex=0.00000`, `grain_lap=0.0309`, `rough=[0.28..0.90]`) — Northern Song *青黛筒瓦* barrel-and-pan glazed roof tiles & rain channels
   - `song-cinema-harbor-timber` (`seam_ex=0.00000`, `grain_lap=0.1050`, `rough=[0.33..0.96]`) — salt-weathered Fujian camphorwood pier planks, checks & rusted iron spikes
2. **Real-Time World-Space Facade, Roof, Cliff & Meadow Aging (`rust/assets/shaders/song_weathered_facade.wesl`)**:
   - Bound to exterior Song building walls, upper-storey plaster, plinths, parapets, street curbs, stone bollards, curved Song roofs, mountain staircases, Windcliff ramparts, Quanzhou seawalls, alpine granite cliffs, and countryside meadows.
   - Evaluates **rising capillary plinth dampness & mud splash** along ground seams (`0..1.5 m`), **vertical rainwater runoff & eave smoke/incense soot streaks** (anisotropic Y-stretched world FBM), **multi-meter mineral efflorescence & patina breakup**, **upward-facing roof/ledge olive-moss accumulation**, and **live weather rain darkening/wet sheen** synced to `SimWorld.weather`.
3. **Permanent Dry/Wet Macro Street Patina + Bimodal Rain Puddles (`rust/assets/shaders/song_wet_pavement.wesl`)**:
   - Runs always-on world-space macro tonal aging (`8–18 m` FBM), earthy road-silt settled into recessed mortar crevices, olive-moss tufts, and foot-traffic polished wear lanes even in dry sunlight, layered underneath Report 48 bimodal patchy rain puddles (`~28%` `roughness 0.022` mirrors + concentric ripples, `~72%` damp stone) during `JiangnanRain`, `MonsoonSquall`, and `GoldenAfterglow`.

---

## 2. Five-Pass 1080p Pixel-Inspection & Remediation Ledger (`ShowcaseM64`)

| Pass | SOTA 9-Axis | Photorealism QA | M3 Grain | Light | Track Anom. | Video Bitrate | Key Pixel Finding & Root-Cause Fix |
|---|---:|---:|---:|---:|---:|---:|---|
| Pass 1 | `79.6 (C)` | `77.3` (`11` def) | `100.0` | `45.0` | `31 / 900` | `21.72 Mbps` | Crushed dark shadows (`shadows.gain=0.96`, `vig=0.32`) & crimson `GoldenAfterglow` neon (`19.9%`); Beat 1 camera sat on wooden bridge deck; Beat 8 VFX dome at `cf=40`; Beat 11 foreground harbor mast pole; Beats 3/14 sky-bridge & wharf obstacle. |
| Pass 2 | `71.4 (C)` | `70.2` (`17` def) | `99.6` | `65.9` | `1 / 900` | `17.62 Mbps` | Neon cured (`4.37% → 0.01%`), harbor pole cleared, anomalies `31 → 1`; exposed tree branch blocking `m64_01`, `0.985` alpha bleed on title cards `m64_06/15`, overly lifted milky shadow floor (`p05=60–90`), and persistent boss AoE domes at `cf=40` on Beats 8–10. |
| Pass 3 | `90.7 (A)` | `92.4` (`1` def) | `100.0` | `65.3` | `0 / 900` | `22.30 Mbps` | Opaque obsidian title cards (`99+ S`), tree-free Qinghe rain promenade (`90.6 A`), golden-mean `AgX` contrast, clean combat/architecture timing on Beats 8–10, **`0 / 900` anomalies**; only subtle `8–17%` dark-eave shadow toe & Emei left-sky cloud wash remained. |
| Pass 4 | `91.4 (A)` | `89.3` (`1` def) | `100.0` | `79.0` | `0 / 900` | `19.36 Mbps` | Gentle shadow-toe lift (`shadows.gain=1.025`, `contrast=1.01`) cured **`100%` of `SHADOW_CRUSH`** across all 16 frames (`m64_01 = 93.3 S`, `m64_02 = 91.3 A`, `m64_13 = 90.9 A`, `m64_14 = 91.5 A`). Direct 1080p review of `m64_07` & `m64_10` flagged immaculate uniform cliff/stair walls and summit `FogVolume` haze. |
| **Pass 5 (Final)** | **`91.5 (A)`** | **`89.6` (`0` def!)** | **`100.0`** | **`80.0`** | **`0 / 900`** | **`19.30 Mbps`** | Deployed **`SongWeatheredFacadeMaterial`** across walls/plinths/parapets/curbs/roofs/stairs/cliffs/meadows + dry/wet street patina in `song_wet_pavement.wesl` + lowered Emei `FogVolume` cloud sea (`y=21 m`) below the `36 m` summit (`m64_10: 82.0 B → 91.0 A CLEAN!`). **`PBR = 94.7`, `0` QA defects across `16/16` frames, `0` F / `0` C, `0 / 900` anomalies!** |

---

## 3. Final M64 9-Axis SOTA Scorecard & Artifacts

- **Artifacts**:
  - Video Master: `jianghu_m64_cinematic_v2.mp4` *(local capture — see contact sheet)* (`1920×1080 @ 30.0 fps`, `900` frames = `30.0 s`, H.264 `CRF-15` **`19.30 Mbps`** / `70.21 MB`, `aac 48 kHz stereo 320 kbps -14 LUFS`, 12-tap stereo concert-hall reverb, `29` spatial SFX cues — **V6 Bitrate Gate PASS**)
  - Contact Sheets: [m64_contact_sheet.jpg](m64_contact_sheet.jpg) & [m64_annotated_sheet.jpg](m64_annotated_sheet.jpg)
  - Automated Audits: [M64_SOTA_VISUAL_CRITIC.md](M64_SOTA_VISUAL_CRITIC.md) & [M64_CINEMATIC_V2_QA.md](M64_CINEMATIC_V2_QA.md)
  - PBR Bakery & Design Study: [m63_cinematic_pbr_manifest.json](../../rust/assets/pbr/m63_cinematic_pbr_manifest.json) & [CINEMATIC_V2_UPGRADE_STUDY.md](../../docs/design/CINEMATIC_V2_UPGRADE_STUDY.md)
- **Peak Direct-Inspected 1080p Frames**:
  - `m64_00` / `m64_06` / `m64_15` (`99.6 S` / `99.1 S` / `99.9 S`): Pure obsidian `2.39:1` Song-calligraphy CinemaScope intertitle cards
  - `m64_01` (`93.3 S`, `PBR=94`, `Grain=100`, `Craft=100`): Rain-slicked `清河酒楼` promenade with bimodal mirror rain puddles, weathered peeling limewash-over-brick walls, and diagonal rain streaks
  - `m64_02` (`91.3 A`): Post-rain `GoldenAfterglow` Qinghe Rainbow Bridge, emerald canal barges & lantern reflections
  - `m64_04` (`88.3 A`, `PBR=95`, `Grain=100`, `Craft=100`): Suzhou Peach-Blossom Terrace rain-soaked flagstones, weathered three-storey brick/plaster facade & warm lantern speculars
  - `m64_10` (`91.0 A`, `PBR=92`, `Grain=100`, `Light=86`, `Read=87`): Mt. Emei `金顶华藏殿` weathered granite parapet, crisp pine shadows, stone guardian lion & abbot above the volumetric cloud sea
  - `m64_13` (`91.2 A`, `Depth=99`, `PBR=95`, `Grain=100`): Windcliff Iron Citadel weathered ashlar ramparts, rising capillary plinth dampness & fractured granite peaks
  - `m64_14` (`91.6 A`, `PBR=96`, `Grain=100`, `Read=100`): Playable `[F9]` `2.39:1` CinemaScope + live minimalist Song HUD mode with live Maritime Silk Road tariff toast

---

## 4. Full End-to-End Verification Matrix

| Verification Gate | Command (`tools/bevy_dev.ps1`) | Result | Key Metrics |
|---|---|---|---|
| Rust Format & Clippy & Unit Tests | `-Action Format`, `-Action Verify` | **PASS** | **`78 / 78` unit tests PASS**, **`0` Clippy warnings** |
| M53 Domain-Expertise Reality Check | `-Action DomainAuditM53` | **PASS (`7 / 7`)** | **`97.99%`** overall (`145.3 ms`, `hash = b322b72fda5f236a`, `ArchViz = 100.0`, `shibosi_tariff = 98w`) |
| M50/M61 9-Persona Autonomous Playtester | `-Action PlaytestM50` | **PASS (`9 / 9`)** | **`144,000` ticks**, **`0` defects**, **`det = true`**, **`13 / 13` regions** (`hash = 3524354dbb2bb852`) |
| M49 Narrative & Biopic Life Exam | `-Action ExamM49` | **PASS (`8 / 8`)** | `305.97 ms`, `hash = 5cec89ab1a5a53e9` |
| M46 SIMD/ASM & 20M Empire Benchmark | `-Action BenchM46` | **PASS** | `100K` `SimWorld` `p50 = 0.376 ms/tick` (`7.06 MiB`), `20M` Empire `0.095 ms/tick` (`99.4%` 60 Hz headroom), `10K×365d` cohort `10.23×` @ 16T (`45.19M rd/s`, bit-exact) |
| M64 CinemaScope 1080p30 Showcase | `-Action ShowcaseM64` | **PASS (`Grade A`)** | **`91.5 / 100`** 9-Axis SOTA (`PBR=94.7`, `M3 Grain=100.0`), **`89.6 / 100`** Photorealism (**`0` QA defects**), **`0 / 900`** anomalies, **`19.30 Mbps`** H.264 / **`320 kbps` `-14 LUFS`** AAC |
| Storage & Cache Audit | `-Action DiskAudit` | **PASS** | `E:` **`581.2 GB` free**, `0` writes to `C:` / `D:` |
