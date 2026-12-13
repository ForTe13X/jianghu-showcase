#!/usr/bin/env python3
"""
M53: SOTA-Frontier 8-Axis Visual Critic & 5-Axis Pareto Balance Auditor for 行者江湖 (Jianghu).

Upgrades beyond single-scale Laplacian/flat-tile checks (`frame_review_qa.py`) by evaluating
captured 1080p gameplay frames across 8 cinematography, PBR, readability, and efficiency axes,
automatically distinguishing 3D World scenes from Modal UI overlays (`KeyC` / `KeyM`), and
generating an ROI-ranked remediation queue balancing:
  Frontier Visual Quality x Extreme Craft Perfection x Gameplay Constraints x UX x Efficiency.
"""

from __future__ import annotations

import argparse
import glob
import json
import math
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

import numpy as np
from PIL import Image


@dataclass
class CriticFrameResult:
    name: str
    scene_class: str  # "3D_WORLD" or "MODAL_UI"
    depth_grandeur: float
    pbr_coherence: float
    lighting_chiaroscuro: float
    gameplay_readability: float
    structural_botanical: float
    hud_ux_balance: float
    composite_sota: float
    grade: str
    mean_luma: float
    p05_luma: float
    p95_luma: float
    flat_pct: float
    neon_pct: float
    depth_gradient: float
    hud_border_ratio: float
    issues: list[str] = field(default_factory=list)
    roi_fixes: list[tuple[float, str]] = field(default_factory=list)


def rgb_to_hsv_np(rgb: np.ndarray) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    cmax = np.maximum(np.maximum(r, g), b)
    cmin = np.minimum(np.minimum(r, g), b)
    delta = cmax - cmin
    sat = np.where(cmax > 1e-5, delta / np.maximum(cmax, 1e-5), 0.0)
    # Hue in [0, 360)
    hue = np.zeros_like(cmax)
    mask = delta > 1e-5
    r_m = mask & (cmax == r)
    g_m = mask & (cmax == g) & (~r_m)
    b_m = mask & (~r_m) & (~g_m)
    hue[r_m] = (60.0 * (((g[r_m] - b[r_m]) / delta[r_m]) % 6.0))
    hue[g_m] = 60.0 * (((b[g_m] - r[g_m]) / delta[g_m]) + 2.0)
    hue[b_m] = 60.0 * (((r[b_m] - g[b_m]) / delta[b_m]) + 4.0)
    return hue, sat, cmax


def laplacian_std(gray: np.ndarray) -> float:
    lap = (
        -4.0 * gray[1:-1, 1:-1]
        + gray[:-2, 1:-1]
        + gray[2:, 1:-1]
        + gray[1:-1, :-2]
        + gray[1:-1, 2:]
    )
    return float(np.std(lap))


def detect_modal_ui(arr: np.ndarray, luma_full: np.ndarray) -> bool:
    """Detects full-screen modal overlays (`KeyC` Hero Scroll / `KeyM` World Atlas) cleanly."""
    h, w = luma_full.shape
    # Modal UI drawers (`KeyC` & `KeyM`) share crisp golden horizontal border lines near y=10% and y=88..91%
    # and a framed low-luma interior margin around x=4..14%.
    top_band = arr[int(h * 0.08) : int(h * 0.14), int(w * 0.15) : int(w * 0.85)]
    bot_band = arr[int(h * 0.85) : int(h * 0.94), int(w * 0.15) : int(w * 0.85)]
    # Gold border signature: R > 0.62, G > 0.50, B < 0.45 along a wide horizontal row
    gold_top = np.mean((top_band[..., 0] > 0.60) & (top_band[..., 1] > 0.48) & (top_band[..., 2] < 0.46), axis=1)
    gold_bot = np.mean((bot_band[..., 0] > 0.60) & (bot_band[..., 1] > 0.48) & (bot_band[..., 2] < 0.46), axis=1)
    has_frame_lines = float(np.max(gold_top)) > 0.55 and float(np.max(gold_bot)) > 0.55
    return has_frame_lines


