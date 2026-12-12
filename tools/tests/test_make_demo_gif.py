#!/usr/bin/env python3
"""Fail-closed teeth for the single-process M6a visual sequence driver."""

import json
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import make_demo_gif as demo  # noqa: E402


def _png(path: Path, width: int = 640, height: int = 360) -> None:
    # The driver intentionally needs only signature + IHDR width/height bytes.
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + b"\x00" * 8 + struct.pack(">II", width, height))


def _summary(**overrides) -> dict:
    value = {
        "capture_count": 30,
        "capture_size": [640, 360],
        "intent_count": 1,
        "intent_side": "liquidate",
        "intent_item_id": "item.consumable.duyao_fen",
        "coin_before": 0,
        "coin_after": 1,
        "owned_before": 1,
        "owned_after": 0,
        "wanted_after": 20,
        "law_heat_after": 500,
        "receipt_crime_instance_id": "crime#000001",
        "rng_cursors_unchanged": True,
        "prerequisite": "canonical_injected_projection_fixture",
        "pre_hash": "pre",
        "post_hash": "post",
        "reload_hash": "post",
    }
    value.update(overrides)
    return value


class TestSequenceValidation(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp(prefix="jianghu-demo-test-"))
        for i in range(30):
            _png(self.tmp / f"f{i:04d}.png")

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def proc(self, *, code=0, summary=None, extra=""):
        value = _summary() if summary is None else summary
        stdout = "M6A_DEMO_SUMMARY=" + json.dumps(value, separators=(",", ":")) + "\n" + extra
        return subprocess.CompletedProcess([], code, stdout, "")

    def test_exact_sequence_passes(self):
        frames, summary = demo.validate_sequence_result(
            self.proc(), self.tmp, 30, (640, 360))
        self.assertEqual(len(frames), 30)
        self.assertEqual(summary["post_hash"], "post")

    def test_nonzero_exit_fails_even_when_frames_exist(self):
        with self.assertRaisesRegex(RuntimeError, "exited 7"):
            demo.validate_sequence_result(self.proc(code=7), self.tmp, 30, (640, 360))

    def test_native_crash_marker_fails_even_with_zero_exit(self):
        with self.assertRaisesRegex(RuntimeError, "signal 11"):
            demo.validate_sequence_result(
                self.proc(extra="worker terminated with signal 11"), self.tmp, 30, (640, 360))

    def test_missing_middle_frame_fails(self):
        (self.tmp / "f0014.png").unlink()
        with self.assertRaisesRegex(RuntimeError, "not exactly"):
            demo.validate_sequence_result(self.proc(), self.tmp, 30, (640, 360))

    def test_wrong_frame_size_fails(self):
        _png(self.tmp / "f0029.png", 1280, 720)
        with self.assertRaisesRegex(RuntimeError, "sizes differ"):
            demo.validate_sequence_result(self.proc(), self.tmp, 30, (640, 360))

    def test_semantic_aftermath_and_reload_hash_are_mandatory(self):
        with self.assertRaisesRegex(RuntimeError, "semantics mismatch"):
            demo.validate_sequence_result(
                self.proc(summary=_summary(coin_after=0)), self.tmp, 30, (640, 360))
        with self.assertRaisesRegex(RuntimeError, "reload"):
            demo.validate_sequence_result(
                self.proc(summary=_summary(reload_hash="drift")), self.tmp, 30, (640, 360))

    def test_sequence_timeout_fails_loudly(self):
        spec = {"runner": "res://probe.gd", "frames": 30, "source_size": (640, 360)}
        with mock.patch.object(demo, "_fresh_generated_dir"), \
                mock.patch.object(demo, "godot_cmd", return_value=["godot"]), \
                mock.patch.object(
                    demo, "run", side_effect=subprocess.TimeoutExpired(["godot"], 30)):
            with self.assertRaisesRegex(RuntimeError, "exceeded 30s timeout"):
                demo.shoot_sequence("m6a_liquidation", spec, self.tmp)

    def test_replay_digest_detects_a_single_changed_frame(self):
        second = self.tmp / "second"
        second.mkdir()
        first_frames = sorted(self.tmp.glob("f*.png"))
        for frame in first_frames:
            shutil.copyfile(frame, second / frame.name)
        second_frames = sorted(second.glob("f*.png"))
        self.assertTrue(demo.verify_sequence_replay(
            first_frames, _summary(), second_frames, _summary()))
        (second / "f0014.png").write_bytes((second / "f0014.png").read_bytes() + b"drift")
        with self.assertRaisesRegex(RuntimeError, "sequence replay drift"):
            demo.verify_sequence_replay(first_frames, _summary(), second_frames, _summary())


if __name__ == "__main__":
    unittest.main()
