"""Compare aligned V2 and opt-in V3 Godot Movie Maker frames."""

import json
from pathlib import Path
from PIL import Image, ImageChops


HERE = Path(__file__).resolve().parent
OLDER = HERE.parent / "escort_roof_mask_v2"


def main() -> None:
    receipt = {}
    for view in ("full", "north", "gate", "west", "east"):
        before = Image.open(OLDER / f"escort_whole_v2_{view}.png").convert("RGB")
        after = Image.open(HERE / f"escort_v3_road_{view}.png").convert("RGB")
        assert before.size == after.size == (1280, 720)
        changed = ImageChops.difference(before, after)
        changed_pixels = sum(1 for pixel in changed.getdata() if pixel != (0, 0, 0))
        receipt[view] = {
            "size": list(before.size),
            "changed_pixels": changed_pixels,
            "changed_fraction": round(changed_pixels / (before.width * before.height), 6),
            "identical": changed_pixels == 0,
        }
    output = HERE / "native_v3_road_pixel_receipt.json"
    output.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    main()
