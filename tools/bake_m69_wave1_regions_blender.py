#!/usr/bin/env python3
"""
M69 Parallel Blender 5.3.0 Wave-1 Continent Region Signature GLB Bakery for 行者江湖 (Jianghu).

Bakes 6 iconic weathered PBR hero monuments/vessels/creatures for Expansion Wave 1 (R14-R16):
  1. m69_leifeng_pagoda.glb    — R14 Lin'an West Lake: 5-tier octagonal brick-and-eave Leifeng Pagoda (`雷峰夕照`)
  2. m69_westlake_huafang.glb  — R14 Lin'an West Lake: Painted Song gilded pleasure barge (`西湖画舫`)
  3. m69_santan_lantern.glb    — R14 Lin'an West Lake: Sculpted Three-Pools Moon Stone Lantern (`三潭印月`)
  4. m69_jiaozi_bureau_hall.glb — R15 Chengdu Brocade City: Northern Song `益州交子务` Exchange Hall w/ gilded plaque
  5. m69_mogao_cliff_grotto.glb — R16 Dunhuang Oasis: Tiered `莫高窟九层楼` timber cliff shrine in red Gansu sandstone
  6. m69_silkroad_camel.glb    — R16 Dunhuang Oasis: Sculpted Silk Road Bactrian pack camel carrying Shu silk bales

Uses 6 parallel Blender 5.3.0 workers on E:, 512px Q92 JPEG weathered PBR albedo + 256px lossless PNG
Scharr OpenGL normals, gilded Chinese 行楷 calligraphy plaques, --python-exit-code 1, and strict
mtime/TANGENT/y_min=0.0 auditing.
"""

from __future__ import annotations

import concurrent.futures
import json
import math
import struct
import subprocess
import sys
import time
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
MODELS_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m69_wave1"
BLENDER_EXE = Path(r"E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe")
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m69_tex_cache")
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m69_wave1_manifest.json"

MAX_BYTES_PER_GLB = 1_900 * 1024
MAX_TRIS_PER_GLB = 26_000

ASSET_SPECS: list[tuple[str, Path]] = [
    ("m69_leifeng_pagoda", MODELS_DIR / "m69_leifeng_pagoda.glb"),
    ("m69_westlake_huafang", MODELS_DIR / "m69_westlake_huafang.glb"),
    ("m69_santan_lantern", MODELS_DIR / "m69_santan_lantern.glb"),
    ("m69_jiaozi_bureau_hall", MODELS_DIR / "m69_jiaozi_bureau_hall.glb"),
    ("m69_mogao_cliff_grotto", MODELS_DIR / "m69_mogao_cliff_grotto.glb"),
    ("m69_silkroad_camel", MODELS_DIR / "m69_silkroad_camel.glb"),
]


