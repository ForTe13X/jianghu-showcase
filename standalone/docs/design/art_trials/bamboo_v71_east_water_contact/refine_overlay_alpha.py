"""Keep generated shoreline pixels while retaining the live moss underneath.

PixelLab's bounded output closes the pond correctly, but its replacement moss
has lower texture variation than the live map. Both-moss pixels therefore use
the original map, while changed water/bank pixels use the generated terrain.
"""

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
    original = np.asarray(Image.open(HERE / "water_context_256.png").convert("RGBA"))
    result = np.asarray(Image.open(HERE / "pixellab_water_result3_256.png").convert("RGBA"))
    masks = [np.asarray(Image.open(HERE / name).convert("L")) == 255 for name in (
        "water_repair_mask_256.png", "water_repair_mask2_256.png", "water_repair_mask3_256.png")]
    union = masks[0] | masks[1] | masks[2]
    both_moss = moss(original) & moss(result)
    keep_generated = union & ~both_moss

    # Eight native pixels of alpha falloff at the outside of the combined
    # mask; keep the nearest-neighbor source pixels and preserve alpha zero
    # everywhere outside the authorized union.
    surviving = Image.fromarray((union.astype(np.uint8) * 255), "L")
    distance = np.zeros((256, 256), dtype=np.uint8)
    for step in range(1, 9):
        distance[np.asarray(surviving) > 0] = step
        surviving = surviving.filter(ImageFilter.MinFilter(3))
    alpha = np.minimum(distance.astype(np.uint16) * 32, 255).astype(np.uint8)
    alpha[~keep_generated] = 0

    overlay = result.copy()
    overlay[:, :, 3] = alpha
    Image.fromarray(overlay, "RGBA").save(HERE / "water_repair_overlay_final_256.png")
    report = {
        "authorized_union_pixels": int(np.count_nonzero(union)),
        "both_moss_pixels_revealing_live_ground": int(np.count_nonzero(union & both_moss)),
        "visible_generated_pixels": int(np.count_nonzero(alpha)),
        "nonzero_alpha_outside_union": int(np.count_nonzero(alpha[~union])),
        "max_alpha": int(alpha.max()),
    }
    (HERE / "alpha_refinement_report.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(report))


if __name__ == "__main__":
    main()
