"""Check PixelLab lower-shelf extension preserves the approved source half."""

from hashlib import sha256
from pathlib import Path
from PIL import Image, ImageChops

HERE = Path(__file__).resolve().parent
source_path = HERE / "cliff_south_outpaint_source_v7.png"
result_path = HERE / "cliff_south_outpaint_v7.png"
source = Image.open(source_path).convert("RGBA")
result = Image.open(result_path).convert("RGBA")
assert source.size == result.size == (512, 384), (source.size, result.size)
outside = ImageChops.difference(source.crop((0, 0, 512, 192)),
                                result.crop((0, 0, 512, 192)))
inside = ImageChops.difference(source.crop((0, 192, 512, 384)),
                               result.crop((0, 192, 512, 384)))
outside_count = sum(1 for pixel in outside.getdata() if any(pixel))
inside_count = sum(1 for pixel in inside.getdata() if any(pixel))
print(f"outside_changed={outside_count} inside_changed={inside_count}")
print(f"sha256={sha256(result_path.read_bytes()).hexdigest().upper()}")
assert outside_count == 0, "PixelLab changed approved context"
assert inside_count > 0, "PixelLab did not create lower shelf pixels"
