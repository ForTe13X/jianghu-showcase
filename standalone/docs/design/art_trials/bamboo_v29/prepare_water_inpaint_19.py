"""Prepare a bounded PixelLab repair of Study 18's isolated water bank.

This script makes review inputs. The 640x360 route pixels remain outside the
mask; PixelLab owns all creative terrain pixels in the selected east clearing.
"""

from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent
source = Image.open(ROOT / "terrain_route_study_18.png").convert("RGBA")
crop_origin = (384, 64)
crop = source.crop((384, 64, 640, 320))
mask = Image.new("RGB", crop.size, "black")
ImageDraw.Draw(mask).rectangle((60, 34, 214, 205), fill="white")
crop.save(ROOT / "water_inpaint_input_19.png")
mask.save(ROOT / "water_inpaint_mask_19.png")
print("crop", crop.size, "origin", crop_origin, "masked rectangle", (60, 34, 214, 205))
