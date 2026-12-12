from __future__ import annotations

import argparse
import asyncio
import hashlib
import json
import re
import shutil
import subprocess
from pathlib import Path

import edge_tts


OUT = Path(__file__).resolve().parent
ROOT = OUT.parents[3]
GODOT_EVIDENCE = ROOT / "godot/reports/next_stage/c01/live_walkthrough_current_20261008"
RUN_REPORT = GODOT_EVIDENCE / "capture_run.json"
CAPTURE_REPORT = GODOT_EVIDENCE / "capture_report.json"
WALKTHROUGH = OUT / "c01_live_walkthrough_current_20261008.mp4"
NARRATION = OUT / "narration_en-US-AriaNeural.mp3"
NARRATION_TEXT = OUT / "narration_en.txt"
SUBTITLES = OUT / "subtitles_en.srt"
MANIFEST = OUT / "walkthrough_manifest.json"
NARRATION_DIR = OUT / "narration"
QA_DIR = OUT / "qa"
VOICE = "en-US-AriaNeural"
FPS = 30

SOURCE_FILES = [
    "godot/project.godot",
    "godot/labs/combat_rt_lab/demo/rt_c01_group_decisions.tscn",
    "godot/labs/combat_rt_lab/presentation/battle_session.gd",
    "godot/labs/combat_rt_lab/presentation/draft_panel.gd",
    "godot/labs/combat_rt_lab/presentation/party_orders.gd",
    "godot/labs/combat_rt_lab/presentation/board_view.gd",
    "godot/labs/combat_rt_lab/runtime/rt_battle_step.gd",
    "godot/labs/combat_rt_lab/runtime/rt_battle_factory.gd",
    "godot/labs/combat_rt_lab/runtime/party_order_rules.gd",
    "godot/labs/combat_rt_lab/runtime/policy_rules.gd",
    "godot/labs/combat_rt_lab/data/rt_c01_group_decisions/scenarios.json",
    "godot/labs/combat_rt_lab/data/rt_c01_group_decisions/decks.json",
    "godot/labs/combat_rt_lab/data/rt_c01_group_decisions/skills.json",
    "godot/labs/combat_rt_lab/data/rt_c01_group_decisions/rulesets.json",
    "godot/reports/next_stage/c01/live_walkthrough_current_20261008/c01_live_walkthrough_capture.gd",
    "godot/reports/next_stage/c01/live_walkthrough_current_20261008/c01_live_walkthrough_capture.tscn",
]

SEGMENTS = [
    (
        "Opening",
        "This walkthrough follows the current C01 Qinghe group encounter in Godot. It is an isolated five-actor, two-versus-three lab fixture on an eight-by-seven grid, with pillars, a river edge, and a marked exit. Godot Movie Maker captured the running game at a fixed thirty frames per second.",
    ),
    (
        "Draft",
        "The opening phase offers techniques for the hero to prepare. The capture runner selects three visible offers through the real draft controls, then confirms through the panel signal into BattleSession and the owning reducer. This interaction is scripted, so it verifies the connected route rather than ordinary player usability.",
    ),
    (
        "Movement and pressure",
        "Combat advances in fixed sixty-hertz ticks while the recorded movie advances at thirty frames per second. The hero's scripted inputs travel through the same InputMap actions used by the scene. The state timeline records positions, health, action phases, and whether the session is in a draft or action phase.",
    ),
    (
        "Companion orders",
        "The companion begins in assist control. The runner opens the live order panel, chooses Focus, selects the netter, and presses Issue. A readback confirms the companion's canonical order and target after BattleSession handles the request. The order is an isolated lab command and does not write world state.",
    ),
    (
        "Actions",
        "As actors close distance, the capture runner moves the hero around authored blockers and uses a prepared technique when one is available, otherwise a basic attack. Target cycling is sent through the scene's registered action. Each player input is checked against the actor's command sequence before it is recorded as accepted.",
    ),
    (
        "Periodic draft",
        "When the encounter returns to a player draft, the same three-card UI route is used again. The continuous movie keeps each transition in context, while milestone screenshots preserve the opening, selection, order panel, issued order, and combat states at full viewport resolution.",
    ),
    (
        "Fresh fixtures",
        "If a lab round reaches a terminal result, the recording holds that screen and starts a fresh isolated C01 fixture so the walkthrough can continue. This is a capture-only reset, not a retry of a canonical battle. No world encounter, save, settlement, reward, or B01 entry is involved.",
    ),
    (
        "Evidence limits",
        "The final video uses Edge text-to-speech narration, burned-in English captions, and an SRT sidecar. It documents current C01 presentation and scripted rule-path interaction only. It is not independent human observation, balance evidence, or production encounter acceptance. The source-geometry hold for B01 and the B02 gate remain unchanged.",
    ),
]


