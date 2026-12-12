"""Verify the custom L mask and export only generated canyon pixels."""

from hashlib import sha256
from pathlib import Path
from PIL import Image


ROOT = Path(__file__).resolve().parent
SOURCE = ROOT / "cliff_west_wall_source_v19.png"
MASK = ROOT / "cliff_west_wall_mask_v19.png"
RESULT = ROOT / "cliff_west_wall_outpaint_v19.png"
CUTOUT = ROOT / "cliff_west_wall_cutout_v19.png"

source = Image.open(SOURCE).convert("RGBA")
mask = Image.open(MASK).convert("RGB")
result = Image.open(RESULT).convert("RGBA")
assert source.size == mask.size == result.size == (512, 384)
inside_changed = outside_changed = masked_pixels = 0
cutout = Image.new("RGBA", result.size, (0, 0, 0, 0))
source_px, mask_px, result_px, out_px = (
    source.load(), mask.load(), result.load(), cutout.load()
)
for y in range(384):
    for x in range(512):
        selected = mask_px[x, y] == (255, 255, 255)
        changed = source_px[x, y] != result_px[x, y]
        if selected:
            masked_pixels += 1
            inside_changed += int(changed)
            outer_left = min(1.0, x / 20.0)
            outer_bottom = min(1.0, (383 - y) / 28.0)
            outer_top = min(1.0, y / 20.0) if y < 192 else 1.0
            r, g, b, a = result_px[x, y]
            out_px[x, y] = (r, g, b, round(a * min(outer_left, outer_bottom, outer_top)))
        else:
            outside_changed += int(changed)
assert inside_changed > 0, "masked area was unchanged"
assert outside_changed == 0, "PixelLab changed protected context"
cutout.save(CUTOUT)

print(f"masked_pixels={masked_pixels} inside_changed={inside_changed} outside_changed={outside_changed}")
print(f"result_sha256={sha256(RESULT.read_bytes()).hexdigest().upper()}")
print(f"cutout_sha256={sha256(CUTOUT.read_bytes()).hexdigest().upper()}")
