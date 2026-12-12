"""Planning overlay: compare V2 lower collision footprint with PixelLab V7 art."""

from pathlib import Path
from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
base = Image.open(HERE / "cliff_south_outpaint_v7.png").convert("RGBA")
mask = Image.new("RGBA", base.size)
draw = ImageDraw.Draw(mask)
walkable = [
    (342, 786), (548, 764), (810, 780), (1005, 784),
    (1190, 749), (1380, 801), (1500, 930), (1500, 1152),
    (973, 1152), (955, 1020), (704, 954), (430, 933), (322, 888),
]
local = [(x - 856, y - 576) for x, y in walkable]
draw.polygon(local, fill=(255, 55, 55, 42))
draw.line(local + local[:1], fill=(255, 70, 60, 220), width=3)
draw.line([(1102 - 856, 687 - 576), (1070 - 856, 820 - 576),
           (1040 - 856, 960 - 576)], fill=(255, 220, 75, 245), width=3)
out = Image.alpha_composite(base, mask)
out.save(HERE / "cliff_south_alignment_v7.png")
