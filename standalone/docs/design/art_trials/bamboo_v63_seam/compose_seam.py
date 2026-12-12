"""Measure PixelLab's masked repair and make a candidate terrain-only overlay."""

import json
from pathlib import Path

from PIL import Image


HERE = Path(__file__).resolve().parent
SOURCE = HERE / "seam_input_512x360.png"
MASK = HERE / "seam_mask_512x360.png"
RESULT = HERE / "pixellab_seam_result_512x360.png"
OVERLAY = HERE / "seam_overlay_512x360.png"
REPORT = HERE / "seam_comparison.json"


def main() -> None:
    source = Image.open(SOURCE).convert("RGBA")
    result = Image.open(RESULT).convert("RGBA")
    mask = Image.open(MASK).convert("L")
    if source.size != (512, 360) or result.size != source.size or mask.size != source.size:
        raise ValueError("PixelLab result, source, and mask must all be 512x360")
    source_pixels = source.load()
    result_pixels = result.load()
    mask_pixels = mask.load()
    inside_changed = outside_changed = inside_count = outside_count = 0
    transparent_result_pixels = 0
    overlay = Image.new("RGBA", source.size, (0, 0, 0, 0))
    overlay_pixels = overlay.load()
    for y in range(360):
        for x in range(512):
            if mask_pixels[x, y] > 0:
                inside_count += 1
                inside_changed += source_pixels[x, y] != result_pixels[x, y]
                if result_pixels[x, y][3] == 255:
                    overlay_pixels[x, y] = result_pixels[x, y][:3] + (255,)
            else:
                outside_count += 1
                outside_changed += source_pixels[x, y] != result_pixels[x, y]
            transparent_result_pixels += result_pixels[x, y][3] != 255
    report = {
        "source": SOURCE.name,
        "mask": MASK.name,
        "result": RESULT.name,
        "overlay": OVERLAY.name,
        "masked_pixels": inside_count,
        "unmasked_pixels": outside_count,
        "changed_inside_mask": inside_changed,
        "changed_outside_mask": outside_changed,
        "outside_mask_identical": outside_changed == 0,
        "transparent_result_pixels": transparent_result_pixels,
        "result_opaque": transparent_result_pixels == 0,
        "overlay_world_top_left": [518, 320],
        "status": "candidate only; visual and gameplay review required",
    }
    REPORT.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(report))
    if transparent_result_pixels:
        raise SystemExit("Result has transparency and cannot be used as an opaque terrain overlay")
    overlay.save(OVERLAY)


if __name__ == "__main__":
    main()
