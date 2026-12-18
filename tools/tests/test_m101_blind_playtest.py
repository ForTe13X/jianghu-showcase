#!/usr/bin/env python3
"""
M101 — Stdlib Unit & Anti-Tautology Negative-Control Test Suite for:
  - `docs/BLIND_PLAYTEST_PROTOCOL.md`
  - `tools/blind_playtest_harness.py`

All temporary scratch artifacts are strictly created under
`E:\\tmp\\jianghu\\m101_blind_playtest_test_scratch` (zero writes to C: or D:).
"""

from __future__ import annotations

import copy
import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parent.parent.parent
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from tools import blind_playtest_harness as bph  # noqa: E402
from tools import record_human_playtest as rhp  # noqa: E402

E_TEST_SCRATCH = Path(r"E:\tmp\jianghu\m101_blind_playtest_test_scratch")
HARNESS_SCRIPT = REPO_ROOT / "tools" / "blind_playtest_harness.py"
RECORDER_SCRIPT = REPO_ROOT / "tools" / "record_human_playtest.py"
PROTOCOL_DOC = REPO_ROOT / "docs" / "BLIND_PLAYTEST_PROTOCOL.md"


def _make_valid_client_telemetry(
    *,
    headless: bool = False,
    duration_sec: int = 1200,
    frame_count: int = 72000,
    frame_time_p50_us: int = 16667,
    frame_time_p95_us: int = 22400,
    default_locale: str = "zh",
    regions_visited: list[int] | None = None,
    view_modes_used: list[str] | None = None,
    options_opened_count: int = 2,
    world_map_opened_count: int = 3,
    combat_encounters: int = 2,
    friction_markers: list[dict[str, Any]] | None = None,
) -> dict[str, Any]:
    """Build a valid `client_telemetry_v1` fixture matching `playtest_recorder.rs` contract."""
    return {
        "schema_version": 1,
        "format": "client_telemetry_v1",
        "participant_kind": "synthetic_harness_dryrun",
        "headless": headless,
        "build_commit": "abcefc96",
        "duration_sec": duration_sec,
        "frame_count": frame_count,
        "frame_time_p50_us": frame_time_p50_us,
        "frame_time_p95_us": frame_time_p95_us,
        "default_locale": default_locale,
        "regions_visited": regions_visited if regions_visited is not None else [1, 6, 14, 25],
        "view_modes_used": view_modes_used if view_modes_used is not None else ["iso_play", "archviz_dev"],
        "options_opened_count": options_opened_count,
        "world_map_opened_count": world_map_opened_count,
        "combat_encounters": combat_encounters,
        "friction_markers": (
            friction_markers
            if friction_markers is not None
            else [
                {
                    "timestamp_sec": 420,
                    "reason": "camera_controls",
                    "region_id": 1,
                    "view_mode": "archviz_dev",
                }
            ]
        ),
    }


def _make_valid_human_answers(
    *,
    session_id: str = "playtest_2026_12_21_ext_vol_01",
    tester_id: str = "ext_volunteer_011",
    facilitator_id: str = "facilitator_02",
    blind_unassisted: Any = True,
    first_exposure: Any = True,
    sus_answers_1_5: list[int] | None = None,
) -> dict[str, Any]:
    """Build a valid post-session volunteer answers payload for `record_human_playtest.py`."""
    return {
        "session_id": session_id,
        "participant_kind": "independent_human",
        "tester_id": tester_id,
        "facilitator_id": facilitator_id,
        "blind_unassisted": blind_unassisted,
        "first_exposure": first_exposure,
        "sus_answers_1_5": sus_answers_1_5 if sus_answers_1_5 is not None else [4, 2, 5, 2, 4, 2, 4, 2, 4, 2],
        "friction_notes": [
            {
                "timestamp_sec": 420,
                "region_id": 1,
                "view_mode": "archviz_dev",
                "severity": "P2",
                "category": "camera_controls",
                "summary": "Brief hesitation discovering PageUp/PageDown in 建筑检视 [F10].",
                "recovered_unassisted": True,
            }
        ],
        "notes": "Volunteer completed Chinese default UI walkthrough across 等距实战 [F10], 建筑检视 [F10], 选项 [O], and 舆图大观 [M].",
    }


def _make_valid_human_session(
    *,
    session_id: str = "playtest_2026_12_20_volunteer_001",
    tester_id: str = "ext_volunteer_001",
    facilitator_id: str = "facilitator_01",
    sus_answers: list[int] | None = None,
    friction_events: list[dict[str, Any]] | None = None,
    duration_sec: int = 2700,
    regions_visited: list[dict[str, Any]] | None = None,
) -> dict[str, Any]:
    """Build a canonical, valid `independent_human` session fixture."""
    answers = sus_answers if sus_answers is not None else [4, 2, 4, 2, 4, 2, 4, 2, 4, 2]
    sus_score = bph.compute_sus_from_answers(answers)
    regions = (
        regions_visited
        if regions_visited is not None
        else [
            {"region_id": 1, "timestamp_sec": 0, "dwell_sec": 780},
            {"region_id": 6, "timestamp_sec": 810, "dwell_sec": 300},
            {"region_id": 14, "timestamp_sec": 1140, "dwell_sec": 240},
            {"region_id": 25, "timestamp_sec": 1410, "dwell_sec": 270},
        ]
    )
    events = (
        friction_events
        if friction_events is not None
        else [
            {
                "event_id": "fr_001",
                "timestamp_sec": 620,
                "region_id": 1,
                "view_mode": "archviz_dev",
                "severity": "P2",
                "category": "camera_controls",
                "summary": "Brief hesitation discovering PageUp/PageDown elevation before self-recovery.",
                "recovered_unassisted": True,
            }
        ]
    )
    return {
        "schema_version": 1,
        "session_id": session_id,
        "participant_kind": "independent_human",
        "tester_id": tester_id,
        "facilitator_id": facilitator_id,
        "blind_unassisted": True,
        "first_exposure": True,
        "build_commit": "abcefc96",
        "duration_sec": duration_sec,
        "recording_sha256": "a" * 64,
        "regions_visited": regions,
        "view_modes_tested": [
            "play_isometric",
            "archviz_dev",
            "world_map_atlas",
        ],
        "tasks_completed": [
            {
                "task_id": "task_iso_onboarding_walk",
                "phase": "onboarding_iso_cutaway",
                "timestamp_sec": 180,
                "completed": True,
                "unassisted": True,
            },
            {
                "task_id": "task_iso_cutaway_interior",
                "phase": "onboarding_iso_cutaway",
                "timestamp_sec": 390,
                "completed": True,
                "unassisted": True,
            },
            {
                "task_id": "task_f10_archviz_toggle",
                "phase": "archviz_dev_camera",
                "timestamp_sec": 510,
                "completed": True,
                "unassisted": True,
            },
            {
                "task_id": "task_archviz_camera_controls",
                "phase": "archviz_dev_camera",
                "timestamp_sec": 720,
                "completed": True,
                "unassisted": True,
            },
            {
                "task_id": "task_atlas_core_travel",
                "phase": "world_atlas_navigation",
                "timestamp_sec": 900,
                "completed": True,
                "unassisted": True,
            },
            {
                "task_id": "task_atlas_outer_travel",
                "phase": "world_atlas_navigation",
                "timestamp_sec": 1260,
                "completed": True,
                "unassisted": True,
            },
            {
                "task_id": "task_combat_deck_cycle",
                "phase": "combat_boss_readability",
                "timestamp_sec": 1680,
                "completed": True,
                "unassisted": True,
            },
            {
                "task_id": "task_boss_encounter_readability",
                "phase": "combat_boss_readability",
                "timestamp_sec": 1920,
                "completed": True,
                "unassisted": True,
            },
            {
                "task_id": "task_culinary_loop",
                "phase": "culinary_bounty_economy",
                "timestamp_sec": 2190,
                "completed": True,
                "unassisted": True,
            },
            {
                "task_id": "task_bounty_economy_loop",
                "phase": "culinary_bounty_economy",
                "timestamp_sec": 2400,
                "completed": True,
                "unassisted": True,
            },
            {
                "task_id": "task_debrief_sus_complete",
                "phase": "debrief_sus_triage",
                "timestamp_sec": 2680,
                "completed": True,
                "unassisted": True,
            },
        ],
        "friction_events": events,
        "sus_answers_1_5": answers,
        "sus_score_0_100": sus_score,
        "notes": "Independent blind volunteer explored core and outer Song regions unassisted.",
    }


