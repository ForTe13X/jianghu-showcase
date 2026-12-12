"""Make a terrain-only district layout reference for PixelLab, not runtime art."""

import hashlib
import json
import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
SIZE = (688, 384)
DISTRICT_WORLD_ORIGIN = (680, 384)
ACTOR_MARGIN = 6
ROAD_WIDTH = 32
ROLES = {
    1: ("open_moss", "#475447"),
    2: ("shaded_forest_floor", "#354e3b"),
    3: ("wet_soil", "#4d473d"),
    4: ("slate_water", "#3c5a62"),
    5: ("worn_road_shoulder", "#625039"),
    6: ("compacted_road", "#765b3e"),
}
# Current BambooDistrictLandmark blocker rectangles expressed in district-local pixels.
BLOCKERS = {
    "northwest_forest": (0, 0, 174, 196),
    "southwest_forest": (0, 252, 184, 384),
    "pavilion": (432, 12, 650, 144),
    "east_water_landmark": (500, 238, 688, 384),
    "central_stones": (326, 224, 430, 332),
}
ROUTES = {
    "west_entrance": [(0, 224), (95, 221), (185, 225), (270, 222)],
    "north_spine": [(270, 222), (320, 177), (331, 104), (309, 49), (250, 0)],
    "east_approach": [(270, 222), (352, 190), (454, 186), (570, 179), (688, 190)],
    "south_exit": [(270, 222), (244, 278), (230, 326), (230, 384)],
}


def curve_points(anchors):
    """Sample the same tangent convention used by the Godot V4 Curve2D."""
    output = []
    for index, start in enumerate(anchors[:-1]):
        end = anchors[index + 1]
        previous = anchors[max(index - 1, 0)]
        following = anchors[min(index + 1, len(anchors) - 1)]
        next_following = anchors[min(index + 2, len(anchors) - 1)]
        out = [(following[k] - previous[k]) / 6 for k in (0, 1)]
        handle_in = [-(next_following[k] - start[k]) / 6 for k in (0, 1)]
        p1 = [start[k] + out[k] for k in (0, 1)]
        p2 = [end[k] + handle_in[k] for k in (0, 1)]
        steps = max(80, math.ceil(math.dist(start, end)))
        for step in range(steps + 1):
            t = step / steps
            u = 1 - t
            output.append(tuple(
                u**3 * start[k] + 3*u*u*t*p1[k] + 3*u*t*t*p2[k] + t**3*end[k]
                for k in (0, 1)
            ))
    return output


def rect_distance(point, rect):
    x0, y0, x1, y1 = rect
    return math.hypot(max(x0 - point[0], 0, point[0] - x1),
                      max(y0 - point[1], 0, point[1] - y1))


def save_sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


labels = Image.new("L", SIZE, 1)
draw = ImageDraw.Draw(labels)
# Shaded ground covers the baked object's old footprints as a common terrain plane.
draw.polygon([(0, 0), (188, 0), (221, 72), (186, 172), (147, 198),
              (0, 199)], fill=2)
draw.polygon([(0, 252), (184, 246), (231, 275), (205, 384), (0, 384)], fill=2)
draw.polygon([(235, 0), (420, 0), (413, 90), (354, 138), (276, 104)], fill=2)
draw.polygon([(624, 0), (688, 0), (688, 222), (648, 201), (633, 116)], fill=2)
draw.polygon([(0, 356), (56, 338), (110, 355), (138, 384), (0, 384)], fill=3)

# The old southeast water needs to be ground-owned, with a separate wet-bank rim.
wet_bank = [(485, 247), (530, 224), (584, 237), (640, 218), (688, 232),
            (688, 384), (492, 384), (472, 340), (501, 300)]
water = [(528, 259), (567, 250), (604, 261), (651, 239), (688, 256),
         (688, 384), (529, 384), (511, 338), (540, 310)]
draw.polygon(wet_bank, fill=3)
draw.polygon(water, fill=4)
# Small damp pockets echo the master without baking stones, reeds or raised banks.
draw.polygon([(131, 149), (181, 141), (208, 157), (187, 184), (140, 189)], fill=3)
draw.polygon([(437, 139), (467, 137), (488, 149), (478, 165), (443, 169)], fill=3)
draw.polygon([(422, 335), (463, 328), (482, 346), (465, 367), (429, 361)], fill=3)