def generate_wave1_pbr_kit() -> None:
    """Pre-bakes 512x512 weathered Wave-1 Song PBR albedo + 256x256 Scharr normal maps + plaques."""
    import numpy as np
    from PIL import Image, ImageDraw, ImageFont

    TEX_CACHE_DIR.mkdir(parents=True, exist_ok=True)
    sz = 512

    def fft_noise(k_min: float, k_max: float, beta: float, seed: int, ax: float = 1.0, ay: float = 1.0) -> np.ndarray:
        rng = np.random.default_rng(seed)
        spec = np.fft.rfft2(rng.standard_normal((sz, sz)).astype(np.float32))
        ky = np.fft.fftfreq(sz, d=1.0 / sz).astype(np.float32)[:, None]
        kx = np.fft.rfftfreq(sz, d=1.0 / sz).astype(np.float32)[None, :]
        rad = np.sqrt((kx * ax) ** 2 + (ky * ay) ** 2)
        lp = np.exp(-0.5 * (rad / max(k_max, 1.0)) ** 4)
        hp = 1.0 - np.exp(-0.5 * (rad / max(k_min, 0.5)) ** 4)
        filt = (lp * hp * np.power(np.maximum(rad, 1.0), -0.5 * beta)).astype(np.float32)
        filt[0, 0] = 0.0
        f = np.fft.irfft2(spec * filt, s=(sz, sz)).astype(np.float32)
        p02, p98 = np.percentile(f, [2.0, 98.0])
        return np.clip((f - p02) / max(float(p98 - p02), 1e-6), 0.0, 1.0)

    def scharr_normal_u8(h: np.ndarray, strength: float) -> np.ndarray:
        p = np.pad(h, 1, mode="wrap")
        gx = (3 * (p[:-2, 2:] - p[:-2, :-2]) + 10 * (p[1:-1, 2:] - p[1:-1, :-2]) + 3 * (p[2:, 2:] - p[2:, :-2])) / 32.0
        gy = (3 * (p[2:, :-2] - p[:-2, :-2]) + 10 * (p[2:, 1:-1] - p[:-2, 1:-1]) + 3 * (p[2:, 2:] - p[:-2, 2:])) / 32.0
        nx, ny, nz = -gx * strength, gy * strength, np.ones_like(h, dtype=np.float32)
        inv = 1.0 / np.sqrt(nx * nx + ny * ny + nz * nz + 1e-8)
        rgb = np.stack([nx * inv * 0.5 + 0.5, ny * inv * 0.5 + 0.5, nz * inv * 0.5 + 0.5], axis=-1)
        return np.clip(rgb * 255.0 + 0.5, 0, 255).astype(np.uint8)

    def save_pair(name: str, rgb01: np.ndarray, height01: np.ndarray, norm_str: float) -> None:
        rgb_u8 = np.clip(rgb01 * 255.0 + 0.5, 0, 255).astype(np.uint8)
        h_ds = np.asarray(
            Image.fromarray(np.clip(height01 * 255.0 + 0.5, 0, 255).astype(np.uint8), "L").resize((256, 256), Image.Resampling.BILINEAR),
            dtype=np.float32,
        ) / 255.0
        norm_u8 = scharr_normal_u8(h_ds, norm_str * 0.72)
        Image.fromarray(rgb_u8, "RGB").save(TEX_CACHE_DIR / f"{name}_diff.jpg", format="JPEG", quality=92, subsampling=0, optimize=True)
        Image.fromarray(norm_u8, "RGB").save(TEX_CACHE_DIR / f"{name}_norm.png", format="PNG", optimize=True)

    y = np.linspace(0.0, 1.0, sz, endpoint=False, dtype=np.float32)[:, None]
    x = np.linspace(0.0, 1.0, sz, endpoint=False, dtype=np.float32)[None, :]

    # 1. Terracotta-Ochre Pagoda Brick (`雷峰塔赤褐古砖`)
    macro = fft_noise(1.5, 16.0, 1.2, 6901)
    fine = fft_noise(18.0, 110.0, 0.7, 6902)
    rows_b, cols_b = 20, 8
    ry = (y * rows_b) % 1.0
    stagger = (np.floor(y * rows_b) % 2) * 0.5
    rx = (x * cols_b + stagger) % 1.0
    mortar = np.maximum((ry < 0.08).astype(np.float32), (rx < 0.05).astype(np.float32))
    rgb = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb[..., 0] = 0.44 + 0.14 * macro - 0.06 * fine
    rgb[..., 1] = 0.25 + 0.09 * macro - 0.04 * fine
    rgb[..., 2] = 0.16 + 0.06 * macro - 0.03 * fine
    rgb = rgb * (1.0 - 0.42 * mortar[..., None]) + np.array([0.38, 0.35, 0.30], dtype=np.float32) * (0.42 * mortar[..., None])
    save_pair("leifeng_brick", np.clip(rgb, 0.04, 0.92), np.clip(0.65 * (1.0 - mortar) + 0.25 * fine + 0.10 * macro, 0, 1), 3.6)

    # 2. Song Slate Roof Tile (`黛青筒瓦`)
    m2 = fft_noise(2.0, 18.0, 1.1, 6903)
    f2 = fft_noise(20.0, 110.0, 0.7, 6904)
    flute = 0.5 + 0.5 * np.cos(x * 2.0 * math.pi * 16.0)
    lap = ((y * 14.0) % 1.0)
    tile_h = np.clip(0.55 * flute + 0.28 * lap + 0.17 * f2, 0.0, 1.0)
    rgb2 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb2[..., 0] = 0.18 + 0.08 * m2 + 0.06 * flute
    rgb2[..., 1] = 0.20 + 0.09 * m2 + 0.06 * flute
    rgb2[..., 2] = 0.23 + 0.09 * m2 + 0.07 * flute
    save_pair("song_slate_tile", np.clip(rgb2, 0.04, 0.90), tile_h, 4.2)

    # 3. Aged Vermilion Timber & Lacquer (`朱漆楠木`)
    wood = fft_noise(2.0, 48.0, 1.2, 6905, ax=0.25, ay=2.2)
    grain = fft_noise(16.0, 120.0, 0.8, 6906, ax=0.2, ay=3.0)
    rgb3 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb3[..., 0] = 0.48 + 0.14 * wood - 0.06 * grain
    rgb3[..., 1] = 0.14 + 0.06 * wood - 0.03 * grain
    rgb3[..., 2] = 0.10 + 0.04 * wood - 0.02 * grain
    save_pair("song_vermilion_wood", np.clip(rgb3, 0.04, 0.92), np.clip(0.55 * wood + 0.45 * grain, 0, 1), 2.8)

    # 4. Mossy West Lake Granite (`湖石青花岗`)
    m4 = fft_noise(2.0, 20.0, 1.3, 6907)
    f4 = fft_noise(16.0, 120.0, 0.8, 6908)
    moss = np.clip((m4 - 0.58) * 3.0, 0.0, 1.0)
    rgb4 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb4[..., 0] = 0.46 + 0.14 * m4 - 0.08 * f4 - 0.18 * moss
    rgb4[..., 1] = 0.47 + 0.14 * m4 - 0.07 * f4 + 0.02 * moss
    rgb4[..., 2] = 0.44 + 0.12 * m4 - 0.07 * f4 - 0.16 * moss
    save_pair("westlake_stone", np.clip(rgb4, 0.05, 0.92), np.clip(0.50 * m4 + 0.50 * f4, 0, 1), 3.8)

    # 5. Dunhuang Layered Red-Ochre Gansu Sandstone (`鸣沙赤壁岩`)
    strata = 0.5 + 0.5 * np.sin(y * 2.0 * math.pi * 11.0 + 1.8 * fft_noise(1.5, 10.0, 1.3, 6909))
    f5 = fft_noise(14.0, 110.0, 0.8, 6910, ax=0.5, ay=1.8)
    rgb5 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb5[..., 0] = 0.62 + 0.16 * strata - 0.08 * f5
    rgb5[..., 1] = 0.42 + 0.14 * strata - 0.07 * f5
    rgb5[..., 2] = 0.24 + 0.09 * strata - 0.05 * f5
    save_pair("mogao_sandstone", np.clip(rgb5, 0.06, 0.94), np.clip(0.55 * strata + 0.45 * f5, 0, 1), 4.0)

    # 6. Patinated Gilt Bronze (`鎏金古铜`)
    m6 = fft_noise(2.0, 22.0, 1.1, 6911)
    f6 = fft_noise(20.0, 110.0, 0.7, 6912)
    rgb6 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb6[..., 0] = 0.76 + 0.12 * m6 - 0.06 * f6
    rgb6[..., 1] = 0.58 + 0.10 * m6 - 0.05 * f6
    rgb6[..., 2] = 0.22 + 0.08 * m6 - 0.04 * f6
    save_pair("patinated_gilt", np.clip(rgb6, 0.05, 0.96), np.clip(0.5 * m6 + 0.5 * f6, 0, 1), 2.0)

    # 7. Weathered Whitewash Plaster (`川西白墙灰泥`)
    m7 = fft_noise(1.5, 14.0, 1.3, 6913)
    f7 = fft_noise(18.0, 110.0, 0.7, 6914)
    rgb7 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb7[..., 0] = 0.72 + 0.10 * m7 - 0.08 * f7
    rgb7[..., 1] = 0.69 + 0.09 * m7 - 0.08 * f7
    rgb7[..., 2] = 0.62 + 0.08 * m7 - 0.07 * f7
    save_pair("shu_plaster", np.clip(rgb7, 0.08, 0.92), np.clip(0.45 * m7 + 0.55 * f7, 0, 1), 2.5)

    # 8. Bactrian Camel Wool Coat (`胡驼毛裘`) + Silk Bale Brocade (`蜀锦丝包`)
    m8 = fft_noise(2.0, 24.0, 1.1, 6915)
    f8 = fft_noise(22.0, 120.0, 0.7, 6916)
    rgb8 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb8[..., 0] = 0.56 + 0.14 * m8 - 0.08 * f8
    rgb8[..., 1] = 0.42 + 0.12 * m8 - 0.07 * f8
    rgb8[..., 2] = 0.27 + 0.09 * m8 - 0.05 * f8
    save_pair("camel_wool", np.clip(rgb8, 0.05, 0.92), np.clip(0.4 * m8 + 0.6 * f8, 0, 1), 3.4)

    stripe = 0.5 + 0.5 * np.sin(y * 2.0 * math.pi * 8.0)
    rgb9 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb9[..., 0] = 0.58 * stripe + 0.18 * (1.0 - stripe) + 0.08 * f8
    rgb9[..., 1] = 0.22 * stripe + 0.34 * (1.0 - stripe) + 0.06 * f8
    rgb9[..., 2] = 0.16 * stripe + 0.48 * (1.0 - stripe) + 0.06 * f8
    save_pair("shu_silk_bale", np.clip(rgb9, 0.05, 0.94), np.clip(0.5 * stripe + 0.5 * f8, 0, 1), 2.4)

    # 9. Authentic Gilded Chinese Calligraphy Plaques (`雷峰夕照`, `益州交子务`, `莫高禅窟`)
    font_path = None
    for cand in (
        Path(r"C:\Windows\Fonts\STXINGKA.TTF"),
        Path(r"C:\Windows\Fonts\STKAITI.TTF"),
        Path(r"C:\Windows\Fonts\simkai.ttf"),
        Path(r"C:\Windows\Fonts\msyhbd.ttc"),
    ):
        if cand.is_file():
            font_path = str(cand)
            break

    for pname, text in (
        ("plaque_leifeng", "雷峰夕照"),
        ("plaque_jiaozi", "益州交子务"),
        ("plaque_mogao", "莫高禅窟"),
    ):
        pw, ph = 512, 224
        im = Image.new("RGB", (pw, ph), (26, 17, 14))
        draw = ImageDraw.Draw(im)
        draw.rectangle([8, 8, pw - 9, ph - 9], outline=(198, 156, 68), width=5)
        draw.rectangle([18, 18, pw - 19, ph - 19], outline=(146, 112, 44), width=2)
        fsize = 82 if len(text) <= 4 else 68
        font = ImageFont.truetype(font_path, fsize) if font_path else ImageFont.load_default()
        bb = draw.textbbox((0, 0), text, font=font)
        tw, th = bb[2] - bb[0], bb[3] - bb[1]
        tx = (pw - tw) // 2 - bb[0]
        ty = (ph - th) // 2 - bb[1]
        draw.text((tx + 2, ty + 2), text, fill=(72, 46, 14), font=font)
        draw.text((tx, ty), text, fill=(232, 188, 84), font=font)
        im.save(TEX_CACHE_DIR / f"{pname}_diff.jpg", format="JPEG", quality=94, subsampling=0)


