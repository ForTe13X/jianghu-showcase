"""Read-only runtime geometry audit; outputs planning evidence, never runtime art.

Run with Python + Pillow. Sources are read from the standalone checkout; route
arrays and prop sizes are parsed, while the named Godot formulas are reproduced
below. Coordinates describe painted-center / collision-foot space, except the
explicitly labelled pre-existing test/runner top-left waypoint route.
"""
import json
import math
import re
from hashlib import sha256
from pathlib import Path

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
CATALOG = ROOT / "labs/skeleton_lab/encounter_tile_catalog.gd"
SCREEN = ROOT / "labs/skeleton_lab/screens/encounter_tile_screen.gd"
PREVIEW = ROOT / "labs/skeleton_lab/screens/bamboo_block1_art_preview.gd"
SOURCE = HERE.parent / "bamboo_v29/top_join_contact_32.png"
ORIGIN = (390, 320)
SIZE = (640, 360)


def array_after(text, marker):
    start = text.index("[", text.index(marker) + len(marker))
    depth = 0
    for end in range(start, len(text)):
        depth += (text[end] == "[") - (text[end] == "]")
        if depth == 0:
            return json.loads(re.sub(r",\s*([\]}])", r"\1", text[start:end + 1]))
    raise ValueError(marker)


def screen_point(point):
    return [round(point[0] - ORIGIN[0], 5), round(point[1] - ORIGIN[1], 5)]


def intersects(a, b):
    return a[0] < b[0] + b[2] and a[0] + a[2] > b[0] and a[1] < b[1] + b[3] and a[1] + a[3] > b[1]


def contains(rect, point):
    return rect[0] <= point[0] < rect[0] + rect[2] and rect[1] <= point[1] < rect[1] + rect[3]


def route_cells(branches, column):
    cells = {(column, y) for y in range(18)}
    for branch in branches:
        for a, b in zip(branch, branch[1:]):
            dx, dy = int(math.copysign(1, b[0] - a[0])) if b[0] != a[0] else 0, int(math.copysign(1, b[1] - a[1])) if b[1] != a[1] else 0
            cursor = tuple(a)
            cells.add(cursor)
            while cursor != tuple(b):
                cursor = (cursor[0] + dx, cursor[1] + dy)
                cells.add(cursor)
    return cells


def branch_points(branch, index):
    p = [[(x * 2 + 1) * 32, (y * 2 + 1) * 32] for x, y in branch]
    if index == 1:  # encounter_tile_screen.gd:638-650
        p[0][1] += 64
        p.insert(1, [p[0][0] + 128, p[0][1]])
        p.insert(2, [p[1][0], p[1][1] - 64])
        p[-1][1] -= 64
        p.insert(len(p) - 1, [p[-1][0] + 128, p[-1][1]])
        p.insert(len(p) - 2, [p[-2][0], p[-2][1] + 64])
    return p


def curve_samples(points, seed):
    # Exact _paint_road_curve step count, Hermite tangents, and lateral wave.
    samples = []
    for index in range(len(points) - 1):
        a, b, c, d = points[max(index - 1, 0)], points[index], points[index + 1], points[min(index + 2, len(points) - 1)]
        length = math.dist(b, c)
        steps = max(1, math.ceil(length / 3))
        side = -1 if (seed + index * 17) % 2 == 0 else 1
        lateral = (-(c[1] - b[1]) / length, (c[0] - b[0]) / length)
        for step in range(steps + 1):
            t = step / steps
            t2, t3 = t * t, t * t * t
            center = [(2 * t3 - 3 * t2 + 1) * b[k] + (t3 - 2 * t2 + t) * (c[k] - a[k]) * 0.32 + (-2 * t3 + 3 * t2) * c[k] + (t3 - t2) * (d[k] - b[k]) * 0.32 for k in (0, 1)]
            if length >= 160:
                wave = math.sin(math.pi * t) ** 2 * side * 9
                center = [center[k] + lateral[k] * wave for k in (0, 1)]
            samples.append(center)
    return samples


