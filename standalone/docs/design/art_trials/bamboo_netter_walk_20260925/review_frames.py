"""Native-grid review of the four PixelLab netter walks."""

from pathlib import Path
from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
DIRECTIONS = ("south", "west", "east", "north")
sheet = Image.new("RGBA", (6 * 96, 4 * 96), (20, 26, 24, 255))
draw = ImageDraw.Draw(sheet)
for row, direction in enumerate(DIRECTIONS):
    bounds = []
    for column in range(6):
        frame = Image.open(HERE / f"{direction}_{column}.png").convert("RGBA")
        assert frame.size == (48, 48)
        bounds.append(frame.getbbox())
        sheet.alpha_composite(frame.resize((96, 96), Image.Resampling.NEAREST), (column * 96, row * 96))
        draw.text((column * 96 + 2, row * 96 + 2), f"{direction} {column}", fill="#fff4d5")
    print(direction, "bounds", bounds)
sheet.convert("RGB").save(HERE / "netter_walk_contact.png")
