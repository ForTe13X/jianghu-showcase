# 行者江湖 (Jianghu) — Cinematic Version 2.0 Upgrade Study & Architecture Blueprint (M62–M64)

- **Date**: 2026-12-13
- **Research Baseline**: Distilled directly (read-only) from sibling `E:\Dev\Bevy\survival-lab-audit` Reports **30**, **48** (*Cinema Vibe & Epic Fab Frontier PBR POC*), **49** (*Trois Couleurs : Rouge `2m 12s` SOTA CinemaScope Trailer POC*), and **50** (*`v32` Full 1K PBR, High-Bitrate CRF-15 Video & Hardened Anti-Clay Dual-Critic*), plus `v30` (*`Forward` WGSL Parallax & XPBD Cloth*).
- **Target Runtime**: Live `Bevy 0.20.1` Forward PBR (`AgX`, `Atmosphere::earth`, `4096×4096` shadows, `GTAO`, `ContactShadows`, `SMAA`, `CAS`) on RTX 4090 while maintaining strict deterministic fixed-point simulation (`jianghu_core` / `jianghu_sim`) and `>= 60 fps` gameplay headroom.

---

## 1. Root-Cause Diagnosis: Breaking Past the "Clean CG" Ceiling (`89.8 → 92+` SOTA)

Auditing Jianghu's M58–M61 1080p keyframes (`89.8 / 100` SOTA Grade `A`, `Light = 79.7`, `Read = 81.5`, `PBR = 86.2`) against `survival-lab-audit` Reports 48–50 isolated **five structural gaps** keeping real-time frames from Epic Fab / feature-cinema density:

1. **Dry Pavements During Rain & Monsoon (`Report 48 Layer 3`):** Jianghu spawns 3D rain streaks during `JiangnanRain` and `MonsoonSquall`, but `FlagstoneStreet`, `CourtyardStone`, `BridgeStone`, and `QuanzhouPort` timber jetties stayed statically dry. Report 48 proved that **bimodal patchy rain puddles** (`70%` damp porous stone `roughness 0.32–0.75` + `25–30%` mirror puddles `roughness 0.02` pooled inside low-frequency noise × `(1.0 - height)` stone valleys) deliver instant photorealism without the artificial "flooded ice rink" artifact.
2. **Flat Distance Fog vs. True Volumetric Light Shafts (`Report 48 Layer 6 & §5.1`):** Jianghu used `DistanceFog` only, lacking Bevy `0.20.1`'s native `VolumetricFog` + `VolumetricLight` + **localized `FogVolume` AABBs** (which add lantern/canal/mountain mist depth with `0%` infinite-world sky extinction!).
3. **Shadow-Lifted Color Grading & Uncalibrated Halation (`Report 48 §5.1` & `Report 49`):** `main.rs` set `shadows.gain = 1.08` and `post_saturation = 0.89`, washing out chiaroscuro contrast (`Light = 79.7`). Switching to calibrated `AgX - Punchy` chiaroscuro (`shadows.gain = 0.94..0.98`, `shadows.contrast = 1.06`, `Bloom::NATURAL` `low_frequency_boost = 0.68` halation, subtle optical `Vignette`, and toggleable Cinema `DepthOfField` + `2.39:1` CinemaScope framing) unlocks rich theatrical depth.
4. **Video Compression & Dry Audio Mix (`Report 49 §4` & `Report 50 §2.3`):** `capture.rs` encoded at `-crf 18` without EBU R128 `-14 LUFS` loudness normalization or concert-hall stereo reverb. Report 50 demonstrated that `-preset fast -crf 15` elevates micro-texture bitrate `3×–4.9×`, while Report 49's velvet-noise stereo convolution reverb + `320 kbps` `-14 LUFS` mastering brings cinematic weight to combat & music.
5. **Untextured/Low-Relief Surfaces & Critic Blind Spots (`Report 48 Layer 2` & `Report 50 §2.1, §2.5`):** Upgrading Jianghu's 6 hero architectural/geological surfaces through a seamless (`tile_seam_rmse = 0.0000`) Retinex de-lit + 3-octave periodic Scharr normal + Cavity-AO/Roughness `1K/2K` BC7/BC5 KTX2 bakery, and hardening `sota_visual_critic.py` with **non-silhouette Interior Surface Grain (`m3_grain`)** + **`ffprobe` video bitrate floor (`>= 8.0 Mbps`)**, closes both visual and verification blind spots permanently.

