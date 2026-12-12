"""Cut one irregular scree patch from the PixelLab V21 macro ground trial."""

from math import cos, sin
from pathlib import Path

from PIL import Image


ROOT = Path(__file__).resolve().parent
source = Image.open(ROOT / "cliff_scree_ground_v21_raw.png").convert("RGBA")
patch = source.crop((0, 173, 512, 397))
pixels = patch.load()
width, height = patch.size

for y in range(height):
    for x in range(width):
        # A broken natural boundary lets the old shelf material show through.
        left = 21 + 6 * sin(y * 0.055) + 4 * sin(y * 0.14)
        right = width - 22 + 7 * cos(y * 0.065) + 4 * sin(y * 0.12)
        top = 18 + 6 * sin(x * 0.045) + 3 * cos(x * 0.15)
        bottom = height - 19 + 6 * cos(x * 0.055) + 3 * sin(x * 0.12)
        edge = min(x - left, right - x, y - top, bottom - y)
        alpha = max(0, min(255, round(255 * edge / 15)))
        r, g, b, _ = pixels[x, y]
        pixels[x, y] = (r, g, b, alpha)

patch.save(ROOT / "cliff_scree_patch_v22.png")
