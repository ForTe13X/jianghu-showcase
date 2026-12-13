# SOTA-Frontier 9-Axis Visual Critic & 5-Axis Pareto Audit — M69 Big Regional Expansion Wave 1 (Linan West Lake + Chengdu Brocade + Dunhuang Mogao)

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m69_frames`: `13` 3D World [`14` 2.39:1 CinemaScope], `1` Modal UI, `2` Title Cards)
- **Overall SOTA-Frontier Score**: **`87.3 / 100` (Grade `A`)** | `S/A` Frames: **`5 / 16`** | Non-Silhouette Interior Grain (M3): **`100.0 / 100`** | Flagged Issues: `7`
- **5-Axis Pareto Track Telemetry**: `900` frames, `0` anomalies, `3` regions, peak elevation `6.4 m`, mean GPU `28.8 fps`, Frame-0 flat delta `+4.8%`
- **M63 V6 Video Bitrate Gate (`ffprobe`)**: `1920x1080 @ 30.0 fps` `h264`, **`21.17 Mbps`** (76.87 MB, 30.0 s), audio `aac 321 kbps` — **PASS**

## 1. Nine-Axis SOTA Visual Scorecard

| # | Frontier Visual Axis | Score | Target | Pareto Role |
|---|---|---:|---:|---|
| 1 | Depth & Atmospheric Perspective | **91.5** | ≥ 84.0 | Grandeur & spatial scale |
| 2 | Multi-Scale PBR Material Coherence | **85.1** | ≥ 86.0 | Tactile photorealism without noise |
| 3 | Non-Silhouette Interior Grain (M3) | **100.0** | ≥ 80.0 | Anti-clay interior surface texture (Sobel < 26) |
| 4 | Filmic Lighting & Chiaroscuro | **66.0** | ≥ 84.0 | AgX dynamic range & sky-bounce fill |
| 5 | Gameplay Silhouette & Readability | **87.5** | ≥ 86.0 | Action clarity over raw realism |
| 6 | Architectural & Botanical Craft | **92.5** | ≥ 84.0 | *Yingzao Fashi* structure & natural flora |
| 7 | HUD Ergonomics & CinemaScope Framing | **99.9** | ≥ 88.0 | Low occlusion & clean theatrical matte |
| 8 | Temporal Stability & Zero Pop-In | **89.5** | ≥ 90.0 | Frame-0 readiness & lighting coherence |
| 9 | Efficiency-Weighted Pareto Index | **96.9** | ≥ 94.0 | Quality vs 60 Hz headroom & zero anomalies |

## 2. Per-Keyframe SOTA Critique Matrix

| Frame | Class | Depth | PBR | Grain | Light | Read | Craft | HUD | SOTA | Grade | Issues |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|:---:|---|
| `m69_00` | `TITLE_CARD` | 99 | 94 | 94 | 100 | 100 | 99 | 100 | **99.7** | **S** | **CLEAN** |
| `m69_01` | `CINEMA_3D` | 88 | 93 | 100 | 72 | 87 | 91 | 100 | **87.7** | **A** | **CLEAN** |
| `m69_02` | `CINEMA_3D` | 87 | 80 | 100 | 68 | 82 | 93 | 100 | **83.3** | **B** | NEON_OVERSAT(3.13%) |
| `m69_03` | `CINEMA_3D` | 89 | 90 | 100 | 59 | 89 | 94 | 100 | **85.6** | **B** | **CLEAN** |
| `m69_04` | `CINEMA_3D` | 86 | 90 | 100 | 64 | 94 | 89 | 100 | **86.4** | **B** | **CLEAN** |
| `m69_05` | `CINEMA_3D` | 92 | 90 | 100 | 56 | 89 | 92 | 100 | **85.3** | **B** | **CLEAN** |
| `m69_06` | `CINEMA_3D` | 92 | 93 | 100 | 60 | 77 | 100 | 100 | **85.6** | **B** | **CLEAN** |
| `m69_07` | `CINEMA_3D` | 97 | 95 | 100 | 54 | 95 | 93 | 100 | **88.3** | **A** | SHADOW_CRUSH(8.2%) |
| `m69_08` | `CINEMA_3D` | 78 | 93 | 100 | 61 | 87 | 90 | 100 | **84.0** | **B** | **CLEAN** |
| `m69_09` | `CINEMA_3D` | 86 | 45 | 100 | 39 | 85 | 91 | 100 | **70.6** | **C** | NEON_OVERSAT(10.44%), SHADOW_CRUSH(13.0%) |
| `m69_10` | `CINEMA_3D` | 100 | 69 | 100 | 57 | 76 | 87 | 100 | **79.2** | **C** | NEON_OVERSAT(5.58%) |
| `m69_11` | `CINEMA_3D` | 99 | 82 | 100 | 54 | 79 | 83 | 100 | **81.4** | **B** | NEON_OVERSAT(2.75%) |
| `m69_12` | `CINEMA_3D` | 91 | 63 | 100 | 58 | 87 | 81 | 100 | **77.9** | **C** | NEON_OVERSAT(6.79%) |
| `m69_13` | `MODAL_UI` | 96 | 98 | 90 | 89 | 86 | 98 | 99 | **93.6** | **S** | **CLEAN** |
| `m69_14` | `3D_WORLD` | 83 | 91 | 100 | 64 | 86 | 99 | 100 | **85.7** | **B** | **CLEAN** |
| `m69_15` | `TITLE_CARD` | 99 | 94 | 94 | 100 | 100 | 99 | 100 | **99.6** | **S** | **CLEAN** |

## 3. Top Highest-ROI Remediation Queue (Impact ÷ Cost)

1. **[ROI 125.3]** `m69_09`: Desaturate non-physical neon highlights (10.44%) into Song mineral palette
2. **[ROI 81.4]** `m69_12`: Desaturate non-physical neon highlights (6.79%) into Song mineral palette
3. **[ROI 66.9]** `m69_10`: Desaturate non-physical neon highlights (5.58%) into Song mineral palette
4. **[ROI 39.0]** `m69_09`: Lift ambient sky-bounce fill (13.0% crushed blacks)
5. **[ROI 37.6]** `m69_02`: Desaturate non-physical neon highlights (3.13%) into Song mineral palette
