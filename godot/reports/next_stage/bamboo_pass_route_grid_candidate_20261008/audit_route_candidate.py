#!/usr/bin/env python3
"""Validate a review-only Bamboo Pass route graph against its 64 px atlas."""

from __future__ import annotations

import hashlib
import json
import struct
from collections import deque
from pathlib import Path
from typing import Any


REPO_ROOT = Path(__file__).resolve().parents[4]
HERE = Path(__file__).resolve().parent
LAYOUT_PATH = HERE / "candidate_layout.json"
REPORT_PATH = HERE / "audit_report.json"
BITS = ((0, -1, 1, "north"), (1, 0, 2, "east"), (0, 1, 4, "south"), (-1, 0, 8, "west"))


def repo_path(path: str) -> Path:
    if path.startswith("res://"):
        return REPO_ROOT / "godot" / path.removeprefix("res://")
    return REPO_ROOT / path


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def png_size(path: Path) -> tuple[int, int]:
    data = path.read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n" or data[12:16] != b"IHDR":
        raise AssertionError(f"not a PNG with an IHDR header: {path}")
    return struct.unpack(">II", data[16:24])


def cells_from_layout(layout: dict[str, Any]) -> set[tuple[int, int]]:
    cells: set[tuple[int, int]] = set()
    for path_id, path_cells in layout["paths"].items():
        previous: tuple[int, int] | None = None
        for raw_cell in path_cells:
            cell = (int(raw_cell[0]), int(raw_cell[1]))
            if previous is not None and abs(cell[0] - previous[0]) + abs(cell[1] - previous[1]) != 1:
                raise AssertionError(f"path {path_id} teleports between {previous} and {cell}")
            cells.add(cell)
            previous = cell
    return cells


def connected_components(cells: set[tuple[int, int]]) -> list[set[tuple[int, int]]]:
    remaining = set(cells)
    components: list[set[tuple[int, int]]] = []
    while remaining:
        start = next(iter(remaining))
        pending = deque([start])
        component: set[tuple[int, int]] = set()
        remaining.remove(start)
        while pending:
            x, y = pending.popleft()
            component.add((x, y))
            for dx, dy, _bit, _name in BITS:
                neighbor = (x + dx, y + dy)
                if neighbor in remaining:
                    remaining.remove(neighbor)
                    pending.append(neighbor)
        components.append(component)
    return components


