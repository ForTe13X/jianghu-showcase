"""Portable host tool and asset-kit discovery for Jianghu pipelines.

Resolves external CLI binaries and optional local asset kits without hardcoding
foreign workstation directories (`E:\\Tools`, `H:\\Dev`, `survival-lab-audit`).

Priority rules:
- Explicit environment overrides always win (`BLENDER_EXE`, `KTX_BIN_DIR`,
  `JIANGHU_FFMPEG`, `JIANGHU_FFPROBE`, `JIANGHU_PBR_SOURCE`).
- For FFmpeg/FFprobe on Windows, `E:` and `H:` binaries (matching
  `rust/crates/jianghu_client/src/capture/encoder.rs`) are prioritized BEFORE
  generic `PATH` lookups so a `C:` installation (such as Jellyfin-FFmpeg) never
  shadows a verified local kit on `E:`.
"""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import tempfile
from typing import Any, Iterable

REPO_ROOT = Path(__file__).resolve().parents[2]
SYSTEM_DRIVE = (
    Path(os.environ.get("SystemDrive", "C:") + "\\").drive.upper()
    if os.name == "nt"
    else ""
)
PREFERRED_CAPTURE_DRIVES = ("E:", "H:")


def _is_forbidden_drive(path: Path) -> bool:
    """Charter Law 10: never probe or access D: on Windows."""
    return os.name == "nt" and path.drive.upper() == "D:"


def _is_valid_file(candidate: Path | str | None) -> Path | None:
    if not candidate:
        return None
    p = Path(candidate)
    if _is_forbidden_drive(p):
        return None
    try:
        if p.is_file():
            return p
    except OSError:
        return None
    return None


def _first_existing_file(candidates: Iterable[Path | str | None]) -> Path | None:
    for cand in candidates:
        found = _is_valid_file(cand)
        if found is not None:
            return found
    return None


def _path_entries_for_exe(name: str) -> list[Path]:
    """Return every matching executable on PATH in PATH order."""
    raw_path = os.environ.get("PATH", "")
    if not raw_path:
        return []
    exts = (".exe", ".cmd", ".bat") if os.name == "nt" else ("",)
    found: list[Path] = []
    seen: set[str] = set()
    for entry in raw_path.split(os.pathsep):
        entry = entry.strip().strip('"')
        if not entry:
            continue
        base = Path(entry)
        if _is_forbidden_drive(base):
            continue
        for ext in exts:
            cand = base / (name if name.lower().endswith(ext) or not ext else f"{name}{ext}")
            norm = os.path.normcase(str(cand))
            if norm in seen:
                continue
            try:
                if cand.is_file():
                    seen.add(norm)
                    found.append(cand)
            except OSError:
                continue
    return found


def _drive_priority_rank(path: Path) -> int:
    """Rank Windows drives: 0 = E:/H: (encoder.rs native), 1 = other off-C:, 2 = C:/system."""
    if os.name != "nt":
        return 0
    drv = path.drive.upper()
    if drv in PREFERRED_CAPTURE_DRIVES:
        return 0
    if drv and drv != SYSTEM_DRIVE:
        return 1
    return 2


def _iter_validation_roots() -> list[Path]:
    """Return local validation kit roots (newest kit first) without foreign host hardcodes."""
    roots: list[Path] = []
    seen: set[str] = set()

    def _add(p: Path) -> None:
        norm = os.path.normcase(str(p))
        if norm not in seen and p.is_dir():
            seen.add(norm)
            roots.append(p)

    for drive in ("E:", "H:"):
        base = Path(f"{drive}\\Jianghu\\validation")
        if base.is_dir():
            for child in sorted(base.iterdir(), key=lambda item: item.name, reverse=True):
                if child.is_dir():
                    _add(child)
    return roots


def _first_path_exe(name: str) -> Path | None:
    """Return the first PATH executable matching `name`, skipping forbidden drives."""
    hits = _path_entries_for_exe(name)
    return hits[0] if hits else None


