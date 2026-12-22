#!/usr/bin/env python3
"""
M26/M66: Unified Lifetime Track, Photorealism, SOTA-Frontier Real-World Visual Critic
& Domain Functional Expertise Frame-Review QA Engine for 行者江湖 (Jianghu).

Analyzes captured gameplay keyframes (PIL + NumPy) together with per-frame engine telemetry
(`track_log.jsonl`), geomorphology/ecology metrics (`ecology_metrics.json`), video stream
quality (`ffprobe`), SOTA-Frontier 9-Axis Real-World Visual Critique (`sota_visual_critic.py`),
and the 7-Discipline Domain Functional Expertise Reality Check (`jianghu_bench --m53-domain-audit`):
  1. Photorealism & Anti-Cartoon Frame QA (Detail, Naturalism, Lighting, Micro-Macro Ratio).
  2. SOTA-Frontier 9-Axis Real-World Visual Critic + 5-Axis Pareto + M3 Interior Grain + V6 Video Bitrate.
  3. Domain Functional Expertise Reality Check (7 Song-Dynasty functional disciplines: ArchViz 50/50 rooms
     & 0 wall clips/overlaps/stair blocks, Urbanism CS2, Gastronomy, Maritime, Geology/Mountains, Combat,
     Survey/Supply Chain) + live runtime track functional invariants (grounding P95, 0 anomalies, coverage).
  4. Annotated Contact Sheet stamping BOTH Photorealism & SOTA Grade + Unified Dual-Critic Gate Verdict.
"""

from __future__ import annotations

import argparse
import glob
import json
import math
import os
import re
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

import numpy as np
from PIL import Image, ImageDraw, ImageFont

_TOOLS_DIR = Path(__file__).resolve().parent
if str(_TOOLS_DIR) not in sys.path:
    sys.path.insert(0, str(_TOOLS_DIR))
import sota_visual_critic as _sota_critic  # noqa: E402


@dataclass
class FrameScore:
    name: str
    path: Path
    detail_score: float
    naturalism_score: float
    lighting_score: float
    micro_macro_score: float
    photorealism_score: float
    mean_luma: float
    p05_luma: float
    p95_luma: float
    oversat_pct: float
    flat_patch_pct: float
    crushed_pct: float
    blown_pct: float
    blown_rgb245_pct: float = 0.0
    blown_cluster_pct: float = 0.0
    max_flat_occlusion_pct: float = 0.0
    center_flat_occlusion_pct: float = 0.0
    hud_blown_pct: float = 0.0
    hud_edge_congestion: float = 0.0
    ui_overlap_count: int = 0
    zh_dev_tag_leaks: int = 0
    hero_delta_l: float = 0.0
    hero_delta_e: float = 0.0
    busy_grad24_pct: float = 0.0
    rest_area_tiles_pct: float = 0.0
    modal_scrim_ratio: float | None = None
    lab_a_mean: float = 0.0
    lab_b_mean: float = 0.0
    lab_b_p90: float = 0.0
    color_cast_ok: bool = True
    wcag_fail_count: int = 0
    colorblind_fail_count: int = 0
    defects: list[str] = field(default_factory=list)
    track: dict[str, Any] | None = None
    sota_score: float | None = None
    sota_grade: str | None = None
    sota_issues: list[str] = field(default_factory=list)


_DOMAIN_CHECK_RE = re.compile(
    r"^\s*\[(PASS|FAIL)\]\s+(\S+)\s+\(([^)]+)\)\s+\|\s+score=\s*([0-9.]+)%\s+\|\s+(.*?)\s+\|\s+trade-off:\s*(.+?)\s*$"
)
_DOMAIN_SUMMARY_RE = re.compile(
    r"^M53_DOMAIN_SUMMARY\s*:\s*(\d+)/(\d+)\s+PASS\s+\|\s+overall=([0-9.]+)%\s+\|\s+elapsed=([0-9.]+)\s+ms\s+\|\s+hash=(\S+)"
)


def parse_domain_audit_stdout(stdout: str) -> dict[str, Any]:
    """Parses `jianghu_bench --m53-domain-audit` output into structured discipline records."""
    checks: list[dict[str, Any]] = []
    summary: dict[str, Any] = {}
    for line in stdout.splitlines():
        m = _DOMAIN_CHECK_RE.match(line)
        if m:
            checks.append(
                {
                    "passed": m.group(1) == "PASS",
                    "code": m.group(2),
                    "title_zh": m.group(3),
                    "score_pct": float(m.group(4)),
                    "observation": m.group(5).strip(),
                    "trade_off": m.group(6).strip(),
                }
            )
            continue
        ms = _DOMAIN_SUMMARY_RE.match(line.strip())
        if ms:
            summary = {
                "passed": int(ms.group(1)),
                "total": int(ms.group(2)),
                "overall_pct": float(ms.group(3)),
                "elapsed_ms": float(ms.group(4)),
                "hash": ms.group(5),
            }
    if not summary and checks:
        passed = sum(1 for c in checks if c["passed"])
        summary = {
            "passed": passed,
            "total": len(checks),
            "overall_pct": round(float(np.mean([c["score_pct"] for c in checks])), 2),
            "elapsed_ms": 0.0,
            "hash": "parsed",
        }
    return {
        "available": bool(checks),
        "all_passed": bool(checks) and summary.get("passed", 0) == summary.get("total", 0) and summary.get("total", 0) > 0,
        "checks": checks,
        **summary,
    }


def run_domain_functional_audit(
    repo_root: Path,
    bench_bin: Path | None = None,
    domain_json: Path | None = None,
) -> dict[str, Any]:
    """Loads precomputed domain JSON or executes `jianghu_bench --m53-domain-audit`."""
    if domain_json is not None and domain_json.is_file():
        data = json.loads(domain_json.read_text(encoding="utf-8"))
        checks = data.get("checks", [])
        passed = int(data.get("passed", sum(1 for c in checks if c.get("passed"))))
        total = int(data.get("total", len(checks)))
        return {
            "available": bool(checks),
            "all_passed": bool(checks) and passed == total and total > 0,
            "passed": passed,
            "total": total,
            "overall_pct": float(data.get("overall_pct", 0.0)),
            "elapsed_ms": float(data.get("elapsed_ms", 0.0)),
            "hash": str(data.get("hash", "json")),
            "checks": checks,
            "source": str(domain_json),
        }

    candidates: list[Path] = []
    if bench_bin is not None:
        candidates.append(bench_bin)
    else:
        ext = ".exe" if os.name == "nt" else ""
        candidates.extend(
            [
                repo_root / "rust" / "target" / "release" / f"jianghu_bench{ext}",
                repo_root / "rust" / "target" / "debug" / f"jianghu_bench{ext}",
            ]
        )

    chosen = next((c for c in candidates if c.is_file()), None)
    if chosen is None:
        return {
            "available": False,
            "all_passed": False,
            "passed": 0,
            "total": 0,
            "overall_pct": 0.0,
            "elapsed_ms": 0.0,
            "hash": "missing-bin",
            "checks": [],
            "error": "jianghu_bench binary not found; build with `tools/bevy_dev.ps1 -Action DomainAuditM53` or pass --domain-bench-bin",
        }

    res = subprocess.run(
        [str(chosen), "--m53-domain-audit"],
        cwd=str(repo_root),
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=60,
        check=False,
    )
    parsed = parse_domain_audit_stdout(res.stdout)
    parsed["source"] = str(chosen)
    parsed["returncode"] = res.returncode
    if res.returncode != 0:
        parsed["all_passed"] = False
        parsed["error"] = (res.stderr or res.stdout)[-400:].strip()
    return parsed


