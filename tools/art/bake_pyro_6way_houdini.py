#!/usr/bin/env python3
"""Houdini 22.0.508 Sparse Pyro Solver 4-Element 6-Way Optical-Flow Baker (`tools/art/bake_pyro_6way_houdini.py`).

Runs 4 genuine 3D Houdini 22.0.508 Indie Sparse Pyro (`pyrosolver`) simulations strictly on CPU
(`opencl=0`, `HOUDINI_OCL_DEVICETYPE=CPU`, `HOUDINI_MAXTHREADS=8`) to keep RTX 4090 100% free of
contention, routing 100% of temp/pref/stage writes strictly onto `E:\\tmp\\jianghu\\`.

Extracts exact 3D Houdini VDB/Volume fields (`density`, `temperature`, `vel.xyz`) per frame and
raymarches 6-axis multi-scatter Beer-Lambert directional lightmaps (`+X/+Y/+Z`, `-X/-Y/-Z`),
camera-integrated optical density alpha (`<= 2/255` on cell borders), self-occluded blackbody/core
energy, and **true density-weighted projected 3D fluid velocity optical-flow (`vel.xy`)** matching
`wuxia_pyro_6way.wesl` 1:1:

  1. `pyro_6way_{pos,neg,flow}.png`        — 512x512 (`8x8` = 64f x 64px, 3.00 MiB base)
  2. `ink_dust_6way_{pos,neg,flow}.png`    — 256x256 (`4x4` = 16f x 64px, 0.75 MiB base)
  3. `water_mist_6way_{pos,neg,flow}.png`  — 256x256 (`4x4` = 16f x 64px, 0.75 MiB base)
  4. `frost_vapor_6way_{pos,neg,flow}.png` — 256x256 (`4x4` = 16f x 64px, 0.75 MiB base)

Combined 4-atlas decoded GPU VRAM = **5.2500 MiB** base (**7.0000 MiB** w/ full mip chains) <= 10.8 MiB!
Defaults strictly to staging directory `E:\\tmp\\jianghu\\houdini22_stage\\pbr\\vfx`.

Usage:
    python tools/art/bake_pyro_6way_houdini.py
    "D:\\Program Files\\Side Effects Software\\Houdini 22.0.508\\bin\\hython.exe" tools/art/bake_pyro_6way_houdini.py
"""

from __future__ import annotations

import argparse
from collections.abc import Callable
from contextlib import nullcontext
import hashlib
import json
import subprocess
import sys
import time
from pathlib import Path
from typing import Any
from zipfile import ZIP_DEFLATED, ZipFile

import numpy as np
from PIL import Image, ImageDraw

if not __package__:
    sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from tools.art.tool_paths import (
    build_houdini_safe_env, find_houdini_executable, houdini_batch_session,
    houdini_review_dir, houdini_scene_extension, resolve_temp_dir,
)

DEFAULT_STAGE_ROOT = resolve_temp_dir("jianghu") / "houdini22_stage"
DEFAULT_OUT_DIR = DEFAULT_STAGE_ROOT / "pbr" / "vfx"
DEFAULT_PREVIEW_DIR = DEFAULT_STAGE_ROOT / "previews"

VOL_RES = 52
MAX_4ATLAS_VRAM_MIB = 10.8


