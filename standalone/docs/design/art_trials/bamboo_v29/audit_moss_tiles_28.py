"""Native-scale repeat and edge review of PixelLab moss tile trial 28.

Comparison art only; no runtime texture is written.
"""

from pathlib import Path
import random

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
TILES = HERE / "moss_tiles_28"
tiles = [next(TILES.glob(f"*_{i}.png")) for i in range(16)]
images = [Image.open(path).convert("RGB") for path in tiles]
assert all(image.size == (64, 64) for image in images)

contact = Image.new("RGB", (512, 512), "#171717")
draw = ImageDraw.Draw(contact)
for index, tile in enumerate(images):
    x = (index % 4) * 128
    y = (index // 4) * 128
    contact.paste(tile.resize((128, 128), Image.Resampling.NEAREST), (x, y))
    draw.text((x + 3, y + 3), str(index), fill="#fff5d7")
contact.save(HERE / "moss_tiles_contact_28.png")

randomizer = random.Random(260928)
repeated = Image.new("RGB", (640, 384))
for row in range(6):
    for col in range(10):
        tile = images[randomizer.randrange(len(images))]
        repeated.paste(tile, (col * 64, row * 64))
repeated.crop((0, 0, 640, 360)).save(HERE / "moss_tiles_repeat_28.png")

# Edge mismatch is diagnostic, not a substitute for visual approval.
horizontal = []
vertical = []
for a in images:
    for b in images:
        horizontal.append(sum(abs(a.getpixel((63, y))[c] - b.getpixel((0, y))[c])
                              for y in range(64) for c in range(3)) / (64 * 3))
        vertical.append(sum(abs(a.getpixel((x, 63))[c] - b.getpixel((x, 0))[c])
                            for x in range(64) for c in range(3)) / (64 * 3))
print("mean per-channel border difference, horizontal", round(sum(horizontal) / len(horizontal), 2),
      "vertical", round(sum(vertical) / len(vertical), 2))
