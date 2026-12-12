"""Apply the same approximate review mask to the second macro plate."""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter


ROOT = Path(__file__).resolve().parent
source = Image.open(ROOT / "cliff_lower_shelf_v36_raw.png").convert("RGBA")
mask = Image.new("L", source.size, 0)
draw = ImageDraw.Draw(mask)
draw.polygon(
    [(-2, 31), (193, 26), (378, -18), (568, 33), (688, 162),
     (688, 384), (161, 384), (143, 252), (-2, 214)],
    fill=255,
)
source.putalpha(mask.filter(ImageFilter.GaussianBlur(4)))
source.save(ROOT / "cliff_lower_shelf_cutout_v37.png")