PYRO_SPECS: dict[str, dict[str, Any]] = {
    "pyro": {
        "prefix": "pyro_6way",
        "display_name": "Houdini 22 Sparse Pyro — Explosive Combustion Fireball",
        "grid": 8,
        "cell_size": 64,
        "flow_scale_cell": 0.10,
        "frame_stride": 1,
        "sim_start_frame": 2,
        "timescale": 0.36,
        "divsize": 0.056,
        "box_size": 3.15,
        "box_ty": 0.42,
        "src_radius": 0.35,
        "src_ty": -0.26,
        "src_pts": 1200,
        "emit_frames": 14.0,
        "dens_amt": 2.4,
        "temp_amt": 3.6,
        "temp_core_ratio": 0.76,
        "div_amt": 1.45,
        "vel_radial": 1.65,
        "vel_up": 0.48,
        "vel_curl": 1.95,
        "buoyancy": 0.34,
        "dissipation": 0.13,
        "temp_cooling": 0.42,
        "disturbance": 4.2,
        "shredding": 3.0,
        "sigma_ext": 4.3,
        "cam_sigma": 4.6,
        "back_scatter_boost": 1.12,
        "temp_gain": 0.62,
        "temp_gamma": 0.88,
        "seed": 11.3,
        "core_style": "pyro",
    },
    "ink_dust": {
        "prefix": "ink_dust_6way",
        "display_name": "Houdini 22 Sparse Pyro — Sumi-Ink & Courtyard Dust Plume",
        "grid": 4,
        "cell_size": 64,
        "flow_scale_cell": 0.14,
        "frame_stride": 1,
        "sim_start_frame": 2,
        "timescale": 0.74,
        "divsize": 0.056,
        "box_size": 3.05,
        "box_ty": 0.22,
        "src_radius": 0.42,
        "src_ty": -0.26,
        "src_pts": 1200,
        "emit_frames": 5.0,
        "dens_amt": 2.8,
        "temp_amt": 1.3,
        "temp_core_ratio": 0.85,
        "div_amt": 1.30,
        "vel_radial": 1.95,
        "vel_up": 0.38,
        "vel_curl": 2.55,
        "buoyancy": 0.24,
        "dissipation": 0.11,
        "temp_cooling": 0.55,
        "disturbance": 4.8,
        "shredding": 1.8,
        "sigma_ext": 5.2,
        "cam_sigma": 5.4,
        "back_scatter_boost": 0.88,
        "temp_gain": 0.58,
        "temp_gamma": 1.05,
        "seed": 27.7,
        "core_style": "ink_dust",
    },
    "water_mist": {
        "prefix": "water_mist_6way",
        "display_name": "Houdini 22 Sparse Pyro — Jiangnan Water Spray Mist",
        "grid": 4,
        "cell_size": 64,
        "flow_scale_cell": 0.16,
        "frame_stride": 1,
        "sim_start_frame": 2,
        "timescale": 0.72,
        "divsize": 0.056,
        "box_size": 3.10,
        "box_ty": 0.28,
        "src_radius": 0.36,
        "src_ty": -0.24,
        "src_pts": 1200,
        "emit_frames": 4.5,
        "dens_amt": 2.2,
        "temp_amt": 1.5,
        "temp_core_ratio": 0.90,
        "div_amt": 1.35,
        "vel_radial": 2.15,
        "vel_up": 0.78,
        "vel_curl": 2.40,
        "buoyancy": 0.28,
        "dissipation": 0.14,
        "temp_cooling": 0.50,
        "disturbance": 4.4,
        "shredding": 2.1,
        "sigma_ext": 2.5,
        "cam_sigma": 3.2,
        "back_scatter_boost": 1.45,
        "temp_gain": 0.65,
        "temp_gamma": 0.95,
        "seed": 43.1,
        "core_style": "water_mist",
    },
    "frost_vapor": {
        "prefix": "frost_vapor_6way",
        "display_name": "Houdini 22 Sparse Pyro — Negative-Buoyancy Sinking Cryo Fog",
        "grid": 4,
        "cell_size": 64,
        "flow_scale_cell": 0.14,
        "frame_stride": 1,
        "sim_start_frame": 2,
        "timescale": 0.72,
        "divsize": 0.056,
        "box_size": 3.05,
        "box_ty": -0.18,
        "src_radius": 0.38,
        "src_ty": 0.38,
        "src_pts": 1200,
        "emit_frames": 5.0,
        "dens_amt": 2.5,
        "temp_amt": 2.0,
        "temp_core_ratio": 0.82,
        "div_amt": 1.15,
        "vel_radial": 1.75,
        "vel_up": -0.68,
        "vel_curl": 2.15,
        "buoyancy": -0.40,  # TRUE negative buoyancy: cold vapor cascades downward gracefully!
        "dissipation": 0.11,
        "temp_cooling": 0.48,
        "disturbance": 4.0,
        "shredding": 1.7,
        "sigma_ext": 3.4,
        "cam_sigma": 4.0,
        "back_scatter_boost": 1.30,
        "temp_gain": 0.68,
        "temp_gamma": 0.90,
        "seed": 61.9,
        "core_style": "frost_vapor",
    },
}


def _to_u8(arr: np.ndarray) -> np.ndarray:
    return np.clip(np.rint(np.clip(arr, 0.0, 1.0) * 255.0), 0, 255).astype(np.uint8)


def _smoothstep(edge0: float, edge1: float, x: np.ndarray) -> np.ndarray:
    t = np.clip((x - edge0) / max(edge1 - edge0, 1e-6), 0.0, 1.0)
    return (t * t * (3.0 - 2.0 * t)).astype(np.float32)


def _upsample_rgba(arr_small: np.ndarray, out_size: int) -> np.ndarray:
    u8 = _to_u8(arr_small)
    im = Image.fromarray(u8, mode="RGBA").resize((out_size, out_size), Image.Resampling.BICUBIC)
    return np.asarray(im, dtype=np.float32) / 255.0


def _build_spherical_edge_mask(res: int) -> np.ndarray:
    """Smooth spherical containment envelope inside the sampling cube so zero voxels clip box walls."""
    c = np.linspace(-1.0, 1.0, res, dtype=np.float32)
    zz, yy, xx = np.meshgrid(c, c, c, indexing="ij")
    r = np.sqrt(xx * xx + yy * yy + zz * zz)
    return (1.0 - _smoothstep(0.74, 0.96, r)).astype(np.float32)


def _build_cell_border_mask(cell_size: int) -> np.ndarray:
    """Strict 2px cell-border fade ensuring max border alpha <= 2/255 (ZERO atlas bleed!)."""
    yy, xx = np.mgrid[0:cell_size, 0:cell_size].astype(np.float32)
    u = (xx + 0.5) / float(cell_size)
    v = (yy + 0.5) / float(cell_size)
    edge = np.minimum(np.minimum(u, 1.0 - u), np.minimum(v, 1.0 - v))
    m_edge = _smoothstep(0.025, 0.095, edge)
    r = np.hypot(u * 2.0 - 1.0, v * 2.0 - 1.0)
    m_rad = 1.0 - _smoothstep(0.84, 0.97, r)
    return (m_edge * m_rad).astype(np.float32)


