"""Audit candidate east forest trunk footprints against all V7 route ribbons."""

import json
from pathlib import Path

from check_bamboo_macro_composition_v2_clearance import clearance_hits, sample_curve
from check_bamboo_macro_route_v7 import cubic_segments


ROOT = Path(__file__).resolve().parents[1]
ROUTES = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_COMPOSITION_V4.json"
WEST = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_ROUTE_V7.json"
OUT = ROOT / "docs/design/art_trials/bamboo_v68_east_forest/route_clearance_v68.json"


def main() -> None:
    routes = json.loads(ROUTES.read_text(encoding="utf-8"))["proposed_route_centerlines"]
    routes["west_loop_inner"] = json.loads(WEST.read_text(encoding="utf-8"))["west_loop_inner_centerline"]
    masses = [
        ("NorthBambooA", (1435, 372), (68, 30)),
        ("NorthBambooB", (1565, 397), (64, 28)),
        ("NorthBambooEdge", (1680, 387), (44, 28)),
        ("SouthBambooA", (1370, 892), (64, 28)),
        ("SouthBambooEdge", (1510, 837), (44, 28)),
    ]
    obstacles = [{"name": name,
                  "rect": [center[0] - size[0] / 2, center[1] - size[1] / 2, *size]}
                 for name, center, size in masses]
    checks = []
    for name, points in routes.items():
        samples = list(sample_curve(cubic_segments(points)))
        hits = clearance_hits(samples, obstacles, 24.0, 24.0)
        checks.append({"route": name, "sample_count": len(samples), "48px_ribbon_clear": not hits,
                       "hits": hits})
    report = {"status": "static diagnostic; native physics and moving-camera occlusion require review",
              "new_instanced_masses": len(masses), "routes": checks,
              "all_clear": all(row["48px_ribbon_clear"] for row in checks)}
    OUT.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"all_clear": report["all_clear"],
                      "routes": [(row["route"], row["48px_ribbon_clear"]) for row in checks]}))
    if not report["all_clear"]:
        raise SystemExit("V68 mass footprint intersects route ribbon")


if __name__ == "__main__":
    main()
