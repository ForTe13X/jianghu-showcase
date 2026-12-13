# SOTA-Frontier 9-Axis Visual Critic & 5-Axis Pareto Audit — M71 Wave 3 Capstone (Guangzhou Fanfang + Mount Tai 21/21 + Dynamic <=3 GPU Streaming)

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m71_frames`: `13` 3D World [`14` 2.39:1 CinemaScope], `1` Modal UI, `2` Title Cards)
- **Overall SOTA-Frontier Score**: **`91.7 / 100` (Grade `A`)** | `S/A` Frames: **`14 / 16`** | Non-Silhouette Interior Grain (M3): **`100.0 / 100`** | Flagged Issues: `3`
- **5-Axis Pareto Track Telemetry**: `900` frames, `0` anomalies, `5` regions, peak elevation `18.5 m`, mean GPU `36.9 fps`, Frame-0 flat delta `+0.0%`
- **M63 V6 Video Bitrate Gate (`ffprobe`)**: `1920x1080 @ 30.0 fps` `h264`, **`22.68 Mbps`** (82.30 MB, 30.0 s), audio `aac 321 kbps` — **PASS**

## 1. Nine-Axis SOTA Visual Scorecard

| # | Frontier Visual Axis | Score | Target | Pareto Role |
|---|---|---:|---:|---|
| 1 | Depth & Atmospheric Perspective | **91.3** | ≥ 84.0 | Grandeur & spatial scale |
| 2 | Multi-Scale PBR Material Coherence | **93.7** | ≥ 86.0 | Tactile photorealism without noise |
| 3 | Non-Silhouette Interior Grain (M3) | **100.0** | ≥ 80.0 | Anti-clay interior surface texture (Sobel < 26) |
| 4 | Filmic Lighting & Chiaroscuro | **69.1** | ≥ 84.0 | AgX dynamic range & sky-bounce fill |
| 5 | Gameplay Silhouette & Readability | **93.9** | ≥ 86.0 | Action clarity over raw realism |
| 6 | Architectural & Botanical Craft | **96.2** | ≥ 84.0 | *Yingzao Fashi* structure & natural flora |
| 7 | HUD Ergonomics & CinemaScope Framing | **99.9** | ≥ 88.0 | Low occlusion & clean theatrical matte |
| 8 | Temporal Stability & Zero Pop-In | **100.0** | ≥ 90.0 | Frame-0 readiness & lighting coherence |
| 9 | Efficiency-Weighted Pareto Index | **97.7** | ≥ 94.0 | Quality vs 60 Hz headroom & zero anomalies |

## 2. Per-Keyframe SOTA Critique Matrix

| Frame | Class | Depth | PBR | Grain | Light | Read | Craft | HUD | SOTA | Grade | Issues |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|:---:|---|
| `m71_00` | `TITLE_CARD` | 100 | 94 | 94 | 100 | 100 | 100 | 100 | **99.7** | **S** | **CLEAN** |
| `m71_01` | `CINEMA_3D` | 94 | 94 | 100 | 63 | 86 | 98 | 100 | **88.2** | **A** | **CLEAN** |
| `m71_02` | `CINEMA_3D` | 93 | 95 | 100 | 61 | 94 | 97 | 100 | **89.1** | **A** | **CLEAN** |
| `m71_03` | `CINEMA_3D` | 93 | 90 | 100 | 45 | 86 | 100 | 100 | **84.0** | **B** | SHADOW_CRUSH(10.0%) |
| `m71_04` | `CINEMA_3D` | 80 | 93 | 100 | 66 | 95 | 95 | 100 | **87.1** | **A** | **CLEAN** |
| `m71_05` | `CINEMA_3D` | 88 | 95 | 100 | 58 | 100 | 98 | 100 | **88.7** | **A** | SHADOW_CRUSH(7.9%) |
| `m71_06` | `CINEMA_3D` | 92 | 88 | 100 | 68 | 96 | 96 | 100 | **88.8** | **A** | **CLEAN** |
| `m71_07` | `CINEMA_3D` | 94 | 95 | 100 | 52 | 83 | 93 | 100 | **85.1** | **B** | SHADOW_CRUSH(7.9%) |
| `m71_08` | `CINEMA_3D` | 90 | 93 | 100 | 62 | 100 | 85 | 100 | **87.8** | **A** | **CLEAN** |
| `m71_09` | `CINEMA_3D` | 89 | 94 | 100 | 67 | 90 | 95 | 100 | **88.2** | **A** | **CLEAN** |
| `m71_10` | `CINEMA_3D` | 91 | 91 | 100 | 71 | 84 | 93 | 100 | **87.4** | **A** | **CLEAN** |
| `m71_11` | `CINEMA_3D` | 91 | 95 | 100 | 67 | 100 | 96 | 100 | **90.9** | **A** | **CLEAN** |
| `m71_12` | `CINEMA_3D` | 85 | 94 | 100 | 68 | 99 | 98 | 100 | **89.7** | **A** | **CLEAN** |
| `m71_13` | `MODAL_UI` | 99 | 98 | 90 | 97 | 91 | 98 | 98 | **96.3** | **S** | **CLEAN** |
| `m71_14` | `3D_WORLD` | 85 | 95 | 100 | 60 | 100 | 100 | 100 | **88.9** | **A** | **CLEAN** |
| `m71_15` | `TITLE_CARD` | 99 | 94 | 94 | 100 | 100 | 99 | 100 | **99.5** | **S** | **CLEAN** |

## 3. Top Highest-ROI Remediation Queue (Impact ÷ Cost)

1. **[ROI 30.1]** `m71_03`: Lift ambient sky-bounce fill (10.0% crushed blacks)
2. **[ROI 23.8]** `m71_05`: Lift ambient sky-bounce fill (7.9% crushed blacks)
3. **[ROI 23.8]** `m71_07`: Lift ambient sky-bounce fill (7.9% crushed blacks)
