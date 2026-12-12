"""Check proposed V2 Bézier centerlines against live scene blockers."""
from __future__ import annotations

import json
import math
import argparse
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
AUDIT = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_LAYOUT_AUDIT_V1.json"
PLAN = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_COMPOSITION_V2.json"
OUT = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_COMPOSITION_V2_CLEARANCE.json"
SAMPLE_SPACING = 2.0
PLAYER_HALF_WIDTH = 6.0
PLAYER_HALF_HEIGHT = 3.0
MOVE_MARGIN = 2.0
ROAD_WIDTH = 64.0
ROAD_SURFACE_WIDTH = 24.0
VEGETATION_MASS_COLLIDERS = [
    {"name": "MacroVegetation/NorthwestBambooMass", "center": [236.0, 344.0], "size": [64.0, 32.0]},
    {"name": "MacroVegetation/NorthwestBambooMassSecondary", "center": [360.0, 502.0], "size": [64.0, 32.0]},
    {"name": "MacroVegetation/SouthwestBambooMass", "center": [270.0, 1120.0], "size": [64.0, 32.0]},
    {"name": "MacroVegetation/NortheastBambooMass", "center": [1890.0, 174.0], "size": [64.0, 32.0]},
    {"name": "MacroVegetation/NorthwestBambooMassTertiary", "center": [510.0, 372.0], "size": [64.0, 32.0]},
]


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
    for mass in VEGETATION_MASS_COLLIDERS:
        x, y = mass["center"]
        width, height = mass["size"]
        result.append({"name": mass["name"], "rect": [x - width / 2, y - height / 2, width, height]})
    return result


def sample_curve(segments: list[list[list[float]]]):
    for segment_index, (p0, p1, p2, p3) in enumerate(segments):
        length_estimate = math.dist(p0, p1) + math.dist(p1, p2) + math.dist(p2, p3)
        steps = max(1, math.ceil(length_estimate / SAMPLE_SPACING))
        for i in range(steps + 1):
            t = i / steps
            u = 1.0 - t
            x = u**3 * p0[0] + 3 * u**2 * t * p1[0] + 3 * u * t**2 * p2[0] + t**3 * p3[0]
            y = u**3 * p0[1] + 3 * u**2 * t * p1[1] + 3 * u * t**2 * p2[1] + t**3 * p3[1]
            yield segment_index, x, y


def clearance_hits(points, blockers, half_x, half_y):
    hits: dict[str, dict] = {}
    for segment_index, x, y in points:
        for obstacle in blockers:
            ox, oy, width, height = obstacle["rect"]
            if ox - half_x <= x <= ox + width + half_x and oy - half_y <= y <= oy + height + half_y:
                entry = hits.setdefault(obstacle["name"], {"segment_indices": set(), "sample_count": 0})
                entry["segment_indices"].add(segment_index)
                entry["sample_count"] += 1
    return [
        {"obstacle": name, "segment_indices": sorted(hit["segment_indices"]), "sample_count": hit["sample_count"]}
        for name, hit in sorted(hits.items())
    ]


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--plan", type=Path, default=PLAN)
    parser.add_argument("--output", type=Path, default=OUT)
    parser.add_argument("--road-width", type=float, default=ROAD_WIDTH)
    args = parser.parse_args()
    audit = json.loads(AUDIT.read_text(encoding="utf-8"))
    plan = json.loads(args.plan.read_text(encoding="utf-8"))
    blockers = obstacles(audit)
    results = []
    all_routes = dict(plan["proposed_bezier_segments"])
    for name, segments in all_routes.items():
        samples = list(sample_curve(segments))
        movement_hits = clearance_hits(samples, blockers, PLAYER_HALF_WIDTH + MOVE_MARGIN, PLAYER_HALF_HEIGHT + MOVE_MARGIN)
        mesh_hits = clearance_hits(samples, blockers, args.road_width / 2.0, args.road_width / 2.0)
        road_hits = clearance_hits(samples, blockers, ROAD_SURFACE_WIDTH / 2.0, ROAD_SURFACE_WIDTH / 2.0)
        results.append({
            "route": name,
            "sample_count": len(samples),
            "clear_for_player_collider": not movement_hits,
            "player_clearance_hits": movement_hits,
            "ribbon_shoulders_underlap_props": bool(mesh_hits),
            "mesh_shoulders_underlap": mesh_hits,
            "24px_road_surface_clear_of_blockers": not road_hits,
            "road_surface_overlaps": road_hits,
        })
    report = {
        "status": "static geometry diagnostic only; not Godot physics or gameplay evidence",
        "collision_model": {
            "player_foot_collider_size": [2 * PLAYER_HALF_WIDTH, 2 * PLAYER_HALF_HEIGHT],
            "movement_margin_px": MOVE_MARGIN,
            "ribbon_width_px": args.road_width,
            "embedded_road_surface_width_px": ROAD_SURFACE_WIDTH,
            "sample_spacing_px": SAMPLE_SPACING,
        },
        "checked_obstacle_count": len(blockers),
        "routes": results,
    }
    args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"output": str(args.output), "obstacle_count": len(blockers), "routes": results}, ensure_ascii=False))


if __name__ == "__main__":
    main()
