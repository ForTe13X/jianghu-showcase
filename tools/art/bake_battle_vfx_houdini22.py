#!/usr/bin/env python3
"""Wave-16 (`M124`) Track `W16-2` + Wave-21 (`M129`) Track `W21-1` — Native Houdini 22.0.508 Indie Battle VFX Baker.

Uses 100% NATIVE SideFX Houdini 22.0.508 Indie nodes (ZERO SideFX Labs dependencies, ZERO `C:` writes,
Charter Law 10 portable lazy tool lookup via `tools/art/tool_paths.py`) combining Copernicus 2.0
(`sopimport`, `rasterizecurves`, `curlnoise`, `worleynoise`, `fractalnoise`, `flow_projectnondivergentmultigrid`,
`flow_block_begin`, `flow_block_end`, `distort`, `streakblur`, `glow`, `heatdistort`, `sdfshape`,
`sdftomono`, `heighttonormal`, `refractfromheight`, `channelextract`, `bright`, `blur`, `rop_image`) and Sparse 3D Pyro
(`pyrosolver`, `volumerasterizeattributes`, `volumewrangle`) to bake 7 high-craft wuxia battle VFX
asset sets (15 RGBA8 PNGs + `battle_vfx_manifest.json`, total VRAM = 13.25 MiB <= 16.0 MiB):

  1. `blade_slash_ink_flow.png` (1024x512) + `blade_slash_flow_uv.png` (512x256)
  2. `evade_wind_shear_atlas.png` (512x512 4x4) + `evade_wind_shear_flow.png` (256x256 4x4)
  3. `parry_clash_sparks_atlas.png` (512x512 4x4)
  4. `qi_shockwave_refract.png` (512x512)
  5. `battle_ember_wake_6way.png` (512x512 4x4) + `battle_ember_wake_6way_neg.png` (512x512 4x4) + `battle_ember_wake_flow.png` (256x256 4x4)
  6. `battle_dust_kick_6way.png` (512x512 4x4) + `battle_dust_kick_6way_neg.png` (512x512 4x4) + `battle_dust_kick_flow.png` (256x256 4x4)
  7. `forma_vfx` (Wave-21 FORMA wuxia sword-wave & steel-clash Copernicus pack, 3x 512x512 linear RGBA8):
     - `forma_edge_streak_erosion.png` (512x512, U-tiled leading edge / Worley-FBM erosion / velocity streaks / alpha)
     - `forma_qi_tendrils_alpha.png` (512x512, U-tiled Worley F2-F1 + curl-advected branching qi tendrils)
     - `forma_anamorphic_clash.png` (512x512, horizontal anamorphic steel-clash cross + tight radial spark needles)

Example commands
    python tools/art/bake_battle_vfx_houdini22.py --battle-set blade_slash --check
    python tools/art/bake_battle_vfx_houdini22.py --forma-only --ocl-device CPU --max-threads 8 [--preview-out <png>]
    python tools/art/bake_battle_vfx_houdini22.py --audit
    python tools/art/bake_battle_vfx_houdini22.py --write [--preview-out <png>]
"""
from __future__ import annotations

import argparse
from collections.abc import Callable
from contextlib import nullcontext
import hashlib
import io
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
from typing import Any, NamedTuple
from zipfile import ZIP_DEFLATED, BadZipFile, ZipFile

import numpy as np
from PIL import Image, ImageDraw, ImageFont

REPO_ROOT = Path(__file__).resolve().parents[2]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from tools.art.tool_paths import (  # noqa: E402
    build_houdini_safe_env,
    find_houdini_executable,
    houdini_batch_session,
    houdini_review_dir,
    houdini_scene_extension,
    houdini_scratch_dir,
    resolve_temp_dir,
)

DEFAULT_OUT_DIR = REPO_ROOT / "rust" / "assets" / "vfx" / "battle"
MANIFEST_NAME = "battle_vfx_manifest.json"
MAX_VRAM_MIB = 16.0
VOL_RES = 56


# ---------------------------------------------------------------------------
# Numeric & Image Helpers
# ---------------------------------------------------------------------------


def _to_u8(arr: np.ndarray) -> np.ndarray:
    return np.clip(np.rint(np.clip(arr, 0.0, 1.0) * 255.0), 0, 255).astype(np.uint8)


def _smoothstep(edge0: float | np.ndarray, edge1: float | np.ndarray, x: np.ndarray) -> np.ndarray:
    t = np.clip((x - edge0) / np.maximum(edge1 - edge0, 1e-6), 0.0, 1.0)
    return (t * t * (3.0 - 2.0 * t)).astype(np.float32)


def _norm01(arr: np.ndarray, lo_pct: float = 1.0, hi_pct: float = 99.0) -> np.ndarray:
    lo = float(np.percentile(arr, lo_pct))
    hi = float(np.percentile(arr, hi_pct))
    return np.clip((arr - lo) / max(hi - lo, 1e-5), 0.0, 1.0).astype(np.float32)


def _mono(arr: np.ndarray) -> np.ndarray:
    return arr[:, :, 0] if arr.ndim == 3 else arr


def _load_f32(path: Path) -> np.ndarray:
    with Image.open(path) as im:
        arr = np.asarray(im, dtype=np.float32)
    if arr.max() > 255.5:
        arr /= 65535.0
    else:
        arr /= 255.0
    return np.clip(arr, 0.0, 1.0).astype(np.float32)


def _resize_f32(arr: np.ndarray, w: int, h: int) -> np.ndarray:
    if arr.shape[0] == h and arr.shape[1] == w:
        return arr
    if arr.ndim == 2:
        im = Image.fromarray(arr.astype(np.float32), mode="F").resize((w, h), Image.Resampling.BICUBIC)
        return np.clip(np.asarray(im, dtype=np.float32), 0.0, 1.0)
    chans = [
        np.clip(
            np.asarray(
                Image.fromarray(arr[:, :, c].astype(np.float32), mode="F").resize((w, h), Image.Resampling.BICUBIC),
                dtype=np.float32,
            ),
            0.0,
            1.0,
        )
        for c in range(arr.shape[2])
    ]
    return np.stack(chans, axis=-1)


def _resize_rgba(arr_f32: np.ndarray, w: int, h: int) -> np.ndarray:
    im = Image.fromarray(_to_u8(arr_f32), mode="RGBA").resize((w, h), Image.Resampling.BICUBIC)
    return np.asarray(im, dtype=np.float32) / 255.0


def _cell_border_mask(cell_size: int) -> np.ndarray:
    yy, xx = np.mgrid[0:cell_size, 0:cell_size].astype(np.float32)
    u = (xx + 0.5) / float(cell_size)
    v = (yy + 0.5) / float(cell_size)
    edge = np.minimum(np.minimum(u, 1.0 - u), np.minimum(v, 1.0 - v))
    m_edge = _smoothstep(0.024, 0.092, edge)
    r = np.hypot(u * 2.0 - 1.0, v * 2.0 - 1.0)
    m_rad = 1.0 - _smoothstep(0.84, 0.975, r)
    return (m_edge * m_rad).astype(np.float32)


def _spherical_edge_mask(res: int) -> np.ndarray:
    c = np.linspace(-1.0, 1.0, res, dtype=np.float32)
    zz, yy, xx = np.meshgrid(c, c, c, indexing="ij")
    r = np.sqrt(xx * xx + yy * yy + zz * zz)
    return (1.0 - _smoothstep(0.75, 0.96, r)).astype(np.float32)


def _render_cop(
    copnet: Any,
    src_node: Any,
    out_idx: int,
    out_path: Path,
    *,
    w: int,
    h: int,
    border: str = "clamp",
) -> np.ndarray:
    rop = copnet.createNode("rop_image")
    try:
        rop.setInput(0, src_node, out_idx)
        rop.parm("setres").set(1)
        rop.parm("res1").set(w)
        rop.parm("res2").set(h)
        rop.parm("setborder").set(1)
        rop.parm("border").set(border)
        rop.parm("colorconversion").set("raw")
        out_path.parent.mkdir(parents=True, exist_ok=True)
        rop.parm("copoutput").set(out_path.as_posix())
        rop.parm("execute").pressButton()
        if errors := rop.errors():
            raise RuntimeError(f"Copernicus render failed for {out_path.name}: {' '.join(errors)}")
    finally:
        rop.destroy()
    return _resize_f32(_load_f32(out_path), w, h)


def _render_cop_signed_xy(
    copnet: Any,
    vec_node: Any,
    out_idx: int,
    tmp_dir: Path,
    tag: str,
    *,
    w: int,
    h: int,
    scale: float = 0.45,
    border: str = "clamp",
) -> tuple[np.ndarray, np.ndarray]:
    """Extract signed X and Y velocity channels from a Copernicus UV/Vector node centered at 0.5."""
    out_xy: list[np.ndarray] = []
    for ch_idx, suf in ((0, "x"), (1, "y")):
        ce = copnet.createNode("channelextract")
        ce.setInput(0, vec_node, out_idx)
        ce.parm("channel").set(ch_idx)
        br = copnet.createNode("bright")
        br.setInput(0, ce, 0)
        br.parm("bright").set(scale)
        br.parm("shift").set(0.5)
        arr = _mono(_render_cop(copnet, br, 0, tmp_dir / f"_{tag}_v{suf}.png", w=w, h=h, border=border))
        br.destroy()
        ce.destroy()
        out_xy.append(arr)
    return out_xy[0], out_xy[1]


def _channel_stats(u8: np.ndarray) -> dict[str, dict[str, float]]:
    """Normalized [0.0..1.0] per-channel RGBA8 statistics (matching W16-4 `battle_vfx_audit.py`)."""
    f32 = u8.astype(np.float32) / 255.0
    stats: dict[str, dict[str, float]] = {}
    for idx, ch in enumerate(("r", "g", "b", "a")):
        c = f32[:, :, idx]
        stats[ch] = {
            "min": round(float(np.min(c)), 4),
            "max": round(float(np.max(c)), 4),
            "mean": round(float(np.mean(c)), 4),
            "std": round(float(np.std(c)), 4),
        }
    return stats


def _save_rgba_png(path: Path, u8: np.ndarray) -> tuple[int, str]:
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_suffix(".png.tmp")
    Image.fromarray(u8, mode="RGBA").save(tmp, format="PNG", optimize=True)
    tmp.replace(path)
    raw = path.read_bytes()
    return len(raw), hashlib.sha256(raw).hexdigest()


# ---------------------------------------------------------------------------
# Set 1: Blade Slash Ink-Flow (`1024x512`) + Optical Flow (`512x256`)
# ---------------------------------------------------------------------------


