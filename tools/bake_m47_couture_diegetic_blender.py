#!/usr/bin/env python3
"""M47 Diegetic Enrichment & Tasteful Guofeng Pop-Wuxia Couture Bakery (Blender 5.3.0).

Bakes 6 beveled, packed-PBR-textured Northern Song *Guofeng* couture & diegetic enrichment GLBs
into `rust/assets/models/m47_couture/`:
  1. `song_guofeng_pibo_crest.glb`     — `流霞披帛锦衣架`: carved lacquer couture stand draped
     with sweeping iridescent celadon/crimson-gold *pibo* silk ribbons, embroidered Song brocade
     robe & hanging jade-pearl *buyao* pendant ornaments.
  2. `song_rouge_incense_atelier.glb`  — `幽兰香粉阁`: beveled rosewood & cinnabar Song beauty,
     flower-dew perfume, vermilion rouge porcelain compacts, carved bronze vanity mirror, jade
     combs & embroidered silk canopy stall.
  3. `song_guzheng_music_stage.glb`    — `雅乐古筝台`: 13-bridge rosewood *guzheng* zither with
     taut gilt silk strings on a silk-draped dais, framed by a *shan-shui* ink acoustic screen &
     celadon incense burner.
  4. `song_westlake_parasol_stand.glb` — `西湖油纸伞架`: lacquered bamboo stand showcasing 3
     painted peach-blossom, celadon-crane & imperial-gold oil-paper parasols + silk *tuanshan* fans.
  5. `song_embroidered_silk_banner.glb`— `流光锦绣彩幡`: bronze crane-finial street standard with
     layered crimson-gold & turquoise-celadon brocade streamers, jade weight rings & silk tassels.
  6. `song_lantern_flower_arch.glb`    — `花朝宫灯彩楼`: curved-beam Song floral festival archway
     with sculpted peach-blossom boughs, draped silk ribbons & twin warm hexagonal palace lanterns.

Orientation convention (verified M44): Front faces Blender `+Y` -> exports to Bevy `-Z`,
so adding `+PI` yaw in `world_render.rs` cleanly faces `+Z` toward the camera!

Run:
  E:/Tools/blender/blender-5.3.0-windows-x64/blender.exe --background --factory-startup ^
      --python tools/bake_m47_couture_diegetic_blender.py
"""

from __future__ import annotations

import math
import time
from pathlib import Path

import bmesh
import bpy
import numpy as np

REPO_ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m47_couture"
TMP_DIR = Path(r"E:\tmp\jianghu\m47_tex")


def reset_scene() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for col in list(bpy.data.collections):
        bpy.data.collections.remove(col)


def save_np_png(arr_u8: np.ndarray, out_path: Path, is_srgb: bool = True) -> Path:
    out_path.parent.mkdir(parents=True, exist_ok=True)
    h, w = arr_u8.shape[:2]
    rgba = np.ones((h, w, 4), dtype=np.float32)
    rgba[:, :, :3] = arr_u8.astype(np.float32) / 255.0
    flat = np.flipud(rgba).ravel()
    img = bpy.data.images.new(f"Tmp_{out_path.stem}", width=w, height=h, alpha=False)
    img.colorspace_settings.name = "sRGB" if is_srgb else "Non-Color"
    img.pixels.foreach_set(flat)
    img.filepath_raw = str(out_path)
    img.file_format = "PNG"
    img.save()
    bpy.data.images.remove(img)
    return out_path


def make_pbr_mat(
    name: str,
    rgb: tuple[float, float, float],
    rough: float = 0.44,
    metallic: float = 0.0,
    emissive: tuple[float, float, float] | None = None,
    emissive_strength: float = 0.0,
) -> bpy.types.Material:
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (rgb[0], rgb[1], rgb[2], 1.0)
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Metallic"].default_value = metallic
    if emissive is not None and emissive_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = (emissive[0], emissive[1], emissive[2], 1.0)
        bsdf.inputs["Emission Strength"].default_value = emissive_strength
    return mat