def evaluate_runtime_functional_checks(
    track_rows: list[dict[str, Any]],
    p95_foot_gap: float,
    track_anomalies: list[dict[str, Any]],
    regions_seen: list[str],
    elevs: list[float],
) -> list[dict[str, Any]]:
    """Functional runtime invariants derived directly from captured gameplay telemetry."""
    if not track_rows:
        return []
    overworld_elevs = [r["y_m"] for r in track_rows if r.get("biome_code") != "subterranean_tomb"]
    tomb_elevs = [r["y_m"] for r in track_rows if r.get("biome_code") == "subterranean_tomb"]
    overworld_ok = (not overworld_elevs) or min(overworld_elevs) >= -12.0
    tomb_ok = (not tomb_elevs) or min(tomb_elevs) >= -22.0
    return [
        {
            "code": "runtime.grounding_p95",
            "title_zh": "实机地表贴合精度",
            "passed": p95_foot_gap <= 0.08,
            "metric": f"P95 foot_gap = {p95_foot_gap:.3f} m (target <= 0.080 m)",
        },
        {
            "code": "runtime.zero_anomalies",
            "title_zh": "实机物理穿模与卡死零异常",
            "passed": len(track_anomalies) == 0,
            "metric": f"{len(track_anomalies)} / {len(track_rows)} anomalous frames (target = 0)",
        },
        {
            "code": "runtime.world_cohesion",
            "title_zh": "跨州府无缝漫游与高程连续性",
            "passed": len(regions_seen) >= 1 and overworld_ok and tomb_ok,
            "metric": f"{len(regions_seen)} regions traversed, elev {min(elevs):.1f}..{max(elevs):.1f} m",
        },
    ]


