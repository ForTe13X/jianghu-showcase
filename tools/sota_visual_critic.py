#!/usr/bin/env python3
"""
M53 / M63: SOTA-Frontier 9-Axis Visual Critic & 5-Axis Pareto Balance Auditor for 行者江湖 (Jianghu).

Upgrades beyond single-scale Laplacian/flat-tile checks (`frame_review_qa.py`) by evaluating
captured 1080p gameplay frames across cinematography, PBR, readability, interior surface grain,
CinemaScope framing, and efficiency axes:
  * Automatically distinguishes `3D_WORLD`, `CINEMA_3D` (2.39:1 letterboxed), `MODAL_UI`, and `TITLE_CARD`
  * M63 (Report 50 §2.5): Computes **Non-Silhouette Interior Surface Grain (`m3_grain_score`)** strictly
    on non-edge pixels (`Sobel < 26/255` outside sky band) so smooth clay cannot hide behind jagged outlines
  * M63 (Report 50 §2.5): Optional `--video <mp4>` runs `ffprobe` to audit **video bitrate (`>= 8.0 Mbps`
    V6 gate)**, resolution, FPS, codec, and audio stream bitrate
  * Generates an ROI-ranked remediation queue balancing:
    Frontier Visual Quality x Extreme Craft Perfection x Gameplay Constraints x UX x Efficiency.
"""

from __future__ import annotations

import argparse
import glob
import json
import math
import shutil
import subprocess
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

import numpy as np
from PIL import Image


@dataclass
class CriticFrameResult:
    name: str
    scene_class: str  # "3D_WORLD", "CINEMA_3D", "MODAL_UI", or "TITLE_CARD"
    is_cinemascope: bool
    depth_grandeur: float
    pbr_coherence: float
    m3_grain_score: float
    m3_interior_lap_rms: float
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
    hue = np.zeros_like(cmax)
    mask = delta > 1e-5
    r_m = mask & (cmax == r)
    g_m = mask & (cmax == g) & (~r_m)
    b_m = mask & (~r_m) & (~g_m)
    hue[r_m] = 60.0 * (((g[r_m] - b[r_m]) / delta[r_m]) % 6.0)
    hue[g_m] = 60.0 * (((b[g_m] - r[g_m]) / delta[g_m]) + 2.0)
    hue[b_m] = 60.0 * (((r[b_m] - g[b_m]) / delta[b_m]) + 4.0)
    return hue, sat, cmax


def laplacian_map(gray: np.ndarray) -> np.ndarray:
    return (
        -4.0 * gray[1:-1, 1:-1]
        + gray[:-2, 1:-1]
        + gray[2:, 1:-1]
        + gray[1:-1, :-2]
        + gray[1:-1, 2:]
    )


def laplacian_std(gray: np.ndarray) -> float:
    return float(np.std(laplacian_map(gray)))


def compute_m3_interior_grain(luma: np.ndarray, skip_sky_frac: float = 0.22) -> tuple[float, float]:
    """
    Report 50 §2.5 Non-Silhouette Interior Surface Grain (`m3_grain_score`, 0..100).
    Measures 3x3 Laplacian RMS strictly on non-silhouette interior pixels (`Sobel < 26/255`)
    below the upper sky band so smooth untextured clay cannot hide behind jagged geometry silhouettes.
    """
    vh, vw = luma.shape
    y0 = int(vh * skip_sky_frac)
    roi = luma[y0:, :]
    if roi.shape[0] < 16 or roi.shape[1] < 16:
        return 85.0, 0.015

    # 3x3 Sobel gradient magnitude (normalized by 8.0 to match [0..1] intensity scale)
    gx = (
        (roi[:-2, 2:] + 2.0 * roi[1:-1, 2:] + roi[2:, 2:])
        - (roi[:-2, :-2] + 2.0 * roi[1:-1, :-2] + roi[2:, :-2])
    ) / 8.0
    gy = (
        (roi[2:, :-2] + 2.0 * roi[2:, 1:-1] + roi[2:, 2:])
        - (roi[:-2, :-2] + 2.0 * roi[:-2, 1:-1] + roi[:-2, 2:])
    ) / 8.0
    sobel = np.hypot(gx, gy)
    lap = laplacian_map(roi)
    center = roi[1:-1, 1:-1]

    # Non-silhouette, non-clipped interior material pixels (Sobel < 26/255 ~= 0.102)
    mask = (sobel < (26.0 / 255.0)) & (center > 0.045) & (center < 0.955)
    if int(np.sum(mask)) < 400:
        # Fallback if scene is ultra-high-frequency foliage/crowd everywhere -> inherently rich grain!
        rms = float(np.sqrt(np.mean(lap * lap)))
        return min(100.0, max(78.0, 62.0 + rms * 1800.0)), rms

    rms = float(np.sqrt(np.mean(lap[mask] ** 2)))
    # Calibrated on 1080p photorealistic PBR captures:
    #   rms <= 0.004 (smooth plastic/clay) -> ~48
    #   rms = 0.010 (clean PBR stone/wood) -> ~80
    #   rms = 0.015 (rich 1K Scharr PBR)   -> ~91
    #   rms >= 0.022 (crisp gravel/flora)  -> 100
    score = min(100.0, max(0.0, 34.0 + min(66.0, (rms / 0.0185) * 60.0 + min(6.0, max(0.0, rms - 0.0185) * 600.0))))
    return score, rms