def make_textured_mat(
    name: str,
    kind: str,
    rough: float = 0.42,
    metallic: float = 0.0,
    emissive_strength: float = 0.0,
) -> bpy.types.Material:
    sz = 256
    y, x = np.mgrid[0:sz, 0:sz].astype(np.float32) / float(sz)
    if kind == "celadon_brocade":
        # Iridescent Northern Song *SongJin* celadon-jade brocade with golden cloud medallions
        weave = 0.04 * np.sin(x * 110.0) * np.cos(y * 110.0)
        med = np.exp(-(((x * 4.0) % 1.0 - 0.5) ** 2 + ((y * 4.0) % 1.0 - 0.5) ** 2) * 18.0)
        ring = np.exp(-((np.sqrt(((x * 4.0) % 1.0 - 0.5) ** 2 + ((y * 4.0) % 1.0 - 0.5) ** 2) - 0.30) ** 2) * 180.0)
        gold = np.clip(med * 0.42 + ring * 0.72, 0.0, 1.0)
        r = (0.24 + weave) * (1.0 - gold) + 0.86 * gold
        g = (0.58 + weave) * (1.0 - gold) + 0.72 * gold
        b = (0.56 + weave) * (1.0 - gold) + 0.34 * gold
        arr = np.clip(np.stack([r, g, b], axis=-1) * 255.0, 0, 255).astype(np.uint8)
    elif kind == "crimson_gold_silk":
        # Imperial Song vermilion-crimson brocade with woven lotus gold trim
        weave = 0.035 * np.sin(x * 124.0 + y * 30.0)
        border = ((x < 0.09) | (x > 0.91) | (y < 0.08) | (y > 0.92)).astype(np.float32)
        wave = np.clip(np.sin(x * 18.8 + np.sin(y * 12.5) * 1.4) - 0.55, 0.0, 1.0) * 1.6
        gold = np.clip(border * 0.88 + wave * 0.45, 0.0, 1.0)
        r = (0.64 + weave) * (1.0 - gold) + 0.90 * gold
        g = (0.13 + weave * 0.3) * (1.0 - gold) + 0.74 * gold
        b = (0.14 + weave * 0.3) * (1.0 - gold) + 0.30 * gold
        arr = np.clip(np.stack([r, g, b], axis=-1) * 255.0, 0, 255).astype(np.uint8)
    elif kind == "pibo_iridescent":
        # Flowing *Guofeng* gradient *pibo* silk: pearlescent ivory -> peach-blossom -> celadon mist
        grad = np.clip(y * 0.85 + 0.15 * np.sin(x * 14.0), 0.0, 1.0)
        shimmer = 0.05 * np.sin(x * 84.0 + y * 48.0)
        r = 0.94 * (1.0 - grad) + 0.46 * grad + shimmer
        g = 0.72 * (1.0 - grad) + 0.82 * grad + shimmer
        b = 0.76 * (1.0 - grad) + 0.80 * grad + shimmer
        arr = np.clip(np.stack([r, g, b], axis=-1) * 255.0, 0, 255).astype(np.uint8)
    elif kind == "peach_parasol":
        # Painted West-Lake oiled-paper parasol with radial bamboo ribs & subtle ink peach-blossoms
        ang = np.arctan2(y - 0.5, x - 0.5)
        rad = np.sqrt((x - 0.5) ** 2 + (y - 0.5) ** 2) * 2.0
        rib = (np.abs(np.sin(ang * 12.0)) < 0.06).astype(np.float32)
        petal = np.clip(np.sin(ang * 5.0 + rad * 7.0) * np.cos(rad * 11.0) - 0.45, 0.0, 1.0) * 1.4
        rim = (rad > 0.86).astype(np.float32)
        r = 0.92 - rib * 0.35 + petal * 0.05 - rim * 0.28
        g = 0.84 - rib * 0.40 - petal * 0.36 - rim * 0.58
        b = 0.74 - rib * 0.42 - petal * 0.24 - rim * 0.52
        arr = np.clip(np.stack([r, g, b], axis=-1) * 255.0, 0, 255).astype(np.uint8)
    elif kind == "shanshui_screen":
        # Authentic Song *Qianli Jiangshan* mineral blue-green ink landscape folding screen
        ridge1 = 0.38 + 0.14 * np.sin(x * 9.5) + 0.07 * np.cos(x * 23.0)
        ridge2 = 0.24 + 0.11 * np.sin(x * 13.0 + 1.8) + 0.05 * np.sin(x * 31.0)
        silk_tex = 0.025 * np.sin(x * 130.0) * np.cos(y * 130.0)
        in_m1 = (y < ridge1).astype(np.float32)
        in_m2 = (y < ridge2).astype(np.float32)
        mist = np.exp(-((y - ridge2) ** 2) * 55.0) * 0.35
        r = 0.80 * (1.0 - in_m1) + 0.20 * in_m1 * (1.0 - in_m2) + 0.12 * in_m2 + mist + silk_tex
        g = 0.76 * (1.0 - in_m1) + 0.46 * in_m1 * (1.0 - in_m2) + 0.34 * in_m2 + mist + silk_tex
        b = 0.64 * (1.0 - in_m1) + 0.44 * in_m1 * (1.0 - in_m2) + 0.42 * in_m2 + mist + silk_tex
        arr = np.clip(np.stack([r, g, b], axis=-1) * 255.0, 0, 255).astype(np.uint8)
    elif kind == "rosewood":
        grain = 0.5 + 0.5 * np.sin(x * 64.0 + np.sin(y * 14.0) * 2.6)
        r = 0.24 + grain * 0.12
        g = 0.10 + grain * 0.05
        b = 0.07 + grain * 0.03
        arr = np.clip(np.stack([r, g, b], axis=-1) * 255.0, 0, 255).astype(np.uint8)
    elif kind == "lantern_silk":
        frame = ((np.abs(x - 0.5) > 0.43) | (np.abs(y - 0.5) > 0.42)).astype(np.float32)
        glow = 0.88 + 0.12 * np.cos((x - 0.5) * math.pi) * np.cos((y - 0.5) * math.pi)
        r = glow * 1.0 * (1.0 - frame) + 0.64 * frame
        g = glow * 0.76 * (1.0 - frame) + 0.16 * frame
        b = glow * 0.40 * (1.0 - frame) + 0.10 * frame
        arr = np.clip(np.stack([r, g, b], axis=-1) * 255.0, 0, 255).astype(np.uint8)
    else:
        arr = np.full((sz, sz, 3), 180, dtype=np.uint8)

    png_path = save_np_png(arr, TMP_DIR / f"{kind}.png", is_srgb=True)
    img = bpy.data.images.load(str(png_path))
    img.pack()

    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Metallic"].default_value = metallic
    tex_node = nt.nodes.new("ShaderNodeTexImage")
    tex_node.image = img
    nt.links.new(tex_node.outputs["Color"], bsdf.inputs["Base Color"])
    if emissive_strength > 0.0:
        nt.links.new(tex_node.outputs["Color"], bsdf.inputs["Emission Color"])
        bsdf.inputs["Emission Strength"].default_value = emissive_strength
    return mat


