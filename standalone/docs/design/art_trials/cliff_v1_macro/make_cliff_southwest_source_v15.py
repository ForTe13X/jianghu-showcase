"""Prepare a contextual 176x192 southwest Cliff outpaint below the master."""

from pathlib import Path
from PIL import Image, ImageDraw


ROOT = Path(__file__).resolve().parent
MASTER = ROOT.parents[3] / "labs/skeleton_lab/assets/encounter_tiles/stone_cliff_wilderness_688x384.png"
SOUTH = ROOT / "cliff_south_outpaint_v7.png"
SOURCE = ROOT / "cliff_southwest_source_v15.png"
MASK = ROOT / "cliff_southwest_mask_v15.png"
BLUEPRINT = ROOT / "CLIFF_SOUTHWEST_CONTACT_BLUEPRINT_V15.png"

master = Image.open(MASTER).convert("RGBA")
south = Image.open(SOUTH).convert("RGBA")
assert master.size == (688, 384) and south.size == (512, 384)

# World rectangle x680..1192, y576..960. Preserve the approved master above
# and V7's generated south continuation to the right of the missing strip.
source = Image.new("RGBA", (512, 384), (28, 41, 53, 255))
source.alpha_composite(master.crop((0, 192, 512, 384)), (0, 0))
source.alpha_composite(south.crop((0, 192, 336, 384)), (176, 192))
source.save(SOURCE)

mask = Image.new("RGB", source.size, "black")
ImageDraw.Draw(mask).rectangle((0, 192, 175, 383), fill="white")
mask.save(MASK)

blueprint = source.copy()
draw = ImageDraw.Draw(blueprint, "RGBA")
draw.rectangle((0, 192, 175, 383), fill=(75, 144, 171, 92), outline=(126, 228, 246), width=3)
draw.text((10, 204), "V15: west wall continuation", fill="white")
draw.text((10, 365), "only this gap changes", fill="white")
draw.text((12, 16), "approved district context", fill=(255, 232, 158))
draw.text((190, 205), "V7 south context stays", fill=(255, 232, 158))
blueprint.convert("RGB").save(BLUEPRINT)
print(f"source={SOURCE} mask={MASK} blueprint={BLUEPRINT}")