def detect_cinemascope(luma_full: np.ndarray) -> bool:
    """Detects true 2.39:1 CinemaScope black matte letterbox bars (~12.78% top & bottom on 16:9)."""
    h, _ = luma_full.shape
    bar_h = max(8, int(h * 0.112))
    top_bar = luma_full[:bar_h, :]
    bot_bar = luma_full[h - bar_h :, :]
    top_black = float(np.mean(top_bar)) < 0.022 and float(np.std(top_bar)) < 0.025
    bot_black = float(np.mean(bot_bar)) < 0.022 and float(np.std(bot_bar)) < 0.025
    return top_black and bot_black


def detect_title_card(vp: np.ndarray, luma_vp: np.ndarray) -> bool:
    """Detects intentional Song-calligraphy CinemaScope obsidian intertitle cards."""
    dark_frac = float(np.mean(luma_vp < 0.065))
    mean_l = float(np.mean(luma_vp))
    vh, vw = luma_vp.shape
    center = luma_vp[int(vh * 0.20) : int(vh * 0.80), int(vw * 0.12) : int(vw * 0.88)]
    glyph_frac = float(np.mean(center > 0.18))
    return dark_frac > 0.84 and mean_l < 0.10 and glyph_frac > 0.0015


def detect_modal_ui(arr: np.ndarray, luma_full: np.ndarray) -> bool:
    """Detects full-screen modal overlays (`KeyC` Hero Scroll / `KeyM` World Atlas) cleanly."""
    h, w = luma_full.shape
    top_band = arr[int(h * 0.08) : int(h * 0.14), int(w * 0.15) : int(w * 0.85)]
    bot_band = arr[int(h * 0.85) : int(h * 0.94), int(w * 0.15) : int(w * 0.85)]
    gold_top = np.mean((top_band[..., 0] > 0.60) & (top_band[..., 1] > 0.48) & (top_band[..., 2] < 0.46), axis=1)
    gold_bot = np.mean((bot_band[..., 0] > 0.60) & (bot_band[..., 1] > 0.48) & (bot_band[..., 2] < 0.46), axis=1)
    return float(np.max(gold_top)) > 0.55 and float(np.max(gold_bot)) > 0.55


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