def _raymarch_6way_frame(
    dens_zyx: np.ndarray,
    temp_zyx: np.ndarray,
    vx_zyx: np.ndarray,
    vy_zyx: np.ndarray,
    spec: dict[str, Any],
    *,
    edge_mask_3d: np.ndarray,
    cell_mask_2d: np.ndarray,
    frame_progress: float,
    dt_step: float,
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Exact 6-axis multi-scatter Beer-Lambert raymarch + real 3D fluid velocity optical-flow projection.

    The Houdini buffer is ordered (Z, Y, X) with X changing fastest.
      - axis 0: Z (`0` = back `-Z`, `N-1` = front `+Z` toward camera)
      - axis 1: Y (`0` = bottom `-Y`, `N-1` = top `+Y`) -> flipped below so row 0 = top `+Y`!
      - axis 2: X (`0` = left `-X`, `N-1` = right `+X`)
    """
    n = dens_zyx.shape[0]
    ds = float(spec["box_size"]) / float(n)

    # Flip Y so axis 1 becomes image row (`0 = +Y top`, `N-1 = -Y bottom`)
    d = np.maximum(dens_zyx[:, ::-1, :], 0.0) * edge_mask_3d
    t_field = np.maximum(temp_zyx[:, ::-1, :], 0.0) * edge_mask_3d
    vx = vx_zyx[:, ::-1, :]
    vy = vy_zyx[:, ::-1, :]

    # Smooth organic dissipation tail across final 32% of flipbook (wispy fade-out, no sudden jump!)
    tail_t = max(0.0, (frame_progress - 0.68) / 0.32)
    tail_fade = float(1.0 - tail_t * tail_t * (3.0 - 2.0 * tail_t))
    d = d * max(tail_fade, 0.02)

    sigma_ext = float(spec["sigma_ext"])
    cam_sigma = float(spec["cam_sigma"])
    back_boost = float(spec["back_scatter_boost"])

    # Soft optical-density normalization so roaring cores stay dense while thin edges stay wispy
    d_opt = np.log1p(d * 1.15) * 0.95

    # 6-Axis directional optical depths (exclusive prefix sum so front-most lit voxel has tau=0!)
    def _tau_fwd(arr: np.ndarray, axis: int) -> np.ndarray:
        cs = np.cumsum(arr, axis=axis) - 0.5 * arr
        return cs * (sigma_ext * ds)

    def _tau_rev(arr: np.ndarray, axis: int) -> np.ndarray:
        rev = np.flip(arr, axis=axis)
        cs = np.cumsum(rev, axis=axis) - 0.5 * rev
        return np.flip(cs, axis=axis) * (sigma_ext * ds)

    tau_px = _tau_rev(d_opt, axis=2)  # light from +X (right -> left)
    tau_nx = _tau_fwd(d_opt, axis=2)  # light from -X (left -> right)
    tau_py = _tau_fwd(d_opt, axis=1)  # light from +Y (top -> bottom)
    tau_ny = _tau_rev(d_opt, axis=1)  # light from -Y (bottom -> top)
    tau_pz = _tau_rev(d_opt, axis=0)  # light from +Z (front/camera -> back)
    tau_nz = _tau_fwd(d_opt, axis=0)  # light from -Z (back -> front)

    # Dual-lobe multi-scatter transmittance (sharp Beer-Lambert direct + soft deep wrap scatter!)
    def _ms_trans(tau: np.ndarray, wrap: float = 0.28) -> np.ndarray:
        return (1.0 - wrap) * np.exp(-tau) + wrap * np.exp(-0.22 * tau)

    l_px = _ms_trans(tau_px)
    l_nx = _ms_trans(tau_nx)
    l_py = _ms_trans(tau_py)
    l_ny = _ms_trans(tau_ny)
    l_pz = _ms_trans(tau_pz, wrap=0.22)
    l_nz = np.clip(_ms_trans(tau_nz, wrap=0.36) * back_boost, 0.0, 1.0)

    # Camera integration (front-to-back: z = N-1 down to 0)
    d_cam = np.flip(d_opt, axis=0)
    a_step = 1.0 - np.exp(-d_cam * (cam_sigma * ds))
    tau_cam = np.cumsum(d_cam * (cam_sigma * ds), axis=0) - d_cam * (cam_sigma * ds)
    t_cam = np.exp(-tau_cam)
    w = t_cam * a_step  # (Z, row, col) visibility weight along view ray!

    alpha = np.clip(np.sum(w, axis=0), 0.0, 1.0)
    w_sum = np.maximum(alpha, 1e-4)

    def _proj(field_zyx: np.ndarray) -> np.ndarray:
        return np.sum(w * np.flip(field_zyx, axis=0), axis=0) / w_sum

    o_px = np.clip(_proj(l_px), 0.0, 1.0)
    o_py = np.clip(_proj(l_py), 0.0, 1.0)
    o_pz = np.clip(_proj(l_pz), 0.0, 1.0)
    o_nx = np.clip(_proj(l_nx), 0.0, 1.0)
    o_ny = np.clip(_proj(l_ny), 0.0, 1.0)
    o_nz = np.clip(_proj(l_nz), 0.0, 1.0)

    # Self-occluded blackbody temperature / elemental core energy (`neg.a`)
    t_norm = np.clip(np.power(np.clip(t_field * float(spec["temp_gain"]), 0.0, 1.0), float(spec["temp_gamma"])), 0.0, 1.0)
    # Hot core shines brightest inside thick pyro/cryo pockets and cools gracefully over time
    if spec["core_style"] == "pyro":
        # Let scorching internal fire shine powerfully even through moderate smoke shell
        t_vis = np.exp(-tau_cam * 0.52) * a_step * np.flip(t_norm, axis=0)
        core_e = np.clip(np.sum(t_vis, axis=0) * 1.45, 0.0, 1.0)
    elif spec["core_style"] == "ink_dust":
        # Subtle backlit rim + swirling inner ink vortex energy
        core_e = np.clip(_proj(t_norm) * alpha * 0.72, 0.0, 1.0)
    elif spec["core_style"] == "water_mist":
        # Translucent glistening spray highlights
        core_e = np.clip(_proj(t_norm * 0.65 + l_nz * 0.35) * alpha * 0.85, 0.0, 1.0)
    else:
        # Frost vapor: glowing icy cryo heart + outer crystalline mist sheen
        core_e = np.clip(_proj(t_norm) * alpha * 1.15, 0.0, 1.0)

    # TRUE projected Houdini Sparse Pyro 3D fluid velocity optical-flow (`vel.xy`)!
    v_proj_x = _proj(vx)
    v_proj_y = _proj(vy)
    # Convert physical m/s -> cell-UV displacement per atlas frame step (`+U = +X`, `+V = -Y`)
    box_m = float(spec["box_size"])
    flow_scale = float(spec["flow_scale_cell"])
    du_cell = (v_proj_x * dt_step) / box_m
    dv_cell = (-v_proj_y * dt_step) / box_m
    # Fade flow gently to neutral 0.5 outside visible plume alpha so empty sky doesn't distort
    flow_mask = _smoothstep(0.02, 0.22, alpha)
    flow_r = 0.5 + 0.5 * np.clip(du_cell / flow_scale, -1.0, 1.0) * flow_mask
    flow_g = 0.5 + 0.5 * np.clip(dv_cell / flow_scale, -1.0, 1.0) * flow_mask
    # Curl/turbulence detail in B channel: local 2D speed gradient + vorticity magnitude
    dvx_dy = np.gradient(v_proj_x, axis=0)
    dvy_dx = np.gradient(v_proj_y, axis=1)
    vort = np.abs(dvy_dx - dvx_dy)
    flow_b = np.clip((vort / (float(np.percentile(vort, 96)) + 1e-4)) * flow_mask, 0.0, 1.0)

    # Upsample cleanly from VOL_RES -> cell_size (64x64) and apply strict zero-bleed cell border mask!
    csz = int(spec["cell_size"])
    pos_small = np.stack([o_px, o_py, o_pz, alpha], axis=-1).astype(np.float32)
    neg_small = np.stack([o_nx, o_ny, o_nz, core_e], axis=-1).astype(np.float32)
    flow_small = np.stack([flow_r, flow_g, flow_b, np.ones_like(alpha)], axis=-1).astype(np.float32)

    pos_cell = _upsample_rgba(pos_small, csz)
    neg_cell = _upsample_rgba(neg_small, csz)
    flow_cell = _upsample_rgba(flow_small, csz)

    pos_cell[:, :, 3] = np.clip(pos_cell[:, :, 3] * cell_mask_2d, 0.0, 1.0)
    neg_cell[:, :, 3] = np.clip(neg_cell[:, :, 3] * cell_mask_2d, 0.0, 1.0)
    # Zero exact 1px border ring on alpha for absolute zero bleed
    pos_cell[0, :, 3] = 0.0
    pos_cell[-1, :, 3] = 0.0
    pos_cell[:, 0, 3] = 0.0
    pos_cell[:, -1, 3] = 0.0
    flow_cell[:, :, 3] = 1.0

    return _to_u8(pos_cell), _to_u8(neg_cell), _to_u8(flow_cell)


def _read_fields(prims: dict[str, Any]) -> tuple[np.ndarray, ...]:
    """Read the four scalar grids in native float32 order, without Python voxel tuples."""
    shape = prims["density"].resolution()[::-1]
    fields = []
    for name in ("density", "temperature", "vx", "vy"):
        volume = prims[name]
        if volume.resolution()[::-1] != shape:
            raise ValueError(f"Mismatched Pyro grid for {name}")
        fields.append(np.frombuffer(volume.allVoxelsAsString(), dtype=np.float32).reshape(shape))
    return tuple(fields)


def _build_solver(hou: Any, spec: dict[str, Any]) -> Any:
    hou.hipFile.clear(suppress_save_prompt=True)
    hou.setFps(24)

    g = hou.node("/obj").createNode("geo", f"sim_{spec['prefix']}")

    # Multi-lobe organic emitter geometry (slightly asymmetric cluster of overlapping metaball-like spheres!)
    mg_src = g.createNode("merge", "src_lobes")
    rng = np.random.default_rng(int(spec["seed"] * 1000))
    r0 = float(spec["src_radius"])
    ty0 = float(spec["src_ty"])
    for li in range(5):
        sp = g.createNode("sphere", f"lobe_{li}")
        sp.parm("type").set("poly")
        rad = r0 * (1.0 if li == 0 else float(rng.uniform(0.45, 0.72)))
        sp.parm("radx").set(rad * float(rng.uniform(0.85, 1.18)))
        sp.parm("rady").set(rad * float(rng.uniform(0.82, 1.15)))
        sp.parm("radz").set(rad * float(rng.uniform(0.85, 1.18)))
        if li > 0:
            sp.parm("tx").set(float(rng.uniform(-r0 * 0.72, r0 * 0.72)))
            sp.parm("ty").set(ty0 + float(rng.uniform(-r0 * 0.45, r0 * 0.45)))
            sp.parm("tz").set(float(rng.uniform(-r0 * 0.72, r0 * 0.72)))
        else:
            sp.parm("ty").set(ty0)
        mg_src.setInput(li, sp)

    iso = g.createNode("isooffset", "iso")
    iso.setInput(0, mg_src)
    iso.parm("samplediv").set(26)

    pts = g.createNode("scatter", "pts")
    pts.setInput(0, iso)
    pts.parm("npts").set(int(spec["src_pts"]))
    pts.parm("seed").set(float(spec["seed"]))

    # VEX point wrangle for physically energetic burst emission (density, temperature, divergence, v)
    aw = g.createNode("attribwrangle", "pyro_emit_vex")
    aw.setInput(0, pts)
    seed_f = float(spec["seed"])
    core_r = float(spec["src_radius"]) * float(spec["temp_core_ratio"])
    aw.parm("snippet").set(
        f"""
float f = @Frame;
float fade = clamp(1.0 - (f - 1.0) / {float(spec['emit_frames']):.3f}, 0.0, 1.0);
float burst = pow(fade, 0.72);
vector c = set(0.0, {ty0:.4f}, 0.0);
vector rel = @P - c;
float r = length(rel);
vector dir = normalize(rel + set(0.001, 0.02, 0.001));
vector cn = curlnoise(@P * 3.2 + set({seed_f:.2f}, f * 0.16, {seed_f * 0.7:.2f}));
float n_d = 0.50 + 0.95 * noise(@P * 4.5 + set({seed_f:.2f}, 0.0, 0.0));
float core_mask = clamp(1.0 - r / {max(core_r, 0.05):.4f}, 0.0, 1.0);
float vein_mask = clamp(noise(@P * 6.5 + set(0.0, f * 0.12, {seed_f:.2f})) * 1.4 - 0.35, 0.0, 1.0);
f@pscale = {float(spec['divsize']) * 2.45:.4f};
f@density = {float(spec['dens_amt']):.3f} * burst * n_d;
f@temperature = {float(spec['temp_amt']):.3f} * pow(fade, 0.60) * max(core_mask, vein_mask * 0.65);
f@divergence = {float(spec['div_amt']):.3f} * pow(fade, 1.10);
v@v = dir * ({float(spec['vel_radial']):.3f} * burst)
    + set(0.0, {float(spec['vel_up']):.3f} * burst, 0.0)
    + cn * ({float(spec['vel_curl']):.3f} * (0.45 + 0.55 * burst));
"""
    )

    vr = g.createNode("volumerasterizeattributes", "rasterize")
    vr.setInput(0, aw)
    vr.parm("attributes").set("density temperature divergence v")
    vr.parm("voxelsize").set(float(spec["divsize"]))

    # Genuine Houdini 22 Sparse Pyro Solver SOP (CPU-only -> ZERO RTX 4090 contention!)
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
    solver.parm("disturbance_blocksize").set(0.22)
    solver.parm("enable_shredding").set(1)
    solver.parm("shredding").set(float(spec["shredding"]))
    solver.parm("shredding_blocksize").set(0.18)
    solver.parm("export_enable1").set(1)
    solver.parm("export_fieldname1").set("density")
    solver.parm("export_enable2").set(1)
    solver.parm("export_fieldname2").set("temperature")
    solver.parm("export_enable4").set(1)
    solver.parm("export_fieldname4").set("vel")

    # Sample Sparse Pyro VDBs cleanly onto a fixed centered uniform VOL_RES^3 grid!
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


Fields = tuple[np.ndarray, ...]


def _simulate_and_bake_archetype(
    spec: dict[str, Any], study: Path | None = None,
) -> tuple[np.ndarray, np.ndarray, np.ndarray, dict[str, Any]]:
    hou = houdini_batch_session()
    started = time.perf_counter()
    node = _build_solver(hou, spec)
    prefix = spec["prefix"]
    if study is not None:
        start = spec["sim_start_frame"]
        end = start + (spec["grid"] ** 2 - 1) * spec["frame_stride"]
        hou.playbar.setFrameRange(1, end)
        hou.playbar.setPlaybackRange(start, end)
        node.parent().layoutChildren()
        solver = node.inputs()[1]
        solver.setDisplayFlag(True)
        solver.setRenderFlag(True)
        hou.setFrame(start)
        scene = study / (prefix + houdini_scene_extension(hou))
        hou.hipFile.save(file_name=str(scene), save_to_recent_files=False)

    recording = (
        ZipFile(study / (prefix + ".zip"), "x", ZIP_DEFLATED, compresslevel=1) if study else nullcontext()
    )
    with recording as archive:
        def sample(frame: int) -> Fields:
            hou.setFrame(frame)
            fields = _read_fields({p.attribValue("name"): p for p in node.geometry().prims()})
            if archive is not None:
                archive.writestr(f"{frame}.f32", np.asarray(fields, dtype="<f4").tobytes())
            return fields

        pos, neg, flow, stats = project(spec, sample)
    stats.update(elapsed_sec=round(time.perf_counter() - started, 2), sim_frames_cooked=spec["grid"] ** 2)
    return pos, neg, flow, stats


def project(
    spec: dict[str, Any], sample: Callable[[int], Fields], frame: int | None = None,
) -> tuple[np.ndarray, np.ndarray, np.ndarray, dict[str, Any]]:
    """Project the full timeline or one Houdini frame, preserving optical flow and tail timing."""
    grid = int(spec["grid"])
    csz = int(spec["cell_size"])
    asz = grid * csz if frame is None else csz
    n_cells = grid * grid
    stride = int(spec["frame_stride"])
    start_f = int(spec["sim_start_frame"])
    dt_step = float(stride) * float(spec["timescale"]) / 24.0

    atlas_pos = np.zeros((asz, asz, 4), dtype=np.uint8)
    atlas_neg = np.zeros((asz, asz, 4), dtype=np.uint8)
    atlas_flow = np.zeros((asz, asz, 4), dtype=np.uint8)
    atlas_flow[:, :, 0:2] = 128
    atlas_flow[:, :, 3] = 255

    edge_mask_3d = _build_spherical_edge_mask(VOL_RES)
    cell_mask_2d = _build_cell_border_mask(csz)

    max_border_alpha = 0
    peak_dens_overall = 0.0
    peak_vel_overall = 0.0
    mean_alpha_mid = 0.0

    frames = range(start_f, start_f + n_cells * stride, stride)
    if frame is not None and frame not in frames:
        raise ValueError(f"Frame {frame} is outside the sampled Houdini timeline {frames}")
    for index, sim_f in enumerate(frames if frame is None else (frame,)):
        ci = frames.index(sim_f)
        d_vol, t_vol, vx_vol, vy_vol = sample(sim_f)

        peak_dens_overall = max(peak_dens_overall, float(d_vol.max()))
        peak_vel_overall = max(peak_vel_overall, float(np.hypot(vx_vol, vy_vol).max()))

        prog = ci / float(max(n_cells - 1, 1))
        c_pos, c_neg, c_flow = _raymarch_6way_frame(
            d_vol, t_vol, vx_vol, vy_vol, spec,
            edge_mask_3d=edge_mask_3d,
            cell_mask_2d=cell_mask_2d,
            frame_progress=prog,
            dt_step=dt_step,
        )

        # Verify strict border alpha <= 2/255 on every cell!
        b_max = int(max(c_pos[0, :, 3].max(), c_pos[-1, :, 3].max(), c_pos[:, 0, 3].max(), c_pos[:, -1, 3].max()))
        max_border_alpha = max(max_border_alpha, b_max)
        if ci == n_cells // 3:
            mean_alpha_mid = float((c_pos[:, :, 3].astype(np.float32) / 255.0).mean())

        rr, cc = divmod(index, grid)
        atlas_pos[rr * csz : (rr + 1) * csz, cc * csz : (cc + 1) * csz] = c_pos
        atlas_neg[rr * csz : (rr + 1) * csz, cc * csz : (cc + 1) * csz] = c_neg
        atlas_flow[rr * csz : (rr + 1) * csz, cc * csz : (cc + 1) * csz] = c_flow

    assert max_border_alpha <= 2, f"{spec['prefix']}: cell border alpha {max_border_alpha} > 2/255!"

    stats = {
        "vol_res": VOL_RES,
        "peak_voxel_density": round(peak_dens_overall, 3),
        "peak_fluid_vel_mps": round(peak_vel_overall, 3),
        "mid_frame_alpha_mean": round(mean_alpha_mid, 4),
        "max_cell_border_alpha_u8": max_border_alpha,
    }
    return atlas_pos, atlas_neg, atlas_flow, stats


PALETTES = {
    "pyro": {"albedo": (0.28, 0.25, 0.22), "em_mode": "pyro", "label": "PYRO BURST (8x8 = 64f, 512x512)"},
    "ink_dust": {"albedo": (0.14, 0.15, 0.17), "em_mode": "ink_dust", "label": "SUMI-INK / DUST (4x4 = 16f, 256x256)"},
    "water_mist": {"albedo": (0.68, 0.80, 0.86), "em_mode": "water_mist", "label": "WATER MIST SPRAY (4x4 = 16f, 256x256)"},
    "frost_vapor": {"albedo": (0.62, 0.82, 0.96), "em_mode": "frost_vapor", "label": "FROST VAPOR SINKING (4x4 = 16f, 256x256)"},
}


def relight_tile(p: np.ndarray, n: np.ndarray, pal: dict[str, Any], out_sz: int) -> Image.Image:
    l_dir = np.array([0.62, 0.64, 0.45], dtype=np.float32)
    l_dir /= np.linalg.norm(l_dir)
    pos_w = np.maximum(l_dir, 0.0)
    neg_w = np.maximum(-l_dir, 0.0)

    alpha = p[:, :, 3]
    temp = n[:, :, 3]
    sun_lit = (
        p[:, :, 0] * pos_w[0] + p[:, :, 1] * pos_w[1] + p[:, :, 2] * pos_w[2]
        + n[:, :, 0] * neg_w[0] + n[:, :, 1] * neg_w[1] + n[:, :, 2] * neg_w[2]
    )
    hemi_r = p[:, :, 1] * 0.24 + n[:, :, 1] * 0.14
    hemi_g = p[:, :, 1] * 0.28 + n[:, :, 1] * 0.12
    hemi_b = p[:, :, 1] * 0.36 + n[:, :, 1] * 0.10
    ar, ag, ab = pal["albedo"]
    lit_r = ar * (sun_lit * 1.75 + hemi_r)
    lit_g = ag * (sun_lit * 1.55 + hemi_g)
    lit_b = ab * (sun_lit * 1.38 + hemi_b)

    if pal["em_mode"] == "pyro":
        em_r = _smoothstep(0.06, 0.38, temp) * 2.95
        em_g = _smoothstep(0.24, 0.72, temp) * 1.70
        em_b = _smoothstep(0.60, 0.96, temp) * 0.78
    elif pal["em_mode"] == "ink_dust":
        em_r, em_g, em_b = temp * 0.24, temp * 0.22, temp * 0.18
    elif pal["em_mode"] == "water_mist":
        em_r, em_g, em_b = temp * 0.36, temp * 0.56, temp * 0.66
    else:
        em_r, em_g, em_b = temp * 0.22, temp * 0.68, temp * 1.18

    bg = np.array([0.08, 0.10, 0.13], dtype=np.float32)
    col = np.stack([lit_r + em_r, lit_g + em_g, lit_b + em_b], axis=-1)
    col = col / (1.0 + col * 0.50)
    comp = bg[None, None, :] * (1.0 - alpha[:, :, None]) + col * alpha[:, :, None]
    srgb = np.power(np.clip(comp, 0.0, 1.0), 1.0 / 2.2)
    return Image.fromarray(_to_u8(srgb), mode="RGB").resize((out_sz, out_sz), Image.Resampling.BILINEAR)

def render_comparison_and_contact_previews(out_dir: Path, preview_dir: Path) -> tuple[Path, Path]:
    """Render a relit strip and the full fire sequence."""
    # Preview 1: 4-Element Relit Strip (top half of each pair = Houdini 22 Sparse Pyro, plus flow visualization on right!)
    cols = 6  # 5 progression frames + 1 optical-flow velocity field visualization
    tile_sz = 128
    hdr_h = 24
    canvas = Image.new("RGB", (cols * tile_sz, len(PYRO_SPECS) * (tile_sz + hdr_h)), (18, 22, 28))
    draw = ImageDraw.Draw(canvas)

    for row_i, (elem_key, spec) in enumerate(PYRO_SPECS.items()):
        pref = spec["prefix"]
        grid = int(spec["grid"])
        csz = int(spec["cell_size"])
        pos_f = np.asarray(Image.open(out_dir / f"{pref}_pos.png").convert("RGBA"), dtype=np.float32) / 255.0
        neg_f = np.asarray(Image.open(out_dir / f"{pref}_neg.png").convert("RGBA"), dtype=np.float32) / 255.0
        flw_u8 = np.asarray(Image.open(out_dir / f"{pref}_flow.png").convert("RGBA"))

        pal = PALETTES[elem_key]
        oy = row_i * (tile_sz + hdr_h)
        draw.rectangle([0, oy, cols * tile_sz, oy + hdr_h], fill=(32, 38, 48))
        draw.text((8, oy + 5), f"HOUDINI 22 SPARSE PYRO — {pal['label']}  |  Col 6 = Real 3D Vel Optical-Flow", fill=(155, 235, 198))

        n_frames = grid * grid
        sample_frames = [int(round(i * (n_frames - 2) / 4.0)) for i in range(5)]
        for ci, f in enumerate(sample_frames):
            r, c = f // grid, f % grid
            p = pos_f[r * csz : (r + 1) * csz, c * csz : (c + 1) * csz]
            n = neg_f[r * csz : (r + 1) * csz, c * csz : (c + 1) * csz]
            canvas.paste(relight_tile(p, n, pal, tile_sz), (ci * tile_sz, oy + hdr_h))

        # Col 6: optical flow visualization of mid-burst frame
        mf = sample_frames[2]
        mr, mc = mf // grid, mf % grid
        ftile = Image.fromarray(flw_u8[mr * csz : (mr + 1) * csz, mc * csz : (mc + 1) * csz, :3], mode="RGB").resize((tile_sz, tile_sz), Image.Resampling.NEAREST)
        canvas.paste(ftile, (5 * tile_sz, oy + hdr_h))

    p1 = preview_dir / "houdini_pyro_6way_preview.png"
    p1.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(p1, format="PNG")

    # Preview 2: Full 8x8 Relit Contact Grid for `pyro_6way`
    pos_f = np.asarray(Image.open(out_dir / "pyro_6way_pos.png").convert("RGBA"), dtype=np.float32) / 255.0
    neg_f = np.asarray(Image.open(out_dir / "pyro_6way_neg.png").convert("RGBA"), dtype=np.float32) / 255.0
    c_sz = 96
    contact = Image.new("RGB", (8 * c_sz, 8 * c_sz), (16, 20, 26))
    for f in range(64):
        r, c = f // 8, f % 8
        p = pos_f[r * 64 : (r + 1) * 64, c * 64 : (c + 1) * 64]
        n = neg_f[r * 64 : (r + 1) * 64, c * 64 : (c + 1) * 64]
        contact.paste(relight_tile(p, n, PALETTES["pyro"], c_sz), (c * c_sz, r * c_sz))
    p2 = preview_dir / "pyro_6way_8x8_contact.png"
    contact.save(p2, format="PNG")
    return p1, p2


def run_inside_hython(out_dir: Path, preview_dir: Path, study: Path | None = None) -> dict[str, Any]:
    hou = houdini_batch_session()

    t0 = time.perf_counter()
    out_dir.mkdir(parents=True, exist_ok=True)
    preview_dir.mkdir(parents=True, exist_ok=True)

    if study is not None:
        houdini_review_dir(study).mkdir(parents=True)
    archetype_summary: dict[str, Any] = {}
    total_base_bytes = 0

    for elem_key, spec in PYRO_SPECS.items():
        pref = spec["prefix"]
        grid = int(spec["grid"])
        csz = int(spec["cell_size"])
        asz = grid * csz
        flow_cell = float(spec["flow_scale_cell"])

        a_pos, a_neg, a_flow, sim_stats = _simulate_and_bake_archetype(spec, study)
        elem_vram_bytes = 0
        elem_disk_bytes = 0
        sha_map: dict[str, str] = {}

        for suffix, arr in (("pos", a_pos), ("neg", a_neg), ("flow", a_flow)):
            fname = f"{pref}_{suffix}.png"
            p = out_dir / fname
            Image.fromarray(arr, mode="RGBA").save(p, format="PNG", optimize=True)
            assert arr.shape == (asz, asz, 4)
            elem_vram_bytes += asz * asz * 4
            elem_disk_bytes += p.stat().st_size
            sha_map[suffix] = hashlib.sha256(p.read_bytes()).hexdigest()

        total_base_bytes += elem_vram_bytes
        archetype_summary[elem_key] = {
            "prefix": pref,
            "display_name": spec["display_name"],
            "grid": [grid, grid],
            "frame_count": grid * grid,
            "cell_size": csz,
            "atlas_size": asz,
            "flow_scale_cell": flow_cell,
            "flow_scale_atlas": round(flow_cell / float(grid), 6),
            "vram_base_mib": round(elem_vram_bytes / (1024.0 * 1024.0), 4),
            "vram_with_mips_mib": round((elem_vram_bytes * 4.0 / 3.0) / (1024.0 * 1024.0), 4),
            "disk_bytes": elem_disk_bytes,
            "sha256": sha_map,
            "sim_stats": sim_stats,
        }

    total_base_mib = total_base_bytes / (1024.0 * 1024.0)
    total_mips_mib = total_base_mib * (4.0 / 3.0)
    assert total_base_mib <= MAX_4ATLAS_VRAM_MIB
    assert total_mips_mib <= MAX_4ATLAS_VRAM_MIB

    p1, p2 = render_comparison_and_contact_previews(out_dir, preview_dir)

    summary = {
        "schema_version": 1,
        "baker": "houdini_22_sparse_pyro_6way",
        "houdini_version": hou.applicationVersionString(),
        "license_category": str(hou.licenseCategory()),
        "is_apprentice": bool(hou.isApprentice()),
        "basis_convention": "Right-handed billboard tangent space: +X=right, +Y=up, +Z=toward_camera (front), -Z=back_transmission",
        "archetype_count": len(archetype_summary),
        "combined_4atlas_vram_base_mib": round(total_base_mib, 4),
        "combined_4atlas_vram_with_mips_mib": round(total_mips_mib, 4),
        "combined_4atlas_budget_mib": MAX_4ATLAS_VRAM_MIB,
        "elapsed_sec": round(time.perf_counter() - t0, 2),
        "previews": {"relight_4elem": str(p1), "pyro_8x8_contact": str(p2)},
        "archetypes": archetype_summary,
    }
    (out_dir / "pyro_6way_houdini_manifest.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    if study is not None:
        files = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in study.iterdir() if p.is_file()}
        index = {
            "format": "JH_PYRO_ZYX_F32LE_V1", "houdini": summary["houdini_version"],
            "resolution": VOL_RES, "effects": PYRO_SPECS, "sha256": files,
            "atlases": {k: v["sha256"] for k, v in archetype_summary.items()},
        }
        (study / "pyro.json").write_text(json.dumps(index, indent=2) + "\n", encoding="utf-8")
    return summary


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="Bake 4 elemental 6-way optical-flow atlases via Houdini 22 Sparse Pyro.")
    ap.add_argument("--out-dir", type=Path, default=DEFAULT_OUT_DIR)
    ap.add_argument("--preview-dir", type=Path, default=DEFAULT_PREVIEW_DIR)
    ap.add_argument("--hython", type=Path, default=None)
    ap.add_argument("--study", type=Path, help="Also record editable scenes and compressed lighting inputs")
    args = ap.parse_args(argv)

    if "hou" not in sys.modules:
        try:
            import hou  # noqa: F401
        except ImportError:
            hython_exe = args.hython or find_houdini_executable("hython")
            if hython_exe is None or not hython_exe.is_file():
                raise FileNotFoundError("Houdini hython executable not found (set HOUDINI_BIN_DIR or HFS)")
            env = build_houdini_safe_env(ocl_device="CPU", max_threads=8)
            return subprocess.run(
                [str(hython_exe), str(Path(__file__).resolve()), "--out-dir", str(args.out_dir), "--preview-dir", str(args.preview_dir),
                 *(["--study", str(args.study)] if args.study else [])],
                env=env, check=False,
            ).returncode

    info = run_inside_hython(args.out_dir, args.preview_dir, args.study)
    print(
        f"[bake_pyro_6way_houdini] Houdini {info['houdini_version']} ({info['license_category']}, apprentice={info['is_apprentice']}) "
        f"baked 4 Sparse Pyro 6-way atlases in {info['elapsed_sec']}s -> {args.out_dir}\n"
        f"  combined_vram: base={info['combined_4atlas_vram_base_mib']} MiB | mips={info['combined_4atlas_vram_with_mips_mib']} MiB (<= {info['combined_4atlas_budget_mib']} MiB PASS!)"
    )
    for k, a in info["archetypes"].items():
        st = a["sim_stats"]
        print(
            f"  - {k:12s}: {a['atlas_size']}x{a['atlas_size']} ({a['frame_count']:2d}f) "
            f"t={st['elapsed_sec']:5.1f}s | peak_d={st['peak_voxel_density']:5.2f} | peak_v={st['peak_fluid_vel_mps']:5.2f} m/s | "
            f"mid_a={st['mid_frame_alpha_mean']:.3f} | border_a={st['max_cell_border_alpha_u8']}/255"
        )
    print(f"  [PREVIEW] {info['previews']['relight_4elem']}")
    print(f"  [CONTACT] {info['previews']['pyro_8x8_contact']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
