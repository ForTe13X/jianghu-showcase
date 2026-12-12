#!/usr/bin/env python3
"""M38 Pass 3 Historically-Authentic Northern Song Dynasty Character Suite & HM08 GPU-VAT Baker (Blender 5.3.0).

Grounded in `docs/design/SONG_HISTORICAL_CHARACTER_STUDY.md` (*Song Shi · Yufu Zhi*, *Qingming Shanghe Tu*,
Fuzhou Huang Sheng Tomb excavated silks, Baisha Song Tomb Murals, Zhao Ji *Ting Qin Tu* / *Wen Hui Tu*,
and *Wujing Zongyao* 1044 CE).

Key Pass 3 Historical & Photorealism Upgrades:
  1. ZERO Qing/Modern Anachronisms: Strips all Qing frog buttons (`FrogToggles`), Western suit buttons,
     patch chest pockets, and prong buckles.
  2. Authentic Northern Song Silhouettes (skinned cleanly to HM08 27-joint armature):
     - Hero Xingzhe (179cm, Central Plains): `交领右衽` crossed diagonal lapel + cinnabar `缘边` +
       `蹀躞带` bronze-plaque leather belt + celadon `玉佩` + `行滕` shin puttees + `束发玉簪`.
     - Heroine Lin Wan (162.5cm, Jiangnan): Open straight-front `褙子` (Beizi) with antique-gold `缘边` +
       peach-ivory `抹胸` bodice + knotted `宫绦` sash + pleated `百迭裙` + `高髻` + `玉簪` + Song `簪花`.
     - Scholar Su (176cm, Literatus): `襕衫/直裰` (`交领右衽` + wide ink `缘边` + horizontal `横襕` knee band +
       silk `大带`) + snug `东坡巾` + refined Northern Song literati beard & mustache (`美须髯`).
     - Merchant Zhang (171.5cm, Bianjing Shopkeeper): *Qingming Shanghe Tu* `交领短褐` hemp tunic +
       tied `围裙` waist apron + leather coin pouch + `软脚幞头` with nape cloth tails + mustache.
     - Constable Zhan (183cm, Kaifeng Six Doors): Imperial navy `公人交领窄袖袍` + vermilion/gilt `缘边` +
       official `革带` belt + `行滕` shin wraps + lacquered twin-winged `展脚幞头`.
     - Warlord Hu (191cm, Hexi/Northwest Frontier): Regional Hexi admixture (`0.80 asian / 0.20 caucasian`) +
       sculpted 3D `山文甲` lamellar chest cuirass + twin `兽面吞肩` pauldrons + crimson war sash +
       brow-fitted `凤翅兜鍪` winged iron-bronze helmet with `顿项` cheek/neck guard + rugged full beard.
  3. Seamless 512x512 Procedural Northern Song Woven Textile PBR Maps (Albedo + Tangent-Space Normal)
     packed into every GLB via uniform box-projected garment UVs:
     `song_jin_indigo`, `ling_celadon_floral`, `ling_moonwhite_scholar`, `ma_ochre_hemp`,
     `guan_twill_navy`, `shanwenjia_steel`, `silk_trim_brocade`, `leather_grain`, `hemp_apron`.
  4. Lifelike East-Asian Eyes & Brows: Strips Cycles-only transparent outer cornea faces from HM08 `Eyes`
     (eliminating opaque white cornea bug in glTF/Bevy!) and synthesizes deep espresso-obsidian iris +
     warm natural sclera + jet-black glTF eyebrows/lashes.

Run:
  E:/Tools/blender/blender-5.3.0-windows-x64/blender.exe --background --factory-startup ^
      --python tools/bake_m38_song_characters_blender.py
"""

from __future__ import annotations

import json
import math
import struct
import sys
import time
from pathlib import Path
from typing import Any

import bpy
import bmesh
import numpy as np
from mathutils import Matrix, Vector
from mathutils.kdtree import KDTree

PIPELINE_DIR = Path(r"E:\Dev\Bevy\survival-lab-audit\local\research\role_anim_pipeline")
if str(PIPELINE_DIR) not in sys.path:
    sys.path.insert(0, str(PIPELINE_DIR))

from hm08_fullbody_core import (
    EYE_TEX_PATH,
    UNIFIED_BONES,
    build_skinned_human_body_and_grooms,
    build_unified_armature,
    load_hm08_fullbody,
)
from tailored_fullbody_wardrobe import build_fullbody_wardrobe
from biomechanical_animator import apply_pose_now, bake_all_nla_actions
from role_generator import _build_hm08_morph_recipe
from role_generator_v3 import generate_role_v3

REPO_ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m38_chars"
TMP_TEX_DIR = Path(r"E:\tmp\jianghu\m38_char_tex")

_TEX_CACHE: dict[str, tuple[Path, Path]] = {}


def _reset_scene() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for col in list(bpy.data.collections):
        bpy.data.collections.remove(col)


def _save_np_png(arr_u8: np.ndarray, out_path: Path, is_srgb: bool = True) -> Path:
    """Writes an HxWx3 or HxWx4 uint8 numpy array to a PNG using Blender's native Image writer."""
    out_path.parent.mkdir(parents=True, exist_ok=True)
    h, w = arr_u8.shape[:2]
    if arr_u8.shape[2] == 3:
        rgba = np.empty((h, w, 4), dtype=np.float32)
        rgba[:, :, :3] = arr_u8.astype(np.float32) / 255.0
        rgba[:, :, 3] = 1.0
    else:
        rgba = arr_u8.astype(np.float32) / 255.0
    # Blender Image pixels are bottom-to-top
    flat = np.flipud(rgba).ravel()
    img = bpy.data.images.new(f"Tmp_{out_path.stem}", width=w, height=h, alpha=False)
    img.colorspace_settings.name = "sRGB" if is_srgb else "Non-Color"
    img.pixels.foreach_set(flat)
    img.filepath_raw = str(out_path)
    img.file_format = "PNG"
    img.save()
    bpy.data.images.remove(img)
    return out_path


def _height_to_normal_u8(hmap: np.ndarray, strength: float = 2.4) -> np.ndarray:
    """Converts a tileable float32 heightmap [0..1] into a crisp OpenGL tangent-space RGB normal map."""
    gx = (np.roll(hmap, -1, axis=1) - np.roll(hmap, 1, axis=1)) * 0.5 * strength
    gy = (np.roll(hmap, -1, axis=0) - np.roll(hmap, 1, axis=0)) * 0.5 * strength
    nz = np.ones_like(hmap)
    inv = 1.0 / np.sqrt(gx * gx + gy * gy + nz * nz + 1e-8)
    nx = -gx * inv
    ny = gy * inv  # OpenGL +Y up for glTF/Bevy
    nz = nz * inv
    rgb = np.stack([nx * 0.5 + 0.5, ny * 0.5 + 0.5, nz * 0.5 + 0.5], axis=-1)
    return np.clip(rgb * 255.0, 0, 255).astype(np.uint8)


