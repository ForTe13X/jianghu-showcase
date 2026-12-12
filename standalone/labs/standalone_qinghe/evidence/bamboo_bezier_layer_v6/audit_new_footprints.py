"""Check V6 rooted bamboo rectangles against every V4 Bezier road centerline."""

import json
import math
from pathlib import Path


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
ROUTES = ROOT / "docs/design/QINGHE_BAMBOO_MACRO_COMPOSITION_V4.json"
FOOTPRINTS = [
    ("SouthwestDenseBamboo", (410, 712), (68, 30)),
    ("EastForestEdgeBamboo", (590, 692), (44, 28)),
    ("WetlandEdgeBamboo", (195, 782), (44, 28)),
]
REQUIRED_CLEARANCE = 30.0  # 24px half ribbon plus 6px actor foot margin.


def cubic(a, b, c, d, t):
    u = 1.0 - t
    return tuple(u**3 * a[i] + 3*u*u*t*b[i] + 3*u*t*t*c[i] + t**3*d[i] for i in (0, 1))


def samples(raw):
    points = [tuple(float(v) for v in point) for point in raw]
    for i, a in enumerate(points[:-1]):
        d = points[i+1]
        previous = points[max(i-1, 0)]
        following = points[min(i+1, len(points)-1)]
        out = tuple((following[k]-previous[k])/6 for k in (0, 1))
        next_following = points[min(i+2, len(points)-1)]
        next_in = tuple(-(next_following[k]-a[k])/6 for k in (0, 1))
        b = tuple(a[k]+out[k] for k in (0, 1))
        c = tuple(d[k]+next_in[k] for k in (0, 1))
        steps = max(100, math.ceil(math.dist(a, d) / 1.5))
        for j in range(steps+1):
            yield cubic(a, b, c, d, j/steps)


def aabb_distance(point, center, size):
    dx = max(abs(point[0]-center[0])-size[0]/2, 0)
    dy = max(abs(point[1]-center[1])-size[1]/2, 0)
    return math.hypot(dx, dy)


routes = json.loads(ROUTES.read_text(encoding="utf-8"))["proposed_route_centerlines"]
report = {"source": str(ROUTES.relative_to(ROOT)).replace("\\", "/"),
          "required_clearance_px": REQUIRED_CLEARANCE, "footprints": []}
for name, center, size in FOOTPRINTS:
    distances = {route: round(min(aabb_distance(point, center, size) for point in samples(raw)), 2)
                 for route, raw in routes.items()}
    closest = min(distances.values())
    report["footprints"].append({"name": name, "center": center, "size": size,
                                 "distance_to_route_px": distances,
                                 "minimum_px": closest, "clear": closest > REQUIRED_CLEARANCE})
report["all_clear"] = all(item["clear"] for item in report["footprints"])
(HERE / "new_footprint_clearance.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
print(json.dumps(report, indent=2))
if not report["all_clear"]:
    raise SystemExit("V6 new rooted footprint violates candidate road clearance")
