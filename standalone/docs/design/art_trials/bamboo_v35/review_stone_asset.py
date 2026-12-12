"""Native source review plates; neither composition is runtime gameplay."""
import hashlib
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
PROJECT = HERE.parents[3]
name = sys.argv[1] if len(sys.argv) > 1 else "stone_cluster.png"
source_path = HERE / name
source = Image.open(source_path).convert("RGBA")
actor_path = PROJECT / "labs/skeleton_lab/assets/qinghe_town_v3/actor_chen_yu.png"
# The same 32x48 source-cell crop and 24x36 display box as normal Encounter.
actor = Image.open(actor_path).convert("RGBA").crop((8, 0, 40, 48))
actor = actor.resize((24, 36), Image.Resampling.NEAREST)
reference = Image.open(HERE / "stone_style_reference.png").convert("RGBA")
contact = Image.new("RGBA", (360, 172), "#1b2221")
draw = ImageDraw.Draw(contact)
for y in range(28, 156, 8):
    for x in range(168, 296, 8):
        draw.rectangle((x, y, x + 7, y + 7), fill="#2a3330" if (x+y)//8 % 2 else "#36413d")
contact.alpha_composite(reference, (12, 28))
contact.alpha_composite(source, (168, 28))
contact.alpha_composite(actor, (316, 112))
draw.text((12, 8), "native old stone crop", fill="#dacdaa")
draw.text((168, 8), "native 128px source", fill="#dacdaa")
draw.text((303, 154), "24x36", fill="#dacdaa")
contact.convert("RGB").save(HERE / "stone_native_contact.png")

ground_path = HERE.parent / "bamboo_v34/ground.png"
ground = Image.open(ground_path).convert("RGBA").crop((240, 80, 600, 320))
# Local review coordinates only; the source is unscaled and untrimmed.
ground.alpha_composite(source, (172, 34))
ground.alpha_composite(actor, (124, 128))
ground.convert("RGB").save(HERE / "stone_ground_contact.png")

def record(path):
    with Image.open(path) as image:
        data = {"path": path.relative_to(PROJECT).as_posix(), "size": list(image.size),
                "bytes": path.stat().st_size, "sha256": hashlib.sha256(path.read_bytes()).hexdigest().upper()}
        if "A" in image.getbands():
            alpha = image.getchannel("A")
            data["alpha_bounds_exclusive"] = list(alpha.getbbox() or ())
            values = alpha.histogram()
            data["transparent_pixels"] = values[0]
            data["partial_alpha_pixels"] = sum(values[1:255])
        return data

metrics = {"kind": "offline_native_source_review_not_runtime_evidence",
           "source": record(source_path), "style_reference": record(HERE / "stone_style_reference.png"),
           "context_reference": record(HERE / "stone_context_reference.png"),
           "ground_reference": record(ground_path), "actor_reference": record(actor_path),
           "actor_display": {"source_cell_crop": [8, 0, 32, 48], "display_size": [24, 36]},
           "contact_placement": {"ground_crop": [240, 80, 360, 240], "stone_top_left": [172, 34],
                                 "actor_top_left": [124, 128], "world_placement": False},
           "contacts": [record(HERE / "stone_native_contact.png"), record(HERE / "stone_ground_contact.png")]}
(HERE / "stone_metrics.json").write_text(json.dumps(metrics, indent=2) + "\n", encoding="utf-8")
print(json.dumps(metrics["source"]))
