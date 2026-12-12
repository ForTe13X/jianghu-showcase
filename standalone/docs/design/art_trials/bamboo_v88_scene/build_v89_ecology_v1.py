"""Author the opt-in V89 ecology PackedScenes without starting Godot.

This produces explicit Polygon2D and instanced Sprite2D/StaticBody2D nodes that
are visible in the editor.  It never mutates the V88 baseline or the normal map.
The placement receipt is a static preflight, not a physics or visual verdict.
"""

from __future__ import annotations

import json
import math
import random
import re
from pathlib import Path


HERE = Path(__file__).resolve().parent
PROJECT = HERE.parents[3]
V4 = PROJECT / "docs/design/QINGHE_BAMBOO_MACRO_COMPOSITION_V4.json"
V7 = PROJECT / "docs/design/QINGHE_BAMBOO_MACRO_ROUTE_V7.json"
BASE = PROJECT / "labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn"
OUT_SCENE = HERE / "bamboo_v89_ecology_v1.tscn"
OUT_CANDIDATE = HERE / "bamboo_pass_v89_ecology_v1.tscn"
OUT_RECEIPT = HERE / "v89_ecology_layout_v1.json"

MAP_W, MAP_H = 2048, 1152
ROUTE_SHOULDER = 36.0
ANCHOR_NAMES = (
    "talk", "explore", "forage", "engage", "trail_clue", "wild_forage",
    "field_forage", "wild_engage", "hidden_cache",
)
WATER = ((190, 895, 150, 105), (1260, 710, 155, 105))
CLEARING = ((675, 655), (845, 650), (875, 785), (685, 795), (650, 748))

# Ground overlaps only in the west/south woodland.  The shared seams are behind
# the west loop and water art, with irregular edges rather than a straight stamp.
ZONES = {
    "W1WestForest": {
        "outer": ((0, 30), (215, 35), (410, 60), (600, 100), (765, 145),
                  (850, 220), (830, 340), (790, 455), (700, 520),
                  (575, 545), (420, 500), (255, 570), (0, 550)),
        "inner": ((0, 80), (190, 70), (400, 100), (580, 130), (730, 170),
                  (800, 250), (790, 360), (740, 465), (570, 495),
                  (410, 460), (250, 525), (0, 500)),
        "outer_modulate": "Color(0.72, 0.96, 0.76, 0.10)",
        "inner_modulate": "Color(0.72, 0.97, 0.76, 0.18)",
        "grass_count": 180,
        "grass_seed": 8901,
        "clusters": ((110, 175), (330, 310), (660, 285), (510, 465), (145, 515)),
        "shrubs": ((126, 505, 0.78), (285, 495, 0.74), (555, 470, 0.83),
                   (715, 458, 0.70)),
        "mass": (742, 350, 1.00),
    },
    "S1WetlandEdge": {
        "outer": ((0, 515), (220, 535), (350, 580), (430, 670),
                  (445, 790), (410, 900), (370, 1010), (455, 1152),
                  (0, 1152)),
        "inner": ((0, 570), (205, 585), (320, 620), (380, 700),
                  (400, 790), (365, 885), (330, 1000), (410, 1152),
                  (0, 1152)),
        "outer_modulate": "Color(0.66, 0.94, 0.84, 0.09)",
        "inner_modulate": "Color(0.66, 0.94, 0.84, 0.16)",
        "grass_count": 130,
        "grass_seed": 8902,
        "clusters": ((95, 650), (300, 690), (345, 850), (105, 1050), (340, 1100)),
        "shrubs": ((130, 615, 0.75), (302, 666, 0.72), (380, 1055, 0.72)),
        "mass": (340, 720, 1.00),
    },
    "S2SouthGrove": {
        "outer": ((375, 1120), (500, 1080), (570, 960), (645, 905),
                  (800, 900), (920, 935), (965, 1000), (950, 1152),
                  (375, 1152)),
        "inner": ((500, 1152), (550, 1050), (630, 960), (730, 930),
                  (850, 935), (910, 1000), (920, 1152)),
        "outer_modulate": "Color(0.70, 1, 0.76, 0.10)",
        "inner_modulate": "Color(0.70, 1, 0.76, 0.18)",
        "grass_count": 140,
        "grass_seed": 8903,
        "clusters": ((565, 1090), (665, 990), (815, 985), (850, 1090)),
        "shrubs": ((510, 1105, 0.70), (610, 1065, 0.79),
                   (830, 978, 0.78), (875, 1090, 0.74)),
        "mass": (755, 1020, 1.00),
    },
}


