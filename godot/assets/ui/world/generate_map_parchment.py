"""Deterministic parchment ink-map texture for WorldMapPanel (620x108).

Run from repo root: python godot/assets/ui/world/generate_map_parchment.py
Warm aged paper, fibre speckle, faint ink-wash mountain ridges and a river band, darkened
edges and a thin lacquer frame. Pure seeded-hash pixels: no runtime RNG involved.
"""
import math
from pathlib import Path

from PIL import Image

W, H = 620, 108
OUT = Path(__file__).resolve().parent / "map_parchment_620x108.png"


def h(x: int, y: int, s: int) -> float:
    n = (x * 374761393 + y * 668265263 + s * 982451653) & 0xFFFFFFFF
    n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((n ^ (n >> 16)) & 0xFFFF) / 65535.0


def smooth(x: float, y: float, s: int, cell: int) -> float:
    gx, gy = x / cell, y / cell
    x0, y0 = int(gx), int(gy)
    fx, fy = gx - x0, gy - y0
    fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
    a = h(x0, y0, s) * (1 - fx) + h(x0 + 1, y0, s) * fx
    b = h(x0, y0 + 1, s) * (1 - fx) + h(x0 + 1, y0 + 1, s) * fx
    return a * (1 - fy) + b * fy


def main() -> None:
    im = Image.new("RGBA", (W, H))
    px = im.load()
    paper = (206, 186, 146)
    ink = (62, 50, 40)
    for y in range(H):
        for x in range(W):
            tone = smooth(x, y, 1, 40) * 0.6 + smooth(x, y, 2, 12) * 0.4
            r, g, b = (c * (0.9 + tone * 0.14) for c in paper)
            # Ink-wash ridges: two layered mountain silhouettes near the top third.
            for layer, (base, amp, period, strength) in enumerate(((34, 14, 90, 0.16), (52, 10, 57, 0.10))):
                ridge = base + amp * math.sin(x / period * math.tau + layer) + 16 * (smooth(x, 0, 7 + layer, 19) - 0.5) + 6 * (smooth(x, 0, 11 + layer, 6) - 0.5)
                if y > ridge:
                    fade = max(0.0, 1.0 - (y - ridge) / 26.0) * strength
                    r, g, b = (c * (1 - fade) + i * fade for c, i in zip((r, g, b), ink))
            # River band meandering through the lower third.
            river = 82 + 9 * math.sin(x / 70.0) + 4 * math.sin(x / 23.0 + 1.3)
            d = abs(y - river)
            if d < 5:
                k = (1 - d / 5) * 0.20
                r, g, b = r * (1 - k) + 70 * k, g * (1 - k) + 104 * k, b * (1 - k) + 110 * k
            if h(x, y, 3) > 0.985:
                r, g, b = r * 0.82, g * 0.8, b * 0.78
            edge = min(x, y, W - 1 - x, H - 1 - y)
            if edge < 10:
                k = (1 - edge / 10) ** 2 * 0.35
                r, g, b = r * (1 - k), g * (1 - k), b * (1 - k)
            px[x, y] = (int(r), int(g), int(b), 255)
    for x in range(W):
        for y in (0, H - 1):
            px[x, y] = (58, 30, 22, 255)
    for y in range(H):
        for x in (0, W - 1):
            px[x, y] = (58, 30, 22, 255)
    im.save(OUT)
    print(f"wrote {OUT.name}")


if __name__ == "__main__":
    main()
