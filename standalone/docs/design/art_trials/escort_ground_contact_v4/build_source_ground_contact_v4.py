"""Build a source-matched world-ground strip below the approved Escort PNG.

The approved source itself remains byte-identical and fully opaque in its
protected lower rows. This trial extends only its final ground pixels into a
separate world layer that fades over the inherited landscape.
"""

import hashlib
import json
from pathlib import Path
from PIL import Image


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
SOURCE = ROOT / "labs/skeleton_lab/assets/encounter_tiles/escort_yard_wilderness_688x384.png"
OUTPUT = HERE / "escort_south_ground_contact_v4.png"
WIDTH = 688
HEIGHT = 24


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest().upper()


def smoothstep(t: float) -> float:
    t = max(0.0, min(1.0, t))
    return t * t * (3.0 - 2.0 * t)


def main() -> None:
    source = Image.open(SOURCE).convert("RGBA")
    assert source.size == (688, 384)
    strip = Image.new("RGBA", (WIDTH, HEIGHT))
    src = source.load()
    dst = strip.load()
    for y in range(HEIGHT):
        # Carry only the last source row into world ground. Repeating a larger
        # source band would ghost trees, crates and wall fragments below the
        # painting; this thin color contact dissolves before the road fork.
        source_y = 383
        alpha = round(255 * (1.0 - smoothstep(y / (HEIGHT - 1))))
        for x in range(WIDTH):
            r, g, b, _ = src[x, source_y]
            dst[x, y] = (r, g, b, alpha)
    assert all(dst[x, 0][:3] == src[x, 383][:3] and dst[x, 0][3] == 255 for x in range(WIDTH))
    strip.save(OUTPUT)
    receipt = {
        "source": str(SOURCE), "source_sha256": sha(SOURCE),
        "output": str(OUTPUT), "output_sha256": sha(OUTPUT),
        "size": [WIDTH, HEIGHT], "world_origin": [680, 768],
        "top_row_exact_source_match": True,
        "sampled_source_rows": [383, 383],
        "source_file_modified": False,
        "collision_added": False,
    }
    (HERE / "source_ground_contact_v4_receipt.json").write_text(
        json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    main()
