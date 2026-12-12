"""Prepare a bounded native-scale PixelLab inpaint for the upper cliff face.

The source is a crop of an actual Godot V10 render. The white mask lies below
the upper ledge's outer contour; the image is a generation input, not runtime
art. Runtime integration uses only the masked output pixels.
"""

from pathlib import Path
from PIL import Image, ImageDraw


ROOT = Path(__file__).resolve().parent
CAPTURE = ROOT / "cliff_upper_v10_source.png"
SOURCE = ROOT / "cliff_upper_wall_source_v11.png"
MASK = ROOT / "cliff_upper_wall_mask_v11.png"
PREVIEW = ROOT / "cliff_upper_wall_mask_preview_v11.png"

CROP_LEFT, CROP_TOP = 384, 256
WIDTH, HEIGHT = 512, 384
WORLD_LEFT, WORLD_TOP = 1234, 301

image = Image.open(CAPTURE).convert("RGBA")
assert image.size == (1280, 720), image.size
source = image.crop((CROP_LEFT, CROP_TOP, CROP_LEFT + WIDTH, CROP_TOP + HEIGHT))
source.save(SOURCE)

world_outline = [
    (1660, 301), (1746, 301), (1746, 685), (1340, 685),
    (1300, 551), (1390, 584), (1510, 511), (1630, 382),
]
local_outline = [(x - WORLD_LEFT, y - WORLD_TOP) for x, y in world_outline]
mask = Image.new("RGB", (WIDTH, HEIGHT), "black")
ImageDraw.Draw(mask).polygon(local_outline, fill="white")
mask.save(MASK)

preview = source.copy()
red = Image.new("RGBA", source.size, (245, 72, 60, 105))
preview.paste(red, (0, 0), mask.convert("L"))
ImageDraw.Draw(preview).line(local_outline + local_outline[:1], fill=(255, 235, 130), width=2)
preview.save(PREVIEW)
print(f"source={SOURCE} mask={MASK} masked_pixels={sum(mask.convert('L').histogram()[1:])}")