def row_intersections(samples, y):
    """Interpolate Godot's sampled stamp centers, not a different fitted curve."""
    crossings = []
    for a, b in zip(samples, samples[1:]):
        if a[1] == b[1] or not min(a[1], b[1]) <= y <= max(a[1], b[1]):
            continue
        t = (y - a[1]) / (b[1] - a[1])
        x = a[0] + t * (b[0] - a[0])
        if not crossings or abs(x - crossings[-1]) > 0.001:
            crossings.append(round(x, 5))
    return crossings


def all_blockers(catalog, screen, branches, profile, template):
    origin = array_after(catalog, "const DISTRICT_ORIGIN :=")
    blockers = [{"name": f"district_{i}", "world_rect": [origin[0] + r[0], origin[1] + r[1], r[2], r[3]]} for i, r in enumerate(array_after(template, '"blockers":'))]
    paths = dict(re.findall(r'"(\w+)": "(res://[^"]+\.png)"', screen.split("const BIOME_PROP_PATHS :=", 1)[1].split("const NATURE_TEXTURES", 1)[0]))
    dimensions = {k: Image.open(ROOT / v.removeprefix("res://")).size for k, v in paths.items()}
    landmarks = array_after(profile, '"landmarks":')
    placements = [(k, x, y, "landmark") for k, x, y in landmarks]
    guards = [[x - 24, y - 24, dimensions[k][0] + 48, dimensions[k][1] + 48] for k, x, y in landmarks]
    seed = int(re.search(r'"biome_seed": (\d+)', template)[1])
    column = int(re.search(r'"road_column": (\d+)', profile)[1])
    grove_count = int(re.search(r'"grove_count": (\d+)', profile)[1])
    roads = route_cells(branches, column)
    district_guard = [origin[0] - 120, origin[1] - 96, 928, 576]
    # The sole wilderness actor uses a +[16,24] activity guard.
    actor_section = template.split('"wilderness_actors":', 1)[1].split('"actions":', 1)[0]
    activity = [[x + 16, y + 24] for x, y in re.findall(r'"position": \[(\d+), (\d+)\]', actor_section) for x, y in [(int(x), int(y))]]
    action_section = template.split('"wilderness_actions":', 1)[1]
    activity += [[int(x), int(y)] for x, y in re.findall(r'"position": \[(\d+), (\d+)\]', action_section)]

    def rejected(x, y, grove=False):
        center, foot_guard = (x + 90, y + 90), (x + 90, y + 145)
        return contains(district_guard, center) or (grove and (abs(center[0] - 1024) < 125 or abs(center[1] - 560) < 96)) or any(math.dist(center, p) < 150 for p in activity) or any(math.dist(foot_guard, (cx * 64 + 32, cy * 64 + 32)) < 122 for cx, cy in roads) or any(intersects([x, y, 192, 192], g) for g in guards)

    for i in range(12):
        band = i % 6
        y = 54 + band * 54 if i < 6 else 770 + band * 52
        offset = 250 + (seed + i * 43) % 150
        x = max(20, min(2048 - 210, column * 64 - offset if i % 2 == 0 else column * 64 + offset - 120))
        if not rejected(x, y):
            placements.append(("bamboo", x, y, "generated_band"))
    for i in range(grove_count):
        x, y = 34 + (seed * 7 + i * 337) % 1810, 58 + (seed * 11 + i * 193) % 920
        if not rejected(x, y, True):
            placements.append(("bamboo", x, y, "generated_grove"))
    for index, (kind, x, y, source) in enumerate(placements):
        w, h = dimensions[kind]
        rects = [[x + w * 0.2, y + h * 0.68, w * 0.6, h * 0.25]]
        if kind in ("pond", "farm"):
            rects = [[x + w * 0.08, y + h * 0.3, w * 0.84, h * 0.62]]
        elif kind == "wetland_boardwalk":
            rects = [[x + 8, y + 28, 70, 102], [x + 118, y + 28, 66, 102]]
        elif kind == "eastern_field":
            rects = [[x + 16, y + 12, 160, 136]]
        elif kind == "rocky_cache":
            rects = [[x + 16, y + 8, 160, 68]]
        for part, rect in enumerate(rects):
            blockers.append({"name": f"{kind}_{index}_{part}", "placement_source": source, "sprite_world_rect": [x, y, w, h], "world_rect": rect})
    for blocker in blockers:
        r = blocker["world_rect"]
        blocker["screen_rect"] = screen_point(r[:2]) + r[2:]
        blocker["visible_in_camera"] = intersects(r, [*ORIGIN, *SIZE])
    return blockers


