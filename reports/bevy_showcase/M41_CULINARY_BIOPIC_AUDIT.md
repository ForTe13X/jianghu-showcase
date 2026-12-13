# M41 Forensic Visual Remediation, Dual-Tier Typography/i18n & Culinary Master Biopic Audit

- **Date**: 2026-12-12
- **Verification**: **`53 / 53` Rust workspace unit tests PASS** (`11 jianghu_core + 32 jianghu_sim + 10 jianghu_world`), **`0` strict `clippy` warnings** (`-D warnings`).
- **Showcase Capture (`ShowcaseM41`)**: `1,080` frames (`36.000 s @ 30 fps`, `1920×1080`, `55.97 MiB` H.264 + 48 kHz stereo AAC with `71` spatial SFX cues), **`0 / 1,080` lifetime track anomalies**, **`86.5 / 100` composite photorealism** (Detail `97.5`, Lighting `84.9`, Neon `0.17%`; peak 3D world frames: `m41_04 = 96.2`, `m41_11 = 96.0`, `m41_05 = 94.7`, `m41_14 = 91.8`, `m41_08 = 90.5`, `m41_15 = 90.3`).
- **100K Performance Guardrail (`BenchM38`)**: `100,000` dense SoA RAM **`7.06 MiB`** (`74.0 B/agent` — **0 extra bytes** added by `CulinaryBiopicState`), mean tiered step **`0.332 ms/tick`** (`98.0%` 60 Hz headroom); `20M` Song Empire `32 B/res` @ **`0.078 ms/tick`**.

---

## 1. Visual Defects First — Pixel-Verified Root-Cause Fixes

| # | Defect Identified in M39/M40 Captures | Root-Cause Fix | Pixel Proof Keyframe |
|---|---|---|---|
| 1 | Two crimson legacy hat-cord planks protruding through Hero's upper back | Tagged both cord cubes in `actors.rs` with `PlayerDefaultCoat` so they hide automatically when the 27-joint HM08 Hero binds | `m41_00.png`, `m41_13.png` — **100% clean Hero back** |
| 2 | Giant terracotta `WineJar` clipping straight into indoor `蟹酿橙/东坡肉` banquet sets | Removed the 4 colliding tabletop jars in `settlement.rs` while preserving all 9 wall/counter vats | `m41_01.png` — **unobstructed Song porcelain banquet** |
| 3 | Washed-out solid cream disk swallowing Hero's boots in 3D Hero Portrait studio | Switched studio backdrop & obsidian-jade pedestal to `unlit: true`, fixed `Torus::new(0.71, 0.75)` (`inner_radius, outer_radius` in Bevy 0.20!), tuned `EV100 = 9.2` & framed full head-to-boot height | `m41_02.png`, `m41_12.png`, `m41_13.png` — **obsidian-jade turntable, thin gilded rim & planted boots** |
| 4 | Sharp vertical Ring2↔Ring3 cliff wall behind `翠屏茶寮` (`m40_07`) | Unified BOTH Ring2 and Ring3 grids in `distant_lod.rs` to `sample_continent_ground_height_m` | `m41_04.png` (`96.2/100 PASS`) — **seamless mountain horizon** |
| 5 | 2-line wrapped `KeyM` SRTM map header, Dossier card covering `成都府路`, tiny blurry serif HUD text & flat `misc` icons | Dual-tier typography (`noto_serif_sc_song.ttf` display + OFL `noto_sans_sc_ui.otf` modern sans), `NoWrap` single-line map header, `260 px` Dossier card, `128×128` gilded cloisonné icons, live `[F11]` `中 / 中·EN / EN` internationalization | `m41_02.png`, `m41_03.png`, `m41_05.png` (`94.7/100 PASS`), `m41_12.png` (`EN`), `m41_13.png` (`中/EN`) |

---

## 2. Culinary Master Biopic & Bergson × Spinoza Atomic Engine Verification

- **Design Study**: [CULINARY_BIOPIC_BERGSON_SPINOZA_STUDY.md](../../docs/design/CULINARY_BIOPIC_BERGSON_SPINOZA_STUDY.md)
- **Core Ontology (`jianghu_core/src/biopic_ontology.rs`)**:
  - `7` Dramatic Biopic Acts (`BiopicActId`), `8` Extreme Ecological Frontiers (`Desert, Wasteland, Glacier, Swamp, TropicRainforest, Volcano, DeepOcean, SecludedPeak`), `16` Rare Atomic Ingredients (`MatterAtom`), `8` Hermit Anecdote Tricks (`AnecdoteTrick`), `4` High-Security Vaults / Viceroy Mansions (`HighSecurityVaultSpec`), `8` Legendary Cookers (`LegendaryCookware`), `10` Instrumental Means (`InstrumentalAxis`), `10` Power Web Cast archetypes (`POWER_WEB_CAST`), and `5` Spinoza Affects (`Laetitia`, `Tristitia`, `Cupiditas`, `Invidia`, `AmorIntellectualis`).
- **Simulation Reducer (`jianghu_sim/src/biopic_legend.rs`)**:
  - Deterministic integer-only `CulinaryBiopicState` hashed directly into `SimWorld::state_hash()` (`RngStreamId::World` & `RngStreamId::Encounter`).
  - Verified live across `ShowcaseM41`: progresses from Act I (`杏花灶村`) → Act II (`十艺皆器`) → Act III (`8/8` extreme frontiers, `28` atomic ingredients, `8/8` hermit tricks) → Act IV (`4/4` Viceroy/Vault heists, `8/8` legendary cookers) → Act V (`与苏青蘅结发`, Spinoza Power Web affect propagation) → Act VI (Decadent Banquet Trial victory shattering rival `Invidia`) → Act VII (`18` contracted Bergson Memory Cone layers, `Durée 15,470 bps`, unrepeatable 64-bit `CulinaryEpiphanyDish` `[#e3cd1e7c]`, `Amor Intellectualis`, `10,000 bps` Joy).
- **9th Art-Scroll UI Tab (`味圣·行纪` / `Biopic`, seal `"圣"`)**:
  - 8 newly painted `128×128` gilded-cloisonné medallions (`icons.biopic[0..8]`) + full interactive controller/mouse `[A]` progression + live `[F11]` `中 / 中·EN / EN` switching.
