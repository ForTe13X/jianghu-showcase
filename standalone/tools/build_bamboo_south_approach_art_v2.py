"""Bake a native-size Bamboo approach sprite from the approved PixelLab dirt tile."""
from __future__ import annotations

import hashlib
import json
import math
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
ATLAS = ROOT / "labs/skeleton_lab/assets/encounter_tiles/qinghe_path_32_atlas.png"
OUT = ROOT / "labs/skeleton_lab/assets/encounter_tiles/bamboo_south_approach_route_v2.png"
META = ROOT / "labs/skeleton_lab/assets/encounter_tiles/bamboo_south_approach_route_v2.json"

WORLD = (2048, 1152)
PATH_TILE = 32
ROAD_TILE_INDEX = 17
RADIUS = 5.5
POINTS = [
    (480, 795), (604, 797), (672, 822), (736, 842), (800, 850),
    (856, 832), (904, 800), (930, 768),
]


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def posmod(value: int, divisor: int) -> int:
    return value % divisor


def sample_curve(a, b, c, d):
    tangent_b = ((c[0] - a[0]) * 0.32, (c[1] - a[1]) * 0.32)
    tangent_c = ((d[0] - b[0]) * 0.32, (d[1] - b[1]) * 0.32)
    count = max(1, math.ceil(math.dist(b, c) / 3.0))
    for step in range(count + 1):
        t = step / count
        t2, t3 = t * t, t * t * t
        h00 = 2 * t3 - 3 * t2 + 1
        h10 = t3 - 2 * t2 + t
        h01 = -2 * t3 + 3 * t2
        h11 = t3 - t2
        yield (
            h00 * b[0] + h10 * tangent_b[0] + h01 * c[0] + h11 * tangent_c[0],
            h00 * b[1] + h10 * tangent_b[1] + h01 * c[1] + h11 * tangent_c[1],
        )


def main() -> None:
    atlas = Image.open(ATLAS).convert("RGBA")
    source = (atlas.crop((5 * PATH_TILE, 2 * PATH_TILE, 6 * PATH_TILE, 3 * PATH_TILE)))
    output = Image.new("RGBA", WORLD, (0, 0, 0, 0))
    px, src = output.load(), source.load()

    for i in range(len(POINTS) - 1):
        a = POINTS[max(i - 1, 0)]
        b = POINTS[i]
        c = POINTS[i + 1]
        d = POINTS[min(i + 2, len(POINTS) - 1)]
        for center_x, center_y in sample_curve(a, b, c, d):
            x0, y0 = math.floor(center_x - RADIUS), math.floor(center_y - RADIUS)
            for y in range(max(0, y0), min(WORLD[1], y0 + 12)):
                for x in range(max(0, x0), min(WORLD[0], x0 + 12)):
                    if (x + 0.5 - center_x) ** 2 + (y + 0.5 - center_y) ** 2 > RADIUS**2:
                        continue
                    px[x, y] = src[posmod(x, PATH_TILE), posmod(y, PATH_TILE)]

    OUT.parent.mkdir(parents=True, exist_ok=True)
    output.save(OUT, optimize=True)
    metadata = {
        "status": "visual study only; gameplay-scale layout review rejected for normal runtime integration on 2026-09-29",
        "source_atlas": str(ATLAS.relative_to(ROOT)).replace("\\", "/"),
        "source_atlas_sha256": sha(ATLAS),
        "pixellab_provenance": {
            "tool": "PixelLab path-kit",
            "job_id": "07ca4181-ab02-49ee-8464-34fdf43a5cdf",
            "seed": 2409242,
            "tile_index": ROAD_TILE_INDEX,
            "tile_size": [32, 32],
            "project_manifest": "labs/skeleton_lab/assets/encounter_tiles/PIXELLAB_PROVENANCE.md",
        },
        "world_size": list(WORLD),
        "path_radius_px": RADIUS,
        "centerline_world_points": POINTS,
        "bake_method": "Cubic Hermite interpolation, 3px maximum sample spacing; 11px circular mask; source pixel sampled at native scale and world-space phase from PixelLab atlas tile 17, matching SkeletonLegacyEncounterView._stamp_native_road.",
        "route_scope": "west-loop branch (480,795) to Bamboo district south trail endpoint (930,768); the landmark covers the continuation inside its boundary.",
        "output_sha256": sha(OUT),
    }
    META.write_text(json.dumps(metadata, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()

