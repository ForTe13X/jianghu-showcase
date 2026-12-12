"""Build the V34 terrain proof from native PixelLab pixels and audited routes.

This is an offline art assembly, not gameplay or canonical state authority.
Binary ownership selects either floor or existing earth-road pixels; no global
grading, scaling, alpha fades, baked objects, or procedural painted colors.
"""
import json
import math
import random
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
SIZE = (640, 360)
PATCH, OVERLAP = 32, 8
STEP = PATCH - OVERLAP
rng = random.Random(260934)
SOURCE_NAMES = ["floor_grit.png"]
sources = [np.asarray(Image.open(HERE / "floor_sources" / name).convert("RGB")) for name in SOURCE_NAMES]
patches = [tile[y:y+PATCH, x:x+PATCH].copy() for tile in sources
           for y in range(0, 97, 8) for x in range(0, 97, 8)]
canvas = np.zeros((SIZE[1]+PATCH, SIZE[0]+PATCH, 3), dtype=np.uint8)
filled = np.zeros(canvas.shape[:2], dtype=bool)


def seam(error):
    h, w = error.shape
    cost = error.copy()
    parents = np.zeros((h, w), dtype=np.int16)
    for y in range(1, h):
        for x in range(w):
            lo, hi = max(0, x-1), min(w, x+2)
            parent = lo + int(np.argmin(cost[y-1, lo:hi]))
            cost[y, x] += cost[y-1, parent]
            parents[y, x] = parent
    result = np.zeros(h, dtype=np.int16)
    result[-1] = int(np.argmin(cost[-1]))
    for y in range(h-1, 0, -1):
        result[y-1] = parents[y, result[y]]
    return result


for top in range(0, SIZE[1], STEP):
    for left in range(0, SIZE[0], STEP):
        existing = canvas[top:top+PATCH, left:left+PATCH]
        mask = filled[top:top+PATCH, left:left+PATCH]
        candidates = rng.sample(patches, 80)
        def score(patch):
            diff = existing.astype(np.int32)-patch.astype(np.int32)
            return np.mean(np.sum(diff[mask]**2, axis=1)) if mask.any() else 0
        chosen = min(candidates, key=score)
        own = np.ones((PATCH, PATCH), dtype=bool)
        if left:
            diff = existing[:, :OVERLAP].astype(np.int32)-chosen[:, :OVERLAP].astype(np.int32)
            for y, cut in enumerate(seam(np.sum(diff*diff, axis=2).astype(float))):
                own[y, :cut] = False
        if top:
            diff = existing[:OVERLAP].astype(np.int32)-chosen[:OVERLAP].astype(np.int32)
            for x, cut in enumerate(seam(np.sum(diff*diff, axis=2).T.astype(float))):
                own[:cut, x] = False
        existing[own] = chosen[own]
        mask[:] = True

ground = canvas[:SIZE[1], :SIZE[0]].copy()
Image.fromarray(ground).save(HERE / "quilt_base_trial.png")
base_name = "quilt_base_trial.png"
if "--quilt" not in sys.argv:
    base_name = "corrected_ground_source.png" if (HERE / "corrected_ground_source.png").exists() else "full_ground_source.png"
    ground = np.asarray(Image.open(HERE / base_name).convert("RGB")).copy()
Image.fromarray(ground).save(HERE / "empty_floor.png")
audit = json.loads((HERE / "runtime_route_audit.json").read_text())
west = next(r["screen_samples"] for r in audit["routes"] if r["name"] == "branch_0")
connector = audit["proposed_visual_connector_screen"] + [[530, 288]]
distance = np.full((SIZE[1], SIZE[0]), np.inf)
signed = np.zeros_like(distance)
along = np.zeros_like(distance)
for route in (west, connector):
    length = 0.0
    for a, b in zip(route, route[1:]):
        a, b = np.array(a), np.array(b)
        delta = b-a
        segment_length = np.linalg.norm(delta)
        if segment_length < 0.0001:
            continue
        lo = np.maximum(np.floor(np.minimum(a, b)-20).astype(int), [0, 0])
        hi = np.minimum(np.ceil(np.maximum(a, b)+20).astype(int), SIZE)
        if np.any(hi <= lo):
            length += segment_length
            continue
        yy, xx = np.mgrid[lo[1]:hi[1], lo[0]:hi[0]]
        px, py = xx+0.5-a[0], yy+0.5-a[1]
        t = np.clip((px*delta[0]+py*delta[1])/(segment_length**2), 0, 1)
        dx, dy = px-t*delta[0], py-t*delta[1]
        dist = np.hypot(dx, dy)
        region = np.s_[lo[1]:hi[1], lo[0]:hi[0]]
        closer = dist < distance[region]
        distance[region][closer] = dist[closer]
        signed[region][closer] = (px*(-delta[1])+py*delta[0])[closer]/segment_length
        along[region][closer] = (length+t*segment_length)[closer]
        length += segment_length

road_source = np.asarray(Image.open(HERE.parent / "bamboo_v29/terrain_route_study_18.png").convert("RGB"))
old_knots = [(0,130), (60,136), (120,140), (180,132), (240,130), (300,119), (360,125)]
sy = np.floor(along).astype(int) % 360
centers = np.interp(sy, [p[0] for p in old_knots], [p[1] for p in old_knots])
sx = np.rint(centers+np.clip(signed, -17, 17)).astype(int)
road_pixels = road_source[sy, sx]
earth = road_pixels[:,:,0].astype(int)-road_pixels[:,:,1].astype(int) >= 8
width = 16.0 + 1.2*np.sin(along*0.095) + 0.8*np.sin(along*0.31)
ownership = (distance <= width) & (earth | (distance < 10.0))
ground[ownership] = road_pixels[ownership]
Image.fromarray(ground).save(HERE / "ground.png")
Image.fromarray(np.uint8(ownership)*255).save(HERE / "road_ownership.png")

contact_names = ["floor_0.png", "floor_1.png", "floor_2.png", "floor_3.png", "floor_moss.png", "floor_grit.png", "floor_palette_grit.png"]
contact = Image.new("RGB", (896, 160), "#171c18")
draw = ImageDraw.Draw(contact)
for i, name in enumerate(contact_names):
    contact.paste(Image.open(HERE / "floor_sources" / name), (i*128, 20))
    draw.text((i*128+4, 4), name, fill="#d8ceb0")
contact.save(HERE / "floor_source_contact.png")
composition = Image.fromarray(ground).convert("RGBA")
manifest = json.loads((HERE / "objects.json").read_text())
for obj in sorted(manifest["objects"], key=lambda item: item["foot"][1]):
    path = HERE.parents[3] / obj["path"].removeprefix("res://")
    if path.exists():
        composition.alpha_composite(Image.open(path).convert("RGBA"), tuple(obj["top_left"]))
composition.save(HERE / "layered_composition.png")
print(json.dumps({"size": SIZE, "source_pixels_only": True, "road_pixels": int(ownership.sum()),
                  "terrain_base": base_name, "route_source": "runtime_route_audit.json / branch_0", "connector_is_new_visual_alignment": True}))
