#!/usr/bin/env python3
"""Grade the PixelLab China atlas toward deeper ink, earth, and river colours."""

from pathlib import Path

from PIL import Image, ImageChops, ImageEnhance


ROOT = Path(__file__).resolve().parent


def grade(source_name: str, output_name: str) -> None:
    source = Image.open(ROOT / source_name).convert("RGB")
    graded = ImageEnhance.Color(source).enhance(0.72)
    graded = ImageEnhance.Contrast(graded).enhance(1.34)
    graded = ImageEnhance.Brightness(graded).enhance(0.70)
    graded = ImageChops.multiply(graded, Image.new("RGB", graded.size, (220, 224, 205)))
    graded.save(ROOT / output_name, optimize=True)


grade("china_concept_688x384.png", "china_concept_deep_688x384.png")
grade("qinghe_terrain_atlas.png", "qinghe_terrain_atlas_deep.png")
