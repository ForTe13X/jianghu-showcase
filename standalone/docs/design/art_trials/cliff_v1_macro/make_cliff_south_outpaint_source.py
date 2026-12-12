"""Prepare native-scale lower stair/ledge context for bounded PixelLab outpaint."""

from pathlib import Path
from PIL import Image

HERE = Path(__file__).resolve().parent
MASTER = HERE.parents[3] / "labs/skeleton_lab/assets/encounter_tiles/stone_cliff_wilderness_688x384.png"

master = Image.open(MASTER).convert("RGBA")
assert master.size == (688, 384)
canvas = Image.new("RGBA", (512, 384), (28, 41, 53, 255))
canvas.paste(master.crop((176, 192, 688, 384)), (0, 0))
mask = Image.new("RGB", canvas.size, (0, 0, 0))
mask.paste((255, 255, 255), (0, 192, 512, 384))
canvas.save(HERE / "cliff_south_outpaint_source_v7.png", optimize=True)
mask.save(HERE / "cliff_south_outpaint_mask_v7.png", optimize=True)
print(MASTER)
