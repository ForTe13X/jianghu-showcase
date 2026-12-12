"""Prepare a bounded seam repair between the two contextual scree sections."""

from math import cos, sin
from pathlib import Path

from PIL import Image


ROOT = Path(__file__).resolve().parent
pair = Image.open(ROOT / "cliff_south_pair_raw_v28.png").convert("RGBA")
pair.crop((128, 0, 384, 256)).save(ROOT / "cliff_south_seam_context_v29.png")

mask = Image.new("RGB", (256, 256), "black")
pixels = mask.load()
for y in range(256):
    half_width = 31 + 5 * sin(y * 0.065) + 3 * cos(y * 0.13)
    for x in range(256):
        if y >= 58 and abs(x - 128) <= half_width:
            pixels[x, y] = (255, 255, 255)
mask.save(ROOT / "cliff_south_seam_mask_v29.png")
