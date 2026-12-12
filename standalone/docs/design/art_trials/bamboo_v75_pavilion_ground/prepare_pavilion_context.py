from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent
CAMERA_WORLD_TOP_LEFT = (888, 340)
PATCH_WORLD_TOP_LEFT = (1088, 400)
PATCH_SIZE = (256, 160)

frame = Image.open(ROOT / "terrain_source_native_v75.png").convert("RGBA")
left = PATCH_WORLD_TOP_LEFT[0] - CAMERA_WORLD_TOP_LEFT[0]
top = PATCH_WORLD_TOP_LEFT[1] - CAMERA_WORLD_TOP_LEFT[1]
source = frame.crop((left, top, left + PATCH_SIZE[0], top + PATCH_SIZE[1]))
source.save(ROOT / "pavilion_ground_source_256x160.png")

mask = Image.new("RGB", PATCH_SIZE, "black")
ImageDraw.Draw(mask).polygon(
    [
        (39, 83), (59, 69), (91, 60), (135, 55), (175, 60),
        (199, 73), (210, 98), (197, 119), (174, 132),
        (128, 138), (76, 135), (44, 123), (29, 106),
    ],
    fill="white",
)
mask.save(ROOT / "pavilion_ground_mask_256x160.png")

preview = source.copy()
veil = Image.new("RGBA", PATCH_SIZE, (230, 180, 96, 0))
veil.putalpha(mask.convert("L").point(lambda value: 90 if value else 0))
preview.alpha_composite(veil)
preview.save(ROOT / "pavilion_ground_mask_preview_256x160.png")

print({"source_size": source.size, "mask_pixels": sum(1 for pixel in mask.getdata() if pixel == (255, 255, 255))})
