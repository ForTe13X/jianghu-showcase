"""Render the Escort V3 ownership diagram from existing scene coordinates.

This writes documentation only. No output is referenced by a Godot scene.
"""

from __future__ import annotations

import base64
import html
import re
from pathlib import Path

import cairosvg
from PIL import Image


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
V1 = ROOT / "docs/design/art_trials/escort_v1_macro"
WHOLE = ROOT / "docs/design/art_trials/escort_whole_region_v1"
MAPS = ROOT / "labs/skeleton_lab/screens/encounter/maps"
ASSETS = ROOT / "labs/skeleton_lab/assets/encounter_tiles"

WIDTH, HEIGHT = 2704, 1480
WORLD_W, WORLD_H = 2048, 1152
MAP_X, MAP_Y = 48, 190
SIDE_X = 2144


def vec(value: str) -> tuple[float, float]:
    if value.startswith("Vector2(") and value.endswith(")"):
        value = value[8:-1]
    numbers = re.findall(r"-?\d+(?:\.\d+)?", value)
    assert len(numbers) == 2, value
    return float(numbers[0]), float(numbers[1])


def point_text(point: tuple[float, float]) -> str:
    return f"{point[0]:g},{point[1]:g}"


def sections(path: Path) -> list[tuple[str, str, str]]:
    source = path.read_text(encoding="utf-8")
    matches = list(re.finditer(r'^\[node name="([^"]+)"([^\]]*)\]$', source, re.M))
    return [
        (match.group(1), match.group(2), source[match.end() : matches[i + 1].start() if i + 1 < len(matches) else len(source)])
        for i, match in enumerate(matches)
    ]


def node_positions(path: Path, parent: str | None = None) -> dict[str, tuple[float, float]]:
    found = {}
    for name, attributes, body in sections(path):
        if parent is not None and f'parent="{parent}"' not in attributes:
            continue
        match = re.search(r"^position = Vector2\(([^)]+)\)", body, re.M)
        if match:
            found[name] = vec(match.group(1))
    return found


def curve_points(path: Path, function: str) -> list[tuple[tuple[float, float], tuple[float, float], tuple[float, float]]]:
    source = path.read_text(encoding="utf-8")
    body = re.search(rf"static func {function}\(\) -> Curve2D:(.*?)\n\treturn curve", source, re.S)
    assert body, (path, function)
    points = []
    token = r"(?:Vector2\([^)]+\)|Vector2\.ZERO)"
    for position, incoming, outgoing in re.findall(
        rf"curve\.add_point\(({token}), ({token}), ({token})\)", body.group(1)
    ):
        parse = lambda value: (0.0, 0.0) if value == "Vector2.ZERO" else vec(value)
        points.append((parse(position), parse(incoming), parse(outgoing)))
    assert len(points) >= 2, (path, function)
    return points


def cubic_path(points: list[tuple[tuple[float, float], tuple[float, float], tuple[float, float]]]) -> str:
    commands = [f"M {point_text(points[0][0])}"]
    for previous, current in zip(points, points[1:]):
        before, _, outgoing = previous
        after, incoming, _ = current
        control_a = (before[0] + outgoing[0], before[1] + outgoing[1])
        control_b = (after[0] + incoming[0], after[1] + incoming[1])
        commands.append(f"C {point_text(control_a)} {point_text(control_b)} {point_text(after)}")
    return " ".join(commands)


def blockers() -> dict[str, tuple[float, float, float, float]]:
    path = MAPS / "components/escort_yard_blockers.tscn"
    source = path.read_text(encoding="utf-8")
    sizes = {
        name: vec(body)
        for name, body in re.findall(
            r'\[sub_resource type="RectangleShape2D" id="Block_([^"]+)"\]\s*size = Vector2\(([^)]+)\)',
            source,
        )
    }
    positions = node_positions(path, ".")
    result = {}
    for name, size in sizes.items():
        center = positions[name]
        result[name] = (center[0] - size[0] / 2, center[1] - size[1] / 2, *size)
    assert len(result) == 5, result
    return result


