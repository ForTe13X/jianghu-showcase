"""Exact corridor ownership mask for PixelLab's Bamboo Pass path study."""

from pathlib import Path
import math

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parent
material = Image.open(ROOT / "moss_material_10.png").convert("RGBA")
material.crop((0, 0, 512, 360)).save(ROOT / "path_inpaint_input_16.png")


def center(y: int) -> float:
    knots = [(0, 138), (60, 136), (120, 140), (180, 132),
             (240, 130), (300, 119), (360, 125)]
    for (ya, xa), (yb, xb) in zip(knots, knots[1:]):
        if y <= yb:
            return xa + (xb - xa) * (y - ya) / (yb - ya)
    return 125


mask = np.zeros((360, 512), dtype=np.uint8)
for y in range(360):
    c = center(y)
    left = 20.5 + 1.7 * math.sin(y / 17.0) + 1.2 * math.sin(y * 0.43)
    right = 20.5 + 1.6 * math.sin(y / 19.0 + 1.8) + 1.1 * math.sin(y * 0.39)
    for x in range(max(0, int(c - left - 1)), min(512, int(c + right + 2))):
        if c - left <= x <= c + right:
            mask[y, x] = 255
Image.fromarray(mask, "L").save(ROOT / "path_mask_16.png")
print("masked pixels", int((mask > 0).sum()))
