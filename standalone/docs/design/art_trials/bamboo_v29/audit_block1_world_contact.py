"""Visual placement audit for V2's first world-space review camera.

This is a comparison artifact, never a runtime asset. It places the existing
district at its catalog origin against Study 18 at camera world (390,320),
corresponding to the V2 camera center near (710,500). No source pixels change.
"""

from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent
PROJECT = ROOT.parents[3]
candidate = Image.open(ROOT / "terrain_route_study_18.png").convert("RGB")
district = Image.open(
    PROJECT / "labs/skeleton_lab/assets/encounter_tiles/bamboo_wilderness_688x384.png"
).convert("RGB")

camera_origin = (390, 320)
district_origin = (680, 384)
district_at = (district_origin[0] - camera_origin[0], district_origin[1] - camera_origin[1])
contact = candidate.copy()
contact.paste(district, district_at)

sheet = Image.new("RGB", (1280, 360), "#171717")
sheet.paste(candidate, (0, 0))
sheet.paste(contact, (640, 0))
draw = ImageDraw.Draw(sheet)
for x in (district_at[0], 640 + district_at[0]):
    draw.line((x, 0, x, 359), fill="#f8c95a", width=1)
sheet.save(ROOT / "block1_world_contact_audit.png")
print("camera origin", camera_origin, "district at screen", district_at)
