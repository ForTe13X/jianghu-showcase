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
from tools import staged_files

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

    def test_checks_share_a_cpu_only_when_there_is_no_free_slot(self):
        hint = "Local\\Jianghu.Test." + self.file.parent.name + "."
        mask = 0xffffffff

        def place(stack, budget, allowed=mask):
            return job._placement(stack, allowed, mask, budget)

        with mock.patch.object(job, "_CPU_HINT", hint), job.ExitStack() as outer:
            self.assertEqual(place(outer, 1)[:2], (1 << 24, 1 << 24))
            with job.ExitStack() as build:
                pair, first, spare = place(build, 2)
                self.assertEqual((pair, first), (0x14000000, 1 << 26))
                self.assertEqual(place(outer, 4)[:2], (1 << 30, 1 << 30))
                # The narrower parent leaves no alternative.
                self.assertEqual(place(outer, 1, 1 << 28)[0], 1 << 28)
                spare.close()
                self.assertEqual(place(outer, 1)[0], 1 << 28)
            self.assertEqual(place(outer, 1)[0], 1 << 26)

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

        def enclosing_limit():
            member = job.w.BOOL()
            job._check(job._in_job(job.w.HANDLE(-1), None, ct.byref(member)))
            if member.value:
                limits = job._Limits()
                job._check(job._query_job(None, 9, ct.byref(limits), ct.sizeof(limits), None))
                if limits.basic.flags & 0x10:  # JOB_OBJECT_LIMIT_AFFINITY
                    return limits.basic.affinity
            return None

        outside = enclosing_limit()
        parent = mask()
        start = job._affinity_limit(*parent, 2)
        one = job._affinity_limit(*parent, 1)
        # First observe what Windows actually applied. A very busy host
        # can delay the child past the first (three second) sample.
        applied = []
        reduced = self.file.with_suffix(".limited")
        original = job._set_job

        def set_limits(handle, kind, data, size):
            result = original(handle, kind, data, size)
            if result and kind == 9:
                actual = job._Limits()
                job._check(job._query_job(handle, 9, ct.byref(actual), ct.sizeof(actual), None))
                self.assertTrue(actual.basic.flags & 0x10)
                applied.append(actual.basic.affinity)
                if applied[-1] == one:
                    reduced.touch()
            return result

        def ticks():
            idle = total = 0
            while True:
                yield idle, total
                # Do not send synthetic pressure before the child has
                # measured its effective starting mask.
                idle += 2 if self.file.is_file() else 90
                total += 100

        code = """
import ctypes as c, os, sys, time
k = c.windll.kernel32
m, s = c.c_size_t(), c.c_size_t()
def mask():
    assert k.GetProcessAffinityMask(c.c_void_p(-1), c.byref(m), c.byref(s))
    return m.value
initial = mask()
with open(sys.argv[1], "w", encoding="ascii") as ready:
    ready.write(str(initial))
until = time.monotonic()+5.
while not os.path.isfile(sys.argv[3]) and time.monotonic()<until:
    time.sleep(.10)
assert os.path.isfile(sys.argv[3])
assert mask() == int(sys.argv[2])
assert k.GetPriorityClass(c.c_void_p(-1)) == 0x4000
"""
        # Isolate the synthetic load from any real jobs on this desktop.
        hint = "Local\\Jianghu.Test." + self.file.parent.name + "."
        with mock.patch.object(job, "_CPU_HINT", hint), \
                mock.patch.object(job, "_ticks", side_effect=ticks()), \
                mock.patch.object(job, "_set_job", side_effect=set_limits), \
                mock.patch.object(job._Pressure, "summary", return_value="synthetic pressure test"):
            rc = job.run(python(code, str(self.file), str(one), str(reduced)), 12, 256, logical_cpus=2)
        self.assertEqual(rc, 0)
        initial = int(self.file.read_text(encoding="ascii"))
        self.assertEqual(applied, [one] if applied[0] == one else [start, one])
        # Verify/GuardCheck can itself be reduced by real host pressure
        # while this nested job tests a synthetic signal. Only an observed
        # change to the enclosing job can authorize that exact reduction.
        final = mask()
        limit = enclosing_limit()
        if final != parent and limit != outside:
            self.assertEqual((outside, limit), (parent[0], one))
            self.assertLess(one.bit_count(), parent[0].bit_count())
            self.assertEqual(final, (one, parent[1]))
            self.assertIn(initial, (applied[0], one))
        else:
            self.assertEqual(final, parent)
            self.assertEqual(applied[0], start)
            self.assertEqual(initial, start)

    def assert_exited(self, pid):
        handle = job._open(0x100000, False, pid)
        if not handle:
            self.assertEqual(ct.get_last_error(), 87)  # process object gone
            return
        try:
            self.assertEqual(job._wait(1, (job.w.HANDLE * 1)(handle), False, 2000), 0)
        finally:
            job._close(handle)

    def descendants(self, wait, child=sys.executable):
        code = """
import os, subprocess, sys, time
p = subprocess.Popen([sys.argv[3], '-I', '-B', '-S', '-c', 'import time;time.sleep(10)'])
with open(sys.argv[1]+'.tmp', 'w', encoding='ascii') as f:
    f.write(str(p.pid))
os.replace(sys.argv[1]+'.tmp', sys.argv[1])
time.sleep(float(sys.argv[2]))
"""
        return python(code, str(self.file), str(wait), str(child))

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

    def test_helper_identity_does_not_require_an_msvc_environment_override(self):
        root = Path(self.temp.name) / "VC"
        folder = root / "bin" / "Hostx64" / "x64"
        folder.mkdir(parents=True)
        candidate = folder / "vctip.exe"
        candidate.touch()
        with mock.patch.dict(os.environ, VCToolsInstallDir="", JIANGHU_VC_HELPER_ROOT=str(root)):
            self.assertIsNone(guard.cargo_linker_helper())
            (folder / "link.exe").touch()
            before = dict(os.environ)
            self.assertEqual(guard.cargo_linker_helper(), candidate)
            self.assertEqual(dict(os.environ), before)
            os.environ["JIANGHU_VC_HELPER_ROOT"] = "../VC"
            with self.assertRaises(ValueError):
                guard.cargo_linker_helper()
            os.environ["VCToolsInstallDir"] = str(root)
            self.assertEqual(guard.cargo_linker_helper(), candidate)
            os.environ["VCToolsInstallDir"] = str(root / "unknown")
            self.assertIsNone(guard.cargo_linker_helper())

    def test_verified_helper_is_reaped_and_basename_match_is_insufficient(self):
        # A Windows venv launcher starts the base interpreter as another
        # process. Model the one approved linker helper with a single image.
        helper = Path(getattr(sys, "_base_executable", sys.executable)).resolve(strict=True)
        wrong = self.file.parent / helper.name
        with self.assertRaisesRegex(RuntimeError, "live descendants"):
            job.run(self.descendants(0, helper), 8, 256, linker_helper=wrong)
        self.assert_exited(int(self.file.read_text()))
        self.file.unlink()
        self.assertEqual(job.run(self.descendants(0, helper), 8, 256, linker_helper=helper), 0)
        self.assert_exited(int(self.file.read_text()))

    def test_parent_exit_aborts_command(self):
        # A busy host may need several seconds just to start the child.
        # Signal launcher exit only after its job has published a complete PID.
        parent = subprocess.Popen(python("import sys; sys.stdin.read()"), stdin=subprocess.PIPE)

        def release_launcher(_now, _members):
            if self.file.exists() and not parent.stdin.closed:
                parent.stdin.close()

        try:
            with self.assertRaisesRegex(RuntimeError, "launcher exited"):
                job.run(self.descendants(10), 8, 256, parent_pid=parent.pid, progress=release_launcher)
            self.assertTrue(parent.stdin.closed)
        finally:
            parent.stdin.close()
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

    def test_rustfmt_runs_beside_the_selected_cargo(self):
        cargo = Path(self.temp.name) / "cargo.exe"
        cargo.touch()
        args = ["--check", "crates/world/src/zone.rs"]
        with mock.patch.dict(os.environ, {"JIANGHU_CARGO": str(cargo)}):
            with self.assertRaises(FileNotFoundError):
                guard.command("rustfmt", args)
            formatter = cargo.with_name("rustfmt.exe")
            formatter.touch()
            self.assertEqual(guard.command("rustfmt", args), [str(formatter), *args])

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
            os.environ.pop("WGPU_DEBUG", None)
            os.environ["WGPU_VALIDATION"] = "1"
            preview = ["run", "--profile=test", "--", "--qa-probe-fast"]
            guard.command("cargo", preview)
            self.assertNotIn("WGPU_DEBUG", os.environ)
            os.environ["WGPU_BACKEND"] = "vulkan"
            guard.command("cargo", ["run", "--release", "--", "--qa-probe-fast"])
            self.assertNotIn("WGPU_DEBUG", os.environ)
            guard.command("cargo", preview)
            self.assertEqual(os.environ["WGPU_DEBUG"], "0")
            self.assertEqual(os.environ["WGPU_VALIDATION"], "1")
            os.environ["WGPU_DEBUG"] = "1"
            guard.command("cargo", preview)
            self.assertEqual(os.environ["WGPU_DEBUG"], "1")

    def test_direct_cargo_defaults_are_serial_and_overridable(self):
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


