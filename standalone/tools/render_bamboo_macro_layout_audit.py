"""Render a whole-map audit directly from Godot's loaded Bamboo scene data."""
from __future__ import annotations

import json
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
AUDIT = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_LAYOUT_AUDIT_V1.json"
OUT = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_LAYOUT_AUDIT_V1.png"
SCALE = 0.5
MAP_W, MAP_H = 2048, 1152
TILE = 32


def font(size: int, bold: bool = False) -> ImageFont.FreeTypeFont:
    candidates = [
        Path("C:/Windows/Fonts/segoeuib.ttf" if bold else "C:/Windows/Fonts/segoeui.ttf"),
        Path("C:/Windows/Fonts/arialbd.ttf" if bold else "C:/Windows/Fonts/arial.ttf"),
    ]
    for candidate in candidates:
        if candidate.exists():
            return ImageFont.truetype(str(candidate), size)
    return ImageFont.load_default()


def draw_wrapped(draw: ImageDraw.ImageDraw, text: str, xy: tuple[int, int], used_font: ImageFont.FreeTypeFont,
                 fill: tuple[int, int, int], max_width: int, line_gap: int = 6) -> int:
    words = text.split()
    lines: list[str] = []
    current = ""
    for word in words:
        candidate = f"{current} {word}".strip()
        if current and draw.textbbox((0, 0), candidate, font=used_font)[2] > max_width:
            lines.append(current)
            current = word
        else:
            current = candidate
    if current:
        lines.append(current)
    x, y = xy
    for line in lines:
        draw.text((x, y), line, font=used_font, fill=fill)
        y += used_font.size + line_gap
    return y