def number(value: float) -> str:
    return f"{value:.3f}".rstrip("0").rstrip(".")


def vector(x: float, y: float) -> str:
    return f"Vector2({number(x)}, {number(y)})"


def packed_vectors(points: tuple[tuple[float, float], ...]) -> str:
    return "PackedVector2Array(" + ", ".join(number(v) for p in points for v in p) + ")"


def point_in_polygon(point: tuple[float, float], polygon: tuple[tuple[float, float], ...]) -> bool:
    x, y = point
    inside = False
    for (x1, y1), (x2, y2) in zip(polygon, polygon[1:] + polygon[:1]):
        if (y1 > y) != (y2 > y):
            crossing = (x2 - x1) * (y - y1) / (y2 - y1) + x1
            if x < crossing:
                inside = not inside
    return inside


def distance(a: tuple[float, float], b: tuple[float, float]) -> float:
    return math.hypot(a[0] - b[0], a[1] - b[1])


def point_segment_distance(p: tuple[float, float], a: tuple[float, float],
                           b: tuple[float, float]) -> float:
    dx, dy = b[0] - a[0], b[1] - a[1]
    length_sq = dx * dx + dy * dy
    if length_sq == 0:
        return distance(p, a)
    t = max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / length_sq))
    return distance(p, (a[0] + t * dx, a[1] + t * dy))


def cubic_route(points: list[list[float]]) -> list[tuple[float, float]]:
    """Sample the exact V4/V7 (following - previous)/6 cubic handle rule."""
    pairs = [(float(x), float(y)) for x, y in points]
    tangents = []
    for i in range(len(pairs)):
        prev, next_ = pairs[max(0, i - 1)], pairs[min(len(pairs) - 1, i + 1)]
        tangents.append(((next_[0] - prev[0]) / 6, (next_[1] - prev[1]) / 6))
    samples = []
    for i, (p0, p3) in enumerate(zip(pairs, pairs[1:])):
        p1 = (p0[0] + tangents[i][0], p0[1] + tangents[i][1])
        p2 = (p3[0] - tangents[i + 1][0], p3[1] - tangents[i + 1][1])
        steps = max(8, math.ceil(distance(p0, p3) / 5))
        for j in range(steps + 1):
            t = j / steps
            q = 1 - t
            samples.append((q**3 * p0[0] + 3*q*q*t*p1[0] + 3*q*t*t*p2[0] + t**3*p3[0],
                            q**3 * p0[1] + 3*q*q*t*p1[1] + 3*q*t*t*p2[1] + t**3*p3[1]))
    return samples


def route_distance(p: tuple[float, float], routes: dict[str, list[tuple[float, float]]]) -> float:
    return min(point_segment_distance(p, a, b)
               for samples in routes.values() for a, b in zip(samples, samples[1:]))


def anchors_from_base() -> dict[str, tuple[float, float]]:
    source = BASE.read_text(encoding="utf-8")
    pattern = re.compile(r'\[node name="([^"]+)" parent="ActionAnchors"[^\]]*\]\s*'
                         r'position = Vector2\(([-\d.]+),\s*([-\d.]+)\)', re.MULTILINE)
    found = {name: (float(x), float(y)) for name, x, y in pattern.findall(source)}
    if set(found) != set(ANCHOR_NAMES):
        raise ValueError(f"Bamboo anchor IDs changed: {sorted(found)}")
    if 'position = Vector2(978, 691)' not in source:
        raise ValueError("Bamboo spawn moved")
    return found


def excluded(point: tuple[float, float], anchors: dict[str, tuple[float, float]],
             routes: dict[str, list[tuple[float, float]]], *, radius: float) -> bool:
    x, y = point
    if not (0 <= x <= MAP_W and 0 <= y <= MAP_H):
        return True
    if route_distance(point, routes) < ROUTE_SHOULDER + radius:
        return True
    if any(distance(point, anchor) < 58 + radius for anchor in anchors.values()):
        return True
    if distance(point, (978, 691)) < 60 + radius:
        return True
    if any(((x-cx)/(rx+radius))**2 + ((y-cy)/(ry+radius))**2 < 1
           for cx, cy, rx, ry in WATER):
        return True
    if 650-radius < x < 875+radius and 650-radius < y < 795+radius:
        # Conservative bounding box around the C1 polygon.
        return True
    return False