def _ensure_song_textile_maps(
    kind: str,
    base_rgb: list[float],
    accent_rgb: list[float] | None = None,
    size: int = 512,
) -> tuple[Path, Path]:
    """Generates & caches tileable 512x512 Northern Song woven textile Albedo + Normal PNGs on E:."""
    key = f"{kind}_{int(base_rgb[0]*100)}_{int(base_rgb[1]*100)}_{int(base_rgb[2]*100)}"
    if key in _TEX_CACHE and _TEX_CACHE[key][0].exists() and _TEX_CACHE[key][1].exists():
        return _TEX_CACHE[key]

    TMP_TEX_DIR.mkdir(parents=True, exist_ok=True)
    alb_p = TMP_TEX_DIR / f"tex_{key}_albedo.png"
    nrm_p = TMP_TEX_DIR / f"tex_{key}_normal.png"

    yy, xx = np.mgrid[0:size, 0:size].astype(np.float32)
    u = xx / float(size)
    v = yy / float(size)
    tau = 2.0 * math.pi

    # Convert linear base_rgb -> sRGB for visually rich texture baking
    def lin2srgb(c: float) -> float:
        c = max(0.0, min(1.0, c))
        return 12.92 * c if c <= 0.0031308 else 1.055 * (c ** (1.0 / 2.4)) - 0.055

    base_s = np.array([lin2srgb(c) for c in base_rgb], dtype=np.float32)
    acc_s = np.array(
        [lin2srgb(c) for c in (accent_rgb if accent_rgb is not None else [min(1.0, c * 1.35 + 0.05) for c in base_rgb])],
        dtype=np.float32,
    )

    # Multi-frequency deterministic cloth drape variation (zero flat patches!)
    drape = (
        0.50 * np.sin(tau * (2.0 * u + 1.0 * v))
        + 0.30 * np.cos(tau * (3.0 * u - 4.0 * v))
        + 0.20 * np.sin(tau * (5.0 * u + 6.0 * v))
    )

    if kind == "song_jin_indigo":
        # 45-deg silk twill weave + tonal Song geometric Huiwen / cloud medallion damask
        twill = 0.5 + 0.5 * np.sin(tau * (96.0 * u + 96.0 * v))
        weft = 0.5 + 0.5 * np.sin(tau * 112.0 * v)
        # Interlocking Song cloud-key fret medallion (4x4 per tile)
        fu = (u * 4.0) % 1.0
        fv = (v * 4.0) % 1.0
        du = np.abs(fu - 0.5)
        dv = np.abs(fv - 0.5)
        ring1 = ((np.maximum(du, dv) > 0.28) & (np.maximum(du, dv) < 0.38)).astype(np.float32)
        ring2 = ((np.hypot(du, dv) > 0.12) & (np.hypot(du, dv) < 0.20)).astype(np.float32)
        motif = np.clip(ring1 + ring2, 0.0, 1.0)
        h = 0.45 * twill + 0.25 * weft + 0.22 * motif + 0.08 * drape
        # Subtle silk sheen lift on woven damask motif + warm weave grain
        col = base_s[None, None, :] * (0.86 + 0.18 * twill[:, :, None] + 0.16 * motif[:, :, None] + 0.05 * drape[:, :, None])
        col = col * (1.0 - 0.12 * motif[:, :, None]) + acc_s[None, None, :] * (0.12 * motif[:, :, None])
        nrm_strength = 2.6

    elif kind == "ling_celadon_floral":
        # Smooth Northern Song Ling twill damask with delicate lotus/peony medallion scroll
        twill = 0.5 + 0.5 * np.sin(tau * (108.0 * u - 108.0 * v))
        # Scrolling floral vine / lotus rosette (3x3 per tile)
        fu = (u * 3.0) % 1.0 - 0.5
        fv = (v * 3.0) % 1.0 - 0.5
        r = np.hypot(fu, fv)
        ang = np.arctan2(fv, fu)
        petals = 0.5 + 0.5 * np.cos(6.0 * ang)
        rosette = np.exp(-((r - (0.18 + 0.06 * petals)) / 0.045) ** 2)
        vine = np.exp(-((np.abs(np.sin(tau * (u * 3.0)) * 0.22 - fv)) / 0.032) ** 2) * 0.65
        motif = np.clip(rosette + vine, 0.0, 1.0)
        h = 0.42 * twill + 0.38 * motif + 0.10 * drape
        col = base_s[None, None, :] * (0.90 + 0.12 * twill[:, :, None] + 0.16 * motif[:, :, None] + 0.04 * drape[:, :, None])
        col = col + np.array([0.05, 0.06, 0.04], dtype=np.float32)[None, None, :] * motif[:, :, None]
        nrm_strength = 2.2

    elif kind == "ling_moonwhite_scholar":
        # Refined vertical warp-slubbed silk damask + subtle diamond lozenge (菱纹)
        warp = 0.5 + 0.5 * np.sin(tau * 128.0 * u)
        weft = 0.5 + 0.5 * np.sin(tau * 96.0 * v)
        slub = 0.5 + 0.5 * np.sin(tau * (19.0 * u + 3.0 * np.sin(tau * 4.0 * v)))
        dia = np.abs(((u * 6.0 + v * 6.0) % 1.0) - 0.5) + np.abs(((u * 6.0 - v * 6.0) % 1.0) - 0.5)
        lozenge = np.exp(-((dia - 0.48) / 0.065) ** 2)
        h = 0.36 * warp + 0.24 * weft + 0.25 * lozenge + 0.15 * slub
        col = base_s[None, None, :] * (0.90 + 0.08 * warp[:, :, None] + 0.07 * lozenge[:, :, None] - 0.05 * slub[:, :, None] + 0.03 * drape[:, :, None])
        nrm_strength = 2.1

    elif kind in ("ma_ochre_hemp", "hemp_apron"):
        # Coarse 1x1 bast-fiber ramie/hemp tabby weave with uneven hand-spun slub threads!
        warp = 0.5 + 0.5 * np.sin(tau * 76.0 * u)
        weft = 0.5 + 0.5 * np.sin(tau * 76.0 * v)
        checker = ((np.floor(u * 152.0) + np.floor(v * 152.0)) % 2.0)
        slub_u = 0.5 + 0.5 * np.sin(tau * 17.0 * u) * np.cos(tau * 5.0 * v)
        slub_v = 0.5 + 0.5 * np.sin(tau * 23.0 * v) * np.sin(tau * 7.0 * u)
        h = 0.35 * warp + 0.35 * weft + 0.15 * checker + 0.15 * (slub_u * slub_v)
        grain = 0.78 + 0.22 * warp + 0.16 * weft - 0.14 * slub_u + 0.10 * slub_v + 0.06 * drape
        col = base_s[None, None, :] * grain[:, :, None]
        nrm_strength = 3.4

    elif kind == "guan_twill_navy":
        # Heavy 2/2 imperial Kaifeng serge twill
        twill = 0.5 + 0.5 * np.sin(tau * (112.0 * u + 56.0 * v))
        cross = 0.5 + 0.5 * np.sin(tau * 84.0 * v)
        h = 0.62 * twill + 0.24 * cross + 0.14 * drape
        col = base_s[None, None, :] * (0.85 + 0.22 * twill[:, :, None] + 0.08 * cross[:, :, None] + 0.05 * drape[:, :, None])
        nrm_strength = 2.8

    elif kind == "shanwenjia_steel":
        # Authentic interlocking Northern Song Mountain-Scale Armor (`山文甲` Wujing Zongyao 1044 CE!)
        # Interlocking Y / 山-shaped forged steel plates on a staggered hex-like grid (8x10 per tile)
        su = u * 8.0
        sv = v * 10.0
        row = np.floor(sv)
        su_shift = (su + 0.5 * (row % 2.0)) % 1.0 - 0.5
        sv_loc = (sv % 1.0) - 0.5
        # Three radiating forged-steel prongs forming tightly interlocking `山`/Y lamellar plates
        prong_top = np.exp(-((np.abs(su_shift) / 0.165) ** 4)) * (sv_loc > -0.14).astype(np.float32)
        diag_l = np.abs(su_shift * 0.82 + sv_loc * 0.62)
        diag_r = np.abs(-su_shift * 0.82 + sv_loc * 0.62)
        prong_l = np.exp(-((diag_l / 0.165) ** 4)) * (sv_loc <= 0.22).astype(np.float32) * (su_shift <= 0.12).astype(np.float32)
        prong_r = np.exp(-((diag_r / 0.165) ** 4)) * (sv_loc <= 0.22).astype(np.float32) * (su_shift >= -0.12).astype(np.float32)
        plate = np.clip(np.maximum(prong_top, np.maximum(prong_l, prong_r)), 0.0, 1.0)
        # Beveled crown highlight on each forged steel scale + bronze center rivet!
        rivet = np.exp(-((np.hypot(su_shift, sv_loc - 0.04) / 0.085) ** 2))
        steel_patina = 0.5 + 0.5 * np.sin(tau * (13.0 * u + 17.0 * v))
        h = 0.72 * plate + 0.20 * rivet + 0.08 * steel_patina
        dark_lace = np.array([0.08, 0.07, 0.07], dtype=np.float32)
        steel_col = np.clip(base_s * (1.30 + 0.35 * steel_patina[:, :, None]), 0.0, 0.92)
        bronze_riv = np.array([0.82, 0.62, 0.24], dtype=np.float32)
        col = dark_lace[None, None, :] * (1.0 - plate[:, :, None]) + steel_col * plate[:, :, None]
        col = col * (1.0 - 0.75 * rivet[:, :, None]) + bronze_riv[None, None, :] * (0.75 * rivet[:, :, None])
        nrm_strength = 4.6

    elif kind == "silk_trim_brocade":
        # Woven Song border trim (`缘边`) with crisp geometric diamond-key fretwork!
        tw = 0.5 + 0.5 * np.sin(tau * (120.0 * u + 60.0 * v))
        fu = np.abs(((u * 8.0) % 1.0) - 0.5)
        fv = np.abs(((v * 8.0) % 1.0) - 0.5)
        fret = ((np.abs(fu + fv - 0.36) < 0.07) | (np.abs(np.maximum(fu, fv) - 0.44) < 0.045)).astype(np.float32)
        h = 0.45 * tw + 0.45 * fret + 0.10 * drape
        col = base_s[None, None, :] * (0.85 + 0.16 * tw[:, :, None])
        col = col * (1.0 - 0.35 * fret[:, :, None]) + acc_s[None, None, :] * (0.35 * fret[:, :, None])
        nrm_strength = 2.8

    else:  # leather_grain
        # Pebbled boiled cowhide leather grain for Diexie/GeDai belts & boots
        g1 = np.sin(tau * (42.0 * u + 19.0 * v)) * np.cos(tau * (37.0 * v - 13.0 * u))
        g2 = np.sin(tau * (73.0 * u - 59.0 * v))
        pebble = 0.5 + 0.35 * g1 + 0.15 * g2
        h = 0.75 * pebble + 0.25 * drape
        col = base_s[None, None, :] * (0.86 + 0.22 * pebble[:, :, None] + 0.06 * drape[:, :, None])
        nrm_strength = 2.5

    alb_u8 = np.clip(col * 255.0, 0, 255).astype(np.uint8)
    nrm_u8 = _height_to_normal_u8(h.astype(np.float32), strength=nrm_strength)
    _save_np_png(alb_u8, alb_p, is_srgb=True)
    _save_np_png(nrm_u8, nrm_p, is_srgb=False)
    _TEX_CACHE[key] = (alb_p, nrm_p)
    return alb_p, nrm_p


def _make_textured_pbr_mat(
    name: str,
    kind: str,
    base_rgb: list[float],
    rough: float = 0.68,
    metallic: float = 0.0,
    accent_rgb: list[float] | None = None,
    normal_strength: float = 0.85,
) -> bpy.types.Material:
    alb_p, nrm_p = _ensure_song_textile_maps(kind, base_rgb, accent_rgb)
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    bsdf = nt.nodes.get("Principled BSDF")

    tex_alb = nt.nodes.new("ShaderNodeTexImage")
    img_a = bpy.data.images.load(str(alb_p), check_existing=True)
    img_a.colorspace_settings.name = "sRGB"
    tex_alb.image = img_a
    nt.links.new(tex_alb.outputs["Color"], bsdf.inputs["Base Color"])

    tex_nrm = nt.nodes.new("ShaderNodeTexImage")
    img_n = bpy.data.images.load(str(nrm_p), check_existing=True)
    img_n.colorspace_settings.name = "Non-Color"
    tex_nrm.image = img_n
    nmap = nt.nodes.new("ShaderNodeNormalMap")
    nmap.inputs["Strength"].default_value = normal_strength
    nt.links.new(tex_nrm.outputs["Color"], nmap.inputs["Color"])
    nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])

    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Metallic"].default_value = metallic
    return mat


def _pbr_mat(
    name: str,
    rgb: list[float],
    rough: float = 0.78,
    metallic: float = 0.0,
) -> bpy.types.Material:
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    bsdf = m.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (rgb[0], rgb[1], rgb[2], 1.0)
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Metallic"].default_value = metallic
    return m


def _assign_garment_box_uvs(obj: bpy.types.Object, tiles_per_meter: float = 3.6) -> None:
    """Projects clean, uniform-density cubic box UVs onto any mesh so woven Song textiles never stretch."""
    mesh = obj.data
    if not isinstance(mesh, bpy.types.Mesh) or len(mesh.polygons) == 0:
        return
    if not mesh.uv_layers:
        mesh.uv_layers.new(name="UVMap")
    uv_data = mesh.uv_layers.active.data
    verts = mesh.vertices
    for poly in mesh.polygons:
        n = poly.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for li in poly.loop_indices:
            co = verts[mesh.loops[li].vertex_index].co
            if ay >= ax and ay >= az:
                u, v = co.x * tiles_per_meter, co.z * tiles_per_meter
            elif ax >= ay and ax >= az:
                u, v = co.y * tiles_per_meter, co.z * tiles_per_meter
            else:
                u, v = co.x * tiles_per_meter, co.y * tiles_per_meter
            uv_data[li].uv = (u, v)


def _fix_east_asian_eyes_for_gltf(eye_obj: bpy.types.Object, stem: str) -> None:
    """Strips Cycles-only transparent outer cornea faces & builds a deep East-Asian dark-brown eye texture.

    Fixes Pass 2's white-cornea artifact in glTF/Bevy while preserving 100% exact MakeHuman eye UV alignment!
    """
    src_img = bpy.data.images.load(str(EYE_TEX_PATH), check_existing=True)
    w, h = src_img.size[0], src_img.size[1]
    px = np.array(src_img.pixels[:], dtype=np.float32).reshape((h, w, 4))  # bottom-to-top RGBA

    # 1. Remove outer transparent cornea faces (whose UV samples alpha < 0.5 in EYE_TEX_PATH!)
    bm = bmesh.new()
    bm.from_mesh(eye_obj.data)
    uv_layer = bm.loops.layers.uv.active
    del_faces = []
    if uv_layer is not None:
        for f in bm.faces:
            us = [lp[uv_layer].uv.x for lp in f.loops]
            vs = [lp[uv_layer].uv.y for lp in f.loops]
            au = float(sum(us)) / max(1, len(us))
            av = float(sum(vs)) / max(1, len(vs))
            ix = max(0, min(w - 1, int(round(au * (w - 1)))))
            iy = max(0, min(h - 1, int(round(av * (h - 1)))))
            if px[iy, ix, 3] < 0.45:
                del_faces.append(f)
    if del_faces and len(del_faces) < len(bm.faces):
        bmesh.ops.delete(bm, geom=del_faces, context="FACES")
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(eye_obj.data)
    bm.free()
    eye_obj.data.polygons.foreach_set("use_smooth", [True] * len(eye_obj.data.polygons))

    # 2. Synthesize rich, lifelike East-Asian obsidian-espresso iris + warm ivory sclera texture
    eye_out = TMP_TEX_DIR / "song_eye_east_asian.png"
    if not eye_out.exists():
        # Convert bottom-to-top px to top-to-bottom for easy processing, then save
        rgba = np.flipud(px).copy()
        rgb = rgba[:, :, :3]
        luma = 0.299 * rgb[:, :, 0] + 0.587 * rgb[:, :, 1] + 0.114 * rgb[:, :, 2]
        sat = np.max(rgb, axis=-1) - np.min(rgb, axis=-1)
        # Iris/pupil pixels in MakeHuman eye texture are noticeably darker than sclera (`luma < 0.50` avoids corner vascular specks!)
        is_iris = (luma < 0.50) & (rgba[:, :, 3] >= 0.45)
        is_pupil = (luma < 0.12) & (rgba[:, :, 3] >= 0.45)
        # Deepen iris to authentic Northern Song East-Asian dark espresso-brown with warm radial fiber richness
        rgb[is_iris, 0] = np.clip(rgb[is_iris, 0] * 0.34 + 0.035, 0.0, 1.0)
        rgb[is_iris, 1] = np.clip(rgb[is_iris, 1] * 0.22 + 0.018, 0.0, 1.0)
        rgb[is_iris, 2] = np.clip(rgb[is_iris, 2] * 0.16 + 0.010, 0.0, 1.0)
        rgb[is_pupil] = 0.012
        # Warm ivory sclera (never glowing clinical white!)
        is_sclera = (~is_iris) & (rgba[:, :, 3] >= 0.45)
        rgb[is_sclera, 0] = np.clip(rgb[is_sclera, 0] * 0.88 + 0.04, 0.0, 0.90)
        rgb[is_sclera, 1] = np.clip(rgb[is_sclera, 1] * 0.84 + 0.03, 0.0, 0.86)
        rgb[is_sclera, 2] = np.clip(rgb[is_sclera, 2] * 0.80 + 0.02, 0.0, 0.81)
        rgba[:, :, :3] = rgb
        rgba[:, :, 3] = 1.0
        _save_np_png(np.clip(rgba[:, :, :3] * 255.0, 0, 255).astype(np.uint8), eye_out, is_srgb=True)

    m_eye = bpy.data.materials.new(f"GLTF_Eye_{stem}")
    m_eye.use_nodes = True
    nt_e = m_eye.node_tree
    bsdf_e = nt_e.nodes.get("Principled BSDF")
    tex_e = nt_e.nodes.new("ShaderNodeTexImage")
    img_e = bpy.data.images.load(str(eye_out), check_existing=True)
    img_e.colorspace_settings.name = "sRGB"
    tex_e.image = img_e
    nt_e.links.new(tex_e.outputs["Color"], bsdf_e.inputs["Base Color"])
    bsdf_e.inputs["Roughness"].default_value = 0.06
    bsdf_e.inputs["Specular IOR Level"].default_value = 0.65
    eye_obj.data.materials.clear()
    eye_obj.data.materials.append(m_eye)


