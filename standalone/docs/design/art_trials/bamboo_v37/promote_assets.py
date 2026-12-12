"""Copy reviewed native sources verbatim into imported runtime asset storage."""
import hashlib
import json
import shutil
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
DEST = ROOT / "labs/skeleton_lab/assets/bamboo_pass_v1"
DEST.mkdir(parents=True, exist_ok=True)
manifest = json.loads((HERE.parent / "bamboo_v35/objects.json").read_text())
records = []
copied = {}
for item in manifest["objects"]:
    source = ROOT / item["path"].removeprefix("res://")
    if source not in copied:
        target = DEST / source.name
        assert not any(r["destination"] == target.name and r["source"] != str(source.relative_to(ROOT)) for r in records)
        shutil.copyfile(source, target)
        records.append({"source": source.relative_to(ROOT).as_posix(), "destination": target.name,
                        "sha256": hashlib.sha256(target.read_bytes()).hexdigest()})
        copied[source] = target
    item["path"] = copied[source].name
shutil.copyfile(HERE / "ground.png", DEST / "ground.png")
records.append({"source": (HERE / "ground.png").relative_to(ROOT).as_posix(), "destination": "ground.png",
                "sha256": hashlib.sha256((DEST / "ground.png").read_bytes()).hexdigest()})
manifest["kind"] = "native_layered_bamboo_presentation"
manifest["collision_note"] = "Native object bases plus retained outside-contact legacy props; canonical catalog actions/state are unchanged."
(DEST / "objects.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2)+"\n")
def vector(numbers):
    return "Vector2(%s, %s)" % tuple(numbers)

def rect(numbers):
    return "Rect2(%s, %s, %s, %s)" % tuple(numbers)

lines = ["extends RefCounted", "## Native imported resources; explicit preloads retain export dependencies.",
         "", "static func descriptor() -> Dictionary:", "\treturn {",
         '\t\t"ground": preload("res://labs/skeleton_lab/assets/bamboo_pass_v1/ground.png"),',
         '\t\t"ground_origin": '+vector(manifest["ground_origin"])+',',
         '\t\t"ground_size": '+vector(manifest["ground_size"])+',',
         '\t\t"ownership_core": '+rect(manifest["ownership_core"])+',', '\t\t"objects": [']
for item in manifest["objects"]:
    lines += ['\t\t\t{"name": '+json.dumps(item["name"])+',',
              '\t\t\t "texture": preload("res://labs/skeleton_lab/assets/bamboo_pass_v1/'+item["path"]+'"),',
              '\t\t\t "world_top_left": '+vector(item["world_top_left"])+',',
              '\t\t\t "world_foot": '+vector(item["world_foot"])+',',
              '\t\t\t "world_footprints": ['+', '.join(rect(r) for r in item["world_footprints"])+']},']
lines += ['\t\t],', '\t}', '']
(DEST / "layout.gd").write_text('\n'.join(lines))
(DEST / "SOURCE_ASSETS.json").write_text(json.dumps({"sources": records,
    "lineage": ["docs/design/art_trials/bamboo_v35/SOURCE_ASSETS.json", "docs/design/art_trials/bamboo_v36/GENERATION.md", "docs/design/art_trials/bamboo_v37/south_finish.json"],
    "native_sources_copied_verbatim": True, "blueprint_pixels_used": False}, indent=2)+"\n")
print(json.dumps({"runtime_assets": len(records), "objects": len(manifest["objects"]), "destination": str(DEST)}))
