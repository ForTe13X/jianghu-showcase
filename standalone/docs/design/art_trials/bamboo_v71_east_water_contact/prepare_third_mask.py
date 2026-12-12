"""Mask the remaining upper-right water edge while protecting the road."""

from pathlib import Path

from PIL import Image, ImageDraw


HERE = Path(__file__).resolve().parent


def main() -> None:
    source = Image.open(HERE / "pixellab_water_result2_256.png").convert("RGB")
    mask = Image.new("RGB", (256, 256), "black")
    ImageDraw.Draw(mask).polygon(
        [(151, 18), (241, 18), (246, 96),
         (219, 115), (176, 101), (150, 73)],
        fill="white",
    )
    mask.save(HERE / "water_repair_mask3_256.png")
    tint = Image.new("RGB", (256, 256), (220, 70, 65))
    source.paste(Image.blend(source, tint, 0.36), mask=mask.convert("L"))
    source.save(HERE / "mask3_review_256.png")


if __name__ == "__main__":
    main()
