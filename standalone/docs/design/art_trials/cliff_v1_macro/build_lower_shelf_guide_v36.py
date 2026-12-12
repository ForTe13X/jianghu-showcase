"""Macro-only geometry guide with one path and gradual scree ownership."""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter


ROOT = Path(__file__).resolve().parent
guide = Image.new("RGB", (688, 384), "#475b65")
draw = ImageDraw.Draw(guide)

# Broad shared shelf rock, with a gradual shoulder rather than an isolated disc.
draw.polygon(
    [(325, 65), (484, 81), (687, 135), (687, 383), (340, 383),
     (288, 270), (309, 146)],
    fill="#3d545e",
)
draw.polygon(
    [(426, 132), (620, 156), (687, 182), (687, 383), (475, 383),
     (358, 279), (374, 189)],
    fill="#354f5a",
)

# Only the traversed Bezier network is relatively light. No circular markers.
draw.line(
    [(-20, 88), (72, 83), (155, 85), (234, 77), (295, 78), (335, 102)],
    fill="#6a8089", width=112, joint="curve",
)
draw.line(
    [(335, 102), (313, 154), (277, 221), (252, 305), (242, 405)],
    fill="#6a8089", width=104, joint="curve",
)
draw.line(
    [(335, 102), (390, 95), (447, 113), (488, 142)],
    fill="#657b85", width=82, joint="curve",
)

guide = guide.filter(ImageFilter.GaussianBlur(9))
guide.save(ROOT / "CLIFF_LOWER_SHELF_LAYOUT_GUIDE_V36.png")
