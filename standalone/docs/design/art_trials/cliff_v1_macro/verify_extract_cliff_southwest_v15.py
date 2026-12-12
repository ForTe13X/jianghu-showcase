"""Check PixelLab mask preservation and extract the southwest canyon cutout."""

from hashlib import sha256
from pathlib import Path
from PIL import Image


ROOT = Path(__file__).resolve().parent
SOURCE = ROOT / "cliff_southwest_source_v15.png"
RESULT = ROOT / "cliff_southwest_outpaint_v15.png"
CUTOUT = ROOT / "cliff_southwest_cutout_v15.png"

source = Image.open(SOURCE).convert("RGBA")
result = Image.open(RESULT).convert("RGBA")
assert source.size == result.size == (512, 384)
inside_changed = outside_changed = 0
for y in range(384):
    for x in range(512):
        changed = source.getpixel((x, y)) != result.getpixel((x, y))
        if x < 176 and y >= 192:
            inside_changed += int(changed)
        else:
            outside_changed += int(changed)
assert inside_changed > 0, "southwest mask was unchanged"
assert outside_changed == 0, "accepted upper/right context changed"

cutout = result.crop((0, 192, 176, 384))
pixels = cutout.load()
for y in range(192):
    for x in range(176):
        left = min(1.0, x / 20.0)
        bottom = min(1.0, (191 - y) / 28.0)
        r, g, b, a = pixels[x, y]
        pixels[x, y] = (r, g, b, round(a * min(left, bottom)))
cutout.save(CUTOUT)

print(f"inside_changed={inside_changed} outside_changed={outside_changed}")
print(f"result_sha256={sha256(RESULT.read_bytes()).hexdigest().upper()}")
print(f"cutout_sha256={sha256(CUTOUT.read_bytes()).hexdigest().upper()}")
