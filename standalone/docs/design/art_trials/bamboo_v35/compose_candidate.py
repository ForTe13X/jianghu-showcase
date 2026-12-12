"""Native translation-only V35 assembly for source-placement review.

Objects have explicit world positions, sorting contacts and base footprints.
This does not modify the canonical renderer or embed blueprint pixels.
"""
import hashlib
import json
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
ORIGIN = (358, 288)
objects = []
old = json.loads((HERE.parent / "bamboo_v34/objects.json").read_text())
for item in old["objects"]:
    x, y, w, h = item["footprint"]
    objects.append({"name": item["name"], "path": item["path"],
                    "world_top_left": [item["top_left"][0] + 390, item["top_left"][1] + 320],
                    "world_foot": [item["foot"][0] + 390, item["foot"][1] + 320],
                    "world_footprints": [[x+390, y+320, w, h]] if w and h else []})


def add(name, path, xy, foot, rects):
    objects.append({"name": name, "path": path, "world_top_left": xy,
                    "world_foot": foot, "world_footprints": rects})


add("district_tree", "res://docs/design/art_trials/bamboo_v35/district_tree.png",
    [812, 306], [924, 542], [[894, 520, 62, 30]])
add("stone_pavilion", "res://docs/design/art_trials/bamboo_v35/stone_pavilion_clean.png",
    [1092, 370], [1204, 517], [[1132, 503, 28, 12], [1248, 504, 25, 14],
                             [1157, 471, 18, 12], [1240, 471, 17, 12], [1177, 474, 59, 9]])
add("district_stones", "res://docs/design/art_trials/bamboo_v35/stone_cluster.png",
    [994, 586], [1058, 694], [[1007, 658, 98, 43]])
add("pavilion_back_bamboo", "res://docs/design/art_trials/bamboo_v29/bamboo_edge_mass_candidate.png",
    [1120, 286], [1199, 434], [[1178, 413, 42, 25]])
add("eastern_bank_bamboo", "res://docs/design/art_trials/bamboo_v29/bamboo_edge_culms_26.png",
    [1240, 554], [1320, 740], [[1298, 718, 44, 28]])

manifest = {"kind": "development_candidate_not_normal_runtime", "ground_origin": list(ORIGIN),
            "ground_size": [1042, 512], "ownership_core": [390, 320, 978, 448],
            "objects": objects,
            "collision_note": "Candidate object bases replace old district rectangles in the opt-in tour only. Stone base refined to visible lower native rocks; no state authority changes."}
(HERE / "objects.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n")

ground = Image.open(HERE / "ground.png").convert("RGBA")
actor = Image.open(ROOT / "labs/skeleton_lab/assets/qinghe_town_v3/actor_chen_yu.png").convert("RGBA")
actor = actor.crop((8, 0, 40, 48)).resize((24, 36), Image.Resampling.NEAREST)
render_items = [(item["world_foot"][1], item) for item in objects]
render_items.append((691, {"name": "actor_ruler", "image": actor, "world_top_left": [966, 658]}))
hashes = {}
for _, item in sorted(render_items, key=lambda pair: pair[0]):
    if "image" in item:
        source = item["image"]
    else:
        path = ROOT / item["path"].removeprefix("res://")
        source = Image.open(path).convert("RGBA")
        hashes[item["name"]] = {"sha256": hashlib.sha256(path.read_bytes()).hexdigest(), "size": list(source.size)}
    xy = item["world_top_left"]
    ground.alpha_composite(source, (xy[0]-ORIGIN[0], xy[1]-ORIGIN[1]))
ground.convert("RGB").save(HERE / "district_composition.png")
guide = ground.copy()
draw = ImageDraw.Draw(guide)
for item in objects:
    for x, y, w, h in item["world_footprints"]:
        draw.rectangle((x-ORIGIN[0], y-ORIGIN[1], x+w-ORIGIN[0]-1, y+h-ORIGIN[1]-1), outline="#ffd06a", width=1)
for x, y, name in [(1134, 534, "explore"), (874, 632, "forage"), (978, 691, "spawn foot")]:
    draw.ellipse((x-ORIGIN[0]-3, y-ORIGIN[1]-3, x-ORIGIN[0]+3, y-ORIGIN[1]+3), fill="#84e5ff")
    draw.text((x-ORIGIN[0]+6, y-ORIGIN[1]), name, fill="white", stroke_width=2, stroke_fill="black")
guide.convert("RGB").save(HERE / "district_footprint_review.png")
(HERE / "composition_sources.json").write_text(json.dumps(hashes, indent=2) + "\n")
print(json.dumps({"objects": len(objects), "world_origin": ORIGIN, "size": list(ground.size), "source_pixels_only": True}))
