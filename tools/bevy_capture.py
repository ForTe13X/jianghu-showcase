"""Keep a failed showcase from mixing its evidence with the previous run."""
from __future__ import annotations

from contextlib import ExitStack, closing
import json
import math
from pathlib import Path
import re
import sys
import tempfile

if __package__:
    from .bevy_effect_review import CombatEffects
    from .staged_files import replace_staged
    from .bevy_guard import REPO, checked, require_file
else:
    from bevy_effect_review import CombatEffects
    from staged_files import replace_staged
    from bevy_guard import REPO, checked, require_file

TRACK = "track_log.jsonl"
TELEMETRY = "playtest_telemetry.json"
FOLEY = "showcase_foley.json"
EFFECT_BUSES = ("events", "sku_events", "wildlife_cues", "combat_acoustic_events", "locomotion_steps", "battle_foley")
TRACKS = (TRACK, "loco_telemetry.jsonl", "battle_telemetry.jsonl")
COMMON = (*TRACKS, "ecology_metrics.json")
SIDECARS = (*COMMON, "showcase_audio.wav")
STEM = re.compile(r"[\w-]+", re.UNICODE)


class CaptureProgress:
    """Start the stall budget when this job reaches the client, after Cargo.

    The trace belongs to a new private directory. Neither a previous take
    nor an unrelated running game can satisfy a progress check.
    """

    def __init__(self, trace: Path, clients: tuple[Path, ...], *, rehearsal: bool = False):
        self.rehearsal = rehearsal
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
        if self.rehearsal and size < 0:
            # The overall job deadline still applies. Once opened, even
            # a zero-byte trace must advance and cannot disappear again.
            return
        limit = 75 if size < 0 else 240
        if now - self.last >= limit:
            phase = "plugin startup" if size < 0 else f"trace at {size} bytes"
            raise TimeoutError(f"capture stalled during {phase} for {limit}s")


def check_shot(record: dict) -> bool:
    """Return whether this frame promised a hero shot. Check every such frame,
    including those between exported PNGs. Establishing shots can look away.
    """
    frame = record["frame"]
    anchor = record.get("shot_anchor")
    if anchor == "world":
        return False
    if anchor != "hero":
        raise ValueError(f"missing camera anchor at frame {frame}")
    issues = record.get("anomalies")
    if not isinstance(issues, list) or not all(isinstance(x, str) for x in issues):
        raise ValueError(f"missing camera diagnostics at frame {frame}")
    for problem in issues:
        if problem.startswith(("SHOT_HERO_", "SHOT_SQUAD_")):
            raise ValueError(f"{problem} at frame {frame}")
    box = record.get("hero_box")
    if (not isinstance(box, list) or len(box) != 4
            or not all(type(n) in (int, float) and math.isfinite(n) for n in box)
            or not (0 <= box[0] < box[2] and 0 <= box[1] < box[3])):
        raise ValueError(f"invalid hero projection at frame {frame}")
    return True


def track_records(trace: Path):
    """One bounded, contiguous stream for publication and decoded review."""
    frames = 0
    with require_file(trace).open("rb") as stream:
        while line := stream.readline(128 * 1024):
            if len(line) == 128 * 1024 or not line.endswith(b"\n"):
                raise ValueError("oversized or partial capture record")
            record = json.loads(line)
            if (not isinstance(record, dict) or type(record.get("frame")) is not int
                    or record["frame"] != frames):
                raise ValueError(f"expected trace frame {frames}")
            frames += 1
            yield record


def _combat_effects() -> CombatEffects:
    assets = REPO / "rust" / "assets"
    pack = require_file(assets / "models/rbd_vat/rbd_vat_pack_manifest.json")
    vfx = require_file(assets / "pbr/vfx/vfx_manifest.json")
    return CombatEffects(json.loads(pack.read_bytes()), json.loads(vfx.read_bytes()))