def run(args: list[str], *, cwd: Path | None = None) -> bytes:
    proc = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
    if proc.returncode:
        raise RuntimeError(
            f"command failed ({proc.returncode}): {args[0]}\n"
            f"{proc.stderr.decode('utf-8', errors='replace')[-4000:]}"
        )
    return proc.stdout


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def probe(path: Path) -> dict:
    raw = run([
        shutil.which("ffprobe") or "ffprobe", "-v", "error", "-show_streams", "-show_format",
        "-of", "json", str(path),
    ])
    return json.loads(raw.decode("utf-8"))


def duration(path: Path) -> float:
    return float(probe(path)["format"]["duration"])


def srt_time(seconds: float) -> str:
    milliseconds = max(0, int(round(seconds * 1000)))
    hours, remainder = divmod(milliseconds, 3_600_000)
    minutes, remainder = divmod(remainder, 60_000)
    whole, millis = divmod(remainder, 1000)
    return f"{hours:02d}:{minutes:02d}:{whole:02d},{millis:03d}"


async def synthesize(rate: str) -> list[Path]:
    NARRATION_DIR.mkdir(parents=True, exist_ok=True)
    paths = []
    for index, (_title, text) in enumerate(SEGMENTS, start=1):
        path = NARRATION_DIR / f"scene_{index:02d}.mp3"
        await edge_tts.Communicate(text, voice=VOICE, rate=rate).save(str(path))
        paths.append(path)
    return paths


def captions(durations: list[float]) -> list[dict]:
    cues: list[dict] = []
    cursor = 0.0
    for (_title, text), segment_duration in zip(SEGMENTS, durations, strict=True):
        sentences = [part.strip() for part in re.split(r"(?<=[.!?])\s+", text) if part.strip()]
        weights = [max(1, len(sentence.split())) for sentence in sentences]
        total_weight = sum(weights)
        local_cursor = cursor
        for index, (sentence, weight) in enumerate(zip(sentences, weights, strict=True)):
            end = cursor + segment_duration if index == len(sentences) - 1 else \
                local_cursor + segment_duration * weight / total_weight
            cues.append({"start": local_cursor, "end": end, "text": sentence})
            local_cursor = end
        cursor += segment_duration
    return cues


def write_srt(cues: list[dict]) -> None:
    lines: list[str] = []
    for index, cue in enumerate(cues, start=1):
        lines.extend([str(index), f"{srt_time(cue['start'])} --> {srt_time(cue['end'])}", cue["text"], ""])
    SUBTITLES.write_text("\n".join(lines), encoding="utf-8")


def subtitle_filter(path: Path) -> str:
    escaped = path.resolve().as_posix().replace("\\", "\\\\").replace(":", "\\:").replace("'", "\\'")
    style = "FontName=Arial,FontSize=12,PrimaryColour=&H00F7F7FF,OutlineColour=&H00000000," \
        "BackColour=&HCC05090B,BorderStyle=3,Outline=1,Shadow=0,Alignment=2,MarginV=28,MarginL=16,MarginR=16"
    return f"subtitles=filename='{escaped}':force_style='{style}'"


def verify_run(run_report: dict, movie_path: Path) -> tuple[dict, float]:
    if run_report.get("evidence_type") != "godot_viewport_continuous_current_source_c01_interactive_capture":
        raise RuntimeError("Godot run report has an unexpected evidence type")
    if run_report.get("errors"):
        raise RuntimeError("Godot capture contains errors: " + "; ".join(run_report["errors"]))
    elapsed = float(run_report.get("capture_elapsed_seconds", 0.0))
    if elapsed < 120.0:
        raise RuntimeError(f"capture lasted only {elapsed:.2f}s; at least 120s is required")
    if not movie_path.exists():
        raise FileNotFoundError(f"Godot Movie Maker output is missing: {movie_path}")
    media = probe(movie_path)
    video = next(stream for stream in media["streams"] if stream.get("codec_type") == "video")
    if [int(video.get("width", 0)), int(video.get("height", 0))] != [1280, 720]:
        raise RuntimeError(f"Godot Movie Maker output has unexpected dimensions: {video.get('width')}x{video.get('height')}")
    if run_report.get("logical_viewport_resolution") != [640, 360]:
        raise RuntimeError(f"unexpected logical viewport: {run_report.get('logical_viewport_resolution')}")
    if run_report.get("requested_movie_resolution") != [1280, 720]:
        raise RuntimeError(f"unexpected requested movie resolution: {run_report.get('requested_movie_resolution')}")
    if int(run_report.get("capture_fps_target", 0)) != FPS:
        raise RuntimeError("Godot run report does not match the fixed 30 fps Movie Maker output")
    if float(run_report.get("input", {}).get("engine_time_scale", 0.0)) != 1.0:
        raise RuntimeError("Godot capture did not retain Engine.time_scale 1.0")
    if not any(event.get("kind") == "draft_confirmed" for event in run_report.get("events", [])):
        raise RuntimeError("capture does not record a confirmed draft")
    if not any(event.get("kind") == "focus_order_committed" for event in run_report.get("events", [])):
        raise RuntimeError("capture does not record a verified Focus order")
    startup_frames = int(run_report.get("movie_writer", {}).get("startup_frames_before_opening_draft", 0))
    start_offset = startup_frames / FPS
    available_duration = min(elapsed, duration(movie_path) - start_offset)
    if available_duration < 120.0:
        raise RuntimeError(f"Movie Maker output has only {available_duration:.2f}s after startup frames")
    return media, available_duration