def _bake_skin_diffuse(body_obj: bpy.types.Object, tex_path: Path, size: int = 512) -> bpy.types.Image:
    TMP_TEX_DIR.mkdir(parents=True, exist_ok=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 8
    scene.cycles.use_denoising = False

    img = bpy.data.images.new(f"Skin_{tex_path.stem}", width=size, height=size, alpha=False)
    img.colorspace_settings.name = "sRGB"
    nt = body_obj.data.materials[0].node_tree
    tex_node = nt.nodes.new("ShaderNodeTexImage")
    tex_node.image = img
    for n in nt.nodes:
        n.select = False
    tex_node.select = True
    nt.nodes.active = tex_node

    orig_arm = body_obj.modifiers["Armature"].show_viewport
    body_obj.modifiers["Armature"].show_viewport = False
    if "Subsurf" in body_obj.modifiers:
        body_obj.modifiers["Subsurf"].show_viewport = False

    bpy.ops.object.select_all(action="DESELECT")
    body_obj.select_set(True)
    bpy.context.view_layer.objects.active = body_obj
    bpy.ops.object.bake(type="DIFFUSE", pass_filter={"COLOR"}, margin=6)

    body_obj.modifiers["Armature"].show_viewport = orig_arm
    if "Subsurf" in body_obj.modifiers:
        body_obj.modifiers["Subsurf"].show_viewport = True

    img.filepath_raw = str(tex_path)
    img.file_format = "PNG"
    # Gently lift & warm East-Asian skin luminosity so faces read vivid & lifelike under Bevy AgX!
    px = np.array(img.pixels[:], dtype=np.float32).reshape((size, size, 4))
    px[:, :, 0] = np.clip(px[:, :, 0] * 1.12 + 0.024, 0.0, 1.0)
    px[:, :, 1] = np.clip(px[:, :, 1] * 1.09 + 0.018, 0.0, 1.0)
    px[:, :, 2] = np.clip(px[:, :, 2] * 1.06 + 0.012, 0.0, 1.0)
    img.pixels.foreach_set(px.ravel())
    img.save()
    return img


def _skin_mesh_by_kdtree(
    obj: bpy.types.Object,
    arm: bpy.types.Object,
    kd_body: KDTree,
    weights_27: list[list[tuple[str, float]]],
) -> None:
    vg_map = {bname: obj.vertex_groups.new(name=bname) for bname in UNIFIED_BONES}
    for vi, v in enumerate(obj.data.vertices):
        _, idx, _ = kd_body.find(v.co)
        for bname, w in weights_27[idx]:
            if w > 1e-4:
                vg_map[bname].add([vi], w, "REPLACE")
    mod = obj.modifiers.new("Armature", "ARMATURE")
    mod.object = arm
    mod.use_deform_preserve_volume = True
    obj.parent = arm


def _skin_mesh_fixed(
    obj: bpy.types.Object,
    arm: bpy.types.Object,
    bone_weights: list[tuple[str, float]],
) -> None:
    n = len(obj.data.vertices)
    all_v = list(range(n))
    for bname, w in bone_weights:
        vg = obj.vertex_groups.new(name=bname)
        vg.add(all_v, w, "REPLACE")
    mod = obj.modifiers.new("Armature", "ARMATURE")
    mod.object = arm
    mod.use_deform_preserve_volume = True
    obj.parent = arm


def _add_ribbon_strip(
    bm: bmesh.types.BMesh,
    pts: list[Vector],
    half_width: float,
    thickness: float = 0.0045,
) -> None:
    """Builds a smooth 3D fabric trim band / lapel / sash ribbon along a curve of surface points."""
    if len(pts) < 2:
        return
    rings: list[list[bmesh.types.BMVert]] = []
    for i, p in enumerate(pts):
        tang = (pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)])
        if tang.length < 1e-6:
            tang = Vector((0.0, 0.0, -1.0))
        else:
            tang.normalize()
        # Consistent front-chest outward normal (never flips sign across x=0!)
        out_n = Vector((p.x * 0.45, -1.0, 0.0)).normalized()
        side = tang.cross(out_n)
        if side.length < 1e-4:
            side = Vector((1.0, 0.0, 0.0))
        else:
            side.normalize()
        out_n = side.cross(tang).normalized()
        if out_n.y > 0.0:
            out_n = -out_n
        v0 = bm.verts.new(p - side * half_width - out_n * (thickness * 0.2))
        v1 = bm.verts.new(p + side * half_width - out_n * (thickness * 0.2))
        v2 = bm.verts.new(p + side * half_width + out_n * thickness)
        v3 = bm.verts.new(p - side * half_width + out_n * thickness)
        rings.append([v0, v1, v2, v3])
    for i in range(len(rings) - 1):
        r0, r1 = rings[i], rings[i + 1]
        for k in range(4):
            kn = (k + 1) % 4
            try:
                bm.faces.new((r0[k], r0[kn], r1[kn], r1[k]))
            except ValueError:
                pass
    try:
        bm.faces.new((rings[0][3], rings[0][2], rings[0][1], rings[0][0]))
        bm.faces.new((rings[-1][0], rings[-1][1], rings[-1][2], rings[-1][3]))
    except ValueError:
        pass


