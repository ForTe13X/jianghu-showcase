from __future__ import annotations

import json
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont


ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_LAYOUT_AUDIT_V1.png"
OUTPUT = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_COMPOSITION_V2.png"
DATA = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_COMPOSITION_V2.json"

W, H = 1600, 1000
PAGE = (17, 22, 24)
PANEL = (27, 35, 35)
TEXT = (237, 224, 190)
MUTED = (178, 190, 177)
GOLD = (225, 181, 89)
TEAL = (94, 189, 163)
BLUE = (94, 166, 184)
VIOLET = (173, 153, 201)
SAND = (199, 156, 107)

ZONES = [
    {"id": "northwest_forest", "label": "NORTHWEST BAMBOO", "polygon": [[0, 0], [704, 0], [760, 110], [700, 250], [730, 360], [680, 410], [680, 600], [610, 704], [0, 650]], "color": [66, 124, 91]},
    {"id": "southwest_wetland", "label": "SOUTHWEST WETLAND", "polygon": [[0, 650], [610, 704], [704, 640], [680, 790], [620, 940], [704, 1152], [0, 1152]], "color": [56, 126, 139]},
    {"id": "eastern_fields", "label": "EASTERN FIELDS", "polygon": [[1344, 0], [2048, 0], [2048, 650], [1770, 650], [1640, 600], [1510, 660], [1368, 620], [1368, 384], [1310, 300]], "color": [176, 158, 76]},
    {"id": "southeast_rocks", "label": "SOUTHEAST ROCKS", "polygon": [[1368, 620], [1510, 660], [1640, 600], [1770, 650], [2048, 650], [2048, 1152], [1368, 1152], [1320, 1010], [1360, 900], [1310, 780]], "color": [129, 126, 137]},
]


def organic_ellipse(center: tuple[float, float], radius: tuple[float, float], phase: float) -> list[list[int]]:
    points = []
    for index in range(64):
        angle = math.tau * index / 64
        lobe = 1.0 + 0.055 * math.sin(angle * 3.0 + phase) + 0.032 * math.sin(angle * 7.0 + phase * 2.0)
        x = min(2048, max(0, center[0] + math.cos(angle) * radius[0] * lobe))
        y = min(1152, max(0, center[1] + math.sin(angle) * radius[1] * lobe))
        points.append([round(x), round(y)])
    return points

VEGETATION_PATCHES = [
    {"id": "northwest_understory", "kind": "deep_moss_floor", "polygon": organic_ellipse((220, 330), (410, 360), 1.0)},
    {"id": "southwest_understory", "kind": "deep_moss_floor", "polygon": organic_ellipse((210, 966), (300, 240), 2.4)},
    {"id": "west_meadow_cover", "kind": "grass_sprays", "center": [296, 462], "size": [350, 250], "count": 100},
    {"id": "north_field_cover", "kind": "grass_sprays", "center": [1530, 244], "size": [390, 260], "count": 120},
    {"id": "east_ridge_cover", "kind": "grass_sprays", "center": [1940, 788], "size": [190, 230], "count": 58},
    {"id": "south_wetland_cover", "kind": "grass_sprays", "center": [210, 954], "size": [370, 260], "count": 90},
    {"id": "northwest_bamboo_mass", "kind": "canopy_mass", "center": [236, 272]},
    {"id": "northwest_bamboo_mass_secondary", "kind": "canopy_mass", "center": [360, 430]},
    {"id": "southwest_bamboo_mass", "kind": "canopy_mass", "center": [270, 1048]},
    {"id": "northeast_bamboo_mass", "kind": "canopy_mass", "center": [1890, 102]},
]