def find_blender() -> Path | None:
    """Locate Blender read-only via env overrides, PATH, and standard local installs.

    Allows read-only invocation of an installed Blender root on `E:`, `D:`, or `C:`
    (matching `find_houdini_executable()`), while keeping all scratch/output writes
    strictly off `C:`/`D:`.
    """

    def _ok_ro(cand: Path | str | None) -> Path | None:
        if not cand:
            return None
        p = Path(cand)
        try:
            return p if p.is_file() else None
        except OSError:
            return None

    for env_key in ("BLENDER_EXE", "JIANGHU_BLENDER"):
        hit = _ok_ro(os.environ.get(env_key, "").strip())
        if hit is not None:
            return hit

    which_hit = _ok_ro(shutil.which("blender.exe") or shutil.which("blender"))
    if which_hit is not None:
        return which_hit

    candidates: list[Path | str | None] = [
        Path(r"E:\Program Files\Blender\blender.exe"),
        Path(r"D:\Program Files\Blender\blender.exe"),
        Path(r"C:\Program Files\Blender\blender.exe"),
    ]
    for base in (
        Path(r"E:\Program Files\Blender Foundation"),
        Path(r"D:\Program Files\Blender Foundation"),
        Path(r"C:\Program Files\Blender Foundation"),
    ):
        try:
            if base.is_dir():
                for exe in sorted(base.glob("Blender*/blender.exe"), reverse=True):
                    candidates.append(exe)
        except OSError:
            continue
    for cand in candidates:
        hit = _ok_ro(cand)
        if hit is not None:
            return hit
    return None


def find_ktx_tool(name: str) -> Path | None:
    """Locate a Khronos KTX-Software tool (`toktx`, `ktx`, `ktx2check`) portably."""
    ext = ".exe" if os.name == "nt" else ""
    env_dir = os.environ.get("KTX_BIN_DIR", "").strip()
    if env_dir:
        d = Path(env_dir)
        explicit = _first_existing_file((d / f"{name}{ext}", d / name) if ext else (d / name,))
        if explicit is not None:
            return explicit

    search_dirs: list[Path] = []
    for kit in _iter_validation_roots():
        search_dirs.append(kit / "v360" / "bin")
        search_dirs.append(kit / "bin")
    for std_dir in (
        Path(r"E:\Program Files\KTX-Software\bin"),
        Path(r"C:\Program Files\KTX-Software\bin"),
    ):
        search_dirs.append(std_dir)

    candidates: list[Path | str | None] = []
    for d in search_dirs:
        if ext:
            candidates.append(d / f"{name}{ext}")
        candidates.append(d / name)
    candidates.append(_first_path_exe(name))
    return _first_existing_file(candidates)


def find_ktx_tools() -> dict[str, Path | None]:
    """Return resolved paths for `toktx`, `ktx`, and `ktx2check`."""
    return {name: find_ktx_tool(name) for name in ("toktx", "ktx", "ktx2check")}


def _ffmpeg_candidates(name: str, *, include_system_drive: bool) -> list[Path]:
    """Gather FFmpeg/FFprobe candidates ordered by E:/H: priority -> other off-C: -> PATH."""
    ext = ".exe" if os.name == "nt" else ""
    filename = f"{name}{ext}" if ext else name
    raw: list[Path] = []

    # 1. Local validation kits on E:/H: (newest kit first)
    for kit in _iter_validation_roots():
        raw.append(kit / "v360" / "bin" / filename)
        raw.append(kit / "bin" / filename)

    # 2. Standard off-C: installs
    if os.name == "nt":
        for std in (
            Path(rf"E:\Program Files\ffmpeg\bin\{filename}"),
            Path(rf"H:\Program Files\ffmpeg\bin\{filename}"),
        ):
            raw.append(std)

    # 3. PATH entries (sorted so E:/H: and other off-C: entries beat C:)
    raw.extend(_path_entries_for_exe(name))

    # Deduplicate existing files while preserving tier priority
    tiered: list[tuple[int, int, Path]] = []
    seen: set[str] = set()
    for idx, cand in enumerate(raw):
        norm = os.path.normcase(str(cand))
        if norm in seen:
            continue
        found = _is_valid_file(cand)
        if found is None:
            continue
        rank = _drive_priority_rank(found)
        if not include_system_drive and rank >= 2:
            continue
        seen.add(norm)
        tiered.append((rank, idx, found))

    tiered.sort(key=lambda item: (item[0], item[1]))
    return [item[2] for item in tiered]


