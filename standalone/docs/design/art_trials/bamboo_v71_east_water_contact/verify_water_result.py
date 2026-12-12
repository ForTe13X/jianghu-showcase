"""Verify the bounded PixelLab repair and build a transparent runtime layer."""

import hashlib
import json
from pathlib import Path

import numpy as np
from PIL import Image


HERE = Path(__file__).resolve().parent
SOURCE = HERE / "water_context_256.png"
MASK = HERE / "water_repair_mask_256.png"
RESULT = HERE / "pixellab_water_result_256.png"
OVERLAY = HERE / "water_repair_overlay_256.png"


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> None:
    source = np.asarray(Image.open(SOURCE).convert("RGBA"))
    result = np.asarray(Image.open(RESULT).convert("RGBA"))
    mask_image = np.asarray(Image.open(MASK).convert("RGB"))
    if source.shape != (256, 256, 4) or result.shape != source.shape:
        raise ValueError("unexpected PixelLab result size")
    if not np.all((mask_image == 0) | (mask_image == 255)):
        raise ValueError("mask must be binary")
    mask = mask_image[:, :, 0] == 255
    if not np.all(mask_image[:, :, 0] == mask_image[:, :, 1]) or not np.all(mask_image[:, :, 1] == mask_image[:, :, 2]):
        raise ValueError("mask RGB channels differ")
    outside_changes = int(np.count_nonzero(np.any(source[~mask] != result[~mask], axis=1)))
    inside_changes = int(np.count_nonzero(np.any(source[mask] != result[mask], axis=1)))
    if outside_changes:
        raise ValueError(f"PixelLab changed {outside_changes} pixels outside the mask")
    overlay = result.copy()
    overlay[:, :, 3] = mask.astype(np.uint8) * 255
    Image.fromarray(overlay, "RGBA").save(OVERLAY)
    report = {
        "source_sha256": sha256(SOURCE),
        "mask_sha256": sha256(MASK),
        "result_sha256": sha256(RESULT),
        "overlay_sha256": sha256(OVERLAY),
        "mask_pixels": int(np.count_nonzero(mask)),
        "changed_inside_mask": inside_changes,
        "changed_outside_mask": outside_changes,
        "world_top_left": [1152, 580],
        "status": "pixel check only; runtime visual acceptance still required",
    }
    (HERE / "pixel_report.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(report))


if __name__ == "__main__":
    main()
