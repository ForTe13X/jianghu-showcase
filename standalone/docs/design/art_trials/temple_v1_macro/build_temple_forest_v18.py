"""Extend the V17 scene with a bounded western approach forest patch."""

from __future__ import annotations

import json
import math
import random

import build_temple_forest_v17 as v17

HOSTILE_PATROL = [(770, 910), (690, 954), (820, 994)]


def patrol_distance(point: tuple[float, float]) -> float:
    return min(v17.segment_distance(point, a, b)
               for a, b in zip(HOSTILE_PATROL, HOSTILE_PATROL[1:]))


def main() -> None:
    trees = v17.generate()
    rng = random.Random(2735)
    added = 0
    for _ in range(5000):
        if added == 8:
            break
        point = (float(rng.randint(530, 730)), float(rng.randint(780, 1150)))
        if not v17.valid(point, trees) or patrol_distance(point) < 130.0:
            continue
        trees.append({"patch": "WestApproach", "x": int(point[0]),
                      "y": int(point[1]), "kind": "fir" if added % 3 == 0 else "cypress"})
        added += 1
    report = {
        "base_scene": "temple_forest_fringe_v17.tscn",
        "west_approach_seed": 2735,
        "count": len(trees),
        "west_approach_count": added,
        "minimum_route_centerline_clearance": round(min(v17.route_distance((t["x"], t["y"]))
                                                        for t in trees), 2),
        "minimum_anchor_clearance": round(min(math.dist((t["x"], t["y"]), a)
                                              for t in trees for a in v17.ANCHORS), 2),
        "minimum_tree_base_spacing": round(min(math.dist((a["x"], a["y"]),
                                                    (b["x"], b["y"]))
                                               for i, a in enumerate(trees)
                                               for b in trees[i + 1:]), 2),
        "minimum_new_tree_patrol_clearance": round(min(patrol_distance((t["x"], t["y"]))
                                                       for t in trees if t["patch"] == "WestApproach"), 2),
        "trees": trees,
    }
    (v17.HERE / "temple_forest_fringe_v18.tscn").write_text(
        v17.scene_text(trees).replace("TempleForestFringeV17", "TempleForestFringeV18", 1),
        encoding="utf-8")
    (v17.HERE / "temple_forest_fringe_v18.json").write_text(
        json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print({k: v for k, v in report.items() if k != "trees"})


if __name__ == "__main__":
    main()
