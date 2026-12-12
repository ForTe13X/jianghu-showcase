"""Value-only review of the PixelLab Study 18 material at the district seam.

Keeps source pixel shapes and the west road. Produces comparison evidence only.
"""

from pathlib import Path
import math

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
PROJECT = HERE.parents[3]
base = Image.open(HERE / "terrain_route_study_18.png").convert("RGB")
district = Image.open(PROJECT / "labs/skeleton_lab/assets/encounter_tiles/bamboo_wilderness_688x384.png").convert("RGB")
edge = Image.open(HERE / "bamboo_edge_culms_26.png").convert("RGBA")
graded = base.copy()
pixels = graded.load()

for y in range(360):
    for x in range(155, 290):
        # An uneven, broad forest-floor value shift, never a straight band.
        leading_edge = 180 + 7 * math.sin(y / 34.0) + 4 * math.sin(y / 11.0)
        t = max(0.0, min(1.0, (x - leading_edge) / (290 - leading_edge)))
        t = t * t * (3 - 2 * t)
        r, g, b = pixels[x, y]
        pixels[x, y] = (
            round(r * (1.0 - 0.61 * t)),
            round(g * (1.0 - 0.53 * t)),
            round(b * (1.0 - 0.46 * t)),
        )

graded.save(HERE / "ground_value_transition_27.png")
contact = graded.convert("RGBA")
contact.paste(district, (290, 64))
contact.alpha_composite(edge, (214, 101))
contact.convert("RGB").save(HERE / "ground_value_contact_27.png")

sheet = Image.new("RGB", (1280, 360), "#171717")
baseline = base.convert("RGBA")
baseline.paste(district, (290, 64))
baseline.alpha_composite(edge, (214, 101))
sheet.paste(baseline.convert("RGB"), (0, 0))
sheet.paste(contact.convert("RGB"), (640, 0))
draw = ImageDraw.Draw(sheet)
for x in (290, 930):
    draw.line((x, 0, x, 359), fill="#f8c95a", width=1)
sheet.save(HERE / "ground_value_comparison_27.png")