def audit_glb(path: Path) -> dict:
    raw = path.read_bytes()
    size = len(raw)
    if size > MAX_BYTES_PER_GLB:
        raise RuntimeError(f"{path.name}: {size} B > {MAX_BYTES_PER_GLB} B limit")
    magic, _ver, _tot = struct.unpack_from("<III", raw, 0)
    if magic != 0x46546C67:
        raise RuntimeError(f"{path.name}: invalid GLB magic")
    jlen, _jtype = struct.unpack_from("<II", raw, 12)
    gltf = json.loads(raw[20 : 20 + jlen].decode("utf-8"))
    tris = 0
    ymin, ymax = 1e9, -1e9
    has_tan = False
    for mesh in gltf.get("meshes", []):
        for prim in mesh.get("primitives", []):
            attrs = prim.get("attributes", {})
            if "TANGENT" in attrs:
                has_tan = True
            if "indices" in prim:
                tris += gltf["accessors"][prim["indices"]]["count"] // 3
            pos_acc = gltf["accessors"][attrs["POSITION"]]
            ymin = min(ymin, pos_acc["min"][1])
            ymax = max(ymax, pos_acc["max"][1])
    if not has_tan:
        raise RuntimeError(f"{path.name}: missing TANGENT attribute")
    if abs(ymin) > 0.08:
        raise RuntimeError(f"{path.name}: base y_min={ymin:.3f} not grounded near 0.0")
    if tris > MAX_TRIS_PER_GLB:
        raise RuntimeError(f"{path.name}: {tris} tris > {MAX_TRIS_PER_GLB}")
    return {
        "file": str(path.relative_to(REPO_ROOT)).replace("\\", "/"),
        "size_kib": round(size / 1024.0, 1),
        "triangles": tris,
        "packed_images": len(gltf.get("images", [])),
        "bounds_y": [round(ymin, 3), round(ymax, 3)],
    }


