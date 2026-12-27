"""Small, offline regression cases for the foreground Bevy launcher."""
from __future__ import annotations

from contextlib import redirect_stdout
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import unittest
from unittest import mock

from tools import bevy_guard as guard
from tools import bevy_capture as capture
from tools import bevy_continuity as continuity
from tools import bevy_storage as storage

if os.name == "nt":
    import ctypes as ct
    from tools import bevy_windows_job as job


def python(code, *args):
    return [sys.executable, "-I", "-B", "-S", "-X", "utf8", "-c", code, *args]


@unittest.skipUnless(os.name == "nt", "Windows job objects")
class WindowsOwnership(unittest.TestCase):
    def setUp(self):
        guard.require_executable(Path(sys.executable))
        scratch = guard.resolve_temp_dir()
        scratch.mkdir(parents=True, exist_ok=True)
        self.temp = tempfile.TemporaryDirectory(prefix="bevy-guard-", dir=scratch)
        self.addCleanup(self.temp.cleanup)
        self.file = Path(self.temp.name) / "清河 guard.txt"

    def test_status_limits_quoting_and_explicit_stdio(self):
        code = """
import ctypes as c, pathlib, sys
k = c.WinDLL('kernel32')
m, s = c.c_size_t(), c.c_size_t()
assert k.GetProcessAffinityMask(c.c_void_p(-1), c.byref(m), c.byref(s))
assert m.value.bit_count() == 1
assert k.GetPriorityClass(c.c_void_p(-1)) == 0x4000
assert sys.stdin.read(1) == ''
pathlib.Path(sys.argv[1]).write_text('|'.join(sys.argv[2:]), encoding='utf8')
sys.exit(37)
"""
        args = ['白 "雪"', '--', 'a b', '-q:v', 'end\\', '']
        rc = job.run(python(code, str(self.file), *args), 8, 256)
        self.assertEqual(rc, 37)
        self.assertEqual(self.file.read_text(encoding="utf8"), "|".join(args))

    def test_cpu_budget_obeys_parent_and_does_not_use_adjacent_siblings(self):
        pick = job._affinity_limit
        self.assertEqual(pick(0xffffffff, 0xffffffff, 1), 1 << 24)
        self.assertEqual(pick(0xffffffff, 0xffffffff, 4), 0x55000000)
        self.assertEqual(pick(0xff, 0xff, 4), 0x5)
        self.assertEqual(pick(0b11000, 0xffff, 3), 0b1000)
        for bad in [0, 5, True, 1.2]:
            with self.assertRaises(ValueError):
                pick(3, 3, bad)
        with self.assertRaises(ValueError):
            pick(0, 0xffff, 1)

    def test_pressure_distinguishes_bursts_and_sustained_load(self):
        ram = [3000]

        def memory(out):
            value = ct.cast(out, ct.POINTER(job._Memory)).contents
            value.free = 2000 << 20
            value.remaining = ram[0] << 20
            return True

        ticks = [(0, 0), (60, 100), (150, 200), (205, 300), (265, 400),
                 (289, 500), (389, 600), (489, 700)]
        with mock.patch.object(job, "_ticks", side_effect=ticks), mock.patch.object(job, "_memory", memory):
            meter = job._Pressure(256)
            self.assertEqual([meter.sample() for _ in range(6)],
                             [False, False, False, True, True, False])
            ram[0] = 1024
            self.assertTrue(meter.sample())
            self.assertAlmostEqual(meter.peak_cpu, 76.)
            self.assertEqual((meter.min_free, meter.min_commit), (2000, 1024))

    def test_pressure_reduces_live_job_and_does_not_widen_caller(self):
        def mask():
            owned, system = job.SIZE(), job.SIZE()
            job._check(job._affinity(job.w.HANDLE(-1), ct.byref(owned), ct.byref(system)))
            return owned.value, system.value

        parent = mask()
        start = job._affinity_limit(*parent, 2)
        one = job._affinity_limit(*parent, 1)
        code = """
import ctypes as c, sys, time
k = c.windll.kernel32
m, s = c.c_size_t(), c.c_size_t()
def mask():
    assert k.GetProcessAffinityMask(c.c_void_p(-1), c.byref(m), c.byref(s))
    return m.value
assert mask() == int(sys.argv[1])
until = time.monotonic()+5.
while mask() != int(sys.argv[2]) and time.monotonic()<until:
    time.sleep(.10)
assert mask() == int(sys.argv[2])
assert k.GetPriorityClass(c.c_void_p(-1)) == 0x4000
"""
        # Generate the signal in the supervisor. Never load the host as
        # a way to force the fallback during a test.
        with mock.patch.object(job, "_ticks", side_effect=[(0, 0), (90, 100), (92, 200)]), \
                mock.patch.object(job._Pressure, "summary", return_value="synthetic pressure test"):
            rc = job.run(python(code, str(start), str(one)), 12, 256, logical_cpus=2)
        self.assertEqual(rc, 0)
        self.assertEqual(mask(), parent)

    def assert_exited(self, pid):
        handle = job._open(0x100000, False, pid)
        if not handle:
            self.assertEqual(ct.get_last_error(), 87)  # process object gone
            return
        try:
            self.assertEqual(job._wait(1, (job.w.HANDLE * 1)(handle), False, 2000), 0)
        finally:
            job._close(handle)

    def descendants(self, wait):
        code = """
import pathlib, subprocess, sys, time
p = subprocess.Popen([sys.executable, '-I', '-B', '-S', '-c', 'import time;time.sleep(10)'])
pathlib.Path(sys.argv[1]).write_text(str(p.pid))
time.sleep(float(sys.argv[2]))
"""
        return python(code, str(self.file), str(wait))

    def test_stalled_capture_callback_reaps_its_job(self):
        def stall(now, members):
            self.assertTrue(now > 0)
            self.assertIn(Path(sys.executable), [Path(path) for path in members()])
            if not self.file.exists():
                return
            raise TimeoutError("no first frame")

        with self.assertRaisesRegex(TimeoutError, "no first frame"):
            job.run(self.descendants(10), 8, 256, progress=stall)
        self.assert_exited(int(self.file.read_text()))

    def test_deadline_ends_only_owned_processes(self):
        # This unrelated sentinel is outside the inner job and must survive it.
        sentinel = subprocess.Popen(python("import sys; sys.stdin.read()"), stdin=subprocess.PIPE)
        try:
            with self.assertRaises(TimeoutError):
                job.run(self.descendants(10), 2.5, 256)
            self.assert_exited(int(self.file.read_text()))
            self.assertIsNone(sentinel.poll())
        finally:
            sentinel.stdin.close()
            sentinel.wait(timeout=8)

    def test_success_with_a_leftover_child_is_rejected(self):
        with self.assertRaisesRegex(RuntimeError, "live descendants"):
            job.run(self.descendants(0), 8, 256)
        self.assert_exited(int(self.file.read_text()))

    def test_verified_helper_is_reaped_and_basename_match_is_insufficient(self):
        wrong = self.file.parent / Path(sys.executable).name
        with self.assertRaisesRegex(RuntimeError, "live descendants"):
            job.run(self.descendants(0), 8, 256, linker_helper=wrong)
        self.assert_exited(int(self.file.read_text()))
        self.assertEqual(job.run(self.descendants(0), 8, 256, linker_helper=sys.executable), 0)
        self.assert_exited(int(self.file.read_text()))

    def test_parent_exit_aborts_command(self):
        # Synchronize parent exit after child writes its grandchild PID so heavy CPU load
        # cannot starve child startup before the parent exits.
        parent_code = (
            "import pathlib, sys, time; p = pathlib.Path(sys.argv[1]); "
            "end = time.monotonic() + 5.0\n"
            "while not p.exists() and time.monotonic() < end: time.sleep(0.02)\n"
            "time.sleep(0.15)\n"
        )
        parent = subprocess.Popen(python(parent_code, str(self.file)))
        try:
            with self.assertRaisesRegex(RuntimeError, "launcher exited"):
                job.run(self.descendants(10), 8, 256, parent_pid=parent.pid)
        finally:
            parent.wait(timeout=8)
        self.assert_exited(int(self.file.read_text()))

    def test_abrupt_supervisor_exit_closes_its_job(self):
        code = """
import sys, os
sys.path.insert(0, os.getcwd())
from tools.bevy_windows_job import run
run(sys.argv[1:], 12, 256)
"""
        owner = subprocess.Popen(python(code, *self.descendants(10)), cwd=guard.REPO)
        try:
            deadline = time.monotonic() + 8
            while not self.file.exists() and time.monotonic() < deadline:
                time.sleep(0.03)
            self.assertTrue(self.file.exists())
        finally:
            if owner.poll() is None:
                owner.kill()
            owner.wait(timeout=8)
        self.assert_exited(int(self.file.read_text()))

    def test_reject_unsafe_launch_before_creating_child(self):
        for path in (r"C:\blocked", r"\\server\share", r"E:\x\..\y", r"E:x", r"E:\bad:stream"):
            with self.subTest(path=path), self.assertRaises(ValueError):
                guard.checked(Path(path))
        for path in (r"\\server\share\tool.exe", r"E:\x\..\tool.exe", r"E:tool.exe"):
            with self.subTest(exe_path=path), self.assertRaises(ValueError):
                guard.checked_executable(Path(path))
        with self.assertRaises(ValueError):
            job.run(["cargo.exe"], 1, 256)
        for t, m in ((0, 256), (90000, 256), (1, 0), (1, 9999999)):
            with self.assertRaises(ValueError):
                job.run(self.descendants(1), t, m)
        self.assertFalse(self.file.exists())

    def test_capture_backend_only_defaults_for_recording(self):
        fake_bin = Path(self.temp.name) / "fake_bin"
        fake_bin.mkdir()
        for name in ("cargo.exe", "rustc.exe", "ffmpeg.exe", "ffprobe.exe"):
            (fake_bin / name).write_bytes(b"stub")
        with mock.patch.dict(os.environ, {
            "JIANGHU_RUST_BIN": str(fake_bin),
            "JIANGHU_FFMPEG": str(fake_bin / "ffmpeg.exe"),
            "JIANGHU_FFPROBE": str(fake_bin / "ffprobe.exe"),
            "JIANGHU_TEMP": str(Path(self.temp.name) / "t"),
        }):
            guard.configure("adapter from test")
            os.environ.pop("WGPU_BACKEND", None)
            guard.command("cargo", ["run", "--", "--play"])
            self.assertNotIn("WGPU_BACKEND", os.environ)
            args = ["run", "--", "--record", "capture.mp4"]
            guard.command("cargo", args)
            self.assertEqual(os.environ["WGPU_BACKEND"], "vulkan")
            os.environ["WGPU_BACKEND"] = "dx12"
            guard.command("cargo", args)
            self.assertEqual(os.environ["WGPU_BACKEND"], "dx12")

    def test_direct_cargo_defaults_are_serial_and_overridable(self):
        import re

        config = guard.REPO / ".cargo" / "config.toml"
        try:
            import tomllib  # Python 3.11+
        except ModuleNotFoundError:
            text = config.read_text(encoding="utf-8")
            self.assertRegex(text, r"(?ms)^\[build\].*?^\s*jobs\s*=\s*1\b")
            self.assertRegex(text, r'(?ms)^\[env\].*?^\s*RUST_TEST_THREADS\s*=\s*"1"')
            return
        with config.open("rb") as stream:
            settings = tomllib.load(stream)
        self.assertEqual(settings["build"]["jobs"], 1)
        self.assertEqual(settings["env"]["RUST_TEST_THREADS"], "1")

    def test_environment_is_bounded_and_off_system_drive(self):
        fake_bin = Path(self.temp.name) / "fake_env_bin"
        fake_bin.mkdir()
        for name in ("cargo.exe", "rustc.exe", "ffmpeg.exe", "ffprobe.exe", "blender.exe"):
            (fake_bin / name).write_bytes(b"stub")
        with mock.patch.dict(os.environ, {
            "RUSTC_WRAPPER": r"C:\injected",
            "RAYON_NUM_THREADS": "64",
            "JIANGHU_RUST_BIN": str(fake_bin),
            "JIANGHU_FFMPEG": str(fake_bin / "ffmpeg.exe"),
            "JIANGHU_FFPROBE": str(fake_bin / "ffprobe.exe"),
            "BLENDER_EXE": str(fake_bin / "blender.exe"),
            "JIANGHU_TEMP": str(Path(self.temp.name) / "env_temp"),
        }):
            guard.configure("adapter from test")
            for key in ("CARGO_BUILD_JOBS", "RUST_TEST_THREADS", "RAYON_NUM_THREADS",
                        "NUMBER_OF_PROCESSORS", "OPENBLAS_NUM_THREADS", "OMP_NUM_THREADS"):
                self.assertEqual(os.environ[key], "1")
            self.assertNotIn("RUSTC_WRAPPER", os.environ)
            # All writable/cache/build/temp paths MUST stay strictly off system drive C:
            for key in ("HOME", "USERPROFILE", "LOCALAPPDATA", "APPDATA", "TEMP", "TMP",
                        "TMPDIR", "CARGO_HOME", "CARGO_TARGET_DIR", "RUSTUP_HOME",
                        "CUDA_CACHE_PATH", "DXVK_STATE_CACHE_PATH"):
                guard.checked(Path(os.environ[key]))
            for item in os.environ["PATH"].split(os.pathsep):
                guard.checked_executable(Path(item))
            self.assertEqual(os.environ["WGPU_ADAPTER_NAME"], "adapter from test")
            self.assertEqual(guard.find_blender(), fake_bin / "blender.exe")
            self.assertEqual(guard.command("blender", ["--version"])[0], str(fake_bin / "blender.exe"))
            with mock.patch.dict(os.environ, {"JIANGHU_FFMPEG": r"\\server\share\ffmpeg.exe"}):
                with self.assertRaises(ValueError):
                    guard.command("ffmpeg", ["input", "output"])
            with mock.patch.dict(os.environ, {"JIANGHU_FFMPEG": str(fake_bin / "missing_ffmpeg.exe")}):
                with self.assertRaises(FileNotFoundError):
                    guard.command("ffmpeg", ["input", "output"])

    def test_resolve_temp_dir_never_returns_system_drive_c(self):
        with mock.patch.dict(os.environ, {"TEMP": r"C:\Users\Administrator\AppData\Local\Temp", "TMP": r"C:\Temp"}, clear=False):
            os.environ.pop("JIANGHU_TEMP", None)
            resolved = guard.resolve_temp_dir()
            self.assertNotEqual(resolved.drive.upper(), guard.SYSTEM_DRIVE)
            guard.checked(resolved)

    def test_find_ffmpeg_pair_prefers_e_drive_over_c_drive_path(self):
        """Regression (#169): E:/H: FFmpeg MUST beat a C: PATH binary (e.g. Jellyfin-FFmpeg)."""
        from tools.art import tool_paths as tp

        e_bin = Path(self.temp.name) / "e_kit_bin"
        e_bin.mkdir()
        e_ff = e_bin / "ffmpeg.exe"
        e_fp = e_bin / "ffprobe.exe"
        e_ff.write_bytes(b"stub-e-ffmpeg")
        e_fp.write_bytes(b"stub-e-ffprobe")

        c_fake_ff = Path(r"C:\FakeProgramFiles\Jellyfin-FFmpeg\ffmpeg.exe")
        c_fake_fp = Path(r"C:\FakeProgramFiles\Jellyfin-FFmpeg\ffprobe.exe")

        orig_is_valid = tp._is_valid_file

        def fake_is_valid(cand):
            if cand is not None and str(cand).lower() in (
                str(c_fake_ff).lower(),
                str(c_fake_fp).lower(),
            ):
                return Path(cand)
            return orig_is_valid(cand)

        env_clean = {k: v for k, v in os.environ.items() if k not in ("JIANGHU_FFMPEG", "JIANGHU_FFPROBE")}
        env_clean["PATH"] = f"{c_fake_ff.parent}{os.pathsep}{e_bin}"

        with (
            mock.patch.dict(os.environ, env_clean, clear=True),
            mock.patch.object(tp, "_iter_validation_roots", return_value=[]),
            mock.patch.object(tp, "_path_entries_for_exe", side_effect=lambda n: [c_fake_ff if n == "ffmpeg" else c_fake_fp, e_ff if n == "ffmpeg" else e_fp]),
            mock.patch.object(tp, "_is_valid_file", side_effect=fake_is_valid),
            mock.patch.object(tp.shutil, "which", side_effect=lambda n: str(c_fake_ff if n == "ffmpeg" else c_fake_fp)),
        ):
            ff, fp = guard.find_ffmpeg_pair()
            self.assertEqual(ff, e_ff)
            self.assertEqual(fp, e_fp)
            self.assertNotEqual(ff.drive.upper(), guard.SYSTEM_DRIVE)