def _build_authentic_song_garments(
    coll: bpy.types.Collection,
    arm: bpy.types.Object,
    data: dict[str, Any],
    weights_27: list[list[tuple[str, float]]],
    outer_obj: bpy.types.Object,
    spec: dict[str, Any],
    mats: dict[str, bpy.types.Material],
    prefix: str,
) -> list[bpy.types.Object]:
    """Sculpts authentic Northern Song Dynasty structural garments & accessories on top of the clean HM08 robe."""
    verts = data["body_verts"]
    j = data["joints"]
    z_clav = float(j["joint-l-clavicle"][2])
    z_chest = float(j["joint-spine-2"][2])
    z_waist = float(j["joint-spine-1"][2])
    z_pelvis = float(j["joint-pelvis"][2])
    z_knee = float(j["joint-l-knee"][2])
    z_ankle = float(j["joint-l-ankle"][2])
    x_sh = max(abs(float(j["joint-l-shoulder"][0])), 0.14)

    kd_body = KDTree(len(verts))
    for vi, p in enumerate(verts):
        kd_body.insert(Vector(p), vi)
    kd_body.balance()

    # Build torso-only KDTree (`abs(x) < x_sh * 0.86`, excluding hanging sleeves!) so belts, lapels & armor hug the torso flush!
    ov_arr = np.array([v.co[:] for v in outer_obj.data.vertices], dtype=np.float64)
    torso_mask = np.abs(ov_arr[:, 0]) < (x_sh * 0.86)
    torso_ov = ov_arr[torso_mask] if np.sum(torso_mask) > 64 else ov_arr
    front_torso_mask = torso_mask & (ov_arr[:, 1] < 0.015)
    front_torso_ov = ov_arr[front_torso_mask] if np.sum(front_torso_mask) > 32 else torso_ov
    kd_front = KDTree(len(front_torso_ov))
    for oi, p in enumerate(front_torso_ov):
        kd_front.insert(Vector(p), oi)
    kd_front.balance()

    # True anatomical Northern Song waist line (`z_belt` sits right above pelvis crest, NEVER up at mid-chest!)
    z_belt = z_pelvis + 0.34 * (z_waist - z_pelvis)

    def _proj_front(x: float, z: float, push: float = 0.0055) -> Vector:
        # Keep exact smooth curve (x, z) and sample ONLY surface depth y from front torso KDTree -> ZERO vertex jitter!
        loc, _, _ = kd_front.find(Vector((x, -0.35, z)))
        if loc is None:
            return Vector((x, -0.14 - push, z))
        return Vector((x, loc.y - push, z))

    def _finish_song_piece(
        name: str,
        bm: bmesh.types.BMesh,
        mat: bpy.types.Material,
        uv_scale: float = 3.8,
        fixed_weights: list[tuple[str, float]] | None = None,
    ) -> bpy.types.Object:
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        mesh = bpy.data.meshes.new(name)
        bm.to_mesh(mesh)
        bm.free()
        mesh.polygons.foreach_set("use_smooth", [True] * len(mesh.polygons))
        obj = bpy.data.objects.new(name, mesh)
        coll.objects.link(obj)
        obj.data.materials.append(mat)
        _assign_garment_box_uvs(obj, tiles_per_meter=uv_scale)
        if fixed_weights is not None:
            _skin_mesh_fixed(obj, arm, fixed_weights)
        else:
            _skin_mesh_by_kdtree(obj, arm, kd_body, weights_27)
        return obj

    def _build_waist_ring(z_ctr: float, half_h: float, rad_pad: float, n_seg: int = 44) -> bmesh.types.BMesh:
        # Sample strictly from TORSO-ONLY vertices (zero arm/sleeve contamination -> zero hula-hoop rings!)
        body_trunk = verts[np.abs(verts[:, 0]) < (x_sh * 0.84)]
        ring_pts = torso_ov[np.abs(torso_ov[:, 2] - z_ctr) < 0.042]
        if len(ring_pts) < 16:
            ring_pts = body_trunk[np.abs(body_trunk[:, 2] - z_ctr) < 0.045]
        cx = float(ring_pts[:, 0].mean())
        cy = float(ring_pts[:, 1].mean())
        pa = np.arctan2(ring_pts[:, 1] - cy, ring_pts[:, 0] - cx)
        pr = np.hypot(ring_pts[:, 0] - cx, ring_pts[:, 1] - cy)
        max_r = x_sh * 0.94 + rad_pad  # Hard anatomical clamp so belt hugs torso snugly!
        angs = np.linspace(-math.pi, math.pi, n_seg, endpoint=False)
        rads = []
        for a in angs:
            d = np.abs(np.arctan2(np.sin(pa - a), np.cos(pa - a)))
            sel = pr[d < 0.30]
            r_raw = (float(np.percentile(sel, 88)) if len(sel) > 0 else 0.145) + rad_pad
            rads.append(min(r_raw, max_r))
        r_arr = np.array(rads, dtype=np.float64)
        for _ in range(4):
            r_arr = 0.5 * r_arr + 0.25 * np.roll(r_arr, 1) + 0.25 * np.roll(r_arr, -1)
        bm = bmesh.new()
        r_in_lo = [bm.verts.new(Vector((cx + math.cos(a) * (r - 0.008), cy + math.sin(a) * (r - 0.008), z_ctr - half_h))) for a, r in zip(angs, r_arr)]
        r_out_lo = [bm.verts.new(Vector((cx + math.cos(a) * r, cy + math.sin(a) * r, z_ctr - half_h))) for a, r in zip(angs, r_arr)]
        r_out_hi = [bm.verts.new(Vector((cx + math.cos(a) * r, cy + math.sin(a) * r, z_ctr + half_h))) for a, r in zip(angs, r_arr)]
        r_in_hi = [bm.verts.new(Vector((cx + math.cos(a) * (r - 0.008), cy + math.sin(a) * (r - 0.008), z_ctr + half_h))) for a, r in zip(angs, r_arr)]
        for k in range(n_seg):
            kn = (k + 1) % n_seg
            bm.faces.new((r_out_lo[k], r_out_lo[kn], r_out_hi[kn], r_out_hi[k]))
            bm.faces.new((r_out_hi[k], r_out_hi[kn], r_in_hi[kn], r_in_hi[k]))
            bm.faces.new((r_in_lo[k], r_in_lo[kn], r_out_lo[kn], r_out_lo[k]))
        return bm

    objs: list[bpy.types.Object] = []
    song_cut = spec["song_cut"]

    # 1. COLLAR & LAPEL GRAMMAR (Northern Song `交领右衽` OR Women's Open Straight `褙子`!)
    if song_cut in ("hero_jiaoling", "scholar_banshan", "merchant_duanhe", "constable_gongren"):
        # Authentic `交领右衽` (Right-Over-Left Crossed Song Collar) hugging upper chest cleanly!
        lapel_w = 0.020 if song_cut == "scholar_banshan" else 0.015
        bm_lap = bmesh.new()
        # Left neck (+X) sweeping smoothly diagonally across sternum down to right lower rib (-X)
        pts_main = []
        for i in range(14):
            t = i / 13.0
            lx = (0.064 * (1.0 - t)) + (-x_sh * 0.56 * t)
            lz = (z_clav + 0.036) * (1.0 - t) + (z_belt + 0.045) * t
            pts_main.append(_proj_front(lx, lz, push=0.0075))
        _add_ribbon_strip(bm_lap, pts_main, half_width=lapel_w, thickness=0.0052)

        # Right neck (-X) descending smoothly into the sternum Y-cross
        pts_sub = []
        for i in range(8):
            t = i / 7.0
            rx = (-0.064 * (1.0 - t)) + (0.008 * t)
            rz = (z_clav + 0.036) * (1.0 - t) + (z_chest + 0.035) * t
            pts_sub.append(_proj_front(rx, rz, push=0.0052))
        _add_ribbon_strip(bm_lap, pts_sub, half_width=lapel_w * 0.90, thickness=0.0044)

        objs.append(_finish_song_piece(f"{prefix}_SongJiaolingLapel", bm_lap, mats["trim"], uv_scale=6.0))

        # Crisp Ivory Inner Under-Collar (`中衣交领`) peeking neatly inside the Y-neck!
        bm_in = bmesh.new()
        pts_in_l = [_proj_front(0.052 * (1.0 - i / 7.0) - 0.004 * (i / 7.0), (z_clav + 0.040) * (1.0 - i / 7.0) + (z_chest + 0.056) * (i / 7.0), push=0.0042) for i in range(8)]
        pts_in_r = [_proj_front(-0.052 * (1.0 - i / 7.0) + 0.004 * (i / 7.0), (z_clav + 0.040) * (1.0 - i / 7.0) + (z_chest + 0.056) * (i / 7.0), push=0.0038) for i in range(8)]
        _add_ribbon_strip(bm_in, pts_in_l, half_width=0.009, thickness=0.0036)
        _add_ribbon_strip(bm_in, pts_in_r, half_width=0.009, thickness=0.0032)
        objs.append(_finish_song_piece(f"{prefix}_SongInnerCollar", bm_in, mats["inner"], uv_scale=5.0))

    elif song_cut == "heroine_beizi":
        # Authentic Northern Song Women's `褙子` (Beizi): Open straight-front vertical antique-gold `缘边` lapel bands
        bm_bz = bmesh.new()
        z_hem = z_pelvis - 0.22
        for sgn in (-1.0, 1.0):
            pts = []
            for i in range(16):
                t = i / 15.0
                bx = sgn * (0.058 + 0.014 * t)
                bz = (z_clav + 0.032) * (1.0 - t) + z_hem * t
                pts.append(_proj_front(bx, bz, push=0.0072))
            _add_ribbon_strip(bm_bz, pts, half_width=0.014, thickness=0.0048)
        objs.append(_finish_song_piece(f"{prefix}_SongBeiziLapels", bm_bz, mats["trim"], uv_scale=6.5))

        bm_sash = _build_waist_ring(z_belt + 0.025, half_h=0.018, rad_pad=0.011)
        for sgn, x_off in ((-1.0, -0.024), (1.0, 0.024)):
            t_pts = []
            for i in range(12):
                t = i / 11.0
                tx = x_off + sgn * 0.012 * t
                tz = (z_belt + 0.012) * (1.0 - t) + (z_knee + 0.05) * t
                loc, _, _ = kd_front.find(Vector((tx, -0.35, tz)))
                p_base = loc if loc is not None else Vector((tx, -0.14, tz))
                t_pts.append(Vector((tx, min(p_base.y, -0.11) - 0.015 - 0.005 * t, tz)))
            _add_ribbon_strip(bm_sash, t_pts, half_width=0.012, thickness=0.0038)
        objs.append(_finish_song_piece(f"{prefix}_SongGongtaoSash", bm_sash, mats["trim"], uv_scale=5.5))

    # 2. CLASS-SPECIFIC STRUCTURAL BELTS, APRONS, HEM BANDS & PUTTEES
    if song_cut in ("hero_jiaoling", "constable_gongren"):
        # Authentic Northern Song `蹀躞带` / `革带` snug boiled-leather waist belt (`z_belt`) with bronze plaques (`銙`)!
        bm_belt = _build_waist_ring(z_belt, half_h=0.024, rad_pad=0.010)
        objs.append(_finish_song_piece(f"{prefix}_SongDiexieBelt", bm_belt, mats["leather"], uv_scale=4.5, fixed_weights=[("Hips", 0.55), ("Spine", 0.45)]))

        bm_plq = bmesh.new()
        for x_off in (-0.10, -0.05, 0.0, 0.05, 0.10):
            p_f = _proj_front(x_off, z_belt, push=0.015)
            cube = bmesh.ops.create_cube(bm_plq, size=1.0)
            for v in cube["verts"]:
                v.co = Vector((p_f.x + v.co.x * 0.022, p_f.y + v.co.y * 0.008, z_belt + v.co.z * 0.028))
        objs.append(_finish_song_piece(f"{prefix}_SongBeltPlaques", bm_plq, mats["bronze"], fixed_weights=[("Hips", 0.55), ("Spine", 0.45)]))

        if song_cut == "hero_jiaoling":
            p_hip = _proj_front(0.10, z_belt - 0.065, push=0.016)
            bm_jd = bmesh.new()
            bmesh.ops.create_cone(bm_jd, cap_ends=True, segments=18, radius1=0.026, radius2=0.026, depth=0.008)
            rot_x = Matrix.Rotation(math.pi * 0.5, 4, "X")
            for v in bm_jd.verts:
                v.co = (rot_x @ v.co) + p_hip
            objs.append(_finish_song_piece(f"{prefix}_SongJadePendant", bm_jd, mats["jade"], fixed_weights=[("Hips", 1.0)]))

        for side_lbl, j_k, j_a, shin_bone in (
            ("L", "joint-l-knee", "joint-l-ankle", "L_Shin"),
            ("R", "joint-r-knee", "joint-r-ankle", "R_Shin"),
        ):
            kp = Vector(j[j_k])
            ap = Vector(j[j_a])
            bm_xt = bmesh.new()
            n_rings = 7
            n_seg = 20
            ring_verts = []
            for ri in range(n_rings):
                t = 0.22 + 0.58 * (ri / float(n_rings - 1))
                c = ap.lerp(kp, t)
                r_band = (0.056 + 0.014 * t) + 0.0032 * math.sin(ri * math.pi)
                rv = []
                for s in range(n_seg):
                    a = s * math.tau / n_seg
                    rv.append(bm_xt.verts.new(Vector((c.x + math.cos(a) * r_band, c.y + math.sin(a) * r_band, c.z))))
                ring_verts.append(rv)
            for ri in range(n_rings - 1):
                for s in range(n_seg):
                    sn = (s + 1) % n_seg
                    bm_xt.faces.new((ring_verts[ri][s], ring_verts[ri][sn], ring_verts[ri + 1][sn], ring_verts[ri + 1][s]))
            objs.append(_finish_song_piece(f"{prefix}_SongXingteng_{side_lbl}", bm_xt, mats["hemp_apron"], uv_scale=6.0, fixed_weights=[(shin_bone, 1.0)]))

    elif song_cut == "scholar_banshan":
        bm_sb = _build_waist_ring(z_belt, half_h=0.025, rad_pad=0.010)
        for sgn, x_off in ((-1.0, -0.028), (1.0, 0.028)):
            t_pts = [_proj_front(x_off + sgn * 0.010 * (i / 10.0), z_belt * (1.0 - i / 10.0) + (z_knee + 0.05) * (i / 10.0), push=0.016) for i in range(11)]
            _add_ribbon_strip(bm_sb, t_pts, half_width=0.016, thickness=0.0042)
        objs.append(_finish_song_piece(f"{prefix}_ScholarDadaiSash", bm_sb, mats["trim"], uv_scale=5.0))

        z_hem_band = float(torso_ov[:, 2].min()) + 0.035
        bm_hl = _build_waist_ring(z_hem_band, half_h=0.024, rad_pad=0.008)
        objs.append(_finish_song_piece(f"{prefix}_ScholarHenglanHem", bm_hl, mats["trim"], uv_scale=5.0))

    elif song_cut == "merchant_duanhe":
        bm_wb = _build_waist_ring(z_belt, half_h=0.020, rad_pad=0.010)
        objs.append(_finish_song_piece(f"{prefix}_MerchantWaistSash", bm_wb, mats["trim"], uv_scale=5.0))

        bm_ap = bmesh.new()
        nx_g, nz_g = 12, 10
        z_ap_hi = z_belt - 0.010
        z_ap_lo = z_pelvis - 0.24
        grid = []
        for iz in range(nz_g):
            tz = iz / float(nz_g - 1)
            pz = z_ap_hi * (1.0 - tz) + z_ap_lo * tz
            half_w = 0.140 + 0.034 * tz
            row = []
            for ix in range(nx_g):
                tx = (ix / float(nx_g - 1)) * 2.0 - 1.0
                px = tx * half_w
                loc, _, _ = kd_front.find(Vector((px, -0.35, pz)))
                base_y = loc.y if loc is not None else -0.15
                curve_y = base_y - 0.012 - 0.010 * tz + 0.014 * (tx * tx)
                row.append(bm_ap.verts.new(Vector((px, curve_y, pz))))
            grid.append(row)
        for iz in range(nz_g - 1):
            for ix in range(nx_g - 1):
                bm_ap.faces.new((grid[iz][ix], grid[iz][ix + 1], grid[iz + 1][ix + 1], grid[iz + 1][ix]))
        ap_obj = _finish_song_piece(f"{prefix}_MerchantApron", bm_ap, mats["hemp_apron"], uv_scale=4.5)
        sol = ap_obj.modifiers.new("Solidify", "SOLIDIFY")
        sol.thickness = 0.0040
        sol.offset = 1.0
        objs.append(ap_obj)

        p_pch = _proj_front(-0.12, z_belt - 0.055, push=0.018)
        bm_pc = bmesh.new()
        bmesh.ops.create_uvsphere(bm_pc, u_segments=14, v_segments=10, radius=0.032)
        for v in bm_pc.verts:
            v.co = Vector((p_pch.x + v.co.x * 0.85, p_pch.y + v.co.y * 0.55, p_pch.z + v.co.z * 1.15))
        objs.append(_finish_song_piece(f"{prefix}_MerchantCoinPouch", bm_pc, mats["leather"], fixed_weights=[("Hips", 1.0)]))

    elif song_cut == "warlord_shanwenjia":
        # Authentic Northern Song *Wujing Zongyao* (1044 CE) TORSO-FITTED 3D `山文甲` Lamellar Cuirass + Pauldrons!
        body_trunk = verts[np.abs(verts[:, 0]) < (x_sh * 0.84)]
        bm_cui = bmesh.new()
        n_ring, n_seg = 12, 36
        z_lo = z_belt - 0.015
        z_hi = z_clav + 0.015
        rings = []
        for iz in range(n_ring):
            tz = iz / float(n_ring - 1)
            pz = z_lo * (1.0 - tz) + z_hi * tz
            sl = torso_ov[np.abs(torso_ov[:, 2] - pz) < 0.038]
            if len(sl) < 12:
                sl = body_trunk[np.abs(body_trunk[:, 2] - pz) < 0.042]
            cx, cy = float(sl[:, 0].mean()), float(sl[:, 1].mean())
            pa = np.arctan2(sl[:, 1] - cy, sl[:, 0] - cx)
            pr = np.hypot(sl[:, 0] - cx, sl[:, 1] - cy)
            max_r = x_sh * 0.92 + 0.015
            angs = np.linspace(-math.pi, math.pi, n_seg, endpoint=False)
            rv = []
            for a in angs:
                d = np.abs(np.arctan2(np.sin(pa - a), np.cos(pa - a)))
                sel = pr[d < 0.30]
                r = min((float(np.percentile(sel, 88)) if len(sel) > 0 else 0.17) + 0.012, max_r)
                if tz > 0.84:
                    r *= 0.90
                rv.append(bm_cui.verts.new(Vector((cx + math.cos(a) * r, cy + math.sin(a) * r, pz))))
            rings.append(rv)
        for iz in range(n_ring - 1):
            for s in range(n_seg):
                sn = (s + 1) % n_seg
                bm_cui.faces.new((rings[iz][s], rings[iz][sn], rings[iz + 1][sn], rings[iz + 1][s]))
        cui_obj = _finish_song_piece(f"{prefix}_ShanwenjiaCuirass", bm_cui, mats["armor"], uv_scale=3.8)
        sol_c = cui_obj.modifiers.new("Solidify", "SOLIDIFY")
        sol_c.thickness = 0.0065
        sol_c.offset = 1.0
        objs.append(cui_obj)

        # Polished bronze `护心镜` chest mirror seated HIGH on the center sternum!
        z_sternum = 0.62 * z_clav + 0.38 * z_belt
        p_mir = _proj_front(0.0, z_sternum, push=0.024)
        bm_mr = bmesh.new()
        bmesh.ops.create_cone(bm_mr, cap_ends=True, segments=22, radius1=0.056, radius2=0.050, depth=0.012)
        rot_x = Matrix.Rotation(math.pi * 0.5, 4, "X")
        for v in bm_mr.verts:
            v.co = (rot_x @ v.co) + p_mir
        objs.append(_finish_song_piece(f"{prefix}_HuxinjingMirror", bm_mr, mats["bronze"], fixed_weights=[("Chest", 0.90), ("Spine", 0.10)]))

        # Twin Layered Song Shoulder Pauldrons (`披膊 / 兽面吞肩`) hugging shoulders cleanly!
        for side_lbl, j_sh_k, arm_bone, sgn in (
            ("L", "joint-l-shoulder", "L_UpperArm", 1.0),
            ("R", "joint-r-shoulder", "R_UpperArm", -1.0),
        ):
            sp = Vector(j[j_sh_k])
            bm_pl = bmesh.new()
            for z_off, r_xy, dz_h in ((0.030, 0.092, 0.058), (-0.024, 0.102, 0.062)):
                n_a = 18
                angs = np.linspace(-0.72 * math.pi, 0.72 * math.pi, n_a) if sgn > 0 else np.linspace(0.28 * math.pi, 1.72 * math.pi, n_a)
                r_top = [bm_pl.verts.new(Vector((sp.x + sgn * 0.014 + math.cos(a) * (r_xy * 0.78), sp.y + math.sin(a) * (r_xy * 0.86), sp.z + z_off + 0.028))) for a in angs]
                r_bot = [bm_pl.verts.new(Vector((sp.x + sgn * 0.026 + math.cos(a) * r_xy, sp.y + math.sin(a) * (r_xy * 0.92), sp.z + z_off - dz_h))) for a in angs]
                for k in range(n_a - 1):
                    bm_pl.faces.new((r_top[k], r_top[k + 1], r_bot[k + 1], r_bot[k]))
            p_obj = _finish_song_piece(
                f"{prefix}_Pauldron_{side_lbl}",
                bm_pl,
                mats["armor"],
                uv_scale=4.5,
                fixed_weights=[(arm_bone, 0.65), ("Chest", 0.35)],
            )
            psol = p_obj.modifiers.new("Solidify", "SOLIDIFY")
            psol.thickness = 0.0055
            psol.offset = 1.0
            objs.append(p_obj)

        # Snug Crimson Silk Battle Sash (`战带`) hugging waist cleanly beneath the cuirass!
        bm_ws = _build_waist_ring(z_belt - 0.005, half_h=0.032, rad_pad=0.016)
        objs.append(_finish_song_piece(f"{prefix}_WarlordBattleSash", bm_ws, mats["trim"], uv_scale=4.5, fixed_weights=[("Hips", 0.55), ("Spine", 0.45)]))

    return objs


