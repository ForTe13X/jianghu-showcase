"""Draw a planning-only block/circulation overlay over the current Town diagnostic."""
from __future__ import annotations

import json
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "docs/design/QINGHE_TOWN_MACRO_LAYOUT_DIAGNOSTIC_V1.json"
BASE = ROOT / "docs/design/QINGHE_TOWN_MACRO_LAYOUT_DIAGNOSTIC_V1.png"
OUT = ROOT / "docs/design"
MAP_X, MAP_Y, CELL = 90, 155, 10

ZONES = [
    {"id": "A", "name": "WEST ARRIVAL", "cells": [0, 22, 12, 12], "color": "#63c6c2",
     "intent": "Open sightline from the preserved gate and spawn into the spine."},
    {"id": "B", "name": "NORTH SERVICE FRONTAGE", "cells": [7, 3, 56, 19], "color": "#84b8e8",
     "intent": "Read cloth, clinic, and teahouse as one coherent frontage band."},
    {"id": "C", "name": "CENTRAL PUBLIC SQUARE", "cells": [40, 22, 24, 15], "color": "#f0c36e",
     "intent": "Keep market circulation continuous around stalls and edge interactions."},
    {"id": "D", "name": "SOUTH SERVICE LANE", "cells": [9, 31, 77, 6], "color": "#d49ac5",
     "intent": "Connect inn, post station, and Six Doors along one legible service lane."},
]


def font(size: int, bold: bool = False):
    path = Path("C:/Windows/Fonts/arialbd.ttf" if bold else "C:/Windows/Fonts/arial.ttf")
    return ImageFont.truetype(str(path), size) if path.exists() else ImageFont.load_default()


def point(cell: tuple[float, float]) -> tuple[float, float]:
    return MAP_X + cell[0] * CELL + CELL / 2, MAP_Y + cell[1] * CELL + CELL / 2


def arrow(draw: ImageDraw.ImageDraw, start: tuple[float, float], end: tuple[float, float], fill: str):
    draw.line((start, end), fill=fill, width=3)
    import math
    angle = math.atan2(end[1] - start[1], end[0] - start[0])
    size = 9
    left = (end[0] - size * math.cos(angle - 0.55), end[1] - size * math.sin(angle - 0.55))
    right = (end[0] - size * math.cos(angle + 0.55), end[1] - size * math.sin(angle + 0.55))
    draw.polygon((end, left, right), fill=fill)


