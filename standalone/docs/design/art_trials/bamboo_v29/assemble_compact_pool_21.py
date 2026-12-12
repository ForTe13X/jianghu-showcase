"""Select a compact pool from the PixelLab Study 18 water and moss pixels.

The study changes only the right clearing. It does not paint or interpolate
new pixels, move the route, or import art into the playable encounter.
"""

from pathlib import Path
import math

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parent
source = np.asarray(Image.open(ROOT / "terrain_route_study_18.png").convert("RGBA"))
moss = np.asarray(Image.open(ROOT / "moss_material_10.png").convert("RGBA"))
rgb = source[:, :, :3].astype(np.int16)
blue = (rgb[:, :, 2] > rgb[:, :, 0] + 8) & (rgb[:, :, 1] > rgb[:, :, 0] + 5)
pool = np.zeros((360, 640), dtype=bool)

for y in range(136, 237):
    xs = np.flatnonzero(blue[y, 470:590]) + 470
    if xs.size == 0:
        continue
    center = float(np.mean(xs))
    relative_y = (y - 186.0) / 50.0
    half_width = 21.0 * math.sqrt(max(0.0, 1.0 - relative_y * relative_y))
    pool[y, xs[np.abs(xs - center) <= half_width]] = True

# Keep five existing bank pixels around the new water silhouette, then use a
# scattered three-pixel ownership edge where the source and moss meet.
bands = [pool]
for _ in range(8):
    old = bands[-1]
    padded = np.pad(old, 1)
    new = np.zeros_like(old)
    for dy in range(3):
        for dx in range(3):
            new |= padded[dy:dy + 360, dx:dx + 640]
    bands.append(new)

bayer = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]])
threshold = np.tile(bayer, (90, 160))
selection = bands[5].copy()
for ring, cutoff in ((6, 10), (7, 7), (8, 4)):
    selection |= (bands[ring] & ~bands[ring - 1]) & (threshold < cutoff)

out = source.copy()
out[:, 430:] = moss[:, 430:]
out[selection] = source[selection]
Image.fromarray(out, "RGBA").save(ROOT / "terrain_route_study_21.png")
print("pool pixels", int(pool.sum()), "selected pixels", int(selection.sum()))
