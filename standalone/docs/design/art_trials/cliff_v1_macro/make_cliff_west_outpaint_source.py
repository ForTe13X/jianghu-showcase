"""Prepare a bounded PixelLab west-ravine outpaint with unchanged native context."""

from pathlib import Path
from PIL import Image

HERE = Path(__file__).resolve().parent
MASTER = HERE.parents[3] / "labs/skeleton_lab/assets/encounter_tiles/stone_cliff_wilderness_688x384.png"

master = Image.open(MASTER).convert("RGBA")
assert master.size == (688, 384)
canvas = Image.new("RGBA", (512, 384), (29, 42, 54, 255))
canvas.paste(master.crop((0, 0, 288, 384)), (224, 0))
mask = Image.new("RGB", canvas.size, (0, 0, 0))
mask.paste((255, 255, 255), (0, 0, 224, 384))
canvas.save(HERE / "cliff_west_outpaint_source_v4.png", optimize=True)
mask.save(HERE / "cliff_west_outpaint_mask_v4.png", optimize=True)
print(MASTER)