def emit_tracks(folder, rows):
    (folder / capture.FOLEY).write_bytes(json.dumps({
        "format": 1, "frames": len(rows), "fps": 60, "ticks_per_second": 60,
        "cues": {bus: [] for bus in capture.EFFECT_BUSES},
    }).encode())
    for row in rows:
        row.setdefault("tick", row["frame"] + 1)
    for name in capture.TRACKS:
        stream = rows if name == capture.TRACK else (
            {"frame": row["frame"], "tick": row["tick"], "source": name} for row in rows
        )
        (folder / name).write_bytes(b"".join(json.dumps(row).encode() + b"\n" for row in stream))


def add_combat_samples(rows, submitted):
    review = capture._combat_effects()
    for row in rows:
        tick = row["frame"] + 1
        row.update(tick=tick, is_indoors=False, combat={
            "dispatch": dict(queued=dict(steps=1, requests=0, contacts=0),
                             delivered=dict(steps=1, requests=0, contacts=0), sounds=0,
                             audio_tick=tick, ingested_total=0, ribbons=0, reported=0, mismatched=0),
            "fractures": dict(tick=tick, camera_active=row["frame"] in submitted,
                              float_clips=review.floats, meshes_ready=len(review.lengths), instances=[]),
            "plumes": dict(loaded=4, flow_scale_cell=review.flow, mismatched=0,
                           active=[0] * 4, in_view=[0] * 4),
        })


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
        for name in capture.TRACKS[1:]:
            (self.folder / name).write_bytes(b"old sample")
        self.telemetry = self.folder / capture.TELEMETRY
        self.telemetry.write_bytes(b"previous telemetry")
        self.unrelated = self.folder / "my-notes.txt"
        self.unrelated.write_bytes(b"stay")
        self.command = ["cargo", "--", "--record", str(self.video),
                        "--frames-dir", str(self.folder), "--track-log", str(self.trace)]

    @staticmethod
    def report(frames):
        return {"mode": "mp4_capture", "total_frames": frames, "rendered_gpu_frames": frames,
                "readback_frames": frames, "skipped_gpu_frames": 0, "frame_count": frames - 1,
                "capture_holds": {"ring_full": [], "pending_readback": [], "view_change": [], "no_step": []}}

    def emit(self, args, frames=2):
        target = Path(args[args.index("--record") + 1])
        folder = Path(args[args.index("--frames-dir") + 1])
        self.assertNotEqual(target, self.video)
        self.assertNotEqual(folder, self.folder)
        if "--track-log" in args:
            self.assertEqual(Path(args[args.index("--track-log") + 1]), folder / capture.TRACK)
        target.write_bytes(b"movie")
        for name in ("ecology_metrics.json", "showcase_audio.wav"):
            (folder / name).write_bytes(b"generated")
        (folder / capture.TELEMETRY).write_bytes(json.dumps(self.report(frames)).encode())
        emit_tracks(folder, [{"frame": 0, "keyframe": "m97_00"}, {"frame": 1}])
        (folder / "m97_00.png").write_bytes(b"frame")
        return 0

    def assert_preserved(self):
        self.assertEqual(self.video.read_bytes(), b"original")
        self.assertEqual(self.trace.read_bytes(), b"previous")
        for name in capture.TRACKS[1:]:
            self.assertEqual((self.folder / name).read_bytes(), b"old sample")
        self.assertEqual(self.telemetry.read_bytes(), b"previous telemetry")
        self.assertEqual(self.unrelated.read_bytes(), b"stay")
        self.assertFalse((self.folder / "showcase_audio.wav").exists())
        self.assertFalse((self.folder / capture.FOLEY).exists())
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
            for name in capture.TRACKS[1:]:
                self.assertEqual([r["source"] for r in capture.track_records(self.folder / name)], [name] * 2)
            self.assertEqual(json.loads(self.telemetry.read_bytes()), self.report(2))
            self.assertEqual(self.unrelated.read_bytes(), b"stay")
            self.assertFalse(list(self.folder.glob(".jianghu-run-*")))
            self.assertEqual(json.loads((self.folder / capture.FOLEY).read_bytes())["frames"], 2)

    def test_foley_must_match_the_edit_before_replacing_picture(self):
        def render(args):
            self.emit(args)
            sheet = Path(args[args.index("--frames-dir") + 1]) / capture.FOLEY
            doc = json.loads(sheet.read_bytes())
            sheet.write_bytes(json.dumps({**doc, **corruption}).encode())
            return 0

        for corruption in ({"frames": 3}, {"fps": 30}, {"format": True}, {"cues": {}}, {"ticks_per_second": 24}):
            with self.subTest(corruption=corruption), self.assertRaisesRegex(ValueError, "foley"):
                capture.record([*self.command, "--record-fps", "60"], render)
            self.assert_preserved()

        # 120 is clamped by the client. A valid take at 60 must publish.
        capture.record([*self.command, "--record-fps", "120"], self.emit)
        self.assertEqual(json.loads((self.folder / capture.FOLEY).read_bytes())["fps"], 60)

    def test_sidecars_must_cover_the_same_frames_and_ticks_before_publication(self):
        first = b'{"frame":0,"tick":1}\n'
        last = b'{"frame":1,"tick":2}\n'
        for name in capture.TRACKS[1:]:
            for bad in (None, first, first + first, first + last[:-1], first + last + b'{"frame":2,"tick":3}\n',
                        first + b'{"frame":1,"tick":1}\n', b'{"frame":0,"tick":true}\n' + last):
                def corrupt(args):
                    self.emit(args)
                    path = Path(args[-1]).with_name(name)
                    if bad is None:
                        path.unlink()
                    else:
                        path.write_bytes(bad)
                    return 0

                with self.subTest(name=name, bad=bad), self.assertRaises((ValueError, FileNotFoundError)):
                    capture.record(self.command, corrupt)
                self.assert_preserved()

    def test_m38_replaces_rigid_meshes_with_the_matching_trace(self):
        command = self.command + ["--m38-showcase"]
        outfit = self.trace.with_name("road_outfit.json")
        outfit.write_bytes(b"previous geometry")
        with self.assertRaises((FileNotFoundError, ValueError)):
            capture.record(command, self.emit)
        self.assert_preserved()
        self.assertEqual(outfit.read_bytes(), b"previous geometry")

        def complete(args):
            self.emit(args)
            trace = Path(args[args.index("--track-log") + 1])
            trace.with_name(outfit.name).write_bytes(b"load and hat")
            return 0

        self.assertEqual(capture.record(command, complete), 0)
        self.assertEqual(outfit.read_bytes(), b"load and hat")

    def test_recording_publishes_telemetry_at_suite_root_for_frames_subdirectories(self):
        frames = self.video.parent / "Frames_guoman"
        frames.mkdir()
        command = [*self.command[:4], "--frames-dir", str(frames)]
        self.assertEqual(capture.record(command, self.emit), 0)
        self.assertFalse((frames / capture.TELEMETRY).exists())
        self.assertEqual(json.loads((frames.parent / capture.TELEMETRY).read_bytes()), self.report(2))
        self.assertEqual(self.telemetry.read_bytes(), b"previous telemetry")

    def test_recording_does_not_replace_a_probe_suite_report(self):
        root = self.video.parent
        frames = root / "frames"
        frames.mkdir()
        (root / "qa/burst_end_seg").mkdir(parents=True)
        report = root / capture.TELEMETRY
        report.write_bytes(b"prior probe")
        with self.assertRaisesRegex(ValueError, "separate FramesDir"):
            capture.record([*self.command[:4], "--frames-dir", str(frames)], self.fail)
        self.assertEqual(report.read_bytes(), b"prior probe")
        self.assertFalse(list(frames.iterdir()))
        self.assert_preserved()

    def test_recording_rejects_a_stale_burst_before_the_critic_can_read_it(self):
        previous = self.folder / "qa/burst_04/frame_0020.png"
        previous.parent.mkdir(parents=True)
        previous.write_bytes(b"previous frame")
        with self.assertRaisesRegex(ValueError, "unexpected previous burst"):
            capture.record(self.command, self.emit)
        self.assertEqual(previous.read_bytes(), b"previous frame")
        self.assert_preserved()

    def test_invalid_or_missing_telemetry_cannot_publish_a_recording(self):
        for change in (None, {"readback_frames": 1}, {"rendered_gpu_frames": 1},
                       {"mode": "qa_probe_fast"}, {"total_frames": 3},
                       {"skipped_gpu_frames": 1}, {"skipped_gpu_frames": False},
                       {"capture_holds": None}, {"frame_count": 0}, {"frame_count": True}):
            def render(args):
                self.emit(args)
                path = Path(args[-1]).parent / capture.TELEMETRY
                if change is None:
                    path.unlink()
                else:
                    path.write_bytes(json.dumps(self.report(2) | change).encode())
                return 0

            with self.subTest(change=change), self.assertRaises((ValueError, FileNotFoundError)):
                capture.record(self.command, render)
            self.assert_preserved()

    def test_nonzero_and_interruption_preserve_the_whole_previous_set(self):
        def interrupt(args):
            self.emit(args)
            raise KeyboardInterrupt

        self.assertEqual(capture.record(self.command, lambda a: self.emit(a) or 19), 19)
        self.assert_preserved()
        with self.assertRaises(KeyboardInterrupt):
            capture.record(self.command, interrupt)
        self.assert_preserved()

    def test_shot_checks_protect_the_last_take_between_keyframes(self):
        def render(args):
            self.emit(args, frames=3)
            folder = Path(args[args.index("--frames-dir") + 1])
            records = [
                {"frame": 0, "keyframe": "m97_00", "shot_anchor": "world"},
                {"frame": 1, **shot},
                {"frame": 2, "shot_anchor": "hero", "hero_box": [39, 20, 45, 48], "anomalies": []},
            ]
            add_combat_samples(records, range(3))
            emit_tracks(folder, records)
            return 0

        command = [*self.command, "--showcase-sota-combat-vfx"]
        good = {"shot_anchor": "hero", "hero_box": [40, 20, 45, 48], "anomalies": []}
        for shot in ({}, {**good, "hero_box": None}, {**good, "hero_box": [4, 5, 3, 7]},
                     {**good, "anomalies": ["SHOT_HERO_BLOCKED(HONGQIAO_LAMP)"]}):
            with self.assertRaisesRegex(ValueError, "frame 1"):
                capture.record(command, render)
            self.assert_preserved()
        shot = {**good, "anomalies": ["SHOT_SQUAD_CLIPPED(林晚)"]}
        with self.assertRaisesRegex(ValueError, "SHOT_SQUAD_CLIPPED.*frame 1"):
            capture.record([*self.command, "--m89-companion-squad"], render)
        self.assert_preserved()
        shot = good
        sidecar = self.video.with_suffix(".shots.json")
        sidecar.write_bytes(b"prior review")

        def decode(movie, trace):
            self.assertEqual(self.video.read_bytes(), b"original")
            self.assertEqual(self.trace.read_bytes(), b"previous")
            self.assertEqual(sidecar.read_bytes(), b"prior review")
            self.assertEqual(self.telemetry.read_bytes(), b"previous telemetry")
            self.assertNotEqual(movie, self.video)
            self.assertNotEqual(trace, self.trace)
            self.assertEqual(movie.read_bytes(), b"movie")
            self.assertEqual(len(list(capture.track_records(trace))), 3)
            movie.with_suffix(".shots.json").write_bytes(b"new review")
            return 0

        with self.assertRaisesRegex(RuntimeError, "requires decoded review"):
            capture.record(command, render)
        self.assertEqual(capture.record(command, render, review_combat=lambda m, t: decode(m, t) or 17), 17)
        self.assert_preserved()
        self.assertEqual(sidecar.read_bytes(), b"prior review")
        original = Path.rename

        def locked(src, dest):
            if src.name == "capture.mp4":
                raise PermissionError("movie locked after successful review")
            return original(src, dest)

        with mock.patch.object(Path, "rename", locked), self.assertRaises(PermissionError):
            capture.record(command, render, review_combat=decode)
        self.assert_preserved()
        self.assertEqual(sidecar.read_bytes(), b"prior review")
        self.assertEqual(capture.record(command, render, review_combat=decode), 0)
        self.assertEqual(sidecar.read_bytes(), b"new review")
        self.assertEqual(json.loads(self.telemetry.read_bytes()), self.report(3))
        self.assertEqual(self.video.read_bytes(), b"movie")

    def test_recording_survives_a_short_trace_lock_and_rolls_back_a_persistent_one(self):
        original = Path.rename
        locks = []
        def reader(src, dest):
            if dest == self.trace and src.name == capture.TRACK and locks:
                error = PermissionError("trace is still open")
                error.winerror = locks.pop()
                raise error
            return original(src, dest)

        with mock.patch.object(Path, "rename", reader), mock.patch.object(staged_files.time, "sleep") as pause:
            locks.extend([32] * 32)
            with self.assertRaises(PermissionError):
                capture.record(self.command, self.emit)
            self.assert_preserved()
            self.assertGreater(pause.call_count, 0)
            self.assertLess(sum(call.args[0] for call in pause.call_args_list), 3.)
            pause.reset_mock()
            locks[:] = [33, 32]
            self.assertEqual(capture.record(self.command, self.emit), 0)
            self.assertEqual(pause.call_count, 2)
            self.assertEqual(capture.keyframes(self.trace), (2, {"m97_00.png"}))

    def test_late_publish_error_restores_already_replaced_files(self):
        original = Path.rename
        def fail_movie(src, dest):
            if src.name == "capture.mp4":
                raise PermissionError("destination locked")
            return original(src, dest)
        with mock.patch.object(Path, "rename", fail_movie), mock.patch.object(staged_files.time, "sleep") as pause:
            with self.assertRaises(PermissionError):
                capture.record(self.command, self.emit)
            pause.assert_not_called()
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