class TestM101BlindPlaytestHarness(unittest.TestCase):
    """Positive validation, deterministic aggregation, CLI checks, and 3 mandatory anti-tautology controls."""

    def setUp(self) -> None:
        E_TEST_SCRATCH.mkdir(parents=True, exist_ok=True)
        self.tmpdir = Path(tempfile.mkdtemp(prefix="case_", dir=str(E_TEST_SCRATCH)))

    def tearDown(self) -> None:
        shutil.rmtree(self.tmpdir, ignore_errors=True)

    # ------------------------------------------------------------------
    # 1. Positive Schema Validation & Protocol Anchor Checks
    # ------------------------------------------------------------------

    def test_protocol_doc_exists_and_contains_required_sections(self) -> None:
        self.assertTrue(PROTOCOL_DOC.is_file(), f"Missing protocol doc: {PROTOCOL_DOC}")
        text = PROTOCOL_DOC.read_text(encoding="utf-8")
        for needle in (
            "independent_human",
            "synthetic_harness_dryrun",
            "[F10]",
            "[M]",
            "P0 Blocker",
            "P1 Major",
            "P2 Friction",
            "sus_score_0_100",
            "blind_unassisted",
            "first_exposure",
            "Qinghe Town",
            "Zigong Salt Well",
        ):
            self.assertIn(needle, text, f"Protocol doc missing required anchor: {needle}")

    def test_song_region_catalog_matches_31_regions_13_core_18_outer(self) -> None:
        self.assertEqual(len(bph.SONG_REGIONS), 31)
        self.assertEqual(sorted(bph.SONG_REGIONS.keys()), list(range(1, 32)))
        core = [rid for rid, info in bph.SONG_REGIONS.items() if info[3] == "core"]
        outer = [rid for rid, info in bph.SONG_REGIONS.items() if info[3] == "outer_macro"]
        self.assertEqual(core, list(range(1, 14)))
        self.assertEqual(outer, list(range(14, 32)))

    def test_positive_independent_human_session_validation_and_cli(self) -> None:
        session = _make_valid_human_session(tester_id="blind_tester_03")
        res = bph.validate_session_dict(session, source="<valid_human>")
        self.assertTrue(res.ok, f"Expected valid human session to pass, got errors: {res.errors}")
        self.assertIsNotNone(res.score)
        assert res.score is not None
        self.assertTrue(res.score.counts_toward_human_gate)
        self.assertEqual(res.score.participant_kind, "independent_human")
        self.assertEqual(res.score.sus_score_0_100, 75.0)
        self.assertEqual(res.score.tasks_completed_count, 11)
        self.assertEqual(res.score.p0_count, 0)
        self.assertEqual(res.score.p1_count, 0)
        self.assertEqual(res.score.p2_count, 1)
        self.assertEqual(res.score.friction_penalty, 3)
        # 0.50*75 + 0.30*100 + 0.20*100 - 3 = 37.5 + 30 + 20 - 3 = 84.5
        self.assertEqual(res.score.ergonomics_score_0_100, 84.5)

        # Verify CLI --validate-session exits 0
        sess_path = self.tmpdir / "valid_human.json"
        sess_path.write_text(json.dumps(session, indent=2), encoding="utf-8")
        proc = subprocess.run(
            [sys.executable, str(HARNESS_SCRIPT), "--validate-session", str(sess_path)],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertIn("PASS", proc.stdout)
        self.assertIn("counts_toward_human_gate=True", proc.stdout)

    # ------------------------------------------------------------------
    # 2. Deterministic SUS & Friction Cohort Aggregation
    # ------------------------------------------------------------------

    def test_deterministic_sus_formula_and_parity_guard(self) -> None:
        self.assertEqual(bph.compute_sus_from_answers([3] * 10), 50.0)
        self.assertEqual(bph.compute_sus_from_answers([5, 1, 5, 1, 5, 1, 5, 1, 5, 1]), 100.0)
        self.assertEqual(bph.compute_sus_from_answers([1, 5, 1, 5, 1, 5, 1, 5, 1, 5]), 0.0)
        self.assertEqual(bph.compute_sus_from_answers([4, 2, 4, 2, 4, 2, 4, 2, 4, 2]), 75.0)

        # Inconsistent sus_score_0_100 vs sus_answers_1_5 must FAIL validation
        tampered = _make_valid_human_session(sus_answers=[3] * 10)
        tampered["sus_score_0_100"] = 95.0
        res = bph.validate_session_dict(tampered, source="<sus_mismatch>")
        self.assertFalse(res.ok)
        self.assertTrue(any("SUS Parity" in e for e in res.errors))

    def test_deterministic_cohort_aggregation_and_release_gate_logic(self) -> None:
        # 3 clean independent human volunteers -> human gate PASS
        s1 = _make_valid_human_session(
            session_id="human_s01",
            tester_id="ext_volunteer_001",
            sus_answers=[4, 2, 4, 2, 4, 2, 4, 2, 4, 2],  # 75.0
            friction_events=[],
        )
        s2 = _make_valid_human_session(
            session_id="human_s02",
            tester_id="ext_volunteer_002",
            sus_answers=[5, 2, 4, 2, 5, 2, 4, 2, 4, 2],  # 80.0
            friction_events=[],
        )
        s3 = _make_valid_human_session(
            session_id="human_s03",
            tester_id="ext_volunteer_003",
            sus_answers=[4, 2, 5, 1, 4, 2, 5, 1, 4, 2],  # 85.0
            friction_events=[],
        )
        syn = bph.build_synthetic_dryrun_session("abcefc96")

        vals = [bph.validate_session_dict(x) for x in (s3, syn, s1, s2)]
        vals_reordered = [bph.validate_session_dict(x) for x in (s1, s2, s3, syn)]

        agg_a = bph.aggregate_sessions(vals, build_commit="abcefc96")
        agg_b = bph.aggregate_sessions(vals_reordered, build_commit="abcefc96")

        self.assertEqual(agg_a.audit_state_hash_hex, agg_b.audit_state_hash_hex)
        self.assertEqual(agg_a.independent_human_sessions, 3)
        self.assertEqual(agg_a.synthetic_dryruns_verified, 1)
        self.assertEqual(agg_a.human_sus_mean, 80.0)
        self.assertEqual(agg_a.human_sus_median, 80.0)
        self.assertEqual(agg_a.human_sus_worst, 75.0)
        self.assertEqual(agg_a.human_gate_status, "PASS")

        # Adding a P0 blocker to 1 human session MUST immediately switch human_gate_status to BLOCKED
        s3_p0 = copy.deepcopy(s3)
        s3_p0["friction_events"] = [
            {
                "event_id": "fr_p0_01",
                "timestamp_sec": 1200,
                "region_id": 14,
                "view_mode": "world_map_atlas",
                "severity": "P0",
                "category": "region_streaming",
                "summary": "Player fell through pier collision after fast-travel.",
                "recovered_unassisted": False,
            }
        ]
        agg_p0 = bph.aggregate_sessions(
            [bph.validate_session_dict(x) for x in (s1, s2, s3_p0, syn)],
            build_commit="abcefc96",
        )
        self.assertEqual(agg_p0.human_p0_total, 1)
        self.assertEqual(agg_p0.human_gate_status, "BLOCKED")

        # Repeated P1 hotspot across >= 2 distinct human testers MUST also switch gate to BLOCKED
        p1_ev = {
            "event_id": "fr_p1_01",
            "timestamp_sec": 1700,
            "region_id": 6,
            "view_mode": "play_isometric",
            "severity": "P1",
            "category": "boss_readability",
            "summary": "Boss unblockable red flash occluded by pillar.",
            "recovered_unassisted": True,
        }
        s1_p1 = copy.deepcopy(s1)
        s1_p1["friction_events"] = [copy.deepcopy(p1_ev)]
        s2_p1 = copy.deepcopy(s2)
        s2_p1["friction_events"] = [copy.deepcopy(p1_ev)]
        agg_p1 = bph.aggregate_sessions(
            [bph.validate_session_dict(x) for x in (s1_p1, s2_p1, s3, syn)],
            build_commit="abcefc96",
        )
        self.assertEqual(agg_p1.human_repeated_p1_hotspots, [("boss_readability", 6, 2)])
        self.assertEqual(agg_p1.human_gate_status, "BLOCKED")

    def test_render_audit_markdown_truthful_for_low_sus_human_cohort(self) -> None:
        # 3 independent human sessions with low SUS (< 68.0) and low ergonomics (< 75.0)
        low_sessions = [
            _make_valid_human_session(
                session_id=f"human_low_{i:02d}",
                tester_id=f"ext_volunteer_low_{i:02d}",
                sus_answers=[3, 3, 3, 3, 3, 3, 3, 3, 3, 3],  # SUS = 50.0 (< 68.0)
                friction_events=[
                    {
                        "event_id": f"fr_low_{i:02d}",
                        "timestamp_sec": 700,
                        "region_id": i,  # distinct regions so no repeated hotspot masks SUS check
                        "view_mode": "archviz_dev",
                        "severity": "P1",
                        "category": "camera_controls",
                        "summary": "ArchViz pitch recovery confusion.",
                        "recovered_unassisted": True,
                    }
                ],
            )
            for i in (1, 2, 3)
        ]
        syn = bph.build_synthetic_dryrun_session("abcefc96")
        vals = [bph.validate_session_dict(x) for x in (*low_sessions, syn)]
        ncs = bph.run_anti_spoofing_self_checks("abcefc96")
        agg = bph.aggregate_sessions(vals, build_commit="abcefc96", negative_controls=ncs)

        self.assertEqual(agg.independent_human_sessions, 3)
        self.assertEqual(agg.human_sus_mean, 50.0)
        self.assertEqual(agg.human_sus_worst, 50.0)
        self.assertLess(agg.human_ergonomics_mean or 100.0, bph.MIN_MEAN_ERGONOMICS_SCORE)
        self.assertEqual(agg.human_gate_status, "BLOCKED")

        md = bph.render_audit_markdown(agg)
        self.assertNotIn("zero external blind human volunteers", md)
        self.assertIn("`independent_human_sessions` is **`3`**", md)
        self.assertIn("Human Cohort SUS Mean / Median (真人 SUS 均值/中位数) | `50.00` / `50.00` | `>= 68.0` | **`BLOCKED`**", md)
        self.assertIn("Human Cohort Tail-Risk Worst SUS (最弱场次 SUS 尾险) | `50.00` | `>= 68.0` | **`BLOCKED`**", md)
        self.assertIn(
            f"Human Ergonomics Composite Mean (综合体验评分均值) | `{agg.human_ergonomics_mean:.2f}` | `>= 75.0` | **`BLOCKED`**",
            md,
        )

    # ------------------------------------------------------------------
    # 3. `--dry-run-synthetic` & `--audit` Byte-for-Byte Determinism
    # ------------------------------------------------------------------

    def test_cli_dry_run_synthetic_and_determinism(self) -> None:
        syn_out = self.tmpdir / "m101_synthetic_playtest.json"
        cmd = [
            sys.executable,
            str(HARNESS_SCRIPT),
            "--dry-run-synthetic",
            "--synthetic-out",
            str(syn_out),
            "--build-commit",
            "abcefc96",
        ]
        p1 = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", check=False)
        self.assertEqual(p1.returncode, 0, p1.stdout + p1.stderr)
        bytes_1 = syn_out.read_bytes()

        p2 = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", check=False)
        self.assertEqual(p2.returncode, 0, p2.stdout + p2.stderr)
        bytes_2 = syn_out.read_bytes()

        self.assertEqual(bytes_1, bytes_2, "--dry-run-synthetic output must be byte-for-byte deterministic")
        self.assertIn("independent_human_sessions=0", p1.stdout)
        self.assertIn("synthetic_dryruns_verified=1", p1.stdout)

        data = json.loads(bytes_1.decode("utf-8"))
        self.assertEqual(data["participant_kind"], "synthetic_harness_dryrun")
        self.assertFalse(data["blind_unassisted"])
        self.assertFalse(data["first_exposure"])

    def test_cli_audit_determinism_and_honest_zero_human_reporting(self) -> None:
        empty_playtests = self.tmpdir / "playtests_absent"
        syn_out = self.tmpdir / "synthetic_trace.json"
        audit_out = self.tmpdir / "M101_AUDIT.md"

        cmd = [
            sys.executable,
            str(HARNESS_SCRIPT),
            "--audit",
            "--playtests-dir",
            str(empty_playtests),
            "--synthetic-out",
            str(syn_out),
            "--audit-out",
            str(audit_out),
            "--build-commit",
            "abcefc96",
        ]
        r1 = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", check=False)
        self.assertEqual(r1.returncode, 0, r1.stdout + r1.stderr)
        md_1 = audit_out.read_text(encoding="utf-8")

        r2 = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", check=False)
        self.assertEqual(r2.returncode, 0, r2.stdout + r2.stderr)
        md_2 = audit_out.read_text(encoding="utf-8")

        self.assertEqual(md_1, md_2, "--audit Markdown output must be byte-for-byte deterministic")
        self.assertEqual(r1.stdout, r2.stdout, "--audit CLI stdout must be deterministic")
        self.assertIn("independent_human_sessions: 0", md_1)
        self.assertIn("synthetic_dryruns_verified: 1", md_1)
        self.assertIn("AWAITING_EXTERNAL_HUMANS", md_1)
        self.assertIn("5 / 5` PASS", md_1)

    def test_cli_audit_fails_loudly_if_spoofed_file_is_placed_in_playtests_dir(self) -> None:
        playtests_dir = self.tmpdir / "playtests_spoofed"
        playtests_dir.mkdir(parents=True, exist_ok=True)
        spoofed = _make_valid_human_session(
            session_id="spoofed_human_01",
            tester_id="ai_agent_spoof",
        )
        (playtests_dir / "spoofed_human_01.json").write_text(
            json.dumps(spoofed, indent=2), encoding="utf-8"
        )
        syn_out = self.tmpdir / "synthetic_trace.json"
        audit_out = self.tmpdir / "M101_AUDIT_SPOOFED.md"
        proc = subprocess.run(
            [
                sys.executable,
                str(HARNESS_SCRIPT),
                "--audit",
                "--playtests-dir",
                str(playtests_dir),
                "--synthetic-out",
                str(syn_out),
                "--audit-out",
                str(audit_out),
                "--build-commit",
                "abcefc96",
            ],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(proc.returncode, 1, "Spoofed archive file must fail --audit gate")
        md = audit_out.read_text(encoding="utf-8")
        self.assertIn("independent_human_sessions: 0", md)
        self.assertIn("rejected_sessions: 1", md)

    # ------------------------------------------------------------------
    # 4. MANDATORY ANTI-TAUTOLOGY NEGATIVE CONTROL (a):
    #    Synthetic dry-runs MUST NEVER increment independent_human_sessions
    # ------------------------------------------------------------------

    def test_negative_control_a_synthetic_dryrun_never_counts_as_human(self) -> None:
        # Even 5 valid synthetic dry-runs must keep independent_human_sessions == 0!
        synthetic_results = []
        for idx in range(1, 6):
            syn = bph.build_synthetic_dryrun_session("abcefc96")
            syn["session_id"] = f"m101_synthetic_harness_dryrun_{idx:03d}"
            res = bph.validate_session_dict(syn, source=f"<syn_{idx}>")
            self.assertTrue(res.ok, f"Synthetic dryrun {idx} unexpectedly failed: {res.errors}")
            assert res.score is not None
            self.assertFalse(res.score.counts_toward_human_gate)
            synthetic_results.append(res)

        summary = bph.aggregate_sessions(synthetic_results, build_commit="abcefc96")
        self.assertEqual(
            summary.independent_human_sessions,
            0,
            "ZERO-GREENWASHING BREACH: synthetic_harness_dryrun incremented independent_human_sessions!",
        )
        self.assertEqual(summary.synthetic_dryruns_verified, 5)
        self.assertEqual(summary.human_gate_status, "AWAITING_EXTERNAL_HUMANS")
        self.assertIsNone(summary.human_sus_mean)
        self.assertIsNone(summary.human_ergonomics_mean)

        # Synthetic dryrun falsely claiming blind_unassisted/first_exposure=True must be REJECTED
        bad_syn = bph.build_synthetic_dryrun_session("abcefc96")
        bad_syn["blind_unassisted"] = True
        bad_res = bph.validate_session_dict(bad_syn, source="<bad_syn_attest>")
        self.assertFalse(bad_res.ok)
        self.assertTrue(any("Anti-Greenwashing" in e for e in bad_res.errors))

    # ------------------------------------------------------------------
    # 5. MANDATORY ANTI-TAUTOLOGY NEGATIVE CONTROL (b):
    #    Bot/developer spoofing independent_human or missing blind flags is REJECTED
    # ------------------------------------------------------------------

    def test_negative_control_b_spoofed_human_bot_dev_or_missing_attestation_rejected(self) -> None:
        spoofed_tester_ids = (
            "bot_01",
            "ai_agent_m101",
            "codex_probe",
            "claude_runner",
            "gemini_auto",
            "synthetic_harness_bot",
            "dev_self",
            "dev01",
            "author_local",
            "self",
            "internal_engineer",
            "coordinator_01",
        )
        for bad_tid in spoofed_tester_ids:
            with self.subTest(tester_id=bad_tid):
                cand = _make_valid_human_session(tester_id=bad_tid)
                res = bph.validate_session_dict(cand, source=f"<spoof_{bad_tid}>")
                self.assertFalse(res.ok, f"Expected spoofed tester_id `{bad_tid}` to be REJECTED!")
                self.assertTrue(
                    any("Anti-Greenwashing" in e for e in res.errors),
                    f"Expected Anti-Greenwashing error for `{bad_tid}`, got {res.errors}",
                )

        # Missing or false blind_unassisted / first_exposure flags MUST be REJECTED
        for field_name, bad_val in (
            ("blind_unassisted", False),
            ("blind_unassisted", None),
            ("blind_unassisted", "true"),
            ("first_exposure", False),
            ("first_exposure", None),
            ("first_exposure", 1),
        ):
            with self.subTest(field=field_name, value=bad_val):
                cand = _make_valid_human_session()
                if bad_val is None:
                    cand.pop(field_name)
                else:
                    cand[field_name] = bad_val
                res = bph.validate_session_dict(cand, source=f"<missing_{field_name}>")
                self.assertFalse(res.ok, f"Expected {field_name}={bad_val!r} to be REJECTED!")

        # Self-facilitation (facilitator_id == tester_id) MUST be REJECTED
        self_fac = _make_valid_human_session(
            tester_id="ext_volunteer_009",
            facilitator_id="ext_volunteer_009",
        )
        self.assertFalse(bph.validate_session_dict(self_fac).ok)

        # Assisted task (`unassisted: false`) inside `independent_human` MUST be REJECTED
        assisted = _make_valid_human_session()
        assisted["tasks_completed"][0]["unassisted"] = False
        assisted_res = bph.validate_session_dict(assisted)
        self.assertFalse(assisted_res.ok)
        self.assertTrue(any("Anti-Greenwashing" in e for e in assisted_res.errors))

        # Truncated human session (< 600s) MUST be REJECTED
        short_human = _make_valid_human_session(
            duration_sec=599,
            regions_visited=[{"region_id": 1, "timestamp_sec": 0, "dwell_sec": 500}],
            friction_events=[],
        )
        short_human["tasks_completed"] = [
            {
                "task_id": "task_iso_onboarding_walk",
                "phase": "onboarding_iso_cutaway",
                "timestamp_sec": 120,
                "completed": True,
                "unassisted": True,
            }
        ]
        short_res = bph.validate_session_dict(short_human)
        self.assertFalse(short_res.ok)
        self.assertTrue(any("Duration" in e for e in short_res.errors))

        # CLI --validate-session MUST return exit code 1 on spoofed trace
        spoof_path = self.tmpdir / "spoofed_dev.json"
        spoof_payload = _make_valid_human_session(tester_id="dev_self_01")
        spoof_payload["blind_unassisted"] = False
        spoof_path.write_text(json.dumps(spoof_payload, indent=2), encoding="utf-8")
        proc = subprocess.run(
            [sys.executable, str(HARNESS_SCRIPT), "--validate-session", str(spoof_path)],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(proc.returncode, 1, "CLI must reject spoofed human session with exit 1")
        self.assertIn("REJECTED", proc.stdout)

    # ------------------------------------------------------------------
    # 6. MANDATORY ANTI-TAUTOLOGY NEGATIVE CONTROL (c):
    #    Out-of-range region IDs (0 / 32), negative/non-monotonic timestamps,
    #    or missing view-mode coverage MUST FAIL validation
    # ------------------------------------------------------------------

    def test_negative_control_c_bad_regions_timestamps_and_view_modes_fail(self) -> None:
        # (c1) Out-of-range region IDs: 0, 32, -1, True in regions_visited & friction_events
        for bad_rid in (0, 32, -1, True):
            with self.subTest(bad_region_visited=bad_rid):
                cand = _make_valid_human_session()
                cand["regions_visited"][0]["region_id"] = bad_rid
                res = bph.validate_session_dict(cand)
                self.assertFalse(res.ok, f"Out-of-range region_id={bad_rid!r} must FAIL!")
                self.assertTrue(any("Regions" in e for e in res.errors))

            with self.subTest(bad_region_friction=bad_rid):
                cand = _make_valid_human_session()
                cand["friction_events"][0]["region_id"] = bad_rid
                res = bph.validate_session_dict(cand)
                self.assertFalse(res.ok, f"Out-of-range friction region_id={bad_rid!r} must FAIL!")
                self.assertTrue(any("Regions" in e for e in res.errors))

        # (c2) Negative timestamps in regions_visited, tasks_completed, friction_events
        for stream_key in ("regions_visited", "tasks_completed", "friction_events"):
            with self.subTest(negative_timestamp_stream=stream_key):
                cand = _make_valid_human_session()
                cand[stream_key][0]["timestamp_sec"] = -10
                res = bph.validate_session_dict(cand)
                self.assertFalse(res.ok, f"Negative timestamp in {stream_key} must FAIL!")
                self.assertTrue(any("Timestamp" in e for e in res.errors))

        # (c3) Non-monotonic timestamps in regions_visited, tasks_completed, friction_events
        cand_reg_nm = _make_valid_human_session()
        cand_reg_nm["regions_visited"][2]["timestamp_sec"] = 500  # < 810
        res_reg_nm = bph.validate_session_dict(cand_reg_nm)
        self.assertFalse(res_reg_nm.ok)
        self.assertTrue(any("Timestamp Non-Monotonic" in e for e in res_reg_nm.errors))

        cand_task_nm = _make_valid_human_session()
        cand_task_nm["tasks_completed"][3]["timestamp_sec"] = 400  # < 510
        res_task_nm = bph.validate_session_dict(cand_task_nm)
        self.assertFalse(res_task_nm.ok)
        self.assertTrue(any("Timestamp Non-Monotonic" in e for e in res_task_nm.errors))

        cand_fr_nm = _make_valid_human_session(
            friction_events=[
                {
                    "event_id": "fr_001",
                    "timestamp_sec": 900,
                    "region_id": 1,
                    "view_mode": "archviz_dev",
                    "severity": "P2",
                    "category": "camera_controls",
                    "summary": "First event.",
                    "recovered_unassisted": True,
                },
                {
                    "event_id": "fr_002",
                    "timestamp_sec": 700,  # < 900 non-monotonic
                    "region_id": 6,
                    "view_mode": "world_map_atlas",
                    "severity": "P2",
                    "category": "world_atlas",
                    "summary": "Out-of-order event.",
                    "recovered_unassisted": True,
                },
            ]
        )
        res_fr_nm = bph.validate_session_dict(cand_fr_nm)
        self.assertFalse(res_fr_nm.ok)
        self.assertTrue(any("Timestamp Non-Monotonic" in e for e in res_fr_nm.errors))

        # Timestamp exceeding duration_sec must FAIL
        cand_over = _make_valid_human_session()
        cand_over["tasks_completed"][-1]["timestamp_sec"] = 2701  # > 2700
        res_over = bph.validate_session_dict(cand_over)
        self.assertFalse(res_over.ok)
        self.assertTrue(any("exceeds `duration_sec`" in e for e in res_over.errors))

        # (c4) Missing view-mode coverage (omitting each required mode) MUST FAIL
        for omitted_mode in bph.REQUIRED_VIEW_MODES:
            with self.subTest(omitted_view_mode=omitted_mode):
                cand = _make_valid_human_session()
                cand["view_modes_tested"] = [m for m in bph.REQUIRED_VIEW_MODES if m != omitted_mode]
                res = bph.validate_session_dict(cand)
                self.assertFalse(res.ok, f"Missing view mode `{omitted_mode}` must FAIL!")
                self.assertTrue(any("View-Mode Coverage" in e for e in res.errors))

        # Unknown view mode must FAIL
        cand_unk_vm = _make_valid_human_session()
        cand_unk_vm["view_modes_tested"] = ["play_isometric", "archviz_dev", "world_map_atlas", "free_fly"]
        res_unk_vm = bph.validate_session_dict(cand_unk_vm)
        self.assertFalse(res_unk_vm.ok)
        self.assertTrue(any("View-Mode Coverage" in e for e in res_unk_vm.errors))

    # ------------------------------------------------------------------
    # 7. M108 Live Telemetry Intake (`client_telemetry_v1`) & `record_human_playtest.py`
    # ------------------------------------------------------------------

    def test_m108_protocol_doc_chinese_default_walkthrough_and_intake_anchors(self) -> None:
        text = PROTOCOL_DOC.read_text(encoding="utf-8")
        for needle in (
            "等距实战 [F10]",
            "建筑检视 [F10]",
            "选项 [O]",
            "舆图大观 [M]",
            "client_telemetry_v1",
            "record_human_playtest.py",
            "--ingest-telemetry",
            "--record-playtest",
        ):
            self.assertIn(needle, text, f"Protocol doc missing M108 anchor: {needle}")

    def test_m108_record_human_playtest_merge_sus_and_cli_roundtrip(self) -> None:
        tel = _make_valid_client_telemetry(
            headless=False,
            duration_sec=1200,
            frame_count=72000,
            regions_visited=[1, 6, 14, 25],
            view_modes_used=["iso_play", "archviz_dev"],
            world_map_opened_count=3,
        )
        ans = _make_valid_human_answers(sus_answers_1_5=[4, 2, 5, 2, 4, 2, 4, 2, 4, 2])  # SUS = 77.5

        tel_path = self.tmpdir / "live_client_tel.json"
        ans_path = self.tmpdir / "volunteer_answers.json"
        out_path = self.tmpdir / "promoted_human_session.json"
        tel_path.write_text(json.dumps(tel, indent=2), encoding="utf-8")
        ans_path.write_text(json.dumps(ans, indent=2, ensure_ascii=False), encoding="utf-8")

        proc = subprocess.run(
            [
                sys.executable,
                str(RECORDER_SCRIPT),
                "--from-client-telemetry",
                str(tel_path),
                "--answers-json",
                str(ans_path),
                "--out",
                str(out_path),
            ],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertTrue(out_path.is_file(), "Merged human session JSON should be written on PASS")
        self.assertIn("Verdict: PASS", proc.stdout)
        self.assertIn("counts_toward_human_gate=True", proc.stdout)

        merged = json.loads(out_path.read_text(encoding="utf-8"))
        self.assertEqual(merged["participant_kind"], "independent_human")
        self.assertEqual(merged["sus_score_0_100"], 77.5)
        self.assertEqual(
            merged["view_modes_tested"],
            ["play_isometric", "archviz_dev", "world_map_atlas"],
        )
        self.assertEqual(merged["client_telemetry"]["format"], "client_telemetry_v1")
        self.assertEqual(merged["client_telemetry"]["default_locale"], "zh")
        self.assertFalse(merged["client_telemetry"]["headless"])
        self.assertEqual(len(merged["client_telemetry"]["telemetry_sha256"]), 64)

        # Emitted session MUST pass `blind_playtest_harness.py --validate-session`
        val_proc = subprocess.run(
            [sys.executable, str(HARNESS_SCRIPT), "--validate-session", str(out_path)],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(val_proc.returncode, 0, val_proc.stdout + val_proc.stderr)
        self.assertIn("PASS", val_proc.stdout)

    def test_m108_interactive_chinese_questionnaire_produces_valid_session(self) -> None:
        tel = _make_valid_client_telemetry(headless=False, duration_sec=900, frame_count=54000)
        # Scripted answers matching `run_interactive_questionnaire` exact prompt order:
        # tester_id, session_id(default), facilitator_id, blind_unassisted, first_exposure,
        # 10 SUS items, 10 task confirmations (all defaults via ""),
        # 1 telemetry marker triage (sev, desc, recovered), no extra friction ("n"),
        # 4 debrief answers.
        scripted = iter(
            [
                "ext_volunteer_zh01",
                "",
                "facilitator_zh01",
                "y",
                "y",
                "4", "2", "4", "2", "4", "2", "4", "2", "4", "2",
                "", "", "", "", "", "", "", "", "", "",
                "P2", "建筑检视镜头抬升键位稍晚发现", "y",
                "n",
                "探索北宋江湖与行侠",
                "等距实战与建筑检视切换清晰",
                "舆图大观跨州传送很顺手",
                "战斗与选项界面简洁明确",
            ]
        )
        captured_prompts: list[str] = []

        def fake_input(prompt: str) -> str:
            captured_prompts.append(prompt)
            return next(scripted)

        def fake_output(line: str) -> None:
            captured_prompts.append(line)

        res = rhp.run_interactive_questionnaire(
            tel,
            telemetry_source="<interactive_test>",
            input_fn=fake_input,
            output_fn=fake_output,
        )
        self.assertTrue(res.ok, f"Interactive Chinese questionnaire failed: {res.errors}")
        assert res.session is not None
        self.assertEqual(res.session["participant_kind"], "independent_human")
        self.assertEqual(res.session["sus_score_0_100"], 75.0)
        joined_ui = "\n".join(captured_prompts)
        for zh_label in ("等距实战 [F10]", "建筑检视 [F10]", "选项 [O]", "舆图大观 [M]"):
            self.assertIn(zh_label, joined_ui)

    def test_m108_client_telemetry_v1_ingestion_cli_positive(self) -> None:
        # Synthetic headless telemetry ingests cleanly without human eligibility
        syn_tel = bph.build_synthetic_client_telemetry("abcefc96")
        syn_path = self.tmpdir / "syn_tel.json"
        syn_path.write_text(json.dumps(syn_tel, indent=2), encoding="utf-8")
        p_syn = subprocess.run(
            [sys.executable, str(HARNESS_SCRIPT), "--ingest-telemetry", str(syn_path)],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(p_syn.returncode, 0, p_syn.stdout + p_syn.stderr)
        self.assertIn("Verdict: PASS", p_syn.stdout)
        self.assertIn("eligible_for_human_promotion=False", p_syn.stdout)
        self.assertIn("counts_toward_human_gate=False", p_syn.stdout)

        # Interactive live telemetry passes `--ingest-telemetry --require-human-eligible`
        live_tel = _make_valid_client_telemetry(headless=False, duration_sec=900, frame_count=54000)
        live_path = self.tmpdir / "live_tel.json"
        live_path.write_text(json.dumps(live_tel, indent=2), encoding="utf-8")
        p_live = subprocess.run(
            [
                sys.executable,
                str(HARNESS_SCRIPT),
                "--ingest-telemetry",
                str(live_path),
                "--require-human-eligible",
            ],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(p_live.returncode, 0, p_live.stdout + p_live.stderr)
        self.assertIn("eligible_for_human_promotion=True", p_live.stdout)

    # ------------------------------------------------------------------
    # 8. M108 MANDATORY ANTI-TAUTOLOGY NEGATIVE CONTROL (a):
    #    Promoting `headless: true`, short (< 600s), low-frame (< 1800),
    #    bot/dev tester, or unattested telemetry to `independent_human` is REJECTED
    # ------------------------------------------------------------------

    def test_m108_negative_control_a_headless_or_short_telemetry_promotion_rejected(self) -> None:
        # (a1) Headless telemetry promotion MUST be rejected via API & CLI (and NOT write --out)
        headless_tel = _make_valid_client_telemetry(headless=True, duration_sec=1200, frame_count=72000)
        ans = _make_valid_human_answers()
        res_hl = rhp.merge_telemetry_and_answers(headless_tel, ans)
        self.assertFalse(res_hl.ok, "headless=true telemetry MUST NOT promote to independent_human!")
        self.assertTrue(any("headless" in e for e in res_hl.errors))

        hl_path = self.tmpdir / "headless_tel.json"
        ans_path = self.tmpdir / "answers.json"
        out_path = self.tmpdir / "must_not_exist.json"
        hl_path.write_text(json.dumps(headless_tel, indent=2), encoding="utf-8")
        ans_path.write_text(json.dumps(ans, indent=2), encoding="utf-8")

        cli_hl = subprocess.run(
            [
                sys.executable,
                str(RECORDER_SCRIPT),
                "--from-client-telemetry",
                str(hl_path),
                "--answers-json",
                str(ans_path),
                "--out",
                str(out_path),
            ],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(cli_hl.returncode, 1, "CLI must reject headless telemetry promotion with exit 1")
        self.assertFalse(out_path.exists(), "Rejected promotion must NOT write output file!")
        self.assertIn("REJECTED", cli_hl.stdout)

        # (a2) Short (< 600s) telemetry promotion MUST be rejected
        short_tel = _make_valid_client_telemetry(
            headless=False,
            duration_sec=599,
            frame_count=35940,
            friction_markers=[],
        )
        ans_short = _make_valid_human_answers()
        ans_short["friction_notes"] = []
        res_short = rhp.merge_telemetry_and_answers(short_tel, ans_short)
        self.assertFalse(res_short.ok, "duration_sec=599 (< 600s) MUST NOT promote to independent_human!")
        self.assertTrue(any("600" in e for e in res_short.errors))

        # (a3) Low frame count (< 1800) telemetry promotion MUST be rejected
        low_frames_tel = _make_valid_client_telemetry(
            headless=False,
            duration_sec=900,
            frame_count=1799,
        )
        res_lf = rhp.merge_telemetry_and_answers(low_frames_tel, ans)
        self.assertFalse(res_lf.ok, "frame_count=1799 (< 1800) MUST NOT promote to independent_human!")
        self.assertTrue(any("1800" in e for e in res_lf.errors))

        # (a4) Bot/dev tester_id or missing blind attestation MUST be rejected
        good_tel = _make_valid_client_telemetry(headless=False, duration_sec=900, frame_count=54000)
        bot_ans = _make_valid_human_answers(tester_id="ai_agent_playtester")
        res_bot = rhp.merge_telemetry_and_answers(good_tel, bot_ans)
        self.assertFalse(res_bot.ok)
        self.assertTrue(any("Anti-Greenwashing" in e for e in res_bot.errors))

        for flag in ("blind_unassisted", "first_exposure"):
            with self.subTest(unattested_flag=flag):
                bad_ans = _make_valid_human_answers(**{flag: False})
                res_att = rhp.merge_telemetry_and_answers(good_tel, bad_ans)
                self.assertFalse(res_att.ok, f"{flag}=False must block human promotion")

        # (a5) `--ingest-telemetry --require-human-eligible` MUST reject headless trace with exit 1
        p_req = subprocess.run(
            [
                sys.executable,
                str(HARNESS_SCRIPT),
                "--ingest-telemetry",
                str(hl_path),
                "--require-human-eligible",
            ],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(p_req.returncode, 1)

    # ------------------------------------------------------------------
    # 9. M108 MANDATORY ANTI-TAUTOLOGY NEGATIVE CONTROL (b):
    #    Inverted frame-time percentile (p50 > p95) or forged `participant_kind`
    #    MUST FAIL validation
    # ------------------------------------------------------------------

    def test_m108_negative_control_b_inverted_percentiles_or_forged_participant_kind_fail(self) -> None:
        # (b1) Inverted frame-time percentiles (p50 > p95) MUST FAIL ingestion & intake
        inv_tel = _make_valid_client_telemetry(frame_time_p50_us=25000, frame_time_p95_us=16000)
        res_inv = bph.validate_client_telemetry_dict(inv_tel, source="<inv_pct>")
        self.assertFalse(res_inv.ok, "p50 > p95 MUST FAIL client_telemetry_v1 validation!")
        self.assertTrue(any("Inverted frame-time percentile" in e for e in res_inv.errors))

        inv_path = self.tmpdir / "inverted_tel.json"
        inv_path.write_text(json.dumps(inv_tel, indent=2), encoding="utf-8")
        p_inv = subprocess.run(
            [sys.executable, str(HARNESS_SCRIPT), "--ingest-telemetry", str(inv_path)],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(p_inv.returncode, 1, "--ingest-telemetry must exit 1 on p50 > p95")

        # (b2) Zero or negative frame-time percentiles MUST FAIL
        zero_p50 = _make_valid_client_telemetry(frame_time_p50_us=0, frame_time_p95_us=16000)
        self.assertFalse(bph.validate_client_telemetry_dict(zero_p50).ok)

        # (b3) Forged `participant_kind: "independent_human"` in raw client_telemetry_v1 MUST FAIL
        forged_tel = _make_valid_client_telemetry()
        forged_tel["participant_kind"] = "independent_human"
        res_forged = bph.validate_client_telemetry_dict(forged_tel, source="<forged_kind>")
        self.assertFalse(res_forged.ok, "Raw client telemetry claiming independent_human MUST FAIL!")
        self.assertTrue(any("Forged `participant_kind`" in e for e in res_forged.errors))

        forged_intake = rhp.merge_telemetry_and_answers(forged_tel, _make_valid_human_answers())
        self.assertFalse(forged_intake.ok, "Intake MUST reject forged client_telemetry_v1 participant_kind!")

        # (b4) Non-monotonic friction_markers timestamp or out-of-range region in telemetry MUST FAIL
        bad_reg_tel = _make_valid_client_telemetry(regions_visited=[0, 32])
        self.assertFalse(bph.validate_client_telemetry_dict(bad_reg_tel).ok)

        nm_marker_tel = _make_valid_client_telemetry(
            friction_markers=[
                {"timestamp_sec": 500, "reason": "camera_controls"},
                {"timestamp_sec": 300, "reason": "world_atlas"},
            ]
        )
        nm_res = bph.validate_client_telemetry_dict(nm_marker_tel)
        self.assertFalse(nm_res.ok)
        self.assertTrue(any("Non-Monotonic" in e for e in nm_res.errors))

        # (b5) Tampered `client_telemetry` block embedded inside a human session JSON MUST FAIL
        tampered_sess = _make_valid_human_session()
        tampered_sess["client_telemetry"] = {
            "schema_version": 1,
            "format": "client_telemetry_v1",
            "source_participant_kind": "synthetic_harness_dryrun",
            "headless": True,
            "frame_count": 500,
            "frame_time_p50_us": 30000,
            "frame_time_p95_us": 15000,
            "default_locale": "zh",
            "options_opened_count": 1,
            "world_map_opened_count": 1,
            "combat_encounters": 1,
        }
        res_tampered = bph.validate_session_dict(tampered_sess)
        self.assertFalse(res_tampered.ok)
        self.assertTrue(any("headless" in e for e in res_tampered.errors))
        self.assertTrue(any("Inverted frame-time percentile" in e for e in res_tampered.errors))

    # ------------------------------------------------------------------
    # 10. M108 MANDATORY ANTI-TAUTOLOGY NEGATIVE CONTROL (c):
    #     `--audit` honestly keeps `independent_human_sessions == 0`
    #     while reporting `telemetry_intake_ready == true`
    # ------------------------------------------------------------------

    def test_m108_negative_control_c_audit_honest_zero_humans_and_telemetry_intake_ready(self) -> None:
        empty_playtests = self.tmpdir / "playtests_zero_humans"
        syn_out = self.tmpdir / "syn_m108.json"
        audit_out = self.tmpdir / "M101_AUDIT_M108.md"

        summary = bph.run_full_audit(
            playtests_dir=empty_playtests,
            synthetic_out=syn_out,
            audit_out=audit_out,
            build_commit="abcefc96",
        )
        self.assertEqual(summary.harness_status, "PASS")
        self.assertEqual(summary.independent_human_sessions, 0)
        self.assertTrue(summary.telemetry_intake_ready)
        self.assertEqual(summary.human_gate_status, "AWAITING_EXTERNAL_HUMANS")
        self.assertEqual(len(summary.telemetry_negative_controls), 3)
        self.assertTrue(all(nc.passed for nc in summary.telemetry_negative_controls))

        proc = subprocess.run(
            [
                sys.executable,
                str(HARNESS_SCRIPT),
                "--audit",
                "--playtests-dir",
                str(empty_playtests),
                "--synthetic-out",
                str(syn_out),
                "--audit-out",
                str(audit_out),
                "--build-commit",
                "abcefc96",
            ],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertIn("independent_human_sessions=0", proc.stdout)
        self.assertIn("telemetry_intake_ready=true", proc.stdout)

        md = audit_out.read_text(encoding="utf-8")
        self.assertIn("independent_human_sessions: 0", md)
        self.assertIn("telemetry_intake_ready: true", md)
        self.assertIn("3 / 3` intake negative controls PASS", md)
        self.assertIn("NC-T1", md)
        self.assertIn("NC-T2", md)
        self.assertIn("NC-T3", md)


if __name__ == "__main__":
    unittest.main()