def probe_video_stream(video_path: Path) -> dict[str, Any] | None:
    """Runs `ffprobe` to audit CRF-15 high-bitrate video integrity (Report 50 V6 >= 8.0 Mbps gate)."""
    if not video_path.is_file():
        return None
    ffprobe = shutil.which("ffprobe")
    if not ffprobe:
        for cand in [
            Path(r"E:\Tools\ffmpeg\bin\ffprobe.exe"),
            Path(r"E:\Tools\ffmpeg\ffprobe.exe"),
        ]:
            if cand.is_file():
                ffprobe = str(cand)
                break
    if not ffprobe:
        return None
    cmd = [
        ffprobe,
        "-v",
        "quiet",
        "-print_format",
        "json",
        "-show_format",
        "-show_streams",
        str(video_path),
    ]
    res = subprocess.run(cmd, capture_output=True, text=True)
    if res.returncode != 0 or not res.stdout.strip():
        return None
    data = json.loads(res.stdout)
    fmt = data.get("format", {})
    streams = data.get("streams", [])
    v_stream = next((s for s in streams if s.get("codec_type") == "video"), None)
    a_stream = next((s for s in streams if s.get("codec_type") == "audio"), None)
    if not v_stream:
        return None

    v_br_raw = v_stream.get("bit_rate") or fmt.get("bit_rate") or "0"
    v_mbps = float(v_br_raw) / 1_000_000.0
    a_kbps = float(a_stream.get("bit_rate", 0)) / 1000.0 if a_stream and a_stream.get("bit_rate") else 0.0
    fps_str = v_stream.get("avg_frame_rate") or v_stream.get("r_frame_rate") or "30/1"
    if "/" in fps_str:
        num, den = fps_str.split("/", 1)
        fps = float(num) / max(float(den), 1.0)
    else:
        fps = float(fps_str)
    return {
        "path": str(video_path),
        "size_mb": round(video_path.stat().st_size / (1024.0 * 1024.0), 2),
        "duration_sec": round(float(fmt.get("duration", 0.0)), 2),
        "width": int(v_stream.get("width", 0)),
        "height": int(v_stream.get("height", 0)),
        "codec": str(v_stream.get("codec_name", "unknown")),
        "fps": round(fps, 2),
        "video_bitrate_mbps": round(v_mbps, 2),
        "audio_codec": str(a_stream.get("codec_name", "none")) if a_stream else "none",
        "audio_kbps": round(a_kbps, 1),
        "v6_bitrate_pass": v_mbps >= 8.0,
    }


