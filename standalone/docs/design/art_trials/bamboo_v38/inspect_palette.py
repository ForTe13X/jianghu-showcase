from collections import Counter
from pathlib import Path
from PIL import Image

root = Path(__file__).resolve().parents[4]
files = [
    Path(__file__).resolve().parent / "bamboo_nw_culms_v38_palette_matched.png",
    root / "labs/skeleton_lab/assets/bamboo_pass_v1/bamboo_edge_culms_26.png",
]
for path in files:
    image = Image.open(path).convert("RGBA")
    counts = Counter(color for color in image.getdata() if color[3] > 0)
    print(f"{path.name}: {len(counts)} opaque colors")
    print("  " + ", ".join(f"#{r:02x}{g:02x}{b:02x} {n}" for (r, g, b, _), n in counts.most_common(16)))