def find_ffmpeg_pair() -> tuple[Path | None, Path | None]:
    """Locate ffmpeg and ffprobe, preferring explicit env vars and E:/H: binaries over C: PATH."""
    ext = ".exe" if os.name == "nt" else ""
    explicit_ff = os.environ.get("JIANGHU_FFMPEG", "").strip()
    if explicit_ff:
        ffmpeg = _is_valid_file(explicit_ff)
    else:
        cands = _ffmpeg_candidates("ffmpeg", include_system_drive=True)
        ffmpeg = cands[0] if cands else None

    explicit_fp = os.environ.get("JIANGHU_FFPROBE", "").strip()
    if explicit_fp:
        ffprobe = _is_valid_file(explicit_fp)
    else:
        fp_cands: list[Path | str | None] = []
        if ffmpeg is not None:
            fp_cands.append(ffmpeg.with_name(f"ffprobe{ext}"))
        fp_cands.extend(_ffmpeg_candidates("ffprobe", include_system_drive=True))
        ffprobe = _first_existing_file(fp_cands)

    return ffmpeg, ffprobe


def _resolve_portable_pbr_dir(candidate: Path) -> Path | None:
    """Resolve a candidate path to a directory containing a portable PBR `manifest.json`."""
    for sub in (
        candidate,
        candidate / "rust" / "assets" / "pbr" / "portable",
        candidate / "v360" / "rust" / "assets" / "pbr" / "portable",
        candidate / "pbr" / "portable",
        candidate / "portable",
    ):
        if (sub / "manifest.json").is_file():
            return sub
    return None


def find_pbr_source() -> Path | None:
    """Locate a portable PBR KTX2 + prop kit (`manifest.json`) portably."""
    env_src = os.environ.get("JIANGHU_PBR_SOURCE", "").strip()
    if env_src:
        found = _resolve_portable_pbr_dir(Path(env_src))
        if found is not None:
            return found

    for kit in _iter_validation_roots():
        found = _resolve_portable_pbr_dir(kit)
        if found is not None:
            return found

    return None


def resolve_temp_dir(subdir: str = "jianghu", *, env: dict[str, str] | None = None) -> Path:
    """Resolve an off-C: temporary directory on Windows without hardcoding foreign paths."""
    source = os.environ if env is None else env
    for env_key in ("JIANGHU_TEMP", "TEMP", "TMP", "TMPDIR"):
        raw = source.get(env_key, "").strip()
        if not raw:
            continue
        p = Path(raw)
        if os.name == "nt" and (len(p.drive) != 2 or p.drive.upper() == SYSTEM_DRIVE or _is_forbidden_drive(p)):
            continue
        if p.is_absolute():
            return p if (not subdir or p.name.lower() == subdir.lower()) else (p / subdir)
    if os.name != "nt":
        base = Path(tempfile.gettempdir()).resolve()
    elif len(REPO_ROOT.drive) == 2 and REPO_ROOT.drive.upper() != SYSTEM_DRIVE and not _is_forbidden_drive(REPO_ROOT):
        base = Path(REPO_ROOT.anchor) / "tmp"
    else:
        base = Path(r"E:\tmp")
    return (base / subdir) if subdir else base


def find_houdini_executable(name: str = "hython") -> Path | None:
    """Locate a SideFX Houdini CLI binary (`hython`, `hgpuinfo`, `hbatch`, etc.) read-only.

    Priority:
      1. Explicit env overrides: `JIANGHU_HYTHON` (when `name=="hython"`), `HOUDINI_BIN_DIR`, `HFS`.
      2. Read-only Windows Registry (`HKLM\\SOFTWARE\\Side Effects Software\\Houdini`) newest version first.
      3. Standard local `E:` / `C:` Side Effects Software installs.
      4. `PATH` via `shutil.which`.

    Always pair with `build_houdini_safe_env()` so Houdini writes ZERO temp/pref files to `C:` or install root.
    """
    ext = ".exe" if os.name == "nt" else ""
    exe_name = name if (not ext or name.lower().endswith(ext)) else f"{name}{ext}"

    def _ok_ro(cand: Path | str | None) -> Path | None:
        if not cand:
            return None
        p = Path(cand)
        try:
            return p if p.is_file() else None
        except OSError:
            return None

    # 1. Explicit env overrides
    if name.lower() in ("hython", "hython.exe"):
        hit = _ok_ro(os.environ.get("JIANGHU_HYTHON", "").strip())
        if hit is not None:
            return hit
    for env_dir in (os.environ.get("HOUDINI_BIN_DIR", "").strip(),):
        if env_dir:
            hit = _ok_ro(Path(env_dir) / exe_name)
            if hit is not None:
                return hit
    hfs = os.environ.get("HFS", "").strip()
    if hfs:
        hit = _ok_ro(Path(hfs) / "bin" / exe_name)
        if hit is not None:
            return hit

    # 2. Read-only Windows Registry lookup (avoids hardcoding drive letters!)
    if os.name == "nt":
        try:
            import winreg  # type: ignore

            versions: list[tuple[tuple[int, ...], Path]] = []
            with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, r"SOFTWARE\Side Effects Software\Houdini") as key:
                idx = 0
                while True:
                    try:
                        vname, vval, _ = winreg.EnumValue(key, idx)
                        idx += 1
                        if not isinstance(vval, str) or not vval.strip():
                            continue
                        ver_key = tuple(int(p) for p in vname.split(".") if p.isdigit())
                        versions.append((ver_key, Path(vval.strip()) / "bin" / exe_name))
                    except OSError:
                        break
            for _, cand in sorted(versions, key=lambda item: item[0], reverse=True):
                hit = _ok_ro(cand)
                if hit is not None:
                    return hit
        except OSError:
            pass

        # 3. Standard local E:/C: Side Effects Software installs
        for base in (
            Path(r"E:\Program Files\Side Effects Software"),
            Path(r"C:\Program Files\Side Effects Software"),
        ):
            if base.is_dir():
                for cand in sorted(base.glob(f"Houdini*/bin/{exe_name}"), reverse=True):
                    hit = _ok_ro(cand)
                    if hit is not None:
                        return hit

    # 4. PATH lookup
    which_hit = shutil.which(exe_name) or shutil.which(name)
    return _ok_ro(which_hit)


