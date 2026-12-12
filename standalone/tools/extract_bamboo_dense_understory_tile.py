"""Extract PixelLab's pure lower terrain tile as a dense forest-floor layer."""
from __future__ import annotations

import hashlib
import json
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
SOURCE_DIR = ROOT / "labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/source"
IMAGE = SOURCE_DIR / "dense_bamboo_ground_tileset_32.png"
METADATA = SOURCE_DIR / "dense_bamboo_ground_tileset_32.metadata.json"
OUTPUT = SOURCE_DIR / "bamboo_dense_understory_ground_32.png"
MANIFEST = SOURCE_DIR / "vegetation_asset_provenance.json"


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest().upper()


def main() -> None:
    metadata = json.loads(METADATA.read_text(encoding="utf-8"))
    image = Image.open(IMAGE).convert("RGBA")
    tile = next(
        item for item in metadata["tileset_data"]["tiles"]
        if item["id"] == metadata["base_tile_ids"]["lower"]
    )
    box = tile["bounding_box"]
    crop = image.crop((box["x"], box["y"], box["x"] + box["width"], box["y"] + box["height"]))
    crop.save(OUTPUT, optimize=True)
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8")) if MANIFEST.exists() else {"pixel_lab_assets": []}
    manifest["pixel_lab_assets"].append({
        "tileset_id": metadata["id"],
        "terrain": metadata["lower_description"],
        "tileset_sha256": sha256(IMAGE),
        "metadata_sha256": sha256(METADATA),
        "tile_id": tile["id"],
        "tile_name": tile["name"],
        "bounding_box": box,
        "output": OUTPUT.name,
        "output_sha256": sha256(OUTPUT),
        "use": "Repeating dense forest-floor material inside broad, irregular biome polygons below actors, props and the Bezier road ribbon.",
    })
    MANIFEST.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"output": str(OUTPUT), "tile": tile, "sha256": sha256(OUTPUT)}, ensure_ascii=False))


if __name__ == "__main__":
    main()
