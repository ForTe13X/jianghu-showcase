"""Test an authored west road over PixelLab micro-patch moss.

Road color and centerline are taken from the approved Study 18 corridor; the
new quilt is an isolated material trial. No runtime terrain is written.
"""

from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

HERE = Path(__file__).resolve().parent
quilt = Image.open(HERE / "moss_quilt_base_29.png").convert("RGB")
study = Image.open(HERE / "terrain_route_study_18.png").convert("RGB")
source = np.asarray(study, dtype=np.int16)
height, width = source.shape[:2]
knots = [(0, 130), (60, 136), (120, 140), (180, 132),
         (240, 130), (300, 119), (360, 125)]
centers = np.interp(np.arange(height), [k[0] for k in knots], [k[1] for k in knots])
xs = np.arange(width)[None, :]
road_color = source[:, :, 0] - source[:, :, 1] >= 8
corridor = np.abs(xs - centers[:, None]) <= 30
core = np.uint8(road_color & corridor) * 255
mask = Image.fromarray(core, "L").filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.MinFilter(5))
mask = mask.filter(ImageFilter.MaxFilter(7)).filter(ImageFilter.GaussianBlur(0.7))
mask.save(HERE / "moss_quilt_road_mask_30.png")
quilt.paste(study, (0, 0), mask)
quilt.save(HERE / "moss_quilt_road_30.png")

district = Image.open(HERE.parents[3] / "labs/skeleton_lab/assets/encounter_tiles/bamboo_wilderness_688x384.png").convert("RGBA")
edge = Image.open(HERE / "bamboo_edge_culms_26.png").convert("RGBA")
contact = quilt.convert("RGBA")
contact.paste(district, (290, 64))
contact.alpha_composite(edge, (214, 101))
contact.convert("RGB").save(HERE / "moss_quilt_road_contact_30.png")
print("road mask nonzero pixels", int(np.count_nonzero(np.asarray(mask))))
