"""Review PixelLab Block 1 ground and edge sources against the district.

This emits comparison art only. It never writes a runtime resource. All
coordinates are the V2 working camera; the original road pixels stay in place.
"""

from pathlib import Path
import math
import sys

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
PROJECT = HERE.parents[3]
BASE = Image.open(HERE / "terrain_route_study_18.png").convert("RGBA")
DISTRICT = Image.open(PROJECT / "labs/skeleton_lab/assets/encounter_tiles/bamboo_wilderness_688x384.png").convert("RGBA")
GROUND = Image.open(HERE / "shared_ground_candidate_26.png").convert("RGBA")
assert GROUND.size == (256, 256)

# The first 30 px are a soft western material contact; the road at x≈125–140
# remains entirely sourced from Study 18. North/south contact is also feathered.
ground_layer = Image.new("RGBA", BASE.size)
ground_layer.paste(GROUND, (150, 50))
ground_alpha = Image.new("L", BASE.size)
for y in range(50, 306):
    for x in range(150, 406):
        u, v = x - 150, y - 50
        west = min(1.0, max(0.0, u / 32.0))
        north = min(1.0, max(0.0, v / 24.0))
        south = min(1.0, max(0.0, (255 - v) / 24.0))
        ground_alpha.putpixel((x, y), round(255 * min(west, north, south)))
ground_layer.putalpha(ground_alpha)
candidate = Image.alpha_composite(BASE, ground_layer)

# District contact remains exactly at the catalog's world origin. An irregular
# district reveal is a separate composition option, not an accepted seam.
district_at = (290, 64)
hard = candidate.copy()
hard.paste(DISTRICT, district_at)

reveal = candidate.copy()
district_crop = DISTRICT.crop((0, 0, 350, 296))
mask = Image.new("L", district_crop.size)
for y in range(mask.height):
    for x in range(mask.width):
        organic = 18 + 5 * math.sin(y / 16.0) + 3 * math.sin(y / 5.0)
        mask.putpixel((x, y), round(255 * min(1.0, max(0.0, (x - organic) / 18.0))))
reveal.paste(district_crop, district_at, mask)

edge_path = HERE / "bamboo_edge_culms_26.png"
if edge_path.exists():
    edge = Image.open(edge_path).convert("RGBA")
    assert edge.size == (160, 192)
    # Contact is at x=290; transparent stems reach into the western approach.
    reveal.alpha_composite(edge, (214, 101))
    old_ground_contact = BASE.copy()
    old_ground_contact.paste(DISTRICT, district_at)
    old_ground_contact.alpha_composite(edge, (214, 101))
    old_ground_contact.convert("RGB").save(HERE / "bamboo_edge_oldground_contact_26.png")

sheet = Image.new("RGB", (1280, 720), "#171717")
for img, xy in ((BASE, (0, 0)), (candidate, (640, 0)), (hard, (0, 360)), (reveal, (640, 360))):
    sheet.paste(img.convert("RGB"), xy)
draw = ImageDraw.Draw(sheet)
for x, y in ((290, 360), (930, 360)):
    draw.line((x, y, x, y + 359), fill="#f8c95a", width=1)
sheet.save(HERE / "shared_ground_contact_26.png")
print("Study 18 | ground candidate | hard district contact | staggered contact with optional edge")