class ProbePublication(unittest.TestCase):
    def test_preview_link_option_only_applies_to_test_profile_client_probes(self):
        args = ["run", "--locked", "--profile=test", "--offline", "-p", "jianghu_client",
                "--", "--repo-root", "root", "--qa-probe-fast"]
        with mock.patch.object(guard.os, "name", "nt"):
            self.assertEqual(guard.preview_link_arg("cargo", args, {}), "/DEBUG:NONE")
            remix = args[:args.index("--") + 1] + ["--remix-foley", "take.json", "new"]
            self.assertEqual(guard.preview_link_arg("cargo", remix, {}), "/DEBUG:NONE")
            self.assertIsNone(guard.preview_link_arg("cargo", remix, {"JIANGHU_QA_PDB": "1"}))
            self.assertIsNone(guard.preview_link_arg("cargo", [*remix, "--record"], {}))
            for key in ("_LINK_", "JIANGHU_QA_PDB", "CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER"):
                self.assertIsNone(guard.preview_link_arg("cargo", args, {key: "custom"}))
            for original, other in (("--profile=test", "--release"), ("--qa-probe-fast", "--record"),
                                    ("jianghu_client", "jianghu_bench"), ("run", "build"), ("--", "--release")):
                changed = [other if x == original else x for x in args]
                self.assertIsNone(guard.preview_link_arg("cargo", changed, {}))
            self.assertIsNone(guard.preview_link_arg("cargo", args + ["--record"], {}))
            self.assertIsNone(guard.preview_link_arg("python", args, {}))
        with mock.patch.object(guard.os, "name", "posix"):
            self.assertIsNone(guard.preview_link_arg("cargo", args, {}))

    def setUp(self):
        scratch = guard.resolve_temp_dir()
        scratch.mkdir(parents=True, exist_ok=True)
        temp = tempfile.TemporaryDirectory(prefix="bevy-probe-", dir=scratch)
        self.addCleanup(temp.cleanup)
        self.base = Path(temp.name)
        self.frames = self.base / "Frames_清河"
        self.frames.mkdir()
        self.command = ["cargo", "--", "--qa-probe-fast", "--showcase-sota-combat-vfx",
                        "--frames-dir", str(self.frames), "--track-log", str(self.frames / capture.TRACK)]
        (self.frames / capture.TRACK).write_bytes(b"old trace")
        (self.frames / "sota_vfx_00.png").write_bytes(b"old still")
        (self.base / capture.TELEMETRY).write_bytes(b"old report")
        self.old = self.snapshot()

    def snapshot(self):
        return {p.relative_to(self.base): p.read_bytes() for p in self.base.rglob("*") if p.is_file()}

    def emit(self, args, fault=None):
        frames = Path(args[args.index("--frames-dir") + 1])
        suite = frames.parent
        self.assertNotEqual(frames, self.frames)
        self.assertEqual(Path(args[args.index("--track-log") + 1]), frames / capture.TRACK)
        self.assertEqual((self.base / capture.TELEMETRY).read_bytes(), b"old report")
        rows = [{"frame": i, "shot_anchor": "hero", "hero_box": [1, 2, 13, 18],
                 "anomalies": []} for i in range(180)]
        for i, index in enumerate([5, 40]):
            name = f"sota_vfx_{i:02d}"
            rows[index]["keyframe"] = name
            (frames / (name + ".png")).write_bytes(b"still")
        if fault == "projection":
            rows[71]["hero_box"] = None
        rendered = [*range(6), *range(26, 43), *range(79, 93), *range(110, 123)]
        add_combat_samples(rows, rendered)
        if fault == "binding":
            rows[71]["combat"]["plumes"]["mismatched"] = 1
        if fault == "schedule":
            rows[2]["combat"]["fractures"]["camera_active"] = False
            rows[6]["combat"]["fractures"]["camera_active"] = True
        emit_tracks(frames, rows)
        (frames / "ecology_metrics.json").write_bytes(b"{}")
        # Frame 40 has three PNG destinations and exactly one readback.
        for name, first in (("00", 39), ("start_seg", 40), ("mid_seg", 90), ("end_seg", 120)):
            folder = (frames if name == "00" else suite) / "qa" / f"burst_{name}"
            folder.mkdir(parents=True)
            indices = list(range(first, first + 3))
            for i in indices:
                if fault != "incomplete" or i != 91:
                    (folder / f"frame_{i:04d}.png").write_bytes(b"sample")
            if name != "00":
                if fault == "metadata":
                    indices[1] += 3
                (folder / "burst_meta.json").write_text(json.dumps({"start_frame": first, "frames": indices}))
        reads = [5, 39, 40, 41, 42, 90, 91, 92, 120, 121, 122]
        # Keep the aggregate counters fixed while corrupting individual assignments.
        report = dict(mode="qa_probe_fast", total_frames=180, rendered_gpu_frames=50,
                      readback_frames=11, skipped_gpu_frames=130, frame_count=45,
                      capture_holds={"ring_full": [40], "pending_readback": [22],
                                     "view_change": [79], "no_step": []},
                      probe_frames={"rendered": rendered, "readback": reads})
        if fault == "wrong frame":
            reads[0] = 4
        if fault == "unrendered":
            rendered[5] = 6
        if fault == "repeated":
            rendered[0] = rendered[1]
        if fault == "unordered":
            reads[0], reads[1] = reads[1], reads[0]
        if fault == "outside":
            rendered[-1] = 180
        if fault == "boolean":
            rendered[0] = False
        if fault == "absent":
            del report["probe_frames"]
        if fault == "readback":
            report["readback_frames"] = 14
        if fault == "rendered":
            report["skipped_gpu_frames"] += 1
        (suite / capture.TELEMETRY).write_text(json.dumps(report))
        return 0

    def test_fast_rehearsal_ends_as_soon_as_an_empty_trace_opens(self):
        def stall(command):
            trace = Path(command[command.index("--track-log") + 1])
            client = trace.parent / "debug" / "jianghu_client.exe"
            watch = capture.CaptureProgress(trace, (client,), rehearsal=True)
            watch(0., lambda: [client])
            watch(600., self.fail)
            trace.touch()
            watch(605., self.fail)
            watch(844., self.fail)
            watch(845., self.fail)

        with self.assertRaisesRegex(TimeoutError, "trace at 0 bytes"):
            capture.record(self.command, stall)
        self.assertEqual(self.snapshot(), self.old)

    def test_counts_unique_frames_across_named_and_segment_outputs(self):
        self.assertEqual(capture.record(self.command, self.emit), 0)
        self.assertEqual(len(list(self.base.rglob("*.png"))), 14)
        self.assertEqual(json.loads((self.frames / capture.FOLEY).read_bytes())["frames"], 180)
        for name in capture.TRACKS[1:]:
            self.assertEqual(len(list(capture.track_records(self.frames / name))), 180)
        self.assertTrue((self.base / "qa/burst_start_seg/burst_meta.json").is_file())
        self.assertTrue((self.frames / "qa/burst_00/frame_0040.png").is_file())
        self.assertEqual(json.loads((self.base / capture.TELEMETRY).read_bytes())["readback_frames"], 11)
        self.assertFalse(list(self.frames.glob(".jianghu-run-*")))

    def test_invalid_evidence_and_interruption_leave_the_previous_probe_intact(self):
        for fault in ("incomplete", "metadata", "projection", "readback", "rendered",
                      "binding", "schedule"):
            with self.subTest(fault=fault), self.assertRaises(ValueError):
                capture.record(self.command, lambda args: self.emit(args, fault))
            self.assertEqual(self.snapshot(), self.old)
        self.assertEqual(capture.record(self.command, lambda args: self.emit(args) or 13), 13)
        self.assertEqual(self.snapshot(), self.old)
        self.assertFalse(list(self.frames.glob(".jianghu-run-*")))

    def test_counts_cannot_hide_incorrect_frame_assignments(self):
        for fault in ("wrong frame", "unrendered", "repeated", "unordered", "outside",
                      "boolean", "absent"):
            with self.subTest(fault=fault), self.assertRaisesRegex(ValueError, "probe frames"):
                capture.record(self.command, lambda args: self.emit(args, fault))
            self.assertEqual(self.snapshot(), self.old)

    def test_failed_last_rename_restores_images_trace_and_burst_directories(self):
        original = Path.rename

        def locked(src, dest):
            if dest == self.base / capture.TELEMETRY and src.name == capture.TELEMETRY:
                raise PermissionError("blocked report")
            return original(src, dest)

        with mock.patch.object(Path, "rename", locked), self.assertRaises(PermissionError):
            capture.record(self.command, self.emit)
        self.assertEqual(self.snapshot(), self.old)
        self.assertFalse((self.frames / "qa").exists())
        self.assertFalse((self.base / "qa").exists())

    def test_previous_recording_or_extra_segment_cannot_mix_with_probe(self):
        audio = self.frames / "showcase_audio.wav"
        audio.write_bytes(b"prior movie audio")
        with self.assertRaisesRegex(ValueError, "separate FramesDir"):
            capture.record(self.command, self.fail)
        self.assertEqual(audio.read_bytes(), b"prior movie audio")
        audio.unlink()
        old = self.base / "qa/burst_old"
        old.mkdir(parents=True)
        (old / "frame_0001.png").write_bytes(b"other run")
        before = self.snapshot()
        with self.assertRaisesRegex(ValueError, "unexpected previous burst"):
            capture.record(self.command, self.emit)
        self.assertEqual(self.snapshot(), before)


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
        self.repo = Path(self.temp.name) / "checkout"
        self.repo.mkdir()
        self.cache = Path(self.temp.name) / "test-temp"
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
        scratch = self.old(self.cache / "nv_cache/scratch")
        vk_cache = self.old(self.cache / "dxvk_cache/stale.bin")
        cargo_tmp = self.old(self.repo / "rust/target/tmp/partial")
        review = [self.old(path) for path in (
            self.cache / "scratch", self.cache / "home/recording.mp4",
            self.cache / "vfx_src/noise.png", self.repo / "reports/raw/frames/last.png",
            self.repo / "scratchpad/prototype.rs",
        )]
        incremental = self.old(self.repo / "rust/target/debug/incremental/build")
        keep = self.old(self.repo / "rust/target/debug/review_only")
        stray = self.old(self.repo / "tmp_probe_check")
        deep = self.old(self.repo / "a/b/c/tmp_probe_deep")
        with mock.patch.object(storage, "REPO", self.repo), mock.patch.object(storage, "TEMP", self.cache), \
                mock.patch.object(storage, "tracked_files", return_value=set()), \
                mock.patch("builtins.print"), mock.patch.object(storage.shutil, "disk_usage", return_value=mock.Mock(free=1024)):
            storage.main("DiskAudit", "1", "False", "True", "True")
            storage.main("CleanStale", "1", "True", "True", "True")
            self.assertTrue(all(path.exists() for path in
                                [incremental, keep, scratch, vk_cache, cargo_tmp, stray, deep, *review]))
            storage.main("CleanStale", "1", "False", "False", "False")
            self.assertFalse(scratch.exists() or vk_cache.exists() or cargo_tmp.exists())
            self.assertTrue(incremental.exists() and stray.exists())
            storage.main("CleanStale", "1", "False", "True", "True")
            self.assertFalse(incremental.exists() or stray.exists())
            self.assertTrue(all(path.exists() for path in [keep, deep, *review]))

    def test_cleanup_protects_tracked_paths_and_never_enters_modules_for_strays(self):
        tracked = self.old(self.repo / "tmp_probe_tracked")
        report = self.old(self.repo / "reports/raw/do-not-remove")
        keep = [self.old(self.repo / folder / "tmp_probe_daylabel.gd.uid")
                for folder in ("godot", "standalone", ".git", "rust")]
        stray = self.old(self.repo / "tmp_probe_untracked")
        with mock.patch.object(storage, "REPO", self.repo), mock.patch.object(storage, "TEMP", self.cache), \
                mock.patch.object(storage, "require_executable", return_value=Path("git.exe")), \
                mock.patch.object(storage.subprocess, "run") as run, mock.patch("builtins.print"):
            run.return_value.stdout = b"tools/bevy_storage.py\0tmp_probe_tracked\0reports/raw/do-not-remove\0"
            storage.main("CleanStale", "1", "False", "True", "True", "git.exe")
            self.assertIn("--with-tree=HEAD", run.call_args.args[0])
        self.assertTrue(all(path.exists() for path in [tracked, report, *keep]))
        self.assertFalse(stray.exists())

    def test_invalid_age_temp_or_missing_git_cannot_start_a_prune(self):
        old = self.old(self.cache / "nv_cache/old")
        with mock.patch.object(storage, "REPO", self.repo), mock.patch.object(storage, "TEMP", self.cache):
            for days in ("0", "-1"):
                with self.assertRaises(ValueError):
                    storage.main("CleanStale", days, "False", "True", "True")
            with self.assertRaises(RuntimeError):
                storage.main("CleanStale", "1", "False", "True", "True")
            for unsafe in (self.repo.parent, self.repo, self.repo / ".git/objects", self.repo / "rust/assets",
                           self.repo / "reports/raw", self.repo / "scratchpad"):
                with mock.patch.object(storage, "TEMP", unsafe), self.assertRaises(ValueError):
                    storage.main("CleanStale", "1", "False", "True", "True")
        self.assertTrue(old.exists())

    def test_only_old_superseded_unlinked_rust_objects_are_reclaimable(self):
        deps = self.repo / "rust/target/debug/deps"
        old = self.old(deps / "jianghu_client-aabbccdd01234567.abc123.nf2000.rcgu.o")
        shared = self.old(deps / "jianghu_client.abc123.scratch.rcgu.o")
        os.link(shared, self.cache / "linked")
        keep = [shared, self.old(deps / "jianghu_poc.abc123.nf2000.rcgu.o"),
                self.old(deps / "nested" / old.name), self.old(deps / "foreign.abc123.foo.rcgu.o")]
        self.assertEqual(storage.inspect(deps, cutoff=self.cutoff, objects=True), (0, 0))
        (deps.parent / "jianghu_client.exe").write_bytes(b"newer binary")
        recent = deps / "jianghu_client.abc123.recent.rcgu.o"
        recent.write_bytes(b"new")
        os.utime(recent, (time.time() + 1, time.time() + 1))
        self.assertEqual(storage.inspect(deps, cutoff=self.cutoff, objects=True), (6, 3))
        self.assertTrue(old.exists())
        self.assertEqual(storage.inspect(deps, cutoff=self.cutoff, objects=True, dry_run=False), (6, 3))
        self.assertFalse(old.exists())
        self.assertTrue(all(path.exists() for path in [recent, *keep]))

    def test_even_old_interrupted_capture_directories_are_preserved(self):
        backup = self.old(self.cache / ".jianghu-run-abc" / "previous-track_log.jsonl")
        unfinished = self.old(self.cache / ".jianghu-capture-999-1" / "video.mp4")
        self.assertEqual(storage.inspect(self.cache, cutoff=self.cutoff, dry_run=False), (0, 0))
        self.assertTrue(backup.exists() and unfinished.exists())


if __name__ == "__main__":
    unittest.main()
