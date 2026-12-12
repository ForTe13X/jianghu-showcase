"""Keep the accepted source pixels outside the V38 ground edit transparent."""

from pathlib import Path

from PIL import Image, ImageFilter


ROOT = Path(__file__).resolve().parent
source = Image.open(ROOT / "cliff_lower_south_inpaint_v38_raw.png").convert("RGBA")
mask = Image.open(ROOT / "cliff_lower_south_mask_v38.png").convert("L")
source.putalpha(mask.filter(ImageFilter.GaussianBlur(5)))
source.save(ROOT / "cliff_lower_south_overlay_v39.png")