---

## 2. Cycles-to-Bevy `0.20.1` Feature Mapping (Zero Extra Crates)

| Survival-Lab Research Technique | Jianghu Live `Bevy 0.20.1` Implementation | Target Stride | GPU Cost (1080p RTX 4090) |
| :--- | :--- | :---: | :---: |
| Report 48 Patchy Rain Puddles & Meniscus | `song_wet_pavement.wesl` (`ExtendedMaterial<StandardMaterial, SongWetPavementExt>`) + `terrain_geo.wesl` wetness uniform coupled to `SimWorld.weather` | **M62** | `~0.25 ms` |
| Report 48 Bounded Mist Volumes | `VolumetricFog` + `VolumetricLight` on `SunLight` + 8 Landmark `FogVolume` AABBs (Hongqiao, Fanlou, Suzhou, Quanzhou, Shaolin, Huashan, Emei, Windcliff) | **M62** | `~0.65 ms` |
| Report 48/49 Halation, Chiaroscuro & Optics | Calibrated `ColorGrading` (`AgX - Punchy`), `Bloom::NATURAL` (`low_frequency_boost: 0.68`), built-in `Vignette`, Cinema `DepthOfField` (`Bokeh` mode) | **M62** | `~0.45 ms` |
| Report 49 `2.39:1` CinemaScope & Intertitles | Live `[F9]` / `--cinematic` `CinemaScopeState` (`138 px` mattes on `1920×1080`, clean HUD toggle, Song `NotoSerifSC` vermilion-gold intertitle cards) | **M62** | `< 0.05 ms` |
| Report 49/50 CRF-15 + Reverb + `-14 LUFS` | `capture.rs` `-preset fast -crf 15` + `320k` AAC `loudnorm=I=-14:TP=-1.5:LRA=11` + `audio_synth.rs` stereo velvet-noise hall reverb + `tanh` limiter | **M62** | Offline mux |
| Report 48/50 5-Ch Seamless `1K/2K` PBR | `tools/bake_pbr_m63_cinematic.py` (Retinex de-lit, periodic cosine seam heal `rmse=0.0`, 3-octave Scharr normal, Cavity AO/Roughness -> `toktx` BC7/BC5+Zstd) | **M63** | `~0.35 ms` |
| Report 50 Hardened Anti-Clay & Bitrate Critic | `tools/sota_visual_critic.py` non-silhouette `m3_grain` score, CinemaScope `2.39:1` viewport auto-crop, and `ffprobe` bitrate floor (`>= 8.0 Mbps`) | **M63** | Offline QA |
| Report 49 Theatrical Director's Cut Showcase | `ShowcaseKind::CinematicUpgradeV2M64` (`900`f `2.39:1` 1080p, 4 Song intertitles, oblique `33 mm` eye-level framing, wet puddles, volumetric mist, 4-pass pixel audit) | **M64** | Full proof |

---

## 3. Five-Axis Pareto & Determinism Guarantees

- **Zero Simulation Coupling:** Every cinematic shader, volumetric fog volume, DOF focal lock, CinemaScope bar, and studio reverb pass lives strictly in `jianghu_client` and reads immutable simulation outputs (`SimWorld.weather`, `SimWorld.player`, `SimWorld.festivals`). `jianghu_core` and `jianghu_sim` remain 100% deterministic, integer/fixed-point, and bit-exact across `144,000`-tick playtests.
- **Gameplay Ergonomics Preserved:** Standard gameplay keeps crisp deep focus (`DepthOfField` disabled until `[F9]` CinemaScope or `--cinematic`) and full HUD clarity; players can toggle theatrical `2.39:1` CinemaScope mode live at any instant via `[F9]`.
