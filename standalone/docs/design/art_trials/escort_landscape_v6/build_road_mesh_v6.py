"""Build bounded union geometry for the V3 Bézier road textures.

The approved V3 alpha textures still own visible edge detail. This file only
replaces their full-map quads with one non-overlapping mesh per visual layer.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw
from shapely.geometry import LineString, box
from shapely.ops import unary_union

HERE = Path(__file__).resolve().parent
V3 = HERE.parent / "escort_roof_mask_v3"
sys.path.insert(0, str(V3))
from build_road_union_v3 import sampled_routes  # noqa: E402
WORLD = (2048, 1152)
ROUTE_WIDTHS = {
    "undercoat": {"west": 108, "east": 104, "south": 104, "west_cap": 84},
    "core": {"west": 69, "east": 65, "south": 67, "west_cap": 50},
}
BLUR_PADDING = {"undercoat": 36, "core": 16}


def make_polygon(routes: dict, widths: dict, pad: int) -> list[list[float]]:
    union = unary_union([
        LineString(points).buffer(widths[name] / 2 + pad, resolution=8)
        for name, points in routes.items()
    ])
    clipped = union.intersection(box(0, 0, *WORLD)).simplify(0.8, preserve_topology=True)
    assert clipped.geom_type == "Polygon", clipped.geom_type
    assert not clipped.interiors, "Road union unexpectedly contains a hole"
    return [[round(x, 3), round(y, 3)] for x, y in list(clipped.exterior.coords)[:-1]]


def uncovered_alpha(layer: str, polygon: list[list[float]]) -> int:
    alpha = Image.open(V3 / f"escort_road_{layer}_v3.png").getchannel("A")
    assert alpha.size == WORLD
    coverage = Image.new("1", WORLD, 0)
    ImageDraw.Draw(coverage).polygon([tuple(point) for point in polygon], fill=1)
    a = alpha.load()
    c = coverage.load()
    return sum(a[x, y] > 0 and not c[x, y] for y in range(WORLD[1]) for x in range(WORLD[0]))


def main() -> None:
    routes = sampled_routes()
    polygons = {
        layer: make_polygon(routes, widths, BLUR_PADDING[layer])
        for layer, widths in ROUTE_WIDTHS.items()
    }
    uncovered = {layer: uncovered_alpha(layer, polygon) for layer, polygon in polygons.items()}
    assert all(value == 0 for value in uncovered.values()), uncovered
    data = {"world_size": list(WORLD), "polygons": polygons}
    (HERE / "road_mesh_geometry_v6.json").write_text(json.dumps(data, separators=(",", ":")) + "\n", encoding="utf-8")
    receipt = {
        "source": "V3 Bézier route samples and unioned alpha textures",
        "layer_vertices": {name: len(points) for name, points in polygons.items()},
        "uncovered_nonzero_alpha_pixels": uncovered,
        "collision_added": False,
    }
    (HERE / "road_mesh_receipt_v6.json").write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    main()
