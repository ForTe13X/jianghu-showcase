"""Build a planning-only SVG/PNG over the native V88 fixture image.

No Godot scene or runtime asset reads this blueprint.
"""

from __future__ import annotations

import base64
import html
import json
import re
from pathlib import Path

import cairosvg


HERE = Path(__file__).resolve().parent
PROJECT = HERE.parents[3]
BACKGROUND = HERE / "fixture_macro_v1.png"
ROUTES_V4 = PROJECT / "docs/design/QINGHE_BAMBOO_MACRO_COMPOSITION_V4.json"
ROUTES_V7 = PROJECT / "docs/design/QINGHE_BAMBOO_MACRO_ROUTE_V7.json"
MAP_SCENE = PROJECT / "labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn"
OUTPUT_SVG = HERE / "BAMBOO_V89_MACRO_BLUEPRINT.svg"
OUTPUT_PNG = HERE / "BAMBOO_V89_MACRO_BLUEPRINT.png"

MAP_WIDTH = 2048
MAP_HEIGHT = 1152
PANEL_X = 2048
PANEL_WIDTH = 480
CANVAS_WIDTH = PANEL_X + PANEL_WIDTH

ROUTE_ORDER = [
    ("north_to_district", "North spine", "#6ce0ff"),
    ("district_hub", "District hub", "#89ffcc"),
    ("district_to_south", "South route", "#ffd66e"),
    ("west_exploration_branch", "West return", "#ffa36e"),
    ("east_exploration_branch", "East branch", "#da9cff"),
    ("west_loop_inner_centerline", "West inner loop", "#b9f18a"),
]

ANCHOR_ORDER = [
    ("talk", "narrative"),
    ("explore", "narrative"),
    ("forage", "scavenge"),
    ("engage", "battle"),
    ("trail_clue", "narrative"),
    ("wild_forage", "scavenge"),
    ("field_forage", "scavenge"),
    ("wild_engage", "battle"),
    ("hidden_cache", "scavenge"),
]
ANCHOR_COLORS = {"narrative": "#93dfff", "scavenge": "#ffe07d", "battle": "#ff8d8d"}


def number(value: float) -> str:
    return f"{value:.2f}".rstrip("0").rstrip(".")


def point(pair: list[float]) -> tuple[float, float]:
    return float(pair[0]), float(pair[1])


def bezier_path(raw_points: list[list[float]]) -> str:
    """Use the V4/V7 installer handle rule: (following - previous) / 6."""
    points = [point(raw) for raw in raw_points]
    if len(points) < 2:
        raise ValueError("A road needs at least two points")
    tangents = []
    for index in range(len(points)):
        previous = points[max(index - 1, 0)]
        following = points[min(index + 1, len(points) - 1)]
        tangents.append(((following[0] - previous[0]) / 6, (following[1] - previous[1]) / 6))
    commands = [f"M {number(points[0][0])} {number(points[0][1])}"]
    for index in range(len(points) - 1):
        start = points[index]
        finish = points[index + 1]
        out_handle = tangents[index]
        in_handle = tangents[index + 1]
        control_1 = (start[0] + out_handle[0], start[1] + out_handle[1])
        control_2 = (finish[0] - in_handle[0], finish[1] - in_handle[1])
        commands.append(
            "C "
            + " ".join(
                number(value)
                for value in (*control_1, *control_2, *finish)
            )
        )
    return " ".join(commands)


def anchors_from_scene() -> dict[str, tuple[float, float]]:
    source = MAP_SCENE.read_text(encoding="utf-8")
    pattern = re.compile(
        r'\[node name="([^"]+)" parent="ActionAnchors"[^\]]*\]\s*'
        r'position = Vector2\(([-\d.]+),\s*([-\d.]+)\)',
        re.MULTILINE,
    )
    found = {name: (float(x), float(y)) for name, x, y in pattern.findall(source)}
    expected = {name for name, _ in ANCHOR_ORDER}
    if set(found) != expected:
        raise ValueError(f"Unexpected Bamboo anchors: {sorted(found)}")
    return found


