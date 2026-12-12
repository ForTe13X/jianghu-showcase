"""Keep V18 roots fixed while testing a third PixelLab tree silhouette."""

from __future__ import annotations

import json
import math
import random
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
SOURCE = HERE / "temple_forest_fringe_v18.json"
PINE = "temple_wind_pine_128x192.png"


def scene_text(trees: list[dict], root_name: str) -> str:
    lines = [
        "[gd_scene load_steps=5 format=3]", "",
        '[ext_resource type="PackedScene" path="res://labs/skeleton_lab/screens/encounter/components/world_prop.tscn" id="1_prop"]',
        '[ext_resource type="Texture2D" path="res://docs/design/art_trials/temple_v1_macro/temple_mountain_fir_128x192.png" id="2_fir"]',
        '[ext_resource type="Texture2D" path="res://docs/design/art_trials/temple_v1_macro/temple_dark_cypress_128x192.png" id="3_cypress"]',
        f'[ext_resource type="Texture2D" path="res://docs/design/art_trials/temple_v1_macro/{PINE}" id="4_pine"]',
        "", f'[node name="{root_name}" type="Node2D"]',
        "y_sort_enabled = true", "texture_filter = 1", "",
    ]
    for index, tree in enumerate(trees):
        kind = tree["kind"]
        resource_id = {"fir": "2_fir", "cypress": "3_cypress", "pine": "4_pine"}[kind]
        lines.extend([
            f'[node name="{tree["patch"]}_{index:02d}" parent="." instance=ExtResource("1_prop")]',
            f'position = Vector2({tree["x"]}, {tree["y"]})',
            *(['modulate = Color(1, 0.94, 0.81, 1)'] if kind == "pine" else []),
            f'texture = ExtResource("{resource_id}")',
            f'sprite_offset = Vector2(-64, {-171 if kind == "pine" else -180})',
            'footprints = Array[Rect2]([Rect2(-20, -13, 40, 17)])',
            "",
        ])
    return "\n".join(lines)


def choose_full(trees: list[dict]) -> list[dict]:
    result = [dict(tree) for tree in trees]
    rng = random.Random(2750)
    for patch in sorted({tree["patch"] for tree in result}):
        candidates = [index for index, tree in enumerate(result)
                      if tree["patch"] == patch and tree["kind"] == "cypress"]
        target = len(candidates) // 2
        if not target:
            continue
        selected = [rng.choice(candidates)]
        while len(selected) < target:
            remaining = [index for index in candidates if index not in selected]
            best = max(remaining, key=lambda index: (
                min(math.dist((result[index]["x"], result[index]["y"]),
                              (result[other]["x"], result[other]["y"]))
                    for other in selected), -index))
            selected.append(best)
        for index in selected:
            result[index]["kind"] = "pine"
    return result


def save(name: str, trees: list[dict], source_report: dict) -> None:
    root = "TempleForestFringeV19Sample" if name == "sample" else "TempleForestFringeV19"
    stem = "temple_forest_fringe_v19_sample" if name == "sample" else "temple_forest_fringe_v19"
    (HERE / f"{stem}.tscn").write_text(scene_text(trees, root), encoding="utf-8")
    report = {
        "source": SOURCE.name,
        "tree_count": len(trees),
        "kind_counts": dict(Counter(tree["kind"] for tree in trees)),
        "patch_counts": dict(Counter(tree["patch"] for tree in trees)),
        "roots_unchanged": all((a["x"], a["y"]) == (b["x"], b["y"])
                               for a, b in zip(source_report["trees"], trees)),
        "minimum_route_centerline_clearance": source_report["minimum_route_centerline_clearance"],
        "minimum_anchor_clearance": source_report["minimum_anchor_clearance"],
        "minimum_tree_base_spacing": source_report["minimum_tree_base_spacing"],
        "trees": trees,
    }
    (HERE / f"{stem}.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(stem, {key: value for key, value in report.items() if key != "trees"})


def main() -> None:
    source = json.loads(SOURCE.read_text(encoding="utf-8"))
    trees = source["trees"]
    sample = [dict(tree) for tree in trees]
    assert sample[79]["kind"] == "cypress" and sample[79]["patch"] == "WestApproach"
    sample[79]["kind"] = "pine"
    save("sample", sample, source)
    save("full", choose_full(trees), source)


if __name__ == "__main__":
    main()
