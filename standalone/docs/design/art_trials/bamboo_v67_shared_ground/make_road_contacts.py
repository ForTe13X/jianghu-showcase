"""Keep only road pixels from accepted local PixelLab seam repairs."""

import json
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter


HERE = Path(__file__).resolve().parent
TRIALS = HERE.parent
CONTACTS = [
    ("west", TRIALS / "bamboo_v63_seam" / "seam_overlay_512x360.png", [518, 320]),
    ("south", TRIALS / "bamboo_v64_south_seam" / "south_overlay_512x360.png", [530, 570]),
    ("east", TRIALS / "bamboo_v65_upper_east_seam" / "east_road_overlay_512x360.png", [960, 320]),
]


def main() -> None:
    report = []
    for name, path, world in CONTACTS:
        source = Image.open(path).convert("RGBA")
        rgba = np.asarray(source).astype(np.int16)
        r, g, b, a = [rgba[:, :, i] for i in range(4)]
        road = (r > g + 8) & (r > b + 20) & (r > 72) & (a > 0)
        mask = Image.fromarray((road.astype(np.uint8) * 255), "L")
        mask = mask.filter(ImageFilter.MaxFilter(7)).filter(ImageFilter.GaussianBlur(1.1))
        alpha = np.minimum(np.asarray(mask).astype(np.int16), a).astype(np.uint8)
        output = source.copy()
        output.putalpha(Image.fromarray(alpha, "L"))
        output_path = HERE / f"{name}_road_contact_only_512x360.png"
        output.save(output_path)
        report.append({"name": name, "source": path.name, "output": output_path.name,
                       "world_top_left": world, "nonzero_alpha_pixels": int(np.count_nonzero(alpha))})
    (HERE / "road_contact_report.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(report))


if __name__ == "__main__":
    main()
