#!/usr/bin/env python3
"""Wave-16 (`M124`) Track `W16-2` — Native Houdini 22.0.508 Indie Premium Battle VFX Baker.

Uses 100% NATIVE SideFX Houdini 22.0.508 Indie nodes (ZERO SideFX Labs dependencies, ZERO `C:` writes,
Charter Law 10 portable lazy tool lookup via `tools/art/tool_paths.py`) combining Copernicus 2.0
(`sopimport`, `rasterizecurves`, `curlnoise`, `fractalnoise`, `flow_projectnondivergentmultigrid`,
`flow_block_begin`, `flow_block_end`, `distort`, `streakblur`, `heatdistort`, `sdfshape`,
`heighttonormal`, `refractfromheight`, `channelextract`, `bright`, `rop_image`) and Sparse 3D Pyro
(`pyrosolver`, `volumerasterizeattributes`, `volumewrangle`) to bake 6 high-craft wuxia battle VFX
asset sets (12 RGBA8 PNGs + `battle_vfx_manifest.json`, total VRAM = 10.25 MiB <= 12.0 MiB):

  1. `blade_slash_ink_flow.png` (1024x512) + `blade_slash_flow_uv.png` (512x256)
  2. `evade_wind_shear_atlas.png` (512x512 4x4) + `evade_wind_shear_flow.png` (256x256 4x4)
  3. `parry_clash_sparks_atlas.png` (512x512 4x4)
  4. `qi_shockwave_refract.png` (512x512)
  5. `battle_ember_wake_6way.png` (512x512 4x4) + `battle_ember_wake_6way_neg.png` (512x512 4x4) + `battle_ember_wake_flow.png` (256x256 4x4)
  6. `battle_dust_kick_6way.png` (512x512 4x4) + `battle_dust_kick_6way_neg.png` (512x512 4x4) + `battle_dust_kick_flow.png` (256x256 4x4)

Usage:
    python tools/art/bake_battle_vfx_houdini22.py --help
    python tools/art/bake_battle_vfx_houdini22.py --audit
    python tools/art/bake_battle_vfx_houdini22.py --write [--preview-out <png>]
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
from typing import Any

import numpy as np
from PIL import Image, ImageDraw, ImageFont

REPO_ROOT = Path(__file__).resolve().parents[2]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from tools.art.tool_paths import (  # noqa: E402
    build_houdini_safe_env,
    find_houdini_executable,
    houdini_batch_session,
    resolve_temp_dir,
)

DEFAULT_OUT_DIR = REPO_ROOT / "rust" / "assets" / "vfx" / "battle"
MANIFEST_NAME = "battle_vfx_manifest.json"
MAX_VRAM_MIB = 12.0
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


def bake_sparse_pyro_set(hou: Any, key: str) -> tuple[np.ndarray, np.ndarray, np.ndarray, list[str]]:
    spec = PYRO_BATTLE_SPECS[key]
    vw = _build_sparse_pyro_solver(hou, spec)
    grid = int(spec["grid"])
    csz = int(spec["cell_size"])
    fsz = int(spec["flow_cell_size"])
    n_cells = grid * grid
    stride = int(spec["frame_stride"])
    start_f = int(spec["sim_start_frame"])
    dt_step = float(stride) * float(spec["timescale"]) / 24.0

    atlas_pos = np.zeros((grid * csz, grid * csz, 4), dtype=np.uint8)
    atlas_neg = np.zeros((grid * csz, grid * csz, 4), dtype=np.uint8)
    atlas_flow = np.zeros((grid * fsz, grid * fsz, 4), dtype=np.uint8)
    atlas_flow[:, :, 0:2] = 128
    atlas_flow[:, :, 3] = 255

    edge_3d = _spherical_edge_mask(VOL_RES)
    mask_c = _cell_border_mask(csz)
    mask_f = _cell_border_mask(fsz)

    for ci in range(n_cells):
        sim_f = start_f + ci * stride
        hou.setFrame(sim_f)
        prims = {p.attribValue("name"): p for p in vw.geometry().prims()}
        shape = prims["density"].resolution()[::-1]
        d_vol = np.frombuffer(prims["density"].allVoxelsAsString(), dtype=np.float32).reshape(shape)
        t_vol = np.frombuffer(prims["temperature"].allVoxelsAsString(), dtype=np.float32).reshape(shape)
        vx_vol = np.frombuffer(prims["vx"].allVoxelsAsString(), dtype=np.float32).reshape(shape)
        vy_vol = np.frombuffer(prims["vy"].allVoxelsAsString(), dtype=np.float32).reshape(shape)

        prog = ci / float(max(n_cells - 1, 1))
        c_pos, c_neg, c_flow = _raymarch_6way_cell(
            d_vol, t_vol, vx_vol, vy_vol, spec,
            edge_mask_3d=edge_3d,
            mask_c=mask_c,
            mask_f=mask_f,
            frame_progress=prog,
            dt_step=dt_step,
        )
        rr, cc = divmod(ci, grid)
        atlas_pos[rr * csz : (rr + 1) * csz, cc * csz : (cc + 1) * csz] = c_pos
        atlas_neg[rr * csz : (rr + 1) * csz, cc * csz : (cc + 1) * csz] = c_neg
        atlas_flow[rr * fsz : (rr + 1) * fsz, cc * fsz : (cc + 1) * fsz] = c_flow

    nodes = [
        "isooffset",
        "scatter",
        "attribwrangle",
        "volumerasterizeattributes",
        "pyrosolver",
        "volume",
        "volumewrangle",
    ]
    return atlas_pos, atlas_neg, atlas_flow, nodes


# ---------------------------------------------------------------------------
# Annotated 6-Panel Visual Contact Sheet Renderer (1:1 Artistic Inspection)
# ---------------------------------------------------------------------------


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
    e_lit = np.clip(0.45 * ep[:, :, 0:1] + 0.65 * ep[:, :, 1:2] + 0.40 * ep[:, :, 2:3] + 0.25 * en[:, :, 2:3], 0.0, 1.0)
    e_core = en[:, :, 3:4]
    e_smoke = np.array([[[0.18, 0.16, 0.15]]]) * (0.45 + 0.85 * e_lit)
    e_fire = np.array([[[1.0, 0.42, 0.08]]]) * e_core * 1.45 + np.array([[[1.0, 0.92, 0.55]]]) * np.power(e_core, 2.2) * 1.4
    e_a = ep[:, :, 3:4]
    e_rgb = np.clip(bg_dark * (1.0 - e_a) + (e_smoke + e_fire) * e_a, 0.0, 1.0)
    im_em = Image.fromarray(_to_u8(e_rgb)).resize((430, 430), Image.Resampling.LANCZOS)
    im_ef = Image.fromarray(_to_u8(ef[:, :, :3])).resize((145, 145), Image.Resampling.LANCZOS)

    # 6. Battle Dust Kick 6-Way (Sunlit stone-dust relit composite + flow)
    dp = _load("battle_dust_kick_6way.png")
    dn = _load("battle_dust_kick_6way_neg.png")
    df = _load("battle_dust_kick_flow.png")
    d_lit = np.clip(0.50 * dp[:, :, 0:1] + 0.72 * dp[:, :, 1:2] + 0.35 * dp[:, :, 2:3] + 0.30 * dn[:, :, 2:3], 0.0, 1.0)
    d_a = dp[:, :, 3:4]
    d_col = np.array([[[0.78, 0.72, 0.62]]]) * (0.32 + 0.88 * d_lit) + np.array([[[0.95, 0.88, 0.75]]]) * dn[:, :, 3:4] * 0.25
    d_rgb = np.clip(bg_dark * (1.0 - d_a) + d_col * d_a, 0.0, 1.0)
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


# ---------------------------------------------------------------------------
# Houdiniless Offline Manifest & Asset Auditor
# ---------------------------------------------------------------------------


def audit_battle_vfx(out_dir: Path) -> list[str]:
    """Verify battle_vfx_manifest.json + all 12 RGBA8 PNGs without requiring Houdini."""
    errors: list[str] = []
    man_path = out_dir / MANIFEST_NAME
    if not man_path.is_file():
        return [f"Missing manifest: {man_path}"]
    man = json.loads(man_path.read_text(encoding="utf-8"))
    if man.get("schema_version") != 1:
        errors.append(f"Unexpected schema_version={man.get('schema_version')}")
    if not str(man.get("houdini_version", "")).startswith("22.0."):
        errors.append(f"Unexpected houdini_version={man.get('houdini_version')}")
    if man.get("license_category") not in ("Indie", "Commercial"):
        errors.append(f"Invalid license_category={man.get('license_category')}")

    assets = man.get("assets", [])
    if len(assets) != 12:
        errors.append(f"Expected 12 battle VFX assets, found {len(assets)}")

    vram_sum = 0
    for item in assets:
        fp = out_dir / item["file"]
        if not fp.is_file():
            errors.append(f"Missing PNG: {item['file']}")
            continue
        raw = fp.read_bytes()
        if len(raw) != item["disk_bytes"]:
            errors.append(f"{item['file']}: disk_bytes={item['disk_bytes']} != {len(raw)}")
        sha = hashlib.sha256(raw).hexdigest()
        if sha != item["sha256"]:
            errors.append(f"{item['file']}: sha256 mismatch")
        with Image.open(fp) as im:
            if im.mode != "RGBA":
                errors.append(f"{item['file']}: mode={im.mode} != RGBA")
            if im.size != (item["width"], item["height"]):
                errors.append(f"{item['file']}: size={im.size} != {(item['width'], item['height'])}")
            arr = np.asarray(im, dtype=np.uint8)
        vram = int(item["width"]) * int(item["height"]) * 4
        if vram != item["vram_bytes"]:
            errors.append(f"{item['file']}: vram_bytes={item['vram_bytes']} != {vram}")
        vram_sum += vram
        # Verify non-constant entropy + normalized [0.0..1.0] channel_stats parity
        f32 = arr.astype(np.float32) / 255.0
        stds_norm = [float(f32[:, :, c].std()) for c in range(4)]
        if max(stds_norm) < 0.005:
            errors.append(f"{item['file']}: constant/blank image (max_std={max(stds_norm):.4f})")
        rep_stats = item.get("channel_stats", {})
        for c_idx, ch in enumerate(("r", "g", "b", "a")):
            rep_std = float(rep_stats.get(ch, {}).get("std", -1.0))
            if abs(rep_std - stds_norm[c_idx]) > 0.002:
                errors.append(
                    f"{item['file']}: channel_stats.{ch}.std={rep_std:.4f} != actual {stds_norm[c_idx]:.4f}"
                )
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

    if vram_sum != man.get("total_vram_bytes"):
        errors.append(f"total_vram_bytes={man.get('total_vram_bytes')} != sum {vram_sum}")
    mib = vram_sum / (1024.0 * 1024.0)
    if mib > MAX_VRAM_MIB:
        errors.append(f"total_vram_mib={mib:.3f} > {MAX_VRAM_MIB} MiB budget")
    return errors


# ---------------------------------------------------------------------------
# Main Orchestrator (Hython Re-Entry + Full Bake)
# ---------------------------------------------------------------------------


def _run_inside_hython(out_dir: Path, preview_out: Path | None) -> int:
    hou = houdini_batch_session()
    t0 = time.perf_counter()
    hver = hou.applicationVersionString()
    lic = str(hou.licenseCategory()).split(".")[-1]
    print(f"[bake_battle_vfx_houdini22] Houdini {hver} ({lic}) -> {out_dir}", flush=True)

    scratch = resolve_temp_dir("jianghu")
    scratch.mkdir(parents=True, exist_ok=True)
    tmp_dir = Path(tempfile.mkdtemp(prefix="w16_battle_vfx_", dir=str(scratch)))
    try:
        entries: list[dict[str, Any]] = []

        def _record(
            asset_id: str,
            set_name: str,
            filename: str,
            u8: np.ndarray,
            *,
            cols: int,
            rows: int,
            flow_scale_cell: float,
            nodes: list[str],
        ) -> None:
            h, w, _ = u8.shape
            disk_bytes, sha = _save_rgba_png(out_dir / filename, u8)
            vram_bytes = int(w) * int(h) * 4
            entries.append({
                "id": asset_id,
                "set": set_name,
                "file": filename,
                "width": int(w),
                "height": int(h),
                "cols": int(cols),
                "rows": int(rows),
                "flow_scale_cell": round(float(flow_scale_cell), 4),
                "vram_bytes": vram_bytes,
                "disk_bytes": disk_bytes,
                "sha256": sha,
                "houdini_nodes": nodes,
                "channel_stats": _channel_stats(u8),
            })
            print(f"  [baked] {filename:32s} {w:4d}x{h:<4d} ({vram_bytes / (1024*1024):.2f} MiB, {disk_bytes // 1024:4d} KiB PNG)", flush=True)

        # Set 1: Blade Slash Ink-Flow
        slash_u8, slash_fl_u8, n1 = bake_set1_blade_slash(hou, tmp_dir)
        _record("blade_slash_ink_flow", "blade_slash", "blade_slash_ink_flow.png", slash_u8, cols=1, rows=1, flow_scale_cell=0.14, nodes=n1)
        _record("blade_slash_flow_uv", "blade_slash", "blade_slash_flow_uv.png", slash_fl_u8, cols=1, rows=1, flow_scale_cell=0.14, nodes=n1)

        # Set 2: Evade Wind-Shear 4x4 Flipbook + Flow
        ev_u8, ev_fl_u8, n2 = bake_set2_evade_wind_shear(hou, tmp_dir)
        _record("evade_wind_shear_atlas", "evade_wind_shear", "evade_wind_shear_atlas.png", ev_u8, cols=4, rows=4, flow_scale_cell=0.15, nodes=n2)
        _record("evade_wind_shear_flow", "evade_wind_shear", "evade_wind_shear_flow.png", ev_fl_u8, cols=4, rows=4, flow_scale_cell=0.15, nodes=n2)

        # Set 3: Parry Clash Sparks 4x4 Flipbook
        sp_u8, n3 = bake_set3_parry_sparks(hou, tmp_dir)
        _record("parry_clash_sparks_atlas", "parry_clash_sparks", "parry_clash_sparks_atlas.png", sp_u8, cols=4, rows=4, flow_scale_cell=0.0, nodes=n3)

        # Set 4: Qi Shockwave Air-Refraction
        sw_u8, n4 = bake_set4_qi_shockwave(hou, tmp_dir)
        _record("qi_shockwave_refract", "qi_shockwave_refract", "qi_shockwave_refract.png", sw_u8, cols=1, rows=1, flow_scale_cell=0.0, nodes=n4)

        # Set 5: Battle Ember Wake 6-Way Sparse 3D Pyro
        ep_u8, en_u8, ef_u8, n5 = bake_sparse_pyro_set(hou, "battle_ember_wake")
        ef_sc = float(PYRO_BATTLE_SPECS["battle_ember_wake"]["flow_scale_cell"])
        _record("battle_ember_wake_6way", "battle_ember_wake", "battle_ember_wake_6way.png", ep_u8, cols=4, rows=4, flow_scale_cell=ef_sc, nodes=n5)
        _record("battle_ember_wake_6way_neg", "battle_ember_wake", "battle_ember_wake_6way_neg.png", en_u8, cols=4, rows=4, flow_scale_cell=ef_sc, nodes=n5)
        _record("battle_ember_wake_flow", "battle_ember_wake", "battle_ember_wake_flow.png", ef_u8, cols=4, rows=4, flow_scale_cell=ef_sc, nodes=n5)

        # Set 6: Battle Dust Kick 6-Way Sparse 3D Pyro
        dp_u8, dn_u8, df_u8, n6 = bake_sparse_pyro_set(hou, "battle_dust_kick")
        df_sc = float(PYRO_BATTLE_SPECS["battle_dust_kick"]["flow_scale_cell"])
        _record("battle_dust_kick_6way", "battle_dust_kick", "battle_dust_kick_6way.png", dp_u8, cols=4, rows=4, flow_scale_cell=df_sc, nodes=n6)
        _record("battle_dust_kick_6way_neg", "battle_dust_kick", "battle_dust_kick_6way_neg.png", dn_u8, cols=4, rows=4, flow_scale_cell=df_sc, nodes=n6)
        _record("battle_dust_kick_flow", "battle_dust_kick", "battle_dust_kick_flow.png", df_u8, cols=4, rows=4, flow_scale_cell=df_sc, nodes=n6)

        total_vram = sum(e["vram_bytes"] for e in entries)
        manifest = {
            "schema_version": 1,
            "houdini_version": hver,
            "license_category": lic,
            "total_vram_bytes": total_vram,
            "total_vram_mib": round(total_vram / (1024.0 * 1024.0), 4),
            "assets": entries,
        }
        man_path = out_dir / MANIFEST_NAME
        man_path.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

        errs = audit_battle_vfx(out_dir)
        if errs:
            raise RuntimeError("Self-audit failed:\n" + "\n".join(errs))

        if preview_out is not None:
            render_contact_sheet(out_dir, preview_out, manifest)

        print(
            f"[bake_battle_vfx_houdini22 DONE] {len(entries)} RGBA8 PNGs | "
            f"VRAM={manifest['total_vram_mib']:.3f} MiB (<= {MAX_VRAM_MIB:.1f} MiB) | "
            f"elapsed={time.perf_counter() - t0:.2f}s",
            flush=True,
        )
        return 0
    finally:
        shutil.rmtree(tmp_dir, ignore_errors=True)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out-dir", type=Path, default=DEFAULT_OUT_DIR, help="Output directory for tracked battle VFX PNGs & manifest")
    parser.add_argument("--write", action="store_true", help="Execute live Houdini 22.0.508 Indie bake into --out-dir")
    parser.add_argument("--audit", action="store_true", help="Verify existing battle_vfx_manifest.json and all 12 PNGs without Houdini")
    parser.add_argument("--preview-out", type=Path, default=None, help="Optional path to render the 6-panel visual contact sheet PNG")
    parser.add_argument("--ocl-device", choices=("GPU", "CPU"), default="GPU", help="OpenCL device for Copernicus 2.0 (GPU recommended when Bevy is idle)")
    parser.add_argument("--max-threads", type=int, default=8, help="HOUDINI_MAXTHREADS worker limit")
    args = parser.parse_args(argv)

    if args.audit and not args.write:
        errs = audit_battle_vfx(args.out_dir)
        if errs:
            print("[battle_vfx_audit FAIL]\n" + "\n".join(f"  - {e}" for e in errs), file=sys.stderr)
            return 1
        man = json.loads((args.out_dir / MANIFEST_NAME).read_text(encoding="utf-8"))
        print(
            f"[battle_vfx_audit PASS] {len(man['assets'])}/12 PNGs verified | "
            f"Houdini {man['houdini_version']} ({man['license_category']}) | "
            f"VRAM={man['total_vram_mib']:.3f} MiB <= {MAX_VRAM_MIB:.1f} MiB"
        )
        if args.preview_out is not None:
            render_contact_sheet(args.out_dir, args.preview_out, man)
        return 0

    if not args.write:
        parser.print_help()
        return 0

    if "hou" in sys.modules or Path(sys.executable).stem.lower() == "hython":
        return _run_inside_hython(args.out_dir.resolve(), args.preview_out.resolve() if args.preview_out else None)

    hython = find_houdini_executable("hython")
    if hython is None:
        print("ERROR: Houdini hython executable not found (set JIANGHU_HYTHON or install Houdini 22).", file=sys.stderr)
        return 2
    env = build_houdini_safe_env(ocl_device=args.ocl_device, max_threads=args.max_threads)
    cmd = [
        str(hython),
        str(Path(__file__).resolve()),
        "--write",
        "--out-dir",
        str(args.out_dir.resolve()),
        "--ocl-device",
        args.ocl_device,
        "--max-threads",
        str(args.max_threads),
    ]
    if args.preview_out is not None:
        cmd.extend(["--preview-out", str(args.preview_out.resolve())])
    return subprocess.run(cmd, env=env, check=False).returncode


if __name__ == "__main__":
    raise SystemExit(main())