def _add_song_headgear_and_grooming(
    coll: bpy.types.Collection,
    arm: bpy.types.Object,
    data: dict[str, Any],
    kind: str,
    beard_kind: str,
    prefix: str,
    mats: dict[str, bpy.types.Material],
) -> list[bpy.types.Object]:
    """Sculpts authentic Northern Song headgear, coiffure, `簪花`, and male beards skinned to `Head`."""
    lm = data["landmarks"]
    head_top = Vector(lm["crown"])
    upper_lip = Vector(lm["upper_lip"])
    chin = Vector(lm["chin"])
    objs: list[bpy.types.Object] = []

    hair_mat = mats["hair"]
    silk_cap_mat = mats["cap"]
    jade_mat = mats["jade"]
    gold_mat = mats["bronze"]
    iron_mat = mats["armor"]
    blossom_mat = _pbr_mat(f"{prefix}_SongZanhua", [0.84, 0.54, 0.58], rough=0.58, metallic=0.0)

    def _finish_mesh(name: str, bm: bmesh.types.BMesh, mat: bpy.types.Material, uv_scale: float = 5.0) -> bpy.types.Object:
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        mesh = bpy.data.meshes.new(name)
        bm.to_mesh(mesh)
        bm.free()
        mesh.polygons.foreach_set("use_smooth", [True] * len(mesh.polygons))
        obj = bpy.data.objects.new(name, mesh)
        coll.objects.link(obj)
        obj.data.materials.append(mat)
        _assign_garment_box_uvs(obj, tiles_per_meter=uv_scale)
        vg = obj.vertex_groups.new(name="Head")
        vg.add(list(range(len(mesh.vertices))), 1.0, "REPLACE")
        mod = obj.modifiers.new("Armature", "ARMATURE")
        mod.object = arm
        obj.parent = arm
        objs.append(obj)
        return obj

    # Base sleek anatomical Northern Song pulled-back hair cap (`束发乌发`)
    bm_cap = bmesh.new()
    bmesh.ops.create_uvsphere(bm_cap, u_segments=24, v_segments=16, radius=1.0)
    h_rx, h_ry, h_rz = 0.088, 0.104, 0.100
    cap_cz = head_top.z - 0.086
    for v in bm_cap.verts:
        nx, ny, nz = v.co.x, v.co.y, v.co.z
        if ny < -0.18 and nz < 0.56:
            ny = -0.18 + 0.25 * max(0.0, 0.56 - nz)
        if nz < -0.35:
            nz = -0.35
        v.co = Vector((
            nx * h_rx * (1.03 if nz > 0.2 else 0.99),
            ny * h_ry + 0.014,
            nz * h_rz + cap_cz,
        ))
    _finish_mesh(f"{prefix}_SongHairCap", bm_cap, hair_mat)

    if kind == "hero_topknot":
        bm = bmesh.new()
        bmesh.ops.create_uvsphere(bm, u_segments=16, v_segments=12, radius=0.044)
        for v in bm.verts:
            v.co.z = v.co.z * 1.15 + head_top.z + 0.022
            v.co.y += 0.022
        _finish_mesh(f"{prefix}_Topknot", bm, hair_mat)

        bm2 = bmesh.new()
        bmesh.ops.create_cone(bm2, cap_ends=True, segments=12, radius1=0.0065, radius2=0.0045, depth=0.160)
        for v in bm2.verts:
            v.co = Vector((v.co.z, v.co.y + 0.022, v.co.x + head_top.z + 0.026))
        _finish_mesh(f"{prefix}_JadePin", bm2, jade_mat)

        bm3 = bmesh.new()
        bmesh.ops.create_cone(bm3, cap_ends=True, segments=16, radius1=0.047, radius2=0.042, depth=0.024)
        for v in bm3.verts:
            v.co.z += head_top.z + 0.006
            v.co.y += 0.022
        _finish_mesh(f"{prefix}_CrownBand", bm3, gold_mat)

    elif kind == "maiden_bun":
        # Coiled Northern Song `高髻 / 云髻` + celadon `玉簪` + Song `簪花` floral blossom cluster!
        bm = bmesh.new()
        bmesh.ops.create_uvsphere(bm, u_segments=16, v_segments=12, radius=0.054)
        for v in bm.verts:
            v.co.x *= 1.12
            v.co.y = v.co.y * 0.92 + 0.036
            v.co.z = v.co.z * 0.80 + head_top.z + 0.018
        _finish_mesh(f"{prefix}_MaidenBun", bm, hair_mat)

        bm_back = bmesh.new()
        bmesh.ops.create_cone(bm_back, cap_ends=True, segments=14, radius1=0.068, radius2=0.052, depth=0.20)
        for v in bm_back.verts:
            v.co.x *= 1.10
            v.co.y = v.co.y * 0.44 + 0.088
            v.co.z += head_top.z - 0.165
        _finish_mesh(f"{prefix}_MaidenBackHair", bm_back, hair_mat)

        bm2 = bmesh.new()
        bmesh.ops.create_cone(bm2, cap_ends=True, segments=10, radius1=0.0065, radius2=0.0045, depth=0.175)
        for v in bm2.verts:
            v.co = Vector((v.co.z, v.co.y + 0.034, v.co.x + head_top.z + 0.022))
        _finish_mesh(f"{prefix}_JadeHairpin", bm2, jade_mat)

        # Authentic Song `簪花` (Zanhua) — 3 sculpted plum/peony silk blossoms pinned beside her chignon!
        bm_fl = bmesh.new()
        for ox, oy, oz, rad in ((0.056, 0.014, 0.024, 0.018), (0.046, -0.004, 0.038, 0.014), (0.066, 0.028, 0.010, 0.013)):
            sph = bmesh.ops.create_uvsphere(bm_fl, u_segments=10, v_segments=8, radius=rad)
            for v in sph["verts"]:
                v.co = Vector((v.co.x * 0.85 + ox, v.co.y * 0.65 + oy, v.co.z * 0.85 + head_top.z + oz))
        _finish_mesh(f"{prefix}_SongZanhuaBlossoms", bm_fl, blossom_mat)

    elif kind == "scholar_dongpojin":
        # Authentic folded boxy Northern Song `东坡巾` (Dongpo Jin) seated snugly on brow!
        bm = bmesh.new()
        bmesh.ops.create_cube(bm, size=1.0)
        bmesh.ops.bevel(bm, geom=list(bm.edges), offset=0.08, segments=2, affect="EDGES")
        for v in bm.verts:
            t = v.co.z + 0.5
            w_scale = 0.164 * (1.0 - 0.09 * t)
            d_scale = 0.186 * (1.0 - 0.07 * t)
            v.co.x *= w_scale
            v.co.y = v.co.y * d_scale + 0.012
            v.co.z = head_top.z - 0.060 + t * 0.148
        _finish_mesh(f"{prefix}_DongpoJin", bm, silk_cap_mat)

    elif kind == "merchant_cap":
        # Authentic *Qingming Shanghe Tu* `软脚幞头` (Ruanjiao Futou) + twin drooping soft cloth nape ties!
        bm = bmesh.new()
        bmesh.ops.create_uvsphere(bm, u_segments=18, v_segments=12, radius=0.102)
        for v in bm.verts:
            if v.co.z < -0.03:
                v.co.z = -0.03
            v.co.y = v.co.y * 1.07 + 0.010
            v.co.z = v.co.z * 0.84 + head_top.z - 0.044
        # Twin soft drooping cloth tails behind nape (`软脚`)
        for sgn in (-1.0, 1.0):
            tail = bmesh.ops.create_cube(bm, size=1.0)
            for v in tail["verts"]:
                v.co = Vector((
                    sgn * (0.044 + (0.5 - v.co.z) * 0.025) + v.co.x * 0.022,
                    0.108 + v.co.y * 0.008,
                    head_top.z - 0.115 + v.co.z * 0.115,
                ))
        _finish_mesh(f"{prefix}_RuanjiaoFutou", bm, silk_cap_mat)

    elif kind == "constable_futou":
        # Iconic Northern Song official `展脚幞头` (Zhanjiao Futou) with realistic slender lacquered wings (`56cm`)
        bm = bmesh.new()
        bmesh.ops.create_cone(bm, cap_ends=True, segments=18, radius1=0.098, radius2=0.084, depth=0.105)
        for v in bm.verts:
            v.co.y += 0.010
            v.co.z += head_top.z - 0.004
        _finish_mesh(f"{prefix}_FutouCrown", bm, silk_cap_mat)

        bm2 = bmesh.new()
        bmesh.ops.create_cube(bm2, size=1.0)
        for v in bm2.verts:
            v.co.x *= 0.56
            v.co.y = v.co.y * 0.016 + 0.052
            v.co.z = v.co.z * 0.026 + head_top.z - 0.020
        _finish_mesh(f"{prefix}_FutouWings", bm2, silk_cap_mat)

    elif kind == "warlord_helm":
        # Brow-fitted Northern Song *Wujing Zongyao* `凤翅兜鍪` (Fengchi Doumou): low dome + brow rim (`眉庇`) +
        # upturned bronze phoenix wings (`凤翅`) + lamellar neck/cheek guard (`顿项`)!
        bm = bmesh.new()
        bmesh.ops.create_uvsphere(bm, u_segments=20, v_segments=14, radius=0.112)
        for v in bm.verts:
            if v.co.z < -0.025:
                v.co.z = -0.025
            v.co.y = v.co.y * 1.07 + 0.012
            v.co.z = v.co.z * 0.96 + head_top.z - 0.054  # Seated LOW & SNUG right down to the brow line!
        _finish_mesh(f"{prefix}_DoumouDome", bm, iron_mat, uv_scale=6.0)

        # Bronze brow-guard band (`眉庇`) + top spire + twin upturned phoenix wings (`凤翅`)!
        bm_tr = bmesh.new()
        bmesh.ops.create_cone(bm_tr, cap_ends=True, segments=14, radius1=0.022, radius2=0.005, depth=0.088)
        for v in bm_tr.verts:
            v.co.y += 0.012
            v.co.z += head_top.z + 0.068
        # Upturned bronze side wings (`凤翅`)
        for sgn in (-1.0, 1.0):
            wing = bmesh.ops.create_cube(bm_tr, size=1.0)
            for v in wing["verts"]:
                t = (v.co.x + 0.5) if sgn > 0 else (0.5 - v.co.x)
                v.co = Vector((
                    sgn * (0.106 + t * 0.056),
                    0.010 + v.co.y * 0.016 - t * 0.012,
                    head_top.z - 0.058 + v.co.z * (0.044 * (1.0 - 0.35 * t)) + t * 0.048,
                ))
        _finish_mesh(f"{prefix}_FengchiWings", bm_tr, gold_mat)

        # Lamellar cheek & nape guard (`顿项`) wrapping cleanly around ears & back of neck!
        bm_dn = bmesh.new()
        n_d = 18
        angs = np.linspace(-0.18 * math.pi, 1.18 * math.pi, n_d)
        r_hi = [bm_dn.verts.new(Vector((math.cos(a) * 0.114, 0.012 + math.sin(a) * 0.118, head_top.z - 0.072))) for a in angs]
        r_lo = [bm_dn.verts.new(Vector((math.cos(a) * 0.128, 0.018 + math.sin(a) * 0.130, head_top.z - 0.195))) for a in angs]
        for k in range(n_d - 1):
            bm_dn.faces.new((r_hi[k], r_hi[k + 1], r_lo[k + 1], r_lo[k]))
        dn_obj = _finish_mesh(f"{prefix}_DunxiangNeckGuard", bm_dn, iron_mat, uv_scale=6.0)
        sol_d = dn_obj.modifiers.new("Solidify", "SOLIDIFY")
        sol_d.thickness = 0.0055
        sol_d.offset = 1.0

    # Authentic Northern Song Male Grooming (Scholar beard, Merchant mustache, Frontier Warlord full beard!)
    if beard_kind in ("scholar_beard", "merchant_mustache", "warlord_beard"):
        bm_b = bmesh.new()
        # Refined drooping Song mustache (`八字须`)
        for sgn in (-1.0, 1.0):
            pts = []
            for i in range(6):
                t = i / 5.0
                mx = sgn * (0.006 + 0.036 * t)
                my = upper_lip.y - 0.005 + 0.016 * (t * t)
                mz = upper_lip.z + 0.006 - 0.016 * (t * t)
                pts.append(Vector((mx, my, mz)))
            _add_ribbon_strip(bm_b, pts, half_width=0.0055 if beard_kind != "warlord_beard" else 0.0075, thickness=0.005)

        if beard_kind == "scholar_beard":
            # Graceful slender Northern Song literati chin goatee (`美须髯` per *Wen Hui Tu*)
            c_pts = [
                Vector((0.0, chin.y - 0.004, chin.z + 0.008)),
                Vector((0.0, chin.y - 0.009, chin.z - 0.022)),
                Vector((0.0, chin.y - 0.006, chin.z - 0.068)),
            ]
            _add_ribbon_strip(bm_b, c_pts, half_width=0.016, thickness=0.009)
        elif beard_kind == "warlord_beard":
            # Sleek tapered Song frontier general chin beard (`美髯` — zero glossy ball artifact!)
            c_pts = [
                Vector((0.0, chin.y - 0.003, chin.z + 0.012)),
                Vector((0.0, chin.y - 0.008, chin.z - 0.018)),
                Vector((0.0, chin.y - 0.004, chin.z - 0.064)),
                Vector((0.0, chin.y + 0.004, chin.z - 0.105)),
            ]
            _add_ribbon_strip(bm_b, c_pts, half_width=0.024, thickness=0.011)
        _finish_mesh(f"{prefix}_SongFacialHair", bm_b, _pbr_mat(f"{prefix}_MatteBeard", [0.024, 0.021, 0.022], rough=0.84, metallic=0.0))

    return objs


