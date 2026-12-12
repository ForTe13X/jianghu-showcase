"""Finish rejected north patch using exact existing PixelLab atlas pixels.

No new painting, resampling, recoloring or alpha blend: select either a returned
PixelLab pixel or the existing shaded native terrain pixel at the same world
coordinate. Curved binary ownership keeps the ring and roads exact.
"""
import hashlib
import json
from pathlib import Path
import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
OLD = HERE.parent / "bamboo_v35"
source = np.asarray(Image.open(OLD / "runtime_shaded_context.png").convert("RGB"))
base = Image.open(OLD / "extended_ground.png").convert("RGB")
for stage, xy in [("south_west", (0, 256)), ("east", (530, 0)), ("south_east", (480, 256))]:
    base.paste(Image.open(HERE / f"{stage}_return.png").convert("RGB"), xy,
               Image.open(HERE / f"{stage}_mask.png").convert("L"))
before = np.asarray(base).copy()
yy, xx = np.mgrid[:512, :1042]
inner = (xx >= 32) & (xx < 1010) & (yy >= 32) & (yy < 480)
# Natural moss edge: broad variation plus source-texture edge detail. The left
# end tapers to the immutable top ring before touching retained V34 ground.
detail = (source[:, :, 1].astype(float) - 55.0) * 0.22
depth = 142 + 48*np.exp(-((xx-908)/105)**2) + 12*np.sin(xx/21) + 4*np.sin(xx/6)
depth = 32 + (depth-32) * np.clip((xx-672)/44, 0, 1)
north = (xx >= 672) & (yy < depth + detail) & inner
# Remove the east return's unsolicited short dirt spur near the outside edge.
# Same-coordinate context there is ground, not an added gameplay path.
left_edge = 946 + 12*np.sin(yy/23) + 5*np.sin(yy/7) + detail
east = (xx > left_edge) & (yy >= 176) & inner
mask = north | east
result = before.copy()
result[mask] = source[mask]
ring = ~inner
reference = np.asarray(Image.open(OLD / "extended_ground.png").convert("RGB"))
assert np.array_equal(result[ring], reference[ring])
assert np.array_equal(result[64:352, 64:672], reference[64:352, 64:672])
assert np.array_equal(result[~mask], before[~mask])
Image.fromarray(before).save(HERE / "generated_assembly_before_finish.png")
Image.fromarray(np.uint8(mask)*255).save(HERE / "native_boundary_ownership.png")
Image.fromarray(result).save(HERE / "extended_ground.png")
roads = np.asarray(Image.open(OLD / "road_ownership.png").convert("L")) > 0
ground = result.copy()
ground[roads] = np.asarray(Image.open(OLD / "ground.png").convert("RGB"))[roads]
Image.fromarray(ground).save(HERE / "ground.png")
record = {"native_source": "../bamboo_v35/runtime_shaded_context.png",
          "native_source_sha256": hashlib.sha256((OLD / "runtime_shaded_context.png").read_bytes()).hexdigest(),
          "rejected_north_return": "north_return.png", "selection_pixels": int(mask.sum()),
          "changed_pixels": int(np.any(before != result, axis=2).sum()),
          "unscaled_same_coordinate_source_selection": True,
          "outer_ring_unchanged": True, "v34_upper_interior_unchanged": True,
          "preserved_road_pixels": int(roads.sum()),
          "ground_sha256": hashlib.sha256((HERE / "ground.png").read_bytes()).hexdigest()}
(HERE / "native_boundary_finish.json").write_text(json.dumps(record, indent=2) + "\n")
print(json.dumps(record))
