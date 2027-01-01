"""Incremental PBR builds. Keep a small receipt on the scratch drive, never a second texture pack."""
from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path
import sys
import tempfile

import numpy as np
import PIL

from tools.art.tool_paths import houdini_scratch_dir, resolve_temp_dir


def _digest(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, allow_nan=False).encode()).hexdigest()


def _sources(*names):
    return [hashlib.sha256(Path(__file__).with_name(name).read_bytes()).hexdigest() for name in names]


class MaterialBuild:
    """Compare the requested cook with the files in this one output directory."""

    def __init__(self, output: Path, recipes, size: int, level: int, hython: Path | None):
        self.output = output
        self.recipes = recipes
        folder = houdini_scratch_dir(resolve_temp_dir() / "pbr_build")
        folder.mkdir(parents=True, exist_ok=True)
        self.path = folder / (_digest(str(output.resolve())) + ".json")
        self.records = {}
        if self.path.is_file() and not self.path.is_symlink() and self.path.stat().st_size <= 2**20:
            try:
                data = json.loads(self.path.read_bytes())
                if isinstance(data, dict):
                    self.records = {name: data[name] for name in recipes.keys() & data.keys()}
            except ValueError:
                pass  # Lost receipt. Never infer a hit from the filename alone.
        try:
            import zstandard
            zstd = [zstandard.__version__, zstandard.ZSTD_VERSION]
        except ModuleNotFoundError:
            zstd = None
        self.common = _digest([
            _sources("pbr_material_compiler.py", "bake_physical_materials.py", "pbr_incremental.py"),
            sys.version, np.__version__, PIL.__version__, zstd, size, level,
        ])
        self.cop = None
        if hython:
            # Include the installation and the COP graph only for native cooks.
            binary = hython.resolve(strict=True)
            self.cop = _digest([
                _sources("copernicus_pbr_graph.py", "tool_paths.py"),
                str(binary), binary.stat().st_mtime_ns, hashlib.sha256(binary.read_bytes()).hexdigest(),
                {k: v for k, v in os.environ.items() if k.startswith(("HOUDINI_", "HFS", "OCL_"))},
            ])

    def _key(self, name, native, material):
        # Display titles only affect the manifest. Recipe data lives apart from
        # the compiler so changing one surface leaves the other families warm.
        inputs = {k: v for k, v in self.recipes[name].items() if k != "title"}
        return _digest([self.common, self.cop if native else "python", name, inputs, material])

    def previous(self, name: str, native: bool):
        try:
            row = self.records[name]
            material = row["material"]
            if row["key"] != self._key(name, native, material) or material["stem"] != name:
                return None
            # Derive paths from the known recipe, never from a saved path.
            for role, suffix in (("diffuse", "Diffuse"), ("normal", "nor_gl"), ("arm", "arm")):
                file = self.output / f"{name}-{suffix}.ktx2"
                expected = material["ktx2"][role]
                if (file.is_symlink() or not file.is_file() or file.stat().st_size != expected["bytes"]
                        or hashlib.sha256(file.read_bytes()).hexdigest() != expected["sha256"]):
                    return None
            return material
        except (KeyError, TypeError, ValueError, OSError):
            return None

    def save(self, cooked, native):
        if not cooked:
            return
        for name, material in cooked.items():
            self.records[name] = {"material": material, "key": self._key(name, name in native, material)}
        with tempfile.NamedTemporaryFile(dir=self.path.parent, delete=False) as stream:
            tmp = Path(stream.name)
        try:
            tmp.write_text(json.dumps(self.records, allow_nan=False), encoding="utf8")
            tmp.replace(self.path)
        finally:
            tmp.unlink(missing_ok=True)