def _make_song_role(spec: dict[str, Any]) -> dict[str, Any]:
    role = generate_role_v3(
        seed=spec["seed"],
        culture_override="east_asian_modern",
        profession_override=spec["archetype"],
        mood_override=spec["mood"],
        sex_override=spec["sex"],
        body_shape_override=spec["somatotype"],
        lower_cut_override=spec["lower_cut"],
    )
    role["identity"]["full_name"] = spec["name"]
    role["identity"]["age"] = spec["age"]
    role["identity"]["dominant_ancestry"] = "asian"
    # Support authentic regional demographic variation (Central Plains/Jiangnan vs Hexi Silk Road frontier!)
    role["identity"]["ancestry_mix"] = spec.get("ancestry_mix", {"african": 0.0, "asian": 0.92, "caucasian": 0.08})
    role["biometrics"]["height_cm"] = spec["height_cm"]
    role["biometrics"]["skin_melanin"] = spec["skin_melanin"]
    role["biometrics"]["age_wrinkles"] = spec.get("age_wrinkles", 0.16)
    h_norm = max(0.05, min(0.95, (spec["height_cm"] - 155.0) / 38.0))
    role["biometrics"]["hm08_targets"] = _build_hm08_morph_recipe(
        sex=spec["sex"],
        age=spec["age"],
        ancestry=role["identity"]["ancestry_mix"],
        somatotype=spec["somatotype"],
        muscle=spec["muscle"],
        weight=spec["weight"],
        height_norm=h_norm,
        face_dna=role["biometrics"]["face_dna"],
    )
    role["grooming"]["hair_style"] = spec["hair_style"]
    role["grooming"]["hair_melanin"] = spec.get("hair_melanin", 0.94)
    role["grooming"]["hair_redness"] = 0.04
    role["grooming"]["gray_mix"] = spec.get("gray_mix", 0.03)
    role["grooming"]["has_stubble"] = spec.get("has_stubble", False)
    role["grooming"]["stubble_density"] = 0.40 if spec.get("has_stubble", False) else 0.0
    role["grooming"]["eye_hsv_shift"] = [0.49, 0.96, 0.72]

    w = role["wardrobe"]
    w["garment_cut"] = spec["garment_cut"]
    w["lower_cut"] = spec["lower_cut"]
    w["textile_pattern"] = "solid_weave"
    w["outer_rgb"] = spec["outer_rgb"]
    w["inner_rgb"] = spec["inner_rgb"]
    w["trouser_rgb"] = spec["trouser_rgb"]
    w["accent_rgb"] = spec["accent_rgb"]
    w["boot_rgb"] = spec.get("boot_rgb", [0.032, 0.024, 0.020])
    w["accessories"] = {
        "glasses": "none",
        "wristwatch": "none",
        "stethoscope": False,
        "id_badge": False,
        "scarf": False,
        "headwear": "none",
        "pendant": False,
    }
    return role