def _check_scratch_directory(path: Path) -> None:
    """Reject redirected ancestors before creating any part of the bake tree."""
    if not path.is_absolute() or ".." in path.parts:
        raise OSError(f"Invalid Houdini scratch path {path}")
    for part in (*reversed(path.parents), path):
        try:
            entry = part.lstat()
        except FileNotFoundError:
            break
        if not stat.S_ISDIR(entry.st_mode) or (
            getattr(entry, "st_file_attributes", 0) & getattr(stat, "FILE_ATTRIBUTE_REPARSE_POINT", 0x400)
        ):
            raise OSError(f"Houdini scratch path crosses a redirected or non-directory entry {part}")


def houdini_batch_session() -> Any:
    """The bakers may reset a private hython scene, never the interactive one."""
    import hou  # type: ignore

    if hou.isUIAvailable():
        raise RuntimeError("Run this bake in a separate hython process to preserve the open scene")
    return hou


def houdini_scratch_dir(path: Path) -> Path:
    """Validate an explicit scratch directory before the launcher or baker writes to it."""
    path = path.absolute()
    if os.name == "nt" and (len(path.drive) != 2 or path.drive.upper() == SYSTEM_DRIVE or _is_forbidden_drive(path)):
        raise OSError(f"Choose a local Houdini scratch directory on a writable work drive instead of {path}")
    _check_scratch_directory(path)
    return path


def houdini_review_dir(path: Path) -> Path:
    target = houdini_scratch_dir(path)
    if target.is_relative_to(REPO_ROOT / "rust/assets"):
        raise ValueError("Choose a scene directory outside the game assets")
    if target.exists():
        raise FileExistsError(f"Choose a new scene directory. {target} already exists.")
    return target


def houdini_scene_extension(hou: Any) -> str:
    """Match the active license. A cleared Indie session also reports untitled.hip."""
    if hou.licenseCategory() == hou.licenseCategoryType.Indie:
        return ".hiplc"
    if hou.isApprentice():
        return ".hipnc"
    suffix = Path(hou.hipFile.basename()).suffix
    if suffix not in (".hip", ".hiplc", ".hipnc"):
        raise ValueError(f"Unknown native scene type {suffix!r}")
    return suffix


