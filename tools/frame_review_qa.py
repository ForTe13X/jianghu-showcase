#!/usr/bin/env python3
"""
M26: Automated Lifetime Track & Photorealism Frame-Review QA Engine for 行者江湖 (Jianghu).

Analyzes captured gameplay keyframes (PIL + NumPy) together with per-frame engine telemetry
(`track_log.jsonl`) and geomorphology/ecology metrics (`ecology_metrics.json`) to expose visual,
material, lighting, and spatial defects before human inspection:
  1. Micro-Texture Detail Score (Laplacian high-frequency variance + Sobel gradient richness).
  2. Naturalism / Anti-Cartoon Score (penalizes oversaturated plastic pixels & flat cel-shaded blocks).
  3. Photographic Lighting & Dynamic Range Score (5th..95th luminance spread, shadow depth, clip guards).
  4. Anti-Cartoon Micro-to-Macro Texture Ratio (distinguishes real photogrammetry grain from flat polygons).
  5. Optional Before-vs-After Baseline Comparison (e.g., M23 baseline vs. M24-M26 photorealism upgrade).
  6. Lifetime Track Spatial/Physics/Camera/Biome Audit (`track_log.jsonl`) + Annotated Contact Sheet.
"""

from __future__ import annotations

import argparse
import glob
import json
import math
import os
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

import numpy as np
from PIL import Image, ImageDraw, ImageFont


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
    defects: list[str] = field(default_factory=list)
    track: dict[str, Any] | None = None


