"""Overlay current Bamboo road pixels and regional actions on the V2 macro plan."""

from __future__ import annotations

import base64
import hashlib
import io
import json
import re
from pathlib import Path

import cairosvg
import numpy as np
from PIL import Image


ROOT = Path(__file__).resolve().parents[1]
PLAN = ROOT / "docs/design/QINGHE_BAMBOO_PASS_INTEGRATION_BLUEPRINT_V2.svg"
CATALOG = ROOT / "labs/skeleton_lab/encounter_tile_catalog.gd"
ROAD = ROOT / "labs/skeleton_lab/screens/encounter/maps/bamboo_road_detail.png"
DISTRICT = ROOT / "labs/skeleton_lab/assets/encounter_tiles/bamboo_wilderness_688x384.png"
MAP_SCENE = ROOT / "labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn"
V49_RUNNER = ROOT / "labs/standalone_qinghe/evidence/bamboo_v49_full_region_route/capture_bamboo_v49_full_region_route.gd"
V49_LOG = ROOT / "labs/standalone_qinghe/evidence/bamboo_v49_full_region_route/capture.log"
OUT_SVG = ROOT / "docs/design/QINGHE_BAMBOO_PASS_CURRENT_ROUTE_LAYOUT_V1.svg"
OUT_PNG = ROOT / "docs/design/QINGHE_BAMBOO_PASS_CURRENT_ROUTE_LAYOUT_V1.png"
OUT_JSON = ROOT / "docs/design/QINGHE_BAMBOO_PASS_CURRENT_ROUTE_LAYOUT_V1.json"


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read_bamboo_region_actions(source: str) -> list[dict[str, object]]:
    site = source.index('"tile.qinghe.bamboo_road": {')
    next_site = source.index('"tile.qinghe.ruined_temple": {', site)
    block = source[site:next_site]
    start = block.index('"wilderness_actions": [')
    end = block.index("\n\t\t],", start)
    section = block[start:end]
    pattern = re.compile(
        r'\{"id":\s*"([^"]+)".*?"kind":\s*"([^"]+)".*?'
        r'"label":\s*"([^"]+)".*?"position":\s*\[(\d+),\s*(\d+)\]'
    )
    actions = [
        {"id": m.group(1), "kind": m.group(2), "label": m.group(3),
         "position": [int(m.group(4)), int(m.group(5))]}
        for m in pattern.finditer(section)
    ]
    if len(actions) != 5:
        raise RuntimeError(f"Expected 5 Bamboo region actions, found {len(actions)}")
    return actions


def verify_scene_action_anchors(scene_text: str, catalog_actions: list[dict[str, object]]) -> None:
    scene_actions: dict[str, list[int]] = {}
    for action in catalog_actions:
        action_id = str(action["id"])
        match = re.search(
            rf'\[node name="{re.escape(action_id)}" parent="ActionAnchors"[^\]]*\](.*?)(?=\n\[node|\Z)',
            scene_text,
            re.S,
        )
        if not match:
            raise RuntimeError(f"The Bamboo scene has no ActionAnchors node for {action_id}")
        node_text = match.group(1)
        position = re.search(r"position = Vector2\(([-\d.]+),\s*([-\d.]+)\)", node_text)
        scene_id = re.search(r'action_id = "([^"]+)"', node_text)
        if position is None or scene_id is None or scene_id.group(1) != action_id:
            raise RuntimeError(f"The Bamboo scene binding is malformed for {action_id}")
        scene_actions[action_id] = [round(float(position.group(1))), round(float(position.group(2)))]
    for action in catalog_actions:
        action_id = str(action["id"])
        if scene_actions[action_id] != action["position"]:
            raise RuntimeError(
                f"Scene/catalog anchor mismatch for {action_id}: "
                f"{scene_actions[action_id]} != {action['position']}"
            )


def read_v49_traversal(runner: str, capture_log: str) -> list[dict[str, object]]:
    waypoint_block = re.search(r"const WAYPOINTS := \[(.*?)\n\]", runner, re.S)
    if waypoint_block is None:
        raise RuntimeError("V49 waypoint list is missing")
    targets = [
        [float(x), float(y)]
        for x, y in re.findall(r"Vector2\(([-\d.]+),\s*([-\d.]+)\)", waypoint_block.group(1))
    ]
    reached = [
        {"target": [float(tx), float(ty)], "foot": [float(fx), float(fy)]}
        for tx, ty, fx, fy in re.findall(
            r"V49 waypoint reached \(([-\d.]+),\s*([-\d.]+)\) at \(([-\d.]+),\s*([-\d.]+)\)",
            capture_log,
        )
    ]
    if not targets or targets != [point["target"] for point in reached]:
        raise RuntimeError("V49 source waypoints do not match its recorded reached-waypoint log")
    if len(reached) != 22:
        raise RuntimeError(f"Expected 22 recorded V49 waypoints, found {len(reached)}")
    return reached


