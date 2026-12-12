"""Pack PixelLab characters into the legacy battle sprite slots (pixel-art pass, 2026-09-16).

Usage (repo root):
  python godot/labs/skeleton_lab/assets/qinghe_town_v3/import_battle_sprites.py sprite <character_id> <facing> <base>
      -> assets/sprites/<base>.png, <base>_attack.png, <base>_hit.png, <base>_down.png (each 32x48)
  python godot/labs/skeleton_lab/assets/qinghe_town_v3/import_battle_sprites.py sheet <character_id> <facing> <out.png>
      -> 128x192 sheet, row 0 = idle/attack/hit/down 32x48 cells (other rows repeat row 0)

Frames: idle = facing rotation; attack = widest frame of the `attack` (cross-punch) group;
hit = middle frame of `hit` (taking-punch); down = last frame of `down` (falling-back-death).
Every frame is cropped to the centre 32 columns of its 48x48 canvas, bottom-aligned, so the
battle screen's keep-aspect 34x48 marker shows it at exactly 1:1.
"""
from __future__ import annotations

import io
import sys
import urllib.request
import zipfile
from pathlib import Path

from PIL import Image

API = "https://api.pixellab.ai/mcp"
ROOT = Path(__file__).resolve().parents[1]


def _get(url: str) -> bytes:
    request = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0"})
    with urllib.request.urlopen(request, timeout=90) as response:
        return response.read()


def _index(name: str) -> int:
    return int("".join(ch for ch in Path(name).stem if ch.isdigit()))


def frames(character_id: str, facing: str) -> list[Image.Image]:
    archive = zipfile.ZipFile(io.BytesIO(_get(f"{API}/characters/{character_id}/download")))
    names = archive.namelist()

    def load(name: str) -> Image.Image:
        return Image.open(io.BytesIO(archive.read(name))).convert("RGBA")

    def group(label: str) -> list[Image.Image]:
        found = sorted((n for n in names if f"/animations/{label}/{facing}/" in n), key=_index)
        if not found:
            raise SystemExit(f"{character_id}: missing animation group '{label}' facing {facing}")
        return [load(n) for n in found]

    idle = load(next(n for n in names if n.endswith(f"rotations/{facing}.png")))
    attack = max(group("attack"), key=lambda im: (im.getbbox() or (0, 0, 0, 0))[2] - (im.getbbox() or (0, 0, 0, 0))[0])
    hit_frames = group("hit")
    hit = hit_frames[len(hit_frames) // 2]
    down = group("down")[-1]
    return [_crop(im) for im in (idle, attack, hit, down)]


def _crop(im: Image.Image) -> Image.Image:
    return im.crop((8, 0, 40, 48))


def main(argv: list[str]) -> int:
    if len(argv) != 5 or argv[1] not in ("sprite", "sheet"):
        print(__doc__)
        return 2
    kind, character_id, facing, target = argv[1:]
    cells = frames(character_id, facing)
    if kind == "sprite":
        for suffix, image in zip(("", "_attack", "_hit", "_down"), cells):
            out = ROOT / "sprites" / f"{target}{suffix}.png"
            image.save(out)
            print(f"-> {out.relative_to(ROOT)}")
    else:
        sheet = Image.new("RGBA", (128, 192), (0, 0, 0, 0))
        for row in range(4):
            for column, image in enumerate(cells):
                sheet.paste(image, (column * 32, row * 48))
        sheet.save(target)
        print(f"-> {target}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
