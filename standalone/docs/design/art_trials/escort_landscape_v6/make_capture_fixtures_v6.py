"""Reuse aligned V3 composite cameras for the bounded V6 road geometry trial."""

from pathlib import Path

HERE = Path(__file__).resolve().parent
OLD = HERE.parent / "escort_roof_mask_v3"


def main() -> None:
    for view in ("full", "gate", "west", "east"):
        source = OLD / f"capture_escort_v3_composite_{view}.tscn"
        content = source.read_text(encoding="utf-8")
        content = content.replace(
            "res://docs/design/art_trials/escort_roof_mask_v3/escort_region_whole_candidate_v3_composite.tscn",
            "res://docs/design/art_trials/escort_landscape_v6/escort_region_whole_candidate_v6_road_mesh.tscn",
        ).replace("CaptureEscortV3Composite", "CaptureEscortV6RoadMesh")
        assert "escort_region_whole_candidate_v6_road_mesh.tscn" in content
        target = HERE / f"capture_escort_v6_road_mesh_{view}.tscn"
        target.write_text(content, encoding="utf-8")
        print(target.name)


if __name__ == "__main__":
    main()
