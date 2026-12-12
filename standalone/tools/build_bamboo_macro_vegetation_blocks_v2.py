"""Build a denser Bamboo macro candidate from the accepted V1 PixelLab art."""

from __future__ import annotations

from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "labs/standalone_qinghe/evidence/bamboo_bezier_layer_v2/biome_blocks"
UNDERSTORY = "res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/source/bamboo_dense_understory_ground_32.png"
BAMBOO = "res://labs/skeleton_lab/assets/bamboo_pass_v1/dense_bamboo.png"
GRASS = "res://labs/skeleton_lab/assets/encounter_tiles/nature/grass_clump_24.png"
MASS_SCENE = "res://labs/skeleton_lab/screens/encounter/components/vegetation_mass_2d.tscn"
GRASS_SCENE = "res://labs/skeleton_lab/screens/encounter/components/grass_cover_patch_2d.tscn"


def vec(x: float, y: float) -> str:
    return f"Vector2({x:.4f}, {y:.4f})"


def ext_resources() -> list[str]:
    return [
        f'[ext_resource type="Texture2D" path="{UNDERSTORY}" id="1_understory"]',
        f'[ext_resource type="PackedScene" path="{MASS_SCENE}" id="2_mass_scene"]',
        f'[ext_resource type="Texture2D" path="{BAMBOO}" id="3_bamboo"]',
        f'[ext_resource type="PackedScene" path="{GRASS_SCENE}" id="4_grass_scene"]',
        f'[ext_resource type="Texture2D" path="{GRASS}" id="5_grass_texture"]',
    ]


def mass(name: str, x: float, y: float, scale: float, flip_h: bool = False, flip_v: bool = False) -> list[str]:
    return [
        f'[node name="{name}" parent="." instance=ExtResource("2_mass_scene")]',
        f'position = {vec(x, y)}',
        'texture = ExtResource("3_bamboo")',
        f'patch_scale = {vec(scale, scale)}',
        f'flip_h = {str(flip_h).lower()}',
        f'flip_v = {str(flip_v).lower()}',
        "",
    ]


def grass(name: str, x: float, y: float, width: float, height: float, count: int, seed: int) -> list[str]:
    return [
        f'[node name="{name}" parent="." instance=ExtResource("4_grass_scene")]',
        f'position = {vec(x, y)}',
        'tuft_texture = ExtResource("5_grass_texture")',
        f'coverage_size = {vec(width, height)}',
        f'tuft_count = {count}',
        f'random_seed = {seed}',
        'minimum_scale = 0.8',
        'maximum_scale = 1.35',
        'z_index = -9',
        "",
    ]


def floor(name: str, radius_x: float, radius_y: float, phase: float) -> list[str]:
    # World-anchored UVs keep the repeated PixelLab ground continuous across blocks.
    import math

    points = []
    uvs = []
    cx, cy = 220.0, 330.0
    for i in range(64):
        angle = math.tau * i / 64
        lobe = 1 + 0.055 * math.sin(angle * 3 + phase) + 0.032 * math.sin(angle * 7 + phase * 2)
        x = cx + math.cos(angle) * radius_x * lobe
        y = cy + math.sin(angle) * radius_y * lobe
        points.append((x - cx, y - cy))
        uvs.append((x, y))
    pack = lambda ps: "PackedVector2Array(" + ", ".join(f"{v:.4f}" for p in ps for v in p) + ")"
    return [
        f'[node name="{name}" type="Polygon2D" parent="."]',
        f"polygon = {pack(points)}",
        f"uv = {pack(uvs)}",
        'texture = ExtResource("1_understory")',
        'texture_filter = 1',
        'texture_repeat = 1',
        'modulate = Color(0.82, 1, 0.76, 0.58)',
        'z_index = -10',
        "",
    ]


def scene(name: str, origin: tuple[int, int], children: list[list[str]]) -> str:
    lines = ["[gd_scene load_steps=6 format=3]", "", *ext_resources(), "", f'[node name="{name}" type="Node2D"]', f"position = {vec(*origin)}", ""]
    for child in children:
        lines.extend(child)
    return "\n".join(lines)


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    scenes = {
        "bamboo_northwest_forest_block.tscn": scene("BambooNorthwestForestBlockV2", (220, 330), [
            floor("ForestFloor", 410, 360, 1.0),
            mass("NorthwestBambooMass", 16, -58, 1.35),
            mass("NorthwestBambooMassSecondary", 140, 100, 1.35, True),
            # Bridges the two old canopy masses toward the district without touching its blocker or route.
            mass("NorthwestBambooMassTertiary", 290, -30, 1.30, False, True),
            grass("WestMeadowCover", 76, 132, 440, 300, 700, 2201),
            # Extends the continuous understory southward while leaving the wetland pool and west route readable.
            grass("NorthwestLowerMeadowCover", -145, 280, 300, 240, 360, 2202),
        ]),
        "bamboo_southwest_wetland_block.tscn": scene("BambooSouthwestWetlandBlockV2", (210, 966), [
            # The V1 polygon's UVs are kept; the candidate changes only the seeded ground cover density.
            grass("SouthWetlandCover", 0, 0, 370, 260, 240, 5502),
        ]),
        "bamboo_northeast_field_block.tscn": scene("BambooNortheastFieldBlockV2", (1530, 244), [
            mass("NortheastBambooMass", 360, -142, 1.32, True),
            grass("NorthFieldCover", 0, 0, 520, 330, 420, 2911),
            grass("NorthFieldEastShoulderCover", -60, 180, 300, 220, 180, 2912),
        ]),
        "bamboo_eastern_ridge_block.tscn": scene("BambooEasternRidgeBlockV2", (1940, 788), [
            grass("EastRidgeCover", 0, 0, 320, 300, 300, 4101),
        ]),
    }
    # Preserve the wetland's already accepted irregular ground polygon verbatim from V1.
    v1 = ROOT / "labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/biome_blocks/bamboo_southwest_wetland_block.tscn"
    wetland = v1.read_text(encoding="utf-8")
    old = 'tuft_count = 180'
    wetland = wetland.replace(old, 'tuft_count = 240').replace('random_seed = 5501', 'random_seed = 5502')
    scenes["bamboo_southwest_wetland_block.tscn"] = wetland.replace("BambooSouthwestWetlandBlock", "BambooSouthwestWetlandBlockV2")
    for filename, content in scenes.items():
        (OUT / filename).write_text(content, encoding="utf-8", newline="\n")
    print(f"Wrote {len(scenes)} V2 PackedScenes to {OUT}; grass tufts: 2200; added one bamboo canopy mass")


if __name__ == "__main__":
    main()
