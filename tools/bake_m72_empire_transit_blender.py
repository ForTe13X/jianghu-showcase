#!/usr/bin/env python3
"""
M72 Parallel Blender 5.3.0 Imperial 21-Region Caravan, Grand Canal Barge & Logistics GLB Bakery
for 行者江湖 (Jianghu).

Bakes 3 museum-grade Northern Song historical transport hero GLBs (`rust/assets/models/m72_transit/`):
  1. m72_grand_canal_grain_barge.glb — Grand Canal flat-bottomed imperial grain barge (`大宋官漕粮船`, L~11.6m, H~6.85m)
  2. m72_silk_road_camel_caravan.glb — Bactrian Silk-Road brocade pack camel (`丝路双峰骆驼`, L~2.6m, H~2.25m)
  3. m72_imperial_ox_cart.glb        — *Qingming Shanghe Tu* spoked covered tribute cart (`官驿辎重车`, L~3.85m, H~2.45m)

Uses 3 parallel Blender 5.3.0 workers on E:, 512px Q92 JPEG weathered PBR albedo + 256px lossless PNG
Scharr OpenGL normal maps, double-sided gilded Chinese 行楷 plaques, --python-exit-code 1, and strict
mtime/TANGENT/y_min=0.0 human-metric scale auditing (anchored to 1.72 m HM08 citizens).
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
MODELS_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m72_transit"
BLENDER_EXE = Path(r"E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe")
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m72_tex_cache")
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m72_transit_manifest.json"

MAX_BYTES_PER_GLB = 1_900 * 1024
MAX_TRIS_PER_GLB = 26_000

ASSET_SPECS: list[tuple[str, Path]] = [
    ("m72_grand_canal_grain_barge", MODELS_DIR / "m72_grand_canal_grain_barge.glb"),
    ("m72_silk_road_camel_caravan", MODELS_DIR / "m72_silk_road_camel_caravan.glb"),
    ("m72_imperial_ox_cart", MODELS_DIR / "m72_imperial_ox_cart.glb"),
]


def generate_transit_pbr_kit() -> None:
    """Pre-bakes 512x512 weathered Song logistics PBR albedo + 256x256 Scharr normal maps + plaques."""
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
        h_ds = (
            np.asarray(
                Image.fromarray(np.clip(height01 * 255.0 + 0.5, 0, 255).astype(np.uint8), "L").resize(
                    (256, 256), Image.Resampling.BILINEAR
                ),
                dtype=np.float32,
            )
            / 255.0
        )
        norm_u8 = scharr_normal_u8(h_ds, norm_str * 0.72)
        Image.fromarray(rgb_u8, "RGB").save(
            TEX_CACHE_DIR / f"{name}_diff.jpg", format="JPEG", quality=92, subsampling=0, optimize=True
        )
        Image.fromarray(norm_u8, "RGB").save(TEX_CACHE_DIR / f"{name}_norm.png", format="PNG", optimize=True)

    y = np.linspace(0.0, 1.0, sz, endpoint=False, dtype=np.float32)[:, None]
    x = np.linspace(0.0, 1.0, sz, endpoint=False, dtype=np.float32)[None, :]

    # 1. Weathered Canal Elm & Pine Planking (`大宋漕船桐油榆木板`)
    grain = fft_noise(2.0, 56.0, 1.15, 7201, ax=0.22, ay=2.5)
    fine = fft_noise(22.0, 130.0, 0.75, 7202)
    plank_seam = np.exp(-((np.abs(((y * 8.0) % 1.0) - 0.5) - 0.48) / 0.022) ** 2)
    rgb1 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb1[..., 0] = 0.42 + 0.11 * grain - 0.05 * fine - 0.14 * plank_seam
    rgb1[..., 1] = 0.30 + 0.09 * grain - 0.04 * fine - 0.11 * plank_seam
    rgb1[..., 2] = 0.19 + 0.06 * grain - 0.03 * fine - 0.07 * plank_seam
    save_pair("canal_elm_plank", np.clip(rgb1, 0.06, 0.88), np.clip(0.55 * grain + 0.25 * fine - 0.28 * plank_seam + 0.2, 0, 1), 3.6)

    # 2. Woven Bamboo Mat Canopy (`竹篾编织船篷/车篷`)
    w_x = 0.5 + 0.5 * np.sin(x * 2.0 * math.pi * 24.0)
    w_y = 0.5 + 0.5 * np.sin(y * 2.0 * math.pi * 24.0)
    weave = 0.5 * (w_x * (1.0 - 0.4 * w_y) + w_y * (1.0 - 0.4 * w_x))
    m2 = fft_noise(2.0, 20.0, 1.1, 7203)
    rgb2 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb2[..., 0] = 0.58 + 0.12 * weave + 0.07 * m2 - 0.05 * fine
    rgb2[..., 1] = 0.49 + 0.11 * weave + 0.06 * m2 - 0.05 * fine
    rgb2[..., 2] = 0.31 + 0.07 * weave + 0.04 * m2 - 0.04 * fine
    save_pair("bamboo_mat_canopy", np.clip(rgb2, 0.08, 0.90), np.clip(0.68 * weave + 0.32 * m2, 0, 1), 4.2)

    # 3. Battened Sailcloth & Hemp Grain Sacks (`帆布麻袋纹理`)
    batten = np.exp(-((np.abs(((y * 6.0) % 1.0) - 0.5) - 0.47) / 0.025) ** 2)
    cloth = 0.5 + 0.25 * np.sin(x * 2.0 * math.pi * 64.0) + 0.25 * np.sin(y * 2.0 * math.pi * 64.0)
    m3 = fft_noise(1.8, 18.0, 1.2, 7204)
    rgb3 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb3[..., 0] = 0.74 + 0.08 * m3 + 0.04 * cloth - 0.18 * batten
    rgb3[..., 1] = 0.67 + 0.07 * m3 + 0.04 * cloth - 0.18 * batten
    rgb3[..., 2] = 0.54 + 0.06 * m3 + 0.03 * cloth - 0.14 * batten
    save_pair("battened_sailcloth", np.clip(rgb3, 0.10, 0.92), np.clip(0.45 * cloth + 0.35 * m3 + 0.20 * batten, 0, 1), 3.4)

    # 4. Bactrian Camel Desert Fleece (`双峰骆驼沙褐绒毛`)
    fur = fft_noise(6.0, 72.0, 0.95, 7205, ax=1.8, ay=0.55)
    m4 = fft_noise(1.5, 14.0, 1.3, 7206)
    rgb4 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb4[..., 0] = 0.64 + 0.12 * m4 + 0.06 * fur - 0.05 * fine
    rgb4[..., 1] = 0.50 + 0.10 * m4 + 0.05 * fur - 0.04 * fine
    rgb4[..., 2] = 0.33 + 0.07 * m4 + 0.04 * fur - 0.03 * fine
    save_pair("camel_fleece", np.clip(rgb4, 0.10, 0.90), np.clip(0.65 * fur + 0.35 * m4, 0, 1), 3.8)

    # 5. Persian Crimson & Gold Silk Saddle-Blanket (`波斯织锦驼毯`)
    stripe = (np.sin(y * 2.0 * math.pi * 6.0) > 0.55).astype(np.float32)
    diamond = (np.abs(((x * 8.0) % 1.0) - 0.5) + np.abs(((y * 8.0) % 1.0) - 0.5) < 0.28).astype(np.float32)
    m5 = fft_noise(4.0, 48.0, 1.0, 7207)
    rgb5 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb5[..., 0] = 0.56 + 0.18 * stripe + 0.12 * diamond + 0.05 * m5
    rgb5[..., 1] = 0.16 + 0.38 * stripe + 0.34 * diamond + 0.04 * m5
    rgb5[..., 2] = 0.15 + 0.05 * stripe + 0.08 * diamond + 0.03 * m5
    save_pair("persian_brocade", np.clip(rgb5, 0.06, 0.90), np.clip(0.45 * cloth + 0.30 * diamond + 0.25 * m5, 0, 1), 3.0)

    # 6. Song Indigo Dyed Banner / Curtain Fabric (`大宋靛蓝商旗布`)
    m6 = fft_noise(2.0, 22.0, 1.15, 7208)
    rgb6 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb6[..., 0] = 0.14 + 0.05 * m6 + 0.03 * cloth
    rgb6[..., 1] = 0.27 + 0.07 * m6 + 0.04 * cloth
    rgb6[..., 2] = 0.42 + 0.08 * m6 + 0.05 * cloth
    save_pair("song_indigo_cloth", np.clip(rgb6, 0.06, 0.85), np.clip(0.60 * cloth + 0.40 * m6, 0, 1), 2.8)

    # 7. Jade-Green Shu Brocade Silk Bolts (`蜀锦青玉绫罗`)
    rgb7 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb7[..., 0] = 0.16 + 0.07 * m6 + 0.08 * diamond
    rgb7[..., 1] = 0.46 + 0.09 * m6 + 0.12 * diamond
    rgb7[..., 2] = 0.38 + 0.08 * m6 + 0.05 * diamond
    save_pair("shu_jade_silk", np.clip(rgb7, 0.06, 0.88), np.clip(0.55 * cloth + 0.45 * diamond, 0, 1), 2.6)

    # 8. Patinated Brass & Wrought-Iron Fittings (`包铁铜饰`)
    m8 = fft_noise(3.0, 36.0, 1.0, 7209)
    rgb8 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb8[..., 0] = 0.72 + 0.12 * m8
    rgb8[..., 1] = 0.56 + 0.10 * m8
    rgb8[..., 2] = 0.24 + 0.06 * m8
    save_pair("aged_brass", np.clip(rgb8, 0.10, 0.92), m8, 2.4)

    rgb9 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb9[..., 0] = 0.24 + 0.07 * m8
    rgb9[..., 1] = 0.25 + 0.07 * m8
    rgb9[..., 2] = 0.27 + 0.07 * m8
    save_pair("wrought_iron", np.clip(rgb9, 0.08, 0.65), m8, 3.2)

    # 9. Crisp Double-Sided Imperial Calligraphy Plaques (`大宋官漕` / `官驿辎重`)
    font_candidates = [
        Path(r"C:\Windows\Fonts\STXINGKA.TTF"),
        Path(r"C:\Windows\Fonts\simkai.ttf"),
        Path(r"C:\Windows\Fonts\msyhbd.ttc"),
    ]
    font_path = next((p for p in font_candidates if p.is_file()), None)

    def make_plaque(name: str, text: str, bg_rgb: tuple[int, int, int]) -> None:
        im = Image.new("RGB", (512, 220), bg_rgb)
        draw = ImageDraw.Draw(im)
        draw.rectangle([10, 10, 501, 209], outline=(218, 178, 88), width=6)
        draw.rectangle([20, 20, 491, 199], outline=(168, 132, 62), width=2)
        if font_path is not None:
            fnt = ImageFont.truetype(str(font_path), 102)
        else:
            fnt = ImageFont.load_default()
        bbox = draw.textbbox((0, 0), text, font=fnt)
        tw, th = bbox[2] - bbox[0], bbox[3] - bbox[1]
        tx = (512 - tw) // 2 - bbox[0]
        ty = (220 - th) // 2 - bbox[1]
        draw.text((tx + 2, ty + 2), text, fill=(24, 16, 10), font=fnt)
        draw.text((tx, ty), text, fill=(244, 212, 126), font=fnt)
        im.save(TEX_CACHE_DIR / f"{name}_diff.jpg", format="JPEG", quality=94, subsampling=0, optimize=True)

    make_plaque("plaque_guancao", "大宋官漕", (28, 22, 18))
    make_plaque("plaque_guanyi", "官驿辎重", (46, 22, 18))


def audit_glb(glb_path: Path) -> dict:
    raw = glb_path.read_bytes()
    size_bytes = len(raw)
    if size_bytes > MAX_BYTES_PER_GLB:
        raise RuntimeError(f"GLB exceeds budget ({size_bytes} > {MAX_BYTES_PER_GLB}): {glb_path}")
    magic, version, length = struct.unpack_from("<4sII", raw, 0)
    if magic != b"glTF" or version != 2 or length != size_bytes:
        raise RuntimeError(f"Invalid GLB header in {glb_path}")
    c0_len, c0_type = struct.unpack_from("<I4s", raw, 12)
    if c0_type != b"JSON":
        raise RuntimeError(f"Missing JSON chunk in {glb_path}")
    gltf = json.loads(raw[20 : 20 + c0_len].decode("utf-8"))
    accessors = gltf.get("accessors", [])
    total_tris = 0
    has_tangent = False
    y_min, y_max = 1e9, -1e9
    for mesh in gltf.get("meshes", []):
        for prim in mesh.get("primitives", []):
            attrs = prim.get("attributes", {})
            if "TANGENT" in attrs:
                has_tangent = True
            if "indices" in prim:
                total_tris += accessors[prim["indices"]]["count"] // 3
            if "POSITION" in attrs:
                acc = accessors[attrs["POSITION"]]
                if "min" in acc and "max" in acc:
                    y_min = min(y_min, float(acc["min"][1]))
                    y_max = max(y_max, float(acc["max"][1]))
    if not has_tangent:
        raise RuntimeError(f"Missing TANGENT attribute in {glb_path}")
    if total_tris == 0 or total_tris > MAX_TRIS_PER_GLB:
        raise RuntimeError(f"Invalid triangle count {total_tris} in {glb_path}")
    if abs(y_min) > 0.03:
        raise RuntimeError(f"Mesh not grounded at y=0 (y_min={y_min:.4f}) in {glb_path}")
    return {
        "file": glb_path.name,
        "size_kib": round(size_bytes / 1024.0, 1),
        "triangles": total_tris,
        "packed_images": len(gltf.get("images", [])),
        "bounds_y": [round(y_min, 3), round(y_max, 3)],
        "has_tangents": has_tangent,
    }


def run_worker(asset_key: str, out_glb: Path) -> None:
    import bmesh
    import bpy
    from mathutils import Matrix, Vector

    bpy.ops.wm.read_factory_settings(use_empty=True)

    def make_mat(
        name: str,
        tex_key: str,
        rough: float = 0.78,
        metallic: float = 0.0,
        norm_str: float = 0.85,
        double_sided: bool = False,
    ):
        mat = bpy.data.materials.new(name=name)
        mat.use_nodes = True
        if double_sided:
            mat.use_backface_culling = False
        nt = mat.node_tree
        nt.nodes.clear()
        out = nt.nodes.new("ShaderNodeOutputMaterial")
        bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
        bsdf.inputs["Roughness"].default_value = rough
        bsdf.inputs["Metallic"].default_value = metallic
        nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

        diff_p = TEX_CACHE_DIR / f"{tex_key}_diff.jpg"
        tex_diff = nt.nodes.new("ShaderNodeTexImage")
        img_d = bpy.data.images.load(str(diff_p), check_existing=True)
        img_d.pack()
        tex_diff.image = img_d
        nt.links.new(tex_diff.outputs["Color"], bsdf.inputs["Base Color"])

        norm_p = TEX_CACHE_DIR / f"{tex_key}_norm.png"
        if norm_str > 0.0 and norm_p.is_file():
            tex_n = nt.nodes.new("ShaderNodeTexImage")
            img_n = bpy.data.images.load(str(norm_p), check_existing=True)
            img_n.colorspace_settings.name = "Non-Color"
            img_n.pack()
            tex_n.image = img_n
            nmap = nt.nodes.new("ShaderNodeNormalMap")
            nmap.inputs["Strength"].default_value = norm_str
            nt.links.new(tex_n.outputs["Color"], nmap.inputs["Color"])
            nt.links.new(nmap.outputs["Normal"], bsdf.inputs["Normal"])
        return mat

    def bm_box(bm, size, loc, rot=(0.0, 0.0, 0.0), mi=0):
        sx, sy, sz = size
        m = (
            Matrix.Translation(loc)
            @ Matrix.Rotation(rot[2], 4, "Z")
            @ Matrix.Rotation(rot[1], 4, "Y")
            @ Matrix.Rotation(rot[0], 4, "X")
            @ Matrix.Diagonal((sx, sy, sz, 1.0))
        )
        res = bmesh.ops.create_cube(bm, size=1.0, matrix=m)
        verts = set(res["verts"])
        for f in bm.faces:
            if all(v in verts for v in f.verts):
                f.material_index = mi

    def bm_cyl(bm, r1, r2, depth, loc, rot=(0.0, 0.0, 0.0), segs=12, mi=0):
        m = (
            Matrix.Translation(loc)
            @ Matrix.Rotation(rot[2], 4, "Z")
            @ Matrix.Rotation(rot[1], 4, "Y")
            @ Matrix.Rotation(rot[0], 4, "X")
        )
        res = bmesh.ops.create_cone(
            bm, cap_ends=True, cap_tris=False, segments=segs, radius1=r1, radius2=r2, depth=depth, matrix=m
        )
        verts = set(res["verts"])
        for f in bm.faces:
            if all(v in verts for v in f.verts):
                f.material_index = mi

    def bm_sphere(bm, radius, scale, loc, rot=(0.0, 0.0, 0.0), segs=12, rings=8, mi=0):
        m = (
            Matrix.Translation(loc)
            @ Matrix.Rotation(rot[2], 4, "Z")
            @ Matrix.Rotation(rot[1], 4, "Y")
            @ Matrix.Rotation(rot[0], 4, "X")
            @ Matrix.Diagonal((scale[0], scale[1], scale[2], 1.0))
        )
        res = bmesh.ops.create_uvsphere(bm, u_segments=segs, v_segments=rings, radius=radius, matrix=m)
        verts = set(res["verts"])
        for f in bm.faces:
            if all(v in verts for v in f.verts):
                f.material_index = mi

    def bm_plaque_face_x(bm, x, cy, cz, w, h, mi, facing_sign=1.0):
        """Plaque parallel to Y-Z plane (normal along +X or -X)."""
        hw, hh = w * 0.5, h * 0.5
        if facing_sign > 0:
            pts = [(x, cy - hw, cz - hh), (x, cy + hw, cz - hh), (x, cy + hw, cz + hh), (x, cy - hw, cz + hh)]
        else:
            pts = [(x, cy + hw, cz - hh), (x, cy - hw, cz - hh), (x, cy - hw, cz + hh), (x, cy + hw, cz + hh)]
        vs = [bm.verts.new(p) for p in pts]
        face = bm.faces.new(vs)
        face.material_index = mi
        uv_layer = bm.loops.layers.uv.verify()
        for loop, uv in zip(face.loops, [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]):
            loop[uv_layer].uv = uv

    def bm_plaque_face_y(bm, cx, y, cz, w, h, mi, facing_sign=-1.0):
        """Plaque parallel to X-Z plane (normal along -Y or +Y)."""
        hw, hh = w * 0.5, h * 0.5
        if facing_sign < 0:
            pts = [(cx - hw, y, cz - hh), (cx + hw, y, cz - hh), (cx + hw, y, cz + hh), (cx - hw, y, cz + hh)]
        else:
            pts = [(cx + hw, y, cz - hh), (cx - hw, y, cz - hh), (cx - hw, y, cz + hh), (cx + hw, y, cz + hh)]
        vs = [bm.verts.new(p) for p in pts]
        face = bm.faces.new(vs)
        face.material_index = mi
        uv_layer = bm.loops.layers.uv.verify()
        for loop, uv in zip(face.loops, [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]):
            loop[uv_layer].uv = uv

    def bm_spoked_wheel(bm, center, radius, rim_w, mi_wood, mi_iron):
        """Detailed 12-spoke Northern Song wooden cart wheel rotating in the X-Z plane."""
        cx, cy, cz = center
        # Wheel hub
        bm_cyl(bm, 0.12, 0.12, rim_w + 0.12, (cx, cy, cz), rot=(math.pi * 0.5, 0.0, 0.0), segs=10, mi=mi_iron)
        # 12 spokes + iron-tyred rim segments
        segs = 12
        for i in range(segs):
            a0 = (i / segs) * math.tau
            a1 = ((i + 1) / segs) * math.tau
            am = 0.5 * (a0 + a1)
            # Spoke from hub to rim
            sx = cx + math.cos(a0) * (radius * 0.50)
            sz = cz + math.sin(a0) * (radius * 0.50)
            bm_box(bm, (radius * 0.86, 0.045, 0.045), (sx, cy, sz), rot=(0.0, -a0, 0.0), mi=mi_wood)
            # Rim wooden felloe + outer iron tyre
            chord = 2.0 * radius * math.sin(math.pi / segs) + 0.03
            rx = cx + math.cos(am) * (radius - 0.045)
            rz = cz + math.sin(am) * (radius - 0.045)
            bm_box(bm, (chord, rim_w, 0.075), (rx, cy, rz), rot=(0.0, -(am + math.pi * 0.5), 0.0), mi=mi_wood)
            ix = cx + math.cos(am) * (radius - 0.005)
            iz = cz + math.sin(am) * (radius - 0.005)
            bm_box(bm, (chord + 0.01, rim_w + 0.01, 0.024), (ix, cy, iz), rot=(0.0, -(am + math.pi * 0.5), 0.0), mi=mi_iron)

    def finalize_and_export(bm, mats, obj_name: str, uv_scale: float = 0.55, skip_uv_mi: set[int] | None = None):
        skip_uv_mi = skip_uv_mi or set()
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        uv_layer = bm.loops.layers.uv.verify()
        for f in bm.faces:
            if f.material_index in skip_uv_mi:
                continue
            n = f.normal
            ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
            for loop in f.loops:
                co = loop.vert.co
                if az >= ax and az >= ay:
                    u, v = co.x * uv_scale, co.y * uv_scale
                elif ax >= ay:
                    u, v = co.y * uv_scale, co.z * uv_scale
                else:
                    u, v = co.x * uv_scale, co.z * uv_scale
                loop[uv_layer].uv = (u, v)
        # Shift Z cleanly so lowest vertex is exactly z=0.0 (y=0.0 in glTF!)
        min_z = min((v.co.z for v in bm.verts), default=0.0)
        if abs(min_z) > 1e-6:
            for v in bm.verts:
                v.co.z -= min_z
        bmesh.ops.triangulate(bm, faces=bm.faces)
        mesh = bpy.data.meshes.new(obj_name)
        bm.to_mesh(mesh)
        bm.free()
        for m in mats:
            mesh.materials.append(m)
        obj = bpy.data.objects.new(obj_name, mesh)
        bpy.context.collection.objects.link(obj)
        bpy.context.view_layer.objects.active = obj
        obj.select_set(True)
        out_glb.parent.mkdir(parents=True, exist_ok=True)
        bpy.ops.export_scene.gltf(
            filepath=str(out_glb),
            export_format="GLB",
            use_selection=True,
            export_texcoords=True,
            export_normals=True,
            export_tangents=True,
            export_materials="EXPORT",
            export_yup=True,
        )

    bm = bmesh.new()

    if asset_key == "m72_grand_canal_grain_barge":
        # *Qingming Shanghe Tu* Northern Song Grand Canal Imperial Flat-Bottomed Grain Barge (`大宋官漕粮船`)
        # Forward along +X (`-5.8..+5.8` -> L ~ 11.6 m, W ~ 3.2 m, H ~ 6.85 m)
        m_elm = make_mat("BargeElm", "canal_elm_plank", rough=0.76)
        m_bamboo = make_mat("BargeBamboo", "bamboo_mat_canopy", rough=0.82)
        m_sail = make_mat("BargeSail", "battened_sailcloth", rough=0.80, double_sided=True)
        m_indigo = make_mat("BargeIndigo", "song_indigo_cloth", rough=0.78, double_sided=True)
        m_brass = make_mat("BargeBrass", "aged_brass", rough=0.38, metallic=0.82)
        m_plaque = make_mat("GuancaoPlaque", "plaque_guancao", rough=0.44, norm_str=0.0, double_sided=True)
        mats = [m_elm, m_bamboo, m_sail, m_indigo, m_brass, m_plaque]

        # Flat-bottomed riveted barge hull + sheer bow & stern decks
        bm_box(bm, (7.4, 2.85, 0.88), (0.0, 0.0, 0.44), mi=0)
        # Upturned bow prow (+X)
        bm_box(bm, (2.4, 2.35, 0.78), (4.45, 0.0, 0.62), rot=(0.0, -0.22, 0.0), mi=0)
        bm_box(bm, (1.1, 1.55, 0.56), (5.35, 0.0, 0.94), rot=(0.0, -0.34, 0.0), mi=0)
        # Raised stern steering deck (-X)
        bm_box(bm, (2.3, 2.55, 1.05), (-4.45, 0.0, 0.68), rot=(0.0, 0.14, 0.0), mi=0)
        # Port & starboard gunwale walkboards + cross-deck ribs
        for sy in (-1.48, 1.48):
            bm_box(bm, (8.2, 0.24, 0.36), (0.0, sy, 1.02), mi=0)
        for sx in (-3.2, -1.6, 0.0, 1.6, 3.2):
            bm_box(bm, (0.20, 3.12, 0.14), (sx, 0.0, 0.94), mi=0)

        # Arched woven-bamboo imperial tribute cabin (`竹篷粮舱`) amidships-aft (`x = -3.4..+0.9`)
        bm_box(bm, (4.2, 2.32, 0.85), (-1.25, 0.0, 1.32), mi=0)
        for i in range(7):
            ang = -math.pi * 0.44 + (i / 6.0) * math.pi * 0.88
            cy = math.sin(ang) * 1.18
            cz = 1.72 + math.cos(ang) * 0.92
            bm_box(bm, (4.35, 0.48, 0.12), (-1.25, cy, cz), rot=(ang, 0.0, 0.0), mi=1)
        # Cabin wooden rib hoops
        for rx in (-3.2, -2.2, -1.25, -0.3, 0.7):
            bm_cyl(bm, 0.045, 0.045, 2.38, (rx, 0.0, 1.72), rot=(math.pi * 0.5, 0.0, 0.0), segs=6, mi=0)

        # Stacked imperial rice-tribute grain sacks on forward deck (`官粮米袋`)
        for gx, gy, gz in (
            (1.65, -0.58, 1.12),
            (1.65, 0.02, 1.12),
            (1.65, 0.62, 1.12),
            (2.45, -0.42, 1.12),
            (2.45, 0.42, 1.12),
            (1.95, -0.24, 1.56),
            (1.95, 0.34, 1.56),
        ):
            bm_sphere(bm, 0.36, (1.15, 0.82, 0.66), (gx, gy, gz), segs=10, rings=6, mi=2)

        # Tall central timber mast + bamboo-battened lug sail (`硬帆`, z = 0.88..6.75 m!)
        bm_cyl(bm, 0.13, 0.085, 5.85, (1.05, 0.0, 3.80), segs=10, mi=0)
        bm_sphere(bm, 0.13, (1.0, 1.0, 1.3), (1.05, 0.0, 6.76), segs=8, rings=6, mi=4)
        # Slightly angled ribbed lug sail sheet (crisp billowing silhouette from side & quarter views)
        bm_box(bm, (2.95, 0.08, 3.45), (1.45, 0.18, 4.45), rot=(0.08, -0.06, 0.22), mi=2)
        for bz in (2.95, 3.55, 4.15, 4.75, 5.35, 5.95):
            bm_cyl(bm, 0.032, 0.032, 3.12, (1.45, 0.24, bz), rot=(0.0, math.pi * 0.5, 0.22), segs=6, mi=0)

        # Stern Song imperial indigo tribute pennant + sweeping steering oar (`尾橹`)
        bm_cyl(bm, 0.04, 0.03, 3.1, (-5.15, 0.0, 2.65), segs=8, mi=0)
        bm_box(bm, (1.15, 0.05, 0.62), (-5.72, 0.0, 3.72), rot=(0.0, 0.0, 0.08), mi=3)
        bm_cyl(bm, 0.06, 0.045, 4.4, (-6.2, 0.32, 0.72), rot=(0.0, 1.32, 0.12), segs=8, mi=0)
        bm_box(bm, (1.05, 0.28, 0.06), (-7.9, 0.52, 0.22), rot=(0.15, 0.25, 0.12), mi=0)

        # Brass prow eyes & lanterns + double-sided gilded `大宋官漕` cabin signboards (both sides!)
        for sy in (-1.18, 1.18):
            bm_sphere(bm, 0.14, (1.0, 0.4, 1.0), (4.65, sy, 0.88), segs=8, rings=6, mi=4)
        bm_box(bm, (1.85, 0.10, 0.76), (-1.25, -1.24, 1.78), mi=0)
        bm_plaque_face_y(bm, -1.25, -1.32, 1.78, 1.72, 0.66, 5, facing_sign=-1.0)
        bm_box(bm, (1.85, 0.10, 0.76), (-1.25, 1.24, 1.78), mi=0)
        bm_plaque_face_y(bm, -1.25, 1.32, 1.78, 1.72, 0.66, 5, facing_sign=1.0)
        finalize_and_export(bm, mats, "GrandCanalGrainBarge", uv_scale=0.45, skip_uv_mi={5})

    elif asset_key == "m72_silk_road_camel_caravan":
        # Bactrian Silk-Road Pack Camel (`丝路双峰骆驼`, facing +X, L ~ 2.60 m, H ~ 2.25 m)
        m_fleece = make_mat("CamelFleece", "camel_fleece", rough=0.88)
        m_brocade = make_mat("PersianBrocade", "persian_brocade", rough=0.74)
        m_silk = make_mat("ShuJadeSilk", "shu_jade_silk", rough=0.62)
        m_wood = make_mat("PannierWood", "canal_elm_plank", rough=0.78)
        m_brass = make_mat("CamelBrass", "aged_brass", rough=0.34, metallic=0.85)
        m_indigo = make_mat("CaravanIndigo", "song_indigo_cloth", rough=0.78, double_sided=True)
        mats = [m_fleece, m_brocade, m_silk, m_wood, m_brass, m_indigo]

        # Muscular barrel torso + chest + hindquarter
        bm_sphere(bm, 0.56, (1.42, 0.78, 0.90), (0.0, 0.0, 1.30), segs=14, rings=10, mi=0)
        bm_sphere(bm, 0.42, (1.05, 0.72, 0.88), (0.56, 0.0, 1.32), segs=12, rings=8, mi=0)
        bm_sphere(bm, 0.40, (1.05, 0.74, 0.88), (-0.54, 0.0, 1.26), segs=12, rings=8, mi=0)
        # Signature Bactrian twin humps (`双峰`)
        bm_sphere(bm, 0.30, (1.05, 0.76, 1.35), (0.30, 0.0, 1.84), segs=12, rings=8, mi=0)
        bm_sphere(bm, 0.29, (1.05, 0.76, 1.32), (-0.34, 0.0, 1.82), segs=12, rings=8, mi=0)
        # Curved S-shaped camel neck + shaggy mane + head, muzzle & ears
        bm_cyl(bm, 0.19, 0.15, 0.72, (0.94, 0.0, 1.26), rot=(0.0, 1.15, 0.0), segs=10, mi=0)
        bm_cyl(bm, 0.16, 0.13, 0.72, (1.22, 0.0, 1.68), rot=(0.0, 0.24, 0.0), segs=10, mi=0)
        bm_sphere(bm, 0.19, (1.45, 0.72, 0.82), (1.42, 0.0, 2.02), rot=(0.0, 0.18, 0.0), segs=10, rings=8, mi=0)
        for ey in (-0.11, 0.11):
            bm_sphere(bm, 0.055, (0.7, 0.6, 1.3), (1.30, ey, 2.16), segs=6, rings=5, mi=0)
        # Tail
        bm_cyl(bm, 0.05, 0.03, 0.56, (-0.98, 0.0, 1.06), rot=(0.0, -0.35, 0.0), segs=6, mi=0)
        # Four sturdy jointed camel legs with broad padded desert hooves cleanly on z=0.0
        for lx, ly in ((0.54, -0.26), (0.54, 0.26), (-0.54, -0.26), (-0.54, 0.26)):
            bm_cyl(bm, 0.125, 0.088, 0.64, (lx, ly, 0.82), segs=8, mi=0)
            bm_sphere(bm, 0.095, (1.0, 1.0, 1.0), (lx + 0.02, ly, 0.50), segs=8, rings=6, mi=0)
            bm_cyl(bm, 0.082, 0.072, 0.48, (lx, ly, 0.26), segs=8, mi=0)
            bm_cyl(bm, 0.11, 0.085, 0.08, (lx + 0.03, ly, 0.04), segs=8, mi=3)
        # Crimson Persian brocade saddle-blanket draped between & over flanks
        bm_box(bm, (1.24, 0.96, 0.64), (-0.02, 0.0, 1.48), mi=1)
        # Twin wooden Silk-Road cargo panniers + rolled jade-green Shu-brocade silk bolts!
        for sy in (-0.58, 0.58):
            bm_box(bm, (0.84, 0.34, 0.52), (-0.02, sy, 1.38), mi=3)
            bm_cyl(bm, 0.14, 0.14, 0.92, (-0.02, sy * 1.12, 1.66), rot=(0.0, math.pi * 0.5, 0.0), segs=10, mi=2)
            bm_cyl(bm, 0.12, 0.12, 0.86, (-0.02, sy * 0.86, 1.72), rot=(0.0, math.pi * 0.5, 0.0), segs=10, mi=1)
        # Bronze caravan collar bell + brass-topped indigo merchant guild pennant
        bm_sphere(bm, 0.095, (1.0, 1.0, 1.25), (1.06, 0.0, 1.04), segs=10, rings=6, mi=4)
        bm_cyl(bm, 0.024, 0.020, 1.35, (-0.42, 0.42, 1.78), segs=6, mi=3)
        bm_box(bm, (0.48, 0.03, 0.34), (-0.64, 0.42, 2.24), mi=5)
        bm_sphere(bm, 0.048, (1.0, 1.0, 1.2), (-0.42, 0.42, 2.48), segs=8, rings=6, mi=4)
        finalize_and_export(bm, mats, "SilkRoadCamelCaravan", uv_scale=0.85)

    elif asset_key == "m72_imperial_ox_cart":
        # *Qingming Shanghe Tu* Northern Song Covered Tribute Wagon (`官驿辎重车`, facing +X, L~3.85m, H~2.45m)
        m_wood = make_mat("CartElmWood", "canal_elm_plank", rough=0.76)
        m_bamboo = make_mat("CartBambooAwning", "bamboo_mat_canopy", rough=0.82)
        m_sack = make_mat("CartGrainSacks", "battened_sailcloth", rough=0.84)
        m_indigo = make_mat("CartIndigoTrim", "song_indigo_cloth", rough=0.78, double_sided=True)
        m_iron = make_mat("CartIronTyre", "wrought_iron", rough=0.45, metallic=0.82)
        m_brass = make_mat("CartBrassBound", "aged_brass", rough=0.36, metallic=0.84)
        m_plaque = make_mat("GuanyiPlaque", "plaque_guanyi", rough=0.44, norm_str=0.0, double_sided=True)
        mats = [m_wood, m_bamboo, m_sack, m_indigo, m_iron, m_brass, m_plaque]

        # Heavy 12-spoke iron-rimmed Song cart wheels (`R = 0.68 m`, bottom at z = 0.0!)
        for sy in (-0.86, 0.86):
            bm_spoked_wheel(bm, (-0.25, sy, 0.68), 0.68, 0.11, mi_wood=0, mi_iron=4)
        # Solid hardwood axle & undercarriage beams
        bm_cyl(bm, 0.085, 0.085, 1.98, (-0.25, 0.0, 0.68), rot=(math.pi * 0.5, 0.0, 0.0), segs=10, mi=0)
        # Twin long draught shafts extending forward (+X) with yoke cross-bar
        for sy in (-0.64, 0.64):
            bm_box(bm, (3.75, 0.10, 0.11), (0.35, sy, 0.78), mi=0)
        bm_box(bm, (0.12, 1.48, 0.10), (2.05, 0.0, 0.82), mi=0)
        # Planked cargo bed & slatted timber side rails (`x = -1.55..+0.95`)
        bm_box(bm, (2.52, 1.48, 0.14), (-0.30, 0.0, 0.88), mi=0)
        for sy in (-0.72, 0.72):
            bm_box(bm, (2.48, 0.08, 0.56), (-0.30, sy, 1.22), mi=0)
        bm_box(bm, (0.08, 1.48, 0.56), (-1.52, 0.0, 1.22), mi=0)
        # Arched woven-bamboo rain canopy (`圆拱竹篷`, z = 1.48..2.38 m!)
        for i in range(7):
            ang = -math.pi * 0.45 + (i / 6.0) * math.pi * 0.90
            cy = math.sin(ang) * 0.78
            cz = 1.54 + math.cos(ang) * 0.82
            bm_box(bm, (2.42, 0.34, 0.08), (-0.30, cy, cz), rot=(ang, 0.0, 0.0), mi=1)
        # Indigo Song rain-curtain valence flaps front & rear
        for sx in (-1.50, 0.90):
            bm_box(bm, (0.05, 1.42, 0.38), (sx, 0.0, 2.04), mi=3)
        # Cargo visible inside & on front deck: brass-bound imperial tribute chest + grain sacks
        bm_box(bm, (0.85, 0.62, 0.52), (-0.10, -0.22, 1.21), mi=0)
        bm_box(bm, (0.88, 0.65, 0.07), (-0.10, -0.22, 1.46), mi=5)
        for gx, gy, gz in ((0.45, 0.28, 1.14), (-0.78, 0.26, 1.14), (-0.78, -0.28, 1.14)):
            bm_sphere(bm, 0.28, (1.15, 0.86, 0.72), (gx, gy, gz), segs=10, rings=6, mi=2)
        # Side brass lantern + double-sided gilded `官驿辎重` signboard on both wagon flanks!
        bm_cyl(bm, 0.08, 0.08, 0.24, (0.98, -0.78, 1.62), segs=8, mi=5)
        bm_box(bm, (1.28, 0.07, 0.48), (-0.30, -0.78, 1.24), mi=0)
        bm_plaque_face_y(bm, -0.30, -0.84, 1.24, 1.18, 0.42, 6, facing_sign=-1.0)
        bm_box(bm, (1.28, 0.07, 0.48), (-0.30, 0.78, 1.24), mi=0)
        bm_plaque_face_y(bm, -0.30, 0.84, 1.24, 1.18, 0.42, 6, facing_sign=1.0)
        finalize_and_export(bm, mats, "ImperialOxCart", uv_scale=0.65, skip_uv_mi={6})
    else:
        raise SystemExit(f"Unknown M72 asset_key: {asset_key}")


def run_orchestrator() -> int:
    if not BLENDER_EXE.is_file():
        print(f"[m72] ERROR: Blender 5.3.0 not found at {BLENDER_EXE}", file=sys.stderr)
        return 1
    t0 = time.perf_counter()
    wall_epoch = time.time()
    generate_transit_pbr_kit()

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
            raise RuntimeError(
                f"M72 worker `{key}` failed (rc={res.returncode}):\n{res.stdout[-1200:]}\n{res.stderr[-1200:]}"
            )
        if not out_glb.is_file() or out_glb.stat().st_mtime < wall_epoch - 1.0:
            raise RuntimeError(f"M72 worker `{key}` did not write fresh output at {out_glb}")
        return key, out_glb, round(time.perf_counter() - wt, 2)

    results = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
        for key, out_glb, sec in pool.map(invoke_worker, ASSET_SPECS):
            info = audit_glb(out_glb)
            info["key"] = key
            info["bake_s"] = sec
            results.append(info)
            print(
                f"[m72] PASS {info['file']:<42} | {info['size_kib']:>6.1f} KiB | "
                f"{info['triangles']:>5} tris | {info['packed_images']:>2} tex | y={info['bounds_y']} | {sec:.2f}s"
            )

    wall_s = round(time.perf_counter() - t0, 2)
    sum_s = round(sum(r["bake_s"] for r in results), 2)
    manifest = {
        "milestone": "M72",
        "pipeline": "Parallel Blender 5.3.0 Imperial 21-Region Caravan, Grand Canal Barge & Logistics GLB Bakery",
        "asset_count": len(results),
        "wall_seconds": wall_s,
        "cumulative_worker_seconds": sum_s,
        "parallel_speedup": round(sum_s / max(wall_s, 0.01), 2),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(
        f"[m72] ALL {len(results)} Imperial Transit GLBs baked & audited in {wall_s:.2f}s wall "
        f"({manifest['parallel_speedup']:.2f}x) -> {MANIFEST_PATH}"
    )
    return 0


if __name__ == "__main__":
    if "--worker" in sys.argv:
        idx = sys.argv.index("--worker")
        run_worker(sys.argv[idx + 1], Path(sys.argv[idx + 2]))
    else:
        raise SystemExit(run_orchestrator())
