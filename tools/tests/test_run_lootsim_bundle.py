import hashlib
import json
import os
from pathlib import Path
import sys
import tempfile
import threading
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import run_lootsim_bundle as bundle


class BundleTests(unittest.TestCase):
    def setUp(self): self.temp = tempfile.TemporaryDirectory(); self.root = Path(self.temp.name)
    def tearDown(self): self.temp.cleanup()
    def _args(self, ident="one"):
        return ["--godot", sys.executable, "--out-root", str(self.root), "--bundle-id", ident, "--seed", "1", "--runs", "1", "--table", "loot.test"]
    def _receipts(self, path):
        (path / "matrix.json").write_text('{"ok":true}\n', encoding="utf-8")
        (path / "matrix.md").write_text("# ok\n", encoding="utf-8")
    def test_reservation_collision_never_reuses_leaf(self):
        first = bundle._reserve(self.root, "race-a")
        (first / "sentinel").write_text("unchanged", encoding="utf-8")
        with self.assertRaises(bundle.BundleError): bundle._reserve(self.root, "race-a")
        self.assertEqual((first / "sentinel").read_text(encoding="utf-8"), "unchanged")
    def test_concurrent_same_id_has_one_winner(self):
        gate = threading.Barrier(2)
        outcomes = []
        def reserve():
            gate.wait()
            try: bundle._reserve(self.root, "race"); outcomes.append("winner")
            except bundle.BundleError: outcomes.append("collision")
        left, right = threading.Thread(target=reserve), threading.Thread(target=reserve)
        left.start(); right.start(); left.join(); right.join()
        self.assertCountEqual(outcomes, ["winner", "collision"])
        self.assertTrue((self.root / "race").is_dir())
    def test_preexisting_file_is_collision(self):
        leaf = self.root / "taken"; leaf.write_text("sentinel", encoding="utf-8")
        with self.assertRaises(bundle.BundleError): bundle._reserve(self.root, "taken")
        self.assertEqual(leaf.read_text(encoding="utf-8"), "sentinel")
    def test_non_directory_root_and_symlink_root_fail_without_reservation(self):
        file_root = self.root / "not-a-dir"; file_root.write_text("sentinel", encoding="utf-8")
        with self.assertRaises(bundle.BundleError): bundle._validate_root(str(file_root))
        linked = self.root / "linked"
        try: linked.symlink_to(self.root, target_is_directory=True)
        except OSError: self.skipTest("symlinks unavailable on this Windows host")
        with self.assertRaises(bundle.BundleError): bundle._validate_root(str(linked))
    def test_marker_is_last_and_validates_hashes(self):
        leaf = bundle._reserve(self.root, "complete"); self._receipts(leaf)
        args = bundle._parser().parse_args(self._args("complete")); bundle._write_marker(leaf, args)
        doc = bundle.validate_bundle(leaf)
        self.assertTrue(doc["complete"])
        self.assertEqual([x["bytes"] for x in doc["receipts"]], [len((leaf / x).read_bytes()) for x in bundle.RECEIPTS])
    def test_changed_receipt_is_rejected(self):
        leaf = bundle._reserve(self.root, "changed"); self._receipts(leaf)
        args = bundle._parser().parse_args(self._args("changed")); bundle._write_marker(leaf, args)
        (leaf / "matrix.md").write_text("changed", encoding="utf-8")
        with self.assertRaises(bundle.BundleError): bundle.validate_bundle(leaf)
    def test_preexisting_marker_fails_without_overwrite(self):
        leaf = bundle._reserve(self.root, "marked"); self._receipts(leaf)
        marker = leaf / bundle.MARKER; marker.write_text("sentinel", encoding="utf-8")
        args = bundle._parser().parse_args(self._args("marked"))
        with self.assertRaises(FileExistsError): bundle._write_marker(leaf, args)
        self.assertEqual(marker.read_text(encoding="utf-8"), "sentinel")
        self.assertEqual(sorted(item.name for item in leaf.iterdir()), sorted([bundle.MARKER, *bundle.RECEIPTS]))
    def test_fsync_failure_never_publishes_a_consumer_acceptable_marker(self):
        def child(command):
            self._receipts(Path(command[-1])); return type("R", (), {"returncode": 0})()
        with patch.object(bundle.subprocess, "run", side_effect=child), patch.object(bundle.os, "fsync", side_effect=OSError("simulated fsync failure")):
            self.assertEqual(bundle.main(self._args("fsync-fail")), 1)
        leaf = self.root / "fsync-fail"
        self.assertFalse((leaf / bundle.MARKER).exists())
        self.assertEqual(sorted(item.name for item in leaf.iterdir()), list(bundle.RECEIPTS))
        with self.assertRaises(bundle.BundleError): bundle.validate_bundle(leaf)
    def test_post_link_receipt_validation_error_does_not_downgrade_committed_publication(self):
        def child(command):
            self._receipts(Path(command[-1])); return type("R", (), {"returncode": 0})()
        with patch.object(bundle.subprocess, "run", side_effect=child), patch.object(bundle, "validate_bundle", side_effect=bundle.BundleError("simulated transient receipt read error")):
            self.assertEqual(bundle.main(self._args("post-link-read-fail")), 0)
        leaf = self.root / "post-link-read-fail"
        self.assertTrue((leaf / bundle.MARKER).is_file())
        self.assertTrue(bundle.validate_bundle(leaf)["complete"])
    def test_fsync_failure_cleanup_error_never_publishes_marker(self):
        leaf = bundle._reserve(self.root, "cleanup-fail"); self._receipts(leaf)
        args = bundle._parser().parse_args(self._args("cleanup-fail"))
        with patch.object(bundle.os, "fsync", side_effect=OSError("simulated fsync failure")), patch.object(Path, "unlink", side_effect=OSError("simulated cleanup failure")):
            with self.assertRaises(bundle.BundleError): bundle._write_marker(leaf, args)
        self.assertFalse((leaf / bundle.MARKER).exists())
        with self.assertRaises(bundle.BundleError): bundle.validate_bundle(leaf)
    def test_child_failure_leaves_unpublished_bundle(self):
        with patch.object(bundle.subprocess, "run", return_value=type("R", (), {"returncode": 7})()):
            self.assertEqual(bundle.main(self._args("child-fail")), 1)
        self.assertTrue((self.root / "child-fail").is_dir())
        self.assertFalse((self.root / "child-fail" / bundle.MARKER).exists())
    def test_success_has_only_expected_files(self):
        def child(command):
            out = Path(command[-1]); self._receipts(out); return type("R", (), {"returncode": 0})()
        with patch.object(bundle.subprocess, "run", side_effect=child): self.assertEqual(bundle.main(self._args("ok")), 0)
        self.assertEqual(sorted(item.name for item in (self.root / "ok").iterdir()), [bundle.MARKER, *bundle.RECEIPTS])


if __name__ == "__main__": unittest.main()
