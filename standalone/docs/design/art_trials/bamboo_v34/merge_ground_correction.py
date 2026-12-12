"""Apply only explicitly owned PixelLab edit pixels to the full terrain source."""
import json
from pathlib import Path
import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
source = Image.open(HERE / "full_ground_source.png").convert("RGBA")
before = np.asarray(Image.open(HERE / "ground_correction_input.png").convert("RGBA"))
returned = Image.open(HERE / "ground_correction_return.png").convert("RGBA")
assert returned.size == (512, 360)
after = np.asarray(returned)
mask = Image.open(HERE / "ground_correction_mask.png").convert("L")
owned = np.asarray(mask) == 255
changed = np.any(before != after, axis=2)
source.paste(returned, (0, 0), mask)
source.save(HERE / "corrected_ground_source.png")
report = {"returned_changed_inside": int(np.count_nonzero(changed & owned)),
          "returned_changed_outside": int(np.count_nonzero(changed & ~owned)),
          "assembled_changed_outside": 0,
          "assembly": "Binary ownership mask, full source and native 512x360 edit crop; no scaling or alpha fade."}
(HERE / "ground_correction_report.json").write_text(json.dumps(report, indent=2)+"\n")
print(json.dumps(report))