def rgb_to_hsv_np(rgb: np.ndarray) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Vectorized RGB [0..1] -> (H, S, V) without OpenCV."""
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    cmax = np.maximum(np.maximum(r, g), b)
    cmin = np.minimum(np.minimum(r, g), b)
    delta = cmax - cmin
    sat = np.where(cmax > 1e-5, delta / np.maximum(cmax, 1e-5), 0.0)
    val = cmax
    return delta, sat, val


def analyze_frame_image(path: Path) -> FrameScore:
    img = Image.open(path).convert("RGB")
    arr = np.asarray(img, dtype=np.float32) / 255.0
    h, w, _ = arr.shape

    # Crop central 3D gameplay viewport (skip top caption/HUD 11% & bottom deck 16%)
    y0, y1 = int(h * 0.11), int(h * 0.84)
    x0, x1 = int(w * 0.04), int(w * 0.96)
    vp = arr[y0:y1, x0:x1]

    # Perceived luminance (Rec.709)
    luma = 0.2126 * vp[..., 0] + 0.7152 * vp[..., 1] + 0.0722 * vp[..., 2]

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
    oversat_pct = float(np.mean((sat > 0.68) & (val > 0.45)) * 100.0)
    mean_sat = float(np.mean(sat))

    # 3. Photographic Lighting & Dynamic Range
    mean_luma = float(np.mean(luma) * 255.0)
    p05_luma = float(np.percentile(luma, 5) * 255.0)
    p95_luma = float(np.percentile(luma, 95) * 255.0)
    dyn_range = p95_luma - p05_luma
    crushed_pct = float(np.mean(luma < (10.0 / 255.0)) * 100.0)
    blown_pct = float(np.mean(luma > (248.0 / 255.0)) * 100.0)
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
    clip_pen = max(0.0, crushed_pct - 8.0) * 1.2 + max(0.0, blown_pct - 6.0) * 1.8
    lighting_score = min(100.0, max(0.0, range_pts + relief_pts + 15.0 - clip_pen))
    micro_macro_score = min(100.0, max(0.0, (micro_ratio / 0.72) * 100.0))

    composite = (
        0.34 * detail_score
        + 0.30 * naturalism_score
        + 0.24 * lighting_score
        + 0.12 * micro_macro_score
    )

    defects: list[str] = []
    if flat_patch_pct > 26.0:
        defects.append(f"FLAT_CARTOON_SURFACE({flat_patch_pct:.0f}% flat tiles)")
    if oversat_pct > 14.0:
        defects.append(f"CARTOON_OVERSAT({oversat_pct:.1f}% neon px)")
    if dyn_range < 92.0:
        defects.append(f"WASHED_OUT_RANGE(p95-p05={dyn_range:.0f})")
    if detail_score < 52.0:
        defects.append(f"LOW_TEXTURE_DETAIL({detail_score:.0f}/100)")
    if crushed_pct > 22.0:
        defects.append(f"CRUSHED_SHADOWS({crushed_pct:.1f}%)")
    if blown_pct > 12.0:
        defects.append(f"BLOWN_HIGHLIGHTS({blown_pct:.1f}%)")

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

        # Header strip: frame name + biome + elevation + photorealism score badge
        is_warn = bool(fs.defects)
        hdr_bg = (58, 24, 24) if is_warn else (24, 34, 42)
        draw.rectangle([ox, oy, ox + tw, oy + header_h], fill=hdr_bg)
        tr = fs.track or {}
        biome = tr.get("biome_code", "scene")
        elev = tr.get("y_m", 0.0)
        slope = tr.get("slope_deg", 0.0)
        hdr_txt = f"{fs.name} | {biome} | y={elev:.1f}m slp={slope:.0f}deg | REAL={fs.photorealism_score:.1f}/100"
        draw.text((ox + 6, oy + 7), hdr_txt, fill=(242, 238, 224), font=font)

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
    ap = argparse.ArgumentParser(description="Jianghu M26 Lifetime Track & Photorealism Frame QA")
    ap.add_argument("--frames-dir", required=True, help="Directory with captured PNG keyframes")
    ap.add_argument("--pattern", default="*.png", help="Filename glob pattern (default: *.png)")
    ap.add_argument("--track-log", default="", help="Path to track_log.jsonl")
    ap.add_argument("--ecology", default="", help="Path to ecology_metrics.json")
    ap.add_argument("--baseline-dir", default="", help="Optional baseline frames dir for before/after comparison")
    ap.add_argument("--out-md", required=True, help="Output Markdown QA report path")
    ap.add_argument("--out-sheet", default="", help="Optional annotated review contact sheet JPEG path")
    args = ap.parse_args()

    frames_dir = Path(args.frames_dir)
    pngs = sorted(Path(p) for p in glob.glob(str(frames_dir / args.pattern)))
    if not pngs:
        raise SystemExit(f"No PNG keyframes matched {frames_dir / args.pattern}")

    track_path = Path(args.track_log) if args.track_log else frames_dir / "track_log.jsonl"
    eco_path = Path(args.ecology) if args.ecology else frames_dir / "ecology_metrics.json"
    track_rows, track_by_kf = load_track_log(track_path if track_path.is_file() else None)

    scores: list[FrameScore] = []
    for p in pngs:
        fs = analyze_frame_image(p)
        tr = track_by_kf.get(p.stem)
        if tr:
            fs.track = tr
            if tr.get("world_map_open"):
                # Antique silk cartographic scroll naturally has calm parchment margins
                fs.defects = [d for d in fs.defects if not d.startswith("FLAT_CARTOON_SURFACE")]
            for an in tr.get("anomalies", []):
                fs.defects.append(f"TRACK:{an}")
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

    lines: list[str] = []
    lines.append("# 行者江湖 (Jianghu) — M24–M26 Lifetime Track & Photorealism Frame-Review QA")
    lines.append("")
    lines.append(f"- **Frames Audited**: `{len(scores)}` (`{frames_dir}`)")
    lines.append(f"- **Composite Photorealism Score**: **`{avg_real:.1f} / 100`** (Detail `{avg_det:.1f}` | Naturalism `{avg_nat:.1f}` | Lighting `{avg_lgt:.1f}`)")
    lines.append(f"- **Anti-Cartoon Guardrails**: Mean flat-tile fraction `{avg_flat:.1f}%` | Mean oversaturated neon pixels `{avg_sat:.2f}%`")
    lines.append(f"- **Visual + Track Defect Flags**: `{total_visual_defects}` across `{len(scores)}` keyframes (`{len(track_anomalies)}` / `{len(track_rows)}` total track frames)")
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
        lines.append("## 1. Quantitative Before → After Photorealism Delta (vs. M23 Baseline)")
        lines.append("")
        lines.append("| Metric | M23 Baseline | M24–M26 Realism | Delta |")
        lines.append("|---|---:|---:|---:|")
        lines.append(f"| Composite Photorealism Score | {b_real:.1f} | **{avg_real:.1f}** | **{avg_real - b_real:+.1f}** |")
        lines.append(f"| Micro-Texture Detail (Laplacian + Sobel) | {b_det:.1f} | **{avg_det:.1f}** | **{avg_det - b_det:+.1f}** |")
        lines.append(f"| Naturalism (Anti-Cartoon) | {b_nat:.1f} | **{avg_nat:.1f}** | **{avg_nat - b_nat:+.1f}** |")
        lines.append(f"| Photographic Lighting & Range | {b_lgt:.1f} | **{avg_lgt:.1f}** | **{avg_lgt - b_lgt:+.1f}** |")
        lines.append(f"| Flat Cartoon Patch % (lower = better) | {b_flat:.1f}% | **{avg_flat:.1f}%** | **{avg_flat - b_flat:+.1f}%** |")
        lines.append(f"| Oversaturated Neon % (lower = better) | {b_sat:.2f}% | **{avg_sat:.2f}%** | **{avg_sat - b_sat:+.2f}%** |")
        lines.append("")

    if eco_data:
        m = eco_data["metrics"]
        lines.append("## 2. Region 8 Geomorphology & Quantitative Ecology Coverage Audit")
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
        lines.append("## 3. Lifetime Track Telemetry Audit (`track_log.jsonl`)")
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

    lines.append("## 4. Per-Keyframe Photorealism & Defect Scorecard")
    lines.append("")
    lines.append("| Keyframe | Biome / Zone | Elev | Real | Detail | Nat | Light | Flat% | Sat% | Luma (p05–p95) | Status / Defects |")
    lines.append("|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|")
    for fs in scores:
        tr = fs.track or {}
        zone = tr.get("biome_zh") or tr.get("room_zh") or "-"
        elev_str = f"{tr['y_m']:.1f}m" if "y_m" in tr else "-"
        status = "**PASS**" if not fs.defects else "WARN: " + "; ".join(fs.defects)
        lines.append(
            f"| `{fs.name}` | {zone} | {elev_str} | **{fs.photorealism_score:.1f}** | {fs.detail_score:.0f} | "
            f"{fs.naturalism_score:.0f} | {fs.lighting_score:.0f} | {fs.flat_patch_pct:.1f}% | "
            f"{fs.oversat_pct:.1f}% | {fs.p05_luma:.0f}–{fs.p95_luma:.0f} | {status} |"
        )
    lines.append("")

    out_md = Path(args.out_md)
    out_md.parent.mkdir(parents=True, exist_ok=True)
    out_md.write_text("\n".join(lines), encoding="utf-8")
    print(
        f"[frame_review_qa] {len(scores)} frames | photorealism={avg_real:.1f}/100 "
        f"(detail={avg_det:.1f}, nat={avg_nat:.1f}, light={avg_lgt:.1f}) | "
        f"flat={avg_flat:.1f}% sat={avg_sat:.2f}% | defects={total_visual_defects} | report={out_md}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
