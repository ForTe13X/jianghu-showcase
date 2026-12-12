"""Build an L-shaped contextual source for the west shelf's canyon backdrop."""

from pathlib import Path
from PIL import Image, ImageDraw


ROOT = Path(__file__).resolve().parent
MASTER = ROOT.parents[3] / "labs/skeleton_lab/assets/encounter_tiles/stone_cliff_wilderness_688x384.png"
WEST = ROOT / "cliff_west_outpaint_v4.png"
SOUTHWEST = ROOT / "cliff_southwest_outpaint_v15.png"
SOURCE = ROOT / "cliff_west_wall_source_v19.png"
MASK = ROOT / "cliff_west_wall_mask_v19.png"
BLUEPRINT = ROOT / "CLIFF_WEST_WALL_BLUEPRINT_V19.png"

master = Image.open(MASTER).convert("RGBA")
west = Image.open(WEST).convert("RGBA")
southwest = Image.open(SOUTHWEST).convert("RGBA")
assert master.size == (688, 384)
assert west.size == southwest.size == (512, 384)

# World x320..832,y576..960. These four accepted/context segments remain
# byte-for-byte outside the L-shaped mask. Blank pixels are only in the mask.
source = Image.new("RGBA", (512, 384), (26, 40, 52, 255))
source.alpha_composite(west.crop((0, 192, 224, 384)), (136, 0))
source.alpha_composite(master.crop((0, 192, 152, 384)), (360, 0))
source.alpha_composite(southwest.crop((0, 192, 152, 384)), (360, 192))
source.save(SOURCE)

mask = Image.new("RGB", source.size, "black")
draw = ImageDraw.Draw(mask)
draw.rectangle((0, 0, 135, 191), fill="white")
draw.rectangle((0, 192, 359, 383), fill="white")
mask.save(MASK)

blueprint = source.copy()
draw = ImageDraw.Draw(blueprint, "RGBA")
draw.rectangle((0, 0, 135, 191), fill=(81, 151, 180, 85), outline=(142, 224, 243), width=3)
draw.rectangle((0, 192, 359, 383), fill=(81, 151, 180, 85), outline=(142, 224, 243), width=3)
draw.text((8, 12), "west corner", fill="white")
draw.text((8, 207), "lower cliff behind shelf", fill="white")
draw.text((148, 12), "V4 wall stays", fill=(255, 228, 155))
draw.text((372, 12), "master stays", fill=(255, 228, 155))
draw.text((372, 207), "V15 stays", fill=(255, 228, 155))
blueprint.convert("RGB").save(BLUEPRINT)
print(f"source={SOURCE} mask={MASK} blueprint={BLUEPRINT}")
