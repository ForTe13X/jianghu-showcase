"""Narrow the PixelLab Study 18 bank around its slate water pixels.

This only selects existing PixelLab pixels from the Study 18 water and moss
sources. It paints no new terrain detail and does not change the west route.
The outputs are isolated review variants, never runtime art by themselves.
"""

from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parent
study = np.asarray(Image.open(ROOT / "terrain_route_study_18.png").convert("RGBA"))
moss = np.asarray(Image.open(ROOT / "moss_material_10.png").convert("RGBA"))

# The painted pool uses two dominant blue-gray shades and a few highlight
# pixels. Limit detection to the known right-clearing review area.
water = np.zeros(study.shape[:2], dtype=bool)
rgb = study[:, :, :3].astype(np.int16)
water[105:275, 450:610] = (
    (rgb[105:275, 450:610, 2] > rgb[105:275, 450:610, 0] + 8)
    & (rgb[105:275, 450:610, 1] > rgb[105:275, 450:610, 0] + 5)
)

# Grow ownership in whole source pixels. These are source-image selections,
# not a generated blur or new interpolated palette.
bands = [water]
for _ in range(20):
    previous = bands[-1]
    padded = np.pad(previous, 1)
    neighbors = np.zeros_like(previous)
    for dy in range(3):
        for dx in range(3):
            neighbors |= padded[dy:dy + 360, dx:dx + 640]
    bands.append(neighbors)

bayer = np.array([
    [0, 8, 2, 10],
    [12, 4, 14, 6],
    [3, 11, 1, 9],
    [15, 7, 13, 5],
], dtype=np.uint8)
threshold = np.tile(bayer, (90, 160))

for radius in (4, 8, 12):
    selection = bands[radius].copy()
    for ring in range(1, 5):
        edge = bands[radius + ring] & ~bands[radius + ring - 1]
        selection |= edge & (threshold < (5 - ring) * 3)
    out = study.copy()
    out[:, 430:] = moss[:, 430:]
    out[selection] = study[selection]
    output = ROOT / f"terrain_route_study_20_bank_{radius}.png"
    Image.fromarray(out, "RGBA").save(output)
    print(output.name, "water pixels", int(water.sum()), "selected pixels", int(selection.sum()))