def _recorded_frames(stage: Path):
    """Join the three streams from TrackQa by render frame, including held ticks."""
    with ExitStack() as stack:
        readers = [stack.enter_context(closing(track_records(stage / name))) for name in TRACKS]
        for trace, *samples in zip(*readers, strict=True):
            tick = trace.get("tick")
            if type(tick) is not int:
                raise ValueError(f"invalid trace tick at frame {trace['frame']}")
            for name, sample in zip(TRACKS[1:], samples, strict=True):
                if type(sample.get("tick")) is not int or sample["tick"] != tick:
                    raise ValueError(f"{name}: wrong tick at frame {trace['frame']}")
            yield trace


def _frame_index(records, *, check_camera=False, effects=None) -> tuple[int, dict[str, int]]:
    frames = tracked = 0
    names = {}
    for record in records:
        frames += 1
        if check_camera:
            tracked += check_shot(record)
        if effects is not None:
            effects.check(record)
        stem = record.get("keyframe")
        if stem is None:
            continue
        if not isinstance(stem, str) or not STEM.fullmatch(stem) or f"{stem}.png" in names:
            raise ValueError(f"invalid or duplicate keyframe at {frames - 1}")
        names[f"{stem}.png"] = record["frame"]
    if not frames or not names:
        raise ValueError("empty capture or no keyframes")
    if check_camera:
        if not tracked:
            raise ValueError("capture has no hero tracking shots")
        print(f"[bevy_guard] camera checked {tracked} hero frames and {frames - tracked} world frames")
    return frames, names


def keyframes(trace: Path, *, check_combat=False) -> tuple[int, set[str]]:
    count, index = _frame_index(track_records(trace), check_camera=check_combat)
    return count, set(index)


def _suite(folder: Path) -> Path:
    # Match jianghu_capture::resolve_suite_root for frames, frames_ink, or a direct directory.
    return checked(folder.parent if folder.name.lower().startswith("frames") else folder)


def _verify_probe_frames(report: dict, expected: set[int]):
    """A correct readback count alone cannot detect a shifted or missing frame."""
    samples = report.get("probe_frames")
    if not isinstance(samples, dict):
        raise ValueError("missing probe frames in capture telemetry")
    total = report["total_frames"]
    for name, size in (("rendered", report["rendered_gpu_frames"]),
                       ("readback", report["readback_frames"])):
        indices = samples.get(name)
        if (not isinstance(indices, list) or len(indices) != size
                or not all(type(i) is int and 0 <= i < total for i in indices)
                or any(a >= b for a, b in zip(indices, indices[1:]))):
            raise ValueError(f"invalid {name} probe frames")
    if set(samples["readback"]) != expected or not expected.issubset(samples["rendered"]):
        raise ValueError("probe frames do not match the rendered images")


def _verify_capture_intervals(report: dict, rendered):
    """Reconcile timed intervals against actual submissions, including sparse exports."""
    groups = report.get("capture_holds")
    reasons = {"ring_full", "pending_readback", "view_change", "no_step"}
    if not isinstance(groups, dict) or set(groups) != reasons:
        raise ValueError("missing or invalid capture holds")
    held = set()
    for reason, indices in groups.items():
        if not isinstance(indices, list):
            raise ValueError(f"invalid capture holds for {reason}")
        previous = 0
        for i in indices:
            if type(i) is not int or not previous < i < report["total_frames"] or i in held:
                raise ValueError(f"invalid capture hold for {reason}")
            held.add(i)
            previous = i
    # A skipped range is already a gap. A wait can interrupt it without
    # removing another timing sample from the next rendered sequence.
    expected = sum(a + 1 == b and b not in held for a, b in zip(rendered, rendered[1:]))
    if type(report.get("frame_count")) is not int or report["frame_count"] != expected:
        raise ValueError(f"expected {expected} capture timing intervals")