@unittest.skipUnless(os.name == "nt", "Windows launcher")
class Publication(unittest.TestCase):
    def setUp(self):
        scratch = guard.resolve_temp_dir()
        scratch.mkdir(parents=True, exist_ok=True)
        self.temp = tempfile.TemporaryDirectory(prefix="bevy-publish-", dir=scratch)
        self.addCleanup(self.temp.cleanup)
        self.folder = Path(self.temp.name) / "清河 frames"
        self.folder.mkdir()
        self.video = Path(self.temp.name) / "front.mp4"
        self.video.write_bytes(b"original")
        self.trace = self.folder / capture.TRACK
        self.trace.write_bytes(b"previous")
        self.unrelated = self.folder / "my-notes.txt"
        self.unrelated.write_bytes(b"stay")
        self.command = ["cargo", "--", "--record", str(self.video),
                        "--frames-dir", str(self.folder), "--track-log", str(self.trace)]

    def emit(self, args):
        target = Path(args[args.index("--record") + 1])
        folder = Path(args[args.index("--frames-dir") + 1])
        self.assertNotEqual(target, self.video)
        self.assertNotEqual(folder, self.folder)
        if "--track-log" in args:
            self.assertEqual(Path(args[args.index("--track-log") + 1]), folder / capture.TRACK)
        target.write_bytes(b"movie")
        for name in capture.SIDECARS:
            (folder / name).write_bytes(b"generated")
        (folder / capture.TRACK).write_bytes(b'{"frame":0,"keyframe":"m97_00"}\n{"frame":1}\n')
        (folder / "m97_00.png").write_bytes(b"frame")
        return 0

    def assert_preserved(self):
        self.assertEqual(self.video.read_bytes(), b"original")
        self.assertEqual(self.trace.read_bytes(), b"previous")
        self.assertEqual(self.unrelated.read_bytes(), b"stay")
        self.assertFalse((self.folder / "showcase_audio.wav").exists())
        self.assertFalse((self.folder / "m97_00.png").exists())
        self.assertFalse(list(self.folder.glob(".jianghu-run-*")))
        self.assertFalse(list(self.video.parent.glob(".jianghu-run-*")))

    def test_capture_deadline_excludes_compilation_and_previous_takes(self):
        def stall(command):
            trace = Path(command[command.index("--track-log") + 1])
            client = trace.parent / 'release' / 'jianghu_client.exe'
            watch = capture.CaptureProgress(trace, (client,))
            watch(0., lambda: [])
            # Same basename, wrong path.
            watch(500., lambda: [str(trace.parent / client.name)])
            watch(900., lambda: [str(client)])
            watch(974., self.fail)
            watch(975., self.fail)

        with self.assertRaisesRegex(TimeoutError, "plugin startup"):
            capture.record(self.command, stall)
        self.assert_preserved()

    def test_progress_follows_trace_growth_until_mux(self):
        def slow(command):
            trace = Path(command[command.index("--track-log") + 1])
            client = trace.parent / 'jianghu_client.exe'
            watch = capture.CaptureProgress(trace, (client,))
            watch(0., lambda: [str(client)])
            trace.touch()
            watch(70., self.fail)
            watch(189., self.fail)
            trace.write_bytes(b'a')
            watch(190., self.fail)
            trace.write_bytes(b'ab')
            watch(292., self.fail)
            watch(492., self.fail)  # native mux and validation budget
            with self.assertRaisesRegex(TimeoutError, "trace at 2 bytes"):
                watch(532., self.fail)
            trace.unlink()
            watch(533., self.fail)

        with self.assertRaisesRegex(RuntimeError, "disappeared"):
            capture.record(self.command, slow)
        self.assert_preserved()

    def test_publish_and_replace_exact_files_with_and_without_explicit_log(self):
        for args in (self.command, self.command[:-2]):
            self.assertEqual(capture.record(args, self.emit), 0)
            self.assertEqual(self.video.read_bytes(), b"movie")
            self.assertEqual(capture.keyframes(self.trace), (2, {"m97_00.png"}))
            self.assertEqual(self.unrelated.read_bytes(), b"stay")
            self.assertFalse(list(self.folder.glob(".jianghu-run-*")))

    def test_nonzero_and_interruption_preserve_the_whole_previous_set(self):
        def interrupt(args):
            self.emit(args)
            raise KeyboardInterrupt

        self.assertEqual(capture.record(self.command, lambda a: self.emit(a) or 19), 19)
        self.assert_preserved()
        with self.assertRaises(KeyboardInterrupt):
            capture.record(self.command, interrupt)
        self.assert_preserved()

    def test_late_publish_error_restores_already_replaced_files(self):
        original = Path.rename
        def fail_movie(src, dest):
            if src.name == "capture.mp4":
                raise PermissionError("destination locked")
            return original(src, dest)
        with mock.patch.object(Path, "rename", fail_movie), self.assertRaises(PermissionError):
            capture.record(self.command, self.emit)
        self.assert_preserved()

    def test_stale_keyframes_are_never_silently_included_or_removed(self):
        stale = self.folder / "m97_01.png"
        stale.write_bytes(b"longer-run")
        with self.assertRaisesRegex(ValueError, "extra keyframes"):
            capture.record(self.command, self.emit)
        self.assert_preserved()
        self.assertEqual(stale.read_bytes(), b"longer-run")

    def test_missing_frame_gap_duplicate_and_invalid_stem_are_rejected(self):
        for record in (b'{"frame":0,"keyframe":"missing"}\n', b'{"frame":1}\n',
                       b'{"frame":0,"keyframe":"../other"}\n', b'{"frame":0}\n',
                       b'{"frame":false,"keyframe":"m97_00"}\n',
                       b'{"frame":0,"keyframe":"m97_00"}',
                       b'{"frame":0,"keyframe":"key"}\n{"frame":1,"keyframe":"key"}\n'):
            def tamper(args):
                self.emit(args)
                Path(args[-1]).write_bytes(record)
                return 0
            with self.subTest(record=record), self.assertRaises(ValueError):
                capture.record(self.command, tamper)
            self.assert_preserved()


