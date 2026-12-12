"""Prepare a native terrain-only PixelLab context for the east road join."""

from pathlib import Path

from PIL import Image, ImageDraw


HERE = Path(__file__).resolve().parent
# Camera center (1408,560), logical 640x360 and 2x window stretch.
# Native context: world [1280,1536) x [480,608).
SCREEN_CROP = (384, 200, 896, 456)


def main() -> None:
    source = Image.open(HERE / "road_source.png").convert("RGBA")
    crop = source.crop(SCREEN_CROP).resize((256, 128), Image.Resampling.NEAREST)
    crop.save(HERE / "road_context_256x128.png")
    mask = Image.new("RGB", crop.size, "black")
    ImageDraw.Draw(mask).polygon(
        [(38, 38), (82, 42), (128, 44), (174, 37),
         (178, 102), (129, 108), (80, 119), (38, 122)],
        fill="white",
    )
    mask.save(HERE / "road_join_mask_256x128.png")
    review = crop.convert("RGB")
    tint = Image.new("RGB", crop.size, (220, 70, 65))
    review.paste(Image.blend(review, tint, 0.36), mask=mask.convert("L"))
    review.save(HERE / "road_mask_review_256x128.png")


if __name__ == "__main__":
    main()
