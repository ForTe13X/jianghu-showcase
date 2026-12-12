"""Place PixelLab's transparent shallow-pool pixels on the PixelLab moss base.

This is a terrain-only review plate. The 96px source is kept at native scale;
the actor route and all left-side pixels match Study 18 exactly.
"""

from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parent
study = np.asarray(Image.open(ROOT / "terrain_route_study_18.png").convert("RGBA"))
moss = np.asarray(Image.open(ROOT / "moss_material_10.png").convert("RGBA"))
pool = Image.open(ROOT / "shallow_pool_source_22.png").convert("RGBA")

out = study.copy()
out[:, 430:] = moss[:, 430:]
plate = Image.fromarray(out, "RGBA")
plate.paste(pool, (475, 130), pool.getchannel("A"))
plate.save(ROOT / "terrain_route_study_22.png")
print("unchanged outside right clearing", bool(np.array_equal(np.asarray(plate)[:, :430], study[:, :430])))
