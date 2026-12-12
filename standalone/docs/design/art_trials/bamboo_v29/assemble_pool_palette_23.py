"""Palette-match the PixelLab Study 22 pool to Study 18's slate water.

Only a fixed RGB offset is applied to the native PixelLab pool pixels. The
source alpha silhouette and internal pixel detail remain unchanged.
"""

from pathlib import Path
import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parent
pool = np.asarray(Image.open(ROOT / "shallow_pool_source_22.png").convert("RGBA")).copy()
opaque = pool[:, :, 3] > 0
rgb = pool[:, :, :3].astype(np.int16)
rgb[opaque] = np.clip(rgb[opaque] + np.array([2, -14, -17]), 0, 255)
pool[:, :, :3] = rgb.astype(np.uint8)
Image.fromarray(pool, "RGBA").save(ROOT / "shallow_pool_palette_23.png")

study = np.asarray(Image.open(ROOT / "terrain_route_study_18.png").convert("RGBA"))
moss = np.asarray(Image.open(ROOT / "moss_material_10.png").convert("RGBA"))
out = study.copy()
out[:, 430:] = moss[:, 430:]
plate = Image.fromarray(out, "RGBA")
source = Image.fromarray(pool, "RGBA")
plate.paste(source, (475, 130), source.getchannel("A"))
plate.save(ROOT / "terrain_route_study_23.png")
print("unchanged outside right clearing", bool(np.array_equal(np.asarray(plate)[:, :430], study[:, :430])))
