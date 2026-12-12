"""Separate PixelLab district road and water from its baked green floor."""

import json
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter


HERE = Path(__file__).resolve().parent
SOURCE_DIR = HERE.parent / "bamboo_v62_district_plane"
SOURCE = SOURCE_DIR / "pixellab_district_ground_688x384.png"
LABELS = SOURCE_DIR / "district_material_labels.png"


def dilate(mask: np.ndarray, pixels: int) -> np.ndarray:
    image = Image.fromarray((mask.astype(np.uint8) * 255), "L")
    return np.asarray(image.filter(ImageFilter.MaxFilter(pixels * 2 + 1))) > 0


def overlay(source: Image.Image, mask: np.ndarray, output: Path, feather: float) -> int:
    alpha = Image.fromarray((mask.astype(np.uint8) * 255), "L")
    if feather:
        alpha = alpha.filter(ImageFilter.GaussianBlur(feather))
    result = source.copy()
    result.putalpha(alpha)
    result.save(output)
    return int(np.count_nonzero(np.asarray(alpha)))


def main() -> None:
    source = Image.open(SOURCE).convert("RGBA")
    labels = np.asarray(Image.open(LABELS).convert("L"))
    rgb = np.asarray(source.convert("RGB")).astype(np.int16)
    red, green, blue = rgb[:, :, 0], rgb[:, :, 1], rgb[:, :, 2]
    road_prior = dilate(np.isin(labels, [5, 6]), 24)
    road_color = (red > green + 9) & (red > blue + 22) & (red > 72)
    road = dilate(road_color & road_prior, 4) & road_prior
    water_prior = dilate(labels == 4, 34)
    water_color = (blue > green + 5) & (blue > red + 14) & (blue > 82)
    water = dilate(water_color & water_prior, 17) & water_prior
    road &= ~water
    road_pixels = overlay(source, road, HERE / "district_road_only_688x384.png", 1.4)
    water_pixels = overlay(source, water, HERE / "district_water_only_688x384.png", 3.0)
    report = {
        "source": str(SOURCE.relative_to(HERE.parent.parent.parent.parent)).replace("\\", "/"),
        "labels": str(LABELS.relative_to(HERE.parent.parent.parent.parent)).replace("\\", "/"),
        "road_nonzero_alpha_pixels": road_pixels,
        "water_nonzero_alpha_pixels": water_pixels,
        "district_pixels": source.width * source.height,
        "remaining_opaque_district_rectangle": False,
        "status": "candidate segmentation; inspect all road and water contacts in Godot",
    }
    (HERE / "material_overlay_report.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(report))


if __name__ == "__main__":
    main()
