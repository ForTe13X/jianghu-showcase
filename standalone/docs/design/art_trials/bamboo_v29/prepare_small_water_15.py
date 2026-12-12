"""Prepare a small water inpaint on the approved PixelLab moss material.

The path stays at its authored pixels. This produces review inputs only.
"""

from pathlib import Path
import math

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parent
plate = np.asarray(Image.open(ROOT / "terrain_route_study_14.png").convert("RGBA")).copy()
moss = np.asarray(Image.open(ROOT / "moss_material_10.png").convert("RGBA"))
# Remove the entire old water/bank area using the original moss pixels, which
# are identical to the unmodified surrounding plate away from the old bank.
plate[:, 430:610] = moss[:, 430:610]
Image.fromarray(plate, "RGBA").save(ROOT / "terrain_dry_15.png")
crop = plate[:, 128:640]
Image.fromarray(crop, "RGBA").save(ROOT / "small_water_input_15.png")

mask = np.zeros((360, 512), dtype=np.uint8)
for y in range(105, 271):
    cy = (y - 188) / 82.0
    for x in range(345, 466):
        cx = (x - 405 - 4 * math.sin(y / 29.0)) / 56.0
        if cx * cx + cy * cy < 1.0 + 0.06 * math.sin(y * 0.38 + x * 0.11):
            mask[y, x] = 255
Image.fromarray(mask, "L").save(ROOT / "small_water_mask_15.png")
print("masked pixels", int((mask > 0).sum()))
