"""Match the V24 inpaint's mean shelf palette before contextual review."""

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
        top = 50 + 8 * sin(x * 0.04) + 4 * cos(x * 0.11)
        if mask_pixels[x, y][0] == 0:
            alpha = 0
        else:
            distance = min(y - top, x, 255 - x, 255 - y)
            alpha = round(255 * max(0.0, min(1.0, distance / 26.0)))
        r, g, b, _ = pixels[x, y]
        pixels[x, y] = (
            min(255, r + 8), min(255, g + 11), min(255, b + 11), alpha
        )

source.save(ROOT / "cliff_south_inpaint_overlay_v26.png")
