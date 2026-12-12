"""Planning-only map for the Cliff painting's north contact.

PixelLab, not this overlay, supplies any admitted runtime pixels.
"""

from pathlib import Path
from PIL import Image, ImageDraw, ImageFont


ROOT = Path(__file__).resolve().parent
MASTER = ROOT.parents[3] / "labs" / "skeleton_lab" / "assets" / "encounter_tiles" / "stone_cliff_wilderness_688x384.png"
OUT = ROOT / "CLIFF_NORTH_CONTACT_BLUEPRINT_V3.png"

master = Image.open(MASTER).convert("RGBA")
assert master.size == (688, 384)
canvas = Image.new("RGBA", (688, 576), (27, 39, 48, 255))
canvas.alpha_composite(master, (0, 192))
draw = ImageDraw.Draw(canvas, "RGBA")

# Planned massing only: canyon wall, deep gap, shrine rear wall/roof.
draw.polygon([(0, 0), (275, 0), (292, 74), (277, 192), (0, 192)],
             fill=(54, 89, 105, 155), outline=(123, 184, 198, 230))
draw.polygon([(285, 0), (409, 0), (414, 192), (275, 192)],
             fill=(16, 34, 45, 190), outline=(63, 105, 128, 220))
draw.polygon([(411, 0), (688, 0), (688, 192), (414, 192)],
             fill=(66, 77, 87, 145), outline=(207, 147, 96, 230))
draw.line([(0, 191), (688, 191)], fill=(255, 231, 128, 230), width=2)

font = ImageFont.load_default()
draw.text((12, 16), "WEST: cliff wall continues north", fill="white", font=font)
draw.text((298, 65), "RAVINE", fill="white", font=font)
draw.text((438, 16), "EAST: rear rock + roof", fill="white", font=font)
draw.text((12, 206), "approved 688x384 PixelLab master", fill=(255, 235, 140), font=font)

# The first bounded inpaint covers source x0..512. A sequential right pass
# would preserve its overlap x176..512 and synthesize only x512..688.
draw.rectangle((0, 0, 511, 191), outline=(111, 217, 237, 255), width=2)
draw.rectangle((176, 0, 687, 191), outline=(233, 154, 99, 255), width=2)
draw.text((16, 174), "A: first 512px", fill=(181, 239, 247), font=font)
draw.text((526, 174), "B: +176px", fill=(255, 196, 140), font=font)

canvas.convert("RGB").save(OUT)
print(OUT)
