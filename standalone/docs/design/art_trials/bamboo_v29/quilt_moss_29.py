"""Assemble an isolated camera from native PixelLab moss micro-patches.

This is a deterministic art trial, not a runtime terrain generator. It rejects
the three large-circle tiles and chooses low-error overlaps between small
source crops. Every output pixel comes from a PixelLab source tile.
"""

from pathlib import Path
import random

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
SOURCE = HERE / "moss_tiles_28"
SOURCE_INDICES = (0, 2, 4, 6, 8, 9, 10)
SIZE = 32
OVERLAP = 8
STEP = SIZE - OVERLAP
TARGET_W, TARGET_H = 640, 360

source_tiles = [np.asarray(Image.open(next(SOURCE.glob(f"*_{i}.png"))).convert("RGB"), dtype=np.uint8)
                for i in SOURCE_INDICES]
randomizer = random.Random(260929)
patches = []
for tile in source_tiles:
    for sy in range(0, 33, 4):
        for sx in range(0, 33, 4):
            patches.append(tile[sy:sy + SIZE, sx:sx + SIZE].copy())

canvas = np.zeros((TARGET_H + SIZE, TARGET_W + SIZE, 3), dtype=np.uint8)
filled = np.zeros(canvas.shape[:2], dtype=bool)


def min_vertical_seam(error: np.ndarray) -> np.ndarray:
    """Return x coordinate of minimum-error left overlap cut for each row."""
    height, width = error.shape
    cost = error.copy()
    parent = np.zeros((height, width), dtype=np.int8)
    for y in range(1, height):
        for x in range(width):
            lo, hi = max(0, x - 1), min(width, x + 2)
            best = lo + int(np.argmin(cost[y - 1, lo:hi]))
            cost[y, x] += cost[y - 1, best]
            parent[y, x] = best - x
    seam = np.zeros(height, dtype=np.int16)
    seam[-1] = int(np.argmin(cost[-1]))
    for y in range(height - 1, 0, -1):
        seam[y - 1] = seam[y] + parent[y, seam[y]]
    return seam


for top in range(0, TARGET_H, STEP):
    for left in range(0, TARGET_W, STEP):
        actual_h = min(SIZE, canvas.shape[0] - top)
        actual_w = min(SIZE, canvas.shape[1] - left)
        existing = canvas[top:top + actual_h, left:left + actual_w]
        existing_mask = filled[top:top + actual_h, left:left + actual_w]
        candidates = randomizer.sample(patches, min(90, len(patches)))
        def score(patch: np.ndarray) -> float:
            diff = existing.astype(np.int32) - patch[:actual_h, :actual_w].astype(np.int32)
            return float(np.mean(np.sum(diff[existing_mask] ** 2, axis=1))) if existing_mask.any() else 0.0
        chosen = min(candidates, key=score)[:actual_h, :actual_w]
        new_mask = np.ones((actual_h, actual_w), dtype=bool)
        if left > 0:
            diff = existing[:, :OVERLAP].astype(np.int32) - chosen[:, :OVERLAP].astype(np.int32)
            seam = min_vertical_seam(np.sum(diff * diff, axis=2).astype(np.float64))
            for y, cut in enumerate(seam):
                new_mask[y, :cut] = False
        if top > 0:
            diff = existing[:OVERLAP].astype(np.int32) - chosen[:OVERLAP].astype(np.int32)
            seam = min_vertical_seam(np.sum(diff * diff, axis=2).T.astype(np.float64))
            for x, cut in enumerate(seam):
                new_mask[:cut, x] = False
        existing[new_mask] = chosen[new_mask]
        existing_mask[:] = True

base = Image.fromarray(canvas[:TARGET_H, :TARGET_W], "RGB")
base.save(HERE / "moss_quilt_base_29.png")
district = Image.open(HERE.parents[3] / "labs/skeleton_lab/assets/encounter_tiles/bamboo_wilderness_688x384.png").convert("RGBA")
edge = Image.open(HERE / "bamboo_edge_culms_26.png").convert("RGBA")
contact = base.convert("RGBA")
contact.paste(district, (290, 64))
contact.alpha_composite(edge, (214, 101))
contact.convert("RGB").save(HERE / "moss_quilt_contact_29.png")
print("source tiles", SOURCE_INDICES, "candidate patches", len(patches))
