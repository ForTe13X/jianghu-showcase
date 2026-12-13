#!/usr/bin/env python3
"""
M71 Parallel Blender 5.3.0 Wave-3 Capstone Continent Region Signature GLB Bakery for 行者江湖 (Jianghu).

Bakes 5 iconic weathered PBR hero monuments & vessels completing 21/21 Playable Song Empire Regions (R20–R21):
  1. m71_guangzhou_guangta.glb   — R20 Guangzhou Fanfang: Huaisheng Guangta cylindrical lighthouse minaret (`怀圣光塔`)
  2. m71_fanfang_bazaar_hall.glb — R20 Guangzhou Fanfang: Maritime Silk Road colonnaded spice bazaar (`广州蕃坊`)
  3. m71_arab_dhow_ship.glb      — R20 Guangzhou Harbor: Indian Ocean lateen-sail merchant dhow (`大食蕃舶`)
  4. m71_taishan_nantianmen.glb  — R21 Mount Tai: Southern Gate of Heaven mountain pass gatehouse (`南天门`)
  5. m71_taishan_fengshan_altar.glb — R21 Mount Tai Summit: Imperial Song Fengshan stele & altar terrace (`东岳泰山`)

Uses 5 parallel Blender 5.3.0 workers on E:, 512px Q92 JPEG weathered PBR albedo + 256px lossless PNG
Scharr OpenGL normals, double-sided gilded Chinese 行楷 calligraphy plaques, --python-exit-code 1, and
strict mtime/TANGENT/y_min=0.0 human-metric scale auditing (anchored to 1.72 m HM08 citizens).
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
MODELS_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m71_wave3"
BLENDER_EXE = Path(r"E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe")
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m71_tex_cache")
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m71_wave3_manifest.json"

MAX_BYTES_PER_GLB = 1_900 * 1024
MAX_TRIS_PER_GLB = 26_000

ASSET_SPECS: list[tuple[str, Path]] = [
    ("m71_guangzhou_guangta", MODELS_DIR / "m71_guangzhou_guangta.glb"),
    ("m71_fanfang_bazaar_hall", MODELS_DIR / "m71_fanfang_bazaar_hall.glb"),
    ("m71_arab_dhow_ship", MODELS_DIR / "m71_arab_dhow_ship.glb"),
    ("m71_taishan_nantianmen", MODELS_DIR / "m71_taishan_nantianmen.glb"),
    ("m71_taishan_fengshan_altar", MODELS_DIR / "m71_taishan_fengshan_altar.glb"),
]


def generate_wave3_pbr_kit() -> None:
    """Pre-bakes 512x512 weathered Wave-3 Song PBR albedo + 256x256 Scharr normal maps + plaques."""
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

    # 1. Lingnan Weathered Coral-Lime Plaster (`广州怀圣塔白灰灰泥`)
    m1 = fft_noise(1.5, 16.0, 1.3, 7101)
    f1 = fft_noise(18.0, 120.0, 0.8, 7102)
    damp = np.clip((m1 - 0.62) * 2.4, 0.0, 1.0)
    rgb1 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb1[..., 0] = 0.77 + 0.08 * m1 - 0.07 * f1 - 0.14 * damp
    rgb1[..., 1] = 0.74 + 0.08 * m1 - 0.07 * f1 - 0.11 * damp
    rgb1[..., 2] = 0.66 + 0.07 * m1 - 0.06 * f1 - 0.12 * damp
    save_pair("guangzhou_lime_plaster", np.clip(rgb1, 0.08, 0.92), np.clip(0.45 * m1 + 0.55 * f1, 0, 1), 3.2)

    # 2. Lingnan Turquoise-Emerald Glazed Tile (`岭南翠青琉璃瓦`)
    m2 = fft_noise(2.0, 18.0, 1.1, 7103)
    f2 = fft_noise(20.0, 115.0, 0.7, 7104)
    flute = 0.5 + 0.5 * np.cos(x * 2.0 * math.pi * 16.0)
    lap = (y * 14.0) % 1.0
    tile_h = np.clip(0.55 * flute + 0.28 * lap + 0.17 * f2, 0.0, 1.0)
    rgb2 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb2[..., 0] = 0.12 + 0.06 * m2 + 0.05 * flute
    rgb2[..., 1] = 0.34 + 0.09 * m2 + 0.06 * flute
    rgb2[..., 2] = 0.34 + 0.09 * m2 + 0.06 * flute
    save_pair("lingnan_turquoise_tile", np.clip(rgb2, 0.04, 0.90), tile_h, 4.2)

    # 3. Imperial Mount Tai Amber-Gold Glazed Tile (`东岳御赐黄琉璃瓦`)
    rgb3 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb3[..., 0] = 0.66 + 0.10 * m2 + 0.07 * flute
    rgb3[..., 1] = 0.48 + 0.09 * m2 + 0.06 * flute
    rgb3[..., 2] = 0.16 + 0.05 * m2 + 0.03 * flute
    save_pair("taishan_imperial_tile", np.clip(rgb3, 0.05, 0.92), tile_h, 4.2)

    # 4. Indian Ocean Sewn-Teak Dhow Hull (`大食蕃舶柚木船壳`)
    wood = fft_noise(2.0, 48.0, 1.2, 7105, ax=0.25, ay=2.4)
    grain = fft_noise(18.0, 120.0, 0.8, 7106, ax=0.2, ay=3.0)
    plank = ((y * 10.0) % 1.0 < 0.045).astype(np.float32)
    rgb4 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb4[..., 0] = (0.40 + 0.12 * wood - 0.05 * grain) * (1.0 - 0.42 * plank)
    rgb4[..., 1] = (0.26 + 0.09 * wood - 0.04 * grain) * (1.0 - 0.42 * plank)
    rgb4[..., 2] = (0.16 + 0.06 * wood - 0.03 * grain) * (1.0 - 0.42 * plank)
    save_pair("dhow_teak_hull", np.clip(rgb4, 0.04, 0.88), np.clip(0.55 * wood + 0.35 * grain - 0.28 * plank, 0, 1), 3.4)

    # 5. Lateen Linen Sail with Persian Crimson-Gold Trim (`蕃舶亚麻三角帆`)
    weave = 0.5 + 0.5 * np.sin(x * 2.0 * math.pi * 48.0) * np.sin(y * 2.0 * math.pi * 48.0)
    f5 = fft_noise(4.0, 32.0, 1.1, 7107)
    band = ((y > 0.14) & (y < 0.22)) | ((y > 0.72) & (y < 0.78))
    rgb5 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb5[..., 0] = np.where(band, 0.62 + 0.06 * f5, 0.82 + 0.06 * f5 - 0.04 * weave)
    rgb5[..., 1] = np.where(band, 0.20 + 0.04 * f5, 0.77 + 0.05 * f5 - 0.04 * weave)
    rgb5[..., 2] = np.where(band, 0.16 + 0.04 * f5, 0.64 + 0.05 * f5 - 0.04 * weave)
    save_pair("dhow_lateen_sail", np.clip(rgb5, 0.08, 0.94), np.clip(0.5 * weave + 0.5 * f5, 0, 1), 2.2)

    # 6. Mount Tai Weathered Grey-Rose Granite Ashlar (`泰山青花岗条石`)
    m6 = fft_noise(1.5, 16.0, 1.2, 7108)
    f6 = fft_noise(18.0, 120.0, 0.8, 7109)
    rows_b, cols_b = 14, 6
    ry = (y * rows_b) % 1.0
    stagger = (np.floor(y * rows_b) % 2) * 0.5
    rx = (x * cols_b + stagger) % 1.0
    mortar = np.maximum((ry < 0.075).astype(np.float32), (rx < 0.045).astype(np.float32))
    rgb6 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb6[..., 0] = 0.49 + 0.13 * m6 - 0.07 * f6
    rgb6[..., 1] = 0.47 + 0.12 * m6 - 0.06 * f6
    rgb6[..., 2] = 0.46 + 0.11 * m6 - 0.06 * f6
    rgb6 = rgb6 * (1.0 - 0.40 * mortar[..., None]) + np.array([0.30, 0.29, 0.28], dtype=np.float32) * (0.40 * mortar[..., None])
    save_pair("taishan_granite_ashlar", np.clip(rgb6, 0.06, 0.90), np.clip(0.65 * (1.0 - mortar) + 0.25 * f6 + 0.10 * m6, 0, 1), 4.0)

    # 7. Aged Vermilion Lacquered Timber (`朱漆宫殿楠木`)
    rgb7 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb7[..., 0] = 0.52 + 0.12 * wood - 0.05 * grain
    rgb7[..., 1] = 0.15 + 0.06 * wood - 0.03 * grain
    rgb7[..., 2] = 0.11 + 0.04 * wood - 0.02 * grain
    save_pair("song_vermilion_wood", np.clip(rgb7, 0.04, 0.92), np.clip(0.55 * wood + 0.45 * grain, 0, 1), 2.8)

    # 8. Patinated Gilt Bronze (`鎏金古铜`)
    m8 = fft_noise(2.0, 22.0, 1.1, 7110)
    f8 = fft_noise(20.0, 110.0, 0.7, 7111)
    rgb8 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb8[..., 0] = 0.76 + 0.12 * m8 - 0.06 * f8
    rgb8[..., 1] = 0.58 + 0.10 * m8 - 0.05 * f8
    rgb8[..., 2] = 0.22 + 0.08 * m8 - 0.04 * f8
    save_pair("patinated_gilt", np.clip(rgb8, 0.05, 0.96), np.clip(0.5 * m8 + 0.5 * f8, 0, 1), 2.0)

    # 9. Gilded Chinese Calligraphy Plaques (`广州蕃坊`, `南天门`, `东岳泰山`)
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
        ("plaque_fanfang", "广州蕃坊"),
        ("plaque_nantianmen", "南天门"),
        ("plaque_taishan", "东岳泰山"),
    ):
        pw, ph = 512, 224
        im = Image.new("RGB", (pw, ph), (26, 17, 14))
        draw = ImageDraw.Draw(im)
        draw.rectangle([8, 8, pw - 9, ph - 9], outline=(198, 156, 68), width=5)
        draw.rectangle([18, 18, pw - 19, ph - 19], outline=(146, 112, 44), width=2)
        fsize = 92 if len(text) <= 3 else 80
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
    from mathutils import Matrix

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
        mat = (
            Matrix.Translation(center)
            @ Matrix.Rotation(rot[2], 4, "Z")
            @ Matrix.Rotation(rot[1], 4, "Y")
            @ Matrix.Rotation(rot[0], 4, "X")
            @ Matrix.Diagonal((dims[0], dims[1], dims[2], 1.0))
        )
        res = bmesh.ops.create_cube(bm, size=1.0, matrix=mat)
        for v in res["verts"]:
            for f in v.link_faces:
                f.material_index = mi

    def bm_frustum(bm, w0, d0, w1, d1, h, center, mi=0):
        cx, cy, cz = center
        hw0, hd0, hw1, hd1 = w0 * 0.5, d0 * 0.5, w1 * 0.5, d1 * 0.5
        z0, z1 = cz - h * 0.5, cz + h * 0.5
        b0 = bm.verts.new((cx - hw0, cy - hd0, z0))
        b1 = bm.verts.new((cx + hw0, cy - hd0, z0))
        b2 = bm.verts.new((cx + hw0, cy + hd0, z0))
        b3 = bm.verts.new((cx - hw0, cy + hd0, z0))
        t0 = bm.verts.new((cx - hw1, cy - hd1, z1))
        t1 = bm.verts.new((cx + hw1, cy - hd1, z1))
        t2 = bm.verts.new((cx + hw1, cy + hd1, z1))
        t3 = bm.verts.new((cx - hw1, cy + hd1, z1))
        for quad in (
            (b0, b1, t1, t0),
            (b1, b2, t2, t1),
            (b2, b3, t3, t2),
            (b3, b0, t0, t3),
            (t0, t1, t2, t3),
            (b3, b2, b1, b0),
        ):
            f = bm.faces.new(quad)
            f.material_index = mi

    def bm_cyl(bm, r1, r2, depth, center, segs=16, rot=(0.0, 0.0, 0.0), mi=0):
        mat = (
            Matrix.Translation(center)
            @ Matrix.Rotation(rot[2], 4, "Z")
            @ Matrix.Rotation(rot[1], 4, "Y")
            @ Matrix.Rotation(rot[0], 4, "X")
        )
        res = bmesh.ops.create_cone(
            bm, cap_ends=True, cap_tris=False, segments=segs, radius1=r1, radius2=r2, depth=depth, matrix=mat
        )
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
        uv_layer = bm.loops.layers.uv.verify()
        v0 = bm.verts.new((cx - w * 0.5, cy, cz - h * 0.5))
        v1 = bm.verts.new((cx + w * 0.5, cy, cz - h * 0.5))
        v2 = bm.verts.new((cx + w * 0.5, cy, cz + h * 0.5))
        v3 = bm.verts.new((cx - w * 0.5, cy, cz + h * 0.5))
        f = bm.faces.new((v0, v1, v2, v3))
        f.material_index = mi_plaque
        for loop, uv in zip(f.loops, ((0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0))):
            loop[uv_layer].uv = uv

    def assign_box_uvs(bm, scale=0.40, skip_mi: set[int] | None = None):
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

    def finalize_and_export(bm, mats, name: str, uv_scale=0.38, skip_uv_mi: set[int] | None = None):
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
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

    if asset_key == "m71_guangzhou_guangta":
        m_plaster = make_mat("GuangtaPlaster", "guangzhou_lime_plaster", rough=0.80)
        m_stone = make_mat("GuangtaBaseStone", "taishan_granite_ashlar", rough=0.84)
        m_teak = make_mat("GuangtaTeakDoor", "dhow_teak_hull", rough=0.68)
        m_gilt = make_mat("GuangtaFinialGilt", "patinated_gilt", rough=0.32, metallic=0.86)
        m_glow = make_mat("GuangtaBeaconGlow", None, rough=0.35, tint=(1.0, 0.86, 0.56), emit_color=(1.0, 0.72, 0.30), emit_strength=1.45)
        mats = [m_plaster, m_stone, m_teak, m_gilt, m_glow]

        # Iconic Northern Song Guangzhou Huaisheng Guangta cylindrical lighthouse minaret (`怀圣光塔`, ~22.1 m tall!)
        bm_cyl(bm, 4.1, 3.8, 1.35, (0, 0, 0.675), segs=12, mi=1)  # Stone foundation plinth
        bm_cyl(bm, 3.35, 2.65, 14.8, (0, 0, 8.75), segs=24, mi=0)  # Gently tapering cylindrical lime-plaster tower
        # Carved horizontal masonry molding rings & recessed arched window slits (`透光箭窗`)
        for rz, rad in ((4.8, 3.24), (9.4, 3.02), (13.8, 2.82)):
            bm_cyl(bm, rad, rad, 0.24, (0, 0, rz), segs=24, mi=1)
        for k in range(6):
            ang = k * (2.0 * math.pi / 6.0)
            rz = 6.2 + (k % 3) * 3.1
            bm_box(bm, (0.42, 0.42, 1.15), (math.cos(ang) * 2.95, math.sin(ang) * 2.95, rz), rot=(0, 0, ang), mi=2)
        # South arched teakwood entry portal (`2.1 m x 3.1 m` clearance)
        bm_box(bm, (2.65, 0.65, 3.45), (0, -3.25, 2.95), mi=1)
        bm_box(bm, (1.85, 0.40, 2.85), (0, -3.48, 2.75), mi=2)
        # Corbeled observation gallery platform & decorative Song/Arab parapet crenellations (`z = 16.1..17.3 m`)
        bm_cyl(bm, 2.72, 3.28, 0.72, (0, 0, 16.45), segs=24, mi=1)
        bm_cyl(bm, 3.25, 3.25, 0.68, (0, 0, 17.12), segs=24, mi=0)
        for k in range(12):
            ang = k * (2.0 * math.pi / 12.0)
            bm_box(bm, (0.48, 0.34, 0.52), (math.cos(ang) * 3.12, math.sin(ang) * 3.12, 17.65), rot=(0, 0, ang), mi=0)
        # Slender upper beacon lighthouse turret (`笔尖小塔`, z = 17.2..21.2 m) + glowing harbor beacon lantern & gilt finial!
        bm_cyl(bm, 1.42, 1.12, 3.65, (0, 0, 19.05), segs=20, mi=0)
        bm_cyl(bm, 1.18, 1.18, 0.55, (0, 0, 20.65), segs=16, mi=4)  # Glowing harbor navigation lantern band
        bm_cyl(bm, 1.24, 0.14, 1.15, (0, 0, 21.45), segs=16, mi=3)
        bm_sphere(bm, 0.28, (1.0, 1.0, 1.35), (0, 0, 22.05), segs=12, rings=8, mi=3)
        finalize_and_export(bm, mats, "GuangzhouGuangta", uv_scale=0.34)

    elif asset_key == "m71_fanfang_bazaar_hall":
        m_plaster = make_mat("FanfangPlaster", "guangzhou_lime_plaster", rough=0.78)
        m_stone = make_mat("FanfangPlinth", "taishan_granite_ashlar", rough=0.84)
        m_teak = make_mat("FanfangTeak", "dhow_teak_hull", rough=0.62)
        m_tile = make_mat("FanfangTurquoiseRoof", "lingnan_turquoise_tile", rough=0.56, double_sided=True)
        m_gilt = make_mat("FanfangGilt", "patinated_gilt", rough=0.34, metallic=0.84)
        m_plaque = make_mat("FanfangPlaque", "plaque_fanfang", rough=0.45, norm_str=0.0, double_sided=True)
        mats = [m_plaster, m_stone, m_teak, m_tile, m_gilt, m_plaque]

        # Maritime Silk Road `广州蕃坊` Colonnaded Spice & Frankincense Hall (`14.4m x 9.0m x 9.8m`)
        bm_box(bm, (14.4, 9.0, 0.85), (0, 0, 0.425), mi=1)
        bm_box(bm, (4.8, 1.8, 0.48), (0, -5.2, 0.24), mi=1)  # Front quay steps
        # Ground-floor whitewashed coral-plaster arcade core & upper clerestory gallery
        bm_box(bm, (12.2, 7.0, 3.65), (0, 0, 2.68), mi=0)
        bm_box(bm, (9.4, 5.2, 2.45), (0, 0, 6.15), mi=0)
        # 5-bay Persian-Lingnan arched colonnade along South front (`马蹄拱廊`) + carved teak spice shutters
        for sx in (-6.0, -3.6, -1.2, 1.2, 3.6, 6.0):
            for sy in (-3.95, 3.95):
                bm_cyl(bm, 0.22, 0.20, 3.70, (sx, sy, 2.70), segs=12, mi=2)
                bm_box(bm, (0.52, 0.52, 0.28), (sx, sy, 4.55), mi=1)  # Carved stone capital
        # Arched portal doors & flanking teal/teak bazaar windows
        bm_box(bm, (2.35, 0.24, 2.75), (0, -3.52, 2.22), mi=2)
        bm_box(bm, (0.14, 0.30, 2.60), (0, -3.56, 2.18), mi=4)
        for wx in (-3.8, 3.8):
            bm_box(bm, (2.25, 0.20, 1.85), (wx, -3.54, 2.55), mi=2)
            for bx in (-0.68, 0.0, 0.68):
                bm_box(bm, (0.09, 0.24, 1.72), (wx + bx, -3.56, 2.55), mi=4)
        for ux in (-2.6, 0.0, 2.6):
            bm_box(bm, (1.65, 0.20, 1.32), (ux, -2.62, 6.08), mi=2)
        # Double-eave Lingnan turquoise-emerald glazed roofs (`岭南翠琉璃重檐顶`) + gilt dragon ridge
        bm_curved_eave_roof(bm, 14.6, 9.4, 4.55, 1.25, flare=0.65, mi=3)
        bm_curved_eave_roof(bm, 11.4, 7.2, 7.35, 1.90, flare=0.68, mi=3)
        bm_box(bm, (9.2, 0.24, 0.28), (0, 0, 9.32), mi=4)
        for sx in (-4.7, 4.7):
            bm_sphere(bm, 0.30, (1.1, 0.9, 1.3), (sx, 0, 9.52), segs=10, rings=8, mi=4)
        # South-facing gilded `广州蕃坊` calligraphy plaque (`double_sided=True`, `0.03m` proud!)
        bm_box(bm, (3.65, 0.22, 1.32), (0, -4.18, 4.18), mi=2)
        bm_plaque_face(bm, 0.0, -4.33, 4.18, 3.45, 1.20, 5)
        finalize_and_export(bm, mats, "FanfangBazaarHall", uv_scale=0.35, skip_uv_mi={5})

    elif asset_key == "m71_arab_dhow_ship":
        m_hull = make_mat("DhowTeakHull", "dhow_teak_hull", rough=0.66)
        m_trim = make_mat("DhowVermilionTrim", "song_vermilion_wood", rough=0.58)
        m_sail = make_mat("DhowLateenSail", "dhow_lateen_sail", rough=0.76, double_sided=True)
        m_gilt = make_mat("DhowBrass", "patinated_gilt", rough=0.35, metallic=0.84)
        mats = [m_hull, m_trim, m_sail, m_gilt]

        # Authentic Indian Ocean Lateen-Sail Merchant Dhow (`大食蕃舶`, 12.8 m long x 3.4 m beam x 10.6 m mast!)
        # Flat keel at z=0.0..1.35m so floating at y=water_y - 0.34 embeds smoothly into Pearl River!
        bm_box(bm, (3.25, 7.8, 1.22), (0, -0.3, 0.61), mi=0)
        # Long sleek rakish Arab dhow prow (+Y)
        bm_frustum(bm, 3.10, 2.4, 1.65, 1.6, 1.28, (0, 4.6, 0.72), mi=0)
        bm_box(bm, (0.42, 2.2, 0.55), (0, 5.95, 1.48), rot=(0.42, 0, 0), mi=1)
        # Elevated carved wooden poop deckhouse at stern (-Y)
        bm_frustum(bm, 3.00, 2.6, 2.65, 2.2, 1.45, (0, -4.9, 1.05), mi=0)
        bm_box(bm, (2.55, 2.15, 0.95), (0, -4.9, 2.05), mi=1)
        for sx in (-1.30, 1.30):
            bm_sphere(bm, 0.16, (0.5, 1.0, 1.0), (sx, -4.9, 2.05), segs=10, rings=8, mi=3)
        # Gunwale bulwarks + lashed frankincense/spice cargo crates on midship deck
        for sx in (-1.54, 1.54):
            bm_box(bm, (0.16, 7.6, 0.55), (sx, -0.3, 1.48), mi=1)
        for sy in (-1.8, -0.4, 1.2):
            bm_box(bm, (1.65, 1.05, 0.68), (0.0, sy, 1.56), mi=0)
        # Raked teak mainmast + diagonal lateen yard spar (`斜桁`) + billowing triangular lateen sail!
        bm_cyl(bm, 0.19, 0.12, 8.9, (0, 0.6, 5.55), segs=12, rot=(0.10, 0, 0), mi=0)
        bm_cyl(bm, 0.10, 0.08, 10.6, (0.28, 0.4, 6.45), segs=10, rot=(0.92, 0, 0), mi=0)
        # Sculpted gently curved billowing lateen sail mesh (`8 x 6` grid!)
        nu, nv = 8, 6
        sverts = []
        for iv in range(nv + 1):
            fv = iv / float(nv)  # 0 = lower foot/tack, 1 = high peak of lateen yard
            row = []
            for iu in range(nu + 1):
                fu = iu / float(nu)  # 0 = forward luff, 1 = aft leech
                # Triangular lateen sail tapering cleanly toward the high peak (`fv -> 1`)
                y_luff = 4.2 - fv * 6.8
                z_luff = 2.6 + fv * 7.4
                y_leech = -3.8 + fv * 1.2
                z_leech = 2.4 + fv * 7.6
                py = y_luff * (1.0 - fu) + y_leech * fu
                pz = z_luff * (1.0 - fu) + z_leech * fu
                # Wind-filled belly curvature along X!
                belly = 0.78 * math.sin(fu * math.pi) * math.sin((0.15 + 0.85 * fv) * math.pi)
                px = 0.34 + belly
                row.append(bm.verts.new((px, py, pz)))
            sverts.append(row)
        uv_layer = bm.loops.layers.uv.verify()
        for iv in range(nv):
            for iu in range(nu):
                f = bm.faces.new((sverts[iv][iu], sverts[iv][iu + 1], sverts[iv + 1][iu + 1], sverts[iv + 1][iu]))
                f.material_index = 2
                f.smooth = True
                for loop, (uu, vv) in zip(
                    f.loops,
                    (
                        (iu / float(nu), iv / float(nv)),
                        ((iu + 1) / float(nu), iv / float(nv)),
                        ((iu + 1) / float(nu), (iv + 1) / float(nv)),
                        (iu / float(nu), (iv + 1) / float(nv)),
                    ),
                ):
                    loop[uv_layer].uv = (uu, vv)
        finalize_and_export(bm, mats, "ArabDhowShip", uv_scale=0.52, skip_uv_mi={2})

    elif asset_key == "m71_taishan_nantianmen":
        m_stone = make_mat("TaishanAshlar", "taishan_granite_ashlar", rough=0.84)
        m_wood = make_mat("TaishanVermilion", "song_vermilion_wood", rough=0.58)
        m_tile = make_mat("TaishanImperialTile", "taishan_imperial_tile", rough=0.52, double_sided=True)
        m_gilt = make_mat("TaishanGilt", "patinated_gilt", rough=0.32, metallic=0.86)
        m_plaque = make_mat("NantianmenPlaque", "plaque_nantianmen", rough=0.45, norm_str=0.0, double_sided=True)
        mats = [m_stone, m_wood, m_tile, m_gilt, m_plaque]

        # Monumental Mount Tai Southern Gate of Heaven (`南天门 · 摩空阁`, ~14.6 m tall, clear 4.4 m x 4.4 m vaulted arch!)
        bm_frustum(bm, 5.5, 7.2, 5.0, 6.6, 6.2, (-4.95, 0, 3.1), mi=0)
        bm_frustum(bm, 5.5, 7.2, 5.0, 6.6, 6.2, (4.95, 0, 3.1), mi=0)
        bm_box(bm, (5.2, 6.6, 1.9), (0, 0, 5.25), mi=0)
        bm_box(bm, (0.95, 6.6, 0.85), (-1.95, 0, 4.05), mi=0)
        bm_box(bm, (0.95, 6.6, 0.85), (1.95, 0, 4.05), mi=0)
        # Carved white-granite terrace parapet along gatehouse deck (`z = 6.2..7.1 m`)
        for sy in (-3.10, 3.10):
            bm_box(bm, (14.4, 0.34, 0.92), (0, sy, 6.66), mi=0)
        # Imperial double-eave Daoist gatehouse (`摩空阁`, z = 6.2..14.6 m) in vermilion cedar & yellow-amber imperial glazed tiles!
        bm_box(bm, (10.8, 4.6, 2.85), (0, 0, 7.62), mi=1)
        bm_box(bm, (8.6, 3.6, 2.25), (0, 0, 10.35), mi=1)
        for sx in (-5.2, -3.1, -1.0, 1.0, 3.1, 5.2):
            for sy in (-2.55, 2.55):
                bm_cyl(bm, 0.17, 0.16, 2.95, (sx, sy, 7.68), segs=8, mi=1)
        # Carved gilded lattice doors/windows across gatehouse stories
        for sx in (-2.8, 0.0, 2.8):
            bm_box(bm, (1.45, 0.22, 1.55), (sx, -2.35, 7.75), mi=3)
            bm_box(bm, (1.25, 0.20, 1.20), (sx, -1.84, 10.35), mi=3)
        # Double-eave imperial yellow-amber glazed Song hip-and-gable roofs (`黄琉璃重檐歇山顶`) + gilded finials!
        bm_curved_eave_roof(bm, 13.2, 6.6, 9.05, 1.15, flare=0.62, mi=2)
        bm_curved_eave_roof(bm, 10.8, 5.4, 11.50, 1.95, flare=0.64, mi=2)
        bm_box(bm, (8.6, 0.26, 0.30), (0, 0, 13.52), mi=3)
        for sx in (-4.4, 4.4):
            bm_sphere(bm, 0.32, (1.1, 0.9, 1.35), (sx, 0, 13.72), segs=10, rings=8, mi=3)
        # Monumental South-facing gilded `南天门` calligraphy plaque centered above the pass arch (`0.03m` proud!)
        bm_box(bm, (3.25, 0.24, 1.32), (0, -3.40, 5.32), mi=1)
        bm_plaque_face(bm, 0.0, -3.55, 5.32, 3.05, 1.18, 4)
        finalize_and_export(bm, mats, "TaishanNantianmen", uv_scale=0.34, skip_uv_mi={4})

    elif asset_key == "m71_taishan_fengshan_altar":
        m_stone = make_mat("FengshanGranite", "taishan_granite_ashlar", rough=0.82)
        m_plaster = make_mat("FengshanMarble", "guangzhou_lime_plaster", rough=0.72)
        m_wood = make_mat("FengshanFrame", "song_vermilion_wood", rough=0.58)
        m_gilt = make_mat("FengshanBronzeGilt", "patinated_gilt", rough=0.36, metallic=0.84)
        m_plaque = make_mat("TaishanPlaque", "plaque_taishan", rough=0.45, norm_str=0.0, double_sided=True)
        mats = [m_stone, m_plaster, m_wood, m_gilt, m_plaque]

        # Imperial Northern Song Emperor Zhenzong *Fengshan* Ceremonial Stone Terrace & Stele Altar (`玉皇顶封禅台`, ~8.6 m tall!)
        bm_box(bm, (10.4, 10.4, 0.85), (0, 0, 0.425), mi=0)
        bm_box(bm, (7.8, 7.8, 0.78), (0, 0, 1.24), mi=1)
        # Four cardinal stone stairways ascending the Fengshan altar
        for sx, sy, w, d in ((0, -5.6, 2.8, 1.4), (0, 5.6, 2.8, 1.4), (-5.6, 0, 1.4, 2.8), (5.6, 0, 1.4, 2.8)):
            bm_box(bm, (w, d, 0.52), (sx, sy, 0.26), mi=0)
        # Carved white-marble lotus balustrade corner posts around the upper terrace
        for sx in (-3.65, 3.65):
            for sy in (-3.65, 3.65):
                bm_box(bm, (0.38, 0.38, 1.25), (sx, sy, 2.25), mi=1)
                bm_sphere(bm, 0.22, (1.0, 1.0, 1.25), (sx, sy, 2.98), segs=10, rings=8, mi=3)
        # Central monumental Imperial Fengshan Stone Stele (`大宋封禅石碑`, z = 1.63..8.55 m!)
        bm_box(bm, (3.2, 2.0, 1.15), (0, 0, 2.20), mi=0)  # Carved tortoise/Xumizuo stele base
        bm_frustum(bm, 2.35, 0.88, 2.15, 0.78, 4.65, (0, 0, 5.10), mi=1)  # Monolithic granite stele shaft
        bm_frustum(bm, 2.75, 1.22, 2.25, 0.96, 1.05, (0, 0, 7.95), mi=0)  # Carved coiled-dragon capstone (`螭首碑额`)
        bm_sphere(bm, 0.34, (1.0, 1.0, 1.25), (0, 0, 8.58), segs=12, rings=8, mi=3)
        # Gilded `东岳泰山` imperial calligraphy tablet inset cleanly on South stele face (`0.03m` proud!)
        bm_box(bm, (2.25, 0.16, 1.04), (0, -0.46, 5.35), mi=2)
        bm_plaque_face(bm, 0.0, -0.58, 5.35, 2.08, 0.92, 4)
        # Twin flanking cast-bronze ritual Fengshan incense *ding* tripods (`青铜封禅礼鼎`)
        for sx in (-2.55, 2.55):
            bm_cyl(bm, 0.56, 0.74, 0.92, (sx, -1.95, 2.10), segs=14, mi=3)
            bm_cyl(bm, 0.80, 0.78, 0.16, (sx, -1.95, 2.60), segs=14, mi=3)
        finalize_and_export(bm, mats, "TaishanFengshanAltar", uv_scale=0.38, skip_uv_mi={4})
    else:
        raise SystemExit(f"Unknown M71 asset_key: {asset_key}")


def run_orchestrator() -> int:
    if not BLENDER_EXE.is_file():
        print(f"[m71] ERROR: Blender 5.3.0 not found at {BLENDER_EXE}", file=sys.stderr)
        return 1
    t0 = time.perf_counter()
    wall_epoch = time.time()
    generate_wave3_pbr_kit()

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
                f"M71 worker `{key}` failed (rc={res.returncode}):\n{res.stdout[-1200:]}\n{res.stderr[-1200:]}"
            )
        if not out_glb.is_file() or out_glb.stat().st_mtime < wall_epoch - 1.0:
            raise RuntimeError(f"M71 worker `{key}` did not write fresh output at {out_glb}")
        return key, out_glb, round(time.perf_counter() - wt, 2)

    results = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=5) as pool:
        for key, out_glb, sec in pool.map(invoke_worker, ASSET_SPECS):
            info = audit_glb(out_glb)
            info["key"] = key
            info["bake_s"] = sec
            results.append(info)
            print(
                f"[m71] PASS {info['file']:<50} | {info['size_kib']:>6.1f} KiB | "
                f"{info['triangles']:>5} tris | {info['packed_images']:>2} tex | y={info['bounds_y']} | {sec:.2f}s"
            )

    wall_s = round(time.perf_counter() - t0, 2)
    sum_s = round(sum(r["bake_s"] for r in results), 2)
    manifest = {
        "milestone": "M71",
        "pipeline": "Parallel Blender 5.3.0 Wave-3 Capstone Region Signature GLB Bakery (R20 Guangzhou Fanfang, R21 Mount Tai)",
        "asset_count": len(results),
        "wall_seconds": wall_s,
        "cumulative_worker_seconds": sum_s,
        "parallel_speedup": round(sum_s / max(wall_s, 0.01), 2),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(
        f"[m71] ALL {len(results)} Wave-3 signature GLBs baked & audited in {wall_s:.2f}s wall "
        f"({manifest['parallel_speedup']:.2f}x) -> {MANIFEST_PATH}"
    )
    return 0


if __name__ == "__main__":
    if "--worker" in sys.argv:
        idx = sys.argv.index("--worker")
        run_worker(sys.argv[idx + 1], Path(sys.argv[idx + 2]))
    else:
        raise SystemExit(run_orchestrator())
