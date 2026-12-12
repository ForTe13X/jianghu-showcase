"""Annotate the V19 whole-region capture with proposed ground ownership."""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFont


ROOT = Path(__file__).resolve().parent
base = Image.open(ROOT / "cliff_west_wall_v19_full.png").convert("RGBA")
layer = Image.new("RGBA", base.size, (0, 0, 0, 0))
draw = ImageDraw.Draw(layer)


def screen(point):
    x, y = point
    return round(26 + 0.6 * x), round(14 + 0.6 * y)


def polygon(points, fill, outline):
    mapped = [screen(p) for p in points]
    draw.polygon(mapped, fill=fill)
    draw.line(mapped + mapped[:1], fill=outline, width=3, joint="curve")


# Proposed material ownership, not a collision or action-geometry edit.
polygon(
    [(338, 780), (548, 762), (808, 782), (1000, 784),
     (1030, 841), (967, 925), (704, 954), (430, 933), (322, 888)],
    (63, 164, 170, 61), (94, 211, 216, 210),
)
polygon(
    [(986, 789), (1188, 752), (1382, 800), (1480, 912),
     (1500, 1152), (973, 1152), (955, 1020)],
    (208, 166, 84, 52), (246, 196, 98, 210),
)
polygon(
    [(1137, 900), (1347, 885), (1494, 949), (1500, 1152),
     (1178, 1152), (1090, 1030)],
    (81, 136, 192, 58), (119, 185, 243, 225),
)

# Route stays owned by its already-tested Bezier geometry.
draw.line([screen(p) for p in [(1102, 687), (1070, 820), (1040, 1152)]],
          fill=(253, 221, 140, 240), width=12, joint="curve")
draw.line([screen(p) for p in [(1070, 820), (770, 842), (470, 870)]],
          fill=(253, 221, 140, 240), width=12, joint="curve")

for point in [(1195, 965), (1370, 930)]:
    x, y = screen(point)
    draw.ellipse((x - 23, y - 13, x + 23, y + 13),
                 outline=(237, 241, 244, 255), width=3)

result = Image.alpha_composite(base, layer).convert("RGB")
labels = ImageDraw.Draw(result)
font_path = Path("C:/Windows/Fonts/arialbd.ttf")
font = ImageFont.truetype(str(font_path), 18) if font_path.exists() else ImageFont.load_default()
small = ImageFont.truetype(str(font_path), 14) if font_path.exists() else ImageFont.load_default()
labels.text((42, 24), "CLIFF LOWER SHELF / MATERIAL OWNERSHIP V27", font=font,
            fill=(238, 245, 243))
labels.text((42, 57), "Planning overlay only - keep V19 routes and collisions", font=small,
            fill=(208, 223, 229))
labels.text((242, 630), "WEST WORN STONE", font=small, fill=(120, 224, 221))
labels.text((590, 641), "SOUTH LANDING", font=small, fill=(255, 213, 130))
labels.text((956, 636), "SCREE SHOULDER", font=small, fill=(140, 202, 251))
labels.text((40, 670), "Yellow: tested Bezier corridor   White rings: protect prop contact", font=small,
            fill=(229, 231, 222))
result.save(ROOT / "CLIFF_SOUTH_GROUND_BLUEPRINT_V27.png")
