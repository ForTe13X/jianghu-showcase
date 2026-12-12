"""Draw a broad, explicitly unvalidated route graph over the live Bamboo map."""
from __future__ import annotations

import json
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
AUDIT = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_LAYOUT_AUDIT_V1.json"
BOARD = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_LAYOUT_AUDIT_V1.png"
OUT = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_ROUTE_TOPOLOGY_PROPOSAL_V1.png"
PLAN = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_ROUTE_TOPOLOGY_PROPOSAL_V1.json"
MAP_ORIGIN = (58, 145)
SCALE = 0.5
MAP_SIZE = (1024, 576)


def load_font(size: int, bold: bool = False):
    path = Path("C:/Windows/Fonts/segoeuib.ttf" if bold else "C:/Windows/Fonts/segoeui.ttf")
    return ImageFont.truetype(str(path), size) if path.exists() else ImageFont.load_default()


def main() -> None:
    data = json.loads(AUDIT.read_text(encoding="utf-8"))
    plan = json.loads(PLAN.read_text(encoding="utf-8"))
    board = Image.open(BOARD).convert("RGB")
    map_image = board.crop((MAP_ORIGIN[0], MAP_ORIGIN[1], MAP_ORIGIN[0] + MAP_SIZE[0], MAP_ORIGIN[1] + MAP_SIZE[1]))
    canvas = Image.new("RGB", (1700, 820), (19, 25, 25))
    canvas.paste(map_image, (55, 120))
    draw = ImageDraw.Draw(canvas, "RGBA")
    title = load_font(30, True)
    heading = load_font(21, True)
    body = load_font(18)
    small = load_font(15)
    draw.text((55, 28), "QINGHE BAMBOO PASS — ROUTE TOPOLOGY PROPOSAL V1", font=title, fill=(236, 221, 181))
    draw.text((57, 76), "Wide corridor sketch over live scene · fixed anchors · no gameplay coordinates moved", font=body, fill=(177, 194, 183))

    # These centerlines express adjacency only. Final paths need real clearance tests.
    primary = [tuple(point) for point in plan["routes"]["primary_spine"]]
    west = [tuple(point) for point in plan["routes"]["west_loop"]]
    east = [tuple(point) for point in plan["routes"]["east_loop"]]

    def screen(points):
        return [(55 + x * SCALE, 120 + y * SCALE) for x, y in points]

    draw.line(screen(primary), fill=(75, 197, 236, 235), width=11, joint="curve")
    draw.line(screen(west), fill=(239, 187, 86, 235), width=10, joint="curve")
    draw.line(screen(east), fill=(111, 210, 160, 235), width=10, joint="curve")

    colors = {"narrative": (255, 226, 128, 255), "scavenge": (100, 229, 177, 255), "battle": (246, 112, 102, 255)}
    for idx, action in enumerate(data["actions"], 1):
        x, y = action["position"]
        sx, sy = 55 + x * SCALE, 120 + y * SCALE
        radius = 8
        color = colors.get(action["kind"], (255, 255, 255, 255))
        draw.ellipse((sx-radius, sy-radius, sx+radius, sy+radius), fill=color, outline=(15, 21, 21, 255), width=2)
        draw.text((sx + 9, sy - 10), str(idx), font=small, fill=(255, 255, 243, 255), stroke_width=1, stroke_fill=(15, 21, 21, 255))

    lx = 1140
    draw.text((lx, 128), "PROPOSED ROUTE HIERARCHY", font=heading, fill=(236, 221, 181))
    legend = [
        ((75, 197, 236, 255), "1  Primary north–south spine"),
        ((239, 187, 86, 255), "2  West exploration loop"),
        ((111, 210, 160, 255), "3  East exploration loop"),
    ]
    y = 176
    for color, text in legend:
        draw.line((lx, y + 10, lx + 42, y + 10), fill=color, width=8)
        draw.text((lx + 54, y), text, font=body, fill=(219, 228, 212, 255))
        y += 40
    draw.text((lx, 316), "FIXED CATALOG ANCHORS", font=heading, fill=(236, 221, 181))
    action_rows = [
        "1. Talk · 2. Pavilion · 3. Forage · 4. Battle",
        "5. North clue · 6. Wetland forage · 7. Field forage",
        "8. Southeast battle · 9. Hidden cache",
    ]
    y = 354
    for row in action_rows:
        draw.text((lx, y), row, font=small, fill=(209, 219, 204, 255))
        y += 31
    draw.text((lx, 474), "DESIGN BOUNDS", font=heading, fill=(236, 221, 181))
    bounds = [
        "The spine links both map exits and passes the",
        "existing northern clue and district hub.",
        "The west loop serves forest and wetland forage,",
        "then reconnects near the southern route.",
        "The east loop reaches the field, patrol and cache",
        "before reconnecting near the southern route.",
        "Ground ownership, blockers and visible road",
        "should be designed together at each seam.",
    ]
    y = 512
    for row in bounds:
        draw.text((lx, y), row, font=small, fill=(209, 219, 204, 255))
        y += 26
    draw.rectangle((55, 120, 1079, 696), outline=(190, 190, 160, 255), width=2)
    draw.text((55, 725), "TOPOLOGY ONLY — proposed corridors have not passed collision, sightline, or moving-camera seam tests.", font=body, fill=(245, 194, 122, 255))
    draw.text((55, 770), "Use this graph to guide the next macro validation. PixelLab production path art comes after route and ground ownership pass.", font=small, fill=(177, 194, 183, 255))
    OUT.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(OUT)
    print(OUT)


if __name__ == "__main__":
    main()
