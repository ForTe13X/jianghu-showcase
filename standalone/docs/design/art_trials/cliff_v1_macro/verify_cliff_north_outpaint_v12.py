"""Verify the first PixelLab north extension and extract its runtime strip."""

from hashlib import sha256
from pathlib import Path
from PIL import Image


ROOT = Path(__file__).resolve().parent
SOURCE = ROOT / "cliff_north_source_v12.png"
RESULT = ROOT / "cliff_north_outpaint_v12.png"
STRIP = ROOT / "cliff_north_strip_v12.png"

source = Image.open(SOURCE).convert("RGBA")
result = Image.open(RESULT).convert("RGBA")
assert source.size == result.size == (512, 384)
outside_changed = sum(source.getpixel((x, y)) != result.getpixel((x, y))
                      for y in range(192, 384) for x in range(512))
inside_changed = sum(source.getpixel((x, y)) != result.getpixel((x, y))
                     for y in range(0, 192) for x in range(512))
assert outside_changed == 0, "approved master context changed"
assert inside_changed > 0, "north extension is empty"

strip = result.crop((0, 0, 512, 192))
pixels = strip.load()
for y in range(192):
    for x in range(512):
        top = min(1.0, y / 28.0)
        left = min(1.0, x / 18.0)
        alpha = round(255 * min(top, left))
        pixels[x, y] = (*pixels[x, y][:3], alpha)
strip.save(STRIP)

print(f"inside_changed={inside_changed} outside_changed={outside_changed}")
print(f"result_sha256={sha256(RESULT.read_bytes()).hexdigest().upper()}")
print(f"strip_sha256={sha256(STRIP.read_bytes()).hexdigest().upper()}")
