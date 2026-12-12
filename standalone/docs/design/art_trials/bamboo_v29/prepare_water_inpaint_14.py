"""Prepare a targeted PixelLab shoreline repair for the rejected route study.

Only the bank and the outer few pixels of the water are white in the mask;
PixelLab must preserve the west route and every other ground pixel exactly.
"""

from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

ROOT = Path(__file__).resolve().parent
source = Image.open(ROOT / "terrain_route_study_13.png").convert("RGBA")
crop = source.crop((128, 0, 640, 360))
pixels = np.asarray(crop)
water = np.all(pixels[:, :, :3] == [65, 83, 93], axis=2)
base_mask = Image.fromarray(np.where(water, 255, 0).astype(np.uint8), "L")
outer = np.asarray(base_mask.filter(ImageFilter.MaxFilter(31))) > 0
inner = np.asarray(base_mask.filter(ImageFilter.MinFilter(9))) > 0
ring = outer & ~inner
# The old opaque bank exists only in the east clearing; no other similar
# material may be regenerated.
ring[:70] = False
ring[300:] = False
ring[:, :320] = False
mask = Image.fromarray(np.where(ring, 255, 0).astype(np.uint8), "L")
crop.save(ROOT / "water_inpaint_input_14.png")
mask.save(ROOT / "water_edge_mask_14.png")
print("masked pixels", int(ring.sum()))
