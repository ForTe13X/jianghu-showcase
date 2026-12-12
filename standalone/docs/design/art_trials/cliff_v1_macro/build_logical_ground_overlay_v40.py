"""Feather the V38 PixelLab ground plate across a wider material join."""

from pathlib import Path

from PIL import Image, ImageFilter


ROOT = Path(__file__).resolve().parent
source = Image.open(ROOT / "cliff_lower_south_inpaint_v38_raw.png").convert("RGBA")
mask = Image.open(ROOT / "cliff_lower_south_mask_v38.png").convert("L")
source.putalpha(mask.filter(ImageFilter.GaussianBlur(28)))
source.save(ROOT / "cliff_lower_south_overlay_v40.png")
