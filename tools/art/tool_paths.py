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
import sys
from typing import Iterable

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
    """Locate Blender portably via env overrides, PATH, and standard local installs."""
    explicit = _first_existing_file(
        (
            os.environ.get("BLENDER_EXE"),
            os.environ.get("JIANGHU_BLENDER"),
        )
    )
    if explicit is not None:
        return explicit

    candidates: list[Path | str | None] = [
        _first_path_exe("blender"),
        Path(r"E:\Program Files\Blender\blender.exe"),
        Path(r"C:\Program Files\Blender\blender.exe"),
    ]
    for base in (
        Path(r"E:\Program Files\Blender Foundation"),
        Path(r"C:\Program Files\Blender Foundation"),
    ):
        if base.is_dir():
            for exe in sorted(base.glob("Blender*/blender.exe"), reverse=True):
                candidates.append(exe)
    return _first_existing_file(candidates)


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


def resolve_temp_dir(subdir: str = "jianghu") -> Path:
    """Resolve an off-C: temporary directory on Windows without hardcoding foreign paths."""
    for env_key in ("JIANGHU_TEMP", "TEMP", "TMP", "TMPDIR"):
        raw = os.environ.get(env_key, "").strip()
        if not raw:
            continue
        p = Path(raw)
        if os.name == "nt" and (p.drive.upper() == SYSTEM_DRIVE or _is_forbidden_drive(p)):
            continue
        if p.is_absolute():
            return p if (not subdir or p.name.lower() == subdir.lower()) else (p / subdir)
    if os.name == "nt" and REPO_ROOT.drive.upper() != SYSTEM_DRIVE:
        base = Path(REPO_ROOT.anchor) / "tmp"
        return (base / subdir) if subdir else base
    return Path(r"E:\tmp") / subdir if subdir else Path(r"E:\tmp")


def resolve_all_tools() -> dict[str, str | None]:
    """Return a JSON-serializable summary of all resolved host tools and kits."""
    ffmpeg, ffprobe = find_ffmpeg_pair()
    ktx = find_ktx_tools()
    blender = find_blender()
    pbr_source = find_pbr_source()
    return {
        "blender": str(blender) if blender else None,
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
        choices=("blender", "toktx", "ktx", "ktx2check", "ffmpeg", "ffprobe", "pbr_source"),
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
