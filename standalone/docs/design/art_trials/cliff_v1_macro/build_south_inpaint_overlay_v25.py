"""Prepare a reversible ground-only overlay from the PixelLab V24 sample."""

from math import cos, sin
from pathlib import Path

from PIL import Image


ROOT = Path(__file__).resolve().parent
source = Image.open(ROOT / "cliff_south_inpaint_v24_raw.png").convert("RGBA")
mask = Image.open(ROOT / "cliff_south_context_mask_v24.png").convert("RGB")
pixels = source.load()
mask_pixels = mask.load()

for y in range(256):
    for x in range(256):
        # Keep a soft overlap with the original shelf. The Pro Flash pixels
        # outside the white mask are already verified identical to the input.
        top = 50 + 8 * sin(x * 0.04) + 4 * cos(x * 0.11)
        if mask_pixels[x, y][0] == 0:
            alpha = 0
        else:
            distance = min(y - top, x, 255 - x, 255 - y)
            alpha = round(255 * max(0.0, min(1.0, distance / 18.0)))
        r, g, b, _ = pixels[x, y]
        pixels[x, y] = (r, g, b, alpha)

source.save(ROOT / "cliff_south_inpaint_overlay_v25.png")
