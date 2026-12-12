"""Use generated road/bank pixels and retain the live moss texture."""

import hashlib
import json
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter


HERE = Path(__file__).resolve().parent


def moss(rgb: np.ndarray) -> np.ndarray:
    r = rgb[:, :, 0].astype(np.int16)
    g = rgb[:, :, 1].astype(np.int16)
    b = rgb[:, :, 2].astype(np.int16)
    return (g >= r + 14) & (g >= b + 5) & (r < 90)


def main() -> None:
    original = np.asarray(Image.open(HERE / "road_context_256x128.png").convert("RGBA"))
    result = np.asarray(Image.open(HERE / "pixellab_road_result_256x128.png").convert("RGBA"))
    authorized = np.asarray(Image.open(HERE / "road_join_mask_256x128.png").convert("L")) == 255
    use_generated = authorized & ~(moss(original) & moss(result))
    surviving = Image.fromarray((authorized.astype(np.uint8) * 255), "L")
    distance = np.zeros((128, 256), dtype=np.uint8)
    for step in range(1, 9):
        distance[np.asarray(surviving) > 0] = step
        surviving = surviving.filter(ImageFilter.MinFilter(3))
    alpha = np.minimum(distance.astype(np.uint16) * 32, 255).astype(np.uint8)
    # A longer west-to-east fade lets the old weathered road retain its
    # character before the repaired junction reaches the warmer east road.
    x = np.arange(256, dtype=np.float32)[None, :]
    west_blend = np.clip((x - 34.0) / 80.0, 0.0, 1.0)
    alpha = np.rint(alpha.astype(np.float32) * west_blend).astype(np.uint8)
    alpha[~use_generated] = 0
    output = result.copy()
    output[:, :, 3] = alpha
    path = HERE / "road_join_overlay_final_256x128.png"
    Image.fromarray(output, "RGBA").save(path)
    report = {
        "source_job": "31001ad9-7277-430e-aa22-0093d4d5eaff",
        "visible_generated_pixels": int(np.count_nonzero(alpha)),
        "both_moss_pixels_revealing_live_ground": int(np.count_nonzero(authorized & ~use_generated)),
        "nonzero_alpha_outside_mask": int(np.count_nonzero(alpha[~authorized])),
        "output_sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
        "world_top_left": [1280, 480],
    }
    (HERE / "alpha_report.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(report))


if __name__ == "__main__":
    main()
