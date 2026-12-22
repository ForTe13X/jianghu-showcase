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
from collections import deque
import glob
import json
import math
import os
import re
import shutil
import subprocess
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

import numpy as np
from PIL import Image

# Dual-Truth Critic V2 patterns for UiLocale::Zh dev-tag / engineering-jargon leak detection (VIS-19 / VIS-26).
ZH_DEV_TAG_RE = re.compile(
    r"(?:\(\s*M\d{1,3}(?:[\.\-–—~]+M?\d{1,3})?\s*\)|\bM\d{2,3}\b|\bPBR\+GI\b|\bSRTM\b|"
    r"\bWave\s*\d+[AB]?\b|\bKTX2\b|\bAABB\b|\bLOD\d?\b|\bGLB\b|\bArchViz\b)",
    re.IGNORECASE,
)
ZH_RAW_ENGLISH_PHRASE_RE = re.compile(r"\b[A-Za-z]{4,}(?:\s+[A-Za-z]{4,}){2,}\b")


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
    blown_rgb245_pct: float = 0.0
    blown_cluster_pct: float = 0.0
    max_flat_occlusion_pct: float = 0.0
    center_flat_occlusion_pct: float = 0.0
    hud_blown_pct: float = 0.0
    hud_edge_congestion: float = 0.0
    ui_overlap_count: int = 0
    zh_dev_tag_leaks: int = 0
    # Critic Advanced V3 (`ADV-01`, `ADV-02`, `ADV-07`) per-frame metrics
    hero_delta_l: float = 0.0
    hero_delta_e: float = 0.0
    hero_box_source: str = "center_roi"
    busy_grad24_pct: float = 0.0
    rest_area_tiles_pct: float = 0.0
    squint_std: float = 0.0
    modal_scrim_ratio: float | None = None
    lab_l_mean: float = 0.0
    lab_a_mean: float = 0.0
    lab_b_mean: float = 0.0
    lab_b_p90: float = 0.0
    color_cast_drift_lab: float = 0.0
    color_cast_ok: bool = True
    wcag_min_contrast: float | None = None
    wcag_fail_count: int = 0
    colorblind_min_delta_e: float | None = None
    colorblind_fail_count: int = 0
    issues: list[str] = field(default_factory=list)
    roi_fixes: list[tuple[float, str]] = field(default_factory=list)


def _largest_true_component_pct(mask_2d: np.ndarray) -> float:
    """Return the size of the largest 4-connected True region as % of total grid cells."""
    rows, cols = mask_2d.shape
    total = rows * cols
    if total == 0 or not np.any(mask_2d):
        return 0.0
    visited = np.zeros_like(mask_2d, dtype=bool)
    best = 0
    ys, xs = np.nonzero(mask_2d)
    for y0, x0 in zip(ys.tolist(), xs.tolist()):
        if visited[y0, x0]:
            continue
        q: deque[tuple[int, int]] = deque([(y0, x0)])
        visited[y0, x0] = True
        cnt = 0
        while q:
            cy, cx = q.popleft()
            cnt += 1
            for ny, nx in ((cy - 1, cx), (cy + 1, cx), (cy, cx - 1), (cy, cx + 1)):
                if 0 <= ny < rows and 0 <= nx < cols and mask_2d[ny, nx] and not visited[ny, nx]:
                    visited[ny, nx] = True
                    q.append((ny, nx))
        if cnt > best:
            best = cnt
    return (best / total) * 100.0


