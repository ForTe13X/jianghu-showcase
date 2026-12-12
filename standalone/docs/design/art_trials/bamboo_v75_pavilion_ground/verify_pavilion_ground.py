"""Check a PixelLab masked source and extract a candidate-only terrain overlay."""

import hashlib
import json
import sys
from pathlib import Path

from PIL import Image, ImageChops, ImageFilter

ROOT = Path(__file__).resolve().parent
SOURCE = ROOT / "pavilion_ground_source_256x160.png"
MASK = ROOT / "pavilion_ground_mask_256x160.png"
RESULT = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "pavilion_ground_pixellab_raw_256x160.png"
OVERLAY = ROOT / "pavilion_ground_overlay_256x160.png"
REPORT = ROOT / "pavilion_ground_mask_report.json"

source = Image.open(SOURCE).convert("RGBA")
mask = Image.open(MASK).convert("RGB")
result = Image.open(RESULT).convert("RGBA")
if source.size != result.size or mask.size != source.size:
    raise SystemExit(f"size mismatch: source={source.size}, mask={mask.size}, result={result.size}")

inside_changed = 0
outside_changed = 0
inside_pixels = 0
for original, generated, selection in zip(source.getdata(), result.getdata(), mask.getdata()):
    selected = selection == (255, 255, 255)
    inside_pixels += int(selected)
    if original != generated:
        if selected:
            inside_changed += 1
        else:
            outside_changed += 1
if outside_changed:
    raise SystemExit(f"PixelLab changed {outside_changed} pixels outside the mask")

# Feather only within the selected area. Exact outer transparency keeps the
# source ground and road authoritative wherever PixelLab was not asked to edit.
hard = mask.convert("L")
soft = hard.filter(ImageFilter.GaussianBlur(radius=3))
alpha = ImageChops.darker(hard, soft)
overlay = result.copy()
overlay.putalpha(alpha)
overlay.save(OVERLAY)

report = {
    "source": SOURCE.name,
    "mask": MASK.name,
    "result": RESULT.name,
    "output_overlay": OVERLAY.name,
    "size": list(source.size),
    "inside_mask_pixels": inside_pixels,
    "changed_inside_mask": inside_changed,
    "changed_outside_mask": outside_changed,
    "overlay_alpha_outside_mask": sum(
        1 for a, m in zip(alpha.getdata(), hard.getdata()) if a and not m
    ),
    "overlay_sha256": hashlib.sha256(OVERLAY.read_bytes()).hexdigest().upper(),
}
REPORT.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
print(json.dumps(report, indent=2))
