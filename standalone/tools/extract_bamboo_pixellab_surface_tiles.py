"""Extract two native Wang tiles from an owned PixelLab Qinghe terrain set."""
from __future__ import annotations

import hashlib
import json
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
SOURCE_DIR = ROOT / "labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/source"
SOURCE = SOURCE_DIR / "qinghe_moss_path_64.png"
METADATA = SOURCE_DIR / "qinghe_moss_path_64.metadata.json"
MANIFEST = SOURCE_DIR / "surface_tile_provenance.json"


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest().upper()


def main() -> None:
    metadata = json.loads(METADATA.read_text(encoding="utf-8"))
    tileset = Image.open(SOURCE).convert("RGBA")
    tile_by_id = {tile["id"]: tile for tile in metadata["tileset_data"]["tiles"]}
    ground = tile_by_id[metadata["base_tile_ids"]["lower"]]
    straight_path = tile_by_id["12"]

    def extract(tile: dict, name: str) -> Path:
        box = tile["bounding_box"]
        image = tileset.crop((box["x"], box["y"], box["x"] + box["width"], box["y"] + box["height"]))
        if name == "bamboo_bezier_road_texture_64.png":
            image = image.transpose(Image.Transpose.ROTATE_90)
        output = SOURCE_DIR / name
        image.save(output, optimize=True)
        return output

    ground_path = extract(ground, "bamboo_moss_ground_tile_64.png")
    road_path = extract(straight_path, "bamboo_bezier_road_texture_64.png")
    manifest = {
        "pixel_lab_tileset_id": metadata["id"],
        "pixel_lab_description": metadata["name"],
        "tileset_sha256": digest(SOURCE),
        "metadata_sha256": digest(METADATA),
        "extractions": [
            {"tile_id": ground["id"], "role": "pure lower moss ground", "bounding_box": ground["bounding_box"], "output": ground_path.name, "sha256": digest(ground_path)},
            {"tile_id": straight_path["id"], "role": "north-south straight road with verge, rotated 90 degrees for horizontal ribbon U direction", "bounding_box": straight_path["bounding_box"], "output": road_path.name, "rotation_degrees_ccw": 90, "sha256": digest(road_path)},
        ],
        "source_job_created_at": metadata["created_at"],
        "output_note": "Native 64x64 crops from PixelLab artwork; no resampling or recoloring.",
    }
    MANIFEST.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"manifest": str(MANIFEST), "extractions": manifest["extractions"]}, ensure_ascii=False))


if __name__ == "__main__":
    main()