class Continuity(unittest.TestCase):
    def setUp(self):
        self.rows = []
        self.luma = []
        keys = {f: f"m97_{j:02}" for j, f in enumerate([*range(0, 700, 50), 829, 882])}
        for f in range(900):
            self.rows.append(dict(frame=f, keyframe=keys.get(f), cam_y=2, cam_z=0,
                                  cam_x=10 if 790 <= f < 856 else 0))
            self.luma.append(f"frame:{f} pts:{f}\nlavfi.signalstats.YDIF={55 if f == 840 else 0}\n")

    def check_edit(self):
        trace = io.StringIO("".join(json.dumps(r) + "\n" for r in self.rows))
        output = io.StringIO()
        with redirect_stdout(output):
            continuity.inspect(trace, io.StringIO("".join(self.luma)))
        return output.getvalue()

    def test_real_cuts_are_allowed_and_luma_is_only_a_review_pointer(self):
        summary = self.check_edit()
        self.assertIn("899 decoded pairs", summary)
        self.assertIn("max YDIF 55.0000 at 840", summary)

    def test_legacy_cut_between_keyframes_is_rejected(self):
        for row in self.rows[840:856]:
            row["cam_x"] = 0
        with self.assertRaisesRegex(ValueError, "camera jumped .* frame 840"):
            self.check_edit()

    def test_motion_rejects_clock_drift_and_idle_during_real_travel(self):
        for f, row in enumerate(self.rows):
            row.update(tick=2 * (f + 1), animation_dt_s=1 / 30)
            if 790 <= f <= 855:
                row["regional_animation"] = [
                    dict(id=27, x_mm=5000, z_mm=f * 56, walk=True, weight=1.0, seek_s=f % 30 / 30)
                ]
        self.assertIn("walk 65", self.check_edit())
        self.rows[800]["animation_dt_s"] = 0.25
        with self.assertRaisesRegex(ValueError, "time disagrees .* 800"):
            self.check_edit()
        self.rows[800]["animation_dt_s"] = 1 / 30
        self.rows[831]["regional_animation"][0]["walk"] = False
        with self.assertRaisesRegex(ValueError, "resident 27 .* frame 831"):
            self.check_edit()
        actor = self.rows[831]["regional_animation"][0]
        actor["walk"] = True
        for key, value, problem in (("walk", None, "missing bound gait"),
                                    ("weight", 0.0, "inactive walk"),
                                    ("weight", float("nan"), "invalid clip"),
                                    ("seek_s", self.rows[830]["regional_animation"][0]["seek_s"],
                                     "inactive walk"),
                                    ("id", 26, "roster changed")):
            saved, actor[key] = actor[key], value
            with self.subTest(key=key, value=value), self.assertRaisesRegex(ValueError, problem):
                self.check_edit()
            actor[key] = saved
        self.rows[810].pop("regional_animation")
        with self.assertRaisesRegex(ValueError, "missing West Lake residents"):
            self.check_edit()

    def test_reject_invalid_trace_timing_and_incomplete_or_extra_decodes(self):
        for f, key, value in ((17, "frame", 16), (829, "keyframe", None), (841, "cam_y", float("nan"))):
            row = self.rows[f]
            saved, row[key] = row[key], value
            with self.subTest(f=f), self.assertRaises(ValueError):
                self.check_edit()
            row[key] = saved
        last = self.luma.pop()
        with self.assertRaisesRegex(ValueError, "decoded frame 899"):
            self.check_edit()
        self.luma.extend((last, last))
        with self.assertRaisesRegex(ValueError, "extra decoded"):
            self.check_edit()


