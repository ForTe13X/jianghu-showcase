"""Planning-only native-canvas land-use guide for Temple to Blackwind travel."""

from pathlib import Path

from PIL import Image, ImageDraw


ROOT = Path(__file__).resolve().parent
image = Image.new("RGB", (608, 208), "#263a36")
draw = ImageDraw.Draw(image)

# Three connected ecology bands. These colors are role markers, not runtime art.
draw.polygon([(0, 0), (238, 0), (289, 66), (260, 208), (0, 208)], fill="#344a3d")
draw.polygon([(238, 0), (608, 0), (608, 208), (260, 208), (289, 66)], fill="#41463a")
draw.polygon([(422, 0), (608, 0), (608, 208), (463, 208), (440, 126)], fill="#5c4a38")


def cubic(a, b, c, d, t):
    u = 1 - t
    return (u**3 * a[0] + 3 * u*u*t * b[0] + 3 * u*t*t * c[0] + t**3 * d[0],
            u**3 * a[1] + 3 * u*u*t * b[1] + 3 * u*t*t * c[1] + t**3 * d[1])


road = [cubic((0, 105), (190, 97), (382, 113), (608, 105), i / 120) for i in range(121)]
draw.line(road, fill="#6a513c", width=52, joint="curve")
draw.line(road, fill="#ad8155", width=40, joint="curve")
draw.line(road, fill="#d0a771", width=2, joint="curve")

# Low contrast massing kept above and below the road's 36px clear core.
for x, y, radius in [(34, 23, 22), (83, 31, 28), (135, 24, 23), (207, 35, 30),
                     (61, 172, 27), (147, 183, 25), (224, 164, 24), (319, 29, 25),
                     (348, 177, 30), (409, 26, 19)]:
    draw.ellipse((x-radius, y-radius, x+radius, y+radius), fill="#24352d")
for x, y in [(480, 31), (530, 29), (561, 163), (504, 168)]:
    draw.rectangle((x-9, y-18, x+9, y+18), fill="#312c27")
    draw.rectangle((x-7, y-16, x+7, y+16), fill="#70604b")

# Human/caravan scale rule and safe centerline, not props to bake into the scene.
draw.rectangle((98, 89, 130, 121), outline="#f0db9b", width=1)
draw.text((97, 78), "32", fill="#f0db9b")
draw.text((6, 5), "TEMPLE WOOD", fill="#f0db9b")
draw.text((483, 5), "CAMP EDGE", fill="#f0db9b")
image.save(ROOT / "TEMPLE_CAMP_JOURNEY_LAYOUT_GUIDE_V1.png")
