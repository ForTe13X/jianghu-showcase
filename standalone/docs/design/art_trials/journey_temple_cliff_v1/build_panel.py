"""Deterministically derive the native Journey panel from the retained source."""

from pathlib import Path
from PIL import Image


HERE = Path(__file__).resolve().parent
SOURCE = HERE / "imagegen_source_2143x734.png"
PANEL = HERE / "journey_temple_cliff_608x208_v1.png"


def main() -> None:
    with Image.open(SOURCE) as opened:
        source = opened.convert("RGB")
    if source.size != (2143, 734):
        raise ValueError(f"Unexpected ImageGen source dimensions: {source.size}")
    panel = source.resize((608, 208), Image.Resampling.NEAREST)
    panel.save(PANEL)
    print(f"Saved {PANEL} ({panel.width}x{panel.height}, {panel.mode})")


if __name__ == "__main__":
    main()
