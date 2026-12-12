"""Check proposal centerlines against live scene footprints; never changes runtime."""
from __future__ import annotations

import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
AUDIT = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_LAYOUT_AUDIT_V1.json"
PLAN = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_ROUTE_TOPOLOGY_PROPOSAL_V1.json"
OUT = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_ROUTE_CLEARANCE_CHECK_V1.json"
PLAYER_HALF_WIDTH = 6.0
PLAYER_HALF_HEIGHT = 3.0
EXTRA_MARGIN = 2.0
SAMPLE_SPACING = 2.0


def obstacles(audit: dict) -> list[dict]:
    result = []
    for prop in audit["props"]:
        for rect in prop["footprints"]:
            x, y = prop["position"]
            ox, oy, w, h = rect
            result.append({"name": prop["name"], "rect": [x + ox, y + oy, w, h]})
    for blocker in audit["district_blockers"]:
        x, y = blocker["position"]
        w, h = blocker["size"]
        result.append({"name": f"DistrictBlockers/{blocker['name']}", "rect": [x - w / 2, y - h / 2, w, h]})
    return result


def segment_samples(a: list[float], b: list[float]):
    distance = math.dist(a, b)
    steps = max(1, math.ceil(distance / SAMPLE_SPACING))
    for i in range(steps + 1):
        t = i / steps
        yield a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t


def main() -> None:
    audit = json.loads(AUDIT.read_text(encoding="utf-8"))
    plan = json.loads(PLAN.read_text(encoding="utf-8"))
    blockers = obstacles(audit)
    results = []
    for route_name, points in plan["routes"].items():
        hits: dict[str, dict] = {}
        for segment_index, (start, end) in enumerate(zip(points, points[1:])):
            for x, y in segment_samples(start, end):
                for obstacle in blockers:
                    ox, oy, w, h = obstacle["rect"]
                    if (ox - PLAYER_HALF_WIDTH - EXTRA_MARGIN <= x <= ox + w + PLAYER_HALF_WIDTH + EXTRA_MARGIN
                            and oy - PLAYER_HALF_HEIGHT - EXTRA_MARGIN <= y <= oy + h + PLAYER_HALF_HEIGHT + EXTRA_MARGIN):
                        entry = hits.setdefault(obstacle["name"], {"segment_indices": set(), "sample_count": 0})
                        entry["segment_indices"].add(segment_index)
                        entry["sample_count"] += 1
        results.append({
            "route": route_name,
            "points": points,
            "clear_of_static_footprints": not hits,
            "hits": [
                {"obstacle": name, "segment_indices": sorted(item["segment_indices"]), "sample_count": item["sample_count"]}
                for name, item in sorted(hits.items())
            ],
        })
    report = {
        "status": "static geometry diagnostic only; not Godot physics or gameplay evidence",
        "collision_model": {
            "player_foot_collider_size": [2 * PLAYER_HALF_WIDTH, 2 * PLAYER_HALF_HEIGHT],
            "additional_clearance_margin_px": EXTRA_MARGIN,
            "segment_sample_spacing_px": SAMPLE_SPACING,
        },
        "checked_obstacle_count": len(blockers),
        "routes": results,
    }
    OUT.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"output": str(OUT), "obstacle_count": len(blockers), "routes": results}, ensure_ascii=False))


if __name__ == "__main__":
    main()
