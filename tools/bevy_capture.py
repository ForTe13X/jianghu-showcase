"""Keep a failed showcase from mixing its evidence with the previous run."""
from __future__ import annotations

from contextlib import ExitStack
import json
from pathlib import Path
import re
import sys
import tempfile

if __package__:
    from .bevy_guard import checked, require_file
else:
    from bevy_guard import checked, require_file

TRACK = "track_log.jsonl"
SIDECARS = (TRACK, "ecology_metrics.json", "showcase_audio.wav")
STEM = re.compile(r"[\w-]+", re.UNICODE)


class CaptureProgress:
    """Start the stall budget when this job reaches the client, after Cargo.

    The trace belongs to a new private directory. Neither a previous take
    nor an unrelated running game can satisfy a progress check.
    """

    def __init__(self, trace: Path, clients: tuple[Path, ...]):
        self.trace = checked(trace)
        self.clients = clients
        self.last = None
        self.size = -1

    def __call__(self, now: float, members):
        if self.last is None:
            if not any(Path(path) in self.clients for path in members()):
                return
            self.last = now
            print("[bevy_guard] recording client joined the job", file=sys.stderr, flush=True)
        try:
            size = checked(self.trace).stat().st_size
        except FileNotFoundError:
            size = -1
        if size > self.size:
            if self.size < 0 or not self.size:
                print(f"[bevy_guard] capture trace reached {size} bytes", file=sys.stderr, flush=True)
            self.last = now
            self.size = size
        elif size < self.size:
            raise RuntimeError("the live capture trace disappeared or shrank")
        # Waiting for plugins precedes creation of the telemetry file.
        # Once the file exists protect cold shader startup and the
        # native finalization budgets (60 + 120 + 20 seconds in sequence).
        limit = 75 if size < 0 else 240
        if now - self.last >= limit:
            phase = "plugin startup" if size < 0 else f"trace at {size} bytes"
            raise TimeoutError(f"capture stalled during {phase} for {limit}s")


def keyframes(trace: Path) -> tuple[int, set[str]]:
    """Check contiguous frame indices. Read one record at a time."""
    frames = 0
    names = set()
    with require_file(trace).open("rb") as stream:
        while line := stream.readline(128 * 1024):
            if len(line) == 128 * 1024 or not line.endswith(b"\n"):
                raise ValueError("oversized or partial capture record")
            record = json.loads(line)
            if (not isinstance(record, dict) or type(record.get("frame")) is not int
                    or record["frame"] != frames):
                raise ValueError(f"expected trace frame {frames}")
            frames += 1
            stem = record.get("keyframe")
            if stem is None:
                continue
            if not isinstance(stem, str) or not STEM.fullmatch(stem) or f"{stem}.png" in names:
                raise ValueError(f"invalid or duplicate keyframe at {frames - 1}")
            names.add(f"{stem}.png")
    if not frames or not names:
        raise ValueError("empty capture or no keyframes")
    return frames, names


def _dispose(stage: Path):
    # Never recursively delete. Leave an interrupted rollback or an unknown
    # directory intact for inspection, including a still-running writer.
    try:
        qa_stage = stage / "qa"
        if qa_stage.is_dir():
            for sub in qa_stage.iterdir():
                if not sub.is_dir() or not sub.name.startswith("burst_"):
                    continue
                for item in sub.iterdir():
                    if item.name.startswith("previous-") or not checked(item).is_file():
                        continue
                    if item.suffix == ".png":
                        item.unlink()
                sub.rmdir()
            qa_stage.rmdir()
        for item in stage.iterdir():
            if item.name.startswith("previous-") or not checked(item).is_file():
                continue
            if item.name in (*SIDECARS, "capture.mp4") or item.suffix == ".png":
                item.unlink()
        stage.rmdir()
    except (OSError, ValueError) as exc:
        print(f"[bevy_guard] retained {stage}: {exc}", file=sys.stderr)


def _stage(stack: ExitStack, root: Path) -> Path:
    path = Path(tempfile.mkdtemp(dir=checked(root), prefix=".jianghu-run-"))
    stack.callback(_dispose, path)
    return path


