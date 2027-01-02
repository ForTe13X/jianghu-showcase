#!/usr/bin/env python3
"""Wave-22 (`M130`) Track `W22-4` — Native Houdini 22.0.508 Indie Copernicus Boss-Domain & Secret-Dungeon VFX Baker.

Uses 100% NATIVE SideFX Houdini 22.0.508 Indie Copernicus 2.0 nodes (ZERO SideFX Labs dependencies,
ZERO `C:` writes, Charter Law 10 portable lazy tool lookup via `tools/art/tool_paths.py`, isolated under
`build_houdini_safe_env(ocl_device="CPU", max_threads=8)`) to bake 4 linear 512x512 RGBA8 VFX textures
(`4.00 MiB` total raw GPU VRAM) + `boss_dungeon_vfx_manifest.json`:

  1. `jiansheng_bagua_mandala.png` (512x512, 4px border = 0/255):
     Northern Song octagonal Bagua lotus altar sigil (all 8 Xiantian trigrams + 64 sword-intent ticks
     + dual 8-petal Song lotus + ethereal celadon-gold radial qi filigree) for `Jiansheng` Phase-3 `剑二十三`.
  2. `dugu_nine_break_slash.png` (512x512, 4px border = 0/255):
     Razor void-silver micro-fracture needle-vector flash + 9-break counter shock streaks & crystalline
     break-point shatter for `Dugu Jiujian` `破剑式 · 断锋` / `识破`.
  3. `boss_domain_decals_atlas.png` (512x512, 2x2 quad-atlas, 256x256/tile, 4px border = 0/255 per tile):
     - Q1 (top-left): Sonic Guqin (`天魔八音琴`) concentric ink-gold Chladni acoustic wave rings
     - Q2 (top-right): Frost War-Fan (`寒霜折扇`) 6-fold crystalline ice-needle burst & malachite-frost vortex
     - Q3 (bottom-left): Storm War-Hammer (`雷霆重锤`) cracked radial lightning-fissure impact crater
     - Q4 (bottom-right): Crimson Soft-Whip / Golden Dragon-Qi (`赤练软鞭` / `降龙太极掌`) dual spiral qi vortex
  4. `secret_dungeon_runes_mist.png` (512x512, R/G/A 4px border = 0/255, B seamless tileable mist):
     - R: carved WuXing (`五行`) + Bagua ancient puzzle seal primary glyphs
     - G: weathered mossy stone bevel relief & crack patina
     - B: U/V-tileable subterranean cave/waterfall cold-draft mist turbulence
     - A: clean ancient seal + wispy mist alpha envelope

Example commands
    python -B tools/art/bake_boss_dungeon_vfx_houdini22.py --write --ocl-device CPU --max-threads 8 [--preview-out <png>]
    python -B tools/art/bake_boss_dungeon_vfx_houdini22.py --audit [--preview-out <png>]
"""
from __future__ import annotations

import argparse
import hashlib
import io
import json
import math
from pathlib import Path
import subprocess
import sys
import tempfile
import time
from typing import Any, NamedTuple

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

DEFAULT_OUT_DIR = REPO_ROOT / "rust" / "assets" / "vfx" / "boss_styles"
MANIFEST_NAME = "boss_dungeon_vfx_manifest.json"
MAX_VRAM_MIB = 4.0


class BossVfxAssetSpec(NamedTuple):
    asset_id: str
    width: int
    height: int
    cols: int
    rows: int
    border_zero_channels: tuple[int, ...]
    title: str


ASSET_SPECS: tuple[BossVfxAssetSpec, ...] = (
    BossVfxAssetSpec(
        "jiansheng_bagua_mandala",
        512,
        512,
        1,
        1,
        (0, 1, 2, 3),
        "Jiansheng Phase-3 Bagua Lotus Mandala",
    ),
    BossVfxAssetSpec(
        "dugu_nine_break_slash",
        512,
        512,
        1,
        1,
        (0, 1, 2, 3),
        "Dugu Jiujian Nine-Break Counter Slash",
    ),
    BossVfxAssetSpec(
        "boss_domain_decals_atlas",
        512,
        512,
        2,
        2,
        (0, 1, 2, 3),
        "Boss Domain Decals 2x2 Quad-Atlas",
    ),
    BossVfxAssetSpec(
        "secret_dungeon_runes_mist",
        512,
        512,
        1,
        1,
        (0, 1, 3),
        "Secret Dungeon WuXing/Bagua Seal & Mist",
    ),
)

SPECS_BY_ID: dict[str, BossVfxAssetSpec] = {s.asset_id: s for s in ASSET_SPECS}


# ---------------------------------------------------------------------------
# Numeric, Image & Copernicus Helpers
# ---------------------------------------------------------------------------


def _to_u8(arr: np.ndarray) -> np.ndarray:
    return np.clip(np.rint(np.clip(arr, 0.0, 1.0) * 255.0), 0, 255).astype(np.uint8)


def _smoothstep(edge0: float | np.ndarray, edge1: float | np.ndarray, x: np.ndarray) -> np.ndarray:
    t = np.clip((x - edge0) / np.maximum(edge1 - edge0, 1e-6), 0.0, 1.0)
    return (t * t * (3.0 - 2.0 * t)).astype(np.float32)


def _norm01(arr: np.ndarray, lo_pct: float = 0.5, hi_pct: float = 99.5) -> np.ndarray:
    lo = float(np.percentile(arr, lo_pct))
    hi = float(np.percentile(arr, hi_pct))
    return np.clip((arr - lo) / max(hi - lo, 1e-5), 0.0, 1.0).astype(np.float32)


def _mono(arr: np.ndarray) -> np.ndarray:
    return arr[:, :, 0] if arr.ndim == 3 else arr


def _load_f32(path: Path) -> np.ndarray:
    with Image.open(path) as im:
        return np.asarray(im.convert("RGBA"), dtype=np.float32) / 255.0


def _resize_f32(arr: np.ndarray, w: int, h: int) -> np.ndarray:
    if arr.shape[0] == h and arr.shape[1] == w:
        return arr
    if arr.ndim == 2:
        im = Image.fromarray(arr.astype(np.float32), mode="F").resize((w, h), Image.Resampling.LANCZOS)
        return np.clip(np.asarray(im, dtype=np.float32), 0.0, 1.0)
    chans = [
        np.clip(
            np.asarray(
                Image.fromarray(arr[:, :, c].astype(np.float32), mode="F").resize((w, h), Image.Resampling.LANCZOS),
                dtype=np.float32,
            ),
            0.0,
            1.0,
        )
        for c in range(arr.shape[2])
    ]
    return np.stack(chans, axis=-1)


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


def _make_sop_raster(
    obj: Any,
    copnet: Any,
    geo_name: str,
    snippet: str,
    tag: str,
    *,
    border: str = "constant",
) -> Any:
    geo = obj.createNode("geo", geo_name)
    for ch in list(geo.children()):
        ch.destroy()
    wr = geo.createNode("attribwrangle", f"wr_{tag}")
    wr.parm("class").set(0)
    wr.parm("snippet").set(snippet)
    try:
        wr.cook(force=True)
    except Exception as exc:
        raise RuntimeError(f"VEX cook failed in {tag}: {wr.errors()}") from exc

    si = copnet.createNode("sopimport", f"imp_{tag}")
    si.parm("usesoppath").set(1)
    si.parm("soppath").set(wr.path())

    rc = copnet.createNode("rasterizecurves", f"rc_{tag}")
    rc.setInput(1, si, 0)
    rc.parm("units").set("image")
    rc.parm("width").set(1.0)
    _set_parm_if_exists(rc, "border", border)
    return rc


def _circular_zero_guard(sz: int, r_start: float = 0.84, r_end: float = 0.96, margin_px: int = 4) -> np.ndarray:
    yy, xx = np.mgrid[0:sz, 0:sz].astype(np.float32)
    u = (xx + 0.5) / float(sz)
    v = (yy + 0.5) / float(sz)
    r = np.hypot(u * 2.0 - 1.0, v * 2.0 - 1.0)
    edge = np.minimum(np.minimum(u, 1.0 - u), np.minimum(v, 1.0 - v))
    m_edge = _smoothstep(margin_px / float(sz), (margin_px + 10) / float(sz), edge)
    m_rad = 1.0 - _smoothstep(r_start, r_end, r)
    g = (m_edge * m_rad).astype(np.float32)
    g[:margin_px, :] = 0.0
    g[-margin_px:, :] = 0.0
    g[:, :margin_px] = 0.0
    g[:, -margin_px:] = 0.0
    return g


def _zero_border_channels(rgba: np.ndarray, channels: tuple[int, ...], margin_px: int = 4) -> None:
    for c in channels:
        rgba[:margin_px, :, c] = 0.0
        rgba[-margin_px:, :, c] = 0.0
        rgba[:, :margin_px, c] = 0.0
        rgba[:, -margin_px:, c] = 0.0


def _border_max_u8(arr_u8: np.ndarray, channels: tuple[int, ...] = (0, 1, 2, 3), margin: int = 4) -> int:
    sub = arr_u8[:, :, list(channels)]
    return int(
        max(
            sub[:margin, :, :].max(),
            sub[-margin:, :, :].max(),
            sub[:, :margin, :].max(),
            sub[:, -margin:, :].max(),
        )
    )


def _channel_stats(u8: np.ndarray) -> dict[str, dict[str, float]]:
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
# Map 1: `jiansheng_bagua_mandala.png` (512x512 linear RGBA8, 4px border = 0)
# ---------------------------------------------------------------------------


