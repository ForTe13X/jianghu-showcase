"""Prepare the two-section scree shoulder for one native Godot review."""

from math import cos, sin
from pathlib import Path

from PIL import Image


ROOT = Path(__file__).resolve().parent
source = Image.open(ROOT / "cliff_south_pair_seam_v29.png").convert("RGBA")
pixels = source.load()

for y in range(256):
    for x in range(512):
        local_x = x if x < 256 else x - 256
        top = (50 + 8 * sin(local_x * 0.04) + 4 * cos(local_x * 0.11)
               if x < 256 else
               54 + 8 * sin(local_x * 0.035) + 4 * cos(local_x * 0.095))
        distance = min(y - top, x, 511 - x, 255 - y)
        alpha = round(255 * max(0.0, min(1.0, distance / 28.0)))
        mix = max(0.0, min(1.0, (x - 224) / 64.0))
        correction = (8 - 3 * mix, 11 - 5 * mix, 11 - 4 * mix)
        r, g, b, _ = pixels[x, y]
        pixels[x, y] = (
            min(255, round(r + correction[0])),
            min(255, round(g + correction[1])),
            min(255, round(b + correction[2])),
            alpha,
        )

source.save(ROOT / "cliff_south_pair_overlay_v30.png")
