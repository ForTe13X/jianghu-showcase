"""Build the binary PixelLab edit mask for the 256px Temple stair contact.

The source crop covers world [896,680]..[1152,936]. White is the requested
replacement area; the approved stair/courtyard above it remains black.
"""

from math import cos, exp, pi, sin
from pathlib import Path

from PIL import Image


HERE = Path(__file__).resolve().parent
SIZE = 256
mask = Image.new("RGB", (SIZE, SIZE), "black")
pixels = mask.load()
changed = 0
for x in range(SIZE):
    envelope = max(0.0, sin(pi * (x - 16) / 224.0)) if 16 <= x <= 240 else 0.0
    if envelope <= 0:
        continue
    top = round(81 + 2.5 * sin(x * 0.17))
    central_road = exp(-((x - 128) / 53.0) ** 2)
    bottom = round(top + envelope * (22 + 35 * central_road + 3 * cos(x * 0.11)))
    for y in range(top, min(SIZE, bottom + 1)):
        pixels[x, y] = (255, 255, 255)
        changed += 1

output = HERE / "stair_contact_mask_256.png"
mask.save(output)
print(f"mask={output.name} white_pixels={changed} total_pixels={SIZE * SIZE}")
