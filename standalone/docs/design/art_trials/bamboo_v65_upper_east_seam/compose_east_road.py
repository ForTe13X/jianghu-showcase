"""Audit the V65 east-road PixelLab repair and isolate only its masked terrain pixels."""

import json
from pathlib import Path

from PIL import Image


HERE = Path(__file__).resolve().parent
SOURCE = HERE / "upper_east_input_512x360.png"
MASK = HERE / "east_road_mask_512x360.png"
RESULT = HERE / "pixellab_east_road_result_512x360.png"
OVERLAY = HERE / "east_road_overlay_512x360.png"
REPORT = HERE / "east_road_comparison.json"


def main() -> None:
    source = Image.open(SOURCE).convert("RGBA")
    result = Image.open(RESULT).convert("RGBA")
    mask = Image.open(MASK).convert("L")
    if source.size != (512, 360) or result.size != source.size or mask.size != source.size:
        raise ValueError("Source, result, and mask must all be 512x360")
    source_pixels, result_pixels, mask_pixels = source.load(), result.load(), mask.load()
    overlay = Image.new("RGBA", source.size, (0, 0, 0, 0))
    overlay_pixels = overlay.load()
    inside = outside = inside_changed = outside_changed = transparent = 0
    for y in range(360):
        for x in range(512):
            current = result_pixels[x, y]
            transparent += current[3] != 255
            if mask_pixels[x, y]:
                inside += 1
                inside_changed += current != source_pixels[x, y]
                if current[3] == 255:
                    overlay_pixels[x, y] = current
            else:
                outside += 1
                outside_changed += current != source_pixels[x, y]
    report = {
        "masked_pixels": inside,
        "unmasked_pixels": outside,
        "changed_inside_mask": inside_changed,
        "changed_outside_mask": outside_changed,
        "transparent_result_pixels": transparent,
        "outside_mask_identical": outside_changed == 0,
        "result_opaque": transparent == 0,
        "overlay_world_top_left": [960, 320],
        "status": "candidate only; inspect at game scale and through ordinary movement",
    }
    REPORT.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(report))
    if transparent:
        raise SystemExit("Transparent result cannot be an opaque terrain overlay")
    overlay.save(OVERLAY)


if __name__ == "__main__":
    main()

