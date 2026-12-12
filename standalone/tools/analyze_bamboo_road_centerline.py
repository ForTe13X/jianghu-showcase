"""Skeletonize the authored Bamboo road alpha without resampling its pixels."""

from __future__ import annotations

import json
from collections import deque
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw


ROOT = Path(__file__).resolve().parents[1]
ROAD = ROOT / "labs/skeleton_lab/screens/encounter/maps/bamboo_road_detail.png"
LAYOUT_PNG = ROOT / "docs/design/QINGHE_BAMBOO_PASS_CURRENT_ROUTE_LAYOUT_V1.png"
OUT_PNG = ROOT / "docs/design/QINGHE_BAMBOO_PASS_ROAD_CENTERLINE_V1.png"
OUT_JSON = ROOT / "docs/design/QINGHE_BAMBOO_PASS_ROAD_CENTERLINE_V1.json"


def neighbors(padded: np.ndarray) -> tuple[np.ndarray, ...]:
    return (
        padded[:-2, 1:-1],
        padded[:-2, 2:],
        padded[1:-1, 2:],
        padded[2:, 2:],
        padded[2:, 1:-1],
        padded[2:, :-2],
        padded[1:-1, :-2],
        padded[:-2, :-2],
    )


def thin(binary: np.ndarray) -> np.ndarray:
    padded = np.pad(binary.astype(bool), 1, constant_values=False)
    while True:
        removed_total = 0
        for phase in (0, 1):
            center = padded[1:-1, 1:-1]
            p2, p3, p4, p5, p6, p7, p8, p9 = neighbors(padded)
            total = (
                p2.astype(np.uint8) + p3 + p4 + p5 + p6 + p7 + p8 + p9
            )
            transitions = (
                ((~p2) & p3).astype(np.uint8)
                + ((~p3) & p4)
                + ((~p4) & p5)
                + ((~p5) & p6)
                + ((~p6) & p7)
                + ((~p7) & p8)
                + ((~p8) & p9)
                + ((~p9) & p2)
            )
            common = center & (total >= 2) & (total <= 6) & (transitions == 1)
            if phase == 0:
                remove = common & ~(p2 & p4 & p6) & ~(p4 & p6 & p8)
            else:
                remove = common & ~(p2 & p4 & p8) & ~(p2 & p6 & p8)
            removed_total += int(np.count_nonzero(remove))
            center[remove] = False
        if removed_total == 0:
            break
    return padded[1:-1, 1:-1]


def main() -> None:
    source = Image.open(ROAD).convert("RGBA")
    alpha = np.asarray(source.getchannel("A")) > 0
    ys, xs = np.nonzero(alpha)
    bbox = (int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1)
    x0, y0, x1, y1 = bbox
    skeleton = thin(alpha[y0:y1, x0:x1])
    sy, sx = np.nonzero(skeleton)
    padded = np.pad(skeleton, 1, constant_values=False)
    degree = np.zeros(skeleton.shape, dtype=np.uint8)
    for neighbor in neighbors(padded):
        degree += neighbor.astype(np.uint8)
    endpoint_mask = skeleton & (degree == 1)
    junction_mask = skeleton & (degree >= 3)
    endpoint_y, endpoint_x = np.nonzero(endpoint_mask)
    junction_y, junction_x = np.nonzero(junction_mask)

    overview = Image.open(LAYOUT_PNG).convert("RGBA")
    draw = ImageDraw.Draw(overview)
    points = [(46 + (int(x0 + x) // 2), 138 + (int(y0 + y) // 2)) for y, x in zip(sy, sx)]
    for x, y in points:
        draw.point((x, y), fill=(255, 247, 141, 255))
    for y, x in zip(endpoint_y, endpoint_x):
        cx, cy = 46 + (x0 + int(x)) // 2, 138 + (y0 + int(y)) // 2
        draw.ellipse((cx - 4, cy - 4, cx + 4, cy + 4), fill=(245, 78, 72, 255))
    overview.convert("RGB").save(OUT_PNG)

    report = {
        "source": str(ROAD.relative_to(ROOT)).replace("\\", "/"),
        "source_dimensions": list(source.size),
        "source_alpha_pixel_count": int(np.count_nonzero(alpha)),
        "source_alpha_bounds": list(source.getchannel("A").getbbox()),
        "macro_layout_source": str(LAYOUT_PNG.relative_to(ROOT)).replace("\\", "/"),
        "skeleton_pixel_count": int(np.count_nonzero(skeleton)),
        "skeleton_endpoint_count": int(len(endpoint_x)),
        "skeleton_junction_pixel_count": int(len(junction_x)),
        "endpoints_world": [[int(x0 + x), int(y0 + y)] for y, x in zip(endpoint_y, endpoint_x)],
        "junctions_world": [[int(x0 + x), int(y0 + y)] for y, x in zip(junction_y, junction_x)],
        "visualization": str(OUT_PNG.relative_to(ROOT)).replace("\\", "/"),
        "limits": [
            "thinning is a geometric analysis of Sprite2D alpha only",
            "centerline pixels do not prove collision or player reachability",
            "8-neighbor junction clusters can represent one visual crossing",
            "visual centerline is composited on the current macro layout at 0.5 scale",
        ],
    }
    OUT_JSON.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({k: v for k, v in report.items() if k not in {"endpoints_world", "junctions_world", "limits"}}, indent=2))


if __name__ == "__main__":
    main()