@unittest.skipUnless(os.name == "nt", "Windows launcher")
class StorageFixtures(unittest.TestCase):
    def setUp(self):
        base = guard.resolve_temp_dir()
        base.mkdir(parents=True, exist_ok=True)
        self.temp = tempfile.TemporaryDirectory(prefix="bevy-storage-test-", dir=base)
        self.addCleanup(self.temp.cleanup)
        self.repo = Path(self.temp.name)
        self.cache = self.repo / "test-temp"
        self.cache.mkdir()
        self.cutoff = time.time() - 24 * 3600

    def old(self, path):
        path.parent.mkdir(exist_ok=True, parents=True)
        path.write_bytes(b"old")
        os.utime(path, (self.cutoff - 1000, self.cutoff - 1000))
        return path

    def test_dry_run_and_cutoff_only_affect_old_fixture_files(self):
        old = self.old(self.cache / "nested" / "old")
        new = self.cache / "new"
        new.write_bytes(b"new")
        self.assertEqual(storage.inspect(self.cache), (6, 0))
        self.assertEqual(storage.inspect(self.cache, cutoff=self.cutoff), (6, 3))
        self.assertTrue(old.exists())
        self.assertEqual(storage.inspect(self.cache, cutoff=self.cutoff, dry_run=False), (6, 3))
        self.assertFalse(old.exists())
        self.assertTrue(old.parent.is_dir())
        self.assertEqual(new.read_bytes(), b"new")

    def test_fixtures_only_preserve_review_paths_and_require_explicit_switches(self):
        scratch = self.old(self.cache / "scratch")
        incremental = self.old(self.repo / "rust/target/debug/incremental/build")
        keep = self.old(self.repo / "rust/target/debug/review_only")
        stray = self.old(self.repo / "tmp_probe_check")
        deep = self.old(self.repo / "a/b/c/tmp_probe_deep")
        with mock.patch.object(storage, "REPO", self.repo), mock.patch.object(storage, "TEMP", self.cache), \
                mock.patch("builtins.print"), mock.patch.object(storage.shutil, "disk_usage", return_value=mock.Mock(free=1024)):
            storage.main("DiskAudit", "1", "False", "True", "True")
            storage.main("CleanStale", "1", "True", "True", "True")
            self.assertTrue(all(path.exists() for path in [incremental, keep, scratch, stray, deep]))
            storage.main("CleanStale", "1", "False", "False", "False")
            self.assertFalse(scratch.exists())
            self.assertTrue(incremental.exists() and stray.exists())
            storage.main("CleanStale", "1", "False", "True", "True")
            self.assertFalse(incremental.exists() or stray.exists())
            self.assertTrue(keep.exists() and deep.exists())

    def test_even_old_interrupted_capture_directories_are_preserved(self):
        backup = self.old(self.cache / ".jianghu-run-abc" / "previous-track_log.jsonl")
        unfinished = self.old(self.cache / ".jianghu-capture-999-1" / "video.mp4")
        self.assertEqual(storage.inspect(self.cache, cutoff=self.cutoff, dry_run=False), (0, 0))
        self.assertTrue(backup.exists() and unfinished.exists())


if __name__ == "__main__":
    unittest.main()
