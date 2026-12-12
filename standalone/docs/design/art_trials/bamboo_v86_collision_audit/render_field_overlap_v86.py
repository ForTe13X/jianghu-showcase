"""Render an exact-coordinate diagram from the Main-host V86 physics query JSON."""

from __future__ import annotations

import json
from pathlib import Path
from xml.sax.saxutils import escape

import cairosvg


HERE = Path(__file__).resolve().parent
DATA = json.loads((HERE / "shoulder_audit_v86.json").read_text(encoding="utf-8"))
X0, X1 = 1640.0, 1830.0
Y0, Y1 = 440.0, 570.0
SCALE = 4.0
MARGIN = 72.0


def screen(point: list[float]) -> tuple[float, float]:
    return MARGIN + (point[0] - X0) * SCALE, MARGIN + (point[1] - Y0) * SCALE


width = MARGIN * 2 + (X1 - X0) * SCALE
height = MARGIN * 2 + (Y1 - Y0) * SCALE
parts = [
    f'<svg xmlns="http://www.w3.org/2000/svg" width="{width:.0f}" height="{height:.0f}" viewBox="0 0 {width:.0f} {height:.0f}">',
    '<rect width="100%" height="100%" fill="#101c1b"/>',
    '<text x="72" y="34" fill="#f5e5c1" font-family="Arial,sans-serif" font-size="24" font-weight="bold">East field: sampled V85 road shoulder and collision footprint</text>',
    '<text x="72" y="56" fill="#becdc6" font-family="Arial,sans-serif" font-size="15">World coordinates in pixels · player feet shape 12 × 6 · V86 Main-host physics queries</text>',
    f'<defs><clipPath id="plot"><rect x="{MARGIN:.0f}" y="{MARGIN:.0f}" width="{(X1-X0)*SCALE:.0f}" height="{(Y1-Y0)*SCALE:.0f}"/></clipPath></defs>',
    '<g clip-path="url(#plot)">',
]

# The base field footprint is Rect2(-80, -166.56, 160, 136) at the V80
# installed field position (1774, 526.56), yielding x1694..1854/y360..496.
field_left, field_top = screen([1694.0, 360.0])
field_right, field_bottom = screen([1854.0, 496.0])
parts.append(
    f'<rect x="{field_left:.2f}" y="{field_top:.2f}" width="{field_right-field_left:.2f}" '
    f'height="{field_bottom-field_top:.2f}" fill="#ab6441" fill-opacity=".32" '
    'stroke="#f3ab6f" stroke-width="2"/>'
)
parts.append(
    f'<text x="{field_left+8:.2f}" y="{field_bottom-8:.2f}" fill="#fff1d7" '
    'font-family="Arial,sans-serif" font-size="15">Field collider bottom y=496</text>'
)

rows = [
    row for row in DATA["rows"]
    if row["route"] == "east_exploration_branch"
    and X0 <= row["center"][0] <= X1
    and Y0 <= row["center"][1] <= Y1
    and row["offset_px"] in (0, 12, 24, 36)
]
centers = [row for row in rows if row["offset_px"] == 0]
if centers:
    points = " ".join(f"{screen(row['center'])[0]:.2f},{screen(row['center'])[1]:.2f}" for row in centers)
    parts.append(f'<polyline points="{points}" fill="none" stroke="#e0bc83" stroke-width="8" stroke-linecap="round" stroke-linejoin="round" opacity=".65"/>')
    parts.append(f'<polyline points="{points}" fill="none" stroke="#ffe2ac" stroke-width="1.5" stroke-dasharray="6,5"/>')

for offset, radius in [(36, 6), (24, 7), (12, 8), (0, 5)]:
    for row in rows:
        if row["offset_px"] != offset:
            continue
        x, y = screen(row["foot"])
        color = "#f56856" if row["blocked"] else "#76d4b4"
        stroke = "#fff0d8" if row["blocked"] else "#103029"
        title = f"offset +{offset}px; foot {row['foot']}; {'blocked by field' if row['blocked'] else 'clear'}"
        parts.append(f'<circle cx="{x:.2f}" cy="{y:.2f}" r="{radius}" fill="{color}" stroke="{stroke}" stroke-width="1.5"><title>{escape(title)}</title></circle>')

legend_y = height - 26
parts.extend([
    '</g>',
    f'<text x="72" y="{legend_y:.0f}" fill="#f5e5c1" font-family="Arial,sans-serif" font-size="15">Teal = free feet placement</text>',
    f'<text x="300" y="{legend_y:.0f}" fill="#f56856" font-family="Arial,sans-serif" font-size="15">Red = field collider overlap</text>',
    f'<text x="600" y="{legend_y:.0f}" fill="#e0bc83" font-family="Arial,sans-serif" font-size="15">Tan = sampled Bézier centerline</text>',
    '</svg>',
])

svg = "\n".join(parts)
(HERE / "field_shoulder_geometry_v86.svg").write_text(svg, encoding="utf-8")
cairosvg.svg2png(bytestring=svg.encode("utf-8"), write_to=str(HERE / "field_shoulder_geometry_v86.png"))
print(f"Rendered {len(rows)} field-area query points to SVG and PNG")