def bake_map1_jiansheng_bagua_mandala(hou: Any, tmp_dir: Path) -> tuple[np.ndarray, list[str]]:
    """Northern Song octagonal Bagua lotus altar sigil + 64-sword notches + radial qi filigree."""
    hou.hipFile.clear(suppress_save_prompt=True)
    hou.setFps(24)
    hou.setFrame(1)
    obj = hou.node("/obj")
    cn = obj.createNode("copnet", "jiansheng_bagua_cop")
    sz = 512
    ss = 1024

    # 1A. Primary Northern Song octagonal Bagua altar sigil + 8 Xiantian trigrams + 64 sword notches + dual lotus
    sigil_vex = """
// Helper: add closed regular polygon or circle
function void add_poly(int sides; float r; float rot; float w) {
    int prim = addprim(0, "polyline");
    for (int i = 0; i <= sides; i++) {
        float a = rot + (float(i) / float(sides)) * 6.2831853;
        int pt = addpoint(0, set(cos(a) * r, sin(a) * r, 0.0));
        setpointattrib(0, "width", pt, w);
        addvertex(0, prim, pt);
    }
}

function void add_seg(vector p0; vector p1; float w0; float w1; int steps) {
    int prim = addprim(0, "polyline");
    for (int i = 0; i <= steps; i++) {
        float k = float(i) / float(steps);
        int pt = addpoint(0, lerp(p0, p1, k));
        setpointattrib(0, "width", pt, lerp(w0, w1, k));
        addvertex(0, prim, pt);
    }
}

// Outer circular sword-intent rim & double Northern Song octagonal Bagua border
add_poly(96, 0.875, 0.0, 0.011);
add_poly(8, 0.835, 0.3926991, 0.018);
add_poly(8, 0.775, 0.3926991, 0.012);
add_poly(8, 0.515, 0.3926991, 0.014);
add_poly(96, 0.465, 0.0, 0.0085);
add_poly(96, 0.215, 0.0, 0.012);
add_poly(96, 0.135, 0.0, 0.0085);

// 8 Octagonal radial facet dividers between inner and outer octagons + corner keystones
for (int k = 0; k < 8; k++) {
    float a = 0.3926991 + float(k) * 0.7853982;
    vector d = set(cos(a), sin(a), 0.0);
    add_seg(d * 0.515, d * 0.835, 0.009, 0.012, 8);
    // Corner diamond keystone finial
    vector t = set(-sin(a), cos(a), 0.0);
    vector c = d * 0.848;
    add_seg(c + d * 0.032, c + t * 0.022, 0.008, 0.008, 4);
    add_seg(c + t * 0.022, c - d * 0.026, 0.008, 0.008, 4);
    add_seg(c - d * 0.026, c - t * 0.022, 0.008, 0.008, 4);
    add_seg(c - t * 0.022, c + d * 0.032, 0.008, 0.008, 4);
}

// 64 radial micro-sword intent notches around r in [0.78 .. 0.865] (echoing 64 floating Jian blades!)
for (int s = 0; s < 64; s++) {
    float a = (float(s) / 64.0) * 6.2831853;
    vector d = set(cos(a), sin(a), 0.0);
    int major = (s % 8 == 0) ? 1 : 0;
    float r0 = major ? 0.765 : 0.805;
    float r1 = major ? 0.885 : 0.860;
    add_seg(d * r0, d * r1, major ? 0.011 : 0.006, major ? 0.003 : 0.0025, 4);
}

// Authentic 8 Xiantian Bagua Trigrams (`乾坤震巽坎离艮兑`) centered in each octagonal facet!
// Bitmask (bit 0 = inner line, bit 1 = middle line, bit 2 = outer line; 1 = Yang solid, 0 = Yin broken)
int trigrams[] = {7, 6, 5, 4, 3, 2, 1, 0};
for (int k = 0; k < 8; k++) {
    float a = float(k) * 0.7853982;
    vector rad = set(cos(a), sin(a), 0.0);
    vector tang = set(-sin(a), cos(a), 0.0);
    int mask = trigrams[k];
    for (int line = 0; line < 3; line++) {
        float rl = 0.556 + float(line) * 0.056;
        float half_len = 0.104 + float(line) * 0.010;
        int div = (line == 0) ? 1 : ((line == 1) ? 2 : 4);
        int is_yang = (mask / div) % 2;
        vector center = rad * rl;
        if (is_yang) {
            add_seg(center - tang * half_len, center + tang * half_len, 0.019, 0.019, 8);
        } else {
            float gap = 0.028;
            add_seg(center - tang * half_len, center - tang * gap, 0.019, 0.019, 6);
            add_seg(center + tang * gap, center + tang * half_len, 0.019, 0.019, 6);
        }
    }
}

// Dual 8-petal Northern Song Sacred Lotus (`八瓣重莲`) inside r in [0.16 .. 0.465]
for (int layer = 0; layer < 2; layer++) {
    float rot_off = (layer == 0) ? 0.0 : 0.3926991;
    float r_in = (layer == 0) ? 0.215 : 0.180;
    float r_tip = (layer == 0) ? 0.462 : 0.395;
    float half_ang = (layer == 0) ? 0.34 : 0.30;
    float w_pet = (layer == 0) ? 0.011 : 0.0085;
    for (int p = 0; p < 8; p++) {
        float a0 = rot_off + float(p) * 0.7853982;
        for (int side = -1; side <= 1; side += 2) {
            int prim = addprim(0, "polyline");
            for (int i = 0; i <= 18; i++) {
                float t = float(i) / 18.0;
                float ang = a0 + float(side) * half_ang * sin(t * 3.14159265) * (1.0 - 0.35 * t);
                float rr = lerp(r_in, r_tip, pow(t, 0.88));
                int pt = addpoint(0, set(cos(ang) * rr, sin(ang) * rr, 0.0));
                setpointattrib(0, "width", pt, w_pet * (0.65 + 0.35 * sin(t * 3.14159)));
                addvertex(0, prim, pt);
            }
        }
        // Central lotus vein rib
        vector dv = set(cos(a0), sin(a0), 0.0);
        add_seg(dv * (r_in + 0.02), dv * (r_tip - 0.03), 0.0065, 0.0028, 6);
    }
}

// Exact symmetric Inner Taiji S-curve (two tangent R/2 semicircles inside r=0.135) + twin yin-yang dots!
float tr = 0.0675;
int taiji_top = addprim(0, "polyline");
for (int i = 0; i <= 20; i++) {
    float a = 1.5707963 - (float(i) / 20.0) * 3.14159265; // +pi/2 -> -pi/2 (right bulge)
    int pt = addpoint(0, set(cos(a) * tr, tr + sin(a) * tr, 0.0));
    setpointattrib(0, "width", pt, 0.0095);
    addvertex(0, taiji_top, pt);
}
int taiji_bot = addprim(0, "polyline");
for (int i = 0; i <= 20; i++) {
    float a = 1.5707963 + (float(i) / 20.0) * 3.14159265; // +pi/2 -> +3pi/2 (left bulge)
    int pt = addpoint(0, set(cos(a) * tr, -tr + sin(a) * tr, 0.0));
    setpointattrib(0, "width", pt, 0.0095);
    addvertex(0, taiji_bot, pt);
}
// Twin Yin-Yang eye rings at (0, +tr) and (0, -tr)
for (int eye = -1; eye <= 1; eye += 2) {
    int ep = addprim(0, "polyline");
    for (int i = 0; i <= 16; i++) {
        float a = (float(i) / 16.0) * 6.2831853;
        int pt = addpoint(0, set(cos(a) * 0.018, float(eye) * tr + sin(a) * 0.018, 0.0));
        setpointattrib(0, "width", pt, 0.009);
        addvertex(0, ep, pt);
    }
}
"""
    rc_sigil = _make_sop_raster(obj, cn, "jiansheng_sigil_geo", sigil_vex, "bagua_sigil", border="constant")

    # 1B. Ethereal swirling radial sword-intent qi filigree ribbons
    filigree_vex = """
for (int s = 0; s < 16; s++) {
    float a0 = (float(s) / 16.0) * 6.2831853;
    int prim = addprim(0, "polyline");
    float dir = (s % 2 == 0) ? 1.0 : -1.0;
    for (int i = 0; i <= 36; i++) {
        float k = float(i) / 36.0;
        float r = lerp(0.14, 0.87, k);
        float ang = a0 + dir * (0.58 * pow(k, 1.25) + 0.09 * sin(k * 9.42478));
        int pt = addpoint(0, set(cos(ang) * r, sin(ang) * r, 0.0));
        float env = sin(clamp(k, 0.02, 0.98) * 3.14159265);
        setpointattrib(0, "width", pt, max(0.0028, 0.011 * pow(env, 0.75)));
        addvertex(0, prim, pt);
    }
}
"""
    rc_qi = _make_sop_raster(obj, cn, "jiansheng_qi_geo", filigree_vex, "bagua_qi", border="constant")

    # Copernicus curl-distorted Worley qi veins + crisp AA blur + glowing halo
    curl = cn.createNode("curlnoise", "bagua_curl")
    curl.parm("elementsize").set(0.24)
    curl.parm("maxoctaves").set(4)
    curl.parm("amplitude").set(0.65)

    w_vein = cn.createNode("worleynoise", "bagua_worley")
    w_vein.parm("elementsize").set(0.18)
    w_vein.parm("jitter").set(0.90)

    d_vein = cn.createNode("distort", "bagua_dist_vein")
    d_vein.setInput(0, w_vein, 2)  # F2-F1 border distance
    d_vein.setInput(1, curl, 0)
    d_vein.parm("border").set("clamp")
    d_vein.parm("scale").set(0.048)

    d_qi = cn.createNode("distort", "bagua_dist_qi")
    d_qi.setInput(0, rc_qi, 0)
    d_qi.setInput(1, curl, 0)
    d_qi.parm("border").set("constant")
    d_qi.parm("scale").set(0.018)

    bl_sigil_aa = cn.createNode("blur", "bagua_sigil_aa")
    bl_sigil_aa.setInput(0, rc_sigil, 0)
    bl_sigil_aa.parm("units").set("pixels")
    bl_sigil_aa.parm("size_pixel").set(1.2)

    gl_sigil = cn.createNode("glow", "bagua_sigil_glow")
    gl_sigil.setInput(0, rc_sigil, 0)
    gl_sigil.parm("threshold").set(0.05)
    gl_sigil.parm("units").set("pixels")
    gl_sigil.parm("size_pixel").set(12.0)
    gl_sigil.parm("bright").set(1.35)

    bl_qi_halo = cn.createNode("blur", "bagua_qi_halo")
    bl_qi_halo.setInput(0, d_qi, 0)
    bl_qi_halo.parm("units").set("pixels")
    bl_qi_halo.parm("size_pixel").set(6.5)

    sdf_altar = cn.createNode("sdfshape", "bagua_altar_ring")
    sdf_altar.parm("basictype").set("circle")
    sdf_altar.parm("circle_radius").set(0.68)
    sdf_altar.parm("circle_dothickness").set(1)
    sdf_altar.parm("circle_thickness").set(0.30)
    altar_band = cn.createNode("sdftomono", "bagua_altar_mask")
    altar_band.setInput(0, sdf_altar, 0)

    sigil_c = _norm01(_resize_f32(_mono(_render_cop(cn, bl_sigil_aa, 0, tmp_dir / "_m1_sigil.png", w=ss, h=ss)), sz, sz), 0.0, 99.6)
    sigil_gl = _norm01(_mono(_render_cop(cn, gl_sigil, 0, tmp_dir / "_m1_sglow.png", w=sz, h=sz)), 0.0, 99.5)
    qi_sharp = _norm01(_resize_f32(_mono(_render_cop(cn, d_qi, 0, tmp_dir / "_m1_qi.png", w=ss, h=ss)), sz, sz), 0.0, 99.5)
    qi_halo = _norm01(_resize_f32(_mono(_render_cop(cn, bl_qi_halo, 0, tmp_dir / "_m1_qhalo.png", w=ss, h=ss)), sz, sz), 0.0, 99.4)
    vein_raw = _mono(_render_cop(cn, d_vein, 0, tmp_dir / "_m1_vein.png", w=sz, h=sz))
    altar_m = _mono(_render_cop(cn, altar_band, 0, tmp_dir / "_m1_altar.png", w=sz, h=sz))

    guard = _circular_zero_guard(sz, r_start=0.88, r_end=0.965, margin_px=4)
    yy, xx = np.mgrid[0:sz, 0:sz].astype(np.float32)
    rad = np.hypot((xx + 0.5) / sz * 2.0 - 1.0, (yy + 0.5) / sz * 2.0 - 1.0)

    vein_scale = max(float(np.percentile(vein_raw, 95.0)), 0.08)
    qi_veins = np.exp(-np.clip(vein_raw / vein_scale, 0.0, 1.0) * 14.0)
    ring_floor = (1.0 - _smoothstep(0.76, 0.90, rad)) * _smoothstep(0.06, 0.16, rad)
    qi_field = np.clip(qi_sharp * 0.90 + qi_halo * 0.45 + qi_veins * ring_floor * (0.38 + 0.32 * altar_m), 0.0, 1.25)

    # Song imperial gold-ivory Bagua sigil + celadon-cyan sword-intent qi filaments
    gold_r = sigil_c * 1.00 + sigil_gl * 0.72
    gold_g = sigil_c * 0.90 + sigil_gl * 0.58
    gold_b = sigil_c * 0.58 + sigil_gl * 0.28

    cyan_r = qi_field * 0.34
    cyan_g = qi_field * 0.86
    cyan_b = qi_field * 0.96

    core_eye = np.exp(-((rad / 0.11) ** 2)) * 0.48
    out_r = np.clip((gold_r + cyan_r * 0.65 + core_eye * 0.92) * guard, 0.0, 1.0)
    out_g = np.clip((gold_g + cyan_g * 0.65 + core_eye * 0.98) * guard, 0.0, 1.0)
    out_b = np.clip((gold_b + cyan_b * 0.65 + core_eye * 1.00) * guard, 0.0, 1.0)
    out_a = np.clip(
        np.maximum(
            np.clip(sigil_c * 1.08 + sigil_gl * 0.52, 0.0, 1.0),
            np.clip(qi_field * 0.72 + core_eye * 0.75, 0.0, 1.0),
        )
        * guard,
        0.0,
        1.0,
    )
    rgba = np.stack([out_r, out_g, out_b, out_a], axis=-1)
    _zero_border_channels(rgba, (0, 1, 2, 3), margin_px=4)

    nodes = [
        "attribwrangle",
        "sopimport",
        "rasterizecurves",
        "curlnoise",
        "worleynoise",
        "distort",
        "sdfshape",
        "sdftomono",
        "glow",
        "blur",
        "rop_image",
    ]
    return _to_u8(rgba), nodes


