"""Pack a PixelLab character (4 cardinal rotations + optional template walk) into a town actor sheet.

Usage (repo root):
    python godot/labs/skeleton_lab/assets/qinghe_town_v3/import_character.py <character_id> <out.png> [walk_group_name]

Sheet layout (48x48 cells, 3 columns x 4 rows = 144x192):
  rows    = down, left, right, up   (same row order as the legacy 32x48 sheets)
  columns = idle rotation, walk_1, walk_2
walk_1/walk_2 are opposite-stride frames 1 and 4 of the 6-frame template walk. PixelLab's south
template frames 3-5 flip to a back view, so south uses frame 1 and its horizontal mirror.
Characters without the named walk repeat the idle rotation (static NPCs).
"""
from __future__ import annotations

import io
import sys
import urllib.request
import zipfile
from pathlib import Path

from PIL import Image

API = "https://api.pixellab.ai/mcp"
ROWS = ["south", "west", "east", "north"]
CELL = 48


def _get(url: str) -> bytes:
    request = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0"})
    with urllib.request.urlopen(request, timeout=90) as response:
        return response.read()


def _frame_index(name: str) -> int:
    return int("".join(ch for ch in Path(name).stem if ch.isdigit()))


def main(argv: list[str]) -> int:
    if len(argv) not in (3, 4):
        print(__doc__)
        return 2
    walk = argv[3] if len(argv) == 4 else ""
    archive = zipfile.ZipFile(io.BytesIO(_get(f"{API}/characters/{argv[1]}/download")))
    names = archive.namelist()

    def image(name: str) -> Image.Image:
        return Image.open(io.BytesIO(archive.read(name))).convert("RGBA")

    sheet = Image.new("RGBA", (CELL * 3, CELL * 4), (0, 0, 0, 0))
    for row, direction in enumerate(ROWS):
        idle = image(next(n for n in names if n.endswith(f"rotations/{direction}.png")))
        sheet.paste(idle, (0, row * CELL))
        frames = sorted((n for n in names if walk and f"/animations/{walk}/{direction}/" in n),
                        key=_frame_index)
        if len(frames) >= 5:
            first = image(frames[1])
            second = first.transpose(Image.FLIP_LEFT_RIGHT) if direction == "south" else image(frames[4])
        else:
            first = second = idle
        sheet.paste(first, (CELL, row * CELL))
        sheet.paste(second, (CELL * 2, row * CELL))
    out = Path(argv[2])
    sheet.save(out)
    print(f"{argv[1]} -> {out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