def scatter_grass(zone: dict, anchors: dict, routes: dict) -> list[tuple[float, float, float]]:
    rng = random.Random(zone["grass_seed"])
    selected = []
    attempts = 0
    while len(selected) < zone["grass_count"] and attempts < zone["grass_count"] * 500:
        attempts += 1
        cx, cy = rng.choice(zone["clusters"])
        x, y = rng.gauss(cx, 110), rng.gauss(cy, 85)
        point = (x, y)
        if not point_in_polygon(point, zone["outer"]):
            continue
        if excluded(point, anchors, routes, radius=18):
            continue
        scale = rng.uniform(0.78, 1.24)
        selected.append((round(x, 2), round(y, 2), round(scale, 3)))
    if len(selected) != zone["grass_count"]:
        raise ValueError(f"Only {len(selected)}/{zone['grass_count']} grass points fit")
    return selected


def scene_header() -> list[str]:
    return [
        "[gd_scene load_steps=5 format=3]", "",
        '[ext_resource type="Texture2D" path="res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/source/bamboo_dense_understory_ground_32.png" id="1_floor"]',
        '[ext_resource type="PackedScene" path="res://docs/design/art_trials/bamboo_v88_scene/grass_clump_v89.tscn" id="2_grass"]',
        '[ext_resource type="PackedScene" path="res://docs/design/art_trials/bamboo_v88_scene/low_cover_swatch_v89.tscn" id="3_cover"]',
        '[ext_resource type="PackedScene" path="res://docs/design/art_trials/bamboo_v88_scene/rooted_bamboo_mass_v89.tscn" id="4_mass"]',
        "", '[node name="BambooV89EcologyV1" type="Node2D"]', "",
    ]


def write_components() -> None:
    (HERE / "grass_clump_v89.tscn").write_text(
        '[gd_scene load_steps=2 format=3]\n\n'
        '[ext_resource type="Texture2D" path="res://labs/skeleton_lab/assets/encounter_tiles/nature/grass_clump_24.png" id="1_grass"]\n\n'
        '[node name="GrassClumpV89" type="Sprite2D"]\ntexture = ExtResource("1_grass")\n'
        'texture_filter = 1\nz_index = -9\n', encoding="utf-8")
    (HERE / "low_cover_swatch_v89.tscn").write_text(
        '[gd_scene load_steps=2 format=3]\n\n'
        '[ext_resource type="Texture2D" path="res://labs/skeleton_lab/assets/bamboo_pass_v1/low_forest_edge.png" id="1_cover"]\n\n'
        '[node name="LowCoverSwatchV89" type="Sprite2D"]\ntexture = ExtResource("1_cover")\n'
        'texture_filter = 1\nz_index = -9\n', encoding="utf-8")
    (HERE / "rooted_bamboo_mass_v89.tscn").write_text(
        '[gd_scene load_steps=3 format=3]\n\n'
        '[ext_resource type="Texture2D" path="res://labs/skeleton_lab/assets/bamboo_pass_v1/dense_bamboo.png" id="1_bamboo"]\n\n'
        '[sub_resource type="RectangleShape2D" id="1_foot"]\nsize = Vector2(64, 32)\n\n'
        '[node name="RootedBambooMassV89" type="Node2D"]\n\n'
        '[node name="Canopy" type="Sprite2D" parent="."]\ntexture = ExtResource("1_bamboo")\n'
        'texture_filter = 1\nz_index = -8\n\n'
        '[node name="TrunkFootprint" type="StaticBody2D" parent="."]\n'
        'position = Vector2(0, 72)\n\n'
        '[node name="CollisionShape2D" type="CollisionShape2D" parent="TrunkFootprint"]\n'
        'shape = SubResource("1_foot")\n', encoding="utf-8")


