"""Audit the proposed V7 west loop against current scene and candidate mass footprints."""

import json
from pathlib import Path

from check_bamboo_macro_composition_v2_clearance import (
    MOVE_MARGIN,
    PLAYER_HALF_HEIGHT,
    PLAYER_HALF_WIDTH,
    clearance_hits,
    obstacles,
    sample_curve,
)


ROOT = Path(__file__).resolve().parents[1]
AUDIT = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_LAYOUT_AUDIT_V1.json"
V4 = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_COMPOSITION_V4.json"
V7 = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_ROUTE_V7.json"
OUT = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_ROUTE_V7_CLEARANCE.json"


def cubic_segments(points):
    segments = []
    for i, start in enumerate(points[:-1]):
        end = points[i + 1]
        before = points[max(i - 1, 0)]
        following = points[min(i + 1, len(points) - 1)]
        next_following = points[min(i + 2, len(points) - 1)]
        out = [(following[k] - before[k]) / 6 for k in (0, 1)]
        incoming = [-(next_following[k] - start[k]) / 6 for k in (0, 1)]
        segments.append([start,
                         [start[k] + out[k] for k in (0, 1)],
                         [end[k] + incoming[k] for k in (0, 1)],
                         end])
    return segments


def main():
    audit = json.loads(AUDIT.read_text(encoding="utf-8"))
    plan4 = json.loads(V4.read_text(encoding="utf-8"))
    plan7 = json.loads(V7.read_text(encoding="utf-8"))
    blockers = obstacles(audit)
    for name, center, size in [
        ("V7/SouthwestDenseBamboo", (390, 822), (68, 30)),
        ("V7/EastForestEdgeBamboo", (550, 812), (44, 28)),
        ("V7/WetlandEdgeBamboo", (195, 782), (44, 28)),
    ]:
        blockers.append({"name": name, "rect": [center[0] - size[0]/2,
                                                   center[1] - size[1]/2,
                                                   size[0], size[1]]})
    routes = dict(plan4["proposed_route_centerlines"])
    routes["west_loop_inner"] = plan7["west_loop_inner_centerline"]
    results = []
    for name, points in routes.items():
        samples = list(sample_curve(cubic_segments(points)))
        movement_hits = clearance_hits(samples, blockers, PLAYER_HALF_WIDTH + MOVE_MARGIN,
                                       PLAYER_HALF_HEIGHT + MOVE_MARGIN)
        ribbon_hits = clearance_hits(samples, blockers, 24.0, 24.0)
        road_hits = clearance_hits(samples, blockers, 12.0, 12.0)
        results.append({
            "route": name,
            "sample_count": len(samples),
            "player_clear": not movement_hits,
            "player_hits": movement_hits,
            "48px_ribbon_clear": not ribbon_hits,
            "ribbon_hits": ribbon_hits,
            "24px_road_core_clear": not road_hits,
            "road_core_hits": road_hits,
        })
    report = {
        "status": "static V7 geometry diagnostic; gameplay movement and visual alignment require separate evidence",
        "source_audit": str(AUDIT.relative_to(ROOT)).replace("\\", "/"),
        "base_routes": str(V4.relative_to(ROOT)).replace("\\", "/"),
        "v7_route": str(V7.relative_to(ROOT)).replace("\\", "/"),
        "blocker_count": len(blockers),
        "new_v7_bamboo_footprint_count": 3,
        "sample_spacing_px": 2,
        "routes": results,
        "all_player_clear": all(r["player_clear"] for r in results),
        "all_ribbons_clear": all(r["48px_ribbon_clear"] for r in results),
        "all_road_cores_clear": all(r["24px_road_core_clear"] for r in results),
    }
    OUT.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"blockers": len(blockers),
                      "summary": [(r["route"], r["player_clear"], r["48px_ribbon_clear"], r["24px_road_core_clear"]) for r in results]}, ensure_ascii=False))
    if not (report["all_player_clear"] and report["all_ribbons_clear"] and report["all_road_cores_clear"]):
        raise SystemExit("V7 route has static clearance failures")


if __name__ == "__main__":
    main()
