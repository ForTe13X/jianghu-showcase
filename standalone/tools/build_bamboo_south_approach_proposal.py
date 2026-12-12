"""Render a macro-only Bamboo district approach proposal over the current map audit."""
from __future__ import annotations

import hashlib
import json
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / "docs/design/QINGHE_BAMBOO_PASS_CURRENT_ROUTE_LAYOUT_V1.png"
ROAD = ROOT / "labs/skeleton_lab/screens/encounter/maps/bamboo_road_detail.png"
DISTRICT = ROOT / "labs/skeleton_lab/assets/encounter_tiles/bamboo_wilderness_688x384.png"
OUT = ROOT / "docs/design"
PNG = OUT / "QINGHE_BAMBOO_SOUTH_APPROACH_PROPOSAL_V1.png"
JSON = OUT / "QINGHE_BAMBOO_SOUTH_APPROACH_PROPOSAL_V1.json"
MD = OUT / "QINGHE_BAMBOO_SOUTH_APPROACH_PROPOSAL_V1.md"

# World-space player foot points: stay south of the painted landmark/log seam,
# then follow the existing trail entering the district from its south edge.
POINTS = [(480, 795), (604, 797), (720, 797), (820, 797), (900, 790),
          (930, 768), (908, 738), (878, 708), (858, 676), (870, 650),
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
    d = ImageDraw.Draw(image, "RGBA")
    pixels = [xy(p) for p in POINTS]
    # 24px full-width corridor corresponds to the current displayed actor width.
    d.line(pixels, fill=(22, 20, 28, 230), width=20, joint="curve")
    d.line(pixels, fill=(249, 117, 197, 245), width=12, joint="curve")
    for idx, p in enumerate(POINTS):
        x, y = xy(p)
        d.ellipse((x - 3, y - 3, x + 3, y + 3), fill=(255, 248, 220, 255),
                  outline=(35, 28, 39, 255), width=1)
    # Callout labels sit in the empty map margin and do not hide the route.
    d.rounded_rectangle((57, 742, 460, 821), radius=9,
                        fill=(22, 28, 27, 240), outline=(249, 117, 197, 255), width=2)
    d.text((72, 754), "SOUTH APPROACH / PROPOSAL V1", fill="#ffe7f4", font=font(15, True))
    d.text((72, 779), "Rejected by collision · southern understory blocks the northwestern bend", fill="#e0d9df", font=font(11))
    d.text((72, 798), "Pink = 24 px actor corridor, from V49 west loop to district trail", fill="#f99ad2", font=font(10))
    image.save(PNG)
    data = {
        "schema_version": 1,
        "status": "rejected after ordinary Main-host collision test; retained as a trial record",
        "purpose": "macro route candidate that approaches the Bamboo district from its south edge and follows the existing painted trail",
        "source_images": {
            str(BASE.relative_to(ROOT)).replace("\\", "/"): sha(BASE),
            str(ROAD.relative_to(ROOT)).replace("\\", "/"): sha(ROAD),
            str(DISTRICT.relative_to(ROOT)).replace("\\", "/"): sha(DISTRICT),
        },
        "displayed_actor_footprint_px": [24, 36],
        "corridor_width_world_px": 24,
        "world_waypoints": POINTS,
        "current_route_relation": {
            "starts_at": "V49 west-loop reached point (480,795); first segment follows reached point (604,797)",
            "district_contact": "district south edge near world (930,768), aligning with the existing master trail's southern endpoint",
            "target": "V49 central approach (978,608)",
        },
        "collision_test": {
            "evidence": "labs/standalone_qinghe/evidence/bamboo_south_approach_v1/EVIDENCE.md",
            "reached_through": ["(480,608)", "(480,800)", "(608,800)", "(820,800)", "(930,768)", "(878,708)"],
            "blocked_at_foot": [870.0038, 687.0667],
            "target_that_stalled": [858, 676],
            "obstruction": "southern_understory footprint x=699..861, y=656..706",
            "state_hash_unchanged": "not reached; test terminated at collision",
            "world_rng_unchanged": "not checked after route; test terminated at collision",
        },
        "validation_needed": [
            "input-driven Main-host traversal with ordinary movement and a moving camera",
            "measured collision clearance for the full actor footprint, not centerline only",
            "review ground ownership and visible continuity across the south edge",
            "confirm no landmark/log obstruction or broken interaction approach",
            "compare unchanged canonical state hash and world RNG cursors",
        ],
        "limits": [
            "the route failed the ordinary movement collision gate and is rejected",
            "the 24 px corridor is a conservative overlay width, not a measured collision sweep",
        ],
    }
    JSON.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    MD.write_text(
        "# Bamboo south approach proposal V1\n\n"
        "**Disposition: rejected by ordinary Main-host collision test.** The candidate takes the existing west-loop route south of the district, contacts the south edge near the brown trail's visible endpoint, then curves along that trail to V49's center approach. It avoids the straight root/log crossings, but the attempted northwestern bend runs into the `southern_understory` footprint. The player stopped at `(870.0038, 687.0667)` before target `(858,676)`.\n\n"
        "![South approach proposal](QINGHE_BAMBOO_SOUTH_APPROACH_PROPOSAL_V1.png)\n\n"
        "Pink marks the attempted 24 px actor corridor over the current road and district audit. The failed 12.6-second route recording and collision frame are retained in [V1 evidence](../../labs/standalone_qinghe/evidence/bamboo_south_approach_v1/EVIDENCE.md). The frame points to a concrete clearance issue; test an east-side bypass before changing any prop or collision.\n\n"
        "Source image hashes, world-space waypoints, and the validation gate are in [`QINGHE_BAMBOO_SOUTH_APPROACH_PROPOSAL_V1.json`](QINGHE_BAMBOO_SOUTH_APPROACH_PROPOSAL_V1.json). The generator is [`tools/build_bamboo_south_approach_proposal.py`](../../tools/build_bamboo_south_approach_proposal.py).\n",
        encoding="utf-8",
    )


if __name__ == "__main__":
    main()