def make_road_review_image(source: Image.Image) -> Image.Image:
    """Keep the current road alpha geometry, recolored only for map legibility."""
    pixels = np.asarray(source.convert("RGBA")).copy()
    alpha = pixels[:, :, 3]
    pixels[:, :, 0] = 56
    pixels[:, :, 1] = 213
    pixels[:, :, 2] = 199
    pixels[:, :, 3] = (alpha.astype(np.uint16) * 235 // 255).astype(np.uint8)
    return Image.fromarray(pixels, "RGBA")


def road_to_anchor_distances(road: Image.Image, actions: list[dict[str, object]]) -> dict[str, float]:
    action_positions = [action["position"] for action in actions]
    return dict(zip((str(action["id"]) for action in actions), nearest_road_distances(road, action_positions)))


def nearest_road_distances(road: Image.Image, positions: list[list[float] | list[int]]) -> list[float]:
    alpha = np.asarray(road.getchannel("A")) > 0
    ys, xs = np.nonzero(alpha)
    road_points = np.column_stack((xs, ys)).astype(np.int32)
    distances = []
    for position in positions:
        x, y = position
        delta = road_points - np.asarray([round(float(x)), round(float(y))], dtype=np.int32)
        nearest_sq = int(np.min(np.einsum("ij,ij->i", delta, delta)))
        distances.append(round(nearest_sq ** 0.5, 2))
    return distances


def insert_markers(svg: str, actions: list[dict[str, object]]) -> str:
    insertion_point = '<g transform="translate(1105 138)">'
    if insertion_point not in svg:
        raise RuntimeError("Could not find V2 map legend group")
    markers = []
    for index, action in enumerate(actions, start=1):
        x, y = action["position"]
        cx, cy = int(x) / 2, int(y) / 2
        markers.append(
            f'<g aria-label="Catalog action {index}: {action["id"]}">'
            f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="10" fill="#ffd36c" '
            'stroke="#27342c" stroke-width="2.5"/>'
            f'<text x="{cx:.1f}" y="{cy + 4:.1f}" text-anchor="middle" '
            'font-family="Arial,sans-serif" font-size="11" font-weight="700" '
            f'fill="#1b241e">{index}</text></g>'
        )
    # Markers live inside the 46×138 translated map group, so the coordinates
    # above are native world positions at the V2 plan's 0.5 scale.
    group_end = '<text class="tiny" x="8" y="595">0</text>'
    if group_end not in svg:
        raise RuntimeError("Could not find the V2 map coordinate label")
    return svg.replace(group_end, "\n".join(markers) + group_end, 1)


def insert_v49_path(svg: str, reached: list[dict[str, object]]) -> str:
    group_end = '<text class="tiny" x="8" y="595">0</text>'
    if group_end not in svg:
        raise RuntimeError("Could not find the V2 map coordinate label for the V49 path")
    points = " ".join(
        f"{float(point['foot'][0]) / 2:.2f},{float(point['foot'][1]) / 2:.2f}"
        for point in reached
    )
    path = (
        '<polyline aria-label="V49 input-driven route; 22 reached waypoints" '
        f'points="{points}" fill="none" stroke="#20251f" stroke-width="8" '
        'stroke-linecap="round" stroke-linejoin="round" opacity=".82"/>'
        '<polyline aria-label="V49 input-driven route; 22 reached waypoints" '
        f'points="{points}" fill="none" stroke="#ffe275" stroke-width="4" '
        'stroke-linecap="round" stroke-linejoin="round"/>'
    )
    return svg.replace(group_end, path + group_end, 1)


def main() -> None:
    plan = PLAN.read_text(encoding="utf-8")
    catalog = CATALOG.read_text(encoding="utf-8")
    map_scene = MAP_SCENE.read_text(encoding="utf-8")
    v49_runner = V49_RUNNER.read_text(encoding="utf-8")
    v49_log = V49_LOG.read_text(encoding="utf-8")
    source_road = Image.open(ROAD).convert("RGBA")
    district = Image.open(DISTRICT).convert("RGBA")
    actions = read_bamboo_region_actions(catalog)
    v49_reached = read_v49_traversal(v49_runner, v49_log)
    verify_scene_action_anchors(map_scene, actions)

    if source_road.size != (2048, 1152):
        raise RuntimeError(f"Road texture dimensions changed: {source_road.size}")
    if district.size != (688, 384):
        raise RuntimeError(f"District master dimensions changed: {district.size}")
    if '[ext_resource type="Texture2D" path="res://labs/skeleton_lab/assets/encounter_tiles/bamboo_wilderness_688x384.png" id="4_16jiv"]' not in map_scene:
        raise RuntimeError("BambooPass district master binding changed")
    if 'source_image_path = "res://labs/skeleton_lab/screens/encounter/maps/bamboo_road_detail.png"' not in map_scene:
        raise RuntimeError("BambooPass no longer binds the expected road texture")
    if not re.search(r'\[node name="CurvedRoadDetail" type="Sprite2D" parent="\."', map_scene):
        raise RuntimeError("CurvedRoadDetail node is missing")
    if 'z_index = -9' not in map_scene:
        raise RuntimeError("Road sprite depth changed; update this visual map")
    if not re.search(r'\[node name="BambooDistrictLandmark" type="Sprite2D" parent="\."', map_scene):
        raise RuntimeError("Bamboo district Sprite2D is missing")

    # The source plan had two SVG default-fill defects: open grid paths and
    # dashed block rectangles render as filled shapes unless fill=none is set.
    plan = plan.replace(
        ".route{fill:none;stroke:#c4a16b;stroke-width:11;stroke-linecap:round;stroke-linejoin:round}",
        ".route{fill:none;stroke:#829079;stroke-opacity:.40;stroke-width:8;stroke-linecap:round;stroke-linejoin:round}",
    ).replace(
        ".spur{fill:none;stroke:#d5bb80;stroke-width:6;stroke-linecap:round}",
        ".spur{fill:none;stroke:#829079;stroke-opacity:.40;stroke-width:5;stroke-linecap:round}",
    ).replace(
        ".block{stroke:#d2d9bc;stroke-opacity:.46;stroke-width:2;stroke-dasharray:8 7}",
        ".block{fill:none;stroke:#d2d9bc;stroke-opacity:.46;stroke-width:2;stroke-dasharray:8 7}",
    ).replace(
        ".grid{stroke:#879477;stroke-opacity:.13;stroke-width:1}",
        ".grid{fill:none;stroke:#879477;stroke-opacity:.13;stroke-width:1}",
    )

    # Embed current road pixels before the district, matching the scene's
    # CurvedRoadDetail z=-9 and district Sprite2D z=-2 ordering.
    road_buffer = io.BytesIO()
    make_road_review_image(source_road).save(road_buffer, format="PNG", optimize=True)
    encoded_road = base64.b64encode(road_buffer.getvalue()).decode("ascii")
    district_buffer = io.BytesIO()
    district.save(district_buffer, format="PNG", optimize=True)
    encoded_district = base64.b64encode(district_buffer.getvalue()).decode("ascii")
    road_element = (
        '<image x="0" y="0" width="1024" height="576" preserveAspectRatio="none" '
        'href="data:image/png;base64,' + encoded_road + '"/>'
    )
    district_rect = '<rect class="district" x="340" y="192" width="344" height="192" rx="3"/>'
    if district_rect not in plan:
        raise RuntimeError("Could not locate the district rectangle for layer ordering")
    plan = plan.replace(district_rect, road_element + district_rect, 1)
    district_image = (
        '<image x="340" y="192" width="344" height="192" '
        'preserveAspectRatio="none" href="data:image/png;base64,' + encoded_district + '"/>'
    )
    plan = plan.replace(district_rect, district_image, 1)

    # The existing outer map group scales route art and action anchors by 0.5.
    plan = insert_v49_path(plan, v49_reached)
    plan = insert_markers(plan, actions)
    plan = plan.replace(
        '<text class="small" x="22" y="450">Gold outline = first style proof</text>',
        '<text class="small" x="22" y="436">Gold outline = first style proof</text>'
        '<text class="small" x="22" y="462">Gold path = V49 test sweep</text>'
        '<text class="small" x="22" y="488">Muted lines = V2 route sketch</text>'
        '<text class="small" x="22" y="514">Teal = current painted road art</text>'
        '<text class="small" x="22" y="540">Gold dots 1-5 = catalog actions</text>',
    ).replace(
        '<text class="small" x="22" y="478">Gold lines = route topology</text>', ""
    ).replace(
        '<text class="small" x="22" y="506">Dashed lines = art overlaps</text>', ""
    ).replace(
        '<text class="tiny" x="22" y="546">Diagram guides production; it is</text>',
        '<text class="tiny" x="22" y="558">V49 reached 22 points; state/RNG unchanged.</text>',
    ).replace(
        '<text class="tiny" x="22" y="564">never sampled into runtime art.</text>',
        "",
    )

    OUT_SVG.write_text(plan, encoding="utf-8")
    cairosvg.svg2png(bytestring=plan.encode("utf-8"), write_to=str(OUT_PNG))

    alpha = source_road.getchannel("A")
    action_distances = road_to_anchor_distances(source_road, actions)
    v49_road_distances = nearest_road_distances(
        source_road, [point["foot"] for point in v49_reached]
    )
    manifest = {
        "schema_version": 1,
        "purpose": "current Bamboo road art, catalog actions, and V49 traversal composition review",
        "source_files": {
            str(PLAN.relative_to(ROOT)).replace("\\", "/"): sha256(PLAN),
            str(CATALOG.relative_to(ROOT)).replace("\\", "/"): sha256(CATALOG),
            str(ROAD.relative_to(ROOT)).replace("\\", "/"): sha256(ROAD),
            str(DISTRICT.relative_to(ROOT)).replace("\\", "/"): sha256(DISTRICT),
            str(MAP_SCENE.relative_to(ROOT)).replace("\\", "/"): sha256(MAP_SCENE),
            str(V49_RUNNER.relative_to(ROOT)).replace("\\", "/"): sha256(V49_RUNNER),
            str(V49_LOG.relative_to(ROOT)).replace("\\", "/"): sha256(V49_LOG),
        },
        "road_layer": {
            "node": "CurvedRoadDetail",
            "z_index": -9,
            "district_node": "BambooDistrictLandmark",
            "district_z_index": -2,
            "dimensions": list(source_road.size),
            "alpha_pixel_count": int(np.count_nonzero(np.asarray(alpha))),
            "alpha_bounds": list(alpha.getbbox()),
            "action_to_nearest_road_pixel_distance": action_distances,
        },
        "district_master": {
            "asset": str(DISTRICT.relative_to(ROOT)).replace("\\", "/"),
            "scene_node": "BambooDistrictLandmark",
            "position": [680, 384],
            "dimensions": list(district.size),
            "svg_dimensions_at_scale": [344, 192],
            "v49_start_return_approach": {
                "world_position": [978, 608],
                "district_local_position": [298, 224],
                "source_pixel_rgba": list(district.getpixel((298, 224))),
                "visual_read": "inside the existing brown earthen clearing in the district master",
                "road_sprite_underlay_gap_px": 64.0,
                "additional_connector_required": False,
                "review_asset": "docs/design/art_trials/bamboo_central_approach_v1/REVIEW.md",
            },
        },
        "actions": actions,
        "v49_input_driven_traversal": {
            "evidence": str(V49_LOG.relative_to(ROOT)).replace("\\", "/"),
            "waypoint_count": len(v49_reached),
            "reached_foot_positions": [point["foot"] for point in v49_reached],
            "role": "collision/reachability test path; not a road-design authority",
            "nearest_painted_road_px_by_waypoint": v49_road_distances,
            "waypoints_within_16px_of_painted_road": sum(distance <= 16 for distance in v49_road_distances),
            "max_waypoint_distance_from_painted_road_px": max(v49_road_distances),
            "west_to_center_test_leg": {
                "target_start": [480, 608],
                "target_end": [978, 608],
                "centerline_pixel_count": 499,
                "pixels_overlapping_road_alpha": int(np.count_nonzero(
                    np.asarray(source_road.getchannel("A"))[608, 480:979] > 0
                )),
                "painted_road_overlap_fraction": round(float(np.mean(
                    np.asarray(source_road.getchannel("A"))[608, 480:979] > 0
                )), 4),
            },
            "state_and_world_rng_unchanged": "recorded in V49 capture log",
        },
        "scene_action_anchors_match_catalog": True,
        "world_size": [2048, 1152],
        "diagram_scale": "0.5 diagram pixels per world pixel",
        "limits": [
            "teal is a recolor of the current road texture alpha mask for map legibility",
            "road alpha shows Sprite2D art pixels, not the collision shape",
            "the district Sprite2D renders above and can hide road pixels within its span",
            "anchor-to-road distance is geometric proximity, not reachability verification",
            "V49's 22 reached waypoints prove only that its input-driven test sweep was traversable on that capture run",
            "the V49 sweep is not a road-design authority or proof that every action can be activated from it",
            "V2 lines are the planned route sketch; compare visibly with the current road layer",
        ],
    }
    OUT_JSON.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({
        "svg": str(OUT_SVG), "png": str(OUT_PNG), "manifest": str(OUT_JSON),
        "road_alpha_pixels": manifest["road_layer"]["alpha_pixel_count"],
        "road_bounds": manifest["road_layer"]["alpha_bounds"],
        "action_to_road_px": action_distances,
    }, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