def add_box(
    bm: bmesh.types.BMesh,
    size: tuple[float, float, float],
    loc: tuple[float, float, float],
    rot: tuple[float, float, float] = (0.0, 0.0, 0.0),
    bevel: float = 0.0,
    mat_idx: int = 0,
) -> None:
    tmp = bmesh.new()
    bmesh.ops.create_cube(tmp, size=1.0)
    bmesh.ops.scale(tmp, vec=size, verts=tmp.verts)
    if bevel > 0.0:
        bmesh.ops.bevel(
            tmp,
            geom=list(tmp.edges),
            offset=bevel,
            segments=2,
            affect="EDGES",
            clamp_overlap=True,
        )
    if any(abs(a) > 1e-5 for a in rot):
        from mathutils import Euler
        bmesh.ops.rotate(tmp, cent=(0, 0, 0), matrix=Euler(rot, "XYZ").to_matrix(), verts=tmp.verts)
    bmesh.ops.translate(tmp, vec=loc, verts=tmp.verts)
    for f in tmp.faces:
        f.material_index = mat_idx
        f.smooth = False
    _merge_bm(bm, tmp)


def add_cyl(
    bm: bmesh.types.BMesh,
    r1: float,
    r2: float,
    depth: float,
    loc: tuple[float, float, float],
    segs: int = 16,
    rot: tuple[float, float, float] = (0.0, 0.0, 0.0),
    mat_idx: int = 0,
    smooth: bool = True,
) -> None:
    tmp = bmesh.new()
    bmesh.ops.create_cone(
        tmp,
        cap_ends=True,
        cap_tris=False,
        segments=segs,
        radius1=r1,
        radius2=r2,
        depth=depth,
    )
    if any(abs(a) > 1e-5 for a in rot):
        from mathutils import Euler
        bmesh.ops.rotate(tmp, cent=(0, 0, 0), matrix=Euler(rot, "XYZ").to_matrix(), verts=tmp.verts)
    bmesh.ops.translate(tmp, vec=loc, verts=tmp.verts)
    for f in tmp.faces:
        f.material_index = mat_idx
        f.smooth = smooth
    _merge_bm(bm, tmp)


def add_sphere(
    bm: bmesh.types.BMesh,
    radius: float,
    loc: tuple[float, float, float],
    scale: tuple[float, float, float] = (1.0, 1.0, 1.0),
    segs: int = 14,
    rings: int = 10,
    mat_idx: int = 0,
) -> None:
    tmp = bmesh.new()
    bmesh.ops.create_uvsphere(tmp, u_segments=segs, v_segments=rings, radius=radius)
    bmesh.ops.scale(tmp, vec=scale, verts=tmp.verts)
    bmesh.ops.translate(tmp, vec=loc, verts=tmp.verts)
    for f in tmp.faces:
        f.material_index = mat_idx
        f.smooth = True
    _merge_bm(bm, tmp)


def add_ribbon_strip(
    bm: bmesh.types.BMesh,
    points: list[tuple[float, float, float]],
    width: float,
    thickness: float = 0.014,
    mat_idx: int = 0,
) -> None:
    """Sweeps a graceful beveled ribbon strip along 3D curve points (flowing *pibo* / banner!)."""
    for i in range(len(points) - 1):
        p0 = np.array(points[i], dtype=np.float64)
        p1 = np.array(points[i + 1], dtype=np.float64)
        mid = (p0 + p1) * 0.5
        d = p1 - p0
        seg_len = float(np.linalg.norm(d))
        if seg_len < 1e-4:
            continue
        yaw = math.atan2(d[1], d[0])
        horiz = math.hypot(d[0], d[1])
        pitch = -math.atan2(d[2], max(horiz, 1e-5))
        add_box(
            bm,
            (seg_len * 1.08, width, thickness),
            (float(mid[0]), float(mid[1]), float(mid[2])),
            rot=(0.0, pitch, yaw),
            bevel=min(thickness * 0.32, 0.004),
            mat_idx=mat_idx,
        )


def _merge_bm(dst: bmesh.types.BMesh, src: bmesh.types.BMesh) -> None:
    vmap = {}
    for v in src.verts:
        vmap[v.index] = dst.verts.new(v.co)
    for f in src.faces:
        try:
            nf = dst.faces.new([vmap[v.index] for v in f.verts])
            nf.material_index = f.material_index
            nf.smooth = f.smooth
        except ValueError:
            pass
    src.free()