# ---------------------------------------------------------------------------
# Map 2: `dugu_nine_break_slash.png` (512x512 linear RGBA8, 4px border = 0)
# ---------------------------------------------------------------------------


def bake_map2_dugu_nine_break_slash(hou: Any, tmp_dir: Path) -> tuple[np.ndarray, list[str]]:
    """Razor void-silver 9-break counter vectors + crystalline weapon-break micro-fracture flash."""
    hou.hipFile.clear(suppress_save_prompt=True)
    hou.setFps(24)
    hou.setFrame(1)
    obj = hou.node("/obj")
    cn = obj.createNode("copnet", "dugu_nine_break_cop")
    sz = 512
    ss = 1024

    # 2A. 9 razor-tapered asymmetrical counter-break sword vectors (`独孤九剑` 9 breaks!)
    vectors_vex = """
// 9 counter-break blade angles (deg): master break -16 deg + secondary intercept +24 deg + 7 tactical vectors
float angles[] = {-16.0, 24.0, -4.0, -34.0, 56.0, -68.0, 114.0, 6.0, -48.0};
float spans[]  = {0.86,  0.66, 0.56,  0.52, 0.44,  0.40,  0.38, 0.48,  0.34};
float widths[] = {0.032, 0.020,0.015, 0.013,0.011, 0.010, 0.010,0.012, 0.009};

for (int v = 0; v < 9; v++) {
    float ang = radians(angles[v]);
    float L = spans[v];
    float w0 = widths[v];
    // Slight asymmetrical offset for dynamic combat counter feel (never rigid star symmetry)
    float off_r = (v < 2) ? 0.0 : (0.018 * sin(float(v) * 2.4));
    vector dir = set(cos(ang), sin(ang), 0.0);
    vector nrm = set(-sin(ang), cos(ang), 0.0);
    int prim = addprim(0, "polyline");
    for (int i = 0; i <= 48; i++) {
        float k = float(i) / 48.0;
        float s = lerp(-L * (v == 0 ? 1.0 : 0.85), L, k);
        float d = abs(s) / L;
        // Subtle whip-arc camber on master slash
        float curve = (v == 0) ? (0.038 * (1.0 - d * d)) : (0.012 * sin(k * 3.14159));
        vector pos = dir * s + nrm * (off_r + curve);
        int pt = addpoint(0, pos);
        float w = w0 * exp(-d * 4.4) + (w0 * 0.28) * pow(max(0.0, 1.0 - d), 1.8);
        setpointattrib(0, "width", pt, max(0.0014, w));
        addvertex(0, prim, pt);
    }
}
"""
    rc_vec = _make_sop_raster(obj, cn, "dugu_vec_geo", vectors_vex, "dugu_vec", border="constant")

    # 2B. Micro-fracture splinters + tight twin shock-break crescent shards around the break epicenter
    fracture_vex = """
// 28 fine void-silver micro-fracture splinters bursting off the break-point
for (int i = 0; i < 28; i++) {
    float h0 = frac(sin(float(i + 5) * 23.171) * 43758.5453);
    float h1 = frac(sin(float(i + 5) * 67.891) * 29481.3711);
    float h2 = frac(sin(float(i + 5) * 41.337) * 18374.1923);
    float ang = (float(i) / 28.0) * 6.2831853 + (h0 - 0.5) * 0.16;
    // Favor velocity along master -16 deg shear plane
    float shear = 0.72 + 0.45 * pow(abs(cos(ang + radians(16.0))), 1.5);
    float r0 = 0.04 + 0.09 * h1;
    float r1 = min(0.76, (0.20 + 0.36 * h2) * shear);
    float w_root = 0.0068 + 0.0048 * h1;
    int prim = addprim(0, "polyline");
    for (int s = 0; s <= 12; s++) {
        float k = float(s) / 12.0;
        float rr = lerp(r0, r1, k);
        float kink = 0.012 * sin(k * 12.56637 + h2 * 6.28318) * k;
        vector d = set(cos(ang), sin(ang), 0.0);
        vector n = set(-sin(ang), cos(ang), 0.0);
        int pt = addpoint(0, d * rr + n * kink);
        setpointattrib(0, "width", pt, max(0.0014, w_root * pow(1.0 - k, 1.35)));
        addvertex(0, prim, pt);
    }
}
// Twin fractured steel-break shock arcs (upper-right & lower-left counter shock brackets)
for (int a_idx = 0; a_idx < 2; a_idx++) {
    float base_a = (a_idx == 0) ? radians(-16.0) : radians(164.0);
    for (int ring = 0; ring < 2; ring++) {
        float r_arc = (ring == 0) ? 0.24 : 0.39;
        float span_a = (ring == 0) ? 0.95 : 0.68;
        int prim = addprim(0, "polyline");
        for (int i = 0; i <= 24; i++) {
            float k = float(i) / 24.0;
            float ang = base_a + (k - 0.5) * span_a;
            float jag = 0.012 * sin(k * 18.8495 + float(ring) * 2.0);
            int pt = addpoint(0, set(cos(ang) * (r_arc + jag), sin(ang) * (r_arc + jag), 0.0));
            float env = sin(k * 3.14159265);
            setpointattrib(0, "width", pt, max(0.0016, (ring == 0 ? 0.010 : 0.007) * pow(env, 0.7)));
            addvertex(0, prim, pt);
        }
    }
}
"""
    rc_shk = _make_sop_raster(obj, cn, "dugu_shk_geo", fracture_vex, "dugu_shk", border="constant")

    # Copernicus directional master-slash streakblur + Worley glass-shatter facets + optical bloom
    sb_slash = cn.createNode("streakblur", "dugu_master_streak")
    sb_slash.setInput(0, rc_vec, 0)
    _set_parm_if_exists(sb_slash, "border", "constant")
    sb_slash.parm("angle").set(-16.0)
    sb_slash.parm("length").set(0.20)

    bl_vec_aa = cn.createNode("blur", "dugu_vec_aa")
    bl_vec_aa.setInput(0, rc_vec, 0)
    bl_vec_aa.parm("units").set("pixels")
    bl_vec_aa.parm("size_pixel").set(1.1)

    bl_shk_aa = cn.createNode("blur", "dugu_shk_aa")
    bl_shk_aa.setInput(0, rc_shk, 0)
    bl_shk_aa.parm("units").set("pixels")
    bl_shk_aa.parm("size_pixel").set(1.1)

    hd_shk = cn.createNode("heatdistort", "dugu_shk_heat")
    hd_shk.setInput(0, rc_shk, 0)
    hd_shk.parm("globaldistortscale").set(0.005)

    bl_shk_halo = cn.createNode("blur", "dugu_shk_halo")
    bl_shk_halo.setInput(0, hd_shk, 0)
    bl_shk_halo.parm("units").set("pixels")
    bl_shk_halo.parm("size_pixel").set(6.0)

    # Crystalline weapon-break Worley F2-F1 micro-fracture cracks around break point
    w_crack = cn.createNode("worleynoise", "dugu_fracture_worley")
    w_crack.parm("elementsize").set(0.16)
    w_crack.parm("jitter").set(0.95)
    c_warp = cn.createNode("curlnoise", "dugu_fracture_curl")
    c_warp.parm("elementsize").set(0.22)
    c_warp.parm("amplitude").set(0.45)
    d_crack = cn.createNode("distort", "dugu_dist_crack")
    d_crack.setInput(0, w_crack, 2)  # F2-F1 border
    d_crack.setInput(1, c_warp, 0)
    d_crack.parm("border").set("clamp")
    d_crack.parm("scale").set(0.025)

    sdf_core = cn.createNode("sdfshape", "dugu_core_sdf")
    sdf_core.parm("basictype").set("circle")
    sdf_core.parm("circle_radius").set(0.045)
    core_m = cn.createNode("sdftomono", "dugu_core_mask")
    core_m.setInput(0, sdf_core, 0)

    gl_vec = cn.createNode("glow", "dugu_vec_glow")
    gl_vec.setInput(0, rc_vec, 0)
    gl_vec.parm("threshold").set(0.04)
    gl_vec.parm("units").set("pixels")
    gl_vec.parm("size_pixel").set(16.0)
    gl_vec.parm("scalesx").set(2.4)
    gl_vec.parm("scalesy").set(0.85)
    gl_vec.parm("bright").set(1.45)

    vec_c = _norm01(_resize_f32(_mono(_render_cop(cn, bl_vec_aa, 0, tmp_dir / "_m2_vec.png", w=ss, h=ss)), sz, sz), 0.0, 99.85)
    str_c = _norm01(_resize_f32(_mono(_render_cop(cn, sb_slash, 0, tmp_dir / "_m2_str.png", w=ss, h=ss)), sz, sz), 0.0, 99.85)
    gl_c = _norm01(_mono(_render_cop(cn, gl_vec, 0, tmp_dir / "_m2_glow.png", w=sz, h=sz)), 0.0, 99.8)
    shk_c = _norm01(_resize_f32(_mono(_render_cop(cn, bl_shk_aa, 0, tmp_dir / "_m2_shk.png", w=ss, h=ss)), sz, sz), 0.0, 99.8)
    shk_h = _norm01(_resize_f32(_mono(_render_cop(cn, bl_shk_halo, 0, tmp_dir / "_m2_shkh.png", w=ss, h=ss)), sz, sz), 0.0, 99.7)
    crack_raw = _mono(_render_cop(cn, d_crack, 0, tmp_dir / "_m2_crack.png", w=sz, h=sz))
    _ = _mono(_render_cop(cn, core_m, 0, tmp_dir / "_m2_core.png", w=sz, h=sz))

    guard = _circular_zero_guard(sz, r_start=0.80, r_end=0.955, margin_px=4)
    yy, xx = np.mgrid[0:sz, 0:sz].astype(np.float32)
    nx = (xx + 0.5) / sz * 2.0 - 1.0
    ny = (yy + 0.5) / sz * 2.0 - 1.0
    rad = np.hypot(nx, ny)

    # Rotate image-space coords (+Y downward) coaxially with Copernicus -16 deg (+Y upward) master counter-slash!
    ang_m = math.radians(16.0)
    rx = nx * math.cos(ang_m) + ny * math.sin(ang_m)
    ry = -nx * math.sin(ang_m) + ny * math.cos(ang_m)
    opt_slash = np.exp(-np.abs(rx) * 1.95) / (1.0 + (ry / 0.014) ** 2)

    crack_scale = max(float(np.percentile(crack_raw, 95.0)), 0.08)
    crack_lines = np.exp(-np.clip(crack_raw / crack_scale, 0.0, 1.0) * 22.0) * np.exp(-((rad / 0.42) ** 2))
    pin_core = np.exp(-((rad / 0.052) ** 2)) * 1.30

    blade_spine = np.clip(vec_c * 1.25 + str_c * 0.85 + opt_slash * 0.92 + pin_core, 0.0, 1.55)
    shatter = np.clip(shk_c * 1.15 + shk_h * 0.45 + crack_lines * 0.78, 0.0, 1.35)
    halo = np.clip(gl_c * 0.80, 0.0, 1.0)

    # Void-silver + glacial celadon-steel linear HDR palette (zero cartoon orange, zero magenta!)
    out_r = np.clip((blade_spine * 0.94 + shatter * 0.72 + halo * 0.54) * guard, 0.0, 1.0)
    out_g = np.clip((blade_spine * 0.98 + shatter * 0.88 + halo * 0.78) * guard, 0.0, 1.0)
    out_b = np.clip((blade_spine * 1.00 + shatter * 1.00 + halo * 1.00) * guard, 0.0, 1.0)
    out_a = np.clip(
        np.maximum(
            np.clip(blade_spine * 0.96 + halo * 0.48, 0.0, 1.0),
            np.clip(shatter * 0.92, 0.0, 1.0),
        )
        * guard,
        0.0,
        1.0,
    )
    rgba = np.stack([out_r, out_g, out_b, out_a], axis=-1)
    _zero_border_channels(rgba, (0, 1, 2, 3), margin_px=4)

    nodes = [
        "attribwrangle",
        "sopimport",
        "rasterizecurves",
        "curlnoise",
        "worleynoise",
        "distort",
        "streakblur",
        "sdfshape",
        "sdftomono",
        "glow",
        "heatdistort",
        "blur",
        "rop_image",
    ]
    return _to_u8(rgba), nodes


