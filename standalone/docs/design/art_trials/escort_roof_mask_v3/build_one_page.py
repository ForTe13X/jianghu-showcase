"""Build a planning-only Escort V3 one-page design sheet from owned project evidence."""

from __future__ import annotations

from pathlib import Path

from PIL import Image, ImageDraw, ImageFont, ImageOps


HERE = Path(__file__).resolve().parent
TRIAL = HERE.parent / "escort_roof_mask_v2"
CANVAS = (3200, 2000)
BG = "#101d22"
PANEL = "#192b30"
EDGE = "#4a6869"
TEXT = "#eef1dc"
MUTED = "#a9bfbc"
GOLD = "#f3c77b"
CYAN = "#77d0d1"
CORAL = "#e99885"


def font(size: int, bold: bool = False) -> ImageFont.FreeTypeFont:
    name = "seguisb.ttf" if bold else "segoeui.ttf"
    return ImageFont.truetype(str(Path(r"C:\Windows\Fonts") / name), size)


def wrapped(draw: ImageDraw.ImageDraw, content: str, x: int, y: int,
            max_width: int, face: ImageFont.FreeTypeFont, fill: str,
            gap: int = 8) -> int:
    line = ""
    lines: list[str] = []
    for word in content.split():
        candidate = word if not line else line + " " + word
        if draw.textbbox((0, 0), candidate, font=face)[2] <= max_width:
            line = candidate
        else:
            if line:
                lines.append(line)
            line = word
    if line:
        lines.append(line)
    height = face.size + gap
    for index, value in enumerate(lines):
        draw.text((x, y + index * height), value, font=face, fill=fill)
    return y + len(lines) * height


def label(draw: ImageDraw.ImageDraw, x: int, y: int, text: str,
          color: str = GOLD, size: int = 29) -> None:
    draw.text((x, y), text, font=font(size, True), fill=color)


def screenshot_card(page: Image.Image, draw: ImageDraw.ImageDraw, index: int,
                    title: str, filename: str, finding: str) -> None:
    x = 64 + index * 1030
    y = 1470
    draw.rounded_rectangle((x, y, x + 1000, y + 450), radius=22,
                           fill=PANEL, outline=EDGE, width=3)
    label(draw, x + 28, y + 20, title, CYAN, 28)
    source = Image.open(TRIAL / filename).convert("RGB")
    thumb = ImageOps.fit(source, (940, 310), method=Image.Resampling.LANCZOS,
                         centering=(0.5, 0.5))
    page.paste(thumb, (x + 30, y + 72))
    wrapped(draw, finding, x + 30, y + 395, 940, font(23), TEXT, 2)


def main() -> None:
    source = Image.open(HERE / "ESCORT_V3_LAYOUT_2048x1152.png").convert("RGB")
    assert source.size == (2704, 1480)
    world = source.crop((48, 190, 2096, 1342))
    assert world.size == (2048, 1152)
    page = Image.new("RGB", CANVAS, BG)
    draw = ImageDraw.Draw(page)

    label(draw, 68, 34, "ESCORT YARD", GOLD, 72)
    draw.text((70, 123), "V3 | One continuous forest, courtyard and farm region",
              font=font(34), fill=TEXT)
    draw.rounded_rectangle((2760, 42, 3135, 113), radius=18,
                           fill="#473838", outline=CORAL, width=2)
    draw.text((2791, 58), "DESIGN / OPT-IN", font=font(30, True), fill=CORAL)
    draw.text((70, 182), "2026-10-04  •  source-aligned illustration  •  no runtime art or normal-scene admission",
              font=font(25), fill=MUTED)

    draw.rounded_rectangle((64, 270, 2158, 1428), radius=20,
                           fill=PANEL, outline=EDGE, width=3)
    page.paste(world, (87, 273))
    draw.rounded_rectangle((87, 273, 2135, 1425), radius=2,
                           outline=CYAN, width=3)
    draw.rounded_rectangle((174, 290, 948, 348), radius=10, fill="#0d2026")
    draw.text((194, 302), "MAIN ILLUSTRATION  |  2048 × 1152 WORLD",
              font=font(28, True), fill=TEXT)

    draw.rounded_rectangle((2200, 270, 3135, 1428), radius=22,
                           fill=PANEL, outline=EDGE, width=3)
    x = 2244
    y = 305
    label(draw, x, y, "PLAYER PROMISE", GOLD, 34)
    y = wrapped(draw,
                "Approach through a dense woodland corridor, enter a ruined escort courtyard, then follow one legible lane toward the farm and clue.",
                x, y + 56, 835, font(30), TEXT, 10) + 26
    draw.line((x, y, 3085, y), fill=EDGE, width=3)
    y += 24
    label(draw, x, y, "SPATIAL DECISIONS", CYAN, 31)
    y += 56
    for item in (
        "Road cores join as one surface; the west end bends into a wagon clearing.",
        "Forest is a connected flank with rooted trees and an open playable route.",
        "The approved 688 × 384 courtyard remains pixel-exact; only classified backdrop opens.",
        "East fields, crops and milestone share one ground palette and scale.",
    ):
        draw.ellipse((x, y + 10, x + 15, y + 25), fill=GOLD)
        y = wrapped(draw, item, x + 29, y, 800, font(28), TEXT, 7) + 14
    draw.line((x, y, 3085, y), fill=EDGE, width=3)
    y += 24
    label(draw, x, y, "REFERENCE ROLES", CYAN, 31)
    y += 58
    y = wrapped(draw, "Stoneshard: winding road, joined forest and readable clearings.",
                x, y, 835, font(27), TEXT) + 12
    y = wrapped(draw, "Wandering Sword: layered compound and terrain silhouette.",
                x, y, 835, font(27), TEXT) + 26
    draw.line((x, y, 3085, y), fill=EDGE, width=3)
    y += 24
    label(draw, x, y, "GATE ORDER", GOLD, 31)
    y += 56
    for step in (
        "1  Five aligned native Godot cameras",
        "2  Exact-scene route, seven E actions, collision",
        "3  Cold Continue, focused tests, full regression",
    ):
        y = wrapped(draw, step, x, y, 830, font(26), TEXT, 6) + 11

    screenshot_card(page, draw, 0, "DETAIL A  |  NORTH ROOF",
                    "escort_whole_v2_north.png",
                    "Replace classified pale backdrop; protect roof/facade pixels.")
    screenshot_card(page, draw, 1, "DETAIL B  |  GATE JUNCTION",
                    "escort_whole_v2_gate.png",
                    "One road union and ground contact beneath the original gate.")
    screenshot_card(page, draw, 2, "DETAIL C  |  WEST CLEARING",
                    "escort_whole_v2_west.png",
                    "End the soil inside a playable, tree-backed wagon clearing.")
    path = HERE / "ESCORT_V3_ONE_PAGE_DESIGN.png"
    page.save(path)
    print(path)


if __name__ == "__main__":
    main()
