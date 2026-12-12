"""Check PixelLab's bounded road repair and prepare an isolated overlay."""

import hashlib
import json
from pathlib import Path

import numpy as np
from PIL import Image


HERE = Path(__file__).resolve().parent


def sha(name: str) -> str:
    return hashlib.sha256((HERE / name).read_bytes()).hexdigest()


def main() -> None:
    original = np.asarray(Image.open(HERE / "road_context_256x128.png").convert("RGBA"))
    result = np.asarray(Image.open(HERE / "pixellab_road_result_256x128.png").convert("RGBA"))
    mask_rgb = np.asarray(Image.open(HERE / "road_join_mask_256x128.png").convert("RGB"))
    if original.shape != (128, 256, 4) or result.shape != original.shape:
        raise ValueError("unexpected result dimensions")
    if not np.all((mask_rgb == 0) | (mask_rgb == 255)) or not np.all(mask_rgb[:, :, 0] == mask_rgb[:, :, 1]) or not np.all(mask_rgb[:, :, 1] == mask_rgb[:, :, 2]):
        raise ValueError("mask must be binary grayscale")
    mask = mask_rgb[:, :, 0] == 255
    outside = int(np.count_nonzero(np.any(original[~mask] != result[~mask], axis=1)))
    inside = int(np.count_nonzero(np.any(original[mask] != result[mask], axis=1)))
    if outside:
        raise ValueError(f"PixelLab changed {outside} pixels outside the mask")
    overlay = result.copy()
    overlay[:, :, 3] = mask.astype(np.uint8) * 255
    Image.fromarray(overlay, "RGBA").save(HERE / "road_join_overlay_raw_256x128.png")
    report = {
        "job_id": "31001ad9-7277-430e-aa22-0093d4d5eaff",
        "source_sha256": sha("road_context_256x128.png"),
        "result_sha256": sha("pixellab_road_result_256x128.png"),
        "overlay_sha256": sha("road_join_overlay_raw_256x128.png"),
        "mask_pixels": int(np.count_nonzero(mask)),
        "changed_inside_mask": inside,
        "changed_outside_mask": outside,
        "world_top_left": [1280, 480],
        "status": "source pixel check only; inspect runtime seam before acceptance",
    }
    (HERE / "pixel_report.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(report))


if __name__ == "__main__":
    main()