# ---------------------------------------------------------------------------
# Map 3: `boss_domain_decals_atlas.png` (512x512 2x2 quad-atlas, 4px 0-border/quad)
# ---------------------------------------------------------------------------


def bake_map3_boss_domain_decals_atlas(hou: Any, tmp_dir: Path) -> tuple[np.ndarray, list[str]]:
    """2x2 Boss Domain Decals Quad-Atlas (256x256 per tile, baked 2x SS 512x512 in Copernicus 2.0):
      Q1 (TL): Sonic Guqin concentric ink-gold acoustic wave rings
      Q2 (TR): Frost War-Fan 6-fold crystalline ice-needle burst & frost vortex
      Q3 (BL): Storm War-Hammer cracked radial lightning-fissure impact crater
      Q4 (BR): Crimson Soft-Whip / Golden Dragon-Qi dual spiral qi vortex
    """
    hou.hipFile.clear(suppress_save_prompt=True)
    hou.setFps(24)
    hou.setFrame(1)
    obj = hou.node("/obj")
    qsz = 256
    qss = 512
    guard_q = _circular_zero_guard(qsz, r_start=0.80, r_end=0.94, margin_px=4)
    yy, xx = np.mgrid[0:qsz, 0:qsz].astype(np.float32)
    nx = (xx + 0.5) / qsz * 2.0 - 1.0
    ny = (yy + 0.5) / qsz * 2.0 - 1.0
    rad = np.hypot(nx, ny)
    ang = np.arctan2(ny, nx)

    # ---- Q1 (Top-Left): Sonic Guqin (`天魔八音琴`) concentric ink-gold acoustic waves ----
    cn_q1 = obj.createNode("copnet", "q1_guqin_cop")
    q1_vex = """
// 5 concentric imperial acoustic resonance rings + subtle harmonic Chladni modulation + 7-string chord glints
float radii[] = {0.17, 0.32, 0.47, 0.63, 0.78};
float amps[]  = {0.007, 0.011, 0.015, 0.018, 0.016};
int freqs[]   = {4, 6, 8, 8, 12};
for (int r_i = 0; r_i < 5; r_i++) {
    int prim = addprim(0, "polyline");
    float R = radii[r_i];
    float A = amps[r_i];
    float F = float(freqs[r_i]);
    float ph = float(r_i) * 0.7854;
    float w_base = 0.020 - 0.0022 * float(r_i);
    for (int i = 0; i <= 128; i++) {
        float t = (float(i) / 128.0) * 6.2831853;
        float rr = R + A * sin(t * F + ph) + 0.004 * cos(t * (F * 2.0) - ph);
        int pt = addpoint(0, set(cos(t) * rr, sin(t) * rr, 0.0));
        float crest = 0.60 + 0.40 * abs(sin(t * F * 0.5 + ph));
        setpointattrib(0, "width", pt, max(0.005, w_base * crest));
        addvertex(0, prim, pt);
    }
}
// 8 radial acoustic resonance nodal axes
for (int k = 0; k < 8; k++) {
    float a = float(k) * 0.7853982;
    vector d = set(cos(a), sin(a), 0.0);
    int prim = addprim(0, "polyline");
    for (int i = 0; i <= 16; i++) {
        float f = float(i) / 16.0;
        float rr = lerp(0.14, 0.80, f);
        int pt = addpoint(0, d * rr);
        setpointattrib(0, "width", pt, 0.007 * sin(f * 3.14159));
        addvertex(0, prim, pt);
    }
}
// Plucked 7-string Guqin chord resonance lines across epicenter
for (int s = -3; s <= 3; s++) {
    float off = float(s) * 0.052;
    float half_l = sqrt(max(0.02, 0.24 * 0.24 - off * off));
    int prim = addprim(0, "polyline");
    for (int i = 0; i <= 20; i++) {
        float k = float(i) / 20.0;
        float x = lerp(-half_l, half_l, k);
        float vib = 0.014 * sin(k * 3.14159265) * sin(k * 9.42478 + float(s));
        int pt = addpoint(0, set(x, off + vib, 0.0));
        setpointattrib(0, "width", pt, max(0.0025, 0.007 * sin(k * 3.14159)));
        addvertex(0, prim, pt);
    }
}
"""
    rc_q1 = _make_sop_raster(obj, cn_q1, "q1_guqin_geo", q1_vex, "q1_guqin", border="constant")
    bl_q1 = cn_q1.createNode("blur", "q1_aa")
    bl_q1.setInput(0, rc_q1, 0)
    bl_q1.parm("units").set("pixels")
    bl_q1.parm("size_pixel").set(1.2)
    gl_q1 = cn_q1.createNode("glow", "q1_glow")
    gl_q1.setInput(0, rc_q1, 0)
    gl_q1.parm("threshold").set(0.05)
    gl_q1.parm("units").set("pixels")
    gl_q1.parm("size_pixel").set(10.0)
    gl_q1.parm("bright").set(1.4)

    q1_line = _norm01(_resize_f32(_mono(_render_cop(cn_q1, bl_q1, 0, tmp_dir / "_q1_l.png", w=qss, h=qss)), qsz, qsz), 0.0, 99.5)
    q1_glow = _norm01(_resize_f32(_mono(_render_cop(cn_q1, gl_q1, 0, tmp_dir / "_q1_g.png", w=qss, h=qss)), qsz, qsz), 0.0, 99.4)
    q1_rip = 0.5 + 0.5 * np.sin(rad * 32.0 + 0.25 * np.cos(ang * 8.0))
    q1_core = np.exp(-((rad / 0.16) ** 2)) * 0.72
    q1_e = np.clip(q1_line * 1.18 + q1_glow * 0.68 + q1_core + q1_rip * np.exp(-((rad / 0.62) ** 2)) * 0.22, 0.0, 1.40)
    # Rich imperial antique-gold & warm ivory acoustic waves (zero greenish cast!)
    q1_rgba = np.stack(
        [
            np.clip((q1_e * 1.00) * guard_q, 0.0, 1.0),
            np.clip((q1_line * 0.80 + q1_glow * 0.46 + q1_core * 0.86 + q1_rip * np.exp(-((rad / 0.62) ** 2)) * 0.14) * guard_q, 0.0, 1.0),
            np.clip((q1_line * 0.36 + q1_glow * 0.14 + q1_core * 0.48) * guard_q, 0.0, 1.0),
            np.clip(np.clip(q1_line * 1.08 + q1_glow * 0.76 + q1_core * 0.85, 0.0, 1.0) * guard_q, 0.0, 1.0),
        ],
        axis=-1,
    )
    _zero_border_channels(q1_rgba, (0, 1, 2, 3), margin_px=4)

    # ---- Q2 (Top-Right): Frost War-Fan (`寒霜折扇`) 6-fold ice-needle burst & frost vortex ----
    cn_q2 = obj.createNode("copnet", "q2_frost_cop")
    q2_vex = """
// 6 primary dendritic crystal ice-needles + crisp 60-degree crystal side ferns
for (int a_i = 0; a_i < 6; a_i++) {
    float a0 = float(a_i) * 1.04719755;
    vector d = set(cos(a0), sin(a0), 0.0);
    int pmain = addprim(0, "polyline");
    for (int i = 0; i <= 20; i++) {
        float k = float(i) / 20.0;
        int pt = addpoint(0, d * lerp(0.03, 0.78, k));
        setpointattrib(0, "width", pt, max(0.003, 0.022 * pow(1.0 - k, 1.15)));
        addvertex(0, pmain, pt);
    }
    // 3 pairs of 60-deg crystalline side needles per main frost axis
    for (int b = 0; b < 3; b++) {
        float rb = 0.20 + float(b) * 0.18;
        float blen = 0.22 - float(b) * 0.045;
        vector root = d * rb;
        for (int s = -1; s <= 1; s += 2) {
            float ba = a0 + float(s) * 0.96;
            vector bd = set(cos(ba), sin(ba), 0.0);
            int pb = addprim(0, "polyline");
            for (int j = 0; j <= 10; j++) {
                float fk = float(j) / 10.0;
                int pt = addpoint(0, root + bd * (blen * fk));
                setpointattrib(0, "width", pt, max(0.0024, 0.013 * (1.0 - 0.78 * fk)));
                addvertex(0, pb, pt);
            }
        }
    }
}
// 12 sweeping frost-gale vortex ribbons wrapping around the crystal burst
for (int v = 0; v < 12; v++) {
    float a0 = float(v) * 0.5235988 + 0.26;
    int prim = addprim(0, "polyline");
    for (int i = 0; i <= 24; i++) {
        float k = float(i) / 24.0;
        float r = lerp(0.18, 0.82, k);
        float a = a0 + 0.95 * pow(k, 1.15);
        int pt = addpoint(0, set(cos(a) * r, sin(a) * r, 0.0));
        setpointattrib(0, "width", pt, max(0.0026, 0.012 * sin(k * 3.14159)));
        addvertex(0, prim, pt);
    }
}
"""
    rc_q2 = _make_sop_raster(obj, cn_q2, "q2_frost_geo", q2_vex, "q2_frost", border="constant")
    w_q2 = cn_q2.createNode("worleynoise", "q2_ice_facets")
    w_q2.parm("elementsize").set(0.19)
    w_q2.parm("jitter").set(0.85)
    bl_q2 = cn_q2.createNode("blur", "q2_aa")
    bl_q2.setInput(0, rc_q2, 0)
    bl_q2.parm("units").set("pixels")
    bl_q2.parm("size_pixel").set(1.2)
    gl_q2 = cn_q2.createNode("glow", "q2_glow")
    gl_q2.setInput(0, rc_q2, 0)
    gl_q2.parm("threshold").set(0.04)
    gl_q2.parm("units").set("pixels")
    gl_q2.parm("size_pixel").set(11.0)
    gl_q2.parm("bright").set(1.4)

    q2_ice = _norm01(_resize_f32(_mono(_render_cop(cn_q2, bl_q2, 0, tmp_dir / "_q2_i.png", w=qss, h=qss)), qsz, qsz), 0.0, 99.6)
    q2_glow = _norm01(_resize_f32(_mono(_render_cop(cn_q2, gl_q2, 0, tmp_dir / "_q2_g.png", w=qss, h=qss)), qsz, qsz), 0.0, 99.5)
    q2_fac_raw = _mono(_render_cop(cn_q2, w_q2, 2, tmp_dir / "_q2_f.png", w=qsz, h=qsz))
    q2_fac = np.exp(-np.clip(q2_fac_raw / max(float(np.percentile(q2_fac_raw, 95.0)), 0.08), 0.0, 1.0) * 14.0) * np.exp(-((rad / 0.56) ** 2))
    q2_core = np.exp(-((rad / 0.14) ** 2)) * 0.85
    q2_rgba = np.stack(
        [
            np.clip((q2_ice * 0.78 + q2_glow * 0.24 + q2_core * 0.92 + q2_fac * 0.30) * guard_q, 0.0, 1.0),
            np.clip((q2_ice * 0.98 + q2_glow * 0.78 + q2_core * 1.00 + q2_fac * 0.65) * guard_q, 0.0, 1.0),
            np.clip((q2_ice * 1.00 + q2_glow * 0.88 + q2_core * 1.00 + q2_fac * 0.78) * guard_q, 0.0, 1.0),
            np.clip(np.clip(q2_ice * 1.06 + q2_glow * 0.68 + q2_fac * 0.45 + q2_core * 0.85, 0.0, 1.0) * guard_q, 0.0, 1.0),
        ],
        axis=-1,
    )
    _zero_border_channels(q2_rgba, (0, 1, 2, 3), margin_px=4)

    # ---- Q3 (Bottom-Left): Storm War-Hammer (`雷霆重锤`) cracked radial lightning-fissure crater ----
    cn_q3 = obj.createNode("copnet", "q3_storm_cop")
    q3_vex = """
// 12 jagged branching seismic lightning fissures radiating from hammer-crushed epicenter
for (int i = 0; i < 12; i++) {
    float h0 = frac(sin(float(i + 1) * 19.317) * 43758.5453);
    float h1 = frac(sin(float(i + 1) * 53.719) * 29183.1731);
    float a0 = (float(i) / 12.0) * 6.2831853 + (h0 - 0.5) * 0.18;
    float r_max = 0.64 + 0.18 * h1;
    int prim = addprim(0, "polyline");
    vector fork_pt = set(0, 0, 0);
    for (int s = 0; s <= 18; s++) {
        float k = float(s) / 18.0;
        float r = lerp(0.06, r_max, k);
        // Sharp lightning zig-zag kinks
        float zig = 0.065 * sin(k * 18.8495 + float(i) * 1.7) * k;
        float a = a0 + zig;
        vector p = set(cos(a) * r, sin(a) * r, 0.0);
        int pt = addpoint(0, p);
        setpointattrib(0, "width", pt, max(0.0032, (0.022 + 0.008 * h0) * pow(1.0 - k, 1.05)));
        addvertex(0, prim, pt);
        if (s == 8) fork_pt = p;
    }
    // Secondary branched fracture crack
    float fa = a0 + ((i % 2 == 0) ? 0.52 : -0.52);
    int fp = addprim(0, "polyline");
    for (int j = 0; j <= 10; j++) {
        float fk = float(j) / 10.0;
        float dist = fk * (0.24 + 0.12 * h0);
        vector p = fork_pt + set(cos(fa + 0.14 * sin(fk * 12.0)) * dist, sin(fa + 0.14 * sin(fk * 12.0)) * dist, 0.0);
        int pt = addpoint(0, p);
        setpointattrib(0, "width", pt, max(0.0024, 0.013 * (1.0 - 0.72 * fk)));
        addvertex(0, fp, pt);
    }
}
// Shattered concentric impact crater rim fractures
for (int ring = 0; ring < 2; ring++) {
    float R = (ring == 0) ? 0.25 : 0.48;
    int prim = addprim(0, "polyline");
    for (int i = 0; i <= 48; i++) {
        float a = (float(i) / 48.0) * 6.2831853;
        float jag = 0.024 * sin(a * 7.0 + float(ring) * 2.1) + 0.014 * cos(a * 13.0);
        int pt = addpoint(0, set(cos(a) * (R + jag), sin(a) * (R + jag), 0.0));
        setpointattrib(0, "width", pt, (ring == 0 ? 0.014 : 0.009) * (0.55 + 0.45 * abs(sin(a * 6.0))));
        addvertex(0, prim, pt);
    }
}
"""
    rc_q3 = _make_sop_raster(obj, cn_q3, "q3_storm_geo", q3_vex, "q3_storm", border="constant")
    w_q3 = cn_q3.createNode("worleynoise", "q3_crater_slabs")
    w_q3.parm("elementsize").set(0.22)
    w_q3.parm("jitter").set(0.92)
    c_q3 = cn_q3.createNode("curlnoise", "q3_curl")
    c_q3.parm("elementsize").set(0.20)
    c_q3.parm("amplitude").set(0.45)
    d_q3w = cn_q3.createNode("distort", "q3_dist_slabs")
    d_q3w.setInput(0, w_q3, 2)
    d_q3w.setInput(1, c_q3, 0)
    d_q3w.parm("border").set("clamp")
    d_q3w.parm("scale").set(0.03)
    bl_q3 = cn_q3.createNode("blur", "q3_aa")
    bl_q3.setInput(0, rc_q3, 0)
    bl_q3.parm("units").set("pixels")
    bl_q3.parm("size_pixel").set(1.2)
    gl_q3 = cn_q3.createNode("glow", "q3_glow")
    gl_q3.setInput(0, rc_q3, 0)
    gl_q3.parm("threshold").set(0.04)
    gl_q3.parm("units").set("pixels")
    gl_q3.parm("size_pixel").set(12.0)
    gl_q3.parm("bright").set(1.55)

    q3_crack = _norm01(_resize_f32(_mono(_render_cop(cn_q3, bl_q3, 0, tmp_dir / "_q3_c.png", w=qss, h=qss)), qsz, qsz), 0.0, 99.6)
    q3_glow = _norm01(_resize_f32(_mono(_render_cop(cn_q3, gl_q3, 0, tmp_dir / "_q3_g.png", w=qss, h=qss)), qsz, qsz), 0.0, 99.5)
    q3_slab_raw = _mono(_render_cop(cn_q3, d_q3w, 0, tmp_dir / "_q3_s.png", w=qsz, h=qsz))
    q3_slab = np.exp(-np.clip(q3_slab_raw / max(float(np.percentile(q3_slab_raw, 95.0)), 0.08), 0.0, 1.0) * 16.0) * np.exp(-((rad / 0.58) ** 2))
    q3_core = np.exp(-((rad / 0.14) ** 2)) * 1.10
    q3_hot = np.clip(q3_crack * 1.15 + q3_slab * 0.55 + q3_core, 0.0, 1.45)
    q3_rgba = np.stack(
        [
            np.clip((q3_hot * 1.00 + q3_glow * 0.85) * guard_q, 0.0, 1.0),
            np.clip((q3_hot * 0.78 + q3_glow * 0.48 + q3_core * 0.35) * guard_q, 0.0, 1.0),
            np.clip((q3_crack * 0.42 + q3_core * 0.65 + q3_glow * 0.12) * guard_q, 0.0, 1.0),
            np.clip(np.clip(q3_crack * 1.08 + q3_glow * 0.75 + q3_slab * 0.55 + q3_core * 0.90, 0.0, 1.0) * guard_q, 0.0, 1.0),
        ],
        axis=-1,
    )
    _zero_border_channels(q3_rgba, (0, 1, 2, 3), margin_px=4)

    # ---- Q4 (Bottom-Right): Crimson Soft-Whip / Golden Dragon-Qi dual spiral vortex ----
    cn_q4 = obj.createNode("copnet", "q4_spiral_cop")
    # Split into Arm A (Crimson Soft-Whip) and Arm B (Golden Dragon-Qi) for true dual-hue spiraling!
    q4_arm_a_vex = """
for (int strand = 0; strand < 7; strand++) {
    float a_off = float(strand) * 0.095;
    float r_off = float(strand) * 0.012;
    int prim = addprim(0, "polyline");
    float w0 = (strand == 0) ? 0.032 : (0.016 - 0.0014 * float(strand));
    for (int i = 0; i <= 48; i++) {
        float k = float(i) / 48.0;
        float r = lerp(0.08 + r_off, 0.82, pow(k, 0.88));
        float a = a_off + k * 4.75 + 0.10 * sin(k * 9.42478 + float(strand));
        int pt = addpoint(0, set(cos(a) * r, sin(a) * r, 0.0));
        float env = pow(sin(clamp(k, 0.02, 0.98) * 3.14159265), 0.55);
        setpointattrib(0, "width", pt, max(0.0028, w0 * env));
        addvertex(0, prim, pt);
    }
}
"""
    q4_arm_b_vex = """
for (int strand = 0; strand < 7; strand++) {
    float a_off = 3.14159265 + float(strand) * 0.095;
    float r_off = float(strand) * 0.012;
    int prim = addprim(0, "polyline");
    float w0 = (strand == 0) ? 0.032 : (0.016 - 0.0014 * float(strand));
    for (int i = 0; i <= 48; i++) {
        float k = float(i) / 48.0;
        float r = lerp(0.08 + r_off, 0.82, pow(k, 0.88));
        float a = a_off + k * 4.75 + 0.10 * sin(k * 9.42478 + float(strand) + 1.5);
        int pt = addpoint(0, set(cos(a) * r, sin(a) * r, 0.0));
        float env = pow(sin(clamp(k, 0.02, 0.98) * 3.14159265), 0.55);
        setpointattrib(0, "width", pt, max(0.0028, w0 * env));
        addvertex(0, prim, pt);
    }
}
"""
    rc_q4a = _make_sop_raster(obj, cn_q4, "q4_whip_geo", q4_arm_a_vex, "q4_whip", border="constant")
    rc_q4b = _make_sop_raster(obj, cn_q4, "q4_dragon_geo", q4_arm_b_vex, "q4_dragon", border="constant")
    c_q4 = cn_q4.createNode("curlnoise", "q4_curl")
    c_q4.parm("elementsize").set(0.24)
    c_q4.parm("amplitude").set(0.55)
    d_q4a = cn_q4.createNode("distort", "q4_dist_a")
    d_q4a.setInput(0, rc_q4a, 0)
    d_q4a.setInput(1, c_q4, 0)
    d_q4a.parm("border").set("constant")
    d_q4a.parm("scale").set(0.022)
    d_q4b = cn_q4.createNode("distort", "q4_dist_b")
    d_q4b.setInput(0, rc_q4b, 0)
    d_q4b.setInput(1, c_q4, 0)
    d_q4b.parm("border").set("constant")
    d_q4b.parm("scale").set(0.022)
    gl_q4a = cn_q4.createNode("glow", "q4_glow_a")
    gl_q4a.setInput(0, d_q4a, 0)
    gl_q4a.parm("threshold").set(0.04)
    gl_q4a.parm("units").set("pixels")
    gl_q4a.parm("size_pixel").set(10.0)
    gl_q4a.parm("bright").set(1.35)
    gl_q4b = cn_q4.createNode("glow", "q4_glow_b")
    gl_q4b.setInput(0, d_q4b, 0)
    gl_q4b.parm("threshold").set(0.04)
    gl_q4b.parm("units").set("pixels")
    gl_q4b.parm("size_pixel").set(10.0)
    gl_q4b.parm("bright").set(1.35)

    q4a = _norm01(_resize_f32(_mono(_render_cop(cn_q4, d_q4a, 0, tmp_dir / "_q4_a.png", w=qss, h=qss)), qsz, qsz), 0.0, 99.5)
    q4ag = _norm01(_resize_f32(_mono(_render_cop(cn_q4, gl_q4a, 0, tmp_dir / "_q4_ag.png", w=qss, h=qss)), qsz, qsz), 0.0, 99.4)
    q4b = _norm01(_resize_f32(_mono(_render_cop(cn_q4, d_q4b, 0, tmp_dir / "_q4_b.png", w=qss, h=qss)), qsz, qsz), 0.0, 99.5)
    q4bg = _norm01(_resize_f32(_mono(_render_cop(cn_q4, gl_q4b, 0, tmp_dir / "_q4_bg.png", w=qss, h=qss)), qsz, qsz), 0.0, 99.4)
    q4_eye = np.exp(-((rad / 0.13) ** 2)) * 0.90

    # Arm A = crimson-vermilion soft-whip silk; Arm B = imperial golden dragon-qi
    e_a = q4a * 1.15 + q4ag * 0.55
    e_b = q4b * 1.15 + q4bg * 0.55
    q4_rgba = np.stack(
        [
            np.clip((e_a * 1.00 + e_b * 1.00 + q4_eye * 1.00) * guard_q, 0.0, 1.0),
            np.clip((e_a * 0.34 + e_b * 0.86 + q4_eye * 0.94) * guard_q, 0.0, 1.0),
            np.clip((e_a * 0.20 + e_b * 0.38 + q4_eye * 0.72) * guard_q, 0.0, 1.0),
            np.clip(np.clip(np.maximum(e_a, e_b) * 0.98 + q4_eye * 0.85, 0.0, 1.0) * guard_q, 0.0, 1.0),
        ],
        axis=-1,
    )
    _zero_border_channels(q4_rgba, (0, 1, 2, 3), margin_px=4)

    atlas = np.zeros((qsz * 2, qsz * 2, 4), dtype=np.float32)
    atlas[0:qsz, 0:qsz, :] = q1_rgba
    atlas[0:qsz, qsz : qsz * 2, :] = q2_rgba
    atlas[qsz : qsz * 2, 0:qsz, :] = q3_rgba
    atlas[qsz : qsz * 2, qsz : qsz * 2, :] = q4_rgba

    nodes = [
        "attribwrangle",
        "sopimport",
        "rasterizecurves",
        "curlnoise",
        "worleynoise",
        "distort",
        "glow",
        "blur",
        "rop_image",
    ]
    return _to_u8(atlas), nodes


