#!/usr/bin/env python3
"""
M70 Parallel Blender 5.3.0 Wave-2 Continent Region Signature GLB Bakery for 行者江湖 (Jianghu).

Bakes 6 iconic weathered PBR hero monuments/structures for Expansion Wave 2 (R17–R19):
  1. m70_longmen_buddha_niche.glb — R17 Luoyang Longmen: Carved limestone Vairocana cliff grotto (`龙门伊阙`)
  2. m70_peony_garden_pavilion.glb — R17 Luoyang Royal Peony Garden: Octagonal double-eave Song pavilion (`国色天香`)
  3. m70_yangzhou_24bridge.glb     — R18 Yangzhou: White-marble single-arch Song moon bridge (`二十四桥`)
  4. m70_canal_lock_gate.glb       — R18 Yangzhou Grand Canal: Northern Song pound-lock timber-stone sluice (`漕运船闸`)
  5. m70_yanyun_fortress_gate.glb  — R19 Yanyun Frontier: Ashlar mountain pass fortress arch & watchtower (`居庸雄关`)
  6. m70_frontier_beacon_tower.glb — R19 Yanyun Frontier: Tapered brick-and-stone signal beacon tower (`烽燧台`)

Uses 6 parallel Blender 5.3.0 workers on E:, 512px Q92 JPEG weathered PBR albedo + 256px lossless PNG
Scharr OpenGL normals, gilded Chinese 行楷 calligraphy plaques, --python-exit-code 1, and strict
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
MODELS_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m70_wave2"
BLENDER_EXE = Path(r"E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe")
TEX_CACHE_DIR = Path(r"E:\tmp\jianghu\m70_tex_cache")
MANIFEST_PATH = REPO_ROOT / "rust" / "assets" / "models" / "m70_wave2_manifest.json"

MAX_BYTES_PER_GLB = 1_900 * 1024
MAX_TRIS_PER_GLB = 26_000

ASSET_SPECS: list[tuple[str, Path]] = [
    ("m70_longmen_buddha_niche", MODELS_DIR / "m70_longmen_buddha_niche.glb"),
    ("m70_peony_garden_pavilion", MODELS_DIR / "m70_peony_garden_pavilion.glb"),
    ("m70_yangzhou_24bridge", MODELS_DIR / "m70_yangzhou_24bridge.glb"),
    ("m70_canal_lock_gate", MODELS_DIR / "m70_canal_lock_gate.glb"),
    ("m70_yanyun_fortress_gate", MODELS_DIR / "m70_yanyun_fortress_gate.glb"),
    ("m70_frontier_beacon_tower", MODELS_DIR / "m70_frontier_beacon_tower.glb"),
]


def generate_wave2_pbr_kit() -> None:
    """Pre-bakes 512x512 weathered Wave-2 Song PBR albedo + 256x256 Scharr normal maps + plaques."""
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

    # 1. Longmen Stratified Henan Limestone (`龙门灰青石灰岩`)
    strata = 0.5 + 0.5 * np.sin(y * 2.0 * math.pi * 12.0 + 1.9 * fft_noise(1.5, 11.0, 1.3, 7001))
    m1 = fft_noise(2.0, 18.0, 1.2, 7002)
    f1 = fft_noise(16.0, 120.0, 0.8, 7003, ax=0.6, ay=1.5)
    rgb1 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb1[..., 0] = 0.44 + 0.14 * strata + 0.08 * m1 - 0.07 * f1
    rgb1[..., 1] = 0.43 + 0.13 * strata + 0.08 * m1 - 0.07 * f1
    rgb1[..., 2] = 0.40 + 0.11 * strata + 0.07 * m1 - 0.06 * f1
    save_pair("longmen_limestone", np.clip(rgb1, 0.06, 0.90), np.clip(0.50 * strata + 0.25 * m1 + 0.25 * f1, 0, 1), 4.2)

    # 2. Carved Buddha Warm-Ochre Patinated Stone (`奉先寺彩绘风化佛岩`)
    m2 = fft_noise(1.5, 16.0, 1.3, 7004)
    f2 = fft_noise(18.0, 110.0, 0.7, 7005)
    rgb2 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb2[..., 0] = 0.56 + 0.12 * m2 - 0.06 * f2
    rgb2[..., 1] = 0.50 + 0.11 * m2 - 0.06 * f2
    rgb2[..., 2] = 0.40 + 0.09 * m2 - 0.05 * f2
    save_pair("buddha_carved_stone", np.clip(rgb2, 0.08, 0.92), np.clip(0.55 * m2 + 0.45 * f2, 0, 1), 3.0)

    # 3. Yangzhou White-Jade Bridge Marble (`扬州汉白玉桥石`)
    m3 = fft_noise(1.5, 14.0, 1.3, 7006)
    vein = np.abs(np.sin((x * 3.0 + y * 5.0 + 1.6 * m3) * math.pi))
    f3 = fft_noise(18.0, 115.0, 0.7, 7007)
    moss3 = np.clip((m3 - 0.68) * 3.2, 0.0, 1.0)
    rgb3 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb3[..., 0] = 0.74 + 0.10 * vein - 0.06 * f3 - 0.14 * moss3
    rgb3[..., 1] = 0.73 + 0.09 * vein - 0.06 * f3 - 0.06 * moss3
    rgb3[..., 2] = 0.69 + 0.08 * vein - 0.05 * f3 - 0.14 * moss3
    save_pair("yangzhou_marble", np.clip(rgb3, 0.10, 0.92), np.clip(0.45 * vein + 0.55 * f3, 0, 1), 2.8)

    # 4. Weathered Canal Lock Heavy Oak (`真州复闸重橡木`)
    wood = fft_noise(2.0, 48.0, 1.2, 7008, ax=0.25, ay=2.4)
    grain = fft_noise(18.0, 125.0, 0.8, 7009, ax=0.2, ay=3.0)
    plank_seam = ((x * 8.0) % 1.0 < 0.045).astype(np.float32)
    rgb4 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb4[..., 0] = (0.36 + 0.12 * wood - 0.05 * grain) * (1.0 - 0.45 * plank_seam)
    rgb4[..., 1] = (0.27 + 0.09 * wood - 0.04 * grain) * (1.0 - 0.45 * plank_seam)
    rgb4[..., 2] = (0.19 + 0.07 * wood - 0.03 * grain) * (1.0 - 0.45 * plank_seam)
    save_pair("canal_oak_timber", np.clip(rgb4, 0.04, 0.88), np.clip(0.55 * wood + 0.35 * grain - 0.30 * plank_seam, 0, 1), 3.4)

    # 5. Yanyun Frontier Fortress Grey Ashlar Masonry (`居庸关条石城砖`)
    m5 = fft_noise(1.5, 16.0, 1.2, 7010)
    f5 = fft_noise(18.0, 110.0, 0.7, 7011)
    rows_b, cols_b = 14, 6
    ry = (y * rows_b) % 1.0
    stagger = (np.floor(y * rows_b) % 2) * 0.5
    rx = (x * cols_b + stagger) % 1.0
    mortar = np.maximum((ry < 0.075).astype(np.float32), (rx < 0.045).astype(np.float32))
    rgb5 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb5[..., 0] = 0.42 + 0.13 * m5 - 0.07 * f5
    rgb5[..., 1] = 0.41 + 0.12 * m5 - 0.06 * f5
    rgb5[..., 2] = 0.39 + 0.11 * m5 - 0.06 * f5
    rgb5 = rgb5 * (1.0 - 0.42 * mortar[..., None]) + np.array([0.27, 0.26, 0.24], dtype=np.float32) * (0.42 * mortar[..., None])
    save_pair("yanyun_ashlar", np.clip(rgb5, 0.05, 0.90), np.clip(0.65 * (1.0 - mortar) + 0.25 * f5 + 0.10 * m5, 0, 1), 4.0)

    # 6. Northern Frontier Rammed-Earth & Brick Beacon (`燕云烽燧夯土青砖`)
    m6 = fft_noise(1.5, 15.0, 1.2, 7012)
    f6 = fft_noise(18.0, 115.0, 0.8, 7013)
    courses = 0.5 + 0.5 * np.sin(y * 2.0 * math.pi * 16.0)
    rgb6 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb6[..., 0] = 0.50 + 0.12 * m6 + 0.05 * courses - 0.07 * f6
    rgb6[..., 1] = 0.43 + 0.10 * m6 + 0.04 * courses - 0.06 * f6
    rgb6[..., 2] = 0.33 + 0.08 * m6 + 0.03 * courses - 0.05 * f6
    save_pair("frontier_beacon_brick", np.clip(rgb6, 0.06, 0.90), np.clip(0.45 * courses + 0.30 * m6 + 0.25 * f6, 0, 1), 3.8)

    # 7. Song Glazed Emerald-Slate Roof Tile (`碧青琉璃筒瓦`)
    m7 = fft_noise(2.0, 18.0, 1.1, 7014)
    f7 = fft_noise(20.0, 110.0, 0.7, 7015)
    flute = 0.5 + 0.5 * np.cos(x * 2.0 * math.pi * 16.0)
    lap = (y * 14.0) % 1.0
    tile_h = np.clip(0.55 * flute + 0.28 * lap + 0.17 * f7, 0.0, 1.0)
    rgb7 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb7[..., 0] = 0.15 + 0.07 * m7 + 0.05 * flute
    rgb7[..., 1] = 0.25 + 0.09 * m7 + 0.06 * flute
    rgb7[..., 2] = 0.24 + 0.08 * m7 + 0.06 * flute
    save_pair("song_emerald_tile", np.clip(rgb7, 0.04, 0.90), tile_h, 4.2)

    # 8. Song Charcoal-Slate Roof Tile (`黛青筒瓦`)
    rgb8 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb8[..., 0] = 0.19 + 0.08 * m7 + 0.05 * flute
    rgb8[..., 1] = 0.21 + 0.08 * m7 + 0.05 * flute
    rgb8[..., 2] = 0.24 + 0.08 * m7 + 0.06 * flute
    save_pair("song_slate_tile", np.clip(rgb8, 0.04, 0.90), tile_h, 4.2)

    # 9. Aged Vermilion Lacquered Cedar (`朱漆楠木`)
    rgb9 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb9[..., 0] = 0.50 + 0.13 * wood - 0.06 * grain
    rgb9[..., 1] = 0.15 + 0.06 * wood - 0.03 * grain
    rgb9[..., 2] = 0.11 + 0.04 * wood - 0.02 * grain
    save_pair("song_vermilion_wood", np.clip(rgb9, 0.04, 0.92), np.clip(0.55 * wood + 0.45 * grain, 0, 1), 2.8)

    # 10. Patinated Gilt Bronze (`鎏金古铜`)
    m10 = fft_noise(2.0, 22.0, 1.1, 7016)
    f10 = fft_noise(20.0, 110.0, 0.7, 7017)
    rgb10 = np.zeros((sz, sz, 3), dtype=np.float32)
    rgb10[..., 0] = 0.76 + 0.12 * m10 - 0.06 * f10
    rgb10[..., 1] = 0.58 + 0.10 * m10 - 0.05 * f10
    rgb10[..., 2] = 0.22 + 0.08 * m10 - 0.04 * f10
    save_pair("patinated_gilt", np.clip(rgb10, 0.05, 0.96), np.clip(0.5 * m10 + 0.5 * f10, 0, 1), 2.0)

    # 11. Gilded Chinese Calligraphy Plaques (`龙门伊阙`, `国色天香`, `二十四桥`, `漕运船闸`, `居庸雄关`)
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
        ("plaque_longmen", "龙门伊阙"),
        ("plaque_peony", "国色天香"),
        ("plaque_24bridge", "二十四桥"),
        ("plaque_canallock", "漕运船闸"),
        ("plaque_yanyun", "居庸雄关"),
    ):
        pw, ph = 512, 224
        im = Image.new("RGB", (pw, ph), (25, 17, 14))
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

    def bm_cyl(bm, r1, r2, depth, center, segs=12, rot=(0.0, 0.0, 0.0), mi=0):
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

    def assign_box_uvs(bm, scale=0.42, skip_mi: set[int] | None = None):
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

    if asset_key == "m70_longmen_buddha_niche":
        m_rock = make_mat("LongmenLimestone", "longmen_limestone", rough=0.88)
        m_buddha = make_mat("VairocanaStone", "buddha_carved_stone", rough=0.76)
        m_gilt = make_mat("LongmenHaloGilt", "patinated_gilt", rough=0.36, metallic=0.80)
        m_wood = make_mat("LongmenTimber", "song_vermilion_wood", rough=0.62)
        m_tile = make_mat("LongmenTile", "song_slate_tile", rough=0.68, double_sided=True)
        m_plaque = make_mat("LongmenPlaque", "plaque_longmen", rough=0.45, norm_str=0.0, double_sided=True)
        mats = [m_rock, m_buddha, m_gilt, m_wood, m_tile, m_plaque]

        # Stepped limestone terrace plinth + approach steps (`奉先寺石阶`)
        bm_box(bm, (16.4, 7.6, 0.90), (0, -0.4, 0.45), mi=0)
        bm_box(bm, (6.2, 1.8, 0.45), (0, -4.8, 0.225), mi=0)
        # Sculpted tapering Longmen cliff back wall + flanking deep-carved rock buttresses creating true grotto cavity!
        bm_frustum(bm, 16.8, 3.6, 14.2, 2.8, 15.2, (0, 2.1, 8.5), mi=0)
        bm_frustum(bm, 4.4, 4.8, 3.6, 3.8, 13.8, (-6.2, -0.2, 7.8), mi=0)
        bm_frustum(bm, 4.4, 4.8, 3.6, 3.8, 13.8, (6.2, -0.2, 7.8), mi=0)
        # Overhanging carved limestone grotto brow above Vairocana (`石窟穹顶岩檐`)
        bm_frustum(bm, 11.2, 4.2, 10.0, 3.2, 2.6, (0, -0.1, 14.3), mi=0)
        # Carved radiant stone & patinated-gilt mandorla halo behind Vairocana (`火焰纹背光`)
        bm_cyl(bm, 3.85, 3.85, 0.35, (0, 0.32, 7.4), segs=20, rot=(math.pi * 0.5, 0, 0), mi=0)
        bm_cyl(bm, 2.85, 2.85, 0.42, (0, 0.24, 8.3), segs=18, rot=(math.pi * 0.5, 0, 0), mi=2)
        # Monumental seated Vairocana Buddha (`卢舍那大佛`, completely unobstructed pedestal z=0.9..3.2, figure z=3.2..11.8!)
        bm_cyl(bm, 3.45, 3.10, 1.25, (0, -0.55, 1.52), segs=12, mi=0)  # Xumizuo base
        bm_cyl(bm, 2.90, 3.28, 0.95, (0, -0.55, 2.62), segs=14, mi=1)  # Double-lotus petals
        # Cross-legged meditative lap & flowing monastic robe folds
        bm_sphere(bm, 2.72, (1.16, 0.74, 0.50), (0, -0.82, 3.72), segs=16, rings=10, mi=1)
        bm_cyl(bm, 1.88, 1.50, 3.25, (0, -0.62, 5.75), segs=14, mi=1)  # Robed torso
        # Sculpted layered Tang monastic robe U-folds & sash across chest
        for dz, rad in ((5.15, 1.72), (5.85, 1.64), (6.55, 1.56)):
            bm_sphere(bm, rad, (1.02, 0.46, 0.16), (0, -1.28, dz), segs=14, rings=6, mi=1)
        bm_sphere(bm, 1.94, (1.18, 0.68, 0.62), (0, -0.62, 7.35), segs=14, rings=10, mi=1)  # Broad shoulders
        # Meditative folded arms & hands resting above lap
        for sx in (-1.58, 1.58):
            bm_cyl(bm, 0.48, 0.42, 2.35, (sx, -0.82, 5.85), segs=10, rot=(0.12, -sx * 0.16, 0), mi=1)
        bm_sphere(bm, 0.74, (1.48, 0.76, 0.65), (0, -1.65, 4.65), segs=12, rings=8, mi=1)
        # Serene neck, noble Tang/Song face, sculpted brow/nose/lips, elongated ears & spiral ushnisha crown (`肉髻`)
        bm_cyl(bm, 0.58, 0.52, 0.72, (0, -0.68, 8.38), segs=12, mi=1)
        bm_sphere(bm, 1.06, (0.86, 0.92, 1.18), (0, -0.78, 9.65), segs=16, rings=12, mi=1)
        bm_box(bm, (0.20, 0.24, 0.46), (0.0, -1.68, 9.68), mi=1)  # Sculpted nose bridge
        bm_box(bm, (0.98, 0.16, 0.12), (0.0, -1.64, 9.96), mi=1)  # Serene brow arch
        bm_box(bm, (0.44, 0.16, 0.10), (0.0, -1.66, 9.26), mi=1)  # Compassionate lips
        bm_cyl(bm, 0.92, 0.90, 0.22, (0.0, -0.78, 10.42), segs=14, mi=2)  # Gilt lotus diadem headband
        bm_sphere(bm, 0.50, (0.95, 0.95, 0.85), (0, -0.78, 10.95), segs=12, rings=8, mi=1)  # Ushnisha
        for sx in (-0.90, 0.90):
            bm_cyl(bm, 0.14, 0.12, 0.92, (sx, -0.78, 9.45), segs=8, mi=1)  # Elongated earlobes
        # Flanking standing Bodhisattva & Lokapala attendants inside carved side alcoves
        for sx in (-5.1, 5.1):
            bm_cyl(bm, 1.05, 0.95, 0.85, (sx, -2.05, 1.32), segs=10, mi=0)
            bm_cyl(bm, 0.72, 0.58, 3.15, (sx, -2.05, 3.30), segs=12, mi=1)
            bm_sphere(bm, 0.52, (0.88, 0.88, 1.12), (sx, -2.08, 5.30), segs=12, rings=8, mi=1)
            bm_cyl(bm, 0.95, 0.95, 0.22, (sx, -1.55, 5.40), segs=14, rot=(math.pi * 0.5, 0, 0), mi=2)
        # Crowned Song timber eave lintel & gilded `龙门伊阙` calligraphy plaque mounted HIGH on the upper grotto brow
        # (leaves the entire seated Vairocana Buddha & double-lotus pedestal 100% unobstructed!)
        bm_curved_eave_roof(bm, 11.4, 2.2, 14.95, 0.95, flare=0.45, cx=0.0, cy=-1.65, mi=4)
        bm_box(bm, (3.85, 0.24, 1.38), (0, -2.18, 13.75), mi=3)
        bm_plaque_face(bm, 0.0, -2.33, 13.75, 3.60, 1.24, 5)
        finalize_and_export(bm, mats, "LongmenBuddhaNiche", uv_scale=0.30, skip_uv_mi={5})

    elif asset_key == "m70_peony_garden_pavilion":
        m_stone = make_mat("PeonyPlinth", "yangzhou_marble", rough=0.76)
        m_wood = make_mat("PeonyCedar", "song_vermilion_wood", rough=0.56)
        m_tile = make_mat("PeonyEmeraldRoof", "song_emerald_tile", rough=0.58, double_sided=True)
        m_gilt = make_mat("PeonyGilt", "patinated_gilt", rough=0.32, metallic=0.84)
        m_lantern = make_mat("PeonyLantern", None, rough=0.38, tint=(1.0, 0.86, 0.58), emit_color=(1.0, 0.72, 0.32), emit_strength=1.15)
        m_plaque = make_mat("PeonyPlaque", "plaque_peony", rough=0.45, norm_str=0.0, double_sided=True)
        mats = [m_stone, m_wood, m_tile, m_gilt, m_lantern, m_plaque]

        # Octagonal carved stone terrace plinth (`0.72 m`) + South/North garden steps
        bm_cyl(bm, 3.75, 3.55, 0.72, (0, 0, 0.36), segs=8, mi=0)
        for sy in (-3.85, 3.85):
            bm_box(bm, (2.25, 1.15, 0.42), (0, sy, 0.21), mi=0)
        # 8 tall vermilion pavilion columns (`3.25 m` = 1.89x 1.72m citizen height)
        for k in range(8):
            ang = k * (2.0 * math.pi / 8.0) + math.pi / 8.0
            cx, cy = math.cos(ang) * 2.85, math.sin(ang) * 2.85
            bm_cyl(bm, 0.24, 0.21, 0.28, (cx, cy, 0.86), segs=10, mi=0)  # Stone drum base (`柱础`)
            bm_cyl(bm, 0.145, 0.135, 3.15, (cx, cy, 2.48), segs=10, mi=1)
            # Carved `美人靠` wooden balustrades on the 6 non-entry sides
            if k not in (1, 5):
                ang2 = (k + 1) * (2.0 * math.pi / 8.0) + math.pi / 8.0
                mx = 0.5 * (cx + math.cos(ang2) * 2.85)
                my = 0.5 * (cy + math.sin(ang2) * 2.85)
                bm_box(bm, (2.05, 0.22, 0.62), (mx, my, 1.12), rot=(0, 0, ang + math.pi * 0.625), mi=1)
        # Octagonal carved lintel ring + hanging warm palace lanterns
        bm_cyl(bm, 3.05, 3.05, 0.36, (0, 0, 3.92), segs=8, mi=1)
        for k in (0, 2, 4, 6):
            ang = k * (2.0 * math.pi / 8.0) + math.pi / 8.0
            bm_cyl(bm, 0.16, 0.15, 0.42, (math.cos(ang) * 3.15, math.sin(ang) * 3.15, 3.45), segs=8, mi=4)
        # Double-tier Song emerald-glazed octagonal pavilion roofs (`重檐八角攒尖顶`) + gilded lotus finial
        bm_cyl(bm, 4.45, 2.65, 1.25, (0, 0, 4.68), segs=8, mi=2)
        bm_cyl(bm, 2.45, 2.35, 0.85, (0, 0, 5.55), segs=8, mi=1)  # Clerestory lantern drum
        bm_cyl(bm, 3.35, 0.22, 1.75, (0, 0, 6.72), segs=8, mi=2)
        bm_sphere(bm, 0.30, (1.0, 1.0, 1.25), (0, 0, 7.68), segs=12, rings=8, mi=3)
        bm_cyl(bm, 0.08, 0.03, 0.55, (0, 0, 8.08), segs=8, mi=3)
        # Gilded `国色天香` calligraphy plaque facing South (`-Y`)
        bm_box(bm, (2.35, 0.18, 0.94), (0, -3.12, 3.65), mi=1)
        bm_plaque_face(bm, 0.0, -3.22, 3.65, 2.18, 0.84, 5)
        finalize_and_export(bm, mats, "PeonyGardenPavilion", uv_scale=0.45, skip_uv_mi={5})

    elif asset_key == "m70_yangzhou_24bridge":
        m_marble = make_mat("BridgeMarble", "yangzhou_marble", rough=0.72)
        m_stone = make_mat("BridgeAbutment", "longmen_limestone", rough=0.84)
        m_wood = make_mat("BridgeSteleFrame", "song_vermilion_wood", rough=0.60)
        m_plaque = make_mat("BridgeStelePlaque", "plaque_24bridge", rough=0.45, norm_str=0.0, double_sided=True)
        mats = [m_marble, m_stone, m_wood, m_plaque]

        # Iconic Song white-marble single-arch moon bridge (`二十四桥`): span 17.6 m along X, width 3.8 m along Y
        # Clear arch soffit = 3.55 m so Grand Canal barges sail freely underneath; top crest = 4.35 m
        n_seg = 16
        half_span = 8.8
        deck_w = 3.8
        for i in range(n_seg):
            t0 = -1.0 + 2.0 * (i / float(n_seg))
            t1 = -1.0 + 2.0 * ((i + 1) / float(n_seg))
            tm = 0.5 * (t0 + t1)
            xm = tm * half_span
            seg_len = (2.0 * half_span / n_seg) + 0.08
            # Graceful cosine moon-arch profile
            crest_h = 3.95 * (math.cos(tm * math.pi * 0.48) ** 1.35) + 0.35
            slope = -3.95 * 1.35 * (math.cos(tm * math.pi * 0.48) ** 0.35) * math.sin(tm * math.pi * 0.48) * (math.pi * 0.48 / half_span)
            pitch = math.atan(slope)
            # Arch deck slab
            bm_box(bm, (seg_len, deck_w, 0.58), (xm, 0.0, crest_h - 0.25), rot=(0.0, -pitch, 0.0), mi=0)
            # Carved marble balustrades & lotus-bud posts (`望柱`) on both edges
            for sy in (-deck_w * 0.5 + 0.16, deck_w * 0.5 - 0.16):
                bm_box(bm, (seg_len, 0.18, 0.82), (xm, sy, crest_h + 0.42), rot=(0.0, -pitch, 0.0), mi=0)
                if i % 2 == 0:
                    bm_box(bm, (0.24, 0.24, 1.12), (xm, sy, crest_h + 0.56), mi=0)
                    bm_sphere(bm, 0.14, (1.0, 1.0, 1.25), (xm, sy, crest_h + 1.22), segs=10, rings=8, mi=0)
        # Solid stone bridgehead abutments grounded cleanly to z = 0.0 on both banks
        for sx in (-8.35, 8.35):
            bm_box(bm, (2.4, deck_w + 0.6, 1.65), (sx, 0.0, 0.825), mi=1)
        # Decorative carved spandrel stone haunches beneath the outer third of the arch
        for sx in (-6.3, 6.3):
            bm_box(bm, (2.2, deck_w + 0.2, 1.95), (sx, 0.0, 0.975), mi=1)
        # South-facing inscribed stone bridgehead plaque (`二十四桥`) beside West abutment
        bm_box(bm, (2.35, 0.28, 1.45), (-7.9, -2.55, 1.35), mi=1)
        bm_box(bm, (2.15, 0.18, 0.98), (-7.9, -2.68, 1.45), mi=2)
        bm_plaque_face(bm, -7.9, -2.81, 1.45, 2.02, 0.88, 3)
        finalize_and_export(bm, mats, "Yangzhou24Bridge", uv_scale=0.40, skip_uv_mi={3})

    elif asset_key == "m70_canal_lock_gate":
        m_stone = make_mat("LockAshlar", "yanyun_ashlar", rough=0.84)
        m_oak = make_mat("LockHeavyOak", "canal_oak_timber", rough=0.74)
        m_wood = make_mat("LockVermilion", "song_vermilion_wood", rough=0.60)
        m_tile = make_mat("LockTile", "song_slate_tile", rough=0.66, double_sided=True)
        m_gilt = make_mat("LockIronBronze", "patinated_gilt", rough=0.42, metallic=0.82)
        m_plaque = make_mat("LockPlaque", "plaque_canallock", rough=0.45, norm_str=0.0, double_sided=True)
        mats = [m_stone, m_oak, m_wood, m_tile, m_gilt, m_plaque]

        # Twin massive Northern Song ashlar-limestone canal lock abutments (`真州复闸`, clear 7.2 m channel!)
        for sx in (-5.0, 5.0):
            bm_box(bm, (2.8, 6.6, 4.4), (sx, 0, 2.2), mi=0)
            # Protective vertical oak fender pilings along canal bank face
            inner_x = sx + (1.52 if sx < 0 else -1.52)
            for sy in (-2.4, -0.8, 0.8, 2.4):
                bm_cyl(bm, 0.18, 0.17, 4.5, (inner_x, sy, 2.25), segs=10, mi=1)
        # Overhead heavy oak windlass gantry spanning the canal (`z = 4.4..6.9 m`)
        for sy in (-1.35, 1.35):
            bm_box(bm, (12.8, 0.42, 0.48), (0, sy, 4.65), mi=1)
            for sx in (-4.2, -2.2, 2.2, 4.2):
                bm_cyl(bm, 0.20, 0.18, 2.55, (sx, sy, 5.85), segs=10, mi=2)
        # Partially-raised heavy iron-strapped vertical oak sluice gate boards (`闸板`, clearance z=0..2.7m!)
        bm_box(bm, (7.4, 0.34, 2.25), (0, 0.0, 3.85), mi=1)
        for sz in (3.05, 3.85, 4.65):
            bm_box(bm, (7.5, 0.42, 0.12), (0, 0.0, sz), mi=4)  # Iron strap bindings
        # Twin spoked Song windlass hoisting capstans (`绞车轮`) on gantry deck
        for sx in (-2.4, 2.4):
            bm_cyl(bm, 0.26, 0.26, 2.6, (sx, 0.0, 5.45), segs=12, rot=(math.pi * 0.5, 0, 0), mi=1)
            bm_cyl(bm, 0.72, 0.72, 0.16, (sx, 0.0, 5.45), segs=14, rot=(math.pi * 0.5, 0, 0), mi=4)
        # Tiled canal-inspector gantry roof (`重梁闸楼`) + South-facing `漕运船闸` plaque
        bm_curved_eave_roof(bm, 12.6, 4.4, 7.05, 1.45, flare=0.52, mi=3)
        bm_box(bm, (10.4, 0.20, 0.24), (0, 0, 8.58), mi=4)
        bm_box(bm, (3.15, 0.20, 1.18), (0, -1.68, 6.42), mi=2)
        bm_plaque_face(bm, 0.0, -1.79, 6.42, 2.95, 1.06, 5)
        finalize_and_export(bm, mats, "CanalLockGate", uv_scale=0.38, skip_uv_mi={5})

    elif asset_key == "m70_yanyun_fortress_gate":
        m_stone = make_mat("YanyunAshlar", "yanyun_ashlar", rough=0.86)
        m_wood = make_mat("YanyunTimber", "song_vermilion_wood", rough=0.62)
        m_oak = make_mat("YanyunDoorOak", "canal_oak_timber", rough=0.72)
        m_tile = make_mat("YanyunRoofTile", "song_slate_tile", rough=0.68, double_sided=True)
        m_gilt = make_mat("YanyunGilt", "patinated_gilt", rough=0.36, metallic=0.84)
        m_plaque = make_mat("YanyunPlaque", "plaque_yanyun", rough=0.45, norm_str=0.0, double_sided=True)
        mats = [m_stone, m_wood, m_oak, m_tile, m_gilt, m_plaque]

        # Commanding battered stone fortress piers flanking a true 4.8m x 4.4m vaulted pass archway!
        bm_frustum(bm, 6.0, 7.6, 5.5, 6.9, 6.4, (-5.4, 0, 3.2), mi=0)
        bm_frustum(bm, 6.0, 7.6, 5.5, 6.9, 6.4, (5.4, 0, 3.2), mi=0)
        # Upper fortress bridge lintel & stepped arch spandrels over the 4.8m pass road
        bm_box(bm, (5.2, 6.9, 2.0), (0, 0, 5.4), mi=0)
        bm_box(bm, (1.1, 6.9, 0.9), (-2.05, 0, 4.15), mi=0)
        bm_box(bm, (1.1, 6.9, 0.9), (2.05, 0, 4.15), mi=0)
        # Massive iron-studded fortress gate doors swung wide open inside the pass tunnel
        for sx in (-2.28, 2.28):
            bm_box(bm, (0.24, 2.25, 4.15), (sx, -1.65, 2.08), mi=2)
        # Crenellated Song rampart merlons (`垛口`) along South and North parapet edges
        for i in range(9):
            mx = -7.2 + i * 1.8
            for sy in (-3.25, 3.25):
                bm_box(bm, (1.05, 0.55, 1.15), (mx, sy, 6.98), mi=0)
        # Commanding double-eave frontier watchtower (`居庸箭楼`, z = 6.4..14.8 m)
        bm_box(bm, (11.6, 4.8, 3.0), (0, 0, 7.9), mi=0)
        bm_box(bm, (9.4, 3.8, 2.3), (0, 0, 10.65), mi=1)
        for sx in (-5.6, -3.4, -1.2, 1.2, 3.4, 5.6):
            for sy in (-2.65, 2.65):
                bm_cyl(bm, 0.18, 0.17, 3.1, (sx, sy, 7.95), segs=8, mi=1)
        # Recessed timber arrow-slit shutters (`箭窗`) across both watchtower tiers
        for sx in (-3.6, -1.8, 0.0, 1.8, 3.6):
            bm_box(bm, (0.78, 0.24, 1.12), (sx, -2.42, 8.15), mi=2)
            bm_box(bm, (0.68, 0.22, 0.96), (sx, -1.94, 10.75), mi=2)
        # Double-eave sweeping Song military slate roofs (`重檐歇山箭楼顶`) + gilded ridge finials
        bm_curved_eave_roof(bm, 13.8, 6.8, 9.45, 1.15, flare=0.62, mi=3)
        bm_curved_eave_roof(bm, 11.4, 5.6, 11.85, 1.95, flare=0.65, mi=3)
        bm_box(bm, (9.2, 0.26, 0.30), (0, 0, 13.88), mi=4)
        for sx in (-4.7, 4.7):
            bm_sphere(bm, 0.32, (1.1, 0.9, 1.35), (sx, 0, 14.08), segs=10, rings=8, mi=4)
        # Monumental South-facing gilded `居庸雄关` calligraphy plaque centered above the pass arch!
        bm_box(bm, (3.65, 0.24, 1.32), (0, -3.55, 5.45), mi=1)
        bm_plaque_face(bm, 0.0, -3.72, 5.45, 3.45, 1.20, 5)
        finalize_and_export(bm, mats, "YanyunFortressGate", uv_scale=0.32, skip_uv_mi={5})

    elif asset_key == "m70_frontier_beacon_tower":
        m_brick = make_mat("BeaconBrick", "frontier_beacon_brick", rough=0.88)
        m_stone = make_mat("BeaconBase", "yanyun_ashlar", rough=0.86)
        m_oak = make_mat("BeaconTimber", "canal_oak_timber", rough=0.76)
        m_iron = make_mat("BeaconIron", "patinated_gilt", rough=0.45, metallic=0.86, tint=(0.42, 0.38, 0.34))
        m_ember = make_mat("BeaconEmber", None, rough=0.35, tint=(1.0, 0.48, 0.16), emit_color=(1.0, 0.38, 0.10), emit_strength=1.85)
        m_tile = make_mat("BeaconCanopyTile", "song_slate_tile", rough=0.68, double_sided=True)
        mats = [m_brick, m_stone, m_oak, m_iron, m_ember, m_tile]

        # Stone foundation plinth + tapered Northern Song frontier signal tower (`烽燧台`, 11.2 m tall)
        bm_box(bm, (5.8, 5.8, 0.85), (0, 0, 0.425), mi=1)
        bm_frustum(bm, 5.2, 5.2, 3.6, 3.6, 7.6, (0, 0, 4.65), mi=0)
        # Recessed timber reinforcement lintels (`夯土木筋`) & ground garrison entry door (1.2m x 2.25m)
        for sz in (3.0, 5.4, 7.6):
            w_lvl = 5.2 - (sz - 0.85) * (1.6 / 7.6) + 0.12
            bm_box(bm, (w_lvl, w_lvl, 0.18), (0, 0, sz), mi=2)
        bm_box(bm, (1.28, 0.36, 2.28), (0, -2.52, 1.98), mi=2)
        # Summit brick watch-platform + crenellated merlons (`8.45..9.55 m`)
        bm_box(bm, (4.2, 4.2, 0.38), (0, 0, 8.55), mi=1)
        for sx in (-1.85, 0.0, 1.85):
            for sy in (-1.85, 1.85):
                bm_box(bm, (0.85, 0.42, 0.92), (sx, sy, 9.18), mi=0)
        for sy in (-0.65, 0.65):
            for sx in (-1.85, 1.85):
                bm_box(bm, (0.42, 0.78, 0.92), (sx, sy, 9.18), mi=0)
        # Iron wolf-smoke signal brazier cauldron (`烽火鼎`) overflowing with glowing embers!
        bm_cyl(bm, 0.62, 0.92, 0.78, (0, -0.35, 9.15), segs=12, mi=3)
        bm_sphere(bm, 0.72, (1.0, 1.0, 0.55), (0, -0.35, 9.58), segs=12, rings=8, mi=4)
        # Timber sentry shelter canopy on North side of summit
        for sx in (-1.35, 1.35):
            bm_cyl(bm, 0.11, 0.10, 2.05, (sx, 1.25, 9.65), segs=8, mi=2)
        bm_curved_eave_roof(bm, 3.6, 2.0, 10.65, 0.58, flare=0.28, cx=0.0, cy=1.15, mi=5)
        finalize_and_export(bm, mats, "FrontierBeaconTower", uv_scale=0.38)
    else:
        raise SystemExit(f"Unknown M70 asset_key: {asset_key}")


def run_orchestrator() -> int:
    if not BLENDER_EXE.is_file():
        print(f"[m70] ERROR: Blender 5.3.0 not found at {BLENDER_EXE}", file=sys.stderr)
        return 1
    t0 = time.perf_counter()
    wall_epoch = time.time()
    generate_wave2_pbr_kit()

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
                f"M70 worker `{key}` failed (rc={res.returncode}):\n{res.stdout[-1200:]}\n{res.stderr[-1200:]}"
            )
        if not out_glb.is_file() or out_glb.stat().st_mtime < wall_epoch - 1.0:
            raise RuntimeError(f"M70 worker `{key}` did not write fresh output at {out_glb}")
        return key, out_glb, round(time.perf_counter() - wt, 2)

    results = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
        for key, out_glb, sec in pool.map(invoke_worker, ASSET_SPECS):
            info = audit_glb(out_glb)
            info["key"] = key
            info["bake_s"] = sec
            results.append(info)
            print(
                f"[m70] PASS {info['file']:<48} | {info['size_kib']:>6.1f} KiB | "
                f"{info['triangles']:>5} tris | {info['packed_images']:>2} tex | y={info['bounds_y']} | {sec:.2f}s"
            )

    wall_s = round(time.perf_counter() - t0, 2)
    sum_s = round(sum(r["bake_s"] for r in results), 2)
    manifest = {
        "milestone": "M70",
        "pipeline": "Parallel Blender 5.3.0 Wave-2 Continent Region Signature GLB Bakery (R17 Luoyang, R18 Yangzhou, R19 Yanyun)",
        "asset_count": len(results),
        "wall_seconds": wall_s,
        "cumulative_worker_seconds": sum_s,
        "parallel_speedup": round(sum_s / max(wall_s, 0.01), 2),
        "assets": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(
        f"[m70] ALL {len(results)} Wave-2 signature GLBs baked & audited in {wall_s:.2f}s wall "
        f"({manifest['parallel_speedup']:.2f}x) -> {MANIFEST_PATH}"
    )
    return 0


if __name__ == "__main__":
    if "--worker" in sys.argv:
        idx = sys.argv.index("--worker")
        run_worker(sys.argv[idx + 1], Path(sys.argv[idx + 2]))
    else:
        raise SystemExit(run_orchestrator())