SONG_CHARACTER_SPECS: list[dict[str, Any]] = [
    {
        "stem": "song_hero_xingzhe_27j",
        "name": "Xingzhe (行者)",
        "seed": 3801,
        "archetype": "tea_master_chef",
        "sex": "male",
        "age": 26,
        "somatotype": "athletic_vtaper",
        "height_cm": 179.0,
        "muscle": 0.68,
        "weight": 0.42,
        "skin_melanin": 0.25,
        "mood": "focused",
        "hair_style": "short_textured",
        "garment_cut": "mandarin_tunic",   # Closed front base shell (Qing frog toggles stripped -> replaced with Song `交领右衽`!)
        "lower_cut": "wide_hakama",
        "song_cut": "hero_jiaoling",
        "textile_kind": "song_jin_indigo",
        "outer_rgb": [0.048, 0.098, 0.195],   # Authentic multi-dip indigo *SongJin* brocade twill
        "inner_rgb": [0.80, 0.76, 0.68],      # Unbleached silk `中衣`
        "trouser_rgb": [0.024, 0.028, 0.038], # Ink-slate martial trousers
        "accent_rgb": [0.46, 0.085, 0.068],   # Madder-cinnabar `缘边` trim
        "headgear": "hero_topknot",
        "beard": "none",
        "clips": [
            ("Idle_Breathing_LookAround", 48),
            ("Walk_Personality", 40),
            ("Swagger_Strut", 40),
            ("Martial_TaiChi_Flow", 48),
            ("Warm_Bow_Greeting", 40),
            ("Joyful_Celebrate", 48),
        ],
    },
    {
        "stem": "song_heroine_linwan_27j",
        "name": "Lin Wan (林婉)",
        "seed": 3802,
        "archetype": "textile_weaver",
        "sex": "female",
        "age": 24,
        "somatotype": "petite_compact",
        "height_cm": 162.5,
        "muscle": 0.30,
        "weight": 0.34,
        "skin_melanin": 0.22,                 # Jiangnan fair shaded complexion
        "ancestry_mix": {"african": 0.0, "asian": 0.96, "caucasian": 0.04},
        "mood": "serene",
        "hair_style": "long_layered",
        "garment_cut": "draped_scarf_coat",   # Open-front base coat (buttons/pocket stripped -> authentic Northern Song `褙子`!)
        "lower_cut": "pleated_midi_skirt",    # Authentic `百迭裙` pleated skirt!
        "song_cut": "heroine_beizi",
        "textile_kind": "ling_celadon_floral",
        "outer_rgb": [0.165, 0.345, 0.295],   # Ru-ware / Yue celadon *Ling* floral damask
        "inner_rgb": [0.88, 0.79, 0.71],      # Peach-ivory silk `抹胸` bodice
        "trouser_rgb": [0.065, 0.145, 0.155], # Deep teal-celadon pleated `百迭裙`
        "accent_rgb": [0.64, 0.46, 0.15],     # Antique gold woven `缘边` & `宫绦`
        "headgear": "maiden_bun",
        "beard": "none",
        "clips": [
            ("Idle_Breathing_LookAround", 44),
            ("Walk_Personality", 40),
            ("Warm_Bow_Greeting", 40),
            ("Talk_And_Wave", 44),
        ],
    },
    {
        "stem": "song_scholar_su_27j",
        "name": "Su Dongpo-style Scholar (苏文士)",
        "seed": 3803,
        "archetype": "civic_magistrate",
        "sex": "male",
        "age": 38,
        "somatotype": "balanced_mesomorph",
        "height_cm": 176.0,
        "muscle": 0.38,
        "weight": 0.44,
        "skin_melanin": 0.28,
        "mood": "serene",
        "hair_style": "short_textured",
        "garment_cut": "mandarin_tunic",      # Closed-front base robe -> authentic Northern Song `襕衫/直裰`!
        "lower_cut": "wide_hakama",
        "song_cut": "scholar_banshan",
        "textile_kind": "ling_moonwhite_scholar",
        "outer_rgb": [0.60, 0.62, 0.57],      # Moon-white *Ling* literati silk damask
        "inner_rgb": [0.84, 0.82, 0.76],      # Crisp ivory inner collar
        "trouser_rgb": [0.055, 0.082, 0.125], # Deep ink-indigo lower robe
        "accent_rgb": [0.045, 0.055, 0.075],  # Iconic Northern Song dark ink `缘边` & `横襕`!
        "headgear": "scholar_dongpojin",
        "beard": "scholar_beard",
        "clips": [
            ("Idle_Breathing_LookAround", 44),
            ("Walk_Personality", 40),
            ("Thoughtful_Inspect", 44),
            ("Warm_Bow_Greeting", 40),
        ],
    },
    {
        "stem": "song_merchant_zhang_27j",
        "name": "Merchant Zhang (张掌柜)",
        "seed": 3804,
        "archetype": "tea_master_chef",
        "sex": "male",
        "age": 48,
        "somatotype": "curvy_hourglass",
        "height_cm": 171.5,
        "muscle": 0.44,
        "weight": 0.72,
        "skin_melanin": 0.36,
        "age_wrinkles": 0.34,
        "gray_mix": 0.16,
        "mood": "joyful",
        "hair_style": "short_textured",
        "garment_cut": "mandarin_tunic",      # Closed base -> *Qingming Shanghe Tu* `交领短褐` + `围裙`!
        "lower_cut": "tailored_trousers",
        "song_cut": "merchant_duanhe",
        "textile_kind": "ma_ochre_hemp",
        "outer_rgb": [0.42, 0.25, 0.10],      # Warm acorn-walnut dyed coarse ramie/hemp (`短褐`)
        "inner_rgb": [0.78, 0.73, 0.63],      # Raw flax under-collar
        "trouser_rgb": [0.11, 0.082, 0.058],  # Earth-chestnut hemp trousers
        "accent_rgb": [0.22, 0.13, 0.06],     # Dark walnut trim & waist sash
        "headgear": "merchant_cap",
        "beard": "merchant_mustache",
        "clips": [
            ("Idle_Breathing_LookAround", 44),
            ("Walk_Personality", 40),
            ("Talk_And_Wave", 44),
            ("Joyful_Celebrate", 44),
        ],
    },
    {
        "stem": "song_constable_zhan_27j",
        "name": "Six Doors Constable Zhan (展捕头)",
        "seed": 3805,
        "archetype": "civic_magistrate",
        "sex": "male",
        "age": 31,
        "somatotype": "lean_ectomorph",
        "height_cm": 183.0,
        "muscle": 0.74,
        "weight": 0.48,
        "skin_melanin": 0.34,
        "mood": "focused",
        "hair_style": "short_textured",
        "garment_cut": "mandarin_tunic",      # Closed base -> Kaifeng `公人交领窄袖袍` + `革带` + `行滕`!
        "lower_cut": "tailored_trousers",
        "song_cut": "constable_gongren",
        "textile_kind": "guan_twill_navy",
        "outer_rgb": [0.042, 0.078, 0.185],   # Imperial Kaifeng iron-navy 2/2 serge twill
        "inner_rgb": [0.78, 0.76, 0.70],      # Ivory inner collar
        "trouser_rgb": [0.028, 0.035, 0.054], # Dark patrol trousers
        "accent_rgb": [0.52, 0.09, 0.07],     # Yamen crimson-vermilion `缘边` trim
        "headgear": "constable_futou",
        "beard": "none",
        "clips": [
            ("Idle_Breathing_LookAround", 44),
            ("Walk_Personality", 40),
            ("Swagger_Strut", 40),
            ("Martial_TaiChi_Flow", 44),
        ],
    },
    {
        "stem": "song_warlord_hu_27j",
        "name": "Heifeng Warlord Hu (镇山虎)",
        "seed": 3806,
        "archetype": "botanical_agronomist",
        "sex": "male",
        "age": 42,
        "somatotype": "stocky_endomorph",
        "height_cm": 191.0,
        "muscle": 0.86,
        "weight": 0.78,
        "skin_melanin": 0.42,
        "ancestry_mix": {"african": 0.0, "asian": 0.80, "caucasian": 0.20},  # Hexi / Silk Road Northwest frontier traits!
        "age_wrinkles": 0.38,
        "has_stubble": True,
        "mood": "irritated",
        "hair_style": "short_textured",
        "garment_cut": "mandarin_tunic",      # Closed war tunic underneath 3D `山文甲` cuirass & pauldrons!
        "lower_cut": "wide_hakama",
        "song_cut": "warlord_shanwenjia",
        "textile_kind": "ma_ochre_hemp",
        "outer_rgb": [0.22, 0.046, 0.044],    # Charred madder-crimson war under-robe
        "inner_rgb": [0.10, 0.09, 0.088],     # Dark quilted collar lining
        "trouser_rgb": [0.032, 0.028, 0.028], # Iron-soot war trousers
        "accent_rgb": [0.48, 0.08, 0.06],     # Crimson war sash
        "headgear": "warlord_helm",
        "beard": "warlord_beard",
        "clips": [
            ("Idle_Breathing_LookAround", 44),
            ("Swagger_Strut", 40),
            ("Martial_TaiChi_Flow", 48),
            ("ArmsCrossed_Skeptical", 40),
        ],
    },
]


def _build_and_export_character(spec: dict[str, Any], also_bake_vat: bool = False) -> dict[str, Any]:
    t0 = time.time()
    stem = spec["stem"]
    _reset_scene()
    role = _make_song_role(spec)

    coll = bpy.data.collections.new(f"Song_{stem}")
    bpy.context.scene.collection.children.link(coll)
    data = load_hm08_fullbody(
        role["biometrics"]["hm08_targets"],
        role["identity"]["ancestry_mix"],
        target_height_m=float(role["biometrics"]["height_cm"]) / 100.0,
    )
    arm = build_unified_armature(coll, data, stem)
    bp = build_skinned_human_body_and_grooms(
        coll, arm, data, role, stem,
        strand_count=1200,
        build_gltf_hair_cards=False,
    )
    w_objs = build_fullbody_wardrobe(coll, arm, data, bp["body_normals"], bp["weights_21"], role, stem)

    # STRIP ALL ANACHRONISTIC QING / WESTERN / MODERN PARTS!
    # (`FrogToggles` = Qing, `Buttons`/`ChestPocket`/`BeltBuckle`/`Belt`/`BeltLoops` = Modern, `Collar` = Modern/Mandarin)
    anachronistic_keys = ("FrogToggles", "Buttons", "ChestPocket", "BeltBuckle", "BeltLoops", "_Belt", "_Collar")
    kept_w_objs: list[bpy.types.Object] = []
    outer_obj: bpy.types.Object | None = None
    for obj in w_objs:
        if any(k in obj.name for k in anachronistic_keys):
            bpy.data.objects.remove(obj, do_unlink=True)
            continue
        if "OuterGarment" in obj.name:
            outer_obj = obj
        kept_w_objs.append(obj)
    w_objs = kept_w_objs

    # Build Authentic Northern Song Woven PBR Materials (with baked 512x512 Albedo + Normal maps!)
    w = role["wardrobe"]
    mats = {
        "outer": _make_textured_pbr_mat(f"GLTF_Outer_{stem}", spec["textile_kind"], w["outer_rgb"], rough=0.64, accent_rgb=w["accent_rgb"]),
        "trim": _make_textured_pbr_mat(f"GLTF_Trim_{stem}", "silk_trim_brocade", w["accent_rgb"], rough=0.52, accent_rgb=[0.74, 0.56, 0.18]),
        "inner": _make_textured_pbr_mat(f"GLTF_Inner_{stem}", "ling_moonwhite_scholar", w["inner_rgb"], rough=0.72),
        "trouser": _make_textured_pbr_mat(f"GLTF_Trouser_{stem}", "guan_twill_navy", w["trouser_rgb"], rough=0.76),
        "hemp_apron": _make_textured_pbr_mat(f"GLTF_HempApron_{stem}", "hemp_apron", [0.58, 0.52, 0.42], rough=0.86),
        "leather": _make_textured_pbr_mat(f"GLTF_Leather_{stem}", "leather_grain", [0.095, 0.056, 0.034], rough=0.46),
        "boot": _make_textured_pbr_mat(f"GLTF_Boot_{stem}", "leather_grain", w["boot_rgb"], rough=0.48),
        "sole": _pbr_mat(f"GLTF_Sole_{stem}", [0.038, 0.036, 0.034], rough=0.82),
        "armor": _make_textured_pbr_mat(f"GLTF_Armor_{stem}", "shanwenjia_steel", [0.18, 0.17, 0.18], rough=0.34, metallic=0.80, normal_strength=1.15),
        "bronze": _pbr_mat(f"GLTF_Bronze_{stem}", [0.68, 0.50, 0.16], rough=0.28, metallic=0.88),
        "jade": _pbr_mat(f"GLTF_Jade_{stem}", [0.22, 0.58, 0.46], rough=0.20, metallic=0.04),
        "hair": _pbr_mat(f"GLTF_Hair_{stem}", [0.022, 0.019, 0.022], rough=0.44, metallic=0.04),
        "cap": _make_textured_pbr_mat(f"GLTF_Cap_{stem}", "guan_twill_navy", [0.036, 0.038, 0.046], rough=0.64),
    }

    # Assign woven PBR textures & uniform box UVs to all kept base wardrobe pieces
    for obj in w_objs:
        n = obj.name
        _assign_garment_box_uvs(obj, tiles_per_meter=3.8)
        if any(k in n for k in ("Cuff", "Trim", "Scarf")):
            m = mats["trim"]
        elif any(k in n for k in ("Outer", "Hem")):
            m = mats["outer"]
        elif any(k in n for k in ("Inner", "Crewneck")):
            m = mats["inner"]
        elif any(k in n for k in ("Trousers", "Skirt")):
            m = mats["trouser"]
        elif any(k in n for k in ("BootUpper", "BootWelt")):
            m = mats["boot"]
        elif "BootSole" in n:
            m = mats["sole"]
        else:
            m = mats["bronze"]
        obj.data.materials.clear()
        obj.data.materials.append(m)

    # Sculpt & attach 100% Historically-Authentic Northern Song Garment Overlays!
    song_garment_objs: list[bpy.types.Object] = []
    if outer_obj is not None:
        song_garment_objs = _build_authentic_song_garments(
            coll, arm, data, bp["weights_21"], outer_obj, spec, mats, stem
        )
        w_objs.extend(song_garment_objs)

    headgear_objs = _add_song_headgear_and_grooming(
        coll, arm, data, spec["headgear"], spec.get("beard", "none"), stem, mats
    )
    boot_soles = [o for o in w_objs if "BootSole_" in o.name]

    # Bake skin diffuse albedo texture so Cycles procedural melanin/blush/lips/wrinkles export cleanly!
    tex_p = TMP_TEX_DIR / f"{stem}_skin.png"
    skin_img = _bake_skin_diffuse(bp["body"], tex_p, size=512)

    m_skin = bpy.data.materials.new(f"GLTF_Skin_{stem}")
    m_skin.use_nodes = True
    nt = m_skin.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    tex_node = nt.nodes.new("ShaderNodeTexImage")
    tex_node.image = skin_img
    nt.links.new(tex_node.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = 0.48
    bp["body"].data.materials.clear()
    bp["body"].data.materials.append(m_skin)

    # FIX WHITE EYES: Strip Cycles transparent outer cornea shell & apply deep East-Asian obsidian-brown iris texture!
    _fix_east_asian_eyes_for_gltf(bp["eyes"], stem)

    # FIX FAINT BROWS/LASHES: Assign crisp glTF-native jet-black material to `LashesAndBrows`!
    for f_obj in bp["facs_synced_objs"]:
        if "Lashes" in f_obj.name or "Brow" in f_obj.name:
            f_obj.data.materials.clear()
            f_obj.data.materials.append(mats["hair"])

    # Remove Cycles Curves scalp hair (not glTF-portable); keep sculpted Song coiffure & headgear
    if bp["scalp_hair"] is not None:
        bpy.data.objects.remove(bp["scalp_hair"], do_unlink=True)

    # Clean modifiers before baking NLA tracks & exporting standard Bevy-compatible glTF 2.0
    for obj in list(coll.objects):
        if obj.type == "MESH":
            if "Subsurf" in obj.modifiers:
                obj.modifiers.remove(obj.modifiers["Subsurf"])
            if "Solidify" in obj.modifiers and obj.data.shape_keys is None:
                arm_m = obj.modifiers.get("Armature")
                if arm_m:
                    arm_m.show_viewport = False
                bpy.context.view_layer.objects.active = obj
                bpy.ops.object.modifier_apply(modifier="Solidify")
                if arm_m:
                    arm_m.show_viewport = True
            obj.parent = arm

    # Optional: Bake real HM08 GPU-VAT crowd binary BEFORE NLA strips alter live pose!
    vat_stats: dict[str, Any] = {}
    if also_bake_vat:
        vat_stats = _bake_hm08_crowd_vat_binary(
            arm, bp["body"], bp["facs_synced_objs"], w_objs, headgear_objs, bp["hair_cards"],
            boot_soles, role, OUT_DIR / "song_citizen_hm08_vat.bin",
        )

    clips = bake_all_nla_actions(
        arm, bp["body"], bp["facs_synced_objs"], role,
        boot_sole_objs=boot_soles, clip_specs=spec["clips"],
    )

    bpy.ops.object.select_all(action="DESELECT")
    for obj in coll.objects:
        obj.select_set(True)

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    glb_path = OUT_DIR / f"{stem}.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(glb_path),
        export_format="GLB",
        use_selection=True,
        export_apply=False,
        export_skins=True,
        export_morph=True,
        export_morph_normal=False,
        export_animations=True,
        export_animation_mode="NLA_TRACKS",
        export_nla_strips=True,
        export_bake_animation=True,
        export_frame_step=1,
        export_optimize_animation_size=False,
        export_materials="EXPORT",
        export_image_format="JPEG",
        export_jpeg_quality=88,
    )
    kb = glb_path.stat().st_size / 1024.0
    elapsed = time.time() - t0
    print(f"  [M38-PASS3] {glb_path.name}: {kb:.1f} KB | 27j + 10 FACS + {len(clips)} clips ({elapsed:.1f}s)")
    return {
        "stem": stem,
        "name": spec["name"],
        "height_cm": spec["height_cm"],
        "somatotype": spec["somatotype"],
        "song_cut": spec["song_cut"],
        "textile_kind": spec["textile_kind"],
        "glb_kb": round(kb, 1),
        "joints": len(arm.data.bones),
        "facs_targets": len(bp["body"].data.shape_keys.key_blocks) - 1 if bp["body"].data.shape_keys else 0,
        "clips": [c[0] for c in spec["clips"]],
        "vat_stats": vat_stats,
    }


