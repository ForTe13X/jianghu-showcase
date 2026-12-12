"""Verify the PixelLab mask contract and isolate the generated wall pixels.

Only generated mask pixels enter the game. The outer right/bottom sides fade
into the region void; the seam against the walkable ledge remains opaque.
"""

from hashlib import sha256
from pathlib import Path
from PIL import Image


ROOT = Path(__file__).resolve().parent
source_path = ROOT / "cliff_upper_wall_source_v11.png"
mask_path = ROOT / "cliff_upper_wall_mask_v11.png"
result_path = ROOT / "cliff_upper_wall_inpaint_v11.png"
cutout_path = ROOT / "cliff_upper_wall_cutout_v11.png"

source = Image.open(source_path).convert("RGBA")
result = Image.open(result_path).convert("RGBA")
mask = Image.open(mask_path).convert("L")
assert source.size == result.size == mask.size == (512, 384)

outside_changed = inside_changed = 0
cutout = Image.new("RGBA", result.size, (0, 0, 0, 0))
sp = source.load()
rp = result.load()
mp = mask.load()
cp = cutout.load()
for y in range(384):
    for x in range(512):
        inside = mp[x, y] > 0
        different = sp[x, y] != rp[x, y]
        if inside:
            inside_changed += int(different)
            right_fade = min(1.0, max(0.0, (511 - x) / 42.0))
            bottom_fade = min(1.0, max(0.0, (383 - y) / 42.0))
            alpha = round(255 * min(right_fade, bottom_fade))
            cp[x, y] = (*rp[x, y][:3], alpha)
        else:
            outside_changed += int(different)

cutout.save(cutout_path)
print(f"inside_changed={inside_changed} outside_changed={outside_changed}")
print(f"result_sha256={sha256(result_path.read_bytes()).hexdigest().upper()}")
print(f"cutout_sha256={sha256(cutout_path.read_bytes()).hexdigest().upper()}")
assert outside_changed == 0, "PixelLab changed unmasked source pixels"
assert inside_changed > 0, "PixelLab did not generate wall pixels"
