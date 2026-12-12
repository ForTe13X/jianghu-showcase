"""Cut the bounded PixelLab transition into a reversible ground overlay."""

from math import cos, sin
from pathlib import Path

from PIL import Image


ROOT = Path(__file__).resolve().parent
source = Image.open(ROOT / "cliff_south_left_join_v31_raw.png").convert("RGBA")
pixels = source.load()

for y in range(256):
    width = 39 + 6 * sin(y * 0.045) + 4 * cos(y * 0.12)
    for x in range(256):
        distance = min(width - abs(x - 128), y - 72, 255 - y)
        alpha = round(255 * max(0.0, min(1.0, distance / 12.0)))
        r, g, b, _ = pixels[x, y]
        pixels[x, y] = (r, g, b, alpha)

source.save(ROOT / "cliff_south_left_join_overlay_v32.png")