# ---------------------------------------------------------------------------
# Map 4: `secret_dungeon_runes_mist.png` (512x512 linear RGBA8)
# ---------------------------------------------------------------------------


def bake_map4_secret_dungeon_runes_mist(hou: Any, tmp_dir: Path) -> tuple[np.ndarray, list[str]]:
    """Carved ancient WuXing (`五行`) + Bagua puzzle seal glyphs (R/G), seamless cold-draft mist (B), clean alpha (A)."""
    hou.hipFile.clear(suppress_save_prompt=True)
    hou.setFps(24)
    hou.setFrame(1)
    obj = hou.node("/obj")
    cn = obj.createNode("copnet", "secret_dungeon_cop")
    sz = 512
    ss = 1024

    # 4A. Carved ancient WuXing (`五行`) pentagram + 5 elemental station emblems + inner Bagua lock-ring
    runes_vex = """
function void add_poly(int sides; float r; float rot; float w) {
    int prim = addprim(0, "polyline");
    for (int i = 0; i <= sides; i++) {
        float a = rot + (float(i) / float(sides)) * 6.2831853;
        int pt = addpoint(0, set(cos(a) * r, sin(a) * r, 0.0));
        setpointattrib(0, "width", pt, w);
        addvertex(0, prim, pt);
    }
}
function void add_seg(vector p0; vector p1; float w; int steps) {
    int prim = addprim(0, "polyline");
    for (int i = 0; i <= steps; i++) {
        float k = float(i) / float(steps);
        int pt = addpoint(0, lerp(p0, p1, k));
        setpointattrib(0, "width", pt, w);
        addvertex(0, prim, pt);
    }
}

// Outer ancient carved stone medallion border + archaic fretwork notches
add_poly(96, 0.855, 0.0, 0.020);
add_poly(96, 0.785, 0.0, 0.011);
add_poly(96, 0.430, 0.0, 0.014);
add_poly(96, 0.220, 0.0, 0.012);

for (int n = 0; n < 20; n++) {
    float a = (float(n) / 20.0) * 6.2831853;
    vector d = set(cos(a), sin(a), 0.0);
    add_seg(d * 0.785, d * 0.855, 0.009, 4);
}

// 5 WuXing (`五行`: Metal, Water, Wood, Fire, Earth) stations at pentagon vertices (r = 0.605)
vector pts[];
for (int i = 0; i < 5; i++) {
    float a = 1.5707963 - float(i) * 1.2566371;
    append(pts, set(cos(a) * 0.605, sin(a) * 0.605, 0.0));
}
// Generating cycle pentagon (outer ring) + overcoming cycle star (inner web)
for (int i = 0; i < 5; i++) {
    vector p0 = pts[i];
    vector p1 = pts[(i + 1) % 5];
    vector p2 = pts[(i + 2) % 5];
    // Trim near station circles so glyphs stay clean inside their medallions
    vector d01 = normalize(p1 - p0);
    add_seg(p0 + d01 * 0.135, p1 - d01 * 0.135, 0.012, 12);
    vector d02 = normalize(p2 - p0);
    add_seg(p0 + d02 * 0.135, p2 - d02 * 0.135, 0.0085, 16);
}

// Draw each WuXing station circle + distinct carved elemental rune glyph!
for (int i = 0; i < 5; i++) {
    vector c = pts[i];
    // Medallion ring around station
    int rprim = addprim(0, "polyline");
    for (int j = 0; j <= 36; j++) {
        float a = (float(j) / 36.0) * 6.2831853;
        int pt = addpoint(0, c + set(cos(a) * 0.128, sin(a) * 0.128, 0.0));
        setpointattrib(0, "width", pt, 0.012);
        addvertex(0, rprim, pt);
    }
    if (i == 0) {
        // Metal (`金`): sharp peaked roof + central anvil pillar + twin horizontal bars
        add_seg(c + set(-0.072, 0.025, 0), c + set(0.0, 0.082, 0), 0.012, 6);
        add_seg(c + set(0.0, 0.082, 0), c + set(0.072, 0.025, 0), 0.012, 6);
        add_seg(c + set(0.0, 0.048, 0), c + set(0.0, -0.070, 0), 0.012, 6);
        add_seg(c + set(-0.056, 0.010, 0), c + set(0.056, 0.010, 0), 0.011, 6);
        add_seg(c + set(-0.068, -0.068, 0), c + set(0.068, -0.068, 0), 0.012, 6);
    } else if (i == 1) {
        // Water (`水`): triple archaic flowing stream waves
        for (int w = -1; w <= 1; w++) {
            int wp = addprim(0, "polyline");
            for (int j = 0; j <= 16; j++) {
                float k = float(j) / 16.0;
                float x = lerp(-0.072, 0.072, k);
                float y = float(w) * 0.042 + 0.018 * sin(k * 6.2831853);
                int pt = addpoint(0, c + set(x, y, 0));
                setpointattrib(0, "width", pt, 0.011);
                addvertex(0, wp, pt);
            }
        }
    } else if (i == 2) {
        // Wood (`木`): upright trunk + horizontal bough + swept roots
        add_seg(c + set(0.0, 0.078, 0), c + set(0.0, -0.078, 0), 0.012, 6);
        add_seg(c + set(-0.072, 0.022, 0), c + set(0.072, 0.022, 0), 0.012, 6);
        add_seg(c + set(0.0, 0.015, 0), c + set(-0.068, -0.065, 0), 0.011, 6);
        add_seg(c + set(0.0, 0.015, 0), c + set(0.068, -0.065, 0), 0.011, 6);
    } else if (i == 3) {
        // Fire (`火`): iconic central vertical swept flame (`人`) + twin flickering outer spark strokes
        int fp1 = addprim(0, "polyline");
        for (int j = 0; j <= 10; j++) {
            float k = float(j) / 10.0;
            float x = -0.068 * pow(k, 1.35);
            float y = lerp(0.082, -0.072, k);
            int pt = addpoint(0, c + set(x, y, 0));
            setpointattrib(0, "width", pt, 0.012);
            addvertex(0, fp1, pt);
        }
        add_seg(c + set(0.0, -0.002, 0), c + set(0.068, -0.072, 0), 0.012, 6);
        add_seg(c + set(-0.070, 0.044, 0), c + set(-0.042, 0.002, 0), 0.011, 4);
        add_seg(c + set(0.070, 0.044, 0), c + set(0.042, 0.002, 0), 0.011, 4);
    } else {
        // Earth (`土`): archaic cross rising over broad earth-foundation plinth
        add_seg(c + set(0.0, 0.078, 0), c + set(0.0, -0.060, 0), 0.013, 6);
        add_seg(c + set(-0.052, 0.012, 0), c + set(0.052, 0.012, 0), 0.012, 6);
        add_seg(c + set(-0.078, -0.062, 0), c + set(0.078, -0.062, 0), 0.014, 6);
    }
}

// Inner 8-trigram Bagua puzzle lock-ring inside r in [0.245 .. 0.395]
int trigrams[] = {7, 6, 5, 4, 3, 2, 1, 0};
for (int k = 0; k < 8; k++) {
    float a = float(k) * 0.7853982;
    vector rad = set(cos(a), sin(a), 0.0);
    vector tang = set(-sin(a), cos(a), 0.0);
    int mask = trigrams[k];
    for (int line = 0; line < 3; line++) {
        float rl = 0.258 + float(line) * 0.044;
        float hl = 0.062 + float(line) * 0.008;
        vector ctr = rad * rl;
        int div = (line == 0) ? 1 : ((line == 1) ? 2 : 4);
        if (((mask / div) % 2) == 1) {
            add_seg(ctr - tang * hl, ctr + tang * hl, 0.013, 4);
        } else {
            add_seg(ctr - tang * hl, ctr - tang * 0.018, 0.013, 4);
            add_seg(ctr + tang * 0.018, ctr + tang * hl, 0.013, 4);
        }
    }
}

// Central ancient sword-key lock slot diamond
add_seg(set(0.0, 0.135, 0), set(0.065, 0.0, 0), 0.012, 4);
add_seg(set(0.065, 0.0, 0), set(0.0, -0.135, 0), 0.012, 4);
add_seg(set(0.0, -0.135, 0), set(-0.065, 0.0, 0), 0.012, 4);
add_seg(set(-0.065, 0.0, 0), set(0.0, 0.135, 0), 0.012, 4);
add_seg(set(0.0, 0.092, 0), set(0.0, -0.092, 0), 0.010, 4);
"""
    rc_runes = _make_sop_raster(obj, cn, "secret_runes_geo", runes_vex, "secret_runes", border="constant")

    # Weathering rock chisel noise & mossy stone crack relief (for R & G)
    fn_stone = cn.createNode("fractalnoise", "rune_stone_wear")
    fn_stone.parm("noisetype").set("alligator")
    fn_stone.parm("dotiled").set(1)
    fn_stone.parm("tilesizex").set(2.0)
    fn_stone.parm("tilesizey").set(2.0)
    fn_stone.parm("elementsize").set(0.125)
    _set_parm_if_exists(fn_stone, "octaves", 4)
    _set_parm_if_exists(fn_stone, "roughness", 0.62)

    w_moss = cn.createNode("worleynoise", "rune_moss_cracks")
    w_moss.parm("dotiled").set(1)
    w_moss.parm("tilesizex").set(2.0)
    w_moss.parm("tilesizey").set(2.0)
    w_moss.parm("elementsize").set(0.20)
    w_moss.parm("jitter").set(0.90)

    bl_runes_aa = cn.createNode("blur", "runes_aa")
    bl_runes_aa.setInput(0, rc_runes, 0)
    bl_runes_aa.parm("units").set("pixels")
    bl_runes_aa.parm("size_pixel").set(1.2)

    bl_runes_bevel = cn.createNode("blur", "runes_bevel")
    bl_runes_bevel.setInput(0, rc_runes, 0)
    bl_runes_bevel.parm("units").set("pixels")
    bl_runes_bevel.parm("size_pixel").set(11.0)

    # 4B. Seamless U/V-tileable subterranean cave/waterfall cold-draft mist turbulence (`B` channel)
    mist_curl = cn.createNode("curlnoise", "mist_curl")
    mist_curl.parm("istiled").set(1)
    mist_curl.parm("tilesizex").set(2.0)
    mist_curl.parm("tilesizey").set(2.0)
    mist_curl.parm("elementsize").set(0.25)
    mist_curl.parm("elementscalex").set(2.0)
    mist_curl.parm("elementscaley").set(2.0)
    mist_curl.parm("maxoctaves").set(4)
    _set_parm_if_exists(mist_curl, "roughness", 0.56)
    mist_curl.parm("amplitude").set(0.75)

    mist_p = cn.createNode("fractalnoise", "mist_perlin")
    mist_p.parm("noisetype").set("perlin")
    mist_p.parm("dotiled").set(1)
    mist_p.parm("tilesizex").set(2.0)
    mist_p.parm("tilesizey").set(2.0)
    mist_p.parm("elementsize").set(0.25)
    mist_p.parm("elementscalex").set(2.0)
    mist_p.parm("elementscaley").set(2.0)
    _set_parm_if_exists(mist_p, "octaves", 5)
    _set_parm_if_exists(mist_p, "roughness", 0.58)

    mist_a = cn.createNode("fractalnoise", "mist_alligator")
    mist_a.parm("noisetype").set("alligator")
    mist_a.parm("dotiled").set(1)
    mist_a.parm("tilesizex").set(2.0)
    mist_a.parm("tilesizey").set(2.0)
    mist_a.parm("elementsize").set(0.20)
    mist_a.parm("elementscalex").set(1.0)
    mist_a.parm("elementscaley").set(1.0)
    _set_parm_if_exists(mist_a, "octaves", 4)
    _set_parm_if_exists(mist_a, "roughness", 0.55)

    d_mist_p = cn.createNode("distort", "dist_mist_p")
    d_mist_p.setInput(0, mist_p, 0)
    d_mist_p.setInput(1, mist_curl, 0)
    d_mist_p.parm("border").set("wrap")
    d_mist_p.parm("scale").set(0.085)

    d_mist_a = cn.createNode("distort", "dist_mist_a")
    d_mist_a.setInput(0, mist_a, 0)
    d_mist_a.setInput(1, mist_curl, 0)
    d_mist_a.parm("border").set("wrap")
    d_mist_a.parm("scale").set(0.065)

    runes_c = _norm01(_resize_f32(_mono(_render_cop(cn, bl_runes_aa, 0, tmp_dir / "_m4_r.png", w=ss, h=ss)), sz, sz), 0.0, 99.6)
    bevel_c = _norm01(_resize_f32(_mono(_render_cop(cn, bl_runes_bevel, 0, tmp_dir / "_m4_bev.png", w=ss, h=ss)), sz, sz), 0.0, 99.4)
    wear_c = _norm01(_mono(_render_cop(cn, fn_stone, 0, tmp_dir / "_m4_wear.png", w=sz, h=sz, border="wrap")), 2.0, 98.0)
    moss_raw = _mono(_render_cop(cn, w_moss, 2, tmp_dir / "_m4_moss.png", w=sz, h=sz, border="wrap"))
    mist_p_c = _norm01(_mono(_render_cop(cn, d_mist_p, 0, tmp_dir / "_m4_mp.png", w=sz, h=sz, border="wrap")), 1.5, 98.5)
    mist_a_c = _norm01(_mono(_render_cop(cn, d_mist_a, 0, tmp_dir / "_m4_ma.png", w=sz, h=sz, border="wrap")), 1.5, 98.5)

    guard = _circular_zero_guard(sz, r_start=0.86, r_end=0.96, margin_px=4)
    yy, xx = np.mgrid[0:sz, 0:sz].astype(np.float32)
    rad = np.hypot((xx + 0.5) / sz * 2.0 - 1.0, (yy + 0.5) / sz * 2.0 - 1.0)
    moss_veins = np.exp(-np.clip(moss_raw / max(float(np.percentile(moss_raw, 95.0)), 0.08), 0.0, 1.0) * 10.0)

    # R: crisp carved WuXing & Bagua puzzle seal glyphs (lightly weathered by ancient stone grain)
    ch_r = np.clip(runes_c * (0.76 + 0.24 * wear_c) * guard, 0.0, 1.0)
    # G: mossy carved stone bevel relief + crack patina hugging the ancient seal
    stone_disc = (1.0 - _smoothstep(0.76, 0.89, rad)) * (0.28 * moss_veins + 0.20 * wear_c)
    ch_g = np.clip((bevel_c * 0.82 + stone_disc) * guard, 0.0, 1.0)
    # B: seamless U/V-tileable subterranean cave/waterfall cold-draft mist turbulence
    ch_b = _norm01(0.62 * mist_p_c + 0.38 * mist_a_c, 1.0, 99.0)
    # A: crisp ancient seal glyph & bevel alpha + subtle wispy mist aura fading cleanly to 0 at 4px border
    mist_aura = (1.0 - _smoothstep(0.50, 0.90, rad)) * ch_b * 0.42
    ch_a = np.clip(np.maximum(ch_r * 1.05, np.maximum(ch_g * 0.78, mist_aura)) * guard, 0.0, 1.0)

    rgba = np.stack([ch_r, ch_g, ch_b, ch_a], axis=-1)
    _zero_border_channels(rgba, (0, 1, 3), margin_px=4)

    nodes = [
        "attribwrangle",
        "sopimport",
        "rasterizecurves",
        "curlnoise",
        "worleynoise",
        "fractalnoise",
        "distort",
        "blur",
        "rop_image",
    ]
    return _to_u8(rgba), nodes


