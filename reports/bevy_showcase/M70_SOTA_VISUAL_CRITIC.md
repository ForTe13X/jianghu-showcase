# SOTA-Frontier 9-Axis Visual Critic & 5-Axis Pareto Audit — M70 Big Regional Expansion Wave 2 (Luoyang Longmen + Yangzhou 24-Bridge + Yanyun Pass)

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m70_frames`: `13` 3D World [`14` 2.39:1 CinemaScope], `1` Modal UI, `2` Title Cards)
- **Overall SOTA-Frontier Score**: **`89.5 / 100` (Grade `A`)** | `S/A` Frames: **`14 / 16`** | Non-Silhouette Interior Grain (M3): **`100.0 / 100`** | Flagged Issues: `3`
- **5-Axis Pareto Track Telemetry**: `900` frames, `0` anomalies, `3` regions, peak elevation `9.8 m`, mean GPU `41.0 fps`, Frame-0 flat delta `+11.6%`
- **M63 V6 Video Bitrate Gate (`ffprobe`)**: `1920x1080 @ 30.0 fps` `h264`, **`21.99 Mbps`** (79.82 MB, 30.0 s), audio `aac 321 kbps` — **PASS**

## 1. Nine-Axis SOTA Visual Scorecard

| # | Frontier Visual Axis | Score | Target | Pareto Role |
|---|---|---:|---:|---|
| 1 | Depth & Atmospheric Perspective | **91.9** | ≥ 84.0 | Grandeur & spatial scale |
| 2 | Multi-Scale PBR Material Coherence | **94.5** | ≥ 86.0 | Tactile photorealism without noise |
| 3 | Non-Silhouette Interior Grain (M3) | **100.0** | ≥ 80.0 | Anti-clay interior surface texture (Sobel < 26) |
| 4 | Filmic Lighting & Chiaroscuro | **69.3** | ≥ 84.0 | AgX dynamic range & sky-bounce fill |
| 5 | Gameplay Silhouette & Readability | **95.3** | ≥ 86.0 | Action clarity over raw realism |
| 6 | Architectural & Botanical Craft | **94.4** | ≥ 84.0 | *Yingzao Fashi* structure & natural flora |
| 7 | HUD Ergonomics & CinemaScope Framing | **99.9** | ≥ 88.0 | Low occlusion & clean theatrical matte |
| 8 | Temporal Stability & Zero Pop-In | **74.4** | ≥ 90.0 | Frame-0 readiness & lighting coherence |
| 9 | Efficiency-Weighted Pareto Index | **98.0** | ≥ 94.0 | Quality vs 60 Hz headroom & zero anomalies |

## 2. Per-Keyframe SOTA Critique Matrix

| Frame | Class | Depth | PBR | Grain | Light | Read | Craft | HUD | SOTA | Grade | Issues |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|:---:|---|
| `m70_00` | `TITLE_CARD` | 100 | 94 | 94 | 100 | 100 | 100 | 100 | **99.7** | **S** | **CLEAN** |
| `m70_01` | `CINEMA_3D` | 91 | 91 | 100 | 71 | 84 | 93 | 100 | **87.5** | **A** | **CLEAN** |
| `m70_02` | `CINEMA_3D` | 90 | 94 | 100 | 34 | 95 | 95 | 100 | **83.4** | **B** | SHADOW_CRUSH(17.3%) |
| `m70_03` | `CINEMA_3D` | 89 | 94 | 100 | 62 | 100 | 86 | 100 | **87.9** | **A** | **CLEAN** |
| `m70_04` | `CINEMA_3D` | 85 | 94 | 100 | 62 | 99 | 88 | 100 | **87.3** | **A** | **CLEAN** |
| `m70_05` | `CINEMA_3D` | 89 | 95 | 100 | 68 | 100 | 97 | 100 | **90.7** | **A** | **CLEAN** |
| `m70_06` | `CINEMA_3D` | 88 | 95 | 100 | 51 | 94 | 99 | 100 | **86.6** | **B** | SHADOW_CRUSH(11.0%) |
| `m70_07` | `CINEMA_3D` | 93 | 94 | 100 | 69 | 90 | 93 | 100 | **89.0** | **A** | **CLEAN** |
| `m70_08` | `CINEMA_3D` | 93 | 95 | 100 | 64 | 100 | 91 | 100 | **89.8** | **A** | **CLEAN** |
| `m70_09` | `CINEMA_3D` | 83 | 95 | 100 | 71 | 99 | 98 | 100 | **90.1** | **A** | **CLEAN** |
| `m70_10` | `CINEMA_3D` | 93 | 95 | 100 | 52 | 95 | 95 | 100 | **87.4** | **A** | SHADOW_CRUSH(13.9%) |
| `m70_11` | `CINEMA_3D` | 100 | 93 | 100 | 69 | 84 | 87 | 100 | **88.3** | **A** | **CLEAN** |
| `m70_12` | `CINEMA_3D` | 88 | 95 | 100 | 75 | 96 | 94 | 100 | **90.8** | **A** | **CLEAN** |
| `m70_13` | `MODAL_UI` | 97 | 98 | 90 | 90 | 90 | 99 | 99 | **95.0** | **S** | **CLEAN** |
| `m70_14` | `3D_WORLD` | 93 | 95 | 100 | 70 | 100 | 97 | 100 | **91.5** | **A** | **CLEAN** |
| `m70_15` | `TITLE_CARD` | 99 | 94 | 94 | 100 | 100 | 99 | 100 | **99.6** | **S** | **CLEAN** |

## 3. Top Highest-ROI Remediation Queue (Impact ÷ Cost)

1. **[ROI 52.0]** `m70_02`: Lift ambient sky-bounce fill (17.3% crushed blacks)
2. **[ROI 41.7]** `m70_10`: Lift ambient sky-bounce fill (13.9% crushed blacks)
3. **[ROI 33.1]** `m70_06`: Lift ambient sky-bounce fill (11.0% crushed blacks)
