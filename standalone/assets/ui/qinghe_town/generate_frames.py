"""Deterministic pixel authoring for the Qinghe HUD 9-slice frames (v3 art pass).

Run from the repo root: python godot/assets/ui/qinghe_town/generate_frames.py
Writes frame_panel_24.png (24x24, 4px slice margins) and focus_corners_24.png
(24x24, 8px slice margins). Sizes/margins are pinned by test_qinghe_town_ui_p0.
Look: black-lacquer panel, antique gold rim, hui-wen (回纹) corner keys.
"""
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
OUTLINE = (16, 11, 9, 255)
GOLD = (176, 132, 62, 255)
GOLD_HI = (226, 190, 118, 255)
GOLD_LO = (118, 84, 40, 255)
LACQUER = (58, 30, 22, 255)
INK = (22, 17, 14, 236)
INK_GRAIN = (30, 23, 18, 236)


def frame_panel() -> Image.Image:
    im = Image.new("RGBA", (24, 24), (0, 0, 0, 0))
    px = im.load()
    for y in range(24):
        for x in range(24):
            d = min(x, y, 23 - x, 23 - y)
            if d == 0:
                c = OUTLINE
            elif d == 1:
                c = GOLD_HI if (x == 1 or y == 1) else GOLD_LO
                if x == 1 and y == 23 - 1 or y == 1 and x == 23 - 1:
                    c = GOLD
            elif d == 2:
                c = LACQUER
            elif d == 3:
                c = OUTLINE
            else:
                c = INK_GRAIN if (x * 7 + y * 3) % 11 == 0 else INK
            px[x, y] = c
    # Corner keys: a 4x4 gold hook inside each corner cell (stays inside the 4px slice).
    key = ["GGGO", "G..O", "G.GO", "OOOO"]
    for cx, cy, fx, fy in ((0, 0, 1, 1), (23, 0, -1, 1), (0, 23, 1, -1), (23, 23, -1, -1)):
        for j, row in enumerate(key):
            for i, ch in enumerate(row):
                x, y = cx + fx * i, cy + fy * j
                if ch == "G":
                    px[x, y] = GOLD_HI if (fx > 0 and fy > 0) else GOLD
                elif ch == "O":
                    px[x, y] = OUTLINE
    # Transparent outer corner pixel softens the silhouette.
    for x, y in ((0, 0), (23, 0), (0, 23), (23, 23)):
        px[x, y] = (0, 0, 0, 0)
    return im


def focus_corners() -> Image.Image:
    im = Image.new("RGBA", (24, 24), (0, 0, 0, 0))
    px = im.load()
    bright = (246, 214, 138, 255)
    for cx, cy, fx, fy in ((0, 0, 1, 1), (23, 0, -1, 1), (0, 23, 1, -1), (23, 23, -1, -1)):
        for i in range(7):
            px[cx + fx * i, cy] = OUTLINE
            px[cx, cy + fy * i] = OUTLINE
            px[cx + fx * i, cy + fy * 1] = bright if i else OUTLINE
            px[cx + fx * 1, cy + fy * i] = bright if i else OUTLINE
        px[cx + fx * 2, cy + fy * 2] = bright
        px[cx + fx * 3, cy + fy * 3] = GOLD
    return im


if __name__ == "__main__":
    frame_panel().save(HERE / "frame_panel_24.png")
    focus_corners().save(HERE / "focus_corners_24.png")
    print("wrote frame_panel_24.png, focus_corners_24.png")
