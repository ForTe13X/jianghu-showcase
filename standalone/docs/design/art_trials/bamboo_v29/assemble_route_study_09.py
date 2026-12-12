"""Recompose PixelLab Trial 05 as a terrain-only layout study.

This is an art review output, not runtime terrain. The source painting supplies
the moss and earth pixels; geometry follows the Block 1 V28 blueprint.
"""

from pathlib import Path
import math
import argparse

import numpy as np
from PIL import Image, ImageFilter

ROOT = Path(__file__).resolve().parent
SOURCE = ROOT / "terrain_base_trial_05.png"
OUTPUT = ROOT / "terrain_route_study_09.png"


def blend(a: np.ndarray, b: np.ndarray, weight: float) -> np.ndarray:
    return np.rint(a * (1.0 - weight) + b * weight).astype(np.uint8)


def ramp(x: int, lo: int, hi: int) -> float:
    return max(0.0, min(1.0, (x - lo) / (hi - lo)))


def route_x(y: int) -> float:
    knots = [(0, 138), (60, 136), (120, 140), (180, 132),
             (240, 130), (300, 119), (360, 125)]
    for (ya, xa), (yb, xb) in zip(knots, knots[1:]):
        if y <= yb:
            return xa + (xb - xa) * ((y - ya) / (yb - ya))
    return 125


def source_route_x(y: int) -> float:
    knots = [(0, 316), (60, 309), (120, 302), (180, 304),
             (240, 323), (300, 326), (360, 328)]
    for (ya, xa), (yb, xb) in zip(knots, knots[1:]):
        if y <= yb:
            return xa + (xb - xa) * ((y - ya) / (yb - ya))
    return 328


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--ground", type=Path, help="PixelLab moss-only 640x360 material")
    parser.add_argument("--water-source", action="store_true", help="Scale a small PixelLab water segment instead of authored flat water")
    parser.add_argument("--output", type=Path, default=OUTPUT)
    args = parser.parse_args()
    original = np.asarray(Image.open(SOURCE).convert("RGBA"), dtype=np.uint8)
    result = np.asarray(Image.open(args.ground).convert("RGBA"), dtype=np.uint8).copy() if args.ground else original.copy()
    if result.shape != (360, 640, 4):
        raise ValueError("Ground material must be native 640x360")
    # Remove the incorrectly placed central trail using PixelLab moss from the
    # same y row. Feather only the two vertical join zones.
    if not args.ground:
        for y in range(360):
            for x in range(255, 390):
                sample_x = 115 + (x - 255)
                weight = min(ramp(x, 255, 275), 1.0 - ramp(x, 370, 390))
                result[y, x] = blend(original[y, x], original[y, sample_x], weight)
    # Replace the oversized original water with more of the same terrain. This
    # uses one broad source strip rather than a 32px repeating tile pattern.
    if not args.ground:
        waterless = result.copy()
        for y in range(360):
            for x in range(405, 640):
                sample_x = 130 + (x - 405)
                weight = ramp(x, 405, 432)
                result[y, x] = blend(waterless[y, x], waterless[y, sample_x], weight)
    # Shift only the PixelLab-painted worn trail onto the exact approved route.
    # The 44px material strip keeps its organic shoulder; joins feather over 12px.
    for y in range(360):
        source_center = source_route_x(y)
        center = route_x(y)
        for dx in range(-44, 45):
            x = round(center + dx)
            sx = round(source_center + dx)
            weight = min(1.0, max(0.0, (44 - abs(dx)) / 12.0))
            result[y, x] = blend(result[y, x], original[y, sx], weight)
    if args.water_source:
        # A compact water-and-bank cut from the same PixelLab painting; its
        # transparent ownership mask is confined to the source water contour.
        crop = original[0:185, 430:550].copy()
        wet = (crop[:, :, 2] > crop[:, :, 0] + 8) & (crop[:, :, 2] > crop[:, :, 1] + 5)
        mask = Image.fromarray((wet * 255).astype(np.uint8), "L").filter(ImageFilter.MaxFilter(17))
        bank_image = Image.fromarray(crop, "RGBA").resize((120, 185), Image.Resampling.NEAREST)
        mask = mask.resize((120, 185), Image.Resampling.NEAREST)
        mask_array = np.asarray(mask).copy()
        for y in range(185):
            active = np.flatnonzero(mask_array[y])
            if active.size:
                taper = min(1.0, y / 28.0, (184 - y) / 26.0)
                middle = (int(active[0]) + int(active[-1])) / 2.0
                half_width = (int(active[-1]) - int(active[0])) / 2.0 * taper
                for x in active:
                    if abs(x - middle) > half_width:
                        mask_array[y, x] = 0
        base = Image.fromarray(result, "RGBA")
        base.paste(bank_image, (460, 82), Image.fromarray(mask_array, "L"))
        result = np.asarray(base, dtype=np.uint8)
    else:
        # A small shallow slate meander drawn from the PixelLab source-water
        # palette; retained as a comparison for the source-water alternative.
        bank = np.array([66, 62, 53, 255], dtype=np.uint8)
        water = np.array([65, 83, 93, 255], dtype=np.uint8)
        glint = np.array([76, 96, 104, 255], dtype=np.uint8)
        for y in range(82, 305):
            taper = min(1.0, (y - 82) / 25.0, (305 - y) / 27.0)
            center = 516 + 19 * math.sin((y - 83) / 64.0) + 6 * math.sin(y / 19.0)
            half = (20 + 4 * math.sin(y / 31.0)) * taper
            for x in range(max(0, int(center - half - 7)), min(640, int(center + half + 8))):
                edge = 1.5 * math.sin(y * 0.37 + x * 0.17)
                distance = abs(x - center)
                if distance <= half + 4 + edge:
                    result[y, x] = bank
                if distance <= half + edge:
                    result[y, x] = glint if (x + 3 * y) % 53 == 0 else water
    Image.fromarray(result, "RGBA").save(args.output)
    print(args.output)


if __name__ == "__main__":
    main()
