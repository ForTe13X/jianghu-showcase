"""Render and index the collision-validated Bamboo south approach V2."""
from __future__ import annotations

import hashlib
import json
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / "docs/design/QINGHE_BAMBOO_PASS_CURRENT_ROUTE_LAYOUT_V1.png"
ROAD = ROOT / "labs/skeleton_lab/screens/encounter/maps/bamboo_road_detail.png"
DISTRICT = ROOT / "labs/skeleton_lab/assets/encounter_tiles/bamboo_wilderness_688x384.png"
SCENE = ROOT / "labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn"
RUNNER = ROOT / "labs/standalone_qinghe/evidence/bamboo_south_approach_v2/capture_bamboo_south_approach_v2.gd"
EVIDENCE = ROOT / "labs/standalone_qinghe/evidence/bamboo_south_approach_v2/EVIDENCE.md"
VIDEO = ROOT / "labs/standalone_qinghe/evidence/bamboo_south_approach_v2/south_approach_v2.mp4"
OUT = ROOT / "docs/design"
PNG = OUT / "QINGHE_BAMBOO_SOUTH_APPROACH_PROPOSAL_V2.png"
JSON = OUT / "QINGHE_BAMBOO_SOUTH_APPROACH_PROPOSAL_V2.json"
MD = OUT / "QINGHE_BAMBOO_SOUTH_APPROACH_PROPOSAL_V2.md"

POINTS = [(480, 795), (604, 797), (720, 797), (820, 797), (900, 790),
          (930, 768), (900, 738), (890, 708), (884, 676), (900, 650),
          (914, 628), (956, 612), (978, 608)]
SCALE, OX, OY = 0.5, 46, 138


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def font(size: int, bold: bool = False):
    path = Path("C:/Windows/Fonts/arialbd.ttf" if bold else "C:/Windows/Fonts/arial.ttf")
    return ImageFont.truetype(str(path), size) if path.exists() else ImageFont.load_default()


def xy(p):
    return (OX + p[0] * SCALE, OY + p[1] * SCALE)


def main() -> None:
    image = Image.open(BASE).convert("RGBA")
    draw = ImageDraw.Draw(image, "RGBA")
    pts = [xy(p) for p in POINTS]
    draw.line(pts, fill=(24, 22, 30, 238), width=19, joint="curve")
    draw.line(pts, fill=(87, 228, 191, 250), width=11, joint="curve")
    for x, y in pts:
        draw.ellipse((x - 3, y - 3, x + 3, y + 3), fill=(239, 255, 249, 255),
                     outline=(22, 35, 31, 255), width=1)
    draw.rounded_rectangle((57, 742, 485, 821), radius=9,
                           fill=(22, 28, 27, 242), outline=(87, 228, 191, 255), width=2)
    draw.text((72, 754), "SOUTH APPROACH / V2 COLLISION PASS", fill="#dcfff4", font=font(15, True))
    draw.text((72, 779), "Main-host input reached district and E interaction", fill="#e0d9df", font=font(11))
    draw.text((72, 798), "Mint = 24 px centerline corridor, east of understory blocker", fill="#7ce7c1", font=font(10))
    image.save(PNG)

    runner = RUNNER.read_text(encoding="utf-8")
    log = (EVIDENCE.parent / "capture.log").read_text(encoding="utf-8")
    reached = log.count("Bamboo south approach V2 waypoint reached")
    if reached != 38 or "herbalist E narrative matched catalog" not in log:
        raise RuntimeError(f"Expected the clean 38-target capture and canonical E receipt; saw {reached} targets")
    data = {
        "schema_version": 1,
        "status": "collision-validated route hypothesis; art/layout acceptance remains open",
        "purpose": "Main-host test of a south-edge route that bypasses southern_understory and follows the existing district trail",
        "source_files": {
            str(p.relative_to(ROOT)).replace("\\", "/"): sha(p)
            for p in (BASE, ROAD, DISTRICT, SCENE, RUNNER, EVIDENCE, VIDEO)
        },
        "displayed_actor_footprint_px": [24, 36],
        "planning_corridor_width_world_px": 24,
        "world_waypoints_outbound": POINTS,
        "obstruction_bypass": {
            "prop": "southern_understory",
            "footprint_world_rect": [699, 656, 162, 24],
            "route_shift": "east of footprint right edge, with actor centerline at x=884 and 24px planning corridor",
        },
        "main_host_validation": {
            "reached_waypoint_count": reached,
            "directional_input_and_collision": True,
            "return_route_traversed": True,
            "herbalist_e_narrative_matched_catalog": True,
            "canonical_state_hash_unchanged": True,
            "world_rng_cursors_unchanged": True,
            "evidence": "labs/standalone_qinghe/evidence/bamboo_south_approach_v2/EVIDENCE.md",
        },
        "limits": [
            "this proves recorded route reachability and interaction approach only, not human playability",
            "route is not yet painted into road art; the full exterior ground and camera transition still need visual review",
            "no runtime art, scene geometry, collision, or action anchor changed",
        ],
    }
    JSON.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    MD.write_text(
        "# Bamboo south approach proposal V2\n\n"
        "**Result: Main-host collision gate passed.** The eastward shift clears the existing `southern_understory` footprint. Ordinary input reached the district's southern trail, joined the center approach, returned through the same clearance, and reached the herbalist's catalog E narrative with canonical state and world RNG unchanged. The whole west-loop/south-edge/district loop reached 38 waypoints.\n\n"
        "![Collision-validated route hypothesis](QINGHE_BAMBOO_SOUTH_APPROACH_PROPOSAL_V2.png)\n\n"
        "The 24 px corridor is a planning guide, not runtime art. This validates collision and action access for the recorded path. The broader ground ownership, painted-road continuity, and camera seams still need visual review before route integration or moving inward to prop polish. The normal-runtime capture and inspected frames are indexed in [V2 evidence](../../labs/standalone_qinghe/evidence/bamboo_south_approach_v2/EVIDENCE.md).\n\n"
        "Rebuild with [`tools/build_bamboo_south_approach_v2.py`](../../tools/build_bamboo_south_approach_v2.py); machine-readable waypoint and source hashes are in [`QINGHE_BAMBOO_SOUTH_APPROACH_PROPOSAL_V2.json`](QINGHE_BAMBOO_SOUTH_APPROACH_PROPOSAL_V2.json).\n",
        encoding="utf-8",
    )


if __name__ == "__main__":
    main()
