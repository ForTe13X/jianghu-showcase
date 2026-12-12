"""Deterministic sizing only; the creative painting remains the ImageGen source."""

from pathlib import Path
from PIL import Image


HERE = Path(__file__).resolve().parent
ASSETS = (
    ("imagegen_landscape_west_understory_source_v4.png", "escort_landscape_2048x1152_v1.png", (2048, 1152)),
    ("imagegen_road_soil_source_v1.png", "escort_road_soil_256_v1.png", (256, 256)),
)


for source_name, target_name, size in ASSETS:
    with Image.open(HERE / source_name) as source:
        output = source.convert("RGB").resize(size, Image.Resampling.NEAREST)
        output.save(HERE / target_name, optimize=True)
        print(f"{source_name} {source.size} -> {target_name} {output.size}")