ROUTES = {
    "north_to_district": [[1051, 0], [1055, 92], [1028, 145], [988, 182], [944, 267], [930, 340], [930, 384]],
    "district_hub": [[930, 384], [970, 425], [1010, 475], [1010, 535], [1010, 570], [1050, 570], [1134, 570]],
    "district_to_south": [[990, 570], [970, 600], [930, 630], [910, 700], [910, 810], [970, 825], [1054, 850], [1054, 920], [1054, 990], [1054, 1152]],
    "west_exploration_loop": [[930, 630], [910, 700], [910, 810], [850, 820], [720, 820], [620, 850], [540, 920], [510, 944], [570, 990], [760, 1008], [920, 995], [1054, 990]],
    "east_exploration_loop": [[1134, 570], [1260, 578], [1390, 570], [1530, 540], [1660, 520], [1774, 518], [1790, 620], [1700, 730], [1620, 858], [1650, 900], [1700, 930], [1790, 950], [1790, 1000], [1680, 1040], [1450, 1020], [1265, 1000], [1054, 990]],
}

ANCHORS = [
    {"id": "talk", "label": "Talk", "position": [922, 590], "color": [239, 210, 124]},
    {"id": "pavilion", "label": "Pavilion", "position": [1134, 534], "color": [239, 210, 124]},
    {"id": "forage", "label": "Forage", "position": [874, 632], "color": [103, 198, 157]},
    {"id": "district_battle", "label": "Battle", "position": [1126, 574], "color": [232, 117, 111]},
    {"id": "north_clue", "label": "Clue", "position": [988, 182], "color": [239, 210, 124]},
    {"id": "wetland_forage", "label": "Wetland forage", "position": [510, 944], "color": [103, 198, 157]},
    {"id": "field_forage", "label": "Field forage", "position": [1774, 518], "color": [103, 198, 157]},
    {"id": "patrol", "label": "Patrol", "position": [1620, 858], "color": [232, 117, 111]},
    {"id": "cache", "label": "Cache", "position": [1790, 1000], "color": [103, 198, 157]},
]


def font(size: int, bold: bool = False) -> ImageFont.FreeTypeFont:
    base = Path("C:/Windows/Fonts")
    path = base / ("segoeuib.ttf" if bold else "segoeui.ttf")
    if not path.exists():
        path = base / "arial.ttf"
    return ImageFont.truetype(str(path), size)


def xy(point: list[float], origin: tuple[int, int], scale: float = 0.5) -> tuple[int, int]:
    return round(origin[0] + point[0] * scale), round(origin[1] + point[1] * scale)


def bezier_segments(points: list[list[float]]) -> list[list[list[float]]]:
    # Neighboring waypoints determine smooth, shared tangent handles for cubic Bezier spans.
    segments: list[list[list[float]]] = []
    p = [points[0], *points, points[-1]]
    for index in range(1, len(p) - 2):
        a, b, c, d = p[index - 1:index + 3]
        control_1 = [b[k] + (c[k] - a[k]) / 6.0 for k in (0, 1)]
        control_2 = [c[k] - (d[k] - b[k]) / 6.0 for k in (0, 1)]
        segments.append([b, control_1, control_2, c])
    return segments


def curve_points(points: list[list[float]], origin: tuple[int, int], steps: int = 12) -> list[tuple[int, int]]:
    out: list[tuple[int, int]] = []
    for segment in bezier_segments(points):
        p0, p1, p2, p3 = segment
        for step in range(steps):
            t = step / steps
            u = 1.0 - t
            q = [
                u**3 * p0[k] + 3 * u**2 * t * p1[k] + 3 * u * t**2 * p2[k] + t**3 * p3[k]
                for k in (0, 1)
            ]
            out.append(xy(q, origin))
    if points:
        out.append(xy(points[-1], origin))
    return out