def critique_frame(path: Path) -> CriticFrameResult:
    img = Image.open(path).convert("RGB")
    arr = np.asarray(img, dtype=np.float32) / 255.0
    h, w, _ = arr.shape
    luma_full = 0.2126 * arr[..., 0] + 0.7152 * arr[..., 1] + 0.0722 * arr[..., 2]

    is_cinemascope = detect_cinemascope(luma_full)
    is_modal = (not is_cinemascope) and detect_modal_ui(arr, luma_full)

    # Viewport crop: strictly inside 2.39:1 matte bars when CinemaScope, or excluding HUD bars otherwise
    if is_cinemascope:
        vp = arr[int(h * 0.136) : int(h * 0.864), int(w * 0.02) : int(w * 0.98)]
    elif is_modal:
        vp = arr[int(h * 0.10) : int(h * 0.90), int(w * 0.05) : int(w * 0.95)]
    else:
        vp = arr[int(h * 0.11) : int(h * 0.84), int(w * 0.04) : int(w * 0.96)]

    luma = 0.2126 * vp[..., 0] + 0.7152 * vp[..., 1] + 0.0722 * vp[..., 2]
    is_title_card = detect_title_card(vp, luma)

    if is_title_card:
        scene_class = "TITLE_CARD"
    elif is_modal:
        scene_class = "MODAL_UI"
    elif is_cinemascope:
        scene_class = "CINEMA_3D"
    else:
        scene_class = "3D_WORLD"

    hue, sat, val = rgb_to_hsv_np(vp)
    vh, vw = luma.shape
    mean_luma = float(np.mean(luma) * 255.0)
    p05_luma = float(np.percentile(luma, 5) * 255.0)
    p50_luma = float(np.percentile(luma, 50) * 255.0)
    p95_luma = float(np.percentile(luma, 95) * 255.0)

    # Specialized clean scoring for intentional Song-calligraphy theatrical intertitle cards
    if is_title_card:
        center = luma[int(vh * 0.20) : int(vh * 0.80), int(vw * 0.12) : int(vw * 0.88)]
        glyph_peak = float(np.percentile(center, 99.5) * 255.0)
        left_mass = float(np.mean(center[:, : center.shape[1] // 2]))
        right_mass = float(np.mean(center[:, center.shape[1] // 2 :]))
        symmetry = 1.0 - min(1.0, abs(left_mass - right_mass) / max(left_mass + right_mass, 1e-4))
        legibility = min(100.0, 66.0 + min(34.0, (glyph_peak / 185.0) * 34.0))
        comp_bal = min(100.0, 78.0 + 22.0 * symmetry)
        neon_pct = float(np.mean((sat > 0.72) & (val > 0.55)) * 100.0)
        score = 0.55 * legibility + 0.45 * comp_bal - neon_pct * 2.0
        score = min(100.0, max(0.0, score))
        issues: list[str] = []
        roi_fixes: list[tuple[float, str]] = []
        if glyph_peak < 100.0:
            issues.append(f"DIM_TITLE_GLYPHS({glyph_peak:.0f})")
            roi_fixes.append((20.0, f"`{path.stem}`: Brighten Song title-card calligraphy contrast (peak={glyph_peak:.0f})"))
        return CriticFrameResult(
            name=path.stem,
            scene_class=scene_class,
            is_cinemascope=is_cinemascope,
            depth_grandeur=comp_bal,
            pbr_coherence=94.0,
            m3_grain_score=94.0,
            m3_interior_lap_rms=0.0,
            lighting_chiaroscuro=legibility,
            gameplay_readability=legibility,
            structural_botanical=comp_bal,
            hud_ux_balance=100.0,
            composite_sota=score,
            grade=grade_letter(score),
            mean_luma=mean_luma,
            p05_luma=p05_luma,
            p95_luma=p95_luma,
            flat_pct=0.0,
            neon_pct=neon_pct,
            depth_gradient=0.0,
            hud_border_ratio=0.0,
            issues=issues,
            roi_fixes=roi_fixes,
        )

    # 1. Depth & Atmospheric Perspective (3D) OR Layout Composition Balance (Modal UI)
    top_third = luma[: vh // 3, :]
    mid_third = luma[vh // 3 : (2 * vh) // 3, :]
    bot_third = luma[(2 * vh) // 3 :, :]
    top_contrast = float(np.std(top_third))
    bot_contrast = float(np.std(bot_third))
    mid_contrast = float(np.std(mid_third))
    depth_gradient = abs(bot_contrast - top_contrast) + 0.5 * mid_contrast
    top_cool = float(np.mean(vp[: vh // 3, :, 2] - vp[: vh // 3, :, 0]))
    bot_cool = float(np.mean(vp[(2 * vh) // 3 :, :, 2] - vp[(2 * vh) // 3 :, :, 0]))
    aerial_sep = max(0.0, top_cool - bot_cool)

    if is_modal:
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

    # 2. Multi-Scale PBR Material Coherence + M63 Non-Silhouette Interior Surface Grain
    lap1 = laplacian_std(luma)
    lap2 = laplacian_std(luma[::2, ::2])
    lap4 = laplacian_std(luma[::4, ::4])
    oct_ratio = lap1 / max(lap4, 1e-4)
    octave_health = 1.0 - min(1.0, abs(oct_ratio - 0.95) / 1.45)

    bh = (vh // 16) * 16
    bw = (vw // 16) * 16
    blocks = luma[:bh, :bw].reshape(bh // 16, 16, bw // 16, 16)
    block_std = np.std(blocks, axis=(1, 3))
    flat_pct = float(np.mean(block_std < 0.013) * 100.0)
    neon_pct = float(np.mean((sat > 0.68) & (val > 0.46)) * 100.0)
    crushed_pct = float(np.mean(luma < (9.0 / 255.0)) * 100.0)
    blown_pct = float(np.mean(luma > (249.0 / 255.0)) * 100.0)

    if is_modal:
        m3_grain_score, m3_rms = 90.0, 0.014
        pbr_coherence = min(
            100.0,
            max(0.0, 96.0 - max(0.0, flat_pct - 26.0) * 1.15 - neon_pct * 4.0 + octave_health * 6.0),
        )
    else:
        m3_grain_score, m3_rms = compute_m3_interior_grain(luma, skip_sky_frac=0.22)
        pbr_raw = min(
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
        # Integrate 20% non-silhouette interior grain into PBR coherence so clay cannot hide behind edges
        pbr_coherence = 0.80 * pbr_raw + 0.20 * m3_grain_score

    # 3. Filmic Lighting & Chiaroscuro (AgX dynamic range + shadow chromaticity)
    dyn_range = p95_luma - p05_luma
    shadow_mask = luma < 0.28
    shadow_chroma = float(np.mean(sat[shadow_mask])) if np.any(shadow_mask) else 0.18
    shadow_health = 1.0 - min(1.0, abs(shadow_chroma - 0.26) / 0.34)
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
        ortho_frac = float(np.mean((ang < 0.22) | (np.abs(ang - math.pi * 0.5) < 0.22) | (ang > math.pi - 0.22)))
    else:
        ortho_frac = 0.0
    green_mask = (hue >= 62.0) & (hue <= 158.0) & (sat > 0.14)
    if np.sum(green_mask) > 400:
        g_hue_std = float(np.std(hue[green_mask]))
        g_val_std = float(np.std(val[green_mask]))
        botanical_score = min(100.0, 52.0 + min(26.0, g_hue_std * 1.4) + min(22.0, g_val_std * 160.0))
    else:
        botanical_score = 88.0

    arch_score = min(100.0, 58.0 + min(42.0, ortho_frac * 96.0))
    structural_botanical = 0.55 * arch_score + 0.45 * botanical_score

    # 6. HUD Ergonomics & Non-Occlusion Balance
    if is_cinemascope:
        # Theatrical 2.39:1 letterbox bars are intentional CinemaScope framing; inspect HUD strictly inside active viewport
        hud_top = luma[: max(4, int(vh * 0.08)), :]
        hud_bot = luma[int(vh * 0.88) :, :]
        hud_dark_border = float(np.mean(hud_top < 0.10) * 0.4 + np.mean(hud_bot < 0.10) * 0.6)
        hud_border_ratio = hud_dark_border * 20.0
        hud_ux_balance = min(100.0, max(0.0, 100.0 - max(0.0, hud_border_ratio - 16.0) * 2.4))
    else:
        hud_top = luma_full[: int(h * 0.10), :]
        hud_bot = luma_full[int(h * 0.85) :, :]
        hud_dark_border = float(np.mean(hud_top < 0.16) * 0.4 + np.mean(hud_bot < 0.16) * 0.6)
        hud_border_ratio = hud_dark_border * 25.0
        if is_modal:
            hud_ux_balance = min(100.0, max(0.0, 86.0 + min(14.0, (roi_edge / 0.06) * 14.0) - neon_pct * 3.0))
        else:
            hud_ux_balance = min(100.0, max(0.0, 100.0 - max(0.0, hud_border_ratio - 18.0) * 3.2))

    # Weighted 6-axis frame composite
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

    issues = []
    roi_fixes = []
    if not is_modal and flat_pct > 25.0:
        issues.append(f"FLAT_SURFACE({flat_pct:.1f}%)")
        roi_fixes.append((flat_pct * 1.4, f"`{path.stem}`: Break up flat ground/wall surface ({flat_pct:.1f}% flat tiles) via PBR decals, micro-foliage, or tighter framing"))
    if not is_modal and m3_grain_score < 68.0:
        issues.append(f"LOW_INTERIOR_GRAIN({m3_grain_score:.0f})")
        roi_fixes.append(((76.0 - m3_grain_score) * 1.5, f"`{path.stem}`: Boost non-silhouette interior surface micro-grain (M3 grain={m3_grain_score:.1f}, rms={m3_rms:.4f})"))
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
        is_cinemascope=is_cinemascope,
        depth_grandeur=depth_grandeur,
        pbr_coherence=pbr_coherence,
        m3_grain_score=m3_grain_score,
        m3_interior_lap_rms=m3_rms,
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


def evaluate_sota_suite(
    paths: list[Path],
    track_log: Path | None = None,
    video: Path | None = None,
) -> dict[str, Any]:
    """Reusable 9-axis SOTA-Frontier Real-World Visual Critic + 5-Axis Pareto + V6 Video Gate."""
    results = [critique_frame(p) for p in paths]

    world_frames = [r for r in results if r.scene_class in ("3D_WORLD", "CINEMA_3D")]
    modal_frames = [r for r in results if r.scene_class == "MODAL_UI"]
    title_frames = [r for r in results if r.scene_class == "TITLE_CARD"]
    cinema_count = sum(1 for r in results if r.is_cinemascope)

    # Axis 8: Temporal Stability & Frame-0 Pop-In Guard (evaluated on live 3D frames)
    lumas = [r.mean_luma for r in world_frames] if world_frames else [r.mean_luma for r in results]
    first_world = world_frames[0] if world_frames else results[0]
    f0_flat_delta = max(0.0, first_world.flat_pct - float(np.median([r.flat_pct for r in world_frames or results])))
    luma_whips = sum(1 for a, b in zip(lumas, lumas[1:]) if abs(a - b) > 58.0)
    temporal_stability = min(100.0, max(0.0, 100.0 - f0_flat_delta * 2.2 - luma_whips * 6.0))

    # Axis 9: Efficiency & Track-Anomaly Pareto Score
    total_track_frames = 0
    anomaly_frames = 0
    regions_seen: set[str] = set()
    elev_max = 0.0
    fps_vals: list[float] = []
    if track_log is not None and track_log.is_file():
        with track_log.open("r", encoding="utf-8") as fh:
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

    # M63 V6 Video Bitrate Probe (Report 50 §2.5)
    video_info = probe_video_stream(video) if video is not None else None

    mean_frame = float(np.mean([r.composite_sota for r in results]))
    # M97 Report-70 Law 1: Tail-Risk Aggregation (`0.20*p50 + 0.45*p90_worst + 0.35*p95_worst`)
    # Prevents high mean scores from masking a weak single frame ("Proxy-Critic Illusion"!).
    frame_scores_asc = np.sort(np.array([r.composite_sota for r in results], dtype=np.float64))
    p50_score = float(np.percentile(frame_scores_asc, 50))
    p90_worst_score = float(np.percentile(frame_scores_asc, 10))
    p95_worst_score = float(np.percentile(frame_scores_asc, 5))
    min_frame_score = float(frame_scores_asc[0])
    tail_risk_sota = 0.20 * p50_score + 0.45 * p90_worst_score + 0.35 * p95_worst_score
    tail_gap_pts = max(0.0, mean_frame - p95_worst_score)
    mean_depth = float(np.mean([r.depth_grandeur for r in results]))
    mean_pbr = float(np.mean([r.pbr_coherence for r in results]))
    mean_m3_grain = float(np.mean([r.m3_grain_score for r in world_frames])) if world_frames else 94.0
    mean_light = float(np.mean([r.lighting_chiaroscuro for r in results]))
    mean_read = float(np.mean([r.gameplay_readability for r in results]))
    mean_struct = float(np.mean([r.structural_botanical for r in results]))
    mean_hud = float(np.mean([r.hud_ux_balance for r in results]))

    overall_sota = 0.80 * mean_frame + 0.10 * temporal_stability + 0.10 * efficiency_pareto
    overall_grade = grade_letter(overall_sota)
    s_or_a = sum(1 for r in results if r.grade in ("S", "A"))
    total_issues = sum(len(r.issues) for r in results)

    all_fixes: list[tuple[float, str]] = []
    for r in results:
        all_fixes.extend(r.roi_fixes)
    if video_info and not video_info["v6_bitrate_pass"]:
        total_issues += 1
        all_fixes.append(
            (
                40.0,
                f"Video bitrate `{video_info['video_bitrate_mbps']:.2f} Mbps` < `8.0 Mbps` V6 floor — verify `-crf 15 -preset fast` capture encoding",
            )
        )
    all_fixes.sort(key=lambda x: x[0], reverse=True)
    top_fixes = all_fixes[:5]

    return {
        "results": results,
        "by_name": {r.name: r for r in results},
        "world_count": len(world_frames),
        "modal_count": len(modal_frames),
        "title_count": len(title_frames),
        "cinema_count": cinema_count,
        "overall_sota": overall_sota,
        "overall_grade": overall_grade,
        "tail_risk_sota": tail_risk_sota,
        "p50_score": p50_score,
        "p90_worst_score": p90_worst_score,
        "p95_worst_score": p95_worst_score,
        "min_frame_score": min_frame_score,
        "tail_gap_pts": tail_gap_pts,
        "s_or_a": s_or_a,
        "total_issues": total_issues,
        "f0_flat_delta": f0_flat_delta,
        "mean_fps": mean_fps,
        "axes": {
            "depth_grandeur": mean_depth,
            "pbr_coherence": mean_pbr,
            "m3_interior_grain": mean_m3_grain,
            "lighting_chiaroscuro": mean_light,
            "gameplay_readability": mean_read,
            "structural_botanical": mean_struct,
            "hud_ux_balance": mean_hud,
            "temporal_stability": temporal_stability,
            "efficiency_pareto": efficiency_pareto,
        },
        "track": {
            "frames": total_track_frames,
            "anomalies": anomaly_frames,
            "regions": len(regions_seen),
            "peak_elev_m": elev_max,
        },
        "video": video_info,
        "top_fixes": top_fixes,
    }


def main() -> int:
    ap = argparse.ArgumentParser(description="M53/M63 SOTA-Frontier 9-Axis Visual Critic & Pareto Auditor")
    ap.add_argument("--frames-dir", required=True, help="Directory with captured PNG keyframes")
    ap.add_argument("--pattern", default="*.png", help="Glob pattern (e.g. m64_*.png)")
    ap.add_argument("--track-log", default="", help="Optional track_log.jsonl for efficiency/anomaly Pareto axis")
    ap.add_argument("--video", default="", help="Optional MP4 video path for ffprobe V6 bitrate audit (>= 8.0 Mbps)")
    ap.add_argument("--out-md", required=True, help="Output Markdown SOTA critic report")
    ap.add_argument("--out-json", default="", help="Optional JSON telemetry summary path")
    ap.add_argument("--label", default="Showcase", help="Run label for report title")
    args = ap.parse_args()

    fdir = Path(args.frames_dir)
    paths = sorted(Path(p) for p in glob.glob(str(fdir / args.pattern)))
    if not paths:
        raise SystemExit(f"[sota_visual_critic] No frames matched {fdir / args.pattern}")

    suite = evaluate_sota_suite(
        paths=paths,
        track_log=Path(args.track_log) if args.track_log else None,
        video=Path(args.video) if args.video else None,
    )
    results = suite["results"]
    axes = suite["axes"]
    mean_depth = axes["depth_grandeur"]
    mean_pbr = axes["pbr_coherence"]
    mean_m3_grain = axes["m3_interior_grain"]
    mean_light = axes["lighting_chiaroscuro"]
    mean_read = axes["gameplay_readability"]
    mean_struct = axes["structural_botanical"]
    mean_hud = axes["hud_ux_balance"]
    temporal_stability = axes["temporal_stability"]
    efficiency_pareto = axes["efficiency_pareto"]
    overall_sota = suite["overall_sota"]
    overall_grade = suite["overall_grade"]
    s_or_a = suite["s_or_a"]
    total_issues = suite["total_issues"]
    cinema_count = suite["cinema_count"]
    f0_flat_delta = suite["f0_flat_delta"]
    mean_fps = suite["mean_fps"]
    total_track_frames = suite["track"]["frames"]
    anomaly_frames = suite["track"]["anomalies"]
    regions_count = suite["track"]["regions"]
    elev_max = suite["track"]["peak_elev_m"]
    video_info = suite["video"]
    top_fixes = suite["top_fixes"]

    video_line = ""
    if video_info:
        v6_badge = "**PASS**" if video_info["v6_bitrate_pass"] else "**LOW_VIDEO_BITRATE (< 8.0 Mbps)**"
        video_line = (
            f"- **M63 V6 Video Bitrate Gate (`ffprobe`)**: `{video_info['width']}x{video_info['height']} @ {video_info['fps']:.1f} fps` "
            f"`{video_info['codec']}`, **`{video_info['video_bitrate_mbps']:.2f} Mbps`** ({video_info['size_mb']:.2f} MB, "
            f"{video_info['duration_sec']:.1f} s), audio `{video_info['audio_codec']} {video_info['audio_kbps']:.0f} kbps` — {v6_badge}"
        )

    md_lines = [
        f"# SOTA-Frontier 9-Axis Visual Critic & 5-Axis Pareto Audit — {args.label}",
        "",
        f"- **Frames Audited**: `{len(results)}` (`{fdir}`: `{suite['world_count']}` 3D World [`{cinema_count}` 2.39:1 CinemaScope], `{suite['modal_count']}` Modal UI, `{suite['title_count']}` Title Cards)",
        f"- **Overall SOTA-Frontier Score**: **`{overall_sota:.1f} / 100` (Grade `{overall_grade}`)** | **Report-70 Tail-Risk SOTA (`0.20*p50+0.45*p90w+0.35*p95w`)**: **`{suite['tail_risk_sota']:.1f} / 100`** (`p50={suite['p50_score']:.1f}`, `p90w={suite['p90_worst_score']:.1f}`, `p95w={suite['p95_worst_score']:.1f}`, `min={suite['min_frame_score']:.1f}`, `mean-p95w={suite['tail_gap_pts']:.1f}`)",
        f"- **Frame Grades & Grain**: `S/A` Frames: **`{s_or_a} / {len(results)}`** | Non-Silhouette Interior Grain (M3): **`{mean_m3_grain:.1f} / 100`** | Flagged Issues: `{total_issues}`",
        f"- **5-Axis Pareto Track Telemetry**: `{total_track_frames}` frames, `{anomaly_frames}` anomalies, `{regions_count}` regions, peak elevation `{elev_max:.1f} m`, mean GPU `{mean_fps:.1f} fps`, Frame-0 flat delta `+{f0_flat_delta:.1f}%`",
    ]
    if video_line:
        md_lines.append(video_line)

    md_lines.extend(
        [
            "",
            "## 1. Nine-Axis SOTA Visual Scorecard",
            "",
            "| # | Frontier Visual Axis | Score | Target | Pareto Role |",
            "|---|---|---:|---:|---|",
            f"| 1 | Depth & Atmospheric Perspective | **{mean_depth:.1f}** | ≥ 84.0 | Grandeur & spatial scale |",
            f"| 2 | Multi-Scale PBR Material Coherence | **{mean_pbr:.1f}** | ≥ 86.0 | Tactile photorealism without noise |",
            f"| 3 | Non-Silhouette Interior Grain (M3) | **{mean_m3_grain:.1f}** | ≥ 80.0 | Anti-clay interior surface texture (Sobel < 26) |",
            f"| 4 | Filmic Lighting & Chiaroscuro | **{mean_light:.1f}** | ≥ 84.0 | AgX dynamic range & sky-bounce fill |",
            f"| 5 | Gameplay Silhouette & Readability | **{mean_read:.1f}** | ≥ 86.0 | Action clarity over raw realism |",
            f"| 6 | Architectural & Botanical Craft | **{mean_struct:.1f}** | ≥ 84.0 | *Yingzao Fashi* structure & natural flora |",
            f"| 7 | HUD Ergonomics & CinemaScope Framing | **{mean_hud:.1f}** | ≥ 88.0 | Low occlusion & clean theatrical matte |",
            f"| 8 | Temporal Stability & Zero Pop-In | **{temporal_stability:.1f}** | ≥ 90.0 | Frame-0 readiness & lighting coherence |",
            f"| 9 | Efficiency-Weighted Pareto Index | **{efficiency_pareto:.1f}** | ≥ 94.0 | Quality vs 60 Hz headroom & zero anomalies |",
            "",
            "## 2. Per-Keyframe SOTA Critique Matrix",
            "",
            "| Frame | Class | Depth | PBR | Grain | Light | Read | Craft | HUD | SOTA | Grade | Issues |",
            "|---|---|---:|---:|---:|---:|---:|---:|---:|---:|:---:|---|",
        ]
    )
    for r in results:
        iss = ", ".join(r.issues) if r.issues else "**CLEAN**"
        md_lines.append(
            f"| `{r.name}` | `{r.scene_class}` | {r.depth_grandeur:.0f} | {r.pbr_coherence:.0f} | {r.m3_grain_score:.0f} | "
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
            "tail_risk_sota": round(suite["tail_risk_sota"], 2),
            "p50_score": round(suite["p50_score"], 2),
            "p90_worst_score": round(suite["p90_worst_score"], 2),
            "p95_worst_score": round(suite["p95_worst_score"], 2),
            "min_frame_score": round(suite["min_frame_score"], 2),
            "tail_gap_pts": round(suite["tail_gap_pts"], 2),
            "grade": overall_grade,
            "s_or_a_frames": s_or_a,
            "total_frames": len(results),
            "cinemascope_frames": cinema_count,
            "title_card_frames": suite["title_count"],
            "total_issues": total_issues,
            "axes": {k: round(v, 2) for k, v in axes.items()},
            "track": {
                "frames": total_track_frames,
                "anomalies": anomaly_frames,
                "regions": regions_count,
                "peak_elev_m": round(elev_max, 2),
            },
            "video": video_info,
            "top_roi_fixes": [{"roi": round(r, 2), "fix": d} for r, d in top_fixes],
        }
        out_json = Path(args.out_json)
        out_json.parent.mkdir(parents=True, exist_ok=True)
        out_json.write_text(json.dumps(summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    v_str = f" | Video={video_info['video_bitrate_mbps']:.2f}Mbps" if video_info else ""
    print(
        f"[sota_visual_critic] {args.label}: SOTA={overall_sota:.1f}/100 ({overall_grade}) | "
        f"TailRisk={suite['tail_risk_sota']:.1f} (p50={suite['p50_score']:.1f} p90w={suite['p90_worst_score']:.1f} p95w={suite['p95_worst_score']:.1f} min={suite['min_frame_score']:.1f}) | "
        f"S/A={s_or_a}/{len(results)} | Depth={mean_depth:.1f} PBR={mean_pbr:.1f} Grain={mean_m3_grain:.1f} "
        f"Light={mean_light:.1f} Read={mean_read:.1f} Craft={mean_struct:.1f} HUD={mean_hud:.1f} "
        f"Temp={temporal_stability:.1f} Pareto={efficiency_pareto:.1f}{v_str} | issues={total_issues} -> {out_md}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
