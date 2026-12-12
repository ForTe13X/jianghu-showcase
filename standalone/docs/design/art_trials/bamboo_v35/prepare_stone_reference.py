"""Prepare the native production-stone style crop; no runtime art is changed."""
from pathlib import Path
from PIL import Image

HERE = Path(__file__).resolve().parent
PROJECT = HERE.parents[3]
SOURCE = PROJECT / "labs/skeleton_lab/assets/encounter_tiles/bamboo_wilderness_688x384.png"
image = Image.open(SOURCE)
image.crop((304, 212, 452, 372)).save(HERE / "stone_context_reference.png")
# Pro Flash requires the native style reference to fit the requested canvas.
image.crop((312, 236, 440, 364)).save(HERE / "stone_style_reference.png")
