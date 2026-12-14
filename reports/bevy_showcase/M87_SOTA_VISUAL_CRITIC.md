# SOTA-Frontier 9-Axis Visual Critic & 5-Axis Pareto Audit — M87 AFTERLIGHT 5-Bounce 6-Lobe Interior GI + Jimenez IGN Volumetric Shafts + 2K Weathered PBR + AR7 66/66

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m87_frames`: `14` 3D World [`15` 2.39:1 CinemaScope], `0` Modal UI, `2` Title Cards)
- **Overall SOTA-Frontier Score**: **`92.5 / 100` (Grade `A`)** | `S/A` Frames: **`15 / 16`** | Non-Silhouette Interior Grain (M3): **`100.0 / 100`** | Flagged Issues: `1`
- **5-Axis Pareto Track Telemetry**: `900` frames, `0` anomalies, `8` regions, peak elevation `18.5 m`, mean GPU `25.1 fps`, Frame-0 flat delta `+2.4%`
- **M63 V6 Video Bitrate Gate (`ffprobe`)**: `1920x1080 @ 30.0 fps` `h264`, **`26.82 Mbps`** (97.12 MB, 30.0 s), audio `aac 323 kbps` — **PASS**

## 1. Nine-Axis SOTA Visual Scorecard

| # | Frontier Visual Axis | Score | Target | Pareto Role |
|---|---|---:|---:|---|
| 1 | Depth & Atmospheric Perspective | **89.6** | ≥ 84.0 | Grandeur & spatial scale |
| 2 | Multi-Scale PBR Material Coherence | **93.3** | ≥ 86.0 | Tactile photorealism without noise |
| 3 | Non-Silhouette Interior Grain (M3) | **100.0** | ≥ 80.0 | Anti-clay interior surface texture (Sobel < 26) |
| 4 | Filmic Lighting & Chiaroscuro | **83.5** | ≥ 84.0 | AgX dynamic range & sky-bounce fill |
| 5 | Gameplay Silhouette & Readability | **91.2** | ≥ 86.0 | Action clarity over raw realism |
| 6 | Architectural & Botanical Craft | **96.4** | ≥ 84.0 | *Yingzao Fashi* structure & natural flora |
| 7 | HUD Ergonomics & CinemaScope Framing | **100.0** | ≥ 88.0 | Low occlusion & clean theatrical matte |
| 8 | Temporal Stability & Zero Pop-In | **94.7** | ≥ 90.0 | Frame-0 readiness & lighting coherence |
| 9 | Efficiency-Weighted Pareto Index | **96.5** | ≥ 94.0 | Quality vs 60 Hz headroom & zero anomalies |

## 2. Per-Keyframe SOTA Critique Matrix

| Frame | Class | Depth | PBR | Grain | Light | Read | Craft | HUD | SOTA | Grade | Issues |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|:---:|---|
| `m87_00` | `TITLE_CARD` | 100 | 94 | 94 | 100 | 100 | 100 | 100 | **99.7** | **S** | **CLEAN** |
| `m87_01` | `CINEMA_3D` | 78 | 89 | 100 | 87 | 89 | 97 | 100 | **89.0** | **A** | **CLEAN** |
| `m87_02` | `CINEMA_3D` | 83 | 88 | 100 | 70 | 64 | 95 | 100 | **81.7** | **B** | WEAK_SILHOUETTE(64.1) |
| `m87_03` | `CINEMA_3D` | 91 | 95 | 100 | 91 | 90 | 98 | 100 | **93.4** | **S** | **CLEAN** |
| `m87_04` | `CINEMA_3D` | 88 | 89 | 100 | 82 | 89 | 100 | 100 | **90.2** | **A** | **CLEAN** |
| `m87_05` | `CINEMA_3D` | 91 | 95 | 100 | 78 | 93 | 96 | 100 | **91.6** | **A** | **CLEAN** |
| `m87_06` | `CINEMA_3D` | 91 | 95 | 100 | 91 | 92 | 93 | 100 | **93.3** | **S** | **CLEAN** |
| `m87_07` | `CINEMA_3D` | 89 | 95 | 100 | 78 | 89 | 93 | 100 | **90.0** | **A** | **CLEAN** |
| `m87_08` | `CINEMA_3D` | 93 | 96 | 100 | 88 | 89 | 95 | 100 | **92.8** | **A** | **CLEAN** |
| `m87_09` | `CINEMA_3D` | 94 | 95 | 100 | 77 | 96 | 100 | 100 | **93.0** | **A** | **CLEAN** |
| `m87_10` | `CINEMA_3D` | 96 | 95 | 100 | 83 | 93 | 98 | 100 | **93.7** | **S** | **CLEAN** |
| `m87_11` | `CINEMA_3D` | 89 | 95 | 100 | 68 | 83 | 97 | 100 | **87.8** | **A** | **CLEAN** |
| `m87_12` | `CINEMA_3D` | 91 | 96 | 100 | 81 | 95 | 91 | 100 | **91.8** | **A** | **CLEAN** |
| `m87_13` | `CINEMA_3D` | 76 | 94 | 100 | 81 | 98 | 92 | 100 | **89.4** | **A** | **CLEAN** |
| `m87_14` | `3D_WORLD` | 86 | 88 | 100 | 82 | 99 | 98 | 100 | **91.1** | **A** | **CLEAN** |
| `m87_15` | `TITLE_CARD` | 99 | 94 | 94 | 100 | 100 | 99 | 100 | **99.5** | **S** | **CLEAN** |

## 3. Top Highest-ROI Remediation Queue (Impact ÷ Cost)

1. **[ROI 26.9]** `m87_02`: Boost central action figure-ground separation (readability=64.1)