def finalize_and_export(name: str, bm: bmesh.types.BMesh, mats: list[bpy.types.Material], out_glb: Path) -> None:
    bmesh.ops.triangulate(bm, faces=bm.faces)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    uv_layer = bm.loops.layers.uv.verify()
    for f in bm.faces:
        n = f.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for loop in f.loops:
            co = loop.vert.co
            if az >= ax and az >= ay:
                loop[uv_layer].uv = (co.x * 0.6 + 0.5, co.y * 0.6 + 0.5)
            elif ax >= ay:
                loop[uv_layer].uv = (co.y * 0.6 + 0.5, co.z * 0.6)
            else:
                loop[uv_layer].uv = (co.x * 0.6 + 0.5, co.z * 0.6)

    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    for m in mats:
        mesh.materials.append(m)

    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    out_glb.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.export_scene.gltf(
        filepath=str(out_glb),
        export_format="GLB",
        use_selection=False,
        export_apply=True,
        export_yup=True,
        export_texcoords=True,
        export_normals=True,
        export_tangents=True,
        export_materials="EXPORT",
        export_image_format="AUTO",
    )


def bake_guofeng_pibo_crest() -> Path:
    """1. `流霞披帛锦衣架`: Radiant dignified Northern Song couture display stand with sweeping silk *pibo*."""
    reset_scene()
    bm = bmesh.new()
    m_rose = make_textured_mat("Rosewood", "rosewood", rough=0.38)
    m_gold = make_pbr_mat("GiltFiligree", (0.86, 0.68, 0.24), rough=0.26, metallic=0.90)
    m_cel = make_textured_mat("CeladonBrocade", "celadon_brocade", rough=0.40)
    m_pibo = make_textured_mat("PiboSilk", "pibo_iridescent", rough=0.34, emissive_strength=0.14)
    m_crim = make_textured_mat("CrimsonSilk", "crimson_gold_silk", rough=0.42)
    m_jade = make_pbr_mat("MuttonJade", (0.72, 0.90, 0.82), rough=0.22, metallic=0.05)

    # Carved rosewood pedestal + crossed T-rack (`衣架`)
    add_box(bm, (0.96, 0.54, 0.10), (0.0, 0.0, 0.05), bevel=0.02, mat_idx=0)
    add_box(bm, (0.84, 0.42, 0.06), (0.0, 0.0, 0.13), bevel=0.015, mat_idx=1)
    for sx in (-0.34, 0.34):
        add_cyl(bm, 0.042, 0.036, 1.88, (sx, 0.0, 1.08), segs=12, mat_idx=0)
        add_sphere(bm, 0.056, (sx, 0.0, 2.04), mat_idx=1)
    # Curved upturned dragon-finial top crossbar
    add_box(bm, (1.36, 0.075, 0.075), (0.0, 0.0, 1.94), bevel=0.016, mat_idx=0)
    for sx in (-0.70, 0.70):
        add_box(bm, (0.14, 0.065, 0.14), (sx, 0.0, 2.01), rot=(0.0, sx * 0.45, 0.0), bevel=0.014, mat_idx=1)

    # Dignified Northern Song layered *Beizi* + pleated *Baidiequn* couture robe on display
    add_cyl(bm, 0.36, 0.22, 1.02, (0.0, 0.04, 0.72), segs=18, mat_idx=2)  # Pleated celadon skirt
    add_cyl(bm, 0.23, 0.25, 0.58, (0.0, 0.04, 1.48), segs=16, mat_idx=2)  # Cross-collar brocade bodice
    # Wide draped Song sleeves resting over crossbar
    for sx in (-0.42, 0.42):
        add_box(bm, (0.42, 0.14, 0.48), (sx, 0.05, 1.60), rot=(0.08, sx * -0.22, 0.0), bevel=0.03, mat_idx=2)
    # Embroidered crimson-gold waist sash (`宫绦`) + hanging jade *peiyu* pendant
    add_cyl(bm, 0.245, 0.245, 0.12, (0.0, 0.04, 1.24), segs=18, mat_idx=4)
    add_box(bm, (0.12, 0.04, 0.46), (0.0, 0.25, 0.96), bevel=0.008, mat_idx=4)
    add_cyl(bm, 0.065, 0.065, 0.022, (0.0, 0.28, 1.12), segs=16, rot=(math.pi / 2, 0.0, 0.0), mat_idx=5)

    # Iconic sweeping viral-*Guofeng* iridescent *Pibo* (`流霞披帛`) silk ribbons arching symmetrically!
    for side in (-1.0, 1.0):
        pts = []
        for s in range(13):
            t = s / 12.0
            px = side * (0.18 + 0.54 * math.sin(t * math.pi * 0.85) + 0.12 * math.sin(t * math.pi * 2.0))
            py = 0.08 + 0.22 * math.sin(t * math.pi)
            pz = 1.88 - 1.32 * t + 0.22 * math.sin(t * math.pi * 1.6)
            pts.append((px, py, pz))
        add_ribbon_strip(bm, pts, width=0.14, thickness=0.016, mat_idx=3)

    # Jade-pearl *Buyao* filigree crown displayed atop center finial
    add_cyl(bm, 0.11, 0.14, 0.14, (0.0, 0.0, 2.06), segs=14, mat_idx=1)
    for k in range(5):
        ang = (k / 5.0) * math.tau
        add_sphere(bm, 0.028, (math.cos(ang) * 0.12, math.sin(ang) * 0.12, 2.15), mat_idx=5)

    out = OUT_DIR / "song_guofeng_pibo_crest.glb"
    finalize_and_export("SongGuofengPiboCrest", bm, [m_rose, m_gold, m_cel, m_pibo, m_crim, m_jade], out)
    return out


