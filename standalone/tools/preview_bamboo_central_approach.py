"""Render a PixelLab Bamboo central-approach candidate over the macro plan."""

from __future__ import annotations

import base64
import io
import re
from pathlib import Path

import cairosvg
import numpy as np
from PIL import Image


ROOT = Path(__file__).resolve().parents[1]
TRIAL = ROOT / "docs/design/art_trials/bamboo_central_approach_v1"
ROAD_CANDIDATE = TRIAL / "full_road_candidate.png"
LAYOUT = ROOT / "docs/design/QINGHE_BAMBOO_PASS_CURRENT_ROUTE_LAYOUT_V1.svg"
OUT = TRIAL / "proposed_layout.png"


road = np.asarray(Image.open(ROAD_CANDIDATE).convert("RGBA")).copy()
road[:, :, :3] = [56, 213, 199]
road[:, :, 3] = (road[:, :, 3].astype(np.uint16) * 235 // 255).astype(np.uint8)
buffer = io.BytesIO()
Image.fromarray(road, "RGBA").save(buffer, format="PNG", optimize=True)

svg = LAYOUT.read_text(encoding="utf-8")
preview, replacements = re.subn(
    r'href="data:image/png;base64,[^"]+"',
    lambda _: 'href="data:image/png;base64,' + base64.b64encode(buffer.getvalue()).decode("ascii") + '"',
    svg,
    count=1,
)
if replacements != 1:
    raise RuntimeError(f"Expected one embedded road image, replaced {replacements}")
cairosvg.svg2png(bytestring=preview.encode("utf-8"), write_to=str(OUT))
print(OUT)
