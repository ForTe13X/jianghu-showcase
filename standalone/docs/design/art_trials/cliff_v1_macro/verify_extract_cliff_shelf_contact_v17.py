"""Verify frozen context and extract only generated shelf-contact pixels."""

from hashlib import sha256
from pathlib import Path
from PIL import Image


ROOT = Path(__file__).resolve().parent
SOURCE = ROOT / "cliff_shelf_contact_source_v17.png"
RESULT = ROOT / "cliff_shelf_contact_inpaint_v17.png"
CUTOUT = ROOT / "cliff_shelf_contact_cutout_v17.png"

source = Image.open(SOURCE).convert("RGBA")
result = Image.open(RESULT).convert("RGBA")
assert source.size == result.size == (512, 384)
inside_changed = outside_changed = 0
for y in range(384):
    for x in range(512):
        changed = source.getpixel((x, y)) != result.getpixel((x, y))
        if 50 <= x < 360 and 110 <= y < 200:
            inside_changed += int(changed)
        else:
            outside_changed += int(changed)
assert inside_changed > 0, "PixelLab did not change the intended contact"
assert outside_changed == 0, "PixelLab changed protected context"

cutout = result.crop((50, 110, 360, 200))
pixels = cutout.load()
for y in range(90):
    for x in range(310):
        edge = min(1.0, x / 9.0, (309 - x) / 9.0,
                   y / 9.0, (89 - y) / 9.0)
        r, g, b, a = pixels[x, y]
        pixels[x, y] = (r, g, b, round(a * edge))
cutout.save(CUTOUT)

print(f"inside_changed={inside_changed} outside_changed={outside_changed}")
print(f"result_sha256={sha256(RESULT.read_bytes()).hexdigest().upper()}")
print(f"cutout_sha256={sha256(CUTOUT.read_bytes()).hexdigest().upper()}")
