"""Deterministic, editor-visible Temple forest trial from two PixelLab tree sources."""

from __future__ import annotations

import json
import math
import random
from pathlib import Path

HERE = Path(__file__).resolve().parent
RNG = random.Random(2733)
TREE_GAP = 62.0
ROUTE_CLEARANCE = 94.0
ANCHOR_CLEARANCE = 112.0

# Legacy Temple branches are authored in 64px cells. The south connector is
# the separate V1 Bezier road; these points approximate its swept centerline.
ROUTES = [
    [(768, 0), (768, 192), (768, 640), (800, 972), (800, 1152)],
    [(768, 128), (320, 128), (320, 320), (384, 320), (384, 768),
     (512, 768), (512, 960), (768, 960)],
    [(768, 128), (1472, 128), (1472, 320), (1536, 320),
     (1536, 960), (768, 960)],
    [(1024, 768), (1018, 833), (930, 870), (853, 893),
     (800, 972), (800, 1152)],
]
ANCHORS = [(370, 250), (770, 910), (1722, 978)]
PATCHES = [
    ("WestFringe", (442, 268, 673, 778), 19),
    ("EastFringe", (1373, 274, 1505, 818), 14),
    ("NorthWood", (836, 150, 1370, 363), 19),
    ("SouthWood", (1040, 833, 1465, 1120), 19),
    ("OuterWest", (68, 422, 261, 1080), 16),
]


def segment_distance(point: tuple[float, float], a: tuple[float, float],
                     b: tuple[float, float]) -> float:
    vx, vy = b[0] - a[0], b[1] - a[1]
    t = max(0.0, min(1.0, ((point[0] - a[0]) * vx + (point[1] - a[1]) * vy)
                           / max(1.0, vx * vx + vy * vy)))
    return math.dist(point, (a[0] + t * vx, a[1] + t * vy))


def route_distance(point: tuple[float, float]) -> float:
    return min(segment_distance(point, a, b) for route in ROUTES
               for a, b in zip(route, route[1:]))


def valid(point: tuple[float, float], accepted: list[dict]) -> bool:
    x, y = point
    if 680 <= x <= 1368 and 384 <= y <= 768:
        return False
    if route_distance(point) < ROUTE_CLEARANCE:
        return False
    if min(math.dist(point, anchor) for anchor in ANCHORS) < ANCHOR_CLEARANCE:
        return False
    return all(math.dist(point, (tree["x"], tree["y"])) >= TREE_GAP
               for tree in accepted)


def generate() -> list[dict]:
    trees: list[dict] = []
    for name, (x0, y0, x1, y1), target in PATCHES:
        count = 0
        for _ in range(5000):
            if count >= target:
                break
            point = (float(RNG.randint(x0, x1)), float(RNG.randint(y0, y1)))
            if not valid(point, trees):
                continue
            trees.append({"patch": name, "x": int(point[0]), "y": int(point[1]),
                          "kind": "fir" if len(trees) % 3 == 0 else "cypress"})
            count += 1
    return trees


def scene_text(trees: list[dict]) -> str:
    lines = [
        "[gd_scene load_steps=4 format=3]", "",
        '[ext_resource type="PackedScene" path="res://labs/skeleton_lab/screens/encounter/components/world_prop.tscn" id="1_prop"]',
        '[ext_resource type="Texture2D" path="res://docs/design/art_trials/temple_v1_macro/temple_mountain_fir_128x192.png" id="2_fir"]',
        '[ext_resource type="Texture2D" path="res://docs/design/art_trials/temple_v1_macro/temple_dark_cypress_128x192.png" id="3_cypress"]',
        "", '[node name="TempleForestFringeV17" type="Node2D"]',
        'y_sort_enabled = true', 'texture_filter = 1', "",
    ]
    for index, tree in enumerate(trees):
        lines += [
            f'[node name="{tree["patch"]}_{index:02d}" parent="." instance=ExtResource("1_prop")]',
            f'position = Vector2({tree["x"]}, {tree["y"]})',
            f'texture = ExtResource("{("2_fir" if tree["kind"] == "fir" else "3_cypress")}")',
            'sprite_offset = Vector2(-64, -180)',
            'footprints = Array[Rect2]([Rect2(-20, -13, 40, 17)])',
            "",
        ]
    return "\n".join(lines)


def main() -> None:
    trees = generate()
    report = {
        "seed": 2733,
        "count": len(trees),
        "counts_by_patch": {name: sum(t["patch"] == name for t in trees)
                            for name, _, _ in PATCHES},
        "minimum_route_centerline_clearance": round(min(route_distance((t["x"], t["y"]))
                                                        for t in trees), 2),
        "minimum_anchor_clearance": round(min(math.dist((t["x"], t["y"]), a)
                                              for t in trees for a in ANCHORS), 2),
        "minimum_tree_base_spacing": round(min(math.dist((a["x"], a["y"]),
                                                    (b["x"], b["y"]))
                                               for i, a in enumerate(trees)
                                               for b in trees[i + 1:]), 2),
        "trees": trees,
    }
    (HERE / "temple_forest_fringe_v17.tscn").write_text(scene_text(trees), encoding="utf-8")
    (HERE / "temple_forest_fringe_v17.json").write_text(
        json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print({k: v for k, v in report.items() if k != "trees"})


if __name__ == "__main__":
    main()
