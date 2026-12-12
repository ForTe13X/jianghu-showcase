import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from tools.coordination_room import (
    CoordinationRoom,
    InvalidInput,
    RoomConflict,
    Unauthorized,
    _emit,
    _has_token_option,
    main,
)


class ManualClock:
    def __init__(self, now=1_700_000_000):
        self.now = now

    def __call__(self):
        return self.now


class CoordinationRoomTest(unittest.TestCase):
    def setUp(self):
        self.tempdir = tempfile.TemporaryDirectory()
        self.addCleanup(self.tempdir.cleanup)
        self.db_path = Path(self.tempdir.name) / "room.sqlite3"
        self.clock = ManualClock()
        self.room = CoordinationRoom(self.db_path, now_fn=self.clock)

    def claim(self, owner="session-a", resources=None, **kwargs):
        return self.room.claim(
            owner=owner,
            role=kwargs.pop("role", "runtime implementer"),
            objective=kwargs.pop("objective", "bounded objective"),
            resources=resources
            or ["path:godot/labs/skeleton_lab/screens/world_screen.gd"],
            ttl_seconds=kwargs.pop("ttl_seconds", 600),
            **kwargs,
        )

    def run_cli(self, *args):
        return self.run_cli_with_db(self.db_path, *args)

    def run_cli_with_db(self, db_path, *args):
        script = Path(__file__).resolve().parents[1] / "coordination_room.py"
        return subprocess.run(
            [sys.executable, str(script), "--db", str(db_path), *args],
            capture_output=True,
            text=True,
            encoding="utf-8",
            timeout=20,
            check=False,
        )

    def run_cli_with_stream_encoding(self, encoding, *args):
        script = Path(__file__).resolve().parents[1] / "coordination_room.py"
        source = "\n".join(
            (
                "import sys",
                "import tools.coordination_room as room_module",
                f"sys.stdout.reconfigure(encoding={encoding!r}, errors='strict')",
                f"sys.stderr.reconfigure(encoding={encoding!r}, errors='strict')",
                "raise SystemExit(room_module.main(sys.argv[1:]))",
            )
        )
        return subprocess.run(
            [
                sys.executable,
                "-c",
                source,
                "--db",
                str(self.db_path),
                *args,
            ],
            cwd=script.parents[1],
            capture_output=True,
            text=True,
            encoding="ascii",
            timeout=20,
            check=False,
        )

    def assert_single_json_object(self, output):
        self.assertTrue(output.endswith("\n"))
        self.assertEqual(output.count("\n"), 1)
        return json.loads(output)

    def assert_json_usage_error(self, completed, message_fragment):
        self.assertEqual(completed.returncode, 2)
        self.assertEqual(completed.stdout, "")
        payload = json.loads(completed.stderr)
        self.assertFalse(payload["ok"])
        self.assertEqual(payload["error"], "invalid_input")
        self.assertIn(message_fragment, payload["message"])
        self.assertNotIn("usage:", completed.stderr)
        self.assertEqual(completed.stderr.count("\n"), 1)
        return payload

    def assert_sensitive_usage_error(self, completed, forbidden_values=()):
        payload = self.assert_json_usage_error(completed, "invalid command input")
        self.assertEqual(payload["message"], "invalid command input")
        output = completed.stdout + completed.stderr
        for value in forbidden_values:
            if value:
                self.assertNotIn(value, output)
        return payload

    def assert_json_runtime_error(self, completed, error, message):
        self.assertEqual(completed.returncode, 7)
        self.assertEqual(completed.stdout, "")
        payload = json.loads(completed.stderr)
        self.assertEqual(
            payload,
            {"ok": False, "error": error, "message": message, "details": None},
        )
        self.assertNotIn("Traceback", completed.stderr)
        self.assertNotIn("usage:", completed.stderr)
        self.assertEqual(completed.stderr.count("\n"), 1)
        return payload

    def assert_token_absent(self, completed, token):
        output = completed.stdout + completed.stderr
        fragments = {
            token,
            token[: len(token) // 2],
            token[len(token) // 2 :],
            token[:-1],
            token[1:],
        }
        for fragment in fragments:
            if len(fragment) >= 8:
                self.assertNotIn(fragment, output)

    def run_fault_injected_cli(self, exception_expression):
        script = Path(__file__).resolve().parents[1] / "coordination_room.py"
        source = "\n".join(
            (
                "import sys",
                "from unittest.mock import patch",
                "import tools.coordination_room as room_module",
                f"with patch.object(room_module.CoordinationRoom, 'state', "
                f"side_effect={exception_expression}):",
                "    raise SystemExit(room_module.main(sys.argv[1:]))",
            )
        )
        return subprocess.run(
            [
                sys.executable,
                "-c",
                source,
                "--db",
                str(self.db_path),
                "init",
            ],
            cwd=script.parents[1],
            capture_output=True,
            text=True,
            encoding="utf-8",
            timeout=20,
            check=False,
        )

    def test_claim_returns_token_but_state_does_not_expose_it(self):
        claimed = self.claim(
            resources=[
                "path:godot/labs/skeleton_lab/screens/world_screen.gd",
                "branch:codex/example",
            ],
            baseline_sha="a" * 40,
            baseline_tree="b" * 40,
            branch="codex/example",
        )
        self.assertTrue(claimed["lease"]["token"])
        state = self.room.state()
        self.assertEqual(len(state["leases"]), 1)
        self.assertNotIn("token", state["leases"][0])
        self.assertEqual(state["leases"][0]["baseline_sha"], "a" * 40)

    def test_emit_escapes_unicode_before_one_restrictive_stream_write(self):
        class AsciiOnlyStream:
            def __init__(self):
                self.writes = []

            def write(self, value):
                value.encode("ascii", errors="strict")
                self.writes.append(value)

        stream = AsciiOnlyStream()
        _emit(
            {"ok": True, "message": "Qinghe \U0001f600"},
            pretty=False,
            stream=stream,
        )

        self.assertEqual(len(stream.writes), 1)
        self.assertTrue(stream.writes[0].isascii())
        self.assertEqual(
            self.assert_single_json_object(stream.writes[0])["message"],
            "Qinghe \U0001f600",
        )

    def test_restrictive_streams_preserve_non_bmp_claim_token_state_and_errors(self):
        owner = "qa-\U0001f600"
        objective = "protect the one-time token \U0001f680"
        resource = "path:docs/coordination-\U0001f4a5.md"
        claimed = self.run_cli_with_stream_encoding(
            "ascii",
            "claim",
            "--owner",
            owner,
            "--role",
            "runtime implementer",
            "--objective",
            objective,
            "--resource",
            resource,
        )

        self.assertEqual(claimed.returncode, 0)
        self.assertEqual(claimed.stderr, "")
        self.assertTrue(claimed.stdout.isascii())
        claim_payload = self.assert_single_json_object(claimed.stdout)
        self.assertEqual(claim_payload["lease"]["owner"], owner)
        self.assertEqual(claim_payload["lease"]["objective"], objective)
        self.assertEqual(claim_payload["lease"]["resources"][0]["name"], resource[5:])
        token = claim_payload["lease"]["token"]
        self.assertTrue(token)

        committed = self.room.state()
        self.assertEqual(committed["leases"][0]["owner"], owner)
        self.assertEqual(committed["leases"][0]["objective"], objective)

        changed = self.run_cli_with_stream_encoding(
            "ascii",
            "status",
            "--lease-id",
            claim_payload["lease"]["lease_id"],
            f"--token={token}",
            "--status",
            "waiting",
            "--note",
            "waiting on \U0001f9ed",
        )
        self.assertEqual(changed.returncode, 0)
        self.assertEqual(changed.stderr, "")
        self.assert_single_json_object(changed.stdout)

        rejected = self.run_cli_with_stream_encoding(
            "ascii",
            "claim",
            "--owner",
            "other-\U0001f409",
            "--role",
            "runtime implementer",
            "--objective",
            "conflict with \U0001f600",
            "--resource",
            resource,
        )
        self.assertEqual(rejected.returncode, 3)
        self.assertEqual(rejected.stdout, "")
        self.assertTrue(rejected.stderr.isascii())
        rejected_payload = self.assert_single_json_object(rejected.stderr)
        self.assertEqual(rejected_payload["error"], "conflict")
        self.assertEqual(
            rejected_payload["details"]["conflicts"][0]["owner"], owner
        )

        state = self.run_cli_with_stream_encoding("ascii", "state")
        events = self.run_cli_with_stream_encoding("ascii", "events")
        for completed in (state, events):
            self.assertEqual(completed.returncode, 0)
            self.assertEqual(completed.stderr, "")
            self.assertTrue(completed.stdout.isascii())
            self.assert_single_json_object(completed.stdout)
            self.assertNotIn(token, completed.stdout)

        state_payload = json.loads(state.stdout)
        self.assertEqual(state_payload["leases"][0]["owner"], owner)
        self.assertEqual(state_payload["leases"][0]["objective"], objective)
        event_payload = json.loads(events.stdout)
        self.assertIn(owner, [event["actor"] for event in event_payload["events"]])
        self.assertIn(
            "waiting on \U0001f9ed",
            [event["payload"].get("note") for event in event_payload["events"]],
        )

    def test_live_lease_token_is_redacted_from_every_malformed_cli_shape(self):
        claimed = self.run_cli(
            "claim",
            "--owner",
            "redaction-live-lease",
            "--role",
            "runtime implementer",
            "--objective",
            "exercise malformed parser paths",
            "--resource",
            "path:docs/redaction-live-lease.md",
        )
        self.assertEqual(claimed.returncode, 0)
        claim_payload = self.assert_single_json_object(claimed.stdout)
        lease_id = claim_payload["lease"]["lease_id"]
        token = claim_payload["lease"]["token"]

        malformed_commands = (
            ("state", "--token", token),
            ("state", f"--token={token}"),
            ("--token", token, "state"),
            ("state", "--token", token, f"--token={token}"),
            ("state", f"--unknown={token}", "--token", token),
            ("state", f"--unknown={token[:16]}", "--token", token),
            ("state", f"--unknown={token[-16:]}", "--token", token),
            ("unknown", "--token", token),
            ("renew", "--token", token),
            (
                "status",
                "--lease-id",
                lease_id,
                "--token",
                token,
                "--status",
            ),
        )
        for command in malformed_commands:
            with self.subTest(command=command):
                completed = self.run_cli(*command)
                self.assert_sensitive_usage_error(
                    completed, (token, token[:16], token[-16:])
                )
                self.assert_token_absent(completed, token)

        ordinary_diagnostic = self.run_cli("state", "--unknown=ordinary-label")
        self.assert_json_usage_error(ordinary_diagnostic, "--unknown=ordinary-label")

        option_looking_value = self.run_cli(
            "status",
            "--lease-id",
            lease_id,
            "--token",
            "--bogus=looks-like-option",
            "--status",
            "waiting",
        )
        self.assert_sensitive_usage_error(option_looking_value)

        joined_option_name = self.run_cli(
            "status",
            "--lease-id",
            lease_id,
            "--token=--status",
            "--status",
            "waiting",
        )
        self.assertEqual(joined_option_name.returncode, 5)
        self.assertEqual(json.loads(joined_option_name.stderr)["error"], "unauthorized")

        for command in (("state",), ("events",)):
            completed = self.run_cli(*command)
            self.assertEqual(completed.returncode, 0)
            self.assert_token_absent(completed, token)
        self.assertEqual(len(json.loads(self.run_cli("events").stdout)["events"]), 1)

        renewed = self.run_cli(
            "renew",
            "--lease-id",
            lease_id,
            "--token",
            token,
            "--ttl-seconds",
            "30",
        )
        self.assertEqual(renewed.returncode, 0)
        last_valid_token_wins = self.run_cli(
            "status",
            "--lease-id",
            lease_id,
            "--token",
            "wrong-token",
            "--token",
            token,
            "--status",
            "waiting",
        )
        self.assertEqual(last_valid_token_wins.returncode, 0)
        last_wrong_token_wins = self.run_cli(
            "status",
            "--lease-id",
            lease_id,
            "--token",
            token,
            "--token",
            "wrong-token",
            "--status",
            "waiting",
        )
        self.assertEqual(last_wrong_token_wins.returncode, 5)
        self.assertEqual(json.loads(last_wrong_token_wins.stderr)["error"], "unauthorized")
        changed = self.run_cli(
            "status",
            "--lease-id",
            lease_id,
            f"--token={token}",
            "--status",
            "waiting",
            "--note",
            "authorized operation unchanged",
        )
        self.assertEqual(changed.returncode, 0)
        released = self.run_cli(
            "release",
            "--lease-id",
            lease_id,
            "--token",
            token,
            "--reason",
            "redaction regression complete",
        )
        self.assertEqual(released.returncode, 0)

    def test_token_abbreviation_diagnostics_preserve_argparse_behavior(self):
        claimed = self.run_cli(
            "claim",
            "--owner",
            "abbreviation-live-lease",
            "--role",
            "runtime implementer",
            "--objective",
            "protect every accepted token abbreviation",
            "--resource",
            "path:docs/abbreviation-live-lease.md",
        )
        self.assertEqual(claimed.returncode, 0)
        lease = self.assert_single_json_object(claimed.stdout)["lease"]
        lease_id = lease["lease_id"]
        token = lease["token"]
        copied_fragment = token[:16]
        spellings = ("--t", "--to", "--tok", "--toke", "--token")

        for spelling in spellings:
            for option in ((spelling, token), (f"{spelling}={token}",)):
                with self.subTest(spelling=spelling, form=option[0]):
                    for copied_value in (token, copied_fragment):
                        malformed = self.run_cli(
                            "status",
                            "--lease-id",
                            lease_id,
                            *option,
                            "--status",
                            "waiting",
                            f"--unknown={copied_value}",
                        )
                        self.assert_sensitive_usage_error(
                            malformed, (token, copied_fragment)
                        )
                        self.assert_token_absent(malformed, token)

                    accepted = self.run_cli(
                        "status",
                        "--lease-id",
                        lease_id,
                        *option,
                        "--status",
                        "active",
                    )
                    self.assertEqual(accepted.returncode, 0)
                    self.assertEqual(accepted.stderr, "")
                    self.assert_single_json_object(accepted.stdout)

        ambiguous = self.run_cli(
            "renew", "--lease-id", lease_id, "--t", token
        )
        self.assert_sensitive_usage_error(ambiguous, (token, copied_fragment))

        unique_renew = self.run_cli(
            "renew",
            "--lease-id",
            lease_id,
            "--to",
            token,
            "--ttl-seconds",
            "30",
        )
        self.assertEqual(unique_renew.returncode, 0)

        option_looking_value = self.run_cli(
            "status",
            "--lease-id",
            lease_id,
            "--tok",
            "--bogus=looks-like-option",
            "--status",
            "waiting",
        )
        self.assert_sensitive_usage_error(option_looking_value)

        joined_option_name = self.run_cli(
            "status",
            "--lease-id",
            lease_id,
            "--tok=--status",
            "--status",
            "waiting",
        )
        self.assertEqual(joined_option_name.returncode, 5)
        self.assertEqual(
            json.loads(joined_option_name.stderr)["error"], "unauthorized"
        )

        placement_cases = (
            ("--tok", token, "state"),
            ("state", "--db", str(self.db_path), "--tok", token),
            (
                "status",
                "--lease-id",
                lease_id,
                "--status",
                "waiting",
                "--",
                "--tok",
                token,
            ),
        )
        for args in placement_cases:
            with self.subTest(placement=args):
                completed = self.run_cli(*args)
                self.assert_sensitive_usage_error(
                    completed, (token, copied_fragment)
                )

        last_valid_token_wins = self.run_cli(
            "status",
            "--lease-id",
            lease_id,
            "--tok",
            "wrong-token",
            "--toke",
            token,
            "--status",
            "waiting",
        )
        self.assertEqual(last_valid_token_wins.returncode, 0)
        last_wrong_token_wins = self.run_cli(
            "status",
            "--lease-id",
            lease_id,
            "--tok",
            token,
            "--toke",
            "wrong-token",
            "--status",
            "waiting",
        )
        self.assertEqual(last_wrong_token_wins.returncode, 5)
        self.assertEqual(
            json.loads(last_wrong_token_wins.stderr)["error"], "unauthorized"
        )

        for args in (
            ("--help", "--tok", token),
            ("status", "--help", "--tok", token),
        ):
            with self.subTest(help_args=args):
                completed = self.run_cli(*args)
                self.assertEqual(completed.returncode, 0)
                self.assertIn("usage:", completed.stdout)
                self.assertNotIn(token, completed.stdout + completed.stderr)

        tokenize = self.run_cli(
            "status",
            "--lease-id",
            lease_id,
            "--tokenize",
            token,
            "--status",
            "waiting",
        )
        payload = self.assert_json_usage_error(tokenize, "required: --token")
        self.assertNotEqual(payload["message"], "invalid command input")

    def test_token_diagnostic_detector_covers_only_token_prefix_spellings(self):
        for spelling in ("--t", "--to", "--tok", "--toke", "--token"):
            with self.subTest(spelling=spelling):
                self.assertTrue(_has_token_option((spelling, "value")))
                self.assertTrue(_has_token_option((f"{spelling}=value",)))
                self.assertTrue(_has_token_option(("--", spelling, "value")))

        for unrelated in (
            "",
            "-",
            "--",
            "-t",
            "--x",
            "--ttl-seconds",
            "--status",
            "--tokenize",
            "--tokenize=value",
            "ordinary-token-text",
        ):
            with self.subTest(unrelated=unrelated):
                self.assertFalse(_has_token_option((unrelated,)))

    def test_empty_short_punctuation_and_non_bmp_tokens_are_safe_under_strict_encodings(self):
        tokens = (
            "",
            "x",
            "!?:",
            "sentinel::/%+=punctuation::suffix",
            "sentinel-non-bmp-\U0001f409-\U0001f4a5-token-suffix",
        )
        for encoding in ("ascii", "gbk"):
            for token in tokens:
                for option in (("--token", token), (f"--token={token}",)):
                    with self.subTest(encoding=encoding, option=option[0]):
                        completed = self.run_cli_with_stream_encoding(
                            encoding, "state", *option, "--unknown=malformed"
                        )
                        self.assert_sensitive_usage_error(completed, (token,))
                        self.assertTrue(completed.stderr.isascii())
                        self.assert_token_absent(completed, token)

    def test_handoff_token_remains_queryable_and_does_not_authorize(self):
        handoff_token = "COORDINATION-LABEL-\U0001f409-verbatim"
        claimed = self.run_cli_with_stream_encoding(
            "ascii",
            "claim",
            "--owner",
            "handoff-label-owner",
            "--role",
            "runtime implementer",
            "--objective",
            "preserve the queryable handoff label",
            "--resource",
            "path:docs/handoff-label.md",
            "--handoff-token",
            handoff_token,
        )
        self.assertEqual(claimed.returncode, 0)
        payload = self.assert_single_json_object(claimed.stdout)
        self.assertEqual(payload["lease"]["handoff_token"], handoff_token)
        lease_id = payload["lease"]["lease_id"]
        authorization_token = payload["lease"]["token"]

        state = self.run_cli_with_stream_encoding("gbk", "state")
        self.assertEqual(state.returncode, 0)
        self.assertEqual(
            json.loads(state.stdout)["leases"][0]["handoff_token"], handoff_token
        )
        events = self.run_cli_with_stream_encoding("ascii", "events")
        self.assertEqual(events.returncode, 0)
        claimed_event = next(
            event
            for event in json.loads(events.stdout)["events"]
            if event["event_type"] == "lease_claimed"
        )
        self.assertEqual(claimed_event["payload"]["handoff_token"], handoff_token)
        self.assertNotIn(authorization_token, state.stdout + events.stdout)
        self.assertNotIn(authorization_token.encode("utf-8"), self.db_path.read_bytes())

        unauthorized = self.run_cli(
            "status",
            "--lease-id",
            lease_id,
            "--token",
            handoff_token,
            "--status",
            "waiting",
        )
        self.assertEqual(unauthorized.returncode, 5)
        self.assertEqual(json.loads(unauthorized.stderr)["error"], "unauthorized")

        visible_diagnostic = self.run_cli(
            "state", "--handoff-token", handoff_token
        )
        self.assert_json_usage_error(visible_diagnostic, handoff_token)

        duplicate_credential = self.run_cli(
            "state",
            "--handoff-token",
            authorization_token,
            "--token",
            authorization_token,
        )
        self.assert_sensitive_usage_error(
            duplicate_credential, (authorization_token,)
        )
        self.assert_token_absent(duplicate_credential, authorization_token)

        authorized = self.run_cli(
            "status",
            "--lease-id",
            lease_id,
            "--token",
            authorization_token,
            "--status",
            "waiting",
        )
        self.assertEqual(authorized.returncode, 0)

    def test_exact_resource_conflict_is_rejected_without_partial_lease(self):
        first = self.claim(resources=["framebuffer:local", "full_gut:local"])
        with self.assertRaises(RoomConflict) as caught:
            self.claim(
                owner="session-b",
                resources=["path:docs/design/free.md", "full_gut:local"],
            )
        conflicts = caught.exception.details["conflicts"]
        self.assertEqual(conflicts[0]["held"]["name"], "local")
        state = self.room.state(include_terminal=True)
        self.assertEqual(
            [row["lease_id"] for row in state["leases"]],
            [first["lease"]["lease_id"]],
        )
        self.assertEqual(state["recent_events"][-1]["event_type"], "claim_rejected")

    def test_parent_path_conflicts_with_child_contract_across_kinds(self):
        self.claim(resources=["path:godot/labs/skeleton_lab"])
        with self.assertRaises(RoomConflict):
            self.claim(
                owner="session-b",
                resources=["contract:godot/labs/skeleton_lab/CONTRACT.md"],
            )

    def test_sibling_paths_do_not_conflict(self):
        self.claim(resources=["path:godot/labs/skeleton_lab/screens"])
        second = self.claim(
            owner="session-b",
            resources=["path:godot/labs/skeleton_lab/tests"],
        )
        self.assertEqual(second["lease"]["owner"], "session-b")

    def test_one_owner_cannot_accumulate_a_second_role_or_objective(self):
        self.claim(resources=["path:docs/a.md"])
        with self.assertRaises(RoomConflict) as caught:
            self.claim(
                owner="session-a",
                role="independent QA/Evidence reviewer",
                objective="different objective",
                resources=["path:docs/b.md"],
            )
        self.assertEqual(
            caught.exception.details["conflicts"][0]["reason"],
            "owner_already_has_active_lease",
        )

    def test_expired_lease_is_recorded_and_resource_can_be_reclaimed(self):
        first = self.claim(resources=["capture:local"], ttl_seconds=5)
        self.clock.now += 6
        second = self.claim(owner="session-b", resources=["capture:local"])
        state = self.room.state(include_terminal=True)
        by_id = {row["lease_id"]: row for row in state["leases"]}
        self.assertEqual(by_id[first["lease"]["lease_id"]]["status"], "expired")
        self.assertEqual(by_id[second["lease"]["lease_id"]]["status"], "active")
        self.assertIn(
            "lease_expired",
            [event["event_type"] for event in state["recent_events"]],
        )

    def test_renew_release_and_token_authorization(self):
        claimed = self.claim(resources=["pr:27"])
        lease = claimed["lease"]
        with self.assertRaises(Unauthorized):
            self.room.renew(
                lease_id=lease["lease_id"], token="wrong", ttl_seconds=30
            )
        self.clock.now += 3
        renewed = self.room.renew(
            lease_id=lease["lease_id"], token=lease["token"], ttl_seconds=30
        )
        self.assertTrue(renewed["expires_at"].endswith("Z"))
        released = self.room.release(
            lease_id=lease["lease_id"],
            token=lease["token"],
            reason="handoff complete",
        )
        self.assertEqual(released["status"], "released")
        self.assertEqual(self.room.state()["leases"], [])

    def test_coordinator_can_revoke_without_lease_token(self):
        claimed = self.claim(resources=["branch:codex/example"])
        revoked = self.room.revoke(
            lease_id=claimed["lease"]["lease_id"],
            actor="root-coordinator",
            reason="exclusive lease transfer",
        )
        self.assertEqual(revoked["status"], "revoked")

    def test_status_and_broadcast_are_queryable_in_revision_order(self):
        claimed = self.claim(resources=["worktree:C:/tmp/example"])
        lease = claimed["lease"]
        changed = self.room.set_status(
            lease_id=lease["lease_id"],
            token=lease["token"],
            status="blocked",
            note="waiting for contract",
        )
        broadcast = self.room.broadcast(
            actor="session-a",
            lease_id=lease["lease_id"],
            token=lease["token"],
            level="blocker",
            message="contract owner required",
        )
        self.assertLess(changed["event_seq"], broadcast["event_seq"])
        events = self.room.events(after=changed["event_seq"])
        self.assertEqual(
            [row["event_type"] for row in events["events"]], ["broadcast"]
        )
        self.assertEqual(self.room.state()["leases"][0]["status"], "blocked")

    def test_invalid_resource_kind_and_path_traversal_fail_closed(self):
        with self.assertRaises(InvalidInput):
            self.claim(resources=["fullgut:local"])
        with self.assertRaises(InvalidInput):
            self.claim(resources=["path:../outside"])
        with self.assertRaises(InvalidInput):
            self.claim(resources=["worktree:relative/path"])

    def test_git_metadata_must_be_complete_and_match_claimed_resources(self):
        with self.assertRaises(InvalidInput):
            self.claim(baseline_sha="a" * 40)
        with self.assertRaises(InvalidInput):
            self.claim(branch="codex/unclaimed")
        with self.assertRaises(InvalidInput):
            self.claim(resources=["pr:27"], pr="28")

    def test_cli_missing_subcommand_and_claim_arguments_are_json(self):
        self.assert_json_usage_error(
            self.run_cli(), "the following arguments are required: command"
        )
        payload = self.assert_json_usage_error(
            self.run_cli("claim"), "the following arguments are required"
        )
        for flag in ("--owner", "--role", "--objective", "--resource"):
            self.assertIn(flag, payload["message"])

    def test_cli_unknown_command_invalid_choice_and_type_are_json(self):
        self.assert_json_usage_error(
            self.run_cli("unknown"), "invalid choice: 'unknown'"
        )
        token = "must-not-appear-in-parser-error"
        completed = self.run_cli(
            "status",
            "--lease-id",
            "lease-id",
            "--token",
            token,
            "--status",
            "unknown",
        )
        self.assert_sensitive_usage_error(completed, (token, "unknown"))
        self.assertNotIn(token, completed.stderr)
        self.assert_json_usage_error(
            self.run_cli("events", "--after", "not-an-integer"),
            "invalid int value: 'not-an-integer'",
        )

    def test_cli_malformed_resource_and_ttl_are_json(self):
        claim_args = (
            "claim",
            "--owner",
            "session-cli",
            "--role",
            "runtime implementer",
            "--objective",
            "invalid input regression",
        )
        self.assert_json_usage_error(
            self.run_cli(*claim_args, "--resource", "missing-kind-separator"),
            "resources use KIND:NAME syntax",
        )
        self.assert_json_usage_error(
            self.run_cli(
                *claim_args,
                "--resource",
                "path:docs/example.md",
                "--ttl-seconds",
                "0",
            ),
            "ttl_seconds must be in",
        )

    def test_cli_help_is_the_documented_text_exception(self):
        completed = self.run_cli("--help")
        self.assertEqual(completed.returncode, 0)
        self.assertIn("usage:", completed.stdout)
        self.assertEqual(completed.stderr, "")

        token = "help-must-not-echo-this-token"
        for args in (
            ("--help", "--token", token),
            ("status", "--token", token, "--help"),
        ):
            with self.subTest(args=args):
                completed = self.run_cli(*args)
                self.assertEqual(completed.returncode, 0)
                self.assertIn("usage:", completed.stdout)
                self.assertNotIn(token, completed.stdout + completed.stderr)

    def test_cli_existing_directory_db_is_one_database_error_json(self):
        secret = "must-not-appear-in-database-error"
        directory_db = Path(self.tempdir.name) / secret
        directory_db.mkdir()
        completed = self.run_cli_with_db(directory_db, "init")
        self.assert_json_runtime_error(
            completed,
            "database_error",
            "coordination room database operation failed",
        )
        self.assertNotIn(secret, completed.stderr)

    def test_cli_db_below_regular_file_is_one_filesystem_error_json(self):
        parent_file = Path(self.tempdir.name) / "not-a-directory"
        parent_file.write_text("block database creation", encoding="utf-8")
        completed = self.run_cli_with_db(parent_file / "room.sqlite3", "init")
        self.assert_json_runtime_error(
            completed,
            "filesystem_error",
            "coordination room filesystem operation failed",
        )

    def test_cli_fault_injected_runtime_error_is_redacted_json(self):
        secret = "must-not-appear-in-runtime-error"
        completed = self.run_fault_injected_cli(f"RuntimeError({secret!r})")
        self.assert_json_runtime_error(
            completed,
            "internal_error",
            "unexpected coordination room failure",
        )
        self.assertNotIn(secret, completed.stderr)

    def test_cli_fault_injected_os_and_value_errors_are_stable_json(self):
        cases = (
            (
                "OSError('must-not-appear-from-os-error')",
                "filesystem_error",
                "coordination room filesystem operation failed",
            ),
            (
                "ValueError('must-not-appear-from-value-error')",
                "setup_error",
                "coordination room setup failed",
            ),
        )
        for expression, error, message in cases:
            with self.subTest(error=error):
                completed = self.run_fault_injected_cli(expression)
                self.assert_json_runtime_error(completed, error, message)
                self.assertNotIn("must-not-appear", completed.stderr)

    def test_main_does_not_swallow_process_control_exceptions(self):
        for exception in (KeyboardInterrupt(), SystemExit(23)):
            with self.subTest(exception=type(exception).__name__):
                with patch.object(
                    CoordinationRoom, "state", side_effect=exception
                ):
                    with self.assertRaises(type(exception)):
                        main(["--db", str(self.db_path), "init"])

    def test_two_processes_racing_for_one_resource_have_one_winner(self):
        script = Path(__file__).resolve().parents[1] / "coordination_room.py"
        base = [
            sys.executable,
            str(script),
            "--db",
            str(self.db_path),
            "claim",
            "--role",
            "runtime implementer",
            "--objective",
            "race test",
            "--resource",
            "git_integration:main",
        ]
        processes = [
            subprocess.Popen(
                base + ["--owner", owner],
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
                encoding="utf-8",
            )
            for owner in ("race-a", "race-b")
        ]
        results = [
            process.communicate(timeout=20) + (process.returncode,)
            for process in processes
        ]
        self.assertEqual(sorted(result[2] for result in results), [0, 3])
        success = json.loads(next(result[0] for result in results if result[2] == 0))
        failure = json.loads(next(result[1] for result in results if result[2] == 3))
        self.assertTrue(success["ok"])
        self.assertEqual(failure["error"], "conflict")
        self.assertEqual(len(self.room.state()["leases"]), 1)


if __name__ == "__main__":
    unittest.main()