route_samples = {name: curve_points(points) for name, points in ROUTES.items()}
for points in route_samples.values():
    draw.line(points, fill=5, width=44, joint="curve")
for points in route_samples.values():
    draw.line(points, fill=6, width=ROAD_WIDTH, joint="curve")

label_array = np.asarray(labels)
assert set(np.unique(label_array)) == set(ROLES), "Every material role must appear"
rgb = np.zeros((SIZE[1], SIZE[0], 3), dtype=np.uint8)
for role, (_, color) in ROLES.items():
    rgb[label_array == role] = tuple(bytes.fromhex(color[1:]))
Image.fromarray(rgb).save(HERE / "district_material_plan.png")
labels.save(HERE / "district_material_labels.png")

master_path = ROOT / "labs/skeleton_lab/assets/encounter_tiles/bamboo_wilderness_688x384.png"
master = Image.open(master_path).convert("RGB")
master.resize((344, 192), Image.Resampling.NEAREST).save(HERE / "district_style_reference_half.png")
overlay = Image.blend(master, Image.fromarray(rgb), 0.46)
review = Image.new("RGB", (SIZE[0] * 2, SIZE[1] + 30), "#151e1a")
review.paste(master, (0, 30))
review.paste(overlay, (SIZE[0], 30))
ink = ImageDraw.Draw(review)
ink.text((8, 9), "CURRENT BAKED DISTRICT MASTER", fill="#f0e4c3")
ink.text((SIZE[0] + 8, 9), "PROPOSED TERRAIN OWNERSHIP - PLANNING ONLY", fill="#f0e4c3")
review.save(HERE / "district_material_review.png")

clearance_review = Image.fromarray(rgb).convert("RGBA")
clearance_ink = ImageDraw.Draw(clearance_review, "RGBA")
for name, rect in BLOCKERS.items():
    clearance_ink.rectangle(rect, outline=(237, 91, 83, 255), width=2)
    clearance_ink.text((rect[0] + 3, rect[1] + 3), name, fill=(242, 218, 196, 255))
for route, points in route_samples.items():
    for point in points[::28]:
        x, y = point
        clearance_ink.ellipse((x-2, y-2, x+2, y+2), fill=(255, 243, 207, 255))
clearance_review.convert("RGB").save(HERE / "district_clearance_review.png")

clearance = {}
for route, points in route_samples.items():
    by_blocker = {name: round(min(rect_distance(p, rect) for p in points), 2)
                  for name, rect in BLOCKERS.items()}
    clearance[route] = by_blocker
minimum = min(v for values in clearance.values() for v in values.values())
required = ROAD_WIDTH / 2 + ACTOR_MARGIN
report = {
    "status": "planning geometry and terrain-role map; no runtime edit",
    "size": SIZE,
    "district_world_origin": DISTRICT_WORLD_ORIGIN,
    "master_source": str(master_path.relative_to(ROOT)).replace("\\", "/"),
    "master_sha256": save_sha(master_path),
    "material_roles": {str(k): {"name": v[0], "color": v[1],
                                "pixels": int((label_array == k).sum())} for k, v in ROLES.items()},
    "routes_local": ROUTES,
    "blockers_local": BLOCKERS,
    "road_core_width": ROAD_WIDTH,
    "required_centerline_to_blocker_distance": required,
    "route_blocker_distance": clearance,
    "minimum_distance": round(minimum, 2),
    "clear": minimum > required,
    "image_sha256": {name: save_sha(HERE / name) for name in
                     ("district_material_plan.png", "district_material_labels.png", "district_material_review.png", "district_style_reference_half.png", "district_clearance_review.png")},
}
(HERE / "district_material_plan.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
print(json.dumps({"minimum_distance": report["minimum_distance"], "required": required,
                  "clear": report["clear"], "role_pixels": {v[0]: report["material_roles"][str(k)]["pixels"]
                                                            for k, v in ROLES.items()}}, indent=2))
if not report["clear"]:
    raise SystemExit("District material-plan route overlaps an existing blocker")