# ---------------------------------------------------------------------------
# Annotated 4-Panel Visual Inspection Contact Sheet
# ---------------------------------------------------------------------------


def render_contact_sheet(out_dir: Path, preview_path: Path, manifest: dict[str, Any]) -> None:
    """Render an annotated 1920x1180 4-panel inspection sheet of all Wave-22 boss & dungeon VFX maps."""
    W, H = 1920, 1180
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
    total_disk_kib = sum(int(row["disk_bytes"]) for row in manifest.get("assets", [])) / 1024.0

    dr.text(
        (28, 16),
        f"Wave-22 (W22-4) Native Houdini {manifest['houdini_version']} {manifest['license_category']} Copernicus 2.0 Boss-Domain & Secret-Dungeon VFX Maps",
        fill=(242, 246, 252),
        font=f_title,
    )
    dr.text(
        (28, 50),
        (
            f"4x 512x512 Linear RGBA8 (is_srgb=false) | Disk={total_disk_kib:.1f} KiB | "
            f"VRAM={manifest['total_vram_mib']:.2f} / {MAX_VRAM_MIB:.2f} MiB | 0 Labs nodes | Strict 4px 0-border decals"
        ),
        fill=(136, 226, 184),
        font=f_sub,
    )

    def _load_u8(asset_id: str) -> np.ndarray:
        return np.asarray(Image.open(out_dir / f"{asset_id}.png").convert("RGBA"), dtype=np.uint8)

    bg = np.array([[[0.055, 0.068, 0.095]]], dtype=np.float32)

    m1_u8 = _load_u8("jiansheng_bagua_mandala")
    m2_u8 = _load_u8("dugu_nine_break_slash")
    m3_u8 = _load_u8("boss_domain_decals_atlas")
    m4_u8 = _load_u8("secret_dungeon_runes_mist")

    def _comp_over_dark(arr_u8: np.ndarray, boost: float = 1.12) -> Image.Image:
        f = arr_u8.astype(np.float32) / 255.0
        a = f[:, :, 3:4]
        rgb = np.clip(bg * (1.0 - a * 0.88) + f[:, :, :3] * boost, 0.0, 1.0)
        return Image.fromarray(_to_u8(rgb))

    # Map 4 hero: stylized mossy ancient jade-gold rune activation + cold-draft cyan-slate mist over cavern floor
    m4_f = m4_u8.astype(np.float32) / 255.0
    m4_a = m4_f[:, :, 3:4]
    m4_comp = np.clip(
        bg * (1.0 - m4_a * 0.85)
        + np.array([[[0.82, 0.96, 0.72]]]) * m4_f[:, :, 0:1] * 1.18
        + np.array([[[0.26, 0.56, 0.40]]]) * m4_f[:, :, 1:2] * 0.88
        + np.array([[[0.28, 0.52, 0.66]]]) * m4_f[:, :, 2:3] * m4_a * 0.65,
        0.0,
        1.0,
    )

    panels = [
        (24, 88, 948, 616, "1. jiansheng_bagua_mandala.png (512x512, Phase-3 64-Sword Bagua Lotus Altar)", m1_u8, _comp_over_dark(m1_u8)),
        (972, 88, 1896, 616, "2. dugu_nine_break_slash.png (512x512, Dugu Jiujian 9-Break Counter Flash)", m2_u8, _comp_over_dark(m2_u8)),
        (24, 636, 948, 1158, "3. boss_domain_decals_atlas.png (512x512 2x2: Guqin | Frost | Storm | Whip-Dragon)", m3_u8, _comp_over_dark(m3_u8)),
        (972, 636, 1896, 1158, "4. secret_dungeon_runes_mist.png (512x512: R=WuXing/Bagua, G=Moss Bevel, B=Mist, A=Mask)", m4_u8, Image.fromarray(_to_u8(m4_comp))),
    ]

    for idx, (x0, y0, x1, y1, title, arr_u8, hero_im) in enumerate(panels):
        dr.rectangle([x0, y0, x1, y1], fill=(19, 24, 33), outline=(66, 80, 102), width=2)
        dr.text((x0 + 14, y0 + 10), title, fill=(235, 242, 250), font=f_sub)

        hero_sz = 432
        hx, hy = x0 + 14, y0 + 44
        canvas.paste(hero_im.resize((hero_sz, hero_sz), Image.Resampling.LANCZOS), (hx, hy))
        dr.rectangle([hx, hy, hx + hero_sz, hy + hero_sz], outline=(82, 98, 122), width=1)

        if idx == 2:
            # Draw subtle quadrant divider lines & labels on the 2x2 atlas preview
            midx, midy = hx + hero_sz // 2, hy + hero_sz // 2
            dr.line([(midx, hy), (midx, hy + hero_sz)], fill=(120, 150, 190), width=1)
            dr.line([(hx, midy), (hx + hero_sz, midy)], fill=(120, 150, 190), width=1)
            for lx, ly, lab in (
                (hx + 6, hy + 6, "Q1 Guqin"),
                (midx + 6, hy + 6, "Q2 Frost Fan"),
                (hx + 6, midy + 6, "Q3 Storm Hammer"),
                (midx + 6, midy + 6, "Q4 Whip / Dragon"),
            ):
                dr.rectangle([lx - 2, ly - 1, lx + 106, ly + 15], fill=(12, 16, 24))
                dr.text((lx, ly), lab, fill=(210, 232, 250), font=f_xs)

        # Right side of each panel: 2x2 linear R/G/B/A inspection tiles
        arr_f = arr_u8.astype(np.float32) / 255.0
        st = _channel_stats(arr_u8)
        ch_names = (
            ("R (Glyphs)", "G (Moss Bevel)", "B (Tileable Mist)", "A (Seal Mask)")
            if idx == 3
            else ("R (Linear)", "G (Linear)", "B (Linear)", "A (Alpha)")
        )
        tile_sz = 200
        gx0 = hx + hero_sz + 18
        gy0 = hy + 2
        for c_idx in range(4):
            ri, ci = divmod(c_idx, 2)
            tx = gx0 + ci * (tile_sz + 14)
            ty = gy0 + ri * (tile_sz + 24)
            c_im = Image.fromarray(_to_u8(np.repeat(arr_f[:, :, c_idx : c_idx + 1], 3, axis=-1))).resize(
                (tile_sz, tile_sz), Image.Resampling.LANCZOS
            )
            canvas.paste(c_im, (tx, ty + 16))
            dr.rectangle([tx, ty + 16, tx + tile_sz, ty + 16 + tile_sz], outline=(62, 74, 92), width=1)
            ck = ("r", "g", "b", "a")[c_idx]
            dr.text(
                (tx, ty),
                f"{ch_names[c_idx]} m={st[ck]['mean']:.2f} s={st[ck]['std']:.2f}",
                fill=(196, 214, 234),
                font=f_xs,
            )

        spec = ASSET_SPECS[idx]
        row = by_id[spec.asset_id]
        bmax = _border_max_u8(arr_u8, spec.border_zero_channels, margin=4)
        if idx == 2:
            qb = max(
                _border_max_u8(arr_u8[r * 256 : (r + 1) * 256, c * 256 : (c + 1) * 256], (0, 1, 2, 3), margin=4)
                for r in range(2)
                for c in range(2)
            )
            border_txt = f"All 4 quadrants 4px border={qb}/255 (==0)"
        elif idx == 3:
            border_txt = f"R/G/A 4px border={bmax}/255 (==0) | B mist std={st['b']['std']:.3f}"
        else:
            border_txt = f"4px RGBA border={bmax}/255 (==0)"
        footer = (
            f"512x512 RGBA8 | Disk={row['disk_bytes'] // 1024} KiB | VRAM=1.00 MiB | "
            f"SHA={row['sha256'][:12]} | {border_txt}"
        )
        dr.text((x0 + 14, y1 - 24), footer, fill=(158, 224, 198), font=f_sm)

    preview_path.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(preview_path, format="PNG")
    print(f"[w22_boss_dungeon_sheet] saved -> {preview_path}", flush=True)