def main() -> int:
    layout = json.loads(LAYOUT_PATH.read_text(encoding="utf-8"))
    width = int(layout["region"]["width_cells"])
    height = int(layout["region"]["height_cells"])
    cell_px = int(layout["region"]["cell_px"])
    cells = cells_from_layout(layout)
    assert cells, "route graph must contain cells"
    for x, y in cells:
        assert 0 <= x < width and 0 <= y < height, f"route cell outside region: {(x, y)}"

    masks: dict[tuple[int, int], int] = {}
    edge_count = 0
    for x, y in cells:
        mask = 0
        degree = 0
        for dx, dy, bit, name in BITS:
            neighbor = (x + dx, y + dy)
            if neighbor in cells:
                mask |= bit
                degree += 1
                if name == "east":
                    edge_count += 1
                elif name == "south":
                    edge_count += 1
        masks[(x, y)] = mask
        assert 1 <= degree <= 4, f"invalid road degree at {(x, y)}"

    components = connected_components(cells)
    assert len(components) == 1, f"expected one connected road network, got {len(components)}"
    cycle_rank = edge_count - len(cells) + len(components)

    path_asset = layout["assets"]["path_connectors"]
    atlas_path = repo_path(path_asset["texture"])
    manifest_path = repo_path(path_asset["manifest"])
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    atlas_expected = (int(path_asset["columns"]) * int(path_asset["tile_px"]),
                     int(path_asset["rows"]) * int(path_asset["tile_px"]))
    assert png_size(atlas_path) == atlas_expected, "connector atlas dimensions do not match the layout"
    manifest_tiles = {int(tile["mask"]): tile for tile in manifest["tiles"]}
    assert set(manifest_tiles) == set(range(16)), "connector atlas must provide all 16 cardinal masks"
    assert all(int(manifest_tiles[mask]["index"]) == mask for mask in range(16)), \
        "connector manifest must keep row-major index equal to the edge mask"
    for cell, mask in masks.items():
        assert mask in manifest_tiles, f"no atlas tile for mask {mask} at {cell}"
        for dx, dy, bit, _name in BITS:
            neighbor = (cell[0] + dx, cell[1] + dy)
            if mask & bit:
                assert neighbor in cells, f"mask {mask} at {cell} reaches a missing neighbor"
                opposite = {1: 4, 2: 8, 4: 1, 8: 2}[bit]
                assert masks[neighbor] & opposite, f"one-sided road seam between {cell} and {neighbor}"

    exits = {name: tuple(map(int, cell)) for name, cell in layout["exits"].items()}
    expected_leaves = {exits["north"], exits["south"], (27, 14)}
    degrees = {
        cell: sum((cell[0] + dx, cell[1] + dy) in cells for dx, dy, _bit, _name in BITS)
        for cell in cells
    }
    leaves = {cell for cell, degree in degrees.items() if degree == 1}
    assert leaves == expected_leaves, f"unexpected dead ends: {sorted(leaves ^ expected_leaves)}"
    for exit_cell in exits.values():
        assert exit_cell in components[0], f"exit is disconnected: {exit_cell}"
    assert cycle_rank == 4, f"expected four independently returning loops, got cycle rank {cycle_rank}"

    markers = layout["activities"]
    marker_cells = [tuple(map(int, activity["cell"])) for activity in markers]
    assert len(marker_cells) == len(set(marker_cells)), "activity markers must not overlap"
    for activity, cell in zip(markers, marker_cells):
        assert 0 <= cell[0] < width and 0 <= cell[1] < height, f"marker outside region: {activity['id']}"
        distance = min(abs(cell[0] - road[0]) + abs(cell[1] - road[1]) for road in cells)
        assert distance <= 1, f"activity {activity['id']} is not reachable from its road loop"
        assert 0 <= int(activity["marker_tile"]) < 4, f"marker tile is invalid: {activity['id']}"

    placement_cells: set[tuple[int, int]] = set()
    for placement in layout.get("placements", []):
        asset_id = str(placement["asset"])
        assert asset_id in layout["assets"], f"unknown placed asset: {asset_id}"
        asset = layout["assets"][asset_id]
        cell = tuple(map(int, placement["cell"]))
        assert 0 <= cell[0] < width and 0 <= cell[1] < height, f"prop outside region: {placement}"
        assert cell not in cells, f"decorative prop overlaps route cell: {placement}"
        assert cell not in marker_cells, f"decorative prop overlaps activity marker: {placement}"
        assert cell not in placement_cells, f"two decorative placements overlap: {cell}"
        tile_count = int(asset["columns"]) * int(asset["rows"])
        assert 0 <= int(placement["tile"]) < tile_count, f"invalid source tile: {placement}"
        placement_cells.add(cell)

    scenery_cells: set[tuple[int, int]] = set()
    for scenery in layout.get("scenery", []):
        asset_id = str(scenery["asset"])
        assert asset_id in layout["assets"], f"unknown scenery asset: {asset_id}"
        asset = layout["assets"][asset_id]
        origin_x, origin_y = map(int, scenery["origin_px"])
        width_px, height_px = map(int, asset["pixel_size"])
        assert origin_x >= 0 and origin_y >= 0, f"scenery origin outside region: {scenery}"
        assert origin_x + width_px <= width * cell_px and origin_y + height_px <= height * cell_px, \
            f"scenery extent outside region: {scenery}"
        left = origin_x // cell_px
        top = origin_y // cell_px
        right = (origin_x + width_px - 1) // cell_px
        bottom = (origin_y + height_px - 1) // cell_px
        for y in range(top, bottom + 1):
            for x in range(left, right + 1):
                cell = (x, y)
                assert cell not in cells, f"scenery footprint overlaps route cell: {scenery} at {cell}"
                assert cell not in marker_cells, f"scenery footprint overlaps activity marker: {scenery} at {cell}"
                scenery_cells.add(cell)
    grid_w, grid_h = map(int, layout["region"]["camera_cell_window"])
    marker_limit = int(layout["region"]["max_interactive_markers_per_view"])
    densest = {"count": 0, "origin": [0, 0], "marker_ids": []}
    for origin_y in range(height - grid_h + 1):
        for origin_x in range(width - grid_w + 1):
            in_view = [
                activity["id"] for activity, (x, y) in zip(markers, marker_cells)
                if origin_x <= x < origin_x + grid_w and origin_y <= y < origin_y + grid_h
            ]
            if len(in_view) > densest["count"]:
                densest = {"count": len(in_view), "origin": [origin_x, origin_y], "marker_ids": in_view}
    assert densest["count"] <= marker_limit, f"marker density exceeds the camera limit: {densest}"
    assert marker_cells[0][1] < 4, "the clue should sit before the first upper-loop junction"
    battle = next(tuple(map(int, item["cell"])) for item in markers if item["id"] == "visible_battle")
    cache = next(tuple(map(int, item["cell"])) for item in markers if item["id"] == "cache")
    assert abs(battle[0] - cache[0]) + abs(battle[1] - cache[1]) >= 3, \
        "cache should sit beyond the visible battle marker"

    asset_hashes: dict[str, dict[str, str]] = {}
    for asset_id, asset in layout["assets"].items():
        texture_path = repo_path(asset["texture"])
        expected_size = (int(asset["columns"]) * int(asset["tile_px"]),
                         int(asset["rows"]) * int(asset["tile_px"])) if "columns" in asset else tuple(asset["pixel_size"])
        assert png_size(texture_path) == expected_size, f"asset dimensions differ for {asset_id}"
        asset_hashes[asset_id] = {"texture": sha256(texture_path)}
        if "manifest" in asset:
            manifest_file = repo_path(asset["manifest"])
            assert manifest_file.is_file(), f"missing manifest for {asset_id}"
            asset_hashes[asset_id]["manifest"] = sha256(manifest_file)
    blueprint_path = REPO_ROOT / layout["blueprint"]
    assert blueprint_path.is_file(), "the source blueprint is missing"

    report = {
        "schema": "jianghu.qinghe.bamboo_pass_route_grid_audit.v1",
        "candidate_only": True,
        "runtime_registration": False,
        "world_state_mutated": False,
        "rng_service_used": False,
        "source_blueprint": {"path": layout["blueprint"], "sha256": sha256(blueprint_path)},
        "layout_sha256": sha256(LAYOUT_PATH),
        "region": layout["region"],
        "route_graph": {
            "road_cells": len(cells),
            "edges": edge_count,
            "connected_components": len(components),
            "cycle_rank": cycle_rank,
            "expected_loops": 4,
            "endpoints": [list(cell) for cell in sorted(leaves)],
            "exits_connected": True,
            "atlas_masks_used": sorted(set(masks.values())),
            "cell_masks": [
                {"cell": list(cell), "mask": masks[cell]}
                for cell in sorted(masks, key=lambda item: (item[1], item[0]))
            ],
        },
        "activities": markers,
        "decorative_placement_audit": {
            "single_cell_placements": len(placement_cells),
            "scenery_items": len(layout.get("scenery", [])),
            "scenery_footprint_cells": len(scenery_cells),
            "placements_clear_of_route_and_markers": True,
            "scenery_clear_of_route_and_markers": True,
        },
        "marker_density": {
            "maximum_in_camera_window": densest["count"],
            "limit": marker_limit,
            "camera_window_cells": [grid_w, grid_h],
            "densest_window": densest,
        },
        "asset_sha256": asset_hashes,
        "limitations": layout["limitations"],
    }
    REPORT_PATH.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({
        "report": str(REPORT_PATH.relative_to(REPO_ROOT)),
        "road_cells": len(cells),
        "connected_components": len(components),
        "cycle_rank": cycle_rank,
        "endpoints": sorted(leaves),
        "max_markers_in_640x360_view": densest["count"],
        "densest_view": densest,
        "candidate_assets_pinned": len(asset_hashes),
    }, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
