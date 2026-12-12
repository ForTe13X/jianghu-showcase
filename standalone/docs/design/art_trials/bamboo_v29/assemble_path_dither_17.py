"""Review an exact-palette row warp of PixelLab earth on the V28 path.

Ordered pixel selection spreads fractional shifts across the row instead of
moving every source pixel on the same scanline. This is a study, not runtime.
"""

from pathlib import Path
import math

import numpy as np
from PIL import Image

from assemble_route_study_09 import route_x, source_route_x, blend

ROOT = Path(__file__).resolve().parent
source = np.asarray(Image.open(ROOT / "terrain_base_trial_05.png").convert("RGBA"))
base = np.asarray(Image.open(ROOT / "moss_material_10.png").convert("RGBA")).copy()
water_plate = np.asarray(Image.open(ROOT / "terrain_route_study_14.png").convert("RGBA"))
base[:, 430:] = water_plate[:, 430:]

bayer = np.array([
    [0, 8, 2, 10],
    [12, 4, 14, 6],
    [3, 11, 1, 9],
    [15, 7, 13, 5],
])
for y in range(360):
    center = route_x(y)
    shift = source_route_x(y) - center
    for x in range(max(0, math.floor(center - 44)), min(640, math.ceil(center + 45))):
        delta = abs(x - center)
        if delta > 44:
            continue
        sx_float = x + shift
        sx = math.floor(sx_float)
        if (sx_float - sx) * 16 > bayer[y % 4, x % 4]:
            sx += 1
        weight = min(1.0, (44 - delta) / 12.0)
        base[y, x] = blend(base[y, x], source[y, sx], weight)

Image.fromarray(base, "RGBA").save(ROOT / "terrain_route_study_17.png")
