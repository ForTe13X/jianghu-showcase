"""Prepare sequential east extension using the accepted left outpaint as context."""

from pathlib import Path
from PIL import Image, ImageDraw


ROOT = Path(__file__).resolve().parent
MASTER = ROOT.parents[3] / "labs" / "skeleton_lab" / "assets" / "encounter_tiles" / "stone_cliff_wilderness_688x384.png"
LEFT = ROOT / "cliff_north_outpaint_v12.png"
SOURCE = ROOT / "cliff_north_right_source_v13.png"
MASK = ROOT / "cliff_north_right_mask_v13.png"
PREVIEW = ROOT / "cliff_north_right_mask_preview_v13.png"

master = Image.open(MASTER).convert("RGBA")
left = Image.open(LEFT).convert("RGBA")
assert master.size == (688, 384) and left.size == (512, 384)
source = Image.new("RGBA", (512, 384), (28, 40, 49, 255))
source.alpha_composite(master.crop((176, 0, 688, 192)), (0, 192))
source.alpha_composite(left.crop((176, 0, 512, 192)), (0, 0))
source.save(SOURCE)

mask = Image.new("RGB", (512, 384), "black")
ImageDraw.Draw(mask).rectangle((336, 0, 511, 191), fill="white")
mask.save(MASK)

preview = source.copy()
draw = ImageDraw.Draw(preview)
draw.rectangle((336, 0, 511, 191), outline=(255, 220, 112, 255), width=3)
draw.text((341, 10), "PIXELLAB EAST", fill="white")
preview.save(PREVIEW)
print(f"source={SOURCE} mask={MASK}")
