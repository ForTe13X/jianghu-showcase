"""Verify PixelLab's bounded Temple edit and extract only its owned pixels."""

from pathlib import Path

from PIL import Image


HERE = Path(__file__).resolve().parent
source = Image.open(HERE / "stair_contact_source_palette128_256.png").convert("RGBA")
edited = Image.open(HERE / "stair_contact_pixellab_raw_256.png").convert("RGBA")
mask = Image.open(HERE / "stair_contact_mask_256.png").convert("RGB")
assert source.size == edited.size == mask.size == (256, 256)

overlay = Image.new("RGBA", source.size, (0, 0, 0, 0))
source_px = source.load()
edit_px = edited.load()
mask_px = mask.load()
out_px = overlay.load()
changed_inside = 0
changed_outside = 0
for y in range(256):
    for x in range(256):
        if mask_px[x, y] == (255, 255, 255):
            out_px[x, y] = edit_px[x, y]
            changed_inside += source_px[x, y] != edit_px[x, y]
        elif source_px[x, y] != edit_px[x, y]:
            changed_outside += 1

print(f"changed_inside={changed_inside} changed_outside={changed_outside}")
if changed_outside:
    raise SystemExit("PixelLab changed unmasked source pixels")
overlay.save(HERE / "stair_contact_overlay_256.png")
