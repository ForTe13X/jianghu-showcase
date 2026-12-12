"""Mask the next scree shoulder segment below the lantern contact."""

from math import cos, sin
from pathlib import Path

from PIL import Image


ROOT = Path(__file__).resolve().parent
mask = Image.new("RGB", (256, 256), "black")
pixels = mask.load()
for x in range(256):
    top = 54 + 8 * sin(x * 0.035) + 4 * cos(x * 0.095)
    for y in range(256):
        if y >= top:
            pixels[x, y] = (255, 255, 255)
mask.save(ROOT / "cliff_south_right_mask_v28.png")