def mux_video(movie_path: Path, audio_path: Path, seconds: float) -> None:
    filtergraph = subtitle_filter(SUBTITLES)
    run([
        shutil.which("ffmpeg") or "ffmpeg", "-y", "-loglevel", "error",
        "-ss", f"{int(json.loads(RUN_REPORT.read_text(encoding='utf-8')).get('movie_writer', {}).get('startup_frames_before_opening_draft', 0)) / FPS:.6f}",
        "-i", str(movie_path), "-i", str(audio_path), "-map", "0:v:0", "-map", "1:a:0",
        "-vf", filtergraph, "-r", str(FPS), "-t", f"{seconds:.3f}",
        "-c:v", "libx264", "-preset", "medium", "-crf", "21", "-pix_fmt", "yuv420p",
        "-c:a", "aac", "-b:a", "160k", "-movflags", "+faststart",
        "-metadata", "title=C01 current-source scripted interactive gameplay walkthrough",
        str(WALKTHROUGH),
    ])


def save_qa_frames() -> None:
    QA_DIR.mkdir(parents=True, exist_ok=True)
    for second in [3, 10, 22, 38, 58, 82, 105, 125]:
        output = QA_DIR / f"frame_{second:03d}s.png"
        run([
            shutil.which("ffmpeg") or "ffmpeg", "-y", "-loglevel", "error", "-ss", str(second),
            "-i", str(WALKTHROUGH), "-frames:v", "1", str(output),
        ])


