"""Prepare one bounded native-camera shelf-edge contact study."""

from pathlib import Path
from PIL import Image, ImageDraw


ROOT = Path(__file__).resolve().parent
NATIVE = ROOT / "cliff_southwest_v14_native.png"
SOURCE = ROOT / "cliff_shelf_contact_source_v17.png"
MASK = ROOT / "cliff_shelf_contact_mask_v17.png"
BLUEPRINT = ROOT / "CLIFF_SHELF_CONTACT_BLUEPRINT_V17.png"

native = Image.open(NATIVE).convert("RGBA")
assert native.size == (1280, 720)
# Camera center (750,790) at zoom 1 maps world x320..832,y620..1004
# to screen x210..722,y190..574. It is a generation reference only.
source = native.crop((210, 190, 722, 574))
assert source.size == (512, 384)
source.save(SOURCE)

# World x370..680,y730..820: the conspicuous straight back edge, clear of
# the tree, actor, bridge and approved 688x384 district painting.
box = (50, 110, 360, 200)
mask = Image.new("RGB", source.size, "black")
ImageDraw.Draw(mask).rectangle((box[0], box[1], box[2]-1, box[3]-1), fill="white")
mask.save(MASK)

blueprint = source.copy()
draw = ImageDraw.Draw(blueprint, "RGBA")
draw.rectangle((box[0], box[1], box[2]-1, box[3]-1),
               fill=(83, 160, 182, 92), outline=(133, 225, 242), width=3)
draw.text((55, 115), "V17: visible shelf back-edge contact", fill="white")
draw.text((55, 179), "only this strip changes", fill="white")
blueprint.convert("RGB").save(BLUEPRINT)
print(f"source={SOURCE} mask={MASK} blueprint={BLUEPRINT}")
