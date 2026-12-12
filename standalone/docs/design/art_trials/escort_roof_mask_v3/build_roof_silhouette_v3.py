"""Create an opt-in source-coordinate mask for the two rear background bands.

This never edits the approved courtyard image or V2 matte. Godot native views
decide whether the candidate silhouette is visually usable.
"""

import json
from pathlib import Path
from PIL import Image, ImageDraw


HERE = Path(__file__).resolve().parent
OLDER = HERE.parent / "escort_roof_mask_v2" / "ESCORT_NORTH_ROOF_MATTE_V2.png"
OUTPUT = HERE / "ESCORT_NORTH_ROOF_MATTE_V3_TRIAL.png"


def main() -> None:
    inherited = Image.open(OLDER).convert("RGB")
    assert inherited.size == (688, 384)
    candidate = inherited.copy()
    draw = ImageDraw.Draw(candidate)
    # Both regions are behind the high roof and above the rear wing roofs in
    # the approved 688x384 source. The stepped lower edge keeps the opening
    # off the long rear-roof tile rows; native capture is still the art gate.
    left = [(125, 0), (224, 0), (224, 55), (216, 59), (205, 62), (133, 62), (125, 57)]
    right = [(452, 0), (567, 0), (567, 57), (559, 61), (452, 61)]
    draw.polygon(left, fill=(255, 255, 255))
    draw.polygon(right, fill=(255, 255, 255))
    before = inherited.load()
    after = candidate.load()
    added = 0
    removed = 0
    for y in range(384):
        for x in range(688):
            assert after[x, y] in ((0, 0, 0), (255, 255, 255))
            if before[x, y] == (0, 0, 0) and after[x, y] == (255, 255, 255):
                added += 1
            if before[x, y] == (255, 255, 255) and after[x, y] == (0, 0, 0):
                removed += 1
    assert removed == 0
    candidate.save(OUTPUT)
    receipt = {"inherits": str(OLDER), "size": [688, 384],
               "opened_black_pixels": added, "closed_white_pixels": removed,
               "regions": {"left": left, "right": right},
               "approved_source_modified": False}
    (HERE / "roof_silhouette_v3_receipt.json").write_text(
        json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    main()
