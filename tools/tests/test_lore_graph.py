import json
import tempfile
import unittest
from pathlib import Path

from tools.lore_graph import validate_foundation


class LoreFoundationValidatorTests(unittest.TestCase):
    def write_workspace(self, root: Path, sources=None, claims=None) -> None:
        data = root / "lore" / "data"
        data.mkdir(parents=True, exist_ok=True)
        if sources is not None:
            (data / "sources.json").write_text(json.dumps(sources), encoding="utf-8")
        if claims is not None:
            (data / "claims.json").write_text(json.dumps(claims), encoding="utf-8")

    def valid_source(self):
        return {
            "id": "source.in_world.test_record",
            "record_class": "in_world_primary",
            "authority": "proposal",
            "human_validation": "not_run",
            "provenance": {"locator": "workspace:test_record", "license": "internal"},
        }

    def valid_claim(self):
        return {
            "id": "claim.event.test_record.affected",
            "subject": "lore.event.test_record",
            "predicate": "affected",
            "object": "lore.community.test_households",
            "authority": "proposal",
            "status": "contested",
            "human_validation": "not_run",
            "source_refs": ["source.in_world.test_record"],
        }

    def test_empty_workspace_is_green(self):
        with tempfile.TemporaryDirectory() as tmp:
            report = validate_foundation(Path(tmp))
        self.assertEqual(report["sources"], 0)
        self.assertEqual(report["claims"], 0)
        self.assertEqual(report["errors"], [])
        self.assertFalse(report["canon_promotion"])

    def test_minimal_workspace_is_green(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            self.write_workspace(root, [self.valid_source()], [self.valid_claim()])
            report = validate_foundation(root)
        self.assertEqual(report["errors"], [])

    def test_missing_provenance_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            source = self.valid_source()
            source["provenance"] = {"locator": "", "license": ""}
            root = Path(tmp)
            self.write_workspace(root, [source])
            report = validate_foundation(root)
        self.assertTrue(any(error.startswith("E_PROVENANCE") for error in report["errors"]))

    def test_unknown_source_ref_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            claim = self.valid_claim()
            claim["source_refs"] = ["source.in_world.missing"]
            root = Path(tmp)
            self.write_workspace(root, [self.valid_source()], [claim])
            report = validate_foundation(root)
        self.assertTrue(any(error.startswith("E_SOURCE_CLOSURE") for error in report["errors"]))

    def test_forbidden_authority_and_human_pass_fail_closed(self):
        with tempfile.TemporaryDirectory() as tmp:
            source = self.valid_source()
            source["authority"] = "canon"
            source["human_validation"] = "passed"
            root = Path(tmp)
            self.write_workspace(root, [source])
            report = validate_foundation(root)
        self.assertTrue(any(error.startswith("E_FOUNDATION_AUTHORITY") for error in report["errors"]))
        self.assertTrue(any(error.startswith("E_MACHINE_HUMAN_PASS") for error in report["errors"]))

    def test_duplicate_and_invalid_ids_fail(self):
        with tempfile.TemporaryDirectory() as tmp:
            source = self.valid_source()
            source["id"] = "bad"
            duplicate = self.valid_source()
            duplicate["id"] = "bad"
            root = Path(tmp)
            self.write_workspace(root, [source, duplicate])
            report = validate_foundation(root)
        self.assertTrue(any(error.startswith("E_ID") for error in report["errors"]))
        self.assertTrue(any(error.startswith("E_DUPLICATE_ID") for error in report["errors"]))

    def test_missing_claim_object_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            claim = self.valid_claim()
            del claim["object"]
            root = Path(tmp)
            self.write_workspace(root, [self.valid_source()], [claim])
            report = validate_foundation(root)
        self.assertTrue(any(error.startswith("E_CLAIM_SHAPE") for error in report["errors"]))

    def test_unknown_top_level_and_nested_keys_fail(self):
        with tempfile.TemporaryDirectory() as tmp:
            source = self.valid_source()
            source["unexpected"] = True
            source["provenance"]["unexpected_nested"] = "nope"
            claim = self.valid_claim()
            claim["unexpected_claim_key"] = "nope"
            root = Path(tmp)
            self.write_workspace(root, [source], [claim])
            report = validate_foundation(root)
        unknowns = [error for error in report["errors"] if error.startswith("E_UNKNOWN_KEY")]
        self.assertEqual(len(unknowns), 3)

    def test_empty_optional_provenance_strings_fail(self):
        with tempfile.TemporaryDirectory() as tmp:
            source = self.valid_source()
            source["provenance"]["accessed_at"] = ""
            source["provenance"]["scope"] = "   "
            root = Path(tmp)
            self.write_workspace(root, [source])
            report = validate_foundation(root)
        string_errors = [error for error in report["errors"] if error.startswith("E_STRING")]
        self.assertEqual(len(string_errors), 2)

    def test_empty_claim_source_refs_fail(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            self.write_workspace(root, [self.valid_source()], [{**self.valid_claim(), "source_refs": []}])
            report = validate_foundation(root)
        self.assertTrue(any(error.startswith("E_SOURCE_REFS") for error in report["errors"]))

    def test_committed_schemas_enforce_foundation_boundaries(self):
        schema_root = Path(__file__).parents[2] / "lore" / "schema"
        source = json.loads((schema_root / "source_record.schema.json").read_text(encoding="utf-8"))
        claim = json.loads((schema_root / "claim_record.schema.json").read_text(encoding="utf-8"))
        for schema in (source, claim):
            self.assertEqual(schema["properties"]["authority"]["enum"], ["author", "proposal"])
            self.assertNotIn("passed", schema["properties"]["human_validation"]["enum"])
            self.assertNotIn("canon", schema["properties"]["authority"]["enum"])
            self.assertNotIn("player", schema["properties"]["authority"]["enum"])
            self.assertNotIn("runtime", schema["properties"]["authority"]["enum"])
        refs = claim["properties"]["source_refs"]
        self.assertEqual(refs["minItems"], 1)
        self.assertTrue(refs["uniqueItems"])

    def test_error_order_is_deterministic(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = self.valid_source()
            source["id"] = "bad"
            self.write_workspace(root, [source], [self.valid_claim()])
            first = validate_foundation(root)
            second = validate_foundation(root)
        self.assertEqual(first, second)


if __name__ == "__main__":
    unittest.main()