def main() -> None:
    data = json.loads(AUDIT.read_text(encoding="utf-8"))
    atlas = Image.open(ROOT / "labs/skeleton_lab/assets/encounter_tiles/qinghe_path_32_atlas.png").convert("RGBA")
    world = Image.new("RGBA", (MAP_W, MAP_H), (18, 27, 24, 255))
    for item in data["terrain_cells"]:
        cx, cy = item["cell"]
        ax, ay = item["atlas"]
        tile = atlas.crop((ax * TILE, ay * TILE, (ax + 1) * TILE, (ay + 1) * TILE))
        world.alpha_composite(tile, (cx * TILE, cy * TILE))

    road = Image.open(ROOT / "labs/skeleton_lab/screens/encounter/maps/bamboo_road_detail.png").convert("RGBA")
    if road.size != world.size:
        raise ValueError(f"Road detail is {road.size}, expected {(MAP_W, MAP_H)}")
    world.alpha_composite(road)

    district = data["district"]
    district_image = Image.open(ROOT / district["texture"].replace("res://", "")).convert("RGBA")
    world.alpha_composite(district_image, tuple(map(int, district["position"])))

    # Place each current PackedScene prop using its exported art and sprite offset.
    props_layer = Image.new("RGBA", world.size, (0, 0, 0, 0))
    for item in data["props"]:
        texture = item["texture"]
        if not texture or not texture.startswith("res://"):
            continue
        asset_path = ROOT / texture.removeprefix("res://")
        if not asset_path.exists():
            continue
        sprite = Image.open(asset_path).convert("RGBA")
        px, py = item["position"]
        ox, oy = item["sprite_offset"]
        props_layer.alpha_composite(sprite, (round(px + ox), round(py + oy)))
    world.alpha_composite(props_layer)

    # Create a presentation board with the actual map render and an unobscured action map.
    map_preview = world.resize((round(MAP_W * SCALE), round(MAP_H * SCALE)), Image.Resampling.NEAREST)
    canvas = Image.new("RGB", (1900, 900), (19, 25, 25))
    draw = ImageDraw.Draw(canvas, "RGBA")
    title = font(34, True)
    body = font(20)
    small = font(17)
    draw.text((55, 32), "QINGHE BAMBOO PASS — MACRO LAYOUT AUDIT V1", font=title, fill=(236, 221, 181))
    draw.text((58, 81), "Live PackedScene render · 2048 × 1152 world · coordinates shown in native pixels", font=body, fill=(177, 194, 183))
    mx, my = 58, 145
    canvas.paste(map_preview.convert("RGB"), (mx, my))
    # Boundary around the actual world extent.
    draw.rectangle((mx - 1, my - 1, mx + map_preview.width, my + map_preview.height), outline=(192, 192, 160, 255), width=2)

    # Recreate the map panel for diagnostics, with clear material and landmark footprints.
    # Draw four broad biome ownership bounds with labels; these are blueprint bounds.
    zones = [
        ("NW FOREST", (0, 0, 704, 704), (78, 147, 112)),
        ("SW WETLAND", (0, 640, 704, 1152), (55, 134, 151)),
        ("EAST FIELDS", (1344, 0, 2048, 672), (151, 151, 77)),
        ("SE ROCKS", (1344, 608, 2048, 1152), (130, 112, 100)),
    ]
    # The original render remains on the left; region and action topology is plotted at right.
    # This panel exposes overlaps that are hard to read over the production art.
    dx, dy, dw, dh = 1150, 145, 640, 360
    draw.rectangle((dx, dy, dx + dw, dy + dh), fill=(31, 42, 39, 255), outline=(117, 137, 118, 255), width=2)
    for label, (x0, y0, x1, y1), color in zones:
        x0p, y0p = dx + x0 / MAP_W * dw, dy + y0 / MAP_H * dh
        x1p, y1p = dx + x1 / MAP_W * dw, dy + y1 / MAP_H * dh
        draw.rectangle((x0p, y0p, x1p, y1p), fill=(*color, 100), outline=(*color, 245), width=2)
        draw.text((x0p + 5, y0p + 4), label, font=small, fill=(245, 235, 198, 255))
    # District shell and all nine live action anchors.
    x, y = district["position"]
    w, h = district["texture_size"]
    dbox = (dx + x / MAP_W * dw, dy + y / MAP_H * dh,
            dx + (x + w) / MAP_W * dw, dy + (y + h) / MAP_H * dh)
    draw.rectangle(dbox, fill=(185, 113, 64, 95), outline=(255, 214, 133, 255), width=3)
    draw.text((dbox[0] + 6, dbox[1] + 5), "DISTRICT 688×384", font=small, fill=(255, 230, 184, 255))
    kind_colors = {"narrative": (255, 228, 136, 255), "scavenge": (112, 220, 180, 255), "battle": (244, 116, 105, 255)}
    for idx, action in enumerate(data["actions"], start=1):
        ax, ay = action["position"]
        sx, sy = dx + ax / MAP_W * dw, dy + ay / MAP_H * dh
        col = kind_colors.get(action["kind"], (255, 255, 255, 255))
        r = 6
        draw.ellipse((sx-r, sy-r, sx+r, sy+r), fill=col, outline=(20, 25, 25, 255), width=2)
        draw.text((sx + 8, sy - 10), str(idx), font=small, fill=(255, 255, 242, 255), stroke_width=1, stroke_fill=(20, 25, 25, 255))

    # Explanatory findings are measured from the live scene extraction and its source PNGs.
    text_y = 535
    findings = [
        f"Terrain: {data['terrain_used_cell_count']:,} of 2,304 32px cells; current ground uses atlas tile {data['terrain_cells'][0]['atlas']}",
        "Road: the live path layer has a tall center spine, rectangular side loops and short dead-end stubs.",
        "District: the 688×384 focal scene overlays that full-region road layer and repeated outer ground.",
        "Action anchors: numbered on the topology panel. Several sit inside or beside the district; field, wetland and rock actions are remote spurs.",
        "Review finding: plan the spine, two loops, exits and biome blocks as one route graph before adding connector art.",
    ]
    for line in findings:
        text_y = draw_wrapped(draw, line, (1150, text_y), small, (210, 219, 204), 720, 4) + 8
    draw.text((58, 744), "LIVE MAP RENDER", font=font(16, True), fill=(236, 221, 181))
    draw.text((58, 782), "Current prop art is shown without action labels; the numbered panel maps the nine catalog anchors.", font=small, fill=(177, 194, 183))
    draw.text((58, 825), "Next: redesign path hierarchy and ground ownership together, validate route and every approach, then split coherent blocks into reusable PackedScenes.", font=body, fill=(230, 213, 169))
    OUT.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(OUT)
    print(OUT)


if __name__ == "__main__":
    main()
