"""Aligned native V89 V1→V2 macro comparison for the bounded W1/S1 revision."""

from __future__ import annotations

import json
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw

from make_v89_ecology_diff import REGIONS, screen_box
from build_v89_ecology_v1 import ZONES, point_in_polygon


HERE = Path(__file__).resolve().parent
BEFORE = HERE / "ecology_macro_v1.png"
AFTER = HERE / "ecology_v2_macro_v1.png"
OUTPUT = HERE / "ecology_v1_v2_diff.png"
RECEIPT = HERE / "ecology_v1_v2_diff.json"


def main() -> None:
    before = Image.open(BEFORE).convert("RGB")
    after = Image.open(AFTER).convert("RGB")
    if before.size != after.size or before.size != (1280, 720):
        raise ValueError("Expected aligned native 1280x720 Godot captures")
    difference = ImageChops.difference(before, after)
    changed = difference.convert("L").point(lambda value: 255 if value else 0)
    total = before.width * before.height
    count = sum(1 for px in changed.getdata() if px)
    regions = {}
    for name, world_box in REGIONS.items():
        box = screen_box(world_box)
        area = changed.crop(box)
        pixels = sum(1 for px in area.getdata() if px)
        regions[name] = {"changed_pixels": pixels, "total_pixels": area.width*area.height,
                         "percent": round(100*pixels/(area.width*area.height), 2),
                         "screen_bbox": list(box)}
    s2_polygon = ZONES["S2SouthGrove"]["outer"]
    s2_exact_total = 0
    s2_exact_changed = 0
    for y in range(before.height):
        for x in range(before.width):
            world = ((x-25.6)/0.6, (y-14.4)/0.6)
            if point_in_polygon(world, s2_polygon):
                s2_exact_total += 1
                s2_exact_changed += int(bool(changed.getpixel((x, y))))
    regions["S2_exact_proposal_polygon"] = {
        "changed_pixels": s2_exact_changed, "total_pixels": s2_exact_total,
        "percent": round(100*s2_exact_changed/s2_exact_total, 2),
    }
    header = 48
    sheet = Image.new("RGB", (1280*3, 720+header), "#091b1a")
    sheet.paste(before, (0, header))
    sheet.paste(after, (1280, header))
    highlighted = before.point(lambda value: int(value * 0.34))
    highlighted.paste(Image.new("RGB", before.size, "#55e9a8"), (0, 0), changed)
    sheet.paste(highlighted, (2560, header))
    draw = ImageDraw.Draw(sheet)
    draw.text((18, 16), "V89 V1 ecology / native fixed camera", fill="#f3f2dc")
    draw.text((1298, 16), "V89 V2 connected W1/S1 / native fixed camera", fill="#f3f2dc")
    draw.text((2578, 16), f"Changed RGB pixels: {count:,}/{total:,} ({100*count/total:.2f}%)", fill="#f3f2dc")
    sheet.save(OUTPUT)
    RECEIPT.write_text(json.dumps({"before": BEFORE.name, "after": AFTER.name,
                                   "camera_world": [1024, 576], "camera_zoom": 0.3,
                                   "size": list(before.size), "changed_rgb_pixels": count,
                                   "total_pixels": total, "percent": round(100*count/total, 2),
                                   "regions": regions}, indent=2) + "\n", encoding="utf-8")
    print(f"V89 V1→V2 changed {count:,}/{total:,} RGB pixels ({100*count/total:.2f}%)")
    for name, row in regions.items():
        print(f"  {name}: {row['changed_pixels']:,}/{row['total_pixels']:,} ({row['percent']}%)")


if __name__ == "__main__":
    main()
