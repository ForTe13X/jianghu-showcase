"""Compare the trial south-edge fade with aligned native V3 captures."""

import hashlib
import json
from pathlib import Path
from PIL import Image, ImageChops


HERE = Path(__file__).resolve().parent
BASELINE = {"north": "composite", "full": "composite", "gate": "composite",
            "west": "composite", "east": "road"}
ROOF_BOXES = {
    "high roof interior": (542, 334, 736, 393),
    "left wing roof": (219, 454, 401, 517),
    "right wing roof": (877, 454, 1061, 517),
}


def changed(image: Image.Image) -> int:
    return sum(pixel != (0, 0, 0) for pixel in image.getdata())


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest().upper()


def main() -> None:
    views = {}
    for view, base_kind in BASELINE.items():
        base = Image.open(HERE / f"escort_v3_{base_kind}_{view}.png").convert("RGB")
        final_path = HERE / f"escort_v3_gate_blend_{view}.png"
        final = Image.open(final_path).convert("RGB")
        assert base.size == final.size == (1280, 720)
        diff = ImageChops.difference(base, final)
        views[view] = {"baseline": base_kind, "changed_pixels": changed(diff),
                       "sha256": sha(final_path)}
        if view == "north":
            views[view]["protected_roof_boxes"] = {
                name: changed(diff.crop(box)) for name, box in ROOF_BOXES.items()
            }
    output = HERE / "native_v3_gate_blend_pixel_receipt.json"
    output.write_text(json.dumps(views, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(views, indent=2))


if __name__ == "__main__":
    main()
