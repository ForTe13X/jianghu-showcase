"""Create lossless review metadata from the PixelLab sweeping-cut export."""

from __future__ import annotations

import hashlib
import json
from pathlib import Path

from PIL import Image, ImageDraw


HERE = Path(__file__).resolve().parent
ART = HERE.parents[1]
SOURCE = ART / "hero_directions" / "Idle" / "rotations" / "east.png"
DURATIONS = [120, 80, 100, 70, 50, 50, 80, 100, 120]
PHASES = ["idle", "ready", "windup", "uncoil", "sweep rise", "sweep contact", "follow", "recover", "idle"]


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def visible_equal(a: Image.Image, b: Image.Image) -> bool:
    for pa, pb in zip(a.getdata(), b.getdata()):
        if pa[3] != pb[3] or (pa[3] and pa[:3] != pb[:3]):
            return False
    return True


source = Image.open(SOURCE).convert("RGBA")
frames = [Image.open(HERE / "native_48" / f"frame_{i:02d}.png").convert("RGBA") for i in range(9)]
gif = Image.open(HERE / "animation.gif")
gif_durations = []
for i in range(gif.n_frames):
    gif.seek(i)
    gif_durations.append(gif.info.get("duration"))

source_colors = {p for p in source.getdata() if p[3]}
manifest = {
    "character_id": "a3ce6125-6124-4905-bd62-6a44986af45f",
    "character_group_id": "a7197203-32b7-4d21-b022-79b221504e28",
    "drawing_id": "f056d9f0-1966-4937-b7ed-07d49913542b",
    "prior_trial_ids": ["fa11fc0c-689c-4282-8752-935f0b084d3f", "94a470c2-e6c2-4b2c-96b8-8b55121a5ce6", "e5c7eed9-88f3-4fcf-8e97-e1c16bcd5fc9"],
    "source_idle_sha256": sha(SOURCE),
    "canvas": [48, 48], "grid": [3, 3], "foot_pivot": [24, 44],
    "durations_ms": DURATIONS, "gif_durations_ms": gif_durations, "phases": PHASES,
    "idle_visible_bookends_match_source": [visible_equal(source, frames[0]), visible_equal(source, frames[8])],
    "boot_strip_visible_match_source_each_frame": [visible_equal(source.crop((18, 39, 29, 46)), f.crop((18, 39, 29, 46))) for f in frames],
    "visible_colors_subset_of_source_each_frame": [{p for p in f.getdata() if p[3]} <= source_colors for f in frames],
    "exports": {name: sha(HERE / name) for name in ("full.png", "animation.gif", "layers.npz", "recipe.json")},
    "frames": [{"index": i, "phase": PHASES[i], "file": f"native_48/frame_{i:02d}.png", "sha256": sha(HERE / "native_48" / f"frame_{i:02d}.png"), "alpha_bbox": list(frame.getchannel("A").getbbox() or [])} for i, frame in enumerate(frames)],
}
(HERE / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")

tile = 5
cell_w, cell_h = 48 * tile + 16, 48 * tile + 38
sheet = Image.new("RGB", (3 * cell_w + 8, 3 * cell_h + 8), "#202630")
draw = ImageDraw.Draw(sheet)
for i, frame in enumerate(frames):
    x, y = 8 + (i % 3) * cell_w, 8 + (i // 3) * cell_h
    draw.text((x, y), f"{i}: {PHASES[i]}  {DURATIONS[i]} ms", fill="white")
    frame = frame.resize((48 * tile, 48 * tile), Image.Resampling.NEAREST)
    sheet.paste(frame, (x, y + 22), frame)
sheet.save(HERE / "all_frames_5x.png")
