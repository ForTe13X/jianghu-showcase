"""Assemble the V61 PixelLab floor trial without changing the V34 route or objects."""

import hashlib
import json
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw


HERE = Path(__file__).resolve().parent
V34 = HERE.parent / "bamboo_v34"
ROOT = HERE.parents[3]
ORIGIN_X = 128


def pixels(path: Path) -> np.ndarray:
    return np.asarray(Image.open(path).convert("RGBA")).copy()


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


source_path = V34 / "corrected_ground_source.png"
returned_path = HERE / "pixellab_inpaint_return.png"
mask_path = HERE / "inpaint_mask.png"
source = pixels(source_path)
returned = pixels(returned_path)
mask = np.asarray(Image.open(mask_path).convert("L")) > 0
assert source.shape == (360, 640, 4)
assert returned.shape == (360, 512, 4)
assert mask.shape == (360, 512)

original_crop = source[:, ORIGIN_X:]
returned_changes = np.any(returned != original_crop, axis=2)
assert not np.any(returned_changes & ~mask), "PixelLab changed protected pixels"

candidate = source.copy()
candidate[:, ORIGIN_X:][mask] = returned[mask]
Image.fromarray(candidate).save(HERE / "ground_candidate.png")

base_route = pixels(V34 / "ground.png")
road = np.asarray(Image.open(V34 / "road_ownership.png").convert("L")) > 0
mask_full = np.zeros((360, 640), dtype=bool)
mask_full[:, ORIGIN_X:] = mask
floor_ownership = mask_full & ~road
route_candidate = base_route.copy()
route_candidate[floor_ownership] = candidate[floor_ownership]
Image.fromarray(route_candidate).save(HERE / "route_ground_candidate.png")

composition = Image.fromarray(route_candidate)
objects = json.loads((V34 / "objects.json").read_text(encoding="utf-8"))["objects"]
for item in sorted(objects, key=lambda entry: entry["foot"][1]):
    path = ROOT / item["path"].removeprefix("res://")
    assert path.exists(), path
    composition.alpha_composite(Image.open(path).convert("RGBA"), tuple(item["top_left"]))
composition.save(HERE / "layered_camera_candidate.png")

# Static scale check only: this is not a captured gameplay frame.
actor_sheet = Image.open(ROOT / "labs/skeleton_lab/assets/qinghe_town/dense/chen_yu_idle_walk_32x48.png").convert("RGBA")
actor = actor_sheet.crop((0, 48, 32, 96)).resize((24, 36), Image.Resampling.NEAREST)
actor_preview = composition.copy()
actor_preview.alpha_composite(actor, (78, 142))
actor_preview.save(HERE / "actor_scale_candidate.png")

comparison = Image.new("RGB", (1280, 388), "#17201b")
comparison.paste(Image.open(V34 / "layered_composition.png").convert("RGB"), (0, 28))
comparison.paste(composition.convert("RGB"), (640, 28))
labels = ImageDraw.Draw(comparison)
labels.text((8, 7), "V34 ORIGINAL CLEARING", fill="#e7dfc4")
labels.text((648, 7), "V61 PIXELLAB FLOOR TRIAL - REJECTED", fill="#e7dfc4")
comparison.save(HERE / "v34_v61_same_camera.png")

def median_luma(image: np.ndarray, select: np.ndarray) -> float:
    rgb = image[select, :3].astype(float)
    luma = rgb @ np.array([0.2126, 0.7152, 0.0722])
    return round(float(np.median(luma)), 1)


report = {
    "pixellab_job_id": "eb55883f-bc96-44f0-b407-6f5080d7465c",
    "pixellab_asset_id": "db6daa9e-8427-53ae-a5db-1b99ecc6e797",
    "pixellab_seed": 260961,
    "source": str(source_path.relative_to(ROOT)).replace("\\", "/"),
    "source_sha256": sha(source_path),
    "input_sha256": sha(HERE / "inpaint_input.png"),
    "returned_sha256": sha(returned_path),
    "mask_sha256": sha(mask_path),
    "crop_origin": [ORIGIN_X, 0],
    "mask_pixels": int(mask.sum()),
    "returned_changed_inside_mask": int((returned_changes & mask).sum()),
    "returned_changed_outside_mask": int((returned_changes & ~mask).sum()),
    "route_pixels_protected": int((mask_full & road).sum()),
    "floor_pixels_replaced": int(floor_ownership.sum()),
    "clearing_median_luma_before": median_luma(source[:, ORIGIN_X:], mask),
    "clearing_median_luma_returned": median_luma(returned, mask),
    "outputs": {},
}
for name in ("ground_candidate.png", "route_ground_candidate.png", "layered_camera_candidate.png", "actor_scale_candidate.png", "v34_v61_same_camera.png"):
    report["outputs"][name] = sha(HERE / name)
(HERE / "REPORT.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
print(json.dumps(report, indent=2))