def rgb_to_hsv_np(rgb: np.ndarray) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Vectorized RGB [0..1] -> (H, S, V) without OpenCV."""
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    cmax = np.maximum(np.maximum(r, g), b)
    cmin = np.minimum(np.minimum(r, g), b)
    delta = cmax - cmin
    sat = np.where(cmax > 1e-5, delta / np.maximum(cmax, 1e-5), 0.0)
    val = cmax
    return delta, sat, val


def analyze_frame_image(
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
) -> FrameScore:
    img = Image.open(path).convert("RGB")
    arr = np.asarray(img, dtype=np.float32) / 255.0
    h, w, _ = arr.shape
    luma_full = 0.2126 * arr[..., 0] + 0.7152 * arr[..., 1] + 0.0722 * arr[..., 2]
    is_guoman = art_style.strip().lower() == "guoman_huijuan"

    # Auto-detect 2.39:1 CinemaScope letterbox bars (~12.78% top & bottom black mattes)
    bar_h = max(8, int(h * 0.112))
    is_cinemascope = (
        float(np.mean(luma_full[:bar_h, :])) < 0.022
        and float(np.std(luma_full[:bar_h, :])) < 0.025
        and float(np.mean(luma_full[h - bar_h :, :])) < 0.022
        and float(np.std(luma_full[h - bar_h :, :])) < 0.025
    )
    is_modal = (not is_cinemascope) and _sota_critic.detect_modal_ui(arr, luma_full)

    # Full-frame (un-cropped) Dual-Truth V2 audits (VIS-26)
    blown_rgb245_pct, blown_cluster_pct = _sota_critic.analyze_blown_highlights_rgb245(arr)
    max_flat_occ_pct, center_flat_occ_pct = _sota_critic.analyze_flat_occlusion(
        luma_full, is_cinemascope=is_cinemascope
    )
    hud_blown_pct, hud_edge_congestion = _sota_critic.analyze_full_frame_hud_bands(
        arr, luma_full, is_cinemascope=is_cinemascope
    )
    ui_overlaps = _sota_critic.check_ui_box_overlaps(ui_boxes)
    zh_leaks = _sota_critic.check_zh_locale_dev_tag_leaks(ui_texts, locale=locale)

    # Critic Advanced V3 (`ADV-01`, `ADV-02`, `ADV-07`) audits
    lab_full = _sota_critic.srgb_to_lab_np(arr)
    fg_adv = _sota_critic.analyze_figure_ground_hierarchy(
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
    lab_adv = _sota_critic.analyze_cie_lab_color_cast(
        arr,
        lab_full=lab_full,
        art_style=art_style,
        target_lab=target_lab,
    )
    wcag_adv = _sota_critic.analyze_wcag_ui_contrast(arr, ui_boxes, strict_all_boxes=strict_advanced)
    cvd_adv = _sota_critic.check_colorblind_separability(status_pairs)

    if is_cinemascope:
        y0, y1 = int(h * 0.136), int(h * 0.864)
        x0, x1 = int(w * 0.02), int(w * 0.98)
    else:
        # Crop central 3D gameplay viewport (skip top caption/HUD 11% & bottom deck 16%)
        y0, y1 = int(h * 0.11), int(h * 0.84)
        x0, x1 = int(w * 0.04), int(w * 0.96)
    vp = arr[y0:y1, x0:x1]

    # Perceived luminance (Rec.709)
    luma = 0.2126 * vp[..., 0] + 0.7152 * vp[..., 1] + 0.0722 * vp[..., 2]

    # Intentional Song-calligraphy CinemaScope intertitle card detection
    vh, vw = luma.shape
    center_band = luma[int(vh * 0.20) : int(vh * 0.80), int(vw * 0.12) : int(vw * 0.88)]
    if float(np.mean(luma < 0.065)) > 0.84 and float(np.mean(luma)) < 0.10 and float(np.mean(center_band > 0.18)) > 0.0015:
        glyph_peak = float(np.percentile(center_band, 99.5) * 255.0)
        leg = min(100.0, 68.0 + min(32.0, (glyph_peak / 185.0) * 32.0))
        return FrameScore(
            name=path.stem,
            path=path,
            detail_score=94.0,
            naturalism_score=96.0,
            lighting_score=leg,
            micro_macro_score=94.0,
            photorealism_score=round(0.34 * 94.0 + 0.30 * 96.0 + 0.24 * leg + 0.12 * 94.0, 2),
            mean_luma=float(np.mean(luma) * 255.0),
            p05_luma=float(np.percentile(luma, 5) * 255.0),
            p95_luma=float(np.percentile(luma, 95) * 255.0),
            oversat_pct=0.0,
            flat_patch_pct=0.0,
            crushed_pct=0.0,
            blown_pct=0.0,
            defects=[],
        )

    # 1. Micro-Texture Detail: discrete 2D Laplacian + Sobel gradient magnitude
    lap = (
        -4.0 * luma[1:-1, 1:-1]
        + luma[:-2, 1:-1]
        + luma[2:, 1:-1]
        + luma[1:-1, :-2]
        + luma[1:-1, 2:]
    )
    lap_std = float(np.std(lap))
    gx = luma[1:-1, 2:] - luma[1:-1, :-2]
    gy = luma[2:, 1:-1] - luma[:-2, 1:-1]
    grad = np.hypot(gx, gy)
    grad_mean = float(np.mean(grad))

    # Micro-detail vs macro-silhouette ratio: downsample 4x to isolate macro silhouettes
    ds = luma[::4, ::4]
    macro_grad = float(np.mean(np.hypot(ds[1:-1, 2:] - ds[1:-1, :-2], ds[2:, 1:-1] - ds[:-2, 1:-1])))
    micro_ratio = (lap_std / max(macro_grad, 1e-4))

    # Flat cartoon-patch fraction: percentage of 16x16 tiles with near-zero internal luminance variance
    bh = (luma.shape[0] // 16) * 16
    bw = (luma.shape[1] // 16) * 16
    blocks = luma[:bh, :bw].reshape(bh // 16, 16, bw // 16, 16)
    block_std = np.std(blocks, axis=(1, 3))
    flat_patch_pct = float(np.mean(block_std < 0.014) * 100.0)

    # 2. Naturalism & Anti-Cartoon Saturation Audit
    _, sat, val = rgb_to_hsv_np(vp)
    # Neon/cartoon-plastic pixels: high saturation AND bright mid-high value
    if is_guoman:
        oversat_pct = float(np.mean((sat > 0.78) & (val > 0.52)) * 100.0)
    else:
        oversat_pct = float(np.mean((sat > 0.68) & (val > 0.45)) * 100.0)
    mean_sat = float(np.mean(sat))

    # 3. Photographic Lighting & Dynamic Range
    mean_luma = float(np.mean(luma) * 255.0)
    p05_luma = float(np.percentile(luma, 5) * 255.0)
    p95_luma = float(np.percentile(luma, 95) * 255.0)
    dyn_range = p95_luma - p05_luma
    crushed_pct = float(np.mean(luma < (10.0 / 255.0)) * 100.0)
    blown_pct = max(float(np.mean(luma > (248.0 / 255.0)) * 100.0), blown_rgb245_pct)
    # Local relief: standard deviation of block means (checks chiaroscuro depth vs flat ambient wash)
    block_means = np.mean(blocks, axis=(1, 3))
    relief_std = float(np.std(block_means) * 255.0)

    # Calibrated 0..100 sub-scores (calibrated against real photography & PBR photogrammetry targets)
    detail_score = min(100.0, max(0.0, (lap_std / 0.085) * 58.0 + (grad_mean / 0.095) * 42.0))
    naturalism_score = min(
        100.0,
        max(
            0.0,
            100.0
            - oversat_pct * 2.4
            - max(0.0, flat_patch_pct - 6.0) * 1.35
            - max(0.0, mean_sat - 0.48) * 85.0,
        ),
    )
    range_pts = min(50.0, (dyn_range / 155.0) * 50.0)
    relief_pts = min(35.0, (relief_std / 46.0) * 35.0)
    clip_pen = (
        max(0.0, crushed_pct - 8.0) * 1.2
        + max(0.0, blown_pct - 2.5) * 2.2
        + max(0.0, blown_cluster_pct - 0.8) * 12.0
    )
    lighting_score = min(100.0, max(0.0, range_pts + relief_pts + 15.0 - clip_pen))
    micro_macro_score = min(100.0, max(0.0, (micro_ratio / 0.72) * 100.0))

    composite = (
        0.34 * detail_score
        + 0.30 * naturalism_score
        + 0.24 * lighting_score
        + 0.12 * micro_macro_score
    )
    near_cam_occluded = max_flat_occ_pct >= 22.0 or center_flat_occ_pct >= 30.0
    if near_cam_occluded:
        composite = min(composite, 65.0)
    if blown_rgb245_pct > 2.5 or blown_cluster_pct >= 1.0:
        composite = max(0.0, composite - min(30.0, blown_rgb245_pct * 0.8 + blown_cluster_pct * 4.0))
    if ui_overlaps or zh_leaks:
        composite = min(composite, max(0.0, 74.0 - len(ui_overlaps) * 6.0 - len(zh_leaks) * 5.0))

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
        composite = min(composite, 74.0)
    if clutter_no_rest:
        composite = min(composite, 78.0)
    if modal_unscrimmed:
        composite = min(composite, 75.0)
    if color_cast_bad:
        composite = min(composite, 74.0)
    if wcag_fails or cvd_fails:
        composite = min(composite, max(0.0, 72.0 - (len(wcag_fails) + len(cvd_fails)) * 4.0))

    defects: list[str] = []
    flat_thresh = 32.0 if is_guoman else 26.0
    if flat_patch_pct > flat_thresh or near_cam_occluded:
        defects.append(f"FLAT_CARTOON_SURFACE({max(flat_patch_pct, max_flat_occ_pct):.0f}% flat tiles)")
    if near_cam_occluded:
        defects.append(f"NEAR_CAMERA_OCCLUSION(blob={max_flat_occ_pct:.1f}%,center={center_flat_occ_pct:.1f}%)")
    if oversat_pct > (18.0 if is_guoman else 14.0):
        defects.append(f"CARTOON_OVERSAT({oversat_pct:.1f}% neon px)")
    if dyn_range < 92.0:
        defects.append(f"WASHED_OUT_RANGE(p95-p05={dyn_range:.0f})")
    if detail_score < 52.0:
        defects.append(f"LOW_TEXTURE_DETAIL({detail_score:.0f}/100)")
    if crushed_pct > 22.0:
        defects.append(f"CRUSHED_SHADOWS({crushed_pct:.1f}%)")
    if blown_rgb245_pct > 2.5 or blown_cluster_pct >= 1.0:
        defects.append(f"BLOWN_HIGHLIGHT_RGB245({blown_rgb245_pct:.1f}%,cluster={blown_cluster_pct:.1f}%)")
    elif blown_pct > 12.0:
        defects.append(f"BLOWN_HIGHLIGHTS({blown_pct:.1f}%)")
    if hud_blown_pct > 18.0:
        defects.append(f"HUD_BAND_WHITEOUT({hud_blown_pct:.1f}%)")
    if hud_edge_congestion > 0.32:
        defects.append(f"HUD_OVERLAP_CONGESTION({hud_edge_congestion:.2f})")
    if ui_overlaps:
        sample = ui_overlaps[0]
        defects.append(f"UI_AABB_OVERLAP({len(ui_overlaps)}:{sample['a']}x{sample['b']})")
    if zh_leaks:
        sample = zh_leaks[0]
        defects.append(f"ZH_LOCALE_DEV_TAG_LEAK({len(zh_leaks)}:{sample['match']})")
    if hero_camouflaged:
        defects.append(f"HERO_FIGURE_GROUND_CAMOUFLAGE(dL={fg_adv['hero_delta_l']:.1f},dE={fg_adv['hero_delta_e']:.1f})")
    if clutter_no_rest:
        defects.append(f"VISUAL_CLUTTER_NO_REST_AREA(busy={fg_adv['busy_grad24_pct']:.1f}%,rest={fg_adv['rest_area_tiles_pct']:.1f}%)")
    if modal_unscrimmed:
        defects.append(f"MODAL_UNSCRIMMED_BACKDROP(ratio={fg_adv['modal_scrim_ratio']:.2f})")
    if color_cast_bad:
        defects.append(f"COLOR_CAST_DRIFT({';'.join(lab_adv['reasons'])})")
    if wcag_fails:
        s = wcag_fails[0]
        defects.append(f"WCAG_LOW_CONTRAST({len(wcag_fails)}:{s['id']}={s['contrast_ratio']:.2f}:1<{s['required_ratio']:.1f}:1)")
    if cvd_fails:
        s = cvd_fails[0]
        defects.append(f"COLORBLIND_UNSEPARABLE({len(cvd_fails)}:{s['id']}={s['mode']}:dE={s['delta_e']:.1f})")

    return FrameScore(
        name=path.stem,
        path=path,
        detail_score=detail_score,
        naturalism_score=naturalism_score,
        lighting_score=lighting_score,
        micro_macro_score=micro_macro_score,
        photorealism_score=composite,
        mean_luma=mean_luma,
        p05_luma=p05_luma,
        p95_luma=p95_luma,
        oversat_pct=oversat_pct,
        flat_patch_pct=flat_patch_pct,
        crushed_pct=crushed_pct,
        blown_pct=blown_pct,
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
        busy_grad24_pct=fg_adv["busy_grad24_pct"],
        rest_area_tiles_pct=fg_adv["rest_area_tiles_pct"],
        modal_scrim_ratio=fg_adv["modal_scrim_ratio"],
        lab_a_mean=lab_adv["lab_a_mean"],
        lab_b_mean=lab_adv["lab_b_mean"],
        lab_b_p90=lab_adv["lab_b_p90"],
        color_cast_ok=lab_adv["ok"],
        wcag_fail_count=len(wcag_fails),
        colorblind_fail_count=len(cvd_fails),
        defects=defects,
    )


def load_track_log(path: Path | None) -> tuple[list[dict[str, Any]], dict[str, dict[str, Any]]]:
    if path is None or not path.is_file():
        return [], {}
    rows: list[dict[str, Any]] = []
    by_kf: dict[str, dict[str, Any]] = {}
    with path.open("r", encoding="utf-8") as fh:
        for line in fh:
            line = line.strip()
            if not line:
                continue
            row = json.loads(line)
            rows.append(row)
            kf = row.get("keyframe")
            if kf:
                by_kf[str(kf)] = row
    return rows, by_kf


def render_annotated_contact_sheet(scores: list[FrameScore], out_path: Path) -> None:
    if not scores:
        return
    n = len(scores)
    cols = 4 if n >= 4 else n
    rows_n = math.ceil(n / cols)
    tw, th = 480, 270
    header_h = 26
    footer_h = 26
    cell_h = th + header_h + footer_h
    pad = 8
    sheet = Image.new("RGB", (cols * tw + (cols + 1) * pad, rows_n * cell_h + (rows_n + 1) * pad), (16, 18, 22))
    draw = ImageDraw.Draw(sheet)
    font = ImageFont.load_default()

    for idx, fs in enumerate(scores):
        r = idx // cols
        c = idx % cols
        ox = pad + c * (tw + pad)
        oy = pad + r * (cell_h + pad)

        # Header strip: frame name + biome + elevation + Photorealism & SOTA Grade badges
        is_warn = bool(fs.defects) or (fs.sota_grade in ("C", "F"))
        hdr_bg = (58, 24, 24) if is_warn else (24, 34, 42)
        draw.rectangle([ox, oy, ox + tw, oy + header_h], fill=hdr_bg)
        tr = fs.track or {}
        biome = tr.get("biome_code", "scene")
        elev = tr.get("y_m", 0.0)
        sota_tag = f" | SOTA={fs.sota_score:.1f}({fs.sota_grade})" if fs.sota_score is not None else ""
        hdr_txt = f"{fs.name} | {biome} y={elev:.0f}m | REAL={fs.photorealism_score:.1f}{sota_tag}"
        draw.text((ox + 6, oy + 7), hdr_txt[:74], fill=(242, 238, 224), font=font)

        # Frame thumbnail
        thumb = Image.open(fs.path).convert("RGB").resize((tw, th), Image.Resampling.LANCZOS)
        sheet.paste(thumb, (ox, oy + header_h))

        # Footer strip: sub-scores + any exposed defects
        ftr_y = oy + header_h + th
        draw.rectangle([ox, ftr_y, ox + tw, ftr_y + footer_h], fill=(20, 22, 27))
        if fs.defects:
            ftr_txt = "DEFECT: " + "; ".join(fs.defects[:2])
            ftr_col = (255, 118, 102)
        else:
            ftr_txt = (
                f"PASS  Detail:{fs.detail_score:.0f}  Nat:{fs.naturalism_score:.0f}  "
                f"Light:{fs.lighting_score:.0f}  Flat:{fs.flat_patch_pct:.0f}%  Sat:{fs.oversat_pct:.1f}%"
            )
            ftr_col = (128, 228, 168)
        draw.text((ox + 6, ftr_y + 7), ftr_txt[:74], fill=ftr_col, font=font)

    out_path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(out_path, quality=92)


def main() -> int:
    ap = argparse.ArgumentParser(
        description="Jianghu Unified Frame-Review QA (Photorealism + SOTA-Frontier Visual Critic + Domain Functional Expertise)"
    )
    ap.add_argument("--frames-dir", required=True, help="Directory with captured PNG keyframes")
    ap.add_argument("--pattern", default="*.png", help="Filename glob pattern (default: *.png)")
    ap.add_argument("--track-log", default="", help="Path to track_log.jsonl")
    ap.add_argument("--ecology", default="", help="Path to ecology_metrics.json")
    ap.add_argument("--baseline-dir", default="", help="Optional baseline frames dir for before/after comparison")
    ap.add_argument("--video", default="", help="Optional MP4 video path for SOTA V6 ffprobe bitrate check")
    ap.add_argument("--art-style", default="song_photoreal", choices=("song_photoreal", "guoman_huijuan"), help="Target art style calibration")
    ap.add_argument("--ui-layout-json", default="", help="Optional UI AABB + UiLocale::Zh text metadata JSON for overlap/dev-tag leak checks")
    ap.add_argument("--locale", default="zh", help="Active UI locale for dev-tag leak checks (default: zh)")
    ap.add_argument("--perf-telemetry", default="", help="Optional client_telemetry_v1 JSON for ADV-03 P95/P99/hitch gating")
    ap.add_argument("--render-config-json", default="", help="Optional render pitfall config JSON for ADV-06 depth-ratio/foliage audit")
    ap.add_argument("--strict-perf", action="store_true", help="ADV-03: fail when frame-budget telemetry is unmeasured")
    ap.add_argument("--strict-advanced", action="store_true", help="Enable strict ADV-01/ADV-07 per-frame gating")
    ap.add_argument("--domain-bench-bin", default="", help="Optional path to jianghu_bench executable for 7-discipline domain check")
    ap.add_argument("--domain-json", default="", help="Optional precomputed JSON for 7-discipline domain check")
    ap.add_argument("--skip-sota-critic", action="store_true", help="Skip embedded SOTA-Frontier 9-axis visual critic")
    ap.add_argument("--skip-domain-audit", action="store_true", help="Skip 7-discipline domain functional expertise audit")
    ap.add_argument("--strict-gates", action="store_true", help="Exit non-zero if visual SOTA or domain expertise gates fail")
    ap.add_argument("--label", default="Showcase", help="Run label for unified QA report title")
    ap.add_argument("--out-md", required=True, help="Output Markdown QA report path")
    ap.add_argument("--out-json", default="", help="Optional unified machine-readable JSON summary path")
    ap.add_argument("--out-sheet", default="", help="Optional annotated review contact sheet JPEG path")
    args = ap.parse_args()

    repo_root = _TOOLS_DIR.parent
    frames_dir = Path(args.frames_dir)
    pngs = sorted(Path(p) for p in glob.glob(str(frames_dir / args.pattern)))
    if not pngs:
        raise SystemExit(f"No PNG keyframes matched {frames_dir / args.pattern}")

    track_path = Path(args.track_log) if args.track_log else frames_dir / "track_log.jsonl"
    eco_path = Path(args.ecology) if args.ecology else frames_dir / "ecology_metrics.json"
    track_rows, track_by_kf = load_track_log(track_path if track_path.is_file() else None)

    ui_layout_path = Path(args.ui_layout_json) if args.ui_layout_json else None
    ui_meta = json.loads(ui_layout_path.read_text(encoding="utf-8")) if (ui_layout_path and ui_layout_path.is_file()) else {}
    per_frame_meta = ui_meta.get("frames", {}) if isinstance(ui_meta.get("frames"), dict) else {}
    global_boxes = ui_meta.get("ui_boxes") if isinstance(ui_meta.get("ui_boxes"), list) else None
    global_texts = ui_meta.get("ui_texts") if isinstance(ui_meta.get("ui_texts"), list) else None
    global_locale = str(ui_meta.get("locale", args.locale))

    # Pillar B: SOTA-Frontier 9-Axis Real-World Visual Critic + Dual-Truth V2 + Critic Advanced V3
    sota_suite: dict[str, Any] | None = None
    if not args.skip_sota_critic:
        sota_suite = _sota_critic.evaluate_sota_suite(
            paths=pngs,
            track_log=track_path if track_path.is_file() else None,
            video=Path(args.video) if args.video else None,
            art_style=args.art_style,
            ui_layout=ui_layout_path,
            locale=args.locale,
            perf_telemetry=Path(args.perf_telemetry) if args.perf_telemetry else None,
            render_config=Path(args.render_config_json) if args.render_config_json else None,
            strict_perf=args.strict_perf,
            strict_advanced=args.strict_advanced,
        )

    global_status_pairs = ui_meta.get("status_pairs") if isinstance(ui_meta.get("status_pairs"), list) else None
    global_hero_box = ui_meta.get("hero_box")
    global_target_lab = ui_meta.get("target_lab")
    global_world_median_l = ui_meta.get("world_median_l")

    scores: list[FrameScore] = []
    for p in pngs:
        tr = track_by_kf.get(p.stem) or track_by_kf.get(p.name)
        fm = per_frame_meta.get(p.stem, {}) if isinstance(per_frame_meta, dict) else {}
        boxes = fm.get("ui_boxes") or (tr.get("ui_boxes") if tr else None) or global_boxes
        texts = fm.get("ui_texts") or (tr.get("ui_texts") if tr else None) or global_texts
        pairs = fm.get("status_pairs") or (tr.get("status_pairs") if tr else None) or global_status_pairs
        h_box = fm.get("hero_box") or (tr.get("hero_box") if tr else None) or global_hero_box
        t_lab = fm.get("target_lab") or (tr.get("target_lab") if tr else None) or global_target_lab
        is_story = bool(fm.get("is_story_modal") or (tr.get("is_story_modal") if tr else False) or ui_meta.get("is_story_modal", False))
        m_bg_box = fm.get("modal_bg_box") or (tr.get("modal_bg_box") if tr else None) or ui_meta.get("modal_bg_box")
        w_ref_l = fm.get("world_median_l", (tr.get("world_median_l") if tr else None) if tr else global_world_median_l)
        loc = str(fm.get("locale") or (tr.get("locale") if tr else None) or global_locale)
        fs = analyze_frame_image(
            p,
            art_style=args.art_style,
            ui_boxes=boxes,
            ui_texts=texts,
            locale=loc,
            hero_box=h_box,
            is_story_modal=is_story,
            world_median_l=float(w_ref_l) if w_ref_l is not None else None,
            modal_bg_box=m_bg_box,
            target_lab=t_lab,
            status_pairs=pairs,
            strict_advanced=args.strict_advanced,
        )
        if tr:
            fs.track = tr
            if tr.get("world_map_open"):
                # Antique silk cartographic scroll naturally has calm parchment margins
                fs.defects = [
                    d for d in fs.defects
                    if not d.startswith("FLAT_CARTOON_SURFACE") and not d.startswith("NEAR_CAMERA_OCCLUSION")
                ]
            for an in tr.get("anomalies", []):
                fs.defects.append(f"TRACK:{an}")
        if sota_suite is not None:
            sr = sota_suite["by_name"].get(p.stem)
            if sr is not None:
                fs.sota_score = sr.composite_sota
                fs.sota_grade = sr.grade
                fs.sota_issues = list(sr.issues)
        scores.append(fs)

    # Optional baseline before-vs-after benchmark
    baseline_scores: list[FrameScore] = []
    if args.baseline_dir:
        bdir = Path(args.baseline_dir)
        if bdir.is_dir():
            for p in sorted(bdir.glob("*.png")):
                baseline_scores.append(analyze_frame_image(p))

    eco_data: dict[str, Any] | None = None
    if eco_path.is_file():
        eco_data = json.loads(eco_path.read_text(encoding="utf-8"))

    # Pillar C: Domain Functional Expertise Reality Check (7 Song disciplines + Runtime Track Invariants)
    domain_report: dict[str, Any] | None = None
    if not args.skip_domain_audit:
        domain_report = run_domain_functional_audit(
            repo_root=repo_root,
            bench_bin=Path(args.domain_bench_bin) if args.domain_bench_bin else None,
            domain_json=Path(args.domain_json) if args.domain_json else None,
        )

    if args.out_sheet:
        render_annotated_contact_sheet(scores, Path(args.out_sheet))

    avg_real = float(np.mean([s.photorealism_score for s in scores]))
    avg_det = float(np.mean([s.detail_score for s in scores]))
    avg_nat = float(np.mean([s.naturalism_score for s in scores]))
    avg_lgt = float(np.mean([s.lighting_score for s in scores]))
    avg_flat = float(np.mean([s.flat_patch_pct for s in scores]))
    avg_sat = float(np.mean([s.oversat_pct for s in scores]))
    total_visual_defects = sum(len(s.defects) for s in scores)

    # Track-level aggregate telemetry
    track_anomalies = [r for r in track_rows if r.get("anomalies")]
    regions_seen = sorted({r["region"] for r in track_rows}) if track_rows else []
    biomes_seen = sorted({r["biome_code"] for r in track_rows}) if track_rows else []
    elevs = [r["y_m"] for r in track_rows] if track_rows else [0.0]
    foot_gaps = [abs(r["foot_gap_m"]) for r in track_rows if not r["is_indoors"] and not r["on_rooftop"]]
    max_foot_gap = max(foot_gaps) if foot_gaps else 0.0
    p95_foot_gap = float(np.percentile(foot_gaps, 95)) if foot_gaps else 0.0
    runtime_checks = evaluate_runtime_functional_checks(track_rows, p95_foot_gap, track_anomalies, regions_seen, elevs)

    # Unified Dual-Critic Gate Evaluation
    visual_gate_ok = total_visual_defects == 0 and (
        sota_suite is None
        or (
            sota_suite["overall_sota"] >= 82.0
            and (sota_suite["video"] is None or sota_suite["video"]["v6_bitrate_pass"])
        )
    )
    domain_gate_ok = all(c["passed"] for c in runtime_checks) and (
        domain_report is None or (domain_report["available"] and domain_report["all_passed"])
    )
    overall_verdict = "PASS" if (visual_gate_ok and domain_gate_ok) else "WARN"
    if (domain_report is not None and domain_report["available"] and not domain_report["all_passed"]) or (
        sota_suite is not None and sota_suite["overall_sota"] < 75.0
    ):
        overall_verdict = "FAIL"

    lines: list[str] = []
    lines.append(f"# 行者江湖 (Jianghu) — Unified Frame-Review QA, SOTA-Frontier Visual & Domain Functional Critic ({args.label})")
    lines.append("")
    lines.append(f"- **Unified Dual-Critic Verdict**: **`{overall_verdict}`** (Visual Critic: `{'PASS' if visual_gate_ok else 'WARN'}` | Domain Functional Expertise: `{'PASS' if domain_gate_ok else 'WARN'}`)")
    lines.append(f"- **Frames Audited**: `{len(scores)}` (`{frames_dir}`)")
    lines.append(f"- **Composite Photorealism Score**: **`{avg_real:.1f} / 100`** (Detail `{avg_det:.1f}` | Naturalism `{avg_nat:.1f}` | Lighting `{avg_lgt:.1f}`)")
    lines.append(f"- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `{avg_flat:.1f}%` | Mean oversaturated neon pixels `{avg_sat:.2f}%`")
    lines.append(f"- **Visual + Track Defect Flags**: `{total_visual_defects}` across `{len(scores)}` keyframes (`{len(track_anomalies)}` / `{len(track_rows)}` total track frames)")
    if sota_suite is not None:
        ax = sota_suite["axes"]
        vid = sota_suite["video"]
        v_txt = f" | Video `{vid['video_bitrate_mbps']:.2f} Mbps` ({'PASS' if vid['v6_bitrate_pass'] else 'FAIL'})" if vid else ""
        lines.append(
            f"- **SOTA-Frontier Real-World Visual Critic**: **`{sota_suite['overall_sota']:.1f} / 100` (Grade `{sota_suite['overall_grade']}`)** | "
            f"`S/A`: `{sota_suite['s_or_a']} / {len(scores)}` | `PBR {ax['pbr_coherence']:.1f}` | `M3 Grain {ax['m3_interior_grain']:.1f}` | "
            f"`HUD {ax['hud_ux_balance']:.1f}` | `Pareto {ax['efficiency_pareto']:.1f}`{v_txt}"
        )
    if domain_report is not None:
        if domain_report["available"]:
            lines.append(
                f"- **Domain Functional Expertise Reality Check**: **`{domain_report['passed']}/{domain_report['total']} PASS` (`{domain_report['overall_pct']:.2f}%`)** "
                f"| Hash `{domain_report['hash']}` ({domain_report['elapsed_ms']:.1f} ms) | Runtime Invariants `{sum(1 for c in runtime_checks if c['passed'])}/{len(runtime_checks)} PASS`"
            )
        else:
            lines.append(f"- **Domain Functional Expertise Reality Check**: `UNAVAILABLE` ({domain_report.get('error', 'not run')})")
    if args.out_sheet:
        lines.append(f"- **Annotated QA Contact Sheet**: `{Path(args.out_sheet).name}`")
    lines.append("")

    if baseline_scores:
        b_real = float(np.mean([s.photorealism_score for s in baseline_scores]))
        b_det = float(np.mean([s.detail_score for s in baseline_scores]))
        b_nat = float(np.mean([s.naturalism_score for s in baseline_scores]))
        b_lgt = float(np.mean([s.lighting_score for s in baseline_scores]))
        b_flat = float(np.mean([s.flat_patch_pct for s in baseline_scores]))
        b_sat = float(np.mean([s.oversat_pct for s in baseline_scores]))
        lines.append("## 1. Quantitative Before → After Photorealism Delta")
        lines.append("")
        lines.append("| Metric | Baseline | Current Run | Delta |")
        lines.append("|---|---:|---:|---:|")
        lines.append(f"| Composite Photorealism Score | {b_real:.1f} | **{avg_real:.1f}** | **{avg_real - b_real:+.1f}** |")
        lines.append(f"| Micro-Texture Detail (Laplacian + Sobel) | {b_det:.1f} | **{avg_det:.1f}** | **{avg_det - b_det:+.1f}** |")
        lines.append(f"| Naturalism (Anti-Cartoon) | {b_nat:.1f} | **{avg_nat:.1f}** | **{avg_nat - b_nat:+.1f}** |")
        lines.append(f"| Photographic Lighting & Range | {b_lgt:.1f} | **{avg_lgt:.1f}** | **{avg_lgt - b_lgt:+.1f}** |")
        lines.append(f"| Flat Cartoon Patch % (lower = better) | {b_flat:.1f}% | **{avg_flat:.1f}%** | **{avg_flat - b_flat:+.1f}%** |")
        lines.append(f"| Oversaturated Neon % (lower = better) | {b_sat:.2f}% | **{avg_sat:.2f}%** | **{avg_sat - b_sat:+.2f}%** |")
        lines.append("")

    if sota_suite is not None:
        ax = sota_suite["axes"]
        lines.append("## 2. SOTA-Frontier 9-Axis Real-World Visual Critic Scorecard")
        lines.append("")
        lines.append("| # | Frontier Visual Axis | Score | Target | Pareto Role |")
        lines.append("|---|---|---:|---:|---|")
        lines.append(f"| 1 | Depth & Atmospheric Perspective | **{ax['depth_grandeur']:.1f}** | ≥ 84.0 | Grandeur & spatial scale |")
        lines.append(f"| 2 | Multi-Scale PBR Material Coherence | **{ax['pbr_coherence']:.1f}** | ≥ 86.0 | Tactile photorealism without noise |")
        lines.append(f"| 3 | Non-Silhouette Interior Grain (M3) | **{ax['m3_interior_grain']:.1f}** | ≥ 80.0 | Anti-clay interior surface texture |")
        lines.append(f"| 4 | Filmic Lighting & Chiaroscuro | **{ax['lighting_chiaroscuro']:.1f}** | ≥ 84.0 | AgX dynamic range & sky-bounce fill |")
        lines.append(f"| 5 | Gameplay Silhouette & Readability | **{ax['gameplay_readability']:.1f}** | ≥ 86.0 | Action clarity over raw realism |")
        lines.append(f"| 6 | Architectural & Botanical Craft | **{ax['structural_botanical']:.1f}** | ≥ 84.0 | *Yingzao Fashi* structure & natural flora |")
        lines.append(f"| 7 | HUD Ergonomics & CinemaScope Framing | **{ax['hud_ux_balance']:.1f}** | ≥ 88.0 | Low occlusion & clean theatrical matte |")
        lines.append(f"| 8 | Temporal Stability & Zero Pop-In | **{ax['temporal_stability']:.1f}** | ≥ 90.0 | Frame-0 readiness & lighting coherence |")
        lines.append(f"| 9 | Efficiency-Weighted Pareto Index | **{ax['efficiency_pareto']:.1f}** | ≥ 94.0 | Quality vs 60 Hz headroom & zero anomalies |")
        lines.append("")
        if sota_suite["top_fixes"]:
            lines.append("**Top Highest-ROI Visual Remediation Items**:")
            for idx, (roi, desc) in enumerate(sota_suite["top_fixes"], 1):
                lines.append(f"{idx}. **[ROI {roi:.1f}]** {desc}")
            lines.append("")

    if domain_report is not None or runtime_checks:
        lines.append("## 3. Domain Functional Expertise Reality Check (Song Disciplines + Runtime Invariants)")
        lines.append("")
        if domain_report is not None and domain_report["available"]:
            lines.append("| Discipline | Domain Expertise Area | Status | Score | Functional Observation | Pareto Trade-Off |")
            lines.append("|---|---|:---:|---:|---|---|")
            for chk in domain_report["checks"]:
                st = "**PASS**" if chk["passed"] else "**FAIL**"
                obs = chk["observation"].replace("|", "·")
                trd = chk["trade_off"].replace("|", "·")
                lines.append(
                    f"| `{chk['code']}` | {chk['title_zh']} | {st} | **{chk['score_pct']:.2f}%** | "
                    f"{obs} | {trd} |"
                )
            lines.append("")
        elif domain_report is not None:
            lines.append(f"- Warning: Domain audit binary unavailable — {domain_report.get('error', 'unknown')}")
            lines.append("")
        if runtime_checks:
            lines.append("| Runtime Functional Invariant | Domain Area | Status | Measured Telemetry |")
            lines.append("|---|---|:---:|---|")
            for rc in runtime_checks:
                st = "**PASS**" if rc["passed"] else "**FAIL**"
                lines.append(f"| `{rc['code']}` | {rc['title_zh']} | {st} | {rc['metric']} |")
            lines.append("")

    if eco_data:
        m = eco_data["metrics"]
        lines.append("## 4. Region 8 Geomorphology & Quantitative Ecology Coverage Audit")
        lines.append("")
        lines.append(f"- **Preserve Area**: `{m['area_hectares']:.2f} ha` (`128 m × 128 m` @ `1.0 m` geological grid)")
        lines.append(f"- **Elevation Relief**: `0.0 → {m['max_elevation_m']:.2f} m` (mean `{m['mean_elevation_m']:.2f} m`), mean slope `{m['mean_slope_deg']:.1f}°`, steep cliff/strata `{m['steep_cliff_pct']:.1f}%`")
        lines.append(f"- **Stream Power Law D8 Hydrology**: max flow accumulation `{m['max_flow_accum_cells']:.0f}` cells")
        lines.append(f"- **Ecological Biomass & Biodiversity**: `{m['tree_count']}` trees (`{m['tree_density_per_ha']:.1f}/ha`), `{m['understory_count']}` understory flora (`{m['understory_density_per_ha']:.1f}/ha`), `{m['boulder_count']}` geological boulders")
        lines.append(f"- **Shannon-Wiener Diversity Indices**: Biome $H' = {m['shannon_biome_diversity']:.3f}$ | Forest Species $H' = {m['shannon_tree_diversity']:.3f}$")
        lines.append("")
        lines.append("| GeoBiome | Chinese Name | Coverage % |")
        lines.append("|---|---|---:|")
        for code, zh, pct in eco_data["biome_names"]:
            lines.append(f"| `{code}` | {zh} | {pct:.2f}% |")
        lines.append("")

    if track_rows:
        lines.append("## 5. Lifetime Track Telemetry Audit (`track_log.jsonl`)")
        lines.append("")
        lines.append(f"- **Total Recorded Frames**: `{len(track_rows)}` (Day `{track_rows[0]['day']}` → `{track_rows[-1]['day']}`)")
        lines.append(f"- **Regions Traversed ({len(regions_seen)})**: {', '.join(regions_seen)}")
        lines.append(f"- **Biomes Sampled ({len(biomes_seen)})**: `{', '.join(biomes_seen)}`")
        lines.append(f"- **Elevation Span Traversed**: `{min(elevs):.2f} m` → `{max(elevs):.2f} m`")
        lines.append(f"- **Outdoor Grounding Accuracy**: P95 `|foot_gap| = {p95_foot_gap:.3f} m`, Max `|foot_gap| = {max_foot_gap:.3f} m`")
        lines.append(f"- **Runtime Anomalies**: `{len(track_anomalies)}` frames flagged")
        if track_anomalies:
            lines.append("")
            lines.append("First 10 flagged track frames:")
            for r in track_anomalies[:10]:
                lines.append(
                    f"  - Frame `{r['frame']}` (`{r['region']}` / `{r['biome_code']}` @ `({r['x_m']:.1f}, {r['y_m']:.1f}, {r['z_m']:.1f})`): `{', '.join(r['anomalies'])}`"
                )
        lines.append("")

    lines.append("## 6. Unified Per-Keyframe Photorealism & SOTA Visual Scorecard")
    lines.append("")
    lines.append("| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | SOTA | Grade | Status / Defects |")
    lines.append("|---|---|---:|---:|---:|---:|---:|---:|---:|---:|:---:|---|")
    for fs in scores:
        tr = fs.track or {}
        zone = tr.get("biome_zh") or tr.get("room_zh") or "-"
        elev_str = f"{tr['y_m']:.1f}m" if "y_m" in tr else "-"
        sota_str = f"**{fs.sota_score:.1f}**" if fs.sota_score is not None else "-"
        grade_str = f"**{fs.sota_grade}**" if fs.sota_grade is not None else "-"
        all_flags = list(fs.defects)
        for iss in fs.sota_issues:
            if iss not in all_flags:
                all_flags.append(f"SOTA:{iss}")
        status = "**PASS**" if not all_flags else "WARN: " + "; ".join(all_flags)
        lines.append(
            f"| `{fs.name}` | {zone} | {elev_str} | **{fs.photorealism_score:.1f}** | {fs.detail_score:.0f} | "
            f"{fs.naturalism_score:.0f} | {fs.lighting_score:.0f} | {fs.flat_patch_pct:.1f}% | "
            f"{fs.oversat_pct:.1f}% | {sota_str} | {grade_str} | {status} |"
        )
    lines.append("")

    out_md = Path(args.out_md)
    out_md.parent.mkdir(parents=True, exist_ok=True)
    out_md.write_text("\n".join(lines), encoding="utf-8")

    if args.out_json:
        payload = {
            "label": args.label,
            "verdict": overall_verdict,
            "visual_gate_ok": visual_gate_ok,
            "domain_gate_ok": domain_gate_ok,
            "photorealism": {
                "frames": len(scores),
                "composite": round(avg_real, 2),
                "detail": round(avg_det, 2),
                "naturalism": round(avg_nat, 2),
                "lighting": round(avg_lgt, 2),
                "flat_patch_pct": round(avg_flat, 2),
                "oversat_pct": round(avg_sat, 3),
                "visual_defects": total_visual_defects,
                "track_anomalies": len(track_anomalies),
                "max_blown_rgb245_pct": round(max((s.blown_rgb245_pct for s in scores), default=0.0), 2),
                "max_flat_occlusion_pct": round(max((s.max_flat_occlusion_pct for s in scores), default=0.0), 2),
                "ui_overlaps": sum(s.ui_overlap_count for s in scores),
                "zh_dev_tag_leaks": sum(s.zh_dev_tag_leaks for s in scores),
            },
            "sota_visual_critic": (
                {
                    "overall_sota": round(sota_suite["overall_sota"], 2),
                    "grade": sota_suite["overall_grade"],
                    "s_or_a_frames": sota_suite["s_or_a"],
                    "total_issues": sota_suite["total_issues"],
                    "axes": {k: round(v, 2) for k, v in sota_suite["axes"].items()},
                    "video": sota_suite["video"],
                    "critic_advanced_v3": sota_suite["critic_advanced_v3"],
                }
                if sota_suite is not None
                else None
            ),
            "critic_advanced_v3": sota_suite["critic_advanced_v3"] if sota_suite is not None else None,
            "domain_functional_expertise": domain_report,
            "runtime_functional_checks": runtime_checks,
        }
        out_json = Path(args.out_json)
        out_json.parent.mkdir(parents=True, exist_ok=True)
        out_json.write_text(json.dumps(payload, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    sota_tag = (
        f" | SOTA={sota_suite['overall_sota']:.1f}/100({sota_suite['overall_grade']})"
        if sota_suite is not None
        else ""
    )
    dom_tag = (
        f" | Domain={domain_report['passed']}/{domain_report['total']}({domain_report['overall_pct']:.2f}%)"
        if (domain_report is not None and domain_report["available"])
        else ""
    )
    print(
        f"[frame_review_qa] {overall_verdict} | {len(scores)} frames | photorealism={avg_real:.1f}/100 "
        f"(detail={avg_det:.1f}, nat={avg_nat:.1f}, light={avg_lgt:.1f}) | "
        f"flat={avg_flat:.1f}% sat={avg_sat:.2f}% | defects={total_visual_defects}{sota_tag}{dom_tag} | report={out_md}"
    )
    if args.strict_gates and overall_verdict != "PASS":
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
