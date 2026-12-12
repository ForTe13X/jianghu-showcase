"""Build a source-derived, non-runtime overview of Qinghe Town's authored macro layout.

This is a diagnostic drawing, not a terrain source or a procedural placement pass.
It reads QingheTownLayout's road/building/scenery records and highlights the
door/exit/civic anchors that need to remain fixed during visual redesign.
Requires Pillow only; does not invoke Godot or modify game resources.
"""
from __future__ import annotations

import json
import re
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
LAYOUT = ROOT / "labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd"
OUTPUT = ROOT / "docs/design"
GRID = (96, 56)
CELL = 10
MAP_X, MAP_Y = 90, 155
CANVAS = (1500, 940)


def _array_body(source: str, name: str) -> str:
    match = re.search(rf"const\s+{re.escape(name)}\s*:=\s*\[", source)
    if not match:
        raise ValueError(f"missing const array {name}")
    start = source.find("[", match.start())
    depth = 0
    quote = ""
    escaped = False
    comment = False
    for index in range(start, len(source)):
        char = source[index]
        if comment:
            if char == "\n":
                comment = False
            continue
        if quote:
            if escaped:
                escaped = False
            elif char == "\\":
                escaped = True
            elif char == quote:
                quote = ""
            continue
        if char in ("\"", "'"):
            quote = char
        elif char == "#":
            comment = True
        elif char == "[":
            depth += 1
        elif char == "]":
            depth -= 1
            if depth == 0:
                return source[start + 1 : index]
    raise ValueError(f"unterminated const array {name}")


def _top_level_dicts(body: str) -> list[str]:
    records: list[str] = []
    start = -1
    depth = 0
    quote = ""
    escaped = False
    comment = False
    for index, char in enumerate(body):
        if comment:
            if char == "\n":
                comment = False
            continue
        if quote:
            if escaped:
                escaped = False
            elif char == "\\":
                escaped = True
            elif char == quote:
                quote = ""
            continue
        if char in ("\"", "'"):
            quote = char
        elif char == "#":
            comment = True
        elif char == "{":
            if depth == 0:
                start = index
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0 and start >= 0:
                records.append(body[start : index + 1])
                start = -1
    return records


def _rects(text: str) -> list[tuple[int, int, int, int]]:
    return [tuple(map(int, hit)) for hit in re.findall(
        r"Rect2i\(\s*(-?\d+)\s*,\s*(-?\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\)", text
    )]


def _cell(text: str, field: str) -> tuple[int, int] | None:
    match = re.search(rf'"{re.escape(field)}"\s*:\s*Vector2i\(\s*(\d+)\s*,\s*(\d+)\s*\)', text)
    return tuple(map(int, match.groups())) if match else None


def _field(text: str, field: str) -> str:
    match = re.search(rf'"{re.escape(field)}"\s*:\s*"([^"]+)"', text)
    return match.group(1) if match else ""


def _font(size: int, bold: bool = False) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    candidates = (
        [Path("C:/Windows/Fonts/arialbd.ttf"), Path("C:/Windows/Fonts/segoeuib.ttf")]
        if bold
        else [Path("C:/Windows/Fonts/arial.ttf"), Path("C:/Windows/Fonts/segoeui.ttf")]
    )
    for candidate in candidates:
        if candidate.exists():
            return ImageFont.truetype(str(candidate), size)
    return ImageFont.load_default()


