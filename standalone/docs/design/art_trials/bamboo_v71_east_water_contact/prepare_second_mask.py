"""Mask the remaining southwest straight cut in the first water result."""

from pathlib import Path

from PIL import Image, ImageDraw


HERE = Path(__file__).resolve().parent


def main() -> None:
    source = Image.open(HERE / "pixellab_water_result_256.png").convert("RGB")
    mask = Image.new("RGB", (256, 256), "black")
    ImageDraw.Draw(mask).polygon(
        [(26, 141), (72, 143), (112, 166), (132, 211),
         (102, 233), (42, 229), (27, 195)],
        fill="white",
    )
    mask.save(HERE / "water_repair_mask2_256.png")
    tint = Image.new("RGB", (256, 256), (220, 70, 65))
    source.paste(Image.blend(source, tint, 0.36), mask=mask.convert("L"))
    source.save(HERE / "mask2_review_256.png")


if __name__ == "__main__":
    main()