def label(x: int, y: int, title: str, subtitle: str, color: str) -> str:
    width = max(260, 26 + 12 * max(len(title), len(subtitle)))
    title = html.escape(title)
    subtitle = html.escape(subtitle)
    return (
        f'<g transform="translate({x} {y})">'
        f'<rect x="0" y="0" width="{width}" height="64" rx="10" '
        f'fill="#071918" fill-opacity=".88" stroke="{color}" stroke-width="3"/>'
        f'<text x="14" y="27" fill="{color}" font-size="23" font-weight="700">{title}</text>'
        f'<text x="14" y="51" fill="#ebf5ef" font-size="17">{subtitle}</text>'
        "</g>"
    )


def build() -> str:
    image_bytes = BACKGROUND.read_bytes()
    if image_bytes[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("Expected native PNG background")
    encoded = base64.b64encode(image_bytes).decode("ascii")
    v4 = json.loads(ROUTES_V4.read_text(encoding="utf-8"))["proposed_route_centerlines"]
    v7 = json.loads(ROUTES_V7.read_text(encoding="utf-8"))
    route_data = {**v4, "west_loop_inner_centerline": v7["west_loop_inner_centerline"]}
    anchors = anchors_from_scene()

    # Godot's 640x360 logical camera was recorded at 1280x720. At camera
    # (1024,576), zoom .3 logical, each world pixel spans .6 screenshot pixels.
    # Therefore world=(source_px-25.6)/.6 in x, (source_px-14.4)/.6 in y.
    image_x = -25.6 / 0.6
    image_y = -14.4 / 0.6
    image_width = 1280 / 0.6
    image_height = 720 / 0.6

    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{CANVAS_WIDTH}" '
        f'height="{MAP_HEIGHT}" viewBox="0 0 {CANVAS_WIDTH} {MAP_HEIGHT}">',
        "<defs>",
        f'<clipPath id="map-clip"><rect width="{MAP_WIDTH}" height="{MAP_HEIGHT}"/></clipPath>',
        "</defs>",
        '<rect width="100%" height="100%" fill="#0b1918"/>',
        '<g clip-path="url(#map-clip)">',
        f'<image x="{number(image_x)}" y="{number(image_y)}" '
        f'width="{number(image_width)}" height="{number(image_height)}" '
        'preserveAspectRatio="none" image-rendering="pixelated" '
        f'href="data:image/png;base64,{encoded}"/>',
        f'<rect width="{MAP_WIDTH}" height="{MAP_HEIGHT}" fill="#031212" fill-opacity=".15"/>',
    ]

    # Approximate V89 proposal zones. These are deliberately not runtime shapes.
    proposal_polygons = [
        ("0,45 210,45 400,80 600,110 760,155 860,245 845,390 770,535 590,550 430,495 240,550 0,535", "#46e6bb"),
        ("0,655 200,675 365,710 440,785 415,910 365,1010 430,1152 0,1152", "#4ecfbc"),
        ("600,900 840,885 935,955 945,1152 590,1152 555,995", "#57e8aa"),
    ]
    for coordinates, color in proposal_polygons:
        parts.append(
            f'<polygon points="{coordinates}" fill="{color}" fill-opacity=".15" '
            f'stroke="{color}" stroke-opacity=".94" stroke-width="5" '
            'stroke-dasharray="15 12" stroke-linejoin="round"/>'
        )

    # Water and a central walkable clearing are exclusions, not planting zones.
    for cx, cy, rx, ry in [(190, 895, 150, 105), (1260, 710, 155, 105)]:
        parts.append(
            f'<ellipse cx="{cx}" cy="{cy}" rx="{rx}" ry="{ry}" '
            'fill="#4db9ef" fill-opacity=".12" stroke="#67d7ff" '
            'stroke-width="5" stroke-dasharray="12 9"/>'
        )
    parts.append(
        '<polygon points="675,655 845,650 875,785 685,795 650,748" '
        'fill="#ffdb72" fill-opacity=".18" stroke="#ffe58b" '
        'stroke-width="5" stroke-dasharray="12 9"/>'
    )

    # Exact route curves; the 72px underlay represents the already sampled
    # +/-36px shoulder band, not a new collision guarantee.
    for name, _, _ in ROUTE_ORDER:
        parts.append(
            f'<path d="{bezier_path(route_data[name])}" fill="none" '
            'stroke="#ffdc7d" stroke-width="72" stroke-opacity=".16" '
            'stroke-linejoin="round" stroke-linecap="round"/>'
        )
    for name, _, color in ROUTE_ORDER:
        path = bezier_path(route_data[name])
        parts.append(
            f'<path d="{path}" fill="none" stroke="#071511" '
            'stroke-width="11" stroke-opacity=".78" stroke-linecap="round"/>'
        )
        parts.append(
            f'<path d="{path}" fill="none" stroke="{color}" '
            'stroke-width="5" stroke-linecap="round"/>'
        )

    # The proposed farm fork is separate from the exact existing route curves.
    parts.extend(
        [
            '<circle cx="1774" cy="518" r="74" fill="#f37bc9" fill-opacity=".13" '
            'stroke="#ffa1db" stroke-width="4" stroke-dasharray="11 9"/>',
            '<path d="M 1774 518 C 1815 520 1868 512 1880 458 '
            'C 1900 395 1875 342 1825 300" fill="none" '
            'stroke="#ff74c7" stroke-width="8" stroke-dasharray="18 13" '
            'stroke-linecap="round"/>',
            '<path d="M 1774 518 C 1774 506 1774 490 1774 480" fill="none" '
            'stroke="#ff74c7" stroke-width="8" stroke-dasharray="18 13" '
            'stroke-linecap="round"/>',
        ]
    )

    # Exact action markers from the authored map; numbers match the side panel.
    for index, (name, kind) in enumerate(ANCHOR_ORDER, start=1):
        x, y = anchors[name]
        color = ANCHOR_COLORS[kind]
        parts.append(
            f'<circle cx="{number(x)}" cy="{number(y)}" r="19" '
            f'fill="{color}" stroke="#091716" stroke-width="5"/>'
        )
        parts.append(
            f'<text x="{number(x)}" y="{number(y + 6)}" text-anchor="middle" '
            'font-family="Segoe UI,Arial,sans-serif" font-size="19" '
            f'font-weight="800" fill="#082021">{index}</text>'
        )

    parts.extend(
        [
            '<path d="M 978 670 L 999 691 L 978 712 L 957 691 Z" '
            'fill="#ffffff" stroke="#163c37" stroke-width="5"/>',
            '<text x="978" y="698" text-anchor="middle" font-size="19" '
            'font-weight="800" fill="#102d2d">S</text>',
            label(195, 285, "W1 · WEST FOREST", "join existing canopy + understory", "#57f4c4"),
            label(40, 695, "S1 · WETLAND EDGE", "ground / low cover; keep water", "#69e8dd"),
            label(645, 1000, "S2 · SOUTH GROVE", "broad cover behind road", "#6bf0b8"),
            label(650, 710, "C1 · WALKABLE", "open grass; keep rooted bases out", "#ffdf83"),
            label(1565, 710, "F1 · FARM FORK", "one service / gate junction", "#ff95d5"),
        ]
    )

    # Coordinate grid above the picture but below the explanatory panel.
    for x in range(0, MAP_WIDTH + 1, 256):
        parts.append(
            f'<path d="M {x} 0 V {MAP_HEIGHT}" stroke="#e6fff2" '
            'stroke-opacity=".10" stroke-width="2"/>'
        )
        if x:
            parts.append(
                f'<text x="{x + 6}" y="29" fill="#ffffff" fill-opacity=".70" '
                f'font-size="16">x{x}</text>'
            )
    for y in range(0, MAP_HEIGHT + 1, 256):
        parts.append(
            f'<path d="M 0 {y} H {MAP_WIDTH}" stroke="#e6fff2" '
            'stroke-opacity=".10" stroke-width="2"/>'
        )
        if y:
            parts.append(
                f'<text x="7" y="{y - 8}" fill="#ffffff" fill-opacity=".70" '
                f'font-size="16">y{y}</text>'
            )
    parts.append("</g>")
    parts.append(f'<rect x="{PANEL_X}" width="{PANEL_WIDTH}" height="{MAP_HEIGHT}" fill="#0e2425"/>')
    parts.append(f'<path d="M {PANEL_X} 0 V {MAP_HEIGHT}" stroke="#8fd9bd" stroke-width="4"/>')

    panel_left = PANEL_X + 27
    parts.extend(
        [
            f'<text x="{panel_left}" y="55" fill="#f4fff7" font-size="33" '
            'font-weight="800">BAMBOO V89</text>',
            f'<text x="{panel_left}" y="87" fill="#c6e4d6" font-size="22">MACRO BLUEPRINT · 2026-10-04</text>',
            f'<text x="{panel_left}" y="122" fill="#ffe6a1" font-size="18">PLANNING ONLY · NOT RUNTIME ART</text>',
            f'<text x="{panel_left}" y="155" fill="#d8eee5" font-size="19">World: 2048 × 1152 pixels</text>',
            f'<text x="{panel_left}" y="188" fill="#f4fff7" font-size="22" font-weight="700">EXISTING CUBIC ROUTES</text>',
        ]
    )
    for index, (_, title, color) in enumerate(ROUTE_ORDER):
        y = 222 + index * 31
        parts.extend(
            [
                f'<path d="M {panel_left} {y - 6} H {panel_left + 32}" '
                f'stroke="{color}" stroke-width="5"/>',
                f'<text x="{panel_left + 45}" y="{y}" fill="#e9f5ee" '
                f'font-size="19">{html.escape(title)}</text>',
            ]
        )
    parts.extend(
        [
            f'<text x="{panel_left}" y="434" fill="#f4fff7" font-size="22" '
            'font-weight="700">EXISTING ACTION ANCHORS</text>',
            f'<text x="{panel_left}" y="458" fill="#b6d5ca" font-size="17">number · ID · world (x,y)</text>',
        ]
    )
    for index, (name, kind) in enumerate(ANCHOR_ORDER, start=1):
        x, y = anchors[name]
        line_y = 489 + (index - 1) * 31
        color = ANCHOR_COLORS[kind]
        parts.append(
            f'<circle cx="{panel_left + 13}" cy="{line_y - 7}" r="10" fill="{color}"/>'
        )
        parts.append(
            f'<text x="{panel_left + 35}" y="{line_y}" fill="#ecf6ee" '
            f'font-size="17">{index}. {html.escape(name)} · {int(x)},{int(y)}</text>'
        )
    parts.extend(
        [
            f'<text x="{panel_left}" y="790" fill="#f4fff7" font-size="22" '
            'font-weight="700">PROPOSAL / KEEP CLEAR</text>',
            f'<text x="{panel_left}" y="820" fill="#59edbf" font-size="18">W1 / S1 / S2: mass study zones</text>',
            f'<text x="{panel_left}" y="849" fill="#ffe396" font-size="18">C1 + amber bands: no rooted bases</text>',
            f'<text x="{panel_left}" y="878" fill="#80dcff" font-size="18">Blue ovals: protect water</text>',
            f'<text x="{panel_left}" y="907" fill="#ff96d7" font-size="18">F1: proposed single farm fork</text>',
            f'<text x="{panel_left}" y="940" fill="#ebf5ed" font-size="17">S diamond: spawn 978,691</text>',
            f'<text x="{panel_left}" y="1002" fill="#cadbd5" font-size="17">Solid curves / numbered dots: exact</text>',
            f'<text x="{panel_left}" y="1029" fill="#cadbd5" font-size="17">Dashed zones / magenta fork: proposals</text>',
            f'<text x="{panel_left}" y="1068" fill="#ffdaa2" font-size="17">No Main, save, RNG, or action changes.</text>',
            f'<text x="{panel_left}" y="1097" fill="#ffdaa2" font-size="17">V88 normal promotion remains on hold.</text>',
        ]
    )
    parts.append("</svg>")
    return "\n".join(parts)


def main() -> None:
    svg = build()
    OUTPUT_SVG.write_text(svg, encoding="utf-8")
    cairosvg.svg2png(bytestring=svg.encode("utf-8"), write_to=str(OUTPUT_PNG))
    print(f"Wrote {OUTPUT_SVG.name} and {OUTPUT_PNG.name}")


if __name__ == "__main__":
    main()