def _telemetry_pair(stage: Path, root: Path, count: int, probe_frames: set[int] | None, effects=None):
    """Count each readback once, even if it produced several named PNGs."""
    source = require_file(stage / TELEMETRY)
    if source.stat().st_size > 64 * 1024:
        raise ValueError("oversized capture telemetry")
    report = json.loads(source.read_bytes())
    mode = "qa_probe_fast" if probe_frames is not None else "mp4_capture"
    if not isinstance(report, dict) or report.get("mode") != mode:
        raise ValueError(f"expected {mode} telemetry")
    for field in ("total_frames", "rendered_gpu_frames", "readback_frames", "skipped_gpu_frames"):
        if type(report.get(field)) is not int:
            raise ValueError(f"invalid capture telemetry {field}")
    rendered = report["rendered_gpu_frames"]
    readbacks = count if probe_frames is None else len(probe_frames)
    if (report["total_frames"] != count or not 0 < readbacks <= rendered <= count
            or report["skipped_gpu_frames"] != count - rendered
            or report["readback_frames"] != readbacks):
        raise ValueError(f"inconsistent capture telemetry for {count} frames and {readbacks} readbacks")
    if probe_frames is not None:
        _verify_probe_frames(report, probe_frames)
        timeline = report["probe_frames"]["rendered"]
    else:
        timeline = range(count)
    _verify_capture_intervals(report, timeline)
    if effects is not None:
        print(f"[bevy_guard] combat effects checked {effects.finish(report)}")
    return source, checked(root / TELEMETRY)


def _foley_pair(stage: Path, folder: Path, count: int, command, effects=None):
    """Publish the same edit for sound and picture, even for a sparse probe."""
    source = require_file(stage / FOLEY)
    if source.stat().st_size > 32 * 1024 * 1024:
        raise ValueError("oversized foley cue sheet")
    sheet = json.loads(source.read_bytes())
    if not isinstance(sheet, dict) or not isinstance(sheet.get("cues"), dict):
        raise ValueError("missing foley cues")
    for field in ("format", "frames", "fps", "ticks_per_second"):
        if type(sheet.get(field)) is not int:
            raise ValueError(f"invalid foley {field}")
    fps = sheet["fps"]
    # Match LaunchConfig. Frame-locked shop reviews run one tick per image.
    expected = fps
    if "--qinghe-shop-study" in command or "--qinghe-shop-return" in command:
        expected = 60
    elif "--record-fps" in command:
        expected = min(60, max(15, int(command[command.index("--record-fps") + 1])))
    if (sheet["format"] != 1 or sheet["frames"] != count or sheet["ticks_per_second"] != 60
            or not 15 <= fps <= 60 or count > 600 * fps or fps != expected):
        raise ValueError("foley duration or time base differs from the capture")
    cues = sheet["cues"]
    if cues.keys() != set(EFFECT_BUSES) or any(not isinstance(events, list) for events in cues.values()):
        raise ValueError("invalid foley buses")
    if effects is not None:
        effects.check_foley(cues["combat_acoustic_events"], fps)
    return source, checked(folder / FOLEY)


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
                    if item.suffix == ".png" or item.name == "burst_meta.json":
                        item.unlink()
                sub.rmdir()
            qa_stage.rmdir()
        for item in stage.iterdir():
            if item.name.startswith("previous-") or not checked(item).is_file():
                continue
            if item.name in (*SIDECARS, TELEMETRY, FOLEY, "road_outfit.json", "capture.mp4", "capture.shots.json") or item.suffix == ".png":
                item.unlink()
        stage.rmdir()
    except (OSError, ValueError) as exc:
        print(f"[bevy_guard] retained {stage}: {exc}", file=sys.stderr)


def _stage(stack: ExitStack, root: Path) -> Path:
    path = Path(tempfile.mkdtemp(dir=checked(root), prefix=".jianghu-run-"))
    stack.callback(_dispose, path)
    return path


