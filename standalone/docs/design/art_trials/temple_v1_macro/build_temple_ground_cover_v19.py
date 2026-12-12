"""Deterministic, noncolliding PixelLab foliage clustered at V19 forest roots."""

from __future__ import annotations

import json
import math
import random
from pathlib import Path

HERE = Path(__file__).resolve().parent
FOREST = HERE / "temple_forest_fringe_v19.json"
SCENE = HERE / "temple_ground_cover_v19.tscn"
REPORT = HERE / "temple_ground_cover_v19.json"


def main() -> None:
    forest = json.loads(FOREST.read_text(encoding="utf-8"))
    rng = random.Random(2751)
    lines = [
        "[gd_scene load_steps=3 format=3]", "",
        '[ext_resource type="Texture2D" path="res://docs/design/art_trials/temple_v1_macro/temple_fern_clump_a_64.png" id="1_fern"]',
        '[ext_resource type="Texture2D" path="res://docs/design/art_trials/temple_v1_macro/temple_fern_clump_b_64.png" id="2_grass"]',
        "", '[node name="TempleGroundCoverV19" type="Node2D"]',
        "z_index = -10", "texture_filter = 1", "",
    ]
    placements = []
    for tree_index, tree in enumerate(forest["trees"]):
        for clump_index in range(3):
            angle = rng.uniform(0, math.tau)
            distance = rng.uniform(20, 43)
            x = round(tree["x"] + math.cos(angle) * distance, 1)
            y = round(tree["y"] + math.sin(angle) * distance * 0.62, 1)
            variant = "fern" if rng.random() < 0.55 else "grass"
            scale = round(rng.uniform(0.72, 1.06), 3)
            opacity = round(rng.uniform(0.67, 0.86), 3)
            item = {"tree": tree_index, "patch": tree["patch"], "x": x, "y": y,
                    "variant": variant, "scale": scale, "opacity": opacity}
            placements.append(item)
            lines.extend([
                f'[node name="Clump_{tree_index:02d}_{clump_index}" type="Sprite2D" parent="."]',
                f"position = Vector2({x}, {y})",
                f"modulate = Color(1, 1, 1, {opacity})",
                f"scale = Vector2({scale}, {scale})",
                f'texture = ExtResource("{"1_fern" if variant == "fern" else "2_grass"}")',
                "",
            ])
    SCENE.write_text("\n".join(lines), encoding="utf-8")
    report = {
        "source": FOREST.name,
        "pixel_lab_job": "55714bc4-67a9-40b8-b3fa-fe4dc44e297e",
        "seed": 2751,
        "collision": "none",
        "z_index": -10,
        "clump_count": len(placements),
        "placements": placements,
    }
    REPORT.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"{SCENE.name}: {len(placements)} clumps near {len(forest['trees'])} roots")


if __name__ == "__main__":
    main()