def build_houdini_safe_env(
    *,
    base_env: dict[str, str] | None = None,
    ocl_device: str = "CPU",
    max_threads: int = 8,
    temp_dir: Path | None = None,
) -> dict[str, str]:
    """Isolate headless bake caches and preferences from the interactive Houdini session."""
    if max_threads < 1:
        raise ValueError("Houdini worker limit must be positive")
    env = dict(os.environ if base_env is None else base_env)
    if os.name == "nt":
        env = {k.upper(): v for k, v in env.items()}
    # Windows can pass an explicitly empty HFS. Houdini 22 treats it as an
    # installation root and can fail during Python initialization.
    if not env.get("HFS", "").strip():
        env.pop("HFS", None)
    tmp_root = resolve_temp_dir("jianghu", env=env)
    htmp = houdini_scratch_dir(temp_dir if temp_dir is not None else tmp_root / "houdini_tmp")
    hpref_parent = tmp_root / "houdini_prefs"
    cache = tmp_root / "houdini_cache"
    ocl = htmp / "OCL_CodeCache"
    for path in (hpref_parent, cache, ocl):
        _check_scratch_directory(path)
    for prefs in hpref_parent.glob("houdini[0-9]*"):
        if prefs.name.removeprefix("houdini").replace(".", "").isdigit():
            _check_scratch_directory(prefs / "config" / "Icons")
    for path in (hpref_parent, cache, ocl):
        path.mkdir(parents=True, exist_ok=True)
    # A baker may import this module again inside hython. Keep its staging root stable.
    env["JIANGHU_TEMP"] = str(tmp_root)
    for key in ("TEMP", "TMP", "TMPDIR", "HOUDINI_TEMP_DIR"):
        env[key] = str(htmp)
    env["HOUDINI_USER_PREF_DIR"] = str(hpref_parent / "houdini__HVER__")
    # Let Houdini use the versioned preferences tree for the icon cache.
    env.pop("HOUDINI_ICON_CACHE_DIR", None)
    env["HOUDINI_OCL_CACHE_DIR"] = env["OCL_CACHE_DIR"] = str(ocl)
    env["XDG_CACHE_HOME"] = str(cache)
    env["PYTHONDONTWRITEBYTECODE"] = "1"
    env.setdefault("HOUDINI_OCL_DEVICETYPE", ocl_device)
    try:
        requested = int(env.get("HOUDINI_MAXTHREADS", "0"))
    except ValueError:
        requested = 0
    # Zero asks for all processors and a negative value is relative to the host.
    env["HOUDINI_MAXTHREADS"] = str(min(max_threads, requested) if requested > 0 else max_threads)
    return env


def launch_houdini_review(script: Path, args: list[str]) -> int | None:
    """Re-enter an artist tool in isolated hython. None means we are already there."""
    if "hou" in sys.modules or Path(sys.executable).stem.lower() == "hython":
        houdini_batch_session()
        return None
    hython = find_houdini_executable()
    if not hython:
        raise FileNotFoundError("Set JIANGHU_HYTHON to the installed hython executable")
    if Path(sys.executable).samefile(hython):
        raise RuntimeError("Houdini Python did not initialize the hou module")
    env = build_houdini_safe_env(base_env={
        **os.environ, "HOUDINI_OCL_DEVICETYPE": "CPU", "OPENBLAS_NUM_THREADS": "1",
        "OMP_NUM_THREADS": "1", "MKL_NUM_THREADS": "1",
    }, max_threads=1)
    return subprocess.run([hython, script.resolve(), *args], env=env, check=False).returncode


def resolve_all_tools() -> dict[str, str | None]:
    """Return a JSON-serializable summary of all resolved host tools and kits."""
    ffmpeg, ffprobe = find_ffmpeg_pair()
    ktx = find_ktx_tools()
    blender = find_blender()
    hython = find_houdini_executable("hython")
    pbr_source = find_pbr_source()
    return {
        "blender": str(blender) if blender else None,
        "hython": str(hython) if hython else None,
        "toktx": str(ktx["toktx"]) if ktx["toktx"] else None,
        "ktx": str(ktx["ktx"]) if ktx["ktx"] else None,
        "ktx2check": str(ktx["ktx2check"]) if ktx["ktx2check"] else None,
        "ffmpeg": str(ffmpeg) if ffmpeg else None,
        "ffprobe": str(ffprobe) if ffprobe else None,
        "pbr_source": str(pbr_source) if pbr_source else None,
    }


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="Resolve portable Jianghu pipeline tool paths.")
    ap.add_argument("--json", action="store_true", help="Emit resolved paths as JSON")
    ap.add_argument(
        "--get",
        choices=("blender", "hython", "toktx", "ktx", "ktx2check", "ffmpeg", "ffprobe", "pbr_source"),
        help="Print a single resolved path (empty + exit 1 if unavailable)",
    )
    args = ap.parse_args(argv)
    resolved = resolve_all_tools()
    if args.get:
        val = resolved.get(args.get)
        if not val:
            return 1
        print(val)
        return 0
    if args.json:
        print(json.dumps(resolved, indent=2))
        return 0
    for key, val in resolved.items():
        print(f"{key}={val or 'ABSENT'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
