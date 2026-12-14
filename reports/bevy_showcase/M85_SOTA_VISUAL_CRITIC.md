# SOTA-Frontier 9-Axis Visual Critic & 5-Axis Pareto Audit — M85 v11/v12 Song Biomechanics + 8 Bone-Socketed Hand Props + Backlit Foliage + u32 PCG Parity + AR7 64/64

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m85_frames`: `14` 3D World [`15` 2.39:1 CinemaScope], `0` Modal UI, `2` Title Cards)
- **Overall SOTA-Frontier Score**: **`92.8 / 100` (Grade `A`)** | `S/A` Frames: **`15 / 16`** | Non-Silhouette Interior Grain (M3): **`100.0 / 100`** | Flagged Issues: `1`
- **5-Axis Pareto Track Telemetry**: `900` frames, `0` anomalies, `8` regions, peak elevation `18.5 m`, mean GPU `19.7 fps`, Frame-0 flat delta `+2.9%`
- **M63 V6 Video Bitrate Gate (`ffprobe`)**: `1920x1080 @ 30.0 fps` `h264`, **`28.25 Mbps`** (102.23 MB, 30.0 s), audio `aac 324 kbps` — **PASS**

## 1. Nine-Axis SOTA Visual Scorecard

| # | Frontier Visual Axis | Score | Target | Pareto Role |
|---|---|---:|---:|---|
| 1 | Depth & Atmospheric Perspective | **90.0** | ≥ 84.0 | Grandeur & spatial scale |
| 2 | Multi-Scale PBR Material Coherence | **94.3** | ≥ 86.0 | Tactile photorealism without noise |
| 3 | Non-Silhouette Interior Grain (M3) | **100.0** | ≥ 80.0 | Anti-clay interior surface texture (Sobel < 26) |
| 4 | Filmic Lighting & Chiaroscuro | **84.2** | ≥ 84.0 | AgX dynamic range & sky-bounce fill |
| 5 | Gameplay Silhouette & Readability | **92.1** | ≥ 86.0 | Action clarity over raw realism |
| 6 | Architectural & Botanical Craft | **95.9** | ≥ 84.0 | *Yingzao Fashi* structure & natural flora |
| 7 | HUD Ergonomics & CinemaScope Framing | **100.0** | ≥ 88.0 | Low occlusion & clean theatrical matte |
| 8 | Temporal Stability & Zero Pop-In | **93.6** | ≥ 90.0 | Frame-0 readiness & lighting coherence |
| 9 | Efficiency-Weighted Pareto Index | **96.0** | ≥ 94.0 | Quality vs 60 Hz headroom & zero anomalies |

## 2. Per-Keyframe SOTA Critique Matrix

| Frame | Class | Depth | PBR | Grain | Light | Read | Craft | HUD | SOTA | Grade | Issues |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|:---:|---|
| `m85_00` | `TITLE_CARD` | 100 | 94 | 94 | 100 | 100 | 100 | 100 | **99.9** | **S** | **CLEAN** |
| `m85_01` | `CINEMA_3D` | 84 | 95 | 100 | 91 | 90 | 96 | 100 | **92.1** | **A** | **CLEAN** |
| `m85_02` | `CINEMA_3D` | 81 | 95 | 100 | 86 | 64 | 92 | 100 | **85.5** | **B** | WEAK_SILHOUETTE(64.3) |
| `m85_03` | `CINEMA_3D` | 91 | 96 | 100 | 92 | 94 | 95 | 100 | **94.2** | **S** | **CLEAN** |
| `m85_04` | `CINEMA_3D` | 81 | 92 | 100 | 77 | 98 | 96 | 100 | **89.8** | **A** | **CLEAN** |
| `m85_05` | `CINEMA_3D` | 91 | 95 | 100 | 78 | 93 | 96 | 100 | **91.6** | **A** | **CLEAN** |
| `m85_06` | `CINEMA_3D` | 99 | 95 | 100 | 87 | 90 | 93 | 100 | **93.6** | **S** | **CLEAN** |
| `m85_07` | `CINEMA_3D` | 86 | 95 | 100 | 78 | 89 | 94 | 100 | **89.6** | **A** | **CLEAN** |
| `m85_08` | `CINEMA_3D` | 93 | 96 | 100 | 88 | 85 | 95 | 100 | **92.1** | **A** | **CLEAN** |
| `m85_09` | `CINEMA_3D` | 94 | 95 | 100 | 77 | 96 | 100 | 100 | **93.0** | **S** | **CLEAN** |
| `m85_10` | `CINEMA_3D` | 96 | 95 | 100 | 82 | 92 | 99 | 100 | **93.3** | **S** | **CLEAN** |
| `m85_11` | `CINEMA_3D` | 93 | 95 | 100 | 67 | 88 | 98 | 100 | **89.2** | **A** | **CLEAN** |
| `m85_12` | `CINEMA_3D` | 90 | 96 | 100 | 80 | 97 | 91 | 100 | **91.9** | **A** | **CLEAN** |
| `m85_13` | `CINEMA_3D` | 76 | 94 | 100 | 81 | 98 | 92 | 100 | **89.4** | **A** | **CLEAN** |
| `m85_14` | `3D_WORLD` | 86 | 88 | 100 | 82 | 99 | 98 | 100 | **91.1** | **A** | **CLEAN** |
| `m85_15` | `TITLE_CARD` | 100 | 94 | 94 | 100 | 100 | 100 | 100 | **99.9** | **S** | **CLEAN** |

## 3. Top Highest-ROI Remediation Queue (Impact ÷ Cost)

1. **[ROI 26.5]** `m85_02`: Boost central action figure-ground separation (readability=64.3)
