"""Detached synthetic checks; no asset producer, renderer or provider executes."""
from pathlib import Path
import contextlib
import copy
import hashlib
import io
import json
import os
import tempfile
import unittest

from tools.asset_prep import asset_manifest as gate

HERE = Path(__file__).resolve().parent


class ManifestTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="jianghu_manifest_", dir=os.environ.get("JIANGHU_ASSET_TEST_TMP"))
        self.root = Path(self.temp.name).resolve()
        folder = self.root / "synthetic"
        folder.mkdir()
        def file_pin(name, data):
            target = folder / name
            target.write_bytes(data)
            return {"path": "synthetic/" + name, "sha256": hashlib.sha256(data).hexdigest(), "bytes": len(data)}
        primary = {
            "input": file_pin("input.json", b'{"synthetic_source":true}'),
            "producer": file_pin("producer.py", b'raise RuntimeError("must never execute")'),
            "config": file_pin("config.json", b'{"synthetic_config":true}'),
        }
        def review(name, subjects):
            return {"status": "reviewed_explicit_permission", "basis": "owner_authorship",
                    "subjects": subjects, "evidence": file_pin(name, b"Synthetic test only; no real permission granted."),
                    "reviewed_by": "SYNTHETIC_TEST_NOT_REAL_AUTHORITY", "note": "Fixture only",
                    "commercial_operation": True, "commercial_derivatives": True}
        self.path = folder / "manifest.json"
        self.doc = {"schema_version": 1, "stage": "procedural_asset_stage1", "asset_id": "synthetic_fixture_only",
                    "phase": "planned", "input_role": "authored_source", **primary,
                    "outputs": [], "model_components": [],
                    "input_terms": review("input_review.txt", [primary["input"]["sha256"]]),
                    "code_terms": review("code_review.txt", [primary["producer"]["sha256"], primary["config"]["sha256"]])}

    def tearDown(self):
        self.temp.cleanup()

    def write_manifest(self):
        self.path.write_text(json.dumps(self.doc, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        return hashlib.sha256(self.path.read_bytes()).hexdigest()

    def check(self):
        return gate.validate_manifest(self.path, self.write_manifest(), self.root)

    def rejected(self, message):
        with self.assertRaisesRegex(gate.ManifestError, message):
            self.check()

    def test_planned_is_not_render_or_commercial_admission(self):
        result = self.check()
        self.assertEqual(result["phase"], "planned")
        self.assertEqual(result["outputs_checked"], 0)
        self.assertEqual(result["status"], "PASS_OFFLINE_MANIFEST_GATES_ONLY")
        self.assertIn("not legal clearance", result["limits"][0])

    def test_closed_requires_real_exact_output_and_does_not_execute_producer(self):
        output = self.root / "synthetic/plan.json"
        output.write_text('{"fixture_output_only":true}', encoding="utf-8")
        self.doc["phase"] = "closed"
        self.doc["outputs"] = [{"path": "synthetic/plan.json", "sha256": hashlib.sha256(output.read_bytes()).hexdigest(), "bytes": output.stat().st_size}]
        self.assertEqual(self.check()["outputs_checked"], 1)
        output.write_bytes(b"changed")
        self.rejected("file hash/byte mismatch")

    def test_each_declared_rights_scope_must_be_explicit(self):
        template = copy.deepcopy(self.doc)
        for key in ("input_terms", "code_terms"):
            for status in ("unknown", "rejected", "MIT"):
                self.doc = copy.deepcopy(template)
                self.doc[key]["status"] = status
                self.rejected("unknown/rejected rights")
            self.doc = copy.deepcopy(template)
            self.doc[key]["commercial_derivatives"] = False
            self.rejected("both commercial")

    def test_wrapper_permission_cannot_substitute_for_input_permission(self):
        self.doc["input_terms"]["subjects"] = self.doc["code_terms"]["subjects"]
        self.rejected("own component hashes")

    def test_model_inventory_is_rejected_even_with_mit_claim(self):
        self.doc["model_components"] = [{"name": "inherited_decoder", "SPDX": "MIT"}]
        self.rejected("rejects every model")

    def test_rights_evidence_is_a_real_pinned_file(self):
        evidence = self.root / self.doc["input_terms"]["evidence"]["path"]
        evidence.write_bytes(b"different declaration")
        self.rejected("file hash/byte mismatch")

    def test_unknown_fields_and_missing_terms_fail(self):
        self.doc["SPDX"] = "MIT"
        self.rejected("expected exactly")
        del self.doc["SPDX"]
        del self.doc["code_terms"]
        self.rejected("expected exactly")

    def test_reference_role_is_not_accepted_as_stage_input(self):
        self.doc["input_role"] = "concept_reference"
        self.rejected("authored_source")

    def test_path_escape_and_alias_are_rejected(self):
        for value in ("../outside.json", "/outside.json", "fixture/../fixture/input.json", "C:/outside.json"):
            self.doc["input"]["path"] = value
            self.rejected("root-relative")

    def test_primary_outputs_cannot_alias_inputs(self):
        self.doc["phase"] = "closed"
        self.doc["outputs"] = [self.doc["input"]]
        self.rejected("distinct paths")

    def test_manifest_pin_duplicate_json_and_boolean_count_fail(self):
        pin = self.write_manifest()
        with self.assertRaisesRegex(gate.ManifestError, "manifest SHA256 mismatch"):
            gate.validate_manifest(self.path, "0" * 64, self.root)
        self.path.write_text('{"schema_version":1,"schema_version":1}', encoding="utf-8")
        with self.assertRaisesRegex(gate.ManifestError, "duplicate key"):
            gate.validate_manifest(self.path, hashlib.sha256(self.path.read_bytes()).hexdigest(), self.root)
        self.doc["config"]["bytes"] = True
        self.rejected("invalid byte count")

    def test_nonfinite_config_is_not_valid_json(self):
        config = self.root / self.doc["config"]["path"]
        config.write_bytes(b'{"fov":NaN}')
        self.doc["config"]["sha256"] = hashlib.sha256(config.read_bytes()).hexdigest()
        self.doc["config"]["bytes"] = config.stat().st_size
        self.rejected("nonfinite JSON")

    def test_report_is_fresh_and_never_overwrites_inputs(self):
        pin = self.write_manifest()
        report = self.root / "report.json"
        argv = ["--manifest", str(self.path), "--manifest-sha256", pin, "--root", str(self.root), "--report", str(report)]
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(gate.main(argv), 0)
            first = report.read_bytes()
            self.assertEqual(gate.main(argv), 2)
        self.assertEqual(report.read_bytes(), first)
        self.assertEqual(hashlib.sha256(self.path.read_bytes()).hexdigest(), pin)


if __name__ == "__main__":
    unittest.main()
