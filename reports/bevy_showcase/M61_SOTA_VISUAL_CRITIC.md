# SOTA-Frontier 8-Axis Visual Critic & 5-Axis Pareto Audit — M61 Songshan Shaolin, Voyages & Song Festivals

- **Frames Audited**: `16` (`E:\Documents\Dev\Jianghu\reports\raw\bevy_showcase\m61_frames`, `14` 3D World + `2` Modal UI)
- **Overall SOTA-Frontier Score**: **`89.8 / 100` (Grade `A`)** | `S/A` Frames: **`10 / 16`** | Flagged Issues: `11`
- **5-Axis Pareto Track Telemetry**: `720` frames, `0` anomalies, `7` regions, peak elevation `36.0 m`, mean GPU `55.2 fps`, Frame-0 flat delta `+0.0%`

## 1. Eight-Axis SOTA Visual Scorecard

| # | Frontier Visual Axis | Score | Target | Pareto Role |
|---|---|---:|---:|---|
| 1 | Depth & Atmospheric Perspective | **89.4** | ≥ 84.0 | Grandeur & spatial scale |
| 2 | Multi-Scale PBR Material Coherence | **86.2** | ≥ 86.0 | Tactile photorealism without noise |
| 3 | Filmic Lighting & Chiaroscuro | **79.7** | ≥ 84.0 | AgX dynamic range & sky-bounce fill |
| 4 | Gameplay Silhouette & Readability | **81.5** | ≥ 86.0 | Action clarity over raw realism |
| 5 | Architectural & Botanical Craft | **96.5** | ≥ 84.0 | *Yingzao Fashi* structure & natural flora |
| 6 | HUD Ergonomics & UX Balance | **99.7** | ≥ 88.0 | Low occlusion & clean modal readability |
| 7 | Temporal Stability & Zero Pop-In | **100.0** | ≥ 90.0 | Frame-0 readiness & lighting coherence |
| 8 | Efficiency-Weighted Pareto Index | **98.0** | ≥ 94.0 | Quality vs 60 Hz headroom & zero anomalies |

## 2. Per-Keyframe SOTA Critique Matrix

| Frame | Class | Depth | PBR | Light | Read | Craft | HUD | SOTA | Grade | Issues |
|---|---|---:|---:|---:|---:|---:|---:|---:|:---:|---|
| `m61_00` | `3D_WORLD` | 86 | 94 | 91 | 100 | 84 | 100 | **92.4** | **A** | **CLEAN** |
| `m61_01` | `3D_WORLD` | 89 | 95 | 85 | 75 | 84 | 100 | **87.5** | **A** | WEAK_SILHOUETTE(75.0) |
| `m61_02` | `3D_WORLD` | 93 | 90 | 84 | 94 | 99 | 100 | **92.6** | **A** | **CLEAN** |
| `m61_03` | `3D_WORLD` | 98 | 69 | 80 | 70 | 100 | 100 | **83.7** | **B** | FLAT_SURFACE(32.9%), WEAK_SILHOUETTE(69.6) |
| `m61_04` | `3D_WORLD` | 81 | 95 | 66 | 63 | 96 | 100 | **82.1** | **B** | WEAK_SILHOUETTE(63.4) |
| `m61_05` | `3D_WORLD` | 78 | 93 | 81 | 71 | 100 | 100 | **85.8** | **B** | WEAK_SILHOUETTE(70.9) |
| `m61_06` | `3D_WORLD` | 81 | 93 | 83 | 73 | 100 | 100 | **87.0** | **A** | WEAK_SILHOUETTE(73.0) |
| `m61_07` | `3D_WORLD` | 100 | 93 | 79 | 95 | 100 | 100 | **93.6** | **S** | **CLEAN** |
| `m61_08` | `3D_WORLD` | 79 | 91 | 58 | 70 | 100 | 100 | **81.3** | **B** | WEAK_SILHOUETTE(70.3) |
| `m61_09` | `3D_WORLD` | 90 | 87 | 85 | 83 | 100 | 100 | **89.6** | **A** | **CLEAN** |
| `m61_10` | `3D_WORLD` | 89 | 93 | 77 | 99 | 87 | 100 | **90.4** | **A** | **CLEAN** |
| `m61_11` | `3D_WORLD` | 83 | 91 | 86 | 87 | 98 | 100 | **89.8** | **A** | **CLEAN** |
| `m61_12` | `3D_WORLD` | 92 | 59 | 91 | 77 | 100 | 100 | **83.8** | **B** | FLAT_SURFACE(40.5%) |
| `m61_13` | `3D_WORLD` | 93 | 67 | 74 | 70 | 98 | 100 | **81.3** | **B** | FLAT_SURFACE(33.9%), WEAK_SILHOUETTE(70.2) |
| `m61_14` | `MODAL_UI` | 99 | 95 | 66 | 95 | 97 | 99 | **91.1** | **A** | **CLEAN** |
| `m61_15` | `MODAL_UI` | 99 | 76 | 89 | 81 | 100 | 97 | **87.9** | **A** | UI_FLAT_PANEL(45.3%) |

## 3. Top Highest-ROI Remediation Queue (Impact ÷ Cost)

1. **[ROI 56.6]** `m61_12`: Break up flat ground/wall surface (40.5% flat tiles) via PBR decals, micro-foliage, or tighter framing
2. **[ROI 47.5]** `m61_13`: Break up flat ground/wall surface (33.9% flat tiles) via PBR decals, micro-foliage, or tighter framing
3. **[ROI 46.0]** `m61_03`: Break up flat ground/wall surface (32.9% flat tiles) via PBR decals, micro-foliage, or tighter framing
4. **[ROI 40.8]** `m61_15`: Increase woven silk/parchment backdrop grain in modal UI (45.3% flat tiles)
5. **[ROI 27.9]** `m61_04`: Boost central action figure-ground separation (readability=63.4)
