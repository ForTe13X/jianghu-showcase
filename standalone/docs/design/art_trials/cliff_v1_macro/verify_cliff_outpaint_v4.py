"""Check PixelLab outpaint dimensions and pixel preservation outside its mask."""

from hashlib import sha256
from pathlib import Path
from PIL import Image, ImageChops

HERE = Path(__file__).resolve().parent
source_path = HERE / "cliff_west_outpaint_source_v4.png"
result_path = HERE / "cliff_west_outpaint_v4.png"
source = Image.open(source_path).convert("RGBA")
result = Image.open(result_path).convert("RGBA")
assert source.size == result.size == (512, 384), (source.size, result.size)

outside = ImageChops.difference(source.crop((224, 0, 512, 384)),
                                result.crop((224, 0, 512, 384)))
inside = ImageChops.difference(source.crop((0, 0, 224, 384)),
                               result.crop((0, 0, 224, 384)))
outside_count = sum(1 for pixel in outside.getdata() if any(pixel))
inside_count = sum(1 for pixel in inside.getdata() if any(pixel))
print(f"outside_changed={outside_count} inside_changed={inside_count} ")
print(f"sha256={sha256(result_path.read_bytes()).hexdigest().upper()}")
assert outside_count == 0, "PixelLab changed preserved context"
assert inside_count > 0, "PixelLab did not fill the requested strip"
