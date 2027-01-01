"""Read the shipped effect, fracture and weapon data to estimate texture and mesh memory."""
from __future__ import annotations

import hashlib
import json
from pathlib import Path

from PIL import Image

MIB = 1 << 20
R3 = {"wine_jar", "tea_table", "wood_bench", "stone_guardian_lion"}
ACTIVE = {
    "water_slash_flow.png", "water_caustics.png", "fire_arc_noise.png", "fissure_pom_height.png",
    "fissure_pom_normal.png", "wet_blood_decal.png", "pyro_6way_pos.png", "pyro_6way_neg.png", "pyro_6way_flow.png",
}
# Same dimensions as the live mist, arc noise and Low64k compute layouts.
# The laboratory checks the resulting bytes against its real allocations.
MIST = 128 * 128 * 4
ARC_NOISE = 64 * 64 * 4
PBD = 2 * 65_536 * 32 + (64 * 16 * 64) * (1 + 8) * 4 + 160
BUDGET = 24 * MIB


def _mib(n: int) -> float:
    return round(n / MIB, 4)


def _rgba8_mip_bytes(w: int, h: int) -> int:
    """Include the base level and the last 1×1 texel, including non-square tails."""
    total = 0
    while True:
        total += w * h * 4
        if w == h == 1:
            return total
        w, h = max(1, w // 2), max(1, h // 2)


def _texture(path: Path, folder: str) -> dict:
    with Image.open(path) as image:
        w, h = image.size
        if image.format != "PNG" or w & (w - 1) or h & (h - 1):
            raise ValueError(f"Expected power-of-two PNG for {path.name}")
    size = w * h * 4
    return {
        "asset_rel_path": f"{folder}/{path.name}", "width": w, "height": h,
        "disk_bytes": path.stat().st_size, "gpu_vram_base_bytes": size,
        "gpu_vram_with_mips_bytes": _rgba8_mip_bytes(w, h),
        "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
    }


def _clips(rbd: Path) -> tuple[int, int, int, int]:
    pack = json.loads((rbd / "rbd_vat_pack_manifest.json").read_bytes())
    sizes = {}
    png = 0
    for p in pack["props"]:
        name = p["prop_id"]
        if not name.isidentifier() or name in sizes:
            raise ValueError(f"Invalid or repeated prop {name}")
        path = rbd / f"{name}_rbd_motion.vat"
        # Pivot plus one four-float texel for displacement and one for rotation per piece per frame.
        size = p["piece_count"] * (1 + 2 * p["frame_count"]) * 16
        if size != path.stat().st_size or size != p["vram_rgba32f_bytes"] or size <= 0:
            raise ValueError(f"Unexpected motion length for {name}")
        sizes[name] = size
        if name in R3:
            png += 2 * p["tex_width"] * p["tex_height"] * 4
    total = sum(sizes.values())
    if len(sizes) != pack["prop_count"] or total != pack["rbd_vat_rgba32f_bytes"] or not R3 <= sizes.keys():
        raise ValueError("Incomplete fracture inventory")
    subset = sum(sizes[k] for k in R3)
    if subset > 0.80 * MIB or total > 1.20 * MIB:
        raise ValueError("Fracture upload exceeds the four-prop or full pack budget")
    return len(sizes), subset, png, total


def _headroom(base: int, mips: int) -> None:
    # These checks cover all maps, all motion textures and weapon buffers.
    # Use bytes so a single byte over budget cannot hide in the rounded report.
    if BUDGET - base < 8 * MIB:
        raise ValueError("Less than 8 MiB left after base textures, motion and weapons")
    if mips + PBD > BUDGET:
        excess = mips + PBD - BUDGET
        raise ValueError(f"Full mip projection with 64K particles exceeds 24 MiB by {excess} byte{'s' if excess > 1 else ''}")


def measure(vfx: Path, rbd: Path, weapons: list[dict]) -> dict:
    maps = {p.name: _texture(p, "pbr/vfx") for p in sorted(vfx.glob("*.png"))}
    if not ACTIVE <= maps.keys():
        raise ValueError("Missing core VFX map")
    entries = json.loads((vfx / "vfx_manifest.json").read_bytes())["entries"]
    if len(maps) != len(entries) or maps.keys() != {row["file"] for row in entries}:
        raise ValueError("The VFX manifest and texture directory disagree")
    for entry in entries:
        measured = maps[entry["file"]]
        if (any(measured[k] != entry[k] for k in ("asset_rel_path", "sha256", "width", "height"))
                or measured["disk_bytes"] != entry["bytes"]):
            raise ValueError(f"Stale texture metadata for {entry['file']}")
    count, subset, fallback, motion = _clips(rbd)
    buffers = sum(item["gpu_mesh_bytes"] for item in weapons)
    if any(item["texture_vram_bytes"] for item in weapons) or buffers <= 0:
        raise ValueError("Expected untextured weapons with vertex and index buffers")
    active = sum(maps[k]["gpu_vram_base_bytes"] for k in ACTIVE)
    base = sum(row["gpu_vram_base_bytes"] for row in maps.values())
    mips = sum(row["gpu_vram_with_mips_bytes"] for row in maps.values())
    pyro = [row for name, row in maps.items() if "_6way_" in name]
    pyro_mips = sum(row["gpu_vram_with_mips_bytes"] for row in pyro)
    live = active + MIST + ARC_NOISE + subset
    runtime = live + buffers
    all_base = base + motion + MIST + ARC_NOISE + buffers
    all_mips = mips + motion + MIST + ARC_NOISE + buffers
    _headroom(all_base, all_mips)
    if pyro_mips > 10.8 * MIB or live > 14 * MIB:
        raise ValueError("Pyro or active VFX budget exceeded")

    # The surface comparison uses nine active maps and a pair of fallback PNGs.
    # It is independent of both float upload estimates below.
    surfaces = [row for name, row in maps.items() if name in ACTIVE]
    breakdown = surfaces + [_texture(rbd / f"wine_jar_rbd_{kind}.png", "models/rbd_vat") for kind in ("pos", "rot")]
    surface_mips = sum(row["gpu_vram_with_mips_bytes"] for row in breakdown)
    if surface_mips > 14 * MIB:
        raise ValueError("Surface comparison exceeds 14 MiB with mipmaps")
    return {
        "total_vfx_vram_mib": _mib(sum(row["gpu_vram_base_bytes"] for row in breakdown)),
        "total_vfx_vram_with_mips_mib": _mib(surface_mips),
        "total_vfx_disk_mib": _mib(sum(row["disk_bytes"] for row in breakdown)),
        "vfx_vram_breakdown": breakdown,
        "vfx_vram_budget_mib": 14.0,
        "r4_vram_audit": {
            "budget_total_new_vfx_vram_mib": _mib(BUDGET),
            "required_pbd_headroom_mib": 8.0,
            "estimated_gpu_pbd_low64k_mib": _mib(PBD),
            "gpu_pbd_low64k_bytes": PBD,
            "active_texture_bytes": live,
            "vfx_active_9_base_mib": _mib(active),
            "vfx_all_base_mib": _mib(base),
            "vfx_all_with_mips_mib": _mib(mips),
            "procedural_texture_bytes": MIST + ARC_NOISE,
            "rbd_vat_4prop_rgba8_mib": _mib(fallback),
            "rbd_vat_4prop_rgba32f_mib": _mib(subset),
            "weapons_texture_vram_mib": 0.0,
            "weapons_mesh_gpu_vbo_ibo_mib": _mib(buffers),
            "weapons_disk_total_bytes": sum(item["file_bytes"] for item in weapons),
            "pre_pbd_runtime_total_mib": _mib(runtime),
            "pre_pbd_all_base_total_mib": _mib(all_base),
            "pre_pbd_all_with_mips_total_mib": _mib(all_mips),
            "headroom_for_gpu_pbd_runtime_mib": _mib(BUDGET - runtime),
            "headroom_for_gpu_pbd_all_base_mib": _mib(BUDGET - all_base),
            "headroom_for_gpu_pbd_all_with_mips_mib": _mib(BUDGET - all_mips),
            "projected_r4_total_runtime_with_64k_pbd_mib": _mib(runtime + PBD),
            "projected_r4_total_all_mips_with_64k_pbd_mib": _mib(all_mips + PBD),
        },
        "u4_vram_audit": {
            "vfx_png_count": len(maps),
            "vfx_all_base_mib": _mib(base),
            "vfx_all_with_mips_mib": _mib(mips),
            "pyro_4element_base_mib": _mib(sum(row["gpu_vram_base_bytes"] for row in pyro)),
            "pyro_4element_with_mips_mib": _mib(pyro_mips),
            "pyro_4element_budget_mib": 10.8,
            "rbd_vat_prop_count": count,
            "rbd_vat_r3_4prop_mib": _mib(subset),
            "rbd_vat_11prop_rgba32f_mib": _mib(motion),
            "rbd_vat_budget_mib": 1.2,
            "weapons_texture_vram_mib": 0.0,
            "weapons_vbo_ibo_mib": _mib(buffers),
            "procedural_texture_bytes": MIST,
            "total_pre_pbd_base_mib": _mib(base + MIST + motion),
            "total_pre_pbd_with_mips_mib": _mib(mips + MIST + motion),
            "projected_total_with_64k_pbd_base_mib": _mib(base + MIST + motion + PBD),
            "projected_total_with_64k_pbd_mips_mib": _mib(mips + MIST + motion + PBD),
            "u4_budget_mib": _mib(BUDGET),
        },
    }


def reports(assets: Path, rbd: Path | None = None) -> tuple[dict, dict]:
    """Return both updated manifests. A scratch fracture bake can be evaluated before publication."""
    from tools.art.hm08.glb import header

    vfx = assets / "pbr/vfx"
    models = assets / "models/rbd_vat"
    effects = json.loads((vfx / "vfx_manifest.json").read_bytes())
    weapons = json.loads((models / "weapons/weapons_manifest.json").read_bytes())
    names = set()
    for item in weapons["weapons"]:
        name = item["weapon_id"]
        if not name.isidentifier() or name in names or item["glb_rel_path"] != f"models/rbd_vat/weapons/{name}.glb":
            raise ValueError(f"Unexpected weapon {name}")
        names.add(name)
        data = (models / "weapons" / f"{name}.glb").read_bytes()
        if len(data) != item["file_bytes"] or hashlib.sha256(data).hexdigest() != item["sha256"]:
            raise ValueError(f"Stale weapon manifest for {name}")
        doc, _ = header(data)
        if doc.get("images") or sum(v["byteLength"] for v in doc["bufferViews"]) != item["gpu_mesh_bytes"]:
            raise ValueError(f"Weapon buffer size mismatch for {name}")
    if len(names) != weapons["glb_count_total"] or names != {p.stem for p in (models / "weapons").glob("*.glb")}:
        raise ValueError("Incomplete weapon inventory")
    if sum(item["gpu_mesh_bytes"] for item in weapons["weapons"]) != weapons["total_gpu_mesh_bytes"]:
        raise ValueError("Weapon buffer total is stale")
    summary = measure(vfx, rbd or models, weapons["weapons"])
    effects.update(summary)
    weapons["r4_vram_audit"] = summary["r4_vram_audit"]
    return effects, weapons


def verify(assets: Path) -> dict:
    effects, weapons = reports(assets)
    for path, expected in (
        (assets / "pbr/vfx/vfx_manifest.json", effects),
        (assets / "models/rbd_vat/weapons/weapons_manifest.json", weapons),
    ):
        original = json.loads(path.read_bytes())
        for key, value in expected.items():
            if original.get(key) != value:
                raise ValueError(f"Stale {key} in {path.name}")
    return effects["r4_vram_audit"]


if __name__ == "__main__":
    import argparse
    import sys

    if not __package__:
        sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out-dir", type=Path, required=True, help="New directory for the two measured manifests")
    parser.add_argument("--rbd", type=Path, help="Optional candidate models/rbd_vat directory")
    args = parser.parse_args()
    fx, gear = reports(Path(__file__).resolve().parents[2] / "rust/assets", args.rbd)
    args.out_dir.mkdir()
    for filename, document in (("vfx_manifest.json", fx), ("weapons_manifest.json", gear)):
        (args.out_dir / filename).write_bytes((json.dumps(document, indent=2) + "\n").encode())
    print(json.dumps(fx["r4_vram_audit"], indent=2))