def analyze_blown_highlights_rgb245(arr_full: np.ndarray) -> tuple[float, float]:
    """
    Full-frame (un-cropped) blown-highlight whiteout audit (`RGB > 245` on all 3 channels).
    Returns `(blown_rgb245_pct, largest_blown_cluster_pct)` so clipped Qinghe signboards or
    plaza VFX whiteout domes cannot hide behind full-frame averages or HUD crops.
    """
    thresh = 245.0 / 255.0
    blown_mask = (arr_full[..., 0] > thresh) & (arr_full[..., 1] > thresh) & (arr_full[..., 2] > thresh)
    blown_pct = float(np.mean(blown_mask) * 100.0)
    h, w = blown_mask.shape
    bh = (h // 16) * 16
    bw = (w // 16) * 16
    if bh < 16 or bw < 16:
        return blown_pct, blown_pct
    tiles = blown_mask[:bh, :bw].reshape(bh // 16, 16, bw // 16, 16)
    tile_blown = np.mean(tiles, axis=(1, 3)) >= 0.70
    cluster_pct = _largest_true_component_pct(tile_blown)
    return blown_pct, cluster_pct


def analyze_flat_occlusion(luma_full: np.ndarray, *, is_cinemascope: bool) -> tuple[float, float]:
    """
    Detect near-camera flat occlusion (e.g. un-culled clay head/wall blocking ArchViz camera).
    Excludes 2.39:1 CinemaScope letterbox bars and upper sky band (top 16%) when measuring
    contiguous low-variance blobs, plus evaluates central 60% action-ROI flatness.
    """
    h, w = luma_full.shape
    if is_cinemascope:
        active = luma_full[int(h * 0.136) : int(h * 0.864), :]
    else:
        active = luma_full
    ah, aw = active.shape
    # Exclude upper sky strip (16%) for contiguous non-sky blob check
    body = active[int(ah * 0.16) :, :]
    bh = (body.shape[0] // 16) * 16
    bw = (body.shape[1] // 16) * 16
    if bh < 16 or bw < 16:
        return 0.0, 0.0
    blocks = body[:bh, :bw].reshape(bh // 16, 16, bw // 16, 16)
    b_std = np.std(blocks, axis=(1, 3))
    b_mean = np.mean(blocks, axis=(1, 3))
    # Pure black letterbox/obsidian matte is handled by title-card / cinemascope detectors;
    # near-camera occluders are non-trivial flat surfaces (std < 0.015).
    flat_tiles = (b_std < 0.015) & (b_mean > 0.03)
    max_blob_pct = _largest_true_component_pct(flat_tiles)

    # Central 60% action ROI flat-occlusion ratio
    roi = active[int(ah * 0.20) : int(ah * 0.80), int(aw * 0.20) : int(aw * 0.80)]
    rh = (roi.shape[0] // 16) * 16
    rw = (roi.shape[1] // 16) * 16
    if rh < 16 or rw < 16:
        return max_blob_pct, 0.0
    rblocks = roi[:rh, :rw].reshape(rh // 16, 16, rw // 16, 16)
    r_std = np.std(rblocks, axis=(1, 3))
    r_mean = np.mean(rblocks, axis=(1, 3))
    center_flat_pct = float(np.mean((r_std < 0.015) & (r_mean > 0.03)) * 100.0)
    return max_blob_pct, center_flat_pct


def analyze_full_frame_hud_bands(
    arr_full: np.ndarray, luma_full: np.ndarray, *, is_cinemascope: bool
) -> tuple[float, float]:
    """
    Un-cropped HUD band audit (top 12% + bottom 16% strips) catching clipped whiteout HUD
    backgrounds (`RGB > 245`) and severe text/badge edge congestion.
    """
    if is_cinemascope:
        return 0.0, 0.0
    h, _w = luma_full.shape
    top_h = max(8, int(h * 0.12))
    bot_y = min(h - 8, int(h * 0.84))
    bands_rgb = [arr_full[:top_h, :, :], arr_full[bot_y:, :, :]]
    bands_luma = [luma_full[:top_h, :], luma_full[bot_y:, :]]

    thresh = 245.0 / 255.0
    blown_fracs = [
        float(np.mean((b[..., 0] > thresh) & (b[..., 1] > thresh) & (b[..., 2] > thresh)) * 100.0)
        for b in bands_rgb
    ]
    hud_blown_pct = max(blown_fracs)

    congestions: list[float] = []
    for bl in bands_luma:
        if bl.shape[0] < 4 or bl.shape[1] < 4:
            continue
        gx = bl[1:-1, 2:] - bl[1:-1, :-2]
        gy = bl[2:, 1:-1] - bl[:-2, 1:-1]
        strong_edges = np.hypot(gx, gy) > 0.30
        congestions.append(float(np.mean(strong_edges)))
    hud_edge_congestion = max(congestions) if congestions else 0.0
    return hud_blown_pct, hud_edge_congestion


def _normalize_box_rect(box: dict[str, Any], idx: int) -> tuple[str, int, float, float, float, float]:
    box_id = str(box.get("id") or box.get("label") or f"box_{idx}")
    layer = int(box.get("layer", 0))
    if all(k in box for k in ("x0", "y0", "x1", "y1")):
        x0, y0, x1, y1 = float(box["x0"]), float(box["y0"]), float(box["x1"]), float(box["y1"])
    elif all(k in box for k in ("left", "top", "right", "bottom")):
        x0, y0, x1, y1 = float(box["left"]), float(box["top"]), float(box["right"]), float(box["bottom"])
    else:
        x0 = float(box.get("x", 0.0))
        y0 = float(box.get("y", 0.0))
        x1 = x0 + float(box.get("w", box.get("width", 0.0)))
        y1 = y0 + float(box.get("h", box.get("height", 0.0)))
    return box_id, layer, min(x0, x1), min(y0, y1), max(x0, x1), max(y0, y1)


def check_ui_box_overlaps(
    ui_boxes: list[dict[str, Any]] | None,
    *,
    min_overlap_px: float = 2.0,
) -> list[dict[str, Any]]:
    """Exact pairwise 2D AABB overlap detector for full-frame HUD/World-Map UI rectangles."""
    if not ui_boxes:
        return []
    rects = [_normalize_box_rect(b, i) for i, b in enumerate(ui_boxes)]
    overlaps: list[dict[str, Any]] = []
    n = len(rects)
    for i in range(n):
        id_a, layer_a, ax0, ay0, ax1, ay1 = rects[i]
        for j in range(i + 1, n):
            id_b, layer_b, bx0, by0, bx1, by1 = rects[j]
            if layer_a != layer_b:
                continue
            ox = min(ax1, bx1) - max(ax0, bx0)
            oy = min(ay1, by1) - max(ay0, by0)
            if ox >= min_overlap_px and oy >= min_overlap_px:
                overlaps.append(
                    {
                        "a": id_a,
                        "b": id_b,
                        "layer": layer_a,
                        "overlap_w": round(ox, 1),
                        "overlap_h": round(oy, 1),
                        "overlap_area": round(ox * oy, 1),
                    }
                )
    return overlaps


def check_zh_locale_dev_tag_leaks(
    texts: list[str] | list[dict[str, Any]] | None,
    *,
    locale: str = "zh",
) -> list[dict[str, str]]:
    """
    Detect dev-milestone tags (`(M96)`, `M91`, `PBR+GI`, `SRTM`, `Wave 5B`, `KTX2`, `ArchViz`)
    and multi-word raw English leaks inside player-facing `UiLocale::Zh` strings (VIS-19).
    """
    if not texts:
        return []
    loc = locale.strip().lower()
    if loc not in ("zh", "zh-cn", "zh_cn", "uilocale::zh", "chinese"):
        return []
    leaks: list[dict[str, str]] = []
    for idx, item in enumerate(texts):
        if isinstance(item, dict):
            item_loc = str(item.get("locale", locale)).strip().lower()
            if item_loc not in ("zh", "zh-cn", "zh_cn", "uilocale::zh", "chinese"):
                continue
            src = str(item.get("id") or item.get("source") or f"ui_text_{idx}")
            text = str(item.get("text") or item.get("label") or "")
        else:
            src = f"ui_text_{idx}"
            text = str(item)
        if not text:
            continue
        for m in ZH_DEV_TAG_RE.finditer(text):
            leaks.append({"source": src, "kind": "DEV_TAG", "match": m.group(0), "snippet": text[:100]})
        for m in ZH_RAW_ENGLISH_PHRASE_RE.finditer(text):
            leaks.append({"source": src, "kind": "EN_LEAK", "match": m.group(0), "snippet": text[:100]})
    return leaks


# ---------------------------------------------------------------------------
# Critic Advanced V3 (`ADV-01`, `ADV-02`, `ADV-03`, `ADV-06`, `ADV-07`)
# Grounded in `kevintngo/game-dev-guide` + *The Last Lantern* case study.
# ---------------------------------------------------------------------------

# Vienot (1999) / Brettel linear-sRGB color-vision deficiency simulation matrices.
_DEUTERANOPIA_LIN_MAT = np.array(
    [
        [0.367322, 0.860646, -0.227968],
        [0.280085, 0.672501, 0.047413],
        [-0.011820, 0.042940, 0.968881],
    ],
    dtype=np.float64,
)
_PROTANOPIA_LIN_MAT = np.array(
    [
        [0.152286, 1.052583, -0.204868],
        [0.114503, 0.786281, 0.099216],
        [-0.003882, -0.048116, 1.051998],
    ],
    dtype=np.float64,
)


def srgb_to_linear_np(rgb: np.ndarray) -> np.ndarray:
    """Exact IEC 61966-2-1 sRGB `[0, 1]` -> linear RGB conversion."""
    arr = np.clip(np.asarray(rgb, dtype=np.float64), 0.0, 1.0)
    return np.where(arr <= 0.04045, arr / 12.92, ((arr + 0.055) / 1.055) ** 2.4)


def linear_to_srgb_np(lin: np.ndarray) -> np.ndarray:
    """Exact IEC 61966-2-1 linear RGB `[0, 1]` -> sRGB conversion."""
    arr = np.clip(np.asarray(lin, dtype=np.float64), 0.0, 1.0)
    return np.where(arr <= 0.0031308, arr * 12.92, 1.055 * np.power(arr, 1.0 / 2.4) - 0.055)


def srgb_to_lab_np(rgb: np.ndarray) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Exact D65 sRGB `[0, 1]` -> CIE L*a*b* conversion."""
    lin = srgb_to_linear_np(rgb)
    x = lin[..., 0] * 0.4124564 + lin[..., 1] * 0.3575761 + lin[..., 2] * 0.1804375
    y = lin[..., 0] * 0.2126729 + lin[..., 1] * 0.7151522 + lin[..., 2] * 0.0721750
    z = lin[..., 0] * 0.0193339 + lin[..., 1] * 0.1191920 + lin[..., 2] * 0.9503041

    def _f(t: np.ndarray) -> np.ndarray:
        return np.where(t > 0.008856, np.cbrt(t), 7.787 * t + 16.0 / 116.0)

    fx = _f(x / 0.95047)
    fy = _f(y / 1.00000)
    fz = _f(z / 1.08883)
    l_star = 116.0 * fy - 16.0
    a_star = 500.0 * (fx - fy)
    b_star = 200.0 * (fy - fz)
    return l_star, a_star, b_star


def _normalize_rgb_triplet(rgb: Any) -> np.ndarray:
    arr = np.asarray(rgb, dtype=np.float64).reshape(3)
    if float(np.max(arr)) > 1.0:
        arr = arr / 255.0
    return np.clip(arr, 0.0, 1.0)


def wcag_relative_luminance(rgb: Any) -> float:
    """Exact WCAG 2.2 relative luminance `Y = 0.2126 R + 0.7152 G + 0.0722 B` in linear sRGB."""
    lin = srgb_to_linear_np(_normalize_rgb_triplet(rgb))
    return float(0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2])


def wcag_contrast_ratio(rgb_a: Any, rgb_b: Any) -> float:
    """Exact WCAG 2.2 contrast ratio `(L_hi + 0.05) / (L_lo + 0.05)` in `[1.0, 21.0]`."""
    la = wcag_relative_luminance(rgb_a)
    lb = wcag_relative_luminance(rgb_b)
    hi, lo = max(la, lb), min(la, lb)
    return float((hi + 0.05) / (lo + 0.05))


def simulate_cvd_srgb(rgb: Any, mode: str) -> np.ndarray:
    """Transform sRGB triplet `[0, 1]` or `[0, 255]` through Vienot-Brettel deuteranopia/protanopia."""
    lin = srgb_to_linear_np(_normalize_rgb_triplet(rgb))
    mat = _DEUTERANOPIA_LIN_MAT if mode == "deuteranopia" else _PROTANOPIA_LIN_MAT
    sim_lin = np.clip(mat @ lin, 0.0, 1.0)
    return linear_to_srgb_np(sim_lin)


def analyze_figure_ground_hierarchy(
    arr_full: np.ndarray,
    luma_full: np.ndarray,
    *,
    lab_full: tuple[np.ndarray, np.ndarray, np.ndarray] | None = None,
    hero_box: dict[str, Any] | list[float] | tuple[float, float, float, float] | None = None,
    is_modal: bool = False,
    is_story_modal: bool = False,
    is_cinemascope: bool = False,
    world_median_l: float | None = None,
    modal_bg_box: dict[str, Any] | list[float] | tuple[float, float, float, float] | None = None,
) -> dict[str, Any]:
    """
    ADV-01: Hero Figure-Ground & Value-Hierarchy ("Squint Test") Analyzer.
    Measures:
      - Hero/focal-vs-surrounding-ring CIE Lab `|dL*|` and `dE76` separation
      - High-frequency clutter fraction (`busy_grad24_pct`, gradient > 24/255)
      - Calm rest-area tile fraction (`rest_area_tiles_pct`, 32x32 tiles with mean grad < 10/255)
      - Low-pass 48x27 squint-test tonal grouping std (`squint_std`)
      - Modal/story backdrop scrim dimming ratio (`L*_bg_modal / world_median_l`)
    """
    h, w, _ = arr_full.shape
    l_star, a_star, b_star = lab_full if lab_full is not None else srgb_to_lab_np(arr_full)

    if hero_box is not None:
        hero_src = "explicit"
        if isinstance(hero_box, dict):
            _, _, hx0, hy0, hx1, hy1 = _normalize_box_rect(hero_box, 0)
        else:
            hx0, hy0, hx1, hy1 = [float(v) for v in hero_box]
        ix0 = max(0, min(w - 2, int(round(hx0))))
        iy0 = max(0, min(h - 2, int(round(hy0))))
        ix1 = max(ix0 + 2, min(w, int(round(hx1))))
        iy1 = max(iy0 + 2, min(h, int(round(hy1))))
        pad_x = max(16, int((ix1 - ix0) * 0.9))
        pad_y = max(16, int((iy1 - iy0) * 0.9))
    else:
        hero_src = "center_roi"
        half_w = max(12, int(w * 0.025))
        half_h = max(12, int(h * 0.044))
        cx, cy = w // 2, h // 2
        ix0, ix1 = max(0, cx - half_w), min(w, cx + half_w)
        iy0, iy1 = max(0, cy - half_h), min(h, cy + half_h)
        pad_x = max(24, half_w * 2)
        pad_y = max(24, half_h * 2)

    rx0, rx1 = max(0, ix0 - pad_x), min(w, ix1 + pad_x)
    ry0, ry1 = max(0, iy0 - pad_y), min(h, iy1 + pad_y)
    ring_mask = np.ones((ry1 - ry0, rx1 - rx0), dtype=bool)
    ring_mask[iy0 - ry0 : iy1 - ry0, ix0 - rx0 : ix1 - rx0] = False

    hero_l = float(np.mean(l_star[iy0:iy1, ix0:ix1]))
    hero_a = float(np.mean(a_star[iy0:iy1, ix0:ix1]))
    hero_b = float(np.mean(b_star[iy0:iy1, ix0:ix1]))

    if np.any(ring_mask):
        ring_l = float(np.mean(l_star[ry0:ry1, rx0:rx1][ring_mask]))
        ring_a = float(np.mean(a_star[ry0:ry1, rx0:rx1][ring_mask]))
        ring_b = float(np.mean(b_star[ry0:ry1, rx0:rx1][ring_mask]))
    else:
        ring_l, ring_a, ring_b = hero_l, hero_a, hero_b

    hero_delta_l = abs(hero_l - ring_l)
    hero_delta_e = math.sqrt((hero_l - ring_l) ** 2 + (hero_a - ring_a) ** 2 + (hero_b - ring_b) ** 2)

    # Active viewport for squint & clutter audit
    if is_cinemascope:
        active_luma = luma_full[int(h * 0.136) : int(h * 0.864), :]
    else:
        active_luma = luma_full

    gray255 = active_luma * 255.0
    gx = np.abs(np.diff(gray255, axis=1))[:-1, :]
    gy = np.abs(np.diff(gray255, axis=0))[:, :-1]
    grad = np.hypot(gx, gy)
    busy_grad24_pct = float(np.mean(grad > 24.0) * 100.0) if grad.size else 0.0

    gh, gw = grad.shape
    tile = 32 if (gh >= 64 and gw >= 64) else 16
    h_t = (gh // tile) * tile
    w_t = (gw // tile) * tile
    if h_t >= tile and w_t >= tile:
        tiles = grad[:h_t, :w_t].reshape(h_t // tile, tile, w_t // tile, tile).mean(axis=(1, 3))
        rest_area_tiles_pct = float(np.mean(tiles < 10.0) * 100.0)
    else:
        rest_area_tiles_pct = 0.0

    # Squint test: low-pass 48x27 tonal grouping std
    small = np.asarray(
        Image.fromarray(np.clip(gray255, 0, 255).astype(np.uint8), "L").resize((48, 27), Image.Resampling.BILINEAR),
        dtype=np.float32,
    )
    squint_std = float(np.std(small))

    # Modal dimming scrim check (`L*_bg_modal <= 0.65 * L*_world_median`)
    modal_scrim_ratio: float | None = None
    if is_modal or is_story_modal or (modal_bg_box is not None):
        if modal_bg_box is not None:
            if isinstance(modal_bg_box, dict):
                _, _, mx0, my0, mx1, my1 = _normalize_box_rect(modal_bg_box, 0)
            else:
                mx0, my0, mx1, my1 = [float(v) for v in modal_bg_box]
            bx0, bx1 = max(0, int(round(mx0))), min(w, int(round(mx1)))
            by0, by1 = max(0, int(round(my0))), min(h, int(round(my1)))
            bg_l = float(np.median(l_star[by0:by1, bx0:bx1])) if (bx1 > bx0 and by1 > by0) else float(np.median(l_star))
        else:
            # Sample outer left/right world margin strips behind modal cards
            left_strip = l_star[int(h * 0.15) : int(h * 0.72), : max(8, int(w * 0.22))]
            right_strip = l_star[int(h * 0.15) : int(h * 0.52), int(w * 0.78) :]
            bg_l = float(np.median(np.concatenate([left_strip.ravel(), right_strip.ravel()])))
        ref_l = float(world_median_l) if (world_median_l is not None and world_median_l > 1.0) else 45.0
        modal_scrim_ratio = round(bg_l / max(ref_l, 1.0), 4)

    return {
        "hero_box_source": hero_src,
        "hero_delta_l": round(hero_delta_l, 2),
        "hero_delta_e": round(hero_delta_e, 2),
        "hero_l": round(hero_l, 2),
        "ring_l": round(ring_l, 2),
        "busy_grad24_pct": round(busy_grad24_pct, 2),
        "rest_area_tiles_pct": round(rest_area_tiles_pct, 2),
        "squint_std": round(squint_std, 2),
        "modal_scrim_ratio": modal_scrim_ratio,
    }


def analyze_cie_lab_color_cast(
    arr_full: np.ndarray,
    *,
    lab_full: tuple[np.ndarray, np.ndarray, np.ndarray] | None = None,
    art_style: str = "song_photoreal",
    target_lab: tuple[float, float] | list[float] | None = None,
) -> dict[str, Any]:
    """
    ADV-02: Per-Style CIE Lab Color-Cast & White-Balance Gate (*The Last Lantern* Step 9).
    Enforces style-calibrated `(mean a*, mean b*, p90 b*)` corridors and optional target-biome drift.
    """
    l_star, a_star, b_star = lab_full if lab_full is not None else srgb_to_lab_np(arr_full)
    l_mean = float(np.mean(l_star))
    a_mean = float(np.mean(a_star))
    b_mean = float(np.mean(b_star))
    b_p90 = float(np.percentile(b_star, 90))

    is_guoman = art_style.strip().lower() == "guoman_huijuan"
    max_abs_a = 10.0 if is_guoman else 8.0
    max_abs_b = 18.0 if is_guoman else 14.0
    max_p90_b = 32.0 if is_guoman else 28.0

    drift = 0.0
    if target_lab is not None and len(target_lab) >= 2:
        ta, tb = float(target_lab[0]), float(target_lab[1])
        drift = math.sqrt((a_mean - ta) ** 2 + (b_mean - tb) ** 2)

    reasons: list[str] = []
    if abs(a_mean) > max_abs_a:
        reasons.append(f"a*={a_mean:+.1f} (|a*|>{max_abs_a:.0f})")
    if abs(b_mean) > max_abs_b:
        reasons.append(f"b*={b_mean:+.1f} (|b*|>{max_abs_b:.0f})")
    if b_p90 > max_p90_b:
        reasons.append(f"p90_b*={b_p90:+.1f} (>{max_p90_b:.0f})")
    if drift > 12.0:
        reasons.append(f"target_drift={drift:.1f} (>12.0)")

    return {
        "lab_l_mean": round(l_mean, 2),
        "lab_a_mean": round(a_mean, 2),
        "lab_b_mean": round(b_mean, 2),
        "lab_b_p90": round(b_p90, 2),
        "color_cast_drift_lab": round(drift, 2),
        "ok": len(reasons) == 0,
        "reasons": reasons,
    }


def analyze_frame_budget_telemetry(
    *,
    track_rows: list[dict[str, Any]] | None = None,
    perf_telemetry: dict[str, Any] | None = None,
    target_fps: float = 60.0,
    max_p95_us: int | None = None,
    max_p99_us: int | None = None,
    max_hitch_gt_33ms_pct: float = 1.0,
    strict_perf: bool = False,
) -> dict[str, Any]:
    """
    ADV-03: Live Frame-Budget & Tail-Latency Gate (`P50 / P95 / P99 / hitch_gt_33ms_pct`).
    Eliminates the legacy `mean_fps == 0 -> 96.0` blindspot: missing telemetry is explicitly
    `UNMEASURED` (and fails under `strict_perf=True`), and tail spikes fail even at high mean FPS.
    """
    p95_limit = max_p95_us if max_p95_us is not None else (16_667 if target_fps >= 55.0 else 33_333)
    p99_limit = max_p99_us if max_p99_us is not None else (25_000 if target_fps >= 55.0 else 45_000)

    samples_us: list[float] = []
    if perf_telemetry:
        if isinstance(perf_telemetry.get("frame_times_us"), list):
            samples_us.extend(float(v) for v in perf_telemetry["frame_times_us"] if float(v) > 0.0)
        elif isinstance(perf_telemetry.get("frame_times_ms"), list):
            samples_us.extend(float(v) * 1000.0 for v in perf_telemetry["frame_times_ms"] if float(v) > 0.0)
    if track_rows:
        for rec in track_rows:
            if "frame_time_us" in rec and float(rec["frame_time_us"]) > 0.0:
                samples_us.append(float(rec["frame_time_us"]))
            elif "frame_time_ms" in rec and float(rec["frame_time_ms"]) > 0.0:
                samples_us.append(float(rec["frame_time_ms"]) * 1000.0)
            elif "fps" in rec and float(rec["fps"]) > 1.0:
                samples_us.append(1_000_000.0 / float(rec["fps"]))

    measured = False
    p50_us = 0
    p95_us = 0
    p99_us = 0
    hitch_pct = 0.0
    mean_fps = 0.0
    sample_count = len(samples_us)

    if samples_us:
        arr = np.sort(np.asarray(samples_us, dtype=np.float64))
        measured = True
        p50_us = int(round(float(np.percentile(arr, 50))))
        p95_us = int(round(float(np.percentile(arr, 95))))
        p99_us = int(round(float(np.percentile(arr, 99))))
        hitch_pct = round(float(np.mean(arr > 33_333.0) * 100.0), 3)
        mean_us = float(np.mean(arr))
        mean_fps = round(1_000_000.0 / max(mean_us, 1.0), 2)
    elif perf_telemetry and perf_telemetry.get("frame_time_p95_us"):
        measured = True
        p50_us = int(perf_telemetry.get("frame_time_p50_us", perf_telemetry["frame_time_p95_us"]))
        p95_us = int(perf_telemetry["frame_time_p95_us"])
        p99_us = int(perf_telemetry.get("frame_time_p99_us", p95_us))
        frame_cnt = max(1, int(perf_telemetry.get("frame_count", 1)))
        sample_count = frame_cnt
        if "hitch_gt_33ms_pct" in perf_telemetry:
            hitch_pct = round(float(perf_telemetry["hitch_gt_33ms_pct"]), 3)
        elif "hitch_count_gt_33ms" in perf_telemetry:
            hitch_pct = round((float(perf_telemetry["hitch_count_gt_33ms"]) / frame_cnt) * 100.0, 3)
        else:
            hitch_pct = 0.0
        mean_fps = round(1_000_000.0 / max(float(p50_us), 1.0), 2)

    if not measured:
        return {
            "measured": False,
            "status": "UNMEASURED_STRICT_FAIL" if strict_perf else "UNMEASURED",
            "passed": not strict_perf,
            "sample_count": 0,
            "mean_fps": 0.0,
            "frame_time_p50_us": 0,
            "frame_time_p95_us": 0,
            "frame_time_p99_us": 0,
            "hitch_gt_33ms_pct": 0.0,
            "limits": {
                "max_p95_us": p95_limit,
                "max_p99_us": p99_limit,
                "max_hitch_gt_33ms_pct": max_hitch_gt_33ms_pct,
            },
            "violations": ["UNMEASURED_PERF_TELEMETRY"] if strict_perf else [],
        }

    violations: list[str] = []
    if p95_us > p95_limit:
        violations.append(f"P95={p95_us}us>{p95_limit}us")
    if p99_us > p99_limit:
        violations.append(f"P99={p99_us}us>{p99_limit}us")
    if hitch_pct > max_hitch_gt_33ms_pct:
        violations.append(f"hitch_gt_33ms={hitch_pct:.2f}%>{max_hitch_gt_33ms_pct:.2f}%")

    return {
        "measured": True,
        "status": "MEASURED_PASS" if not violations else "FRAME_BUDGET_TAIL_HITCH",
        "passed": len(violations) == 0,
        "sample_count": sample_count,
        "mean_fps": mean_fps,
        "frame_time_p50_us": p50_us,
        "frame_time_p95_us": p95_us,
        "frame_time_p99_us": p99_us,
        "hitch_gt_33ms_pct": hitch_pct,
        "limits": {
            "max_p95_us": p95_limit,
            "max_p99_us": p99_limit,
            "max_hitch_gt_33ms_pct": max_hitch_gt_33ms_pct,
        },
        "violations": violations,
    }


def analyze_temporal_zfight_flicker(
    frames: list[np.ndarray],
    *,
    camera_deltas: list[dict[str, float]] | None = None,
    diff_thresh: float = 18.0,
    max_flicker_pct: float = 1.5,
) -> dict[str, Any]:
    """
    ADV-06: Localized 3-Frame Temporal Z-Fighting / Shadow-Acne Flicker Detector.
    Flags 8x8 blocks where >=25% of pixels oscillate in opposite sign across `(t-1, t, t+1)`
    with `|dI| > diff_thresh` on near-static camera triples (`rot_deg < 1.0`, `move_m < 0.2`).
    """
    if len(frames) < 3:
        return {
            "evaluated": False,
            "triples_checked": 0,
            "flicker_block_pct": 0.0,
            "max_flicker_pct": max_flicker_pct,
            "passed": True,
            "issue": None,
        }

    grays: list[np.ndarray] = []
    for f in frames:
        arr = np.asarray(f, dtype=np.float32)
        if arr.max() <= 1.0 + 1e-4:
            arr = arr * 255.0
        if arr.ndim == 3:
            g = 0.2126 * arr[..., 0] + 0.7152 * arr[..., 1] + 0.0722 * arr[..., 2]
        else:
            g = arr
        grays.append(g)

    worst_pct = 0.0
    checked = 0
    for idx in range(1, len(grays) - 1):
        if camera_deltas is not None and idx < len(camera_deltas):
            cd = camera_deltas[idx]
            if abs(float(cd.get("rot_deg", 0.0))) >= 1.0 or abs(float(cd.get("move_m", 0.0))) >= 0.2:
                continue
        g0, g1, g2 = grays[idx - 1], grays[idx], grays[idx + 1]
        if g0.shape != g1.shape or g1.shape != g2.shape:
            continue
        checked += 1
        d1 = g1 - g0
        d2 = g2 - g1
        osc = (d1 * d2 < 0.0) & (np.abs(d1) > diff_thresh) & (np.abs(d2) > diff_thresh)
        h, w = osc.shape
        bh, bw = (h // 8) * 8, (w // 8) * 8
        if bh < 8 or bw < 8:
            continue
        blocks = osc[:bh, :bw].reshape(bh // 8, 8, bw // 8, 8)
        block_osc = np.mean(blocks, axis=(1, 3)) >= 0.25
        pct = float(np.mean(block_osc) * 100.0)
        if pct > worst_pct:
            worst_pct = pct

    passed = worst_pct <= max_flicker_pct
    return {
        "evaluated": checked > 0,
        "triples_checked": checked,
        "flicker_block_pct": round(worst_pct, 3),
        "max_flicker_pct": max_flicker_pct,
        "passed": passed,
        "issue": None if passed else f"TEMPORAL_ZFIGHT_FLICKER({worst_pct:.2f}%>{max_flicker_pct:.1f}%)",
    }


def check_perspective_depth_ratio(
    near_m: float,
    far_m: float,
    *,
    max_ratio: float = 40_000.0,
) -> dict[str, Any]:
    """ADV-06 static check ensuring perspective `far / near <= max_ratio` (prevents Z-fighting)."""
    if near_m <= 0.0 or far_m <= near_m:
        return {"ok": False, "ratio": float("inf"), "max_ratio": max_ratio, "reason": "INVALID_NEAR_FAR"}
    ratio = float(far_m) / float(near_m)
    ok = ratio <= max_ratio
    return {
        "ok": ok,
        "near_m": float(near_m),
        "far_m": float(far_m),
        "ratio": round(ratio, 1),
        "max_ratio": max_ratio,
        "reason": None if ok else f"PERSPECTIVE_DEPTH_RATIO({ratio:.0f}>{max_ratio:.0f})",
    }


def audit_render_pitfall_config(render_cfg: dict[str, Any] | None) -> dict[str, Any]:
    """ADV-06 static render-config pitfall audit (depth ratio + cutout foliage AlphaMode)."""
    if not render_cfg:
        return {"evaluated": False, "passed": True, "ratio": 0.0, "alpha_blend_foliage_count": 0, "violations": []}
    violations: list[str] = []
    near_m = float(render_cfg.get("perspective_near_m", 0.15))
    far_m = float(render_cfg.get("perspective_far_m", 4500.0))
    max_ratio = float(render_cfg.get("max_perspective_far_near_ratio", 40_000.0))
    depth = check_perspective_depth_ratio(near_m, far_m, max_ratio=max_ratio)
    if not depth["ok"] and depth["reason"]:
        violations.append(depth["reason"])
    blend_foliage = int(render_cfg.get("alpha_blend_foliage_count", 0))
    if blend_foliage > 0:
        violations.append(f"ALPHA_BLEND_FOLIAGE({blend_foliage})")
    return {
        "evaluated": True,
        "passed": len(violations) == 0,
        "ratio": depth["ratio"],
        "alpha_blend_foliage_count": blend_foliage,
        "violations": violations,
    }


def analyze_wcag_ui_contrast(
    arr_full: np.ndarray,
    ui_boxes: list[dict[str, Any]] | None,
    *,
    min_normal_cr: float = 4.5,
    min_large_cr: float = 3.0,
    strict_all_boxes: bool = False,
) -> dict[str, Any]:
    """
    ADV-07: WCAG 2.2 Relative-Luminance Contrast Audit on UI boxes.
    Supports explicit `fg_rgb`/`bg_rgb` swatches OR direct pixel sampling inside `arr_full`.
    """
    if not ui_boxes:
        return {"checked": 0, "min_contrast": None, "failures": []}
    h, w, _ = arr_full.shape
    lin_full = srgb_to_linear_np(arr_full)
    rel_lum_full = 0.2126 * lin_full[..., 0] + 0.7152 * lin_full[..., 1] + 0.0722 * lin_full[..., 2]

    checked = 0
    min_cr: float | None = None
    failures: list[dict[str, Any]] = []
    for idx, box in enumerate(ui_boxes):
        if box.get("check_contrast") is False:
            continue
        box_id, _layer, x0, y0, x1, y1 = _normalize_box_rect(box, idx)
        is_large = bool(box.get("is_large")) or float(box.get("font_px", 16.0)) >= 24.0
        req_cr = min_large_cr if is_large else min_normal_cr

        if "fg_rgb" in box and "bg_rgb" in box:
            cr = wcag_contrast_ratio(box["fg_rgb"], box["bg_rgb"])
        else:
            wants_sample = (
                strict_all_boxes
                or bool(box.get("check_contrast"))
                or bool(box.get("text"))
                or str(box.get("kind", "")).lower() in ("text", "label", "button", "card", "choice", "hud_text")
            )
            if not wants_sample:
                continue
            ix0, iy0 = max(0, int(round(x0))), max(0, int(round(y0)))
            ix1, iy1 = min(w, int(round(x1))), min(h, int(round(y1)))
            if ix1 - ix0 < 4 or iy1 - iy0 < 4:
                continue
            patch = rel_lum_full[iy0:iy1, ix0:ix1]
            if float(np.median(patch)) > 0.5:
                bg_l = float(np.percentile(patch, 80))
                fg_l = float(np.percentile(patch, 2))
            else:
                bg_l = float(np.percentile(patch, 20))
                fg_l = float(np.percentile(patch, 98))
            hi, lo = max(fg_l, bg_l), min(fg_l, bg_l)
            cr = float((hi + 0.05) / (lo + 0.05))

        checked += 1
        if min_cr is None or cr < min_cr:
            min_cr = cr
        if cr < req_cr:
            failures.append(
                {
                    "id": box_id,
                    "contrast_ratio": round(cr, 2),
                    "required_ratio": req_cr,
                    "is_large": is_large,
                }
            )
    return {
        "checked": checked,
        "min_contrast": round(min_cr, 2) if min_cr is not None else None,
        "failures": failures,
    }


def check_colorblind_separability(
    status_pairs: list[dict[str, Any]] | None,
    *,
    min_delta_e: float = 15.0,
) -> dict[str, Any]:
    """
    ADV-07: Vienot-Brettel Deuteranopia & Protanopia Status-Color Separability Audit.
    Requires `min(deut_dE76, prot_dE76) >= min_delta_e` unless `distinct_icon=True` (non-color-only).
    """
    if not status_pairs:
        return {"checked": 0, "min_delta_e": None, "failures": []}
    checked = 0
    worst_de: float | None = None
    failures: list[dict[str, Any]] = []
    for idx, pair in enumerate(status_pairs):
        pid = str(pair.get("id") or f"pair_{idx}")
        if bool(pair.get("distinct_icon", False)):
            checked += 1
            continue
        rgb_a = _normalize_rgb_triplet(pair["a_rgb"])
        rgb_b = _normalize_rgb_triplet(pair["b_rgb"])
        pair_min_de = float("inf")
        worst_mode = "deuteranopia"
        for mode in ("deuteranopia", "protanopia"):
            sa = simulate_cvd_srgb(rgb_a, mode)
            sb = simulate_cvd_srgb(rgb_b, mode)
            la, aa, ba = srgb_to_lab_np(sa.reshape(1, 1, 3))
            lb, ab, bb = srgb_to_lab_np(sb.reshape(1, 1, 3))
            de = math.sqrt(
                float((la[0, 0] - lb[0, 0]) ** 2 + (aa[0, 0] - ab[0, 0]) ** 2 + (ba[0, 0] - bb[0, 0]) ** 2)
            )
            if de < pair_min_de:
                pair_min_de = de
                worst_mode = mode
        checked += 1
        if worst_de is None or pair_min_de < worst_de:
            worst_de = pair_min_de
        if pair_min_de < min_delta_e:
            failures.append(
                {
                    "id": pid,
                    "mode": worst_mode,
                    "delta_e": round(pair_min_de, 2),
                    "required_delta_e": min_delta_e,
                }
            )
    return {
        "checked": checked,
        "min_delta_e": round(worst_de, 2) if worst_de is not None else None,
        "failures": failures,
    }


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
    """Detects full-screen modal overlays (`KeyC` Hero Scroll / `KeyM` World Atlas) cleanly.

    Requires distinct thin horizontal gold border strokes (high-row peak with low-row contrast
    and genuine gold chroma `R - B > 0.24`) so a flat warm-clay/skin near-camera occluder
    can NEVER spoof a modal UI overlay.
    """
    h, w = luma_full.shape
    top_band = arr[int(h * 0.08) : int(h * 0.14), int(w * 0.15) : int(w * 0.85)]
    bot_band = arr[int(h * 0.85) : int(h * 0.94), int(w * 0.15) : int(w * 0.85)]
    gold_top = np.mean(
        (top_band[..., 0] > 0.64)
        & (top_band[..., 1] > 0.50)
        & (top_band[..., 2] < 0.42)
        & ((top_band[..., 0] - top_band[..., 2]) > 0.24),
        axis=1,
    )
    gold_bot = np.mean(
        (bot_band[..., 0] > 0.64)
        & (bot_band[..., 1] > 0.50)
        & (bot_band[..., 2] < 0.42)
        & ((bot_band[..., 0] - bot_band[..., 2]) > 0.24),
        axis=1,
    )
    has_top_border = float(np.max(gold_top)) > 0.55 and float(np.min(gold_top)) < 0.25
    has_bot_border = float(np.max(gold_bot)) > 0.55 and float(np.min(gold_bot)) < 0.25
    return has_top_border and has_bot_border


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
    ffprobe = os.environ.get("JIANGHU_FFPROBE") or shutil.which("ffprobe")
    if not ffprobe:
        for cand in [
            Path(r"E:\Jianghu\validation\jianghu-bevy-hardware-20261222\v360\bin\ffprobe.exe"),
            Path(r"D:\Tools\ffmpeg\bin\ffprobe.exe"),
            Path(r"E:\Tools\ffmpeg\bin\ffprobe.exe"),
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


def critique_frame(
    path: Path,
    *,
    art_style: str = "song_photoreal",
    ui_boxes: list[dict[str, Any]] | None = None,
    ui_texts: list[str] | list[dict[str, Any]] | None = None,
    locale: str = "zh",
    hero_box: dict[str, Any] | list[float] | tuple[float, float, float, float] | None = None,
    is_story_modal: bool = False,
    world_median_l: float | None = None,
    modal_bg_box: dict[str, Any] | list[float] | tuple[float, float, float, float] | None = None,
    target_lab: tuple[float, float] | list[float] | None = None,
    status_pairs: list[dict[str, Any]] | None = None,
    strict_advanced: bool = False,
) -> CriticFrameResult:
    img = Image.open(path).convert("RGB")
    arr = np.asarray(img, dtype=np.float32) / 255.0
    h, w, _ = arr.shape
    luma_full = 0.2126 * arr[..., 0] + 0.7152 * arr[..., 1] + 0.0722 * arr[..., 2]

    is_cinemascope = detect_cinemascope(luma_full)
    is_modal = (not is_cinemascope) and detect_modal_ui(arr, luma_full)
    is_guoman = art_style.strip().lower() == "guoman_huijuan"

    # Full-frame (un-cropped) Dual-Truth V2 probes (VIS-26)
    blown_rgb245_pct, blown_cluster_pct = analyze_blown_highlights_rgb245(arr)
    max_flat_occ_pct, center_flat_occ_pct = analyze_flat_occlusion(luma_full, is_cinemascope=is_cinemascope)
    hud_blown_pct, hud_edge_congestion = analyze_full_frame_hud_bands(arr, luma_full, is_cinemascope=is_cinemascope)
    ui_overlaps = check_ui_box_overlaps(ui_boxes)
    zh_leaks = check_zh_locale_dev_tag_leaks(ui_texts, locale=locale)

    # Critic Advanced V3 probes (`ADV-01`, `ADV-02`, `ADV-07`)
    lab_full = srgb_to_lab_np(arr)
    fg_adv = analyze_figure_ground_hierarchy(
        arr,
        luma_full,
        lab_full=lab_full,
        hero_box=hero_box,
        is_modal=is_modal,
        is_story_modal=is_story_modal,
        is_cinemascope=is_cinemascope,
        world_median_l=world_median_l,
        modal_bg_box=modal_bg_box,
    )
    lab_adv = analyze_cie_lab_color_cast(
        arr,
        lab_full=lab_full,
        art_style=art_style,
        target_lab=target_lab,
    )
    wcag_adv = analyze_wcag_ui_contrast(arr, ui_boxes, strict_all_boxes=strict_advanced)
    cvd_adv = check_colorblind_separability(status_pairs)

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
    if is_guoman:
        # Decouple Guoman Huijuan mineral-pigment NPR palette from photoreal anti-cartoon oversat penalty
        neon_pct = float(np.mean((sat > 0.78) & (val > 0.52)) * 100.0)
    else:
        neon_pct = float(np.mean((sat > 0.68) & (val > 0.46)) * 100.0)
    crushed_pct = float(np.mean(luma < (9.0 / 255.0)) * 100.0)
    blown_pct = max(float(np.mean(luma > (249.0 / 255.0)) * 100.0), blown_rgb245_pct)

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
            - blown_pct * 2.6
            - max(0.0, blown_cluster_pct - 0.8) * 12.0,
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

    # Apply Dual-Truth V2 full-frame HUD/UI overlap & Zh dev-tag leak penalties directly to HUD axis
    hud_v2_penalty = (
        len(ui_overlaps) * 18.0
        + len(zh_leaks) * 14.0
        + max(0.0, hud_blown_pct - 12.0) * 1.5
        + max(0.0, hud_edge_congestion - 0.30) * 120.0
    )
    hud_ux_balance = min(100.0, max(0.0, hud_ux_balance - hud_v2_penalty))

    # Apply near-camera flat-occlusion penalty on 3D frames so blocked cameras cannot earn S/A/B
    near_cam_occluded = (not is_modal) and (max_flat_occ_pct >= 22.0 or center_flat_occ_pct >= 30.0)
    if near_cam_occluded:
        occ_pen = min(45.0, max(max_flat_occ_pct - 15.0, center_flat_occ_pct - 20.0) * 0.9)
        gameplay_readability = max(0.0, gameplay_readability - occ_pen)
        pbr_coherence = max(0.0, pbr_coherence - occ_pen * 0.7)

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
    if near_cam_occluded:
        composite = min(composite, 68.0)
    if blown_rgb245_pct > 2.5 or blown_cluster_pct >= 1.0:
        composite = max(0.0, composite - min(32.0, blown_rgb245_pct * 0.8 + blown_cluster_pct * 4.0))
    if ui_overlaps or zh_leaks:
        composite = min(composite, max(0.0, 74.0 - len(ui_overlaps) * 6.0 - len(zh_leaks) * 5.0))

    # Critic Advanced V3 (`ADV-01`, `ADV-02`, `ADV-07`) hard-defect gating
    hero_camouflaged = (
        (not is_modal)
        and (not is_story_modal)
        and (hero_box is not None or strict_advanced)
        and fg_adv["hero_delta_l"] < 8.0
        and fg_adv["hero_delta_e"] < 12.0
    )
    clutter_no_rest = (
        strict_advanced
        and (not is_modal)
        and (not is_story_modal)
        and fg_adv["busy_grad24_pct"] > 24.0
        and fg_adv["rest_area_tiles_pct"] < 18.0
    )
    modal_unscrimmed = (
        (is_story_modal or modal_bg_box is not None or (is_modal and (world_median_l is not None or strict_advanced)))
        and fg_adv["modal_scrim_ratio"] is not None
        and fg_adv["modal_scrim_ratio"] > 0.65
    )
    color_cast_bad = (not is_modal) and (not lab_adv["ok"])
    wcag_fails = wcag_adv["failures"]
    cvd_fails = cvd_adv["failures"]

    if hero_camouflaged:
        gameplay_readability = min(gameplay_readability, 64.0)
        composite = min(composite, 74.0)
    if clutter_no_rest:
        gameplay_readability = min(gameplay_readability, 72.0)
        composite = min(composite, 78.0)
    if modal_unscrimmed:
        hud_ux_balance = min(hud_ux_balance, 66.0)
        composite = min(composite, 75.0)
    if color_cast_bad:
        lighting_chiaroscuro = min(lighting_chiaroscuro, 68.0)
        composite = min(composite, 74.0)
    if wcag_fails:
        hud_ux_balance = max(0.0, hud_ux_balance - len(wcag_fails) * 16.0)
        composite = min(composite, max(0.0, 72.0 - len(wcag_fails) * 4.0))
    if cvd_fails:
        hud_ux_balance = max(0.0, hud_ux_balance - len(cvd_fails) * 16.0)
        composite = min(composite, max(0.0, 72.0 - len(cvd_fails) * 4.0))

    issues = []
    roi_fixes = []
    flat_thresh = 32.0 if is_guoman else 25.0
    if not is_modal and (flat_pct > flat_thresh or near_cam_occluded):
        issues.append(f"FLAT_SURFACE({max(flat_pct, max_flat_occ_pct):.1f}%)")
        roi_fixes.append((max(flat_pct, max_flat_occ_pct) * 1.4, f"`{path.stem}`: Break up flat ground/wall surface ({flat_pct:.1f}% flat tiles, blob={max_flat_occ_pct:.1f}%) via PBR decals, micro-foliage, or tighter framing"))
    if near_cam_occluded:
        issues.append(f"NEAR_CAMERA_OCCLUSION(blob={max_flat_occ_pct:.1f}%,center={center_flat_occ_pct:.1f}%)")
        roi_fixes.append((55.0, f"`{path.stem}`: Cull/reframe near-camera flat occluder (contiguous flat blob={max_flat_occ_pct:.1f}%, center ROI={center_flat_occ_pct:.1f}%)"))
    if not is_modal and not is_guoman and m3_grain_score < 68.0:
        issues.append(f"LOW_INTERIOR_GRAIN({m3_grain_score:.0f})")
        roi_fixes.append(((76.0 - m3_grain_score) * 1.5, f"`{path.stem}`: Boost non-silhouette interior surface micro-grain (M3 grain={m3_grain_score:.1f}, rms={m3_rms:.4f})"))
    if is_modal and flat_pct > 32.0:
        issues.append(f"UI_FLAT_PANEL({flat_pct:.1f}%)")
        roi_fixes.append((flat_pct * 0.9, f"`{path.stem}`: Increase woven silk/parchment backdrop grain in modal UI ({flat_pct:.1f}% flat tiles)"))
    neon_thresh = 4.5 if is_guoman else 1.8
    if neon_pct > neon_thresh:
        issues.append(f"NEON_OVERSAT({neon_pct:.2f}%)")
        roi_fixes.append((neon_pct * 12.0, f"`{path.stem}`: Desaturate non-physical neon highlights ({neon_pct:.2f}%) into Song mineral palette"))
    if dyn_range < 95.0:
        issues.append(f"LOW_DYNAMIC_RANGE({dyn_range:.0f})")
        roi_fixes.append(((110.0 - dyn_range) * 0.8, f"`{path.stem}`: Lift key-to-fill lighting contrast (range {dyn_range:.0f} < 95) for deeper chiaroscuro"))
    if crushed_pct > 7.5:
        issues.append(f"SHADOW_CRUSH({crushed_pct:.1f}%)")
        roi_fixes.append((crushed_pct * 3.0, f"`{path.stem}`: Lift ambient sky-bounce fill ({crushed_pct:.1f}% crushed blacks)"))
    if blown_rgb245_pct > 2.5 or blown_cluster_pct >= 1.0:
        issues.append(f"BLOWN_HIGHLIGHT_RGB245({blown_rgb245_pct:.1f}%,cluster={blown_cluster_pct:.1f}%)")
        roi_fixes.append((42.0 + blown_rgb245_pct * 2.0, f"`{path.stem}`: Clamp clipped RGB>245 signage/plaza whiteout ({blown_rgb245_pct:.1f}% frame, {blown_cluster_pct:.1f}% contiguous cluster)"))
    elif blown_pct > 5.0:
        issues.append(f"HIGHLIGHT_CLIP({blown_pct:.1f}%)")
        roi_fixes.append((blown_pct * 3.5, f"`{path.stem}`: Lower EV100/emissive intensity ({blown_pct:.1f}% blown highlights)"))
    if hud_blown_pct > 18.0:
        issues.append(f"HUD_BAND_WHITEOUT({hud_blown_pct:.1f}%)")
        roi_fixes.append((30.0, f"`{path.stem}`: Add dark ink scrim behind unbacked HUD strip ({hud_blown_pct:.1f}% clipped whiteout)"))
    if hud_edge_congestion > 0.32:
        issues.append(f"HUD_OVERLAP_CONGESTION({hud_edge_congestion:.2f})")
        roi_fixes.append((36.0, f"`{path.stem}`: De-overlap congested top/bottom HUD band (edge density={hud_edge_congestion:.2f})"))
    if ui_overlaps:
        sample = ui_overlaps[0]
        issues.append(f"UI_AABB_OVERLAP({len(ui_overlaps)}:{sample['a']}x{sample['b']})")
        roi_fixes.append((48.0, f"`{path.stem}`: Resolve {len(ui_overlaps)} overlapping UI AABBs (e.g. `{sample['a']}` vs `{sample['b']}` {sample['overlap_w']}x{sample['overlap_h']}px)"))
    if zh_leaks:
        sample = zh_leaks[0]
        issues.append(f"ZH_LOCALE_DEV_TAG_LEAK({len(zh_leaks)}:{sample['match']})")
        roi_fixes.append((44.0, f"`{path.stem}`: Strip {len(zh_leaks)} dev-tag/English leak(s) from UiLocale::Zh (e.g. `{sample['match']}` in `{sample['source']}`)"))
    if not is_modal and depth_grandeur < 74.0:
        issues.append(f"WEAK_DEPTH_SCALE({depth_grandeur:.1f})")
        roi_fixes.append(((80.0 - depth_grandeur) * 1.2, f"`{path.stem}`: Strengthen atmospheric perspective & vertical scale framing (depth={depth_grandeur:.1f})"))
    if not is_modal and gameplay_readability < 75.0:
        issues.append(f"WEAK_SILHOUETTE({gameplay_readability:.1f})")
        roi_fixes.append(((82.0 - gameplay_readability) * 1.5, f"`{path.stem}`: Boost central action figure-ground separation (readability={gameplay_readability:.1f})"))
    if hero_camouflaged:
        issues.append(f"HERO_FIGURE_GROUND_CAMOUFLAGE(dL={fg_adv['hero_delta_l']:.1f},dE={fg_adv['hero_delta_e']:.1f})")
        roi_fixes.append((46.0, f"`{path.stem}`: Raise hero rim/key separation above JND (|dL*|={fg_adv['hero_delta_l']:.1f}<8.0, dE={fg_adv['hero_delta_e']:.1f}<12.0)"))
    if clutter_no_rest:
        issues.append(f"VISUAL_CLUTTER_NO_REST_AREA(busy={fg_adv['busy_grad24_pct']:.1f}%,rest={fg_adv['rest_area_tiles_pct']:.1f}%)")
        roi_fixes.append((34.0, f"`{path.stem}`: Calm background clutter ({fg_adv['busy_grad24_pct']:.1f}% busy, only {fg_adv['rest_area_tiles_pct']:.1f}% rest tiles)"))
    if modal_unscrimmed:
        issues.append(f"MODAL_UNSCRIMMED_BACKDROP(ratio={fg_adv['modal_scrim_ratio']:.2f})")
        roi_fixes.append((38.0, f"`{path.stem}`: Add dark translucent ink dimming scrim behind modal panel (ratio={fg_adv['modal_scrim_ratio']:.2f}>0.65)"))
    if color_cast_bad:
        issues.append(f"COLOR_CAST_DRIFT({';'.join(lab_adv['reasons'])})")
        roi_fixes.append((40.0, f"`{path.stem}`: Correct CIE Lab white-balance cast ({', '.join(lab_adv['reasons'])})"))
    if wcag_fails:
        s = wcag_fails[0]
        issues.append(f"WCAG_LOW_CONTRAST({len(wcag_fails)}:{s['id']}={s['contrast_ratio']:.2f}:1<{s['required_ratio']:.1f}:1)")
        roi_fixes.append((42.0, f"`{path.stem}`: Raise WCAG 2.2 UI contrast on `{s['id']}` ({s['contrast_ratio']:.2f}:1 < {s['required_ratio']:.1f}:1)"))
    if cvd_fails:
        s = cvd_fails[0]
        issues.append(f"COLORBLIND_UNSEPARABLE({len(cvd_fails)}:{s['id']}={s['mode']}:dE={s['delta_e']:.1f})")
        roi_fixes.append((40.0, f"`{path.stem}`: Separate `{s['id']}` status colors under {s['mode']} (dE={s['delta_e']:.1f}<15.0) or add distinct icon shape"))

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
        blown_rgb245_pct=blown_rgb245_pct,
        blown_cluster_pct=blown_cluster_pct,
        max_flat_occlusion_pct=max_flat_occ_pct,
        center_flat_occlusion_pct=center_flat_occ_pct,
        hud_blown_pct=hud_blown_pct,
        hud_edge_congestion=hud_edge_congestion,
        ui_overlap_count=len(ui_overlaps),
        zh_dev_tag_leaks=len(zh_leaks),
        hero_delta_l=fg_adv["hero_delta_l"],
        hero_delta_e=fg_adv["hero_delta_e"],
        hero_box_source=fg_adv["hero_box_source"],
        busy_grad24_pct=fg_adv["busy_grad24_pct"],
        rest_area_tiles_pct=fg_adv["rest_area_tiles_pct"],
        squint_std=fg_adv["squint_std"],
        modal_scrim_ratio=fg_adv["modal_scrim_ratio"],
        lab_l_mean=lab_adv["lab_l_mean"],
        lab_a_mean=lab_adv["lab_a_mean"],
        lab_b_mean=lab_adv["lab_b_mean"],
        lab_b_p90=lab_adv["lab_b_p90"],
        color_cast_drift_lab=lab_adv["color_cast_drift_lab"],
        color_cast_ok=lab_adv["ok"],
        wcag_min_contrast=wcag_adv["min_contrast"],
        wcag_fail_count=len(wcag_fails),
        colorblind_min_delta_e=cvd_adv["min_delta_e"],
        colorblind_fail_count=len(cvd_fails),
        issues=issues,
        roi_fixes=roi_fixes,
    )


def _load_ui_layout_metadata(ui_layout_path: Path | None) -> dict[str, Any]:
    if ui_layout_path is None or not ui_layout_path.is_file():
        return {}
    return json.loads(ui_layout_path.read_text(encoding="utf-8"))


def evaluate_sota_suite(
    paths: list[Path],
    track_log: Path | None = None,
    video: Path | None = None,
    *,
    art_style: str = "song_photoreal",
    ui_layout: Path | dict[str, Any] | None = None,
    locale: str = "zh",
    perf_telemetry: Path | dict[str, Any] | None = None,
    render_config: Path | dict[str, Any] | None = None,
    target_fps: float = 60.0,
    strict_perf: bool = False,
    strict_advanced: bool = False,
) -> dict[str, Any]:
    """Reusable 9-axis SOTA-Frontier Visual Critic + Dual-Truth V2 + Critic Advanced V3 (`ADV-01..07`)."""
    ui_meta: dict[str, Any] = {}
    if isinstance(ui_layout, dict):
        ui_meta = ui_layout
    elif isinstance(ui_layout, Path):
        ui_meta = _load_ui_layout_metadata(ui_layout)

    perf_meta: dict[str, Any] | None = None
    if isinstance(perf_telemetry, dict):
        perf_meta = perf_telemetry
    elif isinstance(perf_telemetry, Path) and perf_telemetry.is_file():
        perf_meta = json.loads(perf_telemetry.read_text(encoding="utf-8"))

    render_meta: dict[str, Any] | None = None
    if isinstance(render_config, dict):
        render_meta = render_config
    elif isinstance(render_config, Path) and render_config.is_file():
        render_meta = json.loads(render_config.read_text(encoding="utf-8"))

    # Inspect track_log rows once for both per-frame metadata & frame-budget/anomaly telemetry.
    track_rows: list[dict[str, Any]] = []
    track_by_kf: dict[str, dict[str, Any]] = {}
    if track_log is not None and track_log.is_file():
        with track_log.open("r", encoding="utf-8") as fh:
            for line in fh:
                line = line.strip()
                if not line:
                    continue
                rec = json.loads(line)
                track_rows.append(rec)
                kf = rec.get("keyframe")
                if kf:
                    track_by_kf[Path(str(kf)).stem] = rec

    per_frame_meta = ui_meta.get("frames", {}) if isinstance(ui_meta.get("frames"), dict) else {}
    global_boxes = ui_meta.get("ui_boxes") if isinstance(ui_meta.get("ui_boxes"), list) else None
    global_texts = ui_meta.get("ui_texts") if isinstance(ui_meta.get("ui_texts"), list) else None
    global_status_pairs = ui_meta.get("status_pairs") if isinstance(ui_meta.get("status_pairs"), list) else None
    global_hero_box = ui_meta.get("hero_box")
    global_target_lab = ui_meta.get("target_lab")
    global_world_median_l = ui_meta.get("world_median_l")
    global_locale = str(ui_meta.get("locale", locale))

    results: list[CriticFrameResult] = []
    frame_grays_for_flicker: list[np.ndarray] = []
    cam_deltas_for_flicker: list[dict[str, float]] = []
    has_explicit_cam_deltas = False

    # First pass to optionally derive world_median_l for modal scrim evaluation
    for p in paths:
        tr = track_by_kf.get(p.stem, {})
        fm = per_frame_meta.get(p.stem, {}) if isinstance(per_frame_meta, dict) else {}
        boxes = fm.get("ui_boxes") or tr.get("ui_boxes") or global_boxes
        texts = fm.get("ui_texts") or tr.get("ui_texts") or global_texts
        pairs = fm.get("status_pairs") or tr.get("status_pairs") or global_status_pairs
        h_box = fm.get("hero_box") or tr.get("hero_box") or global_hero_box
        t_lab = fm.get("target_lab") or tr.get("target_lab") or global_target_lab
        is_story = bool(fm.get("is_story_modal") or tr.get("is_story_modal") or ui_meta.get("is_story_modal", False))
        m_bg_box = fm.get("modal_bg_box") or tr.get("modal_bg_box") or ui_meta.get("modal_bg_box")
        w_ref_l = fm.get("world_median_l", tr.get("world_median_l", global_world_median_l))
        loc = str(fm.get("locale") or tr.get("locale") or global_locale)
        results.append(
            critique_frame(
                p,
                art_style=art_style,
                ui_boxes=boxes,
                ui_texts=texts,
                locale=loc,
                hero_box=h_box,
                is_story_modal=is_story,
                world_median_l=float(w_ref_l) if w_ref_l is not None else None,
                modal_bg_box=m_bg_box,
                target_lab=t_lab,
                status_pairs=pairs,
                strict_advanced=strict_advanced,
            )
        )
        if len(paths) >= 3:
            frame_grays_for_flicker.append(np.asarray(Image.open(p).convert("L"), dtype=np.float32))
            if "cam_rot_deg" in tr or "cam_move_m" in tr or "cam_rot_deg" in fm or "cam_move_m" in fm:
                has_explicit_cam_deltas = True
                cam_deltas_for_flicker.append(
                    {
                        "rot_deg": float(fm.get("cam_rot_deg", tr.get("cam_rot_deg", 0.0))),
                        "move_m": float(fm.get("cam_move_m", tr.get("cam_move_m", 0.0))),
                    }
                )
            else:
                cam_deltas_for_flicker.append({"rot_deg": 0.0, "move_m": 0.0})

    world_frames = [r for r in results if r.scene_class in ("3D_WORLD", "CINEMA_3D")]
    modal_frames = [r for r in results if r.scene_class == "MODAL_UI"]
    title_frames = [r for r in results if r.scene_class == "TITLE_CARD"]
    cinema_count = sum(1 for r in results if r.is_cinemascope)

    # Axis 8: Temporal Stability, Frame-0 Pop-In Guard & ADV-06 Localized 3-Frame Flicker
    lumas = [r.mean_luma for r in world_frames] if world_frames else [r.mean_luma for r in results]
    first_world = world_frames[0] if world_frames else results[0]
    f0_flat_delta = max(0.0, first_world.flat_pct - float(np.median([r.flat_pct for r in world_frames or results])))
    luma_whips = sum(1 for a, b in zip(lumas, lumas[1:]) if abs(a - b) > 58.0)
    flicker_audit = analyze_temporal_zfight_flicker(
        frame_grays_for_flicker,
        camera_deltas=cam_deltas_for_flicker if has_explicit_cam_deltas else None,
    )
    render_pitfall_audit = audit_render_pitfall_config(render_meta)
    flicker_pen = 0.0 if flicker_audit["passed"] else min(45.0, 20.0 + flicker_audit["flicker_block_pct"] * 6.0)
    temporal_stability = min(100.0, max(0.0, 100.0 - f0_flat_delta * 2.2 - luma_whips * 6.0 - flicker_pen))

    # Axis 9: Efficiency, Track-Anomaly Pareto & ADV-03 Tail-Latency Frame Budget
    total_track_frames = len(track_rows)
    anomaly_frames = sum(1 for rec in track_rows if rec.get("anomalies"))
    regions_seen: set[str] = {str(rec["region"]) for rec in track_rows if rec.get("region")}
    elev_max = max((float(rec.get("y_m", rec.get("elev_m", 0.0))) for rec in track_rows), default=0.0)
    anom_rate = (anomaly_frames / max(1, total_track_frames)) * 100.0

    frame_budget = analyze_frame_budget_telemetry(
        track_rows=track_rows,
        perf_telemetry=perf_meta,
        target_fps=target_fps,
        strict_perf=strict_perf,
    )
    mean_fps = float(frame_budget["mean_fps"])
    if frame_budget["measured"]:
        fps_bonus = min(2.0, max(0.0, (mean_fps - 20.0) * 0.1)) if mean_fps > 0.0 else 0.0
        efficiency_pareto = min(100.0, max(0.0, 96.0 + fps_bonus - anom_rate * 8.0))
        if not frame_budget["passed"]:
            efficiency_pareto = min(efficiency_pareto, 58.0)
    else:
        # Honest unmeasured cap: never award a silent 96.0 pass without real frame-time/FPS telemetry!
        efficiency_pareto = min(55.0 if strict_perf else 85.0, max(0.0, (55.0 if strict_perf else 85.0) - anom_rate * 8.0))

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
    if not frame_budget["passed"]:
        total_issues += 1
        all_fixes.append(
            (
                46.0,
                f"ADV-03 Frame-Budget Tail Gate `{frame_budget['status']}`: {', '.join(frame_budget['violations'])}",
            )
        )
    if not flicker_audit["passed"] and flicker_audit["issue"]:
        total_issues += 1
        all_fixes.append(
            (
                45.0,
                f"ADV-06 `{flicker_audit['issue']}` — eliminate Z-fighting / shadow-acne oscillation across static frames",
            )
        )
    if not render_pitfall_audit["passed"]:
        total_issues += len(render_pitfall_audit["violations"])
        all_fixes.append(
            (
                38.0,
                f"ADV-06 Render pitfall config violation: {', '.join(render_pitfall_audit['violations'])}",
            )
        )
    all_fixes.sort(key=lambda x: x[0], reverse=True)
    top_fixes = all_fixes[:5]

    non_title_world = world_frames if world_frames else results
    modal_ratios = [r.modal_scrim_ratio for r in results if r.modal_scrim_ratio is not None]
    wcag_crs = [r.wcag_min_contrast for r in results if r.wcag_min_contrast is not None]
    cvd_des = [r.colorblind_min_delta_e for r in results if r.colorblind_min_delta_e is not None]

    critic_advanced_v3 = {
        "art_style": art_style,
        "adv01_figure_ground": {
            "min_hero_delta_l": round(min((r.hero_delta_l for r in non_title_world), default=0.0), 2),
            "min_hero_delta_e": round(min((r.hero_delta_e for r in non_title_world), default=0.0), 2),
            "max_busy_grad24_pct": round(max((r.busy_grad24_pct for r in non_title_world), default=0.0), 2),
            "min_rest_area_tiles_pct": round(min((r.rest_area_tiles_pct for r in non_title_world), default=0.0), 2),
            "min_squint_std": round(min((r.squint_std for r in non_title_world), default=0.0), 2),
            "max_modal_scrim_ratio": round(max(modal_ratios), 4) if modal_ratios else None,
        },
        "adv02_color_cast": {
            "max_abs_lab_a": round(max((abs(r.lab_a_mean) for r in non_title_world), default=0.0), 2),
            "max_abs_lab_b": round(max((abs(r.lab_b_mean) for r in non_title_world), default=0.0), 2),
            "max_p90_lab_b": round(max((r.lab_b_p90 for r in non_title_world), default=0.0), 2),
            "max_color_cast_drift_lab": round(max((r.color_cast_drift_lab for r in non_title_world), default=0.0), 2),
            "color_cast_failures": sum(1 for r in non_title_world if not r.color_cast_ok),
        },
        "adv03_frame_budget": frame_budget,
        "adv06_render_pitfalls": {
            "temporal_zfight_flicker": flicker_audit,
            "render_config": render_pitfall_audit,
        },
        "adv07_accessibility": {
            "min_wcag_contrast_ratio": round(min(wcag_crs), 2) if wcag_crs else None,
            "total_wcag_failures": sum(r.wcag_fail_count for r in results),
            "min_colorblind_delta_e": round(min(cvd_des), 2) if cvd_des else None,
            "total_colorblind_failures": sum(r.colorblind_fail_count for r in results),
        },
    }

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
        "dual_truth_v2": {
            "art_style": art_style,
            "max_blown_rgb245_pct": round(max((r.blown_rgb245_pct for r in results), default=0.0), 2),
            "max_blown_cluster_pct": round(max((r.blown_cluster_pct for r in results), default=0.0), 2),
            "max_flat_occlusion_pct": round(max((r.max_flat_occlusion_pct for r in results), default=0.0), 2),
            "max_center_flat_occlusion_pct": round(max((r.center_flat_occlusion_pct for r in results), default=0.0), 2),
            "total_ui_overlaps": sum(r.ui_overlap_count for r in results),
            "total_zh_dev_tag_leaks": sum(r.zh_dev_tag_leaks for r in results),
        },
        "critic_advanced_v3": critic_advanced_v3,
        "top_fixes": top_fixes,
    }


def main() -> int:
    ap = argparse.ArgumentParser(description="M53/M63 SOTA-Frontier 9-Axis Visual Critic & Dual-Truth V2 Auditor")
    ap.add_argument("--frames-dir", required=True, help="Directory with captured PNG keyframes")
    ap.add_argument("--pattern", default="*.png", help="Glob pattern (e.g. m64_*.png)")
    ap.add_argument("--track-log", default="", help="Optional track_log.jsonl for efficiency/anomaly Pareto axis")
    ap.add_argument("--video", default="", help="Optional MP4 video path for ffprobe V6 bitrate audit (>= 8.0 Mbps)")
    ap.add_argument("--art-style", default="song_photoreal", choices=("song_photoreal", "guoman_huijuan"), help="Target art style calibration")
    ap.add_argument("--ui-layout-json", default="", help="Optional UI AABB + UiLocale::Zh text metadata JSON for overlap/dev-tag leak checks")
    ap.add_argument("--locale", default="zh", help="Active UI locale for dev-tag leak checks (default: zh)")
    ap.add_argument("--perf-telemetry", default="", help="Optional client_telemetry_v1 JSON for ADV-03 P95/P99/hitch gating")
    ap.add_argument("--render-config-json", default="", help="Optional render pitfall config JSON for ADV-06 depth-ratio/foliage audit")
    ap.add_argument("--target-fps", type=float, default=60.0, help="Target FPS for ADV-03 frame-budget check (default: 60)")
    ap.add_argument("--strict-perf", action="store_true", help="ADV-03: fail when frame-budget telemetry is unmeasured")
    ap.add_argument("--strict-advanced", action="store_true", help="Enable strict ADV-01/ADV-07 per-frame gating without explicit hero/UI opt-ins")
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
        art_style=args.art_style,
        ui_layout=Path(args.ui_layout_json) if args.ui_layout_json else None,
        locale=args.locale,
        perf_telemetry=Path(args.perf_telemetry) if args.perf_telemetry else None,
        render_config=Path(args.render_config_json) if args.render_config_json else None,
        target_fps=args.target_fps,
        strict_perf=args.strict_perf,
        strict_advanced=args.strict_advanced,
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

    adv = suite["critic_advanced_v3"]
    adv_fg = adv["adv01_figure_ground"]
    adv_lab = adv["adv02_color_cast"]
    adv_perf = adv["adv03_frame_budget"]
    adv_flk = adv["adv06_render_pitfalls"]["temporal_zfight_flicker"]
    adv_a11y = adv["adv07_accessibility"]
    md_lines.extend(
        [
            "",
            "## 2b. Critic Advanced V3 Telemetry (`ADV-01`, `ADV-02`, `ADV-03`, `ADV-06`, `ADV-07`)",
            "",
            "| Gate | Metric | Measured | Policy Target |",
            "|---|---|---:|---|",
            f"| `ADV-01` | Hero Figure-Ground (`|dL*|`, `dE76`) | `dL*={adv_fg['min_hero_delta_l']:.1f}`, `dE={adv_fg['min_hero_delta_e']:.1f}` | `|dL*| >= 8.0` or `dE >= 12.0` |",
            f"| `ADV-01` | Visual Hierarchy (`busy_grad24%`, `rest_area%`, `squint_std`) | `busy={adv_fg['max_busy_grad24_pct']:.1f}%`, `rest={adv_fg['min_rest_area_tiles_pct']:.1f}%`, `squint={adv_fg['min_squint_std']:.1f}` | `busy <= 24%`, `rest >= 18%` |",
            f"| `ADV-02` | CIE Lab Color Cast (`max|a*|`, `max|b*|`, `p90 b*`) | `|a*|={adv_lab['max_abs_lab_a']:.1f}`, `|b*|={adv_lab['max_abs_lab_b']:.1f}`, `p90_b*={adv_lab['max_p90_lab_b']:.1f}` | Style corridor (`fails={adv_lab['color_cast_failures']}`) |",
            f"| `ADV-03` | Frame-Budget Tail (`status`, `P50/P95/P99`, `hitch>33ms`) | `{adv_perf['status']}` (`P95={adv_perf['frame_time_p95_us']}us`, `P99={adv_perf['frame_time_p99_us']}us`, `hitch={adv_perf['hitch_gt_33ms_pct']:.2f}%`) | `P95 <= {adv_perf['limits']['max_p95_us']}us`, `hitch <= 1.0%` |",
            f"| `ADV-06` | 3-Frame Temporal Flicker (`8x8` sign-flip blocks) | `{adv_flk['flicker_block_pct']:.2f}%` (`triples={adv_flk['triples_checked']}`) | `<= 1.5%` |",
            f"| `ADV-07` | WCAG 2.2 Contrast & Colorblind Separability | `wcag_fails={adv_a11y['total_wcag_failures']}` (`min={adv_a11y['min_wcag_contrast_ratio']}`), `cvd_fails={adv_a11y['total_colorblind_failures']}` | `CR >= 4.5:1` / `3.0:1`, `dE >= 15.0` |",
            "",
            "## 3. Top Highest-ROI Remediation Queue (Impact ÷ Cost)",
            "",
        ]
    )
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
            "dual_truth_v2": suite["dual_truth_v2"],
            "critic_advanced_v3": suite["critic_advanced_v3"],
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
        f"Temp={temporal_stability:.1f} Pareto={efficiency_pareto:.1f}{v_str} | "
        f"ADV(dL={adv_fg['min_hero_delta_l']:.1f} busy={adv_fg['max_busy_grad24_pct']:.1f}% rest={adv_fg['min_rest_area_tiles_pct']:.1f}% "
        f"b*={adv_lab['max_abs_lab_b']:.1f} perf={adv_perf['status']} flk={adv_flk['flicker_block_pct']:.2f}%) | "
        f"issues={total_issues} -> {out_md}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
