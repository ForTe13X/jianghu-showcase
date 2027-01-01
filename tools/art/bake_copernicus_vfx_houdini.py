#!/usr/bin/env python3
"""Houdini 22.0.508 Copernicus (`copnet`) Procedural VFX Texture Baker (`tools/art/bake_copernicus_vfx_houdini.py`).

Uses genuine SideFX Houdini 22.0.508 Indie Copernicus (`copnet` / COPs 2.0) nodes
(`worleynoise`, `curlnoise`, `fractalnoise`, `bubblenoise`, `distort`, `streakblur`,
`heighttonormal`, `file`, `channelextract`, `rop_image`) strictly read-only from
Houdini's install root, routing 100% of temp/pref/stage writes strictly onto `E:\\tmp\\jianghu\\`
with `HOUDINI_OCL_DEVICETYPE=CPU` and `HOUDINI_MAXTHREADS=8` (zero RTX 4090 contention!).

Synthesizes all 5 core procedural combat VFX textures (`512x512` POT RGBA8 linear,
zero Apprentice watermarks, exact 1:1 `wuxia_masked_wpo.wesl` & `wuxia_pom_decal.wesl` contracts):
  1. `water_slash_flow.png`   — U-seamless fluid-advected Jiangnan wave flow, foam tendrils & ink-water blade mask
  2. `water_caustics.png`     — U&V-seamless curl-warped dual-octave Worley chromatic refractive caustics
  3. `fissure_pom_height.png` — 12-step POM basalt fracture crater height (`R`), magma crack (`G`), scorch (`B`), radial mask (`A`)
  4. `fissure_pom_normal.png` — Copernicus `heighttonormal` OpenGL (+X right, +Y up, +Z out) unit tangent normal map
  5. `wet_blood_decal.png`    — Organic arterial splatter pool, whip streaks, droplets & glossy liquid meniscus (`G`)

Defaults strictly to staging directory `E:\\tmp\\jianghu\\houdini22_stage\\pbr\\vfx` (never touches `rust/assets/` unless explicitly passed `--out-dir`).

Usage:
    python tools/art/bake_copernicus_vfx_houdini.py
    "D:\\Program Files\\Side Effects Software\\Houdini 22.0.508\\bin\\hython.exe" tools/art/bake_copernicus_vfx_houdini.py
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from typing import Any

import numpy as np
from PIL import Image, ImageDraw

REPO_ROOT = Path(__file__).resolve().parents[2]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from tools.art.tool_paths import (
    build_houdini_safe_env, find_houdini_executable, houdini_batch_session, houdini_scratch_dir, resolve_temp_dir,
)

DEFAULT_STAGE_ROOT = resolve_temp_dir("jianghu") / "houdini22_stage"
DEFAULT_OUT_DIR = DEFAULT_STAGE_ROOT / "pbr" / "vfx"
DEFAULT_PREVIEW_DIR = DEFAULT_STAGE_ROOT / "previews"
DEFAULT_TMP_DIR = resolve_temp_dir("jianghu") / "houdini_tmp"
LEGACY_VFX_DIR = REPO_ROOT / "rust" / "assets" / "pbr" / "vfx"

TEX_SIZE = 512


def _to_u8(arr: np.ndarray) -> np.ndarray:
    return np.clip(np.rint(np.clip(arr, 0.0, 1.0) * 255.0), 0, 255).astype(np.uint8)


def _smoothstep(edge0: float | np.ndarray, edge1: float | np.ndarray, x: np.ndarray) -> np.ndarray:
    t = np.clip((x - edge0) / np.maximum(edge1 - edge0, 1e-6), 0.0, 1.0)
    return (t * t * (3.0 - 2.0 * t)).astype(np.float32)


def _norm01(arr: np.ndarray, lo_pct: float = 1.0, hi_pct: float = 99.0) -> np.ndarray:
    lo = float(np.percentile(arr, lo_pct))
    hi = float(np.percentile(arr, hi_pct))
    return np.clip((arr - lo) / max(hi - lo, 1e-5), 0.0, 1.0).astype(np.float32)


def _load_cop_png_f32(path: Path) -> np.ndarray:
    with Image.open(path) as im:
        arr = np.asarray(im, dtype=np.float32)
    if arr.max() > 255.5:
        arr /= 65535.0
    else:
        arr /= 255.0
    return np.clip(arr, 0.0, 1.0).astype(np.float32)


def _render_cop_node(
    copnet: Any,
    src_node: Any,
    out_idx: int,
    out_path: Path,
    *,
    size: int = TEX_SIZE,
    border: str = "wrap",
) -> np.ndarray:
    """Cook a Houdini 22 Copernicus node strictly in raw linear precision via `rop_image`."""
    if out_path.exists():
        raise FileExistsError(out_path)
    rop = copnet.createNode("rop_image")
    try:
        rop.setInput(0, src_node, out_idx)
        rop.parm("setres").set(1)
        rop.parm("res1").set(size)
        rop.parm("res2").set(size)
        rop.parm("setborder").set(1)
        rop.parm("border").set(border)
        rop.parm("colorconversion").set("raw")
        out_path.parent.mkdir(parents=True, exist_ok=True)
        rop.parm("copoutput").set(out_path.as_posix())
        rop.parm("execute").pressButton()
        if errors := rop.errors():
            raise RuntimeError(f"Copernicus could not render {out_path.name}. {' '.join(errors)}")
    finally:
        rop.destroy()
    return _load_cop_png_f32(out_path)


def _mono(arr: np.ndarray) -> np.ndarray:
    return arr[:, :, 0] if arr.ndim == 3 else arr


def _cook_copernicus_height_to_normal(
    copnet: Any,
    height_f32: np.ndarray,
    tmp_dir: Path,
    *,
    scale: float = 3.2,
    border: str = "clamp",
) -> np.ndarray:
    """Run an exact sculpted 16-bit height map through Houdini 22 Copernicus `heighttonormal`."""
    h16_path = tmp_dir / "_cop_height_in.png"
    h16 = np.clip(np.rint(np.clip(height_f32, 0.0, 1.0) * 65535.0), 0, 65535).astype(np.uint16)
    Image.fromarray(h16).save(h16_path, format="PNG")

    fnode = copnet.createNode("file", "height_file_in")
    fnode.parm("filename").set(h16_path.as_posix())
    fnode.parm("border").set(border)
    fnode.parm("reload").pressButton()
    fnode.parm("addaovs").pressButton()
    fnode.cook(force=True)

    # Extract mono channel from file COP (if file outputs RGBA/C, extract R; fallback to mono)
    outs = fnode.outputNames()
    if outs:
        ch = copnet.createNode("channelextract", "height_r")
        ch.setInput(0, fnode, 0)
        h_in = ch
        h_idx = 0
    else:
        raise RuntimeError("Copernicus file COP failed to expose AOV output after addaovs()")

    h2n = copnet.createNode("heighttonormal", "cop_h2n")
    h2n.setInput(0, h_in, h_idx)
    h2n.parm("normaltype").set("offset")
    h2n.parm("scale").set(scale)
    h2n.parm("kernel").set(1)
    h2n.parm("readoutside").set(1)

    nrm_path = tmp_dir / "_cop_normal_out.png"
    nrm = _render_cop_node(copnet, h2n, 0, nrm_path, size=height_f32.shape[0], border=border)
    h2n.destroy()
    h_in.destroy()
    fnode.destroy()

    # Enforce strict unit-length OpenGL (+X right, +Y up, +Z out) precision
    v = nrm[:, :, :3] * 2.0 - 1.0
    v[:, :, 2] = np.maximum(v[:, :, 2], 0.05)
    v /= np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-6)
    return (v * 0.5 + 0.5).astype(np.float32)


# ---------------------------------------------------------------------------
# 1. `water_slash_flow.png` — Copernicus Fluid-Advected Jiangnan Water Blade
# ---------------------------------------------------------------------------

def bake_water_slash_flow_copernicus(copnet: Any, tmp_dir: Path) -> np.ndarray:
    """U-seamless fluid-advected silk-ribbon wave crests, lacy whitewater tendrils & carved ink-water blade mask."""
    # Seamless Copernicus curl velocity field (canvas [-1,1] => tilesize=2.0)
    curl_big = copnet.createNode("curlnoise", "ws_curl_big")
    curl_big.parm("istiled").set(1)
    curl_big.parm("tilesizex").set(2.0)
    curl_big.parm("tilesizey").set(2.0)
    curl_big.parm("elementsize").set(2.0 / 3.0)
    curl_big.parm("elementscalex").set(2.4)
    curl_big.parm("elementscaley").set(0.42)
    curl_big.parm("maxoctaves").set(4)
    curl_big.parm("roughness").set(0.50)
    curl_big.parm("amplitude").set(0.32)

    curl_fine = copnet.createNode("curlnoise", "ws_curl_fine")
    curl_fine.parm("istiled").set(1)
    curl_fine.parm("tilesizex").set(2.0)
    curl_fine.parm("tilesizey").set(2.0)
    curl_fine.parm("elementsize").set(2.0 / 7.0)
    curl_fine.parm("elementscalex").set(3.0)
    curl_fine.parm("elementscaley").set(0.35)
    curl_fine.parm("maxoctaves").set(3)
    curl_fine.parm("roughness").set(0.48)
    curl_fine.parm("amplitude").set(0.16)

    # Long horizontal flowing silk-water currents (strongly anisotropic along +U, Ma Yuan Shui Tu aesthetic!)
    frac_ribbon = copnet.createNode("fractalnoise", "ws_frac_ribbon")
    frac_ribbon.parm("noisetype").set("perlin")
    frac_ribbon.parm("dotiled").set(1)
    frac_ribbon.parm("tilesizex").set(2.0)
    frac_ribbon.parm("tilesizey").set(2.0)
    frac_ribbon.parm("elementsize").set(2.0 / 6.0)
    frac_ribbon.parm("elementscalex").set(6.0)
    frac_ribbon.parm("elementscaley").set(0.14)
    frac_ribbon.parm("amp").set(0.95)
    frac_ribbon.parm("center").set(0.5)

    dist1 = copnet.createNode("distort", "ws_dist1")
    dist1.setInput(0, frac_ribbon, 0)
    dist1.setInput(1, curl_big, 0)
    dist1.parm("border").set("wrap")
    dist1.parm("scale").set(0.11)

    dist2 = copnet.createNode("distort", "ws_dist2")
    dist2.setInput(0, dist1, 0)
    dist2.setInput(1, curl_fine, 0)
    dist2.parm("border").set("wrap")
    dist2.parm("scale").set(0.045)

    streak = copnet.createNode("streakblur", "ws_streak")
    streak.setInput(0, dist2, 0)
    if streak.parm("size") is not None:
        streak.parm("size").set(0.12)
    if streak.parm("angle") is not None:
        streak.parm("angle").set(0.0)

    # Fine calligraphic reflection strands (alligator stretched strongly along +U)
    frac_rib = copnet.createNode("fractalnoise", "ws_frac_rib")
    frac_rib.parm("noisetype").set("alligator")
    frac_rib.parm("dotiled").set(1)
    frac_rib.parm("tilesizex").set(2.0)
    frac_rib.parm("tilesizey").set(2.0)
    frac_rib.parm("elementsize").set(2.0 / 9.0)
    frac_rib.parm("elementscalex").set(7.0)
    frac_rib.parm("elementscaley").set(0.16)
    frac_rib.parm("offx").set(0.41)
    frac_rib.parm("offy").set(0.19)

    dist_rib = copnet.createNode("distort", "ws_dist_rib")
    dist_rib.setInput(0, frac_rib, 0)
    dist_rib.setInput(1, curl_big, 0)
    dist_rib.parm("border").set("wrap")
    dist_rib.parm("scale").set(0.095)

    streak_rib = copnet.createNode("streakblur", "ws_streak_rib")
    streak_rib.setInput(0, dist_rib, 0)
    if streak_rib.parm("size") is not None:
        streak_rib.parm("size").set(0.095)
    if streak_rib.parm("angle") is not None:
        streak_rib.parm("angle").set(0.0)

    # Render Copernicus fields
    flow_base = _norm01(_mono(_render_cop_node(copnet, streak, 0, tmp_dir / "_ws_flow.png")), 4.0, 96.0)
    rib_field = _norm01(_mono(_render_cop_node(copnet, streak_rib, 0, tmp_dir / "_ws_rib.png")), 5.0, 95.0)
    curl_raw = _render_cop_node(copnet, curl_big, 0, tmp_dir / "_ws_curl.png")
    curl_x = _norm01(curl_raw[:, :, 0])
    curl_y = _norm01(curl_raw[:, :, 1])

    # Sculpt crisp Jiangnan ink-water blade crescent silhouette (strictly U-periodic!)
    yy, xx = np.mgrid[0:TEX_SIZE, 0:TEX_SIZE].astype(np.float32)
    u = xx / float(TEX_SIZE)
    v = yy / float(TEX_SIZE)  # 0 = leading cutting crest, 1 = trailing wake

    # Sweeping Ma Yuan ink-water harmonic wave ribbons warped smoothly by Copernicus flow
    theta = u * math.tau
    v_phase = v + (curl_y - 0.5) * 0.055 + (flow_base - 0.5) * 0.065 + 0.025 * np.sin(theta * 2.0 + 0.5) + 0.012 * np.sin(theta * 5.0 - 0.8)
    crest_wave = 0.16 + 0.032 * np.sin(theta * 2.0 + 0.4) + 0.016 * np.sin(theta * 4.0 - 0.8) + (flow_base - 0.5) * 0.065
    trough_wave = 0.82 + 0.038 * np.sin(theta * 3.0 - 0.5) + (rib_field - 0.5) * 0.085

    # Continuous sweeping silk-water striations (multiple sleek horizontal currents!)
    silk_harm = 0.5 + 0.5 * np.sin((v_phase * 5.5 + 0.45 * flow_base) * math.tau + 0.7 * np.sin(theta * 2.0))
    silk_harm = np.power(np.clip(silk_harm, 0.0, 1.0), 1.35)
    ridged_flow = np.power(np.clip(1.0 - np.abs(flow_base * 2.0 - 1.0), 0.0, 1.0), 1.45)
    ridged_rib = np.power(np.clip(1.0 - np.abs(rib_field * 2.0 - 1.0), 0.0, 1.0), 1.75)
    silk_strands = np.clip(0.45 * silk_harm + 0.32 * ridged_flow + 0.35 * ridged_rib, 0.0, 1.0)

    # Leading-edge liquid blade body transitioning gracefully into sweeping translucent wake ribbons!
    v_norm = np.clip((v - crest_wave) / np.maximum(trough_wave - crest_wave, 0.08), 0.0, 1.0)
    lead_core = _smoothstep(crest_wave - 0.014, crest_wave + 0.024, v) * (1.0 - _smoothstep(0.14, 0.62, v_norm))
    body_env = _smoothstep(crest_wave - 0.018, crest_wave + 0.026, v) * (1.0 - _smoothstep(trough_wave - 0.14, trough_wave + 0.025, v))
    carved_body = body_env * np.clip(0.18 + 0.92 * _smoothstep(0.22, 0.82, silk_strands * 0.85 + lead_core * 0.55), 0.0, 1.0)
    # Soft gradient taper toward trailing wake so internal translucent currents shimmer instead of hard binary cutouts!
    carved_body *= (1.0 - 0.52 * np.power(v_norm, 1.35)) + 0.52 * np.power(v_norm, 1.35) * _smoothstep(0.38, 0.84, silk_strands)

    # Fine leading spray wisps & trailing ink-water threads
    whip_band = np.exp(-((v_phase - 0.82) / 0.07) ** 2).astype(np.float32) * _smoothstep(0.50, 0.88, silk_strands)
    spray_tips = np.exp(-((v_phase - 0.13) / 0.04) ** 2).astype(np.float32) * _smoothstep(0.58, 0.90, ridged_flow * 0.6 + curl_x * 0.4)

    alpha = np.clip(carved_body + 0.55 * whip_band + 0.55 * spray_tips, 0.0, 1.0)
    alpha *= _smoothstep(0.025, 0.065, v) * (1.0 - _smoothstep(0.91, 0.965, v))
    alpha = _smoothstep(0.05, 0.94, alpha)

    # R: deep flowing water height & current energy
    ch_r = np.clip(0.14 + 0.44 * flow_base + 0.42 * silk_strands, 0.0, 1.0)
    # G: delicate sweeping whitewater foam ribbons along leading crest & curling current spines
    crest_ridge = np.exp(-((v_norm - 0.09) / 0.09) ** 2).astype(np.float32)
    foam_ribbons = np.power(silk_strands, 2.4) * (0.45 + 0.55 * (1.0 - v_norm))
    ch_g = np.clip((crest_ridge * (0.30 + 0.70 * silk_strands) + foam_ribbons * 0.72) * _smoothstep(0.10, 0.55, alpha), 0.0, 1.0)
    ch_g = _smoothstep(0.22, 0.88, ch_g)
    # B: sleek specular reflection ribs following the sweeping horizontal wave currents
    ch_b = np.clip((0.50 * silk_harm + 0.30 * ridged_rib + 0.25 * ridged_flow) * (0.30 + 0.70 * alpha), 0.0, 1.0)

    out = np.stack([ch_r, ch_g, ch_b, alpha], axis=-1)
    return _to_u8(out)


# ---------------------------------------------------------------------------
# 2. `water_caustics.png` — U&V-Seamless Copernicus Worley Chromatic Caustics
# ---------------------------------------------------------------------------

def bake_water_caustics_copernicus(copnet: Any, tmp_dir: Path) -> np.ndarray:
    """Dual-octave fluid-warped Copernicus Worley (F2 - F1) refractive caustics with RGB chromatic dispersion."""
    curl = copnet.createNode("curlnoise", "wc_curl")
    curl.parm("istiled").set(1)
    curl.parm("tilesizex").set(2.0)
    curl.parm("tilesizey").set(2.0)
    curl.parm("elementsize").set(2.0 / 3.0)
    curl.parm("maxoctaves").set(3)
    curl.parm("roughness").set(0.50)
    curl.parm("amplitude").set(0.26)

    w1 = copnet.createNode("worleynoise", "wc_w1")
    w1.parm("dotiled").set(1)
    w1.parm("tilesizex").set(2.0)
    w1.parm("tilesizey").set(2.0)
    w1.parm("elementsize").set(2.0 / 6.0)
    w1.parm("jitter").set(0.88)

    w2 = copnet.createNode("worleynoise", "wc_w2")
    w2.parm("dotiled").set(1)
    w2.parm("tilesizex").set(2.0)
    w2.parm("tilesizey").set(2.0)
    w2.parm("elementsize").set(2.0 / 11.0)
    w2.parm("jitter").set(0.92)
    w2.parm("offx").set(0.37)
    w2.parm("offy").set(0.61)

    # Warp dist1 & dist2 identically through Copernicus `distort` so exact F2 - F1 = 0 on refractive ridges!
    def _warped_f2_minus_f1(wnode: Any, tag: str, scale: float) -> np.ndarray:
        dd1 = copnet.createNode("distort", f"wc_{tag}_d1")
        dd1.setInput(0, wnode, 0)  # dist1
        dd1.setInput(1, curl, 0)
        dd1.parm("border").set("wrap")
        dd1.parm("scale").set(scale)

        dd2 = copnet.createNode("distort", f"wc_{tag}_d2")
        dd2.setInput(0, wnode, 1)  # dist2
        dd2.setInput(1, curl, 0)
        dd2.parm("border").set("wrap")
        dd2.parm("scale").set(scale)

        f1 = _mono(_render_cop_node(copnet, dd1, 0, tmp_dir / f"_wc_{tag}_f1.png"))
        f2 = _mono(_render_cop_node(copnet, dd2, 0, tmp_dir / f"_wc_{tag}_f2.png"))
        return np.maximum(f2 - f1, 0.0)

    e1 = _warped_f2_minus_f1(w1, "o1", 0.14)
    e2 = _warped_f2_minus_f1(w2, "o2", 0.10)

    # Razor-crisp bright focusing filaments where F2 - F1 -> 0 on deep black water pools!
    c1 = np.exp(-np.power(e1 / 0.068, 1.55)).astype(np.float32)
    c2 = np.exp(-np.power(e2 / 0.056, 1.65)).astype(np.float32)
    caustic = np.clip(c1 * 0.80 + c2 * 0.42 + (c1 * c2) * 1.15, 0.0, 1.0)
    # Soft underwater refraction bloom around intense nodes (strictly periodic roll)
    halo = (
        np.roll(caustic, 2, axis=0) + np.roll(caustic, -2, axis=0)
        + np.roll(caustic, 2, axis=1) + np.roll(caustic, -2, axis=1)
    ) * 0.25
    scalar = np.clip(np.power(caustic, 1.18) * 0.94 + halo * 0.22, 0.0, 1.0)

    # Physical RGB refractive dispersion (strictly periodic!)
    ch_r = np.roll(np.roll(scalar, -2, axis=1), 1, axis=0)
    ch_g = scalar
    ch_b = np.roll(np.roll(scalar, 2, axis=1), -1, axis=0)
    ch_a = np.clip(np.maximum(np.maximum(ch_r, ch_g), ch_b), 0.0, 1.0)

    return _to_u8(np.stack([ch_r, ch_g, ch_b, ch_a], axis=-1))


# ---------------------------------------------------------------------------
# 3 & 4. `fissure_pom_height.png` & `fissure_pom_normal.png`
# ---------------------------------------------------------------------------

def bake_fissure_pom_copernicus(copnet: Any, tmp_dir: Path) -> tuple[np.ndarray, np.ndarray]:
    """Copernicus Worley+Alligator chiseled Song basalt chasm + `heighttonormal` OpenGL tangent normal map."""
    w_slab = copnet.createNode("worleynoise", "fp_slab")
    w_slab.parm("dotiled").set(1)
    w_slab.parm("tilesizex").set(2.0)
    w_slab.parm("tilesizey").set(2.0)
    w_slab.parm("elementsize").set(2.0 / 7.0)
    w_slab.parm("jitter").set(0.92)

    f_rock = copnet.createNode("fractalnoise", "fp_rock")
    f_rock.parm("noisetype").set("alligator")
    f_rock.parm("dotiled").set(1)
    f_rock.parm("tilesizex").set(2.0)
    f_rock.parm("tilesizey").set(2.0)
    f_rock.parm("elementsize").set(2.0 / 12.0)

    curl = copnet.createNode("curlnoise", "fp_curl")
    curl.parm("istiled").set(1)
    curl.parm("tilesizex").set(2.0)
    curl.parm("tilesizey").set(2.0)
    curl.parm("elementsize").set(2.0 / 4.0)
    curl.parm("maxoctaves").set(4)
    curl.parm("roughness").set(0.60)
    curl.parm("amplitude").set(0.32)

    # Exact F2 - F1 for fractured basalt flagstone joints!
    sf1 = _mono(_render_cop_node(copnet, w_slab, 0, tmp_dir / "_fp_sf1.png"))
    sf2 = _mono(_render_cop_node(copnet, w_slab, 1, tmp_dir / "_fp_sf2.png"))
    slab_edge = np.maximum(sf2 - sf1, 0.0)
    slab_id = _mono(_render_cop_node(copnet, w_slab, 4, tmp_dir / "_fp_sid.png"))
    rock_grain = _norm01(_mono(_render_cop_node(copnet, f_rock, 0, tmp_dir / "_fp_rock.png")))
    curl_rgb = _render_cop_node(copnet, curl, 0, tmp_dir / "_fp_curl.png")
    warp_x = (curl_rgb[:, :, 0] - 0.5) * 0.24
    warp_y = (curl_rgb[:, :, 1] - 0.5) * 0.24

    # Sculpt jagged tectonic lightning-like sword-qi cracks radiating from sharp shattered nexus
    yy, xx = np.mgrid[0:TEX_SIZE, 0:TEX_SIZE].astype(np.float32)
    nx = (xx / float(TEX_SIZE)) * 2.0 - 1.0
    ny = (yy / float(TEX_SIZE)) * 2.0 - 1.0
    wx = nx + warp_x
    wy = ny + warp_y
    r = np.hypot(wx, wy)
    r_clean = np.hypot(nx, ny)
    ang = np.arctan2(wy, wx)

    # 8 sharp tapered radial fissures with organic meandering & jagged width modulation
    branch_specs = [
        (0.24, 0.80, 0.026, 1.00),
        (3.38, 0.78, 0.025, 0.98),
        (1.26, 0.72, 0.021, 0.88),
        (2.36, 0.64, 0.018, 0.78),
        (-0.82, 0.74, 0.022, 0.90),
        (-1.86, 0.66, 0.019, 0.80),
        (-2.62, 0.56, 0.015, 0.68),
        (0.76, 0.52, 0.014, 0.64),
    ]
    crack_depth = np.zeros_like(r)
    for b_ang, b_len, b_width, b_str in branch_specs:
        # Sharp polygonal zig-zag perturbation along radius
        zig = 0.095 * np.sin(r * 19.0 + b_ang * 3.7) * np.clip(r * 2.5, 0.0, 1.0)
        da = np.arctan2(np.sin(ang - b_ang + zig), np.cos(ang - b_ang + zig))
        perp = np.abs(da) * np.maximum(r, 0.03)
        taper = np.clip(1.0 - r / b_len, 0.0, 1.0)
        w_eff = b_width * (0.14 + 0.86 * np.power(taper, 0.85))
        c_val = b_str * (1.0 - _smoothstep(w_eff * 0.20, w_eff * 1.45, perp)) * _smoothstep(0.0, 0.14, taper)
        crack_depth = np.maximum(crack_depth, c_val)

    # Tight jagged central impact star-nexus (NOT a big flat round circle!)
    center_pit = (1.0 - _smoothstep(0.03, 0.125, r)) * 0.95
    # Crisp secondary fractured basalt slab joints radiating around impact!
    worley_joints = np.exp(-np.power(slab_edge / 0.042, 1.6)).astype(np.float32) * (1.0 - _smoothstep(0.24, 0.74, r_clean)) * 0.54

    total_carve = np.clip(np.maximum(np.maximum(center_pit, crack_depth), worley_joints), 0.0, 1.0)

    # Subtle tilted basalt slab offsets (each Worley cell settles slightly differently!) + raised crack lips
    slab_tilt = (slab_id - 0.5) * 0.055 * (1.0 - _smoothstep(0.28, 0.76, r_clean))
    rim_heave = np.exp(-((total_carve - 0.18) / 0.12) ** 2) * 0.075 * (1.0 - _smoothstep(0.45, 0.86, r_clean))
    micro_grain = (rock_grain - 0.5) * 0.028 * (1.0 - _smoothstep(0.55, 0.90, r_clean))

    height = np.clip(0.92 + slab_tilt + rim_heave + micro_grain - total_carve * 0.94, 0.0, 1.0).astype(np.float32)
    radial_fade = 1.0 - _smoothstep(0.60, 0.92, r_clean)
    height = height * radial_fade + 0.92 * (1.0 - radial_fade)

    # G: Razor-sharp incandescent molten qi crack strictly in deepest chasm core & roots
    ember = np.clip(
        np.power(np.clip(1.0 - height / 0.48, 0.0, 1.0), 1.45)
        * (0.65 + 0.35 * rock_grain)
        * (1.0 - _smoothstep(0.45, 0.80, r_clean)),
        0.0,
        1.0,
    )
    # B: Localized blast scorch soot hugging cracks & shattered core
    scorch = np.clip(
        ((1.0 - _smoothstep(0.10, 0.64, r)) * 0.58 + total_carve * 0.68)
        * (0.60 + 0.40 * rock_grain)
        * radial_fade,
        0.0,
        1.0,
    )
    # A: Clean organic decal mask fading cleanly to 0 before quad edge
    decal_alpha = np.clip(
        np.maximum(total_carve * 1.35, scorch * 0.95) * (1.0 - _smoothstep(0.64, 0.92, r_clean)),
        0.0,
        1.0,
    )
    decal_alpha = _smoothstep(0.05, 0.62, decal_alpha)

    # Feed exact sculpted basalt height straight through Houdini 22 Copernicus `heighttonormal`!
    nrm_rgb = _cook_copernicus_height_to_normal(copnet, height, tmp_dir, scale=1.85, border="clamp")

    h_rgba = _to_u8(np.stack([height, ember, scorch, decal_alpha], axis=-1))
    n_rgba = _to_u8(np.concatenate([nrm_rgb, np.ones((TEX_SIZE, TEX_SIZE, 1), dtype=np.float32)], axis=-1))
    return h_rgba, n_rgba


# ---------------------------------------------------------------------------
# 5. `wet_blood_decal.png` — Copernicus Organic Arterial Splatter & Meniscus
# ---------------------------------------------------------------------------

def bake_wet_blood_decal_copernicus(copnet: Any, tmp_dir: Path) -> np.ndarray:
    """Organic arterial splatter pool, tapered whip streaks, irregular droplets & glossy liquid meniscus."""
    curl = copnet.createNode("curlnoise", "wb_curl")
    curl.parm("istiled").set(1)
    curl.parm("tilesizex").set(2.0)
    curl.parm("tilesizey").set(2.0)
    curl.parm("elementsize").set(2.0 / 3.0)
    curl.parm("maxoctaves").set(4)
    curl.parm("roughness").set(0.55)
    curl.parm("amplitude").set(0.34)

    f_rip = copnet.createNode("fractalnoise", "wb_rip")
    f_rip.parm("noisetype").set("perlin")
    f_rip.parm("dotiled").set(1)
    f_rip.parm("tilesizex").set(2.0)
    f_rip.parm("tilesizey").set(2.0)
    f_rip.parm("elementsize").set(2.0 / 14.0)

    f_clump = copnet.createNode("fractalnoise", "wb_clump")
    f_clump.parm("noisetype").set("alligator")
    f_clump.parm("dotiled").set(1)
    f_clump.parm("tilesizex").set(2.0)
    f_clump.parm("tilesizey").set(2.0)
    f_clump.parm("elementsize").set(2.0 / 5.0)
    f_clump.parm("offx").set(0.23)
    f_clump.parm("offy").set(0.67)

    curl_rgb = _render_cop_node(copnet, curl, 0, tmp_dir / "_wb_curl.png")
    ripple = _norm01(_mono(_render_cop_node(copnet, f_rip, 0, tmp_dir / "_wb_rip.png")))
    clump = _norm01(_mono(_render_cop_node(copnet, f_clump, 0, tmp_dir / "_wb_clump.png")))

    yy, xx = np.mgrid[0:TEX_SIZE, 0:TEX_SIZE].astype(np.float32)
    nx = (xx / float(TEX_SIZE)) * 2.0 - 1.0
    ny = (yy / float(TEX_SIZE)) * 2.0 - 1.0
    wx = nx + (curl_rgb[:, :, 0] - 0.5) * 0.20
    wy = ny + (curl_rgb[:, :, 1] - 0.5) * 0.20
    r = np.hypot(wx, wy)
    r_clean = np.hypot(nx, ny)
    ang = np.arctan2(wy, wx)

    # Organic asymmetric multi-lobe impact pool (leaving breathing gaps!)
    lobes = [
        (-0.07, -0.05, 0.30, 0.23, 0.42),
        (0.15, 0.10, 0.21, 0.15, -0.55),
        (-0.19, 0.16, 0.16, 0.11, 0.78),
        (0.05, -0.21, 0.14, 0.10, -0.25),
    ]
    pool = np.zeros_like(r)
    for cx, cy, rx, ry, rot in lobes:
        dx = wx - cx
        dy = wy - cy
        ca, sa = math.cos(rot), math.sin(rot)
        ex = (dx * ca + dy * sa) / rx
        ey = (-dx * sa + dy * ca) / ry
        d = np.hypot(ex, ey)
        pool = np.maximum(pool, 1.0 - _smoothstep(0.62, 1.00, d))

    # High-velocity tapered sword-whip arterial spray streaks + elongated teardrop beads along exact trajectories!
    streaks = np.zeros_like(r)
    droplets = np.zeros_like(r)
    rng = np.random.default_rng(2026122709)
    # Biased directional spray fan (feels like an actual slashing sword strike rather than uniform radial!)
    for i in range(22):
        # Primary diagonal slash fan + secondary counter-spatter
        if i < 14:
            s_ang = float(rng.normal(0.55 if i % 2 == 0 else -2.55, 0.58))
        else:
            s_ang = float(rng.uniform(-math.pi, math.pi))
        s_len = float(rng.uniform(0.36, 0.86))
        s_w = float(rng.uniform(0.008, 0.024))
        da = np.arctan2(np.sin(ang - s_ang), np.cos(ang - s_ang))
        perp = np.abs(da) * np.maximum(r, 0.05)
        along = r / s_len
        # Smooth pinch neck tapering to fine tip + slight surface-tension swell
        neck_w = s_w * (0.28 + 0.82 * np.maximum(0.0, 1.0 - along * 1.15) + 0.35 * np.exp(-((along - 0.90) / 0.08) ** 2))
        s_mask = (1.0 - _smoothstep(neck_w * 0.45, neck_w * 1.05, perp)) * _smoothstep(0.12, 0.24, r) * (1.0 - _smoothstep(s_len * 0.92, s_len * 1.02, r))
        streaks = np.maximum(streaks, s_mask)

        # Spawn 1–3 elongated teardrop satellite droplets flying past the streak tip!
        n_drops = int(rng.integers(1, 4))
        for _ in range(n_drops):
            d_r = min(0.90, s_len + float(rng.uniform(0.03, 0.24)))
            d_a = s_ang + float(rng.normal(0.0, 0.14))
            dx0 = d_r * math.cos(d_a)
            dy0 = d_r * math.sin(d_a)
            # Elongated along flight direction!
            ddx = nx - dx0
            ddy = ny - dy0
            ca, sa = math.cos(d_a), math.sin(d_a)
            el_a = float(rng.uniform(0.012, 0.034)) * (1.15 - 0.55 * d_r)
            el_b = el_a * float(rng.uniform(0.45, 0.72))
            u_loc = (ddx * ca + ddy * sa) / max(el_a, 1e-4)
            v_loc = (-ddx * sa + ddy * ca) / max(el_b, 1e-4)
            dd = np.hypot(u_loc, v_loc)
            droplets = np.maximum(droplets, 1.0 - _smoothstep(0.60, 1.02, dd))

    raw_liquid = np.clip(np.maximum(np.maximum(pool, streaks), droplets), 0.0, 1.0)
    raw_liquid *= 1.0 - _smoothstep(0.86, 0.96, r_clean)
    alpha = _smoothstep(0.20, 0.46, raw_liquid)

    # Interior liquid thickness & domed glossy meniscus
    depth = _smoothstep(0.24, 0.94, raw_liquid)
    rim_ring = np.exp(-((raw_liquid - 0.38) / 0.14) ** 2).astype(np.float32) * alpha

    # R: rich deep arterial pooling thickness (dark thick center + coagulated rim variation via Copernicus alligator clump)
    ch_r = np.clip((0.26 + 0.58 * depth + 0.16 * clump * depth + 0.14 * rim_ring) * alpha, 0.0, 1.0)
    # G: glossy domed liquid meniscus (0.94 glossy wet core -> 0.22 drier rim)
    ch_g = np.clip((0.20 + 0.76 * np.power(depth, 0.68) - 0.12 * rim_ring) * alpha, 0.0, 1.0)
    # B: subtle capillary surface ripple + dark drying edge
    ch_b = np.clip((0.40 * ripple + 0.60 * rim_ring) * alpha, 0.0, 1.0)

    return _to_u8(np.stack([ch_r, ch_g, ch_b, alpha], axis=-1))


# ---------------------------------------------------------------------------
# Quality Audit & Side-by-Side Comparison Preview Sheet
# ---------------------------------------------------------------------------

def _measure_map_metrics(name: str, rgba: np.ndarray, *, check_u_seam: bool, check_v_seam: bool, is_normal: bool = False) -> dict[str, Any]:
    f = rgba.astype(np.float32) / 255.0
    m: dict[str, Any] = {
        "file": name,
        "width": int(rgba.shape[1]),
        "height": int(rgba.shape[0]),
        "is_pot": (rgba.shape[0] & (rgba.shape[0] - 1) == 0) and (rgba.shape[1] & (rgba.shape[1] - 1) == 0),
        "alpha_coverage": round(float((f[:, :, 3] > 0.05).mean()), 4),
        "channel_means": [round(float(f[:, :, c].mean()), 4) for c in range(4)],
    }
    if check_u_seam:
        m["u_wrap_delta"] = round(float(np.abs(f[:, 0, :] - f[:, -1, :]).mean()), 5)
        m["u_adj_delta"] = round(float(np.abs(f[:, 0, :] - f[:, 1, :]).mean()), 5)
    if check_v_seam:
        m["v_wrap_delta"] = round(float(np.abs(f[0, :, :] - f[-1, :, :]).mean()), 5)
        m["v_adj_delta"] = round(float(np.abs(f[0, :, :] - f[1, :, :]).mean()), 5)
    if is_normal:
        n = f[:, :, :3] * 2.0 - 1.0
        nlen = np.linalg.norm(n, axis=-1)
        m["normal_unit_err_mean"] = round(float(np.abs(nlen - 1.0).mean()), 5)
        m["normal_pos_z_ratio"] = round(float((n[:, :, 2] > 0.0).mean()), 5)
        assert m["normal_unit_err_mean"] <= 0.025, f"{name}: unit normal error {m['normal_unit_err_mean']} > 0.025!"
        assert m["normal_pos_z_ratio"] >= 0.99, f"{name}: pos_z ratio {m['normal_pos_z_ratio']} < 0.99!"
    return m


def _render_preview_sheet(out_dir: Path, preview_path: Path) -> None:
    """Render side-by-side comparison of Legacy Python vs Houdini 22 Copernicus maps (RGB + Alpha/Lit)."""
    items = [
        ("water_slash_flow.png", "Water Slash Flow (U-Seamless)", "alpha_comp"),
        ("water_caustics.png", "Water Caustics (2x2 Tile)", "tile2x2"),
        ("fissure_pom_height.png", "Fissure POM Height+Ember", "fissure"),
        ("fissure_pom_normal.png", "Fissure Copernicus Normal", "rgb"),
        ("wet_blood_decal.png", "Wet Blood Decal (Stone Comp)", "blood"),
    ]
    tile = 256
    hdr = 26
    cols = 3  # [Legacy RGB/Comp, Houdini 22 Copernicus RGB/Comp, Houdini 22 Alpha/Detail]
    canvas = Image.new("RGB", (cols * tile, len(items) * (tile + hdr)), (22, 26, 32))
    draw = ImageDraw.Draw(canvas)

    def _viz(arr_u8: np.ndarray, mode: str) -> Image.Image:
        f = arr_u8.astype(np.float32) / 255.0
        if mode == "tile2x2":
            tiled = np.tile(arr_u8[:, :, :3], (2, 2, 1))
            return Image.fromarray(tiled, mode="RGB").resize((tile, tile), Image.Resampling.BILINEAR)
        if mode == "alpha_comp":
            a = f[:, :, 3:4]
            # Stylized cyan-jade water preview matching wuxia_masked_wpo.wesl
            col = np.stack([
                0.08 + 0.25 * f[:, :, 0] + 0.85 * f[:, :, 1],
                0.38 + 0.32 * f[:, :, 0] + 0.72 * f[:, :, 1] + 0.22 * f[:, :, 2],
                0.52 + 0.28 * f[:, :, 0] + 0.65 * f[:, :, 1] + 0.30 * f[:, :, 2],
            ], axis=-1)
            bg = np.array([0.07, 0.09, 0.12], dtype=np.float32)
            comp = np.clip(bg * (1.0 - a) + np.clip(col, 0.0, 1.0) * a, 0.0, 1.0)
            return Image.fromarray(_to_u8(comp), mode="RGB").resize((tile, tile), Image.Resampling.BILINEAR)
        if mode == "fissure":
            h, em, sc, a = f[:, :, 0], f[:, :, 1], f[:, :, 2], f[:, :, 3]
            stone = np.stack([0.34 * h * (1.0 - 0.65 * sc), 0.35 * h * (1.0 - 0.65 * sc), 0.33 * h * (1.0 - 0.60 * sc)], axis=-1)
            glow = np.stack([em * 2.4, em * 0.95, em * 0.20], axis=-1)
            comp = np.clip(stone + glow, 0.0, 1.0)
            bg = np.array([0.30, 0.31, 0.30], dtype=np.float32)
            out = bg * (1.0 - a[:, :, None]) + comp * a[:, :, None]
            return Image.fromarray(_to_u8(out), mode="RGB").resize((tile, tile), Image.Resampling.BILINEAR)
        if mode == "blood":
            r, g, b, a = f[:, :, 0], f[:, :, 1], f[:, :, 2], f[:, :, 3]
            bg = np.array([0.36, 0.35, 0.33], dtype=np.float32)
            # Dark deep arterial crimson interior + subtle specular liquid highlight along domed meniscus
            spec = np.power(np.clip(g * (0.55 + 0.45 * b), 0.0, 1.0), 5.0) * 0.55
            crimson = np.stack([
                0.08 + 0.36 * (1.0 - 0.45 * r) + spec,
                0.015 + 0.025 * (1.0 - r) + spec * 0.85,
                0.015 + 0.025 * (1.0 - r) + spec * 0.85,
            ], axis=-1)
            out = bg * (1.0 - a[:, :, None]) + np.clip(crimson, 0.0, 1.0) * a[:, :, None]
            return Image.fromarray(_to_u8(out), mode="RGB").resize((tile, tile), Image.Resampling.BILINEAR)
        return Image.fromarray(arr_u8[:, :, :3], mode="RGB").resize((tile, tile), Image.Resampling.BILINEAR)

    for row_i, (fname, title, mode) in enumerate(items):
        oy = row_i * (tile + hdr)
        draw.rectangle([0, oy, cols * tile, oy + hdr], fill=(34, 39, 48))
        draw.text((8, oy + 6), f"LEGACY: {title}", fill=(195, 195, 195))
        draw.text((tile + 8, oy + 6), f"HOUDINI 22 COPERNICUS: {title}", fill=(140, 235, 195))
        draw.text((2 * tile + 8, oy + 6), "COPERNICUS ALPHA / CHANNELS", fill=(235, 215, 155))

        new_arr = np.asarray(Image.open(out_dir / fname).convert("RGBA"))
        if (LEGACY_VFX_DIR / fname).is_file():
            old_arr = np.asarray(Image.open(LEGACY_VFX_DIR / fname).convert("RGBA"))
            canvas.paste(_viz(old_arr, mode), (0, oy + hdr))
        canvas.paste(_viz(new_arr, mode), (tile, oy + hdr))
        # Third column: raw RGB for normal/caustics, or Alpha/Meniscus visualization
        if fname == "fissure_pom_normal.png":
            # Dynamically lit basalt relief using Copernicus normal map!
            nf = new_arr[:, :, :3].astype(np.float32) / 255.0 * 2.0 - 1.0
            ld = np.array([0.52, 0.58, 0.63], dtype=np.float32)
            ld /= np.linalg.norm(ld)
            lit = np.clip(np.sum(nf * ld[None, None, :], axis=-1), 0.0, 1.0)
            canvas.paste(Image.fromarray(_to_u8(np.stack([lit, lit, lit], axis=-1)), mode="RGB").resize((tile, tile)), (2 * tile, oy + hdr))
        else:
            a_u8 = new_arr[:, :, 3]
            canvas.paste(Image.fromarray(np.stack([a_u8, a_u8, a_u8], axis=-1), mode="RGB").resize((tile, tile)), (2 * tile, oy + hdr))

    preview_path.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(preview_path, format="PNG")


def _bake_maps(copnet: Any, out_dir: Path, tmp_dir: Path) -> list[dict[str, Any]]:
    results: list[dict[str, Any]] = []
    specs = [
        ("water_slash_flow.png", lambda: bake_water_slash_flow_copernicus(copnet, tmp_dir), True, False, False),
        ("water_caustics.png", lambda: bake_water_caustics_copernicus(copnet, tmp_dir), True, True, False),
    ]
    for fname, fn, cu, cv, is_nrm in specs:
        arr = fn()
        p = out_dir / fname
        Image.fromarray(arr, mode="RGBA").save(p, format="PNG", optimize=True)
        m = _measure_map_metrics(fname, arr, check_u_seam=cu, check_v_seam=cv, is_normal=is_nrm)
        m["bytes"] = p.stat().st_size
        m["sha256"] = hashlib.sha256(p.read_bytes()).hexdigest()
        results.append(m)

    f_h, f_n = bake_fissure_pom_copernicus(copnet, tmp_dir)
    for fname, arr, is_nrm in (("fissure_pom_height.png", f_h, False), ("fissure_pom_normal.png", f_n, True)):
        p = out_dir / fname
        Image.fromarray(arr, mode="RGBA").save(p, format="PNG", optimize=True)
        m = _measure_map_metrics(fname, arr, check_u_seam=False, check_v_seam=False, is_normal=is_nrm)
        m["bytes"] = p.stat().st_size
        m["sha256"] = hashlib.sha256(p.read_bytes()).hexdigest()
        results.append(m)

    wb = bake_wet_blood_decal_copernicus(copnet, tmp_dir)
    p_wb = out_dir / "wet_blood_decal.png"
    Image.fromarray(wb, mode="RGBA").save(p_wb, format="PNG", optimize=True)
    m_wb = _measure_map_metrics("wet_blood_decal.png", wb, check_u_seam=False, check_v_seam=False, is_normal=False)
    m_wb["bytes"] = p_wb.stat().st_size
    m_wb["sha256"] = hashlib.sha256(p_wb.read_bytes()).hexdigest()
    results.append(m_wb)
    return results


def run_inside_hython(out_dir: Path, preview_dir: Path, tmp_dir: Path) -> dict[str, Any]:
    hou = houdini_batch_session()
    t0 = time.perf_counter()
    tmp_dir = houdini_scratch_dir(tmp_dir)
    tmp_dir.mkdir(parents=True, exist_ok=True)
    out_dir.mkdir(parents=True, exist_ok=True)
    preview_dir.mkdir(parents=True, exist_ok=True)

    hou.hipFile.clear(suppress_save_prompt=True)
    copnet = hou.node("/obj").createNode("copnet", "jianghu_copernicus_vfx")
    # Intermediate names repeat across cooks. Only this run owns this directory.
    with tempfile.TemporaryDirectory(prefix="copernicus_", dir=tmp_dir) as work:
        results = _bake_maps(copnet, out_dir, Path(work))

    preview_path = preview_dir / "copernicus_vfx_preview.png"
    _render_preview_sheet(out_dir, preview_path)

    vram_base_bytes = sum(r["width"] * r["height"] * 4 for r in results)
    summary = {
        "schema_version": 1,
        "baker": "houdini_22_copernicus_vfx",
        "houdini_version": hou.applicationVersionString(),
        "license_category": str(hou.licenseCategory()),
        "is_apprentice": bool(hou.isApprentice()),
        "opencl_device_env": os.environ.get("HOUDINI_OCL_DEVICETYPE", ""),
        "elapsed_sec": round(time.perf_counter() - t0, 3),
        "vram_base_mib": round(vram_base_bytes / (1024.0 * 1024.0), 4),
        "preview_png": str(preview_path),
        "maps": results,
    }
    (out_dir / "copernicus_vfx_manifest.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    return summary


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="Bake 5 SOTA procedural VFX maps via Houdini 22 Copernicus (COPs 2.0).")
    ap.add_argument("--out-dir", type=Path, default=DEFAULT_OUT_DIR)
    ap.add_argument("--preview-dir", type=Path, default=DEFAULT_PREVIEW_DIR)
    ap.add_argument("--tmp-dir", type=Path, default=DEFAULT_TMP_DIR, help="Parent for isolated COP scratch files")
    ap.add_argument("--hython", type=Path, default=None)
    args = ap.parse_args(argv)

    if "hou" not in sys.modules:
        try:
            import hou  # noqa: F401
        except ImportError:
            hython_exe = args.hython or find_houdini_executable("hython")
            if hython_exe is None or not hython_exe.is_file():
                raise FileNotFoundError("Houdini hython executable not found (set HOUDINI_BIN_DIR or HFS)")
            env = build_houdini_safe_env(ocl_device="CPU", max_threads=8, temp_dir=args.tmp_dir)
            cmd = [
                str(hython_exe),
                str(Path(__file__).resolve()),
                "--out-dir", str(args.out_dir),
                "--preview-dir", str(args.preview_dir),
                "--tmp-dir", str(args.tmp_dir),
            ]
            return subprocess.run(cmd, env=env, check=False).returncode

    summary = run_inside_hython(args.out_dir, args.preview_dir, args.tmp_dir)
    print(
        f"[bake_copernicus_vfx] Houdini {summary['houdini_version']} ({summary['license_category']}, "
        f"apprentice={summary['is_apprentice']}) baked {len(summary['maps'])} maps in {summary['elapsed_sec']}s -> {args.out_dir}"
    )
    for r in summary["maps"]:
        extra = []
        if "u_wrap_delta" in r:
            extra.append(f"U_wrap={r['u_wrap_delta']:.4f} (adj={r['u_adj_delta']:.4f})")
        if "v_wrap_delta" in r:
            extra.append(f"V_wrap={r['v_wrap_delta']:.4f} (adj={r['v_adj_delta']:.4f})")
        if "normal_unit_err_mean" in r:
            extra.append(f"|n|_err={r['normal_unit_err_mean']:.5f} pos_z={r['normal_pos_z_ratio']:.4f}")
        print(f"  - {r['file']:24s}: {r['width']}x{r['height']} a_cov={r['alpha_coverage']:.3f} {r['bytes']//1024:3d} KiB {' | '.join(extra)}")
    print(f"  [PREVIEW] {summary['preview_png']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