def main() -> None:
    source = LAYOUT.read_text(encoding="utf-8")
    roads = _rects(_array_body(source, "ROAD_RECTS"))
    buildings: list[dict] = []
    for record in _top_level_dicts(_array_body(source, "BUILDINGS")):
        identifier = _field(record, "id")
        footprint_match = re.search(r'"footprint"\s*:\s*Rect2i\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\)', record)
        if not identifier or not footprint_match:
            continue
        rect = tuple(map(int, footprint_match.groups()))
        door = _cell(record, "door_cell")
        buildings.append({"id": identifier, "rect": rect, "door": door, "kind": "enterable"})

    scenery: list[dict] = []
    for record in _top_level_dicts(_array_body(source, "EXTERIOR_SCENERY")):
        kind_match = re.search(r'"kind"\s*:\s*"([^"]+)"', record)
        rect_match = re.search(r'"solid"\s*:\s*Rect2i\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\)', record)
        if not kind_match or not rect_match:
            continue
        scenery.append({"kind": kind_match.group(1), "rect": tuple(map(int, rect_match.groups()))})

    npcs: list[dict] = []
    for record in _top_level_dicts(_array_body(source, "NPCS")):
        identifier = _field(record, "id")
        cell = _cell(record, "cell")
        if identifier and cell:
            npcs.append({"id": identifier, "cell": cell})

    # Verify the image is being derived from the closed current Town contract.
    assert len(roads) == 9, f"expected 9 authored road rectangles, found {len(roads)}"
    assert len(buildings) == 6, f"expected six enterable buildings, found {len(buildings)}"
    assert len(npcs) == 8, f"expected eight named Town NPCs, found {len(npcs)}"
    assert any(item["kind"] == "stall" for item in scenery)

    image = Image.new("RGB", CANVAS, "#111720")
    draw = ImageDraw.Draw(image)
    title_font, subtitle_font = _font(31, True), _font(15)
    label_font, small_font = _font(12, True), _font(10)
    draw.text((56, 36), "QINGHE TOWN  /  MACRO LAYOUT AUDIT", fill="#e7d7a3", font=title_font)
    draw.text((58, 82), "96 × 56 authored cells · 16 px/cell · source: QingheTownLayout · diagnostic only",
              fill="#aeb9be", font=subtitle_font)

    map_w, map_h = GRID[0] * CELL, GRID[1] * CELL
    draw.rectangle((MAP_X, MAP_Y, MAP_X + map_w, MAP_Y + map_h), fill="#66794d")
    # Render roads first so the urban block pattern is easy to audit.
    for x, y, w, h in roads:
        draw.rectangle((MAP_X + x * CELL, MAP_Y + y * CELL,
                       MAP_X + (x + w) * CELL - 1, MAP_Y + (y + h) * CELL - 1), fill="#8c877d")
        draw.rectangle((MAP_X + x * CELL, MAP_Y + y * CELL,
                       MAP_X + (x + w) * CELL - 1, MAP_Y + (y + h) * CELL - 1), outline="#c9bda0")
    # Existing non-enterable buildings frame the service streets; stalls stay separate.
    for item in scenery:
        x, y, w, h = item["rect"]
        if item["kind"] == "house":
            color, outline = "#57494a", "#d3b88c"
        elif item["kind"] == "stall":
            color, outline = "#bc8a4c", "#f0d59a"
        else:
            continue
        box = (MAP_X + x * CELL, MAP_Y + y * CELL,
               MAP_X + (x + w) * CELL - 1, MAP_Y + (y + h) * CELL - 1)
        draw.rectangle(box, fill=color, outline=outline, width=2)
        if item["kind"] == "house":
            draw.line((box[0] + 5, box[1] + 5, box[2] - 5, box[1] + 5), fill="#8f715d", width=2)

    palette = ["#e6c88a", "#b9d9d8", "#f0a982", "#c4a2dc", "#82cf9d", "#e8e2d4"]
    names = {
        "qinghe.yunshang_cloth": "CLOTH", "qinghe.huichun_clinic": "CLINIC",
        "qinghe.east_teahouse": "TEAHOUSE", "qinghe.sihai_inn": "INN",
        "qinghe.post_station": "POST", "qinghe.six_doors": "SIX DOORS",
    }
    for index, building in enumerate(buildings):
        x, y, w, h = building["rect"]
        x0, y0 = MAP_X + x * CELL, MAP_Y + y * CELL
        x1, y1 = MAP_X + (x + w) * CELL - 1, MAP_Y + (y + h) * CELL - 1
        draw.rectangle((x0, y0, x1, y1), fill="#354047", outline=palette[index], width=3)
        draw.text((x0 + 4, y0 + 5), names[building["id"]], fill=palette[index], font=label_font)
        if building["door"]:
            dx, dy = building["door"]
            cx, cy = MAP_X + dx * CELL + CELL // 2, MAP_Y + dy * CELL + CELL // 2
            draw.rectangle((cx - 4, cy - 4, cx + 4, cy + 4), fill="#fff1bd", outline="#1c2228")

    # Fixed entry and service anchors; no travel or action data is generated here.
    anchors = [
        ((2, 28), "WEST GATE / SPAWN", "#f6f3da"),
        ((52, 28), "MARKET JUNCTION", "#ffd172"),
        ((43, 21), "NOTICE BOARD", "#8bd7e7"),
        ((66, 29), "RIVAL", "#ee948f"),
    ]
    for (cx, cy), text, color in anchors:
        px, py = MAP_X + cx * CELL + CELL // 2, MAP_Y + cy * CELL + CELL // 2
        draw.ellipse((px - 5, py - 5, px + 5, py + 5), fill=color, outline="#141b22", width=2)
        draw.text((px + 8, py - 12), text, fill=color, font=small_font)

    # A simple macro grid gives district spacing and land use more weight than sprite detail.
    for x in range(0, GRID[0] + 1, 8):
        px = MAP_X + x * CELL
        draw.line((px, MAP_Y, px, MAP_Y + map_h), fill="#d6dfce" if x % 16 == 0 else "#92a080", width=1)
    for y in range(0, GRID[1] + 1, 8):
        py = MAP_Y + y * CELL
        draw.line((MAP_X, py, MAP_X + map_w, py), fill="#d6dfce" if y % 16 == 0 else "#92a080", width=1)
    draw.rectangle((MAP_X, MAP_Y, MAP_X + map_w, MAP_Y + map_h), outline="#d3d5c3", width=2)
    draw.text((MAP_X + 12, MAP_Y + 7), "NORTH WALL", fill="#d6d3c3", font=small_font)
    draw.text((MAP_X + 12, MAP_Y + map_h - 19), "CANAL / SOUTH EDGE", fill="#c1d6df", font=small_font)

    legend_x, legend_y = 1110, MAP_Y + 8
    draw.text((legend_x, legend_y), "LAYOUT KEY", fill="#e7d7a3", font=label_font)
    legend = [
        ("#8c877d", "Road cells"), ("#354047", "Enterable building"),
        ("#57494a", "Backdrop building"), ("#bc8a4c", "Market stall"),
        ("#fff1bd", "Building door"), ("#ffd172", "Market / service anchor"),
        ("#f6f3da", "West gate / spawn"),
    ]
    for row, (color, text) in enumerate(legend, start=1):
        y = legend_y + row * 29
        draw.rectangle((legend_x, y, legend_x + 17, y + 14), fill=color)
        draw.text((legend_x + 27, y - 2), text, fill="#c8d0d2", font=small_font)

    notes = [
        "MACRO READ",
        "One 4-cell east-west street spine anchors the map.",
        "Three service-front buildings face the north market strip.",
        "Three service-front buildings line the southern lane.",
        "A short north-south branch ties the market to both rows.",
        "The west gate is the only declared region exit.",
        "Six doors and the market share one authored collision plane.",
    ]
    note_y = legend_y + 275
    for index, line in enumerate(notes):
        draw.text((legend_x, note_y + index * 24), line,
                  fill="#e7d7a3" if index == 0 else "#aeb9be", font=small_font if index else label_font)

    draw.text((MAP_X, MAP_Y + map_h + 27),
              "Current authored city fabric; not a runtime screenshot, procedural output, or approved redesign.",
              fill="#aeb9be", font=small_font)
    OUTPUT.mkdir(parents=True, exist_ok=True)
    out_png = OUTPUT / "QINGHE_TOWN_MACRO_LAYOUT_DIAGNOSTIC_V1.png"
    image.save(out_png)
    report = {
        "kind": "source_derived_town_macro_layout_diagnostic",
        "source": LAYOUT.relative_to(ROOT).as_posix(),
        "cell_size_px": 16,
        "grid_cells": list(GRID),
        "road_rectangles": roads,
        "enterable_buildings": buildings,
        "backdrop_houses": sum(item["kind"] == "house" for item in scenery),
        "market_stalls": sum(item["kind"] == "stall" for item in scenery),
        "named_npcs": len(npcs),
        "diagnostic_png": out_png.relative_to(ROOT).as_posix(),
        "interpretation": [
            "Authored layout and interaction coordinates are visualized without changing them.",
            "A future block redesign must retain door, spawn, exit, market, notice-board, and rival anchors.",
            "This schematic does not certify actor-width clearance or gameplay reachability.",
        ],
    }
    (OUTPUT / "QINGHE_TOWN_MACRO_LAYOUT_DIAGNOSTIC_V1.json").write_text(
        json.dumps(report, indent=2) + "\n", encoding="utf-8"
    )
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
