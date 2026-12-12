"""Prepare first bounded north outpaint with native approved master context."""

from pathlib import Path
from PIL import Image, ImageDraw


ROOT = Path(__file__).resolve().parent
MASTER = ROOT.parents[3] / "labs" / "skeleton_lab" / "assets" / "encounter_tiles" / "stone_cliff_wilderness_688x384.png"
SOURCE = ROOT / "cliff_north_source_v12.png"
MASK = ROOT / "cliff_north_mask_v12.png"
PREVIEW = ROOT / "cliff_north_mask_preview_v12.png"

master = Image.open(MASTER).convert("RGBA")
assert master.size == (688, 384)
source = Image.new("RGBA", (512, 384), (28, 40, 49, 255))
source.alpha_composite(master.crop((0, 0, 512, 192)), (0, 192))
source.save(SOURCE)

mask = Image.new("RGB", source.size, "black")
ImageDraw.Draw(mask).rectangle((0, 0, 511, 191), fill="white")
mask.save(MASK)

preview = source.copy()
draw = ImageDraw.Draw(preview)
draw.rectangle((0, 0, 511, 191), outline=(255, 220, 112, 255), width=3)
draw.text((12, 10), "PIXELLAB: CONTINUE WALL + RAVINE + REAR SHRINE NORTH", fill="white")
preview.save(PREVIEW)
print(f"source={SOURCE} mask={MASK}")