def crop_data() -> tuple[list[tuple[float, float]], list[tuple[float, float]]]:
    source = (V1 / "escort_crop_fields_v11.gd").read_text(encoding="utf-8")
    beds_match = re.search(r"const BEDS := \[(.*?)\]\s*const HEDGES", source, re.S)
    hedges_match = re.search(r"const HEDGES := \[(.*?)\]", source, re.S)
    assert beds_match and hedges_match
    crop_centers = []
    for origin_text, columns, rows, step_text in re.findall(
        r'\{"origin": Vector2\(([^)]+)\), "columns": (\d+), "rows": (\d+), "step": Vector2\(([^)]+)\)\}',
        beds_match.group(1),
    ):
        origin, step = vec(origin_text), vec(step_text)
        for row in range(int(rows)):
            for column in range(int(columns)):
                crop_centers.append((origin[0] + column * step[0] + (row % 2) * 5, origin[1] + row * step[1]))
    hedges = [vec(text) for text in re.findall(r"Vector2\(([^)]+)\)", hedges_match.group(1))]
    assert len(crop_centers) == 27 and len(hedges) == 8
    return crop_centers, hedges


def tree_roots() -> list[tuple[float, float]]:
    roots = []
    for filename, name in (("escort_shelterbelt_v11.gd", "_roots"), ("escort_shelterbelt_v12.gd", "_extra_roots")):
        source = (V1 / filename).read_text(encoding="utf-8")
        block = re.search(rf"var {name} := PackedVector2Array\(\[(.*?)\]\)", source, re.S)
        assert block, filename
        roots += [vec(text) for text in re.findall(r"Vector2\(([^)]+)\)", block.group(1))]
    return roots


def data_image(path: Path) -> str:
    raw = base64.b64encode(path.read_bytes()).decode("ascii")
    return f"data:image/png;base64,{raw}"


def label(x: float, y: float, text: str, size: int = 22, fill: str = "#e4e8da", weight: int = 500,
          extra: str = "") -> str:
    return f'<text x="{x:g}" y="{y:g}" font-size="{size}" font-weight="{weight}" fill="{fill}" {extra}>{html.escape(text)}</text>'


def rounded(x: float, y: float, width: float, height: float, fill: str, stroke: str = "none", radius: float = 12,
            extra: str = "") -> str:
    return f'<rect x="{x:g}" y="{y:g}" width="{width:g}" height="{height:g}" rx="{radius:g}" fill="{fill}" stroke="{stroke}" {extra}/>'