def main() -> None:
    data = json.loads(SOURCE.read_text(encoding="utf-8"))
    image = Image.open(BASE).convert("RGBA")
    overlay = Image.new("RGBA", image.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(overlay)
    for zone in ZONES:
        x, y, w, h = zone["cells"]
        rect = (MAP_X + x * CELL, MAP_Y + y * CELL,
                MAP_X + (x + w) * CELL, MAP_Y + (y + h) * CELL)
        color = zone["color"]
        # Soft tint identifies the district role; double line keeps it legible over source geometry.
        fill = Image.new("RGBA", image.size, (0, 0, 0, 0))
        fd = ImageDraw.Draw(fill)
        rgb = tuple(bytes.fromhex(color[1:]))
        fd.rectangle(rect, fill=(*rgb, 34))
        overlay = Image.alpha_composite(overlay, fill)
        d = ImageDraw.Draw(overlay)
        d.rectangle(rect, outline=(*rgb, 230), width=3)
        cx, cy = point((x + 1.2, y + 1.1))
        d.ellipse((cx - 12, cy - 12, cx + 12, cy + 12), fill=(*rgb, 245), outline=(18, 24, 31, 255), width=2)
        d.text((cx, cy), zone["id"], fill="#111720", font=font(12, True), anchor="mm")

    image = Image.alpha_composite(image, overlay)
    draw = ImageDraw.Draw(image)
    draw.rectangle((0, 0, image.width, 122), fill="#111720")
    draw.text((56, 36), "QINGHE TOWN  /  MACRO BLOCK PROPOSAL V1", fill="#e7d7a3", font=font(31, True))
    draw.text((58, 82), "Planning envelopes over current authored geometry · no runtime changes", fill="#aeb9be", font=font(15))
    draw.rectangle((1080, 135, 1455, 825), fill="#111720")
    # Show the intended hierarchy without drawing speculative roads through buildings.
    arrow(draw, point((2, 28)), point((50, 28)), "#55d4cb")
    draw.line((point((14, 28)), point((14, 20))), fill="#dff1ee", width=2)
    draw.line((point((33, 28)), point((33, 20))), fill="#dff1ee", width=2)
    draw.line((point((53, 28)), point((53, 20))), fill="#dff1ee", width=2)
    draw.line((point((17, 31)), point((17, 35))), fill="#f0dce9", width=2)
    draw.line((point((41, 31)), point((41, 35))), fill="#f0dce9", width=2)
    draw.line((point((75, 31)), point((75, 35))), fill="#f0dce9", width=2)

    panel_x = 1095
    draw.text((panel_x, 155), "PROPOSED DISTRICT RHYTHM", fill="#e7d7a3", font=font(15, True))
    y = 188
    for zone in ZONES:
        draw.text((panel_x, y), f"{zone['id']}  {zone['name']}", fill=zone["color"], font=font(12, True))
        y += 19
        words = zone["intent"].split()
        line = ""
        for word in words:
            trial = (line + " " + word).strip()
            if draw.textlength(trial, font=font(11)) > 330:
                draw.text((panel_x, y), line, fill="#b8c2c4", font=font(11))
                y += 16
                line = word
            else:
                line = trial
        if line:
            draw.text((panel_x, y), line, fill="#b8c2c4", font=font(11))
        y += 30

    draw.text((panel_x, y + 10), "CIRCULATION", fill="#e7d7a3", font=font(13, True))
    draw.line((panel_x, y + 38, panel_x + 42, y + 38), fill="#55d4cb", width=3)
    draw.text((panel_x + 52, y + 31), "open west-to-east spine", fill="#b8c2c4", font=font(11))
    draw.line((panel_x, y + 63, panel_x + 42, y + 63), fill="#dce9e8", width=2)
    draw.text((panel_x + 52, y + 56), "short service approach", fill="#b8c2c4", font=font(11))
    draw.text((panel_x, y + 100), "Planning overlay only.", fill="#c5b896", font=font(11, True))
    draw.text((panel_x, y + 119), "Anchor coordinates remain visible", fill="#98a6aa", font=font(10))
    draw.text((panel_x, y + 135), "in the source diagnostic JSON.", fill="#98a6aa", font=font(10))
    draw.rectangle((72, 735, 1065, 765), fill="#111720")
    draw.text((90, 746), "Colored bands are planning envelopes over the current geometry; road and anchor cells are unchanged.",
              fill="#c4cbd0", font=font(12))

    png = OUT / "QINGHE_TOWN_MACRO_BLOCK_PROPOSAL_V1.png"
    image.convert("RGB").save(png)
    report = {
        "kind": "planning_only_town_macro_block_overlay",
        "source_diagnostic": str(BASE.relative_to(ROOT)).replace("\\", "/"),
        "source_layout_json": str(SOURCE.relative_to(ROOT)).replace("\\", "/"),
        "zone_envelopes_cells": ZONES,
        "preserved_building_ids": [item["id"] for item in data["enterable_buildings"]],
        "preserved_roads": data["road_rectangles"],
        "runtime_changed": False,
        "production_art": False,
    }
    (OUT / "QINGHE_TOWN_MACRO_BLOCK_PROPOSAL_V1.json").write_text(
        json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"image": str(png), "zones": len(ZONES), "runtime_changed": False}, ensure_ascii=False))


if __name__ == "__main__":
    main()