def grade_letter(score: float) -> str:
    if score >= 93.0:
        return "S"
    if score >= 87.0:
        return "A"
    if score >= 80.0:
        return "B"
    if score >= 70.0:
        return "C"
    return "F"


def critique_frame(path: Path) -> CriticFrameResult:
    img = Image.open(path).convert("RGB")
    arr = np.asarray(img, dtype=np.float32) / 255.0
    h, w, _ = arr.shape
    luma_full = 0.2126 * arr[..., 0] + 0.7152 * arr[..., 1] + 0.0722 * arr[..., 2]
    is_modal = detect_modal_ui(arr, luma_full)
    scene_class = "MODAL_UI" if is_modal else "3D_WORLD"

    # Viewport region excluding top caption & bottom deck for 3D analysis; interior panel for Modal UI
    if is_modal:
        vp = arr[int(h * 0.10) : int(h * 0.90), int(w * 0.05) : int(w * 0.95)]
    else:
        vp = arr[int(h * 0.11) : int(h * 0.84), int(w * 0.04) : int(w * 0.96)]
    luma = 0.2126 * vp[..., 0] + 0.7152 * vp[..., 1] + 0.0722 * vp[..., 2]
    hue, sat, val = rgb_to_hsv_np(vp)

    # 1. Depth & Atmospheric Perspective (3D) OR Layout Composition Balance (Modal UI)
    vh, vw = luma.shape
    top_third = luma[: vh // 3, :]
    mid_third = luma[vh // 3 : (2 * vh) // 3, :]
    bot_third = luma[(2 * vh) // 3 :, :]
    top_contrast = float(np.std(top_third))
    bot_contrast = float(np.std(bot_third))
    mid_contrast = float(np.std(mid_third))
    # Aerial perspective: foreground/midground carries richer contrast & warmer tones than far upper haze
    depth_gradient = abs(bot_contrast - top_contrast) + 0.5 * mid_contrast
    # Blue/haze lift in upper third vs warm earth in lower third
    top_cool = float(np.mean(vp[: vh // 3, :, 2] - vp[: vh // 3, :, 0]))
    bot_cool = float(np.mean(vp[(2 * vh) // 3 :, :, 2] - vp[(2 * vh) // 3 :, :, 0]))
    aerial_sep = max(0.0, top_cool - bot_cool)

    if is_modal:
        # Modal UI: judge balanced left/right visual density & central focal contrast
        left_std = float(np.std(luma[:, : vw // 2]))
        right_std = float(np.std(luma[:, vw // 2 :]))
        bal = 1.0 - min(1.0, abs(left_std - right_std) / 0.22)
        depth_grandeur = min(100.0, 68.0 + 32.0 * bal)
    else:
        depth_grandeur = min(
            100.0,
            max(
                0.0,
                52.0
                + min(30.0, depth_gradient * 185.0)
                + min(18.0, aerial_sep * 240.0 + min(0.18, mid_contrast) * 60.0),
            ),
        )

    # 2. Multi-Scale PBR Material Coherence (3-octave Laplacian pyramid + physical albedo legality)
    lap1 = laplacian_std(luma)
    lap2 = laplacian_std(luma[::2, ::2])
    lap4 = laplacian_std(luma[::4, ::4])
    # Healthy photogrammetry/PBR has balanced energy across all 3 octaves (neither flat plastic nor static noise)
    oct_ratio = lap1 / max(lap4, 1e-4)
    # Ideal octave ratio ~ 0.45..1.65
    octave_health = 1.0 - min(1.0, abs(oct_ratio - 0.95) / 1.45)

    bh = (vh // 16) * 16
    bw = (vw // 16) * 16
    blocks = luma[:bh, :bw].reshape(bh // 16, 16, bw // 16, 16)
    block_std = np.std(blocks, axis=(1, 3))
    flat_pct = float(np.mean(block_std < 0.013) * 100.0)
    neon_pct = float(np.mean((sat > 0.68) & (val > 0.46)) * 100.0)
    # Physical albedo legality (penalize pure-black crush & clipped whitewash)
    crushed_pct = float(np.mean(luma < (9.0 / 255.0)) * 100.0)
    blown_pct = float(np.mean(luma > (249.0 / 255.0)) * 100.0)

    if is_modal:
        # Modal UI expects clean dark readable card interiors (flat threshold gentler at 34%)
        pbr_coherence = min(
            100.0,
            max(0.0, 96.0 - max(0.0, flat_pct - 26.0) * 1.15 - neon_pct * 4.0 + octave_health * 6.0),
        )
    else:
        pbr_coherence = min(
            100.0,
            max(
                0.0,
                54.0
                + min(28.0, (lap1 / 0.065) * 16.0 + (lap2 / 0.075) * 12.0)
                + octave_health * 18.0
                - max(0.0, flat_pct - 16.0) * 1.35
                - neon_pct * 6.0,
            ),
        )

    # 3. Filmic Lighting & Chiaroscuro (AgX dynamic range + shadow chromaticity)
    mean_luma = float(np.mean(luma) * 255.0)
    p05_luma = float(np.percentile(luma, 5) * 255.0)
    p50_luma = float(np.percentile(luma, 50) * 255.0)
    p95_luma = float(np.percentile(luma, 95) * 255.0)
    dyn_range = p95_luma - p05_luma
    # Shadow richness: shadows (luma < 0.25) should have gentle color bounce (not monochrome charcoal)
    shadow_mask = luma < 0.28
    shadow_chroma = float(np.mean(sat[shadow_mask])) if np.any(shadow_mask) else 0.18
    shadow_health = 1.0 - min(1.0, abs(shadow_chroma - 0.26) / 0.34)
    # Midtone exposure balance (neither muddy underexposed < 55 nor washed > 170)
    mid_health = 1.0 - min(1.0, abs(p50_luma - 102.0) / 88.0)

    lighting_chiaroscuro = min(
        100.0,
        max(
            0.0,
            min(46.0, (dyn_range / 150.0) * 46.0)
            + mid_health * 28.0
            + shadow_health * 26.0
            - crushed_pct * 1.8
            - blown_pct * 2.2,
        ),
    )

    # 4. Gameplay Silhouette Readability (Central Action ROI figure-ground contrast)
    roi = luma[int(vh * 0.22) : int(vh * 0.78), int(vw * 0.22) : int(vw * 0.78)]
    roi_gx = roi[1:-1, 2:] - roi[1:-1, :-2]
    roi_gy = roi[2:, 1:-1] - roi[:-2, 1:-1]
    roi_edge = float(np.mean(np.hypot(roi_gx, roi_gy)))
    roi_contrast = float(np.percentile(roi, 92) - np.percentile(roi, 8))
    # Also ensure action ROI is not washed out by blinding VFX (> 94% luma over > 22% of ROI)
    roi_whiteout = float(np.mean(roi > 0.93) * 100.0)
    gameplay_readability = min(
        100.0,
        max(
            0.0,
            min(50.0, (roi_contrast / 0.52) * 50.0)
            + min(50.0, (roi_edge / 0.072) * 50.0)
            - max(0.0, roi_whiteout - 14.0) * 2.0,
        ),
    )

    # 5. Architectural & Botanical Craft Coherence
    gx_all = luma[1:-1, 2:] - luma[1:-1, :-2]
    gy_all = luma[2:, 1:-1] - luma[:-2, 1:-1]
    mag_all = np.hypot(gx_all, gy_all)
    strong = mag_all > 0.055
    if np.any(strong):
        ang = np.abs(np.arctan2(gy_all[strong], gx_all[strong]))
        # Orthogonal architecture edges (near 0, pi/2, pi) + diagonal roof eaves (pi/4, 3pi/4)
        ortho_frac = float(np.mean((ang < 0.22) | (np.abs(ang - math.pi * 0.5) < 0.22) | (ang > math.pi - 0.22)))
    else:
        ortho_frac = 0.0
    # Botanical chromatic variation: green pixels (hue 65..155) should show rich natural hue/val spread
    green_mask = (hue >= 62.0) & (hue <= 158.0) & (sat > 0.14)
    if np.sum(green_mask) > 400:
        g_hue_std = float(np.std(hue[green_mask]))
        g_val_std = float(np.std(val[green_mask]))
        botanical_score = min(100.0, 52.0 + min(26.0, g_hue_std * 1.4) + min(22.0, g_val_std * 160.0))
    else:
        botanical_score = 88.0  # Indoor / desert / UI scenes without foliage neutral-pass

    arch_score = min(100.0, 58.0 + min(42.0, ortho_frac * 96.0))
    structural_botanical = 0.55 * arch_score + 0.45 * botanical_score

    # 6. HUD Ergonomics & Non-Occlusion Balance
    # Estimate dark translucent HUD bars in top 10% + bottom 15% edges
    hud_top = luma_full[: int(h * 0.10), :]
    hud_bot = luma_full[int(h * 0.85) :, :]
    # Fraction of perimeter pixels that are very dark UI chrome (< 0.16 luma)
    hud_dark_border = float(np.mean(hud_top < 0.16) * 0.4 + np.mean(hud_bot < 0.16) * 0.6)
    hud_border_ratio = hud_dark_border * 25.0  # Approximate % of total screen covered by HUD chrome
    if is_modal:
        # Modal UI: reward clear border structure + readable card contrast + low neon glare
        hud_ux_balance = min(100.0, max(0.0, 86.0 + min(14.0, (roi_edge / 0.06) * 14.0) - neon_pct * 3.0))
    else:
        # 3D World: ideal HUD chrome occupies <= 20% of frame; penalize heavy screen occlusion
        hud_ux_balance = min(100.0, max(0.0, 100.0 - max(0.0, hud_border_ratio - 18.0) * 3.2))

    # Weighted 6-axis frame composite (temporal + Pareto applied at suite level)
    if is_modal:
        composite = (
            0.14 * depth_grandeur
            + 0.22 * pbr_coherence
            + 0.18 * lighting_chiaroscuro
            + 0.22 * gameplay_readability
            + 0.10 * structural_botanical
            + 0.14 * hud_ux_balance
        )
    else:
        composite = (
            0.18 * depth_grandeur
            + 0.22 * pbr_coherence
            + 0.18 * lighting_chiaroscuro
            + 0.18 * gameplay_readability
            + 0.14 * structural_botanical
            + 0.10 * hud_ux_balance
        )

    issues: list[str] = []
    roi_fixes: list[tuple[float, str]] = []
    if not is_modal and flat_pct > 25.0:
        issues.append(f"FLAT_SURFACE({flat_pct:.1f}%)")
        roi_fixes.append((flat_pct * 1.4, f"`{path.stem}`: Break up flat ground/wall surface ({flat_pct:.1f}% flat tiles) via PBR decals, micro-foliage, or tighter framing"))
    if is_modal and flat_pct > 32.0:
        issues.append(f"UI_FLAT_PANEL({flat_pct:.1f}%)")
        roi_fixes.append((flat_pct * 0.9, f"`{path.stem}`: Increase woven silk/parchment backdrop grain in modal UI ({flat_pct:.1f}% flat tiles)"))
    if neon_pct > 1.8:
        issues.append(f"NEON_OVERSAT({neon_pct:.2f}%)")
        roi_fixes.append((neon_pct * 12.0, f"`{path.stem}`: Desaturate non-physical neon highlights ({neon_pct:.2f}%) into Song mineral palette"))
    if dyn_range < 95.0:
        issues.append(f"LOW_DYNAMIC_RANGE({dyn_range:.0f})")
        roi_fixes.append(((110.0 - dyn_range) * 0.8, f"`{path.stem}`: Lift key-to-fill lighting contrast (range {dyn_range:.0f} < 95) for deeper chiaroscuro"))
    if crushed_pct > 7.5:
        issues.append(f"SHADOW_CRUSH({crushed_pct:.1f}%)")
        roi_fixes.append((crushed_pct * 3.0, f"`{path.stem}`: Lift ambient sky-bounce fill ({crushed_pct:.1f}% crushed blacks)"))
    if blown_pct > 5.0:
        issues.append(f"HIGHLIGHT_CLIP({blown_pct:.1f}%)")
        roi_fixes.append((blown_pct * 3.5, f"`{path.stem}`: Lower EV100/emissive intensity ({blown_pct:.1f}% blown highlights)"))
    if not is_modal and depth_grandeur < 74.0:
        issues.append(f"WEAK_DEPTH_SCALE({depth_grandeur:.1f})")
        roi_fixes.append(((80.0 - depth_grandeur) * 1.2, f"`{path.stem}`: Strengthen atmospheric perspective & vertical scale framing (depth={depth_grandeur:.1f})"))
    if not is_modal and gameplay_readability < 75.0:
        issues.append(f"WEAK_SILHOUETTE({gameplay_readability:.1f})")
        roi_fixes.append(((82.0 - gameplay_readability) * 1.5, f"`{path.stem}`: Boost central action figure-ground separation (readability={gameplay_readability:.1f})"))

    return CriticFrameResult(
        name=path.stem,
        scene_class=scene_class,
        depth_grandeur=depth_grandeur,
        pbr_coherence=pbr_coherence,
        lighting_chiaroscuro=lighting_chiaroscuro,
        gameplay_readability=gameplay_readability,
        structural_botanical=structural_botanical,
        hud_ux_balance=hud_ux_balance,
        composite_sota=composite,
        grade=grade_letter(composite),
        mean_luma=mean_luma,
        p05_luma=p05_luma,
        p95_luma=p95_luma,
        flat_pct=flat_pct,
        neon_pct=neon_pct,
        depth_gradient=depth_gradient,
        hud_border_ratio=hud_border_ratio,
        issues=issues,
        roi_fixes=roi_fixes,
    )


def main() -> int:
    ap = argparse.ArgumentParser(description="M53 SOTA-Frontier 8-Axis Visual Critic & Pareto Auditor")
    ap.add_argument("--frames-dir", required=True, help="Directory with captured PNG keyframes")
    ap.add_argument("--pattern", default="*.png", help="Glob pattern (e.g. m52_*.png)")
    ap.add_argument("--track-log", default="", help="Optional track_log.jsonl for efficiency/anomaly Pareto axis")
    ap.add_argument("--out-md", required=True, help="Output Markdown SOTA critic report")
    ap.add_argument("--out-json", default="", help="Optional JSON telemetry summary path")
    ap.add_argument("--label", default="Showcase", help="Run label for report title")
    args = ap.parse_args()

    fdir = Path(args.frames_dir)
    paths = sorted(Path(p) for p in glob.glob(str(fdir / args.pattern)))
    if not paths:
        raise SystemExit(f"[sota_visual_critic] No frames matched {fdir / args.pattern}")

    results = [critique_frame(p) for p in paths]

    # Axis 7: Temporal Stability & Frame-0 Pop-In Guard
    world_frames = [r for r in results if r.scene_class == "3D_WORLD"]
    lumas = [r.mean_luma for r in world_frames] if world_frames else [r.mean_luma for r in results]
    med_luma = float(np.median(lumas))
    f0_flat_delta = max(0.0, results[0].flat_pct - float(np.median([r.flat_pct for r in world_frames or results])))
    luma_whips = sum(1 for a, b in zip(lumas, lumas[1:]) if abs(a - b) > 58.0)
    temporal_stability = min(100.0, max(0.0, 100.0 - f0_flat_delta * 2.2 - luma_whips * 6.0))

    # Axis 8: Efficiency & Track-Anomaly Pareto Score
    total_track_frames = 0
    anomaly_frames = 0
    regions_seen: set[str] = set()
    elev_max = 0.0
    fps_vals: list[float] = []
    if args.track_log and Path(args.track_log).is_file():
        with Path(args.track_log).open("r", encoding="utf-8") as fh:
            for line in fh:
                line = line.strip()
                if not line:
                    continue
                rec = json.loads(line)
                total_track_frames += 1
                if rec.get("anomalies"):
                    anomaly_frames += 1
                if rec.get("region"):
                    regions_seen.add(str(rec["region"]))
                elev_max = max(elev_max, float(rec.get("y_m", rec.get("elev_m", 0.0))))
                if "fps" in rec and float(rec["fps"]) > 1.0:
                    fps_vals.append(float(rec["fps"]))
    anom_rate = (anomaly_frames / max(1, total_track_frames)) * 100.0
    mean_fps = float(np.mean(fps_vals)) if fps_vals else 0.0
    fps_bonus = min(2.0, max(0.0, (mean_fps - 20.0) * 0.1)) if mean_fps > 0.0 else 0.0
    efficiency_pareto = min(100.0, max(0.0, 96.0 + fps_bonus - anom_rate * 8.0))

    mean_frame = float(np.mean([r.composite_sota for r in results]))
    mean_depth = float(np.mean([r.depth_grandeur for r in results]))
    mean_pbr = float(np.mean([r.pbr_coherence for r in results]))
    mean_light = float(np.mean([r.lighting_chiaroscuro for r in results]))
    mean_read = float(np.mean([r.gameplay_readability for r in results]))
    mean_struct = float(np.mean([r.structural_botanical for r in results]))
    mean_hud = float(np.mean([r.hud_ux_balance for r in results]))

    overall_sota = 0.80 * mean_frame + 0.10 * temporal_stability + 0.10 * efficiency_pareto
    overall_grade = grade_letter(overall_sota)
    s_or_a = sum(1 for r in results if r.grade in ("S", "A"))
    total_issues = sum(len(r.issues) for r in results)

    # Collect Top-5 Highest-ROI Fixes across all frames
    all_fixes: list[tuple[float, str]] = []
    for r in results:
        all_fixes.extend(r.roi_fixes)
    all_fixes.sort(key=lambda x: x[0], reverse=True)
    top_fixes = all_fixes[:5]

    md_lines = [
        f"# SOTA-Frontier 8-Axis Visual Critic & 5-Axis Pareto Audit — {args.label}",
        "",
        f"- **Frames Audited**: `{len(results)}` (`{fdir}`, `{len(world_frames)}` 3D World + `{len(results) - len(world_frames)}` Modal UI)",
        f"- **Overall SOTA-Frontier Score**: **`{overall_sota:.1f} / 100` (Grade `{overall_grade}`)** | `S/A` Frames: **`{s_or_a} / {len(results)}`** | Flagged Issues: `{total_issues}`",
        f"- **5-Axis Pareto Track Telemetry**: `{total_track_frames}` frames, `{anomaly_frames}` anomalies, `{len(regions_seen)}` regions, peak elevation `{elev_max:.1f} m`, mean GPU `{mean_fps:.1f} fps`, Frame-0 flat delta `+{f0_flat_delta:.1f}%`",
        "",
        "## 1. Eight-Axis SOTA Visual Scorecard",
        "",
        "| # | Frontier Visual Axis | Score | Target | Pareto Role |",
        "|---|---|---:|---:|---|",
        f"| 1 | Depth & Atmospheric Perspective | **{mean_depth:.1f}** | ≥ 84.0 | Grandeur & spatial scale |",
        f"| 2 | Multi-Scale PBR Material Coherence | **{mean_pbr:.1f}** | ≥ 86.0 | Tactile photorealism without noise |",
        f"| 3 | Filmic Lighting & Chiaroscuro | **{mean_light:.1f}** | ≥ 84.0 | AgX dynamic range & sky-bounce fill |",
        f"| 4 | Gameplay Silhouette & Readability | **{mean_read:.1f}** | ≥ 86.0 | Action clarity over raw realism |",
        f"| 5 | Architectural & Botanical Craft | **{mean_struct:.1f}** | ≥ 84.0 | *Yingzao Fashi* structure & natural flora |",
        f"| 6 | HUD Ergonomics & UX Balance | **{mean_hud:.1f}** | ≥ 88.0 | Low occlusion & clean modal readability |",
        f"| 7 | Temporal Stability & Zero Pop-In | **{temporal_stability:.1f}** | ≥ 90.0 | Frame-0 readiness & lighting coherence |",
        f"| 8 | Efficiency-Weighted Pareto Index | **{efficiency_pareto:.1f}** | ≥ 94.0 | Quality vs 60 Hz headroom & zero anomalies |",
        "",
        "## 2. Per-Keyframe SOTA Critique Matrix",
        "",
        "| Frame | Class | Depth | PBR | Light | Read | Craft | HUD | SOTA | Grade | Issues |",
        "|---|---|---:|---:|---:|---:|---:|---:|---:|:---:|---|",
    ]
    for r in results:
        iss = ", ".join(r.issues) if r.issues else "**CLEAN**"
        md_lines.append(
            f"| `{r.name}` | `{r.scene_class}` | {r.depth_grandeur:.0f} | {r.pbr_coherence:.0f} | "
            f"{r.lighting_chiaroscuro:.0f} | {r.gameplay_readability:.0f} | {r.structural_botanical:.0f} | "
            f"{r.hud_ux_balance:.0f} | **{r.composite_sota:.1f}** | **{r.grade}** | {iss} |"
        )

    md_lines.extend(["", "## 3. Top Highest-ROI Remediation Queue (Impact ÷ Cost)", ""])
    if top_fixes:
        for idx, (roi, desc) in enumerate(top_fixes, 1):
            md_lines.append(f"{idx}. **[ROI {roi:.1f}]** {desc}")
    else:
        md_lines.append("- **Zero critical visual defects** — all frames sit cleanly on the 5-axis Pareto frontier!")

    out_md = Path(args.out_md)
    out_md.parent.mkdir(parents=True, exist_ok=True)
    out_md.write_text("\n".join(md_lines) + "\n", encoding="utf-8")

    if args.out_json:
        summary = {
            "label": args.label,
            "overall_sota": round(overall_sota, 2),
            "grade": overall_grade,
            "s_or_a_frames": s_or_a,
            "total_frames": len(results),
            "total_issues": total_issues,
            "axes": {
                "depth_grandeur": round(mean_depth, 2),
                "pbr_coherence": round(mean_pbr, 2),
                "lighting_chiaroscuro": round(mean_light, 2),
                "gameplay_readability": round(mean_read, 2),
                "structural_botanical": round(mean_struct, 2),
                "hud_ux_balance": round(mean_hud, 2),
                "temporal_stability": round(temporal_stability, 2),
                "efficiency_pareto": round(efficiency_pareto, 2),
            },
            "track": {
                "frames": total_track_frames,
                "anomalies": anomaly_frames,
                "regions": len(regions_seen),
                "peak_elev_m": round(elev_max, 2),
            },
            "top_roi_fixes": [{"roi": round(r, 2), "fix": d} for r, d in top_fixes],
        }
        out_json = Path(args.out_json)
        out_json.parent.mkdir(parents=True, exist_ok=True)
        out_json.write_text(json.dumps(summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    print(
        f"[sota_visual_critic] {args.label}: SOTA={overall_sota:.1f}/100 ({overall_grade}) | "
        f"S/A={s_or_a}/{len(results)} | Depth={mean_depth:.1f} PBR={mean_pbr:.1f} Light={mean_light:.1f} "
        f"Read={mean_read:.1f} Craft={mean_struct:.1f} HUD={mean_hud:.1f} Temp={temporal_stability:.1f} "
        f"Pareto={efficiency_pareto:.1f} | issues={total_issues} -> {out_md}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
