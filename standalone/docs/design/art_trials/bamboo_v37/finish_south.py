"""Replace the V36 straight south cut with exact native moss source pixels."""
import hashlib
import json
from pathlib import Path
import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
V35 = HERE.parent / "bamboo_v35"
V36 = HERE.parent / "bamboo_v36"
source = np.asarray(Image.open(V35 / "runtime_shaded_context.png").convert("RGB"))
base = np.asarray(Image.open(V36 / "extended_ground.png").convert("RGB"))
yy, xx = np.mgrid[:512, :1042]
# An irregular bank of moss continues the existing native terrain. Preserve the
# V34 upper interior, road ownership, and exact outer32px ring. Every selected
# pixel comes from the same coordinate of the native atlas-built context.
detail = (source[:, :, 1].astype(float) - 55.0) * 0.3
edge = 407 + 17*np.sin(xx/49) + 8*np.sin(xx/17) + 4*np.sin(xx/6) + detail
mask = (xx >= 32) & (xx < 1010) & (yy >= edge) & (yy < 480)
result = base.copy()
result[mask] = source[mask]
roads = np.asarray(Image.open(V35 / "road_ownership.png").convert("L")) > 0
# The older atlas-built context also contains its previous spine. Do not
# reintroduce that retired dirt spur beside the new stone bypass. Those pixels
# use native moss one64px cell to the left, at the same row, without scaling.
old_dirt = (source[:, :, 0] > source[:, :, 1].astype(float)*1.15) \
    & (source[:, :, 0] > 70) & (source[:, :, 1] > source[:, :, 2].astype(float)*1.2)
retired_dirt = mask & old_dirt & ~roads
assert not retired_dirt[:, :64].any()
result[retired_dirt] = np.roll(source, 64, axis=1)[retired_dirt]
ring = (xx < 32) | (xx >= 1010) | (yy < 32) | (yy >= 480)
assert np.array_equal(result[ring], base[ring])
assert np.array_equal(result[64:352, 64:672], base[64:352, 64:672])
assert np.array_equal(result[~mask], base[~mask])
Image.fromarray(np.uint8(mask)*255).save(HERE / "south_native_ownership.png")
Image.fromarray(result).save(HERE / "extended_ground.png")
ground = result.copy()
ground[roads] = np.asarray(Image.open(V35 / "ground.png").convert("RGB"))[roads]
Image.fromarray(ground).save(HERE / "ground.png")
record = {"source": "../bamboo_v35/runtime_shaded_context.png",
          "input": "../bamboo_v36/extended_ground.png",
          "source_sha256": hashlib.sha256((V35 / "runtime_shaded_context.png").read_bytes()).hexdigest(),
          "input_sha256": hashlib.sha256((V36 / "extended_ground.png").read_bytes()).hexdigest(),
          "owned_pixels": int(mask.sum()), "changed_pixels": int(np.any(result != base, axis=2).sum()),
          "native_pixel_selection_only": True, "outer_ring_unchanged": True,
          "retired_old_road_pixels_replaced_from_native_cell_left": int(retired_dirt.sum()),
          "road_pixels_unchanged": int(roads.sum()),
          "ground_sha256": hashlib.sha256((HERE / "ground.png").read_bytes()).hexdigest()}
(HERE / "south_finish.json").write_text(json.dumps(record, indent=2)+"\n")
print(json.dumps(record))
