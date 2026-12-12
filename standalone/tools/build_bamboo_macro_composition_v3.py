"""Derive a route-clearance V3 candidate from V2 without changing canonical map data."""

from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_COMPOSITION_V2.json"
OUT = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_COMPOSITION_V3.json"


def bezier_segments(points: list[list[float]]) -> list[list[list[float]]]:
    segments = []
    for index, (start, end) in enumerate(zip(points, points[1:])):
        previous = points[max(index - 1, 0)]
        following = points[min(index + 2, len(points) - 1)]
        tangent_start = [(points[index + 1][axis] - previous[axis]) / 6.0 for axis in range(2)]
        tangent_end = [(following[axis] - points[index][axis]) / 6.0 for axis in range(2)]
        segments.append([
            start,
            [start[0] + tangent_start[0], start[1] + tangent_start[1]],
            [end[0] - tangent_end[0], end[1] - tangent_end[1]],
            end,
        ])
    return segments


def main() -> None:
    data = json.loads(SOURCE.read_text(encoding="utf-8"))
    routes = data["proposed_route_centerlines"]
    # Dog-leg the district hub east/north of the east_bamboo trunk footprint.
    routes["district_hub"][1] = [990, 415]
    # Pass south of the cache base; retain a broad, clear approach around it.
    routes["east_exploration_loop"][10] = [1700, 950]
    data["proposed_bezier_segments"] = {
        name: bezier_segments(points) for name, points in routes.items()
    }
    data["status"] = "candidate route/material layout; V3 widens clearance around existing Bamboo props; not canonical runtime data"
    data["revision_notes"] = [
        "Derived from the V2 macro composition proposal; only two centerline waypoints changed.",
        "District hub waypoint (970,425) moved to (990,415) to clear east_bamboo.",
        "East loop waypoint (1700,930) moved to (1700,950) to clear the rocky cache footprint.",
        "Visual Bézier ribbon width is 48px for this candidate; collision and navigation remain separately owned by the map.",
    ]
    OUT.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"Wrote {OUT}")


if __name__ == "__main__":
    main()
