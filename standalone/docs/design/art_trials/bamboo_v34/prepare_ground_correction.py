"""Native crop and binary mask for PixelLab's west-floor correction."""
from pathlib import Path
from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
source = Image.open(HERE / "full_ground_source.png").convert("RGBA")
source.crop((0, 0, 512, 360)).save(HERE / "ground_correction_input.png")
mask = Image.new("RGB", (512, 360), "black")
ImageDraw.Draw(mask).polygon([(0,0),(116,0),(108,60),(140,90),(230,75),
                             (269,132),(250,214),(170,257),(109,262),
                             (117,320),(97,359),(0,359)], fill="white")
mask.save(HERE / "ground_correction_mask.png")
