"""Recook the three Houdini packs outside the checkout and compare game inputs."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time
from zipfile import BadZipFile

if not __package__:
    sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from tools.art import vfx_memory
from tools.art.tool_paths import (
    REPO_ROOT,
    build_houdini_safe_env, find_houdini_executable, houdini_review_dir, houdini_scratch_dir,
    launch_houdini_review, resolve_temp_dir,
)

ASSETS = REPO_ROOT / "rust/assets"
VFX = Path("pbr/vfx")
RBD = Path("models/rbd_vat")
TEXTURE_SCRIPTS = {"copernicus": "bake_copernicus_vfx_houdini.py", "pyro": "bake_pyro_6way_houdini.py"}
PACKS = (*TEXTURE_SCRIPTS, "rbd")


def _selection(pack: str | None) -> tuple[str, ...]:
    if pack is None:
        return PACKS
    if pack not in PACKS:
        raise ValueError(f"Unknown Houdini pack {pack!r}")
    return (pack,)


def _read(path: Path) -> dict:
    return json.loads(path.read_bytes())


def _match(actual, expected, field: str) -> None:
    if actual != expected:
        raise ValueError(f"{field} differs from the published pack")


def _index(rows: list[dict], key: str) -> dict[str, dict]:
    items = {row[key]: row for row in rows}
    if not items or len(items) != len(rows):
        raise ValueError(f"Empty or duplicate {key} in manifest")
    return items


def _copernicus(published: dict, baked: Path, runtime: dict) -> dict[str, str]:
    cop = _index(_read(baked / "copernicus_vfx_manifest.json")["maps"], "file")
    expected = published["houdini_copernicus_vfx"]["promoted_maps"]
    _match(sorted(cop), sorted(expected), "Copernicus maps")
    for name, row in cop.items():
        for field in ("width", "height", "bytes"):
            _match(row[field], runtime[name][field], f"{name} {field}")
    return {name: row["sha256"] for name, row in cop.items()}


def _pyro(published: dict, baked: Path) -> dict[str, str]:
    digests = {}
    pyro = _read(baked / "pyro_6way_houdini_manifest.json")
    pack = published["pyro_6way"]
    _match(pyro["basis_convention"], pack["basis_convention"], "Pyro light axes")
    _match(pyro["archetypes"].keys(), pack["archetypes"].keys(), "Pyro effects")
    _match(len(pyro["archetypes"]), pack["archetype_count"], "Pyro effect count")
    for key, clip in pyro["archetypes"].items():
        original = pack["archetypes"][key]
        for field in ("prefix", "grid", "cell_size", "atlas_size", "frame_count",
                      "flow_scale_cell", "flow_scale_atlas", "sha256"):
            _match(clip[field], original[field], f"{key} {field}")
        for channel in ("pos", "neg", "flow"):
            name = f"{clip['prefix']}_{channel}.png"
            if name in digests:
                raise ValueError(f"Repeated texture {name}")
            digests[name] = clip["sha256"][channel]
    return digests


def _textures(source: Path, baked: Path, packs: tuple[str, ...]) -> tuple[int, int]:
    published = _read(source / "vfx_manifest.json")
    runtime = _index(published["entries"], "file")
    cop = _copernicus(published, baked, runtime) if "copernicus" in packs else {}
    pyro = _pyro(published, baked) if "pyro" in packs else {}
    if cop.keys() & pyro.keys():
        raise ValueError("Repeated texture across Houdini packs")
    digests = cop | pyro
    for name, digest in digests.items():
        if not re.fullmatch(r"[a-z0-9_]+\.png", name):
            raise ValueError(f"Invalid texture name {name!r}")
        _match(digest, runtime[name]["sha256"], name)
        for root in (source, baked):
            _match(hashlib.sha256((root / name).read_bytes()).hexdigest(), digest, str(root / name))
    return len(cop), len(pyro)


def _prop_files(name: str) -> list[str]:
    if not re.fullmatch(r"[a-z0-9_]+", name):
        raise ValueError(f"Invalid prop name {name!r}")
    return [f"{name}_rbd_{suffix}" for suffix in (
        "manifest.json", "base.glb", "motion.vat", "pos.png", "rot.png",
    )]


def _compare_files(source: Path, baked: Path, files: list[str]) -> int:
    for name in files:
        a, b = source / name, baked / name
        if name.endswith(".json"):
            _match(_read(b), _read(a), name)
        else:
            _match(b.read_bytes(), a.read_bytes(), name)
    return len(files)


def _fractures(source: Path, baked: Path) -> int:
    index = "rbd_vat_pack_manifest.json"
    original, fresh = _read(source / index), _read(baked / index)
    # The separate weapon bake, previews, machine and timing are not animation data.
    for field in ("prop_count", "prop_kind_to_prop_id", "debris_shards",
                  "rbd_vat_rgba8_bytes", "rbd_vat_rgba32f_bytes", "rbd_vat_budget_mib"):
        _match(fresh[field], original[field], field)
    props = _index(fresh["props"], "prop_id")
    shipped = _index(original["props"], "prop_id")
    _match(len(props), fresh["prop_count"], "Body count")
    _match(props.keys(), shipped.keys(), "Prop set")
    files = ["debris_shards.glb", "debris_shards.json"]
    for stem, row in props.items():
        _match(row, shipped[stem], stem)
        files.extend(_prop_files(stem))
    return _compare_files(source, baked, files)


def verify(assets: Path, stage: Path, *, pack: str | None = None) -> tuple[int, int, int]:
    packs = _selection(pack)
    groups = {VFX if key in TEXTURE_SCRIPTS else RBD for key in packs}
    if any((stage / name).samefile(assets / name) for name in groups):
        raise ValueError("The bake directory must be separate from the game assets")
    counts = _textures(assets / VFX, stage / VFX, packs) if VFX in groups else (0, 0)
    bodies = _fractures(assets / RBD, stage / RBD) if RBD in groups else 0
    return (*counts, bodies)


def _reviewed_scenes(folder: Path, pack: Path, names: tuple[str, ...]) -> None:
    """Check the handoff from hython before publishing a review directory."""
    from tools.art.review_rbd_houdini import MAX_DRIFT_MM, baker

    data = _read(folder / "scenes.json")
    _match(data["verified_fracture"], "rebuilt", "Full fracture source")
    _match(data["frames"], baker.FRAME_COUNT, "Review frames")
    _match(data["fps"], baker.SIM_FPS, "Review cadence")
    _match(set(data["props"]), set(names), "Selected fracture scenes")
    for name, entry in data["props"].items():
        scene = entry["scene"]
        if scene not in (name + ext for ext in (".hip", ".hiplc", ".hipnc")):
            raise ValueError(f"Unexpected scene name {scene!r}")
        if not 0 <= entry["max_drift_mm"] <= MAX_DRIFT_MM:
            raise ValueError(f"Motion drift in {scene}")
        _match(entry["sha256"], hashlib.sha256((folder / scene).read_bytes()).hexdigest(), scene)
        inputs = {f"{name}_rbd_{s}" for s in ("base.glb", "motion.vat")}
        _match(entry["inputs"].keys(), inputs, f"{scene} inputs")
        for source, digest in entry["inputs"].items():
            _match(hashlib.sha256((pack / source).read_bytes()).hexdigest(), digest, source)


def _selected_props(names: tuple[str, ...]) -> tuple[str, ...]:
    from tools.art.review_rbd_houdini import PROPS

    if not names or len(names) != len(set(names)) or set(names) - set(PROPS):
        raise ValueError(f"Choose unique props from {', '.join(PROPS)}")
    return names


def _check_props(assets: Path, names: tuple[str, ...], target: Path | None) -> None:
    """Check selected gameplay files, optionally keeping the live graphs for review."""
    from tools.art import review_rbd_houdini as review

    hou = review.houdini_batch_session()
    parent = houdini_scratch_dir(resolve_temp_dir())
    if parent.resolve().is_relative_to(assets.resolve()):
        raise ValueError("Choose a scratch directory outside the game assets")
    parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="verify-props-", dir=parent) as tmp:
        stage = Path(tmp)

        def checked_cook(name: str) -> review.baker.CookedProp:
            started = time.perf_counter()
            prop = review.baker.cook_prop(name)
            review.baker.encode_cooked_prop(hou, stage, name, prop)
            _compare_files(assets / RBD, stage, _prop_files(name))
            print(f"Matched {name} in {time.perf_counter() - started:.1f}s", flush=True)
            return prop

        if target is None:
            for name in names:
                checked_cook(name)
        else:
            review.create_scenes(target, list(names), assets / RBD, cook=checked_cook)


def recook(assets: Path, *, review_dir: Path | None = None, pack: str | None = None) -> tuple[int, int, int]:
    packs = _selection(pack)
    if review_dir is not None and pack == "copernicus":
        raise ValueError("Choose Pyro or RBD to export scenes")
    target = houdini_review_dir(review_dir) if review_dir is not None else None
    hython = find_houdini_executable()
    if hython is None:
        raise FileNotFoundError("Set JIANGHU_HYTHON to the installed hython executable")
    # The last rename must stay on one volume, even when TEMP is elsewhere.
    parent = target.parent if target else houdini_scratch_dir(resolve_temp_dir())
    if parent.resolve().is_relative_to(assets.resolve()):
        raise ValueError("Choose a scratch directory outside the game assets")
    parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="verify-houdini-", dir=parent) as tmp:
        stage = Path(tmp)
        env = build_houdini_safe_env(base_env={
            **os.environ, "JIANGHU_TEMP": tmp, "HOUDINI_OCL_DEVICETYPE": "CPU",
            "OPENBLAS_NUM_THREADS": "1", "MKL_NUM_THREADS": "1", "OMP_NUM_THREADS": "1",
        }, max_threads=1)

        def run(script: str, *args: str | Path) -> None:
            started = time.perf_counter()
            cmd = [hython, Path(__file__).with_name(script), *args]
            subprocess.run(cmd, cwd=stage, env=env, check=True)
            print(f"{script} finished in {time.perf_counter()-started:.1f}s", flush=True)

        maps = plumes = 0
        scenes = stage / "scenes"
        if scripts := [TEXTURE_SCRIPTS[key] for key in packs if key in TEXTURE_SCRIPTS]:
            for script in scripts:
                study = ("--study", scenes) if target and pack == "pyro" else ()
                run(script, "--out-dir", stage / VFX, "--preview-dir", stage / "previews", *study)
            # Reject stale textures before spending time on eleven Bullet solves.
            maps, plumes = _textures(assets / VFX, stage / VFX, packs)
        if "rbd" not in packs:
            if target:
                from tools.art.review_pyro import verify_study
                verify_study(scenes, stage / VFX)
                scenes.rename(houdini_review_dir(target))
            return maps, plumes, 0
        if target:
            run("review_rbd_houdini.py", "--out-dir", scenes, "--pack", assets / RBD,
                "--bake-dir", stage / RBD)
        else:
            run("bake_rbd_vat_houdini.py", "--out-dir", stage / RBD, "--preview-dir", stage / "previews",
                "--vfx-dir", assets / VFX)
        bodies = _fractures(assets / RBD, stage / RBD)
        if target:
            from tools.art.review_rbd_houdini import PROPS
            _reviewed_scenes(scenes, assets / RBD, PROPS)
            scenes.rename(houdini_review_dir(target))
        return maps, plumes, bodies


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--staged", type=Path, help="Compare existing pbr/vfx and models/rbd_vat without starting Houdini")
    parser.add_argument("--review-dir", type=Path, help="Save editable scenes from the verification cook")
    choice = parser.add_mutually_exclusive_group()
    choice.add_argument("--pack", choices=PACKS, help="Check only this pack. Omit for full verification.")
    choice.add_argument("--prop", action="append", default=[], help="Check only this prop, optionally export its scene. Repeat for several props.")
    args = parser.parse_args(argv)
    if args.pack == "copernicus" and args.review_dir:
        parser.error("Choose Pyro or RBD to export scenes")
    if args.staged and (args.review_dir or args.prop):
        parser.error("Review scenes need a fresh cook")
    try:
        if args.prop:
            names = _selected_props(tuple(args.prop))
            target = houdini_review_dir(args.review_dir) if args.review_dir else None
            launched = launch_houdini_review(Path(__file__), sys.argv[1:] if argv is None else argv)
            if launched is not None:
                return launched
            _check_props(ASSETS, names, target)
            print(f"Focused RBD check matched {', '.join(names)}. Full pack verification was skipped.")
            return 0

        budget = vfx_memory.verify(ASSETS)
        if args.staged:
            maps, plumes, bodies = verify(ASSETS, args.staged, pack=args.pack)
        else:
            maps, plumes, bodies = recook(ASSETS, review_dir=args.review_dir, pack=args.pack)
    except (OSError, KeyError, AttributeError, TypeError, ValueError, BadZipFile, subprocess.CalledProcessError) as exc:
        print(f"Houdini verification failed. {exc}", file=sys.stderr)
        return 1
    print(f"The full projection with mipmaps, weapons and 64K particles uses "
          f"{budget['projected_r4_total_all_mips_with_64k_pbd_mib']:.4f} of 24 MiB.")
    if args.pack:
        print(f"Matched {maps + plumes + bodies} {args.pack} files. Full pack verification was skipped.")
    else:
        print(f"Matched {maps} Copernicus maps, {plumes} Pyro textures and {bodies} fracture files.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