def bake_set1_blade_slash(hou: Any, tmp_dir: Path) -> tuple[np.ndarray, np.ndarray, list[str]]:
    """Copernicus 2.0 swept wuxia calligraphy curves + multigrid divergence-free fluid advection."""
    hou.hipFile.clear(suppress_save_prompt=True)
    hou.setFps(24)
    obj = hou.node("/obj")
    geo = obj.createNode("geo", "blade_curves_geo")
    for ch in list(geo.children()):
        ch.destroy()

    # Author 16 layered wuxia calligraphy brush/blade-wake polylines across [-1, 1] x [-1, 1]
    # (u along X: 0->1 blade sweep, v along Y: top = razor cutting edge, bottom = trailing ink wake)
    wr = geo.createNode("attribwrangle", "calligraphy_strokes")
    wr.parm("class").set(0)
    wr.parm("snippet").set(
        """
int strokes = 16;
for (int s = 0; s < strokes; s++) {
    float frac = float(s) / float(strokes - 1);
    int prim = addprim(0, "polyline");
    float y_base = 0.68 - frac * 1.18;
    float amp = 0.035 + 0.095 * frac;
    float freq = 2.0 + float(s % 4);
    float phase = float(s) * 1.17;
    float w_base = (s < 3) ? (0.048 - 0.008 * float(s)) : (0.026 + 0.018 * sin(frac * 3.14159));
    for (int i = 0; i <= 160; i++) {
        float u = float(i) / 160.0;
        float x = -1.04 + 2.08 * u;
        float wave = amp * sin(u * 6.283185 * freq + phase)
                   + 0.025 * cos(u * 12.56637 + float(s) * 0.7);
        float y = y_base + wave;
        int pt = addpoint(0, set(x, y, 0.0));
        float taper = 0.65 + 0.35 * sin(u * 3.14159);
        setpointattrib(0, "width", pt, w_base * taper);
        addvertex(0, prim, pt);
    }
}
"""
    )
    wr.cook(force=True)

    cn = obj.createNode("copnet", "blade_slash_cop")
    si = cn.createNode("sopimport", "imp_curves")
    si.parm("usesoppath").set(1)
    si.parm("soppath").set(wr.path())

    rc = cn.createNode("rasterizecurves", "rc_strokes")
    rc.setInput(1, si, 0)
    rc.parm("units").set("image")

    # U-tiled Copernicus curl noise -> Multigrid Divergence-Free Projection
    curl_vel = cn.createNode("curlnoise", "blade_curl_vel")
    curl_vel.parm("istiled").set(1)
    curl_vel.parm("tilesizex").set(2.0)
    curl_vel.parm("tilesizey").set(2.0)
    curl_vel.parm("elementsize").set(0.55)
    curl_vel.parm("elementscalex").set(2.6)
    curl_vel.parm("elementscaley").set(0.52)
    curl_vel.parm("maxoctaves").set(4)
    curl_vel.parm("roughness").set(0.52)
    curl_vel.parm("amplitude").set(0.85)

    proj = cn.createNode("flow_projectnondivergentmultigrid", "blade_proj_vel")
    proj.setInput(0, curl_vel, 0)
    proj.parm("iterations").set(3)

    # 2D Navier-Stokes fluid advection block (`flow_block_begin` / `flow_block_end`)
    fb = cn.createNode("flow_block_begin", "blade_fb")
    fe = cn.createNode("flow_block_end", "blade_fe")
    fb.parm("blockpath").set(fe.path())
    fb.parm("buoyancy").set(0.0)
    fb.setInput(0, rc, 0)
    fb.setInput(1, proj, 0)
    fb.setInput(2, rc, 0)

    proj_in = cn.createNode("flow_projectnondivergentmultigrid", "blade_proj_in")
    proj_in.setInput(0, fb, 1)
    fe.setInput(0, fb, 0)
    fe.setInput(1, proj_in, 0)
    fe.setInput(2, fb, 2)
    fe.parm("simulate").set(1)
    fe.parm("startframe").set(1)
    fe.parm("timescale").set(0.42)

    # Advect multi-octave fractal erosion noise through the exact same velocity field
    fn_erode = cn.createNode("fractalnoise", "blade_erode_noise")
    fn_erode.parm("noisetype").set("alligator")
    fn_erode.parm("dotiled").set(1)
    fn_erode.parm("tilesizex").set(2.0)
    fn_erode.parm("tilesizey").set(2.0)
    fn_erode.parm("elementsize").set(0.32)
    fn_erode.parm("elementscalex").set(4.5)
    fn_erode.parm("elementscaley").set(0.28)

    dist_erode = cn.createNode("distort", "blade_dist_erode")
    dist_erode.setInput(0, fn_erode, 0)
    dist_erode.setInput(1, proj, 0)
    dist_erode.parm("border").set("wrap")
    dist_erode.parm("scale").set(0.14)

    # Smooth multi-scale Copernicus blur + fluid distortion + directional streakblur so ink wake has
    # silky continuous calligraphy gradients (zero hard cutouts or polygonal polyline corners!)
    bl_curves = cn.createNode("blur", "blade_curves_blur")
    bl_curves.setInput(0, rc, 0)
    bl_curves.parm("units").set("pixels")
    bl_curves.parm("size_pixel").set(4.5)
    bl_curves.parm("scalesx").set(2.2)
    bl_curves.parm("scalesy").set(0.95)

    dist_curves = cn.createNode("distort", "blade_dist_curves")
    dist_curves.setInput(0, bl_curves, 0)
    dist_curves.setInput(1, proj, 0)
    dist_curves.parm("border").set("wrap")
    dist_curves.parm("scale").set(0.032)

    bl_ink = cn.createNode("blur", "blade_ink_blur")
    bl_ink.setInput(0, fe, 0)
    bl_ink.parm("units").set("pixels")
    bl_ink.parm("size_pixel").set(18.0)
    bl_ink.parm("scalesx").set(2.4)
    bl_ink.parm("scalesy").set(1.1)

    sb_ink = cn.createNode("streakblur", "blade_streak")
    sb_ink.setInput(0, bl_ink, 0)
    sb_ink.parm("angle").set(0.0)
    sb_ink.parm("length").set(0.115)

    hou.setFrame(6)
    W, H = 1024, 512
    ink_raw = _norm01(_mono(_render_cop(cn, sb_ink, 0, tmp_dir / "_b1_ink.png", w=W, h=H, border="wrap")), 1.0, 99.5)
    curves_raw = _norm01(_mono(_render_cop(cn, dist_curves, 0, tmp_dir / "_b1_curves.png", w=W, h=H, border="wrap")), 1.0, 99.2)
    erode_raw = _norm01(_mono(_render_cop(cn, dist_erode, 0, tmp_dir / "_b1_erode.png", w=W, h=H, border="wrap")), 3.0, 97.0)
    vx_f, vy_f = _render_cop_signed_xy(cn, fe, 1, tmp_dir, "b1", w=512, h=256, scale=0.42, border="wrap")

    # Enforce exact horizontal U-periodicity across seam + sculpt razor sword-steel edge -> silky ink-wash wake!
    yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
    u = xx / float(W)
    v = yy / float(H)  # 0 = leading blade cutting edge, 1 = trailing ink wake
    theta = u * math.tau

    # Seam blend on Copernicus fluid-advected curves so U=0 and U=1 tile seamlessly along long ribbons
    seam_w = _smoothstep(0.0, 0.08, u) * (1.0 - _smoothstep(0.92, 1.0, u))
    ink_tiled = ink_raw * seam_w + (0.5 * ink_raw + 0.5 * np.roll(ink_raw, W // 2, axis=1)) * (1.0 - seam_w)
    curves_tiled = curves_raw * seam_w + (0.5 * curves_raw + 0.5 * np.roll(curves_raw, W // 2, axis=1)) * (1.0 - seam_w)

    # Leading edge subtle fluid warp
    v_lead = 0.09 + 0.012 * np.sin(theta * 2.0 + 0.4) + (erode_raw - 0.5) * 0.022
    v_tail = 0.90 + 0.028 * np.sin(theta * 3.0 - 0.6) + (ink_tiled - 0.5) * 0.055
    v_norm = np.clip((v - v_lead) / np.maximum(v_tail - v_lead, 0.12), 0.0, 1.0)

    # R: Unbroken gleaming forged-steel razor cutting edge + delicate fluid-advected specular filaments
    razor_spine = np.exp(-((v - (v_lead + 0.045)) / 0.036) ** 2).astype(np.float32)
    core_band = _smoothstep(v_lead - 0.020, v_lead + 0.012, v) * (1.0 - _smoothstep(0.04, 0.28, v_norm))
    fine_glint = np.power(np.clip(0.55 * curves_tiled + 0.45 * ink_tiled, 0.0, 1.0), 0.80)
    ch_r = np.clip(
        razor_spine * (0.82 + 0.18 * erode_raw)
        + core_band * (0.45 + 0.55 * fine_glint) * 0.72
        + 0.24 * np.exp(-((v_norm - 0.18) / 0.11) ** 2) * curves_tiled,
        0.0,
        1.0,
    )

    # G: Silky watercolor/ink-wash body with layered calligraphic brush filaments
    body_env = _smoothstep(v_lead - 0.022, v_lead + 0.020, v) * np.power(np.clip(1.0 - v_norm, 0.0, 1.0), 0.72)
    silk_striations = 0.5 + 0.5 * np.sin((v_norm * 5.0 + 0.48 * erode_raw) * math.tau + 0.5 * np.sin(theta * 2.0))
    wash_density = 0.44 * ink_tiled + 0.34 * curves_tiled + 0.22 * (0.40 + 0.60 * erode_raw) * silk_striations
    ch_g = np.clip(body_env * (0.28 + 1.05 * wash_density), 0.0, 1.0)

    # B: Organic velocity-eroded threshold mask (dense near core, gossamer wisps near trailing edge)
    ch_b = np.clip((1.0 - 0.55 * np.power(v_norm, 1.15)) * (0.30 + 0.70 * erode_raw) + 0.22 * ink_tiled, 0.0, 1.0)

    # A: Clean feathery alpha falloff (strict 0 at v=0 and v=1 borders)
    raw_alpha = np.clip(0.92 * ch_r + 0.82 * ch_g + 0.18 * curves_tiled * body_env, 0.0, 1.0)
    border_v = _smoothstep(0.015, 0.060, v) * (1.0 - _smoothstep(0.88, 0.975, v))
    ch_a = np.power(np.clip(raw_alpha * border_v, 0.0, 1.0), 0.88)
    ch_a[0:2, :] = 0.0
    ch_a[-2:, :] = 0.0

    slash_u8 = _to_u8(np.stack([ch_r, ch_g, ch_b, ch_a], axis=-1))

    # Build optical flow UV texture (512x256): RG signed flow centered at 0.5 (+ tangential sweep bias), B vorticity
    # Smooth seam along U
    u_fl = np.linspace(0.0, 1.0, 512, dtype=np.float32)[None, :]
    sw_fl = _smoothstep(0.0, 0.08, u_fl) * (1.0 - _smoothstep(0.92, 1.0, u_fl))
    vx_s = vx_f * sw_fl + 0.5 * (1.0 - sw_fl)
    vy_s = vy_f * sw_fl + 0.5 * (1.0 - sw_fl)
    # Add gentle +U advection stream along blade wake so optical flow glides forward-to-back naturally
    fl_r = np.clip(0.5 + (vx_s - 0.5) * 0.75 + 0.18, 0.0, 1.0)
    fl_g = np.clip(0.5 + (vy_s - 0.5) * 0.85, 0.0, 1.0)
    dvx_dy = np.gradient(fl_r - 0.5, axis=0)
    dvy_dx = np.gradient(fl_g - 0.5, axis=1)
    vort = np.abs(dvy_dx - dvx_dy)
    fl_b = np.clip(vort / (float(np.percentile(vort, 96)) + 1e-4), 0.0, 1.0)
    flow_u8 = _to_u8(np.stack([fl_r, fl_g, fl_b, np.ones_like(fl_r)], axis=-1))

    nodes = [
        "sopimport",
        "rasterizecurves",
        "curlnoise",
        "flow_projectnondivergentmultigrid",
        "flow_block_begin",
        "flow_block_end",
        "fractalnoise",
        "distort",
        "blur",
        "streakblur",
        "channelextract",
        "bright",
        "rop_image",
    ]
    return slash_u8, flow_u8, nodes


# ---------------------------------------------------------------------------
# Set 2: Evade Wind-Shear Vortex Atlas (`512x512` 4x4) + Flow (`256x256` 4x4)
# ---------------------------------------------------------------------------


def bake_set2_evade_wind_shear(hou: Any, tmp_dir: Path) -> tuple[np.ndarray, np.ndarray, list[str]]:
    """Copernicus 2.0 16-frame 2D Navier-Stokes vortex flipbook (`flow_block_begin/end` + `flow_projectnondivergentmultigrid`)."""
    hou.hipFile.clear(suppress_save_prompt=True)
    hou.setFps(24)
    obj = hou.node("/obj")
    geo = obj.createNode("geo", "evade_vortex_geo")
    for ch in list(geo.children()):
        ch.destroy()

    # Frame-evolving swirling Qinggong slipstream & ink-step spiral arcs in SOP VEX
    # Hollow central eye + high-resolution continuous swirling wind ribbons well inside cell bounds
    wr = geo.createNode("attribwrangle", "vortex_ribbons")
    wr.parm("class").set(0)
    wr.parm("snippet").set(
        """
float f = clamp((@Frame - 1.0) / 15.0, 0.0, 1.0);
int arms = 8;
for (int a = 0; a < arms; a++) {
    int prim = addprim(0, "polyline");
    float is_sub = (a % 2 == 1) ? 1.0 : 0.0;
    float base_ang = float(a) * (6.283185 / float(arms)) + f * (4.1 + 0.45 * is_sub);
    float r_start = (0.14 + 0.10 * is_sub) + 0.18 * pow(f, 0.85);
    float r_end = min(0.78, (0.44 + 0.09 * is_sub) + 0.28 * pow(f, 0.70));
    float sweep = (2.25 + 1.05 * f) * (1.0 - 0.12 * is_sub);
    for (int i = 0; i <= 96; i++) {
        float u = float(i) / 96.0;
        float r = lerp(r_start, r_end, pow(u, 0.92));
        float ang = base_ang + u * sweep + 0.09 * sin(u * 9.42 + float(a) * 1.3);
        float x = r * cos(ang);
        float y = r * sin(ang);
        int pt = addpoint(0, set(x, y, 0.0));
        float env_u = sin(u * 3.14159);
        float w = (is_sub > 0.5 ? 0.024 : 0.036) * (0.48 + 0.52 * env_u) * (1.0 - 0.22 * f);
        setpointattrib(0, "width", pt, max(w, 0.019));
        addvertex(0, prim, pt);
    }
}
"""
    )

    cn = obj.createNode("copnet", "evade_vortex_cop")
    si = cn.createNode("sopimport", "imp_vortex")
    si.parm("usesoppath").set(1)
    si.parm("soppath").set(wr.path())

    rc = cn.createNode("rasterizecurves", "rc_vortex")
    rc.setInput(1, si, 0)
    rc.parm("units").set("image")

    # Seed dense full-canvas low-level fractal floor into the 2D fluid solver so Copernicus allocates
    # 100% dense GPU tiles across the entire 256x256 cell (ZERO sparse 16x16 tile stair-step cutouts!)
    fn_wisp = cn.createNode("fractalnoise", "ev_wisp_noise")
    fn_wisp.parm("elementsize").set(0.30)
    fn_wisp.parm("animate").set(1)

    dense_floor = cn.createNode("bright", "ev_dense_floor")
    dense_floor.setInput(0, fn_wisp, 0)
    dense_floor.parm("bright").set(0.015)
    dense_floor.parm("shift").set(0.01)

    dense_rc = cn.createNode("blend", "ev_dense_rc")
    dense_rc.setInput(0, dense_floor, 0)
    dense_rc.setInput(1, rc, 0)
    dense_rc.parm("mode").set("add")
    dense_rc.parm("clipbydata").set(0)

    # Smooth strokes cleanly so spiral arms are continuous glass-smooth Qinggong silk ribbons (zero dots!)
    bl_pre = cn.createNode("blur", "ev_pre_blur")
    bl_pre.setInput(0, dense_rc, 0)
    bl_pre.parm("units").set("pixels")
    bl_pre.parm("size_pixel").set(4.8)

    # Swirling turbulence velocity -> Multigrid divergence-free projection -> 2D fluid advection
    curl_v = cn.createNode("curlnoise", "ev_curl")
    curl_v.parm("elementsize").set(0.55)
    curl_v.parm("maxoctaves").set(4)
    curl_v.parm("amplitude").set(0.60)
    curl_v.parm("animate").set(1)

    proj0 = cn.createNode("flow_projectnondivergentmultigrid", "ev_proj0")
    proj0.setInput(0, curl_v, 0)
    proj0.parm("iterations").set(3)

    fb = cn.createNode("flow_block_begin", "ev_fb")
    fe = cn.createNode("flow_block_end", "ev_fe")
    fb.parm("blockpath").set(fe.path())
    fb.parm("buoyancy").set(0.0)
    fb.setInput(0, bl_pre, 0)
    fb.setInput(1, proj0, 0)
    fb.setInput(2, bl_pre, 0)

    proj_loop = cn.createNode("flow_projectnondivergentmultigrid", "ev_proj_loop")
    proj_loop.setInput(0, fb, 1)
    fe.setInput(0, fb, 0)
    fe.setInput(1, proj_loop, 0)
    fe.setInput(2, fb, 2)
    fe.parm("simulate").set(1)
    fe.parm("startframe").set(1)
    fe.parm("timescale").set(0.18)

    # Dense composite + wide Gaussian mist diffusion (100% dense tiles, ZERO rectangular boundaries!)
    dense_fe = cn.createNode("blend", "ev_dense_fe")
    dense_fe.setInput(0, dense_floor, 0)
    dense_fe.setInput(1, fe, 0)
    dense_fe.parm("mode").set("add")
    dense_fe.parm("clipbydata").set(0)

    bl_mist = cn.createNode("blur", "ev_mist_blur")
    bl_mist.setInput(0, dense_fe, 0)
    bl_mist.parm("units").set("pixels")
    bl_mist.parm("size_pixel").set(12.5)

    dist_wisp = cn.createNode("distort", "ev_dist_wisp")
    dist_wisp.setInput(0, fn_wisp, 0)
    dist_wisp.setInput(1, fe, 1)
    dist_wisp.parm("scale").set(0.12)

    sb = cn.createNode("streakblur", "ev_streak")
    sb.setInput(0, bl_mist, 0)
    sb.parm("length").set(0.028)

    grid = 4
    csz = 128
    rsz = 256  # 2x supersampled Copernicus cook for silky anti-aliased ribbons!
    fsz = 64
    atlas = np.zeros((grid * csz, grid * csz, 4), dtype=np.uint8)
    flow_atlas = np.zeros((grid * fsz, grid * fsz, 4), dtype=np.uint8)
    flow_atlas[:, :, 0:2] = 128
    flow_atlas[:, :, 3] = 255
    mask_c = _cell_border_mask(csz)
    mask_f = _cell_border_mask(fsz)

    yy, xx = np.mgrid[0:csz, 0:csz].astype(np.float32)
    nx = (xx + 0.5) / float(csz) * 2.0 - 1.0
    ny = (yy + 0.5) / float(csz) * 2.0 - 1.0
    rad = np.hypot(nx, ny)
    inv_rad = 1.0 / np.maximum(rad, 1e-4)
    # Tangential counter-clockwise slipstream unit vector
    tx_v = -ny * inv_rad
    ty_v = nx * inv_rad

    for idx in range(grid * grid):
        sim_f = idx + 1
        hou.setFrame(sim_f)
        wr.cook(force=True)
        prog = idx / float(grid * grid - 1)
        # Smooth envelope: snappy launch -> full swirling slipstream -> delicate silk fade
        env = float(min(1.0, (idx + 1.4) / 2.6) * (1.0 - max(0.0, (prog - 0.62) / 0.38) ** 1.55))

        # Render 2x supersampled then downsample cleanly with BICUBIC -> smooth translucent ribbons
        crisp_raw = _resize_f32(_mono(_render_cop(cn, bl_pre, 0, tmp_dir / f"_ev_c{idx:02d}.png", w=rsz, h=rsz)), csz, csz)
        mist_raw = _resize_f32(_mono(_render_cop(cn, sb, 0, tmp_dir / f"_ev_f{idx:02d}.png", w=rsz, h=rsz)), csz, csz)
        wisp = _resize_f32(_norm01(_mono(_render_cop(cn, dist_wisp, 0, tmp_dir / f"_ev_w{idx:02d}.png", w=rsz, h=rsz)), 4.0, 96.0), csz, csz)
        vx_f, vy_f = _render_cop_signed_xy(cn, fe, 1, tmp_dir, f"ev{idx:02d}", w=fsz, h=fsz, scale=0.45)

        # Subtract tiny dense-domain ambient floor so background is cleanly 0.0 with zero hard edges!
        crisp_bg = float(np.percentile(crisp_raw, 8.0))
        mist_bg = float(np.percentile(mist_raw, 8.0))
        crisp = np.maximum(crisp_raw - crisp_bg, 0.0)
        mist = np.maximum(mist_raw - mist_bg, 0.0)
        crisp_n = np.clip(crisp / max(float(np.percentile(crisp, 99.6)), 0.08), 0.0, 1.0)
        mist_n = np.clip(mist / max(float(np.percentile(mist, 99.4)), 0.08), 0.0, 1.0)

        # Organic noise-feathered radial ring envelope well inside the cell (zero stair-stepping!)
        r_eye = 0.08 + 0.18 * prog
        eye_mask = _smoothstep(r_eye * 0.45, r_eye + 0.22, rad)
        rad_organic = rad + (wisp - 0.5) * 0.14
        ring_fade = 1.0 - _smoothstep(0.46 + 0.16 * prog, 0.85, rad_organic)

        # R: Crisp incandescent Qinggong wind-thread core filaments (silky, unbroken)
        ch_r = np.clip(
            (0.88 * crisp_n + 0.24 * mist_n) * (0.72 + 0.28 * wisp) * eye_mask * ring_fade * (0.45 + 0.55 * env) * 1.12,
            0.0,
            1.0,
        )
        # G: Silky translucent swirling mist & slipstream wake
        ch_g = np.clip(
            (0.74 * mist_n * (0.45 + 0.55 * wisp) + 0.48 * crisp_n) * eye_mask * ring_fade * (0.42 + 0.58 * env) * 1.25,
            0.0,
            1.0,
        )
        # B: Smooth aerodynamic shear curl ridges (derived from continuous field, zero noisy pixel specks)
        smooth_field = (0.55 * crisp_n + 0.45 * mist_n) * eye_mask * ring_fade
        gx = np.gradient(smooth_field, axis=1)
        gy = np.gradient(smooth_field, axis=0)
        ch_b = np.clip(_norm01(np.hypot(gx, gy), 2.0, 98.5) * (0.45 + 0.55 * wisp) * ring_fade * env, 0.0, 1.0)
        # A: Smooth organic alpha dissolving smoothly to 0 well before cell edge
        raw_a = np.clip(0.84 * crisp_n + 0.68 * mist_n * (0.40 + 0.60 * wisp), 0.0, 1.0) * eye_mask * ring_fade * env
        ch_a = np.power(raw_a, 0.88) * mask_c
        ch_a[0:2, :] = 0.0
        ch_a[-2:, :] = 0.0
        ch_a[:, 0:2] = 0.0
        ch_a[:, -2:] = 0.0

        cell_u8 = _to_u8(np.stack([ch_r, ch_g, ch_b, ch_a], axis=-1))

        # Flow cell: Copernicus multigrid 2D fluid velocity + tangential vortex swirl, centered at 0.5 where alpha=0
        a_small = _resize_f32(ch_a, fsz, fsz)
        tx_s = _resize_f32(tx_v * 0.5 + 0.5, fsz, fsz) - 0.5
        ty_s = _resize_f32(ty_v * 0.5 + 0.5, fsz, fsz) - 0.5
        f_mask = _smoothstep(0.02, 0.22, a_small) * mask_f
        fr = np.clip(0.5 + ((vx_f - 0.5) * 0.65 + tx_s * 0.55) * f_mask, 0.0, 1.0)
        fg = np.clip(0.5 + ((vy_f - 0.5) * 0.65 + ty_s * 0.55) * f_mask, 0.0, 1.0)
        vort = np.abs(np.gradient(fg - 0.5, axis=1) - np.gradient(fr - 0.5, axis=0))
        fb_ch = np.clip(vort / (float(np.percentile(vort, 96)) + 1e-4), 0.0, 1.0) * f_mask
        fcell_u8 = _to_u8(np.stack([fr, fg, fb_ch, np.ones_like(fr)], axis=-1))

        rr, cc = divmod(idx, grid)
        atlas[rr * csz : (rr + 1) * csz, cc * csz : (cc + 1) * csz] = cell_u8
        flow_atlas[rr * fsz : (rr + 1) * fsz, cc * fsz : (cc + 1) * fsz] = fcell_u8

    nodes = [
        "sopimport",
        "rasterizecurves",
        "fractalnoise",
        "bright",
        "blend",
        "blur",
        "curlnoise",
        "flow_projectnondivergentmultigrid",
        "flow_block_begin",
        "flow_block_end",
        "distort",
        "streakblur",
        "channelextract",
        "rop_image",
    ]
    return atlas, flow_atlas, nodes


# ---------------------------------------------------------------------------
# Set 3: Parry Clash Sparks Atlas (`512x512` 4x4)
# ---------------------------------------------------------------------------


def bake_set3_parry_sparks(hou: Any, tmp_dir: Path) -> tuple[np.ndarray, list[str]]:
    """Copernicus 2.0 ballistic forged-steel spark bursts (`rasterizecurves` + `streakblur` + `heatdistort`)."""
    hou.hipFile.clear(suppress_save_prompt=True)
    hou.setFps(24)
    obj = hou.node("/obj")
    geo = obj.createNode("geo", "parry_sparks_geo")
    for ch in list(geo.children()):
        ch.destroy()

    # Ballistic radial forged-steel needle sparks with aerodynamic drag, curved gravity arcs & secondary crackle wave
    wr = geo.createNode("attribwrangle", "spark_streaks")
    wr.parm("class").set(0)
    wr.parm("snippet").set(
        """
float t = clamp((@Frame - 1.0) / 15.0, 0.0, 1.0);
int nsparks = 112;
for (int i = 0; i < nsparks; i++) {
    float r1 = rand(i * 17.31 + 1.1);
    float r2 = rand(i * 31.73 + 5.7);
    float r3 = rand(i * 53.19 + 9.3);
    float r4 = rand(i * 71.13 + 3.7);
    // Primary ignition wave + secondary mid-burst forged-steel crackle wave
    float t0 = (i < 76) ? 0.0 : (0.10 + 0.24 * r4);
    float tl = t - t0;
    if (tl < 0.0) continue;
    float life = 0.52 + 0.58 * r3;
    if (tl > life) continue;
    float u = tl / life;
    // Dramatic diagonal blade-clash fan + full radial scatter
    float ang = (i < 66)
        ? (r1 * 6.283185)
        : ((i % 2 == 0 ? 0.42 : 3.56) + (r1 - 0.5) * 1.25);
    float spd = 0.72 + 1.15 * r2;
    float drag = 1.45 + 1.15 * r3;
    float streak_dt = 0.165 * (1.0 - 0.32 * u) * (0.75 + 0.5 * r2);
    float t_tail = max(0.0, tl - streak_dt);
    // Multi-segment curved ballistic polyline so arcs bend organically under gravity
    int prim = addprim(0, "polyline");
    float w_head = (0.036 + 0.030 * (1.0 - u)) * (0.75 + 0.55 * r2);
    int segs = 4;
    for (int s = 0; s <= segs; s++) {
        float frac = float(s) / float(segs);
        float ts = lerp(t_tail, tl, frac);
        float d = (spd / drag) * (1.0 - exp(-drag * ts));
        float px = clamp(cos(ang) * d, -0.90, 0.90);
        float py = clamp(sin(ang) * d - 0.28 * ts * ts, -0.90, 0.90);
        int pt = addpoint(0, set(px, py, 0.0));
        setpointattrib(0, "width", pt, w_head * (0.22 + 0.78 * frac));
        addvertex(0, prim, pt);
    }
}
"""
    )

    cn = obj.createNode("copnet", "parry_sparks_cop")
    si = cn.createNode("sopimport", "imp_sparks")
    si.parm("usesoppath").set(1)
    si.parm("soppath").set(wr.path())

    rc = cn.createNode("rasterizecurves", "rc_sparks")
    rc.setInput(1, si, 0)
    rc.parm("units").set("image")

    # Crisp slightly antialiased needle core + hot incandescent forge-glow bloom halo!
    bl_core = cn.createNode("blur", "spark_core_blur")
    bl_core.setInput(0, rc, 0)
    bl_core.parm("units").set("pixels")
    bl_core.parm("size_pixel").set(1.4)

    hd = cn.createNode("heatdistort", "spark_heat")
    hd.setInput(0, rc, 0)
    hd.parm("globaldistortscale").set(0.016)

    bl_halo = cn.createNode("blur", "spark_halo_blur")
    bl_halo.setInput(0, hd, 0)
    bl_halo.parm("units").set("pixels")
    bl_halo.parm("size_pixel").set(6.5)

    sb = cn.createNode("streakblur", "spark_blur")
    sb.setInput(0, bl_halo, 0)
    sb.parm("length").set(0.022)

    grid = 4
    csz = 128
    rsz = 256  # 2x supersampled Copernicus spark rasterization
    atlas = np.zeros((grid * csz, grid * csz, 4), dtype=np.uint8)
    mask_c = _cell_border_mask(csz)
    yy, xx = np.mgrid[0:csz, 0:csz].astype(np.float32)
    nx = (xx + 0.5) / float(csz) * 2.0 - 1.0
    ny = (yy + 0.5) / float(csz) * 2.0 - 1.0
    rad = np.hypot(nx, ny)
    ang_g = np.arctan2(ny, nx)

    for idx in range(grid * grid):
        hou.setFrame(idx + 1)
        wr.cook(force=True)
        prog = idx / float(grid * grid - 1)
        fade_end = float(1.0 - max(0.0, (prog - 0.72) / 0.28) ** 1.5)

        sharp = _resize_f32(_mono(_render_cop(cn, bl_core, 0, tmp_dir / f"_sp_s{idx:02d}.png", w=rsz, h=rsz)), csz, csz)
        glow = _resize_f32(_mono(_render_cop(cn, sb, 0, tmp_dir / f"_sp_g{idx:02d}.png", w=rsz, h=rsz)), csz, csz)

        # Incandescent forged-steel cross-clash starburst flare in frames 0..3
        flash = float(np.exp(-((prog / 0.19) ** 2)))
        star_a = np.power(np.abs(np.cos(ang_g * 2.0 - 0.42)), 16.0) * np.exp(-rad * 3.8)
        star_b = np.power(np.abs(np.cos(ang_g * 4.0 + 0.20)), 22.0) * np.exp(-rad * 5.6)
        ring_wave = float(np.exp(-((prog / 0.26) ** 2))) * np.exp(-((rad - (0.14 + 0.42 * prog)) / 0.055) ** 2) * 0.42
        core_glow = flash * (np.exp(-((rad / 0.18) ** 2)) * 1.35 + 0.85 * star_a + 0.45 * star_b) + ring_wave

        energy = np.clip((sharp * 2.15 + glow * 1.55) * fade_end + core_glow, 0.0, 2.2)
        # Blackbody forged-steel color ramp: blinding white-gold center -> blazing amber needles -> glowing ember trails
        cool = float(1.0 - 0.40 * prog)
        r_ch = np.clip(energy * 1.45, 0.0, 1.0)
        g_ch = np.clip(np.power(np.clip(energy, 0.0, 1.6) / 1.6, 1.15) * 1.25 * cool + 0.42 * core_glow, 0.0, 1.0)
        b_ch = np.clip(np.power(np.clip(energy, 0.0, 1.8) / 1.8, 2.05) * 0.95 + 0.50 * core_glow, 0.0, 1.0)
        a_ch = np.clip(np.power(np.clip(energy, 0.0, 1.0), 0.62), 0.0, 1.0) * mask_c
        a_ch[0:2, :] = 0.0
        a_ch[-2:, :] = 0.0
        a_ch[:, 0:2] = 0.0
        a_ch[:, -2:] = 0.0

        rr, cc = divmod(idx, grid)
        atlas[rr * csz : (rr + 1) * csz, cc * csz : (cc + 1) * csz] = _to_u8(
            np.stack([r_ch, g_ch, b_ch, a_ch], axis=-1)
        )

    nodes = ["sopimport", "rasterizecurves", "blur", "heatdistort", "streakblur", "rop_image"]
    return atlas, nodes


# ---------------------------------------------------------------------------
# Set 4: Qi Shockwave Air-Refraction Map (`512x512`)
# ---------------------------------------------------------------------------


def bake_set4_qi_shockwave(hou: Any, tmp_dir: Path) -> tuple[np.ndarray, list[str]]:
    """Copernicus 2.0 `sdfshape` + `curlnoise` + `distort` + `heighttonormal` + `refractfromheight`."""
    hou.hipFile.clear(suppress_save_prompt=True)
    obj = hou.node("/obj")
    cn = obj.createNode("copnet", "qi_shockwave_cop")

    # Concentric shockwave ring SDF
    sdf_ring = cn.createNode("sdfshape", "sw_ring")
    sdf_ring.parm("basictype").set("circle")
    sdf_ring.parm("circle_radius").set(0.66)
    sdf_ring.parm("circle_dothickness").set(1)
    sdf_ring.parm("circle_thickness").set(0.22)

    # Organic air-turbulence ripples distorting the Mach shock ring
    curl = cn.createNode("curlnoise", "sw_curl")
    curl.parm("elementsize").set(0.28)
    curl.parm("maxoctaves").set(3)
    curl.parm("amplitude").set(0.45)

    dist = cn.createNode("distort", "sw_dist")
    dist.setInput(0, sdf_ring, 0)
    dist.setInput(1, curl, 0)
    dist.parm("border").set("clamp")
    dist.parm("scale").set(0.032)

    # Native Copernicus heighttonormal & refractfromheight!
    h2n = cn.createNode("heighttonormal", "sw_h2n")
    h2n.setInput(0, dist, 0)
    h2n.parm("normaltype").set("offset")
    h2n.parm("scale").set(3.8)
    h2n.parm("kernel").set(1)

    fn_bg = cn.createNode("fractalnoise", "sw_bg")
    fn_bg.parm("elementsize").set(0.22)
    rf = cn.createNode("refractfromheight", "sw_refract")
    rf.setInput(0, fn_bg, 0)
    rf.setInput(1, dist, 0)
    rf.parm("height_ior").set(1.42)
    rf.parm("height_scale").set(1.35)

    sz = 512
    nrm_cop = _render_cop(cn, h2n, 0, tmp_dir / "_sw_nrm.png", w=sz, h=sz)
    rf_cop = _norm01(_mono(_render_cop(cn, rf, 1, tmp_dir / "_sw_rf.png", w=sz, h=sz)), 2.0, 98.5)
    sdf_cop = _mono(_render_cop(cn, dist, 0, tmp_dir / "_sw_sdf.png", w=sz, h=sz))

    # Build clean radial pressure-wave elevation & blend Copernicus normal/refraction strictly inside circle
    yy, xx = np.mgrid[0:sz, 0:sz].astype(np.float32)
    nx = (xx + 0.5) / float(sz) * 2.0 - 1.0
    ny = (yy + 0.5) / float(sz) * 2.0 - 1.0
    r = np.hypot(nx, ny)
    inv_r = 1.0 / np.maximum(r, 1e-4)
    rx = nx * inv_r
    ry = ny * inv_r

    # Primary razor Mach crest at r=0.68 + secondary acoustic harmonic ripple at r=0.48
    wave_main = np.exp(-((r - 0.68) / 0.115) ** 2).astype(np.float32)
    wave_sub = 0.42 * np.exp(-((r - 0.46) / 0.085) ** 2).astype(np.float32)
    # Radial slope derivative -> smooth physical air-lens normal
    d_main = -2.0 * (r - 0.68) / (0.115 ** 2) * wave_main
    d_sub = -2.0 * (r - 0.46) / (0.085 ** 2) * wave_sub
    slope = np.clip((d_main + d_sub) * 0.072, -0.82, 0.82)

    # Blend analytic radial lens with Copernicus distorted normal for organic turbulence shimmer
    cop_nx = nrm_cop[:, :, 0] * 2.0 - 1.0
    cop_ny = nrm_cop[:, :, 1] * 2.0 - 1.0
    fade_env = _smoothstep(0.08, 0.24, r) * (1.0 - _smoothstep(0.82, 0.96, r))
    out_nx = np.clip((rx * slope * 0.78 + cop_nx * 0.28) * fade_env, -1.0, 1.0)
    out_ny = np.clip((ry * slope * 0.78 + cop_ny * 0.28) * fade_env, -1.0, 1.0)

    # B: Razor shockwave rim mask modulated by Copernicus refractfromheight caustics
    rim_sharp = np.exp(-((r - 0.71) / 0.048) ** 2).astype(np.float32)
    rim_inner = 0.45 * np.exp(-((r - 0.50) / 0.045) ** 2).astype(np.float32)
    sdf_edge = np.clip(1.0 - np.abs(sdf_cop * 2.0 - 1.0), 0.0, 1.0)
    ch_b = np.clip((rim_sharp * (0.68 + 0.32 * rf_cop) + rim_inner * (0.5 + 0.5 * sdf_edge)) * fade_env, 0.0, 1.0)

    # A: Clean radial falloff strictly 0 on outer quad boundary
    ch_a = np.clip((wave_main * 0.95 + wave_sub * 0.65 + 0.22 * ch_b) * fade_env, 0.0, 1.0)
    ch_a[0:3, :] = 0.0
    ch_a[-3:, :] = 0.0
    ch_a[:, 0:3] = 0.0
    ch_a[:, -3:] = 0.0

    # Zero refraction offset strictly where alpha is zero
    nrm_mask = _smoothstep(0.01, 0.14, ch_a)
    ch_r = 0.5 + 0.5 * out_nx * nrm_mask
    ch_g = 0.5 + 0.5 * out_ny * nrm_mask

    u8 = _to_u8(np.stack([ch_r, ch_g, ch_b, ch_a], axis=-1))
    nodes = ["sdfshape", "curlnoise", "distort", "heighttonormal", "fractalnoise", "refractfromheight", "rop_image"]
    return u8, nodes


# ---------------------------------------------------------------------------
# Sets 5 & 6: Native Sparse 3D Pyro 6-Way + Flow (`512x512` pos/neg, `256x256` flow)
# ---------------------------------------------------------------------------


PYRO_BATTLE_SPECS: dict[str, dict[str, Any]] = {
    "battle_ember_wake": {
        "prefix": "battle_ember_wake",
        "grid": 4,
        "cell_size": 128,
        "flow_cell_size": 64,
        "flow_scale_cell": 0.065,
        "sim_start_frame": 2,
        "frame_stride": 1,
        "timescale": 0.62,
        "divsize": 0.052,
        "box_size": 3.10,
        "box_ty": 0.36,
        "emitter_kind": "ember_burst",
        "src_radius": 0.40,
        "src_ty": -0.28,
        "src_pts": 1500,
        "emit_frames": 6.2,
        "dens_amt": 3.6,
        "temp_amt": 4.2,
        "div_amt": 1.65,
        "vel_radial": 1.95,
        "vel_up": 0.85,
        "vel_curl": 2.45,
        "buoyancy": 0.42,
        "dissipation": 0.085,
        "temp_cooling": 0.62,
        "disturbance": 5.4,
        "shredding": 3.6,
        "sigma_ext": 4.5,
        "cam_sigma": 5.2,
        "back_scatter_boost": 1.25,
        "temp_gain": 0.56,
        "temp_gamma": 1.38,
        "seed": 19.7,
        "is_ember": True,
    },
    "battle_dust_kick": {
        "prefix": "battle_dust_kick",
        "grid": 4,
        "cell_size": 128,
        "flow_cell_size": 64,
        "flow_scale_cell": 0.042,
        "sim_start_frame": 2,
        "frame_stride": 1,
        "timescale": 0.68,
        "divsize": 0.052,
        "box_size": 3.20,
        "box_ty": 0.14,
        "emitter_kind": "ground_ring",
        "src_radius": 0.56,
        "src_ty": -0.34,
        "src_pts": 1500,
        "emit_frames": 5.5,
        "dens_amt": 3.6,
        "temp_amt": 1.6,
        "div_amt": 1.40,
        "vel_radial": 2.35,
        "vel_up": 0.36,
        "vel_curl": 2.75,
        "buoyancy": 0.16,
        "dissipation": 0.08,
        "temp_cooling": 0.48,
        "disturbance": 5.6,
        "shredding": 2.1,
        "sigma_ext": 5.0,
        "cam_sigma": 5.6,
        "back_scatter_boost": 1.15,
        "temp_gain": 0.78,
        "temp_gamma": 0.90,
        "seed": 83.4,
        "is_ember": False,
    },
}


def _build_sparse_pyro_solver(hou: Any, spec: dict[str, Any]) -> Any:
    hou.hipFile.clear(suppress_save_prompt=True)
    hou.setFps(24)
    g = hou.node("/obj").createNode("geo", f"sim_{spec['prefix']}")
    for ch in list(g.children()):
        ch.destroy()

    mg_src = g.createNode("merge", "src_lobes")
    rng = np.random.default_rng(int(spec["seed"] * 1000))
    r0 = float(spec["src_radius"])
    ty0 = float(spec["src_ty"])

    if spec["emitter_kind"] == "ground_ring":
        # Ground-hugging radial dust burst ring (torus + central impact puffs)
        tor = g.createNode("torus", "dust_ring")
        tor.parm("type").set("poly")
        tor.parm("radx").set(r0 * 0.72)
        tor.parm("rady").set(r0 * 0.24)
        tor.parm("ty").set(ty0)
        mg_src.setInput(0, tor)
        for li in range(4):
            sp = g.createNode("sphere", f"puff_{li}")
            sp.parm("type").set("poly")
            ang = li * math.tau / 4.0 + 0.35
            sp.parm("radx").set(r0 * 0.38)
            sp.parm("rady").set(r0 * 0.24)
            sp.parm("radz").set(r0 * 0.38)
            sp.parm("tx").set(math.cos(ang) * r0 * 0.45)
            sp.parm("ty").set(ty0 + 0.04)
            sp.parm("tz").set(math.sin(ang) * r0 * 0.45)
            mg_src.setInput(li + 1, sp)
    else:
        for li in range(6):
            sp = g.createNode("sphere", f"lobe_{li}")
            sp.parm("type").set("poly")
            rad = r0 * (1.0 if li == 0 else float(rng.uniform(0.46, 0.74)))
            sp.parm("radx").set(rad * float(rng.uniform(0.85, 1.18)))
            sp.parm("rady").set(rad * float(rng.uniform(0.88, 1.24)))
            sp.parm("radz").set(rad * float(rng.uniform(0.85, 1.18)))
            if li > 0:
                sp.parm("tx").set(float(rng.uniform(-r0 * 0.70, r0 * 0.70)))
                sp.parm("ty").set(ty0 + float(rng.uniform(-r0 * 0.40, r0 * 0.55)))
                sp.parm("tz").set(float(rng.uniform(-r0 * 0.70, r0 * 0.70)))
            else:
                sp.parm("ty").set(ty0)
            mg_src.setInput(li, sp)

    iso = g.createNode("isooffset", "iso")
    iso.setInput(0, mg_src)
    iso.parm("samplediv").set(28)

    pts = g.createNode("scatter", "pts")
    pts.setInput(0, iso)
    pts.parm("npts").set(int(spec["src_pts"]))
    pts.parm("seed").set(float(spec["seed"]))

    aw = g.createNode("attribwrangle", "pyro_emit_vex")
    aw.setInput(0, pts)
    seed_f = float(spec["seed"])
    core_r = max(r0 * 0.78, 0.08)
    aw.parm("snippet").set(
        f"""
float f = @Frame;
float fade = clamp(1.0 - (f - 1.0) / {float(spec['emit_frames']):.3f}, 0.0, 1.0);
float burst = pow(fade, 0.68);
vector c = set(0.0, {ty0:.4f}, 0.0);
vector rel = @P - c;
float r = length(rel);
vector dir = normalize(rel + set(0.001, 0.02, 0.001));
vector cn = curlnoise(@P * 3.4 + set({seed_f:.2f}, f * 0.18, {seed_f * 0.7:.2f}));
float n_d = 0.55 + 0.95 * noise(@P * 4.8 + set({seed_f:.2f}, 0.0, 0.0));
float core_mask = clamp(1.0 - r / {core_r:.4f}, 0.0, 1.0);
float vein_mask = clamp(noise(@P * 6.8 + set(0.0, f * 0.14, {seed_f:.2f})) * 1.45 - 0.30, 0.0, 1.0);
f@pscale = {float(spec['divsize']) * 2.55:.4f};
f@density = {float(spec['dens_amt']):.3f} * burst * n_d;
f@temperature = {float(spec['temp_amt']):.3f} * pow(fade, 0.52) * max(core_mask, vein_mask * 0.72);
f@divergence = {float(spec['div_amt']):.3f} * pow(fade, 1.05);
v@v = dir * ({float(spec['vel_radial']):.3f} * burst)
    + set(0.0, {float(spec['vel_up']):.3f} * burst, 0.0)
    + cn * ({float(spec['vel_curl']):.3f} * (0.45 + 0.55 * burst));
"""
    )

    vr = g.createNode("volumerasterizeattributes", "rasterize")
    vr.setInput(0, aw)
    vr.parm("attributes").set("density temperature divergence v")
    vr.parm("voxelsize").set(float(spec["divsize"]))

    solver = g.createNode("pyrosolver", "pyrosolver")
    solver.setInput(0, vr)
    solver.parm("divsize").set(float(spec["divsize"]))
    solver.parm("timescale").set(float(spec["timescale"]))
    solver.parm("opencl").set(0)
    solver.parm("substeps").set(1)
    solver.parm("buoyancylift").set(float(spec["buoyancy"]))
    solver.parm("enable_dissipation").set(1)
    solver.parm("dissipation").set(float(spec["dissipation"]))
    solver.parm("tempcooling").set(float(spec["temp_cooling"]))
    solver.parm("enable_disturbance").set(1)
    solver.parm("disturbance").set(float(spec["disturbance"]))
    solver.parm("disturbance_blocksize").set(0.20)
    solver.parm("enable_shredding").set(1)
    solver.parm("shredding").set(float(spec["shredding"]))
    solver.parm("shredding_blocksize").set(0.16)
    solver.parm("export_enable1").set(1)
    solver.parm("export_fieldname1").set("density")
    solver.parm("export_enable2").set(1)
    solver.parm("export_fieldname2").set("temperature")
    solver.parm("export_enable4").set(1)
    solver.parm("export_fieldname4").set("vel")

    box_s = float(spec["box_size"])
    box_ty = float(spec["box_ty"])
    mg_vol = g.createNode("merge", "uniform_grid")
    for idx, nm in enumerate(("density", "temperature", "vx", "vy", "vz")):
        vn = g.createNode("volume", f"g_{nm}")
        vn.parm("name").set(nm)
        vn.parm("sizex").set(box_s)
        vn.parm("sizey").set(box_s)
        vn.parm("sizez").set(box_s)
        vn.parm("ty").set(box_ty)
        vn.parm("samplediv").set(VOL_RES)
        mg_vol.setInput(idx, vn)

    vw = g.createNode("volumewrangle", "sample_pyro_fields")
    vw.setInput(0, mg_vol)
    vw.setInput(1, solver)
    vw.parm("snippet").set(
        """
@density = max(0.0, volumesample(1, 'density', @P));
@temperature = max(0.0, volumesample(1, 'temperature', @P));
vector vel = volumesamplev(1, 'vel', @P);
@vx = vel.x;
@vy = vel.y;
@vz = vel.z;
"""
    )
    return vw


def _raymarch_6way_cell(
    dens_zyx: np.ndarray,
    temp_zyx: np.ndarray,
    vx_zyx: np.ndarray,
    vy_zyx: np.ndarray,
    spec: dict[str, Any],
    *,
    edge_mask_3d: np.ndarray,
    mask_c: np.ndarray,
    mask_f: np.ndarray,
    frame_progress: float,
    dt_step: float,
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    n = dens_zyx.shape[0]
    ds = float(spec["box_size"]) / float(n)

    d = np.maximum(dens_zyx[:, ::-1, :], 0.0) * edge_mask_3d
    t_field = np.maximum(temp_zyx[:, ::-1, :], 0.0) * edge_mask_3d
    vx = vx_zyx[:, ::-1, :]
    vy = vy_zyx[:, ::-1, :]

    tail_t = max(0.0, (frame_progress - 0.66) / 0.34)
    tail_fade = float(1.0 - tail_t * tail_t * (3.0 - 2.0 * tail_t))
    d = d * max(tail_fade, 0.03)

    sigma_ext = float(spec["sigma_ext"])
    cam_sigma = float(spec["cam_sigma"])
    back_boost = float(spec["back_scatter_boost"])
    d_opt = np.log1p(d * 1.25) * 1.02

    def _tau_fwd(arr: np.ndarray, axis: int) -> np.ndarray:
        return (np.cumsum(arr, axis=axis) - 0.5 * arr) * (sigma_ext * ds)

    def _tau_rev(arr: np.ndarray, axis: int) -> np.ndarray:
        rev = np.flip(arr, axis=axis)
        return np.flip(np.cumsum(rev, axis=axis) - 0.5 * rev, axis=axis) * (sigma_ext * ds)

    def _ms(tau: np.ndarray, wrap: float = 0.30) -> np.ndarray:
        return (1.0 - wrap) * np.exp(-tau) + wrap * np.exp(-0.22 * tau)

    l_px = _ms(_tau_rev(d_opt, 2))
    l_nx = _ms(_tau_fwd(d_opt, 2))
    l_py = _ms(_tau_fwd(d_opt, 1))
    l_ny = _ms(_tau_rev(d_opt, 1))
    l_pz = _ms(_tau_rev(d_opt, 0), 0.24)
    l_nz = np.clip(_ms(_tau_fwd(d_opt, 0), 0.38) * back_boost, 0.0, 1.0)

    d_cam = np.flip(d_opt, axis=0)
    a_step = 1.0 - np.exp(-d_cam * (cam_sigma * ds))
    tau_cam = np.cumsum(d_cam * (cam_sigma * ds), axis=0) - d_cam * (cam_sigma * ds)
    w = np.exp(-tau_cam) * a_step

    alpha = np.clip(np.sum(w, axis=0) * 1.15, 0.0, 1.0)
    w_sum = np.maximum(np.sum(w, axis=0), 1e-4)

    def _proj(field_zyx: np.ndarray) -> np.ndarray:
        return np.sum(w * np.flip(field_zyx, axis=0), axis=0) / w_sum

    o_px = np.clip(_proj(l_px), 0.0, 1.0)
    o_py = np.clip(_proj(l_py), 0.0, 1.0)
    o_pz = np.clip(_proj(l_pz), 0.0, 1.0)
    o_nx = np.clip(_proj(l_nx), 0.0, 1.0)
    o_ny = np.clip(_proj(l_ny), 0.0, 1.0)
    o_nz = np.clip(_proj(l_nz), 0.0, 1.0)

    t_norm = np.clip(np.power(np.clip(t_field * float(spec["temp_gain"]), 0.0, 1.0), float(spec["temp_gamma"])), 0.0, 1.0)
    if spec["is_ember"]:
        # Sculpted internal volcanic ember core & magma veins inside dark 6-way battle smoke (zero whiteout!)
        t_vis = np.exp(-tau_cam * 1.15) * a_step * np.flip(t_norm, axis=0)
        raw_core = np.clip(np.sum(t_vis, axis=0) * 1.55, 0.0, 1.0)
        # Preserve blazing incandescent core in early frames, cracking into dramatic embers inside smoke later
        core_e = np.clip(np.power(raw_core, 1.25), 0.0, 1.0)
    else:
        # Sunlit dust rim & turbulent internal grit highlight
        core_e = np.clip((_proj(t_norm) * 0.55 + o_nz * 0.55) * alpha * 1.55, 0.0, 1.0)

    v_proj_x = _proj(vx)
    v_proj_y = _proj(vy)
    box_m = float(spec["box_size"])
    flow_scale = float(spec["flow_scale_cell"])
    du_cell = (v_proj_x * dt_step) / box_m
    dv_cell = (-v_proj_y * dt_step) / box_m
    flow_mask = _smoothstep(0.02, 0.22, alpha)
    fl_r = 0.5 + 0.5 * np.clip(du_cell / flow_scale, -1.0, 1.0) * flow_mask
    fl_g = 0.5 + 0.5 * np.clip(dv_cell / flow_scale, -1.0, 1.0) * flow_mask
    vort = np.abs(np.gradient(v_proj_y, axis=1) - np.gradient(v_proj_x, axis=0))
    fl_b = np.clip((vort / (float(np.percentile(vort, 96)) + 1e-4)) * flow_mask, 0.0, 1.0)

    csz = int(spec["cell_size"])
    fsz = int(spec["flow_cell_size"])
    pos_cell = _resize_rgba(np.stack([o_px, o_py, o_pz, alpha], axis=-1), csz, csz)
    neg_cell = _resize_rgba(np.stack([o_nx, o_ny, o_nz, core_e], axis=-1), csz, csz)
    flow_cell = _resize_rgba(np.stack([fl_r, fl_g, fl_b, np.ones_like(alpha)], axis=-1), fsz, fsz)

    pos_cell[:, :, 3] = np.clip(pos_cell[:, :, 3] * mask_c, 0.0, 1.0)
    neg_cell[:, :, 3] = np.clip(neg_cell[:, :, 3] * mask_c, 0.0, 1.0)
    for arr in (pos_cell, neg_cell):
        arr[0:2, :, 3] = 0.0
        arr[-2:, :, 3] = 0.0
        arr[:, 0:2, 3] = 0.0
        arr[:, -2:, 3] = 0.0
    flow_cell[:, :, 0] = 0.5 + (flow_cell[:, :, 0] - 0.5) * mask_f
    flow_cell[:, :, 1] = 0.5 + (flow_cell[:, :, 1] - 0.5) * mask_f
    flow_cell[:, :, 3] = 1.0
    return _to_u8(pos_cell), _to_u8(neg_cell), _to_u8(flow_cell)


# One recipe owns every atlas and its optional flow. Keep the output
# order identical for a single study and a production pack.
class BattleSet(NamedTuple):
    maps: dict[str, tuple[int, int]]
    grid: int
    flow_scale: float


def _pyro_layout(key: str, spec: dict[str, Any]) -> BattleSet:
    grid = spec["grid"]
    side, flow = grid * spec["cell_size"], grid * spec["flow_cell_size"]
    return BattleSet({
        key + "_6way": (side, side), key + "_6way_neg": (side, side), key + "_flow": (flow, flow),
    }, grid, spec["flow_scale_cell"])


BATTLE_SETS = {
    "blade_slash": BattleSet({"blade_slash_ink_flow": (1024, 512), "blade_slash_flow_uv": (512, 256)}, 1, 0.14),
    "evade_wind_shear": BattleSet({"evade_wind_shear_atlas": (512, 512), "evade_wind_shear_flow": (256, 256)}, 4, 0.15),
    "parry_clash_sparks": BattleSet({"parry_clash_sparks_atlas": (512, 512)}, 4, 0.0),
    "qi_shockwave_refract": BattleSet({"qi_shockwave_refract": (512, 512)}, 1, 0.0),
    **{key: _pyro_layout(key, spec) for key, spec in PYRO_BATTLE_SPECS.items()},
}

FORMA_VFX_SETS: dict[str, BattleSet] = {
    "forma_vfx": BattleSet(
        {
            "forma_edge_streak_erosion": (512, 512),
            "forma_qi_tendrils_alpha": (512, 512),
            "forma_anamorphic_clash": (512, 512),
        },
        1,
        0.0,
    ),
}

ALL_BATTLE_SETS: dict[str, BattleSet] = {**BATTLE_SETS, **FORMA_VFX_SETS}


def _selected(keys: list[str]) -> tuple[str, ...]:
    if not keys or len(keys) != len(set(keys)) or set(keys).difference(ALL_BATTLE_SETS):
        raise ValueError("Choose one or more distinct battle effects")
    return tuple(k for k in ALL_BATTLE_SETS if k in keys)


# ---------------------------------------------------------------------------
# Set 7 (Wave-21 `W21-1`): FORMA-Style Wuxia Copernicus 2.0 VFX Maps (`3x 512x512`)
# ---------------------------------------------------------------------------


def _set_parm_if_exists(node: Any, name: str, value: Any) -> None:
    parm = node.parm(name)
    if parm is None:
        return
    if isinstance(value, str):
        pt = parm.parmTemplate()
        menu = getattr(pt, "menuItems", lambda: ())()
        if menu and value in menu and getattr(pt, "type", lambda: None)() != getattr(type(pt), "String", None):
            try:
                parm.set(value)
                return
            except TypeError:
                parm.set(list(menu).index(value))
                return
    parm.set(value)


def _u_seam_error(arr_u8: np.ndarray) -> float:
    """Mean normalized absolute delta between column 0 and column W-1 across RGBA."""
    f = arr_u8.astype(np.float32) / 255.0
    return float(np.mean(np.abs(f[:, 0, :] - f[:, -1, :])))


def _u_interior_grad(arr_u8: np.ndarray) -> float:
    """Mean normalized absolute delta between horizontally adjacent interior columns."""
    f = arr_u8.astype(np.float32) / 255.0
    return float(np.mean(np.abs(f[:, 1:, :] - f[:, :-1, :])))


def _border_max_u8(arr_u8: np.ndarray, margin: int = 2) -> int:
    """Maximum pixel value across all 4 outer borders (RGB + A)."""
    return int(
        max(
            arr_u8[:margin, :, :].max(),
            arr_u8[-margin:, :, :].max(),
            arr_u8[:, :margin, :].max(),
            arr_u8[:, -margin:, :].max(),
        )
    )


def bake_set7_forma_vfx(
    hou: Any,
    tmp_dir: Path,
) -> tuple[np.ndarray, np.ndarray, np.ndarray, list[str]]:
    """Native Houdini 22.0.508 Indie Copernicus 2.0 FORMA-style wuxia VFX pack (3x 512x512 linear RGBA8).

    1. `forma_edge_streak_erosion.png` (U-tiled, V=0 leading edge -> V=1 rear tail):
       - R: razor-crisp leading-edge streak density (V=0.0..0.15 taut core -> sleek jagged fibrous decay)
       - G: multi-scale Worley/FBM erosion mask for smooth `smoothstep` rear sword-wave dissolution
       - B: high-frequency directional velocity streak filaments for slash interior energy
       - A: combined crisp leading-edge + eroding tail alpha envelope
    2. `forma_qi_tendrils_alpha.png` (U-tiled, V=0 outer rim -> V=1 inward falloff):
       - R: primary razor branching electric/qi core ridges (Worley F2-F1 `border` + VEX lightning forks)
       - G: secondary fine high-frequency branching crackle forks
       - B: tight luminous qi corona hugging primary tendrils
       - A: crisp silhouette-breakup alpha mask with clean negative space between filaments
    3. `forma_anamorphic_clash.png` (centered impact sprite, strict 0 RGBA outer borders):
       - Razor-sharp horizontal anamorphic steel-clash optical flare cross (`rasterizecurves` + `streakblur`
         + anisotropic `glow` + `sdfshape`) + 34 continuous tapered radial forged-steel spark needles
         (2x supersampled `1024x1024` -> `512x512`, strict 0-border guard, zero cartoon orange blob).
    """
    hou.hipFile.clear(suppress_save_prompt=True)
    hou.setFps(24)
    hou.setFrame(1)
    obj = hou.node("/obj")
    sz = 512
    ss = 1024  # 2x supersampled Copernicus curve rasterization -> silky razor-sharp continuous lines
    yy, xx = np.mgrid[0:sz, 0:sz].astype(np.float32)
    u = (xx + 0.5) / float(sz)
    v = (yy + 0.5) / float(sz)  # 0.0 = top (leading cutting edge), 1.0 = bottom (rear tail)

    # =========================================================================
    # 7A. `forma_edge_streak_erosion.png` (Copernicus 2.0 U-tiled sword-wave map)
    # =========================================================================
    geo_edge = obj.createNode("geo", "forma_edge_geo")
    for ch in list(geo_edge.children()):
        ch.destroy()

    # Band A + B: razor leading-edge speedlines & sleek swept jagged fibrous teeth (U-periodic: x-2, x, x+2)
    wr_lead = geo_edge.createNode("attribwrangle", "forma_lead_fibers")
    wr_lead.parm("class").set(0)
    wr_lead.parm("snippet").set(
        """
// 10 razor-taut leading-edge speedlines across y in [0.73 .. 0.96] (V in [0.02 .. 0.135])
for (int s = 0; s < 10; s++) {
    float frac = float(s) / 9.0;
    float y0 = 0.965 - frac * 0.22;
    float freq = 2.0 + float(s % 3);
    float phase = float(s) * 1.37;
    float w_base = 0.015 - 0.005 * frac;
    for (int wrap = -1; wrap <= 1; wrap++) {
        float xshift = float(wrap) * 2.0;
        int prim = addprim(0, "polyline");
        for (int i = 0; i <= 96; i++) {
            float uu = float(i) / 96.0;
            float x = -1.0 + 2.0 * uu + xshift;
            float y = y0 + 0.011 * sin(uu * 6.2831853 * freq + phase)
                         + 0.004 * cos(uu * 12.5663706 + phase * 1.7);
            int pt = addpoint(0, set(x, y, 0.0));
            setpointattrib(0, "width", pt, w_base * (0.76 + 0.24 * sin(uu * 6.2831853 * 2.0 + phase)));
            addvertex(0, prim, pt);
        }
    }
}
// 30 sleek swept jagged fibrous speed-teeth peeling back from V=0.05 to V=0.62
for (int t = 0; t < 30; t++) {
    float h0 = frac(sin(float(t + 1) * 12.9898) * 43758.5453);
    float h1 = frac(sin(float(t + 1) * 78.2330) * 43758.5453);
    float h2 = frac(sin(float(t + 1) * 39.4250) * 43758.5453);
    float x_start = -1.0 + 2.0 * (float(t) / 30.0 + (h0 - 0.5) * 0.035);
    float x_len = 0.52 + 0.85 * h1;
    float y_top = 0.90 - 0.14 * h2;
    float y_drop = 0.24 + 0.78 * pow(h0, 1.15);
    float w_root = 0.014 + 0.014 * h1;
    for (int wrap = -1; wrap <= 1; wrap++) {
        float xshift = float(wrap) * 2.0;
        int prim = addprim(0, "polyline");
        for (int i = 0; i <= 32; i++) {
            float k = float(i) / 32.0;
            float x = x_start + x_len * k + xshift;
            float y = y_top - y_drop * pow(k, 0.92) + 0.010 * sin(k * 12.56637 + h2 * 6.28318) * k;
            int pt = addpoint(0, set(x, y, 0.0));
            setpointattrib(0, "width", pt, max(0.0020, w_root * pow(1.0 - k, 1.45)));
            addvertex(0, prim, pt);
        }
    }
}
"""
    )
    wr_lead.cook(force=True)

    # Band C: high-frequency interior directional velocity streak filaments (U-periodic)
    wr_vel = geo_edge.createNode("attribwrangle", "forma_vel_filaments")
    wr_vel.parm("class").set(0)
    wr_vel.parm("snippet").set(
        """
for (int s = 0; s < 42; s++) {
    float h0 = frac(sin(float(s + 17) * 91.3458) * 47453.5453);
    float h1 = frac(sin(float(s + 17) * 41.1234) * 23421.6311);
    float h2 = frac(sin(float(s + 17) * 19.7711) * 15973.1234);
    float y0 = 0.90 - (float(s) / 41.0) * 1.72 + (h0 - 0.5) * 0.035;
    float x_start = -1.0 + 2.0 * h1;
    float x_len = 0.55 + 1.05 * h2;
    float tilt = -0.045 - 0.055 * h0;
    float w_base = 0.0052 + 0.0062 * h1;
    for (int wrap = -1; wrap <= 1; wrap++) {
        float xshift = float(wrap) * 2.0;
        int prim = addprim(0, "polyline");
        for (int i = 0; i <= 28; i++) {
            float k = float(i) / 28.0;
            float x = x_start + x_len * k + xshift;
            float y = y0 + tilt * k + 0.012 * sin(k * 6.2831853 * 2.0 + h2 * 6.28318);
            int pt = addpoint(0, set(x, y, 0.0));
            float env = sin(k * 3.14159265);
            setpointattrib(0, "width", pt, max(0.0018, w_base * (0.28 + 0.72 * env)));
            addvertex(0, prim, pt);
        }
    }
}
"""
    )
    wr_vel.cook(force=True)

    cn_edge = obj.createNode("copnet", "forma_edge_cop")
    si_lead = cn_edge.createNode("sopimport", "imp_lead")
    si_lead.parm("usesoppath").set(1)
    si_lead.parm("soppath").set(wr_lead.path())
    rc_lead = cn_edge.createNode("rasterizecurves", "rc_lead")
    rc_lead.setInput(1, si_lead, 0)
    rc_lead.parm("units").set("image")
    rc_lead.parm("width").set(1.0)
    _set_parm_if_exists(rc_lead, "border", "wrap")

    si_vel = cn_edge.createNode("sopimport", "imp_vel")
    si_vel.parm("usesoppath").set(1)
    si_vel.parm("soppath").set(wr_vel.path())
    rc_vel = cn_edge.createNode("rasterizecurves", "rc_vel")
    rc_vel.setInput(1, si_vel, 0)
    rc_vel.parm("units").set("image")
    rc_vel.parm("width").set(1.0)
    _set_parm_if_exists(rc_vel, "border", "wrap")

    # U-tiled curl velocity distortion field (exact integer period across tilesizex=2.0)
    edge_curl = cn_edge.createNode("curlnoise", "edge_curl")
    edge_curl.parm("istiled").set(1)
    edge_curl.parm("tilesizex").set(2.0)
    edge_curl.parm("tilesizey").set(2.0)
    edge_curl.parm("elementsize").set(0.25)
    edge_curl.parm("elementscalex").set(2.0)
    edge_curl.parm("elementscaley").set(0.50)
    edge_curl.parm("maxoctaves").set(4)
    _set_parm_if_exists(edge_curl, "roughness", 0.54)
    edge_curl.parm("amplitude").set(0.72)

    # Multi-scale organic U-tiled Worley (coarse + fine) + Alligator FBM erosion noises (exact period into tilesizex=2.0!)
    edge_worley_c = cn_edge.createNode("worleynoise", "edge_worley_coarse")
    edge_worley_c.parm("dotiled").set(1)
    edge_worley_c.parm("tilesizex").set(2.0)
    edge_worley_c.parm("tilesizey").set(2.0)
    edge_worley_c.parm("elementsize").set(0.25)
    edge_worley_c.parm("elementscalex").set(1.6)
    edge_worley_c.parm("elementscaley").set(0.8)
    edge_worley_c.parm("jitter").set(0.88)

    edge_worley_f = cn_edge.createNode("worleynoise", "edge_worley_fine")
    edge_worley_f.parm("dotiled").set(1)
    edge_worley_f.parm("tilesizex").set(2.0)
    edge_worley_f.parm("tilesizey").set(2.0)
    edge_worley_f.parm("elementsize").set(0.125)
    edge_worley_f.parm("elementscalex").set(2.0)
    edge_worley_f.parm("elementscaley").set(0.8)
    edge_worley_f.parm("jitter").set(0.92)

    edge_fbm = cn_edge.createNode("fractalnoise", "edge_fbm")
    edge_fbm.parm("noisetype").set("alligator")
    edge_fbm.parm("dotiled").set(1)
    edge_fbm.parm("tilesizex").set(2.0)
    edge_fbm.parm("tilesizey").set(2.0)
    edge_fbm.parm("elementsize").set(0.20)
    edge_fbm.parm("elementscalex").set(2.0)
    edge_fbm.parm("elementscaley").set(0.625)
    _set_parm_if_exists(edge_fbm, "octaves", 5)
    _set_parm_if_exists(edge_fbm, "roughness", 0.58)

    # High-frequency stretched directional velocity streaks
    edge_fstreak = cn_edge.createNode("fractalnoise", "edge_fstreak")
    edge_fstreak.parm("noisetype").set("perlin")
    edge_fstreak.parm("dotiled").set(1)
    edge_fstreak.parm("tilesizex").set(2.0)
    edge_fstreak.parm("tilesizey").set(2.0)
    edge_fstreak.parm("elementsize").set(0.125)
    edge_fstreak.parm("elementscalex").set(8.0)
    edge_fstreak.parm("elementscaley").set(0.16)
    _set_parm_if_exists(edge_fstreak, "octaves", 4)
    _set_parm_if_exists(edge_fstreak, "roughness", 0.55)

    # Long sleek fibrous chop noise carving dynamic anime/FORMA edge teeth
    edge_chop = cn_edge.createNode("fractalnoise", "edge_chop")
    edge_chop.parm("noisetype").set("alligator")
    edge_chop.parm("dotiled").set(1)
    edge_chop.parm("tilesizex").set(2.0)
    edge_chop.parm("tilesizey").set(2.0)
    edge_chop.parm("elementsize").set(0.25)
    edge_chop.parm("elementscalex").set(4.0)
    edge_chop.parm("elementscaley").set(0.4)
    _set_parm_if_exists(edge_chop, "octaves", 4)
    _set_parm_if_exists(edge_chop, "roughness", 0.55)

    # Advect & directional streakblur with strict horizontal wrap border
    dist_lead = cn_edge.createNode("distort", "dist_lead")
    dist_lead.setInput(0, rc_lead, 0)
    dist_lead.setInput(1, edge_curl, 0)
    dist_lead.parm("border").set("wrap")
    dist_lead.parm("scale").set(0.015)

    sb_lead = cn_edge.createNode("streakblur", "sb_lead")
    sb_lead.setInput(0, dist_lead, 0)
    _set_parm_if_exists(sb_lead, "border", "wrap")
    sb_lead.parm("angle").set(0.0)
    sb_lead.parm("length").set(0.085)

    dist_vel = cn_edge.createNode("distort", "dist_vel")
    dist_vel.setInput(0, rc_vel, 0)
    dist_vel.setInput(1, edge_curl, 0)
    dist_vel.parm("border").set("wrap")
    dist_vel.parm("scale").set(0.014)

    sb_vel = cn_edge.createNode("streakblur", "sb_vel")
    sb_vel.setInput(0, dist_vel, 0)
    _set_parm_if_exists(sb_vel, "border", "wrap")
    sb_vel.parm("angle").set(0.0)
    sb_vel.parm("length").set(0.105)

    dist_wc = cn_edge.createNode("distort", "dist_worley_c")
    dist_wc.setInput(0, edge_worley_c, 0)  # output 0 = dist1
    dist_wc.setInput(1, edge_curl, 0)
    dist_wc.parm("border").set("wrap")
    dist_wc.parm("scale").set(0.055)

    dist_wf = cn_edge.createNode("distort", "dist_worley_f")
    dist_wf.setInput(0, edge_worley_f, 0)  # output 0 = dist1
    dist_wf.setInput(1, edge_curl, 0)
    dist_wf.parm("border").set("wrap")
    dist_wf.parm("scale").set(0.045)

    dist_fbm = cn_edge.createNode("distort", "dist_fbm")
    dist_fbm.setInput(0, edge_fbm, 0)
    dist_fbm.setInput(1, edge_curl, 0)
    dist_fbm.parm("border").set("wrap")
    dist_fbm.parm("scale").set(0.048)

    sb_erode = cn_edge.createNode("streakblur", "sb_erode")
    sb_erode.setInput(0, dist_fbm, 0)
    _set_parm_if_exists(sb_erode, "border", "wrap")
    sb_erode.parm("angle").set(0.0)
    sb_erode.parm("length").set(0.026)

    dist_chop = cn_edge.createNode("distort", "dist_chop")
    dist_chop.setInput(0, edge_chop, 0)
    dist_chop.setInput(1, edge_curl, 0)
    dist_chop.parm("border").set("wrap")
    dist_chop.parm("scale").set(0.036)

    sb_chop = cn_edge.createNode("streakblur", "sb_chop")
    sb_chop.setInput(0, dist_chop, 0)
    _set_parm_if_exists(sb_chop, "border", "wrap")
    sb_chop.parm("angle").set(0.0)
    sb_chop.parm("length").set(0.095)

    sb_fstreak = cn_edge.createNode("streakblur", "sb_fstreak")
    sb_fstreak.setInput(0, edge_fstreak, 0)
    _set_parm_if_exists(sb_fstreak, "border", "wrap")
    sb_fstreak.parm("angle").set(0.0)
    sb_fstreak.parm("length").set(0.090)

    lead_c = _norm01(_resize_f32(_mono(_render_cop(cn_edge, sb_lead, 0, tmp_dir / "_f1_lead.png", w=ss, h=ss, border="wrap")), sz, sz), 1.0, 99.4)
    vel_c = _norm01(_resize_f32(_mono(_render_cop(cn_edge, sb_vel, 0, tmp_dir / "_f1_vel.png", w=ss, h=ss, border="wrap")), sz, sz), 1.0, 99.2)
    wc_c = _norm01(_mono(_render_cop(cn_edge, dist_wc, 0, tmp_dir / "_f1_wc.png", w=sz, h=sz, border="wrap")), 2.0, 98.0)
    wf_c = _norm01(_mono(_render_cop(cn_edge, dist_wf, 0, tmp_dir / "_f1_wf.png", w=sz, h=sz, border="wrap")), 2.0, 98.0)
    erode_c = _norm01(_mono(_render_cop(cn_edge, sb_erode, 0, tmp_dir / "_f1_erode.png", w=sz, h=sz, border="wrap")), 2.0, 98.0)
    chop_c = _norm01(_mono(_render_cop(cn_edge, sb_chop, 0, tmp_dir / "_f1_chop.png", w=sz, h=sz, border="wrap")), 2.0, 98.5)
    fstr_c = _norm01(_mono(_render_cop(cn_edge, sb_fstreak, 0, tmp_dir / "_f1_fstr.png", w=sz, h=sz, border="wrap")), 2.0, 98.5)

    # Pack `forma_edge_streak_erosion.png` linear RGBA8 channels
    # R: razor-taut leading edge (V=0.0..0.15) tearing cleanly into sleek directional fibrous streaks toward V=1.0
    top_aa = 0.82 + 0.18 * _smoothstep(0.0, 0.008, v)
    taut_spine = top_aa * (1.0 - _smoothstep(0.095, 0.175, v)) * (0.88 + 0.12 * fstr_c)
    jag_reach = 0.15 + 0.42 * np.power(chop_c, 1.15) + 0.30 * lead_c
    jag_band = (1.0 - _smoothstep(jag_reach * 0.44, jag_reach, v)) * (0.38 + 0.78 * lead_c)
    jag_band *= 1.0 - _smoothstep(0.66, 0.93, v)
    edge_r = np.clip(
        np.maximum(taut_spine, jag_band * 0.94) + lead_c * (1.0 - _smoothstep(0.18, 0.72, v)) * 0.44,
        0.0,
        1.0,
    )

    # G: multi-scale organic Worley (coarse + fine) + Alligator FBM + gentle directional sweep (zero zebra banding!)
    edge_g = _norm01(
        0.34 * (1.0 - wc_c) + 0.24 * (1.0 - wf_c) + 0.30 * erode_c + 0.12 * fstr_c,
        1.0,
        99.0,
    )

    # B: crisp high-frequency directional velocity streak filaments
    edge_b = np.clip(
        0.78 * np.power(vel_c, 0.85)
        + 0.48 * np.power(fstr_c, 1.75) * (0.45 + 0.55 * edge_g)
        + 0.28 * lead_c * (1.0 - _smoothstep(0.12, 0.58, v)),
        0.0,
        1.0,
    )

    # A: combined razor leading-edge + eroding calligraphic tail alpha envelope
    lead_env = _smoothstep(0.0, 0.010, v) * (1.0 - _smoothstep(0.10, 0.20, v))
    tail_env = (1.0 - _smoothstep(0.10, 0.90, v)) * np.clip(
        0.60 * edge_r + 0.38 * edge_b + 0.36 * np.power(edge_g, 1.25),
        0.0,
        1.0,
    )
    edge_a = np.clip(
        np.maximum(lead_env * (0.92 + 0.08 * edge_r), tail_env * 1.18) * (1.0 - _smoothstep(0.84, 0.985, v)),
        0.0,
        1.0,
    )
    forma_edge_u8 = _to_u8(np.stack([edge_r, edge_g, edge_b, edge_a], axis=-1))

    # =========================================================================
    # 7B. `forma_qi_tendrils_alpha.png` (Bold continuous Worley F2-F1 ridges + 2x SS VEX lightning forks)
    # =========================================================================
    geo_tend = obj.createNode("geo", "forma_tendril_geo")
    for ch in list(geo_tend.children()):
        ch.destroy()

    # Author 24 bold sinuous crackling qi-arc whips + 72 forked secondary lightning offshoots (U-periodic)
    wr_tend = geo_tend.createNode("attribwrangle", "forma_qi_forks")
    wr_tend.parm("class").set(0)
    wr_tend.parm("snippet").set(
        """
for (int b = 0; b < 24; b++) {
    float h0 = frac(sin(float(b + 3) * 17.131) * 43758.5453);
    float h1 = frac(sin(float(b + 3) * 63.719) * 29183.7131);
    float h2 = frac(sin(float(b + 3) * 41.917) * 19583.3119);
    int is_rim = (b < 14) ? 1 : 0;
    float x0 = -1.0 + 2.0 * (float(b) / 24.0 + (h0 - 0.5) * 0.04);
    float y0 = is_rim ? (0.94 - 0.34 * h1) : (0.52 - 1.05 * h1);
    float x_span = is_rim ? (0.44 + 0.52 * h2) : (0.42 + 0.58 * h2);
    float y_drift = is_rim ? (-0.28 - 0.30 * h0) : (-0.36 - 0.34 * h0);
    float w_main = is_rim ? (0.0145 + 0.0065 * h1) : (0.0115 + 0.0055 * h1);

    for (int wrap = -2; wrap <= 2; wrap++) {
        float xshift = float(wrap) * 2.0;
        int prim = addprim(0, "polyline");
        vector branch_pts[];
        for (int i = 0; i <= 32; i++) {
            float k = float(i) / 32.0;
            // Jagged electric lightning steps along sweeping qi whip
            float kink = 0.052 * sin(k * 15.70796 + h2 * 6.28318)
                       + 0.024 * cos(k * 34.55752 + h0 * 12.5663);
            float x = x0 + x_span * k + 0.025 * sin(k * 9.42478 + h1 * 6.28318) + xshift;
            float y = y0 + y_drift * k + kink * (0.30 + 0.70 * sin(k * 3.14159));
            int pt = addpoint(0, set(x, y, 0.0));
            float taper = pow(sin(clamp(k, 0.03, 0.97) * 3.14159265), 0.45);
            setpointattrib(0, "width", pt, max(0.0032, w_main * taper));
            addvertex(0, prim, pt);
            if (i == 6 || i == 14 || i == 22) {
                append(branch_pts, set(x, y, 0.0));
            }
        }
        // 3 crisp forked electric offshoots per primary qi arc
        for (int f = 0; f < len(branch_pts); f++) {
            vector root = branch_pts[f];
            float sign_y = (f % 2 == 0) ? 1.0 : -1.0;
            float dir_y = sign_y * (0.14 + 0.16 * h0) - 0.06;
            float dir_x = 0.18 + 0.24 * ((f == 0) ? h1 : h2);
            int fprim = addprim(0, "polyline");
            for (int j = 0; j <= 14; j++) {
                float fk = float(j) / 14.0;
                float jag = 0.022 * sin(fk * 22.0 + float(b + f) * 2.3) * fk;
                float fx = root.x + dir_x * fk;
                float fy = root.y + dir_y * fk + jag;
                int fpt = addpoint(0, set(fx, fy, 0.0));
                setpointattrib(0, "width", fpt, max(0.0024, w_main * 0.68 * (1.0 - 0.75 * fk)));
                addvertex(0, fprim, fpt);
            }
        }
    }
}
"""
    )
    wr_tend.cook(force=True)

    cn_tend = obj.createNode("copnet", "forma_tendril_cop")
    si_tend = cn_tend.createNode("sopimport", "imp_tendrils")
    si_tend.parm("usesoppath").set(1)
    si_tend.parm("soppath").set(wr_tend.path())
    rc_tend = cn_tend.createNode("rasterizecurves", "rc_tendrils")
    rc_tend.setInput(1, si_tend, 0)
    rc_tend.parm("units").set("image")
    rc_tend.parm("width").set(1.0)
    _set_parm_if_exists(rc_tend, "border", "wrap")

    # Sinuous U-tiled curl turbulence with exact integer cell count into tilesizex=2.0 (seamless U!)
    tend_curl1 = cn_tend.createNode("curlnoise", "tend_curl_macro")
    tend_curl1.parm("istiled").set(1)
    tend_curl1.parm("tilesizex").set(2.0)
    tend_curl1.parm("tilesizey").set(2.0)
    tend_curl1.parm("elementsize").set(0.25)
    tend_curl1.parm("elementscalex").set(2.0)
    tend_curl1.parm("elementscaley").set(1.0)
    tend_curl1.parm("maxoctaves").set(3)
    _set_parm_if_exists(tend_curl1, "roughness", 0.52)
    tend_curl1.parm("amplitude").set(0.75)

    tend_curl2 = cn_tend.createNode("curlnoise", "tend_curl_crackle")
    tend_curl2.parm("istiled").set(1)
    tend_curl2.parm("tilesizex").set(2.0)
    tend_curl2.parm("tilesizey").set(2.0)
    tend_curl2.parm("elementsize").set(0.125)
    tend_curl2.parm("elementscalex").set(1.6)
    tend_curl2.parm("elementscaley").set(1.0)
    tend_curl2.parm("maxoctaves").set(3)
    _set_parm_if_exists(tend_curl2, "roughness", 0.55)
    tend_curl2.parm("amplitude").set(0.45)

    # Primary & secondary U-tiled Worley F2-F1 (`border` output index 2!) with exact integer tilesizex=2.0 divisors!
    w_prim = cn_tend.createNode("worleynoise", "tend_worley_primary")
    w_prim.parm("dotiled").set(1)
    w_prim.parm("tilesizex").set(2.0)
    w_prim.parm("tilesizey").set(2.0)
    w_prim.parm("elementsize").set(0.25)
    w_prim.parm("elementscalex").set(1.6)
    w_prim.parm("elementscaley").set(0.8)
    w_prim.parm("jitter").set(0.90)

    w_fine = cn_tend.createNode("worleynoise", "tend_worley_fine")
    w_fine.parm("dotiled").set(1)
    w_fine.parm("tilesizex").set(2.0)
    w_fine.parm("tilesizey").set(2.0)
    w_fine.parm("elementsize").set(0.125)
    w_fine.parm("elementscalex").set(2.0)
    w_fine.parm("elementscaley").set(1.0)
    w_fine.parm("jitter").set(0.94)

    # Broad organic loop-breaker mask (exact integer period into tilesizex=2.0!)
    fn_open = cn_tend.createNode("fractalnoise", "tend_loop_breaker")
    fn_open.parm("noisetype").set("perlin")
    fn_open.parm("dotiled").set(1)
    fn_open.parm("tilesizex").set(2.0)
    fn_open.parm("tilesizey").set(2.0)
    fn_open.parm("elementsize").set(0.25)
    fn_open.parm("elementscalex").set(2.0)
    fn_open.parm("elementscaley").set(1.0)
    _set_parm_if_exists(fn_open, "octaves", 3)
    _set_parm_if_exists(fn_open, "roughness", 0.50)

    # Smooth sinuous curl advection preserving continuous bright Y-junction lightning filaments
    d_w1a = cn_tend.createNode("distort", "dist_w1a")
    d_w1a.setInput(0, w_prim, 2)  # output 2 = `border` (F2 - F1 ridge distance)
    d_w1a.setInput(1, tend_curl1, 0)
    d_w1a.parm("border").set("wrap")
    d_w1a.parm("scale").set(0.052)

    d_w1b = cn_tend.createNode("distort", "dist_w1b")
    d_w1b.setInput(0, d_w1a, 0)
    d_w1b.setInput(1, tend_curl2, 0)
    d_w1b.parm("border").set("wrap")
    d_w1b.parm("scale").set(0.011)

    d_w2a = cn_tend.createNode("distort", "dist_w2a")
    d_w2a.setInput(0, w_fine, 2)  # output 2 = `border` (F2 - F1 ridge distance)
    d_w2a.setInput(1, tend_curl1, 0)
    d_w2a.parm("border").set("wrap")
    d_w2a.parm("scale").set(0.046)

    d_w2b = cn_tend.createNode("distort", "dist_w2b")
    d_w2b.setInput(0, d_w2a, 0)
    d_w2b.setInput(1, tend_curl2, 0)
    d_w2b.parm("border").set("wrap")
    d_w2b.parm("scale").set(0.012)

    d_open = cn_tend.createNode("distort", "dist_open")
    d_open.setInput(0, fn_open, 0)
    d_open.setInput(1, tend_curl1, 0)
    d_open.parm("border").set("wrap")
    d_open.parm("scale").set(0.042)

    d_forks = cn_tend.createNode("distort", "dist_forks")
    d_forks.setInput(0, rc_tend, 0)
    d_forks.setInput(1, tend_curl2, 0)
    d_forks.parm("border").set("wrap")
    d_forks.parm("scale").set(0.010)

    bl_forks = cn_tend.createNode("blur", "tend_halo_blur")
    bl_forks.setInput(0, d_forks, 0)
    bl_forks.parm("units").set("pixels")
    bl_forks.parm("size_pixel").set(9.0)

    w1_b = _mono(_render_cop(cn_tend, d_w1b, 0, tmp_dir / "_f2_w1.png", w=sz, h=sz, border="wrap"))
    w2_b = _mono(_render_cop(cn_tend, d_w2b, 0, tmp_dir / "_f2_w2.png", w=sz, h=sz, border="wrap"))
    open_c = _norm01(_mono(_render_cop(cn_tend, d_open, 0, tmp_dir / "_f2_open.png", w=sz, h=sz, border="wrap")), 2.0, 98.0)
    forks_c = _norm01(_resize_f32(_mono(_render_cop(cn_tend, d_forks, 0, tmp_dir / "_f2_forks.png", w=ss, h=ss, border="wrap")), sz, sz), 0.2, 99.4)
    fhalo_c = _norm01(_resize_f32(_mono(_render_cop(cn_tend, bl_forks, 0, tmp_dir / "_f2_halo.png", w=ss, h=ss, border="wrap")), sz, sz), 0.5, 99.0)

    # Convert Worley F2-F1 border distance (`0` on ridge) into bold razor-sharp continuous electric filaments
    w1_scale = max(float(np.percentile(w1_b, 95.0)), 0.08)
    w2_scale = max(float(np.percentile(w2_b, 95.0)), 0.08)
    w1_n = np.clip(w1_b / w1_scale, 0.0, 1.0)
    w2_n = np.clip(w2_b / w2_scale, 0.0, 1.0)

    ridge1 = np.exp(-w1_n * 11.5)
    ridge1_halo = np.exp(-w1_n * 4.8)
    ridge2 = np.exp(-w2_n * 14.5)

    # Smooth organic loop-opener leaving long sinuous branching arcs & crisp dark negative space
    open_primary = _smoothstep(0.32, 0.68, open_c)
    open_fine = _smoothstep(0.28, 0.66, open_c)

    # Crisp top anti-alias + bold outer-rim crackling band (`V < 0.22`) tapering cleanly to 0 at `V >= 0.97`
    v_tend_env = _smoothstep(0.0, 0.012, v) * (1.0 - _smoothstep(0.84, 0.98, v))
    rim_boost = 1.0 + 0.52 * (1.0 - _smoothstep(0.06, 0.28, v))

    tend_r = np.clip(np.maximum(forks_c * 1.25, ridge1 * open_primary * 0.95) * rim_boost * v_tend_env, 0.0, 1.0)
    tend_g = np.clip(
        (np.maximum(ridge2 * open_fine * 0.92, forks_c * 0.72) + ridge1 * open_primary * 0.30) * rim_boost * v_tend_env,
        0.0,
        1.0,
    )
    tend_b = np.clip(
        (fhalo_c * 0.85 + ridge1_halo * open_primary * 0.58 + ridge2 * open_fine * 0.25) * v_tend_env,
        0.0,
        1.0,
    )
    tend_a = np.clip(
        np.maximum(tend_r, np.maximum(tend_g * 0.82, tend_b * 0.48)) * v_tend_env,
        0.0,
        1.0,
    )
    # Periodic boundary weld (only 4% seam collar) eliminates any residual Copernicus blur/subpixel U-seam
    seam_w = _smoothstep(0.0, 0.045, u) * (1.0 - _smoothstep(0.955, 1.0, u))
    tend_r = tend_r * seam_w + (0.5 * tend_r + 0.5 * np.roll(tend_r, sz // 2, axis=1)) * (1.0 - seam_w)
    tend_g = tend_g * seam_w + (0.5 * tend_g + 0.5 * np.roll(tend_g, sz // 2, axis=1)) * (1.0 - seam_w)
    tend_b = tend_b * seam_w + (0.5 * tend_b + 0.5 * np.roll(tend_b, sz // 2, axis=1)) * (1.0 - seam_w)
    tend_a = tend_a * seam_w + (0.5 * tend_a + 0.5 * np.roll(tend_a, sz // 2, axis=1)) * (1.0 - seam_w)
    forma_tendril_u8 = _to_u8(np.stack([tend_r, tend_g, tend_b, tend_a], axis=-1))

    # =========================================================================
    # 7C. `forma_anamorphic_clash.png` (Cinema horizontal anamorphic steel-clash cross + 34 continuous needles)
    # =========================================================================
    geo_clash = obj.createNode("geo", "forma_clash_geo")
    for ch in list(geo_clash.children()):
        ch.destroy()

    # Razor-tapered optical cross blades (wide horizontal anamorphic blade + delicate vertical cross + shear glints)
    wr_cross = geo_clash.createNode("attribwrangle", "forma_clash_cross")
    wr_cross.parm("class").set(0)
    wr_cross.parm("snippet").set(
        """
// Primary razor-tapered horizontal anamorphic steel-clash blade (-0.86 .. +0.86)
int ph = addprim(0, "polyline");
for (int i = 0; i <= 96; i++) {
    float k = float(i) / 96.0;
    float x = -0.86 + 1.72 * k;
    float d = abs(x) / 0.86;
    int pt = addpoint(0, set(x, 0.0, 0.0));
    float w = 0.036 * exp(-d * 4.6) + 0.0095 * pow(max(0.0, 1.0 - d), 1.65);
    setpointattrib(0, "width", pt, max(0.0014, w));
    addvertex(0, ph, pt);
}
// Delicate tighter vertical optical cross-glint (-0.36 .. +0.36, ~3x narrower/shorter than horizontal!)
int pv = addprim(0, "polyline");
for (int i = 0; i <= 48; i++) {
    float k = float(i) / 48.0;
    float y = -0.36 + 0.72 * k;
    float d = abs(y) / 0.36;
    int pt = addpoint(0, set(0.0, y, 0.0));
    float w = 0.020 * exp(-d * 5.2) + 0.0052 * pow(max(0.0, 1.0 - d), 1.85);
    setpointattrib(0, "width", pt, max(0.0012, w));
    addvertex(0, pv, pt);
}
// Subtle crisp diagonal parry-shear micro-glints (+/- 20 deg, -0.28 .. +0.28)
for (int diag = 0; diag < 2; diag++) {
    float ang = (diag == 0) ? 0.3490 : -0.3490;
    int pd = addprim(0, "polyline");
    for (int i = 0; i <= 28; i++) {
        float k = float(i) / 28.0;
        float s = -0.28 + 0.56 * k;
        float d = abs(s) / 0.28;
        int pt = addpoint(0, set(cos(ang) * s, sin(ang) * s, 0.0));
        setpointattrib(0, "width", pt, max(0.0012, 0.0095 * pow(max(0.0, 1.0 - d), 2.0)));
        addvertex(0, pd, pt);
    }
}
"""
    )
    wr_cross.cook(force=True)

    # 34 continuous razor-tapered radial forged-steel spark needles (12 hero lances + 22 fine darting needles)
    wr_needles = geo_clash.createNode("attribwrangle", "forma_clash_needles")
    wr_needles.parm("class").set(0)
    wr_needles.parm("snippet").set(
        """
int total = 34;
for (int i = 0; i < total; i++) {
    float h0 = frac(sin(float(i + 1) * 19.193) * 43758.5453);
    float h1 = frac(sin(float(i + 1) * 73.417) * 28411.9173);
    float h2 = frac(sin(float(i + 1) * 47.829) * 19283.4151);
    float base_ang = (float(i) / float(total)) * 6.2831853 + (h0 - 0.5) * 0.14;
    // Leave subtle breathing room right beside the pure horizontal optical bar so the anamorphic flare dominates!
    float horiz_prox = abs(sin(base_ang));
    if (horiz_prox < 0.09) {
        base_ang += (sin(base_ang) >= 0.0 ? 0.10 : -0.10);
    }
    int is_hero = (i % 3 == 0) ? 1 : 0;
    float horiz_boost = 0.72 + 0.38 * pow(abs(cos(base_ang)), 1.4);
    float r0 = is_hero ? (0.024 + 0.032 * h1) : (0.045 + 0.065 * h1);
    float r1 = min(0.74, (is_hero ? (0.36 + 0.34 * h2) : (0.18 + 0.28 * pow(h2, 0.85))) * horiz_boost);
    float bend = (h0 - 0.5) * 0.11;
    float w_root = is_hero ? (0.0095 + 0.0055 * h1) : (0.0058 + 0.0038 * h1);

    int prim = addprim(0, "polyline");
    for (int s = 0; s <= 18; s++) {
        float k = float(s) / 18.0;
        float rr = lerp(r0, r1, k);
        float aa = base_ang + bend * k * k;
        int pt = addpoint(0, set(cos(aa) * rr, sin(aa) * rr, 0.0));
        float w = max(0.0018, w_root * pow(1.0 - k, 1.38));
        setpointattrib(0, "width", pt, w);
        addvertex(0, prim, pt);
    }
    // Detached high-velocity micro-streak fleck flying just past hero needles
    if (is_hero && r1 < 0.62) {
        float fr0 = r1 + 0.032 + 0.030 * h0;
        float fr1 = min(0.77, fr0 + 0.062 + 0.042 * h1);
        int fp = addprim(0, "polyline");
        for (int s = 0; s <= 6; s++) {
            float k = float(s) / 6.0;
            float rr = lerp(fr0, fr1, k);
            float aa = base_ang + bend * (1.0 + 0.18 * k);
            int pt = addpoint(0, set(cos(aa) * rr, sin(aa) * rr, 0.0));
            setpointattrib(0, "width", pt, max(0.0018, 0.0054 * (1.0 - 0.65 * k)));
            addvertex(0, fp, pt);
        }
    }
}
"""
    )
    wr_needles.cook(force=True)

    cn_clash = obj.createNode("copnet", "forma_clash_cop")

    si_cross = cn_clash.createNode("sopimport", "imp_cross")
    si_cross.parm("usesoppath").set(1)
    si_cross.parm("soppath").set(wr_cross.path())
    rc_cross = cn_clash.createNode("rasterizecurves", "rc_cross")
    rc_cross.setInput(1, si_cross, 0)
    rc_cross.parm("units").set("image")
    rc_cross.parm("width").set(1.0)
    _set_parm_if_exists(rc_cross, "border", "constant")

    si_needles = cn_clash.createNode("sopimport", "imp_needles")
    si_needles.parm("usesoppath").set(1)
    si_needles.parm("soppath").set(wr_needles.path())
    rc_needles = cn_clash.createNode("rasterizecurves", "rc_needles")
    rc_needles.setInput(1, si_needles, 0)
    rc_needles.parm("units").set("image")
    rc_needles.parm("width").set(1.0)
    _set_parm_if_exists(rc_needles, "border", "constant")

    # Pinpoint incandescent clash core via native Copernicus `sdfshape` + `sdftomono`
    sdf_core = cn_clash.createNode("sdfshape", "clash_core_sdf")
    sdf_core.parm("basictype").set("circle")
    sdf_core.parm("circle_radius").set(0.048)
    core_mask = cn_clash.createNode("sdftomono", "clash_core_mask")
    core_mask.setInput(0, sdf_core, 0)

    # Pure tapered cinema horizontal anamorphic lens flare (`streakblur` + anisotropic Gaussian `glow`)
    sb_horiz = cn_clash.createNode("streakblur", "clash_anamorphic_streak")
    sb_horiz.setInput(0, rc_cross, 0)
    _set_parm_if_exists(sb_horiz, "border", "constant")
    sb_horiz.parm("angle").set(0.0)
    sb_horiz.parm("length").set(0.24)

    gl_horiz = cn_clash.createNode("glow", "clash_horiz_glow")
    gl_horiz.setInput(0, rc_cross, 0)
    gl_horiz.parm("threshold").set(0.02)
    gl_horiz.parm("units").set("pixels")
    gl_horiz.parm("size_pixel").set(20.0)
    gl_horiz.parm("scalesx").set(4.8)
    gl_horiz.parm("scalesy").set(0.24)
    gl_horiz.parm("bright").set(1.75)

    gl_core = cn_clash.createNode("glow", "clash_core_glow")
    gl_core.setInput(0, core_mask, 0)
    gl_core.parm("threshold").set(0.04)
    gl_core.parm("units").set("pixels")
    gl_core.parm("size_pixel").set(24.0)
    gl_core.parm("scalesx").set(1.65)
    gl_core.parm("scalesy").set(0.85)
    gl_core.parm("bright").set(1.35)

    # Keep sharp needle cores 100% continuous (NO destructive chop); apply heat shimmer ONLY to spark halo!
    bl_needles_core = cn_clash.createNode("blur", "clash_needles_aa")
    bl_needles_core.setInput(0, rc_needles, 0)
    bl_needles_core.parm("units").set("pixels")
    bl_needles_core.parm("size_pixel").set(1.2)

    hd_needles = cn_clash.createNode("heatdistort", "clash_needles_heat")
    hd_needles.setInput(0, rc_needles, 0)
    hd_needles.parm("globaldistortscale").set(0.0045)

    bl_needles_halo = cn_clash.createNode("blur", "clash_needles_halo")
    bl_needles_halo.setInput(0, hd_needles, 0)
    bl_needles_halo.parm("units").set("pixels")
    bl_needles_halo.parm("size_pixel").set(6.5)

    cross_sharp = _norm01(_resize_f32(_mono(_render_cop(cn_clash, rc_cross, 0, tmp_dir / "_f3_cross.png", w=ss, h=ss, border="clamp")), sz, sz), 0.0, 99.9)
    horiz_streak = _norm01(_resize_f32(_mono(_render_cop(cn_clash, sb_horiz, 0, tmp_dir / "_f3_streak.png", w=ss, h=ss, border="clamp")), sz, sz), 0.0, 99.85)
    horiz_glow = _norm01(_mono(_render_cop(cn_clash, gl_horiz, 0, tmp_dir / "_f3_hglow.png", w=sz, h=sz, border="clamp")), 0.0, 99.85)
    core_halo = _norm01(_mono(_render_cop(cn_clash, gl_core, 0, tmp_dir / "_f3_cglow.png", w=sz, h=sz, border="clamp")), 0.0, 99.85)
    needles_sharp = _norm01(_resize_f32(_mono(_render_cop(cn_clash, bl_needles_core, 0, tmp_dir / "_f3_nsharp.png", w=ss, h=ss, border="clamp")), sz, sz), 0.0, 99.85)
    needles_halo = _norm01(_resize_f32(_mono(_render_cop(cn_clash, bl_needles_halo, 0, tmp_dir / "_f3_nhalo.png", w=ss, h=ss, border="clamp")), sz, sz), 0.0, 99.7)

    # Strict zero-border guard (0 RGB and 0 Alpha across all 4 edges -> ZERO rectangular quad clipping!)
    nx = u * 2.0 - 1.0
    ny = v * 2.0 - 1.0
    rad = np.hypot(nx, ny)
    rad_ellip = np.hypot(nx / 0.94, ny / 0.84)
    edge_dist = np.minimum(np.minimum(u, 1.0 - u), np.minimum(v, 1.0 - v))
    guard = _smoothstep(0.024, 0.095, edge_dist) * (1.0 - _smoothstep(0.76, 0.95, rad_ellip))

    # Optical Lorentzian-tapered horizontal anamorphic lens flare + delicate vertical glint reinforcing Copernicus streak/glow
    opt_horiz = np.exp(-np.abs(nx) * 2.05) / (1.0 + (ny / 0.014) ** 2)
    opt_horiz_glow = np.exp(-np.abs(nx) * 1.65) / (1.0 + (ny / 0.058) ** 2)
    opt_vert = np.exp(-np.abs(ny) * 5.2) / (1.0 + (nx / 0.011) ** 2)
    pin_core = np.exp(-((rad / 0.044) ** 2)) * 1.25 + 0.44 * core_halo * np.exp(-((rad / 0.21) ** 2))

    anamorphic_spine = np.clip(
        cross_sharp * 1.18 + horiz_streak * 0.92 + opt_horiz * 1.05 + opt_vert * 0.62,
        0.0,
        1.65,
    )
    anamorphic_halo = np.clip(horiz_glow * 0.92 + opt_horiz_glow * 0.62, 0.0, 1.25)
    needle_energy = np.clip(needles_sharp * 1.32 + needles_halo * 0.56, 0.0, 1.50)

    # Forged-steel optical linear HDR palette:
    # - White-hot clash core + cool forged silver-azure horizontal anamorphic lens bar
    # - Hot white-gold steel spark needles cooling to forged amber-copper only at outer tips (ZERO cartoon orange!)
    spark_cool = np.clip((rad - 0.14) / 0.56, 0.0, 1.0)
    needle_r = needle_energy * (1.00 - 0.05 * spark_cool)
    needle_g = needle_energy * (0.93 - 0.30 * spark_cool)
    needle_b = needle_energy * (0.76 - 0.48 * spark_cool)

    flare_r = pin_core * 1.00 + anamorphic_spine * 0.92 + anamorphic_halo * 0.62
    flare_g = pin_core * 0.99 + anamorphic_spine * 0.96 + anamorphic_halo * 0.82
    flare_b = pin_core * 0.98 + anamorphic_spine * 1.00 + anamorphic_halo * 1.00

    cl_r = np.clip((flare_r + needle_r * 0.96) * guard, 0.0, 1.0)
    cl_g = np.clip((flare_g + needle_g * 0.96) * guard, 0.0, 1.0)
    cl_b = np.clip((flare_b + needle_b * 0.96) * guard, 0.0, 1.0)
    cl_a = np.clip(
        np.maximum(
            np.clip(pin_core * 1.05 + anamorphic_spine * 0.92 + anamorphic_halo * 0.55, 0.0, 1.0),
            np.clip(needle_energy * 0.98, 0.0, 1.0),
        )
        * guard,
        0.0,
        1.0,
    )
    # Enforce exact zero border margin (4px all around) for guaranteed clip-free additive/alpha sprites
    for ch in (cl_r, cl_g, cl_b, cl_a):
        ch[:4, :] = 0.0
        ch[-4:, :] = 0.0
        ch[:, :4] = 0.0
        ch[:, -4:] = 0.0
    forma_clash_u8 = _to_u8(np.stack([cl_r, cl_g, cl_b, cl_a], axis=-1))

    nodes = [
        "attribwrangle",
        "sopimport",
        "rasterizecurves",
        "curlnoise",
        "worleynoise",
        "fractalnoise",
        "distort",
        "streakblur",
        "sdfshape",
        "sdftomono",
        "glow",
        "heatdistort",
        "blur",
        "rop_image",
    ]
    return forma_edge_u8, forma_tendril_u8, forma_clash_u8, nodes


def project_battle(
    spec: dict[str, Any], sample: Callable[[int], tuple[np.ndarray, ...]], frame: int | None = None,
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Light sampled fields. A single cell keeps its original tail fade and optical flow."""
    grid = int(spec["grid"])
    csz = int(spec["cell_size"])
    fsz = int(spec["flow_cell_size"])
    n_cells = grid * grid
    stride = int(spec["frame_stride"])
    start = int(spec["sim_start_frame"])
    frames = range(start, start + stride * n_cells, stride)
    if frame is not None and frame not in frames:
        raise ValueError(f"Frame {frame} is outside the sampled Houdini timeline {frames}")
    dt_step = stride * float(spec["timescale"]) / 24.0
    side = grid if frame is None else 1
    sheets = tuple(np.empty((side * n, side * n, 4), dtype=np.uint8) for n in (csz, csz, fsz))
    edge = _spherical_edge_mask(VOL_RES)
    masks = (_cell_border_mask(csz), _cell_border_mask(fsz))
    for index, number in enumerate(frames if frame is None else (frame,)):
        cells = _raymarch_6way_cell(
            *sample(number), spec, edge_mask_3d=edge, mask_c=masks[0], mask_f=masks[1],
            frame_progress=frames.index(number) / max(n_cells - 1, 1), dt_step=dt_step,
        )
        y, x = divmod(index, side)
        for atlas, tile, n in zip(sheets, cells, (csz, csz, fsz), strict=True):
            atlas[y*n:(y+1)*n, x*n:(x+1)*n] = tile
    return sheets


def bake_sparse_pyro_set(
    hou: Any, key: str, study: Path | None = None,
) -> tuple[np.ndarray, np.ndarray, np.ndarray, list[str]]:
    spec = PYRO_BATTLE_SPECS[key]
    vw = _build_sparse_pyro_solver(hou, spec)
    recording = (ZipFile(study / (key + ".zip"), "x", ZIP_DEFLATED, compresslevel=1)
                 if study else nullcontext())
    with recording as archive:
        def sample(frame: int) -> tuple[np.ndarray, ...]:
            hou.setFrame(frame)
            prims = {p.attribValue("name"): p for p in vw.geometry().prims()}
            shape = (VOL_RES,) * 3
            channels = ("density", "temperature", "vx", "vy")
            if any(tuple(prims[name].resolution()) != shape for name in channels):
                raise ValueError(f"{key} frame {frame} has the wrong grid")
            fields = tuple(np.frombuffer(prims[name].allVoxelsAsString(), dtype=np.float32).reshape(shape)
                           for name in channels)
            if archive is not None:
                archive.writestr(f"{frame}.f32", np.asarray(fields, dtype="<f4").tobytes())
            return fields

        pos, neg, flow = project_battle(spec, sample)
    if study:
        vw.setDisplayFlag(True)
        vw.parent().layoutChildren()
        hou.playbar.setPlaybackRange(spec["sim_start_frame"], hou.frame())
    nodes = ["isooffset", "scatter", "attribwrangle", "volumerasterizeattributes",
             "pyrosolver", "volume", "volumewrangle"]
    return pos, neg, flow, nodes


# ---------------------------------------------------------------------------
# Annotated 6-Panel Visual Contact Sheet Renderer (1:1 Artistic Inspection)
# ---------------------------------------------------------------------------


def relight_battle(key: str, p: np.ndarray, n: np.ndarray) -> np.ndarray:
    """Same composite for the production contact sheet and a single lighting edit."""
    bg_dark = np.array([[[0.07, 0.09, 0.13]]], dtype=np.float32)
    if key == "battle_ember_wake":
        e_lit = np.clip(0.45 * p[:, :, 0:1] + 0.65 * p[:, :, 1:2] + 0.40 * p[:, :, 2:3] + 0.25 * n[:, :, 2:3], 0.0, 1.0)
        e_core = n[:, :, 3:4]
        e_smoke = np.array([[[0.18, 0.16, 0.15]]]) * (0.45 + 0.85 * e_lit)
        e_fire = np.array([[[1.0, 0.42, 0.08]]]) * e_core * 1.45 + np.array([[[1.0, 0.92, 0.55]]]) * np.power(e_core, 2.2) * 1.4
        e_a = p[:, :, 3:4]
        return np.clip(bg_dark * (1.0 - e_a) + (e_smoke + e_fire) * e_a, 0.0, 1.0)
    if key != "battle_dust_kick":
        raise ValueError(f"Unknown Pyro set {key}")
    d_lit = np.clip(0.50 * p[:, :, 0:1] + 0.72 * p[:, :, 1:2] + 0.35 * p[:, :, 2:3] + 0.30 * n[:, :, 2:3], 0.0, 1.0)
    d_a = p[:, :, 3:4]
    d_col = np.array([[[0.78, 0.72, 0.62]]]) * (0.32 + 0.88 * d_lit) + np.array([[[0.95, 0.88, 0.75]]]) * n[:, :, 3:4] * 0.25
    return np.clip(bg_dark * (1.0 - d_a) + d_col * d_a, 0.0, 1.0)


def render_contact_sheet(out_dir: Path, preview_path: Path, manifest: dict[str, Any]) -> None:
    """Render an annotated 6-panel 1:1 visual showcase contact sheet of all Houdini 22 battle VFX sets."""
    W, H = 1920, 1140
    canvas = Image.new("RGB", (W, H), (14, 17, 23))
    dr = ImageDraw.Draw(canvas)
    try:
        f_title = ImageFont.truetype("arial.ttf", 26)
        f_sub = ImageFont.truetype("arial.ttf", 17)
        f_sm = ImageFont.truetype("arial.ttf", 14)
    except Exception:
        f_title = f_sub = f_sm = ImageFont.load_default()

    dr.text(
        (28, 18),
        f"Wave-16 (W16-2) Native Houdini {manifest['houdini_version']} {manifest['license_category']} Battle VFX Atlas Pack",
        fill=(242, 246, 250),
        font=f_title,
    )
    dr.text(
        (28, 52),
        f"6 Copernicus 2.0 + Sparse 3D Pyro sets | 12 RGBA8 PNGs | Total VRAM = {manifest['total_vram_mib']:.2f} MiB (<= 12 MiB) | 0 Labs nodes | 100% Tracked",
        fill=(135, 225, 175),
        font=f_sub,
    )

    def _load(name: str) -> np.ndarray:
        return np.asarray(Image.open(out_dir / name).convert("RGBA"), dtype=np.float32) / 255.0

    # Composite visually legible previews matching in-game shaders!
    # 1. Blade Slash Ink-Flow (Jian silver-azure composite + optical-flow inset)
    bs = _load("blade_slash_ink_flow.png")
    bs_fl = _load("blade_slash_flow_uv.png")
    a = bs[:, :, 3:4]
    bg_dark = np.array([[[0.07, 0.09, 0.13]]], dtype=np.float32)
    core_col = np.array([[[0.95, 0.98, 1.0]]], dtype=np.float32)
    ink_col = np.array([[[0.18, 0.52, 0.82]]], dtype=np.float32)
    bs_rgb = np.clip(bg_dark * (1.0 - a) + (ink_col * bs[:, :, 1:2] * 1.4 + core_col * bs[:, :, 0:1] * 1.25) * a, 0.0, 1.0)
    im_bs = Image.fromarray(_to_u8(bs_rgb)).resize((580, 290), Image.Resampling.LANCZOS)
    im_bs_fl = Image.fromarray(_to_u8(bs_fl[:, :, :3])).resize((270, 135), Image.Resampling.LANCZOS)

    # 2. Evade Wind-Shear 4x4 (Jade-cyan Qinggong composite + flow preview)
    ev = _load("evade_wind_shear_atlas.png")
    ev_fl = _load("evade_wind_shear_flow.png")
    ea = ev[:, :, 3:4]
    ev_rgb = np.clip(
        bg_dark * (1.0 - ea)
        + (np.array([[[0.18, 0.68, 0.58]]]) * ev[:, :, 1:2] * 1.3 + np.array([[[0.90, 0.98, 0.96]]]) * ev[:, :, 0:1] * 1.2) * ea,
        0.0,
        1.0,
    )
    im_ev = Image.fromarray(_to_u8(ev_rgb)).resize((430, 430), Image.Resampling.LANCZOS)
    im_ev_fl = Image.fromarray(_to_u8(ev_fl[:, :, :3])).resize((145, 145), Image.Resampling.LANCZOS)

    # 3. Parry Clash Sparks 4x4 (over dark forge backdrop)
    sp = _load("parry_clash_sparks_atlas.png")
    sa = sp[:, :, 3:4]
    sp_rgb = np.clip(bg_dark * (1.0 - sa) + sp[:, :, :3] * sa * 1.35, 0.0, 1.0)
    im_sp = Image.fromarray(_to_u8(sp_rgb)).resize((430, 430), Image.Resampling.LANCZOS)

    # 4. Qi Shockwave Refraction (Normal map + rim overlay)
    sw = _load("qi_shockwave_refract.png")
    sw_n = np.stack([sw[:, :, 0], sw[:, :, 1], np.clip(0.5 + 0.5 * sw[:, :, 2], 0.0, 1.0)], axis=-1)
    sw_rim = np.clip(bg_dark + np.array([[[0.45, 0.85, 1.0]]]) * sw[:, :, 2:3] * 1.2 + np.array([[[0.95, 0.85, 0.55]]]) * sw[:, :, 3:4] * 0.35, 0.0, 1.0)
    im_sw_n = Image.fromarray(_to_u8(sw_n)).resize((280, 280), Image.Resampling.LANCZOS)
    im_sw_r = Image.fromarray(_to_u8(sw_rim)).resize((280, 280), Image.Resampling.LANCZOS)

    # 5. Battle Ember Wake 6-Way (Relit 3-point + fiery blackbody core!)
    ep = _load("battle_ember_wake_6way.png")
    en = _load("battle_ember_wake_6way_neg.png")
    ef = _load("battle_ember_wake_flow.png")
    e_rgb = relight_battle("battle_ember_wake", ep, en)
    im_em = Image.fromarray(_to_u8(e_rgb)).resize((430, 430), Image.Resampling.LANCZOS)
    im_ef = Image.fromarray(_to_u8(ef[:, :, :3])).resize((145, 145), Image.Resampling.LANCZOS)

    # 6. Battle Dust Kick 6-Way (Sunlit stone-dust relit composite + flow)
    dp = _load("battle_dust_kick_6way.png")
    dn = _load("battle_dust_kick_6way_neg.png")
    df = _load("battle_dust_kick_flow.png")
    d_rgb = relight_battle("battle_dust_kick", dp, dn)
    im_du = Image.fromarray(_to_u8(d_rgb)).resize((430, 430), Image.Resampling.LANCZOS)
    im_df = Image.fromarray(_to_u8(df[:, :, :3])).resize((145, 145), Image.Resampling.LANCZOS)

    panels = [
        (24, 92, 628, 600, "1. Blade Slash Ink-Flow (1024x512 + Flow 512x256)"),
        (648, 92, 1268, 600, "2. Evade Wind-Shear 4x4 (512x512 + Flow 256x256)"),
        (1288, 92, 1896, 600, "3. Parry Clash Sparks 4x4 (512x512 Copernicus)"),
        (24, 620, 628, 1118, "4. Qi Shockwave Air-Refraction (512x512 Normal + Rim)"),
        (648, 620, 1268, 1118, "5. Battle Ember Wake 6-Way Pyro 4x4 (512x512 + Flow)"),
        (1288, 620, 1896, 1118, "6. Battle Dust Kick 6-Way Pyro 4x4 (512x512 + Flow)"),
    ]
    for x0, y0, x1, y1, title in panels:
        dr.rectangle([x0, y0, x1, y1], fill=(22, 27, 36), outline=(66, 78, 96), width=2)
        dr.text((x0 + 12, y0 + 10), title, fill=(230, 238, 246), font=f_sub)

    # Place panel 1
    canvas.paste(im_bs, (36, 134))
    canvas.paste(im_bs_fl, (36, 444))
    dr.text((318, 456), "Copernicus 2.0:\nrasterizecurves +\nflow_projectnondivergent\n+ flow_block_end\n+ streakblur", fill=(165, 200, 225), font=f_sm)

    # Panel 2
    canvas.paste(im_ev, (660, 140))
    canvas.paste(im_ev_fl, (1106, 140))
    dr.text((1106, 298), "Optical Flow\n(Multigrid\n2D Fluid)\n0-bleed cells", fill=(165, 205, 195), font=f_sm)

    # Panel 3
    canvas.paste(im_sp, (1302, 140))
    dr.text((1744, 152), "112 curved\nforged-steel\nspark needles\n+ blur bloom\n+ heatdistort", fill=(245, 200, 130), font=f_sm)

    # Panel 4
    canvas.paste(im_sw_n, (38, 690))
    canvas.paste(im_sw_r, (332, 690))
    dr.text((38, 982), "RG: heighttonormal + radial air-lens (neutral 128 border)", fill=(175, 200, 225), font=f_sm)
    dr.text((38, 1004), "B/A: Mach rim + refractfromheight caustics", fill=(175, 200, 225), font=f_sm)

    # Panel 5
    canvas.paste(im_em, (660, 668))
    canvas.paste(im_ef, (1106, 668))
    dr.text((1106, 826), "Sparse 3D\npyrosolver\n128px/cell\n6-way + core\n+ 3D vel flow", fill=(245, 175, 115), font=f_sm)

    # Panel 6
    canvas.paste(im_du, (1302, 668))
    canvas.paste(im_df, (1744, 668))
    dr.text((1744, 826), "Sparse 3D\nground ring\npyrosolver\n128px/cell\n6-way + flow", fill=(215, 205, 185), font=f_sm)

    preview_path.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(preview_path, format="PNG")
    print(f"[contact_sheet] saved -> {preview_path}", flush=True)


def render_forma_contact_sheet(out_dir: Path, preview_path: Path, manifest: dict[str, Any]) -> None:
    """Render an annotated 3-panel visual inspection sheet for Wave-21 FORMA Copernicus VFX maps."""
    W, H = 1920, 1140
    canvas = Image.new("RGB", (W, H), (11, 14, 20))
    dr = ImageDraw.Draw(canvas)
    try:
        f_title = ImageFont.truetype("arial.ttf", 26)
        f_sub = ImageFont.truetype("arial.ttf", 17)
        f_sm = ImageFont.truetype("arial.ttf", 14)
        f_xs = ImageFont.truetype("arial.ttf", 12)
    except Exception:
        f_title = f_sub = f_sm = f_xs = ImageFont.load_default()

    by_id = {row["id"]: row for row in manifest.get("assets", [])}
    forma_ids = ("forma_edge_streak_erosion", "forma_qi_tendrils_alpha", "forma_anamorphic_clash")
    forma_disk_kib = sum(by_id[k]["disk_bytes"] for k in forma_ids if k in by_id) / 1024.0
    forma_vram_mib = sum(by_id[k]["vram_bytes"] for k in forma_ids if k in by_id) / (1024.0 * 1024.0)

    dr.text(
        (28, 16),
        f"Wave-21 (W21-1) Native Houdini {manifest['houdini_version']} {manifest['license_category']} Copernicus 2.0 FORMA Wuxia VFX Maps",
        fill=(242, 246, 252),
        font=f_title,
    )
    dr.text(
        (28, 50),
        (
            f"3x 512x512 Linear RGBA8 (is_srgb=false) | FORMA Disk={forma_disk_kib:.1f} KiB | "
            f"FORMA VRAM={forma_vram_mib:.2f} MiB | Pack Total={manifest['total_vram_mib']:.2f} / {MAX_VRAM_MIB:.1f} MiB "
            f"({len(manifest['assets'])} PNGs, 0 Labs nodes)"
        ),
        fill=(136, 226, 184),
        font=f_sub,
    )

    def _load_u8(name: str) -> np.ndarray:
        return np.asarray(Image.open(out_dir / f"{name}.png").convert("RGBA"), dtype=np.uint8)

    edge_u8 = _load_u8("forma_edge_streak_erosion")
    tend_u8 = _load_u8("forma_qi_tendrils_alpha")
    clash_u8 = _load_u8("forma_anamorphic_clash")

    edge_f = edge_u8.astype(np.float32) / 255.0
    tend_f = tend_u8.astype(np.float32) / 255.0
    clash_f = clash_u8.astype(np.float32) / 255.0

    bg = np.array([[[0.055, 0.070, 0.105]]], dtype=np.float32)

    # Panel 1 hero: 2x horizontal U-tiled sword-wave composite (V=0.0..0.15 forged silver-white core -> azure-cyan streaks)
    e2 = np.concatenate([edge_f, edge_f], axis=1)  # 512 x 1024
    ea = e2[:, :, 3:4]
    e_rgb = np.clip(
        bg * (1.0 - ea)
        + (
            np.array([[[0.98, 0.99, 1.00]]]) * e2[:, :, 0:1] * 1.15
            + np.array([[[0.22, 0.72, 0.96]]]) * e2[:, :, 2:3] * 0.95
            + np.array([[[0.12, 0.36, 0.62]]]) * e2[:, :, 1:2] * 0.45
        )
        * ea,
        0.0,
        1.0,
    )
    im_edge_hero = Image.fromarray(_to_u8(e_rgb)).resize((584, 340), Image.Resampling.LANCZOS)

    # Panel 2 hero: 2x horizontal U-tiled outer-rim crackling qi tendrils composite over deep wuxia indigo night
    t2 = np.concatenate([tend_f, tend_f], axis=1)
    ta = t2[:, :, 3:4]
    t_rgb = np.clip(
        bg * (1.0 - ta)
        + (
            np.array([[[0.96, 0.99, 1.00]]]) * t2[:, :, 0:1] * 1.25
            + np.array([[[0.36, 0.86, 1.00]]]) * t2[:, :, 1:2] * 0.95
            + np.array([[[0.18, 0.46, 0.92]]]) * t2[:, :, 2:3] * 0.75
        )
        * np.clip(ta * 1.2, 0.0, 1.0),
        0.0,
        1.0,
    )
    im_tend_hero = Image.fromarray(_to_u8(t_rgb)).resize((584, 340), Image.Resampling.LANCZOS)

    # Panel 3 hero: full 512x512 horizontal anamorphic steel-clash cross + radial forged-steel spark needles
    ca = clash_f[:, :, 3:4]
    c_rgb = np.clip(bg * (1.0 - ca * 0.85) + clash_f[:, :, :3] * 1.15, 0.0, 1.0)
    im_clash_hero = Image.fromarray(_to_u8(c_rgb)).resize((340, 340), Image.Resampling.LANCZOS)
    # Center 2x magnified inset of clash core + needle root precision
    c_crop = c_rgb[128:384, 128:384, :]
    im_clash_zoom = Image.fromarray(_to_u8(c_crop)).resize((232, 232), Image.Resampling.LANCZOS)

    panel_specs = [
        (
            24,
            90,
            628,
            1114,
            "1. forma_edge_streak_erosion.png (512x512, U-Repeat / V-Clamp)",
            edge_u8,
            edge_f,
            ["R: Leading Edge + Teeth", "G: Worley/FBM Erosion", "B: Velocity Filaments", "A: Combined Alpha"],
            f"U-seam MAE={_u_seam_error(edge_u8):.4f} (<0.04) | Disk={by_id['forma_edge_streak_erosion']['disk_bytes']//1024} KiB | "
            f"V=0..0.15 taut leading core -> jagged fibrous decay",
        ),
        (
            652,
            90,
            1256,
            1114,
            "2. forma_qi_tendrils_alpha.png (512x512, U-Repeat / V-Clamp)",
            tend_u8,
            tend_f,
            ["R: Primary F2-F1 + Forks", "G: Fine Crackle Forks", "B: Qi Corona Halo", "A: Silhouette Breakup"],
            f"U-seam MAE={_u_seam_error(tend_u8):.4f} (<0.04) | Disk={by_id['forma_qi_tendrils_alpha']['disk_bytes']//1024} KiB | "
            f"Worley F2-F1 ridges + curl-advected VEX forks (V<0.22 rim)",
        ),
        (
            1280,
            90,
            1896,
            1114,
            "3. forma_anamorphic_clash.png (512x512, Strict 0-Border)",
            clash_u8,
            clash_f,
            ["R: Steel/Spark Linear R", "G: Steel/Spark Linear G", "B: Anamorphic Cyan B", "A: Zero-Border Alpha"],
            f"Border max={_border_max_u8(clash_u8, margin=4)}/255 (==0) | Disk={by_id['forma_anamorphic_clash']['disk_bytes']//1024} KiB | "
            f"Horizontal anamorphic cross + 34 forged-steel spark needles",
        ),
    ]

    for idx, (x0, y0, x1, y1, title, arr_u8, arr_f, ch_labels, footer) in enumerate(panel_specs):
        dr.rectangle([x0, y0, x1, y1], fill=(19, 24, 33), outline=(66, 80, 102), width=2)
        dr.text((x0 + 12, y0 + 10), title, fill=(235, 242, 250), font=f_sub)

        if idx == 0:
            hx, hy = x0 + 10, y0 + 44
            canvas.paste(im_edge_hero, (hx, hy))
            # Draw subtle U=1.0 seam guide & V=0.15 leading-edge guide with crisp dark pills
            sx = hx + 292
            for dy in range(0, 340, 10):
                dr.line([(sx, hy + dy), (sx, hy + min(dy + 5, 340))], fill=(255, 110, 110), width=1)
            vy = hy + int(340 * 0.15)
            dr.line([(hx, vy), (hx + 584, vy)], fill=(255, 220, 110), width=1)
            dr.rectangle([sx + 4, hy + 4, sx + 132, hy + 22], fill=(12, 16, 24))
            dr.text((sx + 8, hy + 6), "U=1.0 seam (2x tile)", fill=(255, 150, 150), font=f_xs)
            dr.rectangle([hx + 4, vy + 4, hx + 132, vy + 22], fill=(12, 16, 24))
            dr.text((hx + 8, vy + 6), "V=0.15 leading edge", fill=(255, 228, 130), font=f_xs)
        elif idx == 1:
            hx, hy = x0 + 10, y0 + 44
            canvas.paste(im_tend_hero, (hx, hy))
            sx = hx + 292
            for dy in range(0, 340, 10):
                dr.line([(sx, hy + dy), (sx, hy + min(dy + 5, 340))], fill=(255, 110, 110), width=1)
            vy = hy + int(340 * 0.22)
            dr.line([(hx, vy), (hx + 584, vy)], fill=(120, 235, 255), width=1)
            dr.rectangle([sx + 4, hy + 4, sx + 132, hy + 22], fill=(12, 16, 24))
            dr.text((sx + 8, hy + 6), "U=1.0 seam (2x tile)", fill=(255, 150, 150), font=f_xs)
            dr.rectangle([hx + 4, vy + 4, hx + 190, vy + 22], fill=(12, 16, 24))
            dr.text((hx + 8, vy + 6), "V=0.22 outer-rim tendril band", fill=(140, 238, 255), font=f_xs)
        else:
            hx, hy = x0 + 12, y0 + 44
            canvas.paste(im_clash_hero, (hx, hy))
            dr.rectangle([hx, hy, hx + 340, hy + 340], outline=(85, 102, 128), width=1)
            zx, zy = hx + 354, hy + 26
            canvas.paste(im_clash_zoom, (zx, zy))
            dr.rectangle([zx, zy, zx + 232, zy + 232], outline=(110, 195, 240), width=1)
            dr.text((zx, hy + 4), "2x Core + Needle Inset", fill=(160, 215, 245), font=f_sm)
            dr.text(
                (zx, zy + 242),
                f"4px Border Max:\nRGBA = {_border_max_u8(arr_u8, margin=4)}/255\n0-clipping verified",
                fill=(136, 232, 178),
                font=f_sm,
            )

        # 2x2 per-channel linear R/G/B/A inspection tiles below the hero composite
        grid_y0 = y0 + 402
        tile_sz = 278
        gap = 12
        for c_idx in range(4):
            row_i, col_i = divmod(c_idx, 2)
            tx = x0 + 12 + col_i * (tile_sz + gap)
            ty = grid_y0 + row_i * (tile_sz + 30)
            ch_arr = arr_f[:, :, c_idx]
            ch_img = Image.fromarray(_to_u8(np.repeat(ch_arr[:, :, None], 3, axis=-1))).resize(
                (tile_sz, tile_sz), Image.Resampling.LANCZOS
            )
            canvas.paste(ch_img, (tx, ty + 20))
            dr.rectangle([tx, ty + 20, tx + tile_sz, ty + 20 + tile_sz], outline=(62, 74, 92), width=1)
            st = _channel_stats(arr_u8)[("r", "g", "b", "a")[c_idx]]
            dr.text(
                (tx, ty + 2),
                f"{ch_labels[c_idx]}  (mean={st['mean']:.2f} std={st['std']:.2f})",
                fill=(196, 214, 234),
                font=f_xs,
            )

        dr.text((x0 + 12, y1 - 24), footer, fill=(158, 224, 198), font=f_xs)

    preview_path.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(preview_path, format="PNG")
    print(f"[forma_contact_sheet] saved -> {preview_path}", flush=True)


# ---------------------------------------------------------------------------
# Houdiniless Offline Manifest & Asset Auditor
# ---------------------------------------------------------------------------


def audit_battle_vfx(out_dir: Path) -> list[str]:
    """A study never satisfies the complete game pack audit."""
    try:
        man = json.loads((out_dir / MANIFEST_NAME).read_bytes())
        return _audit_maps(out_dir, man, tuple(ALL_BATTLE_SETS))
    except (OSError, TypeError, ValueError, KeyError, IndexError, AttributeError, OverflowError, Image.DecompressionBombError) as exc:
        return [f"Invalid battle VFX pack at {out_dir}. {exc}"]


def _audit_maps(out_dir: Path, man: dict[str, Any], keys: tuple[str, ...]) -> list[str]:
    errors: list[str] = []
    expected = {name: key for key in keys for name in ALL_BATTLE_SETS[key].maps}
    assets = man.get("assets", [])
    if len(assets) != len(expected) or {row["id"] for row in assets} != set(expected):
        return [f"Expected {len(expected)} distinct battle VFX assets for {', '.join(keys)}"]
    for row in assets:
        name = row["id"]
        key = expected[name]
        _, grid, scale = ALL_BATTLE_SETS[key]
        if (row["file"], row["set"], row["cols"], row["rows"], row["flow_scale_cell"]) != (
            name + ".png", key, grid, grid, scale,
        ):
            return [f"Wrong file, set, grid or flow scale for {name}"]
        if (row["width"], row["height"]) != ALL_BATTLE_SETS[key].maps[name]:
            return [f"Wrong atlas dimensions for {name}"]
    if man.get("schema_version") != 1:
        errors.append(f"Unexpected schema_version={man.get('schema_version')}")
    if not str(man.get("houdini_version", "")).startswith("22.0."):
        errors.append(f"Unexpected houdini_version={man.get('houdini_version')}")
    if man.get("license_category") not in ("Indie", "Commercial"):
        errors.append(f"Invalid license_category={man.get('license_category')}")

    vram_sum = 0
    for item in assets:
        fp = out_dir / item["file"]
        if fp.is_symlink() or not fp.is_file():
            errors.append(f"Missing or linked PNG: {item['file']}")
            continue
        raw = fp.read_bytes()
        if len(raw) != item["disk_bytes"]:
            errors.append(f"{item['file']}: disk_bytes={item['disk_bytes']} != {len(raw)}")
        sha = hashlib.sha256(raw).hexdigest()
        if sha != item["sha256"]:
            errors.append(f"{item['file']}: sha256 mismatch")
        with Image.open(io.BytesIO(raw)) as im:
            if im.format != "PNG" or im.mode != "RGBA" or im.size != (item["width"], item["height"]):
                errors.append(f"{item['file']}: expected an RGBA PNG of the specified size")
                continue
            arr = np.asarray(im, dtype=np.uint8)
        vram = int(item["width"]) * int(item["height"]) * 4
        if vram != item["vram_bytes"]:
            errors.append(f"{item['file']}: vram_bytes={item['vram_bytes']} != {vram}")
        vram_sum += vram
        # Verify non-constant entropy + normalized [0.0..1.0] channel_stats parity
        stats = _channel_stats(arr)
        if max(s["std"] for s in stats.values()) < 0.005:
            errors.append(f"{item['file']}: constant/blank image")
        for channel, values in stats.items():
            reported = item.get("channel_stats", {}).get(channel, {})
            for metric, actual in values.items():
                value = reported.get(metric)
                if type(value) not in (float, int) or not math.isclose(value, actual, abs_tol=0.002):
                    errors.append(f"{item['file']}: channel_stats.{channel}.{metric}={value} != {actual}")
        # Verify strict zero-bleed cell border alpha on flipbooks (non-flow)
        if item["cols"] > 1 and "flow" not in item["id"]:
            cw = item["width"] // item["cols"]
            ch = item["height"] // item["rows"]
            bmax = 0
            for r in range(item["rows"]):
                for c in range(item["cols"]):
                    cell_a = arr[r * ch : (r + 1) * ch, c * cw : (c + 1) * cw, 3]
                    bmax = max(bmax, int(cell_a[0, :].max()), int(cell_a[-1, :].max()), int(cell_a[:, 0].max()), int(cell_a[:, -1].max()))
            if bmax > 2:
                errors.append(f"{item['file']}: flipbook cell border alpha {bmax} > 2/255")
        # Wave-21 FORMA hygiene checks: strict 0-border clash sprite + seamless U-tiling ribbon maps
        if item["id"] == "forma_anamorphic_clash":
            bmax = _border_max_u8(arr, margin=2)
            if bmax > 2:
                errors.append(f"{item['file']}: non-zero clash outer border RGBA {bmax} > 2/255")
        elif item["id"] in ("forma_edge_streak_erosion", "forma_qi_tendrils_alpha"):
            seam = _u_seam_error(arr)
            interior = max(_u_interior_grad(arr), 1e-4)
            ratio = seam / interior
            if seam > 0.05 or ratio > 1.35:
                errors.append(
                    f"{item['file']}: U-tile wrap seam MAE={seam:.4f} (interior={interior:.4f}, ratio={ratio:.2f}x)"
                )

    if vram_sum != man.get("total_vram_bytes"):
        errors.append(f"total_vram_bytes={man.get('total_vram_bytes')} != sum {vram_sum}")
    mib = vram_sum / (1024.0 * 1024.0)
    if round(mib, 4) != man.get("total_vram_mib"):
        errors.append(f"Incorrect total_vram_mib, expected {mib:.4f}")
    if mib > MAX_VRAM_MIB:
        errors.append(f"total_vram_mib={mib:.3f} > {MAX_VRAM_MIB} MiB budget")
    return errors


# ---------------------------------------------------------------------------
# Main Orchestrator (Hython Re-Entry + Full Bake)
# ---------------------------------------------------------------------------


def _record(path: Path, key: str, name: str, image: np.ndarray, nodes: list[str]) -> dict[str, Any]:
    _, grid, scale = ALL_BATTLE_SETS[key]
    filename = f"{name}.png"
    h, w, channels = image.shape
    if image.dtype != np.uint8 or channels != 4:
        raise ValueError(f"{filename} must be RGBA8")
    disk_bytes, sha = _save_rgba_png(path / filename, image)
    print(f"  [baked] {filename:32s} {w:4d}x{h:<4d} {disk_bytes // 1024:4d} KiB", flush=True)
    return {
        "id": name,
        "set": key,
        "file": filename,
        "width": int(w),
        "height": int(h),
        "cols": grid,
        "rows": grid,
        "flow_scale_cell": round(float(scale), 4),
        "vram_bytes": int(w) * int(h) * 4,
        "disk_bytes": disk_bytes,
        "sha256": sha,
        "houdini_nodes": nodes,
        "channel_stats": _channel_stats(image),
    }


def _cook(hou: Any, dest: Path, keys: tuple[str, ...], *, scenes: bool) -> dict[str, Any]:
    cop = {
        "blade_slash": bake_set1_blade_slash,
        "evade_wind_shear": bake_set2_evade_wind_shear,
        "parry_clash_sparks": bake_set3_parry_sparks,
        "qi_shockwave_refract": bake_set4_qi_shockwave,
        "forma_vfx": bake_set7_forma_vfx,
    }
    entries = []
    scratch = resolve_temp_dir("jianghu")
    scratch.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="w16_battle_vfx_", dir=scratch) as temp:
        for key in keys:
            start = time.perf_counter()
            print(f"  [cooking] {key}", flush=True)
            names, grid, _ = ALL_BATTLE_SETS[key]
            if key in PYRO_BATTLE_SPECS:
                *images, nodes = bake_sparse_pyro_set(hou, key, dest if scenes else None)
            else:
                *images, nodes = cop[key](hou, Path(temp))
            for name, image in zip(names, images, strict=True):
                entries.append(_record(dest, key, name, image, nodes))
            if scenes:
                # Each following recipe starts by clearing Houdini's scene.
                obj = hou.node("/obj")
                for network in obj.children():
                    network.layoutChildren()
                obj.layoutChildren()
                if key in cop and grid > 1:
                    hou.playbar.setPlaybackRange(1, grid * grid)
                    hou.setFrame(1)
                path = dest / (key + houdini_scene_extension(hou))
                hou.hipFile.save(file_name=str(path), save_to_recent_files=False)
                if not path.is_file() or not path.stat().st_size:
                    raise ValueError(f"Houdini did not save {path.name}")
            print(f"  [cooked] {key} {time.perf_counter() - start:.2f}s", flush=True)
    total = sum(e["vram_bytes"] for e in entries)
    return {
        "schema_version": 1,
        "houdini_version": hou.applicationVersionString(),
        "license_category": str(hou.licenseCategory()).split(".")[-1],
        "total_vram_bytes": total,
        "total_vram_mib": round(total / (1024 * 1024), 4),
        "assets": entries,
    }


def _write_json(target: Path, data: dict[str, Any]) -> None:
    target.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def _run_inside_hython(out_dir: Path, preview_out: Path | None) -> int:
    hou = houdini_batch_session()
    t0 = time.perf_counter()
    manifest = _cook(hou, out_dir, tuple(ALL_BATTLE_SETS), scenes=False)
    _write_json(out_dir / MANIFEST_NAME, manifest)
    if errors := audit_battle_vfx(out_dir):
        raise RuntimeError("Self-audit failed\n" + "\n".join(errors))
    if preview_out is not None:
        render_contact_sheet(out_dir, preview_out, manifest)
    print(
        f"[bake_battle_vfx_houdini22 DONE] {len(manifest['assets'])} RGBA8 PNGs | "
        f"VRAM={manifest['total_vram_mib']:.3f} MiB (<= {MAX_VRAM_MIB:.1f} MiB) | "
        f"elapsed={time.perf_counter() - t0:.2f}s",
        flush=True,
    )
    return 0


def _run_forma_only_inside_hython(out_dir: Path, preview_out: Path | None) -> int:
    """Cook ONLY the 3 Wave-21 FORMA Copernicus maps while preserving all 12 core PNGs untouched."""
    manifest_path = out_dir / MANIFEST_NAME
    if not manifest_path.is_file():
        raise RuntimeError(f"Existing {MANIFEST_NAME} required for --forma-only at {out_dir}")
    existing = json.loads(manifest_path.read_text(encoding="utf-8"))
    core_assets = [row for row in existing.get("assets", []) if row.get("set") in BATTLE_SETS]
    core_vram = sum(int(row["vram_bytes"]) for row in core_assets)
    core_check_man = dict(
        existing,
        assets=core_assets,
        total_vram_bytes=core_vram,
        total_vram_mib=round(core_vram / (1024 * 1024), 4),
    )
    if core_errs := _audit_maps(out_dir, core_check_man, tuple(BATTLE_SETS)):
        raise RuntimeError("Existing 12 core battle VFX PNGs failed pre-check:\n" + "\n".join(core_errs))

    hou = houdini_batch_session()
    t0 = time.perf_counter()
    cooked = _cook(hou, out_dir, ("forma_vfx",), scenes=False)
    combined_assets = [*core_assets, *cooked["assets"]]
    total_vram = sum(int(row["vram_bytes"]) for row in combined_assets)
    merged = {
        "schema_version": 1,
        "houdini_version": cooked["houdini_version"],
        "license_category": cooked["license_category"],
        "total_vram_bytes": total_vram,
        "total_vram_mib": round(total_vram / (1024 * 1024), 4),
        "assets": combined_assets,
    }
    _write_json(manifest_path, merged)
    if errors := audit_battle_vfx(out_dir):
        raise RuntimeError("Self-audit failed after --forma-only bake:\n" + "\n".join(errors))
    if preview_out is not None:
        render_forma_contact_sheet(out_dir, preview_out, merged)
    print(
        f"[bake_battle_vfx_houdini22 FORMA DONE] 3 FORMA + 12 preserved = {len(merged['assets'])} RGBA8 PNGs | "
        f"VRAM={merged['total_vram_mib']:.3f} MiB (<= {MAX_VRAM_MIB:.1f} MiB) | "
        f"elapsed={time.perf_counter() - t0:.2f}s",
        flush=True,
    )
    return 0


def _match_images(folder: Path, rows: list[dict[str, Any]]) -> None:
    published = json.loads((folder / MANIFEST_NAME).read_bytes())
    game = {a["id"]: a for a in published["assets"]}
    if len(game) != len(published["assets"]):
        raise ValueError("Duplicate asset in published manifest")
    for row in rows:
        item = game[row["id"]]
        name = row["file"]
        if row != item or hashlib.sha256((folder / name).read_bytes()).hexdigest() != row["sha256"]:
            raise ValueError(f"{name} differs from the game. Use a new study to inspect the draft.")


def _study(keys: tuple[str, ...], review: Path | None, verify: bool) -> None:
    target = houdini_review_dir(review) if review else None
    parent = target.parent if target else houdini_scratch_dir(resolve_temp_dir())
    parent.mkdir(parents=True, exist_ok=True)
    hou = houdini_batch_session()
    with tempfile.TemporaryDirectory(prefix="battle-review-", dir=parent) as temp:
        stage = Path(temp) / "output"
        stage.mkdir()
        manifest = _cook(hou, stage, keys, scenes=target is not None)
        if target is not None:
            from tools.art.review_pyro import verify_battle_study

            manifest["sets"] = list(keys)
            manifest["matched_game"] = verify
            manifest["sha256"] = {
                p.name: hashlib.sha256(p.read_bytes()).hexdigest()
                for p in sorted(stage.iterdir()) if p.is_file() and p.suffix != ".png"
            }
            manifest["effects"] = {k: PYRO_BATTLE_SPECS[k] for k in keys if k in PYRO_BATTLE_SPECS}
            manifest["resolution"] = VOL_RES
            manifest["format"] = "JH_BATTLE_STUDY_V1"
            _write_json(stage / "battle_study.json", manifest)
            # Validate the saved manifest once, including the COP-only case.
            manifest = verify_battle_study(stage)
        elif errors := _audit_maps(stage, manifest, keys):
            raise ValueError("\n".join(errors))
        if verify:
            _match_images(DEFAULT_OUT_DIR, manifest["assets"])
            print(f"Matched {len(manifest['assets'])} game textures for {', '.join(keys)}.", flush=True)
        if target is not None:
            stage.rename(houdini_review_dir(target))
            print(f"Saved battle study to {target}", flush=True)


def compare_studies(folders: list[Path]) -> tuple[str, ...]:
    """Recheck disjoint, already cooked studies against the current game."""
    from tools.art.review_pyro import verify_battle_study

    # Do not rely on matched_game. A study can predate a texture change
    # or have been exported for editing with no comparison at all.
    keys: list[str] = []
    rows = []
    for folder in folders:
        index = verify_battle_study(folder)
        keys.extend(index["sets"])
        rows.extend(index["assets"])
    selection = _selected(keys)
    _match_images(DEFAULT_OUT_DIR, rows)
    return selection


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out-dir", type=Path, default=DEFAULT_OUT_DIR, help="Output directory for tracked battle VFX PNGs & manifest")
    parser.add_argument("--write", action="store_true", help="Execute live Houdini 22.0.508 Indie bake of all 7 sets into --out-dir")
    parser.add_argument("--forma-only", action="store_true", help="Cook ONLY the 3 Wave-21 FORMA Copernicus PNGs, preserving the 12 core PNGs untouched")
    parser.add_argument("--audit", action="store_true", help="Verify existing battle_vfx_manifest.json and all tracked PNGs without Houdini")
    parser.add_argument("--preview-out", type=Path, default=None, help="Optional path to render the visual contact sheet PNG")
    parser.add_argument("--ocl-device", choices=("GPU", "CPU"), default="GPU", help="OpenCL device for Copernicus 2.0 (CPU recommended when GPU is busy)")
    parser.add_argument("--max-threads", type=int, default=8, help="HOUDINI_MAXTHREADS worker limit")
    parser.add_argument("--battle-set", choices=tuple(ALL_BATTLE_SETS), action="append", default=[],
                        help="Cook only this effect outside the game. Repeat for multiple sets.")
    parser.add_argument("--review-dir", type=Path, help="New folder for selected images, native scenes and Pyro inputs")
    parser.add_argument("--check", action="store_true", help="Require selected results to match the shipped pack")
    parser.add_argument("--compare-studies", type=Path, nargs="+", metavar="FOLDER",
                        help="Compare saved, non-overlapping battle studies with the game without cooking")
    args = parser.parse_args(argv)

    if args.compare_studies:
        if (args.battle_set or args.check or args.review_dir or args.write or args.forma_only or args.audit
                or args.preview_out or args.out_dir != DEFAULT_OUT_DIR):
            parser.error("Use --compare-studies on its own")
        try:
            keys = compare_studies(args.compare_studies)
        except (OSError, ValueError, KeyError, TypeError, AttributeError, IndexError,
                OverflowError, BadZipFile, Image.DecompressionBombError) as exc:
            print(f"Saved battle study comparison failed: {exc}", file=sys.stderr)
            return 1
        count = sum(len(ALL_BATTLE_SETS[k].maps) for k in keys)
        denom = len(ALL_BATTLE_SETS) if any(k in FORMA_VFX_SETS for k in keys) else len(BATTLE_SETS)
        print(f"Saved studies matched {count} game textures across {len(keys)}/{denom} "
              f"effects ({', '.join(keys)}). No Houdini cook.")
        return 0

    if args.forma_only and (args.write or args.audit or args.battle_set or args.check or args.review_dir is not None):
        parser.error("Use --forma-only on its own (optionally with --out-dir, --preview-out, --ocl-device, --max-threads)")

    if args.battle_set or args.check or args.review_dir is not None:
        if args.write or args.forma_only or args.audit or args.preview_out or args.out_dir != DEFAULT_OUT_DIR:
            parser.error("Use --battle-set separately from full-pack operations")
        if not args.check and args.review_dir is None:
            parser.error("Supply --review-dir for a study or --check to verify existing images")
        try:
            _selected(args.battle_set)
            if args.review_dir is not None:
                houdini_review_dir(args.review_dir)
        except (ValueError, OSError) as exc:
            parser.error(str(exc))
    elif args.audit and not args.write:
        errs = audit_battle_vfx(args.out_dir)
        if errs:
            print("[battle_vfx_audit FAIL]\n" + "\n".join(f"  - {e}" for e in errs), file=sys.stderr)
            return 1
        man = json.loads((args.out_dir / MANIFEST_NAME).read_text(encoding="utf-8"))
        expected_total = sum(len(s.maps) for s in ALL_BATTLE_SETS.values())
        print(
            f"[battle_vfx_audit PASS] {len(man['assets'])}/{expected_total} PNGs verified | "
            f"Houdini {man['houdini_version']} ({man['license_category']}) | "
            f"VRAM={man['total_vram_mib']:.3f} MiB <= {MAX_VRAM_MIB:.1f} MiB"
        )
        if args.preview_out is not None:
            render_contact_sheet(args.out_dir, args.preview_out, man)
        return 0

    if not args.write and not args.forma_only and not args.battle_set:
        parser.print_help()
        return 0

    if "hou" in sys.modules or Path(sys.executable).stem.lower() == "hython":
        if args.battle_set:
            _study(_selected(args.battle_set), args.review_dir, args.check)
            return 0
        if args.forma_only:
            return _run_forma_only_inside_hython(
                args.out_dir.resolve(),
                args.preview_out.resolve() if args.preview_out else None,
            )
        return _run_inside_hython(args.out_dir.resolve(), args.preview_out.resolve() if args.preview_out else None)

    hython = find_houdini_executable("hython")
    if hython is None:
        print("ERROR: Houdini hython executable not found (set JIANGHU_HYTHON or install Houdini 22).", file=sys.stderr)
        return 2
    env = build_houdini_safe_env(ocl_device=args.ocl_device, max_threads=args.max_threads)
    cmd = [str(hython), str(Path(__file__).resolve()), "--ocl-device", args.ocl_device,
           "--max-threads", str(args.max_threads)]
    if args.battle_set:
        for key in _selected(args.battle_set):
            cmd.extend(["--battle-set", key])
        if args.check:
            cmd.append("--check")
        if args.review_dir is not None:
            cmd.extend(["--review-dir", str(houdini_review_dir(args.review_dir))])
    elif args.forma_only:
        cmd.extend(["--forma-only", "--out-dir", str(args.out_dir.resolve())])
        if args.preview_out is not None:
            cmd.extend(["--preview-out", str(args.preview_out.resolve())])
    else:
        cmd.extend(["--write", "--out-dir", str(args.out_dir.resolve())])
        if args.preview_out is not None:
            cmd.extend(["--preview-out", str(args.preview_out.resolve())])
    return subprocess.run(cmd, env=env, check=False).returncode


if __name__ == "__main__":
    raise SystemExit(main())
