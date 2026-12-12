"""Generate inspectable vegetation PackedScenes for the Bamboo macro study."""

from __future__ import annotations

import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/biome_blocks"
UNDERSTORY = "res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/source/bamboo_dense_understory_ground_32.png"
BAMBOO = "res://labs/skeleton_lab/assets/bamboo_pass_v1/dense_bamboo.png"
GRASS = "res://labs/skeleton_lab/assets/encounter_tiles/nature/grass_clump_24.png"
MASS_SCENE = "res://labs/skeleton_lab/screens/encounter/components/vegetation_mass_2d.tscn"
GRASS_SCENE = "res://labs/skeleton_lab/screens/encounter/components/grass_cover_patch_2d.tscn"


def vector(value: tuple[float, float]) -> str:
    return f"Vector2({value[0]:.4f}, {value[1]:.4f})"


def packed_points(points: list[tuple[float, float]]) -> str:
    values = ", ".join(f"{value:.4f}" for point in points for value in point)
    return f"PackedVector2Array({values})"


def organic_floor(center: tuple[float, float], radius: tuple[float, float], phase: float) -> tuple[list[tuple[float, float]], list[tuple[float, float]]]:
    cx, cy = center
    rx, ry = radius
    local: list[tuple[float, float]] = []
    uv: list[tuple[float, float]] = []
    for index in range(64):
        angle = math.tau * index / 64
        lobe = 1 + 0.055 * math.sin(angle * 3 + phase) + 0.032 * math.sin(angle * 7 + phase * 2)
        x = min(2048, max(0, cx + math.cos(angle) * rx * lobe))
        y = min(1152, max(0, cy + math.sin(angle) * ry * lobe))
        local.append((x - cx, y - cy))
        uv.append((x, y))
    return local, uv


def floor_node(name: str, center: tuple[float, float], radius: tuple[float, float], phase: float) -> list[str]:
    local, uv = organic_floor(center, radius, phase)
    return [
        f'[node name="{name}" type="Polygon2D" parent="."]',
        f'polygon = {packed_points(local)}',
        f'uv = {packed_points(uv)}',
        'texture = ExtResource("1_understory")',
        'texture_filter = 1',
        'texture_repeat = 1',
        'modulate = Color(0.82, 1, 0.76, 0.58)',
        'z_index = -10',
        "",
    ]


def mass_node(name: str, local_position: tuple[float, float], scale: float, flip_h: bool, flip_v: bool) -> list[str]:
    return [
        f'[node name="{name}" parent="." instance=ExtResource("2_mass_scene")]',
        f'position = {vector(local_position)}',
        'texture = ExtResource("3_bamboo")',
        f'patch_scale = {vector((scale, scale))}',
        f'flip_h = {str(flip_h).lower()}',
        f'flip_v = {str(flip_v).lower()}',
        "",
    ]


def grass_node(name: str, local_position: tuple[float, float], area: tuple[float, float], count: int, seed: int) -> list[str]:
    return [
        f'[node name="{name}" parent="." instance=ExtResource("4_grass_scene")]',
        f'position = {vector(local_position)}',
        'tuft_texture = ExtResource("5_grass_texture")',
        f'coverage_size = {vector(area)}',
        f'tuft_count = {count}',
        f'random_seed = {seed}',
        'minimum_scale = 0.8',
        'maximum_scale = 1.35',
        'z_index = -8',
        "",
    ]


def build_scene(name: str, origin: tuple[float, float], children: list[list[str]]) -> str:
    lines = [
        "[gd_scene load_steps=6 format=3]",
        "",
        f'[ext_resource type="Texture2D" path="{UNDERSTORY}" id="1_understory"]',
        f'[ext_resource type="PackedScene" path="{MASS_SCENE}" id="2_mass_scene"]',
        f'[ext_resource type="Texture2D" path="{BAMBOO}" id="3_bamboo"]',
        f'[ext_resource type="PackedScene" path="{GRASS_SCENE}" id="4_grass_scene"]',
        f'[ext_resource type="Texture2D" path="{GRASS}" id="5_grass_texture"]',
        "",
        f'[node name="{name}" type="Node2D"]',
        f'position = {vector(origin)}',
        "",
    ]
    for child in children:
        lines.extend(child)
    return "\n".join(lines)


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    scenes = {
        "bamboo_northwest_forest_block.tscn": build_scene(
            "BambooNorthwestForestBlock",
            (220, 330),
            [
                floor_node("ForestFloor", (220, 330), (410, 360), 1.0),
                mass_node("NorthwestBambooMass", (16, -58), 1.35, False, False),
                mass_node("NorthwestBambooMassSecondary", (140, 100), 1.35, True, False),
                grass_node("WestMeadowCover", (76, 132), (350, 250), 220, 1301),
            ],
        ),
        "bamboo_southwest_wetland_block.tscn": build_scene(
            "BambooSouthwestWetlandBlock",
            (210, 966),
            [
                floor_node("WetlandUnderstory", (210, 966), (300, 240), 2.4),
                mass_node("SouthwestBambooMass", (60, 82), 1.20, False, True),
                grass_node("SouthWetlandCover", (0, 0), (370, 260), 180, 5501),
            ],
        ),
        "bamboo_northeast_field_block.tscn": build_scene(
            "BambooNortheastFieldBlock",
            (1530, 244),
            [
                mass_node("NortheastBambooMass", (360, -142), 1.32, True, False),
                grass_node("NorthFieldCover", (0, 0), (390, 260), 260, 2909),
            ],
        ),
        "bamboo_eastern_ridge_block.tscn": build_scene(
            "BambooEasternRidgeBlock",
            (1940, 788),
            [grass_node("EastRidgeCover", (0, 0), (190, 230), 140, 4099)],
        ),
    }
    for filename, content in scenes.items():
        (OUT / filename).write_text(content, encoding="utf-8", newline="\n")
    print(f"Wrote {len(scenes)} biome PackedScenes to {OUT}")


if __name__ == "__main__":
    main()
