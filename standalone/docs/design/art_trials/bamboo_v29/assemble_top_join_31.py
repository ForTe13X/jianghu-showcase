"""Assemble one isolated PixelLab inpaint into the Study 30 contact camera.

The study never writes a runtime asset. Pixels outside the explicit inpaint
mask remain byte-identical to Study 30 so the visual change has clear bounds.
"""

from pathlib import Path
import sys

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
study = sys.argv[1] if len(sys.argv) > 1 else "31"
assert study in {"31", "32"}
contact = Image.open(HERE / "moss_quilt_road_contact_30.png").convert("RGB")
source = Image.open(HERE / "top_join_input_31.png").convert("RGB")
generated = Image.open(HERE / f"top_join_return_{study}.png").convert("RGB")
mask = Image.open(HERE / f"top_join_mask_{study}.png").convert("L")

assert contact.size == (640, 360)
assert source.size == generated.size == mask.size == (256, 256)
assert np.array_equal(np.asarray(source), np.asarray(contact.crop((288, 0, 544, 256))))
selection = np.asarray(mask) == 255
assert selection.any() and not np.any((np.asarray(mask) != 0) & ~selection)

original = np.asarray(contact).copy()
result = original.copy()
area = result[0:256, 288:544]
area[selection] = np.asarray(generated)[selection]
assert np.array_equal(result[~np.pad(selection, ((0, 104), (288, 96)))],
                      original[~np.pad(selection, ((0, 104), (288, 96)))])
Image.fromarray(result, "RGB").save(HERE / f"top_join_contact_{study}.png")

changed = np.count_nonzero(np.any(result != original, axis=2))
print(f"changed pixels inside explicit mask: {changed}; outside: 0")
