"""Prepare native-scale PixelLab inpaint context around the east water cut."""

from pathlib import Path

from PIL import Image, ImageDraw


HERE = Path(__file__).resolve().parent
SOURCE = HERE / "materials_source.png"

# Camera center (1280,720), logical 640x360 and 2x window stretch.
# The native context covers world [1152,1408) x [580,836).
SCREEN_CROP = (384, 80, 896, 592)


def main() -> None:
    source = Image.open(SOURCE).convert("RGBA")
    crop = source.crop(SCREEN_CROP).resize((256, 256), Image.Resampling.NEAREST)
    crop.save(HERE / "water_context_256.png")

    mask = Image.new("RGB", crop.size, "black")
    draw = ImageDraw.Draw(mask)
    # The mask includes the right and bottom canvas cuts, with a band of
    # surrounding moss. It excludes the road at the top and the west bank.
    draw.polygon(
        [(150, 66), (218, 64), (244, 83), (244, 221),
         (225, 231), (78, 228), (75, 183), (128, 154)],
        fill="white",
    )
    mask.save(HERE / "water_repair_mask_256.png")

    review = crop.convert("RGB")
    tint = Image.new("RGB", crop.size, (220, 70, 65))
    review.paste(Image.blend(review, tint, 0.36), mask=mask.convert("L"))
    review.save(HERE / "mask_review_256.png")


if __name__ == "__main__":
    main()
