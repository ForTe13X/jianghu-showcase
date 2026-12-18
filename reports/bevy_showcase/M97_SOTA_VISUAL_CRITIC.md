# SOTA-Frontier 9-Axis Visual Critic & 5-Axis Pareto Audit — M97 Dual View-Mode (Project Zomboid ISO Play vs ArchViz Dev [F10]) + Report-70 Gap-Aware Ledger

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m97_frames`: `13` 3D World [`12` 2.39:1 CinemaScope], `1` Modal UI, `2` Title Cards)
- **Overall SOTA-Frontier Score**: **`93.7 / 100` (Grade `S`)** | **Report-70 Tail-Risk SOTA (`0.20*p50+0.45*p90w+0.35*p95w`)**: **`89.5 / 100`** (`p50=92.8`, `p90w=88.9`, `p95w=88.2`, `min=86.6`, `mean-p95w=4.5`)
- **Frame Grades & Grain**: `S/A` Frames: **`15 / 16`** | Non-Silhouette Interior Grain (M3): **`100.0 / 100`** | Flagged Issues: `0`
- **5-Axis Pareto Track Telemetry**: `900` frames, `0` anomalies, `8` regions, peak elevation `18.5 m`, mean GPU `12.6 fps`, Frame-0 flat delta `+0.2%`
- **M63 V6 Video Bitrate Gate (`ffprobe`)**: `1920x1080 @ 30.0 fps` `h264`, **`23.48 Mbps`** (85.15 MB, 30.0 s), audio `aac 319 kbps` — **PASS**

## 1. Nine-Axis SOTA Visual Scorecard

| # | Frontier Visual Axis | Score | Target | Pareto Role |
|---|---|---:|---:|---|
| 1 | Depth & Atmospheric Perspective | **92.0** | ≥ 84.0 | Grandeur & spatial scale |
| 2 | Multi-Scale PBR Material Coherence | **94.4** | ≥ 86.0 | Tactile photorealism without noise |
| 3 | Non-Silhouette Interior Grain (M3) | **100.0** | ≥ 80.0 | Anti-clay interior surface texture (Sobel < 26) |
| 4 | Filmic Lighting & Chiaroscuro | **84.5** | ≥ 84.0 | AgX dynamic range & sky-bounce fill |
| 5 | Gameplay Silhouette & Readability | **91.7** | ≥ 86.0 | Action clarity over raw realism |
| 6 | Architectural & Botanical Craft | **96.6** | ≥ 84.0 | *Yingzao Fashi* structure & natural flora |
| 7 | HUD Ergonomics & CinemaScope Framing | **99.7** | ≥ 88.0 | Low occlusion & clean theatrical matte |
| 8 | Temporal Stability & Zero Pop-In | **99.5** | ≥ 90.0 | Frame-0 readiness & lighting coherence |
| 9 | Efficiency-Weighted Pareto Index | **96.0** | ≥ 94.0 | Quality vs 60 Hz headroom & zero anomalies |

## 2. Per-Keyframe SOTA Critique Matrix

| Frame | Class | Depth | PBR | Grain | Light | Read | Craft | HUD | SOTA | Grade | Issues |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|:---:|---|
| `m97_00` | `TITLE_CARD` | 99 | 94 | 94 | 100 | 100 | 99 | 100 | **99.6** | **S** | **CLEAN** |
| `m97_01` | `3D_WORLD` | 82 | 95 | 100 | 86 | 83 | 90 | 100 | **88.8** | **A** | **CLEAN** |
| `m97_02` | `3D_WORLD` | 83 | 92 | 100 | 80 | 76 | 97 | 100 | **86.6** | **B** | **CLEAN** |
| `m97_03` | `CINEMA_3D` | 91 | 93 | 100 | 86 | 100 | 100 | 100 | **94.4** | **S** | **CLEAN** |
| `m97_04` | `MODAL_UI` | 98 | 94 | 90 | 92 | 100 | 100 | 96 | **96.5** | **S** | **CLEAN** |
| `m97_05` | `CINEMA_3D` | 91 | 96 | 100 | 88 | 97 | 96 | 100 | **94.1** | **S** | **CLEAN** |
| `m97_06` | `CINEMA_3D` | 93 | 95 | 100 | 85 | 94 | 96 | 100 | **93.3** | **S** | **CLEAN** |
| `m97_07` | `CINEMA_3D` | 90 | 95 | 100 | 81 | 87 | 96 | 100 | **90.8** | **A** | **CLEAN** |
| `m97_08` | `CINEMA_3D` | 93 | 95 | 100 | 82 | 85 | 95 | 100 | **91.0** | **A** | **CLEAN** |
| `m97_09` | `CINEMA_3D` | 95 | 95 | 100 | 73 | 96 | 100 | 100 | **92.4** | **A** | **CLEAN** |
| `m97_10` | `CINEMA_3D` | 93 | 95 | 100 | 87 | 94 | 98 | 100 | **94.0** | **S** | **CLEAN** |
| `m97_11` | `CINEMA_3D` | 93 | 95 | 100 | 70 | 89 | 98 | 100 | **89.9** | **A** | **CLEAN** |
| `m97_12` | `CINEMA_3D` | 90 | 96 | 100 | 85 | 95 | 97 | 100 | **93.3** | **S** | **CLEAN** |
| `m97_13` | `CINEMA_3D` | 90 | 94 | 100 | 77 | 85 | 94 | 100 | **89.1** | **A** | **CLEAN** |
| `m97_14` | `3D_WORLD` | 92 | 93 | 100 | 80 | 85 | 91 | 100 | **89.4** | **A** | **CLEAN** |
| `m97_15` | `TITLE_CARD` | 99 | 94 | 94 | 100 | 100 | 99 | 100 | **99.6** | **S** | **CLEAN** |

## 3. Top Highest-ROI Remediation Queue (Impact ÷ Cost)

- **Zero critical visual defects** — all frames sit cleanly on the 5-axis Pareto frontier!
