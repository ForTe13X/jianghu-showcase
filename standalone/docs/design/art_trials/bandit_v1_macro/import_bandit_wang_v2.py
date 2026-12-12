"""Import the recorded PixelLab 64px Blackwind terrain trial with exact corner masks.

Usage: python import_bandit_wang_v2.py TILESET_UUID
The output is a canonical 4x4 RGBA atlas plus the untouched PixelLab metadata.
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
HERE = Path(__file__).resolve().parent


def download(url: str) -> bytes:
    with urllib.request.urlopen(url, timeout=90) as response:
        return response.read()


def main(tileset_id: str) -> None:
    metadata = json.loads(download(f"{API}/tilesets/{tileset_id}/metadata"))
    sheet = Image.open(io.BytesIO(download(f"{API}/tilesets/{tileset_id}/image?inline=true"))).convert("RGBA")
    tiles = metadata["tileset_data"]["tiles"]
    if len(tiles) != 16:
        raise ValueError(f"Expected 16 corner tiles, received {len(tiles)}")
    size = int(tiles[0]["bounding_box"]["width"])
    if size != 64:
        raise ValueError(f"Expected native 64px tiles, received {size}px")
    atlas = Image.new("RGBA", (size * 4, size * 4), (0, 0, 0, 0))
    seen: set[int] = set()
    for tile in tiles:
        mask = sum(BIT[key] for key, terrain in tile["corners"].items() if terrain == "upper")
        if mask in seen:
            raise ValueError(f"Duplicate corner mask {mask}")
        seen.add(mask)
        box = tile["bounding_box"]
        crop = sheet.crop((box["x"], box["y"], box["x"] + size, box["y"] + size))
        atlas.paste(crop, ((mask % 4) * size, (mask // 4) * size))
    if seen != set(range(16)):
        raise ValueError(f"Missing corner masks: {sorted(set(range(16)) - seen)}")
    (HERE / "bandit_foothill_wang64.json").write_text(json.dumps(metadata, indent=2), encoding="utf-8")
    atlas.save(HERE / "bandit_foothill_wang64.png")
    print(f"PixelLab {tileset_id}: {size}px, 16 exact corner tiles, {sheet.size} source -> {atlas.size} atlas")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    main(sys.argv[1])