def _encode_octa_u8(nx: float, ny: float, nz: float) -> tuple[int, int]:
    denom = abs(nx) + abs(ny) + abs(nz)
    if denom < 1e-6:
        return 128, 128
    ox = nx / denom
    oy = ny / denom
    if nz < 0.0:
        old_x = ox
        ox = (1.0 - abs(oy)) * (1.0 if old_x >= 0.0 else -1.0)
        oy = (1.0 - abs(old_x)) * (1.0 if oy >= 0.0 else -1.0)
    u = max(0, min(255, int(round((ox * 0.5 + 0.5) * 255.0))))
    v = max(0, min(255, int(round((oy * 0.5 + 0.5) * 255.0))))
    return u, v


def _bake_hm08_crowd_vat_binary(
    arm: bpy.types.Object,
    body_obj: bpy.types.Object,
    facs_synced: list[bpy.types.Object],
    wardrobe_objs: list[bpy.types.Object],
    headgear_objs: list[bpy.types.Object],
    hair_cards: bpy.types.Object | None,
    boot_soles: list[bpy.types.Object],
    role: dict[str, Any],
    out_path: Path,
) -> dict[str, Any]:
    """Bakes a compact decimated anatomical HM08 Song citizen mesh + 64-frame real armature VAT (`JHVAT001`)."""
    t0 = time.time()
    vat_parts: list[tuple[bpy.types.Object, tuple[int, int, int, int]]] = [
        (body_obj, (255, 0, 0, 0)),  # R = Skin
    ]
    for o in wardrobe_objs:
        n = o.name
        if any(k in n for k in ("Outer", "Inner", "Crewneck", "Jiaoling", "Beizi", "Apron")):
            vat_parts.append((o, (0, 255, 0, 0)))       # G = Outer Song Robe
        elif any(k in n for k in ("Trousers", "Skirt", "Belt", "Sash", "Cuff", "Henglan", "Xingteng")):
            vat_parts.append((o, (0, 0, 255, 0)))       # B = Sash / Trousers / Puttees
        elif any(k in n for k in ("Boot",)):
            vat_parts.append((o, (0, 0, 0, 255)))       # A = Boots / Dark Accent
    for o in headgear_objs:
        vat_parts.append((o, (0, 0, 0, 255)))           # A = Hair bun / Song cap
    if hair_cards is not None:
        vat_parts.append((hair_cards, (0, 0, 0, 255)))

    dups: list[bpy.types.Object] = []
    for src, rgba in vat_parts:
        dup = src.copy()
        dup.data = src.data.copy()
        bpy.context.scene.collection.objects.link(dup)
        if dup.data.shape_keys is not None:
            dup.shape_key_clear()
        col_attr = dup.data.color_attributes.new(name="VATMask", type="BYTE_COLOR", domain="CORNER")
        c_lin = (rgba[0] / 255.0, rgba[1] / 255.0, rgba[2] / 255.0, rgba[3] / 255.0)
        for lp in col_attr.data:
            lp.color = c_lin
        for mod in list(dup.modifiers):
            if mod.type != "ARMATURE":
                dup.modifiers.remove(mod)
        if len(dup.data.polygons) > 400:
            ratio = max(0.045, min(0.28, 320.0 / float(len(dup.data.polygons))))
            dec = dup.modifiers.new("Decimate", "DECIMATE")
            dec.ratio = ratio
            arm_m = dup.modifiers.get("Armature")
            if arm_m:
                arm_m.show_viewport = False
            bpy.context.view_layer.objects.active = dup
            bpy.ops.object.modifier_apply(modifier="Decimate")
            if arm_m:
                arm_m.show_viewport = True
        dups.append(dup)

    bpy.ops.object.select_all(action="DESELECT")
    for d in dups:
        d.select_set(True)
    bpy.context.view_layer.objects.active = dups[0]
    bpy.ops.object.join()
    vat_obj = bpy.context.view_layer.objects.active
    vat_obj.name = "HM08_Song_VAT_Mesh"

    if len(vat_obj.data.polygons) > 1700:
        g_ratio = max(0.08, 1650.0 / float(len(vat_obj.data.polygons)))
        gdec = vat_obj.modifiers.new("GlobalDecimate", "DECIMATE")
        gdec.ratio = g_ratio
        arm_m = vat_obj.modifiers.get("Armature")
        if arm_m:
            arm_m.show_viewport = False
        bpy.context.view_layer.objects.active = vat_obj
        bpy.ops.object.modifier_apply(modifier="GlobalDecimate")
        if arm_m:
            arm_m.show_viewport = True

    bm = bmesh.new()
    bm.from_mesh(vat_obj.data)
    bmesh.ops.triangulate(bm, faces=list(bm.faces))
    bm.to_mesh(vat_obj.data)
    bm.free()
    vat_obj.data.polygons.foreach_set("use_smooth", [True] * len(vat_obj.data.polygons))

    vcount = len(vat_obj.data.vertices)
    vcols = [[0, 255, 0, 0] for _ in range(vcount)]
    ca = vat_obj.data.color_attributes.get("VATMask")
    if ca is not None:
        for poly in vat_obj.data.polygons:
            for li in poly.loop_indices:
                vi = vat_obj.data.loops[li].vertex_index
                c = ca.data[li].color
                vcols[vi] = [
                    max(0, min(255, int(round(c[0] * 255.0)))),
                    max(0, min(255, int(round(c[1] * 255.0)))),
                    max(0, min(255, int(round(c[2] * 255.0)))),
                    max(0, min(255, int(round(c[3] * 255.0)))),
                ]

    indices: list[int] = []
    for poly in vat_obj.data.polygons:
        if len(poly.vertices) == 3:
            indices.extend([poly.vertices[0], poly.vertices[1], poly.vertices[2]])

    # Evaluate 4 biomechanical clips x 32 frames = 128 silky-smooth real skeletal VAT frames!
    clip_defs = [
        ("Idle_Breathing_LookAround", 32),
        ("Walk_Personality", 32),
        ("Swagger_Strut", 32),
        ("Talk_And_Wave", 32),
    ]
    all_frame_pos: list[np.ndarray] = []
    all_frame_nrm: list[np.ndarray] = []
    depsgraph = bpy.context.evaluated_depsgraph_get()

    for cname, nframes in clip_defs:
        for fi in range(nframes):
            t_norm = fi / float(nframes)
            apply_pose_now(arm, body_obj, facs_synced, role, cname, t_norm, boot_sole_objs=boot_soles)
            depsgraph.update()
            ev_obj = vat_obj.evaluated_get(depsgraph)
            ev_mesh = ev_obj.to_mesh()
            # Convert Blender (+X right, -Y front, +Z up) -> glTF/Bevy (+X right, +Y up, +Z front)
            pos = np.empty((vcount, 3), dtype=np.float32)
            nrm = np.empty((vcount, 3), dtype=np.float32)
            for vi, v in enumerate(ev_mesh.vertices):
                pos[vi, 0] = v.co.x
                pos[vi, 1] = v.co.z
                pos[vi, 2] = -v.co.y
                nrm[vi, 0] = v.normal.x
                nrm[vi, 1] = v.normal.z
                nrm[vi, 2] = -v.normal.y
            ev_obj.to_mesh_clear()
            all_frame_pos.append(pos)
            all_frame_nrm.append(nrm)

    # Reset pose cleanly before exporting the main character GLB
    apply_pose_now(arm, body_obj, facs_synced, role, "Idle_Breathing_LookAround", 0.0, boot_sole_objs=boot_soles)
    bpy.data.objects.remove(vat_obj, do_unlink=True)

    stacked = np.stack(all_frame_pos, axis=0)  # (64, V, 3)
    bmin = stacked.min(axis=(0, 1)) - np.array([0.02, 0.02, 0.02], dtype=np.float32)
    bmax = stacked.max(axis=(0, 1)) + np.array([0.02, 0.02, 0.02], dtype=np.float32)
    span = np.maximum(bmax - bmin, 1e-4)

    out_path.parent.mkdir(parents=True, exist_ok=True)
    with out_path.open("wb") as f:
        f.write(b"JHVAT001")
        f.write(struct.pack("<III", vcount, len(indices), len(all_frame_pos)))
        f.write(struct.pack("<ffffff", float(bmin[0]), float(bmin[1]), float(bmin[2]), float(bmax[0]), float(bmax[1]), float(bmax[2])))
        f.write(all_frame_pos[0].astype("<f4").tobytes())
        f.write(all_frame_nrm[0].astype("<f4").tobytes())
        f.write(bytes([c for rgba in vcols for c in rgba]))
        f.write(np.array(indices, dtype="<u4").tobytes())
        for fi in range(len(all_frame_pos)):
            q = np.clip(((all_frame_pos[fi] - bmin) / span) * 65535.0, 0.0, 65535.0).round().astype("<u2")
            f.write(q.tobytes())
            oct_buf = bytearray(vcount * 2)
            fn = all_frame_nrm[fi]
            for vi in range(vcount):
                u, v_o = _encode_octa_u8(float(fn[vi, 0]), float(fn[vi, 1]), float(fn[vi, 2]))
                oct_buf[vi * 2] = u
                oct_buf[vi * 2 + 1] = v_o
            f.write(oct_buf)

    kb = out_path.stat().st_size / 1024.0
    print(f"  [M38-VAT-P3] {out_path.name}: {kb:.1f} KB | {vcount} verts | {len(indices)//3} tris | {len(all_frame_pos)} C2 frames ({time.time()-t0:.1f}s)")
    return {
        "file": out_path.name,
        "kb": round(kb, 1),
        "verts": vcount,
        "tris": len(indices) // 3,
        "frames": len(all_frame_pos),
    }


def main() -> None:
    print("=================================================================")
    print("  M38 PASS 3: HISTORICAL NORTHERN SONG HM08 CAST + WOVEN TEXTILES")
    print("=================================================================")
    t_all = time.time()
    manifest: list[dict[str, Any]] = []
    for idx, spec in enumerate(SONG_CHARACTER_SPECS):
        info = _build_and_export_character(spec, also_bake_vat=(idx == 0))
        manifest.append(info)

    man_path = OUT_DIR / "m38_characters_manifest.json"
    man_path.write_text(json.dumps(manifest, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"ALL {len(manifest)} PASS-3 HISTORICAL SONG CHARACTERS + HM08 VAT BAKED in {time.time() - t_all:.1f}s!")


if __name__ == "__main__":
    main()