def bake_rouge_incense_atelier() -> Path:
    """2. `幽兰香粉阁`: Northern Song beauty, flower-dew perfume & jade-comb atelier stall."""
    reset_scene()
    bm = bmesh.new()
    m_rose = make_textured_mat("Rosewood", "rosewood", rough=0.40)
    m_crim = make_textured_mat("CinnabarSilk", "crimson_gold_silk", rough=0.44)
    m_cel = make_textured_mat("CeladonPorcelain", "celadon_brocade", rough=0.22)
    m_gold = make_pbr_mat("BrassMirror", (0.90, 0.74, 0.30), rough=0.18, metallic=0.94)
    m_jade = make_pbr_mat("JadeComb", (0.64, 0.88, 0.78), rough=0.24, metallic=0.04)
    m_rouge = make_pbr_mat("VermilionRouge", (0.76, 0.14, 0.20), rough=0.30)
    m_pibo = make_textured_mat("OrchidCurtain", "pibo_iridescent", rough=0.42)

    # Beveled lacquered counter cabinet with tiered display shelf
    add_box(bm, (2.15, 0.92, 0.86), (0.0, 0.0, 0.43), bevel=0.025, mat_idx=0)
    add_box(bm, (2.28, 1.02, 0.08), (0.0, 0.0, 0.89), bevel=0.02, mat_idx=0)
    add_box(bm, (1.88, 0.10, 0.62), (0.0, 0.44, 0.44), bevel=0.015, mat_idx=1)  # Brocade front apron
    # Back stepped vanity display shelf
    add_box(bm, (1.92, 0.26, 0.22), (0.0, -0.32, 1.04), bevel=0.015, mat_idx=0)

    # 4 corner posts + gracefully sloped Song silk canopy awning
    for sx in (-1.02, 1.02):
        for sy in (-0.42, 0.42):
            add_cyl(bm, 0.048, 0.044, 2.25, (sx, sy, 1.125), segs=10, mat_idx=0)
    add_box(bm, (2.46, 1.38, 0.09), (0.0, 0.02, 2.28), rot=(0.14, 0.0, 0.0), bevel=0.022, mat_idx=1)
    # Hanging scalloped silk valances along front eaves
    for k in range(5):
        vx = -0.84 + k * 0.42
        add_box(bm, (0.36, 0.03, 0.24), (vx, 0.66, 2.08), bevel=0.008, mat_idx=6)

    # Tabletop Northern Song cosmetics & fragrance wares!
    # Center gilded bronze vanity mirror (`菱花铜镜`)
    add_box(bm, (0.34, 0.16, 0.06), (0.0, -0.10, 0.96), bevel=0.012, mat_idx=0)
    add_cyl(bm, 0.18, 0.18, 0.035, (0.0, -0.10, 1.24), segs=18, rot=(math.pi / 2 - 0.16, 0.0, 0.0), mat_idx=3)
    # Row of celadon flower-dew perfume flasks (`蔷薇露青瓷瓶`)
    for k in range(5):
        fx = -0.78 + k * 0.22
        add_cyl(bm, 0.055, 0.042, 0.16, (fx, -0.30, 1.23), segs=12, mat_idx=2)
        add_cyl(bm, 0.020, 0.024, 0.07, (fx, -0.30, 1.34), segs=10, mat_idx=2)
        add_sphere(bm, 0.024, (fx, -0.30, 1.38), mat_idx=3)
    # Lacquered vermilion rouge compacts (`胭脂盒`) & mutton-fat jade combs (`玉梳`)
    for k in range(4):
        rx = 0.26 + k * 0.19
        add_cyl(bm, 0.068, 0.068, 0.045, (rx, 0.16, 0.955), segs=14, mat_idx=5)
        add_cyl(bm, 0.058, 0.058, 0.018, (rx, 0.16, 0.985), segs=14, mat_idx=3)
    for k in range(3):
        jx = -0.72 + k * 0.20
        add_box(bm, (0.14, 0.07, 0.022), (jx, 0.18, 0.945), rot=(0.0, 0.0, 0.25 * k - 0.25), bevel=0.006, mat_idx=4)

    out = OUT_DIR / "song_rouge_incense_atelier.glb"
    finalize_and_export("SongRougeIncenseAtelier", bm, [m_rose, m_crim, m_cel, m_gold, m_jade, m_rouge, m_pibo], out)
    return out