def _replace(pairs):
    """Same-volume renames. Roll back in reverse order on an ordinary I/O failure."""
    moved = []
    try:
        for src, dest in pairs:
            previous = src.with_name("previous-" + src.name)
            if dest.exists():
                if not dest.is_file():
                    raise ValueError(f"not a file: {dest}")
                dest.rename(previous)
            moved.append((src, dest, previous))
            src.rename(dest)
    except BaseException:
        # If recovery itself fails, previous-* is deliberately kept by _dispose.
        for src, dest, previous in reversed(moved):
            try:
                if not src.exists():
                    dest.rename(src)
                if previous.exists():
                    previous.rename(dest)
            except OSError as err:
                print(f"[bevy_guard] recovery required for {dest}: {err}", file=sys.stderr)
        raise
    for _, _, previous in moved:
        try:
            previous.unlink(missing_ok=True)
        except OSError as exc:
            print(f"[bevy_guard] retained {previous}: {exc}", file=sys.stderr)


def record(argv, run):
    """Wrap only the launcher's explicit --record + --frames-dir Cargo actions."""
    command = list(argv)
    video_i = command.index("--record") + 1
    frames_i = command.index("--frames-dir") + 1
    movie = checked(Path(command[video_i]))
    folder = checked(Path(command[frames_i]))
    if movie.suffix.lower() != ".mp4":
        raise ValueError("recording output must be an MP4")
    with ExitStack() as stack:
        stage = _stage(stack, folder)
        video = _stage(stack, movie.parent) / "capture.mp4"
        command[video_i] = str(video)
        command[frames_i] = str(stage)
        if "--track-log" in command:
            index = command.index("--track-log") + 1
            if checked(Path(command[index])) != folder / TRACK:
                raise ValueError("the launcher track must belong to its frame directory")
            command[index] = str(stage / TRACK)
        result = run(command)
        if result:
            return result
        count, names = keyframes(stage / TRACK)
        if {p.name for p in stage.glob("*.png")} != names:
            raise ValueError("keyframes differ from the new track")
        # Avoid a previous, longer sequence being pulled into a tile or QA glob.
        for prefix in {name[:-6] for name in names if name.endswith("_00.png")}:
            if any(p.name not in names for p in folder.glob(prefix + "*.png")):
                raise ValueError(f"extra keyframes in {folder} for {prefix}, use a separate FramesDir")
        pairs = [(stage / n, folder / n) for n in (*SIDECARS, *sorted(names))]
        # Atomically stage and publish `qa/burst_*/*.png` consecutive-frame QA bursts alongside keyframes.
        qa_stage = stage / "qa"
        burst_dirs_to_create: list[Path] = []
        burst_count = 0
        if qa_stage.is_dir():
            for bdir in sorted(qa_stage.iterdir()):
                if not bdir.is_dir() or not bdir.name.startswith("burst_"):
                    continue
                checked(bdir)
                staged_burst = sorted(bdir.glob("*.png"))
                if not staged_burst:
                    continue
                dest_bdir = checked(folder / "qa" / bdir.name)
                staged_names = {p.name for p in staged_burst}
                if dest_bdir.is_dir():
                    if any(p.name not in staged_names for p in dest_bdir.glob("*.png")):
                        raise ValueError(
                            f"extra burst frames in {dest_bdir}, use a separate FramesDir"
                        )
                else:
                    burst_dirs_to_create.append(dest_bdir)
                for png in staged_burst:
                    pairs.append((png, dest_bdir / png.name))
                    burst_count += 1
        pairs.append((video, movie))
        for src, dest in pairs:
            checked(dest)
            if not require_file(src).stat().st_size:
                raise ValueError(f"empty capture file {src}")
        for dest_bdir in burst_dirs_to_create:
            dest_bdir.mkdir(parents=True, exist_ok=True)
        _replace(pairs)
        burst_note = f" and {burst_count} burst frames" if burst_count else ""
        print(f"[bevy_guard] published {count} frames and {len(names)} keyframes{burst_note}: {movie}")
        return 0
