"""Record exact aligned Godot pixels touched by the opt-in roof silhouette."""

import hashlib
import json
from pathlib import Path
from PIL import Image, ImageChops


HERE = Path(__file__).resolve().parent
SOURCE = HERE.parents[3] / "labs/skeleton_lab/assets/encounter_tiles/escort_yard_wilderness_688x384.png"
ROOF_BOXES = {
    "high roof interior": (542, 334, 736, 393),
    "left wing roof": (219, 454, 401, 517),
    "right wing roof": (877, 454, 1061, 517),
}


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest().upper()


def count_changed(image: Image.Image) -> int:
    return sum(pixel != (0, 0, 0) for pixel in image.getdata())


def main() -> None:
    views = {}
    for view in ("north", "full", "gate"):
        road = Image.open(HERE / f"escort_v3_road_{view}.png").convert("RGB")
        composite = Image.open(HERE / f"escort_v3_composite_{view}.png").convert("RGB")
        assert road.size == composite.size == (1280, 720)
        diff = ImageChops.difference(road, composite)
        views[view] = {"changed_pixels": count_changed(diff),
                       "composite_sha256": sha(HERE / f"escort_v3_composite_{view}.png")}
        if view == "north":
            views[view]["protected_roof_boxes"] = {
                name: count_changed(diff.crop(box)) for name, box in ROOF_BOXES.items()
            }
    receipt = {"approved_source_sha256": sha(SOURCE),
               "v2_mask_sha256": sha(HERE.parent / "escort_roof_mask_v2/ESCORT_NORTH_ROOF_MATTE_V2.png"),
               "v3_mask_sha256": sha(HERE / "ESCORT_NORTH_ROOF_MATTE_V3_TRIAL.png"),
               "views": views}
    output = HERE / "native_v3_composite_pixel_receipt.json"
    output.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    main()