def bake_guzheng_music_stage() -> Path:
    """3. `雅乐古筝台`: Carved rosewood *guzheng* zither dais with *shan-shui* screen & incense."""
    reset_scene()
    bm = bmesh.new()
    m_rose = make_textured_mat("Rosewood", "rosewood", rough=0.36)
    m_scr = make_textured_mat("ShanshuiScreen", "shanshui_screen", rough=0.52)
    m_silk = make_textured_mat("CeladonDrape", "celadon_brocade", rough=0.44)
    m_gold = make_pbr_mat("GiltStrings", (0.90, 0.74, 0.30), rough=0.22, metallic=0.92)
    m_ivory = make_pbr_mat("IvoryBridges", (0.92, 0.88, 0.78), rough=0.32)
    m_jade = make_pbr_mat("CeladonCenser", (0.48, 0.72, 0.66), rough=0.24)

    # Low stepped rosewood musician dais + celadon silk mat
    add_box(bm, (2.30, 1.56, 0.18), (0.0, 0.0, 0.09), bevel=0.025, mat_idx=0)
    add_box(bm, (2.06, 1.32, 0.03), (0.0, 0.02, 0.195), bevel=0.01, mat_idx=2)

    # Tri-fold *Qianli Jiangshan* ink-wash acoustic backdrop screen behind zither (`-Y`)
    panels = [(-0.78, -0.50, 0.34), (0.0, -0.62, 0.0), (0.78, -0.50, -0.34)]
    for px, py, rz in panels:
        add_box(bm, (0.76, 0.06, 1.72), (px, py, 1.04), rot=(0.0, 0.0, rz), bevel=0.014, mat_idx=0)
        add_box(bm, (0.64, 0.072, 1.52), (px, py, 1.06), rot=(0.0, 0.0, rz), bevel=0.004, mat_idx=1)

    # Carved A-frame zither legs + 1.62 m curved rosewood *Guzheng* soundbox (`古筝`)
    for sx in (-0.62, 0.62):
        add_box(bm, (0.10, 0.42, 0.56), (sx, 0.14, 0.48), bevel=0.015, mat_idx=0)
    add_box(bm, (1.66, 0.36, 0.11), (0.0, 0.14, 0.81), bevel=0.024, mat_idx=0)
    add_box(bm, (1.58, 0.30, 0.03), (0.0, 0.14, 0.875), bevel=0.008, mat_idx=3)
    # 13 ivory *yan-zhu* (`雁柱`) bridges marching in a graceful S-curve + taut gilt silk strings
    for k in range(13):
        t = k / 12.0
        bx = -0.58 + t * 1.16
        by = 0.04 + 0.20 * t
        add_cyl(bm, 0.014, 0.008, 0.055, (bx, by, 0.91), segs=6, mat_idx=4)
    for s in range(6):
        sy = 0.03 + s * 0.044
        add_box(bm, (1.52, 0.006, 0.006), (0.0, sy, 0.935), mat_idx=3)

    # Musician silk brocade stool + side celadon incense burner on slender pedestal
    add_box(bm, (0.48, 0.34, 0.36), (0.0, 0.58, 0.36), bevel=0.02, mat_idx=0)
    add_box(bm, (0.44, 0.30, 0.05), (0.0, 0.58, 0.56), bevel=0.015, mat_idx=2)
    add_cyl(bm, 0.14, 0.12, 0.68, (0.94, 0.24, 0.52), segs=12, mat_idx=0)
    add_sphere(bm, 0.11, (0.94, 0.24, 0.93), scale=(1.0, 1.0, 0.72), mat_idx=5)

    out = OUT_DIR / "song_guzheng_music_stage.glb"
    finalize_and_export("SongGuzhengMusicStage", bm, [m_rose, m_scr, m_silk, m_gold, m_ivory, m_jade], out)
    return out


def bake_westlake_parasol_stand() -> Path:
    """4. `西湖油纸伞架`: Painted peach-blossom & celadon oil-paper parasols + circular *tuanshan* fans."""
    reset_scene()
    bm = bmesh.new()
    m_rose = make_textured_mat("LacquerBamboo", "rosewood", rough=0.38)
    m_peach = make_textured_mat("PeachParasol", "peach_parasol", rough=0.34)
    m_cel = make_textured_mat("CeladonParasol", "celadon_brocade", rough=0.34)
    m_crim = make_textured_mat("CrimsonParasol", "crimson_gold_silk", rough=0.36)
    m_gold = make_pbr_mat("GiltFerrule", (0.88, 0.72, 0.28), rough=0.25, metallic=0.90)
    m_pibo = make_textured_mat("FanSilk", "pibo_iridescent", rough=0.36)

    # Slotted lacquer parasol display rack
    add_box(bm, (1.42, 0.58, 0.10), (0.0, 0.0, 0.05), bevel=0.02, mat_idx=0)
    for sx in (-0.62, 0.62):
        add_cyl(bm, 0.04, 0.036, 1.08, (sx, 0.0, 0.60), segs=10, mat_idx=0)
    add_box(bm, (1.36, 0.08, 0.07), (0.0, 0.0, 0.98), bevel=0.015, mat_idx=0)

    # 3 dramatic open painted Northern Song oil-paper parasols tilted outward toward passersby!
    parasols = [
        (-0.46, 0.04, 1.62, (0.36, -0.28, 0.0), 1),  # Peach-blossom oil-paper
        (0.02, -0.02, 1.96, (0.28, 0.04, 0.0), 2),   # Celadon brocade crane parasol
        (0.48, 0.06, 1.56, (0.38, 0.30, 0.0), 3),    # Crimson-gold festive parasol
    ]
    for px, py, pz, rot, mat_i in parasols:
        add_cyl(bm, 0.022, 0.018, 1.48, (px, py, pz - 0.68), segs=10, rot=rot, mat_idx=0)
        add_cyl(bm, 0.62, 0.04, 0.24, (px, py, pz), segs=20, rot=rot, mat_idx=mat_i, smooth=True)
        add_sphere(bm, 0.045, (px, py, pz + 0.13), mat_idx=4)

    # 2 painted circular Song silk *Tuanshan* (`团扇`) hand-fans mounted on front bar
    for sx in (-0.26, 0.28):
        add_cyl(bm, 0.012, 0.012, 0.42, (sx, 0.20, 0.88), segs=8, mat_idx=4)
        add_cyl(bm, 0.20, 0.20, 0.016, (sx, 0.21, 1.18), segs=18, rot=(math.pi / 2, 0.0, 0.0), mat_idx=5)

    out = OUT_DIR / "song_westlake_parasol_stand.glb"
    finalize_and_export("SongWestlakeParasolStand", bm, [m_rose, m_peach, m_cel, m_crim, m_gold, m_pibo], out)
    return out


