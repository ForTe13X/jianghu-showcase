"""Test the bounded PixelLab west-contact repaint over the Study 32 camera."""

from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
original_image = Image.open(HERE / "top_join_contact_32.png").convert("RGB")
source = Image.open(HERE / "west_join_input_33.png").convert("RGB")
generated = Image.open(HERE / "west_join_return_33.png").convert("RGB")
mask = Image.open(HERE / "west_join_mask_33.png").convert("L")

assert original_image.size == (640, 360)
assert source.size == generated.size == mask.size == (256, 256)
assert np.array_equal(np.asarray(source), np.asarray(original_image.crop((160, 104, 416, 360))))
selection = np.asarray(mask) == 255
assert selection.any() and not np.any((np.asarray(mask) != 0) & ~selection)

before = np.asarray(original_image).copy()
after = before.copy()
area = after[104:360, 160:416]
area[selection] = np.asarray(generated)[selection]
full_selection = np.pad(selection, ((104, 0), (160, 224)))
assert np.array_equal(after[~full_selection], before[~full_selection])
Image.fromarray(after, "RGB").save(HERE / "west_join_contact_33.png")
print("changed pixels inside mask:", int(np.count_nonzero(np.any(after != before, axis=2))),
      "; outside: 0")
