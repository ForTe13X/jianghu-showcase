"""Prepare and merge native PixelLab outpaint stages with binary ownership.

Only the model's returned pixels under an explicit mask enter the assembly.
The retained V34 interior stays byte-identical. Its first 32px top/left are
editable to meet the inherited 32px outer ring. White preparation pixels are
unknown, completely mask-owned areas. The context applies only the EXISTING
terrain shade so its outer pixels match their former normal-renderer display.
"""
import argparse
import hashlib
import json
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
SIZE = (1042, 512)
STAGES = {"west": (0, 0, 512, 512), "east": (480, 0, 512, 512), "tail": (914, 0, 128, 512)}
SOURCE = HERE.parent / "bamboo_v34/corrected_ground_source.png"


def base():
    if (HERE / "extended_ground.png").exists():
        return Image.open(HERE / "extended_ground.png").convert("RGB"), Image.open(HERE / "ground_known.png").convert("L")
    context = np.asarray(Image.open(HERE / "runtime_ground_context.png").convert("RGB")).astype(float)
    shade = np.array([0.018, 0.022, 0.017]) * 255
    context = np.uint8(np.rint(context * 0.88 + shade * 0.12))
    Image.fromarray(context).save(HERE / "runtime_shaded_context.png")
    image = Image.fromarray(context)
    known = Image.new("L", SIZE, 0)
    image.paste(Image.open(SOURCE).convert("RGB"), (32, 32))
    known.paste(255, (64, 64, 672, 392))
    for strip in [(0, 0, 1042, 32), (0, 480, 1042, 512), (0, 0, 32, 512), (1010, 0, 1042, 512)]:
        known.paste(255, strip)
    return image, known


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("operation", choices=["prepare", "merge"])
    parser.add_argument("stage", choices=list(STAGES))
    args = parser.parse_args()
    image, known = base()
    x, y, w, h = STAGES[args.stage]
    box = (x, y, x + w, y + h)
    input_path = HERE / f"ground_{args.stage}_input.png"
    mask_path = HERE / f"ground_{args.stage}_mask.png"
    if args.operation == "prepare":
        image.crop(box).save(input_path)
        mask = 255 - np.asarray(known.crop(box))
        Image.fromarray(mask).save(mask_path)
        print(json.dumps({"stage": args.stage, "box": box, "unknown_pixels": int((mask > 0).sum())}))
        return
    source = Image.open(input_path).convert("RGB")
    returned = Image.open(HERE / f"ground_{args.stage}_return.png").convert("RGB")
    assert returned.size == (w, h), (returned.size, (w, h))
    mask = Image.open(mask_path).convert("L")
    ownership = np.asarray(mask) > 0
    changed = np.any(np.asarray(source) != np.asarray(returned), axis=2)
    assembled = source.copy()
    assembled.paste(returned, (0, 0), mask)
    image.paste(assembled, (x, y))
    known.paste(255, box)
    assert np.array_equal(np.asarray(image.crop((64, 64, 672, 392))), np.asarray(Image.open(SOURCE).convert("RGB").crop((32, 32, 640, 360))))
    boundary = np.asarray(Image.open(HERE / "runtime_shaded_context.png").convert("RGB"))
    for strip in [(0, 0, 1042, 32), (0, 480, 1042, 512), (0, 0, 32, 512), (1010, 0, 1042, 512)]:
        x0, y0, x1, y1 = strip
        assert np.array_equal(np.asarray(image)[y0:y1, x0:x1], boundary[y0:y1, x0:x1])
    image.save(HERE / "extended_ground.png")
    known.save(HERE / "ground_known.png")
    record = {"stage": args.stage, "box": box, "generated_pixels": int(ownership.sum()),
              "returned_changes_inside": int((changed & ownership).sum()),
              "returned_changes_outside_ignored": int((changed & ~ownership).sum()),
              "v34_retained_interior_unchanged": True, "outer_32px_ring_unchanged": True,
              "unknown_pixels_remaining": int((np.asarray(known) == 0).sum()),
              "returned_sha256": hashlib.sha256((HERE / f"ground_{args.stage}_return.png").read_bytes()).hexdigest(),
              "assembled_sha256": hashlib.sha256((HERE / "extended_ground.png").read_bytes()).hexdigest()}
    (HERE / f"ground_{args.stage}_merge.json").write_text(json.dumps(record, indent=2) + "\n")
    print(json.dumps(record))


if __name__ == "__main__":
    main()