def bake_embroidered_silk_banner() -> Path:
    """5. `流光锦绣彩幡`: Bronze crane-finial pole with layered *Guofeng* brocade silk streamers."""
    reset_scene()
    bm = bmesh.new()
    m_stone = make_pbr_mat("CarvedGranite", (0.48, 0.47, 0.45), rough=0.76)
    m_rose = make_textured_mat("LacquerPole", "rosewood", rough=0.38)
    m_gold = make_pbr_mat("BronzeFinial", (0.86, 0.69, 0.25), rough=0.26, metallic=0.90)
    m_crim = make_textured_mat("CrimsonBanner", "crimson_gold_silk", rough=0.42)
    m_cel = make_textured_mat("CeladonStreamer", "celadon_brocade", rough=0.40)
    m_pibo = make_textured_mat("PiboTassel", "pibo_iridescent", rough=0.36)

    # Octagonal carved stone drum socket + tall cinnabar lacquer pole (`3.85 m`)
    add_cyl(bm, 0.34, 0.28, 0.36, (0.0, 0.0, 0.18), segs=8, mat_idx=0, smooth=False)
    add_cyl(bm, 0.058, 0.044, 3.65, (0.0, 0.0, 2.02), segs=12, mat_idx=1)
    # Gilded lotus collar + soaring finial ornament
    add_sphere(bm, 0.095, (0.0, 0.0, 3.88), scale=(1.0, 1.0, 1.35), mat_idx=2)
    add_box(bm, (0.88, 0.06, 0.06), (0.32, 0.0, 3.52), bevel=0.012, mat_idx=2)

    # Gently undulating main crimson-gold brocade vertical banner (`流光彩幡`)
    pts_main = [(0.38, 0.04 * math.sin(s * 0.7), 3.46 - s * 0.24) for s in range(10)]
    add_ribbon_strip(bm, pts_main, width=0.52, thickness=0.024, mat_idx=3)
    # Flanking twin slender celadon & pearlescent wind-blown silk streamers
    for off_x, mat_i, phase in ((0.06, 4, 0.4), (0.70, 5, 1.4)):
        pts_s = [(off_x + 0.05 * math.sin(s * 0.8 + phase), 0.10 * math.cos(s * 0.6 + phase), 3.46 - s * 0.22) for s in range(9)]
        add_ribbon_strip(bm, pts_s, width=0.14, thickness=0.016, mat_idx=mat_i)
    # Bottom jade-gold weighted bar + silk tassel spheres
    add_cyl(bm, 0.024, 0.024, 0.62, (0.38, 0.0, 1.24), segs=10, rot=(0.0, math.pi / 2, 0.0), mat_idx=2)
    for tx in (0.14, 0.38, 0.62):
        add_cyl(bm, 0.032, 0.012, 0.22, (tx, 0.0, 1.10), segs=8, mat_idx=3)

    out = OUT_DIR / "song_embroidered_silk_banner.glb"
    finalize_and_export("SongEmbroideredSilkBanner", bm, [m_stone, m_rose, m_gold, m_crim, m_cel, m_pibo], out)
    return out