def main():
    catalog, screen = CATALOG.read_text(encoding="utf-8"), SCREEN.read_text(encoding="utf-8")
    template = catalog.split('"tile.qinghe.bamboo_road": {', 1)[1].split('"tile.qinghe.ruined_temple":', 1)[0]
    profile = screen.split("const BIOME_PROFILES :=", 1)[1].split('"bamboo_pass": {', 1)[1].split('"temple_wood":', 1)[0]
    branches = array_after(catalog, "const BAMBOO_BRANCHES :=")
    seed = int(re.search(r'"biome_seed": (\d+)', template)[1])
    spine_text = screen.split("var spine_cells :=", 1)[1].split("var spine:", 1)[0]
    spine = [[int(x) * 32, (36 if y == "rows" else int(y)) * 32] for x, y in re.findall(r"Vector2i\((\d+), (-?\d+|rows)\)", spine_text)]
    paths = [("spine", spine, seed)] + [(f"branch_{i}", branch_points(b, i), seed + i * 31) for i, b in enumerate(branches)]
    spur_section = screen.split("const PATH_SPURS :=", 1)[1]
    spurs = array_after(spur_section, '"bamboo_pass":')
    paths += [(f"spur_{i}", [[(x * 2 + 1) * 32, (y * 2 + 1) * 32] for x, y in b], seed) for i, b in enumerate(spurs)]
    blockers = all_blockers(catalog, screen, branches, profile, template)
    routes = []
    for name, points, route_seed in paths:
        samples = curve_samples(points, route_seed)
        visible = [p for p in samples if contains([*ORIGIN, *SIZE], p)]
        routes.append({"name": name, "seed": route_seed, "world_control_points": points, "screen_control_points": [screen_point(p) for p in points], "world_samples": [[round(v, 5) for v in p] for p in samples], "screen_samples": [screen_point(p) for p in samples], "visible_sample_count": len(visible), "center_samples_in_blockers": [{"point": p, "blocker": b["name"]} for p in visible for b in blockers if contains(b["world_rect"], p)]})
    preview = PREVIEW.read_text(encoding="utf-8").split("const PATH_KNOTS :=", 1)[1].split("const SOLID_FOOTPRINTS", 1)[0]
    preview_points = [[float(x), float(y)] for y, x in re.findall(r"Vector2\(([\d.]+), ([\d.]+)\)", preview)]
    west_samples = next(r["screen_samples"] for r in routes if r["name"] == "branch_0")
    row_samples = {str(y): row_intersections(west_samples, y) for y in [0, 32, 60, 100, 120, 180, 240, 288, 300, 340, 360]}
    connector = [[row_samples["288"][0], 288], [290, 288], [500, 288]]
    evidence_ys = list(range(340, 99, -12)) + list(range(112, 289, 12))
    evidence_route = [[row_intersections(west_samples, y)[0], y] for y in evidence_ys]
    evidence_route += connector + [[530, 288]]
    connector_hits = []
    for x in range(math.floor(connector[0][0]), 531):
        world_foot = [x + ORIGIN[0], 288 + ORIGIN[1]]
        connector_hits += [{"screen_foot": [x, 288], "blocker": b["name"]} for b in blockers if contains(b["world_rect"], world_foot)]
    result = {"kind": "planning_geometry_audit_not_runtime_evidence", "camera_origin": ORIGIN, "camera_size": SIZE, "runtime_road_paint_radius": 5.5, "runtime_actor_top_left_to_collision_foot": [12, 33], "district_west_entrance_screen": {"x": 290, "y_min_inclusive": 260, "y_max_exclusive": 316}, "routes": routes, "blockers": blockers, "isolated_preview_path_screen": preview_points, "cautions": ["V28 preview x125..140 is not the runtime west-branch curve.", "Existing tests/runner route points are actor top-left positions; collision checks the offset foot.", "District west opening is free y260..316; a new connecting road is not authored in the existing graph.", "Python reproduces source geometry, but is not a Godot traversal or collision test."], "source_sha256": {str(p.relative_to(ROOT)).replace("\\", "/"): sha256(p.read_bytes()).hexdigest() for p in (CATALOG, SCREEN, PREVIEW, SOURCE)}}
    result.update({"west_curve_row_intersections_screen": row_samples, "proposed_visual_connector_screen": connector, "proposed_connector_status": "New visual road alignment over existing walkable ground; not a pre-existing painted route or canonical state change.", "proposed_connector_blocker_hits": connector_hits, "evidence_route_screen": evidence_route, "evidence_route_coordinate_kind": "Player collision foot, not sprite top-left. y340 north to100, south to288, then east through the existing district opening to x530.", "evidence_route_limit": "This route does not establish either north or south external 32px join."})
    (HERE / "runtime_route_audit.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    base = Image.open(SOURCE).convert("RGBA")
    assert base.size == SIZE
    layer = Image.new("RGBA", SIZE)
    draw = ImageDraw.Draw(layer)
    for b in blockers:
        if b["visible_in_camera"]:
            x, y, w, h = b["screen_rect"]
            draw.rectangle([x, y, x + w - 1, y + h - 1], fill=(230, 40, 45, 62), outline=(255, 80, 85, 220), width=1)
    for route in routes:
        if route["visible_sample_count"]:
            pts = [tuple(p) for p in route["screen_samples"]]
            draw.line(pts, fill=(20, 230, 240, 100), width=11)
            draw.line(pts, fill=(40, 255, 255, 255), width=2)
            draw.line([tuple(p) for p in route["screen_control_points"]], fill=(255, 255, 255, 180), width=1)
    draw.line([tuple(p) for p in preview_points], fill=(255, 185, 30, 230), width=2)
    draw.line([tuple(p) for p in connector], fill=(245, 130, 255, 220), width=2)
    draw.line([(290, 260), (290, 315)], fill=(100, 255, 120, 255), width=4)
    draw.text((302, 265), "WEST OPENING y260..316", fill=(135, 255, 150, 255))
    draw.rectangle((301, 4, 638, 45), fill=(0, 0, 0, 215))
    draw.text((308, 8), "PLANNING ONLY - camera world (390,320)", fill="white")
    draw.text((308, 21), "CYAN runtime paint / WHITE authored points", fill=(60, 255, 255))
    draw.text((308, 34), "GOLD isolated preview / RED collision", fill=(255, 190, 65))
    draw.text((305, 296), "PINK proposed connector, not existing road", fill=(255, 165, 255, 255))
    Image.alpha_composite(base, layer).convert("RGB").save(HERE / "runtime_route_overlay.png")
    visible = [b for b in blockers if b["visible_in_camera"]]
    print(json.dumps({"route_visible_counts": {r["name"]: r["visible_sample_count"] for r in routes}, "visible_blockers": visible, "outputs": ["runtime_route_audit.json", "runtime_route_overlay.png"]}, indent=2))


if __name__ == "__main__":
    main()