# ---------------------------------------------------------------------------
# Offline Manifest & Pixel Auditor
# ---------------------------------------------------------------------------


def audit_boss_dungeon_vfx(out_dir: Path) -> list[str]:
    """Validate `boss_dungeon_vfx_manifest.json` provenance, SHA-256, entropy, 4px zero-borders & 4.00 MiB VRAM."""
    mpath = out_dir / MANIFEST_NAME
    if mpath.is_symlink() or not mpath.is_file():
        return [f"Missing manifest: {mpath}"]
    try:
        man = json.loads(mpath.read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        return [f"Invalid JSON in {mpath}: {exc}"]

    errors: list[str] = []
    if man.get("schema_version") != 1:
        errors.append(f"Unexpected schema_version={man.get('schema_version')}")
    if not str(man.get("houdini_version", "")).startswith("22.0."):
        errors.append(f"Unexpected houdini_version={man.get('houdini_version')}")
    if man.get("license_category") not in ("Indie", "Commercial"):
        errors.append(f"Invalid license_category={man.get('license_category')}")

    assets = man.get("assets", [])
    if len(assets) != len(ASSET_SPECS) or {row.get("id") for row in assets} != set(SPECS_BY_ID):
        return [f"Expected {len(ASSET_SPECS)} distinct assets ({', '.join(SPECS_BY_ID)})"]

    vram_sum = 0
    for item in assets:
        spec = SPECS_BY_ID[item["id"]]
        if (item.get("file"), item.get("width"), item.get("height"), item.get("cols"), item.get("rows")) != (
            f"{spec.asset_id}.png",
            spec.width,
            spec.height,
            spec.cols,
            spec.rows,
        ):
            errors.append(f"{spec.asset_id}: file/dimensions/grid mismatch in manifest")
            continue
        nodes = item.get("houdini_nodes", [])
        if not isinstance(nodes, list) or len(nodes) < 4 or "rop_image" not in nodes:
            errors.append(f"{spec.asset_id}: missing native Houdini Copernicus node provenance")

        fp = out_dir / item["file"]
        if fp.is_symlink() or not fp.is_file():
            errors.append(f"Missing or symlinked PNG: {item['file']}")
            continue
        raw = fp.read_bytes()
        if len(raw) != item.get("disk_bytes"):
            errors.append(f"{item['file']}: disk_bytes={item.get('disk_bytes')} != {len(raw)}")
        sha = hashlib.sha256(raw).hexdigest()
        if sha != item.get("sha256"):
            errors.append(f"{item['file']}: sha256 mismatch")

        with Image.open(io.BytesIO(raw)) as im:
            if im.format != "PNG" or im.mode != "RGBA" or im.size != (spec.width, spec.height):
                errors.append(f"{item['file']}: expected {spec.width}x{spec.height} RGBA PNG")
                continue
            arr = np.asarray(im, dtype=np.uint8)

        vram = spec.width * spec.height * 4
        if vram != item.get("vram_bytes"):
            errors.append(f"{item['file']}: vram_bytes={item.get('vram_bytes')} != {vram}")
        vram_sum += vram

        stats = _channel_stats(arr)
        max_rgb_std = max(stats[c]["std"] for c in ("r", "g", "b"))
        if max_rgb_std < 0.04:
            errors.append(f"{item['file']}: low/blank RGB entropy max_std={max_rgb_std:.4f} < 0.04")
        if stats["a"]["max"] < 0.80:
            errors.append(f"{item['file']}: dim/empty alpha max={stats['a']['max']:.4f} < 0.80")
        for ch, vals in stats.items():
            rep = item.get("channel_stats", {}).get(ch, {})
            for metric, actual in vals.items():
                val = rep.get(metric)
                if type(val) not in (int, float) or not math.isclose(float(val), actual, abs_tol=0.002):
                    errors.append(f"{item['file']}: channel_stats.{ch}.{metric}={val} != {actual}")

        # Strict 4px border == 0/255 check on circular decals & every 2x2 atlas quadrant
        if spec.cols > 1 or spec.rows > 1:
            cw = spec.width // spec.cols
            ch = spec.height // spec.rows
            for qr in range(spec.rows):
                for qc in range(spec.cols):
                    tile = arr[qr * ch : (qr + 1) * ch, qc * cw : (qc + 1) * cw]
                    qb = _border_max_u8(tile, spec.border_zero_channels, margin=4)
                    if qb > 0:
                        errors.append(f"{item['file']}: quadrant ({qr},{qc}) 4px border RGBA={qb} > 0")
                    qst = _channel_stats(tile)
                    if max(qst[c]["std"] for c in ("r", "g", "b")) < 0.04 or qst["a"]["max"] < 0.75:
                        errors.append(f"{item['file']}: quadrant ({qr},{qc}) blank or low contrast")
        else:
            bmax = _border_max_u8(arr, spec.border_zero_channels, margin=4)
            if bmax > 0:
                errors.append(f"{item['file']}: 4px outer border max={bmax} > 0 on channels {spec.border_zero_channels}")

        if spec.asset_id == "secret_dungeon_runes_mist":
            # Verify B channel carries rich U/V-tileable cold-draft mist turbulence
            b_f = arr[:, :, 2].astype(np.float32) / 255.0
            if float(np.std(b_f)) < 0.10:
                errors.append(f"{item['file']}: B mist std={float(np.std(b_f)):.4f} < 0.10")
            u_seam = float(np.mean(np.abs(b_f[:, 0] - b_f[:, -1])))
            u_int = max(float(np.mean(np.abs(b_f[:, 1:] - b_f[:, :-1]))), 1e-4)
            if u_seam / u_int > 1.50:
                errors.append(f"{item['file']}: B mist U-seam ratio {u_seam / u_int:.2f}x > 1.50x")

    if vram_sum != man.get("total_vram_bytes"):
        errors.append(f"total_vram_bytes={man.get('total_vram_bytes')} != sum {vram_sum}")
    mib = vram_sum / (1024.0 * 1024.0)
    if round(mib, 4) != man.get("total_vram_mib"):
        errors.append(f"total_vram_mib={man.get('total_vram_mib')} != {mib:.4f}")
    if mib > MAX_VRAM_MIB:
        errors.append(f"total_vram_mib={mib:.3f} > {MAX_VRAM_MIB} MiB budget")
    return errors


# ---------------------------------------------------------------------------
# Main Orchestrator (Hython Re-Entry + Bake)
# ---------------------------------------------------------------------------


def _run_inside_hython(out_dir: Path, preview_out: Path | None) -> int:
    hou = houdini_batch_session()
    t0 = time.perf_counter()
    bakers = {
        "jiansheng_bagua_mandala": bake_map1_jiansheng_bagua_mandala,
        "dugu_nine_break_slash": bake_map2_dugu_nine_break_slash,
        "boss_domain_decals_atlas": bake_map3_boss_domain_decals_atlas,
        "secret_dungeon_runes_mist": bake_map4_secret_dungeon_runes_mist,
    }
    scratch = resolve_temp_dir("jianghu")
    scratch.mkdir(parents=True, exist_ok=True)
    entries: list[dict[str, Any]] = []
    with tempfile.TemporaryDirectory(prefix="w22_boss_vfx_", dir=scratch) as temp:
        tmp_dir = Path(temp)
        for spec in ASSET_SPECS:
            t_map = time.perf_counter()
            print(f"  [cooking] {spec.asset_id}", flush=True)
            img_u8, nodes = bakers[spec.asset_id](hou, tmp_dir)
            filename = f"{spec.asset_id}.png"
            disk_bytes, sha = _save_rgba_png(out_dir / filename, img_u8)
            print(
                f"  [baked]   {filename:32s} {spec.width}x{spec.height} "
                f"{disk_bytes / 1024.0:6.1f} KiB | {len(nodes):2d} COP/SOP nodes | {time.perf_counter() - t_map:.2f}s",
                flush=True,
            )
            entries.append(
                {
                    "id": spec.asset_id,
                    "set": "w22_boss_dungeon_vfx",
                    "file": filename,
                    "width": spec.width,
                    "height": spec.height,
                    "cols": spec.cols,
                    "rows": spec.rows,
                    "vram_bytes": spec.width * spec.height * 4,
                    "disk_bytes": disk_bytes,
                    "sha256": sha,
                    "houdini_nodes": nodes,
                    "channel_stats": _channel_stats(img_u8),
                }
            )

    total_vram = sum(e["vram_bytes"] for e in entries)
    manifest = {
        "schema_version": 1,
        "houdini_version": hou.applicationVersionString(),
        "license_category": str(hou.licenseCategory()).split(".")[-1],
        "total_vram_bytes": total_vram,
        "total_vram_mib": round(total_vram / (1024.0 * 1024.0), 4),
        "assets": entries,
    }
    (out_dir / MANIFEST_NAME).write_text(
        json.dumps(manifest, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )
    if errs := audit_boss_dungeon_vfx(out_dir):
        raise RuntimeError("Self-audit failed:\n" + "\n".join(f"  - {e}" for e in errs))
    if preview_out is not None:
        render_contact_sheet(out_dir, preview_out, manifest)
    print(
        f"[bake_boss_dungeon_vfx_houdini22 DONE] {len(entries)}/4 RGBA8 PNGs | "
        f"Houdini {manifest['houdini_version']} ({manifest['license_category']}) | "
        f"VRAM={manifest['total_vram_mib']:.2f} MiB (<= {MAX_VRAM_MIB:.2f} MiB) | "
        f"elapsed={time.perf_counter() - t0:.2f}s",
        flush=True,
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out-dir", type=Path, default=DEFAULT_OUT_DIR, help="Output directory for boss/dungeon VFX PNGs & manifest")
    parser.add_argument("--write", action="store_true", help="Execute live Houdini 22.0.508 Indie Copernicus bake")
    parser.add_argument("--audit", action="store_true", help="Offline audit of boss_dungeon_vfx_manifest.json and all 4 PNGs")
    parser.add_argument("--preview-out", type=Path, default=None, help="Optional path for 4-panel visual inspection sheet PNG")
    parser.add_argument("--ocl-device", choices=("CPU", "GPU"), default="CPU", help="Copernicus OpenCL device (CPU default for zero GPU contention)")
    parser.add_argument("--max-threads", type=int, default=8, help="HOUDINI_MAXTHREADS worker cap")
    args = parser.parse_args(argv)

    if args.audit and not args.write:
        errs = audit_boss_dungeon_vfx(args.out_dir)
        if errs:
            print("[boss_dungeon_vfx_audit FAIL]\n" + "\n".join(f"  - {e}" for e in errs), file=sys.stderr)
            return 1
        man = json.loads((args.out_dir / MANIFEST_NAME).read_text(encoding="utf-8"))
        print(
            f"[boss_dungeon_vfx_audit PASS] {len(man['assets'])}/{len(ASSET_SPECS)} PNGs verified | "
            f"Houdini {man['houdini_version']} ({man['license_category']}) | "
            f"VRAM={man['total_vram_mib']:.2f} MiB <= {MAX_VRAM_MIB:.2f} MiB"
        )
        if args.preview_out is not None:
            render_contact_sheet(args.out_dir, args.preview_out, man)
        return 0

    if not args.write:
        parser.print_help()
        return 0

    if "hou" in sys.modules or Path(sys.executable).stem.lower() == "hython":
        return _run_inside_hython(
            args.out_dir.resolve(),
            args.preview_out.resolve() if args.preview_out else None,
        )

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
