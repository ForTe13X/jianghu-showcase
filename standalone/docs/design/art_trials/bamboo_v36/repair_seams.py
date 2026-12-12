"""Native, binary-mask PixelLab repair assembly. V35 files stay immutable."""
import argparse
import hashlib
import json
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
PREVIOUS = HERE.parent / "bamboo_v35"
BOXES = {"south_west": (0, 256, 512, 512), "east": (530, 0, 1042, 512),
         "south_east": (480, 256, 992, 512), "north": (672, 0, 1042, 192)}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


parser = argparse.ArgumentParser()
parser.add_argument("operation", choices=["prepare", "merge"])
parser.add_argument("stage", choices=BOXES)
args = parser.parse_args()
box = BOXES[args.stage]
base_path = HERE / "extended_ground.png"
source_path = base_path if base_path.exists() else PREVIOUS / "extended_ground.png"
base = Image.open(source_path).convert("RGB")
input_path = HERE / f"{args.stage}_input.png"
mask_path = HERE / f"{args.stage}_mask.png"
if args.operation == "prepare":
    assert args.stage in ("south_east", "north"), "First two submitted inputs/masks are immutable"
    crop = base.crop(box)
    crop.save(input_path)
    mask = Image.new("L", crop.size)
    draw = ImageDraw.Draw(mask)
    if args.stage == "south_east":
        # Left overlap supplies repaired SW context; east's complementary
        # irregular boundary supplies already-repaired eastern context.
        draw.polygon([(32, 108), (72, 96), (120, 116), (168, 101),
                      (216, 119), (264, 97), (340, 108), (400, 98),
                      (512, 112), (512, 223), (32, 223)], fill=255)
        east = np.zeros((512, 1042), dtype=bool)
        east[:, 530:] = np.asarray(Image.open(HERE / "east_mask.png").convert("L")) > 0
        pixels = np.asarray(mask).copy()
        pixels[east[box[1]:box[3], box[0]:box[2]]] = 0
        mask = Image.fromarray(pixels)
    else:
        # Remove the new pale upper notch without reopening the immutable ring.
        draw.polygon([(0, 32), (337, 32), (337, 116), (302, 150),
                      (256, 169), (215, 140), (174, 160), (130, 137),
                      (90, 150), (40, 125), (0, 138)], fill=255)
    mask.save(mask_path)
    record = {"stage": args.stage, "source_rect_halo_exclusive": box,
              "editable_pixels": int((np.asarray(mask) > 0).sum()),
              "input_sha256": sha(input_path), "mask_sha256": sha(mask_path),
              "base_sha256": sha(source_path)}
    (HERE / f"{args.stage}_prepare.json").write_text(json.dumps(record, indent=2) + "\n")
else:
    source = Image.open(input_path).convert("RGB")
    returned_path = HERE / f"{args.stage}_return.png"
    returned = Image.open(returned_path).convert("RGB")
    mask = Image.open(mask_path).convert("L")
    assert source.size == returned.size == mask.size == (box[2]-box[0], box[3]-box[1])
    assert set(np.unique(np.asarray(mask))) <= {0, 255}
    owner = np.asarray(mask) > 0
    changed = np.any(np.asarray(source) != np.asarray(returned), axis=2)
    before = np.asarray(base).copy()
    # Apply only returned pixels owned by this job to the CURRENT base.
    base.paste(returned, box[:2], mask)
    reference = np.asarray(Image.open(PREVIOUS / "extended_ground.png").convert("RGB"))
    result = np.asarray(base)
    yy, xx = np.mgrid[:512, :1042]
    ring = (xx < 32) | (xx >= 1010) | (yy < 32) | (yy >= 480)
    assert np.array_equal(result[ring], reference[ring])
    assert np.array_equal(result[64:352, 64:672], reference[64:352, 64:672])
    global_mask = np.zeros((512, 1042), dtype=bool)
    global_mask[box[1]:box[3], box[0]:box[2]] = owner
    assert np.array_equal(result[~global_mask], before[~global_mask])
    base.save(base_path)
    road_mask = np.asarray(Image.open(PREVIOUS / "road_ownership.png").convert("L")) > 0
    ground = np.asarray(base).copy()
    ground[road_mask] = np.asarray(Image.open(PREVIOUS / "ground.png").convert("RGB"))[road_mask]
    Image.fromarray(ground).save(HERE / "ground.png")
    record = {"stage": args.stage, "source_rect_halo_exclusive": box,
              "changed_inside": int((changed & owner).sum()),
              "changed_outside_ignored": int((changed & ~owner).sum()),
              "outer_ring_unchanged": True, "v34_upper_interior_unchanged": True,
              "v34_reopened_southern_band": [64, 352, 672, 392],
              "no_current_pixels_changed_outside_job_mask": True,
              "road_pixels_unchanged": int(road_mask.sum()),
              "return_sha256": sha(returned_path), "output_sha256": sha(base_path)}
    (HERE / f"{args.stage}_merge.json").write_text(json.dumps(record, indent=2) + "\n")
print(json.dumps(record))
