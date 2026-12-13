# SOTA-Frontier 9-Axis Visual Critic & 5-Axis Pareto Audit — M66 Sculpted Props, Orientation, Distribution & Furnishing Overhaul

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m66_frames`: `14` 3D World [`16` 2.39:1 CinemaScope], `0` Modal UI, `2` Title Cards)
- **Overall SOTA-Frontier Score**: **`90.2 / 100` (Grade `A`)** | `S/A` Frames: **`8 / 16`** | Non-Silhouette Interior Grain (M3): **`100.0 / 100`** | Flagged Issues: `4`
- **5-Axis Pareto Track Telemetry**: `900` frames, `0` anomalies, `7` regions, peak elevation `36.0 m`, mean GPU `21.6 fps`, Frame-0 flat delta `+0.4%`
- **M63 V6 Video Bitrate Gate (`ffprobe`)**: `1920x1080 @ 30.0 fps` `h264`, **`24.28 Mbps`** (88.01 MB, 30.0 s), audio `aac 321 kbps` — **PASS**

## 1. Nine-Axis SOTA Visual Scorecard

| # | Frontier Visual Axis | Score | Target | Pareto Role |
|---|---|---:|---:|---|
| 1 | Depth & Atmospheric Perspective | **87.8** | ≥ 84.0 | Grandeur & spatial scale |
| 2 | Multi-Scale PBR Material Coherence | **93.8** | ≥ 86.0 | Tactile photorealism without noise |
| 3 | Non-Silhouette Interior Grain (M3) | **100.0** | ≥ 80.0 | Anti-clay interior surface texture (Sobel < 26) |
| 4 | Filmic Lighting & Chiaroscuro | **73.1** | ≥ 84.0 | AgX dynamic range & sky-bounce fill |
| 5 | Gameplay Silhouette & Readability | **86.5** | ≥ 86.0 | Action clarity over raw realism |
| 6 | Architectural & Botanical Craft | **92.6** | ≥ 84.0 | *Yingzao Fashi* structure & natural flora |
| 7 | HUD Ergonomics & CinemaScope Framing | **100.0** | ≥ 88.0 | Low occlusion & clean theatrical matte |
| 8 | Temporal Stability & Zero Pop-In | **99.2** | ≥ 90.0 | Frame-0 readiness & lighting coherence |
| 9 | Efficiency-Weighted Pareto Index | **96.2** | ≥ 94.0 | Quality vs 60 Hz headroom & zero anomalies |

## 2. Per-Keyframe SOTA Critique Matrix

| Frame | Class | Depth | PBR | Grain | Light | Read | Craft | HUD | SOTA | Grade | Issues |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|:---:|---|
| `m66_00` | `TITLE_CARD` | 100 | 94 | 94 | 100 | 100 | 100 | 100 | **99.7** | **S** | **CLEAN** |
| `m66_01` | `CINEMA_3D` | 89 | 88 | 100 | 65 | 95 | 94 | 100 | **87.4** | **A** | **CLEAN** |
| `m66_02` | `CINEMA_3D` | 81 | 93 | 100 | 73 | 84 | 87 | 100 | **85.6** | **B** | **CLEAN** |
| `m66_03` | `CINEMA_3D` | 82 | 93 | 100 | 74 | 72 | 100 | 100 | **85.6** | **B** | WEAK_SILHOUETTE(72.1) |
| `m66_04` | `CINEMA_3D` | 84 | 95 | 100 | 61 | 77 | 95 | 100 | **84.2** | **B** | **CLEAN** |
| `m66_05` | `CINEMA_3D` | 81 | 96 | 100 | 78 | 74 | 99 | 100 | **86.8** | **B** | WEAK_SILHOUETTE(74.0) |
| `m66_06` | `CINEMA_3D` | 86 | 96 | 100 | 82 | 86 | 84 | 100 | **88.7** | **A** | **CLEAN** |
| `m66_07` | `CINEMA_3D` | 94 | 95 | 100 | 75 | 96 | 86 | 100 | **90.6** | **A** | **CLEAN** |
| `m66_08` | `CINEMA_3D` | 93 | 94 | 100 | 63 | 82 | 90 | 100 | **86.1** | **B** | **CLEAN** |
| `m66_09` | `CINEMA_3D` | 93 | 90 | 100 | 50 | 84 | 95 | 100 | **83.8** | **B** | **CLEAN** |
| `m66_10` | `CINEMA_3D` | 81 | 96 | 100 | 76 | 100 | 89 | 100 | **89.6** | **A** | **CLEAN** |
| `m66_11` | `CINEMA_3D` | 79 | 96 | 100 | 63 | 65 | 90 | 100 | **80.9** | **B** | WEAK_SILHOUETTE(65.5) |
| `m66_12` | `CINEMA_3D` | 91 | 95 | 100 | 64 | 89 | 88 | 100 | **87.3** | **A** | SHADOW_CRUSH(9.2%) |
| `m66_13` | `CINEMA_3D` | 84 | 94 | 100 | 70 | 81 | 90 | 100 | **85.5** | **B** | **CLEAN** |
| `m66_14` | `CINEMA_3D` | 88 | 91 | 100 | 76 | 99 | 96 | 100 | **90.7** | **A** | **CLEAN** |
| `m66_15` | `TITLE_CARD` | 100 | 94 | 94 | 100 | 100 | 100 | 100 | **99.9** | **S** | **CLEAN** |

## 3. Top Highest-ROI Remediation Queue (Impact ÷ Cost)

1. **[ROI 27.5]** `m66_12`: Lift ambient sky-bounce fill (9.2% crushed blacks)
2. **[ROI 24.8]** `m66_11`: Boost central action figure-ground separation (readability=65.5)
3. **[ROI 14.8]** `m66_03`: Boost central action figure-ground separation (readability=72.1)
4. **[ROI 12.0]** `m66_05`: Boost central action figure-ground separation (readability=74.0)
