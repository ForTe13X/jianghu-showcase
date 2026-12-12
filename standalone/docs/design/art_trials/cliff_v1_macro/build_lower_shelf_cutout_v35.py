"""Clip the PixelLab macro plate to the V16 lower shelf trial footprint."""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter


ROOT = Path(__file__).resolve().parent
source = Image.open(ROOT / "cliff_lower_shelf_v34_raw.png").convert("RGBA")
mask = Image.new("L", source.size, 0)
draw = ImageDraw.Draw(mask)
# World frame: (812,768)..(1500,1152). This is a review cut, with a small
# feather along the estimated shelf edge; V16 collision remains authoritative.
draw.polygon(
    [(-2, 31), (193, 26), (378, -18), (568, 33), (688, 162),
     (688, 384), (161, 384), (143, 252), (-2, 214)],
    fill=255,
)
mask = mask.filter(ImageFilter.GaussianBlur(4))
source.putalpha(mask)
source.save(ROOT / "cliff_lower_shelf_cutout_v35.png")