def build() -> None:
    routes_raw = json.loads(V4.read_text(encoding="utf-8"))["proposed_route_centerlines"]
    routes_raw["west_loop_inner"] = json.loads(V7.read_text(encoding="utf-8"))["west_loop_inner_centerline"]
    routes = {name: cubic_route(points) for name, points in routes_raw.items()}
    if len(routes) != 6:
        raise ValueError(f"Expected 6 existing Bézier corridors, got {sorted(routes)}")
    anchors = anchors_from_base()
    lines = scene_header()
    receipt = {"status": "static placement preflight; native visual, physics, and action QA pending",
               "inherits": "bamboo_pass_v88_candidate.tscn", "scene_size": [MAP_W, MAP_H],
               "shoulder_px": ROUTE_SHOULDER, "routes": sorted(routes),
               "anchors": {name: list(anchors[name]) for name in ANCHOR_NAMES},
               "spawn": [978, 691], "zones": {}}
    for name, zone in ZONES.items():
        lines.extend([f'[node name="{name}" type="Node2D" parent="."]', ""])
        for layer in ("outer", "inner"):
            polygon = zone[layer]
            if any(not (0 <= x <= MAP_W and 0 <= y <= MAP_H) for x, y in polygon):
                raise ValueError(f"{name} ground outside map")
            node_name = "ForestFloorOuter" if layer == "outer" else "ForestFloorInner"
            lines.extend([
                f'[node name="{node_name}" type="Polygon2D" parent="{name}"]',
                f"polygon = {packed_vectors(polygon)}",
                f"uv = {packed_vectors(polygon)}",
                'texture = ExtResource("1_floor")', "texture_filter = 1", "texture_repeat = 1",
                f'modulate = {zone[layer + "_modulate"]}', "z_index = -10", "",
            ])
        lines.extend([f'[node name="Grass" type="Node2D" parent="{name}"]', ""])
        grass = scatter_grass(zone, anchors, routes)
        for i, (x, y, scale) in enumerate(grass, 1):
            lines.extend([
                f'[node name="Grass_{i:03}" parent="{name}/Grass" instance=ExtResource("2_grass")]',
                f"position = {vector(x, y)}", f"scale = {vector(scale, scale)}", "",
            ])
        lines.extend([f'[node name="LowCover" type="Node2D" parent="{name}"]', ""])
        shrub_report = []
        for i, (x, y, scale) in enumerate(zone["shrubs"], 1):
            if not point_in_polygon((x, y), zone["outer"]):
                raise ValueError(f"{name} cover outside zone at {(x, y)}")
            # Use the image half-diagonal as a conservative visible-art radius.
            if excluded((x, y), anchors, routes, radius=104*scale):
                raise ValueError(f"{name} cover conflicts with exclusion at {(x, y)}")
            lines.extend([
                f'[node name="Cover_{i:02}" parent="{name}/LowCover" instance=ExtResource("3_cover")]',
                f"position = {vector(x, y)}", f"scale = {vector(scale, scale)}", "",
            ])
            shrub_report.append([x, y, scale])
        x, y, scale = zone["mass"]
        foot_center = (x, y + 72 * scale)
        foot_half_diagonal = math.hypot(32 * scale, 16 * scale)
        conservative_clearance = route_distance(foot_center, routes) - foot_half_diagonal
        if conservative_clearance <= ROUTE_SHOULDER:
            raise ValueError(f"{name} rooted foot enters ±36 route shoulder: {conservative_clearance:.1f}")
        if excluded(foot_center, anchors, routes, radius=foot_half_diagonal):
            raise ValueError(f"{name} rooted foot conflicts with protected area")
        lines.extend([
            f'[node name="RootedMass" parent="{name}" instance=ExtResource("4_mass")]',
            f"position = {vector(x, y)}", f"scale = {vector(scale, scale)}", "",
        ])
        receipt["zones"][name] = {
            "outer_polygon": [list(p) for p in zone["outer"]],
            "inner_polygon": [list(p) for p in zone["inner"]],
            "grass_clumps": len(grass), "low_cover_swatches": shrub_report,
            "rooted_mass": {"position": [x, y], "scale": scale,
                            "foot_center": list(foot_center), "foot_size": [64*scale, 32*scale],
                            "conservative_route_clearance_px": round(conservative_clearance, 2)},
        }
    write_components()
    OUT_SCENE.write_text("\n".join(lines), encoding="utf-8")
    OUT_CANDIDATE.write_text(
        '[gd_scene load_steps=3 format=3]\n\n'
        '[ext_resource type="PackedScene" path="res://docs/design/art_trials/bamboo_v88_scene/bamboo_pass_v88_candidate.tscn" id="1_v88"]\n'
        '[ext_resource type="PackedScene" path="res://docs/design/art_trials/bamboo_v88_scene/bamboo_v89_ecology_v1.tscn" id="2_ecology"]\n\n'
        '[node name="BambooPassV89EcologyV1" instance=ExtResource("1_v88")]\n\n'
        '[node name="BambooV89EcologyV1" parent="." instance=ExtResource("2_ecology")]\n',
        encoding="utf-8")
    OUT_RECEIPT.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    print(f"V89 ecology: {sum(z['grass_clumps'] for z in receipt['zones'].values())} grass, "
          f"{sum(len(z['low_cover_swatches']) for z in receipt['zones'].values())} low-cover, "
          f"{len(ZONES)} rooted masses")
    for name, zone in receipt["zones"].items():
        print(f"  {name}: rooted route clearance >= {zone['rooted_mass']['conservative_route_clearance_px']:.1f}px")


if __name__ == "__main__":
    build()