def svg() -> str:
    normal = MAPS / "escort_yard.tscn"
    anchors = node_positions(normal, "ActionAnchors")
    assert list(anchors) == ["talk", "explore", "loot", "engage", "trail_clue", "wild_forage", "wild_engage"]
    props = node_positions(normal, "Props")
    wagon = node_positions(V1 / "escort_region_candidate_v9.tscn", "Props")["WestOverturnedWagon"]
    milestone = node_positions(V1 / "escort_region_candidate_v7.tscn", "Props")["EastMilestone"]
    assert wagon == (400, 880) and milestone == (1600, 280)
    rects = blockers()
    crops, hedges = crop_data()
    roots = tree_roots()
    curves = {
        "west": (curve_points(V1 / "escort_landscape_v4.gd", "west_route"), 35, 55),
        "east": (curve_points(V1 / "escort_landscape_v4.gd", "east_route"), 31, 52),
        "south": (curve_points(V1 / "escort_terrain_v1.gd", "south_curve"), 36, 52),
    }
    cameras = [
        ("C1", "Full", (1024, 576), "0.30"),
        ("C2", "North", (1024, 415), "0.85"),
        ("C3", "Gate", (1024, 812), "1.30"),
        ("C4", "West", (510, 850), "1.30"),
        ("C5", "East", (1790, 440), "1.00"),
    ]
    body = []
    body.append(f'<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}" viewBox="0 0 {WIDTH} {HEIGHT}">')
    body.append('<rect width="100%" height="100%" fill="#101b21"/>')
    body.append('<g font-family="Segoe UI,Arial,sans-serif">')
    body.append(label(48, 70, "ESCORT YARD  /  V3 MACRO OWNERSHIP", 40, "#f1e7c7", 700))
    body.append(label(48, 112, "2048 × 1152 world pixels · exact scene geometry · proposed art areas dashed", 24, "#aabfc1"))
    body.append(rounded(2310, 41, 340, 58, "#3a262a", "#ea938b", 10))
    body.append(label(2340, 79, "DIAGNOSTIC ONLY", 24, "#ffc4ad", 700))
    body.append(label(48, 154, "World frame is drawn 1 px : 1 world px. V1 landscape and approved courtyard are unedited visual references.", 21, "#849da2"))

    body.append(f'<g transform="translate({MAP_X} {MAP_Y})">')
    body.append(rounded(0, 0, WORLD_W, WORLD_H, "#21312d", "#709490", 0, 'stroke-width="3"'))
    body.append(f'<image href="{data_image(WHOLE / "escort_landscape_2048x1152_v1.png")}" x="0" y="0" width="2048" height="1152" opacity="0.72"/>')
    body.append('<rect width="2048" height="1152" fill="#06181b" opacity="0.20"/>')
    for x in range(0, WORLD_W + 1, 256):
        body.append(f'<path d="M{x} 0 V1152" stroke="#dae8dd" stroke-opacity="0.13" stroke-width="2"/>')
        body.append(label(x + 7 if x < WORLD_W else x - 70, 28, str(x), 19, "#d3e5da", 600))
    for y in range(0, WORLD_H + 1, 256):
        body.append(f'<path d="M0 {y} H2048" stroke="#dae8dd" stroke-opacity="0.13" stroke-width="2"/>')
        body.append(label(8, y + 27 if y < WORLD_H else y - 9, str(y), 19, "#d3e5da", 600))

    # These three polygons are ownership proposals, not imported art masks.
    proposals = [
        ("M0,0 L748,0 776,180 708,345 689,525 623,684 574,838 508,1005 420,1152 0,1152 Z", "#288564", "#92edba"),
        ("M490,0 H1518 L1530,145 1446,238 1398,326 1316,416 1150,359 965,443 760,347 630,270 490,197 Z", "#237a75", "#7adfce"),
        ("M1543,0 H2048 V1152 H1442 L1408,979 1507,817 1460,626 1585,490 1519,293 Z", "#9a6d38", "#e6bd77"),
    ]
    for path, color, stroke in proposals:
        body.append(f'<path d="{path}" fill="{color}" fill-opacity="0.22" stroke="{stroke}" stroke-width="6" stroke-dasharray="22 15" stroke-opacity="0.92"/>')
    body.append(label(66, 325, "PROPOSED WEST FOREST", 32, "#d2f3d5", 700))
    body.append(label(760, 139, "PROPOSED NORTH BACKDROP", 30, "#d2f5eb", 700))
    body.append(label(1624, 85, "PROPOSED EAST FIELDS", 29, "#ffe1ab", 700))

    for name, (points, core, outer) in curves.items():
        path = cubic_path(points)
        body.append(f'<path d="{path}" fill="none" stroke="#3a271c" stroke-opacity="0.70" stroke-width="{2 * outer}" stroke-linecap="round" stroke-linejoin="round"/>')
        body.append(f'<path d="{path}" fill="none" stroke="#b98756" stroke-opacity="0.65" stroke-width="{2 * core}" stroke-linecap="round" stroke-linejoin="round"/>')
        body.append(f'<path d="{path}" fill="none" stroke="#f6d49a" stroke-opacity="0.95" stroke-width="5" stroke-dasharray="14 12"/>')
        for point, _, _ in points:
            body.append(f'<circle cx="{point[0]:g}" cy="{point[1]:g}" r="7" fill="#f7d290" stroke="#271912" stroke-width="2"/>')
    body.append(label(645, 947, "KNOWN WEST BÉZIER", 24, "#ffe0ac", 700))
    body.append(label(1292, 741, "KNOWN EAST BÉZIER", 24, "#ffe0ac", 700))
    body.append(label(1080, 1090, "KNOWN SOUTH BÉZIER", 24, "#ffe0ac", 700))
    body.append('<path d="M505,850 Q438,855 380,869" fill="none" stroke="#79e7eb" stroke-width="7" stroke-dasharray="18 13"/>')
    body.append('<path d="M420,869 L404,921" fill="none" stroke="#9cf0ef" stroke-width="3"/>')
    body.append(label(287, 946, "PROPOSED WEST CAP", 22, "#9cf0ef", 700))

    # Diagnostic source image is embedded at its exact scene transform.
    body.append(f'<image href="{data_image(ASSETS / "escort_yard_wilderness_688x384.png")}" x="680" y="384" width="688" height="384"/>')
    body.append('<rect x="680" y="384" width="688" height="384" fill="none" stroke="#ffdb76" stroke-width="7"/>')
    body.append(rounded(713, 708, 392, 44, "#443621", "#ffdb76", 8))
    body.append(label(730, 737, "APPROVED SOURCE · 688×384", 23, "#ffe7a1", 700))

    # The fixed collision rectangles are shown over the approved image.
    for index, (name, (x, y, w, h)) in enumerate(rects.items(), start=1):
        body.append(f'<rect x="{x:g}" y="{y:g}" width="{w:g}" height="{h:g}" fill="#e95162" fill-opacity="0.19" stroke="#f16c7e" stroke-width="3"/>')
        body.append(label(x + 8, y + 29, f"B{index}", 21, "#ffbec7", 700))

    for index, (x, y) in enumerate(roots, start=1):
        body.append(f'<circle cx="{x:g}" cy="{y:g}" r="12" fill="#0b4232" stroke="#99e2a7" stroke-width="3"/>')
        if index % 6 == 0:
            body.append(f'<circle cx="{x:g}" cy="{y:g}" r="3" fill="#ddf4cb"/>')
    body.append(label(52, 1044, f"V12 TREE ROOTS · {len(roots)}", 24, "#c6f5c5", 700))

    for x, y in crops:
        body.append(f'<rect x="{x - 48:g}" y="{y - 32:g}" width="96" height="64" fill="#d6ae51" fill-opacity="0.26" stroke="#f0cb6d" stroke-width="2"/>')
    for x, y in hedges:
        body.append(f'<rect x="{x - 48:g}" y="{y - 24:g}" width="96" height="48" fill="#4c8c52" fill-opacity="0.40" stroke="#a1e2a3" stroke-width="2"/>')
    body.append(label(1610, 602, "27 CROPS · 8 HEDGES", 24, "#ffe1a3", 700))

    fixed_landmarks = [
        (wagon, "WAGON · candidate V10", "#f9c37d", -285, 45),
        (milestone, "MILESTONE · candidate V7", "#f9c37d", -35, -27),
        (props["Farmstead"], "FARMSTEAD · normal", "#bbd9fa", -40, 63),
        (props["EasternField"], "FIELD PROP · normal", "#bbd9fa", -82, 83),
    ]
    for (x, y), text, color, dx, dy in fixed_landmarks:
        body.append(f'<circle cx="{x:g}" cy="{y:g}" r="16" fill="#1e2e36" stroke="{color}" stroke-width="5"/>')
        body.append(f'<circle cx="{x:g}" cy="{y:g}" r="4" fill="{color}"/>')
        body.append(label(x + dx, y + dy, text, 21, color, 700))

    for name, description, (x, y), zoom in cameras:
        body.append(f'<circle cx="{x:g}" cy="{y:g}" r="31" fill="none" stroke="#72d9ff" stroke-width="4"/>')
        body.append(f'<path d="M{x - 42:g},{y:g} H{x + 42:g} M{x:g},{y - 42:g} V{y + 42:g}" stroke="#72d9ff" stroke-width="3"/>')
        body.append(rounded(x + 38, y - 50, 58, 36, "#102a3b", "#72d9ff", 6, 'stroke-width="2"'))
        body.append(label(x + 48, y - 24, name, 21, "#bdeeff", 700))

    for index, (name, (x, y)) in enumerate(anchors.items(), start=1):
        if name in ("wild_forage", "wild_engage"):
            tag_x = x - 80 if name == "wild_forage" else x + 28
            tag_y = y - 103
            body.append(f'<path d="M{x:g},{y:g} L{tag_x + 16:g},{tag_y + 41:g}" fill="none" stroke="#e1d8ff" stroke-width="3"/>')
            body.append(f'<circle cx="{x:g}" cy="{y:g}" r="11" fill="#654ac6" stroke="#ede5ff" stroke-width="4"/>')
            body.append(rounded(tag_x, tag_y, 54, 38, "#4a368a", "#e1d8ff", 7, 'stroke-width="2"'))
            body.append(label(tag_x + 9, tag_y + 27, f"A{index}", 21, "#ffffff", 700))
        else:
            body.append(f'<circle cx="{x:g}" cy="{y:g}" r="21" fill="#654ac6" stroke="#ede5ff" stroke-width="4"/>')
            body.append(label(x - 16, y + 8, f"A{index}", 19, "#ffffff", 700))

    body.append('<rect x="0" y="0" width="2048" height="1152" fill="none" stroke="#9db8b4" stroke-width="4"/>')
    body.append('</g>')

    # Sidebar: solid marks are source geometry; dashed land polygons are proposals.
    body.append(rounded(SIDE_X, 190, 512, 1152, "#172a30", "#49646b", 12, 'stroke-width="2"'))
    x = SIDE_X + 27
    body.append(label(x, 243, "READ THIS MAP", 29, "#f0e5c5", 700))
    body.append(label(x, 278, "Solid = existing scene coordinates", 21, "#c9d4ce"))
    body.append(label(x, 307, "Dashed areas = V3 art proposals", 21, "#c9d4ce"))
    body.append(label(x, 336, "No proposed polygon is an art mask.", 21, "#c9d4ce"))
    body.append('<path d="M2168,360 H2628" stroke="#47616a" stroke-width="2"/>')
    body.append(label(x, 399, "PROTECTED COURTYARD", 25, "#ffe0a1", 700))
    body.append(label(x, 431, "World x 680..1367 · y 384..767", 21))
    body.append(label(x, 461, "Original sprite + five blockers", 21))
    body.append(label(x, 491, "No approved pixel edits", 21, "#ffcbbe"))
    body.append('<path d="M2168,515 H2628" stroke="#47616a" stroke-width="2"/>')
    body.append(label(x, 554, "KNOWN BÉZIER CORRIDORS", 25, "#ffe0a1", 700))
    body.append(label(x, 586, "West  core ±35 / outer ±55", 21))
    body.append(label(x, 615, "East  core ±31 / outer ±52", 21))
    body.append(label(x, 644, "South core ±36 / outer ±52", 21))
    body.append(label(x, 674, "Dotted west cap is proposed.", 21, "#a8efed"))
    body.append('<path d="M2168,697 H2628" stroke="#47616a" stroke-width="2"/>')
    body.append(label(x, 736, "NATIVE CAPTURE CENTERS", 25, "#bceaff", 700))
    for index, (name, description, center, zoom) in enumerate(cameras):
        body.append(label(x, 769 + 29 * index, f"{name} {description:5s} ({center[0]},{center[1]}) z{zoom}", 20, "#d5e8ee"))
    body.append('<path d="M2168,908 H2628" stroke="#47616a" stroke-width="2"/>')
    body.append(label(x, 947, "SEVEN ACTION ANCHORS", 25, "#dfd2ff", 700))
    for index, (name, (ax, ay)) in enumerate(anchors.items(), start=1):
        body.append(label(x, 980 + 29 * (index - 1), f"A{index} {name:15s} ({ax},{ay})", 20, "#e1d8ff"))
    body.append('<path d="M2168,1191 H2628" stroke="#47616a" stroke-width="2"/>')
    body.append(label(x, 1229, "B1–B5 = fixed blocker boxes", 21, "#ffb9c0", 700))
    body.append(label(x, 1259, "Tree dots = V12 prop roots", 21, "#c6f5c5"))
    body.append(label(x, 1289, "Crops/hedges = V11 instances", 21, "#ffe1a3"))
    body.append('</g>')
    body.append(label(48, 1406, "SOURCE-ALIGNED DESIGN EVIDENCE  ·  NOT RUNTIME ART  ·  NOT A NORMAL-SCENE ADMISSION", 28, "#f2d8a0", 700))
    body.append(label(48, 1445, "The 2048×1152 map frame is embedded in a 2704×1480 annotated canvas; see README.md for scene paths and exact bounds.", 20, "#9eb0b3"))
    body.append('</svg>')
    return "\n".join(body) + "\n"


def main() -> None:
    assert Image.open(WHOLE / "escort_landscape_2048x1152_v1.png").size == (WORLD_W, WORLD_H)
    assert Image.open(ASSETS / "escort_yard_wilderness_688x384.png").size == (688, 384)
    source = svg()
    svg_path = HERE / "ESCORT_V3_LAYOUT_2048x1152.svg"
    png_path = HERE / "ESCORT_V3_LAYOUT_2048x1152.png"
    svg_path.write_text(source, encoding="utf-8")
    cairosvg.svg2png(bytestring=source.encode("utf-8"), write_to=str(png_path), output_width=WIDTH, output_height=HEIGHT)
    assert Image.open(png_path).size == (WIDTH, HEIGHT)
    print(f"Wrote {svg_path.name} and {png_path.name}; tree roots={len(tree_roots())}; crops={len(crop_data()[0])}")


if __name__ == "__main__":
    main()
