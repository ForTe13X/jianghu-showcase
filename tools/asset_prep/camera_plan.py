"""Plan one shared-scale, four-view perspective rig. No engines or ML models.

The supplied bounds are an author declaration, not a geometry inspection.
Blender/NeRF camera convention: Z-up world, camera -Z forward and +Y up.
"""
from __future__ import annotations

import argparse
import hashlib
import itertools
import json
import math
from pathlib import Path
import re

FOV_DEGREES = 20.0
FRAME_PADDING = 1.1
RESOLUTION = 1024
VIEWS = (("front", (0.0, -1.0, 0.0), (1.0, 0.0, 0.0)),
         ("left", (1.0, 0.0, 0.0), (0.0, 1.0, 0.0)),
         ("back", (0.0, 1.0, 0.0), (-1.0, 0.0, 0.0)),
         ("right", (-1.0, 0.0, 0.0), (0.0, -1.0, 0.0)))


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def corners(bounds):
    return list(itertools.product(*zip(bounds[:3], bounds[3:])))


def validate_bounds(bounds):
    if len(bounds) != 6 or any(isinstance(v, bool) or not isinstance(v, (int, float))
                               or not math.isfinite(v) for v in bounds):
        raise ValueError("bounds require six finite numbers: min XYZ, max XYZ")
    spans = [bounds[i + 3] - bounds[i] for i in range(3)]
    if min(spans) < 0 or max(spans) <= 0 or not all(math.isfinite(v) for v in spans):
        raise ValueError("bounds must be ordered and have a nonzero finite extent")


def build_plan(bounds):
    """Fit every bounding-box corner, including perspective depth, in all views.

    One affine normalization is shared by all cameras. Unlike independently
    cropping silhouettes, this preserves relative dimensions across views.
    """
    validate_bounds(bounds)
    center = [(bounds[i] / 2.0 + bounds[i + 3] / 2.0) for i in range(3)]
    points = [tuple(p[i] - center[i] for i in range(3)) for p in corners(bounds)]
    tangent = math.tan(math.radians(FOV_DEGREES) / 2.0)
    distance = FRAME_PADDING * 0.5 / tangent
    limit = 1.0 / FRAME_PADDING
    # |scale*x| <= limit*tan(fov/2)*(distance-scale*depth_toward_camera).
    denominator = max(max(abs(dot(p, right)), abs(p[2])) + limit * tangent * dot(p, back)
                      for _, back, right in VIEWS for p in points)
    scale = limit * tangent * distance / denominator
    if not math.isfinite(scale) or scale <= 0:
        raise ValueError("bounds are outside supported numeric range")
    normalized = [[v * scale for v in p] for p in points]
    transform = [[scale if i == j else 0.0 for j in range(4)] for i in range(4)]
    transform[3][3] = 1.0
    for i in range(3):
        transform[i][3] = -scale * center[i]
    if not all(math.isfinite(v) for row in transform for v in row):
        raise ValueError("normalization transform is outside supported numeric range")
    frames = []
    for name, back, right in VIEWS:
        up = (0.0, 0.0, 1.0)
        matrix = [[right[i], up[i], back[i], distance * back[i]] for i in range(3)]
        matrix.append([0.0, 0.0, 0.0, 1.0])
        projected = []
        for p in normalized:
            depth = distance - dot(p, back)
            if depth <= 0:
                raise ValueError("normalization placed geometry behind a camera")
            projected.append([dot(p, right) / (depth * tangent), p[2] / (depth * tangent)])
        extent = max(abs(v) for p in projected for v in p)
        if not math.isfinite(extent) or extent > limit + 1e-10:
            raise ValueError("computed rig failed the perspective bounds check")
        frames.append({"view": name, "file_path": name + ".png", "transform_matrix": matrix,
                       "projected_bounds_ndc": [min(p[0] for p in projected), min(p[1] for p in projected),
                                                max(p[0] for p in projected), max(p[1] for p in projected)]})
    return {"schema_version": 1, "status": "PLANNED_NOT_RENDERED",
            "coordinate_system": "Z_UP_FRONT_MINUS_Y_CAMERA_MINUS_Z_UP_Y",
            "projection": "PERSPECTIVE", "resolution": [RESOLUTION, RESOLUTION],
            "camera_angle_x": math.radians(FOV_DEGREES), "mesh_scale": 1.0,
            "frame_padding": FRAME_PADDING, "distance": distance,
            "bounds_source": "AUTHOR_SUPPLIED_NOT_GEOMETRY_VERIFIED", "source_bounds": list(bounds),
            "source_to_normalized": transform, "shared_uniform_scale": scale, "frames": frames}


def pin_file(path):
    path = Path(path).resolve(strict=True)
    if not path.is_file():
        raise ValueError("source must be an existing file")
    digest = hashlib.sha256()
    size = 0
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            size += len(chunk)
            digest.update(chunk)
    return {"path": str(path), "bytes": size, "sha256": digest.hexdigest()}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--asset-id", required=True)
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--bounds", nargs=6, type=float, required=True, metavar=("MIN_X", "MIN_Y", "MIN_Z", "MAX_X", "MAX_Y", "MAX_Z"))
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    try:
        if not re.fullmatch(r"[a-z][a-z0-9_]{0,63}", args.asset_id):
            raise ValueError("asset-id must use lowercase ASCII letters, digits and underscores")
        plan = build_plan(args.bounds)
        source = pin_file(args.source)
        plan.update(asset_id=args.asset_id, source=source, producer=pin_file(__file__))
        payload = json.dumps(plan, ensure_ascii=False, indent=2, allow_nan=False) + "\n"
        if pin_file(args.source) != source:
            raise ValueError("source changed while preparing the plan")
        # Exclusive create preserves earlier candidates and requires an explicit output parent.
        with args.out.open("x", encoding="utf-8", newline="\n") as stream:
            stream.write(payload)
        print("PLANNED_NOT_RENDERED " + str(args.out.resolve()))
        return 0
    except (OSError, ValueError, OverflowError) as error:
        parser.exit(2, "camera plan rejected: " + str(error) + "\n")


if __name__ == "__main__":
    raise SystemExit(main())
