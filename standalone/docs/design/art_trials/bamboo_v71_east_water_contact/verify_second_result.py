"""Verify both bounded inpaints and compose their final transparent layer."""

import hashlib
import json
from pathlib import Path

import numpy as np
from PIL import Image


HERE = Path(__file__).resolve().parent


def rgba(name: str) -> np.ndarray:
    return np.asarray(Image.open(HERE / name).convert("RGBA"))


def binary_mask(name: str) -> np.ndarray:
    pixels = np.asarray(Image.open(HERE / name).convert("RGB"))
    if not np.all((pixels == 0) | (pixels == 255)) or not np.all(pixels[:, :, 0] == pixels[:, :, 1]) or not np.all(pixels[:, :, 1] == pixels[:, :, 2]):
        raise ValueError("mask is not binary grayscale")
    return pixels[:, :, 0] == 255


def sha(name: str) -> str:
    return hashlib.sha256((HERE / name).read_bytes()).hexdigest()


def changed(a: np.ndarray, b: np.ndarray, selected: np.ndarray) -> int:
    return int(np.count_nonzero(np.any(a[selected] != b[selected], axis=1)))


def main() -> None:
    original = rgba("water_context_256.png")
    first = rgba("pixellab_water_result_256.png")
    second = rgba("pixellab_water_result2_256.png")
    mask1 = binary_mask("water_repair_mask_256.png")
    mask2 = binary_mask("water_repair_mask2_256.png")
    if first.shape != original.shape or second.shape != original.shape:
        raise ValueError("result dimensions differ from source")
    outside_second = changed(first, second, ~mask2)
    outside_union = changed(original, second, ~(mask1 | mask2))
    if outside_second or outside_union:
        raise ValueError(f"outside mask changes: second={outside_second}, union={outside_union}")
    output = second.copy()
    output[:, :, 3] = (mask1 | mask2).astype(np.uint8) * 255
    Image.fromarray(output, "RGBA").save(HERE / "water_repair_overlay2_256.png")
    report = {
        "pixellab_jobs": ["ca0fe0e8-4b9a-4ccc-b407-757a0f6cadc7", "693a9e83-dd2f-4ba0-99db-8492d726a1f8"],
        "source_sha256": sha("water_context_256.png"),
        "first_result_sha256": sha("pixellab_water_result_256.png"),
        "second_result_sha256": sha("pixellab_water_result2_256.png"),
        "final_overlay_sha256": sha("water_repair_overlay2_256.png"),
        "changed_outside_second_mask": outside_second,
        "changed_outside_union_mask": outside_union,
        "union_mask_pixels": int(np.count_nonzero(mask1 | mask2)),
        "changed_inside_union": changed(original, second, mask1 | mask2),
        "world_top_left": [1152, 580],
        "status": "pixel check only; runtime visual acceptance still required",
    }
    (HERE / "pixel_report_final.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(report))


if __name__ == "__main__":
    main()