def main() -> None:
    parser = argparse.ArgumentParser(description="Build the narrated C01 Godot Movie Maker walkthrough.")
    parser.add_argument("--godot-movie", type=Path, required=True,
                        help="AVI written by Godot Movie Maker, outside the repository")
    args = parser.parse_args()
    movie_path = args.godot_movie.resolve()
    if not RUN_REPORT.exists():
        raise FileNotFoundError(f"Godot run report is missing: {RUN_REPORT}")
    run_report = json.loads(RUN_REPORT.read_text(encoding="utf-8"))
    movie_media, available_duration = verify_run(run_report, movie_path)

    selected_rate = "+0%"
    narration_paths: list[Path] = []
    audio_durations: list[float] = []
    for selected_rate in ["+0%", "+5%", "+10%", "+15%", "+20%", "+25%", "+30%"]:
        narration_paths = asyncio.run(synthesize(selected_rate))
        audio_durations = [duration(path) for path in narration_paths]
        if sum(audio_durations) <= available_duration - 0.8:
            break
    total_audio = sum(audio_durations)
    if total_audio > available_duration - 0.8:
        raise RuntimeError(
            f"narration remains {total_audio - available_duration:.2f}s longer than the available Godot footage"
        )
    if total_audio < 120.0:
        raise RuntimeError(f"narration is only {total_audio:.2f}s; walkthrough should exceed two minutes")
    concat_list = OUT / "_narration_concat.txt"
    concat_list.write_text("".join(f"file '{path.as_posix()}'\n" for path in narration_paths), encoding="utf-8")
    run([
        shutil.which("ffmpeg") or "ffmpeg", "-y", "-loglevel", "error", "-f", "concat", "-safe", "0",
        "-i", str(concat_list), "-c:a", "libmp3lame", "-b:a", "160k", str(NARRATION),
    ])
    concat_list.unlink(missing_ok=True)
    NARRATION_TEXT.write_text("\n\n".join(f"{title}\n{text}" for title, text in SEGMENTS) + "\n",
                              encoding="utf-8")
    cues = captions(audio_durations)
    write_srt(cues)
    mux_video(movie_path, NARRATION, total_audio)
    save_qa_frames()

    source_sha256 = {}
    for relative in SOURCE_FILES:
        path = ROOT / relative
        if not path.exists():
            raise FileNotFoundError(f"source input missing: {relative}")
        source_sha256[relative] = sha256(path)
    milestone_records = []
    unique_milestones: dict[str, dict] = {}
    for capture in run_report.get("milestones", []):
        unique_milestones[str(capture["file"])] = capture
    for capture in unique_milestones.values():
        resource_path = str(capture["file"])
        if not resource_path.startswith("res://"):
            raise RuntimeError(f"unexpected milestone path: {resource_path}")
        path = ROOT / "godot" / resource_path.removeprefix("res://")
        if not path.exists():
            raise FileNotFoundError(f"milestone missing: {path}")
        milestone_records.append({
            **capture,
            "file": path.relative_to(ROOT).as_posix(),
            "sha256": sha256(path),
        })
    git_head = run(["git", "rev-parse", "HEAD"], cwd=ROOT).decode().strip()
    output_media = probe(WALKTHROUGH)
    output_video = next(stream for stream in output_media["streams"] if stream.get("codec_type") == "video")
    output_audio = next(stream for stream in output_media["streams"] if stream.get("codec_type") == "audio")
    movie_writer = {
        **run_report.get("movie_writer", {}),
        "input_path_user_local": run_report.get("movie_writer", {}).get("temporary_output"),
        "input_sha256": sha256(movie_path),
        "input_size_bytes": movie_path.stat().st_size,
        "retained_outside_repository": True,
    }
    capture_report = {
        **run_report,
        "git_head": git_head,
        "capture_run_report": {"file": RUN_REPORT.relative_to(ROOT).as_posix(), "sha256": sha256(RUN_REPORT)},
        "engine_version": "Godot 4.6.2",
        "capture_method": "Godot Movie Maker (--write-movie) captured the running C01 scene; no desktop/CUA capture",
        "viewport_resolution": [int(output_video.get("width", 0)), int(output_video.get("height", 0))],
        "movie_output_resolution": [int(output_video.get("width", 0)), int(output_video.get("height", 0))],
        "logical_viewport_resolution": run_report.get("logical_viewport_resolution"),
        "movie_writer": movie_writer,
        "output_video": WALKTHROUGH.relative_to(ROOT).as_posix(),
        "output_duration_seconds": duration(WALKTHROUGH),
        "narration": {"voice": VOICE, "rate": selected_rate, "duration_seconds": total_audio,
                      "audio": NARRATION.relative_to(ROOT).as_posix(),
                      "audio_sha256": sha256(NARRATION), "text": NARRATION_TEXT.relative_to(ROOT).as_posix()},
        "subtitles": {"file": SUBTITLES.relative_to(ROOT).as_posix(),
                      "sha256": sha256(SUBTITLES), "burned_in": True,
                      "cue_count": len(cues), "language": "English"},
        "video_stream": {"codec": output_video.get("codec_name"),
                         "width": output_video.get("width"), "height": output_video.get("height"),
                         "frame_rate": output_video.get("r_frame_rate"),
                         "pixel_format": output_video.get("pix_fmt")},
        "audio_stream": {"codec": output_audio.get("codec_name"), "channels": output_audio.get("channels"),
                         "sample_rate": output_audio.get("sample_rate")},
        "source_sha256": source_sha256,
        "milestones": milestone_records,
        "milestone_capture_events": len(run_report.get("milestones", [])),
        "unique_milestone_screenshot_count": len(milestone_records),
        "movie_writer_input": {"sha256": sha256(movie_path), "size_bytes": movie_path.stat().st_size,
                               "video_codec": next(stream.get("codec_name") for stream in movie_media["streams"]
                                                   if stream.get("codec_type") == "video")},
        "evidence_status": "valid",
        "limits": run_report.get("limitations", []),
    }
    CAPTURE_REPORT.write_text(json.dumps(capture_report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    manifest = {
        "schema_version": 1,
        "evidence_type": "godot_in_game_continuous_c01_walkthrough_with_edge_tts_and_burned_subtitles",
        "git_head": git_head,
        "capture_report": {"file": CAPTURE_REPORT.relative_to(ROOT).as_posix(), "sha256": sha256(CAPTURE_REPORT)},
        "builder": {"file": Path(__file__).name, "sha256": sha256(Path(__file__))},
        "video": {"file": WALKTHROUGH.name, "sha256": sha256(WALKTHROUGH),
                  "duration_seconds": duration(WALKTHROUGH), "codec": output_video.get("codec_name"),
                  "resolution": [output_video.get("width"), output_video.get("height")],
                  "frame_rate": output_video.get("r_frame_rate")},
        "audio": {"file": NARRATION.name, "sha256": sha256(NARRATION), "voice": VOICE},
        "subtitles": {"file": SUBTITLES.name, "sha256": sha256(SUBTITLES), "burned_in": True},
        "godot_movie_input": movie_writer,
        "source_sha256": source_sha256,
    }
    MANIFEST.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({
        "ok": True,
        "video": str(WALKTHROUGH),
        "duration_seconds": duration(WALKTHROUGH),
        "narration_rate": selected_rate,
        "subtitles": len(cues),
        "source_hashes": len(source_sha256),
        "milestones": len(milestone_records),
        "godot_movie": str(movie_path),
    }, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
