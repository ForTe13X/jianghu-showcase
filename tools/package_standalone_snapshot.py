"""Copy a reviewable Godot standalone snapshot without generated caches/raw movies.

Usage: python tools/package_standalone_snapshot.py SOURCE DESTINATION [--update]
DESTINATION must be empty or absent unless --update is passed. --update adds
missing files without overwriting edits in the destination. Runtime PNGs named
in res:// references, all non-doc PNGs, and selected evidence are retained.
"""

from __future__ import annotations

import json
import re
import shutil
import sys
from pathlib import Path


SKIP_DIRS = {".git", ".godot", "build", "__pycache__"}
SKIP_SUFFIXES = {".avi", ".log", ".pyc", ".exe", ".pck", ".7z"}
EVIDENCE = {
    "docs/design/art_trials/bamboo_v89_combined/combined_v1_macro.png",
    "docs/design/art_trials/bamboo_v89_combined/combined_v1_s1.png",
    "docs/design/art_trials/bamboo_v89_combined/combined_v1_east.png",
    "docs/design/art_trials/bamboo_v89_s1_habitat/s1_v4_s1.png",
    "docs/design/art_trials/bamboo_v89_s1_habitat/s1_v4_s1_south.png",
    "docs/design/art_trials/bamboo_v89_s1_habitat/s1_v4_macro.png",
    "docs/design/art_trials/bamboo_v89_s1_habitat/s1_v4_sweep_000.png",
    "docs/design/art_trials/bamboo_v89_s1_habitat/s1_v4_sweep_059.png",
    "docs/design/art_trials/bamboo_v89_s1_habitat/s1_v4_sweep_119.png",
    "docs/design/art_trials/bamboo_v89_s1_habitat/s1_v4_sweep_179.png",
    "docs/design/art_trials/bamboo_v89_s1_habitat/s1_v4_sweep.mp4",
    "docs/design/art_trials/bamboo_v89_farm_fork/v8_macro.png",
    "docs/design/art_trials/bamboo_v89_farm_fork/v8_east.png",
    "docs/design/art_trials/bamboo_v89_farm_fork/v8_fork.png",
    "docs/design/art_trials/bamboo_v89_farm_fork/house_route_house_front_v8.png",
    "docs/design/art_trials/bamboo_v89_farm_fork/house_route_fork_return_v8.png",
    "docs/design/art_trials/bamboo_v89_farm_fork/house_route_result_v8.png",
    "docs/design/art_trials/bamboo_v89_farm_fork/farm_fork_houseward_v8.mp4",
    "docs/design/art_trials/bamboo_v88_scene/BAMBOO_V89_MACRO_BLUEPRINT.png",
}
RESOURCE_RE = re.compile(r"res://([^\"'\x00-\x20)\],}]+?\.png)", re.IGNORECASE)


def main() -> None:
    if len(sys.argv) not in (3, 4) or (len(sys.argv) == 4 and sys.argv[3] != "--update"):
        raise SystemExit(__doc__)
    source = Path(sys.argv[1]).resolve(strict=True)
    target = Path(sys.argv[2]).resolve()
    if target.exists() and any(target.iterdir()) and len(sys.argv) == 3:
        raise SystemExit(f"Destination is not empty: {target}")
    if source == target or source in target.parents:
        raise SystemExit("Destination must be outside source")

    files = [p for p in source.rglob("*") if p.is_file() and not any(part in SKIP_DIRS for part in p.relative_to(source).parts)]
    referenced_pngs: set[str] = set()
    for path in files:
        if path.suffix.lower() not in {".gd", ".tscn", ".tres", ".gdshader", ".json", ".cfg", ".md", ".py", ".ps1", ".scn", ".res"}:
            continue
        try:
            body = path.read_bytes().decode("utf-8", errors="ignore")
        except OSError:
            continue
        for match in RESOURCE_RE.finditer(body):
            candidate = (source / match.group(1)).resolve()
            if candidate.is_file() and source in candidate.parents:
                referenced_pngs.add(candidate.relative_to(source).as_posix())

    copied: list[str] = []
    omitted: list[str] = []
    for path in files:
        rel = path.relative_to(source).as_posix()
        suffix = path.suffix.lower()
        if rel == ".mcp.json" or rel.startswith("tools/aseprite-6518/user/"):
            omitted.append(rel)
            continue
        if suffix in SKIP_SUFFIXES:
            omitted.append(rel)
            continue
        if suffix == ".import" and rel.startswith("docs/"):
            raw_rel = rel[: -len(".import")]
            if raw_rel not in referenced_pngs and raw_rel not in EVIDENCE:
                omitted.append(rel)
                continue
        if suffix == ".mp4" and rel not in EVIDENCE:
            omitted.append(rel)
            continue
        if suffix == ".png" and rel.startswith("docs/") and rel not in referenced_pngs and rel not in EVIDENCE:
            omitted.append(rel)
            continue
        destination = target / rel
        destination.parent.mkdir(parents=True, exist_ok=True)
        if len(sys.argv) == 3 or not destination.exists():
            shutil.copy2(path, destination)
        copied.append(rel)

    missing_evidence = sorted(EVIDENCE - set(copied))
    if missing_evidence:
        raise SystemExit(f"Selected evidence is missing: {missing_evidence}")
    manifest = {
        "source_kind": "standalone Godot project copy",
        "copied_files": len(copied),
        "copied_bytes": sum((target / rel).stat().st_size for rel in copied),
        "selected_evidence": sorted(EVIDENCE),
        "referenced_png_count": len(referenced_pngs),
        "omitted_file_count": len(omitted),
        "omission_policy": "Godot cache, local Aseprite session, generated logs, raw AVI, exports, and historical MP4/screenshots outside selected evidence; import metadata retained for included assets",
    }
    (target / "SNAPSHOT_MANIFEST.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(manifest, indent=2))


if __name__ == "__main__":
    main()
