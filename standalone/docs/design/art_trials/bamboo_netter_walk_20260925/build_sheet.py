"""Pack the reviewed PixelLab netter idle and four walks at native pixels.

Rows match the Qinghe actor convention: down, left, right, up. Column zero is
idle; columns one through six are the six walk frames. Per-row 32px crops keep
the net and feet inside the existing encounter actor box without resizing.
"""

from pathlib import Path
from PIL import Image

HERE = Path(__file__).resolve().parent
DIRECTIONS = ("south", "west", "east", "north")
sheet = Image.new("RGBA", (7 * 32, 4 * 48), (0, 0, 0, 0))
for row, direction in enumerate(DIRECTIONS):
    frames = [Image.open(HERE / f"{direction}_idle.png").convert("RGBA")]
    frames.extend(Image.open(HERE / f"{direction}_{i}.png").convert("RGBA") for i in range(6))
    assert all(frame.size == (48, 48) for frame in frames)
    bounds = [frame.getbbox() for frame in frames]
    min_x = min(box[0] for box in bounds)
    max_x = max(box[2] for box in bounds)
    assert max_x - min_x <= 32, (direction, bounds)
    left = (min_x + max_x - 32) // 2
    left = max(min_x - 1, min(left, max_x - 32))
    for column, frame in enumerate(frames):
        assert frame.crop((0, 0, left, 48)).getbbox() is None
        assert frame.crop((left + 32, 0, 48, 48)).getbbox() is None
        sheet.alpha_composite(frame.crop((left, 0, left + 32, 48)), (column * 32, row * 48))
    print(direction, "source union", (min_x, max_x), "crop x", left)
sheet.save(HERE / "netter_walk_sheet_224x192.png")
