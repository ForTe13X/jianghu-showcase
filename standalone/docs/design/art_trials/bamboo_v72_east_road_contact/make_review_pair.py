"""Place aligned Godot terrain captures side by side for seam review."""

from pathlib import Path

from PIL import Image, ImageDraw


HERE = Path(__file__).resolve().parent
AREA = (260, 200, 980, 460)


def main() -> None:
    before = Image.open(HERE / "road_source.png").convert("RGB").crop(AREA)
    after = Image.open(HERE / "materials_blend_v72.png").convert("RGB").crop(AREA)
    result = Image.new("RGB", (before.width * 2, before.height + 28), (18, 22, 20))
    result.paste(before, (0, 28))
    result.paste(after, (before.width, 28))
    draw = ImageDraw.Draw(result)
    draw.text((8, 8), "V71 before: hard contact", fill=(235, 229, 203))
    draw.text((before.width + 8, 8), "V72 candidate: blended road", fill=(235, 229, 203))
    result.save(HERE / "road_before_after_v72.png")


if __name__ == "__main__":
    main()