def bake_lantern_flower_arch() -> Path:
    """6. `花朝宫灯彩楼`: Northern Song floral festival archway with silk garlands & palace lanterns."""
    reset_scene()
    bm = bmesh.new()
    m_stone = make_pbr_mat("GranitePlinth", (0.49, 0.48, 0.46), rough=0.76)
    m_rose = make_textured_mat("CinnabarTimber", "rosewood", rough=0.40)
    m_gold = make_pbr_mat("GiltTrim", (0.88, 0.70, 0.24), rough=0.26, metallic=0.90)
    m_blossom = make_pbr_mat("PeachBlossom", (0.94, 0.62, 0.68), rough=0.52)
    m_leaf = make_pbr_mat("SpringLeaf", (0.24, 0.44, 0.24), rough=0.58)
    m_pibo = make_textured_mat("FestivalRibbon", "pibo_iridescent", rough=0.38)
    m_lantern = make_textured_mat("PalaceLantern", "lantern_silk", rough=0.36, emissive_strength=1.15)

    # Twin stone drum bases + 4.35 m tall timber gateway columns (`span = 4.6 m`, plenty of hero clearance!)
    for sx in (-2.30, 2.30):
        add_cyl(bm, 0.38, 0.32, 0.44, (sx, 0.0, 0.22), segs=8, mat_idx=0, smooth=False)
        add_cyl(bm, 0.16, 0.14, 4.10, (sx, 0.0, 2.45), segs=12, mat_idx=1)
        # Bracket capitals (`斗拱`)
        add_box(bm, (0.56, 0.56, 0.22), (sx, 0.0, 4.46), bevel=0.02, mat_idx=2)

    # Curved double-tier *Yingzao Fashi* lintel beams + slate-tiled pitched canopy roof + plaque!
    add_box(bm, (5.40, 0.28, 0.24), (0.0, 0.0, 4.16), bevel=0.024, mat_idx=1)
    add_box(bm, (5.84, 0.44, 0.18), (0.0, 0.0, 4.58), bevel=0.025, mat_idx=1)
    # Pitched dark-slate Song archway canopy slopes with upturned corner ridges (museum-grade!)
    add_box(bm, (6.05, 0.72, 0.08), (0.0, 0.28, 4.82), rot=(0.34, 0.0, 0.0), bevel=0.014, mat_idx=0)
    add_box(bm, (6.05, 0.72, 0.08), (0.0, -0.28, 4.82), rot=(-0.34, 0.0, 0.0), bevel=0.014, mat_idx=0)
    add_box(bm, (6.16, 0.14, 0.12), (0.0, 0.0, 4.98), bevel=0.016, mat_idx=2)  # Gilded ridge crest
    add_box(bm, (1.68, 0.12, 0.50), (0.0, 0.16, 4.38), bevel=0.018, mat_idx=2)  # Central carved plaque frame

    # Delicate sculpted peach-blossom boughs (`折枝桃花`) cascading along beam corners (fine clusters, zero big spheres!)
    for side in (-1.0, 1.0):
        # Curved wooden branch sweeping outward from bracket capital
        bough = [
            (side * 2.10, 0.18, 4.18),
            (side * 2.48, 0.24, 4.26),
            (side * 2.86, 0.20, 4.38),
            (side * 3.12, 0.14, 4.24),
        ]
        add_ribbon_strip(bm, bough, width=0.045, thickness=0.038, mat_idx=1)
        for k in range(14):
            t = k / 13.0
            bx = side * (1.75 + t * 1.42)
            by = 0.20 + 0.08 * math.sin(k * 1.9)
            bz = 4.20 + 0.18 * math.sin(t * math.pi) + 0.06 * math.cos(k * 2.3)
            # Fine blossom cluster (4–6 cm florets + tiny emerald leaf buds)
            add_sphere(bm, 0.052, (bx, by, bz), scale=(1.1, 0.75, 0.9), segs=7, rings=5, mat_idx=3)
            add_sphere(bm, 0.038, (bx + side * 0.04, by + 0.03, bz - 0.03), segs=6, rings=4, mat_idx=3)
            if k % 2 == 0:
                add_box(bm, (0.09, 0.035, 0.014), (bx, by - 0.02, bz - 0.04), rot=(0.3, 0.4 * side, k * 0.6), mat_idx=4)

    # Flowing festival *pibo* silk swag draped gracefully under the arch lintel
    swag = [(-2.1 + 4.2 * (s / 12.0), 0.12, 4.02 - 0.34 * math.sin((s / 12.0) * math.pi)) for s in range(13)]
    add_ribbon_strip(bm, swag, width=0.16, thickness=0.018, mat_idx=5)

    # Twin glowing hexagonal Song palace lanterns suspended cleanly at x = ±1.48 m (`z = 3.38 m` high)
    for sx in (-1.48, 1.48):
        add_cyl(bm, 0.018, 0.018, 0.42, (sx, 0.0, 3.92), segs=8, mat_idx=2)
        add_cyl(bm, 0.24, 0.24, 0.46, (sx, 0.0, 3.48), segs=6, mat_idx=6, smooth=False)
        add_cyl(bm, 0.28, 0.16, 0.12, (sx, 0.0, 3.74), segs=6, mat_idx=2, smooth=False)
        add_cyl(bm, 0.18, 0.24, 0.10, (sx, 0.0, 3.22), segs=6, mat_idx=2, smooth=False)
        add_cyl(bm, 0.036, 0.012, 0.28, (sx, 0.0, 3.04), segs=8, mat_idx=5)

    out = OUT_DIR / "song_lantern_flower_arch.glb"
    finalize_and_export(
        "SongLanternFlowerArch",
        bm,
        [m_stone, m_rose, m_gold, m_blossom, m_leaf, m_pibo, m_lantern],
        out,
    )
    return out


def main() -> None:
    t0 = time.perf_counter()
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    TMP_DIR.mkdir(parents=True, exist_ok=True)
    bakers = [
        bake_guofeng_pibo_crest,
        bake_rouge_incense_atelier,
        bake_guzheng_music_stage,
        bake_westlake_parasol_stand,
        bake_embroidered_silk_banner,
        bake_lantern_flower_arch,
    ]
    for fn in bakers:
        p = fn()
        print(f"[m47_bakery] baked {p.name} ({p.stat().st_size / 1024.0:.1f} KiB)")
    print(f"[m47_bakery] all 6 M47 Guofeng couture & diegetic GLBs baked in {time.perf_counter() - t0:.2f} s")


if __name__ == "__main__":
    main()
