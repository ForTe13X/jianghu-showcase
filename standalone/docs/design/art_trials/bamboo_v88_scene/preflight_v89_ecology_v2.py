"""Static protected-area checks for the single V89 V2 visual revision."""

from __future__ import annotations

import json
from pathlib import Path

import build_v89_ecology_v1 as v1


HERE = Path(__file__).resolve().parent
LAYOUT = HERE / "v89_ecology_v2_layout.json"
RECEIPT = HERE / "v89_ecology_v2_preflight.json"


def protected_floor_hits(polygon: tuple[tuple[float, float], ...]) -> list[tuple[float, float]]:
    hits = []
    for y in range(0, v1.MAP_H + 1, 8):
        for x in range(0, v1.MAP_W + 1, 8):
            point = (x, y)
            if not v1.point_in_polygon(point, polygon):
                continue
            if v1.point_in_polygon(point, v1.CLEARING):
                hits.append(point)
            if any(((x-cx)/rx)**2 + ((y-cy)/ry)**2 < 1 for cx, cy, rx, ry in v1.WATER):
                hits.append(point)
            # S2 V1 proposal must remain pixel-identical under V2 visual art.
            if v1.point_in_polygon(point, v1.ZONES["S2SouthGrove"]["outer"]):
                hits.append(point)
    return hits


def main() -> None:
    data = json.loads(LAYOUT.read_text(encoding="utf-8"))
    routes_raw = json.loads(v1.V4.read_text(encoding="utf-8"))["proposed_route_centerlines"]
    routes_raw["west_loop_inner"] = json.loads(v1.V7.read_text(encoding="utf-8"))["west_loop_inner_centerline"]
    routes = {name: v1.cubic_route(points) for name, points in routes_raw.items()}
    anchors = v1.anchors_from_base()
    report = {"layout": LAYOUT.name, "route_count": len(routes), "anchor_count": len(anchors),
              "s2_policy": "no new V2 mesh enters S2 outer polygon",
              "floor_masses": {}, "understory_bands": {}}
    if len(routes) != 6 or len(anchors) != 9:
        raise ValueError("Base Bamboo route or anchor inventory changed")
    for mass in data["floor_masses"]:
        polygon = tuple(map(tuple, mass["polygon"]))
        hits = protected_floor_hits(polygon)
        if hits:
            raise ValueError(f"{mass['id']} floor intersects C1/water/S2 at {hits[:5]}")
        report["floor_masses"][mass["id"]] = {"vertices": len(polygon),
                                                "protected_hits_on_8px_grid": 0}
    for band in data["understory_bands"]:
        sampled = v1.cubic_route(band["points"])
        half_width = band["width_px"] / 2
        margin = half_width + 8
        route_clearance = min(v1.route_distance(point, routes) - half_width for point in sampled)
        if route_clearance <= v1.ROUTE_SHOULDER:
            raise ValueError(f"{band['id']} visual band enters route shoulder: {route_clearance:.1f}")
        for point in sampled:
            if v1.excluded(point, anchors, routes, radius=margin):
                raise ValueError(f"{band['id']} touches route/water/C1/anchor keep-out at {point}")
            # Treat the full band width as a conservative S2 visual radius.
            if any(v1.point_in_polygon((point[0]+dx, point[1]+dy),
                                       v1.ZONES["S2SouthGrove"]["outer"])
                   for dx in (-margin, 0, margin) for dy in (-margin, 0, margin)):
                raise ValueError(f"{band['id']} touches S2 proposal at {point}")
        report["understory_bands"][band["id"]] = {"samples": len(sampled),
                                                   "width_px": band["width_px"],
                                                   "minimum_route_shoulder_clearance_px": round(route_clearance, 2)}
    RECEIPT.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"V89 V2 preflight: {len(report['floor_masses'])} masses, {len(report['understory_bands'])} connected bands, 6 routes, 9 anchors")
    for name, row in report["understory_bands"].items():
        print(f"  {name}: visible edge >= {row['minimum_route_shoulder_clearance_px']:.1f}px from route center")


if __name__ == "__main__":
    main()