def _bursts(stage: Path, output: Path, count: int, probe_frames: set[int] | None,
            *, segments=False):
    """Collect authored bursts in frames/qa and extra probe samples in the suite's qa."""
    qa = checked(stage / "qa")
    pairs = []
    seen = set()
    for folder in sorted(qa.glob("burst_*")):
        if not checked(folder).is_dir():
            raise ValueError(f"invalid burst directory: {folder}")
        dest = checked(output / "qa" / folder.name)
        pngs = sorted(folder.glob("*.png"))
        names = {p.name for p in pngs}
        if any(p.name not in names for p in dest.glob("*.png")):
            raise ValueError(f"extra burst frames in {dest}, use a separate FramesDir")
        indices = []
        if probe_frames is not None:
            for path in pngs:
                match = re.fullmatch(r"frame_(\d{4,10})\.png", path.name)
                if not match or int(match[1]) >= count:
                    raise ValueError(f"invalid probe frame {path.name}")
                indices.append(int(match[1]))
            indices.sort()
            if len(indices) != 3 or indices != list(range(indices[0], indices[0] + 3)):
                raise ValueError(f"expected three consecutive frames in {folder}")
            probe_frames.update(indices)
        if segments:
            if not indices:
                raise ValueError(f"empty probe segment {folder}")
            meta = require_file(folder / "burst_meta.json")
            if meta.stat().st_size > 4096:
                raise ValueError(f"oversized burst metadata in {folder}")
            data = json.loads(meta.read_bytes())
            if (not isinstance(data, dict) or type(data.get("start_frame")) is not int
                    or data["start_frame"] != indices[0] or data.get("frames") != indices
                    or not all(type(i) is int for i in data["frames"])):
                raise ValueError(f"burst metadata does not match {folder}")
            pairs.append((meta, dest / meta.name))
        seen.add(folder.name)
        pairs.extend((png, dest / png.name) for png in pngs)
    # Both launcher probe tours provide start, middle and end triples.
    if segments and seen != {"burst_start_seg", "burst_mid_seg", "burst_end_seg"}:
        raise ValueError("incomplete probe segments")
    return pairs


def _publish(pairs):
    destinations = set()
    for src, dest in pairs:
        checked(dest)
        if dest in destinations:
            raise ValueError(f"duplicate capture destination: {dest}")
        destinations.add(dest)
        if not require_file(src).stat().st_size:
            raise ValueError(f"empty capture file {src}")
    created = []
    try:
        for parent in sorted({dest.parent for dest in destinations}):
            # Only new qa/ and burst_*/ folders may be missing. Keep existing
            # folders and any files required to recover an interrupted rename.
            for directory in (parent.parent, parent):
                if not directory.exists():
                    checked(directory).mkdir()
                    created.append(directory)
        replace_staged(pairs)
    except BaseException:
        for directory in reversed(created):
            try:
                directory.rmdir()
            except OSError:
                pass
        raise


