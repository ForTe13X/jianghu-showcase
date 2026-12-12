"""Make V2-specific native capture/audit drivers from the frozen V1 probes."""

from pathlib import Path

HERE = Path(__file__).resolve().parent


def copy(source: str, target: str, swaps: list[tuple[str, str]]) -> None:
    content = (HERE / source).read_text(encoding="utf-8")
    for old, new in swaps:
        if old not in content:
            raise ValueError(f"Missing source marker {old!r} in {source}")
        content = content.replace(old, new)
    (HERE / target).write_text(content, encoding="utf-8")


copy("capture_v89_ecology_v1.gd", "capture_v89_ecology_v2.gd", [
    ("bamboo_pass_v89_ecology_v1.tscn", "bamboo_pass_v89_ecology_v2.tscn"),
    ("BambooV89EcologyV1", "BambooV89EcologyV2"),
    ('ROOT + "ecology_"', 'ROOT + "ecology_v2_"'),
    ("V89 ECOLOGY", "V89 V2 ECOLOGY"),
])
copy("capture_v89_ecology_v1.tscn", "capture_v89_ecology_v2.tscn", [
    ("capture_v89_ecology_v1.gd", "capture_v89_ecology_v2.gd"),
    ("CaptureV89EcologyV1", "CaptureV89EcologyV2"),
])
copy("capture_new_blocker_audit_v89.gd", "capture_new_blocker_audit_v89_v2.gd", [
    ("bamboo_pass_v89_ecology_v1.tscn", "bamboo_pass_v89_ecology_v2.tscn"),
    ("BambooV89EcologyV1", "BambooV89EcologyV2"),
    ("new_blocker_audit_v89.json", "new_blocker_audit_v89_v2.json"),
    ("V89 exact-scene", "V89 V2 exact-scene"),
])
copy("capture_new_blocker_audit_v89.tscn", "capture_new_blocker_audit_v89_v2.tscn", [
    ("capture_new_blocker_audit_v89.gd", "capture_new_blocker_audit_v89_v2.gd"),
    ("CaptureNewBlockerAuditV89", "CaptureNewBlockerAuditV89V2"),
])
print("V89 V2 native capture and blocker-audit drivers prepared")
