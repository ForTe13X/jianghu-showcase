"""Verify sequential PixelLab outpaints and make one native-scale north strip."""

from hashlib import sha256
from pathlib import Path
from PIL import Image


ROOT = Path(__file__).resolve().parent
LEFT = ROOT / "cliff_north_outpaint_v12.png"
RIGHT_SOURCE = ROOT / "cliff_north_right_source_v13.png"
RIGHT = ROOT / "cliff_north_right_outpaint_v13.png"
STRIP = ROOT / "cliff_north_strip_v13.png"

left = Image.open(LEFT).convert("RGBA")
right_source = Image.open(RIGHT_SOURCE).convert("RGBA")
right = Image.open(RIGHT).convert("RGBA")
assert left.size == right_source.size == right.size == (512, 384)

outside_changed = 0
inside_changed = 0
for y in range(384):
    for x in range(512):
        changed = right_source.getpixel((x, y)) != right.getpixel((x, y))
        if x >= 336 and y < 192:
            inside_changed += int(changed)
        else:
            outside_changed += int(changed)
assert outside_changed == 0, "PixelLab changed preserved overlap/master"
assert inside_changed > 0, "PixelLab did not extend the east wall"

preserved_overlap = right.crop((0, 0, 336, 192))
expected_overlap = left.crop((176, 0, 512, 192))
assert list(preserved_overlap.getdata()) == list(expected_overlap.getdata()), \
    "east source drifted from west outpaint"

strip = Image.new("RGBA", (688, 192), (0, 0, 0, 0))
strip.alpha_composite(left.crop((0, 0, 512, 192)), (0, 0))
strip.alpha_composite(right.crop((336, 0, 512, 192)), (512, 0))
pixels = strip.load()
for y in range(192):
    for x in range(688):
        top = min(1.0, y / 34.0)
        left_edge = min(1.0, x / 20.0)
        right_edge = min(1.0, (687 - x) / 20.0)
        pixels[x, y] = (*pixels[x, y][:3], round(255 * min(top, left_edge, right_edge)))
strip.save(STRIP)

print(f"right_inside_changed={inside_changed} right_outside_changed={outside_changed}")
print(f"overlap_exact_pixels={336 * 192}")
print(f"right_sha256={sha256(RIGHT.read_bytes()).hexdigest().upper()}")
print(f"strip_sha256={sha256(STRIP.read_bytes()).hexdigest().upper()}")