def record(argv, run, *, review_combat=None):
    """Publish a full movie or sparse probe only after verifying its own trace and images."""
    command = list(argv)
    fast = "--qa-probe-fast" in command
    if fast == ("--record" in command):
        raise ValueError("expected one of --record or --qa-probe-fast")
    frames_i = command.index("--frames-dir") + 1
    folder = checked(Path(command[frames_i]))
    root = _suite(folder)
    with ExitStack() as stack:
        suite = _stage(stack, folder)
        if fast:
            if (folder / "showcase_audio.wav").exists():
                raise ValueError("use a separate FramesDir for probes and recordings")
            # Rust derives the segment and telemetry paths from the parent of
            # frames/. Give the probe a private suite, including that parent.
            stage = suite / "frames"
            stage.mkdir()
            stack.callback(_dispose, stage)
        else:
            stage = suite
            if any(checked(root / "qa").glob("burst_*_seg")):
                raise ValueError("use a separate FramesDir for probes and recordings")
            video_i = command.index("--record") + 1
            movie = checked(Path(command[video_i]))
            if movie.suffix.lower() != ".mp4":
                raise ValueError("recording output must be an MP4")
            video = _stage(stack, movie.parent) / "capture.mp4"
            command[video_i] = str(video)
        command[frames_i] = str(stage)
        track = folder / TRACK
        if "--track-log" in command:
            index = command.index("--track-log") + 1
            # The tiered runner keeps its public trace beside frames_guoman/.
            # Both layouts still stage one private trace with the new images.
            track = checked(Path(command[index]))
            if track not in (folder / TRACK, root / TRACK):
                raise ValueError("the launcher track must belong to its capture suite")
            command[index] = str(stage / TRACK)
        result = run(command)
        if result:
            return result
        combat = "--showcase-sota-combat-vfx" in command
        effects = _combat_effects() if combat else None
        with closing(_recorded_frames(stage)) as records:
            check_camera = combat or "--m89-companion-squad" in command
            count, names = _frame_index(records, check_camera=check_camera, effects=effects)
        if {p.name for p in stage.glob("*.png")} != names.keys():
            raise ValueError("keyframes differ from the new track")
        # The critic globs its input. Never let an older, longer edit leak in.
        prefixes = {name[:-6] for name in names if name.endswith(("_00.png", "_01.png"))}
        for prefix in prefixes:
            if any(p.name not in names for p in folder.glob(prefix + "*.png")):
                raise ValueError(f"extra keyframes in {folder} for {prefix}, use a separate FramesDir")
        # Audit tools resolve both motion logs beside the public trace.
        # Some tours place it above frames_guoman, others in frames.
        files = COMMON if fast else SIDECARS
        pairs = [(stage / n, (track.parent if n in TRACKS else folder) / n) for n in (*files, *sorted(names))]
        if "jianghu_poc" not in command:
            pairs.append(_foley_pair(stage, folder, count, command, effects))
        elif (folder / FOLEY).exists():
            raise ValueError("use a separate FramesDir for the standalone POC")
        if "--m38-showcase" in command:
            # The replay reads the original five meshes beside its track.
            pairs.append((stage / "road_outfit.json", track.parent / "road_outfit.json"))
        probe_frames = set(names.values()) if fast else None
        bursts = _bursts(stage, folder, count, probe_frames)
        if fast:
            bursts.extend(_bursts(suite, root, count, probe_frames, segments=True))
        # Match the exact set of directories the launcher passes to the critic.
        expected = {dest.parent for _, dest in bursts}
        # With a suite-level trace the critic auto-discovers root/qa
        # and root/burst_* as well as frames_guoman/qa.
        suite_trace = track.parent != folder
        review_roots = {folder, root} if fast or suite_trace else {folder}
        if suite_trace:
            for old in root.glob("burst_*"):
                if checked(old).is_dir():
                    raise ValueError(f"unexpected previous burst {old}, use a separate FramesDir")
        for base in review_roots:
            for old in checked(base / "qa").glob("burst_*"):
                if old not in expected:
                    raise ValueError(f"unexpected previous burst {old}, use a separate FramesDir")
        pairs.extend(bursts)
        pairs.append(_telemetry_pair(suite, root, count, probe_frames, effects))
        if not fast:
            if combat:
                if review_combat is None:
                    raise RuntimeError("combat recording requires decoded review")
                result = review_combat(video, stage / TRACK)
                if result:
                    return result
                pairs.append((video.with_suffix(".shots.json"), movie.with_suffix(".shots.json")))
            pairs.append((video, movie))
        _publish(pairs)
        burst_count = sum(dest.suffix == ".png" for _, dest in bursts)
        burst_note = f" and {burst_count} burst frames" if burst_count else ""
        print(f"[bevy_guard] published {count} frames and {len(names)} keyframes{burst_note}: "
              f"{root if fast else movie}")
        return 0
