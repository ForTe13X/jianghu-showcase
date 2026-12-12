"""Losslessly crop the PixelLab 64px review sheet back to native 48px frames.

This is an export step. It changes no artwork, palette, timing, or runtime file.
Run from the repository root with Python and Pillow installed.
"""

from __future__ import annotations

import hashlib
import json
import shutil
from pathlib import Path

from PIL import Image


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[5]
SOURCE = ROOT / "godot/labs/combat_rt_lab/assets/rt18_causeway/guard_directions/west.png"
SHEET = HERE / "full_sheet.png"
RECIPE = HERE / "recipe.json"
OUT = HERE / "native_48"


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> None:
    recipe = json.loads(RECIPE.read_text(encoding="utf-8"))
    job = recipe["job"]
    assert job["canvas"] == [64, 64]
    assert job["frame_count"] == 8
    assert job["views"][0]["offset"] == [8, 8]
    with Image.open(SOURCE) as source_image, Image.open(SHEET) as sheet_image:
        source = source_image.convert("RGBA")
        sheet = sheet_image.convert("RGBA")
        assert source.size == (48, 48)
        assert sheet.size == (256, 128)
        first_from_sheet = sheet.crop((8, 8, 56, 56))
        last_from_sheet = sheet.crop((200, 72, 248, 120))
        visible = lambda pixel: pixel if pixel[3] else (0, 0, 0, 0)
        bookends_visible_exact = all(
            all(visible(a) == visible(b) for a, b in zip(source.getdata(), frame.getdata()))
            for frame in (first_from_sheet, last_from_sheet)
        )
        assert bookends_visible_exact, "PixelLab idle bookends changed visible source pixels"
        OUT.mkdir(exist_ok=True)
        frames = []
        for index, duration_ms in enumerate(job["durations_ms"]):
            column, row = index % 4, index // 4
            x, y = column * 64 + 8, row * 64 + 8
            frame = sheet.crop((x, y, x + 48, y + 48))
            output = OUT / f"frame_{index:02d}.png"
            if index in (0, 7):
                shutil.copyfile(SOURCE, output)
            else:
                frame.save(output)
            frames.append({
                "index": index,
                "file": output.name,
                "duration_ms": duration_ms,
                "sha256": sha256(output),
            })
    manifest = {
        "source": str(SOURCE.relative_to(ROOT)).replace("\\", "/"),
        "source_sha256": sha256(SOURCE),
        "sheet_sha256": sha256(SHEET),
        "drawing_id": "76deba0b-4f7e-4d1b-a495-81a57254cd27",
        "native_size": [48, 48],
        "review_canvas": [64, 64],
        "offset": [8, 8],
        "foot_pivot_native": [24, 44],
        "pixel_lab_bookends_visible_exact": bookends_visible_exact,
        "export_bookends_source_byte_exact": (
            sha256(OUT / "frame_00.png") == sha256(SOURCE)
            and sha256(OUT / "frame_07.png") == sha256(SOURCE)
        ),
        "frames": frames,
    }
    (OUT / "manifest.json").write_text(
        json.dumps(manifest, indent=2) + "\n", encoding="utf-8"
    )
    print(f"Wrote {len(frames)} native frames; visible idle bookends: {bookends_visible_exact}")


if __name__ == "__main__":
    main()
