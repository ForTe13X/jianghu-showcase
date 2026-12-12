"""Copy the five exact V2 native cameras onto the V3 road-only scene."""

from pathlib import Path


HERE = Path(__file__).resolve().parent
OLD = HERE.parent / "escort_roof_mask_v2"


def main() -> None:
    for view in ("full", "north", "gate", "west", "east"):
        source = OLD / f"capture_escort_whole_v2_{view}.tscn"
        content = source.read_text(encoding="utf-8")
        content = content.replace(
            "res://docs/design/art_trials/escort_roof_mask_v2/escort_region_whole_candidate_v2.tscn",
            "res://docs/design/art_trials/escort_roof_mask_v3/escort_region_whole_candidate_v3_road.tscn",
        )
        content = content.replace("CaptureEscortWholeV2", "CaptureEscortV3Road")
        assert "escort_roof_mask_v2" not in content
        target = HERE / f"capture_escort_v3_road_{view}.tscn"
        target.write_text(content, encoding="utf-8")
        print(target.name)


if __name__ == "__main__":
    main()