def run_worker(asset_key: str, out_glb: Path) -> None:
    import bmesh
    import bpy
    from mathutils import Matrix, Vector

    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene

    img_cache: dict[str, bpy.types.Image] = {}

    def load_img(fname: str, colorspace: str = "sRGB") -> bpy.types.Image:
        if fname not in img_cache:
            im = bpy.data.images.load(str(TEX_CACHE_DIR / fname))
            im.colorspace_settings.name = colorspace
            im.pack()
            img_cache[fname] = im
        return img_cache[fname]

    def make_mat(
        name: str,
        tex_key: str | None,
        rough: float = 0.72,
        metallic: float = 0.02,
        tint: tuple[float, float, float] = (1.0, 1.0, 1.0),
        norm_str: float = 0.9,
        emit_color: tuple[float, float, float] | None = None,
        emit_strength: float = 0.0,
        double_sided: bool = False,
    ) -> bpy.types.Material:
        mat = bpy.data.materials.new(name=name)
        mat.use_nodes = True
        mat.use_backface_culling = not double_sided
        nt = mat.node_tree
        bsdf = nt.nodes.get("Principled BSDF")
        bsdf.inputs["Roughness"].default_value = rough
        bsdf.inputs["Metallic"].default_value = metallic
        if tex_key is not None:
            diff = nt.nodes.new("ShaderNodeTexImage")
            diff.image = load_img(f"{tex_key}_diff.jpg", "sRGB")
            if tint != (1.0, 1.0, 1.0):
                mix = nt.nodes.new("ShaderNodeMix")
                mix.data_type = "RGBA"
                mix.blend_type = "MULTIPLY"
                mix.inputs["Factor"].default_value = 1.0
                mix.inputs[7].default_value = (tint[0], tint[1], tint[2], 1.0)
                nt.links.new(diff.outputs["Color"], mix.inputs[6])
                nt.links.new(mix.outputs[2], bsdf.inputs["Base Color"])
            else:
                nt.links.new(diff.outputs["Color"], bsdf.inputs["Base Color"])
            norm_path = TEX_CACHE_DIR / f"{tex_key}_norm.png"
            if norm_path.is_file():
                ntex = nt.nodes.new("ShaderNodeTexImage")
                ntex.image = load_img(f"{tex_key}_norm.png", "Non-Color")
                nmap = nt.nodes.new("ShaderNodeNormalMap")
                nmap.inputs["Strength"].default_value = norm_str
                nt.links.new(ntex.outputs["Color"], nmap.inputs["Color"])
                nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])
        else:
            bsdf.inputs["Base Color"].default_value = (tint[0], tint[1], tint[2], 1.0)
        if emit_color is not None and emit_strength > 0.0:
            bsdf.inputs["Emission Color"].default_value = (emit_color[0], emit_color[1], emit_color[2], 1.0)
            bsdf.inputs["Emission Strength"].default_value = emit_strength
        return mat

    def bm_box(bm, dims, center, rot=(0.0, 0.0, 0.0), mi=0):
        mat = Matrix.Translation(center) @ Matrix.Rotation(rot[2], 4, "Z") @ Matrix.Rotation(rot[1], 4, "Y") @ Matrix.Rotation(rot[0], 4, "X") @ Matrix.Diagonal((dims[0], dims[1], dims[2], 1.0))
        res = bmesh.ops.create_cube(bm, size=1.0, matrix=mat)
        for v in res["verts"]:
            for f in v.link_faces:
                f.material_index = mi

    def bm_cyl(bm, r1, r2, depth, center, segs=12, rot=(0.0, 0.0, 0.0), mi=0):
        mat = Matrix.Translation(center) @ Matrix.Rotation(rot[2], 4, "Z") @ Matrix.Rotation(rot[1], 4, "Y") @ Matrix.Rotation(rot[0], 4, "X")
        res = bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=segs, radius1=r1, radius2=r2, depth=depth, matrix=mat)
        for v in res["verts"]:
            for f in v.link_faces:
                f.material_index = mi
                f.smooth = True

    def bm_sphere(bm, rad, scale, center, segs=12, rings=8, mi=0):
        mat = Matrix.Translation(center) @ Matrix.Diagonal((scale[0], scale[1], scale[2], 1.0))
        res = bmesh.ops.create_uvsphere(bm, u_segments=segs, v_segments=rings, radius=rad, matrix=mat)
        for v in res["verts"]:
            for f in v.link_faces:
                f.material_index = mi
                f.smooth = True

    def bm_curved_eave_roof(bm, w, d, z_base, rise, flare=0.45, cx=0.0, cy=0.0, mi=1):
        nu, nv = 12, 8
        verts = []
        for iv in range(nv + 1):
            fv = iv / float(nv)
            row = []
            for iu in range(nu + 1):
                fu = (iu / float(nu)) * 2.0 - 1.0
                # Song concave sweep + corner upturn (`飞檐反宇`)
                rad_y = abs(fv * 2.0 - 1.0)
                sag = (1.0 - rad_y) ** 1.35
                corner_lift = 0.22 * (fu * fu) * (rad_y * rad_y)
                px = cx + fu * (w * 0.5 + flare * rad_y)
                py = cy + (fv * 2.0 - 1.0) * (d * 0.5 + flare * 0.6 * rad_y)
                pz = z_base + rise * sag + corner_lift
                row.append(bm.verts.new((px, py, pz)))
            verts.append(row)
        for iv in range(nv):
            for iu in range(nu):
                f = bm.faces.new((verts[iv][iu], verts[iv][iu + 1], verts[iv + 1][iu + 1], verts[iv + 1][iu]))
                f.material_index = mi
                f.smooth = True

    def bm_plaque_face(bm, cx, cy, cz, w, h, mi_plaque):
        """Front-facing (-Y facing south in Blender -> +Z in glTF) plaque quad with exact [0..1] UVs."""
        uv_layer = bm.loops.layers.uv.verify()
        v0 = bm.verts.new((cx - w * 0.5, cy, cz - h * 0.5))
        v1 = bm.verts.new((cx + w * 0.5, cy, cz - h * 0.5))
        v2 = bm.verts.new((cx + w * 0.5, cy, cz + h * 0.5))
        v3 = bm.verts.new((cx - w * 0.5, cy, cz + h * 0.5))
        f = bm.faces.new((v0, v1, v2, v3))
        f.material_index = mi_plaque
        for loop, uv in zip(f.loops, ((0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0))):
            loop[uv_layer].uv = uv

    def assign_box_uvs(bm, scale=0.45, skip_mi: set[int] | None = None):
        uv_layer = bm.loops.layers.uv.verify()
        skip_mi = skip_mi or set()
        for f in bm.faces:
            if f.material_index in skip_mi:
                continue
            n = f.normal
            ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
            for l in f.loops:
                co = l.vert.co
                if az >= ax and az >= ay:
                    u, v = co.x * scale, co.y * scale
                elif ax >= ay:
                    u, v = co.y * scale, co.z * scale
                else:
                    u, v = co.x * scale, co.z * scale
                l[uv_layer].uv = (u, v)

    def finalize_and_export(bm, mats, name: str, uv_scale=0.42, skip_uv_mi: set[int] | None = None):
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        # Ground strictly at z_min = 0.0 (which becomes y_min = 0.0 after glTF Y-up export!)
        zmin = min(v.co.z for v in bm.verts)
        if abs(zmin) > 1e-5:
            for v in bm.verts:
                v.co.z -= zmin
        assign_box_uvs(bm, uv_scale, skip_mi=skip_uv_mi)
        bmesh.ops.triangulate(bm, faces=bm.faces[:])
        mesh = bpy.data.meshes.new(name)
        bm.to_mesh(mesh)
        bm.free()
        for m in mats:
            mesh.materials.append(m)
        obj = bpy.data.objects.new(name, mesh)
        scene.collection.objects.link(obj)
        out_glb.parent.mkdir(parents=True, exist_ok=True)
        bpy.ops.export_scene.gltf(
            filepath=str(out_glb),
            export_format="GLB",
            export_yup=True,
            export_apply=True,
            export_texcoords=True,
            export_normals=True,
            export_tangents=True,
            export_materials="EXPORT",
            export_image_format="AUTO",
        )

    bm = bmesh.new()

    if asset_key == "m69_leifeng_pagoda":
        m_brick = make_mat("LeifengBrick", "leifeng_brick", rough=0.80)
        m_tile = make_mat("LeifengTile", "song_slate_tile", rough=0.68, double_sided=True)
        m_wood = make_mat("LeifengWood", "song_vermilion_wood", rough=0.62)
        m_stone = make_mat("LeifengPlinth", "westlake_stone", rough=0.84)
        m_gilt = make_mat("LeifengSpire", "patinated_gilt", rough=0.34, metallic=0.85)
        m_plaque = make_mat("LeifengPlaque", "plaque_leifeng", rough=0.45, norm_str=0.0)
        mats = [m_brick, m_tile, m_wood, m_stone, m_gilt, m_plaque]

        # Stone octagonal Xumizuo plinth (`须弥座`)
        bm_cyl(bm, 5.4, 5.0, 1.4, (0, 0, 0.7), segs=8, mi=3)
        bm_cyl(bm, 4.9, 4.7, 0.5, (0, 0, 1.65), segs=8, mi=3)
        # 5 tapering octagonal Song pagoda storeys (`雷峰塔五层八角飞檐`)
        z = 1.9
        for tier in range(5):
            r = 4.1 - tier * 0.44
            h = 2.65 - tier * 0.16
            # Octagonal brick core + timber balcony railings
            bm_cyl(bm, r, r * 0.96, h, (0, 0, z + h * 0.5), segs=8, mi=0)
            # 8 vermilion corner columns around balcony
            for k in range(8):
                ang = k * (2.0 * math.pi / 8.0) + math.pi / 8.0
                cx, cy = math.cos(ang) * (r + 0.35), math.sin(ang) * (r + 0.35)
                bm_cyl(bm, 0.14, 0.14, h * 0.92, (cx, cy, z + h * 0.46), segs=8, mi=2)
            # Sweeping octagonal eaves (`八角飞檐`)
            bm_cyl(bm, r + 1.55, r * 0.92, 0.72, (0, 0, z + h + 0.30), segs=8, mi=1)
            bm_cyl(bm, r + 1.65, r + 1.48, 0.14, (0, 0, z + h - 0.04), segs=8, mi=2)
            z += h + 0.55
        # Octagonal crowning spire roof & gilded bronze lotus finial (`鎏金塔刹`)
        bm_cyl(bm, 2.5, 0.25, 2.2, (0, 0, z + 1.1), segs=8, mi=1)
        bm_cyl(bm, 0.22, 0.08, 2.4, (0, 0, z + 3.1), segs=10, mi=4)
        bm_sphere(bm, 0.36, (1.0, 1.0, 1.15), (0, 0, z + 2.55), segs=12, rings=8, mi=4)
        # South-facing gilded `雷峰夕照` plaque above ground arch
        bm_box(bm, (2.25, 0.16, 0.98), (0.0, -4.35, 3.85), mi=2)
        bm_plaque_face(bm, 0.0, -4.44, 3.85, 2.10, 0.88, 5)
        finalize_and_export(bm, mats, "LeifengPagoda", uv_scale=0.35, skip_uv_mi={5})

    elif asset_key == "m69_westlake_huafang":
        m_wood = make_mat("HuafangHull", "song_vermilion_wood", rough=0.52)
        m_dark = make_mat("HuafangTimber", "leifeng_brick", rough=0.70, tint=(0.40, 0.31, 0.24))
        m_tile = make_mat("HuafangRoof", "song_slate_tile", rough=0.62, double_sided=True)
        m_gilt = make_mat("HuafangGilt", "patinated_gilt", rough=0.32, metallic=0.84)
        m_silk = make_mat("HuafangSilk", None, rough=0.58, tint=(0.96, 0.84, 0.62), emit_color=(1.0, 0.76, 0.38), emit_strength=0.32)
        m_lantern = make_mat("HuafangLantern", None, rough=0.40, tint=(1.0, 0.86, 0.56), emit_color=(1.0, 0.72, 0.30), emit_strength=0.95)
        mats = [m_dark, m_wood, m_tile, m_gilt, m_silk, m_lantern]

        # Graceful flat-bottomed Northern Song West Lake pleasure barge hull (`西湖画舫`, 11.4m x 3.2m)
        # Bottom keel sits flush at z=0.0..0.92 so floating at y=water_y - 0.32 embeds hull cleanly into lake!
        bm_box(bm, (2.95, 8.8, 0.90), (0, 0, 0.45), mi=0)
        # Sleek tapered upturned bow (+Y) and stern (-Y) wooden prows
        bm_box(bm, (2.35, 1.45, 0.74), (0, 4.95, 0.58), mi=0)
        bm_box(bm, (1.55, 1.05, 0.62), (0, 5.95, 0.90), mi=1)
        bm_box(bm, (2.35, 1.45, 0.74), (0, -4.95, 0.58), mi=0)
        bm_box(bm, (1.55, 1.05, 0.62), (0, -5.95, 0.90), mi=1)
        # Carved crimson deckhouse balustrades & gilded handrails
        for sx in (-1.38, 1.38):
            bm_box(bm, (0.14, 8.6, 0.46), (sx, 0, 1.13), mi=1)
            bm_box(bm, (0.18, 8.7, 0.08), (sx, 0, 1.39), mi=3)
            for sy in (-3.2, -1.1, 1.1, 3.2):
                bm_cyl(bm, 0.085, 0.082, 2.15, (sx, sy, 2.00), segs=8, mi=1)
        # Sculpted two-tier tea-salon cabin: dark crimson wainscot + softly glowing silk windows + carved mullions!
        bm_box(bm, (2.35, 5.2, 0.78), (0, -0.1, 1.30), mi=1)
        bm_box(bm, (2.15, 4.95, 1.12), (0, -0.1, 2.24), mi=4)
        for sy in (-2.55, -1.70, -0.85, 0.0, 0.85, 1.70, 2.35):
            for sx in (-1.12, 1.12):
                bm_box(bm, (0.12, 0.11, 1.35), (sx, sy, 2.24), mi=1)
        for sx in (-1.13, 1.13):
            bm_box(bm, (0.09, 5.05, 0.09), (sx, -0.1, 2.25), mi=1)
            bm_box(bm, (0.12, 5.15, 0.12), (sx, -0.1, 2.82), mi=1)
        # Curved upturned Jiangnan pleasure-boat tile roof + golden dragon-ridge bar
        bm_curved_eave_roof(bm, 3.25, 6.9, 2.96, 1.15, flare=0.44, cx=0.0, cy=-0.1, mi=2)
        bm_box(bm, (0.18, 6.2, 0.20), (0, -0.1, 4.18), mi=3)
        for sy in (-3.5, 3.3):
            bm_sphere(bm, 0.20, (1.0, 1.2, 1.0), (0, sy, 4.24), segs=10, rings=8, mi=3)
        for sx in (-1.40, 1.40):
            for sy in (-2.6, 2.4):
                bm_cyl(bm, 0.14, 0.13, 0.34, (sx, sy, 2.72), segs=8, mi=5)
                bm_cyl(bm, 0.16, 0.16, 0.06, (sx, sy, 2.91), segs=8, mi=3)
        finalize_and_export(bm, mats, "WestLakeHuafang", uv_scale=0.55)

    elif asset_key == "m69_santan_lantern":
        m_stone = make_mat("SantanGranite", "westlake_stone", rough=0.82)
        m_glow = make_mat("SantanMoonGlow", None, rough=0.35, tint=(1.0, 0.88, 0.62), emit_color=(1.0, 0.78, 0.42), emit_strength=1.5)
        mats = [m_stone, m_glow]

        # Iconic `三潭印月` stone lake-pagoda rising cleanly from water (total height ~4.4m)
        bm_cyl(bm, 1.25, 0.95, 0.95, (0, 0, 0.48), segs=12, mi=0)
        bm_cyl(bm, 0.72, 0.58, 1.15, (0, 0, 1.50), segs=10, mi=0)
        # Hollow spherical lantern chamber with glowing interior candle core & 5 circular moon ports
        bm_sphere(bm, 0.72, (1.0, 1.0, 0.92), (0, 0, 2.48), segs=14, rings=10, mi=0)
        for k in range(5):
            ang = k * (2.0 * math.pi / 5.0)
            bm_sphere(bm, 0.22, (1.0, 1.0, 1.0), (math.cos(ang) * 0.60, math.sin(ang) * 0.60, 2.48), segs=10, rings=8, mi=1)
        # Flared lotus stone cap & gourd spire finial (`宝葫芦刹`)
        bm_cyl(bm, 1.12, 0.36, 0.52, (0, 0, 3.22), segs=12, mi=0)
        bm_sphere(bm, 0.28, (1.0, 1.0, 1.2), (0, 0, 3.72), segs=10, rings=8, mi=0)
        bm_sphere(bm, 0.16, (1.0, 1.0, 1.5), (0, 0, 4.18), segs=10, rings=8, mi=0)
        finalize_and_export(bm, mats, "SantanMoonLantern", uv_scale=0.65)

    elif asset_key == "m69_jiaozi_bureau_hall":
        m_plaster = make_mat("JiaoziPlaster", "shu_plaster", rough=0.80)
        m_wood = make_mat("JiaoziTimber", "song_vermilion_wood", rough=0.58)
        m_tile = make_mat("JiaoziRoof", "song_slate_tile", rough=0.66, double_sided=True)
        m_stone = make_mat("JiaoziPlinth", "westlake_stone", rough=0.82)
        m_gilt = make_mat("JiaoziGilt", "patinated_gilt", rough=0.35, metallic=0.84)
        m_plaque = make_mat("JiaoziPlaque", "plaque_jiaozi", rough=0.45, norm_str=0.0)
        mats = [m_plaster, m_wood, m_tile, m_stone, m_gilt, m_plaque]

        # Official Song `益州交子务` (World's First Paper-Money Bank, 1024 CE) Double-Eave Hall!
        bm_box(bm, (13.6, 9.2, 0.95), (0, 0, 0.48), mi=3)
        bm_box(bm, (4.4, 1.6, 0.55), (0, -5.0, 0.28), mi=3) # Front steps
        # Ground & upper hall whitewashed Sichuan plaster core
        bm_box(bm, (11.2, 7.2, 3.8), (0, 0, 2.85), mi=0)
        bm_box(bm, (8.6, 5.4, 2.7), (0, 0, 6.45), mi=0)
        # Authentic Song carved vermilion double entrance doors (2.55m x 2.10m, 1.48x human height!)
        # + flanking carved transom lattice windows (`棱花格扇`) breaking up front facade cleanly
        bm_box(bm, (2.35, 0.22, 2.72), (0, -3.62, 2.31), mi=1)
        bm_box(bm, (0.14, 0.28, 2.55), (0, -3.65, 2.25), mi=4)  # Gilded center door stile
        for sx in (-0.52, 0.52):
            bm_sphere(bm, 0.10, (1.0, 0.6, 1.0), (sx, -3.75, 2.15), segs=8, rings=6, mi=4)
        for wx in (-3.6, 3.6):
            bm_box(bm, (2.15, 0.18, 1.65), (wx, -3.64, 2.65), mi=1)
            for bx in (-0.65, 0.0, 0.65):
                bm_box(bm, (0.08, 0.22, 1.55), (wx + bx, -3.66, 2.65), mi=4)
        for ux in (-2.4, 0.0, 2.4):
            bm_box(bm, (1.55, 0.18, 1.35), (ux, -2.72, 6.35), mi=1)
        # Grand colonnade of 12 vermilion Nanmu columns + upper gallery rails
        for sx in (-5.8, -3.5, -1.2, 1.2, 3.5, 5.8):
            for sy in (-3.9, 3.9):
                bm_cyl(bm, 0.20, 0.18, 3.85, (sx, sy, 2.88), segs=10, mi=1)
        bm_box(bm, (11.8, 0.18, 0.42), (0, -3.9, 4.65), mi=1)
        # Lower & upper sweeping double-eave Song hip-and-gable roofs (`重檐歇山顶`)
        bm_curved_eave_roof(bm, 13.8, 9.4, 4.75, 1.25, flare=0.65, mi=2)
        bm_curved_eave_roof(bm, 10.6, 7.2, 7.75, 1.85, flare=0.68, mi=2)
        bm_box(bm, (8.6, 0.24, 0.28), (0, 0, 9.68), mi=4)
        for sx in (-4.4, 4.4):
            bm_sphere(bm, 0.30, (1.1, 0.9, 1.3), (sx, 0, 9.85), segs=10, rings=8, mi=4)
        # Monumental front gilded calligraphy plaque: `益州交子务`
        bm_box(bm, (3.65, 0.20, 1.32), (0, -4.18, 4.35), mi=1)
        bm_plaque_face(bm, 0.0, -4.29, 4.35, 3.45, 1.20, 5)
        finalize_and_export(bm, mats, "JiaoziBureauHall", uv_scale=0.34, skip_uv_mi={5})

    elif asset_key == "m69_mogao_cliff_grotto":
        m_sand = make_mat("MogaoSandstone", "mogao_sandstone", rough=0.88)
        m_wood = make_mat("MogaoTimber", "song_vermilion_wood", rough=0.62)
        m_tile = make_mat("MogaoRoof", "song_slate_tile", rough=0.70, double_sided=True)
        m_gilt = make_mat("MogaoGilt", "patinated_gilt", rough=0.35, metallic=0.84)
        m_plaque = make_mat("MogaoPlaque", "plaque_mogao", rough=0.45, norm_str=0.0)
        mats = [m_sand, m_wood, m_tile, m_gilt, m_plaque]

        # Layered red-ochre Gansu sandstone cliff backdrop (`鸣沙崖壁`)
        bm_box(bm, (16.5, 5.2, 16.5), (0, 2.2, 8.25), mi=0)
        bm_box(bm, (5.2, 4.4, 13.8), (-6.8, 0.8, 6.9), mi=0)
        bm_box(bm, (5.2, 4.4, 13.8), (6.8, 0.8, 6.9), mi=0)
        # Flanking carved sandstone grotto entrance niches
        for sx in (-6.6, 6.6):
            bm_box(bm, (2.2, 1.6, 3.6), (sx, -1.1, 1.9), mi=1)
            bm_curved_eave_roof(bm, 3.4, 2.4, 3.7, 0.85, flare=0.30, cx=sx, cy=-1.3, mi=2)
        # Iconic central `莫高窟九层楼` 4-tier timber cliff sanctuary leaning against the cliff!
        z = 0.0
        for t in range(4):
            w = 7.4 - t * 0.95
            d = 3.2 - t * 0.28
            h = 3.25 - t * 0.15
            bm_box(bm, (w, d, h), (0, -0.8, z + h * 0.5), mi=1)
            for c_i in range(4):
                fx = -w * 0.45 + c_i * (w * 0.90 / 3.0)
                bm_cyl(bm, 0.18, 0.17, h, (fx, -0.8 - d * 0.52, z + h * 0.5), segs=8, mi=1)
            bm_curved_eave_roof(bm, w + 1.4, d + 1.3, z + h - 0.1, 0.95, flare=0.42, cx=0.0, cy=-1.0, mi=2)
            z += h + 0.32
        bm_cyl(bm, 0.25, 0.10, 1.6, (0, -1.0, z + 1.25), segs=10, mi=3)
        bm_sphere(bm, 0.34, (1.0, 1.0, 1.15), (0, -1.0, z + 0.95), segs=10, rings=8, mi=3)
        # Gilded `莫高禅窟` calligraphy plaque over the central sanctuary gate!
        bm_box(bm, (3.25, 0.22, 1.24), (0, -2.55, 3.65), mi=1)
        bm_plaque_face(bm, 0.0, -2.67, 3.65, 3.05, 1.12, 4)
        finalize_and_export(bm, mats, "MogaoCliffGrotto", uv_scale=0.28, skip_uv_mi={4})

    elif asset_key == "m69_silkroad_camel":
        m_wool = make_mat("CamelWool", "camel_wool", rough=0.88)
        m_silk = make_mat("SilkPackBale", "shu_silk_bale", rough=0.66)
        m_brass = make_mat("CamelBrassUrn", "patinated_gilt", rough=0.38, metallic=0.80)
        mats = [m_wool, m_silk, m_brass]

        # Sculpted Silk Road Two-Humped Bactrian Pack Camel (`西域双峰驼`)
        # Strict human-metric scale parity against 1.72m Sogdian handlers:
        # legs = 1.00m, shoulder = 1.66m, twin hump tops = 2.02m, proud head = 2.18m!
        bm_sphere(bm, 0.56, (0.74, 1.46, 0.84), (0, 0.0, 1.24), segs=14, rings=10, mi=0)
        # Twin Bactrian humps
        bm_sphere(bm, 0.30, (0.85, 0.95, 1.16), (0, 0.34, 1.70), segs=12, rings=8, mi=0)
        bm_sphere(bm, 0.28, (0.85, 0.95, 1.12), (0, -0.32, 1.68), segs=12, rings=8, mi=0)
        # Graceful curved S-neck & proud camel head
        bm_cyl(bm, 0.20, 0.15, 0.82, (0, 0.92, 1.44), segs=10, rot=(-0.56, 0, 0), mi=0)
        bm_cyl(bm, 0.15, 0.13, 0.50, (0, 1.20, 1.86), segs=10, rot=(0.24, 0, 0), mi=0)
        bm_sphere(bm, 0.18, (0.85, 1.42, 0.88), (0, 1.38, 2.02), segs=12, rings=8, mi=0)
        # 4 articulated desert legs with broad cushioned pads (1.02m authentic leg length)
        for sx in (-0.26, 0.26):
            for sy in (-0.52, 0.52):
                bm_cyl(bm, 0.095, 0.075, 1.00, (sx, sy, 0.52), segs=8, mi=0)
                bm_cyl(bm, 0.115, 0.095, 0.09, (sx, sy, 0.045), segs=8, mi=0)
        # Colorful Shu-brocade saddle blanket + twin lashed silk cargo bales + brass spice amphorae
        bm_box(bm, (0.94, 1.10, 0.40), (0, 0.0, 1.40), mi=1)
        for sx in (-0.54, 0.54):
            bm_cyl(bm, 0.24, 0.24, 0.82, (sx, 0.0, 1.32), segs=10, rot=(math.pi * 0.5, 0, 0), mi=1)
            bm_sphere(bm, 0.16, (0.95, 0.95, 1.25), (sx * 1.04, -0.48, 1.28), segs=10, rings=8, mi=2)
        finalize_and_export(bm, mats, "SilkRoadCamel", uv_scale=0.95)
    else:
        raise SystemExit(f"Unknown M69 asset_key: {asset_key}")


