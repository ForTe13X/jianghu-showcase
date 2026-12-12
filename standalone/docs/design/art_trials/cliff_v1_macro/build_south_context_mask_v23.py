"""Mask the broad repeated south shelf while preserving the stump and shrine."""

from math import cos, sin
from pathlib import Path

from PIL import Image


ROOT = Path(__file__).resolve().parent
SIZE = 512
mask = Image.new("RGB", (SIZE, SIZE), "black")
px = mask.load()

for x in range(SIZE):
    # The boundary follows the broken gravel seam below both landmark bases.
    top = 270 + 11 * sin(x * 0.026) + 5 * cos(x * 0.083)
    for y in range(SIZE):
        if y >= top:
            px[x, y] = (255, 255, 255)

mask.save(ROOT / "cliff_south_context_mask_v23.png")
