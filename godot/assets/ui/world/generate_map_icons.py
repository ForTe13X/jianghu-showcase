"""Regenerate the world map terrain glyph sheet (7 x 12px, ink on transparent).

Run from the repo root:
  python godot/assets/ui/world/generate_map_icons.py

Column order matches WorldMapPanel.MAP_ICON_COLUMN:
  0 town · 1 forest · 2 ruin · 3 camp · 4 mountain · 5 grave · 6 unknown
"""
from __future__ import annotations

from pathlib import Path

from PIL import Image, ImageDraw

W = 12
INK = (42, 34, 27, 255)
GOLD = (140, 117, 81, 255)
OUT = Path(__file__).with_name("map_icons_12.png")


def _cell() -> tuple[Image.Image, ImageDraw.ImageDraw]:
    image = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    return image, ImageDraw.Draw(image)


def main() -> int:
    sheet = Image.new("RGBA", (W * 7, W), (0, 0, 0, 0))

    image, draw = _cell()  # town: gate under a roof
    draw.polygon([(1, 5), (6, 1), (11, 5)], fill=INK)
    draw.rectangle([2, 5, 10, 11], outline=INK)
    draw.rectangle([5, 8, 7, 11], fill=INK)
    sheet.paste(image, (0, 0))

    image, draw = _cell()  # forest: bamboo stalks
    draw.rectangle([3, 1, 4, 11], fill=INK)
    draw.rectangle([7, 3, 8, 11], fill=INK)
    draw.line([(2, 4), (5, 4)], fill=GOLD)
    draw.line([(6, 6), (9, 6)], fill=GOLD)
    sheet.paste(image, (W, 0))

    image, draw = _cell()  # ruin: broken pillars
    draw.rectangle([2, 4, 4, 11], fill=INK)
    draw.rectangle([7, 6, 9, 11], fill=INK)
    draw.line([(1, 11), (11, 11)], fill=INK)
    sheet.paste(image, (W * 2, 0))

    image, draw = _cell()  # camp: tent
    draw.polygon([(6, 2), (1, 11), (11, 11)], outline=INK)
    draw.line([(6, 5), (6, 11)], fill=INK)
    sheet.paste(image, (W * 3, 0))

    image, draw = _cell()  # mountain: peak with a lit face
    draw.polygon([(6, 2), (1, 10), (11, 10)], fill=INK)
    draw.polygon([(6, 2), (4, 5), (8, 5)], fill=GOLD)
    sheet.paste(image, (W * 4, 0))

    image, draw = _cell()  # grave: marker on a mound
    draw.rectangle([5, 2, 7, 7], fill=INK)
    draw.line([(3, 4), (9, 4)], fill=INK)
    draw.arc([1, 6, 11, 14], 180, 360, fill=INK)
    sheet.paste(image, (W * 5, 0))

    image, draw = _cell()  # unknown
    draw.arc([3, 1, 9, 7], 150, 20, fill=INK)
    draw.line([(6, 6), (6, 8)], fill=INK)
    draw.point((6, 10), fill=INK)
    sheet.paste(image, (W * 6, 0))

    sheet.save(OUT)
    print(f"-> {OUT}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