def run_orchestrator() -> int:
    if not BLENDER_EXE.is_file():
        print(f"[m69] ERROR: Blender 5.3.0 not found at {BLENDER_EXE}", file=sys.stderr)
        return 1
    t0 = time.perf_counter()
    wall_epoch = time.time()
    generate_wave1_pbr_kit()

    def invoke_worker(spec: tuple[str, Path]) -> tuple[str, Path, float]:
        key, out_glb = spec
        wt = time.perf_counter()
        cmd = [
            str(BLENDER_EXE),
            "--background",
            "--factory-startup",
            "--python-exit-code",
            "1",
            "--python",
            str(Path(__file__).resolve()),
            "--",
            "--worker",
            key,
            str(out_glb),
        ]
        res = subprocess.run(cmd, capture_output=True, text=True, check=False)
        if res.returncode != 0:
            raise RuntimeError(f"M69 worker `{key}` failed (rc={res.returncode}):\n{res.stdout[-1200:]}\n{res.stderr[-1200:]}")
        if not out_glb.is_file() or out_glb.stat().st_mtime < wall_epoch - 1.0:
            raise RuntimeError(f"M69 worker `{key}` did not write fresh output at {out_glb}")
        return key, out_glb, round(time.perf_counter() - wt, 2)

    results = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
        for key, out_glb, sec in pool.map(invoke_worker, ASSET_SPECS):
            info = audit_glb(out_glb)
            info["key"] = key
            info["bake_s"] = sec
            results.append(info)
            print(
                f"[m69] PASS {info['file']:<46} | {info['size_kib']:>6.1f} KiB | "
                f"{info['triangles']:>5} tris | {info['packed_images']:>2} tex | y={info['bounds_y']} | {sec:.2f}s"
            )

    wall_s = round(time.perf_counter() - t0, 2)
    sum_s = round(sum(r["bake_s"] for r in results), 2)
    manifest = {
        "milestone": "M69",
        "pipeline": "Parallel Blender 5.3.0 Wave-1 Continent Region Signature GLB Bakery (R14 Lin'an, R15 Chengdu, R16 Dunhuang)",
        "asset_count": len(results),
        "wall_seconds": wall_s,
        "cumulative_worker_seconds": sum_s,
        "parallel_speedup": round(sum_s / max(wall_s, 0.01), 2),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"[m69] ALL {len(results)} Wave-1 signature GLBs baked & audited in {wall_s:.2f}s wall ({manifest['parallel_speedup']:.2f}x) -> {MANIFEST_PATH}")
    return 0


if __name__ == "__main__":
    if "--worker" in sys.argv:
        idx = sys.argv.index("--worker")
        run_worker(sys.argv[idx + 1], Path(sys.argv[idx + 2]))
    else:
        raise SystemExit(run_orchestrator())
