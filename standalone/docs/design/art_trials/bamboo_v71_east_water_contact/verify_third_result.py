"""Verify the three bounded PixelLab edits and build the final runtime layer."""

import hashlib
import json
from pathlib import Path

import numpy as np
from PIL import Image


HERE = Path(__file__).resolve().parent


def rgba(name: str) -> np.ndarray:
    return np.asarray(Image.open(HERE / name).convert("RGBA"))


def mask(name: str) -> np.ndarray:
    pixels = np.asarray(Image.open(HERE / name).convert("RGB"))
    if not np.all((pixels == 0) | (pixels == 255)) or not np.all(pixels[:, :, 0] == pixels[:, :, 1]) or not np.all(pixels[:, :, 1] == pixels[:, :, 2]):
        raise ValueError("mask must be binary grayscale")
    return pixels[:, :, 0] == 255


def changes(a: np.ndarray, b: np.ndarray, selected: np.ndarray) -> int:
    return int(np.count_nonzero(np.any(a[selected] != b[selected], axis=1)))


def sha(name: str) -> str:
    return hashlib.sha256((HERE / name).read_bytes()).hexdigest()


def main() -> None:
    original = rgba("water_context_256.png")
    second = rgba("pixellab_water_result2_256.png")
    third = rgba("pixellab_water_result3_256.png")
    m1 = mask("water_repair_mask_256.png")
    m2 = mask("water_repair_mask2_256.png")
    m3 = mask("water_repair_mask3_256.png")
    if third.shape != original.shape:
        raise ValueError("result dimensions differ from source")
    outside_third = changes(second, third, ~m3)
    union = m1 | m2 | m3
    outside_union = changes(original, third, ~union)
    if outside_third or outside_union:
        raise ValueError(f"outside changes third={outside_third}, union={outside_union}")
    output = third.copy()
    output[:, :, 3] = union.astype(np.uint8) * 255
    Image.fromarray(output, "RGBA").save(HERE / "water_repair_overlay3_256.png")
    report = {
        "pixellab_jobs": ["ca0fe0e8-4b9a-4ccc-b407-757a0f6cadc7", "693a9e83-dd2f-4ba0-99db-8492d726a1f8", "6d1ac63e-fb8b-44ba-be50-cdc68a1c72aa"],
        "source_sha256": sha("water_context_256.png"),
        "third_result_sha256": sha("pixellab_water_result3_256.png"),
        "final_overlay_sha256": sha("water_repair_overlay3_256.png"),
        "changed_outside_third_mask": outside_third,
        "changed_outside_union_mask": outside_union,
        "union_mask_pixels": int(np.count_nonzero(union)),
        "changed_inside_union": changes(original, third, union),
        "world_top_left": [1152, 580],
        "status": "pixel check only; runtime visual acceptance still required",
    }
    (HERE / "pixel_report_final3.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(report))


if __name__ == "__main__":
    main()
