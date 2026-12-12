"""Align native V88/V89 macro screenshots and mark changed pixels for review."""

from __future__ import annotations

import json
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw


HERE = Path(__file__).resolve().parent
BEFORE = HERE / "fixture_macro_v1.png"
AFTER = HERE / "ecology_macro_v1.png"
OUTPUT = HERE / "ecology_v88_v89_diff_v1.png"
RECEIPT = HERE / "ecology_v88_v89_diff_v1.json"
REGIONS = {
    "W1_world_bbox": (0, 30, 860, 570),
    "S1_world_bbox": (0, 515, 455, 1152),
    "S2_world_bbox": (375, 885, 965, 1152),
    "C1_protected_bbox": (650, 650, 875, 795),
    "east_reference_bbox": (1300, 0, 2048, 1152),
}


def screen_box(world_box: tuple[int, int, int, int]) -> tuple[int, int, int, int]:
    x0, y0, x1, y1 = world_box
    return (round(25.6 + 0.6*x0), round(14.4 + 0.6*y0),
            round(25.6 + 0.6*x1), round(14.4 + 0.6*y1))


def main() -> None:
    before = Image.open(BEFORE).convert("RGB")
    after = Image.open(AFTER).convert("RGB")
    if before.size != after.size or before.size != (1280, 720):
        raise ValueError("Expected aligned 1280x720 native Godot captures")
    difference = ImageChops.difference(before, after)
    changed = difference.convert("L").point(lambda value: 255 if value else 0)
    total = before.width * before.height
    count = sum(1 for px in changed.getdata() if px)
    region_counts = {}
    for name, world_box in REGIONS.items():
        box = screen_box(world_box)
        region = changed.crop(box)
        pixels = sum(1 for px in region.getdata() if px)
        region_counts[name] = {"changed_pixels": pixels, "total_pixels": region.width*region.height,
                               "percent": round(100*pixels/(region.width*region.height), 2),
                               "screen_bbox": list(box)}
    # Three equal, unscaled panels: native baseline, exact candidate, highlighted
    # RGB difference over a darkened baseline. Pixel art remains inspectable.
    header = 48
    sheet = Image.new("RGB", (1280*3, 720+header), "#091b1a")
    sheet.paste(before, (0, header))
    sheet.paste(after, (1280, header))
    dark = before.point(lambda value: int(value * 0.34))
    highlight = Image.new("RGB", before.size, "#55e9a8")
    dark.paste(highlight, (0, 0), changed)
    sheet.paste(dark, (2560, header))
    draw = ImageDraw.Draw(sheet)
    draw.text((18, 16), "V88 fixed camera / inherited fixture", fill="#f3f2dc")
    draw.text((1298, 16), "V89 fixed camera / ecology slice", fill="#f3f2dc")
    draw.text((2578, 16), f"Changed RGB pixels: {count:,}/{total:,} ({100*count/total:.2f}%)", fill="#f3f2dc")
    sheet.save(OUTPUT)
    RECEIPT.write_text(json.dumps({"before": BEFORE.name, "after": AFTER.name,
                                   "camera_world": [1024, 576], "camera_zoom": 0.3,
                                   "size": list(before.size), "changed_rgb_pixels": count,
                                   "total_pixels": total, "percent": round(100*count/total, 2),
                                   "regions": region_counts}, indent=2) + "\n", encoding="utf-8")
    print(f"V88→V89 changed {count:,}/{total:,} RGB pixels ({100*count/total:.2f}%)")
    for name, row in region_counts.items():
        print(f"  {name}: {row['changed_pixels']:,}/{row['total_pixels']:,} ({row['percent']}%)")


if __name__ == "__main__":
    main()
