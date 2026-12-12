"""Verify the targeted northwest outpaint and assemble the native Cliff north band."""

from hashlib import sha256
from pathlib import Path
from PIL import Image


ROOT = Path(__file__).resolve().parent
SOURCE = ROOT / "cliff_northwest_source_v14.png"
NORTHWEST = ROOT / "cliff_northwest_outpaint_v14.png"
NORTH = ROOT / "cliff_north_outpaint_v12.png"
EAST = ROOT / "cliff_north_right_outpaint_v13.png"
STRIP = ROOT / "cliff_north_strip_v14.png"

source = Image.open(SOURCE).convert("RGBA")
northwest = Image.open(NORTHWEST).convert("RGBA")
north = Image.open(NORTH).convert("RGBA")
east = Image.open(EAST).convert("RGBA")
assert source.size == northwest.size == north.size == east.size == (512, 384)

inside_changed = outside_changed = 0
for y in range(384):
    for x in range(512):
        changed = source.getpixel((x, y)) != northwest.getpixel((x, y))
        if x < 224 and y < 192:
            inside_changed += int(changed)
        else:
            outside_changed += int(changed)
assert inside_changed > 0, "northwest mask was unchanged"
assert outside_changed == 0, "PixelLab changed accepted context outside mask"
assert list(northwest.crop((224, 0, 512, 192)).getdata()) == list(
    north.crop((0, 0, 288, 192)).getdata()
), "northwest source and accepted V12 context differ"

strip = Image.new("RGBA", (912, 192), (0, 0, 0, 0))
strip.alpha_composite(northwest.crop((0, 0, 224, 192)), (0, 0))
strip.alpha_composite(north.crop((0, 0, 512, 192)), (224, 0))
strip.alpha_composite(east.crop((336, 0, 512, 192)), (736, 0))
pixels = strip.load()
for y in range(192):
    for x in range(912):
        top = min(1.0, y / 34.0)
        left_edge = min(1.0, x / 20.0)
        right_edge = min(1.0, (911 - x) / 20.0)
        pixels[x, y] = (*pixels[x, y][:3], round(255 * min(top, left_edge, right_edge)))
strip.save(STRIP)

print(f"northwest_inside_changed={inside_changed} outside_changed={outside_changed}")
print("preserved_overlap_exact_pixels=55296")
print(f"northwest_sha256={sha256(NORTHWEST.read_bytes()).hexdigest().upper()}")
print(f"strip_sha256={sha256(STRIP.read_bytes()).hexdigest().upper()}")
