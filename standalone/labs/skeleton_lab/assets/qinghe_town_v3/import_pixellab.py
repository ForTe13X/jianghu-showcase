"""Import PixelLab outputs into deterministic runtime atlases for the Qinghe Town v3 art pass.

Usage (repo root, Pillow required, network access to api.pixellab.ai):
    python godot/labs/skeleton_lab/assets/qinghe_town_v3/import_pixellab.py wang <tileset_id> <out.png>
    python godot/labs/skeleton_lab/assets/qinghe_town_v3/import_pixellab.py object <object_id> <out.png>
    python godot/labs/skeleton_lab/assets/qinghe_town_v3/import_pixellab.py image <job_id> <out.png> [index]

`wang` re-packs a 16-tile corner tileset into a canonical 4x4 atlas: the tile at column
`i % 4`, row `i // 4` has corner mask i = NW*1 + NE*2 + SW*4 + SE*8 (1 = upper terrain).
The renderer only ever reads that canonical order, never PixelLab's sheet positions.
"""
from __future__ import annotations

import io
import json
import sys
import urllib.request
from pathlib import Path

from PIL import Image

API = "https://api.pixellab.ai/mcp"
BIT = {"NW": 1, "NE": 2, "SW": 4, "SE": 8}


def _get(url: str) -> bytes:
    with urllib.request.urlopen(url, timeout=60) as response:
        return response.read()


def wang(tileset_id: str, out: Path) -> None:
    meta = json.loads(_get(f"{API}/tilesets/{tileset_id}/metadata").decode("utf-8"))
    sheet = Image.open(io.BytesIO(_get(f"{API}/tilesets/{tileset_id}/image?inline=true"))).convert("RGBA")
    tiles = meta["tileset_data"]["tiles"]
    size = int(tiles[0]["bounding_box"]["width"])
    atlas = Image.new("RGBA", (size * 4, size * 4), (0, 0, 0, 0))
    seen: set[int] = set()
    for tile in tiles:
        mask = sum(BIT[k] for k, v in tile["corners"].items() if v == "upper")
        if mask in seen:
            continue
        seen.add(mask)
        box = tile["bounding_box"]
        crop = sheet.crop((box["x"], box["y"], box["x"] + box["width"], box["y"] + box["height"]))
        atlas.paste(crop, ((mask % 4) * size, (mask // 4) * size))
    missing = sorted(set(range(16)) - seen)
    if missing:
        raise SystemExit(f"tileset {tileset_id} lacks corner masks {missing}")
    atlas.save(out)


def obj(object_id: str, out: Path) -> None:
    Image.open(io.BytesIO(_get(f"{API}/map-objects/{object_id}/download"))).convert("RGBA").save(out)


def image(job_id: str, out: Path, index: int | None = None) -> None:
    raw = Image.open(io.BytesIO(_get(f"{API}/images/{job_id}/download"))).convert("RGBA")
    if index is not None:
        raise SystemExit("multi-candidate images: slice the downloaded sheet with `sheet` instead")
    raw.save(out)


def main(argv: list[str]) -> int:
    if len(argv) < 4:
        print(__doc__)
        return 2
    kind, ident, out = argv[1], argv[2], Path(argv[3])
    out.parent.mkdir(parents=True, exist_ok=True)
    if kind == "wang":
        wang(ident, out)
    elif kind == "image":
        image(ident, out)
    elif kind == "object":
        obj(ident, out)
    else:
        print(__doc__)
        return 2
    print(f"{kind} {ident} -> {out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
