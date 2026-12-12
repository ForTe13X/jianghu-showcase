"""Deterministically fit the ImageGen 2.92:1 source to Journey's 608x208 panel.

This performs only near-uniform nearest-neighbor resampling. The caravan and UI
are separate Godot layers and are not painted into this asset.
"""

from pathlib import Path

from PIL import Image


ROOT = Path(__file__).resolve().parent
SOURCE = ROOT / "imagegen_source_2143x734.png"
OUTPUT = ROOT / "journey_bamboo_escort_608x208_v1.png"


def main() -> None:
    with Image.open(SOURCE) as image:
        assert image.size == (2143, 734), image.size
        native = image.convert("RGB").resize((608, 208), Image.Resampling.NEAREST)
        native.save(OUTPUT, optimize=True)
    with Image.open(OUTPUT) as final:
        assert final.size == (608, 208) and final.mode == "RGB"
    print(f"Wrote {OUTPUT}")


if __name__ == "__main__":
    main()
