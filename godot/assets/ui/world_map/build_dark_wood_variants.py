#!/usr/bin/env python3
"""Build deterministic dark-wood variants from the reusable PixelLab UI sources."""

from pathlib import Path

from PIL import Image, ImageEnhance


ROOT = Path(__file__).resolve().parent
SOURCES = {
    "wuxia_panel_96.png": "wood_panel_96.png",
    "wuxia_tab_96x32.png": "wood_tab_96x32.png",
    "wuxia_bar_192x32.png": "wood_bar_192x32.png",
}


def wood_pixel(pixel: tuple[int, int, int, int]) -> tuple[int, int, int, int]:
    red, green, blue, alpha = pixel
    if alpha == 0:
        return pixel
    value = max(red, green, blue)
    # Preserve PixelLab's brass joinery while shifting jade lacquer into rosewood.
    if red > blue * 1.25 and green > blue * 1.15:
        return (int(red * 0.78), int(green * 0.66), int(blue * 0.48), alpha)
    return (int(value * 0.48), int(value * 0.25), int(value * 0.18), alpha)


for source_name, output_name in SOURCES.items():
    source = Image.open(ROOT / source_name).convert("RGBA")
    wood = Image.new("RGBA", source.size)
    wood.putdata([wood_pixel(pixel) for pixel in source.getdata()])
    wood = ImageEnhance.Contrast(wood).enhance(1.18)
    wood.save(ROOT / output_name, optimize=True)