def main() -> None:
    audit = Image.open(SOURCE).convert("RGB")
    # The live render sits in this fixed frame in the audit card. It is used as a reference layer only.
    map_image = audit.crop((57, 145, 1082, 721)).resize((1024, 576), Image.Resampling.LANCZOS)
    image = Image.new("RGB", (W, H), PAGE)
    draw = ImageDraw.Draw(image)
    draw.text((56, 34), "QINGHE BAMBOO PASS  /  MACRO COMPOSITION V2", font=font(31, True), fill=TEXT)
    draw.text((58, 76), "2048 × 1152 live scene · route, biome blocks, landmarks and canonical anchors", font=font(17), fill=MUTED)

    origin = (56, 132)
    image.paste(map_image, origin)
    layer = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    overlay = ImageDraw.Draw(layer)
    for patch in VEGETATION_PATCHES:
        if patch["kind"] == "deep_moss_floor":
            overlay.polygon([xy(point, origin) for point in patch["polygon"]], fill=(34, 71, 45, 124), outline=(74, 127, 78, 200), width=2)
        elif patch["kind"] == "grass_sprays":
            cx, cy = patch["center"]
            sx, sy = patch["size"]
            left, top = xy([cx - sx / 2, cy - sy / 2], origin)
            right, bottom = xy([cx + sx / 2, cy + sy / 2], origin)
            overlay.rounded_rectangle((left, top, right, bottom), 14, fill=(131, 157, 74, 44), outline=(176, 186, 92, 154), width=2)
        else:
            cx, cy = xy(patch["center"], origin)
            overlay.ellipse((cx - 9, cy - 9, cx + 9, cy + 9), fill=(72, 128, 70, 235), outline=(194, 199, 127, 245), width=2)
    for zone in ZONES:
        polygon = [xy(point, origin) for point in zone["polygon"]]
        color = tuple(zone["color"])
        overlay.polygon(polygon, fill=(*color, 27), outline=(*color, 150), width=2)
    image = Image.alpha_composite(image.convert("RGBA"), layer).convert("RGB")
    draw = ImageDraw.Draw(image)

    # Boundaries follow the named macro blocks; the district is an overlap zone, not a seam.
    for route_id in ("west_exploration_loop", "east_exploration_loop"):
        pts = curve_points(ROUTES[route_id], origin)
        col = GOLD if route_id.startswith("west") else TEAL
        draw.line(pts, fill=(16, 25, 27), width=13, joint="curve")
        draw.line(pts, fill=(*col,), width=7, joint="curve")
    for route_id in ("north_to_district", "district_hub", "district_to_south"):
        pts = curve_points(ROUTES[route_id], origin)
        draw.line(pts, fill=(16, 25, 27), width=14, joint="curve")
        draw.line(pts, fill=TEXT, width=7, joint="curve")
    # Action markers preserve current catalog locations and grouping.
    for anchor in ANCHORS:
        px, py = xy(anchor["position"], origin)
        color = tuple(anchor["color"])
        draw.ellipse((px - 7, py - 7, px + 7, py + 7), fill=color, outline=(16, 22, 22), width=2)

    # Block labels.
    labels = [
        ("NW BAMBOO", (90, 190), (224, 232, 211)),
        ("WETLAND", (95, 470), (204, 234, 235)),
        ("DISTRICT HUB", (431, 324), TEXT),
        ("FIELDS", (795, 190), (244, 231, 178)),
        ("ROCKS / CACHE", (790, 500), (226, 221, 230)),
    ]
    for label, pos, color in labels:
        draw.rounded_rectangle((pos[0] - 8, pos[1] - 5, pos[0] + 185, pos[1] + 25), 5, fill=(18, 24, 25), outline=(75, 85, 79), width=1)
        draw.text(pos, label, font=font(14, True), fill=color)
    # The district outline is a real measured rectangle; ecological contacts are irregular.
    district_rect = [*xy([680, 384], origin), *xy([1368, 768], origin)]
    draw.rectangle(district_rect, outline=(216, 177, 107), width=2)
    draw.rectangle((56, 132, 1080, 708), outline=(137, 151, 138), width=2)

    # Right-side layout findings and PackedScene composition target.
    panel = (1110, 132, 1544, 708)
    draw.rounded_rectangle(panel, 12, fill=PANEL, outline=(57, 72, 69), width=2)
    draw.text((1140, 158), "MACRO FIX", font=font(20, True), fill=GOLD)
    bullets = [
        "Bezier spine follows district trail",
        "Two rounded exploration circuits",
        "Irregular biome contacts, not boxes",
        "Keep all nine action anchors fixed",
        "Break bare ground into forest and grass masses",
        "Layer PixelLab moss floor below roads and actors",
    ]
    y = 199
    for line in bullets:
        draw.text((1140, y), "•", font=font(18, True), fill=TEAL)
        draw.text((1160, y), line, font=font(14), fill=TEXT)
        y += 25
    draw.text((1140, 333), "LAYERED WORLD SURFACE", font=font(16, True), fill=GOLD)
    layers = [
        ("Base ground mesh", (93, 118, 84)),
        ("Biome material patches", (84, 151, 144)),
        ("Bezier road + shoulders", (205, 163, 103)),
        ("Y-sorted props and actors", (213, 191, 143)),
        ("Foreground canopy", (52, 88, 69)),
    ]
    y = 360
    for label, color in layers:
        draw.rounded_rectangle((1140, y + 3, 1152, y + 15), 3, fill=color)
        draw.text((1164, y), label, font=font(13), fill=MUTED)
        y += 20
    draw.line((1140, 470, 1515, 470), fill=(72, 84, 78), width=1)
    draw.text((1140, 487), "PACKEDSCENE COMPOSITION", font=font(16, True), fill=GOLD)
    tree = [
        "Main → Encounter host → BambooPass",
        "- terrain and reusable vegetation patch scenes",
        "- shared Bezier route meshes",
        "- DistrictCore.tscn",
        "- NorthwestForest.tscn",
        "- SouthwestWetland.tscn",
        "- EasternFields.tscn",
        "- SoutheastRocks.tscn",
        "- catalog actors + action anchors",
    ]
    y = 510
    for index, line in enumerate(tree):
        draw.text((1140, y), line, font=font(12, index == 0), fill=TEXT if index == 0 else MUTED)
        y += 21

    # Acceptance notes.
    draw.text((58, 740), "WHAT THE LAST CAPTURE PROVES", font=font(17, True), fill=GOLD)
    draw.text((58, 772), "V56 reached all 26 region targets and the herbalist E action with canonical state and world RNG unchanged.", font=font(15), fill=TEXT)
    draw.text((58, 800), "It proves reachability; the screenshot still exposes repetitive ground and detached props.", font=font(15), fill=MUTED)
    draw.text((58, 848), "NEXT GATES", font=font(17, True), fill=GOLD)
    gates = [
        "1  Agree on whole-map route and biome ownership",
        "2  Build only the first connected ground + road block with PixelLab assets",
        "3  Split that block into a reusable PackedScene, preserving actor/action authority",
        "4  Record a moving-camera seam crossing before continuing inward",
    ]
    y = 880
    for line in gates:
        draw.text((58, y), line, font=font(14), fill=TEXT)
        y += 22
    draw.text((1110, 970), "PLANNING OVERLAY ONLY · NOT RUNTIME ART OR VALIDATED ROUTE", font=font(12, True), fill=(224, 169, 111))
    image.save(OUTPUT, optimize=True)
    DATA.write_text(json.dumps({
        "status": "macro composition proposal; routes and scene ownership are not runtime changes",
        "source": "QINGHE_BAMBOO_MACRO_LAYOUT_AUDIT_V1.json and V56 movement evidence",
        "scene_size": [2048, 1152],
        "zones": [{**zone, "bounds": [min(p[0] for p in zone["polygon"]), min(p[1] for p in zone["polygon"]), max(p[0] for p in zone["polygon"]), max(p[1] for p in zone["polygon"])]} for zone in ZONES],
        "vegetation_patches": VEGETATION_PATCHES,
        "surface_layers": ["base_ground_mesh", "irregular_dense_forest_floor_meshes", "instanced_seeded_grass_cover_scenes", "reusable_bamboo_canopy_masses", "bezier_road_and_shoulders", "ysorted_props_and_actors"],
        "proposed_route_centerlines": ROUTES,
        "proposed_bezier_segments": {route_id: bezier_segments(points) for route_id, points in ROUTES.items()},
        "fixed_anchors": ANCHORS,
        "packed_scene_target": ["BambooPass", "TerrainAndRoutes", "DistrictCore", "NorthwestForest", "SouthwestWetland", "EasternFields", "SoutheastRocks", "CatalogActorsAndAnchors"],
        "validation_limit": "Diagram is a planning overlay. Route lines require native painted-road tracing, blocker clearance and normal movement review before runtime integration."
    }, indent=2) + "\n", encoding="utf-8")
    print(OUTPUT)
    print(DATA)


if __name__ == "__main__":
    main()
