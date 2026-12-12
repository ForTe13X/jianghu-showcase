from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[4]
HERE = Path(__file__).resolve().parent
source = Image.open(ROOT / 'labs/skeleton_lab/assets/encounter_tiles/bamboo_wilderness_688x384.png').convert('RGBA')
# Native crop for style only; these pixels are not copied into the asset.
source.crop((432, 0, 688, 192)).save(HERE / 'pavilion_style_reference.png')
