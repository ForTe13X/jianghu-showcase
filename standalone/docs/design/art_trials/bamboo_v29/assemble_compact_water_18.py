"""Compact PixelLab-painted water and bank for isolated Block 1 review.

Both source textures are PixelLab outputs. The mask is the changed-pixel
ownership of the inpainted bank, scaled without adding new painted detail.
"""

from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parent
study = np.asarray(Image.open(ROOT / "terrain_route_study_17.png").convert("RGBA"))
moss = np.asarray(Image.open(ROOT / "moss_material_10.png").convert("RGBA"))
water = np.asarray(Image.open(ROOT / "terrain_route_study_14.png").convert("RGBA"))

base = study.copy()
base[:, 430:] = moss[:, 430:]
box = (455, 65, 595, 287)
x0, y0, x1, y1 = box
paint = water[y0:y1, x0:x1]
dry = moss[y0:y1, x0:x1]
mask = (np.max(np.abs(paint.astype(np.int16) - dry.astype(np.int16)), axis=2) > 4).astype(np.uint8) * 255
size = (108, 150)
paint_image = Image.fromarray(paint, "RGBA").resize(size, Image.Resampling.NEAREST)
mask_image = Image.fromarray(mask, "L").resize(size, Image.Resampling.NEAREST)
result = Image.fromarray(base, "RGBA")
result.paste(paint_image, (471, 112), mask_image)
result.save(ROOT / "terrain_route_study_18.png")
print("source changed pixels", int((mask > 0).sum()))
