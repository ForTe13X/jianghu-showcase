"""Prepare the northwest gap after V13 whole-region review.

World crop is x456..968, y192..576. Only its upper-left 224x192 is blank.
Approved V4 west-ravine pixels and verified V12/V13 north pixels are context.
"""

from pathlib import Path
from PIL import Image, ImageDraw


ROOT = Path(__file__).resolve().parent
MASTER = ROOT.parents[3] / "labs" / "skeleton_lab" / "assets" / "encounter_tiles" / "stone_cliff_wilderness_688x384.png"
WEST = ROOT / "cliff_west_outpaint_v4.png"
LEFT_NORTH = ROOT / "cliff_north_outpaint_v12.png"
SOURCE = ROOT / "cliff_northwest_source_v14.png"
MASK = ROOT / "cliff_northwest_mask_v14.png"
BLUEPRINT = ROOT / "CLIFF_NORTH_CONTACT_BLUEPRINT_V4.png"

master = Image.open(MASTER).convert("RGBA")
west = Image.open(WEST).convert("RGBA")
left_north = Image.open(LEFT_NORTH).convert("RGBA")
assert master.size == (688, 384) and west.size == left_north.size == (512, 384)

source = Image.new("RGBA", (512, 384), (28, 40, 49, 255))
source.alpha_composite(left_north.crop((0, 0, 288, 192)), (224, 0))
source.alpha_composite(west.crop((0, 0, 224, 192)), (0, 192))
source.alpha_composite(master.crop((0, 0, 288, 192)), (224, 192))
source.save(SOURCE)

mask = Image.new("RGB", source.size, "black")
ImageDraw.Draw(mask).rectangle((0, 0, 223, 191), fill="white")
mask.save(MASK)

blueprint = source.copy()
draw = ImageDraw.Draw(blueprint, "RGBA")
draw.rectangle((0, 0, 223, 191), fill=(85, 149, 169, 95), outline=(138, 227, 242), width=3)
draw.text((12, 15), "V14: continue west wall north", fill="white")
draw.text((12, 172), "only this gap changes", fill="white")
draw.text((236, 12), "V13 north context stays", fill=(255, 236, 154))
draw.text((12, 205), "V4 west pixels stay", fill=(255, 236, 154))
blueprint.convert("RGB").save(BLUEPRINT)
print(f"source={SOURCE} mask={MASK} blueprint={BLUEPRINT}")
