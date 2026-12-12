"""Bound a single logical-pixel ground edit below the protected props."""

from math import cos, sin
from pathlib import Path

from PIL import Image


ROOT = Path(__file__).resolve().parent
mask = Image.new("RGB", (512, 360), "black")
pixels = mask.load()
for y in range(360):
    left = 14 + 5 * sin(y * 0.053)
    right = 498 + 5 * cos(y * 0.046)
    for x in range(512):
        top = 109 + 7 * sin(x * 0.037) + 4 * cos(x * 0.11)
        bottom = 283 + 5 * sin(x * 0.041)
        if left <= x <= right and top <= y <= bottom:
            pixels[x, y] = (255, 255, 255)
mask.save(ROOT / "cliff_lower_south_mask_v38.png")
