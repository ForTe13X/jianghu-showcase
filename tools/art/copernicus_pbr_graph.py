#!/usr/bin/env python3
"""Wave-19 (`M127`) W19-1 — Native Houdini 22.0.508 Indie Copernicus (`copnet` / COPs 2.0) PBR Baker.

Cooks strictly seamless (toroidal wrap) high-frequency procedural surface fields and OpenGL `+Y`
tangent-space normal maps via genuine SideFX Houdini `22.0.508` Indie Copernicus nodes
(`worleynoise`, `fractalnoise`, `curlnoise`, `distort`, `file`, `channelextract`, `heighttonormal`,
`rop_image`).

Host & Compute Safety:
  - Always isolates headless `hython` via `tool_paths.build_houdini_safe_env(ocl_device="CPU", max_threads=8)`
    so ZERO temp/pref/OCL cache bytes ever touch `C:` and ZERO GPU contention hits RTX 4090!
  - Batches an arbitrary list of material recipes in ONE `hython` process so Houdini startup cost
    is paid once (~3 s) rather than per material.
  - Strictly validates Indie/Core license (never silently accepts Apprentice watermarks).

Usage (standalone or invoked by `tools/art/pbr_material_compiler.py`):
    python tools/art/copernicus_pbr_graph.py --stems song-cinema-glazed-tile song-cinema-ashlar-wall --size 512 --out-dir E:\\tmp\\jianghu\\cop_pbr
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time
from typing import Any

import numpy as np
from PIL import Image

REPO_ROOT = Path(__file__).resolve().parents[2]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from tools.art.tool_paths import (  # noqa: E402
    build_houdini_safe_env,
    find_houdini_executable,
    houdini_batch_session,
    houdini_scratch_dir,
    resolve_temp_dir,
)

DEFAULT_COP_STAGE = resolve_temp_dir("jianghu") / "houdini_pbr_cop"

# Archetype-specific Copernicus node parameters so each physical material class gets true
# multi-scale procedural surface structure (cellular stone/grit, anisotropic timber/silk/hair,
# hand-troweled plaster, fired clay pores, pebbled leather).
COP_ARCHETYPE_PRESETS: dict[str, dict[str, Any]] = {
    "clay_roof_tile": {
        "worley_freq": 10.0,
        "worley_jitter": 0.88,
        "grit_freq": 28.0,
        "grit_type": "alligator",
        "aniso": (1.0, 1.0),
        "warp_amp": 0.14,
        "h2n_scale": 0.045,
    },
    "kiln_brick": {
        "worley_freq": 14.0,
        "worley_jitter": 0.92,
        "grit_freq": 32.0,
        "grit_type": "alligator",
        "aniso": (1.2, 0.9),
        "warp_amp": 0.18,
        "h2n_scale": 0.052,
    },
    "bluestone_cobble": {
        "worley_freq": 9.0,
        "worley_jitter": 0.85,
        "grit_freq": 30.0,
        "grit_type": "alligator",
        "aniso": (1.0, 1.0),
        "warp_amp": 0.16,
        "h2n_scale": 0.050,
    },
    "packed_earth": {
        "worley_freq": 16.0,
        "worley_jitter": 0.95,
        "grit_freq": 34.0,
        "grit_type": "alligator",
        "aniso": (1.0, 1.0),
        "warp_amp": 0.22,
        "h2n_scale": 0.042,
    },
    "lime_plaster": {
        "worley_freq": 12.0,
        "worley_jitter": 0.90,
        "grit_freq": 36.0,
        "grit_type": "perlin",
        "aniso": (1.15, 0.85),
        "warp_amp": 0.24,
        "h2n_scale": 0.036,
    },
    "weathered_timber": {
        "worley_freq": 8.0,
        "worley_jitter": 0.78,
        "grit_freq": 22.0,
        "grit_type": "perlin",
        "aniso": (4.5, 0.28),
        "warp_amp": 0.16,
        "h2n_scale": 0.055,
    },
    "vermilion_lacquer": {
        "worley_freq": 10.0,
        "worley_jitter": 0.80,
        "grit_freq": 26.0,
        "grit_type": "perlin",
        "aniso": (3.8, 0.34),
        "warp_amp": 0.14,
        "h2n_scale": 0.042,
    },
    "glazed_ceramic": {
        "worley_freq": 12.0,
        "worley_jitter": 0.88,
        "grit_freq": 24.0,
        "grit_type": "perlin",
        "aniso": (1.0, 1.0),
        "warp_amp": 0.12,
        "h2n_scale": 0.038,
    },
    "woven_linen_silk": {
        "worley_freq": 18.0,
        "worley_jitter": 0.70,
        "grit_freq": 38.0,
        "grit_type": "perlin",
        "aniso": (1.8, 0.6),
        "warp_amp": 0.10,
        "h2n_scale": 0.040,
    },
    "pebbled_leather": {
        "worley_freq": 24.0,
        "worley_jitter": 0.92,
        "grit_freq": 32.0,
        "grit_type": "alligator",
        "aniso": (1.0, 1.0),
        "warp_amp": 0.15,
        "h2n_scale": 0.046,
    },
    "horse_coat_hair": {
        "worley_freq": 14.0,
        "worley_jitter": 0.82,
        "grit_freq": 30.0,
        "grit_type": "perlin",
        "aniso": (0.28, 4.8),
        "warp_amp": 0.18,
        "h2n_scale": 0.044,
    },
    "bark_foliage": {
        "worley_freq": 11.0,
        "worley_jitter": 0.86,
        "grit_freq": 26.0,
        "grit_type": "alligator",
        "aniso": (0.35, 3.6),
        "warp_amp": 0.22,
        "h2n_scale": 0.056,
    },
}


def _in_hython() -> bool:
    return "hou" in sys.modules or Path(sys.executable).stem.lower() == "hython"


def _load_cop_f32(path: Path) -> np.ndarray:
    with Image.open(path) as im:
        arr = np.asarray(im, dtype=np.float32)
    if arr.max() > 255.5:
        arr /= 65535.0
    else:
        arr /= 255.0
    return np.clip(arr, 0.0, 1.0).astype(np.float32)


def _norm01(arr: np.ndarray, lo: float = 1.5, hi: float = 98.5) -> np.ndarray:
    p0, p1 = np.percentile(arr, [lo, hi])
    return np.clip((arr - float(p0)) / max(float(p1 - p0), 1e-5), 0.0, 1.0).astype(np.float32)


def _render_cop_node(
    copnet: Any,
    src_node: Any,
    out_idx: int,
    out_path: Path,
    *,
    size: int,
    border: str = "wrap",
) -> np.ndarray:
    if out_path.exists():
        out_path.unlink()
    rop = copnet.createNode("rop_image")
    try:
        rop.setInput(0, src_node, out_idx)
        rop.parm("setres").set(1)
        rop.parm("res1").set(int(size))
        rop.parm("res2").set(int(size))
        rop.parm("setborder").set(1)
        rop.parm("border").set(border)
        rop.parm("colorconversion").set("raw")
        out_path.parent.mkdir(parents=True, exist_ok=True)
        rop.parm("copoutput").set(out_path.as_posix())
        rop.parm("execute").pressButton()
        if errors := rop.errors():
            raise RuntimeError(f"Copernicus rop_image error for {out_path.name}: {' '.join(errors)}")
    finally:
        rop.destroy()
    return _load_cop_f32(out_path)


def _cook_height_to_normal_cop(
    copnet: Any,
    height_f32: np.ndarray,
    tmp_dir: Path,
    tag: str,
    *,
    scale: float = 5.4,
) -> np.ndarray:
    """Convert a sculpted seamless 16-bit heightfield via Copernicus `heighttonormal` -> OpenGL +Y u8."""
    size = int(height_f32.shape[0])
    h16_path = tmp_dir / f"_{tag}_h16.png"
    nrm_path = tmp_dir / f"_{tag}_cop_nrm.png"
    h16 = np.clip(np.rint(np.clip(height_f32, 0.0, 1.0) * 65535.0), 0, 65535).astype(np.uint16)
    Image.fromarray(h16).save(h16_path, format="PNG")

    fnode = copnet.createNode("file", f"{tag}_hin")
    fnode.parm("filename").set(h16_path.as_posix())
    fnode.parm("border").set("wrap")
    fnode.parm("reload").pressButton()
    fnode.parm("addaovs").pressButton()
    fnode.cook(force=True)

    ch = copnet.createNode("channelextract", f"{tag}_hr")
    ch.setInput(0, fnode, 0)

    h2n = copnet.createNode("heighttonormal", f"{tag}_h2n")
    h2n.setInput(0, ch, 0)
    h2n.parm("normaltype").set("offset")
    h2n.parm("scale").set(float(scale))
    h2n.parm("kernel").set(1)
    h2n.parm("readoutside").set(1)

    raw_nrm = _render_cop_node(copnet, h2n, 0, nrm_path, size=size, border="wrap")
    h2n.destroy()
    ch.destroy()
    fnode.destroy()

    v = raw_nrm[:, :, :3] * 2.0 - 1.0
    # Verify OpenGL (+Y up) orientation against toroidal central difference of input heightfield:
    # OpenGL expects nx ~ -dh/dx and ny ~ +dh/dy (where row y increases downward, so dh/d(row) > 0 => ny > 0).
    dh_dx = 0.5 * (np.roll(height_f32, -1, axis=1) - np.roll(height_f32, 1, axis=1))
    dh_dy = 0.5 * (np.roll(height_f32, -1, axis=0) - np.roll(height_f32, 1, axis=0))
    if float(np.mean(v[:, :, 0] * (-dh_dx))) < 0.0:
        v[:, :, 0] = -v[:, :, 0]
    if float(np.mean(v[:, :, 1] * dh_dy)) < 0.0:
        v[:, :, 1] = -v[:, :, 1]
    v[:, :, 2] = np.maximum(v[:, :, 2], 0.06)
    v /= np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-6)
    return np.clip(np.rint((v * 0.5 + 0.5) * 255.0), 0, 255).astype(np.uint8)


def _cook_noise_pack_in_copnet(
    copnet: Any,
    stem: str,
    archetype: str,
    size: int,
    tmp_dir: Path,
) -> dict[str, np.ndarray]:
    """Generate 3 strictly seamless Copernicus noise layers for one material stem."""
    preset = COP_ARCHETYPE_PRESETS.get(archetype, COP_ARCHETYPE_PRESETS["bluestone_cobble"])
    seed_bytes = hashlib.sha256(f"w19_cop::{stem}::{archetype}".encode("utf-8")).digest()
    off_x = (int.from_bytes(seed_bytes[0:2], "little") / 65535.0) * 1.7 + 0.11
    off_y = (int.from_bytes(seed_bytes[2:4], "little") / 65535.0) * 1.7 + 0.17
    tag = hashlib.sha256(stem.encode("utf-8")).hexdigest()[:8]

    # 1. Seamless Curl warp vector field
    curl = copnet.createNode("curlnoise", f"c_{tag}")
    curl.parm("istiled").set(1)
    curl.parm("tilesizex").set(2.0)
    curl.parm("tilesizey").set(2.0)
    curl.parm("elementsize").set(2.0 / 4.0)
    curl.parm("maxoctaves").set(3)
    curl.parm("roughness").set(0.52)
    curl.parm("amplitude").set(float(preset["warp_amp"]))

    # 2. Seamless Worley cellular F1 & F2-F1 edge field (crystal/mortar/fracture/pore micro-structure)
    wor = copnet.createNode("worleynoise", f"w_{tag}")
    wor.parm("dotiled").set(1)
    wor.parm("tilesizex").set(2.0)
    wor.parm("tilesizey").set(2.0)
    wor.parm("elementsize").set(2.0 / float(preset["worley_freq"]))
    wor.parm("jitter").set(float(preset["worley_jitter"]))
    wor.parm("offx").set(off_x)
    wor.parm("offy").set(off_y)

    w_dist = copnet.createNode("distort", f"wd_{tag}")
    w_dist.setInput(0, wor, 0)
    w_dist.setInput(1, curl, 0)
    w_dist.parm("border").set("wrap")
    w_dist.parm("scale").set(0.035)

    w2_dist = copnet.createNode("distort", f"wd2_{tag}")
    w2_dist.setInput(0, wor, 1)
    w2_dist.setInput(1, curl, 0)
    w2_dist.parm("border").set("wrap")
    w2_dist.parm("scale").set(0.035)

    # 3. High-frequency anisotropic/isotropic fractal micro-grain (plaster sand, kiln pores, wood fibers)
    grit = copnet.createNode("fractalnoise", f"g_{tag}")
    grit.parm("noisetype").set(str(preset["grit_type"]))
    grit.parm("dotiled").set(1)
    grit.parm("tilesizex").set(2.0)
    grit.parm("tilesizey").set(2.0)
    grit.parm("elementsize").set(2.0 / float(preset["grit_freq"]))
    grit.parm("elementscalex").set(float(preset["aniso"][0]))
    grit.parm("elementscaley").set(float(preset["aniso"][1]))
    grit.parm("amp").set(0.95)
    grit.parm("center").set(0.5)
    grit.parm("offx").set(off_x + 0.31)
    grit.parm("offy").set(off_y + 0.47)

    # 4. Mid-frequency organic surface weathering / wear modulation
    wear = copnet.createNode("fractalnoise", f"m_{tag}")
    wear.parm("noisetype").set("perlin")
    wear.parm("dotiled").set(1)
    wear.parm("tilesizex").set(2.0)
    wear.parm("tilesizey").set(2.0)
    wear.parm("elementsize").set(2.0 / 6.0)
    wear.parm("amp").set(0.90)
    wear.parm("center").set(0.5)
    wear.parm("offx").set(off_x + 0.73)
    wear.parm("offy").set(off_y + 0.29)

    d1 = _render_cop_node(copnet, w_dist, 0, tmp_dir / f"_{tag}_d1.png", size=size, border="wrap")
    d2 = _render_cop_node(copnet, w2_dist, 0, tmp_dir / f"_{tag}_d2.png", size=size, border="wrap")
    g_raw = _render_cop_node(copnet, grit, 0, tmp_dir / f"_{tag}_grit.png", size=size, border="wrap")
    w_raw = _render_cop_node(copnet, wear, 0, tmp_dir / f"_{tag}_wear.png", size=size, border="wrap")

    for node in (wear, grit, w2_dist, w_dist, wor, curl):
        node.destroy()

    d1m = d1[:, :, 0] if d1.ndim == 3 else d1
    d2m = d2[:, :, 0] if d2.ndim == 3 else d2
    gm = g_raw[:, :, 0] if g_raw.ndim == 3 else g_raw
    wm = w_raw[:, :, 0] if w_raw.ndim == 3 else w_raw

    return {
        "worley_edge": _norm01(np.maximum(0.0, d2m - d1m), 1.0, 99.0),
        "micro_grit": _norm01(gm, 1.5, 98.5),
        "macro_wear": _norm01(wm, 2.0, 98.0),
    }


def _run_hython_worker(job_spec_path: Path) -> int:
    """Execute inside `hython.exe`: cook Copernicus fields + `heighttonormal` for all jobs in 1 session."""
    hou = houdini_batch_session()
    t0 = time.perf_counter()
    if hou.isApprentice():
        raise RuntimeError("Refusing Houdini Apprentice watermarked cook; Indie/Core license required.")

    license_name = str(hou.licenseCategory())
    hou_version = hou.applicationVersionString()
    job = json.loads(job_spec_path.read_text(encoding="utf-8"))
    size = int(job["size"])
    out_dir = houdini_scratch_dir(Path(job["out_dir"]))
    out_dir.mkdir(parents=True, exist_ok=True)
    tmp_dir = out_dir / "_cop_tmp"
    tmp_dir.mkdir(parents=True, exist_ok=True)

    hou.hipFile.clear(suppress_save_prompt=True)
    obj = hou.node("/obj")
    copnet = obj.createNode("copnet", "w19_anti_rubber_pbr_copnet")

    # Import compiler heightfield builder so Copernicus `heighttonormal` cooks the EXACT final
    # sculpted heightfield (tiles, bricks, flagstones, timber planks) into unit OpenGL normals!
    from tools.art.pbr_material_compiler import synthesize_material_arrays  # noqa: E402

    results: list[dict[str, Any]] = []
    for item in job["items"]:
        ts = time.perf_counter()
        stem = str(item["stem"])
        archetype = str(item["archetype"])
        cop_fields = _cook_noise_pack_in_copnet(copnet, stem, archetype, size, tmp_dir)

        # Build full sculpted Albedo + Height + ARM incorporating Copernicus noise layers
        albedo_u8, height_f32, arm_u8, _py_nrm_u8, meta = synthesize_material_arrays(
            stem=stem,
            archetype=archetype,
            size=size,
            cop_fields=cop_fields,
        )

        # Cook final tangent-space normal through genuine Houdini 22 Copernicus `heighttonormal`
        h2n_scale = float(meta.get("cop_h2n_scale", COP_ARCHETYPE_PRESETS.get(archetype, {}).get("h2n_scale", 5.6)))
        tag = hashlib.sha256(stem.encode("utf-8")).hexdigest()[:8]
        cop_nrm_u8 = _cook_height_to_normal_cop(copnet, height_f32, tmp_dir, tag, scale=h2n_scale)

        p_alb = out_dir / f"{stem}-Diffuse.png"
        p_nrm = out_dir / f"{stem}-nor_gl.png"
        p_arm = out_dir / f"{stem}-arm.png"
        Image.fromarray(albedo_u8, "RGB").save(p_alb, format="PNG")
        Image.fromarray(cop_nrm_u8, "RGB").save(p_nrm, format="PNG")
        Image.fromarray(arm_u8, "RGB").save(p_arm, format="PNG")

        results.append(
            {
                "stem": stem,
                "archetype": archetype,
                "size": size,
                "albedo_png": str(p_alb),
                "normal_png": str(p_nrm),
                "arm_png": str(p_arm),
                "elapsed_s": round(time.perf_counter() - ts, 3),
                "meta": meta,
            }
        )

    copnet.destroy()
    receipt = {
        "backend": "houdini_copernicus_22",
        "houdini_version": hou_version,
        "license": license_name,
        "ocl_device": os.environ.get("HOUDINI_OCL_DEVICETYPE", "CPU"),
        "max_threads": os.environ.get("HOUDINI_MAXTHREADS", "8"),
        "total_elapsed_s": round(time.perf_counter() - t0, 3),
        "items": results,
    }
    receipt_path = out_dir / "copernicus_batch_receipt.json"
    receipt_path.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    print(
        f"[copernicus_pbr] PASS Houdini {hou_version} ({license_name}, OCL={receipt['ocl_device']}) | "
        f"{len(results)} materials @ {size}x{size} in {receipt['total_elapsed_s']:.2f}s -> {out_dir}"
    )
    return 0


def run_copernicus_batch(
    items: list[dict[str, str]],
    *,
    size: int = 512,
    out_dir: Path | None = None,
    max_threads: int = 8,
) -> dict[str, Any]:
    """Launch ONE isolated `hython.exe` Copernicus COPs 2.0 session and return the cook receipt."""
    hython = find_houdini_executable("hython")
    if hython is None:
        raise FileNotFoundError("Houdini hython executable not found via tool_paths.find_houdini_executable('hython').")

    stage_dir = houdini_scratch_dir(out_dir if out_dir is not None else DEFAULT_COP_STAGE)
    stage_dir.mkdir(parents=True, exist_ok=True)
    job_path = stage_dir / "copernicus_batch_job.json"
    job_path.write_text(
        json.dumps({"size": int(size), "out_dir": str(stage_dir), "items": items}, indent=2) + "\n",
        encoding="utf-8",
    )

    if _in_hython():
        rc = _run_hython_worker(job_path)
        if rc != 0:
            raise RuntimeError(f"Copernicus in-process batch failed (rc={rc})")
    else:
        env = build_houdini_safe_env(ocl_device="CPU", max_threads=max_threads)
        env["PYTHONPATH"] = str(REPO_ROOT) + (os.pathsep + env["PYTHONPATH"] if env.get("PYTHONPATH") else "")
        res = subprocess.run(
            [str(hython), str(Path(__file__).resolve()), "--worker-job", str(job_path)],
            env=env,
            capture_output=True,
            text=True,
            check=False,
        )
        if res.returncode != 0:
            raise RuntimeError(
                f"Houdini Copernicus batch failed (rc={res.returncode}):\n"
                f"STDOUT:\n{res.stdout[-1500:]}\nSTDERR:\n{res.stderr[-1500:]}"
            )
        if res.stdout.strip():
            print(res.stdout.strip())

    receipt_path = stage_dir / "copernicus_batch_receipt.json"
    return json.loads(receipt_path.read_text(encoding="utf-8"))


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="Houdini 22.0.508 Indie Copernicus PBR micro-detail baker")
    ap.add_argument("--worker-job", type=str, default="", help="Internal hython worker job JSON")
    ap.add_argument("--stems", nargs="+", default=["song-cinema-glazed-tile"], help="Material stems to cook")
    ap.add_argument("--archetype", type=str, default="", help="Override archetype for all stems")
    ap.add_argument("--size", type=int, default=512, help="PoT texture size (default 512)")
    ap.add_argument("--out-dir", type=str, default=str(DEFAULT_COP_STAGE), help="Off-C: output directory")
    args = ap.parse_args(argv)

    if args.worker_job:
        return _run_hython_worker(Path(args.worker_job))

    from tools.art.pbr_material_compiler import RUBBER_WORLD_RECIPES  # noqa: E402

    items = []
    for st in args.stems:
        arch = args.archetype or RUBBER_WORLD_RECIPES.get(st, {}).get("archetype", "bluestone_cobble")
        items.append({"stem": st, "archetype": arch})
    receipt = run_copernicus_batch(items, size=args.size, out_dir=Path(args.out_dir))
    print(f"[copernicus_pbr] receipt -> {Path(args.out_dir) / 'copernicus_batch_receipt.json'} ({len(receipt['items'])} items)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
